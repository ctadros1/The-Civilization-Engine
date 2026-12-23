# Development History

This journal condenses the main development path into dated entries. The project plan's §9 log is the more detailed record of implementation parameters, evidence, nudges and design choices. This file records why the work was staged this way and how the system changed at each stage.

## 2026-09-27 — Define the project before building the engine

The initial work established a plan of record: an endless, plausible society simulation in which people and institutions produce the story of a world. The plan set seven durable constraints: the kernel owns truth; the engine supplies primitives rather than plot; each milestone should leave a usable build; emergent behavior is time-boxed; realism means plausibility, not proof; determinism is not a goal; and ADRs are reserved for decisions that are costly to reverse.

The architecture began with three separations that still shape the repository:

1. **Simulation versus presentation.** Rust owns world state and rules. Web and Unreal clients observe it and submit commands.
2. **Authored vocabulary versus generated outcomes.** TOML content defines available activities, resources and building programs; households choose among what they can do.
3. **Research versus evidence.** Research briefs inform design; executable checks and recorded runs show what the current implementation actually does.

The target was deliberately broader than the first build: a lifetime-spanning, evolving civilization, rendered in Unreal. That remains the vision, not a description of today's implemented simulation.

## 2026-10-03 — M0: make a world inspectable and durable

M0 turned the plan into a working vertical slice. The team added a Rust workspace, a deterministic seeded terrain pipeline, water and river models, a localhost host, a TypeScript/PixiJS observer, versioned schemas, and snapshot saves. A user can make a world, explore its relief and water, run the clock, save it, and recover from an interrupted session.

Two decisions reduced future rework:

- `commons-wire` and `commons-persist` were staged as a separate, engine-neutral workspace. TCE-specific FlatBuffers schemas describe world messages and save sections.
- The web observer came first. It gives the kernel a real viewer and interaction loop before the Unreal client exists, while preserving the same transport boundary that Unreal will use.

The terrain work separated seeded world generation from simulation. A generated bed is fixed for the world's lifetime; later land changes must be recorded explicitly. That rule keeps saved terrain, generated maps and eventual Unreal reconstruction from becoming competing sources of truth.

## 2026-10-03 — M1: put people in the world

M1 added a founding band and then grew its behavior in small slices. People move on routes, satisfy needs, forage, hunt and fish, farm emmer, build huts, form families, have children, die, inherit and sometimes leave. Walking wears paths into the land. The observer can inspect a person's activity and decision receipt, send new families, run time ahead, and save and reload a world.

The first demographic and economic loop made the project testable as a simulation rather than only as a landscape viewer. Development checks moved from terrain constraints to population survival, food and water access, household activity, fields and ten-year runs. The M1 video and screenshots are in [`assets/m1/`](../../assets/m1/); they show the web build, not Unreal.

Several practical modeling boundaries were made explicit: agents are represented by tables and stable IDs rather than an engine-specific ECS; trips represent movement over time; activity decisions retain their reasons; the chronicle holds durable events; and frequently changing decision receipts are bounded rather than kept forever.

## 2026-10-03 — M2 groundwork: define a portable kernel host boundary

The kernel was packaged behind a small, versioned C interface (`civ-ffi`) so a future Unreal plugin can load it without pulling simulation code into the engine. The same kernel builds as `civ-host` for headless use. C ABI frames follow the same envelope and schema as WebSocket frames; buffers are caller-owned, ordered events are polled, and replaceable snapshots can be copied independently.

This was initially **kernel groundwork**. The subsequent M2 Windows implementation added the EngineBridge plugin, runtime terrain, renderer, HUD and packaged client; see the [M2 acceptance record](../../demos/m2/README.md).

## 2026-10-04 — M3a: build an economy around household production

M3 was divided into M3a (village economy), M3b (knowledge and buildings), and M3c (seasons and time). M3a introduced explicit goods and recipes, tools that wear, practical skills, an accounting ledger, exchange at posted terms, firms and hired work, property regimes, leases and wealth measures. The observer gained market, workshop, land-tenure and wealth views.

The key engineering decision was to separate economic behavior from accounting invariants. People may make limited choices, but every unit of goods must still have a recorded source and destination. A money good is inferred from what settles the most payments; it is not a preselected game rule. Property regimes affect who holds and leases fields, while the simulation records actual field users and transfers.

The project recorded a meaningful limitation rather than hiding it: large villages can be created and run at full detail, but the early farming model does not yet support them through a bad harvest. Smoke runs showed large-band famine and departure. That finding became a time-boxed development nudge for M3c farming rather than a claim that the model is realistic or complete. Detailed observations live in §9 of [`PROJECT_PLAN.md`](../../PROJECT_PLAN.md).

## 2026-10-04 — M3b: carry knowledge and building state through a settlement

M3b through slice P added knowledge to individual people, learning from household work and teachers, discoveries, and techniques that gate activities. A technique can be introduced by the observer; it can also disappear from a settlement when its last knower is gone.

The hut grammar was extended with frame-building programs and derived spaces, storage and work areas. Households can choose among homes they know how to build; they can build granaries and workshops when the relevant technique and means allow. Buildings acquire part quality, wear by exposure, leak, receive upkeep and can fail under load. Settlements retain a fading record of failures; later frame structures can be sized more strongly in response.

On the `main` tree of 2026-10-04 (`fad23fa`), from which this journal was first written, slice Q had begun only with deterministic placement of deposit bodies in `civ-land`. Slices Q and R were completed on the development branch, with the M3b demo, by 2026-10-05; the next entry records them.

## 2026-10-05 — M3b slices Q and R: the ground people change, style, and the M3b demo

**Starting point:** the `main` tree at `fad23fa` (2026-10-04): slices M–P implemented and slice Q begun with deposit placement in `civ-land` (saves schema 18, wire 1.18, content API 17). Slice Q's five steps landed on 2026-10-04; slice R and the demo followed on 2026-10-05.

**Goal:** complete slice Q (deposits found by passing or digging, the god tool *place a deposit*, plot levelling, clay pits and quarries, clay crafts) and slice R (style with prestige copying), then run the milestone's demo.

**Implementation:**

- Every world lays down deposit bodies of clay, stone and flint from its seed once its founding band has arrived ([`civ-land/src/deposits.rs`](../../kernel/crates/civ-land/src/deposits.rs)). A village finds a body that shows at the surface when one of its people walks within 50 m of its edge, and a buried one when a levelled plot's cut reaches it. The observer can lay one down.
- Households level sloping plots by cut and fill, dig clay pits, stone quarries and flint pits with spoil heaps beside them, and dig each building's daub from a pit beside its plot ([`civ-land/src/earth.rs`](../../kernel/crates/civ-land/src/earth.rs), [`civ-agents/src/population/digging.rs`](../../kernel/crates/civ-agents/src/population/digging.rs)). Each earthwork is a record, and its changes to the ground are kept in tiles beside the generated bed.
- Clay crafts: pottery, 35 kg storage pots that keep food under a roof as a raised floor does, and a clay oven that bakes only once whole.
- Each household builds to its own taste in roof pitch, wall height to the eaves and overhang, moved once a year toward the new buildings its village admires ([`civ-agents/src/style.rs`](../../kernel/crates/civ-agents/src/style.rs), [`civ-agents/src/population/taste.rs`](../../kernel/crates/civ-agents/src/population/taste.rs)). The observer reads how each building was built and which it followed. `civ-host run --introduce` brings a technique to a founder as a world begins.

**Decision:** [ADR-0010](../../decisions/0010-ground-people-change.md): deposits are bodies with finite inventories, knowledge of a deposit belongs to a settlement, earthworks are records, the generated bed is never rewritten, and walking and water stay on the generated ground in M3b. Cob walls were deferred to a later mass-wall grammar. Style followed [ADR-0009](../../decisions/0009-building-components.md) §7, its rates inside research 11-02's test priors (`alpha` 0.1, `prestige_most` 3, innovation 1 %). Smokes forced two corrections: a part rebuilt after it gave way is made anew, and pots keep only what lies under a roof (NUDGE: storage pots).

**Evidence:**

- Every completed ten-year smoke of the two slices passed all ten worlds. The clay-pit step's first smoke was stopped at its fourth coast world: pots were reckoned to keep grain lying in the open, households spent their hours making them, and two of nine went without a roof from year 2 to year 6. Pots were changed before the recorded run.
- Slice Q's first smoke passed, but coast 2's buildings gave way 46 times, killing 6: rafters that gave way were rebuilt as poorly as before. With rebuilt parts made anew, one building gave way across all ten worlds.
- After the oven step, every village had daub pits, five dug 1.3 to 42 t at deposits, and six kept ten or more people (237 people in the ten worlds).
- The demo lived river-valley seeds 2, 4 and 5 (bands of 40 on 768-cell maps) 25 years each, the observer bringing jointed framing to one founder. Drying and smoking was found once in 75 village-years and lost the same year. Framing passed only to children at home, was never practised, and died with its last knower in all three. No village built a frame, so no loft was loaded; slice P's test shows loft failure and over-building. All 16 buildings begun after the first year followed an admired one. All three villages grew to 52–59 people, then emptied within a year.
- M3b closed at saves schema 22, wire 1.22 and content API 22.

**Open:** NUDGEs record that no village builds a frame and that villages of about 55 leave together. The same day a time-boxed probe of river valley 1 left its falling yields unexplained. Then, designing M3c, a recomputation of the kernel's climate draws (a check outside the repository) lined each seed's low years up with every village failure the log recorded: the yearly climate factor was keyed by seed and year, without the landscape, and households met those fixed lean years with thin reserves.

## 2026-10-05 — M3c design: speeds, the dashboard, weather and soil

**Starting point:** M3b complete (`aff6dcc`). The yearly climate factor, which scaled every harvest and the wild plants, was drawn from `[seed, climate, year]`, so both landscapes of a seed lived through the same lean years in every run (seed 1: 0.71 in year 5 and 0.42 in year 7; seed 4: five lean years running, in years 6 to 10). A band of 40 lived a simulated year in about 14 s, so fifty-year runs of five worlds would take hours.

**Goal:** plan M3c, Seasons and time: weather and seasons, soils and fertility, an Accelerated mode with a consistency test, and plan §4.7's dashboard of five worlds over fifty years. Its demo is a dry and a wet year in one village, then fifty Accelerated years that pass the dashboard.

