"""Blender: export two CC0 fir variants, using the artist's LOD2 geometry."""
import bpy
import bmesh
import hashlib
import json
from pathlib import Path
import shutil
import sys
import numpy as np

ROOT = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
from prepare_stock import prepare_stock_mesh

SOURCE = ROOT.parents[1] / 'dist/vegetation-source/fir_tree_01'
bpy.ops.wm.open_mainfile(filepath=str(SOURCE / 'fir_tree_01_1k.blend'))


def bake_needle_tint(obj):
    """Sample the source shader's noise and colour ramp once at each mesh vertex."""
    source = bpy.data.materials['fir_tree_01_twig'].node_tree.nodes
    group = bpy.data.node_groups.new('Fir tint preparation', 'GeometryNodeTree')
    for direction in ('INPUT', 'OUTPUT'):
        group.interface.new_socket(name='Geometry', in_out=direction, socket_type='NodeSocketGeometry')
    nodes = group.nodes
    geometry = nodes.new('NodeGroupInput')
    result = nodes.new('NodeGroupOutput')
    position = nodes.new('GeometryNodeInputPosition')
    noise = nodes.new('ShaderNodeTexNoise')
    for name in ('Scale', 'Detail', 'Roughness', 'Lacunarity', 'Distortion'):
        noise.inputs[name].default_value = source['Noise Texture'].inputs[name].default_value
    noise.normalize = source['Noise Texture'].normalize
    ramp = nodes.new('ShaderNodeValToRGB')
    original = source['ColorRamp'].color_ramp
    ramp.color_ramp.interpolation = original.interpolation
    for target, stop in zip(ramp.color_ramp.elements, original.elements, strict=True):
        target.position, target.color = stop.position, stop.color
    store = nodes.new('GeometryNodeStoreNamedAttribute')
    store.domain, store.data_type = 'POINT', 'FLOAT_COLOR'
    store.inputs['Name'].default_value = 'NeedleTint'
    link = group.links.new
    link(geometry.outputs['Geometry'], store.inputs['Geometry'])
    link(position.outputs['Position'], noise.inputs['Vector'])
    link(noise.outputs['Fac'], ramp.inputs['Fac'])
    link(ramp.outputs['Color'], store.inputs['Value'])
    link(store.outputs['Geometry'], result.inputs['Geometry'])
    modifier = obj.modifiers.new('Bake needle tint', 'NODES')
    modifier.node_group = group
    bpy.ops.object.modifier_apply(modifier=modifier.name)
    colors = obj.data.color_attributes
    colors.active_color = colors['NeedleTint']
    weights = np.empty(len(colors.active_color.data) * 4, dtype=np.float32)
    colors.active_color.data.foreach_get('color', weights)
    red = weights[::4]
    if not np.isfinite(red).all() or np.ptp(red) < .5:
        raise RuntimeError('Missing needle tint variation on ' + obj.name)
    bpy.data.node_groups.remove(group)
    return [float(red.min()), float(red.max())]


def seat_root_flare(obj):
    """Tuck the scanned ground around the trunk beneath the receiving terrain."""
    mesh = obj.data
    topology = bmesh.new()
    topology.from_mesh(mesh)
    rim = [v.index for v in topology.verts if v.is_boundary and v.co.z < .4]
    topology.free()
    if not rim:
        raise RuntimeError('Missing basal scan edge on ' + obj.name)
    xyz = np.empty((len(mesh.vertices), 3), dtype=np.float32)
    mesh.vertices.foreach_get('co', xyz.ravel())
    z = xyz[:, 2]
    radius = np.linalg.norm(xyz[:, :2], axis=1)
    edge_radius = float(radius[rim].min())
    if edge_radius <= .30 or radius[rim].max() >= 1.0:
        raise RuntimeError('Unexpected basal scan footprint on ' + obj.name)
    before = float(z[rim].max())
    # Retain the central 18 cm and the upper trunk. Outside the flare, ease
    # the photographed soil below a 1:1 downslope in any instance rotation.
    radial = np.clip((radius - .18) / (edge_radius - .18), 0, 1)
    height = np.clip((.60 - z) / .20, 0, 1)
    weight = radial**2 * (3 - 2 * radial) * height**2 * (3 - 2 * height)
    z -= weight * np.maximum(0, z + radius + .02)
    if np.any(z[rim] + radius[rim] > -.019):
        raise RuntimeError('Basal scan edge still exposed on ' + obj.name)
    mesh.vertices.foreach_set('co', xyz.ravel())
    mesh.update()
    return {'edge_vertices': len(rim), 'source_max_edge_z_m': before,
            'prepared_max_edge_z_m': float(z[rim].max())}


