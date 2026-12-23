# M3 Unreal continuation: woodland, crops, construction and seasons

M3 visuals are **in progress**. These checks do not close M3 or authorize skipping to M6.
The existing kernel makes building decisions; Unreal assembles its saved parts and draws
condition and construction state. No extracted finished building is placed by this change.

## What changed

- Rectangular roof panels, triangular gables, raised floors, decks, ladders and fitted window
  openings extend the first kit to existing house, workshop and storehouse designs.
- Wire 1.108 associates parts with existing structural groups and saved material IDs. Wear,
  failed covering and restoration are visible without changing save schema 219 or grammar hashes.
- Growth follows sowing age, independently of weeding/reaping work. Clearing follows preparation.
  Crop and soil grids each have a 20,000-instance camera-local cap.
- Kernel snow-line shading and calendar dormancy supply initial seasonal presentation.
- Three verified BeamNG surface maps can be imported locally; private bytes are excluded from
  Git. Other extracted vegetation, props and architectural components remain staged.

## Reproduction and evidence

Run `tools/build-unreal.ps1 -Package` for the shared kit, or add `-LocalAssets` for the
private material experiment. `tools/test-unreal.ps1 -Scenario M3 -LocalAssets` creates six
explicitly placed kernel designs and checks sound, failed-covering and repaired responses.
The repaired response and roof transforms must exactly match the original. It is an assembly
diagnostic, **not** evidence that agents naturally adopted every shown program.

A separate lived capture uses `-TCEDemo -TCEDemoDays=100 -TCEDemoHour=13 -TCEDemoFields
-TCEDemoExit -TCEDemoImage=M3Crops.png`; seed 12 and 32 founders are the defaults. New worlds
can also set `-TCESeed` and `-TCEBand`. The application saves the lived world before closing.

Kernel/commons formatting, strict clippy and tests passed. The full kernel simcheck run includes
109 roundtrip tests and the new condition/material association checks. Schema freshness,
web build and 213 unit tests passed; browser testing passed 30 tests with 15 existing skips.
All ten smoke worlds and content validation passed. A separate three-year headless run
(seed 2, 125 founders) ended with 134 people in 34 households, 206 fields and functioning
workshops; its buildings acquired different roof pitches through the existing style system.
This is a scenario observation, not a deterministic outcome guarantee.

## Lived captures using the shared kit

![Winter settlement, seed 7 after 300 days](M3Winter.png)

The winter run ends with 33 people and 41 fields. The kernel reports -7°C, snow lying,
and a zero-metre snow line; the roofs and ground match that state, with dormancy 1 and
no active crop clusters near the camera. This paused capture measures 5.268 ms mean and
6.250 ms p99. The river remains liquid: frozen-water rendering is still missing.


![Earlier summer capture, November 3](M3Crops-20261103.png)

The summer run ends with 32 people, 22 fields, 6,220 nearby soil tiles and 6,158 crop
clusters. Its paused capture measures 5.306 ms mean and 6.649 ms p99. The inspector is
connected; the sparse crop geometry is visible rather than hidden by a presentation claim.
World generation repeats from a seed; the lived simulation is not required to repeat exactly.

## Measurements on the development PC

The final packaged 2560×1440 checks ran on an i9-13900K and RTX 4070 Ti, with the private material opt-in:

| Scenario | Result |
|---|---|
| Six placed designs, failure and repair | 545 instances; six rectangular roof panels restored exactly; 5.055 ms mean, 6.261 ms p99; 1,794.3 MiB resident memory |
| Running night village, 32 people | 5.374 ms mean, 6.893 ms p99; embedded panels connected to the same 32 people |
| Terrain edit replay, 16.777 km² | 5.803 ms p99 frame; 2.880 ms p99 patch reader; collision and restoration passed |
| Lifecycle | Create, terrain/collision/ground-cover, save, reload and clean quit passed |

These are small-settlement measurements, not city-scale certification. Raw logs and captures
are in `recordings/m2-checks/7bbdf66edc66406fb1b33664e069f995` (assembly),
`61605da8189c491d9412d47ae1056967` (night) and
`d9b257abe1544828b2d5a21412c47747` (lifecycle). Records are local test output, not committed assets.
The kernel workspace passed 1,393 tests (three existing ignored); commons passed 31.

## Limits and next work

The November 4 continuation below replaces sparse crop geometry and integrates CC0 firs
through kernel habitat/land-use presentation. The returned Farming Simulator delivery still
lacks converted crop meshes. No new tree resource or harvest stock is invented by the renderer. Seasonal
color is an approximation, not botanical phenology; frozen water and full weather effects
remain unfinished. Material maps with unverified packing are not used.

Damage is stable cosmetic debris attached to real component failure, not rigid-body fracture.
Unmodeled fittings have no invented condition. Natural repair is verified below; expansion/collapse demonstrations,
full cultural/material variation and city performance remain to be validated. Short larger-village
measurements are recorded below; they do not establish long-term behavior or city performance.
M6 fire/flood/storm/interior visuals and later roads/traffic/rail are not completed here.

Packaging now archives into a fresh directory, preserves old packages and saved worlds, and
refreshes loose web data regardless of timestamps. Tests caught and resolved stale IoStore
containers, disconnected shader pins, a misplaced diagnostic save and a stale web entry point.

## November 4 woodland and crop validation

Two CC0 fir variants now illustrate saved woodland habitat. Water, building plots and
progressively cleared fields exclude instances. Wire 1.109 adds a bounded woodland raster;
saves and generation are unchanged. Source/rights/import details: `art/vegetation/README.md`.
The first export lost source UV attributes; conversion to real UV layers repaired texture
sampling and tangent warnings. No game-derived vegetation is in the shared build.

The crop kit now has 64 stalks, leaves and grain heads per patch (1,920 vertices), covering
rather than dotting each two-metre cell. The kernel still determines sowing age, reaping,
clearing and field boundaries. Crop/soil pools remain capped at 20,000 instances each.
The patch is presentation geometry, not a crop-density/yield simulation. Young plants and
reaped stubble still reuse scaled mature geometry; distinct growth-stage shapes remain open.

![Habitat-driven woodland](M3Woodland.png)
![Denser crop coverage in a lived world](M3Crops.png)

All captures are actual running generated worlds. On the RTX 4070 Ti at 2560×1440:

| Check | Evidence directory under recordings/m2-checks | Result |
|---|---|---|
| Woodland, seed 12, 100 days, 32 people, 284 trees | c941ade75a334d5585acbd9c8824a831 | mean 6.630 ms, p99 9.270 ms |
| Crops, seed 12, 100 days, 32 people, 23 fields, 5,725 patches | 4c2da405f0c946aea4525fe234d423fb | mean 6.487 ms, p99 9.389 ms |
| Night village, 32 people | d8e0d957c37a4dda8b31cc58e457e757 | mean 6.065 ms, p99 10.010 ms |
| Packaged lifecycle | 3993ec12d8004392bd9cb84655f441a5 | create, collision, save/load and quit passed |

These are short development-PC samples, some with background validation running; they do
not certify city-scale performance. Both README concepts remain far beyond the current
scene: bright repetitive ground, missing understory, angular shores, primitive people,
limited architecture and atmosphere remain conspicuous. Trees have no individual ecology,
logging state, wind or snow; the fir-only palette does not represent species distribution.

Validation passed: 1,394 kernel tests (three intentional ignores), kernel/commons fmt and
strict clippy, commons tests, web build and 213 unit tests, 30 current-host browser checks
(15 opt-in skips), schema freshness, all ten smoke worlds, content validation, and the
extended exact save/load digest test after requesting habitat presentation. Build/import
scale checks and an FBX UV round-trip check passed. M3 remains incomplete.

## November 4 larger-settlement validation

`-TCEDemoLoad` uses the existing save-list/load commands. The Village check verifies a
source snapshot, copies it to an isolated save directory, advances one day, and measures
the running simulation. New telemetry records game/render-thread and GPU timing, people,
buildings, nearby tree instances, terrain dimensions and resident memory. Sampling stops
after capture. No simulation state, generation, schema or resource rules changed.

Both worlds were lived at full detail for 100 days on 1,024×1,024-cell maps. They start with
125 founders and use the existing household immigration command to add 30 or 70 families.
This is controlled load preparation, not evidence of spontaneous migration. Houses and
fields arise from the agents' subsequent decisions; no structures are placed by the test.

![Running 471-person settlement](M3Village.png)

Packaged Win64, 2560×1440, RTX 4070 Ti, i9-13900K, shared assets (no private materials),
DX12/Lumen/Nanite/VSM, overview camera zoom 18,000 cm, running at 1×. Each timing window
lasts approximately ten seconds after five seconds of warm-up. Milliseconds are mean/p99;
the engine's game/render/GPU counters are separate observations, not additive CPU costs.

| Seed / people / buildings | Frame | Game thread | Render thread | GPU | Resident MiB / nearby trees |
|---|---|---|---|---|---|
| 2 / 273 / 61 | 6.244 / 8.812 | 1.633 / 2.748 | 6.237 / 8.591 | 5.547 / 7.497 | 2109.8 / 799 |
| 7 / 471 / 104 | 6.209 / 8.251 | 1.653 / 2.677 | 6.197 / 7.998 | 5.691 / 7.423 | 2116.1 / 374 |

Evidence under `recordings/m2-checks`: `a536c8d07fa849b3bb9947e18efd41c1` and
`df84b144b8b84b9f8057153f9bcd7de3`. A final harness repeat of seed 7 passed at
6.152/8.157 ms (`aea1bc22a56249e2acb274d71fb7786a`). Embedded inspectors stayed connected;
clean shutdown removed session markers. The empty-save negative check passed
(`c4736276a1dd43d7a06c679a65e2e562`). Unreal's normal Windows shutdown can return zero
despite `RequestExitWithStatus(false,1)`, so the harness also rejects explicit failure markers.

The kernel's 100-day preparation took 41.8 s (273 people) and 91.2 s (471 people), averaging
418.1 and 911.9 ms per simulated day. Saves verified all 64 chunks and loaded successfully.
Logs: `recordings/m3-large-settlement-seed2.log` and `...-seed7.log`. These short captures
do not certify camera movement, long-running stability, settlement survival or city-scale
crowds. The visible ground is still bright and repetitive, valleys have serrated edges,
vegetation lacks understory, and distant fields/people are crude compared with the concepts.

Reproduce after building the package and current `civ-host` (dll profile):

```powershell
# From C:/TCE/kernel; repeat with --families 70 --seed 7 and a separate save directory.
cargo run --locked --profile dll -p civ-sim --example bench_village --target-dir ../unreal/Intermediate/Kernel -- --people 125 --families 30 --days 100 --size 1024 --seed 2 --window 25 --save-to C:/TCE/recordings/m3-large-settlement/seed2 --digest
# From C:/TCE
tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2/g0000000001-manual.tcesave
tools/test-unreal.ps1 -Scenario MissingSave
```

The package compiled and cooked successfully. Kernel/commons/web code is unchanged from
the full passing validation recorded above; this slice adds Unreal code and the packaged
harness. M3 remains incomplete.

## November 4 scanned terrain and exposure

The shared [terrain kit](../../art/terrain/README.md) adds three CC0 scanned surfaces,
with nine 2K maps, source/prepared hashes and an offline Unreal import/cook path.
Saved woodland coverage supplies ground-litter weights; heightfield slope supplies rock
blending. Field clearance still overlays the surface. No kernel rules, generation, saves,
terrain heights or collision changed. Camera exposure follows the existing daylight factor,
one stop below the original rig at noon, returning to the original night exposure.

Close surfaces use physical-scale color, normals and roughness. Distant detail blends
toward measured linear-color averages with broad cosmetic variation to reduce repeating
tiles and normal shimmer. The no-snow sentinel calculation subtracts altitude before
applying the small snow-line transition, avoiding precision loss around 1e10 cm.

![Scanned terrain in the lived settlement](M3TerrainClose.png)
![The same settlement from above](M3TerrainVillage.png)
![Kernel-driven winter ground](M3TerrainWinter.png)

The initial grass scan read as pale leaf litter. Source export and an unlit runtime check
confirmed sampling; daylight exposure also washed out scanned color. The final kit uses
the darker Grass Ground scan, explicit color/data sampler types and normalized 8-bit
prepared maps. Intermediate diagnostic materials and excluded scans are not in the kit.
The asset compiler now checks material compilation errors directly. The packaged harness
archives fresh screenshots and can test the same Village snapshot with `-Zoom 3000`.

Final package checks, same PC and 1440p settings as above (milliseconds mean/p99):

| Scenario | Frame | GPU | Resident MiB | Evidence under recordings/m2-checks |
|---|---|---|---|---|
| 471 people, 104 buildings, overview | 6.060 / 7.602 | 5.590 / 6.808 | 2164.6 | bed14c11eec44d7bbfff3da6fab46670 |
| Same snapshot, closer view | 8.288 / 10.195 | 7.777 / 9.049 | 2146.6 | 93e61f1446964c01844c25ea6b8be1ca |
| Running night, 32 people | 6.235 / 13.623 | 5.525 / 12.369 | — | 0dee4a33e422400cb0997da4cff784ef |
| Winter, seed 7, 300 days, 34 people | 8.451 / 11.860 | 7.931 / 10.974 | — | fd04edced9914d609b746439b7336e58 |

Final lifecycle smoke passed (32 people, collision and save/load) in
`6e2c56c02cda4f0d83f27d128a1d7620`. The 16.777 km² terrain-edit check passed
collision and restoration with 2,025 foliage instances: frame mean/p99 7.114/8.308 ms,
terrain-patch p99 3.472 ms (`d7f9636503974f4b8da5483b75520379`).

All inspectors connected; winter reported snow line 0 cm and full dormancy. These are
short traces, not a statistically controlled speed comparison. The final package compiled
and cooked without material errors (`recordings/m3-terrain-package5.log`). Kernel, commons
and web sources remain unchanged from their full passing validation recorded above.

The surface work improves close ground detail and retains more foliage color in sunlight.
It does not make the scene photorealistic: distant ground still looks sparse and overly
uniform, woodland boundaries reveal habitat patches, valleys retain generator creases,
and the tiny cone ground cover, simple people, bare fields and unfinished building materials
remain conspicuous. No individual tree ecology, wind, vegetation snow or wet-ground state
was added. M3 acceptance remains open; M6/later visual work has not been advanced here.

## November 4 crop morphology

The original Blender kit now has separate seedlings, leafy plants, headed plants and cut
stems sharing the same root positions. Geometry follows existing kernel growth and reaping
state; tending never harvests. Height grows continuously, young foliage remains green,
and gold begins at 70% age. The 25%/70% mesh thresholds are presentation priors. No crop
timing, yield, labor, saves, boundary or generation rules changed. All four instance pools
share the existing 20,000-patch budget. Nanite area preservation keeps thin leaves visible.

![Seedlings after sowing](M3CropSeedlings.png)
![Leafy crops without premature grain heads](M3CropLeafy.png)
![Headed plants later in the season](M3CropHeaded.png)
![Actual reaping leaves cut stems beside standing grain](M3CropHarvest.png)

Final packaged checks, seed 12 lived from founding with no crop-state injection, 1440p,
25 m camera zoom, 10-second samples after five seconds warming up:

| Days lived / target | Visible patches | Frame mean/p99 ms | GPU mean/p99 ms | Evidence under recordings/m2-checks |
|---|---|---|---|---|
| 50 / seedlings | 6,800 seedlings | 6.143 / 7.513 | 5.628 / 6.510 | c89d3889019f44a1b1f51419fcbe8006 |
| 100 / leafy | 7,275 leafy | 6.459 / 8.009 | 5.905 / 7.005 | 3bd3248b8706425d875e7fef44d7876e |
| 140 / headed | 6,700 headed | 6.541 / 8.242 | 5.961 / 7.193 | cfc9279cffb2420aa0cec59dbbb57439 |
| 165 / harvest | 1,850 headed, 650 stubble | 5.976 / 8.592 | 5.456 / 7.570 | c7dd084accb240418d49fe3fece2721e |

At harvest, field 91 reported ripe growth 1.0 and 46.7% reaping work. The camera selects a
real matching field; tests fail explicitly if none exists. An initial harvest check failed
because the earlier camera always chose the first standing field, overlooking cut fields;
the stage-aware selection fixes that diagnostic, without changing farming. Counts vary
between live runs, consistent with the project's snapshot, non-lockstep contract.

The final package built/cooked successfully (`recordings/m3-crop-stages-package2.log`).
Lifecycle/collision/save/load passed (`fd207b8dfa0a4010953fa0a1f33f575d`); running night
passed at 5.743/7.172 ms (`69e62411700147bab82287a3f4f42c31`). The same 471-person,
104-building snapshot passed at 6.432/8.109 ms, GPU 5.910/7.295 ms and 2124 MiB resident
(`691d5e110156476ead25cfce9d1d51c9`). A one-day world correctly rejects a requested
harvest-stage capture (`0ba49685db1e4a2c9a97b382749c02d3`). Kernel/commons/web sources are unchanged from the
full passing validation above. These short views do not establish city-scale performance.

The four stages are visibly distinct, but repeated low-detail leaves/stems, patch-scale
terrain grounding and flat soil remain obvious. No wind, lodging, water-stress appearance
or persistent post-thresh residue was added. Reaped fields show stubble; subsequent fallow
is bare because the current boundary does not distinguish its residue history. M3 remains
incomplete, with no advancement claim for dependent M6 visuals.

Reproduce with `tools/test-unreal.ps1 -Scenario Crops -CropDays 50 -ExpectedCropStage seedlings
-Zoom 2500`, substituting the other day/stage pairs above. Logs survive failed assertions.

## November 4 imported ground cover

The [CC0 vegetation kit](../../art/vegetation/README.md) now includes Grass Medium 01:
twelve LOD2 tufts in one 6,156-triangle patch with five 1K maps and source/prepared hashes.
It replaces cone grass. PCG placement uses world coordinates, slope, water, baseline woody
habitat and field/building clearance. Radius, density and candidate/instance budgets are
configurable; the defaults are 80 m, 0.75/m² and 20,000. One batched instance pool avoids
Actors per tuft. The importer preserves UVs and wind vertex weights, checks scale/hashes
and material compilation, and enables Nanite area preservation.

Kernel wind direction/speed controls bounded tip bending; roots remain fixed. Calendar
dormancy mixes dry color and the snow line supplies snow shading. Render-time oscillation
is cosmetic, including while paused. There is no new biomass, species ecology, tree wind
or simulated grass mechanics. No kernel, content, schema, save or generation changes.

[![Ground cover around lived homes](M3GroundCover.png)](m3-ground-cover.mp4)
![Ground cover and woodland in the 471-person settlement](M3GroundCoverVillage.png)

The [10.17-second titled recording](m3-ground-cover.mp4) captures a running seed-12 world
after 100 days at 1080p. Consecutive frames show tip motion and advancing inspector state.
Frame capture overhead makes its timing unsuitable for performance claims. Separate
1440p checks use the same PC/settings and five-second warmup/ten-second timing window as
the preceding slices:

| Final package scenario | Frame mean/p99 ms | GPU mean/p99 ms | Resident MiB | Evidence under recordings/m2-checks |
|---|---|---|---|---|
| Close ground cover, 32 people, 13,443 grass instances | 7.683 / 9.168 | 7.094 / 8.296 | 2209.0 | 3e2e97d24aeb44b4b2aa08e3400bfc54 |
| Close settlement, 471 people, 104 buildings, 374 trees, 7,269 grass instances | 9.213 / 11.354 | 8.640 / 10.211 | 2201.5 | d87be642b02e4beda06c3425dcdd0140 |

The same final C++ implementation also passed these checks before the last roughness-only
material adjustment (final package log `recordings/m3-grass-package4.log`):

- 16.777 km² terrain edits, collision and restoration: 7.284/10.730 ms frame, terrain-patch
  p99 2.831 ms. A 32 m view shift retained 8,347 identical shared transforms and restoring
  the view restored all 11,462 instances (`4b2c5c52f58345b19363abc428d4f02c`).
- Winter: 34 people, snow line zero, dormancy one, 9.017/10.878 ms frame
  (`7cddaa9d95b54322869d2e7a23b3729b`). Night: 7.220/9.119 ms
  (`68643b7f1a2441bb8cc759e3c088a486`). Lifecycle/collision/save/load passed
  (`1c18de029f55461ab11f140573592fd1`).
- Earlier budget checks on the 471-person world verified 900 candidates/407 instances
  within a 1,024 budget (`168958a8a44f42a8a5cee4c3dfaf6882`) and zero candidates/instances
  with grass disabled (`faa2b1e183ab4081bc0b5ac5afdd058d`). People/buildings remained present.
  Those checks used the earlier 120 m default radius; final default radius is 80 m.

Independent FBX re-import confirmed real UVs, grounded geometry and 0–1 vertex weights.
All packaged inspectors connected and no material errors were reported. Kernel/commons/web
remain unchanged from the full passing validation above. These short checks do not establish
city performance, moving-camera frame-time stability or long-term survival.

Early views looked like black speckling; broad upward shading normals, reduced specular,
bounded roughness and distance fading improved readability. Compared with the README concept,
the final world still has bare gaps and repeated tufts, coarse roofing, simple people and
terrain creases. Grass follows each patch's tangent plane, not each root's terrain elevation.
It is a visual advance, not a photorealism or complete-ecosystem claim. M3 remains incomplete.

Reproduce with `tools/test-unreal.ps1 -Scenario GroundCover -Zoom 600`, `Village -Snapshot
<path> -Zoom 3000`, and `Spike`. Reduced/disabled Village checks accept `-GrassBudget 1024`
or `0`. `tools/capture-unreal-demo.ps1 -Scene GroundCover -FFmpeg <path>` refreshes the video.

## November 4 natural maintenance

Wire 1.110 appends repair group, paid work fraction and renewal share to the building
response. They derive from the existing authoritative repair; no saves, content, agent
decisions, weathering rates or material costs change. Unreal lightens surface wear on the
selected group and shows one small temporary platform using three shared instances.
The platform is a work-site cue, not a new functional structure or resource stock.
Failed members remain debris until the kernel completes their repair.

`m3_upkeep_world` starts 32 founders without injecting designs, damage, resources or
knowledge, samples hourly, and records a naturally weathered roof before, during and after
maintenance. It resumes the actual run from a mid-repair snapshot, verifies all 52 raw
section/chunk digests exactly, and checks material use against grammar-derived needs.
The saved design remains unchanged. Explicit seeds, fixed world identity `[14; 16]`, 512²
river-valley worlds, Detailed stepping:

| Seed | Observed days | Mid-repair work | Roof loss before → after | Thatch consumed / required |
|---|---|---|---|---|
| 2 | 301–308, 35 residents | 17.102 / 49.133 h (34.8%) | 0.432415 → 0.001250 | 614.163 / 614.163 kg |
| 7 | 974–976, 37 residents | 10.876 / 32.220 h (33.8%) | 0.151746 → 0 | 402.750 / 402.750 kg |
| 12 | No cycle before day 474 | — | — | — |

Seed 12 ends with no residents: 33 left alive, four died of ordinary causes and one of
starvation. It is a negative maintenance outcome, not mass mortality or a passing survival
test. Its save is retained under `recordings/m3-natural-upkeep/seed12-v4/empty`. Positive
evidence is under `seed2-v3` and `seed7-v3`; logs are `recordings/m3-natural-upkeep-seed*-v*.log`.
An initial validation error subtracted pre-load diagnostic counters from reset counters.
Carrying those diagnostic totals across loading fixed the check; simulation state did not change.

![Before repair, at the saved midnight](M3NaturalRepairBefore.png)
![During the household's repair, at the saved 16:00](M3NaturalRepairDuring.png)
![After repair, at the saved 14:00](M3NaturalRepairAfter.png)

The captures deliberately retain each snapshot's minute and weather. Their lighting differs,
so they are not a controlled material-color comparison. The platform appears during work
and disappears afterward. The first close camera sat inside nearby fir branches; reducing
zoom and changing yaw exposed the house without removing trees. Roof texture repetition,
rafters protruding near the apex, crude people and missing work animations remain conspicuous
against the concept targets. No expansion or repurposing was implemented by this slice.

Packaged before/during/after checks preserve the saved minute and compare rendered progress
with an independent work receipt. Seed 2 evidence: `c92719c9bd364a55b6ed2dd790719999`,
`80e515514a13476c978f3bf9a1efb3fc`, `cb17ec8ed09d4c6488a370c6702e6de0`;
seed 7 during: `ce331375e7b2497098f274ffcf78d8ce`, all under `recordings/m2-checks`.
These captures overlapped background validation, so their timings are not comparative
performance evidence. All inspectors connected and the platform/renewal checks passed.

Full validation: kernel fmt/strict clippy and 1,395 simcheck tests passed (three intentional
ignores); commons fmt/clippy and 31 tests; web build, 213 unit tests and 30 browser tests
(15 opt-in demos skipped); schema freshness, content validation and all ten smoke worlds.
Packaged lifecycle/collision/save/load passed (`c20cd91664784f6b9f4cf30b68bb2b74`), as did
the six-design failure/restoration diagnostic (`76cb066fb85c427b8511d383dc714995`).
The final package also resumed seed 2's mid-repair save and ran the kernel to minute 529320
inside Unreal. The covering's repaired timestamp advanced to 529274, loss fell to 0.001250,
and the repair group and temporary platform cleared (`a9286c5b08ca4939838acbc092daca66`).
The captured inspector remains connected to the 35-person world. This checks actual
continuation in the native application as well as the separately paused snapshots.

Final 1440p checks after background builds/tests ended (same five-second warmup and
ten-second timing window; these are short samples, not city acceptance):

| Scenario | Frame mean/p99 ms | GPU mean/p99 ms | Evidence under recordings/m2-checks |
|---|---|---|---|
| Resumed natural repair, 35 people, paused after completion | 7.150 / 8.928 | 6.557 / 7.742 | a9286c5b08ca4939838acbc092daca66 |
| Running close village, 471 people, 104 buildings, 374 trees | 9.171 / 11.440 | 8.611 / 10.048 | 942e83e985674813ab5318372d67587e |
| Running night village, 32 people | 7.090 / 9.103 | 6.512 / 7.519 | 93866ee494d14066af38273b620d79ad |

The close village used 2,228.8 MiB resident memory; game-thread mean/p99 was 1.802/3.481 ms.
Both final captures were visually inspected. Roof/ground/character limitations remain.
Logs are `recordings/m3-repair-*`. M3 remains incomplete; M6 visuals have not advanced here.

See [the Unreal guide](../../unreal/README.md#natural-maintenance) for reproduction. Shared
assets are unchanged in this slice; no installed-game extraction was added.

## November 4 fitted thatch

Continuous closed cone/wedge skins replace disconnected course strips. The renderer fits
the cladding outside the actual rafter radius, keeping pitch and authoritative designs,
costs, loads and condition unchanged. The allowance is documented in the
[vernacular kit](../../art/vernacular/README.md#scanned-roof-surfaces-and-cladding-fit).
Poly Haven's CC0 Thatch Roof Angled provides three 2K surface maps; all sources and prepared
files have recorded hashes. Roof dimensions control texture repeats, and wear retains
the scanned fibres. No installed-game assets were added.

![The same saved maintained house, now with fitted scanned thatch](M3Thatch.png)

This is seed 2's same after-repair snapshot and minute as the preceding capture. The
protruding rafters and covering slits are gone. It still has a smooth silhouette, compressed
fibres near the apex and simple walls; it is not a photorealism claim. Exported full/construction
meshes passed closure/UV checks and 12,707 coverage rays each. The independent FBX import
also checks 784 shared cone/wedge corner normals after fixing cut-face shading seams.

First package checks before that normal-only fix: seed 2's 16 rafter bounds stay at least
4.023 cm inside the skin (`34217d117a0343af805659a359f69bb8`); seed 7's 23 rafters have
3.831 cm clearance (`1e5870e4f35d4b8eb63479172fef4967`). Both inspectors connected and
the seed-7 repair platform/progress matched its receipt. The six-design failure/restoration
diagnostic passed (`1d75b69bcfdf4571a17d41f0ef204807`), as did winter
(`75fa4efa4bd1422fba64b4d5933ce964`) and lifecycle/save/load
(`4e059643abdc4f5092cba464a3f83edb`). At 1440p the 471-person close village measured
8.995/11.897 ms frame mean/p99, 8.460/10.511 ms GPU, and 2,233 MiB resident memory
(`7203b007198b474b9463a7e9b7e08d92`). Short samples do not establish a speed improvement
or city-scale acceptance.

The final package (`recordings/m3-thatch-package4.log`) built and cooked successfully.
Source normals are imported explicitly; the independent source-FBX comparison passes.
Winter construction wedges still show some faceting. An attempted Unreal-to-FBX normal
audit produced incomplete FBX layer data and could not establish equivalence, so it is
not counted as a pass. Closed coverage and live rafter containment are verified separately.

| Final package scenario | Frame mean/p99 ms | GPU mean/p99 ms | Evidence under recordings/m2-checks |
|---|---|---|---|
| Natural repair resumed to completion, 35 people | 7.191 / 8.580 | 6.610 / 7.746 | a05f8a59020044f4b196ffd4217babd9 |
| Running close village, 471 people, 104 buildings | 9.183 / 10.855 | 8.625 / 10.158 | ca826e0f8e254ba4b032a9f41f351201 |
| Running winter, 34 people | 9.015 / 11.186 | 8.470 / 9.662 | 2ee78085423e406caba77111272d39d1 |

The final village used 2,224.2 MiB resident memory; game-thread mean/p99 was 1.574/3.068 ms.
The loaded repair again completed at minute 529274, returned to loss 0.001250 and cleared
its active group/platform. All inspectors connected. The assembly check restored all six
rectangular covering transforms exactly (`748c1e60e24c4215ad839a816aa2f052`, 6.717/8.088 ms).
It now uses a labelled daylight override and a closer camera on the frozen diagnostic;
this makes materials inspectable without claiming that the placed designs arose naturally.

![Assembly diagnostic in labelled daylight, not a lived settlement](M3ThatchAssembly.png)
![Actual winter world with the revised roof kit](M3ThatchWinter.png)

The final captures were inspected. In addition to residual wedge faceting, trees still lack
snow, roof silhouettes are overly smooth and rectangular ridge fittings remain simple.

Kernel/commons/web are unchanged from the full passing maintenance validation. Logs:
`recordings/m3-thatch-*`. M3 remains incomplete.

## November 4 floodplain banks and reachable homes - validated slice

![New generator: a lived 489-person village with 100 structures](M3BankVillage.png)
![Prior generator at the original settlement coordinates](M3BankBefore.png)
![Revised banks viewed at those same coordinates](M3BankAfter.png)

The geographic comparison uses the same camera focus, not the same settlement. Agents
choose a new hearth at (3660, 7332), rather than (4364, 6740); houses were not moved to fit
the image. These captures precede the separate renderer cell-centre correction below.

The repeated steep cuts came from floodplain carving, not agent earthworks: only 184
edited cells, at most 0.094185 m of earthwork, against 51.945236 m of displacement from
carving. Original generation reproduced the saved bed exactly. Generator 2 retreats newly
cut banks uphill with a minimum-height queue. Each neighboring rise is limited by the
greater of its original steepness and the existing authored talus slope. Nothing is raised;
fixed outlets stay fixed. This is erosional removal, not conserved sediment transport.

In seed 7, columns 450-649 and rows 700-929, maximum orthogonal slope fell from 4.05858 to
0.8500023 m/m; 475 edges over 0.85001 became zero. Broader banks raised p99 slope from
0.36965 to 0.63001: not every slope becomes gentler. The diagonal-valley regression failed
with 20.90 m excess bank rise before the fix, then passed with no-raising, fixed-outlet and
uncut-terrain checks. Existing snapshots retain terrain: the old save's bed SHA-256 before
and after is `4b8a5f80131b6ffb2836593d5b4a0ab05d0c1627c86a5efbb97fa3d386e1ecc9`.
Save schema 219, content API 200 and wire 1.110 are unchanged; generator version is 2.

The changed routes exposed a genuine navigation failure in the unchanged crowded-home
regression. Partial landmark coverage exhausted 600,000 expansions; plain A* found a
1,154-cell route (13,364.904 walking seconds) on the same ground/trails within that budget.
Caching failure stranded residents away from food. `Population::start_walk` now retries an
exhausted landmark search once without landmarks, keeping costs, walkability and the
per-attempt cap. Proven-unreachable trips are not retried. The original test passes with
all five relocated households starting homes, without added food or forced construction.
Worst-case allowance is two 600,000-expansion attempts; successful searches are unchanged.

Terrain-sensitive fixture changes keep functional assertions: agreement carriers have a
worn route within the original 120-minute limit; enclosure fatigue and actual work deadlines
are controlled; resale price lies between production and delivered cost; accelerated fire
fixtures exercise notices under both step patterns; a completed manuscript can coexist with
a new writing session; the levee fixture has a containable 50 cubic metres/second excess
flood; raid views receive an identified report; five founding groups have enough land;
medical checks track all requesting households. No tests were disabled or removed.

`terrain_inspect <snapshot> <output-folder> --compare-generation` exports saved bed,
earthworks, drainage and metadata. Its optional comparison uses the current preset and
never migrates the save. Run via `cargo run --profile dll -p civ-sim --example terrain_inspect
-- ...` from `kernel/`. Native Village checks accept paired `-FocusX`/`-FocusY` coordinates.

The new 1024-square, 8 m-cell seed-7 world reaches 489 residents and 100 buildings after
100 days (125 founders plus 70 immigrant families). Generation took 3.0 s; the run took
73.0 s under concurrent validation. Another 365 days produced 522 residents, 115 buildings
and 487 fields. Mean cost was 1,271 ms/day, p50 1,086 ms, p95 2,837 ms, worst 5,025 ms under
concurrent builds/tests, not a controlled benchmark. Snapshot/digests are under
`recordings/m3-terrain-settlement/seed7-year2/`; log `m3-terrain-village-year2.log`.

Final navigation package: lifecycle passed (`2ee60d7c897048b7aeaa0757451ef70b`), as did the
old 471-person save (`e19668c7cec34b87ae03e3d5ee924815`) and new village
(`3ac28cc41d7d41739135ff204644adb5`), under `recordings/m2-checks/`. The new overview measured
frame mean/p99 8.633/12.693 ms, GPU 5.630/7.133 ms, game thread 2.467/3.913 ms, resident
2,116.3 MiB at 1440p with other checks active. Earlier Spike passed 16.777 square km with
collision/restoration; close village measured 7.372/10.158 ms and 2,202.9 MiB.

Kernel/commons fmt and strict Clippy, commons 31 tests, web build/213 unit tests,
30 browser checks (15 opt-in skips), schema freshness, content and ordinary smoke pass.
The final full kernel suite passed 1,397 tests (three existing ignores). The ten-year rerun finished with nine passes and
one governance invariant failure (river-valley seed 1, laws 386 and 414);
all ten had passed before the navigation fix. Do not treat that earlier run as final approval.
Focused host regressions identified two validator omissions: the entrenched rule for
changing a limit, and valid historical states after repeal/review. Both failed before the
checker fix and pass afterward; deliberately invalid outcomes remain rejected. All 74 host
library tests and workspace strict Clippy pass. The detailed seed-1 rerun passed both presets without reproducing the mismatch.
The subsequent ten-world/ten-year suite and recorded-identity replays isolated the actual council transition bug described below.
No assets were newly sourced or imported. M3 remains incomplete. Angular water, repetitive
valley patterns, bare ground, sparse trees and primitive architecture remain visible gaps.

## November 4 renderer cell-centre alignment - validated slice

The kernel samples heights at cell centres; Unreal placed them at cell corners, offset by
4 m on each axis at this resolution. A known 2-by-2 sloping-raster regression failed in the
baseline package (`89aea21d9cfe469685b636eb24fee447`) before the correction.

A shared Unreal sampler now follows the kernel's half-cell offset and clamped borders.
Terrain vertices sit at sample centres, with added perimeter vertices covering the full map.
PCG bounds, grass coverage and lake/ocean cells include the outer row and column. LODs and
instance budgets remain. Triangle interpolation between vertices still approximates the
kernel's bilinear surface; this does not change authoritative terrain or building decisions.

The corrected Spike passed the known-height regression, centre-vertex/full-map bounds,
collision, foliage updates and restoration on 16.777 square km: frame mean/p99 6.937/11.068 ms,
patch-reader p99 3.649 ms (`2cfa1b81b3274cddaec73d9f0ca05bde`). Lifecycle passed
(`88badb064ad94d3bb432586a8a60e611`). The lived year-2 village passed
(`0a8d0ef4ca1c42d4b5bb9bf3a8d4daa5`): 522 residents, frame mean/p99 6.674/9.072 ms,
GPU 5.379/7.149 ms at 2560-by-1440 under concurrent checks. The construction/failure/repair
diagnostic passed with six roof transforms restored exactly (7.158/9.880 ms,
1,891.6 MiB; `64d1b8f2ddd84e80ab8ee828f51f16a0`). The year-2 close view below passed at
7.185/9.924 ms frame mean/p99, 6.381/8.157 ms GPU and 2,178.7 MiB resident memory
(`f19d477a8fe548c08e85b6740f83dee8`). The old-generator 471-person village also passed
(`091ede727cd04c1c97ae1b5c94fae1fc`, 8.473/11.082 ms). All images were inspected: roofs
remain overly smooth, ground is repetitive and rivers angular. Coordinate agreement alone
is not realism.

![522-person village after another simulated year, with aligned terrain](M3AlignedVillage.png)

## November 4 connected river bends - native checks passed

The old per-segment rectangles left holes at outside bank corners. A synthetic right-angle
reach failed a triangle-coverage check in the packaged baseline
(`060ca18b16b54ee3bb02f50573556e8b`). Shared cross-sections now join the reach, preserving
its kernel centreline and width. Miter extension is bounded at sharp reversals; duplicate
points are skipped. This is presentation geometry, not channel erosion or flood simulation.
Confluences still need shared junction surfaces; broad tight bends can still overlap.

The updated Spike passed the bank-corner, degenerate-input and bounded-join checks plus all
terrain edit/collision/restoration checks (`a253f1a392ae4ca5b6066f9a909a9fdd`):
7.318/11.905 ms frame mean/p99 and 4.510 ms patch-reader p99. The test bend uses 22 shared
vertices instead of 40 duplicated vertices. The 522-person village passed at
6.872/9.375 ms frame mean/p99, GPU 5.350/7.109 ms, 2,128.9 MiB resident memory
(`9a2fba1a97f046ad960c43fc6bee5ce8`). Lifecycle passed
(`265763f8e92743909c6d1e806962ff47`). These are 1440p samples under concurrent validation.
The capture was inspected: gaps are reduced, but the water remains angular and its material
is a simple opaque surface, far from the target references.

![Shared river bends in the lived year-2 village, recaptured with the validated transition fixes](M3RiverJoins.png)

### Resolved long-run failures

The preceding ten-year suite (`m3-governance-final-smoke10.log`) ended with eight passes
and two failures. Coastal seed 4 had no recorded first trail by year one. River-valley seed 2
recorded six present for five eligible seats (law 856, recorded/expected outcome both tied).
The validator correction did not resolve that actual overfull-council case. No thresholds
were relaxed. The production repairs and subsequent passing checks are recorded below.

The logs retain world identities, enabling targeted same-build replays rather than new random
worlds. `civ-host` example `smoke_replay` now accepts preset, seed, 32-hex identity, years and
output directory; it uses the smoke's annual checks and retains yearly snapshots plus trail,
custom-version and election evidence. It does not claim general deterministic simulation.
Current replays (each log under `recordings/m3-smoke-replay-<name>.log`):

- `trail`: `core:worldgen/ria_coast`, seed 4, `2e99b0c56498e69806d3da37d048a8c1`, one year.
- `council`: `core:worldgen/river_valley`, seed 2, `ce83d45a75f7a3d726a5517bc79213d8`, ten years.
- `original-law`: river valley seed 1, `cc5054d941310dc92444458e872cb684`, ten years.

The exact coastal replay has 111 traced segments and a connected route reaching about
1.4 km from its hearth. The old event detector missed it because junctions split nearby
paths into short polylines. A new derived connectivity query follows shared endpoints using
two shortest-path sweeps per nearby component. It measures a conservative route extent,
not the sum of branches or repeated laps; the existing 150 m length and 80 m proximity
thresholds are unchanged. Five new cases cover split routes, short branches, disconnected
paths, unsplit paths and cycles. The split-route regression failed before the change;
all 17 path tests now pass. Wear, routing, saves and trail geometry are unchanged.

Both exact river-valley replays reproduced overfull councils, including the original laws
386 and 414. Their preceding amendments changed nine seats to five while old holders
remained seated. Amendments and seizures now end old appointments immediately when the
seat definition changes; the replacement waits for its own election. Historical votes and
election records remain unchanged. The new nine-to-five transition regression failed
before the fix and passes after it, along with all existing custom/council tests (seven
total). Both ten-year recorded-identity replays now pass; the broader suite and fresh smoke worlds
also pass, as recorded below.
Logs: `m3-council-shrink-baseline.log`, `m3-council-transition-test.log`,
`m3-trail-network-baseline.log`, `m3-trail-network-test.log`.

### Final runtime validation (2026-11-04)

The coastal recorded-identity replay now passes year one with 43 people and 118 traced
segments; no nearby single line reaches 150 m, so this exercises the connected-route
recognition in lived state. Both council recorded-identity replays now pass all ten annual checks, ending with
67 and 54 people respectively and no overfull votes. All ten fresh ten-year smoke worlds
pass (`m3-transition-smoke10.log`). The full kernel suite now includes an exact save/load and continued-state
comparison across the nine-to-five amendment; that regression passes.

The updated kernel DLL/header and Unreal package built successfully
(`m3-transition-dll-build.log`, `m3-transition-unreal-build.log`). Packaged lifecycle run
`cd403ed4ff6141eb9141d71fdcddc05c` passed collision and save/load. The lived year-2 village
run `444a40f9d1bc42c8a6a2b076226843fe` loaded 522 people, 115 buildings and 518 trees at
1440p, zoom 7000. Frame mean/p99: **8.853/11.457 ms**; GPU **6.077/7.637 ms**;
game thread **2.481/4.557 ms**; resident **2107.1 MiB**, 1131 samples. Concurrent tests
were active, so these are observations, not a controlled performance comparison.
The live capture was inspected: simple roofs, very sparse vegetation and opaque blue water
still dominate. Web build and all 213 unit tests, content validation, commons checks and
workspace strict Clippy pass. The browser suite passes **30 tests with 15 existing skips** (`m3-transition-browser.log`);
all **1,405 kernel tests** pass across 101 targets, with three existing ignores
(`m3-transition-kernel.log`). Commons passes 31 tests. Packaged Spike
`e8286ff924144dca9742eab34fffb105` also passed terrain alignment, collision, restored edits,
foliage invalidation and shared river bends: frame **8.118/15.278 ms**, patch p99 **4.948 ms**
under concurrent load (`m3-transition-unreal-spike.log`).

The final overview at zoom 18000, run `a4cbaa1119764605b24c2bf1fb34badb`, also passes:
frame **6.614/9.285 ms**, GPU **5.406/7.137 ms**, game thread **2.016/3.112 ms**,
resident **2148.4 MiB**, 1513 samples. `M3RiverJoins.png` is this latest inspected capture;
the earlier close view and bank comparisons remain above. The village's roofs, farms and
clearance are lived simulation state, not a manually assembled city.

## November 4 water shading and channel stage

The shared water mesh now uses Single Layer Water absorption, scattering and reflection,
with filtered normal ripples driven by reported wind. `build_water.py` hashes its builder
and HLSL source, replaces stale nodes and retains one volume output. This is original shader
code; no additional proprietary assets are imported.

Wire **1.111** appends `Reach.stage_m`. The query derives it from existing Manning hydraulics
and today's `reach_discharges`, the same depth used by boating. The mean-discharge field keeps
its old meaning. Unreal queries at each observed day and on world reload, places each reach
above its centreline bed by the reported stage, and omits zero-depth reaches. An absent legacy
field is -1 and retains the old 8 cm presentation. Saves, content and generator versions stay
219, 200 and 2. No water solver, simulated ripples or floodplain coverage is added.

The initial shader-only comparison exposed the old fixed 8 cm depth. The stage correction
passes query tests for live/dry/legacy flows and packaged geometry checks. A closer view also
exposed a **remaining kernel geometry disagreement**: hydraulic width can extend beyond the
one-cell drainage path classified as river. Houses and vegetation use that narrower land-use
mask. Strict clipping was implemented and tested, but visually rejected: diagonally adjacent
wet cells became separate square patches touching only at corners. That experiment has been
removed, including its renderer-only footprint helper; it is not an accepted shoreline fix.
The final renderer retains continuous ribbons and this known width/land-use limitation.
A shared connected channel footprint is the next priority; do not hide the mismatch with
cosmetic floods, relocate existing buildings, or silently rewrite saved terrain.

Initial stage package evidence (`recordings/m2-checks/`):

- `47ca60520ba04f28a02527630046112c`: Spike passes single-layer shading, reported wind,
  0.75 m wet stage, zero-flow omission, legacy fallback, bends, terrain/collision and restore.
- `f9035cbc0e95491ba00e8e05ae6246df`: year-2 village, 522 people, 115 buildings, 518 trees,
  1440p/zoom 18000. Frame mean/p99 **6.862/9.536 ms**, GPU **5.525/7.316 ms**, 2140.1 MiB.
- `ca92a783c9d94c9ea5be335672a6653a`: same world at (3740,7404), zoom 3500; frame
  **7.917/9.938 ms**, GPU **7.167/8.127 ms**. This view exposed the width mismatch.
- `1d7c59e513f64bfb8d38c41bf45084fa`: packaged collision/save/load passes with 32 people.
- Rejected clipping comparisons: `acafdf9b31e342f98d40753ed60d35af` and
  `52515870194b462ea740f554ca843643`, under `m3-water-footprint-*` logs. Passing geometry
  checks were insufficient: the observed disconnected surface was grounds for rejection.

The final rebuilt package (`m3-water-final-build.log`) was checked again after removing clipping:

- Spike `1c0cae07fe12420da4a1e9cf6586014d`: stage/wind/bend checks and terrain/collision/restore
  pass; frame mean/p99 7.133/10.646 ms, patch p99 3.488 ms.
- Night `6aa2b20e962e4e4790cf3b3ae0138fac`: 31 people living through the night; frame
  7.128/8.942 ms, GPU 6.523/7.436 ms. Captured and visually inspected.
- Lifecycle `bdba4a4811fe4ea98a5193eceeecd4be`: 32 people, collision and save/load pass.
- Village `965aadeb35b64e8ea3fbffa2ae131d35`: 522 people, 115 buildings, 518 trees;
  frame **6.380/8.780 ms**, GPU **5.590/7.389 ms**, game thread **1.746/3.032 ms**,
  2201.9 MiB, 1568 measured frames, 2560×1440 and zoom 18000.

All 1,407 kernel tests pass (three existing ignores, 101 targets), along with strict
fmt/clippy, schema freshness, 31 commons tests, web build/213 tests, 30 browser checks
(15 existing skips), content validation, ten smoke seeds and DLL/header checks.
Logs are `recordings/m3-water-{kernel,clippy-final,fmt,commons,web-build,web-tests,browser,
content,smoke,schema-check,dll-build}.log`; final native logs use `m3-water-final-*`.

![Lived village with kernel-driven water stage](M3Water.png)

![Close view exposing the remaining width and land-use mismatch](M3WaterClose.png)

These are short village observations under concurrent validation, not city-scale acceptance.
The water looks less like opaque blue paint, but coarse shorelines, channel/land-use mismatch,
unjoined confluences and unmodified grassy riverbed shading remain obvious. M3 is incomplete.

Reference: [Epic Single Layer Water documentation](https://dev.epicgames.com/documentation/en-us/unreal-engine/single-layer-water-shading-model-in-unreal-engine),
installed UE 5.8 headers, research 14-14, research 03-02 and ADR-0022 §8.

## Shared channel footprint — 2026-11-04

Work after `44e2f2f7` replaces the disagreement between hydraulic widths and land use with
shared kernel geometry. `civ-world/src/channels.rs` expands bank sections and rasterizes their
triangles with strict cell intersection. Diagonal channels have connected area; edge-only
contact does not claim another cell. Greatest mean discharge owns overlapping channel cells.
Generator 3 applies that footprint only to new worlds, preserving lakes/ocean and every saved
map's authoritative water raster. Fords open/close across the full width. Widened shores attach
to the existing boat graph through wet-cell access trees; access has actual distance/time and
cannot bypass longitudinal current restrictions. Local manoeuvres use still-water paddling
speed, an explicit approximation recorded in ADR-0029 §5.

Wire 1.112 appends `bank_offsets` for zero-tolerance Hydrography queries. Zero tolerance retains
all cell centres, including collinear sections, so the geometry matches the footprint.
Unreal requests those sections and subdivides them without deciding their banks; old hosts
retain the existing ribbon fallback. Save 219/content 200 remain unchanged.

Six shared-geometry tests cover conservative wet cells and physical oblique spans. Boat
regressions preserve paid, contiguous shore access without changing current restrictions.
Bridge plans span all wet deck cells between actual dry banks; mill planning searches through
wide water to reachable shores. Geographic fixtures use real dry connections, existing seeps
and buildable spans rather than altering water to force an outcome. Other repaired fixtures
retain their causal assertions: eligible activity ages, observed wear rather than spare-tool
counts, same-save knowledge counterfactuals, and political reviews on distinct days.

### Shared-channel validation and time-accounting follow-up

The final package shows a lived generator-3 village with **479 residents and 102 buildings**.
Some roofs are incomplete because construction is incomplete in the kernel. Dry-bank bridge
spans and reachable mill banks now work with the wider channel. Generator-1/2 terrain, water
and earthwork exports remain byte-identical to pre-change exports after loading.

![Shared kernel riverbanks beside the lived village](M3Channels.png)

![Construction stages and the remaining angular bank/ground-cover limitations](M3ChannelConstruction.png)

The final 1440p overview (`f4026c90b1bd414fa394421d5ff1a297`) measured frame mean/p99
**7.660/10.998 ms**, GPU **5.596/7.042 ms**, game thread **2.326/3.861 ms**, render thread
**7.637/10.729 ms**, 1,307 samples and 2,238.7 MiB resident memory. Other validation was running;
this is not an isolated performance comparison or city-scale acceptance. Packaged lifecycle,
night, bank/land-use, terrain-edit and collision checks pass. No new external assets were added.

Ten worlds each lived ten years and passed (`m3-channel-smoke10-final.log`). Stocks and seasonal
demand are green in all ten; inequality is amber in all ten; workshop-size grading is green
in six and gray in four with too few workshops. The browser suite passes 30 checks with 15
existing opt-in skips. Commons, web build/213 unit tests, schema freshness and content pass.
The final full kernel run passes **1,420 tests**, with three existing ignores across 101 targets
(`m3-channel-kernel-rest-final.log`). Final strict Clippy, DLL/header, host and package pass.
The browser household-resolution check also passes against the final rest-accounting host.

An isolated CPU run loaded the same day-100 snapshot and lived another 30 Detailed days:
**24.2 s total, 807 ms/day mean, 718/2,030 ms p50/p95**, 2,036 ms worst day. Population grew
479 → 483, buildings 102 → 107, fields 248 → 254. It averaged 72 route searches and 0.1 million
route cells per day; the snapshot saved successfully. This is a village baseline, not a
before/after speed claim (`m3-channel-village-isolated.log`).

**Optional household resolution remains an open consistency limitation.** Whole-activity
rounding could schedule work outside its block, consuming unreported lamp fuel. The corrected
budget exposed unused minutes missing from the aggregate time account, while the observer
labelled all leftover time as eating. It now reserves only meal time and records/displays the
rest. A regression first failed at 191 displayed meal minutes against a 75-minute allowance;
it now checks the meal limit and agreement between recorded and displayed rest. Six lamp
and nineteen resolution tests pass, including exact mid-run save/load and time slicing.

Gate C compares two worlds, five runs of a year in each resolution. Every run passes invariants.
The isolated baseline includes current channel geometry with the old rounding implementation;
it also fails the unchanged gate. Final differences from Detailed are:

| Measure | River valley | Ria coast | Gate result |
| --- | ---: | ---: | --- |
| Work | +1.7% | -1.1% | Pass |
| Leisure | -1.0% | -0.9% | Pass |
| Sleep | +1.3% | +1.7% | Pass |
| Walking | -15.7% | -19.0% | Fail |
| Food | -4.0% (just beyond limit) | +4.7% | Fail |
| Harvest | -9.3% | -3.4% | Valley fails |
| Gini | +7.6% | +38.3% | Coast fails |

People, materials and roofed households pass. No tolerance was widened and household resolution
remains opt-in, as required by ADR-0032 and the existing time-boxed DI limitation. The record
is `m3-channel-gate-c-{baseline,final,rest}.{log,json}`; `final` is the intermediate budget-only
run, and `rest` is the final accounting repair. These fixes do not finish Gate C or M3.

## River-cell bed materials — 2026-11-04

A transient G8 texture now carries the kernel river classification to the terrain material.
Texel centres align with kernel cell centres, with clamped bilinear sampling across one cell;
terrain mesh LOD cannot widen or move the classification. It uses 1 MiB at the displayed
1024² raster limit and is uploaded when water data arrives. Changing/loading worlds disables
the previous map. Only river cells choose gravel: this includes dry reaches, but does not
assume that lake/ocean floors share that composition. Nothing alters the kernel or collision.

Poly Haven's [River Small Rocks](https://polyhaven.com/a/river_small_rocks), released under
[CC0](https://polyhaven.com/license), supplies 2K color, normal and roughness with a 2.9 m
physical repeat. The existing asset pipeline verifies source/prepared checksums and cooks
it into `/Game/Terrain`; provenance and limitations are in `art/terrain/README.md`.
No installed-game assets were added. This is surface illustration, not sediment simulation.

![Lived settlement with river-cell surface materials](M3RiverbedVillage.png)

![Same river focus as the previous grassy-bed diagnostic, now using gravel](M3RiverbedClose.png)

The close comparison uses focus 3740,7404, zoom 3500 in the same day-100 saved world as
`1940b9e57b284506a7d5f94cafb5468b`. The grassy bed is replaced visibly, with a gravel collar
following conservative river cells. Water still looks like an angular ribbon above largely
flat ground. The overview and README concept comparison show how much remains: believable
bank relief, connected confluences, richer ground coverage, architecture and inhabitants.
This is a modest material improvement, not photorealism or completion of M3.

| Packaged check | Run | Frame mean/p99 | Result |
| --- | --- | --- | --- |
| Terrain/riverbed | `29c0fb2b74294b4ab99c93f4e73992c4` | 7.152/10.966 ms | 3,902 river cells and 258,242 dry cells match; material binding, stage, edits/collision/restore pass |
| Lifecycle | `dc1b28a2ea684ce08cfdd935bd7f28d9` | Not timed | River map rebuilt after load; 32 people, collision and exact saved clock retained |
| Winter | `9d70f09409904201920157b6045b66ee` | 9.675/11.541 ms | 35 people, 38 fields; kernel snow line 0 m and full dormancy retained |
| River close-up | `270f560f8db34e7db506425634aa3630` | 6.203/7.807 ms | 479 people, 102 buildings, 1,613 samples, 2,302.8 MiB |
| Village overview | `7dd6aaea352740adbd45971d616232d1` | 6.391/8.632 ms | 479 people, 102 buildings, 1,566 samples, 2,285.4 MiB |

All captures use 2560×1440 on the RTX 4070 Ti. Overview GPU mean/p99 is 5.702/7.256 ms;
game thread 1.775/3.196 ms; render thread 6.376/8.398 ms. No competing validation job ran
during these captures. Previous overview measurements were concurrent, so this is not a
claimed speedup. These short village observations do not establish city-scale performance.
Build/staging/native logs are `recordings/m3-riverbed-{stage,build,spike,smoke,close,village,winter}.log`.
The kernel/commons/web validation above applies unchanged to this renderer-only slice.

## Channel relief and a second lived year — 2026-11-04

The gravel capture exposes an underlying terrain problem: the floodplain pass creates broad
flat valley floors, without separate channel-bed incision. The extended `terrain_inspect`
example exports `channels.json` with kernel banks and hydraulic stages. Run
`python tools/inspect-channel-relief.py <export folder>` to measure base terrain at dry banks
one cell beyond both edges. In the generator-3 day-100 seed-7 village, 1,484 resolved sections
have median lower-bank relief **0.013 m** versus **0.494 m** mean stage and **1.495 m** bankfull
stage. Mean stage exceeds that bank in **95.7%** of samples. This excludes samples falling
in another water cell at confluences; it is not a flood-area prediction.

The generator-4 pass lowers a broad
channel bowl within flow-derived width, with the content depth/width prior 0.1. Fixed outlets,
subsea ground and retained deep-basin floors are protected. The existing bank-retreat slope
constraint is reused; final hydrology then determines actual drainage/lakes. Old saves are
loaded unchanged. Optional `channel_depth_ratio = 0` (also omission in older presets)
disables this initial incision. It adds no live sediment or erosion simulation.

The first outlet regression failed because rounded segment caps extended upstream incision
past its endpoint. Restricting cuts to their longitudinal cross-section interval fixes it;
all 70 world tests and 72 content tests now pass (`m3-channel-relief-targeted-final.log`).
The first new 100-day world ran (384 people, 83 buildings), but median lower-bank relief was
only 0.561 m and mean-stage exceedance remained 45.4%. That prototype is preserved in
`recordings/m3-relief-settlement/seed7`; it is not accepted. Inspection found that channel
incision preceded shallow artifact-basin filling. Moving it after filling did **not** change
relief (second prototype `seed7-v2`, one day; export `m3-channel-relief-after2`). The hypothesis
that this order alone erased the cuts was not supported. A second mismatch was found:
incision used erosion-stage routing with different jitter/basin rules from final hydrology.
The current pass consumes the final receivers, catchment areas and water classes directly.
All 70 world tests passed (`m3-channel-relief-route-tests.log`), but the third prototype
still measured 46.1% exceedance. Instrumentation then found the main defect: reach extraction
used a junction's **combined** catchment as the upstream tributary's flow. A roughly 0.29 m
stream was reported as 15.65 m wide, with a corresponding inflated stage. The bed incision
correctly used its local catchment. The asymmetric confluence regression reproduced this
(`m3-channel-relief-confluence-red.log`); extraction now uses its own last cell's flow,
keeping the junction endpoint only to connect geometry. Generator 4 covers this correction
as well as incision; old saves retain their stored reaches.
The fourth prototype (`seed7-v4`, one day) has **724** resolved sections with two dry-bank
samples: median low bank **1.553 m**, mean stage **0.518 m**, bankfull **1.568 m**; only **1/724**
sampled banks lies below mean stage. Counts differ because corrected tributaries no longer
meet the one-cell-width diagnostic threshold. This is not a flood-area or hydraulic calibration
claim. The old generator-3 village's bed, water, drainage, earthworks and exported reaches
remain byte-identical (`m3-channel-relief-oldsave-comparison.log`). The regression is now green,
world/content tests and strict Clippy pass; DLL/header pass. Web build/213 tests and commons
fmt/clippy/tests pass. The 100-day world reaches 471 people, 103 buildings and 238 fields.
All ten ten-year smoke worlds pass (`m3-channel-relief-smoke10-final.log`). The built native
package passes village, close, lifecycle and terrain edit/collision/restore checks (IDs below).
The matching close capture now shows gravel shoulders instead of the old hard rectangular
water edge, but bends/joins, sparse scenery and repetitive architecture remain conspicuous.
The new overview is not a city-scale or photorealism claim.

The initial full sweep returned 1,396 passes, 27 failures and three existing ignores.
Investigation found one real save/resume defect: a restored walker could reach a saved bridge
before the derived facility index was rebuilt. Scheduling the next crossing now refreshes
that index. The first 60-minute cart continuation previously diverged in clock/events/places/
traffic; exact continuation now passes. Final package and DLL include this correction.

The other failed scenarios depended on accidental generation/timing prerequisites. Their
assertions remain intact: fixtures now establish seasonal cashflow near harvest, reachable
worksites, demand beyond existing stock, usable techniques and observed input sources,
actual roofed storage before flood losses, and the intended law/listener identities.
Occupation uses 60 founders against 30; the construction-policy fixture exposes construction
agenda topics. The levee fixture uses a three-day moderate pulse after storage exists:
its single-event refusal and repeated-loss payback checks remain. Production combat,
economic and policy parameters were not tuned to make these tests pass. All 118 targeted
scenario tests pass, followed by the full **1,423-pass, zero-failure, three-ignore** run.

A browser fixture also assumed a law must exist after 300 natural days; this world had none.
`government_world` now reproduces the existing polity test's shortage: fixed identity,
95 lived days, food reserves removed, deliberation temperature 0.05, then at most 30 days
for residents to propose and decide. It writes no proposal or vote itself. This is explicitly
test scaffolding, not a lived showcase or production preset. The browser retained all history,
stance and panel assertions and passes (24 attending adults; 15 for, five against).

### Final package and lived evidence

| Check | Evidence folder under `recordings/m2-checks/` | Result |
|---|---|---|
| Lifecycle | `2976ae7f114b4ef6b614e35993e0d676` | 32 people, collision and save/load pass |
| Night | `90ecfc54cd784343890ac56844882747` | Running night village passes |
| Terrain/edit/collision/restore | `ca80eccec2294bfdab3d1682a0993b25` | 16.777 km², frame mean/p99 7.356/12.087 ms |
| Day-100 village | `a3b687b0b5e54d05b03d345a8f129084` | 471 people/103 buildings, 7.924/10.933 ms, 2048.8 MiB |
| River close | `b1d227d163f84f7e98e3739c0b81f262` | 6.314/8.667 ms, 2067.9 MiB |
| Day-465 village | `a3bd398a04d14f1db3b5556ff0878f4e` | 496 people/114 buildings, 6.694/8.985 ms, 2051.5 MiB |

All use 2560×1440 on the RTX 4070 Ti while other validation runs. Day-465 game/render/GPU
mean/p99: 2.252/3.443, 6.682/8.799 and 5.232/6.907 ms, 1,494 samples. These are limited
village observations, not isolated benchmarks or city-scale acceptance.

The 1024² seed-7 world starts with 125 founders and 70 added families, then receives no
further interventions in this continuation. An additional 365 days grows it from 471 people,
103 buildings and 238 fields to 496/114/529. It takes 316.8 s (868.1 ms/day; p50/p95
756/1646 ms), with concurrent validation. The later capture confirms that most initially
open roofs completed through household work; new unfinished structures remain.

![Construction after 100 simulated days](M3ReliefConstruction.png)
![The same view after another year of household work](M3ReliefVillage.png)
![Final channel relief and gravel shoulders](M3ReliefClose.png)

Against the README concept, terrain is still almost uniformly bare, vegetation sparse,
architecture repetitive and inhabitants very simple. Close banks remain angular, riverbed
texturing repeats, and grass patches form visible patterns. This slice improves physical
agreement and validates continued settlement life; it does not establish photorealism.
No additional game-derived assets were imported. M3 remains incomplete.

Logs: `recordings/m3-channel-relief-acceptance-{kernel,content,smoke,dll,unreal,lifecycle,night,
spike,village,close,year2}.log`, `m3-channel-relief-final-{clippy,web,browser}.log`,
`m3-channel-relief-government-browser.log`, `m3-channel-relief-smoke10-final.log`, and
`m3-channel-relief-year2.log`. Final browser sweep: 29 pass, one paths-test failure,
15 opt-in skips. That assertion treated a nonzero plan revision as a visible plan count;
a rejected/ended plan legitimately has a revision and no visible geometry. It now pauses
and compares rendered plan identities directly with a second kernel query. Three independent
repeats pass (`m3-channel-relief-paths-browser.log`); the other 29 passed in the final sweep.
The subsequent web build/type check passes. No browser failure remains unresolved.

## Woodland at settlement scale — 2026-11-04

The old 300 m resident circle and 320 m camera cull removed woodland from elevated settlement
views. The new renderer keeps a default 600 m region about the ground focus, expanding with
zoom to 1000 m. A stable 10 m world grid bounds traversal to at most 40,804 candidates;
nearest qualifying candidates fill a shared 8000-tree default budget. The same two Nanite
ISM pools receive batched transforms. Water, baseline woodland, building plots and progressive
field clearing remain authoritative; no new ecological/resource state or per-tree actors exist.
Cull distances include the camera's offset from its ground focus. Moving or zooming refreshes
the view; roof progress, wear and crop changes with identical clearing footprints do not.

`tools/test-unreal.ps1` now accepts `-WoodlandBudget` (0 or 256–16000) and `-WoodlandRadius`
(150–1000 m). Equivalent console variables are `tce.WoodlandMaxInstances` and
`tce.WoodlandRadius`, applied on the next foliage refresh. Instance caps prefer nearby trees,
so reduced quality can shorten visible coverage; this is a rendering budget, not deforestation.

| Native check | Evidence folder | Result |
|---|---|---|
| Default terrain probe | `2215891b5d684f12bb1cef905fd26ca4` | 6771 trees, 6579 shared after a 32 m shift; identical transforms, restored count, habitat/clearing/roots pass; frame mean/p99 9.506/15.044 ms |
| 1000 m radius, 256 trees | `5f86d9a4a8d04e22afe7aacf4447f212` | 40,401 cells visited, 15,268 qualifying candidates, exactly 256 retained; 200 shared transforms; terrain/collision/restore pass |
| Disabled trees | `a81e0195e6f746a9bf122f91e3c2ea23` | Zero traversal/candidates/instances; terrain/collision/restore pass |
| Lifecycle | `fa21d9422a6d4b56b146a33f6b01ca8a` | 32 people, collision and save/load pass |
| Wide village before | `12a35a611cd643de808f74e565e29456` | 104 resident trees; frame mean/p99 5.608/7.369 ms; GPU 4.426/4.957 ms; 2055.8 MiB |
| Wide village after | `8b46ef203b1a4f2dadcc97aaee6ac14e` | 2108 trees; frame 5.762/7.675 ms; GPU 4.871/5.464 ms; 2052.6 MiB |

The matched village views use the day-465 snapshot, focus 7004,2804, zoom 45000, 2560×1440.
No competing validation job ran. Each received five building updates; foliage refreshes fell
from nine to five. After: 1736 timing samples, game/render mean/p99 1.907/3.092 and
5.752/7.546 ms. These are short observations, not statistical or city-scale benchmarks.
The woodland timing log includes the shared field refresh; frame/GPU timings are separate.

![Previous resident range at the same wide view](M3WoodlandRangeBefore.png)
![Wider habitat-driven woodland in the same lived world](M3WoodlandRange.png)

The forest is now visible, but pale foliage, regular spacing, abrupt habitat boundaries,
uniform tan ground and repeated simple houses remain far from the README concept. No
new assets were added: the existing CC0 fir palette is reused. Individual tree ecology,
species variation, seasonal woodland shading and realistic far-ground coverage remain open.

Unreal build/cook/package and the checks above pass. Kernel, schema, content, saves and web
runtime are unchanged, so the preceding full Rust/commons/web gates apply. Logs:
`recordings/m3-woodland-range-{build,spike,budget,disabled,lifecycle,before,after}.log`.

## November 4 woodland material fidelity and snow

The source fir Blender graph disables specular reflection. The Unreal importer previously
left the engine default. Restoring zero specular makes a small visual difference; it does
not solve pale canopies. The original diffuse map is dark muted green and its imported
sRGB/roughness/normal connections are correct. The broad tan ground reflects the existing
dry-grass scan; the previously rejected Leafy Grass scan was not reintroduced.

Fir bark, branches and needles now receive the same kernel snow line as terrain and roofs.
Four shared dynamic materials serve eight slots across the two instanced mesh pools.
Altitude and face slope select snow color/roughness, with transmission reduced under snow.
Evergreens remain green outside snow; grass dormancy is not applied to trees. This adds no
kernel state, per-tree actors or geometry updates. Snow thickness, accumulation on individual
branches, loading, melt geometry and tree ecology remain unimplemented.

| Native check | Evidence folder | Result |
|---|---|---|
| Winter woodland | `510c6f6ffecb43bba23f253697c33311` | 35 people, 6 buildings, 6777 trees; all 8 slots match snow line 0 m; frame mean/p99 10.371/12.326 ms; GPU 9.892/11.126 ms; 2489.5 MiB |
| Summer woodland | `36d773fc1e3a4c51bf4d2f8e9531ce0d` | 31 people, 927 trees; all 8 slots match no-snow sentinel; frame 7.036/8.995 ms; GPU 6.529/7.817 ms; 2038.4 MiB |
| Same day-465 village | `45f18f6226e142b8b1f09c78d71823b6` | 496 people, 114 buildings, 2108 trees; frame 5.795/7.521 ms; GPU 4.866/5.489 ms; 2135.6 MiB |
| Terrain probe | `f5d6cae3e877465e9e90664d6695c758` | Material binding, camera-stable trees, habitat/clearing, terrain/collision/edit/restore pass; frame 9.494/14.215 ms |
| Lifecycle | `a8dc2fae11dc4a13a0f404d5a0f3cd02` | 32 people; collision and save/load pass |

All are packaged 2560×1440 runs on the RTX 4070 Ti without a competing build/test. Winter
has 966 timing samples, summer 1423, village 1727. The village repeats the previous saved
world/focus/zoom; seasonal views are separately lived seeds and are not controlled population
comparisons. All captures were visually inspected. Snow on branches is now consistent with
the reported winter; flat snow, pale summer foliage, hard shadows, sparse understory and
simple architecture remain substantial gaps against the concept. M3 is still incomplete.

![Winter woodland reads actual kernel snow](M3WoodlandWinter.png)
![Updated package in the same lived village](M3WoodlandWeatherVillage.png)

Unreal editor/game build, shader generation and cook/package pass after correcting a C++
`TObjectPtr` type deduction error. Final logs: `recordings/m3-woodland-weather-build-final.log`
and `m3-woodland-weather-{winter,summer,village,spike,lifecycle}.log`. The specular-only
comparison remains under `m3-fir-specular-*.log` (before folder
`562c1f7d39e4449082aa7f70612c7ef1`, after `aaccfd3bb7554a2ba3f195e736636015`). Kernel,
commons and web source are unchanged; their preceding full gates apply. No new game or
CC0 source assets were added; only existing shared material packages changed.

## November 4 opt-in atmospheric lighting experiment

`-TCEAtmosphericLighting` (test tool `-AtmosphericLighting`) compares physical daylight
scale and a live sky capture with the existing default fixed-cubemap rig. The candidate
uses a 120,000-lux sun above the horizon, a 128-pixel sky capture with engine time slicing,
the existing 0.15-lux moon as atmosphere light 1, and EV100 histogram exposure -4..15.5.
No kernel or asset state changes. The native atmosphere actor replaces manual component
registration; the test tool now verifies its registration, visibility and render state,
and verifies real-time sky capture for the opt-in path.

The first daytime image visibly warned that cached lighting would clip at exposure 14.2.
The installed UE source documents cache pre-exposure EV 8 as covering roughly -4..16;
the project now sets that value rather than hiding the warning. A corrected capture has
no warning. The first night floor (-2 EV) was too dark; -4 makes people and ground readable.
Daytime canopy contrast remains hard. **The candidate is not promoted to default.**
At this stage accelerated-time adaptation was unverified. The existing fixed moon/twelve-hour solar
path, missing cloud attenuation and coarse world-edge backdrop remain limitations.

| Check, all 2560×1440 | Evidence folder | Frame / GPU mean and p99 (ms) |
|---|---|---|
| Candidate summer, final actor/range | `82256f135aaf4c0989fa0348bb4efa18` | 7.069/9.024; 6.547/7.806 |
| Candidate night, revised exposure | `a16ab0017ae44b818f3e88f74135f988` | 6.026/7.731; 5.403/6.037 |
| Candidate winter, final | `114b5fe4b9524bd0b400c410360bba64` | 10.352/12.604; 9.857/11.059 |
| Default same day-465 village | `1c34126b167441199152a2ca7163b060` | 5.750/7.390; 4.905/5.518; 496 people/114 buildings/2108 trees |
| Default lifecycle | `8da66a8f05374f27aec8bdd9bb99b431` | Collision and save/load pass, 32 people |

No competing build/test ran; these are short observations, not benchmark conclusions.
The candidate images were inspected. The final package built/cooked successfully in
`recordings/m3-atmosphere-range-build.log`; logs `m3-atmosphere-actor-{woodland,night}.log`,
`m3-atmosphere-final-winter.log`, and `m3-atmosphere-legacy-{village,lifecycle}.log` retain
checks. Earlier rejected exposure/cache trials are under `m3-atmosphere-experiment-*` and
`m3-atmosphere-range-woodland.log`; do not mistake their functional pass markers for visual
acceptance. Kernel/commons/web remain unchanged from their preceding passing gates.

![Experimental night exposure, not the default lighting](M3AtmosphereNightExperiment.png)

## November 4 weather-driven ground and solar-cycle evaluation

The shared terrain material now receives the existing `DayWeather` soil-water share, daily
precipitation and mean temperature. Porous ground darkens with regional soil water; exposed
mineral surfaces respond to warm precipitation. Grass soil, litter and rock retain different
bounded roughness responses. Snow overrides these responses. The detailed curves and
limitations are in [terrain provenance and pipeline](../../art/terrain/README.md).

This is regional surface presentation, not a new hydrology solver, per-cell moisture map,
farm water balance, instantaneous rainfall, puddle system or improved source scan. All terrain
tiles share one dynamic material; weather updates add three scalar writes, no actors, texture
uploads or geometry rebuilds. Kernel, wire, content and save formats are unchanged.

The comparison loads the identical lived seed-12 snapshot at minute **229764**, paused at
13:24, with 32 people, six structures and 927 trees. The default lighting rig and camera stay
the same. Soil saturation is **0.9590**, daily precipitation **6.755 mm**, mean **17.880°C**.
All 64 terrain tiles bind the reported values. Ground darkening is visible but modest; the
uniform tan source surface, bare understory and coarse river bends remain substantial gaps
against the README concept image. This does not establish photorealism.

![Before: identical saved world without wet-ground response](M3GroundWeatherBefore.png)
![After: shared terrain responds to reported soil water and daily weather](M3GroundWeather.png)

| 1440p paused same-state view | Frame mean / p99 ms | GPU mean / p99 ms | Samples |
| --- | --- | --- | --- |
| Before ground weather | 6.266 / 8.143 | 5.673 / 6.797 | 1597 |
| Ground weather | 6.317 / 8.621 | 5.726 / 6.873 | 1584 |

No build or other validation ran during these observations. They are short observations,
not a statistical performance claim. Raw evidence is under
`recordings/m3-ground-weather/{before,after}`. The source is
`recordings/m2-capture/875c2e6a811747938a36b148d1571259/worlds/living-valley-61964873/g0000000003-manual.tcesave`.
`test-unreal.ps1 -Scenario Village -Snapshot <save> -FreezeSnapshot` now also checks that
an exact large-village snapshot has not advanced, retaining its ≥200-person requirement.

The opt-in lighting experiment was recorded through **1760 simulated minutes** in 110 real
seconds at 10×, from minute 229818 to 231578. This crosses dusk, night, sunrise and the next
afternoon in a normally running 32-person world. The 2696 captured frames show changing
activities and household stores. No cached-lighting exposure warning recurs, but low-angle
sunlight makes the canopies too bright; evening adaptation also becomes very dark before
recovering. **Keep atmospheric lighting opt-in.** This is a tested limitation, not acceptance.
At 600× the kernel reports whole-day steps, so that run cannot test a continuous solar cycle.

![Experimental sunrise exposes overly bright fir canopies](M3AtmosphereSunriseExperiment.jpg)

Reproduce with `tools/capture-unreal-demo.ps1 -Scene Lighting -Rate 10 -CaptureSeconds 110
-TimeoutSeconds 360 -AtmosphericLighting -FFmpeg <installed encoder path>`. The tool validates
the encoder before launching, preserves the native log before encoding, and keeps experimental
videos in an isolated ignored run directory. This run is
`recordings/m2-capture/69d84010d13343979f9c4428d09e2fd4/lighting.mp4`; the native log ties each
image to elapsed wall time and reported kernel minute. Screenshot readbacks make its frame
times unsuitable for performance acceptance. No new assets were extracted or downloaded.

Final package/build: `recordings/m3-ground-weather-final-build.log`. Native checks:

| Scenario | Evidence under `recordings/m2-checks/` | Result |
| --- | --- | --- |
| Winter woodland, 35 people / 6761 trees | `695dbd1abb0c448c84707f8a7acd3cc8` | Weather binding and snow precedence pass; frame mean/p99 9.691/11.556 ms, GPU 9.214/10.475 ms |
| Terrain edit/collision/restore | `4faabf9cb07242488067ef9a99b76a6f` | Pass; frame mean/p99 9.531/13.544 ms, patch p99 3.064 ms |
| Frozen lived village, 496 people / 114 buildings / 2109 trees | `2c5079a0d61d49c28b0d2fc1b03be591` | Minute 754920 retained; 256 tiles match weather; frame mean/p99 5.740/7.456 ms, GPU 4.864/5.128 ms |
| Six-design construction/damage/repair diagnostic | `6e9fcec094a5431f951252d3a76887da` | Exact restoration and both material-weather checks pass |
| New world/collision/save/load | `5b47fa693dd743edb8b324e829caba28` | Pass, 32 people |

The first construction fixture failed strict save validation: its manually placed grid
extended beyond the current generator's map edge (`dc4e2e5ae43e4b53831ecbb89f0d80f1`). The
fixture now computes all roof-inclusive plot bounds and translates the array inside the map,
retaining every design and refusing an array too large to fit. This seed needs a -3317 cm X
shift. Validation was not weakened. The native assembly probe also now emits the material
checks the wrapper already expected. These are diagnostic repairs, not new agent behavior.

Rust formatting and workspace/all-target strict Clippy pass. Both PowerShell tools and the
Python importer parse; the material compiles/cooks and runs. Earlier full kernel/commons/web
gates remain the verification for unchanged production simulation and observer sources;
only this standalone Rust fixture changed. The native lifecycle check ran alongside Clippy,
so it supplies functional evidence only. Performance rows above ran without competing jobs.

## Site-constrained homes and architectural observations — 2026-11-04

The household planner previously tried its preferred home and, for framed designs, taller
alternatives with no loss of floor. When none found ground, it stopped even if a smaller home
could still accommodate its people and goods. It now tries up to four smaller footprints of
the same known program, from larger to smaller and including the smallest sufficient one.
It preserves the existing coverage of actual living/storage needs, labour/time affordability,
and the 25% floor gain required for replacement homes. Successful preferred designs are
unchanged. The bounded search can still miss feasible combinations; it is not an optimizer.

The result is an ordinary saved building specification, expanded by the existing grammar and
constructed with the existing materials, deliveries and labour stages. No Unreal-only design,
new knowledge, completed building asset or additional save state was added. This is not an
extension/renovation implementation. Pure tests cover round and framed alternatives, storage
shortfalls, cost and replacement limits. A constrained occupied-plot fixture exercises the
real household planner and begins its smaller home at stage zero; saved authoritative sections
remain identical after loading and after a further day. The fixture supplies resources and
claims explicitly and is not evidence of unassisted natural adoption.

`bench_village --architecture` now prints each building program's household knowledge count,
actual buildings, completed structures, ruins and designed floor at the start and each reporting
window. It includes public programs as well as households' home/store/workshop programs;
knowing a technique does not imply that every household can commission a public building.
An `architecture_site` line gives the oldest existing building's id, stage and camera focus
for each occupied program, so the observed structure can be inspected directly. The flag
introduces no knowledge, materials or buildings and is off by default. For example:

```powershell
unreal/Intermediate/Kernel/dll/examples/bench_village.exe --load <snapshot> --days 365 --window 90 --architecture --save-to <new-output-folder>
```

The old-build baseline lives the saved day-465 world another 730 days: 496 people/114 homes
become 528 people/124 structures. It contains 123 huts (122 finished) and one naturally
commissioned, unfinished 72 m² hall at stage 3, id 2299, focus 7004,2850 metres. Three
households know framing, but no private longhouse, granary or workshop appears. This is
evidence of existing civic construction, not an outcome attributed to the new fallback.
The 882.4-second run overlapped compilation and tests; its 1,208.7 ms/day average and
11,028 ms worst day are not controlled performance comparisons.

Baseline evidence is under `recordings/m3-architecture-lived/`; the final snapshot is
`seed7-day1195/g0000000001-manual.tcesave` at minute 1806120. The updated package loads it,
advances a further day and observes 528 people, 124 buildings, 1,988 trees and 4,075 leafy
crop patches. Village check `c9fe595633504efdb434d31745f90cb4` passes; under concurrent
validation, frame mean/p99 is 7.717/22.021 ms, GPU 6.557/8.989 ms, resident memory
2,230.9 MiB at 1440p. Sparse ground, pale trees, repetitive huts and overly broad bare-field
surfaces remain conspicuous against the README concept. This is not photorealism acceptance.

![The lived fourth-year settlement and its unfinished hall](M3FourthYearVillage.png)

A closer live view at the report's hall focus (zoom 2500, yaw -20) confirms partial roofing,
exposed members and construction scaffolds. Check `56e3a000a9c2464c915efe662ffeb822` passes
with 528 people/124 buildings; frame mean/p99 8.364/10.956 ms and GPU 7.702/9.388 ms under
concurrent validation. The regular, sparse grass clumps, featureless ground and simplified
roof surfaces remain obvious visual weaknesses. Both this run and the six-design check
eventually exit normally without a forced stop, despite long post-log shutdowns.

![Naturally commissioned hall with its roof still being assembled](M3LivedHall.png)

The updated package also passes lifecycle/collision/save-load (`f9478f926c98407ea608f1dccc135e31`)
and six-design construction/condition restoration (`3d521cab96984cb8bbb8a3164773d568`). The latter
exits cleanly but has a delayed shutdown under concurrent validation. An ordinary day-465
village advanced one day by the old and new planners has identical hashes for all 64 saved
sections (`recordings/m3-small-home-digest-{before,after}.log`). A further comparison from
the day-1195 snapshot retains identical hashes over ten lived days as well
(`recordings/m3-small-home-ten-days-{before,after}.log`). These are correctness comparisons;
their overlapping background work makes their elapsed times unsuitable for speed claims.

Final acceptance passes kernel fmt/strict all-target Clippy, 1,426 tests with three existing
ignores across 101 targets, commons fmt/Clippy/31 tests, web build/213 tests, content validation,
ten short smoke worlds and all ten ten-year worlds. The latter grades stocks and seasonal
demand green in all ten worlds, inequality amber in all ten, and workshops nine green/one
amber. No schema or interface changed; browser tests were not rerun for this planner-only
change. Acceptance logs use `recordings/m3-small-home-*`.

After other validation jobs finished, frozen-snapshot check
`eaebb2b01d5d434f8e736dd7d6d13190` preserves minute 1806120 and passes with 528 people,
124 buildings, 1,988 trees, 4,075 leafy crop patches and 256 terrain tiles at 1440p. Frame
mean/p99 is 7.396/10.333 ms, GPU 6.409/8.375 ms, resident memory 2,100.5 MiB. This measures
a short paused view of a larger village, not running city-scale acceptance. The wrapper
finishes normally in 32.129 seconds; the long post-log shutdown seen during concurrent
validation does not reproduce in this check.
No new assets were extracted, imported or licensed in this work unit. M3 remains incomplete.

## Ground-cover patches and temporal fade — November 4

The existing CC0 Grass Medium 01 kit now forms stable, spatially varied patches instead
of almost uniform scatter. Smooth 7 m and 23 m presentation fields correlate density and
scale; the kernel's water, woody habitat and clearing still constrain placement. These
fields do not simulate fertility, biomass, individual plants or regrowth. Larger patches
are excluded using their rotated mesh bounds plus the maximum wind bend. No actors,
kernel state, generation version, saved state or asset sources were added.

The material uses Unreal's `DitherTemporalAA` function to fade coverage over 25–65 m,
preserving the source blade silhouette. See Epic's [masked material example](https://dev.epicgames.com/documentation/en-us/unreal-engine/stylized-rendering-materials?application_version=4.27)
for the general technique; the actual UE 5.8 function and cooked result were checked here.
The source-hashed importer regenerates its five shared vegetation materials. An attempted
cleanup of old generated nodes hit an Unreal `!IsRooted()` assertion in the commandlet;
that optional cleanup was removed. The established import path succeeds. Unused old graph
nodes remain an importer maintenance limitation; no engine assertion was bypassed.

The comparison uses the same snapshot, minute **1808011**, focus **7004,2850**, zoom **2500**,
yaw **-20**, and default lighting at 2560×1440. It has 528 people, 124 building plots and
720 field plots. No concurrent build or simulation benchmark ran during either measurement.

| Version | Grass instances | Frame mean / p99 | GPU mean / p99 | Resident memory |
| --- | ---: | ---: | ---: | ---: |
| Before | 12,000 | 8.269 / 9.923 ms | 7.697 / 8.831 ms | 2,111.0 MiB |
| Patches and temporal fade | 7,572 | 8.046 / 9.586 ms | 7.458 / 8.502 ms | 2,171.6 MiB |

These short observations show similar frame cost, not a general speed or memory claim.
Patches and the softer distance boundary are visibly better; thin distant grass still
stipples, and the repeated tufts, tan ground, simple roofs and inhabitants remain far from
the concept target. Terrain conformance is per patch rather than per blade.

![Before: almost uniform ground cover](M3GroundCoverPatchesBefore.png)

![After: patches with size variation and a softer fade](M3GroundCoverPatches.png)

![Final live ground-cover close-up in the 32-person seed-12 world](M3GroundCoverPatchesClose.png)

Packaged acceptance evidence under `recordings/m2-checks/`:

| Check | Evidence directory | Result |
| --- | --- | --- |
| Matched before | `25f9223cf81e4ea88c25ae203b133687` | Exact paused minute and camera |
| Matched final | `b7e3ebce8d4b44528215752f460e46f5` | 7,572 rendered bounds clear all building/field plots; roots/water/budget pass |
| Terrain edits and view stability | `8419831d57c34c708ad14c38d0a5616a` | 20 edits, collision/restoration; frame p99 11.525 ms, edit p99 2.921 ms; 5,012 shared transforms stable |
| Lifecycle | `98b61362487e4d7c968d9ec9dd10c741` | 32 people, collision and save/load pass |
| Live summer close-up | `36d7629ccd50473c90d7eda25629e589` | 3,711 grass instances; frame 7.443/8.573 ms; clearing/weather pass |
| Live winter woodland | `ed6131b875c9420fadc0d170615770b5` | 35 people, 6,724 trees, snow line 0, dormancy 1; frame 11.066/12.688 ms |
| Grass budget 256 | `f965787c745c4bf5bc5682de088f1209` | 196 candidates, 63 accepted instances; clearing pass |
| Grass disabled | `fee98401ff8644b3920b4915308ead1d` | Zero candidates and instances; village/weather remain valid |

The placement-only intermediate comparison is `53df01b39f08485e9a5ec05a4c20df24`;
the final package receipt is `recordings/m3-cover-fade-package.log`. Kernel, commons,
content and web source are unchanged from `fdd52034` and retain the full acceptance
receipts immediately above; those suites were not repeated for this visual-only change.
No proprietary assets were added. M3 remains incomplete.

A separate [15-second live recording](m3-cover-patches.mp4) shows the same village advancing
from 13:38 to 14:02 during capture: the selected resident finishes baking and goes for water,
lighting advances and the grass moves. It contains 265 native frames; encoding preserves
their observed wall-clock spacing. Source frames/logs are in
`recordings/m3-cover-patches-motion/`. This recording is visual evidence, not a performance
measurement; image readback changes frame cost. The run ends at minute 1808042 with all
7,572 grass bounds still clear of the actual building and field plots.

## Nearby clearing queries — November 4

Ground-cover rebuilding now selects nearby plots once, using a conservative query expanded
for the largest rotated mesh, wind and minimum root clearance. Candidate order, variation,
terrain sampling and exact exclusion predicates are unchanged. `-ValidateFoliage` runs the
old full scan alongside the optimized query and fails packaged checks on any mismatch.

In the same paused 528-person world, all **9,745** eligible decisions match; only **62 of
844** plots enter the candidate checks. With the diagnostic disabled, the complete foliage
rebuild takes **10.010 ms**, versus **23.000 ms** before, retaining all **7,572** grass instances
and **1,964** trees. The new grass-only timer reads **3.768 ms**. Steady frame mean/p99 is
**8.045/9.670 ms**, GPU **7.458/8.488 ms**, resident memory **2,128.8 MiB** at 1440p.
This is one matched view-change observation, not a city-scale or general speed claim.

| Packaged check | Evidence under `recordings/m2-checks/` | Result |
| --- | --- | --- |
| Village full-scan comparison | `cbc0cc16d98b423aab9172c2051aa879` | 9,745 decisions, zero mismatches |
| Quiet village timing | `e48638594c4248219e53906f1831eedc` | Diagnostics disabled; same counts, bounds and saved minute |
| Live cultivated field | `2cc941d7479e41dcaf5139828f8439a9` | 8,822 decisions, zero mismatches; 2,900 leafy crop patches and 7,788 grass instances |
| Camera movement and 20 terrain edits | `52738838cd974e7aae2d0a05ceee97fe` | Zero mismatches; frame p99 11.738 ms, edit p99 3.724 ms; collision/restoration pass |
| Disabled grass | `bb4bf046f7ef41a0bd6ad4e47ad9ac2a` | Zero candidates/instances and zero comparison mismatches |

Package receipt: `recordings/m3-cover-nearby-package.log`. No material, kernel, protocol,
content or web source changed; their preceding validated receipts remain applicable.
The latest village image above is refreshed from the optimized package; appearance remains
the same. Dense local plots still require a linear scan, and woodland/field rebuild work
remains outside this optimization. M3 is still incomplete.

## Roof courses, fibres and exposed-fuel moisture — November 4

Frame grammar pitches each rectangular roof along local X. The reusable panel previously
placed courses along Y and mapped the scanned straw fibres across that slope. Courses now
cross the slope, texture V follows X and U follows the ridge, and runtime repeats preserve
the source's 0.54 m scale on differently sized panels. This changes reusable cladding only;
the kernel still chooses the design, dimensions, materials and construction state.

The shared CC0 thatch material also receives the existing saved `DayWeather.fuel_moisture`.
Damp porous fibres darken and become moderately smoother; texture detail remains and snow
is applied last. This is the kernel's regional exposed-fuel proxy, not individual roof
hydrology. The bounded response is documented in [the kit pipeline](../../art/vernacular/README.md).
No new assets were sourced, and no simulation, save, schema or generation meaning changed.

The export regression fails on the previous FBX and passes after correction: 24 top
triangles have slope-aligned fibre UVs and uniform scale, with 3,007 coverage rays. Existing
conical checks retain 12,707 rays per mesh and 784 shared normals. The packaged six-design
check additionally verifies 0.54 m repeats before and after repair. Source receipts are
`recordings/m3-roof-axis-{before,after}.log`; package receipts are
`recordings/m3-roof-axis-package.log` and `recordings/m3-roof-weather-package.log`.

The matched lived snapshot has 528 people, 124 buildings and 1,964 trees, frozen at minute
1,808,011 (year 4, June 10, 13:31), camera 7004,2850, zoom 1000, yaw -20. The final material
receives moisture **0.3269**, matching the inspector's damp-thatch report. The correction
removes misplaced longitudinal seams; the weather response is modest. Repeating texture,
smooth silhouettes, simple walls and sparse ground remain visibly unlike the README concept.
This advances roof presentation, not natural architectural adoption or M3 completion.

![Before: rectangular roof fibres and courses across the intended axes](M3RoofSurfaceBefore.png)
![After: slope-aligned fibres, crossing courses and existing kernel moisture](M3RoofSurfaceClose.png)
![Wider view of the same lived settlement and unfinished hall](M3RoofSurfaceVillage.png)

| Packaged check | Evidence under `recordings/m2-checks/` | Result |
| --- | --- | --- |
| Baseline / axes-only close view | `3bf532827ef74e628b375c53726e9d6b` / `322e7b37a27645c6a2709340abf5cca2` | Exact same saved minute; 8.098/9.525 vs 8.108/9.566 ms frame mean/p99 |
| Final close view / repeat | `323c2e28569e4283a726619561fc2d5a` / `d00daa3ff12a451f8b66676fa10b55e0` | Moisture 0.3269; exact saved minute; 8.976/11.149 and 9.325/11.553 ms |
| Final wider view, zoom 2500 | `d42629f4b0884a079dfb9487ddca6e31` | Same state; 9.270/11.526 ms, GPU 8.601/10.492 ms, 2164.9 MiB |
| Six explicitly placed designs | `59a4795a9a2449cb8ba58c7dd1bf4520` | Both texture-scale checks pass, condition/restored transforms exact, moisture 0.2905 |
| Live winter | `0a40402c1e1b4d0e9d0b9f8c8aba0bb0` | 35 people, 6796 trees, snow line 0 cm, moisture 0.2404; snow remains visible |
| Resumed natural upkeep | `818884b0668a479f9b431f07da75cd18` | 37 people; building 70 repairs through kernel work, covering fits rafters; moisture 0.1552 |
| Lifecycle | `e7e471f711284512904fd8c9f1dbfb71` | Create/watch/collision/save/load pass, 32 people |

All views are 2560×1440. **Final timings are shared-GPU observations, not controlled
comparisons:** another game started at 16:28:59, after the axes-only observations and before
the moisture package checks. A post-run Windows GPU counter showed that process using 15.49%
of the 3D engine and the wallpaper process 5.06%; neither was modified. The repeat therefore
does not establish a cost regression or a no-regression claim. Raw context is in ignored
`recordings/m3-roof-weather-gpu-context.json`; native logs preserve the actual timings.
There were no concurrent TCE build or validation jobs during each native timing window.
The kernel, commons and web are unchanged from the preceding passing gates; those suites
were not rerun for this renderer-only slice. No current TCE job remains running.

## Fir crowns and the vegetation reimport regression — November 4

The fir asset's Blender graph attenuates and varies diffuse colour across the crown. A
separate mask, combined with alpha, controls transmitted light. Unreal had used raw diffuse
colour for both. The shared needle material now uses the artist's inputs. Preparation bakes
the colour weight onto the two existing meshes, preserving 70,661 and 54,927 source triangles.
The additional 1K mask comes from the staged CC0 Poly Haven fir package. [Pipeline and provenance](../../art/vegetation/README.md)

The first packaged candidate produced nearly black crowns. Both input FBXs contained varied
weights, but both meshes exported back out of Unreal lacked a colour layer. Their saved FBX
settings said Ignore. The importer now sets the saved setting to Replace and verifies
nonwhite colours on imported vegetation. Exporting the corrected Unreal meshes yielded
red ranges 0–1 and 0–0.980, with medians 0.400 and 0.396.

| Packaged view at 2560×1440 | Evidence folder under `recordings/m2-checks/` | Frame mean/p99 ms | GPU mean/p99 ms |
| --- | --- | --- | --- |
| Original material | `c8a9163e77e4475a9644c1c7f65ff952` | 7.353 / 9.529 | 6.778 / 7.896 |
| Rejected missing-colour import | `768909a0f2fa46e0a427e2764dc3f035` | 7.350 / 9.183 | 6.793 / 7.910 |
| Corrected source tint and mask | `96dce961c36b495d95beeef1244ba967` | 7.320 / 9.184 | 6.764 / 7.872 |

All three load the same 528-person, 124-building snapshot at minute 1,808,011 and woodland
zoom 3200, with 2,237 tree instances. Final resident memory is 2,114.6 MiB. These short
runs show similar timings in this view. To measure the visible change, select green-dominant
pixels in the original centre crown rectangle (1120,180)–(1340,555) with G > 1.15R and
G > 1.08B, then sample those same 52,484 pixel locations in each capture. Median displayed
luma on a 0–255 scale is 59.3, 3.1 and 22.9 respectively. The corrected needles retain
visible branch detail with darker green crowns. Ground cover and distant silhouettes
remain sparse compared with the README concept.

![Earlier raw diffuse and transmission](M3FirNeedlesBefore.png)
![Corrected colour weighting and masked transmission](M3FirNeedles.png)

The verified package is recorded in `recordings/m3-fir-verified-package.log`. Final winter
checks all eight tree material slots at snow line 0 cm (`2c1a5681cb664ba9a541e784c35dc382`).
Live grass passes (`8571dc6f2490414b9f09001c0ef535b3`). Camera movement and 20 terrain edits
retain exclusions, collision and restoration (`c044cc0854644629b87bc3cda071027d`, frame
p99 11.241 ms, edit p99 4.852 ms). Kernel, commons and web retain their preceding validation.

The 10× live lighting recording under `recordings/m2-capture/25b4799397ba4b489cde1d7d196d07f0/`
contains 1,768 frames from minute 229820 to 231099. Frame 1389 (07:31) can be compared
with the earlier sunrise at 07:30. Interior branches retain more contrast, but the sunlit
needles and broad tan ground still appear washed out. Atmospheric lighting remains opt-in.
Holding the sun at minute 230850 for 30 seconds also leaves the lit needles pale
(`recordings/m3-fir-sunrise-held/M3FirHeld.png`). Exposure settling alone cannot explain
the full effect. The corrected daytime image and the sunrise limitation can coexist.

![Living-world sunrise after the fir import correction](M3FirSunrise.jpg)

## Willowstead at 1,601 residents

On seed 2, the existing scale harness raised the founding-band limit in memory to place
1,600 people in 326 households on a 1024×1024-cell map. Households chose their own plots,
construction and farm work. At day 30 the kernel counted 1,601 residents, 146 fields and
332 unfinished huts with 10,039.6 m² of designed floor. Hut construction was the only
building program known to households. These are early works in a deliberately large founding
population. The 30 days took 104.5 seconds, median 3.732 s/day, p95 4.825 and worst 4.996.
The 11.6 MB save verified across 64 chunks and loaded in the packaged observer.

The observer ran the save forward to April 1 at 13:23, reporting 1,601 residents, 333
building sites, 203 fields, 2,395 seedling clusters and 899 trees. Post rings follow the
households' plans and the resident inspector reports its selected person's actual activity.
Against the concept views, the smooth tan valley, angular water, isolated firs and simple
people remain conspicuous. This settlement has little finished architecture to draw.

![Live Willowstead in early spring](M3WillowsteadDay31.png)

At 2560×1440 on the RTX 4070 Ti, 1,132 live frame samples averaged 8.841 ms with a
12.867 ms p99. GPU mean/p99 was 6.144/6.773 ms and resident memory was 2,228.6 MiB.
The observer uses instanced people, with head and limbs within 250 m of focus. Population
includes people outside the image. Evidence is `recordings/m2-checks/d61a8437c6dc4feeacfa483e9341e9bc`.
To reproduce, run the built `bench_village` with `--seed 2 --size 1024 --people 1600
--days 30 --window 5 --architecture --save-to <dir>` and pass the resulting save to
`tools/test-unreal.ps1 -Scenario Village -Snapshot <save> -Zoom 13500`.

### Which materials are holding up construction

The same seed-2 population lived another 60 days. At minute 214,920 there were 1,616
residents and 342 unfinished huts. To interpret that figure, `bench_village --architecture`
now groups household sites by current construction stage. It reports the work remaining,
the work current household stocks can fund, and quantities still to acquire for that stage.
It uses the agent planner's own store, bill-of-materials and labour calculations. Public
works have their own labour system and are excluded from these household figures.

| Saved world | Stage | Sites | Work left (h) | Work covered by stocks (h) | Additional material |
|---|---|---:|---:|---:|---|
| Day 30 | Foundation | 18 | 302 | 302 | None |
| Day 30 | Frame | 314 | 18,089 | 145 | 334.0 t timber |
| Day 90 | Frame | 322 | 8,444 | 195 | 153.5 t timber |
| Day 90 | Walls | 6 | 246 | 2 | 488 kg timber |
| Day 90 | Roof | 14 | 2,054 | 25 | 25.4 t thatch |
| Day 180 | Frame | 304 | 6,089 | 151 | 110.5 t timber |
| Day 180 | Walls | 10 | 611 | 6 | 1.2 t timber |
| Day 180 | Roof | 38 | 4,842 | 10 | 60.4 t thatch |

The kernel defines work in capable-adult hours. A positive balance can still cover less
than one person's minimum work session. These totals measure a shortfall against each
household's own stores. They do not measure the stocks still available in the wild.

![Post rings, rafters and wall panels at dawn on day 90](M3WillowsteadDay90.png)

The packaged observer restored this exact minute at focus 788.08, 4675.45 and zoom 3200.
It counted 5,983 posts, 322 wall panels, 21 roof-work instances and 320 scaffolding pieces.
All 1,302 tree and 4,190 grass exclusion checks agreed with the reference scans. Resident
memory was 2,104.5 MiB. The ten-second paused view averaged 9.197 ms per frame, p99
12.553 ms. This was a separate camera and a validation run with reference checks on.
Continuing the day-90 save one more day with the old and new reporters gave identical
digests for all 64 save sections. Native evidence is `d86429e6fef94c73becc4d67ff004e45`.
The saves and benchmark logs are in `recordings/m3-large-settlement/`. Resume with
`bench_village --load <save> --days 60 --window 10 --architecture --save-to <new-dir>`.

The day-180 snapshot contains 1,630 people and 352 unfinished huts. The same focus at
zoom 4200 in the live observer shows partial wall panels and thatch. Stepping from
the save through August 29 and sampling 1,027 frames yielded 9.745/12.562 ms mean/p99
and 2,304.7 MiB, with the separate kernel test suite running on the host. A single
household knew the additional building programs but had started none. The larger
starting population makes timber and reed supply worth following through winter.
Forest density currently follows habitat and plot clearing. The kernel separately
maintains wild-resource stocks by patch. Connecting the two requires a measure of
standing timber that can distinguish depletion from seasonal availability.

![The same neighbourhood in late summer](M3WillowsteadDay181.png)

The live capture and log are in `recordings/m2-checks/4a0cbd8beea44f82863cb89cf6a8fa65`.
For the subsequent benchmark use `seed2-1600-day180/g0000000001-manual.tcesave`
under `recordings/m3-large-settlement`. The August view still has bare ground, bright
flat patches around tree roots, uneven visibility of water and one-sided fans of rafters
during partial framing. Inspect rooted geometry and the assembly sequence separately.

### Thatching grass on the river margin

The combined wild reeds and tall grass in the kernel provide stems for roofing.
The Unreal observer requests that stock alongside poles and deadwood. It takes a
stable spatial sample in the 72 m around the camera, with a higher chance of a
clump where the kernel reports more stems. The six-kilogram display sample is a
rendering budget. Harvesting, habitat productivity and renewal use the original kernel
quantities. Roots sit on displayed terrain. The full wind-expanded footprint must clear
water, building plots and cultivated ground. A single instanced mesh uses three tall CC0
source tufts, 447 triangles, one grass material and the existing seasonal and wind inputs.

| Saved world and focus (m) | Thatching stock (kg/ha) | Clumps inside focus patch | Clumps across view |
|---|---:|---:|---:|
| Day 1, (1088, 4672) | 2,149.387 | 475 | 507 |
| Day 545, (1088, 4672) | 3,439.280 | 755 | 801 |
| Day 455 woodland, (576, 3648) | 0.000 | 0 | 3 in neighbouring patches |

Independent reads of the saved stock matched the native layer at the same minute.
The observer read back every emitted instance for stock, land use, water, material
and root position. In the August view 24 sampled roots also matched terrain collision.
The first comparison used a double-precision figure rounded before conversion to the
wire float. The corrected independent reference of 3,439.280 passed with the same
tolerance. The packaged lifecycle, 20 terrain edits, structural collapse/repair and a
separate advancing settlement with 1,705 people passed. That run showed 499 clumps
around the camera at minute 742380.

![Matched crops of the August riverbank before and after drawing thatching grass](M3ThatchingGrass.jpg)

Both views load the same noon snapshot obtained by living six additional hours from
day 545. In the 1,363-person frozen scene at 2560 × 1440 on the RTX 4070 Ti, GPU mean
was 5.79 ms before and 5.80 ms after. Whole-frame p99 was 7.18 and 9.57 ms in these
two runs with other CPU work active. The local stock assembly took 0.31 ms with
801 tussocks. These are short village measurements. The tall clumps are distinguishable
at close range, but the pale soil and repeated short tufts still dominate the image.
The README river-valley concept shows a much more continuous, layered bank. A distinct
reed silhouette and better transitions between dense wet ground and dry verges remain open.

Native noon runs were `3420246fd3074264a98c4ad7c5d1b847` and
`066c02a24dfe4b9e90cfb7a25932a54f`. Reproduce the current scene with
`tools/test-unreal.ps1 -Scenario Village -FreezeSnapshot -ValidateFoliage -Snapshot
<seed2-1600-day545-noon save> -FocusX 1088 -FocusY 4672 -Zoom 850
-ExpectedWildStocks 2145.406,1340.879,3439.280`. The earlier two-density woodland
checks remain supported.
Kernel and commons formatting and strict Clippy passed. All 31 commons and 213 web
tests passed, and the web built. The accepted Rust source matches the previously
verified 1,427-test kernel tree. The concurrent familiar-patch suite concerns the
separate experimental source.


### Reaching a gathering patch before dusk

In an isolated experiment, when a person's preferred wild gathering trip would run past dusk,
the kernel considered other patches within the time available. It reserved the usual minimum
work session, walk home, return margin and any water and meal time needed by the
household. The search ranked the feasible places by the existing expected return and
access rules. The choice of whether to gather still competed with rest, food, farm work
and other activities. Each person's shorter search left the household's full-day
preference available for the next decision.

The starting world was the lived day-455 Willowstead snapshot, with 1,704 people,
378 households and 379 building sites. On the original choice rule, nobody delivered
or installed thatch during the next five days. In the shorter-trip run the kernel's
material ledger reported the following daily quantities.

| Day after load | Thatch gathered or harvested | Thatch installed |
|---:|---:|---:|
| 1 | 331.39 kg | 0.00 kg |
| 2 | 329.61 kg | 405.76 kg |
| 3 | 981.36 kg | 1,128.53 kg |
| 4 | 93.74 kg | 118.83 kg |
| 5 | 119.38 kg | 65.52 kg |

Both June 4 saves contained 1,706 people and 381 building sites. Comparing kernel
building IDs found an extra visible sector on 16 existing round roofs. House 2161 at
(694.46, 4701.11) went from nine to ten sectors in the two continuations. The two
packaged captures below use the same minute, focus and camera. This is an ongoing
roofing job. The trial had zero completed homes at that date.

![The same household roof after five days with the previous and shorter-trip searches](M3GatheringBeforeDusk.jpg)

The field of view is cropped identically on both sides. Source native runs are
`bc371f33ddfd472f950210da2a0032e0` and `40819655788e4f948d133a004b681aa5`.
The isolated run, saved after one day and loaded for the next four, matched all 64
sections of the clean five-day run. The unmodified and trial kernels each passed ten
ten-year smoke worlds under both land regimes. Amber economy measures still occur.
Daytime roof delays still occurred where travel, labour and stored goods
make other work more valuable.

### Buildings after an earthwork

The building assembler also depends on ground height. It records the height it used
at each building centre and at each fallen member that rests separately on the land.
When a new elevation raster moves any recorded point by more than 1 mm, Unreal requests
the buildings again and places the same kernel designs on the revised ground. A pending
building reply uses the latest elevation directly. Comparing against the placed height
also catches a succession of smaller edits.

The M3 diagnostic applies local fill in the kernel's test world and sends the resulting
elevation raster through the packaged terrain path. The first build updated the ground
while the finished roof stayed behind (`6f99173682544e05855324f4d1db92c0`). The
corrected build measured the round roof rising 40.102 cm. Requesting the original saved
terrain put it back to within 0.1 cm of its starting transform
(`192c2e57454d482b81897090ae2697f9`). This is a controlled elevation edit. It
tests synchronization separately from the agent decision to undertake earthworks.
The original terrain-edit replay, ordinary save/load lifecycle and a 1,630-person
advancing village also passed on this package. Reproduce the building test with
`tools/test-unreal.ps1 -Scenario M3 -ValidateBuildingBatches`.

### Updating a growing village in Unreal

The native assembler keeps a mesh pool's existing instances across growth and removal.
It sends changed transforms and surface data through Unreal's instance update path.
Empty postholes, window markers and future solid members still count toward their
kernel stage but skip mesh preparation. Only masonry pieces require their material ID
to select a stone or brick mesh. Construction, damage and repair still use kernel parts.

In the advancing day-180 Willowstead save (1,630 people and 352 structures) all four
runs produced the same 21 sets of building and instance counts. Seventeen replies kept
every transform. The new package issued zero material writes and zero dirty pools on
all seventeen. On the final reply it appended one instance, changed 143 existing
transforms and six sets of material values. The old version rebuilt a 768-instance pool.

| 2560×1440 at the same focus | Median assembly time on the 17 stable replies | Mean / p99 frame time | Mean GPU time |
|---|---:|---:|---:|
| New, first run | 3.341 ms | 11.604 / 16.610 ms | 8.905 ms |
| Previous, first run | 6.956 ms | 12.275 / 17.332 ms | 8.996 ms |
| Previous, second run | 6.393 ms | 13.309 / 18.769 ms | 9.029 ms |
| New, second run | 3.375 ms | 13.234 / 19.411 ms | 9.031 ms |

These wall-clock measurements include concurrent kernel validation. The assembly
cost fell in both comparisons. The whole-frame p99 varied in both directions.
A separate run checked every stored transform and surface value on all 21 replies
(`da944d40accf46f0bc4bacf318506235`). The six-design sound/failure/repair diagnostic
(`aa0f78b1d5714d959a71ef023b33b0ec`) and the resumed natural repair
(`c18580d4d8c54e99a3d139da14497a84`) passed. A fixed 1650×1000 region of the
sound, damaged and repaired captures had RGB SSIM 0.9943, 0.9947 and 0.9906 against
the preceding package. A frozen December world and a 1,705-person advancing run
also passed with the initial instance-update change.

Run `tools/test-unreal.ps1 -Scenario Village -Snapshot <day180-save> -FocusX 788.08 -FocusY 4675.45 -Zoom 4200`.
Add `-ValidateBuildingBatches` for the independent component readback. Pass
`-PackageDirectory <archived Windows package>` to compare an earlier compatible
build. Logs for the four timings are `recordings/m3-large-settlement/building-final-{new1,old1,old2,new2}.log`.

### Seasonal daylight in Willowstead

The native direction of the sun and the hearth-light window now use the same latitude,
solar declination and sunrise/sunset as the people planning outdoor work. The kernel
sends this derived information in the optional clock field on wire 1.114. No save
migration is needed. The direction is evaluated at the displayed local solar minute
as time advances. The default lighting rig and optional atmospheric rig share the direction.

| Lived save, all at 06:00 at 48° N | Kernel sunrise–sunset | Native sun elevation | 1440p mean / p99 frame time |
|---|---|---:|---:|
| May 30, day 455, 1,704 people | 04:15–19:45 | +15.978° | 10.232 / 14.014 ms |
| August 28, day 180, 1,630 people | 05:18–18:42 | +6.843° | 6.351 / 8.341 ms |
| December 26, day 300, 1,670 people | 07:55–16:05 | −17.126° | 10.415 / 15.503 ms |

The independent save reader supplied the day and the agents’ daylight interval.
The native readback measured the directional light on the packaged actor. Timings were
taken on the RTX 4070 Ti while other validation ran. Each row uses a different view.
The advancing night test also read the sun below the horizon at 21:24.

![May field, fixed-clock light on the left and seasonal sun on the right](M3SeasonalDawn.jpg)

The left and right captures use the identical day-455 save, zoom 1400 and focus
(556, 4476). The new image shows oblique light between the plants. The shaded field
remains dark, and its evenly spaced stands still stand out against the bare ground.
Native runs under `recordings/m2-checks` are `285d1557b2184d93b282a5d118ea3c50`
(May), `b81c381fefd2479ab1f9481a6696e635` (August), and
`b5b685a4ec254a90a2e70f2a8eecce9c` (December). Reproduce May with
`tools/test-unreal.ps1 -Scenario Crops -FreezeSnapshot -ExpectedCropStage leafy -Zoom 1400 -FocusX 556 -FocusY 4476 -Snapshot recordings/m3-large-settlement/seed2-1600-day455/g0000000001-manual.tcesave`.

A second package checked the direction and daylight interval in the same rendered
frame, including the advancing night scene. At the same May camera, the atmospheric
rig lit the rows and their shadows more clearly, but made the surrounding soil pale
yellow. It remains opt-in. Mean GPU times were 5.94 ms with the default rig and
6.11 ms with the atmospheric rig in these two runs. The paired images and logs are
`5710e1da395c41bd9dfd96d71322fbc8` and `89f7e11591f1454e8ece8d80556ba6cc`.
The simple crop spacing, exposed field soil and lack of layered vegetation still
separate this view from the README valley reference.

### Water supply in a growing field

The Unreal observer reads the kernel's cumulative crop water received divided by crop
water needed. This is a different measurement from the current root-zone water used
to shade the ground. Watered plants retain their normal stature and foliage colour.
A season-long shortfall reduces displayed plant height by up to 18% and shifts green
foliage toward olive. These are presentation choices. Age selects the growth stage,
ripeness selects its gold tint, and the kernel still owns yield, labour and harvest.
Until a field has needed water the observer uses the normal stature. Cut stems retain
their cut height.

| Frozen source | Independent field reading | Packaged instance and material |
|---|---|---|
| Willowstead day 455, field 2036 | 54.17% elapsed, 100% of water demand met | 0.59167 m nominal stature, material supply 1.0 |
| Willowstead day 180, field 2950 | ripe, 68.9431% met | 0.99130 m versus 1.05 m at full supply, material supply 0.689431 |
| Seed-12 harvest, field 89 | ripe, 74.0373% met | 1.00093 m, material supply 0.740373, neighbouring cut stems at original scale |

The three frozen saves and an advancing leafy crop all passed. The package checked the
actual instance heights and material data against each sampled kernel field. Sampled
native runs include `f4a6a6b596ba464cb76e261879accef9` (well watered),
`0a369710772049deaaacd824e62b4f40` (dry) and `fe2391d663c142879813ff53c80e666b`
(advancing). The two Willowstead screenshots exposed a larger lighting discrepancy.
At the saved 06:00 the default renderer still treats the sun as being on the horizon
on every date, while households calculate their usable daylight from the local latitude
and season. The dawn captures cannot establish a reliable colour comparison.

### Wind across a standing crop

[Five-second comparison at the same saved minute](M3EmmerWind.mp4). The camera faces
field 89 during reaping. Both packages load the original manual harvest save at minute
323364. The weather boundary independently reports 2.141010 m/s from 180.958878°.
Unreal received the downwind vector (0.0358, −2.1407) m/s. Each standing plant bends from
its displayed root according to its actual world height. The cut mesh stays on its
static material. The vertex displacement fades from 35 to 50 m and is disabled past 52 m.

Both runs show 650 standing and 650 cut patches. All 33 sampled root values matched
the corresponding rendered transforms. In a fixed 320×210-pixel area of standing grain,
the median share of pixels changing by at least eight greyscale levels across half a
second rose from 16.6% to 47.3%. In a stubble area the same measure was 1.07% and 1.03%.
The video shows full-resolution excerpts from the two 1440p recordings. Measuring
unrecorded frames at the same focus gave 6.141 ms mean and 7.543 ms p99, GPU 5.604 ms
mean, compared with 6.109 / 6.739 ms and GPU 5.573 ms on the preceding package.
This is one field and one weather condition.

Reproduce with the frozen harvest command below. Add `-RecordFrames` to save five
seconds of frames in the evidence directory, and omit that option for timing.
Unrecorded frozen case `9416c1ee69434056bff58528e3b00eff`, advancing headed case
`757fd2eb029341aaa97c7142b9a670cb`, recorded frozen case `9f4f0e5ca6aa4737bb842479f4e729cd`.
The material receives the kernel wind observed at the clock; within-field gust shapes
are a visual approximation. The kernel does not track individual stalk motion.

### Emmer in a lived field

The early farming pack grows emmer. Its original Blender kit now makes three curved, folded
blades per adult culm and a flattened ear with two staggered rows of awns once the crop
heads. The ear and blades share a material and the existing Nanite mesh instances. Each
headed patch has 64 culms and 8,832 vertices. Reimporting the FBX verified all 64 ear
attachments, 192 blades, 896 awns, the corresponding cut roots and nondegenerate texture
coordinates. The first import warned about tangent bases. Giving the thin surfaces
face-aligned UVs resolved that warning in the subsequent Unreal import.

![Emmer at nine metres camera zoom](M3EmmerField.png)

The crop check initially chose a reaped field from an older reply as the kernel finished
running ahead. Current tests require the field reply’s revision to match the paused snapshot
before choosing a camera position. A recorded harvest can also be loaded at its exact saved
minute with `tools/test-unreal.ps1 -Scenario Crops -Snapshot <file> -FreezeSnapshot -ExpectedCropStage stubble -Zoom 1400`.
The saved minute 323364 and field revision 5625039939142419585 independently gave field 89
at 31.57% reaped. The observer selected field 89 at the same revision, showed 31.6% work,
and rendered 650 standing patches alongside 650 cut patches in the view. This snapshot
is the manual save from the earlier `c7dd084accb240418d49fe3fece2721e` run. The build
reported a content-fingerprint difference and successfully verified and loaded its 52 sections.

The three advancing 1440p runs used seed 12 on the RTX 4070 Ti.

| Days / stage | Visible patches | Frame mean / p99 | Native evidence under recordings/m2-checks |
|---|---|---|---|
| 100 / leaves | 3,433 leafy | 6.490 / 7.984 ms | df4dd2e0683a492db9cd5a399c37e0ba |
| 140 / ears | 5,237 headed | 6.536 / 7.889 ms | d5b03946a6824956b843831c6eebfde8 |
| 165 / cutting | 625 headed, 625 cut | 5.877 / 7.278 ms | 7f5547f65766410aa49b7307016e9e89 |

The earlier 140-day baseline at the same zoom measured 6.500 ms mean for 3,275 patches.
The runs chose different lived fields, so their timings do not isolate the cost of the
mesh. Relative to the previous capture the round cylinders and broad flat leaves are gone.
The individual stalks are still conspicuously spaced, similarly coloured and rigid.
The field reads as a planted grid from above. The README landscape concepts remain a
longer-term target.

### Willowstead's second summer

The same seed-2 settlement continued from day 365 through days 455 and 545. No buildings,
materials or people were injected during these 180 days. At day 455 it had 1,704 people
and 379 unfinished huts. On day 545 it had 1,363 people and 389 huts. Five homes were
finished. In that last 90-day interval 25 people were born, 322 left the valley alive,
29 died of starvation and 15 died with an unspecified cause. Departed households account
for part of the decline in the *active household* shortage. Fifty-six unfinished houses had no remaining household. At the end, 323 owned roof
sites still lacked 265,972 kg of thatch between them.

![Willowstead advancing through its second August](M3WillowsteadSecondSummer.png)

The benchmark's `--architecture` option reports interval flows for each good named in a
saved building design. It counts goods installed, gathered or harvested, produced, used in
recipes, spoiled and lost to hazards across the whole economy. It also separates unfinished
sites whose household no longer exists. Read the flows across a lived reporting window.
Save files retain holdings and life histories. Flow counters start again on load.

In the five days after day 455 the accounts recorded zero thatch brought in or installed
to the nearest 0.01 kg on all five days. All 378 households in the source save held a usable
sickle and remembered at least one reed-gathering block containing a kilogram or more of
reeds. None had visited one in the preceding week. No retained previous-day choice was
to cut reeds. The sample establishes an interruption in collection. It does not establish
which competing needs or travel costs caused it. In contrast, the first day after day 365
saw 10,302 kg gathered or harvested and 11,540 kg installed. Crop straw and wild stems
enter the same good account.

A read-only probe then captured the full scored alternatives before the receipt shortlist,
using the existing decision draw. One day from day 455 produced the same 64 section
digests as the regular benchmark. The sample covers people aged 10–70 making daylight
choices in households whose numeric ID is divisible by 13, with more than 20 kg of
thatch still required. In 24 such households after day 455, cutting reeds was available
in 1,507 of 1,749 decisions. In every one its total score was nonpositive. The other
242 lacked daylight for the round trip and a work session. The median offered trip had
a walking penalty of 2.886 points (about 43 minutes each way), a shelter benefit of
0.766 and an overall score of −0.652. Rest was chosen 839 times when cutting was available.
The choice rule considers positive scores first. In the equivalent spring sample,
404 trips were available, the median total was +3.599 and people chose 165 trips.
These observations explain the sampled choices. They do not establish that all nearby
sources were economically preferable or that every household should finish its roof.
A second read-only run again matched all 64 section digests. At 06:00 household 195
considered 23 reed patches. It expected 0.982 kg/h at patch 2180 (2.88 minutes away)
and 2.402 kg/h at patch 1031 (43.29 minutes). Including the return walk, the latter
won by 0.983 to 0.896 kg per total trip hour. The resulting activity scored −0.067
for person 197, who fetched water. Applying the recorded capacity, effort and existing
material-utility formula to the closer patch gives an estimated +0.96 for the same
person. This second score is a counterfactual. The agent only received the farther
option. This suggests comparing accessible trips with the same decision criteria as
other activities before changing urgency, costs or the reed supply.
Logs and instrumented source are under `recordings/m3-large-settlement/reed-decisions-probe`.

At source minute 870120 the five completed homes had IDs 2632, 2722, 2780, 2790 and 2810.
The frozen 2560×1440 native view centred on home 2722 rendered 389 buildings, five whole
round roofs, 2,924 partial roofing sectors and 1,363 residents. The normal advancing
village view reached August 29 at 13:23 with 1,335 people, five whole roofs and the same
389 sites. Its 1,006 measured frames averaged 9.949 ms, p99 12.272 ms, GPU mean
9.428 ms and resident memory 2,318 MiB. The 90-day kernel continuation took 458 s
on this PC, median 5.14 s/day. These are settlement-scale measurements. Similar circular
frames, abrupt transitions between covered and exposed roofing, sparse ground vegetation
and sparse visible household activity remain visible against the README concepts.

Reproduce from the ignored day-545 snapshot under
`recordings/m3-large-settlement/seed2-1600-day545/g0000000001-manual.tcesave`.
Use `tools/test-unreal.ps1 -Scenario Village -Snapshot <file> -FreezeSnapshot -FocusX 696.96 -FocusY 4615.77 -Zoom 2200 -ExpectedRoundRoofs 5`
for the saved minute. For the advancing view, use `-FocusX 788.08 -FocusY 4675.45 -Zoom 4200 -ValidateFoliage`
without freezing. Native evidence IDs are `3ca6289fca6e4cb08126825c4b277ece` and
`65ad086a52244f8aa133488a46792ef6`, respectively.

### Willowstead after one year

The day-300, seed-2 world continued another 65 days. At day 365 Willowstead had 1,691
people, 226 fields and 372 household homes underway. Of these homes 368 had reached
roofing and none were finished. Their own stores fell 388,992 kg of thatch short of the
remaining roof-stage requirements. Of 31,239 roof-work hours outstanding, the planner
could perform 119 hours from current holdings. The shortage is an aggregate across
household sites, rather than a bill for purchasing material from outside the world.
Median kernel time was 2.61 s per simulated day, p95 4.27 s. The 12.1 MB save loaded
in the packaged observer and continued into the second March afternoon.

![Roof work and understory in the lived anniversary settlement](M3WillowsteadAnniversary.png)

At focus (788.08, 4675.45) m and zoom 4200, the native view measured 9.687 ms mean,
12.180 ms p99, GPU 8.884 ms mean and 2,315 MiB resident at 2560×1440. It showed 2,455
partial roof sectors, 6,877 posts and zero finished roof instances. Sparse people,
repeated house forms and the contrast between bare soil and fir crowns are still visible.
Roof progress and material supply remain simulation questions. The annual case advances
village validation; larger cities remain untested.

Ground-cover patches, mature firs, usable poles and fallen wood now seat their roots on
the drawn terrain faces. PCG still samples the kernel heightfield for habitat and placement.
On the frozen day-1 woodland view, 1,200 grass patches, 132 mature trees, 69 pole stems and
124 limbs needed more than 3 cm of vertical adjustment. The largest correction to a limb
was 56.5 cm. Each of the five mesh pools passed 24 nearby physics traces at measured
errors below 0.001 cm; the 20-edit terrain and restoration test also passed. These are
root checks. Branch tips and broad ground-cover clusters can still span a change in slope.
Reproduce the frozen woodland and advancing village with the commands below and
`-ValidateFoliage`. Native evidence: `0d8098a5ea0e4f4b8df9cd7d09f49be2` (day 1),
`849a849b2b014beeab4a732ead803d39` (anniversary), `b5a460e3dc0146c1a3ddbe973a210ee1`
(terrain edits). The anniversary save is
`recordings/m3-large-settlement/seed2-1600-day365/g0000000001-manual.tcesave`.

### Fields follow the terrain

The original two-metre tiles used the kernel's bilinear height at their centres. The
rendered terrain uses two triangles per grid cell and can change resolution with distance.
On a saddle these surfaces diverged. The observer now intersects each cleared field
rectangle with the current terrain faces, splits it at their shared diagonal and lifts
the resulting polygons vertically by 2 cm. All nearby fields share one non-colliding mesh.
Each polygon carries its field's root-zone water in UV0. Crop clusters sample the same
drawn triangle at their pivot. Changes to clearing, water, focus, elevation or terrain LOD
refresh the layer. Its 180 m half-width and 40,000-triangle ceiling bound its cost.

![Cleared fields and woodland edge in the running December village](M3FittedFields.png)

At minute 519203, an independent load of the Willowstead save measured 31,699.00 m² cleared
in the view. The native mesh covered that area with 1,938 triangles across 16 plot fragments,
including a strip too narrow to reach the old grid's first tile. The shader received
water shares 0.4176–0.5113 over 5,146 vertices. Maximum vertical offset error against the
source faces was below 0.00001 cm in the native calculation. This measures the mesh
coordinates before rasterization. The earlier material-only comparison is below.

The frozen check took 0.471 ms to rebuild and measured 7.430 ms frame mean, 11.258 ms
p99 and 2,160 MiB resident at 1440p. Spring seed 12 covered 21,527.237 m² with 1,339
triangles beside 5,250 seedling clusters. Its area and contact checks passed. Native
terrain edits and collision restoration passed with a 12.393 ms frame p99. For the
exact December check, use the save from **Field soil** below with `-Scenario Village
-FreezeSnapshot -FocusX 448 -FocusY 4672 -Zoom 1600 -ValidateFoliage -ExpectedFieldArea
31699`. Native evidence IDs are `be264e3cca794fb0b801eeaeb0a4dbdb` (frozen),
`6e5579387a914c468cbd9f4b8bb58281` (advancing), `9a2f68325e984d86b879c32a47882b52`
(seedlings) and `d5b23f5f886049308312251d3e464f5a` (terrain edits).

### Field soil

The December capture above the woodland edge exposed an orange noise material on the cleared
fields. The shared build now binds a 3 m scanned earth surface and passes each field's saved
root-zone water share to it. No additional game extraction was used. The shader preserves the
reported snow line and samples each scan in world space across tile boundaries.

![December cleared earth, same minute and view as the woodland capture below](M3WillowsteadFieldSoil.png)

The December manual save from run `4836bc511fb74e7ca9af520d942f1171` was reopened at
minute 519203, focus (448, 4672) m, zoom 1600. The kernel and packaged observer independently
reported 7,900 two-metre soil tiles across the view, water shares 0.4176–0.5113. The 15
visible fields were part of a world of 226 fields. Regional saturation was 0.7778. This
frozen capture measured 6.991 ms mean and 8.823 ms p99 at 1440p with 1,671 residents.

In the advancing seed-12 worlds, 5,675 seedling clusters and 3,521 leafy clusters were
rendered on day 50 and day 100. The spring soil-water range was 0–0.9091 and summer's
was 0.9174–1.0. Frame mean/p99 measured 6.365/8.117 and 6.580/8.384 ms. Reproduce
with `tools/test-unreal.ps1 -Scenario Crops -CropDays 50 -ExpectedCropStage seedlings
-Zoom 1150 -ValidateFoliage`, then day 100, zoom 1800, stage Any. Native receipts are
`2294b6b06211423992f3fac543251030` and `46b33bf8845c4b28a13172d958275d36`.

![The April seedling view](M3SeedlingsFieldSoil.png)

The ground has finer texture but the leaves repeat and summer stems look thin from above.
Small grey areas within field boundaries exposed a geometric mismatch between the kernel's
bilinear sample and the displayed terrain triangles. In the December view, a full-resolution
terrain calculation placed 453 tile centres below the rendered surface, by up to 93 cm.

### Harvested woodland

The observer requests two stock layers within 128 m of the focus on wire 1.113. It
renders a stable sample within 72 m, using CC0 fir components from the shared vegetation kit.
Quarter-hour queries follow the simulation clock and camera. Positive mass alone is
insufficient for an instance: woody habitat, dry ground and clearance of the whole mesh
footprint are also required.

The seed-2 Willowstead saves use the same 1024² map. The kernel independently loaded the
snapshots and read the stocks in patch (3, 36), centred at (448, 4672) m, area 1.6384 ha.
The packaged observer reproduced both densities within 0.001 kg/ha at the saved minutes.
The counts below cover the view circle, which reaches adjoining patches.

| Frozen save | Poles kg/ha | Deadwood kg/ha | Stems / limbs | Stock placement |
|---|---:|---:|---:|---:|
| Day 1, minute 86760 | 1970.429 | 5512.379 | 267 / 489 | 0.274 ms |
| Day 300, minute 517320 | 26.825 | 86.061 | 3 / 3 | 0.049 ms |

For the daylight comparison, each world then ran into the following afternoon. The first
view had 214 stems and 446 limbs, the second three of each. At 2560×1440 on the RTX 4070 Ti,
frame mean/p99 measured 8.391/10.989 ms with 1,600 residents and 269 sites in March,
and 8.892/12.598 ms with 1,671 residents and 367 sites in December. Resident memory was
2,273 and 2,313 MiB respectively. Other test processes were running. Mature firs follow
baseline woodland and plot clearing, independently of the stock samples. The small
stems respond visibly to harvesting. Fallen wood is thin at this distance, the same fir
outline repeats, and the field boundary and bare earth remain conspicuous beside the
README concept landscape. These measurements cover one settlement at one viewpoint.

![Willowstead woodland edge in the running March world](M3WoodlandStocksMarch.png)

![The same woodland edge in the running December world](M3WoodlandStocksDecember.png)

From the repository root in PowerShell, run the following with the locally retained saves.
Omit the freeze and expected values and use zoom 1600 for the advancing daylight views.

```powershell
$folder = 'C:/TCE/recordings/m3-large-settlement'
./tools/test-unreal.ps1 -Scenario Village -Snapshot "$folder/seed2-1600-day1/g0000000001-manual.tcesave" -FreezeSnapshot -FocusX 448 -FocusY 4672 -Zoom 2600 -ExpectedWildStocks 1970.429,5512.379
./tools/test-unreal.ps1 -Scenario Village -Snapshot "$folder/seed2-1600-day300/g0000000001-manual.tcesave" -FreezeSnapshot -FocusX 448 -FocusY 4672 -Zoom 2600 -ExpectedWildStocks 26.825,86.061
```

### First winter

At day 300, December 26, the same kernel world had 1,670 people, 226 fields and 366
unfinished homes. One home was at the foundations, 15 at the frame, 37 at the walls and
313 at the roof. For those roofs the households had 27,088 capable-adult hours left and
materials for 324 hours, with 334,548 kg of thatch still needed. Seed 2 and this founding
population demonstrate progress and a material constraint. How typical that outcome is
across founding populations and their environments remains open.

The packaged observer verified all 64 chunks and ran the world into December 27 at
13:23. The August camera at 788.08, 4675.45 and zoom 4200 now shows 1,671 residents,
367 sites, 6,718 post instances, 5,903 wall panels and 2,079 roof-work instances.
Temperature was 3 °C and the kernel reported dry conditions. At 2560×1440 on the
RTX 4070 Ti, 940 live frames averaged 10.658 ms with a 15.491 ms p99. GPU mean/p99
was 9.736/10.807 ms and resident memory 2,336.4 MiB.
[Compare August at the same focus](M3WillowsteadDay181.png).

![Willowstead with more walls and partly thatched homes in December](M3WillowsteadWinter.png)

A read-only inspection of the saved wild stocks also distinguishes local harvesting from
household stocks. Ten 128 m wooded habitat patches had centres within 600 m of the camera
focus. At day 300 they held 21.5 tonnes of building poles against 52.4 tonnes at equilibrium
for that day. The patch centred at 448, 4672 held 0.81% of its expected poles and 1.25%
of its expected deadwood. Poles are building-size stems and rods. Deadwood supplies fuel.
The mature fir placements still use baseline habitat plus clearing. Neither stock directly
counts mature fir trees. Those patch histories provide a reference for future rendering of
harvestable stems and ground material.

The December save is `recordings/m3-large-settlement/seed2-1600-day300/g0000000001-manual.tcesave`.
The live log and original capture are in `recordings/m2-checks/cc2f57825f4349808f9ee4d515c75e61`.
The full browser sweep also completed on this checkout (30 passed, 15 skipped).

### Woodland rebuild and clearing checks

The frozen 528-person view at minute 1,808,011 retained 2,237 trees and 6,672 grass
instances. All 3,840 eligible tree decisions and 7,334 grass decisions matched the
independent full scans. In separate timing runs with the reference checks disabled,
the full vegetation rebuild fell from 10.979 to 5.715 ms. The historical woodland
timer includes field rebuilding and fell from 8.006 to 2.667 ms. The new dedicated
tree placement timer read 0.681 ms. Frame mean/p99 stayed close at 7.320/9.184
before and 7.315/9.187 ms after. Native runs are `96dce961c36b495d95beeef1244ba967`
(before), `76a460c9dd6e41b5ac0314f2af0e83ed` (reference) and
`ec00a5a8b6d24cb8896be73b3c6e1e5e` (timed).

Terrain edits, root heights, collision and restoration passed with a tree budget of
256 and again with zero trees and positive grass. Disabling grass in that terrain probe
initially stalled its root check. The wrapper now rejects that configuration before launch.
The separate GroundCover scenario passed with both budgets zero.

## Fir roots on the valley floor

The August capture showed the same bright ledge beneath many trunks. The source meshes
had open rims of scanned ground extending to 0.74 and 0.78 m from the pivot. Parts of
those rims sat 23 and 18 cm above its ground plane. During preparation both CC0 meshes
now tuck the outer base below the root plane while retaining the inner flare. The highest
rim vertices now lie 51 and 56 cm below the pivot. The prep checks the whole rim against
a planar 1:1 downslope. Steeper or highly irregular ground needs separate evaluation.

FBX round trips retain the 70,661 and 54,927 triangles, UVs, and colour layers. The
package loaded the same August 29 save at minute 346,403, focus 788.08, 4675.45, zoom
2400. Both captures count 1,630 residents, 352 buildings and 882 trees. Compare the trunk
just right of centre and the one to the left of its shadow. The pale sheet extending
past each base disappears. Across three 33×17 pixel regions centred at (1056,553),
(496,507) and (1161,361), near-neutral bright pixels fell from 26, 1 and 17 to zero
in all three (8-bit RGB minimum above 115 and channel spread below 27).

![Original scanned soil showing at the bases](M3FirRootsBefore.png)
![Prepared root flares in the same view](M3FirRoots.png)

Native runs were `c854d7c9ebe74e959786647830e42d22` and
`0488ce8e8d844f5c8603593f003c05be`. Frame means were 9.411 and 9.244 ms.
The new package passed the 20 terrain edits, woodland stability and collision restoration
(`3d6a65acf1e64f8abf31dc03ae96730f`) and the winter material check
(`0be7f01ec1d24ed0951b9f00314401d2`). The full kernel tests were also using the PC.
The cook completed with three warnings about existing temporary cook directories. The
kernel and commons passed formatting, strict workspace Clippy and their suites (1,426
kernel tests with three existing ignores and 31 commons tests). The web build, 213 web
unit tests, content validator and ten short smoke seeds passed on this checkout.
The benchmark change also reproduced all 64 day-91 section digests.

## Walking leaves a visible route

Unreal now reads the existing `GetPaths` response whenever the kernel's surveyed-path
revision changes. The kernel already accumulates wear from completed trips, decays it,
and surveys trails monthly and on load (ADR-0004). The observer draws those polylines;
it neither chooses destinations nor connects or extends the network.

A 2048² single-channel coverage texture represents a 1024 m square around the camera
focus at half-metre spacing. Its world-aligned origin moves in 128 m steps. Coverage
uses the web observer's width and opacity priors (1.2–2.5 m and 0.45–0.9 according to
wear); these are visual conventions, not authoritative engineered-road dimensions.
A 32 m boundary fade limits the cache's visible edge. This uses 4 MiB of texture data
and a matching CPU buffer, plus source segments and a sparse 64 m spatial index.
The existing CC0 Dry Mud Field color/normal/roughness maps provide its soil surface.
Regional wetness and the kernel snow line still apply. Riverbed selection takes precedence.

Grass patches avoid the covered footprint, including their wind bounds. Decorative
fir trunks use the source-segment index with 0.75 m clearance, independently of the
camera cache; branches may overhang a path. No individual tree, harvested timber,
new ecological rule, collision mesh or road actor is added to the simulation.
World changes clear the cache; survey changes rebuild it. Terrain LOD cannot move its
world-space coordinates. Ordinary worn cells below trail status are not yet visualized.

![A surveyed walking corridor in a lived village](M3WalkingTrails.jpg)

![Matched native crops before and after trail integration](M3WalkingTrailsComparison.jpg)

The comparison uses the same August 28 noon snapshot, 1,363 people, 389 designs,
focus (796, 4720) m, zoom 2200 and yaw 90. Only crops, labels and JPEG encoding were
applied to the screenshots. The line remains subtle against already dry, bare terrain.
The fir palette, sparse understory, simple people, smooth roofs and coarse landforms
still fall far short of the README concepts. This advances M3 land-use presentation;
it does not finish M3 or introduce later engineered roads.

**Validation:**
- The matched before/after packages measure frame mean/p99 7.628/8.498 and
  7.513/8.445 ms at 2560×1440; GPU 7.086/7.371 and 6.991/7.300 ms. Differences
  are small; no performance improvement is claimed. Both use default quality.
- The final camera check receives 581 source segments, covers all 72 interior
  midpoint samples, and reports zero grass/trunk overlaps. The view has 930 trees,
  versus 952 before corridor clearance. Three overlapping cache windows compare
  3,145,728 / 2,359,296 / 3,145,728 texels with zero differences. Mask generation
  takes 7.6 ms initially; diagnostic rebuilds, including the full comparison, take
  10.3–11.7 ms. Grass rebuilding adds 8.4–11.9 ms. Camera/survey updates can exceed
  one 60 Hz frame; those costs are not hidden in the warmed stationary timings.
- A fresh seed-7 winter world reaches revision 10 with 130 segments and passes
  93 midpoint samples, grass/trunk clearance, weather and snow checks (35 people;
  frame mean/p99 10.357/11.677 ms). This is a separate generated run, not a matched
  behavioral comparison with an earlier winter seed.
- The material initially exceeded SM5's sampler limit. One retry was correctly
  rejected by the new package guard, despite Unreal returning success. Shared
  wrapping/clamping samplers now compile and package without material fallbacks.
  The guard retains the cook log and refuses to replace the local package when
  a material fails. Source textures keep their own color-space and normal formats.
- Web build and all 213 tests pass; the five path tests also passed before changes.
  No kernel, boundary schema, content, save or generation semantics changed. The
  unchanged kernel/commons checks from the minimum-session slice remain applicable.

Final camera evidence `9d08976e0f5f4f5cae9f89798b5b2f83`; pre-trail control
`4706b4704fb8496fa7a8f301ca27b49c`; final winter
`5e13418a4dff4732896d00fb0339e509`. Native logs/captures live under
`recordings/m2-checks/`. Build and wrapper logs are `recordings/m3-large-settlement/trails-*`.
The original shader-limit failure is `trails-package.log`, the rejected retry is
`trails-fixed-package.log`, and final editor/game/package build is
`trails-clearance-package.log`. Earlier integration-only terrain edits and lifecycle
passed in `064dfe7a554f4c7ea6469f4fe5852289` and `512e903a59864c9e87f7664b313fe99d`.
Final larger-world evidence is `88b1c9b33e8146258b024d77c843408c`. The loaded day-30
world initially has **zero surveyed segments** at revision 1; after the monthly survey
it reports **385 segments at revision 2**, with 68 interior samples and no grass/trunk
intrusion. This is the existing walking-wear system becoming visible through ordinary
advancement. At night it has 10,023 people, 1,901 designs, 13,810 building instances and
1,137 trees: frame mean/p99 **13.866/15.409 ms**, GPU **6.177/6.529 ms**, 2,993.7 MiB.
The new survey mask takes 6.960 ms. This does not establish mature-city performance:
these remain mostly frames and foundations, and the warmed view is at night.

Final save/load/quit check `e05285e91fd34bad8765c7d76e4fdfcd` passes. The latest lived
capture above is `d2b6f81292bc409cbe07b7951d4e3cd8`, after advancing the noon source:
1,335 people, 389 designs and 930 trees, frame mean/p99 8.620/11.271 ms, GPU
8.087/9.925 ms, 2,419.0 MiB; source coverage, vegetation clearance and contact pass.
All owned builds and native jobs have exited. No new extracted game assets were used.

```powershell
./tools/build-unreal.ps1 -SkipKernel -Package
./tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave -FreezeSnapshot -TrailView -Zoom 2200 -Yaw 90 -ValidateTrailCache -ValidateFoliage -ValidateCrowdContact
```

## Thirty days with ten thousand inhabitants

The existing scale harness began with an intentionally oversized 10,000-person founding
band, seed 2, one group and a 2048×2048 map. This is a stress case, not evidence of natural
population growth. At day 30 it has 10,024 people, 429 fields and 1,899 agent-designed huts:
100 foundations and 1,799 frames, **zero completed homes**. The outstanding frame timber
requirement is 1,863,452.78 kg. Agents have gathered and installed material, but supply and
construction throughput remain serious constraints; the renderer does not complete anything.

The day-6-to-day-30 extension took 1,336.9 s with four Rayon threads: mean 55.705 s/day,
p50 50.629 s, p95 93.207 s, worst 103.301 s. Routing visited 49.3 million cells/day and
averaged 4,753 searches/day. Other validation overlapped this extension, so it is not a
quiet simulation benchmark. The snapshot is 59.4 MB; uncompressed receipts alone occupy
126.1 MB and ties 36.1 MB. Memory growth and simulation throughput need further work.

Separate quiet packaged checks at 2560×1440, default quality and zoom 18000:

| World state | Population / designs | Frame mean / p99 | GPU mean / p99 | Resident MiB |
| --- | --- | --- | --- | --- |
| Frozen day 30, dawn | 10,024 / 1,899 | 13.777 / 15.123 ms | 6.444 / 6.776 ms | 2,634.4 |
| Advanced and running, night | 10,023 / 1,901 | 13.760 / 15.582 ms | 6.114 / 6.375 ms | 2,968.9 |

The frozen view contains 12,148 building instances in 20 shared pools, 1,219 trees and
5,646 seedling patches. Both checks pass building readback and every body-root check,
plus 24 collision traces. These sparse unfinished frames and night/dawn conditions do
not establish dense, finished-city performance. The native capture shows the present
limitations directly: bare low-detail terrain, repetitive firs, tiny basic people and rows
of posts. The README concepts remain far beyond this view. **M3 is incomplete.**

![A saved 10024-person early settlement at dawn](M3TenThousand.jpg)

Source `63042067` includes construction `b17e4a29` and crowd optimization `3c174fd9`.
Evidence IDs: frozen `c822300b474b495bb17c79b1aafef516`, advancing
`30079035e987467793fc0f1b7508db16`, under `recordings/m2-checks/`.
Logs and saves are under `recordings/m3-large-settlement/seed2-10000-day{1,6,30}`;
wrapper logs are `seed2-10000-day30-native.log` and `seed2-10000-day30-live.log`.
No owned benchmark, native test or build remains running after this validation.

```powershell
./tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-10000-day30/g0000000001-manual.tcesave -FreezeSnapshot -Zoom 18000 -ValidateBuildingBatches -ValidateCrowdContact -TimeoutSeconds 360
# Remove -FreezeSnapshot to advance and inspect the running world.
```

## More residents' carried loads reach the observer

November 5: the load/fuel poll previously started from the beginning of the population
on every refresh. With more than 64 people nearby, later residents could never receive
an observation. A wrapping cursor now rotates through the population, keeping the same
180 m radius and at most 64 requests per half-second. Empty populations are guarded,
the cursor is bounded when population size changes, and world changes reset it. No
inventory, technology, resource, save or boundary schema changes. Hearth fuel receives
the same fair refresh; its existing eight-light pool is unchanged.

The opt-in frozen-village coverage probe checks received finite, nonnegative load values
for every nearby resident, requiring a scene larger than one request batch. On the
1,709-person June 29 save, the old order received only **64 of 1,454** nearby residents;
the new order receives **1,454 of 1,454**. The control fails and correction passes without
changing the test threshold. Evidence under `recordings/m2-checks/`: control
`335a9a5af17c4c21a31d613470eaf452`, correction `fa045ff7c1214b27a684f33556fafd9a`.
The corrected run also passes terrain/collision contact.

A separate frozen August 28 noon snapshot contains 1,363 people and 389 structures.
Control `90852cb37f214a48a4eb429cb19d72cf` draws zero carried-load instances;
correction `0aef1ba8658949f58f8b4f9dfc96c87d` draws five and receives all 1,077 nearby
residents. Both load the same unmodified save and camera. These remain generic bundle
props, not detailed tools, water containers or hand-interaction animations.

Reproduce the coverage regression from `C:/TCE`:

```powershell
tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave -FreezeSnapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 1200 -Yaw 90 -ValidateCrowdLoads -ValidateCrowdContact
```

The probe needs a stable frozen view with more than 64 people inside the query radius
and enough capture time for a full polling cycle. At very high local populations,
refresh latency still grows with the number of residents; a future compact aggregate
boundary field may be preferable. This fixes starvation, not instantaneous inventory
synchronization. Observations outside the nearby radius remain cached as before.

Editor/game builds and packages pass; logs are `recordings/m3-large-settlement/
crowd-loads-*.log`. Night/follow/contact passes (`fcdffde72f334faeb36b73db6f8d900e`),
create/save/load and terrain collision pass (`be41b79e5f9e47459866e163d12651f5`),
and the 1,709-person live village passes (`408dd5301ed5436981f09b98b86773fa`).
The concurrent thirty-day scale simulation makes these unsuitable as quiet performance
comparisons. The kernel/commons/web remain unchanged from their complete prior checks.
No new assets. M3, realistic people and mature-city validation remain unfinished.

![The latest advancing Willowstead scene](M3CrowdLoads.jpg)

## A larger crowd without rebuilding every frame

November 5: crowd body/head/limb/load transforms now use Unreal's instance-update
notification, already used by the building assembler, instead of recreating their
scene proxies every frame. Instance counts still rebuild when the population or
presentation level changes. No lower-detail model, reduced population, slowed movement,
simulation change or extra per-person actor was used to obtain these results.

The scale fixture uses the existing `bench_village` harness, with `--people 10000
--groups 1 --size 2048 --seed 2 --max --architecture`. This deliberately oversized
founding band is a stress case, not natural population growth. Day one took 34.0 s;
the next five took 123.1 s, with day p50 22.809 s. By day six it had 9,997 people,
2,032 households knowing the hut program and 1,661 actual designs: 1,083 in foundation,
578 in frame, none finished. Its 91.2 ha footprint held about 110 people/ha. No designs,
finished buildings or resources were injected by the renderer.

The first native attempt loaded day one and correctly failed the harness's nonzero
building-component requirement: 686 foundations had no visible parts yet. The readback
reported zero matching instances, not a transform mismatch. The requirement remains
unchanged. Day six supplies 1,194 actual visible building instances and passes.

Matched packaged 2560×1440 views on the RTX 4070 Ti, zoom 18,000 cm, default quality,
no other TCE validation running, no frame recording:

| Workload | Previous frame mean/p99 | Updated frame mean/p99 | Previous / updated GPU mean | Updated resident memory |
| --- | ---: | ---: | ---: | ---: |
| Frozen day six, 9,997 people, 1,661 buildings, 1,902 trees | 28.078 / 38.044 ms | 16.195 / 18.087 ms | 9.980 / 6.519 ms | 2,639.5 MiB |
| Advancing from day six, 9,997 people, 1,707 buildings, 1,821 trees | 27.874 / 34.506 ms | 14.152 / 15.722 ms | 9.949 / 6.192 ms | 2,783.1 MiB |

The advancing runs both report kernel minute 96,501, 428 fields and 5,006 posts.
These are short observations; the frozen p99 still exceeds 16.667 ms. Neither case
contains a mature city, complete houses, industrial architecture or detailed human
meshes. The live measurement is around midnight; use the frozen pair for a strict
same-state comparison. Both pairs pass component transform/material readbacks and
all body-root checks, with 24 collision traces. Captures retain the same visible people
and parts. Early construction and primitive characters remain conspicuous quality gaps.

Evidence under `recordings/m2-checks/`:

- Frozen control `6d8825931b52429ca49ac141cc5c01e4`, correction `ec6c2ce199384f9f9195133827b12f0e`.
- Advancing control `d39b4a5bb57143afad5d463761e88a02`, correction `af13cb03c6da41269e29bcaac24baf4c`.
- Three same-frame camera transitions and collision `f34a552c6af24ff495ea91f80095d7a8` pass.
- Create/save/load and edited terrain collision `105c08447c3b4481886f0be09aa416a8` pass.
- Recorded advancing 1,709-person Willowstead `38dcf656333f46ef9330057bcd517854`
  passes building/crowd checks and retains moving residents in the native frames.
  Frame recording is excluded from performance claims.

Editor/game builds and packaging pass (`recordings/m3-large-settlement/crowd-instances-package.log`).
The kernel, commons and web are unchanged from their complete construction-slice checks.
No new assets or schema versions. Native logs use the prefix `crowd-instances-`.

Reproduce the frozen comparison from `C:/TCE`:

```powershell
tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-10000-day6/g0000000001-manual.tcesave -FreezeSnapshot -Zoom 18000 -ValidateBuildingBatches -ValidateCrowdContact -TimeoutSeconds 360
```

Remove `-FreezeSnapshot` for the advancing case. The preceding package is retained at
`dist/Unreal/previous-47696c472c3648b184d1a9b6a74ad122`; pass it with `-PackageDirectory`
for the old update behavior. The current package uses the correction.

![The current observer in the separate advancing Willowstead world](M3CrowdInstances.jpg)

## Woodland follows the wind

November 5: the existing CC0 firs now share a restrained, continuous wind bend across
bark, trunk and needle surfaces. The kernel supplies the same downwind vector used by
water and crops. Each mature-tree instance stores its rendered root elevation and
scaled height. The first metre stays fixed; bending increases toward the crown.
Displacement is capped at 45 cm horizontally, with a 48 cm material bound. It fades
from 80 to 120 m from the camera; instance deformation is disabled beyond 140 m.
Loose branches and gatherable stems retain their shared snow surfaces but disable
whole-tree deformation. No added actors, per-tree material instances, physics or
simulation state. Tree placement, resources, clearing and saves are unchanged.

[Five-second native motion comparison](M3TreeWind.mp4): the same saved June 29 world,
same camera, 3.40 m/s kernel wind. The left crop is the preceding rigid renderer;
the right uses the new material. Camera and simulation are frozen, while render-time
wind continues as it already does for grass. Source frame timestamps set playback
speed; only cropping, side-by-side placement and labels were added. Raw frames are
under `recordings/m2-checks/c33e28f9ad514368b8986c5e53ad611a` and
`882e4593164c4be7944aeb7e8d19f0b5`. The latter passes foliage placement/exclusion and
wind checks. The visible movement is subtle; the basic tree silhouette is unchanged.

Reproduce the motion capture from `C:/TCE`:

```powershell
tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave -FreezeSnapshot -WoodlandView -Zoom 1800 -RecordFrames -ValidateFoliage
```

Frame recording is expensive and these recording runs are **not performance evidence**.
A separate advancing 1440p village (`a5964290b6114486b1b3304461d9195a`) passes
building batches, crowd contact, all vegetation roots and the complete clearing oracle:
1,709 people, 381 buildings, 832 trees, 2,395.3 MiB resident memory. Frame mean/p99
9.327/12.753 ms, GPU 8.432/9.767 ms. The preceding matched live observer was
9.503/12.228 ms, GPU 8.840/10.182 ms; these short samples show no clear timing trend
and do not prove city-scale performance. No other TCE validation ran during either
live measurement. All 12 tree/wood surface slots receive the kernel wind; 68 mature
tree roots/heights were sampled against their instance transforms in the new live run.

The winter run (`7a948b07f77646bd8e6466672617d41e`) passes with 35 living people,
wind vector (-1.5862,-5.9858) m/s, snow line 0 m and 66 sampled roots/heights.
Frame mean/p99 8.680/10.318 ms. Create/save/load and terrain collision also pass
(`8fe3550c2a2c4fcf9f3d93e9e2c0255e`). Editor/game builds, material compilation and
packaging passed after correcting a local variable-name collision caught by the first
compile. Logs are `recordings/m3-large-settlement/tree-wind-*.log`.
The unchanged kernel/commons/web retain the construction slice's complete checks.
No game extraction was imported; this reuses the already documented shared CC0 kit.

![The advancing winter world with the revised tree materials](M3TreeWindWinter.jpg)

This is visual wind response, not tree biomechanics, individual ecology, storm breakage,
snow loading or independent branch flutter. The coarse snow cover, repetitive fir
palette, smooth roofs and simple inhabitants still fall far short of the README concepts.
M3 acceptance remains unfinished.

## Crowd contact while the camera moves

November 5: the body-root correction in `63f72f49` sampled the displayed terrain,
but the tick changed terrain detail afterward. On a camera transition, bodies could
therefore use the previous triangles for one frame. Following a person also changed
the focus partway through the crowd loop. Shared path interpolation now resolves the
followed focus first, updates terrain detail, and draws the crowd once. The kernel's
paths and authoritative positions are unchanged. No new actors or second crowd upload.

The opt-in frozen-village probe moves the camera 1,800 m along each axis, then returns
to its original position. It reads retained body instance transforms in each transition
frame. Collision cooks asynchronously, so collision is checked after the return settles,
not against an unfinished cook. The test changes the camera only.

| Phase | Changed terrain tiles | Old order: maximum mesh error | Corrected order |
| --- | ---: | ---: | ---: |
| First camera move | 35 | 159.595 cm | 0.000 cm |
| Second camera move | 45 | 69.430 cm | 0.000 cm |
| Return | 28 | 159.595 cm | 0.000 cm |

All 1,709 bodies remained present. Values are rounded to the logged precision. The old
order failed all three transition checks but passed its final settled contact check;
the corrected order passed all three plus 24 final terrain collision traces. Raw evidence
under `recordings/m2-checks/`: control `fb3cb6fa578f496e8e274d511bcdcf82`, correction
`8086aa9d5d1942ebaef91dffd3666c2c`. Build logs are `crowd-lod-{control,fixed}-package.log`
under `recordings/m3-large-settlement/`. Both editor/game builds and packaging passed.

Reproduce from `C:/TCE` (one command):

```powershell
tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave -FreezeSnapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 1200 -Yaw 90 -ValidateCrowdLod
```

Resident-following at night passed (`28d2edfdcb5f4d838336238801538290`, 32 people,
follow id 3, 24 collision traces, frame mean/p99 6.552/7.726 ms). Packaged create/save/load
and terrain collision passed (`4147733c7e634319a7a7f0bd0a4512a6`). The final advancing
village passed building-batch and crowd readbacks (`8725f3bbbaf64cb183f9beba2a004c81`):
1,709 people, 381 buildings, 35,660 component instances in 20 pools, 832 trees and
2,380.2 MiB resident memory. At 2560×1440, frame mean/p99 was 9.503/12.228 ms;
GPU 8.840/10.182 ms. No other TCE validation job ran during this short observation;
it does not establish city-scale performance or a timing improvement over the earlier run.
The Rust/commons/web checks recorded in the construction section still cover this same
kernel; this follow-up changes only Unreal and its native harness.

![The advancing village on June 30 after the terrain transition correction](M3CrowdTransition.jpg)

The native image is unretouched apart from JPEG encoding. Against the README concepts,
terrain remains broadly tan, the tree palette repetitive, roofs smooth and inhabitants
primitive. The night view also exposes the map boundary. This corrects contact during
detail changes; it does not supply foot IK, indoor navigation, detailed human meshes or
M3 completion.

## Materials for a useful building session

The November 5 continuation extends the existing remembered-source rule to small,
nonzero stocks. A saved day-485 village had 365 unfinished homes whose material stocks
could not support even the least demanding age-eligible household member's minimum work
session. Dessa's household (2, building 2046) held 7.98 kg of thatch; its least demanding
age-eligible worker needed about 11.11 kg. The old fallback required exhausted stock.

The kernel now reuses the construction scorer's exact session threshold when deciding
whether a nearer remembered source is useful before dusk. It checks known construction
methods, age, capacity and household tool holdings. If any eligible member can use this
good for a session, the extra search is unnecessary. Each good is shared between all
current-stage slots that require it, using the existing work/material calculation and
end-stage slack. Other shortages cannot falsely make a sufficiently stocked good scarce.
The original exhausted-stock fallback remains. Gathering still requires a known productive
patch, access, available daylight, ordinary work selection and actual resource extraction.
No materials, knowledge or construction progress are granted by the observer.

![Same lived roof after five days with the accepted and revised supply rule](M3MinimumSessionRoof.jpg)

The matched native crops show roof 2161 at 694.46,4701.11 on June 4, year 2, at 06:00:
nine versus ten covering sectors. Both use yaw 0 and zoom 1300. Captures are cropped and
labelled only; lighting and exposure are unchanged. The first yaw-90 camera was obstructed
by a fir and is retained as raw evidence rather than used for this comparison. Surface
readability, simple people and the large construction backlog remain visibly unresolved.

| Same starting save and duration | Accepted rule: gathered / installed thatch | Revised rule: gathered / installed thatch |
|---|---:|---:|
| Day 455 to 460, five days | 206.17 / 148.05 kg | 1911.40 / 1755.52 kg |
| Day 485 to 490, five days | 3368.15 / 3831.01 kg | 3586.43 / 3891.29 kg |
| Day 455 to 485, thirty days | 7065.82 / 6775.06 kg | 7815.50 / 7561.33 kg |

The first comparison adds a visible sector on 21 roofs. The later five-day comparison
adds one. After thirty days, 27 roofs have one more sector and 16 have one fewer than the
accepted run: a net eleven, not improvement at every household. Timber installed increases
from 1757.94 to 1927.36 kg. Both thirty-day runs end with 1,709 people and 381 unfinished
buildings. No home finished. These observations establish useful supply choices, not M3
completion or a guaranteed increase in construction under every world condition.

The revised five-day run and a one-day save followed by four resumed days match all 64
raw save-section digests. Two regressions cover shared-good slots/end-stage slack and
worker capacity/minimum-session thresholds. Agent tests (290), kernel formatting/strict
Clippy, commons formatting/Clippy/31 tests, web build/213 tests, content validation and
ten short worlds passed. All ten fresh ten-year worlds also pass. The full kernel suite passes 1,430 tests
with three existing ignores after correcting the flood-bank test described below. DLL/header, editor and package builds succeeded after resuming. Frozen
native construction readbacks and 24 nearby crowd-contact traces pass. The matched views
measure 12.981/18.230 ms versus 13.066/18.630 ms frame mean/p99 at 1440p while CPU validation
runs concurrently; they are not isolated rendering benchmarks.

The first full-suite run exposed a test assumption: after an hour the flood bank had
four actual workers along its 24-metre front, at five metres per worker. Its `full` flag
was correct; the test assumed there would still be room. The regression now checks no
overbooking, consistency with actual reservations, an empty front, saturation and release
of one place. It restores every activity target before continuing the original duty,
soil-conservation, completion, repair and exact save/load checks. The targeted test passes;
production flood-bank scheduling and capacity rules are unchanged.

The rebuilt package also passed native create/save/load/terrain collision
(`6e73150faab4440bbfc759f4f50b5575`). The thirty-day candidate ran onward in Unreal to
June 30, 13:23, with 1,709 people, 381 buildings, 832 trees and 2,373.3 MiB resident.
Its 1440p frame mean/p99 was 9.478/11.822 ms and GPU mean/p99 8.789/10.127 ms, during
concurrent kernel testing. Building readback and all 24 crowd collision traces passed.
This is a short advancing-world observation, not a city-scale performance certificate.

![The revised village advancing on June 30](M3BuildingSupplies.jpg)

The notables comparison remains **failed**: all twenty individual worlds pass correctness,
but the river fixture's proposals, enacted laws and moved goods exceed aggregate tolerances.
Enacted laws are now 43.2% apart against a 40% limit (the preceding rule was 35.9%, inside);
offices and coastal moved goods return inside their limits. This does not repair the existing
approximation issue or justify changing thresholds. The exact results are retained in
`minimum-resume-notables.log` and the preceding `familiar-current-notables.log`.

Local evidence under `recordings/m3-large-settlement/` uses `minimum-*`: paired five-day
logs/saves, the thirty-day comparison, exact resume result and resumed validation logs.
Native clear control/changed captures are `6ba0c05dab7648c9914b55c793c1a4b4` and
`5f47279ed1ce4f9e9a7be3522ec29544` under `recordings/m2-checks/`. No new game-derived assets
were imported. Save 219, wire 1.114, generator 4, content 200 and grammar versions are unchanged.

## A nearer remembered source for builders

The narrow construction-gathering rule is integrated on the current M3 checkout. If an existing building's current stage needs a material the household
has exhausted, its workers can consider a nearer patch they remember yielding that
material when the preferred trip cannot fit before dusk. The radius reserves the
same work minimum, household water time and return margin used by the activity
scorer. It keeps the original yield ranking, walking limits, knowledge, techniques,
access rules and resource ledger. Digging, food and fuel gathering are unchanged.
The full-day household cache is not overwritten by a person's short-day choice.

From the lived day-455 Willowstead save, the current checkout reproduced the trial:
206.17 kg of thatch gathered and 148.05 kg installed over five days. The unchanged
control gathered and installed none in that interval. Three existing roofs gained
one covering sector each; building 2326 increased from six to seven. No buildings
or resources were added by a diagnostic command. All 64 end-save section digests
match the isolated trial, and saving after day one then resuming for four days
matches the uninterrupted current run exactly.

![The same roof after five days with the original and shorter remembered trips](M3FamiliarGathering.jpg)

These are unretouched crops of packaged screenshots at the same June 4 06:00
camera, focus 721.28,4678.38, zoom 1200, yaw 90. The extra sector moves the edge
of the roof covering toward the centre of the image. The control is
`50b6eb2e06a64d3b81b2b97e3821f212`; the integrated run is
`bb843697fa3c4db382b1588a454d28b4`, under `recordings/m2-checks`.
Native instance readbacks and crowd contact passed at the original yaw-zero
comparison (`9abed6e4225d4a38afc714c0d068153b`,
`5567ab141629497b94bef01d6e5409c6`) and for the advancing
world (`d825a5b18ac547a7b3aeacff69d13dbd`). The latter had 1,706 people and 381
buildings, averaging 11.13 ms/frame at 2560×1440, p99 16.72 ms and GPU mean 9.54 ms.
Kernel tests were using the PC; this is not an isolated performance comparison.
Packaged save/load and collision passed (`d95ae9db1e0141618c64432da5ee78aa`).

Formatting, strict Clippy, 31 commons tests, the web build and 213 web tests passed.
Content validation and ten short smoke worlds passed. The isolated rule already
passed 1,428 kernel tests and ten ten-year worlds. The current full kernel suite also passed 1,428 tests, with three existing skips.
All ten fresh ten-year worlds passed their yearly correctness and economy checks.
The integrated notables comparison reproduced the isolated result: four aggregate
comparisons outside tolerance, with all 20 individual runs passing their checks.
The evidence is `recordings/m3-large-settlement/familiar-current-*.log`.

The additional 25-day Willowstead run has now finished at day 485 with 1,709 people
and 381 buildings. Households gathered 6,859.65 kg and installed 6,627.01 kg of thatch
over this interval. None of the houses finished. There is no matched unchanged
25-day control, so these are observations of the evolving world, not an isolated
estimate of the rule's effect. A read-only comparison of the saved building
presentations counted 60 existing roofs gaining one covering sector each
(`familiar-current-later-sectors.log`).

The end save loaded and advanced in the package (`132b198758094b14a2a70d7ff6330bd1`),
with 1,709 people and all building-instance and crowd-contact checks passing. Its
June 30 13:23 view averaged 11.63 ms/frame, p99 17.36 ms, GPU mean 8.16 ms and
2,311 MiB resident memory at 1440p. Long kernel checks were also using the PC.

![Willowstead advancing after the longer construction run](M3BuildersJune.jpg)

The notables approximation gate remains a known failure, including on the unchanged
baseline: seven of eight comparisons failed there, versus four with this rule and
no newly failing comparison. No thresholds or political choices were changed. The
construction rule is being validated against the current checkout on its own merits,
not presented as a repair to that gate. A separate private new-seat wake-up experiment
reproduced the same three-versus-26-proposal example and was not adopted. Its source
and evidence remain in `recordings/m3-large-settlement/seat-wake-trial`.

This advances natural construction; it does not solve material supply at settlement
scale. The five-day world still lacks roughly 386 tonnes of roof thatch. Dawn shading
is dark, surfaces are repetitive, and characters remain simple. There is no new
geometry or asset extraction in this rule. M3 acceptance remains open.

Reproduce the lived run from `C:/TCE/kernel`:

```powershell
cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --load ../recordings/m3-large-settlement/seed2-1600-day455/g0000000001-manual.tcesave --days 5 --architecture --window 1 --digest --save-to ../recordings/m3-large-settlement/familiar-current-day460
```

Build the package from `C:/TCE` and use `tools/test-unreal.ps1 -Scenario Village`
with that saved snapshot, the focus above, `-FreezeSnapshot`,
`-ValidateBuildingBatches` and `-ValidateCrowdContact`. Omit `-FreezeSnapshot` to
observe the world advancing.

## People on the displayed terrain

The crowd renderer previously placed each person's body above the kernel's coarse
height interpolation. Unreal displays triangles at several terrain detail levels,
so that height can differ from the visible surface. `DrawCrowd` now uses the same
`DisplayedGround` sampling already used for field and vegetation placement. The
kernel still owns horizontal movement and paths; saves and the wire are unchanged.

`-ValidateCrowdContact` reads every retained citizen body transform, subtracts its
age-scaled body offset, compares the resulting root with the displayed mesh, and
traces up to 24 nearby collision surfaces. It does not read the draw-loop position
cache. The before build failed in the actual package, with a maximum 135.197 cm
mesh discrepancy and 1.471 cm nearby collision discrepancy. Evidence:
`recordings/m2-checks/787d78ddc49e405c9b2decd2eb4dafa4`.

The corrected package passed both the frozen day-545 noon save (1,363 people,
`45c7e59c12aa426e8d77508aa5fa4a76`) and the advancing day-455 save (1,705 people,
`eb4f617c37614145accf04c48d4e20c7`). Mesh and collision discrepancies rounded to
0.000 cm; each run checked 24 physical hits. The correction moved 98 and 43 body
roots respectively by more than 3 cm. The largest differences were on distant
terrain, not around the close camera. Packaged lifecycle, collision and save/load
also passed (`1125912e8abe4c6d9bcc30821965306d`).

At 2560×1440 the frozen run averaged 9.80 ms/frame (p99 12.47 ms, GPU 8.94 ms),
and the advancing run 11.28 ms/frame (p99 15.81 ms, GPU 9.81 ms). These are local
observations with a separate CPU diagnosis running, not an isolated speed comparison.
The package built successfully. Kernel/commons/web source remains unchanged from
the accepted tests: 1,427 kernel tests, three existing skips, 31 commons tests,
213 web tests and strict Clippy. The later example-only terrain regression also
remains unchanged. Current build and native logs are `crowd-ground-*.log` under
`recordings/m3-large-settlement`.

![Advancing Willowstead with terrain-aligned body roots](M3CrowdTerrain.jpg)

This screenshot is the actual running village. The README concept has a much richer
landscape, finished material surfaces and convincing people. Here unfinished roofs,
uniform exposed soil and cylinder-like figures remain conspicuous. Terrain contact
is a small correctness improvement; it is not foot IK, terrain-aware gait, indoor
floor navigation, or a claim of photorealism. Camera-driven LOD transitions and
individual foot soles have not been separately validated.

Reproduce from `C:/TCE`:

```powershell
./tools/build-unreal.ps1 -Package
./tools/test-unreal.ps1 -Scenario Village -FreezeSnapshot -Snapshot recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave -FocusX 788.08 -FocusY 4675.45 -Zoom 1400 -ValidateCrowdContact
./tools/test-unreal.ps1 -Scenario Village -Snapshot recordings/m3-large-settlement/seed2-1600-day455/g0000000001-manual.tcesave -FocusX 788.08 -FocusY 4675.45 -Zoom 1400 -ValidateCrowdContact
./tools/test-unreal.ps1 -Scenario Smoke
```

## Hearing attendance reaches the next review

The notables investigation found an omission from ADR-0014 §4's event-driven
deliberation: recent attendance at a law vote enabled an ordinary resident's next
review, but attendance at a case-only gathering did not. The review now includes
recorded attendees of recent gathering hearings under that polity's laws. Existing
membership filtering still decides who may propose. Separate forums do not count
as gathering attendance; no proposal score, voting rule or notable rank changed.
No boundary, save, content or generator version changes are needed.

The new integration regression stages a thin hearing and advances the actual world
to its next review. It fails before the correction and passes afterward. Controls
cover attendance within the review window, its exclusive lower boundary, a separate
forum and no attendance. All seventeen custom, polity and forum tests pass.

The complete twenty-run notables comparison still **fails**, exactly matching the
accepted baseline's aggregates: river-valley proposals 15.4 versus 30.4, enacted laws
7.4 versus 10.6, and polity goods moved 0.049 versus 0.033. All individual worlds pass
their correctness checks. This correction therefore does **not** close the
approximation failure; no tolerance was weakened. The private saved-history audit
also confirms repeated elections with fewer candidates than a nine-seat council's
quorum. It does not establish a defect in election or voting rules.

Evidence is under `recordings/m3-large-settlement/notables-hearing-*`, including
the failing-before test, targeted suite, unchanged content fingerprint, and full
gate JSON/log. The gate ran the optimized `simcheck` host, SHA256
`c0f8064666908c64aa154803c73e75a73a3f7803ca59370054025b9cdda2c13d`.
Elapsed validation times overlap other tests and are not performance benchmarks.
The full kernel suite passes 1,431 tests, with three existing ignores across 101
targets; strict clippy and formatting pass. All ten fresh ten-year smoke worlds
pass. Commons passes 31 tests and its code checks; the web builds and passes 213
tests. Content validation and the native C header check pass. The custom suite was
rerun after making the test fixture's law/hearing timestamps chronologically valid.
The editor/game package and material compilation guard pass. The published kernel
DLL and packaged DLL match SHA256
`56d797ec8ae0ca7b493c07c9ea52bf4e123c8e89e74fa215729b805865bb253a`.
Packaged lifecycle check `af7031c7b19b415196338fad31f85d8f` creates, saves, loads and
quits with 32 people, valid collision and ground cover. Live village check
`e7c551949a3644e391ade2f9c1f49b38` loads the existing day-545 noon save and advances
to about 13:23: 1,335 residents, 389 buildings, 36,636 building instances in twenty
pools, 930 trees and 2,410.2 MiB resident memory. Building readbacks, all crowd roots
and 24 collision traces pass; the 581-segment trail survey has zero missing interior
midpoints and zero grass/trunk overlaps. Frame mean/p99 is 8.653/11.131 ms and GPU
8.117/9.998 ms at 2560×1440. This is a compatibility check, not a performance gain
or mature-city acceptance.

```powershell
tools/test-unreal.ps1 -Scenario Smoke
tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave -FocusX 796 -FocusY 4720 -Zoom 2200 -Yaw 90 -ValidateTrails -ValidateBuildingBatches -ValidateCrowdContact
```

![Latest running village after the hearing scheduling correction](M3VillageReview.jpg)

The capture documents the running package; the integration test establishes the
decision-scheduling correction. This changes no visual system. Comparison with the
README concept still shows sparse understory, limited plant variety, unfinished
roofs and very simple human geometry. M3 remains incomplete.

## Woodland understory

Four CC0 Poly Haven Fern 02 variants now provide a low woodland layer. They use the
existing ground-cover candidate sampler and shared cap, with saved woody habitat
choosing eligible locations. Water, steep ground, building plots, cleared fields and
surveyed trails exclude them. Each variant's rotated bounds and maximum wind bend
participate in clearance; no per-plant actors or simulation-owned resources were added.
The same state remains valid when this visual layer is disabled.

The source workflow records URLs and source/prepared SHA256s, removes display offsets,
preserves UVs, and assigns fixed-root wind weights. Four 1K maps and one material serve
all four variants. Unreal exports inspected again in Blender preserve the exact triangle
counts (784/2,384/2,248/816), UVs, metre scale and zero weight for all sampled vertices
within 2 cm of the roots. The [asset guide](../../art/vegetation/README.md) gives reproduction
commands and explains the seasonal/drought tint approximation. No additional installed-game
assets were extracted; proprietary incoming content remains isolated.

![Actual running summer woodland with ferns](M3Understory.jpg)

This seed-12 world reaches day 100 and continues running while captured: 32 people,
549 ferns and 5,530 total ground-cover instances. The broad leaves and local shadows
are more legible than the previous grass-only layer. Ground coverage is still sparse,
tree variety limited, and the water edge and broad terrain surfaces remain far from
the README concept. This is a vegetation presentation improvement, not photorealism
or new plant ecology. Individual growth, harvest, succession and species niches remain open.

![Winter foliage follows the kernel snow line](M3UnderstoryWinter.jpg)

The separate seed-7 winter run has 34 residents and 1,634 ferns. Kernel dormancy is 1,
snow line 0 m and soil saturation 0.963; all four pools bind the same weather material.
Snow changes surface shading, not geometry, burial or structural snow load.

At 2560×1440 on the RTX 4070 Ti, the same paused 528-person/124-building saved world
and camera were checked with `UnderstoryShare` 0 and the default 0.55. Both timing runs
omit the full-scan diagnostic. These are short observations, not a population-scale gate:

| View | Ferns / total cover | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
| --- | ---: | ---: | ---: | ---: |
| Disabled control | 0 / 6,135 | 7.245 / 8.233 | 6.700 / 6.979 | 2,215.6 |
| Default | 268 / 6,144 | 7.266 / 8.157 | 6.716 / 6.977 | 2,219.4 |
| Live summer, 32 people | 549 / 5,530 | 6.892 / 7.935 | 6.464 / 6.824 | — |
| Live winter, 34 people | 1,634 / 2,959 | 7.531 / 8.803 | 6.984 / 7.535 | — |
| Frozen woodland, 10,024 people | 402 / 1,801 | 13.118 / 14.853 | 6.603 / 6.914 | 2,666.1 |

The total can differ slightly because the selected fern and grass bounds exclude different
edge candidates. The fixed cap is unchanged. The 256 budget admits 50 total instances,
five ferns; zero admits none. The camera/terrain diagnostic retains 5,012 common poses
after a 32 m view shift, restores all 6,897 instances including 859 ferns exactly, and
passes 20 terrain edits with collision restoration. Its frame p99 is 12.056 ms and edit
p99 3.016 ms. All four fern pools have zero root/collision error at the measured precision,
with 24 collision traces per pool. Full-scan plot exclusions agree with the spatial filter.

Reproduce the matched village with `tools/test-unreal.ps1 -Scenario Village -Snapshot
C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave
-FreezeSnapshot -WoodlandView -Zoom 1800`; add `-UnderstoryShare 0` for the control,
or `-ValidateFoliage -RequireUnderstory` for the acceptance checks. Summer uses
`-Scenario Woodland -Zoom 900 -ValidateFoliage -RequireUnderstory`; winter uses
`-Scenario Winter -WoodlandView -Zoom 1200 -ValidateFoliage -RequireUnderstory`.
The edit check is `-Scenario Spike -ValidateFoliage -RequireUnderstory`.

Evidence under `recordings/m2-checks/`: control `5f67892e36934d4383ab4f15b703264e`,
default timing `9209c849fd404d7db1cb7899062bf917`, full scan
`81a3c63ebe5a4c95888cedacc303b306`, summer `8ce491695191472395c2659254212495`,
winter `a16f1fa18a5d4708bf753b00534bc6f6`, terrain `08c7ec3a6b944a5fa5664a7674ff4f7a`,
256 budget `95538e6a387e45fe95de7c9f9e413f2c`, and disabled budget
`feba6d5995b5434aa1b26b67e91770c0`. Build/import/roundtrip logs are
`recordings/m3-large-settlement/understory-*`. The editor/game builds and shader cook
pass after fixing the initial C++ mesh pointer type error. Kernel, schema, content,
save and web sources did not change; the preceding hearing slice's full checks still
apply to those unchanged sources. M3 remains incomplete.

The 10,024-person woodland check (`bd2c7b457a5b47e781527a8ec4d10e4f`) loads the
existing `seed2-10000-day30` snapshot with `-FreezeSnapshot -WoodlandView -Zoom 1800
-ValidateFoliage -ValidateBuildingBatches -ValidateCrowdContact -RequireUnderstory`.
Its 1,899 designs remain unfinished; this is an oversized founding-band stress case,
not natural city growth. The separate advancing overview
(`4231f9dd4e314790a00f6f70ceb47770`) reaches 10,023 people/1,901 designs and 385 surveyed
trail segments. Building, trail and crowd-contact checks report success, but the wrapper
fails its deliberately requested positive-fern assertion: this camera is over open settlement
ground and has zero ferns. Its frame mean/p99 is 14.234/17.117 ms and GPU 6.176/6.486 ms,
with 3,053.1 MiB resident. Do not call this an all-passing 60 fps result or attribute that
timing difference to fern rendering. The explicit woodland follow-up exercises the layer.
Lifecycle/save/load passes separately (`ffecefb3536c4efe9ed58e5b52271f70`).

## Replacing an unfinished ruin

An unfinished building could collapse and still be selected as construction work.
The household then spent labor and materials on its abandoned stages, and eventual
replacement cleanup ignored it because it had never finished. The regression reproduces
11.3 wasted labor hours after saving and reloading the collapsed frame. A separate
domain test reproduces 8 hours accepted by stale queued work.

The fix excludes ruins from ongoing projects, rejects their construction work without
consuming materials, and clears a same-use ruin when its replacement roof goes on.
Standing damaged structures remain eligible for work. This uses the existing design,
knowledge, location, resource, labor and shelter systems; no prefab or recovery script
chooses the replacement. No persistence format or world-generation version changes.

`m3_rebuild_world` first lets agents design and raise their own frame, then injects
**controlled post failure**. It round-trips the collapsed snapshot with exact raw
section digests and lets normal decisions continue. The original project must receive
no further stage progress. A replacement must use materials, have an observed construction
phase, restore shelter, move the household home and clear the ruin.

| River-valley seed, 32 founders, 512² map | Original → replacement | Days after controlled failure until roofed |
| --- | --- | --- |
| 2 | 91 → 111 | 25 |
| 3 | 64 → 82 | 50 |
| 7 | 71 → 90 | 160 |

Seed 3's household consumed 1782.49 kg timber and 2391.91 kg thatch in construction
after reload. These are household flow totals, not an itemized single-building bill.
Its replacement was roofed at minute 192300 with final finishing still underway;
34 people remained in the world. This does not claim all seeds recover, natural
collapse frequency is calibrated, or larger settlements now obtain enough roof materials.

Reproduce the snapshots from `kernel/`:

```powershell
cargo run --locked --profile simcheck -p civ-sim --example m3_rebuild_world -- C:/TCE/recordings/m3-rebuild/seed3 3
```

The example writes source snapshots, boundary payloads and JSON receipts for `before`,
`collapsed`, `during` and `after`. `tools/test-unreal.ps1 -Scenario Rebuild
-RebuildEvidence C:/TCE/recordings/m3-rebuild/seed3 -RebuildPhase resumed
-ValidateBuildingBatches` loads the collapsed snapshot and runs the packaged kernel to
the observed roofed state. The four other phase names inspect those frozen snapshots.
Native editor/game build, cook and package pass with DLL SHA256
`a517d16f139573b774d3e39cbd11b5dd1f7d298291a87a892c1c4940dc8ae33a`.
All four frozen states match their saved minute and building stage/state. The resumed
run loads the collapse at minute 120300 and reaches minute 192300 with replacement
82 progressing through stages 0/1/2/3/4; all retained building instance transforms and
surface values match assembly. Lifecycle/create/save/load/quit passes separately.

| Native check | Evidence directory under `recordings/m2-checks/` |
| --- | --- |
| Before: standing frame 64, walls 9.77% | `b9b79d0827e545d393f4fc38fb50c125` |
| Collapsed: ruin 64, unchanged abandoned progress | `ceb400252fc5460aa8757a0c8fa9c362` |
| During: replacement 82, walls 1.14% | `d35d28d9119d4bf080631dd6b602f88b` |
| After: replacement 82, roofed, finishing 11.81% | `54cc5481553a4ac7bf5153fad92732d0` |
| Resumed collapse → roofed replacement | `2fcae5bf4ca64edfbb1d4637410edf51` |
| Resumed run with required in-progress observation | `4c51c37d55894ec7b1d160fe4ec6df12` |
| Lifecycle | `3f5da6fee6b34682b1456c6318c0a988` |
| Existing 528-person village, buildings and foliage | `b6fdf74959e641b282a5a924762d7f57` |

![Roofed replacement after running from the collapsed snapshot](M3Rebuild.jpg)

[Original frame](M3RebuildBefore.jpg), [controlled collapse](M3RebuildCollapsed.jpg)
and [replacement under construction](M3RebuildDuring.jpg) are full 2560×1440 native
frames, converted to JPEG without retouching. Frozen views focus the respective old
or new structure; they are not a fixed-camera comparison. The resumed capture follows
real simulated time advancement. Compared with the README concept, the structural
transition is legible but people remain primitive, the ground is uniform, roof surfaces
are too smooth and the scene lacks environmental detail. This is behavioral correction,
not a claim of photorealism.

These small 32–34-person native checks ran alongside CPU regression work. Their frame
p99 values of 6.675–9.312 ms are diagnostic only; they establish neither a controlled
speed comparison nor settlement-scale performance. Validation passes: 1,433 kernel tests
(three existing intentional ignores, 101 targets), kernel/commons formatting and strict
all-target Clippy, 31 commons tests, web build and 213 unit tests, content validation and
all ten fresh ten-year smoke worlds. Native material/panel checks and building batches
pass in each recovery phase; the older 528-person save retains 268 ferns in 6,144 ground-cover
instances and passes all foliage/contact comparisons. Schema and browser checks were not
rerun because their sources did not change. The earlier notables approximation failures
remain an open issue from their last recorded run; that aggregate gate was not rerun here.

## People show their current physical activity

Wire 1.115 adds a presentation action derived from the kernel's current step. A
household's decision to build includes travel and waiting, so the activity name
alone cannot safely choose a work animation. Detailed and accelerated snapshots
now preserve that distinction; accelerated snapshots still omit route paths.
Household-resolution presentation uses its existing day blocks. No additional
decision, labor, material consumption or saved state is introduced.

Unreal's existing instanced primitive people now bend for low work, move their arms
for building/making/eating, sit while resting and lie down while sleeping. Sleep
poses follow the displayed terrain slope. Animation phase follows the displayed
simulation minute and stops with it. At most 128 nearby people within 80 metres
have jointed arms and legs. The remaining nearby people use four limb instances;
people beyond 250 metres keep only their body. Existing carried-load observations
still determine bundles. No new character asset or tool is invented.

![An agent preparing the field it chose to work](M3FarmingAction.jpg)

[Five seconds of the advancing simulation](M3FarmingAction.mp4),
[foundation work](M3BuildingAction.jpg) and [sleep at night](M3SleepingAction.jpg)
show the actual world and inspector. The source video contains 97 full-frame native
captures assembled at their recorded request times (5.08 seconds), without retouching
or frame interpolation. Source run: `91dfe10c40854c4daef23611b1345817` under
`recordings/m2-checks`; the observed kernel advances from minute 85568 to 85575 while
recording. Recording itself costs frame time and is not a performance result.

`m3_actions_world` captures ordinary walking, gathering, building, farming and sleep
decisions in seeds 2, 3 and 7. It supplies no activities, resources or knowledge.
Each receipt in `recordings/m3-actions/seed<seed>` names the source save, minute,
person and focus. Final seed-3 native frozen checks all pass:

| Action | Native evidence directory |
| --- | --- |
| Farming | `9bfbea1e529c4b39beb29a0d04e709c0` |
| Building | `cb69bd75d35143c58d3e54099d632965` |
| Sleeping | `16f65ceec3994409926ca82805488bfb` |
| Gathering | `820e909e38ce49ab9bd6b904f3a203d6` |
| Walking | `4f7610e925874c199429fa7e37c06f83` |

The inspectors and retained instance transforms agree with the saved activity.
Native checks also retain ground contact through three camera/terrain-detail
transitions in the 528-person village (`3959ebf97e464995bb98ff2b933a10a1`), load the
10,024-person stress world (`3d4015329932478380d2b79440c8b73d`), and pass new-world
save/load/collision lifecycle (`255f7428f82b49429bff5b9aa87b036a`). The 10,024-person
run measured 18.898/26.074 ms mean/p99 frame time while CPU regression jobs were
active; it is diagnostic, not a quiet comparison or a 60 fps acceptance result.
After the CPU jobs finished, the same 1440p frozen stress view measured 13.774/15.105
ms frame mean/p99, 6.489/6.747 ms GPU and 2,654.7 MiB resident memory. It rendered
10,024 bodies and 29,240 limb instances across 1,899 unfinished buildings. Source:
`3c07bc98b12947499da5e5518d99bb08`. The quiet 528-person/124-building view measured
6.042/6.945 ms frame, 5.506/5.743 ms GPU and 2,195.4 MiB
(`fc5d3a6921b24e8bb01a0deca9d3a7f2`). These are limited scenarios, not natural city
growth or general city-scale acceptance. They are not paired old/new benchmarks.
The separate advancing run (`f868ffd2c9bb44cc955f3ca5d2eca495`) passes with 10,023
people, 1,901 buildings and 619 fields at minute 131058. Frame mean/p99 is
13.994/16.121 ms, GPU 6.185/6.491 ms, resident memory 3,037.5 MiB. Its final
nighttime snapshot has 10,022 sleeping people and one resting person; this is not
a daytime city-work benchmark.

Final kernel fmt, strict all-target Clippy and 1,435 tests pass (three pre-existing
intentional ignores, 101 targets). Commons fmt/Clippy/31 tests, web build/213 tests,
schema freshness, content and all ten short smoke worlds pass. The browser sweep
initially had one infrastructure failure: Windows assigned port 6665, which Chromium
refused before navigation. Commit `5f8b4c6d` probes the existing Fetch port policy,
closes rejected hosts while preserving their saves, and retries without disabling
browser protections. The injected rejection/preservation and unrelated-error checks
pass; a complete rerun passes 30 browser tests with 15 opt-in skips.
See [Fetch port blocking](https://fetch.spec.whatwg.org/#port-blocking).

The DLL/header, editor/game build and package pass. Library SHA-256:
`509d819379efba4b8de0c333a656b1554e6c3f230e7399982bc3cbd032a43bbb`.
Logs are `recordings/m3-large-settlement/actions-*`. The preceding recovery slice's
ten-year evidence applies to the unchanged agent decisions; it was not rerun here.
The earlier notables approximation failures remain open and were not retested.

Reproduce a frozen action after building the current DLL/host and package:

```powershell
cargo run --locked --profile simcheck -p civ-sim --example m3_actions_world -- C:/TCE/recordings/m3-actions/seed3
# Run cargo from kernel/, then this command from the repository root:
$r = Get-Content C:/TCE/recordings/m3-actions/seed3/farming.json -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $r.save -FreezeSnapshot -FocusX $r.focus_x -FocusY $r.focus_y -FocusPerson $r.person -Zoom 600 -ExpectedAction farming
# Replace -FreezeSnapshot with -LiveSnapshot -RecordFrames to capture motion.
```

Compared with the concept art and earlier upright-only citizens, visible behavior
is clearer. The people remain obviously primitive: no realistic skin/clothes,
hands, tools, foot placement, work-surface contact, transition blending or interior
occupancy. Co-located family members can overlap. The generic work poses do not
reconstruct each craft's movements. Terrain surfaces and architecture remain far
from photographic realism. This advances M3 presentation without closing M3 or
the later crowd-animation milestone. No new proprietary assets were imported.

## Worked ground follows excavation

The observer now consumes the existing `GetEarthworks` response. A platform, pit or
spoil heap with positive work and moved volume clears decorative vegetation from
its footprint and blends the existing CC0 scanned soil into the terrain. Plans and
empty works expose nothing. Linear banks, ditches and enclosure sectors are not
misread as rectangular clearings. The kernel still owns excavation, materials,
elevation and persistence; no new simulation or boundary state was introduced.

The first implementation used a 1024² single-channel cache at half-metre resolution, covering
512 m around the camera. It retained 1 MiB on each of CPU and GPU. World-aligned
64 m cache moves keep coverage fixed; a 16 m edge fade hides the finite cache.
Only footprint changes invalidated it. [Worked ground and foot traffic](#worked-ground-and-foot-traffic)
supersedes this with two channels. Vegetation uses the actual full footprints outside that cache too.
The shared scanned soil keeps its normal, roughness, weather and snow response.
There are no extra Actors or surface meshes.

![Existing excavations now expose ground and clear plants](M3WorkedEarth.jpg)

[Same world, minute, camera and daylight before the change](M3WorkedEarthBefore.jpg).
Both full-frame 2560×1440 captures use seed 7's lived 528-person village at minute
1,808,003, focus 5983.09,5516.68, zoom 1800. The native baseline package is the prior
physical-action implementation. Source runs are `a76d8ed33e9348f5bcf54935328262ae`
and `5cb75661ee40446483f0f8cfb665a08e` under `recordings/m2-checks`; the source save is
`67e2c820e9664a8db9122429476ead6e/worlds/bench-07070707/g0000000002-manual.tcesave`
under the same directory. The earlier package advanced the existing world normally
to produce that snapshot; no sites, goods or construction knowledge were injected.

`bench_village --load <save> --days 0 --earthworks` independently lists 147 pits,
24 spoil heaps and 50 ditches. Unreal's 171 worked rectangles match the first two
groups. The excavation view checks 46 nearby centres; the village checks 123,
6,241 interior/background texels, material bindings and every retained grass/tree
instance. All pass. Three camera moves compare 524,288 / 262,144 / 524,288 overlapping
texels with zero differences. Existing full-scan vegetation-placement oracles pass.
The advancing village receives a new earthwork revision without rebuilding an
unchanged mask, and ends with matching coverage and plants at minute 1,808,003.
Native lifecycle and 20 terrain edits with collision restoration also pass. The
10,024-person snapshot adds 239 grading platforms (one partly worked), 49 pits and
49 spoil heaps: all 337 match the independent inventory. The day-1/day-6/day-30
saved samples contain no wholly unstarted rectangular works, so planned-work
suppression is a code guard, not a claim about that native sample.

Kernel fmt, strict all-target Clippy and 1,435 tests pass (three existing ignores,
101 targets); commons fmt/Clippy/31 tests and web build/213 tests pass. Editor/game,
asset compilation, cook and packaging pass with the existing validated kernel DLL.
No protocol/schema/host/web behavior changed, so the prior browser/schema gates
were not rerun; the prior ten-year suite covers unchanged simulation behavior.
The known three notables aggregate failures remain open and were not rerun here.

Quiet 2560×1440 checks after the CPU jobs finished:

| Frozen view | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
|---|---:|---:|---:|
| 528 people / 124 buildings | 6.033 / 6.898 | 5.522 / 5.759 | 2,199.5 |
| 10,024 people / 1,899 unfinished buildings | 13.805 / 15.119 | 6.469 / 6.726 | 2,677.8 |

Sources: `b761053274164a0fa1303363a4605eba` and `19e75a24dac14233afe461a2f45db13c`.
Initial cache builds take 1.597 and 1.788 ms respectively. This is a short frozen
rendering check, not city-scale behavior acceptance. The earlier 14.648/18.584 ms
stress run overlapped the kernel suite and is diagnostic only.

Reproduce from `C:/TCE`:

```powershell
./tools/test-unreal.ps1 -Scenario Village -Snapshot <save> -FreezeSnapshot -FocusX 5983.09 -FocusY 5516.68 -Zoom 1800 -ValidateFoliage -ValidateEarthworks -ExpectedWorkedEarthworks 171
```

For the camera-cache check, use the older day-1195 save, focus 7034.90,2773.33,
zoom 900 and add `-ValidateTrailCache`. Logs use
`recordings/m3-large-settlement/earthworks-*`. No new asset extraction/import or
licensing claim was needed; the existing Poly Haven CC0 soil scan is reused.

**Limits:** the coarse kernel heightfield still makes these small excavations look
smooth. This does not add detailed pit faces, loose-spoil geometry, deposit-specific
materials, spoil erosion or recolonization. The captured village does not exercise
wholly unstarted platform suppression. The separate stress view exercises grading.
The README concept's natural terrain detail, varied vegetation
and believable buildings/inhabitants remain far ahead of this surface improvement.
M3 remains incomplete; this does not close M6 linear-earthwork presentation.

## Seasonal broadleaf woodland

Poly Haven's CC0 Tree Small 02 now supplies one branching tree form within the existing
woodland candidates and total budget. Its prepared Nanite mesh has 69,308 triangles,
three shared material slots and ten 1K maps. Source/prepared hashes, scale, normal repair
and reproducible commands are in [the vegetation guide](../../art/vegetation/README.md).
No proprietary game asset, resource stock, species state or simulation decision was added.
The kernel's saved habitat, water, building plots, field clearing and worked earth remain
the placement constraints. Root contact follows displayed terrain; wind and snow use the
same kernel weather as the firs. Calendar dormancy tints and removes connected leaf islands.

![Broadleaf trees in the lived 528-person summer village](M3BroadleafSummer.jpg)

![Bare branches in the 34-person winter village](M3BroadleafWinter.jpg)

These full-frame 2560×1440 native captures are separate lived worlds, not a seasonal
before/after of one tree. Summer loads the saved 528-person world at minute 1,808,003
(June 10, year 4, 13:23), focus 7197.43,2951.88, zoom 900. Winter loads the ordinary
300-day seed-7 world (December 26, 13:24), focus 793.28,1961.97, zoom 900. The winter
inspector and material check agree on dormancy one and snow; exposed branches are visible.
The JPEGs are quality-94, full-resolution encodings without cropping or retouching.

At identical saved time, camera and quality settings, the [fir-only control](M3BroadleafControl.jpg)
and [mixed palette](M3BroadleafMixed.jpg) retain exactly 2,122 woodland candidates. The new
palette replaces 355 with broadleaf instances. The smaller irregular crowns break up the
conifer repetition, but the README concept's dense layered vegetation and natural terrain
remain far ahead. Sparse ground, a single repeated tree form, simplified bare branches,
straight crop rods and primitive inhabitants remain obvious. This is not photorealism.

| Frozen 1440p view, RTX 4070 Ti | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
|---|---:|---:|---:|
| 528 people, fir-only woodland | 7.465 / 8.673 | 6.908 / 7.216 | 2,285.3 |
| Same world/camera, mixed woodland | 7.375 / 8.483 | 6.829 / 7.123 | 2,285.8 |
| 10,024 people, mixed woodland | 13.645 / 15.994 | 6.577 / 6.881 | 2,746.6 |

The first pair uses `-WoodlandView -Zoom 1800`, then `-BroadleafShare 0` for the control.
The stress view has 1,899 unfinished buildings and 1,251 trees, including 188 broadleaf.
These short frozen measurements show no obvious palette cost in this view; small timing
differences are not a speedup claim. The stress world is an oversized founder scenario,
not evidence of a naturally developed city or long-running city performance.

Editor/game build, import, cook and package pass. The initial import exposed nearly-zero
normals; source cleanup fixes them and the final package has no matching warnings.
Summer advancing woodland, winter, retained plant contact/exclusions, twenty terrain edits
with exact camera/terrain restoration, a 256-tree shared cap, zero trees, and zero broadleaf
share pass. Native create/save/load/quit passes. The 171 worked-earth footprints and trail
cache checks pass with all three tree pools. Kernel/commons/web/schema sources are unchanged
from `c225e552`: its passing 1,435/31/213 gates are reused rather than rerun. Prior browser
and schema gates remain applicable; no new ecological or construction behavior is claimed.

Evidence under `recordings/m2-checks/` (ignored logs and original PNGs):
`fe80ca529c934974bfaf7a80fc0644db` summer close;
`8fe8e32f760242bcbc142d552d022272` winter close;
`6360d027ee9a496f8b30b53270c97619` control;
`9173d37cbd564c68bd791d3c896e711b` mixed;
`c23738ed03294e3eba9e1682c1f8eb53` stress;
`670d4f22790f4d03b1ebc0038badb6dd` advancing woodland;
`8c535b038f1e4038a457265357279b33` terrain edits;
`37d2b17e8f3943a6b8f36c1a7109acf1` limited budget;
`9a708cbbd49d4063ac230d2d805bec28` disabled;
`44238d958eca43978919599aca2baf5d` lifecycle;
`96ea820fc04a41d0adfb6d2af0081861` worked-earth/cache.
Summary logs are `recordings/m3-large-settlement/broadleaf-*.log`.

## Cereal canopies and harvest

The original kit retains 64 planting sites per patch but now gives each a curved main
culm and two shorter shoots. Leaves join the curved stem and each headed shoot carries
an emmer ear. Harvested stubble retains the corresponding roots and lower curve. The
headed mesh grows from 8,832 to 28,416 vertices; there are still four stage meshes and
one shared 20,000-instance budget, with no new actor or runtime mesh generation.
These are presentation shapes, not simulated shoot counts, extra yield or new farming
knowledge. Kernel growth, accumulated water, wind, reaping and resource use are unchanged.
[Preparation and botanical references](../../art/vernacular/README.md) document the approximation.

![Revised canopy in the running 140-day world](M3CerealCanopy.jpg)

The [same saved harvest before](M3CerealBefore.jpg) and [after](M3CerealHarvest.jpg) retain
minute 323364, field 89 at 31.57% reaped, and 650 headed/650 cut patches. Both use zoom
1400 and the existing stage-aware camera. A denser, less rod-like canopy is visible;
patch seams, uniform coloration and a regular planted texture remain. This is progress
toward the README concept's agricultural detail, not a photorealistic field.
All three captures are unretouched, full-frame 1440p JPEG encodings of native PNGs.

| Saved harvest, RTX 4070 Ti | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
|---|---:|---:|---:|
| Previous geometry | 5.986 / 6.387 | 5.456 / 5.780 | 2,257.8 |
| Curved shoots | 6.228 / 7.641 | 5.683 / 5.937 | 2,334.1 |

The added geometry has a measurable cost in this view; it remains within the village
budget. The after run overlapped restoration of incidental source assets, so whole-frame
tail differences are not isolated GPU cost. No compiler or other simulation was running.
A 1,704-person saved view with 9,475 leafy patches passes at 6.864/8.852 ms frame
mean/p99. The live 140-day seed-12 world shows 2,650 headed and 350 leafy patches at
7.189/8.412 ms, GPU 6.660/7.058 ms. It validates 68 root/water samples across six fields.
The separate 10,024-person overview measures 14.433/16.779 ms, GPU 6.490/6.805 ms and
2,718.8 MiB. It contains only 5,646 unchanged seedling patches, so it is a regression
check, not a large mature-field benchmark; its p99 exceeds 16.667 ms. City-scale acceptance
remains open and the oversized founder scenario is not natural city growth.

Blender reimport checks 192 stems/ears, 576 attached blades, 2,688 awns, common roots,
curves at harvest height, patch bounds and nondegenerate triangle UVs. The first Unreal
import exposed missing stubble UVs. The new check fails on that asset, then passes after
face-aligned UVs; the final import/cook/package has no matching tangent warnings.
The initial source baseline also passed its preceding 64-stem checks. Native frozen
harvest, leafy growth, live headed and seedling stages, contact/exclusion, wind/water
bindings and lifecycle/save/load pass. No Rust/commons/web/schema code changed; their
passing `c225e552` gates remain applicable and were not needlessly repeated.

Evidence under `recordings/m2-checks/`: `772f68331eac4a6ca1a565f1bdae83af` before,
`767f5e972f6b4b6e95c3b05e0a6917b9` after, `d988475459994d5781dd803282c94286` leafy,
`5d95c5b006034497bba1579eb32dcba6` live headed, `250bab970e8a4a698439e8c7576f4efd`
seedlings, `010c422099df405f8984d8a93fafadae` stress, and
`0dea41a613c04901a745ad0c0cb0b3c8` lifecycle. Logs use
`recordings/m3-large-settlement/crop-tillers-*`.

Reproduce the matched harvest from `C:/TCE`:

```powershell
./tools/test-unreal.ps1 -Scenario Crops -Snapshot C:/TCE/recordings/m2-checks/c7dd084accb240418d49fe3fece2721e/worlds/living-valley-383c44b3/g0000000003-manual.tcesave -FreezeSnapshot -ExpectedCropStage stubble -Zoom 1400 -ValidateFoliage
./tools/test-unreal.ps1 -Scenario Crops -CropDays 140 -ExpectedCropStage headed -Zoom 900 -ValidateFoliage
```

## Roomier workshop reuse

The kernel's daily workshop review now compares a firm's recent concurrent workers
(the existing 60-day record) with work places expanded from its saved building design.
A crowded firm can reuse a larger idle roofed workshop of its own household, choosing
the smallest sufficient capacity or the largest available improvement. The vacated
shell passes through the existing assignment to firms without one. An unfinished
replacement already assigned to the firm prevents another move. Geometry, condition,
plots, stocks and equipment are unchanged; this is reuse, not construction or an extension.
The next work destination uses the existing `firm_site` path. Firms with fixed tools
(even worn ones) or active batches stay at their existing site; relocation of installed
machinery is not modeled. The 27-test homes suite covers that constraint.

A new regression exposed an existing observer-cache defect: adding firm IDs together
did not notice the same firm moving between buildings. The revision now mixes each
building's contribution. The test failed at identical revision 341370 before the fix,
then passed with the boundary naming the old empty shell and the newly occupied one.
No wire, save, content or generation version changes.

Validation on base `f2a9935d`, branch `codex/unreal-m3-living-structures`:

- Final kernel suite: **1,439 passed, zero failed, three existing ignores, 101 targets**.
  This includes **27 homes and 114 roundtrip tests**,
  including exact physical land comparison, daily decisions and every saved section.
  Final strict all-target Clippy and formatting pass. Commons 31 and web 213 tests,
  web build, content validation and ten fresh ten-year smoke worlds pass. Browser:
  **30 passed, 15 existing opt-in skips**. The final station guard then passes a
  refreshed complete kernel suite, strict Clippy and another ten ten-year worlds.
- DLL/header and final Unreal build/import/cook/package pass. DLL SHA256:
  `b8827f1a688ae03ac15ebb93b4f6222b4b0cded0b6d0f3d12ccf5c98cdd61206`.
  Final safeguard lifecycle: `2632ae5a51104b47ba6ed8663309bf0c`;
  final workshop snapshot: `1beb99bb18ae44cdabf28561a7bd45c3`.
  Controlled before/after snapshots: `19a514cb4cc04aaebdf48f8a89dbdf73` and
  `015689c199d44fc2aa1d13ca2ea01280`; building batches, foliage, people contact and
  actions pass. The inputs deliberately seed shells and work history. They verify
  integration, **not naturally occurring crowding or construction**.
- The old 528-person seed-7 save lived another 180 days, ending with **302 people,
  727 fields and 127 buildings**. Its hall completed; three more huts exist. There
  are still no dedicated workshops, so this run does not establish reuse frequency.
  Saved records add **224 starvation deaths, seven other deaths and two departures**.
  This large-settlement survival concern remains open despite passing small smoke worlds.
  Read-only `--architecture` output now includes cumulative recorded death causes,
  departures, workshop capacity, recent workers, assignment and camera focus.
  A 60-day replay with the final safeguard finds 112 of 123 households already below
  a week's food in the starting save (median **4.69 days**), median zero on days 10–40,
  and **90.78 days** at day 60, after the harvest begins. Population again reaches
  300, with 223 starvation deaths by day 60. This points to a pre-harvest supply gap,
  not an observed processing blockage. No food, population or survival rule was tuned.
  Household food/readiness counters use the existing stock and spoilage functions.
- Advancing native winter village: `693135dbbe55413c9e5218753d138243`, 302 people,
  127 buildings, 1,898 nearby trees, 176 worked earth records; batches, foliage,
  root/contact and worked-earth validation pass. Frame mean/p99 **7.054/9.388 ms**,
  2,372.4 MiB resident. Other validation ran concurrently: these are observations,
  not an isolated performance comparison or a city-scale acceptance result.

![The actual continued village, December of year four](M3WinterContinuation.png)

The full-frame 2560×1440 capture is unaltered. Compared with the README concept,
ground is sparse, roofs are smooth, people remain primitive and far terrain is coarse.
No asset extraction/import was needed for this behavior change. M3 remains incomplete;
physical extensions, more natural architectural evolution and survival at larger scales
need further work. Logs use `recordings/m3-large-settlement/workshop-adaptation-*`.

## Continuous crop canopies

The exposed grid came from a source-mesh rule that turned edge stems and leaves
inward at each rendering patch. Removing that rule lets neighbouring canopies overlap
naturally. Roots remain in their original planting cells; stems, leaves and ears stay
attached, and cut stems retain their corresponding lower curves. Vertex counts,
instance counts, growth/water inputs, crop yield and the shared 20,000-patch cap do
not change. No game-derived assets or new dependencies were used.

![The same saved field after removing inward edge bending](M3CropContinuity.png)

[Matched before capture](M3CropContinuityBefore.png). Both are unaltered full-frame
2560×1440 captures of the same July 19 save, zoom 1400, with **2,650 headed and 350
leafy patches**. The continuous canopy is visibly improved; uniform color, repeated
plant forms and broader landscape realism remain incomplete.

Validation on base `163781e6`:

- Blender baseline and revised export validation pass: 192 shoots/ears, 2,688 awns,
  attached blades/ears, identical stage roots, grounded stems, cut curves and usable UVs.
  The new check requires canopy overhang on all four edges while keeping roots inside
  the planting cell. Python parsing passes for all three touched scripts.
- The first Unreal import rejected the obsolete one-metre canopy bound. The corrected
  check verifies measured centimetre extents for each stage (adult 127.4 × 128.1 cm),
  with the original grounded pivot constraint. Editor/game build, import, cook and package
  pass. Cook reports pre-existing `_Del/1..3` cleanup directories; no mesh/UV warning.
- Native baseline `9131b5f2c0274dca9a601a88ae34aa89`, changed
  `c89c91202f1648c996d9f05bf6ac8e8f`, and live 140-day world
  `828a6d77bf1c461ca1d11680cc7121d5` pass water/wind/root and retained-foliage checks.
  Harvest `3e9cb2b6b762415e8a95216e327d880f` retains **650 headed / 650 cut patches**.
- After other jobs exited, quiet 1440p check `d7d50f5425544cc8a55ac76fd17316b7`
  measures frame mean/p99 **7.043/8.079 ms**, GPU **6.488/6.763 ms**. Earlier baseline
  and changed captures overlapped CPU validation, so they do not establish a speed gain.
  This remains a small-field view, not mature city-wide agricultural validation.
- Kernel/commons/web/browser/ten-year evidence from `163781e6` remains applicable;
  this follow-up changes only original mesh geometry and its import checks.

![A separately advancing world using the same crop change](M3CropContinuityLive.png)

Raw logs use `recordings/m3-large-settlement/cereal-boundary-*`. Full M3 acceptance,
physical building extensions, realistic characters and stable larger settlements remain open.

## Playback-aware atmospheric exposure

The opt-in atmospheric rig used fixed real-time exposure adaptation while the kernel
sun advanced at the selected playback speed. The reproduced 10× sequence became
almost black after sunset, then nearly white at dawn before recovering. Camera
adaptation now scales with the reported speed relative to 1×, bounded to 20 stops/second.
Paused views retain 3-up/2-down adaptation. The EV range, sun intensity, kernel-derived
seasonal solar track, materials and default rig are unchanged. Epic documents exposure
adaptation in [stops per real second](https://dev.epicgames.com/documentation/unreal-engine/auto-exposure-in-unreal-engine).

`capture-unreal-demo.ps1 -Scene Lighting -Snapshot <absolute save>
-AtmosphericLighting -Rate 10 -CaptureSeconds 110` verifies and copies a saved world
before running it. Failed loads and a non-advancing captured kernel clock are errors.
The original save is untouched. Both comparison runs begin with
`recordings/m2-capture/875c2e6a811747938a36b148d1571259/worlds/living-valley-61964873/g0000000003-manual.tcesave`
(June 9, 13:24; 32 people, six buildings). Video and individual source frames stay local.
The four committed JPEGs below are unaltered full-frame copies.

| Recording | Before | Final change |
|---|---|---|
| Evidence folder under `recordings/m2-capture` | `1a4c1a3c1619438bb17687d9ffb5d481` | `278da40919b24081bc6390a22caadd78` |
| Frames / recorded kernel-minute interval | 2,699 / 229842–231604 | 2,673 / 229843–231602 |
| Dusk, near minute 230220: mean display luma | 0.52 | 27.22 |
| Dawn, near minute 230700: mean display luma | 247.20 | 135.81 |
| Settled night, near minute 230640: mean display luma | 26.18 | 26.19 |

Image diagnostics use the same landscape rectangle `(200,300)–(1350,1000)` at 1920×1080,
excluding panels and the black map edge. Values are Pillow grayscale averages on 0–255
display pixels, not scene photometry or universal quality thresholds. The dawn region's
pixels at 245 or above fall from 85.0% to zero. Frames are matched to reported kernel time
within two minutes, not frame number; the running simulation is not deterministic.
An intermediate run (`f1e8f01f159d48c68cc98d7cf1e09c17`) independently shows the same
improvement. Captures and the concept reference were inspected.

Before / after dusk:

![Dusk before playback-aware adaptation](M3ExposureDuskBefore.jpg)
![Dusk with playback-aware adaptation](M3ExposureDusk.jpg)

Before / after dawn:

![Dawn before playback-aware adaptation](M3ExposureDawnBefore.jpg)
![Dawn with playback-aware adaptation](M3ExposureDawn.jpg)

Final editor/game/import/cook/package succeeds. Native checks:

- Paused saved world `62bd8c403096403ba6fa6bc80662e5cc`: exact minute 229764,
  building batches, retained foliage, crowd activity/contact and kernel solar direction pass;
  exposure logs 3-up/2-down with `paused=1`.
- Ordinary-speed night `6dfec18b0e8b42239ca9e735cf904564`: night and solar checks pass,
  exposure logs 3-up/2-down with `paused=0`.
- Default-rig lifecycle `c48ce42f2df346289c7e3e514d322a1d`: create/save/load passes.
- Final 10× recording reports 20-up/20-down and a matching kernel solar direction.
  Frame mean/p99 is 37.416/60.084 ms **with continuous screenshot capture/readback**;
  this is not an interactive rendering benchmark.
- A 600× recording (`af6d21129e3b4ef39c0fc34ec41e93be`) advances and keeps both
  adaptation rates bounded at 20. This checks the bound, not visual continuity at Max.
- Fresh kernel fmt/strict Clippy and **1,439 passing tests** (three existing ignored),
  commons fmt/strict Clippy and **31 tests**, web build and **213 tests** pass.
  The first web command supplied an unsupported extra CLI flag; plain `npm test`
  then ran the full configured suite. No tests or acceptance thresholds changed.

Logs use `recordings/m3-large-settlement/lighting-adaptation-*`. Existing cooked-cache
cleanup warnings remain; no rendering warning was suppressed. This is an improvement to
an **experimental** mode. Hard contrast, bright low-sun leaves, the fixed moon, absent
cloud attenuation, sparse ground cover and coarse shorelines still fall far short of the
concept. Extreme playback rates and large-city atmospheric performance are not accepted.
No schema, save, generator, simulation or asset-license changes. M3 remains incomplete.

## Kernel-driven river surfaces

The water mesh now receives today's channel speed from the kernel's existing boating
hydraulics. Reach points run downstream; Unreal uses their tangent and speed as signed
UV1 vectors. Two staggered four-second samples advect small normal detail without
moving terrain or water geometry. Lakes, sea, dry channels and older hosts do not acquire
invented current. This is a real-time optical cue, not parcel or boat movement, and does
not run a second hydrology solver. Wind waves still follow the reported weather.

Inspection also found the existing Water material's refraction mode was `RM_NONE`.
Pixel-normal-offset refraction now makes the bed respond to the surface normals. The
first strength, 1.33, visibly over-distorted shallow banks and was rejected. The final
1.06 keeps bed detail readable. This control is not a physical refractive index; see
[Epic's refraction documentation](https://dev.epicgames.com/documentation/unreal-engine/using-refraction-in-unreal-engine).
No new imported assets were needed: shader math is original TCE work.

![Matched running-world control with wind detail and refraction disabled](M3RiverCurrentBefore.jpg)
![The same saved world with current detail and bounded refraction](M3RiverCurrent.jpg)
![A newly generated world's running river](M3RiverCurrentNewWorld.jpg)

These are unaltered frame 100 captures, not retouched concept renders. The control
disables the new current detail and normal refraction, reproducing the old appearance;
the comparison therefore includes both changes. Angular banks, uniform gravel, sparse
vegetation and repetitive wind-wave bands remain obvious against the README concepts.
This improves readable water motion, not whole-landscape photorealism or M6 hazards.

Reproduce from `C:/TCE`:

```powershell
tools/capture-unreal-demo.ps1 -Scene Water -Snapshot <absolute save> -Rate 1 -CaptureSeconds 20
# Matched old appearance; same source snapshot and camera:
tools/capture-unreal-demo.ps1 -Scene Water -Snapshot <absolute save> -Rate 1 -CaptureSeconds 20 -WindOnlyWater -WaterRefraction 1
# New generated world, seed 12 after 100 days:
tools/capture-unreal-demo.ps1 -Scene Water -Rate 1 -CaptureSeconds 10
```

The source is `recordings/m2-capture/875c2e6a811747938a36b148d1571259/worlds/living-valley-61964873/g0000000003-manual.tcesave`.
Capture verification copies it, confirms its identity and requires an advancing clock.
The final control run is `a8004b6a144f43ed9624325f29a1327e`, current run
`30eae77b8f2f4d2f9319a8b9dc21c385`, and new-world run
`50f4e25de65e4af680144e7a7f88b367`, under `recordings/m2-capture/`; each retains
frames, logs and `water.mp4`. The saved-world camera is 4028,2476 at zoom 1400, along a
15.179 m channel with reported current 2.899 m/s. The 27 reaches have 14,214 vertices
and 14,160 triangles; the change adds UV data, not additional geometry or actors.

Validation on the final code/package:

- Kernel fmt, strict Clippy and 1,439 tests pass (three existing ignores, 101 targets).
  Hydrography checks preserve mean discharge while today's current changes, with dry
  and legacy sentinels. Exact-save regressions remain green. Schema freshness passes.
- Web build, 213 unit tests and 30 browser tests pass (15 existing optional skips).
  Commons' unchanged code retains the fresh 31-pass/fmt/Clippy result from `60381785`.
  DLL/header, host and Unreal package pass; save 219, generator 4, content 200 and ABI 1
  are unchanged. Wire is 1.116. No simulation behavior changed, so no new ten-year sweep.
- Final native Spike `c4365348046a4e04936efaa19741b395` verifies downstream orientation,
  speed, reverse direction, unavailable flow, wet/dry/legacy geometry and terrain edits.
  Its 16.777 km² edit run reports frame mean/p99 10.138/12.899 ms and patch p99 3.193 ms.
- Final lifecycle `10e6293e9f284fbf85e4122db0a5b24b` passes creation, terrain/collision,
  foliage and save/load. Frozen river view `9d8db63281834f14a157a878c7b66cf8` passes
  foliage, batched buildings, people contacts and solar checks. At 2560×1440, 32 people,
  six buildings, 806 trees and 5,472 grass instances, 1,701 quiet samples measure frame
  mean/p99 **5.884/6.204 ms**, GPU **5.458/5.695 ms**, render thread **5.876/6.718 ms**,
  game thread **1.115/1.470 ms**, and **2,237.0 MiB** resident memory. No other owned
  build/test job ran concurrently. This is a paused small-scene observation, not a
  matched speedup claim or large-settlement acceptance.

Logs are `recordings/m3-large-settlement/river-current-*`. The native screenshot is
`M3RiverCurrentQuiet.png`; the three live recordings demonstrate motion/clock advance.
The earlier failed C++ build caught a shadowed local `Speed`; it was renamed and rebuilt.
Existing cook cleanup warnings are retained, not suppressed. All owned jobs exited.

## Building a larger workshop

Firms can now outgrow an assigned workshop. The household compares recorded concurrent
work against the saved design's capacity, prefers adequate idle room, and otherwise chooses
a strictly larger design using its existing construction knowledge, means, available time
and site search. Construction uses the normal labor and material stages. The firm keeps
working in its old shell until the new roof is usable; the old building is then available
to another firm. Installed stations and active processing batches prevent an implicit move.
This is replacement construction, **not** an in-place extension or equipment relocation.

![A larger workshop under construction beside the retained old workshop](M3WorkshopReplacementDuring.png)
![The completed larger workshop, with the smaller old shell retained](M3WorkshopReplacementAfter.png)

The scenario starts with a controlled small workshop, framing knowledge, discretionary
timber and recorded crowding. The new footprint, site, style, construction and later work
site follow ordinary simulation decisions. It is not an untouched-world frequency test.
Building 76 progresses from groundwork through frame and roof to completion within the
90-day observation. Firm 68 moves from building 67 into it. By the end, firm 122 has already
reused the retained old shell. The first extended assertion incorrectly required that shell
to stay empty; it now verifies release and a valid same-household successor at the old site.
The material ledger must record at least the full design's construction requirements, with
only a small floating-point tolerance. No free building or hidden stock injection occurs
after the starting setup.

All 30 focused homes tests pass, including the now-mandatory 90-day construction/move,
exact save/load while both buildings name the firm, and refusal without means, crowding,
movable equipment or an improving design. The completed-move scan first finds firms with
multiple usable assigned roofs, avoiding a full grammar expansion for every firm each day.
No boundary, snapshot, content, generator or C ABI version changes.

Reproduce optional evidence from `kernel/`:

```powershell
$env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE='C:/TCE/recordings/m3-workshop-replacement/repeat'
cargo test --locked --profile simcheck -p civ-sim --test homes a_crowded_workshop_begins -- --nocapture
```

`seed3-verified/{started,day10,day30,day60,day90}` under the evidence root retains saves
and JSON metadata. The initial observation is also retained as `seed3/`. Stages at those
checkpoints are 0, 0, 1, 1 and 5; stage work is 9.68, 68.12, 158.58, 240.63 and 0 hours.
Firm 68 remains at 617.18,2175.93 until its new site 604.27,2166.15 is ready.

The captures above run the `seed3/day30` and `seed3/day90` saves in packaged Unreal,
advance to daylight, then run at 1×. From `C:/TCE`, use
`tools/test-unreal.ps1 -Scenario Actions -Snapshot <save> -FocusX 610 -FocusY 2170
-Zoom 3200 -ValidateFoliage -ValidateBuildingBatches` (one line). Native runs
`9e05f310b36649fa982cd1be4823f5b0` and `c4c6ead1053242dc824a24456533eedb` pass
batched-building, foliage, people-contact and solar checks; the earlier view includes
one person actually building. Lifecycle `ef6367bcaeab4345982d809041c6a80c` passes
creation and save/load. Final view: 40 people, nine buildings, 1,062 trees and 2,249.4 MiB;
1440p frame mean/p99 6.377/7.688 ms, GPU 5.851/6.357 ms **while kernel tests also ran**.
Do not interpret these as quiet or city-scale measurements.

The full kernel suite passes 1,442 tests (three existing ignores, 101 targets). The stronger
30-test lifecycle suite and its strict Clippy pass separately after adding completion and
material assertions. Workspace fmt/Clippy, commons 31, web build/213, content validation,
ten short smoke worlds, DLL/header, host and package pass. No protocol/host/web source
changed here; the preceding river slice's 30-pass browser run remains the latest full sweep.
All ten ten-year smoke worlds also pass. The final economy grades are stocks nine green
and one amber, seasonal asks ten green, inequality ten amber, workshops seven green and
three gray. Gray workshop grades mean too few workshops to grade, not a waived failure.

Compared with the concept image, this adds a visible consequence of economic growth but
does not supply dense urban form, convincing people, rich surroundings or detailed roofs.
The partial frame exposed source-order staging of members; the rendering correction is
recorded below. M3 remains incomplete; physical extensions, equipment relocation, natural
replacement frequency and larger-world seasonal food stress remain open.

## Support order within a partial frame

The workshop inspection exposed a presentation problem: semantic ids put rafters before
some ties/plates in the same bay, and the older roof-level code precedes appended upper
levels numerically. Those identifiers remain stable; they are not construction scheduling.
Only the active Frame stage now gets a presentation order based on structural role and
member base elevation. Supports and floor frames precede roof ties/plates, trusses,
purlins, rafters and the ridge. All completed stages retain their original presentation.

A first top-height sort was rejected during code review: a continuous post extends above
the intermediate floors it supports. The first role-based native candidate passed its
checks but visibly suspended a long ridge beyond the partial rafters. That was rejected
after inspection; the final candidate delays the ridge. This is still an approximation
of the kernel's coarse stage work, not per-member installation, bracing or gravity.

![Previous identifier-order frame presentation](M3FrameOrderBefore.png)
![The same snapshot with supports before dependent roof members](M3FrameOrder.png)

The unaltered images use the same snapshot at minute 131843, focus 610,2170, zoom 3200.
The number of revealed frame pieces and the work fraction are unchanged. Source:
`recordings/m2-checks/9e05f310b36649fa982cd1be4823f5b0/worlds/homes-07070707/g0000000002-manual.tcesave`.
Reproduce with `tools/test-unreal.ps1 -Scenario Actions -Snapshot <source> -FreezeSnapshot
-FocusX 610 -FocusY 2170 -Zoom 3200 -ValidateBuildingBatches` (one line).
Baseline `d50892a1b6ea4a7c8fa6518362db8b0a`; final `81802060f91e42bc9719291d88244385`.

Final package and native checks pass: support/rotated-bound ordering and terrain Spike
`f09da8decc064714b472c67a4c332081`, six-design damage/restoration
`270a720db736487a8ba6c8aef072203c`, matched frozen frame and lifecycle
`2766e6e705f846abb65946e304808f35`. Spike retains collision and restoration; M3 restores
all six roof designs exactly. The frozen 1440p view has 40 people, nine buildings, 1,080
trees and 2,176.9 MiB resident memory. Its 1,634 samples measure frame mean/p99
6.124/9.089 ms and GPU 5.491/7.630 ms, without other owned validation jobs running.
These are small-scene observations, not a performance improvement or city-scale claim.

[Five-second live recording](m3-workshop-frame.mp4): run
`e7b7d052513e47dda73701f22c9b28bd` adds `-LiveSnapshot -RecordFrames` in place of
`-FreezeSnapshot`. Its 103 original JPEG frames advance from kernel minute 131850 to
131858 and the activity check records one person building. The 1440p MP4 preserves
logged wall-clock frame intervals, encoded at 30 fps without retouching or a simulated
time-lapse. Screenshot readback raises measured frame time to 48 ms during capture;
that capture cost is excluded from the separate timing observation above.

No kernel, protocol, web, asset or save format changed after `0cc2460f`; that slice's
1,442-test kernel, 30-test extended homes, commons 31, web 213 and ten-year gates remain
applicable. Final native runs validate the changed C++ in the real package. The landscape,
people and surfaces remain visibly simpler than the concepts, and partial structures
still lack a simulated member-by-member construction schedule.

## Less repetitive organic ground

The broad open ground in the construction capture repeated the same small scan in
regular rows. Grass and forest detail now blend three translated copies on a fixed
world-space triangular lattice. Color, roughness and normals share the offsets and
weights, with unshifted UV derivatives for mip selection. Physical scan scale and
orientation are unchanged. Habitat, slope, wetness, snow, riverbed and worked-ground
selection retain their existing inputs. No ecology, terrain displacement or new assets
are inferred. The [terrain guide](../../art/terrain/README.md) records the method.

![Regular sampling control in the saved construction world](M3GroundPatchesBefore.png)
![Same saved world with varied organic scan placement](M3GroundPatches.png)

The difference is modest: repeated surface rows are less coherent, but this does not
fix the dry-looking palette, sparse vegetation or plain architecture. No lattice seams
were apparent in the inspected saved-world, live woodland or winter views. The
README concept remains a distant target; this is not a photorealism claim.

Both images are unaltered 1440p native captures from the frame-order snapshot at minute
131843, focus 610,2170, zoom 3200. Use the reproduction command in the preceding section,
adding `-RegularGroundTiling` for the control. That switch selects the original single
texture sample; the enabled path adds twelve reads per ground pixel and no extra
textures or instances. Source maps remain the existing CC0 delivery; no installed games
were inspected or extracted in this slice. Ground was rebuilt and FieldSoil's importer
fingerprint refreshed; FieldSoil shading itself is unchanged.

| Paused 40-person, nine-building view | Frame mean / p99 ms | GPU mean / p99 ms | Samples | Resident MiB |
| --- | ---: | ---: | ---: | ---: |
| Same-package regular control | 5.984 / 6.744 | 5.462 / 5.562 | 1,672 | 2,189.8 |
| Translated patches | 6.064 / 6.858 | 5.548 / 5.652 | 1,650 | 2,264.9 |

No other owned build or validation job ran during timing. These short sequential
observations do not establish a general cost or attribute the memory difference to the
shader. Control `f0eb475387ba4a108f4a61f0071077d5`; enabled
`d38da26c8a174db3a7199e60bf31f244`. The pre-change baseline
`5e96e284b70f4a37b8440edf330fc84a` also passed.

![The new material in a live summer woodland](M3GroundPatchesWoodland.png)

Final editor/game build, shader cook and native checks pass:

- Live seed-12 summer `3554586d80db435bab15bba41291fda3`: 32 people, six buildings,
  925 trees, 549 ferns. Kernel weather is 17.88°C, soil 0.959, precipitation 6.755 mm;
  material bindings and clearing/root checks pass. Frame mean/p99 7.144/8.129 ms.
- Live seed-7 winter `d78a13480d1f4adfaa1e4316b6fcf134`: 35 people, snow line 0 m,
  dormancy 1, 1,618 ferns. Snow continues to override organic color. 7.828/9.041 ms.
- Terrain/camera/restoration `af268cb5075f4579a221634e56a518e7`: collision and
  restored geometry pass; frame p99 12.048 ms, terrain-edit p99 3.017 ms.
- Lifecycle `ae87de1a0a7c46b38ed1b7b66ed19b8f`: world creation, collision, save/load pass.
- Frozen day-1195 village `6558c05072e34315b5ca67516288d64a`: 528 people, 124 buildings,
  2,122 trees; 9,006 building instances in 20 pools validate. The woodland camera uses
  `-Scenario Village -Snapshot <day-1195 save> -FreezeSnapshot -WoodlandView -Zoom 1800
  -ValidateFoliage -RequireUnderstory -ValidateBuildingBatches` (one line). Frame mean/p99
  7.340/8.205 ms, GPU 6.795/6.915 ms, 2,329.2 MiB. This is a paused view, not city simulation acceptance.

Logs are `recordings/m3-large-settlement/ground-tiling-*`. No kernel, protocol, web or
save sources changed: the preceding 1,442-test kernel/commons31/web213/ten-year gates
remain applicable, with fresh native validation for this renderer change. M3 is incomplete.

## Fresh and dry ground

The preceding woodland still looked uniformly dry at 17.88°C and regional soil-water
share 0.959. The new blend adds ambientCG Grass004, a CC0 procedural PBR source at
1.4 m physical scale, through the existing terrain pipeline. It is not a scanned image
or extracted game asset. Archive/member/prepared hashes and licenses are recorded in
`art/terrain/manifest.json`; restaging produces the identical manifest and maps.

The kernel's soil-water share, temperature and calendar dormancy weight the fresh/dry
blend. Cosmetic cover patches vary it spatially, with the same weights across color,
normal, roughness and distant average. No new resources, biomass, ecology, actors,
collision, save or schema state. Daily weather response is immediate, not a biological
growth/decay model. Woodland litter, mineral surfaces and worked soils retain their rules.

![Same-package dry-material control](M3FreshGroundBefore.png)

![Fresh/dry blend at the same saved minute and camera](M3FreshGround.png)

These unretouched native images use the June 9 source snapshot under
`recordings/m2-checks/3554586d80db435bab15bba41291fda3/worlds/living-valley-fb4e0247/`
`g0000000003-manual.tcesave` (join the path). It has 32 people, six buildings, 925 trees,
549 visible ferns and 5,443 ground-cover instances in both frozen views. Run from `C:/TCE`:

```powershell
tools/test-unreal.ps1 -Scenario Actions -Snapshot <absolute-save> -FreezeSnapshot -WoodlandView -Zoom 1200 -ValidateFoliage -RequireUnderstory
# Add -DryGroundOnly for the same-package control.
tools/test-unreal.ps1 -Scenario Woodland -Zoom 1800 -ValidateFoliage -RequireUnderstory
tools/test-unreal.ps1 -Scenario Winter -WoodlandView -Zoom 1200 -ValidateFoliage -RequireUnderstory
tools/test-unreal.ps1 -Scenario Spike -ValidateFoliage -RequireUnderstory
tools/test-unreal.ps1 -Scenario Smoke
```

Quiet 2560×1440 observations on RTX 4070 Ti; frame/GPU columns are mean/p99 in ms:

| View / run id | Frame | GPU | Resident MiB |
|---|---|---|---|
| Frozen control `5adfa870322f4207b0d213762cd3da10` | 6.890 / 7.170 | 6.429 / 6.535 | 2257.3 |
| Frozen enabled `c02ba0bcca9b412195a324bd42947435` | 6.969 / 7.253 | 6.521 / 6.627 | 2298.4 |
| Drier 528-person village `f4a473b8bdc6408a9161e2f3f3d191be` | 7.445 / 8.740 | 6.886 / 6.989 | 2324.2 |

The two frozen views have 1,453/1,436 samples. The village has 124 buildings, 2,122
trees and 9,006 building instances in 20 validated pools. Its soil share is 0.3099 at
17.753°C, so the fresh blend remains partial: this is not proof of a zero-moisture
cutoff. These short views do not establish live city performance or causal memory cost.

Editor/game build and shader cook/package pass (`green-ground-package.log`). Cold April
`4586309cffc841959b062f59c6418964` retains dry ground at 2.13°C. Live woodland
`1da1e6e8fad140789003f0f1eece5c52` and winter `41dd137922f54b458864aa76854a1fe8`
pass and were inspected; the winter kernel reports dormancy 1 and snow line 0.
Terrain/camera/plant restoration passes in Spike `98bccbd70081444197d6c826244f6d80`
(20 edits); lifecycle/collision/save/load passes in `173b11f254e542ea8dd768614137925f`.
The read-only Unreal import check verifies all three 2K texture types, source hashes,
sRGB/linear settings, BC5 normal compression and green-channel flip, with zero errors.
Logs are under `recordings/m3-large-settlement/green-ground-*`; raw captures and saves
are under the corresponding `recordings/m2-checks/<run-id>/` directories.

The first baseline wrongly used Village on 32 people and correctly failed its 200-person
guard (`14b503ed4b1f42a58a21d4f4f684c13e`); Actions corrected the scenario without changing
the test. Kernel/commons/web code is unchanged: the last full gates remain 1,442 kernel
tests (three existing ignores), 31 commons, 213 web, and ten short/ten ten-year worlds.
This slice did not rerun those suites or claim a new browser sweep.

![The new material in the running summer world](M3FreshGroundLive.png)

The summer view is less uniformly tan and retains woodland/mineral transitions. Compared
with the README concepts it still lacks dense, varied vegetation, detailed shore geometry,
convincing roof profiles and realistic people. This is a modest material improvement;
M3 is incomplete and M6/later acceptance is untouched.

## Roof coverings by bay

New frame designs use grammar version 4. Each slope's covering and each beaten ground
floor are divided by bay; only the two gable ends receive the existing overhang.
Posts, framing, walls, stage labour/material requirements, usable space, capacities
and condition groups keep their version-3 meanings. Old saved designs retain versions
1–3 and their frozen expansion hashes. No save, wire, content or generator version
changes. A fourth roof instance value carries texture phase so the shared thatch
material continues across adjoining panels at its existing 0.54 m physical tile size.
Geometry remains in shared instance pools rather than creating an Actor per component.
Appearance still follows the existing stage work fraction: individual panels do not
yet have separate saved work balances or damage states.

![Roof covering underway during ordinary construction](M3RoofBaysWork.png)

![The completed roof in the same running workshop world](M3RoofBaysFinished.png)

These are unedited 2560×1440 captures from the packaged simulation. The controlled
workshop setup supplies framing knowledge, discretionary timber and recorded crowding.
The household then selects and builds a larger design through ordinary work. An optional
test capture saves the roof after at least 30% of its quoted stage labour; it does not
set the construction stage. The saved checkpoint has 56.85 hours worked, and Unreal
advances it into the following afternoon before capture. The old workshop remains
in use until the new roof is ready; the completed checkpoint has moved the firm to
the new site and another firm has acquired the old shell. Resource use and exact
mid-construction save roundtrip are checked by the existing workshop regression.
This is not evidence of untouched-world framing discovery or an in-place extension.

The pure `civ_grammar::alteration::compare` groundwork distinguishes exact retained,
removed and added parts, including resolved material goods. A group is unchanged only
when its measures, material, members and their geometry agree. Cross-program/version
comparisons are refused. This prevents an enlarged group from being called unchanged
solely because its id survived, but does not transfer wear, quote work or authorize an
alteration. Durable construction episodes and physical extensions remain unfinished.

Forty-one grammar tests cover costs/capacity equivalence, house/store/workshop/masonry
surfaces, joined extents, retained bay parts and all frozen hashes. Version 4's new
golden is `0200fa34d29daab6`. DLL/header and packaged build pass. The packaged M3 fixture
checks sixteen roof panels, ten continuous material joins before and after repair,
exact repaired transforms and terrain restoration. Live partial/completed workshop,
lifecycle and terrain-edit checks pass. Final kernel fmt, strict all-target Clippy
and the complete simcheck suite pass (1,449 tests, three existing ignored). Commons
fmt/Clippy/31 tests, web build/213 tests, content validation and ten short smoke
worlds also pass. No schema, protocol, host or web source changed, so this slice
does not claim a fresh browser sweep. The checkpoint records the ten-year results
and quiet timing pair.

| Native check | Local evidence under `recordings/m2-checks` |
|---|---|
| Assembly, joins and repair | `44f8a407db4e49c4bfc3f3d00fe029e7` |
| Live partial roof | `0235b879988548c78f3779a6c9d4a976` |
| Live completed roof | `c79db95e397b49c59d309a9981f1c9d2` |
| Create/save/load/quit | `6d058062565342fb872a46a0d4382600` |
| Terrain edits/collision/restoration | `36472114e0aa4338a45f10032a438233` |
| Legacy version-3 workshop, loaded and advancing | `3157379c8f0a47ba962278e99a57b72e` |

Live frame mean/p99 were 6.718/8.028 ms partial and 6.600/7.896 ms completed, with
40 people on the RTX 4070 Ti. Background kernel validation was active: these are
functional-run observations, not a quiet performance comparison or city-scale gate.
The partial view reached 725 building instances in 20 shared pools, with nine buildings
and 2,260.6 MiB resident memory. The completed version-4 view used 696 instances versus
693 in the legacy view; these small scenes do not establish a dense-city budget.
The improvement is clearer construction progression. Flat roof appearance, simple
walls/people, sparse ground cover and uniform agricultural plots remain conspicuous
against the README concepts. The original capture above mislabels the workshop
as a hut in the resident's activity. The corrected capture follows below.
No new game assets or permissions are involved.

### Construction in the resident inspector

![Brisa thatching the workshop roof, 49% done](M3WorkshopInspector.png)

The running Win64 package with a rebuilt kernel DLL shows Brisa's actual target
and roof progress. The open bays agree with the halfway point. The kernel now
shares stage text across inspectors, including the material and waiting state.
Hourly integration checks follow workshop and granary construction and a resident
mending a leaking roof. This changes reporting only. The ground still reads as
flat rectangles and the unoccupied fields and repetitive grass lack the depth of
the concept landscape.

## Cereal fields at two scales

In spring the old seedlings showed up as dark triangles. Compare the
[running valley at 13:23](M3SeedlingBladesBefore.png) with
[its save at 13:24](M3SeedlingBlades.png). Both show 4,675 seedling patches.
The new Blender mesh folds and tapers three leaves at each of 64 planting
sites. Validation reimports all four FBXs. The sites stay fixed through
growth and cutting. A hash of field and cell picks a quarter turn to break
the old alternating pattern. Foliage transmits light through the blades.

At distance the field material carries the colour of the standing crop as
blades become too small to see. The kernel supplies growth, water and the
amount reaped. Both views round the cut to the same two-metre cell edges.
Preparing, sowing, reaping and resting change surface relief. Ground and field
sample the same irregular texture patches with their own scans. The soil mesh
stays clipped to the field. There is no change to the 20,000 instance budget.

The [running leafy field](M3LeafySettlement.png), [July heads](M3LivingCereals.png)
and [August cut](M3HarvestDistance.png) are separate worlds or runs. The August
snapshot passed save verification with a content mismatch notice. Near and far
checks each found 650 headed and 650 stubble instances across the view.
The four 1600×1000 captures and the 2560×1440 leafy view are unedited.
Compared with the concept landscapes, the sharp field edges, repeating rows
and sparse cover outside the plot still stand out. Spring remains thin.

### Measured field views

Win64 Development, RTX 4070 Ti, default lighting, 2560×1440 verified from PNG
headers. Each row samples about ten seconds after the world reaches the target.
The timings exclude loading and fast-forward. Early frozen runs overlapped tests.

| View | People | Patches | Frames | Frame mean / p99 ms | GPU mean / p99 ms |
|---|---:|---:|---:|---:|---:|
| Frozen spring | 32 | 4,675 | 1,673 | 5.982 / 7.218 | 5.450 / 6.085 |
| Frozen leafy | 1,704 | 9,475 | 1,481 | 6.757 / 8.195 | 6.220 / 6.901 |
| Frozen partial harvest | 32 | 1,300 | 1,566 | 6.387 / 7.767 | 5.885 / 6.582 |
| Frozen winter repeat | 1,671 | 0 | 1,454 | 6.885 / 8.061 | 6.337 / 7.030 |
| Running leafy | 1,705 | 9,475 | 1,318 | 7.592 / 9.765 | 7.041 / 8.756 |
| Running July repeat | 32 | 5,300 | 1,254 | 7.808 / 8.804 | 6.732 / 7.358 |

Winter retained 31,699 m² across 16 visible fields. The live run advanced
from minute 740520 through the requested 742380 to 742403. Its 1024² map
had 379 buildings and 226 fields. The process used 2,216.8 MiB resident,
game thread 2.730/4.535 ms and render thread 7.581/9.393 ms mean/p99.
These are local camera measurements. Sustained movement, draw calls and the
upper limit on settlement size remain to be measured.

### A walk back to unfinished homes

The same source save, advanced to minute 742404 with the camera at
788.08, 4675.45 m, showed people among the exposed rafters. Forty of
1,705 residents needed ground corrections above 3 cm. The final mesh gap and
24 sampled collision errors were zero to the logged precision. In 1,168
frames at verified 1440p, mean/p99 frame time was 8.574/11.063 ms and GPU
time was 8.085/10.116 ms. Resident memory was 2,236.3 MiB. The buildings
still look very similar and numerous roofs lack covering. The camera alone
cannot establish why. Check the material balances below before changing art.

![Unfinished homes in the running settlement](M3OccupiedFrames.png)

## What holds up the roofs

The exposed rafters above prompted a check of the difference between having
some thatch and having enough to support a builder's next session. The
`bench_village --architecture` report now uses the same worker eligibility
and minimum session test as the short-day gathering decision. A partial last
session is allowed if it finishes the stage. These are snapshots of potential
work before travel, light, competing tasks or temporary tool use. They do not
count trips or prescribe a schedule.

| Seed 2, hut roofs | No eligible builder | Zero workable hours | Positive but below minimum | Enough for a session |
|---|---:|---:|---:|---:|
| Day 455 at 06:00 | 0 | 20 | 356 | 0 |
| Day 456 | 0 | 20 | 333 | 23 |
| Day 457 | 0 | 33 | 318 | 25 |
| Day 458 | 0 | 29 | 341 | 6 |
| Day 459 | 0 | 33 | 335 | 8 |
| Day 460 | 0 | 34 | 333 | 9 |

Over five days 1,911.40 kg of thatch entered stores through gathering or
harvest, 1,755.52 kg went into construction and 7.35 kg spoiled. The reported
shortfall at roofs fell from 386,542.74 to 384,641.30 kg. These figures repeat
the existing [minimum-session run](#materials-for-a-useful-building-session).
The new counters explain the lack of usable stock at most sites. The five
days do not distinguish low local yields from the time or priority given to
trips. No hut finished. Households below a week of food rose from 125 to 151.

The separate 10,024-person day 30 snapshot had 100 foundations and 1,799
frames. Of those frames, 21 had zero workable hours, 1,777 had too little for
a session and one could support a session. Timber shortage was 1,863,452.78 kg.
Check gathering opportunities and the physical bill of materials for both
timber and thatch before changing the decision rule.

## The ten thousand person daylight check

The day 30 benchmark save carried Max speed. Asking for the following day at
13:00 could end at the next midnight because accelerated days finish before
publication and autosave. The Village harness now requests detailed speed
on the test copy before crossing midnight. It checks the actual first minute
and subsequent progress. This changes the work done by the kernel between
midnights. It leaves the owner's save and ordinary clock controls alone.

![The large early settlement running at 13:17](M3TenThousandDaylight.png)

This is a 2048² world viewed through a 1024² terrain raster at verified
2560×1440 on the RTX 4070 Ti. The bright view shows the repeated frames and
rectangular plots clearly. The terrain lacks the depth and transitions in
the concept views. These are early construction sites. A completed city
would have a different workload.

| Run | People | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
|---|---:|---:|---:|---:|
| Frozen dawn | 10,024 | 14.076 / 16.083 | 6.653 / 7.369 | 2,432.1 |
| Old advance ending after midnight | 10,023 | 16.475 / 23.049 | 6.361 / 6.995 | 2,884.8 |
| Daylight with vegetation, crowd and batch checks | 10,022 | 16.437 / 83.612 | 6.677 / 7.693 | 3,028.6 |
| Daylight without those checks | 10,022 | 17.644 / 55.841 | 6.715 / 7.954 | 3,285.8 |

Short runs during workspace tests. Both daylight runs started exactly at
130380 and reached 130397 and 130396. The checked view had 1,901 buildings,
621 fields, 5,646 seedling patches, 1,145 trees and 20 building pools.
All roots matched the displayed terrain and 24 collision samples matched.
The game thread reached 82.018 ms p99 with the checks and 55.439 ms without.
The GPU has spare time while the game thread stalls.

## Terrain and field updates during construction

Building progress can advance the earthworks revision even when the elevation
samples are identical. Filtering field replies alone still produced 33 foliage
builds in the timed day 30 view. Checking every decoded elevation and keeping
soil and stalks in one camera window reduced this to two. Actual earthwork
footprints and trails still clear plants. The observer keeps potential woodland
roots so that clearing can also uncover previously hidden trees.

| Live day 30 run | Frames | Foliage / field builds | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
|---|---:|---:|---:|---:|---:|
| Forced updates, earlier package | 669 | 33 / 34 | 14.955 / 48.881 | 6.677 / 7.727 | 3,230.6 |
| Reuse, 31 identical elevations | 690 | 2 / 1 | 14.500 / 36.956 | 6.680 / 7.552 | 3,144.4 |

Both used the same 2560×1440 input and camera on the RTX 4070 Ti, advancing
from 13:00 to 13:17 with 10,022 residents, 1,901 sites, 5,646 seedling patches
and 1,145 trees at capture. These short samples still have game thread spikes.
The repeated frames, sharp boundaries between plots and sparse canopy remain
visible in [the earlier view](M3TenThousandDaylight.png).

## House 70 and the growing settlement

| During household maintenance | After resuming from the same save |
|---|---|
| ![Timber scaffold at the left eave](M3House70Work.png) | ![Scaffold removed from house 70](M3House70Restored.png) |

Seed 7, house 70, group 50333440. The stored repair had used 10.876 of
32.220 hours. At 33.75% complete three scaffold pieces stood by this roof.
Loss shown was 0.100526 of the whole component, down from 0.151746.
Unreal resumed the household and recorded zero remaining loss, repair
minute 1491024 and no active group on this house. All 23 rafters fit.
The source save reports an older content fingerprint. This checks a
recorded natural repair and its continuation. A separate seed 2 run
started from **controlled** post failure at building 91 and went forward
25 days to a completed replacement, building 111.

At yaw 160 the camera clears the tree that blocked the first view.
The silhouette is still too smooth, the thatch too uniform and the
transition from bare ground to vegetation too abrupt for the concept views.

![The advancing settlement at 13:17 with post slots retained](M3GrowingFrames.png)

On day 30 the benchmark households are still installing posts. One extra
post used to shift the instance addresses of later buildings. The observer
now retains surviving slots by building and part ID, reuses the order when
those keys match, and recalculates position and wear even for retained posts.
Within a building it uses the original frame ordinal to recover the support
order after sorting. These indices never enter the save.

| RTX 4070 Ti at 2560×1440, readback on | Changes including additions | Assembly ms, 34 replies | Frame mean / p99 ms |
|---|---:|---:|---:|
| Terrain reuse, original post order | 101,694 | 377.833 | 14.519 / 38.292 |
| First slot map | 27 | 405.794 | 14.523 / 38.585 |
| Reused order and assembly storage | 27 | 335.642 | 14.565 / 36.486 |

Every run added 27 instances with zero removals during the measurement.
The final run kept all previous posts on 15 growth steps, reaching 12,786
posts. The 20 mesh pools matched the assembly. All 10,022 body transforms
and 24 collision traces matched the displayed surface. GPU mean/p99 was
6.662/7.564 ms, game thread 9.370/35.623 ms, resident memory 3,193.6 MiB.
The mean frame time barely moved. This short view of unfinished homes
does not measure dense city performance. The post check also rejected
the older log without slot evidence and a copy with zero retained slots.

## Where the reeds go

Replaying the [five days of roof work](#what-holds-up-the-roofs) with
`bench_village --architecture` now separates three observations. Each
`construction_choices` line counts detailed decisions while a household
needs the material. An offer is one chance to choose gathering, so one
resident can account for many offers. The `gathering_steps` lines count
completed steps for that activity across all uses. A load can cross
midnight or a reporting boundary. The `gathering_destination` lines group
cuts by the centre of the search area. The areas can overlap. End stocks
and the best base cutting rates describe the land at report time and
are never passed to the agents.

Seed 2 went from day 455 to day 460 with 1,253 reed cuts and 1,253
deliveries. Nobody brought back an empty or capacity load. Cutting took
1,233.05 hours and walking took 417.19 hours, summed from rounded windows.
The 1,911.40 kg delivered and 1,755.52 kg installed are separate flows.
All 64 end section digests matched the uninstrumented control.

| Day ending at 06:00 on 458 | Households | Cuts | Cutting hours | Carried kg | Block kg left | Best base kg/h left |
|---|---:|---:|---:|---:|---:|---:|
| Centre 1985 | 341 | 1,096 | 1,095.87 | 905.95 | 100.80 | 2.18 |
| Centre 2180 | 10 | 10 | 6.67 | 59.23 | 1,751.36 | 9.77 |

Centre 1985 held 905.98 kg the previous morning. This concentration
explains the low observed yield that day. It does not establish that
the second block was reachable or familiar to every household. Compare
their expected rates and walk times before changing destination choice.
The benchmark leaves the existing need scores and memories alone.

## Reed courses through repair

| From the household save | After it advanced |
|---|---|
| ![Visible reed ends and the repair scaffold](M3ThatchWork.png) | ![The repaired roof without the scaffold](M3ThatchRestored.png) |

Compare the [previous view](#house-70-and-the-growing-settlement) at the
same zoom and yaw. The first pass made dark, regular rings. The second
varies the overlap, tapers it near the apex and gives the fibres softer
normals over the folds. The eave still repeats around the cone. This is
the same seed 7 household decision and the same older content warning.
At 33.7539% progress the visible loss was 0.100526. It reached zero at
minute 1491024 and the scaffold disappeared. All 23 rafters fit.

At 2560×1440 the 37-person repair view measured 6.743/8.573 ms frame
mean/p99 and 6.177/6.868 ms GPU over 1,484 frames. Resumed, it measured
6.783/8.169 ms and 6.271/6.961 ms GPU over 1,476 frames. The earlier
resumed view measured 6.761/8.164 ms and 6.261/6.981 ms GPU. Kernel
tests overlapped these checks. The cone grew from 3,200 to 4,608 source
polygons. This close view cannot measure the cost of a town full of roofs.

The separate placed-design check restored 16 roof panels exactly, moved
the roof 40.102 cm with the fill and returned it to its prior height.
Blender checked 1,136 normals, every rotated wedge vertex and 12,707 rays
per round module. The first import refreshed nine vegetation material
versions because the importer source is part of their digest. On the
second package only the two revised roof meshes and their material
changed among 95 tracked kit and vegetation files.

## Worked ground and cut straw

| August control | Same saved minute with field margins |
|---|---|
| ![Straight soil edge beside the cut plot](M3MarginBefore.png) | ![Exposed ground at the edge and cut straw in the distance](M3MarginHarvest.png) |

The right edge now reveals small areas of the terrain below the worked soil.
The mask stays within 80 cm of the cleared bounds and narrows on smaller
plots. It does not change the mesh, yield or the 2 m cut front. Both views
read 650 headed and 650 stubble instances over 5,823.642 m² of visible
soil mesh. All 1,127 vertices carried the expected field coordinates.
The saved world reported a content fingerprint difference. The harvested
strip is still too straight and the surrounding meadow too uniform compared
with the concept. The mask can leave isolated flecks along the boundary.

![Spring in the running 1,705-person settlement](M3MarginVillage.png)

This world advanced from minute 740520 through the target of 742380 to
742403. It had 379 buildings and 226 fields. The returned view had 9,475
leafy clusters and 38,150 m² of field mesh. Resident memory was 2,514.5
MiB with building readback enabled. The [seed 12 July run](M3MarginGrain.png)
had 5,600 headed and 44 leafy clusters across the view. These are separate
worlds. The July crop still shows the repetition of its planting sites.

| Win64 Development, 2560×1440, RTX 4070 Ti | Samples | Frame mean/p99 ms | GPU mean/p99 ms |
|---|---:|---:|---:|
| August control | 1,533 | 6.525 / 7.735 | 5.976 / 6.663 |
| August with margins | 1,524 | 6.565 / 7.418 | 6.018 / 6.688 |
| Running village | 1,334 | 7.503 / 9.774 | 6.943 / 8.651 |
| July grain | 1,366 | 7.326 / 8.613 | 6.772 / 7.449 |

Two frozen camera flights returned to the original area, crop counts,
water range and margin vertex counts. Day 300 at 448,4672 m had
31,699 m² and zero crops. Day 455 at 556,4476 m had 38,150 m² and
9,475 leafy clusters. Run Village with the respective save and
`-FreezeSnapshot -ValidateFoliage -ValidateCrowdLod -Require1440p`,
adding `-FocusX 448 -FocusY 4672 -Zoom 1600 -ExpectedFieldArea 31699`
or `-FocusX 556 -FocusY 4476 -Zoom 1400 -ExpectedFieldArea 38150`.

The paired captures overlapped kernel checks. These short samples do not
resolve small timing differences or establish a city performance budget.

## Woven walls and earthen coats

The seed 3 replacement run supplies starting knowledge, timber and demand
through crowding. Household 2 builds workshop 76 for firm 68 using ordinary
work. The observer has no workshop model. It fits interlaced rods to the
kernel's wall strips and leaves the specified windows open.

| Previous assembly at dawn | Same minute, focus, yaw and zoom |
|---|---|
| ![Separate finished patches in the frame](M3WallBefore.png) | ![Woven backing on both sides of the workshop](M3WallWoven.png) |

The [opposite side](M3WallCoating.png) shows part of one coat below the
eaves. The [advancing save](M3WallWork.png) reaches the following afternoon.
Across nine buildings, exposed tiles fell from 46 to 16 and enclosed panels
rose from 139 to 142. Seven of 40 people had building poses. The count is
worldwide and cannot locate those workers at this particular wall. The
[roof stage](M3WallEnclosed.png) had 146 covered panels and no exposed tiles.

Within each storey a visual estimate puts backing before earth and uses the
remaining fraction of a member to cover solid area from below. Stage progress
comes from the kernel. Individual rods, the exact order of work and the coat
height are presentation details. The regular weave and uniform wall finish
still look manufactured beside the irregular materials in the README valley.

Blender reimport checked both directions at 156 crossings, UVs, closed
surfaces and seams. In the first packaged render, Nanite discarded horizontal
rods on the far wall. Conventional instancing restored them at the same
camera. At 2560×1440 on the RTX 4070 Ti the paired dawn runs took 6.586/8.503
and 6.461/8.098 ms mean/p99. The advancing capture took 7.175/9.278 ms,
6.418 ms mean GPU and 2,315 MiB resident. These are short observations
with other tests running. They do not establish a city budget.

From the repository root, with the retained local saves, run the following.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$work = "$root/wattle-7/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $work -FreezeSnapshot -FocusX 604.27 -FocusY 2166.15 -Yaw 235 -Zoom 740 -Require1440p -ExpectedWattle Coating
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $work -FocusX 604.27 -FocusY 2166.15 -Yaw 235 -Zoom 740 -Require1440p -ValidateBuildingBatches -ExpectedAction building
```

The frozen check reads the final assembly across the world. Use
`wattle-1` with `Exposed` for the earlier hut work, or `wattle-14` with
`Enclosed`. Recreate each save from `kernel/` with
`cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --load ../recordings/m3-bay-surfaces/verified/day60/g0000000001-manual.tcesave --days 7 --window 1 --architecture --save-to ../recordings/m3-large-settlement/wattle-7`
using the corresponding day count and a fresh destination.

## Tall grass along the bank

| Previous single tufts | Same August minute and camera |
|---|---|
| ![Single plants above bare soil](M3BankStockBefore.png) | ![Taller stands of thatching grass](M3BankStock.png) |

The kernel reports 3,439.280 kg/ha of combined thatching plants in the
focus patch. Each accepted display sample now proposes a cluster of the
existing 447-triangle CC0 tufts. Their height, spacing and drying tint vary.
The closest shoots read better against bare ground but still repeat at the
water's edge. The README concept has much fuller riverbank layers. The
observer cannot distinguish reeds from dry grass in this stock.

| Save | Focus stock kg/ha | Instances in patch / view | Height range in view |
|---|---:|---:|---:|
| Day 1, 1088/4672 m | 2,149.387 | 2,591 / 2,737 | 112–219 cm |
| Day 545 noon, same focus | 3,439.280 | 4,129 / 4,334 | 110–219 cm |
| Day 455, 576/3648 m | 0 | 0 / 12 | 123–193 cm |

All retained roots passed the material, stock and footprint checks. The
24 August collision traces matched the displayed ground. Placement in that
view took 1.309 ms, up from 0.320 ms for 801 single tufts. The same 389
buildings required 29,874 instances across all building pools versus 36,531
before wall changes. The 1,363-person paused run measured 6.416/7.848 ms
mean/p99, 1.742 ms game thread, 5.943 ms GPU and 2,474 MiB resident.
The baseline measured 7.558/11.166 ms, 6.054 ms GPU and 2,336 MiB.
Other tests ran concurrently. These observations cannot isolate a GPU
speedup or attribute the memory difference to a particular change.

## Following a builder

Use **B** or **Watch builder**. The camera follows a resident reporting
the Building action. Press again to cycle through builders, or **F** to
detach. Zoom out past 1,800 cm to restore the roof. The observer uses the
actual wall polygon when following someone, so crossing a yard alone
does not open the building. Only the inspection probe briefly closes and
reopens the roof to verify its restored instance transforms.

| Initial follow view | First cutaway | Cutaway with fitted floor |
|---|---|---|
| ![Hut roof hiding the followed resident](M3BuilderRoof.png) | ![Slope breaking through the flat floor](M3BuilderGround.png) | ![Fitted floor and exposed resident](M3BuilderInside.png) |

These are successive packaged builds at the same camera angle in the
advancing 40-person workshop run. The closest builder was resident 3
of household 2, about 10 m from the new workshop's centre. The kernel
put that resident inside hut 65. The observer followed that position.
The floor covers 30.1046 m² in 50 triangles, clipped to the current
terrain with a 2 cm lift. The 20 overhead members and original floor
restored exactly. The resident's torso was 4.69 cm from the view focus
in plan. The final 1440p sample measured 6.894 ms mean, 8.633 ms p99,
6.403 ms GPU and 2,409 MiB resident.

The Building label includes several sorts of construction. It gives no
specific contact point or tool. The view exposes apparent overlap near
the hearth, plain cylinder limbs and an empty interior. It cannot establish
that a person touched a wall or that furnishings or room use are simulated.
Only the round earth floor was measured here. Raised decks stay in place.

The [larger settlement](M3BuilderCrowd.png) had 10,024 people and
1,899 early sites, including 12,128 posts and no complete roofs. The
follow check selected resident 11,457 among seven people building.
At 1440p, 697 frames averaged 14.371 ms with 16.690 ms p99, 10.391 ms
game thread, 7.248 ms GPU and 2,895 MiB resident. The simulation was
paused. This does not test dense finished buildings or sustained throughput.
Repeat with the day 30 save under `seed2-10000-day30` and
`-Scenario Actions -FreezeSnapshot -Require1440p -WatchBuilder Active -ExpectedAction building -ValidateBuildingBatches`.
The 32-person action scenario selected its only builder, resident 13.
With zero builders the empty check retained the existing camera selection.
The packaged probes exercised the handler directly. Manual key and mouse
input, cycling through several workers and rectangular cutaways remain untested.

## At the workshop

![Brisa in the frame of workshop 74 during wall construction](M3BuilderAtWork.png)

The earlier hut view caught a real discrepancy. A walk of half a minute
or less could disappear from the plan while the worker still paid for
construction elsewhere. The old save still opens as recorded. For new
decisions at an established home, even a short trip to another site
includes the walk out and back. Household work blocks take their location
from the same plan. A first claim that moves the home keeps its short move
rule. Workshops and stores budget labor and hauling through finishing.
The shelter deadline still concerns a usable roof.

In this replay, the test provides framing knowledge, a crowded small
workshop and 40,000 kg of discretionary timber. After setup the household
chooses its design and site, supplies the materials and schedules the work.
The evidence collector samples hourly and saves a daytime wall job when a
resident actually works there. It found Brisa (3) working on workshop 74
at minute 149100, with four hours of wall work recorded. Firm 68 was
still at 67. By day 90 it had moved to 74 and left 67 unassigned.
The test also checks the saved design on reload. This controlled case
does not measure how often a workshop outgrows its premises in a new world.

Press **B** to follow a builder. The camera and activity panel track the
same resident. The HUD distinguishes an individual action from a household
block. Close figures have jointed arms, sleeves, hands, feet and shadows.
The 128 closest within 80 m get this detail, including the followed
resident when many people share one address. Matching unloaded actions and
phases share local poses within a frame. Walking paths, facing, body scale,
terrain and carrying remain individual. A still paused camera can also
retain complete instance batches until something changes.

During wall and roof work Unreal uses the next member in the stage
order to place a temporary platform on the nearest suitable edge. Four
posts reach the sampled ground. Two rails carry two planks and a diagonal
braces the outer pair of posts. The work surface leaves clearance at the
door. These are shared timber instances. The kernel does not account for
the temporary equipment or assign a person to stand on it.

With follow off, rafters cross the view. The capture above uses the
reversible cutaway. For the same scenario, the frozen test opened,
restored and reopened all 24 roof members of workshop 74. The live
capture advanced 23 minutes and showed Brisa at (604.270, 2166.150) m
with her inspector open. Across the nine buildings the platform count
was zero during early framing, six at wall work, two during roofing and
zero at day 90. The wall snapshot used 42 pole and 12 plank instances
in place of 88 isolated pole and crossbar instances.

Reproduce from the repository root in PowerShell with the local evidence.
The build and test commands generate the save when needed. Use a fresh
output directory for another run and check the reported worker and site
against the new capture. A later run can make different choices.

```powershell
tools/build-unreal.ps1 -Package
$root = 'C:/TCE/recordings/m3-large-settlement'
$env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE = "$root/site7-builder"
Push-Location kernel
try {
  cargo test --locked --profile simcheck -p civ-sim --test homes a_crowded_workshop_begins -- --nocapture
} finally {
  Pop-Location
  Remove-Item Env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE
}
$b = Get-Content "$root/site7-builder/wall-work.json" -Raw | ConvertFrom-Json
tools/test-unreal.ps1 -Scenario Actions -Snapshot $b.save -WatchBuilder Active -BuilderRadiusM 0.1 -LiveSnapshot -ExpectedAction building -FocusX $b.focus_x -FocusY $b.focus_y -Yaw 196 -Require1440p -ValidateBuildingBatches
# For the recorded wall-work save with six active platforms
tools/test-unreal.ps1 -Scenario Actions -Snapshot $b.save -WatchBuilder Active -BuilderRadiusM 0.1 -FreezeSnapshot -ExpectedAction building -FocusX $b.focus_x -FocusY $b.focus_y -Yaw 196 -Require1440p -ExpectedPlatforms 6 -ValidateCutaway -RequireCrowdReuse
$big = "$root/seed2-10000-day30/g0000000001-manual.tcesave"
tools/test-unreal.ps1 -Scenario Actions -Snapshot $big -LiveSnapshot -Require1440p -ValidateBuildingBatches -ExpectedPlatforms 0
tools/test-unreal.ps1 -Scenario Actions -Snapshot $big -FreezeSnapshot -WatchBuilder Active -ExpectedAction building -RequireCrowdReuse -Require1440p -ValidateBuildingBatches
```

### Measuring the crowd while the world runs

Win64 Development build `c332b7d8`, RTX 4070 Ti at 2560×1440. Times
are milliseconds. The last column counts local joint calculations in
the last pose update. Every person still has a separate body transform.

| Scene | Frames | Mean | p99 | Game thread | GPU | Resident MiB | Joint calculations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 40 people, following Brisa, advancing | 1,485 | 6.737 | 8.117 | 1.251 | 6.291 | 2,390 | 35 |
| 1,709, paused camera flight | 1,427 | 7.011 | 7.876 | 1.226 | 6.486 | 2,493 | 137 |
| 10,024, paused follow | 1,460 | 6.850 | 8.747 | 1.259 | 6.394 | 2,944 | 116 |
| 10,024, advancing overview | 593 | 16.895 | 29.801 | 6.916 | 7.016 | 2,926 | 407 |

The 10,024-person save has 1,899 early sites and no finished roofs.
The overview advanced from minute 128520 to 128542. Contact checks
covered every resident and 24 collision traces. The camera flight
crossed three terrain detail transitions and received all 1,454 eligible
load replies. The paused follow reused 2,165 frames. Before retaining
still poses the same paused view averaged 18.368 ms. Before sharing
poses the advancing view averaged 17.915 ms with 28.588 ms p99 and
12.660 ms on the game thread. Other tests were running during some
measurements. Average game-thread time fell, but frame p99 did not
improve and the render thread averaged 16.886 ms. These samples cannot
establish sustained performance in a built-up city.

## Sharing a frame

![Elva and a second resident at separate uprights, seed 3 at 15:24](M3Crew.png)

At 15:00 on March 21, people 15 and 17 were working on house 60.
The packaged observer followed 15 for another 24 simulated minutes.
Both were still building at the capture. Their left hands braced parts
1015 and 1017. Person 34 was at building 69. In the [snowy second
valley](M3CrewSnow.png), residents 4 and 7 worked on house 71, parts
1004 and 1007. These jobs arose in ordinary runs. The second frame
is paused at the saved minute. The workshop 74 replay also put two
people at separate posts after the clock advanced.

Wire 1.117 identifies a building only during individual construction
work. The kernel puts the workers at the site centre. Unreal checks
the building revision and a 10 cm arrival tolerance, then draws each
person just inside a different upright during framing or wall work.
There is no nearest-building fallback. An older snapshot still put
worker 3 away from the target and produced zero assignments. The
observer checks actual post and hand transforms. Here the hand centre
was 4 cm outside the post radius and inside its height span. This is
a pose check, not simulated grip, task allocation or tool physics.

To repeat in PowerShell from C:/TCE with the current package, use a
fresh output directory. The example samples daytime wall work every
15 minutes for up to 90 days. A world may have no qualifying crew.

```powershell
$out = "C:/TCE/recordings/m3-large-settlement/crew-$([guid]::NewGuid().ToString('N'))"
Push-Location kernel
cargo run --locked --profile simcheck -p civ-sim --example m3_actions_world -- $out 3 --crew
Pop-Location
$b = Get-Content "$out/crew.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $b.save -WatchBuilder Active -BuilderRadiusM 0.1 -ExpectedBuilderSite $b.building -ExpectedCrew $b.workers -LiveSnapshot -ExpectedAction building -FocusX $b.focus_x -FocusY $b.focus_y -Yaw 247 -Require1440p -ValidateBuildingBatches
```

For seed 7 use yaw 148 and replace `-LiveSnapshot` with
`-FreezeSnapshot -RequireCrowdReuse`. The crew assertion requires
distinct post contacts in one frame. A later live frame may have a
different crew. Evidence logs are in `recordings/m3-large-settlement/reach4-*`.

Packaged Win64 on the RTX 4070 Ti at 2560 × 1440, with capture enabled.
Times are milliseconds. Game and GPU columns give means.

| Run | People | Buildings | Frames | Mean | p99 | Game | GPU | Resident MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| running, seed 3 | 32 | 6 | 1,402 | 7.141 | 9.306 | 1.558 | 6.521 | 2,347.6 |
| roofs, seed 7 day 1195 | 528 | 124 | 1,477 | 6.773 | 8.311 | 1.804 | 6.267 | 2,538.5 |
| large, paused on builder | 10,024 | 1,899 | 1,358 | 7.368 | 9.745 | 1.567 | 6.723 | 2,921.2 |
| live, concurrent tests | 10,024 | 1,899 | 584 | 17.144 | 31.150 | 7.022 | 7.132 | 2,987.9 |
| quiet, live repeat | 10,024 | 1,899 | 627 | 15.988 | 27.010 | 6.426 | 7.090 | 2,966.5 |

The quiet repeat spent 15.979 ms on the render thread. The earlier
16.251 ms mean falls between the two live samples. No speedup is
established. The large world had 12,148 building instances and no
finished roofs. The older seed 7 save had 122 finished houses. It
loaded and advanced at focus (7004, 2850), zoom 7200 and yaw 196
with 6,934 building instances. Its close-packed roofs still repeat
and the land between them looks smooth and empty compared with the
README valley. Neither run establishes dense city performance.

## At the door

Press **V** or **Entrance** within 40 m of a standing building's door.
The observer looks inward from 160 cm above the displayed terrain.
The wheel changes distance and Q/E orbit the doorway. V returns overhead.
The view uses the kernel door and facing. It stops short of surrounding
roof footprints. This is a camera aid. It does not move a resident.

![Afternoon view from the approach to home 65](M3Entrance.png)

![Workshop 74 showing low timbers above the doorway](M3WorkshopEntrance.png)

The first camera test placed the eye inside a neighboring home. The
corrected view shortened its setback from 550 to 384.2 cm. The two
afternoon images above are separate advancing replays of the controlled
workshop world. Both began at 13:00 on June 1, with 40 people and nine
buildings. The workshop advanced 23 minutes and the home 24.

**The workshop still requires stooping.** A read-only load found 190 cm
walls, 46.48° pitch and 61 cm overhang. A pit on plot 73 is the only
associated earthwork. There is no leveling platform. A probe sampled
341 vertical lines every 5 cm across a 50 cm strip, from 25 cm inside
the door to 125 cm outside. On the same day-90 save, moving the covering
out of the rafter centrelines increased clearance at the threshold from
158.2 to 166.1 cm and the minimum on approach from 103.9 to 112.9 cm.
Timber limits the approach 60 cm out, where the ground rises 12 cm.
These are conservative oriented mesh bounds on selected structural
pools, capped at 300 cm. They cannot establish path accessibility,
especially on raised floors or under round roofs. No entrance animation
or agent design change was made. The 110 cm regression floor below
detects the former overlap. It is not a target height for a person.

![An unfinished roof above the leveled plot of home 2558](M3PlotGrade.png)

**Plot fit.** For up to 32 nearby worked platforms within 100 m at a
terrain refresh, Unreal adds plot edges and one-metre offsets to terrain
tiles. It fits the remaining difference between the raster and the
recorded level using the side run and work done. The terrain mesh,
collision, fields and crowd share the refined triangles. Remote views
keep the coarse surface. This is a local reconstruction and overlapping
slopes may differ from an expansion on the original bed. Pits and
spoil heaps do not level the land. An independent check compared the
assembly base and a 5 × 5 grid across each completed plot with the
kernel level. Home 2558 measured 125.67 m with 0.005 cm maximum error.
Home 12482 measured 269.03 m with 0.000 cm error at log precision.
Each run checked 24 crowd collision traces and 6,241 soil mask samples.

From C:/TCE with the recorded saves and current Win64 package, run

```powershell
$root = "C:/TCE/recordings/m3-large-settlement"
$b = Get-Content "$root/site7-builder/day90.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $b.save -Entrance $b.building -MinimumApproachCm 110 -Zoom 600 -Require1440p -ValidateBuildingBatches
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $b.save -Entrance 65 -Zoom 600 -Require1440p -ValidateBuildingBatches
./tools/test-unreal.ps1 -Scenario Actions -Snapshot "$root/seed2-1600-day545-noon/g0000000001-manual.tcesave" -Entrance 2558 -RequireLevelPlot -FreezeSnapshot -RequireCrowdReuse -Zoom 600 -ValidateEarthworks -Require1440p -ValidateBuildingBatches
```

Use `seed2-10000-day30` and `-Entrance 12482` for the larger plot test.
At 2560 × 1440 on the RTX 4070 Ti the advancing 10,024-person overview
averaged 16.043 ms with 27.186 ms p99 over 624 frames, game thread
6.517 ms, GPU 7.152 ms and 2,968.9 MiB resident. The paused builder
view averaged 6.924 ms with 8.974 ms p99. The live sample is close to
the previous 15.988 ms run. The 1,899 sites were still in early stages.
Compared with the README concept, interiors are dark, eave edges and
plaster are regular, and the soil lacks convincing transitions at walls.

## At sunrise

![Five residents sharing a home site at dawn](M3Sunrise.png)

At 06:00 on March 31 the sun is 2.687° above the horizon. The kernel
reports 4.972 mm of precipitation for the day. At the same camera the old
default gave upper and lower sky luma of 0.33 and 1.24 on a 0–255 scale.
The packaged replay now gives 126.58 and 168.06. The test samples two
unobstructed patches in this view. Use it only where those patches are sky.
The alternate real-time rig gave 167.63 and 199.74 with harsher orange light.
The default keeps fixed exposure. The weather response approximates haze,
without inventing cloud cover or when rain falls.

The camera looks through the future doorway of dwelling 12482. The
household shares a centre coordinate. Five people here now have distinct
poses. The observer derives places from the wall outline, skips the
door direction and rejects places too close to visible posts or the hearth.
Idle, resting and eating residents take available places by permanent id.
The pose follows the current building revision and actual ground height.
That build did not assign rooms, simulate walks inside, or move workers,
travellers, sleepers or residents on a household activity block. The
[threshold update](#morning-at-the-threshold) now separates sleepers. Overflow
at the centre can still overlap. Switching places can look abrupt.

Repeat on the development PC with the local snapshot from the large settlement run.

```powershell
$save = 'C:/TCE/recordings/m3-large-settlement/seed2-10000-day30/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $save -FreezeSnapshot -Entrance 12482 -Zoom 600 -RequireLevelPlot -RequireDawnSky -RequireSharedHome -RequireCrowdReuse -ValidateEarthworks -ValidateBuildingBatches -Require1440p -TimeoutSeconds 420
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $save -LiveSnapshot -ExpectedPlatforms 0 -Require1440p -ValidateBuildingBatches -TimeoutSeconds 420
```

RTX 4070 Ti, packaged Win64, 2560 × 1440, 10,024 residents, 1,899 buildings.
The two views have different cameras and workloads. The frozen run is a
placement check. Use the advancing overview to compare live performance.

| View | Frames | Mean ms | p99 ms | GPU mean ms | Resident MiB | Residents placed |
|---|---:|---:|---:|---:|---:|---:|
| Frozen entrance | 1,256 | 7.972 | 9.126 | 7.499 | 2,970.9 | 5,278 |
| Live overview to 06:22 | 620 | 16.134 | 27.227 | 7.154 | 3,016.7 | 4,904 |

Minimum spacing between assigned body centres in the same dwelling was
95.80 cm in both samples. The live render thread averaged 16.126 ms
and game thread 6.786 ms. The previous 16.043/27.186 ms live result
is similar. Frame pacing still misses 60 fps. The lighting pass also
checked night, winter and woodland. Night and woodland reveal the black
edge beyond the map. Compared with the README concepts, the dawn sky
lacks clouds, people look stiff, the ground has too little detail and
distant buildings repeat. The noon view into home 65 remains very dark.

## Moving crowds and distance fields

In the advancing overview above, the CSV profiler showed the render
thread spending 12.12 ms per frame preparing distance fields. The new
default excludes moving body parts and loads from that calculation.
It keeps the direct shadows of detailed residents. Moving objects can
lose some indirect occlusion. The same frozen entrance still showed
five distinct poses. The 560 × 500 pixel crop at (1160,700) around the
residents had 0.987 SSIM against the preceding capture. Check other
lighting angles and interiors before generalizing that comparison.

Run the live command above with `-ProfileFrames` and repeat with both
`-ProfileFrames -CrowdDistanceFields`. The runner saves `TCEFrames.csv`
beside the screenshot. The CSV profiler starts on a frame boundary,
covering one fewer sample than the observer in both profiled runs.
Do not use a profiled frame for a clean screenshot.

| Same build and live save | Frames | Mean ms | p99 ms | Distance-field preparation mean ms | GPU mean ms | Resident MiB |
|---|---:|---:|---:|---:|---:|---:|
| Prior setting, profiled | 608 | 16.494 | 27.364 | 11.945 | 7.245 | 3,055.7 |
| New default, profiled | 1,256 | 7.970 | 11.882 | 0.056 | 6.511 | 3,020.2 |
| New default, profiler off | 1,266 | 7.904 | 10.994 | — | 6.455 | 2,981.0 |

Both profiles averaged 170 draw calls. Both reported minute 128542,
4,904 assigned poses and 5,646 crop instances. Without profiling, the
game and render threads averaged 6.540 and 5.501 ms respectively.
The profiled crowd draw took 4.132 ms on the game thread, including
the work of updating transforms. These are ten-second samples after
five seconds of warmup. This improvement meets the 60 fps p99 target
in this specific view. The world has 12,128 posts and no roof panels.

As a separate check, the seed 7 day 1195 save advanced with 528
residents, 122 finished roofs, 2,072 wall panels, 6,934 building
instances and 359 home poses. At (7004,2850), yaw 196 and zoom 7200
the profile reported 177 draw calls, 6.389 ms mean, 7.982 ms p99,
5.903 ms GPU mean and 2,556.1 MiB resident. Its roof shapes still
repeat, and the ground between houses is unusually bare. A dense
finished city with traffic is still untested.

## Between the houses

| Original at 06:00 | Same camera with ground cover |
|---|---|
| ![Bare ground between houses](M3VillageCoverBefore.png) | ![Patchy cover and clear paths](M3VillageCover.png) |

![Closer view of the hall and ground-level tufts](M3VillageCoverNear.png)

In the seed 7 day 1195 save, physical blades faded out before the
camera's centre of attention. The new view uses the pattern of actual
grass and fern placements, following the calendar and weather. A first
pass revealed regular rows in grassland. Sampling roots with 6 cm
extents instead of 40 cm gives them room within each PCG cell. The
full plant and wind envelope still excludes worked ground. This does
not change which resources a resident can gather.

```powershell
$save = 'C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $save -FreezeSnapshot -ValidateFoliage -RequireCrowdReuse -FocusX 7004 -FocusY 2850 -Zoom 7200 -Yaw 196 -Require1440p -ValidateBuildingBatches -TimeoutSeconds 420
```

Use zoom 2350 for the closer view. Add `-NoCoverMask` for a control
without local footprints. Both versions use the new scan variation.
For the live test replace `-FreezeSnapshot -ValidateFoliage -RequireCrowdReuse`
with `-LiveSnapshot -ProfileFrames`.

At 2560 × 1440 on the RTX 4070 Ti, all 6,259 accepted roots touched
their mask. The full exclusion scan agreed on 9,707 candidates. In a
foreground grass patch (x 170–669, y 1040–1219, every second pixel),
mean absolute green-channel difference six pixels apart rose from
1.00 to 3.61 on a 0–255 scale. The control measured 2.43. This measures
small-scale contrast only. Tufts are still conspicuous near the camera,
crop boundaries look abrupt and roofs repeat compared with the concept.

| Packaged view | Mean ms | p99 ms | GPU mean ms |
|---|---:|---:|---:|
| Frozen, original | 6.067 | 6.758 | 5.572 |
| Frozen, updated | 6.040 | 6.715 | 5.544 |
| Updated close view | 6.220 | 6.937 | 5.707 |
| Live 528 residents with profiler | 6.368 | 7.840 | 5.879 |
| Live 10,024 residents without profiler | 7.689 | 10.444 | 6.463 |

The 528-person live run logged 8.58 ms for a grass rebuild. The
diagnostic full scan took 26.84 ms including rebuilding the grass.
These are single rebuild samples. Test frame spikes while travelling.
The headed crop, woodland, winter, low and disabled budgets, dawn,
Smoke and M3 checks passed. The August harvest replay retained 650
headed and 650 cut instances. Its older content fingerprint differs
so the check covers presentation only.

## Looking inland

![The settlement 28 metres from the eastern map edge](M3MapEdge.png)

In the previous Night view, empty space beyond the map hid much of
the upper frame. The camera now looks inland on initial framing when
needed. Night and Woodland retained the original 38.94° downward angle
and distance. In Night, near-black samples fell from 28,503 to zero of
40,825 in the same rectangle. The lighting and land extent were unchanged.

```powershell
./tools/test-unreal.ps1 -Scenario Night -Require1440p -RequireMapCoverage
./tools/test-unreal.ps1 -Scenario Woodland -Require1440p -RequireMapCoverage
```

Both views, the saved seed 7 village, the seed 2 live overview and a
deliberately outward view passed all 64 perimeter samples. For the last
case, use seed 7 day 1195 with `-FocusX 28 -FocusY 28 -Zoom 4800 -Yaw 180`.
The camera kept the bearing and used a 78° depression and 33.2% distance.
The test samples the ground at the boundary. It cannot guarantee every
pixel over steep drops or while following someone right at the edge.
Manual pans stop 12 m inside the map. Entrance views stay independent.

The 1440p live replay of 10,024 residents and 1,899 buildings measured
7.632 ms mean, 10.709 ms p99, 6.443 ms GPU mean and 3,021 MiB resident.
This is the early settlement. The older 528-person village and dawn
entrance checks passed too. The centre crops of the village and entrance
matched their earlier cameras closely (SSIM 0.996 and 0.991).

## Wind on the river

| Previous surface | Shorter crests |
|---|---|
| ![Parallel bands](M3CurrentBefore.png) | ![Broken reflections](M3Current.png) |

These are 1100 × 600 crops at (745, 815) of the 1440p Woodland check
above. The 27 reaches, 14,214 moving vertices and 2.899 m/s maximum
current matched. The obvious diagonal bars weakened. The strongest
component at 10–15 cycles along a single strip fell from 4.08 to 1.89
green-minus-red levels. The strip averages 36 pixels per row around
x = round(954 − 0.84y) for y = 40…304 in the crops. This describes
two frames with different ripple phases. Broader waves remain. GPU
mean was 7.108 then 7.099 ms. Frame p99 was 9.010 then 9.110 ms.

```powershell
./tools/test-unreal.ps1 -Scenario Spike
./tools/capture-unreal-demo.ps1 -Scene Water -Rate 1 -CaptureSeconds 7
```

The packaged Night and Spike checks passed, including bank placement,
stage, current direction and speed. The separate local clip in
`recordings/m2-capture/978f4ea6e37148e9b6897e0e464bbcb4/water.mp4`
advanced from minute 229747 to 229759 on a 15.18 m reach at 3.62 m/s.
It still shows angular bends and an abrupt, broad strip of bare bed.

## Riverbank detail

| Entire river cells | Local channel triangles |
|---|---|
| ![Broad gravel strip](M3Current.png) | ![Soil and grass near the channel](M3BankDetail.png) |

Both crops use the same Woodland framing. Most of the bare surface now
follows the reported banks. The water still turns at sharp angles. The
concept shows irregular banks with overhanging vegetation and relief.
The shader does not create those or move any water.

Run the earlier Woodland, Night, Spike and Water commands. The local
clip `recordings/m2-capture/2ba0e3e5caea40b9bdad2437bb4c8844/water.mp4`
shows the first optimized material from minute 229748 to 229759.
In Woodland the initial two full distance passes took 11.88 and 11.91 ms
including upload setup. Limiting work to occupied blocks and their
neighbours gave 1.89 and 2.18 ms in the final build, retaining 28,253
bed texels and 17,178 margin texels. The 47 centre samples passed.
These are individual rebuilds. The mask uses 1.125 MiB of texels.
Final Woodland mean/p99 at 1440p were 7.598/9.056 ms, GPU mean 7.154 ms.

The first large replay exposed a missed error. A one-point reach had
no offsets and disabled detail for all 271 reaches. The updated build
skips the singleton and checks every measured view. The live seed 2
replay with 10,024 residents and 1,899 buildings measured 7.778/11.140 ms
mean/p99, 6.438 ms GPU mean and 3,050 MiB resident. It included a narrow
reach with 516 bed texels. Spike checked the wet/dry overlap separately.

## Covering a workshop

| Whole bays only | Same saved work, partial bay visible |
|---|---|
| ![The previous roof](M3WorkshopRoofBefore.png) | ![The active strip extends along the ridge](M3WorkshopRoof.png) |

| Earlier start in a separate run | Reverse view after four days | After ten days |
|---|---|---|
| ![First strip at 6.38%](M3WorkshopRoofStart.png) | ![Second slope at 74.75% overall](M3WorkshopRoofReverse.png) | ![Workshop in the finishing stage](M3WorkshopRoofFinish.png) |

Workshop 76 is the household's response to crowding in a controlled
starting scenario with a firm, framing knowledge and spare timber.
The agents chose the replacement and did the work. The simulation
accounts for labour and materials by stage. Unreal follows the saved
grammar order to show which strip is covered. The agents do not yet
choose the order of individual strips or move to the active rafter.

| Seed 3 replay | Roof stage | Drawn area of 65.27 m² |
|---|---:|---:|
| Verified source | 36.32% | 23.71 m² |
| One day later | 44.36% | 28.95 m² |
| Four days later | 74.75% | 48.79 m² |
| Ten days later | Finishing | Both slopes covered |

The verified source starts at minute 194760. In a separate live run
at 45×, assembly advanced through 23.71, 25.37, 27.04 and 28.95 m²
without a reload. At 1440p, mean/p99 were 6.153/6.962 ms. The saved
day-four continuation through day ten matched all 52 section digests
of the uninterrupted run. The first strip in the table of pictures is
from the earlier local run without the `verified` subfolder.

```powershell
$source = "$PWD/recordings/m3-bay-surfaces/verified/roof-underway/g0000000001-manual.tcesave"
$camera = @{Scenario='Actions'; Snapshot=$source; FocusX=604.27; FocusY=2166.15; Yaw=196; Require1440p=$true; RequireMapCoverage=$true}
./tools/test-unreal.ps1 @camera -Zoom 780 -FreezeSnapshot -ExpectedAction building -RequirePartialRoof 76
./tools/test-unreal.ps1 @camera -Zoom 1250 -LiveSnapshot -LiveRate 45 -RequirePartialRoof 76 -RequireRoofAdvance
./tools/test-unreal.ps1 -Scenario M3 -ValidateBuildingBatches
./tools/test-unreal.ps1 -Scenario Smoke
```

For the daily saves use `cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --load $source --days 4 --architecture --digest --save-to $newDirectory`
from `kernel`, with a fresh local destination. Use days 1 and 10 for the
other samples. Set yaw 16 and zoom 1100 to see the opposite slope on day 4.
The placed M3 diagnostic separately checked 10 joins, 16 panels and exact
restoration after failure. At this point work poses still missed the roof
edge. See the follow-up below. Test a live tile roof and
a wider range of pitch and bay dimensions.

## Working at the eave

In the [controlled workshop run](#covering-a-workshop), the only builder
at the source minute was resident 43 on building 79. Workshop 76 already
had a partly covered roof. It correctly had no worker on the boards.
One day later the kernel assigned resident 3 to 76. Earlier builds
showed this person working at the centre, often hidden behind rafters.

| After the source save | First slope, day 1 | Opposite slope, day 4 |
|---|---|---|
| Watch builder at 1440p | [Morning](M3EaveBuilder.png) | [Three days later](M3EaveBuilderReverse.png) |
| Covering out of 65.27 m² | 28.95 m² | 48.79 m² |
| Edge above the boards | 122.0 cm | 119.1 cm |
| Frame time mean / p99 | 6.021 / 6.726 ms | 5.858 / 6.092 ms |

Both views used the same resident, no yaw override, 40 people and nine
buildings. The automatic orbit reversed as the active slope changed
between loads. The retained hand centre lay 2.75 cm outside the end
face, 12 cm from the edge of the installed strip. Both soles agreed
with the board top to 0.001 cm in the transform check. This measures
the instance geometry, not physical collision or a climbing route.
Use the daily saves generated above. The paths below are local.

```powershell
$runs = "$PWD/recordings/m3-large-settlement/roofbay-life"
foreach ($day in 1,4) {
    $save = "$runs/day$day/g0000000001-manual.tcesave"
    ./tools/test-unreal.ps1 -Scenario Actions -Snapshot $save -FreezeSnapshot -WatchBuilder Active -ExpectedAction building -RequirePartialRoof 76 -RequireRoofContact -FocusX 604.27 -FocusY 2166.15 -Require1440p -RequireMapCoverage
}
```

Replacing `-FreezeSnapshot` with `-LiveSnapshot` on day one advanced
minute 196200 to 196223 with the same builder still in contact. A separate
day-four check preserved an explicit 150° bearing. Before the camera
change, the 45× run finished its sample at minute 195840 with all 40
residents asleep and no work contacts. Day ten had zero staging bays.
Residents 15 and 17 separately braced posts 1015 and 1017 in the seed-3
crew test. The final package passed Smoke, Spike, the six-building M3
diagnostic with exact restoration, the wall cutaway with fitted floor,
three crowd detail steps and all 1,454 eligible loads.

The worker is easier to see than in the earlier centre pose. The
README concept still has much richer vegetation and material variation.
The clothes and limbs are stiff, thatch courses repeat, and the bare
ground stops abruptly. There is one full-size stance per platform.
The observer estimates the work location from stage progress. It does
not simulate climbing, stage a tool or assign a job to a helper.

## Grass at the edge of worked land

| Workshop 76 at 06:00 | Earlier | Shorter grass and visible soil |
|---|---|---|
| Day 1 | [First slope](M3EaveBuilder.png) | [First slope](M3WorkshopGround.png) |
| Day 4 | [Reverse view](M3EaveBuilderReverse.png) | [Reverse view](M3WorkshopGroundReverse.png) |

Repeat [Working at the eave](#working-at-the-eave) with `-RequireCoverMargin`.
The day-one view kept all 4,449 plant roots and tapered 438. Day four
kept 4,427 and tapered 485. The 12 m spatial index agreed with a full
scan on 6,852 and 7,073 candidates respectively, including distance
to the nearest plot for accepted plants. Each view checked 1,115 mask
samples against all reported boxes. Both retained the builder's hand
and foot contacts. In the 1440p day-one foreground (every second pixel
in x 990–1239, y 1100–1299), green-channel standard deviation rose
from 4.41 to 7.32 on a 0–255 scale. This measures contrast only.

The transition uses building plots, cleared field fractions and earthwork
boxes. All plants pass the existing full-size clearance checks before
shortening. The soil blend and patch-dependent height are estimates.
The kernel supplies no local grass height or wear history for each root.
The material now gives the scaffold a clearer setting. Clumps farther out
still repeat, and the field overlay and regular roofs remain conspicuous
beside the README concepts.

The day-455 and day-300 Village flights above also passed with
`-RequireCoverMargin`. On return the growing plots covered 38,150 m²
with 9,475 crop clusters. The fallow plots covered 31,699 m² with none.
The seed-7 day-1195 close view at 7004,2850 m, zoom 2350 and yaw 196
kept 6,259 roots and tapered 1,038. The 9,707-candidate full check
agreed. The rebuild took 30.373 ms including the check and 7.965 ms
in a separate replay with diagnostics off. These are single samples.

| Live day-30 replay, 10,024 people at 1440p | Grass rebuild ms | Frame mean / p99 ms | GPU mean ms |
|---|---:|---:|---:|
| Earlier ground | 7.125 | 7.623 / 10.225 | 6.441 |
| New margins, scanning nearby plots | 10.761 | 7.741 / 10.967 | 6.455 |
| New margins, indexed | 7.825 | 7.650 / 10.610 | 6.469 |

Both margin runs tapered 961 of 1,037 accepted roots. No diagnostic
full scans were enabled. The indexed replay advanced 22 simulated
minutes and used 3,044 MiB resident. This tests an early settlement,
with 1,899 buildings and 12,148 building instances. It does not
establish dense city or sustained camera travel performance.

## Straw and snow on round roofs

| Earlier winter roof | Revised winter roof |
|---|---|
| ![Horizontal bands of snow](M3ReedSnowEarlier.png) | ![Snow broken over the thatch](M3ReedSnow.png) |

Both 1600×1000 winter runs reached minute 517,763 at focus 828,1964 m,
yaw 0°, pitch −38.942°. The seed and camera match. Separate runs produced
different field counts (41 and 39). In the roof interior at x 215–480,
y 430–835 inclusive, the 95th percentile absolute difference in 8-bit
grayscale four pixels vertically apart fell from 33 to 9. This measures
contrast across the bands only. The first revision exchanged rings for
vertical stripes. Removing the repeating fibre phase from snow retention
helped. Some mottling remains and the cones still look very similar
compared with the variety of silhouettes in the README concepts.
Snow coverage estimates appearance without simulating depth or weight.

| House 70 at 1440p | Earlier surface | Revised surface |
|---|---|---|
| Repair in progress | [Earlier](M3ThatchWork.png) | [Scaffold in place](M3ReedRepair.png) |
| Same save advanced | [Earlier](M3ThatchRestored.png) | [Scaffold removed](M3ReedResumed.png) |

The [original household run](#reed-courses-through-repair) supplies the
older seed-7 save. Both loads warned about changed content and verified
52 chunks. Group 50333440 had loss 0.151746. With work 33.7539% complete
the observer displayed 0.100526. The resumed kernel repaired the group
at minute 1,491,024. At capture minute 1,491,060 loss was zero with no
active repair. All 23 rafter bounds remained inside the covering. No
resident was standing on the platform in the first frame.

Run from C:/TCE with the local evidence folder present.

```powershell
$evidence = 'C:/TCE/recordings/m3-natural-upkeep/seed7-v3'
foreach ($phase in 'during','resumed') {
    ./tools/test-unreal.ps1 -Scenario Upkeep -UpkeepEvidence $evidence -RepairPhase $phase -Zoom 1150 -Yaw 160 -Require1440p -ValidateBuildingBatches
}
./tools/test-unreal.ps1 -Scenario Winter -WoodlandView -FocusX 828 -FocusY 1964 -Zoom 1200 -ValidateFoliage -RequireUnderstory -ValidateBuildingBatches
./tools/test-unreal.ps1 -Scenario M3 -ValidateBuildingBatches
```

Blender measured a peak 40.67° shading deviation from the nominal slope
in the old covering. The new cone and wedge peaked at 3.62° across
17,952 exterior corners. All 16 rotations, 1,136 shared normals and
25,414 round-roof coverage rays passed. The separate six-design test
restored 16 panels exactly. The same frozen summer settlement as in
[the grass check](#grass-at-the-edge-of-worked-land) held 528 people and
124 buildings. Mean frame time went from 6.204 to 6.201 ms and GPU time
from 5.689 to 5.686 ms at 1440p. These differences are too small to
infer a speed change.

The live 10,024-person run above advanced 22 simulated minutes with
1,899 buildings and 12,148 building instances in 20 pools. At 1440p,
1,291 frames averaged 7.754 ms with 11.043 ms p99, 6.447 ms GPU mean
and 3,074 MiB resident. The earlier mean was 7.650 ms. The replay
does not establish dense city performance.

## Two hands at the eave

[Five seconds, side by side](M3BuilderStroke.mp4) shows resident 3
working at workshop 76 in two live runs. Each half uses a 960×1080
crop of a 1440p recording, sampled at 30 fps from logged capture times.
The camera now looks over the working arm. Compare the earlier
[wide view](M3EaveBuilder.png). The full frames below come from
separate paused runs with the same starting saves.

| Packaged Unreal on the RTX 4070 Ti | [Day 1, left](M3BuilderStroke.png) | [Day 4, right](M3BuilderStrokeReverse.png) |
|---|---:|---:|
| Height of eave above platform | 122.0 cm | 119.1 cm |
| Press / lift samples in live run | 477 / 149 | 478 / 148 |
| Largest palm step between samples | 1.905 cm | 1.957 cm |
| Paused frame mean / p99 before (ms) | 6.020 / 6.810 | 5.887 / 6.363 |
| Paused frame mean / p99 after (ms) | 6.021 / 6.828 | 6.051 / 6.776 |

Reproduce with the [daily saves](#working-at-the-eave). For the stills
use the command there with `-RequireCrowdReuse`. For the moving check
replace `-FreezeSnapshot` in the original command with
`-LiveSnapshot -RequireRoofStroke`. Add `-RecordFrames` for the clip.
Image readback took the recorded runs to about 48 ms per frame.
Without capture the day-one live run averaged 6.230 ms, p99 7.857 ms,
GPU mean 5.730 ms. Its largest palm step was 0.601 cm over 2,396
pose samples. Use runs without recording for comparisons. Framing
changed between versions, so these figures include camera effects.

In both movies the palms stayed 13.5 to 29 cm apart along the edge.
The probe checks the contact plane, elbows, hand orientation and
available strip using instance transforms. The paused check found both
soles on the boards. Blender verified the mirrored hands and joint
dimensions after FBX round trip. Finger curl is fixed. There is no
finger collision test, tool assignment or simulation of grip forces.
The return stroke is inferred. A narrow strip, low edge or thin tile
uses a brace only. Those fallback cases still need live captures.

The seed-2 day-30 replay at 2560×1440 sampled 1,276 frames with
10,024 people, 1,899 buildings, 128 detailed residents and 3,067 MiB
resident memory. Frame mean / p99 was 7.844 / 11.210 ms against
7.754 / 11.043 ms before. Mean game thread, render thread and GPU
times were 6.466, 5.598 and 6.497 ms. The matching architecture report
shows 100 huts at foundation and 1,799 at frame. No roof was finished.
This is a short early-settlement test. Dense city performance remains open.

The press and return are visible, though the hands fall into roof
shadow. Hair, sleeves, elbow joins and footwear still read as simple
shapes. Compared with the README valley, the overview lacks varied
building silhouettes and layered vegetation. The seed-7 day-1195 view
also looks repetitive despite 122 finished huts. The kernel already
commissions roof pitch and eave height from household taste within
the program bounds. Unreal derives the cone slope from the saved part
and offsets the skin out along its normal. Compare the distributions of
saved and drawn dimensions in that older settlement before changing either.

## Where the rafters meet

| A roof in progress | After a repair | A separate winter world |
|---|---|---|
| [Open rafters](M3OpenThatch.png) | [House 70](M3CrownComplete.png) | [Snow over the fold](M3CrownSnow.png) |

The [live settlement](M3RoofSurvey.png) had 528 residents and 124
buildings. Among 122 intact round roofs the kernel sent 104 pitch
values, 17 wall heights and 100 combinations of radius and rise in
centimetres. The largest pitch difference measured from the retained
instances was 0.0424°. After accounting for the thickness of the
covering, the roof met the post tops within 1.58 cm. The frozen
replay gave the same counts and errors. These are measurements of
one world, including the rounding of parts to whole centimetres.

Compare [the previous close view](M3ReedResumed.png) with
[the revised fibres](M3CrownDetail.png). Both tight views crop the
top of the house. The wider view above shows the whole crown.
The new fold belongs to the installed covering. In the household
repair run the displayed loss fell from 0.100526 during work to zero
after the kernel recorded the repair at minute 1,491,024. All 23 rafter
bounds stayed inside the covering. The older saves reported a content
difference and passed 52 chunk checks. The winter camera ran at
1600×1000 with the snow line at zero. Four thatch pools shared the
kernel's moisture and snow parameters.

The 1,709-person save contained 2,540 wedges and no complete roofs.
Blender checked 16 sector rotations, 25,414 cone and wedge coverage
rays, 2,560 crown rays and 3,007 panel rays. Unreal's imported U runs
clockwise. An early test included the radial cuts in the eave samples.
The importer now checks the two cuts separately and verifies the nine
eave samples. The packaged check compares each wedge's stored texture
offset with its actual rotation. Neither check proves pixel-perfect seams.

In the separate six-design M3 diagnostic the crown hid with the roof,
returned on closing the cutaway, disappeared when the covering failed,
and returned at its original transform on repair. The ground beneath
the roof rose 40.102 cm and returned to its original elevation. This
fixture injects failure. The household run above supplies the evidence
for autonomous maintenance.

| Packaged 2560×1440, RTX 4070 Ti | Frame mean / p99 ms | GPU mean ms |
|---|---:|---:|
| Live village before | 6.367 / 8.015 | 5.868 |
| Live village after | 6.347 / 7.903 | 5.852 |
| Frozen village, closer | 6.356 / 6.992 | 5.848 |
| Partial roofs, frozen | 7.338 / 8.118 | 6.834 |
| House 70 after repair, tight view | 6.694 / 7.728 | 6.215 |
| 10,024 residents, live day 30, no roofs | 7.744 / 10.569 | 6.524 |

The live village added 122 instances in one pool, from 6,935 to
7,057. In 1,576 frames the game and render threads averaged 1.822
and 6.337 ms, with 2,599 MiB resident memory. The before/after timing
difference is too small to establish a speed change. Compared with the
README concept, the silhouettes still cluster tightly, even with many
distinct numerical pitches. The winter crown has a strong shadow
around its lower edge. Walls and yards still look smooth and empty.

From C:/TCE with local saves, repeat the [winter and repair commands](#straw-and-snow-on-round-roofs).
Use zoom 1550 for the wider view of house 70. For the surveys run

```powershell
$town = 'C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'
$open = 'C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 -Scenario Actions -Snapshot $town -LiveSnapshot -FocusX 7004 -FocusY 2850 -Zoom 7200 -Yaw 196 -Require1440p -ValidateBuildingBatches
./tools/test-unreal.ps1 -Scenario Village -Snapshot $town -FreezeSnapshot -FocusX 7004 -FocusY 2850 -Zoom 3600 -Yaw 196 -ExpectedRoundRoofs 122 -Require1440p -ValidateBuildingBatches -RequireCrowdReuse
./tools/test-unreal.ps1 -Scenario Village -Snapshot $open -FreezeSnapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 1450 -Yaw 90 -ExpectedRoundRoofs 0 -Require1440p -ValidateBuildingBatches
```

## Closing a workshop wall

| Earlier surface | Worked earth |
|---|---|
| [Workshop, afternoon](M3DaubBefore.png) | [Workshop, afternoon](M3DaubWork.png) |
| [Round house, dawn](M3DaubRoundBefore.png) | [Round house, dawn](M3DaubRound.png) |

Household 2's workshop 76 comes from the [seed 3 replacement
run](#woven-walls-and-earthen-coats) with supplied knowledge, timber
and demand. Both advancing captures reach about 13:24 on May 9.
Look under the window and at the first strip of earth beside the door.
Finer grain replaces the old cloudy patches. The darker foot of the
wall stays at the foundation. A window sill does not start another
wet edge. Across nine buildings the frozen May 8 view had 46 exposed
tiles and 139 enclosed panels. By the afternoon capture those counts
were 10 and 143, with one partial coat and five residents building
across the settlement. Individual hand placements on the coat remain
unknown. The simulation supplies stage progress and condition.

On [May 15 in rain](M3DaubRain.png), all 146 woven panels were
covered. The material reported 8.583 mm of precipitation, soil 0.3882
and 8.821 °C. Compare [the covered end](M3GableCovered.png) with
[the opposite gable](M3GableInfill.png) the next afternoon. The old
triangular solid had 20 inward faces. The corrected Blender export
passed checks for winding, volume, extents, closed edges and UVs.
The ends now close the frame but the narrow seams under the window
and striped roof edges still look manufactured. The ground between
homes is much barer than in the README valley concept. Rain exposure
ignores local shelter and wind shadows.

From C:/TCE use the workshop commands above. For either end use
`-Scenario Actions -Snapshot "$root/wattle-14/g0000000001-manual.tcesave" -FocusX 604.27 -FocusY 2166.15 -Zoom 840 -Yaw 145 -Require1440p -ValidateBuildingBatches`.
Use yaw 325 for the covered end. The frozen round-house comparison
uses `-Scenario Village -Snapshot "$root/minimum-long485/g0000000001-manual.tcesave" -FreezeSnapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 890 -Yaw 90 -Require1440p -ValidateBuildingBatches`.

| RTX 4070 Ti, 2560×1440 | Frame mean / p99 ms | GPU mean / p99 ms | Resident MiB |
|---|---:|---:|---:|
| 1,709 paused, earlier | 6.767 / 7.706 | 6.236 / 6.417 | 2,609.5 |
| 1,709 paused, worked earth | 6.754 / 7.578 | 6.231 / 6.399 | 2,567.8 |
| 528 live, 124 buildings | 6.373 / 7.991 | 5.867 / 6.113 | 2,622.7 |
| 10,024 live, day 30 | 7.736 / 10.260 | 6.514 / 6.814 | 3,082.1 |

The 1,709-person view has 6,567 earthen panels and 2,540 roof sectors.
The difference between single runs is small. The day-30 world has
1,899 building records but zero earthen panels. It cannot establish
performance in a finished city. In the separate six-design M3 diagnostic,
18 wall pieces rose with a 40.102 cm test fill. All 113 wall and gable
instances tracked their material datum within 0.0001 cm both ways.

## Following the thatch around the eave

| Willowstead, June 29 at dawn | Same house closer to the eave |
|---|---|
| [Entrance and rafters](M3RoundDoorway.png) | [Pair of planks at lower right](M3RoundBoards.png) |

The old scaffold aimed at the centre of the roof. Every side of a
circle is equally close to that point. This version used the last
installed sector's radial cut, including overhang and clearance, to
orient the boards. It keeps them at least 65 cm either side of the
door axis in front of the house. A four-foot terrain check sets the
height. With no installed sector the previous wall rule still applies.

| Existing seed 2 save | Total platforms | Roof sectors | Platforms at covered edges | Moved for doors | Under 91 cm reach |
|---|---:|---:|---:|---:|---:|
| minimum-long485 | 376 | 2,540 | 355 | 37 | 32 |
| minimum-changed486 | 377 | 2,539 | 354 | 38 | 32 |
| minimum-resumed490 | 377 | 2,566 | 354 | 35 | 33 |

The first checks on the later saves wrongly expected 376 platforms.
The kernel's `minimum-changed-five-days.log` lists one wall site and
376 roof sites. Both reruns passed with 377 (`lip1-extra-*`). Readback tests cover both
boards, the door passage, tangent, height limit and the sector alignment
where entry clearance permits. No new actor or platform was added.
[Shared seams](#two-builders-at-one-roof-seam) now take priority over
that outer cut when the previous wedge and door clearance allow.
One example from C:/TCE follows.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$open = "$root/minimum-long485/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 -Scenario Village -Snapshot $open -FreezeSnapshot -FocusX 720.75 -FocusY 4681.1 -Zoom 650 -Yaw 325 -ExpectedPlatforms 376 -RequireRoundAccess -Require1440p
```

The [advancing settlement](M3RoundSettlement.png) reached 06:23.
There were nine people building across the world. This short run
did not cross a sector boundary. The assembly comparisons use distinct
saves. At that point round platforms lacked a matched worker pose or a climb.
The close boards look very dark, the sleepers are stiff and fir branches
can hide the whole building from one side. The repetitive bare yards
remain far from the README concept. No shrub, tool or structure was
added to disguise that.

At 1440p on the RTX 4070 Ti, the 1,709-person view at yaw 90 and
zoom 890 took 6.787/7.543 ms frame mean/p99 and 6.261/6.435 ms GPU
with 2,571 MiB resident. The wider live view at yaw 265 and zoom 3000
took 8.578/10.169 ms and 8.124/8.402 ms GPU with 2,752 MiB. The different
cameras preclude attributing that difference to simulation cost. The
separate 10,024-person day-30 replay took 7.753/10.662 ms with 3,097 MiB
and zero platforms. It remains an early construction test.

## Working around a curved eave

The same June 29 morning in Willowstead shows three different reaches.
On the earlier package the camera followed Hesta to the middle of
the room, hid the roof and showed her working in air. The new package
places her on the inner plank at the last installed sector. Her
housemate at the same site stays off the occupied board.

[Five seconds of motion](M3RoundStroke.mp4) pairs Cerys on the left
with Pirra on the right. Each side uses the centre 960×1080 pixels
from 95 recorded frames of a separate live run, resampled at 30 fps
using the capture times. Add `-RecordFrames` to the two commands for
2440 and 2487 below. Recording averaged 52.3 and 52.6 ms per frame.
The table uses runs without continuous image readback.

| Live 1440p on the RTX 4070 Ti | [Hesta, 126](M3RoundHesta.png) | [Cerys, 30](M3RoundBuilder.png) | [Pirra, 666](M3RoundCrouch.png) |
|---|---:|---:|---:|
| Building | 3238 | 2440 | 2487 |
| Board to nominal eave (cm) | 104.11 | 102.85 | 94.51 |
| Poses sampled | 2,129 | 2,330 | 2,265 |
| Press / release samples | 1,138 / 357 | 1,258 / 387 | 1,206 / 378 |
| Largest moving palm step (cm) | 2.19 | 1.36 | 1.19 |
| Frame mean / p99 (ms) | 6.955 / 8.553 | 6.371 / 7.882 | 6.550 / 8.300 |
| GPU mean / p99 (ms) | 6.470 / 6.746 | 5.890 / 6.151 | 6.042 / 6.308 |
| Resident memory (MiB) | 2,692 | 2,694 | 2,700 |

The early standing pose omitted Pirra because the edge was below
99 cm. That run failed with zero samples. A 4.49 cm hip drop now lets
her reach it. Both knees bend with fixed thigh and shin lengths. The
importer checked nine corners then. It now checks all 33 points. The
probe reads back the moving instances, intersects each palm's radial
line with the installed edge and checks both arm and leg chains.
Peak error across the three runs was under 0.032 cm. The soles
landed on the inner board. These are transform checks against the
imported profile. They do not measure individual fingers or clothing.

From C:/TCE with the local evidence save, run the following in PowerShell.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$live = @{
    Scenario = 'Actions'
    Snapshot = "$root/minimum-long485/g0000000001-manual.tcesave"
    LiveSnapshot = $true
    WatchBuilder = 'Active'
    ExpectedAction = 'building'
    Require1440p = $true
    RequireRoundAccess = $true
}
./tools/test-unreal.ps1 @live -FocusX 744.94 -FocusY 4646.56 -RequireRoundStroke 3238
./tools/test-unreal.ps1 @live -FocusX 822.92 -FocusY 4623.32 -RequireRoundStroke 2440
./tools/test-unreal.ps1 @live -FocusX 636.85 -FocusY 4685.16 -RequireRoundStroke 2487
./tools/test-unreal.ps1 @live -FocusX 777.58 -FocusY 4570.33 -ExpectUnbracedSite 2819
./tools/test-unreal.ps1 @live -FocusX 594.57 -FocusY 4610.73 -ExpectUnbracedSite 2494
```

The last two checks follow a site where the entrance diverted the
platform and a smaller resident whose reach differs from the adult
rig. Neither should inherit an adult pose on that plank. There is
still no climb or step between boards. The kernel supplies the task,
site and progress. The hand motion illustrates that task. A press
sample counts one observed frame, never a unit of work.

The three short runs each had 1,709 residents and 381 buildings.
The camera and shadows differ. In the README concept, people and
buildings sit among varied planted and worn surfaces. Here the
yards look bare, the people still share a stiff silhouette and the
shadowed thatch makes Pirra's fingers hard to see. M3 remains open.

## Worked ground and foot traffic

[Live Willowstead, 06:23](M3WillowsteadSoil.png) shows 1,709 residents and
381 buildings. The result is easiest to see at ground level. Compare the
strip of lit ground between the houses and trees, or the broken orange
surface in the second settlement. These are unedited packaged captures.

| Frozen view | Uniform surface control | Earth moved and surveyed traffic |
| --- | --- | --- |
| Willowstead at 06:00 | [Control](M3UniformTread.png) | [Tread](M3SurveyedTread.png) |
| Seed 7, 528 residents | [Control](M3UniformSoil.png) | [Excavations](M3WorkedSoil.png) |

The controls use the same build and snapshot with `-UniformWorkedSoil`.
This disables patch sampling and optical variation for that comparison.
Work coverage, trail survey and geometry stay in place. Across the scene
area x=0–1849, y=112–1439, the red channel changed by at least ten levels
in 11.9% of pixels by the path and 15.0% at the excavation, but only 2.6%
in a separate wide view. This includes any temporal rendering differences.
The wide shot still has large areas of dark, bare ground and repeated roof
silhouettes compared with the README concepts. No pit sidewalls or new
resource stocks are implied by these colours.

An independent read of the saves found 386 pits, ten heaps and seven
platforms in Willowstead, and 147 pits and 24 heaps in seed 7. It excluded
57 and 50 ditches respectively. It reproduced the sampled interior counts
and byte ranges of 52 (109–249) and 58 (109–236) for the wide and lane
views and seven (244–246) for seed 7. In each view Unreal checked 6,241
points against the reported rectangles with zero wrong samples. The
Willowstead survey had 470 segments. Three camera moves found zero
differences in overlapping earthwork and trail texels.

| 2560×1440, RTX 4070 Ti | Frame mean/p99 ms | GPU mean/p99 ms |
| --- | --- | --- |
| Wide before | 8.032 / 8.784 | 7.562 / 7.747 |
| Wide with worked soil | 8.050 / 8.742 | 7.581 / 7.779 |
| Lane before | 6.495 / 6.750 | 6.038 / 6.218 |
| Lane with worked soil | 6.515 / 6.768 | 6.062 / 6.209 |
| Live with worked soil | 8.581 / 10.302 | 8.113 / 8.445 |

Short samples only. The live process used about 2,724 MiB. For replay
on this machine at `19a0c572`, use the following from C:/TCE. Logs
under `recordings/m3-large-settlement/yard0-*`, `yard1-*` and `yard2-*`
include two baseline and thirteen revised package runs. Winter used
1600×1000. Smoke exercised save/load and M3 restored all 16 roof panels.

```powershell
$save = 'recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave'
$view = @{Snapshot=(Resolve-Path $save).Path; FreezeSnapshot=$true; Require1440p=$true;
    FocusX=796; FocusY=4720; Zoom=1150; Yaw=335; ValidateTrails=$true;
    ExpectedWorkedEarthworks=403; RequireCoverMargin=$true; ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 -Scenario Village @view -RequireVariedSoil
./tools/test-unreal.ps1 -Scenario Village @view -UniformWorkedSoil
./tools/test-unreal.ps1 -Scenario Actions -LiveSnapshot -Snapshot $view.Snapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 4200 -Yaw 265 -RequireRoundAccess -Require1440p -ValidateBuildingBatches -ValidateTrails -ValidateEarthworks
```

## Grass between worked plots

At `6ed9cf3e`, compare the [frozen control](M3GrassControl.png) with
[the same camera and margins enabled](M3GrassMargins.png), then see
[ground detail by the path](M3TrailMargin.png) and [the advancing
settlement at 06:23](M3WillowsteadMargins.png). Exposed strips break up
the earlier nearly continuous brown floor. The green bands sometimes
trace plot shapes too closely. Repeated conical roofs, deep shadows
and sparse undergrowth still differ from the concept paintings.

The same 19,044 PCG candidates yielded 3,830 roots against 2,020 in the
control, with 878 ferns in both. All 15,067 eligibility checks matched
the full plot scan. There were 2,429 shortened plants, no trail or
earthwork overlap and no extra mesh pools. The path view gained 1,172
tufts. With a 2,048 limit, 1,849 candidates produced 373 plants including
186 extra tufts. A zero budget produced no candidates or plants.
The observer now skips identical earthwork texture uploads when a
distant dig changes its weight outside the current window.

| Willowstead at 2560×1440 | Frame mean/p99 ms | GPU mean/p99 ms | Resident MiB |
| --- | --- | --- | --- |
| Frozen control | 8.048 / 8.798 | 7.580 / 7.772 | 2,616 |
| Frozen margins | 8.116 / 8.823 | 7.645 / 7.846 | 2,625 |
| Live with diagnostic checks | 8.595 / 10.376 | 8.131 / 8.463 | 2,726 |

The frozen runs without the full scan took 9.246 and 9.393 ms respectively to rebuild
the PCG surface. The full diagnostic scan raised the latter to 50.998 ms.
These are single short runs on the RTX 4070 Ti. Logs are in
`recordings/m3-large-settlement/yard3-*` and `yard4-*`. Thirteen packaged
runs passed their original checks, including winter, seed 7, cache shifts,
save/load and exact M3 restoration. Inspection of the day-30 crowd image
revealed a rejected 2,693-trip query despite the passing render checks.
Do not use that run to assess movement.

Use the same `$save` as the worked-ground replay above.

```powershell
$wide = @{Snapshot=(Resolve-Path $save).Path; FreezeSnapshot=$true; Require1440p=$true;
    FocusX=721.28; FocusY=4678.38; Zoom=4200; Yaw=265}
./tools/test-unreal.ps1 -Scenario Village @wide -NoVerge
./tools/test-unreal.ps1 -Scenario Village @wide
./tools/test-unreal.ps1 -Scenario Village @wide -RequireVerge -ValidateTrails -RequireVariedSoil -ExpectedWorkedEarthworks 403 -ValidateBuildingBatches
```

## Loading thousands of walking routes

The [first capture](M3RejectedTrips.png) displayed a query error in
the upper left. Unreal had put all 2,693 requests into a message
limited to 256. The kernel rejected it. At `8d3d4ecb`, [the same
paused view](M3TripPages.png) retrieved every route in eleven queries.
A separate read of this save found 2,693 distinct trips and 7,809
vertices. The Willowstead control had 60 trips and 382 vertices. No
missing or decreasing vertex times were found. Both frozen views had
complete coverage with matching revisions, including a second run with
the crowd pose reuse checks enabled.

[Watch the residents move](M3MorningRoutes.mp4) or see the [wide](M3TenThousandRoutes.png)
and [near](M3WalkingBetweenPosts.png) views at 06:22. The clip uses
all 75 captures from 06:06–06:14, encoded at 15 fps for five seconds
at 1920×1080. The HUD's 1× corresponds to 96 simulated seconds per real
second here. Frame collection averaged 66.009 ms per frame. Use the
separate unrecorded runs for performance. At the last recorded sample,
all 4,290 walkers had matching paths. The first camera tried near
(203,3311) showed mainly vegetation, so the clip uses (357,4357).

| 2560×1440 on RTX 4070 Ti | Ready / active at capture | Frame mean/p99 ms | Game thread mean/p99 ms | GPU mean/p99 ms | MiB |
| --- | --- | --- | --- | --- | --- |
| Early settlement, frozen | 2,693 / 2,693 | 6.789 / 7.530 | 1.218 / 1.598 | 6.295 / 6.454 | 3,032 |
| Early settlement, live wide | 2,390 / 2,390 | 8.449 / 12.051 | 7.121 / 10.778 | 6.588 / 6.863 | 3,137 |
| Early settlement, live near | 2,390 / 2,390 | 8.563 / 12.697 | 7.262 / 11.229 | 6.646 / 6.931 | 3,162 |
| Willowstead, live | 92 / 92 | 8.660 / 10.358 | 2.548 / 4.034 | 8.191 / 8.571 | 2,751 |

These are short timing windows and point samples of route coverage.
The large save has 10,024 people and 1,899 early building sites, 12,148
batched parts in 21 pools and zero work platforms on load. Only 128
people received detailed poses. Live route changes can briefly leave
the observer using snapshot positions. The clip shows clusters at the
posts, repetitive frame shapes and dark, nearly bare yards. Compare
the richer ground, readable silhouettes and layered vegetation in the
README concepts. Dense completed cities and sustained frame pacing
remain open.

```powershell
$crowd = 'C:/TCE/recordings/m3-large-settlement/seed2-10000-day30/g0000000001-manual.tcesave'
$near = @{Snapshot=$crowd; Require1440p=$true; FocusX=357; FocusY=4357; Zoom=2750; Yaw=105; ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 -Scenario Village @near -FreezeSnapshot -ExpectedActiveTrips 2693 -RequireCrowdReuse
./tools/test-unreal.ps1 -Scenario Actions @near -LiveSnapshot
./tools/test-unreal.ps1 -Scenario Actions @near -LiveSnapshot -RecordFrames
```

## Morning at the threshold

[Outside before](M3HomeBefore.png) · [Outside after](M3HomeAfter.png) ·
[Inside at 06:00](M3SharedFloor.png) · [Live at 06:07–06:15](M3MorningHousehold.mp4)

The two exterior captures use Willowstead dwelling 2368 at the same saved
minute and approach. The apparent single sleeper in the middle of the
old doorway was five people. The new view leaves that line clear. Press
V near the entrance, then I to look through it. The rafters remain exposed
where construction is incomplete. The right panel can obscure residents.
The video uses all 94 recorded frames scaled to 1080p over five seconds.
At the end there were seven placed at home including two asleep. Changes
of pose and departure can still snap. The figures, parallel rows, bare
floor and repeated silhouettes are far from the README concept's detail.

The kernel reports a shared coordinate. Unreal fits poses, without
changing where anyone lives, works or travels. An independent read of
the local save frames checked household, distance, action, blocks, trips
and building state. Counts below exclude people ineligible for placement.

| Frozen seed 2 replay | Eligible awake | Eligible asleep | Placed and retained | Minimum axis gap |
| --- | ---: | ---: | ---: | ---: |
| Willowstead day 485, 1,709 people | 766 | 734 | 1,500 | 90.03 cm |
| Day 30, 10,024 people | 5,279 | 5 | 5,284 | 90.00 cm |

Both had zero overflow. In the second world six people were asleep,
five eligible. The first pass left eight awake residents unplaced in
Willowstead. Looking for free floor beyond the primary ring resolved
these cases. Tested homes included eight asleep at 2117, five asleep
and three awake at 2368, six asleep and two awake at 2515, and ten
awake at 14563 in the early settlement. The check measures spacing
between body axes, including sleepers' lengths. It does not prove
clearance of every animated limb or handle every future floor plan.

Unrecorded 2560×1440 packaged runs on the RTX 4070 Ti, in milliseconds
(mean / p99). The live large replay advanced from 06:00 to 06:22 with
2,390 of 2,390 active paths ready at capture, 4,905 placed at home and
128 detailed poses. These are short samples with unfinished sites.

| Scene | Frame | Game thread | GPU | Resident MiB |
| --- | ---: | ---: | ---: | ---: |
| Day 30 live before | 8.545 / 12.343 | 7.216 / 10.842 | 6.460 / 6.723 | 3,158.5 |
| Day 30 live after | 8.441 / 11.828 | 7.213 / 10.886 | 6.421 / 6.693 | 3,173.9 |
| Day 30 frozen after | 6.532 / 6.770 | 1.078 / 1.381 | 6.012 / 6.154 | 3,138.8 |
| Willowstead live after, near 2117 | 7.232 / 8.870 | 2.515 / 3.815 | 6.719 / 7.006 | 2,739.9 |

The live differences are too small to claim a speedup. Image readback
during the separate doorway recording cost enough to raise mean frame
time to 52.75 ms. Replay from C:/TCE with the private saves on this PC.

```powershell
$base = 'recordings/m3-large-settlement'
$willow = "$base/minimum-long485/g0000000001-manual.tcesave"
$large = "$base/seed2-10000-day30/g0000000001-manual.tcesave"
$check = @{ Scenario='Actions'; Require1440p=$true; ValidateBuildingBatches=$true }
./tools/test-unreal.ps1 @check -Snapshot $willow -FreezeSnapshot -Entrance 2368 -ThresholdView -Zoom 600 -ExpectedHomeResidents 8 -ExpectedHomeSleepers 5 -ExpectedPlacedResidents 1500 -ExpectedPlacedSleepers 734 -RequireCrowdReuse
./tools/test-unreal.ps1 @check -Snapshot $willow -LiveSnapshot -Entrance 2368 -ThresholdView -Zoom 600 -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot $large -FreezeSnapshot -Entrance 12482 -Zoom 600 -RequireSharedHome -RequireLevelPlot -RequireDawnSky -ValidateEarthworks -RequireCrowdReuse -ExpectedPlacedResidents 5284 -ExpectedPlacedSleepers 5
./tools/test-unreal.ps1 @check -Snapshot $large -LiveSnapshot -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Waking up in place

[Before](M3WakingBefore.mp4) · [After](M3WakingUp.mp4) ·
[Four frames from the new run](M3WakeSequence.jpg)

Both live replays cover 06:07–06:15 in Willowstead dwelling 2117.
Each five-second clip uses all 94 frames scaled to 1080p. The strip
crops frames 48, 57, 63 and 73. The previous build moved waking residents
straight to a new place. Watch the two people near the back left now
push up and stand where they slept. The first animation pass lifted an
elbow too high. The revised version brings the hand past the hip before
reaching toward the mouth during a kernel eating action.

The observer checks the current dwelling and available floor again at
each update. While someone rises, the longer sleeping footprint stays
reserved. Afterward the upright pose takes less space. Trips and work
override the pose. A frozen load reconstructs poses from the current
state and does not save intermediate animation. The overnight and
morning routines remain kernel decisions.

At `542d09f3`, the three live views (2117, 2368, 2515) each measured
five completed rises through intermediate trunk angles. Maximum horizontal
hip drift was 0.299 cm. Largest height step was 6.977 cm in the recorded
run. Elbow and wrist joins measured 0.000 cm error at log precision.
Wrists stayed at least 6.635 cm above the displayed ground, normalized
to adult scale. All fifteen completed transitions ended standing. The
seated end pose still needs a natural example. On the frozen saves, all
1,500 and 5,284 eligible residents retained their places without overflow.

The unrecorded day-30 run at 2560×1440 on the RTX 4070 Ti measured 8.538 ms
mean / 11.590 ms p99 over 1,172 frames, versus 8.441 / 11.828 previously.
Game thread 7.262 / 10.384, GPU 6.458 / 6.702 ms, resident memory 3,151 MiB.
All 2,390 active paths were ready. The 10,024 residents had 128 detailed
poses. The comparison shows similar short-run times at early sites.
Recording frame images separately raised frame mean to 52.940 ms in
the smaller world. The figures still look rigid beside the README
references, with simple faces, empty hands and bare floors. There is
still a sudden handoff to the shared coordinate for some departures.
There is no interior pathfinding or decision about where to sleep.

From C:/TCE on the development machine, use the following commands.
The staged executable uses its own Saved/Worlds. Each test below uses
a distinct evidence directory and a copy of the supplied save.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/wake3-stage.txt" -First 1).Trim()
$check = @{ Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; ValidateBuildingBatches=$true }
$willow = "$base/minimum-long485/g0000000001-manual.tcesave"
$large = "$base/seed2-10000-day30/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @check -Snapshot $willow -LiveSnapshot -Entrance 2117 -ThresholdView -Zoom 600 -RequireRise -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot $large -LiveSnapshot -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Passing at the door

[Watch the five-second replay](M3DoorPassing.mp4) ·
[Before separating the pair](M3DoorOverlap.jpg) ·
[After](M3DoorSequence.jpg)

At minute 783723 in Willowstead, 1363 and 1365 take opposite 6.18 m
trips at home 2103. The kernel times them at 0.096 and 0.098 minutes.
The trip is still active when the first whole-minute snapshot shows its
endpoint. The original viewer could skip the entire crossing. The first
interpolation attempt drew both bodies through each other. Both still
reached the correct endpoints. The comparison strips crop frames 61, 68,
73 and 81 from that attempt and the corrected run, within 28 ms of each
other by capture time. The clip uses all 95 frames from the latter,
scaled from 1440p to 1080p over five seconds, decoded after encoding.

At `53d9a0ea`, a qualifying pair crosses the door single file and
passes outside. For trips 9017561 and 9017571 the rendered body centres
stayed at least 72 cm apart over 37 samples at 0.25x. Closest approach
was about 107 cm outside. At 1x all three observed passes held 72 cm.
The probe checks linear sweeps between consecutive body positions.
Across four live replays at 2103, 2117 and 2368, 20 completed crossings
(17 distinct trips) missed the centre of the opening by at most 0.09 cm
and ended with 0.000 cm reported error. The largest recorded frame step
was 82.90 cm while capturing at 1x. At 2368 three rises also passed.

This is a visual delay on active short trips, up to half a second at
1x or two seconds at quarter speed. See [eligibility and controls](../../unreal/README.md#crowd-routes).
No simulation change. The test measures horizontal body centres. It
cannot rule out limbs clipping, low eaves, other obstacles, contact
with sleepers or sudden handoffs to a floor place. The two-person
offset does not solve groups, replans or interior navigation. The
figures still turn sharply, feet slide and the rooms look bare.

The advancing day-30 view had 10,024 people, 1,899 buildings, 128
detailed rigs, 2,390 of 2,390 routes ready and 2,652.3 MiB resident.
At 2560×1440 on the RTX 4070 Ti, 1,150 frames took 8.704 ms mean and
12.062 ms p99 (previously 8.538 and 11.590). Game thread mean/p99
was 7.438/11.323 ms, render thread 6.221/7.674 and GPU 6.438/6.670.
Single short runs. The view has scattered posts and mostly open ground,
far from the density, layered vegetation and finished buildings in the
concept. This does not establish performance for a mature city.

Replay with the local stage, copied saves and separate evidence on D.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/door2-stage.txt" -First 1).Trim()
$check = @{ Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; ValidateBuildingBatches=$true; LiveSnapshot=$true }
$willow = "$base/minimum-long485/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2103 -Zoom 600 -LiveRate 0.25 -RequirePassing -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2103 -Zoom 600 -RequirePassing
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2117 -Zoom 600 -LiveRate 0.25 -RequireDoorTrips -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2368 -Zoom 600 -ThresholdView -RequireRise -RequireDoorTrips -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Ducking under thatch

[Five seconds at quarter speed](M3LowEave.mp4) ·
[Original crossing](M3LowEaveBefore.jpg) · [With head clearance](M3LowEaveAfter.jpg)

In the old second frame the outgoing resident's hair pokes through the
roof. The same 06:00 Willowstead save now shows the taller resident
bending more deeply than the shorter one. Both straighten after the
crossing. The original crops use frames 67, 70, 73 and 77. The new crops
use 63, 66, 69 and 73, selected by elapsed time near 8.36, 8.53, 8.73
and 8.94 seconds. The 1080p clip uses all 92 frames from the new
five-second capture. The full clip decoded successfully.

At `2e3e7c00`, 13 crossings at 2103 (including repeated trips at
two playback speeds) measured 5.17–5.72 cm minimum clearance per
crossing against the lower bound of the thatch return. Standing
upright there would exceed the bound by 21.73–48.36 cm. The probe
sampled 2–28 frames near the rim per crossing. Four opposing passes
kept 72 cm between hip centres. Seven crossings at 2117 and 2368 had
open approaches and just 2.5 cm of ordinary walking motion. The leg
length error reported 0.000 cm in all 20 crossings.

The first crouch left too little margin at the inner lip. At 1x the
transformed head bounds missed the target by up to 1.41 cm on the
outbound trip. The corrected motion leads with the head and lets the
outgoing resident stand sooner. The terrain check now reads the lower
ankle for these walkers, since a standing hip height is wrong mid-bend.
The action check requires a matching active walk and nearby low cover
for a tilted walking torso. These are rendered samples. They cannot
establish continuous collision safety, and other roof forms, exposed
rafters and loads still need clearance work. The deep squat, stiff
garment, sliding feet and abrupt turns remain visible.

The same advancing 10,024-person day-30 view measured 8.605 ms mean
and 11.788 ms p99 over 1,164 frames on the RTX 4070 Ti at 1440p.
Game thread mean/p99 was 7.328/10.830 ms, render 6.237/8.022 and GPU
6.402/6.675. Resident memory was 2,636 MiB. All 2,390 routes were ready
and 128 rigs detailed. The previous 8.704/12.062 ms result is similar.
The sparse ground cover and mostly unfinished frames still fall well
short of the README concept. A dense roofed settlement remains untested.

Use a copy of the saved world and the local test stage on D.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/eave4-stage.txt" -First 1).Trim()
$check = @{ Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; ValidateBuildingBatches=$true; LiveSnapshot=$true }
$willow = "$base/minimum-long485/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2103 -Zoom 600 -LiveRate 0.25 -ExpectedEave Duck -RequirePassing -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2103 -Zoom 600 -ExpectedEave Duck -RequirePassing
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2117 -Zoom 600 -LiveRate 0.25 -ExpectedEave Open -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot $willow -Entrance 2368 -Zoom 600 -ThresholdView -RequireRise -ExpectedEave Open -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Footsteps at Willowstead

On `2cd16862`, [watch the departure](M3Footfalls.mp4). Compare
[the stale load](M3StaleLoad.jpg) with [the same trip after the fix](M3Footfalls.jpg).
The film uses all 91 frames of the five-second 0.1x recording, spaced
evenly at 1080p from a 1440p run. Both strips crop the doorway at
roughly 26.5, 27.4, 28.5 and 29.6 seconds after playback started.

In the live 1,709-person world resident 437 carried 15 L of water home
on trip 9017546 and left empty on 9017609. A local kernel replay checked
the water separately from carried goods. The rotating load queries used
to leave the last bundle in the resident's hands until partway out.
The observer now queries up to 16 nearby walkers as their short trips
start and checks the resident and endpoint before using the reply.
At 0.1x the actual bundle instance was present on 765/765 observed
arrival frames and 0/88 departure frames. At quarter speed those counts
were 36/36 and 0/284. At 1x they were 73/73 and 0/77 for this pair.
The bundle still represents combined weight. It does not identify the
vessel, show pouring or establish why the next trip began.

Detailed walkers place alternate feet on the displayed path. A turn
rotates the body while the supporting shoe holds its direction.
At quarter speed the old animation showed 20–49 cm of apparent motion
during consecutive low shoe samples across five trips. The earlier
probe could merge two contacts if it missed the swing, so treat that
range as diagnostic. The revised probe separates plant indices and
checks the actual sole against terrain at its own XY. Across 2,877
samples on 24 completed crossings at homes 2103 and 2117, maximum
measured drift within a plant was 0.005 cm. Four swings passed between
samples. The separate 1x recording at 2368 sampled one trip just nine
times and only tests crossings, posture and waking. The 13 covered
walks cleared the lip by at least 5.17 cm. All 15 uncovered walks
stayed within 2.89 cm of upright. Passing pairs retained 72 cm spacing.

This only covers detailed rigs on eligible short household walks.
Motion is compressed at 1x. Shoulders stay stiff, leg joints are
visible, turns can be abrupt and the people still look like articulated
models. The dark early settlement shows broad bare spaces and ranks of
posts. The README river concept has much richer vegetation, occupied
buildings and activity between them. This test does not represent
a finished city.

The RTX 4070 Ti ran the same advancing day-30 view twice at 2560×1440
with 10,024 people, 1,899 buildings, 128 detailed rigs and all 2,390
active routes ready. Times are mean / p99 milliseconds without recording.

| Run | Frame | Game | Render | GPU | Resident MiB |
| --- | --- | --- | --- | --- | --- |
| First | 8.600 / 12.487 | 7.326 / 10.827 | 6.176 / 7.621 | 6.460 / 6.740 | 3,166 |
| Repeat | 8.549 / 11.624 | 7.273 / 10.594 | 6.173 / 7.729 | 6.454 / 6.741 | 3,186 |

The previous eave run used 2,636 MiB. Earlier wake and group runs
used 3,151–3,174 MiB. The cause of that spread is unresolved.
The paused 10,024-person view had 2,693/2,693 routes ready. The
frozen Village probe received 1,454/1,454 nearby load replies.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/stride4-stage.txt" -First 1).Trim()
$check = @{ Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; ValidateBuildingBatches=$true; LiveSnapshot=$true }
$walk = @{ Snapshot="$base/minimum-long485/g0000000001-manual.tcesave"; Zoom=600; RequireFootPlants=$true }
$water = @{ Entrance=2117; ExpectedEave='Open'; RequireDeliveryResident=437 }
./tools/test-unreal.ps1 @check @walk @water -LiveRate 0.1 -RecordFrames -CaptureStart 25
./tools/test-unreal.ps1 @check @walk @water -LiveRate 0.25 -RecordFrames
./tools/test-unreal.ps1 @check @walk @water
./tools/test-unreal.ps1 @check @walk -Entrance 2103 -ExpectedEave Duck -RequirePassing -LiveRate 0.25 -RecordFrames
./tools/test-unreal.ps1 @check @walk -Entrance 2103 -ExpectedEave Duck -RequirePassing
./tools/test-unreal.ps1 @check -Snapshot $walk.Snapshot -Zoom 600 -Entrance 2368 -ThresholdView -RequireRise -ExpectedEave Open -RecordFrames
./tools/test-unreal.ps1 @check -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Grass along worn paths

![Willowstead in early morning light](M3WillowsteadVerge.jpg)

| Before clearance | Same survey after clearance |
|---|---|
| ![A small fir and limb on a pale path](M3WornTreadBefore.jpg) | ![The clear tread and taller individual blades beyond it](M3WornTread.jpg) |

These are matching crops from the frozen seed 2 day 545 noon save.
The intermediate control already had the new ground material and
height falloff. It still used the old grass mesh and admitted stock
samples onto the path. The final view drops eight young stems, three
fallen limbs and ten thatching shoots across the camera window.
All 459 retained samples cleared the tread. At (1088, 4672) the same
save still reported 2,145.406 kg/ha of poles, 1,340.879 of deadwood
and 3,439.280 of thatching material. The kernel owns those quantities.

Along the path the strongest nearby wear sets the reduction in height.
At noon, 31 of 4,338 grass and fern instances had pressure above 0.01.
The check compared all their heights to a direct scan of 581 segments
and the land-use boxes. Maximum scale error rounded to 0.000000.
The 2,048 budget replay at Willowstead kept 402 plants and shortened 11
near paths. The overlapping trail cache windows agreed. The second
seed's pit view checked 8,323 roots, including 49 shortened along paths.
In the separate winter run 1,580 of 3,307 plants were ferns.

The CC0 grass patch now uses 39 tufts with individual blades in place
of broad crossing cards. The mesh dropped from 6,156 to 5,169 triangles.
In the same wide morning view 4,071 plants survived clearance, up from
3,830 out of 19,044 candidates. The seasonal colour now follows their
footprints. At this distance the change is subtle. Compared with the
README concept, the ground still has thin, straight green bands between
plots and large bare patches. Early shadows hide the wall detail.
Neither the grass nor the trail mask changes walking or gathering.

### Timings on the RTX 4070 Ti

Packaged 2560 × 1440 samples, in milliseconds. Wide and close use
the same day 485 save. The original controls ran at `ff6fa45b`.
The short matched runs show similar timings. They do not demonstrate
a speedup.

| View | Frame mean / p99 | GPU mean / p99 | Resident MiB |
|---|---:|---:|---:|
| Original wide, paused | 8.108 / 8.907 | 7.634 / 7.859 | 2,646 |
| Updated wide, paused | 8.086 / 8.756 | 7.615 / 7.800 | 2,653 |
| Updated wide, no exclusion scan | 8.107 / 8.985 | 7.641 / 7.891 | 2,659 |
| Original close, paused | 7.133 / 7.365 | 6.640 / 6.812 | 2,681 |
| Updated close, paused | 7.103 / 7.333 | 6.616 / 6.784 | 2,682 |
| Original wide, advancing | 8.618 / 10.323 | 8.146 / 8.460 | 2,745 |
| Updated wide, advancing | 8.658 / 10.333 | 8.186 / 8.483 | 2,758 |
| Updated day 30, advancing, 10,024 people | 8.739 / 12.560 | 6.440 / 6.760 | 3,159 |
| Updated seed 7, advancing, 528 people with profiler | 6.463 / 7.999 | 5.976 / 6.241 | 2,694 |

A wide rebuild took 10.9 ms with the regular spatial index and
49.8 ms with exhaustive exclusion checks. These are rebuild costs,
separate from steady frames. The 10,024-person world has 1,899 early
sites without finished roofs. Its mean game thread time was 7.420 ms.
Seed 7 had 122 whole round roofs. The frozen check saw 6,946 plants
and 61 affected by wear across 1,326 surveyed segments. The live CSV
averaged 194 draw calls and 0.635 ms in the crowd update. Both
settlements are short samples. A dense finished city remains untested.

### Replay the clearance checks

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/sward4-stage.txt" -First 1).Trim()
$check = @{ PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; TimeoutSeconds=420 }
$noon = @{ Snapshot="$base/seed2-1600-day545-noon/g0000000001-manual.tcesave"; FreezeSnapshot=$true; TrailView=$true; Yaw=90; RequireTrailTaper=$true }
./tools/test-unreal.ps1 @check -Scenario Village @noon -Zoom 600 -RequireTrailStockClearance
./tools/test-unreal.ps1 @check -Scenario Village @noon -Zoom 1450 -ValidateCrowdContact -ValidateTrailCache
$wide = @{ Snapshot="$base/minimum-long485/g0000000001-manual.tcesave"; FocusX=721.28; FocusY=4678.38; Zoom=4200; Yaw=265; ValidateBuildingBatches=$true }
./tools/test-unreal.ps1 @check @wide -Scenario Village -FreezeSnapshot -RequireVerge -RequireTrailTaper -RequireVariedSoil -ExpectedWorkedEarthworks 403
./tools/test-unreal.ps1 @check @wide -Scenario Actions -LiveSnapshot
$roof = @{ Snapshot='C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'; FocusX=7004; FocusY=2850; Zoom=7200; Yaw=196; ValidateBuildingBatches=$true }
./tools/test-unreal.ps1 @check @roof -Scenario Actions -LiveSnapshot -ProfileFrames
./tools/test-unreal.ps1 @check @roof -Scenario Village -FreezeSnapshot -ValidateFoliage -ValidateTrails -ValidateCrowdContact -ExpectedRoundRoofs 122
```

## Turning at the door

[Watch the five-second crossing](M3ShoulderTurn.mp4) at quarter
speed. The recording crops 95 consecutive game frames. The turn is
in the last two seconds.

![Two residents pass outside the thatch](M3ShoulderTurn.jpg)

At home 2103 one resident comes out empty-handed as another returns
with 15 kg. The first turned their head up to 24.06° into the bend.
The second had less shoulder movement while carrying the load.
The two residents passed 72 cm apart at their closest approach,
measured at the hips. Their elbows look close. This test checks
each arm against its own garment and does not establish clearance
between the hands, elbows and carried object.

The detailed walk now uses the forward difference between the two
ankles to bring the opposite shoulder forward. The shoulders rotate
around the bent spine. The head looks up to two steps ahead without
turning back and forth with the shirt. On the 0.1x replay, resident
437 reached ±2° of shoulder rotation with the load shown on all 769
arrival samples. On departure the shoulders reached ±8° and the load
was absent on all 90 samples.

The four foot placement runs at homes 2103 and 2117 captured 21
completed crossings. All 2,006 samples with more than 5 cm of ankle
separation and 0.25 cm of shoulder separation along the path, scaled
to adult height, led with opposite sides. Peak arm attachment error
rounded to 0.000 cm. Maximum measured drift during one planted stance
was 0.007 cm. Three swings fell between samples. The covered walks
cleared the roof by at least 5.17 cm. The separate wake-up recording
at 2368 undersampled one crossing and is excluded from those counts.

These measurements cover short home trips at 1x and below on the
nearest detailed rigs. The longer travel animations, hand shapes,
knees, rigid clothing, faces and sudden transition out of an idle
pose still look artificial. The settlement needs more visible outdoor
work and a greater variety of built forms to approach the README views.

The separate 10,024-person day 30 run at 2560 × 1440 on the RTX
4070 Ti averaged 8.571 ms over 1,168 frames, p99 11.962 ms. Mean
game thread, render thread and GPU times were 7.307, 6.176 and
6.375 ms. Resident memory was 3,161 MiB. This is close to the
previous build's 8.739 ms mean and 12.560 ms p99 in the same early
settlement. Frame recording was off for this comparison.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/balance1-stage.txt" -First 1).Trim()
$check = @{ Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; ValidateBuildingBatches=$true; LiveSnapshot=$true; TimeoutSeconds=420 }
$walk = @{ Snapshot="$base/minimum-long485/g0000000001-manual.tcesave"; Zoom=600; RequireFootPlants=$true }
./tools/test-unreal.ps1 @check @walk -Entrance 2103 -ExpectedEave Duck -RequirePassing -LiveRate 0.25 -RecordFrames
./tools/test-unreal.ps1 @check @walk -Entrance 2117 -ExpectedEave Open -RequireDeliveryResident 437 -LiveRate 0.1 -RecordFrames -CaptureStart 25
./tools/test-unreal.ps1 @check -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Making room at Willowstead

[Watch the pass](M3TunicWalk.mp4) at 0.25x. The five-second crop
shows a resident coming out of home 2103 while a neighbour returns
with 15 kg. Both turn aside and draw in the arm nearest the other.

![The outgoing resident straightens after the pass](M3TunicWalk.jpg)

The earlier hip check gave 72 cm of separation. Projecting the arm
parts into the door frame found **11 cm of overlap between bounds**
on that same pair. This warns of possible contact. It cannot show
whether the triangles touched. The new approach widens according to
body size once outside the opening. The closest hip gap rose to
87.74 cm. Across three passes at 1x and one at 0.25x, the smallest
separating gaps were 9.18 cm between arm bounds and 21.17 cm between
one person's load and the other's arms. Each comparison covers
16 subdivisions of the linearly interpolated bounds between frames.

At home 2117 resident 437 returned carrying 15 kg in all 760 sampled
poses and left empty-handed in all 92. Compare the same part of the
outward stride in two recordings at 0.1x. The thigh used to poke
through the cloth. Two angles on the tunic instance now lift the hem
independently below the belt.

| [Rigid hem](M3TunicBefore.jpg) | [Moving hem](M3TunicAfter.jpg) |
| --- | --- |
| ![Thigh through front of tunic](M3TunicBefore.jpg) | ![Hem over the raised thigh](M3TunicAfter.jpg) |

The first wake-up replay at 2368 logged a 0.001283 rad mismatch on
trip 9018212. Unreal snapped an almost vertical limb straight down.
Fitting that rotation from the downward axis preserved the small
tilt. All door trip tests now reject failed hem checks. In the new
package all 20 completed crossings at the three homes reported
0.000000 rad maximum difference at log precision. The 15 walks with
foot checks had at most 0.007 cm stance drift. Two swings fell
between samples. The 13 covered crossings cleared the roof by
at least 5.17 cm.

These angles check the input to the material. The recording shows
better coverage on these strides, with no guarantee of cloth contact
in a deep crouch. The first turn out of idle is still abrupt. Repeated
round houses, flat green fields at distance and sparse ground activity
remain conspicuous beside the README valley concept.

Packaged Development at 2560 × 1440 on the RTX 4070 Ti, advancing
at 1x without recording. Times are milliseconds. Building counts
include unfinished sites.

| View | People | Buildings | Frames | Mean / p99 | Game / render / GPU means | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Day 30 construction | 10,024 | 1,899 | 1,146 | 8.728 / 12.512 | 7.410 / 6.198 / 6.371 | 3,161 |
| Seed 7 day 1195 with profiler | 528 | 124 | 1,548 | 6.461 / 8.040 | 2.104 / 6.448 / 5.973 | 2,695 |

The previous day 30 view averaged 8.571 ms, p99 11.962 ms. These
short samples cover the visible subset of two worlds. They leave
dense city cost open.

From `C:/TCE`, use the [earlier commands](#turning-at-the-door)
with `hem3-stage.txt` in place of `balance1-stage.txt`. Repeat
the 2103 run without `-LiveRate` or `-RecordFrames` for 1x.
The seed 7 run uses `$roof` and `-ProfileFrames` from
[grass along worn paths](#grass-along-worn-paths) with the same
new package. Use the current harness with the new build because
older packages lack arm and hem telemetry.

## Grain on uneven ground

[Harvest replay](M3HarvestContour.jpg) · Same summer field
[before](M3StandBefore.jpg) and [after](M3StandAfter.jpg).
These are crops of packaged 2560×1440 frames. The harvest uses an
older save with a content mismatch warning. Field 89 was ripe with
work 0.316. The view included 650 standing patches and 650 cut patches
across the fields. Field and snapshot revisions agreed. The person in
view is incidental. The live seed 12 checks reached 4,675 seedling
patches on day 50 and 4,375 headed plus 250 leafy on day 140.
The latter focus had growth 0.983 and was still unripe.

At seed 7, day 1195, field 666 had growth 0.625 at 06:00. Both cameras
covered 19 fields and 10,875 leafy patches. The kit keeps the same 64
sites from first shoots to cut ends. Minimum wrapped site spacing in
the source mesh rose from 5.11 to 8.38 cm. Blender rejected the old
layout on spacing and an intermediate one on ear attachment.
The new export passed both checks.

- At 97,875 positions on the transformed root planes, mean absolute
  separation from the worked soil was 0.2941 cm against 0.9965 cm
  for level patches centred at the same points. Peak error on the
  tilted planes was 13.14 cm.
- At 271,875 positions including intermediate points, the CPU check
  using the eight instance offsets estimated 0.0254 cm mean separation
  and 3.18 cm maximum at full strength, against 0.2559 cm mean on the
  planes alone. This checks the interpolation inputs and maths.
  Actual displacement fades between 35 and 50 m. No GPU vertex readback.
- Broad variation in light is easier to see. On a 640×352 region at
  (884,776) of the wide PNGs, standard deviation of 32 px block means
  rose from 2.54 to 6.43 on an 8-bit grey scale. The strongest repeating
  component at 14–44 px wavelengths remained at the same frequency
  (14,11 cycles across the sample, Hann-window amplitude 0.59 before
  and 0.60 after). Diagonal marks, straight plot boundaries and sparse
  margins still stand out against the README valley concept.

| RTX 4070 Ti, single runs | Frame mean / p99 ms | GPU mean ms | Game mean ms | Resident MiB |
|---|---:|---:|---:|---:|
| Frozen field, zoom 900, before | 6.504 / 6.826 | 5.984 | — | — |
| Frozen field, zoom 900, after | 6.570 / 6.827 | 6.053 | — | — |
| Frozen field, zoom 5300, before | 5.869 / 6.625 | 5.365 | — | — |
| Frozen field, zoom 5300, after | 5.899 / 6.516 | 5.410 | — | — |
| Advancing seed 7, 528 people, 124 buildings | 6.485 / 8.053 | 5.993 | 2.134 | 2700 |
| Advancing seed 2, 10,024 people, 1,899 buildings | 8.737 / 12.391 | 6.381 | 7.459 | 3162 |

**Lighting investigation.** Six additional frozen zoom 5300 runs used
the same camera, field revision and luma sample. Measure the amplitude
at the original frequency even if a different one becomes stronger.
All overrides below were local to a single process.

| Trial | Amplitude | Mean GPU ms |
|---|---:|---:|
| Standard settings | 0.595 | 5.410 |
| `r.Nanite.MaxPixelsPerEdge 0.5` | 0.499 | 5.781 |
| `r.Nanite.MaxPixelsPerEdge 2` | 0.645 | 5.289 |
| `ShowFlag.Lighting 0` | 0.056 | 3.634 |
| `ShowFlag.DirectLighting 0` | 0.015 | 5.162 |
| `r.Lumen.DiffuseIndirect.Allow 0` | 0.720 | 4.642 |
| `ShowFlag.DynamicShadows 0` | 0.590 | 5.098 |
| Trial material, standard settings | 0.594 | 5.365 |

Direct light reveals the marks even without dynamic shadows. The
lighting overrides change exposure and contrast, so use them only
to isolate the effect. A separate test package blended two-sided
blade normals toward vertical by up to 80% from 18 to 55 m.
Both cameras passed the stage and contact checks but the marks
persisted. Set that experiment aside and retained the original
settings and material. Next isolate the light response of exposed
soil between clumps before changing the geometry again.

The larger settlement is only 30 days old and has many open frames.
The small timing differences between field builds need repeated runs
before drawing performance conclusions.

From C:/TCE with the local saves and staged package:

```powershell
$logs = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$logs/soil4-stage.txt" -First 1).Trim()
$check = @{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true}
$crop = @{Scenario='Crops'; ValidateFoliage=$true}
$leaf = 'C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'
$cut = 'C:/TCE/recordings/m2-checks/c7dd084accb240418d49fe3fece2721e/worlds/living-valley-383c44b3/g0000000003-manual.tcesave'
foreach ($zoom in 900,5300) {
    ./tools/test-unreal.ps1 @check @crop -Snapshot $leaf -FreezeSnapshot -ExpectedCropStage leafy -Zoom $zoom
}
./tools/test-unreal.ps1 @check @crop -Snapshot $cut -FreezeSnapshot -ExpectedCropStage stubble -Zoom 1400
./tools/test-unreal.ps1 @check @crop -CropDays 50 -ExpectedCropStage seedlings -Zoom 900
./tools/test-unreal.ps1 @check @crop -CropDays 140 -ExpectedCropStage headed -Zoom 900
$live = @{Scenario='Actions'; LiveSnapshot=$true; ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 @check @live -Snapshot $leaf -FocusX 7004 -FocusY 2850 -Zoom 7200 -Yaw 196 -ProfileFrames
./tools/test-unreal.ps1 @check @live -Snapshot "$logs/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Light on standing grain

[Summer heads](M3SummerHeads.jpg) · Dawn field
[before](M3StandAfter.jpg) and [after](M3StandLight.jpg).

Hiding all instanced meshes in the old field 666 view left the diagonal
marks visible on the ground. The material had changed colour to represent
a distant crop while retaining the normal and roughness of exposed soil.
Standing cover now blends all three. Fine relief fades with pixel size.
Growth and water supply determine cover, and the cut follows the saved work.

The same 640×352 region of the raw 1440p image gave these 8-bit luma
measurements. Stripe RMS integrates the 3×3 neighbourhood around the old
(14,11) peak. Fine RMS covers wavelengths of 3–12 pixels. Broad contrast
is the standard deviation of 32 px block means.

| Field 666 at 06:00 | Mean | Stripe RMS | Fine RMS | Broad contrast |
|---|---:|---:|---:|---:|
| Earlier material | 60.45 | 0.8315 | 2.851 | 6.43 |
| First soil change, too smooth | 57.83 | 0.0951 | 1.396 | 6.40 |
| Filtered leaf detail | 57.77 | 0.1741 | 1.941 | 6.45 |
| Second run | 57.76 | 0.1717 | 1.937 | 6.44 |

Stripe RMS fell about 79% in both runs. Some fine contrast is lost.
The measurement only covers the original pattern at this camera.
Straight margins, sparse ground between homes and similar roof silhouettes
still stand out compared with the README valley. Reuse the crop commands
[above](#grain-on-uneven-ground) with `soil10-stage.txt`. For this PC's
stored evidence run from C:/TCE with ffmpeg on PATH and NumPy installed:

```powershell
$evidence = 'D:/TCE-build-staging/evidence'
$before = "$evidence/4345ae6390c54987bfd38c5f9a8cea4d"
python tools/check-field-lighting.py $before "$evidence/a7be5123c12b4c1586c318576e1f8264"
python tools/check-field-lighting.py $before "$evidence/d0d2ded3f5894d0a8bf41defc3799450"
```

The check rejected the earlier normal trial, the overly smooth first
pass, a close camera and the hidden-mesh diagnostic. Two live seed 12
worlds showed 4,008 seedling patches at day 50 and 3,900 headed patches
at day 140. Growth 0.983 was still short of ripe. The saved harvest
again had 650 headed and 650 cut patches in view.

| RTX 4070 Ti at 1440p | Mean / p99 frame ms | Mean GPU ms | Resident MiB |
|---|---:|---:|---:|
| Field zoom 900 | 6.607 / 6.941 | 6.087 | — |
| Field zoom 5300 | 5.892 / 6.450 | 5.403 | — |
| Same wide view again | 5.901 / 6.759 | 5.413 | — |
| Live 528 people, 124 buildings | 6.472 / 7.873 | 5.985 | 2702 |
| Live 10,024 people, 1,899 buildings | 8.730 / 12.296 | 6.444 | 3185 |

The 528-person profile averaged 198 draw calls. The larger case is
early construction. Neither view establishes mature city performance.

## Grass beside the village path

A 528-person village at six in the morning. The same 6,946 accepted
grass roots drive both views. As individual blades fade with distance,
the new ground material carries their shape into the light. It reads
the existing patch mask and season. No extra meshes or simulated plants.

[Before](M3GrassLightBefore.jpg) · [After](M3GrassLightAfter.jpg) ·
[Willowstead, 1,709 people](M3WillowsteadGrass.jpg)

The difference is clearest below the path. In the raw 2560×1440 frames,
the 700×300 patch at (185,1025) went from 52.93 to 55.60 mean grey and
1.65 to 4.08 RMS detail (FFmpeg gray, subtract mean, Hann window, integrate
FFT power at wavelengths 3–15 px, normalize by window energy and pixel count).
Between the distant houses the same measure barely moved, 3.47 to 3.48.
The close view still relies on blades. The path bends sharply, the plot
edges look bare and the roofs still repeat more than in the concept art.

Frozen replays on the 4070 Ti. Each cell gives mean frame / p99 frame /
mean GPU time in ms. These are single pairs and small timing differences
may be noise. All checked exclusions matched in both builds.

| Replay | Previous | With grass relief | Mask hits | Exclusions |
| --- | --- | --- | ---: | ---: |
| Seed 7, 124 buildings | 6.117 / 6.691 / 5.630 | 6.134 / 6.886 / 5.647 | 6,946 | 13,315 |
| Seed 2, 381 buildings | 8.102 / 8.959 / 7.629 | 8.158 / 8.957 / 7.684 | 4,071 | 15,067 |
| Seed 2, close margin | 7.112 / 7.378 / 6.624 | 7.156 / 7.455 / 6.669 | 4,334 | 12,957 |

Replay the pair from the repository root with the local saves and stages.
Use the earlier grain stage for the baseline. Compare the raw Village
PNGs at the same resolution. The gallery shows native crops.

```powershell
$stage = 'D:/TCE-build-staging/58482250e8304099a842a037905c1061'
$common = @{ PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Village'; Require1440p=$true; FreezeSnapshot=$true
    ValidateBuildingBatches=$true; ValidateTrails=$true }
$town = 'recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'
& ./tools/test-unreal.ps1 @common -Snapshot (Resolve-Path $town) -FocusX 7004 -FocusY 2850 -Zoom 7200 -Yaw 196 -ValidateFoliage -ValidateCrowdContact -ExpectedRoundRoofs 122
$yard = @{ Snapshot=(Resolve-Path 'recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave').Path
    RequireCoverMargin=$true; ValidateEarthworks=$true; ExpectedWorkedEarthworks=403; RequireVariedSoil=$true }
& ./tools/test-unreal.ps1 @common @yard -FocusX 721.28 -FocusY 4678.38 -Zoom 4200 -Yaw 265 -RequireVerge -RequireTrailTaper
& ./tools/test-unreal.ps1 @common @yard -FocusX 796 -FocusY 4720 -Zoom 1150 -Yaw 335
```

Six additional packaged checks passed. Disabling the cover mask left
6,946 roots and zero mask hits. Winter reached full dormancy with 2,780
roots and 1,159 understory instances. The leafy field still passed the
lighting check (stripe RMS 0.1737). Smoke verified collision and save/load.
Two live 1440p Actions runs measured the following.

| People | Buildings | Frames | Mean / p99 frame ms | Mean GPU ms | Resident MiB |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 528 | 124 | 1,549 | 6.460 / 8.212 | 5.972 | 2,704 |
| 10,024 | 1,899 | 1,140 | 8.778 / 13.078 | 6.439 | 3,167 |

The first averaged 198 draw calls. The second looks across unfinished
post frames on day 30. It leaves mature city performance untested.

## Stepping into a turn

[Watch the five-second passage](M3TurnAtHome.mp4) at home 2103 in
Willowstead. The camera faces the door in a live 1,709-person valley.
Resident 1365 turns 71.94° with a 15 kg load while 1363 turns 108.46°
inside and ducks under a low eave on the way out. The next trip takes
1365 back outside empty-handed. The kernel supplied the trips, endpoints
and loads. Unreal supplied the intermediate poses.

![Four successive stages of the turn](M3TurnAtHome.jpg)

The four native crops are frames 3, 8, 13 and 18 of the recording at
0.125×. The clip contains all 91 captures from the same run, cropped
to 1220×890 and encoded at the average capture rate. In the earlier
0.25× [pass](M3TunicWalk.mp4), both shoes could change direction in
one frame. Now one foot steps while the other supports the body.
Rigs near the camera also supply the previous pose for temporal
rendering. Edges around the face look cleaner in motion, though the
silhouette still shimmers. The grip changes abruptly when the load
arrives, the tunic can clip and the faces and hands look carved.
At village scale, similar roofs, empty yards and sharp paths still
stand out beside the README valley.

### What the replays checked

* The first motion-history trial lost the previous pose on trip
  9017597 at 1× and 0.25×. Matching by resident ID through
  slot and count changes fixed this in the replays. The probe reads
  the previous face transform back from Unreal and compares it with
  the preceding sample. It does not test every material or pixel.
* The profiled 1× replay caught 88.96° of a 108.46° turn before travel.
  Sample the full bearing at the origin before proceeding. On the new
  build all 30 completed crossings across five runs matched the intended
  sweep to the log's 0.01° precision and ended within 0.001 cm of the
  kernel endpoint. These include repeat trips across runs.
* At 2103 the two 1× runs measured 17–23 turn poses, at most 0.076 cm
  planted drift and 1,571 matching previous transforms. All six passes
  had 87.74 cm closest hip separation and at least 9.22 cm between
  swept arm bounds. The smallest measured roof gap was 5.17 cm.
  Bounds are a proxy for contact. Five swings fell between samples.
* A 0.25× capture on the preceding package failed the two-sample roof
  check with one sample. Repeating it passed. The slower final capture
  took four samples at the rim on each leg of the pass. At open home
  2117 resident 437 returned loaded in 764 of 764 poses and departed
  unloaded in 85 of 85. At 2368 two turns in the 1× wake-up recording
  had only three samples each, leaving steps as large as 96.71°.
  Use slower playback for close inspection.
* An isolated MSVC arithmetic check exercised the header's turn and
  travel timing with simple math shims over 28,320 schedules, varying
  direction, angle, duration, sampling rate and a 0–60 ms delay.
  Both partners reached the final stance, advanced monotonically and
  arrived on time in these cases. Long stalls can still skip poses.

### Replaying the passage

Run from `C:/TCE` with the local stage and save. To capture the
first pair use the second command. The first runs at normal speed.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/turn4-stage.txt" -First 1).Trim()
$check = @{ Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
    Require1440p=$true; ValidateBuildingBatches=$true; LiveSnapshot=$true; TimeoutSeconds=420 }
$door = @{ Snapshot="$base/minimum-long485/g0000000001-manual.tcesave"; Zoom=600 }
$pair = @{ Entrance=2103; ExpectedEave='Duck'; RequirePassing=$true; RequireTurn=$true }
./tools/test-unreal.ps1 @check @door @pair -ProfileFrames
./tools/test-unreal.ps1 @check @door @pair -LiveRate 0.125 -RecordFrames -CaptureStart 15
./tools/test-unreal.ps1 @check @door -Entrance 2117 -ExpectedEave Open -RequireTurn -RequireDeliveryResident 437 -LiveRate 0.1 -RecordFrames -CaptureStart 25
./tools/test-unreal.ps1 @check @door -Entrance 2368 -ThresholdView -RequireRise -ExpectedEave Open -RecordFrames
```

The stricter 0.02° completion check was run on the four retained
turn logs and rejected the earlier partial sweep. The wake-up check
runs separately because it samples too slowly during recording.

### Settlement views during the turn checks

Win64 Development, RTX 4070 Ti at 2560×1440. One window per row.
Timing columns are milliseconds. Resident memory is in MiB.

| People | Day | Buildings | Profile | Frames | Mean | p99 | Mean GPU | Resident |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|
| 528 | 1195 | 124 | on | 1539 | 6.501 | 8.078 | 6.014 | 2700 |
| 1709 | 485 | 381 | on | 1580 | 6.334 | 7.873 | 5.803 | 2742 |
| 1709 | 485 | 381 | off | 1610 | 6.218 | 7.464 | 5.710 | 2745 |
| 10024 | 30 | 1899 | off | 1137 | 8.799 | 12.707 | 6.452 | 3204 |

The first two views averaged 198 and 234 draw calls. Crowd work
on the game thread averaged 0.675 and 1.399 ms. The largest view
is early construction. Game thread time there averaged 7.507 ms.
The grass build averaged 6.460 and 8.778 ms at 528 and 10,024.
Single windows and variable startup memory limit comparisons.
A mature city and sustained memory use still need measuring.

The camera crossed three detail thresholds. In a separate paused
check 1,500 residents were placed, 734 sleeping. Eight were at the
entrance, five asleep. The probe counted 251 pose builds, 2,460
reuses and 24 collision traces with 0.000 cm reported mesh error.
The 32-person smoke run passed collision and save/load.

## Thatching a workshop

![Four 06:00 roof stages at workshop 76](M3FoldingRidge.jpg)

Read across each row. The builder visible in the third view is working
at the open end of the roof. Even with nearly three quarters laid, only
half the ridge is covered. The straw on the far slope of the second bay
still has no partner on the near slope.

| Workshop 76 | Roof labour | Covered area | Folded length |
|---|---:|---:|---:|
| First strip | 6.38% | 4.16 m² | 0 |
| Returning slope | 36.32% | 23.71 m² | 1.63 m |
| Next bay | 74.75% | 48.79 m² | 3.61 m |
| Finishing | 100% | 65.27 m² | 7.22 m |

The first save is from the earlier seed 3 run. The other three follow
the [verified workshop](#covering-a-workshop). The starting household
had framing knowledge, an existing firm, timber and recorded crowding.
It chose the replacement. Unreal interprets the kernel's stage labour
in panel order. The precise placement of each fold is a visual estimate.
These views are native crops from the same camera, not one recording.

A separate 45× run advanced the first fold through 163.366, 200.269,
237.172 and 279.456 cm without reloading. The area advanced from 23.71
to 28.95 m². The length check rejected a stationary replay. The 528-person
seed 7 run also showed a 27.225 cm fold on building 2299 at 51.05% roof
labour. It had a different span and a single pair of covering panels.

| Previous gable edge | Fitted ridge and mapped returns |
|---|---|
| ![Exposed cut faces and streaks](M3ThatchEdgeBefore.jpg) | ![Continuous straw over the ridge](M3ThatchEdge.jpg) |

The first pass produced strong dark stripes at dawn. Lowering the waves
and smoothing the bundle reduced them. Straw now follows the returns.
The broad faces mix translations of the existing CC0 scan. Some rows
still repeat. A small image correlation check on one slope gave mixed
results, so there is no claim of less repetition across all views. Bare
yards, straight roof edges and uniform wall surfaces still stand out
against the README valley.

### Replay the roof

From `C:/TCE` with local saves and the staged development build, use

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/ridge3-stage.txt" -First 1).Trim()
$run = @{ PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; TimeoutSeconds=420 }
$camera = @{ Scenario='Actions'; FocusX=604.27; FocusY=2166.15; Require1440p=$true
    RequireMapCoverage=$true; CheckThatchBuilding=76 }
$house = 'C:/TCE/recordings/m3-bay-surfaces'
$save = 'g0000000001-manual.tcesave'
$mid = "$house/verified/roof-underway/$save"
$still = @{ FreezeSnapshot=$true; Yaw=106; Zoom=1220 }
./tools/test-unreal.ps1 @run @camera @still -Snapshot "$house/roof-underway/$save" -RequirePartialRoof 76 -ExpectedFolds 0
./tools/test-unreal.ps1 @run @camera @still -Snapshot $mid -RequirePartialRoof 76 -ExpectedFolds 1
./tools/test-unreal.ps1 @run @camera @still -Snapshot "$base/roofbay-life/day4/$save" -RequirePartialRoof 76 -ExpectedFolds 1
./tools/test-unreal.ps1 @run @camera @still -Snapshot "$base/roofbay-life/day10/$save" -ExpectedFolds 2
./tools/test-unreal.ps1 @run @camera -Snapshot $mid -LiveSnapshot -LiveRate 45 -Yaw 196 -Zoom 1250 -RequirePartialRoof 76 -RequireRoofAdvance -ExpectedFolds 1 -RequireFoldAdvance
./tools/test-unreal.ps1 @run -Scenario M3 -ValidateBuildingBatches
./tools/test-unreal.ps1 @run -Scenario Smoke
```

The separate six-design fixture hid eight folds for inspection, removed
all eight after covering failure and restored their transforms exactly
on repair. Ten bay texture joins passed before and after. Terrain fill
and restoration, roof weather on five pools, collision and save/load
passed. Blender checked the FBX surfaces with 11,970 seam rays and
3,007 panel rays.

### Frame costs

Win64 Development on the RTX 4070 Ti at 2560×1440. Frame and GPU times
are in milliseconds. Each row is a single measurement window.

| View | Frames | Mean | p99 | Mean GPU |
|---|---:|---:|---:|---:|
| Workshop before, zoom 910 | 1638 | 6.109 | 8.595 | 5.625 |
| Workshop after, zoom 910 | 1649 | 6.068 | 7.362 | 5.564 |
| Live workshop, 45× | 1614 | 6.201 | 7.490 | 5.695 |
| 528 people, 124 buildings, profiled | 1535 | 6.518 | 8.075 | 6.026 |
| 1,709 people, 381 buildings before, profiled | 1170 | 8.549 | 10.323 | 8.083 |
| Same overview after, profiled | 1170 | 8.559 | 10.385 | 8.091 |
| Repeat after, profiled | 1169 | 8.557 | 10.181 | 8.091 |

The first and last overview runs used the new build with the previous
build between them. The day 485 view uses yaw 196 and zoom 7200. It
showed 26,459 building instances and no pitched folds. It tests the
cost of the shared material on a valley of round roofs. The 528-person
view added one folded instance for 7,058 total. Neither is a city of
frame buildings. Resident memory was 2,714 MiB in the smaller valley
and 2,768–2,770 MiB in the larger valley on the new package.

## Coating a workshop window

![Wattle, coating and a closed gable](M3CoatingWindow.jpg)

[Watch the five-second capture](M3CoatingWindow.mp4). The first two
pictures come from frames 0 and 34. The third is a later saved stage.
The clip plays all 99 recorded frames evenly over five seconds. It
covers minutes 183432–183511 of the workshop run at 10×. The platform
moves to the active face. This shows the work reflected in the building.
It does not demonstrate a worker spreading earth with their hands.

As in [the thatching run](#thatching-a-workshop), the starting
conditions include a small workshop, recorded crowding, framing knowledge
and supplies. The household selected the replacement. Its five openings
are part of the saved design. Unreal divides the completed wall area
around each opening, then draws the flat strips and rounded edges.
It keeps the backing until that panel is enclosed. The precise order
of strokes is a rendering estimate. The kernel owns stage labor,
dimensions, condition, resources and the choice of design.

| Earlier | Fitted earth and continuous straw |
|---|---|
| ![Seams across the gable and under the sill](M3WindowBefore.jpg) | ![Earth turned into the opening](M3WindowReturn.jpg) |
| ![Dark lines between courses](M3StrawBefore.jpg) | ![Single mat with fine channels](M3StrawMat.jpg) |

The former wall had bevels on internal edges. Matching the separately
rounded panel and gable also removed a residual hairline in this view.
The roof comparison uses the opposite side. The new mat preserves the
ridge envelope with no cut faces inside the slope. The broad banding,
dark opening and bare yard still stand out against the README valley.
The clip precedes the final change to fine straw shading. The workshop
roof is still unbuilt in the clip.

A separate live 45× check saw seven wall updates during measurement.
Finished coats around windows increased from one to three. Replaying
the check against a stationary partial wall log failed as intended.
The finished view showed five openings, twenty turned edges, four
seated gables across the scene and 584 building instances, up from
544. The opening area error rounded to 0.00000 cm². The check uses
the projected area of each piece and allows less than 0.1 cm² error.
A separate six-design test counted 15 windows and 60 edges, checked
the ground edit and restored all sixteen roof panels after damage.
The live ridge grew from 163.366 to 279.456 cm. Neither diagnostic
establishes unaided adoption of framing in a large population.

### Replay the wall

Use the retained local saves from `C:/TCE`. For the source of the
seven-day save see the [earlier wattle checks](#woven-walls-and-earthen-coats). The exposed and finished saves
are separate stages. `-RequireWindowAdvance` is for a live interval
with several panels under construction.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$stage = (Get-Content "$base/skin2-stage.txt" -First 1).Trim()
$run = @{ PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; TimeoutSeconds=420 }
$camera = @{ Scenario='Actions'; FocusX=604.27; FocusY=2166.15; Require1440p=$true
    RequireMapCoverage=$true; ValidateBuildingBatches=$true }
$save = 'g0000000001-manual.tcesave'
$coat = "$base/wattle-7/$save"
$done = "$base/roofbay-life/day10/$save"
./tools/test-unreal.ps1 @run @camera -Snapshot $coat -FreezeSnapshot -Yaw 145 -Zoom 650 -ExpectedWattle Coating -RequireGrowingWindow -ExpectedCoatedWindows 1
./tools/test-unreal.ps1 @run @camera -Snapshot $coat -FreezeSnapshot -Yaw 235 -Zoom 600 -WatchBuilder Active -ValidateCutaway -RequireInteriorFloor -ExpectedAction building -RequireGrowingWindow
./tools/test-unreal.ps1 @run @camera -Snapshot $coat -LiveSnapshot -LiveRate 10 -Yaw 145 -Zoom 650 -RecordFrames -CaptureStart 12 -RequireGrowingWindow
./tools/test-unreal.ps1 @run @camera -Snapshot $coat -LiveSnapshot -LiveRate 45 -Yaw 145 -Zoom 650 -RequireWindowAdvance
./tools/test-unreal.ps1 @run @camera -Snapshot $done -FreezeSnapshot -Yaw 145 -Zoom 650 -ExpectedCoatedWindows 5
./tools/test-unreal.ps1 @run @camera -Snapshot $done -FreezeSnapshot -Yaw 334 -Zoom 740 -ExpectedCoatedWindows 5
./tools/test-unreal.ps1 @run -Scenario M3 -ValidateBuildingBatches -ExpectedCoatedWindows 15
./tools/test-unreal.ps1 @run -Scenario Smoke
```

### Wall and mat performance

Win64 Development, RTX 4070 Ti, 2560×1440. Each row covers one run.
Times are in milliseconds. Some captures overlapped the Rust tests.
The memory observations vary with other activity on the PC.

| Scene | Frames | Mean | p99 | GPU mean | Resident MiB |
|---|---:|---:|---:|---:|---:|
| Workshop before wall work | 1669 | 5.994 | 7.279 | 5.507 | 2517 |
| Workshop after | 1686 | 5.934 | 6.895 | 5.455 | 1946 |
| Reverse before roof work | 1660 | 6.029 | 7.429 | 5.487 | 2541 |
| Reverse after | 1673 | 5.983 | 6.818 | 5.474 | 1988 |
| Live wall at 45× | 1606 | 6.230 | 7.414 | 5.661 | 2070 |
| Seed 7, 528 people and 124 buildings | 1526 | 6.557 | 8.756 | 6.003 | 2180 |
| 1709 people and 381 buildings | 1177 | 8.507 | 10.175 | 8.045 | 2252 |

The two moving valley views had 7,058 and 26,459 building instances
and averaged 2.307 and 2.872 ms on the game thread. Neither valley
had coated windows. The larger scene was dominated by round roofs.
No speedup or dense framed city budget is established. To repeat
them with the variables above, use

```powershell
$view = @{ Scenario='Actions'; LiveSnapshot=$true; Require1440p=$true; ProfileFrames=$true
    ValidateBuildingBatches=$true; Zoom=7200; Yaw=196 }
./tools/test-unreal.ps1 @run @view -Snapshot "C:/TCE/recordings/m3-architecture-lived/seed7-day1195/$save" -FocusX 7004 -FocusY 2850 -ExpectedCoatedWindows 0
./tools/test-unreal.ps1 @run @view -Snapshot "$base/minimum-long485/$save"
```

## Smoothing earth beside a window

![Brisa at the installed edge of a workshop wall](M3WallStroke.jpg)

[Watch the five-second stroke](M3WallStroke.mp4). The crop plays all
102 recorded frames evenly at 0.25× simulation speed, covering kernel
minutes 184982–184983. This checks hand movement. The [longer interval
at higher speed](#coating-a-workshop-window) shows the building changing.

The test starts with a working firm, crowding, spare timber and framing
knowledge. The household selects a replacement. The optional recorder
now samples occupied wall work hourly, once per five percentage points
of labor, checking the worker's actual position against the building.
Seed 3 produced 15 samples, including the initial `wall-work`. The
simulation determines the site, activity, design and paid wall labor.
Unreal calculates where to stand inside the frame. One adult works
the widest qualifying flat at the current edge. Others can brace at
posts. There is no hand-level labor credit or simulated path to the
strip. Low panels, narrow strips and curved walls need more work.

On workshop 74 at 85%, Brisa (3) used to brace against post 131329.
Now she bends toward a 120.47 cm coat beside the window on part
132098. Her left palm stays on the surface. The right slides up and
lifts away on return. Resident 4 still works on a separate post.
The live 1× replay measured 2,291 poses, a 20 cm pass, 403 release
samples and a maximum 3.618 cm step. The probe measures uploaded hands,
arms, legs, feet and tunic bend against the wall strip. It checks the
contact geometry, not individual finger or cloth collisions. The first
close-up showed the knee through the tunic. Driving both sides of the
hem with the actual thigh angles removed the visible break here.

In this earlier build the 70% snapshot failed a deliberate wall
requirement. The active coat was only 50.81 cm high. Use the
[new kneeling check](#kneeling-at-a-low-wall) on current builds. The old `wattle-7` task targeting 76
predates the nearby-site routing change in `39b79673`. It still
reports a builder 9.997 m from the site. Unreal leaves her at the
reported position with no post or wall contact.

```powershell
# Generate snapshots as in the earlier workshop test with this output folder.
$root = 'C:/TCE/recordings/m3-large-settlement/press-builder'
$env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE = $root
Push-Location kernel
try {
  cargo test --locked --profile simcheck -p civ-sim --test homes a_crowded_workshop_begins -- --nocapture
} finally {
  Pop-Location
  Remove-Item Env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE
}
$run = @{
  Scenario = 'Actions'
  Require1440p = $true
  ExpectedAction = 'building'
  WatchBuilder = 'Active'
  BuilderRadiusM = 0.1
}
$b = Get-Content "$root/wall-85.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -FocusX $b.focus_x -FocusY $b.focus_y -LiveSnapshot -RequireWallContact $b.building -RequireWallStroke
# Add -RecordFrames -LiveRate 0.25 for the clip. Recheck the early post fallback.
$b = Get-Content "$root/wall-work.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -FocusX $b.focus_x -FocusY $b.focus_y -FreezeSnapshot -ExpectedBuilderSite $b.building -ValidateBuildingBatches -Yaw 196 -Zoom 600
```

| Live Win64 Development at 1440p on RTX 4070 Ti | Frame mean / p99 ms | GPU mean ms | Resident MiB |
|---|---:|---:|---:|
| Workshop at 1×, 40 people and 9 buildings | 6.459 / 8.241 | 5.887 | 1,994 |
| Moving valley, 1,709 people and 381 buildings | 8.493 / 10.193 | 8.025 | 2,240 |

Single runs without recording, with other tests running on the PC.
The valley had 26,459 building instances and no coated windows. It
does not establish the cost of many simultaneous wall workers.
Compared with the concept scene, the work is easier to read but the
clothing, faces, grass floor and clean straight wall edges still look
artificial.

## Two seasons on the river

![Day 60 on the left and day 120 on the right](M3MixedHomes.jpg)

The same camera looks over seed 3 on days 60 and 120. Compare
[the snowy first frames on day 15](M3MixedHomesSnow.jpg) and
[day 240 in autumn](M3MixedHomesAutumn.jpg). In that last view,
[building 348](M3MixedGranary.jpg) is a finished raised granary.
Household 214 was outside the group given the initial lesson.

The opt-in example starts 125 people in a 512-cell-wide valley.
In household ID order it takes every other household with an adult,
introduces jointed framing to one adult and adds 7,000 kg of grain
to the household's stores. This deliberately creates strong storage
demand. It gives no construction materials and places no buildings.
There are no further interventions. Each snapshot is loaded and saved
again. The run checks each section's identity, version, raw size and
digest, then continues from the loaded state. All eight round trips
passed. The earlier seed 3 crew example still found builders 15 and
17 at building 60 at minute 114660.

- **River, seed 3.** Fourteen households received the lesson. By day
  60 there were 14 longhouses and 13 huts. Five longhouses were in
  wall work and three in roof work. Three of 49 window coats were
  partial. On day 120 all 108 window coats were in place and two
  longhouses provided shelter. On day 240 all fourteen longhouses
  provided shelter, but none had finished. Together the households
  were 17,528.74 kg short of timber for finishing.
- **Woodland, seed 7.** [Days 60 and 240](M3WoodlandHomes.jpg).
  Twelve households received the lesson. At day 240 all twelve
  longhouses were still in the roof stage, with 94.7–98.4% of the
  roof work paid and a combined shortage of 1,031.21 kg of thatch.
  Two sites could start a session, three had too little work available
  for one and seven had no workable hours. The probe for building 177
  measured 76.38 of 78.58 m² laid. Check both slopes before inferring
  completion from the camera. These are current shortages. The two
  runs do not isolate the effect of geography or natural discovery.

| Seed / day | Residents | Buildings | Instances | Mean / p99 ms | GPU mean ms | Resident MiB |
|---|---:|---:|---:|---:|---:|---:|
| 3 / 15 | 125 | 27 | 281 | 6.090 / 7.617 | 5.600 | 2,560 |
| 3 / 60 | 128 | 27 | 2,091 | 6.992 / 9.026 | 6.388 | 2,581 |
| 3 / 120 | 131 | 27 | 3,366 | 6.690 / 8.594 | 6.216 | 2,589 |
| 3 / 240 | 133 | 30 | 3,263 | 6.512 / 8.203 | 6.040 | 2,601 |
| 7 / 60 | 127 | 25 | 2,310 | 10.005 / 11.823 | 9.506 | 2,662 |
| 7 / 120 | 129 | 25 | 2,958 | 9.350 / 11.149 | 8.869 | 2,636 |
| 7 / 240 | 130 | 27 | 3,303 | 9.525 / 11.366 | 9.030 | 2,675 |

Single live 1× Win64 Development replays on the RTX 4070 Ti, 2560×1440
with profiling and batch checks. Other tests overlapped. The woodland
views had over 6,000 trees versus fewer than 1,000 on the river.
The camera, weather and other costs also differ. The woodland comes
closer to the concept's varied cover. The river edge is angular, snow
washes out most surface detail and bare uniform ground dominates
between buildings. The comparisons cover villages, not cities.

### Reproduce the settlement views

```powershell
# From C:/TCE. Choose a fresh folder for a new run.
$seed = 3
$root = "C:/TCE/recordings/m3-large-settlement/homes-$seed"
Push-Location kernel
try {
  cargo run --locked --profile simcheck -p civ-sim --example m3_actions_world -- $root $seed --mixed-homes
  $last = Get-Content "$root/day240.json" -Raw | ConvertFrom-Json
  cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --load $last.save --days 0 --architecture
} finally { Pop-Location }
$view = @{
  Scenario = 'Actions'
  LiveSnapshot = $true
  ValidateBuildingBatches = $true
  Require1440p = $true
  ProfileFrames = $true
  FocusX = 580
  FocusY = 2194
  Yaw = 205
  Zoom = 3800
}
if ($seed -eq 7) {
  $view.FocusX = 817
  $view.FocusY = 1940
  $view.Yaw = 245
  $view.Zoom = 4300
}
foreach ($day in 60,120,240) {
  $m = Get-Content "$root/day$day.json" -Raw | ConvertFrom-Json
  ./tools/test-unreal.ps1 @view -Snapshot $m.save
}
```

For the recorded seed 3 add `-RequireGrowingWindow` on day 60
or `-ExpectedCoatedWindows 108` on day 120. For seed 7 on day 240
use focus 836.83, 1963.40 with yaw 228, zoom 1360 and
`-RequirePartialRoof 177`. Reverse yaw to 48 and zoom to 1050
to inspect the shaded slope. It is too dark in the rain to judge
the final strip reliably from the picture alone.

## Snow across worked ground

![Same March scene with the earlier and new materials](M3SnowBeforeAfter.jpg)

The camera faces the same 27 building sites in the seed 3 mixed
settlement. The kernel reports a zero-metre snow line and 11.285 mm of
water in the valley snow. The material on the right preserves more of
the ground beneath shallow cover. Roughness and relief change at the
surveyed river margin and on worn or disturbed ground. There are no
reported trails in this March view. The [December woodland](M3SnowWoodland.jpg)
has 32.889 mm of water in the valley snow, 41 fields and 88 visible
trail segments in the local mask. This is a surface treatment. There
are no individual tracks or local measurements of drift depth.

The 1440p raw March image has an open patch above the bank at
(780,920)–(1220,1100). Mean luminance moved from 202.5 to 189.7 on an
8-bit scale. RMS differences across 12 horizontal pixels went from
0.67 to 4.04. The day 120 control had no snow and a mean absolute
change of 0.40 across the world crop. These are live runs, so motion
and temporal rendering can differ. The comparison checks contrast
and exposure. It cannot establish photographic realism. The broad
repeated patches and angular river still stand out in the wide view.

| Packaged view | People | Field triangles | Mean / p99 ms | GPU mean ms | Resident MiB |
|---|---:|---:|---:|---:|---:|
| River day 15 close, before | 125 | 564 | 6.002 / 7.469 | 5.479 | 2,582 |
| River day 15 close | 125 | 564 | 6.142 / 8.101 | 5.528 | 2,559 |
| River day 15 wide | 125 | 627 | 6.332 / 8.692 | 5.608 | 2,576 |
| River day 120 | 131 | 1,057 | 6.680 / 8.549 | 6.204 | 2,600 |
| Woodland day 240 | 130 | 2,330 | 9.583 / 11.682 | 9.089 | 2,607 |
| Winter seed 7 | 35 | 1,635 | 9.794 / 11.845 | 9.300 | 3,202 |
| Large settlement | 1,709 | 1,050 | 8.430 / 10.254 | 7.966 | 2,823 |

Single RTX 4070 Ti runs at 2560×1440 with kernel tests running in the
background. The large settlement held 381 buildings and 226 field
records. The count of drawn triangles depends on the camera. Smoke
and Spike also passed including the terrain edit, collision and restore.

Use the [mixed homes commands](#reproduce-the-settlement-views) for
seed 3. Capture day 15 with focus 578,2172 m, yaw 12 and zoom 1550.
Capture day 120 at 580,2194 m, yaw 205 and zoom 3800. Repeat with both
packages. The earlier package from `41c3d83b` needs its matching test
script because it lacks the new material probe. Pass the four evidence
folders to `python tools/check-snow-surface.py` in the order March
before, March after, summer before, summer after. It requires Pillow
and the original PNG and log in each folder.

## Shallow water beside the settlement

![March channel before and after](M3RiverChannelMarch.jpg)

The same [June camera](M3RiverChannelJune.jpg) shows the tradeoff.
The previous mesh made some sections look deeper and buried others.
The updated stream is thinner in places. At 13.55 cm much of the
gravel remains visible. Compare the [woodland channel](M3ShallowBanks.jpg)
where stronger light hits the water. The banks are still angular, the
wet margin is broad and the glare in woodland can hide the bed.

The kernel heightfield is bilinear. Unreal draws triangles between
samples. Reconstructing the water level from the former left a
35.28 cm maximum error above the latter. The updated mesh preserves
depth locally over the rendered centre. The live probe reads back both
ends of the installed sections, checks horizontal position, level and
current, and compares centre height with the visible bed within 96 m
on each axis. This samples section centres. Intersections between
samples, dry parts of a cross-section and confluences need more work.

| 1440p scene | Hidden centres before → after / sampled | Mean / p99 ms | GPU mean ms | Resident MiB |
|---|---:|---:|---:|---:|
| March 25.66 cm | 2 → 0 / 141 | 6.086 / 7.735 | 5.610 | 2,570 |
| June 13.55 cm | 2 → 0 / 141 | 6.769 / 8.817 | 6.198 | 2,600 |
| 1,709 people, 381 buildings | 5 → 0 / 115 | 8.446 / 10.526 | 7.967 | 2,841 |
| Woodland | 0 → 0 / 163 | 7.701 / 9.510 | 7.228 | 2,670 |
| 1,363 people, paused camera test | 6 → 0 / 141 | 7.144 / 8.124 | 6.651 | 2,799 |

The first three rows have matching original mesh runs. The final two
compare against the old placement calculated at capture. Maximum
reported error was 0.001 cm after fitting. The three 256 m camera
moves required 3.813, 3.560 and 3.757 ms for water updates. The single
mesh still uploads all positions when some change. The final camera
position passed the contact check. These are individual measurements
on the RTX 4070 Ti. Other tests ran during part of the series.

For both seed 3 saves use [the settlement commands](#reproduce-the-settlement-views)
at focus 580,2194 m, yaw 205, zoom 3800. Local `wet0` instrumented
the old surface, `wet1` fitted it, and `wet2` added the gravel and bed
light changes and bank and current checks. Use the evidence directories
from the logs in `recordings/m3-large-settlement` with
`python tools/check-river-contact.py <wet0> <wet2> <wet2-repeat>`.
The first folder must contain the instrumented baseline. The new
material changes the June river strip intentionally. Against the old
pre-snow world the full summer crop changed by 3.216, tripping the
snow-only 3.0 warning. Leave that test on the isolated snow comparison.
Against the instrumented river baseline the June strip changed by
8.81 grey levels, the settlement below it by 0.46 and the full repeat
by 0.48. March measured 3.64, 0.52 and 0.40 respectively.
All comparisons use raw images and Pillow.

## Laying thatch up the slope

![The same longhouse before and after fitting the working edge](M3PartialThatch.jpg)

Building 177 in the seed 7 day 240 woodland had 76.38433 of 78.58400 m²
covered in both captures. On the left the narrow missing strip read as
a finished gable. On the right the eave reaches the end of the bay,
while the top course stops 127.2 cm short. The fold now covers 707.12 cm
across three bays. The reverse view still looks complete from the fully
covered side. All twelve working roofs in the view passed the area checks.

| Workshop 76 | Laid area | Eave / ridge on working mat | Folded length |
|---|---:|---:|---:|
| First slope | 4.16 m² | 187 / 0 cm | 0 cm |
| Return slope | 23.71 m² | 258 / 68 cm | 68 cm |
| Second bay | 48.79 m² | 361 / 339 cm | 361 cm |
| Finishing | 65.27 m² | Complete | 722 cm |

![Six rows beside the open frame](M3WorkshopCourses.jpg)

Use [the original saves and commands](#replay-the-roof). Add
`-RequireThatchCourses` on the partial roofs and the live run.
The early save is from a different run. For its working side use
yaw 286 and zoom 970. At 45× on the returning slope, installed area
grew from 23.71 to 28.95 m² and the folded length from 68.37 to
187.17 cm. The probe rejected a stationary trace for advancement
and an older build with no row measurements. For the seed 7
[settlement replay](#reproduce-the-settlement-views) use zoom 1150,
yaw 228 and `-RequirePartialRoof 177 -RequireThatchCourses -CheckThatchBuilding 177 -ExpectedFolds 3`.
On the day 1195 hall replay at 7004,2850, use the same checks with
id 2299 and zero folds. The second slope had 1.35 m² on three
lower rows, too little to meet the ridge.

![Resident 3 fitting the eave on day four](M3LayingThatch.jpg)

The [live eave checks](#working-at-the-eave) with `-LiveSnapshot`
in place of `-FreezeSnapshot`, plus `-RequireRoofStroke -RequireThatchCourses`,
passed for 2,362 and 2,344 samples on days one and four. The first
build repeated the irregular fringe between rows. Straight upper
edges removed the dark line in the second close-up. Blender rejected
the old fringe in place of an upper row. The six-design M3 test
restored all 16 panels after failure. That test uses placed designs.

The kernel decides design, supplies and labour. Individual bundle
positions, hand strokes and staging are inferred. The steps remain
regular, shade is deep and residents still lack the detail of the
concept. No new collision, saved parts or game assets.

| 1440p on RTX 4070 Ti | Frame mean / p99 ms | GPU mean ms | Resident MiB |
|---|---:|---:|---:|
| Workshop live 45× | 6.236 / 6.982 | 5.709 | 2,609 |
| Woodland with twelve unfinished roofs | 7.110 / 8.504 | 6.651 | 2,620 |
| Hall, 528 residents, frozen | 6.304 / 7.043 | 5.793 | 2,643 |
| Valley live, 1,709 residents | 8.452 / 10.417 | 7.998 | 2,834 |

The earlier woodland view took 7.104 / 8.518 ms. The large valley
had 26,459 building instances and no active stepped thatch. These
short runs do not establish a dense city budget.

## Kneeling at a low wall

![Brisa at the lower edge of the woven workshop wall](M3LowCoat.jpg)

Replay the [workshop saves](#smoothing-earth-beside-a-window) using
the same `$root` and `@run` from C:/TCE.

```powershell
$b = Get-Content "$root/wall-70.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -FocusX $b.focus_x -FocusY $b.focus_y -LiveSnapshot -ValidateBuildingBatches -RequireWallContact $b.building -RequireWallStroke -RequireKneeling
```

The old view put resident 3 at a post. Part 132096 had 50.81 cm of
coating, but the footing was 7.58 cm above its base. A first pass
could not reach this low. The new pose sits back on tucked toes and
keeps the centre of the stroke 21.23 cm above the local ground.
Resident 4 used post 196864. The fixed view from yaw 196 hid the
work behind the weave. Leave yaw unset for the pictured automatic
angle. Shadows hide some detail. The two poses still switch abruptly.

The live 1× pass measured 2,376 samples, 413 releases, 20 cm of rise
and a maximum 2.349 cm palm step. Wall 85% kept the standing pass
at 103.30 cm and its trace failed the kneeling requirement as expected.
The initial wall-work snapshot retained post contact. The off-site save
kept the resident 9.997 m away. Hand and leg checks use uploaded
instances. Shoe contact uses an ellipsoid. There is no cloth collision
or kernel choice of posture.

## Watching a builder at speed

![The working arm beside a shaded strip of wattle](M3ShadedWall.jpg)

![The same worker by the window a day later](M3StandingWall.jpg)

These crops show two live starts from the [workshop saves](#smoothing-earth-beside-a-window).
Use that section's `$root` and `@run` with a current package. Leave yaw
unset for automatic framing.

```powershell
$stage = Get-Content recordings/m3-large-settlement/close3-stage.txt -First 1
$run.PackageDirectory = "$stage/Windows"
$run.EvidenceRoot = 'D:/TCE-build-staging/evidence'
$b = Get-Content "$root/wall-70.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -FocusX $b.focus_x -FocusY $b.focus_y -LiveSnapshot -LiveRate 7 -RecordFrames -CaptureStart 10 -RequireWallContact $b.building -RequireWallStroke -RequireKneeling -RequireContinuousWall -ValidateBuildingBatches
foreach ($rate in 3,6) {
  $b = Get-Content "$root/wall-70.json" -Raw | ConvertFrom-Json
  ./tools/test-unreal.ps1 @run -Snapshot $b.save -FocusX $b.focus_x -FocusY $b.focus_y -LiveSnapshot -LiveRate $rate -RequireWallContact $b.building -RequireWallStroke -RequireKneeling -ValidateBuildingBatches
}
$b = Get-Content "$root/wall-85.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -FocusX $b.focus_x -FocusY $b.focus_y -LiveSnapshot -RequireWallContact $b.building -RequireWallStroke -ValidateBuildingBatches
```

[Watch the continuous pass at 7×](M3WallPace.mp4) in a five-second
crop of 101 frames at their mean capture rate. On the earlier
`close2-seven` replay frame 80 jumped to the centre of the workshop.
A building revision arrived before the reply with the same wall.
Unreal now holds the previous scene briefly and pairs the replies.
`close3-sync` measured one pairing, zero expirations and zero missing
contact frames in 1,632 samples. Peak mean absolute change between
successive greyscale frames fell from 43.0 to 0.9 (resize to 250×140,
take x 0–180, y 18–134). Frame recording costs time. Profile separately.

At 8× the older replay also followed Brisa home while another person
was still working. The final active-builder assertion failed. Use
7× here to test the revision while she is still working. These runs
do not demonstrate a continuous kneel-to-stand transition. The kernel
can report a different task before the next strip is high enough.

To track a person beyond the end of a task use the following command
with the same stage and saves. The launcher used to select Brisa in
the panel but cancel the follow camera by requesting an overview.

```powershell
$b = Get-Content "$root/wall-70.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 -PackageDirectory "$stage/Windows" -Scenario Actions -Snapshot $b.save -FocusPerson 3 -Yaw 3 -Zoom 600 -LiveSnapshot -LiveRate 8 -RecordFrames -CaptureStart 10 -ValidateBuildingBatches -Require1440p
```

In `follow1-home` the camera went from the workshop into the house
at frame 95 of 103. The cut was abrupt. All three building revisions
paired without expiring. A paused view tracked the worker at
604.3, 2168.2 m and explicit coordinates kept the camera at the
site centre, 604.3, 2166.1 m, with the same inspector.

The camera now aims above the hand at the actual working height.
In 15 seconds the calendar advanced 24, 72 and 144 minutes at 1×,
3× and 6×. The probe measured nine full palm returns and a 20 cm
rise in each case. The largest step at 3× fell from 5.109 cm
(`stance0-check`) to 2.140 cm (`close2-low`). The simulation still
controls work assignment, materials, openings and progress.

At 1440p compare `close1-low` with `close2-low`. In the shadow by
the sleeve (x 1375–1489, y 780–861) the share of pixels below 16
on an 8-bit greyscale fell from 48.9% to 8.0%. At 6× it fell from
50.8% to 4.9%. The sunlit ground also brightened slightly. In the
3× view its mean rose from 112 to 119 (x 416–692, y 845–1025).
GPU mean at 3× was 5.808 then 5.906 ms. These live comparisons
include small shifts in hand pose, sun and timing.

The 75× replay reaches midnight with 40 people asleep. The checker
now reads the last grass build before the cover probe and compares
both root and understory totals. A rebuild during screenshot export
previously made an accurate frame look inconsistent. The original
6,016-root log passes and a one-instance discrepancy fails.

## Following a resident home

[Watch Brisa at 4×](M3FollowingHome.mp4). This 5.02 s crop uses all 102
recorded frames at their mean rate. Load the workshop save described
[above](#smoothing-earth-beside-a-window) and use a current stage.

```powershell
$root = 'recordings/m3-large-settlement/press-builder'
$stage = Get-Content recordings/m3-large-settlement/track3-stage.txt -First 1
$b = Get-Content "$root/wall-70.json" -Raw | ConvertFrom-Json
foreach ($rate in 1,4,8) {
    $start = @{1=113;4=27;8=11}[$rate]
    ./tools/test-unreal.ps1 -PackageDirectory "$stage/Windows" -EvidenceRoot D:/TCE-build-staging/evidence -Scenario Actions -Snapshot $b.save -FocusPerson 3 -Zoom 600 -Yaw 3 -LiveSnapshot -LiveRate $rate -CaptureStart $start -RecordFrames -ValidateBuildingBatches -Require1440p -RequireFollowMove
}
```

At 1× trip 30217 took 0.109 simulated minutes from the workshop to home.
The kernel sent two points. Its line to the centre misses the actual
doorway on the east wall. The camera can move smoothly while the resident
still changes position in two steps. A second worker takes over the wall.
No walking path through the wall was added.

The first moving view passed through rafters. The second lost its
temporary cutaway on all three replays because the building reply
replaced the roof slots on the very frame Brisa left. The current
build looks up the old building by ID after each replacement.
The camera test requires a step of at least 5 m, at least six frames
of easing and of temporary cutaway, release of the cutaway, a peak
camera step of at most 1.8 m and final aim error within 1 cm.

| Live rate | Peak camera step | Frames holding the departing roof open | Matched building updates |
| --- | ---: | ---: | ---: |
| 1× | 68.2 cm | 21 | 2 |
| 4× | 71.4 cm | 23 | 3 |
| 8× | 98.2 cm | 20 | 3 |

The resident moved 806.2 cm, then 192.3 cm to her place indoors. All
three runs settled to 0.0 cm reported aim error, released the old roof
and had zero expired building updates. Compare the peak mean absolute
difference of adjacent 8-bit greyscale frames (resize to 250 × 140,
crop x 0–180 and y 18–134). At 4× it fell from 50.4 to 29.3 and at 1×
from 50.0 to 30.5. This measures the view change in these recordings.
Frame export limits throughput. Profile with recording off.

## Cheeks and moving lips

[Four close views](M3JawAndLips.jpg) compare `glint230` at left and
`malar234` at right. Rows show resident 100 on the river walk (frame 63),
1365 at the roofs, 1363 at a meal and 10 at harvest (frame 3 for each).
Use the [same live tests](#individual-cheeks-and-eyelids), crop 492×384
at (1048,482) from each 1440p frame and scale to 480 px wide.
Timing, pose and temporal antialiasing can differ slightly between runs.

- The new head softens the protrusion at the height of the lower lip
  while preserving the hand contact point. At 4, 4.5 and 5 cm to each
  side, the exported cheek projected 7.22, 8.34 and 9.80 mm forward of
  a line joining the skin above and below it. Now it projects 6.00,
  6.71 and 7.64 mm. The first attempt failed the chin check at 2.170 cm.
  After narrowing the change the original check passed at 2.236 cm.
  The mesh still has 5,988 triangles. Blender checked 256 face keys,
  both cheeks and 288 bite fits. Minimum projected area ratio 0.342.
- The material uses separate contours for the upper and lower lips.
  They taper toward the corners and move with the reference skin.
  The packaged meal measured 0.0006 cm lip target error. In the turn,
  `tools/check-portrait-surface.py` measured high-pass RMS 1.200 to
  1.213 on the cheek, 12.566 to 12.574 on the eye and 8.485 to 8.345
  at the lip. The river walk passed the open, shadow and reopening
  checks. These measurements guard against loss of detail.
- The side-lit jaw is less square. The shadowed mouth still has a
  bright ridge. In [Rockstar's reference gallery](https://www.rockstargames.com/VI/media/screenshots)
  the close view numbered Lucia Caminos 13 shows strong eye reflections,
  individual flyaway hairs and scattered skin marks. TCE's gaze remains
  stiff between turns and the hairline looks too uniform. Use the
  references for quality only. No reference assets enter the project.

## Large building replies in motion

At `b03e675e` Unreal gives one worker ownership of a large building
refresh after the first assembly. The 1 MiB threshold and matching
request id select the work. The worker verifies the entire envelope
and FlatBuffer. The game thread polls the kernel, preserves delivery
order, checks the world epoch again and assembles the last complete
reply in each batch. Later messages wait behind that one packet.
An epoch switch while a packet is in flight still needs a dedicated
test. Small packets and bootstrap stay synchronous.

For the [crowd sweep](#crowd-travel-measurements) add
`-RequireSiteVerification -ProfileFrames -RequirePartialChannelUpdate
-RequireRouteGaze -Require1440p`. The first flag enables batch validation
and checks sizes, ordering, counts, site timeouts and final sync.
The comparison run omits both that switch and `-ValidateBuildingBatches`.
Logs are under `recordings/m3-large-settlement`. Windows Development,
RTX 4070 Ti, 2560×1440, 10,024 residents and 1,899 buildings. Each
sweep advances 16 minutes. The two timed refreshes split across frames.

| Run | Checks | Intervals with site work (ms) | Mean / p99 (ms) | Over 16.67 ms |
|---|---|---|---|---|
| base233-run | full, before | 41.91 / 39.04 | 10.12 / 15.50 | 8 of 987 |
| verify233-run | full, after | 21.71 + 28.31 / 22.66 + 26.48 | 10.58 / 22.66 | 18 of 944 |
| normal233-run | ordinary, before | 35.37 / 34.69 | 10.06 / 15.74 | 9 of 993 |
| cost233-run | ordinary, after | 20.44 + 22.25 / 21.62 + 23.07 | 10.49 / 20.21 | 15 of 953 |

Three refreshes of 14,007,712 bytes took 3.03–3.30 ms each on the
worker. All four replies including bootstrap were assembled, zero
timeouts, zero overtaken and matching final geometry. No revision
wait was observed here. Longest site interval improved but the number
of missed frames and p99 grew. The worst frame in the checked run
was 51.24 ms with 44.08 ms on the render thread. Profile the remaining
11–12 ms in poll and copy, and the separate assembly, before claiming
a net improvement. Dawn ground and repeated posts still look sparse
beside the README concept.

The packaged Smoke and six-design M3 fixture passed with exact
restoration. Agent adoption requires a live world.
In the separate live `verify233-roof` capture, two residents work from
one plank. Resident 126 pressed thatch on building 3238 across 2,004
samples with peak step 1.576 cm. Similar hair caps and shoulders are
especially apparent when viewed from behind.

## Individual cheeks and eyelids

The [four residents](M3FacialProfiles.jpg) show the same people on the left
at `0dd42ed1` and on the right at `94549631` including `83367da6`.
Rows show 100 on the river walk (frame 63), 1365 turning by the roofs,
1363 at a meal and 10 taking in the harvest (frame 3). These are crops of
live 2560×1440 captures, 750×880 from (905,145), scaled to 480 px wide.
Local logs under `recordings/m3-large-settlement` are `base227-pass`,
`base227-turn`, `meet226-meal`, `meet226-haul` and `iris228-*.log`.
Elapsed times can differ between runs. Inspect the posture before comparing.

The [open eyes](M3OpenEyes.jpg) isolate the lid and reflection change
from `cheek227` to `iris228`. Top is the turn, bottom the walk.
Both use 352×210 from (1162,492). To repeat, run the
[noon walk, turn, meal and sweep](#blinking-on-the-river-walk) with the
[passing checks](#repeating-the-passing-checks), including
`-RequirePassingLook -RequireHairWind` on the walk. Include
[harvest](#a-close-turn-and-a-load-of-thatch) and packaged Smoke.

- The shape key and age affect jaw taper, chin height and the support
  under the cheekbone. Blender checked 256 keys and 288 bite fits.
  Lowest front chin samples spanned 8.27 mm. Mean normal error against
  the deformed mesh fell from 3.860° to 0.714° for the adult lower face.
  This measures the Blender model of the vertex math. See
  `arc227-blender.log` and `cup228-blender.log`. In the packaged meal
  the hand missed its lip target by 0.0001 cm.
- Add `--open` to the [blink check](#eyelids-in-shadow-and-on-reopening)
  alongside `--shadow --reopening`. At minute 870481 the median upper
  reflection level on an 8-bit scale fell from 59.72 to 48.31 and 47.93
  on the repeat (`again228-pass`). Pupil levels were 16.38, 16.43 and
  16.25. Cheek levels stayed within 0.51. The new check rejects the
  previous bright band. Both updated walks passed including reopening.
- Both Development packages passed all six scenarios. The 10,024-person
  1440p sweeps measured mean/p99 frame times of 10.013/14.594 ms and
  10.009/16.891 ms. The second peaked at 40.27 ms. The first four rows
  show more variation below the lips, though the corners remain stiff.
  The lower rim still looks straight in places. The sky reflection is
  approximate and the eyes can look fixed between changes of attention.

### Wind, hair volume and open eyes

[Four crown comparisons](M3CrownSweep.jpg) pair the same moments and
row order as the faces above, `iris228` at left and `glint230` at right.
Each side shows 544×380 from (1006,236), resized to 480 px wide.
The part guides the larger locks. The tips, cap and wind-driven loose
strands share the same lift. Inspect the front of 100 and the side of
1363 for a change of outline. In the noon walk after the bend, light
and shadow patches on the crown changed in high-pass RMS from 2.87
and 1.47 to 3.17 and 2.07. The largest adjacent mean steps stayed
under one grey level. These patches measure detail and stability,
not the quality of individual strands. The broad mass is still solid.
The harvest view shows a pointed crown and the ear joins remain hard.
Against the [reference gallery](https://www.rockstargames.com/VI/media/screenshots),
TCE needs more convincing individual anatomy, flyaway strands, skin
translucency, shoulder transitions and expressions in motion. Against
the README landscape, the bare banks and even tree spacing stand out.

The first hair package exposed a marginal far-eye contrast failure.
In the open frames `sweep229-pass` measured 17.58 against a minimum
of 17.72. The original single-frame check stays in place. The new
`--open` check also enforces the contrast range on the median across
the steady frames. Raising the reflection at oblique angles passed
two walks at `bfac40a5`, one just at the limit. Letting a narrower
shadow fall across the tear film at `94e6ef3a` measured 18.38 and
18.21 in `film231-pass` and `repeat231-pass`. The near-eye band was
49.59 and 49.60. Both packages passed the six scenarios and the
second walk. Ground collision and save/load passed in Smoke.
See `roll229-blender.log` for attachment across 256 profiles.
No changes to people, save data or the Rust interface.

### Reading the slow frames

Use `-ProfileFrames -RequirePartialChannelUpdate` on the
[crowd sweep](#blinking-on-the-river-walk). `971bb4a0` retains the
original peak observer samples and adds the three slowest complete
intervals. `FrameTime` in CSV row i+1 reports the interval that
included the work in row i. Exclude unmatched endpoints. For example,
`iris228-run` row 368 includes 34.49 ms of observer work. The preceding
interval was 10.20 ms and the matching interval took 40.27 ms.
The 60 fps budget is diagnostic and does not cap the renderer.

In `film231-run`, 5 of 995 complete intervals exceeded 16.67 ms. The
38.34 ms peak included 12.65 ms in replies and 12.20 ms in building
assembly with the batch readback enabled. Both measured building
updates changed 16 of 12,148 instances with one dirty pool. A different
35.87 ms interval included 11.60 ms in foliage, 4.13 ms in the field
view and 3.15 ms in terrain LOD. A full reply, verification and
rendering all have costs even for a small visible change.

### Ground cover across rows

At `c73c4445`, Unreal splits the existing terrain mask into bands of
32 rows. Neighbouring bands can read the same root and plot. Each pixel
has a single writer. Only the game thread touches the texture and
components. `-ValidateFoliage` now compares every byte of the vegetation
and land-use raster against a serial pass over all stamps before adding
yards. The two paths share the stamp calculation. This tests the bins
and concurrent writes. The existing independent plot scan, terrain,
collision, margin and root checks still apply.

Repeat `-Scenario GroundCover -ValidateFoliage` and the
trail run with the day 545 noon save,
`-Scenario Village -Snapshot recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave
-FreezeSnapshot -TrailView -Zoom 2200 -Yaw 90
-ValidateTrailCache -ValidateFoliage -ValidateCrowdContact`.
See `bands232-ground.log`, `serial232-trail.log` and `bands232-trail.log`.
All 16 GroundCover and four trail masks matched the full pass. The
return view hit 5,396 of 5,396 roots in both packages. Repeating with
`-GrassBudget 256` in `small232-trail` passed another four full mask
comparisons and hit all 54 roots on return. No missed plot
or trail exclusion was reported. Grass remains sparse under the trees
and the ground looks flat around houses in the rainy seed 12 capture.
The day 545 images have the same paths and clearings, with small
differences in the rendered frames.

RTX 4070 Ti, Windows Development, 1440p, same 10,024-person early
settlement with 1,899 buildings, 60 m out and back and 16 simulated
minutes. Values in ms. Grass is the mean of the final four
`TCE_GRASS_REBUILD` samples in each run, without the serial reference.

| Log | Grass | Frame mean / p99 | GPU mean / p99 | Peak | Over 16.67 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| film231-run | 10.576 | 10.042 / 15.177 | 7.030 / 8.004 | 38.34 | 5/995 |
| bands232-run | 8.562 | 10.083 / 18.880 | 7.016 / 8.065 | 37.24 | 13/991 |
| second232-run | 9.151 | 10.440 / 16.367 | 7.033 / 8.074 | 42.56 | 8/957 |

Grass work fell in both runs. Overall mean and p99 rose relative to
this baseline. The two new sweeps averaged about 244 draws, reported
2,742 and 2,756 MiB resident and recorded no crowd rebuilds or pose
errors. Both worst intervals included full building replies and
assembly with batch checks enabled. Profile the verification cost
separately before changing the update path. These short sweeps
do not establish sustained performance in a mature city.

## Recognising an oncoming walker

[Slow replay](M3PassingLook.mp4) · [Earlier left, revised right](M3PassingLook.jpg)

Resident 100 walks for firewood. At the bend the eyes lift to resident
1187, follow the approach and drop back to the route. The video plays
frames 80–115 at 8 fps, cropped from the 1440p recording. The six rows
compare `again224-pass` frames 98–103 with `meet226-pass` frames 97–102
at kernel minute 870481, 151 cm and 43° FOV. The selected moments
align to within 0.01 s of playback. Camera orientations differ slightly.

The observer tests only live outdoor route slots in the detailed
group of up to 128. It uses the current head frames after both walkers
have been posed. Opposing heading, lateral separation, height and
forward distance determine the blend. The midpoint plot index allows
a conservative building check. The iris offsets taper back to the
timed path before the other head passes the shoulder. This is visual
attention only. It changes no knowledge, destination, pace or save.
It does not test every obstacle or establish sustained social contact.

Repeat the [passing check](#repeating-the-passing-checks) with the
current package and add `-RequirePassingLook -RequireHairWind` to
the first Actions command. The old log failed the new gate. The
first implementation (`peer226`) held the glance for just one sample.
Starting sooner and tracking closer produced four consecutive
samples with forward separation from 4.36 to 1.56 m. Horizontal
eye displacement reached 0.28 cm. The probe verified 17 subsequent
route samples with no errors. Opposing hips stayed at least 68.55 cm
apart. The noon [blink checks](#eyelids-in-shadow-and-on-reopening)
passed again with reopening errors of 2.35 and 5.91. The eyes still
open wide. The hairline, jaw and cheek outlines look too similar
across the turn, meal and harvest captures. Compare these together
before changing facial proportions.

The repeat held 4 samples and returned to the path for 18, again with
zero errors and a 74.34 cm minimum gap. Turn, meal, haul and Smoke
with save/load and collision passed. In the 1440p [settlement sweep](#blinking-on-the-river-walk)
43 detailed walkers had route targets, 40 looked down and 5 looked
across at the final check. No crowd rebuild or error over 45,778
slot shifts. RTX 4070 Ti, 994 samples, 10,024 people, 1,899 buildings.
Mean/p99 frame 10.068/15.300 ms, game thread 8.762/14.932 ms,
GPU 6.982/7.975 ms. Mean 244.3 draws, 2,747.9 MiB resident.
Eight frames over 16.667 ms, peak 38.64 ms. Two 12 ms foliage
updates still coincided with terrain changes. This is an early
settlement and says little about a dense city.

## Fitting crops to rendered terrain

[Seed 12, standing grain and stubble at dusk](M3FieldFit.jpg)

`c2b4a70a` reuses the bounds and four vertex heights of the last
rendered quad for neighbouring slope, pivot and residual samples.
Float grid edges always use the full lookup. The quad expires at
the end of BuildFields. There is no cross-frame invalidation to
manage. In the Crops scenario each hit is also sampled independently
to within 1e-9 m. The gate rejects missing, unchecked or mismatched
samples. The old log without comparisons failed as expected.

Repeat the [three crop commands](#rebuilding-crop-rows-during-a-harvest)
using the current package below. Both seed 7 cameras (43,700 and
103,317 m²) checked 97,379 reused heights out of 141,375 apiece.
The 10,875 patches held their prior interior mean/peak error of
0.0254/3.1844 cm. Seed 12 checked 11,192 of 16,250 with 625 standing
and 625 cut patches at capture. Interior errors stayed at
0.0318/2.0737 cm. No mismatches. See `orig225-*` and `quad225-*`.
Against the concept valley the green fields still read as uniform
rectangles from above. Stubble spacing is conspicuously regular.

The same [sweep](#blinking-on-the-river-walk) at 1440p 1× with
10,024 residents and 1,899 buildings, many foundations, gave these
RTX 4070 Ti timings in ms. Individual CSV markers include submission.

| Build | Field refresh times | Mean / p99 frame | Mean / p99 GPU | Slowest CSV frame |
| --- | --- | --- | --- | --- |
| veil224 | 6.372, 5.796, 6.763, 6.062 | 9.856 / 14.959 | 6.937 / 7.992 | 36.74 |
| quad225 | 4.966, 4.148, 4.338, 4.358 | 9.900 / 14.825 | 6.975 / 8.044 | 38.50 |

Each had eight frames over 16.667 ms. Field cost fell in this pair.
Overall frame time barely changed. Two refreshes overlapped 11.834
and 11.667 ms foliage updates. Latest run, 1,011 samples, game thread
8.593/14.387 ms, 2,747.8 MiB resident, mean 244.3 draws, 46,652
shifts with no sweep errors or crowd rebuilds. This early settlement
does not establish dense city performance. Harvest carrying and
Smoke also passed, including collision and save/load.

## Eyelids in shadow and on reopening

[![Noon walk, earlier on the left and revised on the right](M3BlinkRecovery.jpg)](M3BlinkRecovery.jpg)

In `a12720e0` the moving lids shade the eye under the brow. The material
asks Unreal to reduce temporal history over changing eye coverage,
including the first open frame. Enabling this output reserves one bit
of velocity depth across the project. Blink history uses an existing
vertex channel. Neither simulation state nor the portrait pool grew.

Resident 100, day 545 at noon, 151 cm away at 43° FOV. Rows show
frames 68, 71, 73 and 74 from `base224-pass` and `again224-pass`.
The shadowed closed lid fell from 63.41 to 51.01 on an 8-bit grey
scale beside a cheek near 57. The first open frame's mean absolute
difference from the aligned open reference fell from 4.23 to 2.59
near and 9.31 to 7.04 far. The far lid also darkened from 93.15
to 85.05. There is still a trace of the blink on the far eye,
the gaze looks stiff and skin detail is soft.

Repeat the [noon pass](#blinking-on-the-river-walk) and run
`python tools/check-blink-surface.py <open-reference> <pass> --shadow --reopening`.
Under `B:/TCE-build-staging/evidence/` use
`955db8a6b694495f8da78f35b11e7c29` as reference and
`62791a4d5e074e899b457eb240ff95ee` as pass. The previous build failed
both added checks. The first revised pass turned early and failed the
additional framing check. The matched repeat passed with 118 consecutive
pairs. Side turn, 112 meal poses, harvest, settlement and Smoke including
save/load and collision also passed. See `veil224-*.log` and
`again224-pass.log` under `recordings/m3-large-settlement/`.

## Short hair at the forehead

[![Before and after, harvest frame 1](M3FrontHair.jpg)](M3FrontHair.jpg)

`166d44fa` rolls the front of short hair toward the underlying
forehead in proportion to the hairline height. Short locks get
separate groups of finer strands in the shared portrait material.
The geometry and instance budgets are unchanged. Blender rejected
two broader adjustments for a skull intersection and a lifted lock.
The accepted cut passed the 256 shapes, 180 wind strands and 288 bite
fits. The exported skin to hair distance on the first full front row
peaked at 1.638 cm on short cuts. The previous displacement failed
that check at 1.766 cm on key 31.

These are the same 580 × 710 pixels of the seed 3 harvest at
minute 85574 in `grasp222-haul` and `rim223-haul`. Resident 10
was 151 cm from the camera, field of view 43°, facing 0.646 and
0.647. The front edge looks slightly flatter. The angular top,
dark part and similar mass across residents remain conspicuous.
The [side turn, noon blink, meal and settlement](#blinking-on-the-river-walk)
and [harvest](#a-close-turn-and-a-load-of-thatch) passed, as did
Smoke including collision and save/load. Use PackageDirectory
`B:/TCE-build-staging/2b8532003cd946beb4554898a6815fc0/Windows`.

The side turn recorded 127 views. The ear to cheek difference was
28.32 levels. The noon walk had 117 matched pairs and full closure
at frame 70. On the lit eye the closed lid averaged 94.04 versus
109.94 on the cheek. [Frames 67, 70 and 73](M3Reopening.jpg) show
pale lids in shadow and a trace on reopening. Median detail RMS on
the sunlit hair patch was 2.945 against 2.854 in `crown220-pass`.
The meal had 111 matched pose pairs and 0.0012 cm lip error.

The RTX 4070 Ti at 1440p 1× ran 994 frames at 10.075/17.285 ms
mean/p99, GPU 6.968/8.024 ms, 244.32 average draws, 2,717.7 MiB.
Ten CSV frames exceeded 16.667 ms, peak 39.32 ms. This was slower
at p99 than the preceding 16.157 ms. Game thread times for foliage
and fields coincided at CSV indices 367 and 986, totalling 17.86 and
18.91 ms respectively. Check both during streaming. The 46,001
slot changes had no reported errors or full rebuilds. The buildings
are still largely foundations. The README concept has much denser
ground cover and built detail.

## Fingers on the tied sheaf

[![Loaded grip before and after](M3SheafGrip.jpg)](M3SheafGrip.jpg)

`1c8f3b39` adjusts four fingers independently on each hand when the
resident grips a sheaf. The existing thatch mass determines its span.
The two symmetric hands use one cached fit in adult centimetres.
No inventory, recipe, person or save state changed.

These are crops of frame 60 from `drape221-haul` and `grasp222-haul`.
Both show resident 10 at minute 85579, 195 cm away with a 74° field
of view. The fingers turn subtly around the stems. Crop clearing
differs in the background. The wrist joint still has a visible seam.

In the [real-time walk](#carrying-weight-through-a-step), trip 86
gave 9,188 samples carrying 18.384 kg. The worst estimated gap of
the nearest pad per finger fell from 2.1362 cm at the previous shared
curl to 0.1630 cm at the submitted per-finger curls. The nearest
was 0.1603 cm. Both arms and palms reported 0.0000 cm error.
`-RequireThatchLoad` checks the submitted data against the supporting
planes of the widest section. This estimate excludes taper and
individual stems. Blender checked both exports over 291 spans.
No sampled finger vertex entered that section. The largest pad gap
above 30 cm width was 0.1708 cm. Narrow loads still leave a gap
of up to 2.4175 cm at full curl.

Harvest, load, meal, doorway, [sweep](#repeating-the-portrait-checks)
and Smoke including save/load passed. The meal had 0.0001 cm lip
error. At 1440p and 1× the RTX 4070 Ti ran 1,003 frames at
9.987/16.157 ms mean/p99, GPU 6.965/8.100 ms, 244.31 mean draws,
2,736.7 MiB resident. Eight CSV frames exceeded 16.667 ms, peak
40.86 ms. The 45,105 slot changes caused no reported errors or
rebuilds. Many buildings are foundations. Dense cities remain open.
Use `B:/TCE-build-staging/e19fb75f8da442868bd6fab6f90e2089/Windows`
as PackageDirectory with the linked commands.

## Cloth follows the reach

[![Harvest reach before and after](M3ReachCloth.jpg)](M3ReachCloth.jpg)

`4f673232` uses each upper arm in torso space to pull the
outer shirt forward, lift the armhole and gather a diagonal fold.
It leaves the belt, collar and existing contacts alone. The
tunic, sleeves and hem now have previous-frame offsets matched
by resident across rig changes. The 128 detailed rigs still share
the same meshes and material. In the two original frame 1 crops,
resident 10 bends during harvest at minute 85574, 9.087 and
9.088 seconds into the two runs. The cloth moves slightly over
the upper sleeve. The joint still looks like a separate piece.

Blender sampled 694 triangles over 25 poses. The smallest signed
projected area ratio was 0.461 and the maximum displacement was
3.203 cm. In the meal run the rendered arm directions matched the
shirt data to five decimals. Lip error was 0.0011 cm. In the real-time
thatch walk 9,188 samples held both palms against the load, with
0.0000 cm reported grip error. Fingertip clearance needs a separate
check. The [close load](#carrying-weight-through-a-step), doorway,
harvest, meal, sweep and Smoke including save/load passed.

The [settlement sweep](#repeating-the-portrait-checks) had
47,001 slot changes and 223,272 changes above 0.001 cm in
individual armhole channels, with zero history errors. At 1440p
and 1× the RTX 4070 Ti ran 999 samples at 10.023/15.926 ms
mean/p99, GPU 6.910/7.953 ms, 244.32 average draws and 2,746.8 MiB.
Eight CSV frames exceeded 16.667 ms, peak 41.24 ms.
Use `B:/TCE-build-staging/7142c3a6c7274111beab5b9d896e34c8/Windows`
as PackageDirectory with the linked commands.

## Hair in the morning light

[![Resident 10 under side light, old on left](M3HarvestHair.jpg)](M3HarvestHair.jpg)

The images are the same 580 × 710 region of frame 1 at 1440p.
In both runs resident 10 bends down in the seed 3 harvest at
kernel minute 85574, 151 cm from the camera, with a 43° field
of view. Facing differed by 0.001. The left view is `brace218`,
the right is `crown220`.

The old crown had a lit disc and streaks radiating outwards.
The upper strips and the closing face now have a continuous
ellipsoid normal. Short hair and the noise that separates the
locks switch to swept coordinates before the angles converge.
The geometry budget is unchanged at 5,988 triangles. No actor,
simulation trait or extracted material was added.

Blender rejected the old export. The maximum distance between
unit normals at the 99 crown vertices and the target normal fell
from 0.41227 to 0.00012. The 256 head profiles, clearance tests,
180 loose strands and 288 bite fits passed. In the original frame
1, over x 1312–1432 and y 365–484, the mean absolute difference
between greyscale blurs of radii 2 and 10 fell from 7.01 to 3.74
levels. That describes less local contrast. Some fine detail
also softened. A dark patch remains above the forehead and the
top outline is angular. The four close views still have similar
hair volume, stiff expressions, shoulders and wrists compared
with the [character references](#blinking-on-the-river-walk).

The side turn checked 127 recorded views. The ear to cheek
shadow measured 28.68 levels compared with 49.78 before the
ear change. The meal tracked 112 consecutive pose pairs,
measured lip error below 0.0001 cm and caught two gaze returns.
The noon walk matched 117 pairs. Both motion checks rejected
deliberately stale previous poses. The first noon run sampled
a peak closure of 97.599% and missed the 98% image test.
The second sampled 97.676%. The third caught full closure at
frame 71 and passed the unchanged check. The closed eye measured
92.11 versus 110.25 for the cheek and 17.92 local contrast
versus 22.76 in the baseline. A trace persists on reopening.
The capture cadence can miss the closed moment.

Use the [walk, turn, meal and sweep commands](#blinking-on-the-river-walk)
and the [harvest commands](#a-close-turn-and-a-load-of-thatch)
with the new package below. Use the repeat capture for the
full-closure image check. Preserve the other two motion runs.

```powershell
$run.PackageDirectory='B:/TCE-build-staging/f7c6ca88ae3f40948841546accd2fbf0/Windows'
$e='B:/TCE-build-staging/evidence'
python tools/check-blink-surface.py "$e/955db8a6b694495f8da78f35b11e7c29" "$e/78a596e779d44886b87b38326b40eb2f"
```

On the 60 m out-and-back route with 10,024 people and 1,899
buildings the 4070 Ti at 1440p 1× gave 10.266/17.437 ms
mean/p99 over 975 samples, GPU 6.968/7.930 ms and game thread
8.920/16.137 ms. Eleven CSV frames exceeded 16.667 ms, peak
41.15 ms. Average draws were 244.30. No sweep errors or full
crowd rebuild. Startup physical memory moved from 1,480.46 MB
on harvest to 326.44 MB on the sweep in the same build. The
sweep reading was 2,753.3 MiB. Avoid attributing changes in
startup memory to the mesh without further evidence. This
early settlement still has many foundations and few finished
walls. It cannot establish dense city performance.

## Rebuilding crop rows during a harvest

[Live seed 12 harvest](M3CropBatch.jpg)

In `81337e90` Unreal submits the planting window in up to four
groups. Each receives a range of transforms and thirteen floats
per cluster. This keeps soil contact, wind, water and colour in
the same order as each mesh pool. Partial harvest still uses the
plot index to replace individual patches. All pools together
retain the 20,000 cluster limit. The kernel owns yield and work.

The baseline and changed packages both displayed 10,875 leafy
clusters in seed 7. The close view checked 43,700 m² over 19 plots.
The wide retest checked 103,317 m² over 48 plots. Surface height error
rounded to zero in both. In seed 12 the sampled field went from
425 standing and 200 cut to 350 and 275, then 225 and 400.
The two-field capture counted 550 standing and 700 cut in both
builds. Water, margins and plot ownership passed. At distance the
field edges and stubble spacing still look too regular.

Use these commands from C:/TCE. The three seed checks used
`tools/build-unreal.ps1 -Package -StageOnly -SkipKernel` with
the unchanged DLL.

```powershell
$stage='B:/TCE-build-staging/da917e1817e14729a0d23a2be4e9995f'
$base='C:/TCE/recordings/m3-large-settlement'
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot='B:/TCE-build-staging/evidence';Scenario='Crops';Require1440p=$true;ValidateFoliage=$true;RequireCropMargin=$true}
$leaf=@{Snapshot='C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave';FreezeSnapshot=$true;ExpectedCropStage='leafy'}
./tools/test-unreal.ps1 @run @leaf -Zoom 5300 -ExpectedFieldArea 43700
./tools/test-unreal.ps1 @run @leaf -Zoom 18000 -ExpectedFieldArea 103317
./tools/test-unreal.ps1 @run -Snapshot "$base/seed12-harvest-82/g0000000003-manual.tcesave" -Zoom 1800 -RequireHarvestReuse -HarvestRate 10
```

Two [10,024-person sweeps](#repeating-the-portrait-checks)
at 1440p 1× on the 4070 Ti ran without a crowd rebuild or sweep
error. GPU mean/p99 was 6.926/7.950 and 6.985/8.040 ms. Overall
mean/p99 was 9.864/14.563 and 10.176/16.965 ms. Peaks were
37.83 and 39.84 ms. Mean draws were 244.32 in both. The eight
field updates took 5.67–7.70 ms versus 6.11–7.30 ms in
`brace218`. This does not establish a speedup. Twice per trip
the observer refreshed both fields and foliage on a terrain
transition. Investigate which patches actually changed elevation.

## Carrying weight through a step

[Watch the real-time walk](M3CarryStride.mp4) · [Compare the sheaves](M3ReedCarry.jpg)

The clip follows resident 10 on trip 86, carrying 18.384 kg across
the harvested patch. It uses 125 original close frames at 1440p,
cropped to 1060 × 1230 and sampled by capture time for six seconds
at 30 fps. The close camera follows the person through each step.

In `6a04d8b1` the observer brings both elbows closer to the torso
under load. The elbow on the supporting side opens as the other
foot swings. The existing shoulder-to-palm solver takes up the
difference. The hands still follow the two pads. This applies
to the nearby route gait at up to two simulated seconds per
second. Accelerated harvest footage uses the shared crowd gait.

At real time the side view covered 58.356 m. In the close repeat
each elbow moved between 7.882 and 12.301 adult cm outwards from
the midpoint of shoulder and wrist in the moving bundle frame.
The test reads back the upper and lower limbs, wrist and load.
Over 9,188 samples the worst joint and palm errors both rounded to
0.0000 cm, load tilt peaked at 0.864° and sole slip at 0.118 cm.
The new check rejected missing measurements, a broken joint and
a stationary elbow on either side. The accelerated harvest also
passed. At building 2103 the head cleared the eave by 6.12 cm.

The grip is still very regular. The wrists, stiff shoulders and
symmetric fingers are worth a closer look. Side light exposes the
flat edge of the compressed stems. The hills still lack the rock,
surface variation and dense plant cover of the README concept.

Use the [thatch commands](#carrying-thatch-home) with the latest
package and the same `@run` parameters. These are the two new checks.

```powershell
$run.PackageDirectory='B:/TCE-build-staging/159c6e2ad95d4d74be3762f971314ff2/Windows'
./tools/test-unreal.ps1 @run -AdvanceBeforeActions 19 -RealTime -Zoom 600 -Yaw 155 -CaptureStart 61 -RequireCarryBalance
./tools/test-unreal.ps1 @run -AdvanceBeforeActions 19 -RealTime -Zoom 650 -Yaw 160 -CaptureStart 61 -RequireCarryBalance -CloseFace
```

The [10,024-person route](#repeating-the-portrait-checks) measured
9.971/16.582 ms mean/p99 and 6.938/7.914 ms GPU across 1,004
samples. Nine CSV rows exceeded 16.667 ms with a peak of 38.85 ms.
One 33.22 ms observer update spent 12.31 ms in foliage and 6.11 ms
on fields. Another took 34.52 ms with 12.97 ms in buildings and
12.22 ms on replies. Timers can overlap.

The UE startup physical memory reading rose from 325.68 MB in
`ease215` to 1,460.55 MB in `fold216` before the new sheaf.
The latest run started at 1,462.01 MB and reported 3,818.6 MiB
during the sweep. The same save and texture pool were used.
The cause of the higher startup reading is unknown.

## A close turn and a load of thatch

[Face before and after](M3EarTurn.jpg) · [Load before and after](M3ReedCarry.jpg)

Both pairs show live UE 5.8 Development captures at 1440p, earlier
on the left. The Willowstead camera starts 13 s into resident 1365's
turn. The second pair follows resident 10 during a harvest at kernel
minute 85579, frame 60 of two separate runs. These are crops of the
original frames. The poses can differ a little.

**Ear and chin.** In `0ecc1d87` the leading rim of the ear folds into
the face. The lobe hangs below the join and the chin tapers earlier.
A buried ear root previously left the outer edge as much as 11.89 mm
above the skin. Four probes on each side of the exported mesh now
measure between 2.02 mm inside and 1.84 mm outside. Across the first
four frames the median shadow beside the ear fell from 49.78 to
28.55 greyscale levels. The test rejected the old seam. The corner
under the lobe still looks angular in profile. The 5,988-triangle
head passed Blender's 256 appearance keys and 288 hand-to-mouth
cases. The side-lit turn paired all 124 captures. The noon walk
caught a 98.99% blink, and the meal measured 0.0007 cm lip error
and two returns of the gaze. The remaining differences from the
[GTA VI references](#blinking-on-the-river-walk) include the
hair mass, shallow expression changes and flat skin in shadow.

**Harvest.** `8a9f6517` changes what the observer draws when the
kernel reports a carried load of `core:good/thatch`. One instanced
mesh now has a compressed centre, two ties and 48 tapered ends.
The load material uses tagged UV ranges for the three surfaces.
Grooves run along the stems, with finer fibres filtered by pixel
size. The ties have their own twist. Both palms still meet the
central ring. Blender checks both anchors, intersecting shells,
surface tags and the 640-triangle budget. The new mesh uses 636.
No extracted assets, new actors or simulation changes.

The two ties stay visible. Directional contrast between the palms
rose from 11.01 to 15.09 across the stems. Along them it dropped
from 3.13 to 1.65. The field check observed 19 workers and at least
134 cm of separation. The real-time trip covered 58.325 m with
18.384 kg on board. The two hand anchors stayed within 0.0001 cm
over 9,535 samples, the load tilted 0.864° and maximum sole slip
was 0.1192 cm. The upper edge still ends in a flat ring. The hands
and elbows still look stiff. The distant banks look bare compared
with the README landscape.

**Sweep.** With frame export off on the 10,024-person route, 987
samples measured 10.139/15.268 ms mean/p99, 6.969/8.061 ms GPU,
244.34 mean draw calls and a 42.95 ms CSV peak. The scene reading
was 3,819.5 MiB, up from 2,725.6 MiB in the previous doorway run.
A single reading cannot isolate the cause.

Use the [thatch commands](#carrying-thatch-home) with the package
below, adding `-RequireCarryBalance` for the real-time run with
the matching test script from `8a9f6517`. Use the 13 s turn in
[the portrait checks](#repeating-the-portrait-checks) for the ear.
The comparisons need the original local evidence and Pillow.

```powershell
$pkg='B:/TCE-build-staging/2f26e0f682c544b0b6a20a9daab52697/Windows'
$e='B:/TCE-build-staging/evidence'
python tools/check-portrait-surface.py "$e/00cb09a440b94e0482cc09de84bcbfc7" "$e/4def72e1103447ccb763cae89597c413" --check-ear
python tools/check-thatch-load.py "$e/db0f31cbf3664512a6a5975784767e2e" "$e/3a7e76ab4da340bdb2293d255828fc93"
```

## Blinking on the river walk

[Walk with resident 100](M3BlinkWalk.mp4) ·
[Before](M3BlinkBefore.jpg) · [After](M3BlinkAfter.jpg) ·
[Resident 1365 in side light](M3BlinkTurn.jpg)

The 6 s clip follows a bend in the day 545 noon walk at 0.1×.
It samples 119 recorded frames by elapsed time for 30 fps playback.
Read the stills left to right, top to bottom. The sixth image in
each strip shows the closest captured frame to full closure at
kernel minute 870481. Both views have a 151 cm setback and 43° field
of view. These are crops of live 1440p runs from the same snapshot.
The motion and lighting can differ slightly between runs.

**What changed.** `578624e2` remembers the last eyelid position, gaze,
convergence and jaw opening for each detailed head. Moving between
instance slots keeps the resident's history. A new occupant starts
from the current pose. Unreal uses these channels when computing
vertex motion. The kernel, snapshots and distance tiers are unchanged.

`a3b3d34b` brings the skin around the outer eye and turns the covered
surface toward the temple. The eyelid tapers across that junction.
The lower cheek extends to the jaw and the lip highlights follow the
moving mouth. The original head still has 5,988 triangles. Blender
measured 1.26 and 1.37 mm of projection 9.09 mm out from the centre,
down from about 3.2 mm. The next station lies under the skin on
both sides. The export passed all 256 appearance keys and 288
hand and mouth surface checks.

**What failed.** The first mesh hid too much of the outer eyelid.
Side-lit eye detail fell to 11.509 against 13.778 in the reference,
below the 85% floor. With the rim extended and lashes visible,
the same four raw frames measured 12.202. Lip detail was 8.483
and cheek detail 1.254. The original surface checks still apply.

The initial walk caught only 97.2% closure. The repeat captured
99.7% at 8.512 s. All 118 consecutive lid and jaw samples matched
the previous render tick. The far eyelid was still dark in the
first material revision. Between the original and revised meshes
the brightness difference from the cheek fell from 59 to 20
on an 8-bit greyscale at closure. The open eye averaged 50 and 51.
This fixed patch is valid only at the documented angle and moment.
The check measures submitted channels and captured pixels separately.
A brief trace remains as the eye reopens.

Compared with the [Rockstar gallery](https://www.rockstargames.com/VI/media/screenshots)
(Lucia Caminos 12 and Jason and Lucia 14), TCE's original faces
still have rigid cheeks and brows, uniform hair masses and angular
jawlines. The README landscape also has much denser river margins
and more varied ground than the walk. No external character assets
were imported.

### Keeping the face in view

The first recording of the meal in `a3b3d34b` passed its end check
while [frame 77 cut overhead](M3BlinkCut.jpg). Three walls and six
roof pieces were nearby on the repeat. Searching for a lower angle
alone still missed one view. In `91974c61` the camera tries two lower angles,
then briefly keeps the last clear lens while aiming at the head.
The previous lens must still have a clear ray to the head. Its
usual clearance margin can overlap the doorway for up to 160 ms
and 48 cm of movement at adult scale. A held frame cannot extend
that interval. If the view is fully blocked, ordinary follow still
takes over. No wall or roof geometry changes for this adjustment.

Recorded close views now require a pose and camera entry for
the right resident on every capture. This rejected the earlier
113-frame run with 112 views. The new package matched all
110 captures at the meal, 126 during the turn and 118 during
the walk. The blink and bite checks rejected deliberately stale
channel histories. The new walk passed both surface checks.
Resident 1363 looked back toward the hand twice. The measured
lip anchor error was 0.0010 cm. The live turn used 18 held
ticks after recording had ended. The final hold lasted 115 ms
over 18.2 cm of movement.

[Meal and departure](M3BlinkMeal.mp4) ·
[Crossing after the meal](M3BlinkCross.jpg) ·
[Later turn through the doorway](M3BlinkExit.jpg)

Recording the turn again from 22 seconds caught the lower angle
at frame 28 and the hold at 29 and 30. The framing still changes
abruptly as the camera moves from 128 cm to 97 cm away.
The meal with frame export off exercised two holds, zero
failed searches and a 6.5 cm step from the last clear aim.

### Doorway framing on the repeat

[Before](M3BlinkExit.jpg) · [After](M3BlinkSteady.jpg)

In `9568ad5c` a short obstruction first tests the last clear lens.
The closer angles remain available if that fails. The field of
view widens to compensate for the shorter range. The 22 s turn
caught three held frames at 28–30 with a maximum age of 152 ms
and 24.21 cm of travel. The horizontal span at the aim point
varied by 0.02% across frames 27–31, down from 32.47% in the
earlier crossing. This measures framing, not head rotation.
The face stays visible. Pitch still changes as the resident rises.

Repeat the 22 s command below with the current package above.
For the pictured run, after setting `$e`, use
`python tools/check-portrait-exit.py "$e/0936ca73d4304970a6a434608b15c804"`.
The test rejected the earlier zoom. The other turn matched all 124
captures. The walk caught full closure in frame 71. All 118 walk
and 110 meal transitions matched the previous expression.
With recording off the meal used two holds. The sweep below
repeated with 995 samples, 10.066/17.304 ms mean/p99, GPU
6.914/7.921 ms and a 42.08 ms CSV peak. No full rebuild or sweep error.

### Cost in the 10,024-person world

The UE 5.8 Development build loaded the seed 2 day 30 save with
1,899 buildings. With recording off on the RTX 4070 Ti at 1440p
and 1×, the 60 m out-and-back sweep covered 16 kernel minutes.
Across 991 samples mean/p99 frame time was 10.093/16.779 ms.
Game thread measured 8.801/15.710 ms, render thread 7.147/8.931 ms
and GPU 6.900/7.919 ms. CSV peak was 39.93 ms with 244.33 mean
draw calls and a 2,738.4 MiB scene reading. There were 2,047
entries into detailed rigs with no full rebuild and zero sweep
errors. The older hair build measured 9.997/15.992 ms on this route.
The runs differ in visible population and timing. Hitches remain.
These figures cover one path and a bounded group of 128 detailed
rigs. They do not establish a city-wide performance budget.

### Repeating the portrait checks

From `C:/TCE`, use the staged Windows directory below or build
with `./tools/build-unreal.ps1 -Package -StageOnly -StageDirectory <unused-directory>`.
The raw evidence is local. For another run replace the current
evidence paths with the corresponding output folders. The walk
and side-lit image paths below refer to the pictured mesh revision.
The meal uses the newer camera. The blink comparison requires
a sampled closure of at least 98%. At lower capture rates a
recording can miss that moment. Keep the original test bounds.

```powershell
$pkg='B:/TCE-build-staging/3188613dc5ef444a95ca53915ad63c73/Windows'
$root='C:/TCE/recordings/m3-large-settlement'
$e='B:/TCE-build-staging/evidence'
$run=@{PackageDirectory=$pkg
       EvidenceRoot=$e
       Scenario='Actions'
       LiveSnapshot=$true
       Require1440p=$true
       TimeoutSeconds=420}
$face=@{Zoom=650
        RecordFrames=$true
        CaptureSeconds=6
        RequireHairWind=$true
        CloseFace=$true}
$walk="$root/seed2-1600-day545-noon/g0000000001-manual.tcesave"
$meal="$root/minimum-long485/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @run @face -Snapshot $walk -FocusPerson 100 -Yaw 160 -LiveRate 0.1 -CaptureStart 5 -RequireRouteGaze -RequireRoutePassing
./tools/test-unreal.ps1 @run @face -Snapshot $meal -FocusPerson 1363 -LiveRate 0.25 -RequirePortraitMix -RequireBite
./tools/test-unreal.ps1 @run -Snapshot $meal -FocusPerson 1365 -CloseFace -RequirePortraitMix -RequireHairWind -Zoom 650 -LiveRate 0.125 -RecordFrames -CaptureStart 13 -CaptureSeconds 7
./tools/test-unreal.ps1 @run -Snapshot $meal -FocusPerson 1365 -CloseFace -RequirePortraitMix -RequireHairWind -Zoom 650 -LiveRate 0.125 -RecordFrames -CaptureStart 22 -CaptureSeconds 5
$city="$root/seed2-10000-day30/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @run -Snapshot $city -ValidateCrowdSweep -ProfileFrames -RequirePartialChannelUpdate -RequireRouteGaze -ValidateBuildingBatches -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
python tools/check-noon-portrait.py "$e/5e62f222264c4cc9a8d6ff1b8dccc774" "$e/0e30872db13c46469a16be4db45dd320"
$pass="$e/0e30872db13c46469a16be4db45dd320"
python tools/check-blink-surface.py "$e/955db8a6b694495f8da78f35b11e7c29" $pass
python tools/check-face-motion.py $pass blink
python tools/check-face-motion.py "$e/452bd594c4c34d378f660700261e53af" bite
python tools/check-portrait-surface.py 'D:/TCE-build-staging/evidence/545861e5d5544420a20888440b885976' "$e/dfa71c3683194b64ab6854796376115f"
```

## Nearby hair and gaze

[Walk with resident 100](M3StrandsWalk.mp4) ·
[Before](M3StrandsBefore.jpg) · [After](M3StrandsAfter.jpg) ·
[At a meal](M3StrandsMeal.jpg) · [Side light](M3StrandsSide.jpg)

These are crops from live 1440p runs of saved worlds. The clip
uses 118 captures at 0.1× and follows their recorded elapsed times
at 30 fps. Original residents only. Compare the sunlit forehead
and the silhouette near the ear at 10.5 seconds of the run.
The before and after frames are 10.504 and 10.517 seconds,
both at kernel minute 870481. The camera and pose can vary
between runs even with the same snapshot.

**Hair.** `c435bda7` fits 180 fine arcs to the crown within
9 m. Each end stays inside the head of hair. Local weather bends
the middle by up to 0.9 mm as the head turns. This is an
instanced wind response with no strand collision. A first export
failed clearance. After raising the arcs, two Blender runs
across 256 profiles measured at least 1.14 mm of anchor depth
and 1.32 mm of midpoint clearance. The live walk had all six
detailed heads attached in 3.88 m/s wind. The meal had 128
of 128 attached in 3.40 m/s wind.

**Eyes.** `bfe67fca` shades the iris below the moving surface
and adds a view-dependent approximation of sky reflection to
the lit material. `0291fee9` moves the lid apex and fold with
each eye's gaze. The first lift exceeded the allowed opening on
a downward glance. After adjustment, seven stations on both
eyes across 256 profiles passed at nine gaze combinations.
Minimum overlap at closure was 0.19 mm and minimum open gap
was 2.02 mm. During the meal resident 1363 looked back to
the hand twice. The pose probe measured 0.0008 cm of error
at the lip anchor. This measures the transform. Finger contact elsewhere on
the visible mesh can still drift.

**Visual review.** Fine hairs break up the outline. The eyes read
more clearly in the shaded side of the face. The far eye still
looks round, a dark trace persists during the blink and some
hair arcs catch the light as isolated loops. The jaw, ear joins,
temple and cloth still look sculpted. This remains well below
the original character detail target set by the owner's
[GTA VI screenshot reference](https://www.rockstargames.com/VI/media/screenshots).
The open hills and sparse vegetation also lack the depth and
ground detail in the README concepts.

### Live checks and cost

UE 5.8 Development on RTX 4070 Ti at 2560 × 1440. The 1× sweep
covered 60 m out and back with 10,024 people, 1,899 buildings
and 128 detailed rigs. Each package passed the live walk,
meal, moving crowd, doorway, carrying and Smoke checks.
The final appearance build also passed the side-lit turn.

| Package | Mean ms | p99 ms | GPU mean ms | Peak ms | Mean draw calls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Earlier river sweep | 9.795 | 15.474 | 6.945 | 39.37 | 242.29 |
| Fine hair | 9.998 | 16.418 | 6.940 | 40.27 | 244.30 |
| Iris and tear film | 10.015 | 15.591 | 6.908 | 39.23 | 244.30 |
| Moving eyelids | 10.142 | 16.836 | 6.943 | 38.88 | 244.32 |

The last sweep measured 988 frames, 8.831 ms mean game thread,
7.155 ms render thread and a 2,733 MiB scene reading. Over
16 kernel minutes 2,038 entries into the detailed tier required
no full rebuild and the sweep reported zero errors. A slow
observer sample took 34.51 ms including 12.71 ms receiving
replies. The previous river repeat was 9.952/15.177 ms.
Two more draw calls are visible. The timings include variable
simulation and camera work and do not isolate the shader cost.

For the moving eyelid build, the original noon check passed on
16 raw frames. Eye contrast rose from 25.159 in the freshly
captured earlier river package to 26.984. Shaded cheek brightness
went from 67.134 to 67.562. Camera path, weather and time are
matched by scenario. These values describe local image contrast.

### Reproduce the captures

Run from `C:/TCE`. The packages and raw evidence referenced here
are local. To generate a new package use
`./tools/build-unreal.ps1 -Package -StageOnly -StageDirectory <unused-directory>`.
Use the returned Windows folder and replace the last argument
to each image check with the appropriate new evidence directory.

```powershell
$pkg='B:/TCE-build-staging/614319ee194e4b4b9b260b4307301252/Windows'
$root='C:/TCE/recordings/m3-large-settlement'
$e='B:/TCE-build-staging/evidence'
$run=@{PackageDirectory=$pkg
       EvidenceRoot=$e
       Scenario='Actions'
       LiveSnapshot=$true
       Require1440p=$true
       TimeoutSeconds=420}
$face=@{Zoom=650
        RecordFrames=$true
        CaptureSeconds=6
        RequireHairWind=$true
        CloseFace=$true}
$walk="$root/seed2-1600-day545-noon/g0000000001-manual.tcesave"
$meal="$root/minimum-long485/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @run @face -Snapshot $walk -FocusPerson 100 -Yaw 160 -LiveRate 0.1 -CaptureStart 5 -RequireRouteGaze -RequireRoutePassing
./tools/test-unreal.ps1 @run @face -Snapshot $meal -FocusPerson 1363 -LiveRate 0.25 -RequirePortraitMix -RequireBite
$city="$root/seed2-10000-day30/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @run -Snapshot $city -ValidateCrowdSweep -ProfileFrames -RequirePartialChannelUpdate -RequireRouteGaze -ValidateBuildingBatches -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
python tools/check-noon-portrait.py "$e/5e62f222264c4cc9a8d6ff1b8dccc774" "$e/e9a4f157ad644b2695bd4d0b23c90295"
```

### Camera checks during a delivery

The side-lit resident picks up a load during the recording.
The camera widens to show both hands. The previous image check
applied the final distance to the opening frames and refused
the new captures. `TCE_PORTRAIT_VIEW` now reports each requested
frame. Check all four measured views at 128.02 cm, 43° horizontal
field of view, facing 0.883 and no avoidance. Independently check
the final carrying view at 165.33 cm, facing 0.914. Keep the
original checks on legacy evidence. The archived passing pair
still passed. Negative checks rejected missing and duplicate
records, different camera positions and incomplete final framing.

The first live comparison with per-frame records failed on cheek contrast at
2.699 against an archived 1.273. Fine pigment and normal
variation were strongest at the same points. The next build
reduced their overlap over the cheekbone while retaining broad
colour variation and leaving the original contrast limits intact.

[Adjusted cheek in side light](M3StrandsLight.jpg) ·
[The same resident carrying a load](M3StrandsCarry.jpg)

All 127 screenshot requests matched the camera records. The
cheek measured 1.250, eye 12.050 and lip 7.582 in the first four
captures. All three passed. The original noon check also passed
on 16 frames with eye contrast 27.058 and skin detail 1.643.
The upper cheek is quieter. The jaw still looks angular and the
shirt and arm silhouettes need more work. The final frame
follows a kernel load. The camera and hand pose are presentation.

The corrected build `0b706436` passed the side-lit turn, noon
walk, meal, sweep and Smoke. On the same route the sweep recorded
1,001 frames with 9.997/15.992 ms mean/p99 and 6.908/7.890 ms GPU.
CSV peak 38.88 ms. Mean 244.30 draw calls. The sweep recorded
2,040 entries, zero full rebuilds and zero errors. The cheek
still looks smooth in shade. The preceding build with camera
logging also passed the loaded walk.

Repeat the side-lit comparison with the variables above.

```powershell
$pkg='B:/TCE-build-staging/b5cfbe1ef86d4f5bb81197609a240f02/Windows'
$run.PackageDirectory=$pkg
./tools/test-unreal.ps1 @run -Snapshot $meal -FocusPerson 1365 -CloseFace -RequirePortraitMix -RequireHairWind -Zoom 650 -LiveRate 0.125 -RecordFrames -CaptureStart 13 -CaptureSeconds 7
python tools/check-portrait-surface.py 'D:/TCE-build-staging/evidence/545861e5d5544420a20888440b885976' "$e/7ff4a19485404028bf423c40790610d9"
```

## River mesh updates

The 60 m camera sweep used to resubmit the entire water mesh
on every change to local river depth. The observer now separates
lake and sea geometry from flowing water and groups whole river
reaches into sections targeting 16,384 vertices. A longer reach
can exceed this target. All sections share the weather material.
A previous fit stays eligible for updates until the source level
has been restored, even if the camera jumps.

Two 1440p runs per build used the same growing settlement,
1,899 buildings and 10,024 people. The camera moved out and back
in 16 simulated minutes at 1× on the RTX 4070 Ti. These are short
Development runs. Each CSV has one fewer row than the timing probe.

| Package | Frames | Mean / p99 ms | CSV peak ms | Mean draws | Last river fit ms | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Earlier A | 973 | 10.285 / 23.401 | 65.34 | 206.29 | 15.285 | 3,822.7 |
| Earlier B | 986 | 10.154 / 22.751 | 64.71 | 206.26 | 13.197 | 3,766.0 |
| Batched A | 1,022 | 9.795 / 15.474 | 39.37 | 242.29 | 1.611 | 2,762.1 |
| Batched B | 1,005 | 9.952 / 15.177 | 37.42 | 242.28 | 1.470 | 3,775.0 |

Each new fit updated one of 19 sections, 13,592 of 282,840
vertices. All four runs had the same 271 reaches and changed
198, 74, 85, 78 and 80 cross-sections in sequence. All 67 local
depth checks passed to 0.001 cm. The new upload check rejected
the previous log. It is specific to this large map. There were
no sweep errors or full simple crowd rebuilds. Mean GPU time
was 6.945 and 6.965 ms. Both new runs had seven CSV frames over
16.667 ms. The first memory result did not repeat. Foliage and
building updates still need work. These measurements cover one
camera path and do not establish a city-wide performance budget.

[Seed 12 river close-up](M3RiverSurvey.mp4) uses the same
staged package at 1080p, recorded separately. The 137 source
frames span minutes 229748–229757. The reported channel is
15.179 m wide with current 2.899 m/s. At this scale all 27 reaches
fit one section. All 107 surveyed depths and 163 on the separate
woodland run passed. Reflections move, but the gravel rim is
uniform and the woodland ends abruptly compared with the README
concept. The camera sweep checks multiple sections numerically.

Spike checked 374 visible sections, wet, dry and legacy stages,
reverse flow and 20 terrain edits. Its patch p99 was 3.128 ms,
with collision and restoration passing. Smoke passed save/load.
The capture tool accepts the same staged Windows folder as the
test runner. Omitting it still uses the default package.

```powershell
$pkg='B:/TCE-build-staging/297f95a59eeb4950abb331eefff4f704/Windows'
$test=@{PackageDirectory=$pkg
        EvidenceRoot='B:/TCE-build-staging/evidence'
        TimeoutSeconds=420}
$bench='C:/TCE/recordings/m3-large-settlement/seed2-10000-day30/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 @test -Scenario Actions -Snapshot $bench -LiveSnapshot -ValidateCrowdSweep -ProfileFrames -RequirePartialChannelUpdate -RequireRouteGaze -ValidateBuildingBatches -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105 -Require1440p
./tools/test-unreal.ps1 @test -Scenario Spike
./tools/test-unreal.ps1 @test -Scenario Woodland -Require1440p
./tools/test-unreal.ps1 @test -Scenario Smoke
./tools/capture-unreal-demo.ps1 -PackageDirectory $pkg -Scene Water -CaptureSeconds 6
```

## Balance on the walk home

[Loaded stride](M3CarryPosture.mp4) · [Earlier recording](M3ThatchReturn.mp4)

Compare the shoulder above the belt on the walker in blue.
On detailed real-time routes the mass in PersonInfo now pulls
the torso back up to seven degrees. The planted leg takes the
weight as the other foot swings. The head stays close to level.
Both arms reach toward one moving load frame. These movements
are estimates. Cloth, finger contact, foot speed, fatigue and
the physical cost of transport have no new simulation rules.

The six-second crop uses 123 live frames from 61.004–66.965 s,
sampled by logged time at 30 fps. Trip 86 measured 5.356–5.370°
backward lean, 1.919° of bank either way and 0.864° of peak
bundle tilt. Both palms held within 0.0001 cm over 9,542 samples.
The old trace failed the new posture gate. Its first live run
also exposed a PowerShell capture overwriting the head count.
Saving the count immediately fixed the check. The same log now
passes with 22 heads. A fresh packaged repeat passed over 58.348 m
with 9,553 grip samples and 0.1169 cm peak sole slip.
The reed ends remain too thick and bright.
The two walkers have very similar hair and their elbows look stiff.

For the same seed and camera, use the [thatch commands](#carrying-thatch-home)
with `PackageDirectory` set to
`B:/TCE-build-staging/37748d71417b4b098691844981cd2a5c/Windows`
and add `-RequireCarryBalance` to the real-time command.

Two 10,024-person sweeps measured mean/p99 of 10.285/23.401
and 10.154/22.751 ms. The first had a 60.13 ms observer sample
including 25.23 foliage, 15.67 channels and masks, 6.39 crowd,
6.19 fields and 3.98 terrain LOD. The next CSV row reported
65.34 ms elapsed. The same camera turn changed 80 channel
cross-sections in a mesh with 282,840 vertices. Check individual
scopes on the same observer row. Scope timings can overlap.

## Carrying thatch home

[Watch the return](M3ThatchReturn.mp4) · [Read Belo's panel](M3ThatchReturn.jpg)

| Earlier load | Bound stems |
| --- | --- |
| ![Generic wrap and wood](M3SheafBefore.jpg) | ![Thatch and wood](M3SheafAfter.jpg) |

In seed 3, Belo chose to cut reeds for a roof before winter.
At 10:20 the panel shows him returning with 18 kg of thatch.
The two crops use frame 92 of each live run at 65.382 and
65.388 seconds. Look at the walker in blue. The walker closer
to the camera still holds split wood. The movie uses the 124
frames from 61.002 to 66.993 seconds, cropped from 1440p and
resampled with log times to 30 fps.

The observer looks up `core:good/thatch` in Welcome and uses the
existing PersonInfo load. The shared mass rule sets the width
between the hands. The sheaf uses a taller, narrower profile
and the same load material as the other carriers. One instanced
pool serves this good. The original [mesh source](../../art/vernacular/build_residents.py)
has 588 triangles, a compressed core, ten groups of cut stems
and two ties. The proportions are visual estimates. The good
does not specify species or actual bundle dimensions. The cut
ends still look coarse, the stems are bright in direct light
and the bundle moves rigidly with the grasp.

The previous load trace failed the new check. On trip 86 the
new trace measured 18.384 kg, 69.608 cm height and 9,594 rendered
samples with both palm targets within 0.0001 cm of their grip
points. The check covers the two palm planes. Individual fingers remain untested.
The same trip covered 58.361 m with 51 full rolls per side and
0.1182 cm peak sole slip. Worst edge depth was 0.4502 cm. The
separate 1× test measured 134 cm of spacing over 189 loaded
pair samples.

```powershell
$save='C:/TCE/recordings/m3-actions/seed3/building/g0000000001-manual.tcesave'
$run=@{PackageDirectory='B:/TCE-build-staging/456019ac8b0b46f6aade4db58ed2a729/Windows'
       EvidenceRoot='B:/TCE-build-staging/evidence'
       Scenario='Actions'
       Snapshot=$save
       LiveSnapshot=$true
       Require1440p=$true
       FocusPerson=10
       RecordFrames=$true
       CaptureSeconds=6
       ValidateCrowdContact=$true
       TimeoutSeconds=420}
./tools/test-unreal.ps1 @run -AdvanceBeforeActions 19 -RealTime -Zoom 600 -Yaw 155 -CaptureStart 61 -RequireThatchLoad
./tools/test-unreal.ps1 @run -LiveRate 1 -Zoom 650 -Yaw 160 -CloseFace -CaptureStart 9 -RequireHarvestSpacing
```

At building 2103 two walkers passed with an 87.74 cm gap. In the
delivery test resident 437 brought 15 L of water inside, with
751 loaded and 94 empty samples. The passing gap was 69.20 cm.
The 32-person Smoke run covered collision and save/load.

The same 60 m out-and-back sweep at 1× (96 simulation seconds
per second) covered 10,024 residents, 1,899 buildings and up
to 128 detailed people at 1440p. Across 986 frames, mean/p99
were 10.136/16.871 ms. Game, render and GPU means were 8.777,
7.189 and 6.951 ms at 3,781.3 MiB. No sweep errors or full
simple crowd rebuilds. The 985 CSV frames averaged 206.25 draw
calls and 5.751 ms for the crowd within 6.315 ms for the
observer. Ten exceeded 16.667 ms. The worst took 66.22 ms.
In the second worst (65.07 ms), the observer took 55.45 ms
and only 5.85 ms went to the crowd. This warrants separate
timing for the other observer work. The earlier runs varied
considerably. This test does not establish city performance.

## Footfalls and faces

[Real-time walk](M3RouteRoll.mp4) · [Before](M3RouteRollBefore.jpg) · [After](M3RouteRoll.jpg)

Resident 100 is walking to gather firewood on trip 9980288.
The original rig lifted the entire foot level. The new stride
raises the heel first, then clears the ground and lands on the
back of the foot. Shorter steps and carried bundles reduce the
rotation. This applies to detailed travellers at up to two simulated
seconds per second. Doorway manoeuvres and faster playback retain
their own movement. The kernel still owns the trip and its timing.

The ankle follows the mesh as it rolls over the toe pads and heel.
The Blender check tests both exported feet at 371 angles each,
including every vertex at each angle. The live probe reads the
rendered transforms back from Unreal. It requires repeated toe
release, clearance of both ends and heel contact on each side,
alongside the existing sole and travel checks. The old package
lacked edge data. A first pass failed twice at 0.5121 cm edge
penetration despite zero at the sole centre. Aligning to the
visible terrain triangle and converting normal clearance to
vertical lift fixed the measured case. A rigid foot can still
bridge different triangles. Surfaces steeper than a normal Z
of 0.75 retain the horizontal fallback.

The 1440p walk covers a valley with 1,363 residents and 389 sites.
The stills sample the two runs near 67.15–67.90 seconds, at 83 ms
intervals using the nearest captured frame. Compare the trailing
heel in the second row. The clip uses 140 source frames from
89.001–95.960 seconds, cropped to 960 × 660 and resampled to
30 fps from their logged times. The lower leg silhouettes move
more naturally, but the knees and arm swing still look stiff.

| Real-time run | Travel | Plants L/R | Full rolls L/R | Peak sole slip | Worst edge depth |
| --- | ---: | ---: | ---: | ---: | ---: |
| Earlier package | 68.676 m | 61/61 | unmeasured | 0.1163 cm | unmeasured |
| First attempt | 68.668 m | 61/61 | 59/56 | 0.1155 cm | 0.5121 cm |
| Terrain fit | 68.664 m | 61/61 | 59/59 | 0.1157 cm | 0.0126 cm |
| Terrain fit through pass | 89.475 m | 79/79 | 78/76 | 0.1196 cm | 0.0126 cm |
| [Seed 3, 18 kg of thatch](M3RouteLoad.jpg) | 58.352 m | 52/52 | 51/50 | 0.1193 cm | 0.4501 cm |

All three terrain fits kept support and sole centre penetration
at zero to four decimal places. Some short contacts fall between
samples. The loaded case is close to the 0.5 cm edge limit.
It also shows why thatch deserves its own representation. The
panel identifies Belo's load while the renderer uses a generic wrap.
The accelerated harvest check measured 134 cm across 216 loaded
pair samples. Passers at 2103 kept 87.74 cm apart. The turn in the
portrait below kept 77.36 cm between opposing hips.

### Eyelids and sockets

| Earlier turn | Revised turn |
| --- | --- |
| ![Earlier walking portrait](M3LidTurnBefore.jpg) | ![Revised walking portrait](M3LidTurn.jpg) |

[Resident 1363 in shade](M3LidShade.jpg)

The upper lid's shading now follows the curve of the socket.
The first export moved the corneas back, which failed the existing
eye position test. The accepted export keeps them in place and
raises the skin below the margins. The measured projection above
the face fell from 7.22 to 5.00 mm. The head still has 5,988 triangles
and one material. Blender checked 42 exposed vertices on each pair
of lids, 256 blink profiles and 288 hand and mouth fits.

The six views sample the turn near 8.79–9.34 seconds at 0.1×.
Their timing differs by up to 6 ms and the poses differ slightly.
Look at the smaller shadow under the near eye. The distant eye
still looks glassy. At breakfast the packaged observer measured
166 contact samples with a 0.509 cm gap for resident 1363.
The nose shadow still breaks sharply across the mouth. Compared
to the [GTA VI gallery](https://www.rockstargames.com/VI/media/screenshots),
the hair lacks separate moving strands and facial motion is limited.
The valley also lacks the varied ground cover and atmospheric
depth in the README. No external character assets were used.

### Repeat the checks

```powershell
$run=@{PackageDirectory='B:/TCE-build-staging/0715ec3233ba4433b245c9c421bbaf6d/Windows'
       EvidenceRoot='B:/TCE-build-staging/evidence'
       Scenario='Actions'
       LiveSnapshot=$true
       Require1440p=$true
       TimeoutSeconds=420}
$view=@{Snapshot='C:/TCE/recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave'
        FocusPerson=100
        RecordFrames=$true
        RequireRouteGaze=$true}
./tools/test-unreal.ps1 @run @view -RealTime -Zoom 600 -Yaw 155 -CaptureStart 65 -CaptureSeconds 5 -RequireRouteRoll
./tools/test-unreal.ps1 @run @view -RealTime -Zoom 600 -Yaw 155 -CaptureStart 89 -CaptureSeconds 7 -RequireRouteRoll
./tools/test-unreal.ps1 @run @view -LiveRate 0.1 -CloseFace -Zoom 650 -Yaw 160 -CaptureStart 5 -CaptureSeconds 6 -RequireRoutePassing
$save='C:/TCE/recordings/m3-actions/seed3/building/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 @run -Snapshot $save -AdvanceBeforeActions 19 -RealTime -FocusPerson 10 -Zoom 600 -Yaw 155 -RecordFrames -CaptureStart 61 -CaptureSeconds 6 -RequireRouteRoll -ValidateCrowdContact
```

### Moving camera cost

Repeat the [crowd sweep](#crowd-travel-measurements) with the
package above. UE 5.8 Development, 2560 × 1440 on RTX 4070 Ti.
10,024 people, 1,899 buildings, 128 detailed rigs at most.

| Run | Frames | Mean / p99 ms | Game / render / GPU mean ms | Process MiB |
| --- | ---: | ---: | ---: | ---: |
| Normal 1× | 973 | 10.290 / 25.610 | 8.857 / 7.336 / 6.866 | 3,844.4 |
| Repeat | 1,009 | 9.920 / 19.740 | 8.541 / 7.178 / 6.846 | 3,801.3 |
| Real time | 1,042 | 9.604 / 17.280 | 8.249 / 6.546 / 7.049 | 3,817.6 |

All three passed with zero full rebuilds and zero motion history
errors. The two normal runs bracket the previous package's
9.993 / 21.656 ms. The real-time test advances one kernel minute
over the sweep. The others advance 16 each. None proves sustained
60 fps at city scale.

A separate normal sweep with `-ProfileFrames` recorded 976 CSV
frames, averaging 206.3 draw calls and 677,359 primitives.
The crowd took 5.777 ms of the observer's 6.358 ms average.
Of 13 frames over 16.667 ms the worst took 68.97 ms, with
40.38 ms in the observer and 5.75 ms in the crowd. Investigate
snapshot reception and render waits alongside steady crowd cost.

## Passing on a shared track

[Watch the pass at real time](M3SharedTrack.mp4)

![Two residents meeting in the grass](M3SharedTrack.jpg)

This clip follows resident 100 in a live valley with 1,363 people
and 389 sites. The 141 source frames cover 89.004–95.987 seconds.
The clip crops the 1440p capture and resamples it to 30 fps using
the log times. The still shows frame 80. Both bodies remain visible
on approach, overlap briefly in projection and separate. The arms
still swing stiffly, the feet land flat and the background is sparse.
The complete run measured 79 plants per foot and 0.1181 cm maximum
sole slip. The close views below measure spacing separately.

Two people on the same kernel route could occupy nearly the same
spot when they walked towards one another. In two 0.1× portraits
of resident 100 the closest measured hip gaps were **2.42 and
21.70 cm**. [One earlier frame](M3CrowdPassOverlap.jpg) shows the
overlap. With the change three passes measured **73.11, 71.85 and
75.15 cm**. These are sampled distances in one encounter. Frame
timing matters. They are not guaranteed minimum clearances.

For ordinary walks lasting at least one minute, Unreal samples a
short chord along the timed route and offsets the walker up to 34 cm
to the right. The display offset falls to zero on approaches to
building plots and at both ends. The terrain test rejects water
at the proposed destination and tapers the offset on steep ground.
A 16 m grid indexes plots when the footprints change. Feet, gaze,
follow camera and body sample the same function. The kernel still
owns the route, clock, trip revision and destination. The existing
door and work movements have their own handling. This convention
also affects solitary travellers. It does not resolve overtaking,
arbitrary crossing angles, crowd queues or every limb intersection.

The test reads the hips from detailed garment transforms within
1.75 m. It requires at least one opposing sample, no samples below
40 cm and at least 55 cm for opposing walkers. The new check rejected
both `hips193` logs and the old log without spacing data. The three
new runs retained the turn and gaze tests. Maximum heading steps
were 17.36, 16.55 and 13.78 degrees. Measured drift from the
displayed path was zero. The [real-time foot test](#walking-in-real-time)
on the same trip counted 69 plants per foot over 78.337 m, peak
sole slip 0.1197 cm. The doorway at 2103 kept 87.74 cm between
passers. The seed 3 hauling test kept 134 cm over 215 loaded pair samples.

### Repeating the passing checks

```powershell
$run=@{PackageDirectory='B:/TCE-build-staging/52d988ba6a7542f99c6f29db2fe58d11/Windows'
       EvidenceRoot='B:/TCE-build-staging/evidence'
       Snapshot='C:/TCE/recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave'
       Scenario='Actions'
       LiveSnapshot=$true
       FocusPerson=100
       RecordFrames=$true
       Require1440p=$true
       TimeoutSeconds=420}
./tools/test-unreal.ps1 @run -CloseFace -LiveRate 0.1 -Zoom 650 -Yaw 160 -CaptureStart 5 -CaptureSeconds 6 -RequireRoutePassing
./tools/test-unreal.ps1 @run -RealTime -Zoom 600 -Yaw 180 -CaptureStart 79 -CaptureSeconds 9 -RequireRoutePlants -RequireRouteGaze
./tools/test-unreal.ps1 @run -RealTime -Zoom 600 -Yaw 155 -CaptureStart 89 -CaptureSeconds 7 -RequireRoutePlants -RequireRouteGaze
```

The unrecorded [moving test](#crowd-travel-measurements) with
10,024 residents measured 9.993 ms mean, 21.656 ms p99 over
1,001 frames. Game, render and GPU means were 8.618, 7.253 and
6.880 ms. The previous package measured 9.300 and 21.127 ms mean
and p99. The extra path and ground samples warrant profiling.
There were no full simple pool rebuilds or sweep probe errors.

## Hair in direct sun and side light

[Follow resident 100 around the bend](M3CrownTurn.mp4)

| Earlier | Revised |
| --- | --- |
| ![Noon before](M3CrownTurnBefore.jpg) | ![Revised noon](M3CrownTurn.jpg) |
| ![Breakfast before](M3CrownSideBefore.jpg) | ![Revised breakfast](M3CrownSide.jpg) |

The noon crops use the frame closest to 10.1 seconds from
`cuff191-noon` and `ridge192-noon2`. The breakfast crops use the
first frame of each meal. The clip uses all 118 source frames of
`ridge192-noon` with their capture timing, resampled to 30 fps.
Both residents use the same original 5,988-triangle head.
The upper bands now follow the sweep. Near the crown the material
spaces the fibres relative to the part. The highlight breaks up
more clearly in direct sun. The shape still reads as a cap, with a
sharp crease above the forehead and a dark line near the temple.
The eyes, angular cheek shadows and sparse landscape fall well short
of the [character references](https://www.rockstargames.com/VI/media/screenshots)
and README concepts.

The first export failed the 4 mm lock limit at 4.11 mm. Thinning
the broad locks brought the maximum to 3.81 mm across 256 variants.
All 34 sections intersected the cap. The smallest sampled clearance
over the skull was 1.0 mm. The packaged meal registered 169 contacts
and a 0.509 cm gap. The two turns reported zero measured root drift
and maximum torso steps of 18.78 and 17.48 degrees.

### Checking the crown

Use the [breakfast command](#focusing-on-the-hands)
with package `B:/TCE-build-staging/c664d684dbe74949981bf6cbefada9fd/Windows`.
For the walk use the same `$run` and `$base` variables.
Run the following from the repository with Pillow installed.

```powershell
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$base/seed2-1600-day545-noon/g0000000001-manual.tcesave" -LiveSnapshot -LiveRate 0.1 -FocusPerson 100 -CloseFace -Zoom 650 -Yaw 160 -RecordFrames -CaptureStart 5 -CaptureSeconds 6 -RequireRouteGaze -RequireRouteTurn
$e=$run.EvidenceRoot
python tools/check-noon-portrait.py "$e/5e62f222264c4cc9a8d6ff1b8dccc774" "$e/669e9e15b20842f591fea07225cbc52a"
python tools/check-noon-portrait.py "$e/5e62f222264c4cc9a8d6ff1b8dccc774" "$e/2800bd8a4e17429ba25ddaa6fbd74be9"
```

The original face exposure checks passed twice. An unchanged
comparison and the wrong save were rejected. The new diagnostics
measure the median RMS difference from a 1.5 px blur at 10.05–10.9 s.
The sunlit patch measured 1.94 in cuff191 and 2.86 and 2.80 here.
The largest change in mean brightness between adjacent samples was
0.59 and 0.61 grey levels in the revised runs. In the old run it
was 16.41 when [another walker crossed the view](M3CrowdPassOverlap.jpg)
in frame 103. All samples count. This comparison cannot establish
motion stability, clearance between walkers or photographic realism.

## Clothing across the crowd

[Watch the updated midday pass](M3CrowdCloth.mp4) ·
[Previous pass](M3CrowdDay.mp4)

The short sleeve now keeps the same tunic colour on the distant
arms. The waist binding and collar use the body mesh and the
original hip height. The simplified arms remain straight. Fabric
is a visual treatment. Only the kernel can establish ownership.
The 128 nearest rigs still have fully modelled garments.

Package `cuff191` at `562bab0a` passed both the
[moving camera checks](#crowd-travel-measurements) and the frozen
village with `-Zoom 2100 -ValidateCrowdContact -ValidateCrowdActions`
in place of `-ValidateCrowdLod`. The probe checked 10,024 bodies,
7,049 heads and the skin and dye values on 28,196 limbs at dawn.
The same three camera jumps, Smoke, the close meal and the noon
walk passed separately. Use the commands below with package folder
`B:/TCE-build-staging/9de1e5c721704816b1a2167e96b54ce5/Windows`.

The unrecorded 1× pass took 9.577 ms on average and 18.973 ms at
p99 across 1,045 frames. Game, render and GPU averaged 8.154, 7.265
and 6.911 ms. Resident process size was 2,820.4 MiB. There were no
full rebuilds or probe errors. Frame times rose vs the previous run.
Recording at noon gave 130 source frames and a final 1,900 sites.
The clip uses the same crop and timing conversion as the earlier pass.
The dark frozen scene gives little visual separation and the walkers
in the clips are at different points in their trips. These views do
not isolate the seam at a detail change. Motion trails remain visible.

## Moving through the crowd

[Watch at midday](M3CrowdDay.mp4) · [Watch at dawn](M3CrowdSweep.mp4)

![Midday gathering among incomplete post rings](M3CrowdDay.jpg)

The camera moves 60 m east and comes back in ten seconds. This is
the [oversized founding band](#a-larger-crowd-without-rebuilding-every-frame),
seed 2 on day 30. There are 10,024 people and 1,899 sites. The kernel
supplies all the activity and construction. The noon run advances the
same save by 360 minutes before filming. The last frame reports 2,411
people eating across the map. The original captures at 1440p include
the observer panels. These clips crop the centre of the view and
resample the 123 dawn and 130 midday frames to 30 fps using the log
times. Recording slows rendering. Use the unrecorded runs for timing.

### Crowd travel measurements

UE 5.8 Development on RTX 4070 Ti, 2560 × 1440. Each row includes
the same sweep checks on a moving camera. Normal 1× advances 96
simulated seconds per wall second. Real time advances one.

| Package, rate | Frames | Mean / p99 ms | Game / render / GPU mean ms | Process MiB | Count changes | Instances recreated by full rebuild |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| pass189, 1× | 1,004 | 9.971 / 16.740 | 8.664 / 6.667 / 6.865 | 2,760.7 | 790 | 29,257,950 |
| tail190, 1× | 1,069 | 9.367 / 17.222 | 7.957 / 7.176 / 6.867 | 2,814.8 | 844 | 0 |
| tail190, repeat | 1,083 | 9.245 / 17.624 | 7.879 / 7.257 / 6.887 | 3,827.9 | 855 | 0 |
| tail190, real time | 1,135 | 8.807 / 17.575 | 7.494 / 6.506 / 7.006 | 3,792.9 | 668 | 0 |

Previously a single change at the 250 m boundary cleared both
simple pools. Now they grow and shrink at the end. The first
revised pass changed the head count by 3,185 in total, counting
both directions. That required 15,925 individual head and limb
additions or removals. Retained slots still receive current poses
and colours in frame order. Large camera cuts can still clear a
pool. This saved game thread time here. Render thread time rose,
and p99 still exceeded the 16.67 ms target. The earlier memory
variation recurred. These are short runs in a developing settlement.
Dense completed cities and longer camera trips remain untested.

The nearest 128 people still get detailed rigs. Each frame the
probe reads the shirt, face and left hand transforms back from
Unreal and verifies their previous transforms by resident ID.
New arrivals and corrections beyond 150 cm start without velocity.
The first revised run had 2,053 entries, 45,703 slot changes among
continuing rigs and zero errors. The test also checks the simple
colours, samples transforms around the array boundary, independently
sorts candidates at five locations and checks ground contact.
The final view checks 24 collision traces. The real-time run crosses
a kernel minute. The current check rejects the earlier rebuild log.

```powershell
$run=@{PackageDirectory='B:/TCE-build-staging/900b1566c1524144af3ec7ecbf44cafd/Windows'
       EvidenceRoot='B:/TCE-build-staging/evidence'
       Snapshot='C:/TCE/recordings/m3-large-settlement/seed2-10000-day30/g0000000001-manual.tcesave'
       FocusX=357
       FocusY=4357
       Zoom=1280
       Yaw=105
       ValidateBuildingBatches=$true
       Require1440p=$true
       TimeoutSeconds=420}
$sweep=@{Scenario='Actions'
         LiveSnapshot=$true
         ValidateCrowdSweep=$true
         RequireRouteGaze=$true}
./tools/test-unreal.ps1 @run @sweep
./tools/test-unreal.ps1 @run @sweep -RealTime
./tools/test-unreal.ps1 @run @sweep -RecordFrames -CaptureSeconds 10
./tools/test-unreal.ps1 @run @sweep -RecordFrames -CaptureSeconds 10 -AdvanceBeforeActions 360
./tools/test-unreal.ps1 @run -Scenario Village -FreezeSnapshot -ValidateCrowdLod
```

The rainy dawn is dim. In both clips some fast walkers leave faint
silhouettes. Simple residents lack the detailed sleeves, belts and
individual motion history. Compared with the README landscapes,
ground cover is sparse and the repeated post rings dominate the view.
The test checks instance state. It cannot certify visual continuity.

## Focusing on the hands

[Watch the meal and the change of gaze](M3NearFocus.mp4)

![Eye detail from the earlier meal above and the new meal below](M3NearFocus.jpg)

The two rows magnify the same 344 × 114 region three times.
The upper row uses frame 0 of `sun187-meal`, the lower frame 29 of
`eyes188-meal`. The two captures start at different points in
the movement. Match the pose by the brow, cheek and jaw. Look at
the inner edges of the irises. The difference is about a pixel
at native resolution. The movement is easier to see in the clip,
which uses 113 captures from 5.003 to 10.963 seconds at 0.25×.

The detailed rig already follows the hands in a working pose.
Each eye now turns a little further inward for nearby targets,
using the distance from the face and the current attention weight.
The eye offset eases as the hand reaches the lips. The hand and
jaw still use the existing meal state and the same pose clock.
The shared gaze stays parallel for long trips. This adds a float
per detailed face, with no extra draw, asset per person or save field.

```powershell
$base='C:/TCE/recordings/m3-large-settlement'
$run=@{PackageDirectory='B:/TCE-build-staging/576bedea3362448f93ec7a17e233f918/Windows'
       EvidenceRoot='B:/TCE-build-staging/evidence'
       TimeoutSeconds=420
       Require1440p=$true}
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$base/minimum-long485/g0000000001-manual.tcesave" -LiveSnapshot -LiveRate 0.25 -FocusPerson 1363 -CloseFace -Zoom 650 -Yaw 105 -RecordFrames -CaptureSeconds 6 -RequirePortraitMix -RequireBite
```

With yaw 105 and 92 the submitted offset per eye reached 0.0400 cm
on return and at most 0.0110 cm at contact, with two returns in
each run. The close camera tracks the head, so the views are similar.
Blender checked separate eye islands and pupil clearance on the
exported mesh. The 10k view reported 28 detailed route walkers,
all looking down with zero near offset. Skin shadow and the
outline of the hair remain too hard. The fingers still reach the
lips without an identifiable portion of food.

## Open shade

[Follow resident 100 through the bend at noon](M3NoonLight.mp4)

| Earlier | Sun and sky adjusted |
| --- | --- |
| ![Earlier noon portrait](M3NoonLightBefore.jpg) | ![Shaded cheek and ear at noon](M3NoonLight.jpg) |
| ![Earlier dawn portrait](M3MorningLightBefore.jpg) | ![Crown in side light during breakfast](M3MorningLight.jpg) |

These are screen crops from two live saves. Noon uses the nearest
frame to 10.10 seconds. Morning uses the first frame of the meal.
The clip preserves the capture times of 118 frames from 5.007 to
10.951 seconds, resampled to 30 fps. The two runs of the bend
reported largest torso steps of 15.45 and 13.26 degrees and zero
measured root drift. Frame timing affects this measure. Two earlier
shadow experiments exceeded the 25 degree limit. The camera follows
the original route. Only the window for estimating heading grows
between 2 and 9.6 simulated seconds per second.

The clear sky contributes more light as the sun climbs. At noon
direct intensity is 3.645 and sky intensity 2.600. The low sun
yard keeps its 1.800 sky. A larger initial fill failed both the
fallow field and yard checks. After tuning, their mean brightness
was 130.94 and 67.07 respectively. The 21 mm rain, dawn, night,
meal, two bends, field, yard, 10k overview and Smoke passed with
`6e250517`. This tests the default lighting path.

Repeat the [noon and 10k runs](#looking-into-a-bend) with the
package below and add `-RequireRouteTurn` to noon. Compare the
raw 1440p evidence directories using Python with Pillow.

```powershell
$run.PackageDirectory='B:/TCE-build-staging/0bdc5288809e494f86c8b1f137027108/Windows'
$e='B:/TCE-build-staging/evidence'
python tools/check-noon-portrait.py "$e/5e62f222264c4cc9a8d6ff1b8dccc774" "$e/2c31086e7da04d09a871a602639a6625"
```

The medians over the last straight stretch show more light in the
shaded cheek (49.52 to 67.22 on a 0–255 scale) with a small shift
in the sunlit forehead (159.89 to 160.94). Eye contrast drops
from 26.79 to 24.87 and local skin detail from 1.92 to 1.66.
A second run gave 67.11 and 160.84. The check rejects the unchanged
build and the wrong save. These patches only measure this view.

Against the [character references](https://www.rockstargames.com/VI/media/screenshots)
the eyes still look stiff and the crown reads as a single shell.
The shadows across the cheek remain angular. The hills and repeated
tree spacing lack the variety of the README landscapes.

## Walking in real time

[Watch the route at one simulated second per second](M3RouteStride.mp4)

| [Earlier gait](M3RouteStrideBefore.jpg) | [Distance along the route](M3RouteStride.jpg) |
| --- | --- |
| ![Near-static legs while the ground moves](M3RouteStrideBefore.jpg) | ![Hands swing as weight passes between the feet](M3RouteStride.jpg) |

Both strips read left to right across the same 0.83 seconds in the
day 545 noon save. Each panel uses the nearest captured frame. The
follow camera keeps the resident centred. Watch the foot and its
shadow against the ground. At this speed the old animation could
hold the same pose for several metres.

Select **Real time** for a close walk. The normal 1× clock still runs
96 simulated seconds per wall second. Above two seconds per second,
or outside the detailed group, the crowd keeps its cheaper gait to
avoid flashing through dozens of steps a second.

The observer adds cumulative distance to the received timed points.
Use the clock to locate the hips and the distance to place alternating
steps. Sample the existing displayed path at each footfall, including
any plot offsets. A supporting sole keeps that position and bearing.
The other foot travels toward the next contact. Fit the hip and knees
to both ankles and counter-rotate the shoulders, reducing the twist
under load. The route, pacing and job still come from the kernel.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$run = @{PackageDirectory='B:/TCE-build-staging/d56f4762bc9f4275aecf3eee21959866/Windows'
         EvidenceRoot='B:/TCE-build-staging/evidence'
         TimeoutSeconds=420
         Require1440p=$true}
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$base/seed2-1600-day545-noon/g0000000001-manual.tcesave" -LiveSnapshot -RealTime -FocusPerson 100 -Zoom 600 -Yaw 180 -RecordFrames -CaptureStart 79 -CaptureSeconds 9 -RequireRouteGaze -RequireRoutePlants
```

The nine-second film uses 176 frames recorded at 1440p from 79.006
to 87.962 seconds, cropped and timed using the capture log. Image
readback raised frame time to 50.950 ms. Compare performance using
the overview runs without recording.

Across the full live test, resident 100 on trip 9980288 travelled
77.953 m. In 13,231 samples, both feet planted 69 times and lifted
10 cm each. Measure motion from the first sample within 0.12 cm of
the terrain until that sole leaves this band. Peak displacement fell
from 1,616.7556 cm to 0.1197 cm. The maximum gap to the nearer sole
and penetration were zero to four decimal places at the sole centres.
All 1,363 body checks and seven local terrain traces passed. A sole
centre does not measure toe or heel roll. During the bend the feet
still land flat and the arms swing stiffly.

The earlier trace fails the new gate. The first 11-second real-time
attempt also failed the existing whole-minute check. Allow at least
65 seconds and use a route long enough to last through capture.
The first new run exposed a shared PowerShell match that overwrote
the expected portrait count. The second exposed the old fixed hip
assumption on two other walkers. Keep the original tolerances, use
local match groups and check fitted hips and actual feet. Use the
route checks here for open ground. A separate follow test needs
an intervening roof. The wide follow camera needs at least 600 zoom.

### Portraits at noon and dawn

| Earlier | Revised |
| --- | --- |
| ![Earlier profile](M3RouteProfileBefore.jpg) | ![Softer hair highlight in side light](M3RouteProfile.jpg) |
| ![Earlier meal](M3RouteDawnBefore.jpg) | ![New jaw in shade](M3RouteDawn.jpg) |

The noon images use frame 84 at 9.221 and 9.199 seconds in the
[0.1× run](#looking-into-a-bend) with `-RequireRouteTurn`. At dawn
compare frame zero of the meal. The cheek now turns into the lip
corners and the chin tapers earlier while the upper lip stays within
reach. In the live meal, resident 1363 had 169 contact samples and
a reported gap of 0.509 cm. Blender passed the 256-key checks and
288 hand and face comparisons at the same 5,988 triangles per head.

The brow highlight spreads out but still follows a solid mass of hair.
Against [Rockstar's character stills](https://www.rockstargames.com/VI/media/screenshots)
the face needs softer shadow transitions and more independent movement
around the eyes. The reference is for visual comparison only. The
original head still uses one material and the same appearance channels.
The dry ground is also more uniform than the README landscapes.

## Turning through the bend

[Watch the new turn](M3RouteTurn.mp4) · [Earlier clip](M3WalkBend.mp4)

| [Earlier](M3RouteTurnBefore.jpg) | [Head leading the body](M3RouteTurn.jpg) |
| --- | --- |
| ![The previous abrupt turn](M3RouteTurnBefore.jpg) | ![The revised turn in motion](M3RouteTurn.jpg) |

The panels sample the same six elapsed times from 8.79 to 9.34 seconds,
nearest captured frame, on resident 100's noon trip. Read each row
left to right. The sun reaches the cheek as the head turns. In the
earlier version nearly all of this change happened between the fourth
and fifth panels. The new six-second film uses 119 frames captured
from 5.003 to 10.982 seconds. The hair above the forehead still has
an angular highlight. The shoulders move too rigidly.

During detailed travel, take a chord between the displayed positions
0.024 minutes either side of the current instant. Use its direction
for the body, arms and carried load. Let the head turn partway toward
the point used by the eyes. The route, progress, timing, short walks
and cached pose remain intact. No frame-to-frame smoothing state.

In the [noon command](#looking-into-a-bend), set `$run.PackageDirectory` to
`B:/TCE-build-staging/d46d720dfcad4e198a2bb9c34bdc4aa8/Windows`
and append `-RequireRouteTurn`. The test reads the actual tunic
and head instances. It measured 130.52 degrees of cumulative absolute
body rotation over 761 forward intervals shorter than 0.012 simulated
minutes on the same trip. The largest step was 21.58 degrees, peak
head lead 17.71 degrees. Horizontal error between the pelvis and
displayed path was 0.0000 cm to log precision. This does not test
ankle slip. Long trips still use cyclic steps. Add a sole contact
probe before claiming planted feet on these turns.

## Looking into a bend

[Watch six seconds at noon](M3WalkBend.mp4) ·
[Previous gaze](M3RouteBefore.jpg) · [Route gaze](M3RouteLook.jpg)

Watch the near eye just before the second turn. The pair shows
resident 100 in the day 545 noon save, frame 81, kernel minute
870481, 9.021 and 9.032 seconds. A read-only scan of timed paths
located a bend on trip 9980288. The observer samples 0.065 minutes
ahead using the same interpolation and plot offsets as the walker.
It aims the irises toward the displayed ground, easing to neutral
near the endpoint. This only applies during a matching live trip
outside the existing fitted steps and work poses. No extra channel,
kernel decision or change to travel time.

The `route178-noon` run captured 118 frames at 1440p from 5.002 to
10.959 seconds. At the final check all six detailed walkers looked
down and one looked across. The followed resident was already facing
along the next segment with a 6.43 m lead and -0.1474 cm vertical
iris offset. The comparison shows a small eye shift, followed by a
sharp body turn. Check the turn in motion. A bright angular line
above the forehead, hard face shadow and uniform distant trees are
especially visible here. The pose still looks stiff.

Reconstruct the expected offsets from the submitted head transform.
The earlier [morning carrier](#morning-light-on-a-carrier) had zero
eligible long trips in the detailed group at inspection. Keep it as
a control. The 10,024-person view had 48 detailed route walkers, all
looking down, with no lateral offset over 0.04 cm at that instant.
Both live checks reported maximum channel error below 0.00001 cm.
This checks instance inputs. The clips show the actual shading.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$run = @{PackageDirectory='B:/TCE-build-staging/2af4ba363ef5496689086d155e79c5c4/Windows'
         EvidenceRoot='B:/TCE-build-staging/evidence'
         TimeoutSeconds=420
         Require1440p=$true}
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$base/seed2-1600-day545-noon/g0000000001-manual.tcesave" -LiveSnapshot -LiveRate 0.1 -FocusPerson 100 -CloseFace -Zoom 650 -Yaw 160 -RecordFrames -CaptureStart 5 -CaptureSeconds 6 -RequireRouteGaze
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -LiveSnapshot -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105 -ValidateBuildingBatches -RequireRouteGaze
```

## Hair and eyes in side light

| [Before](M3FineHairBefore.jpg) | [New mesh](M3FineHair.jpg) | [Mesh and lighting](M3HairLight.jpg) |
| --- | --- | --- |
| ![Previous crown](M3FineHairBefore.jpg) | ![Finer sweeps](M3FineHair.jpg) | ![Separate fibre highlights](M3HairLight.jpg) |

These are 800 × 800 crops of frame 7 from the [carrier](#morning-light-on-a-carrier)
run. Seed 2, resident 437, minute 783722, 18.400, 18.423 and 18.419 seconds.
The mesh change alone is subtle. Eighteen closed sweeps emerge from
the crown. Six fewer stations at the back of the face loft kept the
head at 5,988 triangles and one material. The first export left an end
too shallow on profile 53. After sinking the ends, Blender verified
attachment of 34 locks and skull clearance across 256 profiles.

The [material](../../unreal/Tools/resident_hair.hlsl) separates fine
fibre spacing from the broader waves and filters each by screen size.
The whites darken toward the socket. A narrower reflection rolls over
the iris and warm lower rim. Compare the [side-lit diner](M3HairShade.jpg)
with [the earlier material](M3MealRim.jpg). Highlights break up the
stripes. Small dark creases remain in the hair and the edge above the
ear is still too solid. The faces lack the fine silhouette, expressive
eyes and soft tissue motion of the [reference portraits](#daylight-on-the-face).

The live 10,024-person overview at 1440p and 1×, seed 2, includes
1,899 sites. Times below are milliseconds from separate runs.
Frame capture was off. Do not infer a speed change from this spread.

| Local log prefix | Frames | Mean | p99 | Mean GPU |
| --- | ---: | ---: | ---: | ---: |
| rank174 | 1,082 | 9.246 | 12.916 | 6.815 |
| arm176 | 1,051 | 9.521 | 15.696 | 6.765 |
| fibre177 | 1,081 | 9.265 | 13.110 | 6.812 |

## Wrist through a meal

[Six seconds of motion](M3WristReach.mp4) ·
[Earlier wrist](M3MealRimBefore.jpg) · [Revised wrist](M3MealRim.jpg)

Compare the heel of the hand below the thumb. Both shots show
resident 1363 at minute 783722, frame 35, 6.682 and 6.743 seconds.
The straight cut across the forearm has gone. A shadow remains at
the joint and the fingers still look angular. The clip follows the
112 capture timestamps from 5.003 to 10.965 seconds at 24×. It shows
the meal and exit, including how the face leaves the shadow of the room.

Keep the [lip fit](#fitting-the-bite) while rolling the palm -14 degrees
about local Y and limiting swing to 22.5 degrees. Recheck with the
[meal command](#hands-in-motion) and `-RequireBite`. The `arm176` build
checked all ten rear rim points against an inscribed forearm section
at each of 814 poses. The smallest inset was 0.3115 cm, with 186 full
contacts, 247 lowered poses and 0.0004 cm peak fingertip target error.
These are transform and material input checks, separate from the
288 curled hand and face combinations checked on the exported meshes.
Food in the fingers is still unresolved. No new simulation state.

## Choosing the nearest 128

[Seed 2, day 30 at 1×](M3RigSelection.jpg) · [Portraits](#daylight-on-the-face)

The observer finds up to 128 detailed residents within 80 metres of
the view focus. A partial selection reserves a slot for a followed
resident within that radius and breaks distance ties by ID. A bit
per resident records membership for the rest of the pose pass. The
observer still emits instances in frame order. At test checkpoints
a separate full sort checks every resident and every slot owner.

With the diner followed, the test retained 128 of 572, including
the diner. Two distant frozen views selected nobody. The return
selected 128 of 431. The full sort agreed at all three stops.

The live 1440p view selected 128 of 3,178 eligible residents, with
10,024 residents and 1,899 building sites in the snapshot. The
1,082-frame sample averaged 9.246 ms, p99 12.916 ms, game thread
7.904 ms, render thread 6.363 ms, GPU 6.815 ms and 3,737 MiB process
memory at inspection. The comparable pre-change pass averaged
9.417 ms, game thread 8.155 ms. These are single runs on the RTX
4070 Ti. Camera distance hides detail and this early spring clearing
lacks the layered architecture and vegetation in the README concept.

```powershell
$base = 'C:/TCE/recordings/m3-large-settlement'
$run = @{PackageDirectory='B:/TCE-build-staging/413f4f0c79bd4dc8b77dee222ab2d329/Windows'
         EvidenceRoot='B:/TCE-build-staging/evidence'
         TimeoutSeconds=420
         Require1440p=$true}
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -LiveSnapshot -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105 -ValidateBuildingBatches
./tools/test-unreal.ps1 @run -Scenario Village -Snapshot "$base/minimum-long485/g0000000001-manual.tcesave" -FreezeSnapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 1200 -Yaw 90 -ValidateCrowdLod
```

## Daylight on the face

| [Earlier](M3DaylightBefore.jpg) | [Revised](M3DaylightFace.jpg) |
| --- | --- |
| ![Carrier before](M3DaylightBefore.jpg) | ![Carrier after](M3DaylightFace.jpg) |

Resident 437 in the same seed 2 save, minute 783722. Both are
800 × 800 crops of frame 7, at 18.413 and 18.430 seconds.
The dark horizontal line across the bridge has gone. The cheek
turns into the hollow above the jaw and shorter hairs extend down
the temple. Check the [indoor view](M3DaylightMeal.jpg) for the
same changes in shade. The face still looks sculpted. The solid
outline above the ear, smooth cloth, simplified hands and stiff
expressions are conspicuous beside the lighting and fine hair in
[the Rockstar reference gallery](https://www.rockstargames.com/VI/media/screenshots).
All meshes and shaders here are TCE originals.

Rebuild the [resident kit](../../art/vernacular/README.md) and use
the [carrier](#morning-light-on-a-carrier) and [meal](#hands-in-motion)
commands. Blender measured 3,042 vertices and 5,976 triangles on the
head. The 256 shape checks and 288 bite tests passed. The first cook
rejected a duplicate shader variable. After the correction the packaged
meal, carrier, doorway, live overview and Smoke passed. Logs use
`recordings/m3-large-settlement/socket173-*`. At 1× and 1440p the
10,024-person overview took 9.417 ms mean, 13.117 ms p99, GPU 6.760 ms
over 1,063 frames. The previous build measured 9.508 / 13.312 ms,
GPU 6.831 ms. The difference is small enough to be run variation.

## Fitting the bite

[Watch the meal and exit](M3FittedBite.mp4) ·
[Before](M3FittedBiteBefore.jpg) · [After](M3FittedBite.jpg)

Watch the gap between the chin and collar, then the index finger.
The detailed tier turns the wrist 18 degrees and places the leading
edge of the middle finger 1.8 mm ahead of the upper lip vertex. This
allows for the bulge above that point. Head scale, profile, bridge and
the nod all enter the solve. Distant diners keep sharing phase poses.
The kernel still selects the consumed good at completion. There is
no visible food in the fingers.

For resident 1363, kernel minute 783722, the old pad to nominal mouth
measurement fell from 1.386 to 0.597 cm. The fitted target error read
0.0000 cm across 167 full curls, with two gaze returns. These are
instance transform checks. The Blender check separately compared
triangles from the exported hand against 288 combinations of curled
hand and deformed face at peak reach. None intersected. Intermediate
poses and wrist seams still merit inspection.

Use the [meal command](#hands-in-motion) with the package for
`2198301a`. The stills show 6.814 and 6.752 s. The film uses 112
captures from 5.003 to 10.969 s at logged times, cropped to
1,056 × 1,120 and encoded at 30 fps. Mean capture cost was 53.381 ms.
Local logs use `recordings/m3-large-settlement/lips171-*`.

## Turf between the houses

[Before](M3TrampledTurfBefore.jpg) · [After](M3TrampledTurf.jpg) ·
[Wear disabled](M3TrampledTurfControl.jpg) · [Live village](M3TrampledVillage.jpg)

These are matching 620 × 326 crops of the frozen seed 7 street on day
1,195. Use the [yard commands](#ground-at-walls-and-entrances) with
`-RequireSurveyWear` and repeat with `-NoSurveyWear` in its place.
The observer found 5,037 worn cells out of 16,900 and measured wear
at all 61 sampled doors. Disabling the survey brought both counts to
zero. The same 6,975 grass instances remained. Wear lowered 6,971
in the first run and zero in the second. All 129 sampled trail centres
remained present. No blade or tree overlapped the trail test area.

The material breaks broad scuffs into pale dry fines and darker
loose soil. It uses existing grain and survey samples. Only traced
trails get a centre line. The camera, collision and vegetation rules
are unchanged. Bare space is still conspicuous around the first
houses, and the pattern can look mottled from high above.

At 1440p on the RTX 4070 Ti, the frozen street took 6.379/7.312 ms
mean/p99 before and 6.344/7.272 ms after. The live view took
6.822/8.636 ms over 1,467 frames with 528 people at 1×. GPU mean
was 6.361 ms. These short runs do not establish a speed change.
The noon seed 2 trail test checked 72 centres with 1,363 people.
Overlapping wear cells and trail pixels matched after the camera
moved away and back. The pale path still gets lost in the parched
summer grass.

## Meeting the hand

[Watch the reach and turn](M3MealReach.mp4) ·
[Before](M3MealLiftBefore.jpg) · [After](M3MealLift.jpg)

Resident 1363, kernel minute 783,722. Compare the collar under the
jaw at 6.769 and 6.715 seconds. The head settles to the travel height
and moves towards the fingers as the reaching shoulder lifts. The
mouth target moves with the skull. Both elbows solve from the moving
sockets to their wrists. The observer uses the existing eating phase
while the kernel controls when the resident eats. The hand still
carries no visible portion. Selection of the good happens at completion.

The packaged check reads the sleeve and head transforms relative to the
tunic during full curl and release. Average shoulder travel was 2.200 cm
forward and 1.400 cm up. The head advanced 2.284 cm. The gaze returned
twice and the maximum gap between the fingertip sample and nominal mouth
target remained 1.386 cm across 169 contact samples. Skin contact remains unverified. The neck and sleeve fit checks passed across
128 detailed residents. Hands still look angular in side light.

Use the [meal command](#hands-in-motion) with the current package.
The quarter-speed film uses 113 frames from 5.005 through 10.980 s
at the logged times, cropped to 1,056 × 1,120 and encoded at 30 fps.
Capture took 52.954 ms per frame. Local logs are under
`recordings/m3-large-settlement/lift169-*.log`.

## Morning light on a carrier

[Before](M3ProfileDawnBefore.jpg) · [After](M3ProfileDawn.jpg) ·
[Watch the trip](M3MorningCarry.mp4)

Watch Brannoc, resident 437, at minute 783,722 of the seed 2 run.
The crops show frame zero at 18 seconds, 800 × 712 pixels from the
1440p observer. The slit on the sunlit side of the part is gone in
the two sampled daylight frames. The front lock starts higher on
the crown. The recessed ear catches light along the inner fold, and
the mouth corners and upper lip now fall into shadow. Hair still
looks solid. The arm and upper body look stiff as the camera widens
and posts cross the frame. Skin and eye detail still fall well short
of the owner's photographic target.

The 1,080 × 1,192 film uses 106 captured frames from 18.004 through
23.980 seconds, encoded at 30 fps using the logged times. The observer
ran at 0.1× and took 56.514 ms per frame with capture on. Use the
[water carry setup](#carrying-fifteen-litres). The Blender check
measures the exported ear from each side. The inner ridge rises
3.69 mm above the channel, and the tragus sits 5.01–5.45 mm above
the bowl. All 16 locks remain attached over the 256 tested poses.
The head still uses 5,976 triangles.

All eight packaged checks passed at `3ecbf649` including the roof
pair, delivery, meal, three camera distances and Smoke. See local
`recordings/m3-large-settlement/profile168-*.log`. In the unrecorded
1× seed 2 early settlement, 10,024 people, 1,899 sites and 128 detailed
rigs took 9.384/12.939 ms mean/p99 over 1,067 frames at 1440p.
Game, render and GPU means were 8.110, 6.352 and 6.793 ms.
The process used 3,684.8 MiB resident. The same population needs
testing on denser streets and in different light.

## Reading the thatch from above

[Before](M3SheavesBefore.jpg) · [After](M3Sheaves.jpg) ·
[Two people laying the covering](M3ReedWork.jpg)

The village crops show the same 1,540 × 952 pixels at dawn on day
1,195 of seed 7. Look along the sunlit side of the large foreground
roof. Its fibres and overlapping folds used to fade together. A first
pass gave every house dark concentric rings. The final pass breaks up
those shadows and keeps the broad sheaves visible longer. The folds
use the slant and pitch of the actual roof. The observer checks the
material circumference and slant against the submitted geometry.
The kernel still specifies the design. Twelve folds are built into
this particular covering mesh.

The observer checked 122 whole cones, 100 profiles, 104 pitches and
17 eave heights. Within 40 m of the camera target there were 37
occupied buildings with 110 residents. The RTX 4070 Ti at 1440p
took 6.779/8.510 ms mean/p99 before and 6.788/8.539 ms over 1,474
frames after, with GPU means of 6.318 and 6.325 ms. These are short
runs with 528 people. Ground between houses still looks bare, and
nearly all homes have the same silhouette.

On seed 2 the scale check covered 2,540 wedges. At site 3238 residents
126 and 1543 worked together 72 cm apart. The two-person trace
reported no drift. Use the same live roof run and village commands
as below. The frozen three-distance Village check and Smoke passed
in the same package. Local logs are in
`recordings/m3-large-settlement/bundle167-*.log`.

## The crowd beyond the first row

[Before](M3CrowdDyeBefore.jpg) · [After](M3CrowdDye.jpg) ·
[Wider view](M3CrowdFrame.jpg)

Look between the posts in the top half of both crops. These are
the same 940 × 316 pixels from two live seed 2 runs at 06:22 on
March 31. The people move between samples. The row of blue cylinders
now shows shaded tunics, chins and hair. The seated people at the
bottom use the close rig. The scene is still much flatter and more
sparsely planted than the README valley. Long limbs, rigid shoulders
and a hard change of silhouette remain visible.

The lightweight figure costs 360 triangles across six instances.
The furthest group keeps just the torso. All three pools use the
existing resident colours and omit repeated uploads when the ordered
values match. The packaged probe checked 10,024 torso dyes, 7,134
lightweight heads and 28,536 associated limbs. Another 128 residents
had detailed faces. The first trial failed on the second lightweight
head. Using a single compiled path for the age blend and appearance
key passed the exact comparison. The revised probe identifies the
resident and reports both sets of values on failure.

| Live view at 1440p | Previous mean / p99 ms | Revised mean / p99 ms | Revised GPU mean ms |
| --- | ---: | ---: | ---: |
| Seed 2, 10,024 people | 9.430 / 14.199 | 9.382 / 13.242 | 6.747 |
| Seed 7, 528 people | 6.810 / 8.514 | 6.754 / 8.446 | 6.301 |

These are individual short 1× runs without frame recording. The
differences are too small to infer a speedup. The second view had
37 occupied homes and 110 people within 40 m. The probe matched 378
lightweight heads and 1,512 limbs there. It does not measure the
visibility of a change of detail as the camera crosses the cutoff.

Reproduce the two views and the frozen terrain transition with the
staged Windows package and the existing local saves.

```powershell
$base='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$base/shade165-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; ValidateCrowdActions=$true}
$live=@{Scenario='Actions'; LiveSnapshot=$true; LiveRate=1; ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 @run @live -Snapshot "$base/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
./tools/test-unreal.ps1 @run @live -Snapshot 'C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave' -FocusX 7012 -FocusY 2812 -Yaw 196 -Zoom 5400 -MinimumOccupiedHomes 20
./tools/test-unreal.ps1 @run -Scenario Village -Snapshot "$base/minimum-long485/g0000000001-manual.tcesave" -FreezeSnapshot -FocusX 721.28 -FocusY 4678.38 -Zoom 1200 -Yaw 90 -ValidateCrowdLod
```

## Watching a meal

[Watch the meal](M3RelaxedMeal.mp4) · [Before](M3RelaxedMealBefore.jpg) ·
[After](M3RelaxedMeal.jpg) · [Daylight before](M3RelaxedGazeBefore.jpg) ·
[Daylight after](M3RelaxedGaze.jpg)

Watch resident 1363 at minute 783,722. The fingertips pass the lips
at 6.749 and 6.770 s in the two runs. The gaze follows the hand down
and returns twice. The closer upper lid reduces the fixed stare.
The film uses 113 captured frames from 5.004 through 10.995 s, cropped
to 960 × 1056 at recorded times and encoded at 30 fps. Capture averaged
53.131 ms. The hand is empty. There is no visible portion of food.

In the morning light on resident 437, look for the finer hair near
the temple. A black notch remains near the part. The geometric
hairline check improved from 0.0244 to 0.0131 cm maximum error against
the forehead curve. It does not catch that shading defect. The head
still has 5,976 triangles. At 256 appearance keys, Blender measured
0.019 cm minimum overlap on closure and 0.202 cm minimum open clearance
at sampled points across the two eyes.

## Carrying fifteen litres

[Watch Brannoc return](M3HideLoad.mp4) · [Before](M3HideLoadBefore.jpg) ·
[After](M3HideLoad.jpg)

Compare 19.532 and 19.524 s of the [same approach](#bringing-water-home)
at minute 783,723. Follow the stitched seam as the vessel turns in the
light and look below the hands. The strip of trim that disappeared into
the tunic now shares its surface. The elbow is rounder. A crease remains
where the two rigid parts meet, especially under the sleeve. The film
uses 108 frames from 18.005 to 23.940 s at their recorded times, cropped
to 1112 × 1192 and encoded at 30 fps. Capture averaged 55.068 ms.

The kernel reported 15 L for trip 9017546 to building 2117. The observer
showed water on 750 of 750 inbound samples and zero of 94 on the way
out. Both palms met their grip targets to within 0.001 cm. Multiplying
the volume of the closed mesh by its rendered scales gave an estimated
15.000 L. This ignores the thickness of the hide, assumes adult stature
and caps the depth and height for clearance. The stopper, binding and
leather are illustrative. The kernel owns the delivery.

The two 304-triangle limb meshes now share an elbow radius of about
3.4 cm. The Blender check samples both profiles at arm and leg scales.
The smallest dot product of the imported normal with the expected
radial direction was 0.9895. No extra draw group or actor was needed.

## A walk with water

[Watch the walk](M3StrideHem.mp4) · [Before](M3StrideHemBefore.jpg) ·
[After](M3StrideHem.jpg)

Follow [Brannoc's morning delivery](#bringing-water-home) at minute
783,723. Compare 19.521 and 19.532 s, just as the forward leg raises
the tunic. Its edge now slides down the thigh. The belt stays fixed.
The film uses 106 frames at their recorded times from 18.008 through
23.974 s, cropped to 1112 × 1192 and encoded at 30 fps. Capturing
frames took 56.376 ms on average.

At doorway 2117 the observer saw 15 L in the carrier's hands on all
751 inbound samples and none on 94 outbound samples. The palm error
was below 0.001 cm. The thigh angles reached 0.647 and 0.652 radians
on the two trips and matched the tunic inputs to six decimal places.

The offline check samples 96 trim and body points in 105 stride poses
up to 0.68 radians. The high point went from 1.045 cm above the hip to
3.982 cm below it. The smallest distance from the two nominal thigh
axes stayed at 9.601 cm. At bends through 1.6 radians peak travel was
24.095 cm inside the 28 cm material bound. These tests cover sampled
vertices with upright hips. The separate trim still cuts into the
body fabric in places. Watch for this above the trailing leg.

## Looking across the village

[Watch Brannoc carry water](M3DaylightSkin.mp4) ·
[Morning light before](M3Temple.jpg) · [After](M3DaylightSkin.jpg) ·
[Meal before](M3Wrist.jpg) · [After](M3Knuckles.jpg)

Run the [water trip](#bringing-water-home) and [morning meal](#hands-in-motion)
in the packaged observer. Follow residents 437 and 1363 at minute 783,722.
The first frame of the walk is at 18.001 s. The 1112 × 1192 film keeps the
timing of 109 captured frames through 23.954 s, encoded at 30 fps. Writing
frames averaged 54.736 ms. Compare meal frame 36 at 6.748 and 6.747 s.
The finger roots blend into the palm through the bend. The gaze returned
twice and the maximum lip target gap was 1.386 cm over 170 contacts.

The corneas catch daylight more evenly. The first raised locks produced
black streaks, so their bases now sit deeper in the scalp. Across 256
appearance keys, all 16 locks kept contact. The greatest measured outward
distance at a vertex was 3.59 mm. Blender checked 44 grips on each side.
Minimum projected area relative to the rotated rest triangle was 0.402.
The same 5,976 triangles per head and 576 per hand serve both scenes.

The detailed rigs share skin lighting and a stable presentation key.
The walk, doorway and meal probes matched every skin channel for 128
nearby residents. Distant figures still use simpler materials. There is
a small notch near the part, the wrist silhouette still changes abruptly
and the water vessel stays rigid. Watch the tunic lift as the foot swings.
These original meshes remain well short of the natural hair, skin and
movement in the [character reference](https://www.rockstargames.com/VI/media/screenshots).
The wide settlement still lacks the landscape depth of the README concept.

## Reaching for a bite

[Watch the reach](M3Wrist.mp4) · [Before](M3WristBefore.jpg) · [After](M3Wrist.jpg)

Run the [morning meal](#hands-in-motion). Compare the underside of
resident 1363's hand in frame 36 at 6.749 and 6.748 seconds, minute
783,722. When the palm turns toward the mouth, the heel of the hand
now follows the forearm. Both palm contacts and the finger targets
remain fixed in grip space. The pointed edge is less prominent.
A change in shading at the wrist and angular knuckles remain visible.

The 1112 × 1192 clip uses 114 captured frames from 5.005 to 10.958 s
at 0.25×, encoded at 30 fps with the recorded timing. Capture cost
52.303 ms per frame on average. The gaze returned twice, with 171
contacts and a maximum gap of 1.386 cm to the lip target. The
[water delivery](#bringing-water-home) kept zero measured offset at
the palm with 15 L in the carrier's hands.

The shader pulls the wrist in the hand's local XY plane by at most
1.75 cm. The packaged check reads those two channels back on each
hand and checks both forearm endpoints. The Blender check tests
the triangles on each palm at full pull in 32 directions. The
minimum projected area ratio was 0.731 on each side. These checks
cannot exclude every intersection between the two surfaces.

## Across the shoulders

[Watch the walk](M3Yoke.mp4) · [Before](M3Temple.jpg) · [After](M3Yoke.jpg)

Replay [Brannoc's delivery](#bringing-water-home). At minute 783,722
compare the seam on the left of the picture. The tunic used to end
about 2 cm short of the drawn shoulder centre at 51.8 cm above the hip.
The new yoke spans both centres on the upright rig. The collar and
sleeves now use different folds even where their radii match. The
1,188-triangle shirt keeps the same pivot and instance count.

The recording uses 108 original frames from 18.001 to 23.962 s,
cropped to 1112 × 1192 and timed at 30 fps. Writing the frames cost
55.294 ms on average. The probe checked 256 sleeve transforms, with
a maximum pull of 1.4 cm. The [meal replay](#hands-in-motion) still
reached the lips within 1.386 cm over 170 contacts. The yoke now
meets the moving arm more closely, but the seam can still form a
notch when the shoulder rotates. The hand and forearm also meet
at a sharp angle. The shader adds stationary cloth folds. It does
not simulate fabric tension or ownership.

## The last strides

[Watch resident 1363 eat](M3Temple.mp4) · [Side light](M3TempleMeal.jpg) ·
[Brannoc before](M3TempleBefore.jpg) · [Brannoc after](M3Temple.jpg)

Follow the [water trip](#bringing-water-home) in Willowstead. Compare
the same view of resident 437 at minute 783,722, at 18.002 and 18.000 s.
The scalp and the skin now agree on the temple after import reflects Y.
Look at the fine hairs above the brow, the lower lid and the point where
the lips meet. The old lower rim reflected light like the underside of
a tube. Its 42 exposed vertices now follow the slope of the socket.
The nose varies in breadth, height and depth independently of hair
colour. Across 256 face keys the tip spans 3.06 mm in depth and 5.54 mm
in height. The minimum projected area ratio was 0.343 in the sampled
jaw poses. Blender found 5,976 triangles, 16 attached locks and at
least 0.19 mm of overlap on a blink.

The glance is tied to distance from the door, with the turn and work
target taking precedence. On entry through 2117 the observer saw 207
approach and 321 recovery samples. On departure it saw 23 and 26.
The vertical iris offset reached −0.24 cm and returned to zero in
each direction. These are the submitted instance values. The 15 L
waterskin appeared on all 757 inbound samples and none of the 95
outbound ones. The arm swing check now uses the measured shoulder span.
Twist reached ±2° loaded and ±8° empty.

The [meal setup](#hands-in-motion) at 0.25× yielded 112 frames at
5.005–10.995 s, cropped to 1112 × 1192 and encoded at 30 fps using
the recorded intervals. The eyes returned twice to the lowered hand.
The gap to the mouth target peaked at 1.386 cm over 171 contact samples.
Recording averaged 53.598 ms per frame. No specific food mesh was
inferred. The bright streaks over the ear, straight neck and rounded
sleeve caps remain conspicuous against the
[character references](https://www.rockstargames.com/VI/media/screenshots).
The background still lacks the depth and variety of the README concept.

## A second trip

[Watch Brannoc carry water](M3Travel.mp4) ·
[Before](M3TravelBefore.jpg) · [After](M3Travel.jpg)

The well trip from [Bringing water home](#bringing-water-home)
now uses the same shoulder positions whether the hands are full or
empty. The arms solve to the grip from 19.5 cm either side of the
spine, 47 cm above the hip. The walking head pivot sits 68 cm above
the hip and 1.8 cm forward. Compare the gap under the jaw and the
slope from collar to sleeve at minute 783,723. Both stills use the
same lens, crop and yaw. The second is from 19.987 s, the first
from 20.012 s. The recording covers 107 frames from 18.001 to 23.976 s
at 0.1×. Writing those frames took 55.950 ms per frame on average.

At [the end of the thatch trip](M3Handoff.jpg), Belo and the
firewood carrier reach the household's plot. Compare the
[earlier collision](M3HandoffBefore.jpg). Run the
[gathering replay](#gathering-together) from the same save. The
kernel reports a shared destination. One carrier starts building
and Belo leaves on another trip. There is no visible dwelling yet.
An empty claim supplies up to nine places. An active work contact
takes precedence. The observer checks ground height, plot bounds,
water, fields and earthworks before reserving space. The first
progress or rendered parts retire this arrangement.

The two plot images are from kernel minute 85,581, at 13.562 and
13.559 s. The seed 3 test measured a minimum 134 cm between tunic
centres on the patches and along the shared haul. On the claim it
compared 475 pairs, including 120 loaded arrivals. A snapshot can
skip the first 50 m of the outgoing trip. The probe additionally
evaluated the same walker function at half-metre intervals along
the first 6 m of the path against stationary residents' rendered
positions. Across these 312 checks and the live plot samples the
minimum was 128.03 cm. The first six metres are sampled from the
route. Only the live samples use two rendered tunics. Body spacing does not guarantee
limb clearance or prevent a jump at high simulation speed.

At entrance 2103 the three crossings cleared the roof by at least
5.92 cm. The passing test found 16.51 cm minimum arm separation
and 24.06 cm for cargo using swept boxes. At 2117 the 15 L load
appeared in all 755 inbound samples and none of the 94 outbound
samples. The two shoulder sockets measured within 0.1 cm of the
seams and the palm targets matched the load. The open doorway
showed a maximum head drop of 2.85 cm.

Against the [GTA VI gallery](https://www.rockstargames.com/VI/media/screenshots)
the eyes still look fixed and the solid hair edge, faceted elbows
and smooth skin give away the rig. The cuff still moves as a unit
and the short tunic leaves the thighs bare. The README river scene
has richer ground cover and stronger atmospheric depth. These are
live worlds at different levels of development. Building density
by itself would be a poor test of that difference.

## Gathering together

[Watch six seconds of the seed 3 morning](M3Gatherers.mp4). At
minute 85,575 several people work at the same patch centre. Look
past the foreground resident for the people bent over in the grass.
At minute 85,579 the thatch and firewood carriers share a route home.

| Kernel minute | Before | With spacing |
| --- | --- | --- |
| 85,575 | [Patch](M3GatherersBefore.jpg) | [Patch](M3Gatherers.jpg) |
| 85,579 | [Haul](M3HaulBefore.jpg) | [Haul](M3Haul.jpg) |

```powershell
$save = (Resolve-Path 'recordings/m3-actions/seed3/building/g0000000001-manual.tcesave').Path
./tools/test-unreal.ps1 -Scenario Actions -PackageDirectory $windows -Snapshot $save -LiveSnapshot -LiveRate 1 -Zoom 650 -Yaw 160 -FocusPerson 10 -CloseFace -RecordFrames -CaptureStart 9 -CaptureSeconds 6 -Require1440p -RequireHarvestSpacing -ValidateCrowdContact
```

With `10d31eb0`, 19 workers across shared patches yielded 215,738
pair comparisons and 209 comparisons of loaded walkers on identical
timed routes. The minimum distance between tunic centres was 134 cm
in both phases. These measurements cover detailed residents. They
exclude the last 18 m of the walk. The two carriers merge at the
unbuilt dwelling about 4.5 s into this clip, where the first version
releases the offset. A passing patch test alone misses that defect.

The 1.34 m pitch leaves room to bend. The search stops at 46% of a
cell or 5.7 m, whichever is smaller. A plot, steep ground, water or
a large group can leave people without a place. The offset is local
to this observer and expires on a changed route or reload. It has no
effect on travel time or yield. This is a close camera crop of 107
frames over 5.92 s at 1440p. Capture averaged 55.663 ms per frame.

## Bringing water home

[Watch the delivery](M3Cargo.mp4) · [Old framing](M3CargoBefore.jpg) ·
[Mirrored hands](M3CargoMirror.jpg) · [Corrected grip](M3Cargo.jpg)

Brannoc's household was short of water. At 05:56 he chose the well
beside the house. Follow resident 437 in Willowstead as he walks back.
Press P when following to see the portrait lens ease back to include
the load. The three stills are from minute 783723, within 0.05 s of
each other on the replay clock. In the middle image the thumbs point
down. Unreal's FBX import reflected local Y. Both hands now compensate
at source. The importer checks the actual vertices against the same
eleven points per hand that locate the thumb, palm and finger pads.
See the [corrected reach during a meal](M3CargoMeal.jpg) at 6.846 s.
The previous hand clip predates the import correction.

The 1112 × 1192 clip preserves the times of 107 frames from 18.006
to 23.954 seconds, running the simulation at 0.1×. Recording averaged
55.693 ms. Use the [portrait setup](#residents-at-arms-length) with
the current local package, then run

```powershell
$opts.LiveRate = .1
./tools/test-unreal.ps1 @opts -Zoom 650 -FocusPerson 437 -CloseFace -Yaw 160 -RecordFrames -CaptureStart 18 -CaptureSeconds 6
./tools/test-unreal.ps1 @opts -Zoom 600 -Entrance 2117 -ExpectedEave Open -RequireTurn -RequireDeliveryResident 437 -ValidateBuildingBatches -RecordFrames -CaptureStart 25
$opts.LiveRate = .25
./tools/test-unreal.ps1 @opts -Zoom 600 -Entrance 2103 -ExpectedEave Duck -RequirePassing -RequireTurn -ValidateCrowdContact -ValidateBuildingBatches
```

At 2117 the separate doorway run read a 15 L skin in all 756
samples of trip 9017546 and no cargo in 95 samples of 9017609.
Both palm planes hit the nominal grips within 0.1 cm. Those are
rig targets, not measurements of every skin vertex. At 2103 the
other resident passed a carrier under a low eave. Minimum swept
box separation was 14.39 cm for the arms and 23.87 cm for cargo.

[Dorran's firewood](M3CargoWood.jpg) comes from a second live world.
Use the same portrait command with resident 1014, capture start 6
and `recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave`.
The inspector showed 10 kg. The sticks still show through parts of
the binding. A separate seed 3 thatch run exposed overlapping people
at a shared gather point, despite passing the previous action checks.

The observer uses three instance pools. Water appears as a tied
skin, timber and firewood as bound sticks and other goods as a
wrapped load. The kernel identifies the contents. Container shape,
mass-based width and stitching are illustrative. A mixed load shows
only the heavier part. The load still appears when the kernel reports
it. There is no hand-to-hand transfer. The neck looks long, the hair
edge is hard and the shoulder caps and elbows look detached from a
continuous body. Ground cover is still sparse compared with the
README's river settlement.

## Hands in motion

[Watch 1363 eat](M3Grip.mp4) · [Before](M3GripBefore.jpg) · [After](M3Grip.jpg)

Compare frame 37 from the two [meal runs](#a-closer-look-at-a-meal)
at minute 783722. Side light now travels around the curled fingertips.
The ring and little fingers fold in farther as the thumb swings across.
The middle fingertip still follows the target at the lips. The meal
doesn't identify an item in the hand. The thumb root still has a
visible seam and the silhouette at the knuckles looks angular.

The clip uses 113 timed frames from 5.000 to 10.971 seconds at 0.25×
simulation speed, cropped to 1112 × 1056. Recording averaged 52.905 ms.
The largest measured gap was 1.386 cm over 171 contact samples. That
measures the animated target, not pixel coverage. In separate runs
the stone stayed in reach for 2,405 samples, the roof pair worked
together for 2,069 samples and the field hand gap peaked at 0.090 cm.

Both Blender hands have 300 vertices and 576 triangles each. The
first pass inverted a triangle on the left at strong grip. After
adjusting the bends, the minimum projected area ratios were 0.3242
and 0.3795 across 44 sampled grips. This catches local foldovers.
It cannot exclude all intersections between fingers.

## Faces in light and shade

[Watch the turn](M3Skin.mp4) · [Before](M3Expression.jpg) ·
[After](M3Skin.jpg) · [In profile](M3Skin1543.jpg) ·
[In shade](M3Skin126.jpg) · [During a bite](M3SkinMeal.jpg)

At minute 783722 the light used to reveal regular bands across
1365's cheek. Irregular skin colour, pores and separate beard grain
now follow the head in rest space. Unreal diffuses light through a
shared profile on the face and neck. The mask reduces that effect
over brows, sockets, mouth and stubble. The ears have more diffusion.
The packaged probe checks the actual material on both instance pools.
There are still 128 detailed rigs and 5,960 triangles per head.

Use [the turn command](#looking-into-a-turn) on the expression and
skin builds, then run the following with Pillow installed. Each
argument is the evidence directory printed by the corresponding test.

```powershell
python tools/check-portrait-surface.py $expressionRun $skinRun
```

The script checks the snapshot, camera, simulation minute and four
original 1440p frames. It measures median RMS difference from a
1.5-pixel Gaussian blur in three small patches. The cheek went from
1.273 to 0.363 in a first pass that erased stubble. The next pass
overshot at 2.110 and failed the contrast check. Lowering pore relief
and varying the strength of freckles brought it to 1.404. Eye and lip
contrast changed from 13.778 and 8.427 to 13.951 and 7.981. This is
a local regression check, not a measure of photographic realism.

The 0.125× video preserves the timing of 125 captures from 13.003 to
19.974 seconds, cropped to 1112 × 1056. Capture averaged 55.860 ms.
The separate meal had 169 contact samples and a 1.386 cm peak gap.
The skin looks less regular through the turn. The hard hair outline,
flat lower lids, long neck and angular finger joints still give away
the rig against the [character references](#a-closer-look-at-a-meal).

## A closer look at a meal

[Watch 1363 eat](M3Expression.mp4) · [Hand contact](M3ExpressionMeal.jpg) ·
[Previous turn](M3Faces.jpg) · [New turn](M3Expression.jpg) ·
[1543](M3Expression1543.jpg) · [126](M3Expression126.jpg)

The brow ridge now follows vertical gaze. Its inner end relaxes
during a blink. The mouth draws in and the cheeks move as the jaw
opens. The face key biases the two sides independently of which hand
is active. The eyes have radial iris detail, the lips pick up fine
highlights and the folds at the nose deepen in motion. No new pose
channel, actor or kernel state is involved.

The quarter-speed meal has 112 timed frames from 5.001 to 10.988
seconds at 1112 × 1056. Use the [close camera setup](#residents-at-arms-length)
with the current package and run

```powershell
./tools/test-unreal.ps1 @opts -Zoom 650 -CloseFace -FocusPerson 1363 -RequirePortraitMix -RequireBite -ValidateCrowdContact -RecordFrames -CaptureSeconds 6
```

There were 169 hand contact samples with a peak gap of 1.386 cm,
followed through a change of view. The empty hand remains visible.
The kernel debits a household's stores on meal resolution and
doesn't identify a food held during the bite. Carried cargo is a
separate state. The two turn frames compare 1365 at minute 783722.
In this recording 128 detailed residents had 98 shape keys and
128 distinct shape and hair pairs. Capture means were 53.554 ms
for the meal and 55.871 ms for the turn.

Blender checked 256 shape keys. The upper face test sampled five
gaze and closure states. The lower face test combined three ages,
two profile extremes and three jaw openings. The smallest projected
triangle retained 34.3% of its area after reducing brow travel.
Peak brow displacement was 0.339 cm, cheek and corner draw 0.326 cm
and upper lip drift 0.0036 cm. The reference for original character
detail is [Rockstar's GTA VI gallery](https://www.rockstargames.com/VI/media/screenshots).
The flat lower eyelids, rigid hair outline and even skin colour
remain conspicuous in the profiles.

## Watching roof work from the yard

[Through the roof](M3ScaffoldViewBefore.jpg) · [From the yard](M3ScaffoldViewAfter.jpg) ·
[Watch the corrected follow](M3ScaffoldView.mp4)

At minute 783766 both screenshots follow 126 with the same initial yaw
and zoom. The roof hid both workers for much of the old recording.
On a close follow of a round roof platform, Unreal now checks the work
direction and favours a view over the worker's shoulder when starting
on the wrong side. Turning manually takes priority until focus changes.
The boom drops as it retracts between buildings. This changes neither
the worker's position nor which roof wedges the kernel has installed.

The same replay now passed 3,988 platform checks against the working
eave and no head left the frame. The camera moved 0 cm at handoff.
The steepest pitch was 63.33° and the biggest pitch step 1.62°.
All 137 subsequent exterior samples cleared nearby trees and roofs.
This checks the projection of the uploaded head and a segment against
the working eave, not every possible foreground obstacle. The 180°
return, short 0° return, completed roof, ground, approach and smoke
also passed. Manual orbit still needs a direct input test. The clip
uses 374 timed frames from 29.001 to 54.966 seconds, cropped to
1512 × 1112. Capture averaged 69.396 ms. Both the worker silhouettes
and the sparse ground cover still stand out against the README targets.

```powershell
$pkg = 'D:/TCE-build-staging/5b7fa1771aee4c41ab181cdc598d81bd'
$save = 'C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 -PackageDirectory "$pkg/Windows" -Scenario Actions -Snapshot $save -Require1440p -LiveSnapshot -LiveRate 1 -Zoom 650 -FocusPerson 126 -Yaw 0 -RequirePartialReturn 3238 -RecordFrames -CaptureStart 29 -CaptureSeconds 26
```

## From thatching to breakfast

[Watch the crossing](M3RoofWalk.mp4) · [On the board](M3RoofWalkPair.jpg) ·
[Between roofs](M3RoofWalkGap.jpg) · [Threshold](M3RoofWalkEntry.jpg) ·
[Meal](M3RoofWalkInside.jpg)

At minute 783772 the kernel changed 126's activity from building to
eating at home. The position remained (744.94, 4646.56) with no trip.
Unreal already represented the short walk at 1×. It now bends the
arc between the working eave and nearby projected roof edges, keeping
the step off the platform and the final doorway approach straight.
The arc can move inward only as far as its own roof clearance allows.
This changes no simulated travel, labour or material cost.

The first normal-speed trace found 21 blocked views. With the same 0°
yaw and 29 s capture start the revised walk had zero blocked views
in 141 samples. This test starts on release. The camera can still
look through the wrong side of the roof before the walk begins.
The featured clip starts at 180°. An intermediate build
cleared the gap but still counted only seven indoor samples. In this
small room the standing ring left 48 cm to the wall. It now reserves
60 cm in round dwellings, with the 55 cm indoor test unchanged.
Resident 126 took a different space on the revised ring. The clip
shows the route from the board to that position. The clip probe
counted 145 outside samples, three in the doorway, 35 inside and 60
at the meal. All 148 exterior camera checks were clear. The crossing
read six installed wedges and five samples of open sky at the door.
The completed roof tests still require a real installed eave to be
cut away. At house 77 both the platform and ground returns passed.

The 1× clip uses all 392 timed captures, cropped to 1512 × 1112.
Recording averaged 63.65 ms per frame. The camera still pitches
steeply in the gap, the room is bare and dark, and the vegetation
and ground lack the fine detail and layering of the README concepts.
Only the local return to a meal at normal speed or slower is covered
here. The 2× construction view can still skip the transition.

```powershell
$pkg = 'D:/TCE-build-staging/0acc87dade7f45958bf513acfd9214d5'
$save = 'C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 -PackageDirectory "$pkg/Windows" -Scenario Actions -Snapshot $save -Require1440p -LiveSnapshot -LiveRate 1 -Zoom 650 -FocusPerson 126 -AdvanceBeforeActions 42 -Yaw 180 -RequirePartialReturn 3238 -RecordFrames -CaptureStart 5 -CaptureSeconds 25
```

## Faces in the morning crowd

[Turn and duck](M3Faces.mp4) · [Previous frame](M3Collar.jpg) ·
[New frame](M3Faces.jpg) · [Meal](M3FacesMeal.jpg) ·
[1543](M3Faces1543.jpg) · [126](M3Faces126.jpg)

Follow 1365 in Willowstead with the 0.125× command in
[Looking into a turn](#looking-into-a-turn). Both opening frames are
from minute 783722. The new clip uses 128 timed captures from 13.005
to 19.947 seconds cropped to 1112 × 1056. At the temple the locks used
to stand out as dark strokes. They now lie closer to the head and
share the scalp's shading direction. On 1543 the light still picks
out the sharp rim behind the ear. Hair still reads as a single mass
and the eyes, mouth and cheeks lack the subtle motion of a live face.

The 128 detailed instances in the turn had 97 different lower face
keys and 128 distinct face and hair key pairs. This measures shader
inputs, not how many people a viewer could distinguish. The age
channel matched the observed ages at log precision. The mesh still
uses 5,960 triangles and one material. In Blender, across 256 keys,
three ages, two profiles and both jaw positions, the smallest
projected triangle retained 72.8% of its original area. Upper lip
movement from the extra deformation peaked at 0.0036 cm. All 16
locks intersected the cap and retained their exported normals.
In the separate 0.25× meal the probe counted 186 contact samples
for 1363 with a maximum measured gap of 1.386 cm. Recorded runs
averaged 54.31 ms for the turn and 53.27 ms for the meal. Use the
uncaptured test below for performance comparisons.

## A blink at the doorway

[Watch the turn](M3Collar.mp4) · [Before](M3CollarBefore.jpg) ·
[After](M3Collar.jpg) · [Blink](M3CollarBlink.jpg) ·
[Under the eave](M3CollarTurn.jpg) · [A separate meal](M3CollarMeal.jpg)

Follow 1365 in Willowstead with the 0.125× command in
[Looking into a turn](#looking-into-a-turn). The two opening stills
match at 13.001 s, kernel minute 783722. The seven-second clip uses
123 timed captures from 13.001 to 19.943 s. At 3.08 s the lids meet
over the iris. At 4.32 s the resident bends under the eave. Recording
cost 56.53 ms per frame on average. Use uncaptured runs for profiling.

The tunic folds back inside the neck. A shaped throat shares 55% of
the turn measured around the tilted neck. The first build used a
rotation blend that missed by 5.36° for a sleeper. Projecting the
directions first gave 0.0000° residual at log precision across 128
detailed residents in the turn check, with a peak twist of 43.857°.

A shared lid curve controls the visible eye surface and both lid strips.
The first pass left only 0.49 mm of open clearance near the corners
during a downward glance. The tapered strips now give 2.16 mm minimum
open clearance and 0.19 mm minimum overlap on closure in the Blender
check across 256 appearance keys. These are vertical measurements at
seven stations per eye. Frame 59 still shows a double line and the
fringe has sharp corners. The faces need more expression and variation
to approach the reference.

The intermediate meal run measured a 0.186 cm support discrepancy
somewhere in the crowd. That build did not log the offending ID.
The probe missed local steps by idle people making room. Check the
planted sole during their walk, then the fitted hip during the final
blend. Retain the 0.15 cm limit and log mismatches by person. The new
meal and passing runs both measured 0.000 cm at log precision with
24 collision traces each. At door 2103 the waiting neighbour moved
105 cm over 317 samples and trip 9017597 cleared the eave by 5.85 cm.
The exact cause of the earlier reading remains unconfirmed.

## Four residents in morning light

[Watch the meal and turn](M3Crown.mp4). Compare the hair in the same
Willowstead inspections before and after the change.

| Resident | Earlier | Revised |
|---|---|---|
| 1363, meal | [Front](M3Cheek.jpg) | [Swept part](M3Crown.jpg) |
| 1365, entrance | [Front](M3Cheek1365.jpg) | [Sunlight](M3Crown1365.jpg) |
| 126, roof | [Side](M3Cheek126.jpg) | [Shorter crown](M3Crown126.jpg) |
| 1543, roof | [Side](M3Cheek1543.jpg) | [Temple](M3Crown1543.jpg) |

The camera follows a real resident. Repeat the four close views below
at 0.25× with the same local save. The clip uses 113 frames over 5.97 s
with times from the capture log. The first frame matches the previous
meal at 5.004 s, kernel minute 783721.

The first short cut exposed skin through the crown of 126 even though
the framing test passed. The rejected `sweep123` cook lowered hair too
far over the brow. The revision preserves depth there. The Blender
check evaluates all 256 appearance values against the upper skull from
7.5 cm above the pivot, checking triangle intersections and casting rays
through vertices and face centres. The smallest sampled vertical gap was
0.217 cm and crown heights ranged from 12.255 to 13.404 cm. The check
approximates the vertex shader in Python. Inspect the lower rim separately.

The shared head remains at 5,960 triangles and one material. The shorter
cut and part are easier to distinguish but the fringe is still angular.
The hair moves rigidly with the skull. The eye surfaces and neck transitions
also need work to approach cinematic close views.

## Looking into a turn

[Watch the approach](M3TurnGaze.mp4) · [Before](M3TurnGazeStart.jpg) ·
[Turning](M3TurnGaze.jpg) · [Settling](M3TurnGazeEnd.jpg)

Follow 1365 around 2.4 seconds into the seven-second clip. The eyes
shift toward the new heading and ease back toward the middle before
the steps finish. The head already followed the fitted path. Previously
the irises remained centred during the pivot. The turn clock now drives
the existing lateral iris channel while the hands have no gaze target.
This adds no route, decision or saved state.

The clip is a 1112 × 1056 crop of 128 timed frames at 0.125×. It
shows the pivot, duck and shadow change. The hairline still has a hard
sawtooth edge in sun and the neck is too cylindrical. In a separate
0.25× entrance run with `-RequireTurn`, instance readback gave

| Resident | Trip | Turn | Early iris offset along turn | Late absolute offset |
|---|---|---:|---:|---:|
| 1363 | 9017561 | −108.46° | 0.2700 cm | 0.0000 cm |
| 1365 | 9017571 | −71.94° | 0.2446 cm | 0.0000 cm |
| 1365 | 9017597 | −180.00° | 0.2700 cm | 0.0000 cm |

All three were left turns. At entrance 2117 the 0.1× run
(`glance122-right.log`) also caught 437 turning right by 71.57°
on trip 9017546. It measured 0.2433 cm early and 0.0000 late over
64 early and 21 late samples, with no reversal. The return trip
9017609 turned −180° and measured 0.2700 cm and 0.0000 cm.
Repeat with `$opts` from the close views below and override its rate.

```powershell
$opts.LiveRate = .25
./tools/test-unreal.ps1 @opts -Zoom 600 -Entrance 2103 -ValidateCrowdContact -RequirePassing -RequireTurn -ExpectedEave Duck -ValidateBuildingBatches
$opts.LiveRate = .1
./tools/test-unreal.ps1 @opts -Zoom 600 -Entrance 2117 -ExpectedEave Open -RequireTurn -RequireDeliveryResident 437 -RecordFrames -CaptureStart 25 -ValidateBuildingBatches
$opts.LiveRate = .125
./tools/test-unreal.ps1 @opts -Zoom 650 -CloseFace -FocusPerson 1365 -RequirePortraitMix -RecordFrames -CaptureStart 13 -CaptureSeconds 7
```

## A face in profile

[Six seconds of the meal and turn](M3Cheek.mp4) ·
[Earlier client](M3CheekBefore.jpg) · [Revised face](M3Cheek.jpg) ·
[Side view](M3CheekProfile.jpg) · [Daylight](M3CheekDaylight.jpg)

Also compare [1365](M3Cheek1365.jpg), [1543](M3Cheek1543.jpg) and
[126](M3Cheek126.jpg) in the same settlement. The jaw, nose, hairline
and facial hair vary, but all three share a conspicuous rounded crown.

The first two stills are the same resident (1363), camera and instant
at 5.004 seconds, kernel minute 783721. The cut under the nose now
continues into the upper lip. The cheek narrows below the cheekbone
and the chin projects more clearly in profile. Two extra rings in the
face replace the separate inserts. Each hollow measures 0.298 cm
behind the line from the centre to the outside of the wing in the
imported FBX. The head dropped from 5,976 to 5,960 triangles in one slot.

The clip uses 110 frames from the packaged 1440p turn, cropped to
1112 × 1056 with elapsed times from the log. Repeat the Willowstead
`-CloseFace -FocusPerson 1363 -RequireBite` run below at quarter speed.
There were 189 contact samples, 249 lowered samples and two returns
of the gaze. The lip gap probe measures the hand against its existing
reference, not contact with every triangle. Compare the upper lip in
motion and the sharp edge over the temple. The profile reads better,
but the frozen hair, small range of face shapes and glassy eye still
fall well short of the reference.

## The occupied roof seam

[Watch 16 seconds at 2×](M3OccupiedSeam.mp4) ·
[Before the advance](M3OccupiedSeam.jpg) · [After](M3OccupiedSeamAfter.jpg) ·
[Old client at the same minute](M3OccupiedSeamOld.jpg)

Watch the left worker at 6.6 seconds. At kernel minute 783772 the
installed covering at 3238 grew from five wedges to six. The old client
rotated the occupied scaffold by 22.5° with the advancing edge. Frames
116 and 117 of the new capture show the additional thatch and the same
footing. The client matches the two existing panels across batch rebuilds
while a crew member remains at the site. Clearance and reach checks still
apply. There is no extra construction credit, simulated journey or save field.

`-RequireOccupiedSeam` checks adjacent engine frames by resident ID,
reads both feet and the board from their rendered instances and requires
both installed neighbours. Builder 1543 had 0.000 cm measured drift
(limit 0.1 cm) in this one transition. The video uses the timing of 237
captured frames, cropped to 820 × 760. Builder 126 still leaves abruptly.
The empty staging can move on a subsequent rebuild. The far bank of the
roof and sparsely covered yard still lack detail against the README concepts.

Reuse the local snapshot and pass the current staged Windows package
via `-PackageDirectory` for a staged client.

```powershell
$save = 'C:/TCE/recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave'
tools/test-unreal.ps1 -Scenario Actions -Snapshot $save -Require1440p -CheckYards -FocusX 744.94 -FocusY 4646.56 -InspectSite 3238 -Yaw 180 -SiteZoom 1200 -LiveSnapshot -LiveRate 2 -RequireSectorAdvance -RequireOccupiedSeam -RecordFrames -CaptureStart 10 -CaptureSeconds 16
```

## A glance over the hand

[Six seconds of live play](M3Sidelight.mp4) ·
[Earlier bite](M3SidelightBefore.jpg) · [Revised bite](M3Sidelight.jpg) ·
[Profile](M3SidelightProfile.jpg)

Watch Fiora (1363) while the left hand approaches the lips. Looking
straight at the wrist throughout the bite held the eyes near their
limit. The eyes now ease forward before the hand reaches the mouth
and turn down again as it leaves. The lead uses the existing gesture
phase and stops with the pose clock. The kernel decides when eating
starts and ends. Gaze is presentation and says nothing about intent.

The comparison uses the same Willowstead save and the same camera
at quarter speed. The 1112 × 1056 video uses 112 frames timed from the
capture log, from kernel minute 783721 through 783724. The new
`-RequireBite` check reads the vertical iris displacement at full grip
and again on the first lowered sample after contact. The maximum
absolute offset at contact was 0.0262 cm. The probe saw two returns, reaching −0.2600 cm. The
fingertip stayed within 1.386 cm of the nominal target at full curl.
Repeat with the [meal command](#where-people-look).

The ear is one closed shell. Blender checks where it joins the head
and probes the outer rim and hollow on both sides. The hairline uses
a separate range in the existing UVs. Fine fibres fade sooner than
large locks. The new head has 5,976 triangles, one material and the
same eight instance channels. The first revision had bright flecks
even on dark hair and a pointed overhang behind the ear. The new
profile turns into the neck more smoothly. Side lighting still shows
an angular temple and some rigid strands. Compare with the original
character quality target in the current checkpoint.

## The orbital ridge

[Before](M3BrowBefore.jpg) · [After](M3BrowAfter.jpg) ·
[Turn before fitting the lids](M3BrowSun.jpg) · [Turn after](M3BrowTurn.jpg) ·
[Watch the meal and walk](M3BrowMotion.mp4)

Compare the beginning of the same meal at 0.25× with the same camera.
Fiora looks at the rising hand, chews and turns into sunlight. The
brows taper over the forehead. Their height, density and greying use
the existing appearance inputs. The rims share the bridge movement.
Eye reflections use the light in the scene. The head still uses one
material, with 5,916 triangles in place of 5,948. All artwork is original.

The turn exposed an issue hard to see from the front. The far lid
projected beyond the cheek. An intermediate revision buried too much
of the eye. The Blender check now measures the exported eyes and lids
against the face. The outermost point at each lid end sits at least
1.1 mm inside the face at rest. Each opening exposes samples over
9 mm either side of centre. These are mesh checks before the vertex
shader moves the face. Check the rendered turn as well.

The 1112 × 1056 crop uses 113 live captures from minutes 783721 to
783724, timed from the logs. The recorded view averaged 53.09 ms per
frame including readback. The unrecorded settlement test has different
costs. See [Where people look](#where-people-look) to run the meal.
The probe saw 189 contacts, 252 lowered samples and a peak gap of
1.386 cm from the nominal mouth target. It does not measure eye contact.

In the sunlit turn the far lid now stays inside the face outline. The
brows no longer stand away from the forehead. Compare the edge of the
hair, the smooth ears and the fixed look after the bite with the target
for close shots. They still look artificial. The concept landscapes
also have richer planting and softer transitions to the settlement.

## The shoulder in motion

[Before](M3SleeveOld.jpg) · [After](M3SleeveNew.jpg) ·
[Meal and walk](M3SleeveMotion.mp4) · [Stone](M3SleeveMaker.jpg) ·
[Roof](M3SleeveRoof.jpg)

Fiora (1363) eats and leaves in the 1,709-person Willowstead save.
Compare the same camera at the beginning of the meal. The flat ledge
across the shoulders is gone. The collar follows the sloping cloth
instead of a separate surface poking through. The video uses 109 live
captures at 0.25× from minute 783721 through 783724, cropped to
1600 × 1224 and timed from the capture log.

A first pass passed the arm probe yet exposed skin during the walk.
The new Blender test samples the exported upper arm against the
inscribed sleeve radius, allowing for the pull. It found 6.45 mm of
clearance at the standard width and 5.88 mm in the narrower workshop
pose. The packaged probe checks the instance data, shoulder pivot and
cuff against the actual arm. It cannot prove pixel coverage. Check the
transition in sunlight as well. The sleeves still bunch at the top,
the wrist shows a join and the regular weave remains visible up close.

In the workshop Arrel kept contact with the 300 g core across 2,435
samples. Hesta and Iver shared roof 3238 over 2,084 samples with a
2.96 cm arm margin. Unladen walkers use lower shoulder sockets.
Carrying poses retain their reach. Two residents passed at door 2103.
The test at 2368 also saw resident 72 rise. These are client changes
to the detailed tier. The kernel still determines the activity.

## The working hand

[Watch the turn](M3ThumbMotion.mp4) · [Before](M3GazeReach.jpg) ·
[After](M3ThumbReach.jpg) · [Arrel at the workshop](M3MakerPanel.jpg)

Compare the left thumbnail and wrist at frame 34. The thumb now sweeps
across the palm as the fingers curl. The narrower wrist fits inside more
of the forearm. The thumb base and wrist join are still visible. The
grip does not identify what Fiora eats. The six-second clip uses 112
frames of the live quarter-speed run from kernel minute 783721 to 783724.

Repeat the [meal check](#where-people-look) with the current Windows
directory. The extra thumb value reached 1.000 at 187 full curls and
fell to at most 0.004 over 249 lowered-hand samples. The middle pad
stayed within 1.386 cm of the nominal mouth target. Blender checks both
hands at five levels of thumb rotation and verifies the wrist taper.

The [300 g replay](#flint-in-hand) with the current package followed
resident 32 at workshop 67 for 2,439 tool samples. The supporting grip
was 0.730 and the palm contact error rounded to 0.0000 cm. The observer
checks for a neutral thumb turn during stone work and roof presses.
Joint targets, resource quantities and the kernel were unchanged.

The [first workshop capture](M3ThumbCore.jpg) incorrectly showed
Brisa (3) preparing a field in the inspector while the camera showed
Arrel (32) at work. The trace now selects the maker when the cutaway
opens. The packaged test checks the last panel selection against the
requested ID. The original log fails this check. The live 0.25× and 1×
replays both selected Arrel, who was working for wages.

## Where people look

[Watch the reach and turn](M3GazeMotion.mp4)

| Live view | Earlier | Revised |
| --- | --- | --- |
| Fiora during Eating | [Closed lips](M3GazeOldReach.jpg) | [Contact](M3GazeReach.jpg) |
| After the meal | [Original follow view](M3GazeOldWide.jpg) | [Revised profile](M3GazeNewWide.jpg) |
| Iver at roof 3238 | [Original](M3GazeBefore.jpg) | [Looking down](M3GazeBuilder.jpg) |

These frames come from live play at quarter speed on the 1,709-person
save. The roof and wide pairs compare the previous head with the new one
before the hand material change. Look at the ear, cheek, nose and eyes.
The first trial exposed part of the ear through the hair and left a white
strip above the iris. The revision sweeps the hairline over the ear and
lowers the upper lid as the resident looks down. Sixteen tapered sections
break the edge of the cap. Blender verifies that each is closed, outward
facing and intersects the scalp. The head uses 5,948 of 6,000 triangles
and one material, up from 5,500.

Each detailed face now has eight instance values. The last three move
the irises together and open the lower face. The target for building,
fieldwork, crafting without a load, gathering and digging is the midpoint
between the hands in the final head pose. Eating follows the left wrist.
The observer limits eye travel and fades attention while rising. Jaw
movement uses the existing gesture clock. A darker strip between the
moving lips suggests depth. There is no mouth cavity or inferred food.

The new hand surface uses a separate U interval for the palm and each
digit. The nails and folds follow the original two-joint bend. Each
hand still has 300 vertices and 576 triangles. The Blender test checks
the exported intervals and all 18,000 roof samples. In the [roof view](M3GazeRoof.jpg)
at 3238 the two workers stayed 72 cm apart in 2,076 paired samples.
The measured press error for Hesta was below 0.001 cm in rig space.

The six-second recording uses 112 frames from the live client, cropped
to 1112 × 1056 and retimed from the capture log. The kernel advanced
from minute 783721 to 783724. Across 188 full-curl samples the middle
pad stayed within 1.386 cm of the nominal mouth target. Jaw opening
was 1.000 at contact and at most 0.270 in 247 lowered-hand samples.
Vertical gaze reached −0.260 cm. These are animation parameters and
contact checks. Only the kernel decides when a resident is eating.

Repeat with the [close camera setup](#residents-at-arms-length) and
the Windows directory in the current checkpoint.

```powershell
./tools/test-unreal.ps1 @opts -Zoom 650 -CloseFace -FocusPerson 1363 -RequirePortraitMix -RequireBite -RecordFrames -CaptureSeconds 6
```

The README concepts show inhabited streets at many depths. The
[larger run](M3GazeSettlement.jpg) still shows a sparse construction
area at dawn. The faces are easier to read in motion, though the
GTA VI references show much more variation in anatomy, skin response
and individual hair strands. The upper arms, wrist joints and rigid
thumb are conspicuous in the meal recording. The hand probe checks
a nominal point, without proving clearances across the whole mesh.

## A meal in Willowstead

[Watch the current reach](M3MealMotion.mp4) · [Before](M3MealBefore.jpg) ·
[After](M3MealReach.jpg) · [Earlier recording](M3PeopleBlink.mp4)

Fiora's eating gesture used to bring the palm to her nose. Both stills show
frame 34 of a quarter-speed run in the same household. The new arc turns the
palm and curls the fingers as she raises her hand. She lowers her head to
look toward the resting hand and lifts it toward the bite. The observer
blends the grip and nod on rising. Walking and sleeping take precedence.

The Blender check bends the actual middle pad on the exported left hand
using the two joints in the hand material. The packaged test follows the
head and hand instances while the kernel reports Eating. In 187 frames at
full curl the pad stayed within 1.39 cm of the nominal lip point in adult
rig space. In 246 frames the hand was lowered. These are render samples
across the run. They do not measure meals or food consumed. The six-second
clip uses 111 source frames timed from the capture log. The camera also
shows the transition out of eating. The thumb remains rigid and there is
no chewing, food mesh or simulation change. The contact check does not
prove clearance for every finger or face shape.

With the same `$opts` as [the close view](#residents-at-arms-length) and
the latest Windows directory, run

```powershell
./tools/test-unreal.ps1 @opts -Zoom 650 -CloseFace -FocusPerson 1363 -RequirePortraitMix -RequireBite -RecordFrames -CaptureSeconds 6
```

## Residents at arm's length

[Before](M3PeopleBefore.jpg) · [After](M3PeopleAfter.jpg) ·
[In daylight](M3PeopleClose.jpg) · [At the roof](M3PeopleRoof.jpg)

[Watch Fiora blink during a meal and then turn](M3PeopleBlink.mp4).
The six-second clip crops 112 frames to 1112 × 1056 and preserves their
capture times at 30 fps. Frames 35–39 show the upper and lower lids meeting
and reopening. The inspector changed from eating to fetching water. Her
flat hand still rises too high, across the nose. No food prop is implied.

These are live clients loading the same local save at quarter speed.
The entrance pair uses the same view of doorway 2103. Compare the line from
the cheek to the jaw, the ear, the neck at the collar and the cap of
the sleeve. The closer shots use the new follow lens. Press F to follow a
resident, P to switch views, Q/E to orbit and Tab to hide the panels. Scroll
to change distance.

The single head mesh has 5,500 triangles, down from 5,912. The collar
and nape still use the existing pose targets. Stable ID-derived shape
parameters vary the face and hair across the near group. Greying takes
age into account. Adult male stubble is a visual estimate. The observer
moves the eyelids only as the world advances and holds them closed
during sleep. No new kernel field, per-person asset or actor is needed.
The two different builders share a real platform and a kernel job.
Their placements within it, clothing and facial detail are interpretations.

The first close lens passed a framing check while looking through the
underside of the roof at 3238. The observer now tests candidate directions
against wall bases and installed round roof sectors. It follows sustained
turns with a small dead band, then searches either side of the requested
angle. It leaves the workers, roof and job untouched. If there is no clear
angle it can fall back to ordinary follow. The probe checks the selected
rig, head margins and round covering. Inspect the pictures too. Gable
roofs, other people, posts and foliage can still block the lens.

To repeat from C:/TCE with the local test save and staged package, set
`$windows` to the Windows directory in the checkpoint and run

```powershell
$world = 'recordings/m3-large-settlement/minimum-long485/g0000000001-manual.tcesave'
$opts = @{ Scenario='Actions'; PackageDirectory=$windows; Snapshot=(Resolve-Path $world).Path
           LiveSnapshot=$true; Require1440p=$true; LiveRate=.25 }
./tools/test-unreal.ps1 @opts -Entrance 2103 -Zoom 600 -ValidateCrowdContact -RequirePassing
foreach ($id in 1363,1365,126,1543) {
    ./tools/test-unreal.ps1 @opts -Zoom 650 -CloseFace -FocusPerson $id -RequirePortraitMix
}
```

The packaged Development build ran at 2560 × 1440 on the RTX 4070 Ti.
These are short live observations with frame capture off. The scenes
differ in framing and activity. Only 128 people have close rigs.

| Scene | People | Buildings | Speed | Frames | Mean / p99 ms | Game / GPU mean ms | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Seed 7 homes | 528 | 124 | 1× | 1494 | 6.70 / 8.47 | 2.05 / 6.23 | 3136 |
| Entrance 2103 | 1709 | 381 | 0.25× | 1583 | 6.32 / 7.59 | 2.95 / 5.80 | 3162 |
| Iver at 3238 | 1709 | 381 | 0.25× | 1166 | 8.58 / 10.26 | 3.11 / 8.11 | 3224 |
| Seed 2, day 30 save | 10024 | 1899 | 1× | 1114 | 8.99 / 12.70 | 7.71 / 6.70 | 3627 |

The prior entrance run averaged 6.95 ms. Treat the difference as run
variation. At the entrance the live sample counted 44 sleeping faces,
three blinks in progress and 34 with stubble. The contact probe reported
zero neck endpoint error. The first builder view was obscured by the roof
despite passing the old framing test. The corrected view of Iver moved
45 degrees around five installed wedges. Compared with the README concepts
and GTA VI references, hair still forms a solid cap, eye direction is
fixed relative to the head, mouths stay still and shoulder joins are stiff.

## Cloth in motion

[![Working on the seam](M3ClothWork.jpg)](M3ClothMotion.mp4)

[Watch the stroke](M3ClothMotion.mp4) · [Before](M3YardWallFit.jpg) ·
[Lower eave](M3ClothEave.jpg) · [Roof repair](M3ClothRepair.jpg)

Look at Hesta's back where it meets the belt and at Iver's sleeves.
The first pass had deep regular stripes and pinched at the shoulder.
The current material tapers the folds there and gathers them at the
waist. Mesh coordinates keep them on the garment during the reach.
The surface changes colour, roughness and the direction of reflected
light. Fine threads fade with distance. All the tunics and sleeves
share the same material and existing instance data.

The cloth now catches the low sun more like the thatch does.
The figures still share a conspicuous cut and similar faces. The
sleeves rotate as rigid pieces. The folds do not respond to tension,
and the appearance tells us nothing about ownership or textile production.
The hundreds of similar roofs and bare open ground in the settlement
view still look much simpler than the README concept.

### Live checks

At 3238 Hesta and Iver shared the board for 2,090 samples. The pair
at 2487 worked together for 146. Both pairs kept their 72 cm spacing.
During the separate repair run, resident 27 kept working for 1,012
samples after 26 left. The older repair save warns of changed content
on load. At entrance 2103 ten trips passed the hem check and three
pairs passed each other. These probes measure poses and geometry.
Judge the actual shading in the images and recording.

| Advancing at 2560 × 1440 on the RTX 4070 Ti | Frames | Mean / p99 (ms) | GPU mean (ms) | Resident MiB |
| --- | ---: | ---: | ---: | ---: |
| 528 people, settlement | 1,488 | 6.725 / 8.398 | 6.224 | 3,125 |
| 1,709 people, site 3238 | 1,418 | 7.056 / 8.606 | 6.567 | 3,243 |
| 10,024 people, early spring | 1,087 | 9.207 / 13.013 | 6.625 | 3,609 |

These are short runs without frame recording. The kernel test suite
was running concurrently. The last world has 1,899 early sites and a
limited number of detailed residents. Dense city rendering remains open.

The clip uses 110 captured frames at 1×, cropped and encoded at 30 fps
using elapsed times. It spans kernel minutes 783727 through 783737.
Replay with the `$run` settings below and add `-LiveSnapshot -LiveRate 1
-WatchBuilder Active -ExpectedAction building -RequireRoundAccess
-FocusX 744.94 -FocusY 4646.56 -RequireRoundStroke 3238 -TraceRoofPair 3238
-RecordFrames -CaptureSeconds 6`.

## Following the next roof sector

| [Five sectors](M3RoofFive.jpg) | [Six sectors](M3RoofSix.jpg) |
| --- | --- |
| ![At the start of the morning](M3RoofFive.jpg) | ![Later that morning](M3RoofSix.jpg) |

In the 1,709-person save the residents at 3238 installed another
section, then waited for thatch. The reported fraction went from
0.362505 to 0.376791. The working height above the boards changed
from 104.87 to 104.11 cm. On the separate run at 2487 the fraction
went from 0.628192 to 0.637997. That was still ten sections even
though the village as a whole gained one. The check rejected that
control when replayed against the inspection log.

`-RequireSectorAdvance` pairs the selected site's stage and fraction
with a reachable shared seam and the access and instance checks in
the same assembly pass. It counts complete sixteenths, skipping
ambiguous rounded fractions. It also requires synchronized site
replies. This tests the geometry on either side of the change.
Whether workers move continuously between the two positions remains
open. The separate close-up under [Cloth in motion](#cloth-in-motion)
shows the earlier seam only.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/drape96-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot='D:/TCE-build-staging/evidence';Scenario='Actions';Require1440p=$true;Snapshot="$root/minimum-long485/g0000000001-manual.tcesave";CheckYards=$true}
$roof=@{FocusX=744.94;FocusY=4646.56;InspectSite=3238;Yaw=180;SiteZoom=1200}
./tools/test-unreal.ps1 @run @roof -FreezeSnapshot
./tools/test-unreal.ps1 @run @roof -LiveSnapshot -LiveRate 10 -RequireSectorAdvance
./tools/test-unreal.ps1 @run -LiveSnapshot -LiveRate 10 -InspectSite 2487 -FocusX 636.85 -FocusY 4685.16 -RequireRoundAccess
```

## Ground at walls and entrances

| Same midday in the 1,363-person save | |
| --- | --- |
| ![Control with only the older ground layers](M3YardControl.jpg) | ![Soil meeting the walls, with lighter scuffs in the openings](M3YardThresholds.jpg) |
| Yard detail off | Yard detail on |

Compare the two openings near the bottom and the ground beneath the
left wall. [The finished settlement at dawn](M3YardMorning.jpg)
shows the same effect across 61 nearby entrances. The wall contact
also follows [Hesta and Iver's unfinished house](M3YardWallFit.jpg).

Unreal rasterizes the base of each installed ground-level wall into
the local vegetation texture. It skips failed panels, elevated floors
and gables. Wall distance darkens the loose soil where it meets the
building. A second channel follows the direction of the kernel door.
That shape can only concentrate wear the kernel already reports.
The survey covers broad cells. It cannot tell us who used a particular
door, how often they crossed it, or the exact shape of their footsteps.
The 2.4 m falloff is a rendering choice. No path or resource is created.

The two new channels share the existing texture sample. At the default
704 × 704 extent, each CPU and texture copy costs an additional 968 KiB.
Geometry changes can refresh these channels without resampling the grass.
The feature is local and fades at the cache edge. Disabling ground cover
or its mask also disables this detail. No new actors or collision.

Twelve packaged runs passed under `apron94` on the RTX 4070 Ti.
The independent probe samples panel centres and points 50 cm outside
entrances, checks the texture binding and counts the two channel masks.
The previous package failed the new check as expected.

| View at 2560 × 1440 | Nearby wall spans | Doors | Frame mean / p99 (ms) | GPU mean (ms) |
| --- | ---: | ---: | ---: | ---: |
| 528, frozen morning | 920 | 61 | 6.308 / 7.105 | 5.796 |
| Same, detail off | 920 | 61 | 6.322 / 7.271 | 5.788 |
| 1,363, frozen noon | 2,025 | 121 | 7.235 / 8.880 | 6.727 |
| Same, detail off | 2,025 | 121 | 7.281 / 8.985 | 6.750 |
| 528, advancing | 920 | 61 | 6.706 / 8.442 | 6.217 |
| 1,709, advancing at site 3238 | 2,967 | 184 | 7.037 / 8.594 | 6.541 |

Turning off the survey changed 61 samples with wear to zero while
all 6,975 plant roots and both geometry masks stayed in place. Disabling
yard detail instead gave zero pixels in both new channels. Disabling
the grass budget left no cover texture. Winter, the entrance at 3238,
collision and save/load passed. The 10,024-person spring run averaged
10.703 ms with 17.333 ms p99, GPU mean 6.561 ms and 3,597 MiB resident.
Its 1,899 sites were early construction. Kernel tests ran concurrently.
These short timings cannot establish city performance or a speedup.
The broad flat spaces between houses and repeating silhouettes remain
far from the layered vegetation and varied street edges in the concept.

Replay from C:/TCE with the current package or the earlier yard build.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/apron94-stage.txt" -First 1
$test=@{PackageDirectory="$stage/Windows";EvidenceRoot='D:/TCE-build-staging/evidence';Require1440p=$true}
$fixed=@{Scenario='Village';FreezeSnapshot=$true;CheckYards=$true}
$noon=@{Snapshot="$root/seed2-1600-day545-noon/g0000000001-manual.tcesave";FocusX=788.08;FocusY=4675.45;Zoom=1400;ValidateCrowdContact=$true;ValidateBuildingBatches=$true}
$street=@{Snapshot='C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave';FocusX=7012;FocusY=2812;Yaw=196;Zoom=1550;RequireCoverMargin=$true}
./tools/test-unreal.ps1 @test @fixed @noon
./tools/test-unreal.ps1 @test @fixed @noon -NoYards
./tools/test-unreal.ps1 @test @fixed @street
./tools/test-unreal.ps1 @test @fixed @street -NoYards
./tools/test-unreal.ps1 @test @fixed @street -NoSurveyWear
```

## Two builders at one roof seam

[![Hesta and Iver fitting reeds at site 3238](M3SharedSeam.jpg)](M3SharedSeam.mp4)

[Working hands at 1×](M3SharedStroke.mp4) · [Full stance at 0.25×](M3SharedSeam.mp4) ·
[Full view at 3238](M3SharedSeam.jpg) ·
[Lower eave at 2487](M3SharedLow.jpg) ·
[Separate 528-person settlement](M3SharedVillage.jpg)

In the earlier build, [Iver](M3IverInside.jpg) and [Ulmer](M3UlmerInside.jpg)
each worked in midair at the centre of a house. Following each
resident showed that Iver was thatching with Hesta at 36% progress
and Ulmer with Pirra at 63%. Both had the same kernel site and job
as their partner. The focused indoor views hide the roof for inspection.
The [earlier outside view](M3ReedFit.jpg) shows Iver behind the wall.

The assembler keeps the two most recently installed wedges on the
same covering. Where the original cut and the shared seam both
clear the doorway, it moves the existing planks back one sector.
The terrain under the four feet sets the height. Two adults working
at the site can stand 36 cm to either side of that seam, each
pressing a different wedge. A returning worker keeps their side.
The staging adds no new roof sections, residents, actors or labour.
A lone wedge still gets one place. The shifted platform at 2819 and
the smaller resident at 2494 remain without an adult contact pose.

The first paired replay put both arms too close together. The elbow
of the sweeping arm now bends down. The probe reads both uploaded
arm chains and allows for the sleeve, elbow and palm radii before
checking clearance to the plane halfway between the workers. It also
checks the neighbouring wedge's position, scale and rotation, the
individual grips, palm strokes and the support under both pairs of
feet. These checks use geometric bounds, not cloth simulation.

| Site and workers | Height from board to eave | Shared samples | Minimum arm margin to centre | Largest contact error |
| --- | ---: | ---: | ---: | ---: |
| 3238 · Hesta and Iver | 104.87 cm | 2,097 | 2.959 cm | 0.00081 cm |
| 2487 · Pirra and Ulmer | 94.05 cm | 151 | 1.802 cm | 0.00393 cm |
| 70 · residents 26 and 27 repairing the whole roof | 83.27 cm | 2,342 | 1.591 cm | 0.00257 cm |

Both partial sites had 72 cm between workers and no measured
stance drift. The count is frames where both residents were working.
The joint trace at 2487 covers only a short part of Pirra's shift.
Five of the nine builders had contact poses, up from three. The same
1,709-person world still has 381 buildings, 2,540 installed sectors,
26,459 building instances and 25 pools. All 355 platform checks
passed, including the 37 diverted by doorways. Changing the bearing
also changed the ground height under the supports. Sixteen of the
platforms were below 91 cm of reach, down from 32.

| Live at 1×, 2560 × 1440, RTX 4070 Ti | Frames | Mean ms | p99 ms | GPU mean ms | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Hesta and Iver | 1,424 | 7.024 | 8.469 | 6.520 | 2,263.6 |
| Pirra and Ulmer | 1,464 | 6.839 | 8.574 | 6.364 | 2,241.2 |
| 528 people, 124 buildings | 1,493 | 6.704 | 8.290 | 6.216 | 2,185.2 |

The day 486 and resumed day 490 saves each passed 377 platform
checks with 2,539 and 2,566 installed sectors respectively. These
are separate frozen views. They do not test walking to the next seam.

The original two close views averaged 7.265 and 6.855 ms. The
camera follows the moved board so the frames differ. These are
short runs, insufficient to claim a speedup or city-scale performance.
The wide view still lacks the vegetation, architectural variety and
fine surface detail of the concepts. The paired workers have similar
hair, clothes and posture. Four of nine building actions still lack
a contact pose. The film does not show a climb, a reed handoff or
a completed sector.

The closer 1× view uses 112 frames from kernel minutes 783727 to 783737.
The rear view uses 109 captured frames at 0.25×, kernel minutes
783721 to 783724. The 960 × 540 crop uses elapsed times to repeat
frames at 30 fps. Recording raised mean frame time to 55.023 ms.

Run these checks from C:/TCE with the staged Windows package.
Omit `-TraceRoofPair` when running the original package.
The captures above are from the live seed 2 save.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/tuck92-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot='D:/TCE-build-staging/evidence';Scenario='Actions';LiveSnapshot=$true;Require1440p=$true;Snapshot="$root/minimum-long485/g0000000001-manual.tcesave"}
$work=@{WatchBuilder='Active';ExpectedAction='building';RequireRoundAccess=$true}
$pair=@{FocusX=744.94;FocusY=4646.56;RequireRoundStroke=3238;TraceRoofPair=3238}
./tools/test-unreal.ps1 @run @work @pair
./tools/test-unreal.ps1 @run @work @pair -RecordFrames -CaptureSeconds 6 -LiveRate 1
./tools/test-unreal.ps1 @run @work @pair -RecordFrames -CaptureSeconds 6 -Yaw 192 -Zoom 710 -LiveRate 0.25
./tools/test-unreal.ps1 @run @work -FocusX 636.85 -FocusY 4685.16 -RequireRoundStroke 2487 -TraceRoofPair 2487
./tools/test-unreal.ps1 @run @work -FocusX 777.58 -FocusY 4570.33 -ExpectUnbracedSite 2819
./tools/test-unreal.ps1 @run @work -FocusX 594.57 -FocusY 4610.73 -ExpectUnbracedSite 2494
./tools/test-unreal.ps1 @run -Entrance 3238 -Zoom 800 -Yaw 90 -ValidateCrowdContact
./tools/test-unreal.ps1 @run -Entrance 2487 -Zoom 800 -Yaw 90 -ValidateCrowdContact
```

## Fitting reeds along a curved eave

[![Hesta on a work board at site 3238](M3ReedFit.jpg)](M3ReedFit.mp4)

[Watch six seconds at 1×](M3ReedFit.mp4) · [Full 1440p view](M3ReedFit.jpg) ·
[Gilmar repairing house 70 at 1×](M3ReedSpan.jpg) · [528-person settlement](M3ReedSite.jpg)

Hesta (126) braces one hand against the installed thatch. The other
presses along the slope and opens as it comes away. The clip uses
the middle of the live 1440p image, cropped to 1280 × 720. The
109 recorded frames cover kernel minutes 783727 to 783737. Their
elapsed times set the playback at 30 fps with repeated frames.
Recording stalls rendering, so the timings below use separate runs.

| Earlier edge | Finer edge | With fingers following the stroke |
| --- | --- | --- |
| ![Earlier house 70](M3ReedOld.jpg) | ![Finer rim](M3ReedLip.jpg) | ![Gilmar bracing from the ground](M3ReedStance.jpg) |

The lower edge now has 32 chords per sector instead of eight. The
upper courses stay intact. One sector went from 290 to 370 triangles,
the full cone from 4,608 to 5,888. On the same wall in the first and
last views the mean deviation from a straight 24-pixel chord rose
from 0.403 to 1.689 px across three strips (610 sampled columns).
This measures the outline. It says little about individual fibres.
Blender checked 25,414 coverage rays, all 16 rotations and 1,392
shared normals. Both hands passed 18,000 vertex checks against the
nominal slope. Each reed bundle still has a solid edge.

The packaged check compares the material's actual per-hand bend
with the slope and palm position. Hesta had 1,091 pressed and 337
open samples in 2,026 observations. Gilmar (28) had 1,363 pressed
and 332 open in 2,342 observations at 0.25×. These count samples,
not completed strokes. Peak palm error against the contact target
was under 0.009 cm for both. Residents 26 and 27 kept 72 cm between
their stances. A separate run followed one leaving the shared board.
Two more live runs at sites 2440 and 2487 checked Cerys and Pirra
with different roof heights. Both gripped and released. Their peak
palm errors were 0.03145 and 0.004258 cm respectively.
The flint control still showed the 300 g piece with grip 0.730.

| 1440p live at 1× on RTX 4070 Ti | Frames | Mean ms | p99 ms | GPU mean ms | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1,709 people, 381 buildings, site 3238 | 1,379 | 7.261 | 8.904 | 6.773 | 3,145.1 |
| 528 people, 124 buildings, village | 1,502 | 6.662 | 8.309 | 6.200 | 3,073.1 |

The first view had 2,540 roof sectors. Before adding finger motion
it averaged 7.267 ms with p99 8.945. The difference is small enough
to be run variation. The larger world measures work in progress.
It cannot establish dense city performance. Compared with the README
concepts, similar cones still dominate the village and the ground
looks sparse. The clip also shows a second resident behind the wall
whose hand target is unclear. Check that worker's task and reachable
surface next. Bundle handoff and contact with individual stems remain open.

To repeat on the development PC, use the local saves and a fresh
evidence directory per run. The script creates those directories.
The older repair save verified all 52 chunks and reports a different
content fingerprint. For the last command use Python with Pillow
and NumPy and the original raw captures. The two input folders below
belong to the baseline and final builds on this machine.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/flex90-stage.txt" -First 1
$e='D:/TCE-build-staging/evidence'
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot=$e;Scenario='Actions';LiveSnapshot=$true;Require1440p=$true}
$site=@{Snapshot="$root/minimum-long485/g0000000001-manual.tcesave";WatchBuilder='Active';ExpectedAction='building';RequireRoundAccess=$true;FocusX=744.94;FocusY=4646.56;RequireRoundStroke=3238}
./tools/test-unreal.ps1 @run @site
./tools/test-unreal.ps1 @run @site -RecordFrames -CaptureSeconds 6
$crew=@{Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave';AtmosphericLighting=$true;ValidateBuildingBatches=$true;FocusPerson=28;RequireGroundRepair=70;TraceRepairPair=70}
./tools/test-unreal.ps1 @run @crew -Zoom 600 -Yaw 89 -LiveRate 0.25
./tools/test-unreal.ps1 @run @crew -Zoom 780 -Yaw 24 -LiveRate 1
./tools/test-unreal.ps1 @run -Snapshot 'C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave' -FocusX 7012 -FocusY 2812 -Yaw 196 -Zoom 5400 -LiveRate 1 -ValidateCrowdContact -ValidateBuildingBatches -MinimumOccupiedHomes 20
python tools/check-reed-edge.py "$e/b38abd29f9e9479ab43589e7afcfc18f" "$e/abd170e75eb94de5b3bf0cac845c2fd8"
```

## How a roof changes as people mend it

[![Gilmar working at the eave at 12:06](M3ReedCrew.jpg)](M3ReedCrew.jpg)

The seed 7 household had already put 10.876 hours into a 32.220-hour
repair when this save loaded. At 12:06 Gilmar was working from the
ground at house 70. Two more residents shared the scaffold 72 cm
apart. The ground contact check for Gilmar measured 0.017 cm of
reach error. This checks the pose against the eave. There is still
no visible transfer of individual bundles to the workers' hands.

| Earlier renderer, same noon save | With wear along the reed courses |
| --- | --- |
| ![Original thatch](M3ReedLossOld.jpg) | ![Weathered reed ends](M3ReedLoss.jpg) |

[After the household finished](M3ReedRenewed.jpg) · [Separate live village at 06:23](M3ReedHomes.jpg)

Covering 50333440 had lost 0.151746 of its condition. At 33.7539%
progress the remaining visual loss was 0.100526. Exposed ends now
grey and roughen along the existing bundles. As people work, the
wear fades in place. The kernel tracks the covering as a whole.
The household finished at minute 1491024 and the component reported
zero loss. The 23 rafters stayed under the roof. This older save
reports a different content fingerprint and passed verification.

The light changes overnight. To isolate the material change, compare
each frame with the previous package at its own time of day. In a
300 × 245 area on the sunlit slope, mean red minus blue fell from
35.60 to 31.23 during work. Horizontal detail stayed at 5.11 against
5.19. On the renewed roof, red minus blue was 42.77 against 42.76.
Mean absolute channel change there was 0.41 out of 255, comparable
with the 0.47 on bare ground. The test rejected the unchanged worn
image and a mismatched repair phase.

At settlement scale the colour change is subtle. The village still
looks much more uniform than the concept valley. In the closer
view the eave still looks like a solid sheet and the workers have
stiff hands. The separate six-design test restored 16 roof panels
exactly. Those designs were placed for testing.

| RTX 4070 Ti, 2560 × 1440 | Frames | Mean ms | p99 ms | GPU mean ms |
| --- | ---: | ---: | ---: | ---: |
| During repair | 1436 | 6.971 | 7.599 | 6.509 |
| Resumed to the next morning | 1415 | 7.075 | 7.841 | 6.615 |
| Live village, 528 people | 1507 | 6.638 | 8.044 | 6.169 |

The live village used 2,192 MiB resident. Its previous mean was
6.680 ms. This difference is too small to infer a speed change.

### Replay the covering repair

Use the two original pairs of evidence folders below with NumPy
and Pillow, or substitute the new capture folders for the second
and fourth arguments. The separate close view uses atmospheric lighting.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/reed88-stage.txt" -First 1
$e='D:/TCE-build-staging/evidence'
$save='C:/TCE/recordings/m3-natural-upkeep/seed7-v3'
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot=$e;Require1440p=$true;ValidateBuildingBatches=$true}
foreach ($phase in 'during','resumed') {
    ./tools/test-unreal.ps1 @run -Scenario Upkeep -UpkeepEvidence $save -RepairPhase $phase -Zoom 1150 -Yaw 160
}
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$save/during/g0000000003-manual.tcesave" -LiveSnapshot -AtmosphericLighting -FocusPerson 28 -RequireGroundRepair 70 -TraceRepairPair 70 -LiveRate 0.25 -Yaw 89 -Zoom 600
$town='C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot $town -LiveSnapshot -LiveRate 1 -FocusX 7012 -FocusY 2812 -Yaw 196 -Zoom 5400 -MinimumOccupiedHomes 20 -ValidateCrowdContact
python tools/check-thatch-wear.py "$e/ad31dc94406e47b0921aa9de73c990fa" "$e/3175d6572c7e47e8ad4098fce3159931" "$e/782e07b11a0448008210b0ebeefeb382" "$e/34c2b811fb744749aaefaccf50c7ff1b"
```

## Grain at the field edge and after harvest

[![Reaping at sunset](M3HarvestSun.jpg)](M3HarvestSun.jpg)

A crew is harvesting field 82 in seed 12. The first change in the
10× replay took it from 425 standing patches and 200 cut to 350
standing and 275 cut. By minute 294903 another 125 had changed.
Each step accounted for all 625 patches. In a separate run on
`eca2ca35` the first update took 0.059 ms for crop instances.
A forced refresh took 1.192 ms at the same revision.

The low sun made the [cut stalks](M3FieldReaping.jpg) look like
a field of bright dots. Dry stems now transmit less light (0.12)
than intact leaves (0.65). In the same 640 × 240 patch at about
18:59 the share above 90 grey levels fell from 2.107% to 1.188%.
Average brightness fell from 46.66 to 45.51 on the cut ground and
107.90 to 107.45 on the standing crop. The rows are still visible.
The frozen afternoon check also kept detail in the cut stems.

| Seed 7, field 666 at 06:00 before | Standing grain with thinner edges |
| --- | --- |
| ![Sharp green rectangle](M3FieldEdgeOld.jpg) | ![More soil visible at the boundary](M3FieldEdge.jpg) |

[At plant height](M3FieldEdgeClose.jpg) · [Across 48 plots](M3FieldEdgeWide.jpg) · [Advancing at 1×](M3FieldWalk.jpg)

Unreal measures how close each patch is to the edge of the worked
rectangle. The shader shortens and yellows the outer leaves and
thins the distant ground cover as the field grows. All 10,875 leafy
patches stayed in place. Of those, 3,168 received an edge weight.
The checks read those weights back and sampled root fit at 97,875
points. The shape of each plot, water, yield and cut order still
come from the simulation.

The dawn pictures show `473c6834` and `eca2ca35`. The numbers below
compare the first build with the final package at `cecfb74a`.
Each pair measures green minus red on one strip in the same view.
The first strip crosses the edge. The others check for a blanket
colour change. Both comparisons rejected identical baseline images.

| Zoom | Worked area in view | Edge | Interior | Outside |
| ---: | ---: | ---: | ---: | ---: |
| 5300 | 43,700 m² | 16.45 → 0.82 | 19.62 → 16.30 | 0.14 → −0.03 |
| 18000 | 103,317 m² | 20.82 → 5.66 | 24.18 → 22.18 | 6.19 → 6.16 |

The edges now soften at both distances. Compared with the concept
valley, the fields still look too regular. From above, a dark soil
rim remains and the ground between farms looks sparse. From the
village the roofs still dominate, even with 100 measured profiles
among 122 complete cones. The live village at 06:23 had 528 people,
124 buildings and 110 residents within 40 m. One person was farming
and nobody was building in that sample.

| 2560 × 1440, RTX 4070 Ti | Frames | Mean ms | p99 ms | GPU mean ms | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Frozen, 5300 | 1680 | 5.955 | 6.815 | 5.439 | 2055 |
| Frozen, 18000 | 1793 | 5.579 | 6.163 | 5.122 | 2046 |
| Live harvest, 32 people | 2304 | 6.946 | 8.873 | 6.472 | 2926 |
| Live neighbourhood, 528 people | 1498 | 6.680 | 8.286 | 6.198 | 2172 |

### Replay the two fields

Use the local saves and raw PNGs under the evidence directories.
The edge check needs Pillow. The harvest check needs NumPy and
ffmpeg. For a new build replace the candidate directory with the
one printed by the corresponding run. The dusk check rejects a
different cut revision, camera or time outside the sunset window.

```powershell
$base='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$base/straw87-stage.txt" -First 1
$e='D:/TCE-build-staging/evidence'
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot=$e;Scenario='Crops';Require1440p=$true;ValidateFoliage=$true;RequireCropMargin=$true}
$leaf=@{Snapshot='C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave';FreezeSnapshot=$true;ExpectedCropStage='leafy'}
./tools/test-unreal.ps1 @run @leaf -Zoom 5300 -ExpectedFieldArea 43700
./tools/test-unreal.ps1 @run @leaf -Zoom 18000 -ExpectedFieldArea 103317
./tools/test-unreal.ps1 @run @leaf -Zoom 950 -FocusX 6636 -FocusY 3164 -Yaw 35
$cut=@{Snapshot="$base/seed12-harvest-82/g0000000003-manual.tcesave";Zoom=1800}
./tools/test-unreal.ps1 @run @cut -RequireHarvestReuse -HarvestRate 10
./tools/test-unreal.ps1 @run @cut -RequireHarvest -FullFieldRefresh -HarvestRate 10
./tools/test-unreal.ps1 @run @cut -FreezeSnapshot -ExpectedCropStage stubble
python tools/check-field-fringe.py "$e/e734db3d054f4c59b74e20c0bccf8854" "$e/6a29bac6897e4410ab6a793f7b26ca26"
python tools/check-field-fringe.py "$e/1f3ac3864cb848da94bfbc5c52440513" "$e/02b7d7d33c064297b84d72716088f2da"
python tools/check-harvest-ground.py --dusk "$e/56a203f025a449c2a9c8bbe583e84969" "$e/9d4d8f4e646f4626b909426f4ae40800"
```

## Where people walk between homes

[![Live village at 06:23](M3SurveyHomes.jpg)](M3SurveyHomes.jpg)

| Same seed 7 yard at 06:00 with only traced paths | With monthly wear as well |
| --- | --- |
| ![Control](M3SurveyControl.jpg) | ![Shorter grass and exposed patches](M3SurveyWear.jpg) |

Look between the two foreground roofs and the people in the upper
right. The kernel measures passage across 8 m cells, including trips
that never make a line on the map. Unreal now reads the sparse tiles
on the same revision as the trails. The 1,024 m window plus one cell
all round uses a 130 × 130 single-channel texture. The shader blends
exposed fines with existing turf. Grass and fern heights take the
stronger of the traced shoulder pressure and 68% of interpolated wear.
This leaves root positions, swept clearances, snow tracks, routing
and saves alone. The importer stamps all three surface assets with a
digest of its own source, so field and daub materials also regenerated.

| Frozen view | Plants | Lowered by survey¹ | Of those outside trail pressure | Trail centres missed |
| --- | ---: | ---: | ---: | ---: |
| Yard, wear disabled | 6,975 | 0 | 0 | 0 / 129 |
| Yard, wear enabled | 6,975 | 6,971 | 6,876 | 0 / 129 |
| [Dry approach at noon](M3SurveyNoon.jpg) | 5,396 | 4,407 | 4,370 | 0 / 72 |

¹ More than 0.01 additional pressure. The packaged checks read the
instance heights against the CPU copy of the texture, with scale
error below 0.001. Across the three window moves at noon, 34,084
overlapping byte comparisons matched. No grass, tree or stock
overlapped a traced path in these checks.

The first material almost erased the dry trail. In the frozen seed 2
view at zoom 1450, the difference between the centre and the two
adjacent strips fell from 34.61 to 16.02 grey levels. Reducing the
brightness of exposed soil and keeping more plant cover restored
30.84 levels. The new wide check requires at least 75% of the
original contrast on this view. The original close comparison stays
at zoom 600.

The live seed 7 run reached 06:23 with 25 walking and eight gathering
among 528 people. No one was building at the sample. This camera
averaged 6.694 ms, p99 8.408, GPU mean 6.205 across 1,496 frames
at 2560 × 1440 on the RTX 4070 Ti, 3,057 MiB resident. Before the
change the same run averaged 6.657 ms, p99 8.259. The 1,363-person
**paused** view averaged 6.728 ms, p99 7.462. Neither run measures
a live city. The change is subtle in shadow. Compared with the
concept, the abrupt field margins, sparse understory and similar
roof silhouettes still dominate. There were 100 profiles among
122 whole cones. More variation in the numbers alone won't help.

A separate 1,489-frame profile averaged 206 draws and 0.757 ms
on the observer game thread. The 130-person autumn replay
with 20.997 mm precipitation passed the same height check for
4,798 plants. The strip of compressed soil is much darker in
[rain](M3SurveyRain.jpg). The old executable failed the new yard
check because it had no vegetation wear readback.

A [300-day winter run](M3SurveyWinter.jpg) started with zero worn
cells and showed nine populated revisions. The last window held
4,415 worn cells. All 5,726 heights agreed at full dormancy with
32.889 mm of snow in the valley. The seasonal check requires
multiple populated revisions after the empty start. Population
and traffic can differ between runs.

### Replay surveyed wear

Use the original PNGs and logs in the evidence directories for the
comparison. These local saves have to exist on the test machine.

```powershell
$base='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$base/wear85-stage.txt" -First 1
$e='D:/TCE-build-staging/evidence'
$run=@{ PackageDirectory="$stage/Windows"; EvidenceRoot=$e; Require1440p=$true }
$village=@{ Scenario='Village'; FreezeSnapshot=$true; RequireTrailTaper=$true }
$yard=@{ Snapshot='C:/TCE/recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'; FocusX=7012; FocusY=2812; Yaw=196 }
./tools/test-unreal.ps1 @run @village @yard -Zoom 2300 -RequireVerge -NoSurveyWear
./tools/test-unreal.ps1 @run @village @yard -Zoom 2300 -RequireVerge -RequireSurveyWear
./tools/test-unreal.ps1 @run @yard -Scenario Actions -Zoom 5400 -LiveSnapshot -LiveRate 1 -MinimumOccupiedHomes 20 -ValidateCrowdContact -ValidateBuildingBatches
$noon="$base/seed2-1600-day545-noon/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @run @village -Snapshot $noon -TrailView -Zoom 1450 -Yaw 90 -ValidateCrowdContact -ValidateTrailCache -RequireSurveyWear
python tools/check-trail-surface.py --wide "$e/d969bc96d5314d9bb615d7eac55173dc" "$e/ca431eaeaf674624b03831a5caeeb938"
./tools/test-unreal.ps1 @run -Scenario Actions -FreezeSnapshot -Snapshot "$base/mix3/day240/g0000000001-manual.tcesave" -Yaw 90 -FocusX 800 -FocusY 1980 -Zoom 1050 -RequireSurveyWear
./tools/test-unreal.ps1 @run -Scenario Winter -RequireSurveyWear
```

## Coming home through the eaves

[![Gilda and the crew before the walk home](M3ReturnSection.jpg)](M3ReturnSection.mp4)

[Watch Gilda leave the repair and come home](M3ReturnSection.mp4).
The 271 frames use the capture timestamps and a 1696 × 1260 crop
of the 1440p window. Around 10.9 seconds the opening appears above
the door. The roof remains physically installed. This is a camera
cutaway during the existing walk from repair to a meal.

On a close return under a completed cone, the observer removes the
sector over the door first. It takes the next sectors alternately
from each side between 110 and 66 cm before the eave. The same
16-sector ring and material checks serve the [outbound walk](#following-a-repair-crew-out).
The interior still opens at the wall. In the old capture the whole
cover switched between frames 203 and 204. The old package passed
the meal check and failed the new section check.

| Live walk at 1× | Partial frames | Peak sectors | Largest step | Blocked views | Left over |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gilda from the ground, recorded | 3 | 15 | 5 | 0 | 0 |
| Dara from the platform, recorded | 3 | 12 | 6 | 0 | 0 |
| Gilda without recording | 26 | 15 | 1 | 0 | 0 |

Dara cleared the trunk by 115 cm. The unrecorded walk with 37
people averaged 7.875 ms, p99 9.635 ms, GPU mean 7.395 ms over
2,541 samples, 2,984 MiB resident. Gilmar's outbound regression
still showed 100 partial frames, no section errors and a maximum
hand error of 0.017 cm. These are live runs from an older seed 7
save whose content fingerprint differs from the current pack.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$pkg = Get-Content "$root/door83-stage.txt" -First 1
$run = @{
  PackageDirectory="$pkg/Windows"
  Scenario='Actions'
  Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
  LiveSnapshot=$true
  LiveRate=1
  Zoom=650
  Require1440p=$true
  ValidateBuildingBatches=$true
  RequireReturnSections=$true
}
./tools/test-unreal.ps1 @run -FocusPerson 22 -AdvanceBeforeActions 204 -Yaw -64 -RequireGroundReturn 77
# Add -RecordFrames -CaptureSeconds 16 to record Gilda.
./tools/test-unreal.ps1 @run -FocusPerson 20 -AdvanceBeforeActions 213 -Yaw 0 -RequireReturnHome -RequireReturnClearance -RequireYardShade -RecordFrames -CaptureSeconds 16
```

Without recording the test now allows 20 seconds plus warm-up.
The prior default ended 12.46 m into an 18.72 m walk. In both
recordings the effect is still abrupt. The camera pitches steeply
above the worker and the blue-grey yard and bare room lack the
depth, material variation and activity in the concept art.
Pitched and incomplete coverings still switch in one step.

## When the work site is elsewhere

[![Brisa applying the coat between two workshop windows](M3WorkAddress.jpg)](M3WorkAddress.jpg)

The individual work order and the person's current address can
differ. On a matching pair of replies Unreal compares the resident
and target centres before adding any local room or work offsets.
Beyond the existing 10 cm site tolerance the follow bar shows the
distance. The hands stay down unless carrying a load. At the family
home the same floor reservations used by the other residents keep
the worker clear of the hearth. No trip, repair approach or hand
contact is inferred from the job alone. The inspector still reports
the kernel activity. Trips, household schedules and work without an
individual building target do not use this rule.

[![Two residents standing clear of the hearth in the older save](M3Offsite.jpg)](M3Offsite.jpg)

In the older `wattle-7` save, made before the nearby-site walk fix
in `39b79673`, residents 3 and 4 have a work step for 76 while both
are at home 65, 9.997 m away. The old observer drew two overlapping
work poses on the fire ring. The new run verified both wrist heights
at 69 cm in adult proportions, 25 room assignments with a minimum
gap of 91.90 cm and no overflow. The previous package failed the
new check. This is a frozen regression. It does not repair the save.

In the separate [workshop run](#kneeling-at-a-low-wall), Brisa stood
at site 74. The early snapshot kept post 131329. At 85% wall progress,
the live pass measured nine returns of the hand over 15 seconds,
20 cm of rise, a 1.93 cm maximum hand step and zero interruptions.
The flat floor, stiff stance and uniform clothing still stand out.
The snapshots come from separate runs.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$pkg = Get-Content "$root/fix83-stage.txt" -First 1
./tools/test-unreal.ps1 -PackageDirectory "$pkg/Windows" -Scenario Actions -Snapshot "$root/wattle-7/g0000000001-manual.tcesave" -FreezeSnapshot -FocusX 604.27 -FocusY 2166.15 -Yaw 235 -Require1440p -WatchBuilder Active -ValidateCutaway -RequireInteriorFloor -ExpectedAction building -ValidateBuildingBatches -ExpectOffsiteTarget 76
```

Use the wall-work and wall-85 commands in the workshop record with
the same package. In the 528-person live neighbourhood at 1440p
this build averaged 6.763 ms over 1,480 frames, p99 8.425 ms, GPU
mean 6.286 ms and 3,076 MiB resident. This is one camera position.

## Following a repair crew out

[![Orla outside while the roof section still exposes the doorway](M3RoofSection.jpg)](M3RoofSection.mp4)

[Watch the exit and repair](M3RoofSection.mp4) · [Previous camera](M3DoorwayFollow.mp4)

In the earlier replay the entire roof returned between frames 138
and 139. In the new recording the observer closes the cutaway from
the back of the house around both sides, keeping the doorway in view.
The first sectors are high in the frame. The last ones cover the
opening as Orla turns towards work. The capture uses 254 consecutive
frames of the live run, cropped to 1584×1184 and encoded with the
observed frame timing (16.68 s). It is a view of an existing roof.
The household paid for it before the walk began.

After head clearance, another 1.65 m of walking closes the cutaway.
One shared instance pool holds up to 15 matching thatch wedges.
They inherit the installed cone's dimensions, wear, texture scale,
fuel moisture and snow line. The observer corrects the texture phase
for each wedge angle. The original roof slot and crown return at the
end. A building reply invalidates the temporary slots. The change
only covers close exits during repairs of complete round roofs.
Returns, partial roofs and pitched roofs still switch immediately.

| Worker | Partial views | Most wedges | Largest step | Hand error cm |
| --- | ---: | ---: | ---: | ---: |
| Dara 20 | 13 | 15 | 2 | 0.003 |
| Gilda 22 | 12 | 14 | 2 | 0.005 |
| Orla 26 | 12 | 15 | 2 | 0.016 |
| Gilmar 28 | 101 | 15 | 1 | 0.017 |

The check reads back the section transforms and material data. It
rejects a repeated sector, a covered doorway, residual instances,
a mismatched restored transform or more than two sectors per step.
All four workers remained visible against the tested obstructions.
People still move stiffly and the room lacks detail compared with
the concept images. More than one worker can duck in quick succession.
The cutaway can still look stepped when seen from the side.

Gilmar's unrecorded 1440p run with 37 people, eight buildings and
8,000 trees averaged 6.792 ms, p99 8.465, GPU mean 6.319 over 3,681
frames and 2,943 MiB resident. The earlier `tread80` run averaged
6.791 ms, p99 8.428. These measures cover the entire walk. Only
a small fraction of frames include a partial cutaway. Recording
reduces the number of samples, so it is excluded from timing.

Reproduce the [repair walks](#out-to-mend-the-roof) with
`arc82-stage.txt` and add `-RequireApproachView` to each run.
Use `-RecordFrames -CaptureSeconds 24` for people 20, 22 and 26.
Run 28 without recording for timing. Omit `-RequireApproachView`
for historical packages. The pre-change package passes the old
camera check but has no section evidence. The old local fixture
reports a different content fingerprint. Copies passed verification
of all 52 chunks.

## Light on wet ground

[![The occupied clearing in afternoon rain](M3RainLight.jpg)](M3RainLight.jpg)

The live autumn replay advanced from noon to 12:23 on day 240.
The kernel reported 130 people, 26 at work on buildings,
27 structures, 20.997 mm
of precipitation and 4.666 °C. The shot shows the active settlement.
It does not establish whether each crew is visible from this height.

| Earlier daylight | Diffuse daylight |
| --- | --- |
| [![Sharp tree shadow over the wet path](M3WetShadeBefore.jpg)](M3WetShadeBefore.jpg) | [![Soft light on the same path](M3WetShade.jpg)](M3WetShade.jpg) |

The two close views are identical crops of a frozen noon replay.
The weather field is a daily total of rain and snow. The observer
uses a saturating response to estimate how much direct light to
scatter. It broadens the apparent source, dims the disk, adds haze
and shifts light to the existing sky cubemap. The extra fill falls
away as the sun sets. The kernel still determines the sun direction,
ground water and snow. The experimental real-time sky stays separate.

At the same sun elevation of 28.222° the direct intensity fell from
1.4187 to 0.1251. The shade check follows a tree shadow across a
patch of damp ground and measures the strips on either side in the
original 1440p PNG. The former frame failed with a gap of 36.92 luma
levels (44% of neighbouring soil). The new frame passed at 4.27
levels (4.8%). The ground must stay readable and the gap below 14%.
All 146 sampled trail centres remained present. The dry day 545
control changed by at most 0.13 luma levels on average in each
[measured region](#worn-ground-underfoot).

Win64 Development, 2560×1440, RTX 4070 Ti. Frame times in ms.

| Run | Mean | p99 | GPU mean | Resident MiB |
| --- | ---: | ---: | ---: | ---: |
| Rain, live forest before | 8.878 | 10.489 | 8.407 | 2963 |
| Rain, live forest after | 8.928 | 10.561 | 8.464 | 2952 |
| Rain, live settlement | 9.634 | 11.189 | 9.139 | 2975 |
| Dry, live 528 people | 6.744 | 8.303 | 6.272 | 3050 |
| Light rain, frozen dawn, 10,024 people | 8.087 | 8.963 | 7.616 | 3478 |

The forest runs ended about one simulated minute apart. The dry run
had 37 occupied homes within 40 m. Dawn had 128 detailed residents,
with sky samples 165.26 above and 198.99 near the horizon. This is
a paused entrance view and cannot establish live city performance.
Night, winter foliage, collision and save/load also passed.

```powershell
$base='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$base/shade81-stage.txt" -First 1
$test=@{ PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true; TimeoutSeconds=420 }
$wet=@{ Scenario='Actions'; Snapshot="$base/mix3/day240/g0000000001-manual.tcesave"; ValidateTrails=$true }
./tools/test-unreal.ps1 @test @wet -FreezeSnapshot -FocusX 800 -FocusY 1980 -Zoom 1050 -Yaw 90 -RequireWetShade
./tools/test-unreal.ps1 @test @wet -LiveSnapshot -LiveRate 1 -FocusX 800 -FocusY 1980 -Zoom 4200 -Yaw 90
./tools/test-unreal.ps1 @test @wet -LiveSnapshot -LiveRate 1 -FocusX 817 -FocusY 1940 -Zoom 4300 -Yaw 245 -ValidateBuildingBatches
```

Use the local `tread80-stage.txt` package without the new switch for
the comparison. The sky still lacks cloud forms. No timing of rain
bursts can be inferred from daily totals. Roof repetition, sparse
yards and rigid silhouettes remain evident against the README art.

## Through the doorway

[![Orla at the opening between the two measured posts](M3DoorwayFollow.jpg)](M3DoorwayFollow.mp4)

[New follow view](M3DoorwayFollow.mp4) · [Previous walk](M3RepairApproach.mp4)

The old view traced the floor through a closed wall polygon. At the
threshold it reached 78° and changed pitch by 39° in one frame. It
jumped wide for an instant as repair work began. The observer now
measures the two posts at the doorway, turns during the queue and
pivot and lifts its aim to the upper body. It keeps a shorter setback
near obstacles, with separate limits for the canopy and trunk. A
manual orbit still takes precedence. The work pose inherits the actual
camera distance. The watched household and its labour are unchanged.

The clip uses 255 captured frames (16.65 s, 1584×1120 crop, original
timing) from `jamb79-26`, before the final tight-space adjustment
on Dara's route. At 1440p the earlier `lens79-26` baseline measured
39.06° of pitch change and 563.07 cm of camera movement in a single
step. These peaks are per captured frame and depend on frame rate.
The first fix still reached 69.05° following Dara past a tree and a
neighbouring roof. Lowering the eye as the boom shortens kept the
same 65° check.

| Worker | Views | Peak pitch ° | Peak pitch step ° | Peak camera step cm | Views through opening |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dara 20 | 190 | 61.61 | 3.59 | 46.45 | 8 |
| Gilda 22 | 176 | 50.84 | 2.29 | 49.70 | 10 |
| Orla 26 | 200 | 43.18 | 2.16 | 93.53 | 12 |
| Gilmar 28 | 1,726 | 45.43 | 0.33 | 6.43 | 119 |

In the final package all four approaches had zero detected
obstructions, missed frames and handoff displacement. The unrecorded
walk has more samples, so its per-frame steps are smaller.

The new check reads the installed roof and the detailed face transform
through the first 15 frames of work. It checks the view against the
wall ring, opening, nearby structures and trunks. It cannot detect
every leaf, passing body or shadow. The full covering still switches
in a single frame. People still look stiff compared with the concepts.

Use the [repair replay](#out-to-mend-the-roof) with
`tread80-stage.txt`. Add `-RequireApproachView` to every approach.
Record people 20, 22 and 26 with `-RecordFrames -CaptureSeconds 24`
and leave 28 unrecorded. For older packages omit the new flag.
These commands use local fixtures and the project root.

## Worn ground underfoot

| Earlier | Same ground with compacted soil |
| --- | --- |
| [![Previous uniform tread](M3TrailTreadBefore.jpg)](M3TrailTreadBefore.jpg) | [![Broken trail edges and lighter compacted soil](M3TrailTread.jpg)](M3TrailTread.jpg) |

Seed 2, day 545 at noon, 1,363 people, 389 buildings, surveyed
wear 0.8172 at (796, 4720) m. Both views use the same save and
camera. The trail texture already combines wear and distance from
the traced line. The ground shader now uses it to blend pale packed
soil with darker, looser edges, a shallow normal gradient and a
different damp response. It reuses the scanned surface and clods,
with no new texture fetch or mesh. Routes, collision, vegetation
exclusions and the kernel's wear model are unchanged.

The comparison averages luma in 12 px squares in the original PNGs.
Centre variation (standard deviation) rose from 3.88 to 10.29.
Mean absolute change was 8.27 levels in the centre, 7.83 and 7.26
on the two shoulders and 0.10 away from the path. The wide view
still looks mottled. This measures local contrast alone.

Win64 Development at 2560×1440 on the RTX 4070 Ti. The frozen close
view averaged 6.574 ms (p99 7.422, GPU mean 6.066, 1,522 frames,
2,963.8 MiB resident). The previous stage averaged 6.551 ms (p99
7.303, GPU mean 6.045). Both surveyed 581 segments. All 72 tested
centres were present and no checked grass, tree roots or stocks
overlapped. Three overlapping cache windows at zoom 1450 matched
exactly. The wide view averaged 6.730 ms (p99 7.660).

The wet save had 130 people and correctly failed the Village minimum
of 200. Actions at the same surveyed focus passed with 20.997 mm of
rain, saturated soil and all 146 sampled centres present. Wet soil
reads clearly but the hard tree shadows look sunny in heavy rain.
The winter run reached day 300 with a snow line at zero, full dormancy
and no standing crops (mean 10.068 ms, p99 11.619). The live 528-person
village had 37 occupied homes within 40 m, 110 local residents and
7,059 building instances in 25 pools. Mean frame time was 6.818 ms,
p99 8.415, GPU mean 6.345, game thread mean 2.130 and working set
3,048 MiB over 1,467 samples. This is one neighbourhood. The roofs
look very similar and much of the space between houses looks bare.

```powershell
$base='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$base/tread80-stage.txt" -First 1
$e='D:/TCE-build-staging/evidence'
$test=@{ PackageDirectory="$stage/Windows"; EvidenceRoot=$e; Require1440p=$true }
$path=@{ Scenario='Village'; TrailView=$true; FreezeSnapshot=$true; Yaw=90 }
$noon="$base/seed2-1600-day545-noon/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @test @path -Snapshot $noon -Zoom 600 -RequireTrailTaper -RequireTrailStockClearance
./tools/test-unreal.ps1 @test @path -Snapshot $noon -Zoom 1450 -RequireTrailTaper -ValidateCrowdContact -ValidateTrailCache
./tools/test-unreal.ps1 @test -Scenario Actions -FreezeSnapshot -Yaw 90 -FocusX 800 -FocusY 1980 -Snapshot "$base/mix3/day240/g0000000001-manual.tcesave" -Zoom 1050 -ValidateTrails
./tools/test-unreal.ps1 @test -Scenario Winter -ValidateFoliage
python tools/check-trail-surface.py "$e/d6a56bc9800a4973914fee078ba0d8c7" "$e/4a90377b73d043b7a44a06ffda200e6d"
```

Use `jamb79-stage.txt` for the earlier dry view. The comparison
tool needs FFmpeg and Python. Use `--wide` only for the zoom 1450 comparison.

## Out to mend the roof

[![Orla outside home 70](M3RepairApproach.jpg)](M3RepairApproach.mp4)

[Watch the 18-second walk](M3RepairApproach.mp4). This is a crop of
277 live frames from the packaged observer. At first the four people
at home 70 used to stand on top of each other, then jump to the eaves.
Now they wait in separate places. In this save Gilmar and Orla have
already been building for hours when the covering first reports work
at 11:15. The observer waits for that evidence. It staggers departures,
fits the walk through the opening and steps up to the actual work
surface. The route and queue interpolate a change of pose at normal
speed. They spend no extra kernel time or materials. A change of site,
trip or incompatible activity cancels the transition.

| Resident | Home | Support | Walk (m) | Closest crew spacing (cm) | Hand error at press (cm) |
| --- | ---: | --- | ---: | ---: | ---: |
| Orla 26 | 70 | plank | 22.88 | 72.00 | 0.016 |
| Gilmar 28 | 70 | ground | 21.01 | 91.90 | 0.017 |
| Dara 20 | 77 | plank | 21.57 | 91.90 | 0.003 |
| Gilda 22 | 77 | ground | 17.81 | 107.51 | 0.005 |

Initially the supporting shoe missed the boards by nearly 10 cm on
two climbs. Only the swinging foot now blends heights. The four runs
reported 0.000 cm supporting sole error at logged precision. The check
samples uploaded poses from inside through the doorway to actual
contact. The two crews also passed the return checks. The old local
fixture reports a content fingerprint difference. Test copies verified
all 52 chunks. Keep the source untouched.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/ledge77-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'; Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/before/g0000000001-manual.tcesave'
    LiveSnapshot=$true; LiveRate=1; Zoom=650; Require1440p=$true}
./tools/test-unreal.ps1 @run -FocusPerson 26 -AdvanceBeforeActions 659 -Yaw 89 -RequireRepairApproach 70 -RecordFrames -CaptureSeconds 24
./tools/test-unreal.ps1 @run -FocusPerson 28 -AdvanceBeforeActions 659 -Yaw 89 -RequireRepairApproach 70
foreach ($person in 20,22) {
    ./tools/test-unreal.ps1 @run -FocusPerson $person -AdvanceBeforeActions 682 -Yaw -64 -RequireRepairApproach 77
}
```

The steep camera swing, sudden roof cutaway and generic gestures
before a component is known still stand out against the README concepts.
This check covers a witnessed repair transition at the same home.
It leaves general crowd navigation and material pickup open.

## Occupied homes at dawn

[![Seed 7 in year four, with a rectangular building at lower left](M3OccupiedHomes.jpg)](M3OccupiedHomes.jpg)

The test checks the installed covering against the building it belongs
to, then counts homes with residents placed indoors within 40 m of the
focus. The circle extends beyond this crop. The run must advance at 1x,
with synchronized sites, no indoor overflow and at least 100 timed frames.
The optional p99 limit below budgets one 60 Hz frame. Both June runs
advanced 23 simulated minutes, with 128 detailed rigs across the scene.
The separate 1,709-person grain run correctly failed the occupancy
requirement with zero complete roofs despite 381 buildings.

| Seed 7 save | Total people | Covered / occupied nearby | People inside nearby | Total building instances | Samples | Frame mean / p99 ms | GPU mean ms | Mean draws | Resident MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Day 465 | 496 | 30 / 28 | 91 | 6,576 | 1,485 | 6.741 / 8.344 | 6.271 | 202 | 3,022.5 |
| Day 1195 | 528 | 38 / 37 | 110 | 7,059 | 1,484 | 6.744 / 8.394 | 6.264 | 206 | 3,058.0 |

Win64 Development, RTX 4070 Ti at 2560×1440, unrecorded with CSV
profiling. Draw counts use the CSV window (one fewer frame). On day
1195, 418 people had indoor places across the map and all 25 trips
had paths. The game and render threads averaged 2.145 and 6.737 ms.
The same view without CSV on the preceding package averaged 6.657 ms
(p99 8.389). These are short fixed views. Dense cities, streaming,
sustained full-detail crowds and other climates still need testing.

```powershell
$root='C:/TCE/recordings'
$stage=Get-Content "$root/m3-large-settlement/street78-stage.txt" -First 1
$village=@{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'; LiveSnapshot=$true; LiveRate=1; Zoom=5400; Yaw=196
    ValidateCrowdContact=$true; MinimumOccupiedHomes=20; MaxNeighborhoodP99Ms=16.667; ProfileFrames=$true}
./tools/test-unreal.ps1 @village -FocusX 7012 -FocusY 2812 -Snapshot "$root/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave"
./tools/test-unreal.ps1 @village -FocusX 7013 -FocusY 2803 -Snapshot "$root/m3-relief-settlement/seed7-day465/g0000000001-manual.tcesave"
```

Although the later map has 100 measured roof profiles, distance
flattens the thatch into similar cones. The README village concepts
have much stronger ground detail between homes. Look next at how
well the kernel's traffic wear, cleared edges and plant cover survive
at this distance.

## Resting ground

| Earlier soil | Weathered margin and surface relief |
| --- | --- |
| ![Smooth surface of the nearest plot](M3FallowBefore.jpg) | ![Shallow relief across the same plot](M3FallowAfter.jpg) |

Both images are equal crops from frozen day 545 at noon. In the
180 m field window the kernel reports eight fallow plots, with
soil water from 0.4477 to 0.7062. Both builds fitted 15,441 m² with
1,124 triangles, 2,980 fallow vertices and no planted instances.

The material uses the same world-space samples as the existing
ground cover and crop shading. Moisture increases contrast in
shallow hollows. An irregular band exposes the terrain inside the
worked boundary. Relief fades as clods become smaller than a pixel.
This changes shading only. The rectangular plots are still obvious
from above, especially where several lie side by side.

The check samples every other pixel in x 540–835 and y 525–645
of the full 1440p image. Standard deviation of grey in the patch
rose from 4.23 to 5.62 with mean near 127.81 in both builds.
The previous frame failed the new check. The repeat passed with
5.62 across 9,028 samples. Its mean / p99 frame time was
6.722 / 7.489 ms with GPU mean 6.265 ms. These are paused views.

A live 10× harvest of field 82 again moved 75 of 625 sites to the
cut pool before capture. No placement errors. This time crop update
and ground fit took 0.059 and 0.179 ms respectively. Logs are in
`recordings/m3-large-settlement/earth76-*.log`. The previous control
is `rim75-plots`.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/earth76-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'; Require1440p=$true}
./tools/test-unreal.ps1 @run -Scenario Actions -Snapshot "$root/seed2-1600-day545-noon/g0000000001-manual.tcesave" -FocusX 796 -FocusY 4740 -Zoom 5200 -Yaw 90 -FreezeSnapshot -RequireFallowRelief -ValidateBuildingBatches -ValidateEarthworks -ValidateCrowdContact
./tools/test-unreal.ps1 @run -Scenario Crops -Snapshot "$root/seed12-harvest-82/g0000000003-manual.tcesave" -Zoom 1800 -ValidateFoliage -RequireHarvestReuse -HarvestRate 10
```

## From the yard to the hearth

[Follow Gilda as she finishes her shift](M3YardReturn.mp4).
The clip uses the recorded timing of 269 frames from a live 1440p run.
The interface is cropped out. Another worker stays on the platform.

![Gilda at the edge of the repair yard](M3YardReturn.jpg)

The previous observer could connect a platform to the household meal,
but a helper on the ground disappeared through the wall in one frame.
In the same save Gilda and Gilmar each decide to eat at their own home.
The kernel reports the new activity immediately. There is no travel
order within the plot. Unreal now keeps the last observed stance,
lets the wrists drop as the worker straightens, turns on planted feet,
and walks around the roof to the door. The two ground helpers are 15.
Their strides, hip measurements and contact positions use their stature.

The close camera clears the covering ahead of the head at the eave.
The wall polygon still controls room entry. An intermediate build
lost the second worker's contact during this cutaway. The probe now
checks that the hidden instance stays in place with zero scale before
using its installed dimensions to measure the continuing repair.

| Person | Home | Start | Walk, m | Largest wrist step, cm | Eave samples | Meal samples |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Gilda | 77 | Ground | 18.64 | 8.70 | 8 | 33 |
| Gilmar | 70 | Ground | 23.05 | 10.29 | 7 | 28 |
| Dara | 77 | Plank | 23.93 | 6.97 | 8 | 24 |
| Orla | 70 | Plank | 24.65 | 6.79 | 7 | 19 |

All four passed at 1× with three samples each through the centre
of the door. Maximum horizontal hip displacement was 16.08 cm per
sample. The nearest supporting sole measured 0.000 cm from the
surface to logged precision. Orla's partner continued working for
242 samples, with no measured stance drift. Dara's view passed the
tree clearance and shade checks (260 dark samples of 3,500).
These are variable-rate readbacks. Use an unrecorded run for timing.

The renderer cancels the walk on a new trip, activity, invalidated
home or accelerated run. This applies to observed repairs at round
homes followed by a meal. For the approach to a newly identified repair, see
[Out to mend the roof](#out-to-mend-the-roof). Other activities and
general navigation between residents remain open.
Against the README concepts the yard still looks bare. The rim is a
smooth edge and the room has little beyond the hearth. The roof
cutaway is abrupt.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/rim75-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
    LiveSnapshot=$true
    LiveRate=1
    Zoom=650
    Require1440p=$true
    ValidateBuildingBatches=$true
    RecordFrames=$true
}
./tools/test-unreal.ps1 @run -FocusPerson 22 -AdvanceBeforeActions 204 -Yaw -64 -RequireGroundReturn 77 -CaptureSeconds 16
./tools/test-unreal.ps1 @run -FocusPerson 28 -AdvanceBeforeActions 200 -Yaw 89 -RequireGroundReturn 70 -CaptureSeconds 18
./tools/test-unreal.ps1 @run -FocusPerson 20 -AdvanceBeforeActions 213 -Yaw 0 -RequireReturnHome -RequireReturnClearance -RequireYardShade -CaptureSeconds 16
./tools/test-unreal.ps1 @run -FocusPerson 26 -AdvanceBeforeActions 204 -Yaw 24 -RequireReturnHome -TraceRepairPair 70 -RequireRepairDeparture -CaptureSeconds 16
```

The seed 7 upkeep save reports a content mismatch. All 52 chunks
verified before the runs. Only the copies in the evidence folders
advanced. Logs are under `recordings/m3-large-settlement/rim75-*.log`.

### Settlement checks on the same package

![Willowstead with unfinished roofs framing the paths](M3WillowsteadReturn.jpg)

Unrecorded live Actions at 1×, 2560 × 1440, RTX 4070 Ti.
Each run checked crowd contact and building batches. Times are ms.

| Log suffix | People / detailed | Buildings / instances | Planted clusters | Frames | Mean / p99 | Game / render / GPU mean | Resident MiB |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: |
| town | 1,363 / 80 | 389 / 27,219 | 0 | 1,394 | 7.177 / 8.971 | 2.296 / 7.167 / 6.718 | 2,247.8 |
| grain | 1,709 / 128 | 381 / 26,459 | 2,686 headed | 1,165 | 8.584 / 10.247 | 2.741 / 8.578 / 8.068 | 2,259.5 |
| 10k | 10,024 / 128 | 1,899 / 12,148 | 5,646 seedlings | 1,122 | 8.925 / 12.536 | 7.633 / 6.266 / 6.595 | 2,683.4 |

The grain view above shows many partial roofs. The 10k view contains
mostly posts. The camera, weather and development stage differ.
These samples cannot isolate a cost per resident or predict a built city.
In a separate 10× harvest test, 75 sites moved from standing to cut
on field 82 before capture, leaving 350 standing and 275 cut. The
crop update took 0.107 ms and fitting the surface took 0.249 ms.

```powershell
$bench=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    LiveSnapshot=$true
    LiveRate=1
    Require1440p=$true
    ValidateBuildingBatches=$true
    ValidateCrowdContact=$true
}
./tools/test-unreal.ps1 @bench -Snapshot "$root/seed2-1600-day545-noon/g0000000001-manual.tcesave" -FocusX 796 -FocusY 4740 -Zoom 5200 -Yaw 90
./tools/test-unreal.ps1 @bench -Snapshot "$root/minimum-long485/g0000000001-manual.tcesave" -FocusX 744.94 -FocusY 4646.56 -Zoom 5500 -Yaw 90
$early='D:/TCE-build-staging/evidence/2a691ee4f1e94dfe986ffa52a7490294/worlds/07070707070707070707070707070707/g0000000001-manual.tcesave'
./tools/test-unreal.ps1 @bench -Snapshot $early -FocusX 357 -FocusY 4357 -Zoom 1280 -Yaw 105
```

## Low sun in the repair yard

[Follow Dara from the platform to her meal](M3LateShift.mp4).
This time the camera uses the default sky. Another resident stays
at work on the ground. The clip keeps the timing of 268 frames
recorded at 1440p, with the interface cropped out.

![Dara leaving the repair platform](M3LateShift.jpg)

| Previous default | Revised default |
|---|---|
| ![Dara mostly in silhouette](M3LateBefore.jpg) | ![Collar and sleeve visible in the shade](M3LateAfter.jpg) |

Both crops show frame 10 at 5.529 seconds, minute 1489901.
The sun is still above the horizon but a single roof can shade
the whole yard. Keep the existing close-range shadow adjustment
until the sun gets lower. Fade it out as the vertical component
of the sunlight direction falls from 0.12 to 0.015. The physical
sun direction, weather, exposure at night and distant views stay
independent of this change.

- In the 150 × 280 patch around the upper body (x 1160–1309,
  y 560–839), the share below 16 on the 8-bit grey scale fell
  from 24.43% to 7.36%. The median rose from 38 to 58. The
  [live sky experiment](#past-the-sapling) reached 109 here
  but lost riverbank detail at night. It remains optional.
- At the end of the clip the sun was 6.31° above the horizon
  and local shadow contrast was 0.6512. Dara crossed the door
  and ate inside. No adjacent roof or trunk blocked the adjusted
  camera in 175 outside samples. Her own roof can still hide her.
- For the controls, the median grey over x 110–1809 and y 180–1299
  stayed 95 in Gilda's noon view and 42 in Night. Frame mean and
  p99 in ms were 6.759 / 8.449 and 5.805 / 7.534 respectively.
  These controls ran without video capture. GPU time during the
  recorded walk averaged 21.033 ms. The yard remains cool and
  sparsely furnished compared with the concept art.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/shade74-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
    LiveSnapshot=$true
    LiveRate=1
    Zoom=650
    Require1440p=$true
    ValidateBuildingBatches=$true
    RecordFrames=$true
    CaptureSeconds=16
    RequireReturnHome=$true
}
./tools/test-unreal.ps1 @run -FocusPerson 20 -AdvanceBeforeActions 213 -Yaw 0 -RequireReturnClearance -RequireYardShade
```

The optional pixel check uses 3,500 regularly spaced samples
within the patch and requires the expected time, household and
return trace. It rejected the previous default capture. This
threshold applies only to this framing and save. All 52 chunks
verify despite the older save's content difference warning.

## A foothold in the yard

[Watch Gilda press the reed ends](M3YardCrew.mp4) from the ground
beside the occupied platform at house 77. This is the same lived
November upkeep save as [the neighbouring household](#at-the-edge-of-the-thatch).
The clip retains the timing of 102 frames at 1× with the experimental
sky. The view is cropped from 1440p.

![Gilda and two neighbours at the edge of the roof](M3YardCrew.jpg)

The previous rig drew each foot with a scaled copy of the head
primitive. Each detailed resident now has mirrored bare feet
with a heel, arch and five toes. Here are matching 420 × 330 crops
of Gilmar at house 70, frame 22 in both quarter-speed captures.

| Previous | Current |
|---|---|
| ![Rounded feet](M3StanceBefore.jpg) | ![Heels and toes](M3StanceAfter.jpg) |

The new meshes keep the old ankle pivot and sole contact. For
kneeling, the lower leg bends to put the tip of the big toe on
the ground. Blender checks the lowest vertex in that pose. Unreal
checks the imported tip on each side and reads back the rendered
transforms. The 128-person detail cap and distant rigs are unchanged.

- Gilda pressed and released the thatch in 826 samples including
  the lead-in. The probe counted 436 pressed and 141 released
  frames with a maximum joint or contact error of 0.00503 cm.
  Gilmar and the two platform workers passed together over 855 frames.
- Brisa knelt through nine returns of the hand at the workshop
  wall in 2,316 samples. Dara walked 23.93 m from platform to
  meal with zero invalid samples. Tending field 74 also passed.
- To replay, use the `$run` arguments [below](#at-the-edge-of-the-thatch)
  with the new package.

```powershell
$stage=Get-Content "$root/sole73-stage.txt" -First 1
$run.PackageDirectory="$stage/Windows"
./tools/test-unreal.ps1 @run -FocusPerson 22 -RequireGroundRepair 77 -LiveRate 1 -Yaw -64 -Zoom 600
./tools/test-unreal.ps1 @run -FocusPerson 28 -RequireGroundRepair 70 -TraceRepairPair 70 -LiveRate 0.25 -Yaw 89 -Zoom 600
```

The rigid foot still rolls as a single piece. Centre contact
cannot guarantee clearance at every toe on uneven terrain.
The capture shows stiff hands, smooth skin and nearly identical
tunics. The hard shadows and dark seams in the thatch stand out
against the README concepts. These meshes imply no equipment,
inventory, new job or save data.

## At the edge of the thatch

[Watch four people mend the same roof](M3EaveCrew.mp4).
Gilmar, in blue in the foreground, can reach the reed ends from
the yard. The clip preserves the timing of 104 frames from a live
1440p replay at quarter speed with atmospheric lighting.

![Gilmar at the eave of house 70](M3EaveCrew.jpg)

At noon on 1 November of year three, five households in the
seed 7 upkeep save were repairing their coverings. The previous
build showed only nine of the fourteen builders in contact with
the work. Following Gilmar opened a cutaway onto people working
in empty air over the hearth. On the same save and camera bearing,
nine people still worked from platforms and five now reached the
edge from the ground. All fourteen had a brace on the work.

The simulation supplies the active job, resident, building and
repair progress. Unreal checks the existing covering and tries
reachable seams beside the platform. It leaves space at the door
and under each foot. The positions last only while the job and
geometry support them. This does not change who contributes work.

| Resident | House | Speed | Frames checked | Press / release samples | Maximum contact or joint error |
|---|---:|---:|---:|---:|---:|
| Gilmar | 70 | 0.25× | 856 | 354 / 178 | 0.01663 cm |
| Gilmar | 70 | 1× | 809 | 430 / 138 | 0.01663 cm |
| Gilda | 77 | 1× | 807 | 422 / 137 | 0.00503 cm |

These counts include the lead-in. The two residents on the
platform at house 70 stayed 72 cm apart. A negative check asking
for the same ground trace from resident 26 on the plank failed
as intended. All 52 chunks of the older local save verify despite
a content difference warning. Replay from the project root.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/bay72-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
    LiveSnapshot=$true
    Require1440p=$true
    ValidateBuildingBatches=$true
    RecordFrames=$true
    CaptureSeconds=5
    AtmosphericLighting=$true
}
./tools/test-unreal.ps1 @run -FocusPerson 28 -RequireGroundRepair 70 -TraceRepairPair 70 -LiveRate 0.25 -Yaw 89 -Zoom 600
./tools/test-unreal.ps1 @run -FocusPerson 28 -RequireGroundRepair 70 -TraceRepairPair 70 -LiveRate 1 -Yaw 24 -Zoom 780
./tools/test-unreal.ps1 @run -FocusPerson 22 -RequireGroundRepair 77 -LiveRate 1 -Yaw -115 -Zoom 610
```

This view only covers maintenance of an existing round thatch roof.
The kernel does not specify the damaged reed or a path between the
hearth and each seam. Missing access, partial roofs and higher eaves
cannot assume this placement. The simplified bodies, repeated tunics,
fixed fingers and abrupt change between the bright yard and deep
shade stand out against the README concepts. M3 remains open.

## Past the sapling

[Watch Dara leave the scaffold and pass the sapling](M3Yard.mp4).
The camera follows her through the yard to the door. The clip uses
the existing experimental atmospheric lighting and preserves the
timing of 264 frames from the live 1440p replay.

![Dara stepping away from the thatch at house 77](M3Yard.jpg)

At 15:41 in the seed 7 upkeep save, Dara is mending the covering.
Her next reported activity is eating at the same address. The first
[walk home](#home-from-the-roof) passed the movement checks but
lost her behind a neighbouring roof. Changing only the camera still
left her walking through a sapling in both lighting runs.

Unreal now checks the visible woody stems at departure. Where there
is room between the roof edge and a stem, the walk bends towards the
wall and then rejoins the original approach. The landing, door and
meal place stay fixed. The camera looks ahead along this short arc,
moves closer before a roof or crown cuts across the view and eases
out again. The simulation still owns work, hunger and travel. The
curve only connects poses at one address and is discarded on load.

| 1440p live replay | Exterior samples | Unadjusted roof / trunk risks | Hits after adjustment | Peak eye step | Inward bend | Minimum hip to stem |
|---|---:|---:|---:|---:|---:|---:|
| Dara, default | 176 | 32 / 3 | 0 | 61.65 cm | 95.69 cm | 115.17 cm |
| Dara, atmospheric | 172 | 32 / 2 | 0 | 61.56 cm | 95.69 cm | 115.21 cm |
| Orla, default | 182 | 0 / 1 | 0 | 31.29 cm | 0 cm | 241.37 cm |

The risk columns measure the unshortened boom on the same walk.
The checks cover adjacent building footprints and woody stems.
The broad crown envelope overlapped 48 atmospheric samples. At
the sapling the footage shows Dara passing clear of the branches.
Her own eave still hides her for a few frames just before the
cutaway opens. The overhead angle in tight spaces, sparse yards,
repeated clothing, stiff hands and bare rooms remain conspicuous
beside the README concepts. This local adjustment cannot resolve
every blocked yard, crossing resident or change in foliage.

At frame 10 in the crop around Dara's upper body (x 1160–1309,
y 560–839 of the source), the share below 16 on an 8-bit greyscale
fell from 24.2% to 1.0% with the atmospheric option. The yard also
became much lighter. GPU means during recording were 20.86 and
21.67 ms. This comparison leaves the default lighting unchanged.
The local save reports different content and verifies all 52 chunks.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/grove71-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
    LiveSnapshot=$true
    LiveRate=1
    Zoom=650
    Require1440p=$true
    ValidateBuildingBatches=$true
    RecordFrames=$true
    CaptureSeconds=16
    RequireReturnHome=$true
}
./tools/test-unreal.ps1 @run -FocusPerson 26 -AdvanceBeforeActions 204 -Yaw 24 -TraceRepairPair 70 -RequireRepairDeparture
./tools/test-unreal.ps1 @run -FocusPerson 20 -AdvanceBeforeActions 213 -Yaw 0 -RequireReturnClearance
./tools/test-unreal.ps1 @run -FocusPerson 20 -AdvanceBeforeActions 213 -Yaw 0 -RequireReturnClearance -AtmosphericLighting
```


## Home from the roof

[Watch Orla leave the platform](M3Homeward.mp4).
[See how two people fit on the plank](#sharing-a-repair-platform).

![The return along the wall of a round home](M3Homeward.jpg)

The year-three seed 7 save starts at noon. At 15:24, Orla and
resident 27 are working side by side. Ten minutes later the kernel
reports Orla eating at home. She has no trip. Both jobs share one
coordinate, so the earlier build moved her straight from the board
to a place indoors. The roof vanished from the follow view as soon
as she stopped pressing reeds.

At normal speed or slower, Unreal can now connect those two places.
The resident pivots, steps down, takes the side of the house nearest
their stance, ducks at the eave and turns inward at their assigned
place. The camera follows the curve towards the real doorway. The
cutaway still uses the wall polygon. The action panel reports eating
throughout this approach. The route is a visual estimate. It costs
no simulated minutes and cannot delay a new decision.

The clip preserves the timing of 272 frames cropped from a 1440p
capture. Orla covered 24.68 m. The probe measured 180 frames outside,
three at the threshold, 31 inside and 27 at the meal. At least one
sole stayed on its support through the walk within 0.15 cm. Resident
27 held position across 245 samples after departure. The site matched
all nine revision updates. At house 77, resident 20 covered 23.98 m
and settled for 31 samples. Another roof and a tree briefly obscured
that camera. Resident 22 had no plank assignment and correctly failed
the return check on the earlier test build.

An earlier fixed orbit passed through the roof. A second issue showed
up under recording load. Discarding delayed animation time could leave
just one frame at the meal. A bounded clock now recovers the difference.
The side and extended replays passed with 34 and 55 meal frames.
The crowd check also verifies the low eave above a bending resident,
including during this approach.

Limits include single-storey round homes, a known adult stance on the
low repair boards and a place available for the meal. The route does
not check adjoining houses, vegetation or every occupant. Return
trips to the scaffold and changes of work elsewhere can still jump.
Compared with the README concepts, the movement is easier to follow
but the yard is sparse, the late-afternoon shadows are dark and the
people still share a stiff gait. The household room has little
furnishing and the hands carry no visible food.

Replay with the [existing local save](#repairing-an-occupied-home).
The verifier reports changed content and loads all 52 chunks.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/home70-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
    LiveSnapshot=$true
    LiveRate=1
    Zoom=650
    Require1440p=$true
    ValidateBuildingBatches=$true
    RecordFrames=$true
    CaptureSeconds=16
    RequireReturnHome=$true
}
./tools/test-unreal.ps1 @run -FocusPerson 26 -AdvanceBeforeActions 204 -Yaw 24 -TraceRepairPair 70 -RequireRepairDeparture
./tools/test-unreal.ps1 @run -FocusPerson 20 -AdvanceBeforeActions 213 -Yaw 0
```

## Sharing a repair platform

[Watch the two residents mending the thatch](M3RoofCrew.mp4).
Compare [the earlier view of this same crew](#repairing-an-occupied-home).

![Two residents working along the same curved eave](M3RoofCrew.jpg)

The seed 7 household had four builders working at house 70 at
noon. Previously only Orla (26) appeared on the board. When she
left, resident 27 took her place from the centre of the house.
The two now work 72 cm apart, each bracing with one palm while
the other presses along the fitted edge. There is only room for
two. The others retain their reported location. On a partial
covering the second position would extend beyond paid material,
so it stays unavailable.

The cropped still comes from a 1440p replay at 0.25×. Across
2,258 samples, both residents pressed and released. The largest
measured rig error was 0.016 cm. The clip keeps the original
time stamps of 104 frames at 1×. In a separate run from the
same noon save, the kernel advanced 204 minutes to 15:24 before
live playback. The probe measured 764 samples of the pair and
1,025 of resident 27 after Orla left. The remaining worker's
stance stayed fixed across eight paired revision updates.
A second replay from a save at 15:24 also passed.

These are display positions. The kernel owns the work and the
whole covering's condition. Loading a save can choose a different
side of the board. [Stepping off for a meal](#home-from-the-roof) is now visible.
Walking up to the platform and climbing remain open. The two workers make the household labour clearer,
but repeated gestures, similar clothing and sparse yard detail still
stand out beside the README concepts.

Use the [existing natural upkeep save](#repairing-an-occupied-home)
on this PC. It reported changed content and verified all 52 chunks.
The second command follows the shift change from a fixed camera.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/crew69-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot='C:/TCE/recordings/m3-natural-upkeep/seed7-v3/during/g0000000003-manual.tcesave'
    LiveSnapshot=$true
    Require1440p=$true
    TraceRepairPair=70
    FocusX=1754.65
    FocusY=824.33
}
./tools/test-unreal.ps1 @run -WatchBuilder Active -ExpectedAction building -RequireRoundStroke 70 -Zoom 620 -LiveRate 0.25
./tools/test-unreal.ps1 @run -AdvanceBeforeActions 204 -RequireRepairDeparture -LiveRate 1 -Zoom 900 -Yaw 24
./tools/test-unreal.ps1 @run -WatchBuilder Active -ExpectedAction building -RequireRoundStroke 70 -Zoom 620 -LiveRate 1 -RecordFrames
```

## Repairing an occupied home

[Watch the repair](M3Mending.mp4) or press **B** near the house
to follow a builder. [How the household got here](#reed-courses-through-repair)
covers the original natural maintenance run.

![Orla working on the rear edge of the installed roof](M3Mending.jpg)

| Noon, work in progress | Next morning, after resuming the save |
|---|---|
| ![Platform and worker at the right edge](M3Mending-during.jpg) | ![The same house after repair](M3Mending-resumed.jpg) |

The clip preserves the time stamps of 104 frames at 1×. The stills
and video are crops of the packaged simulation.

At noon on seed 7, residents 26, 27, 28 and 31 had individual work
steps at house 70. They shared the building's centre in the save.
The previous view left all four there. Unreal now fits two boards
and seven supports to the ground and the standing thatch. In this
build one adult used the inner board. Others kept their site positions.
An inactive site can have an empty scaffold.

The kernel identifies the entire covering as the component under
repair. To keep the doorway clear the observer chooses a position
near the back, aligned to the eight-chord repeat of the irregular
reed ends. Nothing in this view assigns labour or locates a leak.
A worker can still appear on a board without climbing onto it.
There is no hand placement for a collapsed roof or wall repair yet.

The live 1440p replay at 0.25× followed Orla (26). Both soles met
board 0. The eave stood 83.27 cm above it. Across 2,261 pose samples
the gap between the palms along the rim varied from 13.51 to
26.05 cm. The largest measured rig error was 0.016 cm. The worker
is easier to read against the thatch than in the old overview,
though the hands still repeat one stroke. The yard lacks the wear,
tools and traffic visible in the README reference.

The older saves warned about changed content. Each verified 52
chunks. The seed 7 replay showed 33.75% paid work and a displayed
loss of 0.100526 on group 50333440. The resumed kernel finished
that group at minute 1,491,024. Final loss was zero. Across the
village five active platforms fell to two. Seed 2 had eight bays,
34.81% work and 0.281899 displayed loss at its observed house.
A separate partial-roof test at 3238 checked 355 round platforms,
including 37 diverted to keep entrances clear.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/mend68-stage.txt" -First 1
$evidence='C:/TCE/recordings/m3-natural-upkeep/seed7-v3'
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Require1440p=$true
}
$work=@{
    Snapshot="$evidence/during/g0000000003-manual.tcesave"
    LiveSnapshot=$true
    FocusX=1754.65
    FocusY=824.33
    WatchBuilder='Active'
    ExpectedAction='building'
    RequireRoundStroke=70
}
./tools/test-unreal.ps1 @run -Scenario Actions @work -Zoom 620 -LiveRate 0.25
./tools/test-unreal.ps1 @run -Scenario Actions @work -Zoom 600 -LiveRate 1 -RecordFrames
foreach ($phase in 'during','resumed') {
    ./tools/test-unreal.ps1 @run -Scenario Upkeep -UpkeepEvidence $evidence -RepairPhase $phase -Zoom 1320 -Yaw 62 -ValidateBuildingBatches
}
```

## Flint in hand

[Watch the workshop close up](M3Flint.mp4). Compare the [older
view](#a-maker-at-work) of the same resident and room.

![Resident 32 holding flint at the workshop door](M3Flint.jpg)

The [expansion scenario](#building-a-larger-workshop) supplies a
crowded sickle firm, a small shell, knowledge and timber. After that
setup the simulation decides who works. Resident 32 was making sickles for firm 68
in the original workshop while 74 was going up. Resident 27 did the
same job in a different save. In both cases the owner could supply
the 300 g of flint and 500 g of timber for a unit. Neither replay assigned
a worker for the camera.

Wire 1.119 reports the first material of a qualifying manual tool
recipe. The kernel checks the available inputs, including eligible
intermediates. The estimate covers at most one unit per worker.
Other workers can draw on the same stock. Nothing is reserved,
consumed or credited by the observer. A completed sickle, a strike
and the shape of a real stone cannot be inferred from this reading.

Unreal resolves the flint good on connection. For a detailed resident
at work it scales a shared stone mesh by the cube root of the available
mass relative to 300 g, capped at full size. Pieces below 50 g and
unsupported materials use the empty pose. Fingers curl further around
a smaller piece. The moving hand meets the opposite face of the stone.
The 1440p run sampled 2,339 poses. The wrist bent at most 23.51° and
the fingertip reference reached within 2 mm of the top. These are
checks on rig positions. The video shows the fingers, which bend in
the material shader. It preserves the logged timing of 98 frames at
1×. The still is cropped from a separate 0.25× replay.

Two **stock controls** changed only the owner's flint in copies of the
first save. The grip rose from 0.730 to 0.801 with 120 g. At zero
the hands stayed empty even while the firm showed one worker.
A separate 6× run reached zero workers. The fingers still move
together and the free hand seems to examine the stone. The workshop
lacks the equipment, worn surfaces and yard activity that would help
it read as a workplace from farther away in the README valley view.

Use the local save below or [capture another](#a-maker-at-work).
The mass check applies to this save. A different run can lead to
another activity, supply or location.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$folder="$root/detect64"
if (!(Test-Path "$folder/maker.json")) { throw 'No maker observed' }
$m=Get-Content "$folder/maker.json" -Raw | ConvertFrom-Json
$stage=Get-Content "$root/hands67-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot=$m.save
    FocusX=$m.firm_site[0]
    FocusY=$m.firm_site[1]
    InspectSite=$m.old_building
    ExpectedFirm=$m.firm
    ExpectedFirmHands=$m.at_work
    TraceMaker=$m.maker_at_old_site
    SiteZoom=175
    LiveSnapshot=$true
    RequireInteriorFloor=$true
    Require1440p=$true
}
./tools/test-unreal.ps1 @run -ExpectedToolstoneGrams 300 -Yaw 134 -LiveRate 0.25
./tools/test-unreal.ps1 @run -RequireToolstone -Yaw 116 -LiveRate 1 -RecordFrames
```


## A maker at work

[Watch the five-second recording](M3Maker.mp4) or press **R** by
a workshop and roll the wheel inward. The cutaway brings the camera
down to the work. **G** switches to the firm's other building.

![Resident 32 in the original workshop at 08:05](M3Maker.jpg)

The [replacement test](#building-a-larger-workshop) starts with a
small shop, crowding, knowledge and timber. After setup the kernel
chooses the work. The new optional hourly check found resident 32 in a
work step for firm 68 at minute 176160. The resident was at site 67,
with no active trip. Site 74 still had walls going up. It showed five
planned places, while 67 had two usable places. Both correctly showed
one person working **across the firm**. A separate live run from
minute 176130 showed zero by 176273. An earlier seed 3 save put
resident 27 at 67 while 76 was under construction.

The 1440p replay measured 2,430 samples on resident 32. The higher
wrist moved through 22.90 cm vertically. The two palms stayed at least
19.25 cm apart. Both shoulders remained inside the tunic and the
32 cm arm segments met at the elbows and wrists within 0.1 cm. A
deliberately wrong request for 27 in this save failed despite a
positive firm count. The clip preserves the logged timing of 106
frames at 1×. The still uses a separate 0.25× run. Both are cropped
to keep the observer readout and omit the web panel.

An earlier fit left a gap at the shoulder. The lower, narrower stance
now meets the fabric while the wrist turns. The bare room, stiff
fingers and empty hands still make the motion hard to interpret.
The README concept shows busy yards, varied vegetation and much richer
materials. This earlier build had no workpiece reading. Neither save
reported fixed equipment. A separate **synthetic control** with half
a unit of oven stock at 76 checked the name, quantity and crew readout.
There is no rendered oven or inferred production.

To generate a fresh save from the repository root, run the existing
scenario with evidence enabled. A run can miss the work step. The
test does not insert a worker to guarantee a capture.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$folder="$root/workshop-$([guid]::NewGuid().ToString('N'))"
$previous=$env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE
Push-Location kernel
try {
    $env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE=$folder
    cargo test --locked --profile simcheck -p civ-sim --test homes a_crowded_workshop_begins -- --nocapture
    if ($LASTEXITCODE) { throw 'Workshop scenario failed' }
} finally {
    $env:TCE_WORKSHOP_REPLACEMENT_EVIDENCE=$previous
    Pop-Location
}
```

For the recorded world use `$folder="$root/detect64"` instead.
The focus of the growth report is the new site. Use `firm_site`
to see the operating shop. A fresh save near the end of a work
step may report a different count by the end of the live check.

```powershell
if (!(Test-Path "$folder/maker.json")) { throw 'No maker observed' }
$m=Get-Content "$folder/maker.json" -Raw | ConvertFrom-Json
$stage=Get-Content "$root/firm64-stage.txt" -First 1
$run=@{
    PackageDirectory="$stage/Windows"
    EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Actions'
    Snapshot=$m.save
    FocusX=$m.firm_site[0]
    FocusY=$m.firm_site[1]
    InspectSite=$m.old_building
    ExpectedFirm=$m.firm
    ExpectedFirmHands=$m.at_work
    TraceMaker=$m.maker_at_old_site
    SiteZoom=175
    LiveSnapshot=$true
    RequireInteriorFloor=$true
    Require1440p=$true
}
./tools/test-unreal.ps1 @run -Yaw 134 -LiveRate 0.25
./tools/test-unreal.ps1 @run -Yaw 110 -LiveRate 1 -RecordFrames
```

## Following a workshop move

Press **R** near a building to inspect the site. During construction
the observer keeps the paid frame and covering visible. Once the kernel
reports a usable roof, the camera can look down into the room. Press
**G** while two buildings name the same firm to see its other site.
Pan away or press **R** to leave. Zooming out closes the cutaway.

| Day 60 in the seed 3 replay | Day 90 |
| --- | --- |
| ![Replacement frame at 95 percent of the framing stage](M3WorkshopFrame.jpg) | ![Brisa's new 30 square metre workshop](M3WorkshopRoom.jpg) |
| ![Brisa's original workshop](M3WorkshopOldRoom.jpg) | ![Alma's firm now uses the original shell](M3WorkshopSuccessor.jpg) |

The [replacement test](#building-a-larger-workshop) supplies initial crowding,
resources and knowledge. The household chooses the design and location
and pays for the work. Brisa's sickle firm (68) has two places at 67 and
five planned at 76. At day 90, 76 has the finished floor and 67 belongs
to Alma's spear firm (122). No link remains between them. These views
show assignments and capacity. [A maker at work](#a-maker-at-work)
checks activity separately. The sparse room and bare yards
fall well short of the density and surface detail in the README concepts.

The 1440p crops retain the site readout. The frame and successor
use the first package (`b3370f80`). The two other views use
`bda5c322`, with the earthen floor shading fitted to the room and
threshold. The probe checked the 15 and 30 m² floor projections and
every cutaway member, including unchanged neighbouring roofs.

The newer `press-builder` save has a different replacement, 74.
The first 15-second live check ended at 62% thatching, correctly
failing the finished-floor requirement. From the same save, the longer
recorded run advanced from minute 190440 to 221760. It opened the
cutaway and showed first 15 m² and then 30 m² of paid floor, with
23 paired updates and zero expiries. At capture the firm was still
68 and the link to 67 was gone. The 111-frame recording measured
44.961 ms average frame time during capture, including readback.
Without frame recording, the repeat reached minute 223200 with 24
paired updates and zero expiries. The final ten seconds averaged 5.479 ms
per frame, p99 6.251 ms (40 residents, 1,826 samples). The progression
check rejected a frozen, already finished site as a negative control.

To replay locally from the repository root, use the existing evidence
directory and package. The PowerShell checks expect these particular
snapshots. Freshly generated worlds can have different ids and timing.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/work61-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot='D:/TCE-build-staging/evidence';Scenario='Actions';FocusX=604.27;FocusY=2166.15;Yaw=196;Require1440p=$true;ExpectedFirm=68}
$old='C:/TCE/recordings/m3-workshop-replacement/seed3-verified'
./tools/test-unreal.ps1 @run -Snapshot "$old/day60/g0000000001-manual.tcesave" -FreezeSnapshot -InspectSite 76 -ExpectedRelatedSite 67 -ExpectedSiteStage 1 -ExpectedWorkPlaces 5
./tools/test-unreal.ps1 @run -Snapshot "$old/day60/g0000000001-manual.tcesave" -FreezeSnapshot -VisitRelatedSite -InspectSite 67 -ExpectedRelatedSite 76 -ExpectedWorkPlaces 2 -RequireInteriorFloor
./tools/test-unreal.ps1 @run -Snapshot "$old/day90/g0000000001-manual.tcesave" -FreezeSnapshot -InspectSite 76 -ExpectedRelatedSite 0 -ExpectedWorkPlaces 5 -RequireInteriorFloor
$b=Get-Content "$root/press-builder/roof-underway.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -LiveSnapshot -LiveRate 600 -InspectSite 74 -ExpectedRelatedSite 0 -ExpectedSiteStage 5 -RequireFloorAdvance -CaptureStart 80
```

## Faces at the doorway

| Earlier close view | Revised close view |
| --- | --- |
| ![Original eyes and hidden mouth](M3PortraitBefore.jpg) | ![Same residents with revised faces and necks](M3Portrait.jpg) |

Both images crop the same camera in the advancing entrance 2103
replay below, at quarter speed. The resident on the left has stepped
aside. The new face has a visible mouth and bridge, recessed eyes,
lids and a narrower neck joining the moving collar and skull. The
silhouette, hair mass, rigid sleeves and expressions still look
stylised. Age and sleep come from the kernel. Hair tone, the onset
of greying and head proportions are stable visual estimates per id.
The closed eye effect changes surface colour only.

Blender 5.2.3 exported and reimported the original 5,912-triangle head
with one slot. The test checks its three UV regions and the positions
of the eyes, lips, nose and upper and lower limits. The first packaged
check rejected tiny differences in the greying blend. The final probe
keeps exact comparisons for pigment and sleep, measures greying error
to a tolerance of 0.000001 and checks the neck ends within 0.15 cm.
The household and crossing measured 0.000000075 and 0.000000179
respectively. Neck error rounded to 0.00000 cm in both.

At entrance 2368 the probe read 128 detailed residents, 70 pigment
values, nine greying and 71 with closed eyes. At entrance 2103 the
traveller cleared the eave by 5.66 cm, or 5.67 cm with the injected
80 ms delay. See `recordings/m3-large-settlement/base57-door.log`,
`face57-*.log`, `face58-*.log` and `face59-*.log`. To check the mixed
household with the current package, use the entrance 2368 command
in this record with `-RequirePortraitMix`.

## Wet ground around the foundations

![Live spring construction at 06:22](M3SpringFootings.jpg)

| Before the soil change | After |
| --- | --- |
| ![Damp ground around the posts](M3SoilDampBefore.jpg) | ![Light on clods in the same opening](M3SoilDamp.jpg) |
| ![Dry yard beside the path](M3SoilDryBefore.jpg) | ![Dry soil at noon](M3SoilDry.jpg) |

The matched crops use fit55 and soil56 with the same grass instances.
The spring world reported 4.972 mm of precipitation and 0.8592 soil
saturation. At noon in late summer the second world reported 0 mm and
0.0452. The effect is most visible between the post holes. Light catches
the higher grains while the lower areas appear darker on wet days.
This adds no water, collision or terrain displacement. Broad empty yards,
repeated posts and the pale thin line beside the path still stand out
against the more varied ground in the concept art.

The earlier grass comparison uses base55 and fit55. Shortened patches
fit without encroaching on other land. At 10,024 people the same 19,321
candidates yielded 1,840 plants against 1,681 before. At 1,709 people
the count rose from 5,272 to 5,400. Full scans agreed with the spatial
index. The independent instance check found exactly 159 and 128 fits.
The disabled verge gave zero. The 470-segment morning and 581-segment
noon surveys found no grass, tree or stock overlap on the tread.

The advancing spring world with 1,899 buildings averaged 9.263 ms over
1,080 frames at 1440p, p99 12.884 ms, GPU mean 6.505 ms and 3,401 MiB
resident. Kernel tests ran concurrently. Use this as a functional load
check only. Winter and Smoke with collision and save/load passed.
See `recordings/m3-large-settlement/{base55,fit55,soil56}-*.log` locally.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$stage = Get-Content "$root/face59-stage.txt" -First 1
$scene = @{PackageDirectory="$stage/Windows"; Require1440p=$true; ValidateBuildingBatches=$true}
$early = @{Snapshot="$root/seed2-10000-day30/g0000000001-manual.tcesave"; FocusX=357; FocusY=4357; Zoom=1280; Yaw=105}
$yard = @{FocusX=796; FocusY=4720; Zoom=1150; Yaw=335; FreezeSnapshot=$true; ValidateTrails=$true}
./tools/test-unreal.ps1 @scene @early -Scenario Actions -FreezeSnapshot -RequireFittedGrass
./tools/test-unreal.ps1 @scene @early -Scenario Actions -LiveSnapshot
./tools/test-unreal.ps1 @scene @yard -Scenario Village -Snapshot "$root/minimum-long485/g0000000001-manual.tcesave" -RequireFittedGrass
./tools/test-unreal.ps1 @scene @yard -Scenario Village -Snapshot "$root/seed2-1600-day545-noon/g0000000001-manual.tcesave" -RequireFittedGrass -RequireVariedSoil
```

## Making room outside

| Before | After |
| --- | --- |
| ![Two figures coinciding after their trips](M3WaitingBefore.jpg) | ![Separate household members outside the door](M3WaitingAfter.jpg) |

[Watch the approach](M3Waiting.mp4). The person nearest the camera
turns and steps left as the second comes out. The clip keeps the timing
of 98 recorded frames over 4.95 seconds, kernel minutes 783723–783725.
Recording took 50.61 ms per frame on average. The first passing pair
advances as much as 42.58 cm between recorded frames. Use the runs
without recording for timing and spacing measurements.

In the 1,709-person save, trips 9017561 and 9017571 passed each
other correctly. The overlap followed another trip, 9017597. When
resident 1365 finished it, both 1363 and 1365 reported (690.28, 4517.46)
metres. Previously their rendered positions also coincided. Now the
idle person steps aside locally. This is an observer estimate. The
simulation has no new trip, relationship or rule of etiquette.

To replay locally, point `$stage` at the checkpoint
package or at another fresh build. Use a fresh evidence folder per run.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$stage = Get-Content "$root/walk54-stage.txt" -First 1
$door = @{Scenario='Actions'; PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
          Snapshot="$root/minimum-long485/g0000000001-manual.tcesave"; Zoom=600; Entrance=2103
          LiveSnapshot=$true; Require1440p=$true; ExpectedEave='Duck'; RequirePassing=$true
          RequireFootPlants=$true; RequireWaitingRoom=$true; ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 @door -LiveRate 0.25
./tools/test-unreal.ps1 @door -LiveRate 0.25 -RecordFrames -CaptureStart 9
./tools/test-unreal.ps1 @door -LiveRate 1
./tools/test-unreal.ps1 @door -LiveRate 1 -StallAtDoor
```

The stills use panel50 and walk54. The clip comes from clip51 before
the return and stall changes. In walk54 the two hips stayed at least
1.05 m apart across 322 samples of the last approach.
The test rejected failed, missing and wrong-trip records. At 1× the
original short-walk check missed the way back from the displaced stance.
Restoring the reported start for path matching, then blending out the
local offset before the door, recovered trips 9017808 and 9018082.
Both started 105 cm from the reported stop and finished at the original
destination. Two repeats passed. In the first 1× trial a separate
129.61 cm frame jump on trip 9017597 skipped every eave sample and
failed clearance. See `fast52-door.log` and its evidence folder.

An 80 ms test delay caught a second issue in `stall53-door.log`.
The traveller ducked successfully, but the waiting person moved
17.65 cm in one frame. Limiting both animation clocks reduced that
step to 8.26 cm in `stall54-door.log`. The traveller advanced at most
28.65 cm per frame and retained 5.66 cm of clearance across two eave
samples. In `again54-door.log` the same delay reproduced the waiting
step and clearance with a peak traveller step of 28.74 cm. Both runs
reached the reported endpoint and recovered both returns.
At normal speed without the delay the respective peaks were
2.40 and 13.22 cm on this trip. A sustained stall can still interrupt
the motion when a new snapshot supersedes a trip.

The replay requires a witnessed short trip, a nearby idle housemate
and room beside the destination. It does not solve unobserved arrivals,
larger groups, unrelated passers-by or collisions with small props.
The close view still shows rigid clothing, similar faces and a sparse
yard compared with the visual target.

## At the workshop wall

| Previous | Fitted fabric |
| --- | --- |
| ![Builder with rounded sleeve ends](M3SleeveWallBefore.jpg) | ![Builder with folded cloth and cuffs](M3SleeveWall.jpg) |
| ![Reapers before](M3SleeveBefore.jpg) | ![Reapers after](M3SleeveAfter.jpg) |

The top row follows resident 3 in the [workshop test](#smoothing-earth-beside-a-window)
at 0.25×, using `wall-85.json` and `-ValidateBuildingBatches`. The
setup supplies the crowded workshop. The residents choose its replacement
and do the work. At building 74 the hand rose 20 cm in 2,246 samples
with two returns and no interruption. The lower pair uses the frozen
field test below. These are crops of live Unreal output at 1440p.

The new sleeve uses one 596-triangle mesh per arm. The departure test
at entrance 2103 checked 256 sleeves against 128 people's upper arms
and dyes. Over 321 paired samples the 32,100 arm sweeps and 3,210 load
sweeps kept 12.05 cm and 21.13 cm of clearance respectively. The final
view still showed figures overlapping outside after the pair passed.
Clothing remains rigid and simplified, and faces lack convincing detail.
The first workshop run lost its embedded panel on port 5060. The
unmodified retry passed. See `fit49-*.log`, `before49-wall-85.log`
and `repeat49-wall-85.log` in `recordings/m3-large-settlement`.

## Moving through grain

[Watch the crew in field 74](M3GrainContact.mp4). The worker in tan
turns, walks through the stand and settles into reaping. All 96 frames
keep their recorded timing over 4.94 seconds, minutes 288349–288351 at
0.25×. The material followed five bodies and two wrists at the probe.
Recording raised mean frame time to 51.58 ms.

| Wind alone | With contact |
| --- | --- |
| ![Grain crosses the front worker's hands and tunic](M3GrainControl.jpg) | ![Grain bends around the arms and lap](M3GrainContact.jpg) |

These are equal crops of 1440p frames from the same frozen seed 3 save.
The RTX 4070 Ti measured 7.681 ms mean frame time and 7.130 ms GPU
with contact disabled, 7.822 and 7.262 ms enabled. Each ran once.
The enabled capture read back three torsos and four wrists. The advancing
run averaged 7.997 ms with p99 9.058 ms and confirmed resident 15 reaping.
On seed 12, field 82 changed from 425 standing and 200 cut patches to
350 and 275 at capture. All 625 positions were accounted for.

To repeat locally, load the same snapshot with both switches in turn.

```powershell
$r = Get-Content recordings/m3-large-settlement/season42/reap.json -Raw | ConvertFrom-Json
$run = @{Scenario='Actions'; Snapshot=$r.save; FocusPerson=$r.person; Zoom=600; Yaw=105
         ExpectedAction='farming'; Require1440p=$true; FreezeSnapshot=$true
         PackageDirectory='D:/TCE-build-staging/7b6ebaa280ae4e75b483183cbe455821/Windows'}
./tools/test-unreal.ps1 @run -RequireCropParting
./tools/test-unreal.ps1 @run -NoCropParting
```

This is a short-range bend around projected positions. A raised hand
can move grain below it. Some stalks still clip, and the straight cut
edge follows field progress independently of a particular hand. The
regular rows and simplified figures remain visible against the README
concept. The earlier clip below predates contact.

## Joining the harvest

![Resident 16 walking between reapers in field 74](M3JoiningHarvest.jpg)

[Watch the last steps into the crew](M3JoiningHarvest.mp4). The camera
follows resident 15. Watch the person in tan near the centre turn,
step towards the lower left and bend into the work. The five-second
crop preserves the timestamps of all 96 frames from the 1440p recording,
kernel minute 288349 to 288351. Recording raised the mean to 51.7 ms.

The kernel places several people at the same field centre. Previously
an arriving worker jumped to an assigned position. A first walking
version passed the end-position check but came within 1.26 m of a
neighbour in a second capture. The observer now checks the entire line
to the proposed spot before reserving it. Repeating the same capture
at second 9 passed. The clip starts at second 12 to show the turn
and the descent into the reaping stance.

| Playback | Resident | Frames checked | Travel | Closest coworker | Largest horizontal step per frame |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.25× | 16 | 454 | 1.91 m | 1.80 m | 2.18 cm |
| 1× | 16 | 117 | 1.91 m | 1.80 m | 3.10 cm |
| 1× | 19 | 174 | 2.04 m | 1.79 m | 3.75 cm |

The probe reads hip positions, limbs and shoes from the instance pools.
Both feet lifted in each crossing. The support gap during walking and
turning, joint error and final horizontal miss rounded to 0.000 cm.
Test copies with a missing, failed, self or wrong-field arrival were
rejected. Clearances measure root separation between assigned workers.
Unassigned walkers, simultaneous arrivals and blocked routes still need
work. People can still snap on skipped time or when all approaches are
blocked. The standing grain hides the feet, passes through the clothing
and does not bend around the worker. These are visible gaps against the
README valley.

```powershell
$root = 'C:/TCE/recordings/m3-large-settlement'
$pkg = 'D:/TCE-build-staging/b66eb87371df4e478f930feaee800cc1/Windows'
$r = Get-Content "$root/season42/reap.json" -Raw | ConvertFrom-Json
$live = @{ Scenario='Actions'; PackageDirectory=$pkg; Require1440p=$true; LiveSnapshot=$true; Yaw=105 }
$job = @{ Snapshot=$r.save; FocusPerson=$r.person; Zoom=760; ExpectedAction='farming'
          ExpectedFarmOperation=$r.operation; ExpectedWorkField=$r.work_field; RequireFieldArrival=$true }
./tools/test-unreal.ps1 @live @job -LiveRate 0.25
./tools/test-unreal.ps1 @live @job -LiveRate 1
./tools/test-unreal.ps1 @live @job -LiveRate 0.25 -RecordFrames -CaptureStart 12
./tools/test-unreal.ps1 @live -ValidateBuildingBatches -Snapshot "$root/seed2-10000-day30/g0000000001-manual.tcesave" -FocusX 357 -FocusY 4357 -Zoom 1280
```

The larger test ran at 1× with 10,024 residents, 1,899 buildings,
12,148 installed building instances and 354 placed field workers.
It passed crowd contact, action and building batch checks. The nearest
128 people used the detailed rig. The RTX 4070 Ti at 1440p delivered
8.961 ms mean and 12.301 ms p99 over 1,117 frames. Game thread mean
was 7.650 ms, GPU 6.470 ms and resident memory 3,394 MiB. This view
contains many foundations and posts. It does not measure a mature city.

## A crew works the fields

![Four reapers working on the same field](M3FieldCrew.jpg)

[Watch the crew as the simulation advances](M3FieldCrew.mp4). This
five-second crop keeps all 96 recorded frames at their measured times,
from kernel minute 288346 to 288348. The positions of people already
working stay steady when a neighbour arrives. Recording raised the frame
mean to 52 ms. The unrecorded run below is the timing reference.

The first build put everyone at the exact plot centre reported by the
kernel. The next kept them apart but made a conspicuous circle. The
current observer reserves space across the planting strips for each
worker. The centre stays clear for arrivals. Compare the same starting
save, selected person, zoom and yaw in two advancing runs.

| Before spacing | With separate working positions |
| --- | --- |
| ![Overlapping reapers](M3FieldOverlap.jpg) | ![Harvest crew](M3FieldCrew.jpg) |

| Preparing | Sowing |
| --- | --- |
| ![Hands at the soil](M3FieldPreparation.jpg) | ![Sowing at dawn](M3FieldSowing.jpg) |
| **Tending** | **Threshing at home** |
| ![Tending young plants](M3FieldTending.jpg) | ![Two workers clear of the hearth](M3HomeThreshing.jpg) |

Seed 3 began with 32 people. The recorder observed their decisions every
15 minutes and saved the first adult it saw performing each operation.
Each 52-chunk save loaded in the Windows package. At 1440p and 0.25×,
the selected worker stayed on the reported task throughout each test.
The last column counts people working on that field at the check, or
all people threshing in household positions for the final row.

| Task | Start minute | Person | Field of origin | Poses checked | Workers |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prepare | 85515 | 36 | 57 | 2360 | 1 |
| Sow | 115575 | 22 | 74 | 2463 | 6 |
| Tend | 116100 | 15 | 74 | 2536 | 3 |
| Reap | 288345 | 15 | 74 | 1914 | 4 |
| Thresh | 289785 | 15 | 74 | 2328 | 2 |

In the preparation and tending runs each hand reached and rose from
the local soil surface. Minimum sampled clearance was 0.09 cm in both
runs. The smallest distance between workers on any one plot was 1.65 m
in the sowing run. The threshing check kept resident 15 at home for
all 2,328 samples, about 147 m from the field. The source field alone
cannot tell us where the resident stands.

The reaping view with 34 people, six buildings and 1,297 trees averaged
7.768 ms per frame over 1,288 frames on the RTX 4070 Ti. Frame p99 was
9.197 ms, GPU mean 7.215 ms and resident memory 2,794 MiB. Kernel tests
were running concurrently. The young field looks sparse and the grain
still passes through limbs. Clothing, silhouettes and hand detail fall
short of the README valley. Contact uses sampled hand points on a local
surface. The wire identifies neither tools nor individual plants. The
crew can snap into place and does not yet follow the cut edge. Spreading
manure has a pose but no lived capture in this set.

To observe another season from the repository root, use a fresh folder.
The people, dates and crew sizes can change. Use the saved receipt for
each check. For runs without a coworker omit the shared plot assertion.

```powershell
$folder = "C:/TCE/recordings/m3-large-settlement/$([guid]::NewGuid().ToString('N'))"
Push-Location kernel
try {
    cargo run --locked --profile simcheck -p civ-sim --example m3_actions_world -- $folder 3 --farm-cycle
} finally { Pop-Location }
$pkg = 'D:/TCE-build-staging/bb0676c782484c9a8324df138fa8213b/Windows'
foreach ($name in 'prepare','sow','tend','reap','thresh') {
    $r = Get-Content "$folder/$name.json" -Raw | ConvertFrom-Json
    $extra = @{ RequireSharedPlot = $name -in 'sow','tend','reap'
                RequireHomeThreshing = $name -eq 'thresh' }
    ./tools/test-unreal.ps1 -Scenario Actions -PackageDirectory $pkg -LiveSnapshot -Snapshot $r.save -FocusPerson $r.person -LiveRate 0.25 -Zoom 600 -Yaw 105 -Require1440p -ExpectedAction farming -ExpectedFarmOperation $r.operation -ExpectedWorkField $r.work_field @extra
}
```

## Watching a farmer at work

Resident 36 chose to prepare a field in seed 3. These matching 10:00
views are crops of the same frozen save at zoom 600 and yaw 0. The
earlier arms changed length. The revised worker reaches with one hand,
follows with the other and draws back. The knees bend over staggered
feet and the tunic follows the legs. The existing bounded work clock
keeps fast playback from spinning the arms through every skipped gesture.

| Before | With the two-handed reach | Another resident working in seed 7 |
| --- | --- | --- |
| ![Earlier stance](M3FarmBefore.jpg) | ![Revised stance](M3FarmReach.jpg) | ![Front view](M3FarmFront.jpg) |

The packaged test follows a selected person, reads back uploaded
transforms for both arms and rejects breaks in the farming action,
disconnected joints or insufficient movement. The two hands each
moved through 21 cm vertically. Arm segment and joint errors rounded
to 0.000 cm. All distances are normalized to adult height.

| Seed | Resident | Speed | Frames checked | Largest hand step |
| --- | --- | --- | --- | --- |
| 3 | 36 | 0.25× | 2,300 | 0.96 cm |
| 7 | 38 | 0.25× | 1,888 | 0.97 cm |
| 2 | 19 | 1× | 2,270 | 2.18 cm |

In this earlier build the hands worked in air. The wire then reported
farming without its operation or target. Arm continuity and body-ground checks cannot
verify finger contact with plants or foot placement on uneven soil.
The repeated reach, simple clothes and bare ground fall short of
the detail and variety in the README valley.

```powershell
$r = Get-Content recordings/m3-actions/seed3/farming.json -Raw | ConvertFrom-Json
$pkg = 'D:/TCE-build-staging/7f49e59f5ed2453ead7947209d4ed664/Windows'
./tools/test-unreal.ps1 -PackageDirectory $pkg -Scenario Actions -LiveSnapshot -Snapshot $r.save -FocusPerson $r.person -LiveRate 0.25 -Zoom 600 -Yaw 0 -Require1440p -ExpectedAction farming -RequireFarmReach
```

[Watch the five-second live capture](M3FieldReach.mp4). Use the command
above with yaw 110 and `-RecordFrames`. The clip preserves the timing
of all 103 frames cropped from 1440p. The kernel moved from minute 85562
to 85563. Recording raised the frame mean to 48.4 ms. Exclude it from
performance comparisons.

## A harvest in progress

![A farmer in the standing grain at sunset](M3HarvestEvening.jpg)

A new seed 12 valley saved at 13:23 had field 82 ripe with 200 of 625
two-metre planting sites already cut. This is a lived partial harvest.
Other runs near this date had no active cut, including a tended field
with work at 1 but growth at .958. The probe rejects those runs.

In the packaged 10× Detailed replay, work rose from .33640 to .42211
by minute 294880. The observer read back 350 standing and 275 cut
instances on that field before capture. The two nearby plots together
kept all 1,250 sites. Updating 75 took 0.061 ms on the game thread and
fitting the soil took another 0.181 ms. The 1440p frame mean/p99 was
6.856/8.751 ms across 2,335 samples. A further update while saving
is excluded. The test checks the same field, revision change, advancing
clock, coverage and installed positions. A shorter run failed this
check when all progress landed after the screenshot.

| Same field and camera at 13:23 | Cut surface with broken stems |
| --- | --- |
| ![Earlier field](M3HarvestBefore.jpg) | ![Changed field](M3HarvestResidue.jpg) |

The two daylight images are equal crops of raw frozen frames.
Cut soil now shows short pieces of straw in irregular groups, fading
with distance and darkening when wet. A first pass looked too bright
and regular. Local variation reduced its cut-area mean grey from
129.33 to 121.34 (original 118.66). Mean absolute differences between
neighbouring columns rose from 5.24 to 6.31 on cut soil and stayed near
14.2 in standing grain. This measures contrast in two small windows.
The ruler-straight boundary and regular cut stems still stand out
against the concept fields. No new crop stocks or yields are implied.

The Accelerated 60× replay reached revision 13464434517553107655
at minute 294923 in both runs. Field 82 retained 225 standing and
400 cut with zero coverage errors. Across both plots the normal path
transferred 325 patches in 0.176 ms, versus 1.169 ms for forced full
rebuilding. Soil cost 0.164 and 0.138 ms respectively. This transition
occurred during warmup. The ensuing frames measured 5.807/6.035 vs
5.838/6.074 ms mean/p99, too close to claim a frame-rate gain.
Both runs checked 11,250 ground samples, with mean fitted error 0.321 cm
and peak 9.545 cm. The leafy 10,875-patch lighting comparison passed.

Reproduce locally from C:/TCE. The source snapshot is an ignored copy
verified by SHA-256 and `civ-host save verify` (52 chunks). Only copies
in fresh evidence directories advance. Source footage and logs are
under `D:/TCE-build-staging/evidence`. Timings are from one RTX 4070 Ti.

```powershell
$save = "C:/TCE/recordings/m3-large-settlement/seed12-harvest-82/g0000000003-manual.tcesave"
$p = @{PackageDirectory='D:/TCE-build-staging/e898e20c2e1d41a286195e3d3439c29b/Windows'
       Scenario='Crops'; Snapshot=$save; ValidateFoliage=$true; Zoom=1800; Require1440p=$true}
./tools/test-unreal.ps1 @p -RequireHarvestReuse -HarvestRate 10
./tools/test-unreal.ps1 @p -RequireHarvestReuse
./tools/test-unreal.ps1 @p -RequireHarvest -FullFieldRefresh
./tools/test-unreal.ps1 @p -FreezeSnapshot -ExpectedCropStage stubble
$e = 'D:/TCE-build-staging/evidence'
python tools/check-harvest-ground.py "$e/4ced6ac76831479293d3a9a6a2a722f3" "$e/ab44d93f7195482c9059d5bff7fc741e"
```

## The edge of the woods

![Woodland margin above the side channel](M3WoodlandMargin.jpg)

[Previous canopy at the same instant](M3WoodlandMarginBefore.jpg).
Compare the front corners of the grove and the strip above the side
channel. Trees step down toward the margins. The grove still has a
right angle and thin crowns. The ground lacks the brush, varied cover
and distant shadows visible in the concept landscape.

The zoom 36000 [field replay](#fields-across-the-valley) retained
1,671 trees and tested 2,361 plot exclusions with zero mismatches.
Of 575 trees near open land, 233 fell below the previous 0.8 scale
floor. Broadleaf count rose from 291 to 334. All installed scales
matched. Placement with checks took 3.083 ms versus 2.837 ms before
the change. The kernel still owns the actual habitat and timber.

![Snow around the homes and woodland](M3WinterMargin.jpg)

A separate December run checked 6,661 trees, 1,161 of them broadleaf
at full dormancy. The camera test in Spike retained 6,579 shared
transforms and restored 6,771 trees. To reproduce the seasonal views,
use the staged package and `-ValidateFoliage -Require1440p` with
`-Scenario Woodland -Zoom 900` or `-Scenario Winter -WoodlandView -Zoom 1200`.
Add `-RequireBroadleaf -RequireUnderstory` to both. The summer and
winter views use different sites. They do not isolate seasonal changes.

## River levels across the fields

![Aerial bank survey over the summer fields](M3SurveyedBanks.jpg)

At the left of the frame the gravel now follows the bend past the
first fields. The thin branch toward the trees has a defined bed too.
The 1,280 m window samples 174 segment midpoints instead of 29.
The material still fades to coarse cells at the far edge. The contrast
is harsh, the banks angular and the grove boundaries conspicuously
square compared with the README concept. No terrain or water changed.

The `19d994b7` and `8484107f` packages used the same half-metre
lattice. Writing to the first mip before updating the texture reduced
the measured bank build from 18.612 to 11.513 ms on the wide replay
and from 18.419 to 11.289 ms in the live village. Both runs matched
the earlier counts of wet, bed and margin pixels at each camera.
The 1192 × 580 image region measured 52.07 dB PSNR between packages.
The live survey checked 186 mask midpoints and 1,225 fitted water
centres. These timings cover individual builds. The 12.5 MiB wide
texture still costs a full update after 48 m of travel on either axis.

![Previous bank window with the same fitted water](M3RiverFields.jpg)

[Previous fit at the same instant](M3RiverFieldsBefore.jpg).
Compare the gaps upstream at the top left. At zoom 36000 the old
96 m survey sampled only one centre. The new 540 m survey checks 955.
All were above the displayed bed. Using uncorrected source heights
would bury 56. The biggest depth error was 0.001 cm. With the earlier window,
bank shading changes abruptly upstream. Bends follow the grid and
the test covers section centres, leaving gaps between samples possible.

Use the zoom 36000 [crop replay](#fields-across-the-valley) below
and the advancing day 30 Village command. On the 1,601-person run
the mesh survey checked 1,225 centres. The source heights would bury
336, including 328 beyond 96 m. All installed centres cleared the bed.
Fitting 1,541 sections including the transition took 1.812 ms after
the water rebuild. Changing any vertex still uploads the entire strip.

## Fields across the valley

![Dawn over the fields beside the river](M3ValleyFields.jpg)

[Earlier observer, same save and camera](M3ValleyFieldsBefore.jpg).
The earlier view stopped showing crops and soil together. Pulling
back now reveals the worked land beyond the detailed plants. Each
plot is clipped to cleared ground and fitted to terrain triangles.
Growth, water supply and the cut front still come from the kernel.

| Seed 7 day 1195, 1440p | Plots | Worked m² | Triangles | Build ms | Frame mean / p99 ms |
|---|---:|---:|---:|---:|---:|
| Earlier zoom 36000 | 19 | 43,700 | 2,694 | 1.151 | 5.473 / 6.046 |
| Zoom 5300 | 19 | 43,700 | 2,694 | 1.218 | 5.876 / 6.663 |
| Zoom 18000 | 48 | 103,317 | 6,276 | 2.865 | 5.628 / 6.165 |
| Zoom 36000 | 97 | 218,800 | 11,468 | 4.945 | 5.438 / 6.154 |

These are paused replays of field 666, with 10,875 leafy clusters
allocated in each view. The widest view took 4.984 ms mean GPU time
and 2,752 MiB resident. The surface costs more to build. The small
frame differences do not establish a speed change. The observer still
uses discrete distance thresholds. The shapes are conspicuously regular
and the river and forest edges look much coarser than the concept valley.

Reproduce from C:/TCE with the local benchmark save. Set `$stage`
to the directory containing Windows.

```powershell
$leaf = 'recordings/m3-architecture-lived/seed7-day1195/g0000000001-manual.tcesave'
foreach ($view in @(@(5300,43700),@(18000,103317),@(36000,218800))) {
    ./tools/test-unreal.ps1 -PackageDirectory "$stage/Windows" -Scenario Crops `
        -Snapshot (Resolve-Path $leaf) -FreezeSnapshot -ExpectedCropStage leafy `
        -ValidateFoliage -Require1440p -Zoom $view[0] -ExpectedFieldArea $view[1]
}
```

An advancing day 30 seed 2 Village at zoom 36000 with
`-ValidateFoliage -ValidateCrowdContact -Require1440p` showed 63 plots
and 2,395 seedling clusters. The view built the surface once after
playback began. Other clearings changed outside the view. This short
sample does not establish the cost during a local harvest.
A frozen day 455 camera flight returned to 38,150 m² and 9,475 clusters.
The close field lighting check still passed (stripe RMS 0.1764).

## Digging and setting posts

![Nessa braces her left hand while working with the right](M3WorkingHand.jpg)

The left hand rests on the displayed surface while the right presses
and lifts. The observer fits the arms after measuring points on the
hand meshes against the soil triangles. These samples do not test
every part of the hand. The kernel assigns the worker and records
progress. Individual strokes are a visualization of that job.

Earlier capture before hand fitting and loose soil detail

![Nessa kneels beside the unfinished posthole](M3FoundationWorker.jpg)

Press **B** near an active site. In this capture the kernel assigned
Nessa (313) to site 2039 and the inspector showed 24% excavation.
The renderer placed her beside the partial hole and aimed across her
working arm. The fingers appeared above the earth. The stylized
face and angular soil fall short of the README concept. The motion
represents repeated work. It transfers no soil or tools.

The camera follows the same site in two advancing seed 2 saves. A household's
posthole coordinates come from the kernel. During excavation the renderer
apportions completed labour across them in design order. That order is
an estimate. The kernel records aggregate foundation progress. During framing,
only an installed post at the socket closes the opening. These temporary
surfaces leave collision and navigation alone.

![Work on the foundation](M3FoundationDig.jpg)

![Open holes and earth around installed timbers](M3FoundationPosts.jpg)

Local reproduction from the repository root with the generated benchmark
saves and a fresh staged build (set `$stage` to the directory containing
`Windows`).

```powershell
$run = (Resolve-Path 'recordings/m3-large-settlement').Path
foreach ($s in 0,1) {
    $day = if ($s) { 30 } else { 1 }
    ./tools/test-unreal.ps1 -PackageDirectory "$stage/Windows" -Scenario Village `
        -Snapshot "$run/seed2-1600-day$day/g0000000001-manual.tcesave" `
        -Zoom 880 -Yaw 220 -Require1440p -DigStage $s
}
```

For the worker view use the day 1 save with `-DigStage 0 -WatchDig -Zoom 600`
and omit yaw. To exercise the regular selection command independently,
use the same save with `-Scenario Actions -WatchBuilder Active -FocusX
788.08 -FocusY 4675.45 -Require1440p` and omit the dig and camera flags.

Site 2039 at (788.08, 4675.45) metres showed six open holes at first,
then eight installed posts and sixteen open holes. Nearby totals were 145
open (29 partial), then 193 open and 127 filled at the 320-socket cap.
Both close runs agreed with the displayed ground to 0.01 cm. The later
run with `-FullFrameOrder -ValidateBuildingBatches -ValidateCrowdContact
-RequirePostGrowth` reproduced the same counts. These crops of live
1440p frames show the limits of the treatment. Shadows anchor the frame
but the circular rims still repeat, and the ground is unbroken beneath
the mesh.

## Bundles on a round roof

| House 70 at 33.75% repair, previous material | Same work with tapered bundles |
| --- | --- |
| ![Original thatch](M3ReedBaseline.jpg) | ![Bundled thatch](M3ReedBundles.jpg) |

These are crops of 1440p packaged captures of the same household save
at noon. The shader follows the fall of the roof from crown to eave.
Blender verified 16,896 shared fold corners across the sixteen working
sectors. The 23 rafters stayed inside the covering. Component 50333440
showed loss of 0.100526 while work was under way, then zero at minute
1491024 after resuming. The scaffolding disappeared. The save passed
52 chunk checks but warned of a different content fingerprint. This
tests resumption of an earlier household decision. It does not measure
how often a new household elects to repair.

Reproduce both views and the settlement timing from `C:/TCE`.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/sheaves21-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
    Require1440p=$true; TimeoutSeconds=420}
$roof=@{Scenario='Upkeep'; UpkeepEvidence='C:/TCE/recordings/m3-natural-upkeep/seed7-v3'
    Zoom=1150; Yaw=160; ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 @run @roof -RepairPhase during
./tools/test-unreal.ps1 @run @roof -RepairPhase resumed
./tools/test-unreal.ps1 @run -Scenario Village -Snapshot "$root/seed2-10000-day30/g0000000001-manual.tcesave" -Zoom 18000
```

At 1440p on the RTX 4070 Ti, the 1,709-person valley with 381
buildings and 842 trees averaged 8.418 ms (p99 10.256), 206 draw
calls and 2,257 MiB resident. GPU mean/p99 was 7.962/8.362 ms over
1,188 frames. Broad variation reads best up close. Distant silhouettes
still look very similar. The 10,022-person replay shows bare fields and
post rings during growth. It samples a different stage of construction
and does not measure a finished city.

## Spring woodland

Both crops show the same March slope at 13:23 in an advancing seed 2
Village with 1,600 people. These are 1440p packaged runs on the RTX 4070 Ti.

| Mixed pole samples, `dec336c0` | With relief and clumping, `50380ee8` |
| --- | --- |
| ![Sparse floor](M3WoodlandPoles.jpg) | ![Ferns in hollows](M3WoodlandHollows.jpg) |

The kernel reports pole mass by patch. At the chosen focus both runs
showed 214 young trees including 40 broadleaves, root checksum
`0011c86a`, and 446 fallen branches. BroadleafA uses the existing CC0
mesh and takes one sample only where the crown fits. Tree species and
individual ages are illustrative. A frozen March control with broadleaf
share zero kept all 267 roots (`9e67ad0a`) at the wider view and changed
53 broadleaves to firs. The December replay had three pole samples
(`9e64f9ea`). Stock changes also reflect intervening simulation activity.

Of 19,321 candidates within the 20,000 budget, 7,924 plants survived
instead of 4,487. Ferns rose from 1,478 to 3,442, with 1,398 of the
2,072 enlarged ferns in hollows. Mean/p99 frame times went from
8.418/10.291 to 8.771/10.565 ms. Disabling the new treatment in the
same package restored 4,487 plants and 1,478 ferns at 8.404/10.142 ms.
Both versions still show too much uniform bare soil and repeated fronds
compared with the concept woodland. The sampled patch cannot tell us
which individual tree a worker cut.

**Distant construction.** With `f72bea90`, the 269th site left the same
six local exclusions. Refreshing the wider forest while keeping the
existing plants took 1.288 ms, down from 21.274 ms for the last full
refresh before the change. Mean/p99 was 8.788/10.491 ms. A forced full
replay (8.866/10.621 ms) rebuilt nine times versus two. That control
also disables other caches. Both finished with 1,264 mature trees,
7,924 mask hits, 3,442 ferns, 269 sites, 134 cleared fields and the same
214 pole locations. Their live image crops had SSIM 0.985. Foliage
validation includes a slow reference pass. A single avoided rebuild
does not establish a general frame rate gain.

Reproduce with the local seed 2 save in PowerShell from `C:/TCE`.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/canopy1-stage.txt" -First 1
$live=@{PackageDirectory="$stage/Windows"; EvidenceRoot='D:/TCE-build-staging/evidence'
    Scenario='Village'; Snapshot="$root/seed2-1600-day1/g0000000001-manual.tcesave"
    Zoom=1600; FocusX=448; FocusY=4672; Require1440p=$true; ValidateFoliage=$true}
./tools/test-unreal.ps1 @live -RequireLeafyPoles -RequireWoodlandFloor -RequireCoverReuse
./tools/test-unreal.ps1 @live -RequireLeafyPoles -RequireWoodlandFloor -FullFieldRefresh
./tools/test-unreal.ps1 @live -RequireLeafyPoles -NoWoodlandFloor
```

## Sleeping and waking

[Watch five seconds of the morning in Willowstead](M3HouseholdWaking.mp4).
The crop uses 91 timestamped 1440p frames from the unpaused replay at 1×,
encoded at 30 fps with repeated frames. Look to the back right. The
resident brings an arm under the shoulder and turns as they stand.
Three people rose in the full run at home 2368. The probe sampled
177, 22 and 21 poses respectively. Peak drift was 0.147 cm, minimum
wrist height 7.085 cm at adult scale and the largest elbow or wrist
gap rounded to 0.000 cm. At the check, 453 residents had sleeping
places and none overflowed. The detailed rig check covered 41 of them.

![Sleeping residents near the coals](M3SleepingHousehold.jpg)

Compare [the same home previously](M3HearthNight.jpg) and
[another household](M3SleepingPair.jpg). The midnight runs had 40
detailed sleepers. Nineteen faced left and 21 right. Their forearms
and upper arms measured 32 cm each at adult scale within 0.1 cm.
The arm and leg variation breaks up the repeated straight silhouettes.
All still lie prone in parallel rows. Open eyes, rigid shoulders,
simple faces and sparse interiors fall short of the README concepts.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/cheek1-stage.txt" -First 1
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot='D:/TCE-build-staging/evidence';Scenario='Actions';Zoom=600;Require1440p=$true;LiveSnapshot=$true;ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 @run -Snapshot "$root/minimum-long485/g0000000001-manual.tcesave" -Entrance 2368 -ThresholdView -RequireRise -ExpectedEave Open -RecordFrames
$b=Get-Content "$root/press-builder/wall-70.json" -Raw | ConvertFrom-Json
./tools/test-unreal.ps1 @run -Snapshot $b.save -Yaw 3 -FocusPerson 3 -LiveRate 75 -RequireHearth 65 -RequireLitHearth
```

## Around the hearth

![Brisa's family at home in daylight](M3HearthDay.jpg)

[Compare the same home before fitting the rim](M3HearthBefore.jpg).
The ground hearth in home 65 is 80 cm across and 10 cm high. The
old flat cylinder sank into the sloped floor. Now twelve stones follow
the floor, with sampled crown edges 6.96 to 9.96 cm above it. Their size
and arrangement derive from the installed part and building ID. A single
close mesh has 762 opaque triangles and 58 emissive triangles. Beyond
the open room the instanced hearth still represents the part.

![The same hearth at midnight with sleeping residents](M3HearthNight.jpg)

At midnight the panel reported fuel, the fitted bed glowed and the
near doorway stayed open. The first build had a bright square in it.
In the two midnight shots, pixels at or above 240 in 8-bit greyscale
in the doorway crop (x 755–1129, y 280–719) fell from 8,542 to zero.
Daylight had fuel but no glow. The kernel reports a household supply.
It cannot tell us that a person lit a fire or is cooking. In a separate
[no-fuel control](M3HearthCold.jpg) home 65 stayed dark at midnight
(`night=1 fuel=0 lit=0`). No zero-fuel occupied building turned up
in 61 midnight samples from this workshop start. For this eleventh
packaged check only, a local helper loaded the workshop, advanced
to midnight, cleared household 2's fuel goods in memory and saved a
separate snapshot under `overnight-control`. The original is unchanged.
This tests the renderer's response to empty stores.

[The smaller home's old view](M3HearthLowView.jpg) hid part of its rim.
[The adjusted angle](M3HearthSmall.jpg) shows it clearly. At yaw 3 the
lowest estimated clearance over the perimeter rose from 2.2 to 36.0 cm
in home 91. Home 65 kept its original pitch. The near wall still hides
part of another sleeper. The inhabitants' poses, bare floor and sparse
contents remain far from the lived detail of the concept art.

Replay the local workshop snapshot in the Development package.
The workshop setup is controlled. Construction, travel and rest
proceed in the simulation. The 75× checks sample the night after
the builder returns home.

```powershell
$root='C:/TCE/recordings/m3-large-settlement'
$stage=Get-Content "$root/firepit3-stage.txt" -First 1
$b=Get-Content "$root/press-builder/wall-70.json" -Raw | ConvertFrom-Json
$run=@{PackageDirectory="$stage/Windows";EvidenceRoot='D:/TCE-build-staging/evidence';Scenario='Actions';Snapshot=$b.save;Zoom=600;Yaw=3;Require1440p=$true;LiveSnapshot=$true;ValidateBuildingBatches=$true}
./tools/test-unreal.ps1 @run -FocusPerson 3 -LiveRate 4 -RequireHearth 65 -RecordFrames -CaptureStart 27 -RequireFollowMove
./tools/test-unreal.ps1 @run -FocusPerson 3 -LiveRate 75 -RequireHearth 65 -RequireLitHearth
./tools/test-unreal.ps1 @run -FocusPerson 47 -LiveRate 75 -RequireHearth 91 -RequireLitHearth
```

## Autonomous continuation checkpoint — 2026-12-23

**Ongoing owner priority** — Put most development effort into Unreal.
Show the detailed lives and construction choices that the simulation
already supports. Extend the kernel when necessary and preserve concurrent
work. Use reusable components that can express unforeseen designs. Let
people and their conditions determine each settlement's architecture
and development. See the owner direction in `PROJECT_PLAN.md` §9.

The owner also wants character detail approaching GTA VI reference
photography. Use original people, check their appearance and activity
in motion and compare at both face and settlement distances.

- **Current package.** `codex/unreal-m3-living-structures` at
  `d5d1283d` including `b03e675e`. Find the documentation revision with
  `git log -1 -- demos/m3/M3JawAndLips.jpg`.
  `B:/TCE-build-staging/d944ecb8c3894743ac31574386e4f2fe/Windows/TCE.exe`
  - Unreal first. M3 open. [Cheeks and moving lips](#cheeks-and-moving-lips)
    passed the live walk, turn, meal, haul, Smoke and two sweeps at
    1440p. 0 cook errors and 12 AsyncIoDelete warnings. Use local
    `recordings/m3-large-settlement/malar234-*` and `repeat234-run`.
    [Site refresh checks](#large-building-replies-in-motion) also passed
    M3 restoration and live roof 3238 at `b03e675e`. Logs `verify233-*`.
  - RTX 4070 Ti, 10,024 residents on day 31, mean/p99 10.336/17.586 ms
    checked and 10.149/17.090 ms ordinary. 12 of 966 and 10 of 984
    intervals over 16.67 ms. Shorter building spikes, more misses.
  - Reconcile Git and processes before rebuilding with
    `./tools/build-unreal.ps1 -Package`. Repeat the tests above. Next
    soften the horizontal band under the eyes, individualize skin and
    hairline detail and observe gaze and shoulders at work. Inspect
    the 14 MB reply transfer and test a world switch during verification.
    Revisit sparse ground and monitor real structural changes in a
    mature settlement. Keep all verification and material checks.

- **Earlier passing package.** `codex/unreal-m3-living-structures` at
  `c73c4445` including `94e6ef3a`, `971bb4a0`, `bfac40a5`, `94549631`
  and `83367da6`. Locate the documentation commit with
  `git log -1 -- demos/m3/M3CrownSweep.jpg`.
  `B:/TCE-build-staging/da765442488f44338db98b703384c6e1/Windows/TCE.exe`
  - M3 open. Unreal first. [Cheeks, eyes and hair](#individual-cheeks-and-eyelids)
    passed the packaged walk, turn, meal, haul, sweep, Smoke and
    second walk at `94e6ef3a`. Latest UE 5.8 Development build has
    0 cook errors and 12 AsyncIoDelete warnings. It passed the walk,
    GroundCover, Smoke, two trail budgets and two settlement sweeps.
    Logs under `recordings/m3-large-settlement` use `film231-*`,
    `bands232-*`, `small232-trail` and `second232-run`.
  - [Parallel ground cover](#ground-cover-across-rows) passed all
    24 serial comparisons. On the RTX 4070 Ti, 1440p with 10,024
    residents, mean/p99 10.083/18.880 and 10.440/16.367 ms.
    Peak 42.56 ms. Grass rebuilds cost less. Frame pacing is open.
  - Resume by checking Git and processes. Rebuild with
    `./tools/build-unreal.ps1 -Package`. Repeat the profiled sweep
    with full verification. Separate building reply and assembly
    costs, including the checked frame order in the 1,899-building save.
    Verify changed posts and occupancy before retaining any cached work.
    Compare original residents at the ear, hair silhouette, mouth
    and shoulder to the reference stills. Improve natural expression,
    watch an actual construction site and revisit sparse ground cover.

- **Earlier passing package.** `codex/unreal-m3-living-structures` at
  `0dd42ed1` including `c2b4a70a` and `a12720e0`. Find this checkpoint
  with `git log -1 -- demos/m3/M3PassingLook.mp4`.
  `B:/TCE-build-staging/c71a8ec6332d498e944443cbbf0bf668/Windows/TCE.exe`
  - M3 open. Keep the Unreal and character priorities above. UE 5.8
    Development, 0 cook errors and 12 AsyncIoDelete warnings. Six
    packaged checks and a second [oncoming walker](#recognising-an-oncoming-walker)
    passed. See `recordings/m3-large-settlement/meet226-*.log` and
    `twice226-pass.log`. 1440p 10,024-person early settlement,
    10.068/15.300 ms mean/p99 frame, peak 38.64 ms.
  - Next compare residents 100, 1365, 1363 and 10 in the pass, turn,
    meal and haul. Refine open lids and the shared angular cheek,
    jaw and hair silhouettes. Check seams, field and foliage refreshes,
    crop rows and lived construction. Reconcile Git and processes first.

- **Earlier crop package.** `codex/unreal-m3-living-structures` at
  `c2b4a70a` including `a12720e0`. Find the checkpoint with
  `git log -1 -- demos/m3/M3FieldFit.jpg`.
  `B:/TCE-build-staging/a3fd8941e6954a8f9f3967e41438f5ef/Windows/TCE.exe`
  - UE 5.8 Development. Both cooks had 0 errors and 12 AsyncIoDelete
    warnings. [Crop, harvest and settlement](#fitting-crops-to-rendered-terrain)
    and [eye tests](#eyelids-in-shadow-and-on-reopening) passed.
    Logs in `recordings/m3-large-settlement/quad225-*.log` and
    `veil224-*.log`. 1440p sweep 9.900/14.825 ms mean/p99, peak
    38.50 ms. M3 open. Keep the Unreal and character priorities above.
  - Next compare the gaze and facial proportions of several residents
    in motion, then wrist and shoulder seams, foliage refreshes, crop
    rows at distance and lived construction. Check Git and processes.

- **Earlier forehead package.** `codex/unreal-m3-living-structures` at
  `166d44fa`. Locate the checkpoint with `git log -1 -- demos/m3/M3FrontHair.jpg`.
  `B:/TCE-build-staging/2b8532003cd946beb4554898a6815fc0/Windows/TCE.exe`
  - Unreal first. M3 open. Keep the owner's GTA VI character detail target.
    [Hair, blink and settlement](#short-hair-at-the-forehead). UE 5.8 Development
    0 cook errors, 12 AsyncIoDelete warnings. Six packaged checks passed.
    Logs in `recordings/m3-large-settlement/rim223-*.log`. RTX 4070 Ti,
    1440p, 10,024 people and 1,899 buildings, mean/p99 10.075/17.285 ms.
  - Next inspect shadowed lids, reopening, similar faces and hair outlines.
    Check wrist and shoulder seams, landscape cover, coincident field
    and foliage updates and lived construction. Recheck Git and processes.

- **Earlier grip package.** `codex/unreal-m3-living-structures` at
  `1c8f3b39`. Locate the checkpoint with `git log -1 -- demos/m3/M3SheafGrip.jpg`.
  `B:/TCE-build-staging/e19fb75f8da442868bd6fab6f90e2089/Windows/TCE.exe`
  - Unreal first. M3 open. Keep the owner's GTA VI character detail target.
    [Finger contact and sweep](#fingers-on-the-tied-sheaf). UE 5.8 Development
    0 cook errors, 12 AsyncIoDelete warnings. Six packaged checks passed.
    Logs in `recordings/m3-large-settlement/grasp222-*.log`. RTX 4070 Ti,
    1440p, 10,024 people and 1,899 buildings, mean/p99 9.987/16.157 ms.
  - Inspect the heavy forehead and temples in the harvest close-up,
    expressions, wrist and shoulder seams and narrow-load contact.
    Trace field and foliage costs, landscape cover and lived construction.
    Recheck Git and active processes before another build.

- **Earlier shoulder package.** `codex/unreal-m3-living-structures` at
  `4f673232`. Locate the checkpoint with `git log -1 -- demos/m3/M3ReachCloth.jpg`.
  `B:/TCE-build-staging/7142c3a6c7274111beab5b9d896e34c8/Windows/TCE.exe`
  - Unreal first. M3 open. Keep the owner's GTA VI character detail target.
    [Cloth, movement and sweep](#cloth-follows-the-reach). UE 5.8 Development
    0 cook errors, 12 AsyncIoDelete warnings. Six packaged tests passed.
    Logs in `recordings/m3-large-settlement/drape221-*.log`. RTX 4070 Ti,
    1440p, 10,024 people and 1,899 buildings, mean/p99 10.023/15.926 ms.
  - Next check finger contact across the sheaf and the wrist join.
    Keep the current tool, meal and construction contact planes. Inspect
    shoulder seams, hair volume and faces. Trace field and foliage costs,
    landscape cover and lived construction. Check Git and active processes.

- **Earlier hair package.** `codex/unreal-m3-living-structures` at
  `d0cda558`. Locate this checkpoint with `git log -1 -- demos/m3/M3HarvestHair.jpg`.
  `B:/TCE-build-staging/f7c6ca88ae3f40948841546accd2fbf0/Windows/TCE.exe`
  - Unreal first. M3 open. Use GTA VI stills for the owner's detail
    target with original characters. [Crown, movement, tests and sweep](#hair-in-the-morning-light).
    [Field checks and commands](#rebuilding-crop-rows-during-a-harvest).
  - UE 5.8 Development, 0 cook errors and 12 AsyncIoDelete warnings.
    Harvest, side turn, walk, meal, 1440p sweep and Smoke passed including
    collision and save/load. Two noon captures missed the 98% blink sample,
    the third measured full closure. No DLL or save change. Logs in
    `recordings/m3-large-settlement/{crown220,recheck220,sample220,batch219,repeat219}-*.log`.
  - 10,024 people and 1,899 buildings at 1× on the 4070 Ti. Mean/p99
    10.266/17.437 ms, GPU 6.968/7.930 ms, peak 41.15 ms.
  - Next inspect the similar hair silhouettes, part shadow, flat
    cheeks and eyebrows, shoulder seams and wrists under load. Trace
    simultaneous field and foliage refreshes, improve landscape cover
    and verify construction and repairs on a lived route. Preserve
    the kernel's design authority. Check Git and active processes first.

- **Earlier carry package.** `codex/unreal-m3-living-structures` at
  `6a04d8b1`. Locate this checkpoint with `git log -1 -- demos/m3/M3CarryStride.mp4`.
  `B:/TCE-build-staging/159c6e2ad95d4d74be3762f971314ff2/Windows/TCE.exe`
  - Unreal first. M3 remains open. Keep the owner's GTA VI reference for
    original characters. [Real-time load, test commands and sweep](#carrying-weight-through-a-step).
    [Ear and reed checks](#a-close-turn-and-a-load-of-thatch).
  - UE 5.8 Development, zero cook errors, 12 AsyncIoDelete warnings.
    Harvest, real-time carry in two views, doorway, sweep and Smoke
    passed including collision and save/load. Logs under
    `recordings/m3-large-settlement/{brace218,close218}-*.log`.
    No kernel, DLL or save changes.
  - RTX 4070 Ti 1440p 1× with 10,024 people, 1,899 buildings. Mean/p99
    9.971/16.582 ms, GPU 6.938/7.914 ms, peak 38.85 ms. Mean 244.30
    draws and 3,818.6 MiB at sample. No full crowd rebuild or sweep error.
  - Next separate expensive crop and foliage updates during camera
    travel, investigate startup memory, inspect fingers, shoulders,
    hair and landscape variation, then live construction and repairs.

- **Earlier portrait package.** `codex/unreal-m3-living-structures` at
  `8a9f6517` with head `0ecc1d87`. Find the evidence commit with
  `git log -1 -- demos/m3/M3ReedCarry.jpg`.
  `B:/TCE-build-staging/2f26e0f682c544b0b6a20a9daab52697/Windows/TCE.exe`
  - Unreal first. M3 remains open. Use GTA VI stills as references
    for original people. [Mesh comparisons and commands](#a-close-turn-and-a-load-of-thatch).
  - UE 5.8 Development, zero cook errors, 12 AsyncIoDelete warnings.
    Side-lit turn, harvest, real-time carry, noon bend, meal, 10k sweep
    and Smoke passed. Ear, reed, blink, skin and expression checks passed.
    Logs under `recordings/m3-large-settlement/straw217-*.log`.
    Kernel, saves and DLL unchanged.
  - RTX 4070 Ti, 1440p, 1×, 10,024 people. Mean/p99 10.139/15.268 ms,
    GPU 6.969/8.061 ms. Peak 42.95 ms, mean 244.34 draw calls, scene
    reading 3,819.5 MiB. No full rebuilds or sweep errors.
  - Next validate elbow motion during weight transfer and repeat the
    memory sample. Review the flat cut ring on the bundle, hair whorl,
    character silhouettes, river margins, live construction and repairs.

- **Earlier portrait package.** `codex/unreal-m3-living-structures` at
  `9568ad5c`. Locate this checkpoint via `git log -1 -- demos/m3/M3BlinkSteady.jpg`.
  `B:/TCE-build-staging/95002e2169aa4b7284c7264f8aa8f026/Windows/TCE.exe`
  - Unreal first. M3 remains open. Use the owner's GTA VI reference
    for original residents. [Eye, meal and doorway](#blinking-on-the-river-walk).
    [Latest crossing](M3BlinkSteady.jpg). See below for commands.
  - UE 5.8 Development, zero cook errors, 12 AsyncIoDelete warnings.
    Recorded and free meal, side-lit turn, later exit, noon walk,
    10k sweep and Smoke passed. All surface and history checks passed.
    Logs under `recordings/m3-large-settlement/{ease215,door215,free215}-*.log`.
    No changes to kernel, DLL or saves.
  - RTX 4070 Ti at 1440p, 1×, 10,024 people. Mean/p99 10.066/17.304 ms,
    GPU 6.914/7.921 ms. CSV peak 42.08 ms, mean 244.31 draw calls,
    2,725.6 MiB at sample. No full sweep rebuilds or errors.
  - Next inspect the jaw, ear, blink reopening and the arms under load.
    Replace thick reed ends while keeping palm contact, then revisit
    river margins, live construction and repairs. Profile hitches.
    Check for concurrent processes, Git changes and disk before building.

- **Earlier portrait package.** `codex/unreal-m3-living-structures` at
  `91974c61`, resident mesh `a3b3d34b`, facial motion `578624e2`.
  Locate this checkpoint via `git log -1 -- demos/m3/M3BlinkWalk.mp4`.
  `B:/TCE-build-staging/3188613dc5ef444a95ca53915ad63c73/Windows/TCE.exe`
  - Unreal first. M3 remains open. Use the owner's GTA VI reference
    for detail on original people. [Walk, meal, doorway and commands](#blinking-on-the-river-walk).
    The first two stills and walk video show the mesh revision.
    The meal and later crossing show the camera revision.
  - UE 5.8 Development. Zero cook errors, 12 AsyncIoDelete warnings.
    Side-lit turn, noon bend, meal, later exit, unrecorded meal,
    10k sweep and Smoke passed. The three surface checks and
    both expression history checks passed. Logs under
    `recordings/m3-large-settlement/{hold214,door214,free214}-*.log`.
    No kernel, DLL or save changes.
  - RTX 4070 Ti at 1440p, 1×, 10,024 people. Mean/p99 10.093/16.779 ms,
    GPU 6.900/7.919 ms. CSV peak 39.93 ms, mean 244.33 draw calls,
    2,738.4 MiB at sample. No full sweep rebuilds or errors.
  - Next reduce the change in face size through a doorway.
    Inspect the jaw, ear, blink reopening and the arms under load.
    Replace thick reed ends while keeping palm contact, then revisit
    river margins, live construction and repairs. Profile hitches.
    Check for concurrent processes, Git changes and disk before building.

- **Earlier hair package.** `codex/unreal-m3-living-structures` at
  `0b706436`, eyelids `0291fee9`, iris `bfe67fca`, hair `c435bda7`.
  Locate this checkpoint via `git log -1 -- demos/m3/M3StrandsWalk.mp4`.
  `B:/TCE-build-staging/b5cfbe1ef86d4f5bb81197609a240f02/Windows/TCE.exe`
  - Unreal first. M3 remains open. Aim for the character detail
    in GTA VI stills with original residents. Watch people at work
    and judge their faces and movement in the live world.
    [Captures and commands](#nearby-hair-and-gaze). The clip and
    paired stills use the eyelid build. The latest material is in
    [side light](M3StrandsLight.jpg) and [carrying](M3StrandsCarry.jpg).
  - UE 5.8 Development. Zero cook errors and 12 AsyncIoDelete warnings.
    Side-lit turn, noon walk, meal, 10k sweep, Smoke and both raw
    portrait checks passed. See `recordings/m3-large-settlement/skin209-*.log`.
    Prior builds cover doorway and carrying. Kernel and DLL unchanged.
  - RTX 4070 Ti, 1440p at 1×, 10,024 people. Mean/p99 9.997/15.992 ms,
    GPU 6.908/7.890 ms, CSV peak 38.88 ms. 244.30 mean draws and
    2,749.5 MiB at scene sample. Zero sweep errors or full rebuilds.
  - Next isolate the brief dark blink trace, check the far eye,
    jaw and ear joins, then elbow and sleeve motion under load.
    Profile reply and vegetation hitches. Keep live construction
    and repair, improving coarse reed ends and river margins in scope.
    Verify Git, processes, DLL and disk before staging. Preserve
    concurrent kernel work.

- **Earlier river package.** `codex/unreal-m3-living-structures` at
  `b9646d73`, loaded balance and profiler `d9082989`. Unreal first.
  M3 open. Locate this checkpoint via
  `git log -1 -- demos/m3/M3RiverSurvey.mp4`.
  `B:/TCE-build-staging/297f95a59eeb4950abb331eefff4f704/Windows/TCE.exe`
  - [River sweep and commands](#river-mesh-updates).
    UE 5.8 Development, zero cook errors and 12 AsyncIoDelete
    warnings. Five tests and live Water passed. Earlier package
    passed seven checks including [carrying](#balance-on-the-walk-home)
    and Smoke. See `recordings/m3-large-settlement/river203-*.log`
    and `balance202-*.log`. Kernel and DLL unchanged.
  - 10,024 people at 1440p on RTX 4070 Ti, 1× 9.795/15.474 and
    9.952/15.177 ms mean/p99. Peak 39.37 ms. Draw calls rose
    from 206 to 242. Repeat working set 3,775 MiB.
  - Next improve hair silhouette and elbow motion at work,
    coarse reed ends, sparse verges and abrupt river margins.
    Profile grass and building hitches. Verify Git, processes,
    DLL and disk before a new stage. Keep architecture and
    concurrent kernel changes intact.

- **Earlier thatch package.** `codex/unreal-m3-living-structures` at
  `76eb3b0f`, footfalls `84d0d431`, head `2ea7532d`. Unreal first. M3 open.
  Locate this checkpoint via `git log -1 -- demos/m3/M3ThatchReturn.mp4`.
  `B:/TCE-build-staging/456019ac8b0b46f6aade4db58ed2a729/Windows/TCE.exe`
  - [Loaded walk and commands](#carrying-thatch-home). UE 5.8 Development,
    zero cook errors and 12 AsyncIoDelete warnings. Three initial
    lookup warnings before importing the new mesh. Logs under
    `recordings/m3-large-settlement/reed201-*.log`. Seven tests passed
    including 18.384 kg thatch and 15 L water, harvest, doorway,
    passing, profiled sweep and Smoke save/load. Kernel unchanged.
  - 10,024 people at 1440p on RTX 4070 Ti, 1× 10.136/16.871 ms
    mean/p99, 3,781.3 MiB. See the [sweep comparison](#moving-camera-cost).
  - Next profile long frames separately from steady crowd work.
    Improve loaded posture, reed tone and detail, upper body motion,
    hair and sparse terrain. Preserve the kernel and architectural
    work. Verify processes, Git, free space and DLL before another
    B stage.

- **Earlier footfall package.** `codex/unreal-m3-living-structures` at
  `84d0d431`, head and asset checks `2ea7532d`. Unreal first. M3 open.
  Locate this checkpoint via `git log -1 -- demos/m3/M3RouteRoll.mp4`.
  `B:/TCE-build-staging/0715ec3233ba4433b245c9c421bbaf6d/Windows/TCE.exe`
  - [Walk, portraits, profile and commands](#footfalls-and-faces).
    UE 5.8 Development, zero cook errors and 12 AsyncIoDelete warnings.
    Logs under `recordings/m3-large-settlement/stride199-*.log`.
    All 12 checks passed including two real-time walks, hauling,
    loaded contact, passing, door, meal, crowd and Smoke save/load.
  - 10,024 people at 1440p on RTX 4070 Ti, real time 9.604/17.280 ms
    mean/p99, 3,817.6 MiB. Normal 1× p99 varied from 19.74 to 25.61.
  - Next verify the thatch load work on the seed 3 return home.
    Check rough terrain under load, elbow stiffness, hair and
    facial lighting. Profile the long frames separately from the
    crowd average. Preserve existing kernel and architectural work.
    Verify processes, Git, free space and DLL before a new B stage.

- **Earlier passing package.** `codex/unreal-m3-living-structures` at
  `7e0815a2`, spacing probe `8f82d5e1`. Unreal first. M3 open.
  Locate this checkpoint via `git log -1 -- demos/m3/M3SharedTrack.mp4`.
  `B:/TCE-build-staging/52d988ba6a7542f99c6f29db2fe58d11/Windows/TCE.exe`
  - [Passing measurements and commands](#passing-on-a-shared-track).
    UE 5.8 Development, zero cook errors and 12 warnings. Logs under
    `recordings/m3-large-settlement/track195-*.log`. Three portraits,
    real-time gait, hauling, door, 10k sweep and Smoke passed.
    No kernel or save change. Both previous logs failed the new check.
  - 10,024 people at 1440p on RTX 4070 Ti, moving 1× test.
    9.993/21.656 ms mean/p99, 3,791.3 MiB process. Investigate
    added ground and route sampling on the game thread.
  - Next check passing near obstacles, toe roll and loaded strides,
    moving silhouettes, harsh facial shadows and the sparse terrain
    against the reference images. Preserve the kernel's trip data and
    agent-designed structures. Check processes, free space, Git and
    DLL before another B stage.

- **Earlier portrait package.** `codex/unreal-m3-living-structures` at
  `a36bd77d`, distant clothing `562bab0a`. Locate the checkpoint via
  `git log -1 -- demos/m3/M3CrownTurn.mp4`. Unreal first. M3 open.
  `B:/TCE-build-staging/c664d684dbe74949981bf6cbefada9fd/Windows/TCE.exe`
  - [Close walk, breakfast, commands and reference gaps](#hair-in-direct-sun-and-side-light).
    UE 5.8 Development, cooked with zero errors and 12 warnings.
    Logs in `recordings/m3-large-settlement/ridge192-*.log`.
    Two noon turns, meal, moving 10k and Smoke passed. 256 Blender
    profiles passed. [Previous clothing tests](#clothing-across-the-crowd).
    Kernel, saves, DLL and web unchanged.
  - [Moving test](#crowd-travel-measurements), 10,024 people at
    1440p on RTX 4070 Ti. 1,076 samples, 9.300/21.127 ms mean/p99.
    Game 7.920, render 7.216, GPU 6.904 ms. Process 2,770.7 MiB.
    No full rebuilds. The p99 still exceeds the target.
  - Next measure actual clearance between opposite walkers vs
    camera occlusion. Recheck real-time feet, loaded travel, ghosting,
    harsh facial shadows and limited ground cover. Keep the kernel
    authoritative and preserve work on procedural structures.
    Inspect processes, Git, free space and DLL before a new B stage.

- **Earlier crowd travel package.** `codex/unreal-m3-living-structures` at
  `d17fff85`, sweep probe `3076cd17`. Locate this checkpoint via
  `git log -1 -- demos/m3/M3CrowdDay.mp4`. Unreal first. M3 open.
  `B:/TCE-build-staging/900b1566c1524144af3ec7ecbf44cafd/Windows/TCE.exe`
  - [Launch, captures, timings and test commands](#moving-through-the-crowd).
    UE 5.8 Development, cook zero errors and 12 warnings. Logs under
    `recordings/m3-large-settlement/tail190-*.log`. Passed two normal
    sweeps, real time, recorded dawn and midday, frozen jumps, meal
    and Smoke with collision and save/load. No kernel or save change.
  - 10,024 people, 1,899 sites, 1440p, RTX 4070 Ti. No full simple
    crowd rebuild during travel. 1× mean 9.245–9.367 ms, p99
    17.222–17.624 ms. Real time 8.807/17.575 ms. Process 2.7–3.8 GiB.
    Check the higher render thread time and slow frames before scaling.
  - Next compare simple and detailed residents in daylight. Keep the
    tunic dye on sleeves, belt and neckline through detail changes.
    Investigate faint silhouettes on moving walkers, loaded foot
    contact, crown edges and sparse ground cover against the README
    and GTA VI detail references. Preserve agent-designed structures.
    Recheck Git, processes, free space and DLL before a fresh B stage.

- **Earlier near focus package.** `codex/unreal-m3-living-structures` at
  `b833cdd9` with daylight and turning `6e250517` and captures
  `052051d9`. Find this checkpoint via
  `git log -1 -- demos/m3/M3NearFocus.mp4`. M3 open, Unreal first.
  `B:/TCE-build-staging/576bedea3362448f93ec7a17e233f918/Windows/TCE.exe`
  - [Launch and check the meal](#focusing-on-the-hands). UE 5.8
    Development. Cook passed with 12 AsyncIoDelete warnings.
    Logs under `recordings/m3-large-settlement/eyes188-*.log`.
    Two meals, noon bend, 10k overview, Smoke including collision
    and save/load, Blender and [portrait meter](#open-shade) passed.
    Use capture start 5 or later. The runner rejected 1 before launch.
    No kernel, protocol or save changes.
  - Repeat [noon and overview](#looking-into-a-bend) with this
    package and add `-RequireRouteTurn` to noon. Seed 2 day 30,
    RTX 4070 Ti 1440p, 10,024 people, 1,899 sites, 128 detailed
    rigs at normal 1×. Over 1,060 frames, mean/p99 9.442/13.660 ms,
    game/render/GPU means 8.188/6.491/6.790 ms. Process 3,714.6 MiB.
    The sun187 run measured 9.187/13.016 ms and 3,734.4 MiB.
    Repeating the old step184 package (`ctrl188-big`) gave
    9.137/12.790 ms, 3,709.1 MiB. Repeating this package
    (`again188-big`) gave 9.237/12.963 ms, 2,684.3 MiB.
    Both builds can show both memory ranges. The high runs
    already showed about 1,427 MiB at engine startup, the low
    runs about 326 MiB. Cause unresolved. Fixed camera only.
  - Next measure movement through the 128-rig boundary. Improve loaded
    walking, eye shape and hair silhouette against GTA VI reference
    detail. Check what the kernel exposes for a visible meal portion.
    Preserve agent designs and address sparse M3 fields. Check Git,
    processes, disk and DLL before a fresh B stage as below.

- **Earlier stride package.** `codex/unreal-m3-living-structures` at
  `f5c457e7` with portraits `924aa2c7` and clock `1b4f5824`.
  Find this checkpoint with `git log -1 -- demos/m3/M3RouteStride.mp4`.
  Unreal first. M3 is open. No kernel, protocol or save changes.
  `B:/TCE-build-staging/d56f4762bc9f4275aecf3eee21959866/Windows/TCE.exe`
  - [Launch, gait and portraits](#walking-in-real-time). UE 5.8
    Development. Logs in `recordings/m3-large-settlement/step184-*.log`.
    Cook had zero errors and 12 warnings. Skip the earlier `feet182`
    package with the fixed-height crowd check. Real-time route,
    accelerated turn, meal, two 10k views and Smoke passed, including
    collision and save/load. Blender passed on the exported head.
  - Day 30 seed 2, 1440p, RTX 4070 Ti. Run the [10k overview](#looking-into-a-bend)
    with this package, then add `-RealTime`. Both had 10,024 people,
    1,899 sites, 128 detailed rigs and 24 local collision traces.
    Real time, 1,199 frames, mean/p99 8.353/10.367 ms. Game/render/GPU
    means 7.135/5.313/7.020 ms, process 2,666.1 MiB. Normal 1×,
    1,085 frames, 9.226/12.995 ms, 7.939/6.422/6.837 ms, 2,692.1 MiB.
    One camera and different simulation rates. No claim about moving
    through a city. The view at dawn is dark.
  - Next inspect noon self-shadow and crown edges in motion against
    the GTA VI detail target. Try a smoother heel roll and check
    walking with a load. Then measure moving through the 128-rig
    boundary and address sparse field cover. Preserve concurrent work.
    Check Git, processes, disk and DLL before a fresh B stage below.

- **Earlier timed bend package.** `codex/unreal-m3-living-structures` at
  `af43bf3b` on the route and portrait work through `73f87810`.
  Find this evidence with `git log -1 -- demos/m3/M3RouteTurn.mp4`.
  UE 5.8 Development. No change to the kernel or saves. M3 remains open.
  `B:/TCE-build-staging/d46d720dfcad4e198a2bb9c34bdc4aa8/Windows/TCE.exe`.
  - [Turn comparison and launch](#turning-through-the-bend). Use the
    same day 545 noon recording with `-RequireRouteTurn` and the new
    package. Logs in `recordings/m3-large-settlement/arc180-*.log`.
    Skip `bend179` which failed compile on shadowed camera yaw.
    Cook finished with zero errors and 12 cleanup warnings.
  - Noon turn, diner, carrier, live overview, three camera stops and
    Smoke with collision and save/load passed. Seed 2, 1× and 1440p,
    10,024 residents, 1,899 sites, 1,081 frames. Mean/p99 9.259/13.283 ms,
    game/render/GPU means 7.970/6.396/6.810 ms. Process 2,702.2 MiB
    sampled. 128 of 3,128 nearby residents matched the full sort.
  - Next test long-trip foot contact, stiff shoulders and the sharp
    highlight over the forehead. Check distant trees and sparse cover
    around fields. Try continuous camera travel at the detail limit.
    Check Git, running processes, space and DLL freshness before
    building on a fresh B stage with the commands below.

- **Earlier route package.** `codex/unreal-m3-living-structures` at
  `69f8a270` with head `7ba1d1b8`, wrist `e79fa7e7`, portrait material
  `5b1f2d60` and evidence `5effda3c`. Find this checkpoint with
  `git log -1 -- demos/m3/M3WalkBend.mp4`. M3 remains open.
  UE 5.8 Development, same kernel and saves.
  `B:/TCE-build-staging/2af4ba363ef5496689086d155e79c5c4/Windows/TCE.exe`.
  - [Two live route checks and launch commands](#looking-into-a-bend),
    [head](#hair-and-eyes-in-side-light) and [wrist](#wrist-through-a-meal).
    Logs in `recordings/m3-large-settlement/route178-*.log`. Use
    `noon` for the bend. The first `turn` invocation supplied the
    Windows subdirectory twice and never launched. Cook finished with
    zero errors and 12 temporary directory cleanup warnings.
  - Noon, big, meal, morning close-up, three camera stops and Smoke
    passed, including collision and save/load. 10,024 residents and
    1,899 sites on seed 2 at 1440p and 1×, 1,091 frames, mean/p99
    9.173/12.991 ms, GPU 6.762 ms mean, process 2,702.8 MiB at sample.
    The 128 detailed slots matched a full sort of 3,123 candidates.
    The rainy clearing has little of the layered cover in the concept.
  - Next smooth the walking turn without displacing the feet. Recheck
    the bright hair edge at noon, distant trees and field margins.
    Test continuous travel across the detail limit. Use the build
    command below with a fresh B stage after checking Git, free space,
    processes and DLL freshness. Keep the kernel authoritative.

- **Earlier selection package.** `codex/unreal-m3-living-structures` at
  `7d802863` with portraits at `ec703b68` and meal reach at `2198301a`.
  Find the evidence commit with `git log -1 -- demos/m3/M3RigSelection.jpg`.
  M3 remains open. UE 5.8 Development, same kernel and saves.
  `B:/TCE-build-staging/413f4f0c79bd4dc8b77dee222ab2d329/Windows/TCE.exe`.
  - [Selection, timing and commands](#choosing-the-nearest-128),
    [daylight](#daylight-on-the-face) and [meal](#fitting-the-bite).
    Local logs in `recordings/m3-large-settlement/rank174-*.log`.
    Cook had zero errors and 12 temporary directory cleanup warnings.
    The earlier `cheekUE172` attempt failed shader validation. Skip it.
  - Big, meal, close, three camera stops and Smoke passed, including
    collision and save/load. Seed 2 at 1440p and 1×, 10,024 residents,
    1,899 sites, 9.246/12.916 ms frame mean/p99 and 6.815 ms mean GPU.
    The 128 detailed residents matched the independent sort.
  - Next inspect the crown silhouette and the wrist join in motion.
    Test continuous travel across the 128-person limit. Check field
    density, trampled grass and ground contrast in crowded streets.
    Keep using a fresh B stage and the build command below. Check
    Git, running processes, stage space and DLL freshness first.
- **Earlier ground package.** `codex/unreal-m3-living-structures` at
  `43a65796` over `a8d5dc02`. Find the evidence commit with
  `git log -1 -- demos/m3/M3TrampledVillage.jpg`. M3 remains open.
  `D:/TCE-build-staging/2e883616979f4f71a5fd01b2ca59d2b8/Windows/TCE.exe`.
  - [Turf](#turf-between-the-houses), [meal](#meeting-the-hand),
    [water trip](#morning-light-on-a-carrier) and [roof work](#reading-the-thatch-from-above).
    UE 5.8 Development. Cook had zero errors and 12 cleanup warnings.
    Logs in `recordings/m3-large-settlement/scuff170-*.log`. Both
    street survey settings, live village, noon trail cache and Smoke
    passed including save/load and collision. No kernel changes.
    Seed 7, 528 people, 1440p at 1×, 6.822/8.636 ms mean/p99,
    GPU 6.361 ms. See the previous package for the 10,024-person run.
  - Check Git, processes and disk. D had under 10 GiB free. Use a new
    absolute stage on B for the next package, e.g.
    `./tools/build-unreal.ps1 -Package -StageOnly -StageDirectory ("B:/TCE-build-staging/"+[guid]::NewGuid().ToString("N"))`.
    Use `-SkipKernel` only with a verified matching DLL.
  - Next look at fingers near the moving mouth, clearance above
    the collar, hair silhouette and standing transitions. Compare
    summer trail contrast, seasonal grass and crop density against
    the concept. Test heavier streets and the 128-rig boundary.
- **Earlier meal package.** `codex/unreal-m3-living-structures` at
  `6d9356d2` over `3ecbf649` and `f9a08767`. Find the evidence commit
  with `git log -1 -- demos/m3/M3MealLift.jpg`. UE 5.8 Development
  `D:/TCE-build-staging/1e4bea719f5341708387677db9a28fe2/Windows/TCE.exe`.
  M3 stays open. Unreal first. Check Git, processes and available disk
  before `./tools/build-unreal.ps1 -Package`. Preserve concurrent work.
  - [Meal](#meeting-the-hand), [delivery](#morning-light-on-a-carrier)
    and [roof detail](#reading-the-thatch-from-above). Zero cook errors,
    12 AsyncIoDelete warnings. Logs in `recordings/m3-large-settlement`
    under `lift169-*.log`. Meal, carrier, doorway, large settlement
    and Smoke passed. No kernel, web, protocol or save changes.
  - Seed 2 at 1×, 1440p, RTX 4070 Ti, 10,024 people, 1,899 sites,
    128 detailed rigs, 1,050 frames. Mean/p99 9.540/13.713 ms.
    Game, render and GPU means 8.268, 6.366 and 6.789 ms.
    Resident memory 3,700.9 MiB. Short early settlement only.
  - Seed 7 street controls passed, 61 vs zero worn doorways in
    `base170-{street,off}.log`. Improve
    organic ground transitions, the hair silhouette and fingers. Check
    clearance under the chin, individual mouth proportions and the
    empty reach during meals. Keep food choice in the kernel. Seasonal
    foliage and crops, seated figures, dense streets and changes across
    the 128-rig boundary need more work.
- **Earlier crowd package.** `codex/unreal-m3-living-structures` at
  `4e9c8ab9` over `e7a1c106`. Find the evidence commit with
  `git log -1 -- demos/m3/M3CrowdDye.jpg`. UE 5.8 Development
  `D:/TCE-build-staging/d5e54db2940b4021b59556993ea28b6c/Windows/TCE.exe`.
  M3 remains open. Unreal first. Preserve concurrent work. Check Git,
  processes and disk before `./tools/build-unreal.ps1 -Package`.
  - [Crowd comparison](#the-crowd-beyond-the-first-row), [meal](#watching-a-meal)
    and [delivery](#carrying-fifteen-litres). Zero cook errors and 12
    cleanup warnings. Logs in `recordings/m3-large-settlement/shade165-*.log`.
    All 12 live and lifecycle checks passed. The frozen Village also passed
    three terrain detail transitions, with 1,709 bodies and 1,573
    lightweight heads checked on return. Collision error was 0.001 cm.
    No kernel, web, save or protocol changes.
  - Unrecorded 1× RTX 4070 Ti at 1440p with 128 detailed rigs. Seed 2,
    10,024 people, 1,899 sites and 1,067 frames. Mean/p99 9.382/13.242 ms,
    game 8.131, render 6.380, GPU 6.747 ms and 2,718.6 MiB resident.
    Seed 7, 528 people, 124 sites, 1,481 frames, mean/p99 6.754/8.446 ms,
    GPU 6.301 ms and 2,189.3 MiB resident.
  - Check stiffness in seated lightweight figures and camera crossings
    near the limit of 128 rigs. The hair notch persists. The kernel's
    `Population::eat` selects goods at step completion, so avoid naming a
    food during the empty-handed reach. Improve shoulder motion, seasonal
    foliage and crop variation. Reassess the repetitive roofs and bare
    ground in the seed 7 street view against the README concept.
- **Earlier gaze package.** `codex/unreal-m3-living-structures` at
  `9356a9a3` over `49f89083`. Find the evidence commit with
  `git log -1 -- demos/m3/M3RelaxedMeal.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/76171bea2e114eaf95e5e972213107f7/Windows/TCE.exe`.
  M3 remains open. Unreal first. Preserve concurrent kernel work.
  Check Git, processes and disk before `./tools/build-unreal.ps1 -Package`.
  - [Eyes and hair](#watching-a-meal). All 12 packaged checks passed,
    including save/load and collision. Zero cook errors and 12 cleanup
    warnings. Logs in `recordings/m3-large-settlement/gaze163-*.log`.
  - Unrecorded 1× RTX 4070 Ti at 1440p with 128 detailed rigs. Seed 2,
    10,024 people, 1,899 sites and 1,062 frames. Mean/p99 9.430/14.199 ms,
    game 8.113, render 6.520, GPU 6.755 ms and 2,662.5 MiB resident.
    Seed 7, 528 people, 124 sites, 1,469 frames, mean/p99 6.810/8.514 ms,
    GPU 6.355 ms and 2,193.3 MiB resident.
  - Next address changes in dress and skin outside the detailed group.
    The dark mark near the part remains. Investigate food in the hand
    during meals, shoulder motion, vegetation and crop variation.
- **Earlier water package.** `codex/unreal-m3-living-structures` at
  `dc7476c6` over `38af4379`. Find the evidence commit with
  `git log -1 -- demos/m3/M3HideLoad.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/90ff0d52c6d3434698c00ec2f96f8f43/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check Git, processes and disk before
  `./tools/build-unreal.ps1 -Package`. Preserve concurrent kernel work.
  - [Carrying fifteen litres](#carrying-fifteen-litres) and
    `recordings/m3-large-settlement/joints162-*.log`. Zero cook errors,
    12 cleanup warnings. All 12 packaged checks passed including
    save/load, collision and 18 synthetic load fits. The 20 L pure
    case hits both clearance limits. The real water delivery used
    15 L. Blender checked the continuous hem and shared joint normals.
  - Unrecorded 1× RTX 4070 Ti at 1440p, 128 detailed rigs per view.
    Seed 2, 10,024 people, 1,899 sites, 1,102 frames, mean/p99
    9.079/12.818 ms, game 7.812, render 6.322, GPU 6.767 ms,
    resident 2,692.5 MiB. Seed 7, 528 people and 124 sites, 1,480
    frames, mean/p99 6.763/8.610 ms, GPU 6.308 ms, resident
    2,214.0 MiB. These are short views with a capped detailed group.
  - Check relaxed eyelids, part and temples under changing light.
    The limbs still flex as two pieces. Improve shoulder movement,
    transitions to distant people, seasonal foliage, crops and streets.
- **Earlier stride package.** `codex/unreal-m3-living-structures` at
  `f7240baa` over `059abfaf`. Find the evidence commit with
  `git log -1 -- demos/m3/M3StrideHem.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/b3f107f6aa3a49fdbbcd704aebe24e6a/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check Git, processes and disk before
  `./tools/build-unreal.ps1 -Package`. Preserve concurrent kernel work.
  - [Stride comparison](#a-walk-with-water), [skin and grip](#looking-across-the-village)
    and `recordings/m3-large-settlement/drape160-*.log`. Zero cook
    errors, 12 cleanup warnings. All 12 passed including walk, doorway,
    meal, wood, wrap, passing, save/load with collision, both settlement
    views, stone, roof and field. The 300 g toolstone stayed seated over
    2,419 samples, the pair at 3238 shared 2,065 samples and resident
    36 reached the field over 2,311 samples with no broken poses.
  - Unrecorded 1× RTX 4070 Ti at 1440p, 128 detailed rigs per view.
    Seed 2, 10,024 people, 1,899 sites, 1,103 frames, mean/p99
    9.080/12.694 ms, game 7.801, render 6.263, GPU 6.784 ms,
    resident 3,680.5 MiB. Seed 7, 528 people, 37 occupied homes
    and 110 residents within 40 m, 1,486 frames, mean/p99
    6.734/8.656 ms, GPU 6.279 ms, resident 3,190.3 MiB.
  - Next join the lower trim to the fabric, check bent elbows and
    vary vessel shape with the delivered load. Check the notch near
    the hair part, shoulder motion and skin beyond the detailed group.
    Continue seasonal foliage, crop and denser street validation.
- **Earlier skin package.** `codex/unreal-m3-living-structures` at
  `7b911d56` over `27f07ca4`. Find the evidence commit with
  `git log -1 -- demos/m3/M3DaylightSkin.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/6301795093524610a6853eea326aeff3/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check Git, processes and free space
  before `./tools/build-unreal.ps1 -Package`. Preserve kernel work.
  - [Walk and breakfast](#looking-across-the-village) and
    `recordings/m3-large-settlement/skin159-*.log`. Zero cook
    errors, 12 cleanup warnings. Walk, doorway, meal, wood, wrap,
    passing, smoke with save/load and collision, large settlement,
    neighbourhood, toolstone, round roof and farming passed. The
    300 g stone stayed seated over 2,411 samples. At site 3238
    two roofers shared 2,067 samples with 2.959 cm arm margin.
    Resident 36 reached the field over 2,303 samples, no broken poses.
  - Unrecorded 1× RTX 4070 Ti at 1440p, 128 detailed rigs per view.
    Seed 2, 10,024 people, 1,899 sites, 1,104 frames, mean/p99
    9.066/12.558 ms, game 7.779, render 6.255, GPU 6.759 ms,
    resident 3,655.8 MiB. Seed 7, 528 people, 37 occupied homes
    and 110 residents within 40 m, 1,481 frames, mean/p99
    6.758/8.265 ms, GPU 6.301 ms, resident 3,181.4 MiB.
  - Next address the raised tunic hem, stiff shoulders, the angular
    temple and wrist, and the rigid vessel. Continue M3 agricultural
    and seasonal visuals and denser settlement validation.
- **Earlier wrist package.** `codex/unreal-m3-living-structures` at
  `580b66ea` over `b79b68ba`. Find the evidence commit with
  `git log -1 -- demos/m3/M3Wrist.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/8613bd9a90f149c4bec676d5e4268162/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check Git, processes and disk
  before `./tools/build-unreal.ps1 -Package`. Preserve kernel work.
  - [Reaching for a bite](#reaching-for-a-bite) and
    `recordings/m3-large-settlement/wrist156-*.log`. Zero cook
    errors and 12 cleanup warnings. Walk, doorway, meal, wood, wrap,
    passing, smoke with save/load and collision, large settlement,
    neighbourhood, toolstone, round roof and farming passed.
    The 300 g stone stayed seated over 2,423 samples. At site
    3238 two roofers shared 2,061 samples with 2.959 cm arm margin.
    Resident 36 prepared plot 57 over 2,313 samples, 0.090 cm hand gap.
  - Unrecorded 1× RTX 4070 Ti at 1440p, 128 detailed rigs in each view.
    Seed 2, 10,024 people, 1,899 sites, 1,110 frames, mean/p99
    9.016/12.581 ms, game 7.762, render 6.267, GPU 6.759 ms,
    resident 3,669.6 MiB. Seed 7, 528 people, 37 occupied homes
    and 110 residents within 40 m, 1,478 frames, mean/p99
    6.770/8.495 ms, GPU 6.315 ms, resident 3,188.9 MiB.
  - Next improve finger silhouettes and wrist shading under side
    light. Check head and neck turns, hair silhouette and movement
    against the GTA VI detail reference. Continue M3 seasonal
    foliage, agriculture and denser street validation.

- **Previous tunic package.** `codex/unreal-m3-living-structures` at
  `7d4a8a3b` over `1fe81cf0`. Find the evidence commit with
  `git log -1 -- demos/m3/M3Yoke.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/0051f187296b4a7d980d227840c6db5e/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check Git, processes and disk
  before `./tools/build-unreal.ps1 -Package`. Preserve kernel work.
  - [Across the shoulders](#across-the-shoulders) links the replay.
    `recordings/m3-large-settlement/cloth155-*.log` and
    `yoke154-validate.log` hold the evidence. The initial cloth154
    shader used a reserved name and failed the package check. Discard
    that result. The corrected cook had zero errors and 12 cleanup
    warnings. Walk, delivery, passing, meal, wood, wrap, smoke with
    collision and save/load, large settlement and neighbourhood passed.
  - Unrecorded 1× RTX 4070 Ti at 1440p, 128 detailed residents each.
    Seed 2, 10,024 people, 1,899 sites, 1,106 frames, mean/p99
    9.050/12.887 ms, game 7.790, render 6.339, GPU 6.740 ms,
    resident 3,667.3 MiB. Seed 7, 528 people, same 37 occupied
    homes as below, 1,482 frames, mean/p99 6.751/8.635 ms, GPU
    6.294 ms, resident 3,174.9 MiB. Neither measures a dense city.
  - Next address the sharp join between wrist and palm at meal
    frame 36. Keep the grip pivot, thumb and roof contact tests.
    Improve hair silhouette and neck movement against GTA VI detail
    references. Continue M3 seasonal foliage, crops, long trips
    and denser settlement profiling before dependent work.

- **Previous face package.** `codex/unreal-m3-living-structures` at
  `fd9e74ef` over `43d335a1` and `eb0a4ae8`. Find the evidence commit
  with `git log -1 -- demos/m3/M3Temple.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/82bdd0c3bb4b4b2fabba7606f15e9e25/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check Git, processes and disk before
  `./tools/build-unreal.ps1 -Package`. Preserve concurrent kernel work.
  - [The last strides](#the-last-strides) links the replay commands.
    See `recordings/m3-large-settlement/face153-*.log` and
    `nose153-validate.log`. Zero cook errors, 12 cleanup warnings.
    Close walk, doorway, meal, wood, wrap, passing, smoke with save/load
    and collision, large settlement and occupied neighbourhood passed.
    The new lower lid check failed on the old mesh, then passed on
    the revised FBX. Kernel, web and commons unchanged since checks below.
  - Unrecorded 1× at 1440p, RTX 4070 Ti. Seed 2, 10,024 people, 1,899
    sites, 1,110 frames, mean/p99 9.019/12.834 ms, game 7.738, render
    6.273, GPU 6.752 ms, resident 3,695.3 MiB. Seed 7, day 1195,
    528 people, 37 occupied homes within 40 m of (7012,2812), 110
    residents, 1,479 frames, mean/p99 6.767/8.529 ms, GPU 6.314 ms,
    resident 3,181.1 MiB. Each used 128 detailed rigs.
  - Next fit the sleeve caps to the yoke and improve the collar and
    arm folds. Check profile highlights, jaw and neck motion, longer
    trips, seasonal vegetation, crops and denser streets.

- **Earlier walking package.** `codex/unreal-m3-living-structures` at
  `3745c9b3` over `7812f6ca`. Find the evidence commit with
  `git log -1 -- demos/m3/M3Travel.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/1de19d5741f643189ec57d3279dac59b/Windows/TCE.exe`.
  M3 remains open. Unreal first. Check processes, Git and disk
  before `./tools/build-unreal.ps1 -Package`. Preserve kernel work.
  - [A second trip](#a-second-trip) links both sets of replay commands.
    Under `recordings/m3-large-settlement` use `spacing150-*.log`.
    The cook had zero errors and 12 cleanup warnings. Gathering and
    plot, close follow, delivery, passing, smoke including collision
    and save/load, and large settlement passed. The earlier 147–149
    builds exposed a missed builder, a compile error and an outdated
    loaded shoulder and crown reference. Keep the 0.1 cm socket and
    3 cm open doorway limits. Use the actual outgoing polyline because
    the new brief may already be 50 m from the start. No kernel, web
    or commons changes since the checks below.
  - Seed 2, 1×, 10,024 people, 1,899 buildings, 1440p RTX 4070 Ti.
    1,109 frames without capture. Mean 9.022 ms, p99 12.614 ms,
    game 7.764 ms, render 6.241 ms, GPU 6.703 ms, resident
    3,669.9 MiB. Indoor places 4,905 with zero overflow. This is
    the starting view with 128 detailed people, not a dense street.
  - Next improve the hard hairline, eyelids, elbow bends and cloth
    edges against the GTA VI reference. Check the change of pose
    at the end of a long route. Continue seasonal vegetation and
    crop work, then validate denser settlements before advancing.

- **Earlier gathering package.** `codex/unreal-m3-living-structures` at
  `10d31eb0` over `b6fc1ea0`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3Gatherers.mp4`. UE 5.8 Development
  `D:/TCE-build-staging/88e38c58bd7c4477bf66e23647e6d39a/Windows/TCE.exe`.
  M3 open. Check Git, disk and processes before packaging again.
  - [Gathering together](#gathering-together) has the replay command.
    Logs in `recordings/m3-large-settlement/spacing146-*.log`. Cook
    had zero errors and 12 cleanup warnings. Paired gathering and
    haul, door, passing, smoke including collision and save/load,
    and large settlement all passed. No changes to the kernel, commons
    or web since the 1,458 / 31 / 213 tests, fmt, clippy and web build.
  - Seed 2 at 1× with 10,024 people and 1,899 buildings, 1440p RTX
    4070 Ti, no recording. Mean 8.966 ms, p99 12.624 over 1,116
    samples. Game 7.721 ms, GPU 6.730 ms, resident 3,653.5 MiB.
    4,905 indoor places with zero overflow. Starter view only.
  - Next check the two carriers on the stage zero plot at minute
    85,581. Improve shoulder and neck continuity, clothing, faces and
    hair. Continue seasonal ground cover and denser settlement tests.

- **Earlier cargo package.** `codex/unreal-m3-living-structures` at
  `df436853` over `975809cd`. Find the evidence commit with
  `git log -1 -- demos/m3/M3Cargo.mp4`. UE 5.8 Development package
  `D:/TCE-build-staging/92c36d03ce8f47f9b9718f0792ca285d/Windows/TCE.exe`.
  Check Git, processes and disk before `./tools/build-unreal.ps1 -Package`.
  M3 remains open. Unreal first. Preserve concurrent kernel work.
  - [Bringing water home](#bringing-water-home) has the commands.
    Under `recordings/m3-large-settlement` use `cargo145-*.log`. The
    first cargo143 replay exposed reversed hands. Skip the failed
    cargo144 shader cook. The final cook had zero errors and 12
    cleanup warnings. Both hand imports checked the actual contact
    vertices. Close delivery, door, passing, meal, toolstone, roof
    pair, tend, smoke with collision and save/load, and large scene
    passed. The meal had 186 contact samples with 1.386 cm peak gap.
    The stone had 2,424 samples, the roof pair 2,063 together and the
    field probe a 0.090 cm peak gap. No kernel or web changes.
  - The noon follow of 1014 on day 545 confirmed the 10 kg firewood
    bundle. The extra seed 3 wrap replay passed the old tests but
    showed overlapping gatherers and a VSM marking queue warning.
    Inspect the two residents on the same timed path at minute 85579.
  - 1440p RTX 4070 Ti, no recording, seed 2 at 1×, 10,024 people
    and 1,899 buildings. Mean 9.011 ms, p99 12.503 over 1,111
    samples, game 7.733 ms, GPU 6.727 ms, resident 3,677.9 MiB.
    4,905 home places and zero overflow. Dense streets remain untested.
  - Next separate gatherers on shared patches and matching hauls.
    Refine the shoulders, neck, grip and hair, then continue
    seasonal ground cover, crops and denser settlement validation.

- **Earlier grip package.** `codex/unreal-m3-living-structures` at
  `6adad0bd` over `4d5338ab`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3Grip.mp4`. UE 5.8 Development package
  `D:/TCE-build-staging/7028f50f5eab4a7cada9ab1dd3c46e75/Windows/TCE.exe`.
  Check Git, active builds and disk before `./tools/build-unreal.ps1 -Package`.
  M3 remains open. Unreal first. Preserve concurrent kernel work.
  - [Hands in motion](#hands-in-motion) has the comparison and replay.
    Under `recordings/m3-large-settlement`, use the evidence paths in
    `hand140-base.log` and `hand141-meal.log`. Skip the first hand140 cook.
    The corrected cook had 12 cleanup warnings and zero errors. Meal,
    toolstone, roof pair, tend, rise, smoke (collision and save/load)
    and large scene passed. Kernel, commons and web unchanged since
    checks below (1,458, 31 and 213 tests respectively).
  - RTX 4070 Ti at 1440p without recording, seed 2 at 1×, 10,024
    residents and 1,899 buildings. Mean 8.903 ms across 1,124 samples,
    p99 12.489 ms, game 7.665 ms, GPU 6.752 ms, resident 3,662.6 MiB.
    4,905 home places, 91.04 cm minimum gap, no overflow. This starter
    settlement tests population pressure, not dense urban rendering.
  - Next track actual goods and water through doorway deliveries,
    improve hair silhouettes and the thumb seam, then continue
    seasonal ground cover, farming and density work.

- **Earlier skin package.** `codex/unreal-m3-living-structures` at
  `9aee7b14` over `565906d2`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3Skin.mp4`. UE 5.8 Development package
  `D:/TCE-build-staging/af8cf44813ef4c7ca203cca85f983c3c/Windows/TCE.exe`.
  Check Git, active builds and disk before `./tools/build-unreal.ps1 -Package`.
  M3 remains open. Unreal first. Preserve concurrent kernel work.
  - [Faces in light and shade](#faces-in-light-and-shade) has the
    video and comparison. Under `recordings/m3-large-settlement`,
    read the first line of `brow136-turn.log` and `skin139-turn.log`
    for the two paths. Skip intermediate skin137 and skin138.
    All seven skin139 runs passed including 32-person collision and
    save/load smoke. Both profiles, the turn, meal, work pair and
    large scene reported the shared profile on all 128 detailed rigs.
    The cook had 12 cleanup warnings and zero errors. No kernel,
    commons, protocol or web edits since the checks below.
  - 1440p on the RTX 4070 Ti, without frame recording. GPU means for
    1543 and 126 went from 8.057 and 7.729 to 8.258 and 7.825 ms.
    Seed 2 at 1× with 10,024 people and 1,899 buildings averaged
    8.953 ms over 1,118 samples, p99 12.285, game 7.676, GPU 6.717 ms,
    resident 3,645.1 MiB. The probe found 4,905 home places, 91.04 cm
    minimum gap and zero overflow. This dim, rainy view of starter
    posts does not cover dense streets or the concept art's layering.
  - Next improve original hair silhouettes and hands against the GTA VI
    reference. Follow actual cargo through the doorway. PersonInfo
    supplies good and water but Unreal currently draws timber for both.
    Keep meal and transport state distinct. Check manual orbit and
    continue seasonal ground cover, farming and density work.

- **Earlier expression package.** `codex/unreal-m3-living-structures` at
  `f7d41f9b` over `bf42ec2a`. Find the capture commit with
  `git log -1 -- demos/m3/M3Expression.mp4`. Local UE 5.8 Development
  `D:/TCE-build-staging/547a9a108b854d06908da800783b9dc2/Windows/TCE.exe`.
  Check Git, concurrent builds and disk before `./tools/build-unreal.ps1 -Package`.
  M3 remains open. Keep Unreal first. Let residents determine their
  own designs and preserve concurrent kernel work.
  - [A closer look at a meal](#a-closer-look-at-a-meal) and
    [Watching roof work](#watching-roof-work-from-the-yard) have the
    recordings and commands. Local `recordings/m3-large-settlement/roof135-*`
    passed seven checks. `brow136-*` passed ten including the turn,
    bite, two profiles, door, tools, pair, rising, save/load smoke and
    large snapshot. The cook had 12 cleanup warnings and zero errors.
    `brow136b-validate.log` records the Blender rig checks.
    Kernel, commons and web unchanged since the 1,458 / 31 / 213
    passing tests, formatting, strict Clippy and web build.
  - Turn and large run had 1,478 and 4,905 assigned household places,
    zero overflow and minimum gaps of 91.06 and 91.04 cm. Seed 2, 1440p,
    1×, 10,024 people, 128 detailed, 1,899 buildings. Over 1,113
    samples mean 8.990 ms, p99 12.408 ms, game 7.713 ms, GPU 6.689 ms,
    resident 3,666.2 MiB. Dense completed streets remain unmeasured.
  - Next test skin scattering and finer pigment in matching light
    against the owner's GTA VI quality target for original characters.
    Check hair silhouettes, hands, manual orbit and actual carried goods.
    Continue M3 farm, seasonal ground cover and density checks.

- **Earlier walk package.** `codex/unreal-m3-living-structures` at
  `213d6082` over `58bcf810`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3RoofWalk.mp4`. Local UE 5.8 Development
  `D:/TCE-build-staging/0acc87dade7f45958bf513acfd9214d5/Windows/TCE.exe`.
  Check Git, active builds, disk and any concurrent work before
  `./tools/build-unreal.ps1 -Package`. M3 stays open. Unreal first.
  - [From thatching to breakfast](#from-thatching-to-breakfast) includes
    the replay command and video. Check local `recordings/m3-large-settlement/yard133-*`
    for two passing returns from partial thatch, two from repair, smoke
    with save/load, the portrait turn and large run. The older seed 7
    repair save reports a different content fingerprint and still loads.
    Cook had 12 cleanup warnings and zero errors. Skip intermediate
    `yard132`. Kernel, commons and web remain unchanged.
  - Turn and large run retained 1,478 and 4,905 assigned household
    places, zero overflow and minimum gaps of 91.06 and 91.04 cm.
    Seed 2, 1440p, 1×, 10,024 people, 128 detailed, 1,899 buildings.
    Over 1,084 samples mean 9.235 ms, p99 13.740 ms, game 7.930 ms,
    GPU 6.684 ms, resident 3,657.6 MiB. Slightly higher than the prior
    run. Dense completed streets remain unmeasured.
  - Next address the obstructed pre-release view at yaw 0° and rapid
    orbit in narrow yards. Check if the kernel supplies food or carried
    goods that should be visible at the hand. Continue original skin,
    expressions, hair and clothes toward the owner's GTA VI detail
    reference. Preserve agent designs and recheck M3 ground cover,
    farming, seasonal variation and density against the concepts.

- **Earlier face package.** `codex/unreal-m3-living-structures` at
  `583940ec` over `990f5b76`. Locate the capture commit with
  `git log -1 -- demos/m3/M3Faces.mp4`. UE 5.8 Development package
  `D:/TCE-build-staging/8a47eeba05ba42fb9c250e45df57a64a/Windows/TCE.exe`.
  Check Git, processes and disk before `./tools/build-unreal.ps1 -Package`.
  - M3 open. Unreal first. [Faces in the morning crowd](#faces-in-the-morning-crowd)
    tracks the visible changes and 0.125× and 0.25× tests. Keep original
    residents. Use the detail of the owner's GTA VI reference to judge
    skin, hair, clothing and performance in motion.
  - `recordings/m3-large-settlement/fringe131-*` passed Blender, Windows
    cook, turn, meal, two more portraits, doorway, flint, roof pair,
    rise, collision, save/load smoke and large settlement. Earlier
    `fringe128` and `fringe129` failed shader compilation. `fringe130`
    exposed dark ridges on the hair. Only use the corrected `fringe131`.
    Unchanged kernel, commons and web use the passing suite below.
  - Seed 2, 1×, 1440p, 10,024 people, 128 detailed, 1,899 buildings,
    1,219 trees. Over 1,113 frames, mean 8.992 ms, p99 12.790 ms,
    game 7.759 ms, GPU 6.641 ms, resident 3,636.9 MiB. Early construction
    still leaves much of this settlement open.
  - Next check the return from work at 3238. The earlier 1× capture
    followed 126 from a board through the door to a meal but reported
    21 blocked views and no eave samples. Verify the actual covering.
    Continue expressions, individual hair, access, ecology and density.

- **Earlier collar package.** `codex/unreal-m3-living-structures` at
  `2cf64fe4` over `90e78675`. Locate its evidence commit with
  `git log -1 -- demos/m3/M3Collar.mp4`. Local UE 5.8 Development
  client `D:/TCE-build-staging/1ae2f8e5833a4d60993137391c27b893/Windows/TCE.exe`.
  Check Git, disk space and active builds before `./tools/build-unreal.ps1 -Package`.
  - M3 open. Unreal first. [A blink at the doorway](#a-blink-at-the-doorway)
    shows original lid, throat and collar changes. Kernel, wire and saves unchanged.
    Use the 0.125× turn and 0.25× meal commands above. Discard results from
    the intermediate `neck125` and `neck126` cooks.
  - In `recordings/m3-large-settlement`, `neck127b-validate.log` passed in
    Blender. `neck127-*` passed turn, meal, two more portraits, door,
    flint, roof pair, rise, collision and save/load smoke and the large run.
    Cook retains legacy _Del warnings. `neck125-*` suite passed fmt,
    strict Clippy, 1,458 kernel, 31 commons, web build and 213 web tests.
  - Seed 2, 1×, 1440p, 10,024 people, 128 detailed, 1,899 buildings.
    1,117 samples, mean 8.957 ms, p99 12.512 ms, game 7.691 ms,
    GPU 6.688 ms, resident 3,636.4 MiB. This rainy early settlement
    has sparse ground cover and many unfinished post rings. It cannot
    establish the cost of dense finished streets.
  - Next soften the angular fringe and closed eyelids, check a worker
    leaving elevated work at 3238 and repeat stepping checks during a
    meal. Continue M3 access, ecology and density. No milestone closed.

- **Earlier crown package.** `codex/unreal-m3-living-structures` at
  `33a52afa` over `84fd2027`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3Crown.mp4`. Local UE 5.8 Development
  client `D:/TCE-build-staging/56b0a0cf577c412684d0d90c638e648d/Windows/TCE.exe`.
  Check Git, free space and running builds before `./tools/build-unreal.ps1 -Package`.
  - M3 open, Unreal first. Original people aiming for GTA VI reference
    detail. [Four portraits](#four-residents-in-morning-light) and
    [turn gaze](#looking-into-a-turn). Kernel, saves, protocol unchanged.
  - Reject the `sweep123` build. Resident 126 showed exposed scalp. Check
    `recordings/m3-large-settlement/sweep124d-validate.log` for all
    256 upper crown variants. Final `sweep124-*` passes meal, three more
    close portraits, flint, roof pair, rise, turn and passing, collision
    and save/load smoke and 1440p benchmark. Earlier unchanged suite in
    `drape111-*` passed fmt, Clippy, kernel, commons and web build/tests.
  - Seed 2 at 1×, 10,024 people, 128 detailed, 1,899 buildings,
    1,107 samples. Mean 9.048 ms, p99 12.511 ms, game 7.785 ms,
    GPU 6.690 ms, 3,629.4 MiB. Single view. Cook retains legacy _Del warnings.
  - Next improve the neck and collar joins under turning, eye surfaces
    and fringe. Check release from elevated work at 3238 and return
    to M3 access, ecology and density. No milestone closed.

- **Earlier turn package.** `codex/unreal-m3-living-structures` at
  `9be5db6c` over `237e341c`. Find captures with
  `git log -1 -- demos/m3/M3TurnGaze.mp4`. Local UE 5.8 Development
  client `D:/TCE-build-staging/08a41c121e83440e9b5a7003de295285/Windows/TCE.exe`.
  Check Git, free space and running builds before `./tools/build-unreal.ps1 -Package`.
  - M3 open. Unreal first, original people aiming for GTA VI reference
    quality. [Turn and iris readback](#looking-into-a-turn). No new state,
    rig slots, save or protocol change.
  - Logs in `recordings/m3-large-settlement/glance122-*`. Meal, flint,
    roof pair, rise, passing, collision and save/load smoke, larger
    settlement, 2117 delivery and a 0.125× turning portrait passed. Seed 2, 1440p 1×,
    10,024 people, 128 detailed, 1,899 buildings, 1,108 samples, 9.026 ms
    mean, 12.495 ms p99, game 7.739 ms, GPU 6.655 ms, 3,634.4 MiB.
  - Next improve crown silhouettes and strand direction in sunlight,
    check neck joins, roof exits and resume broader M3 ecology and access.

- **Earlier face package.** `codex/unreal-m3-living-structures` at
  `ce56a22c` over `9ee4d8e2`. Find captures with
  `git log -1 -- demos/m3/M3Cheek.mp4`. Local UE 5.8 Development
  client `D:/TCE-build-staging/6ec28e0ad4c041eabe9e214d51c0d277/Windows/TCE.exe`.
  Check Git, free space and running builds before `./tools/build-unreal.ps1 -Package`.
  - M3 open. Unreal first, original characters with GTA VI reference
    detail as the target. [Profile](#a-face-in-profile). New face loft
    and skin relief. No simulation or protocol change.
  - In `recordings/m3-large-settlement/`, Blender `alar121b-validate.log`,
    `alar121-*` for meal, flint, paired roof, rise, crossing, collision
    and save/load, large settlement, extended occupied roof and three
    additional face inspections. All passed. Same seed 2 view at 1440p 1×,
    10,024 people, 128 detailed, 1,899 buildings, 1,115 samples,
    8.977 ms mean, 12.722 ms p99, game 7.693 ms, GPU 6.619 ms, 3,616.3 MiB.
  - Next check route-directed eyes during stepping turns. Prioritize
    hair silhouettes, variation across faces, grounded departures,
    ecological detail and larger settlement access.

- **Earlier roof seam package.** `codex/unreal-m3-living-structures` at
  `72345e6b` over `366e9ff4`. Locate the evidence with
  `git log -1 -- demos/m3/M3OccupiedSeam.mp4`. Local UE 5.8 Development
  client `D:/TCE-build-staging/2500ad19ebc142c9989a4617fa569b87/Windows/TCE.exe`.
  Check Git, free space and running builds before `./tools/build-unreal.ps1 -Package`.
  - M3 open, Unreal first. [Occupied seam](#the-occupied-roof-seam).
    Both rendered feet and the board stayed put as the sixth wedge appeared.
    Kernel, saves and protocol unchanged. Local `recordings/m3-large-settlement/seam120-*`
    covers the new 2× check and all seven scenarios listed below. Seed 2 at
    1440p 1×, 10,024 residents, 128 detailed, 1,899 buildings, 1,112 samples,
    8.998 ms mean, 12.145 ms p99, game 7.738 ms, GPU 6.691 ms, 3,628.2 MiB.
  - Next check original face profiles against the GTA VI detail target.
    The other worker still leaves abruptly. Access, ecology and density remain open.

- **Earlier side-light package.** `codex/unreal-m3-living-structures` at
  `446bc394` over `442f890b`. Locate the evidence with
  `git log -1 -- demos/m3/M3Sidelight.mp4`. Local UE 5.8 Development
  client `D:/TCE-build-staging/c07ae40cb1a84dfca35960469a218dc4/Windows/TCE.exe`.
  Check Git, free space and active processes before `./tools/build-unreal.ps1 -Package`.
  - M3 open, Unreal first. [Profile and gaze](#a-glance-over-the-hand).
    Connected ears, nape and filtered hairline. Eyes release the hand at the lips
    and follow it back down. Original people, GTA VI reference quality target,
    5,976 triangles per close head, same material and 128 close rigs.
    Kernel, saves and protocol unchanged.
  - Logs in `recordings/m3-large-settlement/`. Blender `sheen119b-validate.log`,
    fmt, Clippy, 1,458 kernel and 31 commons tests, web build and 213 unit
    tests in `drape111-*`. Seven packaged checks passed in `sheen119-*`
    (meal, flint, roof pair, rise, door, collision and save/load smoke,
    large settlement). Legacy _Del warnings in cook. Seed 2, 10,024 people,
    1,899 buildings, 1440p 1×, 1,121 samples, mean 8.934 ms, p99 12.438 ms,
    game 7.654 ms, GPU 6.673 ms, 3,627.5 MiB.
  - Extra 2× `sheen119-seam` at 3238 passed the sector test but the remaining
    worker jumps between frames 120 and 121. Check continuity first, then
    face variety, rigid hair and angular temples, access, ecology and density.

- **Earlier orbital package.** `codex/unreal-m3-living-structures` at
  `25b4bf3e` over `65204ac4` and `5e194077`. Find the captures with
  `git log -1 -- demos/m3/M3BrowMotion.mp4`. Local Windows Development
  client `D:/TCE-build-staging/f7393ff6cf3c4321b92eea92d9909400/Windows/TCE.exe`.
  Check Git, disk and active builds before `./tools/build-unreal.ps1 -Package`.
  [Portrait](#the-orbital-ridge) and [sleeves](#the-shoulder-in-motion).
  - M3 open. Unreal first. The existing simulation drives the poses.
    Aim for the detail of GTA VI reference stills with original people.
    No copied assets, kernel, save or protocol changes. Unladen shoulder
    height dropped 3 cm. Sleeve caps move with the yoke. The brows now
    follow the face. All four lids now meet the socket.
  - Local logs in `recordings/m3-large-settlement/`. Blender checks in
    `drape112c-validate.log` and `orbit116final-validate.log`.
    `drape111-*` covers fmt, Clippy, 1,458 kernel and 31 commons tests,
    web build and 213 unit tests. The first portrait cook failed on an
    HLSL keyword. Use `orbit116-*` for the final rerun and
    `drape112-*` for the prior garment run. Both passed meal, workshop,
    thatching pair, rise, door, smoke with collision and save/load,
    and larger settlement. See the scenario commands below.
  - 1440p at 1× with 10,024 people, 1,899 buildings and 128 detailed
    rigs measured 9.11 ms mean, 12.86 ms p99 over 1,099 samples,
    7.80 ms game, 6.71 ms GPU and 3,614 MiB resident. The garment
    build measured 8.91 ms mean and 12.62 ms p99 over 1,123 samples.
    These short views do not establish city performance. The cook
    still warns about leftover directories in Saved/Cooked/_Del.
  - Next improve hairline and ear silhouettes in side light. Also check
    attention as the hand drops. Keep checking wrist joins, shoulder
    bunching and the second worker's sector change at 3238. Resume the
    broader M3 access, ecology and density work below.

- **Earlier thumb package.** `codex/unreal-m3-living-structures` at
  `4854a898` over `4f470286` and `d0798b51`. Find the captures with
  `git log -1 -- demos/m3/M3ThumbMotion.mp4`. Local Windows Development
  client `D:/TCE-build-staging/6c29a20445e247ea8247fff1f42ed44d/Windows/TCE.exe`.
  Check Git, running processes and space before `./tools/build-unreal.ps1 -Package`.
  [Meal and workshop checks](#the-working-hand).
  - M3 open. A tapered wrist and separate thumb weight improve the
    meal reach. The first workshop capture showed resident 3 while
    the probe measured 32. The workshop inspector now
    selects 32 at both 0.25× and 1×. Both runs, the 3238 roof pair
    and collision and save/load passed in `maker110-*.log`. The cook
    retains the twelve _Del warnings.
  - See `recordings/m3-large-settlement/thumb109-*.log` for the
    Blender, meal, stone, roof pair, rise, smoke and larger checks.
    The 1440p run at 1× with 10,024 people, 1,899 buildings and 128
    detailed rigs measured 9.20 ms mean, 13.86 ms p99 across 1,088
    samples, 7.86 ms game, 6.64 ms GPU and 3,629 MiB resident.
    This sample predates the workshop inspector change. No kernel,
    save or protocol change. See the preceding test counts below.
  - Next improve shoulders and sleeve seams through arm motion.
    Keep checking wrist and thumb joins, hair, face variety and the
    second worker's sector change at 3238. Resume the broader M3
    access, ecology and density work below.

- **Earlier gaze package.** `codex/unreal-m3-living-structures` at
  `c38fceda` over `dd242add`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3GazeMotion.mp4`. Local Development client
  `D:/TCE-build-staging/7934b6b9ab5046429879ede938de722a/Windows/TCE.exe`.
  Check running builds, Git and free space before rebuilding with
  `./tools/build-unreal.ps1 -Package`. [Live views and repeat commands](#where-people-look).
  - M3 remains open. Nearby eyes and eyelids follow the task, the
    jaw moves during meals, and the hands carry nail and joint detail.
    Nine packaged runs on the new head included doorway 2103, rising
    at 2368 and close views of 126, 1363, 1365 and 1543. Six with the
    hand material included roofs 3238 and 2487, repair at 70 (earlier
    content warning), meal, collision and save/load, and a larger run.
    See `recordings/m3-large-settlement/{fit107,hands108}-*.log`.
    Blender passed. Kernel and commons passed format, strict Clippy
    and 1,458 + 31 tests. Web build and 213 tests passed. Cook still
    reports twelve _Del warnings. No new kernel, protocol or save changes.
  - At 1440p and 1× with 10,024 people and 1,899 buildings, the
    RTX 4070 Ti run measured 9.25 ms mean, 13.77 ms p99 over 1,082
    frames, 7.97 ms game, 6.70 ms GPU and 3,647 MiB resident.
    Only 128 detailed rigs. The prior head-only run on the same scene
    measured 9.82 / 14.63 ms with concurrent Rust tests. No speedup
    claim or dense city acceptance. Legacy Nanite I/O warning persists.
  - Next address the hard wrist and sleeve joins, thumb motion, similar
    faces, ear shape and helmet-like hair. Check the second worker's
    sector transition at 3238. Continue access, seasonal ecology and
    settlement density validation below.

- **Earlier meal package.** `codex/unreal-m3-living-structures` at
  `4c51850b` on top of `3472ef4f`. For the evidence commit use
  `git log -1 -- demos/m3/M3MealMotion.mp4`. The local Development
  client is `D:/TCE-build-staging/6260456b715a468fa424e7adf132bb16/Windows/TCE.exe`.
  Check Git, running processes and free space before rebuilding with
  `./tools/build-unreal.ps1 -Package`. [Meal check and clip](#a-meal-in-willowstead).
  - Logs in `recordings/m3-large-settlement/meal104-*.log`. Blender and
    all six packaged runs passed. The bite, passing at 2103, rising
    at 2368, work at 3238, the larger settlement and collision and
    save/load all ran. The cook retained twelve _Del cleanup warnings.
    The short 1440p sample at 1× with 10,024 residents and 1,899
    buildings measured 9.02 ms mean, 12.66 ms p99, 7.75 ms game,
    6.69 ms GPU and 3,604 MiB resident over 1,109 frames. Only
    128 detailed residents. The staged client logs a legacy Nanite
    I/O path warning. Do not generalize to dense streets or long runs.
  - M3 open. Next soften the hair silhouette, vary the repeated
    profiles, orient gaze and animate the jaw during meals. Track
    the remaining worker's abrupt move between sectors at 3238.
    Continue the access, environmental and density work below.

- **Earlier portrait package.** `codex/unreal-m3-living-structures` at
  `78f2df31` over `6bda9d9a` and `d4ba370a`. Find the capture commit with
  `git log -1 -- demos/m3/M3PeopleBlink.mp4`. Run the local test client at
  `D:/TCE-build-staging/4652310c29334a619a272d614c7f0444/Windows/TCE.exe`.
  Check Git, disk and running builds before `./tools/build-unreal.ps1 -Package`.
  Use [the close view checks](#residents-at-arms-length) for replay.
  - UE 5.8.3 cook passed with twelve existing _Del cleanup warnings.
    Logs are under `recordings/m3-large-settlement/form103-*.log`.
    All twelve packaged checks passed. Four live close views, passing at
    entrance 2103, two thatching pairs, repair and departure at 70
    (older content warning), 528 and 10,024 residents and a collision
    and save/load smoke. At 10,024 the mean was 8.99 ms and p99 12.70 ms.
    Dense streets, extended play and distant crowd detail remain open.
  - Blender checks passed. Both Rust workspaces passed fmt, strict Clippy
    and tests (1,458 kernel and 31 Commons). Web built and 213 tests
    passed. No kernel, protocol, content or save changes. No imported
    game character assets.
  - M3 remains open. Improve the eating contact, gaze, hair silhouette
    and shoulder movement. At 1× one worker left 3238 but another
    snapped as the next board appeared. Trace the remaining contact
    across this handoff without adding a fictional trip. Keep the
    earlier stance and access issues open.

- **Earlier cloth package.** `codex/unreal-m3-living-structures` at
  `d5f9bec2` over `f4c216de` and `928b918c`. Locate the evidence commit
  with `git log -1 -- demos/m3/M3RoofSix.jpg`. Launch the private test
  build at `D:/TCE-build-staging/cb80d47e87d1495f9a691a71b781635b/Windows/TCE.exe`.
  Check Git, free space and running processes in C:/TCE before
  `./tools/build-unreal.ps1 -Package`. UE 5.8.3 cooked with zero errors
  and twelve cleanup warnings under `unreal/Saved/Cooked/_Del`.
  - [Cloth and live measurements](#cloth-in-motion),
    [roof progress](#following-the-next-roof-sector) and
    [ground at entrances](#ground-at-walls-and-entrances).
    See logs `apron94` and `drape96` in `recordings/m3-large-settlement`.
    Twelve ground runs and eighteen final runs passed including smoke,
    collision, save/load and live inspection. At 1440p the final
    1,709-person roof view averaged 7.056 ms, p99 8.606, GPU mean
    6.567. The 10,024-person test had early sites only.
    Both Rust workspaces passed fmt and strict Clippy. Kernel 1,458
    and Commons 31 tests passed. Web built and 213 tests passed.
    No kernel, protocol, generation or save changes.
  - M3 open. In the 10× run at 3238 the site gained a sixth sector
    then waited for thatch. Next trace the workers on either side
    of that change at normal speed. Check whether they leave before
    the board moves. Avoid showing a walk without a matching trip.
    Rigid sleeves, similar bodies, sparse yards, diverted access at
    2819, stance at 2494 and dense city validation remain open.

- **Earlier shared roof package.** `codex/unreal-m3-living-structures` at
  `903807f8` over `c80daa3f`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3SharedSeam.jpg`.
  Run `D:/TCE-build-staging/03642036a14d4b70a25b037f9ceb2779/Windows/TCE.exe`.
  Check Git, free space and processes before `./tools/build-unreal.ps1 -Package`.
  Eleven cleanup warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Replay the shared seam](#two-builders-at-one-roof-seam).
    Iver and Ulmer were actually thatching. Both now work beside their
    partners on separate installed sectors. Watch logs `base91`, `pair91`
    and `tuck92` under `recordings/m3-large-settlement`. Shared arm,
    grip and foot checks passed on both partial roofs and at house
    70 during repair. Resident 27 stayed on the board for 1,018 samples
    after 26 left. Collision, save/load and both exclusions passed.
    The live 1,709-person run at site 3238 averaged 7.024 ms at 1440p,
    p99 8.469, GPU mean 6.520. The 528-person view averaged 6.704 ms.
    Rust fmt and Clippy, 31 Commons tests, 43 grammar tests, web build
    and 213 tests passed. The previous full kernel run covers identical
    sources. These changes affect Unreal and the packaged test only.
  - M3 open. Next follow the scaffold when the household finishes
    a sector. Verify actual continuity before claiming that residents
    walk between positions. Investigate the remaining unplaced work
    without blocking the door at 2819 or giving 2494 an adult stance.
    Similar clothing, bare yards and dense city performance remain open.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `b06264b9` over `b0db0a6e`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3ReedFit.jpg`.
  Run `D:/TCE-build-staging/d119e693388943ec99f99b86aa519fa3/Windows/TCE.exe`.
  Check Git, free space and processes before `./tools/build-unreal.ps1 -Package`.
  Ten cleanup warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Replay construction and repair](#fitting-reeds-along-a-curved-eave).
    Finer reed ends, contact on both sides of the seam and hand flex
    passed Blender, Unreal import and packaged checks. See `eave89` and
    `flex90` under `recordings/m3-large-settlement`. Live at 1440p,
    1,709 residents at a partial roof averaged 7.261 ms, p99 8.904,
    GPU mean 6.773. The separate 528-person village averaged 6.662 ms.
    Shared-board departure, workshop grip, collision and save/load passed.
    Both Rust workspaces passed fmt and Clippy. Commons, 43 grammar
    tests, the web build and 213 web tests passed. The full kernel
    suite was last run on identical sources. No kernel or save changes.
  - M3 open. Inspect household actions visible inside half-built homes
    at 3238 and 2487 before assigning any new hand target. Only three
    people had work contacts across this world. Check actual action,
    inventory and floor placement. Avoid implying an extra roofing job.
    Field rims, sparse surroundings, similar silhouettes and dense
    city performance remain open.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `d6b4d023`, field and harvest checkpoint `8848c5ce`. Locate this
  checkpoint with `git log -1 -- demos/m3/M3ReedCrew.jpg`.
  Run `D:/TCE-build-staging/415e0bfb850d402f8c55b661018e5520/Windows/TCE.exe`.
  Check Git, free space and processes before `./tools/build-unreal.ps1 -Package`.
  Nine cleanup warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Replay the repair](#how-a-roof-changes-as-people-mend-it).
    Matched upkeep frames, live repair crew, 528-person settlement,
    six-design restoration, collision and save/load passed. Logs
    under `recordings/m3-large-settlement` use `prior88` and `reed88`.
    1440p live village mean 6.638 ms, p99 8.044, GPU mean 6.169.
    The repair save has an older content fingerprint. Rust and web
    sources unchanged since the checks in the previous entry.
  - M3 open. Next inspect the eave profile and the contact of the
    workers' hands with its underside. Keep roof clearance and the
    work paid for by the household intact. Field rims and repeated
    stubble remain visible. City-scale performance remains unverified.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `cecfb74a`, field edges `eca2ca35`. Checkpoint via
  `git log -1 -- demos/m3/M3HarvestSun.jpg`.
  Run `D:/TCE-build-staging/68e2c008dba7461faef23ca6ef0e98bc/Windows/TCE.exe`.
  Check Git, free space and processes before `./tools/build-unreal.ps1 -Package`.
  Nine cleanup warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Field and harvest checks](#grain-at-the-field-edge-and-after-harvest).
    Frozen leafy views, cut stalks, live harvest, live neighbourhood,
    collision and save/load passed. Logs in `recordings/m3-large-settlement`
    use prefixes `pre86`, `border86` and `straw87`. Live 528 at 1440p
    averaged 6.680 ms, p99 8.286, GPU mean 6.198, 2,172 MiB resident.
  - Both Rust workspaces passed fmt and strict Clippy. All 31 Commons
    tests, 14 field tests, web build and 213 web tests passed. Full
    kernel suite last passed on identical sources at `2fba2478`.
  - M3 open. Dark soil rims and regular spacing remain visible.
    Next check how clearly the light shows roof condition under
    repair and from settlement scale. City scale remains unverified.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `e66e6a8f`, winter gate `7db2fbb6`, checkpoint via
  `git log -1 -- demos/m3/M3SurveyHomes.jpg`.
  Run `D:/TCE-build-staging/797fc56ddf584d44b2d77815f6ad3d60/Windows/TCE.exe`.
  Check Git, free space and processes before `./tools/build-unreal.ps1 -Package`.
  Eight cleanup warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Wear and replay commands](#where-people-walk-between-homes).
    The live 528-person neighbourhood, frozen 1,363-person trail,
    wear disabled, autumn rain, 300 days to winter, collision and
    save/load passed. See `recordings/m3-large-settlement/wear85-*.log`.
    Live 1440p mean 6.694 ms, p99 8.408, GPU mean 6.205, 3,057 MiB.
    The first material in `wear84` failed the dry trail contrast test.
  - Both Rust workspaces passed fmt and strict Clippy. All 31 Commons
    tests, 17 path tests, web build and 213 web tests passed.
    The full kernel suite last passed on identical sources at `2fba2478`.
  - M3 open. Next investigate abrupt green field edges in the live
    view against actual sowing and crop density. Compare close and
    settlement views. Check how much of the exposed roof edge and
    the condition of the thatch remain visible at that scale. Keep
    agent designs intact. City-scale performance remains unverified.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `f445fdb2` with the checkpoint at `git log -1 -- demos/m3/M3ReturnSection.mp4`.
  Run `D:/TCE-build-staging/8f2c5c75e8484c33857e8cadb060b5f9/Windows/TCE.exe`.
  Check Git, disk and active processes before `./tools/build-unreal.ps1 -Package`.
  Seven cleanup warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Work location](#when-the-work-site-is-elsewhere) in `748df169`
    and `dbcee8b4` passed the old room, current post and live coating checks.
    The current package repeated the room, floor and 22-member restoration.
  - [Return walks](#coming-home-through-the-eaves) passed for two workers
    at 1440p, including the yard shade and clearance checks. Gilmar's exit,
    packaged collision, save/load and live settlement passed. See
    `recordings/m3-large-settlement/door83-*.log` and `fix83-*.log`.
    Kernel, Commons and web unchanged since tests at `2fba2478`.
  - Live 528-person neighbourhood, 124 buildings, 110 residents in 37
    occupied homes within 40 m, 1,474 samples at 1440p. Mean 6.790 ms,
    p99 8.543, GPU mean 6.314, 3,068 MiB resident. No active builders
    in the sampled frame. Use the workshop and repair runs for contact.
  - M3 remains open. In `door83-homes` the uniform ground between
    houses and abrupt changes of cover stand out. Next compare the
    kernel wear and clearing grids with the path and ground masks
    at close and settlement scale. Retain room for the paths, crops,
    structures and actual work. The return camera is still steep.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `e818aad5` with the checkpoint at `git log -1 -- demos/m3/M3RoofSection.mp4`.
  Run `D:/TCE-build-staging/0a0123ae5cf84a1d82901c0b7c23a1f6/Windows/TCE.exe`.
  Check disk space, Git and running processes before rebuilding with
  `./tools/build-unreal.ps1 -Package`. Six cleanup warnings remain
  under `unreal/Saved/Cooked/_Del`.
  - [Four repair exits](#following-a-repair-crew-out) passed at 1440p.
    Gilda's return, collision and save/load passed. The live 528-person
    run averaged 6.785 ms, p99 8.482, GPU mean 6.315, 3,052 MiB resident.
    There were 110 residents in 37 occupied homes within 40 m.
    See `recordings/m3-large-settlement/arc82-*.log`.
  - The six-design M3 fixture restored the crown and 16 roof panels
    exactly. The wattle save restored all 22 members of building 65
    and its 30.1046 m² floor. In that view a workshop builder was
    gesturing at home while the workshop stood outside. Check the
    kernel trip, work site and component before drawing a work pose.
    Kernel, Commons and web unchanged since tests at `2fba2478`.
  - M3 remains open. Improve visible contact with actual work,
    return cutaways and the sparse ground between homes. Keep the
    kernel authoritative and development focused on Unreal.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `a653543c` with the checkpoint at `git log -1 -- demos/m3/M3RainLight.jpg`.
  Run `D:/TCE-build-staging/75c057c70d9d4e41b7aa60aae929d2e9/Windows/TCE.exe`.
  Check processes, disk space and Git before rebuilding with
  `./tools/build-unreal.ps1 -Package`. Five old cleanup warnings
  remain under `unreal/Saved/Cooked/_Del`.
  - [Light on wet ground](#light-on-wet-ground) covers the paired
    trail images and advancing wet village. Packaged smoke, winter,
    night, frozen dawn, occupied homes and dry trail passed. Use
    `recordings/m3-large-settlement/shade81-*.log`. The live
    528-person run averaged 6.744 ms, p99 8.303 at 1440p. Kernel,
    Commons and web unchanged since checks recorded at `2fba2478`.
  - M3 stays open. Prioritize the roof cutaway when crossing the
    threshold and visible work at the right part of the building.
    Respect the installed member transforms and worker contact
    checks. The sky still lacks clouds and the yards lack detail.
    Continue Unreal first and use the kernel's existing decisions.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `47445ff0` including `a619a699`. Find the accompanying checkpoint
  with `git log -1 -- demos/m3/M3DoorwayFollow.mp4`.
  Run `D:/TCE-build-staging/974c8b2ce0cd41cbb5f25a2204feb01d/Windows/TCE.exe`.
  Check disk space, Git and active builds before rebuilding with
  `./tools/build-unreal.ps1 -Package`. Five old cook cleanup warnings
  remain under `unreal/Saved/Cooked/_Del`.
  - [Doorway replay](#through-the-doorway) covers four approaches.
    Gilda returned to home 77 with zero blocked samples. The saved
    repair world has a different content fingerprint and passed
    verification of all 52 chunks. Packaged smoke passed collision
    and save/load. Kernel, Commons and web unchanged since checks
    recorded at `2fba2478`.
  - [Surveyed trails](#worn-ground-underfoot) covers the matched dry
    captures, cache, rain and winter runs. The live 528-person run
    averaged 6.818 ms at 1440p with 37 occupied homes near the focus.
    Use `recordings/m3-large-settlement/tread80-*.log`.
  - M3 remains open. Ease the abrupt roof cutaway while following
    people and improve stiff gestures without guessing which part
    they are repairing. Check vegetation and actual wear between
    homes, light in rain and more occupied settlements. Keep agent
    decisions in the kernel and prioritize the Unreal presentation.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `e8234bc5` including `fa17f823`, checkpoint via
  `git log -1 -- demos/m3/M3RepairApproach.mp4`.
  Run `D:/TCE-build-staging/2127e36935344faba4d0f9d2cf37bcc8/Windows/TCE.exe`.
  Check disk space, Git status and active builds before rebuilding
  with `./tools/build-unreal.ps1 -Package`. Five old cook cleanup
  warnings remain under `unreal/Saved/Cooked/_Del`.
  - [Walk out to work](#out-to-mend-the-roof) covers four approaches
    and the board contact fix. Replace `ledge77` with `street78` in
    the stage filename for this package. Orla and Gilda approached,
    Gilda returned, and collision and save/load passed again.
    Kernel, Commons and web unchanged since the checks at `2fba2478`.
  - [Occupied homes](#occupied-homes-at-dawn) covers both 1440p profiles
    and the negative control. The 528-person village averaged 6.744 ms,
    p99 8.394 ms with 37 occupied homes near the focus. See
    `recordings/m3-large-settlement/{ledge77,street78}-*.log`.
  - M3 remains open. Ease the camera at the door, check for eave
    obstruction, then improve the visibility of actual travel wear
    and plant cover between homes. The first work gestures still
    lack a known component. Keep material use tied to kernel evidence.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `6f49b2e6`, checkpoint via `git log -1 -- demos/m3/M3FallowAfter.jpg`.
  Run `D:/TCE-build-staging/d9b70e0cc8bf4ba7bcb8629f4c5a7403/Windows/TCE.exe`.
  Check disk space and running work before `./tools/build-unreal.ps1 -Package`.
  Five old cook cleanup warnings persist.
  - [Resting ground](#resting-ground) has matched images and replay
    commands. Both relief checks, live harvest, Gilda's 18.64 m walk,
    collision and save/load passed. For [home returns](#from-the-yard-to-the-hearth)
    use the new stage above. Logs in `recordings/m3-large-settlement/earth76-*.log`.
    Kernel, Commons and web unchanged since the checks at `2fba2478`.
  - The live 1,709-resident grain view at 1440p on the RTX 4070 Ti
    averaged 8.608 ms, p99 10.388 ms, GPU mean 8.090 ms over 1,163
    frames with 128 detailed rigs, 381 buildings and 2,686 headed grain
    clusters. Compare 8.584 / 10.247 ms on the previous package.
  - M3 remains open. Follow a helper arriving at work, check reed
    contact and crowd spacing, and test a mature settlement with
    densely occupied, fully roofed streets. Field outlines still
    read as rectangles from above.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `983e1d9c`, checkpoint via `git log -1 -- demos/m3/M3YardReturn.mp4`.
  Run `D:/TCE-build-staging/3a41fe219ec640e8becbee8f88bffad7/Windows/TCE.exe`.
  Check disk space and running work before `./tools/build-unreal.ps1 -Package`.
  Five old cook cleanup warnings persist.
  - [From the yard to the hearth](#from-the-yard-to-the-hearth)
    has the clip, live replay commands, wrist and doorway checks,
    plus larger settlement measurements. Two ground and two platform
    returns passed. The remaining worker continued for 242 samples.
    Tending, wedge contact, collision, save/load, resumed maintenance
    and advancing harvest passed. See `recordings/m3-large-settlement/rim75-*.log`.
    Kernel, Commons and web unchanged since the checks at `2fba2478`.
  - Frame mean / p99 in ms at 1440p on the RTX 4070 Ti were
    7.177 / 8.971 with 1,363 residents, 8.584 / 10.247 with 1,709
    and 8.925 / 12.536 with 10,024. All three had matching revisions.
  - M3 remains open. Compare the bare plots with the frozen day 545
    control. Improve field relief and boundaries without inventing
    plants. Follow a helper arriving at work and check reed contact
    and crowd spacing. Test fully roofed, densely occupied streets.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `b8e813ee`, checkpoint via `git log -1 -- demos/m3/M3LateShift.mp4`.
  Run `D:/TCE-build-staging/0231bbd6bf604ed9aab2e40e1c2e5ede/Windows/TCE.exe`.
  Before rebuilding with `./tools/build-unreal.ps1 -Package`, check
  space and active work. Five old cook cleanup warnings remain.
  - [Low sun in the repair yard](#low-sun-in-the-repair-yard) has
    the matched frames, replay and controls. Both default yard walks
    passed. The second measured 262 dark samples in 3,500, mean 52.92.
    The old frame failed at 852 and 33.99. Noon, Night, atmospheric
    crew, tending and doorway passing with foot plants also passed.
    See `recordings/m3-large-settlement/shade74*.log`. The previous
    package passed Smoke collision/save/load and resumed upkeep.
    Kernel, Commons and web are unchanged since the checks at `2fba2478`.
  - Early settlement at 1440p with 10,024 people, 128 detailed,
    1,899 buildings, 1,219 trees and 429 fields. 1,105 frames averaged
    9.058 ms, p99 13.379 ms. Game thread 7.735 ms, render thread
    6.258 ms, GPU 6.613 ms mean, resident memory 3,489.1 MiB. In
    the same crop as the noon control, dawn median grey rose from
    41 to 50. The view shows mostly posts and seedlings.
  - M3 remains open. Trace the arrival and departure of ground
    helpers when work changes. Check clearance under the home
    eave, improve contact with the visible reeds, and benchmark
    mature inhabited buildings with grown fields and active crowds.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `0f80fe78`, checkpoint via `git log -1 -- demos/m3/M3YardCrew.mp4`.
  Run `D:/TCE-build-staging/464f62b20ec3482c9453c0c74158a067/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` after checking space
  and concurrent work. The five cook cleanup warnings persist.
  - [A foothold in the yard](#a-foothold-in-the-yard) covers the
    meshes, contact checks and live views. Blender export checks,
    both households, kneeling, the walk home, field tending, partial
    roof, passing with foot plants at 2103, Smoke collision/save/load
    and resumed upkeep passed. See `recordings/m3-large-settlement/sole73*.log`.
    Kernel, Commons and web unchanged since the checks at `2fba2478`.
  - Early 1440p settlement, 10,024 people, 128 detailed, 1,899 buildings,
    1,219 trees and 429 fields. 1,116 frames averaged 8.969 ms, p99
    12.363 ms. Game thread 7.674 ms, render thread 6.305 ms, GPU
    6.601 ms mean, resident memory 3,468.8 MiB. This mostly shows
    framing and seedlings. The earlier mean was 8.952 ms.
  - Both `light73` modes passed Night and the Gilda replay above
    without frame recording. In the 1440p crop x 110–1809, y 180–1299,
    median 8-bit grey went from 95 to 131 at noon with the experimental
    sky and from 42 to 19 at night. The share below 16 at night rose
    from 0.62% to 22.16%. Much of the riverbank disappears. Keep
    the experiment optional. Improve default low-sun close views,
    then check arrival and departure of ground helpers and test a
    mature settlement. M3 stays open.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `b4e23f7b`, checkpoint via `git log -1 -- demos/m3/M3EaveCrew.mp4`.
  Run `D:/TCE-build-staging/d8323094c36f4532bee94be02c8d2592/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` after checking
  free space and concurrent work. Five cook cleanup warnings remain.
  - [At the edge of the thatch](#at-the-edge-of-the-thatch) covers
    the live replays and limits. Four helper views, both returns,
    crop tending, kneeling, Smoke collision/save/load, resumed upkeep
    and a partial roof passed. The ground check rejected a platform
    worker as intended. See `recordings/m3-large-settlement/bay72*.log`.
    Kernel, Commons and web are unchanged since the validation at
    `2fba2478`.
  - At 1440p the early 10,024-person settlement with 1,899 buildings,
    429 fields, 1,219 trees and 128 detailed residents averaged 8.952 ms
    over 1,118 frames, p99 12.778 ms. Mean game thread 7.652 ms,
    render thread 6.303 ms, GPU 6.529 ms, resident memory 3,474.3 MiB.
    This world still has mostly frames and seedlings.
  - M3 stays open. Improve the feet and check contact on the ground,
    on the boards and when kneeling. Trace how helpers approach and
    leave work. Recheck visibility under the home eave, compare sun
    and shade across times of day and profile a mature settlement.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `0c938220`, checkpoint via `git log -1 -- demos/m3/M3Yard.mp4`.
  Run `D:/TCE-build-staging/c3df31ffc30d4de0a5833621dc952291/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` after checking free
  space and concurrent work. The five old cook cleanup warnings remain.
  - [Past the sapling](#past-the-sapling) has the capture, live replay
    commands, limitations and lighting comparison. Both views of Dara,
    Orla's departure, passing under the low entrance, crop tending,
    Smoke collision/save/load, resumed upkeep and the partial covering
    passed. See `recordings/m3-large-settlement/grove71*.log`. The new
    clearance check rejected a missing trace, a route without both
    risks and a copy with one hit injected. Kernel, Commons and web
    remain unchanged since the checks recorded for `2fba2478`.
  - At 1440p the 10,024-person early settlement with 1,899 buildings,
    429 fields, 1,219 trees and 128 detailed people averaged 8.871 ms
    over 1,128 frames, p99 12.171 ms. Mean game thread 7.611 ms,
    render thread 6.283 ms, GPU 6.546 ms, resident memory 3,470.9 MiB.
    The screenshot mostly shows post frames. Test a mature settlement.
  - M3 stays open. Address helpers without safe platform places,
    the approach to work and brief loss of sight under the home eave.
    Compare shadow detail in the default view with the atmospheric
    option at low sun, checking midday and night before changing it.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `80117d36`, checkpoint via `git log -1 -- demos/m3/M3Homeward.mp4`.
  Run `D:/TCE-build-staging/847f7439e7fa48aca20c5640dd640a12/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` after checking drive
  space and concurrent work. The five old cook cleanup warnings remain.
  - [Home from the roof](#home-from-the-roof) has the replay commands,
    limits and findings. Both homes, the mid-walk and extended captures,
    field tending, Smoke collision/save/load, resumed upkeep and the
    partial roof passed. See `recordings/m3-large-settlement/home70*.log`.
    Unreal and packaged test changes only. Kernel, web and Commons
    were unchanged from the validation recorded under `2fba2478`.
  - The 10,024-person early settlement passed at 1440p with 1,899
    buildings, 429 fields and 128 detailed residents. Across 1,139 frames
    mean 8.787 ms, p99 12.075 ms, game thread 7.545 ms, render thread
    6.202 ms, GPU 6.538 ms mean and resident memory 3,458.3 MiB.
  - M3 remains open. Check camera clearance against neighbouring roofs
    and trees at house 77. Address helpers standing on the hearth when
    there is no safe platform place. Extend the approach to work, test
    a mature settlement and keep the visible actions grounded in state.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `f6d86efa`, checkpoint via `git log -1 -- demos/m3/M3RoofCrew.mp4`.
  Run `D:/TCE-build-staging/983fef697a4942f5be610a0c5de95da6/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` after checking drive
  space and other builds. Existing cook cleanup warnings remain.
  - [Sharing a repair platform](#sharing-a-repair-platform) has the
    commands and findings. The two shift replays passed. A departure
    check at noon correctly failed with zero frames after departure.
    Packaged 1440p checks passed for partial roof 3238, roof restoration
    at 70, field tending, workshop flint and Smoke collision/save/load.
    See `recordings/m3-large-settlement/crew69*.log`. Unreal and
    packaged tests only. Kernel, web and Commons unchanged since
    the test results recorded under `2fba2478`.
  - The 10,024-person early settlement with 1,899 buildings,
    429 fields and 128 detailed residents passed. Across 1,119
    frames at 1440p, mean 8.942 ms, p99 12.734 ms, game thread
    7.689 ms, render thread 6.322 ms, GPU 6.582 ms mean, resident
    memory 3,450.5 MiB. Mature city costs remain open.
  - M3 remains open. Check the departing person's route to the
    doorway and ground. Other workers can still appear inside
    or change positions instantly. Extend contact to other repair
    groups and test a denser developed settlement.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `19829580`, checkpoint via `git log -1 -- demos/m3/M3Mending.jpg`.
  Run `D:/TCE-build-staging/5e9661b8d3784a698aff923a263394f0/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package`. The cook flagged
  five existing subdirectories of `Saved/Cooked/_Del` during cleanup.
  Leave concurrent builds alone and check drive space before packaging.
  - [Repairing an occupied home](#repairing-an-occupied-home) shows
    the commands and limits. Press B near an active home. Packaged
    seed 7 repair and resumption, seed 2 work site, partial roof
    at 3238, maker, field tending, Smoke collision and save/load and
    10,024-person run passed. See `recordings/m3-large-settlement/mend68*.log`.
    The same DLL, web and Commons checks as [Flint in hand](#flint-in-hand)
    apply. Only Unreal and the packaged test changed in this step.
  - Early settlement at 1440p, 1,899 buildings, 429 fields, 128
    detailed residents, 1,128 samples. Mean 8.869 ms, p99 12.619 ms,
    game thread 7.605 ms, render thread 6.264 ms, GPU 6.616 ms mean,
    resident memory 3,421.9 MiB. No mature city claim.
  - M3 remains open. Next check how builders approach and leave
    occupied work sites, extend contact to other repair groups,
    and profile a denser developed settlement. Preserve the kernel's
    ownership of activity, routes, labour and design.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `2fba2478`, checkpoint via `git log -1 -- demos/m3/M3Flint.mp4`.
  Run `D:/TCE-build-staging/2cca231aa4c54662a436305913f3af98/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`.
  - [Flint in hand](#flint-in-hand) includes replay commands and limits.
    Packaged 1440p replays of both makers, 300/120/0 g controls,
    shift end, field tending, natural roof repair and resumption,
    Smoke collision and save/load, and the early settlement passed.
    See `recordings/m3-large-settlement/hands67*.log`.
  - Wire 1.119, save schema 219, content API 200. Schema regeneration
    check, DLL header, content, ten smoke worlds, kernel and Commons
    fmt and strict Clippy passed. Kernel simcheck 1,458 passed, three
    ignored. Commons 31 passed. Web build and 213 tests passed.
    Browser 30 passed, 15 skipped using `PLAYWRIGHT_BROWSERS_PATH`
    set to `C:/TCE/dist/playwright` and the simcheck civ-host.
  - 10,024 residents, 1,899 buildings, 429 fields, 128 detailed
    residents, 1,125 samples at 1440p. Mean 8.892 ms, p99 12.422 ms,
    game thread 7.614 ms, render thread 6.311 ms, GPU 6.540 ms mean,
    resident memory 3,428.7 MiB. Mature city performance remains open.
  - M3 remains open. Seed 7 has active workers at site 70, yet its
    repair platform looks empty. Check the work position against
    the actual roof. Follow with richer work gestures and dense settlements.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `550728df`, checkpoint via `git log -1 -- demos/m3/M3Maker.mp4`.
  Run `D:/TCE-build-staging/23db7acba0084760b3613fb2e1a25039/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`.
  - [A maker at work](#a-maker-at-work) contains replay commands and
    limits. Inspect a firm with R, zoom inside and compare G. Packaged
    1440p maker, related site, frozen, shift end, equipment control,
    recording, Smoke collision and save/load, and the 10,024-person
    test passed. See `recordings/m3-large-settlement/firm64*.log`.
  - Kernel test evidence only. Kernel fmt, strict Clippy, 33 homes tests,
    Commons fmt, strict Clippy and 31 tests, web build and 213 tests
    passed. The full kernel run (1,457 passed, 3 ignored) was earlier.
    No production Rust, save, wire or web changes.
  - Early settlement with 1,899 buildings, 429 fields and 128 detailed
    residents, 1,131 samples at 1440p. Mean 8.850 ms, p99 12.398 ms,
    game thread 7.600 ms, render thread 6.289 ms, GPU 6.535 ms mean,
    resident memory 3,421.6 MiB. Mature city performance remains open.
  - M3 remains open. Next expose observed workpiece or tool use where
    the kernel knows it, check repairs in occupied buildings and test a
    denser developed settlement. Keep interiors grounded in actual use.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `bda5c322`, including site inspection `b3370f80`, wire `4beeaed5`.
  The live floor check is in `4b7f61f7`.
  Run `D:/TCE-build-staging/0ca4834d430d454b996197c65afac964/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  with `git log -1 -- demos/m3/M3WorkshopFrame.jpg`.
  - [Following a workshop move](#following-a-workshop-move) has the
    replay and evidence. Packaged 1440p inspection, live construction,
    a lit round home, Smoke collision and save/load, and the live 10,024
    run passed. Logs under `recordings/m3-large-settlement/work6*.log`.
    Kernel, Commons, web and protocol unchanged since the preceding gates.
  - With 1,899 buildings in early construction, 429 fields and 128
    detailed residents, mean frame time was 8.819 ms over 1,135 samples,
    p99 12.289 ms, GPU mean 6.564 ms and resident memory 3,433.1 MiB.
    This scene does not establish mature town performance.
  - M3 remains open. Next check actual firm activity via GetFirm,
    especially at_work and machines, with revision and identity checks.
    Observe repairs in older occupied buildings and profile a denser
    developed settlement. Workshop interiors remain sparse.

- **Previous package.** `codex/unreal-m3-living-structures` at
  `58d470c7` with ground changes `9b6a6f41` and wire `4beeaed5`. Run
  `D:/TCE-build-staging/f7066ea20713417a9c08a783c3b77607/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  with `git log -1 -- demos/m3/M3Portrait.jpg`.
  - [Faces at the doorway](#faces-at-the-doorway) and
    [wet ground](#wet-ground-around-the-foundations) have comparisons
    and replay details. The final package passed both home views, the
    80 ms delayed entrance, live reaping, Smoke collision and save/load,
    and the live 10,024-person construction run. See
    `recordings/m3-large-settlement/face59-*.log`. The terrain build
    also passed the winter, noon and morning path checks.
  - At 1440p, the final live run averaged 8.934 ms over 1,120 frames,
    p99 12.551 ms, GPU mean 6.587 ms and 3,402.9 MiB resident with
    1,899 buildings and 128 detailed residents. M3 remains open.
    Kernel and Commons fmt, strict Clippy and simcheck passed
    (1,457 and 31 tests respectively, three existing kernel skips).
    The web build and 213 tests passed. No schema or host changes.
  - Next follow agent-led workshop alterations and repair in an older
    settlement. Check materials, occupied space and movement before
    and after construction. Profile a denser built-up town. The shoulder
    silhouette, identical hair shape and sparse yards still need work.
- **Previous package.** `d75d6a7b` with wire `4beeaed5`. Run
  `D:/TCE-build-staging/421f2654ae5347bdb6facf1ddc5b1172/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  with `git log -1 -- demos/m3/M3Waiting.mp4`.
  - [Making room outside](#making-room-outside) covers the new motion,
    return trips, replay commands and two injected delays. Panel startup
    now retries a busy port. The forced retry connected on attempt two.
  - Packaged live harvest, arrivals 16 and 19, entrance 2103 and Smoke
    with collision and save/load passed. See `recordings/m3-large-settlement/`
    for `walk54-*.log`, `fast54-door.log`, `stall54-door.log` and
    `again54-door.log`. Commons formatting, strict Clippy and 31 tests
    passed. Kernel and web were unchanged since `618101ce`.
  - At 1440p, 10,024 people and 1,899 buildings in early construction
    averaged 8.787 ms over 1,139 frames, p99 12.703 ms, GPU mean 6.548 ms
    and 3,407.5 MiB resident. This leaves mature city performance open.
  - M3 remains open. Improve sparse ground cover around active plots,
    repeated faces and rigid clothing. Follow older working settlements
    through agent-led modifications and repairs, then measure them again.
- **Previous package.** `0a924e9b` with wire `4beeaed5`. Run
  `D:/TCE-build-staging/228c52a605464a01a6d1c9ec335e0b1d/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  with `git log -1 -- demos/m3/M3SleeveWall.jpg`.
  - [At the workshop wall](#at-the-workshop-wall) covers the new fit,
    Blender roundtrip checks and remaining visual issues. Live arrivals
    16 and 19, entrance 2103, grain, workshop and Smoke passed. The
    10,024-person early settlement averaged 8.768 ms at 1440p, p99
    12.463 ms, GPU 6.549 ms and resident 3,402 MiB.
  - Next isolate the panel startup failure and trace overlapping
    residents outside the door after crossing.
- **Previous package.** `dad2b77f` with wire `4beeaed5`. Run
  `D:/TCE-build-staging/7b6ebaa280ae4e75b483183cbe455821/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  with `git log -1 -- demos/m3/M3GrainContact.mp4`.
  - [Moving through grain](#moving-through-grain) passed the contact
    and disabled controls, live arrival, harvest and Smoke save/load.
    See `recordings/m3-large-settlement/part48-*.log` and `clip48-reap.log`.
    The early 10,024-person construction view averaged 9.153 ms at 1440p,
    p99 13.024 ms, GPU 6.532 ms and resident 3,394 MiB. No nearby grain
    was active there. Mature city performance remains untested.
  - Next improve the figures' rounded sleeves, recheck clearance
    and observe construction at older lived houses and workshops.
- **Previous package.** `cb202eed` with wire `4beeaed5`. Run
  `D:/TCE-build-staging/b66eb87371df4e478f930feaee800cc1/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  with `git log -1 -- demos/m3/M3JoiningHarvest.mp4`.
  - [Joining the harvest](#joining-the-harvest) passed at 0.25× and
    1×. The repeat of the failed capture and the recording both passed.
    Resident 18 also walked 1.81 m into a tending stance, checked over
    713 frames. Smoke verified collision and save/load. Entrance 2103
    passed the headroom, passing and foot checks in the 1,709-person save.
    The short 10,024-person construction run averaged 8.961 ms at 1440p
    with p99 12.301 ms. See `recordings/m3-large-settlement/lane47-*.log`,
    `clip47-reap.log`, `repeat47-reap.log` and `fast47-reap.log`.
  - The kernel, commons, web and schemas are unchanged from rows45.
    M3 stays open. Check standing grain against moving people and the
    cut edge. Validate busy fields where arrivals coincide or routes are
    blocked. Inspect lived workshop and house work in an older village
    and improve sparse cover and rectangular distant groves.

- **Five farm tasks package.** `codex/unreal-m3-living-structures` at
  `062a6ca2` with wire `4beeaed5`. Run
  `D:/TCE-build-staging/bb0676c782484c9a8324df138fa8213b/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the checkpoint
  commit with `git log -1 -- demos/m3/M3FieldCrew.mp4`.
  - `rows45` passed [five live tasks](#a-crew-works-the-fields), a
    recording, preparation on seeds 2 and 7, Smoke with save/load and
    collision, advancing Village and a 10× seed 12 harvest. Field 82
    transferred 75 sites before capture in 0.056 ms with zero errors.
    See `recordings/m3-large-settlement/season42`, `rows45-*.log` and
    `motion45-reap.log`. The log checker rejected a wrong operation,
    field, missing coworker and one absent plot sample on test copies.
  - Seed 2 day 30 at zoom 36000, 1,601 people, 333 buildings and
    888 trees on the RTX 4070 Ti at 1440p. Over 1,624 frames mean/p99
    was 6.159/7.649 ms, game thread 2.415/4.076 ms, GPU 5.678/5.924 ms,
    resident memory 2,973 MiB. One short view with a similar mean and
    higher p99 than farm41. City performance remains unverified.
  - Schema check, kernel and commons fmt, clippy and simcheck (1,457
    and 31 passed), DLL and header, content, ten smoke seeds, web build,
    213 web tests and 30 browser checks passed. Fifteen opt-in browser
    demos skipped. No save or gameplay changes.
  - M3 stays open. Next check visible transitions between arrival and
    work, including the point where a person joins the crew in the clip.
    Relate reaping to the actual cut edge without moving the kernel's
    target. Check newly built homes and workshops during field work.
    Address sparse ground cover and rectangular distant habitat margins.
    Keep dependent M6 and later visuals on hold.

- **Earlier farming package.** `codex/unreal-m3-living-structures` at
  `067ac64e`. Run
  `D:/TCE-build-staging/7f49e59f5ed2453ead7947209d4ed664/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the evidence
  commit with `git log -1 -- demos/m3/M3FieldReach.mp4`.
  - `farm41` passed [live farming](#watching-a-farmer-at-work) on three seeds,
    frozen farmer and builder, recorded movement, Smoke, advancing Village
    and [harvest](#a-harvest-in-progress). Field 82 moved 75 sites before
    capture in 0.057 ms. Seed 2 day 30 at zoom 36000 on RTX 4070 Ti at
    1440p had 1,601 people, 333 buildings and 888 trees. Over 1,626 frames
    mean/p99 was 6.154/7.485 ms, GPU 5.672/5.925 ms and resident memory
    2,973 MiB. This is one short view. Logs are under
    `recordings/m3-large-settlement/farm41-*.log`.
  - M3 stays open. Carry the existing activity definition's `task` and
    individual `Target::Field` through the append-only boundary for work
    steps, following `work_building` in `civ-sim/src/frames/people.rs`.
    Keep missing details unknown. Test preparation and reaping separately.
    Validate real contact, camera travel and denser settlements. The regular
    cut edge, thin cover and rectangular distant groves remain visible.

- **Woodland margin package.** `codex/unreal-m3-living-structures` at
  `62c1a728`. Run
  `D:/TCE-build-staging/30b06c85efe54787aa887ad9f5a08b2b/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the evidence
  commit with `git log -1 -- demos/m3/M3WoodlandMargin.jpg`.
  - `canopy35` passed [woodland](#the-edge-of-the-woods), Winter,
    256-tree fir only, Spike, Smoke, aerial Crops and advancing Village.
    Seed 2 day 30 at zoom 36000, 1,601 people and 333 buildings on
    RTX 4070 Ti at 1440p gave 6.143/7.434 ms mean/p99, GPU mean
    5.664 ms and 2,952 MiB resident over 1,629 frames. No city claim.
  - M3 remains open. Measure refresh cost during a nearby live harvest.
    Field 89 in the older cut save carries a content warning. Check a
    current world around seed 12 day 140 onward and verify actual reaping.
    Improve sparse understory and the rectangular grove outline without
    changing habitat. Profile repeated mask updates in flight and larger
    lived construction. Keep dependent milestones on hold.

- **Bank shading package.** `codex/unreal-m3-living-structures` at
  `8484107f`. Run
  `D:/TCE-build-staging/32bfb89b962245f2bd4c7c92692c8ef3/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the capture with
  `git log -1 -- demos/m3/M3SurveyedBanks.jpg`.
  - `direct34` passed Smoke, Spike, advancing Village and all three
    [field views](#fields-across-the-valley) with the
    [wider banks](#river-levels-across-the-fields). Live 1440p frame
    mean/p99 6.214/7.761 ms, GPU mean 5.731 ms, 2,927 MiB resident.
  - M3 remains open. Check woodland boundaries against the saved
    habitat, live harvest costs, bank rebuilds during camera travel
    and larger lived construction. Hold dependent work.

- **River levels package.** `codex/unreal-m3-living-structures` at
  `27d846e2`. Run
  `D:/TCE-build-staging/ebf82be294204eb7a3c2a80f51c640ef/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Find the evidence
  commit with `git log -1 -- demos/m3/M3RiverFields.jpg`.
  - `banks32` passed packaged Smoke, Spike, 1440p Crops and advancing
    Village. See [River levels](#river-levels-across-the-fields) and
    [Fields](#fields-across-the-valley) for reproduction. RTX 4070 Ti
    mean/p99 frame ms were 5.448/6.158 paused and 6.224/7.712 advancing.
    Live GPU mean 5.742 ms, resident 2,910 MiB. No city-scale claim.
  - M3 remains open. Next test the aerial bank transition, especially
    the abrupt loss of gravel and the broad pale river cells. Preserve
    the wet/dry split, kernel widths and close mask. Check local harvest
    refresh costs and larger lived construction. Hold dependent work.
- **Inspector package.** `codex/unreal-m3-living-structures` at
  `8b4002c0` with `70f6af91` and `feb65071`. Run
  `D:/TCE-build-staging/b96c89b429d34591a3ba0f8d400815e1/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`.
  - `panel31` passed Smoke (collision, save/load) and two advancing
    excavation runs. Add `-BlankPanelStart` to the day 1
    [worker view](#digging-and-setting-posts) to force a blank page.
    One retry restored Nessa at 24% excavation, 1,994 hand samples.
    Normal startup selected her without retry, 2,001 samples and
    nine cycles, 7.446/8.953 ms mean/p99 at 1440p. The original
    `lip30-work` missed all panel messages. Its cause is unresolved.
  - `lip30` passed the repeat, Smoke, wide Crops and two day 30
    framing runs. 81 detailed and 239 coarse sockets used 24,059
    triangles in 2.158 and 2.157 ms, down from 57,280 in 5.590 ms.
    Check `-RequirePostGrowth` with and without `-FullFrameOrder`.
  - [Fields across the valley](#fields-across-the-valley) covers
    `plots29` and the 1,601-person run at 6.214/7.702 ms. M3 stays
    open. Check river visibility from the same high view, field
    transitions and construction during larger live settlements.
- **Loose soil package.** `codex/unreal-m3-living-structures` at
  `bea717ec` with `2db5e392` and `f8d5def1`. Run
  `D:/TCE-build-staging/768837ee37f7430daa41e2688e860d9e/Windows/TCE.exe`.
  Rebuild via `./tools/build-unreal.ps1 -Package`. Replay
  [Digging and setting posts](#digging-and-setting-posts) and find
  the capture commit with `git log -1 -- demos/m3/M3WorkingHand.jpg`.
  - `spoil28` passed advancing day 1 and day 30 Village checks. Nessa
    made nine press and lift cycles in 1,987 samples. No missing poses
    or camera jumps. Minimum measured gap 0.8 mm. Three waits before
    playback and none during it. The later run gained a post. Both
    finished with matching revisions. 1440p mean/p99 frame ms were
    7.505/9.099 and 7.395/9.060. Building the 320-socket mesh took
    5.590 ms, up from 2.237 ms. Profile and reduce that cost.
  - `packed27` passed Spike, Smoke, M3, 1,709-person Actions and three
    advancing Villages. Repeat with `-RequireTerrainReuse` on day 1.
    Twelve packed grid hits, two decodes, two foliage and two field builds.
    Blender verified sampled hand vertices. No kernel or save changes.
  - M3 stays open. Improve the distant crop surface, soil edges, facial
    detail and loaded-settlement behavior. Hold dependent milestones.
- **Kneeling package.** `codex/unreal-m3-living-structures` at
  `f77c2274`. Run `D:/TCE-build-staging/02e9e7ee1ef9467bbcc1d9eaefcff1fb/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package`. Find the evidence commit
  with `git log -1 -- demos/m3/M3FoundationWorker.jpg`. See
  [Digging and setting posts](#digging-and-setting-posts) for commands.
  - `digpose24` passed Smoke, Actions at 1,709 people, the B command
    (Actions only), and two advancing Villages. 2,007 hand samples at
    site 2039 spanned 10–28 cm above the root. Crowd poses, inspector
    identity, terrain readback and 24 collision traces passed. Day 30
    checked 28,352 post selections across 15 updates and gained a post.
    The first day had two pairing timeouts. Revisions matched at capture.
    Blender 5.2.3 verified hand and limb geometry.
  - Before the camera and soil refinements, `digpose23-ten` repeated
    the 10,022-person test. In 1,192 frames mean/p99 was 8.393/27.779 ms,
    GPU 6.411/6.765 ms, 35 assemblies took 237.74 ms, resident 3,541 MiB.
    Prior equivalent runs ranged from 2,886 to 3,551 MiB even before soil.
  - M3 stays open. Fit the fingers to displayed soil, check camera
    continuity on revision timeouts and improve distant crop geometry.
    Keep the kernel authoritative and hold dependent milestones.
- **Excavation package.** `codex/unreal-m3-living-structures` at
  `d726ddd7`. Run `D:/TCE-build-staging/d8040b9049174f41a647ce2b42aaf566/Windows/TCE.exe`.
  [Digging and setting posts](#digging-and-setting-posts) gives commands and images.
  Local logs in `recordings/m3-large-settlement` use the prefixes below.
  - `framebatch21` at `748f956c` checked 26,462 post selections over 14
    building updates against full ordering. The advancing day 30 Village
    at zoom 7200 used `-ValidateCrowdContact -ValidateBuildingBatches
    -RequirePostGrowth -RequireFramePrefix`. Substitute `-FullFrameOrder`
    for the last option for the control. Both gained a post. Actions, M3,
    Spike, Smoke and resumed Upkeep also passed.
  - For the 1440p stress check substitute `seed2-10000-day30` in the
    snapshot path, set zoom 18000 and omit the dig and validation flags.
    At 10,022 people, 1,901 sites and 1,145 trees, 35 building updates
    fell from 442.42 ms in `sheaves21-ten` to 229.19 in `framebatch21-ten`.
    Frame mean/p99 fell from 8.339/33.502 to 8.240/26.906 ms.
  - `founddig21` failed twice when wildcard staging skipped a cloud-tagged
    JS chunk. `00b9ca2e` registers files individually and checks packaged
    hashes. The check rejected the bad stage and accepted both known
    good packages. No sync settings changed.
  - `founddig22` passed both stages, full ordering, Smoke save/load,
    M3 damage and terrain edits, resumed Upkeep (older content fingerprint)
    and the stress replay. The latter measured 241.31 ms across 35 updates.
    Over 1,206 frames mean/p99 was 8.303/27.507 ms, GPU 6.413/7.207 ms
    and game thread 7.455/26.598 ms. Resident memory reached 3,563 MiB,
    up from 2,897 in the framing run. Recheck memory across longer runs.
    These short early-settlement windows leave dense city performance open.
  - Commons fmt, clippy and 31 tests passed again. Reused the passing
    same-source kernel fmt/clippy and 1,456 tests (three ignored) plus
    web build and 213 tests. No protocol, content or save changes.
    M3 remains open. Work next on actual excavation poses, natural
    variation in worked soil and distant field detail.
- **Thatch package.** `codex/unreal-m3-living-structures` at
  `d29b0a8d` (bundle shading on working and completed coverings).
  Locate the evidence commit with `git log -1 -- demos/m3/M3ReedBundles.jpg`.
  Run `D:/TCE-build-staging/31a5afdb39f741beb499cb44466739a4/Windows/TCE.exe`
  or rebuild with `./tools/build-unreal.ps1 -Package`. See
  [Bundles on a round roof](#bundles-on-a-round-roof) for commands.
  Local logs are `recordings/m3-large-settlement/sheaves21-*.log`.
  The cook succeeded with a temporary directory cleanup warning. Its log
  originally reused the local name `reed1-cook.log`, replacing an earlier
  build log. Use the sheaves21 copy for this run.
  Blender checks and six packaged runs passed, including both repair
  phases, Actions, Village, M3 exact restoration and Smoke save/load.
  The quiet 1440p Village run at 1× showed 10,022 people, 1,901 sites
  and 1,145 trees. Resident memory was 2,886 MiB. Across 1,200 frames,
  mean/p99 was 8.339/33.502 ms, game thread 7.507/32.678 and GPU
  6.414/7.225. Building assembly took 442 ms across 35 updates.
  Nineteen changed no parts and fifteen added only one to three.
  Next reduce repeated assembly work and compare with full batch
  readback, checking contact and revisions. M3 remains open. Improve
  distant field detail, door approaches and visibly distinct agent
  designs. Retain kernel authority and hold dependent milestones.

- **Woodland package.** `codex/unreal-m3-living-structures` at
  `f72bea90` with mixed pole samples (`dec336c0`), woodland floor
  (`50380ee8`) and local plant reuse. Find the evidence commit with
  `git log -1 -- demos/m3/M3WoodlandHollows.jpg`. Run
  `D:/TCE-build-staging/ca0478194f4c4589b1ac85b593a0687c/Windows/TCE.exe`
  or rebuild with `./tools/build-unreal.ps1 -Package`. See
  [Spring woodland](#spring-woodland) for replay commands and
  `recordings/m3-large-settlement/canopy1-*.log` for local evidence.
  Thirteen packaged checks passed, including zero grass, trails,
  terrain, M3 damage and repair, natural Upkeep during and resumed,
  Smoke save/load, and a 10,022-person Village. That run included
  other build work. It confirmed 15 post increases, 31 unchanged
  elevation updates and 2 PCG builds. No remote reuse event occurred
  in its measured interval. The 1,709-person valley averaged 8.457 ms,
  p99 10.238, GPU 7.999/8.279 ms and 206 draw calls at 1440p.
  Reused passing gates for unchanged kernel (1,456, three ignored),
  commons (31), fmt, clippy and web build/tests (213).
  M3 stays open. Check distant field surfaces and repeated roof shapes,
  door approaches and work poses. The patch stock lacks per-tree identity.

- **Wake package.** `codex/unreal-m3-living-structures` at
  `811a6c64` (sleeping poses and wake transition). Find the evidence
  commit via `git log -1 -- demos/m3/M3HouseholdWaking.mp4`.
  Launch `D:/TCE-build-staging/8ba1f21d5f7d451fbdc7139cf2792112/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` in C:/TCE.
  [Sleeping and waking](#sleeping-and-waking) contains replay commands.
  See `recordings/m3-large-settlement/cheek1-*.log` for evidence paths.
  All eight packaged checks passed. Six Actions runs covered midnight
  in two homes, empty stores, daytime tracking, three rises and the
  valley. All matched revisions without expired updates. Smoke passed
  save/load. The six-design M3 fixture passed damage and restoration.
  The 1440p valley at 1× averaged 8.426 ms over 1,187 frames (10.166
  p99), GPU 7.970 mean and 8.347 p99, game thread 3.005 mean, render
  thread 8.420 mean, resident 2,886 MiB. The same 1,709 people, 381
  buildings and 842 trees populated this replay, with 128 people
  shown in detail. Midnight in the 40-person workshop averaged
  5.732 ms (6.558 p99). These short measurements exclude frame export.
  The Unreal-only change reused the preceding kernel, commons and web
  results on unchanged trees.
  M3 remains open. Check work stance transitions and doorway approaches
  where trips still run past openings. Compared with the historical
  concept, the valley still lacks layered canopy, field margins and
  varied roof silhouettes. Prioritize variation from actual cover,
  cultivation and built parts. City-scale performance is unverified.

- **Hearth package.** `codex/unreal-m3-living-structures` at
  `543d5ad0` (sight lines) including `1e422a3c` (fitted hearth and earth).
  Find the capture commit via `git log -1 -- demos/m3/M3HearthNight.jpg`.
  Launch `D:/TCE-build-staging/ecb14768c12148dc9882a774c5a198c2/Windows/TCE.exe`.
  Rebuild from C:/TCE with `./tools/build-unreal.ps1 -Package`.
  See [Around the hearth](#around-the-hearth) for replay commands and
  `recordings/m3-large-settlement/firepit3-*.log` for local evidence.
  All ten initial Win64 Development checks passed including Smoke
  save/load, six designs, the restored floor, rising residents, live
  tracking at 1×, 4× and 8×, two midnight interiors and the 1× valley.
  All eight Actions runs matched revisions with no expired updates.
  Reused the preceding kernel, commons and web results below for
  unchanged trees. No schema, save or world generation changes.
  At 2560×1440 the valley (1,709 people, 381 buildings, 842 trees)
  measured 8.436 ms mean and 10.162 p99 over 1,186 samples, GPU
  7.977 mean and 8.359 p99, game thread 2.906, render thread 8.430
  and 2,870 MiB resident. Home 65 at midnight measured 5.719 ms
  mean and 6.552 p99. Neither measures a city.
  M3 remains open. Prioritize natural rest and work transitions,
  doorway approaches, vegetation and agricultural detail, and
  larger inhabited settlements.

- **Follow package.** `codex/unreal-m3-living-structures` at
  `75af7e59`. Find the capture commit with `git log -1 -- demos/m3/M3FollowingHome.mp4`.
  Launch `D:/TCE-build-staging/b466f150f3fd4360a1b0b06d1794dfee/Windows/TCE.exe`.
  Rebuild from C:/TCE with `./tools/build-unreal.ps1 -Package`.
  [Follow Brisa home](#following-a-resident-home) for commands.
  See `recordings/m3-large-settlement/track3-*.log` for evidence paths.
  Kernel and commons fmt, clippy and simcheck passed (1,456 and 31,
  three kernel tests ignored). Web build and 213 tests passed.
  At 1440p without frame export the 40-person 3× workshop averaged
  6.378 ms (7.994 p99, 5.860 GPU mean). The 1× valley with 1,709
  people, 381 buildings and 842 trees averaged 8.440 ms (10.008 p99)
  over 1,186 samples. GPU mean 7.983 ms, game thread 2.857 ms,
  render thread 8.434 ms, resident memory 2,905 MiB. This is a short
  valley check. City budgets remain open. The 7× wall test measured
  1,635 samples with no interruptions. All 13 packaged checks passed,
  including save/load, two roof passes, midnight, and exact restoration
  in the six-design M3 fixture.
  M3 remains open. Inspect ground-level hearths in home 65 where the
  sloped cutaway floor clips the stone. Check transitions between work
  poses and approach clearance for the two actual doors. The 1× valley
  still lacks the layered vegetation, roof variety and light in the
  README concept. Preserve agent design and the existing trip checks.
- **Wall package.** `codex/unreal-m3-living-structures` at
  `6b92afcc`. Find the capture commit with `git log -1 -- demos/m3/M3WallPace.mp4`.
  Launch `D:/TCE-build-staging/284d0cb5edd3479ab55ad1a2f7a70a32/Windows/TCE.exe`.
  Rebuild from C:/TCE with `./tools/build-unreal.ps1 -Package`.
  See [Watching a builder at speed](#watching-a-builder-at-speed) for
  replay commands. Logs in `recordings/m3-large-settlement/close3-*`
  identify the evidence folders. Use `stance-gate-*` for shared tests.
  Kernel and commons passed fmt, clippy and simcheck (1,456 passed,
  three ignored and 31 passed respectively). Web build and 213 tests
  passed. No change to Rust, protocol, saves or authored content.
  The 40-person workshop at 3× measured 6.373 / 8.040 ms mean / p99
  at 1440p with a 5.856 ms GPU mean. The live 1,709-person valley
  with 381 buildings measured 8.421 / 10.070 ms and 7.968 ms GPU mean
  at 2,842 MiB resident. These are short runs. The city budget is open.
  The package passed 15 checks under `close3-*`, including two roof
  passes and the M3 assembly fixture. The old `close3-home` capture
  selected Brisa but showed the wrong plot. Repeat with the updated
  launcher as in `follow1-home` and `follow2-home` above.
  Smoke passed collision and save/load. At 75× three building updates
  paired before midnight, with no expirations and 40 residents asleep.
  M3 remains open. Compare the trip home at high rates and the next
  change of stance. Improve body joints, plain workshop floors and
  trail edges. From above, repeating cones and deep shade still limit
  the variation and depth visible in the README concepts.
- **Kneeling package.** `codex/unreal-m3-living-structures` at
  `70d66483`. Find the capture commit with `git log -1 -- demos/m3/M3LowCoat.jpg`.
  Launch `D:/TCE-build-staging/0d6a37b9b8134defb54bb7f4346e2819/Windows/TCE.exe`.
  Rebuild in C:/TCE with `./tools/build-unreal.ps1 -Package`.
  [Kneeling](#kneeling-at-a-low-wall) passed seven packaged checks
  under `recordings/m3-large-settlement/kneel4-*`. The 40-person
  live workshop at 1440p took 6.266 / 7.996 ms mean / p99 and 5.763 ms
  GPU mean. The 1,709-person valley took 8.446 / 10.001 ms and 7.990 ms
  GPU mean at 2,819 MiB resident. See the roof entry for shared tests.
  M3 is open. Check transitions between post, kneeling and standing
  poses as work advances, shaded interiors, trail edges and water
  between channel sections. Use the kernel's actual work site.
- **Pitched roof package.** `codex/unreal-m3-living-structures` at
  `17bb4689`. For the capture commit use `git log -1 -- demos/m3/M3PartialThatch.jpg`.
  Launch `D:/TCE-build-staging/430cd88f44494f2aa64c6c04c608895d/Windows/TCE.exe`.
  Rebuild from C:/TCE with `./tools/build-unreal.ps1 -Package`.
  [Partial roofs](#laying-thatch-up-the-slope) passed 14 packaged
  checks under `recordings/m3-large-settlement/course4-*`, including
  live work and the large replay. Blender validated both exports and
  regenerated sources. Kernel and commons passed fmt, clippy and
  simcheck (1,456 with three ignored and 31 respectively). Web built
  and passed 213 tests. M3 remains open. Next check low wall work on
  workshop 74, then trail edges and water between channel sections.
- **River package.** `codex/unreal-m3-living-structures` at
  `5ab78e52`. Identify the capture commit with
  `git log -1 -- demos/m3/M3RiverChannelJune.jpg`. Launch
  `D:/TCE-build-staging/36f79f04473648cb896b5e8c7145beba/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` in C:/TCE.
  [River contact](#shallow-water-beside-the-settlement) passed in
  March and June including repeat captures. Eleven packaged tests
  passed under `recordings/m3-large-settlement/wet2-*` including
  Smoke, Spike, Woodland, a moving camera, close snow, autumn rain
  and the large replay. See the snow entry for shared suite results.
  M3 stays open. Next inspect the remaining missing thatch on both
  slopes of building 177 in the day 240 seed 7 save. Improve the
  visibility of panel-by-panel work and low worker stances. For water
  check midpoints between sections and bound mesh uploads on large maps.
- **Snow surface.** `2ea06e00` on `codex/unreal-m3-living-structures`
  passed [eight packaged checks](#snow-across-worked-ground).
  Launch `D:/TCE-build-staging/510b88fa1c714c7fa152625146295051/Windows/TCE.exe`.
  See `recordings/m3-large-settlement/snow1-*` and `snow-gate-*`.
  Formatting, strict clippy, kernel (1,456 passed, three ignored),
  commons (31), web build and unit tests (213) passed. This pass
  changed no Rust, schema, host or web code. It did not rerun browser
  tests. Channel contact results are above.
- **Mixed settlement scenario.** `e7717e45` adds the opt-in
  [two-seed visual check](#two-seasons-on-the-river). Locate the
  evidence commit with `git log -1 -- demos/m3/M3MixedHomes.jpg`.
  Local saves and timings are under `recordings/m3-large-settlement`
  in `mix2` (seed 3), `mix3` (seed 7) and the matching logs. Ten
  packaged runs passed on the package below. Both 240-day runs
  passed four save/load checks. The example also passed fmt and
  workspace clippy and reproduced the earlier crew result. The full
  suite below ran before the optional example was added. Next compare
  ground shading in the snow and rain captures and work on bare
  transitions around trails and occupied plots. Check that the last
  2.20 m² missing from 177's roof remain legible. No change to the
  simulated rules or save schema.
- **Wall work package.** On `codex/unreal-m3-living-structures`
  at `73c37a5e`. See [smoothing earth](#smoothing-earth-beside-a-window)
  and `git log -1 -- demos/m3/M3WallStroke.mp4` for the capture commit.
  Launch `D:/TCE-build-staging/ef651f3c847d4c29ac0ca7fff132e31e/Windows/TCE.exe`.
  Rebuild with `./tools/build-unreal.ps1 -Package` from C:/TCE.
  Eight packaged checks passed under `recordings/m3-large-settlement/press4*`,
  covering live wall contact, recording, the low panel fallback, the
  off-site save, roof strokes, the 1,709-person valley, Smoke and M3.
  Reused the unchanged kernel DLL and web bundle for staging. Four
  existing AsyncIoDelete warnings. Kernel and Commons fmt, strict clippy
  and simcheck passed (1,456 kernel, three ignored and 31 Commons).
  Web build and 213 unit tests passed. M3 remains open. Further work includes
  access to narrow and low panels,
  transitions between working positions, bare trail edges and repetitive
  round roofs. Keep worker positions authoritative.
- **Earlier window package.** On `codex/unreal-m3-living-structures`
  at `e2772eea`. See [coating a workshop window](#coating-a-workshop-window)
  and `git log -1 -- demos/m3/M3CoatingWindow.jpg` for the evidence commit.
  Launch `D:/TCE-build-staging/0676a3da7a30463492995d3a7fe96066/Windows/TCE.exe`.
  Ten packaged checks passed. Logs in `recordings/m3-large-settlement/skin2-*`
  include builder600, the moving valleys, advance, fold, smoke and M3.
  The initial zoom 570 was rejected before launch. Use 600. The clip
  comes from `skin1-rise`, earlier wall stages from `jamb2-*`. Blender
  reimport verified all five infills and the roof surfaces. Four existing
  AsyncIoDelete warnings remain. Reused the unchanged DLL and web bundle
  for packaging. Kernel and Commons fmt, strict clippy and simcheck passed
  (1,456 kernel, three ignored, 31 Commons). Web build and 213 unit tests
  passed. No protocol, kernel, save or web source changes.
  The old 06:00 action targets workshop 76 from 9.997 m away in a hut.
  See the newer occupied snapshots above for current routing.
- **Earlier ridge package.** On `codex/unreal-m3-living-structures`
  at `183ff264`. See [thatching a workshop](#thatching-a-workshop) and
  `git log -1 -- demos/m3/M3FoldingRidge.jpg` for the capture commit.
  Launch `D:/TCE-build-staging/d2bea95595494082b4e82c2ab668cb69/Windows/TCE.exe`.
  Twelve packaged checks passed. See `recordings/m3-large-settlement/ridge3-*` and the matching
  `ridge0-*` baselines. Cook passed with four earlier AsyncIoDelete
  warnings. No changes to Rust, the web observer or save semantics.
  M3 stays open. The gable seams, featureless window reveals and
  repetitive pitched courses are still visible. Inspect the window
  envelopes and available wall materials before improving reveals.
  Then revisit grip changes and worn path edges. Test larger inhabited
  frame settlements when available.
- **Earlier turning package.** On `codex/unreal-m3-living-structures`
  at `6508cac3` after `37e41789` and `a02c30d6`. See
  [stepping into a turn](#stepping-into-a-turn) for replay commands
  and `git log -1 -- demos/m3/M3TurnAtHome.mp4` for the capture commit.
  Launch `D:/TCE-build-staging/3ce8b3f5f86247de97c59a958016c02c/Windows/TCE.exe`.
  All ten packaged checks passed. See `recordings/m3-large-settlement/turn4-*`.
  Four AsyncIoDelete warnings and the legacy IO warning remain.
  Kernel and web unchanged. M3 stays open. Next show more differences
  between residents' designs using actual parts and materials. Check
  load pickup and grip, knee clipping and worn path edges. Recheck
  in a larger occupied settlement.
- **Earlier grass package.** On `codex/unreal-m3-living-structures`
  at `19c1300d` after `c65f2281`. See [grass beside the village path](#grass-beside-the-village-path)
  and `git log -1 -- demos/m3/M3GrassLightAfter.jpg` for the capture commit.
  Launch `D:/TCE-build-staging/58482250e8304099a842a037905c1061/Windows/TCE.exe`.
  Nine packaged checks passed. Logs in `recordings/m3-large-settlement/slope1-*`
  and `slope2-*`, matched baselines in `slope0-*`. Keep staging and evidence
  on D. Four AsyncIoDelete warnings remain. No kernel or web changes.
  M3 stays open. Check planted feet as residents turn out of idle, soften
  trail edges within actual wear, and show distinctions in the residents'
  construction choices. Recheck a larger occupied settlement.
- **Earlier grain package.** On `codex/unreal-m3-living-structures`
  at `6ff1a6a1` after `49f43a91`. See [light on standing grain](#light-on-standing-grain)
  and `git log -1 -- demos/m3/M3StandLight.jpg` for the captures.
  Launch `D:/TCE-build-staging/ef206ace5e4b412c9c04d5d57d7a9d49/Windows/TCE.exe`.
  Keep staging and evidence on D. Nine packaged checks passed including
  a repeated image comparison, both live settlements and Smoke save/load.
  See `recordings/m3-large-settlement/soil10-*` and `soil11-*`.
  The unchanged kernel, commons, content and web trees retain their
  previous passing results. Four AsyncIoDelete warnings remain. The
  earlier Zen 507 warning cleared after archiving 14 November staging
  PDB files with checksums and original paths in
  `D:/TCE-build-staging/archived-symbols-20261221/index.csv`.
  M3 stays open. Look at the sparse ground around occupied homes,
  turn from idle and larger lived settlement activity.
- **Earlier slope package.** On `codex/unreal-m3-living-structures`
  at `cb87ba82` after `81a31b49`. See [grain on uneven ground](#grain-on-uneven-ground)
  and `git log -1 -- demos/m3/M3HarvestContour.jpg` for the capture commit.
  Launch `D:/TCE-build-staging/6318e41fb12145d08867074cc315625b/Windows/TCE.exe`.
  Use D for stages and evidence. The C launcher is older. Four existing
  AsyncIoDelete warnings remain. Eight checks passed including Smoke
  collision and save/load. Local logs in `recordings/m3-large-settlement`
  use `soil0-*` for the baseline, `soil4-*` for the export, build and
  frozen fields, and `soil5-*` for the remaining six checks. Reused
  passing checks on unchanged kernel, commons, content and web trees.
  M3 remains open. For the lighting investigation see `soil6-*`
  and `soil7-*`. The latter is an unadopted material experiment.
  Next compare exposed field soil and leaf lighting, ease the first
  turn out of idle and improve sparse ground around inhabited buildings.
  Keep the general design vocabulary and kernel decisions.
- **Earlier tunic package.** On `codex/unreal-m3-living-structures`
  at `1a3223bd` after `38e2c1e4`. See [making room at Willowstead](#making-room-at-willowstead)
  and `git log -1 -- demos/m3/M3TunicWalk.mp4` for the capture commit.
  Launch `D:/TCE-build-staging/6ac08d4dca0143e1b07104369a353016/Windows/TCE.exe`.
  Keep stages and evidence on D. The C launcher is older. Four
  pre-existing AsyncIoDelete warnings remain. The advancing 2103
  runs at 1x and 0.25x, 2117 delivery, 2368 wake-up, frozen
  household, two live settlements and Smoke save/load passed.
  See `recordings/m3-large-settlement/hem3-*` for final logs,
  `sleeve1-*` for the bounds regression and `hem2-live` for
  the first vertical limb mismatch. Reused the earlier successful
  checks on unchanged kernel, commons, web and content trees.
  M3 remains open. Check crop contact across two-metre patches
  and distant canopy detail at seed 7, then ease the first turn
  out of idle. Keep the kernel authoritative and prioritize Unreal.
- **Earlier shoulder package.** On `codex/unreal-m3-living-structures`
  at `73865e84` after `ac81364c`. See [turning at the door](#turning-at-the-door)
  and `git log -1 -- demos/m3/M3ShoulderTurn.mp4` for the capture commit.
  Launch `D:/TCE-build-staging/915547807ce949c6a11a58ad434d2526/Windows/TCE.exe`.
  The C launcher is older. Keep staging and evidence on D. The editor
  and game built with four existing cook cleanup warnings. Eight
  packaged checks passed, including five advancing entrance runs, a
  frozen home, the 10,024-person live view and Smoke save/load. See
  `recordings/m3-large-settlement/balance1-*` and `balance2-*`.
  Earlier passing kernel, commons and web checks still cover the
  unchanged trees. No simulation or save changes. M3 stays open.
  Next check swept hand and elbow separation at 2103, smooth the
  turn from idle and address knee clipping through tunics. Compare
  field edges and village density in the seed 7 finished settlement.
- **Earlier ground cover package.** On `codex/unreal-m3-living-structures`
  at `b985c5c1` after `ff6fa45b`. See [grass along worn paths](#grass-along-worn-paths)
  and `git log -1 -- demos/m3/M3WornTread.jpg` for the capture commit.
  Launch `D:/TCE-build-staging/ab4290ce760f4dfc9c427b692c2d98e9/Windows/TCE.exe`.
  The C launcher remains on the threshold build. Keep staging and
  evidence on D. C had about 3.3 GiB free. Editor and game built
  with four existing cook cleanup warnings. Twenty packaged runs
  passed, including live 528, 1,709 and 10,024-person saves, winter,
  limited and disabled ground cover, mask and verge controls, cache
  shifts, exact wild stocks, terrain restoration, Smoke save/load
  and the M3 fixture with exact restoration of 16 roof panels.
  The fixture uses placed designs. Local logs are under
  `recordings/m3-large-settlement/sward{4,5,6}-*`. Reused the same
  day's successful kernel, commons and web checks on unchanged trees.
  No protocol, kernel or save changes. M3 stays open. Next improve
  stiff shoulders and turns on nearby walks, investigate abrupt
  field edges and bare ground under the finished seed 7 roofs and
  test a larger settled population with intact roofs.
- **Earlier footsteps package.** On `codex/unreal-m3-living-structures` at
  `2cd16862` after `b6e7d6eb`. See [footsteps at Willowstead](#footsteps-at-willowstead)
  and `git log -1 -- demos/m3/M3Footfalls.mp4` for the capture commit.
  Launch `D:/TCE-build-staging/6453e0d62c8e4b86bbd0da0a3af72cca/Windows/TCE.exe`.
  Press **9** for 0.1x. The C launcher still uses the older threshold
  build. Keep staging and evidence on D with about 3 GB free on C.
  The editor and Windows game built with four existing cook cleanup
  warnings. Fourteen packaged runs passed including six live entrances,
  two advancing large runs, both paused settlements, Village load checks,
  Smoke save/load, Night and the placed M3 fixture with exact 16-panel
  restoration. See local `recordings/m3-large-settlement/stride4-*`,
  `stride5-*` and `stride6-*`. Reused the same day's passing kernel,
  commons and web checks on unchanged trees. No kernel, protocol, save
  or asset changes. M3 remains open. Next investigate repeated grass
  bands and bare ground around worked plots, improve stiff turns and
  shoulders, and compare memory and timing in a denser finished settlement.
- **Earlier eave package.** On the same branch at
  `2e3e7c00` after `a1040c13`. See [ducking under thatch](#ducking-under-thatch)
  and `git log -1 -- demos/m3/M3LowEave.mp4` for the evidence commit.
  Launch `D:/TCE-build-staging/3bcd61e139b14422aeff0a3916ccc801/Windows/TCE.exe`.
  The normal C launcher still uses the older threshold build. About
  2.3 GB free on C. Keep using the stage-only build command below and
  evidence directories on D. Four existing cook cleanup warnings remain.
  Local logs in `recordings/m3-large-settlement/eave4-*` and `eave5-*`.
  Ten packaged checks passed. Four live entrance runs, advancing
  10,024, both paused settlements, Smoke save/load, Night and the
  placed M3 fixture with exact 16-panel repair. Reused the same day's
  kernel, commons and web checks for unchanged trees. No changes to
  simulation state, saves, protocol, content or assets.
  M3 remains open. Next address the stiff gait and foot sliding,
  seated transitions and floor handoffs. Improve repetitive grass
  margins and profile a denser settlement with completed roofs.
- **Earlier crossing package.** On the same branch at
  `53d9a0ea` after `616a8703`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3DoorPassing.mp4`. See [passing at the door](#passing-at-the-door).
  Launch `D:/TCE-build-staging/f751d9c692d24aca933d6726b2c16295/Windows/TCE.exe`.
  The normal launcher on C still runs the earlier threshold build.
  About 2.2 GB free on C. Use the stage-only build command below and
  keep test evidence on D. Four existing cook cleanup warnings remain.
  Logs in `recordings/m3-large-settlement/door2-*` and `door3-*`.
  Ten packaged checks passed including the four live entrance views,
  advancing 10,024, both frozen saves (60/60 and 2,693/2,693 routes),
  Smoke save/load, Night and exact M3 roof repair on the placed fixture.
  Reused the same day's kernel, commons and web checks for those unchanged
  trees. No simulation, protocol, save, asset or content changes.
  M3 remains open. Check head clearance under low eaves, abrupt turns,
  foot sliding, seated waking and floor handoffs. Revisit repetitive
  grass margins and test a denser settlement with completed roofs.
- **Earlier waking package.** On the same branch at
  `542d09f3` after `c58a08b8`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3WakingUp.mp4`. See [waking up in place](#waking-up-in-place).
  The tested executable is
  `D:/TCE-build-staging/75cb4133f9454535a9d4b75ca9ff86a9/Windows/TCE.exe`.
  The normal launcher and its saved worlds on C still use the previous
  package. About 2.34 GB remains on C. From C:/TCE with matching DLL and web
  output, use `$stage = "D:/TCE-build-staging/" + [guid]::NewGuid().ToString("N")`
  then `./tools/build-unreal.ps1 -Package -SkipKernel -StageOnly -StageDirectory $stage`
  for the next build. Reuse the test arguments above with the new stage.
  Four existing cook cleanup warnings remain. Local `wake3-*` and `wake4-*`
  logs under `recordings/m3-large-settlement` cover nine packaged checks
  including Smoke save/load, Night, both settlements and exact M3 fixture
  repair. No kernel, web, schema, content or commons changes. M3 stays open.
  Next trace departures and crowd overlap across route revisions, check the
  seated transition, address repetitive grass margins and test a denser
  settlement with completed roofs.
- **Earlier threshold package.** On the same branch at
  `c81e8bc4` after `f251692e`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3MorningHousehold.mp4`. See
  [the threshold replay](#morning-at-the-threshold). In C:/TCE, local
  `recordings/m3-large-settlement/group2-*` and `group3-*` cover
  the packaged UE 5.8 build and thirteen checks including Night, Smoke
  save/load and the M3 repair fixture. The latter uses placed designs.
  No kernel, schema, web, content or commons change. Use the build
  command below with matching DLL and web output. Check C space first
  (about 3 GB free). Temporary staging is on D. Four existing cook
  cleanup warnings remain. M3 stays open. Next inspect transitions from
  sleep into travel and bunching at entrances across replans. Keep the
  kernel authoritative. Revisit regular grass margins and test a larger
  settlement with completed roofs.
- **Earlier walking routes package.** On the same branch at
  `8d3d4ecb` after `9ca2eb34`. Locate this checkpoint with
  `git log -1 -- demos/m3/M3MorningRoutes.mp4`. Start in C:/TCE.
  [Large replay and timings](#loading-thousands-of-walking-routes)
  and local `recordings/m3-large-settlement/trip1-*`, `trip2-*`,
  `trip3-*` cover thirteen packaged checks including both settlements,
  live and frozen coverage, terrain edit and camera restoration,
  headed grain, Smoke save/load and exact M3 repair. Earlier
  `yard1-*` to `yard4-*` cover worked soil and margins. The older crowd
  test missed the query error caught in the image. No simulation, schema,
  save format, web or commons changes since the prior checks below.
  Use the matching DLL and web build with
  `./tools/build-unreal.ps1 -Package -SkipKernel -StageDirectory ("D:/TCE-build-staging/" + [guid]::NewGuid().ToString("N"))`.
  Four existing Saved/Cooked/_Del warnings persist. Check C drive space
  first (about 3.5 GB remaining). Only byte-identical large files in
  generated staging folders were removed after SHA-256 comparison with
  retained packages. The latest temporary stage is on D.
  M3 remains open. Next measure close crowd movement through multiple
  replans, address bunching and transitions between working positions,
  soften regular green margins and test a larger settlement with finished
  roofs. Keep the kernel authoritative and preserve concurrent changes.
- **Earlier plot margins build.** On `codex/unreal-m3-living-structures` at
  `6ed9cf3e` after `ffccfae4`. See [grass between worked plots](#grass-between-worked-plots)
  and `git log -1 -- demos/m3/M3WillowsteadMargins.png`. M3 remains open.
  Next address the trip query failure in the 10,024-person save.
- **Earlier worked soil build.** On `codex/unreal-m3-living-structures` at
  `19a0c572` after `6ebeea9e`. See [worked ground and foot traffic](#worked-ground-and-foot-traffic)
  and `git log -1 -- demos/m3/M3WillowsteadSoil.png`. Build from C:/TCE
  with `./tools/build-unreal.ps1 -Package -SkipKernel` for matching DLL
  and web sources. M3 remains open. Check exposed plot margins next.
- **Previous curved eave build.** On `codex/unreal-m3-living-structures` at
  `4f270aac` after `27dbd38d`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3RoundStroke.mp4`. From C:/TCE use
  `./tools/build-unreal.ps1 -Package -SkipKernel` with matching DLL
  and web build. See [the curved eave replay](#working-around-a-curved-eave)
  and local `recordings/m3-large-settlement/curve3-*` and `curve4-*`.
  Ten packaged checks and four follow-ups passed. These include three
  round sites, a live workshop, two residents off the boards, frozen
  Willowstead, M3 restoration, Smoke save/load and the day-30 crowd.
  The latter had 10,024 residents, 1,899 buildings and zero platforms,
  with 7.793/10.610 ms frame mean/p99, GPU 6.512/6.788 ms and 3,085 MiB.
  It does not test dense finished towns. Kernel and commons fmt and
  Clippy, 31 commons tests, web build and 213 web tests passed again.
  The earlier kernel suite (1,456 passed, three ignored), ten smoke
  worlds and browser checks (30 passed, 15 skipped) cover unchanged
  sources. No Rust, content, web or save change. Four existing
  Saved/Cooked/_Del warnings persist. Check free space before another
  package (about 4 GB left after removing verified duplicate staging
  binaries and paks only). M3 stays open. Next inspect the way a
  worker changes position when a sector advances, address the diverted
  board case and check kernel habitat, footfall and clearance data for
  the bare yards. The existing child rig cannot use the adult stance.
- **Earlier platform placement.** On `codex/unreal-m3-living-structures` at
  `08d2633b` after `27719f2f`. Find the evidence commit with
  `git log -1 -- demos/m3/M3RoundBoards.png`. From C:/TCE use
  `./tools/build-unreal.ps1 -Package -SkipKernel` with matching DLL
  and web build. See [the round-house checks](#following-the-thatch-around-the-eave)
  and local `recordings/m3-large-settlement/lip1-*`. The ten main
  packaged checks passed, including frozen and live Willowstead, M3
  terrain and repair, both village modes, natural upkeep, Smoke save/load,
  day 30 with 10,024 people and the live workshop stroke. Six further
  camera angles and both later saves passed. Four old Saved/Cooked/_Del warnings persist.
  Check disk space before packaging (about 6 GB left after removing
  only hash-verified duplicates from local build staging). M3 stays open.
  Next verify round-roof contact with an actual assigned builder, allow
  for low eaves, and address camera obstruction and bare ground between
  houses. Check the kernel's existing habitat and traffic state first.
- **Earth and gables.** On `codex/unreal-m3-living-structures` at
  `6f40ec49` after `09a2476a`. Find the evidence commit with
  `git log -1 -- demos/m3/M3DaubWork.png`. From C:/TCE run
  `./tools/build-unreal.ps1 -Package -SkipKernel` with matching DLL
  and web build. See [Closing a workshop wall](#closing-a-workshop-wall)
  and local `recordings/m3-large-settlement/loam2-*`. Blender and all
  16 packaged runs passed, including three wall stages, active work,
  both ends, the round house, live and paused village, two natural
  upkeep views, winter, M3, Smoke, 10,024 live and the workshop stroke.
  Kernel, commons, content and web still match `d84b125d`. The existing
  suite logs were reviewed without rerunning those suites. The four
  Saved/Cooked/_Del cleanup warnings persist. See subsequent staging checks.
- **Round roof finish.** On `codex/unreal-m3-living-structures` at
  `0efec215` after `1e4b9d55`. Find the evidence commit with
  `git log -1 -- demos/m3/M3OpenThatch.png`. From C:/TCE use
  `./tools/build-unreal.ps1 -Package -SkipKernel` with a matching DLL.
  See [Where the rafters meet](#where-the-rafters-meet) and local
  `recordings/m3-large-settlement/apex3-*`. Blender and all 11 packaged
  checks passed. They cover partial roofing, live and frozen village,
  three Upkeep views, winter, M3, Smoke save/load and collision,
  day 30 with 10,024 residents, and the live workshop stroke. The
  10,024-person run used 3,082 MiB resident and had no completed roofs.
  Kernel, content, commons and web match `d84b125d`. Prior logs were
  checked without rerunning those suites. Four existing cook cleanup
  warnings remain in Saved/Cooked/_Del. Check C drive space first
  (about 5 GB left). Only hash-matched staging duplicates were removed.
  See the subsequent earthen wall checks above. Inspect the bare space
  between homes without adding unearned components for variety.
- **Builder gestures.** On `codex/unreal-m3-living-structures` at
  `db3a5225` after `7a1041d5`. Find the evidence commit with
  `git log -1 -- demos/m3/M3BuilderStroke.png`. From C:/TCE run
  `./tools/build-unreal.ps1 -Package -SkipKernel` with a matching DLL.
  See [Two hands at the eave](#two-hands-at-the-eave) and local
  `recordings/m3-large-settlement/hand5-*`. Blender reimport and all
  13 packaged checks passed. These include two live and two paused
  slope checks, the live control, distinct posts at sites 60 and 71,
  field margins, wall cutaway, M3 exact restoration, Smoke collision
  and save/load, 1,709 residents across three LOD steps with 1,454 of
  1,454 load records, and the 10,024-person replay. Kernel, commons,
  content and web are unchanged from `d84b125d`. Their prior gates
  were not rerun. Check C drive space first (about 4 GB left).
  Only hash-matched staging duplicates were removed. Four old
  Saved/Cooked/_Del warnings persist. M3 stays open. Next measure
  saved versus drawn roof dimensions in seed 7 day 1195 and inspect
  hand occlusion and crew movements. No individual tool is implied
  by the current builder action.
- **Reed shading.** On `codex/unreal-m3-living-structures` at
  `367ef28d` after `77cd5b84`. Find the evidence commit with
  `git log -1 -- demos/m3/M3ReedSnow.png`. From C:/TCE run
  `./tools/build-unreal.ps1 -Package -SkipKernel` with a matching DLL.
  See [Straw and snow](#straw-and-snow-on-round-roofs) and local
  `recordings/m3-large-settlement/reed2-*`. Smoke (collision and
  save/load), M3, both winter cameras, summer, Upkeep during and
  resumed, and live large settlement passed. The Blender control with
  the old FBX failed the new angle check as expected. Rust, content
  packs, commons and web are unchanged and their gates were not rerun.
  Check free space before packaging (about 4 GB left on C). Only
  hash-matched staging duplicates were removed. Four pre-existing
  cook cleanup warnings under Saved/Cooked/_Del remain. M3 stays open.
  Next inspect hand and tool motion at work and trace the repeated
  roof proportions to household design inputs. Avoid random variants.
- **Worked margins.** On `codex/unreal-m3-living-structures` at
  `f3e6a711` after `4f980965`. Find the evidence commit with
  `git log -1 -- demos/m3/M3WorkshopGround.png`. From C:/TCE use
  `./tools/build-unreal.ps1 -Package -SkipKernel` with a matching DLL.
  See [Grass at the edge of worked land](#grass-at-the-edge-of-worked-land)
  and local logs `recordings/m3-large-settlement/verge{0,1,2}-*`.
  The indexed package passed both workshop views, zero budget, seed-7
  settlement, terrain edit and restore, Smoke, both field flights and
  Winter (1,794 ferns among 3,271 roots). The earlier margin build
  also passed live workshop and disabled mask checks. The indexed
  10,024-person live replay averaged 7.650 ms with 10.610 ms p99 at 1440p.
  No changes to Rust, web, content packs or commons. Prior gates for those
  sources were not rerun. Removed large duplicate staging files only after
  comparing SHA-256 hashes with retained packages. Check C drive space.
  M3 remains open. Next inspect the regular thatch rings in
  `verge2-winter` and `verge2-farms`. Preserve wedge joins, wear, snow
  and the kernel roof pitch. Tool motion and dense settlements remain open.
- **Working stance.** On `codex/unreal-m3-living-structures` at
  `94c1f5f1` after `9e83756a`. Locate the evidence commit with
  `git log -1 -- demos/m3/M3EaveBuilder.png`. From C:/TCE run
  `./tools/build-unreal.ps1 -Package -SkipKernel` with a matching DLL,
  then [Working at the eave](#working-at-the-eave). Local evidence under
  `recordings/m3-large-settlement/workroof5-*` and pre-camera `workroof4-*`.
  The live seed-2 day-30 replay at 1440p advanced 22 minutes with 10,024
  people, 1,899 buildings and 12,148 instances in 20 building pools.
  Across 1,313 frames, mean/p99 were 7.623/10.225 ms. Game thread averaged
  6.279 ms and GPU 6.441 ms. Resident memory was 3,059 MiB. Early sites
  dominate. No city-scale claim. No changes to kernel, content, commons
  or web since the `reach1` validation. Those suites were not rerun.
  M3 stays open. Next examine abrupt ground-cover edges in the workshop
  views, repetitive round roofs, and hand and tool motion. Check C drive
  space before packaging. Removed large staging duplicates only after
  matching hashes against retained packages.
- **Earlier roofing package.** On `codex/unreal-m3-living-structures` at
  `0983ee42` after bank evidence `f3f1829a`. Locate this checkpoint with
  `git log -1 -- demos/m3/M3WorkshopRoofReverse.png`. Rebuild via
  `./tools/build-unreal.ps1 -Package -SkipKernel` with a matching DLL.
  See [Covering a workshop](#covering-a-workshop). Local logs under
  `recordings/m3-large-settlement/roofbay2*` and `roofbay-life/`.
  Final 10,024-person replay at 1440p measured 7.672/11.377 ms mean/p99,
  6.450 ms GPU mean, 3,045 MiB resident and 12,148 instances in 20
  building pools. Early settlement only. No kernel, schema or save changes.
  M3 remains open. Next align builders with actual work locations where
  the kernel supports them, inspect the repetitive round roof silhouettes
  and improve field margins. Check disk space before packaging. Large
  temporary staging duplicates from the bank runs were removed only after
  comparing hashes against retained packages.
- **River margins.** On `codex/unreal-m3-living-structures` at
  `8ba44002` after `9a54580f`. See [Riverbank detail](#riverbank-detail)
  and `recordings/m3-large-settlement/bank{1,2,3}-*`. Use the bank3
  live result after correcting the one-point reach. M3 remains open.
- **Water surface.** On `codex/unreal-m3-living-structures` at
  `d9162f7f` after camera evidence `94eb696b`. Locate the evidence
  commit with `git log -1 -- demos/m3/M3Current.png`. See
  [Wind on the river](#wind-on-the-river) and local
  `recordings/m3-large-settlement/wave1-*` logs. No kernel or save
  changes. The later river margin check addresses the wide exposed bed.
- **Ground cover and framing.** On `codex/unreal-m3-living-structures`,
  see `422bc1a8`, `4168cc63` and camera implementation `42af48e8`.
  [Ground cover](#between-the-houses) and [camera checks](#looking-inland)
  are backed by local `recordings/m3-large-settlement/cover*` and
  `edge*` logs. Spike, Smoke and M3 passed. M3 remains open.
  Rebuild with `./tools/build-unreal.ps1 -Package -SkipKernel` only
  if the kernel DLL still matches.
- **Live crowd performance.** On `codex/unreal-m3-living-structures`
  at implementation `4fc78b0e`. Find the checkpoint commit with
  `git log -1 -- demos/m3/README.md`. See [the profile](#moving-crowds-and-distance-fields)
  and local `recordings/m3-large-settlement/profile2-*` and `profile3-*`.
  Rebuild with `./tools/build-unreal.ps1 -Package -SkipKernel` only if
  the kernel is unchanged. Run the two [sunrise commands](#at-sunrise)
  above. Final package passed the 10,024-person frozen and live replays,
  builder cutaway, Village LOD and load checks, Smoke, M3 restoration
  and the older live 528-person village. Wire 1.117, save 219, generator 4
  and content 200 are unchanged. M3 remains open. Next inspect the
  nearly featureless ground and field edges between the seed 7 houses,
  then the black map edge, low entrance clearance and pose transitions.
  Keep landscape detail grounded in the existing plant and land-use records.

- **Dawn and household spacing.** On `codex/unreal-m3-living-structures`,
  implementation `2f9f1d75` and `a5a326ec`. Locate the record with
  `git log -1 -- demos/m3/M3Sunrise.png`. See [At sunrise](#at-sunrise)
  and local logs `sky1-*`, `places2-*`, `places3-*`. The packaged
  lifecycle, M3 assembly and exact restoration, builder cutaway,
  three terrain LOD changes, 1,454 nearby load replies, home 65
  and the two large runs passed. The Rust, commons and web trees
  match the last tested versions. No save or wire changes. M3 is open.

- **Entrance and ground fit.** On `codex/unreal-m3-living-structures`,
  implementation `1c1212c8`. Locate the checkpoint with
  `git log -1 -- demos/m3/M3Entrance.png`. See [At the door](#at-the-door)
  and local `recordings/m3-large-settlement/entry3-*`. Build with
  `./tools/build-unreal.ps1 -Package -SkipKernel` only while the kernel
  is unchanged. Wire 1.117, save 219, generator 4 and content 200 unchanged.
  Reused the same tested kernel, commons and web tree as the previous
  checkpoint. Win64 packaging, Smoke, M3 (16 panels restored exactly,
  ten roof seams, terrain edit), shared crew, both cutaways, empty
  selection, 1,709-person LOD and load checks, both grading probes,
  entrance replays and 10,024-person runs passed. No manual keypress
  test. M3 remains open. Next compare entrance options for new work
  buildings against the household's needs and paid frame design.
  Check low-clearance movement, remaining overlap at home centres,
  repeated faces, leg motion and changes in worker stance. Verify
  partial grades and overlapping slopes before claiming full terrain fit.

- **Shared construction.** On `codex/unreal-m3-living-structures`,
  browser clock check `21d0b530`, kernel and wire `d84b125d`, Unreal
  and original resident parts `f33e3185`. Locate this record with
  `git log -1 -- demos/m3/M3Crew.png`. See [Sharing a frame](#sharing-a-frame).
  Wire 1.117, save 219, generator 4, content 200. No changes to
  decisions, work rates or saves. Kernel fmt, Clippy, 1,456 tests
  (three ignored), schema freshness, DLL header, content, short smoke,
  commons checks and 31 tests passed. Web build, type checking and
  213 tests passed. Two Chrome tests raced Run after Max. After waiting
  for the accelerated clock, both passed three times each and all 30
  enabled browser tests passed (15 optional demos skipped).
  Packaged Smoke, M3 damage, restoration and terrain edits, both roof
  cutaways, empty selection, 1,709-person LOD and 1,454 load reports
  passed along with the crew and scale runs. No new proprietary assets.
  M3 remains open. Next inspect doorway and eave clearance at workshop
  74. Workers can jump when an assignment changes. Address continuity
  without inventing trips, then improve repeated faces, rigid legs,
  ground cover and roof variation. Profile a larger finished settlement.

- **Temporary work platforms.** Previous implementation `e056f02e`
  on `codex/unreal-m3-living-structures`. Run `git log -1 -- demos/m3/M3BuilderAtWork.png`
  for this checkpoint. See [At the workshop](#at-the-workshop) and
  `recordings/m3-large-settlement/site10-*`. To compare stages use
  `-Scenario Actions -FreezeSnapshot -FocusX 604.27 -FocusY 2166.15 -Zoom 780 -Yaw 196 -Require1440p -ValidateBuildingBatches -RequireCrowdReuse`
  with each metadata file's save from `site7-builder` (day10, wall-work,
  roof-underway, day90). The package passed all four, rectangular and
  hut cutaways, live follow, empty selection, Smoke, M3, terrain detail
  changes and load checks. The 10,024-person replay averaged 16.251 ms
  live (28.899 p99, game thread 6.549, GPU 7.004, 2,937 MiB) and
  6.914 ms paused (9.431 p99). Neither view had a finished roof.
  [Sharing a frame](#sharing-a-frame) follows up on overlapping people
  at shared sites and checks hand placement. The earlier figures look
  like mannequins, surfaces repeat and the fields and hills lack the
  depth of the concept images. Check the low eave and door access at
  workshop 74 from ground level and profile dense finished roofs.

- **Work location and crowd.** Branch `codex/unreal-m3-living-structures`.
  Watch testimony `a3f9346e`, construction `39b79673`, Unreal `c332b7d8`.
  See [At the workshop](#at-the-workshop) for the controlled replay and
  commands. Evidence in `recordings/m3-large-settlement/site7-*` (kernel),
  `site8-*` and `site9-*` (packaged comparisons). Kernel fmt, clippy,
  1,456 tests with three ignored, content validation, ten smoke worlds
  over ten years, commons fmt, clippy and 31 tests, web build and 213
  tests passed. Five targeted Playwright checks passed with installed
  Chrome and the simcheck host. The bundled headless browser was absent.
  Packaged Smoke loaded its save. M3 restored 16 roof
  panels exactly. Empty, occupied, cutaway, camera flight and live
  construction checks passed. No save or wire changes.

- **Watch builder.** Branch `codex/unreal-m3-living-structures`, vegetation
  `6a8d5f30`. Find the follow camera via `git log -1 -- demos/m3/M3BuilderInside.png`.
  Run `tools/build-unreal.ps1 -Package` then
  `tools/test-unreal.ps1 -Scenario Actions -Snapshot C:/TCE/recordings/m3-large-settlement/wattle-7/g0000000001-manual.tcesave -FreezeSnapshot -FocusX 604.27 -FocusY 2166.15 -Yaw 235 -Require1440p -WatchBuilder Active -ValidateCutaway -RequireInteriorFloor -ExpectedAction building -ValidateBuildingBatches`.
  See `recordings/m3-large-settlement/inside-*.log`. Packaged Smoke and M3
  passed again, including 16 restored panels. This older save records a
  resident at the hut while working on another structure.
  Do not infer a workplace or relocate a person from the action label.

- **Thatching stands.** Locate with `git log -1 -- demos/m3/M3BankStock.png`.
  Use `tools/test-unreal.ps1 -Scenario Village -FreezeSnapshot -ValidateFoliage -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-1600-day545-noon/g0000000001-manual.tcesave -FocusX 1088 -FocusY 4672 -Zoom 850 -ExpectedWildStocks 2145.406,1340.879,3439.280 -Require1440p`.
  Logs are `reedbank-*.log` under `recordings/m3-large-settlement`.
  The ten-year kernel smoke passed all ten worlds. The packaged M3
  diagnostic restored 16 roof panels exactly and the 40.102 cm terrain edit
  returned to zero. Smoke verified collision and save/load. Kernel and commons
  fmt, strict clippy and simcheck passed (1,455 with three ignored and 31).
  The web build and 213 unit tests passed. M3 remains open.

- **Wall work.** On `codex/unreal-m3-living-structures`, owner direction
  `4ac30cca`, wall assembly `6ff23e7c`.
  Rebuild with `tools/build-unreal.ps1 -Package`. See the commands above
  and `recordings/m3-large-settlement/rods-*.log`. Next trace actual worker
  locations and tasks at active sites before refining poses. Do not move a
  person to a wall based on the world action count.

- **Worked ground.** Branch `codex/unreal-m3-living-structures`. Gathering
  `0732ca02`, roofs `7a14edc4`, current field revision via
  `git log -1 -- demos/m3/M3MarginHarvest.png`. Rebuild with
  `tools/build-unreal.ps1 -Package`. Under `recordings/m3-large-settlement`
  see `margins-*.log`. Repeat the August stubble command above with
  `-Zoom 1850 -Require1440p`, or run
  `tools/test-unreal.ps1 -Scenario Crops -CropDays 140 -ExpectedCropStage headed -Zoom 900 -ValidateFoliage -Require1440p`.
  Use the day 455 Village command below at focus 556,4476 with
  `-ValidateBuildingBatches`. Win64 Smoke passed. Kernel and commons
  fmt and strict clippy passed, simcheck 1,455 and 31 passed respectively,
  three kernel tests ignored. Web build and 213 unit tests passed.
  M3 stays open. Check household destination knowledge, paid loft work,
  varied planting density and the cost of clustered roofs before M6.

- **Reed courses.** Locate via `git log -1 -- demos/m3/M3ThatchWork.png`.
  Repeat the House 70 Upkeep commands below. See `woven-*.log` under
  `recordings/m3-large-settlement` for the Win64 package, both captures,
  M3 damage and terrain, and Smoke. The roof is still highly regular
  compared with the concept. Test clustered finished housing next.

- **Reed gathering.** Branch `codex/unreal-m3-living-structures`, base
  `19fa129d`. Locate via `git log -1 -- kernel/crates/civ-sim/examples/bench_village.rs`.
  From `kernel/` run `cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --architecture --days 5 --window 1 --load ../recordings/m3-large-settlement/seed2-1600-day455/g0000000001-manual.tcesave --digest`.
  Compare `recordings/m3-large-settlement/trips-{base,stock}.log`.
  Follow-up measurement in `knowledge-{base,routes}.log` matched all
  64 final digests. For 1,046 recorded choices by 339 households in
  minutes 743400–744840, the cutters knew centre 2180 and had enough
  daylight. Walking there averaged 2.88 minutes against 10.27 to 1985,
  but expected returns were 1.00 versus 1.36 kg/h. This narrower sample
  counts decisions separately from completed cuts. The temporary
  instrumentation was removed. No gathering incentives changed.

- **Post growth and household repair.** Branch `codex/unreal-m3-living-structures`,
  base `1e35a607`. Locate this revision with `git log -1 -- demos/m3/M3GrowingFrames.png`.
  Win64 editor, game, cook, Smoke, M3 damage/terrain and resumed Rebuild and
  Upkeep passed. See `recordings/m3-large-settlement/order-*.log`.
  Build with `tools/build-unreal.ps1 -Package`, then use the daylight command
  below with `-RequireTerrainReuse -RequirePostGrowth -ValidateCrowdContact -ValidateFoliage`.
  Reproduce the roof with `tools/test-unreal.ps1 -Scenario Upkeep -UpkeepEvidence C:/TCE/recordings/m3-natural-upkeep/seed7-v3 -RepairPhase during -Zoom 1150 -Yaw 160 -Require1440p -ValidateBuildingBatches`
  and repeat with `-RepairPhase resumed`. Next trace thatch stocks, gathering
  trips and installation on day 455. Test paid loft work and improve thatch
  edges and field transitions. M3 remains open. Keep M6 visuals downstream.

- **Terrain and field reuse.** Branch `codex/unreal-m3-living-structures`,
  base `4fdb1853`. Locate via `git log -1 -- unreal/Source/TCE/ObserverEnvironment.cpp`.
  Rebuild with `tools/build-unreal.ps1 -Package`. Use the daylight command below
  with `-RequireTerrainReuse` or `-FullFieldRefresh` for the control. See
  `recordings/m3-large-settlement/raster-*.log` and `cache-control.log`.
  Win64 M3 raised ground 40.102 cm and restored the building. The camera return
  recovered 38,150 m², trails passed and the partial harvest retained 650 headed
  and 650 cut patches. Smoke passed. The live log shows two new parts shifting
  over 11,000 transforms. Tackle that before interpreting city performance.

- **Daylight clock.** Base `9670017c`, branch `codex/unreal-m3-living-structures`.
  Locate with `git log -1 -- demos/m3/M3TenThousandDaylight.png`. DLL and header,
  Win64 editor/game, cook, package and Smoke passed. The 1,705-person occupied
  view and frozen camera return also passed on the new package. Run
  `tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-10000-day30/g0000000001-manual.tcesave -Zoom 18000 -Require1440p -TimeoutSeconds 600`.
  Add `-ValidateBuildingBatches -ValidateCrowdContact -ValidateFoliage` for
  readback. See `clock-ten-thousand.log` and `clock-quiet.log` alongside
  the input directory. The corrected comparison warrants investigating
  repeated foliage and building updates. Full M3 and later visuals remain open.

- **Household building sessions.** Branch `codex/unreal-m3-living-structures`,
  base `027778bc`. Find the diagnostic with
  `git log -1 -- kernel/crates/civ-sim/examples/bench_village.rs`. From kernel use
  `cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --architecture --days 5 --window 1 --load ../recordings/m3-large-settlement/seed2-1600-day455/g0000000001-manual.tcesave --digest`.
  All 64 section digests matched the prior five-day control. Compare
  `roof-supply-027778bc.log` with `roof-session-verified.log` in the local
  large-settlement recordings folder. The seven `session-verified-*.log`
  checks used `--days 0` to inspect other snapshots. Read the table above.
  The new homes test checks axes, empty stores, a partial bundle, a
  full session and the last minutes of a roof. All 32 homes tests passed,
  as did workspace fmt, strict clippy and simcheck (1,454 passed, three
  ignored). No thresholds changed.

- **Camera return and occupied homes.** On `codex/unreal-m3-living-structures`
  after `6e189853`, find the latest test with
  `git log -1 -- demos/m3/M3OccupiedFrames.png`. Repeat the running village
  command below with `-FreezeSnapshot -ValidateCrowdLod -ExpectedFieldArea 38150`.
  Two 1,800 m camera jumps and a return gave 9,475 → 0 → 1,184 → 9,475
  patches. Stage totals, surface area, triangle count, cover vertex count
  and moisture range agreed on return. A second run used the winter snapshot
  at 448, 4672 m with zoom 1600 and 31,699 m² of fallow land. Both passed.
  A missing final rebuild, stale leaf count and altered water minimum each
  failed in separate copies of the log. Trail cache comparisons on day 545
  found zero differences on all three overlapping regions. For the live home
  view use `-FocusX 788.08 -FocusY 4675.45 -Zoom 1400 -ValidateCrowdContact`
  in place of the field focus. Local evidence in `recordings/m3-large-settlement`
  includes `return-leafy.log`, `return-fallow-ok.log`, `hi-centre.log` and
  `hi-trails.log`. Next distinguish material scarcity, collection, hauling
  and time spent installing roofs in the day 455 settlement.

- **Cereal fields.** Branch `codex/unreal-m3-living-structures`, base
  `717b0f49`. Find the capture commit with `git log -1 -- demos/m3/M3LivingCereals.png`.
  Kernel fmt, strict clippy, workspace simcheck (1,453 passed, three ignored),
  commons fmt/clippy and 31 tests, web build and 213 tests passed. Blender
  reimport, Win64 cook, spring, leafy, headed, harvest, winter and lifecycle
  checks passed. The latest kernel header check and DLL build passed. The
  packaged and editor DLLs match the build including the loft assessment.
  Rebuild from C:/TCE with `tools/build-unreal.ps1 -Package`. For live crops use
  `tools/test-unreal.ps1 -Scenario Crops -CropDays 140 -ExpectedCropStage headed -Zoom 900 -ValidateFoliage -Require1440p`.
  For the running village use
  `tools/test-unreal.ps1 -Scenario Village -Snapshot C:/TCE/recordings/m3-large-settlement/seed2-1600-day455/g0000000001-manual.tcesave -FocusX 556 -FocusY 4476 -Zoom 1400 -ValidateFoliage -Require1440p`.
  See local `recordings/m3-large-settlement/{loft,cover,hi}-*.log`. The launcher
  now checks actual pixels on request and compares village time against its target.
  The desktop clamped some earlier captures to 1600×1000. Compare timings only
  at verified sizes. Next test movement across field edges and an occupied
  settlement centre. M3 still needs paid, persistent alterations, natural
  adoption and a closer look at roof material supply. M6 remains downstream.

- **Storage loft quotations.** Base `44df4ae4` on `codex/unreal-m3-living-structures`.
  Locate this change with `git log -1 -- kernel/crates/civ-agents/src/population/loft.rs`.
  From `kernel`, run
  `cargo run --locked --profile simcheck -p civ-sim --example bench_village -- --load ../recordings/m3-bay-surfaces/verified/day90/g0000000001-manual.tcesave --days 1 --architecture --digest`.
  Repeat for `roof-underway`. All 52 section digests in each run agreed with
  controls without `--architecture`. In the earlier world only the finished
  workshop offered a bay. At day 90 each completed shop could add 2,250 kg for
  54 work hours, 109.47 including hauling. The full-store strength ratio was
  3.073 at the start. No extra goods would be sheltered, so both options failed
  the economic screen. These are alternative proposals for the same household.
  The controlled longhouse test checks grain overflow, knowledge, a shared timber
  pile, weakened posts, no free capacity and the same assessment after reload.
  Quotes retain the original design version. The structural estimate covers a
  full store under normal loads and excludes masonry, storms and snow.
  A separate one-day check from seed 2 day 455 found 379 unfinished huts and no
  eligible frames. Residents gathered 343.58 kg of thatch and installed none that
  day. The roof shortage was still 386,194 kg. Keep this supply issue distinct
  from the controlled workshop test. Logs are under `recordings/m3-large-settlement/loft-*`.

- **Resident inspector.** Branch `codex/unreal-m3-living-structures`, base
  `e5b7ba6d`. Find this change with `git log -1 -- demos/m3/M3WorkshopInspector.png`.
  Rebuild with `tools/build-kernel-dll.ps1 -TargetDir C:/TCE/unreal/Intermediate/Kernel`
  and refresh the packaged Win64 DLL. No Unreal source change or recook this run.
  From the project root run
  `tools/test-unreal.ps1 -Scenario Actions -Snapshot recordings/m3-bay-surfaces/verified/roof-underway/g0000000001-manual.tcesave -FocusX 610 -FocusY 2170 -Zoom 3200 -ExpectedAction building -ValidateBuildingBatches -ValidateFoliage`
  and `tools/test-unreal.ps1 -Scenario Smoke`. Both passed, including three
  people building in the 40-person scene and a separate save/load and collision
  check with 32 people. Evidence under `recordings/m2-checks` in
  `025eba53711d448e9c506f57fbe552e6` and `0e8942cd129c4df4a797b4d876defcb4`.
  At 1600×1000 (corrected from PNG) mean/p99 frame time was 5.653/7.277 ms and GPU mean 4.972 ms
  over 1,770 samples with tests running concurrently. M3 remains open.

- **Resumed by owner.** Branch `codex/unreal-m3-living-structures`, base `aa20c75a`.
  Find the bay surfaces commit with `git log -1 -- demos/m3/M3RoofBaysWork.png`.
  The November package, tests and captures above remain the baseline. All ten
  ten-year smoke worlds passed. On resumption both frozen Actions runs passed
  with building batches, contact and activity validation enabled. The 40-person
  snapshots are below the Village scenario's 200-person minimum.
  Use `tools/test-unreal.ps1 -Scenario Actions -FreezeSnapshot -FocusX 610 -FocusY 2170 -Zoom 3200 -ValidateBuildingBatches -Snapshot <save>`.
  The source saves are `worlds/homes-07070707/g0000000002-manual.tcesave` under
  the legacy and completed roof runs above. At 1440p the quiet frame mean/p99 and
  GPU mean were 5.162/6.424 and 4.499 ms for v3, 5.155/6.463 and 4.502 ms for v4.
  Evidence directories are `26ca7a64bcd047a3a8174cd1db684525` and
  `7bae807412364fb095f9aa3bfb9adb68`. A single pair in a small view cannot
  establish a speedup or predict city performance. M3 remains incomplete.

- **Next construction work.** Compare eligible loft proposals with independent
  stores under real budgets and labour deadlines. Persist a paid alteration in
  progress with explicit save compatibility. Preserve existing occupancy and
  wear, show only installed parts and grant capacity after the deck is usable.
  Recheck support, damage, stock and competing projects before starting work.
  The current screen creates no jobs and alters no building or stored good.

- **Validated — fresh/dry organic ground, base `e6bd35f9`.** Branch
  `codex/unreal-m3-living-structures`; locate its commit with
  `git log -1 -- art/terrain/Grass004_2K-PNG_Color.png`. Current package and evidence
  are above: matched control, live summer/winter, cold/drier conditions, terrain,
  lifecycle, imported textures and repeatable staging pass. All owned jobs exited.
  No intended pending work after this commit. Wire 1.116, save 219, generator 4,
  content 200 and ABI 1 remain unchanged. Next investigate physical agent-driven
  building extensions using existing adaptation/repair systems, then larger-world
  seasonal food deficits and dense vegetation coverage. Do not invent ecological
  progress from surface shading. Preserve the historical detached worktree and any
  concurrent changes. Goal and hourly continuation remain active; M3 is incomplete.

- **Validated — organic ground texture repetition, base `e50368e5`.** Branch
  `codex/unreal-m3-living-structures`; locate the commit with
  `git log -1 -- unreal/Tools/terrain_surface.hlsl`. Editor/game build, shader cook,
  matched snapshots, live summer/winter, terrain/camera/restoration, lifecycle and
  the frozen 528-person woodland view pass. Evidence and limits are above. All owned
  jobs have exited; current package matches the implementation. No intended pending
  changes after this commit. Next prioritize the dry-looking ground palette and
  vegetation coverage using existing habitat/weather state, physical extensions and
  the larger-world seasonal food gap. Do not mistake patch blending for ecological
  improvement. Preserve the historical detached worktree. Goal and hourly continuation
  remain active; M3 is not concluded.

- **Validated — partial-frame presentation, base `0cc2460f`.** Branch
  `codex/unreal-m3-living-structures`; locate the code commit with
  `git log -1 -- unreal/Source/TCE/FrameConstructionOrder.h`. Final package, support and
  terrain probes, six-design damage/restoration, matched snapshot and lifecycle pass.
  See the evidence section above. Source order and the early-ridge candidate are rejected;
  the accepted order preserves stage progress/counts and postpones the ridge. No new
  assets or simulation state. The five-second live recording also passes, with the
  kernel clock advancing and one person building. All owned jobs have exited; the
  final package matches the implementation. Logs are `frame-order-*` under
  `recordings/m3-large-settlement/`. No pending development changes are intended after
  this commit; reconcile Git before new work and preserve the historical detached worktree.
  Next prioritize environment coherence, physical extensions and the larger-world
  seasonal food gap; M3 remains incomplete. The ongoing goal and hourly continuation
  are active, not concluded by these slices.

- **Validated — outgrown workshop replacement, base `25e38de0`.** Locate this slice
  with `git log -1 -- kernel/crates/civ-agents/src/population/firm.rs` on
  `codex/unreal-m3-living-structures`.
  The homes baseline passes all 27 tests. The planner now permits a larger paid design
  for an outgrown firm, retaining its current site until the new roof is usable. Existing
  knowledge, means, site search and staged building work remain authoritative. Installed
  equipment/batches defer relocation. Changes are in `population.rs`, `population/firm.rs`
  and `tests/homes.rs`; all 30 focused tests pass. A 90-day observation from controlled
  starting knowledge, crowding and timber actually completes building 76 and moves firm
  68 from retained building 67, using ordinary construction. Captures/saves are under
  `recordings/m3-workshop-replacement/seed3/{started,day10,day30,day60,day90}`. Completed-
  replacement scanning now expands only firms with more than one usable assigned roof.
  Full kernel 1,442 (three ignored), strict Clippy, commons 31, web 213, content, short
  smoke and DLL/host/package pass. The stronger 30-test homes suite also passes a full
  90-day completion with material-ledger assertions and valid reuse by firm 122; see
  `seed3-verified`. Native construction, finished-world and lifecycle captures pass.
  All ten ten-year smoke worlds pass under
  `recordings/m3-large-settlement/workshop-replacement-smoke10.log`. No kernel job is
  still active; the separate renderer checks above are underway. New
  construction preserves both saved designs; this is replacement, not in-place extension.

- **Validated — kernel-driven river surfaces, base `60381785`.** Branch
  `codex/unreal-m3-living-structures`; locate this slice with
  `git log -1 -- unreal/Tools/water_surface.hlsl`. Wire 1.116, original current shader
  and bounded 1.06 refraction are built, tested and recorded. See the evidence section
  immediately above. Final package matches source; all owned jobs exited. No new assets,
  save migration or simulation rules. M3 remains incomplete. Next prioritize physical
  architectural evolution, sparse environment coherence and the seasonal food gap;
  do not duplicate the accepted current/exposure/crop/workshop work. Resume with the
  existing DLL/package commands below; Water recordings now accept verified snapshots.

- **Validated — playback-aware experimental exposure, base `45cc2b6b`.** Branch
  `codex/unreal-m3-living-structures`; locate the commit with
  `git log -1 -- tools/capture-unreal-demo.ps1`. The current package reduces dusk/dawn
  adaptation failure in matched 10× recordings. Paused, 1× night and default lifecycle
  checks pass; the default rig remains unchanged. Source snapshots can now be copied
  into isolated recording runs. See the evidence section immediately above. No new
  asset import was needed: daylight inspection confirmed scanned thatch already exists.
  Next address sparse landscape presentation, physical architectural evolution and
  the larger-world seasonal food gap; do not repeat the accepted crop/workshop work.
  All owned jobs exited. The hourly continuation automation remains active. The subsequent
  river-current work is now validated above; do not repeat that inspection.

- **Validated — crop patch boundaries, base `163781e6`.** Original crop meshes bent
  stems/leaves inward at arbitrary rendering-cell edges, exposing a grid. The source
  now permits bounded canopy overhang while preserving root sites, vertex counts,
  stages and cut curves. Blender baseline and revised validation pass. The first
  import correctly rejected the old one-metre canopy-size assumption; measured
  per-stage import extents now replace it (adult canopy 127.4 × 128.1 cm).
  Source/import/package, matched headed/harvest and advancing-world checks pass;
  captures were inspected. Quiet frame mean/p99 is 7.043/8.079 ms. All owned jobs
  exited; only the three changed crop meshes retain import changes. No simulation or
  licensing change. Locate the commit with `git log -1 -- art/vernacular/build_kit.py`.
  Current package contains this visual fix and the accepted `163781e6` workshop rule.
  Next prioritize smooth roof surfaces and sparse landscape presentation, alongside
  physical architectural evolution and larger-world seasonal resource validation.

- **Validated — roomier workshop reuse, base `f2a9935d`.** Branch
  `codex/unreal-m3-living-structures`; locate the change with
  `git log -1 -- kernel/crates/civ-agents/src/population/firm.rs`.
  Daily review, fixed-tool/batch exclusions, observer invalidation and evidence are
  recorded above. Kernel 1,439/commons 31/web 213, formatting/strict Clippy, content,
  browser 30 (15 skips), final ten ten-year worlds, DLL/package and native checks pass.
  All owned jobs exited; no duplicate build is needed. Final DLL SHA256:
  `b8827f1a688ae03ac15ebb93b4f6222b4b0cded0b6d0f3d12ccf5c98cdd61206`.
  Wire 1.115/save 219/generator 4/content 200 unchanged. Launch
  `tools/run-unreal.ps1`; rebuild `tools/build-unreal.ps1 -SkipKernel -Package`.
  The 180-day save is `recordings/m3-workshop-reuse/lived-seed7-180days/`
  `g0000000001-manual.tcesave`. The food replay in `food-seed7-60days` confirms
  a pre-harvest shortage already imminent in the starting save; no food rule changed.
  Investigate seasonal reserves and carrying capacity before claiming stable larger
  settlement growth. No dedicated workshop occurred in that world; spontaneous reuse
  frequency and physical extensions remain open. Controlled fixture `seed3-20261105`
  moves firm 66 from shell 68 to 72, focus 602.18,2195.93. These seeded inputs do not
  prove natural construction. No invention branch appeared in inspected refs/history.
  The autonomous goal and existing heartbeat remain active; M3 is not complete.

- **Validated — cereal shoots, base `91a1a2ed`.**
  Branch `codex/unreal-m3-living-structures`; locate the commit with
  `git log -1 -- art/vernacular/build_kit.py`. Source geometry, native stage checks,
  paired harvest captures and performance are recorded immediately above. All owned
  jobs have exited. The current package contains the accepted crop and broadleaf work.
  Kernel DLL/versions and launch commands below remain unchanged. No new game assets.
  Next inspect natural architectural modification/expansion using existing saved designs
  and resource constraints; review invention branches before any generalized changes.
  Agricultural patch seams and coloration remain visual follow-ups. Large-city frame
  budgets, long-run settlement behavior and the three notables comparisons remain open.

- **Validated — broadleaf palette, base `c225e552`.**
  Branch `codex/unreal-m3-living-structures`; locate the implementation commit with
  `git log -1 -- art/vegetation/broadleaf-manifest.json`. The section above records
  build, runtime, source hashes, captures, performance and limitations. All owned
  native/build jobs finished. Package `dist/Unreal/Windows` contains this integration;
  launch with `tools/run-unreal.ps1`, rebuild with `tools/build-unreal.ps1 -SkipKernel -Package`.
  Kernel DLL remains `509d819379efba4b8de0c333a656b1554e6c3f230e7399982bc3cbd032a43bbb`;
  wire 1.115/save 219/generator 4/content 200 unchanged. No new game extraction.
  Next prioritize agricultural silhouette/variation visible in these close captures,
  then natural architectural modification and representative advancing settlements.
  Species ecology, frozen water, realistic characters and full M3 acceptance remain open;
  the existing three notables aggregate failures remain unresolved. M6 is not closed.
  The autonomous goal and existing continuation heartbeat remain active.

- **Validated — earthwork presentation, base `6bf40239`.**
  The observer now queries existing earthwork records and excludes decorative plants
  from worked platform, pit and spoil-heap rectangles. Empty/planned works and M6
  linear works are excluded from this interpretation. `bench_village --earthworks`
  reports actual footprints for choosing lived captures. No simulation/schema change.
  Adds a bounded soil mask using the existing CC0 scan. Editor/game/cook/package,
  matched before/after, full-scan clearance, 6,241 texel samples, camera-cache moves,
  advancing revision and new-world save/load checks pass. Commons 31 and web 213
  tests/build pass. Kernel fmt/Clippy/1,435 tests pass; terrain replay/restoration passes.
  Quiet 528-person frame mean/p99 is 6.033/6.898 ms; 10,024-person is 13.805/15.119 ms.
  Current captures, commands, source counts and limitations are in the section above.
  All owned builds/native/test jobs have finished. Locate the implementation commit
  with `git log -1 -- unreal/Source/TCE/ObserverEarthworks.cpp`.
  Build logs: `recordings/m3-large-settlement/earthworks-{package,package-final}.log`.
  **Next:** improve the sparse, repetitive vegetation palette while keeping habitat,
  clearing, seasonal state and budgets authoritative. Poly Haven's public model
  catalog is cached at `dist/vegetation-source/catalog-models.json`; Tree Small 02
  and Shrub 02/03 have been inspected as possible CC0 sources, not imported or accepted.
  Use `tools/stage-cc0-vegetation.py` and the existing prepared-asset pipeline if suitable.
  Coarse excavations, architectural modification and realistic people remain open.

- **Validated — physical-action presentation, base `fc617004`.**
  Branch `codex/unreal-m3-living-structures`; locate the implementation with
  `git log -1 -- unreal/Source/TCE/ObserverCrowd.cpp`.
  Wire 1.115 appends a derived `PersonAction` to each person brief. Exact steps
  distinguish travel/waiting from work, including accelerated snapshots without paths.
  Saves, generation and agent decisions are unchanged. The shared Unreal primitive
  rig now has work/rest poses and up to 128 nearby articulated people; this is not
  a realistic character asset or a completed animation system. Native five-action,
  live recording, village LOD, 10,024-person and lifecycle checks pass. Four boundary
  tests, schema freshness, web build/unit tests, commons, content, short smoke and
  fresh DLL/host/package checks pass. Full kernel fmt/strict Clippy/1,435 tests and
  browser 30-pass/15-skip rerun pass. Logs: `recordings/m3-large-settlement/actions-*`.
  `m3_actions_world` captured ordinary seed-3 sleep, travel, gathering, building and
  farming in `recordings/m3-actions/seed3`, with source saves and focus receipts.
  The first browser sweep had 29 passes/15 skips and one OS-assigned port 6665
  refusal. The helper now checks Fetch's port policy, closes rejected hosts without
  deleting their saves, and retries; injected rejection/preservation/error checks
  pass; the helper fix is `5f8b4c6d`. No browser protection was disabled.
  Quiet 10,024-person frame mean/p99 is 13.774/15.105 ms; the advancing 10,023-person
  night check passes at 13.994/16.121 ms. All owned jobs have exited. Captures,
  video, reproduction commands and limitations are in the evidence section above.
  The subsequent earthwork presentation is validated in the checkpoint above.
  Natural modifications, construction throughput and realistic people remain open.
  No new asset extraction/import. Goal remains active; M3 remains incomplete.

- **Validated work — unfinished-ruin recovery (base `e9abad4e`), on
  `codex/unreal-m3-living-structures`.** Confirmed an
  unfinished collapsed frame was still selected for construction, accepted queued
  labor/materials, and escaped replacement cleanup because it had never finished.
  The new regression fails before correction (11.3 further labor hours on the ruin);
  the domain test likewise fails with 8 hours accepted. Standing-project selection,
  a no-work-on-ruins guard and same-use ruin cleanup now pass all 12 upkeep tests.
  The new `m3_rebuild_world` example lets agents design and build before controlled
  post failure, round-trips the collapsed snapshot exactly, then observes real
  replacement decisions. Seeds 2/3/7 roof replacements after 25/50/160 days, consume
  materials, clear the ruin and move home. Damage is injected, not natural wear.
  Fresh DLL/editor/game/cook/package and all native before/collapse/rebuild/recovery
  checks pass, including live resumption through stages 0–4, lifecycle and an older
  528-person village with building/foliage/contact validation. Ten fresh ten-year
  worlds, strict all-target Clippy, 31 commons and 213 web tests pass. The full kernel
  suite passes 1,433 tests (three existing ignores); logs use
  `recordings/m3-large-settlement/rebuild-*`. No owned jobs remain active.
  The package has DLL `a517d16f…c8ae33a`; captures and source receipts are above.
  This does not establish the cause of the larger
  settlement's roof-material shortage. No schema/save/content/generator change.
  **Next:** improve visible work and rest behavior using existing authoritative
  activity/sleep observations, then continue architectural modification/resource
  throughput and landscape detail. `FWalker` currently receives `asleep` but all
  people retain an upright pose; `PersonBrief.activity` and `Welcome.activities`
  already exist and should be inspected before inventing another query/schema.
  No animation change has been made yet. M3 and the autonomous goal remain open.

- **Validated work — November 5, woodland understory: `e9abad4e` (base `1cf3c6b5`).**
  Four CC0 Fern 02 variants are prepared, imported and packaged; the renderer replaces
  eligible woodland ground-cover candidates within the existing shared cap. Weather,
  root contact, clearing and habitat checks pass in the frozen 528-person village.
  Matched default/control runs report 268/0 ferns and frame mean/p99 7.266/8.157 versus
  7.245/8.233 ms; this short comparison is not general scalability acceptance.
  Source and prepared hashes are in `art/vegetation/understory-manifest.json`.
  Logs use `recordings/m3-large-settlement/understory-*`; build retry passed after
  correcting a C++ mesh pointer type. Terrain/camera, winter/live, reduced/disabled
  budgets, imported-weight roundtrip and lifecycle/save/load now pass. All four
  variants retain UVs, scale and zero root weights in the Unreal→Blender export.
  The 10,024-person frozen woodland check exercises 402 ferns at 14.853 ms frame p99.
  The advancing overview has no ferns, fails the requested positive-fern assertion
  and reaches 17.117 ms p99; retain that limitation. Native captures have been reviewed
  against the README concept: recognizable leaves improve variety, but sparse cover,
  uniform terrain, unfinished roofs and simple people remain. No jobs remain running.
  **Next:** return to construction/resource throughput and natural modifications;
  do not repeat extraction or reimplement existing crop straw and natural repair systems.
  No kernel/schema/save/content change; the hearing slice's full checks remain current.
  The goal and existing hourly automation remain active. Do not close M3 or the goal.
  Follow-up: unfinished-ruin recovery is now under active validation above.

- **Validated follow-up — November 5, hearing attendance:** implementation `8f231041`
  (base `45cf3cc9`), branch `codex/unreal-m3-living-structures`.
  A case-only gathering was missing from the events that let non-notables deliberate
  at the next review (ADR-0014 §4). The targeted regression fails on the base and passes
  with the small `population/polity.rs` correction; recent/expired attendance, absent
  residents and separate-forum controls pass. Seventeen custom/polity/forum tests pass.
  Full kernel/commons/web checks, ten-year worlds, the host/DLL rebuild and header
  check now pass. The approximation comparison finished with the same three failures
  as the baseline and no individual-world failures. Native packaging, lifecycle and
  the 1,335-person live village now pass; all owned jobs have exited. Logs use
  `recordings/m3-large-settlement/notables-hearing-*`. Read the evidence section above
  for exact commands, DLL hash, capture and measured limits.
  The private `notables-event-audit/audit.log` confirms the old diagnostic's nine-seat
  council repeatedly had fewer candidates than a quorum. That separate behavior is
  unchanged, and the known aggregate gate failure must not be called resolved.
  **Next:** M3 woodland understory, then further construction/resource-throughput
  diagnosis and natural modifications. CC0 Fern 02 is cached with hashes under
  `dist/vegetation-source/fern_02`; four UV-mapped variants were inspected in Blender,
  but none is integrated. See the asset inventory. Do not repeat extraction or mix
  the unfinished vegetation work into the accepted kernel correction. M3 remains
  incomplete; no M6 closure. Goal and hourly continuation remain active.

- **Latest validated implementation — November 5, walking trails:** branch
  `codex/unreal-m3-living-structures`, validated implementation `d36421b7`
  (after scale record `877a2c22`). Existing surveyed
  routes now affect soil and decorative vegetation. Read **Walking leaves a visible
  route** for source-driven 0-to-385-segment progression, camera stability, captures,
  sampler-failure correction, final package and native results. All owned jobs exited.
  Full kernel/commons/ten-year results below still describe the unchanged kernel;
  web build/213 tests were rerun and pass. M3 remains incomplete; no M6 closure.
  Source material: existing CC0 Dry Mud Field, no proprietary imports. Latest running
  capture `M3WalkingTrails.jpg`, exact frozen comparison `M3WalkingTrailsComparison.jpg`.
  Resume with the normal build/launch commands at the top of `unreal/README.md` and
  the native commands in this feature's evidence section. Reconcile Git/processes first.
  **Next priorities:** resolve the known notables approximation failures without
  relaxing limits; investigate large-settlement construction throughput and natural
  architectural modification; improve terrain/understory diversity and activity-driven
  human presentation. Trail surface contrast is modest and eight-metre source geometry
  remains coarse; camera cache rebuilding plus foliage can exceed one 60 Hz frame.
  Goal and hourly continuation remain active; the owner's pause/stop takes precedence.

- **Latest scale validation — November 5:** day 30 is complete, saved, loaded and
  checked both frozen and advancing in packaged Unreal. Read **Thirty days with ten
  thousand inhabitants** for the 10,024-person result and limitations. Source `63042067`
  on `codex/unreal-m3-living-structures`; all owned jobs have exited. No simulation or
  asset change in this validation follow-up. Latest capture `M3TenThousand.jpg`.
  The surveyed-trail follow-up is now validated in the newer checkpoint above.
  Construction throughput, architectural evolution, human
  presentation and the known notables approximation failure remain open. Goal active.

- **Latest validated load polling — November 5:** rotating the existing 64-person
  query budget reaches every nearby resident in the frozen coverage probes. Control
  64/1,454 fails; corrected 1,454/1,454 passes. The noon comparison renders five
  load instances previously omitted. Night, live contact and save/load pass. Read
  **More residents' carried loads reach the observer** for evidence and remaining latency.
  Latest lived image is `M3CrowdLoads.jpg`. The large-world day-30 extension below
  is now complete; see the latest scale validation above.
  All native tests/builds have exited. No kernel or asset changes in this follow-up.

- **Latest validated crowd update — November 5:** in-place instance notifications
  replace scene-proxy recreation. Frozen 9,997-person frame mean/p99 improves from
  28.078/38.044 to 16.195/18.087 ms; advancing comparison 27.874/34.506 to
  14.152/15.722 ms. Read **A larger crowd without rebuilding every frame** for
  same-world conditions, proof and limits. Build/package, body/building readbacks,
  camera transitions, live recording and save/load pass. Latest lived image is
  `M3CrowdInstances.jpg`. Construction `b17e4a29`, terrain transition `b090aad6`,
  tree wind `8d7ffecc`; this instance-update correction is `3c174fd9`.
  **Completed job (see latest scale validation):** the copied `minimum-session-trial/bench-candidate.exe` extended
  `seed2-10000-day6/g0000000001-manual.tcesave` by 24 days at Max, window one,
  architecture reporting, four Rayon threads. Log `recordings/m3-large-settlement/
  seed2-10000-day30.log`, save target `seed2-10000-day30` (join paths on one line).
  Reconcile process and completion before running another simulation or native timing.
  The first six days and their native checks are complete; do not duplicate them.
  Next inspect day-30 designs/material flow and rendering cost; then improve crowd
  work presentation and landscape/architectural variety within M3. The carried-goods
  query starvation found here is corrected by the newer load-polling entry above;
  compact aggregate observations remain a possible later improvement.
  Known notables approximation failure remains open. M3 remains incomplete. Goal
  and hourly heartbeat remain active; a user pause/stop overrides continuation.

- **Latest validated observer — November 5:** wind bends the shared fir kit with fixed
  roots, kernel direction/speed and a distance budget. Read **Woodland follows the wind**
  for the native movie, winter/live/snapshot checks and performance. Construction is
  `b17e4a29`; camera transition contact is `b090aad6`; locate tree wind with
  `git log -1 -- unreal/Tools/tree_wind.hlsl`. No kernel state/schema changed and no
  new proprietary assets were imported. Latest lived capture: `M3TreeWindWinter.jpg`.
  **Earlier scale setup (completed; see latest checkpoint):** copied `minimum-session-trial/bench-candidate.exe` generated
  a 10,000-person, seed-2, 2048-cell, one-group benchmark at Max, initially for one day,
  with architecture reporting. Log `recordings/m3-large-settlement/seed2-10000-day1.log`;
  save target `seed2-10000-day1`. Reconcile that process before starting another simulation.
  This is a deliberately large founding band, not proof of natural population growth.
  Next extend its lived construction and load it in Unreal, recording population,
  component counts, frame/GPU costs and limits. All tree-wind native/build jobs exited.
  The known notables failure and remaining M3 gaps below remain open. Goal/heartbeat active.

- **Current validated construction slice — November 5.** Owner resumed; Goal Mode and
  the hourly `continue-tce-development` automation are active. Branch remains
  `codex/unreal-m3-living-structures`; locate this slice with
  `git log -1 -- kernel/crates/civ-agents/src/build.rs`. Minimum-session material shortages
  now use the existing nearer remembered source search. No new materials or technology.
  Read **Materials for a useful building session** above for matched five-/thirty-day
  captures and results. The thirty-day candidate is `recordings/m3-large-settlement/
  minimum-long485/g0000000001-manual.tcesave` (join on one line), 1,709 people and 381
  unfinished buildings. Exact one-day-save/four-day-resume matches all 64 sections.
  Final kernel fmt/Clippy/1,430 tests (three existing ignores), commons fmt/Clippy/31,
  web build/213, content and ten short/ten fresh ten-year worlds pass. The first full
  suite exposed a flood-bank test's incidental empty-crew assumption; four workers
  correctly filled four places. Explicit empty/full/released occupancy checks now pass
  alongside its original duty, soil, completion, repair and save/load assertions.
  Notables remains failed: proposals, enactment and moved goods in the river fixture;
  enactment is newly outside the preceding rule's result. All twenty individual worlds
  pass their correctness checks. Do not call the approximation gate fixed or weaken it.
  No schema, grammar, generator or content version changed. No new extracted assets.
  The construction package and frozen/live village, building/contact and save/load
  checks pass. Latest lived capture is `M3BuildingSupplies.jpg`; paired roof crops are
  `M3MinimumSessionRoof.jpg`. Logs are `minimum-*`, with final suite `minimum-final-*`.
  Full suite and long simulations have exited. Copy executables before long jobs;
  the interrupted first attempt hit Windows's running-executable lock.
  **Validated Unreal follow-up:** crowd placement now follows the current frame's
  terrain detail after resolving the followed camera. All three transitions pass;
  the old order failed by up to 159.595 cm. Night resident-following, live building/crowd
  checks and create/save/load pass. See **Crowd contact while the camera moves**.
  Construction is commit `b17e4a29`; locate the follow-up with
  `git log -1 -- unreal/Source/TCE/ObserverCrowd.cpp`. Latest lived image is
  `M3CrowdTransition.jpg`; frame mean/p99 9.503/12.228 ms, GPU 8.840/10.182 ms,
  2,380.2 MiB at 1440p. All owned builds and native checks have exited.
  M3 is incomplete. Roof completion, architectural evolution, landscape variety and
  human geometry/animation remain major gaps; the inspector's material-shortage wording
  also still implies empty stores when a small stock is merely insufficient.

- **Current implementation: nearer remembered construction sources.** On
  `codex/unreal-m3-living-structures`; crowd contact is `63f72f49` and the
  construction rule is `17b37ef4`. Reconcile these with `git status` and `git log`
  before continuing; later documentation commits need not change the package.
  The package in `dist/Unreal/Windows` includes both changes. Kernel fmt, strict
  Clippy, 1,428 tests (three existing skips), commons 31, web 213/build, content,
  ten short worlds and ten fresh ten-year worlds passed. Native frozen/live
  village, retained buildings, terrain contact and save/load checks passed.
  All 64 five-day sections match the isolated trial and current save/resume.
  A further 25 days reached 1,709 people, with 6.63 tonnes of thatch installed and
  60 additional roof sectors; no house finished. The integrated notables gate
  failed four aggregate comparisons, the same four as the isolated trial, with
  no individual correctness failure. Baseline failed seven, including those four.
  Thresholds remain unchanged; this is an open approximation issue, not a passing gate.
  Inspect `familiar-current-*.log` for the complete results. All owned validation
  jobs and native demos have exited; there is no active build to duplicate.
  Next inspect the exact stage/material that prevents a stocked household from
  starting the minimum building session. The current short-trip fallback requires
  exhausted stocks, whereas `decide.rs` requires enough material for the minimum
  work session. `recordings/m3-large-settlement/minimum-session-trial` contains
  baseline copies and notes only: no modified rule and no running experiment.
  Preserve shared material slots, end-stage slack, techniques and other workers'
  capacities when testing that refinement. Then revisit roof readability and
  landscape variety. The broad gathering and political experiments remain isolated.
  M3 remains incomplete. The hourly continuation is active; Goal Mode separately
  retains its older blocked status, as explained below.

  Earlier entries below preserve their then-current state; this first entry is
  the continuation point.

- **People on the displayed terrain** is the latest packaged change on
  `codex/unreal-m3-living-structures`. Locate its commit with
  `git log -1 -- unreal/Source/TCE/ObserverCrowd.cpp`. Frozen and advancing native
  contact checks and packaged save/load passed. The accepted kernel remains unchanged.
  A private read-only law trace at `recordings/m3-large-settlement/notables-diagnosis`
  reproduced the baseline discrepancy in fixture 1, stream 1: three proposals with
  the tier versus 26 with all adults. The all-adult run made 15 body amendments,
  12 of which failed for lack of quorum; the tier run made one, which passed.
  Its full trace, terminal snapshots and harness remain there. This narrows the
  investigation but does not establish a scheduler defect or justify changing a gate.
  Next inspect council membership and event-driven deliberation before adopting the
  isolated construction-gathering candidate. Larger visual gaps remain roofing
  completion, terrain variety and human geometry/animation. M3 is still incomplete.

- **Thatching grass on the river margin** records the newest packaged observer, its
  matched noon views and spring/woodland controls. Locate the revision with
  `git log -1 -- art/vegetation/ThatchingTuft.fbx`. The current package in
  `dist/Unreal/Windows` uses the accepted construction rules. Experimental routing
  remains in the private trial directory. Evidence is under
  `recordings/m3-large-settlement/thatching-*.log`.
  Before running additional trials inspect `daylight-gather-trial/familiar-full-suite.log`,
  `familiar-ten-year.log`, `familiar-notables.log` in that directory and the baseline
  `accepted-notables.log` in the parent. Three roof sectors gained in the narrow trial.
  Village lighting, shoreline cover and readable roofing materials still need work.
  The narrower trial's full suite finished with 1,428 passed and three existing ignores.
  Its native control and changed day-460 saves passed building readbacks at roof 2326
  (`83d0ff73da864200a8a50a94b326c4cd`, `59ae3a35e1ed467a950131ed9ad5e46d`).
  The exact two-file candidate is preserved as `familiar-gathering.patch`.
  The accepted baseline also failed the notables comparison, so that result cannot be
  attributed to the gathering experiment. Baseline proposals/enacted means were
  7.0/6.0 with the tier and 38.2/16.2 with every adult in fixture 1. Preserve the
  thresholds and inspect the affected deliberation paths before any political change.
  The narrower trial passed all ten ten-year smoke worlds, all 1,428 kernel tests
  and the exact 64-section resume check. Its completed 20-run notables gate failed
  four aggregate comparisons, with no individual run failing its correctness checks.
  Fixture 1 proposals averaged 9.8 with the tier and 26.0 with every adult. The
  corresponding accepted-baseline figures were 7.0 and 38.2. The experiment remains
  isolated. Investigate the baseline deliberation discrepancy before adopting it,
  then reconcile the candidate with the current solar wire and rerun canonical
  validation. All owned builds, test jobs and native demo processes have exited.
  Accepted code is `b921fa69` on `codex/unreal-m3-living-structures`.
  The noon physical-lighting comparison `c52c0e8593b44aff961bc98c0057c295` passed
  with GPU mean 5.79 ms but left pale ground dominant. It remains optional.

  The hourly `continue-tce-development` automation was verified ACTIVE. Goal Mode
  separately reports an older blocked state and exposes no agent-side resume action.
  Current development is authorized by the owner's continuation and the active heartbeat.


- On `codex/unreal-m3-living-structures`, `6da17218` is the verified terrain/structure
  synchronization commit and `ced33cb4` the measured instance update. **Reaching a
  gathering patch before dusk** records an experiment with paired saves and native
  captures. It passed ten ten-year smoke worlds and all 64 resumed section comparisons
  but failed the two-village negotiation test. In the vote records, voters did weigh
  their bad experience against the agreement. Their other motives and attendance
  affected the decision. Restricting the search to materials on a household's home
  plan still changed two negotiation cases. Both variants remain experimental. Find
  the broad candidate in `recordings/m3-large-settlement/daylight-gather-trial/generalized-gathering.patch`.
  The broad trial also failed the notables political comparison and passed Gate B.
  The full-suite repeat stopped after reproducing the negotiation failure. The third
  trial allowed a short trip only when an existing building's current stage consumed
  a missing good and the household remembered a productive patch. It passed all seven
  negotiation tests. In five days it supplied 206.17 kg of thatch and installed 148.05 kg,
  adding three visible roof sectors. Saving after day one and continuing from disk
  reproduced all 64 sections of the uninterrupted run. Its larger suite is recorded
  in `daylight-gather-trial/familiar-full-suite.log` below the same recordings directory.
  Check the full suite, ten-year worlds and notables before adopting the rule. The
  accepted kernel remains at `6da17218`.

- **Buildings after an earthwork** records the failed and passing native roof-placement
  test. The preceding building update optimization is commit `ced33cb4`. Locate the
  terrain correction with `git log -1 -- kernel/crates/civ-sim/examples/m3_visual_fixture.rs`.

- The working branch is `codex/unreal-m3-living-structures`. Solar lighting is
  `73947e5b` and the nearest-patch probe is `49d9a591`. **Updating a growing village
  in Unreal** records the final two-package comparison and native component readback.
  Find the building update commit with `git log -1 -- unreal/Source/TCE/BuildingAssembler.cpp`.
  The 1,427-test kernel suite (three opt-in cases skipped), 31 commons tests, 213 web
  tests, 30 browser tests (15 opt-in demos skipped), strict Clippy, schema freshness,
  content validation and ten short smoke worlds passed with the solar clock. Native
  construction, failure, restored surfaces and resumed natural upkeep passed on the
  building update.
  A separate kernel experiment searches closer wild patches if the preferred gathering
  trip exceeds the daylight left after reserving household water, work and return time.
  Its source and test results are under `recordings/m3-large-settlement/daylight-gather-trial`.
  From day 455 the trial brought in 1,855.48 kg of thatch over five days and installed
  1,718.64 kg. The original five days gathered and installed zero. The trial loads the
  lived save using the existing technique, inventory, action chooser and material ledger.
  The later acceptance and current integration status appear at the top of this checkpoint.

- **Seasonal daylight in Willowstead** records three lived seasonal checks and the
  matched May image. Find the implementing revision with `git log -1 -- demos/m3/M3SeasonalDawn.jpg`
  on `codex/unreal-m3-living-structures`. The opt-in comparison and the shorter
  gathering trips available to roofers are recorded below their respective runs. Next
  measure repeated building updates in the advancing 1,700-person settlement.
- **Water supply in a growing field** records the seasonal supply response and four
  native checks. Crop wind is `8d92a6ef`. The next visible mismatch is sunrise and
  sunset at the wrong times of year. Reuse the kernel solar calculation before tuning
  the light or adding scenery.
- **Wind across a standing crop** records the new shader, matched camera, packaged
  checks and footage. The crop geometry commit is `2f73cac0`. Find the wind commit with
  `git log -1 -- unreal/Tools/crop_wind.hlsl`. Next compare live fields' accumulated water
  supply with the growth and colour actually being drawn.
- **Emmer in a lived field** records the current crop geometry, packaged tests and frozen
  harvest replay. Find the commit with `git log -1 -- demos/m3/M3EmmerField.png`.
  Inspect crop response to the existing wind and water observations, plus remaining
  settlement ground cover. The large-settlement accounting and second summer are in
  `5e759ff9`.
- **Willowstead's second summer** records the first naturally finished houses, interval
  material flows, departures, both native runs, and the latest day-545 resume snapshot.
  Terrain-seated vegetation and the first anniversary landed in `a8837e82`. Locate the
  accounting commit with `git log -1 -- demos/m3/M3WillowsteadSecondSummer.png`.
  Continue M3 crop geometry and material work. Investigate reed-cutting choices alongside
  crop by-product yields before changing construction incentives.
- **Willowstead after one year** records the day-365 save, actual household stage and
  supply deficits, and the native terrain/collision checks for vegetation. Field contact
  landed in `5d1d761a`. Load the annual save for later-season validation.
- Field soil uses the verified shared CC0 earth scan and existing `FieldInfo.soil_water`.
  Soil shading is `f79b2f0e`. **Fields follow the terrain** records the subsequent geometry fix,
  independent footprint comparison and native runs.
  The woodland stock implementation is `ae5121de`.
- Wire 1.113 now serves the kernel's live wild stocks to Unreal. The **Harvested woodland**
  record includes the matching focus, early and winter saves, independent kernel readings,
  native performance, captures and reproduction commands. No save migration was required.
  Locate the feature commit with `git log -1 -- unreal/Source/TCE/ObserverWildStocks.cpp`.
  Kernel fmt, strict Clippy, 1,427 tests (three existing ignores), commons (31), web (213),
  browser (30 passed, 15 opt-in skips), schema freshness, content and the ten short smoke
  worlds passed. Packaged terrain edits, collision restoration and all 12 woodland material
  slots passed. Earlier ten-year smoke runs concern the preceding simulation baseline.

- Checkout `C:/TCE`, branch `codex/unreal-m3-living-structures`. Site-constrained design
  baseline is `fdd52034`, ground-cover presentation is `b313488e`, nearby-plot optimization
  is `0e6c6456`, and the roof slice is `a9538861`. The fir tint and import fix
  is `e799e765`. Woodland clearing and the initial larger settlement are in `5f0b4f91`.
  The household stage report and six-month captures are in `c3635d04`. Reconcile `git status` and HEAD
  before editing. The fir root preparation and captures are in `ec91bd08`. The first-winter
  record is identified by `git log -1 -- demos/m3/M3WillowsteadWinter.png`. Resume the
  large seed-2 world at day 300 using the path under **First winter** above.
  Its timber resource is building-size poles and rods. Deadwood for fuel is a separate
  stock. The **Harvested woodland** section records their verified visible samples.
  Other outstanding visual defects include partial unsupported rafters, coarse water
  edges, broad bare ground and simple inhabitants.
  Goal Mode and the quiet hourly `continue-tce-development` heartbeat remain active;
  owner stop/pause wins. M3, M6 and later visual acceptance remain incomplete.
- Household homes now try bounded smaller sufficient footprints only after preferred/taller
  designs fail siting. Living/storage needs, labour/time and replacement gain remain guarded.
  Round/frame and actual occupied-site tests pass, including exact save/load and continuation.
  No schema, generation, content or interface version changed: generator 4, wire 1.112,
  save 219, content 200. No new asset imports. Extensions/renovations remain deferred.
- Final gates: kernel 1,426 pass / zero fail / three existing ignores / 101 targets, fmt and
  strict all-target Clippy; commons fmt/Clippy/31 tests; web build/213 tests; content validation;
  ten short and ten ten-year smoke worlds. All required checks pass. Latest browser evidence
  remains the earlier 29-pass sweep plus three corrected paths-test repeats; no protocol/host/
  web source changed here. Do not report a new complete browser sweep.
- DLL/header and Unreal package pass. Native lifecycle, six-design restoration, live older
  village and hall close-up pass. Final frozen 528-person/124-building/1,988-tree 1440p view
  measures frame mean/p99 7.396/10.333 ms, GPU 6.409/8.375 ms and 2,100.5 MiB, with no other
  validation jobs running. Its wrapper exits normally in 32.129 seconds. Two earlier runs
  exited slowly after closing their logs under load; they still exited normally without a
  forced stop. No build, native app, test or simulation job remains running.
- The old-build two-year extension is `recordings/m3-architecture-lived/seed7-day1195/
  g0000000001-manual.tcesave` (join the path on one line). It has 528 people, 123 huts
  (122 finished) and an unfinished 72 m² hall, building 2299, stage 3, focus 7004,2850.
  The hall arose naturally through existing civic construction, not through the new fallback.
  Three households know framing; no private longhouse, granary or workshop appeared.
  `bench_village --architecture` reports programs and representative building camera focuses.
  Old/new planners preserve all 64 section hashes after one day of the day-465 village and
  ten days of the day-1195 village. These ordinary runs do not prove natural use of the fallback.
- Current visual evidence: `M3GroundCoverPatches.png`, its matched before view and close-up;
  earlier `M3FourthYearVillage.png` and `M3LivedHall.png` remain available. Grass now has
  spatially clustered density/scale, bounds-aware clearing and temporal fading. Default
  candidates remain .75/m², radius 80 m, budget 20,000. Final native village, live summer/
  winter, 20 terrain edits, camera restoration, lifecycle and 256/zero budgets pass. The fixed
  528-person/124-building view now measures 8.045/9.670 ms frame mean/p99, 7.458/8.488 ms GPU,
  2,128.8 MiB. Nearby-plot filtering reduces total foliage rebuild from 23.000 to 10.010 ms;
  all 9,745 village and 8,822 cultivated-field exclusion decisions match the original full
  scan. `-ValidateFoliage` enables that oracle; keep it off for timing. Camera/terrain edits
  and zero budget pass on the final package. No jobs remain running.
  Roof courses/fibres and 0.54 m texture scale are now corrected, and existing kernel exposed-fuel
  moisture drives the shared thatch material. Export checks, native six-design damage/repair,
  live winter, resumed natural upkeep and save/load pass; see the roof section above.
  Roof captures are `M3RoofSurface{Before,Close,Village}.png`. Moisture timings are not
  comparable with earlier quiet observations because another game began using the GPU;
  do not close or alter it. Current wide view is 9.270/11.526 ms, 2164.9 MiB under that load.
  Latest matched fir captures are `M3FirNeedles{Before,}.png` and the live sunrise
  `M3FirSunrise.jpg`. Source crown tint, masked transmission and vertex-colour reimport
  are verified in Blender, Unreal and the package. The 528-person woodland view measures
  7.320/9.184 ms frame mean/p99 and 2,114.6 MiB. Reproduce with the roof snapshot above,
  `-Scenario Village -FreezeSnapshot -WoodlandView -Zoom 3200`. For the solar sequence
  use the Lighting capture command above with 80 seconds. Broad tan ground, sparse cover,
  smooth roofs, simple people and experimental low-sun exposure remain. Next prioritize
  the connection between harvested timber stocks and visible woodland, and distant ground readability. The matched
  woodland and field rebuild now takes 2.667 ms. See the Willowstead section above.
  The Grass Ground scan is itself dry/tan; distant averages are not a color-space bug.
  Leafy Grass was already tried and rejected. `delete_all_material_expressions` asserts
  on rooted objects in the import commandlet; the optional cleanup was removed, not bypassed.
- Existing `m3_upkeep_world` already verifies natural wear/repair. Do not duplicate it or
  force framing knowledge to obtain variety. Use actual program outcomes before tuning
  investment/knowledge. Keep the low-sun fir/exposure issue isolated to opt-in atmospheric
  lighting (`1c8f0292`); it is not accepted default fidelity. Individual tree ecology and
  regrowth remain absent. Optional household-resolution Gate C remains experimental and
  previously failed walking/food/valley-harvest/coastal-Gini checks; no thresholds changed.
  Leave `dist/worktrees/m3-channel-gate-baseline` untouched as historical evidence.
- Resume commands from `C:/TCE`: `tools/build-kernel-dll.ps1 -TargetDir C:/TCE/unreal/Intermediate/Kernel`,
  web `npm run build`, then `tools/build-unreal.ps1 -Package -SkipKernel`.
  In `kernel/`: `cargo build --locked --profile dll --target-dir C:/TCE/unreal/Intermediate/Kernel
  -p civ-host --bin civ-host -p civ-sim --example bench_village` (one line).
  Native: `tools/test-unreal.ps1 -Scenario Village -Snapshot <absolute save> -FocusX 7004
  -FocusY 2804 -Zoom 18000`; add `-FreezeSnapshot` for exact paused comparisons. Hall close-up:
  focus 7004,2850, zoom 2500, yaw -20. Set `TCE_HOST_BIN` to the built host for browser tests.
  Copy executables before long simulations to avoid Windows link locks. Restore only generated
  Kit/Vegetation resaves after completed builds; never discard unrelated work.
