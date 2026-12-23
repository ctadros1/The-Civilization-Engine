"""Original close-range components, in metres. Blender 5.2, run in background."""
from math import cos, sin, tau, exp
from pathlib import Path
import sys

import bpy
import bmesh

OUT = Path(__file__).resolve().parent / 'export'
OUT.mkdir(exist_ok=True)
TARGETS = set(sys.argv[sys.argv.index('--')+1:]) if '--' in sys.argv else set()
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.context.scene.unit_settings.system = 'METRIC'


def join_loops(faces, base, m, n):
    # Connect two rings in angular order. Advance the nearer edge midpoint
    # first, pairing equally spaced edges into quads.
    i = j = 0
    while i < m or j < n:
        a, b = base+i%m, base+m+j%n
        step = (2*i+1)*n - (2*j+1)*m
        face = [a]
        if step <= 0:
            i += 1
            face.append(base+i%m)
        if step >= 0:
            j += 1
            face.append(base+m+j%n)
        faces.append((*face,b))


def component(name, material, sections, n=24):
    if TARGETS and name not in TARGETS:
        return
    vertices, faces, colours, regions = [], [], [], []
    for section, (rows, tint, folds) in enumerate(sections):
        start = len(vertices)
        # Spend more of each finger's 50 vertices along its bending axis.
        sides = (6,6,8,6,6,8,10) if name.endswith('Hand') and section>=2 else [n]*len(rows)
        if name=='ReedBundle' and section>=3:
            sides = [3]*len(rows)
        for j, (height, rx, ry, dx, dy) in enumerate(rows):
            ring = len(vertices)
            for i in range(sides[j]):
                z = height
                a = tau*i/sides[j]
                wave = sin(7*a + z*3) * .6 + cos(5*a - z*5) * .4
                r = 1 + folds*wave
                x, y = dx+rx*r*cos(a), dy+ry*r*sin(a)
                if name == 'WaterSkin' and section==0:
                    # Pinch the leather into the tied neck.
                    shoulder = max(0.,(z-.10)/.37)
                    pleat = shoulder*(.07*cos(6*a+z)+.04*sin(9*a-z))
                    x *= 1.+pleat
                    y *= 1.+pleat
                if name == 'ResidentNeck':
                    # A pair of oblique muscle bands runs from the sternum
                    # towards the base of each ear. Keep the front hollow
                    # at the collar and round the prominence of the throat.
                    t = z+.5
                    ridge = exp(-((cos(a)-(.98-1.2*t))/.29)**2)
                    tendon = ridge*max(0.,1.-((t-.52)/.47)**2)
                    x += .035*tendon*cos(a)
                    y += .038*tendon*sin(a)
                    x += (.037*exp(-((t-.57)/.11)**2)-.042*exp(-((t-.22)/.12)**2))*max(0.,cos(a))**7
                if name.endswith('Hand'):
                    # Round the metacarpals into the heel of the palm.
                    # Leave the working plane and the wrist socket unchanged.
                    back = max(0.,-cos(a))
                    if section==0 and 1<=j<=3:
                        x -= .00093*back*exp(-((z-.016)/.023)**2)
                        z += .004*back*(1.-(y/.044)**2) if j==3 else 0.
                    if section>=2 and j in (2,4):
                        # Thicker dorsal ridge at each moving joint. Stagger
                        # the fold on the palm side to keep a rounded bend.
                        x -= (.0014 if j==2 else .0011)*back**3
                        z += .0018*cos(a)
                # The foot profiles advance along X from heel to toes.
                vertices.append((z,y,-x) if name.endswith('Foot') else (x,y,z))
                # Keep thumb and fingers in separate U intervals so the
                # surface shader can follow each digit as the grip bends.
                region = section if name.endswith('Hand') else 2*int(name == 'WorkSleeve')
                if name=='ReedBundle':
                    region = 2 if section==0 else 4 if section<=2 else 6
                regions.append(-2 if name == 'ResidentNeck' else region)
                # Dye the last rings of the same continuous shell. A second
                # elliptical band would cut through the wider shoulder slope.
                body = name == 'WorkTunic' and section == 0
                band = body and j >= len(rows)-7
                dye = (.45,.36,.24) if band else tint
                if body and j<3:
                    dye = (.47,.37,.25)
                tone = 1+folds*wave*2
                if name == 'ResidentNeck':
                    tone *= .92-.21*exp(-((z+.43)/.14)**2)+.059*tendon
                if band and j>=len(rows)-3:
                    tone *= (.74,.39,.21)[j-len(rows)]
                colours.append(tuple(c*tone for c in dye)+(1.,))
            if j:
                join_loops(faces,ring-sides[j-1],sides[j-1],sides[j])
        faces.append(tuple(reversed(range(start,start+sides[0]))))
        faces.append(tuple(range(ring,len(vertices))))
    finish(name, material, vertices, faces, colours, regions)


