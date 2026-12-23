"""Reimport WattlePanel.fbx with Blender and check both sides of every crossing."""
import bmesh
import bpy
import math
import sys
from pathlib import Path
from mathutils.bvhtree import BVHTree

root = Path(sys.argv[sys.argv.index('--')+1]) if '--' in sys.argv else Path(__file__).resolve().parent/'export'
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.fbx(filepath=str(root/'WattlePanel.fbx'))
obj, = [o for o in bpy.context.scene.objects if o.type == 'MESH']
mesh = obj.data
mesh.transform(obj.matrix_world)
mesh.calc_loop_triangles()
uv = mesh.uv_layers.active.data
for tri in mesh.loop_triangles:
    a,b,c = [uv[i].uv for i in tri.loops]
    assert tri.area > 0 and abs((b-a).cross(c-a)) > 1e-7
bm = bmesh.new()
bm.from_mesh(mesh)
assert all(e.is_manifold and e.is_contiguous for e in bm.edges)
assert bm.calc_volume(signed=True) > 0
for axis, count in [(0, 26), (2, 6)]:
    def seam(sign):
        return sorted(tuple(round(c,5) for i,c in enumerate(v.co) if i != axis)
                      for v in bm.verts if abs(v.co[axis]-.5*sign)<1e-5)
    assert len(seam(1)) == count*8 and seam(1) == seam(-1)
assert all(max(map(abs,v.co)) <= .50001 for v in bm.verts)
tree = BVHTree.FromBMesh(bm)
for row in range(26):
    for col in range(6):
        u = (col+.5)/6
        z = (row+.5)/26-.5+.003*math.sin(math.tau*u)*math.cos(math.tau*u+row)
        sign = (-1)**(row+col)
        front = tree.ray_cast((u-.5,sign,z),(0,-sign,0))[0]
        back = tree.ray_cast((u-.5,-sign,z),(0,sign,0))[0]
        assert .45 < sign*front.y < .5 and abs(sign*back.y+.22)<.001, (row,col,front,back)
bm.free()
print('TCE_WATTLE_OK crossings=156 seams=2 closed=1 uv=1 triangles=', len(mesh.loop_triangles))
