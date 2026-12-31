# The trip to a mill, B10, L05b and L03, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (df0dd45a): a reader for each piece
and a sceptic for each reader. Nothing was built or run. It goes on from wave-b-prep.md and wave-c-
prep.md; where they differ, this page is the later reading, and in each piece the sceptic's verdict
stands over the reader's. Hours, sizes and seconds marked as arithmetic come from content files and
small bench worlds.

## Grain to a neighbour's mill in household days (B29)

### State

Designed; not startable in code until B17 lands. The household day can already live the trip:
  `enact` (population/resolution.rs) walks, works and calls `end_step`, and that calls `mill_grind`
  (population.rs:8938). Only two things are missing. Mill must leave NOT_TAKEN, and a trip needs a
  check that the mill can still grind for this household. On batch-1224d each session draws the
  wheel's full rating (`mill_grind`, mills.rs:430-433), so landing before B17 would use the same
  water many times over in one midnight. B17's daily tally fixes that. B17's committed head 25bd789f
  still has the placeholders SCENES_RUN, NOT_YET and RESULTS9 in PROJECT_PLAN.md, so it is not
  final.

### The choice

How should a settlement lived by households use a neighbour's mill?
A. Live the trip as an ordinary block through the Detailed day's own facts, scoring and effect, with
  the wheel's day shared first come first served in the household day's order.
B. Leave it out, so a mill there serves its owner only.
C. Pool the settlement's milling at midnight by an average rate.
D. Wait for B12's carriers in wave D.
I recommend A. It adds no new model, coefficient or saved field. C would be a second model of one
  thing, which ADR-0032 forbids ('a coefficient fitted and frozen in place of the live scoring'). D
  is the wrong home: a mill trip never leaves the settlement (`nearest_mill` requires
  owner.settlement == x.settlement), and B12 comes after the first-machine reading. With B, B29
  would have to ask which resolution a settlement is in, so what the observer looks at would decide
  whether mills get built.
Second choice: should B29 hold both? Yes: one branch, the trip first and pushable alone, then the
  mill's worth. The trip waits only for B17; the worth waits for B17 and B06, as its spec says.

### The sceptic's verdict, which stands

Take A, with changes. Living the trip as an ordinary block is right: it is what ADR-0032 already
  says, needs no new model, and B29's own proof runs in household days. B would leave that proof
  empty, C is a second model, and D is the wrong home.
I would choose otherwise on four points.
1. Put Mill in SHARED but not in ONCE, so a fraction is lived as a shorter session instead of being
  rounded away. `mill_open_to` then has real work: stopping repeats when the flour is full or the
  wheel is spent.
2. Replace the weak-wheel proof. Later households are kept away by the weighing, not by the check.
  Test the check with one member's morning and afternoon.
3. Before the mill's worth, take one short reading in both modes: trips, kilograms, toll, and hours
  sat against hours of hand grinding saved. If nobody goes in Detailed days either, mend the scoring
  or the wheel's figures for both modes first.
4. Weigh a mill by the wheel's real pace, with B17's cost rule, for owner and neighbours alike. Take
  the owner's flour from its people and diet, not `flows`, and do not count every calorie as flour.
Yes, B29 should hold both, trip first, on one branch and pushable alone. The trip waits for B17; the
  worth waits for B17, B06 and the reading in point 3. B29 is then nearer size M than S. Its main
  risk is not the trip: a mill at the least allowed fall is slower than the rotary quern its
  builders already know.

### Refuted: do not build from these claims

- **Claim:** A trip needs the new check `mill_open_to`. Proof 2 and review note 2 say the weak-wheel
  scene must fail when the check is removed, because later households would walk to a spent mill.
  **In the code:** False as designed; a reviewer following that note would reject correct code.
  Members are weighed and lived one at a time. All three weighings
  (kernel/crates/civ-agents/src/population/resolution.rs:756-762) come just before that same
  member's blocks are lived (:815 on), and the next member or household is weighed only after that
  (ADR-0032 amendment of 2026-12-04, 'The order'). So a later household is weighed with the wheel's
  tally already drawn. On claude/any-drive, `nearest_mill` asks `shaft` and skips a mill that gives
  nothing (mills.rs:312-318), so the household has no mill option at all, with or without the check.
  The same holds for proof 3: a later member whose family already has its flour is offered no trip
  (`units < 1.0` in `mill_facts`). The check catches only one case: the same member's own earlier
  blocks that day (a morning trip or hand grinding) filled the flour or spent the wheel before the
  afternoon trip. The scene must be one member, a full morning trip, and an afternoon trip already
  planned.
- **Claim:** Put Mill in ONCE: at most one trip a member in each lit part. The choice is then the
  same as the Detailed day's. **In the code:** The cap is described correctly (`once`,
  resolution.rs:237; a cap of 1 in each `shares` call, :351). The effect is not the same choice. An
  option in ONCE is never shortened to its fraction (`shortened` returns None at once, :292-294),
  and fractions are rounded by largest remainder with no random draw (`whole_counts`, :317). The
  file's own unit test shows wants of 2.45, 0.35 and 0.2 lived as 3, 0 and 0. So a trip wanted 0.3
  times each morning can be lived never, where Detailed days take it every few days. Without ONCE,
  the 2026-12-16 amendment lives the fraction as a shorter session, down to the activity's 30
  minutes (content/core/activity/carry_grain_to_mill.toml:15). A trip is not a claim on somebody's
  goods, which is what the ONCE comment gives as its reason.
- **Claim:** Each new trip is 'in place of hand grinding', and expected cost and effect follow from
  that. **In the code:** Not at the wheels the scout itself expects. At 0.17 kW a kilogram takes
  0.06/0.17 = 0.35 h of the customer's sitting (content/core/recipe/grind_grain_water.toml,
  kwh_per_unit 0.06). A rotary quern takes 0.25 h (grind_grain_rotary.toml) and a saddle quern 0.5 h
  (grind_grain.toml). `mill_facts` credits the saving with 0.02 h of work a kilogram and only
  spreads it over the longer session, and `session_at_site` charges effort and walking but not the
  hours lost (decide.rs:968-988). In a household day the whole session comes out of the member's
  shared hours. So a rotary-quern family loses working time by the trip. The scout lists this as a
  side risk, but it decides who gains.
- **Claim:** All milling is drawn at midnight, so neighbours are served before the owner's evening
  light or lift draws on the same day. **In the code:** Right for evening light, wrong for lifts and
  pit pumps. On claude/any-drive, `drives_day` runs inside `on_day` (population.rs:11359) and ends
  by giving lifts their day's work (`lifts_day`, drive.rs:726; lifts.rs:84-112). `wheels_day` for
  pits follows at population.rs:11365. Both are before `live_household_days`
  (civ-sim/src/lib.rs:2201 and 2232). So lifts and pits take the wheel first, then households in
  order.
- **Claim:** Step 4: count neighbours' yearly flour by `needs_a_year`, the toll valued at the
  owner's own cost of flour, using the reviewer's cost figures. **In the code:** It overstates in
  three ways. (1) `needs_a_year` takes all of a household's calories as flour (drive.rs:953-963 on
  claude/any-drive: members x daily_kcal / kcal_per_kg x a year), about 1,010 kg for 4.4 people,
  whatever else they eat. (2) The reviewer's figure is `r.unit_h`, 0.02 h, with no wait for the
  wheel (mills.rs:171 on that branch), so nearly every neighbour seems to gain. (3) The owner's
  present cost includes hand grinding, which its own wheel already removes, so toll flour is worth
  little more than its grain. That builds mills for tolls nobody pays, the false promise B29 warns
  of (docs/briefs/breadth-first-slices.md:345).
- **Claim:** population/drive.rs (B17) is read only for this work. **In the code:** Step 4 calls
  `needs_a_year` from mills.rs, but it is a private method in the sibling file drive.rs (`fn
  needs_a_year`, drive.rs:953 on claude/any-drive). It will not compile without changing drive.rs,
  or writing a better figure in mills.rs, which I would prefer.

### Left out by the reader

- THE OWNER MAY NOT USE ITS OWN MILL. B17's one cost rule counts the wait for power (`way_h`,
  value.rs:355-362 on claude/any-drive), and a household leaves a recipe that another it can work
  beats (`beaten`, population/ways.rs:207). At 0.17 kW the wheel costs about 0.35 h a kilogram and a
  rotary quern 0.25 h, so the wheel is the worse way for an owner who still has the quern, whose
  craft the wheel requires. But `review_mill` builds on 0.02 h a kilogram. By my arithmetic the
  wheel beats a rotary quern only above about 0.24 kW, or 0.7 m of fall in the least-sloping race.
  B29 must weigh a mill by the same rule its people will use, or mills are built and stand idle.
- THE TRIP MAY SELDOM WIN. Hand grinding is scored as ready food: up to 10 points times how short
  the family is, plus useful work (decide.rs, Behavior::Make, about :2895). The mill trip gets only
  2 points for each hour spared, less walking and effort (`session_at_site`, :968-988). By my
  arithmetic a full trip at 0.17 kW is worth about 3 points, so a family short of flour will mostly
  grind by hand. With ONCE rounding, trips may be nought and the slice would look built. A scene
  showing one trip proves only that its numbers were chosen well. The first reading must be how
  often customers go, in Detailed days as well; I found no record of it, but did not search the plan
  in full.
- The review still reads the owner's own flour from `flows`. After any load the counter is below the
  saved MillSeen, so `kg_year` is 0 and the review stops, having overwritten the count
  (mills.rs:139-161 on claude/any-drive). Each load costs a household its next yearly review. B17
  noted this and left it. The scout forbids neighbours' flows only, so its save-and-go-on proof
  would pass over 30 days and fail over a review.
- A fault in B17 that a binding wheel exposes: `shaft` tops up from the owner's other drives once
  water falls short (drive.rs:358-381 on claude/any-drive), and `session_at` asks for 1.2 kWh for a
  20 kg load. An owner with a wheel and an engine would burn fuel for neighbours at a sixteenth
  toll, though `open_mills` shuts out owners with a ready wheel (:852) and decision 9 says nobody
  burns fuel for others at a loss. Tell the B17 builder now.
- B29 must weigh neighbours by the wheel's real pace and by how they grind now: at a weak wheel only
  saddle-quern families gain.
- Household resolution is off in every world until the observer turns it on or a skip runs
  (civ-sim/src/lib.rs, `set_resolution_by_focus`). So the trip changes skips, arc runs and unwatched
  places, not default Detailed play. The entry should say so.
- `nearest_mill` runs before the cheap questions of grain held and flour wanted, and each `shaft`
  call walks every installation. Asking the household's stores first is a simple cut, worth more
  than step 1's reordering once there are many mills.
