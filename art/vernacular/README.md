# First vernacular kit

The M2 hut vocabulary is built offline with **Blender 5.2.3 LTS**. The source
`build_kit.py` writes `vernacular-kit.blend`, twenty-two FBX modules, and `kit.json`.
It creates reusable parts, never a settlement or a complete house.

```powershell
& 'C:\Program Files\Blender Foundation\Blender 5.2\blender.exe' --background --python art\vernacular\build_kit.py
& 'C:\Program Files\Blender Foundation\Blender 5.2\blender.exe' --background --python art\vernacular\build_residents.py
tools\build-unreal.ps1 -Package
```

The second command regenerates ten original close-range resident parts
and four portable pieces in `export/`. The head pivots at the neck and the tunic moves with the trunk.
The Unreal importer checks slot names, heights (25 and 68.1 cm) and pivot
offsets, preserving the vertex colours for skin, hair, woven fabric and belt.
Use `-- ResidentHead` after the script name to rebuild only the head.

Use `-- WaterSkin WrappedLoad SplitWood ReedBundle` to regenerate only the cargo
pieces. Each has a single LoadMaterial slot and uses the original
vertex colours. At unit scale these are one metre tall. The centre
of the left and right sides is within 1.6 cm of Y = ±50 cm. Run
`validate_residents.py` to check grip width, heights, topology and
triangle budgets after reimport. The observer scales the horizontal
span from 13 to 42 cm by total mass. Wrapped goods and wood stay
30 cm tall. For water, the closed hide measures 0.389 cubic metres
at unit scale excluding its binding and stopper. Keep both palm
contacts and solve depth and height for the reported litres. Bound
height to 18–41 cm and depth to 6.5–36 cm before scaling by stature.
At these limits, or on a smaller rig, the visible volume is approximate.
Slot zero on the water instances carries litres for the relief shader.
The crossing probe checks the scaled envelope and submitted litres.
Packaged Smoke exercises 1, 3, 7.5, 10, 15 and 20 L as pure loads,
with another 35% mass in goods and with timber alone. At 20 L the
pure load reaches both clearance limits. The mixed load fits because
the extra mass spreads the hands farther apart.
The palm plane sits two adult centimetres inward from its grip pivot.
The shared load material uses `load_surface.hlsl` for grain and a
bound seam in rest coordinates, fading at distance.

The original `ReedBundle` represents `core:good/thatch` as groups
of stems around a compressed core held by two ties. The good
covers different plants. The silhouette implies no specific species.
Blender checks a 640 triangle budget, both palm pads, the spread of
cut ends and one LoadMaterial slot. All 48 tapered ends and both
ties intersect the core. The 636 triangles use UV channel 0, with
U centred at 2.5 for the core, 4.5 for the ties and 6.5 for the ends.
Other loads stay below 1.5. These bands select surface detail only.
The instance width follows the
existing mass rule. Height ranges from 43 to 79 cm before stature.
Run `-RequireThatchLoad` to check the rendered mesh and both palms
through an ordinary real-time walk.

For two hands carrying thatch, `SheafGrip.h` uses two pad stations
on each finger and three supporting planes of the compressed core.
A shared table at 0.5 cm intervals covers 13 to 42 cm before stature
scaling. The four deltas at hand channels 5–8 adjust the existing
two-joint curl by UV digit. They vanish when the grasp releases.
`validate_residents.py` checks both exports against the actual
middle ring at 291 widths. `TCE_ROUTE_PADS` measures the submitted
channels against the nominal central section. Tight loads can leave
a fingertip short even at full curl. Neither check models individual
stem contacts or the taper toward the ties.

Water is shown as a tied skin, timber and firewood as bound sticks,
thatch as a sheaf and other goods in a wrap. For mixed loads only the heavier part is
visible, with ties going to the solid cargo. These are visual estimates.
The kernel reports the good, mass and litres. The meshes neither grant
a technique nor debit stores. Use the inspector for the actual amounts.

Use `-- Toolstone` to rebuild the original flint core. It is a single
128-triangle faceted mesh with a StoneMaterial slot and no collision.
The long axis lies along X. The two flat faces are at Z = ±2.3 cm.
The Unreal instance rotates with the supporting hand and scales down
for smaller amounts. The shape is a visual estimate. It represents a
material during work and carries no inventory of its own.

The head's 5,988 triangles share one material slot. The first UV coordinate
separates the skin, hair and eye surfaces into successive unit intervals.
The hands and limbs retain their original UVs and skin slot. Unreal
assigns `HandMaterial` to the hands. `resident_grip.hlsl` bends the
fingers at two joints using each hand's instance data. A zero value
leaves the fingers in their exported pose. During round roof work
the slope limits the curl. The bracing hand holds its grip while
the moving hand opens as it comes away from the eave. The grip
pivot stays fixed. Two instance channels after grip and opposition
draw the back of the wrist toward the forearm by up to 1.75 cm
in the hand's local XY plane. The displacement vanishes at −4.6 cm.
Both palm contact stations stay fixed. Check the exported palm
triangles at full draw in 32 directions and the submitted channels
against the rendered forearm, including the unloaded walk.
A separate thumb turn follows the meal
reach and stays at zero during roof and stone work. `validate_residents.py` checks both
exported hands against the nominal contact plane at six slopes.
Individual reed tips can still pass between or through fingers.

