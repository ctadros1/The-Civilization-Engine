# Unreal observer

The Windows M2 client runs on Unreal **5.8.3**, MSVC **14.44.35229**
(Visual Studio Build Tools 2022 17.14), Windows SDK **10.0.22621.0**, and the repository's
pinned Rust **1.97.0** MSVC toolchain. Engine binaries are installed at
`D:\Program Files\Epic Games\UE_5.8` on the development PC.

From the repository root:

```powershell
tools\build-unreal.ps1 -Package
tools\run-unreal.ps1          # prefers the packaged executable
tools\run-unreal.ps1 -Editor  # editor in game mode
```

Pass `-Engine <directory>` to use another installation of the pinned engine. The development
PC also has `C:\TCE`, a directory junction to this checkout, to keep compiler and cooking paths
short. It contains the same files, not a second checkout.

The packaged application is `dist\Unreal\Windows\TCE.exe`; it runs without the editor.
Keep the entire `Windows` directory together. The package includes the kernel DLL, content
packs, web panels, and cooked kit. Saves are under the application's `TCE\Saved\Worlds`.
Editor game sessions use `unreal\Saved\Worlds`. Closing normally joins the kernel's threads
and saves a changed world; the two launch modes keep separate save folders.

`tools/test-unreal.ps1` checks the packaged executable end to end, including creating,
saving, loading and closing a world, runtime terrain collision and PCG ground cover.
Each run uses its own disposable save folder under `recordings/m2-checks`.

For a packaged Actions snapshot pass `-ValidateBuildingBatches` to check
wall openings. `-ExpectedCoatedWindows N` checks the final number of
earthen openings with some coating (including partial coats).
`-RequireGrowingWindow` requires a partially covered panel during the run.
For a live Actions run during construction use `-RequireWindowAdvance`
to require the number of finished coats to increase during measurement.
All three options imply batch validation. The M3 fixture also checks the
60 returns around 15 openings and the foundation after a terrain edit.
The recorded area uses the projected rectangular envelopes used for
labor. Rounding the two exposed edges removes a little material within
those envelopes. The renderer does not change the bill of materials.

For the shared broadleaf palette, `-RequireBroadleaf -ValidateFoliage` checks retained
instances, terrain contact and seasonal material bindings. `-BroadleafShare 0` compares
the same woodland candidates with the preceding fir-only palette; `-WoodlandBudget 256`
and `-WoodlandBudget 0` exercise the shared cap and disable path. These are presentation
settings, not simulated species or timber stocks. See the [asset pipeline](../art/vegetation/README.md).

