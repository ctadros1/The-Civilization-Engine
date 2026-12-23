"""Re-import exported FBX roofs and test their surface coverage and UVs in Blender."""
import bmesh
import bpy
import math
import sys
from pathlib import Path
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

root = Path(sys.argv[sys.argv.index('--')+1]) if '--' in sys.argv else Path(__file__).resolve().parent/'export'
cone_normals={}
cone_uv={}
sector_uv_checks=0
for name, angle in [('ThatchCone',2*math.pi),('ThatchWedge',2*math.pi/16)]:
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete(use_global=False)
    bpy.ops.import_scene.fbx(filepath=str(root/(name+'.fbx')))
    obj = next(obj for obj in bpy.context.scene.objects if obj.type=='MESH')
    bpy.context.view_layer.objects.active=obj
    bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
    mesh=obj.data
    assert mesh.uv_layers.active, name+' has no UVs'
    uv=[tuple(item.uv) for item in mesh.uv_layers.active.data]
    assert max(u for u,v in uv)-min(u for u,v in uv) >= angle/(2*math.pi)-1e-5
    assert max(v for u,v in uv)-min(v for u,v in uv) >= .99
    eaves=[v.co.z for v in mesh.vertices if math.hypot(v.co.x,v.co.y)>.49]
    assert .005<max(eaves)-min(eaves)<.02, (name,'eave variation')
    # Import both rings. The underside has to follow the exposed tips,
    # including all three intervening corners of each old chord.
    count=round(512*angle/math.tau)
    rim={}; back={}
    for vertex in mesh.vertices:
        x,y,z=vertex.co
        radius=math.hypot(x,y)
        if radius<.48: continue
        slot=round(math.atan2(y,x)*512/math.tau)%512
        (rim if radius>.49 else back)[slot]=(radius,z)
    assert set(rim)==set(back)==set(range(min(512,count+1))), (name,'eave samples')
    for slot,(r,z) in rim.items():
        inner,base=back[slot]
        assert abs(r-inner-.015)<1e-5 and abs(z-base-.02)<1e-5
        assert abs(z+.5)<=.00801 and abs(z+2*r-.5)<1e-5
        if slot%4==0:
            q=slot*math.tau/32
            assert abs(z+.5-.005*math.sin(q)-.003*math.sin(3*q))<1e-5
    print('TCE_EAVE_OK',name,'corners='+str(len(rim)),flush=True)
    mesh.calc_loop_triangles()
    for tri in mesh.loop_triangles:
        a,b,c=(Vector(uv[i]) for i in tri.loops)
        assert abs((b-a).cross(c-a))>1e-8, (name,'collapsed roof UV',tri.index)
    if name=='ThatchCone':
        full=KDTree(len(mesh.vertices))
        for v in mesh.vertices:
            full.insert(v.co,v.index)
        full.balance()
    else:
        for sector in range(16):
            rotation=Matrix.Rotation(angle*sector,3,'Z')
            for v in mesh.vertices:
                assert full.find(rotation@v.co)[2]<1e-5, ('progress differs from complete roof',sector,v.index)
        print('TCE_ROOF_SECTORS_OK sectors=16 eave_delta=%.5f' % (max(eaves)-min(eaves)),flush=True)
    matched=0
    peak_roll=0
    outer_corners=0
    for polygon in mesh.polygons:
        for index in polygon.loop_indices:
            point=mesh.vertices[mesh.loops[index].vertex_index].co
            key=tuple(round(value,5) for value in point)
            normal=mesh.corner_normals[index].vector.copy()
            # Outer folds only. The underside, ridge, eave and vertical cut
            # faces each have their own intentional change of direction.
            radius=math.hypot(point.x,point.y)
            if radius>.01 and -.47<point.z<.49:
                pitch=Vector((point.x/radius,point.y/radius,.5)).normalized()
                if abs(polygon.normal.dot(pitch))>.01:
                    outer_corners+=1
                    # The material reconstructs radial runs from the turn and
                    # downslope coordinate. Check both at every shared fold.
                    u,v=uv[index]
                    if name=='ThatchCone':
                        cone_uv.setdefault(mesh.loops[index].vertex_index,[]).append((u,v))
                    else:
                        for sector in range(16):
                            turn=u+sector/16
                            target=Matrix.Rotation(angle*sector,3,'Z')@point
                            vertex=full.find(target)[1]
                            assert any(abs(math.remainder(turn-x,1))<1e-5 and abs(v-y)<1e-5
                                       for x,y in cone_uv[vertex]), ('bundle seam',sector,index,u,v)
                            sector_uv_checks+=1
                    peak_roll=max(peak_roll, math.degrees(normal.angle(pitch)))
            if name=='ThatchCone':
                cone_normals.setdefault(key,[]).append(normal)
            elif key in cone_normals:
                # Cut faces have normals parallel to the azimuthal tangent; ignore them.
                theta=math.atan2(point.y,point.x)
                tangent=Vector((-math.sin(theta),math.cos(theta),0))
                if abs(normal.dot(tangent))<.9:
                    assert max(normal.dot(other) for other in cone_normals[key])>.999, (name,'wedge shading seam',key)
                    matched+=1
    # Eleven folds with three rows each. The five triangles joining
    # each refined span to the first fold add four more fold corners.
    assert outer_corners==(11*3*4+4)*round(128*angle/math.tau), (name,'missing outer normals',outer_corners)
    print('TCE_ROOF_ROLL', name, 'samples=%d max_degrees=%.2f' %
          (outer_corners,peak_roll),flush=True)
    assert 1<peak_roll<6, (name,'fold overwhelms pitch or is flat',peak_roll)
    if name=='ThatchWedge':
        assert matched>500, 'too few shared cone/wedge normals checked'
        assert sector_uv_checks==outer_corners*16
        print('TCE_ROOF_BUNDLES_OK corners='+str(sector_uv_checks),flush=True)
        print('TCE_ROOF_NORMALS_OK matched='+str(matched),flush=True)
    bm=bmesh.new();bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm,verts=list(bm.verts),dist=1e-6)
    assert all(edge.is_manifold for edge in bm.edges), name+' is not a closed skin'
    assert all(face.calc_area()>1e-10 for face in bm.faces), name+' has a degenerate face'
    tree=BVHTree.FromBMesh(bm)
    samples=0
    # Cast inward from the ideal roof exterior through every course and angular segment.
    for j in range(131):
        theta=angle*(j+.5)/131
        for k in range(97):
            t=(k+.5)/97; radius=.5*(1-t)
            point=Vector((math.cos(theta)*radius,math.sin(theta)*radius,t-.5))
            normal=Vector((math.cos(theta),math.sin(theta),.5)).normalized()
            hit,_,_,distance=tree.ray_cast(point+normal*.1,-normal,.15)
            assert hit is not None and .085<distance<.11, (name,'uncovered roof',theta,t,distance)
            samples+=1
    bm.free()
    print('TCE_ROOF_SOURCE_OK',name,'closed=1','UV=1','coverage_rays='+str(samples),flush=True)

