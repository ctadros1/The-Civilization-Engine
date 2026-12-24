# What still stops a default world, and B24, B15 with B26, and B14 with B22, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (12c40a28) and the branches of B06,
B17 and F01: a reader for each piece and a sceptic for each reader. Nothing was built or run. The
sceptic's verdict stands over the reader's. The year figures under the first piece are arithmetic on
authored hours; its sceptic shows that steps reached by curiosity alone would go some seven times
slower than the reader's table says, and that its first engine leaves one find out. Do not quote
that table.

## ARC. What still stops a default world, from the hoe to the computer

### The sceptic's verdict (stands over the rest)

Take (b), but not alone. The handful rule is the right coarse choice: it is cheap, needs no save
field, and does not wait for B05's making. As scoped it would land, pass its tests and leave iron
shut, because it answers 'could they try it?' while the bloomery fails at 'why would they?'.

What would go wrong: charcoal gets found, nobody burns any, the bloomery is never drawn, the reach
report turns clean, and the pace-100 scene passes in worlds with copper.

I would choose (b) with three changes:
1. Commit 1 also gives the bloomery a cause: the lack of axe, hoe and sickle, as forging has, plus
  everyday work with fire or bog ore in its tried_in. This is a piece of option (c), but only for
  two steps, and it names a trouble people have, not a successor.
2. Commit 3 also draws among felt troubles by how hard they press, not only the single worst.
  Otherwise the reed trouble waits behind grinding.
3. Drop the reed trouble unless a measured default year shows cut_reeds above 2 % of work. The even
  draw at make_pots opens firing by itself, slowly.

Then B19 straight after the doors, ahead of B29's build and any arc reading. B29's survey can run
now. Bring the light want before B08's worth for the dynamo. Let the engine path run beside the
current path, not behind it. Put the transistor on glass, sand and current, and make the valve
breadth.

Before any builder starts, spend one read-only step on the numbers everything rests on: a year of
default life with hours at make_pots, cut_reeds, gather_wood, smelt_copper and trade, and the share
of looks lacking an axe, hoe or sickle. Do not publish the year table until it uses separate shares
for trouble steps and curiosity steps and counts both engines.

### What the reader had wrong

- DOORS B (the handful rule) 'opens the bloomery (charcoal), forging (bloom, charcoal)'. With DOORS
  A widening charcoal, copper, dynamo and telegraphy, the metals are open. **In the code:** The
  bloomery stays shut wherever nobody smelts copper, and nearly shut where they do. The handful rule
  only makes could_try true. A session also needs a trouble or curiosity to choose the technique.
  The bloomery has no trouble (content/core/technique/bloomery.toml:19, [answers] holds only an
  empty spoilage list) and is tried only at burn_charcoal and smelt_copper (bloomery.toml:13).
  curious_about drops any technique whose work took no hours (B06 population/trying.rs:354-365), and
  commit 3 keeps that rule. A household that knows charcoal but not iron never burns any: charcoal
  is a bare material, and best_make ends in NotNeeded (B06 population.rs:7087). So only copper
  smelters qualify, and only while the hours are in a two-season tally (tallies.rs, Tallies::read).
  By K01 an axe does about 20 h of work a year, and a copper axe lasts 600 h
  (content/core/good/copper_axe.toml), so a family smelts about once in 30 years. By my arithmetic
  that is about one session at the bloomery per smelting household per axe, against 24,000 mean
  hours. The scout's commit 1 never widens the bloomery's tried_in. That missing line is the piece's
  largest fault.
- Giving firing the trouble 'the work of cutting reeds for roofs' opens firing. **In the code:**
  Mostly masked. A trouble session goes only to the single most pressing trouble that has a findable
  answer (`worst`, B06 population/trying.rs:130-137), not to every felt trouble. Grinding is 6 to 9
  % of work (B06 worktree, docs/briefs/breadth-first-slices.md:223, uncommitted text), and both the
  rotary quern and the water wheel answer it. So reeds are not reached while either is open to that
  household. Reeds are also near the 2 % floor (early_farmers.toml:567). A hut takes 1.7 t of thatch
  (building/hut.toml:4-5) with a two-year half-life, which I make about 25 to 50 h a year; that is
  unmeasured. The honesty is weak too: tile is wanted only where homes have burned and the household
  also knows framing (breadth-first-slices.md:805), so finding firing does not end reed cutting for
  most families.
- 'Likelier' years: 15 % of 52 sessions a year fall on the open step (819, 5,460 and 16,380 h a
  year). This gives 1,000 people iron in 7-30 years and first current in 11-47. **In the code:** The
  scout's own commit 3 contradicts this. A quarter of sessions are curiosity
  (early_farmers.toml:582), drawn evenly over the open techniques. Wave C counts about a dozen open
  from the start (wave-c-prep.md:17-20). So a step carried by curiosity alone gets about 25 % / 12 =
  2 %, seven times less. For 1,000 people that is about 760 h a year. By my sums: charcoal 16 years,
  firing or bloomery 32 each, dynamo about 127. For 150 people, multiply by about seven. The quern
  and wheel are the other way round: grinding takes most trouble sessions, so perhaps 60 %, and the
  mill's early figure is fair. Use separate shares for trouble steps and curiosity steps. Hours of
  everyday work (1 %) add some for charcoal if gather_wood joins its tried_in.
- First turning engine = 1,472,300 h, 'taking 400,000 for the rotary engine'. **In the code:** It
  counts one 400,000 h find where there are two. The rotary engine requires atmospheric_engine and
  forging (wave-d-prep.md:705). The atmospheric engine is itself 400,000 h (atmospheric_engine.toml,
  e50_h). wave-d-prep.md:592-598 says 1.47 M is coal burning plus the atmospheric engine, and adds
  nothing for B25's own finds. With 400,000 for the rotary engine, the scout's route is 1,872,300 h:
  by the scout's own formulas 129-550 years for 150 people and 19-82 for 1,000. The dynamo and wheel
  are not needed for an engine at all. Without them (firing, charcoal, bloomery, forging, frame,
  coal, atmospheric, rotary, and copper for its cylinder) it is about 1.17 M, so the engine need not
  wait behind current.
- The reach report gives 'nine finds and 1.54 million authored hours by its route. My wheel route
  sums to 1.07 million.' **In the code:** They are the same route in two units. The report's hours
  are e50_h / ln 2 (civ-content/src/reach.rs, Route.hours). 1,070,300 / 0.693 = 1,544,000 mean
  hours, for the same nine finds. PROJECT_PLAN.md:13446-13447 gives 66 years for a thousand people,
  11 at find_scale 6, which is the scout's own best case. There is no second route to look for.
- Water wheel: 'pays one family in about 1.6 years. OPEN with B06; use by neighbours needs B29.'
  **In the code:** Finding it opens with B06; building it does not. The 1.6 years take the wheel at
  its full 3 kW and leave out the race, the weir and the site (what-machines-cost.md:193-195). The
  kernel subtracts 100 h of upkeep a year and the digging (population/mills.rs:39, :570), so 239 h
  becomes 139 before the race is dug. B29's own goal says an ordinary household that knows the wheel
  'turns it down' today (breadth-first-slices.md, B29 GOAL). mill-and-scale-prep.md:123 puts the
  break-even against a rotary quern at about 0.24 kW. B06's proof shows only the find, at 100 times
  the pace; no scene or run I read shows one built.
- 'NO slice owns the valve, the telephone or the radio', so the first electronic device needs a new
  slice, and the transistor waits for the valve (step 14 'waits for step 13 only'). **In the code:**
  Half wrong. Telephone and radio were handed to B12 (wave-d-prep.md:722-723 'telephone and radio
  (B12)'; breadth-first-slices.md:433 'B12's tell', :512 step 4). What is missing is any slice that
  writes their files, so B12 would add `tell` to files nobody made. The valve is truly unowned. But
  nothing makes the transistor need one: breadth-first.md:199 asks for glass, pure sand and current.
  A slice of a valve plus reckoning, reading and writing puts about 1.1 M authored hours before the
  transistor that no source requires. If the goal is a first electronic device, the transistor is as
  near as the radio.
- The assertion at civ-sim/tests/trying.rs:351 ('Blooms are made, not fetched') 'must be restated'.
  **In the code:** It will go on passing. Person `a` does not know the bloomery, so forging has no
  route (forging.toml:9; has_route in could_try, B06 trying.rs:186). It fails before the needs are
  read, with or without the handful rule. It therefore proves nothing about the rule. Leave it, and
  add a new test with a household that knows bloomery and charcoal and has iron ore to fetch.
- The electronics files 'cannot be loaded until their verbs (serve, know, tell) are live: E3012',
  and `know` goes live with the computer at step 14. **In the code:** `know` is already live on the
  B06 branch: `pub const LIVE: &[Verb] = &[Verb::Know];` (B06 civ-agents/src/effects.rs:70). Only
  `serve` (B05) and `tell` (B12) are refused after B06. A computer file with `know` can load once
  its inputs can be had.
