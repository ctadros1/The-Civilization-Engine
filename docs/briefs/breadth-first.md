# Brief: breadth first, farming to modern and past it, coarsely

Status: **design; the slices built are marked in §7** (2026-12-23, second version). The first version was read
against the code by several critics. Most of what they found was real and has changed the plan: §10
says what was challenged and kept. Code was read, not run: no build, test or world run was made for
this brief. *Inferred* marks what follows from the code but was not measured. Line numbers are those
of `claude/owner-decisions-1223` (`a2a41f13` and one plan entry). Plan: §9, "Breadth first
(2026-12-23)"; `AGENTS.md`, "Autonomous mode", rule 2.

## 1. The owner's direction

- **Breadth, then depth.** "Try to build out the rest of the simulation in less detail, and then go
  back and add more detail." The simulation is to work from end to end first.
- **Past farming towns, past today.** "Continue on to more modern and more modern civilizations,
  even going beyond modern civilization since the agents should have the ability to invent things
  and keep going."
- **What stays fixed.** The engine authors the vocabulary, never the plot: no scripted event, era,
  date or outcome, and a world may stagnate. Every person stays an individual record. Older saves
  load. A technique enters the graph only with something it does. Tests are not weakened.
- **What a slice is.** Coarse, working, tested. Detail found on the way goes on the list in §9.

## 2. What stops a world today

Paths are under `kernel/crates/civ-agents/src/` unless given.

