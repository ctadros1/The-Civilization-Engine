# Brief: across a river nobody wades, in stages (the household ferry)

Status: **stage 1 built (2026-12-16, `claude/ferry-stage1`; §6.6 says how it differs from §6 as
written); stage 2 revised and returned for approval** (2026-12-16). The
owner's decision of 2026-12-16 (plan §9, "The owner's decisions on the designs of 2026-12-16",
item 2) approved stage 1 (§6) as written, to proceed once the map-edge fix is validated, and asked
for stage 2 to come back covering boat location, capacity, competing users, return routes,
stranded travellers and save/load before crossings are implemented: §7 is that revision, and §12
holds the revised questions. The first version's status read: the owner approved a staged
household-ferry design on 2026-12-10 (plan §9, "The owner's decisions on the review of
2026-12-10", item 5): "actual boat capacity, location, access, boarding, crossing conditions and
interruption, with its saved state and routing changes specified before implementation approval.
Longer bridges stay later work. Nothing guarantees Stonefield reaches its ore." This note is that
design. **Nothing here is built.** The map-edge route fix that the same item approves is separate
code work (§4); this design starts from it and does not include it. Sources: `ore-across-water.md`
(option (b)); plan §8 35, sixth item; §8 37, "For the owner", *Ferrying*; ADR-0029 §5.

## 1. The measured problem

- **Stonefield's copper is across a river nobody crosses** (`ore-across-water.md` §1; plan §8
  35's sixth item; §9 "The m11 demo on generator 2"). On the m11 demo's world (seed 1, 2,048
  cells of 8 m) the body lies 499 m from the hearth, across the valley's trunk at cells (990,223)
  and (990,224): reach 292, 16.9 m³/s mean, 16.4 m wide. A river is waded only up to
  `ford_max_discharge_m3s` = 3 m³/s, and no crossing is sited over a river nobody wades, since
  crossings are sited by the wades people make and a log spans 2-8 m. With every river fordable
  the walk would be 14 minutes. Stonefield's rich bog-ore patches 554 m and 630 m off are across
  it too. Homelab run 47433218360 (eight years, `8fb1ae4b`): "still no copper ore dug anywhere".
- **The only way across today does not exist.** The fastest walk to the body (6.9 hours, 2,165
  cells) goes up the north bank to where the trunk enters the map at (2046,85), steps round it
  through the map's last column, and comes back down. Beyond the map the river goes on.
- **Closing that way cuts settlements apart** (§8 35's sixth item, scratch `claude/edge-river`,
  `daf817e1`, `2927e034`, `1197dadb`). The trunk enters too big to wade in 33 of river_valley's
  worlds 1-40 at 768 cells, so villages on opposite banks never meet on foot; in the m11 world
  Stonefield is cut off from the other five. Two paired dashboards read the cost:
  - **3c** (47511231147 against 47462630699; carrying the wage fix too, so not a clean pair):
    Rushmere and Otterfield 0 trades and 0 trips (were 1 and 7), 146 moves between settlements
    against 376, 10 people left the map, people at year 50 106 to 185.
  - **5d** (47511236237 against 47484855720): 89 moves between settlements against 626, born
    1,209 and died 853 against 1,310 and 985, the most growth 2.1 times the founders against 2.4,
    27 attempts to take against 300 (Crime and poverty went grey), Neighbours amber against green.
  - "Two samples agree: the fix is sound and its cost is the pairs it cuts off; it stays held on
    ferrying, the owner's." The owner has since approved the fix and the report of the loss, with
    "no impossible route kept to keep a trade alive" (item 5).
- **What the engine has decided and not built.** ADR-0029 §5: "A boat at a bank is the first way
  across a river too big to wade. Its owner carries their own household; carrying others for a
  fee waits for an agreement design." M8b closed with "ferrying, fishing and owed goods by boat
  (CO)" deferred (plan §7, M8b's close).

So the problem is not that Stonefield lacks its ore. It is that the engine has no way across big
water at all once the false way is gone, though people of the periods it models crossed such
rivers by boat. Whether anyone in a given world does so is for its lives to settle.

## 2. What the research says

From the index (`research/README.md`):

- **11-07 (bridges) §1.1:** at a place to cross, "generate competing proposals: a ford, stepping
  stones, ferry, seasonal bridge, permanent bridge, or detour", each weighed by construction,
  maintenance, "travel and waiting" and "expected disruption and losses". Different agents
  perceive different parts of that cost.
- **11-07 §1.5:** "boats are recoverable capital": a crossing assembled from boats removes them
  from fishing and transport.
- **11-07 §3.1:** foraging societies have "logs, stones, cordage, rafts, and temporary crossings".
- **11-07 §4.1, §4.2:** who supplies capital, who works and who maintains are separate
  (household or village, ruler, endowment, toll association, treasury). Traffic depends on tolls
  "because travelers can change routes, use a ferry, wait for low water, reduce trips, or abandon
  trade". Opening a crossing does not guarantee its upkeep.
- **11-07 §5.7:** "temporary ferry substitutions during repair"; completion and operation are
  different achievements.
- **11-07 opening table:** a crossing's structural capacity, usability, throughput and
  **availability** ("whether flooding, repair, ice, damage, or institutional failure closes the
  crossing") are kept separate.
- **11-07 §2.2:** the test body, a person with baggage at 1 kN (`civ-agents` `bridge.rs`,
  `WALKER_N`).
- **07-08 (transport) §1.1:** "passengers, provisions, fuel, and commercial cargo all consume
  payload"; give each asset a physical spec and work out what it carries for the journey.
- **07-08 §1.3:** waterways are "directed, seasonally changing edges"; "for paddled or powered
  vessels, current alters speed over the ground"; a river "may be navigable in one season and too
  shallow or dangerous in another".
- **07-08 §1.7:** "A useful road ending at an impassable river may accomplish little. A ferry or
  bridge can unlock the whole route." A bridge or ferry's state is "load/width limits, crossing
  time, queue, flood vulnerability"; its bottleneck "crossing capacity and continuity".
- **07-08 §5.1:** transport services, "ferry crossings" among them, "offer actual departure times
  and finite capacity. Their owners hire workers, buy supplies, maintain assets, and choose
  whether to operate."
- **07-08 §5.4:** W01 rafts (one-way delivery), W02 dugouts (the engine's), N01 local pilotage
  ("known channels, crossings").
- **01-08 (routing) §5:** routing state is location, mode and vehicle or access state. "A walking
  traveler can board a boat only at an appropriate location, with an available service or vessel
  ... Loading, unloading, waiting, fares, ownership, capacity, and the return journey belong in
  the trip model." Boats need "directed river costs, navigability, landing places, draft
  constraints, loading and boarding". Separate networks with explicit transfer links.
- **01-08 §4:** feasibility and quality are separate validities; "removed ferry services require
  hard invalidation"; cache "unreachable" cautiously and invalidate it on reconnection.
- **01-08 §8, "What to measure":** "a cancelled ferry" is one of the regression scenes; every
  exact query is compared with Dijkstra on the same snapshot; "no route exists" is kept apart
  from a search that gave up.
- **10-07 (streets and roads):** "Gates, bridges, ferries, steep approaches, and loading places
  should have their own queues".
- **03-08 and ADR-0043:** a body is found by walking within 50 m of it, and the ground looked
  over is the reachable ground of the right kind. A body across water nobody crosses is never
  found, which is right while nobody can cross.

What the index does **not** have, and this note does not go and find (AGENTS.md: plausible, not
proven; no research campaigns): figures on ferrying a dugout across a current (how far it drifts,
how fast a current a crew will face), on swamping, capsizing or drowning, on how ferry keepers
were paid in pre-coin societies, or on cable or rope ferries. Each place this design needs such a
figure it uses a rule the engine already has, or a design prior marked as one, or leaves the
thing out and says so (§10).

## 3. What the kernel has (read, not changed)

- **Walking** (`civ-world/src/nav.rs`): an 8 m grid, Tobler's speed, river cells closed except
  reaches whose mean and today's discharge are both at most `ford_max_discharge_m3s` (waded at
  `wading_factor` 0.25); flood depths over 0.5 m close a cell; an open crossing's deck opens its
  cells at its `deck_factor`. Routes are A* with landmarks; fields (`travel_field`) are bounded
  Dijkstra. Route caches are keyed to `travel_revision`.
- **Fields people plan from** (`civ-agents/src/population.rs`, `HomeField`): one walking field a
  settlement, from its hearth, shared by its households, with the water edges, springs and places
  of each kind in reach. Derived, never saved; rebuilt by day and route revision. A home a closed
  ford cuts off plans from its own field.
- **Wades and crossings** (`fords.rs`, `population/crossings.rs`, `civ-land/src/crossings.rs`):
  each walk that wades a river cell counts a wade for the walker's household, fading by
  `places.use_half_life_days` (180 days) and let go below 0.5. Crossing sites are river cells
  with land either side, weighed by the walking the household's (or a polity's households')
  recorded wades would save. A crossing record is banks, cells, span, members, owner, state.
- **The river for boats** (`civ-land/src/boating.rs`): a reach floats a hull where Manning's
  stage at today's discharge exceeds its draft; downstream at paddle speed plus the mean
  velocity, upstream at paddle speed less `slack_share` of it (the dugout's 0.4), closed upstream
  where that is not positive. `RiverGraph` gives `boarding` (river cells beside a bank cell),
  `floats`, `nearest_bank` and directed routes, checked against a Bellman-Ford oracle.
- **Boats** (`civ-land/src/boats.rs`): a record of a vehicle, an owner household, the bank cell
  `at` where it is drawn up, its making and wear. Passed on when its household is no more.
- **The dugout** (`content/core/vehicle/dugout.toml`): 400 kg payload, 0.3 m draft, 1.2 m/s, 0.7 m
  beam, 200 hours by `wood_shaping` with an axe from a 1,300 kg trunk, crew 3, 12 years,
  `handling_kg_min` 10, `slack_share` 0.4. All design priors inside 07-08 §2.1's ranges.
- **Using a boat today** (`population/market.rs`, `population/boating.rs`): only an errand to
  resell, priced hours against hours: walk to the boat, the water both ways, the walks at either
  end as straight lines at pace, handling each kilogram. Steps `Paddle` and `Handle`; `Trip.afloat`.
  A household begins a dugout at a bank within a 30-minute walk where the hours a year it would
  save on such errands, over its life, exceed the work.
- **A precedent for a service crossed into a walk** (ADR-0034 §5, §7): a train ride is composed
  from walking fields to and from stations; "rail is never in the walking search, and its
  revisions are kept apart from walking's"; a household-resolved day takes a ride as a block.
- **Saves:** `SAVE_SCHEMA_VERSION` 221; `StepKind` Walk 0 to Ride 7 with a `cell` field; wades
  in `CrossingsSave.wades` (id 2); boats in `BoatsSave`. Wire 1.122.

## 4. Stage 0, which this design depends on: the map-edge fix and the loss reported

Not part of this design: it is the code work item 5 also approves (scratch `claude/edge-river`,
plan §9's resume list, item 4). This design depends on it in four ways:

1. **What a crossing is weighed against.** With the false way round, every far-bank place has a
   walk (6.9 hours for Stonefield's body), so a boat would be weighed against a walk that does
   not exist, and a want of crossing (stage 1) would never be "no walk". Every stage here is
   built and measured only on a head that carries the fix.
2. **Attribution.** The owner's priority is attributable changes. The fix's own dashboard pair
   (3c and 5d, read above) is the baseline the ferry's stages are read against, never the head
   with the way round. Stage 1 cannot start until the fix is on verification with its pair read.
3. **The report of the loss** that item 5 asks for (which settlement pairs no walk joins, which
   known places lie across water) comes with the fix. Stage 1 adds to it the households' own
   wants, at particular banks, and does not repeat it.
4. **Routing's invariants.** The fix changes the walking grid only. This design keeps the grid,
   its landmarks and its route caches exactly as the fix leaves them (§7.2), so the fix's scenes
   stay true under every stage.

## 5. Principles every stage keeps

- **Vocabulary, never plot.** Each stage adds a thing people may do (want to cross, cross in
  their own boat, carry loads across, keep a ferry for others) and the costs of doing it. None
  adds a reason to do it beyond what a household already weighs in its own hours.
- **Nothing guarantees Stonefield reaches its ore.** No scene, gate or tuning names Stonefield
  or the m11 world. Whether Stonefield comes to dig its copper is reported in the m11 demo's
  record after each stage, never graded. If its people lack the technique, the axe, the timber,
  the hours, or the wish, it does not happen, and that is a result. No value is fitted so that
  it does; no `NUDGE:` is authored.
- **No impossible way is kept** (item 5). Where a crossing is closed, nobody crosses there.
- **A world with no boat by a river too big to wade lives as before**, section by section, at
  every stage but stage 1's new record.
- **Availability is its own thing** (11-07): a crossing that exists may be closed today by
  water, by where the boat is, or by who is there.
- **Each stage comes back measured** before the next is built, and each later stage's exact
  design comes back for approval (stage 4 with an ADR).

How the owner's six named properties are met:

| Property | Where |
|---|---|
| Boat capacity | Stage 2: the holder and their loads by mass within payload, round trips for more (§7.4); stage 3: parties split across trips (§7.4.3); stage 4: passengers and a queue |
| Location | Stage 2: drawn up free, held, afloat or gone, every state from saved state; known to its own household (§7.3) |
| Access | Stage 2 and 3: the owner household's members only (ADR-0029 §5), one holder at a time (§7.5); stage 4: others, on the keeper's terms |
| Boarding | Stage 2: at the boat's bank cell, into a river cell beside it, a boarding time; stage 4: a landing as a facility |
| Crossing conditions | Stage 2: the hull floats and can be brought back up along the banks; neither bank flooded; light (§7.1); both ways at choosing (§7.6.1) |
| Interruption | Stage 2: closed by water, flood or night, the boat gone; a person across lives where they stand, told (§7.6, §7.7); stage 4: the keeper absent |

The owner's decision of 2026-12-16 added competing users, return routes, stranded travellers and
save/load; they are §7.5 to §7.8.

## 6. Stage 1: crossings wanted, recorded and reported

**The smallest useful stage.** It changes nobody's behaviour. It records, by household and bank,
the trips and places people would take across water no walk crosses, and reports them. It is
what any later crossing needs to be sited and weighed by (`ore-across-water.md` §3 (b): "counted
from the walks people *want* across ... rather than the wades they made, which a river nobody
wades never has"), and it is the household-level half of the connectivity report item 5 asks for.

**Rejected for stage 1: crossings as believed by agents** (a household knowing only the fords
it has walked). Today every walker knows every ford; making that a belief would change every
walk in every world, and nothing measured asks for it. Belief enters at stage 4, where a ferry
kept by others is known as markets and places are known.

### 6.1 What counts as a want

A **want** is an option a household would weigh today, dropped because no walk reaches it, where
the straight line from the household's field to it is cut by a river too big to wade. It is
recorded against the **near bank**: the water edge in the household's walking field (the
`HomeField`'s `water` and `banks`, extended to every edge cell beside an unwadeable river cell)
nearest the option's cell by straight line, ties to the lower cell. An option whose nearest such
edge is more than 500 m (`sight_m`) from the straight line to it is not a crossing want (a lake,
a cliff, or ground beyond the field's time).

Counted, each where the decision already drops the option for want of a route:

1. **Errands to a known seller** (ADR-0019 §2, §6): the errand's priced net, in the household's
   hours, as `market.rs` prices it, had the far walk been a straight line at pace.
2. **Visits and gatherings** at a known settlement or kin's home: counted, no hours.
3. **Moves** a giving-up plan would weigh to a known destination: counted, no hours.
4. **Hired work** offered at a known place: the offer's net hours as the seeker weighs it.
5. **Ground across water for a dug material the household is short of** (ADR-0043 §2): blocks
   of the right kind, not yet looked over, within the prospecting walk's straight-line reach and
   not in the field: their hope, as the walk's hope is reckoned (proportional to fresh ground),
   times a load's worth in the household's hours. This is the one that bears on Stonefield's
   copper; it is open question 2.

Each want adds 1 to the household's fading count at its near bank and its hours to a fading sum,
by the same half-life as wades (`places.use_half_life_days`, 180 days), let go below 0.5 wants,
and forgotten with the household (as `Fords::forget`).

### 6.2 What changes

- **Content:** none.
- **Kernel:**
  - `civ-agents`: a `Wants` record beside `Fords` (`wanted(household, bank, day, hours, half)`,
    `held`, `forget`), and the five hooks of §6.1 where options are dropped. The far-side check
    reads the walking field the decision already has; no new route search.
  - `civ-host`: the dashboard's **Cut off by water** row, reported and not graded (the owner's
    decision 6 keeps new acceptance rules apart): households and settlements holding wants, the
    wants and hours held, the busiest near banks, beside the fix's own settlement pairs.
  - `m11_world`'s record: each settlement's wants by bank and kind.
- **Routing:** unchanged.
- **Saves (explicit):** `CrossingsSave` appends `wanted: [WantSave] (id: 5)`, with
  `struct WantSave { household: ulong; day: long; bank: uint; wants: float; hours: float; }`, in
  household and bank order. **`SAVE_SCHEMA_VERSION` → the next free version** (225 as numbers
  are claimed on 2026-12-16: 222 the price at purchase, 223 and 224 partial sowing and the
  crowding calculation). The meaning of no existing
  section changes, so there is **no migration**: an older save loads with no wants. The bump is
  asked for anyway so that an older build refuses a newer save instead of loading it and
  silently dropping the wants, which would make it live on differently (ADR-0002 §5: refusal,
  never repair). Refused: a want with a bank that is not land, non-finite or negative counts or
  hours, or entries out of order.
- **Wire:** none required. Optionally, the settlement panel's words, of the form "people of
  <settlement> would cross the river at <bank>: <n> times this half-year, for about <h> hours'
  work" (a form, not a measured figure).
- **ADR:** none (records and reports only).

### 6.3 Acceptance scenes

Each fails with recording off and passes with it on.

1. **A seller across.** In a two-bank test world (a river above the ford limit, entering from
   beyond the map, so no way round once stage 0 is in), a household told of a seller on the far
   bank prices the errand, finds no walk, and holds one want at the near bank nearest the seller,
   with the errand's hours. Every other section's bytes equal those of the same world lived with
   recording off.
2. **A ford.** The same world with the river at 2 m³/s: the errand walks; no want.
3. **A lake.** The seller beyond a lake: no want (no unwadeable river edge near the line).
4. **Fading and forgetting.** Wants fade at the half-life and are let go below 0.5; a household
   that is no more has none.
5. **Ground across.** A household short of a dug material, its reachable ground all looked over,
   with unlooked ground of the right kind across the river, holds a want with the hope's hours.
   With that ground looked over (or none of the right kind there), none.
6. **Saves.** Saved mid-fade, loaded, lived on: every section's digest matches the world lived
   straight through; save → load → save exact. An older save loads with none. A save with a want
   on a water cell is refused.

### 6.4 Measurements

On the fixed head, alone, against the fix's own pair:

- the m11 world: each settlement's wants by kind and bank (expected: Stonefield's prospecting
  ground across reach 292, if question 2 is taken; reported, not asserted);
- river_valley worlds 1-40 at 768 cells: households and settlements holding wants, by kind;
- a dashboard alone: every row as the fix's pair left it (the record changes nothing), and the
  new row;
- a node3 bench: the cost of the hooks (expected nil; they read fields already built).

### 6.5 Risks

- **Counting what nobody would do.** A want is an option already weighed and dropped, so it is
  only as wide as the decisions that weigh far options. Kind 5 is the widest and is the owner's
  choice (question 2).
- **Attributing a want to the wrong bank** where two rivers lie between: the near bank is the
  first unwadeable edge on the line; a second river beyond is not seen until the first is
  crossed. Declared.

### 6.6 As built (2026-12-16)

Built on `claude/ferry-stage1` (plan §9, "Ferry stage 1: crossings wanted, recorded"), with these
differences from §6.1 and §6.2, each a reading the design left open or a correction found while
building:

- **Counted once a day.** A want is counted at most once a day for each household, near bank and
  kind, with the hours of the first such option that day: decisions weigh an option many times a
  day in Detailed mode and once in a kept household view, and the record should count days
  wanted, not how often a mode asks.
- **The kind is saved.** `WantSave` carries `kind` (0 errand, 1 visit, 2 move, 3 hired work, 4
  ground), so §6.2's record "by bank and kind" can be read back; entries are by household, bank
  and kind.
- **Saves 225**, with 223 and 224 refused as claimed by work this build does not have. A save of
  222 or before is read explicitly with nothing wanted (the same as "no migration": nothing is
  guessed).
- **The near bank** is sought within 500 m (`sight_m`) of the cell where the straight line from
  the field's origin first meets a river nobody can wade (a diagonal step tests both corner
  cells), not among every edge in the field: the land cell the field reaches beside such a river
  nearest the option, ties to the lower cell. A line that meets a lake, the sea, a flood or the
  map's closed edge first is no crossing want (§6.3's lake), as is one whose river has no reached
  bank there.
- **Errands:** a purchase for itself is wanted when the best deal over every reported seller,
  with a straight line's walk at an easy pace for the doors no walk reaches (within the fetch's
  walk), is at such a door; its hours are the deal's own `saving_h` (the hours it saves, the walk
  included). An errand to sell at home was planned at the review without asking whether a walk
  reaches the seller (it was dropped later, at the decision), so it was counted at the review,
  worth what the trip keeps less the walk there and back at its margin. **Fixed 2026-12-17**
  (plan §9, "An errand to sell is planned only to a door a walk reaches"; the as-built entry's
  finding 4): the review now tests the best errand on foot by the route test giving up screens
  its plans by (`Population::route_today`) and plans the best a walk reaches; each better one
  left out is counted, and one with no route is wanted here, at the review, with the same
  hours.
- **Moves** are counted where the plan's route search finds none (`ScreenFail::Route`), exits
  included, from the hearth's field as the walking stands, walked out afresh (and never kept)
  when no current one is kept, so a world lived through and one loaded count alike.
- **Hired work:** only contacts' offers can be unreached (the seen ground holds only employers a
  walk reaches, by construction), within the work's walk; worth what the pay brings less the
  walk there and back.
