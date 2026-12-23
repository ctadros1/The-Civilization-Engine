"""Blender 5.2.3: author normalized reusable modules, never a particular settlement."""
import bpy
import bmesh
import json
import math
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / 'export'
OUT.mkdir(parents=True, exist_ok=True)
random.seed(2401)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.context.scene.unit_settings.system = 'METRIC'
bpy.context.scene.unit_settings.scale_length = 1.0

def material(name, color):
    result = bpy.data.materials.new(name)
    result.diffuse_color = (*color, 1)
    return result

wood = material('TimberMaterial', (.20, .095, .035))
earth = material('EarthWallMaterial', (.52, .34, .17))
straw = material('ThatchMaterial', (.48, .34, .11))
stone = material('StoneMaterial', (.22, .20, .17))
modules = []

def cylinder(name, radius, depth, location=(0,0,0), rotation=(0,0,0), mat=wood, vertices=12):
    bpy.ops.mesh.primitive_cylinder_add(vertices=vertices, radius=radius, depth=depth, location=location, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    obj.data.materials.append(mat)
    return obj

def cube(name, size, location=(0,0,0), mat=earth):
    bpy.ops.mesh.primitive_cube_add(size=1, location=location)
    obj = bpy.context.object
    obj.name = name
    obj.scale = size
    obj.data.materials.append(mat)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return obj

def finish(name, objects):
    for existing in bpy.context.scene.objects: existing.select_set(False)
    for obj in objects: obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = name
    bpy.context.scene.cursor.location = (0,0,0)
    bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if name.startswith('Crop'):
        # Broad root-to-tip shading survives distance without texture alpha overdraw.
        colors = obj.data.color_attributes.new(name='PlantShade', type='FLOAT_COLOR', domain='POINT')
        height = max(vertex.co.z for vertex in obj.data.vertices)
        for vertex, color in zip(obj.data.vertices, colors.data):
            shade = .60 + .40 * vertex.co.z / max(height, .01)
            color.color = (shade, shade, shade, 1)
    infill = name in ('FlushInfill','EarthReturn','FlushGable')
    if not infill and not name.startswith(('Thatch', 'Crop', 'Wattle')):
        bevel = obj.modifiers.new('Worked edges', 'BEVEL')
        bevel.width = .009
        bevel.segments = 1
        bpy.ops.object.modifier_apply(modifier=bevel.name)
    if infill or name.startswith('Crop') or name == 'GablePanel':
        # Give thin faces (awns, blades and bevels) a valid tangent frame.
        mesh = obj.data
        uv = mesh.uv_layers.active or mesh.uv_layers.new(name='PanelUV' if infill or name == 'GablePanel' else 'PlantUV')
        for face in mesh.polygons:
            points = [mesh.vertices[i].co for i in face.vertices]
            along = max((p-points[0] for p in points[1:]), key=lambda v: v.length_squared).normalized()
            across = face.normal.cross(along).normalized()
            projected = [((p-points[0]).dot(along), (p-points[0]).dot(across)) for p in points]
            lo = [min(v[i] for v in projected) for i in (0,1)]
            span = [max(v[i] for v in projected)-lo[i] for i in (0,1)]
            for loop, (u,v) in zip(face.loop_indices, projected):
                uv.data[loop].uv = ((u-lo[0])/span[0], (v-lo[1])/span[1])
    modules.append(obj)
    bpy.ops.export_scene.fbx(filepath=str(OUT / (name + '.fbx')), use_selection=True,
        object_types={'MESH'}, axis_forward='X', axis_up='Z', apply_unit_scale=True,
        bake_anim=False, add_leaf_bones=False, use_mesh_modifiers=True, mesh_smooth_type='FACE')
    obj.hide_set(True)

finish('TimberPost', [cylinder('Hand-hewn post', .5, 1, vertices=10)])
finish('TimberBeam', [cylinder('Hand-hewn beam', .5, 1, rotation=(0,math.pi/2,0), vertices=10)])

def wattle():
    # One metre square in a nominal 5 cm core. Even counts keep the weave in
    # phase across copies. The observer fits copies into each exposed strip.
    vertices, faces, mapping = [], [], []
    def rod(path, upright, radius):
        sides = 8
        first = len(vertices)
        ring = [(math.cos(i*math.tau/sides), math.sin(i*math.tau/sides)) for i in range(sides)]
        for j, (x,y,z) in enumerate(path):
            start = len(vertices)
            for a,b in ring:
                vertices.append((x+radius*a,y+radius*b/.05,z) if upright
                                else (x,y+radius*a/.05,z+radius*b))
            if j:
                u, v = (j-1)/(len(path)-1), j/(len(path)-1)
                for i in range(sides):
                    p, q = start+i, start+(i+1)%sides
                    faces.append((p-sides,q-sides,q,p))
                    lo, hi = i/sides, (i+1)/sides
                    mapping.append(((u,lo),(u,hi),(v,hi),(v,lo)))
        for start, order in [(first, reversed(range(sides))), (start, range(sides))]:
            ids = list(order)
            faces.append(tuple(start+i for i in ids))
            mapping.append([(.5+.5*ring[i][0], .5+.5*ring[i][1]) for i in ids])

    for column in range(6):
        x = (column+.5)/6-.5
        rod([(x,0,-.5),(x,0,.5)], True, .011)
    for row in range(26):
        radius = .0066+.0004*math.sin(row*2.4)
        path = []
        for step in range(25):
            u = step/24
            bend = (-1)**row * math.sin(6*math.pi*u)
            drift = .003*math.sin(math.tau*u)*math.cos(math.tau*u+row)
            path.append((u-.5, (.0105+radius)/.05*bend, (row+.5)/26-.5+drift))
        rod(path, False, radius)
    mesh = bpy.data.meshes.new('Interlaced rods')
    mesh.from_pydata(vertices, [], faces)
    uv = mesh.uv_layers.new(name='RodUV')
    for face, coords in zip(mesh.polygons, mapping, strict=True):
        for loop, coord in zip(face.loop_indices, coords, strict=True):
            uv.data[loop].uv = coord
    mesh.materials.append(wood)
    obj = bpy.data.objects.new('Weave', mesh)
    bpy.context.collection.objects.link(obj)
    return obj

finish('WattlePanel',[wattle()])
finish('DaubPanel',[cube('Earth infill',(1,1,1))])

# Flush joints between adjacent pieces of plaster. A return is the
# same coating folded over the opening, with only its +Z edge rounded.
# Runtime fits its depth to the actual wall and rotates +Z into the void.
def earth_profile(name, profile):
    verts=[(x,y,z) for x in (-.5,.5) for y,z in profile]
    count=len(profile)
    faces=[tuple(reversed(range(count))),tuple(range(count,count*2))]
    for i in range(count):
        j=(i+1)%count
        faces.append((i,j,j+count,i+count))
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(verts,[],faces)
    mesh.materials.append(earth)
    obj=bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    finish(name,[obj])

earth_profile('FlushInfill',[(-.5,-.5),(.5,-.5),(.5,.5),(-.5,.5)])
arc=[(.30+.20*math.cos(i*math.pi/10),.30+.20*math.sin(i*math.pi/10)) for i in range(6)]
earth_profile('EarthReturn',[(-.5,-.5),(.5,-.5)]+arc+[(-y,z) for y,z in reversed(arc)])

def roof(name, angle):
    # A continuous revolved skin, including the underside and eave thickness. The old
    # independent courses left slits. Runtime fits this envelope outside actual rafters.
    steps=round(128*angle/(2*math.pi)); full=math.isclose(angle,2*math.pi)
    # Each lift folds back over the one below. Leave a narrow strip of UVs
    # for the exposed ends of the reeds, including the eave return.
    profile=[(.5,-.5,0)]
    for ring in range(1,12):
        # Irregular courses, with smaller laps close to the apex.
        t=(ring+.17*math.sin(2.11*ring))/12
        # A slight outward bow keeps successive valleys off a single straight
        # line when the exposed cut face is triangulated during FBX import.
        r=.5*(1-t)+.002*math.sin(math.pi*t)
        lap=(.005+.0015*math.cos(1.61*ring))*(1-.62*t)
        v=ring/12
        profile.extend([(r,t-.5,v-.012),(r+lap,t-.5-.55*lap,v-.006),
                        (r+lap,t-.5+.65*lap,v)])
    profile.extend([(0,.5,1),(0,.48,1),(.485,-.52,-.024)])
    vertices=[]; rows=[]; faces=[]; face_uv=[]
    for k,(radius,z,v) in enumerate(profile):
        row=[]
        # Refine only the two sides of the rim. Four shorter chords
        # between each pair of original corners leave the folds alone.
        rim=k in (0,len(profile)-1)
        count=steps*4 if rim else steps
        for j in range(1 if radius==0 else count+int(not full)):
            a=angle*j/count; row.append(len(vertices))
            # Slide each bundle along the slope. Use the same phase throughout
            # a fold and at both faces of the eave. Rotated wedges meet exactly.
            phase=0 if k==len(profile)-1 else (k+2)//3
            q=math.tau*(j%32)/32 if rim else math.tau*(j%8)/8
            drift=(.005*math.sin(q+phase*2.3)+.003*math.sin(3*q+phase*.8))
            drift*=max(0,1-phase/12) if radius else 0
            if rim:
                # The original eight corners per sector remain contact
                # anchors. Carry each shorter bundle through the return.
                drift+=math.sin(4*q)*(.0028*math.sin(7*q)+.0022*math.cos(9*q)+.0018*math.sin(2*q))
                drift=max(-.008,min(.008,drift))
            r=radius-.5*drift
            vertices.append((math.cos(a)*r,math.sin(a)*r,z+drift))
        rows.append(row)
    for k,row in enumerate(rows):
        following=rows[(k+1)%len(rows)]
        if len(row)==len(following)==1: continue
        if k==0:
            # Stitch each group of four to the original folded course.
            # Split the fan at its midpoint so no long diagonal
            # crosses an irregular reed end.
            for j in range(steps):
                base=4*j
                ends=[row[(base+n)%len(row)] for n in range(5)]
                left,right=following[j],following[(j+1)%len(following)]
                coords={v:((base+n)/512,0.) for n,v in enumerate(ends)}
                coords[left]=(j/128,profile[1][2])
                coords[right]=((j+1)/128,profile[1][2])
                for n in range(4):
                    tri=[ends[n],ends[n+1],left if n<2 else right]
                    faces.append(tri);face_uv.append([coords[i] for i in tri])
                tri=[ends[2],right,left]
                faces.append(tri);face_uv.append([coords[i] for i in tri])
            continue
        count=steps*4 if k>=len(rows)-2 else steps
        for j in range(count):
            u0=angle*j/count/math.tau;u1=angle*(j+1)/count/math.tau
            indices=[row[j%len(row)],row[(j+1)%len(row)],
                     following[(j+1)%len(following)],following[j%len(following)]]
            uv=[(u0,profile[k][2]),(u1,profile[k][2]),
                (u1,profile[(k+1)%len(rows)][2]),(u0,profile[(k+1)%len(rows)][2])]
            unique=[]; coords=[]
            for index,coord in zip(indices,uv):
                if index not in unique: unique.append(index);coords.append(coord)
            faces.append(unique);face_uv.append(coords)
    if not full:
        for j in (0,-1):
            faces.append([row[j] for row in rows])
            face_uv.append([(math.hypot(x,y),z+.5) for x,y,z in
                            (vertices[row[j]] for row in rows)])
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(vertices,[],faces); mesh.materials.append(straw)
    layer=mesh.uv_layers.new(name='RoofCourseUV')
    for polygon,coords in zip(mesh.polygons,face_uv):
        polygon.use_smooth=True
        for index,coord in zip(polygon.loop_indices,coords): layer.data[index].uv=coord
    bm=bmesh.new();bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    if any(not edge.is_manifold for edge in bm.edges): raise RuntimeError(name+' has an open roof skin')
    bm.to_mesh(mesh);bm.free()
    # Analytic profile normals agree across rotated wedge boundaries. Averaging a
    # wedge's cut face into the outer skin made partial roofs look like umbrellas.
    radial_normals=[]
    for k,(radius,z,_) in enumerate(profile):
        previous=profile[(k-1)%len(profile)];following=profile[(k+1)%len(profile)]
        before=(z-previous[1],previous[0]-radius)
        after=(following[1]-z,radius-following[0])
        before_length=math.hypot(*before);after_length=math.hypot(*after)
        nr=before[0]/before_length+after[0]/after_length
        nz=before[1]/before_length+after[1]/after_length
        if k<len(profile)-3:
            # Combed stems bridge the fold. Keep a small part of the local
            # roll on top of the nominal pitch, even on the eave return.
            # The unmodified bisector tilted up to 41 degrees from the
            # pitch even with the old bias, striping shading and snowfall.
            nr=1+.07*nr
            nz=.5+.07*nz
        radial_normals.append((nr,nz))
    vertex_row={index:k for k,row in enumerate(rows) for index in row}
    normals=[]
    for polygon in mesh.polygons:
        cut=not full and polygon.index>=len(faces)-2
        for index in polygon.loop_indices:
            vertex=mesh.vertices[mesh.loops[index].vertex_index]
            k=vertex_row[vertex.index];nr,nz=radial_normals[k]
            theta=math.atan2(vertex.co.y,vertex.co.x)
            normals.append(tuple(polygon.normal) if cut else
                           (0,0,1 if k==len(profile)-3 else -1) if profile[k][0]==0 else
                           (nr*math.cos(theta),nr*math.sin(theta),nz))
    mesh.normals_split_custom_set(normals)
    obj=bpy.data.objects.new(name,mesh); bpy.context.collection.objects.link(obj)
    finish(name,[obj])

roof('ThatchCone',2*math.pi)
roof('ThatchWedge',2*math.pi/16)


def thatch_crown():
    """Fold the last bundles across the convergence of the rafters.

    Pivot at the fitted skin apex. With Z scaled by diameter * tan(pitch)
    the skirt seats on z = -radius in these coordinates.
    """
    # Outside the cone through the fold, inside it at the return. The
    # downward turn at the rim masks the seam from below the eave.
    profile = [(0,-.43),(.37,-.43),(.429,-.466),(.492,-.448),
               (.494,-.417),(.411,-.315),(.334,-.218),(.237,-.107),
               (.175,-.027),(.145,.011),(.123,.032),(.071,.079),(0,.099)]
    count = 64
    vertices, rings, faces, coords = [], [], [], []
    for k,(radius,z) in enumerate(profile):
        ring = []
        for j in range(count if radius else 1):
            angle = math.tau*j/count
            # Keep the long ridges continuous through the turned edge.
            fold = .015*math.sin(9*angle+.4)+.008*math.cos(19*angle)+.009*math.sin(5*angle)
            r = radius*(1+fold)
            drift = fold*.42 if 2 <= k <= 4 else 0
            ring.append(len(vertices))
            vertices.append((r*math.cos(angle),r*math.sin(angle),z-drift))
        rings.append(ring)
    # Use distance along the skirt so fibres turn under the edge.
    v = 0
    for k,(a,b) in enumerate(zip(rings,rings[1:])):
        next_v = v + math.dist(profile[k],profile[k+1])
        for j in range(count):
            indices, uv = [], []
            for ring,step,height in [(a,j,v),(a,j+1,v),(b,j+1,next_v),(b,j,next_v)]:
                index = ring[step % len(ring)]
                if index in indices:
                    continue
                indices.append(index)
                uv.append(((step if len(ring)>1 else j+.5)/count,height))
            faces.append(indices)
            coords.append(uv)
        v = next_v
    mesh = bpy.data.meshes.new('ThatchCrown')
    mesh.from_pydata(vertices, [], faces)
    mesh.materials.append(straw)
    layer = mesh.uv_layers.new(name='BundleUV')
    for face,uv in zip(mesh.polygons,coords):
        face.use_smooth = True
        for index,point in zip(face.loop_indices,uv):
            layer.data[index].uv = point
    obj = bpy.data.objects.new('ThatchCrown',mesh)
    bpy.context.collection.objects.link(obj)
    finish('ThatchCrown',[obj])


thatch_crown()
finish('EarthFloor',[cylinder('Beaten earth',.5,.02,mat=earth,vertices=48)])
finish('HearthBowl',[cylinder('Stone hearth',.5,1,mat=stone,vertices=12)])
finish('Plank',[cube('Worked plank',(1,1,1),mat=wood)])

# Normalized surfaces and fittings used by every frame program. Layout remains in Rust.
def pitched_straw(name, eave):
    # One continuous mat, no internal end faces between courses. Leave
    # the ridge straight for the fold. Pull the eave back locally by up
    # to 0.5% of slope length without enlarging the paid footprint.
    # Upper courses meet along a straight joint. Only the exposed eave
    # needs a high-resolution irregular silhouette.
    nx,ny=(9,8) if eave else (1,1)
    vertices=[]
    faces=[]
    for z in (-.5,.5):
        for j in range(ny+1):
            y=j/ny
            tip=.00245*(1-math.cos(math.tau*3*y))*(.7+.3*math.sin(math.tau*2*y))
            for i in range(nx+1):
                vertices.append((i/nx-.5+(tip if eave and i==0 else 0),y-.5,z))
    stride=nx+1
    top=stride*(ny+1)
    for j in range(ny):
        for i in range(nx):
            p=j*stride+i
            cell=(p,p+1,p+1+stride,p+stride)
            faces.append(tuple(reversed(cell)))
            faces.append(tuple(top+k for k in cell))
    border=(list(range(nx))+[j*stride+nx for j in range(ny)]+
            list(range(top-1,top-nx-1,-1))+[j*stride for j in range(ny,0,-1)])
    for a,b in zip(border,border[1:]+border[:1]):
        faces.append((a,b,b+top,a+top))
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(vertices,[],faces)
    mesh.materials.append(straw)
    obj=bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    return obj

for name, eave in [('ThatchPanel', True), ('ThatchCourse', False)]:
    panel=pitched_straw(name, eave)
    layer=panel.data.uv_layers.new(name='RoofUV')
    # End grain and gable returns need their own axes. Values above 2 in U
    # mark thickness coordinates for the material, separate from the top.
    for polygon in panel.data.polygons:
        for index in polygon.loop_indices:
            point=panel.data.vertices[panel.data.loops[index].vertex_index].co
            if abs(polygon.normal.y)>.9:
                uv=(3.5+point.z,point.x+.5)
            elif abs(polygon.normal.x)>.9:
                uv=(6.5+point.y,point.z+.5)
            else:
                uv=(point.y+.5,point.x+.5)
            layer.data[index].uv=uv
    finish(name,[panel])

def folded_straw():
    # A continuous bundle over the two meeting cut faces. X spans
    # +/-1.75 half-thicknesses / sin(pitch), Z is in half-thicknesses
    # / cos(pitch). The finished slope in these units is 1 - 1.75 |t|.
    # Keep the same end profile at each bay boundary.
    steps, spans = 20, 32
    verts, faces, coords = [], [], []
    for k in range(spans+1):
        y=k/spans
        wave=.006*math.sin(7*math.tau*y)+.010*math.sin(3*math.tau*y)
        for j in range(steps+1):
            t=2*j/steps-1
            top=1.31-1.75*math.sqrt(t*t+.012)+wave*(.5+abs(t))
            bottom=-.18-1.00*abs(t)
            x=.5*t*(1+.55*wave)
            verts.extend([(x,y-.5,top),(x,y-.5,bottom)])
    def quad(a,b,c,d,uv):
        faces.append((a,b,c,d))
        coords.append(uv)
    stride=2*(steps+1)
    for k in range(spans):
        u,v=k/spans,(k+1)/spans
        for j in range(steps):
            a=k*stride+2*j
            b=a+stride
            lo,hi=j/steps,(j+1)/steps
            quad(a,a+2,b+2,b,[(u,lo),(u,hi),(v,hi),(v,lo)])
            quad(a+1,b+1,b+3,a+3,[(u,lo),(v,lo),(v,hi),(u,hi)])
        for j,side in [(0,-1),(steps,1)]:
            a=k*stride+2*j
            b=a+stride
            ring=(a,b,b+1,a+1)
            if side>0: ring=ring[::-1]
            quad(*ring,[(verts[i][1]+.5,.25*verts[i][2]) for i in ring])
    for k in (0,spans):
        for j in range(steps):
            a=k*stride+2*j
            ring=(a,a+1,a+3,a+2)
            if k: ring=ring[::-1]
            quad(*ring,[(.48*verts[i][2],verts[i][0]+.5) for i in ring])
    mesh=bpy.data.meshes.new('ThatchFold')
    mesh.from_pydata(verts,[],faces)
    mesh.materials.append(straw)
    layer=mesh.uv_layers.new(name='FoldUV')
    for polygon,uv in zip(mesh.polygons,coords):
        polygon.use_smooth=polygon.normal.z>.1
        for index,pair in zip(polygon.loop_indices,uv):
            layer.data[index].uv=pair
    obj=bpy.data.objects.new('ThatchFold',mesh)
    bpy.context.collection.objects.link(obj)
    finish('ThatchFold',[obj])

folded_straw()
vertices=[(x,y,z) for y in (-.5,.5) for x,z in ((-.5,-1/3),(.5,-1/3),(0,2/3))]
mesh=bpy.data.meshes.new('GablePanel')
# The near triangle faces -Y. Keep the bevels and both slopes outward too.
mesh.from_pydata(vertices,[],[(0,1,2),(3,5,4),(0,3,4,1),(1,4,5,2),(2,5,3,0)])
mesh.materials.append(earth)
obj=bpy.data.objects.new('GablePanel',mesh); bpy.context.collection.objects.link(obj)
finish('GablePanel',[obj])
mesh=bpy.data.meshes.new('FlushGable')
mesh.from_pydata(vertices,[],[(0,1,2),(3,5,4),(0,3,4,1),(1,4,5,2),(2,5,3,0)])
mesh.materials.append(earth)
obj=bpy.data.objects.new('FlushGable',mesh); bpy.context.collection.objects.link(obj)
finish('FlushGable',[obj])
finish('Ladder',[cube('Rail',(1,.07,.12),(0,y,0),mat=wood) for y in (-.46,.46)]+
    [cube('Rung',(.045,1,.10),(-.45+i*.10,0,0),mat=wood) for i in range(10)])
# A bounded patch, not an Actor per plant. Morphology is selected from kernel age/work.
def cereal_blade(vertices, faces, x, y, z, angle, reach, rise, tip_fraction=.23):
    """A narrow folded blade, arching from a sheath to a drooping tip."""
    dx, dy = math.cos(angle), math.sin(angle)
    # A rendering patch is not a planting boundary. Leaves may overhang into the
    # neighbouring patch; turning them inward exposes a grid through a mature field.
    start = len(vertices)
    vertices.append((x, y, z))
    shoulder = max(.78, .5*(.98+tip_fraction))
    for t, width, elevation in ((.20,.0035,.65), (.50,.005,.98), (.78,.003,shoulder)):
        cx, cy, cz = x+dx*reach*t, y+dy*reach*t, z+rise*elevation
        ring = len(vertices)
        vertices.extend([(cx-dy*width,cy+dx*width,cz), (cx,cy,cz+.36*width),
                         (cx+dy*width,cy-dx*width,cz), (cx,cy,cz-.12*width)])
        for side in range(4):
            nxt = (side+1)%4
            if ring == start+1:
                faces.append((start,ring+nxt,ring+side))
            else:
                faces.append((ring-4+side,ring-4+nxt,ring+nxt,ring+side))
    tip = len(vertices)
    vertices.append((x+dx*reach,y+dy*reach,z+rise*tip_fraction))
    for side in range(4):
        faces.append((ring+side,ring+(side+1)%4,tip))


def emmer_ear(vertices, faces, x, y, height, angle):
    """A compressed ear with staggered bracts and awns, rooted in the culm."""
    dx, dy = math.cos(angle), math.sin(angle)
    def point(along, across, z):
        # The upper ear leans in its own plane. Both the husks and awns follow it.
        along += .15 * z
        return (x + dx * along - dy * across, y + dy * along + dx * across, height + z)

    base = len(vertices)
    vertices.append(point(0, 0, -.003))
    tiers = 7
    for rank in range(tiers):
        t = (rank + .5) / tiers
        z = .092 * t
        width = .004 + .006 * math.sin(t * math.pi)
        thickness = width * .48
        rise = .004
        ring = len(vertices)
        vertices.extend([point(width, 0, z + rise), point(0, thickness, z),
                         point(-width, 0, z - rise), point(0, -thickness, z)])
        for side in range(4):
            nxt = (side + 1) % 4
            if rank:
                faces.append((ring-4+side, ring-4+nxt, ring+nxt, ring+side))
            else:
                faces.append((base, ring+nxt, ring+side))
    tip = len(vertices)
    vertices.append(point(0, 0, .101))
    for side in range(4):
        faces.append((ring+side, ring+(side+1)%4, tip))

    # Two offset rows. Opaque triangular awns share one material and remain visible edge-on.
    for rank in range(tiers):
        t = (rank + .5) / tiers
        width = .004 + .006 * math.sin(t * math.pi)
        for side in (-1, 1):
            z = .092 * t + side * .004
            root = len(vertices)
            vertices.extend([point(side*(width-.0025), -.0012, z-.005),
                             point(side*(width-.0025), .0012, z-.005),
                             point(side*(width+.001), 0, z+.001),
                             point(side*(width+.019-.009*t), 0, z+.083)])
            a, b, c = (root, root+1, root+2) if side < 0 else (root+1, root, root+2)
            faces.extend([(a,b,root+3), (b,c,root+3), (c,a,root+3)])


def cereal_culm(x, y, height, angle, lean, cut):
    """A tapered, gently curved shoot; cutting retains its original lower shape."""
    dx, dy = math.cos(angle), math.sin(angle)

    def centre(z):
        amount = (z/height)**2 * lean
        return (x+dx*amount, y+dy*amount, z)

    top = cut if cut else height
    vertices, faces = [], []
    for level in (0, .33, .66, 1):
        z = top * level
        cx, cy, _ = centre(z)
        radius = .0035 * (1-.35*z/height)
        for side in range(5):
            a = side*math.tau/5
            vertices.append((cx+radius*math.cos(a),cy+radius*math.sin(a),z))
    faces.append(tuple(reversed(range(5))))
    for ring in range(3):
        for side in range(5):
            a, b = ring*5+side, ring*5+(side+1)%5
            faces.append((a,b,b+5,a+5))
    faces.append(tuple(range(15,20)))
    mesh=bpy.data.meshes.new('Cereal culm'); mesh.from_pydata(vertices,[],faces)
    mesh.materials.append(crop_material)
    obj=bpy.data.objects.new('Cut culm' if cut else 'Culm',mesh)
    bpy.context.collection.objects.link(obj)
    return obj, centre


def planting_sites():
    """Spread sites over the repeating patch, including its four seams."""
    rng = random.Random(2457)
    sites = []
    def clearance(candidate):
        x, y = candidate
        def wrapped(d):
            return min(abs(d), 1-abs(d))
        return min((wrapped(x-u)**2 + wrapped(y-v)**2 for u,v in sites), default=1)
    for _ in range(64):
        candidates = [(rng.uniform(-.48,.48), rng.uniform(-.48,.48)) for _ in range(48)]
        sites.append(max(candidates, key=clearance))
    return sites


crop_material = material('CropMaterial', (.12,.27,.045))
sites = planting_sites()
for name in ('CropSeedlings', 'CropLeafy', 'CropClump', 'CropStubble'):
    crop_parts=[]; leaf_vertices=[]; leaf_faces=[]; ear_vertices=[]; ear_faces=[]
    # Reuse the planting sites through growth and reaping. The insertion
    # order is independent of both axes so height does not trace a row.
    for i,(x,y) in enumerate(sites):
        angle=i*math.pi*(3-math.sqrt(5))
        if name != 'CropSeedlings':
            # Main shoot and two shorter tillers share one planting site. Their count
            # is a bounded visual approximation, not simulated density or extra yield.
            for shoot in range(3):
                direction=angle+shoot*math.tau/3
                root_x=x+.006*math.cos(direction) if shoot else x
                root_y=y+.006*math.sin(direction) if shoot else y
                height=(.72+.10*((i*37)%17)/16)*(1-.10*shoot)
                lean=.018+.018*shoot+.014*((i*13)%11)/10
                cut=(.10+.04*((i*11+shoot*3)%13)/12) if name=='CropStubble' else 0
                stem, centre=cereal_culm(root_x,root_y,height,direction,lean,cut)
                crop_parts.append(stem)
                if cut:
                    continue
                if name == 'CropClump':
                    tx,ty,tz=centre(height)
                    emmer_ear(ear_vertices,ear_faces,tx,ty,tz,direction)
                # Each blade stays attached to the corresponding curved culm.
                for rank, level in enumerate((.27,.49,.72)):
                    lx,ly,lz=centre(height*level)
                    cereal_blade(leaf_vertices,leaf_faces,lx,ly,lz,
                        direction+rank*math.pi+.16*math.sin(i+rank),
                        .18-.025*rank+.015*math.sin(i+shoot), .08+.015*math.cos(i+rank))
            continue
        # A young upright blade between older arching leaves. One root per site,
        # the same folded sections as an adult and no coincident back faces.
        height=.204+.036*((i*37)%17)/16
        for rank,(reach,scale,tip) in enumerate(((.124,.64,.37),(.092,.86,.65),(.043,1.,.91))):
            direction=angle+rank*2.66+.22*math.sin(i+rank)
            cereal_blade(leaf_vertices,leaf_faces,x,y,0,direction,
                         reach*(1+.12*math.cos(3*i+rank)),height*scale,tip)
    if leaf_vertices:
        mesh=bpy.data.meshes.new(name+'Leaves');mesh.from_pydata(leaf_vertices,[],leaf_faces)
        mesh.materials.append(crop_material)
        leaves=bpy.data.objects.new(name+'Leaves',mesh);bpy.context.collection.objects.link(leaves)
        crop_parts.append(leaves)
    if ear_vertices:
        mesh=bpy.data.meshes.new('Emmer ears'); mesh.from_pydata(ear_vertices,[],ear_faces)
        mesh.materials.append(crop_material)
        ears=bpy.data.objects.new('Emmer ears',mesh); bpy.context.collection.objects.link(ears)
        crop_parts.append(ears)
    finish(name,crop_parts)

for obj in modules: obj.hide_set(False)
bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / 'vernacular-kit.blend'))
manifest={'version':1,'blender':bpy.app.version_string,'nominal_unit_metres':1,
          'origin':'module centre; roof wedges rotate around full-cone centre',
          'modules':[{'name':obj.name,'file':'export/'+obj.name+'.fbx',
                      'vertices':len(obj.data.vertices),'polygons':len(obj.data.polygons)} for obj in modules]}
(ROOT/'kit.json').write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')
print('TCE_KIT_OK',len(modules))
