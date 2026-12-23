"""Blender: prepare a bounded CC0 broadleaf tree and per-leaf seasonal variation."""
import bpy
import bmesh
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT.parents[1] / 'dist/vegetation-source/tree_small_02'
provenance = json.loads((SOURCE / 'provenance.json').read_text())
for entry in provenance['files']:
    if hashlib.sha256((SOURCE / entry['path']).read_bytes()).hexdigest() != entry['sha256']:
        raise RuntimeError('Broadleaf source checksum mismatch: ' + entry['path'])
bpy.ops.wm.open_mainfile(filepath=str(SOURCE / 'tree_small_02_1k.blend'))
original = bpy.data.objects['tree_small_02_LOD1']
obj = original.copy()
obj.data = original.data.copy()
bpy.context.collection.objects.link(obj)
obj.hide_set(False)
obj.hide_viewport = False
bpy.ops.object.select_all(action='DESELECT')
obj.select_set(True)
bpy.context.view_layer.objects.active = obj
obj.location = (0, 0, 0)
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
if not obj.data.uv_layers:
    raise RuntimeError('Broadleaf source has no UVs')

# One value per connected leaf avoids random holes across a leaf when it drops.
# This is a presentation parameter, not a new biological or saved plant state.
parent = list(range(len(obj.data.vertices)))
def find(index):
    while parent[index] != index:
        parent[index] = parent[parent[index]]
        index = parent[index]
    return index
for edge in obj.data.edges:
    a, b = (find(v) for v in edge.vertices)
    if a != b:
        parent[max(a, b)] = min(a, b)
colors = obj.data.color_attributes.new(name='LeafVariation', type='FLOAT_COLOR', domain='POINT')
for vertex, color in zip(obj.data.vertices, colors.data):
    value = .1 + .9 * ((find(vertex.index) * 2654435761 & 65535) / 65536)
    color.color = (value, value, value, 1)
obj.data.color_attributes.active_color = colors
obj.data.calc_loop_triangles()
source_triangles = len(obj.data.loop_triangles)
reduction = obj.modifiers.new('Bound woodland geometry', 'DECIMATE')
reduction.ratio = .14
reduction.use_collapse_triangulate = True
bpy.ops.object.modifier_apply(modifier=reduction.name)
if obj.data.has_custom_normals:
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
cleanup = bmesh.new()
cleanup.from_mesh(obj.data)
bmesh.ops.dissolve_degenerate(cleanup, dist=1e-7, edges=list(cleanup.edges))
bmesh.ops.recalc_face_normals(cleanup, faces=list(cleanup.faces))
cleanup.to_mesh(obj.data)
cleanup.free()
obj.data.validate(clean_customdata=False)

# Seat only the scanned trunk's open basal rim, as with the shared firs.
topology = bmesh.new()
topology.from_mesh(obj.data)
rim = [v.index for v in topology.verts if v.is_boundary and v.co.z < .15]
topology.free()
for index in rim:
    vertex = obj.data.vertices[index]
    radius = (vertex.co.x ** 2 + vertex.co.y ** 2) ** .5
    vertex.co.z = min(vertex.co.z, -radius - .02)
obj.data.update()
obj.data.calc_loop_triangles()
if len(obj.data.loop_triangles) > 75000 or not obj.data.uv_layers:
    raise RuntimeError('Broadleaf geometry budget or UV validation failed')
if any(p.normal.length < .99 or p.area <= 1e-12 for p in obj.data.polygons):
    raise RuntimeError('Broadleaf contains a degenerate surface or invalid normal')
obj.name = 'BroadleafA'
bpy.context.scene.cursor.location = (0, 0, 0)
bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
bpy.context.view_layer.update()
path = ROOT / 'BroadleafA.fbx'
bpy.ops.export_scene.fbx(filepath=str(path), use_selection=True, object_types={'MESH'},
    axis_forward='X', axis_up='Z', apply_unit_scale=True, bake_anim=False,
    add_leaf_bones=False, use_mesh_modifiers=True, mesh_smooth_type='FACE',
    colors_type='LINEAR', prioritize_active_color=True)
entry = {'name': obj.name, 'file': path.name, 'source_objects': [original.name],
    'triangles': len(obj.data.loop_triangles), 'source_lod_triangles': source_triangles,
    'dimensions_m': list(obj.dimensions), 'basal_rim_vertices': len(rim),
    'materials': ['BroadleafBranches', 'BroadleafLeaves', 'BroadleafTrunk'],
    'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
(SOURCE / 'prepared-meshes.json').write_text(json.dumps([entry], indent=2) + '\n')
print('TCE_BROADLEAF_PREPARED', json.dumps(entry))