entries = []
for variant in ('a', 'b'):
    obj = bpy.data.objects['fir_tree_01_' + variant + '_LOD2']
    bpy.ops.object.select_all(action='DESELECT')
    obj.hide_set(False)
    obj.hide_viewport = False
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    obj.location = (0, 0, 0)
    # The source stores shader UVs as a generic corner vector, which FBX omits.
    # Convert it to a real UV layer before export instead of silently sampling (0,0).
    source_uv = obj.data.attributes.get('UVMap')
    if not source_uv or source_uv.domain != 'CORNER' or source_uv.data_type != 'FLOAT_VECTOR':
        raise RuntimeError('Unexpected source UV layout: ' + obj.name)
    coordinates = np.empty(len(source_uv.data) * 3, dtype=np.float32)
    source_uv.data.foreach_get('vector', coordinates)
    obj.data.attributes.remove(source_uv)
    uv = obj.data.uv_layers.new(name='UVMap')
    uv.data.foreach_set('uv', coordinates.reshape(-1, 3)[:, :2].flatten())
    if not np.isfinite(coordinates).all() or np.ptp(coordinates) == 0:
        raise RuntimeError('Invalid source UV coordinates: ' + obj.name)
    tint_range = bake_needle_tint(obj)
    root_fit = seat_root_flare(obj)
    bpy.context.view_layer.update()
    name = 'FirA' if variant == 'a' else 'FirB'
    path = ROOT / (name + '.fbx')
    bpy.ops.export_scene.fbx(filepath=str(path), use_selection=True, object_types={'MESH'},
        axis_forward='X', axis_up='Z', apply_unit_scale=True, bake_anim=False,
        add_leaf_bones=False, use_mesh_modifiers=True, mesh_smooth_type='FACE',
        colors_type='LINEAR', prioritize_active_color=True)
    obj.data.calc_loop_triangles()
    entries.append({'name': name, 'file': path.name, 'source_object': obj.name,
        'triangles': len(obj.data.loop_triangles), 'dimensions_m': list(obj.dimensions),
        'materials': [m.name for m in obj.data.materials], 'needle_tint_range': tint_range,
        'root_fit': root_fit,
        'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})
    entries.append(prepare_stock_mesh(obj, variant, ROOT))
textures = []
for family in ('bark', 'trunk_a', 'trunk_b', 'twig'):
    for kind in ('diff', 'nor_gl', 'rough', *(['alpha', 'mask'] if family == 'twig' else [])):
        name = f'fir_tree_01_{family}_{kind}_1k.png'
        target = ROOT / 'textures' / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SOURCE / 'textures' / name, target)
        textures.append({'file': 'textures/' + name, 'family': family, 'kind': kind,
                         'sha256': hashlib.sha256(target.read_bytes()).hexdigest()})
(ROOT / 'manifest.json').write_text(json.dumps({'version': 1,
    'source': 'https://polyhaven.com/a/fir_tree_01', 'license': 'CC0-1.0',
    'source_provenance': json.loads((SOURCE / 'provenance.json').read_text()),
    'meshes': entries, 'textures': textures}, indent=2) + '\n')
print('TCE_VEGETATION_PREPARED', [(e['name'], e['triangles']) for e in entries])