Both hands keep 300 vertices and 576 triangles. The palm and thumb
retain five ten-point rings each. Each finger has seven rings of
6, 6, 8, 6, 6, 8 and 10 points. Bridge unequal counts in angular
order. The two added stations flank the first flexion. Shade the
roots with a continuous palm normal and carry the knuckle relief
across the join. The distal joint sits at least
2.5 cm below the fingertip in the rest pose. Keep the two contact
samples on each tip and the pair on the palm. Check the projected
area of each triangle relative to its rotated rest normal during
the thumb sweep and at full grip. The vertex normals turn with
the same two angles or the thumb rotation in `resident_grip.hlsl`.
Transform the result from instance space before interpolation.
Only the meal reach adds extra flex to the outer two fingers.
The leading middle fingertip targets the upper lip. Keep the vertex
at z = −5.90 cm and the matching FWalker::UpperLipX equation in sync
with the loft and resident_shape.hlsl. The Blender validator rotates
the curled left hand into head space and tests it against sampled
skin surfaces. For a meal, rotate the contact pose by a further -14 degrees
about the palm Y axis and limit swing from the forearm to 22.5 degrees.
Match the ten exported rim points and the forearm taper to the readback
in ObserverEntrance.cpp. Recheck the packaged -RequireBite case after changing
finger shape, curl, head scale or expression. The kernel supplies
any actual good held or consumed.

A continuous loft shapes jaw, mouth, cheeks, nose, eye sockets and skull.
The face key varies nasal breadth, projection and tip height below
the inner corners of both eyes. The displacement ends above the lip.
Both lids follow the slope of each socket over three exposed
vertices per section. The upper lid turns down toward the lashes.
The lower lid turns more gently into the cheek. Verify the normals
imported from the FBX at all 84 vertices. Ray cast against the face
alone to check the 4.4 mm projection at the corneal centre. At
9.09 mm toward the temple the exposed surface stands about 1.3 mm
above the skin. At 12.81 mm it is buried. The lid extends over
that transition. Verify the blink overlap separately. The shader
turns covered skin normals toward the cheek and keeps the iris
facing forward until gaze changes.
Two additional rings under the nose replace separate dark inserts.
The FBX check measures both hollows against the bridge of skin in
the middle and the outer rim. Material occlusion follows the same
rest coordinates as the mesh so it stays put during a bite.
The brows follow the skin over the orbital ridges. The shader tapers
the hairs toward the temples and filters detail at a distance. The
lids, eyes, ears, crown and knot share the head pivot. The fitted
neck spans the original collar and nape targets. The FBX check reads back
the three regions, knot, centreline profile, eyes, height and neck taper.

[`resident_lids.hlsl`](../../unreal/Tools/resident_lids.hlsl) supplies
the same opening to the vertex and surface shaders. It follows gaze
and closes both lids onto one sloped seam. Check the seven exposed
stations on each exported lid against all 256 appearance keys at
level and maximum downward gaze. The CPU approximation measures
vertical overlap and open clearance, not light leakage at every angle.

The 316-triangle neck uses negative U to isolate skin detail from
the limb and head regions. The mesh spans −50 to +50 local cm with
two adult cm of overlap at each end. Share 55% of the projected
chest-to-head angle about the fitted neck axis. Project before
turning, especially when the cheek is lowered to the floor.

Each ear rolls from the root around the rim and into the bowl in one
closed surface. The export check casts rays against each ear, checks
the root against the head and measures the depth of the hollow.
Four rays per side also compare the forward edge and lobe against
the skin at the same X and Z, with a 2.5 mm tolerance in rest pose.
Check shadow contrast separately with `check-portrait-surface.py --check-ear`
on matching side-lit turns as described in the M3 demo guide.

Keep the head in a separate V band around 1.5 before Unreal import.
For rapid blinks, the portrait uses UE 5.8 Temporal Responsiveness
on the eye and moving lid UV islands. The signed interpolant carries
the normal lid value or −1 minus that value during transitions. Decode
before shading, including on the first open frame. The vertex inputs
remain unchanged. The renderer setting uses one velocity depth bit
project-wide. Test with `tools/check-blink-surface.py` and add
`--shadow --reopening` on the steady view through the blink. The
reopening check needs the same camera angle before the head turn.

Within the hair slot the crown uses V from 1.5 to 1.7 for the distance
above the rim. The overlying locks use 1.7. The crown, part and
strand flow share the same stable appearance value. The shorter cut
compresses the upper shell and retains depth over the forehead. The
longer cut shifts its part across the crown and slopes to one side.
Keep the upper shell calculation in `validate_residents.py` aligned
with `resident_shape.hlsl`. For all 256 keys it checks for intersections
against the upper skull, samples the vertical gap above each vertex and
face centre, and checks height against the original bound. Mirror Y
for the displaced part. Check every lock for scalp contact at every
key and bound the largest outward vertex distance. Check that both
corneal centres face forward after export. This is an
offline approximation. Inspect hairline and ear joins in a cooked view.

