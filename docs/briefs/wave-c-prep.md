# B19, B08, B07 and L02, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (ec83546e): one reader for each
slice, one sceptic for each reader, and one who followed the whole path to a first machine through
all of them. Nothing was built or run for it. It goes on from wave-b-prep.md; where the two differ,
this page is the later reading. Hours and years marked as arithmetic come from the content files,
not from a lived world. Check a line number before leaning on it.

## What would still be shut after all these slices

- THE PATH TO THE MILL, step by step. 'Shut' means no slice as written opens it. 'Narrow' means it
  can happen, but rarely.
- 1. Wanting an easier way to grind: SHUT unless B06 measures it differently. Grinding is about 2 %
  of waking hours (my arithmetic) against a 5 % floor. Dividing by working hours gives perhaps 4 to
  6 %, still at the edge. Only curiosity weighted by hours worked, or a lower floor for work
  troubles, clearly opens it.
- 2. Turning curiosity to the quern: NARROW. About a dozen techniques are open to founders from the
  start (by my reading of the content: birth attending, clean hands, coal burning, drying, firing,
  fluid replacement, jointed frame, lamps, reckoning, rotary quern, variolation). Shared evenly, the
  quern gets about a twelfth of the tries.
- 3. Having what the quern needs at home: SHUT under B06's rule as written. It accepts a known
  deposit or a sample at home, but stone and timber are gathered, and a household holds them only
  while making or building. The rule must also accept a good the household can gather.
  can_work_way_with (market.rs:346-393) shows how, but it counts ore as gathered wherever a
  gathering task exists, whatever the real ground.
- 4. Finding the quern: open after B06, by chance.
- 5. Passing the quern on: NARROW. A household that lacks the craft does not want the tool, so it
  has no repeated purchase to prompt a lesson. Seeing it used, or B19's curiosity enrolment, must do
  it.
- 6. Jointed framing: easy to find (300 h) but SHUT for teaching except through B19's steps 9 and
  10. It is not a good and no recipe is sold by it, so nothing prompts a lesson. In a lived 51-year
  world only 2 of 93, 0 of 102 and 2 of 25 people knew it (PROJECT_PLAN.md:15483).
- 7. Holding quern and frame together: opened by B06's pooling, but only inside a household unless
  B19's step 10 widens it to tied households.
- 8. Wanting the wheel: SHUT by the 5 % floor even more firmly than the quern, since a household
  with a rotary quern spends about 1 % of its waking hours grinding. Only curiosity carries it.
- 9. Judging the wheel worth building: SHUT for an ordinary household. review_mill counts only the
  owner's own flour, less 100 h upkeep a year. Against a rotary quern it needs about 515 kg a year
  to repay digging and building, against about 247 kg from a saddle quern (my arithmetic for a 20 m
  race). A household of 4.4 eating nothing but grain would grind about 1,010 kg, so it passes only
  when grain is over about half its food. Toll and unmet demand are not counted, and NO slice owns
  this. It needs the mill-worth slice.
- 10. Having a site: SHUT for most households by the ground, and rightly so: 0.5 m of head, a race
  of at most 400 m, 50 m from the next mill and a clear line (population/mills.rs:~495-600). The
  household that weighs the mill must itself know the wheel and have the site.
- 11. Weighing it in time: NARROW. Reviews are yearly, and the first only starts the count; the
  second must be 180 days later (MIN_SEEN_DAYS, mills.rs:41). Expect one to two years from finding
  to deciding.
- 12. Digging the race, bringing 600 kg of timber and 800 kg of stone, and 300 h of building: open,
  and lived in household days. I did not check how often the building sessions win against other
  work, and found no record of a wheel finished in a lived world.
- 13. Turning it for neighbours: SHUT in every settlement lived by households, where carrying grain
  to a mill is never taken (population/resolution.rs:145-160). A self-found mill there serves its
  owner only, which in turn keeps step 9 shut.
- BEYOND THE MILL, towards iron, the dynamo and engines:
- 14. Clay, ore, coal and sand are not LOOKED for until wanted, and not wanted until the craft that
  uses them is known. A body is otherwise learned of only if it shows and a walk passes within 50 m.
  No slice makes people look around out of curiosity. One settlement never found a showing copper
  body 2.2 km away in 8 years (PROJECT_PLAN.md:~11195-11225).
- 15. Word of a deposit does not pass between settlements (PROJECT_PLAN.md:~13382). A village with
  no body in reach stays without unless B08's trade in materials reaches it. No slice carries the
  word.
- 16. Firing, then charcoal, then copper or bloom, then forging: each opens only by curiosity at the
  work before it, and each must spread before the next is likely. Brick, charcoal and bloom are not
  goods that prompt an enrolment (PROJECT_PLAN.md, 2026-12-24, point 1).
- 17. Buying charcoal, or making, digging or gathering anything but a tool in order to sell it: SHUT
  unless B08 opens the buying rule AND best_make, digging, prospecting and gathering together.
  Opening only the buyer's side leaves nothing on offer.
- 18. Selling a machine: SHUT by design. A fixed tool cannot be offered (can_offer,
  market.rs:~261-268), so whoever wants a dynamo or engine must hold every craft and all the metal
  itself.
- 19. A dynamo: SHUT for nearly everyone. One household needs its own mill or engine, the craft of
  the dynamo, 120 kg of copper and 200 kg of iron, and forging and smelting behind them. Its worth
  is never worked out beforehand unless B08 adds it. In the longest taught demo I read, eight years,
  none was built.
- 20. The atmospheric pit engine: SHUT in practice, and touched by no slice. It is weighed only by a
  household bailing its own wet coal pit for 180 days or more. The test that passes gives it 5,000 h
  of bailing a year, more than one digger does (civ-sim/tests/coal.rs:~546).
- 21. The gas engine and the tilt hammer: SHUT. The gas engine's median find is 500,000 h, plus 600
  kg of iron. The hammer needs a crew of two, so only a works can run it, and no slice makes works
  form around a new craft.
- 22. Machine tools (B07): likely to cancel themselves. A lathe is wanted only for what it makes,
  and what it makes already has another way at one batch, so the want is dropped (ways.rs:300-400).
  They also cannot be shared by two crafts, since a recipe names one technique.
- 23. Keeping a craft by writing it down: SHUT until people can read and write. 'codified' does
  nothing before then.
- THE FOUR ADDITIONS that would open the way to a first machine, none of them in a slice as written:
  a trouble or curiosity rule that sees grinding (steps 1, 2, 8); 'needs' met by goods that can be
  gathered (3); a mill worth that counts neighbours (9); and grain carried to a mill in household
  days (13). The first two fit in B06, the third is its own small slice, and the fourth changes
  ADR-0032 section 2 and wants a decision.
- NOT CHECKED: how often a try is chosen in a lived day; whether skill changes the 247 and 515 kg
  figures; how many households in a default world have a mill site; firm.rs in full; the web side;
  L05b beyond its brief. Nothing here says a machine WILL be found; it says which steps would no
  longer forbid it.

## The order

- 1. Land what is in hand: the b02 review fixes (head ba3fb69f, not yet in the tree), then F01, then
  L01. None is on the mill's path, but each frees files others wait for.
- 2. Land B19's pure move of the enrolment code to population/learning.rs, with no change of
  behaviour. If L05b's first commit is ready, land it straight after.
- 3. Land B17, rebased. The mill needs it only because it holds mills.rs, ways.rs and save number
  236.
- 4. B06, AHEAD of B05, in this order inside the slice: the chance-of-finding function and the draw
  fix; the tallies; curiosity weighted by the hours a household really worked at each task last
  season; work itself as a trouble; 'needs' also met by stone and timber the household can gather;
  prerequisites pooled between people; find_scale 6. Its first batch of new finds waits for B05's
  making commit; nothing else in it does.
- 5. B19's fixes, straight after B06: the firm seller, the lapse rule and fee, school.rs, seeing a
  faster way at home, then its steps 9 and 10 (enrolling out of curiosity, and pooling between tied
  households). Those two matter most here, because jointed framing is not a good and no purchase can
  prompt it.
- 6. The small mill-worth slice: count the neighbours' toll and unmet flour as well as the
  household's own flour, and split review_mill by output.
- 7. Read the result before going on: the arc command at pace 1 and pace 10 on several seeds, plus
  one scene in which people hold only the crafts, not the mill. Record who found each step, who
  learned it from whom, whether a site was weighed, why it was refused, and whether a wheel was
  finished and turned. THIS is the earliest a default world can be said to have a self-found
  machine.
- 8. B05 runs in a second seat beside steps 4 to 6 and lands after B06. Then B06's first batch, then
  B08.
- 9. B08 leads the way to a second machine. Its order: valuation; price as cost; buying charcoal and
  raw goods; making and digging to sell; asking for part of a machine; the worth of a dynamo not yet
  built.
- 10. B07 (sand, glass and lens last; the loom only after B17 and the split), then B21. Neither is
  on the path to a first machine.
- 11. L02 runs in the host seat at any time after L01. It changes no world and holds up nothing
  else.
- WHY THIS ORDER, by my arithmetic at find_scale 6, three triers a household and one hour a week
  each: a household trying alone (156 h a year) reaches the quern's median in about 107 years and
  the wheel's in about 214 more. A village of 23 households trying together (about 3,600 h a year)
  takes about 4.6 and then about 9.3 years, provided everyone who tries for the wheel already has
  the quern and the frame. So spreading the crafts (B19) is worth a factor of about 20, more than
  any other slice on the list. These are medians, not promises, and assume every household tries
  every week, which I did not check.

## Who owns what

- B06 owns: population/trying.rs; civ-agents/src/knowledge.rs; population/knowledge.rs once B19's
  move is out of it; the [knowledge] parameters; resolution.rs only for the once-a-day list and
  enact; influence.rs; decide.rs only the Behavior::Try arm; the 'could be found' rows of facts.rs;
  the technique files in content/core/technique; its wire fields, Create dialog and Progress page.
  B19's 'codified' lines in technique files go through B06, or land after it.
- B19 owns: a new population/learning.rs holding the enrolment, study and teaching code now at
  population/knowledge.rs:258-658; school.rs (schooling, pay_school); the enrolment's saved fields;
  the chronicle line for a craft passed on; ADR-0035 section 5. It writes one agreed hook in
  market.rs, for the sale's seller and for seeing a way used at home.
- B05 owns: population.rs want list, best_make's worth chain, make_work and field hours; market.rs;
  shortfall.rs; picking.rs near line 557; decide.rs PatchOption, TradeWorth and MakeWorth; a new
  worth.rs; reach.rs 'wanted'; fields.rs Allowance; mortality in life.rs. Until B05 lands, others
  change market.rs only through a named hook agreed with it.
- B17 owns until it lands: drive.rs, mills.rs, engines.rs, lifts.rs, wires.rs, value.rs, firm.rs,
  ways.rs, plus its edits in population.rs, market.rs, picking.rs, ward.rs, facts.rs, people.rs,
  look.rs, persist and tce_save.fbs. Its worktree is not rebased over B02 or B28 (base 286046dc),
  and drive.rs and tests/drives.rs were uncommitted when I read them.
- F01 owns: the five firing recipes (burn_clinker, burn_lime, fire_bricks, fire_bricks_with_ash,
  fire_tiles), made_of.rs and its lines in ways.rs. B17 also edits ways.rs, so whichever lands
  second must merge that file by hand.
- The mill review (mills.rs: review_mill, mill_site) belongs to B17 until it lands, then to one
  small slice of its own, 'what a mill is worth'. No slice owns it today, and the first machine
  depends on it.
- B08 owns, after B05: in shortfall.rs and market.rs, the rules for asking for part of a machine,
  buying raw goods and charcoal, and making, digging and gathering to sell; valuation.rs; and the
  worth of a dynamo not yet built, in wires.rs after B17. It must list the lines of best_make it
  opens, because B05 will just have rewritten them.
- B07 owns: its goods, recipes and techniques in content; the sand deposit rule, appended LAST in
  content/core/land/temperate_valley.toml because bodies are drawn and numbered by the rule's place
  in the file; and web/e2e/founding.spec.ts:39. It owns no kernel decision code. A powered loom
  waits for the split of review_mill by output.
- B21 owns: home_choice, workshop_plans, begin_home, later_buildings.rs, buildings.ts and
  free_workshop in firm.rs, after B17.
- L02 owns: civ-core/src/scheduler.rs and a new pace.rs in the host; then, after L01 lands, the
  clock parts of civ-sim/src/lib.rs, civ-host/src/engine.rs and server.rs, tce_wire.fbs,
  web/src/people.ts and ui.ts. L01 holds engine.rs, civ-sim/lib.rs and the wire comments now, and
  does not touch scheduler.rs.
- L05b's first commit keys crew_held and alongside by settlement and is set for the gap before B06
  and B17 (docs/briefs/live-scale-slices.md:103). It edits the same knowledge.rs as B19's move. Land
  it straight after that move, or not until B06 is in.
- Shared numbers belong to the integrator, one landing at a time. The tree is save 235, wire 1.124,
  content API 248. Planned: B17 save 236 and API 249; B05 API 250; B06 save 237, wire 1.125, API
  251; B19 save 238; L02 wire 1.126. If B06 lands before B05, as proposed below, B06 takes API 250
  and B05 takes 251.

## Settled by reading the code

- SCOPE. Everything here was read at /home/user/tce-mig, head ec83546e. Nothing was built or run.
  Paths are under kernel/crates unless they start with content/, docs/ or PROJECT_PLAN.md. Hours,
  years and kilograms marked 'my arithmetic' come from the numbers in the content files, not from a
  lived world. No branch for B05, B06, B07, B08, B19 or B21 exists, so what those slices will do is
  taken from their plans.
- B19, whose sale it was: the sceptic is right. A sale at a workshop's door records the FIRM's id as
  the seller (civ-agents/src/population/market.rs:2352-2413), and review_enrolment hands that id to
  knower_in, which looks it up as a household and finds none (population/knowledge.rs:~165,
  333-369). So the makers with workshops, the likeliest teachers, are never found. Map the firm to
  its owner, and leave out the household's own workshop.
- B19, seeing a faster way at home: the sceptic is right. see_made_with is called only when the
  buyer is away from home (market.rs:2360-2363). The hook therefore belongs in market.rs and must be
  agreed with B05.
- B19, lapsed lessons: the sceptic is right. 'paid' is set on any day the learner studied
  (knowledge.rs:563-572) even if the teacher taught nothing, and credit_study then credits nothing
  (608-612). A lapse rule needs a saved last-credited day, or the fee and the study must stop when
  nothing was taught. As things stand an enrolment is deleted on the first day the fee falls short
  (579-582).
- B19, school.rs: the sceptic is right that it must change. schooling uses the full call_fee
  (population/school.rs:~103), and pay_school pays the teacher from public goods when fee_kcal is 0
  or less (125-160). A pupil taught free out of regard would be charged to the public.
- B19, how much it has to pass on: in a default world almost nothing until something is found,
  because every founder already holds 14 techniques whole and laying_out at 0.1
  (content/core/people/early_farmers.toml:503-524). It pays only after B06. Its best test bed before
  then is the start content/core/start/kilns_and_copper.toml, where some crafts begin at a 0.1
  share. ADR-0035 section 5 (working alongside, teaching) needs amending with it.
- B19 before or after B06: the plan already says B19 starts as soon as B06 lands (PROJECT_PLAN.md,
  last entry of 2026-12-24, point 1). The code agrees, with one exception: its pure move of the
  enrolment code should land BEFORE B06 starts, since both slices edit knowledge.rs.
- B08, which entry holds the reason: the sceptic is right. The recorded reason is
  PROJECT_PLAN.md:8645-8671, not 8437-8456.
- B08, valuation.rs from claude/discounting-exp: its test
  every_life_a_decision_reads_is_weighed_or_listed scans src/population and would fail without the
  call sites. Take the parameters and pure tests, and leave the scan out until the call sites land.