1. **It has been tried, and it stalled.** The M11 demo taught three settlements of about 120-160
   people the electric vocabulary. In eight years nobody built a dynamo, engine, line or instrument
   (`demos/m11/`, seven records; `PROJECT_PLAN.md:18778`). The M10 demo built no engine, rail or gas
   in eleven years (`:7743-7745`). Two causes are recorded: a trip for ore pulls the same whether it
   is for a hoe or for a dynamo's 2,080 kg, and so loses to leisure (`:18637`; `decide.rs:1479-1486,
   1563-1570`); and copper bodies were not found, or lay across water nobody crosses. One run held
   121 kg of copper and no iron (`m11-demo-8y-9b7f3a8.txt`); the last held 408 kg of iron and no
   copper ore. A dynamo takes 120 and 200. No run had both.
2. **A better way is not chosen for being better.** A tool's way is the first recipe by index
   (`make.rs:240-410`), a material's the first workable one unless salvage differs
   (`population/market.rs:3800-3835`), a firm's the first crewed workable one
   (`population/firm.rs:905-1003`), a vehicle's the first by id, and none if any cart is held
   (`population/boating.rs:1085-1120`).
3. **People want few kinds of thing.** Making is decided in branches for coin, vaccine, tool,
   preserve, store, material and food; the rest is `NotNeeded` (`population.rs:6900-7040`). What a
   pot is made of is gathered but never made (`:6170-6195`: it raises `tool_material`, not
   `made_for`), so a sack of woven cloth would never be made. Wants are listed at three live places
   (`population.rs:5932`, `population/market.rs:878`, `population/picking.rs:553`).
4. **Only tools are ordered or made for sale** (`population/market.rs:1156-1175, 3615-3683`).
5. **Trying answers only spoilage**, an hour a week at most (`population.rs:7148-7190`;
   `early_farmers.toml`, `try_gap_days = 7.0`). Other finds come at 1 % of the hours of work named
   in `tried_in`. Five techniques name none.
6. **A find stays in one family.** The finder must know every prerequisite in person
   (`population.rs:7165`, `population/knowledge.rs:782`), and a learner must work beside a knower of
   the same household, or for a firm whose owners know (`knowledge.rs:604-660`). A child can be sent
   out to learn, but only the craft of a good bought twice from one seller (`:235-262`).
7. **Power reaches little work.** Current turns no recipe, each session may draw the full rating,
   and the rating is read in several modules (`population.rs:9196`, `firm.rs:535`, `lifts.rs:77`,
   `wires.rs:836`, `mills.rs:287-430`, `engines.rs:54`).
8. **A family sows for itself** (`farm.rs:108-118, 208-221`), fields lie within 30 minutes' walk,
   and moving has no term for pay (`population/moving.rs:201-254`). One hearth measured holds 180.6
   ha in that walk, on which 50 m fields pack 73 ha: food for some 240 people
   (`PROJECT_PLAN.md:18719`; the 240 is arithmetic, for that one place).
9. **The ground held too little ore; it was copper that was short.** *Corrected 2026-12-24 with
   B18's figures.* Loose ore is never renewed: within a gathering walk of five default sites lay 0.7
   to 2.6 t of bog iron and 0.1 to 1.3 t of copper ore. By the bloomery a kilogram of bar takes 10 kg
   of ore, by the blast furnace 2.7; by that cheaper way a gas engine and its retort take 3.2 t of
   iron ore (12 by the bloomery), a locomotive 14.0 (it was 8.1 until it was made of what it weighs)
   and a rolling mill 13.5. A dynamo takes 0.54 t of iron ore and 2.4 of
   copper ore. B18 put bodies of iron ore within a digging walk of all five sites (1,666 t and more
   each). Copper ore had bodies near two of the five. B28 adds a second kind: with it 8 of 12 sites
   have a dynamo's copper in a body that shows, where 4 had, and all six worlds of three
   settlements read have it by one of them or more, where four had. Fresh seeds are poorer: over
   all twelve seeds read, 12 sites of 24 where 6 had, and 11 worlds of three of 12 where 7 had.
10. **Works are small**, hired hours capped at 21, with no gain for a cheaper way, one owning
    household (`firm.rs:265-272`), and no public service but the few laws that exist.
11. **Household-resolved time drops the links between places**: Visit, Fetch, Carry, Mill and Move
    are not taken there (`population/resolution.rs:142-153`), and long runs live mostly in it.
12. **The content stops at the 1880s**: one crop, no beasts, no fibre, sand, salt or oil, eight
    skills, seven buildings, five vehicles, and fighting with two weapons named in code
    (`population/war.rs:1313-1331`).

13. **The first steps are shut before the late ones** (read on 2026-12-23 by `claude/inventable-electric`
    and checked in the code). A route from founding to the dynamo now exists, but a default world stops
    soon after `firing`, for two reasons. *Some finds need a good that nobody wants until the find is
    made:* copper smelting needs copper ore at home, the bloomery iron ore and charcoal, forging a
    bloom; coking, gas making, Portland cement, coke smelting, rolling, reinforced concrete, the
    skeleton frame and the destructor are shut the same way. *And no home wants a brick:* a design may
    choose tile or fired brick (`build.rs`, the fire block that sets the covering and `WALL_KIND`), but
    what is held, needed and used is read from the building program's own materials (`build.rs`,
    `held_by_slot`, `need_by_good`; `population.rs`, `use_materials`), which are timber and thatch. The
    firings that lead to lime, charcoal and copper are then never made for homes. B27 and B06 open both. B06
    opened less than it was meant to: charcoal and a bloom were still at nobody's home, and the crafts of
    fire were tried only at kilns. B30 opens those.

## 3. How long finding takes: the arithmetic

From today's rules, not measured. The chance of a find is `1 - exp(-ln 2 x hours / e50_h)`
(`knowledge.rs:147-152`), so the mean wait is `e50_h / 0.69` hours of trying.

**The change (B06).** Two numbers move, both openly:

- **`find_scale = 6`** in the people profile divides every technique's `e50_h`. The hardest core
  step, 600,000 h, becomes 100,000 h, the top of the grid the research tests (07-01 §2.3: 10^3,
  10^4, 10^5; it says these are for calibration, "not recommended historical values"). The order of
  the steps is untouched, and no authored step may be above 600,000 before the division. *Reason:* a
  world here holds 100 to 1,000 people and stands for a wider one; finds came out of whole regions.
- **Trying grows with trouble**, from an hour a week to an hour every second day, about 8 % of
  working time (07-11 §2.2 finds 0-10 %).

Expected years of trying, if 70 % of people are grown, a third of those try 100 hours a year, **all
of it at the right thing, and every find is shared at once**. Real worlds will take longer: read
these as the least.

| To find | 150 people | 1,000 | 5,000 | 1,000, if hours a find stayed as today |
|---|---|---|---|---|
| One craft of 100,000 h | 7 | 1 | 0.2 | 6 |
| One machine of 400,000 h | 28 | 4 | 0.8 | 25 |
| Farming to the dynamo (5 steps) | 50 | 7 | 1.5 | 45 |
| Farming to the motor car (about 20 steps) | 280 | 42 | 8 | 250 |
| The whole arc (core and about 70 later steps) | 2,200 | 330 | 66 | 2,000 |

So at the ordinary pace: **a fifty-year world of 150 people can be expected to find one or two
machines at best; it will not reach the motor age.** A world of 1,000 in several places may, in a
century or two. At an *inferred* 45-160 s for a skipped year at 1,000 people, 330 years is
4 to 15 hours. The **pace of finding** (B06) divides every figure: at 10, the car is 4 years at best
for 1,000 people. The Create dialog shows this table beside the choice, and the pace can be changed
in a living world, old ones included.

## 4. What the research says

- **A list is not open invention.** "A finite 150-250-node graph cannot guarantee unbounded
  qualitative invention. Random names and endlessly repeated percentage bonuses do not solve that"
  (07-03, "Be explicit about the finite content horizon"). Better: known parts joined in new ways
  (`:83-91, 271`).
- **Finding costs work**, a team is capped by the speciality it lacks (07-01 `:380`), and funded
  specialists try for about a quarter of their time (07-01 §2.3).
- **Factories need not mean steam** (07-12 `:82-96`). **Medicine is a set of abilities, not a
  ladder** (05-05 `:109-208`), and births change for reasons apart from deaths (05-01 `:107,
  260-266, 333-339`). **Arms are not a ladder either**: who can make, use, feed and mend them
  matters (07-10).
- **Early farmers had more than one crop**: pulses, flax, sheep, goats, cattle, pigs (07-04 `:271`);
  a small household 0-3 cows and 0-10 sheep or goats (08-02 `:288`).
- **At this size a world buys in its deepest supply chains** (07-13 `:432`): one or two recipes
  each.
- **Not covered:** machine tools as steps, bulk acid, lenses, computing, robots, engineered crops,
  fusion, space, machine research. §6 marks those rows.

## 5. The mechanisms

1. **One file for one invention**, in a second pack `content/later`: its technique, goods, recipes
   and any digging or gathering. **The core never names the later pack.** Raw goods and what digs
   them are core, because there is one land profile.
2. **A closed list of effects:** `serve` (meets a want), `work` (an activity goes faster), `season`
   and `soil` (a crop grows better, or its ground is fed), `health` (a named risk is lower), `know`
   (trying counts for more), `tell` (word travels), `drive` (turns machines), `hands` (works with no
   person). A verb the kernel does not yet read is refused.
3. **Wants, worth in hours a year**, by one function for all three live places, scaled by how secure
   food is. More quality is worth more, by the logarithm, without a ceiling.
4. **The best way it can work:** the cheapest in the household's own hours, for goods and vehicles.
5. **A big thing weighed over its life.** A trip for a dynamo's ore counts by what the dynamo will
   bring over the years, discounted (5 % a year, and 0.9 for effort now: 04-07 §1.6).
6. **Any drive in the drive's place**, with one tally a day so that nothing gives more than its
   rating and its fuel.
7. **Trying at what hurts**, scored by the trouble and never by what the unfound thing would give;
   some of it leads nowhere. What friends know may be drawn on.
8. **Crafts pass between families** that are tied, by work beside each other, by teaching and from
   the page.
9. **Orders for what is short**, so parts and materials are made for others.
10. **Food for others:** sowing for what was sold and what was asked for and not found, over several
    years; larger fields behind a plough; pay counts as food only up to grain that is there.
11. **Works that gain by a better way, owned in shares, and services by law.**
12. **Goods and word in skipped time.**
13. **Ways that get better, and designs found in this world**, saved with it. Then machines for work
    nobody wrote a machine for, joined from a drive and a motion.

## 6. The coarse arc

Prerequisites are knowledge, not dates; no row has a year and none is certain. *Core* is in the
content now. "Authoring prior": a historical step the reports do not treat as a node. "Speculative
prior": no history to check against.

| Technique | Needs first | What it does for people | Slice | Source |
|---|---|---|---|---|
| Plaited sacks | reeds | grain kept | B02 | authoring prior |
| Spinning, weaving | reeds or bast; flax and wool | clothes, blankets | B05, B20 | 07-07 TX01-06 |
| Soap | tallow, ash | cleanliness | B05 | authoring prior |
| Pulses, flax, sheep, cattle | founders bring them | food, fibre, milk, dung, pull | B20 | 07-04 `:271`; 08-02 `:245, 288` |
| Wheel, jenny, powered loom, sewing machine | weaving; any drive | cloth in fewer hours | B07 | 07-07 `:421-423`; 07-12 |
| Glass, lens, spectacles, microscope | sand, ash, firing | light, sight, better trying | B07 | 07-05 `:274-277`; lenses authoring prior |
| Paper, press, clock | fibre, writing; iron parts | records outlive a knower; news | B07 | 07-09 `:327-346` |
| Lathe, machine tools, wire | forging, a drive | better parts in fewer hours | B07 | 07-07 `:412`; authoring prior |
| Iron plough, drill, reaper, thresher | forging, machine tools | more land, fewer hands | B09 | authoring prior |
| Condenser, rotary steam, turbine | atmospheric engine (core) | a drive away from the river | B25 | 07-12; 07-13 E09 |
| Battery | copper, iron, brine | current without a dynamo | B25 | 07-13 E01 |
| Dynamo, telegraph (core) | copper, iron; writing | current; word at once | in flight | 07-13 E02-E03, T01 |
| Motor, electric light | dynamo, wire, glass | drives and evenings anywhere on a line | B25 | 07-13 E04, E08 |
| Refined fuel, four-stroke engine | coal tar, later oil; gas engine | a drive that moves | B25 | 07-13 C01-C05 |
| Lorry, car, powered boat, aircraft | engine, machine tools | loads and people farther in a day | B25, B23 | 07-13 C06-C08; flight authoring prior |
| Telephone, radio | wire, telegraph; a valve or transistor | word without carrying it | after B12 (`tell`); see B15 | 07-13 T03-T09 |
| Bow, blade, shield, firearm, armoured car | forging; powder; engine | harm and protection | B22 | 07-10 |
| Works hall, storeyed rooms, power house | frames (core) | room for machines and people | B21 | authoring prior |
| Acid, alkali, ammonia, fertiliser | salt, coal, gas liquor (core) | more from the same field | B13 | authoring prior; 03-04 `:276-280` |
| Tractor | engine, plough | one family feeds many | B13 | authoring prior |
| Spirits, dressings, sleep for surgery, sulfa, antibiotics | brewing, acid, tar dyes, microscope | fewer deaths from wounds and infection | B13 | 05-05 |
| Treated water, contraception, plastics | alkali; rubber or medicine; fuel | fewer deaths; chosen families; light goods | B13 | 05-04; 05-01 |
| Transistor, integrated circuit, computer, network | glass, pure sand, current | reckoning, records, word | B15 | 07-13 T10-T13; authoring prior |
| Machine control, robots | computer, motor | work without hands | B15 | authoring prior |
| Solar panel, storage, nuclear heat | transistor; turbine | current with little or no fuel | B15 | 07-13 E12-E13 |
| Bred and engineered crops, engineered medicine | records; computer | more, hardier food; fewer deaths | B15 | authoring prior |
| Fusion, tank food, slower ageing, rocket, orbital relay, station, machine research | the above | see B15 | B15 | speculative prior |
| Designs of a world's own | any template's base | whatever it makes of them | B16, B26 | 07-03 `:83-91, 271` |

**Limits held by tests, however advanced a world is** (general knowledge, to be checked when each
good is written): no drive gives more work than its fuel holds; fusion about 3.4e14 J/kg, some 80 %
in neutrons, 30-45 % of heat made into current, about 56 kg of bred tritium a GW-year; a
single-junction panel 34 %, stacked 69 %; storage below liquid fuel's 43-46 MJ/kg; crops at most 4.6
% (C3) or 6 % (C4) of the light; a person's sustained work 75-100 W; low orbit about 9.4 km/s; at
least 3e-21 J a bit wiped; a person in space some 0.8 kg of oxygen, 0.6 kg of dry food and 3 kg of
water a day; ageing slows only risks that rise with age.

## 7. The slices, in order

**Land first, already in work:** `claude/inventable-electric` (the five techniques findable, and a
walk that checks it), `claude/ferry-ask`, `claude/hday-retarget-1223`, `claude/batch-1223b` (save
232). Every wave A slice starts from the head that holds them: two of them edit `population.rs` and
`population/resolution.rs`, which B03 moves and extends.

| Wave | Slice | Size | Waits for | What it gives |
|---|---|---|---|---|
| A | **B01** The arc, by decade | S | - | How far a world got, and at what cost |
| A | **B02** One file, one invention (built 2026-12-24) | M | - | The format, effects, skills, the reach report, sacks |
| A | **B03** The best way it can work | L | - | Cheaper ways win; what a store is made of gets made |
| A | **B04** See it advance | M | - | A Progress page, places described, one row format for later facts |
| A | **B18** Iron in the ground (built 2026-12-24) | S | - | An iron body, and new ores for worlds already saved |
| A | **B28** Copper in the beds (built 2026-12-24) | S | B18 | A second kind of copper body: larger, poorer, often covered |
| A | **B27** Homes made of what they are designed in | M | - | Brick and tile are wanted, so kilns are lit |
| A | **F01** Firings that fit a day (built 2026-12-24) | S | B27 | Anybody who knows how can fire brick, tile, lime and clinker |
| B | **B05** Wants, and goods that meet them | L | B02, B03 | Clothes, blankets, soap: made, sold, worn out |
| B | **B06** Trying at any trouble; the pace (built 2026-12-24, the first batch aside) | L | B02, B03 | Finds at a workable rate, shown and adjustable |
| B | **B30** Doors to metal | S-M | B06 | Charcoal, copper and iron can be found by work people do |
| B | **B17** Any drive, by the day (built 2026-12-24) | L | B03 | Engines and motors do the wheel's work |
| B | **B19** Crafts pass between families (built 2026-12-30) | M | B06 | A find leaves the family that made it |
| B | **B29** Grain to a neighbour's mill, and what a mill is worth (built 2026-12-30) | M | B17, B06 | A survey of sites first; then families use each other's mills in every mode, and a mill is weighed for all its flour |
| C | **B08** Make what is short, weighed over its life | L | B05 | Big machines are worth starting; parts are sold |
| C | **B20** A second crop, flax and beasts | L | B05 | Fibre, milk, wool, dung, pull |
| C | **B07** Cloth, glass, paper and machine tools | L | B05, B06, B17 | The workshop age, content only |
| C | **B21** Works halls, storeyed rooms, power houses | M | B03 | Later towns look like it |
| D | **B25** Steam, current and motors | M | B08, B17, B18, B19, B30 | **The first working path to current and motors**, away from rivers too; the car moves to B23 |
| D | **B09** Food for those who do not farm | M | B08, B17, B20a, L10 | Farms that grow to sell, and families that live by pay without giving up |
| D | **B12** Goods and word in skipped time | L | B08, L06 | Long runs and far towns keep trade and news, by the trips people already weigh |
| E | **B11** Works that hire, and gain (B11a, one shift one machine, and the readings built 2026-12-25; B11b to B11d not) | L | B08, B09 | Factories, if people want them |
| E | **B13** Births chosen; soap and health | M | B05, B06, B20d | Smaller families, and fewer deaths by a thing people make |
| E | **B22** Arms and protection by content | S | B25 | No spears in a motor age |
| E | **B23** Vehicles chosen by worth; ships and flight | L | B12, B25 | Motor fuel, lorries, cars and aircraft get made, fuelled and used |
| F | **B16** Designs found in this world | L | B14a, B20, and B26 or a crop strain | A world's own machines and strains, kept and forgotten within a bound |
| E | **B10** Equipped starts | M | B21, B25 | Labelled scenarios, approved by the owner on 2026-12-23 |
| D/F | **B14** Ways that get better (B14a, first); paid research (B14b) | L | B14a: B06, F01; B14b: B11, B19 | Known ways improving with use; later, researchers |
| F | **B24** Shares, public works and services | L | B11, B13 | Companies, clinic, police, fire crew, post |
| G | **B15** Electronics and beyond | L | B12, B13, B14, B23 | Computers, robots, nuclear, fusion, orbit |
| H | **B26** Machines nobody wrote | L | B15, B16 | New machines joined from drive and motion |

**The path to the motor age is B02, B03, B18, B28, B27, B17, F01, B06, B30, B19, B29, B05 (a want for evening light with it), B08, B25** (changed 2026-12-24; [wave-h-prep.md](wave-h-prep.md) for what stays shut and why). B07 is off it but for sand, glass and wire, which the transistor needs; B11a to B11c come before B25 if the price of iron is what stops the first engine. The first machine is a water mill, reached by B29; the engine and the dynamo come after B08, side by side, neither waiting for the other. The light want lands before B08 weighs a dynamo, which would otherwise shut a door that is open today. **Off the path, in any order beside it:** B07's rest, B09, B10, B12, B13, B14, B16, B20 to B24, B26. B19 was moved up on 2026-12-24, and wave B's specs were checked against the code then: read [wave-b-prep.md](wave-b-prep.md) with them. The go or no-go
is between B08 and B25: `m11_world` is run again, and at least one taught settlement must build a
dynamo or an engine. If none does, its record says what was short, and B08 is mended before B25
lands.

**Shared files.** `population.rs` and `population/market.rs` have one owner a wave: A B03, B B05, C
B08, D B09 (with `sowing.rs`), E B11, F B24. The save files (`tce_save.fbs`, its generated code,
`civ-schema/src/lib.rs`, `persist.rs`, `persist/agents.rs`), the wire schema and the content API
number are touched by many: **save- and wire-changing slices land one at a time**, and each takes
its number at landing (237 is the next free after batch 1224d), regenerates, and reruns the old-save
tests. Receipt reasons are set aside once, by B03: 34-39 and 170-174.

**Cost, for every slice** (the owner's aim of 2026-12-23: 50,000 to 1,000,000 people, live). Nothing
is worked for every person times every good, technique or other person; what a person does not own,
know or want costs them nothing; nothing kept about the past grows without a bound or a fold; no
new work falls all at one midnight that could be spread; and a slice says what it adds to a
person-day. The design is [live-scale.md](live-scale.md), and its full
rules, which every slice follows, open [live-scale-slices.md](live-scale-slices.md).

## 8. How each is proved

- **Every slice:** new unit and content tests; workspace tests, clippy, web tests if touched; a save
  from before it loads; the smoke run. Hooks work in the detailed and the household-resolved day.
  What it adds to a life shows on a page, through B04's rows.
- **No change meant** (B01, B04, B03's and B08's first commits): exact digests. **Content added:**
  digests cannot match, as saves hold the id lists (`civ-sim/src/persist/agents.rs:242-263`); the
  decoded world is compared by content id.
- **Slices that change lives:** one paired dashboard from the default start, for harm only, and for
  slices with later goods a **second pair begun with a late start** (B07's or B25's). Each says how
  many of the slice's goods were made; **a pair with none proves nothing and must say so.** Batches
  are made where one slice does not blur another: there are two machines.
- **The arc** (B01) after waves B, D and F, at pace 1 and 10. A world that stalls is a finding.
- **Physics:** one test file; energy and mass out no more than in, for every drive, food and way.

Decided by Claude under standing owner authority (2026-12-23):

1. **What blocks people comes before the list of techniques**, and the recorded M10 and M11 stalls
   come before new content that would repeat them. *Reason:* B07's first plan ran those conditions
   again for less time.
2. **`find_scale = 6`, and the pace on top of it.** *Reason:* §3. The first is an openly recorded
   choice about scale; the second is the watcher's clock and is 1 unless changed.
3. **The core never names the later pack.** *Reason:* the core's fixture tests load it alone
   (`civ-content/tests/content.rs:30-107`), and one direction keeps the reach check simple.
4. **No limit on the depth of a chain.** *Reason:* the core's lift is five recipes deep already.
   What counts is that each step can be priced, and bought when a household will not go further
   back.
5. **"Every good has a use" and "every technique can be reached" are errors for the later pack, a
   report for the core.** *Reason:* slag, coal tar, gas liquor and sludge are true byproducts.
6. **`know` and `tell` live early** (B06, B12), not with paid research. *Reason:* the press and the
   telephone need them, and it frees B15 from waiting inside a wave.
7. **A new ore is placed once in older worlds**, by counting the rules already placed. *Reason:*
   saved worlds must be able to reach what new ones can.
8. **War, government and buildings are done coarsely now**, not put off whole. *Reason:* breadth was
   the direction; each gets one small general rule and content rows.
9. **Late supply chains are one or two recipes; a thinking machine is a tool, not a person.**
   *Reason:* size (07-13 `:432`); minds as persons is the owner's to decide.
10. **The test that nobody finds the dynamo is reversed** by `claude/inventable-electric`, and the
    test that there is one pack by B02. *Reason:* both recorded earlier choices the direction
    replaces.
11. **Three ADRs:** 0047 wants and effects (B05), 0048 a want weighed over years (B08), 0049
    definitions made by a world (B16). ADR-0032 is amended by B12.

## 9. What stays coarse, and the list to deepen

Coarse on purpose: one good for a kind of machine, a radio that is a good and not a programme, power
by the day, one recipe for a chip works, medicine as one factor on a named risk, beasts as a count
in a yard, a station in orbit that is a good and not a place, an aircraft that is a faster trip.

To deepen later, roughly in order:

- The household week, if B01 shows that deciding is what costs most.
- Walking only the goods, recipes and activities a household holds, knows or wants. Each decision walks them all: an
  invention nobody knows costs about half a percent of the people's own work (counted by B02, 2026-12-24), so seventy
  cost about a third. Better done before the pack is large.
- Banks that lend to works; markets in shares.
- Herds, pasture and rotations on the map; more crops.
- Allied help, open trade by treaty; sieges with later arms.
- Smoke, cities' air and a warming world.
- The older gas, wire, rail, telegraph, lift and lamp modules moved onto effects.
- Real places off the map, orbit among them, with people living there.
- Power by the hour, with peaks and failures.
- More diseases of old age.
- Open questions of nature drawn from the seed.
- A chronicle that folds up, for a thousand years.
- Help from a mother settlement to its daughters.
- Minds as persons (the owner's decision).
- Settlements of 10,000 and of 100,000 people.
- What a firing's reckoning still leaves rough (seen with F01, none built): spare fuel in the store is
  credited once for each material that burns it (`population/made_of.rs`, `population/market.rs`),
  which only puts its gathering off by one firing; a firing burns the same wood however full the
  kiln; sessions are counted by a full kiln, not by what a day at it makes, in `value::way_h` and
  what gathering is worth; hours are hired by the piece at a middling pace, with no setting up
  (`population/firm.rs`); a home's goods are reckoned all at the best potter's hours, where everyone
  who knows firing fires, each at their own pace and each firing on its full wood, so a household of
  one master and beginners burns about twice the wood it reckoned; and a household's own cost of a
  good, from which a workshop asks its price (`value::own_costs`), leaves out a session's setting up
  and its wood, for every recipe: at a middling pace lime is costed at 14 hours a tonne of work (40
  before F01) where a full kiln takes 27, and at none of its wood, and brick at 14 (8 before)
  where a full kiln takes 16.
- What a mill's worth still leaves rough (seen with B29b, none built): the year is reckoned at its leanest month, not
  month by month; one low flow serves the whole landscape, where brooks fail sooner than rivers; the pond holds back no
  water overnight; a race crosses open water at the cost of a bank, with neither a refusal nor a flume; a steeper race
  would be narrower; the hours of keeping a mill are reckoned and not worked, and its wear is left out; its owner's own
  walk to it is not charged, and its skill is not in the weighing; toll flour is worth what flour costs its owner, never
  what it would sell for; what was pounded lately counts as grain to be ground; ninety days are read for a year;
  neighbours are counted though a ford or a flood would keep them away some days, and new homes not until they have a
  season behind them; why none was built is not kept through a save; no mill is held in common (B24), which the
  survey found would pay in a few settlements more; what every home of the settlement pays for flour is worked out anew
  at each household's weighing, which a town of thousands who know the wheel would feel; the first weighing in a world
  waits on ten years of its ground water; and an hour of digging a race is worth the mill's whole life by its hours, as
  a wire's or a gas main's is, where a field ditch's is worth a year: the two should be one rule.
- What a machine's shift still leaves rough (seen with B11a, none built): a kiln or an oven that wants
  one hand is still shared by any number at once; a crew's pace and quality are those of the hand whose
  session ends, not the crew's; a wheel's or an engine's rating is held to by the day, not by the moment;
  a household-resolved day cannot tell hands who follow each other from hands who are there together;
  the wage a works can pay leaves out a session's setting up, its fuel and its machine's wear.

## 10. Challenged and kept

The critics were right about most of it. These are the points where the code or the plan answers
them, in whole or in part.

- **"Iron ends the arc before the first dynamo": not the first.** Sedgehollow held 408 kg of iron
  and 3,997 kg of ore at year 8 of the last rerun (`PROJECT_PLAN.md:18778`), against 200 kg for a
  dynamo. What it lacked was copper. The iron body (B18, built) was still needed for engines and
  works: 14.0 t of ore for a locomotive against 0.7 to 2.6 t loose about a site. B18's report bears out
  the copper: three of five default sites had no body of its ore within a digging walk and 128 to
  1,290 kg loose, against 2,400 for a dynamo. B28 answers it, and the go or no-go must read copper as
  well as iron.
- **"The flat pull is the cause": one cause of two.** That rerun gathered the iron under the flat
  pull, and an earlier one smelted 130 kg of copper under it. Finding copper is the other cause.
  Digging and prospecting already read a household's boat (`PROJECT_PLAN.md:19167`), so B08 weighs a
  boat for a body across water like any other tool.
- **"Raise the flood revision only when depths change": the fault is real, the fix is different.**
  The number is saved and the water page reads it. Reach flows change daily, so it would rise nearly
  every day anyway. Route caches are already kept when no walking cost has changed
  (`civ-world/src/nav.rs:800-810`): the waste is only the grid laid again. B12 checks whether any
  cell or ford changed class before laying it, which moves no digest.
- **"A person can only learn from a written record in one technique": the rule is there, the values
  are missing.** `codified` works (`population/letters.rs:324-355`); B19 sets values and adds no
  rule.
- **"Every technique unreachable needs an exceptions file": not after the branch in work**, whose
  test holds an empty list. B02 builds on its walk.
- **"No firm can ever outgrow one family": true, but it waits for wave F.** B11 first shows whether
  works grow at all. Shares would hide a works that nobody wants.
- **"A town can never pass about 240 people": kept as a warning, not a law.** It is one hearth's
  measurement (`PROJECT_PLAN.md:18719`). Larger fields behind a plough waste less ground, grain can be
  bought from other settlements, and vehicles widen what is in reach (B09, B12, B23). B01 prints
  hectares sown against hectares in reach. Nothing here promises a city.
- **"Rewrite the core's finding hours": the authored numbers stay**, and one scale divides them all. The
  order between steps is what the research supports, and one stated number is easier to challenge
  than fifty-nine.
- **"Set the default pace higher": kept at 1**, because the pace scales early crafts too and a
  watcher should choose it. The change of scale does most of the work, and the dialog shows what
  each pace means. It can be changed at any time.
- **"Open composition must come early": half.** A world's own designs (B16) moved from the last wave
  to wave E. Machines joined from parts (B26) wait until there are drives and motions to join. Even
  then the kinds of motion are a written list: new functions beyond them still need content. The
  first version's "finding has no last page" was wrong and is withdrawn.

## 11. Risks

- **The run is too slow to see the arc.** B01 measures it first; pace and late starts help.
- **Finds six times quicker change every world**, early ones too. B06 has its own dashboard pair,
  and hunger and hours lost to trying decide.
- **Each good costs time everywhere.** Stores, wants and offers are kept per good. The unknown and
  unowned must be skipped, and B02, B07 and B25 report the cost.
- **Everybody makes, nobody farms.** The food term in worth guards it; hunger rows decide.
- **A bad harvest hits twice** once people live by pay. B09 averages over years, keeps a carry-over
  store, limits how fast anyone cuts their sowing, and is tested on one failed harvest.
- **Big starts starve** (`PROJECT_PLAN.md:18719`). Late starts and scenarios use several ordinary
  bands.
- **Beasts and pulses change default worlds.** New worlds only; B20 is one declared change with its
  pair.
- **Many slices, few files.** The land-one-at-a-time rule for saves is slower than it looks: some
  waves will queue at landing.
- **A labelled scenario read as a result.** Its page must say it is not evidence that a world
  advances.
