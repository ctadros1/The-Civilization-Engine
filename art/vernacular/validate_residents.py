"""Check the Blender exports that drive the close crowd and contact probes."""
from math import atan2, cos, exp, sin, radians
from pathlib import Path

import bpy
import bmesh


# Sample the same two knuckles as resident_grip.hlsl in local cm.
# The fingers should turn toward the slope without crossing its
# nominal plane. The thumb, wrist and heel of the palm stay put.
def finger_pose(x, y, z, strength):
    def fade(t):
        t = max(0., min(1., t / 1.6))
        return t*t*(3.-2.*t)

    spread = min(1., abs(y)/4.)
    tip = strength*(.60+.24*spread)*fade(z-7.)
    base = strength*(.44+.18*spread)*fade(z-4.2)
    for a, px, pz in ((tip, .5, 7.), (base, .1, 4.2)):
        u, v = x-px, z-pz
        x, z = px+cos(a)*u+sin(a)*v, pz+cos(a)*v-sin(a)*u
    return x, z, base+tip


def bent(x, y, z, strength):
    return finger_pose(x, y, z, strength)[:2]


def check_yoke(mesh):
    """Mirror tunic_hem.hlsl on the exported triangles at opposing arm elevations."""
    from mathutils import Vector

    def ramp(a,b,x):
        t = max(0.,min(1.,(x-a)/(b-a)))
        return t*t*(3.-2.*t)

    rest = [Vector((v.co.x,-v.co.y,v.co.z))*100. for v in mesh.vertices]
    faces = [tuple(t.vertices) for t in mesh.loop_triangles
             if any(rest[i].z>24. for i in t.vertices)]
    def area(points, face):
        a,b,c = (points[i] for i in face)
        return (b-a).cross(c-a)

    normals = [area(rest, tri) for tri in faces]
    low, high = 1., 0.
    for step in range(-12,13):
        angle = radians(step*15)
        posed = []
        for p in rest:
            x,y,z = p
            reach = (1. if y>0. else -1.)*1.85*sin(angle)
            lift = 1.6*(1.-cos(angle))
            side = (x>0.)-(x<0.)
            pinch = max(0.,min(1.,side*reach*.55+lift*.28))
            gather = .46*pinch*sin(.97*z+.49*abs(y)-.72*lift)*ramp(0.,8.,abs(x))
            pull = ramp(8.,21.,abs(y))*ramp(24.,45.,z)*(1.-ramp(49.,54.,z))
            offset = Vector((reach+side*gather,0.,lift))*pull
            if z<=24. or abs(y)<=8. or z>=54.:
                assert offset.length==0.
            high = max(high,offset.length)
            posed.append(p+offset)
        for face, normal in zip(faces,normals):
            low = min(low,area(posed,face).dot(normal)/normal.length_squared)
    print('TCE_YOKE_SWING poses=25 faces=%d max_cm=%.3f min_area=%.3f' % (len(faces),high,low))
    assert len(faces)>500 and 3.<high<3.7 and low>.2