- NOT CHECKED: nothing was built or run. I did not check how often trips win, the milliseconds, how
  many sites exceed 0.7 m of fall, Gate C's founders' crafts, whether every other user of a wheel is
  tallied, or B06's effect on the trouble of grinding.

### Stale in the spec

- The task and wave-c-prep say ADR-0032 section 2 leaves Mill out. It does not. Section 2 names
  Visit, Fetch beyond the settlement, Carry, Band and four fire behaviours, and says every other
  behaviour IS a block unless a section 9 entry says why not. I found the reason for Mill only in a
  build record ('a journey, as a fetch', PROJECT_PLAN.md:6034-6035). The section 9 mill entry
  (:18972) does not give it. So the change is mostly a return to the ADR as written.
- NOT_TAKEN is at resolution.rs:149, with Mill at :158. B12's spec cites :142-153.
- 'A mill there serves its owner only' is true, but there is a second fault. `review_mill` takes off
  what grinding at a neighbour's mill would save (about mills.rs:172-203) whatever the resolution.
  In household days a family near a mill therefore refuses its own for a service it cannot use.
- B29 step 1 counts neighbours 'by what they really ground last season'. Nothing saved holds that:
  `flows` restart at nought on load (civ-sim/src/persist/agents.rs:7000-7001). MillSeen is saved,
  but only for households that know the wheel. B17 decided to read need from people and market,
  never from flows (`needs_a_year`, its drive.rs).
- B29's NOT HERE paragraph (breadth-first-slices.md:345) goes once the trip lands.
- B12 lists 'grain to a mill and back' as cargo between settlements (:498). No mill serves another
  settlement, so strike it, or call it new work.
- 'Queue': there is none in either mode. B17's decision 2 lets two sessions in the same hour each
  run at full rating so long as the day holds both.
- 'The wheel's hours': B17 allows 24 h a day (DRIVE_HOURS), while `mill_site` reckons 8 h
  (MILL_HOURS_A_DAY). B29 will meet this mismatch.
- ADR section 2 says a block's travel takes the travel field's time. The code shares hours by a
  straight line off trail (`option_minutes`), and the walk itself then follows the real route.
- B17's line references in its spec are to the old code. On batch-1224d the mill references still
  hold: `installation_kw` at :287, :359 and :430, `powered_ways` at :630. All will move when B17
  lands.
- The 515 kg and 247 kg a year in B29 agree with my own rough arithmetic for a short race, before
  skill.

### Steps (as the reader had them)

- 0. Branch claude/what-a-mill-is-worth from the tree once B17 is in. Re-check every line number.
- 1. Commit, no change of behaviour. In `nearest_mill`, work out the walk first and ask `shaft` only
  for a mill nearer than the best so far; the same mill is chosen. Add `mill_open_to(ctx, household,
  field_key, mill)`, true when `mill_facts` still names that mill. Digests equal.
- 2. Commit, the rule. Move Behavior::Mill from NOT_TAKEN (10 to 9) to SHARED (36 to 37) and add it
  to ONCE (16 to 17). ONCE holds for each weighing, so it means at most one trip a member in the
  morning and one in the afternoon; none in the dark. Before a mill repetition is enacted, ask
  `mill_open_to` with the household's own walking field. If the answer is no, its minutes go to
  `spare`, as a finished field's do, without calling `next_field`, which would weigh the member
  again for nothing. Correct the NOT_TAKEN comment. Add the ADR amendment, the scenes and the plan
  entry in the same commit.
- 3. Commit, reading only. Bench before and after, digests of worlds without a mill, and one paired
  reading of a village with a mill: kilograms ground, toll, trips, walking and hand-grinding hours,
  Detailed against household days. Record it; do not make it a gate.
- 4. After B06: the mill's worth. For each household of the settlement within the activity's walk
  (45 minutes), with no working mill of its own or nearer, and which holds grain or keeps a field,
  count the flour its people need a year (`needs_a_year`). Add TOLL_SHARE of what the wheel can
  grind beyond the owner's own flour, valued at the owner's own cost of flour. Count only neighbours
  who would gain after the toll and the walk, using the reviewer's cost figures.
- 5. Commit: review each output apart, so a hammer or loom is never weighed by flour.
- 6. Commit: say on the page why a site was refused.
- 7. The arc command at pace 1 and 10 on several seeds, as B29's proof asks.
- DEEPEN LATER: turning the household order from day to day when a wheel is short; the owner's own
  needs first; daylight hours only for customers; leaving grain and fetching flour another day;
  milling between settlements; the owner's 100 h of upkeep really worked.

### Touchpoints

- kernel/crates/civ-agents/src/population/resolution.rs: SHARED (:105), NOT_TAKEN (:149) and its
  comment, ONCE (:165), the repetition loop in `live_household_days` where `task_done` is asked, and
  the unit tests at the foot, which already require each behaviour to be in exactly one list.
  `kept_among` is already right (None).
- kernel/crates/civ-agents/src/population/mills.rs: `nearest_mill`, `mill_facts` and a new
  `mill_open_to`; steps 4 and 5 touch `review_mill` and `mill_site`. All after B17.
- kernel/crates/civ-agents/src/population.rs: no edit expected. `mill_grind` is already called at
  :8938, `walking_field_of` is at :3222, and `mills_day` runs at :11348.
- kernel/crates/civ-agents/src/population/drive.rs (B17): read only. `room` and `count` keep the
  wheel's day; `drives_day` clears it in `on_day`, before `live_household_days`
  (civ-sim/src/lib.rs:2201, :2232).
- kernel/crates/civ-sim/tests/mills.rs: new scenes. tests/resolution.rs:443 needs only its comment
  read; its loop follows NOT_TAKEN.
- decisions/0032-resolution-per-settlement.md: a dated amendment to section 2. PROJECT_PLAN.md
  sections 7 and 9 (and :20116, marked open). docs/briefs/breadth-first-slices.md: B29 and B12.
- No content, wire or save change for the trip: the activity, Target::Mill and its save kind exist.
  The tally is in B17's save 236.
- OTHERS IN resolution.rs: L01 (2 lines on its branch), B06 (owns the once-a-day list and `enact`;
  it had not touched the file when I looked), L06 (rebuilds this loop in wave C), B12 (wave D).

### Risks

- The wheel's day will bind. By my arithmetic (race n = 0.025, 0.5 m fall) a wheel gives about 0.17
  kW; the plan's own example is 0.2 kW at 0.7 m. At 0.06 kWh a kilogram that is about 65 to 80 kg of
  grain a day over 24 h, or roughly 25 to 30 households of 4.4 living on grain. The same households,
  first in the order, get it every day, and others grind by hand.
- A slow wheel makes a long session. At 0.2 kW, 9 kg takes 2.7 h, yet the score charges only 0.02 h
  a kilogram of the customer's labour. Against a rotary quern the trip can look better than it is.
  Detailed days do the same, so do not mend one mode alone.
- With under an hour of the wheel's day left, B17's `shaft` reports a small power, and a customer
  may sit up to 4 h for little flour. The new check does not catch this. It should be fixed in
  `mill_facts` for both modes, if the reading shows it.
- All milling is drawn at midnight, so neighbours are served before the owner's evening light or
  lift draws on the same day.
- Trips are small. Flour is kept for 3 days, so a household may go most days with a few kilograms.
- Taking part of the day for milling shifts every other block's share in settlements with a mill.
  Read hunger rows first.
- Merge conflict with B06 in ONCE and with L06 in the loop: small, but whoever lands second must
  re-read the loop.

### Proofs

- A resolved village with a ready mill, a customer holding grain and no flour, one day: the
  customer's day has a mill block at the wheel, Mill minutes are above 0, and the owner's toll is a
  sixteenth of the flour ground. Fails today: Mill is never lived.
- The same village with a very weak wheel and many customers, over several days: `drive_day(owner)`
  never passes rating times 24 h. Households later in the order have no mill block once the day is
  spent, and their grain is untouched. Without the check they would walk there and grind nothing.
- A household whose flour an earlier member has filled makes no second trip that part, and its
  minutes go to the next block.
- Conservation over 30 days: grain down, flour up by 0.98 of it, toll out equals toll in, nothing
  unaccounted for by the books, and every person parked at home.
- Save at the midnight after the household day, load and go on: the same digests as never saving,
  the tally included.
- Both modes from one save with a mill: the first weighing of the same member at sunrise gives the
  same mill, session and score.
- No mill, no change: digests of household-day worlds without an installation equal before and
  after, but meta. Gate C's ten rows should be identical. Its fixtures are years 3 to 4 of a valley
  and a coast whose founders do not know the wheel, so it neither proves nor endangers this rule.
- Cost: household-day milliseconds a person before and after at places of 2,000, with one mill and
  with ten in a settlement.

### Not checked

- Nothing was built or run. All kilowatts, kilograms, trips and costs are my arithmetic.
- How often the trip would win against hand grinding or other work in a lived day.
- How many settlements in a default world have a mill site, or whether any household-resolved world
  has ever held a mill.
- B17's code beyond drive.rs, mills.rs and its edits in population.rs, and whether its tests pass.
  The uncommitted work of B06, F01 and L01 was seen only as file lists.
- The real cost of `shaft` for each mill, and of a cached mill walk. `nearest_mill` goes over every
  installation in the world, which may need a list by settlement if mills become common.
- The own cost of flour in a lived world, so the worth of a toll in hours is not given.
- The two readings in wave-c-prep that rest on the lived 51-year world and the M10 demo.
- How L06's spreading of household days over the clock would be written. By its brief the days keep
  their midnight date, so the tally should hold.
- The other wave B and C specs, except where they touch these files.

## B10. Equipped starts

**The mill town was written on 2026-12-30** by the sceptic's verdict below (`claude/mill-town-start`) and first run on 2026-12-31;
see the plan, §7 and §9, "The mill town, a labelled scenario". What follows is as it was read on 2026-12-24.

### State

Partly. A first mill town can be built now and need not wait for B21 or B25. Hut, longhouse,
  granary, workshop, water wheel, headraces and grinding for a toll all exist. The motor town does
  wait for B25.
Only the split of mill_site and the save/wire/API numbers should wait, for B17 to land. The content
  key, the held first decisions and the derived mark can start at once.
Read only: nothing was built or run. Whether default sites have a fall, and whether such a town
  lives, is unknown.

### The choice

Choice: when to build the first town, and how large.
(a) Now, small: 3-4 ordinary bands with standing homes, a granary or two, and one or two household
  water mills each where the ground gives a fall. It lands after B17.
(b) As specified: wait for B21 and B25 and land both towns together.
(c) A test or demo world only, not in the Create dialog.
Recommend (a). Everything in it exists, the owner approved labelled scenarios on 2026-12-23
  (PROJECT_PLAN.md:19934), and it shows a turning machine months of work earlier. Kiln, dynamo,
  engine, vehicles and lines are added to the same [equipped] table later.