Head slots 11 through 15 hold the previous lid, horizontal and vertical
gaze, jaw and convergence for motion vectors. Resolve the previous
slot by resident as for the head transform. On a discontinuity use the
current pose. Loose hair uses a separate pool with wind starting at 11.
Run `python tools/check-face-motion.py EVIDENCE blink` after the close
walk and use `bite` after the meal. The check needs the Actions log
and recorded JPEG sequence. It compares consecutive render ticks,
including tick rollover, and requires a full action between rests.
Inspect the result in motion too. The log tests CPU submission.

The same 8-bit visual key reaches the face, neck, eight limb segments,
feet and hands. The hand material reads slot 4, all others slot 0.
[Skin shading](../../unreal/Tools/resident_skin.hlsl) permutes the key
to vary skin reflectance separately from the hair ramp. This applies
to detailed residents only. Both skin materials use the subsurface
profile. The packaged portrait check compares all submitted channels
by resident, including after the observer changes the nearest group.

The shader filters broad
waves and finer fibres separately as the head recedes. U above
1.65 in the hair interval marks the knot. The same material shades other
parts with ordinary UVs. [Local offsets](../../unreal/Tools/resident_shape.hlsl)
vary the jaw, bridge and gathered hair using the resident's stable visual
seed. Keep upper and lower lids in the U band from 0.69 to 1. The
closure channel moves both rims and masks the exposed eye together.
Sleep holds them shut. The blink phase advances with live pose updates,
freezes when paused and varies by resident. During a meal the eyes ease
away from the approaching fingers and track the hand as it descends.
The gaze uses the same clock as the arm and jaw. The vertical
component draws the inner brow down on close work. A blink relaxes
the pinch. The face key sets the rest angle and biases the two sides
of the mouth slightly differently. Jaw opening draws the corners in
and tightens the cheeks while preserving the centre of the upper lip.
Portrait channel 10 (the eleventh float) gives the inward offset
in centimetres per eye. For a reach, project half the eye spacing
through the same lateral scale as gaze using the distance to the
hands, capped at 1.1 mm and weighted by attention. Long trips and
sleep keep zero offset. Apply opposite signs in the vertex stage
before passing the horizontal gaze to the pixel stage. The eyes
are separate mesh islands entirely on opposite sides of the midline.
The existing eight interpolated scalars suffice. Test the open,
half-open and closed jaw and the gaze limits in Blender, then inspect
the turn and meal in side light. The skin, brow and lip grooves should
move with the mesh. Fine iris and lip patterns fade with pixel size.
On a fitted stepping turn, the lateral iris offset follows the signed
turn of the feet, peaks before the head and eases to zero before the
pivot ends. The same channel remains available to hand tracking. The fifth channel tints
stubble on adult male faces, using the existing age and sex fields.

Channels nine and ten carry a second stable key and age in centuries
clamped to one. In the detailed tier the second key varies cheek volume,
lip width, chin projection and jaw width independently of
hair colour. Age also changes cheek fullness and the folds around the
eyes. These are visual estimates. They imply no hereditary traits.
The lower cheek now fills the gap under the arch and recedes at
the jaw. Measure the exported surface on both sides with the
`TCE_JAW_RIDGE` probes before accepting another change. The upper
and lower lip borders vary separately in the portrait material.
Their grooves follow the skin through the bite. Keep the seam aligned
with the jaw in `resident_shape.hlsl`.
The Blender check uses bundled NumPy to compare exported skin triangles
before and after the variation at sampled jaw positions, ages and head
profiles. Keep the lip contact location within 0.01 cm of the original.
For the chin and cheek pads, evaluate the lower face on two tangent
axes at ±3.5 mm. Blend the deformed normal into the vertex normal
at 87% before interpolation. The exported mesh check compares the
same calculation with normals from the deformed triangle fans.
At rest, add a 0.22–0.63 mm drape to the existing 0.50–0.86 mm hood.
Cup the lower rim towards the temple and ease it down with the gaze.
The resting central gap spans 5.99–7.09 mm. The upper lid shades
the broad reflection while a smaller glint remains visible. Both
lid strips and the cornea use the same gaze and blink equations.
The camera vector in `resident_hair.hlsl` offsets the iris up to
0.92 mm along the projected tangent. The surface bulge stays on
the unshifted gaze. A sky gradient and a soft highlight use the
front normals of the eye and fade with lid closure and distance.
This approximates reflected light in the lit colour without
emission or a separate lens mesh. It cannot resolve the actual
objects around the resident. Compare frontal and oblique frames
and use `tools/check-noon-portrait.py` on the original frames.
The lid apex follows the lateral iris position with the same
per-eye vergence in the vertex and pixel stages. Blend back to
the original corners before the last exposed station. The upper
crease follows at reduced amplitude. Both rims share the original
seam at closure. The Blender check measures the projected opening
at seven stations per eye across 256 keys with three horizontal
offsets at each of three vertical gaze angles. Minimum open gap
2.01 mm and overlap at closure 0.19 mm. Inspect the actual frames
as well. A short dark trace persists through the captured blink.

