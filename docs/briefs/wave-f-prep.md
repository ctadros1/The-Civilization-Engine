# B11, B23, L07 with L10, and L11 with L15, L12 and L05a, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (ff0f2078 to 1b4e2395): a reader for
each piece and a sceptic for each reader. Nothing was built or run. It goes on from wave-e-prep.md
and what-machines-cost.md; where they differ, this page is the later reading, and in each piece the
sceptic's verdict stands over the reader's. Hours, sizes and seconds are arithmetic from content
files, saved logs and small bench worlds unless it says otherwise. Line numbers will move as B17,
F01 and B06 land.

## B11. Works that hire, and gain

### The sceptic's verdict (stands over the rest)

The answer 'not ready as written, wait for B17, B05, B08 and B09' stands. Not raising the flat
number, and leaving standing posts for later, are right too. Rule (b) should not be built as
written. It is a weekly pool, it counts the backlog without the crew, it takes no account of whole
crews, and it opens a hole the 21 h cap now covers: many hands at one machine multiply its output,
by different laws in the two day modes. Its gate, 'a firm with a set machine', is also wrong, since
kilns, ovens, wheels and engines work from the owners' store.

I would choose (b2):
1. The works' day is counted in machine-shifts. Shifts wanted are the least of backlog / (one
  shift's output), inputs, pay for a full crew, and machines held x days to the next review.
2. Hours posted are whole shifts x crew x shift length. best_job stops taking hands for a day once
  machines x crew are engaged. That can be counted from people already bound for the works, without
  a new save field, but use a tally by firm and not a scan of everyone.
3. Output is held to the machine's hours by one rule in both modes.
4. The gate is 'its way uses a fixed machine, the works' or its owners'. Hand-tool workshops keep 21
  h.

Showing the watcher which limit bound is a good idea; keep it.

Order I would use:
- A, straight after B17: machine-hours and wear counted once per shift in both modes, and the crew
  put into wage, backlog and the works' cost. These are faults in code that exists, and lived worlds
  should not move because none sets a crew machine.
- B: set crew machines stay. Move only those.
- C: no pay without inputs AND a crew.
- D, after B05 and B08: lines, with bar's demand carried back to pig iron, and owners able to work
  at them.
- E: rule (b2).
- F: a further machine out of the gain, by the needs-a-year rule. Without this, do not call the
  slice 'works that gain'.
- G: price and wage steps, on the mended cost.
- Drop the year-at-a-loss rule from the first version. Keep the idle close, and add a memory of the
  last closing so owners do not reopen next day. Add the loss rule only if a reading shows works
  that sell and still lose.

One wage a firm can stay for now if the page says so: a furnace and hammer works then alternates
stages by week. Two stages at once needs an added save table, so 'save nothing new' holds only for
that coarse version.

The readings and the order-book test can start now. The test should use crew hours and a 10 h shift
for crew machines.

Not checked: nothing was built or run. I read B17 at 855621df, marked WIP. I did not trace how a
hammer is wanted in a lived household to the end, how a bell shift is lived in a household-resolved
day, or the web side.

### What the reader had wrong

- 'Machines are sold' is shut: can_offer (market.rs:261) never lets a fixed tool be offered. **In
  the code:** True for a household's own offers, false for a workshop's line. review_firm takes its
  stock straight from f.lines with no can_offer test (civ-agents/src/population/firm.rs:821-835) and
  passes it to post_terms, which bars fixed tools only as payment (population/market.rs:1422).
  for_sale lists every tool, fixed or not (market.rs:3657). Unmet demand is recorded for fixed tools
  too (market.rs:1185-1200). The buyer's tool branch tests need and units, not `fixed` or weight
  (market.rs, best_deal_among). So by the code a household can found a works whose line is a kiln,
  an oven or a water wheel, and sell it. What is shut is selling a machine that is not a line. I
  read this and did not run it. It also means a machine on the stock shelf and a machine in use are
  the same `stores` entry: station_for (firm.rs:113-127) counts a wheel made for sale as the works'
  own station and wears it. Commit 1 must decide this.
- The ask is own cost + 25 %, so a cheaper way passes its whole gain to buyers; an ask 'never under
  its own cost + margin' is a safe floor. **In the code:** The cost behind the ask is not the works'
  cost. review_firm and plan_wage_for price from own_costs_of(household) (firm.rs:978 and
  post_terms' `costs`). value::own_costs uses work = unit_h / speed with no crew, no session hours
  or session fuel, and never asks whether the machine is held (value.rs:205-250; `r.unit_h / speed`
  at :222). way_h multiplies by crew (value.rs, `work * at.crew`). So a household that only KNOWS
  the furnace way and has a site prices bar as though it held the furnace, at a quarter of its
  labour, and a real furnace works would sell below cost. wave-c-prep.md:1120 and :1236 already say
  own_costs leaves out crew. Commit 8's floor, commit 7's wage cap and commit 9's loss test all rest
  on this figure. It must be mended first, for works.
- Wages 'may rise to all an hour adds', so hired work always pays the workshop; and the backlog in
  hours can be the first limit as it stands. **In the code:** For a crew machine both are wrong by
  the crew's size. adds = (ask - inputs) / recipe.unit_h (firm.rs:984) is value per MACHINE-hour,
  yet hour_h is paid to every hand: four at a furnace can be paid up to four times what the hour
  adds. The hours posted are wanted x unit_h (firm.rs:1033), without x crew, so the backlog is 2 to
  4 times too small. That unit_h is clock time of the whole crew is shown by run_held_crews dividing
  minutes by crew (firm.rs:416), by way_h, and by B17's `unit_h * crew_of` in drive_pays. The
  scout's own 5.2 h/kg multiplies by crew, so its figures and the code disagree and it did not say
  so.
- Rule (b), 'places at the set machines x the daylight shift', bounds the hands at a machine. **In
  the code:** It caps a weekly pool, not who comes on a day. `hours` and `taken` are one weekly
  counter (take_work, firm.rs near :1342); all of it can be taken on the first morning. Production
  does not limit it either. In a detailed day each hand's ending session makes the FULL session's
  units if at least `crew` people are still at it (firm.rs:437-470, :540-556; hired_work calls
  firm_make once a hand, :1372). So N hands at one furnace of four run it N-3 times over. In a
  household-resolved day they run it summed minutes / 4 times (firm.rs:416): 28 hands give 25 shifts
  of iron in one mode and 7 in the other, from one furnace. With a 21 h cap this is hidden; lifting
  the cap exposes it. No step or proof covers it.
- A session is at most 180 minutes, so a 'hand' is about 21 h a week. **In the code:** Not at a
  works with a bell, which is every crew machine. decide.rs:2088 applies max_minutes only when there
  is no bell; :2098 lets the hand stay to the shift's end. best_job uses the shift as the session
  (firm.rs:1177), and shift_h defaults to 10 (civ-content/src/people.rs:2234). A crew hand can work
  up to 10 h a day. So 'ten hands need over 5,000 families' is understated by about three times for
  iron works. It also shows a harder fact the scout missed: 21 h is 10 + 10 + 1, so hired hands
  alone can never fill one furnace shift (four hands, 40 h). They come, are paid, and it idles.
- Step 3: owners add the lines a machine serves ('pig iron, then bar') when that good is asked for,
  and set any machine such a line uses. **In the code:** No buyer asks for pig iron. plan_wage_for
  takes `wanted` from the settlement's unmet and sold of that very line (firm.rs:934) and returns
  None at zero, so the smelting stage never hires. Demand has to be carried back from bar through
  the recipe. Also a firm posts ONE wage for ONE activity (Firm.wage: Option<WageOffer>; plan_wage
  keeps the line with most hours, firm.rs:875-893), so a furnace and hammer works can hire for only
  one stage a week. And its owners would never work at it: best_make gives MakeWorth::Sale only when
  the output is a tool (population.rs:6972-6991), so every hand at bar or pig would have to be
  hired.
- Machines must be moved into the works; the weekly draw is what stops a works having them. **In the
  code:** Only for machines that want a crew. A workshop already works with its owners' tools at
  home: `ready` (firm.rs:942-951), best_job (:1152-1161) and firm_make's partition (:693-703) all
  fall back on them, and B17 gives it its owners' drives as well (drive.rs `yards`). Moving more
  does harm. A household's need of a tool counts only its own stores (population.rs:6174-6180), so
  an oven or kiln moved out may be wanted again. The village mill looks for the wheel in its owner's
  stores (mills.rs, nearest_mill). B17's turned_by reads hh.stores only (drive.rs:1072-1115), so an
  engine set in the works drops out of the household's costs and the ask jumps back to the hand
  price. Set only crew machines. For the same reason 'only a firm with a set machine' is the wrong
  gate: kiln, oven, wheel and engine works would keep 21 h for ever.
- Step 9: a year at a loss (costs above income + rise in stock), then close with a new cause, is how
  a losing works ends. **In the code:** With the scout's own steps it could hardly ever fire. Price
  is floored at cost + margin, the wage is capped below what the hour adds, idle pay is removed by
  step 2, and unsold stock counts as gain. Owners' hours are not in costs_h at all: `worked` adds to
  owner_h only (civ-agents/src/firm.rs, Books::worked). A works that stops selling still closes as
  Idle at 180 days (firm.rs:727), before twelve months pass. And closing does not stick: found_firm
  opens a new firm whenever no open one has the line (firm.rs:250-275), and nothing remembers the
  loss, so the owners may reopen next day, each time adding a firm kept for ever.

### Left out, and would sink it

- MACHINE-HOURS ARE NOT COUNTED. Nothing records how long a machine ran today, so output grows with
  the crowd round it, by a different law in each day mode. This comes before any lifting of the cap.
  Coarse mend: a day's run a machine at a works is the least of machines held x the shift and hands'
  minutes / crew, by one rule for both modes (run_held_crews already does half of it). Proof: eight
  and twenty-eight hands at one furnace make no more than its shift allows, in both modes.
- THE CREW IS MISSING FROM THE BOOKS. The wage (firm.rs:984), the backlog (:1033) and own_costs
  (value.rs:222) all leave it out. A test at crew 1 will pass and hide it. Test at crew 4: wages for
  a full shift must be less than the shift's bar less its inputs.
- NOTHING BUYS A SECOND MACHINE. Step 6 of the spec, spending the gain, is left to B08's rule and no
  commit in the scout's list does it. B08's worth is hours saved over a life for a household. B17's
  needs_a_year counts market sales, but only for drives. Under rule (b) a works therefore grows to
  its first machine's crew and stops, so 'a works of ten' can never appear. Either name the commit
  (needs_a_year for the works' line, against the hours its set machines already give) or say plainly
  that B11 does not deliver growth.
- WHO BUILDS THE FIRST CREW MACHINE is not shown. at_hand refuses crew machines at home
  (ways.rs:432-440) and best_make refuses to work them there (population.rs:7134).
  wave-c-prep.md:79-81 says no slice makes works of hammers. B11 step 3 only sets machines owners
  already hold. Before building, trace one hammer in the code from want to standing in the works; if
  that path is shut, every later step is proved only by scenes that hand the machine over.
- REOPENING. After a loss or idle close, the household must weigh its last books before founding the
  same line again, or the page will show a string of openings and closings.
- POWER AT THE WORKS ON THE PRESENT HEAD: a works has power only from an installation it owns
  (drive.rs:14-22), and lived installations are pushed with a household as owner (mills.rs:240).
  Works scenes give the wheel to the firm by hand (tests/works.rs, a_hammer_works). So before B17 no
  lived works can run a hammer or furnace. Write the scenes with the owners' installation, after
  B17.
- EVERY HAND WEARS THE MACHINE. firm_make calls wear_stations with that hand's hours each time
  (firm.rs:695-703), so in a detailed day a crew of four wears a furnace four times for one shift,
  and a session idle for want of a hand wears it too (tests/works.rs,
  a_works_machines_are_told_in_use...). In a household-resolved day the held run wears it once.
  Lives differ between modes and from the 20 years in what-machines-cost.md.
- Hours should be posted in whole crew-shifts. A remainder brings one or two hands who are paid to
  stand beside a cold furnace, and commit 2 (no inputs, no pay) does not catch that: the inputs are
  there, the crew is not.
- ANCHOR ARITHMETIC. post_terms multiplies its `anchors` by 1 + margin (market.rs, `stock_anchor(c *
  (1.0 + mp.margin)...`). Passing a rival's ask there gives a price a quarter ABOVE the rival, not a
  little under. Divide it out, or the under-pricing is built and does the opposite.
- COMMIT 1 ALONE CHANGES NOTHING, since nobody sets a machine. Record it as groundwork, not as works
  that keep machines.

### State (as the reader had it)

No, not as written. Two readings can start now, and two small firm.rs commits can go in as soon as
B17 lands. The rest must wait for B17, B05, B08 and B09. If it were built today, nearly every step
would change nothing in a lived world.

Why nothing would change:
- Only tools are ever founded as a line of work. `for_sale` (market.rs:3623) requires `d.tool`, and
  `best_make` gives a sale worth only in its tool branch (population.rs ~:6946-6967).
- `put_in_station` (population/firm.rs:173) and `Firm::add_line` (civ-agents/src/firm.rs:314) are
  called only by tests.
- `review_firm` (:716, draw at ~:775-800) sends home every good that is not a line or the wage
  reserve. A machine set in a works would leave at the next weekly review.
- The recorded NUDGE 'hired work is rare' (PROJECT_PLAN.md:18041) says that nine workshops in four
  three-year runs made about 17 tools, sold 8 and hired 27 hours in all.

State of the seven steps:
1. Any good with demand: absent. It belongs to B08 (selling) and B05 (wants).
2. Machines set and staying: the functions exist, but nobody calls them and the weekly draw undoes
  them.
3. Hours by backlog: the backlog and payroll limits exist, and the 21 h cap overrides them. Inputs,
  places at machines and willing people are not limits. The daylight shift exists only for crew
  ways.
4. Wages: they rise 5 % each 14 days while hours stay open. They never fall, and may rise to all an
  hour adds.
5. Price under the going price: absent. The ask is own cost + 25 %, so a cheaper way passes its
  whole gain to buyers.
6. Spending the gain: goods are drawn home. The machine-worth rule waits for B08. `weigh_borrowing`
  (credit.rs:118) lends food against a harvest only.
7. A losing works closes: absent. A firm closes only when idle 180 days, barred, without an owner,
  or in default on wages. `can_offer` (market.rs:261) forbids selling a fixed machine.

### Decision (as the reader had it)

What bounds the hands of a works once the flat 21 h goes?
(a) Raise the flat cap in early_farmers.toml. One number, but it hides the reason and pays idle
  hands.
(b) At each weekly review, take the least of: the backlog in hours; the inputs at hand beyond what
  the owners' home keeps; the payroll the store covers; and places at the set machines x the
  daylight shift. Save nothing new, and show which one was least. Keep 21 h for a firm with no set
  machine.
(c) Standing posts with named contracts, foremen and notice.

Recommended: (b). It costs one small sum a firm a week, needs no save number, and leaves firms with
no machine exactly as they are. Its 'least limit' is the reason the watcher should see. 'People
willing' needs no term: hours not taken already show it, and drive the wage. (c) goes on the
deepen-later list.

A second, smaller choice is the order. I recommend keeping B11 after B08 and B09, but landing
commits 1 and 2 early, since they mend faults in code that exists.

### Can start now (as the reader had them)

- A reading, no change to lives. `civ-host/src/arc.rs` already counts `workshop_hire_h` (:166). Add
  beside it open workshops by line, the most hands at once, hours open and taken, sales and stock,
  by settlement. Run it on default and late starts. It gives the 'before' figures, which are at
  present one old NUDGE.
- An order-book test in civ-content, in the style of what-machines-cost (K01). For each good a works
  could make: hours a unit by each way, units a family a year, families for one hand at 21 h a week,
  and families for ten hands. It touches no builder's file.
- Straight after B17 lands, without waiting for B05, B08 or B09: commits 1 and 2 below (machines
  stay in the works; no pay for work that cannot begin). They change population/firm.rs only.

### Stale in the spec (as the reader had them)

- 'put_in_station :173, add_line :314' reads as one file. `add_line` is in
  civ-agents/src/firm.rs:314, not population/firm.rs.
- 'Hiring (:905-1003)' is now `plan_wage` :875 and `plan_wage_for` :896 to ~:1066. The one-owner
  lines (:265-272) and `max_hire_hours = 21.0` (early_farmers.toml:420) are right.
- 'Machines are set in the works and stay there' is not true of the code: the weekly draw takes any
  fixed tool home. The existing station tests set machines directly, and none I read asserts that a
  station outlives a review.
- 'The hours are the least of the work wanted, the cap and pay' is right but incomplete: inputs are
  never checked, and hired hands are paid even when nothing could be made.
- 'Borrowing through existing credit.rs' is wrong: it lends food against a harvest, only to a
  household with fields. Wages owed (`owe_wages` :540) are the only firm debt.
- 'Machines are sold' is shut: `can_offer` (market.rs:261) never lets a fixed tool be offered. On
  closing, machines go home to the owners.
- 'Save: posts, price and wage state' is probably not needed. `FirmState` (tce_save.fbs:1117)
  already saves offers, wage, hours open and taken, bell, shift, batches and months. A new Exit code
  needs only an appended value, but older builds will refuse a save that holds it.
- 'Waits for B08, B09' leaves out B17 (holds firm.rs, drive.rs, market.rs and save 236) and B05
  (wants, worth.rs, price limits). B12 is needed for sales to other settlements in
  household-resolved time.
- The files list omits civ-agents/src/firm.rs, population/ways.rs, make.rs, population/drive.rs,
  population/resolution.rs, and new tests.
- The proof scene, 'a weaving works', has no yarn, cloth or loom in content yet: they come with B05
  and B07. An iron works by hammer can be tested sooner, since its recipes and test helpers exist
  (civ-sim/tests/works.rs).
- 'Hands per machine' as a limit exists only as `crew`, the fewest hands needed to run. Nothing says
  how many a machine can take: one hand tool serves any number of hands today.
- A hall (B21) is not needed first: the workshop program already gives up to its largest number of
  places, and more hands than places are not refused.

### Steps (as the reader had them)

- 0. NOW. Readings and the order-book test (see startable_now). Lives unchanged.
- 1. AFTER B17. Set machines stay. `review_firm`'s draw passes over fixed tools; closing still takes
  them home. Digests exact in lived worlds, since nobody sets one there.
- 2. AFTER B17. No pay for work that cannot begin. Before posting, count units the works' stock and
  the owners' stores allow, beyond food, seed and hearth fuel kept back. `firm_make` honours the
  same keep. A hand who finds nothing to do goes home unpaid and the hours close. A declared change;
  expect it to be small.
- 3. AFTER B05 and B08. Lines. A household whose works holds or can hold a machine adds the lines it
  serves (pig iron, then bar) when that good is asked for. Owners who hold a machine such a line
  uses set it there. Use B08's worth rule; add no second one.
- 4. Inputs for the backlog, not only workshop fuel (`Holding.works`, market.rs:1032), join what the
  owners keep and buy, up to the next review and only as far as they can pay.
- 5. The hour rule (b), as one pure function with a unit test a limit. Machines without a named crew
  take one hand each; crew machines take `crew`. Applied only to a firm with a set machine.
- 6. The payroll good is wanted. A works that pays in grain or money accepts that good for what it
  sells, up to its payroll to the next review, even when the owners' home is full (`post_terms`,
  market.rs:1404).
- 7. Wages both ways. Up as now while hours stay open; down by a smaller step when all hours went at
  once. Never below the starting share, and never above what leaves the owners a stated part.
- 8. Price. A works whose way costs less than the best other seller's ask, or the old way's cost,
  asks a little under that, and never under its own cost + margin. When a rival asks less, it
  follows. Use `post_terms`' existing `anchors` argument. The wage reckons from the real ask.
- 9. A losing works. Over twelve full months of its own statements, costs above income + the rise in
  stock: post no hours. A further stated time without recovery: close, with a new cause appended
  after 4. Machines go home; selling them stays on the later list.
- 10. Pages: hands lately, hours open and taken, the limit that bound, gain over the year, why it
  closed. The receipt of a hired day names the works, the pay and why it was chosen.
- 11. Scenes in both day modes, paired dashboards from the default and a late start, records, NUDGE
  entries (under-price share, wage steps, months at a loss).
- DEEPEN LATER: loans for works; selling machines; contracts and foremen; night shifts by lamp;
  moving house for work; orders by letter; price wars; shares (B24).

### Touchpoints (as the reader had them)

- civ-agents/src/population/firm.rs: `review_firm` :716 (draw ~:775-800), `plan_wage_for` :896 to
  ~:1066 (hours ~:1033-1035, shift ~:1038-1052), `best_job` :1070, `hired_work` :1355, `firm_make`
  :500, `close_firm` :1513, `put_in_station` :173. B17 edits this file (83 lines): start from its
  landed form.
- civ-agents/src/firm.rs: `Exit` :19-50 (append code 5 and its words, and `ALL`), `add_line` :314,
  monthly `Statement` for the year's loss.
- civ-agents/src/population/market.rs: `post_terms` :1404 and `reviewed_ask` :237 (price, accepted
  goods); `holding_with` :847 with `Holding.works` :1032 (inputs kept and bought); `for_sale` :3623
  (B08 widens it, B11 calls it); unmet demand ~:1169-1202 (B05 and B08 widen it).
- civ-agents/src/population.rs: `best_make` ~:6818 on, `NewFirm` founding ~:7649-7662,
  `review_offers` called at :11436 (midnight, both day modes).
- civ-agents/src/population/drive.rs on B17: the year's-orders pattern (`needs_a_year` ~:1048,
  `drive_pays`) is the one to copy for a machine's worth, if B08 has not already.