- **Ground:** a known body of a good the household is short of, where no walk reaches it, is
  counted too, worth a session's hours; and the prospecting draws of the right kind not looked
  over that no walk reaches, by near bank, each worth its share of the day's draws of the kind
  times a session's hours. "A load's worth in the household's hours" has no price for an ore
  nobody holds, so the session's hours stand for it.
- **Wire:** none. The dashboard's Cut off by water row and `m11_world`'s record are built;
  `bench_village` prints the wants by kind.

## 7. Stage 2: ferrying one's own across

**Revised 2026-12-16 after the owner's decision** (plan §9, "The owner's decisions on the designs
of 2026-12-16", item 2): "proceed with ferry-demand recording (`docs/briefs/ferry.md` stage 1)
after the map-edge fix is validated; before implementing crossings, return the revised design
covering boat location, capacity, competing users, return routes, stranded travellers and
save/load." Stage 1 (§6) stands as approved. This section replaces the first version of stage 2;
§7.3 to §7.8 answer the six points in the owner's order, each with its acceptance scenes in
§7.11. **Nothing here is built.**

ADR-0029 §5's decided, deferred part: a household's own made boat, drawn up at a bank, carries
its own members across and back. Nobody else's.

**What changed from the first version.**

- **A hold** (§7.3, §7.5): the boat is spoken for by the member who chooses a trip in it, from
  that choice until it is drawn up where the plan returns it, and saved. The first version let
  the first to reach it take it, with nothing saying it was in use.