Use `-Scenario Village -DigStage 0 -Zoom 880` with a snapshot that has
active excavation. Use `-DigStage 1` during framing. These focus an
existing site without changing work or time. The probe reads back the
mesh, checks centre heights against displayed ground and compares
openings with installed post transforms. A site must still be in the
requested stage at capture. Add `-WatchDig` to an advancing stage 0
run to follow a builder, check the inspector's selection, read back
both arm chains, and check repeated fingertip contact and release.
During this fixed-socket check the target must stay present after the
first sample and the camera may shift at most 1 cm between samples.
The nearest worked site and sites centred within 13.5 m of the
cached focus use 179 triangles per socket. Farther sockets keep 40
triangles from alternate rays and omit the fragments. Both levels
share one mesh and the hand probe reads the appropriate triangle range. The dug
fraction sets the span. Depth, wetness and post installation scale the
lip and the seven clods on the spoil side. The probe checks exposed
tips and buried edges. Overlapping triangles use their highest surface
for hand contact. This draws a dark centre above the terrain and leaves
the collision surface intact.
Blender's resident validator checks the sampled points against the FBX. The regular B
camera also moves closer when an assigned builder kneels by a hole.
See the [two saves](../demos/m3/README.md#digging-and-setting-posts).

Use `-RequireFramePrefix -RequirePostGrowth` with an advancing Village
that has active post construction. This compares every direct selection
with the full support ordering and checks installed transforms and surfaces.
Replace the first flag with `-FullFrameOrder` to disable the shortcut.
Both check modes pay for sorting. Omit both flags for normal timing.

In an advancing Village, `-ValidateFoliage -RequireCoverReuse` requires
a timed plot change that retained the last PCG plant count. The count in
`TCE_COVER_REUSE` comes from the instances after the wider trees refresh.
Repeat with `-FullFieldRefresh` in place of `-RequireCoverReuse` for
a control that also disables the existing terrain and field shortcuts.

For a wooded Village, use `-ValidateFoliage -RequireWoodlandFloor` to check for
additional plants in hollows and measure enlarged ferns on the actual instances.
`TCE_WOODLAND_FLOOR recovered` counts accepted non-verge plants above the old
probability threshold. Some would have been verge plants, so compare total
instances with `-ValidateFoliage -NoWoodlandFloor` for the net increase.

For gatherable pole samples in a Village, `-ValidateFoliage` checks
both stem pools against the queried stock patches, trails, habitat
and plots. `-RequireLeafyPoles` also needs terrain traces on the
broadleaf pool. Compare `TCE_POLE_HABITAT_OK` across palettes with
`-ExpectedPoleRoots` and the reported eight-digit hexadecimal value.
The order-independent checksum uses root XY rounded to centimetres.

For lived excavation views, add `-ValidateEarthworks` to a saved Village check.
`-ExpectedWorkedEarthworks N` compares a frozen world's count against the independent
`bench_village --earthworks` report. Combining it with `-ValidateTrailCache` checks
worked-soil coverage across the existing three-step camera sequence. These checks
require worked earth near the focus; they do not create excavation sites.

## Controls

The toolbar offers a new valley, pause/resume, clock speeds, following the selected resident,
save, loading the latest compatible save, and quit. The embedded web panels offer the
existing inspectors and world/session controls. Click the world before using shortcuts:

| Key | Action |
| --- | --- |
| N | New 512-cell valley, seed 12, 32-person band |
| Space | Pause/resume |
| 9 / 0 / 1 / 2 / 3 | 0.1x / 0.25x / 1x / 10x / 600x |
| W A S D | Move the camera and leave site inspection |
| R or Inspect | Inspect the nearest building centre within 40 m, or the current entrance. A close view opens a usable roof. Zoom out or press R again to close it. |
| G during inspection | Cycle through buildings currently assigned to the same firm. The prompt disappears when the firm releases its previous site. |
| Mouse wheel | Zoom. At a roofed workshop, roll closer to see hand movements inside. |
| Click a citizen | Open their inspector |
| F | Follow/stop following the selected resident (first resident when none is selected) |
| P | Toggle a close view of the followed or selected resident. Q/E orbit relative to their heading, the wheel changes distance and Tab toggles panels. A blocked view can fall back to ordinary follow. |
| B or Watch builder | Follow the closest person currently building. Press again to cycle by resident ID. If nobody is building, keep the camera where it is. |
| V or Entrance | Face the nearest standing entrance within 40 m of the camera focus from 1.6 m above the terrain. Q/E turn and the wheel adjusts distance. V returns overhead at the doorway. |
| I while at an entrance | Look inside from the threshold. Q/E turn and the wheel tilts. Press I again for the previous exterior approach or V to return overhead. |
| Q / E | Orbit the camera |
| Ctrl+S | Save |
| L | Load the latest compatible save |
| Tab | Show/hide the panels |

[Workshop inspection](../demos/m3/README.md#a-maker-at-work) shows people
at work and fixed tools across the selected firm. This includes its other
site during a move. A worker can start or stop between changes to the
books, so the observer checks elapsed simulation minutes too. It marks
older readings while updating, drops replies for a different request,
world or assignment, and retries on failure. The two-handed stroke follows an unloaded maker.
[Flint in hand](../demos/m3/README.md#flint-in-hand) shows a supplied
worker and describes the packaged contact checks.

Wire 1.119 adds `work_material` and `work_material_kg` on PersonBrief.
These are the first available material of a hand-made tool recipe and
the amount for up to one unit. For hired labour the job comes from the
wage activity. An older kernel omits both fields. Unknown materials,
travel, loads and household-level blocks have no handheld mesh.
Unreal resolves the stable good id in Welcome and shares one instanced
mesh among the nearest detailed residents. Run `-RequireToolstone` with
`-TraceMaker` to verify both the supporting palm and the moving hand.

The shared plugin is in `commons/unreal/EngineBridge`. It negotiates ABI and wire versions,
loads one DLL for the process lifetime, owns copied buffers, drains ordered notifications,
and takes the newest snapshot. Rust alone owns simulation, content, and saves. The observer
reads generated FlatBuffers types. Wire **1.119** includes condition/material IDs, crop growth, woodland habitat,
component-repair progress, wild stocks, solar times and physical actions. Saves remain at schema **219**. Required wire compatibility is
negotiated by the bridge before the client reads a world.
Rust's latest-value snapshot channel and caller-owned copies implement ADR-0005's
replacement for the original literal triple-buffer proposal. Slow drawing can skip a
snapshot; ordered commands, replies and notifications are retained.

Terrain uses separate 64-cell procedural-mesh tiles, CPU detail levels, skirts and
camera-local asynchronous collision. Local earthwork revisions retain unchanged tiles.
The shared height sampler and tile vertices follow kernel cell centres; clamped half-cell
borders extend the mesh and PCG surface to the full map bounds. The Spike check verifies
known heights, actual vertices, edge coverage, edit propagation and collision.
`UKernelTerrainSurface` exposes the same elevation field to PCG's CPU Surface Sampler;
its cosmetic grass excludes water, plots and fields. It creates no simulation resources.
The initial overhead view faces inland near the map edge when needed.
An explicit `-Yaw` or keyboard turn retains the requested bearing. The
camera can steepen and draw closer. Add `-RequireMapCoverage` to the Night,
Woodland or overhead Actions checks to test 64 perimeter rays against the
heightfield at the map boundary. This check excludes the entrance camera.

Water uses the kernel's lake levels, sea level and river reach widths/centrelines.
Near the camera, each wet river section uses the reported stage over
the displayed centre of the bed. The two ends stay level. The fit
covers the 96 m survey around the focus at close zoom. The survey
half-width rises to 360 m at zoom 12000 and 540 m at zoom 24000.
The full correction extends 32 m beyond that square and blends back
to the original heightfield over another 64 m. Refit on a change of
scale, a changed mesh or 32 m of travel. TCE_CHANNEL_VIEW counts
sections farther than 96 m and those that the original heightfield
would place at or below the visible bed. Only positions update. The vertex upload still
covers the entire water mesh on a change. `TCE_CHANNEL_CONTACT_OK`
checks the installed banks, current vectors and centre clearance at
section vertices. It does not test every point between sections.
`source_hidden` counts centres the previous placement would bury.

Nearby bank shading uses a 384 m window with 0.5 m texels. At zoom
12000 and 24000 the window increases to 960 m and 1280 m across.
The mask remains on the same world lattice. Its two-byte pixels take
1.125, 7.03125 and 12.5 MiB respectively before transient copies.
Rasterize directly into the first mip. Configure linear sampling and
clamping before the single resource update. Red records
the union of supplied channel triangles, green the subset at positive
stage. Short reaches without a segment contribute no triangle. Rebuild
on a scale change, after 48 m of travel on either axis or changes to bank geometry
or wet status. The clamped distance gradient reaches four metres outside
the channel. The rim blends back to the existing river-cell material.
Spike checks overlapping wet and dry triangles, falloff across block
boundaries, and the active binding. Measured views verify the binding,
channel samples and wet subset. Woodland also requires a wet channel.

Four bands of wind waves vary in direction and curvature to break up long
parallel reflections. Each completes a whole number of cycles during the
material's 256-second loop. Current detail uses two overlapping samples
of the downstream flow. These surface normals do not displace the banks.
Wire 1.116 also supplies today's channel current from the existing boating hydraulics.
The water mesh carries downstream metres/second in UV1; the material advects bounded
surface-normal detail without altering geometry, collision or transport. Unknown current,
lakes and sea receive zero channel flow. Pixel-normal-offset refraction is explicitly
enabled at strength 1.06; this is an optical presentation control, not an index of refraction.
Use `tools/capture-unreal-demo.ps1 -Scene Water -Rate 1 -CaptureSeconds 20` for a live
river recording, optionally adding `-Snapshot <absolute save>`. For the old appearance
comparison add `-WindOnlyWater -WaterRefraction 1`. Original math requires no new asset.
Use `-Scenario Crops -RequireHarvest -Snapshot <save> -ValidateFoliage`
to resume a verified copy with a partially reaped field. With no save,
`-CropDays` and `-CropHour` choose when to start observing seed 12.
The check requires a ripe field, another revision with more cut roots,
and complete standing and cut coverage at that field. A world without
active harvest at that time fails the probe. Use `-FreezeSnapshot`
separately for static stage checks. Use `-RequireHarvestReuse` to require
an incremental change before the screenshot. `-HarvestRate 10` observes
Detailed work with a longer capture, and the default 60 uses Accelerated.
Compare with `-RequireHarvest -FullFieldRefresh` for a full rebuild.
In `TCE_HARVEST`, standing and cut cover the focus field, moved counts
all local transfers (-1 for rebuilding), and crop and surface times
measure game-thread update work separately.

To inspect an individual farmer, pass `-Scenario Actions -LiveSnapshot`,
`-Snapshot <save>`, `-FocusPerson <id>`, `-ExpectedAction farming`,
`-LiveRate 0.25 -Zoom 600 -RequireFarmReach`. The probe checks both
articulated arms throughout the reported farming action. It rejects
disconnected joints, loss of the selected worker, insufficient motion
and large steps. Measurements are normalized to adult size. Use
`-ExpectedFarmOperation` and `-ExpectedWorkField` with the matching
`m3_actions_world --farm-cycle` receipt. Preparation and tending check
both hands against the local soil surface during contact and release.
`-RequireSharedPlot` checks spacing and a second person on this plot.
`-RequireHomeThreshing` checks that the selected thresher stays at home.

Wire 1.118 identifies individual field work. A worker at a shared plot
centre gets a stable working position in a two-metre strip with room to
reach. Up to 48 positions fit around the centre if the plot permits.
Workers outside that allocation keep their reported position. Threshing
can use household floor space while retaining the grain's source field.
The kernel still owns all movement and task selection. Household blocks
and older frames retain the generic farming motion. Specific tools and
individual plants remain unknown.

For a live arrival use `-RequireFieldArrival` with the expected field,
a selected farmer and playback at or below 1×. The test follows another
resident on the same plot through approach, turn and lowering. It reads
the rendered hips, feet and limb segments, checks the moving worker
against neighbours, and rejects a missing or incomplete arrival.

The observer starts this motion only after a nearby walker finishes a
trip at the plot centre and the kernel reports individual field work.
The camera and rig follow the same short path, using the doorway rig's
foot placement and the bounded work clock. A position with a clear
approach takes priority. Where no straight path clears the reserved
positions, the observer keeps the static placement fallback. Saves,
long jumps and fast playback do not invent a trip.

Field surfaces follow the ground. Terrain shadow casting is disabled to avoid non-Nanite
VSM page overflow; the kit uses Nanite, Lumen and VSM. Ground shading uses shared CC0 scanned surfaces selected by reported habitat and slope;
runtime virtual textures are not needed by this kit. Current M3 evidence and unfinished
work are tracked in [the living-structures record](../demos/m3/README.md).

The closest 128 residents can use the detailed head. Each instance
carries a stable hair tint, a greying blend from the reported age and
a lid colour switch for sleep. These inputs follow the resident when
the instance order changes. The neck joins the animated tunic and skull.
Use `-Scenario Actions -RequirePortraitMix` on a view containing both
awake and sleeping residents, including at least one greying resident.
The probe checks owner, size, material inputs and both ends of the neck.

Citizens have instanced bodies, heads, limbs and actual carried-load bundles. Shared timed
paths drive their position; paused and Accelerated clocks do not extrapolate. The
[Blender kit](../art/vernacular/README.md) is authored offline and imported by
`Tools/build_assets.py`. Exact kernel parts supply dimensions, orientation and stages.
Pieces appear as labor progresses, with partial thatch and temporary working platforms.
Earthen walls and gables share one dynamic `/Game/Terrain/DaubMaterial`.
Each instance carries the group's displayed loss and the plot foundation
in centimetres. The shader projects fine [earth grain](../art/terrain/README.md)
in the plane of the face. It shades contact once at the base of the whole
structure, including when the work reaches a window or another storey.
Windward darkening estimates exposure from regional weather. Shelter from
neighbours, indoors and overhangs remains unresolved. The shading cannot
change damage, consume resources or advance a stage.

When a round roof has an installed sector, the platform follows its
advancing radial cut. Two boards run tangent to the eave. If their ends
would obstruct the entry, the platform turns around the eave until
there is 65 cm clear on each side of the door axis. The wall placement
rule still applies before the first sector. The packaged check
`-RequireRoundAccess` needs a save with at least one diverted bay.
It reads back board and wedge instances. The `low` count marks a
vertical gap under 91 cm. Round roof work has no board pose yet.

Within a partial frame, structural roles and member bases determine the display order:
supports/floor frames, roof ties/plates, trusses, purlins, rafters and finally the ridge.
Only this active stage is sorted; its work fraction, piece count and completed geometry
stay unchanged. This improves coarse-stage presentation, not per-member work or physics.
Hearth light requires a built hearth and household fuel. UMG owns the native toolbar and
embedded web panels. Panel locate events move the native camera; picking a person opens
their existing inspector. Motion blur is disabled to keep a moving follow view readable.

The inspector acknowledges its existing state API on startup. If the
visible panel has not acknowledged startup after seven seconds, Unreal
loads the local session URL once more. A second timeout reports an error.
After acknowledgement the panel handles its own connection. Use
`-BlankPanelStart` alongside `-WatchDig` to start at about:blank and
exercise recovery. The test requires exactly one retry, a live panel
connection and a real selection matching the active worker.

## Reproduce the acceptance checks

```powershell
tools\test-unreal.ps1                 # create, draw, save, load, close
tools\test-unreal.ps1 -Scenario Spike # kernel-produced cut/fill raster replay
tools\test-unreal.ps1 -Scenario Night # running night village at 2560Ã—1440
tools\capture-unreal-demo.ps1        # needs FFmpeg; captures and titles the video
```

The spike produces baseline and edited raster responses through the real kernel, with
four cut/fill cells. The packaged client replays twenty alternating responses through its
normal frame decoder and terrain reader. It checks changed-tile count, the displayed
height, the PCG elevation, actual collision traces, and grass transforms over the edited
patch, then restores the original surface. It fails above a 16.667 ms p99 frame or patch
reader budget. This is a renderer diagnostic; it does not pretend that a household dug
the fixture, and never saves the altered presentation as kernel state.

`-TCEDemo` creates seed 12, 512 cells at 8 m (16.78 kmÂ²), and 32 founders; it advances
naturally for 90 days to 21:00 and follows a resident. `-TCEDemoRun` resumes at 1Ã—;
`-TCEDemoExit` closes after capture/save. `-TCEDemoDays`, `-TCEDemoHour`,
`-TCEDemoOverview` and `-TCEDemoImage` support construction/daytime captures.
`-TCEDemoFrames=<folder>` records native JPEG frames for the video. Recording readbacks
are deliberately measured separately from the performance gate.
`-TCEDemoRate=<0.1..600>` changes the normal run rate; `-TCEDemoCaptureSeconds=<5..180>`
extends the capture window (default 10 seconds after five seconds of warmup). The capture
tool exposes these as `-Rate` and `-CaptureSeconds`. Supply `-FFmpeg <path>` when the encoder
is not on PATH. `-Scene Lighting -Rate 10 -CaptureSeconds 110 -AtmosphericLighting` records
an experimental full solar cycle into an isolated ignored directory. Rates above 10× use
the kernel's whole-day accelerated mode, which cannot show continuous sun motion.

The first kit and crowd v0 target the M1 village. Later building styles, skeletal close-ups,
full environmental effects and simulated interiors remain later work. Calendar dormancy, kernel snow-line shading and growth/reaping presentation are the first environmental additions. Worlds above one million
raster samples use a downsampled overview, rather than promising full-resolution terrain
across every offered world size. Village measurements do not establish city-scale performance.

## Crowd rendering and frame profiling

Unreal omits the nine moving resident and carried-goods instance pools
from mesh distance-field lighting. Static geometry is unchanged. Detailed
residents still cast direct shadows. Use `-TCECrowdDistanceFields` in the
executable or `-CrowdDistanceFields` in the packaged test to compare indirect
lighting or profile the previous behaviour.

For an Actions, Village, Night, Woodland or Winter run, pass `-ProfileFrames`
to `tools/test-unreal.ps1`. This requests Unreal's CSV profiler after the
five-second warmup. The test checks the frame count and prints mean and
p99 values for selected columns. Inspect `TCEFrames.csv` in that run's
evidence directory. The profiler collects wait counters, costs time and
may show its own overlay. Repeat without it for normal frame times.
Unreal appends late counters and a second header. An absent building
scope means the measured frames saw no assembly work. Do not add
child timings like `TCECrowd` to the inclusive `TCEObserver` time.

## Sky lighting and the experimental comparison

The default uses fixed exposure and a cubemap for ambient light. The sun
scatters through civil twilight. At low elevations, the sky receives extra
luminance independently of the ground. The existing fixed blue fill scatters
without drawing a second disc. Daily precipitation up to 12 mm progressively
increases Mie scattering and softens the direct light. This is a haze
approximation. The clock does not say when rain falls during the day.

`-TCEAtmosphericLighting`
(or `tools/test-unreal.ps1 -Scenario Woodland -AtmosphericLighting`) enables a comparison:
120,000-lux sunlight above the horizon, 128-pixel time-sliced real-time sky capture,
the existing 0.15-lux fixed moon as the second atmosphere light, and histogram exposure
bounded to EV100 -4..15.5. The daylight scale follows Epic's
[sky-atmosphere guidance](https://dev.epicgames.com/documentation/en-us/unreal-engine/sky-atmosphere-component-in-unreal-engine).
The renderer uses the native sky-atmosphere actor, with registration/render-state receipts.

The project enables extended luminance units and cached-lighting pre-exposure EV 8, matching
the installed UE 5.8 safe range of roughly -4..16. The first comparison exposed clipping at
the engine default; increasing the cache range removes the visible warning. No warning was
suppressed. The default fixed exposure still resolves to the same luminance through the
engine's unit conversion. Its saved-village and lifecycle checks pass.

Day/night/winter comparisons and 110-second 10× solar-cycle recordings run, but this is
not accepted as the default: hard contrast and bright low-sun canopies remain. Exposure
adaptation now follows the reported playback rate, bounded to 20 stops/second, while
paused views and ordinary playback retain the original 3-up/2-down rates. This reduces
the recorded dusk blackout and dawn whiteout without changing the EV range or sunlight.
The initial night floor of -2 EV was too dark; -4 improves readability. Seasonal solar
position now follows the kernel's latitude, declination and daylight interval; the fixed
moon remains an approximation. Cloud attenuation and precipitation rendering remain absent.
See `demos/m3/README.md` for receipts and captures.

For matched lighting recordings, `tools/capture-unreal-demo.ps1 -Scene Lighting
-Snapshot <absolute save> -AtmosphericLighting -Rate 10 -CaptureSeconds 110` verifies
and copies the save into an isolated capture directory, then advances that copy. It
rejects failed loads and recordings whose kernel clock never advances. Original saves
are untouched. Video capture timings include screenshot/readback overhead.

The shared [terrain material](../art/terrain/README.md) now receives regional soil water,
daily precipitation and mean temperature from the kernel. Native demo and terrain probes
verify all terrain tiles bind those values. Snow takes precedence; this material response
does not create local water state or infer a field's moisture. `test-unreal.ps1 -Scenario
Village -Snapshot <save> -FreezeSnapshot` supports exact saved-minute comparisons.
Grass and forest scans now blend three stable translated patches across color, normal
and roughness, retaining physical scale and these weather inputs. `-RegularGroundTiling`
selects a one-sample comparison in `test-unreal.ps1`. Rock, riverbed and field/trail soil
keep their existing projections. This adds shader work, not geometry or ecology; see
the [matched measurements](../demos/m3/README.md#less-repetitive-organic-ground).

Fresh/dry grass now blends with those soil-water/temperature inputs and calendar
dormancy, sharing the cosmetic ground-cover patch field. `-DryGroundOnly` selects
the prior dry surface for a same-package comparison. The new 1.4 m CC0 procedural
material is documented in the terrain guide; it adds no biomass or geometry.
[Seasonal checks and timings](../demos/m3/README.md#fresh-and-dry-ground).

## M3 procedural presentation in progress

The frame roof stage fills the emitted panels in order by sloping area.
An unfinished pitched straw panel uses up to six equal-depth courses.
Each lower course leads the next by at most 38 cm or 14.5% of panel
width, whichever is smaller. Clipping each length to the bay and solving
for the common offset preserves the covered area. The lower edge sets
the staging target, subject to doorway clearance. The upper edge alone
meets the ridge. The course index in custom float 5 restores the full
slope coordinates for the 54 cm scan. Zero selects an unsplit surface.
Only the eave has an irregular edge. Upper rows share a straight
12-triangle mesh. Completed mats use one instance each. Tiles keep their straight edge,
round roofs keep their wedges and failed groups retain their debris.

Opposite strips in a bay share a fold only along the part of the ridge
where both are in place. The observer intersects the pitched upper
edges in centimetres, fits a folded section to the thickness and pitch
and uses the more worn of the two panels. It leaves tile, missing and
fallen surfaces alone. The fold belongs to the same roof cutaway.
Use `-CheckThatchBuilding 76 -ExpectedFolds 1` on the workshop's
36.32% snapshot. Add `-RequireFoldAdvance` with `-RequireRoofAdvance`
during work on the returning slope to check that both length and area
increase. M3 also checks eight bays across three frame designs
through cutaway, failure and repair.

For a [workshop replay](../demos/m3/README.md#covering-a-workshop), add
`-RequirePartialRoof 76` to Actions. This enables batch checks and tests
the rendered area against the kernel fraction. With `-LiveSnapshot`,
`-LiveRate 45 -RequireRoofAdvance` also requires increasing coverage and
an unchanged total area throughout the measured partial stage. Add
`-RequireThatchCourses` for pitched straw. This checks the installed
course order, endpoints and paid area and, in the advance test, looks
for an increasing length and area on the same part. See the [live
checks](../demos/m3/README.md#laying-thatch-up-the-slope).

For an adult coating a frame wall, use `-Scenario Actions -WatchBuilder Active`
with `-RequireWallContact <building id>` on an occupied partial coat. Add
`-LiveSnapshot -RequireWallStroke` to check a moving pass. The probe reads
the uploaded wall, arms and hands. It checks joint continuity, the brace,
upward travel on the face, release and clearance from the edges of the
strip. The kernel identifies a site and a stage. Unreal picks the widest
continuous flat at the rising edge, fits a stance to the terrain and
keeps the existing post fallback if it cannot reach. Only a worker
already within 10 cm of the kernel site center qualifies.

The close orbit follows the height of the wall pass. With
`-LiveRate 3` or `-LiveRate 6` the calendar speeds up while construction
gestures keep a human pace. Each frame uses at most 50 ms of real time
and at most 1.6 minutes of gesture phase per second. Pausing holds
the phase. The wall probe counts a return each time the moving palm
comes back within 1 mm of the surface after clearing it by over 6 cm.
See [the measured replays](../demos/m3/README.md#watching-a-builder-at-speed).

During close follow (zoom up to 1800), a local change of pose or work
framing eases the camera for 0.42 to 1.1 seconds. A second step starts at
the current view. The outgoing roof stays open temporarily so the camera
can clear the rafters, even while the floor cutaway follows the resident.
A new selection, manual orbit or zoom interrupts the move. Jumps over
20 m cut straight to the new location. The camera cannot establish a
walking route. Only eligible trips below get doorway interpolation.

In Actions and Village captures, `-FocusPerson <id>` tracks that
resident even after a change of activity. Supplying both `-FocusX` and
`-FocusY` fixes the view at those coordinates while keeping the
selected inspector. Omit the person for the usual overview.

For an uninterrupted pass spanning a building update, add
`-RequireContinuousWall` to `-RequireWallStroke`. This requires a
matched revision, no expired waits and no missing contact sample
after the first press. Do not use it across a change of job.
Unreal keeps the last coherent snapshot during a building query,
then presents the latest snapshot when the geometry arrives. If
the wait reaches 100 ms on a tick, it proceeds with the existing
revision checks. A new world clears the wait. Building replies are complete,
ordered world views. In each poll batch the observer retains the last
verified building reply for the active epoch and assembles it once. Other
messages keep their individual handling. TCE_SITE_REPLIES counts replaced
replies and distinguishes elapsed waits from overtaken snapshots. In a
demo TCE_SITE_TIMEOUT reports whether playback had started.

The normal camera uses local exposure for close daylight views. Shadow
contrast fades from 0.64 at zoom 600 to 1 at 1800. The effect fades
out as the vertical sun component drops from 0.12 to 0.015. Entrance
and experimental sky modes retain their own exposure settings. The
packaged test compares the setting with the measured light direction.
Use [the recorded yard replay](../demos/m3/README.md#low-sun-in-the-repair-yard)
with `-RequireYardShade` to check the actual rendered shadows.
This selects a fixed patch on frame 10 of the 1440p replay and
checks both mean brightness and the fraction below 16/255.

Use `-RequireKneeling` with the wall contact check for a low strip.
A kneeling pass needs a stroke centre at least 21 cm and below 55 cm
above the worker's ground. The observer checks support beneath both
knees and toes and leaves room to lift the fingers. The probe measures
the actual limb endpoints, foot angle, hip height and torso lean.
Leave yaw unspecified to let Watch Builder face the installed strip.
See [the early wall replay](../demos/m3/README.md#kneeling-at-a-low-wall).

For a [builder at the eave](../demos/m3/README.md#working-at-the-eave),
use the day-one or day-four save with `-WatchBuilder Active`,
`-RequirePartialRoof 76` and `-RequireRoofContact`. The Actions probe
checks the selected resident's individual target, retained hand transform,
both feet on the same board and the terrain below it. Omit `-Yaw` to
check the initial view from outside the roof. The distinct-post test
uses `-ExpectedBuilderSite` and `-ExpectedCrew` separately.

For a moving check use `-LiveSnapshot -RequireRoofStroke` with those
workshop options at normal speed. One palm holds the eave while the
other moves toward the wider side of the installed covering. A narrow
strip, a thin tile or a low edge permits only the fixed brace. The
probe samples actual arm and palm instances relative to the panel.
It checks arm lengths, joint continuity, palm orientation, containment,
press and release, travel and the largest step between frames.
The exact motion is an estimate. The kernel supplies the job, target
and installed area. It reports no individual tool in the brief.

For a [round roof](../demos/m3/README.md#working-around-a-curved-eave)
use `-Scenario Actions -LiveSnapshot -WatchBuilder Active` and
`-RequireRoundStroke` with the resident's building ID. The check ties
the contact to a specific plank, samples both arms and legs, and
measures the palms against the fitted edge of the last installed
sector. The importer checks its nine vertices against the observer's
contact profile. Keep `ThatchEave.h` and the import check in sync
with the first ring in `art/vernacular/build_kit.py`. To verify that
a resident at a roof site stays off the boards use
`-ExpectUnbracedSite` with the site ID instead.

For [repairs on an intact round covering](../demos/m3/README.md#repairing-an-occupied-home)
the same check follows the plank back to its repair group. The mesh
repeats its bundle offsets every eight chords. Choose the matching
bearing nearest the back of the house and reuse the construction
stance. A complete covering supports [two adults on the same plank](../demos/m3/README.md#sharing-a-repair-platform).
Each keeps their side through a change of crew. The second worker
braces with the opposite palm. Sample the actual negative arc to
preserve the uneven reed ends on that side. Partial sectors retain
a single stance. The kernel locates work at the building and does
not locate individual leaks or climbs.

On a complete rim under repair, [other helpers](../demos/m3/README.md#at-the-edge-of-the-thatch)
can work from the ground. Try the previous bearing first, then
step out along matching seams every eight chords in both directions.
Reject door and board clearance conflicts, helpers less than 95 cm
apart at one building, uneven footing and unreachable edges.
Scale the curved contact solve to the person's stature. Resample
the ground under both feet when drawing the pose.
Use `-RequireGroundRepair <building> -FocusPerson <id>` in live
Actions to check the installed roof, ground position, limb lengths,
press, release and sole contact over time.

For live Actions, `-TraceRepairPair <building>` checks both strokes.
`-RequireRepairDeparture` requires at least 30 more samples of the
second worker after the first leaves. `-AdvanceBeforeActions <minutes>`
requests a detailed kernel advance of up to one day before starting
the live check. The script verifies both start and end times.

For [the walk back to a meal](../demos/m3/README.md#home-from-the-roof),
use `-RequireReturnHome -FocusPerson <id>` with live Actions at 1× or
slower. `-CaptureSeconds` extends the default five seconds of recorded
frames. Include time both on the plank and at the meal. The check reads
the rendered torso and foot transforms, both boards, ground, doorway,
roof visibility and final position. It requires a real activity change.
For [a ground helper leaving the eave](../demos/m3/README.md#from-the-yard-to-the-hearth),
use `-RequireGroundReturn <building> -FocusPerson <id>` in place of
`-RequireReturnHome`. The probe checks both hands and both feet
at the repair, the signed position around the roof and the same
building at the meal. A plank departure fails this check.

Both routes use the last fitted press to release the hands before
the pivot. The ground walk takes the shorter arc and fits each
step to the rendered terrain. The platform walk still steps down
over the boards. At close range the projecting eave clears the
view on the last step toward the door. Room entry still depends
on crossing the wall polygon. The probe reads actual wrist and
roof transforms through both transitions. A new trip or activity
takes priority over the local walk.

At close range the camera turns with the route towards the door.
The local arc can bend inward around standing stems. At departure,
the observer samples the planned orbit against neighbouring building
footprints and visible tree instances. A forward and backward pass
limits changes in horizontal reach to anticipate an obstruction.
A manual orbit or zoom during the walk releases this framing.

Use [Dara's replay](../demos/m3/README.md#past-the-sapling) with
`-RequireReturnClearance` in addition to `-RequireReturnHome`.
It requires a real detour, at least 30 exterior samples and an
uncorrected sightline that crosses both a neighbouring footprint
and a stem during the walk. The actual view must clear both, with
a maximum eye step of 100 cm and hip clearance of at least 35 cm
from stems. Crown overlap is reported separately. These are
horizontal proxies, so check actual captures for leaf clipping.
The route is local to uninterrupted observation. Seeking, loading or
a new activity discards it. There is no new trip or save data.

Close views use two hand meshes and two tapered limb profiles. Hands
use a grip material with the original skin colours. The detail limit and distant silhouettes
are unchanged. Gesture phase advances between integer clock readings.
Paths still use the shared clock estimate. Paused and accelerated
snapshots, new worlds and large clock jumps reset the gesture phase.

The renderer now assembles rectangular roofs, gables, raised floors, decks, ladders,
window openings and masonry surfaces from the existing saved grammar expansion.
It does not select complete building models. Households still choose designs through
`civ-agents::build`; needs, labour, learned techniques, shared tastes and structural
caution constrain those choices. This change adds no new invention or building decision system.

Each part names its existing condition group. Wear changes the instance material;
a failed group produces stable flattened debris, and repair restores the grammar transform.
This is a presentation of kernel damage, not a physical fracture simulation. Ground work
and fittings without a modeled group do not acquire invented component health.

Crop growth comes from the kernel's sowing date and crop duration, separately from
weeding/reaping work. Clearing follows preparation progress. Soil and stalks are
camera-local and separately capped at 20,000 instances. Calendar dormancy is a visual
approximation; the kernel snow line supplies the snow mask. No resource stock is created
by ground cover.

The assembly diagnostic is `tools/test-unreal.ps1 -Scenario M3`. It uses explicitly
placed kernel designs to test intact, damaged and repaired assembly; it is not evidence
of natural adoption of every building program. Lived captures use `-TCEDemoFields`,
`-TCEDemoDays`, `-TCEDemoHour`, `-TCESeed` and `-TCEBand`.

### Optional private surfaces

After the extraction handoff is present in `dist/local-assets/incoming`, run:

```powershell
tools/build-unreal.ps1 -Package -LocalAssets
tools/run-unreal.ps1 -LocalAssets
tools/test-unreal.ps1 -Scenario M3 -LocalAssets
```

The importer verifies the incoming manifest's converted-file SHA-256 before importing
three BeamNG timber/stone/brick color maps. World-position projection lets differently
sized structural parts share the materials; per-instance wear remains active. Normal,
roughness and other packed source maps are not guessed. The shared kit remains the fallback.
Private assets live only in ignored `unreal/Content/LocalAssets`; the private package
cooks that directory explicitly. The import report is `dist/local-assets/unreal-import.json`.
Do not distribute that package or commit its extracted content. The shared-kit build does not request
the optional cook directory. Each packaging run uses a fresh staging directory under `dist/staging`
to avoid deleting an old OneDrive-locked staging tree; `-StageDirectory` can override it.
Archiving also uses a fresh directory so stale IoStore containers cannot shadow the new
package. Publishing preserves the previous package as `dist/Unreal/previous-<id>` and
copies its saved worlds forward; it refuses to replace a running package.

For an isolated test build on a drive with more space, add `-StageOnly`
to `-Package` and supply a fresh absolute `-StageDirectory`. The cooked
game stays in its Windows subdirectory. This skips archiving and replacement
of the normal launcher build. Pass that Windows directory to
`test-unreal.ps1 -PackageDirectory`. An optional absolute `-EvidenceRoot`
keeps the test's unique run directory, saves and screenshots on that drive.
See the [replay commands](../demos/m3/README.md#waking-up-in-place).

The build also refreshes loose content and web files explicitly. Timestamp-only copies
previously paired an old HTML entry point with new JavaScript bundles, leaving the embedded
panels disconnected. The Night check now requires an open panel connection; all packaged
checks reject missing kit assets, shader failures and panel script errors.

### Shared terrain and larger-settlement checks

PCG samples roots at a small extent to avoid aligning the tufts in rows.
Full transformed mesh bounds and wind clearance still govern exclusions.
Short grass can occupy a gap at a worked margin where an uncut patch
would overlap a plot or a trail. The 1.2 m root setback and 12 cm wind
allowance still apply. `-RequireFittedGrass` requires both verge recovery
and at least one such fit. The diagnostic reconstructs the uncut bounds
from the actual instance transforms and compares its count with placement.
`-NoVerge` also disables these additional fits.
Accepted grass and ferns leave a soft, rotated footprint on a world-aligned
25 cm grid. The red channel holds the footprints, including a soft 68 cm
extension around grass. The seasonal scan shows most strongly where those
footprints meet a worked margin. Green records distance to
the nearest building plot, cleared portion of a field or earthwork, up to
4.8 m. The default 80 m radius uses a 704 × 704 RG8 texture (991,232 bytes)
and a CPU copy. A circular fade hides the rim. The material also varies
scanned surfaces beyond that radius. Physical blades fade over 25–65 m.
The ground material also uses the footprint to light the shape of
the tuft as its blades fade. The slope comes from screen derivatives
of the footprint and small variations anchored in metres. Only the
lighting changes. The contribution fades with distance and pixel size.
Worked soil, rock, river cells, plot interiors and snow suppress it.
Use `-NoCoverMask` to turn off local cover shading while retaining
the tapered instances. A zero grass budget disables both the plants and
the local mask. Use `-RequireCoverMargin` for a view that contains worked
land. It enables `-ValidateFoliage`, checks the local index against every
plot and requires both a sampled margin and shortened plants. Full scans
add diagnostic overhead. Omit those flags when measuring rebuild times.

The normal build imports [CC0 scanned terrain surfaces](../art/terrain/README.md) into
`/Game/Terrain`. Saved woodland coverage supplies material weights; slope comes from the
kernel heightfield. Texture detail and normals fade toward measured average colors at
distance to limit repetition, with broad cosmetic variation. Snow still follows the
kernel snow line; no displacement alters collision. Daylight exposure is reduced by up
to one stop relative to the initial rig, while night retains the original exposure.
This is calibrated presentation, not a physically calibrated astronomical lighting model.

`tools/test-unreal.ps1 -Scenario Village -Snapshot <file>` verifies and loads a copy of a
lived kernel save and reports frame, CPU and GPU times and resident memory.
An advancing Village test requests detailed speed before crossing midnight,
checks the start at 13:00 the next day, then verifies the clock advanced again.
This matters when a saved Max clock would otherwise publish at midnight.
Use `-FreezeSnapshot` to stay at the original minute. Add `-Require1440p` to
request an unclamped window and fail if the PNG header differs from 2560×1440.
The recorded size measures output pixels, independent of internal render scale.
It requires at least 200 actual people and an agent-built structure. `-Zoom 3000` captures
a closer view; the default is 18000 cm. `-Scenario Winter` lives seed 7 for 300 days and
requires kernel snow/dormancy plus a connected inspector. Demo checks archive a fresh
screenshot with each run's log; screenshots and raw logs remain ignored test output.

### Crop morphology checks

Crop age selects separate seedling, leafy and headed patches, with cut stems following
actual reaping progress. Their roots share a layout and their combined budget remains 20,000.
In headed grain the observer sends up to six nearby torsos and the nearest
available pairs of wrists to eight shared material parameters. The followed
resident has priority. Contact fades from 14 to 24 metres and leaves the
roots fixed. Stubble uses the unmodified base material. Rebuild CropMaterial
with `build_assets.py` after editing `crop_wind.hlsl`. Use Actions with
`-FocusPerson` and `-RequireCropParting` to check the live material values
or `-NoCropParting` for a matched control.
The four-stage [original kit](../art/vernacular/README.md) uses vertex shading and Nanite area
preservation. The visual thresholds do not alter crop growth, yield or agent work.
[Fallow plots](../demos/m3/README.md#resting-ground) use the existing
world-space ground samples for shallow relief, soil-water contrast
and an irregular transition inside the worked perimeter. Rebuild
`FieldSoil` with `import_terrain.py` after editing `field_soil.hlsl`.
The frozen `-RequireFallowRelief` test checks stage, fitted area,
empty crop pools and rendered contrast in a fixed field interior.

The soil mesh carries water and stage on UV0, growth and water supply on UV1,
and distance in metres from the standing crop boundary on UV2. After editing
`ground_patches.hlsl` or `ground_snow.hlsl`, rebuild both Ground and FieldSoil via `import_terrain.py`.

The shared snow pass uses world metres, screen-filtered normals, the reported
snow line in centimetres and valley-floor water equivalent in millimetres.
The last input influences the finish even when the valley floor is bare and
only uplands have snow. No local accumulation or displacement is inferred.
`TCE_SNOW_SURFACE_OK` compares the two installed materials with the clock.
See the [matched snow and summer captures](../demos/m3/README.md#snow-across-worked-ground).

`tools/test-unreal.ps1 -Scenario Crops -CropDays 50 -ExpectedCropStage seedlings -Zoom 2500`
lives seed 12, finds an actual field in that stage, and requires a fresh capture, connected
inspector and nonzero instances within budget. The recorded runs use 100/leafy, 140/headed
and 165/stubble as well. These are live simulations, so field availability can vary;
the harness fails if no matching field exists. Failed runs retain their logs too.

Each planting patch uses twelve custom floats. The first four give
ripeness tint, centre height in cm, water supply and height scale.
The next eight give signed centimetres of soil relief in mesh space
on a 3 × 3 grid in row order, skipping the centre. The base transform
follows the slope. The vertex shader interpolates the remaining
height differences up to ±18 cm and fades the correction between
35 and 50 m. Stubble uses the same relief with zero wind. Changes to
the stand colour function in `crop_canopy.hlsl` should also be applied
to the distant canopy in `field_soil.hlsl`. The distant material also
uses the amount of standing cover to blend from wet soil to a rougher
leaf surface. The lighting normal uses screen derivatives of a height
signal in world centimetres. Compute derivatives before the cut mask
to avoid a false ridge there. Filter the small clumps by pixel footprint.

For a repeatable image check use `tools/check-field-lighting.py` with
the two raw packaged evidence directories described in the
[summer field replay](../demos/m3/README.md#light-on-standing-grain).
It needs NumPy and ffmpeg. The saved field, time and camera are specific
to the test. The material itself works from the current plot state.

`-Scenario Crops` checks the actual instance transforms at nine sites
per patch against the displayed terrain plus the 2 cm soil lift. It
also checks the full-strength near correction at 25 sites per patch
using the uploaded instance values. This is a CPU estimate of vertex
motion. Compare the packaged images for material behaviour and seams.

### Imported ground cover

The [shared vegetation kit](../art/vegetation/README.md) now includes CC0 grass, with
kernel wind, calendar dormancy and snow-line shading. Stable PCG placement excludes
water, steep slopes and cleared plots. A single instance pool replaces cone grass.
`tce.GrassRadius` (default 80 m), `tce.GrassDensity` (0.75/m²), and
`tce.GrassMaxInstances` (20,000, zero disables) bound candidates and instances. Changes
apply on the next rebuild. Foliage is still cosmetic; the kernel owns habitat and stocks.

`tools/test-unreal.ps1 -Scenario GroundCover -Zoom 600` lives a 100-day seed-12 world,
checks the budget and inspector, and captures a close view. Village accepts `-GrassBudget
1024` or `0` for reduced/disabled checks. Spike verifies camera-stable transforms and
grounding through terrain edits. `tools/capture-unreal-demo.ps1 -Scene GroundCover
-FFmpeg <path>` records a titled 1080p clip under `demos/m3/`; capture timing is not a
performance benchmark. See the M3 record for results and limits.

### Natural maintenance

Wire 1.110 supplies the existing repair's component group, paid work fraction and renewed
share. The renderer lightens wear on that group as work advances and shows one temporary
work platform. A standing cone uses seven poles and two boards fitted to the
eave and ground. Other repairs use three shared instances. The platform has no
separate functional structure or simulation stock. Failed members remain debris until the
kernel restores them. No repair decisions, costs or construction knowledge move into Unreal.

From `kernel/`, run `cargo run --locked --profile dll -p civ-sim --example m3_upkeep_world
--target-dir ../unreal/Intermediate/Kernel -- C:/TCE/recordings/upkeep 2 1825`. It lives a
32-person founding band, watches a naturally weathered roof, records before/during/after
saves and work receipts, and resumes from an exact mid-repair save/load. It fails explicitly
if the population leaves/dies or no cycle is observed. No damage, materials or designs are
injected. Seed 7 also completes a cycle; seed 12 leaves the valley before one.

`tools/test-unreal.ps1 -Scenario Upkeep -UpkeepEvidence C:/TCE/recordings/upkeep -RepairPhase
during -Yaw 180` loads a copy of the captured state, verifies rendered work against the
receipt, and keeps the exact saved minute. Repeat with `before` and `after`. These captures
are paused real snapshots. `-RepairPhase resumed` instead loads the mid-repair save, runs
the kernel inside Unreal to the after receipt's minute, and checks that the target component
was newly repaired and has no active repair. `-Zoom` and `-Yaw` change the inspection view
when nearby trees obscure it; assets are not removed for capture.

Shared roofs now use the [CC0 thatch surface and closed kit](../art/vernacular/README.md#scanned-roof-surfaces-and-cladding-fit).
On round roofs the fibre repeat count decreases toward the peak. The
last layer of straw folds over the junction of the rafters when the
covering stage finishes. A shared mesh follows the fitted roof pitch.
The fifth surface float identifies cones and wedges (1), the round
crown (2) and the folded seam (3). Pitched panels store negative
thickness in scan repeats here so their cut edges use physical UVs. `-ValidateBuildingBatches` reports
`TCE_CONES_OK` with distinct radius/rise pairs, saved pitches and post
heights, and compares retained transforms with the kernel geometry.
For wedges it checks that the angular offset cancels the instance yaw.
The M3 fixture exercises cutaway, collapse and restoration of the crown.
The thatch material reuses the ground shader's world-space noise at
29 and 93 cm to break up the cut ends of the straw. Fine variation
fades with pixel footprint. The same patches modulate snow retention
on upward slopes within the kernel's snow band. This estimates how
the surface looks and adds no load or persistent snow to the roof.
`tools/build-unreal.ps1` checks/imports the three maps after the kit. Full and partially
constructed roofs share fitted dimensions and compatible normals/UVs. Upkeep also verifies
that the rendered rafter bounds remain inside the covering. The six-design `M3` assembly
diagnostic uses an explicitly labelled daylight override (`-TCEM3Daylight`) to expose
materials on its frozen fixture; ordinary simulation and lived captures never use it.

Frame grammar version 4 divides new roof coverings and ground floors into bay-sized
parts, using the same pooled meshes. Saved versions 1–3 retain their previous geometry.
Thatch U phase continues across bay joins at the source scale; the M3 diagnostic expects
16 panels across its three finished frame buildings and checks ten joins before and after
repair. Resource costs and structural-group condition remain kernel-owned and unchanged.
This is finer construction presentation, not yet an agent-driven extension system.

### Crowd contact through terrain detail changes

`tools/test-unreal.ps1 -Scenario Village -Snapshot <file> -FreezeSnapshot -ValidateCrowdLod`
checks body transforms in the exact frames of three camera-driven terrain detail changes,
then nearby collision after the camera returns. Choose a populated focus and a map large
enough for 1,800 m camera moves; the check requires changed tiles in every phase. This
implies `-ValidateCrowdContact`. The ordinary contact flag also works with advancing
Village and Night runs. The [M3 record](../demos/m3/README.md#crowd-contact-while-the-camera-moves)
contains the failing control, corrected run and reproduction focus.

With an explicit field focus, add `-ValidateFoliage -ExpectedFieldArea 38150`
for the day 455 field in the [M3 checkpoint](../demos/m3/README.md).
The combination with `-ValidateCrowdLod` checks for fresh field builds on
both jumps and compares the crop counts, stage totals, cover vertex count,
water range and surface contact on return.

Use `-RequireTerrainReuse` on the advancing day 30 large settlement to check
that identical elevation replies outnumber crop and foliage rebuilds during
the measured interval. A building step can change the earthwork revision
without changing the elevation raster. The observer still reads the reply,
checks building placement and compares grid dimensions, spacing, packing
parameters and every U16 byte before reusing the decoded heights. The
extra buffer costs 2 MiB at 1024 square. Other formats take the existing
float comparison path. A world switch clears the cache. Use
`-FullFieldRefresh` to bypass both comparisons. Camera LOD, edited ground, water, trails and worked plots retain
their own refresh paths. Individual crop instances stay within a 180 m half-width
window around the focus. The fitted field material carries growth,
cut edges and moisture farther out. Its half-width increases to
360 m at 120 m zoom and 540 m at 240 m zoom. Distant changes
invalidate the surface within the active window. The observer sorts
plots nearest first in the two larger views and retains the 40,000
triangle limit. Use `-Scenario Crops -ValidateFoliage -Zoom 36000`
to inspect `TCE_FIELD_WINDOW` and `TCE_FIELD_CONTACT_OK`. Clearing also checks the resident grass search area and potential
tree roots, including trees that were excluded or over budget. For a timing
control use `-FullFieldRefresh` instead. It forces the terrain and planting
refreshes on replies even when the samples match.

Use `-RequirePostGrowth` for that same live early settlement. It enables
`-ValidateBuildingBatches`, requires growth in the measured interval and
checks that each increase retained every previous post slot. A slot belongs
to a building ID and grammar part ID while the post is standing. When a
pool shrinks, only survivors beyond the new end need to fill vacated slots.
Fallen posts use the existing debris path and the observer discards its map
on world changes. Use ordinary batch validation for mixed loss and repair,
where replacements can coincide with population growth. Batch validation
compares the slot mapping to the original assembly and reads back all
twenty pools, including transforms and material data.

### Nearby inventory coverage

Village with `-FreezeSnapshot -ValidateCrowdLoads` checks that a scene exceeding the
64-request batch receives observations for every nearby resident. Choose the documented
[M3 coverage focus](../demos/m3/README.md#more-residents-carried-loads-reach-the-observer).
The poll rotates through residents at the existing rate; it does not enlarge the request
budget or alter inventories. Dense scenes need a longer full refresh interval.

### A household at the door

At the threshold the eye is 42 cm inside the opening, 1.4 m above the
displayed ground. The camera looks toward the centre without removing
the roof. The default lighting path adds 1.2 stops of exposure here.

Unreal separates household members reported within 10 cm of their shared
centre in a standing single-storey dwelling past stage zero. Trips, active
building work and household activity blocks keep their own positions.
Sleeping bodies take precedence. Each uses a 1.16 m segment with a 45 cm
radius, parallel to the entrance axis. Resting, idle and eating residents
face inward. The observer reuses clear places and tests against the
inscribed floor, posts, hearth and other bodies. If space runs out, it
reports overflow and uses the kernel coordinate. This can still overlap.
The observer forgets these visual positions on load.

The cutaway floor carries the room's local axes, wall extents and
door-relative position across every ground bay. PackedEarth shades
the perimeter and the sill without drawing seams between paid bays.
These are contact and surface cues, with no estimate of footfall.
The floor check reconstructs both coordinate frames from uploaded
vertices and checks projected area and height against the terrain.

An open earthen room can replace its installed hearth instance with
one reusable procedural component. The stone rim follows the terrain
faces beneath the fitted floor. A building revision or closed roof
restores the batch slot before reuse. Raised floors and debris retain
their usual geometry. In close views doorways stay clear. The selected
supplied hearth has priority within the eight existing lights at night.
For a fitted hearth the close camera checks sight lines from the
followed position, bed and eight points on the rim against the
building outline at post height. It tilts towards a 36 cm clearance,
up to 78 degrees down, retaining the chosen yaw. This estimate treats
openings as solid and does not guarantee visibility of other residents.
The emissive seams reuse HearthGlow. PackedEarth and HearthFinish are
generated by build_assets.py using interior_grain.hlsl.

Use Actions with `-FocusPerson` and `-RequireHearth <building>` to
test geometry and lighting. Add `-RequireLitHearth` for a supplied
night scene. See [the paired captures](../demos/m3/README.md#around-the-hearth).

For the [Willowstead replay](../demos/m3/README.md#morning-at-the-threshold),
use Actions with `-Entrance 2368 -ThresholdView`. On a frozen snapshot,
`-ExpectedHomeResidents 8 -ExpectedHomeSleepers 5` checks that home.
`-ExpectedPlacedResidents 1500 -ExpectedPlacedSleepers 734` also checks
the entire settlement for exact counts, zero overflow and full retention
on the last refresh. The whole-settlement check also works with frozen
Village. The counts include sleepers in the resident total.

Sleeping residents turn their heads, bend one knee and rest a forearm
beside the face. The existing shared motion phase varies the angles
within each assigned space. As the resident wakes, the arm reaches the
supporting pose during the first 26% of the rise. The observer reads
back the head rotation, arm lengths and joint continuity for detailed
sleepers in assigned spaces. See `TCE_SLEEP_RIG` and `TCE_RISE_ARMS`.

At normal speed a sleeper who wakes into an eligible home activity can
retain their spot. While they rise, the observer reserves the longer body
footprint. The gesture lasts 1.8 simulation minutes (about 1.13 seconds
at 96 simulated seconds per second). A new trip, work assignment, loss of
clearance or load can interrupt it. Paused snapshots and speeds above
twice the base rate show the target pose directly. The kernel owns action
changes and paths. The observer does not delay departures to finish a pose.

`-RequireRise` on a live Actions threshold replay checks the rendered pelvis
and articulated arms through at least one complete transition in that home.
It measures intermediate trunk angles, floor-relative height, horizontal
drift, joint continuity, arm length and wrist clearance. Choose a time
window with residents waking in the detailed crowd tier.

### Crowd routes

The observer requests the missing or revised timed paths in pages of up to
256 IDs, following the existing `civ-sim` limit in `frames/people.rs`.
It sends all pages on the snapshot that needs them, including a paused
load. Trip replies invalidate cached crowd poses. Only a path matching
the walker's trip ID and revision can drive interpolation. While waiting,
the snapshot position remains available. Paused views keep snapshot poses.

For a close look at residents arriving or leaving, press **9**. At 1x
or slower a direct household walk can first appear at its destination
while still active. The observer holds the previous visible position for
up to 120 ms to check the route. It needs a single minute advance, a
new unrevised two-point walk shorter than one minute, matching endpoints,
a home centre at one end, a length up to 12 m and a line passing within
25 cm of the door. This check cannot establish clearance along the whole
path. Longer and revised trips retain the timed path sampler.

For that one active step, draw the body over 80% of the expected wall
time between minutes. This deliberately trails the kernel position for
up to 0.5 s at 1x, 2 s at 0.25x or 5 s at 0.1x. Centre the body at the opening and
return to the exact destination. When two eligible residents reverse
the same segment with space outside, stagger their strides and let them
pass outside. Each keeps right by 18 cm plus 28 cm times body scale.
The left elbow tucks as separation falls from 1.85 to 1.05 m. A
loaded walk retains the existing grip target. The kernel still
owns travel, reservations and arrival. A pause, skipped minute, world
change, speed change or end of the trip discards the interpolation.

The close crowd uses two instanced [bare foot meshes](../art/vernacular/README.md)
with a separate history per side and the same resident remapping
as the hands. The ankle sits 6 cm behind the mesh origin before
scaling. A flat foot touches the ground 5 cm below the origin.
Kneeling uses the lowest vertex of the pitched big toe.
Actions checks both mesh bounds and instance counts before
accepting a crowd. The distant representation stays unchanged.

The closest 128 detailed rigs within 80 m can plant their feet on
these trips. Each stance samples a fixed point and direction on the
displayed path. The other foot swings between contacts. The hips lower
as needed to keep both legs in reach of the displayed ground. The
opposite shoulder advances with the leading foot. The torso rotates
up to 8° around the bent spine, reduced to 2° with a bundle and
further damped by a low roof. The face can turn up to 24° toward the
next two footfalls, independent of that shoulder motion. A fresh
person query at up to 16 nearby crossings per minute checks the load
at the new endpoint. Until that reply arrives the resident carries no
visible bundle. Other residents keep the rotating load queries.

The embedded inspector asks the kernel to bind directly on loopback
in the dynamic range 49152–65535. The system range on the development PC
includes browser-restricted service ports. To exercise contention use
`-RequirePanelRetry` with Actions. The harness holds 54080 until exit and
requires both a subsequent bind and an open inspector connection.

Use `-Scenario Actions -LiveSnapshot -Entrance <id> -LiveRate 0.25`
with `-RequireDoorTrips` for rendered crossings in both directions.
`-RequirePassing` also checks a pair's closest approach between frames
and requires both trips to finish. Add `-RequireWaitingRoom` to require
an idle person's measured move at the shared outdoor stop of a
completed outbound walk. The passing check projects each arm, sleeve,
hand and carried load into the door frame. The check divides each
linear sweep into 16 intervals and requires a separating axis for
every pair of boxes in every interval. One fitted mesh per upper arm
provides separate cap and cuff bounds. Actions checks sleeve tint,
shoulder position and cuff alignment against the rendered upper arm.
This covers the observed
meshes at the sampled poses and linearly interpolated bounds only.
It does not establish whole-body collision avoidance. Use the
[M3 household replay](../demos/m3/README.md#passing-at-the-door) for inputs.
For a deliberate one-frame delay use the [outdoor stop replay](../demos/m3/README.md#making-room-outside)
at 1× with `-StallAtDoor`. It requires the delayed outbound trip
to finish with sampled head clearance and no step over 40 cm.
Compare performance separately with the delay disabled.

For a short household walk the resident steps around from the last
displayed heading. The head leads, the feet alternate and the hips
stay at the origin until the walk begins. Paired walkers start moving
together. `-RequireTurn` includes the foot checks below and requires
at least six samples of a turn of 45 degrees or more with both feet
seen in support. It checks the rendered sweep, largest angle change
and hip drift. `TCE_TURN_OK` alone can include undersampled turns.
Use the 1x pass at home 2103 without frame recording for this check.
A frame at the end of the turn shows both feet at the origin before
forward travel. Stalls beyond half the display window can skip this
frame. For the low eave, use `-LiveRate 0.125 -RecordFrames -CaptureStart 15`
to see the turn and sample the narrowest clearance more often.
`TCE_RIG_HISTORY` checks the previous transform read back from the
resident's face instance against the prior sampled pose for every
successive frame of the crossing. Detailed rig pools supply the
previous pose by resident ID even when the nearest group reorders.
A new resident or a hip jump over 1.5 m starts fresh. Reset the
previous-transform buffer before clearing and resizing a pool under
UE 5.8.3. Tunic deformation within the material and carried items
do not have separate motion history.

Use `-RequireFootPlants` to check lift, repeated support and drift at
the actual foot instances. This also checks that the upper arm joints
stay on their garment sockets and the shoulder line alternates against
the ankles. For each completed walk, `TCE_HEM_OK` compares the
tunic's two custom angles with the thigh axes in garment space to
within 0.001 rad. Inspect a recording for actual cloth coverage.
The material blends left and right movement below the belt and
limits the angle in deep crouches. Use 0.25x or slower when recording. The
log identifies swings missed between frames. Use `-RequireDeliveryResident <id>`
to check a loaded arrival followed by an empty departure. With
`-RecordFrames`, `-CaptureStart 25` delays the five-second window
to the fourth minute at 0.1x. See the
[delivery replay](../demos/m3/README.md#footsteps-at-willowstead).

For nearby short walks, the roof assembler records which installed cone
or sector reaches the doorway. The pose solver compares the underside
with the displayed terrain and scales the crouch to the walker. The
head leads the hips, so the resident bends earlier on the approach
from outside. Knees flex between the hips and moving feet. The free
hands rise during deep bends and a carried load lowers with the hips.
The reference survives an inspection cutaway and is rebuilt with the
building batches. Failed covering and unbuilt sectors provide no cover.

Add `-ExpectedEave Duck` to check that the head would be too high
upright, clears the return while bent and has at least two samples
near the lip per completed crossing. `-ExpectedEave Open` requires an
uncovered approach and less than 3 cm of vertical head movement. Both
use the detailed rig, check leg lengths and imply `-RequireDoorTrips`.
The probe reads transformed head bounds against a conservative lower
bound from the thatch mesh profile. It samples frames, not continuous
collision. Nearby rafters and other roof types still need separate
clearance checks. See [the covered and open runs](../demos/m3/README.md#ducking-under-thatch).

Timed captures report `TCE_TRIP_PATHS`. Frozen tests require complete
coverage. Add `-ExpectedActiveTrips N` to a frozen Village replay to
check a known count and minimum query count. Live snapshots can change
while a query is pending, so read both counts alongside the action log.
See [the crowd replay](../demos/m3/README.md#loading-thousands-of-walking-routes).

### Worked soil

The Ground material reads the kernel's rectangular earthworks. For grading,
multiply the planned cut by progress. For pits and heaps the reported cut
already measures the volume moved. Divide by plot area to get D in metres.
The optical weight D / (D + 0.05) is half strength at 5 cm. Max blending
keeps overlapping works independent of enumeration order. Surveyed trail
coverage takes precedence where people walk. The observer changes neither
the terrain elevation nor the land-use exclusions for this material effect.

Use `tools/test-unreal.ps1 -Scenario Village` with a worked snapshot and
`-ValidateEarthworks` to check both mask channels and the material binding.
`-RequireVariedSoil` also requires at least two different interior strengths
on the sample lattice. For a separate comparison run, `-UniformWorkedSoil`
disables the new patch, disturbance and tread shading on the same geometry.
Both options imply validation. See the [M3 replay](../demos/m3/README.md#worked-ground-and-foot-traffic).

### Surveyed walking trails

`ObserverTrails.cpp` reads the existing path survey, paints a bounded world-space
coverage texture into Ground, and clears decorative vegetation from the corridor.
Standing poles, fallen limbs and thatching shoots also test their full display
bounds against the tread. A hidden sample leaves its patch's mass unchanged.
Outside the tread, grass and ferns shorten with the strongest local wear.
The effect fades out at 3 m from the centreline. Repeated survey segments
do not compound it.
The kernel retains wear, survey timing and route choice. The soil maps are reused
from the shared CC0 terrain set. This does not supply engineered roads or road collision.

For a lived Village snapshot, `-ValidateTrails` checks source midpoint coverage,
material binding and clearance for trees, ground cover and wild stock samples.
`-RequireTrailTaper` also compares the rendered plant heights against a full
scan of plot and trail geometry and requires a measurable trail effect.
The full scan is diagnostic. With a frozen Village, `-RequireTrailStockClearance`
requires exclusions and retained samples for each of the three pools, and
matches their sum to the number checked against the trail map.
`-ValidateTrailCache` requires a frozen
Village and moves the camera through three overlapping windows, comparing their
pixels in world coordinates. `-TrailView` focuses an existing open-ground segment;
it fails if none exists, and cannot combine with an explicit focus. It creates nothing.
See the [M3 record](../demos/m3/README.md#walking-leaves-a-visible-route).

The package builder also scans its saved cook log for material compile failures and
default-material fallbacks. Unreal can return success in that state; TCE now rejects
publication of the local package instead. Logs are in `unreal/Saved/Logs/TCE-Cook-*.log`.