For the cheek, follow the hollow from beside the nose to the corners
of the mouth. Keep the hand contact on the upper lip fixed. After FBX
import, cast rays at the seam, across the cheek and across the chin
on both sides. The new profile measures 0.654 cm of setback over the
outer 0.55 cm of the lip, 0.463 cm between cheek and corner levels,
and 2.508 cm from the front of the chin to the sample 2.7 cm off
centre. These are regression checks on the rest surface. Use the
existing 256-shape and bite tests for deformation. In the material,
taper the shadow beside the mouth with age and jaw opening and vary
the roughness across the locks above the brow.

For the closest residents, `LooseHair` adds 180 fine arcs in a
separate instanced mesh. Run the resident exporter with
`-- LooseHair` and run `validate_residents.py` before importing.
There are seven triangular sections per arc, with both ends pinned
in the crown. The V band 1.82–2.02 stores freedom to bend. The
portrait shader applies the same profile as the head, then bends
the free middle up to 0.9 mm along the local weather vector.
Blender checks both anchors and the midpoint against the crown
for 256 profiles. The smallest sampled depths and rises were 1.14
and 1.32–1.34 mm across two runs. This checks the centres of the sections.
The extra 6,840 triangles per head have a 9 m cull distance and
cast no shadows. Use `-RequireHairWind` on a windy Actions run to
check instance alignment, identity and the local displacement.

For a close cut, roll the front back with the height of the
hairline. Apply the same offset to the locks and wind-driven
strands. Above the forehead, filter the soft groups separately
from the narrow streaks. `TCE_SHORT_HAIR_OK` checks the first
full row above the rim against the exported skin. Its ten
front samples must stand clear by 0.18 cm on every head and
stay below 1.68 cm on the shortest cuts (crop weight ≥ 0.8).
These bounds apply to the sampled row only.

Above 6.85 cm the part lifts and shifts the mass of longer hair.
The shorter cut gains height over the brow. Apply the same offset
to the crown and every attached strand before wind. Let the broad
groups of fibres persist as the finer detail filters away. In the
Blender check, crown tops span 12.322–13.506 cm. Minimum sampled
vertical clearance above the skull is 0.113 cm. The 180 loose
strands have at least 0.114 cm of root depth and 0.133 cm of rise
at the middle station before wind.

The crown uses 40 samples around the head and nine rings. Sample
the front more densely and ease the ridges into the hairline. The first
three front rings use scalp normals as they turn into the skin. Flip
local Y back before computing the asymmetric azimuth after import.
The fine hair shading on the forehead follows the temple curve in
`build_residents.py`. Recheck the join in side lighting after editing
that curve, the crown offsets or the sixteen tapered locks. The eighteen
finer sweeps have triangular sections. Fit their ends to the triangulated
cap with ray casts. Both ends must remain buried across the 256 profiles.
The rear loft gives up six stations to stay below 6,000 triangles. Keep the
imported normals on ResidentHead. The locks share the direction of the
underlying scalp to avoid dark tubes in side light. The FBX check
tests the exported normals as well as attachment and volume.

[Surface shading](../../unreal/Tools/resident_hair.hlsl) uses rest
centimetres, age-related greying and the lid closure. Rebuild PortraitMaterial
with `unreal/Tools/build_assets.py` after changing either shader. No per-person
asset, new actor, simulation trait or save field is involved.

On the crown a second layer of curved strokes modulates colour,
relief and roughness together. The stroke phases follow the part
in rest space and fade independently with screen footprint. Check
the sunlit side through a turn for crawl and the temples for stripes.
Short cuts reduce this response. The scalp outline still comes from
the mesh. Stagger upper rows while keeping the three root rows fixed.
The crown now carries some ridge height over the top. Fit the wisps
to that surface, including the two higher sweeps on each side.
Keep both ends inside the deformed scalp and the peak under 4 mm
above it across all 256 profiles. Near the top, space strands using
the distance along and across the part. Azimuth alone collapses at
the pole. Filter the ridges and two fibre scales separately.
The upper rings and their closing polygon use a shared ellipsoid
normal. Check every exported corner above 12.1 cm, including
both sides of each ring boundary. In the material the
short cut and noise coordinates turn from angles into swept
centimetres between 10.6 and 13.25 cm. Keep the crown clear of
radial streaks under grazing light. Inspect the first frames of
the seed 3 harvest and use
the noon walk and side-lit meal to check the result in motion.

The opaque portrait material uses the engine's subsurface profile.
The Scatter output controls diffusion through the opacity input.
The eyes, lid strips, hair, limbs and feet keep zero weight. Face and
neck fade by footprint in centimetres per pixel. The neck needs its
fitted scale because its rest mesh is a metre high. The cheeks use
shorter scattering distances than the ears. Eye sockets, brows,
nostrils, stubble and the mouth opening reduce it further. Sample
pigment, pores and beard grain in head space. Never use world
coordinates for this detail or it will slide when the person turns.
The packaged crowd probe checks both pools use the same profile
material. Inspect the sunlit and shaded views as well as the log.