- civ-agents/src/population/resolution.rs ~:105-175: Hire, Make, Trade and Ask are shared; Hire and
  Trade are once a day; Fetch and Carry are not taken. No edit expected, but it bounds what a skip
  can show.
- civ-agents/src/population/knowledge.rs :262-274: a hired hand learns from a knower in the owners'
  household. This already answers 'who knows the way'; leave it.
- content/core/people/early_farmers.toml [firm] :405-420 and civ-content/src/people.rs :2216-2236:
  the new shares, each with a default that keeps older profiles alike. Content API: the next free
  number at landing (248 now; B17 takes 249 on landing).
- civ-sim/src/persist/agents.rs :10131 (Exit code read) and tce_save.fbs :1117-1160: confirm no
  field is needed.
- civ-sim/src/frames/facts.rs :339 on (firm rows) and civ-host/src/arc.rs :160-166, :380 (readings).
- civ-sim/tests/works.rs: helpers `a_hammer_works`, `ask_for_iron`, `teach_iron` to build on. New
  scenes in a new file registered in tests/scenes.rs.

### Risks (as the reader had them)

- DEMAND IS THE REAL LIMIT. K01's 37 families for a furnace and 30 for a hammer are where the
  machine pays for itself, not where it gives work. At 0.4 kg of new iron a family a year, 37
  families are ~15 kg, about 80 hours a year for the whole crew. Ten hands at 21 h a week (~10,900
  h) would need ~2,100 kg, over 5,000 families (my arithmetic, 5.2 h/kg).
- So an iron works lives on orders for machines: 60 kg for a hammer, 200 for a furnace, 5,000 for a
  rolling mill, which is ~26,000 h or some 24 hands for a year. That needs B08's posted demand for
  parts. Cloth is the family good that could fill a works: at ~242 h a hand-spun garment
  (wave-b-prep.md), few families keep one hand busy.
- ONE PLACE IS TOO SMALL. 37 families are ~163 people and a village is ~23 households. Buyers from
  elsewhere already count in the works' `sold` (`settle_trade`, market.rs:2160), but they carry at
  most 20 kg on foot within a 120-minute walk, and not at all in household-resolved days. Trade
  between places in skipped time is B12.
- FOOD FOR HANDS. Ten hands at half of value added cost ~4,000 kg of grain a year, ~77 kg a week. By
  wave-e-prep.md average farms can spare about 70 days of their own food. Without B09 the payroll
  limit binds at a few hands, and paid work at harvest may bring hunger. Hunger rows decide.
- The works burning its owners' hearth fuel or eating their grain: `firm_make` keeps back only seed
  today.
- TOOL SUPPLY: hands need no tool of their own, since one tool of the owners' serves any number.
  Works without a set machine must keep the 21 h cap, or that gap lets one sickle-maker's stone
  employ a village.
- DAYLIGHT AND HOURS A HAND: a session is at most 180 minutes, by day, and once a day in
  household-resolved time. A 'hand' is about 21 h a week, not a full week.
- SPEED: `best_job` goes over every firm, while `working_for`, `crewed` and `at_work_for` scan every
  person at each session. Tolerable with few workshops, not at 50,000 people with busy ones. Use the
  firms-by-place index L06 plans, and add no new scan.
- FOR EVER: firms are never removed from memory (no `firms.retain` or remove anywhere) and each
  keeps a statement for every month of its life. More works opening and closing makes this grow
  without end. Agree with the live-scale owner.
- PRICE: with no rival to follow, an ask set from 'the going price' could follow its own last price
  up or down. Anchor on other sellers or the old way only, never on itself.
- CLASHES: B05, B08 and B17 all edit the same functions in market.rs and population.rs. One owner at
  a time.
- NO FACTORY PROMISED: a default world may never grow a works of ten. Report it, and log one NUDGE
  pass; do not tune until one appears.

### Proofs (as the reader had them)

- A furnace set in a works is still there after its owners' next review day. It would fail today:
  the draw takes it home. Its closing still brings it home.
- A works with orders and no ore posts no hours and pays nobody. It would fail today.
- Making for the works never takes the owners' hearth fuel or food below what the home keeps. It
  would fail today, since only seed is kept.
- Hours: one unit test for each limit (backlog, inputs, payroll, places x daylight), each binding in
  turn, with the page naming it. A crew-4 furnace with orders and pay for them posts more than 21 h;
  today never.
- Wage: rises while hours stay open; falls after a review in which all went; never leaves the owners
  nothing.
- Price: a works with a cheaper way asks more than its cost + margin and less than its rival; once
  the rival knows the way both come down. Today it asks cost + margin at once. Alone, its ask does
  not drift over a year.
- A works that pays in grain takes grain for bar though its owners' granary is full. It would fail
  today.
- A works losing for twelve months posts nothing, then closes with the new cause, and its hands are
  free. Today it lives as long as it sells one thing in 180 days.
- Growing and shrinking: an iron works in the scene hires more in the weeks after orders for a
  machine arrive and none after they stop. Run it in detailed and household-resolved days. A weaving
  works follows when B07 is in.
- Conservation: goods, money, wages paid and wages owed balance over the scene, in both modes.
- Digests: commits 0 and 1 exact. Every later commit exact in a world with no set machine and no new
  line, except commits 2, 6, 7 and 8 where they are declared to reach ordinary workshops: say by how
  much, or gate them on a set machine.
- An older save loads and lives on; saved in mid-shift and loaded, it continues alike, byte for
  byte.
- Paired dashboards, default and late start: hours hired, largest works, workshops opened and closed
  by cause, hunger, inequality, and cost a person-day at 1x. Zero is an answer to report.

### What held under attack

- The weekly draw does send a set machine home: everything that is not a line or the wage reserve is
  drawn (firm.rs:762-785, `kg.max(0.0)`). The station tests I read (firms.rs:878-915, 1135-1180) do
  not assert that a station outlives a review.
- put_in_station (firm.rs:173) and Firm::add_line (civ-agents/src/firm.rs:314) have callers only in
  tests: works.rs, firms.rs, residues.rs, steel.rs (grep over kernel).
- Hands are paid when nothing is made. best_job checks tools, never inputs (firm.rs:1140-1161);
  hired_work calls firm_make and then pays the time whatever came of it (firm.rs:1355-1460).
- Only tools are founded as a line for sale: for_sale requires d.tool (market.rs:3657), and
  MakeWorth::Sale sits only in the tool branch (population.rs:6989).
- firm_make keeps back seed only, not the owners' hearth fuel or food (firm.rs:557-612). B17 sets
  aside only what its engine will burn. The same is true of pay: what the works lacks is taken from
  the owners' whole store, not from beyond their keep (firm.rs:1391-1400).
- The flat cap is 21 h (early_farmers.toml:420, applied at firm.rs:1034), and wages only rise, 5 %
  each 14 days while more than half an hour stays open (firm.rs:988-1000).
- weigh_borrowing lends food (or seed) against a harvest, only to a household with a field
  (credit.rs:118 on). Wages owed are a firm's debt (credit.rs:540), and default closes it as Failure
  (credit.rs:655).
- Hire and Trade are shared but taken at most once a day in household-resolved days, and Fetch,
  Carry and Mill are not taken (population/resolution.rs:104-175).
- A hired hand may learn from any knower in the owners' household (knowledge.rs gate, the `hired`
  branch).
- Firms are never removed from the list: I found no retain, remove or drain on `firms`. Months are
  kept for a firm's life (civ-agents/src/firm.rs, Books.months), while entries are bounded.
- Demand is the real limit. The per-kilogram labour checks from content: pig 1.35 x 0.6 x 4 plus
  fining 1 x 2 is 5.24 h, so 37 families' 15 kg is about 80 hours a year.
- B17's diff to firm.rs is as described (powered sessions, place_filled, turns). It changes neither
  the draw, the wage, the hours nor the crew count.
- FirmState and WageOfferState hold what the scout says (tce_save.fbs:1117-1160), and an unknown
  exit code is refused on load (persist/agents.rs:10131). That is enough for one wage, not for two
  stages or a daily count of places.

### Not checked

- Nothing was built or run. Every hours, people, grain and hands figure beyond K01's own is my
  arithmetic from content values.
- How often default worlds open workshops or hire today. The only figure used is the recorded NUDGE
  from slice J; later dashboards were not read for it.
- B05, B08, B09, B12 and B21 as code: none exists. What they will bring is taken from the prep
  briefs and may change.
- B17 was read at 855621df, a commit marked WIP; its last form may differ.
- Whether every reader of a firm's hours and Exit (web pages, notables, chronicle) copes with a new
  cause and with hours above 21.
- Whether anything outside firm.rs relies on the weekly draw emptying the works.
- civ-sim/tests/firms.rs and works.rs were not read in full, so a test that depends on hands being
  paid for nothing, or on 21 h, may exist.
- Line numbers in population.rs may have moved a little: live-bench was merged into the branch after
  most of that reading. firm.rs, market.rs and credit.rs function lines were re-read at the current
  head, or are untouched by that merge.
