"""Check the exported emmer ears, common planting positions and harvest cut in Blender."""
from pathlib import Path

import bpy
from mathutils import Vector


def components(name):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    source = Path(__file__).resolve().parent / 'export' / (name + '.fbx')
    bpy.ops.import_scene.fbx(filepath=str(source))
    obj, = [obj for obj in bpy.context.selected_objects if obj.type == 'MESH']
    mesh = obj.data
    assert all(face.area > 0 for face in mesh.polygons), f'{name}: degenerate face'
    if name in ('CropClump', 'CropLeafy', 'CropStubble', 'CropSeedlings'):
        uv = mesh.uv_layers.active.data
        mesh.calc_loop_triangles()
        for tri in mesh.loop_triangles:
            a, b, c = (uv[i].uv for i in tri.loops)
            assert abs((b-a).cross(c-a)) > 1e-7, f'{name}: degenerate tangent UVs'
    neighbours = [[] for _ in mesh.vertices]
    for edge in mesh.edges:
        a, b = edge.vertices
        neighbours[a].append(b)
        neighbours[b].append(a)
    unseen = set(range(len(mesh.vertices)))
    while unseen:
        frontier = [unseen.pop()]
        points = []
        while frontier:
            index = frontier.pop()
            points.append(obj.matrix_world @ mesh.vertices[index].co)
            for other in neighbours[index]:
                if other in unseen:
                    unseen.remove(other)
                    frontier.append(other)
        yield points


def stems(parts):
    # Four five-vertex rings describe each standing or cut shoot. Compare roots,
    # not bounding-box centres, because the adult stem curves away from its root.
    result = []
    for points in parts:
        if len(points) != 20:
            continue
        rings = [sorted(points,key=lambda p:p.z)[i:i+5] for i in range(0,20,5)]
        result.append([sum(ring,Vector())/5 for ring in rings])
    return sorted(result,key=lambda rings:(round(rings[0].x,4),round(rings[0].y,4)))


headed = list(components('CropClump'))
culms = stems(headed)
ears = [points for points in headed if len(points) == 30]
awns = [points for points in headed if len(points) == 4]
assert len(culms) == len(ears) == 192
assert len(awns) == 14 * len(ears)
assert len([points for points in headed if len(points) == 14]) == 3 * len(culms)
assert all(abs(rings[0].z)<.0001 for rings in culms)
assert all(.017 < (rings[-1].xy-rings[0].xy).length < .07 for rings in culms)
assert all(max(abs(rings[0].x),abs(rings[0].y))<.5 for rings in culms)
# Roots stay inside their planting patch, but canopy must cross all four arbitrary
# rendering edges. Bending every edge plant inward creates visible two-metre seams.
for axis in ('x','y'):
    positions=[getattr(p,axis) for points in headed for p in points]
    assert -.75 < min(positions) < -.5, f'Canopy does not cross negative {axis} edge'
    assert .5 < max(positions) < .75, f'Canopy does not cross positive {axis} edge'
for blade in (points for points in headed if len(points)==14):
    base=min(blade,key=lambda p:p.z)
    # Every leaf sheath attaches at one of the three stem levels. A global tilt
    # of only the culms would pass root tests but leave the leaves floating.
    attached=False
    for rings in culms:
        fraction=base.z/rings[-1].z
        if min(abs(fraction-level) for level in (.27,.49,.72))>.0001:
            continue
        expected=rings[0].xy+(rings[-1].xy-rings[0].xy)*fraction**2
        attached |= (expected-base.xy).length < .0001
    assert attached, 'Detached blade sheath'
for stage in ('CropLeafy', 'CropStubble'):
    parts = list(components(stage))
    other = stems(parts)
    assert len(other) == len(culms)
    assert all((p[0]-q[0]).length < .0001 for p, q in zip(culms, other)), stage
    if stage == 'CropStubble':
        assert max(p[-1].z for p in other) < .141
        assert len(parts) == len(other)
        for standing,cut in zip(culms,other):
            # The harvested stem must end on its original curve at the cut height.
            fraction=cut[-1].z/standing[-1].z
            expected=standing[0].xy+(standing[-1].xy-standing[0].xy)*fraction**2
            assert (cut[-1].xy-expected).length < .0001
    else:
        assert len([points for points in parts if len(points) == 14]) == 3 * len(other)
for points in ears:
    base = min(points, key=lambda p: p.z)
    culm = min(culms, key=lambda p: (p[-1]-base).length)[-1]
    assert (base.xy-culm.xy).length < .001 and abs(base.z-culm.z) < .004
for points in awns:
    assert .081 < max(p.z for p in points)-min(p.z for p in points) < .09
seedlings = list(components('CropSeedlings'))
assert len(seedlings) == 64*3 and all(len(blade)==14 for blade in seedlings)
sites = {}
for blade in seedlings:
    root = min(blade, key=lambda p:p.z)
    assert abs(root.z) < .0001 and max(abs(root.x),abs(root.y)) < .5
    assert min((root-rings[0]).length for rings in culms) < .0001, 'Seedling root moved'
    sites.setdefault((round(root.x,5),round(root.y,5)),[]).append(max(p.z for p in blade))
assert len(sites)==64
# Check the lattice as well as individual plants. A close pair across the
# repeated edge is as conspicuous as a close pair within the patch.
def distance(a, b):
    dx, dy = (abs(x-y) for x, y in zip(a, b))
    return min(dx,1-dx)**2 + min(dy,1-dy)**2


minimum = min(distance(p,q) for p in sites for q in sites if p != q)**.5
assert minimum >= .08, f'Crowded planting sites: {minimum}'
print(f'TCE_SPACING_OK min_cm={100*minimum:.3f}')
for heights in sites.values():
    low,mid,high=sorted(heights)
    assert .12 < low < mid < high < .241
extent=[]
for axis in ('x','y','z'):
    positions=[getattr(p,axis) for blade in seedlings for p in blade]
    if axis!='z':
        assert -.65 < min(positions) < -.5 and .5 < max(positions) < .65
    extent.append(round((max(positions)-min(positions))*100,2))
print(f'TCE_SEEDLINGS_OK roots={len(sites)} blades={len(seedlings)} extent_cm={extent}')
print(f'TCE_EMMER_OK stems={len(culms)} ears={len(ears)} awns={len(awns)}')