Append `-- WorkSleeve` to regenerate only that FBX. The folded sleeve
uses the tunic's instance tint and a shoulder pivot. Local −Z runs
toward the elbow. The cuff ends at 23.9 cm on a 32 cm upper arm.
On fitted household walks
[`tunic_hem.hlsl`](../../unreal/Tools/tunic_hem.hlsl) reads the mesh's
hip-relative coordinates in centimetres. Keep +X forward and +Y to the
right. The belt begins at 10.8 cm, above the moving part of the mesh.
The hem slides down the raised thigh in a normal stride. Fade this
correction from 0.68 to 1.16 radians. Check the 96 lowest points
in parallel and opposed poses and with one stationary thigh. The
radial check assumes upright hips at ±12 cm and a thigh radius of
8.25 cm. It cannot rule out clipping in crouched or twisted poses.
The 1,192-triangle tunic uses one continuous shell from the raised
lower trim to the rolled collar. It folds inward at the neckline and closes
inside the flared neck. Check the buried end and free rim with
the fitted adult neck upright at four lengths. Each 596-triangle
sleeve uses U above 1.5. Its three instance values after the dye
describe a pull in local centimetres, limited to 1.4 adult cm in
body space. The pull fades out before the cuff. [The shared fibre surface](../../unreal/Tools/cloth_surface.hlsl)
uses centimetres from the rest mesh for gathered folds and fine yarns.
The cloth shader reads the same sleeve UV interval as the vertex
shader. A narrow collar can have the same radius as a sleeve. The
yoke at 51.8 cm reaches over both sleeve centres on the upright rig.
The diagonal folds and stitching follow that seam in rest space.
The upper chest follows each arm in shirt space. Pull the armhole
forward with the elbow and gather the fabric as it rises. Keep the
centre of the chest, collar, belt and cuffs anchored. The two
thigh angles still control the hem independently. Both pools use
13 instance floats. After the dye, the shirt stores two angles and
two reach and lift pairs. The sleeve uses the first three values
for its pull and zeroes the other three. Repeat all six from the
previous pose of the same resident for motion vectors. Check the
25 posed triangle tests in Blender and TCE_YOKE_HISTORY on the
live route when changing the fabric or remapping the nearest rigs.
Keep the original pivot, vertex shade for the trim and per-instance
tint. The surface computes world normals after the hem moves and
filters the yarns by their projected size. Rebuild `FibreMaterial`
with `unreal/Tools/build_assets.py` after editing either shader.

These are visual stand-ins.
Appearance does not establish what a household made, owned or wore.

Use `-- CrowdBody CrowdHead CrowdLimb` for the lightweight residents.
These meshes use the existing body, head and limb pools. Keep them
centred over the old metre envelope. Local X faces forward on the head.
The wider limb end at −50 cm meets the hip or shoulder. The body and
head use 92 triangles each and the four limbs use 44 each. The same
body is reduced inside the detailed tunic. No extra actor is needed.

`crowd_colour.hlsl` receives slot zero for dye on the torso or pigment
on the head and limbs. Head slot one carries the greying fraction.
Limb slot one carries that resident's tunic dye on both arms and
−1 on bare legs. Zero is a valid dye. Read height from the original
vertices, before instance scaling or rotation. The sleeve covers the
first 34% measured from the shoulder. Project the waist binding at
10.8–15.8 cm above the hip and the collar near 53 cm. Filter their
edges using the pixel footprint. These are visual cues on the
existing geometry. No extra instances, material slots or draw calls
are required.
Preserve the colour endpoints of the near tunic and use the shared
`resident_skin.hlsl` transfer. The distant head has a hair cap and no
facial animation. The packaged crowd probe reads back every channel
by resident in the current view, including people with just a body.
The detailed cap remains 128. Inspect both sides of that cutoff in
a dense live view because correct channels do not guarantee a match
in projected colour, normals or silhouette.

Append `-- LeftFoot RightFoot` to regenerate the bare feet. Each
has 552 triangles and one PortraitMaterial slot. The ankle lies
at (−6, 0, 0) cm relative to the mesh pivot. The sole passes through
(0, 0, −5). The big toe at (12.25, ±3.72, −4) supports a 55° tuck.
The FBX import reverses Y. Check the left foot's toe on the
positive Y side in Unreal and the right on the negative side.
The validator checks both mirrored exports, the five toes, ground
height and the lowest point after pitching. The importer verifies
the orientation on the baked geometry. The shape is a visual
approximation with no implied inventory or equipment.

For ordinary real-time travel, `FootTarget` uses the lower silhouette
of this FBX. Measure the height required to clear the ground at the
heel, ball and toe pads after rotation about local Y. The validator
checks every vertex in 0.1° increments from heel strike at −13° to
push-off at 24°. Repeat `-RequireRouteRoll` in the packaged observer
after moving the pads or changing the ankle pivot.