- ADR-0006 and ADR-0033 beyond what the code quotes; wave-d-prep and mill-and-scale-prep beyond the
  parts that name firms.
- The web side, and the time cost of the all-people scans in `crewed` and `working_for`, which was
  not measured.

## B23. Vehicles chosen by worth; ships and flight

### The sceptic's verdict (stands over the rest)

Option B points the right way (unpowered first, harvest before engines, no flight, no farther
fields), but do not build it as listed. In today's worlds it would pass every scene and change
nothing, because nobody knows how to make a wheel, nobody fetches timber for a cart, and the 'better
cart' hardly pays.

I would choose a smaller B, in this order.
(1) Now: the mass fix alone. It is sound and independent.
(2) Now, reading only: sheaves by length of walk, share of fields a loaded handcart can reach, and
  the year the wheel is found on a B06 build.
(3) After B06 lands, and only if (2) shows a mean walk of about 5 minutes or more: carts carry the
  harvest. Use one figure for the household's carrying, up to a cart's day of work, from one derived
  cart travel field a settlement, read alike by choice, work, offers and wages.
(4) In the same slice: a cart wish formed at the weekly review apart from errands, with the timber
  counted and wanted. Without this, (3) has no carts to use.
(5) Then stop and read tonnes by cart.

Leave out for now: vehicle_worth.rs, replacement, the second hand cart and the plank boat. With one
cart kind there is nothing to choose between, and the second kind as specified would gain 2 to 3
hours a year. Build the choice when a second kind has a real buyer, which means a works or merchant
with hundreds of tonnes a year and a road at least 2 m wide; put it in plan_errand and reuse the
material pricing of trains.rs. Motors, lorry and car wait for that road, B08's fuel want, B25 and
B11. The road itself should sit with B24's public works, not here.

Flight: not now. Rockets: only inside B15's relay file.

What would go wrong with B as written: a circular choice function, a proof that already passes
today, a cached figure that breaks save and load, and a gate A that reads 'no spread' and gets
blamed on carts when the cause is the missing wheel.

### What the reader had wrong

- Step 3 (a held cart carries sheaves home) is startable now and is the version in which a better
  vehicle spreads; 'it moves every world that has a cart'. **In the code:** In default worlds there
  is no cart to hold, and the scout never says so. Making a handcart needs
  core:technique/wheel_and_axle (content/core/vehicle/handcart.toml:10). The founders' list does not
  contain it (content/core/people/early_farmers.toml:504-522) and neither does the only start file,
  which adds jointed_frame but not the wheel (content/core/start/kilns_and_copper.toml). The
  technique's own header says it is far, e50_h = 50000, and 'in practice comes from elsewhere, as
  the observer's introduction'; its `[answers]` is empty
  (content/core/technique/wheel_and_axle.toml:7-22). The plan says a world where nobody knows it
  lives as before (PROJECT_PLAN.md:4243). So steps 2 to 6 and the paired dashboards would land with
  no change and look fine. The missing prerequisite is B06: its running branch makes the wheel
  answer the hours of carry_sheaves, gather_wood and cut_poles, and sets find_scale = 6 (worktree
  b06, wheel_and_axle.toml:21-24, early_farmers.toml:541). The scout names B08, B11, B12 and B25 as
  waits, never B06 for this.
- Commit 2: vehicle_worth is called inside boat_it_could_make and cart_it_could_make to pick the
  best kind by the hours saved on the loads given. **In the code:** That is circular. plan_errand
  fixes the one kind before it looks at any trip (civ-agents/src/population/market.rs:3010 and
  :3013) and only then works out, report by report, what that one kind would save
  (market.rs:3158-3187, gain_h and cart_gain_h). boating.rs:1070-1115 is handed only the household
  and its stores, with no loads or trips. To choose by worth, plan_errand has to weigh every kind
  that could be made in its report loop, or carry a gain for each kind out in VehicleWish. That is
  work in market.rs, not one call from boating.rs. begin_boats also refuses anyone holding any cart
  or boat (boating.rs:1160-1164), so step 5 must change that gate too; the scout names only the one
  in could_make.
- Step 6: a hand cart no wider than 1.2 m with a larger load, and a plank boat, are 'the first proof
  that a better kind spreads'. **In the code:** They would spread to almost nobody. (1) Handling is
  the floor: 10 kg a minute at each end (handcart.toml, handling_kg_min) is 0.2 minutes a kilogram
  whatever the load. By my hand sum from civ-land/src/carting.rs:57-70, with about 2.4 t of sheaves
  a year on a field 10 minutes off by trail, a 300 kg cart of 60 kg tare saves 1.6 hours a year over
  the handcart, or 2.9 with wheels of C = 0.035. A handcart costs 46 hours over 8 years, about 6 a
  year, so a dearer cart is refused at ordinary walks. Only a trader with a full load every week at
  3 km gains more. (2) Hills: a person pulls at most 200 N and the route is asked for the full
  payload (market.rs:3348-3353). On trail (C = 0.05) a full handcart climbs at most about 5.7 %; a
  360 kg cart at most about 0.7 %, so it would find no way on ordinary trails. (3) A boat serves
  resale errands and crossings only, and no household-resolved day takes an errand
  (resolution.rs:149-160), so a plank boat changes nothing in large worlds.
- A cart saves roughly 40 hours a year on the harvest, and the harvest twin brings the same
  kilograms home 'in at most half the hours'. **In the code:** True only beyond a certain walk,
  which the scout does not state. On foot a 20 kg load costs 2 minutes of handling in all
  (early_farmers.toml:214; civ-land/src/fields.rs:125-130), 0.1 minutes a kilogram; the cart's
  handling is 0.2, twice as dear. My sums on level trail for 2.4 t of sheaves (my assumption): a
  loss at 1 minute's walk, 6 hours saved at 3 minutes, 12 at 5, 29 at 10, 45 at 15. 'Half the hours'
  begins at about 5 minutes; 40 hours needs a mean walk of 13 to 14. The mean walk to a field in
  lived worlds has not been read by the scout or by me. The two walks also start from different
  places: walk_to_field_min is kept from the settlement's hearth (population.rs:10030-10048), while
  a cart way starts at the household's own door, so comparing them mixes origins.
- Pure-worth proof: with 4,000 kg of iron held and loads worth 60 hours a year, a road engine is not
  begun, where today's labour-only test would begin it. **In the code:** Today's test does not begin
  it either. It is saves_h_year x life_years > labour_h (boating.rs:1160-1164; market.rs:1246-1253),
  and 60 x 20 = 1,200 is under the road engine's 2,500 (road_engine.toml, labour_h). As written the
  proof passes before the change. It needs loads worth more than 125 hours a year and fewer than
  about 2,000.
- Every place that takes the household's first made vehicle (market boat_way and cart_way, rounds,
  transit, giving_up) must be changed; keeping the old one breaks them. **In the code:** Rounds and
  giving_up already do not. round_cart takes the greatest payload first (rounds.rs:64-91). A move
  lists all made boats and carts and assigns them largest first (giving_up.rs:1744-1770, 1773-1800).
  transit.rs:58-68 takes the first with an engine, which is right for its purpose. The real
  first-made lookups are boat_way and cart_way (market.rs:3265 and :3281) and the fetch home
  (boating.rs:847-862, which takes the first that qualifies).
- Commit 3: reckon the cart's figure at the weekly review, keep it per field, 'no schema, no wire
  change', and a save in mid-harvest goes on alike. **In the code:** These conflict. A figure worked
  out on a past review day from that day's trails is state. After a load it would be worked out
  again from today's trails, and the loaded world would part from the unsaved one. The kernel's own
  pattern is a derived cache keyed to the ground as it stands and brought up to date before each
  reading, for exactly that reason (population.rs:3165-3245, sync_routes and walking_field_of;
  `homes: own!(Derived)` in ward.rs:47). So either follow that pattern, for instance one cart travel
  field a settlement on the same revision, or save the figure.
- One cart serves one carrier at a time, by the existing holds and out-with checks, while the wage
  hours offered equal the hours the work takes. **In the code:** The checks do not cover this and
  the two rules fight. Field work has no Haul step, so nothing marks the cart as out: the 'hauling'
  check looks only for Step::Haul (boating.rs:863-883), and an errand checks only that the cart
  stands at the door (market.rs:3459-3466). Holds are taken only for boats (take_boat_hold,
  boating.rs:523). Household-resolved days live members one after another, so 'at once' has no
  meaning there. And a single h_per_kg feeds the family's choice, the work done, the offer and the
  wage (reapers.rs:123, :198, :634, :994; population.rs:10081). If only one carrier may use the
  cart, that figure is wrong for the second. Coarse answer: let the figure hold for all of the
  household's carrying up to what one cart can move in a day, about 1.5 t of sheaves in 10 hours at
  10 minutes' walk by my sum, and on foot beyond that.
- Step 4: the wish for a cart counts last harvest's sheaves 'plus today's errand figure', in the
  same place. **In the code:** Cart wishes are made only inside plan_errand, which returns at once
  with no wish when the household has no reports of other markets, no Fetch activity, or no
  settlement with a market (market.rs:2944-2957), and pushes one only when an errand gains
  (market.rs:3227-3245). A village on its own, or one that hears no prices, would never want a cart
  for its harvest. The wish has to be formed in the review itself, apart from errands.

### Left out, and would sink it

- B06 is the true prerequisite of the unpowered part, and gate A will read 'no spread' for the wrong
  reason without it. First read, from `civ-host arc` on a B06 build, in which year anyone finds the
  wheel. If it is centuries, consider a second start file whose founders know it; that is
  vocabulary, not plot.
- Nobody goes and gets timber for a cart. could_make asks for 60 kg already in store on the review
  day (boating.rs:1070-1079) and shortfall.rs has no line about vehicles, so a household wanting a
  cart must happen to have timber left over. That alone can keep carts rare after the wheel is
  found. The scout gives only fuel a want. This belongs in B23a, in coordination with B08.
- Two readings must come before the work, not at gate A: the mean walk to a field weighted by
  sheaves, and the share of fields with a connected trail from the door that a full handcart can
  climb (about 5.7 % at most). If the mean walk is under about 5 minutes the whole slice is worth
  about 12 hours a year or less a family.
- Cost of the route search. cart_way builds the deck list each call and searches outward with no
  bound, so a field with no trail makes it walk the whole connected trail network before failing
  (carting.rs:287-304 and :511-556). A route for each field of each household each week in towns of
  2,000 to 10,000 is the wrong shape. One cart travel field a settlement, derived and shared as the
  walking field is, costs one search.
- Fields are worked at their centre, and the cart must find a cell it can go on within 40 m of it
  (DOOR_LEG_M). A 50 m field usually passes, a larger one may not. The twin scene should include one
  of each.
- Bulk: 150 kg of sheaves is mostly straw and would overfill a small handcart. Put it on the
  deepen-later list and state it beside the figure.
- If the cart shortens carry_sheaves, it also shortens the hours that B06 counts as the trouble the
  wheel answers. That is right, but the two dashboards must not be read together: land and read B06
  first.
- The vehicle pages and the arc report should show kilograms brought home by cart, not only carts
  held. A cart begun for errands and never used, which is what household-resolved worlds would have
  today, looks like progress and is none.
- Not checked: nothing was built or run. How many carts any saved world holds, real field walks and
  trail grades, the hill cost of the two walks, whether scenes that hand out materials break at the
  new weights, and B08's and B11's text were not read closely. The 2.4 t of sheaves a family is my
  assumption. Of the running branches I read only the lists of changed files and, for B06, two
  content files.

### State (as the reader had it)

NOT READY AS WRITTEN. Split it. A small first part (B23a: carts that carry the harvest, worth that
counts materials, replacement, the mass fix) can start before B12 and B25. Its replacement step can
sell nothing until B08. The motor part (B23b) must wait for a shared road at least 2 m wide, a want
for fuel (B08), B25, B11's works, and B12's later vehicle step. Built whole today, the slice would
add a rule, a lorry, a car, a powered boat and an aircraft that no lived world would choose.

