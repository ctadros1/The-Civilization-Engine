"""Blender: prepare a reusable CC0 ground-cover patch from the artist's LOD2 tufts."""
import bpy
import hashlib
import json
import math
import sys
from pathlib import Path
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT.parents[1] / 'dist/vegetation-source/grass_medium_01'
blend = SOURCE / 'grass_medium_01_1k.blend'
recorded = next(f for f in json.loads((SOURCE / 'provenance.json').read_text())['files']
                if f['path'] == blend.name)
if hashlib.sha256(blend.read_bytes()).hexdigest() != recorded['sha256']:
    raise RuntimeError('Grass source does not match its provenance')
bpy.ops.wm.open_mainfile(filepath=str(blend))
# Export the gatherable tall stems separately so a wild clump need not draw all twelve tufts.
thatching = '--thatching' in sys.argv
name = 'ThatchingTuft' if thatching else 'GrassPatch'
parts = []
source_objects = []
# The large and mid LOD2 tufts include intersecting planes that show
# through at a slant. Spend the same triangle budget on more real blades.
variants = ('tall_a','tiny_f','small_b','tall_c','tiny_b','tall_b','tiny_a',
            'small_a','tiny_e','tall_c','tiny_f','tall_b','tiny_c') * 3
if thatching:
    variants = ('tall_a', 'tall_b', 'tall_c')
for index, variant in enumerate(variants):
    original = bpy.data.objects['grass_medium_01_' + variant + '_LOD2']
    source_objects.append(original.name)
    obj = original.copy(); obj.data = original.data.copy()
    bpy.context.collection.objects.link(obj)
    obj.hide_set(False); obj.hide_viewport = False
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True); bpy.context.view_layer.objects.active = obj
    obj.location = (0,0,0)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if not obj.data.uv_layers:
        raise RuntimeError('Grass source has no UVs: ' + original.name)
    low = Vector(tuple(min(v.co[i] for v in obj.data.vertices) for i in range(3)))
    high = Vector(tuple(max(v.co[i] for v in obj.data.vertices) for i in range(3)))
    pivot = Vector(((low.x+high.x)/2,(low.y+high.y)/2,low.z))
    rotation = Matrix.Rotation(index * 2.3999632297, 4, 'Z')
    if thatching:
        offset = Matrix.Rotation(index * 2.094395, 4, 'Z') @ Vector((.19, 0, 0))
    else:
        # Offset tuft centres along an elliptical spiral. Keep blade
        # orientations independent of their position around the root.
        angle = -index * 2.3999632297
        radius = math.sqrt((index + .5) / len(variants))
        offset = Vector((.435*radius*math.cos(angle), .39*radius*math.sin(angle), 0))
    colors = obj.data.color_attributes.new(name='WindWeight',type='FLOAT_COLOR',domain='POINT')
    for vertex, color in zip(obj.data.vertices, colors.data):
        local = vertex.co - pivot
        weight = max(0,min(1,local.z/max(.01,high.z-low.z)))
        color.color = (weight,weight,weight,1)
        if thatching:
            local.x *= 1.35
            local.y *= 1.35
            local.z *= 3.2
        vertex.co = rotation @ local + offset
    parts.append(obj)
bpy.ops.object.select_all(action='DESELECT')
for obj in parts: obj.select_set(True)
bpy.context.view_layer.objects.active = parts[0]
bpy.ops.object.join()
patch = bpy.context.object; patch.name = name
bpy.context.scene.cursor.location = (0,0,0)
bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
patch.data.calc_loop_triangles()
if not thatching:
    if len(patch.data.loop_triangles) > 6156 or max(p.area for p in patch.data.polygons) > .001:
        raise RuntimeError('Grass patch exceeds its triangle budget or contains broad cards')
    if max(patch.dimensions.xy) > 1.1 or min(v.co.z for v in patch.data.vertices) < -.0001:
        raise RuntimeError('Unexpected grass footprint or buried pivot')
path = ROOT / (name + '.fbx')
bpy.ops.export_scene.fbx(filepath=str(path),use_selection=True,object_types={'MESH'},
    axis_forward='X',axis_up='Z',apply_unit_scale=True,bake_anim=False,
    add_leaf_bones=False,use_mesh_modifiers=True,mesh_smooth_type='FACE')
entry = {'name':name,'file':path.name,'source_objects':source_objects,
    'triangles':len(patch.data.loop_triangles),'dimensions_m':list(patch.dimensions),
    'materials':['GrassMaterial'],'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
# Texture normalization uses Pillow outside Blender; this file preserves the geometry record.
record = 'prepared-thatching.json' if thatching else 'prepared-mesh.json'
(SOURCE/record).write_text(json.dumps(entry,indent=2)+'\n')
print('TCE_GRASS_PREPARED',entry['triangles'],entry['dimensions_m'])