# The covering must turn back into the cone all the way around the rim.
# Runtime scales height by tan(pitch), so this test is in pitch-normalized space.
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.ops.import_scene.fbx(filepath=str(root/'ThatchCrown.fbx'))
obj, = [item for item in bpy.context.scene.objects if item.type=='MESH']
bpy.context.view_layer.objects.active=obj
bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
mesh=obj.data
mesh.calc_loop_triangles()
assert len(mesh.loop_triangles)<=1500
uv=mesh.uv_layers.active.data
for tri in mesh.loop_triangles:
    a,b,c=(uv[i].uv for i in tri.loops)
    assert abs((b-a).cross(c-a))>1e-8, ('collapsed crown UV',tri.index)
bm=bmesh.new()
bm.from_mesh(mesh)
bmesh.ops.remove_doubles(bm,verts=list(bm.verts),dist=1e-6)
assert all(edge.is_manifold and edge.is_contiguous for edge in bm.edges)
assert bm.calc_volume(signed=True)>0
tree=BVHTree.FromBMesh(bm)
for j in range(256):
    theta=(j+.5)*math.tau/256
    radial=Vector((math.cos(theta),math.sin(theta),0))
    for radius in (.001,.08,.22,.38,.42):
        point=radial*radius
        top,normal,_,_=tree.ray_cast(point+Vector((0,0,1)),Vector((0,0,-1)),2)
        bottom,_,_,_=tree.ray_cast(point-Vector((0,0,1)),Vector((0,0,1)),2)
        assert top and bottom and normal.z>0, ('open crown',theta,radius)
        assert bottom.z < -radius < top.z-.016, ('crown misses cone',theta,radius)
        assert top.z < .15-radius+.015, ('excess crown height',theta,radius)