Two smaller choices, both safe defaults:
- Derive the mark from the start id already saved, rather than add a save field. A start file must
  then never lose its [equipped] table; a test holds that.
- Do not choose band sites for a fall. A band without one goes without a mill and the world says so.
  If the survey finds too few mills, add a scenario-only tiebreak later.

### The sceptic's verdict, which stands

Right direction, wrong contents: build small, now, after B17, but not (a) as written. As written it
  would most likely give a labelled town with a wheel that is seated, drawn on the map and hardly
  used: the start hands everyone a rotary quern, the site rule accepts a wheel slower than that
  quern, the founders still hold months of ready food, and the proof reads the river on the one day
  it is set to its mean.
I would choose a narrower version, in this order:
1. A read-only survey first, as a go or no-go: over the default sites, count settlements where a
  wheel beats the hand tool at LOW flow, not where the fall is 0.5 m.
2. If enough pass, three bands, not four. The start gives water_wheel and jointed_frame, with no
  rotary quern. One mill per settlement at the strongest site, race dug, wheel in store. The owner
  and some neighbours hold grain in place of nearly all their provisions.
3. Accept it only on flour ground by the wheel, counted apart from hand flour, over a season lived
  at full detail, with nobody starving for want of ready food.
4. Standing homes in a second commit, once B17 and B06 have left population.rs, building the walking
  field before siting. Put the granary on the deepen-later list.
If the survey finds too few sites, offer the scenario on a named seed known to have one, or let this
  start alone break ties between camp places by water power. Do not ship a mill town whose mill
  stands idle. I would not wait for later slices (b): the mark, the held-back begin loop and the
  grain start are reused by whatever scenario comes next. The survey or start file alone (c) does
  not give the owner a town to open and watch.

### Refuted: do not build from these claims

- **Claim:** Any site with at least 0.5 m of fall gives a mill worth setting, so the survey and the
  equip step can use mill_site's own threshold. **In the code:** MIN_HEAD_M = 0.5
  (kernel/crates/civ-agents/src/population/mills.rs:27, :550) only says a wheel turns, not that
  anyone would use it. A powered recipe costs the hours the wheel takes to turn
  (civ-agents/src/value.rs:284-318, 'Someone minds it for as long as its power takes'). My
  arithmetic from content (race bottom 0.3 m, depth 0.4 m, early_farmers.toml:1469-1476; Manning in
  civ-land/src/ditches.rs:98-112; efficiency 0.3; 0.06 kWh/kg): a full race carries about 0.11 m3/s,
  so about 0.33 kW per metre of fall. At 0.5 m that is about 0.17 kW and 0.36 h/kg, against 0.25
  h/kg at a rotary quern and 0.5 at a saddle quern. It beats the rotary quern only above roughly
  0.75 m, with the race full. The plan's own measurement on seed 3 found falls of 0.5-1.0 m
  (PROJECT_PLAN.md:6014-6016) and its example mill reads '0.7 m: 0.2 kW' (:6049): about break-even.
  The slower way is refused as BetterWay (population/ways.rs about :185-300), for the owner too.
- **Claim:** The start file should give rotary_quern along with water_wheel and jointed_frame. **In
  the code:** It undercuts the mill. add_family gives every founding household the movable tools its
  techniques name (civ-agents/src/found.rs about :710-736), and rotary_quern is not fixed, so every
  household would arrive with the tool that beats a weak wheel. A start needs no closure over
  prerequisites (header of content/core/start/kilns_and_copper.toml; resolve_starts,
  civ-content/src/lib.rs:2001-2092, does not ask for it), so leave it out. Then the wheel competes
  with the saddle quern (0.5 h/kg) and wins above roughly 0.36 m at a full race.
- **Claim:** Swapping part of the founders' provisions for grain gives the mill something to grind.
  **In the code:** Part is not enough for the owner. Flour is wanted only when ready food falls
  short of about 3 days (civ-agents/src/population.rs:7047-7063: 'Ready food answers for itself'),
  and ready food is food_all from food_kcal (person.rs:1537-1549), which counts every edible good.
  Provisions are edible (eaten = 'raw', content/core/good/provisions.toml) and founders bring 545
  days of them (early_farmers.toml:174). Any household left with more than a few days of provisions
  grinds nothing until they are nearly gone, so the owner's wheel can stand idle for a year or more.
  A neighbour's trip (mill_facts, mills.rs:309 on) tests only its flour in store, so neighbours
  might still come.
- **Claim:** installation_kw > 0 at the first minute proves the mill works. **In the code:**
  Creation sets every reach to its MEAN flow (civ-land/src/lib.rs:744); from the next day flow is
  the mean times a daily factor. PROJECT_PLAN.md:18786-18787 records seed 1's median day at 0.08 of
  its mean, and :18159 records rivers below a quarter of the mean on 172-355 days a year. A ditch
  may take half a reach (max_share 0.5, content/core/land/temperate_valley.toml:670), so a full race
  needs about 0.225 m3/s in the reach that day, i.e. a mean of roughly 2.8 m3/s to be full on the
  median day of a river like that. The first minute is the most flattering reading available.
- **Claim:** A new equip.rs that only places homes and mills touches no file B17 or B06 is changing.
  **In the code:** The functions it needs are private to civ-agents: new_building
  (population.rs:4146), begin_home (:5284), walking_field_of (:3222), storehouse_plan (:5040), and
  mill_site (:495) and race (:667) in population/mills.rs. A module in civ-sim cannot call them. The
  working half must live under civ-agents/src/population, with edits to population.rs (B17 and B06
  both change it) and mills.rs (B17 changes it by 132 lines).
- **Claim:** begin_home_for_tests, called while the first decisions are held back, gives homes the
  engine's real siting. **In the code:** new_building reads self.homes.get(&field_key)
  (population.rs:4260) and treats a missing field as no limit: reach.is_none_or(...) at :4558 (can
  the spot be walked to) and :4754 (is it near the hearth). begin_home_for_tests (:5262) passes the
  household's own id as the key, while fields are kept under the settlement's. Before anyone
  decides, no field exists. Both checks are silently off, so a home may stand across a river. The
  step must call walking_field_of first and pass its key.
- **Claim:** After the homes comes 'the band's granary', planned by existing code. **In the code:**
  No band-owned granary design was found. storehouse_plan (population.rs:5040) plans for one
  household, only when its goods overflow its roofs, within its means, and for a household that
  knows jointed_frame (content/core/building/granary.toml:14). The builder would write a spec by
  hand for one household, which is a different and larger job.
- **Claim:** Three or four bands are equally fine. **In the code:** DETAILED_UP_TO = 3
  (civ-sim/src/focus.rs:13, :70), and Behavior::Mill is on the list a household-resolved day never
  takes (civ-agents/src/population/resolution.rs:145-160). With four bands and the observer's focus
  on, unwatched places stop carrying grain to the mill. Use three. Focus is off by default, so
  ordinary viewing is not affected.
- **Claim:** Nobody knows whether default sites have a fall for a mill; no count exists. **In the
  code:** Partly wrong. PROJECT_PLAN.md:6013-6016 records that on seed 3 every one of six households
  that knew the mill set one, falls 0.5-1.0 m, races 8-24 m; civ-sim/tests/mills.rs:20-145 asserts
  sites are found there. What nobody has measured is how many default sites are strong enough at
  ordinary low flow.
- **Claim:** Wheel and race both wear, so the town changes as it is watched. **In the code:** The
  wheel wears (life 40,000 h), but the race's flow is a stored number, race_m3s, set when the mill
  is seated and read by power_kw (civ-land/src/power.rs; call at civ-land/src/lib.rs:1120-1132).
  Silt or weed in the ditch does not lower the mill's power. I did not check whether a headrace
  silts at all.

### Left out by the reader

- The seating test should be power on a low day, not fall. Reckon the wheel's hours per kilogram at
  a low share of the mean flow and seat only where it beats the hand tool the household will hold.
  mill_site maximises hours saved less digging, at mean flow (mills.rs:495 on), so it can pick a
  site that is idle most days.
- The proof that would catch a mill town changing nothing: flour ground by the wheel, counted apart
  from flour ground by hand, over a season, plus the count of days the wheel was the chosen way.
  Flow::Made alone does not tell the two apart, and 'a mill stands and has power' passes with an
  idle wheel.
- Food at founding decides everything. The owner and at least some neighbours need grain in place of
  nearly all their provisions, and then need quern or mill time, baking and fuel from the first day.
  That is a harder start and could cause early hunger. Nobody has reckoned it.
- Grain is not zeroed the way provisions are when a household's means for building are reckoned
  (home_stores, population.rs:5187-5191), so a household given a year of grain looks rich and may
  plan a larger home or sell more.
- People stay at the camp: begin_home moves the household's home, but each person's position was set
  to the camp at founding (found.rs). They must be moved, or everyone's first act is a walk home.
- The test helper place_building_for_tests (civ-sim/src/lib.rs:1666) skips the daub pit, clay finds,
  the first-roof chronicle line and the household's home. Timber for standing homes comes from
  nowhere. That is acceptable in a scenario, but must be declared, and the goods ledger test
  (Brought in, less what went out) must still balance.
- Fast runs will not show the social half. A skip makes every settlement household-resolved, so
  neighbours never take grain to the mill in a skipped or arc run. The proof must be lived at full
  detail.
- The mark must say 'equipped by the engine' wherever a result is read, not only carry an id. Arc
  and run reports print the start id or name, which does not say the homes and mill were given.
- m10_world.rs:177 counts installations whether or not the race is dug, so its '1 mills' lines are
  no evidence of a working mill.
- B17 rewrites nearest_mill, mill_facts and mill_grind and the session a drive gives. I read only
  the first 260 lines of its mills.rs diff, so the numbers and call sites above must be re-read
  after it lands. It also moves the save schema to 236 in its worktree.
- Not checked: how many default sites have a strong enough fall, whether a headrace silts, B06's
  uncommitted found.rs change, and anything lived. I ran nothing; the hours per kilogram are my
  arithmetic.

### Stale in the spec

- 'HELD ... do not merge until the owner answers' (breadth-first-slices.md:650): answered yes on
  2026-12-23 (PROJECT_PLAN.md:19934; breadth-first.md table row E).
- 'Waits for B21, B25': true only of the motor town and works halls. Every part of a mill town is in
  content/core today.
- PROJECT_PLAN.md:18719 for starved large starts (also cited at breadth-first.md:394): that line now
  holds unrelated M8 text. The entry is now line 19484. It says one band of 500 outran its valley,
  and to found it as several bands; a band of 125 fits.
- 'A scenario mark saved with the world', 'save: one additive mark': not needed. start_id is saved
  (persist.rs:856, 1222), is on the wire (WorldInfo.start_id, start_name), and persist::describe
  already reads it from the meta section for the save list (persist.rs:1106-1137).