def points(name):
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete(use_global=False)
    bpy.data.orphans_purge(do_recursive=True)
    source = Path(__file__).resolve().parent / 'export' / (name + '.fbx')
    bpy.ops.import_scene.fbx(filepath=str(source))
    obj, = [item for item in bpy.context.scene.objects if item.type == 'MESH']
    mesh = obj.data
    sleeve = name == 'WorkSleeve'
    tunic = name == 'WorkTunic'
    expected = 'StoneMaterial' if name == 'Toolstone' else 'FibreMaterial' if sleeve or tunic else 'PortraitMaterial'
    cargo = name in ('WaterSkin','WrappedLoad','SplitWood','ReedBundle')
    if cargo:
        expected = 'LoadMaterial'
    if name.startswith('Crowd'):
        expected = 'CitizenMaterial' if name=='CrowdBody' else name[5:]+'Material'
    assert len(mesh.materials) == 1 and mesh.materials[0].name == expected
    mesh.calc_loop_triangles()
    budget = 640 if cargo else 600 if sleeve or name.endswith('Hand') else 320
    if name=='LooseHair':
        budget = 6900
        assert len(mesh.vertices)==3780 and mesh.has_custom_normals
        uv = mesh.uv_layers.active.data
        for loop in mesh.loops:
            k = (loop.vertex_index%21)//3
            point = uv[loop.index].uv
            assert 1.25<point.x<1.65
            assert abs(point.y-1.82-.20*sin(radians(30*k))**2)<.0001
    if name == 'ResidentNeck':
        for uv in mesh.uv_layers.active.data:
            assert uv.uv.x < -.5 and abs(uv.uv.y-.5)<.75
    if name.startswith('Crowd'):
        budget = 44 if name=='CrowdLimb' else 92
    if tunic or sleeve:
        # Sleeve offsets use the same channels as the two thigh angles.
        # Assert every corner takes the correct branch in tunic_hem.hlsl.
        assert all((loop.uv.x > 1.5) == sleeve for loop in mesh.uv_layers.active.data)
        if tunic:
            check_yoke(mesh)
            budget = 1200
    if name.endswith('Foot'):
        budget = 560
    if name.endswith('Hand'):
        uv = mesh.uv_layers.active.data
        end = [3.8,2.4,10.4,11.2,10.6,8.8]
        fingers = [set() for _ in end]
        for face in mesh.polygons:
            tags = {int(uv[i].uv.x) for i in face.loop_indices}
            assert len(tags) == 1
            digit, = tags
            assert 0 <= digit < len(fingers)
            fingers[digit].update(face.vertices)
        for digit, group in enumerate(fingers):
            assert len(group) == 50
            top = max((obj.matrix_world @ mesh.vertices[i].co).z for i in group)
            assert abs(top*100-end[digit]) < .001
        # Sample the thumb turn in resident_grip.hlsl in centimetres.
        # Anchor the root, keep the nail outside the palm and check that
        # the fingertip sweeps toward the bent fingers on both hands.
        thumb = [(obj.matrix_world @ mesh.vertices[i].co)*100 for i in fingers[1]]
        wrist = [(obj.matrix_world @ mesh.vertices[i].co)*100 for i in fingers[0]]
        assert max(v.xy.length for v in wrist if v.z < -6.) <= 2.
        for opposition in (0.,.25,.5,.75,1.):
            tips = []
            for x,y,z in thumb:
                t = max(0.,min(1.,(z+3.6)/4.5))
                w = t*t*(3.-2.*t)*opposition
                c,s = cos(1.12*w),sin(1.12*w)
                u = .2+c*(x-.2)+s*(abs(y)-3.5)+.86*w
                v = 3.5+c*(abs(y)-3.5)-s*(x-.2)-.89*w
                assert v > 0 and (u-x)**2+(v-abs(y))**2+(.44*w)**2 < 100
                if z < -3.6 or not opposition:
                    assert abs(u-x)+abs(v-abs(y)) < 1e-5
                if z > 2.39:
                    tips.append((u,v))
            assert len(tips) == 10
            if opposition == 1.:
                assert min(u for u,v in tips) > 2.5 and max(v for u,v in tips) < 3.5
        # Check the actual exported triangle winding against the local
        # rotations used by the hand shader. Test both the working grip
        # and the thumb sweep through a bite, including intermediate poses.
        from mathutils import Quaternion, Vector
        coords = [obj.matrix_world @ v.co * 100 for v in mesh.vertices]
        # There must be real profile samples around the first moving
        # knuckle. A single straight span here pinches during a bite.
        for group in fingers[2:]:
            back = [coords[i] for i in group if coords[i].x < -.55]
            for a,b in ((3.6,4.2),(4.5,5.2),(5.5,6.4)):
                assert any(a < point.z < b for point in back), (name,a,b)

        def pose(p, digit, grip, opposition):
            x,y,z = p
            def ramp(t):
                t = max(0.,min(1.,t))
                return t*t*(3.-2.*t)

            if digit == 1:
                side = 1 if y>0 else -1
                w = ramp((z+3.6)/4.5)*opposition
                a = 1.12*w
                x,y = (.2+cos(a)*(x-.2)+sin(a)*(abs(y)-3.5)+.86*w,
                       side*(3.5+cos(a)*(abs(y)-3.5)-sin(a)*(x-.2)-.89*w))
                return Vector((x,y,z+.44*w)),Vector((0,0,1)),-side*a
            grip = min(1.,grip+opposition*(.30 if digit==5 else .16 if digit==4 else 0.))
            x,z,angle = finger_pose(x,y,z,grip)
            return Vector((x,y,z)),Vector((0,1,0)),angle

        digits = {v:d for d,group in enumerate(fingers) for v in group}
        points.digits[name] = [[tuple(round(c,3) for c in coords[i]) for i in group]
                               for group in fingers[2:]]
        lowest = 1.
        poses = [(i/20,0.) for i in range(21)]+[(.94,0.),(.34,.5)]
        for step in range(21):
            bite = step/20
            t = min(1.,max(0.,(bite-.05)/.85))
            poses.append((.31+.37*bite,t*t*(3.-2.*t)))
        for grip,opposition in poses:
            posed = [pose(v,digits[i],grip,opposition) for i,v in enumerate(coords)]
            for face in mesh.loop_triangles:
                i,j,k = face.vertices
                normal = (coords[j]-coords[i]).cross(coords[k]-coords[i])
                a,b,c = (posed[h][0] for h in (i,j,k))
                angle = sum(posed[h][2] for h in (i,j,k))/3
                rotated = Quaternion(posed[i][1],angle) @ normal
                ratio = (b-a).cross(c-a).dot(rotated)/normal.length_squared
                assert ratio > .12, (name,grip,opposition,digits[i],ratio)
                lowest = min(lowest,ratio)
        if name == 'LeftHand':
            # FbxFactory mirrors local Y. Sample the same curled vertices
            # that the portrait sees at the top of a bite.
            curled = [pose(v,digits[i],.68,1.)[0] for i,v in enumerate(coords)]
            points.bite = [Vector((p.x,-p.y,p.z)) for p in curled]
            points.facets = [tuple(t.vertices) for t in mesh.loop_triangles]
        print('TCE_GRIP_AREA',name,len(poses),lowest)
        # The two buried wrist rings shear toward the forearm. Neither
        # palm station can move. Bound local foldover in every quadrant.
        palm = fingers[0]
        base = [i for i in palm if coords[i].z < -6.]
        fixed = [i for i in palm if abs(coords[i].z+4.6)<.001]
        assert len(base)==len(fixed)==10
        # The meal probe reconstructs this entire ellipse from the ISM.
        for j in range(10):
            a = radians(j*36.)
            rim = Vector((1.6*cos(a),1.9*sin(a),-6.8))
            assert min((coords[i]-rim).length for i in base)<.001
        minimum = 1.
        for step in range(32):
            angle = radians(step*360./32.)
            draw = Vector((1.75*cos(angle),1.75*sin(angle),0.))
            def shift(i):
                v = coords[i]
                return v+draw*max(0.,min(1.,(-v.z-4.6)/2.2))
            assert max((shift(i)-coords[i]).length for i in fixed)<.0001
            for tri in mesh.loop_triangles:
                i,j,k = tri.vertices
                if i not in palm:
                    continue
                n = (coords[j]-coords[i]).cross(coords[k]-coords[i])
                area = (shift(j)-shift(i)).cross(shift(k)-shift(i))
                minimum = min(minimum,area.dot(n)/n.length_squared)
        assert minimum>.55, (name,minimum)
        print('TCE_WRIST_RANGE',name,minimum)
        # At the lips the two outer pads sit progressively farther
        # back. A roof grip may not inherit the extra meal curl.
        def pad(d,opposition):
            i = max(fingers[d],key=lambda i: (round(coords[i].z,3),coords[i].x))
            return pose(coords[i],d,.68,opposition)[0]
        assert (pad(3,1.)-pad(3,0.)).length < .0001
        assert pad(3,1.).z > pad(4,1.).z+.7 > pad(5,1.).z+1.4
        for d in (4,5):
            assert pad(d,0.).z > pad(d,1.).z+.5
        print('TCE_MEAL_CURL_OK',name,[round(pad(d,1.).z,2) for d in (3,4,5)])
        print('TCE_MEAL_THUMB_OK', name)
        print('TCE_HAND_UV_OK', name)
    if name == 'ResidentHead':
        budget = 6000
        # UV islands separate hair, eyes and skin on a single draw.
        uv = mesh.uv_layers.active.data
        regions = set()
        for face in mesh.polygons:
            slots = {int(uv[i].uv.x) for i in face.loop_indices}
            assert len(slots) == 1
            regions.update(slots)
            assert all(1.25 < uv[i].uv.y < 1.75 for i in face.loop_indices)
        knot = [mesh.vertices[loop.vertex_index].co for loop in mesh.loops
                if 1.65 < uv[loop.index].uv.x < 2.]
        assert knot and all(v.x < 0 for v in knot)
        roots = {loop.vertex_index: uv[loop.index].uv.y for loop in mesh.loops
                 if 1.25 < uv[loop.index].uv.x < 1.65}
        assert min(roots.values()) >= 1.4999 and max(roots.values()) <= 1.7001
        assert sum(y<1.501 for y in roots.values())==40
        assert sum(1.501<y<1.53 for y in roots.values())==80
        lids = {loop.vertex_index for loop in mesh.loops if .69 < uv[loop.index].uv.x < 1.}
        assert len(lids) == 2*2*9*6
        assert all(mesh.vertices[i].co.x > .075 for i in lids)
        assert regions == {0, 1, 2}
    assert len(mesh.loop_triangles) <= budget, name
    assert mesh.color_attributes and mesh.uv_layers.active, name
    bm = bmesh.new()
    bm.from_mesh(mesh)
    assert all(e.is_manifold for e in bm.edges), name
    assert all(f.calc_area() > 1e-10 for f in bm.faces), name
    if name in ('UpperLimb','LowerLimb'):
        from mathutils import Vector
        # At the overlapped joint, compare both imported fields after
        # the inverse scale on normals. Cover arms and legs separately.
        upper = name=='UpperLimb'
        assert mesh.has_custom_normals
        for width,length in (((11.5 if upper else 9.8),32.),((16.5 if upper else 13.5),39.5)):
            dots, radii = [], []
            for loop in mesh.loops:
                x,y,z = mesh.vertices[loop.vertex_index].co
                h = z-(.5 if upper else -.5)
                if (h if upper else -h)<-.001:
                    continue
                local = Vector((x*width,y*width,h*length))
                nx,ny,nz = mesh.corner_normals[loop.index].vector
                world = Vector((nx/width,ny/width,nz/length))
                dots.append(world.normalized().dot(local.normalized()))
                radii.append(local.length)
            print('TCE_JOINT',name,width,min(dots),min(radii),max(radii))
            assert min(dots)>.984
            assert min(radii)>3.2 and max(radii)<5.1
    if name == 'WaterSkin':
        # Only the closed leather body contributes to the capacity estimate.
        # The stopper and binding have their own intersecting shells.
        body = {v for v in bm.verts if v.co.z<0.}
        queue = list(body)
        while queue:
            for edge in queue.pop().link_edges:
                for point in edge.verts:
                    if point not in body:
                        body.add(point)
                        queue.append(point)
        assert len(body)==192
        volume = sum(f.calc_area()*f.normal.dot(f.calc_center_median())/3.
                     for f in bm.faces if f.verts[0] in body)
        assert abs(volume-.389)<.001, volume
        print('TCE_HIDE_VOLUME',volume)
    if tunic:
        # One closed shell from hem to collar. A separate overlapping
        # strip leaves a broken edge when the thigh lifts the fabric.
        root = min(bm.verts,key=lambda v:v.co.z)
        linked = {root}
        todo = [root]
        while todo:
            for edge in todo.pop().link_edges:
                for vertex in edge.verts:
                    if vertex not in linked:
                        linked.add(vertex)
                        todo.append(vertex)
        assert max(v.co.z for v in linked)>.54
        assert sum(v.co.z<-.10 for v in linked)==96
    if name in ('ResidentHead','ReedBundle'):
        from mathutils import Vector
        from mathutils.bvhtree import BVHTree
        # Closed parts must intersect the main surface. A manifold check
        # on the combined FBX alone misses detached and inside-out islands.
        components = []
        pending = set(bm.verts)
        while pending:
            group = {pending.pop()}
            queue = list(group)
            while queue:
                v = queue.pop()
                for edge in v.link_edges:
                    other = edge.other_vert(v)
                    if other in pending:
                        pending.remove(other)
                        queue.append(other)
                        group.add(other)
            components.append(group)
        def tree(part):
            faces = {f for v in part for f in v.link_faces}
            return BVHTree.FromPolygons([v.co for v in bm.verts],
                                        [[v.index for v in f.verts] for f in faces])

    if name=='ReedBundle':
        core, = [part for part in components if len(part)==60]
        ties = [part for part in components if len(part)==36]
        ends = [part for part in components if len(part)==6]
        assert len(components)==51 and len(ties)==2 and len(ends)==48
        hull = tree(core)
        uv = mesh.uv_layers.active.data
        for part in components:
            if part is not core:
                assert hull.overlap(tree(part)), 'loose end or tie'
            centre = {60:2.5,36:4.5,6:6.5}[len(part)]
            assert all(abs(uv[i.index].uv.x-centre)<.51
                       for v in part for i in v.link_loops)
        for sign in (-1,1):
            cuts = [max(sign*v.co.z for v in part) for part in ends]
            assert len({round(z,4) for z in cuts if z>.39})>=21
        print('TCE_REED_JOIN ties=2 ends=48')
    if name == 'ResidentHead':
        # The brow belongs to the skin. Both ridges must be part of
        # the face loft, with no separate hair islands over the eyes.
        face = max(components,key=len)
        for side in (-1,1):
            for height in (1.,1.3,1.68,2.):
                assert any(abs(v.co.z*100-height)<.001 and 2.6 < side*v.co.y*100 < 3.8
                           and v.co.x > .085 for v in face)
        assert not any(1.25 < uv[loop.index].uv.x < 2. and
                       mesh.vertices[loop.vertex_index].co.x > .075 and
                       mesh.vertices[loop.vertex_index].co.z < .025 for loop in mesh.loops)
        print('TCE_BROW_OK integrated=2')
        locks = [part for part in components if len(part) == 16]
        wisps = [part for part in components if len(part)==15]
        assert len(wisps)==18
        scalp, = [part for part in components if len(part) == 360]

        # Measure front-to-back against the exported skin. Every lid
        # needs an exposed centre, buried ends and a cut into the face.
        skin = tree(face)
        # Probe the actual exported skin, ignoring any separate dark islands.
        # At the underside of each wing the hollow must cut below a line
        # between the columella and the outer rim.
        def surface(y,z):
            hit,_,_,_ = skin.ray_cast(Vector((.2,y*.01,z*.01)),Vector((-1,0,0)))
            assert hit is not None
            return 100.*hit.x

        depths = []
        for side in (-1,1):
            inner = surface(side*.32,-4.06)
            base = surface(side*.86,-4.06)
            outer = surface(side*1.40,-4.06)
            depths.append(.5*(inner+outer)-base)
            assert .16 < depths[-1] < .55 and inner > outer
            assert surface(side*.86,-3.88) > base+.24
            assert surface(side*.86,-4.46) < base-.18
        print('TCE_NARES_OK left_cm=%.3f right_cm=%.3f' % tuple(depths))
        # Test the mesh itself, independent of shader dimples. Probe both
        # sides at the lip seam, the cheek above it and the lower jaw.
        for side in (-1,1):
            # Measure how far the muscle bulges forward of the
            # neighbouring planes at the height of the mouth.
            for radius in (4.,4.5,5.):
                depths = [surface(side*radius,h) for h in (-4.46,-6.75,-8.6)]
                ridge = depths[1]-(depths[0]+(depths[2]-depths[0])*2.29/4.14)
                assert .33 < ridge < .82, (side,radius,ridge)
                print('TCE_JAW_RIDGE side=%d radius=%.1f cm=%.3f' % (side,radius,ridge))
            corner = surface(side*2.15,-6.07)
            roll = surface(side*1.6,-6.07)-corner
            fold = surface(side*2.7,-5.34)-surface(side*2.7,-6.07)
            curve = surface(0.,-9.6)-surface(side*2.7,-9.6)
            assert .55 < roll < .8 and .32 < fold < .66, (roll,fold)
            assert 2.2 < curve < 2.85 and 9.6 < corner < 9.9, (curve,corner)
            print('TCE_CHEEK_OK side=%d roll=%.3f fold=%.3f chin=%.3f' %
                  (side,roll,fold,curve))
        margins = []
        def above_skin(v):
            hit,_,_,_ = skin.ray_cast(Vector((.2,v.co.y,v.co.z)),Vector((-1,0,0)))
            assert hit is not None
            return 100.*(v.co.x-hit.x)

        rims = [part for part in components if len(part)==54]
        assert len(rims) == 4
        for part in rims:
            assert skin.overlap(tree(part))
            ends = [above_skin(v) for v in part if abs(abs(v.co.y*100)-3.2)>1.45]
            centre = [above_skin(v) for v in part if abs(abs(v.co.y*100)-3.2)<.05]
            assert len(ends)==12 and len(centre)==6
            margins.append((round(max(ends),3),round(max(centre),3)))
        print('TCE_LID_FIT_CM',margins)
        assert all(end<0 and 0<centre<.75 for end,centre in margins), margins
        # Test imported split normals on the exposed lower rims. A
        # geometrically sealed blink can still have a black underside.
        exposed = set()
        for loop in mesh.loops:
            i = loop.vertex_index
            if i not in lids:
                continue
            x,y,z = mesh.vertices[i].co*100.
            t = (abs(y)-3.2)/1.49
            if abs(t)>.90 or z+.2-.14*t>=0. or x<=9.60-.68*t-.41*t*t-.52:
                continue
            n = mesh.corner_normals[loop.index].vector
            assert n.x>.65 and abs(n.z)<.27, (i,n)
            exposed.add(i)
        assert len(exposed)==42, len(exposed)
        print('TCE_LOWER_RIM_OK vertices=%d' % len(exposed))

        # The upper lid turns down at the lash and back up into the
        # fold. A cylinder would point almost vertically at both edges.
        hood = set()
        for loop in mesh.loops:
            i = loop.vertex_index
            if i not in lids:
                continue
            x,y,z = mesh.vertices[i].co*100.
            t = (abs(y)-3.2)/1.49
            height = z+.2-.14*t
            if abs(t)>.90 or height<=0. or x<=9.60-.68*t-.41*t*t-.52:
                continue
            n = mesh.corner_normals[loop.index].vector
            rim = (1.-t*t)**.67
            slope = (height-.60*rim)/(.018+.12*rim)
            assert n.x>.63 and -.48<n.z<.36, (i,n)
            assert -.13 < n.z/n.x-.43*slope < -.04, (i,n,slope)
            hood.add(i)
        assert len(hood)==42, len(hood)
        print('TCE_UPPER_RIM_OK vertices=%d' % len(hood))
        # Reproduce the shared lid field at the visible FBX stations.
        # Check that the two six-sided rims overlap on closure, including
        # during a downward glance. The buried corners meet inside skin.
        stations = {}
        for part in rims:
            for v in part:
                y = round(abs(v.co.y*100),3)
                t = (y-3.2)/1.49
                if abs(t) < .90:
                    z = v.co.z*100+.2-.14*t
                    stations.setdefault(y,([],[]))[int(z>0)].append(z)
        assert len(stations)==7
        seal,clear = 1.,1.
        resting = []
        for y,(below,above) in stations.items():
            assert len(below)==len(above)==12
            t = (y-3.2)/1.49
            rim = (1.-t*t)**.67
            for key in range(256):
                shape = (key/255.*19.37+.83)%1.
                for follow in (0.,-.26*.78,.20*.43):
                    upper = .364+.086*shape-.095*t+.09*t*t+follow-(.086-.036*shape)*rim
                    lower = -.319-.065*shape-.073*t-.056*t*t+.13*follow
                    w = min(1.,max(0.,(abs(t)-.54)/.32))
                    arch = 1.-w*w*(3.-2.*w)
                    roll = (.044-.035*shape-.177*t*t-.042*t)*arch
                    gaze = follow/(.78 if follow<0 else .43)
                    lift = min(1.,max(0.,(gaze+.24)/.16))
                    lower += (.021+.14*t*t+.041*t)*arch*(.4+.6*lift*lift*(3.-2.*lift))
                    upper -= (.022+.041*shape)*arch
                    for across in (-.37,0.,.31):
                        sweep = t*across*arch
                        high = upper+roll+.33*sweep
                        low = lower-.10*sweep
                        if abs(t)<.001:
                            if not follow and not across:
                                resting.append(high-low)
                            assert .16 < high-gaze < .47 and low < gaze < high
                        gap = min(above)-max(below)
                        clear = min(clear,gap+(high-low-.89)*rim)
                        if .30 < t < .34 and not follow and across:
                            assert (high-upper)*across > 0., (key,t,across,high,upper)
            seal = min(seal,.89*rim-gap)
        assert seal>.015 and clear>.19, (seal,clear)
        print('TCE_RESTING_LIDS keys=%d aperture_cm=%.3f..%.3f' %
              (len(resting),min(resting),max(resting)))
        assert len(resting)==256 and .59<min(resting)<.61 and .70<max(resting)<.72
        print('TCE_BLINK_OK keys=256 seal_cm=%.3f clear_cm=%.3f' % (seal,clear))
        eyes = [part for part in components if len(part)==90]
        assert len(eyes)==2
        for part in eyes:
            # The vertex shader offsets each eye independently before
            # interpolation. No triangle may interpolate across the midline.
            side = 1 if next(iter(part)).co.y > 0 else -1
            assert all(v.co.y*side > .016 for v in part)
            # Both corneal centres should look forward at rest.
            pole = max((v for v in part if abs(abs(v.co.y*100)-3.2)<.001),
                       key=lambda v:v.co.x)
            assert all(mesh.corner_normals[loop.index].vector.x>.999
                       for loop in mesh.loops if loop.vertex_index==pole.index)
            projection = above_skin(pole)
            assert .42 < projection < .56, projection
            print('TCE_CORNEA_OK projection_cm=%.3f' % projection)
            mid = [v for v in part if abs(v.co.z*100+.2-.094*(abs(v.co.y*100)-3.2))<.001]
            visible = sorted(abs(v.co.y*100)-3.2 for v in mid if above_skin(v)>0.)
            print('TCE_EYE_WIDTH_CM',[round(y,3) for y in visible])
            assert visible and visible[0]<-.80 and visible[-1]>.80, visible
            assert max(b-a for a,b in zip(visible,visible[1:]))<.50, visible
            # At a three-quarter view the outer sclera must recede into
            # the socket. Test both sides of the imported corneal cap,
            # including the buried edge beyond the last visible station.
            def prominence(target):
                station = [v for v in mid if abs(abs(v.co.y*100)-3.2-target)<.003]
                assert len(station)==2
                return above_skin(max(station,key=lambda v:v.co.x))

            inner,shoulder,outer,end = map(prominence,(-.909,.477,.909,1.281))
            assert 0 < inner < .12 and .18 < shoulder < projection
            assert .025 < outer < .16 and end < -.05, (outer,end)
            print('TCE_ORBIT_OK side=%d inner=%.3f shoulder=%.3f outer=%.3f end=%.3f' %
                  (side,inner,shoulder,outer,end))
            # At the lateral limits the pupil still fits between the
            # last exposed stations on each exported eye.
            for across in (-.31,0.,.31):
                for inward in (0.,.11):
                    centre = max(-.37,min(.31,side*across-inward))
                    assert visible[0] < centre-.26 and centre+.26 < visible[-1]
        print('TCE_NEAR_FOCUS_OK eyes=2')
        # A rim that stands proud of the bowl and a buried root must
        # survive export on both sides. Probe the actual outward surface.
        ears = [part for part in components if len(part)==144]
        assert len(ears)==2
        sides = set()
        for part in ears:
            outer = tree(part)
            side = 1 if next(iter(part)).co.y > 0 else -1
            sides.add(side)
            assert skin.overlap(outer)
            def ear_depth(x,z):
                ray = Vector((0,-side,0))
                hit,normal,_,_ = outer.ray_cast(Vector((x*.01,side*.16,z*.01)),ray)
                assert hit is not None and normal.dot(ray)<0
                return hit.y*100.*side
            # Sample the leading edge and the lobe against the head
            # at the same height. A buried root can still leave a
            # second, nearly vertical wall in front of the tragus.
            def projection(x,z):
                hit,_,_,_ = skin.ray_cast(Vector((x*.01,side*.16,z*.01)),
                                           Vector((0,-side,0)))
                assert hit is not None
                return ear_depth(x,z)-100.*side*hit.y
            joins = [projection(x,z) for x,z in ((.91,-1.6),(.84,-2.4),
                                                  (.65,-3.2),(.38,-4.2))]
            assert all(-.25 < d < .25 for d in joins), (side,joins)
            print('TCE_EAR_JOIN side=%d min_cm=%.3f max_cm=%.3f' %
                  (side,min(joins),max(joins)))
            bowl = ear_depth(-.25,-2.21)
            rim = ear_depth(-1.78,-1.86)
            # Cross the raised antihelix and the shallow channel
            # inside the rim. A hollow shell alone can pass the bowl test.
            arch = ear_depth(-1.20,-2.)
            groove = ear_depth(-1.40,-2.)
            tragus = ear_depth(.20,-2.)
            assert groove+.17 < arch and bowl+.35 < tragus, (groove,arch,bowl,tragus)
            print('TCE_EAR_RELIEF side=%d arch=%.3f tragus=%.3f' %
                  (side,arch-groove,tragus-bowl))
            root = min(side*v.co.y*100 for v in part)
            assert root < 7. and 7.8 < bowl < rim-.55 and rim < 10., (root,bowl,rim)
            print('TCE_EAR_OK side=%d root=%.3f bowl=%.3f rim=%.3f' % (side,root,bowl,rim))
        assert sides=={-1,1}
        # Sample the exported skin at both jaw endpoints. Compare each
        # deformed triangle with the same mouth pose before facial variation.
        # Batch the 256 stable shapes so this stays an inexpensive FBX check.
        import numpy as np
        front_v = sorted(face,key=lambda v:v.index)
        vertex = {v.index:i for i,v in enumerate(front_v)}
        tris = np.array([[vertex[i] for i in tri.vertices] for tri in mesh.loop_triangles
                         if all(i in vertex for i in tri.vertices)])
        rest = np.array([tuple(v.co*100.) for v in front_v])
        assert len(tris) == 2*len(rest)-4
        x,y,z = rest.T
        u = np.abs(y)
        def ramp(a,b,q):
            t = np.clip((q-a)/(b-a),0.,1.)
            return t*t*(3.-2.*t)
        front = ramp(1,6,x)
        jaw = ramp(2,9,-z)
        seam = z+6.12-.09*np.exp(-6.57*y*y)-.0227*y*y
        side = ramp(.6,2.7,u)
        hinge = ((1-ramp(-.23,.06,seam))*(1-side)+side*ramp(5.4,8.6,-z))*ramp(.9,9.5,x)
        cheek = np.exp(-.24*(u-4.52)**2-.19*(z+4.1)**2)*ramp(1.,2.9,-z)*ramp(2.1,3.6,u)
        lip = np.exp(-.106*y*y-1.54*seam*seam)*(z < -1.)
        mouth = np.argmin(y*y+(z+6.07)**2+(x-10.8)**2)
        assert x[mouth]>10.5 and abs(y[mouth])<.01
        # Work in centimetres relative to the centre of the upper lip.
        # Undo the final nod after turning the wrist, as in WorkPose.
        from mathutils import Matrix
        along = Vector((-.47,.34,.815)).normalized()
        across = along.cross(Vector((-.70,.41,-.58))).normalized()
        axes = Matrix((across.cross(along),across,along)).transposed()
        turn = Matrix.Rotation(radians(-6.),3,'Y') @ Matrix.Rotation(radians(18.),3,'Z') @ axes
        turn = turn @ Matrix.Rotation(radians(-14.),3,'Y')
        pad = Vector((5.27693,1.37389,8.74637))
        fingers = [turn @ (p-pad)+Vector((.18,0.,0.)) for p in points.bite]
        assert abs(min(p.x for p in fingers)-.18) < .01
        hand = BVHTree.FromPolygons(fingers,points.facets,all_triangles=True)
        centre = np.argmin(y*y+(z+5.90)**2+(x-11.06413)**2)
        checks = 0
        def normals(q):
            a,b,c = (q[...,i,:] for i in tris.T)
            return np.cross(b-a,c-a)
        # Transport normals on the exported skin using the same centred
        # tangents as the vertex shader. Compare against the actual change
        # in the triangle fan at each vertex, independent of split normals.
        def lower_face(points, fullness, width, projection, shortening, hollow):
            a,b,c = points.T
            radius = np.abs(b)
            front = ramp(1.,6.,a)
            cheek = np.exp(-.24*(radius-4.52)**2-.19*(c+4.1)**2)*ramp(1.,2.9,-c)*ramp(2.1,3.6,radius)
            angle = ramp(4.8,8.6,-c)*ramp(1.6,4.8,radius)
            side = ramp(2.48,5.68,radius)*ramp(1.,4.8,a)
            pad = side*ramp(1.4,4.7,-c)*(1.-ramp(6.,9.2,-c))
            under = ramp(6.95,10.8,-c)
            return np.stack((
                front*(cheek*fullness+.93*ramp(7.1,9.7,-c)*projection-.30*under)+pad*(.25+.30*fullness),
                front*b*(.049*cheek*fullness+.194*width*angle)+
                np.sign(b)*(pad*(.09+.42*fullness)-side*angle*(.28-.41*width)),
                front*(under*shortening-.22*hollow*cheek)),axis=-1)

        def unit(v):
            size = np.linalg.norm(v,axis=-1,keepdims=True)
            assert np.all(size>1e-6)
            return v/size

        def fan(vertices):
            total = np.zeros_like(vertices)
            n = normals(vertices)
            for corner in tris.T:
                np.add.at(total,corner,n)
            return unit(total)

        visible = (x>2.) & (z < -1.5) & (z > -10.6)
        base = fan(rest)
        axis = np.zeros_like(base)
        steep = np.abs(base[:,2])>=.9
        axis[steep,0],axis[~steep,2] = 1.,1.
        tangent = unit(np.cross(axis,base))
        bitangent = np.cross(base,tangent)
        def tangent_after(axis, params):
            return (.70*axis+lower_face(rest+.35*axis,*params)
                    -lower_face(rest-.35*axis,*params))
        errors = np.zeros(2)
        lengths = []
        # Project the upper face at both gaze limits, rest and a blink.
        # No brow displacement may reach the eye strips or the hairline.
        across = u-3.07
        ridge = np.exp(-.23*across*across)*ramp(3.,7.,x)
        ridge *= ramp(.72,1.4,z)*(1.-ramp(1.89,3.7,z))
        inner = 1.-ramp(1.55,4.47,u)
        purse = lip*ramp(.44,1.52,u)
        assert not ridge[(z<=.72)|(z>=3.7)].any()
        assert not (ridge*cheek).any()
        nasal = ramp(1.,2.64,-z)*(1.-ramp(4.23,5.34,-z))*(1.-ramp(1.28,2.87,u))*ramp(6.,9.,x)
        tip = np.exp(-.83*(z+3.38)**2-.55*u*u)
        assert not nasal[(z>=-1.)|(z<=-5.34)].any()
        tip_point = np.argmin((z+3.21)**2+y*y+(x-12.)**2)
        peaks = []
        peak_brow = 0.
        peak_corner = 0.
        min_area = 1.
        peak = 0.
        for j in range(0,256,32):
            k = np.arange(j,j+32)[:,None]/255.
            width = (17.73*k+.21)%1.-.5
            projection = (29.17*k+.34)%1.-.5
            tilt = (k*31.7+.42)%1.-.5
            side = np.sign(y)*(k-.5)
            draw = np.stack((np.broadcast_to(front*(.18*purse-.115*cheek),side.shape),
                             -front*y*(.133*purse+.046*cheek*(1.+side)),
                             -front*(.12*purse+.18*cheek*(1.-side))),axis=-1)
            assert np.max(np.abs(draw[:,mouth,:])) < .0001
            peak_corner = max(peak_corner,float(np.max(np.abs(draw[:,:,1]))))
            for gaze,lid in ((-.26,0.),(.20,0.),(0.,0.),(0.,1.),(-.26,1.)):
                focus = np.clip(-gaze*3.8,0.,1.)*(1.-lid)
                height = .22*(k-.5)+.21*tilt*across+.10*np.sign(y)*tilt
                height += gaze*.43-.08*inner*focus-.045*lid
                brow = np.stack((ridge*(.068*focus+.11*tilt),
                                 np.broadcast_to(-ridge*inner*np.sign(y)*.083*focus,height.shape),
                                 ridge*height),axis=-1)
                peak_brow = max(peak_brow,float(np.max(np.abs(brow[:,:,2]))))
                for sh in (0.,1.):
                    q = rest.copy()
                    q[:,0] -= .69*sh*ramp(7.8,11.,x)*(1.-ramp(1.2,2.4,u))
                    ref = normals(q)
                    relative = np.sum(normals(q+brow)*ref,axis=-1)/np.sum(ref*ref,axis=-1)
                    assert np.all(relative > .05), (j,gaze,lid,sh,relative.min())
                    min_area = min(min_area,float(relative.min()))
            nose = np.stack((-nasal*tip*.33*((13.37*k+.31)%1.),
                             nasal*y*.28*((11.71*k+.18)%1.-.5),
                             nasal*(.48*tip+.11)*((23.63*k+.77)%1.-.5)),axis=-1)
            peaks.extend(nose[:,tip_point,:])
            assert np.max(nose[:,:,0])<=0.
            for youth,hollow in ((1.,0.),(0.,0.),(0.,1.)):
                fullness = (k-.5)*.89+.35*youth-.28*hollow
                shortening = .10+.83*((41.33*k+.15)%1.)
                params = (fullness,width,projection,shortening,hollow)
                delta = lower_face(rest,*params)
                if not youth and not hollow:
                    lengths.extend(delta[:,np.argmin(z),2])
                    along = tangent_after(tangent,params)
                    across_face = tangent_after(bitangent,params)
                    bent = unit(np.cross(along,across_face))
                    predicted = unit(.13*base+.87*bent)
                    for shape,estimate in zip(rest+delta,predicted):
                        target = fan(shape)[visible]
                        for i,source in enumerate((base,estimate)):
                            cosine = np.sum(target*source[visible],axis=1)
                            assert np.all(cosine>0.)
                            errors[i] += np.mean(np.arccos(np.clip(cosine,-1.,1.)))
                delta[:,:,1] += front*y*.31*lip*((9.34*k+.12)%1.-.5)
                delta[:,:,2] += front*.18*lip*np.clip(seam,-.4,.4)*width
                delta += nose
                peak = max(peak,float(np.max(np.linalg.norm(delta[:,mouth,:],axis=1))))
                for sh,profile in ((0.,0.),(1.,1.)):
                    for bite in (0.,.5,1.):
                        q = rest.copy()
                        q[:,0] -= .57*profile*jaw+.22*bite*hinge+.69*sh*ramp(7.8,11.,x)*(1.-ramp(1.2,2.4,u))
                        q[:,1] -= .16*sh*jaw*y
                        q[:,2] -= .59*bite*hinge
                        if bite==1.:
                            biting = q+delta+draw
                            lip_x = 11.06413-.3336444*profile-.69*sh
                            anchor = np.array([lip_x,0.,-5.9])
                            assert np.max(np.abs(biting[:,centre]-anchor)) < .013, biting[:,centre]-anchor
                            for scale in ((.94,-.88,1.),(1.,-1.,1.)):
                                for shape in biting[[0,15,31]]:
                                    lip_skin = BVHTree.FromPolygons((shape-anchor)*scale,tris,all_triangles=True)
                                    assert not hand.overlap(lip_skin), (j,sh,scale,hand.overlap(lip_skin)[:5])
                                    checks += 1
                        ref = normals(q)
                        relative = np.sum(normals(q+delta+bite*draw)*ref,axis=-1)/np.sum(ref*ref,axis=-1)
                        assert np.all(relative > .05), (j,youth,hollow,sh,bite,relative.min())
                        min_area = min(min_area,float(relative.min()))
        before,after = np.degrees(errors/256.)
        span = np.ptp(lengths)
        print('TCE_JAW_NORMALS keys=256 span_cm=%.3f rest_deg=%.3f posed_deg=%.3f' % (span,before,after))
        assert .72<span<.84 and after<.75*before, (span,before,after)
        print('TCE_BITE_FIT surfaces=%d' % checks)
        assert .20 < peak_brow < .65 and .10 < peak_corner < .5, (peak_brow,peak_corner)
        print('TCE_EXPRESSION_OK brow_cm=%.4f draw_cm=%.4f' % (peak_brow,peak_corner))
        depth,_,lift = np.ptp(peaks,axis=0)
        assert .30<depth<.34 and .54<lift<.60, (depth,lift)
        print('TCE_NOSE_OK keys=256 depth_cm=%.3f lift_cm=%.3f' % (depth,lift))
        assert min_area > .28, min_area
        assert peak < .01
        print('TCE_FACE_RANGE keys=256 mouth_cm=%.4f min_projected_area=%.3f' % (peak,min_area))

        # Check the lower rim at the nape against the neck profile.
        nape = [v.co.x*100 for v in scalp if v.co.z<-.060 and abs(v.co.y)<.01]
        assert nape and -7.6<min(nape)<-5., nape
        print('TCE_NAPE_OK rear_cm=%.3f' % min(nape))
        # Evaluate the crown clearance over the exported cranium at all
        # 256 material keys. Intersect the upper skin samples with
        # the transformed facets. Inspect the lower rim separately in UE.
        def smooth(a,b,x):
            t = max(0.,min(1.,(x-a)/(b-a)))
            return t*t*(3.-2.*t)

        def crown_vertex(v, pigment, sh, crop):
            x,y,z = v if isinstance(v,tuple) else v.co*100.
            # FbxFactory mirrors local Y before resident_shape.hlsl.
            part = -y+2.6*sin(53.*pigment)+.12*x
            groove = 1.-smooth(.08,1.54,abs(part))
            swept = smooth(-4.,4.,part*((sin(53.*pigment)>0)-(sin(53.*pigment)<0)))
            fall = (.16+.67*swept+.45*groove)*(1.-crop)+1.65*crop
            split = groove*(1.-crop)
            shift = (1.-smooth(6.,12.,z))*(1.72*((pigment*23.37+.11)%1)-.58-.34*split)*smooth(-6.,7.,x)
            stretch = 1.+.014*sh-.008*split+.026*max(0.,shift)
            trim = crop*.028*smooth(1.5,8.5,z)*(1.-smooth(1.,5.5,x))
            # The lifted rim rolls back into the forehead on short hair.
            height = smooth(5.7,7.8,z)*(1.-smooth(8.7,11.3,z))
            trim += (.030+.025*((pigment*23.37+.11)%1))*crop*height*smooth(5.,8.,x)
            fringe = .32*smooth(5.,9.,x)*smooth(5.,7.,z)*(1.-smooth(8.,11.,z))
            comb = sin(53.*pigment)
            side_roll = smooth(.05,3.45,-part*((comb>0)-(comb<0)))
            lift = smooth(6.85,11.4,z)*smooth(-3.,6.,x)
            bulk = (.72+.28*abs(comb))*(1.-crop)
            wave = cos(.97*x+.51*abs(part)+pigment*53.)
            wave_lift = (.58+.14*wave)*side_roll+.08
            rise = lift*((.13+.36*((pigment*23.37+.11)%1)+.12*wave)*(1.-bulk)+wave_lift*bulk)
            sweep = lift*comb*bulk*(.16+.49*side_roll)
            return Vector((x*stretch-(x+.64)*trim+fringe,y*(stretch-trim)+sweep,
                           z+shift+rise-smooth(7.,13.,z)*fall*(1.-.71*smooth(3.,7.5,x))))

        index = {v:i for i,v in enumerate(scalp)}
        patches = [[index[v] for v in f.verts] for f in {f for v in scalp for f in v.link_faces}]
        crown_samples = [v.co*100. for v in face if v.co.z>.074]
        crown_samples.extend(f.calc_center_median()*100. for f in {f for v in face for f in v.link_faces}
                             if all(v.co.z>.074 for v in f.verts))
        # Catch a triangle cutting through between sample points, too.
        skull = BVHTree.FromPolygons([v.co*100. for v in bm.verts],
            [[v.index for v in f.verts] for f in {f for v in face for f in v.link_faces}
             if all(v.co.z>.074 for v in f.verts)])
        proud = 0.
        lock_meshes = []
        for part in locks+wisps:
            lookup = {v:i for i,v in enumerate(part)}
            facets = [[lookup[v] for v in f.verts] for f in {f for v in part for f in v.link_faces}]
            lock_meshes.append((lookup,facets))
        elevations, clearances = [], []
        short_peak = 0.
        low = (20.,0,None)
        buried,raised = 100.,100.
        for key in range(256):
            pigment = key/255.
            sh = (pigment*11.73+.31)%1
            crop = smooth(.27,.92,sh)
            verts = [crown_vertex(v,pigment,sh,crop) for v in index]
            elevations.append(max(v.z for v in verts))
            hull = BVHTree.FromPolygons(verts,patches)
            # Check the first full row above the rolled hairline on both
            # sides. A close cut needs clearance without a heavy overhang.
            heights = []
            for v,w in zip(index,verts):
                if 1.537<roots[v.index]<1.541 and v.co.x>.08:
                    hit,n,_,_ = skin.find_nearest(.01*w)
                    heights.append((w-hit*100.).dot(n))
            assert len(heights)==10 and min(heights)>.18, (key,heights)
            if crop>=.8:
                short_peak = max(short_peak,max(heights))
                assert max(heights)<1.68, (key,heights)
            assert not hull.overlap(skull), ('crown cuts skull',key)
            # The shader bends only the interior. Bound the midpoint
            # against a worst-case 0.09 cm wind offset in any direction.
            for first in range(0,len(loose),21):
                for k in (0,9,18):
                    station = loose[first+k:first+k+3]
                    center = sum((crown_vertex(p,pigment,sh,crop) for p in station),Vector())/3
                    near,normal,_,_ = hull.find_nearest(center)
                    height = (center-near).dot(normal)
                    if k==9:
                        raised = min(raised,height)
                        assert height>.095, (key,first,k,height)
                    else:
                        buried = min(buried,-height)
                        assert height<-.065, (key,first,k,height)
            for j,(lookup,facets) in enumerate(lock_meshes):
                hairs = [crown_vertex(v,pigment,sh,crop) for v in lookup]
                tuft = BVHTree.FromPolygons(hairs,facets)
                # Thin raised strips cast dark lines. Measure how far
                # each vertex stands above the deformed scalp.
                if len(hairs)==15:
                    assert max(p.z for p in hairs)<14.
                    # FBX keeps the ring order. Both ends must return
                    # into the cap while the middle catches the light.
                    ends = sorted(zip(lookup,hairs),key=lambda pair:pair[0].index)
                    for ring,sign in ((ends[:3],-1),(ends[6:9],1),(ends[-3:],-1)):
                        point = sum((p for _,p in ring),Vector())/3
                        near,normal,_,_ = hull.find_nearest(point)
                        assert (point-near).dot(normal)*sign>.025,(j,key,sign,(point-near).dot(normal))
                for point in hairs:
                    near,normal,_,_ = hull.find_nearest(point)
                    proud = max(proud,(point-near).dot(normal))
                assert hull.overlap(tuft), ('lost lock',key,j)
            for point in crown_samples:
                hit,_,_,_ = hull.ray_cast(Vector((point.x,point.y,20.)),Vector((0,0,-1)))
                assert hit is not None, (key,point)
                clearances.append(hit.z-point.z)
                if clearances[-1] < low[0]:
                    low = (clearances[-1],key,tuple(point))
        print('TCE_LOCK_POSES keys=256 locks=%d max_cm=%.3f' % (len(lock_meshes),proud))
        assert .08 < proud < .4, proud
        print('TCE_STRANDS_OK keys=256 count=180 root_cm=%.3f rise_cm=%.3f' % (buried,raised))
        print('TCE_SHORT_HAIR_OK samples=2560 peak_cm=%.3f'%short_peak)
        print('TCE_CROWN_CLOSEST',low)
        print('TCE_CROWN_RANGE keys=256 top_cm=%.3f..%.3f min_gap_cm=%.3f' %
              (min(elevations),max(elevations),min(clearances)))
        assert max(elevations)<14. and max(elevations)-min(elevations)>1.
        assert min(clearances)>.05

        # Every corner near the pole needs a continuous normal, including
        # both sides of the closing polygon on the last ring.
        pole = {v.index for v in scalp if v.co.z>.121}
        deviations = []
        for loop in mesh.loops:
            if loop.vertex_index in pole:
                x,y,z = mesh.vertices[loop.vertex_index].co*100.
                radial = Vector(((x+.64)/11.46**2,y/9.12**2,(z-2.)/11.94**2))
                deviations.append((mesh.corner_normals[loop.index].vector-radial.normalized()).length)
        print('TCE_CROWN_JOIN vertices=%d delta=%.5f' % (len(pole),max(deviations)))
        assert len(pole)>=80 and max(deviations)<.01
        cap = tree(scalp)
        assert len(locks) == 16
        assert mesh.has_custom_normals
        strand_ids = {v.index for part in locks+wisps for v in part}
        # Check the first three rings against the same shading field as
        # the locks. Compare the asymmetric edge in reflected FBX space
        # with the analytic curve used on the skin in resident_hair.hlsl.
        roll = {i for i,r in roots.items() if r<1.518 and mesh.vertices[i].co.x>.01}
        assert len(roll)>=48
        errors = []
        for i in roll:
            if roots[i]>=1.501:
                continue
            x,y,z = mesh.vertices[i].co*100.
            unreal_y = -y
            theta = atan2(-1.257*unreal_y,x+.64)
            arc = cos(theta)
            edge = -2.8+9.*arc**.69+3.94*exp(-18.11*arc*arc)
            edge += .26*sin(5.*theta)+.12*sin(9.*theta+.61)-.33*exp(-25.*sin(theta)**2)
            edge -= .77*exp(-30.86*(arc-.36)**2)
            errors.append(abs(z-edge))
        print('TCE_TEMPLE_OK roots=%d radius_samples=%d edge_error_cm=%.4f' % (
            len(errors),len(roll),max(errors)))
        assert len(errors)>=20 and max(errors)<.04
        # Compare the spacing of consecutive front roots after export.
        # At the narrow part a pair spanning too much skin produces a notch.
        angles = sorted(atan2(v.co.y*1.257,v.co.x+.0064) for v in scalp
                        if roots[v.index]<1.501 and v.co.x>.065)
        arc_gap = max(b-a for a,b in zip(angles,angles[1:]))
        assert len(angles)>=10 and arc_gap < .144, (angles,arc_gap)
        print('TCE_FRINGE_OK front=%d max_rad=%.4f' % (len(angles),arc_gap))
        for loop in mesh.loops:
            if loop.vertex_index in strand_ids or loop.vertex_index in roll:
                x,y,z = mesh.vertices[loop.vertex_index].co*100.
                radial = Vector(((x+.64)/11.46**2,y/9.12**2,(z-2.)/11.94**2))
                assert mesh.corner_normals[loop.index].vector.dot(radial.normalized())>.999
        for part in locks+wisps:
            faces = {f for v in part for f in v.link_faces}
            center = sum((v.co for v in part), Vector())/len(part)
            volume = sum(f.normal.dot(f.calc_center_median()-center)*f.calc_area() for f in faces)
            assert volume > 0 and cap.overlap(tree(part)), tuple(center)
        print('TCE_HAIR_OK attached=%d wisps=%d' % (len(locks),len(wisps)))
    bm.free()
    return [tuple(round(c*100, 3) for c in obj.matrix_world @ v.co) for v in mesh.vertices]