- B08, part of a fixed machine: in_use returns 0 below one whole tool (make.rs:510-523) and
  SPARE_TOOL is 0.25 (make.rs:~72). The rule must be 'ask for the missing share, up to 1 plus the
  spare', in both shortfall.rs:101-121 and market.rs:927-948. Changing one alone would make the
  household keep materials for something it no longer wants, or the reverse.
- B08, a dynamo's worth: the sceptic is right. The owner's income is worked out in
  wire_line_reckonings (population/wires.rs:422-548), and only for a household already turning a
  dynamo. wire_spares_h is the customer's saving. So nothing today gives a figure for a dynamo not
  yet built.
- B08, buying materials: a good with no own cost counts as infinitely dear in the buying branches
  (market.rs:~1879). Taking the offered price as the cost must land with, or before, opening raw
  goods to buyers. Charcoal is a material with a fuel rating and is shut to a buyer without a works
  (market.rs:1832-1850, 1905).
- B08, making to sell: best_make sells only tools. for_sale requires d.tool (market.rs:~3645-3665),
  and best_make has a sale worth only in its tool branch (population.rs:~6946-7075). Digging,
  prospecting and gathering carry sale 0 (population.rs:6390-6392; decide.rs:1473, 1555-1558).
  Opening materials to buyers without opening these leaves nothing on offer.
- B08, order against B05: B05 keeps shortfall's parallel arrays (docs/briefs/wave-b-prep.md), so
  B08's first commit is still B08's work and comes after B05.
- B17, what drive_pays covers: engines burning a named fuel, sky and motors only (b17 worktree
  drive.rs:~873-948). There is no figure for a wheel, a dynamo or a pit engine. review_mill still
  adds all outputs into one figure (b17 mills.rs:133-143), so it must be split by output before a
  powered loom is added.
- B07, several techniques for one way: a recipe names ONE technique, so B07 cannot express 'either
  craft will do' without a second recipe.
- B07, who gets the starting tools: founders are handed every movable tool that any listed founder
  technique uses, whether or not they know it (civ-agents/src/found.rs:716-736; population.rs:2371).
  A new tool on a founder technique would be handed out on day one.
- B07, sand: a settlement learns only of bodies that SHOW at the surface within 50 m of a walked
  route (population/deposits.rs:391-470). Prospecting needs a raw good already wanted
  (population.rs:6401-6418). So sand must show and be common; a narrow radius is acceptable.
- B07, unpaid wants: cap_unpaid_wants (population/ways.rs:300-400) drops a tool only if every use of
  it has another way at hand costing no more at one batch. It weighs no yearly use, so it cannot by
  itself show that a loom or lathe repays its making.
- L02, the train: the sceptic is right that this is no new risk. trains.rs:493-494 already moves
  runs past the clock mid-minute. Keep that line.
- L02, stopping part-way: two kinds of stop are needed, one that settles the instant and one that
  finishes the minute. The bare 'minute of day is 0' tests (civ-sim/src/lib.rs:2027, 2046, 2077,
  2085; civ-host/src/engine.rs:219) would misfire on a midnight that is only partly lived. SetClock
  during a run-ahead autosaves (engine.rs:997, 1231-1239, 1975-1998), so its ending must wait until
  the world is at rest. The run-ahead autosave has no such test (1946-1972).
- L02, the pace table: paced Accelerated speeds move in 30-minute chunks (ACCELERATED_CHUNK_MINUTES,
  engine.rs:50) and drop the carried seconds each chunk. Either the table covers Detailed speeds
  only, or that is fixed in the same commit.
- What a day lived by households does with a mill: Behavior::Mill, carrying grain to somebody else's
  wheel, is on the list never taken while household-resolved (population/resolution.rs:145-160).
  Behavior::Ditch IS shared (:123), and so are Make, Try, Teach and Study. A household can dig,
  build and use its own wheel there, but no neighbour brings grain to it.
- The first machine: the shortest route is the WATER MILL. It is rotary_quern (100,000 h, needs
  stone and timber at home, tried while grinding), jointed_frame (300 h, tried while building), then
  water_wheel (200,000 h, needs both crafts), per content/core/technique/. It needs no firing,
  charcoal, ore or copper. The route through brick, charcoal, bloom, forging and the dynamo is far
  longer.
- The mill has been SET in lived worlds, but only by taught people: in the M10 demo taught
  settlements set mills in years 9 to 11 (demos/m10/m10-demo.txt:65-84). They were taught the wheel
  and compared it against the saddle quern. That record counts sites set
  (civ-sim/examples/m10_world.rs:177); I found no record saying a wheel was finished or turned
  there.

## B19 Crafts pass between families

PARTLY. Steps 1-8 can start now on ec83546e, in a new file population/learning.rs. Steps 9-10
  (learning prompted by felt trouble or curiosity, and tied households trying together) need B06.
  Before B06, crafts reached through goods, tools and faster everyday ways can spread. Firing,
  charcoal, copper and the bloomery still will not, because nothing in today's code makes a
  household that lacks them want them. The integrator must settle two orderings first: knowledge.rs
  belongs to B06 in wave B, and L05b's first commit (keying `alongside` by settlement) also edits it
  before B06.

### Refuted: do not build from these claims

- **Claim:** Step 5 / touchpoints: the buying route works from 'the seller', and widening its
  prompts (tool bought once, whichever technique the seller really knows) lets crafts reached
  through goods spread before B06. **In the code:** A sale at a workshop's door is recorded with the
  FIRM's id as `Trade.seller`: civ-agents/src/population/market.rs:2371-2413 handles `seller` as a
  firm there (`self.firm(seller)`, `f.id == seller`) and puts the same id in the Trade. The review
  passes that id to `knower_in` (population/knowledge.rs:333-369), which starts with
  `self.household(household)?` (knowledge.rs:156-176), so it returns None. So nobody can be enrolled
  from a purchase made at a workshop. The kin test at knowledge.rs:411-417 also compares a household
  with the firm id. The scout never mentions it. It must map firm to `firm.owner`, then exclude the
  buyer's own workshop, because the present filter only checks `t.seller != h`.
- **Claim:** startable_now / ready: 'Before B06, crafts reached through goods, tools and faster
  everyday ways can spread', so steps 3-6 do real work in lived worlds now. **In the code:** In a
  default world there is almost nothing to pass. Founders have share 1.0 of all 14 everyday
  techniques (content/core/people/early_farmers.toml:503-521), including pottery, knapping, stone
  and wood shaping, both bakings, both older grinding ways, mud brick and wells. Every other
  household comes from those by upbringing. The only partial one, laying_out at 0.1 (line 524),
  makes no good. The bought-good and faster-way prompts therefore have no lacking household until
  something is found, and only drying can be tried at today. Steps 3-6 are real only in a made-up
  scene or in the start content/core/start/kilns_and_copper.toml:22-31 (firing, charcoal, copper
  smelting and jointed frame at 0.1). The scout says only that 'short fixtures may stay equal'.
- **Claim:** Step 3: end an enrolment nobody has attended, 'counted from the later of `since` and
  `paid`'. **In the code:** `paid` is not proof of a lesson. `pay_study_fee` sets `paid = day`
  whenever the LEARNER finishes a study session (population/knowledge.rs:563-572, called at
  population.rs:8753-8757). `study_facts` never asks whether the teacher holds one
  (knowledge.rs:532-557). `credit_study` credits nothing when the teacher taught nothing
  (knowledge.rs:608-612). A learner who goes daily to a teacher who never teaches keeps `paid`
  fresh, gains no hours and pays the fee each day, and the enrolment never lapses. The rule needs a
  day on which hours were credited, or it must stop the fee and the study when nothing is taught. A
  new last-taught day would be a saved field, against 'No save field'.
- **Claim:** Step 4: 'do not pay once stores fall below what the household keeps', and the proof 'a
  fee is never paid out of stores the household keeps', as a safe bound on hunger. **In the code:**
  As the code stands this ends the course. `pay_study_fee` deletes the enrolment the first day the
  full fee is not paid (knowledge.rs:579-582). What a household keeps is food for every day to its
  next harvest plus margin days, times 1.25 (`food_keep`, market.rs:861-866; FOOD_KEEP_MARGIN at
  market.rs:28). With no field sown that can run to next year's harvest (farm.rs:235-259). A
  household at or under that keep could not start or go on with a non-kin course, and a 300-hour
  course is 150 sessions. The builder must say what happens on such a day: suspend, owe, pay in
  labour, or teach free by regard. Hours already learnt stay on the person (person.rs:594-615), so a
  suspended course can resume.
- **Claim:** Stale list: 'school.rs needs no change.' **In the code:** Step 4 changes what school.rs
  relies on. (1) `schooling` prices what a school would save each household with the full `call_fee`
  (school.rs:84-109, line 103), so a fee cut by regard makes it overstate the saving. (2)
  `pay_school` pays a schoolteacher from the polity's store for any learner of its households whose
  `fee_kcal <= 0` (school.rs:125-160). A schoolteacher who teaches a friend free by regard would be
  paid by the public. (3) `note_untaught` (knowledge.rs:422-426), written when the fee cannot be
  held, is what raises the school issue. A 'cannot spare the fee' rule would write it far more
  often, and a refusal must not write it.
- **Claim:** Step 8a / touchpoints: a purchase at home gives awareness by editing `see_made_with`
  (knowledge.rs:1423). **In the code:** The function has no home guard to remove. Its only lived
  caller is inside `if away { self.see_made_with(..) }` at population/market.rs:2360-2363. Editing
  knowledge.rs alone changes nothing at home; the edit belongs in market.rs, which the scout does
  not list for this step. The function also shows nothing for a good made by several techniques, by
  decision (knowledge.rs:1418-1440).
- **Claim:** Proofs, step 8b: 'knowledge and people change early, since only one founder in ten
  knows laying_out'. **In the code:** The main reason is children. They sit at the hearth from age 3
  (content/core/activity/socialize.toml `min_age_years = 3.0`). They hold no entry for a craft until
  its work age (civ-agents/src/knowledge.rs:113-142), for example pots at 12. 'Only one the listener
  has not heard of' would give nearly every child a Told entry for everyday crafts from the first
  days. That fills person pages and saves, and makes the 'someone there still knows of it' flag of a
  loss almost always true (knowledge.rs:1213-1222). share_crafts needs a floor: grown listeners, or
  not crafts the listener's own home knows.
- **Claim:** Docs to amend are ADR-0008 section 4 and m5-diffusion 1.2. **In the code:** Enrolment,
  study and fees rest on ADR-0035 section 5, which amends ADR-0008 section 4
  (decisions/0035*.md:61-67), and the code cites it at knowledge.rs:299 and :585. Consent, refusal,
  grown learners and a fee cut by regard change that section, so ADR-0035 section 5 needs the
  amendment too. The builder note only says to read ADR-0035.

### Left out by the reader

- LOOKS BUILT, CHANGES NOTHING: workshop sales. Besides the firm-id fault, no test covers it: both
  purchase scenes push Trades with a household as seller. Demand a scene where the good is bought at
  a workshop's door, the owner's household is asked, and a household buying from its own workshop is
  not enrolled.
- LOOKS BUILT, CHANGES NOTHING: the 64-trade window. The scout names it under 'stale', but step 5
  still prompts from it. One review a year looks at a settlement's last 64 trades of anything, so a
  tool bought once months ago is probably gone by then. The scout's 5-10 years assumes a third to
  all of knowing households teach someone each cycle, and nothing in the steps supplies that. Either
  note the prompt at the purchase itself (a saved record, so a save number) or judge from what the
  household holds and lacks. I found no figure for trades a day, so how short the window is remains
  unmeasured. Ask for a counter of reviews, prompts, asks, refusals, enrolments and completions.
- Purchases made in another settlement are recorded in that settlement's market
  (market.rs:2417-2419), but the review reads only the household's own (knowledge.rs:308-310). They
  can never prompt an enrolment.
- Ties are directed. mend_candidates ranks by the ASKER's regard for the other household's elder and
  drops ties to anyone who is not the elder (mending.rs:347-364). Copied as it stands, a friend who
  is the potter but not the elder is never asked, and consent would read the wrong side. would_teach
  must read the teacher's regard for the asker, and the asking list must accept a tie to the knower.
- Fees run on study, not on teaching (knowledge.rs:563-582 against 608-612): a household can pay a
  stranger for days on which no lesson was given. That is an existing fault which step 5 would
  spread to many more households. Fix it with step 3.
- The best pre-B06 test bed is not mentioned: the start core:start/kilns_and_copper, already used in
  civ-sim/tests/start.rs:20. It gives firing, charcoal, copper smelting and jointed framing to one
  founder in ten. Measure spread there as well as in the default world, where the paired dashboard
  may show no difference for steps 3-6.
- Step 7 is inert in a default world: a record needs someone who knows writing (letters.rs:81-88), a
  reader must know reading, and no founder has either (early_farmers.toml:503-524). Label it content
  only, not as a route by which crafts spread. The scout half says so, under digests.
- Step 2 also covers hired hands, since a workshop owner is a teacher of another household
  (knowledge.rs:749-771). Say so in the ADR. Reading, writing and reckoning learnt at home are
  already chronicled (not upbringing), so 'lessons at home stay out' must mean upbringing crafts
  only, or an existing record is lost. The test at civ-sim/tests/knowledge.rs:405-413 expects a home
  lesson of a non-upbringing craft to be chronicled.
- Conflicts not listed: civ-sim/src/frames/people.rs is changed on both the b17 and the l01 branch,
  and person.rs on l01 (its hunks are near line 1292 and later, not at KnowSource). F01 has
  uncommitted ways.rs edits and B17 has committed ones; step 5's pace method goes there. market.rs
  is changed on B17, and step 8a needs it.
- Not checked by me: nothing was built or run. I did not verify the B06 branch, how often teaching
  is chosen, how many trades a day a village makes, the digest predictions, the scout's spread
  arithmetic, or research 07-02 and 07-09.

### Stale in the spec

- **Spec:** B19 waits for B06. **Code:** Only prompts by felt trouble or curiosity, and pooled try
  sessions, need B06. Teaching, consent, refusal, several enrolments, codified values and awareness
  rest on code already at ec83546e. Prompts by lasting shortage of goods that are not tools also
  need B05's wants: an unmet demand is recorded only where the household can cost the good itself
  (market.rs about 1175-1192).
- **Spec:** B19 owns knowledge.rs, school.rs and letters.rs in wave C. **Code:** It was moved up on
  2026-12-24. wave-b-prep.md gives knowledge.rs, trying.rs and the technique files to B06, and L05b
  also lists knowledge.rs. school.rs needs no change.
- **Spec:** Codified: recipes high, feel of the hand low. **Code:** Inverted. letters.rs:326-356
  credits minutes / 60 / codified, so it multiplies the hours: 0 cannot be read, 1 is as quick as a
  teacher, larger is slower. Only laying_out sets it (2.0).
- **Spec:** Letting grown people learn from another household is new work. **Code:** Study is open
  from 7 to 60 years and credit has no age check; an adult already learns through an enrolment made
  by hand. review_enrolment (knowledge.rs:305-437) picks only the oldest child from 7 to under 15.
- **Spec:** Enrolment follows buying. **Code:** It needs two purchases of one good from ONE seller
  within the market's last 64 trades of anything, one review a household a year, and one enrolment a
  review. It returns early when no market has recent trades (258-276). It also enrols for a paid
  office's letters and through a school.
- **Spec:** The technique behind a bought good is what the child is sent to learn. **Code:**
  technique_making (280-296) takes only the FIRST recipe making the good, which may be one the
  seller does not know, so a good made several ways can lead nowhere.
- **Spec:** Proof: a neighbour's child learns weaving. **Code:** No weaving, yarn or cloth technique
  exists in content. Use pottery with the asking household's knowledge taken away.
- **Spec:** News of a find travels as talk. **Code:** word.rs has 18 claim kinds, none about crafts.
  Awareness arises only from ANOTHER settlement (watch_work, 1365, returns early at home;
  see_made_with, 1423), a record or the observer.
