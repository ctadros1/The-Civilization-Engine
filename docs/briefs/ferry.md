# Brief: across a river nobody wades, in stages (the household ferry)

Status: **design returned for approval** (2026-12-16). The owner approved a staged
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
| Boat capacity | Stage 2 (one adult, a hand load, checked against payload); stage 3 (parties and loads, several crossings); stage 4 (passengers and a queue) |
| Location | Stage 2: the boat is where it was drawn up, on one bank; the crossing moves it; only that bank can use it |
| Access | Stage 2 and 3: the owner household's members only (ADR-0029 §5); stage 4: others, on the keeper's terms |
| Boarding | Stage 2: at the boat's bank cell, into a river cell beside it, a boarding time; stage 4: a landing as a facility |
| Crossing conditions | Stage 2: the hull floats and can be brought back up along the banks today; neither bank flooded |
| Interruption | Stage 2: closed by water, boat on the other bank or gone; a person on the far bank waits; stage 4: the keeper absent |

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
  household and bank order. **`SAVE_SCHEMA_VERSION` → the next free version** (224 if partial
  sowing and the crowding calculation take 222 and 223 first). The meaning of no existing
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

## 7. Stage 2: ferrying one's own across

ADR-0029 §5's decided, deferred part, built: a household's own made boat, drawn up at a bank,
carries one of its adults across and back. Nobody else's.

### 7.1 The crossing

- **The place.** A boat at bank cell `A` crosses to the **far bank** `B`: the land cell reached
  from `A` by the shortest straight run of river cells in one of the eight directions, ties to
  the lower cell, as a crossing's `cells` run from `banks[0]` (`civ-land/src/crossings.rs`).
  `A` and `B` must board into the same reach. The channel's width is the reach's `width_m`
  (16.4 m on reach 292), not the cells' count.
- **Open today** (availability, 11-07; 07-08 §1.3), all three:
  1. the hull floats at `A` and at `B` (`RiverGraph::floats`: stage above draft at today's
     discharge);
  2. the boat can be brought back up along the banks: `going(...).up_m_s` is `Some` (paddle
     speed exceeds `slack_share` × mean velocity; for the dugout, a mean under 3 m/s). This is
     the rule boats already go by (ADR-0029 §5 as amended); **no new current limit** (question 3);
  3. neither `A` nor `B` is under flood depth over 0.5 m (the walking grid's own rule).
- **Time** (seconds): `board_s + W/p + d/u`, where `W` is the channel width, `p` the paddle
  speed, `d = v·W/p` the drift downstream while crossing at mean velocity `v`, and `u` the
  upstream speed along the banks (`up_m_s`). The crosser lands where the current takes them and
  paddles the slack water back up to `B`, so the place stays a fixed pair and the boat does not
  walk downstream crossing by crossing. `board_s` covers boarding, pushing off, landing and
  drawing up (a design prior, content). *Illustrative only:* at a velocity of 1.7 m/s on a 16.4 m
  channel (not measured on reach 292), 14 s across, 23 m of drift, 45 s back up: about a minute
  besides boarding, as `ore-across-water.md` foresaw.
- **Capacity** (07-08 §1.1): one adult and what they carry (at most a hand load, 20 kg), checked
  as `person_kg + load_kg ≤ payload_kg`, with `person_kg` 100 kg (11-07 §2.2's person with
  baggage, `WALKER_N`). The dugout's 400 kg never binds at this stage; a test hull does (scene 6).
  Parties and bulk loads are stage 3.
- **Access:** members of the owner household only (ADR-0029 §5). An adult crosses; a child is
  not taken (stage 3).
- **Location and use:** the boat goes with whoever crossed in it and is drawn up at `B` while
  they are over (`Boat.at` = `B`). Only a member on the boat's bank can use it. Two members
  setting off for it: the first to reach it takes it; the second finds it gone and decides again
  (no reservation; first by arrival, ties by trip, as bottlenecks are, ADR-0029 §4).

### 7.2 Routing (explicit)

As rail (ADR-0034 §5): **the crossing is never in the walking search.**

- The walking grid, its landmarks, A*, `travel_revision` and every route cache stay as stage 0
  leaves them. No ferry edge is laid on the grid and no deck is opened.
- **A household's field with its boat** (derived, never saved): for a household with a made
  boat at `A`, inside its settlement's walking field, and the crossing open today, a second field
  is walked out from `B` (`travel_field`, bounded as the home field is) and offset by the walk
  from the hearth to `A` plus the crossing's time. Where a cell is in both, the lower time is
  taken. Places, water edges and field sites in reach are read from the two together.
  - Kept per boat household, beside the settlement's shared `HomeField`, keyed to the day, the
    route revision, the boats' revision and the crossing's open state. Households without a made
    boat at an open place read the shared field alone, as now.
  - Its cost is one more bounded field a day for each such household (measured, §7.7).
- **A trip across** is planned as legs at departure: `Walk` to `A`, `Cross` to `B` (afloat),
  `Walk` to the place; back: `Walk` to `B`, `Cross` to `A`, `Walk` home. Its times are the legs'
  own, so the composed time to every far-bank cell equals Dijkstra's on the walking graph with
  one edge `A`↔`B` at the crossing's seconds (01-08's oracle on the same snapshot; scene 2).