for proxy in ('CrowdBody','CrowdHead','CrowdLimb'):
    verts = points(proxy)
    sections = sorted({z for x,y,z in verts})
    assert sections[0]==-50 and sections[-1]==50
    assert max(abs(c) for v in verts for c in v)<=50
    widths = [max(abs(y) for x,y,z in verts if z==h) for h in sections]
    if proxy=='CrowdHead':
        assert min(x for x,y,z in verts if z==-50)>-8
        assert max(widths)>widths[0]>widths[-1]
    elif proxy=='CrowdBody':
        assert widths[-1]<widths[1]<widths[-3]
    else:
        assert widths[-1]<widths[0]<widths[1]
    print('TCE_PROXY_OK',proxy,widths)


for load in ('WaterSkin','WrappedLoad','SplitWood','ReedBundle'):
    pts = points(load)
    assert min(z for x,y,z in pts) == -50. and max(z for x,y,z in pts) == 50.
    assert max(max(abs(x),abs(y)) for x,y,z in pts) < 52.
    # The solver assumes a centred grip 50 cm from the origin at unit scale.
    for side in (-1,1):
        edge = max(side*y for x,y,z in pts if abs(x)<6. and abs(z)<25.)
        assert abs(edge-50.) <= 1.6, (load, side, edge)
    if load=='WaterSkin':
        for side in (-1,1):
            assert (0.,50.*side,0.) in pts
    if load=='ReedBundle':
        assert len({z for _,_,z in pts if z>31.}) >= 10
        sheaf_ring = sorted({(x*.79,y) for x,y,z in pts if z==0. and x>=0. and y>=0.})
        for side in (-1,1):
            assert (0.,side*50.,0.) in pts
    print('TCE_LOAD_OK', load, len(pts))