**Implementation:** design only (`8a14ca6`), drawing on twelve research reports: [ADR-0011](../../decisions/0011-execution-modes.md), [ADR-0012](../../decisions/0012-weather-and-soil.md) and five slices in [plan §7](../../PROJECT_PLAN.md#7-milestones): S (speed and the day step), T (the dashboard), U (weather and seasons), V (soils and fertility) and W (Accelerated mode in earnest, tuning and the demo).

**Decision:**

- Order: speed first, so long runs are affordable; the dashboard second, so a baseline is logged before anything is tuned; then weather, which fixes the keying; then soils, which need the water balance; then tuning and the demo.
- ADR-0011 keeps one authoritative model at every speed. Accelerated mode (60×, 600×, Max) lives a day at a time through the same events and decisions, and stops, publishes, saves and switches mode only at midnight. Approximations must be declared, switchable in tests and covered by a statistical test. Gate A (exact equivalence) runs on every push and Gate B (statistical, its tolerances fixed before results are seen) nightly; plan §4.4's "statistically in one daily step" was amended to match. Rejected: a statistical day budget (about 3–10× faster, but a second rule set for every behaviour in M4–M8) and Detailed mode alone, unpaced (1.3–2×, short of the budgets).
- ADR-0012 draws weather daily from `[seed, weather, landscape, day]`, lets each field's water set its harvest, keeps two pools of soil nitrogen per field (slice V), and lets people plan only from what they can see. Villages may then fail in other years, or more often; the weather is never tuned to save them.
- Ditches and farm terraces moved to M6. The dashboard grades the Gini of goods amber from 0.1 to 0.3 for hoe farmers (research 08-14 §3.1 gives 0.27 ± 0.03 for horticultural populations).

**Evidence:** no run; design inputs only. A kernel profile behind ADR-0011 put about 93 % of the time in `Population::decide`, rebuilding household and settlement facts at every decision. The climate-factor recomputation is recorded in [plan §9](../../PROJECT_PLAN.md#9-decisions-log) (*Villages fail in their seed's bad years*).

**Open:** Gate B arrives with the first approximation, in slice W. M8's 50,000 agents may need statistical samplers, one subsystem at a time.

## 2026-10-05 — M3c slice S: exact speed work, saves 23 and the Accelerated speeds

**Starting point:** the M3c design (`8a14ca6`), on M3b's saves schema 22 and wire 1.22.

**Goal:** make long runs cheaper without changing any history, add the Accelerated speeds, and show both exact (Gate A).

**Implementation:**

- Exact speed work (`52a829d`): the population's indexes and caches use the engine's fast hasher; an activity's tools are listed without allocating; the search over gathering places stops once no farther place could beat the best found; and the travel field skips cells already final ([`civ-world/src/nav.rs`](../../kernel/crates/civ-world/src/nav.rs)).
- Saves schema 23 (`21397ef`) keeps worn ground exactly, each tile at its own day, with the routing view people plan on ([`civ-land/src/paths.rs`](../../kernel/crates/civ-land/src/paths.rs)). Before, a world saved, loaded and lived on parted within a day from one lived straight through.
- The day step (`ea3d628`): an advance stops after the boundaries of the minute it stops at and before that minute's events. At 60×, 600× and Max the host lives whole days; the clock stops, publishes and saves only at midnight, where a change of mode takes effect. Wire 1.23 carries the clock's mode and an infinite speed, and the observer offers six speeds.

**Decision:** exactness first ([ADR-0011](../../decisions/0011-execution-modes.md) §4): no approximation is declared yet, so a day lived at Max is exactly a day lived by the minute. A test that failed one run in 24 was run over sixty worlds with fixed identities (a new test hook, `Sim::create_for_tests`): worn daub was mended in 32 to 66 days, because mending waits for spring's fieldwork by design. The test now allows 120 days; the behaviour is unchanged.

**Evidence:**

- From one save each (seed 2 with 40 people over 90 days, seed 4 with 125 people over 60), every save section came out byte for byte as before, at 11.1 s a simulated year against 14.9 s, and 30.9 s against 37.6 s.
- Gate A's tests ([`civ-sim/tests/modes.rs`](../../kernel/crates/civ-sim/tests/modes.rs)): a world saved at a midnight, loaded and lived 29 more days ends in the same bytes as one lived straight through; thirty days lived at once, a day at a time or cut every 433 minutes end the same; three days at 10×, ten at Max and three at 10× end where sixteen at 10× do; and a world saved at an Accelerated midnight lives on as if never saved.

**Open:** Max is only as fast as the machine: about 11 s a simulated year for a band of 40 where it was measured. Accelerated frames show nobody on a trip. A world loaded within a month of its making shows no trails until its first survey.

## 2026-10-05 — M3c slice T: the fifty-year dashboard and its baseline

**Starting point:** slice S (`ea3d628`; saves schema 23, wire 1.23): a day lived at Max is exactly a day lived by the minute.

**Goal:** plan §4.7's sanity dashboard of five worlds over fifty years, and a baseline logged before anything is tuned.

**Implementation:** `civ-host dashboard` (`3dbc311`, [`civ-host/src/dashboard.rs`](../../kernel/crates/civ-host/src/dashboard.rs)) lives five river-valley worlds (seeds 1 to 5, the content's property regimes in turn, 1,024-cell maps) fifty years each, four at a time on four cores: the first month by the minute with the smoke's checks, then a day at a time at Max. Each year's end runs the checks every long run makes, now shared with the smoke (`smoke::LongRun`), and any failed check fails the dashboard. It grades population, food prices, the Gini of goods, firm sizes and failures of lived-in buildings; settlement sizes, crime, epidemics and regime labels are grey with their reasons and never count as passes. It writes a JSON report (`--json`) and keeps decade-end saves (`--keep-saves`). A nightly job in [`nightly.yml`](../../.github/workflows/nightly.yml) runs it and keeps the report.

**Decision:** thresholds only, most of them tuning values: at least 3 of 5 worlds keep 10 people at the end, and no band grows beyond max(3, 1.05^y) times its founders by year y; at most 2 failures of lived-in buildings per 1,000 lived building-years (research 11-06 §2.4's top scenario doubled); the Gini of goods amber from 0.1 to 0.3, as hoe farmers may be. Five worlds and fifty years are fixed, and a failing run is not rerun until it passes. The run is too long for pull requests until Accelerated mode is faster than Detailed.

**Evidence:** the baseline (slice T's build, still with the yearly climate factor) took 44 minutes on four cores and FAILED on two rows.

- **Population, red:** two of five worlds kept ten people, both under village fields: seed 2 (59, 46, 56, 52 and 48 people at years 10 to 50) and seed 4 (45, 49, 60, 72 and 78). The household-field worlds fell in their seeds' lean years, seed 1 to 2 people in year 6, seed 5 to 5 in year 13 and seed 3 to 9 in year 13, and lived on as 4 to 11 people. That both survivors are under village fields is confounded with their seeds.
- **Structural failures, red:** 4 failures of lived-in buildings in 1,846 lived building-years, 2.17 per 1,000 against at most 2. Buildings nobody lived in gave way 64 times.
- Food prices and firm sizes were green; the Gini was amber (0.27 in seed 2, 0.33 in seed 4); settlement sizes, crime, epidemics and regimes were grey.

**Open:** nothing was tuned against the baseline: weather (slice U) changes which years are lean, and soils (V) and the household view (W) come before any tuning. The statistical consistency test (Gate B) comes with the first approximation, in slice W.

## 2026-10-07 — M3c slice U: weather, the field's water, workable days and what the weather does

**Starting point:** slices S and T (saves schema 23, wire 1.23, content API 22), with a dashboard baseline that failed under the yearly climate factor. The steps below landed from 2026-10-05; the last four, wire 1.25, the weather in the chronicle, storms and snow on roofs and grain asks that answer stores, on 2026-10-07.

**Goal:** replace the yearly climate factor with a daily weather series per landscape that drives harvests, wild plant food, field work and wear, and show it in the observer ([ADR-0012](../../decisions/0012-weather-and-soil.md)).

**Implementation:**

- Weather in the kernel (`9ac14ab`; saves schema 24, content API 23): one daily series per world from `[seed, weather, landscape, day]` ([`civ-land/src/weather.rs`](../../kernel/crates/civ-land/src/weather.rs)). Each growing field keeps a root-zone water balance, and its harvest scales by 1 − 1.15 × (1 − water had ÷ needed), divided by the landscape's long-run mean, which is derived when a world is made or loaded and never saved. Wild plant food follows the soil water. `civ-host weather` replays a world's weather ([`civ-host/src/weather.rs`](../../kernel/crates/civ-host/src/weather.rs)).
- Wire 1.24 (`b428552`): today's weather on the clock, a `GetWeather` query behind a panel of months and years against the usual ([`web/src/weather.ts`](../../web/src/weather.ts)), and each field's water.
- A fix (`8ec687a`): a household whose axe wore out with no timber in store could never make another. [`cut_rods`](../../content/core/activity/cut_rods.toml) lets households without an axe cut thin rods and saplings with a flint flake or by hand, at a fifth of an axe's rate.
- Workable days and the farmers' view (`e98b0b8`, content API 24; narrowed in `04591f7`): snow lying, 5 mm or more of rain or snow in the day, or a daily mean below freezing keeps people from breaking, preparing and sowing ground ([`civ-agents/src/farm.rs`](../../kernel/crates/civ-agents/src/farm.rs)). Households plan spring work on the window's days that can usually be worked (81 % in the valley, 76 % on the coast), at a peak's longer hours, and judge a growing crop by its water so far.
- Wear by wetness (`7211261`): thatch, daub and the feet of posts wear as wet as each month was against its usual, from a quarter to three times the authored rate ([`civ-agents/src/condition.rs`](../../kernel/crates/civ-agents/src/condition.rs)).
- Wire 1.25 (`5bdef9c`): the kernel reports the snow line, and the observer shades the map's land for the season, a dry spell and snow ([`web/src/map/shade.ts`](../../web/src/map/shade.ts)). The tints are the observer's; the kernel supplies the month, the soil water and the snow line.
- The weather in the chronicle (`8f4ac31`, saves schema 25): on the first of each month the chronicle notes, in the kernel's words, a month whose rain and snow reached twice its usual or fell to a quarter of it, or whose mean was 3 °C or more from its normal; on the first of May a winter whose snow lay on 1.75 times its usual days or on a quarter of them; and on the first of January a year with 1.3 times its usual rain and snow or 0.7 of it ([`civ-land/src/weather.rs`](../../kernel/crates/civ-land/src/weather.rs)). `civ-host weather` lists the same notes for a seed.
- Storms and snow on roofs (content API 25): the monthly draw for each settlement that stood in for weather is retired. Once a month a storm crosses the world's landscape, one draw from the weather's key on one day of the month, log-normal about 0.25 kPa on a roof's plan (the stand-in's figures, now wind alone); and each roof carries the snow lying at its building's height, of which it keeps 0.8 when pitched at 30° or less, falling to none at 60° (tuning values; [`civ-agents/src/population/loads.rs`](../../kernel/crates/civ-agents/src/population/loads.rs)). A roof that gives way under more snow than storm is told of as giving way "under snow".
- Grain asks that answer stores (content API 26): a household's ask for food is its cost and margin times exp(−0.5 × s), `s` the years of its own need it can spare, at most one (research 08-04 §1.2: modest inventory feedback; the 0.5 a tuning value), so asks fall as good harvests fill the stores and rise after lean ones ([`civ-agents/src/population/market.rs`](../../kernel/crates/civ-agents/src/population/market.rs)).

**Decision:** dividing by the long-run mean keeps the content's yield as the average year's, so year-to-year variance is not counted twice. People see only the season so far, never future draws. Workable days first held back all field work out of doors; after the failed smoke below, a probe found that holding back weeding and reaping did most of the harm, and the model has no wet grain to make a wet harvest day cost more than the time lost, so only work that turns the soil now waits. In the first build, planning spring work at ordinary hours made coast 4's households leave in year 3 under both identities probed, so plans count on peak hours (10 a day against 6, research 04-02 §2.4; NUDGE). Emmer's authored loss for late sowing is now counted twice in part (NUDGE), left for slice W's tuning. The chronicle says what the weather was, never what it did (research 15-02 §1.2), and judges snow by the whole winter, as in deep winter snow lies all month or hardly at all.

**Evidence:**

- 500 years of the valley's weather: 803 mm a year (CV 0.22) on 139 wet days, and a harvest factor of mean 1.01 and CV 0.22 (research 08-02 §7.3: 0.20–0.35), below 0.8 in 21 % of years and below 0.6 in 3.6 % (the retired factor: 21 % and 5.5 %).
- Ten-year smoke at the weather commit: 9 of 10 worlds passed. Coast 4 failed the roof check, two of its households roofless from year 2, which a probe traced to the axe; after the fix, coast 4 roofed all nine households in its first year under both identities probed.
- Ten-year smoke at the workable-days commit: FAILED. River valley 4 sowed no field in its first 30 days (snow lay on its valley floor on 65 days of its first year), only three bands kept ten people against eight in the weather commit's smoke, and CI's month-long smoke failed on river valley 4 too.
- With workable days narrowed, all ten passed, at the edge: 5 of 10 bands kept ten people, the fewest the check allows. Coast 3, coast 5, river valley 3 and river valley 5 died out and river valley 1 ended with 3: 202 people in the ten worlds against 263 before workable days. The smoke's first-month check now asks for a sown field only where the ground could be worked on at least 15 of the first 30 days, 3 of them in the sowing window (`smoke::WORKABLE_DAYS`); river valley 4 had 11.
- Wear by wetness: over 300 years of the valley a year's wear runs from 0.59 to 1.65 of an average year's (0.51 to 1.71 on the coast).
- The chronicle's weather: over 500 years of the valley, 543 months (9 %), 69 winters (14 %) and 83 years (17 %) stood out, about 1.4 entries a year.
- Storms and snow on roofs: the year's deepest snow on the valley floor holds a median 33 mm of water and 108 mm one year in a hundred, so a hut's roof carries about 0.1 to 0.4 kPa of snow. The ten-year smoke passed all ten worlds, again with 5 of 10 bands keeping ten people (227 people in the ten worlds); two buildings gave way, killing nobody, against one before.
- Grain asks: in a probe of river valley 2 (two fixed identities, eight years) the ask stood at 1.845 hours a kg after every harvest without the term; with it, it fell from about 1.8 to 1.12 as good harvests filled the stores and, under one identity, rose after the leaner harvests of years 4 and 8. The ten-year smoke passed all ten worlds; grain was asked 6 to 16 log points more before the harvest than after, against 3 to 4 before (research 16-01 §2.2: 17-61 where markets also carry credit and risk).

**Open:** slice U is complete. The dashboard has not been run since its baseline, so how the weather moves its rows (population, the failures of lived-in buildings, food prices) is not yet measured. Survival stays at the edge: in every ten-year smoke of the slice's later steps, 5 of 10 bands kept ten people. Workable days cost the most fragile worlds. Per [plan §9](../../PROJECT_PLAN.md#9-decisions-log), survival is the dashboard's to answer: households still plan their fields on the content's yield rather than on what their fields have given, which slice V's field records change, and slice W tunes. The log records no dashboard run since the baseline.

## 2026-10-07 — M3c slice V: the soil remembers, households plan from their fields, and middens

**Starting point:** slice U complete (saves schema 25, wire 1.25, content API 26). Survival at the edge: in slice U's later ten-year smokes 5 of 10 bands kept ten people, the fewest the check allows, and `main`'s nightly fifty-year dashboard failed its population row.

**Goal:** soils and fertility ([ADR-0012](../../decisions/0012-weather-and-soil.md) §3-4): each field keeps its soil and its record, a harvest is the least of what water and soil allow, and households plan from expected yields, rest fields they can spare, break ground outside the sowing season and break long-rested fields again; middens, and manuring as a technique.

**Implementation:**

- The soil (`f51f1d3`; saves schema 26, content API 27): two pools of organic nitrogen per field, humus at 0.02 a year and fresh organic matter at 0.3 (RothC's base rates; research 03-04 §2.5), turned each first of January into the year's supply with 15 kg/ha from the air ([`civ-land/src/soil.rs`](../../kernel/crates/civ-land/src/soil.rs)). A crop takes up 0.6 of it, emmer 0.035 kg for each kg of grain; a harvest is the least of the season's and the soil's allowance (03-04 §5.2); grain and straw carried home take their nitrogen off, the rest returns; a field unsown a year grows its wild cover, which brings each pool back toward native ground's. Each field keeps its last eight harvests and what held each back. `civ-host run` reports them.
- Planning from the fields (`269edf3`, content API 28): expected yields from each field's last harvests, need as grain, the best fields cropped and the rest rested, new ground broken out of season, and ground left unsown three whole years grown over and broken again ([`civ-agents/src/farm.rs`](../../kernel/crates/civ-agents/src/farm.rs), [`civ-land/src/fields.rs`](../../kernel/crates/civ-land/src/fields.rs)).
- Middens and manuring (saves schema 27, content API 29): each household's midden grows with its members (0.5 kg a person a day holding 1 kg of nitrogen a year, below what their grain holds; research 12-02 §2.3) and wastes at a one-year half-life. Founders bring `core:technique/manuring` (07-04 §4.4), which gates carrying it in 25 kg loads to fields that have given less than new ground of their kind, the nearest first; a tenth of its nitrogen reaches the year's crop and the rest the pools (03-04 §2.3). The observer tells each field's last harvest and whether its soil held it back.

**Decision:** the model is mass-balanced and its tests check it: nothing makes nitrogen, so continuous cropping falls over decades toward what the air keeps (about 260 kg/ha), never to nothing (03-04 §4.1). People see records, never stocks. Native ground allows about 1,660 kg/ha, so the soil holds nothing back in a new village's first years and matters over decades, as the research's long experiments do. Nothing about outcomes was tuned: the second step implements the plan's own households.

**Evidence:**

- The soil's step: a ten-year smoke FAILED by one band (4 of 9 bands kept ten people; river valley 1 failed its first month on firewood). Neither was the soil's: nothing in the first month touches it, river valley 1's first month passed in eight more runs, and ten years of coast 1 and river valley 5 gave no harvest held back by the soil. CI's month-long smoke passed.
- Planning from the fields: the ten-year smoke passed all ten worlds and all ten bands kept ten people (468 people against 215 to 227 in slice U's smokes). Breaking in the autumn freed the spring: households held and cropped more ground (river valley 5: 115 fields in year 10, about 0.48 ha a person), grain about 20 to 35 % above need. The soil began to tell: supply at 77 % of native ground's by year 10, and 4 harvests held back by it in year 9. Three buildings gave way, each killing one, against one or two before.

**Open:** the fifty-year dashboard with soils: it shows whether the larger villages stay within the population row's growth bound, and how the soil's drawdown and the failures of loaded buildings move over fifty years.

## 2026-10-07 — M3c slice W: Accelerated mode's approximations and Gate B

**Starting point:** slice V complete (saves schema 27, content API 29). A day at Max was exactly a day by the minute, so the fifty-year dashboard took 33 to 76 minutes a world.

**Goal:** Accelerated in earnest ([ADR-0011](../../decisions/0011-execution-modes.md) §4-5): the household view and leisure blocks, switchable, under the statistical consistency test (Gate B).

**Implementation:**

- A profile of a village lived twenty years (65 people, 1024 cells) found most of the time outside the household's own choices. Rebuilding a settlement's walking times, a Dijkstra over the whole map, took 24 %, planning routes 12 %, the day's expected yields 8.5 %, the best purchase 8 %. The exact part: the monthly refresh of walking times now reuses them when the paths' survey and the hearth are unchanged (6 % faster, every digest unchanged).
- `Approximations` in `Ctx`, on in Accelerated mode, each switchable (`Sim::set_approximations`) ([`civ-agents/src/population.rs`](../../kernel/crates/civ-agents/src/population.rs)). The household view keeps its options' cells from a household's first decision after midnight until midnight or its own consequential step. Leisure blocks run a geometric number of sessions ([`decide::leisure_block`](../../kernel/crates/civ-agents/src/decide.rs)), cut at the next turn of the day; one that ends by a draw makes the next decision pass that leisure over.
- Gate B as `civ-host consistency` ([`civ-host/src/consistency.rs`](../../kernel/crates/civ-host/src/consistency.rs)). Two fixtures with fixed identities are each lived to 1 January of year 3. Five runs in each mode follow, each with a redrawn tie-break stream (`Sim::redraw_tiebreak_for_tests`), checked exactly as every long run is. Ten aggregates come from new time-use counters (`Population::time_use`, not saved) and the year's end. The nightly workflow runs it.

**Decision:** tolerances were fixed from a Detailed calibration before Accelerated mode was evaluated. Each is three standard errors of a difference of means at the larger fixture's spread, rounded up to a whole percent, with floors (PROJECT_PLAN §9).

**Evidence:**

- Gate B's first evaluation FAILED on walking (−12 % and −11.5 % against 9 %). Run one approximation at a time, it pointed at the first leisure blocks, which lasted until the next boundary: a choice made afresh after each block lengthened every run of the leisure first chosen, and people stayed home rather than at the hearth.
- Redrawn as the run Detailed mode would live, the blocks brought time use within 4 %, and Gate B passed: the largest differences were walking −4.4 % and the Gini of goods −5 %. No tolerance was widened.
- A twenty-year village lives about 23 % faster at Max than by the minute (44 against 57 ms a day); the household view gives about 20 % on its own, the blocks 15 %.

- Choices that lay claim to something (new ground, a building or workshop begun, goods to buy or ask for, paid work) refresh the household's view, so no member acts on a stale option (`8093d51`); Gate B still passed.
- The dashboard passed twice, in 50 and 32 minutes (76 at the slice before): four rows green and the Gini of goods amber. Failures of lived-in buildings came in at 1.10 and 1.53 per 1,000 building-years against 2, every one a hut roof in a storm, so the time-boxed tuning found nothing to tune. In the first run a village of 95 under village fields left together after a harvest 30 % short (a §9 NUDGE).
- The M3c demo: river valley seed 2's dry year 4 and wet year 5, three runs. In the dry year the harvest halved, grain stores fell by about a sixth and grain was asked at 1.36–1.42 hours a kilogram against 1.14–1.20; nobody went short. `web/e2e/m3c-demo.spec.ts` shows the village in the observer.

**Open:** walking times and routes, about a third of the time, are untouched; they are exact work to make cheaper. M4's 1,000–2,000 people need measuring before its design settles. M3c is complete.

## 2026-10-07 — M4 design: three parts, the polity, ties and standing

**Starting point:** M3c complete (`472b64d`). Settlements hold land but no goods; nobody holds an office or remembers anybody. A village under village fields left the valley together after a short harvest, at 95 people (plan §9 NUDGE). At Max, 1,000 people lived a simulated day in 653–811 ms, about four minutes a year, growing faster than the population.

**Goal:** plan M4, Councils, law and crime: 1,000–2,000 agents, notables and deliberation, constitution primitives, the law pipeline, crime and justice without courts, factions and unrest, and the god tools that touch people's minds. Its demo is five seeds from the same start, their regimes after forty years, and one law's full history.

**Implementation:** design only, from three research briefs (governance and law; crime and order; factions and unrest) drawn from about thirty reports. M4 is split into M4a (standing and the first council), M4b (crime and order) and M4c (factions and unrest). M4a has three slices in [plan §7](../../PROJECT_PLAN.md#7-milestones): X (scale), Y (ties and standing) and Z (the first council). Its two ADRs are [ADR-0013](../../decisions/0013-polity-offices-laws.md) (the polity, its offices and its laws) and [ADR-0014](../../decisions/0014-ties-standing-notables.md) (ties, standing and notables).

**Decision:**

- Every world starts from the same custom: a gathering of adults deciding by acclamation, where anyone may propose. Offices, laws and a common store arise only from proposals people back. No population threshold or timer creates an office, and no issue carries a weight toward a policy.
- Deliberation is one level of scored moves behind a `Deliberator` trait, not HTN (amends plan §4.2).
- Standing is the esteem other people's ties hold, by domain and audience. Ties are written only by recorded acts.
- Notables are a compute tier that grants nothing, checked against every adult deliberating.
- Labels are derived and never read.
- Leaving becomes a household's scored choice.

**Evidence:** a measurement, no code. At 1,000 people, a profile put 35 % of the time in route searches, partly because the route cache clears itself whole when full and monthly; 25 % in scoring candidates; 11 % in trade's search; and 5 % in checking every exposed deposit against every walk (plan §9, *Scale at 1,000 people*).

**Open:** whether 2,000 people fit a usable speed at Max is slice X's to show. M4b and M4c get their slices when the part before them is complete.

## 2026-10-08 — M4a slices X and Y: scale, ties and standing

**Starting point:** M4 designed (`705b7b0`). A year of 1,000 people at Max took about ten minutes; nobody remembered anybody.

**Goal:** slice X, make 1,000–2,000 people usable with exact speed work only; slice Y, ties written by recorded acts, standing summed from them, notables, and the observer's view of both.

**Implementation:**

- **Slice X (`ce69c6f` and the commit after).** Route searches keep Tobler's speeds per step, keep their scores side by side and read trail factors from a dense copy of the routing view. Deposits along a walk are ruled out by its box. A deal's costs are worked out only when an offer is worth pricing. The route cache keeps two generations.
- **Slice Y, first step (`b855172`).** `civ_agents::ties`: directed ties with familiarity, warmth, evidence by domain fading toward a prior, a balance of help and a reason. They are written at gifts, wages, rent, trades, learning and hearth company. Saves 28, content API 30.
- **Slice Y, second and third steps.** `civ_agents::standing`, worked out monthly and saved. The giver choice weighs regard. Wire 1.26 adds ties in the inspector and a Standing panel.

**Decision:** the hearth draws 15 % of its company from strangers and the rest from known faces. Weighting every face present let strangers fill every draw in a village of 1,000, and 227,070 ties were let go in 30 days. Influence ranks regard over all domains with warmth, not per domain.

**Evidence:**

- **Slice X:** every save section byte for byte as before over 30 days at 1,000 and 2,000 people. 1,674 to 1,354 ms a day, and 5,256 to 4,278.
- **A year of 1,000 people:** 485 s, against a goal of 120 (route searches remain most of the cost).
- **Ties without readers:** left every other section unchanged.
- **Bands of 40 after three years:** 31–34 ties a person, every adult esteemed by someone, three notables each.
- **Checks:** the smoke, Gate B and the end-to-end suite pass.

**Open:** a tighter route search bound changes ties between equally fast routes and waits for towns. The notables' gate comes with deliberation in slice Z. Gate B does not yet compare ties.

## 2026-10-08 — M4a slice Z, first step: the polity, its gathering and a common store

**Starting point:** slice Y done (`2571a66`). People remembered one another and settlements had notables, but no settlement could decide anything together.

**Goal:** ADR-0013's polity in its first form. Every world starts from one custom. A law is proposed only when someone weighs it worth proposing, a gathering decides it, people pay or do not, the store gives to those who ask, and the whole history is kept.

**Implementation:**

- `civ_agents::polity` (pure): the body as values (adults, a quorum share, acclamation), laws with their whole history, the forecast, stances, the chance of paying, and the `Deliberator` trait with a rule-based deliberator.
- `population::polity`: founding, the weekly review, proposals, the gathering decided at midnight, word going round, the levy at threshing and relief from the store.
- The `policy` content kind and the core pack's common store. The people profile's `[polity]`. A new behaviour, `attend`. Ledger channels `levy` and `relief`, with the polity as a holder. Chronicle entries for proposals and decisions. Saves 29, content API 31.

**Decisions:**

- The issue is a shortfall against the outlook: a household whose food will not last until its harvest, or a settlement that ran short. Three seeds lived five years without a settlement-wide shortage.
- A forecast is the change in the expected log of a household's year of food above subsistence, over an ordinary and a lean year. Pooling then helps those near the edge and costs those with plenty, and no issue weighs toward any policy.
- Being unable to pay (it would leave a household below subsistence) is recorded apart from keeping a levy back.

**Evidence:**

- **Three seeds over four years:** a twentieth passed in each, once after a fifth was turned down 1–18. Gatherings drew nearly every adult, and 5–43 % of the levy owed was kept back or unpayable.
- **Ten-year smoke:** all 10 worlds passed. Every village ended with a store at a twentieth, after 1–15 proposals, and four stores gave relief. Ria coast 5, which died out in year 4 before, kept 15 people.
- **Gate B:** passed. The coast fixture's Detailed runs spread more than when its tolerances were set (work ±0.27 h against ±0.15), cause not traced.
- **Tests:** an integration test proposes, gathers, decides and saves exactly. Another puts a law in force by hand, then sees the levy paid at threshing, every good accounted for, and asks answered from the store.
- **Checks:** the workspace tests and clippy pass.

**Second step, the government panel:**

- **What it shows:** `GetGovernment` (wire 1.27) carries each polity's custom, store and every law with its whole history, sentences rendered by the kernel. A Government panel shows it.
- **Evidence:** the end-to-end suite passes with a new government test.
- **Two findings:** in the one run whose stances were read in full, the law passed mostly on regard for its sponsor, and two worlds of one seed differ in their details because each draws its own identity.

**Third step, leaving weighed:**

- **What changed:** a household out of food and worn down still leaves only with no harvest near, but now at a chance scaled by what staying offers: its own food, its share of what neighbours could spare, and a common store it knows of, against the wait to its next harvest, and the year's food its fields should bring. The chance never exceeds the old one (content API 32).
- **Evidence:** a unit test of the weighing; the ten-year smoke passed. A coast village whose store held a few hundred kilograms still lost half its people in a poor year: there was little to wait on.

**Fourth step, the storekeeper:**

- **What changed:** an unkept store with food in it is an issue. A sponsor may propose the sheltered adult they regard most as its keeper, and the gathering decides as for any law. Under a keeper the store spoils as a roofed store and relief is asked at their home. When the keeper dies or leaves, the law lapses and a successor needs a new law (saves 30, wire 1.28, content API 33).
- **A deviation, recorded:** ADR-0013's general office (seats, removal, pay, powers) is not built; the first office is a law naming its holder.
- **Evidence:** an integration test puts a keeper law in force by hand, sees the store keep under the keeper's roof, moves the keeper's household away and sees the law lapse in the chronicle; the ten-year smoke passed with a keeper in every village and spoilage down from 32–40 % to 11–18 %; one coast run showed a keeper gone and a successor named; Gate B and the end-to-end suite passed.

**Found on the way:** the fifty-year dashboard failed one row, structural failures at 2.01 per 1,000 building-years against 2, within the spread of earlier runs (1.10–2.37). Its roof failures killed people where slice W's had killed nobody. A time-boxed probe showed the collapse rule unchanged: slice W's failures were mostly huts their households had left.

**Fifth step, labels:**

- **What changed:** a pure classifier works out what each polity would be called from its saved history: who may decide, what it decided in the last two years and how many came, whether one person's following carries what passes, its offices and whether one outlived its holder, and whether its levy is paid. It gives a name, modifiers, a confidence and reasons in words, shown in the Government panel (wire 1.29), the run report and the smoke. Nothing is saved.
- **Evidence:** table-driven tests over the classifier, including cases from the research (twice the people under the same institutions changes nothing; a body admitting a third of the adults is an oligarchy). An integration test labels a village every day on one copy of a save and not on another, and both end byte for byte the same. The end-to-end suite opens a label to its reasons.
- **Found on the way:** the first ten-year smoke labelled every village at the lowest confidence, because nothing had been decided in the last two years, and the classifier would have called a custom exercised years before "not yet exercised". Laws still in force now count as evidence that the procedure binds.

**Sixth step, the notables' gate:**

- **What changed:** the notables' tier became a run setting. With it, the notables and those something reached since the last review (a household running short, a gathering they came to, a law they learnt) weigh institutional moves; without it, every adult does. `civ-host notables` lives two fixture worlds three years, five times each way, and compares laws proposed, laws passed, offices filled and the share of food the polity moved, against tolerances fixed from a calibration with the tier. It runs nightly beside Gate B.
- **A failure, and its cause:** the first gate failed on offices filled (1.6 without the tier against 1.0 with it). The runs showed the tier changing who was named keeper, and with it whether the office had to pass to a successor. The tier had been built with only one of ADR-0014 §4's three ways a non-notable is reached. Built as the ADR specifies, recalibrated by the same rule, the gate passes. The cost of every adult deliberating at a village's size was nil.

**The M4a demo, and what it found:**

- **The demo:** river valley seed 2 lived five years twice from the command line and once in the observer (`web/e2e/m4a-demo.spec.ts`). In each run a gathering passed a common store at a twentieth in the lean weeks before the first harvest and named a keeper within a year; the levy was mostly paid; and in the dry year 4 the harvest halved, nobody went short, and the store gave no relief, because households' own stores carried them. The observer shows a law's whole history, the notables and the label with its reasons.
- **Found by the demo:** its first observer run voted 27 times on a fifth or a tenth before a twentieth passed, one sponsor proposing 14 of them; nobody learnt anything from a vote they had watched. Now one who came to a gathering expects no more support for the same proposal than they saw it get, for a year (content API 34). The wording of a self-nomination ("proposed themselves as keeper") was fixed too.

**M4a closed:** the fifty-year dashboard passed on the last build, four rows green and the Gini of goods amber; every world kept its band (77–94 people at year 50) and ended a council community whose storekeeper's office had outlived a holder. Carried forward: office pay and land tenure as a law, a general office primitive, slice X's speed goal, and word of a gathering spreading by mouth.

**Open:** whether a larger store would keep a village through a poor year is untested; villages chose a twentieth or a tenth. M4b, crime and order, is next.

## 2026-10-08 — M4b design, and slice AA: theft and what was seen

**Goal:** begin crime and order with the part every later slice stands on: taking as a person's choice, what happened kept apart from what people believe of it, and the first thing one household can owe another.

**Design:** from the M4 crime brief, its citations checked against the criminology, policing, justice and corruption reports. One ADR, [ADR-0015](../../decisions/0015-incidents-cases-obligations.md): incidents (the kernel's truth), cases (what a polity knows) and beliefs (what people know) are kept and saved apart, and no choice reads an incident; taking is a scored choice behind a moral filter; every sanction is an obligation. Four slices, AA to AD ([plan §7](../../PROJECT_PLAN.md#7-milestones)). The briefs are now kept in `docs/briefs/`.

**Slice AA, what changed:**

- **Taking is a choice.** Someone whose household is short may go to another household's home to take food, weighed like asking: the food a load would carry against the walk, their objection to taking, the chance they believe a taker runs of being seen and their regard for those they would take from. Above a moral filter it is not weighed at all. Each person's objection is drawn at birth and pulled toward their parents'; the chance of being seen moves with what they try and hear.
- **Arrival settles guardianship.** Someone old enough to stop them at home, or anyone they notice about, turns them back; a sleeper may wake; those they miss, and children, see them. One who turned back waits a while before trying again.
- **Truth and belief.** Every attempt is an incident only the kernel reads. People believe what they saw, were told or found missing, each belief with the witness it began with. A household finds a loss at midnight; who took travels by household and hearth, a witness telling those taken from unless they regard the taker more.
- **What follows.** A household refuses the asks of someone it believes took from it or from those it regards. One that learns who took may demand the food back; the taker's household pays from what it can spare, refuses, or leaves an arrear. The ledger gains `take` and `restitution`; the chronicle tells what was seen plainly; a Takings panel shows what happened beside what people believe.
- **Boundary:** saves schema 31, wire 1.30, content API 35.

**Found on the way:** the first lean-spell run had takers turn back only for a member at home, so evening takings were "seen" by most of the village from the hearth, and the same few people went back to a guarded store dozens of times a day. The policing report's guardianship rules (an offender notices and abandons, or changes their timing) and capable guardians fixed it; a fixed wait then put every retry at dawn or dusk, when households are up, so the wait is drawn.

**Evidence:** unit tests for the objection draw, the belief rules and the choices' points; an integration test of a well-fed village (no takings) and of a test's shared shortage (the moral filter holds, goods are conserved, beliefs trace to witnesses, a demand meant to be paid is paid, an exact save and load); the end-to-end suite reads the Takings panel. The ten-year smoke passed all 10 worlds: seven never tried to take, and on the coast one village saw five takings, each seen, demanded back and four of them paid. Gate B and the notables' gate passed.

**Open:** fed villages scarcely take; whether a lean year in a village of 1,000 makes takings common, or only attempts, is untested. Cases and their decision (AB) are next.

## 2026-10-08 — M4b slice AB: cases and their decision

**Goal:** give a village a way past a demand: a law against taking, a case brought before the gathering, a decision kept whole, and what a finding imposes as obligations, with exile.

**What changed:**

- **A law against taking.** A new policy template whose sanction bundles people propose: compensation to the household taken from and a fine to the common store, in days of the taker's household's food, and exile. Each household weighs it by what it knows: what it would recover of what it lost to takers it knows of, less what its own takers would owe at the chance it believes they are seen. Households taken from since the last review may propose it. So that nothing here reads what happened, a taker now knows what they took, and a household knows what it found missing or brought home.
- **Bringing a case.** Under such a law, known to the household's chooser, a household that learns who took from it chooses among letting it go, a demand and a case: what it would recover, times the chance it believes the gathering would find from its distinct witnesses, less the cost of bringing it. A household whose demand fails may bring a case after.
- **The hearing.** The gathering hears cases as it decides laws, and may be called for cases alone. Each who came stands by what they believe or the accounts told there, what their household stands to gain or lose, and their regard for each party; the body's rule decides, and the decision is kept whole and never repaired.
- **What a finding imposes.** Restitution, compensation and a fine to the store, obligations answered once and whole and paid from what the household can spare (`compensation` and `fine` channels); exile sends the one found from the valley, recorded as a leaving.
- **Boundary:** saves schema 32 (saves 31 still load), wire 1.31 (the case beside what happened and what people believe; a gathering's cases), content API 36.

**Found on the way:** the hearing first used the common store's forecast for each household's stake, which is flat below a year's subsistence, so in a lean spell nobody stood to gain or lose by a finding; it now counts days of food. The slice AA test failed about one run in 24 because a lean spell can pass 60 days without a single taking; both crime tests now set their situation explicitly. A first draft of the hearing's chronicle said a household was sent from the valley.

**Evidence:** unit tests for the bundle's words, the forecast's signs (those taken from gain, takers lose, exile weighs only on takers) and the content checks; an integration test that lives a law against taking through takings, cases, hearings, findings, exile and paying, with goods conserved and an exact save and load (12 runs of 12). 548 kernel tests, 130 web tests and the end-to-end suite (16 passed) pass. The ten-year smoke passed all 10 worlds three times; in the third, three coast villages passed a law against taking after a seen taking, and in two of them a case was brought, found and what it imposed paid. No world chose exile. Gate B and the notables' gate passed, the latter with M4a's figures.

**Open:** whether exile is ever chosen, and how often cases come where takings are common: fed villages scarcely take, and their takers are rarely seen. No office hears cases yet, labour-days wait for polity work, and refusing what a finding imposes has no sanction beyond its arrear until a watch exists (AC, next).

## 2026-10-08 — M4b slice AC: the watch and corruption v0

**Goal:** a village's own guard, built from what already exists: an office named by a law, a guardian who acts only where they stand, and the first corrupt act as a person's choice rather than a rate.

**What changed:**

- **The watch is an office.** A `keep_watch` law names its holder as the storekeeper's does; a household weighs it by a share of everything it found missing against as much of what its own takers took. A law now carries its template's kind, so offices are told apart without the catalog, and any office lapses when its holder dies or leaves.
- **Rounds are a choice.** The one named walks rounds of the settlement's homes at night, a stand at each, worth less with each round, until sleep wins. Standing there they are someone about: the guardianship of slice AA turns a taker back or makes them seen, and nothing else makes the watch work. Its rounds, hours and cases show in the Government panel.
- **What a watcher does with what they saw.** Once per taking: bring it before the gathering (or tell those taken from), say nothing, or ask the taker's household for food to say nothing, weighed against the watcher's objection to taking and the chance they believe they run of being found out. A household asked pays, or is brought before the gathering. A payment moves on a `bribe` channel; a quiet watcher tells nobody; what they chose shows only as truth.
- **Boundary:** saves schema 33, wire 1.32, content API 37.

**Found on the way:** a test watcher with no objection to taking also took, once their household had fed its hungry neighbours, and was found and exiled, ending the watch. A starving taker's household has nothing to pay with by the next midnight, and a watcher who has heard of many takings expects to be found out, so asking is rare even without objection.

**Evidence:** unit tests for the watch's words, forecast and content checks; integration tests that a watch walks its rounds within the night's limit, that a watcher chooses once and keeps quiet or brings a case accordingly, and that a payment moves on its channel with goods conserved (10 runs of 10). 553 kernel tests, 130 web tests and the end-to-end suite (16 passed) pass. The ten-year smoke passed all 10 worlds; one village named a watch, which walked about two hours a night for the decade and brought the one taking it saw before the gathering. Gate B and the notables' gate passed.

**Open:** whether a watch changes how often takers succeed: the smoke's villages take a few times a decade. Curfew, prohibitions, the dashboard's crime row and the M4b demo (AD) are next.

## 2026-10-08 — M4b slice AD: curfews, the crime row and the demo

**Goal:** close M4b: a prohibition in the law pipeline, plan §4.7's crime row graded by its direction, and the demo of a theft from the act to its end.

**What changed:**

- **Curfews.** A `curfew` policy people may propose against takings, at the hours its template offers. A household weighs it as a watch, at a smaller share of what it lost, less what keeping its grown members at home costs it. Under one in force, anyone who knows of it weighs keeping it against any option that would take them off their home's plot in its hours, with the levy's terms: custom, where they stood on it and their regard for its sponsor. The watch at its rounds and those at a gathering are exempt; there is no sanction, and the law counts its breaches, shown in the Government panel.
- **The crime row.** Every attempt to take records where the taker's household stood by food among its neighbours. The dashboard grades every attempt by that share, by direction only, with takings, those seen and cases beside it, ungraded; the smoke reports the share too.
- **The demo.** civ-sim's `theft_world` example sets a lean spell going (every other household loses its food) and lives it until a case has been found and settled; the M4b demo spec shows that village's takings, the case and the law. The Takings panel now keeps takings and seen attempts ahead of the many unseen attempts that turned back.
- **Boundary:** saves schema 34 (saves 33 still load), wire 1.33, content API 38.

**Found on the way:** closing a grove would be inert: fallen wood grows at a constant rate, and for game and fish no household keeps a record from which to forecast a closure, so closures are designed and not built. In the template's night hours nearly everyone is already at home asleep, so the curfew's test runs through a working day to see whether keeping it weighs. Lean spells mostly end without a case (one world in five or six), so the demo's example makes up to twelve worlds and says which it kept. A pre-existing flaky test claimed that every household keeps the seed for all its fields after the first harvest; since households may break ground for next year and rest some, the village's seed for the ground it cropped is the claim the model keeps, and the test now makes it.

**Evidence:** unit tests for the curfew's hours, being away from home, the content checks and the crime row's grading; integration tests that a known curfew keeps people in (175 samples away against 662 without) with breaches counted and an exact save and load, and that incidents carry the food measure (10 runs of 10). The kernel, web and end-to-end suites pass but for the flaky test. The ten-year smoke passed all 10 worlds: three coast villages passed a watch, a law against taking and a curfew; their takers' neighbours were richer in 0.73 of 42 attempts. The fifty-year dashboard's crime row was grey (no attempt in five valley worlds) and its structural failures red by chance (11 in 4,484 building-years). Gate B and the notables' gate passed.

**Open:** whether curfews change how often takers succeed, and the crime row's grade where the dashboard's worlds go hungry. M4c, factions and unrest, is next.

## 2026-10-08 — M4c design and slice AE: claims and grievances

**Goal:** design factions and unrest (M4c), and build its first slice: news that travels only by contact, and grievances people hold against the polity for what its acts cost them.

**Design:** from the M4 factions brief, its citations checked against the reputation, collective action, information flow, ideology, norms, revolutions and structural demography reports. Two ADRs: [ADR-0016](../../decisions/0016-grievances-claims-opinions.md) (social memory per person, sparse and sourced: grievances, shared claims with per-person hearing, opinion with anchors, god tools that touch only what can be perceived) and [ADR-0017](../../decisions/0017-factions-episodes-regime-change.md) (leader, regime and constitution told apart; factions as organizations with treasuries; attendance as a scored choice; seizure only by force or effective authority, with no roll). Six slices, AE to AJ ([plan §7](../../PROJECT_PLAN.md#7-milestones)).

**What changed:**

- **Word of mouth.** A gathering's call is a shared claim. Its sponsor, or whoever brought its cases, hears first; households tell their members at midnight and companions tell each other at the hearth, each by a keyed chance; only those who heard may come.
- **Grievances.** Each is held by one person against a party (the gathering, an office, a household), under a law whose terms it broke, with a harm in days of food, the part not yet made good, and an activation that fades and is raised only by reminders. They come from an empty store when short, a levy in a lean year that leaves a household short, a finding a household thinks wrong, a case not found or not heard, and a finding's obligation refused. Relief makes good what was held against the store; a grievance held keenly is told at the hearth.
- **The inspector** lists a person's grievances and what they have heard, with who told them, in the kernel's words.
- **Boundary:** saves schema 35 (saves 34 still load: every adult hears of a gathering already called), wire 1.34, content API 39.

**Found on the way:** the first levy grievance had no lean-year test, and the smoke showed nearly every adult in every world holding one: households rarely hold a year's food in store, so an ordinary levy counted as a wrong. The rule now needs a year the settlement's food ran short, as the polity's own issue test does. At the first `full_harm_days` (30) an empty store's harm was felt below the telling floor and could never be told; it is now 10. Draws about a gathering's call were keyed by the claim's number, which grievance claims moved; they are now keyed by the settlement and the day. News of laws and findings is not copied into claims: both already travel by contact in their own records.

**Evidence:** unit tests for claims, hearing, pruning and grievance activation; integration tests that only those who heard a gathering came and that word of it was passed on, that an empty store is held against the gathering by those who know its law and that relief makes it good, and that a levy is held against the gathering in a lean year (13 grievances) and not in an ordinary one (168 levies paid, none held); the inspector's words are read back from the wire. The kernel (563), web (136) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the schema check clean. The ten-year smoke passed all 10 worlds: 92-99 % of the members came on average and no gathering lacked a quorum; only the three hungry coast villages held grievances at the end (45 to 65 among 25 to 28 people). Gate B and the notables' gate passed.

**Open:** nothing acts on a grievance yet; whether larger villages, where word thins out, see gatherings fail for want of a quorum. Amending the custom (AF) is next.

## 2026-10-08 — M4c slice AF: amending the custom

**Goal:** let a village change who decides by its own procedure, and keep the record that says it was an amendment.

**What changed:**

- **Amendable bodies.** Membership (every adult, each household's elder, or landholders), the share who must come and the rule (more for, or two-thirds) are values a content template offers, one change at a time.
- **Who proposes, and why.** Only someone a gathering overruled within memory, or who holds a grievance against it, and only when the new rule would have decided what they saw in their household's favour: each decision is re-decided under the new body from the stances recorded there.
- **What it changes.** The present custom decides it. Once passed, only members come, stand and count; the custom keeps every version with the amendment that made it; the chronicle tells an amendment apart from a decision; the label reads the real share of adults the body admits; the Government panel lists the versions and how many may decide.
- **Boundary:** saves schema 36 (35 still loads), wire 1.35, content API 40.

**Found on the way:** with temperature 0.5 a softmax over four amendments of no gain would choose one about three times in five (worked out from the scores), and a village voted 24 to 0 for a landholders' custom that changed nothing; an amendment is now weighed only when it would have served the sponsor's household.

**Evidence:** unit tests for the two-thirds rule, the codes and the custom's history in words, and the content checks; integration tests that those a thin gathering overruled propose that the elders decide (one change, the one that would have passed what they backed), and that a passed amendment changes the body, its versions, who counts and the panel, with an exact save and load (seven runs of seven). The kernel (568), web (137) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the schema check clean. The ten-year smoke passed all 10 worlds and no village amended its custom: gatherings of about 50 are nearly unanimous. Gate B and the notables' gate passed.

**Open:** whether larger villages, with thinner gatherings, amend their customs; opinion, ideology and norms (AG) are next.

## 2026-10-08 — M4c slice AG, step one: opinion

**Goal:** give each person a view of the questions of the day that is their own, rooted in their household's lot, moved a little by the company they keep, and heard in what they say at a gathering.

**What changed:**

- **Positions.** A policy template may ask a question ("whether to keep a common store"); every adult holds a position on each, 0 against to 1 for, with a salience that is higher while a law of it is in force or before the gathering.
- **Anchors.** On the first of each month the forecast a sponsor would weigh is worked out for each household and question (now shared by the polity review and opinion), and each position is pulled toward what it makes of the policy with a two-year half-life.
- **Talk.** Companions at the hearth say where they stand now and then; a listener moves a little toward someone they regard, less the further apart they are, more when young (research 06-04's Friedkin–Johnsen priors). No negative influence yet.
- **Stances.** At a gathering, how far talk has moved someone from their household's lot weighs in their stance, and the law's record says when it did. The inspector shows where someone stands and what moved them.
- **Boundary:** saves schema 37 (36 still loads), wire 1.36, content API 41.

**Found on the way:** the first build told 14 to 36 positions a person a week, far above the report's 0.5; the chance was cut to 0.0015 and the smoke measured 0.46 to 1.85. With stances a little more spread, two worlds began amending the custom back and forth (51 and 8 amendments in ten years): slice AF's forecast had re-decided amendments, and decisions made under earlier customs, so each change gave the other side cause to undo it. It now counts only laws and cases decided under the present custom. The smoke's check of each law's body was also wrong about amended customs (it read today's body, and did not count a superseded amendment as passed); both fixed. The smoke also showed that grievances and hearing records of people who died or left are never let go: nothing acts on them, but they fill saves and the smoke's count. That is fixed separately, next.

**Evidence:** unit tests for anchoring, the pull, taking talk in and the position store; integration tests that adults hold positions anchored in their household's lot (one household, one anchor) and moved a little by talk, with an exact save and load, and that talk weighs in a stance and the record says so. The kernel (573), web (138) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the schema check clean. The ten-year smoke passed all 10 worlds: one village amended its custom once, to its elders, and none cycled; talk moved positions 0.003 to 0.007 from their anchors on average. Gate B and the notables' gate passed.

**Open:** norms, values and ideologies, the rest of slice AG.

## 2026-10-08 — M4c slice AG, step two: norms

**Goal:** turn the flat custom that "the gathering binds" into a norm each person holds their own way, and let what they believe of others come only from what others tell them.

**What changed:**

- **Norms are content.** A new kind, `norm`, names a prescription the kernel can act on; the core pack's says that what the gathering decides binds everyone.
- **Each person's state** (research 06-05): an endorsement drawn at birth and pulled toward the parents', a belief of how many households abide, and a threshold on that belief, so a principled few hold to it whatever others do and others follow the crowd.
- **What it does.** Paying a levy or keeping a curfew weighs the person's endorsement and how far others' doing it moves them, in place of the flat 1.5 points every payer weighed before.
- **What moves belief.** Only what companions at the hearth say their own household did at its last levy; a household that could not pay is not counted.
- **The inspector** says how far someone holds it, what they believe others do and whether that holds them to it.
- **Also:** grievances and hearing records of people who died or left are now let go (found by the opinion smoke).
- **Boundary:** saves schema 38 (37 still loads), wire 1.37, content API 42.

**Found on the way:** the slice AE fix went in with one line not formatted as `cargo fmt` wants; it is formatted in this step.

**Evidence:** unit tests for activation, the draws, learning and the season's count; integration tests that everyone holds a state drawn their own way, that companions' accounts move beliefs, with an exact save and load, and that a village that holds the norm and believes others pay pays a levy 0.91 of the time where one that does neither pays 0.59; content checks for the kind; the inspector's words in the web tests and the standing end-to-end spec. The kernel (580), web (139) and end-to-end (16, 6 demos skipped) suites pass, with clippy, the format check and the schema check clean. The ten-year smoke passed all 10 worlds: people believed 0.90 to 0.95 of households abide where 0.86 to 0.95 had paid, from 0.08 to 0.29 accounts a person a week; three villages amended their custom once each. Gate B and the notables' gate passed.

**Open:** values and ideologies, the rest of slice AG; the normative expectation and sanctions.

## 2026-10-08 — M4c slice AG, step three: values

**Goal:** let people weigh a law by more than what it does to their household's food, each by what they hold dear.

**What changed:**

- **Values are content.** A new kind, `value`; the core pack names three (research 06-04 §1.1): safety from want and harm, a household's say over what is its own, and giving back what was given or taken.
- **Each person** holds each between less than most and more than most, drawn at birth and like their parents', for life.
- **Templates say how a law bears** on each value (`[bears]`): a common store for safety and against a household's say, a curfew against a household's say.
- **Where it weighs:** in someone's anchor on a question, their stance at a gathering (the record says when it mattered) and how they weigh proposing a law. Nobody sees another's values.
- **States at midnight.** Everyone takes their values and norms the first midnight they are here: a three-day curfew test found that until 1 April nobody held the norm that the gathering binds, so a curfew weighed nothing in a world's first month.
- **The inspector** says what someone holds dear.
- **Boundary:** saves schema 39 (38 still loads), wire 1.38, content API 43.

**Evidence:** unit tests for the draw, heredity and points; integration tests that everyone holds each value their own way and that a village holding safety dear stands for a store nobody gains by (and against it when it does not), with the record's words and an exact save and load; content checks for the kind and for templates naming values that do not exist; the web tests and the standing end-to-end spec. The kernel (585), web (140) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds: values weighed in 24 to 54 % of stances. Gate B and the notables' gate passed.

**Open:** ideologies, the last of slice AG (below).

## 2026-10-08 — M4c slice AG, step four: ideologies

**Goal:** let people hold shared explanations of what goes wrong and what to do about it, carried from person to person, without the engine choosing which wins.

**What changed:**

- **Ideologies are content.** A new kind, `ideology` (research 06-04 §6.1): the problem it explains, how it tilts what its holders hold dear, the laws it proposes, its legitimacy story and how it travels. The core pack names three: common provision (food short; a store and a storekeeper), order kept by all (takings; a law against taking and a watch) and each household its own (being overruled; no program).
- **Holding one.** Some founders bring each; a child may take up a parent's; at the hearth a holder now and then speaks of one, and a listener takes it up by their trust in the teller and how well it fits what they hold dear, never when it runs against it (06-04 §1.4). The record keeps from whom.
- **What it does.** Its commitments weigh beside a holder's values on every law. Its program joins a holder's moves only when the problem it explains is before the village (06-04 §1.2). A law so proposed keeps its creed, and the Government panel says it was proposed "as one who holds to" it.
- **The inspector** lists what someone holds to, since when and from whom.
- **Boundary:** saves schema 40 (39 still loads, and everyone takes their start the next midnight), wire 1.39, content API 44.

**Two findings:** programs weighed with no problem present had holders proposing stores in villages never short of food (eleven tests broke), so programs now wait on their problem. Spreading by trust alone saturated villages, with every ideology held by 31 to 52 of about 50 people within ten years; the fit gate stopped that, and the adoption chance was calibrated to 0.3 (a design prior).

**Evidence:** unit tests for holdings, fit and the adoption chance; integration tests that founders bring ideologies and companions take them up from whom the record says, that a holder proposes what their ideology proposes and the law keeps its creed, and that a schema-39 save loads and its founders bring the same ideologies the next midnight; content checks for the kind and for unknown values and templates; the web tests and the standing end-to-end spec. The kernel (591), web (141) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds: each ideology held by 0 to 35 of 17 to 56 people; 15 of 29 laws were proposed by someone holding an ideology that names them, with 2 to 6 laws a village in ten years as before. The creed marks a law; it does not show the creed caused it. Gate B and the notables' gate passed.

**Slice AG is complete:** opinion, the norm that the gathering binds, values and ideologies. **Open:** slice AH, factions and episodes (ADR-0017; below).

## 2026-10-08 — M4c slice AH, step one: factions

**Goal:** let people who share a grievance organize, as their own choice, without the engine deciding who rebels or when.

**What changed:**

- **A faction** organizes those who hold grievances against one party, the gathering or an office (ADR-0017 §2; research 04-10 §1.1, §1.5). It has a founder, an organizer, members, a store on the ledger and a history.
- **Founding** needs a grievance felt keenly and the belief, from what someone has heard, that others they trust hold one against the same party too; never a count of angry people.
- **Joining, staying and leaving** are each adult's choice on a day of their own each month: their grievance, their regard for the organizer, how many of those they know belong and the dues, against a threshold of their own. Leaving needs the worth to fall well below it. Membership is kept apart from belief.
- **The store** takes dues from members' threshing up to a reserve (a new ledger channel, `dues`) and gives to a member's household short of food. The longest-standing member takes over when the organizer is gone; a faction with no members ends.
- **The inspector** says which faction someone belongs to and why; **the Government panel** lists each polity's factions.
- **Boundary:** saves schema 41 (40 still loads), wire 1.40, content API 45.

**Three findings:** unbounded dues piled up thousands of kilograms that were never given out (members' households were never short after joining), so dues now stop at a reserve; a founder's self-regard kept lone founders in factions nobody joined, and removing it made them found and quit monthly (117 foundings in one village), so a founder whose faction ended waits a year; and two coast villages that fell to 16 and 14 in one run were the draw of the world's life, not factions (the same seeds with fixed identities, factions on and off, ended within two people).

**Evidence:** unit tests for founding, belonging, the words of why someone belongs and memberships; integration tests that a shared grievance founds a faction others join for reasons the record keeps, that a member's household short of food is given from its store, and that a schema-40 save loads with no factions, each saving and loading exactly; the web tests and the standing end-to-end spec. The kernel (598), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds: factions formed only in the three hungry coast villages (one of 26 members in a village of 48). Gate B and the notables' gate passed.

**Open:** step two, petitions and assemblies with a demand the gathering decides; step three, refusals of a levy, damage and violence. A rare save-and-load test failure (about 1 run in 100) is narrowed to one unchosen option scoring differently after a reload, most likely a decision cache rebuilt on load; it stays open.

## 2026-10-08 — M4c slice AH, step two: petitions

**Goal:** give a faction a peaceful way to press its grievance, with coming a choice of each person's own and the answer the gathering's, never the engine's.

**What changed:**

- **Calling a petition:** at their monthly review a faction's organizer weighs calling one at the hearth once the faction has three members and nothing waits, by its members' grievance and how many of those the organizer knows belong, against a threshold of their own (ADR-0017 §3; research 09-04 §5.5, 09-05 §1.2).
- **The demand answers the party blamed** (04-10 §1.1): against the gathering, the common store at another share or none in place of the one in force; against an office, another holder in place of the one in it. A law may now name the law it replaces, and passing it supersedes that law.
- **Coming** is a scored activity for those who heard of it, on the evening it sits: their grievance, belonging or regard for the organizer, and how many of those they know belong, with free-riding for some (04-10 §1.4, §5.3).
- **The answer:** the organizer puts the demand to the gathering, which decides it as any law; for a new officeholder, regard for the one in office weighs against it, lowered by a grievance against them. A petition turned down is a new grievance to each who came (04-10 §3).
- **The Government panel** lists each polity's petitions in the kernel's words; the smoke reports them.
- **Boundary:** saves schema 42 (41 still loads), wire 1.41, content API 46.

**Two findings:** the first build let only factions against the gathering petition, and no petition was ever called, because every faction the smoke formed was against the storekeeper (an empty store is held against its keeper); the demand now follows the party blamed. Then petitioners came and abstained at the gathering (13 of one village's 15 petitions split one to one), because nothing in their stance held their grievance; a grievance against an office now lowers regard for its holder in that decision. Also fixed: a keeper no longer blames their own keeping.

**Evidence:** unit tests for coming, the stance between a holder and a replacement, and the words of a replacing law; integration tests that a faction against the gathering petitions it (43 heard of it and 26 came; the gathering ended the store's levy, 26 for and none against) and that one against the keeper petitions for another (the keeper defending their place), each saving and loading exactly, and that a schema-41 save loads; the web tests. The kernel (602), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds: petitions in two of the three coast villages with factions, all for another keeper (22 came to one, granted; 16 and 17 to two, one granted and one without a quorum). Gate B and the notables' gate passed.

**Open:** step three, refusals of a levy, damage and violence. The save-and-load flake from step one stays open.

## 2026-10-08 — M4c slice AH, step three: refusals of a levy

**Goal:** give a faction a second way to press its grievance where it cannot petition, without the engine deciding who resists.

**What changed:**

- **Calling a refusal:** where no petition is called, an organizer whose members blame the gathering or the store's keeper may call on them to keep back the store's levy together, openly, for a year (ADR-0017 §3; research 09-04 §5.5, 04-10 §1.9). It is worth what a petition is, less what the norms the organizer holds weigh for abiding by what the gathering decided, so a petition is always preferred where one can be called.
- **Joining** is each thresher's choice at their own threshing, for those who heard of it, with the same terms as coming to a petition; a law now counts levies kept back in a refusal apart from those kept back unannounced.
- **Word** of a refusal travels as a petition's does; the Government panel lists refusals and the smoke reports them.
- **Damage and violence move to slice AI.** Violence answers encounters (04-10 §1.8), and no one in these villages yet collects, disperses or represses; built now, it would never fire or would fire without cause.
- **Boundary:** saves schema 43 (42 still loads), wire 1.42, content API 47.

**Findings:** the first prior made a refusal cost twice what a petition does, and even with no norm held it could hardly ever be called; the cost is now a petition's, the norm being what sets them apart. One coast village ended between 16 and 49 people in the runs since keeper petitions began, against 46 to 53 before; lived from four fixed identities with petitions on and off, it ended alike (42 and 39, 45 and 45, 33 and 30, 17 and 17), so the spread is the identity's draw. One smoke run failed a coast world's first-month water check, the rare gap recorded before; nothing this step changed runs that early, and the rerun passed.

**Evidence:** an integration test in which a faction that petitioned lately calls a refusal and, at the harvest, 29 people keep back 355 kg under it, saving and loading exactly; a test that a schema-42 save loads; the web tests. The kernel (604), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds (on a second run; no refusal was called, five petitions were, all to replace a keeper). Gate B and the notables' gate passed.

**Slice AH is complete** for what these villages can do: factions, petitions and refusals of a levy. **Open:** slice AI (seizure and founding, with the first office of force, and damage and violence); AJ (god tools, the regimes row, the M4 demo). The save-and-load flake from step one stays open.

## 2026-10-08 — The save-and-load flake, found and fixed

**Goal:** find the rare failure (about 1 run in 100) of the tests that save a world, load it and check both go on alike.

**What was found:** living one test world forty days from 200 fixed identities reproduced it twice. Narrowed step by step: only the decision receipts differed; the choice was the same, its probability was not; the option that scored differently was breaking new ground, at another site. A household's candidate new ground was found once a day and kept in a cache the save does not hold, so a world lived straight on reused a site found before a neighbour marked out a field that day, while a loaded world found a fresh one.

**What changed:** the cached site is kept only while the land its search reads (fields, plots, earthworks, the homes it keeps clear of) is unchanged. A household also no longer holds to ground a neighbour's field has since covered. The cache of a household's planned building has the same shape; nothing showed it, and it is recorded in the plan rather than changed.

**Evidence:** 600 further identities (two seeds) continued alike, where two of the first 200 had not. The kernel suite (604) passes; the ten-year smoke passed all 10 worlds; Gate B and the notables' gate passed.

## 2026-10-08 — M4c slice AI, step one: a faction's revolt

**Goal:** let a faction take the deciding from the gathering outside its procedure, without a roll or a timer: the revolt holds only if people, and the officeholders above all, choose to stand with it.

**What changed:**

- **A program:** a faction whose members blame the gathering holds the body under which the decisions its members saw would have gone most their way (slice AF's test), of those the content's amendments offer; unlike an amendment it need not be one change away.
- **Calling a revolt:** where neither a petition nor a refusal can be called, its organizer may call on everyone to stand with that body, worth what a petition is less `revolt_cost` and the norms they hold (ADR-0017 §4).
- **Sides:** each adult who heard of it takes a side each day, with it, with the gathering or with neither, from their grievance, belonging or regard for the organizer and where those they know stood the day before, less the norms they hold and a cost for one the new body would leave out (research 04-10 §5.3, 09-11 §1.6, §2.5).
- **Holding:** once the keeper and the watch, and more adults than stand with the gathering, have stood with it seven days (09-11 §2.2), its body decides; the custom's history records a version taken, not amended, and the chronicle says so. It comes to nothing after 60 days or when its organizer or faction is gone.
- **Boundary:** saves schema 44 (43 still loads), wire 1.43 (revolts in the Government panel), content API 48.
- **Also fixed:** the plan's AJ entry, which the last plan edit had run into AI's text.

**Findings:** with `revolt_cost` 1.0 even a fully aggrieved organizer where no one held the norm could not call one (0.65 against a threshold of 0.78); it is now 0.75, above a refusal's 0.5. The first test village amended its custom by procedure before its faction's organizer reviewed, and the decision the faction minded no longer counted, so no revolt came: the legal route first. The test now uses an elders' custom, which no single amendment would have changed to the faction's good.

**Evidence:** integration tests that a revolt is called, every one of the 27 who heard of it stands with it and it holds a week later, the custom's new version naming who took it; that one whose time runs out comes to nothing; each saving and loading exactly; a test that a schema-43 save loads; the web tests. The kernel (607), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds with no revolt called (four petitions in three villages, all granted). Gate B and the notables' gate passed.

**Open:** steps two to four of slice AI (founding, a watch of several and coups, force and violence); slice AJ.

## 2026-10-08 — M4c slice AI, step two: founding

**Goal:** after a revolt, let the body that took the deciding weigh what it inherited, so a seizure ends in a bargain from the old constitution rather than a blank (ADR-0017 §5; research 09-11 §1.6).

**What changed:**

- **A founding window:** for `founding_days` (90, a design prior) after the custom is taken, while laws the old custom made are unweighed, a new issue, `founding`, is before the village, and every member of the new body deliberates at each weekly review.
- **Ending a law:** a new policy kind, `repeal` (content `core:policy/repeal`), opens an end to each inherited law: a store's levy at none, as a petition ends it, or any other law repealed. A repeal that passes is carried, a new law status, and the law it names is superseded.
- **Weighing an end:** each household weighs it as what the law, kept, would bring it, turned about, with what the law does to what its people hold dear turned about too. Each law is put once; what the body leaves stands.
- **A fix in passing:** a petition to end a store's levy had weighed values as if for a store; any end to a law now weighs them turned about.
- **Boundary:** saves schema 45 (44 still loads), wire 1.44 (status `carried`), content API 49. The web now says "superseded by a later law" for any law a later one replaced.

**Evidence:** an integration test in which, after a revolt holds, the new body ends both the old custom's heavy levy (22 for, 1 against) and its curfew (24 for, none against) within two weeks, saving and loading exactly; a test that a schema-44 save loads; the web tests. The kernel (609), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds (no revolt, so no founding; three petitions in two villages, all granted). Gate B and the notables' gate passed.

**Open:** steps three and four of slice AI (a watch of several and coups; force, damage and violence); slice AJ.

## 2026-10-08 — M4c slice AI, step three: a watch of several and coups

**Goal:** give the village its first office of force worth seizing with, and let its holders, and only they, decide whether the deciding passes to them (ADR-0017 §4; research 09-11 §1.4).

**What changed:**

- **A watch of several:** while takings continue, a further watcher may be proposed beside those in office, each adding what the others leave unguarded; every watcher walks their own rounds and sees.
- **Coups:** a watcher of several who blames the gathering weighs, at their monthly review, calling on the others to take the deciding for the watch, at their grievance and how well the others regard them, less a cost and the norms they hold.
- **Sides among the watchers alone:** each day each watcher stands with it, with the gathering or with neither, from their grievance, their regard for the caller and where the others stood; once more back it than the gathering for a week, the body becomes those who keep the watch, the custom taken, and a founding follows.
- **Boundary:** saves schema 46 (45 still loads), wire 1.45 (coups in the Government panel), content API 50 (`coup_cost`, the membership `watch`).

**Findings:** the first build left the watch template open whenever a watch was in force, and the smoke had one coast village name 18 watchers and another 28: a move worth almost nothing is still proposed now and then and passes on regard for the one it names. A further watcher now needs takings since the newest watcher was named, and a sponsor it serves; the rerun named one watch in one village and three over ten years in another. A crime test assumed a single watcher; with takings continuing in it, the village named a second, as it now may. The ideology spread test failed about 1 run in 20: for some worlds' identities the ideology fitted nobody who heard it, so the test now sets what people hold dear.

**Evidence:** integration tests that three aggrieved watchers carry a coup and the watch then decides, saving and loading exactly; that a watch of two each walk their own rounds; that a schema-45 save loads; the web tests. The kernel (612), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds on both runs, and Gate B and the notables' gate passed.

**Open:** step four of slice AI (force, damage and violence); slice AJ.

## 2026-10-08 — M4c slice AI, step four: force

**Goal:** let the first office of force use it, with every blow a record and a cause (ADR-0017 §3–§4; research 04-10 §1.7–1.8, 09-06 §1.3, 06-10 §4).

**What changed:**

- **Going to collect:** at their monthly review, one who keeps the watch weighs going to take what a gathering's finding owed and a household refused, worth a duty, the norms they hold and their regard for the household owed, less their regard for the household owing.
- **How they are met:** each adult of the household lets it be taken, stands in the way, or strikes, from the norms they hold, their regard for the watcher, how strongly the household refused and their grievances against the watch and the gathering, against their own keyed reluctance to strike.
- **Force and blows:** where anyone resisted, the watcher takes it by force if it is still worth it less a cost for each who did, or turns back; each who struck strikes the watcher and is struck back. A blow keeps the one struck from work for days and rarely kills, a death by violence.
- **What it leaves:** grievances against the watch, a tie act for a blow, and the encounter told in plain verbs in the chronicle and the Order panel.
- **Boundary:** saves schema 47 (46 still loads), wire 1.46 (encounters in the Order panel), content API 51 (`w_collect`, `w_harm`, `strike_threshold`, `hurt_days`, `kill_share`; the tie act `struck`).

**Findings:** no village in the ten-year smoke named a watch or refused a finding this run, so force fired only in the tests; it waits on conditions the villages rarely reach, as a coup did in step three. A test that expected two grievances found one: the grievance against the watch for taking by force and the one for a blow merge as one wrong against one party, so the test accepts either.

**Evidence:** integration tests that a watcher takes a refused finding by force against a household that struck, each blow recorded and the save loading exactly, and that a killing blow is a death by violence with its record; that a schema-46 save loads; the web tests. The kernel (615), web (142) and end-to-end (16, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds, and Gate B and the notables' gate passed.

**Open:** keeping a seized store, damage to property, fear from a blow; slice AJ (the god tools, the regimes row and the M4 demo).

## 2026-10-08 — M4c slice AJ, step one: a whisper and an ideology heard of

**Goal:** the first god tools of M4, which reach people only through what they could perceive (ADR-0016 §5; research 15-05 §4.2, §4.5, §6).

**What changed:**

- **Intervention records:** each use of a god tool is one record with its number, target and what it submitted; a repeat refreshes it and never adds another, and the chronicle logs each as one recorded influence.
- **The whisper:** a true claim the adult's settlement's word holds and they have not heard (a call still to come, or another's grievance) is placed in their hearing from no one; what they do with it is what anyone who heard it would do, and it lapses as news does.
- **An ideology heard of:** the adult weighs it by how well it fits what they hold dear, by a draw keyed to them and the ideology alone, and again at their monthly reviews while it is fresh, so only a change in them can change the answer.
- **The observer's hand:** the inspector lists each influence on a person with what came of it (heard, told to others, came, joined, stood, weighed, taken up), read from the records people keep, and offers the news and ideologies to whisper and tell.
- **Boundary:** saves schema 48 (47 still loads), wire 1.47 (two commands, the welcome's ideologies, a person's news and influences), no content API change.

**Findings:** a save-and-load test counts the save's sections and needed the new one. The first inspector form's "Tell of it" button shared its name with the technique form's; the ideology one is now "Tell them".

**Evidence:** integration tests that a whisper is heard from no one and a hundred repeats are one record and one chronicle entry, that it writes nothing but the hearing, that an ideology told of is taken up only where it fits and repeats draw nothing new, and that a change in what someone holds dear lets them take it up at a later review; a schema-47 save loads; host tests decode the commands and answer them; an end-to-end test tells an adult of an ideology from the inspector. The kernel (620), web (144) and end-to-end (17, 6 demos skipped) suites pass, with clippy and the format and schema checks clean. The ten-year smoke passed all 10 worlds, and Gate B and the notables' gate passed.

**Open:** step two (the agitator, blessings and curses) and step three (the regimes row and the M4 demo).

## 2026-10-08 — M4c slice AJ, step two: the agitator, blessings and curses

**Goal:** the last two god tools of M4: a newcomer holding an idea, and luck in a person's own material draws (ADR-0016 §5).

**What changed:**

- **The agitator:** a map tool sends one adult newcomer, in a household of their own, holding the ideology chosen and knowing nobody, where a family would go; the chronicle tells it as one recorded influence, and the inspector says how many took it up from them.
- **Blessings and curses:** for a month to five years, a person's own chance of illness or accident (not hunger's) and of finding a technique out are scaled their way or against them, by up to half or double. The same draw is checked against the chance without it, so each death spared or brought and each find brought or cost is exact; it is counted on the record and told in the chronicle. A second blessing refreshes the first; a curse ends a blessing.
- **A household of one:** a family's making now allows a lone adult, with no couple, partner or union.
- **Boundary:** saves schema 49 (48 still loads), wire 1.48 (`SendAgitator`, `Bless`), no content API change.

**Findings:** none in the build; the tests needed the ideology's own name from content ("order kept by all").

**Evidence:** integration tests that an agitator joins the village alone, holding the ideology and knowing nobody, and that with a raised hazard blessings spared deaths and curses brought them, every turned draw told, and a blessing ending a curse; a schema-48 save loads; host tests decode and answer the commands; the end-to-end test blesses an adult and sends an agitator with the map tool. The kernel (624) and web (145) suites pass, with clippy and the format and schema checks clean. The end-to-end suite (17, 6 demos skipped) passes; the ten-year smoke passed all 10 worlds, and Gate B and the notables' gate passed.

**Open:** step three (the regimes row and the M4 demo).

## 2026-10-09 — M4c slice AJ, step three: the regimes row and the M4 demo

**Goal:** close M4: grade whether worlds of one start diverge in who rules, and show five of them side by side with one law's full history (plan §7).

**What changed:**

- **The regimes row:** the dashboard grades each world's polity by its label's principal name (who may decide, who leads) at the end, and shows each tenth year's; two names are green, one is amber, reported and not forced. The classifier was left as it was.
- **Kept saves as a saves folder:** the dashboard's kept saves open in the observer, one world to a folder.
- **The M4 demo:** loads each world's save of year 40, shows its Government panel, opens one law to its whole history, and shows again at year 50 any world whose regime changed after.
- **A display fault fixed:** a decision's tally named the members of the body now, not of the body that decided it.

**Findings:** at forty years all five worlds were council communities under the founding custom, each with a kept store and nothing decided for two years: one regime. By fifty, one world ran short of food, emptied its store, lost 32 of 82 people, replaced its keeper on a faction's petition and amended its custom so that households' elders decide: an oligarchy with big-man leadership. The fifty-year dashboard failed one row: in that world grain was asked only 1 log point more before the harvest than after, over 40 harvests, against 2; a time-boxed probe found its institutions matched the others' to year 40. Recorded, not rerun.

**Evidence:** unit tests of the row and of telling a decision under the body that decided it; the dashboard (2,237 s, every world's checks passing, four rows green, one amber, three grey, one red); the demo run against its kept saves. The kernel (626), web (145) and end-to-end (17, 7 demos skipped) suites pass, with clippy and the format and schema checks clean. Nothing in step three changes what a world does, so the gates were not run again.

**Open:** M5 (neighbours). Keeping a seized store and damage to property remain designed and not built.

## 2026-10-09 — M5 design: several settlements first

**Goal:** design M5 (neighbours) from the research before building any of it (plan §7).

**What changed:**

- **Four briefs** (`docs/briefs/m5-*.md`): settlements and movement, trade, diffusion, and relations between polities, each read from the reports in full, with key citations checked against them.
- **M5 split in three:** M5a, several settlements; M5b, trade and diffusion; M5c, relations and works (treaties, tribute, bridges, enclosures). Each has its own demo.
- **One ADR,** ADR-0018: settlements are permanent records with one polity each; residence is the household's settlement and presence is where one is; people are conserved, with off the map as an account rather than a place; households know places only by contact; where to live is a household's choice among plans it knows; founding groups at setup are placed together so the order of listing cannot choose; searches stay within a settlement and detail stays whole.
- **M5a's five slices,** AK to AO: settlements at setup, scale, known places and visits, moving, and splinter founding with the M5a demo.
- **A fix first:** company at the hearth gathered people of every settlement at once. A test showed hearth ties between a village and a camp 1,500 m away; company is now kept to one's own settlement.

**Findings:** 3,000 people in one village lived their first ten days at 4.1 s a day, 5.2 times what 1,000 cost over the same days. Three settlements of 1,000 should cost about three times one if each household searches only its own, which would still be about 24 minutes a simulated year; M5a's budget is ten.

**Evidence:** the hearth test failing before the fix and passing after; the whole kernel suite and clippy; the benchmark logs.

**Open:** M5a slice AK. M5b and M5c are designed when reached. Per-polity currencies wait for something to mint.

## 2026-10-09 — M5a slice AK: several settlements at setup

**Goal:** worlds that begin with two or three settlements, each knowing who lives in it and how they came there (plan §7, ADR-0018).

**What changed:**

- **Founding groups:** a new world may begin with up to two neighbouring groups besides the first. Their sites are drawn together from one pool so their fields lie apart, and the order they are listed in cannot choose their land. A group that finds no room is left out and the world says so.
- **Records:** a settlement keeps its parent, how it was founded and when it was abandoned; the hearth target names its settlement; every person keeps a residence history.
- **Accounts:** each settlement's births, deaths, arrivals and departures are derived from those histories, and the smoke and the dashboard check every year that they balance.
- **The dashboard** founds two groups a world, with a graded population-accounting row and settlement sizes reported.
- **The observer:** the new-world dialog's neighbouring groups, how each settlement was founded and its past year's accounts, and where a person has lived.

**Findings:** a world of one group lives exactly as before, shown by loading the same save in both builds and comparing what twenty days do. Two settlements founded together share nothing over two years without contact.

**Evidence:** new tests for placement, order, accounts, isolation, Gate A with two settlements and loading a schema-49 save; the whole kernel suite, clippy, the ten smoke worlds and an end-to-end test of the dialog.

**Open:** slice AL, scale for several settlements. Whether groups know one another at the start moves to slice AM, which brings known places.

## 2026-10-09 — M5a slice AL: scale for several settlements

**Goal:** three settlements of 1,000 should cost about three times one, and a year of them should fit the plan's budget of ten minutes at Max (plan §7, ADR-0018 §7).

**What changed:**

- **Measured first:** from the same saved day three settlements cost 3.25 times one, but over a year nearly five times, the ratio rising as fields piled up. The excess was work that grew with the whole world.
- **Searches kept local, exactly:** finding ground for a field looks only near its candidates, and its daily cache is keyed on the household's own ground and stamped with counts; company at the hearth is looked up per settlement; faded places are let go once a day; a household's fields come from an index kept by household. Each is checked against the scan it replaced in every test run.
- **Landmark bounds for routes:** eight landmarks round the ground people walk, built on four threads after each monthly survey, cut the cells a route search expands to about a sixth, with the same route times.

**Findings:** every step but the landmarks left the digests of a saved world unchanged; the landmarks change only which of two equally fast routes is taken. A year of three settlements of 1,000 now takes 1,179 s, one of 1,000 takes 273 s. The budget of 600 s is not met; what remains is spread over each person's decisions rather than over the settlements, and is recorded in plan §9. 8,000 people were measured over 30 days at 14.6 s a day.

**Evidence:** digest comparisons of saved worlds at days 10, 30 and 245; 3,000 route pairs with and without landmarks; a new landmark test with hills, lakes, an island and cut-short bounds; the debug checks of each new index; the whole kernel suite, clippy and the ten smoke worlds.

**Open:** slice AM, known places, visits and marriage between settlements.

## 2026-10-09 — M5a slice AM: known places, visits and marriage between settlements

**Goal:** settlements founded apart should come into contact only through people: a household knows another place only by contact, visits it for reasons of its own, and may marry into it (plan §7, ADR-0018 §2, §4, §5).

**What changed, in three steps:**

- **Known places** (`7c323b8`): each household keeps the other settlements it knows and how (founded alongside, seen on a walk within 500 m of a hearth, told at the hearth, visited, kin there). The new-world dialog can have the founding groups know each other. Nothing acted on this yet, and a saved world's digests stayed the same outside the new section.
- **Visits** (`bf617b2`): an adult may walk to a known settlement's hearth within two hours, keep company and walk home the same day. It is worth the company any hearth gives and those there: kin, people they know and, for someone who found no partner at home, the hope of meeting one; the wish to go again grows back over a month after a member of the household went. Visitors are company like anyone; laws and levies are talked of only among neighbours. Visits are counted per pair of settlements a year and shown.
- **Marriage between settlements:** the partner search takes in people of another settlement the seeker holds a tie with. A couple of two settlements settles beside the household with more land worked per member, then the better housed, then by lot, never by sex. Each such marriage is counted, makes both households know the other place as where kin live, and is named in the chronicle.

**Findings:** the first visit weights (3 points) were too small for the hour's walk between hearths founded at least 3 km apart, so nobody went; they were raised, with damping after a visit. Visiting needs a reason: strangers would never go where they know nobody, so a failed search for a partner at home is the opening (research 04-08 §1.1). Over five years, two bands of 30 that knew each other made 78, 0 and 370 visits and 1, 0 and 0 marriages across. Computing visit options costs about 1.3 % of a day at 3,000 people. A world of one settlement lives exactly as before each step.

**Evidence:** digest comparisons with the build before each step; unit tests of the places, the visit's terms and the land-and-room rule; integration tests for seeing and telling, kin visits, partner-seeking visits and a marriage across; the old-save tests for schemas 50 and 51; the whole kernel suite, clippy, the ten smoke worlds and the web suites.

**Open:** slice AN, moving between settlements and the migration wave.

## 2026-10-09 — M5a slice AN: moving between settlements and the migration wave

**Goal:** people should be able to leave one settlement for another for reasons of their own, the observer should be able to send a wave of newcomers, and the dashboard should say whether the moves look plausible (plan §7, ADR-0018 §3, §5; research 05-06).

**What changed, in two steps:**

- **Moving by choice** (`4bbe4ee`): each household reviews once a year, and when it forms, whether a settlement it knows would suit it better: kin and those it knows there, the food a member saw there and its grievances, against the harvest it would give up, the work of starting again and the walk. A place must win two reviews running. A household out of food that gives up goes to its kin elsewhere if it has any, else beyond the map. The household forms anew beside the other hearth with all it holds; what it leaves stands empty under the regime's rules.
- **Exile's destination, the wave and the moves row:** an exile goes where kin or those they know draw them, else beyond the map. The observer can send 5 to 50 households of one band from the map's nearest edge over up to a week, carrying the months of food chosen, building alike and kin in runs of three, knowing the settlements near where they were sent; one intervention record keeps everyone it brought. The dashboard grades moves between settlements per 100 residents a year against 05-06 §5.4's range (amber outside 0.5–10, never red, exiles left out), with turnover beside net change.

**Findings:** a whole settlement out of food emptied itself into its neighbour household by household, each following kin who had just gone: chain migration, without a rule for it. A wave of a hundred founding at once on a corner of the map lived on its food and then left; word of a place alone draws nobody in an emergency. Running the dashboard for the new row showed it had failed every world since slice AK: its first-month check still expected one band where two now settle. That is fixed.

**Evidence:** digest comparisons with the build before each step (one settlement of 1,000 for 30 days and three of 1,000 for 10, identical but for the sections whose layout changed); integration tests for the review, chain migration, exile and the wave (its days, food, kin, knowledge, save and load mid-wave, and the accounts); the old-save tests for schemas 52 and 53; the host's command test; the observer sending a wave end to end; the whole kernel suite, clippy, the smoke and the web suites.

**Open:** moves in Gate B, which needs fixtures of several settlements; slice AO, splinter founding and the M5a demo.

## 2026-10-09 — M5a slice AO: splinter founding, leaving together and the M5a demo

**Goal:** households should be able to leave together and found a settlement of their own, a faction whose petition fails should be able to weigh leaving, and the milestone's demo should show several settlements living thirty years with every move on record (plan §7, ADR-0018 §1, §5; research 10-01 §1.5, §2.3).

**What changed, in two steps:**

- **Splinter founding** (`1903cca`): at its yearly review a household weighs founding a settlement with others beside staying and moving: the cropland a walked site two field walks out would give them against what home has left, their grievances and the kin going. The household whose plan wins gathers a coalition of its kin's households and those it regards; when the plan has won two reviews they go if they hold food to their first harvest and two months beyond, and seed, and else wait. The settlement is written with its parent and founds its polity under a copy of its founders' body.
- **Leaving together, coalitions that can go, and the demo:** a petition the gathering turns down has its organizer's household weigh leaving that midnight, and a faction's members count as tied to the household whose member organizes it. A household joins a coalition only if the coalition with it would still hold enough to go, the closest tied asked first, and a household going with one coalition joins no other. `civ-host neighbours` lives three groups that know where the others camped thirty years with a wave sent among them at year 10, checking and reporting every year; `web/e2e/m5a-demo.spec.ts` shows its saves in the observer.

**Findings:** the demo found the coalition rules wanting twice. Its first run gathered 22 coalitions in one settlement in a single year, each counting mostly the same households; its second, with one coalition a household, held fifteen households in a coalition that lacked seed for fifteen years and never went. Both came from asking everyone tied regardless of what they held; sized to what its households hold, a coalition is one that could go. In the run of record a coalition of 13 households founded Fernfield in year 13; the room its founders left drew a famine-struck neighbour's households in the next year; Fernfield itself starved in year 26 and its people went back. The wave's households founded a settlement of their own and within a year had all moved to a neighbour. Every year's accounts balanced; moves between settlements came to 4.3 per 100 residents a year, inside the research's range, unforced.

**Evidence:** digest comparisons with the build before (one settlement of 1,000 for 30 days and three of 1,000 for 10, identical); integration tests for the refused petition, faction ties, one coalition a household and coalitions sized to what they hold, each failing without its rule; the host's unit test of where the wave is sent; the whole kernel suite, clippy, the smoke, the web suites and the demo's observer spec.

**Open:** moves in Gate B, which the demo's worlds can now calibrate; scouting and moving in stages; bargaining within a coalition. M5a is complete. M5b has since received its design; implementation remains ahead.

## 2026-10-09 — M5b design: trade and diffusion between settlements

**Starting point:** M5a's five slices are integrated: settlements at setup, performance work, local place knowledge, visits and marriage, migration and coalition founding. Current boundaries are save schema 55, wire 1.53 and content API 55. Trade between settlements and cross-settlement technique/style diffusion are not implemented.

**Goal:** define how households can exchange goods and knowledge across settlements while preserving local knowledge, household choice and existing single-settlement behavior.

**Design:** [ADR-0019](../../decisions/0019-exchange-between-settlements.md) sets the boundary: households can buy elsewhere only through dated reports they received by contact; goods change hands at the seller's door; each trade records the buyer's settlement and is tallied where it settles. The design has four slices:

- **AP, buying by report:** household-held price reports, shared through routine contact and aged over time; a `fetch` activity can target known settlements within a day's walk, subject to travel and daylight. The buyer travels to a seller, whose current terms decide whether the report can be acted on. No global price feed is introduced.
- **AQ, fetching to resell:** a household weighs buying and reselling against trip costs and the depth of its home market. Asking prices can use replacement cost learned from other settlements. A monthly per-pair convergence record supports a dashboard row. A caravan is a view grouping trips that share route and day, not an autonomous entity.
- **AR, diffusion through contact:** visits, observed work and goods made with a technique can carry knowledge. Buildings completed recently elsewhere may influence a household's yearly style review, with provenance retained. Household taste remains the chooser; contact does not force adoption.
- **AS, demonstration:** compare one saved start with cross-settlement purchases enabled and disabled by a host/test harness, three runs each, and report realized prices and the design's diffusion measure. Absence of a trade or style event is reported rather than scripted.

**Decisions and exclusions:** one ADR covers exchange and settlement accounting. The diffusion work extends the knowledge and building decisions in ADR-0008 and ADR-0009. The trade brief's open questions were resolved in plan §9: neighboring settlements are within a day's round trip; purchases settle at the seller rather than creating goods in transit; reports belong to households; the harness switch is memory-only, not content or save state; the food-price row is unchanged; per-polity money waits for minting; government purchases and export restrictions wait for later policy work. Grain is a weak convergence demonstration because its costs share a weather series and cost anchor, so the demo should use goods whose costs differ by place. Style convergence uses the diffusion brief's measure and has no target rate.

**Evidence:** this entry records a design, not implementation results. ADR-0019 and the trade/diffusion briefs are the design sources. Implementation evidence will be added when AP–AS land, with exact tests, run inputs, outcomes and open limits.

**Open:** the first implementation slice is AP. If trade or roof-style adoption has not emerged after a week of tuning, the plan's time box calls for a documented `NUDGE:` rather than scripted trips or copying. M5c relations and public works follow after M5b.

## 2026-10-09 — M5b slice AP: buying from a neighbour by report

**Goal:** a household should be able to buy from another settlement's sellers, but only by what its people saw there or were told, dated and believed less with age, with the trade settling at the seller's door on the terms posted there now (plan §7, ADR-0019 §1–§4; research 08-12 §1.6, 08-05 §1.7, 09-16 §2.2).

**What changed:** price reports per household by market, good and payment, heard at another settlement's hearth from its people, passed between companions as old as they are, and seen at a seller's door; a `fetch` activity that takes the purchase choice to the reported offers within two hours' walk, one of a household at a time; trips that buy nothing counted with why; the trade's settlement recorded and tallied in the seller's market; purchases and missed trips counted per pair of settlements, in the contact words and the neighbours report. Saves schema 56, content API 56.

**Findings:** the first probe's buyer never went: its one report of a seller said "sickles for hoes", which it could not spare, though the seller took grain too, so reports are now held per payment. A buyer who found a seller sold out was told the older report again that evening, so what a seller no longer has is now remembered, dated. In the demo world two members of one household walked to the same seller on the same day, so one of a household goes at a time. Nearly every miss was first counted as "terms" because the seller still offered other goods; judged by what the household wanted, they were sold out. At the content's walking weight a missing tool is worth an hour's walk each way, so the tests weigh the walk lower rather than tuning the content.

**Evidence:** digest comparisons with the build before (a village of 1,000 for 30 days and the M5a demo's year-10 world for 90 days, with the content less `fetch.toml`: identical but the content's own section and, in the demo world, the reports people heard); four integration tests and the report unit tests, each rule checked by mutation; the demo world lived two more years with the full content (18 purchases between settlements, all the remembered ones sickles; 12 trips that bought nothing, 10 of them to sellers sold out); the whole kernel suite, clippy, the smoke and the schema check.

**Step two** (wire 1.54) shows it in the observer: a household's reports in the inspector, the buyer's settlement on a market's trades, and what people of other settlements bought there; `civ-host new` can make a world of several groups, and `web/e2e/reports.spec.ts` finds a household that has heard prices in one lived 100 days.

**Open:** fetching to resell, the replacement anchor and the convergence record (AQ).

## 2026-10-09 — M5b slice AQ, step one: asks anchored on replacement, the convergence record and the twin

**Goal:** a seller should price what it can get elsewhere as what replacing it would cost, the world should record how far two settlements' prices stand apart month by month, and the demo should be able to live a save twice, with and without trade between settlements (ADR-0019 §5, §7, §8; research 08-05 §1.5, 08-12 §4).

**What changed:** the replacement anchor at a household's review of its offers (by its reports, each believed by its age; only where people can fetch); the monthly convergence record per pair of settlements, saved (schema 57); and an in-memory switch that leaves trips to buy elsewhere out of every choice.

**Findings:** the twin and the world with trade start identically, as the harness must. Over two years of the M5a demo's world the gaps between settlements' median asks stayed about 0.1–0.3 log points with or without trade: eight purchases do not close them. Fetching to resell is the mechanism expected to, and is next. The first mutation check of the harness passed when it should not have, because the trip was not recorded once stopped; recording it made the test see the difference.

**Evidence:** digest comparisons without `fetch` (identical but for the content and the record itself); three integration tests, each checked by mutation; the roundtrip of a schema-56 save.

**Open:** fetching to resell (step two); the convergence row, caravans and the wire (step three).

## 2026-10-09 — M5b slice AQ, step two: fetching to resell

**Goal:** a household whose neighbours want a good nobody offers, and that has heard where it can be had cheaper, should be able to fetch it to sell at home, sized by what its market would take rather than by price alone, so that every reseller does not answer the same gap (ADR-0019 §6; research 08-12 §1.6, 08-05 §1.7).

**What changed:** an errand planned at the household's weekly review (one a household, saved in schema 58), a `fetch` option for it after any purchase for its own need, scored as making to sell is, the purchase at the door while the terms still pay, and the goods offered at home at the next review. A trip between settlements whose door trade fails is now counted with why, and the household no longer goes back for the same offer.

**Findings:** the first version charged the walk twice (in the errand's share and in the scorer), and no errand trip ever entered the draw; charging it once, as for a purchase for one's own need, let them compete. In the M5a demo world over two years, errands were planned but only two trips were made and nothing was resold: at the content's weights an hour's walk counts as half a tool's worth, so trips of 31–105 minutes each way rarely beat what people do instead, though the plan, counting the walk in the household's own hours, finds them worth it. The gaps between settlements' asks did not close. That weighting is left to slice AS's time-boxed demo. Measuring also found that workshops offering their whole stock post units rounded past what they hold, so trades at their door fail and the offer never shrinks (1,973 failed trades in two years); it is fixed as a step of its own.

**Evidence:** digest comparisons without `fetch` (identical to the build before trade but for the content and the inert price reports, and to step one's in every section); four integration tests (seven cases), three of their rules checked by mutation; the roundtrip of a schema-57 save.

**Open:** running errands through a firm; the weight of the walk on goods trips (AS); the convergence row, caravans and the wire (step three).

## 2026-10-09 — Fix: workshops could not sell their whole stock

**Goal:** a seller's terms should be honoured to the precision they are posted in.

**What changed:** offers keep their units as `f32`; a workshop offering all it held posted, about half the time, a hair more than it held, and the ledger refused the leg. The buyer walked to the door for nothing and came back, since the offer never shrank. The ledger's cover check now allows a shortfall of a millionth of the leg (rounding), and still moves no more than the giver holds.

**Findings:** in two years of the M5a demo's world, 1,973 trades had failed this way, all at workshops, unseen because a failed trade counted nothing; with the fix none fails, and time spent trading falls from 0.005 to 0.001 hours a person-day. Every world with a workshop that sells its whole stock changes from that sale on.

**Evidence:** a unit test of the ledger (a whole stock given as its `f32` posting reads it; a real shortfall refused); the full test suite; the ten-year smoke (all ten worlds passed).

## 2026-10-09 — M5b slice AQ, step three, first part: the price convergence row and the twin

**Goal:** judge whether trade closes the gaps between settlements' prices, against what carrying a good costs and against a twin that lives the same world without trade (ADR-0019 §7, §8; the M5 trade brief's row; research 08-05 §1.7, 08-12 §4).

**What changed:** a measure in `civ-host` that reads the convergence record per pair (each good's median gap, its band, the gap before trade, what was carried, and any year it flowed the wrong way), the dashboard's "Price convergence" row on it, and `civ-host twin`, which lives a save as it is and as the twin side by side and judges both.

**Findings:** two years of the M5a demo's world gave 12 purchases between settlements with trade and none as the twin; no pair reached the 30 purchases the row asks for, so it stays grey. The band is computed from the hours walked per unit carried over all goods, since the record does not split the walk by good.

**Evidence:** unit tests of the grading and of the dashboard row; the twin command run on the demo save.

**Open:** the observer's view of the record and caravans (step three, second part); the demo (AS).

## 2026-10-09 — M5b slice AQ, step three, second part: trade between settlements in the observer

**Goal:** let the observer see what the convergence record holds and who is on the road to buy, without the observer computing anything (ADR-0019 §7; the M5 trade brief's caravans as a view).

**What changed:** wire 1.55. The market panel has a line per other settlement: the latest month's asks there and here of goods offered in both, how far apart, and what each side carried home. It also says who is on the road to buy there today, those of one settlement together. The inspector shows the household's errand. The markets revision follows the record and the trips.

**Findings:** in a world of two groups 100 days old, both markets already list hoes and provisions asked in both (hoes 19 points apart, provisions level). Slice AQ is complete but for errands run through a firm.

**Evidence:** the fetch integration tests (the words on the road, for an errand and for a month); the web decoder's unit test; the reports end-to-end test extended to the market panel; the full Rust and end-to-end suites.

**Open:** errands through a firm; the demo (AS) and the weight of the walk on goods trips; diffusion through contact (AR).

## 2026-10-09 — M5b slice AR, step one: buildings seen elsewhere

**Goal:** let building style cross between settlements only through contact: what people see of a neighbour's new buildings on a visit or a trip to buy should move their household's taste, admired for what a stranger can know of it (the M5 diffusion brief §1.3; research 11-02 §1.1, §2.2).

**What changed:** a person at another settlement's hearth, or at a seller's door there, notes its buildings finished in the past year within sight (200 m), up to 8, until their household's yearly taste review. The review meets them beside the household's own settlement's new buildings, each once, a stranger's building admired for its craft rank and for the esteem the household's people hold its owner's in (ADR-0014 §3). The style and taste readouts name the settlement a followed or admired building stands in. Saves schema 59, content API 57.

**Findings:** the first build took the patron half from regard (esteem with warmth); the brief and ADR-0014 say esteem, so it was changed before measuring. The 5–20 exemplars cited for how many are kept is, in 11-02 §5.5, a storage choice and not an empirical figure, and is cited as such.

**Evidence:** three integration tests (seven cases: exact moves for a stranger's and an esteemed owner's building, met once, the year's window, letting go, noting on a visit, saves, a world of one settlement); the schema-58 roundtrip; a digest comparison on the village of 1,000 (identical but for the content).

**Measured:** two years of the M5a demo's world from its tenth year: with sights turned off it matches the build before in every section but the content; with them, 68 people noted 29 buildings elsewhere and 16 households came to admire one most. The two founding settlements in most contact drew together, from 89.6 to 12.4 apart in mean taste (89.8 without sights), while the third drifted from both in either run through its own new buildings. The differences are under 2° of pitch, since the groups were founded with near ways of building.

**Open:** awareness by sight and provenance (step two); style per settlement and the neighbours row (step three).

## 2026-10-09 — M5b slice AR, step two: techniques seen elsewhere, and knowledge that moves

**Goal:** let contact carry awareness of techniques but never the techniques themselves, and keep each settlement's record of its knowledge true when people move between settlements (the M5 diffusion brief §1.2; research 07-02 §1.2, §5.4; ADR-0008 §2, §5).

**What changed:** a person source "seen at" a settlement: someone at another settlement's hearth or a seller's door there comes to know of a technique they watch its people working with within 100 m, or one that alone makes a good they bought there. Awareness only raises how fruitful trying toward it is. A household, spouse or exile coming from another settlement now carries the record with it: what only they knew is lost where they lived, the loss naming a settlement where it is still known that those left have kin or friends in, and what they know is recorded where they come as brought from where they lived. Saves schema 60, content API 58.

**Findings:** M5a had moved households, spouses and exiles between settlements without the knowledge record following them; nothing was lost where they left or noted where they came. That is fixed here. Every founder knows ten of the thirteen techniques, so awareness by sight matters only for drying, the rotary quern and jointed framing; and since no work tries toward jointed framing, awareness of it does nothing yet.

**Measured:** in two years of the M5a demo's world, behaviour matched step one exactly (every section but the content, the knowledge record and the chronicle): nobody there knows drying or the rotary quern, and every settlement already knew what each mover brought. The wave's settlement, emptied in year 12, now records its eleven techniques as lost instead of still known.

**Evidence:** two integration tests (awareness by watching and by buying, with the cases that give none; a move's loss and arrival with the settlements named, in the record, the chronicle and a save), four mutations of the rules each caught; the schema-59 roundtrip; digest comparisons with step one; the full suite.

**Open:** style per settlement and the neighbours row (step three).

## 2026-10-09 — M5b slice AR, step three: style per settlement and the neighbours row

**Goal:** make a settlement's way of building visible on the three clocks the research separates (taste, new buildings, standing stock; 11-02 §4), against the way it was founded with, and check on the dashboard that nothing crosses between settlements without contact (the M5 diffusion brief §1.7, §3.1).

**What changed:** each settlement keeps its founding way (saves schema 61): a founding band's drawn way, else the mean taste of the households that founded it. The settlements panel shows the clocks in words, the building readout names where a followed chain first crosses, and the inspector what someone has seen elsewhere (wire 1.56). The dashboard gains a neighbours row, graded per pair and direction: red for anything that crossed with no contact that could carry it, grey with no contact, amber with contact and nothing crossed.

**Findings:** in writing the row, a new module was written over the M5a demo's `neighbours.rs` in `civ-host` (the file existed under the name chosen); it was caught at once by the build, restored from git unchanged, and the row's module named `crossings.rs`. Slice AR is complete.

**Measured:** behaviour matches step two in the village of 1,000 and in two years of the M5a demo's world (only the places section, now holding the founding ways, differs). There Oakholt, founded to build 46° roofs, has households at 47.7° and standing buildings at 46.6°; all 11 of Sedgebrook's new buildings follow one elsewhere, brought by the wave's households that moved in. In `civ-host twin`'s two lives nothing crossed without contact.

**Evidence:** an integration test of the founding ways, the clocks and the three readouts, with a save; the roundtrip of a schema-60 save; a unit test of the row's grades; a unit test that founding tastes draw exactly as before; digest comparisons with step two; the settlements end-to-end test.

**Open:** the M5b demo (AS), time-boxed: whether a roof's way crosses where the founding ways differ, and the walk's weight on goods trips.

## 2026-10-10 — M5b slice AS: the M5b demo

**Goal:** live one save from first contact with trade and as its twin without, and show the traded goods' gaps against their bands and whether one settlement takes the other's way of roofing (the M5 diffusion brief §3.4); time-boxed, with a logged nudge only if trade or adoption fails to emerge.

**What changed:** `civ-host twin` reads each life's roofs by the brief's measure (only between settlements founded at least 3° apart: each year's share of new buildings nearer the other's founding way, when the definition first held, and T10→90 read off years of three or more new buildings), names each life's settlements from that life, and prints realised prices beside the asks (also on the dashboard's convergence row). The long run's roof check gives a household its first twelve months to build.

**Findings:** thirty-year runs found four faults, each fixed with a test before the demo was run again: someone who died between seeing a building elsewhere and the yearly review left their sights on record, which failed the save's load; the neighbours row graded red a way of building carried into a splinter through a third settlement; households that came to a hearth together (a coalition, a wave of movers) were set one degree of angle per id apart and searched only 30 m for ground, so some never built in nine years (now the golden angle, and up to 120 m for a first home); and the roof check failed a settlement founded within the year. A rare world-dependent failure of the lean-village polity test (a watch decided before the common store, about one world in forty) was fixed by waiting for the common store's decision.

**Measured:** two worlds whose founding ways stand more than 3° apart, thirty years each, both lives passing every check. The smaller settlement took the larger one's way of roofing in both lives of both worlds (Willowholt from 46.8° toward Willowford's 52.0° in year 15, nine tenths of its new buildings nearer Willowford's way by year 25; Alderwick toward Rushmere in year 14). Trade emerged, thin: 20 and 70 purchases between settlements in thirty years, 1 and 79 errand trips; no pair reached the convergence row's 30 purchases, and the founding pairs' asks stayed 20–50 points apart, within what carrying one unit there and back on foot costs. No nudge: both behaviours emerged, and raising a trip's worth to thicken trade would tune toward the row.

**Evidence:** two integration tests (sights leaving with the dead and the exiled; households spreading about a hearth and building beyond a crowded one, each half of the fix undone failing it), unit tests of the twin's measure and the realised gap, digest identity with the build before for the village of 1,000 over 30 days, the full suite and the smoke seeds.

**Open:** M5c, relations and works, from the relations brief; prices closing between settlements wait for something that carries more than one unit on foot (a market day, carrying for others, firms, animals).

## 2026-10-10 — M5c design: relations and works

**Goal:** design how polities deal with each other short of war (views, grievances across the boundary, claims over wild ground, agreements ratified by each side, tribute) and the works people decide (crossings, enclosures), from the M5 relations brief and the settlements brief's §1.6–1.7.

**What changed:** ADR-0020 (relations between polities): no relation is saved, its name is a label nothing reads; word crosses only with travellers; views of a polity are per person in three domains; `Blamed` may name another polity's party; a gathering may claim a place; an agreement is one shared record and a law in each polity, decided by each custom, in force only once both have passed it and each has heard; clauses in force are performed from the common store by people with real goods. Five slices (AT–AX) in plan §7 and the brief's eleven open questions answered in §9.

**Findings:** checked in the code before deciding: takings never cross settlements and no law bars outsiders from a market, so two of the brief's five clause templates would grant nothing yet and are left to be appended when they can; rivers are waded where small and impassable where large, so a bridge either saves wading or opens a route.

**Open:** slice AT; whether neighbours with plentiful land ever hold an issue a clause answers is measured before anything is tuned.

## 2026-10-10 — M5c slice AT, step one: claims on wild ground

**Goal:** give access clauses something to grant (ADR-0020 §5): who works which wild places, who else is seen there, and a law by which a gathering claims them.

**What changed:** each household keeps the places its people gather from or dig at (days worked, food got, and the days people of another settlement were seen working the same place the same day), fading over 180 days (`civ_agents::uses`). Outsiders seen within the year at a place the polity does not claim make a new issue, `outsiders`; a new policy kind, `claim_place` (`core:policy/wild_ground`), names every such place when proposed, and households weigh it by what they believe outsiders take at the places they work. Saves schema 62, content API 59.

**Findings:** opinion's monthly draws are keyed by a template's index in the catalog, which is sorted by id, so a new template whose id sorted before an existing one would have changed every world; the template is named to sort last. In the first test world the claim passed 10 to 2, but by what people hold dear far more than by its forecast (a tenth of a point against up to three quarters), which is expected while a claim has no consequence.

**Evidence:** unit tests of the record (a day counted once, outsiders seen, fading and letting go, the codes); an integration test in which sixty days of a shared fishing place lead to the issue, a proposal, a decision and the law's places, with a save that loads and goes on alike; a world of one settlement keeps its places and sees no outsiders; the roundtrip of a schema-61 save; a forty-day digest comparison on a village of 1,000 against the previous build, the only differences the new record and the policy dictionary.

**Open:** step two, use of a claimed place without leave as a grievance and per-person views of a polity; step three, the relation labels, the relations view and the funnel measured in the demo worlds.

## 2026-10-10 — M5c slice AT, step two: trespass and views of another polity

**Goal:** give a claim a consequence (ADR-0020 §3–§4): those who see outsiders work a claimed place hold it against them, and people come to hold views of the other polity.

**What changed:** the day's work names who did it, and the day's end returns where people of more than one settlement met. Someone who knows their polity's claim on such a place holds a grievance against each outsider household seen there (a new wrong, trespass); hearth talk spreads it as any grievance. Views of a polity (`civ_agents::views`) are per person and shaped like a tie, evidence for and against in three domains fading over five years; trespass seen or heard of leans "harms us". Moving and founding leave grievances against outsiders out. Saves schema 63 (a new `relation` section), content API 60.

**Findings:** the step-one funnel, measured on both demo worlds: every village with a neighbour in reach claimed places within two years, and all 87 claims decided passed, mostly by wide margins, because a claim costs its village nothing; most name a single place, and where both villages work a place, both claim it. In the test world both gatherings claimed the shared fishing place, so each side's fishers hold the other's as trespassers. A day's fishing by outsiders is felt too little to talk about; days of it on end are told.

**Evidence:** unit tests of views (leaning, fading, letting go) and of meetings; an integration test of grievance, view, word and save; the roundtrip of a schema-62 save; a forty-day digest comparison on a village of 1,000 against step one, the only differences the content and the new empty section.

**Open:** step three: word of another polity's gatherings and laws, the relation labels from a pure classifier, and the relations panel.

## 2026-10-10 — M5c slice AT, step three: relation labels; slice AT complete

**Goal:** name how each polity stands toward its neighbours, from each side's own people, without anything in the world reading it (ADR-0020 §1), and show it in the observer.

**What changed:** a pure classifier (`civ_sim::relations`) names each side's standing (unknown, known, friendly, wary) from how many of its households know the other, the views its adults hold, the trespass grievances, and the claims both make, with the reasons in sentences; the government panel lists it under "Toward its neighbours" (wire 1.57). A person now holds one trespass grievance for each other settlement's people.

**Findings:** measuring step two showed each outsider household seen becoming a grievance of its own, which could crowd out grievances against one's own gathering (a person holds eight); now bounded, at most one person in a village held eight. In the M5a demo's world, by year 6, 8 of 12 ordered pairs of villages read wary, the two sides of a pair often differing. Word of a gathering already crossed only with visitors; word of laws moves to AU, the first thing that would read it.

**Evidence:** unit tests of the classifier's names and reasons; the integration test now checks both sides' evidence and that naming relations daily changes no saved section; the web unit test decodes the relation lines; the settlements e2e sees each polity know the other in the government panel.

**Open:** slice AU, agreements: seeking terms, packages, ratification by each custom, and failure as an outcome.

## 2026-10-10 — M5c slice AU, step one: claims that bind outsiders' choices

**Goal:** give a claim, and so leave to use it, a real consequence before building agreements (ADR-0020 §5: outsiders use a claimed place only by leave).

**What changed:** word of a claim crosses at the hearth with travellers (`share_claims`), each household keeping the claims of other polities it heard of; when choosing where to gather or dig, a household weighs a place another polity claims at half its worth (`claimed_worth`), unless its own polity claims it too. Saves schema 64, content API 61.

**Findings:** through slice AT a claim had changed nobody's choices, which would have made leave grant nothing. The first build discounted places both villages claimed, so two villages that both claimed their shared fishing places each abandoned them; a place one's own polity claims is now held as one's own. Word spreads fast: within the first year every household of villages with neighbours in reach knew another's claims. Mutual claimants stay wary; a village that claims little keeps off others' claims and stays at peace.

**Evidence:** a unit test of the claims-heard record; integration tests of word crossing with a visiting kin and of two lives of one world in which knowing of a claim kept the outsiders away; the roundtrip of a schema-63 save; a forty-day digest comparison on a village of 1,000.

**Open:** AU step two, the agreement itself: seeking terms, the meeting, packages of leave, ratification by each custom.

## 2026-10-10 — M5c slice AU, step two: agreements between polities

**Goal:** the agreement of ADR-0020 §6: one shared record and a law on each side, each decided by its own custom, in force only once each side has heard of the other's decision.

**What changed:** the issue *claimed from us*; seeking terms, by an elder who may propose and would sponsor some package, with the one of the other settlement they know best; up to eight packages of leave (either side's claims, or both, for a year or five) weighed by each negotiator's household forecast and the support they expect at home; each side's law (`core:policy/word_given`), word of each decision carried by travellers, and failure or ending recorded with its reason; leave in force lifts the discount and the trespass for those who know their own law. Saves schema 65, content API 62. Also fixed: a claim's proposal was told before its places were named.

**Findings:** the first build let anyone holding the issue seek terms, and three meetings in two years parted with none, one over a clay pit the food forecast weighs at nothing; seeking is now a move weighed like any other. In six years of each demo world no agreement was made: villages counter-claim the places they share within weeks, every claim passes, and leave between two claimants grants nothing either lacks. Nothing was tuned; a cost to contested claims (views in stances, force) or something to give for leave (gifts) is what would bring agreements.

**Evidence:** unit tests of the record and its codes; integration tests of an agreement sought, passed by both gatherings and in force once kin carried word both ways (and no trespass under it), and of a meeting that parts with none and is remembered; the roundtrip of a schema-64 save; the full suite, clippy and the smoke seeds; a forty-day comparison on a village of 1,000, the same after re-encoding.

**Open:** AU step three: the observer's view of agreements and both law histories, views weighed in stances (ADR-0020 §3), failure recorded on each side once heard.

## 2026-10-10 — M5c slice AU, step three: agreements in the observer, views in stances; slice AU complete

**Goal:** make what people believe of another polity count where ADR-0020 §3 says it does, in stances on agreements, and show agreements to the observer.

**What changed:** a view's warmth (helps us over harms us, and keeps its word past even) adds `w_regard` times itself to a stance on an agreement with that polity, kept with the stance (saves schema 66); a negotiator weighs their own view too. The relations classifier names a polity bound by an agreement in force *under agreement*, and the government panel lists each agreement with its terms, where it stands, and both sides' law histories side by side (wire 1.58).

**Findings:** in the test villages, a negotiator from a village whose people all believed the other harmed them still agreed to terms, and their own gathering turned the agreement down: ratification, not the negotiator, carried the village's view (13-01 §5). Failure recorded on each side only once heard is not built; a failed agreement's laws lapse at once.

**Evidence:** classifier unit tests for the new label and reasons; integration tests of the label and both histories for an agreement in force, and of a wary village's gathering turning one down with every stance keeping its view; the roundtrip of a schema-65 save; the web unit test decodes agreement lines.

**Open:** slice AV, performance: gifts and recurring transfers carried by people, which would give one-sided leave something to be traded for.

## 2026-10-10 — M5c slice AV, step one: goods for leave, and payments carried

**Goal:** give one-sided leave something to be traded for, and perform what an agreement gives with real goods carried by people (ADR-0020 §7).

**What changed:** two clause kinds, a gift once and a transfer every `transfer_days`, of the good a polity's common store holds most, offered for leave only when the giver keeps a store in force and the receiver keeps one too; each household weighs its share. A payment falls due when the agreement comes into force (a transfer again on its days); each midnight the paying store sets aside what it holds of it into the payment, a ledger holder of its own on the new `agreement` channel that spoils in the open; the store's keeper, or else the one who agreed to the terms, may choose to carry it to the other's hearth (the new `carry` behaviour), where it goes into the other's store; one not handed over within `deliver_days` is missed and its cause kept. Saves schema 67, content API 63.

**Findings:** the first `carry_points` (3) never outweighed a walk of an hour and a half each way, so nobody carried; it is 12, the longest allowed walk's cost plus a morning's work, recorded as a design prior. In the AU test world where one village claimed what the other worked and the meeting parted with none, grain on offer did not change the outcome: the counterpart held the agreement against what they hold dear, which a household's share of 400 kg did not outweigh, and the seeker's own people opposed giving that much. Nothing was tuned.

**Evidence:** integration tests of a gift and a transfer set aside, carried by the keeper and met with every kilogram accounted for, and of a transfer from an empty store falling due again and missed for that cause, each saved, loaded and lived on alike; a unit test of how goods weigh in a household's forecast; the roundtrip of a schema-66 save; the full suite and clippy; a forty-day comparison on a village of 1,000.

**Open:** AV step two: views written by performance, word of a miss crossing with travellers, the tributary label and both burden ratios, payments in the observer.

## 2026-10-10 — M5c slice AV, step two: performance seen, the tributary label, payments in the observer; slice AV complete

**Goal:** let what an agreement's payments do shape what people believe of the payer, and show the burden of paying and each payment to the observer (ADR-0020 §3, §7; research 13-01 §1.5, 13-02 §2.1).

**What changed:** a payment handed over in full, or missed, is evidence to those of the receiving polity who know its law deciding the agreement that the payer keeps its word or does not, and a gift handed over that it helps (content API 64). A polity paying a yearly transfer under an agreement in force is labelled *tributary*, its burden given as T/Y and T/(Y − C) or a subsistence shortfall; the receiver says what it receives. The government panel lists each agreement's payments (wire 1.59).

**Findings:** in the demo worlds lived six years with goods on offer, the larger villages kept common stores of up to 11 t of grain, but every meeting (five, in the M5a world) parted with none and the seed-9 world held none; goods for leave do not unblock the funnel, which stops upstream.

**Evidence:** integration tests of views after payments met and missed, the tributary label and burden, and the panel's payment lines; classifier and views unit tests; the web unit test decodes payment lines; the full suite, clippy and the smoke seeds.

**Open:** slice AW, crossings (bridges by system and span, their load computed per bridge).

## 2026-10-10 — M5c slice AW, step one: crossings over water, and their physics

**Goal:** let the ground people walk on change, so a river too big to wade can be crossed, and give a crossing a structure that rots and fails (the settlements brief §1.7; research 11-07).

**What changed:** bridge systems are a content kind, the log footbridge the first (content API 65). A crossing is a record of its own over a river's cells (saves schema 68). The walking grid is laid with open crossings' decks and laid again whenever one opens or gives way, and routes and travel fields are kept against one routing revision (ADR-0004 §7). Its logs are checked as a simply supported beam each midnight and as someone steps on, rot daily, and a crossing that gives way drops whoever is on it (a new cause of death, a fall), stops every walk across it, and is told in the chronicle (ADR-0009 §9).

**Findings:** two new 20 cm logs over 6 m carry a walker about 19 times over, so it is rot, not load, that decides when a log bridge fails: at 5 % of the section a year, about 12 years over the longest span, inside the 10–20 years 11-07 gives untreated log bridges. With a crossing left open while rotten, a villager stepped on first: people route over a crossing once it is open.

**Evidence:** unit tests of the crossing record, the beam relations (the cube of section lost, doubling the span) and the builders' sizing; integration tests of a crossing walked over, failing at midnight under its own weight with routes closed, and failing under the one who steps on it; the roundtrip of a schema-67 save; the full suite and clippy.

**Open:** AW step two, households building log footbridges where their own walks would gain.

## 2026-10-10 — M5c slice AW, step two: households build log footbridges

**Goal:** let households build a crossing where their own walks would gain, and keep it or not (the settlements brief §1.7; research 11-07 §1.1, §2.3, §4.2).

**What changed:** each walk counts, for the walker's household, the river cells it wades, fading as what it holds of the places it works does (saved with the crossings, schema 69). At its yearly review a household weighs a log at each: the wades a year it holds there, times the seconds a wade takes over walking a deck, over the years the log would last at the quality its people would lay it, against the hours it takes; it begins the best that repays it. Its people work on it as a chosen activity (a new behaviour, `bridge`); its logs' quality is drawn from their building skill when it opens (content API 66: a bridge system's `skill`), and the chronicle says whose household finished it.

**Findings:** measured before designing and after: logs only ever cross wadeable streams (every river too big to wade is wider than 8 m), where they save 13–22 s a wade. In the village of 1,000 nobody waded anything in forty days; in the M5a and seed-9 demo worlds most households wade, but most wades are of brooks under 2 m, below any authored bridge, and the most waded log-spannable place held a few hundred wades a year of all households together, a few hours of walking against a log's 70 hours over about 15 years. No household built one in two years in either world. Half of sixteen river valleys have no log-spannable stream at all.

**Evidence:** a test world where a household remembering many wades begins, builds and opens a log (five days, 70 hours, quality 0.95) and one remembering few begins nothing; unit tests of the wade record, a crossing's life and the expected quality; a schema-68 save loads; forty days of the village of 1,000 match step one's in all 50 section digests; the full suite and clippy.

**Open:** AW step three, a polity's public work for a crossing beyond one log, and the observer's view of crossings.

## 2026-10-10 — Fix: walkers stepped between a river's cells

**Goal:** make rivers too big to wade the barriers the model has said they were since M1, found while measuring what the trunk river cuts off for AW step three.

**What changed:** a diagonal step passes through one of the two cells at its corner, so it is walked no faster than the better of them allows and not at all when neither can be walked; straight lines that straighten routes, and the cells a walk is traced over for wades and crossings, keep the same rule (ADR-0004 §7).

**Findings:** before the fix, the M5a demo's map had 522 places where a walker crossed the river too big to wade in one 13-second step and 2,648 where a stream was crossed dry. After it, the seed-9 demo world's two villages cannot reach each other at all; land across the river from a village is far, so a year of the village of 1,000 breaks 308 fields, not 649, with the same people at the year's end; and a year costs 390 s, not 265, mostly in the weeks after loading an older save. Households now wade five times as often, and a village's wades at one stream would repay a log though no household's alone would. The M5a and M5b demos ran before the fix and were not re-run.

**Evidence:** a test of a river running corner to corner, too big to wade and small enough; the corner-aware trace; the full suite (tests of visits, buying and diffusion moved from world 3, whose camps are now three hours apart round the river, to worlds 9 and 10); clippy; the ten smoke worlds; a ten-year dashboard quick look passing seven rows, moves amber where founding groups were placed on opposite banks.

**Open:** AW step three: a crossing the village builds together, and the observer's view of crossings.

## 2026-10-10 — M5c slice AW, step three, first part: crossings in the observer

**Goal:** show crossings, which only the chronicle mentioned, so a crossing being built, open, rotting or fallen can be watched.

**What changed:** wire 1.60. The snapshot carries a crossings revision and `GetCrossings` lists each crossing with its state, owner, members, condition and margin, and the kernel's words for it. The map draws each one's members from bank to bank, fainter while being built, greying with rot, dark once it gave way, and the pointer readout names the one under it.

**Evidence:** a host test of the list and its words for a log laid by hand; web unit tests of the decoder, the drawing and the pointer's hit test; the full suite, clippy, the web build and unit tests, and the observer and earthworks e2e.

**Open:** AW step three's second part, a crossing the village builds together.

## 2026-10-10 — M5c slice AW, step three, second part: crossings built together

**Goal:** let a village build a crossing where its households' wades together would repay one though no household's alone would (research 11-07 §4.1: household or village cooperation, labour contributed).

**What changed:** the issue `fords` and the law `build_crossing` (content API 67): its sponsor names a site their household wades, each household forecasts it at the food the hours it saves or asks could bring, and once passed the polity begins it, one at a time, each household asked an equal share of the work. People who know the law give their household's share as they choose, weighing the gathering's word as a levy's payment is weighed; the hours each household gave are kept (saves 70).

**Findings:** the first measurements caught three errors before commit. An hour of walking was priced at a momentary choice's weight for every hour of a year. Crossings could be begun while others stood unbuilt, a cell apart. And the template bore on reciprocity, which the core content defines as giving back (a NUDGE, corrected after the measurement showed it decisive). Priced honestly, no household's stake in a log footbridge reaches a stance, so votes follow regard for the sponsor. Without the rule that a site must repay its work for the village, Willowford built one at every site its people waded; with it, two in two years, each in days.

**Evidence:** a test village where a law to build is forecast, passed by hand, begun, and built by several households' shares; a schema-69 save loads; the full suite and clippy; two-year measurements of the seed-9 and M5a demo worlds.

**Open:** a crew limit; the trestle over the trunk river and the places reachable only across a crossing; giving up a stalled crossing.

## 2026-10-10 — M5c slice AW, step three, third part: crossing crews

**Goal:** close the gap the previous step recorded: as many people worked on a crossing at once as chose to, so 82 hours were done in a morning.

**What changed:** a bridge system names its `crew` (content API 68; five for a log footbridge, research 11-07 §2.3). At most that many choose to work on one crossing in a day; anyone else who would is told it is full, a new reason in the why panel (research 11-11 §1.3: progress is limited by the usable work front). The day's count is kept with the crossing (saves 71). The chronicle's sentence for a crossing that gives way now says whose it was. `civ-host neighbours` now reports relations between polities each year, and every agreement at the end.

**Findings:** the first build counted the crew as people arrived, so everyone who chose the work in the morning, before the first of them got there, still worked; it is counted as they choose instead. Measured over two years, the demo worlds' village crossings now take four to six days, within the research's one to six working days, where most were finished the morning they were agreed.

**Evidence:** a test village whose crossing gets no work while its crew is held full, which fails with the limit removed; no day's crew over five; a schema-70 save loads; the full suite, clippy and the ten smoke worlds; two-year measurements of the seed-9 and M5a demo worlds.

**Open:** the trestle over the trunk river and the places reachable only across a crossing; giving up a stalled crossing.

## 2026-10-10 — M5c slice AX, the M5 demo: lived again, and the agreement funnel

**Goal:** live the M5a and M5b demos again on the corrected walking, and find why no agreement between villages ever reached a gathering (M5's fourth part is a treaty failing ratification).

**What changed:** a household some of whose people are going hungry no longer weighs another village's claim when choosing where to gather (research 04-09 §5.3). A test world shows a gathering turning down terms its negotiator expected to pass, by what those who came believe of the other village, with both law histories side by side.

**Findings:** on the new walking the M5b demo's villages never meet, and the M5a world made no agreement in thirty years. The funnel is closed by design: a village counter-claims the ground it shares and then holds it as its own, so leave between two such villages grants nothing. Opening it (contested ground kept off until leave) brought meetings and an agreement, but the probe world's crowded village emptied that year; so did it with the hunger rule alone, in three of four lives from the same save, so the village was fragile and the change could not be judged by it. The rule stands on plausibility: with no cost to contesting ground, each side keeps its own claim; force comes in M6.

**Evidence:** the full suite, clippy and the ten smoke worlds; six-year probes of the M5a demo world from years 11 and 21; the thirty-year demo and twin re-runs.

**Open:** enclosures (slice AX's works); a lived failed ratification waits for contested ground to cost something.

## 2026-10-10 — M5 closed; the fortification kit moves to M6

**Decision:** enclosures were planned as M5c's last works. In M5 nobody takes from another village's stores, so a palisade round a village keeps out no taker; every household's forecast of an enclosure law would be a loss and nobody would build one. Built now, its design would be untested by use and likely rebuilt when M6 brings force and sieges. It moves to M6 with its design carried over (plan §9).

**M5 as built:** several settlements with moves, visits, marriage and splinter founding (M5a); buying by report, fetching to resell, and diffusion of techniques and style through contact (M5b); claims over wild ground, agreements ratified by each side's own custom and performed with real goods, and log footbridges built by households and villages (M5c).

**Open:** the trestle and other bridge systems; per-polity currencies; a treaty failing ratification in a lived world.

## 2026-10-10 — M6 designed: water and sickness first

**Goal:** design M6, Towns and their troubles, from the research before building any of it.

**Decision:** four briefs (health, fire, war, the observer) read the water, sanitation, disease, hydrology, fire, war and observer reports. M6 is split in three, each with its part of the demo: M6a, water and sickness (a cholera outbreak traced to a well); M6b, fire, masonry and floods (a great fire leads to a masonry code); M6c, war and conquest (a siege ends in annexation). M6a comes first because floods rise from its rivers by the day, sieges turn on its wells, and every later hazard is watched in its Incidents panel. ADR-0021 decides water and sickness: sources people choose, a saved aquifer, wells as pits with parts, conserved loads, diseases as content with infections no choice reads, suspicion each person tallies from what they saw, and responses only through existing pipelines. ADR-0015 is amended so that incidents of every kind keep its three layers, with episodes and typed links recorded when they happen.

**Guardrails kept:** no infection without an introduction, and the observer's plague tool targets a person, never a source, so a well is traced by people or by the observer's page, not chosen. No world gets a scheduled outbreak; the epidemics row stays grey unless someone introduced a disease.

**Evidence:** the briefs' key citations checked against the reports (plan §9, "M6 design").

**Open:** M6a's four slices (AY to BB), starting with a clean re-measure of the 3×1,000 bench; M6b and M6c are designed when reached.

## 2026-10-10 — M6a slice AY, step one: water under the ground

**Goal:** give each world a water table and rivers that rise and fall, before anyone draws from them.

**What changed:** what the soil cannot hold on a day now drains to a shallow aquifer (one head per 128 m patch, in three units of ground whose conductivity and storage each world draws within the hydrology report's priors) or runs off. Heads exchange with their neighbours and the rivers, seep out where they meet the ground, and make springs there. A runoff store for the world turns the day's runoff and groundwater into the rivers' flow against their mean. Saves 72, content API 69.

**Findings:** the bench of 3,000 people measured alone takes 1,287 s a year (slice AL: 1,179). The water balances to the cubic metre over thirty years. Homes on the valley floors sit 1–4 m above the water table, as early dug wells were. The rivers are flashy, because the silty lower slopes hold almost nothing. Springs are plentiful, 8–24 a square kilometre.

**Evidence:** unit tests of the storage equation and the accounts; thirty-year probes on two seeds; depths on four; forty days lived from one save by the build before and this one, the same in every section but the content and the land; the full suite, clippy and the smoke worlds.

**Open:** sources people choose and use that flexes (step two), wells (step three), the observer's view (step four).

## 2026-10-10 — M6a slice AY, step two: water people choose

**What changed:** springs became sources. People fetch from the nearest spring that flows and has water left today when it is nearer than the river, and a spring gives only what flows to it in a day. Every draw is logged as a use of its source, which no polity may claim. What a household uses a day now falls as its walk to the water lengthens (content API 70, saves 73).

**Findings:** villages are founded within 90 m of a river, so a spring nearer than the river is rare. On one of three demo-like worlds, springs gave two-thirds of the water; on the other two, none. Nobody walks far enough yet to use less than 20 L.

**Evidence:** tests that a spring gives its day's water and then sends people to the river (the cap checked by breaking it), that a dry spring is left alone, and that draws save and load exactly; a year on three worlds; forty days from one save, changed only in the water rate and the draws logged, at the same speed; the full suite, clippy and the smoke worlds.

**Open:** wells (step three), the observer's view (step four).

## 2026-10-10 — M6a slice AY, step three: wells

**What changed:** households dig wells. A well is its own record: a 1.5 m shaft beside the home, lined with split timber as it goes. Once a year a household weighs one by the walking and hauling it would save over its lining's life against the hours to dig and line it, at the depth it expects water at. People dig it in sessions. It meets water where the water table stands above its floor, or is dug deeper, or given up. Its household, its kin and anyone short of water draw from its column, and what they draw leaves the water table at midnight. Its lining rots until it is relined or falls in. Content API 71 (a `well` kind, a well-digging technique founders know, the work on a well), saves 74.

**Findings:** at first nobody dug, because founders learn a technique at the age of the work it gates, and nothing counted a well's work. Then digging outscored hunger, because each session counted the whole lining's life of saved walking. Each hour of work now weighs a year's saving. On three demo-like worlds, 44 to 72 wells were begun in two years by about 70 households each, 1 to 8.5 m deep, and none came up dry. One village high above its river digs none. A famine on one world was 12 people worse on average with wells, within the runs' spread; its harvest and the day it began were the same.

**Evidence:** physics unit tests for the column; integration tests for the weighing, digging, meeting water or giving up, drawing, the water table giving exactly what was drawn, rights, relining and falling in, and exact saves; two-year probes on three seeds with and without the lift; baseline runs of the build before for the famine; the full suite, clippy and the smoke worlds.

**Open:** the observer's view of sources and wells (step four); covers, curbs and silt with contamination (slice BA).

## 2026-10-10 — M6a slice AY, step four: the observer's view of water

**What changed:** wire 1.61. The snapshot carries a water revision, which changes when a well changes and with each day. `GetWater` lists every well with its state, the water standing in it and its lining in words, every spring flowing today with what flows to it and what was drawn there, the places at the water's edge drawn at today, and the rivers' flow against their mean. The map draws wells by what has become of them, springs and the places drawn at, and the readout names each and the rivers' flow. The inspector says where a person's household went for water today, what each of them uses and what it holds. The dashboard has a water row, reported and not graded, because the use it reports follows an authored curve set inside the research's 10–30 L prior. The observer reads a well's water through the same rule the kernel's wells use.

**Findings:** on the dashboard's five worlds over two years, wells gave 37 % of the water, springs 3 % and the rivers and lakes 60 %; 71 wells were open and 19 being dug at the end, none given up or fallen in; every household still used 20 L a day.

**Evidence:** a host test of the query and the inspector's line on a well and draws set by hand; web unit tests of the decoding, the drawing, the hit tests and the words; an end-to-end test that a lived world serves the water to the map and the inspector; the row's unit test and a two-year dashboard; the full suite, clippy, the schema check and the smoke worlds.

**Open:** the Water lens (coverage per home) is slice BB's; what people know of others' draws and suspect of a source is slice BA's. Slice AY is complete.

## 2026-10-10 — M6a slice AZ, step one: diseases and infections

**What changed:** diseases became content (content API 72): cholera and bacillary dysentery, each with its own clocks from the epidemiology report, the share of infections with symptoms, the share of the ill severely so, a daily chance of dying while severely ill, how long an infection protects, and how strongly it passes between people who share a home. An infection is a record of its own: how it came (the observer, or a household's shedding members), its course drawn when it comes, and how it ended (saves 75). Each day the severely ill may die of it by a draw of their own, a course that has run ends, and whoever is exposed draws once. The ill keep to their beds. A death by disease names the disease in the chronicle and the inspector. The observer's plague tool brings a disease to one person; no world has one until then.

**Findings:** introduced into a lived village of 99, cholera barely passed within homes (9 % of household contacts), so its outbreaks died out within a week; dysentery at first took the whole home almost every time (84 %), because it is shed for about 13 days, and its household hazard was lowered to give 46 %. Neither leaves the home until the water route exists.

**Evidence:** unit tests of the lognormal clocks, the order of a course and protection; integration tests for no case without an introduction, the observer's infection and its refusal, the ill abed, a household taking it, a death by disease named in the record, and exact saves; the content kind's ranges; thirty-introduction probes of each disease; the full suite, clippy and the smoke worlds.

**Open:** loads and the water route (step two); tending, incidents and outbreak episodes (step three); the observer's view (step four).

## 2026-10-10 — M6a slice AZ, step two: what people shed, moved through ground and water

**What changed:** each disease now has a load, counted in doses (an amount that, drunk, is a hazard of one), in each household's heap beside its home, each well, each river reach and each household's stored water, kept by where it was drawn; loads soaking through the ground are on their way to a well or river until the day they arrive (saves 76, content API 73). Each midnight loads decay, those underway arrive, whoever sheds adds the day's shedding to their household's heap, a wet day washes a share of each heap to the wellheads and banks within reach and no higher, and a share soaks in toward the wells and rivers within reach and no higher, arriving after the hydrology report's travel time through that ground, less what dies on the way. Water drawn carries its share of a well's or reach's load home; what each person drinks of it is their dose, summed with the household route and drawn once, and an infection by water names the well or reach most of it came from. A day's moves along each way are recorded.

**Findings:** in a village of 106 lived two years (24 wells), twenty cholera introductions infected 153 people, 94 of them by a well and none by the river, which no heap lay within reach of; six outbreaks reached 14 to 43 people, each when the person it was brought to was ill and their heap lay above a well others drew from. Twelve dysentery introductions infected 286, 216 by wells, four outbreaks reaching 41 to 69 people, since it is shed for weeks. At the map's 8 m grain one step of ground decides whether a heap reaches a well: the test household's own well lay 5 cm above its home, so its own heap never reached it. Nothing changes in a world where nobody is brought a disease.

**Evidence:** unit tests of loads, stores, decay and merged moves; integration tests of a wet day washing a heap into the well below it with nothing lost or made, its drawers carrying the load home and nobody else holding any, travel time and decay through slow and fast ground, a household drinking a heavy load and every member's record naming the well, no load in a world nobody sheds in, and exact saves; the content ranges; a digest comparison of forty days of the village of 1,000; the probes; the full suite, clippy and the smoke worlds.

**Open:** shedding where people work and not only at home, covered wellheads, lakes as sources, food and hands; tending, incidents and outbreak episodes (step three); the observer's view (step four).

## 2026-10-11 — M6a slice AZ, step three: tending, fluid replacement and outbreaks

**What changed:** households tend their sick: a member sits with those ill at home, and each infection records who came first, the hours given each day and any treatment the carer knew (content API 74). The death of the severely ill is now drawn for the day just lived, so that day's care counts, in proportion to how much was given. Fluid replacement is a technique nobody brings: found only after very long tending, or given by the observer, then learnt by tending beside someone who knows it and by children at home, it brings cholera's daily risk to a twentieth. Every case is part of an outbreak in its settlement, which begins with a case while none is open and ends once no case has run for an incubation; the chronicle tells it when it begins and when it ends, with its counts (saves 77; ADR-0021 amended with that rule).

**Findings:** care given all or nothing at two hours left people dying on days they were tended an hour, in households where five others were ill; proportional care replaced it. Twenty introductions into a village of 106 then killed 9 of the 41 ill with tending alone, and 2 with fluid replacement known to everyone, about the 1971 refugees' 3.6 %, with the same number infected. Inserting the new technique exposed an error-path bug in the content checks, which compared techniques by position after one had failed to compile.

**Evidence:** a unit test of proportional care; integration tests of tending, care saved exactly, death without care that counts, fluid replacement by whoever tends, learning it in twenty hours, and an outbreak's whole course; the content ranges; the probes; a digest comparison; the full suite, clippy and the smoke worlds.

**Open:** tending by kin from other households and the carer's exposure; the observer's view (step four).

## 2026-10-11 — M6a slice AZ, step four: the observer's view of sickness

**What changed:** the observer sees sickness and brings it (wire 1.62). The inspector tells each of a person's infections in the kernel's words: where it stands, how and where it was taken, the care given and the outbreak it is part of. A well's readout says what fouls its water, in doses and how much water holds one. The observer's hand lists the content's diseases and brings one to someone, refused while it runs in them, in the kernel's words. This closes slice AZ.

**Findings:** the first end-to-end run drew an infection without illness (cholera's prior is a quarter falling ill), which the spec now accepts, and showed "one of 1 cases", now "the only case so far of an outbreak".

**Evidence:** a host test of the command and its refusals and the inspector's line; contagion tests of a fouled well's words and of the well named by those who drank from it; web unit tests of the decoding and the command; an end-to-end spec; the full suite, clippy, the schema check and the smoke worlds.

**Open:** what people see of sickness and suspect of a source (slice BA); the Incidents panel and a map of outbreaks (slice BB).

## 2026-10-11 — M6a slice BA, step one: sickness seen and told

**What changed:** a household's members see someone of theirs abed, as a claim that someone of the household lay sick from a day; its close kin elsewhere learn of it at a death of it; and word of it goes round at home and at the hearth while it is news, thirty days (saves 78, content API 75). Nothing acts on it yet.

**Findings:** founding households are whole families, so no founder has close kin in another household; the test sets one on record. The kin index was read without being brought up to date first, which the death now does. In a village of 100 at one hearth, word of a household's sickness reached nearly everyone within twelve days.

**Evidence:** unit tests of the claim's lookup and letting go; integration tests of first-hand seeing, telling, letting go and kin at a death; a probe; the full suite, clippy and the smoke worlds.

**Open:** who draws where and suspicion (step two); responses, issues and policies, the drought tool and the observer's view (steps three to five).

## 2026-10-11 — M6a slice BA, step two: who draws where, and suspicion

**What changed:** each household holds the other households it sees drawing water where it does. Someone who hears of a household's sickness tallies the sources they know: of the households they know to draw at each, how many had sickness lately, against those elsewhere. When a source's share is well above the rest, over a minimum count, they suspect it, and say so once with their counts, which word carries (saves 79, content API 76). Nothing acts on a suspicion yet.

**Findings:** in a village of 106 with a well for nearly every household, eight of ten cholera introductions stayed small. Two spread through four wells, and in each one person suspected a well nobody took it from: kin draw at each other's wells, so a shared well confounded the contrast, and the well that spread it had too few households known to draw there. This is the brief's "nothing to trace" risk, measured and left for the time-boxed demo.

**Evidence:** unit tests of the tally and of households seen at a source; integration tests of a suspicion formed with exact counts, told, let go and saved; a world without sickness holding none; a probe; the full suite, clippy and the smoke worlds.

**Open:** households' responses (step three); issues and policies, the drought tool and the observer's view (steps four and five).

## 2026-10-11 — M6a slice BA, step three (first part): passing over a suspected source

**What changed:** a household draws elsewhere when one of its people suspects its source and it knows another, and goes back to it only when every source it knows is suspect. The chronicle tells when the first of a household came to suspect the water it draws, with the counts (saves 80).

**Findings:** a household that knows several springs passes over each in turn as it comes to suspect it, never one already suspected, before going back to its own well; the test first assumed a single alternative.

**Evidence:** integration tests of passing over and of the chronicle's sentence; the full suite, clippy and the smoke worlds.

**Open:** covering a well, and reconsidering where to live after a death or a suspicion (the rest of step three).

## 2026-10-11 — M6a slice BA, step three (second part): a lid for a suspected well, moving away from sickness

**What changed:** a household that suspects its own well makes it a lid and curb as chosen work, after which its mouth takes a tenth of the runoff an open one would. A death of sickness at home, or a household's first suspicion of its water, sets it weighing where to live, with the sickness it believes at home counted against staying (saves 81, content API 77).

**Findings:** the research names a well's cover and apron as part of its construction and says mending a wellhead changes what its users drink, but gives no share; the lid's tenth is a design prior.

**Evidence:** integration tests of the lid owed, worked and told, of the covered mouth's share of runoff with every other place unchanged, and of the weighing's term; the full suite, clippy and the smoke worlds.

**Open:** issues and policies (step four); the drought tool and the observer's view of what people believe (step five).

## 2026-10-11 — M6a slice BA, step four (first part): closing a suspected source by law

**What changed:** the issues `sickness` and `source_suspected`, and the policy *close a source*: someone who suspects a source may propose that nobody draw there; each household stands on it by its own forecast in today's units (the walk to its other water against the sickness its people's tally believes the source brings, a believed death counted as `w_death` days of work), and once passed each person keeps it by their own weighing of the gathering's word, as a curfew is kept. A home also knows a few further stretches of the water's edge (saves 82, content API 78).

**Findings:** in the first probe the gatherings of an outbreak village closed two wells and the village's one known edge of the river; with nowhere else they knew to draw, the wells' own households went on drawing at them, about a thousand knowing breaches each. A home had known only the nearest cell of the river. With three further stretches known, nobody broke a closing. The closing of the well people truly took the sickness from passed 24 days after its cluster of cases; one wrong well and one stretch of river nobody took it from were closed too.

**Evidence:** an integration test of the forecast both ways, the proposal and its words, the save, keeping and breaking a closing; a household passing over its sources using more than one stretch of the water's edge; the full suite, clippy, the schema check and the smoke worlds; a ten-introduction probe.

**Open:** a closing stands until a founding body repeals it, and nothing proposes ending one once nobody suspects its source; `water_far` and digging a well together (the rest of step four).

## 2026-10-11 — M6a slice BA, step four (second part): a well dug together by law

**What changed:** households keep the walk to the water they last fetched; the issue `water_far` holds when one of them walks so far that its people use less water and a well beside the hearth would repay its work; the policy *dig a well* begins a polity's well, asks each household an equal share of its work (given as each person chooses, weighing the gathering's word) and lets all the polity's people draw there (saves 83, content API 79).

**Findings:** at first the issue was only whether a shared well repaid its work, and a shallow well beside the hearth repaid it even for households 25 seconds from the river, so every village proposed one in its first week; tying "far" to the walk at which people start to use less water (research 12-01 §2.1) left ordinary villages as they were. Held at 15-minute walks, three villages each proposed, passed and finished a well within about 230 days, a third to two-thirds of households giving its work.

**Evidence:** an integration test from the issue to the open well drawn at by right, with shares and saves; the six gathering tests that had changed passing again; the full suite, clippy, the schema check and the smoke worlds; a probe of three villages for a year as they live and with far walks.

**Open:** relining and covering a polity's well; the drought tool and the observer's view of what people believe (step five).

## 2026-10-11 — M6a slice BA, step five: the drought tool and what people suspect

**What changed:** the observer can hold back the rain for 3 to 24 months at a chosen depth: the weather's slow wet-or-dry spell is held dry while every other draw stays the world's own, each month it touches is marked as held, and the use is an influence record with a chronicle line. The weather panel tells the drought and marks its months; the inspector tells which water someone suspects, since when and on what counts (saves 84, wire 1.63).

**Findings:** holding the spell after its monthly draw, rather than skipping the draw, keeps the rest of the weather exactly the world's: unheld, the same world differs only by the held value's memory once it lets go. A month's record begins only on its first day lived, which the first test of letting go forgot. In three probe villages a year's drought at 2 sd let about 70% of the usual rain fall, cut the first harvest by 3-26% and the stores by 25-68%, and lowered the water table about half a metre, without anyone going short within fifteen months.

**Evidence:** unit tests of the hold, an integration test of the tool with saving and loading mid-drought, the host's command and weather report, the inspector's suspicion words, a web unit test and an end-to-end run of the observer; the full suite, clippy, the schema check and the smoke worlds; the probe.

**Open:** a drought over one settlement (the weather is the world's); one Incidents panel and the M6a demo (slice BB).

## 2026-10-11 — M6a slice BB, step one: one Incidents panel

**What changed:** one kernel query now presents takings and cases of illness in one shape, a page at a time, each with what happened, what people know and what their polity knows and did, in the kernel's words and kept apart; each incident has a page of stamped steps and typed links, and each outbreak a page tracing its cases to the water they drank, what fouled it as recorded beside who suspects it and what the polity did. The observer's Takings panel became the Incidents panel. Infections keep the household they began in (saves 85, wire 1.64).

**Findings:** a dead person's household could not be recovered from the records, so the case of someone who died of it lost its home and its household's word; the episode now keeps it. Midway through, the container's disk allowance filled (build output at 21 GB) and rustc failed without a message; deleting the dev-profile build and incremental caches freed it, and the kernel now builds on the test profile only.

The full end-to-end run found the knowledge test still counting the founders' techniques from before wells (11, not 12). Repeated smoke runs found a rare failure (2 runs in 14) where one coastal world ends its month with a household without water; it did not reproduce outside the smoke harness in 60 tries and is logged in the plan for investigation.

**Evidence:** an integration test from an outbreak the observer began through a fouled well to its pages, paged, saved and loaded; a takings case's page through the gathering's decision; host decoding and replies; web decoding and wording tests; end to end, the panel, a case's page and its outbreak's; the government and M4b demo views on the new panel; the full suite, clippy, the schema check and the smoke worlds.

**Open:** links from the chronicle, the Water lens, the epidemics row, and the M6a demo.

## 2026-10-11 — M6a slice BB, steps two and four: chronicle links and the epidemics row

**What changed:** a chronicle entry that tells a taking, an outbreak's beginning or end, a death of disease or the observer's bringing a disease now names its incident or outbreak and where it happened, matched by its stamp and person (the same event recorded twice, never a link inferred from nearness in time); the observer's chronicle opens it in the Incidents panel or centres the map on it (wire 1.65). The dashboard's epidemics row is built: each outbreak with five cases by water or more is judged by the share of households with a case among those that drew the disease at its commonest source against the rest, by households as Snow's water-company comparison was, and clusters at twice the rest's share or more; grey while nothing brings a disease, which on the dashboard is always, until imports exist.

**Findings:** the outbreak page from step one counted "households that drew there since it began" from the households' records of places they use, but those records are reckoned forward to today every day, so the count took in every household that had drawn there within about two years. The page and the row now read the drawing moves the kernel keeps, which say who drew the disease where and when; the page says so when an outbreak began before the moves kept.

**Evidence:** the outbreak integration test in the page's words and the row's split; chronicle links for the observer's bringing a disease, the outbreak's beginning and every taking; unit tests of the row's grey, green, amber and red; a world lived 75 days at Max after cholera was brought, judged as the dashboard does; web decoding tests and the sickness end-to-end test opening a case from the chronicle.

**Open:** the Water lens (who could reach which water, and who did come) and the M6a demo.

## 2026-10-11 — M6a slice BB, step three: the Water lens

**What changed:** the map has a lens control and one lens, Water, read per home with a legend naming its scope, period and denominator. *Could reach* gives each home's walk on the walking grid to the nearest water, and to the nearest its people may draw at by right when that is another; *did come* gives where its people drew water on each of the past 30 days. To make the second exact, each place a household uses now remembers which of the last 64 days its people worked there (saves 86); the lens query is wire 1.66.

**Findings:** in the test world every home was within a minute of water, but for three of eight the nearest was a neighbour's well; all eight drew at the river's edge, as the rights in force say they should. The first screenshots showed the lens drawn under the people and its legend over the tool bar, and one period line for both layers; the lens now draws on top, the legend sits at the top right, and each layer names its own period.

**Evidence:** unit tests of the record of days and the lens's words and counts; an integration test in a village with an open well, exact for a household given draws on chosen days; host decoding and replies; web decoding, banding and drawing tests; an end-to-end test of both layers, the legend and the readout; the full suite, clippy and the schema check.

**Open:** the M6a demo.

## 2026-10-11 — M6a slice BB, step five: the M6a demo

**What changed:** civ-sim's `cholera_world` example and an end-to-end demo bring cholera to one person in a village that has dug its wells, chosen by the observer (a home whose heap lies above a shared well) and on the first wet day; both choices are logged as nudges. Outbreaks now last while their disease is left in their settlement's heaps, wells and water; the outbreak page lists water a closing law named; the illness totals say what is known now.

**Findings:** brought at the end of a dry summer, cholera spread to nobody in four worlds; on a wet day it reached 44 people in the first world. It went from heap to well to household to heap through seven households' own wells. Nobody suspected a well; two people suspected the spring, which most households also drew at and no case drank from, and the gathering closed it at the second asking (nobody came the first time, while many were abed). The demo also showed the epidemic split into two outbreaks, the second not marked as the observer's, and the chronicle saying cholera had left while the wells held it: fixed by ending an outbreak only when less than a dose of its disease is left.

**Evidence:** the outbreak test under the new ending rule; a closing law's water on the outbreak page; three demo runs; the full suite, clippy, the web tests and the end-to-end tests.

**Open:** M6a is complete. M6b, fire, masonry and floods, is to be designed from its brief.

## 2026-10-11 — M6b design: fire, masonry and floods

**What changed:** M6b is designed from the fire and observer briefs, with research 12-03 (urban fire), 11-09 (building codes) and 11-08 (building materials) read in full. One ADR, ADR-0022 (fire, floods and storms), amends the weather (dryness and a daily wind from their own keys), M6a's water (fords on the day's flow), building components (masonry walls and tile) and earthworks (banks and ditches as lines). Plan §7 splits M6b into six slices: BC, a building burns; BD, fires people start and fight; BE, masonry, brick and tile; BF, floods and storms; BG, banks and ditches; BH, building rules and the M6b demo. Plan §9 answers the brief's twelve open questions.

**Findings:** the reports agree that there is no defensible fire rate per early-farming household (12-03 §2.1). Fires should come from the fires people use, and most should die where someone is there to see them. A great fire is "not a date on the simulation's disaster calendar". Huts with eaves a metre apart under dry thatch are the configuration in which a full-scale test burned twenty dwellings in about five minutes (12-03 §2.2). The risk is real in today's villages, and response and spacing, not tuning spread down, must answer it. Building codes were never one invention (11-09), and a disaster opens politics without passing laws. Masonry is a chain of assemblies, not a ladder (11-08).

**Evidence:** the ADR and plan entries cite each figure they rest on, checked against the reports. 07-05 §3.1 confirms that stone construction and sun-dried earthen units are early Neolithic, which is why founders bring them.

**Open:** slice BC.

## 2026-10-11 — M6b slice BC, step one: wind and dryness

**What changed:** each day now has a mean wind (speed, the direction it blows from, a gust) and a dryness: the water exposed thatch holds. The wind wanders by the day about the land profile's prevailing direction, and is the storm's on the month's storm day. Dryness drifts toward an equilibrium set by warmth and takes up rain at once. Both are drawn from keys of their own, so no other draw of the weather changes. Saves 87, content API 80 and wire 1.67 carry them, and the clock tells them in words.

**Findings:** the reports give no figures for a valley's wind or thatch's moisture (03-03 asks only for vector components and a separate gust; 12-03 §1.5 for fuel moisture that follows recent weather). Every figure is a design prior, flagged in the land profile.

**Evidence:** weather unit tests cover independence from the other draws, direction, speed, persistence, storm days and dryness by season; a save test checks exact round trip and an older save's fresh draw; the frame's words test; the web decoder test.

**Open:** step two, a building's fire.

## 2026-10-11 — M6b slice BC, step two: a building burns

**What changed:** in the kernel, a building the observer sets alight burns by stages, a minute at a time while anything burns. Its heat reaches roofs within 10 m by the gap between roof edges, carried downwind and summed over every fire near. Each threatened roof keeps an exposure store and catches by a hazard above its threshold, which dryness moves. Coverings burn away, timber chars as loss of section, half the infill goes, and the goods kept under the roof burn on a new `Lost` ledger channel. The awake inside get out and stay out; half of those still asleep when it is fully involved die of `Burned`. Fires caught from one another form a conflagration, and the chronicle tells each. Saves 88, content API 81.

**Findings:** the first integration run had huts 8 m apart in still air all catching. The threshold scaled from the landscape's mean dryness, and step one's fuel figures put that mean (0.40) above the moisture of extinction (0.35), so every threshold collapsed to about 1 % of its figure. Two fixes. A good's catch figure now holds at a fixed reference moisture (0.12), so it means the same in every climate. Thatch now dries within a day and takes up 0.015 of its mass a millimetre of rain: the core valley averages about 0.2, and one day in twenty is too wet to catch. A second finding: only goods with a sheltered half-life ever lie under a roof, so the `burns` shares first written for tools, firewood, fresh food and timber did nothing. They were removed, and the content check now refuses them. The tests' clock was also wrong: a world begins at six in the morning, so "noon" and "2 a.m." were 6 p.m. and 8 a.m.

**Evidence:** pure-model tests (heat by gap and wind, exposure and threshold, char, stages, outlines, the twenty-hut block, half-minute convergence); world tests (the block burns within minutes with every fire's cause, wider gaps, still air or damp thatch lose only the four lit, a hut's stages, damage, goods and chronicle, sleepers, 18 of 44 dying, and nobody staying in a burning home, an exact save mid-fire).

**Open:** step three, the observer's view: the fire tool on the wire and in the web, burning and burnt buildings on the map, fire incidents and conflagration pages.

## 2026-10-11 — M6b slice BC, step three: the observer sees a fire

**What changed:** wire 1.68 adds the Set alight command, each building's latest fire (alight, fully involved, burnt out) with the kernel's words, a fourth kind of incident (a building's fire) and a page for each conflagration. The web arms a map tool that sets the building clicked alight, draws roofs alight in flame and burnt buildings charred, and the Incidents panel lists fires and the fires that spread, with their pages and typed links. The chronicle's fire entries, the observer's hand and deaths by fire open what they tell of.

**Findings:** the knowledge layer of a fire has nothing to show until people notice fires (slice BD). It says so rather than borrowing from the truth. The map's click and the readout's hit-test agreed only once the canvas was measured after the tool was armed (arming moves the page).

**Evidence:** a kernel test reads every new frame from a burning block and a lone hut; a host test drives the command and the queries; web decoder, drawing and totals tests; an end-to-end run sets a hut alight from the map in a sixty-day village and follows it to burnt out.

**Open:** slice BD, fires people start and fight.

## 2026-10-11 — M6b slice BD, step one: fires from the fires people use

**What changed:** the bench was measured first (1,447.4 s for a year of three villages of 1,000, against 1,286.5 s at the start of slice AY). Then fires start where fire is used. A household's hearth is lit while any of its people is awake at home and banked otherwise, and each of them baking or firing pots there works a fire of their own. Each escapes at a small rate an hour, scaled by the day's dryness. Anyone awake in or within 3 m of the building puts an escape out at once, and only the kernel's count keeps it; a banked hearth's escape with nobody near catches the roof and burns as the observer's fires do. Saves 89, content API 82.

**Findings:** the ADR keyed draws by building and hour. Drawing a day's candidate minutes at midnight at the most a home's fires could give, then keeping each by what burns at its minute (thinning), gives the same fires at any speed for one draw per home a day, and the candidates ride the event queue so a save keeps them. Because "lit" means someone is awake at home, a lit hearth's or worked fire's escape is always put out; only banked hearths grow into fires. Three worlds gave 7 to 15 escapes per 1,000 household-years (ADR-0022's anchor is about 10), 1 to 4 of them catching.

**Evidence:** the scale by dryness in the pure model; world tests with raised rates: the same escapes and fires in five days at once or uneven steps, lit hearths always put out, fires kindled by escapes, and a world saved with escapes pending living on exactly as if never saved.

**Open:** noticing (sight, waking, the watch), the shout and the choices that fight a fire; the sweep of the rate over 1–100 per 1,000 household-years once fighting exists.

## 2026-10-11 — M6b slice BD, step two: noticing a fire and the shout

**What changed:** an escape left alone now grows inside for 2 to 15 minutes before it reaches the roof; anyone who comes by puts it out, as does someone asleep inside who wakes to it first (a draw of 5 to 30 minutes each). Anyone awake within 150 m sees a burning building; whoever comes to know of a fire shouts once, and everyone within 60 m who did not know hears, wakes or stops, and shouts in turn the minute after. Each is a record of a person, and someone keeps from home only once they have seen it burn. The fire's page fills its knowledge layer from those records. Saves 90, content API 83, no wire change.

**Findings:** the alarm needs a sight shorter than a shout carries to matter by day: at 150 m everyone a shout could reach has already seen the fire. At night it is what wakes neighbours. Interrupting people mid-walk would drop what they carry, as nothing holds goods on the ground, so someone carrying a load goes on to set it down. Most deaths in night fires still come from the share of sleepers caught when a hut is fully involved: about one death a fire at multiplied rates, a figure for the calibration sweep.

**Evidence:** a hut alight at noon is seen by exactly those awake within sight and heard by exactly those within earshot of them; at night, sleepers woken by their burning hut wake their neighbours; escapes grow before catching and some are put out while they grow, the same at any speed; a save with escapes pending lives on exactly. Eight worlds measured about 10 escapes per 1,000 household-years: three quarters put out at once, one in ten while it grew, one in ten catching.

**Open:** step three, the choices people make at a fire: leading out, water carried from stores and sources, stripping a threatened roof, carrying goods out, pulling down, keeping away.

## 2026-10-11 — M6b slice BD, step three: water carried to a fire

**What changed:** a new behaviour, carrying water to a fire. Someone who knows of a fire burning now weighs carrying a load to a roof it threatens: worth most for their own household's, half for close kin's and a quarter for anyone's, by how near the roof stands to catching, less the walk. The water comes from their household's store when it holds a load, else from the source they would fetch from. Half of each load stays on the roof, and each minute the heat on a wet roof boils its water off first; only what the water cannot take reaches the roof's exposure. Each load is recorded, and the fire's page tells how much was carried and where. Saves 91, content API 84, no wire change.

**Findings:** in a village as founded, homes 6 to 18 m apart, a lone hut fire seldom spreads, so water seldom decides anything. In a tight block beside the village in a strong wind, all 30 huts of five worlds burned with nobody carrying water and 20 with it. A first block placed across a river showed carriers walking 300 m around to a ford, which is right: water comes where people can walk. Dousing a roof already alight was not built: it is fully involved within the minute. In passing, two worlds made from one seed were found to diverge within hours; the scheduler's tie-break is seeded from each world's random identity by design, so probes now pair worlds from one save.

**Evidence:** a wet roof catches long after a dry one, or not at all; people carry water to a burning block and fewer huts burn than when nobody cares to; the conflagration's page tells the water; the same carrying at any speed and across a save.

**Open:** stripping threatened roofs, carrying goods out and pulling down; fire seen and told and fire caution; the fire row, the lens and the calibration sweep.

## 2026-10-11 — M6b slice BD, step four: stripping roofs and carrying goods out

**What changed:** two more choices at a fire. Someone may tear the thatch from a roof a fire threatens (their own, or another's with leave of someone of its household beside it), worth it only when the roof stands more than half-way to catching, since stripping costs the covering; a roof with no covering has nothing to catch. Someone may carry a load of their household's goods out from under a threatened roof of its; the fire, if it comes, does not reach them. Saves 92, content API 85.

**Findings:** with water at hand people carried water almost every time: it costs the household nothing, while stripping costs its roof. In five worlds no roof was stripped and two loads of goods were carried out. The choices are offered and weighed; when they win is for the calibration sweep to find.

**Evidence:** paired worlds from one save, one where stripping and salvage are worth nothing: nothing is stripped or carried out there; elsewhere what is done is of the block, against the fire burning then, the household's own goods a load at a time. With the default tuning stripping is so rarely chosen that a test asserting it happened failed about half the time; the test now makes stripping free in some worlds and salvage generous in others, by turns, so each mechanic is exercised whichever way the tuning leans. A person who can find no water source at all is still offered neither choice (the facts are gathered only where water can be had); left as found, since a settlement without a reachable source is rare.

**Open:** pulling a building down; fire seen and told and fire caution; the fire row, the lens and the calibration sweep.

## 2026-10-11 — M6b slice BD, step five: the dashboard fire row

**What changed:** the dashboard reports household fire escapes per 1,000 household-years and grades
the aggregate against the 1–100 reference interval from the fire research. It also reports how many
escapes were put out, how many buildings burned, how many fires spread from a neighbor, deaths and
observer-set fires (counted separately). With no household-years it is grey; rates outside the
reference interval are amber.

**Evidence added:** a unit test checks aggregation across worlds and both sides of the reference
range. The dashboard now has a fire row alongside its other hazard rows. This journal records the
implementation and test coverage; it does not claim a newly executed dashboard run.

**Open:** the planned calibration sweep, pulling buildings down, fire caution, the Help at a fire
lens, masonry, floods and the M6b demo.

## 2026-10-13 — BE/BF verification, fire-caution persistence and route caches

**Scope:** began from `main` at `bb27093` (BE `f0cb1da`, BF `a9c135b`, merged PR #13), on `codex/codex-development`. No milestone is declared complete by this review.

**Confirmed breakage:** BE added authoritative fire-caution memories and reads them when designing buildings, but never encoded or decoded them. Loading therefore forgot losses and building-years. Save schema 94 appends those records to the knowledge section and refuses invalid counts, wall kinds and duplicates. Saves through 93 migrate with no remembered fire losses: they contain no recoverable records. The regression failed against the pre-repair test binary (loading returned empty memory after six losses). It burns buildings, saves, loads, compares the memories and compares every raw section digest after resaving. A schema-93 migration check covers continued compatibility. Content API remains 85; wire remains 1.69.

**Other confirmed breakages:** the knowledge browser check still expected twelve techniques after BE added two founder techniques. It now checks fourteen, including rubble walling and mud brick, and leaves firing and lime burning for later learning; the focused browser check passes. The government browser fixture timed out after 120 seconds of preparing a world. BF advanced the hydraulic revision every day and included it in every route key, invalidating all travel fields even where walkability and costs had not changed. Navigation now derives its route key from effective ground factors and walking parameters, preserving step caches only when every ground factor is identical. Daily source, gathering-place and field facts still refresh. The focused navigation test checks unchanged costs under changed flows/depths, changed costs when fords or land become impassable, and identical keys after rebuilding. The government fixture passes (23.4 seconds on the focused run, versus its prior 120-second timeout); the full browser run also reaches its government page.

**A final kernel fixture failure:** the word-of-mouth test assumed some households could pay a 40% levy after a natural harvest. Two runs produced only correctly recorded inability to pay. The test now supplies prepared reserves while actual harvest and levy machinery runs, and explicitly controls whether a lean-season observation is held. It tests the grievance rule without prescribing a harvest result; production payment and food rules are unchanged. Validation is pending.

**Fire fixture variability:** the full suite later failed the three-world carrying comparison with eighteen huts burning in each arm, while loads were carried and the other fourteen fire tests passed. The unchanged binary passed on retry. The paired response fixture now fixes the world's identity, hence the scheduler's tie-break stream, while retaining ordinary fire and response parameters. All fifteen fire tests and the complete kernel workspace suite pass with that fixture. No production rate or water effect was tuned to obtain the assertion.

**Documentation:** README and plan now distinguish implemented masonry and flood/storm machinery from the remaining work; the dashboard's Fires row is explicitly listed. M6a remains the newest completed lived demo; no M6b capture is claimed.

**BF concerns found, to address next under the owner's expanded instruction:**

- The raised discharge is overwritten at the next daily land step even though a duration is recorded. The storm tool prints its direction but does not change the day's wind used by fires.
- Flood/storm observer links are inferred from an earlier influence's time rather than recorded causation. High-water incidents receive world-wide damage counts, goods spoilage goes to the most recent open reach rather than the building's reach, and peak stage is not populated. Flood episodes open on high flow without checking exposure.
- Flood spoilage runs inside structural checks, including checks invoked by fire; extra checks can repeat the daily loss. It needs a once-per-day cadence. The flood save decoder also lacks refusal checks for non-finite discharges and malformed incident/episode links.
- Crossing scour and the dashboard flood row are absent. Generated flood/storm wire types exist, but the observer has no command encoders or usable tool controls and does not render the decoded flood cells.

These are gaps to fix in vertical slices, not a reason to refactor BE/BF wholesale.

**Water failure captured and repaired:** repeated coastal seed-5 probes found the same founding household dry, with every member carrying 15 L while doing field work or keeping company. A failed walk had replaced the return-and-deposit activity with a wait; later activities retained or overwrote the cargo. Loaded walkers now retry without discarding their deposit target, using bounded waits. A stranded load resumes delivery before another task, while a known burning home keeps them waiting safely. Households cut off from the hearth by a closed ford use their own walking catchment for water and work planning. This preserves water and goods rather than accepting the smoke failure as a transient shortage. The regression passes: an interrupted load is delivered, normal household drinking is accounted for, and continuation across a save keeps every section identical.

**Validation:** generated schemas (flatc 25.12.19), formatting, clippy, web build and all 173 unit tests pass on the verification fixes. The earlier full browser run passed all 24 cases (9 demo-only cases skipped). After the delivery repair, the repeat passed 23 and hit the suite's four-minute timeout in the workshop case after compiling its fixture; the trace stopped at the first page connection. That case passes in 44.1 seconds with the compiled fixture. Thus all 24 cases pass on the current changes across that run and the cached retry, including new/save/load/recovery and both water views; no clean single-run pass is claimed for the repeated suite. Commons checks pass. The word fixture passes with controlled reserves. All ten smoke worlds pass after the delivery repair. The complete kernel workspace suite passes (`cargo test --workspace --profile simcheck`, including doc tests) after the controlled fire fixture repair. The ten-year smoke run was interrupted by an environment restart after coastal seeds 1, 2 and 5 completed and passed (seed 5's band had died out, which its per-world gate permits; the matrix survival gate was not reached). Its other worlds did not finish, so no ten-year matrix pass is claimed. The restarted required ten-seed, thirty-day smoke passes all ten worlds. The final complete workspace run finished after the environment restart; interrupted runs are not counted as passes. Earlier broad runs were interrupted for confirmed repairs, and an earlier complete run failed only the levy fixture; no full pass is inferred from partial runs.


## 2026-10-13 — BF repair: runoff duration and today's storm wind

**Found:** the flood command's influence recorded days, but its physical discharge override was discarded at the next daily step. The storm command printed a from-direction without setting the wind that drives spread.

**Changed:** active runoff overrides now store reach, minimum discharge, expiry day and the recorded influence. Today's ordinary routing applies those minima and propagates only the added flow downstream, without counting the natural tributary flow twice. A repeat on a reach replaces its override; a minimum cannot lower a stronger natural or upstream flow. The request lasts 1–365 days and expires at midnight on its exclusive end day. Save schema 95 appends these requests. Saves through 94 migrate without an active request: the influence never stored enough to reconstruct one. The storm tool sets today's wind speed, gust and from-direction while leaving tomorrow's latent wind and the monthly natural storm series unchanged. Strengths must be finite and positive; direction is in [0,360). Saved discharge arrays with missing reaches, non-finite values or negative values are refused; active requests also require valid reaches, flood influences and future expiry.

**Focused evidence:** a raised tributary adds the same extra flow downstream, holds for the requested days, expires and continues across a save with every section identical. A branching network stored out of topological order routes both imposed tributary flows once. A storm's chosen direction is today's; it saves exactly and next day's natural weather equals an unforced world from the same snapshot. Invalid command inputs leave every section unchanged. The malformed-discharge snapshot is refused. The full kernel workspace suite (including doc tests), formatting, all-target clippy, the ten-world release smoke, generated-schema freshness with flatc 25.12.19, web build and all 173 web unit tests pass before this commit.

**Open:** explicit origins on episodes and observer links, one physical uplift evaluation per storm, daily flood loss accounting and local damage counts, crossing scour, the dashboard flood row and observer controls. This repair does not complete BF or M6b.

## Development pattern that emerged

The project now develops in small, reviewable vertical slices:

1. Read the milestone's research briefs and current plan.
2. Put a cross-cutting, expensive-to-reverse choice in an ADR; keep tuning values and reversible implementation choices in the plan's decision log.
3. Add the model in the owning Rust domain crate, then connect it through `civ-sim`, saves and wire payloads as needed.
4. Give the observer the model's facts and commands. Keep rendering and wording out of simulation authority.
5. Add unit and integration checks, then run the relevant smoke worlds and preserve notable outcomes, failures and nudges in the plan.
6. Update the README and technical notes so implemented, partial and planned work remain distinct.

The most important process result is a growing evidence trail: source code, tests, smoke records, decisions and docs point to the same feature boundaries. The journal should continue to record both what improved and what a run exposed as a limitation.

## 2026-10-13 — BF repair: recorded origins and one storm evaluation

**Found:** flood/storm pages linked the first earlier intervention of that kind, even to unrelated later natural hazards. The uplift routine could tear a covering again whenever a fire or changed load invoked structural checks, and it made separate building incidents for separate covering groups.

**Changed:** flood and storm incidents/episodes store recorded provenance, including actual observer inputs propagated with added runoff. A weak minimum that adds no flow adds no attribution. A storm input is passed into its damage evaluation; natural storms carry none. Earlier snapshots' unrecorded origins remain unknown. Separate physical markers identify the covering group, calendar day and storm pulse; load checks consult those markers, not the historical incident list. Save schema 96 keeps them. One building evaluation records one incident when several covering groups tear, and refreshes shelter even when no structural member falls. Storm episodes represent their calendar day. Missing observation and peak-weather records are reported as missing instead of inferred sightings and rain. The decoder refuses invalid numbers, links, origin references and evaluation markers.

**Focused evidence:** nine hazard integration tests pass, including repeated checks before/after save, a multi-covering longhouse with one building incident, a later natural storm without an earlier observer's link, seven deliberately malformed historical/physical cases, and a schema-95 migration that preserves damage while reporting its origin unrecorded. The earlier runoff-duration, direction and malformed-discharge checks continue to pass. Formatting, generated-schema freshness (flatc 25.12.19), all-target clippy, web build and all 173 web unit tests pass. The unchanged third release smoke passes all ten worlds. Earlier smoke runs respectively found seven of eight coastal seed-1 households without firewood and one dry coastal seed-5 household; those failures are not erased by the later pass. A standalone probe captured the latter: all three members were empty-handed at the hearth, while their home stood under 41 cm of water and planning fell back to its unusable walking catchment. Refuge supply routing and the daily flood accounting repair are the next slice. No correction to those paths is claimed here. The complete kernel workspace suite, including doc tests, passes before this commit.

**Open:** flood damage on its daily cadence and above the actual floor, local and cumulative exposure counts, high-water stage/depth, memory that can fade, crossing scour, the dashboard flood row and observer tools/rendering. Fire pages should also keep the wind input that contributed to spread when their remaining reporting work is built; no cross-hazard origin completeness is claimed here.


## 2026-10-14 — BF repair: daily flood loss and supplies at a refuge

**Found:** a river command advanced wet-building and submerged-crop counters on every depth refresh. Structural checks, including those called by fire and storms, spoiled floor goods again. Loss was attributed to the latest open reach, and an old field peak refreshed household flood memory each day. A captured coastal seed-5 household had no water: all three members sheltered empty-handed at the hearth while their home stood under 41 cm of water; planning fell back to the flooded home's unusable catchment.

**Changed:** depth refreshes derive water only. Exposure counters advance once in the land's daily step; floor spoilage runs only in the daily building check, after high-water records update. Goods loss belongs to the building's reach and episode. Memory reads today's field water, letting old experience fade. Supplies use the existing hearth refuge while the home is wet, including interrupted loaded returns saved before flooding. They are deposited only after arrival. The household's home and ownership stay unchanged. Save schema 96, content API 85 and wire 1.69 remain unchanged; previously recorded counters are preserved.

**Focused evidence:** all twelve hazard tests and all-target clippy pass on the prepared source. The new checks cover one daily floor loss with no loss on extra checks, repeated river commands with no extra wet days, raw snapshot equality and wet-day continuation, and a carried water load handed over at the refuge while the home stays put. Replaying the captured dry household yields 48.79 L after twelve hours and 18.79 L after twenty-four; it was still dry at six hours while its members worked their fields. The complete kernel workspace suite (including doc tests), formatting, generated-schema freshness (flatc 25.12.19), all-target clippy, the ten-world release smoke, web build and all 173 web unit tests pass. The ten-year release smoke also completes: all ten worlds pass, including the matrix survival gate. Coastal seeds 3 and 5 died out (their per-world gates permit this); the other eight bands survived. The completed log was recovered after the environment restart; a redundant restart was stopped before it completed and is not counted as evidence.

**Open:** local/cumulative affected-asset counts and flood exposure gates, peak stage/depth reporting, kin refuge choice, crossing scour, the dashboard flood row and observer tools/rendering. The earlier coastal firewood failure has not been captured or diagnosed; no correction to it is claimed.

**BD preparation concern:** fire-task facts currently test whether someone knows any active fire, then consider exposed roofs globally. A two-scene fixture confirms that an unknown distant fire's roof is offered. Restricting the facts to known buildings and their nearby hot roofs passes that fixture, but fails the existing response demonstrations (eighteen buildings burned in both water arms; no roof stripped, four salvage loads). Keeping known burnt-out sources while their conflagration continued, changing the stored-water location, and batching sightings before reconsideration did not recover the carrying comparison. Those attempts are not landed. The knowledge work needs to preserve observed danger and usable response; existing assertions are retained. The independently tested no-water choices and monthly reporting remain separate preparations.


## 2026-10-14 — BD repair: fire choices without a water trip

**Found:** finding no known water source returned before any threatened roof was considered, suppressing stripping and carrying goods out as well as dousing.

**Changed:** the water trip is optional within each roof's facts. Carrying water considers only roofs with a trip; stripping and salvage retain their existing permissions, costs and walking terms. Stored water still supplies a dousing trip. This changes neither recorded state nor authored primitives: save schema 96, content API 85 and wire 1.69.

**Evidence:** controlled actual facts test an unavailable known walking catchment, then stored water; a decision fixture checks that only dousing disappears without the trip. The complete kernel workspace suite including doc tests, formatting, all-target clippy, pinned generated-schema freshness, the ten-world release smoke, commons checks, web build and all 173 web unit tests pass before commit. The preceding daily/refuge change passed all ten ten-year smoke worlds before this people change; an additional ten-year run on this slice is still underway and is not counted as a pass. This does not claim a physically waterless lived world or complete the response calibration.

**Open:** crew demolition, fire seen and told, remaining page and chronicle reporting, the Help at a fire lens and the ignition sweep. The distant-fire knowledge concern recorded above is still open.


## 2026-10-14 — BD reporting: the previous month's household fires

**Changed:** the month's first daily step reports the previous calendar month's recorded household escapes by settlement. It counts escapes, those put out, those that reached a roof, those that went out and those still growing. Observer-set fires have no household escape to count. A quiet month adds no entry, and the aggregate is not linked to a fictitious individual fire. Save schema 97 explicitly reads schema 96 without backfilling summaries; content API 85 and wire 1.69 stay unchanged.

**Focused evidence:** the monthly count and schema-96 migration checks pass on the preparation, including raw section equality and no invented history. All eighteen fire integration tests on that reporting preparation passed. The complete kernel workspace suite including doc tests, formatting, all-target clippy, flatc 25.12.19 schema freshness, commons checks, the ten-world release smoke, web build and all 173 web unit tests pass before commit.

**Knowledge preparation:** limiting hot roofs to an episode the person knows, with a local-scene fallback before the first spread record, passes all nineteen fire tests, including the unknown distant-fire check and the existing response demonstrations. A further direct sight bound fails those demonstrations again (eighteen burned in both water arms; zero strips, four salvage loads). The assertions remain intact. This preparation is separate from this reporting slice and does not complete named accounts or personal perception.


## 2026-10-14 — BD response: pulling a building down with a crew

**Changed:** an axe-equipped crew works outside an empty threatened building. It must belong to the actor's household, or one of its owners must remain awake on site. Every interval checks crew size, age, health, tools, occupants and leave; shared work is credited once per minute. Work needed follows roof area. On completion all parts are lost and a ruin remains; the fire page and chronicle record the final crew and total hours. Save schema 98 appends partial physical work and completed records, with an explicit empty migration through 97. Content API 86 authors crew size, hours per area and choice cost; wire 1.69 stays unchanged. The task facts and physical work use the same footprint-distance leave check.

**Focused evidence:** seven preparation tests pass: a lone worker cannot count; a crew's minute is credited once; partial work saves with identical raw sections and completes without double loss; leave must remain; occupants and missing tools prevent work; eight malformed progress records are refused; schema 97 loads without invented projects. Initial workers stood inside a neighboring burning roof and correctly interrupted their work; choosing a place outside every standing roof resolved that fixture. These tests schedule the actual activity rather than directly crediting work. The complete main-worktree kernel suite including doc tests, formatting, all-target clippy, flatc 25.12.19 schema freshness, commons checks, web build and all 173 unit tests pass before commit. The final release smoke also passes all ten worlds after the permission-facts adjustment. The first full run stopped at content fixtures whose pack header still named API 85; updating that fixture to 86 restores the intended diagnostics rather than relaxing the API check. A release smoke passed all ten worlds; a fresh build checks the final permission-facts adjustment. The fire browser and crash-recovery checks passed, while the create/watch/save/load check exhausted its four-minute budget at the Pause click after world creation and exploration; that failure is retained. A second concurrent retry timed out during map zooming; its trace shows basic interactions taking tens of seconds. With the background simulations and preparation builds temporarily paused, the unchanged lifecycle test passes in 59.7 seconds. All paused checks were then resumed. Fire, crash recovery and full lifecycle coverage have each passed across these runs; no clean single-run browser suite is claimed.

**Open:** default choice costs favor stripping, and a controlled crew is not evidence of spontaneous coordination in a lived fire. No autonomous-demolition or calibrated response claim is made. Named accounts, remaining fire reporting, the help lens and the ignition sweep remain open.


## 2026-10-14 — Dashboard reporting audit

BF already has a preliminary ungraded **Floods and storms** dashboard row. Earlier follow-up notes called the row absent; that was incorrect. It uses cumulative episode/incident counters and maxima against current land counts, so corrected local/exposure denominators, observer partitions and flood gates remain open. README and plan now distinguish that existing report from those planned repairs.

The Fires row excludes directly observer-set roofs, but currently counts their descendant fires, spread and deaths among natural losses. A small origin-accounting repair is being prepared with the ignition sweep, without changing fire behavior. No corrected dashboard counts are claimed in the crew-demolition slice.


## 2026-10-14 — Additional ten-year check of the no-water choices

The additional ten-year release smoke on `ba5cd14` completes with all ten worlds passing, including the matrix survival gate. Eight bands survive; coastal seed 5 and valley seed 5 die out within the per-world gates. This run was started before crew demolition and checks the no-water/daily-refuge source, not the later preparations. It was contended and briefly paused during the browser check, so its wall times are not performance evidence. The earlier journal entry correctly described it as pending when that commit was made.


## 2026-10-14 — BD knowledge: found burning, then told by contact

**Changed:** a direct sighting, being inside or waking to a burning roof creates an immutable dated account of its building. Its words assert no cause. Ordinary household and hearth contact carries the account with its source; merely hearing an alarm does not invent a named account, and no longer prevents a later direct sighting. Save schema 99 adds the fire reference, explicitly loading 98 without backfill and refusing missing, wrong or future references, dates and mixed claim payloads. Content API 86 stays; wire 1.70 appends HeardLine kind 7 under ADR-0001.

Task awareness now starts from the person's recent records and a connected physical fire scene. Historical episode grouping and spread diagnostics cannot extend that awareness. The final preparation passes all thirty fire tests, including the existing carrying/stripping demonstrations and a distant-fire fixture that changes episode grouping and clears historical diagnostics without revealing the distant roof. Earlier episode-based and direct-sight-bound attempts are recorded above; this replaces them without relaxing assertions. It remains coarse scene awareness, without individual sight bounds or terrain occlusion.

Fire pages date the escape, first recorded notice and alarm, physical stages, and recorded water, stripping, salvage and demolition work. Descriptions explain the physical action rather than reconstructing a choice score or blame from later losses. A long chain shows the first thirty work records while the summaries retain complete quantities. Named holders and contact-based telling appear in the knowledge layer; recorded roof-catching sightings retain their wording, separate from the absence of a recorded cause account.

**Evidence:** direct observation followed by contact retains the teller and origin without inventing a new sighting; telling saves with every raw section unchanged; malformed references are refused; hearing then approaching produces a direct sighting and named account; schema 98 preserves sightings without inventing named accounts. The thirty-test physical-scene preparation passes in 77.35 seconds. The first main-worktree suite stopped at a schema-identity assertion still pinned to wire 1.69; it now explicitly expects 1.70. The full current kernel workspace suite including doc tests, formatting, all-target clippy, both required commons checks and tests, flatc 25.12.19 schema freshness, web build and all 173 web unit tests pass before commit. The final release smoke passes all ten worlds. The actual fire browser test passes against the new host in 39.7 seconds, exercising the map, chronicle and incident page. Stage dates still use the current content's durations; no historical-duration reconstruction after changing content is claimed.

**Open:** the help lens and ignition sweep are prepared separately. Spontaneous crew formation, individual perception and complete response calibration remain unclaimed.


## 2026-10-14 — BD observer: Help at a fire

**Changed:** the kernel's current probe counts healthy awake adults at their homes whose directed walk is within five minutes, excluding existing fire workers. It reports eligible water or a stored load separately and reports exhausted route searches as inconclusive. It makes no worker reservations and forecasts neither willingness nor useful work. Thirty days of records count episode exposures at current household roofs, unserved exposures, actual helpers, applied water and earliest useful work. Completed demolition records contribute their recorded final crews; partial, unrecorded crew contributions are not reconstructed. Exposures with an observer-set fire are marked without assigning all their losses to that input. The web offers current and recorded-help layers, with empty/loading/error states inherited from coverage and guards against stale lens responses.

Wire 1.71 appends FireHelp and CoverageHome field 8; save schema 99 and content API 86 stay unchanged. The query changes no authoritative snapshot section. The current preparation's two kernel tests pass: a one-adult probe and typed payload leave every section unchanged, and an actual scheduled demolition crew changes an unserved exposure into recorded help. Web build, all 173 unit tests, pinned schema freshness and all-target clippy pass on that preparation. The first main integration lacked the new module directory; it was copied into place and the complete main checks restarted. Current main formatting, all-target clippy, pinned schema freshness, commons checks, web build and 173 unit tests pass, as does the ten-world release smoke. The actual current-host browser test passes in 11.7 seconds: typed current-help rows, recorded help, switching back to Water and clearing the lens. The complete current kernel workspace suite, including doc tests, passes before commit.

**Open:** no large-population probe-performance claim is made, and available people are not a volunteer forecast. Crew formation, personal visibility and full response calibration remain separate limitations. The ignition sweep and dashboard origin correction are the next reporting slice.


## 2026-10-14 — BD calibration and dashboard origins

The earlier preparation swept 1, 3, 10, 30 and 100 nominal escapes/K household-years by scaling all three activity hazards relative to the core reference. Five-year seed-2 arms each supplied 61.071 actual household-years; they recorded 0, 1, 1, 2 and 6 escapes, respectively. The highest arm put four out, burned three roofs with one spread, killed one person and delivered 45 L. Those were measured on the preparation before the final physical-scene restriction and wire update. They are retained as preparation evidence, not results from the committed behavior. No hazard was tuned from the tiny sample. The final committed-behavior sweep records the same aggregate outcomes, with explicit notice denominators: at 100, two roof fires were noticed (conditional mean 0.50 minutes) and one has no recorded notice. No arm records stripping, salvage or completed demolition, so spontaneous coordination and full response calibration remain unclaimed.

The runnable sweep now records daily living-household exposure, actual escapes, containment, losses, water and labor, plus noticed/unnoticed roof-fire counts so its conditional notice mean is explicit. It reports schema/content/wire versions and the base content fingerprint; it uses no observer inputs and saves no modified-content snapshot. Requested band-size bounds apply only inside the harness, as in bench_village. The current-source sweep completes all five arms; its results are published with the runner in docs/calibration/fire-ignition-sweep.md and CSV. The complete kernel workspace suite including doc tests, formatting, all-target clippy, commons checks, pinned schema freshness, web build/173 unit tests and the ten-world release smoke pass before commit.

The Fires dashboard now classifies natural losses separately from all buildings, spread and deaths in episodes with observer-set fires. Direct inputs remain counted as inputs, and their descendants are reported in separate loss counters. Joining worlds and recounting empty histories preserve that partition. The focused test uses a valid fire/ignition history. This is reporting only; it changes no actor or fire physics. BF's preliminary flood row and its remaining exposure/origin-accounting concerns stay separate.


## 2026-10-14 — BG first physical bank step

**Built:** a straight bank segment links an appended bank earthwork to a dedicated borrow pit.
Its trapezoidal design accounts separately for compacted fill and excavated in-place earth;
placing earth removes it at the source and adds the compacted volume to the bank. The rising
crest follows cross-section area, not a linear share of finished height. Fine-sampled fill
replays from the design and placed volume; authoritative ground tiles remain saved. Bank
crests cross walking-grid edges at full sub-grid height, independent of averaged ground
shading. Connected reach storage admits overtopping and end runs and consumes the supplied
excess volume rather than zeroing protected cells. At a sill, partial basin filling accounts
for water while the upstream stage remains at that sill. Reaches without a bank retain BF's
existing storage calculation.

**Snapshots and observer:** save schema 100 appends segment records and explicitly migrates 99
with none. Invalid numbers, missing sources, duplicate segment/source links, unsupplied fill
and bank records in older headers are refused. Existing platform/pit expansion stays version
1. Wire 1.72 appends centre-line, crest height and breach fields; content API 86 remains.
The map draws the kernel's line and condition. `bank_fixture` is a controlled engineering
fixture, expressly not a lived demo or evidence of chosen work. The M6a capture remains the
newest completed milestone demo.

**Verification so far:** the conservative flood test covers protection, overtopping, an open
end, empty barriers and mass conservation. The soil test covers the trapezoid, compaction,
capped placement and no repeated fill. Snapshot tests cover exact raw sections, wire facts,
ground replay, malformed records and the 99 migration/refusal. Focused checks pass. The first
clippy attempt found the example's wrong hearth field; the web build found a duplicate debug
field and the old FlatBuffers convenience builder removed by the enlarged table. Those
fixtures now use the actual field and explicit generated builder. Full current workspace,
release smoke, web, commons and browser checks are running; no final gate is claimed yet.

**Still planned:** people proposing and choosing bank labour, a digging/hauling/compaction
budget with tools and narrow fronts, overtopping erosion and piping over time, upkeep,
trapped rainfall and borrow-pit flood storage, irrigation intakes/ditches/root-zone watering
and maintenance. The current physical helper consumes an explicitly supplied earth-moving
quantity, as the existing pit helper does; it creates no labour credit or policy choice.
It is not called by a production agent yet. No spontaneous public bank or flood-gate result
is claimed. Flood hydraulics retain reach compartments and do not model cross-reach backwater.

The post-commit current-host fire-help browser check also passed in 9.0 seconds at ab9253c,
before the bank edits; that is follow-up validation, not a before-commit claim.

The first bank browser run timed out waiting for a Load row. Its trace showed an empty save
list: the new engineering runner saved directly in the save root, instead of the host's
per-world directory. The snapshot itself loaded in the runner, but was not discoverable by
the host. The runner now uses `persist::world_dir_name`, as the existing workshop runner does;
all-target clippy and the release fixture build pass after that correction. The same browser
batch's fire-help test passed against wire 1.72. The extra ten-year run was briefly paused
while checking the initial UI delay, then resumed; CPU contention was not the cause shown
by the bank trace. Original artifacts are retained outside the repository. The corrected
bank browser check is running; the full workspace suite is still passing its completed
binaries, and the ten-year results are pending.

The corrected bank browser test passes in 19.3 seconds (22.9 seconds overall) with the
unchanged assertions. The host discovers the fixture in its world directory, loads it, and
shows the saved centre-line, built height and explicit borrow-pit account. The current
release short smoke passes all ten worlds; web build and 173 unit tests, commons tests and
clippy, schema freshness and current all-target kernel clippy pass. The full kernel suite
and extra ten-year run remain in progress. No process remains paused.

For bank kind 3 the earthwork rectangle is its reserved envelope and `cut_m3` is placed
compacted fill; the borrow pit separately records excavation in place. The bank segment
supplies its design/crest geometry. Existing platform/pit field meanings stay unchanged.
The next work template must populate the generic envelope consistently and use the segment
for linear geometry; construction and ownership choices remain outside the physical helper.

**Final gate before this commit:** the complete current kernel workspace suite exits 0,
including doc tests. Current formatting, all-target clippy, pinned schema freshness,
commons checks, web build/173 unit tests and all ten release short-smoke worlds pass.
The corrected example also compiles under simcheck; its zero unit tests are only a compile
check, while the current-host bank browser test proves discoverability and displayed facts.
The extra ten-year run remains in progress: four worlds have passed so far (two surviving
bands and two that died out). No overall ten-year result or performance comparison is
claimed. No production agent creates a bank in this physical step.


## 2026-10-14 — BG borrow ground in flood storage

**Changed:** connected storage uses the actual cell-average ground under bank envelopes and
associated borrow pits. A depression holds supplied excess water below its original HAND,
reducing the water surface elsewhere; placed fill occupies storage. Ground differences are
scoped to those works and deduplicated. Removing a bank crest keeps the excavated pit and
placed earth in the hydraulic account. Legacy mining/levelling works outside bank-associated
areas leave drainage as before. This is instantaneous river-flood storage, not persistent
trapped rain or a claim of complete water-budget calibration.

A new hydraulic test supplies the same volume to a flat reach with and without excavation,
checks the lower surface away from the pit, and then removes the crest while retaining the
pit. Every case conserves that volume. The earth test verifies both positive fill and negative
excavation differences and their net volume, unchanged by the breach flag. Added malformed
bank-envelope cases first failed because the bank's linked rectangle could lie outside the
map or fail to contain its actual trapezoid. The snapshot validator now checks bounds and full
trapezoid containment; physical placement checks bank geometry, source bounds and envelope
containment. Neither repairs malformed records. The final focused snapshot suite
passes all three tests, including seven malformed variants, with exact raw sections and the
99 migration/refusal; the five hydraulics tests and earth-accounting test also pass.

The change rebuilds derived depths from existing ground and bank records; it changes no saved
field meaning or boundary field. Versions stay save 100/content API 86/wire 1.72. Current
all-target clippy, pinned schema freshness, web build/173 unit tests and commons checks pass.
The complete kernel workspace suite, including doc tests, and all ten release short-smoke
worlds pass before this commit. Formatting and `git diff --check` also pass. The extra
ten-year smoke exits 0 with all ten worlds passing on 03330b0's physical step: eight surviving
bands and two that died out. No production banks were present. It is not a result on this
newer storage source or a performance comparison; its CPU-contended run included the brief
pause documented above.


## 2026-10-14 — BG overtopping erosion

Actual above-crest water lowers a bank's crest once per lived day. The core prior is
0.02 metres/day per overflow-head metre to the power 1.5; research 11-12 §4.2 supports
conditional deterioration but supplies no universal ancient-bank failure rate. Below-crest
water and dry days do no work. A exhausted crest breaches and subsequent routing drops
its barrier. Soil washed off the bank is saved as a compacted-equivalent washed-sediment stock;
construction still records all soil originally placed, while ground and replay use remaining
fill. The observer's existing kernel words show the stock. The washed stock stays attached to its bank; no river destination or hydraulic obstruction
is inferred from it. Sediment deposition/remobilization,
piping, foundation/material quality, settlement evolution and repair work remain planned.
This is a coarse crest and volume model, not detailed eroded cross-section geometry.

Schema 101 adds a keyed record on Earth, leaving the fixed bank struct intact. The explicit
100-and-earlier migration preserves existing damage and ground with no invented sediment.
Malformed/duplicate/missing-bank stocks and stocks exceeding supplied fill are refused.
Content API 87 adds strict optional `[banks]`; wire stays 1.72. During the doc update I found
the README highlights still naming schema 99/wire 1.71 after the physical bank commit; these
are corrected to current versions. Checks are in progress; no final gate is claimed.

The first malformed-stock check caught an encoder filter that omitted NaN as if it were zero.
It now omits only exact zero, so malformed quantities reach the strict decoder and are refused.
The calendar check initially applied a large flow to the construction fixture, whose bank has
no real river compartment. It now supplies an explicit flat compartment for this isolated
calendar check. Neither fixture is described as a lived or generated river-flood example.

The first full workspace attempt stopped at the calendar fixture's second-day increase.
My initial explanation that the crest had exhausted was premature. After adding an explicit
60-second transit and checking that crest remained, the failure persisted: the fixture's
forcing expired on that next weather day. Land lives the previous day's weather and draws
its next day before deriving current flows (the simulation calls it to `at.day_index() - 1`).
The fixture now keeps its engineering forcing live through both checked days. The physical
dry/low-water/repeated-overflow/breach test, strict content-prior check and four other bank
snapshot tests had passed; the complete suite will be rerun after this fixture correction. The initial current browser check passes in
2.4 minutes, including the release fixture build; no speed comparison is claimed.

The corrected calendar check passes in 5.96 seconds. The following full rerun passes all five
bank integration tests and the completed earlier binaries, then loses its shell transport
while diffusion runs. The exec server reports `pong_timeout`; both the workspace and extra
ten-year processes are gone after reconnect. Frozen source digests match. The cgroup records
no OOM kill, so no resource cause is asserted. The full suite is restarted alone; the erosion
source's interrupted ten-year run has no usable result. The rebuilt-host bank browser check
also passes (22.1 seconds, 25.1 overall), and the release host validates the API-87 content.

A final targeted boundary check exposed a production timing gap in the new erosion code:
a one-day forcing vanished when tomorrow's flow was derived, before its elapsed-day loading
was charged. The test fails with zero sediment on the completed loaded day. Bank wear now
uses the elapsed day's depth raster before weather/forcing rollover; the next flow derivation
then uses its changed crest and ground. The multi-day fixture starts by deriving its loaded
depths explicitly. The recovered broad run was stopped at diffusion to check and fix this
case; it was not a complete passing suite. Final focused and broad checks are restarted.

The final focused bank suite passes all six tests after the elapsed-day fix (14.12 seconds).
Current formatting and all-target clippy pass, and the release short smoke passes all ten
worlds. The final serial workspace run is in progress; no new full-suite pass is claimed yet.
The source stays frozen during it.

**Final gate and handoff:** the complete final serial workspace simcheck suite exits 0,
including doc tests. Current formatting, all-target clippy and all ten release short-smoke
worlds pass. Pinned schema freshness, web build/173 unit tests and commons checks pass.
The final rebuilt-host bank browser check passes in 50.0 seconds (50.9 overall). Frozen
source digests match. The later ten-year run was interrupted, not passed; the earlier ten-year
pass remains tied to 03330b0. No simulation job is left running or paused.

The owner requested a stopping point to hand off to Claude after their usage reset. This
slice and `docs/handoffs/2026-10-14-m6b-claude.md` are the stopping point. BG remains partial;
no production agent creates a bank, and BH/M6c are future work. The handoff separates tested
mechanisms, calibration limits and the next integration steps. No merge to main.

## 2026-10-14 — BG: flood banks built together

**Picked up from the handoff.** Gemini's BE/BF and Codex's BD/BF/BG work were pulled and
checked: the full workspace simcheck suite passed (911 tests, 1 ignored), formatting and schema
freshness held. Codex's handoff named BG's chosen public bank work as the next step; this is it.

**What changed:** households now remember what floods cost them as they saw: floor stores
spoiled in their buildings (their food) and sown crops drowned after five days under water
(their seed and work), each at its cell and depth, for ten years. The issue `flooded` and the
policy `build_bank` follow the crossing and well pattern: a planner finds a straight bank
beside the river that would have kept the remembered water out of those places (tested on
the reach's own connected-storage path with every standing bank), at the highest remembered
surface plus freeboard, with a borrow pit beside it on free ground; a household weighs it by
its own remembered losses there against its equal share of the work. Passed, the polity lays
out the bank with no earth in it. People choose to work on it; each session digs, carries a
basket at a time the straight way from the pit beside it at their own pace, and places earth, each charged
apart, through Codex's `place_from_borrow`. Only the hours that moved earth count as given. A
front holds as many workers at once as its length allows. Saves 102, content API 88.

**Findings:** in six lived villages flooded once, most banks that would keep a household's
place dry run across fields or plots and are rejected; others leave a way round their ends;
the two that passed did not repay their work after one flood remembered over ten years. That
is the world declining the bank, not a fault. With the same loss remembered five years running,
a 40 m bank was proposed, and in thirty lived days three households gave 10 of its 384 hours
by their own choice: slow, but chosen.

**Also found and fixed:** under a raised river a debug assertion fired in the field-site
cache. Floodwater redraws the ground a household looks over within a day, and the cache's
stamp did not include that ground. It does now.

**Evidence:** a new test (`tests/levees.rs`) floods a lived village, checks who remembers
losses, that one flood does not repay a bank, that the bank found keeps only losers' places
and repays its work, that losers gain and others lose by it, that it is proposed with the
issue `flooded` and words naming its size and work, that it is laid out empty, that six hours
of a worker's time place earth dug from the pit (fill equals pit earth times compaction), that
duty holds until the household's share is given and then stops, that it saves and loads
exactly, and that finishing it is told.

**Open:** banks of several segments and across fields; piping, settlement and paid upkeep;
trapped rain; irrigation; then BH.

## 2026-10-14 — BG: banks seep, settle and give way

**What changed:** Codex's banks already wore down when water ran over them. Now water held
against one side of a bank, below its crest, seeps through it. Each day adds damage in
proportion to the difference in level across it, and the damage stays with the bank. At full
damage, water pipes through and the bank is breached though its crest was never reached
(research 11-12: piping can fail a bank before water reaches the crest, and damage persists
until repaired). New fill settles a little over its first year or so. A bank a gathering
built that breaks is told once in the chronicle, saying how it broke. The observer's bank
words show how far it is toward piping. Saves 103 carry the damage and the told failures;
content API 89 carries the three new priors.

**Findings:** the test village's finished bank is 0.41 m high. Raising the reach beside it by
+50 m³/s for six days gave it 0.14% damage. Larger floods covered both sides, so nothing was
held back and there was nothing to seep: they ran over it, and +200 m³/s wore 2.5 mm off its
crest. A bank that low fails by overtopping before seepage matters. Seepage is how a higher
bank fails while holding water back.

**Evidence:** unit tests show that damage grows with head, that there is none without head
or with level water on both sides, that a bank breaks at full damage and is no longer a
barrier, and that settling only deepens and stops short of its share. Save tests cover a
round trip of damage, refusal of NaN or above-one damage, and refusal of damage under schema
102 headers while undamaged banks still load. The levee test breaks the finished bank and
checks that it is told exactly once, across a reload. Before this commit, the full simcheck
workspace suite, all-target clippy, formatting, schema freshness, all ten release short-smoke
worlds and the web build with its 173 unit tests pass.

**Ten-year smoke of the previous step (8df52c0):** stopped by its 90-minute limit while it
was still running the river valleys, so this is not a full result. All five ria-coast worlds
passed. Coasts 1, 2 and 4 kept 52, 45 and 49 people, and the bands of coasts 3 and 5 died out
in years 4 and 2, as two bands did in Codex's last ten-year run. No river-valley world
finished. The run shared the CPU with builds and probes, so its times are not a speed result.

**Open:** repair and upkeep by law; banks of several segments and across fields; trapped rain;
irrigation; then BH.

## 2026-10-14 — BG: banks kept and mended

**What changed:** a bank now needs its own law to be kept. Research 12-08 says "Do not assume
that a successful construction mobilization persists indefinitely". ADR-0022 says nobody mends
a polity's bank unless a law asks. So when a bank the village built has sunk, worn or seeped
past a threshold, or given way, the issue `bank_worn` holds, and anyone may propose `keep_bank`.
Each household weighs what it reckoned the bank saves it against its share of the mending.
Passed, the bank is looked over after every high water and at each year's start, and its
mending is asked in equal shares. People choose to do it: earth is dug from the bank's pit and
laid back on its crest, and seeping bank is dug out and tamped again. A breach stays open until
the mending is finished. Saves 104, content API 90.

**Finding:** in the test village, a second, higher bank beside the first outweighed keeping
the first while households still remembered their losses. Building anew can beat mending, and
the gathering decides which.

**Evidence:** a unit test covers the mending physics: mass moves from pit to bank, wear is made
up before settling, seepage damage falls with the work done, a breach closes only when all its
mending is done, and nothing is mended before it is built. The levee test follows a damaged
bank through the full sequence: no mending without a law; household gains; the proposal under
`bank_worn`; mending asked once and not again while under way; chosen work; the mended
chronicle; reloads. A save test covers a mended bank's round trip and its refusal under a
schema 103 header. Before this commit, the full simcheck workspace suite, all-target clippy,
formatting, schema freshness, all ten release short-smoke worlds and the web build with its 173
unit tests pass.

**Also fixed:** the first full-suite run failed `homes_catch_fire_from_their_hearths_at_the_same_
minutes_whatever_the_speed` once. Twelve runs alone all passed. Its worlds took a random world
id, and its statistical assertion (some escapes put out at once, some while growing, some
catching) depends on that draw. Its helper now uses the fixed test world id, as the project's
other worlds do, and all 32 fire tests pass.

**Open:** banks of several segments and across fields; trapped rain; irrigation; soil-dependent
seepage; then BH.

## 2026-10-14 — BG: irrigation ditches, the water's part

**What changed:** a ditch is a channel from an intake beside a river to a field. It carries
Manning's flow at its fall, and weeds and silt slow it. While its intake is open and the field's
crop grows, it takes what the field's root zone lacks, within what it can carry and half of
what the river still carries there. A fifth seeps into the ground on the way. The field keeps
six tenths of what arrives, and the rest runs back to the river below the intake. The river
loses the taking at the intake and below, and gets the return back further down. Every cubic
metre is accounted for. Saves 105, content API 91.

**Not yet:** nobody digs or opens a ditch. Households choosing to do so for a dry field,
weeds and silt growing and being cleared, and the observer drawing ditches come next.

**Evidence:** unit tests check that Manning's capacity matches the formula, that weeds alone
cut it to 62.5 % (research 11-12 §4.4), and that silt and a flat bed lower it. They also check
that a day takes what the field lacks within capacity and the river's share, with every loss
kept, and nothing while the ditch is closed, unfinished or the field is full. An integration
test opens a finished ditch in a lived village. Its field held more water than the same field
with the ditch shut, and on a dry day the intake reach and every reach below lost exactly what
the ditch took, less what returned. It saves, loads and lives on exactly, and a schema 104
header claiming ditches is refused. Before this commit, the full simcheck workspace suite, all-target
clippy, formatting, schema freshness, all ten release short-smoke worlds and the web build with
its 173 unit tests pass.

## 2026-10-14 — BG: households dig ditches

**What changed:** once a year each household looks at its fields' last season. Where a crop
got much less water than it needed, the household weighs a ditch from the river. It counts the
grain the missing water cost, at what that grain costs it to grow, over twenty years, against
the hours of digging at a cubic metre a day. If it is worth it, the household lays the ditch
out from the best intake within 400 m that falls enough. The line avoids other people's fields,
plots and wells. Its people dig it as they choose, and its finishing goes in the chronicle.
After that, its intake is opened while the crop grows and runs short of water. Saves 106,
content API 92.

**Evidence:** a test sets up a field whose last crop got half its water. The household lays
out a ditch within reach and gradient, and lays out none when the crop got all it needed. Its
people see the work and what it is worth. Eight hours dig a cubic metre, and finishing it is
told. Sown again with a dry root zone, the ditch is opened and waters the field, and the world
saves and loads exactly. The water test now compares a world with the ditch to one without, since
households open and shut intakes themselves.

**Not yet measured:** how often households in lived worlds dig ditches after dry years. Before this commit, the full simcheck workspace suite,
all-target clippy, formatting, schema freshness, all ten release short-smoke worlds and the web
build with its 173 unit tests pass.

**Open:** weeds and silt, and their clearing; drawing ditches on the map; trapped rain; then
BH.


## 2026-10-15 — BG: the observer draws ditches

**What changed:** wire 1.73 gives an earthwork of kind 4 its ditch's line and whether its
intake is open. The map draws a ditch as a blue line from the river to its field, solid while
the intake is open and faint while it is shut or still being dug. Its words say whose it is,
how long, how far dug, and the water taken and kept. The short smoke's earthworks note now
counts ditches laid out and dug and the water they moved.

**Decided:** weeds and silt stay as fields of a ditch but do not grow yet. A household's ditch
carries about 0.16 m³/s clean, and the driest hectare wants about 0.005 m³/s. Fully weeded and
half silted it still carries four times that, so neither would bind, and clearing them would
be work nobody needs. They come back with shared ditches feeding many fields.

**Evidence:** the kernel ditch test reads the earthworks response and finds the ditch's line,
its open intake and its words. A web unit test decodes a kind 4 earthwork with its line, and
the banks and earthworks end-to-end specs pass on wire 1.73. Before this commit, the full
simcheck workspace suite, all-target clippy, formatting, schema freshness and the web build
with its 174 unit tests pass.

## 2026-10-15 — BH: roofs that do not burn

**What changed:** a household now remembers each building it lost to fire and each one its
people were in or saw burn, for ten years, with the work putting it right would take. While any
household remembers one, the issue `burned` is before the gathering. The first rule for building
is content: a new roof within 4 m of another building must not burn. Only someone who knows how
to fire tile may propose it. A household weighs it by the fire loss it believes averted against
what tiling its next home would cost, and a household that builds nothing soon pays nothing yet.
In force, it binds only what is begun from its day. A builder who keeps it chooses tile where
they can make it, else a plot 4 m from every other building; with neither, they build as they
would and break it. Each building begun within reach is counted kept or broken. A tile roof
begun under the rule names it. Save schema 107, content API 93.

**Found:** a household that lost its stores with its home falls below its subsistence, where
the forecast values a little more food at nothing, so it does not back the rule. That is the
existing utility every law uses; the rule's support comes from neighbours who saw the fire and
still hold food.

**Evidence:** a test burns one of four huts 1.5 m apart; the fire took the row, and every
household that saw it remembers each hut, its own marked. Nobody proposes the rule while nobody
fires tile; once the settlement knows firing, someone does, against `burned`. In force and known,
a household that keeps it lays out a home that is tiled or 4 m apart, and the world saves and
loads exactly. A content test checks the rule's validation. The ten-year smoke of the ditch
commit passed in all four worlds: households laid out 11 to 21 ditches and dug 3 to 12 each.

## 2026-10-15 — BH: walls of stone or brick, and buildings kept apart

**What changed:** when a building gives way, every household of its settlement hears of it and
remembers it, with its walls, for ten years; while any does, the issue `gave_way` is before the
gathering. Two more rules for building are content. New walls must be of rubble, mud brick or
fired brick: someone who knows rubble walling may propose it, against fire or a building that
gave way, since people blame the walls whatever truly brought it down. New buildings must stand
3 m from every other: anyone may propose it after a fire. Each is weighed by the losses of the
kind it forbids against what keeping it would add to a household's next home. A builder who keeps
the walls rule builds mass walls where they know how; a hut cannot, and breaks it. A builder who
keeps the gap rule takes a plot apart. Save schema 108, content API 94.

**Evidence:** a test makes a hut fail under its own weight: every household of the settlement
remembers it, the owner's as its own, its walls wattle. The walls rule is proposed against
`gave_way` and the gap rule is not until a hut burns, when it is proposed against `burned`. In
force, a hut counts as breaking the walls rule and a hut 6 m apart as keeping the gap rule; the
world saves and loads exactly. A content test checks both templates' validation. BH1's commit
passed the full simcheck suite (69 binaries) and all ten release short-smoke worlds after it was
pushed.

## 2026-10-15 — The M6b demo: a fire, and the rules it moved people to

**What happened:** river valley seed 1, a band of 100, lived 450 days with no fire of its own
escaping, so the observer set one (logged as `NUDGE`s): the thatched hut with the most others
within 4 m, at noon of the first dry, windy day. It took that hut and the two beside it, and no
lives. Within two weeks the gathering passed two rules for building, walls of stone or brick
(42 for, 3 against) and buildings kept apart (49 for, 2 against). Nobody knew firing, so nobody
proposed tile roofs. In the year after, the burnt huts were mended in place and nobody began a
new building, so neither rule bound anything.

**Found:** a rule binding only new work does nothing in a village that mends rather than builds;
research 11-09 §1.7's other activation modes (major alteration, inspection) would reach the old
stock and are not built. A village of scattered huts burns three, not twenty; a great fire waits
on denser building. The village shrank over the year as households left the valley, which a
fire-free run of the same world shows too.

**Evidence:** the demo spec passed end to end (12.5 minutes); its log and three pictures are in
`demos/m6b/`. BH2 passed the full simcheck suite (69 binaries) after it was pushed.

## 2026-10-15 — M6c design: force between polities

**Decision:** ADR-0023 decides war as what people do, never a state: no war calendar, takings
across the boundary at homes people have seen, bands called by anyone or by law and joined by
choice, two-sided encounters by the minute over a frontage with no battle score, service law,
enclosures, sieges, clauses of terms, and a polity over several settlements. Five slices, BI to
BM; the demo is a siege and what each gathering made of it.

## 2026-10-15 — BI: takings across the boundary

**What happened:** a probe came first (civ-sim's `take_probe`): in four worlds of three villages
of 100 lived three years, households short of food had seen homes elsewhere in up to half their
probes, but not one store elsewhere lay within the 20 minutes a taker walks (median 52-82
minutes). Takings were widened anyway, for villages that come to stand close: a household may
take from a home of another settlement its people have seen; the incident names the takers'
settlement; a witness names only takers they know; *harms us* is written of the takers' polity;
the issue `raided` is held and a watch answers it; a law against taking at home recovers nothing
from outsiders. Save schema 109, content API 95.

**Found:** villages kilometres apart do not take from each other one household at a time,
however hungry. Anything that crosses between them must be a band that sets out to.

## 2026-10-15 — BJ: bands and encounters

**What happened, in three steps and the observer's view:**

- *Step one:* a band is called by an adult at their monthly review or the midnight after their
  household learns people of another settlement took from it, to take back from that household
  or to take from the nearest seen home within a band's walk; those told choose to join; the
  muster is who comes; the encounter (`war::fight`) pairs fighters up to a frontage, blows land
  by what each holds (a wooden spear, an axe, hands), and each minute each stays or gives way by
  what they saw, their hurts and their regard for a leader who stands. What the band takes is an
  incident across the boundary, the seed left. Save schema 110, content API 96.
- *Step two:* shirking costs regard (tie act `stayed_home`); people of other settlements within
  sight of a band walking hear *band seen*; everyone in an encounter hears *raid*; those who gave
  way leave at once; word of a raid on one's own settlement prompts a residence review, raids
  heard of weigh in where a household lives, and a move they alone tipped is recorded as *fled*.
  Save schema 111, content API 97.
- *Step three:* the laws `send_band` (a band led by the one it names against the settlement
  whose people raided us; each household sends one or keeps its share back exactly as a levy is
  kept back) and `against_raiding` (a raid one's own people made, heard before one's own
  gathering for the household raided). Save schema 112, content API 98.
- *Observer:* the snapshot carries the bands not yet home (wire 1.74); the map draws a line from
  each who goes to the home it goes to, and the settlements list says it in words.

**Found:** in the two-village test worlds a band's round-trip walk costs about 7 points against
1-3 for a load of spoils, so nobody goes for food alone; it is the gathering's law (with the
norm that it binds) that sends people. In one world the villages lay across a river nobody could
wade, out of every band's reach. Service is recorded on the band and the law's compliance, not as
an ADR-0015 obligation, because obligations are reckoned in food.

**Evidence:** `civ-sim/tests/raids.rs` covers a band mustering, walking, meeting whoever stands
and coming home; save and load mid-band; shirking, sightings and the raid claim; a band sent by
law asking each household and the law lapsing; and a raid brought before the raiders' own
gathering. `settlements.rs` checks the raid pull on moving. Each step passed the full simcheck
suite, clippy and all ten smoke worlds before it was pushed.

**Open:** blame of the body that sent a band, food carried out (slice BL's camps), enclosures
(BK), sieges and terms (BL), and a polity over several settlements with the M6c demo (BM).

## 2026-10-15 — BK: enclosures

**Built so far:**
- *Step one:* an enclosure's record and its place on the walking grid. A ring round a hearth is
  cut into sectors (at most a set length each, their cells joined edge to edge), some of them
  gates. Work done on the line stands its sectors in order, so a half-done line bars half its
  length. A standing sector is climbed at a twentieth of walking speed; an open gate is the
  ground, a shut one the wall, and a sector rotted through is a gap. Changes bump a revision
  the walking grid and planned routes are kept against. Save schema 113, content API 99, wire
  1.75 (each sector as an earthwork entry the map draws as a line).

- *Step two:* the law `enclose`. A household raided by people of another settlement weighs a
  palisade round the hearth: half of what it believes outsiders took, if its home is inside,
  against its share of the work over the posts' fifteen years and the walk round to a gate. Passed,
  the line is laid out and each household asked an equal share; people choose the work by what it
  keeps them and the gathering's word, and each stretch stands as its posts are set. Save schema
  114, content API 100.

- *Step three:* gates and upkeep. At first light the gates open; at dusk the household nearest
  each shuts it if it fears people of other settlements. Posts rot month by month by the wetness
  of their ground; a stretch half rotted is asked mending, one rotted through is a gap; the law
  that raised the line keeps it, its people mending the worst stretch first. Save schema 115,
  content API 101.

**Found:** in a village still building its homes and breaking its fields, nobody leaves that work
for the palisade in its first days: the gathering's word is worth 1-2 points against 3-5.

**Evidence:** `civ-sim/tests/enclosures.rs` lays a ring round a village's hearth and checks the
way out with the line unbuilt, whole with its gate open, shut, and rotted through, the
observer's sector entries, and a save and load that goes on alike; and in two villages, one raided
weighs a palisade, proposes and passes it, and works it stretch by stretch to the chronicle.
`decide.rs` checks the work is weighed by what it keeps and the gathering's word. A third test
shuts the gates at dusk when every household fears outsiders, opens them at first light, keeps
them through a scheduled dusk and a save, and rots a stretch into a gap that work mends.

**Open:** a climb being seen, a keeper by the watch, ditch-and-bank lines, sieges (BL).

## 2026-10-15 — BL: camps by a shut line

**Built so far:**
- *Step one:* a band called against a home inside a palisade walks to the line first. Those who
  heard it was seen coming shut their gates; if the line bars it when all are there, it camps
  outside. Every two hours each who came weighs staying against the days camped and their want of
  sleep, so the band goes home one by one; a gate left open or a stretch rotted through lets it in
  to meet whoever stands. Save schema 116, content API 102.

**Evidence:** `civ-sim/tests/enclosures.rs`: a band comes up to a shut line, camps outside it
(saved and loaded alike), and goes in when a stretch rots through; in a second world the line
stays shut and the band goes home in several steps with nobody struck.

- *Step two:* terms after force. An agreement may now carry a polity's word that its people will
  not raid the other's (`no raids`, one side's or both sides'). While it is in force, those of that
  side who know the law that gave it weigh a raid on the other's people as they weigh one under a
  law against raiding, its gathering hears such a raid as a case under that law, and nobody of that
  side proposes a band law against the other. A household raided by people of another settlement,
  as its members know it, may seek peace by a second agreement template (`year_of_peace`, answering
  `raided`): the raiders' word alone, a truce, the word with tribute from the raided side's store,
  or with compensation from the raiders'. Each household weighs `relations.raids_kept` (0.5) of
  what was taken either way within memory, a year. People may now agree terms while their
  gathering is busy; the terms wait for it. Those who stood against a band, or learn who took from
  them, while the raiders' word is in force hold that the raiders' polity does not keep its word.
  Save schema 117, content API 103.

**Evidence:** `civ-sim/tests/enclosures.rs`: a band comes up to a shut line, camps outside it
(saved and loaded alike), and goes in when a stretch rots through; in a second world the line
stays shut and the band goes home in several steps with nobody struck. `civ-sim/tests/raids.rs`:
under a village's word a raid it made comes before its own gathering under the law that gave the
word, those raided hold the word broken, and the word saves and loads; the other side's word alone
binds nobody of the raiding side. `civ-sim/tests/agreements.rs`: two villages that raided each
other seek peace, and the two part with no terms.

**Finding:** in every scenario tried (one-way raids heavy or moderate, with stores for tribute, and
a feud), the two who met parted with no terms. A household's stake in a raid is only what was
taken, so what one side's word keeps from the other's homes its own raiders give up: there is
nothing over to share. The raiders' households, who give up most, and distrust of a village that
raided them hold each side back.

**Open:** taking from outside the line and stopping those who leave, sleeping at the camp,
endurance, assault and climbing; the danger and days away a raid costs in a household's stake;
a negotiator's estimate of the other's strength; assistance and one body (slice BM).

## 2026-10-15 — BM: a polity over several settlements

**Built so far:**
- *Step one:* a polity keeps its seat and the settlements it took in, with since, how and from
  whom. Membership is residence in any of them; the gathering still sits at the seat's hearth.
  Taking a polity in closes its deciding, lapses its laws, moves its store to the taker and ends
  its agreements, and the chronicle tells it. Save schema 118.

- *Step two:* a band a law sent that holds the field stays to hold the settlement, sleeping
  there, its people going home one by one as at a camp, though not before the law's service
  days; anyone of the village about the place meets it again once a day. Kept seven days, the
  settlement is held; its polity may then pass an `annex` law to take it in. The clause *one body*
  joins the packages of peace and, in force, merges the two. Save schema 119, content API 104.

**Evidence:** `civ-sim/tests/holdings.rs`: one polity takes another in; the other decides no
more, its adults are the taker's members, its store and agreements follow, no polity is founded
again for its settlement, and it all saves and loads alike. A band a law sent takes the field,
stays and sleeps at the place, and goes home after the law's service days; a hold kept its days
raises the issue, and the annex law takes the village in; an agreement of one body merges two
polities.

**Finding:** no hold stood its seven days in the test world: holders went home on the fourth.

- *Step three:* a revolt that holds at a settlement taken in, rather than at the seat, makes
  it a polity of its own again, founded with the revolt's body; only the officeholders living
  there count. A closed record and a deciding polity may share a seat, so the load check and the
  smoke count only polities still deciding. The observer (wire 1.76) shows each polity's
  settlements, how a closed one ended, and a siege page: each band camped by a line or holding a
  place, the food inside and the band's own food in days at current use, and water and fields
  by the line, worked out when asked and never saved. A gathering no longer sends a band against
  a settlement its own polity holds (found by the demo run: after the annexation, the taker's
  law sent its band against its new members).

**Evidence (step three):** `holdings.rs`: a revolt held at a village taken in founds a new
polity under its body, the taker keeps its seat and custom, the village's adults are the new
polity's members, and it saves and loads alike; the Government panel's words for settlements
and a closed polity. `enclosures.rs`: the siege page for a band camped by a shut line.

**Open:** a founding window for the old laws; eating at the hold; the M6c demo.

## 2026-10-15 — M7 design, and BN: offices held for a term, filled by lot, and exact counting

**Design:** four briefs (`docs/briefs/m7-*.md`) read the politics and economy reports; M7 splits
into councils and elections (M7a), courts (M7b), trade laws, guilds and capture (M7c), and credit
and money (M7d). [ADR-0024](../../decisions/0024-seats-offices-and-elections.md) settles seats,
offices and elections.

**Built:** an exact counting module (plurality, block vote, single vote, ties failing or drawn by
a keyed lot); office templates with a tenure (a term, renewable or not, named or by lot); a lot
drawn from those who stood for the office; offices lapsing at their term's end; terms saved per
polity (save schema 120, content API 105); the chronicle's `LotDrawn`; the Government panel's
offices telling until when and how they were filled.

**Evidence:** the counting module's six unit tests (09-08 §4's 42/33/25 case among them);
`civ-sim/tests/polity.rs`: a keeper drawn by lot from the three who stood for it, the term's end
lapsing the office, the last keeper never drawn for the next turn, a lot with nobody to draw
lapsing its law, and all of it saving and loading alike.

**Open:** election and appointment (seated bodies, BO); a nominee's consent; campaigns.

## 2026-10-16 — The M6c demo, and bands sent by law led only by those who can go

**Found:** the first M6c demo world held no siege in 720 days although its gathering passed 31
laws to send a band. A probe logged each such law: every one that lapsed the midnight it passed
named a proposer of 67 to 69 as the band's leader, past `bands.max_age` (60); the two named
proposers of band age both led their bands, and one held the other village.

**Built:** `BandParams::can_go`, one age rule for proposing a band by law, leading it and joining
it; the `send_band` move is offered only to one who can go. The `siege` example lives up to three
worlds and keeps the one that went furthest; the demo spec loads the world it kept. The observer
no longer says a lapsed law's holder is gone when its band came home or its term ran out.

**Evidence:** `war::tests::only_those_of_band_age_may_go_and_so_lead_a_band_a_law_sends`; the
demo (`demos/m6c/`): in the first world, bands sent by Heronfield's law camped by a line on day 336
and held Willowbank from day 587 (two priors nudged, both logged); neither gathering took the
held village in. M6c is closed.

**Open:** a band sent by law still lapses when its leader knows no household of the target to go
to.

## 2026-10-16 — BO: councils and their elections

**Built:** a body may be a council of seats filled from an electorate by election or by lot for a
term (ADR-0024 §1); `core:policy/seat_a_council` offers councils of 5 or 9 seats as an amendment
one change from a gathering of their electorate, weighed by the council the sponsor expects would
sit. An election is called when the custom becomes a council and as its term nears its end; word
of it goes round; each of the electorate who hears of it chooses once whether to stand; a field
no larger than the seats sits unopposed, a lot draws among the names, or the polling day comes, an
activity at the hearth where each names up to n from one ranking; the block vote counts the names.
Under a council the body is those who sit, its quorum counts its seats, and only they propose.
Saves gain seats, elections and open ballots (schema 121, content API 106); the chronicle tells
elections called and ended; the Government panel lists the seats and the latest election; the
label reads a council by election or lot for a term as a republic.

**Evidence:** `civ-sim/tests/council.rs`: a custom taken to a council calls its election the next
midnight; with standing free, more stand than there are seats, some come to poll, the block vote
counts every name once, those named most sit and are the body, the label reads "Republic", saves
mid-election and after go on alike, and the term's end calls the next election, done by the time
the seats end. Unit tests: seats packed for saves, the voter's ranking at the softmax's rate, the
council forecast by election and by lot, a council one change from its electorate's gathering.

**Open:** whether any village amends to a council on its own (the smoke found villages of 50 never
amend their custom); appointment, consent and nominating others; positions and record in a
voter's choice (BP); secret ballots; seats by settlement; the observer's election page.

## 2026-10-16 — BP: campaigns, positions and slates

**Built:** each who stands says where they stand on up to three questions that matter most to
them, and word of it goes round from them as a claim; a voter weighs a candidate against the
distance from where they said they stand (once heard), for their record on decisions the voter's
household had a stake in, and for their own faction's slate, which each faction's organizer names
from its members who stood when names close; one who stands finds points in an evening at the
hearth while their election runs. Saves gain positions and slates (schema 122, content API 107);
the inspector words a candidacy and whether one named them; the Government panel names each slate.

**Evidence:** `civ-sim/tests/council.rs` now seeds positions and a faction of half the electorate:
while the polling is to come, every candidate holds word of their own candidacy and others have
heard it; each told at most three positions, one a question; the faction backs only members who
stood, no more than the seats; the council's words name the slate; saves mid-election and after
go on alike with positions and slates.

**Open:** campaigning beyond the hearth; choosing what to tell by the electorate; a "party" label;
whether slates change who sits over many elections (unmeasured).

## 2026-10-16 — BQ, step one: seats by settlement, franchise forecasts, parties

**Built:** a council's seats may be shared among the settlements a polity holds, each a district
electing its share by the size of its electorate (largest remainder); candidates stand where they
live and voters poll at their own hearth for their own district; each district is counted apart.
A franchise change alone is forecast by recounting the last election's open ballots with only the
new electorate's. The observer calls a faction with slates in two elections a party. A council by
lot no longer sends people to poll for its draw (a BO fix). Saves gain districts (schema 123,
content API 108).

**Evidence:** `seats::apportion` unit test (9 seats among 60/25/15 give 6/2/1; ties to the first;
an empty district gets none); `civ-sim/tests/council.rs`: a polity of two villages taking a
council by settlement shares five seats between them, each candidate's district is where they
live, each ballot names only its own district's candidates and no more than its seats, each
district seats no more than its share, and saves mid-election and after go on alike; a franchise
forecast seats only those the new electorate named.

**Open:** alliances; the election page; whether any village takes a council by settlement unaided.

## 2026-10-16 — BQ, step two: electoral alliances

**Built:** when names close, two factions whose organizers know each other may meet and weigh a
common slate (shared by following) or one backing the other's, against what each reckons it
would win alone if every bloc voted its own slate; they agree when neither loses and one gains,
and both back the slate. The chronicle tells it; saves keep it (schema 124).

**Evidence:** unit tests of `bloc_seats` (two that split lose to a third and win together; ties
to the first) and of the common slate's D'Hondt order; `civ-sim/tests/council.rs`: three factions
of about 30, 25 and 40 % of a village, their organizers knowing every member; with 5, 2 and 8 of
them standing, the two smaller agree one common slate with members of both, the largest keeps its
own, the chronicle tells it, and a save goes on alike.

**Open:** whether factions in lived worlds ever stand in numbers that make an alliance worth it.

## 2026-10-16 — BQ, step three: the election page, the evenings a council saves

**Built:** the observer's election page (wire 1.77): each council's latest elections, who stood
and where they said they stand, who backed them, the names counted and who sat, under the polity
in the Government panel. Households judging a council now count the evenings it would save their
people who come and would not sit (ADR-0024 §6; `elections.w_evening`, content API 109). The
demo world (civ-sim's `council` example) and its spec.

**Fixed:** a council was two changes from the founding custom, since its quorum (a half of its
seats) was compared with the gathering's (a quarter of its adults), so no village was ever
offered one: the first demo run lived 720 days, a nudge included, and its one amendment was to a
two-thirds rule. Taking seats or giving them up is now the one change. The second run still took no
council: the evenings term had reached only the forecast a revolt's program uses, not the one
sponsors and stances use (`amend_gain`); it now reaches both.

**Fixed, again:** the M4a government e2e lived a village of 25 adults that took a council of 9 by 24
to 0 in its first summer; one stood, and the council could never make its quorum (which counts its
seats filled or empty), so it decided nothing for a year. An election that seats too few for the
quorum now has the seats called again a stand's length after it closed (`TooFewSat`). Two tests
written before councils were one change from the gathering (an amendment test and the revolt
tests, whose premise is that no amendment would serve the overruled) now account for councils.

**Evidence:** web unit tests decode the election page and order and word its candidates; the
body-change unit test now starts from the founding custom's quorum. `tests/council.rs` calls the seats again when nobody stood.

## 2026-10-16 — The M7a demo; M7a closed

**Built:** nothing new in the kernel: civ-sim's `council` example and `web/e2e/m7a-demo.spec.ts`
make and show the demo world (`demos/m7a/`).

**Evidence:** in Moothill (river valley, seed 1, a village of 120) no amendment came in 180 days, so
one prior was nudged and logged (`elections.w_evening 0.25 -> 1`, day 240). On day 248 a council of
5 elected by the adults passed 65 to 0; eight stood, 63 of 66 came to poll, and five were seated by
the block vote, split on the common store and on hearing cases. The label read the polity as a
republic.

## 2026-10-16 — BR: a forum by law

**Built:** ADR-0025 §1. A `hear_cases` law names a forum (a hearer, a panel by lot or the elders)
for the cases brought under the laws against taking and raiding; the case is heard by it the
midnight after it is brought, a hearer alone and a panel or the elders by their own rule, nobody of
the two households sitting. Before the sitting it may be settled (the accused offers back what is
owed and the bringer accepts) or withdrawn (the loss was made good by demand). The *cases waiting*
issue, the forum's forecast from a household's own cases and evenings, the observer's case words
naming who heard it and the days to closure; save schema 125 (`Case.forum`), content API 110 and
three core templates.

**Evidence:** `tests/forum.rs` (a hearer alone the evening after; a panel and the elders without the
two households; a hearer of a party or a forum ended leaves it to the gathering; settled and
withdrawn; exact save and load); the forum's unit test; content validates.

## 2026-10-16 — BS: precedent

**Built:** ADR-0025 §2. Cases keep fact tags derived when heard; every finding is remembered as a
claim by those who heard it and told as news; sitters recall up to five of those they hold, the
most alike first; a forum's authority (informative, persuasive, binding; the template's, content
API 111) sets how far a recalled finding moves a stance; a finding against an identical recalled
one is recorded as a departure. A forum may be replaced by another, which is how its authority
changes. Save schema 126.

**Evidence:** `tests/forum.rs`: the hearer and the parties hold the finding; a second like case
heard by an informative hearer who saw it is found, departing from the first, and by a binding
hearer is kept to the first (-4 points of precedent); the forum unit test for precedent points.

## 2026-10-16 — BT: limits and review

**Built:** ADR-0025 §3-4. A limit is a law above laws, adopted through the amendment route and
changed only by its own rule; its predicate is one the kernel reads (a curfew's hours against the
year's light, a levy's share). A forum may be given review; where it and a limit are in force,
those a breaching law costs weigh challenging it, and the forum, reading the law against the limit,
may strike it down (`StruckDown`, wire 1.78). Content API 112, save schema 127.

**Evidence:** `tests/review.rs`: a curfew from nine to five, with a daylight limit and the elders
reviewing, is challenged by one it keeps home and struck down; a curfew from eleven to four, or a
forum without review, sees no challenge; a challenge saves and loads exactly. The forum unit test
reads curfews and levies against limits.

## 2026-10-16 — BU: rulings carried out

**Built:** ADR-0025 §5. A ruling is known person by person: one who knew a law struck down and has
not heard the finding keeps it, within memory, in a curfew's hours and a levy alike. A norm that a
forum's findings bind (`abide_by_findings`, content API 113), held apart from the gathering's,
weighs toward meeting what a forum imposes and is learned at the hearth from those whose households
met or refused it. A forum's findings are held against the forum, and such a grievance opens *cases
waiting*. The dashboard's Justice row; wire 1.79's settled, withdrawn, challenges, struck down and
the latest cases in words, shown in the Order and Government panels. The demo example `courts`.

**Evidence:** `tests/review.rs` (a ruling known person by person: those who heard it no longer keep
the curfew, those who knew the law and have not heard it do); `tests/forum.rs` (a forum's finding
blamed on the forum; the norm's points); the dashboard's Justice unit test; `web/tests/order.test.ts`.

## 2026-10-16 — BV: trade laws

**Built:** ADR-0026 §1. A duty on goods of a purpose bought at another settlement's door, owed to
the store in kind at the purchase and paid or kept back as the levy is; an embargo on a named
settlement's doors, kept or broken person by person as a curfew is; the duty in the replacement
cost of goods from elsewhere; the issue *goods fetched elsewhere*; each household's forecast of
either from the purchases and offers on record. Content API 114, save schema 128 (issue code 20),
ledger channel `Duty` (19), reason `Embargo` (154).

**Evidence:** `tests/trade_law.rs` (a duty on tools owed on sickles bought elsewhere, paid to the
store or kept back; another polity's duty binds nobody of this one; an embargo known and kept turns
the trip away, where the same scene without it buys; a world with a duty saves and loads exactly);
the forecast's unit test (a duty and an embargo, for a buyer and a seller, by hand). The probe
`civ-sim --example trade_laws` (three bands of 40, seed 1): 5 purchases between settlements in
three years; once the issue opened, 6 duties and 3 embargoes proposed at Oakholt, a duty passed 3–0
by a gathering of five and an embargo 2–0, and a duty 2–0 at Sedgebrook. Small volumes, small
gatherings: the villages were already short of food, which is the next thing looked into.

## 2026-10-16 — Rivers back in their banks

**Found:** villages emptied in their second to fourth winter. A monthly ledger of one village's food
showed the harvests were fine and the floods were not: bankfull had been set to 1.5 times each
reach's mean flow, where the research's 1.4–1.5 was a recurrence in years, so the flashy daily rivers
stood over their banks five to nine weeks a year and spoiled stores and seed on house floors.

**Fixed:** each landscape's climatology now routes its 300 years of surplus through the runoff store
and takes bankfull as the yearly peak reached once in 1.4 years (6.3 times the mean in the river
valley). Days over bankfull fell from 36–66 a year to 0–19; the probe village of 40 lives six years at
41–47 people. Seed 3's village still empties in its third year, after a flood of 27 times the
mean flow put a metre of water in its homes: a rare flood, left to stand. No schema or content change: floodplains are derived when a world is made or loaded.

**Evidence:** `weather::tests::bankfull_is_the_peak_flow_most_years_reach`; the flood, bank and
crossing tests; the six-year probe of seeds 1 to 3.

## 2026-10-16 — BW: organizations by stake

**Built:** ADR-0026 §2. A faction may carry a stake: the purpose of the goods its members sell,
who it admits (anyone who sells them, or one a member speaks for), who decides (its organizer or
its members) and its dues. Someone whose household offers goods a duty would serve organizes
others who sell them when what the best such duty would bring their household outweighs the cost
of organizing, they know another household that sells such goods, and no organization over them
exists that they know of. Applicants are admitted or turned away by its rules, each recorded, and
one turned away holds it against the organization. A *recognition* law names an organization;
while it is in force its members' households owe none of the polity's duties on its goods. The
government panel describes an organization, its members elsewhere, its applications and who
recognizes it. Content API 115, save schema 129.

**Evidence:** `tests/organization.rs` (organizing when a duty would pay and not when organizing
costs too much; admission by sponsorship and by an open rule, refusal held against it; a member
of another settlement stays one; recognition spares members a duty, and another polity's does
not; the panel's words; a world with one saves and loads exactly); the forecast's unit test. The
trade-laws probe, four years of seed 1: the villages live (137 people), but one purchase between
settlements in four years; a duty and an embargo passed at Oakholt, and nobody organized.

## 2026-10-16 — The M7b demo: fed villages bring no cases

**Ran:** `civ-sim --example courts`, as the M7b demo spec runs it, four worlds of 40 for 1,000
days each with the demo's logged nudges. With rivers in their banks the villages lived, fed, and
nobody took from another's store: not one case was brought in any world, so the court's path
(a case, a curfew, a forum that may review, a limit, a challenge, a law struck down) never began.
A second run with one more prior nudged by hand (objection to taking weighed a quarter) passed a
curfew in one world before a rare flood emptied it. Recorded as the demo's outcome
(`demos/m7b/m7b-demo.txt`); nothing was forced, and the spec's pictures wait for a world that
reaches a ruling.

## 2026-10-16 — BX: privileges and the barred

**Built:** ADR-0026 §3. A *privilege* law grants a recognized organization a licence (the sole
right to offer goods of a purpose at doors in the settlement) or a staple (the sole right to sell
there such goods fetched elsewhere). Households outside it weigh keeping it at each review of
their offers, as they weigh a levy: kept, the covered offers are withdrawn; broken, they stand at
the door. A member weighs bringing a breach as a case, heard by the gathering or a forum that
hears privileges, and a finding imposes the law's bundle. A workshop given up while its owners
keep a licence over what it makes is given up barred. The organization's line in the government
panel counts kept, broken, cases and barred workshops. Content API 116, save schema 130.

**Evidence:** `tests/privilege.rs` (a licence kept or broken by one outside the organization,
and broken unawares by one who never heard of it; a breach brought by a member and heard; a
workshop holding sickles and offering none given up as barred; a world with a privilege saves and
loads exactly); the forecast's unit test (a licence and a staple, for a member, a rival seller and
a buyer, by hand).

## 2026-10-16 — BY: corruption and patronage

**Built:** ADR-0026 §4. A common store's keeper weighs drawing from it for their own household at
each review, as a watcher weighs asking a payment, never above their objection's filter and up to
a share of what it holds; what they draw moves on its own channel, `Diverted`, and nobody is told.
When the store runs low, the keeper answers those they regard and passes over one they regard too
little, who holds it against the office. A duty may name a collector, who sees purchases brought
home and assesses them in full, or asks the buyer's household for a payment to assess nothing; a
household that will not pay is assessed and holds the asking against the office. A sponsor whose
law would fail may give food, before the gathering, to the households a gift would bring round,
if the gifts would carry it and cost less than the law is worth to them; a household owes its
patron what such gifts brought it, and its members' stances on the patron's laws gain for it. A
patron who saw a household they gave to stand against them gives it nothing more. The government
panel's law line says how a keeper, collector or sponsor acted. Content API 117, save schema 131,
wire 1.80.

**Fixed on the way:** a duty owed by a household that cannot make the good was valued at nothing,
so its levy cost nothing to weigh; it is now valued at what the household gave for it.

**Evidence:** `tests/stewardship.rs` (a keeper with no objection draws, one at the filter never
does; a low store's keeper passes over one they regard too little and answers one they favour; a
world with a diversion saves and loads exactly), `tests/collector.rs` (a collector who objects
assesses in full; one who asks is paid by a household that does not object, and refused by one
that does, which is assessed and holds it against the office), `tests/patronage.rs` (a sponsor
whose law would fail gives, and those given to owe it at the gathering; nobody gives for a law that
would pass, where nothing is owed, or when the law is worth nothing to them; a patron who saw a
client oppose gives it nothing more; a world with patron gifts saves and loads exactly).

## 2026-10-16 — BZ: closure, capture in sentences, and the M7c demo

**Built:** ADR-0026 §5. A body's membership may be closed to the adults of households in an
organization the polity recognizes, or in one it grants a privilege; with none, the body has
nobody and its gatherings fail, recorded. The core's `close_the_custom` amendment offers both, and
is weighed as any amendment is. The government panel says, for each organization with members
among a polity's people, what it has come to hold: laws its members proposed and who carried
them, offices its members hold, cases against them, those it turned away, who bought elsewhere,
and protected prices against the neighbours'. Content API 118, save schema 132, wire 1.81.
ADR-0027 sets M7d's design: claims in goods first, then keepers, then money's worth, metal and
coin.

**The demo:** three villages of 40, four years, two seeds, nudging only a report's half-life and
an organization's fixed cost. Seed 1: after the first nudge a purchase at a neighbour's door, then
an embargo and a duty on tools passed by a council of five; nobody organized even after the
second nudge. Seed 2: nobody bought elsewhere at all. Recorded as the outcome (`demos/m7c`): at
this scale trade law comes, capture does not.

**Evidence:** `tests/closure.rs` (a closed body admits members alone, and nobody without a
recognized or privileged organization; the core amendment offers both; the capture sentences;
a world with a closed custom saves and loads exactly).

## 2026-10-16 — CA: loans in goods between households

**Built:** ADR-0027 §1-2. A loan is a claim in a book of its own, apart from gifts and from what
findings impose. A household whose food will not last to its harvest asks neighbours with food to
spare, those it regards first; each lender weighs the loan by research 08-07 §1.3's reservation
rate from its regard for the borrower and the harvest it expects them to bring in, asks at least
a customary increment, and refuses when it believes the loan too likely lost. Loans fall due a
week after the borrower's harvest comes in; repaid, the lender's elder notes its word kept;
unpaid after the days of grace, defaulted and remembered. The wealth panel lists each village's
loans. Content API 119, save schema 133, wire 1.82.

**Fixed on the way:** the first build let a household that had just borrowed lend on what it
borrowed (a borrowed season's food counts as spare); one that owes now lends nothing.

**Evidence:** `tests/credit.rs` (a short household borrows from one with food to spare, at the
increment, due after its harvest, and asks for no second loan while it owes; a lender believing
the loan too likely lost refuses, and nobody lends to one short of nothing; repaid at the due day,
or defaulted when grace runs out; a world with loans saves and loads exactly); the reservation
rate checked against the money brief's illustration. Lived: three villages of 40 for four years
made 60 loans, 24 repaid, 18 defaulted, and held their numbers.

## 2026-10-16 — CB1: pledges and answers at the due day

**Built:** ADR-0027 §3, its first half. A lender that would refuse a loan may still lend against
the use of a field the borrower holds, or with a guarantor whose elder thinks well of the
borrower. At the due day the debtor answers once, as a finding is met: it pays what it can spare,
asks for time when that is not all, or refuses. A loan refused, or unpaid when the days of grace
run out, is remembered by the whole creditor household, and the pledge is taken: the guarantor
pays and the debtor owes the guarantor in turn, or the creditor works the pledged field until its
crop has paid the debt, and gives it back. Content API 120, save schema 134.

**Fixed on the way:** the first answer weighed what was owed in days of food, which made every
harvest-sized loan a coin toss for a household holding nothing; it now weighs the share of what
the household holds that the debt would take, at most all of it.

**Tested:** a debtor repays or defaults; one short asks for time, granted or not by regard; one
unwilling refuses; a guarantor pays and holds a claim on the debtor; a pledged field is worked by
the creditor from the day it lies between crops and goes back once paid; pledges and answers
save and load exactly. Lived (three villages of 40, four years): 69 loans, 21 times asked for
time and granted, 22 repaid, 15 defaulted, none refused at the due day, and not one pledge: no
lender refused a loan bare.

## 2026-10-16 — CB3: wage arrears

**Built:** ADR-0027 §3's last line. A workshop that could not pay a wage used to fail that day;
now what it and its owners cannot pay it owes the worker's household, in the same book as loans,
and it hires nobody until it has paid. When the debt falls due its owners pay what they can spare;
unpaid, the workshop fails and the worker's household remembers it. Content API 121.

**Tested:** wages owed one household add up in one claim; owners with grain pay them when due and
the workshop stays open; owners with nothing see it fail on the due day and not before.

**Lived:** in the M7c demo's world no workshop came up short of a wage in four years, so none was
owed; the loans of the same run included the first guarantor called on.

## 2026-10-16 — CB2: debts heard

**Built:** ADR-0027 §3's law. A village may pass *debts heard*: a creditor whose loan was refused,
or left unpaid when grace ran out, brings it before the gathering, the loan's witnesses its
account, and the finding either gives the debtor time or imposes what is still owed as a finding's
obligation, paid, refused or taken as findings are. Content API 122, save schema 135.

**Fixed on the way:** a world saved with a case that names no incident (a breach of a privilege,
now a debt) would not have loaded; saves now check a case's incident only when it names one. The
first lived run had both remedies in force at once in two villages; a law of debts heard now
replaces another.

**Lived:** with nothing nudged about debts, two of three villages passed a law of debts heard
within three years; 12 debts were brought and 9 found. The labour-days bundle is not built: no
behaviour yet sends one household's people to work another's fields.

## 2026-10-16 — CC1: lending from the store

**Built:** ADR-0027 §4's public lending. A village may pass *lending from the store*: a household
short before its harvest then asks the common store before its neighbours and borrows at the law's
terms (a quarter of the store at most, a tenth more owed), repaid into the store after the
harvest. Relief stays a gift. Content API 123; saves unchanged (the store is the loan's creditor).

**Lived:** with nothing nudged about lending, 51 of the 67 loans of the M7c demo's world in four
years came from a common store; 26 were repaid and 9 defaulted.

## 2026-10-17 — CC2 deferred; CE1: metal as content

**Measured first:** custody (ADR-0027 §4) answers a household holding more than its roof keeps.
In about 40,000 household-days of seeds 1 and 2 none did, so custody, keepers' lending and runs
wait for stores beyond a village's roofs.

**Built:** copper. A tool may serve for another (a copper axe for an axe): the work takes either,
the longer-lived wears first, and a household makes whichever way costs it fewer of its own hours
for each hour of use, the copper and ore that way needs included. Ore is picked on uplands or dug
from rare bodies; smelting is found by kiln-firers with ore at home, or taught. Content API 124;
saves and wire unchanged; worlds where nobody smelts are as before.

**Lived:** the observer taught smelting to one household of the M7c demo's world. In four years it
chose the copper axe as its way, its village knew an ore body 2 km off, and still none was cast:
its axes never wore below what it keeps. Copper waits on tools wearing out. A way is now chosen
only when its makings can be got, after a first build could have left a household choosing a
copper axe it had no ore for.

## 2026-10-17 — CD: money's worth for weighed metal

**Built:** ADR-0027 §5 for weighed metal. Copper is paid by weight: a holder values a kilogram at
what a kilogram bought in its remembered purchases, in its own hours, less the weighing, and holds
beyond about two weeks of its spending in it are worth less to it. The belief is read from trades
the markets already save, so saves did not change. Content API 125.

**Lived:** nothing yet: no world makes copper without the observer's help, so nobody pays with it.

## 2026-10-17 — CE2a: coin, its issues and purses

**Built:** the record coin needs before any mint. A piece of coin belongs to an issue (who struck
it, when, how heavy and how fine), and every holder's purse counts its pieces of each issue.
Payments move them issue by issue; anything else that moves coin is found again at midnight with
every issue's count kept. Save schema 136; content API 126.

**Lived:** nothing yet: no mint strikes coin until CE2b.

## 2026-10-17 — CE2b: the mint

**Built:** a village may name someone who knows how to cast copper to strike its coin. Its
households bring the mint the copper they do not need, with firewood to melt it, but only when the
coin they would get back is worth more to them than the copper; the keeper strikes it at home as
the duty of the office, and each household gets its pieces back less a 3 % fee that the village's
store keeps. Save schema 137; content API 127.

**Lived:** nothing yet. Nobody makes copper unaided, and even with copper a household would not
pay 3 % for coin that buys no more than its metal: the two minutes of weighing it saves on a
kilogram are worth less. Coin begins to matter when a village pays in it (CE3).

## 2026-10-17 — CE3a: pay for common work

**Built:** a village's first spending. Under a law of pay for common work, its store pays each
household coin for every hour it gives to the village's bridge, well, flood bank or palisade, eight
pieces an hour, as long as the store has coin left. Save schema 138; content API 128.

**Lived:** nothing yet: no store holds coin until a mint strikes some and keeps its fee.

## 2026-10-17 — CE3b: a levy in coin

**Built:** a village's common store may take its levy in coin, two pieces for each kilogram of
grain owed. A household holding coin pays with it when it has no better use for the coin, and
because the store takes it, a piece is worth half a kilogram of grain to anyone under that law,
more than the copper in it. So a household with copper to spare would now bring it to a mint.
Content API 129.

**Lived:** nothing yet: nobody makes copper unaided.

## 2026-10-17 — CE4a-b: assay and debasement

**Built:** those who know how to smelt can tell how much copper a coin holds. They value coin by
its copper and pay with the lightest pieces they have, as Gresham's law has it; everyone else
counts pieces alike and pays with the oldest. A village may also replace its mint with one that
strikes lighter pieces, a third more from the same copper, which looks like a gain to those who
count and none to those who weigh. Content API 130.

**Lived:** nothing yet: no world mints yet.

## 2026-10-17 — CE4c: foreign coin by weight

**Built:** coin struck by another village is taken by weight, at a tenth less than its copper and
less a few minutes of weighing, by those who cannot assay it, and is the first they spend. Content
API 131.

**Lived:** nothing yet.

## 2026-10-17 — CE5: the M7d demo, and M7 implemented

**Built:** the chronicle now records a village's first coin and any coin struck to new terms, and
the wealth panel tells each village's coin in sentences: its mint, the pieces struck, metal
waiting, the store's pieces and whose coin its households hold. Save schema 139, wire 1.83.

**Lived:** three villages of 40 for four years, two seeds, with copper smelting taught to one
household in each. Both lent and borrowed grain within their first year, with no nudge: 84 loans
in all, 54 of them from common stores, more than a third defaulted, some brought before the
gathering. A rerun of the first seed lived a different life, which found the old flake of the
polity test: a new world drew its identity, and so its tie-breaks, at random; tests and this demo
now make worlds of a fixed identity. Nobody smelted copper. The households taught to smelt still had plenty of stone axes,
and a household makes a tool only when it runs short, so no copper was made, no metal was weighed,
and no mint was ever proposed. Credit comes from need; coin waits on metal; metal waits on tools
wearing out. That closes M7d, and with it M7.

## 2026-10-17 — The M8 design

**Decided:** M8, the growing city, is split in four: scale first, then ways and carts and boats,
then planning and land, then taller buildings and earthquakes with the demo. Four briefs read the
research and the code. The plan's gate of 50,000 people at a year a minute is several hundred
times beyond the kernel today, and its cost grows faster than its people, so the gate becomes
10,000 people at a year a minute, measured on the owner's PC; the demo's city is measured, not
gated, and 50,000 waits for M9's lower detail. Three things the plan assumed are recorded as
gaps: the demo's planned capital names an outcome, homes cannot yet spread over a city's ground,
and carts need animals the content does not have.

## 2026-10-17 — CF: the baseline at scale

**Measured:** a year of three villages of a thousand now takes 33 minutes at Max, 38 % more than
before M6c and M7 landed. Three settlements of 3,334 live a day in about 30 seconds, one of 10,000
in about 45: 250 to 340 times short of M8's gate of a year a minute. One day of the three
settlements took 27 minutes: word of a gathering spreading to thousands at once, each hearing
inserted into one long sorted list. That is fixed next.

**Fixed:** a world of 10,000 saved but could not be loaded, because one section held more records
than the save format's checker allows by default. The checker's limit now grows with the section.

## 2026-10-17 — CI, first change: who heard what, kept by holder

**Fixed (speed, exactly):** the 27-minute day is now 66 seconds. Who had heard which claim was one
long sorted list, and word of a gathering reaching thousands moved most of it for each hearing;
it is now a short list for each person. Every saved section is the same, byte for byte, after a
month of three villages and ten days of three towns of 3,334, in both modes.

## 2026-10-17 — CG: households indexed by settlement

**Built (no change to what happens):** searches for sellers, givers, partners, foster homes and a
dozen others now look only at their own settlement's households, through an index checked against the
old scan in every test. Every saved section is the same as before.

**Measured:** no faster. Cost still grows as people to the power 1.5, steepening to 1.7 between
three and ten thousand: the cost lies inside a settlement as it grows (crowds at the hearth,
every buyer weighing every seller, longer walks), not in looking across settlements, as the
scale brief had supposed. The index stays for when there are many settlements.

## 2026-10-17 — CI, second change: company at the hearth without weighing the crowd

**Faster, exactly:** keeping company at the hearth no longer looks at everyone there for each person
who does; it starts from whom they know and draws strangers by place. Ordinary days of three towns
of 3,334 are 7 % faster; every saved section is the same as before.

## 2026-10-17 — CJ: routing measured, the route cache sized by the people

**Measured:** three towns of 3,334 plan about 5,400 new walks a day, each search looking at about
4,600 cells; the cache of routes already found was never cleared and filled once in ten days.
Routing is about an eighth of a day, not the large share the scale brief expected.

**Built:** the cache grows with the number of people, so a city does not keep forgetting its
walks. Nothing that happens changes. Bounds per region and an overlay wait for roads and faster
ways of travelling (M8b).

## 2026-10-17 — CL, first part: when goods move, only those concerned think again

**Faster, approximately:** in Accelerated mode a household keeps its view of its options through
the day. Every trade or gift anywhere used to make every household think again; now only the two
parties, and those whose plans named one of them, do. Ten days of three towns of 3,334 are 8 %
faster, and the statistical check that Accelerated mode lives like Detailed mode still passes,
though its villages are too small to test this change hard.

## 2026-10-17 — CH, first part: Max lived in chunks

**Responsive at scale:** at the fastest speed the host used to live a whole day before answering
anything, which at ten thousand people meant waiting twenty seconds or more. It now lives the day
half an hour at a time and answers between; a pause asked for during a day takes effect at its
midnight, where Accelerated mode may stop, and is acknowledged at once.

## 2026-10-17 — M8a closed: where scale stands

**Done:** six slices of speed work, five of them exact, one an approximation the statistical check
passed. A day of three towns of 3,334 now takes about 21.5 seconds instead of 22.8, and the one day
that took 28 minutes now takes one. The host stays responsive at that size.

**Not done, and why:** the target of a simulated year in a real minute at 10,000 people is about
130 times away. The measurements showed the cost is in people's decisions and walks inside a
growing settlement, which no exact speed-up of this kind removes; the target will be amended at
M8's end to what the kernel reaches, and cities of tens of thousands wait for M9's aggregate
detail.

## 2026-10-17 — M8b designed: ways, modes and traffic

**Decided:** a path becomes a way only when someone works on it, and then it has a name and a
keeper. The first ways of carrying more than a person can are the dugout on the river and the
handcart on a way; there are no beasts until animals are designed properly. People wait only where
something narrow makes them wait, at a bridge, a gate or a landing, and nothing they carry ever
vanishes in a jam.

## 2026-10-17 — CM: ways as records

**Built:** a way is now a thing with a name of its own: the stretches someone worked on, how wide
each is reserved, built and usable, its surface, who keeps it and when it was last kept. A kept
way's ground stays as worn as its upkeep, so people walk it at full speed; left alone it fades as
a path does. Each way counts the walks along it and, once a month, is called a lane, a street, a
main way or a way between settlements from what it joins, how it is built and how much it is used.
That name is only shown. The map draws ways and says what each is.

**Not yet:** nothing lays a way. Clearing, widening and grading are CQ's work, by households and
by law; until then a world with no ways lives exactly as before, which the digests show.

## 2026-10-17 — CN, first part: taking turns at bridges and gates

**Built:** a log footbridge takes walkers one at a time, about one every one and a half seconds,
and a gate in a palisade a few at a time each way. Someone who reaches one while others are
passing waits their turn; a wait of a minute or more shows on their walk and their household
remembers it. Nobody vanishes in a crowd and nobody is skipped.

**What it comes to:** a village of thirty never waits a minute at its gates; those who leave
together step through one behind another. Made slow on purpose in a test, people queued, waited
and still got where they were going.

## 2026-10-17 — CN, second part: where people wait

**Built:** the map's lenses now include Traffic: every bridge and gate that passed anyone in the
last month, how many passed and how long they waited, hour by hour, and the longest wait still
remembered. Anyone who waits a quarter of an hour or more becomes an incident, with how many
were ahead of them.

**What it comes to:** a fresh village shows its gates with waits under a second; only when made
slow on purpose do quarter-hour waits appear, and each reads as who waited, where and behind how
many.

## 2026-10-18 — CO, first part: a river a boat can use

**Built:** the engine now knows what a dugout is: hollowed from one trunk with stone axes, it
carries about 400 kg and needs 30 cm of water under it. It knows where the river is deep enough
for one today, how much faster the current carries it downstream than its paddlers can push it
upstream, and the quickest way by water from one bank to another. A boat is a thing of its own:
it belongs to a household, lies at the bank where it was left, and wears out after about twelve
years.

**Not yet:** nobody makes, owns or uses one. That is the next part's work, with loads carried by
boat and the trips that choose it.

## 2026-10-18 — CO, second part: fetching by boat

**Built:** a household with a boat now weighs an errand both ways: walking with one load, or
taking the boat, which carries far more but means walking to it, paddling, and carrying every
load between the boat and the door at each end. When the boat wins, someone paddles off, buys a
boat's load, and it travels as goods in transit, still the household's, until it is unloaded at
home.

**Found on the way:** the generated rivers are steep and fast, faster than anyone can paddle
against, so no boat could ever come back upstream. Paddlers keep to the slack water near the
banks, and now boats do too.

**What it comes to:** a camp beside deep water fetched 261 kg of stone by boat, thirteen hand
loads, in one long day; a camp two and a half kilometres from deep water still walks.

## 2026-10-18 — CO, third part: making a dugout

**Built:** a household with no boat now also asks, as it plans an errand, what a boat would
bring. If it knows how to make one, holds an axe, and the river near home is deep enough, it
weighs the hours a boat's load would save against the two hundred hours of felling and
hollowing a trunk. When the boat wins, it begins one on the bank, and its people choose to work
on it, no more than three at once, until it is done and drawn up ready.

**What it comes to:** a household of five beside deep water, whose neighbours wanted stone, made
its dugout in seventeen days and then sent its errands by water. A village with no reason to go
far by boat makes none.

## 2026-10-18 — CP, first part: where wheels go

**Built:** the engine now knows what a cart needs from the ground. It goes on a worn trail or a
way wide enough for it, over a bridge only if the deck is as wide as the cart, and never over a
log laid for walkers or across rough ground. Pulling it uphill takes more the steeper it gets: a
gentle slope of one in twenty takes three and a half times the pull of the level, and a slope of
one in ten is more than one person can manage with a full load.

**What it comes to:** a loaded handcart goes round a steep ridge by the level pass, while an
empty one goes straight over. Nobody has a cart yet; making one, and choosing it for an errand,
come next.

## 2026-10-18 — CP, second part: fetching by handcart

**Built:** the core now has a handcart, which carries 150 kg, seven times what a person carries
home. A household with one weighs an errand three ways, on foot, by boat or by cart, counting the
cart pulled there empty and back loaded along the ways wheels can take, the pushes between each
door and the way, and the loading and unloading. When the cart wins, someone pulls it to the
seller, buys a cart's load, and pulls it home with the goods in transit until they are unloaded.

**Found on the way:** a bridge's deck was taken to lie at the level of the river bed, so a cart
would have had to drop down into the river and climb out again. A deck now sits level with the
higher bank.

**What it comes to:** a household with a cart at its door, and a way laid to the other camp, sent
for 150 kg of stone in about an hour and a half of pulling, where on foot it would have brought
20 kg. Nobody makes a cart yet; that comes next.

## 2026-10-18 — CP, third part: making a handcart

**Built:** carts now need a technique, wheels on an axle, which takes fitted woodwork and is
rarely found by trying: in practice someone brings it. A household that knows it, holds an axe
and has the timber asks, as it plans an errand, what a cart would bring. When the cart would
save more than it takes to make, it begins one at its door, the timber comes out of its store,
and two of its people at a time work on it until it is done.

**Found on the way:** a technique learnt at home is learnt from the age of the work it opens,
and the new technique opened none but the cart's own making, so nobody could have learnt it as
a child. Such a technique is now learnt for the work of making the vehicle.

**What it comes to:** a household taught the technique made its handcart and sent its next
errand by it. A world where nobody knows wheels on an axle makes no carts.

## 2026-10-18 — CP, fourth part: carts meet by clearance

**Built:** a handcart needs 1.8 m to pass another, and a worn trail is narrower than that. Where
a cart's way is too narrow for two, a cart setting off waits at the near end for any cart
already coming the other way, until it has passed. Carts going the same way just follow. A cart
leaving its own door that would wait more than a quarter-hour stays home, and its puller walks
instead; away from home a cart always waits, so none is left stranded. Households remember these
waits, as they remember waits at bridges and gates.

**What it comes to:** in the test, four carts set off at once on a narrowed way. Two went
without waiting, one turned back at its door, and one waited for both oncoming carts before
heading home.

## 2026-10-18 — CP, fifth part: boats and carts on the map

**Built:** the observer now shows boats and carts. Each is drawn where it stands, or beside
whoever has it out, moving with them. One still being made is drawn faint, and one wears paler
with age. Pointing at one says whose it is, how far it is made and what it carries.

**What it comes to:** you can watch a household's cart go to a neighbour's door and come back
loaded. Nothing in the simulation changed for this; the map only reads what is already there.

## 2026-10-18 — CQ, first part: what poor ways cost

**Built:** households now remember where their carts lose time. A climb costs a cart more than
level ground, and a stretch too narrow for two makes it wait or turn back. Each household keeps,
for each place, how many hours it lost there, and the memory fades over time as other
remembered troubles do. This is what a household or a village will later weigh before laying
a way, widening one, or easing a slope.

**Found on the way:** the test village's ground is gentle. An empty cart loses nothing on its
rises, and a loaded one only a second or two, too little to remember. The test makes the
puller far weaker so the climbs show.

## 2026-10-18 — CQ, second part: passing places

**Built:** a household whose carts keep waiting where a trail is too narrow for two clears a
passing place halfway along: a short stretch widened to two carts' width. It weighs the waiting
the place would spare it over ten years against the hours of digging. If the place is worth it,
its people walk out and clear it, a few hours at a time, until two carts can pass there.

**What it comes to:** one cart turning back is not enough to make anyone dig. A household that
turned back twenty times cleared its passing place within a few days.

## 2026-10-18 — CQ, third part: passing places by law

**Built:** where carts of several households wait at the same narrow stretch, the waiting may be
worth a passing place to all of them together though to none alone. The settlement's gathering
can now have the polity clear one by law, as it builds a flood bank: each household weighs what
the place would spare it against its equal share of the digging, and once the law passes the
polity lays the place out and each household is asked its share.

**What it comes to:** in the test scene the buyer's turnings back raised the issue, someone
proposed the law naming the stretch's middle, and once it was in force the households' shares
cleared it to two carts' width.

## 2026-10-18 — CQ, fourth part: laying a way on worn trail

**Built:** a cart rolls much harder on a worn trail than on a laid way. Each haul now records,
cell by cell, the seconds the trail cost it beyond a way. At its yearly review a household
weighs laying a way of cleared ground over that trail near home against the hours of clearing,
and if it is worth it, its people clear it a few hours at a time.

**What it comes to:** with a weak puller hauling a season's loads, a household laid about 2.5 km
of way and cleared it in under four months. Thirty hauls were not enough: the household marked a
shorter way out but never chose to clear it over its other work.

## 2026-10-18 — CQ closed; CR, first part: travel measured

**Built:** slice CQ is closed with four works on ways; the rest wait for a world that needs
them. The world now counts its travel as it happens: every trip by what it is for and how it
goes, every wait at a bottleneck, and each resident's day of travel by what their household
lives by. Nothing reads the count to choose; the dashboard reports it.

**What it comes to:** over a year in the dashboard's five worlds, farmers' and workshop-keepers'
days held about half an hour of travel, others' nearly an hour, and every trip was on foot.

## 2026-10-18 — CR, second part: where to live weighs the walk

**Built:** each household now remembers how long its members spend travelling each day. When
it weighs moving to another settlement, it counts its own day's travel against what people
there travel: an hour a day more than people there tips it a little toward going, as food
others seem to have does.

## 2026-10-18 — M8b closed; M8c designed; CS, first part: where people go from home

**Built:** M8b is closed, and M8c (planning and land) is designed in ADR-0030. Its first slice
makes where a household builds a choice, and that choice needs to know where its people go. So
each walk out of a home's door now counts as a trip to the place it ends, and each person holds
those trips, fading over months, for the places they go most. Nothing reads them yet.

**What it comes to:** in a new village's first days, people's trips from home went to the
hearth, to their own fields some 400 m out, and to the places they gather and draw water.

## 2026-10-18 — CS, second part: where a household builds a home is a choice

**Built:** a household about to build a home now looks for clear ground near its old spot, at
the point that would make its people's walks shortest, and partway toward the places they go
most. It counts each plot's cost in hours of walking over five years, plus the levelling the
plot needs, and takes the cheapest. The plot keeps a note of what it weighed. Homes may now go
as far from the hearth as people will walk to a field, not just five minutes' walk.

**What it comes to:** in small villages most homes still stand by the hearth, because they were
built before anyone had been anywhere. The first trial let homes drift toward a neighbouring
settlement people traded with. That is a move between settlements, so homes now stay within a
field's walk of their own hearth. A second catch: a world saved halfway through a day chose
differently once loaded, so the day's trips now count from the next midnight.

## 2026-10-18 — CS, third part: why here

**Built:** a building's readout in the observer now ends with why its household chose that
spot: how many other sites it weighed, and how many hours of walking and levelling it saved
over the next best. Slice CS is closed.

## 2026-10-18 — CT, first and second parts: a plan laid over the ground, as a law

**Built:** the kernel can now lay a plan over the ground: a grid of blocks with streets of one
width between and round them, each block cut into two rows of parcels, and a square at the
middle. Anything that would fall on water, steep ground or someone's plot or field is left out
and counted. A plan is now a kind of law. Its village notices three troubles: a household that
found nowhere clear to build its home, a building put up on a worn trail, and a home built
farther out than any before it. When one of those is fresh in memory, someone who knows how to
lay ground out with cord and stakes (one founder in ten does) can lay the plan up to six ways:
at the hearth, either way round, and at the village's edge on each side. Each household works
out what each would save or cost it in hours, and the one put forward is kept with the law
exactly as laid. A later plan becomes the next version. Passing a plan builds nothing, and it
does not yet keep anyone off its streets.

**What it comes to:** in a village two days old, five of the six layouts fit; the square at the
hearth never does, because the first homes stand round it. Nobody gains yet, since everyone
already has a home to live in.

## 2026-10-19 — CT, third part: a plan's ground kept open, or built on

**Built:** a plan in force now matters to those who build. A household whose eldest knows of
the plan and chooses to keep it (as a rule for building is kept: by what they hold of the
gathering's say, how they stood on the law and how they regard whoever put it forward) looks for
its next plot off the plan's streets and square, and builds elsewhere only if it finds no such
ground. Every building begun where the plan lays out ground is counted on the law as keeping it
or not, and one begun on a street or the square is recorded as an encroachment. Nothing yet
follows from that record; cases come with slice CV.

## 2026-10-19 — CT, fourth part: a plan on the map

**Built:** the map now shows every plan put forward or in force. Its parcels are outlined and
the streets and square it keeps open are tinted; where a way people already use runs over that
ground it is outlined in grey, and a building standing on reserved ground is ringed in red. A
plan only put forward is drawn fainter than one in force. Pointing at any of it says which layer
it is and the plan in the kernel's words. Slice CT is closed.

## 2026-10-19 — CU, first part: a plan's keeper gives parcels

**Built:** whoever puts a plan forward now keeps it. While they live there, a household about to
build a home is offered the free parcel nearest the hearth and weighs it like any other plot, by
the hours of walking and levelling it would cost. If it builds there, the plot remembers the
parcel and that it was given by need, the keeper's staking is counted, and the next household is
offered the next parcel. If the keeper dies or leaves, the plan stays but gives nothing until a
new version names someone. In the test village the plan's parcels, laid over sloping ground,
usually lose to level ground closer to where people walk; they are taken where nothing better
is near.

## 2026-10-19 — CU, second part: parcels by lot, for a fee, or by the keeper's choice

**Built:** a plan can now say how its keeper hands out parcels. Besides "by need" (the nearest
free parcel), a plan can give them by lot, sell them for a fixed fee paid once into the common
store, or give them only to households whose eldest the keeper thinks well of. A household
weighs a parcel's fee as the hours it would take to make that much of the good, and pays as it
starts building. The plot remembers which rule it was given by, and the plan's description says
so. The core plan still gives by need, so worlds run exactly as before.

## 2026-10-19 — CU, third part: ground rent

**Built:** a plan that hands out parcels by offer can now ask a yearly ground rent in food instead
of, or as well as, a one-off fee. Households weigh the rent as the hours of work it would cost
them over the years they weigh a site, so a parcel for rent alone is open to a household with
nothing put by. Each year on the day its plot was given, the household owes the common store a
year's rent; it decides whether to pay much as it would a fine, pays from food it can spare, and
the chronicle says whether it paid. Nothing yet follows a refusal: bringing cases under a plan is
the next slice.

## 2026-10-19 — CU, fourth part: phases

**Built:** a plan can now open its parcels a phase at a time, nearest first, so a town fills in
from where it starts instead of scattering over the whole grid. The next phase opens once most of
the parcels already open are given. A "build by" deadline was set aside for now: a household is
only given a parcel as it starts building there, so no parcel ever sits given and empty.

## 2026-10-19 — CU, fifth part: fields under a plan

**Built:** a plan can now say what happens to fields lying where its streets and parcels go. It
can still go around them, or take them, in which case the families who farmed them hold it
against the gathering, or offer to buy them from the common store. A family accepts if the
payment is worth more of its own work than breaking new ground elsewhere would cost; if it
refuses, its field stays out of the plan. A field the plan has taken is not sown again, and once
its last crop is in, homes can be built there. The settlement's own fields go to the plan at once.

## 2026-10-19 — Fix: fines for breaking a privilege were never asked for

**Fixed:** when the gathering found that someone had broken an organization's privilege, the
fine and compensation it imposed were recorded but nobody was ever asked to pay them, and a save
holding one could not be loaded. They are now answered like any other finding. Found while
preparing cases under town plans, which would have hit the same problem.

## 2026-10-19 — CV, first part: cases for building on a plan's ground

**Built:** when a family starts building on ground a town plan keeps for streets or parcels, the
neighbours who can see it and the plan's keeper now notice. One of them may take it to the
gathering if they care enough about the plan and do not like the builder too much to accuse them.
The gathering hears it like any broken rule and, if it agrees, can order a fine and amends, as
the plan sets out. The town's plan in the core content sets none yet, so such a case is heard
but asks nothing. Pulling the building down or letting it stay for a yearly payment comes next.

## 2026-10-19 — CV, second part: taken down, or allowed to stay for a payment

**Built:** a town plan can now say what happens to a building found on its ground. Either it is
pulled down once the time to pay the fine has passed, or the family may keep it by paying the
common store something every year. A family whose building is pulled down holds it against the
gathering. For now the building comes down all at once on its day; nobody is yet seen doing the
work, because the crews that pull buildings down in the game only work against a fire.

## 2026-10-19 — CV, third part: people weigh what breaking a plan would cost

**Built:** a family deciding whether to respect a town plan now thinks about what happened to
others who did not. If they have heard that the gathering found against someone who built on the
plan's ground, they count the fine, the yearly payment or the loss of the house, and how likely
that seemed to them, against the trouble of building elsewhere. Families who have heard nothing
of it, or have forgotten, are not deterred. This closes the work on cases under town plans.

## 2026-10-19 — CW, first part: rules about where homes go

**Built:** a gathering can now make two new rules about building. One says a family that fires
pots or bakes in its own kiln or oven must build its next home well away from its neighbours,
because those fires can catch. The other says a new home, and the dung heap beside it, must stand
well away from the wells, because filth seeps through the ground into the water. People propose
the first after a fire and the second after sickness at home, and each family decides whether to
follow them when it builds.

## 2026-10-19 — CW, second part: districts in a town plan

**Built:** a town plan can now set aside a ring of its plots for stores and workshops only, or for
homes only. The plan's keeper offers families looking for a place to live only plots where homes
are allowed, and people who respect the plan don't put a building where its kind isn't allowed.
Buildings already standing are left as they are. This finishes the rules about where things go.

## 2026-10-19 — CX, first part: the land report

**Built:** the long-run report now has a line about land. For each village it says how many
people live per hectare, both across the whole settled area and on the house plots alone; how much
was paid for plots; how much of each town plan has been handed out or built over, and how many
cases are still waiting; and how much families thought their plots were worth, measured in the
walking time each saved them, by how far from the village hearth the plots lie.

## 2026-10-19 — CX, second part: the land map

**Built:** the map has a new Land switch. Turned on, it colours every plot by what is actually
known about it: brown where a family paid the plan's fee for it, green where the family worked
out how much walking it saved them (darker the more it saved), and just an outline where nothing
was recorded. Pointing at a plot says which, in those words. The engine still keeps no "price" of
land of its own; the map only shows what was paid and what families reckoned.

## 2026-10-19 — CX, third part: the biggest town, measured

**Built:** the speed test now also reports how densely each settlement lives. One town of 10,000
people ran its first month at about 40 seconds of computer time per day, roughly twice what the
same number of people cost when split into three villages, and used about 1.6 GB of memory. It
covered 132 hectares, about 76 people a hectare, which is what compact villages and small towns
of the past reached. This finishes the planning and land part of the growing-city milestone.

## 2026-10-19 — Fix: families no longer run out of water overnight after a long day in the fields

**Fixed:** now and then a family that was already low on water worked its field right up to
nightfall, came home in the dark, and could not go for water, so by midnight it had none. People
only fetch water while there is light, and the rule that sends someone in the last of the light
never got a chance because everyone was still out working. Now, when a family's water would not
last until morning, its people stop working early enough to make the trip and eat before dark.

## 2026-10-19 — Planning the last part of the growing city: tall buildings and earthquakes

**Decided:** the next stretch of work lets people build houses up to four storeys, with the
building methods that make that possible (roof trusses, frames built storey on storey, stone walls
tied in at each floor) spreading only as people learn them. The observer gets an earthquake tool:
each building is checked once against the shaking, some crack and some fall, and the village can
then argue about rules on height or tied walls. Villages can also raise public buildings, such as
a common storehouse, a hall or a watchtower, but only when they have a real problem that building
would solve. The milestone ends with a demonstration run of a port town and an inland town.

## 2026-10-19 — CY, first two parts: why nobody builds a framed house, and room in the plans

**Found:** nobody in any world can ever build a framed house on their own. The people who found a
village don't know how, and nothing they do leads them to work it out; only the observer can teach
it. And when a family decides what to build, the price of land never comes into it, only where to
put it. Both are now on the list for the next step.

**Built:** the building plans now have room for taller and longer buildings, up to four storeys
and twelve bays, and for the new parts that come next (roof trusses, posts stacked storey on
storey, walls tied in at each floor, windows and stairs). Nothing uses that room yet, so every
village builds exactly what it did before.


## 2026-10-20 — CY to DA: taller buildings that stand or fall by their weight, and the first earthquake

**Built:** the building plans can now describe houses of up to four storeys with walls that thin
storey by storey, windows and doors, a stair, roof trusses, posts a storey high and timber ties
laid into stone walls at each floor, each costed in hours and materials from the content files.
The checks that decide whether a building stands now weigh a stone wall's own weight and what the
walls above put on it, and an untied wall counts as standing its whole height with nothing to hold
it, so a tall untied rubble house cannot stand where a tied one does. Framing can now be worked
out by people who build huts, about once a generation in a busy village, instead of only through
the observer, and the three new ways of building (trusses, storeyed frames and tied walls) are
found the same way. Families now weigh a narrower, taller house against the ground and the walking
it saves, and tie their walls when they know how.

**Built:** the first half of the earthquake. Each wall and post now has a measure of how close it
is to toppling or sliding when the ground shakes it sideways, and the observer's shaking checks
every standing building once: a building's own response is drawn once and never redrawn, what
fails comes down as a collapse does (so a night shake kills more than a noon one, with no rule
saying so), and a stone wall that holds but strains is left cracked, weaker until someone mends
it. Every shaking and what each building did is kept and saved. The button in the observer and
the earthquake panel come next.

**Built:** the rest of the earthquake. The observer has a "Shake…" choice from felt-by-all to
violent, and the dashboard reports what shakings did on a row of their own, so the observer's
own shaking never counts as the buildings' failing. Stone walls now hold by their mortar as well
as their weight, so fired brick in lime outlasts rubble and rubble outlasts mud brick, while a
light timber frame rides out far more than any of them. Every building that fell or cracked is
an incident with its own page, each shaking has a page listing them, and the chronicle links to
it. Tests now show that two copies of one village, the same house tied in one and untied in the
other, meet the same shaking alike and the untied one never fares better; that a crack survives
a save until the wall is mended; and that the observer's collapses stay out of the failures row.

**Deferred:** a map layer for the damage (the Incidents panel already lists and links it), and
a check of the frame's joints, so a timber frame now looks stronger than it would be.

**Built:** what a village does after a shaking. Two new rules can be proposed once buildings have
come down: one keeps houses of rubble or mud brick to a single storey, and anyone may put it
forward; the other requires stone or brick walls above a storey to be tied into the floors, and
only someone who knows how to tie them can propose it. A family whose two-storey house fell
reckons what the height rule would take from it in lost floor and opposes it, while its neighbours
do not. Builders who keep a rule build a storey lower where it asks. And a fall is now remembered
against every craft the building used, so a fallen rubble wall makes the next rubble walls
thicker, not only the timbers.


## 2026-10-21 — M9 closed: household resolution, skips and climate

**Built:** M9 keeps one person record per resident while allowing settlements away from the observer's
focus to resolve household work once per day. A focused settlement remains Detailed; the observer
can hold another settlement in detail or follow a resident and see the day's current activity block.
Time skips run the same household machinery and can stop at a date or a marked event. Climate
influences are saved, shown in the weather panel and chronicle, and flow through temperature,
precipitation, snow, soil water and harvest. The ten-year M9 report records a forced climate change,
2,000 people growing to 2,576 across eleven settlements, a 28.2 MB save reloaded with all residents,
and a measured rate of 0.039 simulated years per minute. The 100,000-person gate measured 224
seconds per simulated day, about 140 times slower than its target; the gate was amended to the
measured result. This is a selected lived run and an engineering limit, not a historical validation.
See [the M9 run report](../../demos/m9/m9-demo.txt) and [the plan's evidence](../../PROJECT_PLAN.md#9-decisions-log).

## 2026-10-22 — M10a, slices DO–DR: route work and the first water mills

**Built:** route fields now survive terrain revisions when changed tiles cannot affect the cells
those fields reached; trips wear only the modes using a way. Per-settlement route landmarks were
measured and set aside when they did not improve the many-settlement run. M10a then added saved
water-power installations, daily output derived from river flow, recipe energy requirements and a
household decision to dig a headrace and build a mill where expected savings repay the work.
The mill's installation, ditch and saved household observation state survive save/load; the wheel
idles on a dry reach and produces less when river flow falls. A selected seed-3 run with the
technique known and 600 kg annual grinding saw all six households build mills, with 0.5–1.0 m falls
and 8–24 m headraces. Shared grinding, fuel and iron remain ahead. See [Industry and Water Power](industry-and-power.md)
and the M10a slice records in [the project plan](../../PROJECT_PLAN.md#7-milestones).


## 2026-10-22 to 2026-10-24 — M10a closed; M10b closed; M10c underway

**M10a, power and the works:** after the first water-mill slice, the merged implementation added fuel by heat, unattended batches, bog-iron bloomery and forging, workshops with their own stations and multiple production lines, coal seams and flooded pits, bailing and atmospheric engines, crews and shifts, powered machines, coke and blast-furnace work. Slice DT closed the milestone. The detailed vocabulary, save versions and evidence remain in the [M10a plan entry](../../PROJECT_PLAN.md#7-milestones) and [industry guide](industry-and-power.md).

**M10b, rail and gas light:** lamps and after-dark visibility were followed by timber wagonways, staged track, wagons, coal locomotives, block-based train runs, stations, timetables, freight, passenger fares and polity-built lines. Gasworks, holders and mains supply connected buildings; a polity can also arrange street lighting. Slice DY closed M10b. Some choices carry explicit design nudges recorded in the plan; those are authored priors, not evidence of unaided emergence. See [mobility and light](mobility-and-light.md).

**M10c, services and letters:** slice DZ added care by close kin or known people outside the household, food fees, care reputation and observer records. The first EA part now separates maternal deaths into bleeding, fever and obstructed labor and introduces birth-attending and clean-hands techniques, including increased fever risk for an attendant coming from care of the ill without clean hands. A second EA step added calls for an attendant before a due birth, fee settlement at the birth, saved attendance outcomes and observer wording for births attended. EA is now complete. Teaching, literacy, inoculation and the health office remain ahead. See [services and care](services-and-care.md).

The M10 work advances boundary versions to wire 1.104, save schema 192 and content API 179. M9 remains the latest committed observer video. No M10 milestone video was added in this merge; the plan places the complete demonstration in M10d. These status descriptions are based on merged source and plan, not a claim that a newly captured live demo exists.

## 2026-10-27 — M10c closed; M10d money through slice EI

**Built:** slices EB–EE completed M10c with teaching, literacy and household records, inoculation,
disease reporting, sickhouse and related public-health duties. M10d then added a household-specific
money valuation table and acceptance belief (EF); safekeeping of goods with ownership retained and
receipts from literate keepers (EG); notes redeemable for deposited goods, with refusal and
acceptance affecting local value (EH); and bounded note lending, presentation runs, temporary
suspension and debt hearings under *bearer heard* (EI). The [money and notes guide](money-and-notes.md)
explains the data and decision flow. Exact implementation details, saved fields and slice evidence
are in [the M10 entries in the plan](../../PROJECT_PLAN.md#7-milestones).

**Current state:** M10c is implemented and M10d is underway. Wire is 1.106, save schema 214 and
content API 195. Polity-issued notes, counterfeiting and the complete M10 demonstration remain
planned. M9 is still the newest committed observer video; this merge added no M10 recording. This
journal summarizes the merged implementation; no new test run is claimed here.

## 2026-11-03 — M10d through counterfeiting; finalized development merged

**Built:** slice EJ adds common-store notes issued under a polity's law, dues paid in those notes,
legal tender for loans, suspended redemption and the derived fiat label. Slice EK adds false notes,
their recognition at payment and redemption, recorded finds, and a law that can bring a passer
before the gathering. The complete observer demo remains unfinished; the M9 video is still the
newest committed observer recording. See the [plan's M10d record](../../PROJECT_PLAN.md#7-milestones)
and [money and notes guide](money-and-notes.md).

**Merge evidence:** the finalized `claude/claude-development` head had successful GitHub checks for
the Windows kernel, kernel library, generated schema, web observer and full homelab chain before it
was merged. The experimental `claude/claude-verification` branch remains separate from `main`.
Boundary versions are wire 1.106, save schema 219 and content API 200.

**M10 example (slice EL):** the merged `m10_world` example creates multiple settlements and uses a
logged observer intervention to introduce the M10 vocabulary to one resident in alternating
settlements. The others receive no direct introduction. It records what people adopt during the
lived run. The homelab workflow can run the example and retain its text record as an artifact. This
is simulation evidence, not a new observer recording; M9 remains the newest committed video. See the
[M10 guide](money-and-notes.md#multi-settlement-m10-example) and [demo gallery](../../demos/README.md).

## 2026-11-04 - Unreal M3 continuation: living structures and terrain grounding

On `codex/unreal-m3-living-structures`, the M2 standalone Unreal client is implemented and
M3 remains in progress. The [M3 evidence record](../../demos/m3/README.md) follows the
successive woodland, crop, ground-cover, natural-maintenance and fitted-thatch changes.
Those are functioning renderer/kernel integrations, not completion of all visual milestones.
M6 and later Unreal visuals remain unfinished.

The terrain continuation traced artificial cut-bank cliffs to floodplain carving, separated
from the much smaller saved earthworks. Generator 2 retreats newly incised banks using the
existing talus constraint; old saves keep their terrain. Changed routes exposed a real search
budget failure that stranded residents away from food. A bounded plain-A* retry repairs that
case; the original crowded-home test passes without injected food or construction.

Unreal's former cell-corner sampling displaced the kernel's cell-centred raster by half a
cell. Shared sampling, centred mesh vertices and full-map borders now agree, verified in
the native edit/collision/vegetation probe. A controlled larger-village scenario lived another
year, growing from 489 residents/100 buildings to 522/115. Screenshots show actual completed
and unfinished roofs; no manually placed city is presented as emergent construction.

The final full kernel suite passes 1,405 tests (three existing ignores), commons 31 tests,
web 213 tests and 30 browser checks (15 existing skips), with fmt, strict Clippy and content
validation clean. All ten fresh ten-year smoke worlds pass. During validation, `4e771385`
corrected two independent checker omissions; exact recorded-identity replays then isolated
real council-transition and connected-trail defects. Commit `17ad52c2` fixes them without
waiving gates. Both council replays pass ten years, and the coastal trail replay passes year
one; historical votes still round-trip exactly.

Shared river sections now close outer-bend gaps. The updated package passes lifecycle,
terrain edit/collision/restoration and the 522-person village at two viewing distances.
The overview measures 6.614/9.285 ms mean/p99 frame time at 1440p with concurrent tests;
the closer view measures 8.853/11.457 ms. These are limited observations, not proof of city
scalability. No new game-derived assets were imported. The M3 evidence record preserves
captures, commands, known limitations and the next tasks. Photorealistic water and shores,
natural building expansion and richer ecology remain unfinished.

### November 4: channel relief and continued village life

Generator 4 cuts initial channel bowls from the final hydrology's catchment flows, using
a bounded content depth/width prior. It protects fixed outlets, subsea ground and retained
basins, then recomputes drainage. A separate confluence correction keeps a tributary's own
flow instead of assigning it the downstream combined catchment. The seed-7 resolved-bank
diagnostic improves from 95.7% below mean stage to one of 724 samples; changed sample counts
reflect corrected narrow tributaries. This is a geometric diagnostic, not hydraulic calibration.
Old saved terrain, water, earthworks and reaches remain byte-identical.

The first full sweep exposed one real cart save/resume bug and several brittle scenario
prerequisites. Crossing scheduling now rebuilds its derived facility index when needed after
load. Fixtures explicitly establish usable knowledge, near-harvest credit, roofed storage,
reachable worksites and the law identities they exercise. Their assertions and production
economic/combat/policy parameters remain unchanged. The final full kernel sweep passes 1,423
tests with three existing ignores; ten worlds pass ten years. Strict checks, commons 31,
web 213, content, DLL/header and final package checks pass. A separate browser-history
fixture now supplies a test-only shortage and lets the kernel produce the proposal/vote;
government/history passes in the final browser sweep. That sweep passed 29 checks and
exposed one invalid paths assertion: a nonzero plan revision was mistaken for a visible
plan count. The test now compares actual kernel plan identities and passes three independent
repeats. The 15 existing opt-in skips remain; no failure is left unresolved.

The new settlement lives another 365 days, growing from 471 residents/103 buildings to
496/114. The later native capture visibly completes most roofs through ordinary household
work. Final lifecycle, night, terrain edit/collision/restoration and three saved-world views
pass. At 1440p the later overview measures 6.694/8.985 ms frame mean/p99 and 2051.5 MiB;
concurrent validation makes this an observation rather than an isolated benchmark.
The nearly uniform ground, sparse vegetation, repeated architecture and angular banks remain
large visual gaps. No new game assets were imported; M3 remains incomplete.

The next renderer slice expands budgeted woodland residency and includes the camera offset
in culling. At the same elevated view, 2108 trees replace the old 104 resident instances;
frame mean/p99 is 5.762/7.675 ms versus 5.608/7.369 ms before, without concurrent validation.
Stable placement, habitat/clearing/terrain agreement, reduced and disabled budgets, and
native lifecycle pass. Unchanged building/field footprints avoid vegetation rebuilds.
The existing CC0 fir kit is reused; pale foliage, regular spacing and abrupt habitat edges
remain. Captures and exact native receipts are in the M3 evidence record.

The woodland material follow-up restores the source fir shader's zero specular setting
and shares the kernel snow line across four materials/eight tree slots. Winter branches
now agree with snowy ground and roofs; summer remains evergreen. No geometry, ecology,
resource or save state was added. Final native summer/winter bindings, terrain edit/restore,
wide village and lifecycle checks pass. Winter (6777 trees) measures frame mean/p99
10.371/12.326 ms; the same 496-person village (2108 trees) measures 5.795/7.521 ms at 1440p.
The source correction only slightly reduces pale foliage. Lighting contrast, dry uniform
ground and sparse understory remain major gaps. Existing CC0 assets only; M3 is incomplete.

An opt-in atmospheric-lighting comparison now builds and runs alongside the default rig.
Physical daylight exposed a cached-lighting range warning, resolved by setting the cache
range to cover the camera; it was not suppressed. Revised night exposure improves readability.
Final candidate day/night/winter and default village/lifecycle checks pass functionally,
but accelerated-time adaptation and daytime canopy quality remain unaccepted. The default
is retained. Native captures, limitations and the next validation task are in the M3 checkpoint.

The next slice connects the existing regional soil water, daily precipitation and temperature
to shared terrain shading, with separate bounded responses for porous and mineral surfaces
and snow applied last. An identical paused lived world shows modest darkening; native values
match all terrain tiles. Frame mean/p99 is 6.317/8.621 ms versus 6.266/8.143 before at 1440p.
Winter, terrain/collision/restore, the frozen 496-person village and lifecycle pass. The
six-design construction fixture initially failed because its grid extended past the new map
edge; fitting its actual roof bounds inside the map restores strict save/load and exact
damage/repair checks. No production placement or save checks changed. Rust formatting and
all-target workspace Clippy pass; unchanged simulation/web sources retain their prior gates.

A 110-second 10× recording advances 1760 simulated minutes, crossing dusk, night and sunrise
with real agent activities. It exposes overly bright low-sun fir canopies, so atmospheric
lighting stays opt-in. Capture rate/duration are configurable, missing FFmpeg is reported
before launch, and logs survive encoder failure. No new assets or simulation state were added.
The README/gallery now show the ground comparison; the M3 record keeps the raw receipts,
the rejected lighting behavior and the next work. M3 and later visual milestones remain open.