- **Loads within payload** (§7.4), by the people aboard and what they carry, not one adult and a
  hand load; loads beyond in several round trips. Parties (several members in one boat, split
  across trips) are designed in §7.4.3 and built in stage 3.
- **The return is part of the choice** (§7.6), and a holder across reaches home through the
  boat in every option that walks home first.
- **Stranded people live where they stand** (§7.7): sleep, water, food, asking, how long, and
  how it is told. The first version had them wait and decide again, which today means a
  ten-minute wait loop (below).
- **Crossing by daylight only** (§7.1), so night is one cause of a stay across.
- **Saves made explicit, with an older-save migration and continuity scenes** (§7.8).

**Found while revising (read, not run).** Four things in today's code bear on this design; none
is changed here.

1. **Two members can set off in one boat.** `start_paddle` (`population/boating.rs`) and the
   errand's check before setting off (`population/market.rs`, "only while the boat is still drawn
   up where it was planned from") look only at `Boat.at`, which moves only when the paddler lands
   (`paddled`). While one member is afloat the boat still reads as drawn up where they left, so a
   second member of the household can plan and start a paddle in it. The first to land moves it;
   the second's landing moves nothing, and their paddle back finds no boat and walks home. The
   hold (§7.5) closes this for every use of a boat; question 11 asks whether to close it first,
   on its own.
2. **A paddle finds its boat by owner and bank alone** (`b.owner == household && b.at == from`),
   so with two made boats at one bank the step does not say which. The hold names the boat.
3. **A walker cut off from home lives in a ten-minute loop.** Sleep and meals begin with
   `Step::Walk` home (`walk_home_first`, `decide.rs`). Where no walk reaches home (a ford closed
   at midnight with the walker across), the walk fails, they wait `WAIT_AFTER_FAILURE_MIN` (10)
   and decide again, and the next sleep or meal begins with the same walk. Whether such a walker
   ever sleeps or eats is not tested. §7.7's rules would serve them too; question 7 asks when.
4. **A demotion places everyone at home** (`park`, ADR-0032 §3), wherever they stand. A person
   across water at a midnight switch would be set down at home without crossing. §7.7.6 holds
   such a settlement Detailed.

### 7.1 The crossing

- **The place.** A boat at bank cell `A` crosses to the **far bank** `B`: the land cell reached
  from `A` by the shortest straight run of river cells in one of the eight directions, ties to
  the lower cell, as a crossing's `cells` run from `banks[0]` (`civ-land/src/crossings.rs`).
  `A` and `B` must board into the same reach. The channel's width is the reach's `width_m`
  (16.4 m on reach 292), not the cells' count. The pair is a function of the map: derived, never
  saved.