bm.free()
print('TCE_ROOF_CROWN_OK closed=1 rays=2560 triangles='+str(len(mesh.loop_triangles)),flush=True)

# Frame grammar pitches local X; straw fibres (texture V) must follow that slope.
# Inspect exported triangles, rather than trusting the generator's UV assignment.
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.ops.import_scene.fbx(filepath=str(root/'ThatchPanel.fbx'))
obj=next(obj for obj in bpy.context.scene.objects if obj.type=='MESH')
bpy.context.view_layer.objects.active=obj
bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
mesh=obj.data
assert mesh.uv_layers.active, 'rectangular roof has no UVs'
mesh.calc_loop_triangles()
checked=0
for triangle in mesh.loop_triangles:
    if triangle.normal.z<.9: continue
    points=[mesh.vertices[index].co for index in triangle.vertices]
    uv=[mesh.uv_layers.active.data[index].uv for index in triangle.loops]
    a,b=points[1]-points[0],points[2]-points[0]
    u,v=uv[1]-uv[0],uv[2]-uv[0]
    determinant=u.x*v.y-u.y*v.x
    assert abs(determinant)>1e-7, 'roof top has degenerate texture coordinates'
    along_u=(a*v.y-b*u.y)/determinant
    along_v=(b*u.x-a*v.x)/determinant
    assert abs(along_v.normalized().x)>.999, 'thatch fibres run across the roof slope'
    assert abs(along_u.normalized().y)>.999, 'thatch tile width is not along the ridge'
    assert abs(along_u.length-1)<1e-5 and abs(along_v.length-1)<1e-5, 'roof UV scale differs across courses'
    assert max(p.y for p in points)-min(p.y for p in points)>max(p.x for p in points)-min(p.x for p in points), 'roof courses run downslope instead of across it'
    checked+=1
assert checked>=2, 'no roof exterior triangles checked'
bm=bmesh.new();bm.from_mesh(mesh)
assert all(e.is_manifold and e.is_contiguous for e in bm.edges)
assert .995<bm.calc_volume(signed=True)<=1.00001
# Exactly one skin. Disconnected strips can still pass the downward
# coverage rays while leaving visible vertical faces through the mat.
assert len(bm.verts)-len(bm.edges)+len(bm.faces)==2
for face in bm.faces:
    if abs(face.normal.x)>.9:
        assert all(abs(v.co.x)>.494 for v in face.verts), 'interior roof cut'
for side in (-.5,.5):
    assert all(abs(abs(v.co.z)-.5)<1e-5 for v in bm.verts
               if abs(v.co.y-side)<1e-5), 'bay thickness changes at boundary'
assert min(v.co.x for v in bm.verts)<-.4999
assert any(-.499<v.co.x<-.495 for v in bm.verts), 'straight eave'
tree=BVHTree.FromBMesh(bm)
for x in range(97):
    for y in range(31):
        hit,_,_,_=tree.ray_cast(Vector(((x+.5)/97-.5,(y+.5)/31-.5,1)),Vector((0,0,-1)),1)
        assert hit is not None and .45<hit.z<.55, 'rectangular roof has an uncovered course'
