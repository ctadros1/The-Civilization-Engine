"""Check the actual wall and gable exports used by Unreal, including bevels."""
from pathlib import Path
import sys
import math

import bmesh
import bpy

root = Path(sys.argv[sys.argv.index('--')+1]) if '--' in sys.argv else Path(__file__).resolve().parent/'export'
for name, volume, bottom in [('DaubPanel', 1, -.5), ('GablePanel', .5, -1/3),
                             ('FlushInfill', 1, -.5), ('FlushGable', .5, -1/3),
                             ('EarthReturn', 1-.08+.2*math.sin(math.pi/10), -.5)]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=str(root/(name+'.fbx')))
    obj, = [o for o in bpy.context.scene.objects if o.type == 'MESH']
    mesh = obj.data
    mesh.transform(obj.matrix_world)
    bm = bmesh.new()
    bm.from_mesh(mesh)
    assert all(e.is_manifold and e.is_contiguous for e in bm.edges), name
    # These are convex solids with the grammar's pivot strictly inside.
    assert all(f.normal.dot(f.calc_center_median()) > 0 for f in bm.faces), name+' inward face'
    assert abs(bm.calc_volume(signed=True)-volume) < .002, name
    for axis, low in enumerate((-.5, -.5, bottom)):
        values = [v.co[axis] for v in bm.verts]
        assert abs(min(values)-low)<.025 and abs(max(values)-low-1)<.025, name+' pivot or extents'
    if name.startswith('Flush'):
        assert all(abs(abs(v.co.y)-.5)<1e-5 for v in bm.verts), 'joint has recessed edges'
    if name=='EarthReturn':
        # At full depth the supporting corners meet flat infill without a bevel.
        # +/-0.30 leaves 60% of the thickness on the straight reveal.
        assert len(bm.verts)==28
        for v in bm.verts:
            x,y,z=map(abs,v.co)
            assert abs(x-.5)<1e-5
            if v.co.z<0:
                assert abs(y-.5)<1e-5 and abs(z-.5)<1e-5
            else:
                assert y>=.29999 and z>=.29999
                assert abs(math.hypot(y-.30,z-.30)-.20)<1e-5
    bm.free()
    mesh.calc_loop_triangles()
    uv = mesh.uv_layers.active.data
    for tri in mesh.loop_triangles:
        a,b,c = [uv[i].uv for i in tri.loops]
        assert tri.area>0 and abs((b-a).cross(c-a))>1e-8, name+' collapsed triangle'
    print('TCE_INFILL_OK',name,'triangles',len(mesh.loop_triangles))