core = points('Toolstone')
assert len(core) == 66 and max(abs(x) for x, _, _ in core) < 6
for z in (-2.3, 2.3):
    assert sum(point[2] == z for point in core) == 11
assert max(abs(z) for _, _, z in core) == 2.3
print('TCE_TOOLSTONE_OK', len(core), 'contact=2.3')

# FbxFactory reflects Blender Y on import. Measure all contact targets
# in the same local frame as the renderer and its probes.
def unreal_hand(name):
    return [(x,-y,z) for x,y,z in points(name)]


points.digits = {}
left, right = unreal_hand('LeftHand'), unreal_hand('RightHand')
assert sorted(left) == sorted((x, -y, z) for x, y, z in right), 'asymmetric grip'
for hand in (left, right):
    xs, ys, zs = zip(*hand)
    bounds = [(min(axis), max(axis)) for axis in (xs, ys, zs)]
    assert max(xs) == 2 and min(xs) >= -2.1 and max(map(abs, ys)) <= 6.8, bounds
    assert min(zs) == -6.8 and max(zs) == 11.2
    for tip in (8.8, 10.4, 10.6, 11.2):
        assert sum(z == tip for _, _, z in hand) == 10, tip
    assert len(hand) <= 320
    # Keep the contact samples in ObserverFoundation.cpp on actual FBX vertices.
    sign = 1 if hand is right else -1
    for z in (-4.6, -.8):
        assert (2., 0., z) in hand
    for i, end in enumerate((10.4, 11.2, 10.6, 8.8)):
        y = round(sign * (2*i-3) * 1.08, 3)
        assert (1.8, y, end) in hand
        assert (1.9, y, end-.5) in hand