- **Open** (availability, 11-07; 07-08 §1.3), all four:
  1. the hull floats at `A` and at `B` (`RiverGraph::floats`: stage above draft at today's
     discharge);
  2. the boat can be brought back up along the banks: `going(...).up_m_s` is `Some` (paddle speed
     exceeds `slack_share` × mean velocity; for the dugout, a mean under 3 m/s). The rule boats
     already go by (ADR-0029 §5 as amended); **no new current limit** (question 12);
  3. neither `A` nor `B` is under flood depth over 0.5 m (the walking grid's own rule);
  4. **it is light** (new, question 5): no crossing is begun between dusk and dawn, either way.
     Walks home may be made in the dark today; water is not, because the one safety margin this
     design has is to keep crossings off the worst water (§7.13), and dark water is that. The
     calendar's sunrise and sunset already set `daylight_left_min` for errands.
  Conditions 1 to 3 hold for a day (discharge and flood depth are a day's figures); condition 4
  changes within it.
- **Time** (seconds): `board_s + W/p + d/u`, where `W` is the channel width, `p` the paddle
  speed, `d = v·W/p` the drift downstream while crossing at mean velocity `v`, and `u` the
  upstream speed along the banks (`up_m_s`). The crosser lands where the current takes them and
  paddles the slack water back up to `B`, so the place stays a fixed pair. `board_s` covers
  boarding, pushing off, landing and drawing up (content, `board_min`). *Illustrative only:* at
  1.7 m/s on a 16.4 m channel (not measured on reach 292), 14 s across, 23 m of drift, 45 s back
  up: about a minute besides boarding. Handling a load aboard and ashore is `handling_kg_min`'s,
  as for errands by boat.

### 7.2 Routing (explicit)

As rail (ADR-0034 §5): **the crossing is never in the walking search.** Unchanged from the first
version except the last two items.

- The walking grid, its landmarks, A*, `travel_revision` and every route cache stay as stage 0
  leaves them. No ferry edge is laid on the grid and no deck is opened.
- **A household's field with its boat** (derived, never saved): for a household with a made,
  free boat at `A` inside its settlement's walking field and the crossing open, a second field is
  walked out from `B` (`travel_field`, bounded as the home field is) and offset by the walk from
  the hearth to `A` plus the crossing's time. Where a cell is in both, the lower time is taken.
  Keyed to the day, the route revision and the boats' revision; the hold (§7.5) and daylight are
  applied when it is read, not in its key, so a hold taken or released does not rebuild it.
  Households without such a boat read the shared field alone, as now.
- **A trip across** is planned as legs at departure: `Walk` to `A`, `Cross` to `B`, `Walk` to the
  place, the work, `Walk` to `B`, `Cross` to `A`, `Walk` home, with `Handle` steps where a load
  goes aboard or ashore. The composed time to every far-bank cell equals Dijkstra's on the
  walking graph with one edge `A`↔`B` at the crossing's seconds (01-08's oracle; scene O1).
- **Invalidation** (01-08 §4): a crossing found closed, or the boat not where the plan has it, is
  a hard failure on arrival: the person decides again where they stand (§7.6, §7.7). "No walk"
  stays apart from "the search gave up".
- **The bound:** fields and legs are composed, so no heuristic sees a ferry; ADR-0029 §7's
  admissible bound is untouched.
- **A person across** (new): someone standing on the far side of unwadeable water from their
  home plans from a bounded walking field from the cell they stand on (`travel_field`, keyed to
  the cell, the day and the route revision; derived, never saved, and brought up to date at every
  read, §7.8). Home-side places are reached only through the crossing, when it is open, light,
  and their boat is at their bank (§7.6).
- **The way home first** (new): `walk_home_first` (the first leg of sleep, meals and every option
  that starts at home) becomes, for a person across holding the boat at their bank with the
  crossing open: `Walk` to `B`, `Cross` to `A`, `Walk` home. Where none is open it is not offered,
  and §7.7's options stand in its place. This is what keeps a person across out of the ten-minute
  loop (found item 3).

### 7.3 Point 1: boat location

**Where every boat is at every moment.** A boat is always in exactly one of four states, each a
function of saved state (§7.8):

| State | `Boat.at` | Hold (§7.5) | Where it is drawn |
|---|---|---|---|
| **Drawn up, free** | the bank it lies at | none | at `at` |
| **Drawn up, held** | the bank it lies at | `holder`, `back` | at `at`; the holder walking to it, working across, or stranded |
| **Afloat** | the bank pushed off from | `holder`, `back` | along the holder's trip (`Trip.points`, `minutes`): the holder's step is `Cross` (or an errand's `Paddle`) with `Trip.afloat` |
| **Gone** | (not in the list) | (none) | worn out, as `Boats::age` takes it now |

- `Boat.at` changes only when the holder lands (`paddled`, and the new `crossed`), as now. Its
  place afloat is never stored twice: it is read from the holder's trip, and `out_with` in the
  observer's vehicle line is the hold's holder instead of today's search for someone paddling
  from that cell.
- A crossing takes a minute or two. The holder's own events end it: if the holder dies, is
  parked, or leaves the household while afloat, the crossing is completed first (they and the
  boat are set down at its far bank as its step's end would set them), then the death, parking or
  leaving applies to someone ashore. A boat is never left in mid-stream.
- **Moored on the far bank.** A boat is drawn up across only while it is held (its holder across)
  or after it has been freed there (§7.6.3, §7.6.5). A free boat that no walk from home reaches is
  in no field: nobody plans with it, and it is fetched only by the existing *Fetch* option, when a
  walk reaches it and the water brings it home (`way_home`).
- Floods do not carry boats away (no figure; §10). A flooded bank closes the place (§7.1) and
  leaves the boat where it lies.

**How households know where their boat is: beliefs and truth.** A household knows **its own**
boat's bank and hold, as it knows its stores: every member's decision reads the household's
stores wherever the member stands, and a boat moves only by its own members' plans, which are the
household's. Nothing else moves a boat in stage 2: it ages at midnight, passes on with a
household that is no more, goes with a household that moves (now only when free, §7.5), and is
fetched by its own people. So the household's knowledge of its boat is its own doing, and reading
the record is not a hidden truth. What it does **not** know: another household's boat (in nobody
else's field in stage 2; stage 4 makes a ferry known by word); tomorrow's water; and whether a
member across has found the crossing closed (it learns nothing it would act on: the boat is not on
its side either way). The alternative, each member knowing only what they saw or were told at home,
saved per member, is question 2; it changes nothing a member can do in stage 2 but the walk to a
boat that is not there.

**When it is not where expected.** A plan is made with the boat drawn up at `A` and held by the
planner, so within the household nobody else moves it (§7.5). It can still fail to be there on
arrival only if it was worn out or passed on at a midnight between choosing and arriving. Then the
`Cross` step is a hard failure: the person decides again where they stand. On the home side that
is an ordinary decision; across, §7.7. Nothing is created, no step across is started, and the
failure is counted (§7.12).

### 7.4 Point 2: capacity

#### 7.4.1 What one crossing carries

Each crossing checks, at choosing and again at pushing off:

    Σ over those aboard (mass_kg(person) + what they carry) + consigned loads aboard ≤ payload_kg

- `mass_kg` is the kernel's body mass by sex and age (`needs::mass_kg`), so an adult of 65 kg and
  a child of 20 kg count as they are. What each carries is their hand load (`carrying.kg`, water
  by its weight). Loads beyond a hand load go aboard as a consignment (ADR-0029 §3), as errands by
  boat already carry them, handled at `handling_kg_min`.
- 11-07 §2.2's person with baggage (1 kN, `WALKER_N`) stays the bridges' test body; the boat
  uses the people actually aboard, since the boat's content gives a payload in kilograms
  (07-08 §1.1: "passengers, provisions, fuel, and commercial cargo all consume payload").
- **The paddler is aboard every crossing** and is the holder. A holder is a member of an age and
  state to take the work that wants the trip (the option's own `min_age_years`, not ill or hurt
  as decisions already exclude). A child never holds a boat.
- For the dugout (400 kg), one adult of 65 kg can take some 330 kg besides. A test hull with a
  payload under its holder's mass offers no crossing (scene C2).

#### 7.4.2 Several trips for one person's load (stage 2)

- **Out:** the holder and whatever of the trip's goods fits in one crossing.
- **Back with more than fits** (dug ore, a harvest across, timber): the plan lays round trips at
  departure: across with the first load, unload (`Handle`), back empty, load the next, across,
  and so on. The trip's time is the sum of its legs, and the option is weighed on it in the
  household's hours as every trip is. The last crossing ends at `A`, so the boat ends where it
  began.
- **Each load across is a consignment** that stays where it was set down (ADR-0029 §3: nothing
  vanishes or is delivered unseen). A load left on the far bank because the crossing closed
  between round trips stays there, owned and spoiling by its own clock, until fetched.
- **The size of one trip** is the work's own (a session's dig or gathering); stage 2 adds no
  separate hauling trip. A plan whose round trips would end past dusk carries fewer loads, or is
  not offered (§7.6.1).

#### 7.4.3 A party split across trips (designed now, built in stage 3; question 4)

The engine has no joint plan: each person decides alone, and nothing today has two people travel
together. A party needs one, so it is stage 3's. Its design, so that stage 2's state is ready for
it:

- **Joining.** The holder's plan posts, in the hold, its push-off minute from `A` and from `B`. A
  member whose own chosen option lies across the same crossing may **join** it, if they can be at
  `A` by the first and at `B` by the second, and the party fits (§7.4.1) on each crossing or on
  the trips the holder's plan adds for them. Joining adds them to the hold's passengers. A
  passenger's crossing is a step that ends when the boat they are in lands (an appended
  `StepKind`), not a paddle.
- **Split.** Where a party exceeds the payload, the holder carries the first group, returns empty
  and carries the next, each crossing a step of the holder's. Who goes first is by arrival at the
  bank, ties by person id (ADR-0029 §4's rule at a bottleneck). Those waiting stand at the bank
  (`Step::Wait`, re-timed when the boat is late, as a trip is at a bottleneck); those across wait
  for the rest before going on, or go on, as their own plan says.
- **Late at the far bank.** The holder waits for a passenger up to `LONG_WAIT_MIN` (a quarter
  hour, ADR-0029 §4) past the posted minute, then leaves (the boat must come back by daylight).
  A passenger left across is stranded (§7.7) and told so.
- **Closed between trips.** Those across are stranded; those on the near bank go home.
- **Moving house across** (a giving-up plan's destination across water): a party of everyone,
  with the household's goods as consignments, in as many trips as payload sets.
- **Saved** (stage 3): the hold appends its passengers and its two push-off minutes; `StepKind`
  appends the passenger's step. Nothing of stage 2's changes meaning.

### 7.5 Point 3: competing users

**Who gets the boat.** The first member to **choose** an option that uses the boat holds it
(question 1). Options are chosen one person at a time as the scheduler brings each to a decision;
two choosing at the same minute are taken in person-id order, the lower first. The tie rule is
written down because a loaded world rebuilds its scheduled step events from the saved step ends,
so the order of ties must be a function of saved state, not of the order events were queued in a
world lived straight through (§7.8; scene K5).

**The hold** is taken at choosing, not at arrival, and covers **every use of the boat**: a
crossing, an errand by boat (`Paddle`), fetching it home, a move whole, taking it up as nobody's.
It names the holder and `back`, the bank the holder's plan leaves the boat at (for a crossing or
an errand, the bank it set off from; for a fetch, the bank nearest home). It is released when the
holder draws the boat up at `back`, or, the boat where it lies, when the holder dies, leaves the
household or is parked (§7.3), or when the holder walks home without it (§7.6.3). Every hold and
release bumps `Boats::revision`.

**What the others see.** While a boat is held, other members' options that would use it are
excluded with a reason the inspector shows ("the household's boat is out with <name>"), as an
option is excluded today for want of daylight. Nobody plans with a held boat, so nobody walks to
a boat that is spoken for, and two members never set off in one boat (found item 1, scene K3).

**How waiting is decided.** Nobody stands waiting for a held boat in stage 2. The option comes
back at the member's next decision after the boat is drawn up free; until then they do other
things. Two reasons: a holder's return is a plan, not a promise (they may be stranded), so a member
waiting at the bank could wait for days; and a queue for one's own household's boat would add a
saved list to buy a few minutes. The hours lost are counted (§7.12), and an option dropped for a
held boat may be counted as a want (question 10), so a household that often finds its boat out
weighs a second one in its own hours (§7.9).

**No hidden truth.** A decision reads its household's own boat and hold (§7.3), today's water and
flood (as every walker reads fords today: stage 1 rejected crossings as believed), the light, and
where the person stands. It reads no other household's boat, no future water, no other member's
future choice and no global assignment: nobody is given the boat because they would value it most.

**Others (stages 3 and 4).** Members joining a holder are passengers on the holder's hold
(§7.4.3); they never hold it. In stage 4 a ferry's boat is held by its keeper on the keeper's
terms; riders queue at a landing as at any bottleneck, first by arrival (ADR-0029 §4; 10-07), and
know of the ferry only as places are known (ADR-0020 §2).

### 7.6 Point 4: return routes

#### 7.6.1 The planned return is part of choosing to cross

An option across is offered only if, at choosing:

1. the boat is drawn up free at `A` in the household's field (or is held by the chooser there);
2. the crossing is open (§7.1, conditions 1 to 3) **both ways today**, since a flooded `B` closes
   the return as surely as the way out;
3. the whole plan, the crossing back included, ends before dusk (as errands are checked against
   `daylight_left_min` now);
4. what the holder will bring back fits, on as many round trips as the plan lays (§7.4.2).

The option is weighed on its whole trip, both crossings and every round trip, in the household's
hours. Its last leg is `Cross` to `A`, so a trip chosen leaves the boat where it found it.

#### 7.6.2 The boat on the far bank

The boat is on the far bank only while its holder is over there with it (§7.3). For them, the way
home is always through it while it is open (§7.2, "the way home first"), whatever they do in the
meantime: if they fall ill, tire, or decide on something else across, the walk home that sleep or
a meal begins with goes by the boat. Members at home plan without it until it is drawn up at
`back`.

#### 7.6.3 Closed at the return

Water is a day's figure, so the plan's own day keeps its crossings open. A crossing can close on a
holder across only when they are still across at a midnight (delayed, ill, or by choice) and the
water rose, a bank flooded, or dusk fell. Then:

- **A walk round exists** (a ford opens, a log crossing has been built, or stage 0's map gives a
  way): they walk home. The boat cannot come with them, so it stays drawn up at `B`, the hold is
  released, and it is a boat standing away, fetched by the existing *Fetch* when a walk reaches it
  and water brings it home. Low water can do this: a hull aground at a discharge low enough for
  the river to be waded. Where the crossing is open they take the boat, even if a walk round is
  faster, because the hold binds them to bring it back.
- **No walk round:** they are stranded (§7.7).

#### 7.6.4 Someone else took it over

Within the household nobody can: the hold is the holder's until released (§7.5). No other
household uses another's boat in stage 2 (ADR-0029 §5), and nothing takes boats (the *Take*
behaviour does not reach vehicles). A household that moves whole while a member is across does
not set off until they are back: a held boat stays in the household's name, and a move whole may
not leave a member across water. In stage 4 a keeper's boat on the wrong bank is a rider's wait
(§9).

#### 7.6.5 The boat gone while across

Worn out at a midnight while its holder is across, or passed on: the hold ends with it. The holder
is stranded with no boat, and stays until a walk opens (§7.7). Nothing brings them home.

### 7.7 Point 5: stranded travellers

#### 7.7.1 Who is stranded

A person is **across** when they stand where their home is not in their own walking field (§7.2,
"a person across") and is not reached through a crossing they can make now. They are **stranded**
from the first time a decision finds them so, with its cause: the water (closed by low or fast
water), a flooded bank, night, the boat gone, or (stage 3) left by the holder. In stage 2 these
rules serve only people across with, or left across by, their household's boat (question 7), so a
world with no boat lives as before.

#### 7.7.2 What they do

They decide as everyone does, among the options they have where they stand. None is a new kind
of behaviour: each is an existing option, done where they stand instead of at home:

- **Cross home** when the crossing opens and it is light (they hold the boat at their bank), or
  **walk round** when a walk opens. Either ends the stranding.
- **Sleep** where they stand, or at a settlement's hearth in their field (presence, never
  residence, as a visit is, ADR-0018 §2; as a flooded household sleeps at its own hearth now).
  In the open costs what sleeping in the open costs now: nothing is added (no exposure model).