def finish(name, material, vertices, faces, colours, regions, roots=None, locks=()):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    assert not mesh.validate()
    mesh.update()
    bm = bmesh.new()
    bm.from_mesh(mesh)
    assert all(edge.is_manifold for edge in bm.edges)
    assert bm.calc_volume(signed=True) > 0
    bm.free()
    shade = mesh.color_attributes.new(name='Shade', type='FLOAT_COLOR', domain='POINT')
    for dest, colour in zip(shade.data, colours):
        dest.color = colour
    uv = mesh.uv_layers.new(name='UV')
    for face in mesh.polygons:
        face.use_smooth = name != 'Toolstone' and len(face.vertices) in (3,4)
        axes = sorted(range(3), key=lambda k: abs(face.normal[k]))[:2]
        for loop in face.loop_indices:
            v = mesh.vertices[mesh.loops[loop].vertex_index].co
            index = mesh.loops[loop].vertex_index
            height = v[axes[1]]+.5+(1 if name == 'ResidentHead' else 0)
            if roots is not None and index in roots:
                height = 1.5+.20*roots[index]
            uv.data[loop].uv = (v[axes[0]]+.5+regions[index],height)
    if name in ('UpperLimb','LowerLimb'):
        # Both halves meet at the same radius in the adult rig.
        # Continue one spherical normal field across their overlap.
        upper = name=='UpperLimb'
        def joint_normal(index):
            x,y,z = mesh.vertices[index].co
            h = z-(.5 if upper else -.5)
            if (h if upper else -h)<-.001:
                return (0.,0.,0.)
            scale = .32/(.115 if upper else .098)
            return (x,y,h*scale*scale)
        mesh.normals_split_custom_set([joint_normal(loop.vertex_index) for loop in mesh.loops])
    if locks:
        # Shade the tapered hair along the head. A normal around the
        # narrow cross-section makes every lock read as a separate rod.
        # Zero keeps the original split normal everywhere else.
        def direction(index):
            if regions[index] == 2:
                # The almond-shaped proxy slopes into the temple. Its
                # geometric normals would aim each cornea outwards.
                x,y,z = mesh.vertices[index].co*100.
                t = (abs(y)-3.2)/1.49
                if x > 9.60-.68*t-.41*t*t-.42:
                    return (1.,(abs(y)-3.2)*(.84 if y>0 else -.84),.9*(z+.2))
            if regions[index] == .29:
                # The lower lid blends into the cheek. The six-sided
                # strip's underside would otherwise cast a second lash.
                x,y,z = mesh.vertices[index].co*100.
                t = (abs(y)-3.2)/1.49
                rim = max(0.,1.-t*t)**.67
                height = z+.2-.14*t
                mid = 9.60-.68*t-.41*t*t-.52
                if x>mid and abs(t)<.95:
                    turn = (.68+.82*t)/1.49
                    if height>0.:
                        # Continue the upper fold over the globe, leaving
                        # the lash line turned slightly down at the margin.
                        rise = (height-.60*rim)/(.018+.12*rim)
                        return (1.,turn if y>0 else -turn,.43*rise-.085)
                    rise = (height+.51*rim)/(.018+.12*rim)
                    return (1.,turn if y>0 else -turn,.24*rise-.045)
            # The two root rings turn sharply into the forehead. Continue
            # the scalp normal over that buried lip to avoid a lit stripe.
            # At the crown the rings converge on a small closing face.
            # Give its corners and the neighbouring strips one continuous
            # normal field. The material supplies the local fibre relief.
            if index not in locks and not (index in roots and (
                    mesh.vertices[index].co.z>.11 or
                    (roots[index]<.09 and mesh.vertices[index].co.x>.01))):
                return (0.,0.,0.)
            x,y,z = mesh.vertices[index].co*100.
            return ((x+.64)/11.46**2,y/9.12**2,(z-2.)/11.94**2)
        mesh.normals_split_custom_set([direction(loop.vertex_index) for loop in mesh.loops])
    obj = bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    mesh.materials.append(bpy.data.materials.get(material) or bpy.data.materials.new(material))
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.export_scene.fbx(filepath=str(OUT/(name+'.fbx')), use_selection=True,
        object_types={'MESH'}, axis_forward='X', axis_up='Z', apply_unit_scale=True,
        bake_anim=False, mesh_smooth_type='FACE', colors_type='LINEAR')
    print('TCE_RESIDENT_MODULE',name,len(mesh.vertices),len(mesh.loop_triangles))


def rings(rows):
    return [(z,x,y,0,0) for z,x,y in rows]


# Crowd profiles occupy the same metre envelope as the old primitives.
# Keep the segment ends at the joint stations and the head facing X.
component('CrowdBody','CitizenMaterial',[
    (rings([(-.50,.5,.50),(-.15,.41,.39),(.22,.48,.45),
            (.36,.43,.50),(.43,.34,.43),(.50,.25,.19)]),(1.,1.,1.),0.)
],n=8)
component('CrowdHead','HeadMaterial',[
    ([(-.50,.21,.25,.14,0),(-.30,.39,.4,.059,0),
      (-.08,.5,.46,0,0),(.19,.48,.5,-.02,0),
      (.38,.38,.40,-.024,0),(.50,.19,.23,-.045,0)],(1.,1.,1.),0.)
],n=8)
component('CrowdLimb','LimbMaterial',[
    (rings([(-.50,.43,.43),(-.31,.5,.5),(.25,.41,.41),
            (.50,.33,.33)]),(1.,1.,1.),0.)
],n=6)

# Origin at the rig hip. A flared hem, gathered waist, belt and collar.
component('WorkTunic','FibreMaterial',[
    (rings([(-.140,.158,.229),(-.134,.161,.232),(-.120,.160,.230),
            (-.105,.156,.222),(.04,.147,.20),
            (.134,.118,.159),(.175,.135,.175),(.30,.14,.188),
            (.394,.138,.211),(.439,.13,.225),(.477,.115,.232),
            # Carry the yoke over the cap before it turns toward the
            # neck. Draw the loss of width across three rings.
            (.498,.111,.224),(.518,.099,.194),(.529,.086,.146),
            (.531,.084,.131),(.535,.083,.119),(.539,.078,.099),
            (.541,.066,.078),(.538,.059,.069),(.529,.055,.063),
            (.503,.047,.051)]),(.88,.84,.76),.035),
    (rings([(.108,.134,.179),(.116,.136,.18),(.15,.133,.176),
            (.158,.13,.173)]),(.24,.16,.09),.013),
])