- 'Goods enter through a flow named Brought': it exists (found.rs, end of add_family's stores:
  flows.add(Flow::Brought ...)). Flows are counters, not saved, so conservation must be checked in
  the first session, not after a load.
- 'Run after deposits are placed (civ-sim/src/lib.rs:570-745)': the place is right (place_deposits
  is the last step before name_founding, ~:717), but by then settle_band has called pop.begin for
  everyone, so people have already decided and may have begun a home. The spec does not mention
  this.
- 'Every export': there is no export feature; a search of web and host found none. It means the arc
  and run reports.
- 'Ordinary building, siting and structural checks': siting is checked when a home is chosen and
  begun (population.rs new_building :4146, begin_home :5284). Structural margins are weighed daily
  on standing buildings (population/loads.rs check_buildings :95, structure::margin :374). I found
  no single design-time check to call.
- 'Stores for a year' as the only store: founders already bring 545 days of provisions, which are
  eaten raw (early_farmers.toml provisions_days; content/core/good/provisions.toml). Topping these
  up would leave a mill idle, because mill_facts returns none without grain (mills.rs mill_facts).
- start.rs's documentation and its plan entry say a start gives no goods or buildings. Both need the
  exception written in.
- wave-c-prep.md says no self-found mill is on record as turning. demos/m10/m10-demo.txt shows '1
  mills' in taught Sedgehollow from year 9, Stonefield year 10 and Thorndale year 11. I did not
  check whether that count includes undug mills.

### Steps (as the reader had them)

- 1. Content: `[equipped]` with homes = true, buildings = [{program, per_band}], machines = [{good,
  per_band}], stores = [{good, days}], and suggested bands. Refuse an unknown program, good or tool,
  a program or machine whose technique neither the profile nor the start gives, and any machine but
  a water-driven household one for now. No file yet.
- 2. found.rs: a flag that returns the founded people without beginning them, and one function that
  begins them all in the same order. Ordinary worlds call both back to back. Prove digests equal.
- 3. After B17: split mill_site into 'sites with their head, race and power' and 'which is worth
  it', then add seat_dug_mill, which pushes the race, its earthwork with done 1.0 and cut_m3 equal
  to the ditch's full cut, and the installation. The review must choose exactly as before.
- 4. civ-sim/src/equip.rs, homes: after place_deposits, for each household begin a home by its own
  siting and design, finish it as place_building_for_tests does (levelling, condition::reconcile at
  middling skill, buildings_changed) and set household.home. Then the band's granary. Then begin the
  people. Collect refusals.
- 5. equip.rs, mills: for each band, try households with a knower of water_wheel, nearest site
  first, until the count is met. Put one wheel in the owner's stores through Flow::Brought. Replace
  part of the provisions with grain of equal kcal, also counted as Brought, so there is something to
  grind before the first harvest. Tell each band left without.
- 6. The mark: one constant text, Sim::scenario_mark(), report and arc lines. Wire (number at
  landing): a flag on StartInfo, the mark on WorldInfo and on SaveEntry, filled from describe.
- 7. content/later/start/mill_town.toml (firsts: rotary_quern, jointed_frame, water_wheel; no
  milling skill, because founders already bring one) and the Create dialog: an optgroup 'Scenarios',
  default still None, suggested bands filled in when picked. Mark in header, world list, world panel
  and Progress page. Extend the e2e.
- 8. Three seeds, three years: hunger, deaths, homes standing, mills placed and refused, hours
  turned, flour ground by water, trips by neighbours. Report as read; tune nothing to make it
  thrive.
- 9. Records in one last commit: PROJECT_PLAN, README, content/README, start-technology.md, start.rs
  docs, the B10 spec, the API and wire numbers.
- Deepen later: kiln yard (F01); workshop works with a hammer, needing a firm-owned installation and
  a crew; household dynamo and lamps; vehicles; lines and rail; hired builders' accounts; motor town
  (B25); works hall (B21); peopled large starts (L15), which reuse this mark and group.

### Touchpoints

- CREATION: kernel/crates/civ-sim/src/lib.rs create_as ~:535-745 (found_bands loop :685-712, culture
  priors, place_deposits, name_founding); Rules::started :237; founding_problem (not saved).
- FOUNDING: kernel/crates/civ-agents/src/found.rs add_family :680 (provisions, seed, movable tools,
  Brought; fixed tools left out), found_bands :965, settle_band :1022 (closing pop.begin loop).
- BUILDINGS: civ-agents/src/population.rs new_building :4146, begin_home :5284, begin_home_for_tests
  :5262, buildings_changed :2483; civ-agents/src/condition.rs reconcile :115-165;
  population/loads.rs check_buildings :95.