- **Drink** at the water they stand beside: the fetch of water from their field's nearest edge,
  drunk where they are, not carried home.
- **Eat** what they carry, of what needs no fire; with none, **gather** in their field food that
  needs no fire and eat it there (the cooking rule the household already keeps: no hearth, no
  cooked dish). Hunger and its harm follow the needs as they do anywhere.
- **Ask:** short of food, ask a household whose home is in their field and whom their household
  knows (kin, or one of a settlement it knows), on the terms *Ask* has now within a settlement
  (question 6). The giver decides by its own rule. Built 2026-12-23: "Asking across the
  water", below, and plan §9, "Ferry stage 2: asking across the water".
- **Work across:** options in their field that need nothing from home (the dig, a gathering) stay
  open; what they win is held with them as a consignment until they cross.
- **Never into the river**: no option leads into unwadeable water; nobody swims (§10).

**Asking across the water** (2026-12-23; the owner chose to build it now, told that no boat
appears in any of the five 50-year dashboard worlds). *Ask* as it stands seeks a giver in the
household's own settlement from its home field, sizes the request by the household's days of food
and brings the gift home, so a stranded person asks in a way of their own, under the same
activity (`core:activity/ask_for_food`):

- **Who:** only someone the stranded rules serve (`Facts::stranded`), hungry, with nothing in hand
  they can eat as it is. Anything else in hand (ore, say) does not stop them: the meal is eaten,
  not carried.