- **Invalidation** (01-08 §4): a crossing found closed, or the boat not at `A`, on arrival is a
  hard failure: the person decides again where they stand, as walkers do when a crossing has
  fallen (`population/crossings.rs`). "No walk" stays apart from "the search gave up".
- **The bound:** fields and legs are composed, so no heuristic sees a ferry; ADR-0029 §7's
  admissible bound is untouched.

### 7.3 Interruption

- **Closed while over.** A reach's discharge is a day's figure, so a crossing open when a member
  sets off stays open that day; one that closes at a midnight finds a member on the far bank.
  They walk to `B`, find it closed, and **wait there** (`Step::Wait`) and decide again, as any
  walker who cannot be routed home does now. They are not moved, despawned or carried.
  11-07 §4.2: travellers "wait for low water". A wait of a quarter-hour or more is told as a wait
  incident (kind 10, ADR-0029 §4's) at the household's boat place (an appended place kind).
- **The boat on the other bank** (location): members at home plan without it until it is back.
- **The boat gone** (aged out, passed on with its household): it is no longer in anyone's field.
  A member across with no boat left waits as above, until the water falls to a ford or they
  live where they are. Nothing brings them home.
- **The household gone:** its boat passes on as `boats.rs` already passes it.

### 7.4 Who makes a boat to cross

The existing choice to begin a dugout (M8b CO, third part: the hours a year a boat would save,
over its life, against its making) adds the household's **wanted hours at a bank** from stage 1,
at the bank nearest its strongest want that a boat floats at today within the work's 30-minute
walk: the hours of the options the boat would open, a year, fading as the wants fade. Nothing
else changes: a member must know `wood_shaping`, the household must hold an axe, and the work
must be worth more than its other work. With no want held, the choice is as today (question 6).

### 7.5 What changes

- **Content** (content API +1): the vehicle appends `board_min` (minutes to board, push off,
  land and draw up; the dugout's a design prior of 2, inside "a few minutes with boarding",
  `ore-across-water.md` §3 (b)). `person_kg` 100 (11-07 §2.2) is a code constant beside
  `WALKER_N`, not content.
- **Kernel:**
  - `civ-land` `boating.rs`: the far bank of a bank cell; `crossing(...)` giving open or closed
    and its seconds.
  - `civ-agents`: `Step::Cross { to }`; the trip legs; the household's field with its boat; the
    hard failure; the wait; the dugout choice's wanted hours; the reports' counters.
  - `civ-sim`: the step's save and load; the person inspector's words ("crossing the river in
    the household's boat"); the chronicle's wait.
  - `civ-host`: the dashboard's Travel row adds crossings by boat a year, households crossing,
    days a place was closed and person-days waited across, reported and not graded.
- **Saves (explicit):** `StepKind` appends `Cross = 8`, its far bank in `Step.cell` (id 3), as
  `Paddle` keeps its bank. The trip afloat keeps `Trip.afloat`. The boat's `at` already says
  which bank it is on. The wait incident's place kind appends a code for a boat place. Nothing
  else is saved: the crossing's openness and time, the far bank and the household's field with
  its boat are derived. **`SAVE_SCHEMA_VERSION` → the next free version** after stage 1's,
  **no migration** (an older save has no crossing step, and its boats lie where they lay). A save
  with a `Cross` step whose cell is not a bank across from where the step begins is refused.
- **Wire:** none required (words only, as M8b CO's paddling was). Boats are already drawn.
- **ADR:** an amendment to ADR-0029 §5 (crossing conditions, the composed field, the step), not
  a new ADR.

### 7.6 Acceptance scenes

1. **Across and back.** A household with a made dugout at `A`, a gathering patch (or a showing
   deposit) only on the far bank: a member crosses, works, crosses back; the boat is at `A` at
   the end; the trip's minutes are the legs' sums; the ledger balances; nothing is carried that
   was not taken.
2. **The oracle.** On the same snapshot, the composed time to every far-bank cell within the
   field equals Dijkstra on the walking graph with one `A`↔`B` edge at the crossing's seconds.
3. **The wrong bank.** With the boat at `B`, a second member at home has no option across.
4. **Closed by low or fast water.** At a discharge where the hull does not float, or where it
   could not be brought back up, no crossing is planned. A member across when it closes waits at
   `B`, is still there and alive at the next midnight, and crosses once it opens.
5. **Flooded bank.** A flood depth over 0.5 m at `A` closes the place.
6. **Capacity.** A test hull of 90 kg payload never carries an adult.
7. **No boat, no change.** A world with no boat beside a river too big to wade gives every
   section's digests as stage 1's build gave.
8. **Making to cross.** A household with the technique, an axe and wants at a bank within the
   work's walk begins a dugout there when the wants' hours over the boat's life exceed its
   labour. Without the technique, or the axe, or the wants, it does not. The scene asserts the
   rule, never that a boat appears in a lived world.
9. **Saves mid-crossing.** Saved afloat, and saved while the member is across: loaded and lived
   on, every digest matches the world lived straight through; the round trip is exact.
10. **Resolutions** (ADR-0032, ADR-0011): a household-resolved day takes a crossing as a block
    (as ADR-0034 §7's ride), leaving the boat where Detailed would and taking the same minutes;
    a switch with a member across keeps ADR-0032 §3's invariants; Accelerated lives the same
    events.
11. **Stage 0 holds.** In a world where the way round existed before the fix, the far bank is
    reached only by the boat, and with the boat gone, not at all.

### 7.7 Measurements

Alone, with a dashboard pair against stage 1's build (which equals the fix's pair in every row):

- boats made, crossings a year, households crossing, days closed, person-days waited across;
- the fix's 3c and 5d costs (moves, trades, trips between cut-off pairs): how much ferrying one's
  own gives back, reported, **with no target**: stage 2 carries no one between households, so
  most of what the fix cut (trade, kin, moves) is expected to stay cut until stages 3 and 4;
- the m11 demo: whether Stonefield makes a boat, crosses, and digs copper, **reported, not
  graded**;
- Gate B and Gate C (the household day's crossing block), and a node3 bench (the extra fields).

### 7.8 Risks

- **Optimism.** No swamping, capsizing or drowning is modelled, for want of any figure (§2). A
  dugout ferrying on a trunk of this size was a real risk. The crossing closes where the boat
  could not get back up, which excludes the steepest and fastest water, but it is still safer
  than life. Declared, and a research gap to log.
- **A boat-making surge.** Wants make boats worth more; more households may fell trunks and
  spend 200 hours. Watched in the pair (timber, labour, boats made).
- **Per-household fields** cost a field a day for each boat household on an open place.
- **Stranding.** A member across when water rises may wait days. That is the honest result; it
  shows in the wait counters.
- **Interplay** with partial sowing, the crowding calculation and the household-day candidate,
  each measured alone first (the owner's priority).

## 8. Stage 3: the household's loads and people across (outline)

Its exact design comes back after stage 2 is measured. In outline:

- **Parties:** several members (children carried) cross together within payload
  (`n·person_kg + loads ≤ payload_kg`), or in shuttles where they exceed it, each crossing a
  `Cross` step; the paddler returns empty between. Moving house across water (a giving-up plan's
  destination across) by shuttles of people and goods.
- **Loads beyond a hand load:** dug ore, harvest from fields across, timber; afloat in a
  consignment (ADR-0029 §3, the `consigns` section), handled at `handling_kg_min`.
- **Fields and homes across:** field sites and building plots in the household's field with its
  boat, so a household may come to farm or live across.
- **Saves:** expected none beyond stage 2's (consignments and steps exist); a kept place for the
  boat if measurement shows boats drifting from their place. Routing: as stage 2.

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
- **Capacity and the queue:** passengers by payload (the dugout: three and the keeper), a landing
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
- **Swamping, capsizing, drowning:** no figures (§7.8).
- **Lakes and the sea** as water a boat crosses: `boating.rs` does not yet use them.
- **Night:** a crossing is open by day and night alike, as walking is.

## 11. Cost and order

1. **Stage 0** (separate, approved): the fix on verification, its pair read.
2. **Stage 1**, small: one record, five hooks, a dashboard row, saves +1. Tests §6.3; measured
   alone (§6.4).
3. **Stage 2**, medium: the crossing in `civ-land`, the composed field, the step, the
   interruption, the boat choice, saves +1, content API +1, ADR-0029 §5 amended. Tests §7.6;
   measured alone with a dashboard pair (§7.7).
4. **Stage 3** and **stage 4** each come back as a design before they are built.

## 12. Questions for the owner

1. **Stages and order:** stage 1 (wants recorded and reported, no behaviour) only once the
   map-edge fix is on verification with its pair read; stage 2 only once stage 1 is measured;
   stages 3 and 4 each returned as a design. **Recommended:** as written.
2. **What counts as a want:** the five kinds of §6.1, including ground across water for a dug
   material the household is short of (kind 5, the only one that bears on Stonefield's copper),
   or the first four only (trips to places already known). **Recommended:** all five; kind 5
   is an option the prospecting walk would weigh if it could.
3. **Crossing conditions:** open where the hull floats and can be brought back up along the
   banks (the rule boats already go by), with no new limit on the current and no capsizing; or
   a content limit on current speed besides. **Recommended:** the existing rule; a limit only
   with a figure to set it by.
4. **Saves:** each stage bumps `SAVE_SCHEMA_VERSION` with no migration (additive state; an older
   build refuses a newer save rather than drop what it cannot read), or one bump for stages 1
   and 2 built together. **Recommended:** a bump each, so each is measured alone.
5. **Stage 2's reach:** one adult with a hand load a crossing, the owner household only; or
   parties and loads within payload from the start (stage 3 folded in). **Recommended:** one
   adult; parties and loads after stage 2 is measured.
6. **Boats made to cross:** wanted hours count in the choice to make a dugout (§7.4); or only
   boats already made for errands ferry. Without it few worlds will have a boat to cross in.
   **Recommended:** count them.
7. **The household's field with its boat:** a composed field per boat household, used by every
   decision that reads the home field (recommended: what people can reach should be one thing);
   or crossings only on errands and digging trips, planned one by one (cheaper, narrower).
8. **Stage 4:** confirm that carrying others waits for its own ADR after stage 3, and whether
   fares should wait for ADR-0029 §6's tolls or come with the ferry as posted terms.
9. **The m11 demo's line:** after each stage, Stonefield's wants, boats, crossings and copper
   are reported in the demo's record and never graded. **Recommended:** as written.