- The dynamo 'pays NOBODY unless light is a want', so a light want (step 7) and a worth (step 8) are
  what open it. **In the code:** The arithmetic is right (what-machines-cost.md: 'dynamo ... 12,
  nobody'), but it is not what stops one today. A household that knows the dynamo and has a dug mill
  site wants it with no worth asked, on the batch (population/drive.rs:216) and on B17
  (drive.rs:1289-1291). The M11 record shows two wanting one in year 8, stopped by iron ore: 0 of
  2,055 kg held (demos/m11/m11-demo-8y.txt). The risk is the other way: if B08 gives the dynamo an
  honest worth before light counts, it shuts a door that is open. Land the light want first, and
  test that B08 does not turn the want off.

### Left out, and would sink it

- WOULD SINK IT: add honest work or a trouble to the bloomery. For example, tried_in at make_pots,
  fire_tiles and gather_bog_ore, or the lack of axe, hoe and sickle, as forging already has. Without
  it nothing from forging to the computer opens in a place without copper, and it hardly opens
  elsewhere.
- WOULD SINK IT: forging has the same hole. It is tried only at smelt_iron (forging.toml:10), which
  nobody does before forging is known, so curiosity can never reach it. Its one way in is a felt
  lack of axe, hoe or sickle. That needs the tool missing at about one look in six (0.3 x share >=
  0.05), and grinding masks it. Hours of that lack were not measured.
- LOOKS BUILT, CHANGES NOTHING: the proposed content test ('no technique from firing to dynamo is
  unwanted or idle work') passes with the bloomery still shut. reach.rs `wanted` and `done` treat
  copper smelting as work somebody does once copper is known, with no thought for ore, frequency or
  trouble. Use a lived test instead: a household with no copper that knows firing and charcoal must
  hold sessions at the bloomery within a season, and it must fail with the bloomery line taken out.
- The single-worst-trouble rule. Any door opened by a new trouble waits behind grinding until that
  household knows quern and wheel. Draw among felt troubles in proportion to how hard each presses,
  or say that firing comes after the mill.
- The scene at the greatest pace hides all of this. At 100 times the pace a trickle of hours still
  finds everything. Assert hours of trying at each step at pace 1 as well as the find.
- B19 lists trying.rs and the technique files (breadth-first-slices.md, B19 Files), the same files
  as all three DOORS commits. They cannot run side by side. The scout puts B19 fifth, after an arc
  reading. That reading will show finds dying in one family, which was already decided against
  (wave-b-prep.md: B19 starts as soon as B06 lands).
- Every year figure assumes finds shared at once. Before B19 that is false, so arc runs at step 4
  should not be judged by the table.
- After firing is found the kiln may be wanted and never lit: tile only where a home burned, brick
  by nobody. So adding fire_tiles to charcoal's and copper's tried_in adds little; make_pots and
  gather_wood carry it. Read the hours at fire_tiles before relying on it.
- gather_wood joins charcoal's tried_in as everyday work too: 1 % of a large number of hours counts
  for anyone who personally knows firing with wood at home. That may do more than curiosity. Reckon
  it openly, as it is also the easiest way to open it by accident.
- The first engine's own chain was not walked: atmospheric engine tried only at dig_coal with coal
  known, so it is shut in coal-less places. Burning wood in B25's engine does not help, because the
  knowledge route still needs coal. Give the rotary engine or the atmospheric engine a second place
  to be tried.
- Not checked by me: hours at pots, reeds, wood or trade in a lived default world; how often an axe,
  hoe or sickle is found lacking; sites with bog iron, clay or coal in reach; B17 after d909a986,
  which landed on its branch after the scout read it; wave-g and most of wave-e; whether the try
  score wins its hour in a lived day. Nothing was built or run.

### State (as the reader had it)

Partly. The arc is not yet open. With every slice built as now written, a default world can reach
the rotary quern and water wheel, then stalls at firing or at the first metal. Three small commits
after B06 open the metals. One new small slice is needed for the radio valve, which no slice owns.
B06, B17 and F01 must land first. B05, B08, B25 and B29 have usable specs; the order and the 'waits
for' lines need changing.

### Decision (as the reader had it)

How are charcoal, copper, bloomery and forging to be opened? B06 does not open them. Its first batch
is not built and waits for B05, and made goods must already be at home (trying.rs could_try, line
186; could_fetch, line 215).
(a) Wait for B05's making and then build the first batch: honest, but puts all metal behind an L
  slice.
(b) A 'handful' rule: a made good counts for a try if someone at home knows its recipe, its raw
  things could be fetched, and any fixed tool is held. With it, wider tried_in and an even draw of
  curiosity: about 25 lines, no save field, content for the rest.
(c) Author a trouble for every technique: cheap, but nearer to plot, and several have no honest
  trouble before iron.
Recommend (b). It keeps to vocabulary, needs neither B05 nor a save number, and leaves the real
first batch as a deepen-later item. Log it as a NUDGE.

### Can start now (as the reader had them)

- B29 step 0: read-only survey of where a wheel beats a quern at LOW flow (task 78). Touches no
  builder's file.
- Doors commit 1 (content only) can be prepared on a branch from claude/trying-and-pace, because
  that branch edits the same technique files. Land it straight after B06.
- Correct docs/briefs/breadth-first.md section 6 and 7 and the 'Waits for' lines in
  breadth-first-slices.md (list under 'stale').
- Prepare the electronics invention files as drafts. They cannot be loaded until their verbs (serve,
  know, tell) are live: E3012 refuses them (PROJECT_PLAN.md, slice B02).

### Stale in the spec (as the reader had them)

- breadth-first-slices.md B06: 'this slice must leave that list empty from firing to forging' is not
  met by the branch. The first batch and the trouble of an unmet want are not built, and the reach
  report still lists the bloomery, forging and what follows as unwanted.
- B06 spec cites population/knowledge.rs:147-152 for finding; that code is in
  civ-agents/src/knowledge.rs, and the branch's rule is in population/trying.rs.
- wave-b and wave-c notes on a 5 % floor for grinding are answered: B06 uses least_work_share 0.02
  and fetched raw needs.
- breadth-first.md section 6 (lines 189-199) puts telephone and radio under B25. The 2026-12-24
  change to B25 (breadth-first-slices.md:433) and wave-d's verdict drop them. B15 starts at the
  transistor. So NO slice owns the valve, the telephone or the radio. The B25 goal text (lines
  437-448) still names them.
- B15 waits for B12, B13, B14 and B23. Through those headers it also waits for B09, B11, B19, B20
  and B25. A first electronic device needs only current, glass, wire, wants and reading.
- B25 waits for B07. Steam and a steam-turned dynamo need nothing from B07; only the valve needs its
  glass and wire.
- B11 waits for B09, which waits for B20. The parts that let a crew work a hammer or furnace need
  neither.
- The path in breadth-first.md section 7 leaves out B11, though the tilt hammer (crew 2), converter
  (3), blast furnace and rolling mill (4) are crew machines and cannot be used at home
  (ways.rs:432-440).
- breadth-first.md section 3's time table (dynamo in 50 / 7 / 1.5 years for 150 / 1,000 / 5,000
  people) counts fewer finds than the reach report, which gives nine finds and 1.54 million authored
  hours by its route. My wheel route sums to 1.07 million.
- B07 'content only' is false: a tool nobody uses for a wanted thing is dropped by cap_unpaid_wants
  (population/ways.rs:300-400), and sand is found only where it shows within 50 m of a walk
  (wave-c).
- B05's section calls salvage at picking.rs ~553 a live place; it is a test helper (wave-b).
- The task's list says 'bronze'; content has none.

### Steps (as the reader had them)

- 0. Land B17 and F01, then B06 as built. B06 lets people find the rotary quern, jointed frame and
  water wheel from the hours they grind. F01 makes brick, tile and lime firings fit a day.
- 1. DOORS A (content, new, S). (i) firing: tried_in is only make_pots, and its one trouble is fire.
  Add an everyday trouble with an honest cause: the work of cutting reeds for roofs, since tile
  replaces thatch. (ii) charcoal_burning and copper_smelting: tried_in is burn_lime, fire_bricks
  (and smelt_copper), which nobody does before bricks are wanted. Add fire_tiles, make_pots and
  gather_wood for charcoal; fire_tiles and make_pots for copper. (iii) dynamo, gas engine,
  telegraphy: add work people will be doing by then (grinding at a wheel, smelting and casting
  copper). Content API number at landing.
- 2. DOORS B (kernel, new, S): the handful rule in could_try, depth at most 3, as in the decision.
  Opens the bloomery (charcoal), forging (bloom, charcoal) and later finds that need copper or iron.
- 3. DOORS C (kernel, new, S): draw curiosity evenly among open techniques whose work the household
  really does, not by hours. Today grinding and wood-gathering take nearly all of it. Keep the rule
  that work never done is never tried at. NUDGE.
- 4. Read the arc: civ-host arc from the default start, pace 1 and pace 10, 150 and 1,000 people.
  Record the year of each find, and which link holds.
- 5. B19: crafts pass between families and tied places. Without it every find must be made again in
  each household line.
- 6. B29: survey, then the trip to a neighbour's mill, then its worth counting neighbours. FIRST
  MACHINE: a water mill.
- 7. B05 commits 1-6, with an evening-light want included. Cloth and soap (commits 7-8) are breadth,
  not on the path.
- 8. B08: worth over life for large made things; charcoal, ore and bar made for sale; the worth of a
  dynamo not yet built; an engine that wants its own fuel and never burns the hearth's.
- 9. Go or no-go: rerun m11_world. Its last long run got one household wanting a dynamo in eight
  years and none built, short of 2,104 kg of ore for its iron (demos/m11/m11-demo-8y.txt).
- 10. B25 as cut by wave-d: rotary steam engine with its own grinding recipe, dynamo turned by
  steam, electric motor. Do not wait for B07. FIRST ENGINE away from a river and FIRST CURRENT (by
  wheel, as soon as step 8, where a site has both water and copper).
- 11. B11a-c without waiting for B09: machine shifts and crews, so hammer, furnace and steel can be
  used. Not needed for a first engine or current; needed for the second, tenth and cheap ones. Bring
  it before step 10 if step 9 fails on the price of iron.
- 12. B07 part one only: sand, glass, drawn wire.
- 13. NEW SLICE 'Word by current' (S-M, content/later plus one hook): evacuated glass valve;
  telephone and radio set that serve news and company; later tell when B12 lands. FIRST ELECTRONIC
  DEVICE. Waits for steps 7, 10, 12.
- 14. B15a: transistor, integrated circuit, computer with `know` live. Waits for step 13 only. The
  rest of B15 (robots, solar, nuclear, beyond) follows B12, B13, B14.
- 15. In breadth, any order after step 5 and beside the path: B20, B09, B12, B13, B14, B16, B21,
  B22, B23, B24, B10, B26, rest of B07.

### Touchpoints (as the reader had them)

- LINK TABLE (finding hours are the authored e50_h; mean hours with B06 = e50_h / 0.693 / 6; pace
  divides again).
- Hoe to rotary quern: 100,000 h. Trouble: grinding. Makeable, 41 h, saves 259 h a year (K01). OPEN
  with B06.
- Jointed frame 300 h (building huts), water wheel 200,000 h (grinding). Wheel 373 h; pays one
  family in about 1.6 years. OPEN with B06; use by neighbours needs B29. Shut where low flow gives
  under about 0.24 kW.
- Firing and kiln: 100,000 h. Kiln 40 h, 400 kg stone. Trouble is only house fire; pots take few
  hours. NARROW. Tile wanted only where a home has burned (B27). Step 1.
- Charcoal 50,000 h: no trouble, tried at work nobody does. SHUT. Step 1.
- Copper smelting 100,000 h: trouble is lacking an axe; ore can be fetched if a body is known.
  Copper axe 24 h, wanted and gainful. NARROW to SHUT. Step 1.
- Bloomery 100,000 h: needs charcoal at home. SHUT. Forging 20,000 h: needs a bloom at home. SHUT.
  Step 2. Iron axe 51 h without works: wanted.
- Water hammer 200,000 h, blast furnace 400,000 h, steel 400,000 h: 2,540 and 10,784 h to build
  without works, pay from about 61 and 70 families, need crews. SHUT until B11a-c.
- Machine tool (lathe): no technique yet; B07's would cancel itself unless the worth of hours saved
  is counted. SHUT after all slices as written.
- Atmospheric engine 400,000 h: tried at digging coal, needs coal known. 12,366 h. Only bails pits,
  and B17 still counts it by pits. No engine for work until B25.
- Dynamo 400,000 h: no trouble named; 9,521 h, 120 kg copper, 200 kg iron. At first makers' prices
  it pays NOBODY unless light is a want. Steps 1, 7, 8.
- Wire: lines exist, drawn wire waits for B07. Telegraphy 300,000 h, but first reckoning 100,000,
  reading 300,000, writing 300,000. Instrument 503 h, no hours saved: needs a want for news.
- Valve: OWNED BY NO SLICE. Transistor, computer: B15, behind waits it does not need.
- FILES:
  content/core/technique/{firing,charcoal_burning,copper_smelting,bloomery,dynamo,telegraphy,gas_engine}.toml;
  kernel/crates/civ-agents/src/population/trying.rs:186 (could_try), :215 (could_fetch), :354
  (curious_about); kernel/crates/civ-content/src/reach.rs, so its report agrees with the handful
  rule; content/core/people/early_farmers.toml:582 (curious_share);
  kernel/crates/civ-sim/tests/trying.rs:351, which asserts that blooms are made, not fetched, and
  must be restated openly.
- Later: B17's cap_power_wants (population/drive.rs:1193 there), whose arm for an engine with no
  named fuel counts only pits; B25 must weigh it by work. drive_pays (:968) counts only the owner's
  food and sales, not neighbours.

### Risks (as the reader had them)

- YEARS, BEST CASE. Hours a year of trying = people x 0.7 x 1/3 x 100 h: 3,500 for 150 people,
  23,333 for 1,000, 70,000 for 3,000. Every hour at the right thing, each find shared at once.
- YEARS, LIKELIER CASE. My assumption: 52 sessions a year for each adult, 15 % of them on the open
  step: people x 0.7 x 52 x 0.15 = 819, 5,460 and 16,380 h a year.
- Read each as best to likelier, pace 1, for 150 / 1,000 / 3,000 people. Pace 10 is a tenth, before
  building time.
- Water mill (300,300 authored h = 72,200 mean): 21-88 / 3-13 / 1-4 years. Pace 10: 2-9 / 0.3-1.3 /
  0.1-0.4.
- Iron (670,300 = 161,200): 46-197 / 7-30 / 2-10. Pace 10: 5-20 / 0.7-3 / 0.2-1.
- First current by wheel (1,070,300 = 257,400): 74-314 / 11-47 / 4-16. Pace 10: 7-31 / 1-5 /
  0.4-1.6.
- First turning engine (1,472,300 = 354,000, taking 400,000 for the rotary engine): 101-432 / 15-65
  / 5-22. Pace 10: 10-43 / 1.5-6.5 / 0.5-2.
- Radio valve (2,870,300 = 690,200, with 300,000 + 400,000 + 400,000 for glass, wire and valve):
  197-843 / 30-126 / 10-42. Pace 10: 20-84 / 3-13 / 1-4.
- Computer (4,670,300 = 1,123,000, three more at 600,000): 321-1,371 / 48-206 / 16-69. Pace 10:
  32-137 / 5-21 / 1.6-7.
- These hold only once the shut links are open. As B06 stands, firing alone would take about 440
  years for 150 people: 105 adults x 52 h x about 1 % = 55 h a year against 24,000. The 1 % rests on
  my guess of about 28 hours a year at pots.
- Building does not speed up with pace. A dynamo or engine of 9,500 to 12,400 hours is years of a
  household's spare work, so at pace 10 building sets the time.
- Copper: with the beds, 12 of 24 default sites read had a dynamo's ore in a body that shows. No
  slice carries word of a deposit to another place, so half of single places stay shut to current.
- Coal-less places: an engine that names coal is shut there. Let B25's engine burn wood too, at 3-5
  %.
- STILL SHUT AFTER ALL SLICES AS WRITTEN: charcoal, bloomery and forging by felt need; machine
  tools; valve and radio; word of deposits between places; ore, clay or sand looked for before it is
  wanted; who builds the first crew machine (untraced).
- OFF THE SHORTEST PATH: B09, B10, B12 (but for tell), B13, B14, B16, B20, B21, B22, B23, B24, B26,
  B27, and B07 but for glass, sand and wire. F01 helps kilns, not finding.
- Even curiosity gives rare crafts more sessions and grinding fewer; the first mill may come a
  little later.

### Proofs (as the reader had them)

- Unit, step 2: a household that knows charcoal_burning, holds none, and has walked wooded ground
  can try the bloomery; one that does not know it cannot. Fails without the rule. A household
  knowing the bloomery but with no known iron ore cannot try forging.
- Unit, step 3: a household with 500 h of grinding and 20 h of pots draws firing about as often as a
  quern when curious, and never a craft whose work it does not do. The first half fails today.
- Content test: from the founders, walking only techniques found and work somebody would do, no
  technique from firing to dynamo is on the reach report's 'unwanted' or 'idle work' lists. Fails
  today for charcoal, copper, bloomery and forging.
- Scene at the greatest pace, sister of from_grinding_by_hand...: 120 people come to firing,
  charcoal, a metal and forging. Assert possibility over a few seeds, not a date. Must fail with
  steps 1-3 taken out one at a time.
- Digests: DOORS A changes content; lives must be equal by content id with trying switched off.
  DOORS B and C change only worlds where a session is drawn.
- Paired dashboard from the default start for harm: hunger, field hours, hours spent trying.
- Arc runs at pace 1 and 10 with 150 and 1,000 people: print the year of each find beside the table
  under risks. None found within the best-case years proves nothing; none within three times the
  likelier years is a fault to trace.
- Steps 8-10: a scene where ten families near a wood-fired engine grind at it and its owner gains;
  one where a family with evening light wanted buys current. Both fail if light has no worth or
  neighbours are not counted.

### What held under attack

- Every core link's e50_h, requires, tried_in and needs as quoted: read in content/core/technique on
  the B06 branch. The sums 300,300, 670,300 and 1,070,300 are right, and so is mean hours = e50_h /
  0.693 / 6.
- B06 does not build the first batch or the unmet-want trouble. A made good must be at home for a
  try (could_try and could_fetch, B06 population/trying.rs:186 and :215). The B06 worktree's own
  (uncommitted) note says the reach report still lists the bloomery and forging.
- Firing is tried only at making pots and answers only fire (firing.toml:10, :19). Charcoal and
  copper smelting are tried only at kiln or smelting work (charcoal_burning.toml:11,
  copper_smelting.toml:14). Charcoal has no trouble.
- The dynamo, gas engine and telegraphy name no trouble (their [answers] are empty).
- The order's main thread: metals before machines, B29 for the mill, then B05, B08, a rerun of
  m11_world, then B25. The mill as the first machine needs no metal.
- B25 as cut on 2026-12-24 needs nothing from B07, although its header still says so
  (breadth-first-slices.md:435).
- B15 does wait through B12, B13, B14 and B23 (breadth-first-slices.md:751) for things a first
  computer does not use.
- Hammer (crew 2), converter (3), blast furnace and rolling mill (4) cannot be worked at home:
  content/core/good/*.toml, and crew_of <= 1 at population/ways.rs:438. B11's own change note
  already places B11a right after B17 and B11c after B05 and B08, so B09 is not needed.
- Machine tools cancel themselves under cap_unpaid_wants (population/ways.rs:300 on;
  wave-c-prep.md:82).
- The atmospheric engine is still wanted only by pits on B17 (drive.rs:1279), and drive_pays counts
  the owner's food and its workshop's sales, not neighbours (drive.rs:968, :1048).
- Copper: 12 of 24 fresh default sites have a dynamo's ore in a body that shows (breadth-first.md
  section 2 item 9), and no slice carries word of a deposit (wave-c-prep.md:60).
- The handful rule needs no save field: it reads known techniques, stores and walked ground, all
  kept already.
- Bronze and tin are not in the content I listed.

### Not checked

- Nothing was built, run or tested; every year figure is arithmetic on authored numbers.
- Hours a default household spends making pots, cutting reeds or gathering wood in a lived year:
  assumed, not read. The 1 % share for firing and the choice of cutting reeds as its trouble rest on
  this.
- The 15 % share of sessions on the open step is my assumption.
- The finding hours of the rotary engine, glass, wire, valve, transistor, circuit and computer: no
  files exist; I used 300,000-600,000.
- How many default sites have coal, clay, sand or iron ore in reach. Copper and the furnace-sized
  iron figures come from the plan's and briefs' records.
- Wave-e and wave-g bodies were read only in part (headings and their 'Changed' notes in
  breadth-first-slices.md).
- Who would build the first crew machine once B11 lands.
- Whether a household would really carry a 9,500-12,400 hour build to its end: only m11_world's
  rerun can say.
- B17, B06 and F01 were read as they stood on their branches, B17 with uncommitted edits; they may
  change before landing.
- Whether trying hours for an engine that burns wood at 3-5 % are honest at that technique's level:
  an estimate, no source read.

## B24. Shares, public works and services by law

### The sceptic's verdict (stands over the rest)

Half right. Refusing the general `service` policy, and leaving roads, clinic, power station and
shares for later, both stand. But B as the first build rests on a wrong diagnosis: it says pay is
what blocks services, and the code says otherwise. Wells, crossings, sewers, schools, sickhouse,
lamps, watch and relief are done with or without pay. Only the refuse round needs it, and study for
a paid office is encouraged by it. As written, B would also break a content test by its file name,
drain a store to 5 days of food when the code already calls 30 days low, leak past its own floor
through notes, and be voted for on a forecast many times what would be paid out.

I would choose this order:
1. LAWS1 is the smallest part that makes roads, water, schools, relief and power people's own
  decisions away from the view. Nothing in B24 replaces it.
2. Then take a read-only service census on m10's save, lived household-resolved: laws proposed,
  passed and finished, and what stopped the rest. Decide the next build from it.
3. A tiny slice can go now: call no election where the electorate is empty. Leave the recall rule
  for small councils alone until standing is read again after LAWS1. If it is then changed, record
  it as an amendment of PROJECT_PLAN.md:19514.
4. Build pay in grain only if the census shows refuse rounds or other work stopped for want of pay,
  with these changes: an id that sorts after every existing template; a floor at the existing 30-day
  reserve figure, less grain promised by notes; a forecast capped by the hours the works really ask,
  with the lost reserve charged; WorkUnpaid raised for offices too; and watch and lamp pay in the
  same slice. Keep it to one template.
5. Roads come next as B24b, sized as new siting and worth code and not as an extension of the
  passing place, after B12 and B23. The town power station waits for B17 and B21, the school
  building and clinic for B21 and B13, and shares for B11.

Failed elections would not by themselves keep services from being voted, if the scout is right that
all five living hamlets have someone seated: quorum is counted against those seated
(PROJECT_PLAN.md:19514). They would leave one to three people deciding for everyone. Living hamlets
mostly lack candidates because standing has almost nothing to win until decisions can be made and
seen, about a 12 % chance for each adult.

### What the reader had wrong

- "What blocks them is pay"; paying in grain "removes that block in both day modes", so B24a is the
  smallest part that makes services possible. **In the code:** Pay is not what gets common works or
  most offices done. The whole tree has only two places outside mint.rs and the PayWork proposal
  where a law of pay changes what anyone does: a refuse round under a law does not run without a pay
  law the store can meet (kernel/crates/civ-agents/src/population/rounds.rs:665-669), and a
  household may have a child learn the technique of a paid office (population/learning.rs:202-207).
  Work on a crossing is weighed from walking saved and a duty term with no pay in it
  (population/crossings.rs:746-850). Teaching, tending, the register, watch and lamps are done first
  and paid afterwards, if at all (school.rs:124-160, sickhouse.rs:270-278, register.rs:233-258,
  watch.rs:144, lamps.rs:186). So grain pay opens the refuse round, may draw learners to paid
  offices, and otherwise only moves grain between households. It makes no road, well, school, relief
  or power station more possible than today. The scout's own stale list says offices are filled
  whether or not they are paid.
- Add the template as content/core/policy/pay_work_in_grain.toml, beside pay_work.toml. **In the
  code:** That id sorts between core:policy/pay_work and core:policy/recognize_organization and
  breaks an existing test: kernel/crates/civ-content/tests/content.rs:3375-3450 asserts
  ids.starts_with(&kept) in exactly that order. The rule is written in the pay template that already
  exists (content/core/policy/zealously_pay_work_in_notes.toml:7-9). The reason is that hearth talk
  draws its chance from the template's index (population/opinion.rs:205-215). An early id would
  therefore shift the draws of every world, with or without the law, and spoil the pair and the
  proof that a world without the law keeps its digests. Saved laws themselves are remapped by name
  (civ-sim/src/persist/agents.rs:2932-2991). The id must sort after zestfully_zone_the_stubble, and
  the lists in content.rs must be extended.
- A floor of `relief_days` of food for everyone guards the store against a lean year. **In the
  code:** relief_days is the most one ask may bring (5 days;
  content/core/policy/common_store.toml:22), not a reserve. The code already has a figure for a low
  store: 30 days of the people's food, below which the keeper answers asks by favour and may pass
  people over (content/core/people/early_farmers.toml:848-852; population/stewardship.rs:94-121).
  Paying down to 5 days would push the store into that state. By my sum, at 2,100 kcal a day and
  3,340 kcal a kilogram, a village of 150 would keep about 470 kg of 8,845 kg.
- With one helper in pay_for_work, pay_forecasts and work_unpaid, no path pays food below the relief
  reserve. **In the code:** Notes go round it. With a grain pay law at its floor, work_unpaid
  becomes true, which raises the issue work_unpaid (population/polity.rs:3939-3940). That issue
  opens the law to issue notes, up to 1,000 pieces redeemable at 1 kg of grain each, and the law to
  pay work in them (content/core/policy/zealously_issue_notes.toml,
  zealously_pay_work_in_notes.toml). redeem then pays the holder from all the store holds of that
  good, with no floor (population/custody.rs:470-480). Lending from the store takes from the same
  grain, up to a quarter (content/core/policy/lend_from_store.toml). A person can choose these laws,
  but the stated guarantee is false unless the helper counts them.
- The forecast is the existing even share, taken above the floor; the only fault is that it ignores
  who gives the hours. **In the code:** pay_forecasts gives each household an even share of the
  whole stock (population/mint.rs:604-660) and counts it as pure gain through kept_gain
  (population/polity.rs:1087-1095; polity.rs:4227). It never looks at how many hours the works ask,
  nor at the relief each household gives up. A crossing asks 8 h a metre of log
  (content/core/bridge/log_beam.toml:27, 112 h in its own example), so it would pay about 56 kg at
  0.5 kg an hour, while households would vote on shares of some 8,000 kg. For small stores of coin
  this mattered little. For grain it makes the law look like handing out the granary and pushes the
  weekly choice towards it. Cap the forecast at the hours outstanding or given last year, times the
  rate, and charge the loss of reserve.
- The 374 elections nobody stood for come from empty electorates and councils too big for the
  hamlet; step 1 answers them. **In the code:** That covers the 230 in empty places, not why living
  people do not stand. An adult's points are w_sit x decisions seen going against them / seats +
  w_standing x counsel - sit_cost (population/elections.rs:389-420), with sit_cost 1.0 and
  temperature 0.5 (content/core/people/early_farmers.toml:1626-1633). With nothing decided, each
  adult stands with a chance of about 12 %, so nobody stands about 60 % of the time with 4 adults
  and 36 % with 8 (my sums). Decisions seen are built from stances at gatherings, and nobody can
  attend those away from the view until LAWS1. So LAWS1 itself may raise standing. Read that before
  changing the recall.
- Step 1's min(seats, electorate) recall rule is a small mend that only needs recording. **In the
  code:** It reverses a recorded choice. PROJECT_PLAN.md:19514 says the by-election rule is
  unchanged: while too few are seated for a quorum of all the seats, an election is called, so
  vacancies are still sought. It preferred that to capping seats below the electorate, and left the
  small electorate as an open question. The electorate test at elections.rs:203 would also leave a
  hamlet of 4 with 2 seated until the term ends, with no by-election. The return on an empty
  electorate is safe and cheap. The second half should wait for a reading after LAWS1 and, if made,
  be recorded as an amendment of that entry.
- CoinIdle's sibling StoreIdle, raised also when a law names an office, is enough. **In the code:**
  It is half of the pair. When the store cannot pay, work_unpaid is raised only if a law asks for
  common work (population/polity.rs:3939), and the list behind common_work names no office
  (:3918-3932). A store that pays only a watcher and a teacher could fail silently and answer
  nothing.
- A road reuses lay_approach's several-cell way, Keeper::Polity and WaySiteSave with a cell list, so
  B24b is an extension of BuildWay. **In the code:** The keeper, the segments and the equal shares
  can be reused, but the choosing cannot. public_way finds a site only from waits households hold at
  a single-cart stretch (population/way_works.rs:378-460, cause Width) and picks one cell. A road
  between places needs its own site search, its own worth from tonnes and hours moved, and upkeep.
  That is the larger part of the work, and it belongs with B23's cart travel times. The scout names
  the condition but sizes the rest as reuse.
- Not checked: whether trips are counted for roads in a household-resolved day. **In the code:**
  They are, for walks. A household-resolved Walk step calls start_walk
  (population/resolution.rs:1203-1216), which calls count_going (population.rs:8330). Journeys to
  other places are not taken there (NOT_TAKEN, resolution.rs:149-160), so walks inside a settlement
  count and trade between places does not.

### Left out, and would sink it

- The plan has no answer for 'built and changes nothing'. Kilograms paid can rise while no well,
  crossing, school or lamp is added. The reading must count common works begun, finished and
  abandoned, hours asked against hours given, days each office was served, and refuse rounds run,
  before and after.
- A service census should come before any code: after LAWS1, on m10's save lived on
  household-resolved, how many of each kind of law are proposed, passed and finished, and what stops
  the rest (no issue, no quorum, no knower, no material, no hours). Pay is assumed to be the stop
  and nobody has shown it. The three crossings agreed in m10 are the test case, and the scout did
  not learn whether they were finished.
- The metal.rs test that ties pay_work to coin and CoinIdle
  (kernel/crates/civ-sim/tests/metal.rs:775-789) is a good model for the new template's own test. No
  proof listed runs through a template in the shipped content with its real id.
- Two pay laws can stand together, and hours the first cannot pay go to the next, oldest law first
  (mint.rs:405-420, 544-580). A village with coin and grain laws pays grain only after coin runs
  out. Which pays first depends on which passed first. The brief does not mention it and no scene
  tests it.
- learning.rs:206 asks only whether a pay law exists, not whether the store can pay. A grain law at
  its floor would still draw children to study for an office that pays nothing.
- The lamplighter's pay needs a rule. light_lamp is given no minutes and returns early when the fuel
  is short (lamps.rs:186-233), so the hours must be passed in, and it must be settled whether a
  round that lit nothing is paid.
- If the empty-electorate return is added, dead polities are still stepped each midnight, and old
  elections and laws are kept for ever. For worlds that go on for ever the real mend is to stop
  stepping and trim a polity nobody lives in, with L10. I found nothing in elections.rs that ends
  one, and did not read all of polity.rs for it.
- Paying in a food makes a law of duties into a transfer from growers to those with spare hours. The
  paired reading should show what growers, labourers and those who ask for relief each gain or lose,
  not one inequality figure.
- The first sewer, well, bank and wire laws may already be passable once LAWS1 lands. A builder
  should not start B24a until that reading shows a service stopped for want of pay.
- Not checked by me: nothing was built or run; I did not decode m10's save, so the 374, 652, 230,
  8,845 kg, 318 asks and 753 kg are the scout's figures; I did not trace an unfinished crossing in a
  lived world, and I did not read the B17 or B06 branches beyond their changed-file lists.

### State (as the reader had it)

Not ready as written. Part 1 (B24a: the store can pay in food, and pays the offices it already asks
for) can start as soon as LAWS1 and the shorter midnight (mid1) land. The rest splits into B24b
roads (after B12 and B23), B24c clinic, school building and power house (after B13 and B21), a
polity-owned power station (after B17 and B21) and B24d shares (after B11). A new general `service`
policy should not be built: most of the services it lists already exist as separate laws.

### Decision (as the reader had it)

Choice: how should services by law be built?
(A) One general `service` policy with rows, as the spec says: a second way to do what KeepSchool,
KeepWatch, KeepRegister, LightStreets, CollectRefuse, CommonStore and RaiseBuilding (sickhouse)
already do. It needs a new save table and new forecasts.
(B) Keep the existing laws and let the store pay for them in food: one content rule, one template,
one issue, and pay calls where offices give hours.
(C) Do nothing until B11 and B13.
Recommended: B. In m10's save one village's store holds 8,845 kg of grain, has given no relief, and
has three crossings agreed by law, yet it can pay nobody because pay must be a money. `pay_work` was
never proposed there. B removes that block in both day modes with no new save table. Add a general
row only when a service appears that no existing law covers.

### Can start now (as the reader had them)

- Step 1, elections: call no election where the electorate is empty, and stop calling again a
  council that its electorate is too small to fill. It touches population/elections.rs and
  tests/council.rs. Neither file is in the LAWS1 or mid1 diffs I read. No save change.
- Step 2, content check: let a `pay_work` template name a food as well as a money. It touches
  civ-content/src/lib.rs (about :1400-1409) and policy.rs. It changes no world until a template uses
  it.
- Not yet: steps 3-6 touch population/polity.rs or sit beside it, and the mid1 worktree has about
  200 changed lines there. They also show nothing away from the view until LAWS1 lands.

### Stale in the spec (as the reader had them)

- Spec: 'services by law: one general policy'. The code already has 50 policy kinds
  (civ-agents/src/polity.rs:17). They cover store with levy and relief, storekeeper, watch,
  crossings, wells, banks, passing places, track, lamps, school, register, refuse round, sewers,
  tips, a line of current, and raised storehouse, hall, tower and sickhouse.
- Spec: 'relief for the hungry' as a new row. It exists: CommonStore, `relief_option` and
  `give_relief` (population/polity.rs:6892 and :6926), and Ask is lived in a household-resolved day.
  In m10 one polity answered 318 asks with 753 kg.
- Spec: 'paid from the common store by taxes that exist'. The levy falls on threshed grain only
  (population/polity.rs:6658) unless a law takes money for it, and duty on goods bought elsewhere.
  But pay may only be a money (civ-content/src/lib.rs about :1400-1409), so a grain store cannot
  pay.
- Spec: 'hires named people; posts fall empty if the store cannot pay'. Offices are filled now
  whether or not they are paid. Carers, the schoolteacher, the registrar and the refuse round are
  paid where a pay law is in force. I found no pay call in watch.rs or lamps.rs.
- Spec files: `content/later/policy/*.toml` does not exist yet. The loader picks a definition by its
  `kind` for any pack (civ-content/src/lib.rs, `compile_table`), so a policy file there should load.
  I did not run it.
- Spec: 'police (built on the watch)' and 'post (built on letters)'. The watch already exists.
  Letters between places have no carriers in a household-resolved day until B12, because Carry and
  Move are not taken there.
- Spec: 'fire crew'. Douse is not taken in a household-resolved day (resolution.rs), so a crew would
  only show in detail.
- Spec: 'OWNS population.rs, firm.rs, market.rs and polity.rs in wave F'. Part 1 needs none of
  firm.rs or market.rs.
- Spec: 'today a firm has one owning household' at population/firm.rs:265-272 is right. The stored
  field is civ-agents/src/firm.rs:269.
- The task's `payments.rs` is civ-agents/src/population/payments.rs. It carries only payments owed
  under agreements between polities, not wages.
- L04 `ledger.rs` is the ledger of transfers between holders (households, firms, polities and
  others). It adds no shared ownership.
- wave-g-prep.md: 'elections nobody stood for, mostly in places of 1-3 adults'. Decoding m10's save
  gives 374 of 652. The 1-3 is the number seated. The five living hamlets have 4, 5, 5, 8 and 8
  adults.
- 230 of those 374 elections were considered by nobody at all. All 230 are in three places where
  nobody lives in the save (polities 291, 9341 and 10068). Only 79 are in living hamlets.
- wave-f-prep.md's claim holds that nothing yet needs more than one owner has, so shares have no
  buyer before B11.

### Steps (as the reader had them)

- 1. Elections that cannot do anything (population/elections.rs `call_election`). Return early when
  the electorate is empty. Work out `too_few` against min(seats, electorate) instead of the seats
  alone. Today a hamlet of 4 with 9 seats needs 5 seated and is called again about every 15 days for
  ever. No save change. Record it in PROJECT_PLAN.md section 9.
- 2. Pay in food (civ-content lib.rs and policy.rs, PayDef's doc comment in polity.rs). `pay.good`
  may name a money or a food that is not kept back. Refuse anything else. Update content/README.md
  and raise the content API number if the house rule asks for it.
- 3. A floor under the store (population/mint.rs). One helper gives what a store may pay out of a
  good. For a money it is all of it. For a food it is what lies above `relief_days` of food for
  everyone in the polity, when a CommonStore law is in force. Use it in `pay_for_work`,
  `pay_forecasts` and `work_unpaid`.
- 4. The law people can propose. Append IssueKind StoreIdle, code 45: the store holds food above its
  floor while a law asks for common work or names an office. Raise it beside CoinIdle
  (population/polity.rs about :3914-3936). Add content/core/policy/pay_work_in_grain.toml: grain,
  about 0.5 kg an hour (a tuning value). The forecast is the existing even share, taken above the
  floor. Add the code to persist/agents.rs both ways (:2784 and :2837).
- 5. Pay the offices that give hours and get nothing: call `pay_for_work` from `stood_watch`
  (watch.rs) and from the lamplighter's round (lamps.rs). `stood_watch` needs `ctx` passed in. Leave
  the storekeeper unpaid: that office records no hours that I found.
- 6. Read it: one paired dashboard, plus a household-resolved run of m10's save after LAWS1. Count
  pay laws proposed and passed, kg paid, relief refused, and hunger. Stop here and look before B24b.
- 7. B24b road, after B12 (trips away from the view) and B23 (wheels that need 2 m). Extend BuildWay
  from one cell to a path between two places. Reuse `lay_approach`'s several-cell way and
  `Keeper::Polity`. Propose it only when hours lost on trips held exceed labour and upkeep. Append a
  cell list to WaySiteSave.
- 8. B24c after B21 and B13: arms in `loss_answered` (raising.rs:97) for a school (Untaught) and a
  power house, and the sickhouse using B13's medicines from the store. That is the clinic. A station
  owned by a polity needs B17's drive code to accept a polity as holder.
- 9. B24d shares, after B11 shows a works held back by its owner's means: an additive share list on
  Firm, with an old owner as one share of the whole. Gain is paid by share, and inheritance and sale
  use existing transfers.
- Deepen later: a fire crew away from the view, post between places, taxes on wages, watcher numbers
  per hundred, work-hours and safety laws, a market in shares, pay that adjusts to unfilled work.

### Touchpoints (as the reader had them)

- /home/user/tce-mig/kernel/crates/civ-agents/src/population/elections.rs: `call_election` :179
  (`too_few`), `election_step` :125, `electorate` :63
- /home/user/tce-mig/kernel/crates/civ-content/src/lib.rs about :1400-1409 (`pay.good` must name a
  money)
- /home/user/tce-mig/kernel/crates/civ-content/src/policy.rs :1654-1668 (pay checks)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/mint.rs: `work_pays_of`,
  `pay_for_work`, `pay_forecasts`, `work_unpaid`
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/polity.rs: issues :3914-3941, PayWork
  gain :1087, PayWork moves :4626. Shared with mid1.
- /home/user/tce-mig/kernel/crates/civ-agents/src/polity.rs: IssueKind :369 with its list, name and
  words; PayDef :1272
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/watch.rs: `stood_watch`; and lamps.rs
- /home/user/tce-mig/kernel/crates/civ-sim/src/persist/agents.rs :2784-2799 and :2837-2852 (issue
  codes)
- /home/user/tce-mig/content/core/policy/pay_work_in_grain.toml (new), beside pay_work.toml
- Tests: /home/user/tce-mig/kernel/crates/civ-sim/tests/council.rs, metal.rs (pay scenes from :752),
  polity.rs, resolution.rs. LAWS1 is changing resolution.rs.
- Later, B24b: population/way_works.rs `public_way` :370, `begin_public_way` :501, `lay_approach`;
  tce_save.fbs `WaySiteSave` :2197
- Later, B24c: population/raising.rs `loss_answered` :97; population/wires.rs `turns_dynamo` :84
  (looks for a household owner); civ-land/src/power.rs :35

### Risks (as the reader had them)

- Paying in grain can empty a store before a lean year. The floor guards against it. Read hunger and
  unanswered asks in the pair, not only pay.
- The levy falls on growers and pay goes to whoever gives hours, so the law moves food between
  households. That is the people's choice, but inequality must be reported.
- The forecast is an even share of what the store holds. It ignores who gives the hours, so everyone
  looks like a gainer. This is already so for coin; with grain it will matter more often.
- Every new template raises the chance that something is proposed at all, because the weekly choice
  is one softmax over all moves (PROJECT_PLAN.md line 19513, F1). Add one template, not several.
- After LAWS1 a council with one person seated decides alone, because quorum is counted against
  those seated. Hamlets will pass laws on one voice. The rule does what it says, but it needs
  reading.
- Step 1 changes election history, and with it the digests of worlds that have such councils. Check
  that councils in full villages keep the same elections.
- Clash: mid1 changes population/polity.rs, raising.rs and duties.rs, and LAWS1 changes
  population.rs and resolution.rs. Start steps 3-5 from a head that holds both.
- Cost: `members_of_polity` scans everyone for each polity every day, and laws and elections are
  never removed. More laws make both worse in large worlds; L10 and mid1 are the cure.
- Roads built before B12 would sit unused away from the view: no cart trips are taken there, so no
  waits are recorded and nobody would propose one.

### Proofs (as the reader had them)

- council.rs: a settlement whose council has 9 seats and whose people have all gone calls no
  election in 60 days. Before the change it calls one about every 15 days.
- council.rs: 4 adults, 9 seats, 2 seated: no `TooFewSat` election in 60 days. Before, they are
  called again. With 1 seated they are still called again.
- council.rs: the existing scenes for a council too few sat for, nobody stood for, and copied with
  no law pass unchanged.
- civ-content: a `pay_work` template naming grain loads, and one naming a hoe is refused with E3001.
  Before, grain is refused.
- Scene: a store with grain and no coin, a pay-in-grain law and a well being dug. The digger's
  household receives hours times the rate, the store falls by the same amount, and grain over all
  holders is conserved. Before, nothing is paid.
- Scene: the same store just above its relief floor pays down to the floor and no further, and a
  hungry household's ask is still answered.
- Scene: with grain above the floor and common work in force, a household proposes the law and a
  gathering passes or refuses it. With the store at the floor it is not proposed.
- Scene: a watcher under a pay law is paid for a night's round, in a detailed day and in a
  household-resolved day.
- A world with no such template or council keeps its digests. An older save loads and its laws are
  unchanged.
- Paired dashboards on step 4: population, hunger, relief refused, tax share and inequality reported
  side by side.

### What held under attack

- Do not build a general `service` policy. PolicyKind has 50 kinds (civ-agents/src/polity.rs:17
  onwards, counted), and store, relief, watch, school, register, lamps, wells, sewers, refuse round,
  sickhouse and a line of current are among them.
- `pay.good` must name a money today: civ-content/src/lib.rs about :1400-1415 refuses any other good
  with E3001.
- A store that holds only grain and has no pay law never reaches a pay law. CoinIdle asks for money
  in the store (population/polity.rs:3914-3936) and WorkUnpaid asks for a pay law already in force
  (mint.rs:667-687). Pay in notes redeemable for grain exists, but it answers only WorkUnpaid.
- Carers, the schoolteacher, the registrar and the refuse round call pay_for_work (sickhouse.rs:277,
  school.rs:158, register.rs:258, rounds.rs:781). The watch and the lamplighter do not
  (watch.rs:144-165; lamps.rs:186-250, read in full).
- Watch, Light, Rounds, Teach, Tend, Call, Raise, Way, Well, Bridge and Ask are taken in a
  household-resolved day. Douse, Carry, Fetch, Visit and Move are not
  (population/resolution.rs:104-160).
- Watch and lamp work in a household-resolved day ends through the same end_step as a detailed day
  (resolution.rs:1217-1230; population.rs:8829-8850), and Watch and Light are taken at most once a
  day (ONCE, resolution.rs:164-181). Paying there should not pay twice.
- Payment moves through transfer with the Wage channel and is capped at what the store holds
  (mint.rs:527-583).
- The recall repeats about every 15 days while too few sit: stand_days is 7, the election closes the
  day after, and it is called again 7 days later (elections.rs:194-206; early_farmers.toml:1627).
- The election scenes in council.rs should survive step 1. Both use 5 seats in a village of more
  than 10 adults (council.rs:813-895, 926-1020), where min(seats, electorate) is still 5.
- IssueKind codes end at 44, so 45 is next (persist/agents.rs:2805, 2858).
- LAWS1 and mid1 touch neither elections.rs nor council.rs, and mid1 has about 200 changed lines in
  population/polity.rs (read-only git diff --stat in both worktrees).
- A station must belong to a household. turns_dynamo compares an installation's owner with a
  household's id (wires.rs:84-99), and public_current looks only among households
  (wires.rs:235-247). A town power station does need new ownership code after B17.
- A school building or a power house has no measured loss behind it yet. loss_answered covers store,
  hall, sickhouse and tower only (raising.rs:97-130).
- The levy falls on threshed grain and may be paid in money where the law takes it
  (population/polity.rs:6658-6780). Relief exists as relief_option and give_relief (:6892, :6926).
- Shares wait for B11: nothing yet needs more than one owner has.

### Not checked

- I built and ran nothing. Every proof above is a plan, not a result.
- When polities 291, 9341 and 10068 lost their people. The save shows nobody living there in year
  15; I infer that the elections nobody considered fell after they emptied.
- Whether m10's hamlets would pass laws once LAWS1 lands. In the save all five living hamlets have
  1-3 people seated, so failed elections alone would not keep services from being voted. Only one
  law has passed in the seven hamlets (those five and two now empty).
- Whether three crossings agreed by law in m10's first village were ever finished, and how many
  hours were given to them.
- The lamplighter's code: I searched lamps.rs for a pay call and found none, but did not read the
  whole file.
- Whether `stood_watch` is called from the household-resolved day exactly once a night.
- Whether 0.5 kg an hour is a fair rate. It is my suggestion, not from research.
- Whether trips are counted for roads (`count_going`) in a household-resolved day.
- The web pages: a search found no issue names in web/src, but I did not read how laws are shown
  there.
- The b17, b06 and l02a branches in detail. Their diffs against this head also show older bases, so
  I judged overlap only for LAWS1 and mid1.
- The size of the stance and review cost once gatherings are well attended.

## B15 and B26. Electronics and beyond, and machines nobody wrote

### The sceptic's verdict (stands over the rest)

Half right. Refusing A is correct, and so is the ordering rule: one row at a time, each only when it
has a reader and a buyer. But by that same rule wireless should not come first. Its buyer is a rare
trader's errand, which is not walked at all in skipped time, and nobody weighs what the set costs.
The reason given against 15 rows is also misread: 0.5 % is processor time, not people's work.

What would go wrong with B as written: a good builder spends a branch on wireless, every scene
passes, and lived worlds show no sets. If one is made, the observer says it is idle. The sun lamp
then gives unlimited light, or turns into a save change nobody planned.

I would choose otherwise, in this order:
1. Now, documents only: correct the B15 and B26 text and record the limits. Keep nuclear, relay and
  fusion on the deepen-later list.
2. Now, exact: run the sleeping-rows probe already agreed under B16, then make decisions walk only
  the goods, recipes and activities a household holds, knows or wants. Every row of the far end pays
  this cost, so it opens the arc more than any one good.
3. Next, B14's levels under physical ceilings. They let people keep improving without new rows.
4. B26 as one slice after B20 makes `work` live, checker and living half together. Before that, only
  a throwaway table inside a test, to print which machines would be accepted. If the list is just
  threshing and pounding, widen the motions or find a way to take power to the field first.
5. Wireless after B12's journeys. First take a count that changes nothing: how many errands in a
  many-settlement world would have asked if every pair of settlements were joined. If it is a
  handful a year, leave it on the deepen-later list. If it is built, include reach in the want, stop
  the whole-world scan per decision, do not want the wired instrument as well, and mend look.rs and
  frames/buildings.rs.
6. The sun lamp or panel after the transistor step, with its used charge saved, or as a source of
  current feeding the existing lines.

The computer stays shut until something wants a `know` good. The owner's question about showing the
far end early is best met by a labelled scenario (B10), as the scout says.

### What the reader had wrong

- Each unknown invention draws about 0.5 % of people's work, so 15 unused goods would slow finding.
  **In the code:** Misread, and it carries the case for option B. The figure is processor cost, not
  in-world labour. PROJECT_PLAN.md:13472-13478: 60 extra inventions made 'the people's own code 30 %
  more instructions', because each decision walks every good, recipe and activity. See also
  docs/briefs/breadth-first.md:324-326. It does not slow finding or take anybody's hours. The cost
  is real, but the cure is walking only what a household holds, knows or wants. The wireless row
  pays the same cost in every world from day one.
- Wireless is nearly ready and does a present job, so build it first. **In the code:** In skipped
  time that job does not exist. `Behavior::Fetch` is in NOT_TAKEN for household days
  (kernel/crates/civ-agents/src/population/resolution.rs:149-160), and centuries are lived mostly in
  such days (breadth-first-slices.md, B12 GOAL). Offers are still reviewed at midnight
  (population.rs:11436-11439), so an errand can be planned, a telegram paid for and answered, and
  nobody walks. Until B12's journeys land, wireless works only in Detailed places. The scout names
  no wait on B12.
- Its use is 'a household about to walk to a far market'. **In the code:** It is narrower. An errand
  is a trader's trip: goods the household is NOT short of itself, bought there because its own
  market wants them (population/market.rs:2918-2932). wave-f-prep.md:912-913 records 12 to 70
  purchases between settlements over years. The risk 'may see little use' understates this. The
  default to expect is none.
- `telegraph_route` runs per household decision, and is the speed risk. **In the code:** It is
  called only from `telegraph_ask` (telegraph.rs:450), whose only live caller is a household's offer
  review (market.rs:1267-1271). That runs at midnight on the household's review day
  (market.rs:1075-1092), and only when an errand is planned. So the builder is guarding the wrong
  place.
- `wants_instrument` in drive.rs needs no change. **In the code:** It has three faults here. (1) It
  scans every member of every household until someone in another settlement knows the technique
  (drive.rs:248-257), and it is called from each decision through `cap_power_wants`
  (population.rs:6070; also market.rs:660, 909 and picking.rs:563). While a find is known in one
  settlement only, each decision in a knowing and writing household scans the whole world. At
  1,000,000 people that is the real cost risk. (2) It asks nothing about distance, so a set is
  wanted where the only other knower is out of reach. (3) It runs once per good. As wireless
  requires telegraphy, its knowers would want both instruments, one of each.
- Make a list of offices with sets once a day and do not save it. **In the code:** Unsafe as worded.
  If the list is made at midnight and a set is built later that day, a world saved and loaded that
  evening rebuilds a different list and can live on differently. civ-sim/tests/going_on_alike.rs
  guards against this. Build it inside the `review_offers` pass and drop it there; `telegrams_due`
  can test its own two offices directly. A new Population field must also be classed in the L04
  ledger (population/ward.rs), which the scout does not mention.
- The sun lamp needs only a `[light]` with a daily charge, and `lamp_of` gives that charge's
  minutes. **In the code:** This makes free light. `lamp_of` is a pure read of stores
  (population.rs:11847-11862). What limits a lamp today is fuel taken from stores after each session
  (population.rs:9464-9470). With no fuel, every session and every member would get the whole charge
  again. The charge used today must be kept and saved, so 'no save change' fails. The scout's own
  proof, 'works after dark for the charge's minutes and then stops', would fail.
- The sun lamp's silicon can come from flint and coke, under electrical_work, requiring dynamo and
  steel making. **In the code:** The research says otherwise.
  research/07-technology/13-modern-tech.md:337 (E13) asks for high-purity semiconductor processing,
  junction fabrication, contacts and encapsulation. breadth-first.md:201 puts the transistor before
  the panel. Silica reduced with coke gives metal, not a cell. Placing the panel second, before the
  transistor and with glass folded in, skips the hard step.
- A valve or transistor must be a part, never a good, because E3010 refuses a good without a use.
  **In the code:** E3010 does not refuse parts. `used` marks any input or tool of a recipe whose
  output has a use (civ-content/src/reach.rs, loop from about :498), and the E3010 message says
  'nothing with a use is made of it' (civ-content/src/lib.rs:816-827). Only a valve that nothing is
  made from is refused. The review rule 'refuse any part made a good of its own' would ban an
  ordinary supply chain. Folding parts in is still the coarse choice, but for row cost, not the
  loader.
- B26a: speed is drive kW x efficiency / need. **In the code:** If efficiency means the drive's, it
  is counted twice. `rated_kw` is already what the drive delivers (civ-content/src/good.rs:165-170;
  params.rs:556-562; capped after efficiency in civ-land/src/power.rs:53). Only the motion's own
  efficiency belongs here. An exhaustive test written from the same formula would not catch this.
- B26b: a row is freed when nobody knows or holds it. **In the code:** This conflicts with the
  earlier pass without saying so. wave-e-prep.md (B16, 'Forgetting'): 'the row stays. Never drop
  rows at load, or a loaded world may stop going on alike.' Household stores and technique numbers
  are dense indexes. Freeing a row means renumbering or reusing slots in stores, markets and
  knowledge. A limit on rows in use is agreed (breadth-first-slices.md:648); how a slot is reused is
  not solved.

### Left out, and would sink it

- WOULD SINK IT: nobody finds it. Routine work counts only 1 % of its hours toward a find
  (content/core/people/early_farmers.toml:533), and wireless would be tried only at the forge and at
  axe casting. Ten families need about 4 kg of new bar a year at 6 h a kg. By my sum, 3,000 people
  give some 1,600 forging hours, so about 16 h a year count against a mean of about 433,000 h. The
  spare-hour sessions B06 adds are the only real path. PROJECT_PLAN's reach report already puts the
  dynamo at 66 years of a thousand people's trying at the very best, with wireless after that. A
  paired default run will show 0 sets and prove nothing. The brief needs a scene, or a world taught
  the technique.
- BUILT BUT CHANGING NOTHING: nobody weighs a set's cost. It takes about 300 h with works and 503 h
  by hand (what-machines-cost.md). A telegram earns 125 kcal of food, about 0.05 h by my sum from
  the family's year. That is thousands of telegrams to repay one set. The reader calls 'nobody
  weighs' a non-issue; a knowing household would spend a season's hours on a set that never pays.
- THE REACH FIGURE is missing. It decides everything: hearths are 3 to 6 km apart, so any generous
  figure joins the whole map and any early-spark figure may join none. The research gives none, so
  it must be written as an authoring prior with a stated reason.
- THE OBSERVER would call every wireless office idle. look.rs:171-172, 224-229 and 292-293 count an
  instrument in use only where a whole wire ends, and `why` says 'in use where a whole line runs
  from it'. frames/buildings.rs:1056-1080 would say 'no wire strung yet'. Neither file is in the
  touchpoints. The Progress page would show built and unused.
- A set never wears by office use: telegraph.rs calls no wear, and `make::wear` is applied to a
  recipe's tools and to lamps. Operators' hours are not taken from their day either (PROJECT_PLAN.md
  M11c, 'Simplified'). So once made it is free for ever.
- B26's identity holds one useless part: each activity has one `[motion]`, so motion adds nothing.
  What is left is activity x material x size, one list the same in every world. That is the fault
  wave-e's sceptic found in B16's list of 24. The brief should state the count and what comes after
  it runs out.
- B26a may accept almost nothing. A fixed drive cannot reach fields, woods or pits, which rules out
  prepare_field, reap, cut_poles, dig_* and quarry_stone. Grinding and forging already have
  machines. Threshing and pounding look like the only gaps left. Print the accepted list before
  anyone writes `[motion]` on some 15 files.
- `[motion]` read by nothing, plus a `compose()` that nothing calls, is dead content and dead code
  in a kernel other builders are changing. It would also take a content API number. The table can
  live in the test until B26b needs it.
- How the arc goes on is not answered beyond B26. The cheap answer that never uses up rows is B14's
  levels: hours and declared fuel per settlement and technique, each under a ceiling, which
  wave-e-prep.md already put first. The scout does not place them.
- Homes that differ from the scene: the wire path needs ways with leave, wireless does not. A set
  would therefore also cross borders and hostile polities. No rule or test is named for that.
- I did not build, run or measure anything. My hour sums are hand arithmetic. I read wave-c, wave-d,
  wave-f, wave-g and mill-and-scale by search and in part, not whole. I did not check whether
  telegrams are sent in any lived world.

### State (as the reader had it)

Not ready as written. B15 is one L slice of about 15 goods, and most would do nothing or be refused
at load:
- `LIVE` is empty at head (kernel/crates/civ-agents/src/effects.rs:70). B06's branch adds only
  `know`, and its reach.rs leaves `know` goods out of what anyone wants.
- `tell` and `hands` have no reader. `serve` waits for B05 and `work` for B20.

Two small parts are nearly ready, because they use marks the loader already counts as useful
(`[telegraph]` and `[light]`, civ-content/src/reach.rs:474-476): a wireless telegraph set and a sun
lamp. The checking half of B26 can also start now as pure code. Living composed machines wait for
ADR-0049 and a live `work` verb, not for B15.

The seven things asked about, smallest honest form:
1. WIRELESS (first). A spark set with a detector, no valve. It is made of copper, iron and timber,
  which exist. It does the telegraph office's present job with no wire: a household asks what a far
  market offers before it walks there.
2. VALVE. A part, never a good of its own (E3010 refuses a good without a use). It needs glass,
  which is not in the content. Its later use is a home receiver, once `tell` has a reader.
3. TRANSISTOR. Also a part: a second, cheaper way to make the set or receiver, and a prerequisite
  for the computer.
4. COMPUTER. One good with `know` on one skill, capped at 2.0 with all other aids (B06 branch). It
  waits until somebody can want a `know` good.
5. SOLAR CELL. First as a sun lamp for one home: panel, cells and lamp in one good, with no dynamo,
  line or fuel. Later as a source of current.
6. NUCLEAR HEAT. A place's station with a turbine and its own element-fuel field. Far too large for
  these places today.
7. ROCKET. Only a part inside one orbital relay file.

NOBODY WOULD WANT THESE in a world of a few thousand people:
- Transistor alone.
- Computer, until schools, records or paid research want it.
- Nuclear heat. A home asks 0.2 kW and a line carries 6 kW. The first station (Obninsk; 5 MW from
  general knowledge) would light about 25,000 homes.
- Rocket and relay. Places lie a few kilometres apart, which a spark set covers.

WHAT WOULD CHANGE IT: tens of thousands of people on one network, works that draw current all day,
shared or public ownership (B24), paid research (B14b), and settlements too far apart for a ground
set.

### Decision (as the reader had it)

How should the far end be built?
A. B15 as written: about 15 goods at once after B12, B13, B14 and B23.
B. Split it. Wireless first, then the sun lamp, then the B26 checker and composed machines ahead of
  the rest of B15. Computer, current from panels, robots and network follow when each has a reader
  and a buyer. Nuclear, relay and fusion stay on the deepen-later list with their limits written
  down.
C. Only the knowledge start `Computing`, with nothing to make.

Recommended: B. Each unknown invention draws about 0.5 % of people's work
(docs/briefs/breadth-first.md), so 15 goods nobody can use would slow worlds and add nothing to
life. B26 is also what lets the arc go on without a list, and it needs motions, drives, materials
and a live `work` verb, none of which come from B15.

Not mine to decide: whether nuclear and the relay should be visible soon even if no world of a few
thousand would build them. If the owner wants that, a labelled B10 scenario is the honest place.

### Can start now (as the reader had them)

- Correct the B15 and B26 text in docs/briefs/breadth-first-slices.md (:749-810): the split, the
  order, the stale points below. No code.
- B26 step 1, pure code, nothing lives by it: an optional `[motion]` block on activities, and a new
  module that joins motion x drive x material into a candidate and refuses it on energy, speed,
  strength, mass or no saving. An exhaustive test covers every join. It edits
  civ-content/src/activity.rs and `ActivityDef` in civ-agents/src/params.rs, so agree the content
  API number first (248 at head, 249 B17, 250 B06).
- Wireless, code half: an optional `wireless_m` on `[telegraph]`, and offices joined by wire OR by
  reach in population/telegraph.rs. I read no running builder's brief that names that file; confirm
  before starting. No save or wire change is needed, since a telegram stores only its near and far
  office.
- Wireless, content half, once the mark exists: content/later/invention/wireless_telegraph.toml from
  copper, iron and timber, plus its lines in `use_of`, `NOT_BY_HOURS` and `HELD` in
  kernel/crates/civ-content/tests/later.rs. The core instrument is the pattern: 60 h, 10 kg copper,
  8 kg iron, 4 kg timber.
- Sun lamp, code half: a `[light]` that names no fuel but a daily charge. Agree with B06 and B17
  first, because population.rs holds the want rule.
- Not startable now: computer, robots, network, pocket telephone, nuclear, relay, fusion, tank food,
  slower ageing. Each lacks a reader, a buyer or its materials.

### Stale in the spec (as the reader had them)

- B15 `kernel/crates/civ-agents/tests/physics.rs`, also named by B26: civ-agents has no tests
  directory. The mass, heat and drive checks are in
  kernel/crates/civ-content/tests/later.rs:1110-1290.
- B15 `content/later/start/computing.toml`: there is no content/later/start directory. The start
  list is also asserted exactly in web/e2e/founding.spec.ts:39.
- B15 `population/hands.rs`, and B26 `composed.rs`, `designs.rs`, `civ-content/src/motion.rs` and
  `content/later/motion/`: none exist. These are new files, not edits.
- B15 'Waits for B23': no longer needed. Flight went to deepen-later, and the rocket is only a part
  inside the relay file.
- B15 'Solar panel (source sky)': wrong on B17's branch. There a `sky` drive turns a shaft and needs
  a whole dynamo to give current. B17's own PROJECT_PLAN entry says panels need a mark of their own.
- B15 'nuclear heat with a turbine': no slice supplies the turbine. B25 dropped it and pointed to
  B15, so B15 owns it.
- B15 'storage': there is no battery slice either, and wave-d-prep.md found a battery refused
  (E3010) for want of a use.
- B15 'Transistor ... computer (`know`)' as goods: a transistor alone has no use and is refused
  (E3010). A `know` good loads after B06 but nobody sets out to get one.
- B15 'none expected beyond existing tables': true for wireless; not for a reactor's fuel in stores
  if it needs new state, nor for `hands` if minder and hours are recorded.
- B15 does not own radio or telephone, but B25 struck them on 2026-12-24. They now have no slice
  unless B15 takes them.
- breadth-first.md treats `know` and `tell` as live early: `LIVE` is `&[]` at head, `know` is on
  B06's branch only, and `tell` still has no agreed owner.
- B26 'Waits for: B15, B16': B15 is not needed. The B16 part it needs is ADR-0049, which B16's own
  changed note says a composed machine will settle.
- B26 'Cap by settlement and year as B16 does': B16's changed note rejects this, since a yearly cap
  has no bound over time. A limit on rows in use and coarse identity replace it.
- B26 'a drive (B17) gives turning or pull': on B17's branch any drive fills a power place, so the
  drive should not be part of a machine's identity.
- B26 'works through the `work` verb': not live. B20 is the slice that makes it live
  (breadth-first-slices.md:478).
- Still correct: fuel limit 1-60 MJ/kg (civ-content/src/good.rs:474-477), e50_h cap 600,000
  (reach.rs `MAX_E50_H`), and research 07-03:83-91 for joining parts.
- later.rs drive checks do not fit later machines: `STEAM_MOST` 0.05 is applied to every named fuel
  except coal gas, and `turned` is true for any source that is not fuel or water, so a sky or
  current drive is judged as a dynamo of 15-60 kg a kW.

### Steps (as the reader had them)

- 1. docs: rewrite B15 as B15a (wireless), B15b (sun lamp), B15c (receiver, transistor, computer,
  panel current, robots: each named with the reader it waits for) and a deepen-later list (nuclear,
  relay, fusion, station, tank food, slower ageing). Rewrite B26 as B26a (checker) and B26b
  (living). Correct the stale lines.
- 2. B15a code: `wireless_m: Option<f64>` in `TelegraphFile` and `GoodTelegraph`, with a range
  check. In telegraph.rs replace `wired` by `joined` (a whole wire, or both offices hold a set and
  lie within the smaller reach), and use it in `telegraph_route` and `telegrams_due`.
  `telegraph_reckonings` skips offices already joined. With no such good in the catalogue nothing is
  scanned and digests stay equal.
- 3. B15a content: content/later/invention/wireless_telegraph.toml. Route: telegraphy and dynamo;
  tried at forge_bar and cast_copper_axe; needs copper and iron; e50_h 300,000 as telegraphy (an
  authoring prior, say so in the file). Add its rows in later.rs.
- 4. B15b code: `[light]` takes either `fuel` with `kg_per_hour` or a daily charge in kWh. `lamp_of`
  gives it that charge's minutes. `light_hour_cost` counts wear only. The want also asks that it
  beat the best light the home has over the hours it is really lit, not only that an hour costs
  under one hour.
- 5. B15b content: a sun lamp. Its silicon can come from flint, which is dug today and is silica,
  reduced with coke or charcoal; about 2.1 kg of silica holds 1 kg of silicon. Its glass cover waits
  for a glass good, or is folded into the recipe and labelled a prior. Technique under
  electrical_work, requiring dynamo and steel making.
- 6. B26a: `[motion]` on the activities that move something (prepare_field, reap, thresh,
  grind_grain, cut_poles, fetch_water, dig_*, quarry_stone, forge_bar), as a kind and kWh per
  person-hour. A pure `compose()` returns speed, mass, hours and wear, or the reason for refusal.
  Nothing in the world calls it.
- 7. After B20 makes `work` live: ADR-0049, settled for composed machines. A record holds activity,
  motion, material and coarse size, with a link to its base. The world has a limit on rows in use,
  and a row is freed when nobody knows or holds it.
- 8. B26b: trying at the household's heaviest work (B06's tallies) may give a composed machine the
  finder could make from known drives, motions and materials. The draw has its own RNG key. A
  successful machine can itself be a base for the next one, better only up to the physical ceilings.
- 9. B15c, one row each and only when its reader exists: home receiver (`tell`, after B12 bounds
  price reports), computer (after B14b or schools can want a `know` good), panel current (after B17
  lands, a mark for current without a dynamo), robots (`hands`, agreed with whoever owns firm.rs).
- 10. Transistor as a second recipe for the set or receiver: first change `office_of`, which today
  asks the operator to know the technique of EVERY recipe making the instrument (telegraph.rs,
  `needs.iter().all`).

### Touchpoints (as the reader had them)

- /home/user/tce-mig/kernel/crates/civ-agents/src/population/telegraph.rs: `office_of`,
  `telegraph_reviews`, `telegraph_reckonings`, `wired`, `telegraph_route`, `telegrams_due`
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/drive.rs:227 `wants_instrument`: read
  only for wireless; it already asks that somebody in another settlement knows the technique. B17
  owns this file.
- /home/user/tce-mig/kernel/crates/civ-agents/src/params.rs: `GoodTelegraph`, `GoodLight`,
  `ActivityDef` (:273)
- /home/user/tce-mig/kernel/crates/civ-content/src/good.rs: `TelegraphFile`, `LightFile`, light
  range check (:523-526); later a separate element-fuel table
- /home/user/tce-mig/kernel/crates/civ-content/src/lib.rs:1764-1769 resolves `light.fuel` as
  required
- /home/user/tce-mig/kernel/crates/civ-content/src/reach.rs:372, 408, 474-486: lights and
  instruments count as wanted; lamp fuel is followed
- /home/user/tce-mig/kernel/crates/civ-agents/src/population.rs:6094-6130 (want for a light),
  :11846-11872 (`lamp_of`, `light_hour_cost`): B06 and others own parts of this file
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/shortfall.rs:126 and lamps.rs:299-304:
  both already skip a light with no fuel
- /home/user/tce-mig/kernel/crates/civ-content/src/activity.rs: `[motion]`
- New: /home/user/tce-mig/kernel/crates/civ-agents/src/composed.rs;
  /home/user/tce-mig/content/later/invention/wireless_telegraph.toml and sun_lamp.toml
- /home/user/tce-mig/kernel/crates/civ-content/tests/later.rs: `NOT_BY_HOURS` :104, `use_of` :645,
  `ENGINE_METAL_KG_KW`, `DYNAMO_METAL_KG_KW`, `STEAM_MOST` :1122-1131, `HELD` :1366
- Later: civ-agents/src/effects.rs `LIVE`; population/firm.rs for `hands`; wires.rs for panel
  current; civ-schema/schema/tce_save.fbs and civ-sim/src/persist/agents.rs for composed records

### Risks (as the reader had them)

- Wireless may see little use. It answers only a household about to walk to another market, and only
  where the chance of a wasted trip is worth more than the fee (`telegraph_ask`). A world with one
  settlement never uses it. Report counts; do not tune until it looks busy.
- Speed at scale. `telegraph_route` runs per household decision. Looking through every household of
  the far settlement for a set would be costly in large worlds. Build a small list of offices
  holding sets by settlement once a day; do not save it.
- The sun lamp could be wanted too easily. The present rule asks only that an hour of light cost
  under one hour of work, and dear goods with long lives pass that. what-machines-cost.md puts a
  home's lamp cost at about 48 hours a year, so a panel of a few thousand hours never repays itself.
- Fifteen rows at once would slow finding: each unknown invention draws about 0.5 % of people's
  work. Add rows one at a time.
- Composed machines can fill the catalogue. Goods sit in a dense list per household, and techniques
  have a u16 index. Do not make a good per machine before ADR-0049 sets a limit on rows in use.
- A machine 60 times faster is checked on energy only. A fixed machine cannot reap a field and a
  line does not reach one. The checker must know whether work happens at home or in the field.
- Physics in B15's LIMITS (fusion, tritium, panel 34 and 69 %, orbit 9.4 km/s, energy per bit) is
  not in the research reports. 07-13 covers history and needs, not these numbers. Label them general
  knowledge and check each when written.
- Overclaiming. Joining listed motions, drives and materials gives a large but finite set. Research
  07-03:380-386 and 07-01 section 5.6 both say so.

### Proofs (as the reader had them)

- Wireless joins: two settlements, an office with a set in each and no wire laid. A household's
  telegram is answered with the far market's offers. Fails today because `telegraph_route` reads
  only laid wires.
- Wireless has a reach: the same scene with the offices placed beyond the set's reach gives no
  route. With a set at one end only, no route either.
- No needless wire: two offices joined by sets never begin a wire. Fails today: the review would
  weigh one.
- Copper saved, in the test's text: 3 km of wire takes 0.62 x 3,000 = 1,860 kg of copper and 1,500 h
  of stringing (temperate_valley.toml:686-693); two sets of the present instrument's size take 20
  kg.
- Nothing moved: with no wireless good in the catalogue, digests equal over 60 days for a village
  and for a world of several settlements with wires.
- Second way: an office whose operator knows one of two recipes' techniques is still an office.
  Fails today (`needs.iter().all`). Land it with the transistor recipe.
- Sun lamp lights: a home with one and no tallow works after dark for the charge's minutes and then
  stops. Fails today, because `lamp_of` returns nothing without a fuel.
- Sun lamp energy: hours lit x power is at most panel area x yearly mean sun x efficiency, and
  efficiency is at most 34 %. A deliberately bad copy of the row must be refused.
- Sun lamp want: a home that already has a cheap lamp does not want a panel that never repays its
  cost.
- B26a exhaustive: every motion x activity x drive x material is either refused with a named reason
  or gives work at most drive kW x efficiency, speed at most 60 and mass at least its drive's and
  frame's. Mutants (efficiency 1.5, speed 100, mass 0) must fail. No world is run, so it is cheap.
- B26a yields something: at least one accepted machine for an activity that has none in content, and
  none for an activity without a motion.
- B26b later: found, made, used and learned next door in one scene; same seed gives the same
  machine; save and load on the day it is found; rows in use stay under the limit after a long
  forced run.

### What held under attack

- `LIVE` is empty at head (kernel/crates/civ-agents/src/effects.rs:70). B06's branch adds only
  `know`, capped at 2.0, and leaves `know` goods out of what anyone sets out to get.
- `telegraph_route` reads only laid wires, and `office_of` asks the operator to know the technique
  of every recipe making the instrument (telegraph.rs:101-108, 403-430). The transistor warning is
  right.
- Instruments and lights count as used and can be wanted in the reach check (reach.rs:372, 474-476),
  so a wireless instrument of core materials should load, once its technique is found at real work.
- The copper sum: 0.62 kg a metre x 3,000 m is 1,860 kg, and 0.5 h a metre is 1,500 h
  (temperate_valley.toml:686-693). Two instruments take 20 kg (build_telegraph_instrument.toml).
- No save change is needed for wireless: a telegram stores its near and far office, not a wire
  (telegraph.rs:483-494).
- T06 wireless comes before and apart from T07 the valve in the research
  (07-technology/13-modern-tech.md:365-366). It gives no reach or power figure. Glass is not a good
  in the content.
- `rows` in civ-content/tests/later.rs: use_of, NOT_BY_HOURS and HELD must each gain the new good.
  STEAM_MOST applies to every fuel but coal gas, and `turned` is true for any source that is not
  fuel or water (later.rs:1110-1290).
- Stale points: civ-agents has no tests directory; no content/later/start; panels need a mark of
  their own (B17's plan entry says so); MAX_E50_H is 600,000 (reach.rs:48).
- Nuclear heat, relay and computer have no buyer at this size. Hearths lie 3 to 6 km apart
  (PROJECT_PLAN.md:11792), and 5 MW over 0.2 kW is 25,000 homes; the 5 MW is general knowledge.
- Joining listed motions, drives and materials is a finite set, and the text must not say invention
  has no end (research 07-technology/03-tech-graph-design.md:380-386; breadth-first-slices.md B26).
- No running builder's branch or uncommitted work touches telegraph.rs or activity.rs. mid1 has
  uncommitted edits in market.rs and population.rs, and laws1 in population.rs.

### Not checked

- Nothing was built, run or measured. Every count of use, cost or speed is reading or arithmetic.
- Whether the telegraph is used at all in lived worlds today, or how often anybody runs errands
  between settlements.
- Whether a telegraph instrument wears with office hours, so how long a set really lasts.
- The hours a kilogram of copper costs. I give copper by weight and stringing by hours only.
- The nuclear comparison uses 5 MW for the first station, which is general knowledge; 07-13 names
  Obninsk but gives no figure. The silica-to-silicon ratio is chemistry, not from the reports.
- Real distances between settlements on default maps. My 'few kilometres' is carried over from
  earlier reading, not measured here.
- Running builders' uncommitted work. I read committed branches of B17 (855621df) and B06 (22e33932)
  only, and did not check that nobody else has telegraph.rs or activity.rs open.
- wave-c-prep.md, wave-f-prep.md and mill-and-scale-prep.md were searched by keyword, not read
  whole. Of wave-e-prep.md I read the B16 and B26 parts, and of wave-d-prep.md the B25 part and some
  of B12.
- civ-agents/src/population/firm.rs for how `hands` would lower hired hours, and civ-host/src/arc.rs
  for how it counts instruments.
- Whether `[motion]` figures can be sourced for each activity. The 75 W per person comes from the
  slice text.
- Bred and engineered crops, medicine, fusion, tank food, ageing and robots were not studied beyond
  finding that their verbs have no reader.

## B14 and B22. Ways that get better, and arms and protection

### The sceptic's verdict (stands over the rest)

Mostly agree on B14a, with one change. Disagree in part on B22.

B14a: keep the level with the settlement (choice A over B and C). C would repeat skill and cost far
more; B alone leaves daughter villages with nothing. But do not carry half of the hours for any one
knower who moves. That lets one marriage bring most of a town's level, and as ordered it brings
nothing when the last knower leaves. I would carry the old hours times the share of the old place's
knowers who moved, at most half, as the larger of the two and never a sum. A founding group then
brings real practice and one spouse brings little. Read the old hours before check_loss, queue
losses and carries, save them, and apply everything at one point at midnight after live_day.

The ceiling also needs a decision before building. With least_hours 0.6 and skill reaching 1.4, the
best hands gain at most about 16% and are finished at two fifths of the level. Either accept that
and word the page as the level's own share, not hours, or let the ceiling sit a stated step above
the skill's top (for example 1.4 / 0.75) and leave B16 room of its own. Choose half_h from a reading
of practice hours first. Fix the firm's hiring reckoning in the same commit as hours, or practised
towns will pay less.

Leave fuel (B14a-6) out of the first slice, as the scout half suggests. It touches many more readers
than listed, asking prices would not show it for kiln goods, and hours alone answer 'the place gets
better'. Put it on the deepen-later list or in its own later slice.

B22: do not start the [arms] block, protects and the saved lists now. They add a content block, a
save field and test edits, and change nothing until goods declare them and bands can go in household
days. That is the 'built but changes nothing' result the project wants to avoid. Do now only what is
useful by itself: the hurt_until index (built to catch up from the lists, so existing tests hold),
and one small lived commit that lets worn tools and metal axes count in a fight. Do the rest in one
piece with B22b, after B05, B08 and B12, when a household can want protection and a band can set out
at scale.

### What the reader had wrong

- Steps B14a-3 and B14a-5 work together: drop the row where check_loss records the technique as
  lost, and in knowledge_crossed give the new place half the old place's hours. **In the code:** In
  that order, nothing is carried when the last knower leaves, which is the case of a founding family
  or an emptied village. knowledge_crossed calls check_loss for the old place first
  (kernel/crates/civ-agents/src/population/knowledge.rs:914-919) and only then loops over what the
  movers know (:921-933). The exile path loses it even earlier: check_loss runs as they are sent
  away (population/life.rs:692), and knowledge_crossed runs later with check=false
  (population/moving.rs:779). Read the old hours before any loss, or queue both the loss and the
  carry until midnight. The scout's proof ('a knower's move brings half') would pass on a scene
  where another knower stays, and so miss this.
- 'The level table changes at midnight and nowhere else', and a save in mid-day, loaded, gives the
  same next midnights. **In the code:** The note contradicts itself. Rows are dropped inside
  check_loss, which runs at the moment of a death (population/life.rs:597) or a move
  (knowledge.rs:919), at any hour in a detailed day. If the choosing table is rebuilt from the saved
  rows on load, a world saved after a noon death reads the new level at once, while the world never
  saved reads the old one until midnight. The two then differ, which
  kernel/crates/civ-sim/tests/going_on_alike.rs:1 exists to forbid. Drops and carries must be queued
  and saved, then applied at midnight, or the table in use must be saved as well.
- A full level lowers hours to 0.6, with a ceiling of 1/least_hours or the skill's own top speed
  where that is higher; the page can say 'fires brick in 0.8 of the hours it first took'. **In the
  code:** For skilled hands the ceiling removes most of the gain. Pottery and smithing already reach
  speed 1.4 (content/core/skill/pottery.toml:8, smithing.toml:9), and 1/0.6 is 1.667. A master
  therefore gains at most 1.19 times in pace (about 16% fewer hours) and reaches the ceiling at L =
  0.4, that is H = two thirds of half_h. Practice after that changes nothing for them. Ways::pace
  (population/ways.rs:78-90) weighs a household's making at its best member, so the best hands'
  figure is the one that steers choices. B16, told to use the same ceiling, would have no hours left
  to save for those hands. The page's words would be wrong for a master. The proof 'hours differ by
  exactly the factor' also fails wherever the ceiling binds.
- Pace needs changing in six copies plus F01's Ways::speed, and is then complete. **In the code:**
  The six interpolate(&skill.speed) sites are right, but the firm's hiring plan prices work at raw
  unit_h and is not named. population/firm.rs:984 takes adds = (ask - inputs) / recipe.unit_h, where
  ask comes from own_costs, which would read the level; :1033 plans hours = wanted x unit_h. So as a
  town gets better its ask falls, the value added an hour is reckoned lower, and since the wage
  starts at adds x wage_share and is capped by adds, its works offer LESS pay and plan too many
  hours. In truth each hour makes more. Skill already has this fault; a town-wide level would spread
  it. B17's branch keeps the same lines (its firm.rs:1044 and :1093).
- B22a-2 moves spear 0.08 and axe 0.06 into an [arms] block, and 'the war tests pass unedited, no
  test edited'. **In the code:** The two cannot both hold. The unit tests in
  kernel/crates/civ-agents/src/war.rs build FightParams with land_spear: 1.0 (:649-653) and Fighter
  literals with holds: Holding::Spear (:612-627, :655). Removing land_axe and land_spear from
  FightParams (:435-436), or adding a field to Fighter, stops them compiling. Either keep the two
  numbers as the fallback and pass the arms beside the fighters, or say plainly that these tests'
  construction will change.
- B22a-1: an index 'kept as blows are recorded and rebuilt on load' is exact. **In the code:** It
  breaks an existing test. kernel/crates/civ-sim/tests/giving_up.rs:2100 pushes an Encounter
  straight into the public pop.order.encounters and then expects that person to be carried as hurt
  (:2120), without any recording call. The other writers are population/war.rs:1510,
  population/force.rs:221 and the loader (civ-sim/src/persist/agents.rs:7932, :8013). An index that
  catches up from the lengths of the two lists it has already read is exact for all of them; one
  kept at the recording call is not.
- B22a-5: 'A household with one iron axe fields one axe. Fails today.' Making metal axes count is
  the lived change. **In the code:** Only for an unworn axe. holdings counts tools with floor()
  (kernel/crates/civ-agents/src/population/war.rs:1329), and make::wear takes hours/life_h off the
  store at every session (civ-agents/src/make.rs:838-839). A lone iron axe used for one hour stands
  at 0.999 and counts as bare hands. So does a lone spear after one hunt (life 100 h,
  content/core/good/spear.toml). Work itself treats 0.02 of a tool as usable (decide.rs:842). The
  proof would pass on a fresh axe while lived worlds changed little. The floor must be dealt with,
  in its own commit, because it also changes fights with today's spears and axes.
- Fuel touchpoints are make.rs (check, take, ash, give), BatchSave, population.rs:9403 and
  firm.rs:646, with pricing. **In the code:** Several more places read a recipe's fuel, and they
  would keep or want the full amount while making burned less. They are: works_fuel_keep, what a
  works holds back (population/market.rs:1052-1057); the made_of helper behind wanted materials
  (population/market.rs:3834); keep_made_of's callers (:939); the shortfall walk
  (population/shortfall.rs:113, :198); the firm's reckoning of inputs (population/firm.rs:977-981);
  and the mint, which takes its fuel itself without make::start (population/mint.rs:193-198,
  :254-277). Mass would still balance, but wants, gathering and what is kept from sale would not
  fall, so the saving would mostly sit unused in stores.
- 'Founders' crafts declare none, so a new world is unchanged until something is found', with brick
  firing, charcoal and copper smelting among the crafts that declare [better]. **In the code:** True
  for the default start only. The core start 'kilns_and_copper' gives founders exactly firing,
  charcoal burning and copper smelting at a share of 0.1
  (content/core/start/kilns_and_copper.toml:19-23). Worlds with that start change from the first
  firing, so that start needs its own paired run.
- 'Ready: the design is ready' for B14a, with a half-life of about ten years, half_h and the half
  carried by movers as judgements. **In the code:** Two of the three numbers that decide whether
  anything is seen are missing. half_h has no value (the scout says so under not_checked). Taking
  half the HOURS is also not half the level: from L = H/(H + half_h), a town at 4 x half_h has L =
  0.80, and half its hours still give 0.67. Since knowledge_crossed fires on every marriage and
  joining between settlements (population/life.rs:1247, :1942), one moving spouse who knows the
  craft would bring most of a town's level. Places would drift toward the same level, which removes
  the difference between places that the slice is for.

### Left out, and would sink it

- A [better] on a technique that no recipe names would load and change nothing, because pace is read
  only for recipes. Farming, building programs, reading and jointed_frame style techniques have no
  pace line. The loader must refuse [better] unless some recipe or its activity uses the technique.
  Without that it is easy to declare crafts and make the slice look built.
- No reading is planned that shows the levels bite: how many hours a year each declared craft is
  practised in one settlement of a lived world. half_h has to be set from that. With fading by half
  in ten years, hours settle at about 14 times a year's practice, so a village that fires for 20
  hours a year never passes about 290 hours. A half_h of thousands would then change nothing for
  ever. This reading should come before step B14a-4, not after.
- Hours are summed over a whole place, so one half_h cannot fit both a village of 300 and a city of
  tens of thousands. The scout logs it as a NUDGE; it should also be tested with a large place in
  the paired runs, since the owner's worlds are 50,000 to 1,000,000 people.
- firm_make returns early to hold a crew's session in household days and is run again later
  (population/firm.rs, crew_held and crew_run). A tally placed before that return counts the hours
  twice. Coin striking leaves make_work through its own early return (population.rs:9291-9330), so
  copper_smelting practised at a mint would speed up without ever being tallied, unless it is dealt
  with.
- Units can still come to nothing after the time check, when inputs run short: make::start and
  make::apply return what was really made. The tally must read that result, or empty sessions count
  as practice.
- A works owned in one place and worked by a hired knower from another would leave a row in the
  owner's place where the craft was never recorded as known. check_loss reports a loss only if
  known_in is true, so that row would never be dropped, only fade. I did not trace whether the
  hiring path allows this. Give rows a floor below which they go, so tables stay bounded for worlds
  that run for ever.
- Order within midnight is not fixed in the note. Household days enact their making at midnight
  (population.rs, enact_span; live_day at :11468), so the table must be refreshed after live_day has
  tallied, or the two ways of living a day lag by one day.
- Steps B22a-2 to B22a-4 change no lived world at all: no good would declare protects, and the save
  gains a list. Together with NOT_TAKEN, a world of 50,000 would show nothing from B22a until B12
  lets bands go in household days. The scout says so under stale, but still starts the work now.
- tools' own_costs omit session fuel (value.rs:228 reads only r.inputs). Brick and lime wood is a
  session input (content/core/recipe/fire_bricks.toml), so the fuel saving never reaches asking
  prices for exactly the crafts it is aimed at. The scout names this gap, but not that it hides most
  of the B14a-6 result from trade.
- Not checked by me: I built and ran nothing, did not open every web page or civ-ffi reader, did not
  trace B06's tally of hired sessions, read the wave notes only by search apart from wave E's B16
  part, and did not look at any lived world's practice hours or fight counts.

### State (as the reader had it)

B14a: the design is ready. The build waits for B17, F01 and B06 to land, because they edit the same
making lines. B22: split it. B22a (the mechanism, with goods that exist) can start with its first
commit now and does not need B25. B22b (later arms and a felt reason to want them) waits for B05 and
B08. Nothing was built or run for this note.

### Decision (as the reader had it)

Two choices. (1) Where a B14a level lives. A: with the settlement, carried in part by knowers who
move away. B: with the settlement, never spreading (cheapest, but daughter villages start from
nothing). C: per person or household (dear, and it repeats what skill already does). I recommend A,
because the hook for movers already exists: every move, joining, founding and exile passes through
knowledge_crossed (population/knowledge.rs:899). Build hours first and fuel as its own later commit,
because fuel touches the ash and mass books. (2) B22 whole after B25, or split. I recommend the
split. New weapon rows before anyone has a felt reason to want them would either never be made, or
be made by every grown person.

### Can start now (as the reader had them)

- B14a: a pure civ-agents/src/levels.rs holding only the maths (share of the way from hours, fade,
  carry, pace) with unit tests and no caller. It touches no file a builder holds.
- B22a commit 1: replace the scan in Order::hurt_until (civ-agents/src/crime.rs:924-939) with a
  derived index. By diff against 12c40a28, none of the running branches touches crime.rs, war.rs,
  population/war.rs or population/force.rs.

### Stale in the spec (as the reader had them)

- B14: `work_factor (B05)` does not exist: effects.rs has nine verbs and LIVE is empty at this head.
  A factor read only there would also miss making.
- B14: pace is not one line. interpolate(&skill.speed, level) is repeated at six places:
  value.rs:215, population/ways.rs:99 and :288, population/firm.rs:526, population.rs:6863 and
  :9271.
- B14: `levels.rs` and `projects.rs` do not exist, and trying.rs is being rewritten on
  claude/trying-and-pace.
- B14: 'waits for B11 and B19' and 'lowers hours only' are superseded by the slice's own Changed
  note (levels need neither, and fuel is included). They hold only for projects, B14b.
- B14: the file list lacks value.rs, make.rs, params.rs, population/ways.rs, population/made_of.rs,
  population/ward.rs, civ-content technique.rs and recipe.rs. resolution.rs needs no edit for
  levels.
- ADR-0008 says what a settlement knows is derived from its people and never stored, and that
  nothing is forgotten. A stored, fading level is a different thing and needs a short note there; it
  does not change who knows what.
- B22: the lines named for holdings have moved to population/war.rs:1322-1344. war.rs:187-215 is
  only the Holding enum; the chances are in FightParams and in [bands.fight] of
  content/core/people/early_farmers.toml.
- B22: 'save the good's id beside them' cannot go in FighterSave, a fixed FlatBuffers struct
  (tce_save.fbs:2579). It must be a parallel list on ClashSave, whose next free id is 9.
- B22: 'use existing skill gain' has nothing to use: no fighting or hunting skill exists. 'A law
  that asks for arms' names no law that exists.
- B22: 'waits for B25' is not true of the mechanism. A weapon row with no other use would fail
  loader check E3010 unless an [arms] block counts as a use.
- B22: a household's copper or iron axe does not count in a fight today. holdings names only
  core:good/spear and core:good/axe, and ignores that a metal axe serves as an axe.
- B22: at 50,000 people almost none of this shows. NOT_TAKEN in population/resolution.rs contains
  Behavior::Band, so no band sets out from a settlement lived by household until B12 changes that.

### Steps (as the reader had them)

- B14a-1. Pure refactor: one function gives speed and quality from skill level and place level, and
  replaces the six copies (and F01's Ways::speed). Place level is always 0. Digests equal.
- B14a-2. Content: optional [better] on a technique with half_h, least_hours and least_fuel;
  optional `fuel` list on a recipe naming which inputs only heat. The loader refuses values out of
  range, a fuel that is not an input, and a fuel that is the feedstock (charcoal burning, coking,
  gas making). Nothing declares either yet.
- B14a-3. population/levels.rs: rows of (settlement, technique, hours); a day's tally in whole
  minutes; midnight adds, fades and rebuilds a small settlement-by-technique table; saved as an
  additive table by content id; the row is dropped where check_loss records the technique as lost.
  Nothing declared, so digests equal except meta and content.
- B14a-4. Hours: pace reads the place's level. Declare [better] on a handful of found crafts (brick
  firing, lime, charcoal, copper smelting, bloomery, forging). Founders' crafts declare none, so a
  new world is unchanged until something is found. NUDGE entries; paired dashboards.
- B14a-5. Movers: in knowledge_crossed, for each technique a mover knows, the new place's hours
  become the larger of its own and half the old place's. Larger, never summed, so repeated moves
  cannot pump it.
- B14a-6. Fuel: the fuel share applied where materials are checked, taken, priced and turned to ash.
  A batch saves the share it was opened with (additive, default 1).
- B14a-7. A line on the settlement's page through frames/facts.rs: 'fires brick in 0.8 of the hours
  it first took'. No wire change.
- B22a-1. hurt_until reads a derived index (person to last day hurt), kept as blows are recorded and
  rebuilt on load. Exact.
- B22a-2. [arms] on a good: `lands`, the chance a minute a blow lands. Spear 0.08 and axe 0.06 move
  there unchanged; bare hands stay in the people profile. holdings hands out the best arms first,
  one each, ties by good index. Exact.
- B22a-3. `protects` on the same block: the share of blows turned aside, 0 up to a cap below 1.
  strike compares the same draw with lands x (1 - protects). No good declares it yet. Exact.
- B22a-4. Save which good each fighter held and wore, as lists beside the fighters on ClashSave. The
  chronicle takes its words from the goods' names.
- B22a-5. Copper and iron axes count as axes in a fight (0.06, no better). A change to lived worlds,
  so its own commit.
- B22b, later (after B05 and B08). A household that was raided, or has heard of raids, wants
  protection and arms by that feeling. Then coarse rows for later arms and protection, and arms that
  use up a supply and are no use without it. Vehicles wait for B08, B23 and B25.

### Touchpoints (as the reader had them)

- Pace: civ-agents/src/value.rs own_costs :181 and way_h :284; population/ways.rs :88-105, :288;
  population/firm.rs firm_make :526-529; population.rs best_make :6863 and make_work :9271-9274;
  population/made_of.rs :273, :308, :534.
- Mills stay out: population/mills.rs:431 grinds at speed 1.0 by its power, not by hands.
- Tally: make_work and firm_make where units are made. Credit the household's settlement, or the
  works' owner's. Do not reuse B06's tallies: they are kept by activity and by the worker's own
  household.
- Loss: population/knowledge.rs check_loss :771. Spread: knowledge_crossed :899, called from
  moving.rs:639 and :779 and life.rs:1247 and :1942; founding reaches it through relocate_as
  (population/founding.rs:773).
- Midnight: the end of the day in population.rs, before the next day's choices are made, and never
  while people are choosing.
- Fuel: make.rs units_from_inputs :546, start :611 and its taking of inputs :656-660, ash_left :698,
  give :744; BatchSave tce_save.fbs:577 (ids 0-3, next free 4); population.rs :9403 and firm.rs
  :646, where batches open.
- Content: civ-content/src/technique.rs (TechniqueFile), recipe.rs, lib.rs checks; TechniqueDef
  params.rs:823; RecipeDef params.rs:785.
- population/ward.rs: a line for every new Population or Household field.
- Save, wire and content API numbers are taken at landing. This head has save 235, wire 1.124,
  content API 248; two waiting branches already use later ones.
- Arms: civ-agents/src/war.rs (Holding :184-222, FightParams, land, strike); population/war.rs
  holdings :1322, clash :1349, clash_words :1677; params.rs GoodDef :461; civ-content good.rs,
  people.rs, reach.rs and the E3010 check; civ-sim/src/persist/agents.rs clash reader and writer.
- hurt_until's readers: population.rs:5902, population/giving_up.rs:1268, population/fire.rs:1059,
  population/war.rs:1369, civ-sim/src/frames/coverage/fire.rs:58.

### Risks (as the reader had them)

- A session that does not fit in a day makes nothing, so before F01 lands a level could act as a
  cliff instead of a slope.
- Skill and level multiply. Without one shared ceiling, a master in a practised town, plus B16's
  aids later, runs away. The ceiling belongs in the one pace function: never faster than
  1/least_hours of normal, or the skill's own top speed where that is higher.
- A big town reaches the ceiling many times sooner than a village, because hours are summed over
  makers. That is learning by output, but it favours size. Log it as a NUDGE and watch the paired
  runs.
- Learning rate: L = H/(H + half_h) with least_hours 0.6 cuts hours by at most about 8 % each time
  practice doubles, inside the 2-10 % prior of research 07-12 line 162. With least_hours 0.5 it
  would be about 11 %, outside it. So keep least_hours at 0.55 or more.
- Fuel: charcoal and coke in smelting are partly the chemistry, not only heat. Cut them little or
  not at all at first. Ash must follow what was burned, including in a batch opened before a save.
- own_costs leaves out session fuel, so an asking price will not show a kiln's saving. That is an
  older gap; do not fix it inside this slice.
- A level read or written while people choose would make results depend on order. Change the table
  only at midnight.
- Arms: a tool with per_worker above 0 that no work needs is wanted by every grown member
  (tool_wants_for). A row written that way would arm everyone for no reason.
- Better arms must not enter the worth of calling or joining a raid, or arms would cause wars. In
  B22a they change only how a fight goes.
- Protection near 1 makes fights endless until the 60-minute limit; cap it and test it.

### Proofs (as the reader had them)

- B14a-1: digests equal over the pinned worlds, and a search finds no other reader of skill.speed.
- B14a-2: a coking or charcoal-burning recipe that names its feedstock as fuel is refused, with a
  message naming the file.
- B14a-3: practice recorded in either order of households gives the same midnight rows; save in
  mid-day, load, and the next midnights are the same; when the last knower dies the row goes;
  unused, it halves in the set time.
- B14a-4: the same person, recipe and skill in a practised and an unpractised place: hours differ by
  exactly the factor, in Detailed and household days alike. Fails without the change.
- B14a-4: a full level and a master together are never faster than the ceiling, whatever the content
  says.
- B14a-4: a world that knows no declared craft lives identically, except meta and content.
- B14a-5: a knower's move brings half; a second mover brings no more; a mover who does not know the
  craft brings nothing.
- B14a-6: fuel taken and ash left agree for a session and for a batch opened, saved, loaded and
  finished. Feedstock and output are unchanged at every level.
- B14a cost: a lap at 50,000 people for the midnight refresh, and one for making, with levels full
  and with none. Hunger and deaths are read first in the paired dashboards.
- B22a-1: the index equals the old scan for every person through a lived world with raids, and after
  a load.
- B22a-2 to 4: the war tests pass unedited, and a fixed fight with only spears, axes and hands gives
  the same blows. An old save made during a raid loads and ends.
- B22a-3: protection 0 is identical; the same draws with protection land fewer blows, and never
  more.
- B22a-5: a household with one iron axe fields one axe. Fails today.
- B22b: a world where no one has been raided or heard of a raid wants no arms.

### What held under attack

- The six copies of the pace line are real and at the lines given: value.rs:215,
  population/ways.rs:99 and :288, population/firm.rs:526, population.rs:6863 and :9271. I found no
  other reader of a skill's speed in civ-agents. mills.rs:431 does grind at speed 1.0.
- levels.rs and projects.rs do not exist; effects.rs has nine verbs and LIVE is empty at this head
  (effects.rs:70). On B06's branch LIVE holds only Know.
- ADR-0008 does say nothing is forgotten and that what a settlement knows is derived and never
  stored (decisions/0008:107-109), so a short note is needed.
- The hook for movers is right: moving.rs:639 and :779 and life.rs:1247 and :1942 call
  knowledge_crossed, and founding reaches it through relocate_as (founding.rs:773). Bands and
  families sent in go through note_arrivals (knowledge.rs:607) instead, with no old place to bring
  from.
- The learning-rate arithmetic: at least_hours 0.6 the cut is at most about 8.4% a doubling, at 0.55
  about 9.7%, at 0.5 about 11%. Research 07-12 line 162 does give 2-10%, with possible forgetting.
- The cost arithmetic (4,250 rows, about 100 kB, 2 bytes a person) follows from its assumed 170
  settlements and 25 crafts. Reading one slot while choosing is cheap: own_costs already works out
  each recipe's pace once per call (value.rs:203-223). I did not measure it.
- Mint, batches and ash: BatchSave has ids 0-3 with 4 free (tce_save.fbs:577), and give() works ash
  out again from units (make.rs, give and ash_left), so a batch must save its fuel share.
- FighterSave is a fixed struct (tce_save.fbs:2579) and ClashSave's next free id is 9 (:2601-2611),
  so a list beside the fighters is the right form.
- holdings names only core:good/spear and core:good/axe (population/war.rs:1331) and ignores that
  metal axes serve as an axe. The words count only spears (:1687).
- One draw compared with lands x (1 - protects) is exact at protection 0: strike uses a single keyed
  draw for landing (war.rs:592-595).
- Band is in NOT_TAKEN (population/resolution.rs:149-160), so a settlement lived by household days
  sends no band.
- By diff against 12c40a28, none of the running branches' commits touches crime.rs, war.rs,
  population/war.rs or population/force.rs, nor do the uncommitted changes listed in their worktrees
  today.
- E3010 does refuse a good with no use, but only outside the core pack (civ-content/src/lib.rs,
  reach_problems, `d.pack != CORE_PACK`). A tool with per_worker above 0 that no work needs is
  wanted by every grown member (make.rs, tool_wants_for, ToolAge::NoWork).
- Save 235, wire 1.124 and content API 248 are this head's numbers.

### Not checked

- Nothing was built, run or measured. All costs are arithmetic, and 170 settlements of 300 people is
  an assumed spread of 50,000.
- Builders' uncommitted work: only committed branches were compared.
- How a hired session is tallied on B06's branch: inferred from its design, not read to the end.
- Which found crafts are practised often enough in lived worlds for half_h to matter: no world was
  looked at, so half_h has no value proposed here.
- Whether the other wave notes (B, C, D, F, G) and the mill notes contradict this: they were read
  only in part or by search. The B16 part of wave E was read whole.
- Whether every test that builds a TechniqueDef, RecipeDef, GoodDef or Batch by hand was found: they
  will need the new fields.
- How often fights happen in lived worlds, so how much metal axes counting would change deaths.
- Line numbers are those of 12c40a28 and will move.