- **Whom:** a household whose home their own field across reaches (that field's reach is the
  limit, not the 20 minutes *Ask* walks within a settlement) and that their household knows: close
  kin's, one of a settlement among its known places, or one of their own settlement. What a
  household could spare is not known from outside, so it is not read: they go to the least far, a
  walk weighed against regard as at home (`ask_known_min`). Common stores and factions' stores
  are not households and are not asked.
- **How much:** one meal of their own: their deficit and the hours a meal keeps them full, the
  amount a meal at home or from the hand takes. It is weighed by hunger alone, against a day of
  one person's food, and against the walk there and back.
- **What is given:** the giver decides at its door by the rule it has: nothing to someone one of
  its members believes took from it or from those it regards; otherwise up to what it can spare
  beyond its own reserve (`spare_food_of`, its wait to its harvest included), never seed. Only
  food that needs no fire: no rule has anyone eat at another household's hearth, so its fire
  cooks nothing for them.
- **Where it goes:** eaten at the giver's door, within the ask (its minutes and a meal's). The
  giver's books say given; the asker's household's say received and eaten in the same moment, so
  the two close, and its stores at home are never touched. No walk home is planned. Food the
  giver's household made carries what its maker shed to this guest, as it would given away
  (ADR-0045).
- **After:** the tie of a gift received and one given, and its hours of help, as an ask at home
  writes; a refusal for a taking is counted as one is. *Ask* writes no chronicle entry, so
  neither does this.
- **Refused or not, a household asked is not asked again for a day**, read from the person's own
  decision receipts, which are saved already: no new state. *Ask* itself keeps no memory of a
  refusal. The day is a design prior: the span food is reckoned by; a meal asked for makes up
  the whole deficit, so one a day from one household can keep a person alive.
- **Not here:** joining the household, being fed for longer, carrying food back.

#### 7.7.3 How long

No timer, no end authored. They stay while no way home is open and live on, or die there if it
never opens (in a test world whose river never falls). Joining a household across is a change
of residence (ADR-0018) and is not designed; question 6 asks only for asking. The water usually
falls within days (the discharge is a daily series), so most strandings are short; the counters
show how long they are (§7.12).

#### 7.7.4 Food and sleep

As §7.7.2: sleep by the existing two-process model wherever they lie down; food from what they
carry, what they gather that needs no fire, and what they are given. Their household at home eats
from its stores without them; nothing they carry goes into its stores until they are home.

#### 7.7.5 How it is told to the observer

- **The person inspector** (words): "across the river at <place> since <day>, <cause>", the cause
  as found first, then what they are doing.
- **The vehicle line** (existing `words` and `out_with`): "drawn up across the river, out with
  <name>", or "across the river, nobody with it" once freed there.
- **A wait incident when it ends** (the existing wait row, ADR-0029 §4): "waited <n> days across
  the river at <bank>, <cause>; came home" (or "walked round", or "died there"), at an appended
  facility code for a bank. A night across is told this way only if it passes `LONG_WAIT_MIN`,
  as every wait is.
- **The dashboard's Travel row**, reported and not graded: person-days across, the longest stay,
  deaths across, crossings closed on a holder (§7.12).
- **The m11 demo's record**: Stonefield's crossings and stays across, reported, never graded.

#### 7.7.6 Resolution

A settlement with a member across is **held Detailed** until they are home (ADR-0032 §1's holds:
a fire burning, a band out, a move under way, and now a member across), so no midnight switch
parks them at home across water (found item 4). Household-resolved days take a crossing as a block
(question 8): the block's water is the day's, it ends before dusk, so it always comes back, the
boat ends at `A`, and nobody is ever across at a household-resolved midnight.

### 7.8 Point 6: save and load

**Every new piece of state, and where it is saved.** Rule: saved state is authoritative and
exact; everything else is a function of it, rebuilt on load, and brought up to date at every read,
never read as kept (the lesson of §8 36's thirty-third item, where three kept states a save did
not carry made loaded worlds part from those lived straight through).

| State | Saved as | Notes |
|---|---|---|
| Where a boat lies | `BoatSave.at` (exists) | unchanged meaning: the bank drawn up at, or pushed off from while afloat |
| Who holds a boat | `BoatSave` appends `holder: ulong (id: 11)` (0 free), `held_at: long (id: 12)` (the minute it was taken), `back: uint (id: 13)` (the bank it is to be drawn up at) | §7.5 |
| A crossing under way | `StepKind` appends `Cross = 8`, its far bank in `Step.cell` (id 3); the leg in `Trip` with `afloat` (exists) | as `Paddle` |
| Where a boat is afloat | not saved | the holder's saved trip and step ends |
| A load across | consignments (exists) | ADR-0029 §3 |
| A person across | `Person` appends `across_since: long (id: 39)` (0 none) and `across_cause: ubyte (id: 40)` | the cause found first, for the telling (§7.7.5) |
| The stay's telling | the wait incident (exists), `Facility` code 3 a bank, `id` its cell | appended code; no existing code changes meaning |
| The counters | `TravelYearSave` appends `crossings: uint (id: 8)`, `across_minutes: double (id: 9)`, `closed_on_holder: uint (id: 10)`, `held_dropped: uint (id: 11)` | saved so a dashboard over a loaded save reads the same |
| The held-boat wants (if question 10 is taken) | `CrossingsSave` appends `wanted_held: [WantSave] (id: 6)`, stage 1's struct | a struct cannot grow, so a second list |
| Content | vehicle appends `board_min` | content API +1 |

**Derived, never saved:** the crossing's pair, openness and seconds; the household's field with its
boat; a person-across field; the hold's gate on fields (applied at read); `out_with`; whether a
person is across now (the saved `across_since` records only when it began). Each is keyed to what
it reads (cell, day, route revision, boats' revision) and rebuilt before it is read.

**The order of ties** (§7.5) is by person id, so choices at one minute go the same way in a world
loaded and one lived on.

**Version.** `SAVE_SCHEMA_VERSION` → **the next free number after stage 1's** (as claimed today,
222 is the price at purchase, 223 and 224 partial sowing and the crowding calculation, 225 stage
1, so 226 unless another claims it first). Question 9 asks for an **explicit migration** from
older saves: on load, for each person whose activity has a `Paddle` at or after its current step,
the household's oldest made boat at the bank that paddle starts from is held by them, `back` the
bank of the activity's last paddle, `held_at` the activity's start. A function of saved state, so
a save at 225 loaded into 226 lives as the same world lived at 226. Nobody in an older save is
across with a household boat (there was no `Cross`), so `across_since` is 0.

**Refused at load** (ADR-0002 §5, refusal never repair): a holder who is not a living member of
the boat's owner household; a boat not made, held; one person holding two boats; `back` not a
bank the river graph knows; a `Cross` step whose cell is not the far bank of where it begins; an
afloat trip whose boat is not held by its traveller or does not lie at the trip's first cell;
`across_since` after the save's time; `across_cause` outside its codes.

**Scenes** (§7.11, S1 to S6): the round trip exact at every state of the table; continuity for 30
days from each; forgetting every derived part before the save; the older save migrated; the
refusals.

### 7.9 Who makes a boat to cross

The existing choice to begin a dugout (M8b CO, third part: the hours a year a boat would save,
over its life, against its making) adds the household's **wanted hours at a bank** from stage 1,
at the bank nearest its strongest want that a boat floats at today within the work's 30-minute
walk: the hours of the options the boat would open, a year, fading as the wants fade. With
question 10 taken, wants dropped because the household's own boat was held count too, toward a
second boat. Nothing else changes: a member must know `wood_shaping`, the household must hold an
axe, and the work must be worth more than its other work. With no want held, the choice is as
today (question 13).

### 7.10 What changes

- **Content** (content API +1): the vehicle appends `board_min` (minutes to board, push off, land
  and draw up; the dugout's a design prior of 2, inside "a few minutes with boarding",
  `ore-across-water.md` §3 (b)).
- **Kernel:**
  - `civ-land` `boating.rs`: the far bank of a bank cell; `crossing(...)` giving open or closed
    and its seconds. `boats.rs`: the hold (`holder`, `held_at`, `back`), `hold`, `release`, the
    invariant checks.
  - `civ-agents`: `Step::Cross { to }` and `crossed`; the hold taken at choosing for every use of
    a boat (crossing, `Paddle`, fetch, move, taking up), so `start_paddle`, the errand's check and
    `out_with` read the hold; the household's field with its boat; a person-across field; the way
    home first; the hard failure; the stranded options of §7.7.2; `across_since` and its cause;
    the settlement held Detailed; a move whole waiting for a member across; the dugout choice's
    wanted hours; the counters.
  - `civ-sim`: the saves of §7.8, the migration, the refusals; the inspector's and the vehicle
    line's words; the wait incident at a bank.
  - `civ-host`: the dashboard's Travel row adds crossings a year, households crossing, days a
    place was closed, person-days across, the longest stay, deaths across, options dropped for a
    held boat, reported and not graded.