- **Spec:** A rival refuses (172). **Code:** Nobody is ever asked today: a paying household is
  always taught. `refuses` (crime.rs:806) covers only believed theft.
- **Spec:** A try session pools members of tied households, as B06 does inside one. **Code:** Today
  only techniques that answer spoilage can be tried at (trying.rs:16-62). In core that is only
  drying, which has no prerequisites, so there is nothing to pool before B06.
- **Spec:** Line anchors: review_enrolment about 235-300; gate about 606-660. **Code:** They are at
  305-437 and 669-714.
- **Spec:** wave-b-prep: finds do not leave the family. **Code:** Nearly true. Knowledge also moves
  when a knower marries out, merges households or moves, and through records, but only laying_out
  can be read.

### Steps

- 1. Move enrolment (reviews, fee, teach and study facts, credit) into population/learning.rs,
  unchanged. Digests: every section equal.
- 2. Chronicle a craft learnt from a teacher of ANOTHER household even when it is an upbringing
  craft. Lessons at home, and beside a member at work, stay out. Digests: chronicle only.
- 3. End an enrolment nobody has attended for a set time, counted from the later of `since` and
  `paid`. Today one lasts for ever and blocks that learner. No save field.
- 4. Add `would_teach`: kin yes and free; otherwise a tie of enough regard, no believed theft, room
  for the learner, and the fee. A household whose recent trades or workshop are in that craft's
  goods may refuse people who are not kin, as a judgement of loss, never a ban. Cut the fee by
  regard, and do not pay once stores fall below what the household keeps. Apply it to today's route;
  show refusals with reason 172, worked out live and not saved.
- 5. Ask tied households within the 30-minute walk, kin first, then best regarded; learners may be
  grown. Remove the early return when no market has trades. Prompts: a durable tool bought once,
  other goods twice; any technique that makes the good and that the seller really knows; a
  neighbour's way that would cost clearly fewer hours than one's own.
- 6. Allow more than one enrolment a review, bounded by hands to spare and food in store, not at
  harvest, and never two people of one home for one craft.
- 7. Set `codified` as a multiple of hours: about 2 for measured recipes, higher for mixed work, 0
  for feel of the hand. My proposal, to be checked against 07-02 and 07-09. Digests: content only,
  unless a world has readers and records.
- 8a. A purchase in one's own village makes the buyer aware of the craft, using Seen(settlement). No
  save number.
- 8b. `share_crafts` in keep_company: its own keyed draw at the existing `share_routine` (0.15), one
  craft a meeting, only one the listener has not heard of. It gives awareness, never hours. New
  source Told(person), one save number.
- 9. AFTER B06: enrolment prompted by B06's own trouble score and by curiosity's small share. One
  score, not a copy.
- 10. AFTER B06: a try session may count what a present member of a tied household knows. One draw
  for the session, and the finder is one person.
- 11. AFTER B06: count households knowing a craft 1, 3 and 5 years after its find, before and after,
  over several seeds, then the paired dashboard.
- NUMBERS: save 238 or the next free at landing, for 8b only. Wire none. Content API none as
  planned; the next free after 251 only if new [knowledge] keys are added.
- DEEPEN LATER: apprentices who live in, fees in labour or coin, guild secrets, prestige in choosing
  a teacher, writing by more than a sole knower, travelling teachers, reviews more often than
  yearly.

### Touchpoints

- All paths below are under kernel/crates unless given in full.
- NEW civ-agents/src/population/learning.rs, plus one `mod` line in civ-agents/src/population.rs.
  Existing calls: enrolment review at population.rs:11326, Teach and Study tallies at 8745-8760.
- civ-agents/src/population/knowledge.rs: 258-658 moves out (enrol_reviews, technique_making,
  review_enrolment, paid_office_technique, first_needed, teach_facts, study_facts, pay_study_fee,
  credit_study). on_known 953-977 is edited. see_made_with 1423 is edited in step 8a.
- civ-agents/src/population/mending.rs: mend_candidates is the pattern to copy: kin's households
  first, nearest first, then tied elders by regard.
- civ-agents/src/population/sickness.rs: tie_households 813, choose_carer 830, call_fee 962,
  pay_food 1038 (takes food with no look at hunger).
- civ-agents/src/population/crime.rs:806 refuses. civ-agents/src/ties.rs: regard_at 579, regard 639.
  civ-agents/src/population/market.rs:3899 food_short.
- civ-agents/src/population/ties.rs:161-305 keep_company: one call beside share_places at 295.
- civ-agents/src/population/ways.rs, about 75: `pace` gives nothing where nobody at home knows the
  technique; add a method that weighs the way as a beginner.
- civ-agents/src/person.rs, about 456-467: KnowSource gains Told(person), code 7. An unknown code
  reads as Founder.
- civ-agents/src/history.rs:270: reason 172, already worded.
- civ-sim/src/frames/people.rs:2065-2130 teaching_words already shows who teaches whom, the fee and
  the hours; add refusals. frames/knowledge.rs:89 source_words and frames/progress.rs:85-91 need
  words for Told. The source crosses as text, so no wire change.
