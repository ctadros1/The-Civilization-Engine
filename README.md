<p align="center">
  <img src="assets/previews/civilization-engine-icon.png" alt="The Civilization Engine icon" width="128">
</p>

<h1 align="center">The Civilization Engine</h1>

<p align="center"><strong>A living-world simulator where people build their own communities, economies and institutions.</strong></p>

<p align="center">People make a living, raise families, trade, learn, build and govern. Their choices shape the societies that emerge.</p>

<p align="center">
  <a href="#the-project">Project</a> · <a href="#project-status">Status</a> · <a href="demos/README.md">Demo gallery</a> · <a href="#technical-highlights">Technical highlights</a> · <a href="#run-it">Run it</a> · <a href="#documentation">Documentation</a>
</p>
<p align="center">
  <a href="#project-status"><img src="https://img.shields.io/badge/M0%E2%80%93M9-complete-39785b?style=flat-square" alt="Milestones M0 through M9 complete"></a>
  <a href="#project-status"><img src="https://img.shields.io/badge/M10d-money%20systems%20underway-b57932?style=flat-square" alt="Milestone M10d money systems underway"></a>
  <a href="#technical-highlights"><img src="https://img.shields.io/badge/kernel-Rust-315f55?style=flat-square" alt="Simulation kernel: Rust"></a>
  <a href="#technical-highlights"><img src="https://img.shields.io/badge/observer-TypeScript%20%2B%20PixiJS-526c83?style=flat-square" alt="Observer: TypeScript and PixiJS"></a>
</p>

## The project

The Civilization Engine (TCE) is a long-running simulation of people, households and settlements. It provides resources, skills, institutions and physical systems; people make choices within them, so the engine does not prescribe a civilization's story or destination.

The current web observer presents an early farming world. M10 adds industrial systems and services; its money systems are underway. The [Windows Unreal observer](unreal/README.md) completes M2: runtime terrain, the first vernacular kit, visible construction, citizens, night lighting and embedded inspectors, in a standalone application. Modern civilization remains future work.

## Project status

| Status | Milestone | Overview |
| --- | --- | --- |
| <img src="assets/icons/status-complete.svg" width="18" alt=""> **Complete** | M0–M9 kernel/web | Settlement life, institutions, cities and many-settlement simulation. |
| <img src="assets/icons/status-complete.svg" width="18" alt=""> **Complete** | M10a–M10c | Industry, transport, services and public health. |
| <img src="assets/icons/status-in-progress.svg" width="18" alt=""> **In progress** | M10d | Money and counterfeiting are implemented; the M10 observer demo remains in progress. |
| <img src="assets/icons/status-complete.svg" width="18" alt=""> **Complete** | M2 Unreal client | Shared DLL bridge, editable tiled terrain with collision and PCG, Nanite vernacular kit, construction stages/scaffolds, crowd v0, day/night, inspectors and packaged Win64 build. The 16.78 km² terrain and running night village pass the 1440p60 gate. |
| <img src="assets/icons/status-in-progress.svg" width="18" alt=""> **In progress** | M3 Unreal visuals | Houses, workshops and stores assembled from kernel parts; component wear/failure and natural repair presentation; staged crops, imported ground cover, seasonal shading, shared kernel/Unreal riverbank geometry and river-cell bed materials. Optional private material pipeline. Full M3 acceptance remains unfinished. |
| <img src="assets/icons/status-planned.svg" width="18" alt=""> **Planned** | Future scope | Modern-era systems. |

Non-benchmark homelab simulations can now publish their actual world to the private runner
observatory: sampled terrain/water, settlements, buildings and people, with separate streams
for parallel worlds. This read-only export is opt-in and leaves the engine's save and command
protocols unchanged. See [live world observations](docs/operations/live-world-observations.md).

See the [project plan](PROJECT_PLAN.md) and [development journal](docs/development-journal/README.md) for milestone details and implementation evidence.

Households can now try smaller sufficient designs when their preferred homes find no building
space, while retaining knowledge, labour and replacement-size constraints. The kernel still
owns the design and construction process. This advances M3's agent design; extensions and
broader natural architectural evolution remain incomplete. See the [M3 record](demos/m3/README.md).