# Shoulder pivot. Fold back a short sleeve above the elbow. The doubled
# fabric and dark stitched edge share the tunic's dye and instance.
component('WorkSleeve','FibreMaterial',[
    (rings([(-.228,.062,.062),(-.196,.066,.065),(-.174,.073,.073),
            (-.155,.068,.068),(-.115,.081,.078),(-.073,.079,.081),
            (-.038,.081,.081),(.002,.076,.075),(.027,.062,.061),
            (.050,.036,.036),(.063,.009,.009)]),(.88,.84,.76),.035),
    (rings([(-.239,.067,.067),(-.233,.075,.075),(-.211,.074,.074),
            (-.202,.078,.078),(-.192,.077,.077),(-.187,.070,.070)]),
     (.64,.54,.40),.035),
    (rings([(-.229,.076,.076),(-.223,.076,.076)]),(.32,.23,.15),.035),
],n=16)

# Sculpt a single surface from jaw to crown. Coordinates below are cm.
# Allocate the densest part of each ring to the mouth, nose and orbits.
skin = (.53,.31,.18)
hair = (.055,.031,.018)


def portrait():
    if TARGETS and TARGETS.isdisjoint({'ResidentHead','LooseHair'}):
        return
    vertices, faces, colours, regions = [], [], [], []

    def shell(rows, count, sample, region=0):
        start = len(vertices)
        for j, row in enumerate(rows):
            for i in range(count):
                x,y,z,colour = sample(row, tau*i/count)
                vertices.append((x*.01,y*.01,z*.01))
                colours.append((*colour,1.))
                regions.append(region)
                if j:
                    k = start+j*count+i
                    other = start+j*count+(i+1)%count
                    faces.append((k-count,other-count,other,k))
        faces.append(tuple(reversed(range(start,start+count))))
        faces.append(tuple(range(len(vertices)-count,len(vertices))))

    def soft(q):
        return exp(-q*q)

    def sculpt(row, angle):
        z, front, back, width = row
        # Retain all 29 front stations, including both temples. Spread
        # ten intervals evenly around the simpler back of the cranium.
        step = round(angle*38/tau)
        if 14.<step<24.:
            edge = tau*14/44-.69*sin(tau*14/44)
            a = edge+(tau-2.*edge)*(step-14.)/10.
        else:
            theta = (step if step<=14. else step-38.)*tau/44
            a = theta-.69*sin(theta)
        side = sin(a)
        y = width*side
        x = (front-back)*.5+(front+back)*.5*cos(a)
        u = abs(y)
        if cos(a) < .22:
            return x,y,z,skin
        # Malar and orbital planes, the ridge above the eye and the temple.
        r = (u-3.2)/1.65
        socket = soft(r)*soft((z+.15)/1.08)
        cheek = soft((u-4.1)/2.25)*soft((z+2.6)/1.65)
        x += .49*cheek-.59*socket+.41*soft(r*.8)*soft((z-1.17)/.74)
        # Carry the orbital rim into the cheek. Recess the upper fold
        # slightly and support the lower lid back to the outer corner.
        rim = soft((u-3.63)/2.27)
        x += rim*(.74*soft((z+.17)/1.34)+.18*soft((z+.92)/.52))
        # Preserve the almond opening across the facing part of the
        # socket while keeping both canthi embedded in the cheek.
        inset = max(0.,1.-((u-3.2)/1.55)**4)
        x -= .37*inset*soft((z+.18)/.88)
        # Carry the skin up under the floating edges of the lids.
        # Keep the tear ducts, canthi and exposed corneas in place.
        x += .225*soft(((u-3.2)/.97)**2)*soft((z+.18)/1.12)
        x -= .13*soft(r)*soft((z-.69)/.21)
        x -= .32*soft((u-6.3)/1.2)*soft((z-1.1)/1.8)
        # Wrap the lateral rim over the globe. Taper into the temple
        # and the cheekbone without narrowing the inner tear duct.
        outer = soft((u-4.24)/.88)
        x += outer*(.171*soft((z+.12)/1.10)+.062*soft((z+.81)/.49))
        x += .145*soft((u-5.4)/1.16)*soft((z+.82)/1.86)
        # Blend the infraorbital pad into the cheek below the lash.
        x += .092*soft((u-3.42)/.86)*soft((z+.97)/.42)
        # Ease from the malar prominence into the buccal fat and chin.
        x += .32*soft((u-3.38)/2.3)*soft((z+5.19)/2.68)
        x -= .28*soft((u-4.87)/1.42)*soft((z+5.46)/1.79)
        x += .27*soft(y/2.27)*soft((z+9.10)/1.12)
        x -= .23*soft((u-2.24)/.98)*soft((z+8.13)/1.63)
        # Carry the cheekbone out toward the ear. Round the cheek below
        # the orbit and narrow it under the arch before the jaw turns.
        # Fade out before both canthi, the lip seam and the temple.
        arch = soft((u-5.12)/1.84)*soft((z+2.83-.22*(u-4.)) / 1.23)
        hollow = soft((u-5.12)/1.31)*soft((z+5.74)/1.66)
        pad = soft((u-2.96)/1.18)*soft((z+3.85)/1.53)
        mask = min(1.,max(0.,(u-1.55)/.91))*min(1.,max(0.,(-z-1.1)/.85))
        x += mask*(.35*arch-.23*hollow+.29*pad)
        # Let the lower cheek run down to the angle of the jaw.
        # Ease the abrupt transition into the underside of the chin.
        masseter = soft((u-5.11)/1.72)*soft((z+6.79)/1.85)
        # Distribute the muscle down the ramus and soften the ledge
        # below the cheekbone at the level of the mouth.
        x += .14*masseter
        y *= 1.+.021*masseter
        buccal = soft((u-4.93)/1.57)*soft((z+4.93)/2.04)
        x += .31*buccal
        y *= 1.+.022*buccal
        x -= .36*soft(y/2.84)*soft((z+10.39)/1.37)
        # Turn the chin underneath the lower lip. Leave the moving
        # lip stations and the collar envelope at their original depth.
        x -= .31*soft((u-3.11)/1.35)*soft((z+9.14)/1.07)
        x -= .17*soft(y/1.94)*soft((z+7.59)/.49)
        # A narrow root and a widening dorsum meet the wings of the nose.
        tip = soft((z+3.22)/.98)
        wing = soft((u-1.26)/.49)*soft((z+3.68)/.55)
        bridge = soft(u/(1.01+.08*tip))
        x += bridge*(1.14*soft((z+1.94)/2.42)+1.24*tip)+1.16*wing
        # Recess the nares between the columella and each alar rim.
        # Keep the opening in the skin through bridge and jaw variation.
        recess = soft((u-.87)/.38)*soft((z+4.07-.25*(u-.87))/.202)
        x -= .39*recess
        x -= .13*soft((u-1.75)/.275)*soft((z+3.68)/.61)
        x += .43*soft(y/.39)*soft((z+4.05)/.51)
        x += .14*soft(y/.83)*soft((z+3.21)/.78)
        x += .19*soft((u-1.23)/.40)*soft((z+3.71)/.35)
        x -= .31*soft(y/1.81)*soft((z+4.56)/.46)
        x -= .20*soft((u-1.69+.36*(z+4.0))/.36)*soft((z+4.85)/1.45)
        # Round the mouth into the cheek. Fill out the outer cheek
        # above a short fold, then draw the corners back into it.
        # Leave the centre of the moving lips fixed for hand contact.
        outer = min(1.,max(0.,(u-.56)/1.11))
        outer *= outer*(3.-2.*outer)
        fold = u-1.74+.41*(z+4.03)
        x += outer*(.26*soft((fold-.76)/.81)*soft((z+5.17)/1.26)
                    -.14*soft(fold/.37)*soft((z+5.16)/1.22))
        x -= outer*.28*soft((u-2.24)/.66)*soft((z+6.03)/.55)
        # Taper the jaw toward a curved chin. Keep the lip anchor
        # and the rear of the neck fixed through the collar.
        taper = min(1.,max(0.,-z-7.1))*soft((z+9.39)/1.45)*min(1.,max(0.,(x-1.8)/4.6))
        x -= taper*(.22+.36*soft((u-3.25)/1.67))
        y *= 1.-.081*taper
        # Lips share their outer edge with the face. Keep the corners inset.
        mouth = exp(-(y/2.34)**4)
        line = z+6.12-.09*soft(y/.39)-.105*(y/2.15)**2
        upper = soft((line-.29-.13*soft((u-.57)/.29))/.30)
        lower = soft((line+.37)/.35)
        crease = soft(line/.132)
        # Carry the central facial plane into the upper lip. Recede
        # below the vermilion and broaden the pad over the chin.
        chin = min(1.,max(0.,(-z-6.64)/1.98))
        chin *= chin*(3.-2.*chin)
        x += mouth*(.57*upper+.50*lower+.63-.12*crease)
        x -= .25*chin*mouth*soft((z+8.22)/.86)
        x -= .17*outer*mouth*soft((line+.41)/.53)
        x += .11*outer*soft((u-2.88)/.85)*soft((z+7.98)/.76)
        x += outer*mouth*(.17*upper+.16*lower-.10*crease)
        x -= .19*soft((z+7.38)/.41)*soft(y/1.54)
        x += .25*soft((z+4.68)/.69)*soft((u-.43)/.25)
        lip = min(1.,mouth*(upper+lower+.92*crease))
        shadow = 1.-.30*socket-.14*wing-.14*soft((u-2.06)/.36)*soft(line/.29)
        colour = tuple(((1.-lip)*c+lip*d)*shadow*(1.-.73*mouth*crease)
                       for c,d in zip(skin,(.38,.126,.09)))
        return x,y,z,colour

    jaw = [(-11.1,7.93,-3.8,1.97),(-10.55,9.21,-1.5,3.69),
           (-9.6,9.76,1.7,4.98),(-8.6,9.59,3.2,5.72),
           (-7.5,9.55,4.6,6.08),(-7.05,9.74,5.1,6.27)]
    middle = [(z,9.88-.11*soft((z+4.2)/.94),5.6+.56*(z+7),6.4+.23*(z+7))
              for z in (-6.75,-6.51,-6.26,-6.07,-5.9,-5.64,-5.34,-4.74,
                        -4.46,-4.23,-4.06,-3.88,-3.52,-3.21,-2.91,-2.32,-1.54)]
    skull = [(-.94,9.98,9.1,7.72),(-.52,10.,9.36,7.73),
             (-.19,10.,9.49,7.75),(.27,10.,9.64,7.78),(.72,10.,9.76,7.8),
             # Brows grow on the ridge itself. Round the transition into the forehead.
             (1.,9.99,9.87,7.84),(1.3,9.98,9.98,7.88),(1.68,9.99,10.08,7.93),
             (2.,9.98,10.16,7.97),(3.7,9.81,10.32,8.1),
             (5.7,9.42,10.,8.),(7.5,8.48,9.37,7.46),(9.1,6.94,7.93,6.3),
             (10.61,4.24,5.03,4.2),(11.2,1.8,2.4,2.)]
    shell(jaw+middle+skull,38,sculpt)

    def ellipsoid(at, size, colour, region=0, count=10):
        def ring(a, b):
            return (at[0]+size[0]*cos(a)*cos(b), at[1]+size[1]*cos(a)*sin(b),
                    at[2]+size[2]*sin(a),colour)
        shell((-1.38,-.82,0,.82,1.38),count,ring,region)

    for sign in (-1,1):
        # Almond opening and two curved lids follow the fall of the orbital rim.
        def orbital(t):
            return 9.60-.68*sign*t-.41*t*t,sign*3.2+t*1.49,-.2+.14*sign*t

        def eye(t, a):
            x,y,z = orbital(t)
            f = (1.-t*t)**.67
            return x-.42+.55*f*cos(a),y,z-f*sin(a)*.534,(.48,.408,.328)

        def lid(t, a):
            x,y,z = orbital(t)
            f = (1.-t*t)**.67
            h = .60 if upper else -.51
            c = (.415,.198,.119) if upper else (.49,.237,.143)
            # Bury both ends in the socket. The rim should never form
            # a detached tube when the face is seen in profile.
            # The gap narrows faster than the lashes approach the corners.
            # Retain a small overlap when the blink closes both arcs.
            thickness = .018+.12*f
            # Let the lip of each rim sweep over the raised outer pad
            # before the buried corner. Leave the root inside the face.
            flare = soft((sign*t-.81)/.255)
            depth = .676*(.14+.86*f)+.194*flare
            return x-.52+depth*cos(a),y,z+h*f-thickness*sin(a),c

        span = [-.995,-.86,-.61,-.32,0.,.32,.61,.86,.995]
        shell(span,10,eye,2)
        for upper in (True,False):
            # Keep the lids in the skin slot and distinguish them from
            # the socket so the shader can move them without a seam.
            shell(span,6,lid,.29)
        # Work from the attachment inside the skull around the rolled
        # helix and back down into the concha. The lobe blends into the
        # cheek. Both ears wind outward, with the canal toward the nose.
        def ear(row, a):
            radius, depth, shade = row
            h = -sign*sin(a)
            v = radius*h
            forward = radius*cos(a)
            lobe = soft((v+.77)/.25)
            x = -.46-.28*v+(1.47+.27*v)*forward+.25*lobe
            z = -1.91+2.96*v-.12*forward
            # The antihelix sweeps behind the canal and forks towards
            # the upper rim. Offset the low notch between the two knobs.
            arch = soft((radius-.51)/.14)*soft((forward+.39)/.45)
            fork = soft((v-.32-.32*forward)/.11)*soft((forward+.08)/.4)
            tragus = soft((forward-.49)/.19)*soft((v+.10)/.19)
            knob = soft((forward+.04)/.17)*soft((v+.43)/.12)
            canal = soft((forward-.19)/.24)*soft((v+.12)/.24)
            notch = soft((forward-.27)/.15)*soft((v+.34)/.15)
            relief = .34*arch+.31*fork+.52*tragus+.29*knob-.24*canal-.24*notch
            # Tip the open bowl forwards. Keep the leading rim
            # tucked in so the cheek meets the ear above the lobe.
            y = depth+.46*v-.58*forward+relief
            # Fill the soft lobe below the folds. Roll its leading
            # edge in toward the jaw rather than ending on a flat wall.
            if depth>8.:
                y += lobe*(8.83-depth)*.74
                y -= .27*max(0.,forward)+.14*lobe
                y -= .12*soft((v+.44)/.22)*soft((forward-.4)/.26)
            # Fold the leading cartilage back into the skin. Use
            # the same displacement on both sides of the thin rim.
            join = min(1.,max(0.,(x-.23+.33*lobe)/.68))
            join *= join*(3.-2.*join)
            y -= join*(.83-.44*v+.28*lobe)
            # Round the underside back up into the jaw. Let the
            # lobe project below the attachment, away from the skin.
            lower = min(1.,max(0.,(-v-.57)/.38))
            lower *= lower*(3.-2.*lower)
            z += lower*(.36*join-.15+.29*max(0.,forward))
            y -= lower*(.31+.19*join)
            tone = shade*(1.+.51*relief-.33*canal)+.16*lobe
            blend = join*min(1.,max(0.,(8.71-y)/1.25))
            return x,sign*y,z,tuple(c*tone*(1.-blend)+d*blend
                                    for c,d in zip((.53,.235,.132),skin))
        shell([(.42,6.47,.73),(.87,7.88,.86),(1.,8.71,.93),
               (.92,9.12,1.),(.80,9.06,.91),(.69,8.61,.48),
               (.51,8.91,.84),(.31,8.61,.62),(.11,8.47,.47)],16,ear)

    # Sweep the hairline around each ear to the nape. The crown and
    # gathered sections use one continuous material in head space.
    def crown(t, a, redistribute=True):
        # Resolve the turn over the forehead and the narrow part
        # more finely than the rounded nape. Use the same remap on
        # every row so the longitudinal strips stay in order.
        if redistribute:
            a -= .23*sin(a)
        edge = -2.8+9.0*max(0.,cos(a))**.69-3.8*max(0.,-cos(a))
        # Sweep above the helix instead of cutting through the ear.
        edge += 3.94*soft(cos(a)/.235)
        edge += .26*sin(5*a)+.12*sin(9*a+.61)-.33*soft(sin(a)*5.)
        # A narrow sideburn ahead of the ear. Pull the temple against
        # the skin instead of leaving a hard shelf along the forehead.
        edge -= .77*soft((cos(a)-.36)/.18)
        # Stagger the upper bands to break the straight horizontal
        # silhouette across the crown. Keep the three root rings fixed.
        if t>.09:
            t += .14*t*(1.-t)*sin(4.*a+.8+2.7*t)
        z = edge+(13.92-edge)*t
        sweep = a-.23*sin(3.*t+.4)
        lift = .19*sin(12*sweep)+.13*sin(7*sweep+z*.25)
        # Ease the ridges into the rolled rim. Adjacent roots must
        # not rise abruptly on either side of the part.
        lift *= 1.-.74*max(0.,cos(a))*soft(t/.145)
        radius = (1.-max(0.,(z-2.)/11.94)**2)**.5
        # Keep the ridge relief through the turn toward the top.
        # The previous radial profile flattened at the pole.
        z += lift*max(0.,(z-5.)/9.)**2*radius*1.92
        # Turn the rim into the scalp. Roll the nape back into the neck
        # while keeping clearance over the temples even on a close cut.
        fit = .81 if t==0. else 1.-.081*soft((t-.018)/.082)
        # Ease out of the skin gradually at the temples. Leave the
        # upper skull and the swept-back locks at their original depth.
        if t>0.:
            fit -= .034*max(0.,cos(a))**.5*soft((t-.034)/.068)
        taper = max(0.,-z/6.6)**2
        # The back of the neck is about 6 cm behind the head pivot.
        # Close the low rim into that volume even at the centre back.
        back = max(0.,-cos(a))
        x = -.64+(11.46+lift-(3.15+2.38*back)*taper)*radius*fit*cos(a)
        y = (9.12+lift-(.76+1.95*back)*taper)*radius*fit*sin(a)
        return x,y,z,hair
    # Keep a continuous distance from the edge in the hair V channel.
    # Spend the same triangle budget on the hairline rather than the
    # near-flat last centimetre above the crown.
    rows = [0.,.018,.067,.195,.419,.658,.843,.958,.998]
    around = 40
    roots = {len(vertices)+i: rows[i//around] for i in range(len(rows)*around)}
    shell(rows,around,crown,1)
    strands = len(vertices)
    # Overlapping tapered sections follow the hairline from the part
    # to the temples and behind the ears. Sink each root inside the cap.
    # Cross sections use radial thickness and vertical width in cm.
    for sign in (-1,1):
        for i,(root,span,rise,drop) in enumerate((
                # Lift the first sweep clear of the rolled hairline.
                # The part opens into the scalp, below the swept lock.
                (-.09,.66,.24,.17), (.09,.74,.47,.27),
                (.41,.61,.20,.17), (.58,.73,.73,.31),
                (.96,.51,.36,.15), (1.20,.58,.63,.36),
                (1.68,.59,.28,.18), (2.05,.66,.53,.36))):
            def lock(row, a):
                s, height, scale = row
                theta = sign*(root+s*span)+.07+.037*sin(i*7.+sign)
                # Sweep the tufts back from the lower rim. Both narrow
                # ends bury in the cap, leaving the broader belly exposed.
                level = rise+.06-s*drop*.52+.051*sin(4.*s+.4*sign)
                x,y,z,_ = crown(max(.018,level),theta,False)
                # Curve the section with the crown so the high locks
                # rise above it instead of sinking into the forehead.
                tilt = .97*max(0.,(z-2.)/11.94)
                radial = (1.-tilt*tilt)**.5
                # Embed the flat leading lock more deeply. Its narrow
                # lower edge otherwise casts a black wedge at the part.
                depth = height+(.225 if i==0 else .282)*scale*cos(a)
                width = (.31+.073*sin(5.*i+sign))*scale*sign*sin(a)
                reach = depth*radial+width*tilt
                z += depth*tilt-width*radial
                return x+reach*cos(theta),y+reach*sin(theta),z,hair
            shell([(0.,-.49,.44),(.36,-.18,1.),(.70,-.16,.63),(1.,-.45,.10)],4,lock,1)
    # Fine, closed sections above the swept locks. Sample the actual
    # faceted cap so roots stay buried even on its shallow upper slope.
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    scalp = BVHTree.FromPolygons([Vector(p)*100. for p in vertices],
                                  [f for f in faces if f[0] in roots])
    for sign in (-1,1):
        for i,(start,span,lift,fall) in enumerate((
                (-.07,.43,.17,.06),(.18,.48,.27,.10),(.57,.43,.19,.10),
                (.72,.53,.38,.14),(.27,.68,.81,.14),(1.03,.47,.54,.14),
                (.83,.66,.91,.10),(1.34,.42,.41,.17),(1.68,.49,.75,.11))):
            def wisp(row, a):
                s, height, scale = row
                az = sign*(start+s*span)+.036*sin(i*7.+sign)+.08
                t = lift-s*fall+.029*sin(4.*s+2.*i+.32*sign)
                p = Vector(crown(t,az,False)[:3])
                n = Vector(((p.x+.64)/11.46**2,p.y/9.12**2,(p.z-2.)/11.94**2)).normalized()
                hit = scalp.ray_cast(p+n*2.,-n)[0]
                assert hit is not None
                side = Vector((-sin(az),cos(az),0.)).cross(n).normalized()*sign
                point = hit+n*(height+.056*scale*cos(a))+side*(.092*scale*sin(a))
                return *point,hair
            shell([(0.,-.32,.69),(.24,.12,1.),(.54,.215,.74),
                   (.81,.12,.52),(1.,-.32,.31)],3,wisp,1)
    bun = len(vertices)
    roots.update((i,1.) for i in range(strands,bun))
    ellipsoid((-10.22,0,-2.81),(4.47,4.84,4.42),hair,1,14)
    # Tag only the knot within the hair interval. Vertex deformation
    # can draw the entire closed shell into the skull for short hair.
    for i in range(bun,len(vertices)):
        regions[i] += .31
    if not TARGETS or 'ResidentHead' in TARGETS:
        finish('ResidentHead','PortraitMaterial',vertices,faces,colours,regions,roots,range(strands,bun))
    if TARGETS and 'LooseHair' not in TARGETS:
        return

    # Fine silhouette on the nearest heads. Sweep closed triangular
    # fibres along the exported scalp. Both ends bury into its triangles.
    # V above 1.8 carries the bending weight, zero at each anchor.
    vertices, faces, colours, regions, roots = [], [], [], [], {}
    for sign in (-1,1):
        for i in range(30):
            for j in range(3):
                phase = 2.39996*i+.73*sign
                start = -.11+2.63*((i*.381966+.06)%1)+.027*sin(j+phase)
                sweep = .40+.14*sin(phase+.15*j)+.07*j
                rise = .105+.80*((i*.713+.09*sign)%1)+.025*j
                fall = min(.18+.08*sin(phase+j*.5),rise-.065)
                arch = .43+.11*cos(phase)+.078*j
                if i%6==0:
                    start = .01+.26*(i//6)+.02*j
                    rise = .14+.035*j+.052*sin(phase)
                    fall = .03
                rings = []
                for k in range(7):
                    s = k/6.
                    az = sign*(start+s*sweep)+.08
                    t = rise-s*fall+.032*sin(5.*s+phase+.36*j)
                    p = Vector(crown(t,az,False)[:3])
                    n = Vector(((p.x+.64)/11.46**2,p.y/9.12**2,(p.z-2.)/11.94**2)).normalized()
                    hit = scalp.ray_cast(p+n*2.,-n)[0]
                    assert hit is not None
                    bend = sin(s*tau*.5)**2 if 0<k<6 else 0.
                    height = -.37 if not bend else arch*(.49+.51*bend)+.036*sin(phase+k)
                    rings.append((hit+n*height,n,bend))
                def strand(k, a):
                    center, normal, bend = rings[k]
                    tangent = (rings[min(6,k+1)][0]-rings[max(0,k-1)][0]).normalized()
                    across = tangent.cross(normal).normalized()
                    radial = across.cross(tangent)
                    width = (.032+.012*cos(phase+j))*(1.-.52*k/6.)
                    point = center+width*(radial*cos(a)+across*sin(a))
                    return *point,hair
                base = len(vertices)
                shell(range(7),3,strand,1)
                for k in range(21):
                    roots[base+k] = 1.6+rings[k//3][2]
    finish('LooseHair','PortraitMaterial',vertices,faces,colours,regions,roots,range(len(vertices)))
    print('TCE_LOOSE_Z_CM',min(p[2] for p in vertices)*100,max(p[2] for p in vertices)*100)

portrait()

# Fit the existing +/-50 cm neck endpoints. Broaden the base into the
# garment and the nape into the skull, leaving space below the jaw.
component('ResidentNeck','PortraitMaterial',[
    ([(-.5,.63,.74,-.034,0),(-.37,.592,.669,-.035,0),
      (-.30,.555,.57,-.029,0),(-.235,.51,.505,-.032,0),
      (-.12,.463,.427,-.04,0),(.025,.431,.405,-.034,0),
      (.135,.459,.414,-.02,0),(.235,.505,.46,-.012,0),
      (.36,.609,.515,-.023,0),(.5,.65,.55,-.035,0)],(.53,.296,.169),.006),
],n=16)

# Unit envelopes for the observer. The centre of each side at Z=0
# touches the palm. Keep ties, tapered ends and folds inside that span.
def binding(z, radius, width=.025):
    return (rings([(z-width,radius-.024,radius-.024),
                   (z,radius,radius),(z+width,radius-.024,radius-.024)]),
            (.39,.235,.102),.008)


component('WaterSkin','LoadMaterial',[
    (rings([(-.50,.047,.19),(-.465,.196,.34),(-.38,.339,.424),
            (-.26,.395,.48),(-.13,.41,.496),(0.,.39,.50),
            (.135,.343,.461),(.235,.28,.389),(.31,.19,.28),
            (.357,.105,.154),(.39,.087,.116),(.466,.079,.092)]),
     (.207,.084,.034),0),
    (rings([(.36,.112,.15),(.38,.117,.155),
            (.43,.103,.134),(.446,.085,.103)]),(.37,.235,.103),.02),
    (rings([(.433,.072,.084),(.47,.079,.095),
            (.483,.069,.079),(.50,.065,.075)]),(.237,.128,.056),.02),
],n=16)

component('WrappedLoad','LoadMaterial',[
    (rings([(-.5,.3,.32),(-.42,.41,.45),(-.16,.45,.479),(0.,.46,.5),
            (.09,.455,.487),(.245,.38,.42),(.36,.15,.15),(.41,.095,.106),
            (.485,.224,.21),(.5,.12,.14)]),(.36,.267,.149),.023),
    binding(.365,.168),binding(.398,.141),
],n=16)

# Gather the cut stems through two compressed bands. The centre
# ring stays on both palm targets. Use the triangle budget at the
# irregular cuts where the individual ends break the silhouette.
reeds = [(rings([(-.391,.442,.45),(-.22,.446,.451),(0.,.467,.50),
                 (.18,.438,.452),(.345,.434,.456)]),(.58,.326,.085),0.),
         binding(-.22,.468,.022),binding(.18,.467,.022)]
for sign in (-1,1):
    for i in range(24):
        a = tau*i/24+.13*sign
        root = .385 if i%3 else .245
        tip = root+.054+.026*sin(7.*a)
        low = sign*(.29 if sign>0 else .337)
        high = sign*(.50-(.0049 if sign>0 else .0037)*((i*7)%24))
        radius = .041 if i%3 else .068
        cuts = [(low,radius,radius,root*cos(a),root*sin(a)),
                (high,.58*radius,.61*radius,tip*cos(a+.04),tip*sin(a+.04))]
        shade = .74+.11*((7*i)%5)
        reeds.append((cuts if sign>0 else cuts[::-1],
                      (.72*shade,.414*shade,.109*shade),0.))
component('ReedBundle','LoadMaterial',reeds,n=12)

# Firewood ends vary in length and diameter. Two bands bind the sticks.
sticks = []
for i in range(7):
    a = i*tau/6 + tau/4
    x,y = (.33*cos(a),.33*sin(a)) if i<6 else (0,0)
    r = .17 if i<6 else .198
    lo,hi = -.5+(i%3)*.025,.5-((i+1)%4)*.017
    sticks.append(([(lo,r*.91,r*.91,x,y),(lo+.02,r,r,x,y),
                    (hi-.034,r*.88,r*.92,x,y),(hi,r*.84,r*.85,x,y)],
                   (.147+.02*(i%3),.069,.021),.038))
component('SplitWood','LoadMaterial',sticks+[binding(-.23,.495,.043),binding(.21,.475,.04)],n=8)

# A small, faceted stone core. The central flat faces are the two
# contact planes used by the hand solver, in metres.
component('Toolstone','StoneMaterial',[
    ([(-.023,.021,.012,0,0),(-.016,.038,.021,-.004,0),
      (-.004,.052,.026,0,.001),(.008,.046,.024,.002,-.002),
      (.019,.033,.018,-.006,0),(.023,.018,.012,0,0)],(.32,.30,.25),.115),
],n=11)

# Palm centred at the grip, fingers along +Z, contact surface at X=2 cm.
# Separate handed meshes keep instance scales positive. Fingers share the
# palm at the knuckles and curl slightly toward the working surface.
# The FBX import into Unreal mirrors local Y. Precompensate so the
# left thumb lands on +Y in the solver frame and the right on -Y.
for side, name in [(1, 'LeftHand'), (-1, 'RightHand')]:
    palm = [
        (rings([(-.068,.016,.019),(-.046,.020,.028),(-.008,.020,.043),
                (.022,.016,.042),(.038,.011,.035)]),skin,0),
        ([(-.044,.012,.012,0,-side*.021),(-.021,.014,.016,.002,-side*.032),
          (.002,.011,.012,.007,-side*.047),(.017,.0087,.009,.010,-side*.056),
          (.024,.005,.006,.012,-side*.058)],skin,0)
    ]
    for y, tip in [(-.030,.104),(-.010,.112),(.010,.106),(.030,.088)]:
        size = .82 if y>.02 else .96 if y>0 else 1.
        palm.append(([(.020,.013,.011,0,side*y*.94),
                      (.039,.0108*size,.0096*size,-.0009,side*y*.99),
                      (.049,.0104*size,.0101*size,.0002,side*y),
                      (min(.061,tip-.031),.0093*size,.0088*size,.0019,side*y*1.025),
                      (min(.078,tip-.025),.0087*size,.0086*size,.0046,side*y*1.05),
                      (tip-.005,.0074*size,.0075*size,.019-.0074*size,side*y*1.08),
                      (tip,.005,.005,.013,side*y*1.08)],skin,0))
    component(name,'PortraitMaterial',palm,n=10)

# Around the midpoint of the sole, 6 cm ahead of the ankle. The section
# normal is +X. Baking into Unreal reverses Y, so the big toes face in.
for side, name in [(-1, 'LeftFoot'), (1, 'RightFoot')]:
    # (forward, bottom, top, half width, lateral centre), centimetres.
    def profile(samples):
        return [(x*.01, (hi-lo)*.005, width*.01, -(hi+lo)*.005, side*y*.01)
                for x, lo, hi, width, y in samples]

    sole = [(profile([
        (-12.25,-2.6, .2,1.4,0), (-11.5,-4.3,2.6,2.9,0),
        (-9.8,-5,4.8,3.8,0), (-7,-5,5.8,4.1,0), (-5,-4.9,5.6,4,0),
        (-3,-4.5,4.4,3.9,-.35), (0,-5,2.2,4.5,0),
        (3.5,-5,.4,5.35,0), (5.5,-5,-.8,5.55,0), (7.2,-4.8,-1.6,4.5,.7),
        (8.1,-4.5,-2.1,3,1.65)]), skin, 0)]
    for y, width, tip in [(3.72,1.49,12.25),(1.13,1.04,11.94),
                          (-.9,.96,11.22),(-2.73,.83,10.27),(-4.32,.69,9.05)]:
        sole.append((profile([
            (5.1,-4.6,-2.1,width*.78,y*.9), (7,-4.95,-1.9,width,y*.98),
            (tip-1.45,-4.8,-2.05,width*.91,y),
            (tip-.4,-4.55,-2.33,width*.8,y), (tip,-4,-2.85,width*.47,y)]),
            skin, 0))
    component(name,'PortraitMaterial',sole,n=8)

# Local Z runs from the proximal joint at -.5 to the distal joint at +.5.
# Round caps overlap at the joint even when it bends. Cross sections scale
# separately from length, so a calf and a forearm can share the same taper.
component('UpperLimb','PortraitMaterial',[
    (rings([(-.60,.09,.09),(-.565,.34,.34),(-.48,.45,.45),
            (-.29,.50,.50),(-.08,.49,.49),(.14,.44,.44),
            (.32,.37,.37),(.50,.296,.296),(.550,.260,.260),
            (.584,.178,.178),(.60,.092,.092)]),skin,0)
],n=14)
component('LowerLimb','PortraitMaterial',[
    (rings([(-.60,.108,.108),(-.569,.264,.264),(-.50,.347,.347),
            (-.34,.434,.434),(-.19,.485,.485),(-.035,.449,.449),
            (.19,.36,.36),(.37,.29,.29),(.455,.27,.27),
            (.495,.25,.25),(.52,.12,.12)]),skin,0)
],n=14)