- **Wire:** none required (words, the existing `out_with`, the existing wait rows).
- **ADR:** an amendment to ADR-0029 §5 (crossing conditions with daylight, the hold, the composed
  fields, the step, a person across), and a line in ADR-0032 §1's holds. No new ADR.

### 7.11 Acceptance scenes

All in a two-bank test world (a river above the ford limit entering from beyond the map, so no
way round once stage 0 is in), unless a scene says otherwise. Each scene asserts the rule, never
that a boat appears in a lived world.

**Point 1, location.**

- **L1. Every moment.** For every minute of an across-and-back trip, the boat's state (§7.3's
  table) matches its holder's step: drawn up free at `A`; held at `A` while they walk to it;
  afloat; held at `B` while they work; afloat back; free at `A`. The vehicle line's `out_with`
  and words agree at each.
- **L2. Not there on arrival.** The boat is worn out at the midnight between choosing and
  arriving: the member finds no boat, no `Cross` starts, they decide again where they stand, and
  the failure is counted.
- **L3. Its own, not others'.** A made boat of another household at the same bank gives the
  household no option across.
- **L4. Never in mid-stream.** The holder dies (a test hook) while afloat: the crossing completes,
  the body and the boat are at `B`, the hold is released, the boat lies across, free.

**Point 2, capacity.**

- **C1. Payload.** A holder of 65 kg brings 300 kg of ore back in one crossing of a 400 kg hull;
  with 700 kg, the plan lays three round trips, the trip's minutes are the legs' sums with their
  handling, and the ledger balances.
- **C2. Too small.** A test hull of 60 kg payload offers no adult of 65 kg a crossing.
- **C3. No child holds.** A child of the household has no option across.
- **C4. Left across.** The crossing closes between round trips: the load not yet brought stays
  across as a consignment, owned, spoiling by its clock, never delivered unseen.
- **C5 (stage 3).** A party heavier than the payload crosses in two trips, the holder returning
  empty between; first by arrival at the bank, ties by id; a passenger late at `B` past a quarter
  hour is left across and stranded.

**Point 3, competing users.**

- **K1. One holder.** Two members choose a crossing at the same minute: the lower id holds the
  boat; the other has no option across, excluded with the reason "the household's boat is out
  with <name>".
- **K2. Every use.** A member's errand by boat holds the boat; another member's crossing is not
  offered until the errand draws it up at `back`.
- **K3. The shared-boat fault.** Two members with errands by boat from the same bank never
  paddle one boat at once. Fails on today's code (found item 1), passes with the hold.
- **K4. Released.** Once the boat is drawn up at `back`, the other member's next decision offers
  the crossing.
- **K5. Ties after a load.** Saved at the minute before a tie and loaded, the same member holds
  the boat as in the world lived straight through.

**Point 4, return routes.**

- **R1. The return is chosen.** No option across where the crossing is open out but `B` is
  flooded, or where the plan, back across, would end after dusk; one is offered when both hold.
- **R2. The way home first.** A holder across who tires or falls ill goes home to sleep through
  the boat, with no ten-minute wait.
- **R3. Walk round.** Closed by low water (hull aground) with the ford open: the holder walks
  home, the boat stays at `B`, free, and is fetched by *Fetch* once a walk reaches it and water
  floats it home.
- **R4. Nobody takes it.** No other household's option uses the boat, held or free; a household
  moving whole does not set off with a member across.
- **R5. Stage 0 holds.** In a world where the way round existed before the fix, the far bank is
  reached only by the boat, and with the boat gone, not at all.

**Point 5, stranded travellers.**

- **T1. By water.** A rise at midnight closes the crossing with the holder across: they sleep
  there, drink at the water, eat what they carry, gather food that needs no fire when that is
  gone, never enter the river, and cross home on the first light day it opens. Their household
  eats from its stores without them.
- **T2. Boat gone.** The boat is worn out while they are across, in a world whose river never
  falls: they live across until they die there, told as a death across; nothing brings them home.
- **T3. Night.** Delayed past dusk at `B` (a test hook), they sleep across and cross at first
  light; a night that passes `LONG_WAIT_MIN` is a wait incident.
- **T4. Asking.** Stranded and short of food with a known household in their field that can
  spare some, they ask as at home; with none known, they do not.
- **T5. Told.** The inspector's words, the vehicle line, the wait incident at the end and the
  counters each say what the scene lived.
- **T6. Held Detailed.** Their settlement set to household resolution at a midnight while they
  are across stays Detailed until they are home; nobody is set down at home across water; ADR-0032
  §3's invariants hold at the switch when it comes.
- **T7. No boat, no change.** A world with no boat beside a river too big to wade, and a walker a
  ford's closing leaves across, live as stage 1's build lived them (question 7).

**Point 6, save and load.**

- **S1. Round trip.** Save → load → save gives identical raw digests at each of: the hold taken
  while walking to `A`; afloat out; working across with the boat held at `B`; afloat back with a
  load; stranded, asleep across; stranded with the boat gone; the midnight a settlement with a
  member across would switch.
- **S2. Continuity.** Each of S1's saves loaded and lived 30 days beside the world lived straight
  through: every section's digest equal on every day (the method of
  `roundtrip::a_visit_to_a_household_resolved_hearth_meets_the_same_company_after_a_load`).
- **S3. Nothing kept.** Every derived part (the fields with a boat, the person-across fields, the
  home fields) forgotten before each save: the same 30 days.
- **S4. Older save.** A save of the previous version with an errand by boat under way loads with
  the hold the migration gives and lives as the same world saved at the new version.
- **S5. Refusals.** Each refusal of §7.8 is met with a hand-made save.
- **S6. Resolutions.** A household-resolved day takes a crossing as a block, leaving the boat
  where Detailed would and taking the same minutes; Accelerated lives the same events (Gate B).

**Routing and making.**

- **O1. The oracle.** On the same snapshot, the composed time to every far-bank cell in the field
  equals Dijkstra on the walking graph with one `A`↔`B` edge at the crossing's seconds.
- **O2. Making to cross.** A household with the technique, an axe and wants at a bank within the
  work's walk begins a dugout there when the wants' hours over the boat's life exceed its labour;
  without the technique, the axe or the wants, it does not.

### 7.12 Measurements

Alone, with a dashboard pair against stage 1's build (which equals the fix's pair in every row):

- boats made, crossings a year, households crossing, days a place was closed, options dropped for
  a held boat, arrivals that found no boat;
- person-days across, the longest stay, deaths across, crossings closed on a holder, boats left
  across and fetched;
- the fix's 3c and 5d costs (moves, trades, trips between cut-off pairs): how much ferrying one's
  own gives back, reported, **with no target**: stage 2 carries no one between households, so
  most of what the fix cut is expected to stay cut until stages 3 and 4;
- the m11 demo: whether Stonefield makes a boat, crosses, stays across, and digs copper,
  **reported, not graded**;
