# L09, L13 and L14, the last scale slices, checked against the code

Written 2026-12-25 by a read-only pass over claude/batch-1225a (09a462c6): a reader for each piece
and a sceptic for each reader. Nothing was built or run. The sceptic's verdict stands over the
reader's. Memory for a million people is extrapolated from worlds of 20,000 and 100,000, and its
sceptic shows that the reader counted a detailed first day twice: do not quote the reader's totals.

## L09. Buildings and fields by tile

### The sceptic's verdict (stands over the rest)

Take the exact steps now. Do not commit to B yet.

**Land now, as one small slice with one builder**
1. Add `Land::plot` and use it in frames/buildings.rs and in the two closures of
  population/rules.rs. Use `land.building` for building names and in crossing_of.
2. Make one gather an answer: first building by household, all fires by building, firm by id,
  connections and hookups. Expand each building once or twice, without touching population.rs.
3. Gather the hired hours once for fields, and look offers up by household.

The neighbour grid comes last, and only as a sibling function over an iterator. After step 1 the
cube is already gone, so the grid is a refinement for worlds of 10,000 buildings with a gap law.

**After B06:** `without_parts`, set by the web, and a pace on fields. By the scout's byte count this
removes most of a hut's bytes and moves the 64 MiB wall well away. Have the host log or refuse an
answer above the page's limit, so the failure is never silent. Then watch one real world of 50,000
with houses and some years behind it, and measure.

**If tiles are still needed, I agree with a derived number over raising by hand, but not with B as
written:**
- Hash coarse progress and send the same coarse value, or the watched village is resent whole at
  every ask.
- Say plainly that `works` comes with the day, not from a light pass.
- Let the page name tile numbers for the whole map and keep what it holds while the world is small
  enough. Then only changes travel, and panning during a hold still shows houses. Use the rectangle
  to choose what comes first, and as a hard cut only in very large worlds.
- Better still, make the far rows at the publish and answer them outside the engine, as L08's
  verdict does for people, and share that path. This is the form that fits a long midnight.
- Land the by-id question, the hover words and the `gone` wording before any tile replaces the whole
  list.

Tiles for fields and paths stay on the deepen-later list. Fields change every day, so a tile number
saves nothing there except by view.

### What the reader had wrong