bm.free()
print('TCE_ROOF_PANEL_OK triangles='+str(checked)+' fibres=downslope tile_scale=uniform coverage_rays=3007',flush=True)

for tri in mesh.loop_triangles:
    uv=[mesh.uv_layers.active.data[index].uv for index in tri.loops]
    a,b=uv[1]-uv[0],uv[2]-uv[0]
    assert abs(a.x*b.y-a.y*b.x)>1e-7, 'stretched panel edge'
    tag=3 if abs(tri.normal.y)>.9 else 6 if abs(tri.normal.x)>.9 else 0
    assert all(-.02<=p.x-tag<=1.02 for p in uv), 'incorrect panel face axes'

bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
# Joining the irregular outer mat to itself leaves daylight at every seam.
# The five uphill courses must fill the whole slope to both ends, with
# texture V continuous across each join (Unreal flips V on import).
bpy.ops.import_scene.fbx(filepath=str(root/'ThatchCourse.fbx'))
obj=next(obj for obj in bpy.context.scene.objects if obj.type=='MESH')
bpy.context.view_layer.objects.active=obj
bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
mesh=obj.data
bm=bmesh.new();bm.from_mesh(mesh)
assert all(e.is_manifold and e.is_contiguous for e in bm.edges)
assert abs(bm.calc_volume(signed=True)-1)<1e-5, 'incomplete upper course'
tree=BVHTree.FromBMesh(bm)
for end in (-1,1):
    for j in range(97):
        hit=tree.ray_cast(Vector((end*.49999,(j+.5)/97-.5,1)),Vector((0,0,-1)),1)[0]
        assert hit is not None and abs(hit.z-.5)<1e-5, 'daylight at thatch join'
bm.free()
mesh.calc_loop_triangles()
assert len(mesh.loop_triangles)==12 and mesh.uv_layers.active
for tri in mesh.loop_triangles:
    for index in tri.loops:
        p=mesh.vertices[mesh.loops[index].vertex_index].co
        uv=mesh.uv_layers.active.data[index].uv
        expected=(3.5+p.z,p.x+.5) if abs(tri.normal.y)>.9 else (
            (6.5+p.y,p.z+.5) if abs(tri.normal.x)>.9 else (p.y+.5,p.x+.5))
        assert (uv-Vector(expected)).length<1e-5, 'misaligned inner course'
print('TCE_ROOF_COURSE_OK triangles=12 edge_rays=194 UV=1',flush=True)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.ops.import_scene.fbx(filepath=str(root/'ThatchFold.fbx'))
obj=next(obj for obj in bpy.context.scene.objects if obj.type=='MESH')
bpy.context.view_layer.objects.active=obj
bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
mesh=obj.data
mesh.calc_loop_triangles()
for tri in mesh.loop_triangles:
    uv=[mesh.uv_layers.active.data[i].uv for i in tri.loops]
    a,b=uv[1]-uv[0],uv[2]-uv[0]
    assert abs(a.x*b.y-a.y*b.x)>1e-7, 'degenerate fold UVs'
bm=bmesh.new()
bm.from_mesh(mesh)
assert all(e.is_manifold and e.is_contiguous for e in bm.edges)
assert bm.calc_volume(signed=True)>0
tree=BVHTree.FromBMesh(bm)
# A ray through the fold must hit above the covering's top plane
# and leave below it, including where the panel stops at the peak.
for i in range(95):
    x=(i-47)*.01
    for k in range(63):
        y=(k+.5)/63-.5
        top=tree.ray_cast(Vector((x,y,2)),Vector((0,0,-1)),4)[0]
        bottom=tree.ray_cast(Vector((x,y,-2)),Vector((0,0,1)),4)[0]
        surface=1-3.5*abs(x)
        assert top and bottom and bottom.z<surface-.12 and top.z>surface+.06, (x,y,top,bottom)
bm.free()
print('TCE_FOLD_OK closed=1 panel_edges=mapped coverage_rays=11970',flush=True)