WHEN WOULD ANYONE CHOOSE EACH, BY ITS OWN WEIGHING? (Hand sums from the content's figures, checked
against K01's table where it has one.)
- Distances. Generated hearths stand 3 to 6 km apart (PROJECT_PLAN.md about line 11792). More
  settlements add farther places, not nearer ones: by area alone 3, 10 and 80 places give a nearest
  neighbour about 4 to 5 km off. A map of 2,048 cells of 8 m is 16.4 km a side; the largest today,
  4,096 cells, is 32.8 km. Errands stop at 120 minutes each way (market.rs plan_errand): about 6 km
  off trail on foot, 7 km by a loaded handcart on a trail, 10 km on a laid way, 15 km by road
  engine.
- Handcart (150 kg): yes, and it should be common. At 3 km it carries a kilogram for about 0.011 to
  0.014 h, against 0.06 to 0.10 on foot. The kernel uses it only for resale errands, refuse rounds
  and moving house, never for the harvest, wood, ore or grain to the mill.
- Wagon on rails: only at a pit, as now. K01 has it pay from 42 families at 1 km and 56 at 3 km.
- Locomotive: almost never. trains.rs engine_reckoning gives up when a train takes no more than a
  hand-pushed wagon; a 2 t wagon already holds what one digging session wins, so only a grade can
  make a locomotive worth it.
- Road engine: at works prices (39,918 h over 20 years) against a handcart it needs roughly 780 t a
  year at 1 km (K01: 192 families), about 260 t at 3 km, about 80 t at 10 km. K01 says 282 families
  at 3 km where rails are also open. One family moves about 4 t a year, and one errand a week by
  handcart is at most 7.8 t. So only a works or a merchant hauling for many could want one, never a
  household.
- Lorry: the same buyer, sooner if it is lighter and faster. Loading is a floor: at 10 kg a minute,
  filling and emptying 4 t takes one person 13 hours, so speed soon stops mattering.
- Car: no. Nothing in the kernel gives riding for its own sake any worth, and a vehicle file cannot
  carry a served want.
- Powered boat: no. At 5 km it saves about 1.2 h a trip, some 60 h a year. A bigger unpowered plank
  boat is the useful step.
- Aircraft: no. The longest trip on the largest map is under 46 km, so it saves about an hour over a
  lorry on a road, needs a pilot, fuel and strips, and word already goes at once by telegraph.
- Fuel: coal is small beside loading (about 13 kg for a 3 km trip), but nobody goes to get any, so a
  held engine stands idle.

### Decision (as the reader had it)

CHOICE: how much of B23 to build, and when.
A. As specified: worth, motor vehicles, powered boat, air mode, riding to farther fields, all
  together after B12 and B25. Most of it would be chosen by nobody.
B. Coarse first (RECOMMENDED): fix the three weights; carts carry the harvest home; vehicles weighed
  by hours saved less fuel, upkeep and materials; a worse one replaced; one better unpowered cart
  and one plank boat; then a shared road between places; motors only after that. No flight.
C. Wait for B08, B11, B12 and B25, and build nothing now.
Why B: it is the smallest version in which a better vehicle spreads for a reason. The harvest is the
largest regular load a family has, it is lived in both day modes, and a cart saves roughly 40 hours
a year on it for about 40 hours of making and 60 kg of timber. It needs no engine, no fuel and no
new trip model, and it gives roads something to be laid for.

FLIGHT AND ROCKETS. Flight does not earn a place now. It goes on the deepen-later list, to be looked
at again if maps pass about 100 km, or if B12 carries something light and urgent that the telegraph
cannot (vaccine, a physician). A rocket should exist only as a part inside B15's relay file, where
it serves something (word); no vehicle mode and no code here.

SECOND, SMALL CHOICE: how to mend the three weights. Recommended: wagon timber 300 to 500 kg;
locomotive iron 3,000 to 5,000 kg (its pull of 9,810 N is a fifth of 5,000 kg's weight, so
lightening it would also cut its pull); road engine tare 6,000 down to 4,000 kg with pull cut from
9,000 to about 7,850 N. Raising the road engine's iron to 6,000 kg would be 1,000 kg a kW, outside
the test's 100 to 700.

### Can start now (as the reader had them)

- Step 1, the mass fix (content plus the K01 test). No kernel file, no schema.
- Step 2, the worth of a vehicle as a pure function in a new file, with unit tests, called only
  where two kinds could be made (digests equal).
- Step 3, a held cart carries sheaves home. One kernel function (population.rs:10052) and one view
  (farm.rs:492) decide it. It needs only a one-call agreement with whoever owns population.rs. The
  harvest is lived in both day modes.
- Reading only: count tonnes carried and trips by vehicle and by distance in worlds of 3, 10 and 30
  places, from the existing margins.carried_h and carried_kg plus one counter for errands.
- No running builder had changed boating.rs, vehicle.rs or way_works.rs when I looked. b17 has
  changed market.rs, wagons.rs and population.rs; b06 has changed population.rs.

### Stale in the spec (as the reader had them)

- `population/trade_step.rs` (B23's file list) does not exist. B12 now plans members' own trips as
  journeys in a new population/journeys.rs, on foot first, with vehicles a later step
  (wave-d-prep.md, B12).
- `content/later/vehicle/*.toml` does not exist. content/later holds only pack.toml, one invention
  file and skills, and an invention file cannot hold a vehicle.
- "Waits for B12, B25" is too coarse: the unpowered part needs neither. The motor part also needs
  B08's fuel want, B11's works and a road, none of which it names.
- Reason given: boating.rs:1085-1120 returns nothing if any cart is held, else the first by id with
  materials in store. STILL TRUE. But it is not the main reason a road engine is never used: it is
  2.0 m wide, a trail takes at most 1.2 m (carting.rs TRAIL_TREAD_M, Wheels::going), and the only 2
  m ways ever laid are one-cell passing places (way_works.rs). It could leave no door in a lived
  world, whoever chose it.
- "Hours a vehicle would save": the present test (boating.rs begin_boats 1143-1230, nobodys_vehicle
  981) sets hours saved over life against LABOUR only. Materials, fuel over life and upkeep are not
  counted, so a household already holding 4 t of iron would see a road engine as costing 2,500 h,
  not about 40,000.
- The hours saved are those of ONE best errand a week for resale (market.rs plan_errand, review
  about 1230-1252). Loads, trips and routes last year are not kept.
- plan_errand compares ways by share kept per unit and caps the errand's worth at one unit
  (`units.min(1.0)`), so a bigger load makes a trip no more attractive to the person deciding.
- "The 30-minute walk limit becomes 30 minutes by the means held": farm.max_walk_minutes is also
  read when towns are founded and spaced (found.rs:394, 605; founding.rs:187) and elsewhere.
  Changing it would push settlements apart. It must be a separate reach per household.
- "Fields may be farther" for riders: there is no private riding at all, only paid seats on a posted
  road line (transit.rs).
- "Add a powered boat": vehicle.rs refuses an engine on a boat.
- "Using B08's worth": B08 is not built.
- "An aircraft carries word": nothing carries word by vehicle; B12's journeys and B15's tell would.
- The moved lorry and car: nobody makes motor spirit (best_make never picks it), nothing asks for a
  vehicle's fuel (shortfall.rs asks only for a whole lamp's), only tools are sold, and a car cannot
  carry a served want.
- way_by_wheels (market.rs:3334) counts a motor cart only if the trip's fuel is ALREADY held, so a
  wish for one cannot start.
- K01's handcart figure (about 4,073 kg a family a year carried home) counts wood, timber and
  sheaves that the kernel always carries on foot, 20 kg at a time. The handcart's bar of one family
  is not what people in the kernel would find.
- "No family up to 10,000 gains" by a locomotive or road engine is right only at 1 km with rails
  open. The same document gives 282 families at 3 km for the road engine, and 192 at 1 km where no
  rails can be laid.
- The three weights are as the table says: wagon tare 500 of 300 kg timber, locomotive 5,000 of
  3,000 kg iron, road engine 6,000 of 4,000 kg iron. Asserted in civ-content/tests/later.rs
  HEAVIER_THAN_MADE (:1144-1148, :1309).
- "Both day modes": household-resolved days can MAKE a boat or cart but never use one for trade.
  resolution.rs lists Fetch, Visit, Carry, Mill and Move as not taken (:149-160) and drops any
  option with a paddle, cross, haul or handle step (:356-365).

### Steps (as the reader had them)

- 1. content+test: a vehicle weighs what it is made of. Wagon, locomotive and road engine as
  recommended; empty HEAVIER_THAN_MADE so the test holds for every vehicle; restate the HELD rows
  that move (the locomotive rises by about 18,000 h). Record in what-machines-cost.md that the
  engines get dearer. Only worlds with a wagon or engine can move.
- 2. kernel, digests equal: new population/vehicle_worth.rs, pure. Net hours a year = hours saved on
  the loads given - fuel at own cost - (labour + materials at own cost + upkeep) / life. It returns
  the best kind by that figure, ties by id. boat_it_could_make and cart_it_could_make call it only
  when two or more kinds could be made. With one kind, today's test stands.
- 3. kernel, moves worlds: a held cart carries sheaves home. population.rs carry_h_per_kg and
  farm.rs FarmView use the cheaper of on foot and by the held cart, where a cart way runs from the
  door to within the door leg of the field. Load, resistance and handling come from the vehicle.
  Reckon it once at the weekly review and keep it per field, never per decision. One cart serves one
  carrier at a time. Hired carriers read the same figure through reapers.rs. Paired dashboard.
- 4. kernel: the wish counts those loads. Hours saved = last harvest's sheaves by cart against on
  foot, plus today's errand figure. This is what gives carts a reason to spread. Count materials
  here too, and record that first-cart choices move.
- 5. kernel: replace. A household with a made cart or boat may want a better kind if its net gain
  over the one HELD is positive; when the new one is made the old is offered for sale if B08 allows,
  else kept. Every place that takes the household's first made vehicle (market boat_way and
  cart_way, rounds, transit, giving_up) asks one helper for the best one for the trip.
- 6. content/later/vehicle: a better hand-drawn cart no wider than 1.2 m (lighter wheels, larger
  load) and a plank boat, each with its technique file. No metal engine, no fuel. This is the first
  proof that a better kind spreads.
- 7. kernel: carts for wood, ore, clay and grain to the mill, one use a commit, each only if step
  3's reading shows it matters. Coordinate with B29 for mills and B05/B08 for materials.
- GATE A. Read worlds of 3, 10 and 30 places: carts held a hundred families, tonnes by cart, trips
  by distance. If carts do not spread, stop and find out why before any motor.
- 8. kernel: a road between two places as a shared work, by the pattern of build_way and public_way
  (way_works.rs:370), proposed when the hours lost on trips between them exceed its labour: about
  1,300 h to widen 3 km from 1.2 to 2.5 m, upkeep counted. If B24 takes roads, leave it there and
  wait.
- 9. kernel: a held vehicle wants its own fuel, through B08's fuel want, never the hearth's keep;
  and way_by_wheels weighs fuel it could get, not only fuel it holds.
- GATE B: B25, B11 and B12's vehicle step landed.
- 10. content/later: motor spirit (purpose material), the four-stroke engine, the lorry, judged by
  works and merchants on tonnes a year. Then the car, only if a served want or private riding
  exists.
- DEEPEN LATER: oxen and teams, handling gear, wear by use, spoilage on the way, the driver's wage,
  traffic, rail between places, larger ships and sail, powered boats, riding and the car, farther
  fields by means held, aircraft.

### Touchpoints (as the reader had them)

- /home/user/tce-mig/content/core/vehicle/{wagon,locomotive,road_engine}.toml: tare, material, pull
  (step 1)
- /home/user/tce-mig/kernel/crates/civ-content/tests/later.rs: HEAVIER_THAN_MADE :1144 and :1309,
  HELD rows :1395-1399, ENGINE_METAL_KG_KW, NEVER :52-101
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/boating.rs: could_make :1070,
  cart_it_could_make :1085, boat_it_could_make :701, nobodys_vehicle :981, begin_boats :1143,
  vehicle_fetch_facts :818, boat_facts about :1310; scene hook begin_vehicle_for_tests :1624
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/vehicle_worth.rs: new, pure (step 2)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population.rs: carry_h_per_kg :10052,
  carry_sheaves :10074, FarmView built about :5950 (one call each)
- /home/user/tce-mig/kernel/crates/civ-agents/src/farm.rs: FarmView.carry_kg, carry_h_per_kg :492,
  carry_urgency :501, best :525-544
- /home/user/tce-mig/kernel/crates/civ-land/src/fields.rs:125 CropParams::carry_h_per_kg (unchanged;
  the vehicle form sits beside it)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/reapers.rs :123, :198, :493, :634,
  :994: hired carrying and wages read the same figure, so they must move together
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/market.rs: review :1230-1252,
  plan_errand :2934-3231, way_by_wheels :3334, cart_way, boat_way
- /home/user/tce-mig/kernel/crates/civ-land/src/carting.rs: going :85, TRAIL_TREAD_M, DOOR_LEG_M
  (read, not changed)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/way_works.rs: lay_passing_place :258,
  public_way :370 (step 8)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/shortfall.rs, the whole-lamp fuel block
  (step 9, B08 owns it)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/{rounds,transit,giving_up}.rs: each
  assumes a household's first made vehicle (step 5)
- Web: nothing for steps 1 to 5. frames/vehicles.rs and web/src/vehicles.ts already show carts,
  boats, wagons and engines, whose they are and the goods aboard. A new kind in an existing mode
  needs no wire change.

### Risks (as the reader had them)

- Step 3 moves every world that has a cart: harvests come home faster, so wages, rot in the field
  and leisure change. It needs its own paired dashboard and its own commit.
- Cost at scale: a cart route search for each field for each household. Reckon at the review, keep
  it, and share it between homes at one door; never inside the decision loop.
- Trails: a cart goes only on worn trail, laid way or deck. Fields nobody walks to often have none,
  and wear halves in 120 days, so a cart may serve only some fields. Read how many before trusting
  the 40 hours a year.
- One vehicle in two places: errands, refuse rounds and sheaves would now share a cart. Use the
  existing holds and out-with checks, or allow one use a day.
- Ownership: population.rs is wanted by B08, B09, B11 and B17, market.rs by B08 and B17. Keep to one
  call in each.
- Counting materials makes early carts slightly dearer. If it slips into step 2, the default world's
  first cart moves and the digests-equal claim fails.
- Keeping the old vehicle after replacing it breaks code that takes the first made one; a lone old
  handcart could shadow the better cart.
- Heavier locomotives cost about 18,000 h more, so scenes that hand out just enough iron or timber
  for a wagon or engine may fail for want of material. Give them more; do not weaken them.
- A worn-out vehicle's material vanishes: boats.age returns what is spent and civ-sim/src/lib.rs
  drops it. For 5 t of iron that is a visible leak from the world's metal; worth its own small task.
- A road as a shared work can be voted for and never finished, or wear out unused. Weigh upkeep, and
  test that a road nobody uses is not proposed.
- If gate A shows no spread, the wish to go on and tune until lorries appear would be plot. Record
  it and stop.

### Proofs (as the reader had them)

- Mass: with HEAVIER_THAN_MADE empty, no vehicle weighs more than its material. Fails today for
  exactly three.
- Pure worth: with 4,000 kg of iron held and loads worth 60 h a year, a road engine is not begun.
  Today's labour-only test would begin it once hours x life pass 2,500.
- Choice: two kinds makeable, the second by id saves more, and the second is chosen. Fails today
  (first by id).
- One kind makeable: the same choice and the same digests as before step 2, in the default village
  and the ten60 world.
- Harvest twins: two like households, one with a cart and a trail to its field. The cart brings the
  same kilograms home in at most half the hours (margins.carried_h over carried_kg), grain and straw
  conserved, in a detailed day AND in a household-resolved day. Fails today: both take the same
  hours.
- No trail, no gain: the same scene with untrodden ground gives exactly the hours on foot.
- One cart, two carriers at once: only one gets its load.
- Replacement: a household with a handcart wants the better cart when it pays and does not when
  loads are small. Fails today (any cart held returns nothing). A household with two uses the better
  one.
- Hired carrying: the wage hours offered for a field equal the hours the work then takes, with and
  without a cart.
- Road: a 2 m vehicle has no way between two hearths before the road and has one after; the road is
  not proposed where the hours lost are below its labour.
- Fuel: a household with a motor cart and no coal goes and gets some, and leaves the hearth's keep
  alone.
- Save and load in the middle of a carting day goes on alike.
- Reading, not a pass mark: carts for each hundred families, tonnes by cart and trips by distance at
  3, 10 and 30 places, before and after.

### What held under attack