The two 18 cm hands use mirrored geometry with positive instance scales.
FbxFactory reflects local Y. The generator compensates before export.
After import the left thumb tip is on +Y and the left middle pad at
(1.8, 1.08, 11.2) cm. The right has the opposite Y signs. The importer
requires the actual thumb, palm and eight fingertip samples on each
mesh. Equal extents alone could let a reversed pair through.
Local X points toward the work. A flat palm extends 2 cm from the grip,
and fingers point along local Z. The two shared limb profiles have
joint centres at ±50 cm before scaling. Rounded caps meet around a
3.4 cm radius at the adult elbow. Import the shared radial normals
from both FBXs. The validator samples them after nonuniform scaling
at the elbow and knee. Only the 128 nearest articulated people use
these meshes. Run Blender with `-b --factory-startup --python-exit-code 1
-P art/vernacular/validate_residents.py` to check the exported contact
surfaces, mirroring, closed sections, taper and triangle budget.

| Module | Local axes and use |
| --- | --- |
| TimberPost | One metre along Z; hewn post, scaled to the kernel part |
| TimberBeam | One metre along X; beam, rafter and temporary scaffold |
| WattlePanel | One metre along X/Z, Y fits the wall core. Six stakes and 26 alternating rods per tile. |
| DaubPanel | Bevelled earth panel for round walls and debris |
| FlushInfill | Flat one-metre solid for joining parts of a framed earth wall |
| EarthReturn | One rolled cut edge along local X, opening toward +Z on both faces |
| FlushGable | Unbevelled prism sharing the centroid pivot with GablePanel |
| ThatchCone | Nominal one-metre diameter/height; closed outer skin, course lips, underside and eave thickness |
| ThatchWedge | One sixteenth of that cone, sharing its centre pivot |
| ThatchCrown | Folded ends of the last bundles. Pivot at the fitted apex. Scale Z by diameter times the tangent of the pitch. |
| EarthFloor | One-metre diameter; thin beaten-earth surface |
| HearthBowl | One-metre diameter/height; scaled to the hearth's dimensions |
| Plank | Centred one-metre box; decking, stair treads and tile roof envelope |
| ThatchPanel | Continuous straw mat, one metre along X/Y |
| ThatchCourse | Straight joint on a partially laid pitched mat, one metre along X/Y |
| ThatchFold | Folded ends of two opposing strips, pivot at their meeting line |
| GablePanel | Triangular infill, centred on the grammar envelope |
| Ladder | One metre along X, fitted to the grammar slope |
| CropClump | 64 planting sites, each with a main culm and two shorter tillers, folded blades and awned ears; one-metre patch instanced within two-metre planting cells |
| CropSeedlings | Three tapered, folded blades per root, without grain heads |
| CropLeafy | Stems and attached leaves, without grain heads |
| CropStubble | Cut stems 10–14 cm high, without leaves or grain |

Run `blender -b --python-exit-code 1 -P art/vernacular/validate_wattle.py` from the root
after generation. The FBX round trip checks closed rods, UV area, tile seams and 156
alternating crossings from both sides. Keep WattlePanel as a conventional instanced
mesh. Nanite removed horizontal strands at the far side of a workshop at 1440p.
The assembler fits whole tiles around openings and omits the backing of a complete
matching earth skin. The tile describes a building material and carries no plan or cost.

Run `blender -b --python-exit-code 1 -P art/vernacular/validate_infill.py`
after changing an infill solid. It reopens all five exports and checks
winding, closed edges, volume, dimensions, pivot and triangle UV area.
The gable's base sits one third of its height below the grammar pivot.
The rolled edge uses a fifth of the section on each side, leaving a
flat middle three fifths. Its envelope replaces part of the skin.
The validator checks the section on both ends as well as its volume.

All four crop patches share planting sites. Runtime uses the kernel's normalized crop age:
seedlings before 25%, leafy growth before 70%, then headed plants, with continuous height
scaling. These thresholds are presentation priors, not additional biological rules. Plants
stay green until 70% and then turn straw-colored. Actual reaping progress replaces completed
two-metre cells with cut stems; tending progress cannot cut crops. A reaped field uses stubble
until its kernel stage changes. The boundary does not yet distinguish post-thresh fallow
residue, so that stage remains bare. Vertex shading darkens roots; Nanite preserves thin
plant area. A single 20,000-patch budget covers all stages together.