- The gap rules near_another and near_others_homes are in civ-agents/src/population/rules.rs:147-160
  and :181-195 (touchpoints, stale list, and the builder note's commit 3). **In the code:** Wrong
  file. They are in kernel/crates/civ-agents/src/rules.rs:147-159 and :177-190. population/rules.rs
  only calls them, at :243, :262, :1033 and :1056, each with its own linear plot closure (:180-187,
  :1025-1031). No running builder lists either file, so the ownership point survives, but the note
  sends a builder to the wrong place.
- Commit 3: hand the rule only the buildings within its distance and leave the rule's own test
  alone. **In the code:** Not possible as written. near_another takes `buildings: &[Building]`
  (civ-agents/src/rules.rs:150) and near_others_homes the same (:180). A filtered set is not a
  slice, so the builder must clone whole Buildings, change the signature (four other callers in
  population/rules.rs) or add a sibling over an iterator that the old functions call. The note must
  choose. I would take the sibling.
- The gap rule is the worst case, cubic, and commit 3 mends it. Proof: plot looks at 1,000 and 4,000
  grow about fourfold, not sixty-fourfold. **In the code:** Commit 1 already removes the cube. The
  inner scan is the plot closure at frames/buildings.rs:224-230, which commit 1 replaces with a
  halving search, so commit 3 starts from about n squared times log n, and the before figure is
  about sixteenfold. The cube is also an upper bound, not `each building`: only buildings begun
  after the law was decided are tested (:244), only in the settlement whose law it is (:209-216),
  and `.any` stops at the first neighbour (rules.rs:158). A second trap: `at` has a debug_assert
  that reads the list on every hit (by_id.rs:18-22), and simcheck keeps debug assertions on
  (kernel/Cargo.toml:76-79). A byte comparison against the old path at 4,000 made-up buildings is
  therefore about 3e10 steps. Use a few hundred.
- Commit 2: gather `building to its fire`, keeping today's pick, `last for fires`. **In the code:**
  One fire a building gives wrong words. building_fire takes the last
  (frames/incidents/fire.rs:861), but the same answer calls charred_groups with the whole list
  (frames/buildings.rs:588-599). That asks `any` over it (civ-agents/src/fire.rs:412) and sums the
  char of every fire of the building since each part was renewed (fire.rs:391-395). A building burnt
  twice needs all its fires, in order. The gather must be building to list of fires, and
  charred_groups takes `&[Fire]`, so it must be handed owned copies or be skipped only where the
  list is empty.
- One answer costs about two and a half times the square of the buildings. **In the code:** That is
  the plot and first-building finds alone, and it leaves out what grows with the world's age. Every
  building also reads the whole fires list at least twice when it never burned
  (incidents/fire.rs:861; civ-agents/src/fire.rs:412). Fires are only pushed, and their id is the
  list's length plus one (population/fire.rs:1437, 1446), so none can be dropped. Each workshop
  building also calls people.firm, a linear find (population/firm.rs:31-33), over a list that is
  only pushed to (firm.rs:272). I found no removal of either. This answers the scout's `not
  checked`. In a world that goes on for ever the fires term becomes the larger one, so it must be in
  the first landing.
- Population already keeps expansions, so a read-only getter avoids most of the rest. **In the
  code:** Not shown, and false for the case that matters. The cache is filled only by expansion_of,
  whose callers are a mending plan (population.rs:3859), mending work (:10380) and building work
  (:10501). It is cleared with the other derived state (:2368). A finished building nobody has
  worked on is not in it, and a loaded world starts with few or none. Drop the getter: it touches
  population.rs, which all four running builders have changed. Four expansions down to one inside
  the answer is the real gain.
- B's tile number comes from the one light pass buildings_rev already makes, which every snapshot
  already pays, and a derived number cannot miss a field it hashes. **In the code:** That pass does
  not hold the far form. The map draws the `works` mark (web/src/buildings.ts:312), which comes from
  machines_by_building over every household's and firm's stores (look.rs:407-435). buildings_rev
  refuses that work on purpose and uses the day instead (frames/buildings.rs:73-80). Fire state
  needs a find over all fires, and progress needs an expansion (:316-322). Either the number does
  more than a light pass, or it carries the day and every tile is new each midnight. Also, the page
  asks only when buildings_rev moves (web/src/main.ts:240-241). A derived tile number therefore
  never shows a change that buildings_rev misses until something else moves it.
- Tiles of 512 m, sent only when their number differs, keep a watched place cheap. **In the code:**
  They save little in the place being watched. Cells are 8 m (civ-sim/src/lib.rs:45), so 64 cells is
  512 m. A hut's radius is at most 4 m with a 0.5 m overhang (content/core/building/hut.toml:36,
  44), so by my arithmetic hundreds of homes fit one tile and a place of 2,000 is one to a few. If
  the number hashes work_h by the minute, as buildings_rev does (:88), any work resends the whole
  village. The saving is on places not being looked at. The number needs coarse progress (whole
  hours or tenths), and the far form must send the same coarse value.
- The by-id answer is needed by the building page, the followed building and the fire tool. **In the
  code:** The fire tool needs only an id from the hit test (web/src/main.ts:2083-2088;
  map/view.ts:916-918). What needs the words, and is missed, is hover: every pointer move over a
  building shows buildingWords (main.ts:1774). That reads status, fire, symptoms, upkeep, stored,
  style, site, gas, records, current and road (web/src/buildings.ts:87-104). With the far form the
  readout goes blank.
- Plots are removed only by an order-keeping retain at population/plans.rs:901. **In the code:**
  There is a second removal, of a household's old homes: civ-agents/src/population.rs:10642-10651
  retains both buildings and plots. It also keeps order, so commit 1 stands. The list of places that
  write to buildings leaves it out too.
- web/src/wire/messages.ts:4780-4856 is where the web decodes buildings. **In the code:** The file
  is web/src/net/messages.ts:4780-4856. web/src/wire holds only envelope.ts. The content of the
  claim is right: `parts` is never read there.
- Steps 1 to 4 touch nothing the running builders hold. **In the code:** True only for the four
  files named. Step 4 needs field_hire_offers in civ-sim/src/lib.rs:1797-1827, a file B06 changes
  (in another hunk, near :1193), and reap_offer_with and hired_set_out are pub(super)
  (population/reapers.rs:232, 519), so a new public entry is needed. Step 2's kept_by_household goes
  through room_of in population.rs:1749-1775, a file all four builders change. The proof scenes
  roundtrip.rs and telegraph.rs are both changed by B06. All of this can be merged, but put the byte
  comparisons in a new test file and work the room out in frames/buildings.rs with
  condition::room_left.

### Left out, and would sink it

- Would sink the web half: panning during a long hold. Today the page holds every building, so
  panning shows houses while the engine is busy. With visible tiles asked of the engine and evicted,
  a pan during a midnight shows bare ground until the hold ends. The scout says L09 does not change
  that wait; in fact it makes it visible. L08's verdict moved people off the engine thread for this
  very reason (wave-d-prep.md, `Rows then always match the clock, panning works through a
  midnight`).
- Hover words, as above. The far form needs either a short status line or a by-id ask once the
  pointer rests, held to one in flight.
- `No whole world` words elsewhere: the followed building's page link and title come from the held
  list (main.ts:188-193), and `gone` is said when an id is not in it (ui.ts:2127, 2163). With tiles,
  a building merely out of view would be reported as `no longer on the map`. This false statement
  must be mended in the same commit.
- Would look built while changing nothing: a flag or paced answer proved in a world with few houses.
  The proof needs a world with thousands of buildings, some years old, so that the fires and firms
  lists are long. A made-up world with no fires hides that term.
- The simulation has the same cubic pattern: rule_forecasts and the keeping check use near_another
  with linear plot closures for each household's buildings and each gap template
  (population/rules.rs:180-187, 240-271, 1025-1063). Changing only the frame leaves the world's own
  cost. Using ctx.land.plot in those two closures is a one-line exact change each and belongs in
  commit 1.
- MiddenFromWells reads every well for each building (frames/buildings.rs:269-279;
  civ-agents/src/rules.rs:163-173). It is linear per building, small today, and not in the plan.
- Other per-building finds that a big electrified town makes long are only partly listed: gas
  connections and mains (:814-820), hookups and lines (:984-985), polity rounds (:930-937) and
  telegrams (:1051-1061). The gather should cover all of them or say which stay.
- Holding one expansion of every building at once for kept_by_household costs memory. Keep only the
  storage figure by building, or accept two expansions. `At most one` is not worth a cache of all
  parts.
- No order is given against L02 and L07, which also change engine.rs, for steps 5 to 9. Not checked
  by me beyond the L07 note in live-scale-slices.md.
- wave-h-prep.md, not read by the scout, says wireless must mend the telegraph office words at
  frames/buildings.rs:1056-1080. That is later work and does not block, but commit 2 will move those
  lines.
- I did not check: timings, the real number of buildings at 50,000 people, how tightly settlements
  are built, PixiJS drawing cost, the older worktrees, whether each listed test world really has the
  state the scout says beyond rules.rs (which does put a least-gap and a worked-fires law in play,
  :420-432 and :504), or any brief in full other than the L08, L09 and B21 parts.

### State (as the reader had it)

Partly. Steps 1 to 4 (same bytes out, no wire, no save) can start now: they need neither L08 nor
B21, and none of the four running builders (b06, laws1, l05a, b11a) has frames/buildings.rs,
frames/fields.rs, frames/paths.rs or civ-land/src/by_id.rs in its changed-file list. Steps 5 to 9
change the wire or the web. They wait for B06, which takes wire 1.125 and edits main.ts and
messages.ts, and take the next free number at landing. The tile steps (7 to 9) should also share one
view rectangle with L08's web part. B21 does not block the kernel: its own prep
(docs/briefs/wave-b-prep.md:328-460) says it may need no edit in frames/buildings.rs. It owns
web/src/buildings.ts, so only the drawing marks must be agreed with it.

### Decision (as the reader had it)

Choice: how a tile's number moves, and what the new question looks like.
A. Raise a number by hand at each change, as the spec says. About twenty places write to a building,
  and a dozen more change its words without touching it. Easy to miss, and it edits files the
  running builders hold.
B. Derive the number. The question carries a rectangle and the tile numbers the page already holds.
  The host hashes each tile in the one light pass `buildings_rev` already makes, and sends only
  tiles whose number differs, in a far form without words or parts. A separate question by id gives
  one building in full, for its page.
C. No tiles: the whole answer without `parts`, paced as now.
Recommended: B, with the 64-cell (512 m) tiles that worn paths already use, a tile chosen by the
footprint's centre, and nothing asked for when zoomed far out. Reason: a derived number cannot miss
a field it hashes, needs no edit in civ-agents, keeps nothing in the world or the save, and costs
one pass over the buildings, which every snapshot already pays. Do the exact steps and C's flag
first: they are small, and may be enough for the first 50,000-person run. Snapshots keep the single
`buildings_rev`; no list of tiles is added to them.

### Can start now (as the reader had them)

- Step 1, one small builder: `Land::plot` by halves in civ-land/src/by_id.rs, used for every plot
  and building find in frames/buildings.rs, with the same bytes out
- Step 2: one gather per answer for what is kept by household or by building, and one expansion of a
  building instead of up to four; same bytes
- Step 3: the gap rule and the fire-from-homes rule look only at buildings nearby; same bytes. This
  is the worst case found (cubic)
- Step 4: hours already set out by hired reapers gathered once for GetFields, and offers looked up
  by household; same bytes. With it, or as its own web commit after B06, a Pace on syncFields like
  the buildings' one
- Do these one after another in one worktree: 1 to 3 all edit frames/buildings.rs

### Stale in the spec (as the reader had them)

- "Plots found by id": Land::field and Land::building already exist in civ-land/src/by_id.rs (commit
  3eaeb3b7, later than the spec), but there is no plot lookup. It is still to be added, in the same
  form.
- The spec's cost picture is too small. Besides the two plot finds a building in the main loop
  (frames/buildings.rs:624-628, 637-641), there are plot finds inside the rule checks (:218-230, and
  agents rules.rs:147-160), three "first building of this household" finds (gas about :875-880, road
  about :950-957, wires about :1045-1051), and two building finds a style name
  (frames/people.rs:1201-1225).
- "Parts when near": the web never reads `parts` (web/src/wire/messages.ts:4780-4856 decodes
  everything else). Only the Unreal client does (unreal/Source/TCE/BuildingAssembler.cpp:16-19).
- "Outline, height and state when far" is not enough for today's drawing: buildingMarks in
  web/src/buildings.ts also uses plot, roof outline, ridge, posts, door, stage, progress, leak,
  fire, walls and works.
- The spec's file list leaves out civ-land/src/by_id.rs, frames/people.rs, taste.rs, reapers.rs,
  civ-sim/src/lib.rs (field_hire_offers), civ-host protocol.rs and engine.rs, civ-schema/src/lib.rs
  and generated code, web messages.ts, client.ts, buildings.ts, fields.ts, and the e2e specs that
  read map().roofs and map().buildings.
- "Waits for L08 and B21": true of the web half only. L08's design became people asked for by query
  (wave-d-prep.md:1179-1548), so there is no view kept per connection on the host to hang tiles on.
  The L08a part already paces buildings (web/src/pace.ts, main.ts:180); fields are not paced.
- "Fields and worn paths follow the same way": paths already travel as 64-cell tiles and change only
  at the monthly survey and on load (civ-sim/src/lib.rs:1339, 2294); their trails are world-wide
  lines that cross tiles. Field words change daily (days to ripe, water), so every field tile is new
  every day: tiles help fields by view, not by skipping what is unchanged.
- "A revision a tile is raised where something changes": see the decision. `buildings_rev` itself is
  derived, not raised (frames/buildings.rs:31-96).
- Proof "a tile costs the same in a world of 1,000 and 10,000": true of buildings expanded and
  encoded, not of all work, since one light pass over every building remains unless a tile index is
  kept in the host. Restate it as a count.
- The wire is 1.124 (civ-schema/src/lib.rs:58) and B06's branch takes 1.125, so L09's number cannot
  be fixed yet.
- Not in the spec: `buildings_rev` does not cover several things the answer says (current hookups,
  telegraph queue, lets, records, stores, the household's name or settlement, laws). They are
  refreshed only by the daily term or by some other change.

### Steps (as the reader had them)

- 1. (exact) Add `Land::plot` and `plot_at` beside `building` in by_id.rs, with its test. Use it for
  the four plot finds in frames/buildings.rs, and `land.building(id)` in building_name,
  building_name_from and crossing_of. Plot ids are given out and pushed in order, and removed only
  by an order-keeping retain (population/plans.rs:901); the whole-list fallback covers anything
  else.
- 2. (exact) Gather once per answer: household to its first building, building to its fire,
  connection, hookup, records and lets, and firm by id. Expand each building once and pass the shape
  to kept_by_household, status and stored. Population already keeps expansions
  (population.rs:3795-3808): a read-only getter, falling back to expanding, avoids most of the rest.
- 3. (exact) For LeastGap and FireFromHomes, look up neighbours in a grid of plot boxes built once
  per answer, only if a law of that kind is in force. Keep the rule's own distance test and order,
  so the words are the same.
- 4. (exact) fields_response: gather the hired hours once (`reap_offer_with` exists for it) instead
  of once a household, and look offers up by household instead of scanning. Web: a Pace on
  syncFields.
- 5. (wire) GetBuildings gains `without_parts`, default false, so Unreal and older clients get the
  same bytes. The web sets it.
- 6. (wire) GetBuilding {id}: one building in full. The building page, the followed building and the
  fire tool use it, so they work for a building out of view. Add it to only_reads.
- 7. (wire) GetBuildingTiles {x0, y0, width, height, known tile numbers}: the far form, only for
  tiles whose number differs, plus the numbers of all tiles in the rectangle. The number is a hash
  of what the far form shows, one pass over buildings. The old whole-world question stays.
- 8. (web) Ask for visible tiles with a margin, after the pattern of updateDetail, fetchTile and
  evictTiles in view.ts. One Graphics a tile. Below a set zoom ask for nothing and show settlement
  markers. Keep debugState's meanings, or change its e2e users in the same commit.
- 9. (wire and web) Fields by the same tiles, with the day in the number.
- Deepen later: paths by tile (the whole answer would pass the 64 MiB limit near 8,192 cells; the
  largest map today is 2,048), a tile index kept in the host's `Kept`, encoding off the engine
  thread, parts by tile for Unreal, plans and land maps by tile, and the other linear plot scans
  (frames/plans.rs:40, 90, 142; frames/land.rs:46, 98; dashboard.rs:2081, 2112).

### Touchpoints (as the reader had them)

- /home/user/tce-mig/kernel/crates/civ-land/src/by_id.rs: add plot_at and plot (step 1)
- /home/user/tce-mig/kernel/crates/civ-sim/src/frames/buildings.rs: buildings_rev :31-96,
  rules_kept_by about :202-320, status about :340-460, kept_by_household :413-440,
  buildings_response :496-785, records, gas, road and wire words about :800-1080
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/rules.rs: near_another :147-160,
  near_others_homes :181-195 (laws1 and b06 do not list this file)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/taste.rs: crossing_of :91-104
- /home/user/tce-mig/kernel/crates/civ-sim/src/frames/people.rs: building_name, building_name_from
  :1201-1225
- /home/user/tce-mig/kernel/crates/civ-agents/src/population.rs: expansions :902, expansion_of
  :3795-3808. b06, laws1 and l05a all work close to this file, so add only a getter, or leave it out
- /home/user/tce-mig/kernel/crates/civ-sim/src/frames/fields.rs: fields_rev :19-39, fields_response
  :178-260; /home/user/tce-mig/kernel/crates/civ-sim/src/lib.rs: field_hire_offers :1797-1827;
  /home/user/tce-mig/kernel/crates/civ-agents/src/population/reapers.rs: reap_offer :221-226,
  hired_hours_set_out :502-567
- /home/user/tce-mig/kernel/crates/civ-host/src/protocol.rs: Request :26 and :228-232, only_reads
  :328-376, decode about :835, snapshot revs :1150-1154;
  /home/user/tce-mig/kernel/crates/civ-host/src/engine.rs: routes :581-593 (steps 5 to 9, after B06)
- tce_wire.fbs in /home/user/tce-mig: GetFields :794, GetBuildings :797 (both empty tables, so
  fields can be added), QueryBody :933, BuildingInfo :1559-1681, ResponseBody :3456; generated code;
  /home/user/tce-mig/kernel/crates/civ-schema/src/lib.rs:58
- /home/user/tce-mig/web/src/main.ts: syncFields :137-166, buildingsPace :180, shownBuildings and
  buildingPage :183-194, syncBuildings :234-298; /home/user/tce-mig/web/src/map/view.ts: setFields
  :527, updateDetail :1541-1583, setBuildings :943, debugState :1676-1690;
  /home/user/tce-mig/web/src/net/client.ts:269 and :470;
  /home/user/tce-mig/web/src/wire/messages.ts:4780-4856
- /home/user/tce-mig/web/e2e: building, fire, people, progress, shake, page-states and m3b-demo
  specs read map().roofs, buildings, roofed or fields
- Places that write to a building, for whoever still wants to raise by hand: population.rs:5400,
  10413, 10525, 10568, 11017; raising.rs:338, 481; plans.rs:900; made_of.rs:793, 913; loads.rs:348,
  735; fire.rs:934, 1104, 1769, 2227; quakes.rs:171; firm.rs:321; life.rs:1326, 1353;
  civ-sim/src/lib.rs:1747; floods in civ-land/src/lib.rs:915-918

### Risks (as the reader had them)

- What one answer costs today, read from the code. With no gap rule and no copied style: about two
  and a half times the square of the buildings in list steps, so of the order of 250 million steps
  at 10,000 buildings, on the engine thread. With a least-gap law in force: up to the cube (each
  building, against every other, each finding a plot by scanning), so about 500 million steps at
  1,000 buildings and 500 billion at 10,000. A viewer could stop such a world. All arithmetic, not
  timed.
- Bytes: a hut has 46 to 126 parts, 96 at a 3 m radius (civ-grammar/src/lib.rs:934-1050), so by my
  count 5 to 6 KB a hut, most of it parts nobody on the web reads. 10,000 homes come to 50 to 60 MB,
  against a 64 MiB limit. The host's encode does not check that limit
  (commons-wire/src/lib.rs:385-395), while the page drops a larger frame as malformed
  (envelope.ts:136), so buildings would stop updating with only a console error and a request that
  times out.
- Changes easy to miss if numbers were raised by hand, because no building is written: a fire
  starting, moving a stage or ending; gas and current lit until an hour; the telegraph queue; lets;
  records; stores; the eldest dying, which renames the home; a household moving settlement; a law
  passed or ended; a followed building renamed or gone in another tile; a household's first building
  changing in another tile; machines bought; road rounds; loading a save.
- The same words are the danger for a derived number. The far form must leave out whatever its hash
  does not cover. Fire and stage belong in both; words belong only in the by-id answer, asked again
  while its page is open.
- Facts shared by a household (stored goods split over its rooms, the first building) must be worked
  out over all its buildings even when only one tile is sent, or a home and its granary in two tiles
  will disagree with the whole answer.
- A new question missing from only_reads counts as a command and renews every kept page number
  (engine.rs:456-470).
- A page showing the whole map at first (view.ts fit) would ask for every tile at once, which is no
  better than today; the far-out rule must land with the tiles.
- Everything answered on the engine thread still waits for a long midnight. L09 does not change
  that.
- Late answers after a new world or a load must be dropped by world, as buildingsKey does today.

### Proofs (as the reader had them)

- Step 1: a test like by_id's own that counts looks: a plot among 10,000 is found in a few dozen
  looks, and still found when the list is out of order. No `plots.iter().find` or
  `plots.iter().rev().find` is left in frames/buildings.rs.
- Steps 1 to 3: keep the old slow path as a test-only reference and compare whole payload bytes on
  lived worlds, among them one with a least-gap and a fire-from-homes law in force, copied styles, a
  burning building, gas, current and telegraph. The scenes in tests/fire.rs, gas.rs, wires.rs,
  telegraph.rs, rules.rs and style.rs hold such worlds.
- Step 2: a counter of expansions reads at most one a building an answer; today it reads up to four
  a finished roofed one.
- Step 3: with a gap law, plot looks at 1,000 and 4,000 made-up buildings of the same density grow
  about fourfold, not sixty-fourfold.
- Step 4: the bytes of fields_response are the same with several hiring households, and the gather
  runs once an answer.
- Step 5: without the flag the bytes equal today's; with it parts are empty and every other field is
  equal.
- Step 7: all tiles together list each building exactly once, with the same far fields as the whole
  answer. Raising one wall changes exactly one tile's number. So do a ruin and a covering burnt or
  replaced: today nothing says which tile. With known numbers up to date, no building is sent.
- Step 7: buildings expanded and encoded for one tile are the same number in a world of 1,000 and of
  10,000.
- Step 7: a household with a home in one tile and a granary in another: each shows what the whole
  answer shows.
- Step 8, web tests: no request when far out, none when nothing in view changed; a building out of
  view still opens its page.
- All steps: a world lived with a viewer asking and one without have equal digests.

### What held under attack

- Plots by id can land now. Every push allocates the plot's id just before pushing
  (population.rs:5381-5382, raising.rs:327-328, civ-sim/src/lib.rs:1712-1713), both removals keep
  order, a load keeps the saved order (persist/agents.rs:9345-9349), and `at` falls back to the
  whole list (by_id.rs:14-27). No L08, B21, wire or save is needed.
- There is no Land::plot today, only field and building (by_id.rs:30-52). The four linear plot finds
  are at frames/buildings.rs:218-223, 224-230, 624-629 and 637-642.
- A finished building is expanded four times an answer: room_of in kept_by_household (:418), the
  main loop (:509), stage_needs in status, worked out before the finished check (:330-333;
  build.rs:416-417), and room_of in stored (:454).
- None of b06, laws1, l05a or b11a has frames/buildings.rs, frames/fields.rs, frames/paths.rs or
  by_id.rs among its changed files, committed or not, when I looked. B06's branch sets wire 1.125
  and changes main.ts, net/messages.ts, engine.rs and protocol.rs.
- The web never reads `parts`, and the Unreal client asks with an empty GetBuildings
  (ObserverMode.cpp:211), so a flag that defaults to false leaves it as it is.
- The 64 MiB trap is real. The host's encode checks only for a 32-bit length
  (commons-wire/src/lib.rs:391-394). The page throws above 64 MiB (web/src/wire/envelope.ts:136-138)
  and logs a dropped malformed frame (net/client.ts:113-115), and the request stays open for 120 s
  (client.ts:48). A hut has 5n+1 parts for n posts (civ-grammar/src/lib.rs:971-1055), 96 at 3 m, so
  about 5 KB, and 10,000 huts is close to the limit.
- buildings_rev is derived, not raised, carries the day, and does not cover hookups, lets, records
  or stores (frames/buildings.rs:31-96).
- A question missing from only_reads counts as a command and renews the kept page numbers
  (engine.rs:458-464; protocol.rs:325-328).
- fields_response gathers the hired hands again for each hiring household and scans the offers for
  each field (reapers.rs:221-226, 502-504; fields.rs:201-204). reap_offer_with already takes a
  gathered list. syncFields has no pace, while the buildings do (main.ts:140-167, 180).
- Paths already travel in 64-cell tiles (civ-land/src/paths.rs:27; frames/paths.rs:22-36) and are
  surveyed monthly and on loading a world without a kept view (civ-sim/src/lib.rs:1337-1340, 2294).

### Not checked

- Nothing was built, run or timed. Every cost and byte count is arithmetic from the code.
- Part counts of longhouses, halls and workshops, and how long one expansion takes.
- How many buildings a world of 50,000 people really has; 10,000 was assumed.
- wave-c, wave-e, wave-f, wave-g, mill-and-scale and what-machines-cost were searched for file
  ownership and L09 mentions, not read in full. L08 in wave-d and B21 in wave-b were read in full.
- The running builders' uncommitted work beyond their changed-file lists, and the many older agent
  worktrees.
- Whether fires, records and closed firms are ever dropped from their lists, which decides how those
  scans grow over a long world.
- Every caller that changes a field, one by one.
- What drawing 10,000 buildings costs in PixiJS, and the Unreal client beyond BuildingAssembler.cpp
  and ObserverMode.cpp.
- Whether the cached expansions in Population always match the building's present design;
  made_of.rs:804 and :925 and plans.rs:903 clear them, but other changes of design were not traced.
  Test this before using the getter.
- The e2e specs were searched, not read.

## L13. Places lived side by side: what one place does in another

### The sceptic's verdict (stands over the rest)

Measuring first, and building no pool before L06, B08 and B12, is right. I would choose otherwise on
what follows: make B the plan, with each batch's route searches also done on workers, and keep A,
the lending of whole places, for later, only if B misses the gate.

Why B first. In the exact mode a watched world uses, weighing was about 70 % of a household day and
routes about 12 % more. Both can be pure reads, so the possible gain is about 3.5 times on 8 perfect
workers, not 1.6 to 1.8. At 60 % efficiency it is nearer 2.4 times (0.82 of the work on 4.8
effective workers gives about 2.9; waiting inside batches will take more). B parts no books, leases
no ids, sends no messages, and leaves the watched place, saves and snapshots whole. Its preparation
(weighing writes nothing, indexes built beforehand, routes found by shared reference) is needed for
A anyway, so little is wasted. It is the coarser and cheaper answer the owner asks for.

What would go wrong with A. A dozen or more shared books must each be parted and put back: money,
credit, knowledge, polity stores, chronicle, incidents, sickness, ties, wear. Any one missed fails
quietly, as a look-up that finds nobody or a number used twice, and equal digests across worker
counts will not show it. The watched place has to go on living while its neighbours are away. One
large town gains nothing. Every slice that touches the household day afterwards must keep the
parting right.

What could go wrong with B. It is still a declared change of order between places, needing the ADR
amendment and paired runs. The figures come from one town of 10,000 before later cuts. If the serial
part of living grows as worlds age, B may fall short of a million at 1x, and then A is needed. B
also gives least where few places remain in a batch.

The gate I would set, in seconds and not a ratio: a million people in at most 720 s of wall time a
day on 8 workers, serial midnight included, on an ordinary day, a review day and a day after a
survey, in exact mode, in a lived-in world with places of unequal size. If a million cannot be
benched, scale from 200,000 and say so. First read the weighing, route and remaining shares at about
3,000 people a place with the existing bench. If weighing and routes together are under about 70 %,
B cannot reach it and the choice should be reopened.

Rules for other builders now: keep the proposed set, and fold in two more without lengthening it.
Weighing and searches take a shared reference and write nothing. No household day asks a question of
the whole world, such as 'first anywhere' or 'next number', except through one named function that
can later become a message; money moves only through transfer. These cost little today and serve
both plans.

### What the reader had wrong

- Weighing is 41-46 % (or 51 %) of a household day, so spreading weighing alone (B) is worth only
  1.6 to 1.8 times. **In the code:** For a watched world the relevant share is higher. Speeds of 1x
  to 10x run in Detailed mode, where the approximations are NONE
  (kernel/crates/civ-sim/src/lib.rs:78-93). The 51.2 % was read with approximations on, which is
  Max's setting. With --exact, the same 10,000-person town spent 5.73 of 8.21 s weighing, 69.8 %
  (PROJECT_PLAN.md:20205; also noted in decisions/0032-resolution-per-settlement.md). That is about
  2.6 times on 8 perfect workers, by my arithmetic. Caveats: these are readings of 2026-12-05, one
  town, and later serial cuts (PROJECT_PLAN.md:20207) have moved the shares. I found no reading at
  3,000 people a place. I could not tell whether the 41-46 % at 400 people was taken with --exact
  (PROJECT_PLAN.md:20060).
- B can spread weighing and nothing else, so it needs weighing above about 76 % to reach 3 times.
  **In the code:** Route searches are the largest part of living and can also be spread. They were
  1.01 of 4.99 s (20.3 %) on a steady day and 4.96 of 10.6 s (47 %) after a survey, with every pair
  new (PROJECT_PLAN.md:20205). A search reads the pair of cells, the surveyed wear and the
  landmarks. Population::route_read_only(&self, ..) already finds one by shared reference
  (kernel/crates/civ-agents/src/population.rs, about 8040-8108). A batch's routes can be found on
  workers after weighing and before applying. With --exact that puts roughly 0.70 + 0.12 = 0.82 of
  the day on workers, about 3.5 times on 8 perfect workers. This is my arithmetic from one town. It
  assumes route seconds are the same in both modes, and nothing was run.
- Go at 2 times or more over the whole day. **In the code:** That gate can pass while the slice
  misses its aim. A million people at 2 ms a person-day is 2,000 CPU seconds, against an 825 s
  window (22 hours of a 900 s day at 1x), so household days alone need 2.4 times. Keeping room to
  catch up means a day under 720 s (docs/briefs/live-scale.md section 9), about 2.8 times, before
  the serial midnight is added. The 60 % efficiency on 8 workers 'has never been measured' (same
  section). Gate on wall seconds a day with the serial part included, not on a ratio.
- discover is safe already, because it is the person's own. **In the code:** Only its draw is keyed
  to the person. It writes the shared trying and knowledge records, reads the whole world's
  knowledge to decide 'first anywhere', and writes that into a chronicle entry
  (kernel/crates/civ-agents/src/population/knowledge.rs:395-470 and find_kind about 540). Two lent
  places could each claim the world's first finding. This needs a message or a settling step on
  return.
- Weighing writes only see_ground and the wants, so moving those out lets weighing take a shared
  reference. **In the code:** There are other writes. self.ovens.weighed(..) at
  kernel/crates/civ-agents/src/population.rs:7349-7351 changes the oven counts, which ovens_day
  reads at midnight (11038-11060). Weighing also inserts household views (7353-7355) and builds
  indexes lazily (5592-5593, 5668-5689). The confirmed ones are see_ground
  (population/plans.rs:98-121, called at population.rs:4035) and the wants (population.rs:6383,
  6467, 6784). A step that moves only those two would still need a mutable Population.
- Leased ids are safe if they only ever grow, and Ideologies.seen is the one trap. **In the code:**
  Fields and buildings are also found by halving, on the stated ground that ids only go up
  (kernel/crates/civ-land/src/by_id.rs:1-22). When the order is broken, the look-up reads the whole
  list. Id blocks handed back beside ids taken meanwhile by the watched place would break it.
  Results would stay right while every look-up became a scan of the world. Nothing would fail; only
  the bench would show it.
- The list of numbers a household day hands out is complete, with 19 last-id-plus-one places. **In
  the code:** It omits credit.next, taken in owe_wages for an unpaid wage
  (kernel/crates/civ-agents/src/population/credit.rs:540-590). My count of last-id-plus-one sites
  under population/ is 20, including founding.rs:577, which is written as map_or(0) + 1. Sickness
  episodes and outbreaks are also numbered by length plus one
  (kernel/crates/civ-agents/src/sickness.rs, add and join_outbreak). I did not trace whether a
  household day reaches those.
- The caches are sound only if each gives the same answer whether kept or not, household views among
  them. **In the code:** The kept household view does not give the same answer. With approximations
  on, plans made first and thrown away changed 16 sections; with --exact, none
  (PROJECT_PLAN.md:20060). Also, one trade, gift, hire or taking clears every household's view in
  the world unless views_by_party is on (population.rs about 9120-9140), so one place's sale changes
  how another place weighs. This concerns Accelerated mode only. Kept views must therefore be per
  place, or off, while places are lived side by side.
- B11a's branch shows no commits. **In the code:** Out of date. claude/one-shift-one-machine now has
  f5a301ce, 'Count a crew machine's hours and wear once a shift'. Check its lines before relying on
  the touchpoints.

### Left out, and would sink it

- Money. The census does not part it. Coin and notes sit in one world-wide Coinage and one notes
  book (kernel/crates/civ-agents/src/coin.rs:74-81), and a sale inside one place changes them,
  including forged notes found (population/transfer.rs:480-660). Holders include polities, factions,
  firms and dues (50-73). Plan A must part purses by holder and bring everything else back as
  messages, or money is created or lost.
- The place being watched. Under A the engine thread must keep living the Detailed place while
  others are lent out. Its people can walk to, hire from or meet people whose rows are away.
  Snapshots, observer commands and saves need those rows too. Nothing says what they read. This
  matters most, since a watched world is the owner's normal case.
- Silent absence. A lent place that looks up someone elsewhere gets None and the code carries on.
  Digests at 1, 2, 4 and 8 workers would all agree on the same wrong answer. The proof must count
  crossings (hired field work, takings, aid, polls, hearing) against the serial build and fail when
  a kind falls to nothing. A debug check on any look-up outside the lent place would catch the rest.
- Built, and changing nothing. Household living is off by default (docs/briefs/live-scale.md:95-96;
  L06's text in live-scale-slices.md about 131). L13 could land with green digests and make no
  watched world faster until that is switched on. State this at landing.
- One large town gains nothing from A, because a place is lived on one worker, and a large town
  beside hamlets sets the finish time. The bench must include uneven places, not only equal ones. B
  with one person from each place has the same weakness once only the largest place is left.
- Threads inside threads. Landmark building already uses available_parallelism and thread::scope
  (kernel/crates/civ-world/src/nav.rs about 1341-1360, 1570). Called from eight workers it would
  start many more threads. It should be built once before the fan-out. On the day after a survey
  routes were 47 % of the household day, so the gate must cover that day as well as an ordinary one
  and a review day.
- Batch size under B must be a fixed rule of the world, never the number of workers, or results
  would depend on the machine. Batches also wait for their slowest weighing, so efficiency must be
  measured and not assumed to be 60 %.
- Evidence on order already exists and was not cited: living households in reversed order for thirty
  days changed 19 sections on the first day but time use by at most a few per cent
  (PROJECT_PLAN.md:20060). It is the cheapest base for the ADR amendment, though it reversed
  households, not places.
- Polls do cross places, which the census left unchecked: a person of any settlement of the polity
  may poll for their own district if they have heard (population/elections.rs:864-905, 1096-1113).
- Whole-world walks that every worker would repeat: firms in find_deal and best_job, people in
  crewed and take_from, fields in the landholder test. They are safe to read but grow with the
  world, so at a million they eat the gain. Indexes should come first; they help with one thread
  too.
- Not checked: nothing was built or run. I did not read the wave prep briefs in full (parts of waves
  d and e only), nor trace sickness numbering from a household day, id use in digging.rs and
  trains.rs, or numbering of ties and claims. Current shares at 3,000 people a place and in an aged
  world are unmeasured.

### State (as the reader had it)

The census is ready to record. The build is not ready: L13 waits for L06 (only its laps and indexes
are in), L10 and B12, and its million-person bench waits for L15. L04 is built. The census rests on
the reaches of the household day I traced (resolution.rs, `decide`, `take_up`, `start_walk`,
`end_step` and what they call). It is not proved complete, so step 2 below is a counting test that
checks it.

### Decision (as the reader had it)

Which way to use several cores, and when to choose.
A. Lend places: each place's rows go to a worker, the ground stays shared, effects on others are
  messages. It spreads weighing AND living.
B. Fallback: weigh one person from each of several places at once, apply on one thread. It spreads
  weighing only.
C. Neither: stop at L06's spread day on one core.
RECOMMENDED: keep A as the plan and B as the fallback, but measure weighing's share now, before any
lending code.
Why (arithmetic, from ADR-0032's measured shares): with 8 workers and no overhead, B gives
1/(1-w+w/8). Weighing was 41-46 % of a household day in places of 400 (1.6-1.7 times), 51 % on a
steady day with the approximations on (1.8), 59-66 % at 10,000 (2.1-2.4) and 70 % with --exact
(2.6). B needs w above 57 % to reach 2 times and above 76 % to reach 3. An aged million at 2 ms a
day is 2,000 CPU s against about 825 s a day at 1x, so 2.4 times: B only just reaches that in the
best case. A has no such ceiling on household days while places are many and alike.
Change A in two ways. (1) Do not lend a small Land with its own ground: `wear` and `flood_depths`
(civ-land lib.rs:427, 492) cover the map. Lend fields, buildings and wells; read the ground in
common; send wear back as sums. (2) Inside a place keep today's strict order. ADR-0032 found that
planning a whole place from its morning state made members chase one need (gathering +67 %, hired
work +85 %). Both A and B can keep it.
If the laps show w above about 76 % in places of 3,000, build B first: it is cheaper, needs no
parted books and no messages. Neither helps one very large town: a place is one piece of work in
both.

### Can start now (as the reader had them)

- Read what is already measurable: the household-day laps of `bench_live` (resolution.rs:61-62;
  population.rs:5939, 6064, 6259) on a steady second or third day, for the share of weighing and
  living in places of about 3,000 and of 10,000. Needs no code, only a free machine. This one number
  decides between the two plans.
- Record this census and the eight rules in docs/briefs (wave I) and add them beside the slice rules
  in live-scale-slices.md. Also remove the doubled status paragraph there.
- Add missing notes to the ledger in population/ward.rs: polities' and factions' stores serve
  several places; enrolments, care calls and writings may join two places. Words only, but wait for
  B06, which edits that file.
- Not yet: firms found by id and by settlement (B11a and B08 hold firm.rs); anything in
  resolution.rs (B06 and LAWS1 are both editing it, then B29, then L06).

### Stale in the spec (as the reader had them)

- "Fallback ... at most about 3 times (estimated)" (live-scale-slices.md L13; live-scale.md:514-516)
  does not fit ADR-0032's own measurement: weighing 41-46 % at 400 people, 59-66 % at 10,000. On 8
  cores that is 1.6 to 2.4 times at best. Those shares are from 2026-12-04/05 and may have moved;
  PROJECT_PLAN.md:14261 on shows living at 11.5-12.5 of a 17.9-19.8 s midnight on a town's first
  day, which would leave weighing at most about 40 % that day.
- "Go or no-go after step 2: under 2 times on 8 free cores" cannot be measured then: step 2 runs on
  one thread and the threads come in step 3. It must be worked out from the time each place took, or
  the gate moved after a first thread test.
- "Lend a place out as a small Population and Land": Land holds whole-map lists (`wear`,
  `flood_depths`, `stocks`, `water`: civ-land/src/ward.rs:170, 178, 199, 205). A copy for each place
  is out of the question at 8,192 cells a side; the ground must be shared.
- "[Lending] leaves the decision code alone" (live-scale-slices.md, Decisions taken) is only partly
  true. Weighing reads other places (homes seen, employers, kin, carers) and world lists (firms,
  deposits, settlements, polities). A lent place needs a midnight copy of what it may see elsewhere,
  or those reads silently find nobody.
- The reason given for ADR-0032's refusal (too slow by 140 times, live-scale.md:517) is not the
  whole of it. Its 2026-12-04 amendment refused parallel PLANNING because lives changed when plans
  were made from the morning's state. The new amendment must answer that too.
- The list of known crossings (takings, water, trodden ground, gathering ground, numbers, firms
  walked) misses: paid field work, stores of polities and factions, study fees, care and calls,
  records copied for kin, ties, train seats, power and reaches, polity books, and incident numbers.
- "Never number a record by a list's length" is a rule, but `chronicle_push` still does
  (population.rs:2855; L10 mends it). A cousin is not named: the last entry's id plus one, at 19
  places in population/*.rs. A household day reaches one of them, the incident of a taking
  (crime.rs:555).
- "The world can be read from several threads at once" (live-scale.md:93) is true by type, but reads
  take locks: `offer_index`, `drops`, `home_grounds`, `water_trips`, `wants`, `want_banks`
  (population.rs:820, 867, 886, 892, 1200, 1203) and `hire_pools` (search.rs:72). `wants` is WRITTEN
  while weighing, so its order would depend on threads.
- The slice's file list leaves out market.rs, search.rs, reapers.rs, crime.rs, transfer.rs,
  sickness.rs, learning.rs, letters.rs and civ-land/src/lib.rs, where the crossings are.
- L04's "mixed" notes are 13 in Population and 1 in Land (`runs`). The ledger says itself that
  nothing checks there are no more.
- The status paragraph of live-scale-slices.md stands twice at the top, and the two differ.

### Steps (as the reader had them)

- 0. Measure, no code. Steady-day laps: weighing, living, water, closing and the midnight outside
  household days, at about 3,000 and at 10,000 a place, and in an aged save. Write w and what 8
  workers could give by each plan. If neither can reach 2 times, stop here.
- 1. Docs commit: the census, the eight rules, the corrected gate. Can be pushed now.
- 2. Test only: count, on one thread, every write a household day makes outside its own place, by
  kind (paid field work, takings, relief, faction aid, fees, care, ties, shared patch, spring,
  deposit, new ids, chronicle). Debug builds only, like the present work counters (counted.rs).
  Assert that no kind outside the list appears. After L06 has the file.
- 3. Exact: find a firm by id and by settlement, not by walking all (firm.rs:32, 36; market.rs
  find_deal from 1607; best_job from 1130; transfer.rs:56). With or after B08.
- 4. Exact: weighing writes no truth and no log. `see_ground` out of `site_today`
  (population.rs:4035) and the wants noted by weighing become part of the weighing's result, written
  when it is taken up. The ledger's kept answers may stay.
- 5. Exact, with L06's split: the flags of a day being lived (population.rs:916-939, and B06's
  `enacted_works`) become one value handed in for each place.
- 6. Exact in lives but a declared change of tie-breaks: a parked person's walk schedules no event
  (population.rs:8360, 8519; trains.rs:991) and takes its trip number from its own person and day,
  not `next_trip`.
- 7. ONLY IF step 0 favours lending. Part the books a household day writes, one book a commit, each
  exact: order (incidents, gleaned), word, contagion, wants. Leave a book nobody's day writes alone.
- 8. Behind a switch, one thread: places read each other as they stood at midnight, and effects on
  others wait as messages applied in place id order on B12's boundary. This is the declared change
  of lives; amend ADR-0032 here. Paired runs and Gate C.
- 9. Shared ground against an allowance and ids from leased blocks (mend `Ideologies.seen` first).
  Still one thread. GATE: cost of lending and returning, plus the speed worked out from each place's
  own time laid on 8 workers.
- 10. Threads, then a town's own reviews in its lent day. Design these only after the gate.
- IF step 0 favours the fallback: after 4, split `decide` into preparing (its place's caches, may
  write) and weighing (reads only); then weigh in fixed batches of one person a place on one thread;
  then on threads. No books parted, no messages.
- Deepen later: a town larger than a core can live (splitting one place), neighbouring places never
  lived at once so that they need no allowance, fair shares by need rather than by last use.

### Touchpoints (as the reader had them)

- All paths are under /home/user/tce-mig/kernel/crates/civ-agents/src unless another crate is named.
- SAFE ALREADY, own person: draws use the person's own counter (population.rs:1865) or a key of
  seed, purpose, person and time (population/ties.rs in keep_company, population/crime.rs in
  take_from, population/knowledge.rs in discover). Needs, sleep, skills:
  population/resolution.rs:730-775, 1075-1097.
- SAFE ALREADY, own place: neighbours asked for food (population.rs:5458), household sellers
  (market.rs:1607 on), workshop jobs (firm.rs:1144, same settlement only), hearth company
  (resolution.rs:1040-1045), held crews and learning beside a knower once each place has its own set
  (firm.rs:399; knowledge.rs credit_alongside).
- SAFE ALREADY, sums nobody's rule reads while living: time_use, margins, water_draws, transfers
  counted by channel. Keep one set a place and add them up.
- SAFE ALREADY, never taken: journeys to another place (resolution.rs:154-165 NOT_TAKEN), so away
  purchases, consignments (market.rs:2268) and visits do not occur. B12 will change this, and brings
  the message boundary.
- MESSAGE, about people elsewhere: ties and regard on both sides (ties.rs note_between); care given
  and exposure caught (sickness.rs:581, 1282); a call left at a carer's door (sickness.rs:970);
  study fees (learning.rs pay_study_fee); a record copied for kin (letters.rs:126-158).
- MESSAGE, a polity's books when it holds several places: ground issues seen (plans.rs:98), closings
  broken (polity.rs:2974), hours given to common work (`work_given`, crossings.rs crossing_work),
  votes and those present (elections.rs:1050).
- MESSAGE, logs and worn ground: chronicle (population.rs:2845), use of sources and patches
  (population.rs:9813), disease left on ground or at another's home (contagion.rs:192), wear
  (civ-land/src/paths.rs:360) and ways walked (civ-land/src/ways.rs:356), first lamp lit
  (population.rs:9521), hours toward a crossing.
- MESSAGE WITH A CLAIM, two places contend for one thing: paid field work for a household elsewhere
  moves its grain and its field's work (search.rs:277-345 finds it; reapers.rs hired_reaping does
  it); takings from homes seen elsewhere (crime.rs:147-150 finds, 451 on does: it needs to know who
  is awake there, and walks every person in the world). The claim must be settled where the goods
  are.
- ALLOWANCE, ground: wild stocks by patch (population.rs:8618; civ-land/src/lib.rs:2007); gathering
  walks up to 120 minutes, digging 60, while hearths are 3 km apart. Deposits (population.rs:8690);
  ground marked for fields and homes (population.rs:7658, 5316).
- ALLOWANCE, water and power: springs (population.rs:9538, 9659), wells (wells.rs drew_from_well),
  reaches and wheels (drive.rs session_at, settle_session).
- ALLOWANCE, common goods: a polity's store (polity.rs:6974) and a faction's (faction.rs:786), seats
  and fuel on a train (trains.rs:904, 999).
- ONE THREAD OR LEASED, numbers: permanent ids (population.rs:5381, 7658; firm.rs:271;
  letters.rs:152); trip numbers (population.rs:8342; trains.rs:975); incident numbers
  (crime.rs:555); chronicle numbers (population.rs:2855); `Ideologies.seen` needs ids only to grow
  (population/ideology.rs:30-35, 86).
- ONE THREAD, order: scheduler tie-breaks from one stream (civ-core/src/scheduler.rs, schedule),
  reached by a parked person's walk (population.rs:8360, 8519); position in Land's and Population's
  lists.
- ONE THREAD OR ONE EACH, caches: routes and landmarks (population.rs:8113, 3183), offer index
  (820), found plots (867, 886), water trips (892: the day's first read walks every person),
  expected yields for the whole map (3144), field and hired-hand indexes (5594-5595), hire pools
  (search.rs:72), household views (3068). Sound only if each gives the same answer whether kept or
  not.
- READ ELSEWHERE while weighing, so a lent place needs them as they stood at midnight: stores and
  elders of homes seen (crime.rs:147-175), employers elsewhere (search.rs), kin and carers elsewhere
  (sickness.rs tend_facts, care_call_facts), a teacher's home (learning.rs study_facts), all
  settlements when a walk ends (places.rs:292), deposits (deposits.rs look_for_deposits).
- THE MIDNIGHT stays on one thread for now: weather and land, `on_day`, then the household days last
  (civ-sim/src/lib.rs:2182-2272). On a review day of 20,005 people the household days were 12.8-13.9
  of 21.9-22.0 CPU s, so over a third was outside them (PROJECT_PLAN.md, a shorter midnight).
- Lines given as "on", or by function name only, were read but the exact line was not fixed. Find by
  name: four builders are moving these files.

### Risks (as the reader had them)

- Building it too early: breadth waves edit exactly these files. Until L06, B08 and B12 are in, only
  docs, counts and exact look-ups are worth doing.
- Lives change. Places reading each other as at midnight is a real change of order. It is small if
  crossings are few, which nobody has counted. Gate C does not pass today (live-scale.md:686), so
  "no row worse" needs a baseline first.
- Reads that quietly find nobody: a lent place without its kin, carers or employers elsewhere would
  run and look healthy. The midnight copy must fail loudly for a person it lacks.
- Goods made or lost at the boundary: two places promised one patch, spring or store. An allowance
  must sum to no more than what is there, and unused shares must return.
- Order hidden in locks: a value kept behind a Mutex and written while weighing makes results depend
  on threads and may still pass a short test.
- The serial part. With over a third of a review day outside household days, 8 workers give about 2
  times on that day even if household days were perfectly shared. Step 4 of the slice, or L06's
  spreading of reviews, is needed for more.
- One large town bounds both plans. The figures assume about 320 places of 3,100.
- Caches rebuilt for every lent day could eat the gain; travel fields are large. The gate must
  include them.
- No machine for the gate: the 4-core container is shared, and I found no measured 8-core machine
  named in the slice beyond the target PC.

### Proofs (as the reader had them)

- GO OR NO-GO should measure, in this order: (a) weighing and living as shares of a steady household
  day, at 3,000 and 10,000 people, young and aged; (b) crossings a day by kind, and the share of
  people touched; (c) seconds outside household days, on ordinary and review days; (d) lending,
  returning and rebuilding caches as a share of a place's day; (e) speed on 8 workers worked out
  from each place's own time, dearest first, plus the serial part. Go at 2 times or more over the
  WHOLE day, not over household days alone; then confirm with real threads.
- Crossings test: two places set 1 km apart with one hungry household that has seen the other's
  homes, one field short of hands and one shared patch. It must count at least one of each kind. It
  fails if a kind is unlisted. Today no such count exists.
- Firm look-up: with four times the world's workshops elsewhere, a household day looks at no more
  firms. Fails on today's walk of every firm.
- Weighing writes nothing: weigh everyone once and throw it away; every save section's digest is
  unchanged, a polity's issues seen and the wants included. ADR-0032's probe did this with
  approximations off; repeat it with someone who finds no ground for a home, which reaches
  `see_ground` (population.rs:4035).
- Parked walks: a household-resolved day leaves the scheduler's pending events and its tie-break
  stream as they were. Fails today, since start_walk schedules a step.
- Order of places: with the switch on, living the places in reverse gives an equal digest. This is
  the strongest one-thread test for hidden crossings, and it fails without messages, allowances and
  leased ids. Do it before any thread.
- Conservation: goods, money, people and each shared patch and spring balance to the ledger with two
  places drawing on one spring that holds one load.
- Threads: equal digests at 1, 2, 4 and 8 workers over thirty days on three worlds, one with a saved
  and loaded middle.

### What held under attack

- Within a place the day is a strict order: each member is weighed, eats and lives their blocks
  before the next is weighed (kernel/crates/civ-agents/src/population/resolution.rs:686-1073, enact
  1190-1275). So one place cannot simply weigh everyone at once. The recorded trial of day-start
  plans moved lives by tens of per cent (PROJECT_PLAN.md:20060).
- Visits, away purchases and other journeys are on the NOT_TAKEN list (resolution.rs:154-165), so
  today's household day does not live them. B12 will change that.
- Household sellers and workshop jobs are sought in the person's own settlement
  (population/market.rs:1607-1690; population/firm.rs:1125-1150), though both walk the world's whole
  list of firms to find them.
- Hired field work does cross places: the hire pool takes employers within the walk, whatever their
  settlement (population/search.rs:265-343).
- Takings cross places: homes elsewhere are read, everyone in the world is walked for witnesses, and
  incidents are numbered last plus one (population/crime.rs:115-178, 451-700, number at 555).
- The chronicle is numbered by its length (population.rs:2855), so it must be renumbered on return.
- Parked people's walks still take next_trip and schedule a step end and passes (population.rs about
  8340-8362; population/bottlenecks.rs:103-136), which moves the shared event queue.
- see_ground writes the polity's record while weighing (population/plans.rs:98-121, from
  population.rs:4035).
- Wear and flood depths are single whole-map records (kernel/crates/civ-land/src/lib.rs:427, 492),
  so ground must be shared and its changes returned; it cannot be cut out by place.
- Wear added by walking depends on order: w += alpha * (1 - w) (civ-land/src/paths.rs, walk).
  Summing workers' amounts would not give the serial answer; walks must be replayed in a fixed
  order.
- Held crews and learning are taken and emptied after each settlement (population/firm.rs:396-428),
  so they part cleanly by place.
- The midnight order is as told, with household days late in the Day cadence and the pending drain
  and mesh refresh after them (kernel/crates/civ-sim/src/lib.rs about 2182-2272).
- Step 0 needs no code: civ-host/examples/bench_live.rs has the places, towns and aged workloads and
  --detailed all|none|one. It runs at paced speeds, so it reads exact mode. aged needs a saved world
  of year 3 or later.
- B06's branch does add enacted_works to Population, and the status paragraph in
  live-scale-slices.md is doubled with differing text.

### Not checked

- Nothing was built, run, benched or tested. All speeds of 8 workers are arithmetic from figures in
  ADR-0032, wave-e-prep.md and PROJECT_PLAN.md.
- Weighing's present share. The newest split I found is from 2026-12-05, before the scans were
  removed; the plan's later table gives living, not weighing.
- How often any crossing happens. No count exists, so "few" is a guess.
- Completeness. I followed the calls I found from the household day; I did not read every helper,
  the generated content or all of the 321 classed fields. In particular I did not trace
  digging.rs:284 and 466 or trains.rs:368 (new ids) back to a household day.
- Whether those of an outlying place can attend or vote at a polity's seat inside a household day:
  `admits` and `poll_facts` were not read.
- The midnight reviews in `on_day` were listed by name (population.rs from about 11100), not read,
  so I cannot say which of them could go into a lent day.
- wave-d-prep.md 740-1180 (B12) and wave-h-prep.md were read only in parts.
- The builders' branches: I read the committed diffs of B06 and LAWS1 in the main people files, and
  only the file list of L05a. B11a's branch showed no commits of its own. Uncommitted work was not
  looked at.
- Memory and time of lending, and the size of the caches a place would carry.
- Whether a free 8-core machine is available.

## L14. Piecewise saves, slimmer and folded records

### The sceptic's verdict (stands over the rest)

I would not put this choice to the owner now, and I would not recommend B as written.

**What goes wrong with B**
- The scout's own result after the cheap cuts is 27-37 GB, already past 32.
- That leaves out 4-19 GB more during a save and 1-3.6 GB more each year. B would be agreed and then
  broken at the first save, or within a few years.
- The headline figure is not sound. The 18 GB base holds a detailed first day of receipts, and the
  20-24 GB on top belongs to a world the plan does not make and could not save.
- Nothing before the end of the arc depends on the answer. The slices page says only L14 needs it.

**What I would choose**
- Keep the target already written: aim for 16 GB, never above 32. State that the ceiling includes a
  save in progress.
- Treat growth as its own limit, so much a year and no more, because any fixed ceiling is only a
  date in a world that never stops.
- Ask the owner once, later, with a measured figure: 20,000 people begun by household, with receipts
  gone and the map's own search tables counted apart.
- If a figure must be given now, say this: a million people would need very roughly 30-55 GB as
  things stand, plus more while saving. It is extrapolated, and it does not fit safely beside
  Unreal.

**What to land now, in this order**
1. The true count, with the two search tables of nav.rs as their own row, for each cell of the map.
2. Sparse flow counters. They are exact, and the only one of the four that helps people lived by
  household.
3. Receipts let go soon after a place stops being Detailed, not after 30 to 60 days. Land it after
  B06, LAWS1 and L05a.
4. Closed firms, after B11a, emptied on loading only when every amount is zero. Put an index of open
  firms beside it, since the endless search is the greater cost.

The split itself is right: piecewise capture, parallel loading and folding should wait. L10's bounds
matter more to a world that goes on for ever than any of these four, and its list must include
elections.

### What the reader had wrong

- Cut 2 (receipts older than 30 days, dropped on the first of the month) 'saves most: an estimated
  20-24 GB at a million', and the totals add 20-24 GB of receipts 'if all were once lived in
  detail'. **In the code:** That world is not on the plan, so the saving is close to nothing there.
  (1) L15 has far places lived by household 'from the start' (docs/briefs/live-scale-slices.md, L15
  body). A household day never writes a receipt: plan_day only plans, and take_up is called with
  None (civ-agents/src/population/resolution.rs:1125-1137 and 1197). (2) A world where a million
  people filled their rings could not be saved. The receipts section passes the 1 GiB limit near
  85,000 Detailed people (docs/briefs/live-scale.md:108). (3) In today's ordinary all-Detailed world
  the cut also does nothing. People there refill 64 in days: about 71,000 Step events a day for the
  roughly 2,000 lived in detail (bench log s10-1x-final), and household living is off until set
  (live-scale-slices.md:131, 289). It helps only a world that was Detailed for some days and is then
  switched, such as the 20,000 bench save.
- 'People never lived in detail: about 18 GB', from the 100,000 gate's 2.59 GB peak less 0.78 GB of
  ground. **In the code:** Everyone in that gate was lived in detail once. PROJECT_PLAN.md, slice DJ
  (about line 5635), says 'its founding day, lived Detailed to the first midnight'. The gate runs
  `--household 10` (tools/ci/bench-compare.sh:42), which first lives to midnight
  (civ-sim/examples/bench_village.rs:232-246), and worlds begin at 06:00 (civ-core/src/time.rs:180).
  One such day left 4,967 counted bytes of receipts a person in the hamlets bench
  (l01/hamlets-full2.txt), so perhaps 5-7 KB with the terms lists. The base is then nearer 11-13 KB
  a person than 18 (my sum, not measured). Adding 20-24 GB on top counts that first day twice.
- Commit 1 'counts truly' by adding terms, flows, firms, polities, word, opinion, places, order and
  unions; the new 'not counted' row then shows what is left. **In the code:** It misses the largest
  uncounted thing on every map up to 2,048 cells a side: two search tables kept per thread.
  DENSE_SCORES holds 12 bytes a cell and STEP_SPEEDS 8 f64, or 64 bytes, a cell
  (civ-world/src/nav.rs:449-466, 505-523, 576-584). That is 76 bytes a cell, 319 MB at 2,048
  squared. The bench of 2,010 people shows 76.86 bytes a cell not counted (l01/places01.txt). So 319
  of the 553 MB 'not counted' at 20,000 people is map scratch. About 11.7 KB a person is left for
  receipts' terms, flows and everything else, not 27.6 KB. After commit 1 as listed, the row would
  stay large and be misread as people. Those tables are not used on larger maps, because the limit
  is 1<<22 cells (nav.rs:576, 1057, 1148), so they must not be scaled to a million either.
- Commit 4: 'Do the same for closed firms in decode_firms': empty the stores of any closed firm on
  loading. **In the code:** Done without a condition, this hides a fault the loader refuses today.
  Population::problems reports a closed firm that still holds goods
  (civ-agents/src/population.rs:2716-2724), and the loader runs it after decoding
  (civ-sim/src/persist/agents.rs:1596, refusing at 1684). Emptying first would destroy those goods
  in silence and accept a bad save. Empty the list only when every amount is exactly zero, and test
  that a closed firm holding goods is still refused.
- Direct indexing of a firm's stores is at population/firm.rs:240, 671, 691 and gas.rs:259; check
  each is for open firms only. **In the code:** gas.rs:259 is not a firm. `f` there is
  `self.household_mut(works)`, a household (civ-agents/src/population/gas.rs:252-260). The caller to
  check was missed: wear_stations is also called from drive.rs:599 and does not ask whether the firm
  is open. It is still safe, because a good is worn only if held(g) is above zero, read with get
  (firm.rs:226-240). The two in firm_make stand behind an is_open filter (firm.rs:521).
- Clashes: population.rs and persist/agents.rs with B06, and population.rs with LAWS1 and L05a.
  'Land commits 2 and 4 after them.' **In the code:** B11a is left out, and it owns the file commit
  4 edits. claude/one-shift-one-machine changes civ-agents/src/population/firm.rs by 284 lines, and
  population.rs, drive.rs, mills.rs and ward.rs as well (git diff --stat
  09a462c6...claude/one-shift-one-machine). B06 has no commit in firm.rs. Commit 4 must wait for
  B11a, not only for B06.
- Cheap cuts and L05a bring a million to 27-37 GB, so option B (up to 32 GB) 'needs the cheap cuts,
  L05a and L10's bounds'. **In the code:** The scout's own range passes 32. It also leaves out the
  4-19 GB he gives for a save in progress and his 1-3.6 GB a year of growth. On his figures B is
  broken during the first save, or within a few years. L10's sceptic said the same of a bound that
  comes too late (docs/briefs/wave-f-prep.md, L07 and L10 verdict). The sum also mixes cuts: the
  drop in travel fields comes from L05a (22.5 to 9.2 MB each, l05a/aged-base.txt against
  aged-head.txt), not from commits 1 to 4. Of those, only sparse flows touch a million people lived
  by household, at about 1 GB (my estimate).
- The 'grows for ever, law and debt' list: ended laws, incidents, cases, obligations, encounters,
  clashes, loans, agreements, petitions, refusals, revolts and coups. **In the code:** Elections are
  missing. Polity.elections (civ-agents/src/polity.rs:3015) is pushed to at
  population/elections.rs:246, and I found no removal. Wave F measured it as 444 of 632 KB of the
  polity section in one 40-year world (docs/briefs/wave-f-prep.md, L07 and L10, 'What grows'). Also
  unlisted, and kept in full by their own comments: responses, known amounts, sightings and bands in
  the same Order struct (civ-agents/src/crime.rs:699-719). A builder of L10 working from this list
  would leave out what was the largest part there.

### Left out, and would sink it

- Where it would look built and change nothing: ordinary worlds are all Detailed today, so commit 2
  frees nothing in them, and nothing in a world begun by household. The commit must say that it
  helps only places that were Detailed and then left.
- The delay. A monthly sweep with a 30-day limit keeps receipts for up to about 60 days after a
  place stops being Detailed. The 1 GiB section limit near 85,000 people comes on the first day, so
  this cut does not prevent the first failed save on the way up. L07's own rule (keep them only for
  places lived in detail and people followed) would. A cheap exact form is to drop, at each
  midnight, receipts older than a day or two for people of places now lived by household.
- Resolution is never saved: 'a world loaded is wholly Detailed until it is set again'
  (civ-sim/src/lib.rs:1518-1520). Unless the setting is put back before the first events run, every
  load gives everyone fresh receipts for the rest of that day, and commit 2 then holds them for a
  month or two. L11 must save the setting, or the row will not read 0 after a load.
- The proof 'receipts row 0 for household places' needs 60 days at 20,000 people, at 12 to 17 CPU
  seconds a day, plus month ends. That is a long run on a shared machine. A two-place world of a few
  hundred people proves the rule; the large bench needs only one reading.
- Growth in time, not only memory: laws, unions, loans, episodes and closed firms are searched from
  the start. Population::firm() is a linear search over every firm ever made
  (population/firm.rs:32-36), and so is the ledger's lookup (transfer.rs:56). Commit 4 frees bytes
  but leaves every closed firm in that walk. For a world that goes on for ever, this slowing matters
  more than the bytes. An index of open firms is the coarse, cheap answer.
- Memory while saving: 1,355 MB rose to 2,019 for a save of 374 MB decoded. At a million this alone
  could break any limit, so whatever limit is put to the owner must say whether a save is inside it.
- What each cut saves is never given apart. For people lived by household, sparse flows is the only
  one of the four commits that helps, at roughly 1 GB in a million (my estimate). The builder should
  not expect the headline figure.
- Not checked by me: nothing was built or run. I did not read every test that reads receipts, the
  web page beyond the one line, B06's diff beyond its file list, or every line on the 'grows for
  ever' list. The 11-13 KB base is my sum from another bench's first day.

### State (as the reader had it)

Split it. Three record cuts are exact for lives, need no save number, and need none of L07, L10 or
L13: old receipts, sparse flow counters, and what a closed firm still holds. Piecewise capture,
parallel loading and folding are not ready. They wait for L03's many-chunk cut, L07's
capture/publish split and L10's saved counters.

### Decision (as the reader had it)

How much memory may a million people use on the owner's 64 GB PC, beside Unreal? This was never
asked, and only L14 needs it.
- A: aim for 16 GB, never above 32. Needs the cheap cuts, L05a, L10's bounds and the later slimming.
- B: up to 32 GB. Needs the cheap cuts, L05a and L10's bounds; most of the slimming can wait.
- C: up to 48 GB. Little slimming, but little room for Unreal and none for the save's own copy.
Recommended: B now, with 16 GB kept as a later aim. Today a million would need roughly 35-85 GB, so
it does not fit safely at all. The cheap cuts bring it to about 27-37 GB. Going from there to 16 GB
is detail work, and the owner has asked for breadth first. The figures are extrapolated from worlds
of 20,000 and 100,000, and the owner should be told so.

### Can start now (as the reader had them)

- 1. Count truly: make the memory account include receipts' terms, households' flows, firms,
  polities, word, opinion, places, order book and unions. Bench only. Rebase on L05a, which edits
  the same file (civ-agents/src/population/memory.rs).
- 2. Let go of decision receipts older than 30 days, on the first of each month. People lived in
  detail refill their ring of 64 long before that, so only people lived by household lose any. No
  save number. Saves most: an estimated 20-24 GB at a million, and about two thirds of a save at
  20,000.
- 3. Keep flow counters only for goods that moved. The field is private to civ-agents/src/person.rs
  and is never saved. Saves a few KB a household and a firm, and a new good then costs nothing in
  the counters.
- 4. When a workshop closes, add its flows to the world's counter of what is gone, then drop its
  flows and its all-zero stores. No save number: the save writes the same zeros as today.

### Stale in the spec (as the reader had them)

- docs/briefs/live-scale-slices.md L14, 'Folding routine chronicle entries waits for the owner':
  answered 2026-12-23. Only the ADR-0003 amendment is left.
- L14's 'waits for L07, L10, L13': true of piecewise capture and folding, not of the receipt, flow
  and closed-firm cuts.
- L14's cut order starts with word. Word is let go with age (civ-agents/src/word.rs:543) and was
  nearly flat in year 6 of the measured village (+24 KB, after +539 in year 5). Receipts come first,
  then laws, chronicle and closed firms.
- L07's body still says 'no rule reads them' of receipts. giver_across does, for the last day only
  (civ-agents/src/population/ferry.rs:680-690). The decisions list was corrected; the body was not.
  A 30-day limit is exact without making that a field first.
- L14's file list misses civ-agents/src/crime.rs, credit.rs, polity.rs, firm.rs, sickness.rs,
  convergence.rs, population/memory.rs, civ-schema/schema/tce_save.fbs and web/src/ui.ts.
- live-scale.md's 25-31 GB for a million leaves out receipts' terms and prices travel fields at
  their trimmed size. The bench row 'decision receipts' is low for the same reason.
- ADR-0003 (decisions/0003-people-movement-history.md) says 'about 1 MB per 50 people per decade'.
  Wave F's 1.1-1.8 KB a person-year is 0.55-0.9 MB, so that still holds. Its 'error past 100k'
  chronicle cap I did not find enforced in the files I searched.
- ADR-0003 says a ring of 64 receipts per person with no age limit. Cut 2 needs one line there.

### Steps (as the reader had them)

- Commit 1, count truly. memory.rs: add r.chosen.terms and runner_up.terms, h.flows, and rows for
  firms, polities, word, opinion, places, order and unions. Add heap_bytes to Flows. Run the live
  bench once before and after, and record the new 'not counted' row.
- Commit 2, receipts by age. Add RECEIPTS_KEPT_DAYS = 30 beside RECEIPT_RING in person.rs and a
  Person method that drops older ones and gives the room back. Call it in on_day's
  first-of-the-month block, beside prune_ties (population.rs:11131). In web/src/ui.ts:1768 replace
  'No decisions recorded yet.' with words that say decisions are kept for about a month and that
  people lived by household make none. Amend the receipt row of ADR-0003.
- Commit 3, sparse flows. In person.rs hold a list sorted by (kind, good) in place of Vec<Vec<f64>>.
  Keep add, add_changes, get, absorb, turnover, net and the debug left_out check, with absorb still
  walking kinds then goods.
- Commit 4, closed firms. At the end of close_firm (population/firm.rs:1574) absorb f.flows into
  flows_gone, reset them, and empty stores. Empty stores the same way in decode_firms for a closed
  firm. Leave entries and months alone: the firm's page, civ-host report.rs and arc.rs read them.
- Then stop and measure: the 20,000 bench with everyone by household for 60 days, giving bytes a
  person, save size and peak while saving. Put that figure to the owner with the memory question.
- With L10, needing a save number and a list of readers: closed firms' months folded to a total
  after two years; ended laws, settled cases, incidents, paid loans, old unions and price gaps leave
  the lists that rules walk.
- After L03's cut and L07: capture a few chunks a tick, taking first any chunk about to change;
  decode chunks on several threads.
- ADR-0003 amendment for yearly counts of moves and births after fifty years. Do it last: births and
  stays are only 0.01-0.03 of about 1.4 KB a person-year.
- Deepen later: stores holding only goods owned (about 40 places resize them), tie days as 32-bit
  (about 10 %), slimmer known places, receipts without their inner lists, goods lists in saves by
  pair.

### Touchpoints (as the reader had them)

- WRITE civ-agents/src/population/memory.rs: Population::heap_bytes (also changed on
  claude/landmarks-stay)
- WRITE civ-agents/src/person.rs: RECEIPT_RING line 13, Person.receipts 324, push_receipt 629, Flows
  774-865
- WRITE civ-agents/src/population.rs: on_day, first-of-month block about 11127-11135 (B06, LAWS1 and
  L05a also change this file)
- WRITE civ-agents/src/population/firm.rs: close_firm 1574
- WRITE civ-sim/src/persist/agents.rs: decode_firms only (about 10217); encode_firms 10055 already
  pads stores to the full list of goods
- WRITE /home/user/tce-mig/web/src/ui.ts:1768 and
  /home/user/tce-mig/decisions/0003-people-movement-history.md
- READ readers of all firms' flows and stores: population.rs:2465-2503 (flows, goods_held) and
  2706-2720 (the checks)
- READ the one rule that reads unsaved flows: population/mills.rs:139
- READ receipts elsewhere: civ-sim/src/frames/people.rs:1924, persist/agents.rs:8844 and 8950
- GROWS FOR EVER, people and firms (I found a push and no cut): closed firms population/firm.rs:272
  and their months firm.rs:175; person records population/life.rs:313; unions life.rs:114 and 1691,
  all walked at each death (life.rs:565); chronicle population.rs:2833 (line from wave F)
- GROWS FOR EVER, law and debt: ended laws in Polity.laws polity.rs:2927; order book
  crime.rs:699-719 (incidents, cases, obligations, encounters, clashes; beliefs are cut at
  population/crime.rs:1608); loans credit.rs:156, all scanned by owes(); agreements
  population/terms.rs:597; petitions, refusals, revolts and coups population/faction.rs:1159, 1258,
  1398, 1727
- GROWS FOR EVER, health and harm: illness episodes sickness.rs:499, outbreaks 466, births attended
  population/sickness.rs:1196, vaccinated population/inoculation.rs:429; fires
  population/fire.rs:1446 and ignitions 582; high waters population/floods.rs:90; quakes
  population/quakes.rs:117
- GROWS FOR EVER, trade and knowledge: price gaps for every PAIR of lived-in places every month
  population/market.rs:2587-2609, about 45,000-51,000 pairs a month at 320 places; contacts by year
  and pair places.rs:678; travel by year and place travel.rs:287; knowledge events
  population/knowledge.rs:585
- DOES NOT GROW: receipts (ring of 64), ties, word, beliefs, sick registers, enrolments

### Risks (as the reader had them)

- The 30-day limit must stay above one day, or giver_across changes lives.
- A person who goes back to being lived in detail starts with an empty decision list. The page must
  say why, or it looks like lost data.
- Tests that read receipts (civ-sim/tests people, hiring, best_way, ferry, giving_up, crossings,
  drives, public_buildings) may look back past the first of a month. Those I read look back 20 days
  or less, but not all were read.
- Saves: the receipts section changes wherever people are lived by household, so byte comparisons
  must leave it out there. Older saves still load, since the loader accepts fewer receipts.
- Sparse flows are added to on every change of stores. An insert shifts a short list; time it on the
  household-day bench before claiming no cost.
- Adding closed firms' flows to flows_gone changes the order of a floating-point sum. Conservation
  checks use tolerances (one at civ-sim/tests/firms.rs:903 is 1e-6), but I did not read them all.
- A closed firm with an empty store list breaks any code that indexes its stores directly. Direct
  indexing is at population/firm.rs:240, 671, 691 and gas.rs:259; check each is for open firms only.
- Freed memory may not go back to the system at once. Judge by the counted rows and by a world
  loaded from its save, not by process size alone.
- Clash: population.rs and persist/agents.rs are being changed by B06, and population.rs by LAWS1
  and L05a. Land commits 2 and 4 after them, or keep each to a few lines.
- The million figure is a stretch from 20,000 and 100,000 people. It could be wrong by a third
  either way.

### Proofs (as the reader had them)

- Receipts, unit: a person with receipts 31 and 29 days old keeps only the second after the first of
  the month. Fails today, when both stay.
- Receipts, world: a place lived in detail for ten days, then by household for 60, ends with no
  receipts there, while a detailed place beside it keeps full rings. Every other save section has
  the same digest with the limit on and off at each midnight.
- Receipts, ferry: someone who asked a household for food 23 hours before the first of the month is
  still not sent there again. Fails if the limit is ever set below a day.
- Flows, twin: the old dense counter kept in the test module and the new one take the same 10,000
  random additions; get, turnover and net are bit-equal for every kind and good. A counter touched
  once at the last good holds one entry; fails today, when it holds a whole row.
- Closed firm: after closing, its flows and stores hold no memory, Population::flows() and
  goods_held() agree with before within the test tolerance, the firms section is byte-equal, and
  save, load and save again gives the same bytes. The memory part fails today.
- Counting: a hand-made person whose receipts have known terms lists is counted to the byte. Fails
  today, as terms are left out.
- Bench, one run each before and after: 20,000 people by household for 60 days after a detailed
  start. Target: receipts row 0 for those places, and a save under half today's 374 MB decoded.
- Later slices: 50 saves with spread capture equal to a stop-the-world save of the same minute, and
  no hold over 100 ms at 100,000.

### What held under attack

- Receipts' terms are left out of the count: memory.rs:34-45 adds only others and excluded, while
  each Scored has its own terms list (civ-agents/src/history.rs, Scored). My reading of the bench
  also points to about 20 KB a full ring.
- giver_across is the only rule that reads receipts, and it looks back one day
  (civ-agents/src/population/ferry.rs:679-697; my search of civ-agents found no other reader). A
  limit above one day is exact for lives.
- Receipts were 247 of 374 MB decoded at 20,000 (bench log s10-1x-final). A save under half is a
  fair target for that one bench.
- The loader accepts fewer receipts than 64 (persist/agents.rs:8967-8980), so no save number is
  needed for cut 2.
- Flows is private, never saved, a table of 15 kinds by every good up to the highest used, at most
  about 9.7 KB (person.rs:774-810). The one rule that reads it is mills.rs:139.
- encode_firms pads stores to the full list of goods with zeros (persist/agents.rs:10067-10068), so
  an emptied closed firm saves the same bytes.
- A closed firm cannot receive goods afterwards: the ledger finds only open firms
  (population/transfer.rs:56), and repay_wages settles the firm only if it is open
  (population/credit.rs, repay_wages). So its list stays empty once emptied.
- Closed firms and their months are kept for ever: firm.rs:272 pushes, books.months has no cut, and
  I found no removal from self.firms.
- L05a's change to memory.rs is only the landmarks lines, so the rebase of commit 1 is small.
- Price gaps are recorded for every pair of lived-in places with a good on offer in both, every
  month, with no cut (population/market.rs:2587-2609).
- Each death walks every union ever made (population/life.rs:565).
- Piecewise capture, parallel loading and folding do wait for L03's cut, L07 and L10. I found
  nothing against that split.

### Not checked

- Nothing was built, run or tested. Every figure comes from existing bench logs or is my sum from
  the structs.
- No bench has a million people, or a world older than about six years with these section sizes, so
  the ageing part is the weakest.
- Struct sizes are added up by hand, not read with size_of. How much of the 'not counted' row is
  receipts' terms and how much is allocator overhead is my estimate.
- Buildings and fields have no measured size each; I divided section sizes by estimated counts.
- Whether every test that reads receipts stays inside a month, and whether every conservation check
  has enough tolerance for a changed order of sums.
- The 'no cut' list rests on a search for the usual removal calls. A list rebuilt some other way
  (take and refill) could have been missed. A few lists were not searched for at all, such as wear,
  wells, ditches and banks.
- How far back each rule reads cases, incidents, loans and ended laws was not worked out. L10 needs
  that before anything leaves.
- Whether the price-gap record can be bounded without changing the trade report
  (civ-host/src/trade.rs, twin.rs). L10 already names it.
- The running builders' branches were read only as lists of changed files, plus L05a's change to
  memory.rs.