- The three weights: wagon 500 of 300 kg timber, locomotive 5,000 of 3,000 kg iron, road engine
  6,000 of 4,000 kg iron (content/core/vehicle/*.toml), named in HEAVIER_THAN_MADE
  (civ-content/tests/later.rs:1144-1148) and asserted at :1309-1311. The proposed cures pass the
  metal range: locomotive 5,000/7.5 = 667 kg a kW, road engine unchanged at 667, while 6,000 kg of
  iron would be 1,000. Pull 0.2 x 4,000 x 9.81 = 7,848 N. The locomotive's ground-up hours rise by
  about 60 %, past the 1.5 slip, so its HELD row must be restated.
- Nobody chooses a locomotive or road engine at the distances that occur. My sums agree: about 770 t
  a year at 1 km, 250 t at 3 km and 75 t at 10 km against a handcart, with K01's 192 and 282
  families as quoted; one errand a week is at most 7.8 t.
- A 2.0 m vehicle cannot use a trail (TRAIL_TREAD_M 1.2, civ-land/src/carting.rs:22-25, 85-104).
  Household approaches are laid from the trail and only one-cell passing places reach 2.0 m
  (way_works.rs:256-283; temperate_valley.toml:630), so in lived worlds no road engine, lorry or car
  leaves a door.
- The first-by-id choice and 'nothing if any cart is held' (boating.rs:701-712, 1085-1120). For
  boats and carts, materials are left out of the sum (boating.rs:1160-1164). A pattern that counts
  them exists and should be reused: labour + material x own cost, with coal, at trains.rs:1141-1163
  and wagons.rs:502.
- plan_errand judges ways by share kept a unit and caps the errand's worth at one unit (market.rs,
  `units.min(1.0)` and the reduce on net, about :3085 and :3190-3195); a motor cart counts only if
  its fuel is already held (market.rs:3355-3360).
- Household-resolved days do carry the harvest and do wear trails: only options with paddle, cross,
  haul or handle steps are dropped (resolution.rs:351-371), and enact ends each walk through the
  same end_step that lays wear (resolution.rs:1200-1216; population.rs:8541-8562). So a cart
  reckoned inside field work can work in both day modes. Behavior::Carry in the not-taken list is
  dues, not sheaves.
- farm.max_walk_minutes also spaces settlements: found.rs:394 and :605, founding.rs:187, at least
  twice a field's walk, about 3.0 km. More settlements do not bring them nearer than that. Do not
  change it here.
- An engine on a boat is refused by the loader (civ-content/src/vehicle.rs:224-227). No private
  riding was found, only seats on a posted road line.
- Widening 3 km of trail from 1.2 to 2.5 m is about 1,330 hours at clear_h_m2 = 0.34
  (temperate_valley.toml:631).
- Digests stay equal for step 2 in the default world, since no founder can make two carts, provided
  the choice is placed in plan_errand. A worn-out vehicle's material does vanish:
  civ-sim/src/lib.rs:2210 and :2218 drop what age() returns.
- No flight now, and rockets only as part of B15's relay file.

### Not checked

- Nothing was built, run or tested. Every hour and tonne outside what-machines-cost.md is a hand sum
  from the content's figures.
- Tonnes and trips between places in lived worlds: only old counts in PROJECT_PLAN.md were read (12
  to 70 purchases between settlements over years; no motor carts or passing places in ten 50-year
  worlds). How many handcarts and dugouts today's worlds hold was not found.
- How many fields have a trail a cart could use, and so how much of the 40 hours a year is real.
- Nearest-neighbour distances for 3, 10 and 80 places are worked from map area, not read from
  worlds; no 80-place world was found.
- Whether scenes in rail.rs, transit.rs and other tests hand out exact materials that heavier
  vehicles would break.
- Decks: whether any crossing is wide enough for a 2 m vehicle.
- Whether B24's roads already cover step 8; its text was not compared in detail.
- Running builders' branches were compared by file, not read line by line; those files may have
  moved since.
- The hired-carrying path in reapers.rs was read in part; upkeep figures for a road were not worked
  out.
- The lorry, spirit and four-stroke figures in research were not turned into content values.

## L07 and L10. Saves off the engine thread, and history that need not stay in memory

### The sceptic's verdict (stands over the rest)

Option 2 is right about the kinds but wrong about the time, so as written it would look decided and
change nothing at the size asked for. By the scout's own figures history grows 0.4 to 0.7 KB a
person-year, so 50 years of it is 20 to 35 KB a person before the first folding. That is two to
three times the whole 11 KB target, and it says a million people run out in 1 to 3 years. Folding
failed laws after 50 years never happens before memory is gone. The owner's fifty years was said of
moves and births; it need not carry over.

I would choose otherwise. (1) Floods that touched nobody: counted, never told, as recommended; that
one works from the first day. (2) Laws that failed: tell them, then fold them to a yearly count
after two years, once the 730-day windows have closed, not after fifty. Drop their stances and, if
no page or creed names them, the law record too; keep passed laws, custom changes, elections held
and anything a case or agreement names for ever. Ask the owner exactly this, with the sizes: 'gone
from the page after two years, except as a count'. (3) Say plainly that at a million people even
this leaves other growth, so compressed older entries (step 10) are part of the bound, not a late
extra.

Also look at why about 94 % of laws fail for want of a quorum before building storage rules round
them. Sponsors do learn from it (`support_seen` gives 0 after a thin gathering, polity.rs:2225), but
only those who came, for the same proposal, for 365 days. A fix there may remove most of the growth.
It changes lives, so it is its own declared slice.

Order I would build: step 2 now, as it is exact and safe. Then measure one present village by part.
Then one 'ended laws' slice that holds steps 1 and 4 together: a yearly sweep in one gate function,
saved counts, ended laws in their own list, the open-payment and same-seats exceptions. Step 1
alone, hooked into deaths and exile, should not be built as the note stands. Then flood counters,
fields and firms, and the save split after B06 and in agreed order with L02. No working file this
round: agreed.

### What the reader had wrong

- Step 1 and the builder note: people leave the world at life.rs lines 528, 623 and 940, so take
  their row out of every law's `known` there. Exact. **In the code:** Line 623 is `exile`, and an
  exiled person may live on. At kernel/crates/civ-agents/src/population/life.rs:652-656
  `exile_refuge` picks a settlement and `exile_to` puts the same person back
  (population/moving.rs:717-790, `insert_person` at 775). The refuge only has to differ from the old
  settlement (moving.rs:686). It can be another settlement the same polity holds (`Polity::holds`,
  polity.rs:3582-3587), or they can move back later. A removal at 623 makes a living person forget
  laws in force, which changes their choices. The removal belongs in the `None` arm only
  (life.rs:657-664). The scout's own proof, a three-year village, would probably miss it: it needs
  an exile with a second settlement known to the household.
- Taking the row out where people leave, plus one sweep after load, keeps an older save and a
  running world in agreement. **In the code:** The dead can be added after they died. A petition's
  `came` list is only added to (population/faction.rs:2015-2022). It is turned into knowers at a
  later midnight with `for q in came { l.learn(q, day) }` and no check that q lives
  (faction.rs:2064-2071). It can wait several nights while another gathering stands
  (faction.rs:2045-2047). `decide_law` likewise teaches everyone in `g.present` unchecked
  (population/polity.rs:6101-6104). A running world then holds rows of the dead that a loaded one
  has swept, so their saves differ. Learning must refuse the dead as well, or one regular sweep must
  do the whole job.
- Law rows grow by (laws a polity passes or refuses a year) x (16 B a knower + about 50 B a comer).
  **In the code:** Knowers are written for passed laws, not refused ones: `learn` is called only
  when the outcome is Passed (population/polity.rs:6101-6104), and spreading skips every law not in
  force (6329-6332, 6357-6360). The one exception is those who came to a petition (faction.rs:2069).
  By the scout's own count 2,987 of m10's 3,178 laws failed for want of a quorum (corrected in
  wave-g-prep.md: 2,951, a fault that LAWS1 has mended), so about 94 % of
  laws have no `known` rows, or only a petition's. Also, the extra floats a stance row are four, 16
  B, not 'up to 20 B' (civ-sim/src/persist/agents.rs:1723-1734; StanceSave is 32 B).
- Step 1 is the small first step for the fastest growth ('that is the fastest growth per person').
  **In the code:** It does not bound that growth. It leaves every `stances` row, every election and
  the law records themselves, and by its own figures removes only 29 % of the `known` rows at year
  15. A living person still keeps a row in every law they ever learnt, ended ones included
  (polity.rs:2175-2177). The answer to the question asked, one small exact step that bounds the
  fastest growth alone, is no. What bounds it is step 4, which needs saved counts and a save number.
- Fastest: laws, per person, about 1.2 KB a person-year; saves are refused after 18 to 28 years at
  50,000. **In the code:** This rests on one village for six years: the log live-measure/years.log
  shows the polity section growing 119 to 208 KB a year for 145 to 166 people, 0.7 to 1.3 KB each.
  The scout's own m10 figure is 0.2 to 0.3 KB, which puts the 1 GiB limit
  (commons-persist/src/format.rs:47-53) at some 70 to 110 years for 50,000 people. In its 40-year
  world elections are 444 of 632 KB, and closed firms grow 39 KB a year against the polity's 12. So
  the order depends on the world. In the village's six years `word` was larger than the polity from
  year 2 (479 against 178 KB; 1,331 against 906 KB at year 6). It grew 539 KB in year 5, and 'went
  flat' is one yearly interval.
- The list of readers with no window (six of them) is complete, and an ended law's rows may go when
  no agreement in force names it. **In the code:** One is missing: population/payments.rs:206-245
  `performance_known`. When a payment is met or missed it finds the agreement by id whatever its
  state, takes the law by id whatever its status, and reads `l.known` to decide whose view of the
  other polity moves. The law of an ended agreement lapses the same night
  (population/terms.rs:991-1008), while its payment stays open for deliver_days, 30
  (content/core/people/early_farmers.toml:1166; payments.rs:49, 111-113). A law decided over 732
  days ago would lose its knowers while a payment is still owed, and nobody's trust would move. The
  drop rule must also hold back laws named by an open payment. The converse error: the store's law
  at word.rs:650 is not windowless, since it is found among laws in force (word.rs:613-620).
- Step 4: an old election may drop its ballots and endorsements so long as the open one and the last
  installed one are kept whole. **In the code:** `recount_for_franchise` reads the last installed
  election whose seats equal the present council's (population/elections.rs:1225-1229), which need
  not be the last installed. If the custom went from A to B and back to A, it reads an older
  election, and dropping its ballots turns a forecast into none, which changes choices. Two pages
  also become false. The page of the six latest elections says 'nobody polled: those who stood sat
  unopposed' when ballots are empty (civ-sim/src/frames/government.rs:699-705). And `is_party`
  counts elections with endorsements over all time (civ-sim/src/frames/word.rs:811-822), so a
  faction would stop being called a party. The scout names neither.
- Step 6 can start now: engine.rs is free now that L01 has landed; B06 changes population.rs. **In
  the code:** B06's branch (claude/trying-and-pace, b79071a9) changes civ-host/src/engine.rs by
  about 100 lines and civ-sim/src/persist.rs by 27, with persist/agents.rs, life.rs and moving.rs.
  L02 is named the next owner of engine.rs (docs/briefs/wave-d-prep.md:1185-1187) and plans a guard
  in `persist::save` itself (docs/briefs/wave-c-prep.md:1636). Step 6 should follow B06 and settle
  its order with L02.

### Left out, and would sink it

- Time, not only memory, grows with years. Ended law records stay in `Polity.laws` for ever, even
  after step 4, and well over a hundred places walk that list from the start with `.laws.iter()`
  (e.g. population/polity.rs:1592, 2657, 4161, 5405; every midnight or decision). `law_mut` is a
  linear search too (polity.rs:4139). The chronicle is searched whole for each settlement's lean
  years (population/polity.rs:2071-2078) and for first sowing (population.rs:10356). Each death
  walks every union ever made (life.rs:565). Step 5 covers the chronicle facts. Laws need ended ones
  held in a separate list, or an index of those in force. Without it a watched world slows for ever
  while its save looks bounded.
- Step 1 as specified adds such a cost: a walk over every law of every polity at each death. At a
  million people, some 80 deaths a day (my assumption of 3 % a year) over 1,000 polities with 20
  laws a year for 20 years is about 30 million law visits a midnight, and it rises with years. Do
  one sweep a month or a year instead, against the set of the living, in the same function step 4
  will use. Nothing reads the rows of the dead, so the lives are as exact.
- No figure says what each step leaves. The builder needs the split of the polity section into
  stances, known, elections and the bare law records in one present-day village at years 6 and 10,
  or steps 1 and 4 cannot be judged. The scout admits its split comes from other worlds and older
  builds.
- The loader's flood check compares lists by nested search (persist/agents.rs:16365-16400), so
  loading time grows with the square of high waters. Step 2 or 3 should fix it with the counters.
- Step 3 needs a saved mark on a high water that it was told, so that 'floodwaters receded'
  (population/floods.rs:119-134) is told only for a flood that was told, also after a save and load.
- Pages that need words when rows go: a law's list of who stood where (frames/government.rs:48-69),
  the faction page (1497-1525), 'did not come to the gathering' (frames/word.rs:1121), the elections
  page and the party label. Each must say the names were not kept, not show an empty list as nobody.
- Proof missing for step 1: an exile who lives on in another settlement of the same polity still
  knows its laws. Also a petition whose comer dies before it is put to the gathering.
- Not checked by me: the m10 and m11 save sizes and shares (I took the scout's numbers), the 26 KB a
  person at a million, closed firms' readers, price gaps, and the web pages. Nothing was built or
  run. I read committed diffs of B06, B17, F01 and L02a by file, not in full.

### State (as the reader had it)

Yes, in small commits, starting before L07. The first step needs no save number and no other slice.
It is about two lines in civ-agents and drops the dead from each law's list of who knows it. The
spec as written (sealed blocks and a working file first, L10 waiting for L07) is the wrong way
round: four plain bounds take most of the growth and also shrink what L07 must capture.

WHAT GROWS (KB decoded; memory perhaps 1.5 to 2 times that, my estimate)
Per person-year:
- Laws, polity section: 1.2 KB in the one village of 150 (years.log: +119 to +208 KB a year), 0.2 to
  0.3 in the 569-person m10 world. Cause: Law.stances (32 B plus up to 20 B a row) and Law.known (16
  B a row) are never cut. Rate is about (laws a polity passes or refuses a year) x (16 B a knower +
  about 50 B a comer): 16 to 30 laws a year, whatever the polity's size.
- Elections (Polity.elections, never cut): about 135 B each. In the small world of 4 to 5 polities
  they are the largest part of the section: 444 of 632 KB at year 40 (3,286 elections). m10: 331 of
  1,705 KB.
- Chronicle and records (history): 0.4 to 0.7 KB. m10's non-flood entries are mostly LawProposed and
  LawDecided (1,524 KB of 5,980).
- Closed firms: about 0.1 a person-year x 2.7 KB = 0.3 KB.
- Order lists (incidents, cases, loans): about 0.07 KB. Births, deaths, stays and unions: 0.01 to
  0.03 KB.
Total 1.1 to 1.8 KB, as live-scale.md says; I get 1.4 at years 20 to 40.
Per map, not per person: floods. m10 (2,048 map, 298 reaches): 33,376 of 46,811 chronicle entries,
about 212 KB a year, plus 80 KB a year of high waters.
Per pair of places a month: price gaps (Convergence). wave-d-prep expects ~45,000 pairs at 320
places.
Not growing: receipts (a ring of 64, but 246 of 362 MB of a save at 20,000), word, ties, beliefs,
reports, uses.

FASTEST: laws, per person. Floods lead only in small worlds on big maps.

16 GB (extrapolated from small worlds)
- 1,000 people: 2 to 4 MB a year in memory, so thousands of years.
- 50,000: about 4 GB at the start, then 110 to 180 MB a year: 65 to 110 years. Saves fail first: the
  polity section passes the 1 GiB chunk limit after some 18 to 28 years, and every later save is
  refused.
- 1,000,000: at 26 KB a person it is over (26 GB) on day one. At the 11 KB target, 11 GB plus 2 to
  3.6 GB a year: 1 to 3 years. Receipts pass the save limit near 85,000 Detailed people.

### Decision (as the reader had it)

For the owner: what counts as routine besides moves and births? Two kinds fill the chronicle. (a)
Laws put forward that failed because too few came: 2,987 of m10's 3,178 laws, 479 of m11's 484
(corrected in wave-g-prep.md: 2,951 and 476; LAWS1 has mended the fault behind them). (b)
A river over its banks where nobody lives or works: most flood entries, 71 to 75 % of the chronicle
on a 2,048 map.
Options:
1. Both are important: kept one by one for ever. Nothing is lost; a million people then add some
  hundreds of MB a year for ever.
2. Both are routine: a failed law becomes a yearly count after 50 years. A flood that touched no
  home, field, crossing or place is only counted, never told.
3. Floods routine, failed laws kept.
Recommended: 2. Moves and births alone save almost nothing (0.01 to 0.03 KB of about 1.4 a
person-year), so the approved rule does not bound a world by itself. Passed laws, elections held,
and floods that hurt someone stay for ever. ADR-0003 says chronicle entries are kept for ever, so
its amendment must name each routine kind. Steps 1, 2, 4, 5 and 6 do not wait for this; the telling
half of step 3 does.

For the builder, my default: older entries go into compressed blocks held in memory and written
whole in each save. No working file yet; it goes on the deepen-later list.

### Can start now (as the reader had them)

- Step 1, the dead leave each law's `known` list: population/life.rs and population/polity.rs. No
  number, no wait.
- Step 2, a kept index of open high waters: population/floods.rs, crossings.rs, loads.rs. No number,
  no wait.
- Step 6, split persist::save into capture and publish, still on one thread: persist.rs. No number;
  engine.rs is free now that L01 has landed.
- Steps 3 to 5 need persist/agents.rs, the save schema and a number: after F01 and B17 land (B17
  takes 236, B06 expects 237).

### Stale in the spec (as the reader had them)

- L07, 'no rule reads them' (receipts): FALSE. population/ferry.rs:682 `giver_across` reads the last
  day's receipts to leave out whom a stranded person already asked. It is the only rule that does (I
  grepped `.receipts`).
- L10, 'once no rule reads it' (who stood where): true only with care. By `decided`, readers look
  back at most 731 days (population/polity.rs:2647 SitPools, 3499, 4131, 5405; elections.rs:1006;
  patronage.rs:39). Six read with no window: laws in force; a struck-down law until its ruling is
  730 days old (still_keeps); the law of an agreement in force, found by id whatever its status
  (war.rs:352, 369); a case's law, whose knowers decide who takes offence (word.rs grieve_case); a
  store's law when it stands empty (word.rs:650); the law of the custom's last version
  (elections.rs:216).
- L10, 'the polity is the fastest-growing one measured': right per person, but it misses that
  elections are the larger half in small worlds, that floods fill most of the chronicle on big maps,
  and that closed firms equal the polity at years 20 to 40 (39 KB a year against 12).
- L10's file list omits kernel/crates/civ-host/src/arc.rs:637, which reads the chronicle, and the
  examples chronicle.rs, capture.rs, m9_world.rs, m10_world.rs, m11_world.rs. It also omits
  elections.rs, floods.rs, life.rs and firm.rs, where the growth is.
- L14's cut order starts with `word`; word is pruned by age already (word.rs:476-543) and went flat
  in the village. Laws, elections and firms should lead.
- L14, 'folding routine entries waits for the owner': answered 2026-12-23. The ADR-0003 amendment is
  still to be written (its table says chronicle entries are kept for ever, 'an error past 100k').
- ADR-0003, 'about 1 MB per 50 people per decade' of save growth: the village grew by more, about 3
  MB in its first six years for 150 people.
- L03/L07, checked only after publishing: mended by L03a (writer.rs publish_within and
  check_and_name). A refused save now writes no file.
- L07, 'waits for L03': only its size cut matters, and no real world needs that soon once laws are
  bounded. The split and the worker need nothing from it.
- L07, encoding 3.5 to 4 s at 50,000 is extrapolated. L01 has since measured the whole autosave: 3.2
  to 4.0 CPU s at 20,002 people, three in a day at 1x, memory 1.36 to 1.68 GB.
- Line numbers from before L01 are off: chronicle_push is population.rs:2833, its numbering 2843,
  the check 2757, first sowing/roof/trail 10357/10682/10708, lean years population/polity.rs:2075
  and 2124, `infer_residence` residence.rs:315, engine.rs autosave 1241.
- The writer is at commons/crates/commons-persist, not kernel/crates.

### Steps (as the reader had them)

- 1. The dead leave the laws. Where a person leaves the world (population/life.rs:528, 623, 940),
  take their row out of `known` in every law. Exact: every reader I read asks about a living person,
  and the law page already counts only the living (frames/government.rs:97-103). The text report's
  'know it' count (report.rs:1268) falls to the living. Takes 29 % of `known` rows at year 15 and 56
  % at year 40, and stops the growth of laws in force. Older saves are swept once at load. No save
  number.
- 2. Open high waters by reach. A derived index of the open ones replaces the scan of every high
  water ever, for every reach, every day (population/floods.rs:31; also loads.rs:265,
  crossings.rs:180, and the closing loops). Exact. No number.
- 3. Floods told once. Give high waters and episodes saved counters instead of `len()+1` (floods.rs;
  raise_river uses it too). Then, on the owner's word, tell a flood only when it reaches a
  settlement, home, field or crossing or the observer raised it, and keep the rest as a count on the
  episode. One save number. Declared: skips no longer stop at floods that touch nobody (skip.rs
  mark_of), and the dashboard's flood row reads the counts.
- 4. Ended laws keep their result. Add saved counts (present, for, against; knowers) and let
  Law::counts use them once the rows are gone. Each year drop `stances` and `known` of a law neither
  proposed nor in force, decided more than 732 days ago, unless it is named by an agreement in
  force, by a case open or heard within 730 days, by a store, or by the custom's last version. With
  it, an election ended more than 732 days ago keeps called, polled, winners and totals, and drops
  the considered, ballots, positions, endorsements and alliances; always keep whole any open one and
  the last installed one (elections.rs:1229 reads its ballots). Save number shared with step 5.
- 5. Closed firms and facts as fields. (a) A firm closed for 732 days drops its empty stores and
  flows and folds its months to a total. (b) The chronicle's number comes from a saved counter;
  first sowing, roof and trail, lean years, the last lean day and the last stay told become fields,
  filled on load by today's scans; `giver_across` gets its own one-day list. Nothing is removed yet.
- 6. Capture and publish apart, one thread. persist::save becomes capture (a Send value with
  sections, header and revision) and publish. `dirty` becomes two numbers: revision now, revision
  safely saved. last_snapshot, generation and last_good move only when publish returns. Files the
  same. No number.
- 7. Receipts only for people in Detailed places and those followed (68 % of the bytes at 20,000).
  The page says why others have none. Then the terrain's compressed chunks are kept once made.
- 8. The worker. One save at a time; it compresses, writes, syncs, checks, names and prunes. Manual
  saves, loading, new worlds and exit wait for it; exit saves again if the revision moved. Autosaves
  at least 5 minutes and 20 captures apart; the monthly one waits up to 3 days for owed time. Show
  the time since the last good save.
- 9. L03's cut, plain form: a sink takes finished chunks of at most 64 MiB, cut at a holder's edge;
  the reader joins all, then sorts and refuses repeated keys. One number.
- 10. The chronicle becomes private with one iterator; entries past two years go into compressed
  blocks in memory, written whole in every save.
- 11. The ADR-0003 amendment, then folding after 50 years of the kinds the owner names.
- Deepen later: a working file for blocks past 64 MB, piecewise capture (L14), price gaps by traded
  pairs only, slimmer ties and opinions, folding the records of the long dead.

### Touchpoints (as the reader had them)

- kernel/crates/civ-agents/src/polity.rs: Law.stances and Law.known (2175-2177), knows/learn/counts
  (about 2195-2225), decision words (2879)
- kernel/crates/civ-agents/src/population/polity.rs: 2075 and 2124 (lean years), 2647, 3499, 4131,
  5405, 6085 (decided), 6295-6366 (learning), 6582 (still_keeps)
- kernel/crates/civ-agents/src/population/life.rs: 528, 623, 940 (people leaving the world)
- kernel/crates/civ-agents/src/population/elections.rs: 189, 206, 246, 1006, 1229
- kernel/crates/civ-agents/src/population/{war,word,cases,patronage,apart,terms,faction,holds}.rs:
  readers of laws and where laws end
- kernel/crates/civ-agents/src/population/floods.rs: 16-150 and raise_river; loads.rs:265;
  crossings.rs:180; population.rs:11226; kernel/crates/civ-agents/src/floods.rs
- kernel/crates/civ-agents/src/population/firm.rs (close_firm) and
  kernel/crates/civ-agents/src/firm.rs:265
- kernel/crates/civ-agents/src/population.rs: 793, 2757, 2826, 2843, 10357, 10682, 10708;
  giving_up.rs:390; residence.rs:315; ferry.rs:682
- kernel/crates/civ-agents/src/population/ward.rs and memory.rs: each new field must be classed or
  the build fails (L04)
- kernel/crates/civ-sim/src/persist.rs: save, encode_sections;
  kernel/crates/civ-sim/src/persist/agents.rs: 1709-1790 and 3028-3140 (laws), 8482 and 8614
  (history), 8735 and 8852 (receipts), 16097-16430 (floods, with checks of ids against position)
- kernel/crates/civ-sim/src/frames: government.rs:46, 1490-1530 (backers of old laws), word.rs:1116,
  incidents.rs:354, incidents/flood.rs, incidents/quake.rs:277 (uses seq as a place in the list),
  people.rs:761 and 830, order.rs:482; relations.rs:415; labels.rs; skip.rs
- kernel/crates/civ-host/src: engine.rs 946-962 (manual), 1100 (install), 1235-1273 (autosave), 1326
  (when due), 1956-2007 (run ahead), 2020 (crash), 2053 (exit); session.rs:295;
  dashboard.rs:945-976, 2554; report.rs; arc.rs:637
- commons/crates/commons-persist/src/writer.rs and generations.rs
- kernel/crates/civ-schema/schema/tce_save.fbs and src/lib.rs;
  decisions/0003-people-movement-history.md; web flood and law pages for steps 3 and 4

### Risks (as the reader had them)

- A missed reader of an old law changes lives without an error. Guard: the drop rule lives in one
  function, and a decoded comparison must show every section but the polity's equal.
- Pages that read old stances (government.rs 1490-1530: who backed whom since a faction was founded)
  become false in silence. They must keep counts, or say 'in the last two years'.
- Ids by list length: high waters, flood and storm episodes, damages. The loader checks some of
  these against each other (persist/agents.rs:16365-16393). Removing a row without a saved counter
  gives two records one id.
- The save's parent and generation: if capture sets last_snapshot before the file is good, a failed
  write leaves the next save naming a parent that does not exist.
- Two copies of the sections while a worker writes: 374 MB at 20,000 people, about 0.9 GB at 50,000
  by extrapolation. So receipts go first (step 7 before 8).
- A crash snapshot, a load or a prune while the worker runs. One save at a time, and prune only on
  the worker, after the name is taken.
- A world must not be dropped silently when its exit or switch save fails; today autosave only
  reports the failure (engine.rs:1271) and the caller goes on.
- A branch from an older save is safe while every save is whole: it carries its own history and its
  own folder. A shared working file would break that, one more reason to leave it for later.
- A kill mid-write leaves only a .tmp-*.part file, never a named save. Nobody removes these:
  stray_temp_files is called only from tests. Step 8 should clear old ones when a world opens.
- Save numbers and files: B17 and F01 change persist/agents.rs, B06 changes population.rs. Take the
  next free number at landing (235 now, 236 B17, 237 B06).
- Election rates in the 40-year world come from builds of early December, before the later council
  fix; the share of elections may be smaller today.

### Proofs (as the reader had them)

- Step 1: a law known by five, one dies: four rows remain, and every living person's knows() is as
  before. Then a three-year village with and without the change: all sections equal, decoded, except
  the polity's. Without the change the count of rows held by nobody alive is above zero.
- Step 2: over a wet year the open index equals the old scan each day; a count of rows looked at per
  day does not rise with years. It does today.
- Step 3: a brook floods with nobody near: the episode counts it and the chronicle's length is
  unchanged. The same water over a field is told once. Drop a row, raise a river: the new id is
  unused. All three fail today.
- Step 4: a test per windowless reader: a struck law still kept by one who has not heard; an
  agreement in force under a superseded law; a case heard late; a council widened from the last
  installed ballots. Each fails if its exception is removed. Then six years with and without: equal
  but for the polity section, and that section grows by less than a third as much from year 4 to 6.
- Step 4: law and election pages of an old law show the same counts before and after the drop, and
  after save and load.
- Step 5: fields filled from a save of 235 equal what the scans find; and a world with its chronicle
  emptied after loading lives on alike. The second fails today.
- Step 6: files byte-equal but for ids and times. A publish made to fail leaves last_good,
  generation and parent unmoved and the world still unsaved.
- Step 7: a stranded person asks the same household as before with receipts absent. It fails if
  giver_across still reads them.
- Step 8: change the world while a slow write runs: it is still counted as unsaved afterwards. Exit
  then saves again. Kill during the write: the last good save loads and no named file is broken. At
  20,000 people the clock waits 0.5 s or less, by bench_live.
- The whole: growth from year 10 to 20 per section, in KB a person-year, on a village and on a 2,048
  map, before and after.

### What held under attack

- Receipts are read by a rule: `giver_across`, population/ferry.rs:682, for the last day's asks. My
  grep of civ-agents, civ-sim and civ-host found no other rule; the rest are the person page, the
  memory count and the save.
- Law.stances and Law.known are never cut (polity.rs:2141 'kept for ever, never pruned', 2175-2177).
  Every `knows()` caller I opened asks about a living person, and the law page already counts only
  the living (frames/government.rs:97-103). I opened war, word, cases, relations, terms, privileges,
  stewardship, notes and polity, not every caller.
- Step 2 is exact. `floods_day` opens a high water only when none is open on that reach
  (population/floods.rs:26-31, 57-103), so there is at most one per reach. First match in
  loads.rs:265 and last match in crossings.rs:180 are then the same row. The daily scan over every
  high water ever, for each reach, is real.
- High waters, flood episodes and storm episodes are numbered by list length
  (population/floods.rs:57, 70, 312, 363), and the loader refuses any id that is not its place plus
  one (persist/agents.rs:16365-16430). A saved counter must come before any removal, and that check
  must change with it.
- The chronicle is numbered by list length (population.rs:2843) and checked so (2757). First sowing,
  roof and trail, lean years and a stay told lately are searched for in it at the lines given, and
  arc.rs:637 reads it.
- persist::save moves last_snapshot, generation and dirty only after publish returns
  (persist.rs:797-800). A refused or failed file never takes a name (generations.rs:146-148).
  stray_temp_files is called only from tests.
- A failed autosave is only reported and the caller goes on, on switching worlds and on exit
  (engine.rs:1101, 1235-1241, 1271, 2057).
- Decision windows: vote memory 365 days and remember_days 730 (early_farmers.toml:693, 776).
  `decisions_seen`, the sponsor's `seen` laws, SitPools and elections `record` all filter by
  `decided`, so 732 days covers them.
- ADR-0003 line 81 says chronicle entries are kept for ever, 'an error past 100k', and line 101
  gives 1 MB per 50 people a decade. The owner's rule is at PROJECT_PLAN.md:20141: routine moves and
  births folded after fifty years, everything important kept in full. The amendment is needed.
- The order 'bounds first, then the worker', and no working file yet: both sound. Every save stays
  whole, so a branch from an older save carries its own history.

### Not checked

- Nothing was built or run. In-memory sizes and all figures for 50,000 and 1,000,000 people are
  extrapolated from worlds of 100 to 20,000.
- The polity section's split (laws, elections) in the December 23 village: only its log survives.
  The split comes from other worlds, by where each list lies in the file, so shares are close rather
  than exact.
- That every living-person claim for `known` holds: I read the readers in polity, war, word,
  relations, wells, enclosures, tips, rules, duties, middens, cases, apart, seed_probe and frames. I
  did not open privileges.rs:114, stubble.rs:353 and 441, or crossings, raising and levees.
- Whether a late reader sees stances through persist/agents.rs:1855, 6560, 11855 or 12639, and
  whether the loader refuses a passed law with no rows.
- Closed firms: I did not find a rule that reads one, but I did not read every pass over the firm
  list. Whether a loan, wage or case can name a closed firm needs a look.
- Fires, quakes, sickness episodes, influences, storms, weather months, knowledge events and
  land-side lists (earthworks, wells, builds): no cap found, small in every save read, rates not
  measured.
- Why so many laws fail for want of a quorum. If a later fix cuts that, the growth of laws falls
  with it.
- Flood entries on 4,096 and 8,192 maps: expected to rise with the reaches, not measured.
- Whether FlatBuffers building side by side fits the current encoder (L07 says a compile check
  showed it).
- B17's and L01's branches line by line; I read only the file lists of F01, B06 and L02a.

## L11, L15, L12 and L05a. Large worlds from the start

### The sceptic's verdict (stands over the rest)

Agree with direction (a), ordinary bands first and a composed peopled start later. Reject its order
and its claim to be ready now. (c) gives a famine, and the full wait in (b) is not needed for 4,096.
But the landmark part of L05a IS needed before 4,096 is offered.

As written, steps 1-3 would pass a one-day bench. Then, after the first month's survey, the owner's
larger world could stop for a minute or more on wet mornings, with a memory peak near 5 GB. Step 2
would make that worse.

I would order it so:
0. Now, with no code: live 20 bands of 125 on 2,048 for two years, all Detailed as the page makes
  them. Record hunger, deaths and holds by settlement.
1. The trim in nav.rs, as the scout describes.
2. Landmarks rebuilt only at the monthly survey or for a new deck, on the fastest ground there can
  be, built on a helper and with less scratch memory. Declare it as a change and compare by a paired
  run. This also helps today's 2,048 worlds. Leave SPARE_LANDMARKS alone; drop step 2 as written.
3. Show 'only X of Y groups found room' on the page.
4. Bench 4,096 with 30 bands of 125, ALL Detailed, through a month's end and at least ten days after
  it in a wet month. Offer 4,096 only if no hold passes a few seconds and the peak is recorded.
5. More bands, with the cap set by that bench.
6. By-focus from the start, in the host and with the observer's choice saved, landed together with
  the first start that can pass 10,000 people. Before that it changes nothing.
7. The peopled start, after B10's seam.

If the owner wants something larger today, the honest offer is 2,048 cells with 29 neighbours of
125, told that about 22 bands will fit. Refuse 50,000 on the Create page until the scout's listed
conditions hold; that list is sound, except that no Unreal limit needs raising.

### What the reader had wrong

- STEP 2 (spares by bytes, none when one landmark set passes about 256 MB) is 'speed only' and safe
  to land second, before any landmark fix. **In the code:** It cannot change a life, but on exactly
  the maps it targets it removes a cure the project measured and added. PROJECT_PLAN.md:19475:
  landmarks were 50-70 % of each year's wall time on seed 3, up to 127 builds in one year, because
  flood depths change wading ground day by day. Spares were added because flood states repeat.
  `sync_routes` drops the set whenever any tile in its reach changes (population.rs:3214-3234), and
  the reach is the whole map for a wide area (nav.rs:1411-1440). With no spares, every ford that
  closes and opens again costs a full rebuild. The threshold also falls on today's default map:
  2,048 x 2,048 x 64 bytes = 268 MB, so a well-walked default-size world would lose its spares and
  live slower. The aged save's set was already 239 MB (l01/aged-all.txt:127, 956 MB in four sets).
  The owner has a 64 GB PC (live-scale-slices.md, questions for the owner), so about 3 GB saved is a
  poor trade for this time.
- The landmark danger on 4,096 is one 'first landmark search', which the owner 'could meet days into
  the world'. Step 4 is needed only 'if step 3 shows' it. **In the code:** It is already shown, and
  it comes back. In the year-3 save of 783 people on 2,048 cells it happened on each of four
  Detailed days in a row: 20.7, 17.6, 15.9 and 14.1 s of wall time (l01/aged-all.txt:10,35,63,89).
  The household-lived run of that save shows the same extra helper-thread work on three of its four
  days (aged-none.txt:6,33,60,87). It took about 9-13 CPU s a build over 3.7 million cells. By
  arithmetic a full 4,096 box is 4.5 times that: 40-60 CPU s a build, 60-90 s of wall time at that
  load, on any day a ford changes. It cannot begin days in. `walked_area` reads the surveyed view
  (paths.rs:516), and in play the ground is surveyed only at a month's end
  (civ-sim/src/lib.rs:2283-2294), so it begins after about 30 days. At 10x a day has only 90 s of
  wall time.
- One landmark set over 4,096 is 1.07 GB, so step 2 cuts the worst case 'from about 4.3 GB to 1.07
  GB'. **In the code:** That is what is kept, not the peak while building. `landmarks` holds
  together the 64-byte-a-cell table, sixteen f32 `times` arrays (another 64 bytes, joined only at
  the end), `StepCosts` (33 bytes a cell of the reach, which is the whole map) and one `DenseScores`
  for each of up to 4 threads (12 bytes a cell each): nav.rs:1314-1398, 1551-1575, 450-483. That is
  about 209 bytes a cell, or 3.5 GB for a full 4,096 box, on top of 1.5-2 GB of world. Expect a peak
  near 5-5.5 GB (arithmetic). Neither the steps nor the review note mentions it.
- 'A world of 30 bands and 6,000 people on 4,096 cells was already made and lived a day by the
  bench', 4.3 CPU s a day, so steps 1 and 3 are READY NOW. **In the code:** Those runs do not show
  what the Create page would give. Both 4,096 runs were `detailed: One`: 29 of 30 and 44 of 45
  hamlets were lived by household (hamlets-full2.txt:1; ham45.log:1; bench_live.rs:1100-1104). A
  world made on the page has `focus_policy: None` (civ-sim/src/lib.rs:1365), so all 30 hamlets are
  Detailed. The only Detailed evidence at that size is the first part-day: 30.6 CPU s for 1,080
  minutes, travel fields included. No Detailed day, wet day, month end or landmark build on 4,096
  has been run. The bench also widened bands to 200. The scout lists the missing Detailed weeks
  under 'not checked', but its headline and its cost table do not say so.
- Step 4's fallback: 'above a set area plan without landmarks', treated as a speed choice whose only
  doubt is equal-time routes. **In the code:** It can lose routes. Each search stops at ROUTE_BUDGET
  = 600,000 cells (population.rs:207) and a stopped search returns no route
  (population.rs:8177-8181, 8077). A 4,096 map has 16.8 million cells, and with worn trails the
  straight-line bound assumes near top trail speed (nav.rs:1170-1175). Long walks between hamlets
  could then run out of budget and simply not happen. PROJECT_PLAN.md:19475 says that a search's
  ties and its budget both depend on its landmarks. This is a behaviour change, not only a
  tie-break.
- Step 6: 'L11's proposed additive save setting is not needed: the by-focus rule can be worked out
  again at create and at load.' **In the code:** This breaks 'a loaded world goes on alike'. A world
  that grows past 10,000 people, or drops below it, stays as it was until it is reloaded, then
  changes resolution. An owner who turned by-focus off gets it back at every load. L11 asks for the
  setting to be saved and gives the proof 'loading a focused world in mid-day equals never having
  saved' (live-scale-slices.md, L11). If the rule sits in Sim, it also overrides hand-set
  resolutions: at every midnight with none pending, the policy replaces the set in force
  (civ-sim/src/lib.rs:2244-2257). That would spoil `bench_live --detailed all` and `none` on large
  worlds. It belongs in the host, with the observer's choice kept.
- 'The Unreal observer also refuses more than 4,096' (ObserverMode.cpp:264), and step 12 must 'raise
  the Unreal limit'. **In the code:** That line limits the size of the raster tile, not of the map.
  ObserverMode.cpp:176-177 halves the raster until it is at most 1024 x 1024 cells, and only that is
  asked for (:164). The kernel refuses a larger query anyway (frames.rs:60, 225). An 8,192 map asks
  for level 3 at 1,024 a side and passes. The real cost is coarser terrain in Unreal: 32 m samples
  on 4,096 and 64 m on 8,192. No limit needs raising there.
- Steps 5 and 6 together 'make large worlds start right': 80 bands, then by-focus at 10,000 people
  or more. **In the code:** 80 bands x 125 (early_farmers.toml:163) is exactly 10,000, and only if
  every band fits and all are at the maximum. One band short gives 9,875 and the rule never fires.
  Until peopled starts exist, step 6 would look built and change nothing the Create page can make.
- Plan citations at 1b4e2395: owner's decision at PROJECT_PLAN.md:20070-20075, 636 s at :19680, 240
  people a hearth at :19618. **In the code:** All three are 67 lines out at the head the scout
  names, because the live-bench merge added lines. They are at :20137-20142, :19747 and :19685.

### Left out, and would sink it

- Landmarks are the work that decides whether 4,096 is usable, and the scout leaves them
  conditional. L05a's own text asks for them to be built on the loading thread, and after a survey
  on a helper that the first search waits for. The scout's three commits drop that part.
- A cheaper cure was not looked for: build landmarks on the fastest ground there can be (all
  fordable reaches open, no flood depth, no barriers, decks in place). If later ground can only be
  slower or closed, the triangle bound stays below the true time, so floods need no rebuild; only
  the monthly survey or a new deck does. PROJECT_PLAN.md:19475 rejects dry-ground landmarks as 'not
  a safe bound where a flood slows a step'. By my reading that is mistaken, since slower steps only
  raise true times. It is my inference, not tested. Equal-time ties, the search budget and searches
  for places a flood has cut off would change, so it is a declared change that moves digests.
- Building landmarks on a helper hides the wait only if it finishes before anyone walks. With 40-60
  CPU s a build on wet days it often would not, so it does not replace rebuilding less often.
- The owner would not be told that bands were left out. `founding_problem` is read only by
  command-line tools (smoke.rs:197, consistency.rs:278, report.rs:219, notables.rs:230) and never
  reaches a frame or the page. Asking for 30 bands on 2,048 gives about 22 with no message today.
  The scout puts the message in step 5; it belongs with or before step 3.
- Step 3 gives few more people. 30 bands of 125 is 3,750 against about 2,750 on 2,048 now, for four
  times the ground. It must not be reported as progress toward 50,000: on steps 1-7 the ceiling is
  about 10,000.
- The two-year lived check is step 8, after the page offers larger worlds. It needs no code for
  about 20 bands of 125 on 2,048, and it is the one result that could make every later step
  pointless. It should run first.
- Every survey also rebuilds the travel fields it touches and clears all routes
  (population.rs:3183-3209). On 4,096 that is up to 30-45 fields in one morning. No bench has timed
  it, and live-scale.md already records dear days after a survey.
- The host test that makes a 4,096 world adds minutes of CPU and about 2 GB to a suite that has had
  timeouts. Use one small band, or test the size check apart from the making.
- Step 5 counts bands but not memory: 80 fields of about 20 MB, 0.55 GB of ground and landmarks at
  1.07 GB kept and 3.5 GB while building.
- The 4 GB target for 50,000 is for a 2,048 map and the 8 GB one for 8,192 (live-scale-slices.md,
  targets). No target is stated for 4,096, so 'fits' in step 5 has no pass mark.
- NOT CHECKED by me: nothing was built or run. I did not verify the 85,000-person receipts limit
  beyond live-scale.md:108, the peopled start's list against B10's code, the cost of 'known'
  neighbours in groups squared beyond reading places.rs:274-283, or a 4,096 map in a browser. All
  build costs on 4,096 are scaled from the 2,048 aged save.

### State (as the reader had it)

Partly. READY NOW: (1) the travel-field trim and (2) a 4,096-cell map on the Create page. A world of
30 bands and 6,000 people on 4,096 cells was already made and lived a day by the bench, at 2.0-2.2
GB. READY AFTER THOSE: more than 30 bands, and the by-focus rule. NOT READY: a peopled start (it
needs B10's founding seam and a two-year lived run) and 50,000 people on the Create page (it needs
8,192-cell maps or better farming, L05b/L06, L08's view query, and L03/L07 saves).

LIMITS TODAY
- Map: MAP_SIZES stops at 2,048 (kernel/crates/civ-sim/src/lib.rs:48) and the host refuses anything
  else (kernel/crates/civ-host/src/engine.rs:814). The world crate and the save allow 4,096
  (civ-world MAX_CELLS; persist.rs:675). The Unreal observer also refuses more than 4,096
  (ObserverMode.cpp:264).
- Groups: 30 (kernel/crates/civ-agents/src/found.rs:949, repeated at web/src/settlements.ts:4).
- Band: 30-125 people (content/core/people/early_farmers.toml:160-164). So 3,750 asked at most. On
  2,048 cells one run placed 22 of 30 bands, so about 2,750.
- Food: hoe farming on seed 2 feeds about 240 people a hearth (arithmetic from
  PROJECT_PLAN.md:19618). That is roughly 4,800 people on 2,048 cells, 19,000 on 4,096 and 77,000 on
  8,192.

COST OF A START (bench logs, loaded 4-core container)
- 1,000 people: 3-4 CPU s to make, about 0.12 GB, 1.5-2 CPU s a day, on 768 cells.
- 6,000 in 30 bands on 4,096: 204 CPU s (306 s wall) to make, first part-day 31 CPU s, 2.05 GB, 4.3
  CPU s a day, longest hold 3.7 s at midnight.
- 20,000 in 10 towns on 2,048: first part-day 80-96 CPU s, 1.2-1.4 GB (2.0 during a save), midnight
  24-30 CPU s by household or 55-77 all Detailed.
- 50,000 in 5 towns on 2,048, at Max: 636 s from founding to the first midnight, 1.65 GB peak, 67.7
  s a day (PROJECT_PLAN.md:19680).
- 200,000: never run. Extrapolated: 14-42 min for the first part-day, about 5 GB of people,
  midnights of 2-4 min. With a Detailed first day its trip receipts pass the 1 GiB save-section
  limit; that limit is met near 85,000 people.

WHERE GROUND MEMORY GOES
- Map and ground layers: 33 bytes a cell (139 MB at 2,048, 547 MB at 4,096, about 2.2 GB at 8,192),
  plus a 32-byte step table only up to 2,048.
- Travel fields: 21-22 MB a hearth at 2,048 and 40-41 MB at 4,096. That is 1.2 GB for 30 hamlets,
  the largest single item.
- Landmarks: 64 bytes a cell of one box round all walked ground, plus up to 3 spares
  (kernel/crates/civ-agents/src/population.rs, SPARE_LANDMARKS).

### Decision (as the reader had it)

Which large world comes first?
(a) Many ordinary bands on a 4,096 map, then a composed peopled start.
(b) Wait for L05a, L05b, L06 and B20, as the L11 spec says.
(c) The peopled start first, living on carried food.
RECOMMEND (a). Every part exists, it changes no save or wire number, the people feed themselves, and
the default world stays as it is. It gives 3,750 people at once and up to about 10,000 if 80 bands
fit. (b) delays a working larger world for no reason in the code. (c) gives a big number and a
famine.

COMPOSE OR KEEP A FILE: compose for size, and keep a lived world as a file only as a test fixture or
a small scenario. A saved world is honest and feeds itself, and loading one already works. But it
cannot reach the size: growing 3,750 people to 50,000 by births takes well over a century of lived
years. A 20,000-person save is 93-96 MB, too big for the repository, and must be made again whenever
saves change.

The owner has already decided the rest (2026-12-23, PROJECT_PLAN.md:20070-20075): household living
from the start above 3 settlements and about 10,000 people, and peopled worlds only as labelled
scenarios.

### Can start now (as the reader had them)

- Step 1, trim TravelField to the ground it reached: kernel/crates/civ-world/src/nav.rs only. No
  running builder's branch touches that file.
- Step 2, keep fewer spare landmarks over large ground: one constant's use in population.rs. b17 and
  b06 also change that file, elsewhere, so take it as a one-hunk commit.
- Step 3, offer 4,096 cells: one constant and its comment in kernel/crates/civ-sim/src/lib.rs. b06
  changes that file by 22 lines elsewhere. The size list on the Create page follows from Welcome
  with no wire or web change.
- With no commit at all: 2,048 cells with 29 neighbours of 125 gives about 22 bands and 2,750
  people. For engine watching only, kernel/crates/civ-host/examples/bench_live.rs with --save-to
  writes a 20,000 or 50,000 save the host can open. Those people carry food and starve after about
  18 months, so it is an engine test, not a world.

### Stale in the spec (as the reader had them)

- Bands of 200 (L11, L12 proofs and the table in live-scale.md): content allows 125 at most and the
  brief says not to raise it. 320 bands is therefore 40,000 people, not 64,000, and 250 x 200 =
  50,000 cannot be founded. The bench widens band.max_size itself.
- L11 'waits for L05a, L05b, L06, B20': not needed for 4,096 cells or more bands. A 1x day at 30 and
  45 hamlets on 4,096 is measured. They are needed before 50,000.
- L11's proposed additive save setting is not needed: the by-focus rule can be worked out again at
  create and at load. The policy is already unsaved (civ-sim/src/lib.rs:1365).
- '4,096 only if the bench shows memory and a day within target': partly answered at 30 and 45
  hamlets (2.05 and 2.58 GB; 4.3 and 4.7 CPU s a day). Month end, a landmark search and a month of
  Detailed life on 4,096 are not measured.
- found_bands 'takes at most 30' by cutting the list short: the live bench removed that. The world's
  maker now refuses with TooManyGroups (civ-sim/src/lib.rs:590), and create_crowded_for_tests lifts
  the cap.
- The bench is kernel/crates/civ-host/examples/bench_live.rs, not in civ-sim, and has been in the
  batch since 1b4e2395.
- Ground at '63 bytes a cell, 80-200 after a day': the counted layers are 33, plus 32 of step table
  only on maps up to 2,048. The rest is travel fields.
- Travel field '16 MB today, 52 on large maps': measured 21-22 MB at 2,048 and 40-41 MB at 4,096. 52
  MB is the unclipped box (120 min x 1.2 at 6 km/h).
- 'About 10,000 people' as the household threshold: no world the Create page can make today reaches
  it, so the rule will first bite for 80 bands, peopled starts, bench saves and grown worlds.
- L15 'needs the owner's yes': given on 2026-12-23. The 636 s reading cited at PROJECT_PLAN.md:18782
  is now at :19680, and other plan line numbers have moved too.
- docs/briefs/giving-up-plans.md:234 and :532 say a map is at most 2,048 cells: false once 4,096 is
  offered.

### Steps (as the reader had them)

- 1. TRIM (nav.rs). After fill_field, copy the seconds box down to the reached cells' box plus one
  cell, clipped to the old box, so reach_box gives the same answer. Do the same in composed(). Times
  and order do not change. By arithmetic a 4,096-cell field falls from about 40 MB to about 20.
- 2. SPARES (population.rs). Keep spare landmarks by bytes held, not by count: three where a set is
  small, none where one set passes about 256 MB. The code's own comment says spares change speed,
  never what happens. This cuts the 4,096 worst case from about 4.3 GB to 1.07 GB.
- 3. OFFER 4,096. Add it to MAP_SIZES with 2,048 still the default. Correct the comment and docs,
  and record a bench at 4,096: making, first day, a month end, and the first landmark search after
  paths are worn. This is the smallest commit that gives the owner a larger world: 30 bands of 125 =
  3,750 people on 33 km a side, about 5 minutes to make on a loaded machine.
- 4. If step 3 shows a landmark search holding the thread for more than a few seconds, bound it:
  above a set area plan without landmarks, or build them a slice at a time. Choose by the bench.
  Per-settlement regions were already measured slower (M10a slice DO, comment in population.rs).
- 5. MORE BANDS. MAX_FOUNDING_GROUPS 30 to 80 in the kernel and web together, the refusal text, and
  the 'only X of Y groups found room' message shown on the page. Bench 80 bands on 4,096 first and
  set the cap at what fits.
- 6. LARGE WORLDS START RIGHT. At create and at load, turn on by-focus when more than 3 settlements
  are lived in and people are at least 10,000, with the first settlement as focus so one place stays
  Detailed. Say so on the Create page and amend ADR-0032 section 5. The web must take up the focus
  when a world opens already by-focus: today it sends one only after the box is ticked, and would
  send 0.
- 7. CREATE PAGE ENTRY. 'N bands of M people' expands to the existing neighbours list, so no wire
  change, with one culture choice for all above a few bands. After B06 lands, because it holds the
  dialog.
- 8. LIVED CHECK. Two years of 20 bands of 125 on 2,048, then the largest step 5 world on 4,096.
  Record hunger, deaths and holds around days 545-670, when every band's provisions end together.
- 9. FOUNDING SEAM, shared with B10: hold back everyone's first decision until the start is
  complete, and stand homes through begin_home, which needs the walking field first.
- 10. PEOPLED START, composed hearth by hearth and labelled a scenario: about 5,000 on 2,048, then
  up to about 19,000 on 4,096. See builder_note for what it fills in.
- 11. HOUSEHOLD FROM THE FIRST MINUTE, or no receipts for far places on day one. Needed near 85,000
  people, and useful at 50,000 (a 636 s first part-day).
- 12. LARGER MAPS (L12). MAX_CELLS to 8,192, with fewer bytes a cell first: floodplain 8, lake ids
  4, drainage 4. Stop the whole-map stock copy at each hunt (civ-land/src/lib.rs:1982). Raise the
  Unreal limit. Only then 50,000 as a scenario.
- BEFORE THE CREATE PAGE OFFERS 50,000, all of these must hold: ground that feeds them (about 210
  hearths at 240 people); 8 GB or less; household living on from the start; midnight spread (L05b,
  L06), otherwise a stop of tens of seconds each night; a view query so people are not all sent
  (L08); saves in chunks (L03, L07); and a two-year run without famine.
- DEEPEN LATER: bands arriving over weeks, two-byte travel times, landmarks as a graph between
  places, a count of bands that fit before founding, and a day-one household part-day for every
  world.

### Touchpoints (as the reader had them)

- /home/user/tce-mig/kernel/crates/civ-world/src/nav.rs: TravelField, reach_box, composed,
  within_by_cell, travel_field (:1689), landmarks (~:1314), DENSE_SCORES_MAX_CELLS (:561)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population.rs: SPARE_LANDMARKS and RegionLandmarks
  (~:216-247), sync_routes (~:3147), field_reach_seconds (~:3130), HomeField (:535), the one
  landmark region (~:8080), begin_home (:5308)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/ferry.rs:199: composed fields for boats
- /home/user/tce-mig/kernel/crates/civ-sim/src/lib.rs: MAP_SIZES (:48), group cap (:528, :546,
  :590), focus_policy (:428, :1365, :1539), and the load path for step 6
- /home/user/tce-mig/kernel/crates/civ-agents/src/found.rs: MAX_FOUNDING_GROUPS (:949), choose_sites
  (:587), found_bands, settle_band, plan_family, add_family, ensure_knowers
- /home/user/tce-mig/kernel/crates/civ-host/src/engine.rs: start_new_world (:804), size check
  (:814), resolution (~:989)
- /home/user/tce-mig/web/src/settlements.ts:4, /home/user/tce-mig/web/src/founding.ts:18,
  /home/user/tce-mig/web/src/ui.ts:487 and :523, and main.ts for the focus sent
- Tests to change: civ-sim/tests/settlements.rs (thirty groups) and web/tests/founding.test.ts:57.
  civ-host/tests/ws.rs:358 follows MAP_SIZES by itself.
- /home/user/tce-mig/kernel/crates/civ-land/src/lib.rs: harvest (:1982), per-cell layers and
  WorldFloodplain (step 12)
- Peopled start: a new module in civ-agents beside found.rs, reusing WAVE_SIBLINGS and parents
  (influence.rs:195), fields as at population.rs:7632, and B10's Scenarios group on the Create page
- decisions/ ADR-0032 section 5 (amend); docs/briefs/live-scale-slices.md and live-scale.md;
  docs/briefs/giving-up-plans.md:234 and :532

### Risks (as the reader had them)

- Landmarks are the main danger on 4,096. One set over the whole map is 1.07 GB, and building one
  held the thread 14-21 s on a year-3 2,048 world. The one-day 4,096 bench never built one, so the
  owner could meet a long stop days into the world.
- Above 2,048 cells route searches use a hash map and no step table (nav.rs:561), so Detailed life
  on 4,096 may be slower than the one-day figures suggest.
- Making a 4,096 world takes about 5 minutes on a loaded machine, and each save writes about 70 MB
  and costs about 1 CPU s for terrain alone. The page should say so.
- All bands' food ends in the same weeks (about day 545-670). A larger world makes that one large
  shortage; a peopled start without staggered stores would do the same.
- Household living becomes the default for large worlds while Gate C does not fully pass. The owner
  accepted this, and the page must say it.
- A peopled start is composed, not lived. Unlabelled, it could be read as evidence of how towns
  arise. Invented history would break the vocabulary-not-plot rule.
- How many bands fit on 4,096 beyond 45 is unknown. 80 is a guess until benched.
- 'Known' neighbours introduces all pairs of groups. At hundreds of places that grows with the
  square, and it is unmeasured.
- File conflicts: b06 holds the Create dialog, engine.rs and parts of civ-sim/lib.rs; b17 and b06
  hold population.rs; L02 will change the clock parts of engine.rs.

### Proofs (as the reader had them)

- Step 1: a nav test that the box held is no wider than the reached cells plus one each way. It
  fails today, because the box is sized by top speed. Beside it, seconds_to, cells, within_by_cell
  and reach_box must equal an untrimmed copy, and the 60-day digests of the village and of ten
  places must be unchanged.
- Step 2: a test that a set above the byte bound leaves no spare when its ground changes. It fails
  today, since up to three are kept. Digests stay unchanged on a world with a flooding ford.
- Step 3: a host test creates a 4,096 world of a few bands, saves, loads and lives on. It fails
  today at engine.rs:814. Also the observer drawing the map in a browser, and bench rows for month
  end and landmarks.
- Step 5: a world of more than 30 groups is made (today TooManyGroups), its settlement count matches
  the page's message, and the web cap equals the kernel's.
- Step 6: a crowded world of more than 3 settlements and at least 10,000 people is by-focus after
  create and again after load, with the focus Detailed at the next midnight. A 3-settlement world
  and a 9,000-person world are not. The first assertion fails today.
- Step 7: '30 bands of 100' sends 29 neighbours of 100.
- Step 8: recorded two-year runs. Deaths from hunger and the largest shortage are reported per
  settlement, not only in total.
- Step 10: in the first year nobody dies of hunger, no household with a home begins a second first
  home, every good is on the ledger as brought, each settlement holds someone who knows each craft
  it practises, and the scenario mark survives save and load.

### What held under attack

- Limits: MAP_SIZES stops at 2,048 (civ-sim/src/lib.rs:48) and the host refuses other sizes
  (civ-host/src/engine.rs:814). civ-world and the save allow 4,096 (civ-world/src/lib.rs:60;
  persist.rs:675). The group cap is 30 in kernel and web (found.rs:949; settlements.ts:4). Bands are
  30-125 (early_farmers.toml:160-163).
- Step 1, the trim, is sound. The box is sized by top speed (nav.rs:1720-1737). Reached cells plus
  one cell, clipped to the old box, gives the same `reach_box` corners (nav.rs:298-318), and cells
  outside the box already read as not reached (nav.rs:281-291, 370-373). `composed` joins boxes and
  re-sorts by time and then cell, so its content does not change. `reach_box` is what sync_routes
  uses to keep fields (population.rs:3208-3209).
- The trim's size is plausible by my arithmetic: off-trail about 3 km/h for 144 min is about 900
  cells each way, so about 13 MB of box plus 7-8 MB of reached list, near 20 MB. It still misses
  L05a's target of 10 MB a place, so the shortfall must be recorded.
- Measured field and ground sizes match the logs: 40.9 and 40.0 MB a field on 4,096, 22.5 MB on
  2,048, 32.6 bytes a cell of map and ground (hamlets-full2.txt, ham45.log, aged-all.txt).
- Offering 4,096 needs no wire or web change for the size list: Welcome sends MAP_SIZES
  (protocol.rs:1080), the page builds its options from it (ui.ts:487), and the host test compares
  with the constant (civ-host/tests/ws.rs:356-359).
- Making a 4,096 world took 204 CPU s and 283-306 s of wall time on a loaded machine; a save is
  about 70 MB and 1.0-1.1 CPU s.
- All 45 bands asked for fitted on 4,096. On 2,048, 22 of 30 fitted in one run
  (live-measure/g30.log).
- The web keeps its focus in a page variable that starts at 0 and sends it only while by-focus is on
  (main.ts:209-210, 1736-1741), so a world that opens by-focus would indeed be sent focus 0 on
  selecting a person.
- `harvest` copies one good's whole-map stock for each hunt of discrete game
  (civ-land/src/lib.rs:2021-2023).
- Above 2,048 cells route searches use a hash map and no step table (nav.rs:576, 1057, 1148,
  1188-1205).
- No running builder's commits touch nav.rs. b17 and b06 change population.rs, and b06 changes
  civ-sim/lib.rs by 22 lines, found.rs, civ-land/lib.rs and web/src/ui.ts (diffs of the branch heads
  against 1b4e2395).
- Food carried for 545 days ends for every band together (early_farmers.toml, provisions_days). The
  10,000-a-town bench worlds are engine tests, not worlds (live-scale.md:124-127).
- The owner's decisions on household living from the start and on peopled worlds as labelled
  scenarios are as the scout says (PROJECT_PLAN.md:20137-20142).
- Composing for size and keeping a lived world only as a fixture is right: births alone take about
  185 years from 3,750 to 50,000 (live-scale.md:127).

### Not checked

- Nothing was compiled, tested or run. All timings and measured sizes come from the L01 bench logs
  and PROJECT_PLAN.md.
- The trimmed field size (about 20 MB at 4,096) is arithmetic from walking speeds. It grows where
  trails are worn.
- How many bands fit on 4,096 above 45, on any seed. The fit on 2,048 (22 of 30) rests on one run,
  and the carrying-capacity figures on seed 2 alone.
- Landmark building time and month-end cost on 4,096, and Detailed life there over weeks.
- Whether planning without landmarks can pick a different equal-time route. Digests of existing
  worlds could move if it were applied to small maps.
- Drawing a 4,096 map in a browser. By reading, the base picture is sampled down to 1,024 a side and
  detail comes in 256-cell tiles, so it should work. The river lines' size was not checked. For
  Unreal, only its 4,096 limit was read.
- The cost of ageing and matchmaking in a 50,000-person world whose ages are composed rather than
  lived.
- Whether B10's seam will be built as its brief plans, and the state of uncommitted work in
  builders' worktrees beyond file names.
- The 200,000-person figures: extrapolated, never run.
