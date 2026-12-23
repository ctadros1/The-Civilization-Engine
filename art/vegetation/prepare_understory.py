"""Blender: prepare CC0 fern variants with ground pivots and rooted wind weights."""
import bpy
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT.parents[1] / 'dist/vegetation-source/fern_02'
provenance = json.loads((SOURCE / 'provenance.json').read_text())
for entry in provenance['files']:
    if hashlib.sha256((SOURCE / entry['path']).read_bytes()).hexdigest() != entry['sha256']:
        raise RuntimeError('Fern source checksum mismatch: ' + entry['path'])
bpy.ops.wm.open_mainfile(filepath=str(SOURCE / 'fern_02_1k.blend'))
entries = []
for letter in 'abcd':
    original = bpy.data.objects['fern_02_' + letter]
    obj = original.copy()
    obj.data = original.data.copy()
    bpy.context.collection.objects.link(obj)
    obj.hide_set(False)
    obj.hide_viewport = False
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    # The source arranges its variants on display offsets. Keep each artist-authored root's XY.
    obj.location = (0, 0, 0)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if not obj.data.uv_layers:
        raise RuntimeError('Fern source has no UVs: ' + original.name)
    low = min(v.co.z for v in obj.data.vertices)
    height = max(v.co.z for v in obj.data.vertices) - low
    colors = obj.data.color_attributes.new(name='WindWeight', type='FLOAT_COLOR', domain='POINT')
    for vertex, color in zip(obj.data.vertices, colors.data):
        vertex.co.z -= low
        weight = max(0, min(1, (vertex.co.z - .02) / max(.01, height - .02)))
        color.color = (weight, weight, weight, 1)
    obj.name = 'Fern' + letter.upper()
    obj.data.calc_loop_triangles()
    bpy.context.scene.cursor.location = (0, 0, 0)
    bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    path = ROOT / (obj.name + '.fbx')
    bpy.ops.export_scene.fbx(filepath=str(path), use_selection=True, object_types={'MESH'},
        axis_forward='X', axis_up='Z', apply_unit_scale=True, bake_anim=False,
        add_leaf_bones=False, use_mesh_modifiers=True, mesh_smooth_type='FACE')
    entry = {'name': obj.name, 'file': path.name, 'source_objects': [original.name],
        'triangles': len(obj.data.loop_triangles), 'dimensions_m': list(obj.dimensions),
        'materials': ['UnderstoryMaterial'], 'root_fixed_m': .02,
        'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
    entries.append(entry)
    print('TCE_UNDERSTORY_PREPARED', entry)
(SOURCE / 'prepared-meshes.json').write_text(json.dumps(entries, indent=2) + '\n')