- Gate B and Gate C (the household day's crossing block), the save continuity of S2 on the m11
  demo's year-4 save lived 30 days, and a node3 bench (the extra fields).

### 7.13 Risks

- **Optimism.** No swamping, capsizing or drowning is modelled, for want of any figure (§2). The
  crossing closes where the boat could not get back up, and by night, which keeps it off the
  fastest and darkest water, but it is still safer than life. Declared, and a research gap to log.
- **Stays across that last.** With the boat gone and a river that seldom falls below the ford
  limit, a member may live across for months on gathered food. That is the honest result of a
  design with no swimming, rafts or joining a household across; the longest stay is reported, and
  question 6 decides whether more comes later.
- **The hold's cost.** An option across offered less often (the boat held) costs households hours;
  counted, and the reason for question 10.
- **A boat-making surge.** Wants make boats worth more; more households may fell trunks and spend
  200 hours. Watched in the pair (timber, labour, boats made).
- **Per-household and per-person fields** cost a field a day for each boat household on an open
  place and one for each person across. Measured (node3).
- **Continuity.** The new saved state is small, but the derived fields are exactly the kind §8 36's
  thirty-third item found kept between reads. S2 and S3 exist for that, and the m11 save is lived
  on as part of the measurement.
- **Interplay** with partial sowing, the crowding calculation, the price at purchase and the
  household-day candidate, each measured alone first (the owner's priority).

## 8. Stage 3: the household's loads and people across (outline)

Its exact design comes back after stage 2 is measured. In outline (revised 2026-12-16):

- **Parties:** several members (children carried with an adult) cross together within payload
  by the people aboard (§7.4.1), joining a holder's posted crossing, split across trips where
  they exceed it, as designed in §7.4.3. Moving house across water (a giving-up plan's
  destination across) by such trips of people and goods. A party also lets a member fetch one
  stranded across, which stage 2 cannot (one person a crossing).
- **Loads beyond a hand load** are stage 2's now (§7.4.2).
- **Fields and homes across:** field sites and building plots in the household's field with its
  boat, so a household may come to farm or live across.
- **Saves:** the hold's passengers and its two push-off minutes, and a passenger's step
  (§7.4.3); a kept place for the boat if measurement shows boats drifting from their place.
  Routing: as stage 2.

## 9. Stage 4: a ferry kept for others (outline, its own ADR)

ADR-0029 §5: "carrying others for a fee waits for an agreement design". This stage is that
design and needs a new ADR (it adds a service with terms, a keeper and a facility). In outline,
from the research:

- **A ferry** is a record: a place (`A`, `B`, the cells between), its boat or boats, a keeper (a
  household firm, an organization, or a polity, 11-07 §4.1), posted **terms** (a fare a person
  and a kilogram, in goods or coin, as a firm posts terms, ADR-0034 §5; a law may cap them as a
  privilege's term, ADR-0026; a toll channel as the mill's, ADR-0033 §4), its hours, and its
  riders since its last review. The keeper chooses whether to operate, by fares against their
  own hours (07-08 §5.1).
- **Capacity and the queue:** passengers by payload as stage 2 reckons it (§7.4.1), the keeper
  the holder (§7.5), riders never; a landing
  on each bank as a bottleneck facility with waiting space and first-come passage (ADR-0029 §4;
  10-07: ferries "should have their own queues").
- **Known as places are known:** seen, used, or heard of by word (ADR-0020 §2); a ferry nobody
  knows is in nobody's field. This is where crossings "as believed by agents" enter.
- **Interruption:** high water, the keeper away (at their own work, asleep, ill), the boat on the
  other side (wait to be fetched), the keeper's household gone, the ferry given up: hard
  invalidation (01-08 §4; §8's "a cancelled ferry").
- **Routing:** composed from walking fields to and from its landings, as rail; its revisions
  kept apart from walking's.
- **Saves:** a `ferries` section (the record above), the landings as works, the riders' fares
  on the ledger.
- **A polity's ferry** (a public work, equal shares, as `build_crossing`) and **tolls by law**
  (ADR-0029 §6's deferred tolls) are variants the ADR decides.

## 10. Not in this design

- **Longer bridges** (pier, trestle, two-log spans): later work, as item 5 says.
- **Tolls on ways and crossings by law:** ADR-0029 §6, deferred.
- **Swimming, waiting for low water as a plan, rafts** (W01, one way), **rope and cable ferries,
  pontoon bridges** (11-07 §1.5): not designed; the index has no figures for most.
- **Swamping, capsizing, drowning:** no figures (§7.13).
- **Lakes and the sea** as water a boat crosses: `boating.rs` does not yet use them.
- **Crossing at night:** revised 2026-12-16, a crossing is begun only in light (§7.1, question
  5).
- **Floods carrying boats away; exposure from sleeping in the open; joining a household across:**
  not modelled (§7.3, §7.7).

## 11. Cost and order

1. **Stage 0** (separate, approved): the fix on verification, its pair read.
2. **Stage 1**, small: one record, five hooks, a dashboard row, saves +1. Tests §6.3; measured
   alone (§6.4).
3. **Stage 2**, medium to large as revised: the crossing in `civ-land`, the hold on every use
   of a boat, the composed fields and the person-across field, the step, the way home first, the
   stranded options, the settlement held Detailed, the boat choice, saves +1 with a migration,
   content API +1, ADR-0029 §5 amended. Tests §7.11; measured alone with a dashboard pair
   (§7.12). If question 11 is taken, the hold on today's boat errands goes first as its own
   slice, with scene K3, so the fault it closes is measured apart from crossings.
4. **Stage 3** and **stage 4** each come back as a design before they are built.

## 12. Questions for the owner

**Settled by the owner's decision of 2026-12-16.** The first version's questions 1 (stages and
order: stage 1 once the map-edge fix is validated; stage 2 only once stage 1 is measured and this
revision approved), 2 (all five kinds of want) and 4 as it bears on stage 1 (a bump of its own,
no migration) are settled by stage 1's approval as written. The rest are restated below, revised
for stage 2.

**Revised questions for stage 2** (numbers as §7 cites them):

1. **The hold:** a boat is spoken for by the member who chooses a trip in it, from that choice
   until it is drawn up where the plan returns it, for every use (crossing, errand, fetch,
   move), and the household's other members plan without it meanwhile, nobody waiting at the
   bank for it (§7.5); or no hold, the first to reach it taking it, as the first version had.
   **Recommended:** the hold; without it two members can set off in one boat (§7, found item 1).
2. **What a household knows of its boat:** its own boat's bank and hold, as it knows its stores
   (§7.3); or each member only what they saw or were told at home, saved per member.
   **Recommended:** the household's knowledge; per member changes only a walk to a boat that is
   not there, at the cost of saved state per person.
3. **Capacity:** each crossing carries the holder and whatever fits beside them, by body mass
   plus what each carries plus consigned loads within payload, with round trips for a load beyond
   (§7.4.1, §7.4.2); or the first version's one adult with a hand load. **Recommended:** by
   payload; errands by boat already carry consignments.
4. **Parties:** several members in one boat, split across trips, built in stage 3 to the design
   of §7.4.3; or built in stage 2. **Recommended:** stage 3, since it needs a joint plan the
   engine does not have.
5. **Night:** a crossing begun only in light, both ways, so a holder delayed past dusk sleeps
   across and crosses at first light (§7.1); or open by night as walking is. **Recommended:**
   light only; dark water is the worst water, and capsizing is not modelled.
6. **Stranded people:** sleep where they stand or at a hearth in reach, drink at the water, eat
   what they carry or gather food that needs no fire, ask, work across, and stay with no timer
   while no way home is open (§7.7); and whether asking reaches any known household in their
   field (kin, or one of a settlement their household knows) or kin only. **Recommended:** as
   written, asking any known household; joining a household across stays undesigned.
   **Settled:** as recommended (the owner, 2026-12-17); asking to be built now, though no long-run
   world has a boat yet (the owner, 2026-12-23), to the note in §7.7.2.
7. **Who the stranded rules serve:** in stage 2, only people across with, or left across by,
   their household's boat, so worlds with no boat live as before, and walkers a ford's closing
   leaves across (today's ten-minute loop, §7 found item 3) served by the same rules as a slice
   of their own after stage 2 is measured; or everyone cut off from home from the start.
   **Recommended:** boat people first, the ford's walkers next, so each change is measured alone.
8. **Household resolution:** a crossing is a block in a household-resolved day, and a settlement
   with a member across is held Detailed until they are home (§7.7.6); or crossings left out of
   household-resolved days, as boat errands are now. **Recommended:** the block; otherwise a
   household-resolved settlement never crosses and Gate C reads the difference.
9. **Saves:** stage 2 takes the next free number after stage 1's (226 as claimed today), with an
   explicit migration that gives a hold to anyone mid-errand by boat in an older save (§7.8); or
   refusing older saves with a boat trip under way. **Recommended:** the migration; it is a
   function of saved state, and refusing would strand the owner's saved worlds.
10. **Wants while the boat is held:** counted in stage 1's record as their own list and toward a
    second boat (§7.5, §7.9); or not counted. **Recommended:** counted; it is the household's own
    hours, and it is how a busy household might come to need two boats.
11. **The shared-boat fault** (§7, found item 1): close it with the hold on today's boat errands as
    its own slice before stage 2, with scene K3; or within stage 2. **Recommended:** its own slice,
    since it changes worlds that have boats today and should be measured apart from crossings.
12. **Crossing conditions** (the first version's question 3): open where the hull floats and can
    be brought back up along the banks, with no new limit on the current; or a content limit on
    current speed besides. **Recommended:** the existing rule; a limit only with a figure.
13. **Boats made to cross** (the first version's 6): wanted hours count in the choice to make a
    dugout (§7.9); or only boats already made for errands ferry. **Recommended:** count them.
14. **The household's field with its boat** (the first version's 7): a composed field per boat
    household, read by every decision that reads the home field; or crossings only on errands
    and digging trips, planned one by one. **Recommended:** the composed field.
15. **Stage 4** (the first version's 8): confirm that carrying others waits for its own ADR after
    stage 3, and whether fares wait for ADR-0029 §6's tolls or come with the ferry as posted
    terms.
16. **The m11 demo's line** (the first version's 9): after each stage, Stonefield's wants, boats,
    crossings, stays across and copper are reported in the demo's record and never graded.
    **Recommended:** as written.