Each adult culm carries three arching blades. Each headed culm also has one flattened
ear with two staggered rows of bracts and fourteen awns. These are original opaque meshes
built in Blender. Awn count is a rendering simplification. Botanical reference for ear
shape is the USDA's [wheat classification, figure 23](https://ageconsearch.umn.edu/record/171003/files/tb1278.pdf).
The [University of Minnesota growth guide](https://extension.umn.edu/agriculture/crop-production/small-grains/spring-wheat-growth-and-development-guide)
describes shoots arising from the plant base and variation in their survival. The fixed
three-shoot kit is a bounded visual approximation, not a modeled tillering response or
historical planting-density claim. The main shoot retains the previous height envelope;
side shoots are 10% and 20% shorter. Tapered stems bend by 1.8–6.8 cm in source space;
blades and ears attach to that curve. Cut shoots retain their standing roots and lower
curve. There are 192 adult shoots and 28,416 vertices in the headed patch. The instance
budget, crop growth/water scaling, harvest area and yield are unchanged.
Adult stems and leaves now overhang the arbitrary patch edge instead of bending
inward to remain within it. This reduces gaps but can leave visible bands
at distance. Unreal staggers neighbouring strips along the harvest front,
using the same offsets at all four stages. Roots remain inside the original one-metre planting cell, and harvested
stems follow the same lower curves. The source adult canopy measures about
1.311 × 1.312 m. Unreal checks those bounds separately from root spacing.
The offline generator selects the most distant of 48 seeded candidates
for each site, using wrapped distances across the edges of the tile.
This keeps site order independent of plant height. The reimport check
requires at least 8 cm between distinct seed sites in the one-metre
source tile, including translations across its seams. Runtime rotation
and staggering can change the spacing between neighbouring tiles.
Run Blender with `--background --python-exit-code 1 --python art/vernacular/validate_crops.py`
to reimport all four stages. The seedling patch has 64 planting sites and 192
blades (2,688 vertices and 3,072 triangles). Blades may overhang the one-metre
cell. The checks cover shared roots, blade shape and attachment, stalk positions,
ear attachment and awn counts, cut height and curve, patch bounds and UVs.
See the M3 checkpoint for current native acceptance.

The manifest records nominal metres, pivots and mesh counts. FBX export uses X forward,
Z up, applied transforms, explicit units and face normals. The pinned Unreal project
disables Interchange FBX routing and imports through `FbxFactory` with textures,
materials and generated collision disabled. `unreal/Tools/build_assets.py` checks
module bounds, records the source SHA256 and importer revision, assigns named material
slots, enables Nanite, and cooks the resulting assets. Build output is disposable;
the blend, FBX, manifest and imported assets are tracked with Git LFS where applicable.

Runtime assembly consumes the kernel's exact centimetre parts, their orientation,
stage and progress (wire 1.108, with saved material and condition-group IDs). Completed stages remain; the current stage reveals
work-sized pieces. Roof wedges expose partial thatching. Working platforms follow the
active wall/roof stage. A carried bundle appears only for an actual carried load;
night hearth light requires a built hearth and household fuel. These are presentations
of kernel state and never change stocks, labor, navigation or saves.

New frame designs use grammar version 4: each roof slope and beaten ground floor is
emitted by bay. The same modular meshes remain instanced; no per-building actor or
new source asset is needed. Older saved designs keep versions 1–3 and their original
parts. Construction costs, capacities and condition groups are unchanged. This improves
stage progression and preserves interior surface parts when comparing possible additions;
it does not implement extensions or give each bay independent wear.

Thatch instances carry six custom floats for loss, U tiles, V tiles,
U phase, profile and course. Panels derive phase from their position
along the ridge, so all three maps continue at the source's 0.54 m
scale across bay joins. Cones and wedges subtract yaw in turns to keep
a common azimuth. The observer checks circumference and slant against
the transforms. Shadows follow the twelve folds in the mesh. Broader
groups of reeds remain visible as the individual ends recede. Their
shading uses the drawn pitch and physical length of each fold. The native
six-design diagnostic checks sixteen panels, ten joins, source scale and exact restoration.

## Scanned roof surfaces and cladding fit

[Thatch Roof Angled](https://polyhaven.com/a/thatch_roof_angled), photographed by Dimitrios
Savva and processed by Rob Tuytel, supplies 2K color, OpenGL normal and roughness maps under
[CC0](https://polyhaven.com/license). Powered by Poly Haven. `thatch/manifest.json` records
source URLs, source/prepared SHA256 hashes, conversion and the measured 0.54 m tile width.
`tools/stage-cc0-thatch.py` uses Pillow to normalize source precision; original bytes remain
in ignored `dist/thatch-source`. No installed-game assets are part of this surface.

`unreal/Tools/import_thatch.py` checks hashes, imports color as sRGB and other maps as linear,
flips the OpenGL normal's green channel, and compiles the shared instanced roof material.
Runtime UV scales follow circumference/slope length for cones and panel dimensions for
rectangular roofs. Each wedge subtracts its yaw in turns from the imported U. The
importer checks all 33 clockwise eave samples and the two radial cuts.
The outer and return rings use four chords per original interval. The
extra reed ends taper into the first fold through a triangle fan.
`ThatchEave.h` follows the same chords on both sides of a working seam.
The original anchors and maximum 0.008 m drift at unit scale still bound
head clearance. The shader
blends between powers of two in the number of repeats around each course. Both
scales wrap at a whole turn. Explicit UV gradients prevent a blurry seam when
the finer scale becomes the coarser one. This approximates constant fibre width.
On round coverings the shader projects this turn onto a circle in the
horizontal plane. Subtracting the local radius from the surface position
estimates the centre. A slow change of sampling radius along the slope
lets bundles converge towards the crown. Variation fades near the apex and
as the pixel footprint grows. Colour and tangent normal use the same noise.
The Blender test compares each sector's rotated U and slope V with the full
cone at every outer fold corner, including the wrap around the closing seam.
This checks the coordinate inputs. Inspect the packaged rendering as well.

Rectangular panels use local X for the slope and local Y for
the ridge: texture V/fibres follow X, texture U follows Y, and courses cross the slope.
The FBX check derives those directions from exported triangle UVs, casts 3,007 coverage rays,
and the packaged six-design check verifies 0.54 m texture repeats before and after repair.
Each finished pitched mat is one closed surface. Twelve courses are visible
through the material. The old stack of twelve boxes left dark cuts
between courses. A 9 × 8 grid lets the eave vary by up to 0.5% of
the slope length. Its ends meet at the bay boundary. Both ridge
corners stay on the full envelope. The FBX check rejects internal
cuts, detached strips and tears. The fine bundle channels use the
world position projected along the ridge because their noise is
aperiodic. The 54 cm scan still uses the repeating U phase.
The gable returns and the ends of cut stems use separate UV charts.
Their U origins are 3 and 6. The shader projects thickness using the
actual panel depth so a narrow strip keeps the same fibre scale.
On the wide faces and fold, the ground shader's triangular blend
translates three copies of the scan without rotating the straw.
World positions set the weights across bay joins. Narrow cut faces
still use one copy.

During construction only, the current mat can have six rows of two
visible courses each. Keep the irregular edge on the bottom row.
Use the straight 12-triangle `ThatchCourse` for upper rows so the
eave cut never opens a gap between them. The FBX test checks both
ends with 194 rays and verifies UVs on every triangle. Both shapes
take the same material. At completion replace the rows with one mat.

The folded bundle spans Y along the meeting line. With half-thickness
`h` and pitch `p`, fit the unit mesh to `3.5 h / sin(p)` across, the
length laid on both sides along Y, and `h / cos(p)` vertically. Its
outer edges sink into the slope and its top covers the exposed cut.
The Blender check tests continuity, winding, UV area and 11,970 rays
above and below the seam. Surface wear keeps texture detail and snow
follows kernel state.

The same shared material receives the kernel's existing exposed-fuel moisture, measured as
water share of dry mass. A smooth response from 0.08 to 0.35 darkens the scanned color by up
to 28% and lowers roughness by up to 25%, with a 0.5 floor. These are bounded presentation
priors for porous fibres, informed by the existing environment research and
[wet-surface rendering reference](https://seblagarde.wordpress.com/2013/03/19/water-drop-3a-physically-based-wet-surfaces/),
not measured thatch optics or a per-roof water balance. Snow is applied last. All six
thatch pools share one dynamic material. The cone can take a second sample of each
map during a scale transition. The folded crown adds one instance per intact,
fully covered round roof. It shares the covering group's wear and repair state.
The source test casts 2,560 rays through the folded bundles to check their overlap
with the nominal cone. This fold represents the finish of the existing covering.
It has no separate cost, structural strength, actor or saved state.
Native acceptance checks compare both moisture and snow parameters with received kernel data.

The saved round-roof cone follows rafter centrelines. The renderer offsets its covering
outside their actual radius plus 6 cm for skin thickness and integer rounding, preserving
pitch. This allowance is a visual fitting choice, not additional simulated thickness, cost,
strength or mass. Grammar expansions and saves are unchanged. Closed conical course geometry
replaces disconnected strips; independently importing the FBX and ray-testing every course
checks that the export preserves coverage and UVs:

```powershell
& 'C:\Program Files\Blender Foundation\Blender 5.2\blender.exe' --background --python art\vernacular\validate_roofs.py
```

`-TCEObserveBuilding=<id>` also checks transformed rafter mesh bounds against the fitted
cone in the running client. The Upkeep scenario requires all its rafter bounds inside it.
Analytic profile normals match across wedge boundaries; the importer preserves those normals
and computes tangents from the exported UVs. The source check compares 1,136 shared normals
after FBX re-import, preventing cut faces from shading the exterior like umbrella ribs.

The ridge and underside retain their own normals. On the exterior, the
nominal cone slope carries most of the shading and 7% of the summed local
profile directions supplies relief. This keeps the edge of one bundle
from changing snow coverage over an entire course. The Blender check
measures the outer folds in source space before fitting to a design.
It requires a peak deviation between 1° and 6° on both meshes and still
checks every rotated wedge against the complete covering.

The folded edge of each lift tapers near the apex. Its ends shift along the
slope by the same amount at each side of a fold. All sixteen rotations of
the progress mesh must coincide with the complete mesh within 0.00001 m
at source scale. The exposed cut faces use radial and vertical coordinates,
so even a partly covered roof has usable UVs. Validation rejects a collapsed
UV triangle anywhere on either mesh. Texture V still covers twelve lifts
on both the round and rectangular surfaces. The shader fades fine edge
shading and bundle variation as their screen coverage falls. These details
do not add material, lift counts or labour to the saved design.
