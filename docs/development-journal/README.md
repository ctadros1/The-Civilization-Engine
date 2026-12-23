# Development Journal and Technical Guide

This folder records how TCE was built. Dated entries distinguish the integrated `main` tree
from subsequent development on `codex/unreal-m3-living-structures`. The source and
[project plan](../../PROJECT_PLAN.md) remain authoritative when commits change implementation or status.

## Current baseline

Physical alterations are under development. The grammar now compares old and proposed
designs without mutating either, distinguishing retained geometry from additions/removals
and checking structural-group membership before treating a group as unchanged. This is
tested groundwork only: quotations, saved construction episodes, agent integration and
native alteration presentation are still pending. Physical extensions are not yet implemented.

Frame version 4 now divides new roof coverings and ground floors into bays while keeping
older expansions frozen and retaining stage costs, capacity and condition groups. Live
workshop captures show ordinary paid roof construction and completion after controlled
setup. Unreal checks sixteen panels, ten continuous material joins and exact repair
restoration. [Captures and validation](../../demos/m3/README.md#roof-coverings-by-bay).

Open-ground appearance now blends dry grass with CC0 ambientCG Grass004 using existing
kernel soil water, temperature and dormancy. Paired summer/control captures, live summer
and winter, cold April, a drier 528-person snapshot, terrain restoration and save/load
pass in the package. Imported texture settings and repeatable staging pass. The matched
GPU means are 6.429/6.521 ms control/enabled; this is not city-scale acceptance.
Plant ecology and dense geometry remain open. [Evidence](../../demos/m3/README.md#fresh-and-dry-ground).

Grass/forest terrain detail now uses stable translated patches to reduce repeated rows.
The same offsets and weights serve all three maps, retaining physical scale and existing
habitat/weather inputs. Matched views, live seasons, terrain edits, lifecycle and a
528-person saved woodland view pass. The visual improvement is modest; ground palette,
ecology, dense cover and realistic characters remain open.
[Evidence](../../demos/m3/README.md#less-repetitive-organic-ground).

Partial frames now display supports and connecting members before dependent roof
members. Semantic part-id order was not a construction sequence, particularly for
roof members and appended upper-storey levels. Matched snapshots and native tests pass;
an early top-height sort and a prematurely shown ridge were rejected during review.
The kernel still supplies the same design, work fraction and structural condition.
[Evidence](../../demos/m3/README.md#support-order-within-a-partial-frame).

Crowded firms can now commission a strictly larger workshop through the existing
knowledge, means, site and material-work rules. A controlled-start 90-day scenario
completes construction, moves the firm after the roof is usable and sees another firm
reuse the old shell. Intermediate saves remain exact; material-ledger, native and full
regression checks pass, including all ten ten-year smoke worlds. Installed equipment
and active batches still need a physical relocation mechanism; in-place extensions
and untouched-world replacement frequency remain open.
[Evidence](../../demos/m3/README.md#building-a-larger-workshop).

River surface detail now follows the kernel's existing boating current through appended
wire 1.116 data. Explicit pixel-normal-offset refraction repairs the Water material's
previously disabled refraction; an excessive first setting was rejected after inspection.
The final 1.06 setting passes matched live recordings, a fresh world, terrain/current
probes and save/load. Banks remain coarse and the landscape is not photorealistic.
[Evidence and performance](../../demos/m3/README.md#kernel-driven-river-surfaces).

The opt-in atmospheric renderer now scales exposure adaptation with playback rate,
bounded to 20 stops/second. Matched live recordings reduce dusk blackout and dawn
whiteout; ordinary-speed night, paused-world and lifecycle checks pass. The default
rig is unchanged. Seasonal sunlight already follows kernel astronomy; the previous
Unreal overview's claim that it was absent has been corrected. Hard contrast, the fixed
moon and missing cloud attenuation keep the atmospheric rig experimental.
[Evidence](../../demos/m3/README.md#playback-aware-atmospheric-exposure).

The latest M3 visual fix removes the exposed crop grid caused by forcing edge leaves
and stems back inside each rendering patch. Roots, counts, stages and harvest curves
are preserved; measured import bounds, matched saved-world, harvest and advancing-world
checks pass. Uniform coloration and overall landscape realism remain open.
[Evidence](../../demos/m3/README.md#continuous-crop-canopies).

The preceding M3 work lets a crowded firm reuse a roomier idle workshop belonging to
the same household. The old shell becomes available to other firms. A regression
also corrects observer revisions that previously missed moving an unchanged firm
between buildings. Controlled daily decisions, unchanged physical land, exact saves
and native checks pass. The 180-day lived settlement has no dedicated workshops,
and records 224 starvation deaths: natural reuse frequency and large-settlement
survival remain unresolved. [Evidence](../../demos/m3/README.md#roomier-workshop-reuse).

The preceding M3 work improves the original cereal canopy with curved main shoots and
shorter tillers. Four crop stages, attached leaves/ears, matching harvested roots,
kernel water/wind bindings and native save/load pass. The paired saved harvest retains
650 standing and 650 cut patches; mean GPU time rises from 5.456 to 5.683 ms. Patch
seams/color repetition remain open. [Evidence](../../demos/m3/README.md#cereal-canopies-and-harvest).

The preceding M3 work integrates a CC0 broadleaf tree in the existing woodland budget.
Kernel habitat and clearing determine placement; calendar dormancy exposes bare
branches in winter. Native summer/winter, retained roots, 20 terrain edits, limited
and disabled budgets and a 10,024-person rendering check pass. This is visual variety,
not individual tree ecology. [Evidence](../../demos/m3/README.md#seasonal-broadleaf-woodland).

The preceding M3 work connects existing worked platforms, pits and spoil heaps to visible
soil and plant clearance. Matched native captures, independent source counts, camera
cache moves, retained-plant checks, advancing revisions, 10,024-person and lifecycle
checks pass. The existing heightfield still limits pit/spoil geometry. Kernel 1,435,
commons 31 and web 213 tests pass; no simulation, schema or asset-license change.
[Evidence and checkpoint](../../demos/m3/README.md#worked-ground-follows-excavation).

The preceding M3 work adds kernel-derived physical-action presentation and bounded
jointed work/rest poses. Five naturally selected actions, an advancing capture,
terrain-detail transitions and native save/load pass. Kernel/commons/web/schema/browser
gates pass; the [M3 checkpoint](../../demos/m3/README.md#autonomous-continuation-checkpoint--2026-11-05)
records timings and limitations. These remain primitive characters, not complete
craft interactions or photorealistic inhabitants.

M0–M9 are implemented. M10a (power and the works), M10b (rail and gas light) and M10c (services and letters) are implemented. M10d is underway: household and polity-issued money, custody, redeemable notes, lending, legal tender, suspension and counterfeiting are implemented through slice EK. Slice EL adds a runnable multi-settlement example and a homelab workflow that records its simulation output; the complete observer demo remains in progress. The M2 Windows Unreal client is implemented and packaged, with its acceptance evidence in [the M2 record](../../demos/m2/README.md). Later Unreal visual milestones and modern civilization remain unfinished.

The November 5 recovery fix prevents unfinished ruins from remaining active construction
projects, rejects their stale work without consuming materials, and includes them in
same-use replacement cleanup. Regressions fail before and pass after the correction.
Three seeds recover after controlled post failure through agent-selected designs and
ordinary resource/labor decisions, with exact collapsed-state snapshot round trips.
Unreal displays the saved phases and also runs from collapse to a roofed replacement.
The full 1,433-test kernel suite and ten fresh ten-year worlds pass, as do commons,
web, native lifecycle and the older 528-person building/foliage checks.
Natural wear/repair remains a separate existing check; remodeling and M3 acceptance
remain open. [Evidence](../../demos/m3/README.md#replacing-an-unfinished-ruin).

The November 5 understory addition imports four CC0 fern variants with verified UVs,
scale and fixed-root wind weights. Shared bounded instances follow saved woodland
habitat, clearings and trails; weather comes from the kernel. Summer, winter, terrain
edits, camera restoration and disabled/reduced budgets pass. The matched 528-person
view adds 0.016 ms mean GPU time in a short comparison, not a general performance
guarantee. Plant ecology and full M3 acceptance remain open.
[Evidence](../../demos/m3/README.md#woodland-understory).

The November 5 notables investigation corrected a missing event in the decision
schedule: attending a case-only gathering now enables the next review just as a
law vote does. The regression, 1,431 kernel tests and ten ten-year worlds pass.
The approximation gate still fails the same three comparisons, with unchanged
aggregate results; it remains open. No voting rules or tolerances were altered.
[Evidence](../../demos/m3/README.md#hearing-attendance-reaches-the-next-review).

The November 5 trail integration renders existing kernel survey lines with shared soil
surfaces and vegetation clearance. Three camera moves preserve the overlapping coverage
texels exactly; winter, source-line and trunk/grass checks pass. The 10,023-person
running case changes from zero surveyed segments to 385 at its monthly revision;
save/load also passes. This is observation
of walked routes, not a new road planner or simulated tree harvest. The build now
rejects silent cooked-material fallbacks, exposed and fixed during this work.
[Evidence](../../demos/m3/README.md#walking-leaves-a-visible-route).

The November 5 thirty-day scale case reaches 10,024 people and 1,899 unfinished huts.
Frozen and advancing packaged checks pass; no homes finish. The oversized founding
band validates an early construction workload, not natural city growth. Material
supply, simulation throughput and retained history remain constraints.
[Evidence](../../demos/m3/README.md#thirty-days-with-ten-thousand-inhabitants).

The November 5 inventory-observation correction rotates the existing request budget:
all 1,454 nearby residents receive load data in the native frozen regression, versus
only the first 64 before. A noon save now draws five previously omitted bundles.
Night, live contact and save/load pass. This is fair sampling of kernel state, not
instantaneous inventory synchronization or a new logistics system.
[Evidence](../../demos/m3/README.md#more-residents-carried-loads-reach-the-observer).

A subsequent November 5 scale check exposed crowd scene-proxy recreation on every
frame. Using the building renderer's existing instance-update path reduces mean frame
time in a matched frozen 9,997-person view from 28.08 to 16.20 ms. Live checks also
improve, while population, construction and movement remain kernel-owned. This is a
large founding-band benchmark with mostly foundations/frames, not mature-city acceptance.
[Evidence](../../demos/m3/README.md#a-larger-crowd-without-rebuilding-every-frame).

The November 5 tree materials now follow kernel wind using bounded, distance-faded
bending with fixed roots. The existing CC0 kit remains instanced; loose wood stays rigid.
Native before/after footage, advancing village, winter and save/load checks pass.
[Evidence and limitations](../../demos/m3/README.md#woodland-follows-the-wind).

The November 5 Unreal follow-up corrects crowd contact in the exact frame of a terrain
LOD change. A new camera-transition probe fails before the tick-order correction and
passes afterward; live buildings, resident-following at night and packaged save/load
also pass. The 1,709-person live view measures 9.503/12.228 ms frame mean/p99 at 1440p.
[Native evidence and visual limits](../../demos/m3/README.md#crowd-contact-while-the-camera-moves).

The November 5 M3 construction continuation recognizes small stocks below a useful
building session, sharing the scorer's threshold and preserving material slots, worker
capacity, knowledge and tools. Matched thirty-day worlds installed 786 kg more thatch
and 169 kg more timber, but no home finished. Kernel fmt/Clippy/1,430 tests, commons,
web, ten fresh ten-year worlds, exact 64-section resume and packaged live/save-load
checks pass. A flood-bank regression now tests actual crew capacity rather than assuming
that an hour of autonomous work leaves spare room. The notables approximation remains
failed on three river aggregates, including enactment newly outside its limit versus the
preceding rule; all twenty individual worlds pass correctness. See the
[M3 evidence](../../demos/m3/README.md#materials-for-a-useful-building-session).

The November 4 M3 Unreal continuation adds imported CC0 vegetation and terrain surfaces,
staged crops, terrain-fitted fields with local soil-water shading, fitted scanned thatch and natural maintenance presentation. Wire 1.113 added local pole and deadwood stocks for the Unreal understory. Wire 1.114 carries
the seasonal sun used for outdoor work to Unreal. Commit `b921fa69` also draws the
kernel's thatching stock with a shared 447-triangle CC0 grass clump, checked in March,
August, empty woodland patches and an advancing village. The narrower construction
trip rule is integrated and tested on the current checkout: workers may use a remembered
nearer source for missing stage materials before dusk. Five days gathered 206 kg of
thatch and installed 148 kg, matching all 64 isolated-trial and resumed save sections.
The broad search and political experiments remain isolated. The notables aggregate
gate fails both before and with the narrow rule and remains an explicit open issue.
The native crowd also follows the displayed terrain triangles. The regression failed
before the correction and passed for 1,363 frozen and 1,705 live people, with 24 nearby
collision checks per run. Character anatomy and foot animation remain primitive.
The [M3 checkpoint](../../demos/m3/README.md#autonomous-continuation-checkpoint--2026-11-04)
records the comparison and remaining validation. The save schema is 219 and content API is 200. Generator 4 adds initial channel-bed
relief and corrects tributary discharge, preserving old snapshots. The full kernel suite
passes 1,428 tests; the current build also passed ten fresh ten-year worlds. The preceding simulation baseline also passed ten ten-year smoke worlds. One lived year reaches 496 people and
114 structures. In the separate Willowstead scale run five of 389 homes finished by the
second summer. Its advancing 1440p view averaged 9.95 ms. A seed-12 harvest now shows
folded emmer blades and awned ears, checked against a saved field revision. See the
[M3 evidence and continuation record](../../demos/m3/README.md).
M3 is incomplete; M6 and later Unreal acceptance remain unfinished. The newest web-observer
video is M9; newer Unreal captures and recordings are in the [gallery](../../demos/README.md).
No M10 observer video is committed. Run reports are seed-specific evidence, not proof of
typical outcomes or historical realism.

## Read by question

| Document | Read this for |
| --- | --- |
| [Development history](development-history.md) | Milestones, implementation decisions, checks and observed outcomes through the M10 example |
| [Architecture and data flow](architecture-and-data-flow.md) | Kernel crates, ownership boundaries, content loading, observer and host communication |
| [Simulation model](simulation-model.md) | Time, landscape, households, economy, buildings and the high-level model for institutions and multiple settlements |
| [Institutions, law and social change](institutions-and-order.md) | Polities, deliberation, law, crime, grievances, factions, revolts and observer interventions |
| [Settlements and exchange](settlements-and-exchange.md) | Settlement identity, contact, movement, trade and diffusion |
| [Relations and public works](relations-and-public-works.md) | Claims, agreements, inter-polity payments, log crossings, war and conquest |
| [Water, sickness and fire](hazards-and-health.md) | Water sources and contamination, disease, incidents, fire spread and early response choices |
| [Persistence and interfaces](persistence-and-interfaces.md) | Content fingerprints, snapshots, wire frames, generated schemas and the C ABI |
| [Industry and power](industry-and-power.md) | M10a's power, fuel, iron and works systems |
| [Mobility and light](mobility-and-light.md) | M10b lamps, wagonways, trains, freight, gas mains and street lighting |
| [Services and care](services-and-care.md) | M10c care beyond the household and birth-care systems |
| [Money, custody and notes](money-and-notes.md) | M10d household valuation, safekeeping, redeemable notes, lending, runs and claims |
| [Development and evidence practice](development-and-evidence.md) | CI, smoke worlds, dashboard and consistency gates, observed limits and reporting discipline |

## Keeping it current

When behavior or a boundary changes, update the README's short status, `PROJECT_PLAN.md`'s status and decision log, and the relevant guide here. Journal meaningful landed work with its goal, implementation, decision, checks, observed result and remaining uncertainty. Separate a design from an implemented feature, and a passing fixture from evidence of broad historical fidelity.

The project plan governs milestone scope and status. ADRs govern choices expensive to reverse. Rust, TypeScript, schemas and authored content define runtime behavior.