Crowded firms can reuse a larger idle, roofed workshop owned by their household,
using recent concurrent work and the capacity of its saved design. This changes
the work site without creating construction materials or altering the shell.
Physical extensions remain unimplemented. [Evidence and limits](demos/m3/README.md#roomier-workshop-reuse).

The [M2 capture and acceptance record](demos/m2/README.md) distinguish the lived village,
the diagnostic terrain-edit replay, and the earlier integration image.

Long-run validation now recognizes connected trails across junctions and ends obsolete
council appointments when a new seat definition takes effect. Historical votes survive
save/load unchanged; replacement seats require their own election. Recorded failing worlds
and a fresh ten-world, ten-year suite pass. See the [M3 validation record](demos/m3/README.md).

Recent attendance at a case-only gathering now enables an ordinary resident's next
institutional review, as attendance at a law vote already did. The regression,
1,431 kernel tests, ten ten-year worlds and packaged save/load/live-village checks
pass. The notables approximation still fails the same three aggregate comparisons;
this correction does not close that gate.
[Results and limits](demos/m3/README.md#hearing-attendance-reaches-the-next-review).

In a 1,630-person Willowstead run, the 352 buildings received 21 updates. Seventeen
left their visible parts in place. Skipping repeated instance and material writes
and preparing only visible geometry reduced median assembly time on those updates
from 6.4–7.0 ms to 3.3–3.4 ms. Whole-frame p99 varied between runs. Buildings also
follow revised terrain beneath their supports or debris. A packaged fill-and-restore
check moved a finished roof 40.1 cm and returned it to its original height.
[Paired timings and repair checks](demos/m3/README.md#updating-a-growing-village-in-unreal).

[Cheeks and moving lips](demos/m3/M3JawAndLips.jpg) · [Live portrait tests](demos/m3/README.md#cheeks-and-moving-lips) · [Building refresh timings](demos/m3/README.md#large-building-replies-in-motion)

[Facial profiles](demos/m3/M3FacialProfiles.jpg) · [Open eyes](demos/m3/M3OpenEyes.jpg) · [Hair comparison](demos/m3/M3CrownSweep.jpg) · [Measurements](demos/m3/README.md#individual-cheeks-and-eyelids)

[Passing on the river walk](demos/m3/M3PassingLook.mp4) · [Eye movement comparison](demos/m3/M3PassingLook.jpg) · [Checks and limits](demos/m3/README.md#recognising-an-oncoming-walker)

[Blink recovery](demos/m3/M3BlinkRecovery.jpg) · [Fitted crops](demos/m3/M3FieldFit.jpg) · [Field timing and close views](demos/m3/README.md#fitting-crops-to-rendered-terrain)

[Short hair at harvest](demos/m3/M3FrontHair.jpg) · [Blink sequence](demos/m3/M3Reopening.jpg) · [Close views and performance](demos/m3/README.md#short-hair-at-the-forehead)

[Sheaf grip comparison](demos/m3/M3SheafGrip.jpg) · [Finger contact and settlement measurements](demos/m3/README.md#fingers-on-the-tied-sheaf)

[Before and after reaching at harvest](demos/m3/M3ReachCloth.jpg) · [Cloth motion and crowd results](demos/m3/README.md#cloth-follows-the-reach)

## Hair in the morning light

[![Resident 10 bending during harvest, earlier on the left and revised on the right](demos/m3/M3HarvestHair.jpg)](demos/m3/README.md#hair-in-the-morning-light)

The crown now catches light across the part. Both frames follow the
same resident and the same kernel minute. The rounded silhouette
and stiff shoulders still need work.

[Seed 12 during harvest](demos/m3/M3CropBatch.jpg) · [Field updates and timings](demos/m3/README.md#rebuilding-crop-rows-during-a-harvest)

## Carrying weight through a step

[Watch the walk at real time](demos/m3/M3CarryStride.mp4) · [Measurements and commands](demos/m3/README.md#carrying-weight-through-a-step)

Resident 10 carries 18.384 kg of thatch. Both elbows now adjust to the
load and the supporting foot while the hands keep their grip.

## A close turn and a load of thatch

[Face before and after](demos/m3/M3EarTurn.jpg) · [Evidence and commands](demos/m3/README.md#a-close-turn-and-a-load-of-thatch)

[![Earlier and revised loads carried by resident 10 during harvest](demos/m3/M3ReedCarry.jpg)](demos/m3/README.md#a-close-turn-and-a-load-of-thatch)

The ear now folds into the cheek and the chin tapers earlier.
The carrier holds a bound sheaf with visible cut ends. The same
two palm targets follow the load on the walk back from the field.
The straight edge above the ties and stiff arms remain visible.

## Blinking on the river walk

[Revised doorway crossing](demos/m3/M3BlinkSteady.jpg) ·
[Watch the walk](demos/m3/M3BlinkWalk.mp4) ·
[Before](demos/m3/M3BlinkBefore.jpg) · [After](demos/m3/M3BlinkAfter.jpg) ·
[Tests and limitations](demos/m3/README.md#blinking-on-the-river-walk)

[![Resident 1365 turning in side light](demos/m3/M3BlinkTurn.jpg)](demos/m3/README.md#blinking-on-the-river-walk)

The outer lid now meets the cheek as the eye closes. Nearby
residents retain facial motion as they change instance slots.
A dark trace remains on reopening and the jaw still looks angular.
M3 remains open.

## Nearby hair and gaze

[Watch the live walk](demos/m3/M3StrandsWalk.mp4) ·
[Compare the same turn](demos/m3/README.md#nearby-hair-and-gaze) ·
[At a meal](demos/m3/M3StrandsMeal.jpg)

[![A resident in side light near thatched roofs](demos/m3/M3StrandsLight.jpg)](demos/m3/README.md#nearby-hair-and-gaze)

Nearby hair moves with local wind. The eyelids and folds follow
each eye as a resident looks around a bend or toward a hand.
The walk, meal and 10,024-person sweep ran in packaged Unreal.
The far eye and blink still need work. M3 remains open.

## River mesh updates

[Watch the live channel](demos/m3/M3RiverSurvey.mp4) ·
[Compare 1440p sweeps](demos/m3/README.md#river-mesh-updates)

## Balance on the walk home

[Watch the loaded stride](demos/m3/M3CarryPosture.mp4) ·
[Compare motion, grip and frame times](demos/m3/README.md#balance-on-the-walk-home)

## Carrying thatch home

[Watch the harvest return](demos/m3/M3ThatchReturn.mp4) ·
[Inspect the cargo and contact checks](demos/m3/README.md#carrying-thatch-home)

## Footfalls and faces

[Watch a real-time walk](demos/m3/M3RouteRoll.mp4) ·
[Compare the steps and portraits](demos/m3/README.md#footfalls-and-faces)

## Passing on a shared track

[Watch two walkers pass](demos/m3/M3SharedTrack.mp4) ·
[Check spacing and foot contact](demos/m3/README.md#passing-on-a-shared-track)

## A resident in motion

[Follow the turn in daylight](demos/m3/M3CrownTurn.mp4) ·
[Compare direct sun and side light](demos/m3/README.md#hair-in-direct-sun-and-side-light) ·
[Watch clothing across the crowd](demos/m3/M3CrowdCloth.mp4)

## Moving through the crowd

[Watch the midday pass](demos/m3/M3CrowdDay.mp4) ·
[Compare dawn](demos/m3/M3CrowdSweep.mp4) ·
[Check movement and frame times for 10,024 people](demos/m3/README.md#moving-through-the-crowd)

## Focusing on the hands

[Watch a resident eat at dawn](demos/m3/M3NearFocus.mp4) ·
[Eye movement and hand contact](demos/m3/README.md#focusing-on-the-hands)

## A face in moving sunlight

[Watch the turn](demos/m3/M3NoonLight.mp4) ·
[Compare the same residents in noon and morning light](demos/m3/README.md#open-shade)

## Walking in real time

[Watch the footwork on a live route](demos/m3/M3RouteStride.mp4) ·
[Compare the walk and the face in sunlight](demos/m3/README.md#walking-in-real-time)

## Turning through the bend

[Watch the noon turn](demos/m3/M3RouteTurn.mp4) ·
[Compare the same six moments](demos/m3/README.md#turning-through-the-bend)

## Looking into a bend

[Watch a walker turn at noon](demos/m3/M3WalkBend.mp4) ·
[Compare gaze before and after](demos/m3/README.md#looking-into-a-bend)

## A carrier and a diner at dawn

[![The newer head and eye material in morning light](demos/m3/M3HairLight.jpg)](demos/m3/README.md#hair-and-eyes-in-side-light)

[Hair and eyes in two lights](demos/m3/README.md#hair-and-eyes-in-side-light) ·
[Watch the wrist through a meal](demos/m3/M3WristReach.mp4) ·
[Forearm fit](demos/m3/README.md#wrist-through-a-meal)

## Daylight on the face

[10,024-person run and detailed crowd checks](demos/m3/README.md#choosing-the-nearest-128)

[![A resident carrying water at dawn](demos/m3/M3DaylightFace.jpg)](demos/m3/README.md#daylight-on-the-face)

[Compare portraits](demos/m3/README.md#daylight-on-the-face) ·
[Watch a meal and exit](demos/m3/M3FittedBite.mp4) ·
[How the hand meets the lip](demos/m3/README.md#fitting-the-bite)

## Turf between the houses

[![A lived village at dawn](demos/m3/M3TrampledVillage.jpg)](demos/m3/README.md#turf-between-the-houses)

[Compare ground wear](demos/m3/README.md#turf-between-the-houses) ·
[See the carrier up close](demos/m3/README.md#morning-light-on-a-carrier)

## A meal and a water delivery

[![Brannoc carrying water at dawn](demos/m3/M3ProfileDawn.jpg)](demos/m3/M3MorningCarry.mp4)

[Watch the meal](demos/m3/M3MealReach.mp4) ·
[Delivery and face comparison](demos/m3/README.md#morning-light-on-a-carrier) ·
[Two residents laying thatch](demos/m3/README.md#reading-the-thatch-from-above)

## The crowd beyond the first row

[![Residents among the first posts at dawn](demos/m3/M3CrowdFrame.jpg)](demos/m3/README.md#the-crowd-beyond-the-first-row)

[Compare the two crowd views](demos/m3/README.md#the-crowd-beyond-the-first-row) ·
[Watch a nearby resident](demos/m3/M3RelaxedMeal.mp4)

## Watching a meal

[![A resident looks towards a raised hand](demos/m3/M3RelaxedMeal.jpg)](demos/m3/M3RelaxedMeal.mp4)

[Watch the meal](demos/m3/M3RelaxedMeal.mp4) ·
[Compare the eyes and hair in two lights](demos/m3/README.md#watching-a-meal)

## Carrying fifteen litres

[![Brannoc carrying the morning water](demos/m3/M3HideLoad.jpg)](demos/m3/M3HideLoad.mp4)

[Watch the delivery](demos/m3/M3HideLoad.mp4) ·
[Compare the load, grip and hem](demos/m3/README.md#carrying-fifteen-litres)

## A walk with water

[![The tunic follows the water carrier's stride](demos/m3/M3StrideHem.jpg)](demos/m3/M3StrideHem.mp4)

[Watch Brannoc approach the door](demos/m3/M3StrideHem.mp4) ·
[Compare the stride](demos/m3/README.md#a-walk-with-water)

## Looking across the village

[![A water carrier in the morning sun](demos/m3/M3DaylightSkin.jpg)](demos/m3/M3DaylightSkin.mp4)

[Watch the delivery](demos/m3/M3DaylightSkin.mp4) ·
[Hands at breakfast](demos/m3/M3Knuckles.jpg) ·
[Compare the two views](demos/m3/README.md#looking-across-the-village)

## Reaching for a bite

[![A resident brings a hand to the mouth](demos/m3/M3Wrist.jpg)](demos/m3/M3Wrist.mp4)

[Watch the reach](demos/m3/M3Wrist.mp4) ·
[Compare the same grip](demos/m3/README.md#reaching-for-a-bite)

## Across the shoulders

[![Brannoc carrying water through Willowstead](demos/m3/M3Yoke.jpg)](demos/m3/M3Yoke.mp4)

[Watch the delivery](demos/m3/M3Yoke.mp4) ·
[Compare the sleeve fit](demos/m3/README.md#across-the-shoulders)

## The last strides

[![Brannoc on his way back with water](demos/m3/M3Temple.jpg)](demos/m3/README.md#the-last-strides)

[Watch a resident eating](demos/m3/M3Temple.mp4) ·
[Compare the same face on the water trip](demos/m3/README.md#the-last-strides)

## A second trip

[![Brannoc carrying water past a thatched dwelling](demos/m3/M3Travel.jpg)](demos/m3/M3Travel.mp4)

[Watch the walk](demos/m3/M3Travel.mp4) ·
[Compare the posture and follow the gatherers home](demos/m3/README.md#a-second-trip)

## Gathering together

[![Residents gathering across one patch](demos/m3/M3Gatherers.jpg)](demos/m3/M3Gatherers.mp4)

[Follow the two carriers](demos/m3/M3Gatherers.mp4) ·
[Compare the same replay before and after](demos/m3/README.md#gathering-together)

## Bringing water home

[![Brannoc carrying water home from the well](demos/m3/M3Cargo.jpg)](demos/m3/M3Cargo.mp4)

[Watch Brannoc enter the house](demos/m3/M3Cargo.mp4) ·
[Compare grips and inspect the delivery](demos/m3/README.md#bringing-water-home)

## Hands in motion

[![Resident 1363 reaching up during a meal](demos/m3/M3Grip.jpg)](demos/m3/M3Grip.mp4)

[Watch the reach](demos/m3/M3Grip.mp4) ·
[Compare the hands and check the contact measurements](demos/m3/README.md#hands-in-motion)

## Faces in light and shade

[![Resident 1365 at the turn](demos/m3/M3Skin.jpg)](demos/m3/M3Skin.mp4)

[Watch the change of light](demos/m3/M3Skin.mp4) ·
[Compare the skin materials](demos/m3/README.md#faces-in-light-and-shade)

## A closer look at a meal

[![Resident 1363 taking a bite](demos/m3/M3ExpressionMeal.jpg)](demos/m3/M3Expression.mp4)

[Watch the meal](demos/m3/M3Expression.mp4) ·
[Compare expressions](demos/m3/README.md#a-closer-look-at-a-meal) ·
[Follow the roof workers](demos/m3/README.md#watching-roof-work-from-the-yard)

## From thatching to breakfast

[![Two residents fitting thatch at 3238](demos/m3/M3RoofWalkPair.jpg)](demos/m3/M3RoofWalk.mp4)

[Follow 126 down from the platform](demos/m3/M3RoofWalk.mp4) ·
[Doorway and route checks](demos/m3/README.md#from-thatching-to-breakfast)

## Faces in the morning crowd

[![Resident 1365 leaving the house](demos/m3/M3Faces.jpg)](demos/m3/M3Faces.mp4)

[Watch the turn](demos/m3/M3Faces.mp4) · [Compare the residents](demos/m3/README.md#faces-in-the-morning-crowd)

## A blink at the doorway

[![Resident 1365 turning under the eaves](demos/m3/M3Collar.jpg)](demos/m3/M3Collar.mp4)

[Watch the turn](demos/m3/M3Collar.mp4) ·
[Compare the eyes, neck and collar](demos/m3/README.md#a-blink-at-the-doorway)

## Four residents in morning light

[![Fiora under the eaves](demos/m3/M3Crown.jpg)](demos/m3/M3Crown.mp4)

[Watch the light move across the hair](demos/m3/M3Crown.mp4) ·
[Compare four residents](demos/m3/README.md#four-residents-in-morning-light)

## Looking into a turn

[![Resident 1365 turning toward home](demos/m3/M3TurnGaze.jpg)](demos/m3/M3TurnGaze.mp4)

[Follow the turn](demos/m3/M3TurnGaze.mp4) ·
[Inspect the fitted steps and gaze](demos/m3/README.md#looking-into-a-turn)

## A face in profile

[![Fiora in side light](demos/m3/M3Cheek.jpg)](demos/m3/M3Cheek.mp4)

[Follow the turn into sunlight](demos/m3/M3Cheek.mp4) ·
[Compare face profiles](demos/m3/README.md#a-face-in-profile)

## The occupied roof seam

[![Two builders finishing one cut](demos/m3/M3OccupiedSeam.jpg)](demos/m3/M3OccupiedSeam.mp4)

[Watch a sixth section go on](demos/m3/M3OccupiedSeam.mp4) ·
[Check the handoff frame by frame](demos/m3/README.md#the-occupied-roof-seam)

## A glance over the hand

[![Fiora leaving the meal](demos/m3/M3Sidelight.jpg)](demos/m3/M3Sidelight.mp4)

[Watch the reach and turn](demos/m3/M3Sidelight.mp4) ·
[Compare side lighting and gaze](demos/m3/README.md#a-glance-over-the-hand)

## The orbital ridge

[![Fiora looking down as she eats](demos/m3/M3BrowAfter.jpg)](demos/m3/M3BrowMotion.mp4)

[Follow her into daylight](demos/m3/M3BrowMotion.mp4) ·
[Compare the eyes and brows](demos/m3/README.md#the-orbital-ridge)

## The shoulder in motion

[![Fiora at the start of a meal](demos/m3/M3SleeveNew.jpg)](demos/m3/M3SleeveMotion.mp4)

[Watch the meal and walk](demos/m3/M3SleeveMotion.mp4) ·
[Compare the shoulders and check two work sites](demos/m3/README.md#the-shoulder-in-motion)

## The working hand

[![Fiora lifting her hand during a meal](demos/m3/M3ThumbReach.jpg)](demos/m3/M3ThumbMotion.mp4)

[Watch the thumb turn](demos/m3/M3ThumbMotion.mp4) ·
[Compare the workshop grip](demos/m3/README.md#the-working-hand)

## Where people look

[![Fiora looking toward her hand](demos/m3/M3GazeReach.jpg)](demos/m3/M3GazeMotion.mp4)

[Watch the reach and turn](demos/m3/M3GazeMotion.mp4) ·
[Compare Iver at work](demos/m3/README.md#where-people-look)

Nearby residents look toward the work in their hands. During a meal,
the eyes, upper lids and jaw follow the hand as it rises and falls.
The same people can be followed as their activity changes.

## A meal in Willowstead

[![Fiora bringing her fingers to her mouth](demos/m3/M3MealReach.jpg)](demos/m3/M3MealMotion.mp4)

[Watch the hand rise and fall](demos/m3/M3MealMotion.mp4) or
[compare with the previous reach](demos/m3/README.md#a-meal-in-willowstead).
The observer follows the kernel's eating action. The meal's contents
are still unspecified in this view.

## Residents at arm's length

[![Two residents at work on the same roof](demos/m3/M3PeopleRoof.jpg)](demos/m3/M3PeopleBlink.mp4)

[Watch Fiora blink and turn](demos/m3/M3PeopleBlink.mp4) or
[compare the same doorway before and after](demos/m3/README.md#residents-at-arms-length).
Follow a resident with **F**, then press **P** for a close view. Turn with
**Q/E**, scroll to change distance and press **Tab** to hide panels.
The faces are original procedural meshes. The hair still looks solid
and the shoulders move stiffly.

## Cloth in motion

[![Two residents fitting the thatch](demos/m3/M3ClothWork.jpg)](demos/m3/M3ClothMotion.mp4)

[Watch Hesta and Iver at work](demos/m3/M3ClothMotion.mp4) or
[compare their clothes before and after](demos/m3/README.md#cloth-in-motion).
Folds follow the body and sleeves through the reach. The garments
are still visual stand-ins. [Follow the next roof section as the
household runs short of thatch](demos/m3/README.md#following-the-next-roof-sector).

## Ground at walls and entrances

[![Wall bases and worn entrances at noon](demos/m3/M3YardThresholds.jpg)](demos/m3/README.md#ground-at-walls-and-entrances)

Watch how the ground meets each installed wall. The door direction
and the kernel's walking survey together pick out worn thresholds.
[Compare the same settlement with this layer off](demos/m3/README.md#ground-at-walls-and-entrances).

## Two builders at one roof seam

[![Hesta and Iver working from one scaffold](demos/m3/M3SharedSeam.jpg)](demos/m3/M3SharedSeam.mp4)

[Watch the pair at 1×](demos/m3/M3SharedStroke.mp4) or
[compare the two households and replay the checks](demos/m3/README.md#two-builders-at-one-roof-seam).
When two people are already thatching a round roof, Unreal can place
them on either side of a seam between two installed sections. Each
resident has a separate stance and a reachable strip of reeds.

## Fitting reeds along a curved eave

[![Hesta fitting a roof at site 3238](demos/m3/M3ReedFit.jpg)](demos/m3/M3ReedFit.mp4)

[Watch six seconds of live construction](demos/m3/M3ReedFit.mp4) or
[compare the repaired edge and replay both worlds](demos/m3/README.md#fitting-reeds-along-a-curved-eave).
Hesta braces one hand against the thatch and opens the other on the
return stroke. The same motion works from the ground during repairs.

## How a roof changes as people mend it

[![Gilmar working at the eave of house 70](demos/m3/M3ReedCrew.jpg)](demos/m3/README.md#how-a-roof-changes-as-people-mend-it)

[Compare the thatch while work is underway and after the household finishes](demos/m3/README.md#how-a-roof-changes-as-people-mend-it).
Unreal uses the covering's condition and the work already paid for
to show weathered reed ends and the return of the straw colour.

## Grain at the field edge and after harvest

[![Standing grain and cut stalks at dusk](demos/m3/M3HarvestSun.jpg)](demos/m3/README.md#grain-at-the-field-edge-and-after-harvest)

In the live harvest, 75 more patches turn to stubble as the crew
works. [Compare the dawn fields and the evening harvest](demos/m3/README.md#grain-at-the-field-edge-and-after-harvest)
to see how Unreal follows the worked ground and the cut line.

## Where people walk between homes

[![Morning in the 528-person settlement](demos/m3/M3SurveyHomes.jpg)](demos/m3/README.md#where-people-walk-between-homes)

Repeated foot traffic leaves shorter grass and patches of earth
between the houses. [Compare the same yard at dawn](demos/m3/README.md#where-people-walk-between-homes)
with and without the kernel's monthly wear measurements.

## Coming home through the eaves

[![Gilda working at the eave](demos/m3/M3ReturnSection.jpg)](demos/m3/M3ReturnSection.mp4)

[Follow Gilda back inside for a meal](demos/m3/M3ReturnSection.mp4).
The camera uncovers the door first while the roof stays installed.
[Live return checks and limitations](demos/m3/README.md#coming-home-through-the-eaves).

## At the workshop and at home

[![Brisa coating a workshop wall](demos/m3/M3WorkAddress.jpg)](demos/m3/README.md#when-the-work-site-is-elsewhere)

Brisa reaches the coat between the windows while the workshop is
under construction. In an [older save](demos/m3/M3Offsite.jpg)
she has a workshop order while still at home. The follow view shows
the distance to the job and keeps the hearth clear. [Run both checks](demos/m3/README.md#when-the-work-site-is-elsewhere).

## Following a repair crew out

[![Orla leaving through the closing cutaway](demos/m3/M3RoofSection.jpg)](demos/m3/M3RoofSection.mp4)

[Watch Orla leave home and join the repair crew](demos/m3/M3RoofSection.mp4).
The observer restores the thatch around the doorway as she walks
clear of it. [See all four checks](demos/m3/README.md#following-a-repair-crew-out).

## Light on wet ground

[![A village under diffuse light on a wet autumn day](demos/m3/M3RainLight.jpg)](demos/m3/README.md#light-on-wet-ground)

Daily precipitation now softens the sun and brightens shaded surfaces
in the default Unreal view. [Compare the same trail at noon](demos/m3/README.md#light-on-wet-ground).

## Through the doorway

[![Orla ducks between the posts as the crew leaves home](demos/m3/M3DoorwayFollow.jpg)](demos/m3/M3DoorwayFollow.mp4)

[Watch the new follow camera](demos/m3/M3DoorwayFollow.mp4).
The view follows Orla through the opening and stays close as she
starts work on the boards. [Compare the earlier view and measured
camera motion](demos/m3/README.md#through-the-doorway).
[Compare wear on a surveyed trail](demos/m3/README.md#worn-ground-underfoot).

## Out to mend the roof

[![Orla clears the eave as the next worker ducks through the door](demos/m3/M3RepairApproach.jpg)](demos/m3/M3RepairApproach.mp4)

[Follow Orla to the platform](demos/m3/M3RepairApproach.mp4).
The crew shares one address. Once the kernel reports a repair to the
covering, each person takes a turn at the door and walks around the house
to a separate place on the ground or on the boards.
[Replay the shift and inspect contact measurements](demos/m3/README.md#out-to-mend-the-roof).

## From the yard to the hearth

[![A helper leaving the thatch repair](demos/m3/M3YardReturn.jpg)](demos/m3/M3YardReturn.mp4)

[Walk home with Gilda](demos/m3/M3YardReturn.mp4) as she lets go of the
thatch, turns away from the wall and finds the door. The kernel reports
the change from repair to a meal at home. Unreal connects her last
working position to her place in the room.
[Replay both households](demos/m3/README.md#from-the-yard-to-the-hearth).
In the larger settlement, [compare the same eight fallow plots](demos/m3/README.md#resting-ground)
under the revised soil material.

## Low sun in the repair yard

[![Dara walking past a helper under the eave](demos/m3/M3LateShift.jpg)](demos/m3/M3LateShift.mp4)

[Follow Dara home](demos/m3/M3LateShift.mp4) while another
resident keeps working. The default close view now reveals more
of her face and clothing in the shade before sunset.
[Compare the same moment in both builds](demos/m3/README.md#low-sun-in-the-repair-yard).

## A foothold in the yard

[![Gilda helping to repair a home](demos/m3/M3YardCrew.jpg)](demos/m3/M3YardCrew.mp4)

[Watch Gilda mend the eave](demos/m3/M3YardCrew.mp4) from the
yard at house 77. The close view now shows heels, arches and
individual toes. [Compare the two rigs and replay the work](demos/m3/README.md#a-foothold-in-the-yard).

## At the edge of the thatch

[![Gilmar working beside the repair platform](demos/m3/M3EaveCrew.jpg)](demos/m3/M3EaveCrew.mp4)

[Watch Gilmar help mend the roof](demos/m3/M3EaveCrew.mp4).
Two residents stand on the plank. Gilmar can reach the reeds from
the yard. In this village, five more people now work at the edge
of their roofs instead of gesturing at the hearth.
[Replay both households](demos/m3/README.md#at-the-edge-of-the-thatch).

## Past the sapling

[![Dara leaving the repair platform in autumn light](demos/m3/M3Yard.jpg)](demos/m3/M3Yard.mp4)

[Watch Dara walk home](demos/m3/M3Yard.mp4). A sapling stands
between the scaffold and the door. She passes on the house side
while the camera moves in to clear a neighbouring roof.
[Replay the walk with both lighting modes](demos/m3/README.md#past-the-sapling).

## Home from the roof

[![Orla on her way back to the door](demos/m3/M3Homeward.jpg)](demos/m3/M3Homeward.mp4)

[Follow Orla](demos/m3/M3Homeward.mp4) as she stops mending the
thatch to eat. Her neighbour keeps working. Unreal follows her
around the wall and into the room. [What the simulation decides
and how to replay it](demos/m3/README.md#home-from-the-roof).

## Sharing a repair platform

[![Two residents mending thatch at home](demos/m3/M3RoofCrew.jpg)](demos/m3/M3RoofCrew.mp4)

[Watch the pair at work](demos/m3/M3RoofCrew.mp4). When one resident
leaves, the other keeps their footing on the plank.
[Replay the shift change](demos/m3/README.md#sharing-a-repair-platform).

## Repairing an occupied home

[![Orla working on the thatch at home](demos/m3/M3Mending.jpg)](demos/m3/M3Mending.mp4)

[Watch Orla mend the roof](demos/m3/M3Mending.mp4). Press **B** near
a home under repair to follow a builder. [Compare the same home
the next morning](demos/m3/README.md#repairing-an-occupied-home).

## Flint in hand

[![A maker examining a piece of flint in the original workshop](demos/m3/M3Flint.jpg)](demos/m3/M3Flint.mp4)

[Watch the hands](demos/m3/M3Flint.mp4). A hired worker holds flint
while making sickles. A smaller supply means a smaller stone and a
tighter grip. The observer checks what the owner can supply before
showing the piece. [Replay and limits](demos/m3/README.md#flint-in-hand).

## A maker at work

[![A resident working in a workshop while a larger one takes shape nearby](demos/m3/M3Maker.jpg)](demos/m3/M3Maker.mp4)

[Watch the resident at work](demos/m3/M3Maker.mp4). Press **R**
and zoom inside to see the person's hands move. The readout separates
people working for the firm from places available in this building.
[Replay, checks and limits](demos/m3/README.md#a-maker-at-work).

## Following a workshop move

![A resident-designed workshop during framing](demos/m3/M3WorkshopFrame.jpg)

Press **R** to inspect a site. **G** switches between buildings
assigned to one firm. In this run Brisa's family built a workshop
twice the size of its first one. [See the two sites and who used
the old building next](demos/m3/README.md#following-a-workshop-move).

## Faces at the doorway

![Two residents outside their home](demos/m3/M3Portrait.jpg)

The close view now shows eyes, lips and a shaped nose. Heads vary
in width and depth, hair greys with age and the neck follows the
resident's pose. [Compare the same two people and inspect the
checks](demos/m3/README.md#faces-at-the-doorway).

## Wet ground around the foundations

![Work under way in the rainy spring settlement](demos/m3/M3SpringFootings.jpg)

The soil around the new posts responds to the world's daily weather
and the depth of earth moved. Short grass fits into gaps beside the
plots while worn paths stay open. [Compare the same ground before
and after the material change](demos/m3/README.md#wet-ground-around-the-foundations).

## Making room outside

![Two members of the household outside a thatched home](demos/m3/M3WaitingAfter.jpg)

[Watch one resident step aside as the other comes out](demos/m3/M3Waiting.mp4).
Both report the same outdoor destination. The observer keeps the trip
intact and fits a nearby stance for the person waiting there.
[Compare the earlier overlap](demos/m3/README.md#making-room-outside).

## At the workshop wall

![Brisa smoothing the earth wall beneath the wattle](demos/m3/M3SleeveWall.jpg)

Brisa works around the window of a replacement workshop. The close
view now follows each upper arm with a folded sleeve that shares the
tunic dye. [Compare the old and new fit in two jobs](demos/m3/README.md#at-the-workshop-wall).

## Moving through grain

![Reapers in a lived field at dawn](demos/m3/M3GrainContact.jpg)

[Watch grain part as a resident joins the crew](demos/m3/M3GrainContact.mp4).
Stems bend locally around people. Harvested ground changes only when
the kernel reports progress. [Compare the same view with contact disabled](demos/m3/README.md#moving-through-grain).

## Joining the harvest

![A worker moving into an opening among the reapers](demos/m3/M3JoiningHarvest.jpg)

[Watch resident 16 join the harvest](demos/m3/M3JoiningHarvest.mp4).
The resident arrives at field 74, turns towards a free strip, walks
between the other workers and bends to reap. The simulation chooses
the job and destination. Unreal fits the last steps inside the plot.
[See the movement checks and limitations](demos/m3/README.md#joining-the-harvest).

## A crew works the fields

![Four residents harvesting grain on field 74](demos/m3/M3FieldCrew.jpg)

In this valley Elva weeds and reaps field 74, then threshes its grain
at home, about 147 metres away. The observer follows the task and
location reported by the simulation. People sharing a plot now have
room to work. [Watch the harvest](demos/m3/M3FieldCrew.mp4) or
[compare five tasks in the same valley](demos/m3/README.md#a-crew-works-the-fields).

## Watching a farmer at work

![Resident 38 at work in a seed 7 valley](demos/m3/M3FarmFront.jpg)

The earlier reach still appears when the observer knows someone is
farming but lacks an individual task. The shoulders, sleeves and
knees follow both hands.
[Watch the live capture](demos/m3/M3FieldReach.mp4) or
[compare the earlier pose and three live checks](demos/m3/README.md#watching-a-farmer-at-work).

## A harvest in progress

![Last light on standing grain and the cut field](demos/m3/M3HarvestEvening.jpg)

In this valley, the people had already cut part of a field by early afternoon.
By evening another 75 planting sites had changed from grain to stubble.
Unreal follows reported work, keeping the surviving plants in place.
[See the daylight comparison and the live test](demos/m3/README.md#a-harvest-in-progress).

## The edge of the woods

![A grove beside the morning fields](demos/m3/M3WoodlandMargin.jpg)

[Compare the same trees across two builds](demos/m3/README.md#the-edge-of-the-woods).
At roots beside open land, tree height and the mix of leafy trees
and firs now vary with surrounding habitat.

## A river through the fields

![Gravel banks and a side channel beside worked fields](demos/m3/M3SurveyedBanks.jpg)

[Compare water levels and banks at the same bend](demos/m3/README.md#river-levels-across-the-fields).
As the camera pulls back, the observer keeps the river at the reported
depth above the terrain drawn beneath it. The gravel margin follows
the surveyed channel farther upstream.

## Fields across the valley

![Worked plots and paths beside the river at dawn](demos/m3/M3ValleyFields.jpg)

Pulling back reveals more of the land people have worked. The same
[summer morning at three distances](demos/m3/README.md#fields-across-the-valley)
shows how the observer keeps nearby stalks and distant ground in sync.

## Digging and setting posts

![Nessa braces one hand beside the posthole as she digs](demos/m3/M3WorkingHand.jpg)

Press **B** near an active foundation to watch a builder at work.
The camera follows the resident selected in the inspector. Here Nessa
plants one hand on the ground and works the loose soil with the other.

![A household's first posts beside unfinished foundations](demos/m3/M3FoundationPosts.jpg)

[See this site earlier in the same valley](demos/m3/README.md#digging-and-setting-posts).
The first traces of construction follow labour spent on the foundation.
Each installed timber closes the opening at its own position.

## Thatching a round roof

![A round covering under repair in the running simulation](demos/m3/M3ReedBundles.jpg)

[Compare House 70 during repair](demos/m3/README.md#bundles-on-a-round-roof).
The same straw pattern follows each installed sector through completion.
The kernel controls the covering, wear and repair.

## Spring woodland in Unreal

![Ferns and young trees in March](demos/m3/M3WoodlandHollows.jpg)

In a valley of 1,600 people, some young trees show broad leaves where the
habitat and room allow. Their numbers follow local pole stocks. Ferns gather
in shallow hollows, leaving room for paths, plots and earthworks.
[Compare the same slope before and after](demos/m3/README.md#spring-woodland).

## Waking in Willowstead

[Watch a household wake](demos/m3/M3HouseholdWaking.mp4) in a
1,709-person valley. The simulation determines who sleeps and wakes.
In close views, residents turn their heads and draw one arm and knee
up before pushing off the floor.
[See the midnight comparison](demos/m3/README.md#sleeping-and-waking).

## Around the hearth

![A sleeping household and coals in a stone ring on the sloping earth floor](demos/m3/M3HearthNight.jpg)

[Compare the day and night views](demos/m3/README.md#around-the-hearth).
In an open home, Unreal fits the hearth to the earthen floor and looks
over the near wall. The household's reported fuel supply and the local
sunset govern the glow. Individual coals are visual detail. The glow
alone cannot tell us whether anyone is cooking.

## Following a resident home

[Watch Brisa leave the workshop](demos/m3/M3FollowingHome.mp4).
The close camera rises over the wall and settles inside her home.
You can see the other worker continue at the wall. The camera bridges
a gap in the recorded positions. Brisa's walk between the doors is
still missing. [Replay and limitations](demos/m3/README.md#following-a-resident-home).

## Watching a builder at speed

![Brisa smoothing a wall as the coating reaches the window](demos/m3/M3StandingWall.jpg)

Press **B** to follow a builder. The camera looks across the moving
hand and follows the height of the coat. At 6× the day passes faster
while the strokes stay readable. [Compare shade and sunlight in
the same workshop](demos/m3/README.md#watching-a-builder-at-speed).

## Kneeling at a low wall

![Brisa smoothing the first coat beside the door while a second resident works at the opposite post](demos/m3/M3LowCoat.jpg)

In this workshop, the unfinished strip rises just 43 cm above the
ground under the builder. Brisa kneels to smooth the earth against
the woven backing. [See the replay and stance checks](demos/m3/README.md#kneeling-at-a-low-wall).

## Laying thatch up the slope

![A household workshop with partly covered rafters](demos/m3/M3WorkshopCourses.jpg)

At 36% of the roof work, the thatch on the second slope extends farther
along the eave than along the ridge. The household chose the workshop.
Unreal estimates placement within its current panel from the kernel's
record of work. Compare the [longhouse before and after](demos/m3/M3PartialThatch.jpg)
and see the [live workshop measurements](demos/m3/README.md#laying-thatch-up-the-slope).

## Shallow water beside the settlement

[June river before and after fitting the water to the displayed bed](demos/m3/M3RiverChannelJune.jpg)

The lower view shows the same 13.55 cm channel depth fitted to the visible
bed. Two section centres that were hidden by the terrain are now above
it. Compare [March](demos/m3/M3RiverChannelMarch.jpg) and the
[woodland bend](demos/m3/M3ShallowBanks.jpg). See the [depth checks and
limits](demos/m3/README.md#shallow-water-beside-the-settlement).

## Snow across worked ground

[The same river settlement before and after snow shading](demos/m3/M3SnowBeforeAfter.jpg)

On a cold March day, 125 residents are starting 27 buildings.
The right view shows a new snow surface shared by fields and terrain.
Compare the [December woodland](demos/m3/M3SnowWoodland.jpg) and
[measurements from the running worlds](demos/m3/README.md#snow-across-worked-ground).

## Two seasons on the river

[The same homes under construction and taking shelter](demos/m3/M3MixedHomes.jpg)

On day 60, families are raising frames and coating walls. On day 120,
only two of the fourteen longhouses have reached shelter. By
[autumn](demos/m3/M3MixedHomesAutumn.jpg) all fourteen have roofs and a
[raised granary](demos/m3/M3MixedGranary.jpg) stands by the river.
The test supplies some households with framing knowledge and grain.
They choose the sites, designs and work. See [both seeds and the
remaining shortages](demos/m3/README.md#two-seasons-on-the-river).

## Smoothing earth beside a window

![Brisa pressing an unfinished workshop wall](demos/m3/M3WallStroke.jpg)

[Watch Brisa's hand move across the fresh earth](demos/m3/M3WallStroke.mp4).
The household chose the workshop design after a controlled start.
The simulation reports Brisa working on its walls. Unreal fits her
hands and stance to the installed coat while another builder works
at a separate post. See the [replay and limits](demos/m3/README.md#smoothing-earth-beside-a-window).

## Coating a workshop window

[Woven backing, fresh earth and finished workshop](demos/m3/M3CoatingWindow.jpg)

[Watch the wall rise around the opening](demos/m3/M3CoatingWindow.mp4).
The household chose a replacement workshop after a controlled start.
The simulation specifies the opening and the labor done. Unreal fits
the coat around the hole and rolls the earth over both exposed edges.
[See the closeups, replay and limits](demos/m3/README.md#coating-a-workshop-window).

## Thatching a workshop

[The workshop roof as the household covers each bay](demos/m3/M3FoldingRidge.jpg)

The household chose to replace a crowded workshop in a controlled
starting world. Follow the ridge from left to right in each row.
Only where the two slopes meet does the thatch fold over the top.
[See the saved stages and live replay](demos/m3/README.md#thatching-a-workshop).

## Stepping into a turn

[Watch two residents pass at home 2103](demos/m3/M3TurnAtHome.mp4).
One turns with a 15 kg load while a neighbour ducks under the eave.
The feet step around before either resident moves down the route.

[A resident turning toward the doorway](demos/m3/M3TurnAtHome.jpg)

[Replay and measurements](demos/m3/README.md#stepping-into-a-turn).

## Grass beside the village path

[Dawn light on grass below the village path](demos/m3/M3GrassLightAfter.jpg)

At dawn the grass below the path catches the light even as individual
blades fade from view. Compare the [same village before](demos/m3/M3GrassLightBefore.jpg)
and [a larger settlement](demos/m3/M3WillowsteadGrass.jpg).
[Replay and measurements](demos/m3/README.md#grass-beside-the-village-path).

## Light on standing grain

[Grain heads in the summer valley on day 140](demos/m3/M3SummerHeads.jpg)

The grain has formed heads. The people in this valley have yet to reap it.
At a distance, light now falls on the standing crop wherever it covers
the soil. Compare the dawn field [before](demos/m3/M3StandAfter.jpg)
and [after](demos/m3/M3StandLight.jpg).
[Captures and measurements](demos/m3/README.md#light-on-standing-grain).

## Grain on uneven ground

[Standing grain and the stubble left across a partly harvested plot](demos/m3/M3HarvestContour.jpg)

Each patch follows the slope of the worked soil. Young shoots, tall
stems and cut ends share planting sites. Compare the same summer field
[before](demos/m3/M3StandBefore.jpg) and [after](demos/m3/M3StandAfter.jpg).
[Earlier field checks](demos/m3/README.md#grain-on-uneven-ground).

## Making room at Willowstead

[One resident clears the doorway as a neighbour carries a load inside](demos/m3/M3TunicWalk.jpg)

[Watch the pass at quarter speed](demos/m3/M3TunicWalk.mp4).
The two walkers leave space for each other's arms and the load.
The hem now lifts as a knee comes forward. Compare the walk after a
delivery with the [rigid hem](demos/m3/M3TunicBefore.jpg) and
[moving hem](demos/m3/M3TunicAfter.jpg).
[Replay and limits](demos/m3/README.md#making-room-at-willowstead).

## Turning at the door

[Two residents pass under the edge of a thatched roof](demos/m3/M3ShoulderTurn.jpg)

[Watch the crossing at quarter speed](demos/m3/M3ShoulderTurn.mp4).
One resident steps out as another brings a load home. Nearby walkers
turn their heads into bends and move their shoulders with each step.
[Replay and movement checks](demos/m3/README.md#turning-at-the-door).

## Grass along worn paths

[Morning paths among the houses at Willowstead](demos/m3/M3WillowsteadVerge.jpg)

Walking wears paths into the land. Unreal now shortens grass and ferns
along the surveyed edges and keeps young stems, fallen branches and
thatching shoots clear of the tread. Compare the [previous noon view](demos/m3/M3WornTreadBefore.jpg)
with [the same path after clearance](demos/m3/M3WornTread.jpg).
[Replay and measurements](demos/m3/README.md#grass-along-worn-paths).

## Footsteps at Willowstead

[A resident leaves home empty-handed after fetching water](demos/m3/M3Footfalls.jpg)

[Watch the five-second departure](demos/m3/M3Footfalls.mp4) or
[compare the earlier disappearing load](demos/m3/M3StaleLoad.jpg).
Press **9** in Unreal for 0.1x speed. On short walks through a
household doorway, nearby residents plant each foot on the ground
while the other swings forward. [Replay and limits](demos/m3/README.md#footsteps-at-willowstead).

## Ducking under thatch

[A resident bends under the low thatch and straightens outside](demos/m3/M3LowEaveAfter.jpg)

[Watch the five-second crossing](demos/m3/M3LowEave.mp4) or
[compare the same morning before the change](demos/m3/M3LowEaveBefore.jpg).
The resident's height, the ground and the installed roof determine
how far to bend. An uncovered doorway leaves the walker upright.
[Replay inputs and measurements](demos/m3/README.md#ducking-under-thatch).

## Passing at the door

[Two Willowstead residents pass outside the doorway in four frames](demos/m3/M3DoorSequence.jpg)

[Watch the five-second replay](demos/m3/M3DoorPassing.mp4) or
[compare the earlier overlap](demos/m3/M3DoorOverlap.jpg).
Two residents set out in opposite directions in the same minute.
Press **0** in the new Unreal build to watch at quarter speed.
The observer uses their active trips and the opening in their home.
[How the crossing was measured](demos/m3/README.md#passing-at-the-door).

## Waking up in Willowstead

[Four close views of residents pushing up from the floor and standing](demos/m3/M3WakeSequence.jpg)

[Watch the morning replay](demos/m3/M3WakingUp.mp4) or
[compare the same five seconds before the change](demos/m3/M3WakingBefore.mp4).
When residents wake and stay home, they can push up, bring their feet
under them and stand where they slept. The kernel decides when they
wake and what they do next. [Replay and checks](demos/m3/README.md#waking-up-in-place).

## Morning at the threshold

[A Willowstead household under a partially covered roof](demos/m3/M3SharedFloor.png)

[Watch five seconds inside the dwelling](demos/m3/M3MorningHousehold.mp4).
In the paused view above, five of the eight residents at home are asleep.
Unreal fits their poses around the entrance, posts and one another. Press
**V** near a building and **I** to look inside. The room still lacks
furnishings and people can change poses abruptly.
[Compare the doorway before and after](demos/m3/README.md#morning-at-the-threshold).

## Walking through the first building sites

[Residents between unfinished structures at 06:22](demos/m3/M3WalkingBetweenPosts.png)

[Watch five seconds of the morning rush](demos/m3/M3MorningRoutes.mp4).
This early settlement has 10,024 residents. The observer now retrieves
walking routes in batches so it can follow thousands of journeys at once.
The people and frames are still simple, and most sites are unfinished.
[See the replay and timings](demos/m3/README.md#loading-thousands-of-walking-routes).

## Grass between the houses

[Live Willowstead at dawn with grass between worked plots](demos/m3/M3WillowsteadMargins.png)

In this 1,709-person settlement, a strip of grass survives between
cleared plots. The observer uses actual plot boundaries, surveyed paths
and seasonal ground conditions to place and shade the grass. It adds
no forage. [Compare the same camera with and without these margins](demos/m3/README.md#grass-between-worked-plots).

## The ground people change

[Earlier view of Willowstead at 06:23](demos/m3/M3WillowsteadSoil.png)

Residents leave different marks when they walk, dig and level a site.
Unreal reads the volume already moved and shows a smoother tread along
the routes recorded by the simulation. The difference is clearest
[beside a path](demos/m3/M3SurveyedTread.png) and [across an excavation](demos/m3/M3WorkedSoil.png).
[Compare the same views with uniform soil](demos/m3/README.md#worked-ground-and-foot-traffic).

## Watching residents thatch their homes

In Willowstead, Cerys braces one hand on the last strip of thatch
and works toward the exposed edge with the other. [Pirra bends her
knees](demos/m3/M3RoundCrouch.png) to reach a lower roof. The kernel
reports who's working, where and how much covering is in place.
Unreal estimates the movements from each roof and its platform.
[Watch both builders](demos/m3/M3RoundStroke.mp4) or
[see the live checks](demos/m3/README.md#working-around-a-curved-eave).

![Cerys on the platform at house 2440 in Willowstead](demos/m3/M3RoundBuilder.png)

## Following the thatch around the eave

At dawn the doorway is open and the rafters are still exposed.
The [two planks beside the thatch](demos/m3/M3RoundBoards.png)
move as the household covers more of the roof.
[See the placement checks across three saves](demos/m3/README.md#following-the-thatch-around-the-eave).

![An open doorway under a partly covered roof in Willowstead](demos/m3/M3RoundDoorway.png)

## Closing a workshop wall

The household has filled the bay around the window. Near the doorway,
only a low strip of earth covers the woven rods. [Compare the same
workshop before and after the material change](demos/m3/README.md#closing-a-workshop-wall)
or see [the gable under exposed rafters](demos/m3/M3GableInfill.png).

![Woven rods and a rising earthen coat on the household workshop](demos/m3/M3DaubWork.png)

## Where the rafters meet

The last layer of thatch folds over the rafters once a household
finishes covering its roof. In this settlement the rafters are still
exposed. Compare [a house after repair](demos/m3/M3CrownComplete.png)
and [the measurements from 122 covered homes](demos/m3/README.md#where-the-rafters-meet).

![Morning light through partly covered roofs in the 1,709-person settlement](demos/m3/M3OpenThatch.png)

## Watching a resident fit thatch

[Watch five seconds on both slopes](demos/m3/M3BuilderStroke.mp4).
The resident working on workshop 76 holds the eave with one hand and
presses the covering with the other. Three days later the same resident
is on the far side. Unreal fits the gesture to the strip already built.
The simulation supplies the assignment and construction progress.
[See the full views and measurements](demos/m3/README.md#two-hands-at-the-eave).

![Resident on the working platform beside the unfinished workshop](demos/m3/M3BuilderStroke.png)

## Thatch during a household repair

The occupants of house 70 started this repair in the simulation.
Unreal now shades the overlapping reeds along the roof slope. See
[the same roof after the household finished work](demos/m3/README.md#straw-and-snow-on-round-roofs)
and compare the winter surface in a separate valley.

![Reed bundles and scaffold at house 70 during repair](demos/m3/M3ReedRepair.png)

## Where the workshop meets the grass

The [matched workshop views](demos/m3/README.md#grass-at-the-edge-of-worked-land)
show shorter grass and more visible soil near the scaffold. The same
transition follows field preparation and earthworks in the running world.

![Short vegetation and exposed soil at a workshop under construction](demos/m3/M3WorkshopGround.png)

## Following a builder at the eave

Press **B** to watch a builder. In [this workshop replay](demos/m3/README.md#working-at-the-eave),
resident 3 braces the thatch from a low platform. Three days later the same
resident is working on the opposite slope. The simulation reports who is
building and how much work is paid. Unreal estimates the stance from the
installed covering and local ground.

![Resident 3 standing on boards beside a partially thatched workshop](demos/m3/M3EaveBuilder.png)

## A workshop gets its roof

The [workshop replay](demos/m3/README.md#covering-a-workshop) shows the
household's paid roofing work partway through a bay. The camera below
looks back at the second slope after four more days of work.

![The workshop with the first slope covered and the second still open](demos/m3/M3WorkshopRoofReverse.png)

## The edge of the river

[Compare the same bend](demos/m3/README.md#riverbank-detail) before and
after using the reported channel banks to place gravel, soil and damp rock.
The sharp bends still reveal the drainage grid.

![A narrower band of gravel beside the water](demos/m3/M3BankDetail.png)

## Wind on the river

The [woodland comparison](demos/m3/README.md#wind-on-the-river) shows
shorter crests on the same simulated channel. The banks still look angular.

![Ripples on a bend in the woodland river](demos/m3/M3Current.png)

## A settlement at the edge of the map

The [night view](demos/m3/README.md#looking-inland) opens looking inland
when the ordinary overhead angle would show empty space beyond the map.

![Lamps in a riverside settlement after sunset](demos/m3/M3MapEdge.png)

## Between the houses

In the [fourth-year village replay](demos/m3/README.md#between-the-houses),
individual grass blades fade with distance. The terrain keeps their
pattern between the houses, around fields and beside footpaths.

![Grass and trails around a hall and houses in June](demos/m3/M3VillageCover.png)

## At sunrise

At 06:00 the sun has cleared the horizon. The first posts are up.
Five people share a home coordinate here. Unreal now gives them room
inside their own wall line while they eat, rest or stand. See the
[dawn replay and limits](demos/m3/README.md#at-sunrise).

![Residents among the first posts in a spring dawn replay](demos/m3/M3Sunrise.png)

The [advancing 1440p replay](demos/m3/README.md#moving-crowds-and-distance-fields)
with 10,024 residents measured 7.90 ms per frame on average and 10.99 ms
at the 99th percentile on an RTX 4070 Ti. This is an early settlement with
posts and fields. A dense city with finished buildings remains untested.

## At the door

Press **V** in Unreal near a building to see its entrance at eye level.
Use **Q/E** and the wheel to look around. **I** switches between the
outside approach and the threshold. **V** returns overhead.
The [ground-level checks](demos/m3/README.md#at-the-door) show how a low
roof limits access to a workshop and how the terrain follows a plot
people have leveled.

![Looking through the entrance of a thatched home in the afternoon](demos/m3/M3Entrance.png)

## Watching a crew build a home

In [this spring afternoon in seed 3](demos/m3/README.md#sharing-a-frame),
two residents chose to work on the same house. Unreal shows each person
bracing a separate upright. The simulation identifies the job and the
building. The observer estimates where each worker stands within the frame.

![Two residents working at separate uprights of a house in the valley](demos/m3/M3Crew.png)

## Watching a workshop take shape

Press **B** in Unreal to follow a builder and open their activity record.
Here Brisa has walked to the [new workshop](demos/m3/README.md#at-the-workshop)
and started work on the walls. Her household still uses its old workshop.
The camera stays with her when she changes jobs. At close range,
the [roof opens above the resident](demos/m3/README.md#following-a-builder).

![Brisa at the timber frame of the new workshop in the running simulation](demos/m3/M3BuilderAtWork.png)

![Woven walls and partially coated bays on a household workshop](demos/m3/M3WallWork.png)

The [workshop sequence](demos/m3/README.md#woven-walls-and-earthen-coats)
shows a household building a replacement workspace in a controlled starting world.
Unreal fits woven rods around the design's windows and shows an earthen coat
rising over the backing. The kernel tracks labour by stage. The order within
that stage is a visual estimate. M3 remains open.

## From the fields to the settlement

The [earlier field comparison](demos/m3/README.md#worked-ground-and-cut-straw)
follows a running 1,705-person settlement and a separate saved August harvest.
The edge of the tilled surface varies inside the cleared plot. Where the
harvest has passed, the colour of cut straw remains visible from farther away.
On uncultivated ground, [stands of tall grass](demos/m3/README.md#tall-grass-along-the-bank)
follow the available thatching stock and thin as it runs out.

![Spring field in the running settlement](demos/m3/M3MarginVillage.png)

House 70 has a scaffold at the left eave. The household had completed 33.75%
of its repair when this world was saved. [After loading it and advancing](demos/m3/README.md#reed-courses-through-repair),
the roof component recovered and the scaffold came down.

![Overlapping reed courses on house 70 during maintenance](demos/m3/M3ThatchWork.png)

The [daylight scale check](demos/m3/README.md#house-70-and-the-growing-settlement)
shows 10,022 people and 1,901 unfinished buildings in the live world.
The observer kept standing posts in place through 15 growth steps.
Frame times still spike as the simulation advances.

![Early construction across a running 10,022-person settlement](demos/m3/M3GrowingFrames.png)

The running 1,705-person settlement still has many unfinished roofs.
The [view among the homes](demos/m3/README.md#a-walk-back-to-unfinished-homes)
shows that limitation alongside the field views below. The new
[construction diagnostic](demos/m3/README.md#what-holds-up-the-roofs)
checks how many households could actually start a building session with
the materials and workers they have. The [trip report](demos/m3/README.md#where-the-reeds-go)
traces cutting and delivery. In one day, 341 households made 1,096 cuts
around the same destination as the local stock fell.

This July field grew in a running seed 12 valley. Individual blades now emerge
at the same planting sites as the adult stems. Farther out, field colour follows
growth, available water and the boundary between standing grain and stubble.
Compare [spring before](demos/m3/M3SeedlingBladesBefore.png) and
[after](demos/m3/M3SeedlingBlades.png), then see the
[partial harvest and measurements](demos/m3/README.md#cereal-fields-at-two-scales).

![Standing cereal in the running July valley](demos/m3/M3LivingCereals.png)

## Roofs grow across their frames

New frame designs divide roof coverings and ground floors into bays. In this running
workshop scenario, paid construction fills the roof section by section, with continuous
material detail across joins. Brisa's activity now names the workshop and reports
the same stage and progress as the building inspector. Older saved designs retain
their original geometry.
The scenario starts with supplied knowledge, resources and crowding; it demonstrates
ordinary construction after that setup, not spontaneous adoption in an untouched world.
The architecture diagnostic can now price a storage loft inside an existing
timber frame, check load capacity and compare spoilage savings with labour and
hauling. These are read-only estimates. Physical extensions and full M3
acceptance remain unfinished.
[Construction captures and checks](demos/m3/README.md#roof-coverings-by-bay).

![Brisa thatching the workshop roof at 49% completion](demos/m3/M3WorkshopInspector.png)

## Ground follows summer conditions

Open ground now blends a shared CC0 grass material using kernel soil water, temperature
and dormancy. The running summer view is less uniformly tan; cold and winter checks
retain their previous response. This improves seasonal presentation without adding plant
ecology. Sparse cover, simple roofs and people still fall well short of the concept images.
[Matched captures, validation and timings](demos/m3/README.md#fresh-and-dry-ground).

![Seasonal grass material in the running woodland](demos/m3/M3FreshGroundLive.png)

## Less repetitive ground

Grass and woodland ground now vary the placement of their shared scans while retaining
physical texture scale, habitat selection and kernel weather. Matched captures show a
modest reduction in repeated rows; live summer, winter, terrain edits and save/load pass.
The dry-looking palette and sparse cover still fall well short of the concept images.
[Comparison and timings](demos/m3/README.md#less-repetitive-organic-ground).

![The updated ground material in a running woodland](demos/m3/M3GroundPatchesWoodland.png)

## Frames assemble around their supports

Partial frames now show posts and supporting beams before dependent roof members,
instead of following the parts' identifier order. A matched saved-world view keeps the
same construction progress and piece count; the long ridge waits for the rafters beneath
it. Finished designs, resources and simulation rules are unchanged.
[Comparison and limits](demos/m3/README.md#support-order-within-a-partial-frame).
[Watch the five-second live capture](demos/m3/m3-workshop-frame.mp4).

![A partial frame drawn in structural assembly order](demos/m3/M3FrameOrder.png)

## A workshop grows through construction

A crowded firm can now commission a larger workshop using its household's knowledge,
resources and available ground. It keeps working in the old building until the new roof
is usable. A 90-day controlled-start scenario completes the construction, accounts for
the materials, moves the firm and sees another firm reuse the old shell. This is a
functional replacement, not an in-place extension or proof of its frequency in untouched
worlds. [Stages, captures and checks](demos/m3/README.md#building-a-larger-workshop).

![The completed replacement workshop beside the retained smaller building](demos/m3/M3WorkshopReplacementAfter.png)

## River surfaces follow the current

River detail now moves downstream using the same current speed the kernel gives boats.
Water also refracts the visible riverbed; the existing material had refraction disabled.
Matched running-world recordings, a fresh world and packaged save/load checks pass.
Angular banks, repetitive ripples and sparse surroundings still fall short of the concept
images. [Captures, checks and limitations](demos/m3/README.md#kernel-driven-river-surfaces).

![The running simulation with current-driven river detail](demos/m3/M3RiverCurrent.jpg)

## Fast-forward lighting experiment

The opt-in atmospheric renderer now adjusts exposure with playback speed. A matched
saved-world recording retains dusk and dawn detail that previously disappeared into
black or white. Ordinary-speed night, paused-world and lifecycle checks pass. The default
lighting is unchanged; hard contrast and bright low-sun foliage remain unresolved.
[Paired captures and limitations](demos/m3/README.md#playback-aware-atmospheric-exposure).

![The running experimental renderer at dawn](demos/m3/M3ExposureDawn.jpg)

## Continuous crop canopies

Mature plants now extend naturally across rendering-patch edges, removing the exposed
grid without adding plants or changing farming. Root positions, growth stages and cut
stems remain synchronized. Matched saved-world and advancing-world checks pass.
[Before/after captures and limits](demos/m3/README.md#continuous-crop-canopies).

![A running field with continuous crop canopy](demos/m3/M3CropContinuityLive.png)

## Continuing the lived village

The latest native run follows the seed-7 settlement through another 180 days and
into winter. Its hall is complete, but 224 starvation deaths occurred during that
period. The capture exposes sparse winter ground detail and smooth roofs; larger
settlement survival and visual realism remain open work. This is a lived world,
not evidence that the new workshop-reuse decision occurred in this settlement.
[Validation and remaining work](demos/m3/README.md#roomier-workshop-reuse).

![The continued village and its finished hall in winter](demos/m3/M3WinterContinuation.png)

## Fuller cereal fields through the growing season

The original crop kit now gives each planting site a curved main stem and two shorter
side shoots. Leaves and ears stay attached as the shape changes; harvest leaves the
corresponding cut stems. Existing kernel growth, water and reaping state still control
the field. Native seedling, leafy, headed and harvest checks pass, including an exact
saved harvest comparison. The later continuity fix above removes exposed patch seams;
uniform color remains visible.
[Captures, performance and limits](demos/m3/README.md#cereal-canopies-and-harvest).

![A fuller cereal canopy in a running 140-day world](demos/m3/M3CerealCanopy.jpg)

## Seasonal variety in woodland

The shared woodland palette now includes a scanned CC0 broadleaf tree alongside firs.
Existing kernel habitat and cleared ground determine where trees can appear; all forms
share the same instance budget. Calendar dormancy removes broad leaves in winter while
the woody branches remain. Summer/winter captures, terrain contact and budget checks
pass. This advances vegetation presentation, not individual tree ecology or full M3
acceptance. [Evidence and limits](demos/m3/README.md#seasonal-broadleaf-woodland).

![Broadleaf trees beside an agent-worked field in the lived village](demos/m3/M3BroadleafSummer.jpg)

[Winter branches](demos/m3/M3BroadleafWinter.jpg) and
[matched palette comparison](demos/m3/README.md#seasonal-broadleaf-woodland).

## Excavation changes the visible ground

Worked pits, spoil heaps and grading platforms now clear decorative plants and expose
scanned soil in Unreal, using existing kernel records. A bounded material cache preserves
the footprints as the camera moves; it adds no new terrain or resource state. Native
checks cover the lived village and 10,024-person stress world. Detailed pit faces and
spoil geometry remain unfinished. [Captures and validation](demos/m3/README.md#worked-ground-follows-excavation).

![Worked excavation footprints in the lived village](demos/m3/M3WorkedEarth.jpg)

## People show the work they are doing

Unreal now reads each person's current physical action from the kernel, distinguishing
work from the journey to it. The existing primitive figures bend, use jointed arms,
rest and lie down for sleep; nearby articulation has a fixed population cap.
[Native captures and current validation](demos/m3/README.md#people-show-their-current-physical-activity)
include a [short recording of actual field preparation](demos/m3/M3FarmingAction.mp4).
Realistic characters, tools, contact with work surfaces and full M3 acceptance remain open.

![The visible farmer and the kernel's explanation of the chosen work](demos/m3/M3FarmingAction.jpg)

## A collapsed frame no longer traps its builders

Agents now abandon an unfinished ruin, design and build a replacement, and clear the
old structure when the new roof provides shelter. Queued work cannot spend more labor
or materials on the ruin. Three controlled-collapse worlds recover through normal
decisions; Unreal also resumes the saved collapse and displays the replacement's stages.
The damage is injected for this check. Designs, resource use and recovery are simulated.
[Captures and limitations](demos/m3/README.md#replacing-an-unfinished-ruin).

![The agent-built replacement after resuming the collapsed world in Unreal](demos/m3/M3Rebuild.jpg)

M3 remains incomplete. Remodeling, larger-settlement construction throughput and the
large visual gap from the concepts remain open.

## Woodland gains a low vegetation layer

Four shared CC0 fern variants now follow saved woodland habitat, clearings and
surveyed trails within the existing ground-cover budget. Kernel wind, soil moisture,
calendar and snow state drive their appearance. They are habitat presentation, not
individually simulated or harvestable plants. Native summer, winter, terrain-edit
and budget checks pass; M3 remains incomplete.
[Captures, timings and limitations](demos/m3/README.md#woodland-understory).

![Running summer woodland with imported fern variants](demos/m3/M3Understory.jpg)

The new leaves add recognizable structure near the ground. Sparse vegetation,
uniform surfaces, unfinished architecture and simple people still leave a large
gap from the concept images. The [winter capture](demos/m3/M3UnderstoryWinter.jpg)
shows the same layer responding to the simulation's snow line.

## Walking leaves a visible route

Unreal now displays the kernel's surveyed walking trails through a local soil-material
mask. Grass and decorative trunks leave their corridors; wear, wetness and snow shape
their appearance. Camera movement preserves the markings in world space. These paths
come from existing simulated travel, with no authored street layout.
[Native comparison, checks and limitations](demos/m3/README.md#walking-leaves-a-visible-route).

![Earlier live village check with the corrected hearing schedule](demos/m3/M3VillageReview.jpg)

This earlier recheck contains 1,335 residents and 389 buildings, with 11.131 ms p99
at 1440p. The scheduling correction makes no visual change; unfinished roofs,
sparse understory and simple people remain major gaps from the concept images.

## Thirty days with ten thousand inhabitants

A deliberately oversized founding-band test reaches 10,024 people and 1,899 designs.
Packaged Unreal loads and advances it, with frame mean/p99 of 13.78/15.12 ms in the
frozen dawn view. **No homes are complete:** material supply remains a major limit.
This tests early construction at scale, not natural city growth or a finished city.
[Full evidence and limits](demos/m3/README.md#thirty-days-with-ten-thousand-inhabitants).

![A lived 10024-person early settlement at dawn](demos/m3/M3TenThousand.jpg)

## More residents' carried loads reach the observer

Nearby inventory queries now rotate through residents instead of repeatedly serving
the first 64. The same request budget covers all 1,454 nearby people in the native
regression; a separate saved noon scene draws five carried bundles previously omitted.
The kernel still owns the inventories. [Coverage checks and limits](demos/m3/README.md#more-residents-carried-loads-reach-the-observer).

![The current observer advancing Willowstead after the load-query correction](demos/m3/M3CrowdLoads.jpg)

## A larger crowd without rebuilding every frame

The observer now updates crowd instances in place. In a 9,997-person benchmark,
mean frame time fell from 28.08 to 16.20 ms for the same frozen world. An advancing
comparison fell from 27.87 to 14.15 ms. These are early construction sites, not a
finished city; [full settings, checks and limits](demos/m3/README.md#a-larger-crowd-without-rebuilding-every-frame)
remain part of M3 validation.

![The current observer advancing the separate 1709-person Willowstead world](demos/m3/M3CrowdInstances.jpg)

## Woodland follows the wind

Nearby firs now bend gently with the kernel's wind direction and speed. Roots stay
fixed; distant trees and loose wood avoid unnecessary deformation. The shared CC0
meshes and four materials remain instanced. Summer and winter checks pass.
[Native motion comparison and measured limits](demos/m3/README.md#woodland-follows-the-wind).

![The latest lived winter check with wind and kernel snow shading](demos/m3/M3TreeWindWinter.jpg)

## Crowd contact while the camera moves

The camera now follows the selected resident before terrain detail changes, and the
crowd is placed once against the resulting triangles. A new native probe caught gaps
up to 1.60 m in the transition frame that the older settled-camera check missed.
All three camera transitions now pass, followed by 24 nearby collision checks.
[Failed control, corrected build and limits](demos/m3/README.md#crowd-contact-while-the-camera-moves).

![The latest advancing 1709-person village after the transition correction](demos/m3/M3CrowdTransition.jpg)

## Materials for a useful building session

Workers now recognize when a small material stock cannot support a building session,
and may gather from a nearer remembered source before dusk. The check respects each
household's available workers and methods, shared material slots and stage completion.
In matched thirty-day Willowstead runs, the revised rule installed 786 kg more thatch
and 169 kg more timber, with eleven additional roof sectors overall. No home finished.
M3 remains incomplete; the political approximation check also remains an open failure.
[Native comparisons, long-run results and validation](demos/m3/README.md#materials-for-a-useful-building-session).

![The 1709-person village advancing with the revised supply decisions](demos/m3/M3BuildingSupplies.jpg)

## People on the displayed terrain

Citizens now follow Unreal's displayed terrain triangles at each distance level. A
frozen 1,363-person village exposed offsets up to 1.35 m against the distant terrain;
the corrected build also passed a live 1,705-person run and 24 nearby collision checks.
This corrects body placement; the simple figures still need better anatomy and animation.
[Native checks and limitations](demos/m3/README.md#people-on-the-displayed-terrain).

![The advancing Willowstead village after correcting crowd placement](demos/m3/M3CrowdTerrain.jpg)

## Thatching grass on the river margin

The tall grass that households can cut for roofing now appears where the kernel reports
standing material. In one Willowstead patch the observer drew 475 clumps in March and
755 in August. The paired noon view below shows the same saved world in both builds.
[Stock measurements, placement checks and camera settings](demos/m3/README.md#thatching-grass-on-the-river-margin).

![Willowstead riverbank before and after the observer drew the stored thatching grass](demos/m3/M3ThatchingGrass.jpg)

## First light in Willowstead

At 06:00 on May 30 the sun has been up for an hour and three quarters. The packaged
observer now lights the fields from the northeast, using the same seasonal day as the
people working them. Both views below load the same save and camera. The previous build
is on the left. [Calendar, native measurements and reproduction](demos/m3/README.md#seasonal-daylight-in-willowstead).

![The same May field before and after seasonal sunrise](demos/m3/M3SeasonalDawn.jpg)

## Emmer before harvest

In a field sown by the seed-12 households, the mature plants carry tapered ears and curved
blades. The observer uses each field’s growth and reaping work to replace standing plants
with cut stems. Standing plants bend with the reported wind. Their height and green foliage also reflect the share of seasonal water demand the field has met. Watch the same field in
both builds in the [five-second harvest comparison](demos/m3/M3EmmerWind.mp4).
[Crop geometry and live harvest checks](demos/m3/README.md#emmer-in-a-lived-field).

![A standing crop of emmer before harvest](demos/m3/M3EmmerField.png)

## Willowstead’s first finished homes

Five of Willowstead’s 389 houses were complete on day 545. Families still working on
323 roofs lacked 266 tonnes of thatch between them. The running Unreal observer shows
their covered homes alongside partial roofs in the same settlement.
[Second-summer construction and population record](demos/m3/README.md#willowsteads-second-summer).

![The second August in Willowstead](demos/m3/M3WillowsteadSecondSummer.png)

### Fields follow the land

Cleared earth now follows the actual terrain triangles, including across slopes and changes
in viewing distance. In the December settlement, the observer covered the measured 31,699 m²
of visible cleared ground with 1,938 triangles. [Matched captures and field-contact checks](demos/m3/README.md#fields-follow-the-terrain).

![The lived December woodland edge and neighbouring cultivated ground](demos/m3/M3FittedFields.png)

### Soil in the lived fields

The packaged observer now uses scanned earth on cleared fields and shades each plot from
its own stored soil water. An earlier crop run shows the ground through a field of emerging
seedlings. [Matched December view, crop captures and measurements](demos/m3/README.md#field-soil).

![Seedlings over the field soil in April](demos/m3/M3SeedlingsFieldSoil.png)

### Gathering changes Willowstead's woodland

In the same woodland patch, the founding households had access to 1,970 kg/ha of poles
on day 1. By day 300, 27 kg/ha remained. The packaged Unreal observer now shows fewer
young stems and fallen limbs as households use those two resources. These daylight views
are from the same camera in the running seed-2 world.
[March and December captures, stock measurements and performance](demos/m3/README.md#harvested-woodland).

![Young firs and fallen wood near Willowstead in March](demos/m3/M3WoodlandStocksMarch.png)

### Willowstead reaches its first winter

After 300 simulated days, 313 households had reached roofing. Finishing the roofs they
were already working on would require another 335 tonnes of thatch beyond their stores.
The live Unreal capture shows which sections they had covered by December 27, when the
settlement reached 1,671 people. The partially covered roofs, repetitive plans and bare
ground remain visible limitations. [Spring-to-winter record](demos/m3/README.md#willowstead-at-1601-residents).

![Partially thatched homes at the same Willowstead sites in December](demos/m3/M3WillowsteadWinter.png)

### The August comparison

The close view shows the 1,630-resident settlement at 13:23 on August 29. The repeated
pale patches at the fir bases were ground captured in the original tree scans. Preparing
the edges to sit beneath the terrain leaves the trunks rooted beside households' active
building sites. [Matched before and after captures](demos/m3/README.md#fir-roots-on-the-valley-floor).

![Firs among partially built homes in Willowstead](demos/m3/M3FirRoots.png)

## Willowstead under construction

The seed-2 scale run starts with 1,600 people. After a month, households have laid out
332 homes covering 10,040 m² of designed floor area. None has a finished roof. The packaged
observer continued the save into April, when it showed 1,601 residents, 333 sites and 203
fields. At 2560×1440 the ten-second live sample averaged 8.84 ms per frame on the RTX 4070 Ti.
By day 90, 322 households were framing, six were building walls and fourteen were
thatching. The frame crews still needed 154 tonnes of timber between them.
At six months, 38 homes had reached roofing. The August capture shows partially
thatched roofs and exposed framing at the households' actual sites.

![Willowstead residents and partially built homes on August 29](demos/m3/M3WillowsteadDay181.png)

See the [run details and visual limitations](demos/m3/README.md#willowstead-at-1601-residents).

![Willowstead residents and post rings alongside spring fields](demos/m3/M3WillowsteadDay31.png)

## Woodland beside the village fields

The fir canopy now carries the source artist's colour variation, with a separate mask for
light passing through the needles. A corrected Unreal import preserves that variation on
both tree meshes. This view holds the 528-person village at the same minute and camera
with 2,237 visible tree instances. Frame mean/p99 measured **7.320/9.184 ms** at 1440p.
Sparse understory, regular tree spacing and the bright sunrise in the experimental lighting
rig remain visible gaps. M3 is in progress. [Matched captures and native checks](demos/m3/README.md)

![Fir crowns at the edge of cultivated village fields](demos/m3/M3FirNeedles.png)

### Earlier M3 capture: roof direction and damp thatch

Rectangular roof courses now cross the slope and scanned fibres follow it, at the source's
physical texture scale. The shared roof material responds to the kernel's existing exposed-fuel
moisture, with snow taking precedence. Construction, damage/repair, resumed natural upkeep,
winter and save/load checks pass in the packaged application. The gain is modest; smooth
roofs, sparse ground, pale foliage and basic people remain far from the concepts. **M3 remains
incomplete.** See the [matched comparison, checks and timing limitations](demos/m3/README.md).

![The lived village's unfinished hall with corrected roof courses and moisture response](demos/m3/M3RoofSurfaceVillage.png)

### Earlier M3 capture: ground-cover patches

Imported grass now forms varied patches instead of an almost uniform scatter. Clearing
uses each rendered patch's bounds, and a temporal fade softens the distance boundary.
The comparison holds the same 528-person village at the same saved minute and camera;
frame mean/p99 is **8.045/9.670 ms** at 1440p on the RTX 4070 Ti, versus **8.269/9.923 ms**
before. Checking nearby clearing plots cuts total foliage rebuild time from **23.0 to
10.0 ms** in this view, preserving every exclusion decision against a full-scan check.
These short observations do not establish city-scale performance. The visible gain is
modest: bare tan ground, repetitive roofs, pale trees and basic inhabitants remain far from
the concept. Grass patchiness is cosmetic, with kernel land-use exclusions; it is not live
ecology. **M3 remains incomplete.** See the [comparison and checks](demos/m3/README.md).

[![Ground-cover patches around the lived settlement's unfinished hall](demos/m3/M3GroundCoverPatches.png)](demos/m3/m3-cover-patches.mp4)

### Earlier lived-world capture: M3 fourth-year settlement

The seed-7 village has lived another two years, reaching 528 people and 124 structures.
It has naturally begun a 72 m² public hall alongside 123 homes. The hall remains unfinished;
private longhouses, granaries and workshops have not appeared in this run. The updated Unreal
package loads the snapshot and advances another day. This demonstrates continuing simulated
construction, with substantial visual and behavioural gaps still remaining.

![The lived fourth-year settlement and its unfinished hall](demos/m3/M3FourthYearVillage.png)

### Earlier M3 weather-driven ground

Terrain now responds to the kernel's soil water and daily weather through shared materials.
Porous ground and mineral surfaces darken differently; snow retains precedence. An exact
saved-world comparison confirms the response without advancing the simulation. At 1440p,
frame mean/p99 is **6.317/8.621 ms**, versus **6.266/8.143 ms** before. These are short
observations in a 32-person world, not city-scale acceptance. The visual change is modest;
uniform tan terrain, sparse understory and pale foliage remain far from the concept target.
**M3 remains incomplete.** See the [comparison and limitations](demos/m3/README.md).

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3GroundWeather.png" alt="Lived M3 world with soil-water and daily-weather ground shading, paused at the exact saved minute" width="900"></a></p>

### Earlier M3 woodland and winter weather

Imported fir needles and branches now receive the kernel's snow line, consistent with
terrain and roofs. Four shared materials serve both tree variants; no per-tree actors or
new simulation state were added. The source fir's zero-specular setting is restored, but
pale canopies and hard shadows remain. This is surface shading, without snow thickness,
branch loading or individual tree ecology. **M3 remains incomplete.**

The [M3 record](demos/m3/README.md) includes the naturally lived 35-person winter world,
summer woodland, and the 496-person village. Packaged terrain, material binding and
save/load checks pass. At 1440p, winter frame mean/p99 is **10.371/12.326 ms** with 6,777
trees; the wider village is **5.795/7.521 ms** with 2,108. These are short GPU observations.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3WoodlandWinter.png" alt="M3 work in progress: winter woodland, ground and agent-built roofs share the kernel snow line" width="900"></a></p>

A separate **opt-in lighting experiment** uses daylight-scale sunlight, a live sky capture
and bounded exposure. Native day/night/winter checks run, but the daytime visual gain is
unclear. A 110-second 10× capture crosses a full day/night cycle, exposing overly bright
low-sun canopies. It remains outside the default rig;
see the [comparison record](demos/m3/README.md) before using it.

### Earlier M3 woodland at settlement scale

The same 496-person village now retains a wider, budgeted region of habitat-driven trees.
Camera zoom no longer hides the nearby woodland, and roof/crop updates with unchanged
clearing footprints avoid rebuilding it. Stable placement, terrain alignment and reduced/
disabled budgets pass packaged checks. The [M3 record](demos/m3/README.md) compares matched
views: 2,108 trees, frame mean/p99 **5.762/7.675 ms** at 1440p on the RTX 4070 Ti.
Pale foliage, regular spacing, bare terrain and simple architecture remain obvious;
M3 is incomplete and these are village observations, not city-scale acceptance.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3WoodlandRange.png" alt="M3 work in progress: habitat-driven woodland now remains visible around the 496-person village" width="900"></a></p>

### Earlier M3 channel relief and a second year

New worlds now cut channel beds from catchment flow, and tributaries retain their own
discharge at confluences. Existing saves keep their terrain. The [M3 record](demos/m3/README.md)
documents the terrain diagnosis, corrections and limitations. A year of normal household
work grows this village from 471 people/103 buildings to **496 people/114 buildings**;
the later capture shows roofs completed by the simulation.

The final kernel suite passes **1,423 tests**; ten worlds pass ten simulated years.
Packaged lifecycle, terrain/collision, night and both saved-village checks pass.
The later 1440p view measures frame mean/p99 **6.694/8.985 ms** on the RTX 4070 Ti,
with other validation running. This is village evidence, not city-scale acceptance.
Sparse vegetation, nearly uniform ground, simple repetitive architecture and angular
shorelines remain far from the concept targets. M3 remains incomplete.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3ReliefVillage.png" alt="M3 work in progress: 496 residents and 114 agent-built structures after another year of household work" width="900"></a></p>

### Earlier M3 riverbed surfaces

The [M3 continuation](demos/m3/README.md) now selects scanned gravel from the kernel's
river cells, replacing grass-textured riverbeds. A small data texture keeps the material
boundary independent of terrain mesh detail. The 479-person, 102-building village still
constructs its own houses; this renderer change adds no resources or simulated geology.

The packaged 1440p overview measures frame mean/p99 **6.391/8.632 ms** on the RTX 4070 Ti.
River-map agreement, terrain edits/collision and save/load pass. The existing kernel,
commons, web and long-run checks remain applicable: simulation code is unchanged in this
material slice. These are short village observations, not city-scale acceptance.
Angular channels, flat banks, sparse ground detail and simple buildings remain far from
the concept targets. M3 remains incomplete.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3RiverbedVillage.png" alt="M3 work in progress: kernel river cells select gravel beside an agent-built village" width="900"></a></p>

### Earlier M3 shared riverbanks

The [M3 continuation](demos/m3/README.md) gives new worlds one channel footprint for
land use, full-width fords, boat access and Unreal water geometry. Bridges span the wet
cells between dry banks; mills seek reachable shores. Existing saves retain their water
and terrain. The capture shows 479 residents and 102 structures in a naturally growing
village, including unfinished roofs. The kernel still chooses and pays for construction.

The final packaged overview measures frame mean/p99 **7.660/10.998 ms** at 1440p on the
RTX 4070 Ti while other validation runs. Ten worlds pass ten simulated years. This is
village evidence, not city-scale acceptance. Optional household resolution still fails
its existing aggregate consistency gate; the [validation record](demos/m3/README.md)
distinguishes that limitation from the passing default simulation and native checks.

Angular banks, grassy riverbeds, sparse vegetation and simple buildings remain obvious.
This improves simulation/rendering agreement; it does not establish photorealism or finish M3.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3Channels.png" alt="M3 work in progress: a 479-person village uses the same river footprint for land use and Unreal water" width="900"></a></p>

### Earlier M3 water integration

The [M3 continuation](demos/m3/README.md) connects river surfaces to the kernel's existing
channel depth and reported wind. Single-layer water shading adds transparency and reflection;
zero-flow reaches disappear. This seed-7 world contains 522 residents and 115 structures
built by its inhabitants. The 1440p overview measures frame mean/p99 6.380/8.780 ms on the
RTX 4070 Ti. Full kernel validation passes 1,407 tests; packaged depth, terrain, night and
save/load checks pass. These short village checks do not establish city-scale performance.

Close inspection exposes a remaining mismatch between channel width and the river-cell
land-use mask. Shorelines, grassy riverbeds, bare slopes, sparse trees and simple buildings
still fall far short of the concept targets. M3 is incomplete.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3Water.png" alt="M3 work in progress: kernel-driven river depth beside a 522-person village" width="900"></a></p>

The [earlier bank and river-join comparison](demos/m3/README.md) records generator-2 bank
retreat, corrected terrain alignment and route-search repairs. Existing saves retain their
terrain; the ten-world, ten-year validation passed before this water presentation change.

### Earlier M3 fitted thatch roofs

The [M3 roof continuation](demos/m3/README.md) closes covering gaps and fits the visible
skin around actual rafter dimensions. Shared CC0 scanned thatch maps replace the mottled
shader, with texture scale derived from each roof. This is the same naturally built,
maintained house as the earlier capture, loaded at the same saved minute. Its design,
materials and repair history are unchanged. Smooth silhouettes, simple walls and people
still fall well short of the concept targets; M3 remains incomplete.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3Thatch.png" alt="M3 work in progress: fitted scanned thatch on a naturally built and maintained home" width="900"></a></p>

### Earlier M3 natural maintenance

Two naturally built villages now have verified roof-maintenance cycles: households obtain
materials, pay for repair work, and restore the worn component. Unreal shows renewal and a
temporary work platform from structured kernel progress. These are paused captures of
actual lived states; the [M3 record](demos/m3/README.md) includes the simulation runs,
exact mid-repair save/load checks and a seed whose residents left before a repair cycle.
Expansion, repurposing, realistic worker animation and full M3 acceptance remain unfinished.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3NaturalRepairDuring.png" alt="M3 work in progress: a naturally chosen roof repair, with a temporary platform at 34.8 percent paid work" width="900"></a></p>

### Earlier M3 imported ground cover

The preceding [M3 checks](demos/m3/README.md) replace cone grass with CC0 scanned tufts.
Stable, bounded instances follow terrain and cleared plots; reported wind bends the tips,
and calendar/snow state changes their material. A 471-person close view measured 11.35 ms
p99 at 1440p on the RTX 4070 Ti. This is a short village check, not city-scale acceptance.
Tuft repetition, sparse ground, simple buildings and people still fall far short of the concepts.

<p align="center"><a href="demos/m3/m3-ground-cover.mp4"><img src="demos/m3/M3GroundCover.png" alt="M3 work in progress: imported grass around agent-built homes in a running world" width="900"></a></p>

[Watch the ground-cover recording](demos/m3/m3-ground-cover.mp4) · [Results and reproduction](demos/m3/README.md)

### Earlier M3 crop growth and harvest

The preceding [M3 checks](demos/m3/README.md) show separate seedlings, leafy crops, grain heads
and cut stubble in naturally farmed worlds. Kernel age and reaping work select the geometry;
the capture below shows a real field partway through harvest. Four seasonal 1440p checks
on the RTX 4070 Ti measured 7.51–8.59 ms p99. The plants remain a simplified original kit:
wind, stress/lodging, post-thresh residue and fuller terrain grounding remain open.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3CropHarvest.png" alt="M3 work in progress: standing grain and cut stubble follow an agent-worked field's reaping progress" width="900"></a></p>

### Earlier M3 terrain and larger settlement capture

The latest [M3 continuation](demos/m3/README.md) adds scanned CC0 grass, forest-floor and rock surfaces, selected by saved habitat and terrain slope, with distance-aware detail and balanced daylight exposure. The capture shows a lived 471-person settlement with 104 agent-built structures. Its final 1440p checks on the RTX 4070 Ti measured 7.602 ms p99 from above and 10.195 ms closer in. Earlier checks also cover 273 people. These controlled immigration scenarios validate larger villages, not spontaneous migration or city-scale performance. CC0 fir instances follow saved woodland habitat, excluding water and cleared fields/building plots. Earlier captures show naturally lived summer and winter worlds. After 300 days,
the winter settlement has snow-covered roofs and an unfinished frame; its inspector shows
the same people, resources and cold weather. The summer capture shows crop age and clearing work. Crop patches contain 64 plants, with the newer stage geometry described above; species diversity, forest ecology and full
M3 visual acceptance remain unfinished. A separate placed-design diagnostic checks frame
houses, stores and workshops through damage and exact restoration.

<p align="center"><a href="demos/m3/README.md"><img src="demos/m3/M3TerrainClose.png" alt="M3 work in progress: scanned ground and agent-built structures in a running 471-person settlement" width="900"></a></p>

[M3 results, captures and limits](demos/m3/README.md) · [All demo versions](demos/README.md)

## Earlier live demo: M2, first light in Unreal

The M2 capture returned to the Unreal track: 32 founders live for 90 days, build their
homes from the kernel's grammar, and gather by fuel-lit hearths. The standalone client follows
a resident and shows their existing inspector. This is the first kit and crowd v0; later city
styles and close-up characters remain future rendering work. The earlier M9 video shows the
more advanced many-settlement simulation. M10 has a runnable example and report workflow,
while its complete observer demo remains in progress.

<p align="center"><a href="demos/m2/m2-first-light.mp4"><img src="demos/m2/first-light.png" alt="M2 live Unreal demo: the first village at night" width="900"></a></p>

[Watch the M2 demo](demos/m2/m2-first-light.mp4) · [M2 measurements and reproduction](demos/m2/README.md) · [Earlier M9 demo](demos/m9/m9-overview.mp4) · [All demo versions](demos/README.md)

These generated previews show the project's longer-term historical and modern scope. They are concept art, not screenshots of implemented features.

<p align="center">
  <img src="assets/previews/civilization-engine-hero.png" alt="Concept art of a historical settlement growing into a city" width="48%">
  <img src="assets/previews/civilization-engine-modern.png" alt="Concept art of a modern river metropolis" width="48%">
</p>

## Technical highlights

- **Kernel and observer:** Rust simulation workspace; TypeScript and PixiJS web observer; versioned FlatBuffers boundary and portable C interface.
- **Emergent simulation:** event-scheduled people and household economies, authored building grammars, institutions, weather, water, disease, conflict and transport.
- **Many-settlement scale:** each person remains individually represented; settlements away from the observer's focus can resolve household work once per day.
- **Industrial systems:** river-powered installations drive recipes; households can build mills, mines and works, lay rail, operate trains, and produce and distribute gas light.
- **Persistence:** checksummed versioned snapshots with explicit migrations. Current boundaries: wire 1.119, save schema 219 and content API 200.

## Run it

Install the pinned Rust toolchain and Node.js 22, then launch from the repository root:

```sh
./tools/run.sh          # macOS and Linux
```

On Windows, run `tools\run.ps1` in PowerShell. The observer opens at <http://127.0.0.1:7420/>. See [AGENTS.md](AGENTS.md) for development commands and change requirements.

## Documentation

- [Project plan and milestone status](PROJECT_PLAN.md)
- [Development journal and technical guides](docs/development-journal/README.md)
- [Demo gallery across milestones](demos/README.md)
- [Architecture decision records](decisions/README.md)
- [Research index](research/README.md)
- [Content authoring guide](content/README.md)
- [Web observer guide](web/README.md)

## License

No license has been added. Until one is chosen, the repository does not grant reuse or redistribution rights.

## CI runner pool

Dedicated Linux VMs on servernode1 and servernode3, with optional capacity on servernode4, provide the [GitHub Actions runner pool](docs/operations/github-runners.md). Automatic routing prefers idle node4, then node3 and node1; jobs budgeted above six hours exclude node4, and timing benchmarks stay on node3. Windows and pull-request checks retain GitHub-hosted runners. The runner guide covers candidate branches, routing, isolation, and safely stopping the optional runner before switching servernode4 to Windows.

The ten-year smoke and comparison checks run nightly; the five-world, fifty-year dashboard runs weekly on Sundays. Both background workflows use GitHub-hosted runners, keeping the homelab pool available for development runs.