# Keep the meal pose socket on the middle pad of the imported left hand.
assert (1.8, 1.08, 11.2) in left
pad_x, pad_z = bent(1.8, 1.08, 11.2, .68)
assert abs(pad_x-5.2783) < .0001 and abs(pad_z-8.7712) < .0001
# Test actual digit tags against the exported sheaf cross section. The
# supporting lines here come from the FBX, independently of SheafGrip.h.
def check_sheaf(ring, hands):
    assert len(ring)==4, ring
    planes = []
    for (ax,ay),(bx,by) in zip(ring,ring[1:]):
        nx,ny = ay-by,bx-ax
        length = (nx*nx+ny*ny)**.5
        planes.append((nx/length,ny/length,(ax*nx+ay*ny)/length*.01))

    def clearance(vertex, curl, width):
        x,y,z = vertex
        u,v = bent(x,y,z,curl)
        assert (u-x)**2+(v-z)**2 < 100
        return max(a*v+b*(width*.5+2.-u)-c*width for a,b,c in planes)

    def fit(pads, width):
        lo,hi = 0.,1.
        for _ in range(10):
            mid = .5*(lo+hi)
            if min(clearance(p,mid,width) for p in pads) > .16:
                lo = mid
            else:
                hi = mid
        return lo

    near,far,wide = 100.,0.,0.
    for name,digits in hands.items():
        for finger,vertices in enumerate(digits):
            end = max(p[2] for p in vertices)
            pads = [p for p in vertices if p[::2] in ((1.8,end),(1.9,end-.5))]
            assert len(pads)==2, (name,finger,pads)
            table = [fit(pads,13.+i*.5) for i in range(59)]
            for j in range(291):
                width = 13.+.1*j
                i = min(j//5,57)
                curl = table[i]+(table[i+1]-table[i])*(j*.2-i)
                edge = min(clearance(p,curl,width) for p in vertices)
                gap = min(clearance(p,curl,width) for p in pads)
                assert edge>=-.001, (name,finger,width,edge)
                assert .10<=gap<=2.55, (name,finger,width,gap)
                near,far = min(near,edge),max(far,gap)
                if width>=30.:
                    wide = max(wide,gap)
    assert wide<=.25, wide
    print('TCE_SHEAF_PADS_OK hands=2 widths=291 nearest=%.4f far=%.4f wide=%.4f'%(near,far,wide))


check_sheaf(sheaf_ring, points.digits)
print('TCE_MEAL_PAD_OK left=1 bend=.68')

tested = 0
for hand in (left, right):
    for grade in (.5, .75, 1., 1.5, 2., 2.5):
        strength = min(.94, 1.48/grade)
        for fraction in (1., .75, .5, .25, .08):
            for x, y, z in hand:
                u, v = bent(x, y, z, strength*fraction)
                assert (u-x)**2+(v-z)**2 < 100, 'hand displacement exceeds material bounds'
                if z <= 4.2:
                    assert abs(u-x)+abs(v-z) < 1e-5
                else:
                    assert u <= 2.+v/grade, ('finger through roof plane', grade, u, v)
                tested += 1
        assert bent(1.8, 1.08, 11.2, strength)[0] > bent(1.8, 1.08, 11.2, strength*.08)[0]+2.
print('TCE_REED_FINGERS_OK vertices='+str(tested))


feet = points('LeftFoot'), points('RightFoot')
assert sorted(feet[0]) == sorted((x,-y,z) for x,y,z in feet[1])
for foot in feet:
    xs, ys, zs = zip(*foot)
    assert (min(xs),max(xs)) == (-12.25,12.25) and max(map(abs,ys)) <= 5.75
    assert (min(zs),max(zs)) == (-5,5.8)
    assert (0.,0.,-5.) in foot
    assert all(sum(x == tip for x in xs) == 8 for tip in (12.25,11.94,11.22,10.27,9.05))
    # Lowest point under the 55 degree tuck in ObserverCrowd.
    angle = radians(55)
    toe = min(foot, key=lambda p: p[2]*cos(angle)-p[0]*sin(angle))
    assert (toe[0],toe[2]) == (12.25,-4), toe
    # Bound every vertex of the actual FBX during contact, including
    # smaller angles used by short strides and people carrying loads.
    for tenth in range(-130, 241):
        angle = radians(tenth/10)
        s, c = sin(angle), cos(angle)
        raise_cm = max(-9.8*s,5.5*s,7*s-.05*c,10.8*s-.2*c,11.85*s-.45*c)
        clearance = min(raise_cm+(z+5)*c-x*s for x,_,z in foot)
        assert abs(clearance)<.0001, (tenth,clearance)
print('TCE_ROLL_OK feet=2 angles=371')
print('TCE_FEET_OK mirrored=1 sole_cm=-5 toe_cm=12.25')

for name, end in [('UpperLimb', 60), ('LowerLimb', 52)]:
    limb = points(name)
    assert len(limb) <= 160
    zs = [z for _, _, z in limb]
    assert min(zs) == -60 and max(zs) == end
    if name=='LowerLimb':
        # The meal check interpolates the inscribed radii here.
        for z,r in ((19.,36.),(37.,29.)):
            ring = [(x,y) for x,y,h in limb if h==z]
            assert len(ring)==14
            for j in range(14):
                a = radians(j*360./14.)
                assert min((x-r*cos(a))**2+(y-r*sin(a))**2 for x,y in ring)<.001**2
    # The segment solve uses +/-50. Rounded caps must cover both endpoints.
    assert max(x for x, _, z in limb if z > 40) < max(x for x, _, z in limb if z < 0)
print('TCE_RESIDENT_CONTACT_OK mirrored=1 palm_cm=2 joint_span_cm=100')

shirt = points('WorkTunic')
assert min(v[2] for v in shirt) == -14 and max(v[2] for v in shirt) == 54.1
# Mirror tunic_hem.hlsl at both gait extremes measured on the water trip.
# Keep the rim below the hip and outside the moving thigh. Test the actual
# exported points on the trim and the two lower body rings in Unreal cm.
def hem_pose(x,y,z,left,right):
    def ramp(t):
        t = max(0.,min(1.,t))
        return t*t*(3.-2.*t)

    weight = 1.-ramp((z+10.5)/21.)
    bend = left+(right-left)*ramp((y+10.)/20.)
    contact = ramp((13.+x*((bend>0)-(bend<0)))/24.)
    angle = max(-1.12,min(1.12,.88*bend))*weight*(.30+.70*contact)
    ease = weight*min(1.,2.*abs(bend))
    u = x*(1.+.10*ease)
    rise = sin(angle)*u+(cos(angle)-1.)*z
    drop = .56*max(rise,0.)*(1.-ramp((abs(bend)-.68)/.48))
    return (cos(angle)*u-sin(angle)*z+sin(bend)*drop,
            y*(1.+.10*ease),z+rise-cos(bend)*drop)


rim = [(x,-y,z) for x,y,z in shirt if z<=-10.5]
assert len(rim)==96
peak, near = -100.,100.
for step in range(-17,18):
    left = step*.04
    for right in (-left,0.,left):
        for x,y,z in rim:
            u,v,w = hem_pose(x,y,z,left,right)
            peak = max(peak,w)
            for side,turn in ((-1,left),(1,right)):
                radial = (u*cos(turn)+w*sin(turn))**2+(v-side*12.)**2
                near = min(near,radial**.5)
assert peak < -3.5 and near > 8.25, (peak,near)
# Bound even steep kneeling and seated poses by the material's WPO box.
travel = 0.
for step in range(-32,33):
    for x,y,z in rim:
        u,v,w = hem_pose(x,y,z,step*.05,step*.05)
        travel = max(travel,((u-x)**2+(v-y)**2+(w-z)**2)**.5)
assert travel < 28., travel
print('TCE_HEM_SWING peak_cm=%.3f radial_cm=%.3f travel_cm=%.3f' % (peak,near,travel))
# The yoke must narrow towards the neck, with no horizontal shoulder shelf.
widths = [max(abs(y) for x,y,z in shirt if z == h) for h in (47.7,49.8,51.8,52.9,53.1,53.5,53.9,54.1)]
assert widths[0] > widths[1] > widths[2] > widths[3]
# An upright sleeve ends 6.3 cm above the pivot. Measure how far
# the yoke reaches across the loaded shoulder at the 51.8 cm ring.
# Both sides should pass its drawn centre without hiding the sleeve.
for side in (-1,1):
    reach = max(side*y for _,y,z in shirt if z==51.8)
    centre = 19.5-.35*(19.5-17.)
    assert .18 < reach-centre < 1.65, (side,reach,centre)
print('TCE_YOKE_OK', widths)
sleeve = points('WorkSleeve')
zs = [z for _, _, z in sleeve]
assert min(zs) == -23.9 and max(zs) == 6.3
assert max((x*x+y*y)**.5 for x,y,_ in sleeve) < 9.1
for z in (-22.3, -19.2, -3.8, .2):
    ring = [(x*x+y*y)**.5 for x,y,h in sleeve if h == z]
    assert len(ring) == 16 and min(ring) > 7, (z, ring)
print('TCE_SLEEVE_OK shoulder_cm=0 cuff_cm=23.9')

# Conservative clearance between the arm and the moving cap. Use the
# inscribed radius of each 16-sided cloth ring and the widest point on
# each arm ring. A translation can eat into the gap along any axis.
skin = points('UpperLimb')
cap = sorted({h for _,_,h in sleeve if h >= -15.5})
def profile(mesh, h, select):
    return select((x*x+y*y)**.5 for x,y,z in mesh if z == h)

def sleeve_margin(ease, pull):
    margin = 100.
    for za,zb in zip(cap,cap[1:]):
        def edge(z):
            t = max(0.,min(1.,(z+14.)/17.5))
            draw = pull*t*t*(3.-2.*t)
            return z, ease*cos(radians(180/16))*profile(sleeve,z,min), draw
        a,ra,da = edge(za)
        b,rb,db = edge(zb)
        slope = (rb-ra)/(b-a)
        for h in sorted({z for _,_,z in skin}):
            z = -(h+50.)*.32
            if not a <= z <= b:
                continue
            arm = profile(skin,h,max)*.115
            # Project the movement onto the tapered cap normal.
            extra = max(da,db)*(1.+(slope*32./31.)**2)**.5
            margin = min(margin,ra+(z-a)*slope-arm-extra)
    return margin

clearances = [sleeve_margin(1.,1.4),sleeve_margin(.9,.56)]
assert min(clearances) > 0, clearances
print('TCE_CAP_OK sampled_clearance_cm',clearances)

neck = points('ResidentNeck')
assert min(z for _,_,z in neck) == -50 and max(z for _,_,z in neck) == 50
assert max(abs(y) for _,y,z in neck if z < -35) > 60
assert max(abs(y) for _,y,z in neck if 0 < z < 15) < 45
# Reconstruct the upright adult join in centimetres. Test the full range
# of twist with the inscribed and circumscribed radii of each section.
neck_z = sorted({z for _,_,z in neck})
def neck_radius(height, length, select):
    z = (height-49.)*100./length-50.
    a,b = next((a,b) for a,b in zip(neck_z,neck_z[1:]) if a <= z <= b)
    t = (z-a)/(b-a)
    return .107*((1.-t)*profile(neck,a,select)+t*profile(neck,b,select))

def collar_fit(length):
    buried = neck_radius(50.3,length,min)*cos(radians(180/16))-profile(shirt,50.3,max)
    free = profile(shirt,54.1,min)*cos(radians(180/24))-neck_radius(54.1,length,max)
    return buried,free

assert profile(shirt,53.8,max) < profile(shirt,54.1,max)
fits = [collar_fit(length) for length in (12.,16.,21.,22.)]
assert all(min(pair) > 0 for pair in fits), fits
print('TCE_COLLAR_OK sampled_overlap_and_clearance_cm',fits)

# Retain the actual FBX stations across the following head import.
loose = points('LooseHair')
head = points('ResidentHead')
assert min(z for _, _, z in head) == -11.1 and 13.8 < max(z for _, _, z in head) < 14
# Frontmost surface on the centreline includes the mouth and nose.
assert max(x for x,y,z in head if abs(y)<.1 and -6.4 < z < -6.) > 10.5
assert max(x for x,y,z in head if abs(y)<.1 and -3.5 < z < -3.) > 12.
for side in (-1, 1):
    assert max(x for x,y,z in head if abs(y-side*3.2)<.1 and abs(z+.2)<.1) >= 9.69
print('TCE_PORTRAIT_OK regions=3 lips=1 eyes=2')