- MILLS: civ-agents/src/population/mills.rs review_mill :107, installation pushed :240, mill_facts
  ~:308, mill_site :495, bank, race :667; population/ditches.rs line_clear :386, ditch_work ~:283
  (sets done and cut_m3); civ-land/src/lib.rs installation_ready :1108, installation_kw :1120,
  problems (the race's earth must match done). Reach discharges are filled when the land is created
  (:729), so a dug mill can turn from the first minute.
- CONTENT: civ-content/src/start.rs; civ-content/src/lib.rs resolve_starts :2001-2092;
  content/later/start/ (does not exist yet); both pack.toml; content/README.md.
- WIRE AND HOST: civ-schema tce_wire.fbs StartInfo, WorldInfo, SaveEntry; civ-host/src/protocol.rs
  :369, :1327; session.rs list_saves :228; persist::describe :1106; report.rs :230-236; arc.rs
  :742-748.
- WEB: web/index.html ~:305 (#nw-start); web/src/ui.ts :432, :503-535, :4256-4350;
  web/src/founding.ts; web/src/net/messages.ts; web/e2e/founding.spec.ts :39 asserts the exact
  option list.
- HELPER Sim::place_building_for_tests (civ-sim/src/lib.rs:1666): makes plot, levelling, sound
  groups and shelter. Skips ground check, fee, technique, materials, labour, moving in, firm link,
  way of building and chronicle.
- HELPER begin_home_for_tests (population.rs:5262): real design, siting and start. Skips the
  decision; leaves the home unbuilt.
- HELPERS review_mill_for_tests (mills.rs:98), ditch_work_by_for_tests (ditches.rs),
  review_engine_for_tests (engines.rs:134): the real review or digging. Skip only the review's day
  and the walk.
- HELPER set_engine_for_tests (engines.rs:275): records an engine at a pit. Skips the 180-day
  review, the engine good, the fuel and any check of the pit.
- TESTS pushing Installation directly (tests/mills.rs:247 and :497, works.rs:123, wires.rs:233,
  firms.rs:1088, steel.rs:220, coal.rs:595, boats.rs:564-640, ditches.rs:407, residues.rs:449,
  discovery.rs:481, civ-host arc.rs:1246): skip fall, race, bank, spacing and digging. Head and flow
  are made up, and stores are set with no Brought flow.
- HELPERS for firms: put_in_station (firm.rs:173, public) moves a fixed tool the owner already holds
  into the firm; found_firm_for_tests (credit.rs:1143). Kilns, hammers and furnaces in tests come
  this way from hand-set stores.
- OBSERVER: places deposits, families and techniques only. No observer tool places a building or a
  machine. examples/m10_world.rs teaches techniques and places nothing.

### Risks

- The mill stands idle at first. Founders eat provisions raw for up to 545 days and hold only seed;
  milled grain first comes with a harvest. Without grain in place of some provisions, the owner
  opens a town whose wheel does not turn.
- Few falls. Sites are chosen for food, water and arable land, not head. Some worlds may seat no
  mill at all. Run the survey before promising a town.
- Neighbours may not come. Everyone who wants flour gets a rotary quern if any founder knows it
  (found.rs founders_know), which narrows what the mill saves. The mill then serves its owner alone.
- Mill trips are not taken on household-resolved days (population/resolution.rs:145-160). In focus
  mode with more than three settlements, only watched places carry grain. Keep the first town to
  three or four bands.
- Equipping after people have decided would leave stale plans and part-begun second homes. First
  decisions must be held back.
- Finished homes that block race lines, or races that cross plots: line_clear refuses these, so
  order matters. Seat the mill before the granary if the homes leave no line.
- Skipping materials hides what a town costs. The homes' timber should be counted as Brought and
  then Built, or stated plainly as placed; choose one and test it.
- Repairs start at once: buildings, wheel and race all wear, and the town may be unable to keep them
  up. That is allowed; nothing is topped up.
- A renamed or removed start file makes its saves refuse to load (persist.rs:861-868), and losing
  its [equipped] table would drop the mark. Hold both by test.
- Files shared with running builders: mills.rs and persist (B17), wire and Create dialog (B06),
  civ-sim/src/lib.rs and engine.rs (L01), content.rs tests (B17, F01).
- A scenario read as evidence. The dashboard always creates with an empty start id
  (dashboard.rs:2517); add a guard that refuses a scenario there.

### Proofs

- Validator: refuses an unknown program, a wheel with no water_wheel technique, and a kiln or engine
  for now, each with its reason. Kilns and copper still resolves unchanged.
- Ordinary world and kilns-and-copper world: every save section but meta's content stamp equal
  before and after, at creation and after 30 days.
- At the first minute of a mill town on a seed known to have a fall: at least one installation is
  ready, installation_kw > 0, head >= 0.5 m, race <= 400 m, wheel in its owner's stores, and
  Land::problems is empty.
- Every household with a placed home lives in it, on a clear plot. In the first 30 days nobody
  begins a second first home. Fails if first decisions are not held.
- After one check_buildings day no placed building's group gives way.
- Conservation from the first minute: each household's stores equal its Brought flow less what was
  used, wheel and grain included.
- Within 60 days flour is ground by water, by the owner or for a toll. Fails without the grain in
  the stores.
- Bad ground: on a flat seed no mill is placed, nothing is moved, and the refusal names the
  settlement.
- The mark is in the world info, the save list, the run report and the arc report; it survives save
  and load; an ordinary world and a save older than starts have none.
- Saved and loaded at the first minute, the world lives 10 days as the unsaved one does.
- Dashboard refuses a scenario start.
- e2e: 'Scenarios' is a separate group, None is chosen by default, picking the mill town fills in
  several bands, and the mark is on the header, list and Progress page.
- Lived: three seeds, three years, reported whatever they show.

### Not checked

- Nothing was built, run or measured. No claim here about a living town is tested.
- How many default sites have a usable fall. No count exists that I found.
- Whether neighbours would choose the mill over their own rotary quern: the weights were not worked
  through.
- Whether finished homes for every family fit round one hearth and still leave a clear race line.
- Whether placed longhouses need timber the ground nearby could give for repairs.
- How the map draws mills and races on the first day (frames/water.rs was not followed to the
  screen).
- B17, B06, F01 and L01 were read only as diffs or file lists in their worktrees on 2026-12-24; they
  are still changing. B06's web side was not read.
- The m10 demo's '1 mills': whether those races were dug.
- The use of main.rs:421's start option, and whether every command that creates worlds goes through
  create_as.
- The design-time soundness of household designs: only the daily check on standing buildings was
  found.

## L05b. Midnight in steps

**Built 2026-12-24:** the sceptic's one small slice, items 1 and 2 below, and from its later list the laps, `housed`, and fields and buildings by id (plan §7, "a shorter midnight"). Item 3 was left out. The rest stands as written.

### State

Partly. Four exact mends in files B06 and B17 do not touch can start now, best straight after L01
  merges, since its laps measure them. Commit 1 (`resolving` as a value) and the cutting in commits
  2 and 3 are not ready. Nothing can stop inside the Day step yet, commit 1 saves no time alone, and
  it edits files B06 and B17 are editing. Its "gap before B06 and B17" is over. None of this makes
  the household day fit: at the bench's 1.16 ms a person, 50,000 people in places of 2,000 is about
  58 CPU seconds a midnight (my arithmetic). L06 is still needed.

### The choice

When to cut the midnight into steps that can stop. (A) As written: commits 1, 2 and 3 now, before
  anything can use them. (B) Exact mends now; cut later, together with L02's stop rule and L06,
  behind one kept list of the day's steps. (C) Never cut; only mend and spread household days. I
  recommend B. L02 stops only between events and the Day step is one cadence (wave-c-prep.md:1493),
  so cutting now adds risk and no speed. A save taken between two steps would silently lose the rest
  of the midnight unless the day list is kept or saves wait. The mends are exact, small and in free
  files today.

### The sceptic's verdict, which stands

I agree with half of B: do not cut the midnight now. Nothing can stop inside the Day step, the files
  are held, and a save in the middle would need its own rule. Build the step list with L06, not
  earlier.
I would not choose B's programme of mends. Of its four groups only factions_day (A) buys anything
  measurable: 1.8 of 25.5 s in one lone town of 10,000, and 0.11 of 24 s in ten places of 2,000. B
  has no sign of cost in the samples. C saves about 70 ms at best. D's food days are already done by
  L01, and its opinion commit indexes a cheap scan while the forecast stays. Five or six commits,
  each with long digest runs on a crowded machine, would leave the midnight as long as before. That
  goes against the owner's rule of breadth first and coarse, cheap answers.
My choice is one small slice now:
1. Lean stake_points, starting with an early exit when nothing of that purpose was bought elsewhere.
  Keep seat-only households, sparing by recognition and the household count, and list purchases
  elsewhere once a settlement.
2. In trade_forecast, work out own costs once a household; review and opinion_month gain too.
3. The prospect and take_target edits may ride along as tidying, with no claim of speed.
This can start now. faction.rs and duties.rs are free, and polity.rs meets only L01's laps, though
  measuring is easier after L01 merges.
Then stop. Put harvest, opinion by place, the six counts and the polity lists on the deepen-later
  list. After B06, B17 and B05, add laps inside the household day. Then take `housed` and the firm
  scans (buildings by household, firms by place), the purchase, and route searches in the days after
  a survey. That order comes from the timings in PROJECT_PLAN.md:19704, not from guesswork. The cure
  for the hold itself is still L06.

### Refuted: do not build from these claims

- **Claim:** stake_points' duty reads only that person's household, the sellers for one purpose, and
  who bought elsewhere, so a lean forecast needs just those (builder_note, item 1). **In the code:**
  It reads more. `taken` drops every buyer that is `spared` (polity.rs:356-363). `spared` reads
  whether the buyer offers such goods and whether a recognized organization covers them
  (polity.rs:312-318, 3363-3392). The divisor is the count of households with members at the seat
  (polity.rs:363, 3397). Also, stake_points lists households of the polity's SEAT only
  (faction.rs:261-267), while polity_of also returns a polity for places it took in
  (polity.rs:1399-1401; crate polity.rs:3582-3587). A seller in a taken-in place is therefore absent
  from `unit` and `sellers`, and today's answer is 0. A lean version that works out 'the household
  asked' gives it a real stake and changes the world. The village, ten-place and town digests would
  probably not show it.
- **Claim:** The live bench's one town of 10,054, from 1,813 ms to under 50 ms, proves the lean
  factions_day. **In the code:** That world has one settlement (l01/tmp-s10b.txt:4). `bought_away`
  skips the settlement's own market (duties.rs:43), so `away` is always empty there and every stake
  is zero. The forecast is built only because `home` holds sales of licensed goods
  (polity.rs:3296-3321, content/core/policy/licence_tools.toml). An early exit when nothing of that
  purpose was bought elsewhere passes the target without the lean path ever running. The proof needs
  at least two trading towns, a duty in force, a recognized organization and a taken-in place.
- **Claim:** Food days are still to mend: 'settlement_food_days 10954 ... land D after L01'. **In
  the code:** L01 has already done it. On claude/live-bench settlement_food_days
  (population.rs:11233-11254) reads `homes_in`, which is the kept index, and a quicker food look.
  Only the harvest check over fields is left, and it runs only for settlements with harvest_kg above
  0 (population.rs:11205-11217). The lap 'harvests and food days' is 0.2-0.3 ms at 783 people
  (l01/aged-all.txt:27, 80) and is not among the laps listed at 30 or 45 hamlets, where the list
  goes down to 1.2 ms. The commit would change nothing anyone could measure.
- **Claim:** opinion_month (157 ms at 2,010 people) is mended by listing households by place. **In
  the code:** The scan at opinion.rs:128-134 is about 10 polities by some 376 households, a few
  thousand visits. The cost is almost certainly `self.forecasts(...)` at opinion.rs:137. That builds
  public sites, wells, banks, ways, lines, sewers, raises and trade_forecast for each polity
  (polity.rs:2321-2345, 2666), with own costs worked out twice a household (3338-3339). `review`
  uses the same forecast: 16 of 17 old stack samples of `review` were inside forecast building. The
  split is inferred, not lapped. Halving own costs in trade_forecast is the useful part; the index
  is not.
- **Claim:** Moving regard after the load filter in take_target, and the six counts by place, are
  the first of the 'three cheapest exact savings' in the household day. **In the code:** They look
  like nothing. None of 579 household-day stack samples of a town of 10,055 (scratchpad/prof/s10k,
  2026-12-05, older code) contains take_target, best_giver, raise_facts, way_facts or regard.
  take_target runs only for someone past the moral filter whose household is short of food
  (population.rs:7249-7261, crime.rs:128-131). The six counts run only after a law and unfinished
  work are found (raising.rs:376-396, way_works.rs:699-709). Where households hold more than a load,
  many tie at the largest, so the filter keeps them and regard is still worked out. The edits are
  exact but have no shown benefit.
- **Claim:** 'No lap splits this' household day; its rising cost points to best_giver, take_target
  and scans of firms. **In the code:** It is already split and timed in PROJECT_PLAN.md:19704. In a
  town of 10,000 on steady days: weighing 51 %, of which scoring is 26 % of the day, about half of
  that the purchase's walk; living the blocks 38 %, with route searches 20 %. In the days after a
  load or a monthly survey, route searches are 47 %. PROJECT_PLAN.md:19706 records three exact cuts
  made since. The samples agree: route_between 31 %, best_deal and find_deal 14 %, own_costs_of 0.9
  %. The scout's list names neither routes nor the purchase, and its third saving (own costs carried
  across weighings) aims at about 1 %.
- **Claim:** prospect by places seen (C) is worth its own commit. **In the code:** By the scout's
  own figures the walk is 0.2 ms a call. That is about 72 ms of a 23,990 ms midnight in ten places
  (359 calls, rev-l01/s10-1x-final.txt), and at most 66.6 of 4,331 ms at 45 hamlets (l01/ham45.log).
  The code claim is right (war.rs:253-268) and the change is exact. It is a two-line tidy, not a
  speed step. The household index should not be reported as curing the 'nine tenths of midnight'
  line.
- **Claim:** Still linear are only a field or building by its own id, and firms by place; fields and
  buildings by household are already indexed. **In the code:** Not everywhere. `housed` filters
  every building in the world by household (market.rs:1014-1026) and is called for each
  `holding_with` (market.rs:954), which weighing a purchase uses. `works_fuel_keep` and find_deal's
  workshops filter every firm in the world (market.rs:1040-1044, 1623-1633). `best_job` does too
  (firm.rs:1081-1086). workshop_plans and begin_home still scan every building (population.rs:5001,
  5312). `buildings_of` exists (population.rs:3627) but these do not use it. They are inside the
  household day and grow with the whole world.
- **Claim:** At the bench's 1.16 ms a person, 50,000 people need about 58 CPU seconds a midnight.
  **In the code:** The multiplication is right but the base is the dearest day. 1.16 ms is the first
  day after a load. PROJECT_PLAN.md:19704 has the days after a load or survey at 10.6 s of household
  day against 4.99 s on steady days. live-scale.md §3 gives 0.5-0.8 ms a person in places of 2,000,
  so 25-40 s. L06 is still needed; do not quote 58 s as the usual midnight.

### Left out by the reader

- WOULD LOOK BUILT WHILE CHANGING NOTHING: the brief's growth proof measures 'the midnight outside
  household days'. At 30 hamlets that is 184 of 3,648 ms, at 45 it is 235 of 4,331
  (l01/hamlets-full2.txt, l01/ham45.log). Every commit could land and pass while the hold stays
  above 90 %. Require the whole midnight before and after, and a growth figure for the household day
  itself.
- The household day may itself grow with the world. My arithmetic on L01's logs: about 0.31 ms a
  person in 10 places of 200 (load about 8), 0.6 in 30 places of 200 and 0.93 in 45 places of 100
  (load about 14-15). Load differs, and 3 places of 200 on another map cost about 0.53, so this is
  not settled. The world-wide scans of buildings and firms named above are a possible cause. Measure
  it before L06, because L06 spreads this cost and does not lower it.
- In worlds of many hamlets the largest item outside household days is 'vehicles and walking grid':
  103 of 184 ms at 30 hamlets and 120 of 235 at 45, on 4,096 cells, against 35 ms on 2,048. It comes
  from refresh_nav building the whole grid again when a crossing, flood or enclosure revision
  changes (civ-sim/src/lib.rs:2339-2348). No commit of L05b or the scout's plan touches it. That it
  grows with cells is inferred.
- stake_points calls bought_away for each due seller, and that walks every other settlement's
  remembered trades (duties.rs:41-61). The lean forecast keeps this, so its cost grows with places
  times places in exactly the many-hamlet worlds wanted. List the purchases once a settlement for
  the day's reviews, after checking nothing in the loop changes `recent`. The proposed count of
  own_costs_of calls would not show the problem.
- A town's weekly review has no figure on the live bench. Its one-town log covers a single day with
  no 'polity_day: review' lap, and polities review every 7 days (early_farmers.toml:669). It took
  158 ms for 6 polities of 783 people (l01/aged-none.txt:44). The '250 ms in a town of 10,000' proof
  needs a review day and a first of the month.
- Give household days a few more laps first: choosing, routes, purchase, holdings, enacting. L01 has
  only 'a household' and 'crews and company'. Without them nobody can tell whether a later saving
  worked. resolution.rs is B06's now, so this follows B06.
- Digest runs cost real time here: a 60-day town of 10,000 at about 25 CPU s a midnight is some 25
  minutes a side, for each commit, on four shared cores. Batch the exact mends into one such run or
  send it to the homelab.
- Those digest worlds do not cover the risky branches: taken-in places, recognized organizations, a
  sparing duty, a public work in progress. A debug check of the old forecast against the lean one,
  plus unit cases for each branch, is the real guard.
- Not checked by me: nothing was built or run. The stack samples are of code from 2026-12-05, before
  the three exact cuts and before later content. I did not read end_step, review or crime_day in
  full, nor settle whether wants recorded by a skipped weighing reach a save.

### Stale in the spec

- "In the gap after wave A, before B06 and B17" is over. B06 has edited population/resolution.rs,
  population/knowledge.rs and population.rs; B17 has edited firm.rs and population.rs.
- "crew_held and alongside keyed by settlement": both are already filled and emptied inside one
  settlement's turn, because run_held_crews and credit_alongside run at each settlement's end
  (resolution.rs, about 680-1064). Keying them only matters once L06 interleaves settlements.
- Line references for knowledge.rs (157, 621-704) have moved: alongside_teacher 194-215,
  credit_alongside 221-257, `resolving` read at 278, 330 and 357. firm.rs:541 still reads it. The
  Day cadence in civ-sim/src/lib.rs is now about 2110-2247, not 2195-2207.
- prospect's stated cause is mostly wrong. It calls `home_field` first, so the day's first caller
  pays for building travel fields. In the 783-person world it cost 0.75-2.8 s for 6-14 calls on
  three days, then 3.1 ms for 18 calls on the fourth. The household walk is about 0.2 ms a call in
  ten places and 0.78 ms in 45. Inferred from the logs, not lapped separately.
- "polity_day becomes a list of its own parts for each polity" is not exact if it regroups by
  polity. Today it runs phase by phase over all polities (polity.rs:1406-1545), and ids and
  chronicle entries follow that order.
- "Then L02's check is asked between them" (live-scale.md): L02 as prepared cannot stop inside the
  Day step.
- Commit 4's list: fields and buildings by household, and children (refresh_kin), are already
  indexed. Still linear: a field or building by its own id, and firms by place.
- The file list leaves out faction.rs, duties.rs and crime.rs, where the largest exact mends are.
  The live-bench PROJECT_PLAN table names prospect but not factions_day; that comes from the bench
  logs.
- 26.9 s was the first day after a load. My reading of one log of that world: 27.65 s, of which
  household days 23.2, prospect 2.9 (mostly fields, by inference) and "resolutions reconciled" 0.8,
  which the spec never mentions.
- opinion_month, 157 ms at 2,010 people on a month's first day, was the largest part outside
  household days in that settled world.
- "80 hamlets": the bench logs I read reach only 30 places of 200 and 45 of 100, so that proof needs
  a larger map or a smaller claim.

### Steps (as the reader had them)

- 0. Merge L01 (claude/live-bench is not in claude/batch-1224d). Record each world's base digests
  and laps.
- 1. factions_day (A). Give `stake_points` a lean forecast: find who bought elsewhere first, take
  sellers for the one purpose asked, and work out the unit cost only for the household asked. In
  `trade_forecast` compute own costs once and derive the hour's kcal from them, instead of running
  `own_costs_of` twice a household. Return through the same `duty` sum, because `Why` terms are
  saved as f32 and an empty sum can be -0.0.
- 2. crime.rs regard after the load filter, and the six household counts by place (B). Two commits.
- 3. prospect by places seen, with a lap on `home_field` (C). Skipping the field for someone who has
  seen nothing and suffered no taking is exact, but only moves the build to the day's next caller.
  The cure is L05a.
- 4. Food days, harvest, opinion_month and the polity lists by place (D), one commit each, each with
  a debug check against the old scan.
- 5. After B06 and B17 land: in `decide`, make the household part lazy, so it is not worked out for
  anyone too young for every work option. Weigh the evening only if it has minutes, provided the
  wants it records are shown not to matter.
- 6. After B05: carry own costs and the catalogue lookup across a member's three weighings. Then
  fields and buildings by id, firms by place, and `offered_here` in market.rs by place.
- 7. With L02's owner: population/day_steps.rs, a kept list of steps in today's order, with cursors
  for phase, polity and person. `band_day` must make its due list once and keep it in id order.
  Saves are refused, or the midnight finished first, while the list is open.
- 8. As L06's opening commit: `resolving` holds the settlement being lived, not a yes or no, and
  `crew_held` and `alongside` are keyed by settlement. B06's new `enacted_works` needs the same
  look.

### Touchpoints

- All paths below are under kernel/crates/civ-agents/src unless said otherwise.
- population/faction.rs: factions_day 36-58, stake_points 236, review_belonging about 513.
  population/polity.rs: trade_forecast 3271-3417, hour_kcal 3421. population/duties.rs: bought_away
  38, offers_at_home 61.
- population/war.rs: band_day and prospect (54-300). population.rs: home_field 3276-3325,
  sync_routes about 3149.
- population/crime.rs: take_target 118, sight_at 425. way_works.rs 705, wells.rs 1360, levees.rs
  590, crossings.rs 789, raising.rs 392, enclosures.rs 248 (all in population/).
- population/opinion.rs: opinion_month 109-195. population.rs: households_in 2230, households_in_any
  2242, settlement_food_days 10954, on_day from 11092.
- Later, held by others now: population.rs decide 5538-7450; population/resolution.rs
  live_household_days about 680-1064; population/market.rs own_costs_of 668-765 and
  review_household_offers 1107; population/firm.rs 541; population/knowledge.rs 278, 330, 357.
- kernel/crates/civ-sim/src/lib.rs, about 2110-2247 (Day cadence), only when the
  cutting lands.

### Risks

- Order that must stay. Household days: settlements by id, households in settlement order, members
  in member order. Each member's three parts are weighed before any is lived, but the next member
  sees the result. factions_day and band_day go in person id order and change memberships and bands
  as they go. polity_day goes phase by phase, sharing ids and the chronicle.
- Floating point: a sum over an index must visit the same households in the same order as the scan.
  `households_in` promises this and checks it in debug builds. A minimum with an id tie-break does
  not depend on order.
- `own_costs_of` depends on the clock through what may be picked over (picking.rs `pick_places`
  reads the heap at `now`). Carrying it across a member's weighings is exact only if that part is
  redone.
- Giver, trade and take options cannot be carried across weighings exactly, because stores change
  with the clock.
- Skipping a whole weighing may drop recorded wants (`want_across`, `want_fetch`) or oven tallies. I
  did not settle whether these reach a save or a later choice.
- L01 is still under review and adds laps in on_day, polity_day and band_day, so expect small text
  conflicts. B17 also inserts `drives_day` into on_day after mills_day; the later step list must
  include it.
- A cut midnight with a save in the middle loses work silently unless the rule in step 7 lands with
  it.

### Proofs

- Every commit: bench_village `--digest` equal in every section over 60 days on a village, ten
  settlements, a town of 10,000 and a lived-in save. This guards exactness; it passes without the
  change too.
- A, fails today: count calls of `own_costs_of` in one `stake_points` call for a seller in a town.
  Today it grows with the town's households; after, it does not. Double the town and the count must
  not change.
- A, fails today: the same live-bench world of 10,054 in one town shows factions_day at 1,813 ms;
  ask for under 50 ms.
- A: a unit test comparing the lean value with the old forecast's `duty` to the bit, with and
  without someone having bought elsewhere.
- B, fails today: count households whose regard is worked out in `take_target`; it must equal those
  left at the largest load. Keep the old choice as a debug check.
- C, fails today: count households visited by `prospect` in a world with many places the person has
  not seen; it must equal the households of seen places.
- D, fails today: households visited by food days over all settlements equals the number of
  households, not settlements times households.
- Growth: the midnight outside household days at 30 places against 45, and on 80 once such a world
  can be founded, grows no faster than people.
- Cutting: a midnight stopped and resumed after every step has the digests of an uncut one, and a
  save asked for part-way is refused or finishes the midnight first.

### Not checked

- Nothing was built, run or profiled. All times come from the live bench's logs; which code causes
  them is my reading.
- Where the household day spends its time, by reading: about three full weighings a member
  (`decide`), more after a finished field or a spent spring. ADR-0032 puts weighing at 41-46 % of
  the day in places of 400 and 59-66 % at 10,000. Cost a person rises from about 0.3 ms in places of
  200 to 2.25 ms in a town of 10,000, which points to walks over the whole place: best_giver,
  take_target, and scans of firms. No lap splits this.
- Three cheapest exact savings there, sizes unmeasured: (1) regard after the filter in take_target
  and the six counts by place, free now; (2) the household part of a weighing made lazy or skipped
  for the too young, after B06 and B17; (3) own costs and the catalogue lookup carried across a
  member's three weighings, after B05.
- Whether every helper called early in `decide` is free of side effects, and whether the wants and
  oven tallies it records are saved.
- Not read in full: end_step, take_up, start_walk, home_plan, site_for, crime_day, live_day,
  word_day, tell_households, places.rs, and most of review_land.
- Why market offers take 120-390 ms in the 783-person world; I suspect route tests.
- Whether prospect's cost is wholly the travel-field build.
- L01, B06, B17 and F01 are still moving; their file lists are as I read them.

## L03. Saves in many chunks

**Built 2026-12-24, L03a:** steps 1 and 2 below, in `commons-persist` alone. The kernel's half of step
4, dropping its own check, is left, and so is every other step (plan §9, "A save is checked before it
takes its name").

### State

In parts. The container work (commons/crates/commons-persist) can start now: no running builder's
  diff touches that crate. The kernel part waits for B17 and F01 to land, because both edit
  civ-schema/src/lib.rs and persist/agents.rs. The host part waits for L01, which edits
  civ-host/src/engine.rs. Nothing was built or run for this report. Sizes at a million people are
  extrapolated from small bench worlds.

### The choice

Main choice: how a section is cut.
(a) Runs in today's id order; a chunk closes at a record's edge once its builder holds about 8 MiB.
(b) Runs in row order, as the spec says.
(c) By settlement.
Recommend (a). A section that fits one chunk keeps today's exact bytes, so existing digests and
  small-world tests stand. tce_save.fbs does not change, because each chunk is a full root of the
  same table with its own dictionaries. The loader joins whatever runs it is given, so the cut can
  later move to (c) without a new number. (b) changes every section's bytes for nothing, since the
  rows section (schema 234) already says where everyone stands. (c) needs the 'mixed' books in the
  ward tables parted first.
Settle with it:
1. One new save number, claimed only by the commit that first writes many chunks, so older builds
  refuse in words rather than with 'has N chunks, expected 1'. B17 holds 236. wave-b-prep.md:289
  expects 237 for B06, so take the next free number at landing.
2. Older saves stay loadable as the one-chunk case of the same reader; no migration.
3. Verify before the rename, not delete after it.

### The sceptic's verdict, which stands

I would keep the main choice, (a) runs in today's id order, but not as specified. It is the cheapest
  cut, it leaves small worlds' bytes alone, and row order buys nothing. (c) is not ready while the
  ward tables mark word, order and others 'mixed' (civ-agents/src/population/ward.rs:107-185).
What would go wrong as written: the reader would refuse the writer's own large saves, because a
  holder's ties, places or hearings straddle an edge. Ties, opinion and word would never close a
  chunk, because the builder's size says nothing for struct lists. History, word and places would
  stay largely uncut in their last chunk.
Change five things before building:
1. Cut with a cursor over every long list. Count rows times size for struct lists.
2. End a chunk at a holder's edge, and refuse repeated keys, not repeated people.
3. Join all chunks first, then sort and check. That is what keeps a later cut by settlement possible
  without a new save number.
4. Cover every per-person section, or have a test list those left out.
5. Build a plain sink that takes finished chunks. Leave the re-callable streaming publish to L07 and
  L14.
Order I would choose: now, one small commit with steps 1, 2 and 4 together (refuse over-size, check
  before the rename, drop the second check). After L01, never drop a world silently when its save
  failed. That is the cheap part, and it protects real worlds today. After B17 and F01, the
  many-chunk readers and writers together, with the next free save number and a load test at forced
  edges. If only one part fits between breadth waves, take the first; no world the engine can start
  today comes near the limit.

### Refuted: do not build from these claims

- **Claim:** On reading, refuse a person repeated across chunks; close a chunk at a record's edge
  (steps 5-6, builder_note, review_note). **In the code:** Followed together, these two rules would
  make every large save impossible to load. In five of the nine sections one record is not one
  person. A TieRecord is one holder-to-other pair
  (kernel/crates/civ-sim/src/persist/agents.rs:4681-4706), a KnownPlaceSave is one household and
  place (11856-11865), a PositionSave is one holder and question (10774-10789), and heard,
  grievances and suspicions in word have many rows a holder (10908-10960). An 8 MiB edge will
  usually fall inside one holder's rows, and the reader would then refuse the file. The check before
  publishing cannot catch it: verify_all checks digests only and never decodes a FlatBuffer
  (commons/crates/commons-persist/src/reader.rs verify_all). Correct rule: refuse a repeated KEY
  (holder+to, household+place, holder+question, holder+claim; person only in people, receipts and
  history records), or cut only at a holder's edge.
- **Claim:** Early chunks hold only 'the long list'; the last holds the rest of it plus every short
  list and scalar. **In the code:** Several of the sections have more than one long list. History
  has records, chronicle and unions (agents.rs:8420-8515), and the chronicle and records both grow
  for ever. Word has claims, heard, grievances and suspicions (10860-10965). Ties has ties and
  standing (4680-4727). Places has known places, contacts, leanings, reports, uses, worked and more
  (11842-12380). With one long list named, the others all land in the last chunk uncut, so history
  can still reach 1 GiB while the slice looks built. The writer needs a cursor over (list, index),
  with every long list cut. Parallel lists must stay in step: gone_households/gone_whose
  (agents.rs:8500-8506, 8643-8650), worked/worked_by and draw_patches/draw_litres (12230-12262). The
  report names only answers/providers.
- **Claim:** Close a chunk once 'its builder holds about 8 MiB'. **In the code:** This does not work
  for lists of structs. Ties, standing, positions, heard, grievances and suspicions are first
  gathered in an ordinary Vec, and the builder gets them in one create_vector call
  (agents.rs:4679-4707, 10774-10790, 10908-10962). The builder holds almost nothing until then.
  Ties, second only to receipts among the bench's people sections, would never close a chunk. Count
  rows times struct size for these; use the builder's length only for table lists such as people,
  houses and receipts.
- **Claim:** The loader joins whatever runs it is given, so the cut can later move to (c), by
  settlement, without a new number. **In the code:** Only true if the readers are deliberately made
  to accept any order. Today, HeardBook::push refuses any hearing not after the last in (holder,
  claim) order over the whole section (civ-agents/src/word.rs:255-267; agents.rs:11027-11037).
  Claims, suspicions, coalitions, asks to mend, gone households and answers are also checked for
  order over the whole list (agents.rs:11023, 11070, 12498, 12955, 8658, 2895-2905). A settlement
  cut would be refused by a build that reads L03's number. Settle now: sort after joining, then
  check for repeats. Otherwise drop the claim.
- **Claim:** The silent overwrites are decode_history and decode_receipts ('decode_receipts and
  decode_history overwrite silently today'). **In the code:** There are more. Ties::restore inserts
  a holder's whole list, replacing any earlier one, and silently drops a repeated `to`
  (civ-agents/src/ties.rs:741-747). If a reader restores chunk by chunk, a holder split over an edge
  loses the first part with no error. In decode_places, contacts, unmatched, leanings, errands and
  telegrams are plain map inserts (agents.rs:12423, 12449, 12465, 12543, 12612). People and
  households are already refused if repeated, by seat (agents.rs:5682-5703).
- **Claim:** Cutting nine sections (receipts, ties, places, people, houses, opinion, history, word,
  polity) is enough; 'deepen later: cut events and wear'. **In the code:** The project's own target
  is no chunk over 64 MiB decoded (docs/briefs/live-scale-slices.md, Targets, 'Saves'). At a million
  people, scaling the bench's sizes, several sections left out pass it: events 7,618 KB at 20,000
  people is about 380 MB; traffic 3,485 KB is about 170 MB (scratchpad l01/live-s10.txt:78); firms
  326 KB and earth 313 KB at 783 people are about 400 MB each (live-measure/m11.log:21); order 131
  KB in a village of about 166 is about 790 MB (live-measure/years.log:25). These are my
  extrapolations, not measurements. The first three-year and village figures may not scale by
  person. Give every per-person list the helper, or have a test name the sections still uncut.
- **Claim:** Next failures: ties pass 1 GiB near 990,000 people in places of 2,000; places near
  640,000-1,050,000. **In the code:** 990,000 comes from a world only two to three months old
  (20,000 people, ties 21,753 KB, l01/live-s10.txt:78). The aged world gives 3.9 KB a person in
  places of about 130 (783 people at year 3, ties 3,036 KB, m11.log:21), which is about 277,000
  people. That is no better than the town of 10,000 (38,251 KB, one10k.log:29). The list also leaves
  out word and polity, which the report itself puts at 8 and 5.5 KB a person in the village
  (years.log:25). At that rate word passes 1 GiB near 134,000 people and polity near 197,000, before
  ties. That village is weak evidence, as the report says.
- **Claim:** After a failed save, engine.rs clears stray temp files (step 8, builder_note). **In the
  code:** This would do nothing. A NamedTempFile that is dropped deletes its own file
  (tempfile-3.27.0/src/file/mod.rs:402-408), and publish_file drops it on every error path and on an
  unwinding panic (writer.rs:209-262). A stray is left only by a kill or a power cut. A fresh one
  would also be kept by the report's own age rule. Clear strays when a save folder is opened or a
  world is installed. stray_temp_files is called only from tests today (container.rs:277, 323).
- **Claim:** L03 step 7 removes the memory peak ('a save holds one chunk rather than every
  section'), with no conflict named. **In the code:** Step 7 puts encoding, compressing and writing
  together on the engine thread through a callback. L07 then splits the same save into a capture on
  the engine thread and a worker that compresses, writes and checks, with chunks encoded side by
  side (docs/briefs/live-scale-slices.md L07; live-scale.md L07). L07 would have to undo a callback
  writer, and a full capture brings the peak back until L14's small queue (live-scale.md L14). Only
  the sink that takes a finished chunk is worth building now, not a re-callable publishing closure.
- **Claim:** persist::save dropping its own verify (step 4) must wait for B17, so saves are checked
  twice until then. **In the code:** B17's committed change to persist.rs touches only the version
  constants near line 620 and the message near 1465, not save at 782-803 (git diff df0dd45a...HEAD
  in the b17 worktree). F01 does not touch persist.rs. The edit at line 798 should merge cleanly, so
  steps 2 and 4 can land as one commit, with no interval of double checking.
- **Claim:** L01's edited live-scale.md already says that giver_across reads receipts; roundtrip.rs
  counts chunks, so update it in step 6. **In the code:** Two small errors. The correction is
  already in this tree, made by L04 (docs/briefs/live-scale.md, L07, 'Corrected 2026-12-24 (L04)';
  live-scale-slices.md:226). The count in roundtrip.rs:258 (4 + 4*4 + 46) is for a very small world
  whose sections all fit one chunk, so by the report's own rule it must NOT change. A changed count
  there would show a fault. culture.rs:564 and start.rs:442 do assert 235 and need the edit.

### Left out by the reader

- The check before publishing covers bytes, not loading. verify_all never decodes a section, so a
  faulty cut would be published as good. Only five autosaves are kept (engine.rs:78) and each
  success prunes (1246-1248), so after five such saves every good autosave is gone and nothing has
  complained. The kernel needs a test that LOADS worlds cut at many sizes, with edges forced inside
  one person's ties, places, positions and hearings. The slice should not land without it.
- A panic inside a save loses the running world. guarded catches it and contain_panic takes the
  world away (engine.rs:444-449, 2000-2030), then tries a crash save that would panic at the same
  place. The report gives 'panic near 565,000' for ties without saying this. The size check in step
  1 does not help, because it runs after encoding.
- Steps 1 to 3 alone do not let any larger world be saved. A world past the limit still cannot be
  saved after step 1; it only fails cleanly. section_chunks and a streaming publish would have no
  caller, just as stray_temp_files has none today. Records must not say 'saves in many chunks' until
  step 6 has written and loaded a save with several chunks.
- No real world needs the cut soon. The most people a start makes is 3,750, and births alone reach
  50,000 in about 185 years (docs/briefs/live-scale.md section 4). At 50,000 nothing measured passes
  1 GiB in a young world; history and polity do so after decades. The reasons to do it early are
  that each new saved section adds to the work, and that worlds are to run for ever. Under breadth
  first, keep it small.
- A single polity's table cannot be cut at a record's edge. Each law keeps a stance for everyone who
  took part (agents.rs:1703-1719), and live-scale.md section 4 says no law is ever removed. The
  report names this under risks, but the builder's note does not. In a town of 10,000 that runs for
  ever, one record outgrows the 64 MiB target whatever L03 does. Say so, and give it to L10 or L14.
- A rule is needed for one record larger than the target: write it alone in its chunk and refuse
  only at the hard limit. Without it a builder may loop or cut inside a table.
- The tests' digest comparisons and the bench print one line a chunk (bench_village.rs:318-328), and
  tests such as roundtrip.rs:151 take the first chunk of a tag. That is fine for small worlds. For a
  bench of 10,000, comparisons with older digest files will no longer line up in receipts and ties.
  State it once in the plan.
- Not checked by me: nothing was built or run; the wrapping of FlatBuffers offsets; the verifier's
  apparent size by section; verifying through the temp handle on Windows; bodies of the readers for
  contagion, factions, relations and traffic; ADR-0002 beyond its lines on chunks and pruning. The
  two prep briefs were searched for saves, not read through.

### Stale in the spec

- Spec: the split is runs of row order, and digests change once with the layout. Code: people and
  households are saved by id (agents.rs sorted_people 5736, encode_people 5742) and rows holds the
  order. Neither change is needed.
- Spec: cut people, households, ties, receipts, opinion, places and history first. Missing: word and
  polity. In one village of about 150-166 at year 6 they were 1,331 KB (about 8 KB a person) and 906
  KB (about 5.5 KB a person, growing 120-208 KB a year).
- live-scale.md: at 50,000 people the first section over 1 GiB is history after some 37 years. If
  that village's rate held, polity would pass it after some 16-28 years. Weak evidence: one village.
  In another world 783 people at year 3 had both sections under 224 KB.
- The '2 GB limit' is not a clean refusal. FlatBuffers 25.12.19 builder.rs ensure_capacity (about
  756) asserts on one request's size, not the running total. A section of many tables can pass 2 GiB
  with no panic there, and its signed 32-bit offsets then wrap. One struct vector over 2 GiB (ties)
  does panic.
- Spec: delete a file that fails its check, and prune after a failure too. Checking before the
  rename is simpler and makes most of that unnecessary.
- Belief behind L07 that no rule reads receipts: false. giver_across
  (civ-agents/src/population/ferry.rs:670) reads the last day's receipts. L01's edited live-scale.md
  already says so.
- Save numbers: current is 235; B17's branch takes 236. The spec's wait on B18 is past, as B18
  landed as 235.
- Spec's file list names civ-core/src/ids.rs and tce_save.fbs. Neither needs changing for the rest
  of L03.
- The task's path kernel/crates/commons-persist does not exist; the crate is
  commons/crates/commons-persist.
- ADR-0002 says every chunk stays within about 1-16 MiB. Only rasters are cut; receipts were one
  chunk of 247 MB at 20,000 people.
- True as written: the 1 GiB limit is checked only after publishing (persist.rs save 782-803; the
  limits are enforced only in reader.rs); failed autosaves are not pruned (engine.rs autosave
  1231-1264); the whole save runs on the engine thread; each non-raster section is one chunk
  (persist.rs single_chunk 1483).

### Steps (as the reader had them)

- 1. commons, now: add_chunk checks raw length and chunk count; publish_file checks all sections
  before making the temp file; a variant takes Limits so tests can use small ones.
- 2. commons, now: verify the temp file through its open handle before persist_noclobber; a failure
  drops it. Until step 4 the kernel verifies twice (about 0.6 s CPU at 20,000 people), so land 2 and
  4 close together.
- 3. commons, now: section_chunks(tag) lists a section's chunks and refuses gaps without decoding; a
  streaming publish whose closure can be called again, since publish_with_level retries up to 8
  times on AlreadyExists; stray temp files removed by age (stray_temp_files is called only from
  tests today).
- 4. After B17: persist::save drops its own verify and relies on step 2. Add a kernel test with a
  small limit.
- 5. After B17 and F01: new persist/chunks.rs. Readers of receipts, ties, places, people, houses,
  opinion, history, word and polity accept many chunks. No save number and no byte changes. Refuse a
  person repeated across chunks and dictionaries that differ between chunks. The chronicle must stay
  in order.
- 6. The writers cut, in the same commit as the new save number, its SCHEMA_V constant, the version
  match, the message and the module table that says '1 each'. A hidden encode_sections_cut(sim,
  target) serves the tests.
- 7. Encoders hand each chunk to the writer as it closes, so a save holds one chunk rather than
  every section.
- 8. After L01: engine.rs clears strays after a failed save, and never prunes the newest good save.
  install and shutdown stop dropping a world whose save failed (install calls preserve_current, then
  replaces the world whether or not it worked): refuse the switch, or say plainly that the world
  will be lost.
- 9. Records: PROJECT_PLAN sections 7 and 9, live-scale.md, live-scale-slices.md and a note in
  ADR-0002.
- Deepen later: cut by settlement; encode terrain once (about 168 MB on a 4,096 map at every save);
  encode chunks side by side; keep fewer receipts (L07, after giver_across has its own field); cut
  inside one polity or fold its old laws (L10); verify in one pass; cut events and wear.

### Touchpoints

- commons/crates/commons-persist/src/writer.rs: SnapshotWriter::add_chunk,
  publish_file (about 209)
- commons/crates/commons-persist/src/reader.rs: validate_layout, read_section,
  read_chunk; new section_chunks
- commons/crates/commons-persist/src/generations.rs: publish, publish_with_level,
  prune, stray_temp_files
- commons/crates/commons-persist/src/format.rs: Limits::default (max chunk 1 GiB,
  max_chunks 1<<20), read only
- commons/crates/commons-persist/tests/container.rs
- kernel/crates/civ-sim/src/persist.rs: module doc, version constants, save 782,
  encode_sections 806, load 825, finish 1195, section_root about 1435, check_compatible 1455,
  single_chunk 1483
- kernel/crates/civ-sim/src/persist/chunks.rs: new
- kernel/crates/civ-sim/src/persist/agents.rs, encode/decode pairs: polities
  1688/2922, ties 4677/4738, people 5742/5962, households 6543/6722, history 8418/8552, receipts
  8728/8834, opinion 10772/10811, word 10859/10969, places 11842/12405; callers encode 245 and
  decode 762
- kernel/crates/civ-schema/src/lib.rs: SAVE_SCHEMA_VERSION, step 6 only
- kernel/crates/civ-host/src/engine.rs: save_manual 929, install 1092, autosave
  1231, run-ahead autosave 1946, contain_panic about 2000, shutdown; step 8 only
- kernel/crates/civ-host/src/session.rs: is_newest_in_folder counts unreadable
  files as newest; find_recovery skips them
- Tests: kernel/crates/civ-sim/tests/roundtrip.rs (exact chunk count),
  going_on_alike.rs, old_saves.rs, culture.rs and start.rs (they assert the current save number)

### Risks

- First failure on the way to a million: receipts, one chunk at 12.35 KB a person, pass 1 GiB near
  85,000-87,000 Detailed people. The file is published, then refused, kept and never pruned, and the
  save is tried again each month or interval. The world can no longer be saved.
- Next failures, extrapolated: receipts pass 2 GiB near 174,000 people, where offsets wrap; ties
  pass 1 GiB near 282,000 in towns of 10,000 or 990,000 in places of 2,000, and panic near 565,000
  in towns; places pass 1 GiB at about 640,000-1,050,000, opinion near 817,000, houses near 1.05
  million.
- L03 does not shorten the pause. The bench gave 2,281 ms CPU for a save at 20,000 people (encode
  928, compress 788, write 26, check 593; 2,326 ms wall; file 95.9 MB, 373.9 MB decoded). Scaled up,
  that is about 115-190 s at a million, all on the engine thread. Shortening it is L07's job.
- Memory: a save took a 20,000 world from 1,355 to 2,020 MB. At a million all sections together
  would decode to about 18.7 GB, so before step 7 lands a million-person save may still run out of
  memory.
- Those bench runs were mostly on a loaded machine, and the live bench's full runs are still to do.
- Silent overwrites: decode_history and decode_receipts let a later entry replace an earlier one, so
  a faulty cut would lose data unless duplicates are refused.
- Scalars and short lists belong only in the last chunk. Reading them from the first gives defaults
  and no error.
- In polities, answers refer to providers by index, so those two lists must share a chunk. A single
  polity's table can still outgrow a chunk.
- The FlatBuffers verifier counts shared vtables again (section_root leaves max_apparent_size at
  1<<31), so a section of small wide tables may be refused on load after passing the container
  check. Small chunks avoid it.
- Merge clashes with B17, F01 and B06 in agents.rs, persist.rs and civ-schema/src/lib.rs, and with
  L01 in engine.rs.
- Removing strays could delete another live writer's temp file, so remove by age only.

### Proofs

- commons: with small Limits, publishing an over-size chunk is refused and the folder stays empty.
  Today it is published.
- commons: a byte flipped between write and check (unit-test hook), ten times over, leaves no save
  and no temp file. Today a generation file remains.
- commons: a stray temp file older than the age limit is removed and a fresh one is kept. Today both
  stay.
- kernel: one world cut into 1, 7 and many chunks loads to equal section digests and lives on alike
  for thirty days, including household-resolved after a household was replaced. Today it is refused
  with 'has 7 chunks, expected 1'.
- kernel: a person repeated in two chunks, or a dictionary that differs between chunks, is refused.
  Today a repeated receipts or history entry overwrites in silence.
- kernel guard: a world whose sections each fit one chunk gives section bytes equal to the build
  before, except meta.
- kernel guard: every older save in old_saves.rs, roundtrip.rs and going_on_alike.rs still loads,
  the real schema-219 file included.
- host: after repeated failed saves the last good autosave is still there and loads, and switching
  worlds does not silently drop the unsaved one. Today install replaces it.
- bench: after step 7, the peak memory added by a save at 20,000 people is well under today's 665
  MB.

### Not checked

- Nothing was built, run or tested.
- All figures above 20,000 people are extrapolated from bench output files, not measured. The
  per-person sizes of word and polity in large, aged worlds are unknown.
- How far the FlatBuffers verifier's apparent size exceeds the real size, section by section:
  arithmetic only, and only for receipts.
- Most of the bodies of encode_places, encode_polities and decode_word. The nine sections' lists and
  scalars must be listed again when step 5 is built.
- The bodies of old_saves.rs and roundtrip.rs were read only in part.
- Verifying through the tempfile handle on Windows. Its source opens the file for reading and
  writing there; the behaviour was not tried.
- Users of commons-persist outside this repository.
- wave-b-prep.md and wave-c-prep.md were read in part and searched for save, persist and chunk, not
  read through.
- The builders' worktrees were read as they stood. They may have changed since, and B06 may yet take
  a save number.