- civ-schema/src/lib.rs, persist.rs, persist/agents.rs: only for the save number of Told.
- content/core/technique/*.toml: `codified` lines only.
- decisions/0008-knowledge-carried-by-people.md section 4: amend, because it
  chronicles only crafts that are not upbringing. docs/briefs/m5-diffusion.md
  section 1.2 lists only moving in, marriage and hire.
- Tests: civ-sim/tests/knowledge.rs (588, 704, 838, 1079, 1228 are the patterns).
- After B06: population/trying.rs and its trouble score and prerequisites function. Leave
  frames/facts.rs alone: B17's branch edits it now and B06 owns could_find_rows.

### Risks

- TIME TO HALF A VILLAGE OF 100, my arithmetic and not a run. Demo records give 4.1-4.4 people a
  household, so about 23 households and half is 12. NOW: a household's crafts pass free to its
  children by about 15, who found new homes; knowing households roughly double each generation of
  about 27 years, so 3.6 doublings is about 95 years, say 60-120, and the line may die out first.
  Everyone past 15 in other families is shut out unless they buy twice, are hired, or marry in.
- AFTER: a 300-hour craft at 2 hours a day is 150 sessions, about 250 days if held 60 % of days,
  plus half a year's mean wait for the review: about 1.2 years a cycle. If every knowing household
  teaches one other each cycle, about 5 years; if a third do, about 10. A 20-hour craft takes about
  2-4 years. This holds only for crafts with a prompt; before B06 firing, charcoal, copper and iron
  smelting stay near the NOW figure.
- Hunger: a 300-hour craft takes 300 hours from teacher and learner alike. Teach and Study score 4.0
  with no effort term (decide.rs 2759-2815). A stranger's fee is half a day of the household's food
  a session, about 75 days of food for one craft, and pay_food never looks at hunger. Steps 4 and 6
  must bound this.
- Plot by the back door: a prompt must never read what a craft leads to, only goods bought, hours
  saved or trouble felt. A craft must still be able to die out.
- Prerequisites: teaching ignores `requires`, as ADR-0008 section 6 allows for learning. A person
  could be taught telegraphy without what it stands on. Decide this on purpose and say so on the
  page.
- Awareness has side effects: a session of trying counts three times for someone aware, and
  read_facts (letters.rs:298) skips a record that is not codified once the reader has heard of the
  craft.
- Writing may fall: only a sole knower in a settlement writes an original (letters.rs:81), so crafts
  that spread stop being written down.
- Spreading firing also spreads the want for a kiln (40 h, 400 kg stone, 300 kg clay by
  wave-b-prep). Land steps 9-10 after F01, with B05's wants in view.
- Conflicts: B06 and L05b edit knowledge.rs, B06 the technique files, B17 persist and schema now. A
  move commit landing in the middle of their work costs them a hard rebase.
- Determinism: share_crafts must draw from its own key, not from keep_company's stream, or every
  later draw moves.
- Scale: talk adds up to one awareness entry per person per craft for life, bounded by the technique
  list. Tie scans must stay inside the yearly review (1/365 of households a day). Neither may loop
  people by techniques by people.

### Proofs

- Step 1: all digests equal on village500 and ten60.
- Step 2: chronicle section only. Steps 3-6: people, households and knowledge may change, but only
  once an enrolment or prompt occurs. Founders bring 14 crafts at share 1.0, so short fixtures may
  stay equal; I did not run them. Step 7: content (and meta) only. Step 8b: knowledge and people
  change early, since only one founder in ten knows laying_out. Steps 9-10: lived sections change.
- Scenes, each in the detailed AND the household-resolved day: a neighbour's child learns pottery
  from a tied household; a grown friend learns; a rival refuses a non-kin asker (172 on the page)
  and still teaches kin; one who believes the asker stole refuses.
- A technique made by a second recipe is learnt from the seller who knows it.
- A second learner is taken with hands and food to spare; none is when food is short, and a fee is
  never paid out of stores the household keeps.
- An unattended enrolment lapses and the learner may enrol again.
- Talk gives awareness with zero hours and never knowledge; hearing twice changes nothing.
- A save in the middle of a course of lessons goes on exactly as the world never saved; saves at
  235, 236 and 237 load.
- A codified craft's record outlives its last knower and a reader learns it; a craft at 0 cannot be
  learnt from the page.
- After B06: two tied households find together what neither could alone, with one draw. The same
  household alone cannot.
- The 1, 3 and 5 year count, before and after, over several seeds, reported with its spread. Nothing
  is required to spread.
- Paired dashboard, reading hunger, deaths, and hours in teaching and study first.
- Smoke, workspace tests, clippy and old-save tests, as for every slice.

### Not checked

- Nothing was built, run or tested. The spread times are my arithmetic, and the digest predictions
  are read from code.
- The 27-year generation, two grown children a knower, 60 % of days with a lesson, and one learner a
  cycle are assumptions. Household size (4.1-4.4) comes from two demo records in PROJECT_PLAN.md,
  not from a village of 100.
- How often teaching and study sessions are really chosen, and how often tools sell.
- Builders' worktrees: I read only commit lists and lists of changed files for b17, f01 and b02, not
  their code, and nothing of l01's changes. One of my checks ran git status and git diff across the
  worktrees; it writes no source file but may refresh a git index. I stopped it when it ran long and
  found no lock file left behind.
- B06 has no branch I could find, so its trouble score and prerequisites function are known only
  from wave-b-prep.md.
- Whether village500 or ten60 ever holds an enrolment.
- What the code can read as 'hands to spare in the season' for step 6; no ready function was found
  or looked for in depth.
- Research 07-02 and 06-08 were searched for teaching, refusal and apprenticeship, not read whole;
  07-09 was not opened. The codified figures are therefore proposals.
- Whether another slice also means to take content API 252 or save 238.

### Note for the builder

Goal: a craft can leave the family that found it, by choice, never by script. Read
  docs/briefs/wave-b-prep.md, ADR-0008 and ADR-0035 first.
Today someone learns another household's craft only by being hired, by marrying in, or by enrolment.
  Enrolment is a yearly review sending the oldest child (7-14) after two purchases of one good from
  one seller. Adults are shut out only by that review; the teaching itself works for them. Nobody is
  ever asked whether they will teach. By my arithmetic a new craft takes about a century to reach
  half a village of 100. Your steps should bring that to roughly 5-10 years for a 300-hour craft
  that has a prompt.
Before starting, agree with the integrator when step 1 lands: B06 owns knowledge.rs and the
  technique files, and L05b edits knowledge.rs too.
Land these before B06, each alone:
1. Move enrolment out of knowledge.rs (258-658) into population/learning.rs, unchanged; all digests
  equal.
2. Chronicle crafts taught across households (on_known, 953). Amend ADR-0008 section 4.
3. Let unattended enrolments lapse.
4. would_teach: kin free; others by regard, no believed theft, room, fee, and rivalry in the craft's
  goods. Reason 172 exists, unused. Cut fees by regard; never pay from stores the household keeps.
5. Ask tied households within the walk, kin first (copy mend_candidates in mending.rs); grown
  learners too. Prompts: a tool bought once, other goods twice, or a way that clearly saves hours.
  Use whichever technique the seller really knows.
6. Several enrolments, bounded by spare hands and food.
7. codified values. It MULTIPLIES hours: 0 cannot be read, 2 is easy, larger is slower. The spec has
  it backwards.
8. Awareness: from a purchase at home, then by talk in keep_company with its own random key. It
  never gives hours. New source Told(person), code 7, takes save 238 or the next free.
After B06:
9. Prompt by B06's trouble score and curiosity share; do not copy the score.
10. Tied households try together: one draw, one finder.
11. Count households knowing a craft at 1, 3 and 5 years, before and after, then the paired
  dashboard.
No wire number. No content API number unless you add keys.
Watch for: hunger (300 hours each from teacher and learner, and a stranger's fee near 75 days of
  food in all); prompts that look at what a craft leads to, which are forbidden; draws taken from
  keep_company's own stream; loops over people by techniques.
Until B06 lands, firing, charcoal, copper and iron smelting have no honest prompt. Do not invent
  one.
Test every scene in both day modes and through a save in mid-course. There is no weaving in content:
  use pottery. Leave population.rs to its owner beyond the mod line, and leave facts.rs alone.

### Note for the reviewer

Check first: step 1 changes no digest. No prompt reads what a craft leads to. Talk gives zero hours.
  share_crafts draws from its own key. Fees never come from stores the household keeps, and teaching
  hours do not raise hunger in the paired dashboard. Refusal is judged by tie, theft and trade, and
  kin are still taught. `codified` multiplies hours (0 = unreadable). Lessons at home stay out of
  the chronicle. Every scene passes in both day modes and across a save in mid-course. Told(person)
  takes a save number. After B06 there is one trouble score, not two, and a pooled session makes one
  draw. A craft can still die out. The 1, 3 and 5 year counts come from several seeds, with their
  spread.

## B08, "Make what is short, weighed over its life"

Not ready as written. Three things must come first.
1. B17 and B05 must land. B17 rewrites drive.rs, mills.rs, value.rs, ways.rs and parts of market.rs.
  B05 puts the share of worth on materials and replaces the parallel arrays.
2. The spec's file list needs drive.rs, engines.rs, mills.rs, firm.rs and digging.rs added. The
  hours a machine saves are known only in the first three.
3. The spec must say what a building session is worth. As written it raises the pull of trips and
  materials only. A full 8 hour session building an engine or dynamo scores w_tools 4 less effort of
  19.2 x sleep pressure, which is below zero from about 2 hours after waking (my arithmetic). Hauled
  materials would then lie unused.
One decision to record: the owner kept lifetime discounting experimental, "nothing is proposed for
  adoption until it reads" (PROJECT_PLAN.md:19775 item 4 and :19820). The later breadth-first plan
  gives ADR-0048 to this slice (breadth-first.md:311). The ADR must cite both and hold the discount
  to the new pull. Whoever integrates B08 should confirm that reading.
GATES, IN ORDER. Paths are under kernel/crates/civ-agents/src/ and lines are at
  ec83546e. [SHUT] means B08 as written leaves it shut.
ATMOSPHERIC ENGINE
1. population/engines.rs:106: no pit has been bailed. Only a body with k_m_day above 0 floods
  (population/digging.rs:80), and coal is the only one of the last six deposit rules in
  temperate_valley.toml that has it; I did not see the rules above those. In effect, only households
  digging wet coal. [SHUT]
2. engines.rs:113-126: only the pit's own household, once a year. [SHUT]
3. engines.rs:149-160: a member must know the technique. m11_world never teaches it
  (examples/m11_world.rs:54-72). [SHUT]
4. engines.rs:162-170: the engine needs an own cost, so this one household must be able to make the
  copper and the bar iron. With no figure it returns silently. [SHUT]
5. engines.rs:179-194 and :210 on: a fuel it can cost, or the pit's own. Open at a coal pit.
6. engines.rs:207: bailed for 180 days or more, and no engine there yet. [SHUT, reasonable]
7. engines.rs, after :215: hours saved x years, at most 20, less the cost must be above 0. The
  figure is then dropped, so nothing later can use it.
8. drive.rs:140, cap_power_wants: one engine per Engine record. Opens after 7.
9. shortfall.rs:113-121: asks for the whole input list however much is built.
10. population.rs:6318: the settlement must know the ore body. Then the walk is at most 60 minutes
  (dig_ore, dig_iron_ore, dig_coal :16). [SHUT beyond that]
11. decide.rs:1488-1495: any full load is worth 2/3. Commit 2 opens this.
12. population.rs:6818 on, best_make: smelting and forging need fuel beyond the hearth's keep, tools
  and inputs.
13. population.rs:7124-7129 and decide.rs:2927-2941: the building session works max_minutes, 480,
  for a flat 4. [SHUT]
14. The pump then needs a whole engine and fuel.
DYNAMO
1. drive.rs, Shaft arm: its recipe must be known, and it needs a ready water installation or a
  named-fuel engine held whole. B17 keeps this. [SHUT without a mill or gas engine]
2. No worth is computed for a dynamo anywhere, so commit 2 has nothing to discount. The nearest
  figure is wires.rs:189 wire_spares_h, for homes that would take light. [SHUT]
3. Then engine gates 9 to 13. No recipe uses a dynamo or an atmospheric engine as a tool, so the
  extra 6 for blocked work never reaches their building session.
4. can_offer (market.rs:261) refuses fixed tools, so a finished machine can never be bought. [SHUT]
WATER MILL
1. mills.rs:111-122: a member must know the water way.
2. mills.rs:130-137: a first review only counts; the next must be 180 days later or more. [SHUT,
  reasonable]
3. mills.rs:139-147: owns no installation and is digging no ditch.
4. mills.rs:148-151: made some of that good since the last count.
5. mills.rs:154-171: own cost now less cost by the wheel must be above 0, with a figure for every
  input.
6. mills.rs:172-203: less what a neighbour's toll mill already saves.
7. mills.rs:204: the wheel needs an own cost.
8. mills.rs:495-575, mill_site: 0.5 m of fall, within the ditch length, 50 m from any other wheel,
  net above 0. [SHUT by terrain]
9. The race is dug, then drive.rs counts the site, then 600 kg of timber and 800 kg of stone.
10. The building session: flat 4, plus 6 only when a job needing the wheel was refused earlier in
  the same decision (decide.rs:2872). It stays positive to a sleep pressure of about 0.5, so the
  wheel is far easier than the other two.
TRADE GATES, ALL THREE
a. market.rs:1175-1200: demand is recorded for tools and salvage only, and only where the household
  has an own cost.
b. best_deal_among's final else (shut_of about :1850, main loop about :1985): ore, timber and stone
  cannot be bought at all.
c. for_sale market.rs:3623 on: tools only. salvage_for_sale picking.rs:285-350: picking only.
d. A buyer pays only out of spare goods, 20 kg a trip. [SHUT for a poor household]

### Refuted: do not build from these claims

- **Claim:** Startable now: bring over civ-agents/src/valuation.rs with its unit tests and its line
  in lib.rs, not its call sites. The builder note says the same ('take that file, not its call
  sites'). **In the code:** The file's own tests fail without the call sites. valuation.rs on
  claude/discounting-exp holds `every_life_a_decision_reads_is_weighed_or_listed`. It reads the
  sources in src/population and population.rs and fails on any line that reads life_years,
  horizon_years or .life without durable_years, unless the line is in its list. It also fails if a
  listed text is not found. At ec83546e such lines stand unweighed and unlisted:
  kernel/crates/civ-agents/src/population/wires.rs:571, :545 and :621; gas.rs:524, :540 and :578;
  trains.rs:1196; market.rs:1252. So this first commit turns `cargo test` red. Take ValuationParams
  and the pure tests, and leave that scan out with a stated reason.
- **Claim:** Step 4, the review note and the proofs: a whole fixed machine should ask for nothing,
  because today's quarter spare asks for a full set of materials again. The files named are
  shortfall.rs and MaterialWants::toward. **In the code:** The symptom is real
  (shortfall.rs:113-121, make.rs:215). The cure would stop the machines. The quarter spare is what
  mends them: make.rs:507-520 says a fixed tool 'worn below whole is out of use until it is mended',
  and in_use returns 0 below 1.0. A wheel wears when it turns (population/mills.rs:476) and a pit
  engine when it runs (engines.rs:361). With no spare, the first hours of wear stop it. The rule
  must be 'ask for the share still missing up to 1 + SPARE_TOOL'. That is a quarter set at most when
  whole, and it must not be nothing. The place is also incomplete. Buying and keeping are driven by
  Holding.keep, which population/market.rs:927-948 fills with the full input list through
  keep_made_of whenever tool_need is above 0. If only shortfall.rs changes, the household still
  keeps back and buys a whole set for a finished or half-built machine.
- **Claim:** Step 5 and the review note: give the dynamo its worth from 'the light its reachable
  homes would take'. The nearest or only source is wires.rs:189 wire_spares_h. **In the code:**
  wire_spares_h (wires.rs:189-208) is what the CUSTOMER saves in an hour of light, up to an hour of
  work. The owner does not get that. What the owner gets is already computed in wire_line_reckonings
  (wires.rs:422-548): worth_h_year = homes x HOME_LIGHT_KW x 4 h x 365 x the meter's price in hours
  of the station's own food, against cost_h for the line's stringing and copper. The meter asks only
  0.1 food-day per kWh (wires.rs:29), about 200 kcal per home-evening. Using customers' savings
  credits the owner with other people's gain, probably many times too much (my reading; not worked
  out). That function needs a whole dynamo to be turning (turns_dynamo, :459), so the builder must
  split out a version for a dynamo not yet built. It must also subtract the line and count the
  owner's own home's light.
- **Claim:** B17's drive_pays has the same number (the yearly hours a machine saves) and returns
  only a bool, so let it return the hours. **In the code:** In the b17 worktree at ac654459,
  drive_pays (population/drive.rs:873-948) weighs only 'other drives': named-fuel engines, sky
  drives and motors (is_other_drive, :176-182). Water and Shaft are false there, and the pit engine
  is wanted by its Engine record alone. It gives no figure for the dynamo, the wheel or the
  atmospheric engine. It is also an `any` over recipes that stops at the first way that pays.
  Returning hours therefore means changing it to a maximum (or a sum with a shared power limit), not
  only its return type.
- **Claim:** The recorded reason is at PROJECT_PLAN.md:8437-8456 (M11d fourteenth part), and the
  first probe is at 8437 on. **In the code:** Lines 8437-8443 are the end of an earlier part, and
  the ninth part, about Stonefield's body beyond a river, starts at 8444. The fourteenth part is at
  PROJECT_PLAN.md:8645-8671: the first probe at 8653-8659 (lost by about 2.8 points), the second at
  8659-8666 (leisure), and the 'Not yet' at 8669-8671. The sketch at :19393 is right. ADR-0048 would
  cite the wrong text.
- **Claim:** B05 replaces the parallel arrays in Shortfall, so drafting commit 1 now would be thrown
  away, or can be skipped if B05 did it. **In the code:** The prepared B05 plan keeps them.
  docs/briefs/wave-b-prep.md:124 says to keep the share of worth 'beside made_for' in shortfall.rs,
  and :123 says to add a share to PatchOption. Nothing there replaces need/blocked/raw. Commit 1
  stays B08's work. It should still wait for B05, because B05 adds a field to the same struct and
  owns the file (:47).
- **Claim:** Worked materials such as bar iron and copper can already be bought; what stays closed
  to buyers is ore, timber and stone. **In the code:** Bar iron, bloom and copper: yes, while held
  is below keep (market.rs:1904-1924). Charcoal is closed too, and the scout missed it. It is a
  Material WITH a heat (content/core/good/charcoal.toml), so it fails the `d.fuel.is_none()` test at
  market.rs:1832-1835 and :1905. It is not purpose Fuel, so it falls to `true` (shut) unless the
  buyer owns a workshop that burns it (holding.works, :1839). Firewood can be bought only for the
  hearth's days or a workshop's fuel (:1926-1950), never for smelting or charcoal burning. By the
  recipes, 200 kg of bar takes about 4,600 kg of charcoal. Fuel is most of the haul, so opening only
  ore, timber and stone leaves the larger part to one household.

### Left out by the reader

- GATHERING AND DIGGING TO SELL IS SHUT IN MORE PLACES THAN salvage_for_sale. Widening that function
  alone changes nothing. decide.rs:1555 counts a sale only when `patch.picks` is true, and :1473
  sizes the load the same way. The dig option sets picks false and sale 0 (population.rs:6390-6392).
  So do the prospecting option (:6465-6467) and the gather option (:6652-6654). With no need of its
  own the trip is refused as NotNeeded (decide.rs:1556-1558). dig() also uses its own `needed`
  (population.rs:6301), and prospecting needs tool_need_kg above 0 and `raw` (:6406).
  salvage_for_sale measures what 'lies' only in heaps and tips and refuses a household that is not
  housed (picking.rs:315-330). Each needs a change.
- MAKING A MATERIAL TO SELL IS SHUT IN best_make TOO. Widening for_sale is not enough.
  MakeWorth::Sale is reached only inside the branch for goods that are tools
  (population.rs:6946-6967). A material is made only for the household's own building or through
  made_for (:7008-7036), and otherwise falls to NotNeeded (:7075). shortfall.rs:77-81 also finds no
  way for a for_sale good that is not a tool, so its ore and charcoal would never be asked for.
  Without both changes nobody makes bar or copper to sell, though for_sale returns a value.
- THE PULL BLOWS UP NEAR THE END, SO THE CAP DECIDES EVERYTHING. Worth is multiplied by the share of
  the REMAINING work this session closes. The last sessions close nearly all of it and would earn
  nearly the whole life's worth, thousands of hours at 2 points an hour. Every machine then ends
  pinned at the cap, and the cap, a tuning number, sets behaviour instead of the discount. Say this
  in the ADR. Consider dividing by the whole work or by the hours left, so each hour is worth worth
  / hours, as session_at_site already does (decide.rs:938-975).
- THE PIT ENGINE PROBABLY NEVER PASSES ITS OWN REVIEW. B08 changes nothing there. The existing scene
  plants 5,000 hours of bailing a year to make it pass and shows that 50 is not enough
  (civ-sim/tests/coal.rs:550 and :571-575). One digger's session is at most 3 hours (dig_coal.toml).
  The proof 'an engine at a wet coal pit' would again rest on a planted tally. Read real bailing
  hours per pit in a lived world before choosing this machine as a proof. I did not work out the
  threshold.
- A MATERIAL WITH NO OWN COST IS BOUGHT AT ANY PRICE. The buying branches value it at infinity when
  the buyer has no figure (market.rs, `costs()[g].unwrap_or(f64::INFINITY)`, in the salvage,
  worked-material and fuel branches). Opening raw goods the same way lets a buyer give all its spare
  goods for one load. Step 9 (use the offered price as the cost) must land with or before the
  opening, not last.
- RECORDED DEMAND FOR MATERIALS HAS OTHER READERS. It starts errands to other settlements to fetch
  the good and sell it at home (market.rs:3025-3040), raises sellers' asks (:1467 on), draws a
  workshop's wage offers (firm.rs:934), and in B17 counts as a year's need for a drive
  (needs_a_year, drive.rs:953-970). So step 7 alone moves worlds well beyond the builder household.
  The change list and the paired reading should name these four.
- THE GO OR NO-GO NEEDS ITS GATES READ BEFORE THE PULL IS BUILT. A dynamo needs a ready installation
  or a whole gas engine, and only one of the last recorded taught settlements wanted one. In that
  run it held 0 of 2,096 kg of iron ore (demo run 154, PROJECT_PLAN.md, after :11230). Copper bodies
  were across a river or never found (:8444-8455, :11203 on). Run the readings step on the merged
  base first. If no taught household has a site and both ores within reach, B08 cannot pass however
  well it is built.
- NOT CHECKED BY ME: nothing was built, tested or run. I did not read B05's or B06's code (none
  merged), how a firm would take a material as a line after a NewFirm sale, whether iron ore and
  copper bodies now lie within reach in the m11_world map after B18 and B28, the size of a dynamo's
  real yearly income in hours, or whether the discounting repeat has been read. B17's worktree has
  uncommitted edits in drive.rs, so its line numbers will move.

### Stale in the spec

- **Spec:** PROJECT_PLAN.md:18637 and :18778 hold the recorded reason and the sketch of the
  discount. **Code:** Both lines now hold other matter. The recorded reason is at
  PROJECT_PLAN.md:8437-8456 (section 7, M11d fourteenth part). The sketch is at :19393, 'A want
  weighed over years, deferred: needs an ADR'. The later design is part C of
  docs/briefs/deferred-mechanisms.md:837.
- **Spec:** Three taught settlements built nothing in eight years because iron trips lose to leisure
  (w_tools 4, w_play 3, w_social 5). **Code:** The records are eight-year runs, but the example's
  default is 15 years (m11_world.rs, YEARS). Play is ages 2-12 and digging starts at 14, so for an
  adult the rivals are company and rest. The first probe (PROJECT_PLAN.md:8437 on) found ore trips
  losing by about 2.8 points to water, wood, field work and smelting. Only the second found leisure.
- **Spec:** A dynamo's 2,080 kg. **Code:** That is iron ore alone. By the recipes a dynamo also
  takes about 2,400 kg of copper ore and about 28 t of wood, over 1,600 loads (my arithmetic). Fuel
  is most of the hauling.
- **Spec:** decide.rs:1479-1486 and 1563-1570: a trip pulls w_tools x the share of one load.
  **Code:** The share is at decide.rs:1488-1495 and the terms at :1579-1581. A fixed machine counts
  as blocked until it stands whole, so its trips already get w_tools 4 and w_deadline 6: about 6.7
  points for a full load.
- **Spec:** Replace the parallel arrays tool_material, _blocked and _raw in shortfall.rs. **Code:**
  Shortfall has six fields: need, blocked, raw, made_for, fuel, ways (shortfall.rs:26-40).
  population.rs:6190-6200 still unpacks them under the old names. The amounts are filled by
  MaterialWants::toward (market.rs:3753).
- **Spec:** Market demand counts only tools (market.rs:1156-1175). **Code:** The loop is at
  market.rs:1175-1200, and salvage is added after it.
- **Spec:** People sell only tools, holding one spare (market.rs:3615-3683). **Code:** A household
  offers any good it has to spare except fixed tools and goods kept back (can_offer, market.rs:261).
  Worked materials such as bar iron and copper can already be bought. What is tools-only is making
  in order to sell (for_sale, :3623); picking salvage to sell also exists (picking.rs:285).
- **Spec:** A part more than three recipes deep is ordered instead of refused. **Code:**
  MATERIAL_DEPTH 3 (market.rs:3864) does not stop these machines: the demo's dynamo already asked
  for iron ore. The nearer refusal is an own cost of None when one craft in the chain is unknown.
- **Spec:** At least one taught settlement must build a dynamo or an engine. **Code:** The example
  teaches the gas engine and dynamo but not the atmospheric engine, so that one cannot appear except
  by discovery.
- **Spec:** Saves: if posted demand must persist, one additive table. **Code:** Not needed. unmet
  and unmet_h are vectors over all goods, already saved (tce_save.fbs:1057-1058;
  persist/agents.rs:9711 and :9850) and already on the wire (tce_wire.fbs:1764-1765).
- **Spec:** Commit 4 implies iron and copper were the only shortages. **Code:** B18 and B28 have
  since put iron ore and copper beds in the uplands. A body still has to be walked within 50 m of
  and dug within 60 minutes. Sedgehollow's body lay 56 minutes out and was never found in two later
  runs (PROJECT_PLAN.md:11203 on).

### Steps

- 1. Now: valuation.rs with its unit tests. No callers. Digests equal.
- 2. Now: m11_world's extra readings. No world change.
- 3. After B17 and B05: one list per household of good, amount short, worth and what for, in place
  of Shortfall's parallel fields, or build on B05's list if it already did this. Same amounts, same
  order. Digests exact.
- 4. Ask only for what is unbuilt: a fixed machine partly built asks for the remaining share of its
  inputs, and one standing whole asks for nothing (today the quarter spare asks for a full set
  again). Digests change where a household holds a fixed tool or part of one. Commit it alone.
- 5. Keep the hours: review_engine, mill_site and drive_pays give the yearly hours saved. Give the
  dynamo a figure from the light its reachable homes would take. Work it out when asked, never save
  it. Digests equal.
- 6. Weigh over life, Reason 35. Pull = the greater of today's and the discounted worth of the share
  of remaining work this session closes. Count the share in hours of work, not kilograms, so wood
  and copper add up. Give the whole trip's points, as the walking and effort terms are whole-trip.
  Cap it below hunger and food shortage. Use it for trips, making materials and the machine's own
  building session. Everyday tools unchanged. Digests change.
- 7. Record demand for materials a machine lacks, up to what the household's spare goods could pay,
  faded by the market's own memory. Open raw goods to a buyer who has recorded such a want. Reason
  37. Digests change.
- 8. Gather, dig and make to meet that demand: widen salvage_for_sale and for_sale to materials. A
  household never works to sell a good it is itself short of. Food and hearth fuel are held back as
  now.
- 9. When a craft in the chain is unknown but the part is on offer, use the offered price as its
  cost, so a household that cannot smelt can still weigh a machine. Without this engine gate 4 stays
  shut. If the slice runs long, record it as its own follow-up.
- 10. Scenes: a mill, an engine at a wet coal pit, a dynamo beside a mill, and ore sold to a
  builder, in both day modes.
- 11. ADR-0048, NUDGE entries, plan section 9. Then the integrator runs the paired dashboard and
  m11_world on the homelab. If nothing is built, record which gate stopped it, allow one nudge pass,
  and do not land B25.
- Deepen later: finds of ore shared between settlements, wells and buildings weighed over life,
  selling whole machines, credit, carts for heavy loads.

### Touchpoints

- civ-agents/src/valuation.rs (new, from claude/discounting-exp) and lib.rs: the discount.
- population/shortfall.rs:26-122 and population/market.rs:3753 (MaterialWants::toward): the one
  list, and asking only for the part of a machine still unbuilt.
- population/engines.rs:142 on (review_engine): return the yearly hours saved, not only yes or no.
- population/mills.rs:107 on (review_mill) and :495 (mill_site): the same.
- population/drive.rs: cap_power_wants, and B17's drive_pays, which computes the hours saved and
  returns only a bool. Have it return the hours. Its number is undiscounted.
- population/wires.rs:189 (wire_spares_h): the only source found for what a dynamo would bring.
- decide.rs: PatchOption :473, TradeWorth :699, MakeWorth :773, the trip's worth :1488-1581, the
  building session :2927-2941. Precedent for hours in points: session_at_site, w_walk_hour x hours x
  pace x saves_per_hour.
- population.rs: wants :6044, the shortfall call :6188, dig :6300 on, best_make :6818 on, session
  length :7124-7129.
- population/market.rs: can_offer :261, demand :1175-1200, record_unmet about :1293, the closed
  goods (shut_of about :1850), the buying branches :1870-1985, for_sale :3623.
- population/picking.rs:285-350 (salvage_for_sale): the pattern for gathering to meet recorded
  demand.
- population/firm.rs:896 on (plan_wage_for): already reads market.unmet for a line, so demand for
  materials can also draw hired hands.
- history.rs: OverItsLife = 35 and MarketShort = 37 exist with words. No new reason code is needed.
- civ-sim/examples/m11_world.rs, and new scenes under civ-sim/tests.
- Numbers: save none (238 is next free), wire none (1.126), content API none (252). r and b can be
  constants. As a content table they would take content API 252, or 253 if B21 takes 252.

### Risks

- Overwhelming pull. At w_walk_hour 2 a point, a machine worth several times its cost scores tens of
  points for a day's work against w_food 10 and w_hunger 10. Without a cap a household could build
  while it starves.
- The opposite: if the building session is left at a flat 4, materials pile up and nothing is built.
  The code records the same fault once before (population.rs, the comment above :7123: 'a household
  never forged its bar').
- Clash with B17 and B05, which edit the same functions. Starting commit 3 early wastes the work.
- Discounting only the pull while the engine, mill and drive reviews stay undiscounted gives two
  measures of one thing. Say so in the ADR. Changing the reviews too would alter where mills are
  set, and the experiment's fifty-year run showed large differences (moves 140 against 358, fuel
  sold +19 %), one sample.
- Order loops: ore wanted for a machine wanted to dig ore. Bound it by depth and by never recording
  demand for what is being made to sell.
- Fuel: about 28 t of wood for one dynamo may strip near woods and leave hearths cold. Watch fuel
  and deaths in the paired run.
- Speed: a worth figure in every decision is dear. Compute it once per household decision and only
  when a machine is wanted.
- The go or no-go may fail for reasons outside the slice: no ore body found, no mill site, or a want
  that dies with its household. Record that; do not tune until it passes.
- Lived worlds change from commit 4 on, so scenes that depend on a household's exact day may move.
  Re-establish their premises; never loosen them.

### Proofs

- Exact digests, every chunk, on the standard worlds for steps 1, 2, 3 and 5. Steps 4, 6, 7, 8 and 9
  are declared changes, each with a list of what moved.
- Unit: a hoe's pull is the same to the bit. A dynamo's is larger, falls with a shorter life, and
  never passes the cap.
- Unit: a full building session on a dynamo scores above rest in the middle of a day when worth
  exceeds cost, and does not when it does not.
- Unit: a half-built machine asks for half its inputs; a whole one asks for none.
- Unit: recorded demand never exceeds what the spare goods could pay, halves in 30 days, and a
  two-good loop ends.
- Unit: hunger, thirst and an empty food store each outrank the strongest machine pull.
- Scenes in both day modes: a mill, an engine at a wet coal pit, a dynamo beside a mill, and one
  household selling ore to another that is building. In the ore scene the buyer cannot dig and the
  sale carries Reason 37.
- Existing scenes to keep green: civ-sim/tests/coal.rs:537 and :569, wires.rs:1163 and :1237.
- Save and load part-way through a build, then live on: same digests as a world never saved.
- Paired dashboard over fifty years: people, deaths, fuel, food in store, trades by good, against
  the same base.
- m11_world rerun, recorded whatever it shows, naming the gate that stopped each wanter.

### Not checked

- No build, test or world was run. The score of a building session, the loads and the wood are my
  arithmetic from the content and code.
- B05's code does not exist yet. What it will do is taken from docs/briefs/wave-b-prep.md.
- B17 is unfinished (its worktree at ac654459, with uncommitted work). I read its cap_power_wants,
  drive_pays and needs_a_year; the rest only as a diffstat.
- Line numbers marked 'about' were not pinned exactly. B17 and B05 will move most lines in drive.rs,
  mills.rs and market.rs.
- Whether the atmospheric engine's net worth is positive at a typical pit. It turns on hours bailed,
  which I did not work out.
- How often a refused job puts the wheel on the blocked list before its building session is weighed.
  That depends on the order of activities.
- Whether household-resolved days weigh trips and building sessions by exactly the same terms. I
  read the shared decision code, not the whole resolution path.
- How a boat would be weighed for an ore body across water.
- Whether firms can hire hands to build a machine for their owner. I read only the wage planning for
  goods made to sell.
- The state of homelab runs, and whether the seeded repeat of the discounting experiment has been
  read since 2026-12-17.

### Note for the builder

B08 makes households work toward a big machine over seasons, and lets others supply the parts. Start
  only after B17 and B05 land.
What you will find:
- An engine is weighed only by a household bailing its own wet coal pit for 180 days, and only if it
  can make the copper and iron itself (population/engines.rs:106-207). A mill is weighed in
  population/mills.rs:107-255. A dynamo is never weighed at all: it is wanted wherever a ready mill,
  or a whole gas engine, stands (population/drive.rs, cap_power_wants).
- The hours saved are worked out in those reviews and thrown away. Keep them. That is the worth you
  discount. B17's drive_pays has the same number and returns only a bool.
- The discount function is already written and tested on claude/discounting-exp,
  civ-agents/src/valuation.rs. Take that file, not its call sites. The owner kept discounting
  experimental, so ADR-0048 must say this slice uses it only for the pull toward machines.
Three traps:
1. A machine's building session is always up to 480 minutes and worth a flat 4
  (population.rs:7124-7129, decide.rs:2927-2941). Its effort outgrows that about two hours after
  waking. Raise the worth of this session as well as the trips, or nothing gets built.
2. A partly built machine still asks for all its materials, and a finished one asks for a whole set
  again, because of the quarter spare (shortfall.rs:113-121, make.rs:215).
3. Hours turned into points are large. Cap the pull below hunger and food shortage, and test that.
Count the share a trip closes in hours of work, not kilograms, and give points for the whole trip,
  since walking and effort are counted for the whole trip.
Trade: demand is recorded for tools and salvage only (market.rs:1175-1200). Ore, timber and stone
  cannot be bought (the final else in best_deal_among). Making to sell covers tools only (for_sale,
  market.rs:3623). salvage_for_sale in picking.rs:285 is the pattern to widen. The market's unmet
  lists already cover every good and are already saved and sent, so you need no save, wire or
  content number. If you find you do: save 238, wire 1.126, content API 252.
Order: discount function; one list of shorts with exact digests; ask only for what is unbuilt; keep
  the hours; weigh over life (Reason 35); record demand for materials; gather and make for it
  (Reason 37); use an offered price where a craft is unknown; scenes; ADR and records. Push each
  alone and say which digests moved.
m11_world does not teach the atmospheric engine. Either teach it and say so in the record, or judge
  the run on the dynamo and gas engine.
Never script an outcome. If nobody builds, record which gate stopped them, allow one nudge pass, and
  leave B25 out.
Do not widen to wells, buildings, credit or sharing ore finds between settlements. Those go on the
  deepen-later list.

### Note for the reviewer

Check these first: - Steps 1, 2, 3 and 5 leave every digest equal; the others say what moved. - A
  hoe's pull is unchanged to the bit. - The machine's own building session is weighed over life, not
  only the trips. - No machine pull can outrank hunger or an empty food store. - A half-built
  machine asks for half; a finished one for nothing. - Demand never exceeds what the buyer could
  pay, and no loop of orders runs on. - The dynamo's worth comes from what it would light, not a
  chosen constant. - ADR-0048 cites the owner's decision to keep discounting experimental. - Both
  day modes have scenes. - The m11_world record names the gate that stopped each wanter, and B25
  stays out if nothing was built.

## B07: cloth, glass, paper and machine tools

Not ready as a whole, and not content only. The test scaffolding, the start-list web check, the core
  sand and one glass file can be written now. Everything in cloth waits for B05's yarn, cloth and
  garment and for the verb `serve`. Microscope and book wait for B06's `know`. The powered loom
  waits for B17 plus a kernel rule that B17 does not have. Paired runs wait for B08.
GOOD BY GOOD: route / use / cost, on what is in the code.
- SPINNING WHEEL, JENNY: route and use only once B05's hand-spun yarn exists; then plain content, as
  other ways to the same yarn. Hidden kernel work: whoever knows a craft wants its machine whether
  or not they want what it makes.
- POWERED LOOM: as above, plus a drive rule. B17's needs_a_year counts food the household eats and a
  workshop's market lines, not cloth for the home.
- SEWING MACHINE: another way to B05's garment. Content after B05, same machine-want fault.
- GLASS: a vessel that keeps grain passes the reach rules today once core sand exists. It will
  probably lose to the pot (6 h a pot plus 1 h a session, 35 kg), so it may never be made. Its real
  uses are lens and lamp.
- LENS, SPECTACLES: spectacles have no use today. They need `serve` with a want (B05) or `work`
  (B09). No want knows age or reading.
- MICROSCOPE: `know`, B06.
- PAPER, PRESS, BOOK: a book can be a `know` good after B06. Paper that is written on, a press that
  copies, and a book that holds a craft are all kernel work: letters.rs reads and uses up no good.
  Paper's only content use is as the book's input. The press's is as a tool of the book's recipe.
- CLOCK: no source where the spec cites one and no use but a want. `serve` after B05, or later.
- LATHE, MACHINE TOOLS: the only group that can be written and pass reach today with no new core
  good, as cheaper ways to core metal goods. Same machine-want fault.
- WIRE: passes only as an input to another way of making a core good such as the dynamo. Otherwise
  E3010. The line uses copper itself. Leave to B25.
- BREWING: ale only as `serve` of a want. As `food` it would be made from grain whenever ready food
  is short. SPIRITS: no use until B13, so refused; move to B13.
- SALT: no use in B07; move to B25 or B13.

### Refuted: do not build from these claims

- **Claim:** Risks: lay sand as 'narrow, poorly exposed bodies' so that it does not keep fields off
  it. **In the code:** This would shut the glass route in most settlements. `needs_known` passes
  only if the settlement knows a deposit
  (kernel/crates/civ-agents/src/population/knowledge.rs:905-928). A settlement learns of one only
  when somebody walks past an EXPOSED body (population/deposits.rs:391-470, filter at :440), or when
  platform digging happens to cut into a covered one (population/digging.rs:505-549). Nobody goes
  looking for sand before glass is known, because prospecting needs a want
  (population.rs:6401-6418). So sand must be common and exposed. Clay is the nearest pattern: 4
  bodies a km2, exposed_share 0.3 (content/core/land/temperate_valley.toml:475-486). The field cost
  is real (civ-agents/src/farm.rs:1015-1031), so keep the radius small, not the exposure low.
- **Claim:** Step 5: put the lathe and machine tools on second recipes for gas engine, dynamo and
  tilt hammer, 'plain content' once the machine rule is in. **In the code:** There are three faults.
  (1) A recipe has ONE technique (civ-agents/src/params.rs:806-807). An invention recipe defaults to
  the invention's own technique, and its `work` table may not add another
  (civ-content/src/invention.rs:36-43 and the recipe fill). A lathe recipe for a dynamo is therefore
  open to anyone who knows lathes and has never learnt dynamos. `recipe_known` in
  population/drive.rs:150-156 would also count them as knowing how to make one, and so want one.
  `requires` limits only finding, not learning from a knower. (2) Step 4 cancels step 5. A household
  makes at most about one such machine in 40,000 h of use, so 'a year's use of its product repays
  it' never holds and no lathe is wanted. (3) The products are themselves capped to nearly nothing
  (drive.rs:140-222: a site, a pit, or fuel plus a known dynamo). The tilt hammer's own use needs a
  crew of 2, so only a works uses it (content/core/good/tilt_hammer.toml). The files would validate
  and change nothing.
- **Claim:** Glass: the vessel 'will probably lose to the pot (6 h a pot plus 1 h a session)', so
  state in the file whether it beats the pot in hours. **In the code:** Nothing compares two
  different store goods by hours. `beaten` weighs only recipes with the same first output
  (population/ways.rs:206-233, `lookup.makers(g)`). Every store good a household can make gets its
  own want for the SAME food on the floors (population.rs:6171-6188), and the materials for each are
  asked for as well (population/shortfall.rs, loop over `pots`). The choice is a session score: food
  kept in that session, saturating, less effort (decide.rs:2920-2924 and the Effort term after it).
  A small, quick vessel could win and a large, cheap one could lose. A household that knows glass
  will want sand, ash and clay together. The scout did say this was not traced.
- **Claim:** The cost table 'must do its own sum' because own_costs leaves out sessions, elapsed
  days, power and crew. **In the code:** True of `own_costs` (civ-agents/src/value.rs:181-256), but
  since B03 the choice of way uses the public `value::way_h` (value.rs:284-318). That already counts
  session hours and session fuel, crew, tool wear at cost and the hours a unit waits on power. A
  second private sum in the test would drift from what households decide by. Build the table on
  `way_h`, adding the spread of elapsed days if wanted. Note that `review_mill` and `review_engine`
  still use `own_costs`.
- **Claim:** A household could set a wheel for a loom through review_mill, which reads what it made
  last year. **In the code:** It can, but the reading would be wrong. `made` adds the amounts of
  EVERY output of its known powered ways into one figure (population/mills.rs:123-129; still so in
  the b17 worktree, mills.rs:139). That total is then multiplied by the saving per unit of the
  single best way (mills.rs:150-185, and `mill_site`'s gain). With cloth added, hundreds of
  kilograms of flour would be priced at cloth's many hours a unit, so a wheel looks hugely
  worthwhile. The sum must be split by output before any powered loom lands. The scout lists only
  needs_a_year and drive_pays as the kernel work.
- **Claim:** The start hands non-fixed machines to founders whose techniques want them. **In the
  code:** It is wider than that. The start's techniques are appended to the profile's founder list
  (civ-sim/src/lib.rs:237-246). Each founding household is then given every non-fixed tool any
  listed technique wants, whether or not anyone in it knows the craft
  (civ-agents/src/found.rs:716-736; population.rs:2362-2383). A 0.1 share of spinners still puts a
  wheel in every home. Neither place calls cap_unpaid_wants, so step 4's rule would not reach it.

### Left out by the reader

- SAND IS NEVER PROSPECTED FOR, even by people who know glass. Prospecting needs `raw`
  (population.rs:6416-6418). `raw` is set only for the inputs of a material whose recipe passes
  can_work (population/market.rs, MaterialWants::toward and way_to_material). can_work_way_with
  needs each input held, gatherable, pickable or in a KNOWN deposit (market.rs:346-393). Ores pass
  because they are also gathered as surface patches; sand would have only a dig. So glassmakers in a
  place with no known sand never look for it, and founders of `Cloth and paper` who know glass begin
  that way. Give sand a gathered surface resource as well, or change the rule, and add a scene for
  it.
- If one recipe goes straight from sand to vessel (the plaited_sack pattern), sand is the store's
  own material, `raw` stays false, and nobody looks for it in any case. Glass must be a separate
  material good.
- Sand from the start needs its own proof. Before judging glass, report for each seed how many
  settlements know a sand body in years 1, 10 and 50, as wave-b-prep.md asks for ores.
- Ash per unit is a hidden gate. A way counts ash as to be had only if ONE heap or tip holds the
  whole amount a unit takes, or a neighbour offers it (picking.rs:126-138; market.rs:382-388).
  Hearth ash does reach the household's own heap (person.rs:1511; population.rs:10807). At 0.5 % of
  roughly 1.1 kg of wood a person a day that is about 10 kg a year for five people (my arithmetic).
  Size the recipe's ash per unit well below that.
- Step 4's rule needs a different measure for machines that make rare, dear things (lathe, machine
  tools) than for those that make yearly goods (wheel, loom). Settle what machine tools make before
  writing the rule. Goods a household really renews, or parts sold through B08, are the candidates.
  Otherwise strike them to B25 and say so.
- A second technique gate on a recipe (both the lathe and the thing made) is a kernel and content
  API change that nobody has listed. The alternative is one recipe per pairing with `requires`,
  which still leaks through learning from a knower.
- Split the yearly tally by output in review_mill (mills.rs:123-150) and MillSeen. MillSeen is a
  household field read a year later, so check whether splitting it needs a save number before
  keeping the claim 'no save'.
- Founding needs its own test: under the new start, a household with no knower holds no machine.
  Marking wheels and sewing machines `fixed` is the cheap way; otherwise found.rs:716 and
  population.rs:2362 must change.
- On today's plan, what lands before B05 is glass alone, whose vessel duplicates the pot. That would
  look like progress while changing almost nothing. Put lens and microscope next to it as soon as
  `know` is live, and do not count the vessel as the slice's proof.
- Knowledge still does not leave a family before B19 (wave-b-prep.md, point 1). The slice's
  default-start pair will probably show none of these goods whatever the files say, so taught scenes
  and the new start carry the proof.
- Not checked: nothing was built or run. I did not read B02's tests, firm.rs in full, F01's kernel
  changes in detail, engine and pit rules beyond engines.rs:95-240, 08-economy for clocks, or any
  B05 or B06 code, as I found no branch for them. How often walks pass a clay-like sand body was not
  measured.

### Stale in the spec

- **Spec:** The slice is 'content only' (GOAL). **Code:** Kernel work is hidden in it.
  make.rs:75-120 wants at least one of every per_worker > 0 tool of any known work, whatever its
  product is worth to the household. cap_unpaid_wants (population/ways.rs, from about :300) drops it
  only if every recipe using it has another way that costs no more at one batch, and does not weigh
  yearly use. Drives count no cloth for the home. Records use up no paper.
- **Spec:** 'Powered ones take any drive (B17).' **Code:** The recipe must name
  core:good/water_wheel as the drive's place, with kwh_per_unit (mills.rs powered_ways, :630). It
  must need one person: a machine wanting a crew is left out of a household's mill and is worked
  only at a works. In the b17 worktree, drive_pays and needs_a_year count food eaten at home and a
  workshop's market lines only. A household could set a wheel for a loom through review_mill, which
  reads what it made last year, but would not get an engine or motor for one.
- **Spec:** At most two people to a machine. **Code:** best_make refuses any crew above 1 outside a
  works (NoCrew). At a household only 1 works.
- **Spec:** Book: `know`, 'and a high `codified` rate for what it holds'. **Code:** `codified`
  belongs to a technique, not a good, and is how many times its learn_h learning from a record takes
  (technique.rs: 0, or 1 to 100). High means slower. letters.rs:230-355 learns at
  minutes/60/codified from a household's records and touches no good. Setting `codified` is B19's.
- **Spec:** Clock, 07-09 :327-346. **Code:** Those lines hold pulp paper (I12, :327) and I16-I24
  (:338-346). No clock is there. A search of 07-technology and 08-economy found only passing
  mentions of clocks, none with inputs or hours. The clock is an authoring prior.
- **Spec:** Spinning wheel, jenny, loom, sewing machine at 07-07 :421-423. **Code:** Spindle wheel
  is TX16 at :395. Jenny IN01 is :421, power weaving IN04 :424, sewing machinery IN05 :425. IN04 and
  IN05 give no hours or power.
- **Spec:** Lathe, machine tools, wire drawing (07-07 :412). **Code:** :412 is WO04, a wood lathe
  (turned bowls, handles, pegs). No metal lathe or wire drawing was found on that row; mark all
  three authoring priors.
- **Spec:** Glass from sand and ash; the brief's table (breadth-first.md:182) cites 07-05 :274-277.
  **Code:** The research supports silica, flux, furnace, containers and forming, at 900-950 then
  1,000-1,100 C (:175), but gives no hours, batch or fuel a kilogram. It warns glazing is not clear
  optical glass. Core ash is what works' fires leave or is picked from middens; no hearth activity
  stocks it. It is scarce.
- **Spec:** Sand and salt are new core raw goods in this slice. **Code:** Neither exists yet. Sand
  is used by glass. Salt is used by nothing in B07, so it would be a good without a use (first use
  B25 brine or B13).
- **Spec:** Implied: a glass technique that `needs` sand. **Code:** Nobody wants sand before glass,
  so `needs` gives E3009. `needs_known = ["core:good/sand"]` is not checked for wanting and asks
  only for a deposit (b02's reach.rs).
- **Spec:** Brewing and distilling to spirits, used by B13; yet 'each invention does something on
  the day it lands'. **Code:** Spirits have no use before B13: E3010, or E3012 for a `health`
  effect. effects.rs has `LIVE` empty today.
- **Spec:** Test file kernel/crates/civ-agents/tests/later_arc.rs. **Code:** civ-agents has no tests
  directory. Scenes are modules of civ-sim/tests registered in scenes.rs; the pattern is
  civ-sim/tests/inventions.rs. civ-content/tests/later.rs does not exist either (only content.rs).
- **Spec:** resolve_starts, civ-content/src/lib.rs:1700-1797. The start gives knowledge, skills and
  tools. **Code:** It is at lib.rs:1989. A start has founders, skills, name and description, and no
  tools field. Founders bring every non-fixed tool their techniques want, so a wheel or sewing
  machine that is not `fixed` is handed out; a fixed loom, press or lathe is not. Skills are allowed
  only for a skill founders lack that is the domain of a technique in the start.
- **Spec:** Every new way must beat the way before it in own hours at realistic use. **Code:**
  value.rs own_costs leaves out sessions, elapsed days, power and crew. The cost table must do its
  own sum: unit hours, session hours at a real batch, inputs, tool wear, power.
- **Spec:** Spinning wheel is the first cloth entry here. **Code:** wave-b-prep.md gives B05 bast,
  cordage, hand-spun yarn, cloth, garment and blanket. None is in content today. B07 may only add
  ways to B05's ids.

### Steps

- 1. Scaffolding, now. Cost table test in civ-content/tests/later.rs: hours, iron, copper and fuel
  of the whole chain by its own sum, with a stated yearly spare-hours figure and a limit in years.
  Presence check in founding.spec.ts. No content changes.
- 2. Core sand, now, kept on the branch: good, dig_sand, keyed deposit last, and the order test's
  new row. No salt.
- 3. Glass, now, after 2. Technique with needs_known sand and tried_in make_pots; glass from sand,
  ash and fuel; a vessel that keeps grain. Fit the melt to a beginner's day as F01 does for bricks
  (session_h 2, enough units in max_minutes). State in the file whether it beats the pot, and on
  what.
- 4. Agree the product rule with B05 and B08: a per_worker machine is wanted only where the yearly
  use of what it makes saves more hours than the machine costs over its life. One function, one
  scene that fails without it. If B05 or B08 already brings it, use theirs.
- 5. After 4: lathe and machine tools, as second recipes for chosen core goods. Choose dear ones
  (gas engine 800 h, dynamo 600 h, tilt hammer 400 h), not a 5 h axe. Try at forge_bar and the
  engines' own making. One person.
- 6. After B05 and 4: spinning wheel and jenny to B05's yarn; sewing machine to its garment. One
  commit each. Hours: hand spindle 25-33 m/h measured, wheel about 214 m/h measured, jenny 3.2 to
  9.3 times hand spinning (07-07) or 2-4 (07-12). Do not count the jenny's gain twice over the
  wheel.
- 7. After B17 and 6: powered loom, core:good/water_wheel as the place, kwh_per_unit a prior, crew
  1; and cloth made for the home counted in needs_a_year and drive_pays. This is kernel work and
  needs its own scene and digest.
- 8. After B06: lens and microscope (`know`), pulp paper, press as a tool of the book's recipe, book
  (`know`). Say in the file that records do not yet use paper.
- 9. After B05, by choice: spectacles, clock and ale as `serve` of a want B05 keeps, or strike them
  to the deepen-later list. Never ale as `food`.
- 10. Start `Cloth and paper`: only techniques that gate work a founder can do and that the people
  profile does not give; textiles and any other skill only as the domain of one of them.
- 11. Scenes: each good made once and used once, in civ-sim/tests/later_arc.rs.
- 12. Records commit: plan, README, briefs, NUDGE entries, numbers. Then the paired runs, after B08.
- Deepen later: spirits (B13), salt (B25/B13), wire (B25), writing on paper and copying by press,
  optical glass quality, flyer spinning (TX17), telling (B12).

### Touchpoints

- content/later/invention/*.toml, one file and one technique each (a second [technique] is not
  allowed); copy plaited_sack.toml
- content/later/start/cloth_and_paper.toml, copying the form of
  content/core/start/kilns_and_copper.toml (shares of 0.1)
- content/core/good/sand.toml, content/core/activity/dig_sand.toml,
  content/core/land/temperate_valley.toml: one [[deposit]] with keyed_ids = true after the last one
  (copper beds)
- kernel/crates/civ-content/tests/content.rs:
  the_cores_deposit_rules_are_only_ever_added_to_at_the_end (about :2236) must gain
  ("core:good/sand", true) as its last row
- kernel/crates/civ-content/tests/later.rs (new): cost table
- kernel/crates/civ-sim/tests/later_arc.rs (new) and one line in civ-sim/tests/scenes.rs
- web/e2e/founding.spec.ts:39
- Kernel, by agreement with its owners: make.rs tool_wants_for and population/ways.rs
  cap_unpaid_wants (machine wanted only as far as its product); population/drive.rs drive_pays and
  needs_a_year (B17's file); civ-content/src/reach.rs `wanted` (B05's)
- Last commit only: PROJECT_PLAN.md, content/README.md, docs/briefs/breadth-first-slices.md, the
  content API line if one is needed
- Read, not edited: civ-content/src/invention.rs, good.rs, technique.rs, reach.rs, lib.rs:1989;
  civ-agents population/letters.rs, market.rs (MATERIAL_DEPTH 3, for_sale tools only), mills.rs:630

### Risks

- Machines for nothing: without step 4 each household that finds a wheel, loom or lathe wants the
  full set, and spends timber, iron and hours on it. wave-b-prep.md records the same fault for the
  kiln.
- The glass vessel may never be chosen over the pot. A pair in which none is made proves nothing.
- Nobody finds anything: B02 records that few finds come soon. Route depth from the founders to
  machine tools runs through bloomery and forging, which the report calls shut until B06 opens them.
- Depth: garment, cloth, yarn, bast, thatch already uses all three steps of MATERIAL_DEPTH. A new
  intermediate good in that chain stops the need being followed back to its raw good.
- Selling: for_sale covers tools only, so yarn, cloth, glass, paper and parts cannot be sold until
  B08. A workshop has no reason to run a loom before then.
- The new start hands out non-fixed machines to founders. Mark looms, presses and lathes `fixed`,
  and decide on wheels and sewing machines openly.
- Hunger: ale as food would turn grain into fewer calories.
- Time: B02 measured about half a percent of people's own work for each invention nobody knows. A
  dozen files is about six percent, in every world.
- Sand bodies change what new and older worlds notice in the ground, and a showing body can keep
  fields off it; use narrow, poorly exposed bodies.
- F01 changes the kiln recipes and their batch reckoning, so glass hours set against today's
  fire_bricks would be wrong.
- Shared files: reach.rs (B05), [knowledge] and technique files (B06), drive.rs (B17), population.rs
  and market.rs (B08).
- Several numbers would be invented: power per square metre, loom and sewing hours, glass and paper
  hours, clock, metal lathe. Label each one.

### Proofs

- Validator clean over both packs: no E3007 to E3012, using B02's stricter reach (5cbc3c9e or
  later); `reach` example report before and after.
- Cost table passes, and one deliberately dear machine fails it. For each second way, a test that it
  costs fewer own hours than the first at one household's yearly use.
- Scenes: each good made and used once; a household that knows none starts none; one that knows the
  wheel but has no use for yarn builds no wheel (fails before step 4).
- Digests: a longer content list changes the raw sections that hold lists by index, plus `meta` and
  `content`. Compare lives by content id with B02's scene what_nobody_knows_changes_no_life. For
  commits 3, 5, 6, 8, 9 and 10 lives must be equal where nobody knows the craft. Commit 2 may also
  change `deposits` and what people have noticed; state it. Steps 4 and 7 are kernel changes and may
  change lives with today's content: explain each section.
- Commit 1: every digest equal.
- Older saves: one from before sand gains its bodies once, not again on the next load; old_saves and
  roundtrip scenes pass.
- Processor time over 30 days with 500 people, before and after.
- Paired runs after B08: default start for harm; the new start for three years or more, counting
  each good made. None made is recorded as proving nothing.
- Numbers: no save and no wire. Content files alone need no content API number. If a field or
  validator rule is added, the next free is 252 (249 B17, 250 B05, 251 B06 are taken); the
  integrator assigns it at landing.

### Not checked

- Nothing was built, run or validated. No candidate file was written, so 'passes reach' is my
  reading of the rules, not a result.
- How a household weighs a glass vessel against a pot was not traced; that the vessel would lose is
  a judgement from its likely hours.
- Whether today's core counts firing bricks as work worth doing after B27. I chose make_pots as the
  glass trial because pots are a wanted store.
- firm.rs: which goods a workshop may take as a line was not read in full.
- B05 and B06 have no code I could read. What they build comes from docs/briefs/wave-b-prep.md and
  may change, as may who brings the machine rule.
- B17 was read at ac654459 with uncommitted edits in its worktree; F01, too, was read partly from
  uncommitted edits.
- The research files were searched and read around the cited lines, not whole. Numbers for loom
  power, clocks or lathes may exist where the search did not reach.
- The figures that deepen-later items need, and how large sand bodies should be, were not worked
  out.
- The cost in processor time is B02's measurement scaled, not measured for these files.

### Note for the builder

B07 adds the workshop crafts as files in content/later/invention. It is not content only; read this
  before writing.
Only `[[effect]]` verbs in civ-agents/src/effects.rs LIVE are allowed, and LIVE is empty until B05
  (`serve`) and B06 (`know`). B05 owns bast, yarn, cloth, garment and blanket: add ways to its ids,
  never your own copies.
Write now: the cost table test in civ-content/tests/later.rs; the presence check at
  web/e2e/founding.spec.ts:39; core sand with its digging and a keyed deposit placed last (extend
  the order test in content.rs); and glass with a vessel. For glass use `needs_known` sand, not
  `needs`, which gives E3009. Try it in make_pots. Follow F01's kiln hours, so that a beginner makes
  some in a day. Leave out salt, spirits and wire: nothing here uses them.
Validate against B02's later reach check (5cbc3c9e on claude/invention-files). It refuses an
  invention tried only at work nobody would do.
The trap: make.rs wants a machine for anyone who knows its craft, even if they want none of its
  product. cap_unpaid_wants does not weigh yearly use. Before any wheel, jenny, loom, sewing machine
  or lathe lands, there must be a rule that a machine is wanted only as far as a year of its product
  repays it. Agree it with B05 and B08 first.
A powered recipe names core:good/water_wheel as the drive's place and gives kwh_per_unit. Keep the
  crew at 1: more works only at a works. B17 counts food and market lines, not cloth for the home,
  so the loom also needs a change in drive.rs.
`codified` belongs to techniques, and a high value means slower reading. Do not use it for books.
  Records use no paper; say so in the file.
Never make ale a food. Clock, spectacles and ale need a want, or go to the deepen-later list.
Sources: wheel 07-07 :395; jenny :421; power weaving :424; sewing :425; wood lathe :412; glass 07-05
  :274-277; paper and press 07-09 :327-346. Label as authoring priors: clock, lens, metal lathe,
  wire, all power figures, and the hours for loom, sewing machine, glass and paper. Do not count the
  jenny's gain over hand spinning as a gain over the wheel.
Keep chains within three steps of material from the finished tool. Every technique needs a `domain`,
  a route, `tried_in`, and e50_h of at most 600,000.
Scenes go in civ-sim/tests and are registered in scenes.rs; civ-agents has no tests directory. In
  the start, non-fixed tools are handed to founders automatically; mark looms, presses and lathes
  `fixed`.
No save or wire number. Next free content API is 252, only if you add a field or rule. Put shared
  records in one last commit. Paired runs wait for B08.

### Note for the reviewer

Check first that no machine lands before the rule tying it to its product: look for a household that
  knows spinning, wants no yarn, and builds no wheel. Then check that each second way really costs
  fewer own hours at a year's use, sessions and tool wear included, and that the jenny is compared
  with the wheel, not the spindle. Refuse salt, spirits or wire without a use, ale as food,
  `codified` on a book, and crew above 1. Sand must be the last deposit rule with keyed_ids. Compare
  lives by content id, not raw digests. Every invented number must say authoring prior. A pair that
  made none proves nothing.

## L02. A clock that can stop between events, and says its pace

**Commits 1 and 2 are built (2026-12-24, L02a; plan §9, "A clock that can stop"). Steps 3 to 8 are written, not yet run (2026-12-25; [live-scale-slices.md](live-scale-slices.md), L02).** The scheduler's
  names are `advance_to_or_stop`, `advance_before_events_or_stop`, `cadences_left_now`, `events_begun_now` and
  `settle_cadences`; the endless-loop count starts again after its error, so the "no way out" below is met there.
  `pace.rs` covers Detailed speeds only. **Step 4 must also settle uneven minutes:** a slow
  minute earns the right to one minute only, so a world whose every second or tenth minute is slow falls behind for
  good though it could keep the pace (figures in plan §7, "slice L02's first part"). Try letting the right build up for
  a second or two of real time while paid minutes are unlived, and add a test with uneven minutes that must keep pace.

Ready to build once L01 lands on the batch branch. Commits 1 and 2 can start today. L01 is committed
  at 45f31895 on base 41fa1275, its plan entry is uncommitted and still holds an @@CHECKS@@
  placeholder. It edits the same function in civ-sim/src/lib.rs, the same parts of
  civ-host/src/engine.rs, and the snapshot_payload signature. No save number and no content API
  number is needed. Wire: the next free minor, 1.126 if B06 keeps 1.125.

### Refuted: do not build from these claims

- **Claim:** One rule and one predicate make the slice safe: replace `minute_of_day() == 0` with a
  single 'at rest at a midnight' at the five places in civ-sim/src/lib.rs and in World::at_rest, and
  treat every other stop as 'part way, finish the minute'. **In the code:** There are two kinds of
  part way, and one predicate breaks the first. (a) A stop between two cadences of one midnight,
  after Day and with Month still due. The scheduler clock already reads that midnight
  (civ-core/src/scheduler.rs, `self.now = at` in `advance`), and only Month and the events remain.
  To finish, deliver the due cadences and rest AT that midnight; no minute is lived. (b) A stop
  among the events of a minute. To finish, live to the next minute. If the predicate is merely 'not
  at rest' in case (a), advance_real takes its 'rest of the day' branch
  (civ-sim/src/lib.rs:2046-2048). advance_to_midnight then computes `now.div_euclid(day) + 1`
  (:2100-2104), so it lives the whole NEXT day. advance_real_in_chunks (:2085-2088) lives 30 minutes
  into the new day before its time has come. World::at_rest (engine.rs:218) is false at the first of
  the month, so the monthly autosave (engine.rs:1315-1318), pause_at_midnight (:1307) and the
  midnight publish (:2089) all miss that midnight and slip a day. This would happen often: the Day
  cadence is one indivisible step far over 40 ms in a large world, so the check fires straight after
  it at every month start. The slice needs a separate 'settle the instant' step that delivers
  cadences still due at `now` and stops before its events. In Accelerated mode that must run before
  anything else.
- **Claim:** Train runs move on only at whole minutes, or two runs waiting for one section may enter
  in another order (builder note, risk 3, review check 3, and the scene 'cut between two events of
  one minute'). **In the code:** Runs are already moved on in the middle of a minute. The Trains
  event calls `ctx.land.runs.advance(now)` itself (civ-agents/src/population/trains.rs:493-494, 'the
  clock may be stepping past it in one stride'). Outside tests, a run is set off only from that same
  event, after that call and for all owners in one event (trains.rs:507 to set_off at :622 to depart
  at :724; the other set_off call, :1222, is a test hook). Another advance at a mid-minute stop
  therefore finds the same waiting set in the same (since, id) order. The scene as described could
  not fail. Moving runs only at whole minutes in advance_minutes (civ-sim/src/lib.rs:2302-2306) is
  still a harmless choice. A reviewer who enforces check 3 literally would flag, or have removed,
  the line at trains.rs:494, and that would change arrivals and digests.
- **Claim:** Set clock, cancel and resolution do not need the minute finished; a pause is answered
  at once. **In the code:** SetClock while running ahead or skipping calls finish_run_ahead at once
  (engine.rs:997-1000). That calls end_skip, then set_paused, then autosave (engine.rs:1975-1998),
  and autosave calls finish_day (engine.rs:1231-1239), which lives to the next midnight with no stop
  check in Accelerated mode (:223-228). Today this is free, because a skip steps by whole days and
  is always at a midnight when a message is read (engine.rs:1920-1926). Once L02 lets a skip stop
  inside a day, pressing Pause during a skip lives the rest of the day while holding the engine. It
  also puts the speed and resolutions back in the middle of the day. SetClock during a run or skip
  needs the same deferred ending as Cancel; the scout gives that only to Cancel.
- **Claim:** pace.rs can apply one rule (owed seconds, 1.25, achieved speed, 'keeping pace') and
  hand paid time to the Sim; unlived seconds go back to carry_seconds. **In the code:** That fits
  only Detailed speeds. At paced Accelerated speeds the kernel throws paid time away: carry_seconds
  is capped at one day (lib.rs:2051-2052, 2091), zeroed when the day starts (:2095), and zeroed
  again on every chunk of the day (:2086-2088). The host lives one 30-minute chunk a tick unless the
  speed is Max (engine.rs:1301-1304), so a day takes 48 chunks, about 2.4 s at 50 ms a tick, however
  small the world. By my arithmetic from SPEED_1X = 96 (lib.rs:51), a day falls due every 15 s at
  60x and every 1.5 s at 600x. The true speed is then about 86 % and 39 % of the speed chosen on any
  machine. An honest pace word would say 'behind' in an empty world at 600x, and owed time would sit
  at its cap. At Max the speed is infinite (lib.rs:62), so owed time, 1.25 and achieved share have
  no meaning. The slice must either change how paced Accelerated days are chunked and credited, or
  say plainly that the pace table covers Detailed speeds only.

### Left out by the reader

- End of a run ahead or skip at the first of a month. tick_run_ahead decides it has arrived by `now
  >= until` (engine.rs:1961), and its loop condition is `now < until`. After a stop between Day and
  Month at `until`, both say 'arrived' though the month's work is undone. finish_run_ahead then
  autosaves; if 'finish the minute' means one more minute, the world ends at 00:01, not where it was
  asked to stop, and in Accelerated mode it lives a further whole day. Test a skip and a run ahead
  that end on 1 February and 1 January, with a stop after the day's step.
- The timed autosave inside tick_run_ahead has no at-rest test (engine.rs:1946-1947 and 1970-1972),
  unlike tick's (`due && at_rest`, :1317). Once a skip can stop inside a day, that autosave goes
  through finish_day and lives the rest of the day in one uninterruptible hold. It must wait for the
  midnight.
- No way out after the endless-loop error. Today a ZeroTimeLoop pauses the world
  (engine.rs:1291-1295), and it can still be saved by hand and on exit, since a Detailed world
  counts as at rest (:218) and persist::save refuses nothing. With the count carried over, finishing
  the minute fails again at once, and the new guard refuses every save. The world could never be
  saved again and exit would lose everything since the last autosave, against 'no data loss'. Decide
  what a failed minute may do, and test it.
- The Day step is one cadence, so the check cannot be asked inside it. The scout says the household
  midnight stays long, but not that the whole of on_day (raids, polities, bands) and
  live_household_days sit in that one step for a Detailed world too. The 250 ms pause proof holds
  only away from midnight; the acceptance text should say so beside the figure.
- A minute stopped part way has `advance.minutes` 0, and `changed` is set only when minutes > 0
  (engine.rs:1312). `dirty` is set only at the end of advance_minutes, and not on an error return
  (lib.rs:2300-2307). If a stop returns early without both, the viewer gets no new snapshot through
  a slow waking minute, so the slice looks built while the picture still freezes; and exit or
  switching worlds may skip the save, because preserve_current asks is_dirty (engine.rs:1224-1228).
- A paused world must still finish its minute, but advance_real and advance_real_in_chunks return at
  once while paused (lib.rs:2042, 2079-2084), and set_paused(true) and a change of mode clear
  carry_seconds (lib.rs:2005-2010, 2022-2025). Tick needs its own path that lives a begun minute
  without paid time. The scout states the wish but not that both present calls block it.
- What 'a snapshot made after they came' does in three states is left open: a paused world where
  nothing has changed (must set urgent), no world yet or a world being created (neither Detailed nor
  Accelerated), and an Accelerated world mid-day. Step 6 says the newcomer waits for a new snapshot;
  the proof says they see the last midnight. Choose the last midnight's kept snapshot, sent at once,
  for Accelerated.
- While nobody watches, the epoch can move on without a publish (install and contain_panic bump it),
  yet a connection starts its sequencer, roster and history frames from the kept snapshot's epoch
  and sim_time (server.rs:332-334 and the frames after Welcome). Read them from something current,
  or publish once on every epoch change even when unwatched.
- estimateMinute never runs more than one real second's worth ahead (web/src/people.ts:34-39).
  Moving at the achieved speed smooths people only if snapshots keep coming through a slow minute,
  so it depends on the `changed` point above.
- Not checked: nothing was built or run; the CPU figures are the briefs' and L01's own; I did not
  read all of population.rs for state kept for the present minute, nor the Unreal plugin or the e2e
  tests. The 86 % and 39 % are arithmetic from the constants and the tick loop, not measured.

### Stale in the spec

- **Spec:** L02 waits for B04's wire change. **Code:** B04 has landed: WIRE_SCHEMA_MINOR is 124
  (civ-schema/src/lib.rs:58), asserted at :130. 1.125 is held for B06, so L02 takes 1.126 or the
  next free number at landing.
- **Spec:** The bench is civ-sim/examples/bench_live.rs. **Code:** L01 built it at
  kernel/crates/civ-host/examples/bench_live.rs, because it makes the host's own snapshots. Its
  paced_day copies Engine::tick by hand (50 ms ticks, 250 ms steps, advance_real_in_chunks), so L02
  must change it too or it measures a loop the host no longer runs.
- **Spec:** The host works 40 ms a tick, then answers every waiting message (as if only the work
  must be bounded). **Code:** Engine::run (engine.rs:424-443) takes one message a loop. When a tick
  overruns its 50 ms, the wait is zero, so it handles one message and then runs a whole tick again:
  ten waiting requests wait ten ticks. The messages must be drained as well. 40 ms is already 0.8 of
  the tick (RUN_AHEAD_SHARE), but it is used only for Max and for running ahead.
- **Spec:** Month and year work become steps of a kept list. **Code:** The scheduler already keeps
  such a list: each cadence holds its own next due time, updated as each is delivered (scheduler.rs,
  advance). A stop between Day, Month and Year resumes correctly without new state. Finer steps
  inside the month (hold, two surveys, note_trails) or the year (record_wealth, review_tastes) need
  a list only if the bench shows a long one. I found no figure for either.
- **Spec:** Saves and changes to the world wait for the list's end. **Code:** This is more than
  tidiness. Cadences are not saved: Sim::assemble subscribes them again at the first boundary
  strictly after now (lib.rs:1310-1312; scheduler.rs subscribe). A save made between the Day and
  Month steps of one midnight would lose that month's work for good on loading.
- **Spec:** Only the endless-loop count must carry over between calls. **Code:** Several rules also
  assume the clock rests only before a minute's events. `minute_of_day() == 0` stands for 'at rest
  at a midnight' at lib.rs:1504, 2027, 2046, 2077 and 2085 and engine.rs:219. After a stop inside
  minute 0 they would change mode or resolution at once, or treat a begun day as not begun.
- **Spec:** (Nothing about trains.) **Code:** advance_minutes ends by moving train runs to the
  target minute (lib.rs:2304-2306), and Runs::advance (civ-land/src/trains.rs:373) lets waiting runs
  into a free section by longest wait, then lowest id. Calling it in the middle of a minute could
  admit a run before another that starts later in the same minute. It must be called only when a
  whole minute is reached.
- **Spec:** Files: scheduler.rs, civ-sim/src/lib.rs, engine.rs, server.rs, tce_wire.fbs, people.ts,
  ui.ts. **Code:** Also needed: civ-host/src/protocol.rs (SnapshotParts), civ-ffi/src/kernel.rs,
  civ-sim/src/persist.rs (a guard), bench_live.rs, web/src/net/messages.ts, the generated Rust,
  TypeScript and C++ code, and civ-schema/src/lib.rs. web/src/people.ts is right: estimateMinute
  uses the chosen speed.
- **Spec:** A connection tells the engine it has come or gone; nothing is published while nobody is
  connected (server.rs only). **Code:** The web server is not the only viewer. The C interface that
  native hosts use reads the same watch channel (civ-ffi/src/kernel.rs:324, Link::open) and never
  passes through server.rs. If only the server counted viewers, that host would stop getting
  snapshots. The engine's own unit tests also call publish_if_due with no connection.
- **Spec:** A newcomer's first snapshot is made after they come. **Code:** server.rs:332-333 takes
  the kept snapshot before the hello is even checked, and sends it after Welcome. Also, an
  Accelerated world may publish only at a midnight (ADR-0011 section 2; publish_if_due), so there a
  newcomer cannot be given the present minute partway through a day.
- **Spec:** Achieved speed, seconds owed and a word are added to the clock. **Code:** wire Clock is
  filled by civ_sim::frames::clock from the Sim alone (frames.rs:154), and the kernel knows no wall
  time. Snapshot is where facts of the host already go (task, last error, last autosave). A small
  Pace table on Snapshot, next free id 27, keeps that line.
- **Spec:** The host credits at most 250 ms a tick and never catches up. **Code:** Still true:
  MAX_STEP, engine.rs:37, and `real.min(MAX_STEP)` in tick. After a 15 s hold, about 14.75 s are
  dropped and nobody is told.
- **Spec:** Longest step at 20,000 people by household: 9 to 16 CPU s at midnight; a publish 24 to
  37 ms. **Code:** L01's newer single runs on a loaded machine: 15.3 CPU s at midnight, of it
  household days 13.5 and raids weighed 1.5; a publish 9.0 ms at the median and 21.0 at most with
  one place Detailed, 4.6 and 14.6 with all by household. The full measurements have not been run.
- **Spec:** live-scale.md cites advance_minutes at lines 2195-2207 for the holds, queued events and
  mode change. **Code:** They are now at about lib.rs:2229-2252, and L01 moves them again.
- **Spec:** Running ahead is not mentioned. **Code:** tick_run_ahead lives 60 minutes a step when
  running ahead and a whole day a step when skipping (engine.rs:1917-1927), so Cancel waits for a
  day of the world. It needs the same stop check, and the skip's own stop test must still be asked
  only at a midnight.

### Steps

- 1. Scheduler: an advance with a stop check. It always does at least one piece of work, then asks.
  It returns whether it stopped. The endless-loop count carries over. Unit tests: a stop after every
  single event and cadence equals one uncut advance, over an hour with several cadences at one
  instant; the endless-loop error still fires at the same count when every call stops after one
  event. The present advance functions call it with a check that never stops.
- 2. pace.rs, with virtual-time tests: owed time never over 30 s, what is over is dropped and
  counted; never more than 1.25 times the chosen speed paid in; no new time paid in while a minute
  already paid for is unlived; achieved speed within 5 % for a made-up world that can live only a
  fifth, a half or nine tenths of the pace; a pause or a new speed clears what is owed.
- 3. Sim (after L01): the stopping advance, part_way, finish_minute, minutes really lived, the one
  'at rest at a midnight' predicate, trains only at whole minutes, the guard in persist::save.
  Tests: random cuts in every mode, a month's end and a year's end inside. No host change yet.
- 4. Engine: 40 ms of work, then every message that was waiting; pace.rs in charge of time; a
  stopped minute goes on in the next tick. A pause is answered at once, and ticks then live only the
  rest of that minute, so the clock settles at most one minute on. Before a save, the month's
  autosave, a new or loaded world, exit, and every command that changes the world: finish the minute
  first. Set clock, cancel and resolution do not need it. Keep a flag that a month has ended until
  its autosave is made, because `advance.months` is local to one tick and the tick may stop part
  way.
- 5. Running ahead and skipping with the same check. A cancelled skip goes on in ticks to its
  midnight, then ends; the marked-entry test is asked only at a midnight at rest. bench_live moves
  to the new path; record before and after for `places --scale 0.1` and one Detailed place of
  10,000.
- 6. Viewers: one guard on Channels, held by each web connection and by the C interface's Link. With
  nobody watching, a Detailed world publishes nothing; an Accelerated one still publishes at its
  midnights. A newcomer gets Welcome at once, then a snapshot made after they came; the connection
  keeps answering while it waits.
- 7. Wire and web: the Pace table (achieved speed, seconds owed, a word: keeping pace, catching up,
  behind), generated code, decoding, the words beside the clock and in the run button's title.
  estimateMinute moves people at the achieved speed when it is known. An older host shows nothing
  new.
- 8. Records and briefs, with the figures and what is left for later: finer steps inside the month
  and year if measured long, holding world commands in a queue instead of finishing the minute,
  landmark searches (L05a), household midnight and towns' reviews (L05b, L06), saves (L07).

### Touchpoints

- kernel/crates/civ-core/src/scheduler.rs: `advance` (stop check after each cadence and each event;
  follow-ups queued after each cadence, which draws the tie-break stream in the same order); a count
  of events lived at the present instant kept on the Scheduler, reset when the instant changes, not
  saved; a query saying whether the present instant is part lived (events of `now` delivered, or a
  cadence still due at `now`).
- kernel/crates/civ-sim/src/lib.rs: Advance (:296, add `stopped`; `minutes` = minutes really lived);
  advance_minutes (:2113) becomes the never-stopping case of one that takes a stop check; new
  Sim::part_way and Sim::finish_minute; a paced advance that takes a stop check and accepts zero new
  seconds (advance_real returns early at 0, :2042); seconds paid for minutes not yet lived go back
  to carry_seconds; `minute_of_day() == 0` replaced by one predicate 'at rest at a midnight' at
  :1504, 2027, 2046, 2077 and 2085; runs.advance (:2304) only at a whole minute.
- kernel/crates/civ-sim/src/persist.rs: `save` (:782) refuses a world that is part way, except the
  Crash kind.
- kernel/crates/civ-host/src/pace.rs (new): owed seconds, cap 30, repayment at most 1.25, achieved
  speed over a window, and the word.
- kernel/crates/civ-host/src/engine.rs: run (:424, drain the waiting messages; do not idle when paid
  time is left unlived); World::at_rest and finish_day (:218-229); tick (:1270); tick_run_ahead
  (:1896); set_clock (:997); autosave and save_manual (finish the minute first); publish_if_due
  (:2086); publish (:2098, pace); Msg gains came and gone; Channels gains a guard that sends both.
- kernel/crates/civ-host/src/server.rs: connection (:320 onwards) and the Leave guard (:140).
- kernel/crates/civ-ffi/src/kernel.rs: Link (:310-345) holds the same guard. Its synchronous first
  snapshot at open may stay: the engine has just started and has no world.
- kernel/crates/civ-host/src/protocol.rs: SnapshotParts, snapshot_payload.
- kernel/crates/civ-host/examples/bench_live.rs: paced_day lives by pace.rs and the stop check.
- kernel/crates/civ-schema/schema/tce_wire.fbs (Snapshot id 27, table Pace), src/lib.rs:58 and :130,
  and generated Rust, TypeScript and C++ by tools/gen-schema.sh with flatc 25.12.19.
- web/src/net/messages.ts (snapshot decoding near :3531), web/src/people.ts:34 estimateMinute,
  web/src/ui.ts:4443-4467 (clock line and run title); tests in web/tests/people.test.ts and
  messages.test.ts, and an e2e.
- Tests: civ-sim/tests/modes.rs (its Gate A cuts), resolution.rs (:367, cuts of household days),
  going_on_alike.rs, rail.rs; civ-host/tests/ws.rs; engine.rs unit tests (Harness must register a
  viewer).
- Records: PROJECT_PLAN.md sections 7 and 9, both live-scale briefs, one line amending ADR-0011
  section 2 ('Detailed mode may stop at any minute' becomes 'between any two events; it saves and
  changes only at a whole minute'). No new ADR.

### Risks

- A save made between two steps of one midnight silently loses the month's or year's work on
  loading. Hold it with the guard in persist::save and a test that stops exactly there on the first
  of a month and of a year.
- Two ideas of 'at midnight'. Any place still testing only minute_of_day() after a stop inside
  minute 0 changes mode or resolution among the day's events. Use one predicate and grep for the
  rest.
- Trains let into a section in another order if moved on in the middle of a minute. Scene with two
  runs waiting for one section, cut between two events of one minute.
- The monthly autosave can be missed when the tick that lives the month step ends part way.
- The C interface goes silent if it is not counted as a viewer. Its own tests (civ-ffi/tests) should
  live a day and see the snapshot number rise.
- A newcomer during a household midnight or a save now waits for a true snapshot, where today they
  see an old one at once: up to 15 CPU s at 20,000 people (L01's figure). Say 'connected, waiting
  for the world' on the page.
- Existing engine tests loop a fixed number of ticks (at_max_a_paced_speed... allows 100). With 40
  ms ticks a chunk may take several. Raise the count, keep every assertion.
- Under overload the present loop never idles. If the new one waits out each 50 ms tick after 40 ms
  of work, a slow world becomes a fifth slower. Go on at once after the messages while paid time is
  unlived.
- What stays long: a household midnight (15.3 CPU s at 20,000), raids weighed (2.8 s in the year 3
  world), one landmark search (14 to 21 s of wall time at a load of 12), a save (1.7 to 2.7 s at
  10,000 to 20,000), one large page request. At 50,000 the midnight may pass 30 s, and then time is
  dropped and the page must say 'behind'.
- The check reads the clock after every event. Expected small, not measured. If it shows, ask every
  few events.
- Merges: L01 first. L06 later moves household days to the end of the midnight and leans on this
  stop, so keep the change in advance_minutes small. B06 also takes a wire number.

### Proofs

- Digests: none may change. Every section of a save equal, but for meta's ids and times, for thirty
  days cut after random events against thirty uncut: Detailed, Accelerated with and without its
  approximations, all by household, mixed, with a month's end and a year's end inside. Also one run
  that stops after every single event for two days.
- The same with a save and load at a whole minute after stops.
- A save asked for while part way: persist::save refuses it; the host's save finishes the minute and
  loads. A stop between the day's and the month's step on 1 February and on 1 January, then a save
  through the host, then a load, lives on equal.
- Endless-loop error unchanged at the same count under one event a call.
- Pause while 10,000 people wake: answered within 250 ms. Read it from bench_live (10,000 in one
  Detailed place at 1x, load stated) and from a host test with a message queued during a waking
  minute. Holds outside midnight, saves and single long events at most about 40 ms plus one event
  plus one publish.
- Owed time: a made-up 20 s hold at 1x is repaid at 1.25 or less and never shows over 30 s; a 60 s
  hold drops 30 s and says 'behind'.
- A made-up slow world shows its true speed within 5 %.
- A page opened after an hour unwatched shows the present minute, and no snapshot was made in
  between (count them). In an Accelerated world it shows the last midnight. The C interface still
  receives snapshots with no web viewer.
- Cancel during a skip on a large day is acknowledged within a tick and ends at that day's midnight,
  saved.
- Cargo suite with the simcheck profile, clippy, gen-schema --check, web build, unit and e2e tests
  (speeds, skip, viewers, resolution). bench-compare with BENCH_LIVE=1 against L01's head: living
  CPU within its spread.
- Numbers: save none (the next free would be 238), content API none, wire 1.126 or the next free at
  landing. Snapshot bytes change only by the new table.

### Not checked

- Nothing was built, run, tested or measured. All times are from the briefs and from L01's
  uncommitted plan entry (single runs on a loaded machine).
- How long the month's and year's steps take in a large world. I found no figure.
- Whether Population holds any value kept for the present minute that a part-way read could disturb.
  I read advance_minutes, reconcile_now, refresh_settled and the train code, not every function of
  population.rs.
- The order in which two train runs would enter a section after a mid-minute move is inferred from
  reading Runs::advance. No scene shows it.
- The Unreal plugin's own use of snapshots, beyond the C interface in civ-ffi.
- Every e2e test for reliance on an immediate first snapshot. I read speeds.spec.ts and part of
  civ-host/tests/ws.rs.
- The cost of reading the clock after each event.
- B06's own wire changes. I relied on the number given (1.125) and on wave-b-prep.md, which has no
  entry for L02.
- The other builders' worktrees may have moved since I read them. b17, b02 and f01 had no committed
  or uncommitted change in civ-core, civ-host or civ-sim/src/lib.rs at that time.

### Note for the builder

Build L02: a clock that can stop between events and says its pace. Start from the batch branch after
  L01 is merged; commits 1 and 2 need nothing.
What blocks the viewer today: Engine::tick calls Sim::advance_real_in_chunks, which lives whole
  minutes and returns only when done. In a waking minute that is 2.0 to 3.9 CPU s at 20,000 Detailed
  people, though the longest event is 45 ms. A household midnight took 15.3 CPU s at 20,000 in L01's
  run, and a save 1.7 to 2.7 s; this slice does not cure those two. Engine::run also takes only one
  message between ticks, and drops real time over 250 ms.
One rule makes the slice safe: **the world rests only where it rests today**, after a minute's
  boundary work and before its events. A stop anywhere else is 'part way'. While part way, the host
  may answer questions, take a pause and publish (in Detailed mode). It may not save or change the
  world. For those, finish the minute first.
Why this matters:
- Cadences are subscribed afresh on loading, strictly after now. A save between a midnight's day
  step and month step loses the month's work for good.
- `minute_of_day() == 0` stands for 'at rest at midnight' in five places in civ-sim/src/lib.rs and
  in World::at_rest. Replace them with one predicate.
- Train runs move on only at whole minutes, or two runs waiting for one section may enter in another
  order.
- `advance.months` is local to a tick. Keep a flag until the monthly autosave is made.
Time: the kernel reads no clock. It takes a stop check from the host and does at least one piece of
  work before asking. The host owns what is owed, in a new pace.rs: at most 30 s, repaid at 1.25 or
  less. Pay in no new time while a paid minute is unlived. While paid time is unlived, go on
  straight after the messages; do not wait out the tick.
A pause is answered at once. Later ticks finish that minute only.
Viewers: count them by a guard on Channels, held by each web connection and by the C interface
  (civ-ffi/src/kernel.rs, Link), which does not pass through server.rs. An unwatched Detailed world
  publishes nothing. An Accelerated world still publishes at midnights, since no true snapshot can
  be made during its day.
Pace goes in a small table on wire Snapshot, not in Clock, because Clock is filled from the Sim
  alone. Take the next free wire minor at landing: 1.126 if B06 holds 1.125. No save number and no
  content API number.
No digest may change. If one does, stop and find why; do not record a new one.
Move bench_live's paced_day onto pace.rs and the stop check, or it measures the old loop. Do not
  weaken engine tests; those that loop 100 ticks may need more ticks.
Leave for later: finer month and year steps, a queue for commands, landmark searches.

### Note for the reviewer

Check four things first. (1) No save and no world command can run while the clock is part way
  through a minute; try the first of a month, between the day's and the month's step. (2) No code
  still tests `minute_of_day() == 0` alone for 'at rest'. (3) Train runs move only at whole minutes.
  (4) The C interface in civ-ffi is counted as a viewer. Then: digests equal under random cuts in
  every mode with a month's and a year's end inside; the monthly autosave still happens; a cancelled
  skip ends at a midnight; a slow world is no slower than before; bench_live runs the host's own
  pacing. No save or content API number should appear in the diff.
