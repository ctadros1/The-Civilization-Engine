# L06, B09, B13 and B16, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (72624610): a reader for each slice
and a sceptic for each reader. Nothing was built or run. It goes on from wave-d-prep.md; where they
differ, this page is the later reading, and in each piece the sceptic's verdict stands over the
reader's. Hours, sizes and seconds are arithmetic from content files and small bench worlds unless
it says otherwise. Line numbers will move as B17, L01, F01 and B06 land.

## L06. The household day spread over the day

### State

Ready once re-cut as below, but not today. Commit 0 can start now. The rest waits for resolution.rs,
which goes to B06, then B29, then L06, before B12. The spec also lists L02, L03, L05b and B05 as
waits. At 50,000 people those are not real waits if one event lives one household (about 3 to 5 ms
by arithmetic, about 10 ms in a town). L02's stop is needed from about 200,000 people up. The spread
itself was already decided on 2026-12-23. What is left to settle is how the queue is saved and what
a late household may not see.

### Can start now

- Guard `Household::settle_water` (civ-agents/src/person.rs:1403-1406) so that a time earlier than
  `water_at` changes nothing. Today it sets `water_at = t` even when going backwards, so the hours
  between would be charged twice. `settle_stores` (:1508) already has this guard. No caller goes
  backwards today, as far as I read, so digests should not move. B06 and L01 edit person.rs
  elsewhere.
- Not L06 but found on the way: pay for common work done in household days is lost if the world is
  saved at that midnight. `work_given` appears nowhere in civ-sim/src or the save schema,
  ward.rs:165 calls it derived 'within one event only', and it is paid by the next live event
  (population.rs:2834-2877, mint.rs:513-521). The mend is to call `pay_for_work_given` at the end of
  `live_household_days`. It is one line in resolution.rs, so it follows B06. It may change who is
  paid first when a store runs short, so declare it.
- Reading only: put laps inside the household day on L01's bench (settle and night, weighing,
  blocks, routes, close of the place). Everything about a cheaper day depends on that split.

### The choice, as the reader put it

Choice: how the household day stops holding the clock.

A. Spread it from 00:01 to 22:00, one household an event, with the queue saved.

B. A resumable midnight only: the same split into pieces, all due at midnight. Exact, and commands
are answered once L02 is in, but the clock stands 30 to 60 s at 50,000 people and 2 to 4 minutes at
200,000.

C. Make the day cheaper first.

Recommended: A, built so that B is its switch position. The only difference is the due minute, so
one set of code serves both and the paired runs compare like with like.

Why not C first: at 50,000 to 200,000 a young world's total already fits one core at 1x. A day three
times cheaper would still leave a hold of 12 to 20 s at 50,000. A cheaper day is needed before a
million, for old worlds and for skips, which spreading does not speed at all.

Second choice inside A: what a save made in the day holds.

(i) Save the day's queue: recommended.

(ii) Finish the queue before saving: refused, because saving would then change lives and hold the
clock up to a minute.

(iii) Save nothing: refused, because loaded people would live the day twice.

ADR-0032 says resolution is never saved, so its amendment must say that this list is one day's
unfinished work, not a setting.

### The sceptic's verdict, which stands

I would keep A, the spread day with its queue saved: at a steady 1x nothing else removes the
midnight stall, and saving nothing or finishing the queue at a save are rightly refused. But I would
build it differently.

1. Drive the queue from `Cadence::Minute`, not from scheduler events. No scheduler edit, no
tie-break draws, and a comparable scheduler section. One minute's people stay within 250 ms to a few
hundred thousand. Beyond that L13 is needed anyway.

2. The switch's 'off' position lives everyone inside the midnight cadence through the same three
functions. Compare the two at 23:59, never at a midnight, or the main proof fails on day one for a
wrong reason.

3. Commit 0 guards both household water and wells against going backwards.

4. Drop the guard against neighbours settling needs, since no such call exists. Use a debug check
instead.

5. Household days count no gas or wire light, in weighing and in doing.

6. Pay for common work at the end of each household's day, and save no owed pay.

7. Clear all views once at midnight, before the queue.

On order: not a wholesale 'cheaper day first', but the exact cuts should land before the spread.
Those are laps inside the household day, then an index for `housed`, firms by owner and fields by
id. The scans grow with the world, so without them the claim that 200,000 people fit one core has no
footing. Each is exact and small. Those in market.rs and firm.rs do not wait for resolution.rs, but
need their present owners' agreement; `task_done` waits for B06 and B29.

**Built 2026-12-24:** the laps, the index for `housed`, and fields by id, `task_done` with them, ahead of B06 and B29 as one line there (plan §7, "a shorter midnight"). Firms by owner are left to B08.

What can land first alone: the two water guards now, then the laps and indexes, then the exact
split. Commit 2 (household days last, nothing scheduled for parked people) follows as its own
declared change.

What would go wrong as written: the switch proof cannot pass, the fixed tie-break cannot be built
without the file it forbids, a well gives water twice, wire light leaks into late households'
weighing, and one household on the first of a month may hold the clock for seconds while landmarks
are rebuilt. The largest risk of a hollow landing is that household living is off by default, so a
watched world gains nothing until that is turned on.

### Refuted: do not build from these claims

- **Claim:** A Detailed neighbour's dealing settles someone still queued, so their night's sleep and
  yesterday's energy rate are lost. It needs a guard, a list of call sites and a twin test.
  (live-scale.md's table of causes says the same.) **Truth:** I found no such call. `settle(p, ..)`
  is a free function with eleven call sites, and each settles the person who is acting:
  civ-agents/src/population.rs:5562 (decide), 8296 (start_walk), 8387 (start_work), 8487 (end_step);
  population/boating.rs:84 and 229; ferry.rs:468; trains.rs:985; resolution.rs:618, 745, 749. A
  trade settles stores, not needs. The twin test would pass with no code written, so it proves
  nothing. The one real way in is a queued person who stops being parked, by a load or a resolution
  set at minute 0 (reconcile_now, civ-sim/src/lib.rs:1560-1581, then resume_unresolved,
  resolution.rs:661-675). Replace the guard with a debug check, when a queued household is lived,
  that each member's `needs_at` is not after the day's midnight.
- **Claim:** Commit 0: `settle_water` is the one place where time can go backwards. `settle_stores`
  is already guarded. **Truth:** A second one was missed, and L06 will reach it more easily.
  `Well::settle` sets `level_at = now` without a guard (civ-land/src/wells.rs:138-141), and `draw`
  calls it (144-145). Say a Detailed person draws at noon, then a late household lived as of
  midnight draws at the same well. `level_at` goes back to midnight and the column refills for the
  same twelve hours twice. That makes water from nothing. Mixed use happens: kin's wells, and any
  well when short of water (population/wells.rs:314-372, draw at 434). Household water goes
  backwards less often: `settle_household` (life.rs:191-198), `draw_for_fire` (fire.rs:1265) and
  `deposit` (population.rs:10862). Guard both in commit 0. The stores of agreements and consignments
  already return early (agreements.rs:200-202, consignments.rs:60-62). I saw only the tails of the
  polity, custody, faction and firm ones, so check those four.
- **Claim:** B is A's other switch position: only the due minute differs, so one set of code serves
  both. Forty days with the switch on and off compare equal at each midnight. **Truth:** This
  contradicts the scout's own step 2. The clock rests after a midnight's cadences and before its
  events (civ-core/src/scheduler.rs:384). If 'off' lives the days inside the cadence, as step 2
  says, then at a midnight's rest 'off' has lived the new day and 'on' has not. Every people section
  then differs on day one. If 'off' is events due at minute 0, both compare alike, but a midnight
  save finds the whole day unlived, which step 2 refuses. Mend: keep 'off' as the cadence calling
  the same three functions. Compare after the queue empties and before the next midnight, at 23:59,
  never at a midnight. The brief's proof 1 (live-scale.md, L06) has the same fault.
- **Claim:** Give the queue's events their own phase and a fixed tie-break, and do not change
  civ-core/src/scheduler.rs. **Truth:** Both cannot be done. `schedule` draws
  `self.tiebreak.next_u64()` for every event and takes no tie-break from the caller
  (scheduler.rs:300-307), and `Followups` carries only time, phase and event (226-232).
  claude/clock-that-stops still draws it (its scheduler.rs:338). So each queue event moves the one
  stream, and Detailed people's same-minute order then differs between the switch positions for no
  real reason. Cheaper: subscribe `Cadence::Minute`, which already exists, and live the households
  due that minute there. Subscriptions are code and never saved (civ-sim/src/lib.rs:1310-1311). No
  event is stored, no tie-break is drawn, and the scheduler section stays comparable. A minute's
  work stays under 250 ms to roughly 280,000 people at 1.17 ms a person, or 440,000 at 0.75
  (arithmetic). A million needs L13 anyway.
- **Claim:** The light guard belongs in `end_step` (population.rs:9420-9455): ignore gas and wire
  light lit since the day's midnight. **Truth:** That covers half. Weighing reads the light too:
  `lamp_min` takes `gas.lit_until` and `wires.lit_until` at the weighed minute
  (population.rs:5807-5822). A wire hookup also keeps no minute it was lit from
  (civ-land/src/wire.rs:107-117), and `lit_until` tests only `minute < lit_until` (183-190). A
  household lived after dusk would therefore see wire light at its sunrise weighing, some 16 hours
  of it. 'Since midnight' cannot be read from the hookup. The coarse rule is that household days
  count no gas or wire light at all, in weighing or in doing, which is what living at midnight gives
  today in ordinary cases.
- **Claim:** Commit 1: drop only the lived household's own view instead of all views. Digests equal.
  **Truth:** Not in Accelerated mode with a place brought back, or held Detailed, that midnight.
  `resume_unresolved` decides for those people just before the household days
  (civ-sim/src/lib.rs:2221-2222), and `decide` keeps their view when `approx.household_view` is on
  (population.rs:7297-7299). Today `forget_views` then clears it (resolution.rs:1055-1060), and the
  comment there says why: a save at that midnight never holds those views. With the narrower drop
  they live on and a loaded world differs, which is a fault already mended once. Clear all views
  once at midnight before the queue, then drop each lived household's own. Add an Accelerated case
  with a place brought back to the digest runs.
- **Claim:** By the arithmetic (0.6, 0.75, 1.17 ms a person), 50,000 people fit even at four times
  the cost and 200,000 fit one core at twice. A cheaper day can come after L06. **Truth:** The
  multiplication and the 900 s and 825 s are right, but a constant cost a person is not established.
  Inside the household day, `housed` filters every building in the world
  (population/market.rs:1014-1026, called at 954) and up to twice per call. `works_fuel_keep`
  filters every firm (1036-1045). `task_done` scans every field for each repetition
  (resolution.rs:261-265). The earlier reader worked out from L01's logs about 0.31 ms a person in
  10 places of 200, 0.6 in 30 of 200 and 0.93 in 45 of 100, under different loads, and said to
  measure it before L06 (mill-and-scale-prep.md, 'Left out by the reader'). Going from 20,000 to
  200,000 multiplies those lists by ten. Treat every figure above 20,000 as a lower bound until the
  scans are indexed.
- **Claim:** At 50,000 people the listed waits are not real: one household is 3 to 5 ms, about 10 ms
  in a town, so no hold passes 250 ms. **Truth:** True of an average household, not of the first one
  after a survey. `sync_routes` clears all routes when the route revision moves, and sets `landmarks
  = None` when the wear revision has changed (population.rs:3147-3213). Whoever walks next pays. The
  live bench saw one person's step hold the thread 14 to 21 s of wall time at a load of 12 while
  landmarks were built (claude/live-bench, PROJECT_PLAN.md, 'Seen by the bench'). With commit 2 that
  falls on one household on the first of each month. Spreading also lets a gate, crossing or flood
  in the day empty the route cache in mid-queue. So L05a's landmarks are a real wait for the 250 ms
  proof, or a declared exception. I have no timing of it inside a household day.
- **Claim:** On loading, places in the queue's day stay parked until midnight whatever the setting
  says. (Presented as an additive save rule.) **Truth:** It reverses a rule the suite holds.
  `a_loaded_world_not_set_again_takes_up_its_day_at_once` (civ-sim/tests/resolution.rs:234-255)
  saves at a midnight, loads, advances one minute and requires everyone resident to have decided and
  `resolution_problems` to be empty. A place parked with no setting in force is exactly what that
  check reports (resolution.rs, `resolution_problems`). The scout lists line 234 as a touchpoint but
  does not say the test must change. ADR-0032 must declare it, the test must be rewritten, and
  today's resolved places must count as resolved after a load.

### Left out by the reader

- LOOKS BUILT, CHANGES NOTHING: every new or loaded world is wholly Detailed until the observer
  turns the focus setting on (civ-sim/src/lib.rs:1344 `focus_policy: None`; ADR-0032 §5). Spreading
  'on by default' spreads nothing in such a world. Whether large worlds are lived by household from
  the start is question 1 for the owner in live-scale.md §13, and Gate C does not pass. The landing
  note must say this and the proof must watch a world with the setting on.
- Question 3 for the owner (showing yesterday's day) is marked in live-scale.md as needed by L06.
  The scout takes it as settled. I did not check whether it has since been answered.
- Tests that read a day's blocks or effects right after a midnight will fail once the spread is the
  default, and none is named as such: civ-sim/tests/lamps.rs:212-228,
  civ-sim/tests/resolution.rs:566, 988 and 1131. Decide which stay on the whole-midnight position,
  and add spread cases.
- The spread position has not lived the new day at any midnight rest. A skip that stops at a
  midnight, Gate C's year-end figures and yearly records are then one household day behind the old
  way. Say so in the ADR.
- At 1x autosaves come every five real minutes, about eight simulated hours. Most autosaves of a
  watched world will therefore fall in the queue, so the half-lived save is the usual case, not a
  rare one.
- 'Owed pay' need not exist. Pay at the end of each household's day in both switch positions: the
  paying order stays the same, one saved list goes and so does one lateness rule. The scout's own
  small mend (pay at the end) and its step 3 (hold pay until the queue empties) pull against each
  other.
- Order by settlement id means the oldest places always reach springs, fuel, fares and shared stores
  before later ones. Today all resolved places come before Detailed people. Spread, the
  high-numbered ones come after them every day. Declare it and put a daily turn on the deepen-later
  list.
- Two days of blocks for every parked person add memory at a million (day_blocks,
  resolution.rs:88-101). Nobody has sized it.
- The Detailed places' waking minutes (2.0 to 2.6 s in one simulated minute, live-scale.md §3) and
  `polity_day` stay as holds. L06 alone does not make a watched world smooth, so its proof must
  report the whole day's longest holds, not only household days.
- Not checked by me: nothing was built or run. I did not follow observer commands against a
  half-lived queue, the Unreal observer, the unguarded heads of the polity, custody, faction and
  firm store functions, or whether trains and telegrams can be started from a household day.

### Held when attacked

- 900 s a day at 1x: SPEED_1X is 96 (civ-sim/src/lib.rs:51). 00:01 to 22:00 is 825 s of it, 275 s at
  3x and 82 s at 10x.
- The clock rests after a midnight's cadences and before its events (scheduler.rs:384), cadences run
  finest first, and only Day, Month and Year are subscribed (civ-sim/src/lib.rs:1310). So 'last at
  midnight' must be done in the coarsest cadence due, not as an event.
- The month's survey and the year's wealth and tastes run after the household days today
  (civ-sim/src/lib.rs:2222, 2246-2271).
- Events dated before the clock are refused, and the refusal is thrown away (scheduler.rs:226-232;
  civ-sim/src/lib.rs:2237 and 2296).
- `start_walk` schedules a step end, and a pass where there are crossings or enclosures, even inside
  a household day (population.rs:8304-8310). Each draws a tie-break.
- Only one place is half lived at a time in today's order, so `crew_held` and `alongside` need no
  keys: both are emptied at each place's close (resolution.rs:1026-1029; firm.rs:393;
  knowledge.rs:221).
- `resolving` left on would mislead Detailed neighbours: crew sessions held (firm.rs:541), learning
  beside a knower (knowledge.rs:278, 330, 357).
- Common work done at midnight goes unpaid if saved there: `work_given` is in no save code, and only
  `on_event` and `on_day` pay it (population.rs:2875, 11094, 11392). By reading, not run.
- A save made in the day already has its resolved places live the rest of that day again. Loading
  leaves everything Detailed with a reconcile due (civ-sim/src/lib.rs:1342-1343), and a setting made
  after minute 0 waits for midnight (1504-1510).
- `relating` holds handles and must be saved as ids (resolution.rs:721). Draw keys use `ctx.now`,
  for example population/ties.rs:199, so living a household with `ctx.now` at its midnight is right.
- B06's two marks behave as told: `enacted_works` is set and cleared inside a person's or the water
  trips' turn, and `tried` is compared with `midnight` (claude/trying-and-pace, resolution.rs).
- The bench's 23.5 s for 20,002 people and 13.5 s with one place Detailed are quoted rightly from
  claude/live-bench.

### Stale in the spec

- Day cadence lines: the spec cites civ-sim/src/lib.rs:2195-2207. The cadence is now :2148-2245,
  with the household days at :2222-2234.
- firm.rs and knowledge.rs lines: `run_held_crews` is now civ-agents/src/population/firm.rs:393 and
  the held-session test :541. In population/knowledge.rs, `credit_alongside` is :221 and `gate`
  reads `resolving` at :278.
- Gas light reading is at population.rs:9434-9435, not :5724.
- Keying `crew_held` and `alongside` by settlement (L05b's first commit) is not needed for L06. The
  order stays settlement id, then household, so at most one place is half lived at a time. 'Each
  half-lived place' in the save line means one place until L13.
- Waits for L02, L03, L05b and B05: not real at 50,000 people. The real waits are B06 and B29, which
  own resolution.rs.
- 25 to 40 s for 50,000 people is the young figure. L01's bench points to about 37 to 58 s in places
  of about 2,000.
- The bench's 23.5 s for 20,002 people was at 10x on the first day after loading. The 1x run with
  one place Detailed gave 13.5 s.
- Living everyone due in a minute as one event breaks the 250 ms limit at a million (about 758
  people a minute, 0.57 to 0.89 s). It must be one household an event.
- The file list leaves out person.rs (`settle_water`), population/gas.rs and wires.rs (light),
  civ-sim/src/skip.rs and focus.rs.
- day_queue.rs does not exist yet; it is a new file.
- ADR-0032's 'resolution is a run setting, never saved' and its 'dated midnight' text need amending,
  not only a new ADR beside it.
- The spec says parked walkers schedule nothing, but `start_walk` (population.rs:8304 and :8309)
  schedules a step end and passes even in a household day. That is a change to make, and it moves
  the tie-break stream once.
- The 900 s is right: 86,400 / 96 = 900 (SPEED_1X, civ-sim/src/lib.rs:51). But the window 00:01 to
  22:00 is only 825 s of it.
- The brief's decision that towns' midnight reviews are spread in L06 is work of its own, on
  civ-agents `on_day`. Leave it out of L06's first landing.

### Steps (as the reader had them)

- 0. (now) Guard `settle_water` against an earlier time. Unit test. Exact.
- 1. (after B06 and B29) Exact split of `live_household_days` into begin place, live one household
  and close place, with a `DayQueue` in the new population/day_queue.rs holding `company`,
  `relating` (as ids, not Handles), `crew_held` and `alongside`. Turn `resolving` on only while a
  household or a close is being lived. Keep `ctx.now` at the day's midnight, because draw keys, step
  dates and B06's 'tried today' mark read it. Drop only the lived household's own view instead of
  all views. Keep B06's `enacted_works` set and cleared inside one household. Digests equal.
- 2. (declared, small) Household days run last at their midnight. Do it in the coarsest cadence due
  at that instant (Year, else Month, else Day), and move `keep_holds`, the pending drain and the
  mode change with it. A plain midnight event will not do: the clock rests after cadences and before
  events, so a midnight save would find the day unlived. In the same or next commit, schedule no
  step end or pass for a parked person. ADR amendment.
- 3. (no effect while all is lived at midnight) Lateness guards. Chronicle entries carry the clock's
  minute, at `chronicle_push` and `chronicle_push_firm`. Events dated before now are set to now,
  because today they are dropped silently at civ-sim lib.rs:2237 and :2296. Gas and wire light lit
  since the day's midnight is ignored. Pay for common work is kept apart until the queue empties. A
  dealing with someone whose day is still queued must not settle their needs past the day's
  midnight.
- 4. Save section for the queue, one number, additive: the day, its resolved places, the households
  left with due minutes, owed pay, and the half-lived place's lists. Older saves read as wholly
  lived. On loading, places in the queue's day stay parked until midnight whatever the setting says.
- 5. The due minute, behind the switch: `1 + floor(c * 1320 / N)`, where c counts people before the
  household. One household an event, with its own phase and a fixed tie-break. A place's close
  follows its last household. Show yesterday's day blocks until midnight and fill today's beside
  them, with a line on the page. At the next Day cadence, live anything left first and count it.
- 6. Turn it on by default after the forty-day digests, the paired five-year run and Gate C. Record
  the bench before and after.
- 7. (B12, later) Journeys are entries of the same queue, one at a time in id order after the last
  household, from 22:00. Never one step for all.
- Deepen later, own slices: a town's midnight reviews in the queue; parts of the day at their own
  hours; gas light inside household days; splitting a large town's close; two or more places half
  lived at once (L13). A cheaper day comes straight after L06: the field scan in `task_done` for
  each repetition (resolution.rs:249-271), the whole-household clone (:723), `housed` over all
  buildings (market.rs:1014-1026), and routes after a survey.

### Touchpoints

- civ-agents/src/population/resolution.rs: `day_block` 442-453, `refresh_holds` 481-523,
  `park_resolved` 646, `resume_unresolved` 661, `live_household_days` 683-1061 (order 709-721,
  `resolving` 715 and 1054, close 1025-1052, `forget_views` 1060), `plan_day` 1116, `enact`
  1174-1251
- civ-agents/src/population/day_queue.rs (new)
- civ-agents/src/population.rs: fields 916-935, `chronicle_push_firm` 2790, `chronicle_push` 2809,
  `on_event` 2834-2877, `forget_views` 3032, `start_walk` 8197-8315, light in `end_step` 9420-9455,
  `settle` 1972
- civ-agents/src/person.rs: `settle_water` 1403-1406
- civ-agents/src/population/mint.rs: `pay_for_work_given` 513-521
- civ-agents/src/population/firm.rs: `run_held_crews` 393-421, held sessions 541;
  population/knowledge.rs: `alongside_teacher` 194, `credit_alongside` 221, `gate` 278, `practise`
  330 and 357
- civ-agents/src/population/ward.rs 34-189: a class for each new field
- civ-sim/src/lib.rs: Day 2148-2245, Month 2246-2257, Year 2258-2271, events 2274-2299,
  `set_household_resolved` 1499-1511, load defaults 1342-1343, `advance_real_in_chunks` 2069
- civ-sim/src/skip.rs 65-83; civ-sim/src/focus.rs 63-111
- civ-sim/src/persist.rs and persist/agents.rs; civ-schema/schema/tce_save.fbs;
  civ-schema/src/lib.rs:76. The number is 235 here, 236 on claude/any-drive and 237 on
  claude/trying-and-pace, so take the next free one at landing.
- civ-core/src/scheduler.rs: not to be changed. claude/clock-that-stops edits it, and saves only at
  rest.
- Tests: civ-sim/tests/resolution.rs (130, 216, 234, 367, 389, 535, 613),
  civ-sim/tests/going_on_alike.rs, civ-host/src/consistency.rs:357 (Gate C)
- decisions/0032-resolution-per-settlement.md: amendment. The highest ADR number at this head is
  0046.

### Risks

- The day is lived twice, or not at all, after loading a save made in the day. Loading makes every
  place Detailed, and a setting given after minute 0 waits for the next midnight. This is the worst
  risk, so the queue's save must land before the spread is switched on. By reading, a save made in
  the day already lives the rest of that day a second time today; not run.
- `resolving` left on between events: Detailed neighbours would take the household-day branches in
  firms and learning.
- A Detailed neighbour settles someone still queued. `settle` ignores an earlier time, so that
  person's night of sleep and yesterday's energy rate are lost. I did not list every call site; the
  builder must.
- Order changes that cannot be avoided and must be declared: springs, wild stocks, wells, sellers'
  goods, workshop jobs, hired fields and polity stores shared with Detailed people, who today always
  come after the resolved places; also gas, current, trains, telegrams, gates, fires, bands, floods
  and the time pay is made.
- The month's survey and the year's wealth and tastes will read the world before that midnight's
  household days instead of after.
- The queue's events enter the scheduler section and its tie-break stream. Without a phase and
  tie-break of their own, no digest comparison can pass for the right reason.
- B17: its tally is keyed by day index and saved, so it survives. But with the spread, resolved and
  Detailed users and the dusk evening share one tally, first come first served, and a household
  lived after dusk finds fuel and power already drawn.
- B29: the mill trip stays inside one place and keeps its order, so spreading does not change it,
  except where a Detailed neighbour grinds at the same mill first.
- Births, deaths, marriages, ordinary moves, laws and prices change only at midnight before the
  queue is made, so they are safe. A household or member gone later is passed over by existing
  checks (resolution.rs:723-733). A flood or a gate shut in the day gives later households another
  walking grid, or no route and a dropped block.
- Mode changes wait for midnight. A skip begun in the day must first finish that day's queue, and
  costs the same total as before. Turning focus at minute 0 takes places out of the queue, because
  their people are no longer parked.
- A town of 10,000: its close (`keep_company` over the whole pool) is one piece of unknown length.
  If it passes 250 ms the proof fails there.
- Arithmetic in CPU seconds a day, at 0.6 / 0.75 / 1.17 ms a person: 50,000 = 30 / 37 / 58; 200,000
  = 120 / 150 / 234; 1,000,000 = 600 / 750 / 1,170, against 900 s at 1x (825 in the window). An aged
  world may cost twice that, measured only in Detailed. So 50,000 fits even at four times the cost;
  200,000 fits one core at twice; a million does not fit. For a million, L13 must bring about 2 to 3
  times and the aged person-day must stay under about 2 ms. At 3x and 10x the window is 275 s and 82
  s, so 200,000 at 10x does not fit at all.

### Proofs

- Longest hold: 20,000 people, all places by household, on L01's bench. No single hold from
  household days over 250 ms. Today the whole midnight is one hold of 15 to 27 s. State the size of
  the largest close.
- Switch on and off, forty days including a month's end, all places by household, no works, bands or
  floods: every section equal at each midnight except the scheduler, which is compared by its
  non-queue events. Fails if a late household reads the clock's minute.
- Save at a random minute with the queue half done, load, set the resolution again as
  going_on_alike.rs does, live thirty days: sections equal at each midnight. Today's tests save only
  at a midnight. Repeat with a save inside a half-lived place that has a crew and a teacher held.
- First of the month: a household day walks the ways as surveyed that midnight. Fails before commit
  2.
- After a midnight with everybody parked, no step or pass event is pending for a parked person.
  Today there is one for each walk lived.
- Mid-queue, a Detailed crew and a Detailed pupil in the next place do as they do with no queue.
  Fails if `resolving` stays on.
- A served home lived after dusk burns its own lamp exactly as when lived at midnight. Fails without
  the light guard.
- A Detailed neighbour trades with a queued household at noon, and that household's night of sleep,
  stores and water at the next midnight equal those of a twin not traded with, but for the trade.
- Water: settle at noon, then at the midnight before; litres and clock are unchanged. Fails today.
- Common work in a household day, saved at that midnight and loaded: the household is paid. I expect
  this to fail today.
- Gas, current, a train, a gate and a crossing opened in the day: goods, money and people conserved,
  and each differing day put down to a listed cause. A skip begun and ended mid-queue: everyone
  lives each day once, by a count of person-days.
- One place Detailed: a paired five-year run by row, then Gate C no worse (it already fails today).

### Note for the builder

Goal: household days stop holding the clock at midnight. Live each household at its own minute
between 00:01 and 22:00, still dated midnight. Start after B06 and B29 leave
civ-agents/src/population/resolution.rs, and land before B12.

Work in this order, each commit green alone:

0. Guard `settle_water` against an earlier time.

1. Split `live_household_days` into begin place, live one household, close place, with a `DayQueue`
in day_queue.rs. Digests equal.

2. Run household days last at midnight, in the coarsest cadence due (Year, Month or Day), not as an
event. Schedule nothing for parked people. Declared.

3. Lateness guards: chronicle minute, late events set to now, gas and wire light since midnight
ignored, pay for common work kept apart until the queue empties, nobody still queued settled past
midnight.

4. Save the queue: day, resolved places, households left with due minutes, owed pay, the half-lived
place's company, relating, crew and teaching lists. One additive number.

5. Due minutes behind a switch, one household an event. Show yesterday's day blocks.

6. Default on after the proofs.

Rules that keep it right:

- Keep today's order: settlement id, then household. Then only one place is ever half lived, and the
lists need no keys by settlement.

- Keep `ctx.now` at the day's midnight while living a household. Draw keys, step dates and B06's
'tried today' mark depend on it.

- `resolving` is on only while a household or a close is lived. Left on, Detailed neighbours take
the wrong branches.

- Drop only the lived household's view.

- Give the queue's events their own phase and a fixed tie-break.

- At the next midnight, first live anything left, and count it.

- Keep whole-midnight as the other switch position: same code, every due minute at midnight.

Do not live a whole minute's people in one event: at a million that is 0.6 to 0.9 s. Do not finish
the queue when saving. Do not add a second resolution setting to the save; the list is one day's
unfinished work, and ADR-0032's amendment must say so.

Declare in the ADR: Detailed neighbours, dusk gas and current, trains, fires, floods and gates now
come before later households; the month's and year's records come before household days.

Leave out: towns' reviews in the queue, parts of the day at their own hours, gas light in household
days, splitting a town's close. Spreading does not make the day cheaper, so skips gain nothing. The
cheaper day is the slice after.

### Note for the reviewer

Check first: a save made mid-queue lives on alike, including inside a half-lived place, with the
resolution set again after loading. Then: `resolving` is off between events; `ctx.now` is midnight
while a household is lived; no parked person has a pending step; nobody still queued is settled past
midnight by a neighbour (ask for the list of call sites). The digest proof must say how it treats
the scheduler section. The hold must be measured with a town's close included, not only households.
Commit 1 must be exact by digest and commit 2 declared. The save number is free only at landing:
branches already hold 236 and 237. Figures above 20,000 people are arithmetic, not measured.

### Not checked

- Nothing was built, run or tested. Every proof and every effect of the new design is by reading.
- All seconds above 20,002 people are arithmetic from single runs of L01's bench on a loaded
  machine. The cost of an aged household day has never been measured; 'twice' comes from Detailed
  worlds.
- How long a large town's close takes, and how the household day splits into weighing, blocks and
  routes at this head. The only split I have is a quotation in the prep note.
- The full list of places where one person's act settles or feeds another who may still be queued.
  My search for `settle` calls returned nothing useful, so the builder must make this list.
- Whether trains and telegrams can be set off by a household day itself (trains.rs, telegraph.rs
  were seen only by their schedule lines).
- B29's code does not exist yet, so its place is judged from its prep note. B17 was read only for
  how its tally is keyed, dropped and saved, not how each use draws from it.
- B06's changes were read only as the difference in resolution.rs. Its final form may still move.
- The claim that a save made in the day already doubles that day in resolved places today is from
  reading `set_household_resolved` and the load defaults, not from a run.
- The pay lost at a midnight save is inferred from `work_given` being absent from civ-sim/src and
  the schema.
- Observer commands given in the day (a flood, a fire, sent families) against a half-lived queue
  were not followed line by line.
- The Unreal observer was not read for its use of day blocks.

## B09. Food for those who do not farm

### State

Not ready to build whole. It waits for B17 and L01 (both edit population.rs and life.rs; B17 also
market.rs and firm.rs), B08 (market demand rules, a buyer's means), B20a (fields read their own
crop) and L10 (goes before B09 in population.rs, live-scale-slices.md:165). The plough part also
waits for B20d's beasts. The first five steps need no plough and can land as soon as B08 and B20a
are in. With hoes alone, expect a minority living by pay inside a village, not a town: a town of
2,000 needs steps 7 and 8 and B12's carried food; 10,000 does not fit today's map.

### Can start now

- A reading, no kernel edit: for the five default sites, hectares breakable within 30 minutes and
  hectares packed by 50 m and 100 m fields, sited at random as now and sited beside an existing
  field. New example file only (kernel/crates/civ-sim/examples has reach.rs to copy from). It
  decides whether step 7 is worth more than larger fields.
- The failed-harvest scene in a new test file, kernel/crates/civ-sim/tests/pay.rs, first run on
  today's code, so the baseline of who goes hungry or leaves is recorded before anything changes.
  Run it only when cores are free.
- Correct the spec's stale lines (see stale) in docs/briefs/breadth-first-slices.md and
  breadth-first.md.

### The choice, as the reader put it

How to remember three years of food demand. (a) A few numbers per household: food given for goods or
work this year, food had that way this year, a sale aim blended by a third each year, and the share
of its own need it still grows. (b) Only the settlement's tally, shared over its farmers: monthly
sales for 240 months are already kept and saved (market.rs:14, :111; tce_save.fbs:1062). (c) A full
three-year record per household and good. I recommend (a). It is constant work per household, one
hook in transfer() feeds it, it gives the 'fed by pay or purchase' row that arc.rs:143-144 says
nobody counts, and only it can say which family is a seller and which lives by pay. (b) makes
everyone the same half-seller; (c) costs household x good for little. The same numbers serve the
pay-as-food limit, so no second record is needed.

### The sceptic's verdict, which stands

Take (a), a few numbers per household, but in a smaller and different form. (b) cannot tell a seller
from a buyer, and (c) costs more for little, so the choice of place is right. As written it would go
wrong in five ways. The counts are gross, so a trader reads as both farmer and pay family. Wages
through a workshop are lost on the giver's side. The history vanishes at every move. 'Short'
measures a store target of about 449 days and not hunger. The one shared food wait would close the
market to the people it should protect. I would save three numbers: food had for work or goods this
year, net of what was resold or put into a workshop; the same for last year; and food sold from the
family's own threshing, blended over years. Add the stepped own-grown share only when sowing uses
it. Copy them on a move and split them at a marriage. First push: these records and the arc's row,
with decisions equal, plus counts of landless families and of grain on offer by month. Second push:
count last year's food by pay only in `pressed`, the outlook door and credit. Leave market.rs:863,
population.rs:5705 and spare_food_of on today's long wait, so a pay family still buys and earns all
it can. Third push: the sale aim with the stepped own need, sellers and pay families together, own
need first and unmet food divided among farms. Then record what happens. Put moving for pay after a
saved wage impression exists. Make siting beside a field, and the plough and machines, slices of
their own. Deepen later: grain on offer as a cap, dealers, granaries, tenants who sell. By hoe this
gives a minority living by pay in a village; no town should be promised. It is not ready to start
whole. The siting reading and the baseline failed-harvest scene are fair to prepare now, but run
them only when cores are free.

### Refuted: do not build from these claims

- **Claim:** Step 1 and 5: one function food_wait_days(household), shortened by the proven pay
  share, for market.rs:863, population.rs:5705 and :2098, life.rs:859, polity.rs:2075 and
  seed_probe.rs:337. **Truth:** As a digest-equal refactor it is fine. As the lever for step 5 it is
  the most dangerous line in the plan, because three of these readers are what drives a family to go
  and get food. market.rs:863-866 sets food_keep, and food_short is keep less food held
  (market.rs:3895-3902). When that is zero every food offer is shut to the buyer (short_kcal <= 0 at
  market.rs:1839 and :1889). firm.rs:1122 then stops weighing a wage in grain as food, and the lean
  pull in Trade and Hire falls (decide.rs:1980-1984, :2112-2117, from population.rs:5704). A pay
  family with a month's food could not buy cheap grain in autumn even with goods to pay, and would
  want to earn grain less. It would meet spring with a month in store, when offers are fewest. Two
  waits are needed: how long food should last (buying, earning, sparing: unchanged) and whether the
  family is in trouble (pressed, the outlook door, credit: pay counted).
- **Claim:** Step 3: record food asked for and not found when a family is short and no food is
  offered, never more than it could pay for. **Truth:** 'Short' in the code is a store target, not
  hunger: food below 1.25 x (days to harvest + 30) (market.rs:28, :863-866, :3899-3902). On 1
  September that is about 449 days of food by my arithmetic (sow from day 80, grow 120, 7 days in:
  farm.rs:235-263, emmer.toml). A farm that gets 80 % of an ordinary harvest holds about 406 days
  and would post unmet food. In such autumns most farms would, and the sale aim would chase it. Any
  unmet above 0.5 kg also pushes every food ask up at each weekly review (market.rs:1467-1493,
  reviewed_ask :237-246), and the memory only halves in 30 days (early_farmers.toml, memory_days).
  The means cap does not help: farms hold spare goods. Count only food missing within a short
  horizon, such as days not covered before the next pay or harvest.
- **Claim:** Step 2 proof: food given equals food had across trades and wages, by counting Barter,
  Sale and Wage legs leaving and entering households, and Owner draws. **Truth:** False as soon as a
  workshop hires. The owner's grain goes household to firm by Owner (firm.rs:775-800, :1385-1410),
  then firm to worker by Wage (firm.rs:1425-1431). The worker's food is counted as had, and no
  household is counted as giving it. So grain grown to pay workshop hands never enters the owner's
  sale aim. The common pay of a polity is the same (mint.rs:581). Owner legs also go both ways, so
  capital put in and drawn back, or handed back at closing (firm.rs:1525-1541), would count as pay
  unless netted. A load bought for a boat or cart goes to a consignment, not a household
  (market.rs:2262-2288).
- **Claim:** The counts say 'which family is a seller and which lives by pay'. **Truth:** Gross
  counts cannot. An errand on foot to sell at home buys into the household's own store under Barter
  (market.rs:2205-2219, :2276-2304), and grain may be fetched so (can_offer accepts it,
  market.rs:261-266). A trader who fetches 500 kg and sells it gets a sale aim of 500 kg and also a
  high 'fed by purchase' share: it is told to sow more for sale and less for itself. Counts must be
  net of food bought to resell, or the sale aim must be bounded by grain the family itself threshed.
- **Claim:** Tally Barter, Sale and Wage, never Gift, Relief, Lent or Levy (Rent is not mentioned).
  **Truth:** The default regime lets fields for a quarter of the crop
  (content/core/regime/household.toml: use = holder, lease allowed, holder_share 0.25), paid in
  grain under Channel::Rent (population.rs about :10270-10302, letting.rs:435). A tenant must grow
  more than its need to pay it, and a holder can live by it; need_ha knows neither
  (land.rs:264-280). Step 2 must say what rent is. Fares and carers' fees are also paid in food
  (transit.rs:522, sickness.rs:1035-1045).
- **Claim:** Step 6: moving weighs 'pay it has heard of' there; files moving.rs and history.rs only.
  **Truth:** No pay is heard of. What a family keeps of another place is the share fed, spare food,
  homes and the day (places.rs:253-258). Wages have no record in reports.rs, and in word.rs only
  unpaid and repaid wages are news (word.rs:55-61). Step 6 needs a new saved field on that
  impression, filled by visits, or the term is always zero. Visits are not taken in
  household-resolved days (resolution.rs:149-160), so there it stays empty until B12.
- **Claim:** Not checked: whether giving-up and yearly moves complete in household-resolved days.
  **Truth:** They differ, and it matters. The yearly review moves the household at midnight without
  walking (moving.rs:60-93, relocate_as at :182), so it works in both day modes. Giving up makes a
  pending move that people must walk (giving_up.rs:1420-1510), and Move is in NOT_TAKEN
  (resolution.rs:159), so it does not complete there.
- **Claim:** Four numbers per household are enough, with transfer.rs, person.rs, persist/agents.rs,
  the save schema and arc.rs as the files of step 2. **Truth:** moving.rs and life.rs are missing. A
  move makes a new household with a new id and copies only chosen fields (moving.rs:562-590), a
  marriage makes one from nothing (life.rs:1976-2003) and so does an exile (moving.rs:741). As
  planned, a family that moves for pay arrives with no history of pay: again judged against a
  harvest it will never have, again pressed. Say who inherits: a move copies all, a new couple takes
  a share by members, as stores and fields are shared.
- **Claim:** Step 5: own-grown share may fall by at most a set step a year; the food wait shortens
  by 'the same proven share'; proof: a landless family that had 80 % by pay last year does not
  reconsider. **Truth:** These are two different numbers and the plan joins them. A landless family
  already grows nothing, yet starts at share 1. With a yearly step it stays pressed for years, so
  the proof fails if the wait uses the stepped share. The step should bind only the sowing plan
  (sowing.rs:95-107, need_ha). The food fact should be last year's real share at once.
- **Claim:** Food counts 'only up to grain on offer now', and with none on offer the family
  reconsiders. **Truth:** Offers are what sellers hold beyond their keep, reviewed weekly
  (market.rs:1107-1138), so in a lean spring they can drop to nothing at one review. Every pay
  family then swings together from a month to the whole wait, and the outlook door opens at the next
  weekly night (life.rs:795-885; outlook_short 0.5 and outlook_review_days 7,
  early_farmers.toml:1260-1261). That empties a place of its paid families in the hungry season. The
  same grain is also counted by every one of them unless divided by the buyers short of food.
- **Claim:** Steps 4 then 5, each its own push, with the land review meeting every family's own need
  first. **Truth:** In that order step 4 is weak for as long as step 5 is absent. A landless pay
  family has the full member need and works no ground, so it is furthest short and picks first
  (land.rs:404-416), and a field a farmer holds beyond its own need is let to it (land.rs:440-452,
  :483-489). With own need put first, the pay families strip the sellers. Land the food facts and
  the stepped own-grown share before or with the sale aim.

### Left out by the reader

- Would sink it: buying, earning and sparing must keep today's long food target. Only 'in trouble'
  tests may count pay. The plan has no test that a pay family still buys grain in autumn with a
  month in hand.
- Would sink it: no way for a pay family to hold a year's food is discussed, though today's rule
  already lets it buy up to its keep whenever it has goods to pay with. Keep that; it is the best
  protection against the failed harvest.
- Would look built and change nothing: step 6 without a saved record of pay at a place, and visits
  to fill it.
- Would look built and change nothing: a pay family needs steady grain on offer. By content numbers
  a farm at average yield offers only about 70 days of its own food after harvest, and one at 80 %
  offers none, because the keep is about 449 days. Print grain on offer by month and the number of
  paid families it could feed before step 5 is judged.
- The household history must pass through moves, marriages and exile, with a test for each.
- How a yearly rollover is found: the review day in the code is weekly (review_days 7, id plus day).
  Name the yearly key, for example the residence review's own day (moving.rs:79-82), and what a
  family younger than a year reads.
- The settlement's unmet food must be divided among those who could sow for it. If each farm takes a
  tenth, forty farms sow four times what was missing.
- Not every reader of the food target is listed: custody.rs:272 and notes.rs:176, :374 use
  food_keep; places.rs:172, :562, ferry.rs:749 and population.rs:5430, :9853 use spare food. The
  landholding need is also read at population.rs:5942 (near_enough) and founding.rs:266. outlook has
  thirteen or more callers.
- Common store: relief counts only where a member knows the law (life.rs about :843-857), and the
  levy takes a share of threshed grain. A pay family pays in nothing and draws relief. The plan
  leaves this unchecked; the failed-harvest scene should run with and without a common store.
- A workshop pays in whatever spare good suits it, not grain (plan_wage_for's choice of `pay`). Pay
  in cloth or pots feeds nobody until it is traded, so scenes must include a family paid in goods.
- Step 7 will mostly raise what one hearth feeds by hoe, and it changes every default world. It is a
  separate slice; it should not sit between the food steps and their judgement.
- Step 8 is three pushes waiting for B20d and B05. Give it its own slice, so B09 can close without
  the plough.
- Not checked by me: nothing was built or run; the wording of B08 as it will land; the builders'
  uncommitted work; how war, factions, duties and privileges would react to a changed outlook; how
  often a default world has a landless family at all, which should be counted before building.

### Held when attacked

- A family sows for its members only: need_kg at population.rs:5963, plan_sow_ha at
  sowing.rs:95-107, need_ha at land.rs:264-280. wants_new_field stops at that need
  (farm.rs:396-400).
- With nothing sown, days_to_harvest invents a harvest from the crop's calendar (farm.rs:235-263),
  and all eight readers named are the real ones in the crate.
- Pressed, the weekly outlook door and borrowing: polity.rs:2067-2078, life.rs:795-885, credit.rs 'A
  household with no field brings in no harvest to repay from ... continue'. That skip comes before
  borrow_from_store, so landless families cannot borrow from the common store either.
- Unmet demand is recorded for tools and salvage only (market.rs:1169-1202). A short family buys at
  most 20 kg a trade, out of what it holds beyond its keep (market.rs:1892-1897; carry_kg 20).
- Trade, Hire and Ask are lived in household-resolved days; Visit, Fetch, Carry, Mill and Move are
  not (resolution.rs:105-160). Trade and Hire are once a day there (:164-174).
- The 73 of 180.6 ha: PROJECT_PLAN.md:14919-14921 and :19512, for one hearth of world 2. The cited
  :18719 is stale.
- Random siting is the main loss: 24 draws, 2 m gap (farm.rs:19, :943-1050). My own small packing of
  a clear 180.6 ha square gave 85-87 ha for 50 m fields and 93-95 for 100 m; with 5 % broken up,
  71-76 and 60-68. Side by side, a 50 m field takes 56 m because it must be centred on an 8 m cell:
  80 % at best, 144 ha in my square. Broken ground cut that to about 101, so expect far less than 80
  % on the real map.
- Food arithmetic, checked from content: 0.405 ha a person by the cautious plan, 0.315 at average
  yield. 2,000 people need about 810 ha, 10,000 about 4,050. One worker prepares and sows about 0.96
  ha in the window. These agree with live-scale.md's 150 to 270 people a hearth by hoe.
- Hiring stops at max_hire_hours 21 (early_farmers.toml:420, firm.rs plan_wage_for), and grain
  earned in 21 h a week feeds about one and a half people.
- Reasons 38 and 173 are defined and unused outside history.rs. LIVE is empty (effects.rs:70). Good
  `field` is read by no rule (good.rs:79-82). The arc's fed_by_pay_or_purchase is always None
  (civ-host/src/arc.rs:143, :678).
- Order of work: B09 waits for B08 and B20, and L10 goes before it (live-scale-slices.md:165).

### Stale in the spec

- PROJECT_PLAN.md:18719 now holds M8 text on homes' reach. The lattice record is at :14905-14921 and
  the decision at :19512. The numbers are right: 180.6 ha breakable (28,225 cells of 8 m), about 73
  ha packed, 293 fields, world 2. Same wrong line in breadth-first.md:58, :370, :394 and
  breadth-first-slices.md:18, :485, :672.
- 'About 100 m behind a plough, so less ground falls between fields' is mostly wrong. The gap is
  only 2 m. The loss is random siting: find_site (farm.rs:943 on) tries 24 random cells and every
  cell under the square must be breakable. My toy packing of a clear 180.6 ha square gave about 86
  ha with 50 m fields and 86-94 with 100 m; with 5 % of the ground broken up, 75-79 against 67-80.
  Larger fields hardly help and can lose. Siting beside an existing field would: 50 m on a 56 m
  pitch is 80 % at best.
- 'A town can never pass about 240 people' is arithmetic for one hearth. From the content I get 180
  people on 73 ha by the cautious plan (0.405 ha each) and about 230 at average yield (0.315 ha).
- farm.rs lines have moved slightly: need_area_ha starts about :106, plan_area_ha :209.
  moving.rs:201-254 is still right, and has no term for pay.
- fields.rs:505-544 (season_kg, harvest_kg), its call at about :722 and land.rs:110 are right. The
  soil allowance is not at civ-land/src/lib.rs:1498, which is now water_effect; find `allowance` by
  name.
- B02's `field` exists (civ-content/src/good.rs:79-82) and is 'read by no rule yet'. The verbs work,
  season and soil exist but LIVE is empty (effects.rs:70); work_factor and the growth terms wait for
  B05.
- The rate limit of 4 is at civ-content/src/activity.rs:184-186.
- Reason 38 is `Pay`, 173 `CannotPay` (history.rs:262, :272): both reserved, unused.
- 'Cattle pull the plough': content/core/crop holds only emmer and there are no beasts.
  wave-d-prep.md:48, :148, :196 finds well under one ox a family, so teams must be lent within the
  place from the first version.
- 'A carry-over store of grain meant for sale' needs no new store: a family already offers what it
  holds beyond its keep (market.rs holding_with :847 on), and sheltered grain halves only in about
  4,900 days.
- 'Demand' is not only unrecorded: market memory halves in 30 days, so today's unmet figure cannot
  be the three-year record by itself.

### Steps (as the reader had them)

- 1. Exact, digests equal. One function `food_wait_days(household)` for how long food must last,
  used by market.rs:863, population.rs:5705 and :2098-2106 (harvest_wait, so spare_food_of),
  life.rs:859, polity.rs:2075, seed_probe.rs:337. One `farm_need(household)` for own need, used by
  population.rs:5963, sowing.rs:95-107, land.rs:268-280. Leave the credit due date (credit.rs:152)
  and seed keeping (sowing.rs:80, :179) on the true harvest.
- 2. Record only; save number the next free at landing (238 or later). In transfer()
  (transfer.rs:428), count edible kcal leaving and entering a household by Barter, Sale and Wage,
  never Gift, Relief, Lent or Levy; count Owner draws from a workshop too. Roll over on the
  household's own review day. Fill the arc's 'fed mostly by pay or purchase'. No decision reads it:
  lives equal.
- 3. Record food asked for and not found, in the unmet slots already saved, when a family is short
  and no food is offered in its settlement, never more than it could pay for beyond its keep. Follow
  B08's rule for means. Check the other readers: asks (market.rs:1467 on), fetch-to-resell errands,
  firm wages (firm.rs:934).
- 4. Farm to sell. The yearly sale aim becomes two thirds of last year's aim plus a third of what
  was given for goods and work, plus a small share of the settlement's unmet food, bounded by the
  hands left after its own need. farm_need includes it, so sowing, new fields and the land review
  agree. The land review meets every family's own need before any sale aim. Field work's `room`
  (population.rs:5962) must not count grain held for sale. NUDGE: years, share of unmet.
- 5. Live by pay. A family's own-grown share may fall by at most a set step a year, never below one
  minus the share of its year's food it really had by pay or purchase, itself capped by grain on
  offer now. The food wait shortens by the same proven share, with a floor in days. `outlook`
  (polity.rs:1996-2040) gains bought food as its own field, so credit and moving can read it.
  Families without fields may borrow against that pay; today weigh_borrowing skips them. NUDGE: cut
  step, floor. The failed-harvest scene lands here.
- 6. Moving. move_worth adds pay heard of there against pay here, less the food risk (grain on offer
  there); reason 38, and 173 when it could not pay. Only for places the family knows and pay it has
  heard of.
- 7. Site a new field beside an existing one where it fits: replace some of the 24 random tries by
  spots next to fields already near, same count, own draw. Its own paired run. Report packed
  hectares against 180.6 for world 2.
- 8. After B20d and B05: iron plough and lent teams, `work` live, rate limit 60 for effects, field
  side from the tool held; then seed drill, reaper and thresher; then `season` and `soil` live with
  the light ceiling and nitrogen balance. Three pushes.
- Deepen later: bread and flour sellers, price of land, tenants who farm to sell, town granaries,
  food bought by travelling (B12), more than one grain, commuting to farther fields (B23).

### Touchpoints

- A family that farms to sell, today: need_kg is its members' need only (population.rs:5963) and
  wants_new_field refuses once that is met (farm.rs:390-400); plan_sow_ha the same
  (sowing.rs:95-107); the yearly review gives or lets its fields beyond that need to others
  (land.rs:297-440). It sells only an accidental surplus above 1.25 times the wait to harvest plus
  30 days.
- A family that lives by pay, today. (1) With no field sown, days_to_harvest invents a harvest from
  the calendar (farm.rs days_to_harvest). (2) So it must keep most of a year's food before it counts
  as unshort, and is always `pressed` (polity.rs:2067-2078), which raises the food-short issue for
  the place. (3) Weekly, the outlook door reopens giving up when food covers under half that wait
  (life.rs:795-885). (4) It is never lent to: a household with no field is skipped (credit.rs
  weigh_borrowing). (5) The land review treats it as furthest short and pushes ground on it. (6)
  Hiring is capped at 21 h a week a firm (firm.rs:1034) and firms hire for tools. (7) Food it cannot
  find is recorded nowhere (market.rs:1175-1200 covers tools and salvage).
- What already works: weekly offers of spare grain with asks falling as stores grow; a short family
  buys up to 20 kg a trade with what it holds beyond its keep; wages in grain are weighed as food;
  hired reaping, threshing and sowing are paid in grain; relief, asking neighbours, monthly sales
  history. Trade, Hire and Ask are lived in household-resolved days (resolution.rs SHARED); Visit,
  Fetch, Carry, Mill and Move are not (NOT_TAKEN).
- B20a: every need and seed function takes the field's own crop; the sale aim is in the staple only,
  in kcal. B20 owns sowing.rs first. The seed kept at threshing (population.rs:10183-10191) must
  include the sale aim, or sellers run out of seed.
- B08: it owns what a buyer's means are and how posted demand is summed; B09 adds food to that, no
  second rule.
- B11: owns hours and wages. My arithmetic: 21 h a week at half of value added buys about 400 kg of
  grain a year, food for one and a half people. Until B11, most pay families need two earners or a
  workshop of their own, so test with that.
- Files by step: transfer.rs, person.rs, persist/agents.rs, tce_save.fbs, civ-host/src/arc.rs:143,
  :678 (2); market.rs (3); farm.rs, population.rs, sowing.rs, land.rs (4); life.rs, polity.rs,
  credit.rs (5); moving.rs, history.rs (6); farm.rs (7); effects.rs, good.rs, fields.rs,
  civ-content/src/activity.rs, content/later (8).

### Risks

- Can 2,000 people be fed? By content numbers they need about 810 ha planned (630 at average yield).
  One hearth has 180.6 ha in reach, 73 packed: 9 % of it. Fully packed it would feed 450-570. So
  most food must come in: about 1,250 kg a day for 1,800 people, some 62 foot loads of 20 kg or 8
  handcarts of 150 kg with two people each. That is possible only if ten or more villages have a
  surplus, which hoes hardly give.
- 10,000 need 4,050 ha (3,150), more than a clear circle of 30 minutes' walk holds (about 700 ha off
  trail, 1,960 at 5 km/h). At today's surplus it would take more hearths than the about 20 that fit
  the present map (live-scale.md section 9). Needs plough, wider reach, carts, B13 and a larger map.
- Hands, not only ground: one full worker can prepare and sow about 0.96 ha in the 67-day window,
  food for about 2.4 people by the cautious plan. A family with two workers of five barely feeds
  itself. Sellers will be few before the plough.
- Sellers take scarce ground from the hungry on a full lattice. Own need must come first in the land
  review and in marking new fields.
- A bad harvest hits twice: sellers keep their own first (rightly), so buyers find nothing. The
  proven-pay cap, the yearly cut limit and the floor of days are the safety; none may be loosened to
  grow a town.
- A shorter food wait lowers stores of ordinary families who buy a little, so hunger rows can worsen
  in default worlds. It is the riskiest commit: push it alone.
- Two spare-food rules would clash if a pay family's shorter wait made it look rich to askers and
  lenders. Test that spare_food_of never offers a pay family's working store.
- Cost at scale: review_household_offers already scans all households' offers for each household on
  review. Use the offer index and one tally a settlement for grain on offer; no new all-household
  pass at midnight.

### Proofs

- Step 1: exact digests in both day modes against the parent commit.
- Step 2: over a scene, food given equals food had across trades and wages; a gift or relief moves
  neither; saved and loaded alike; decisions equal to the parent. Fails today: no count exists.
- Step 3: a short family with a sickle to spare in a place with no grain on offer leaves unmet food;
  the same family with nothing to pay leaves none. Fails today for the first.
- Step 4: a family with spare hands that sold 500 kg a year sows more the next spring than its twin
  that sold none, keeps seed for it, and the land review leaves its fields while nobody lacks their
  own need, and takes them when somebody does. Fails today: both sow alike and the review strips the
  seller.
- Step 5: a family with no field that had 80 % of last year's food by pay, with a month's food and
  grain on offer, does not reconsider leaving and is not `pressed`; with no grain on offer it does.
  Own sowing never falls by more than the step in one year. Fails today: it always reconsiders.
- The failed-harvest scene: ten farming and four paid families, one harvest cut, two years, both day
  modes; report by family who went short, borrowed, sowed again, left or died. It must show no paid
  family starving while grain was on offer it could pay for, and must not assert that nobody goes
  hungry.
- Step 6: of two known places alike but for pay, the one with pay wins only when grain is on offer
  there; reason 38 on the receipt.
- Step 7: packed hectares for world 2 above 73, every field still gapped and breakable.
- Step 8: same field ploughed in fewer hours; two families share one team, no beast in two places at
  once; nitrogen in equals out plus change; no crop above the light ceiling.
- Paired dashboards after steps 4, 5 and 7, default start and a late start. Hunger and deaths
  decide; report households fed mostly by pay, largest settlement and food bought.

### Note for the builder

B09 lets some families farm to sell and others live by pay. Build after B17, L01, L10, B08 and B20a.
The engine never sets how many do either: it follows from hands, ground, wages and grain on offer.

Today a family plans food for its own members only (population.rs:5963, sowing.rs:95-107,
land.rs:268-280). Any field beyond that goes to others at the yearly land review. A family with no
field is judged against a harvest it will never have: farm::days_to_harvest falls back to the
calendar. So it hoards, counts as pressed, reconsiders leaving weekly, and cannot borrow (credit.rs
skips families without a field).

First commit, digests equal: one function for how long food must last, one for what a family means
to grow, and all readers moved to them (market.rs:863, population.rs:5705 and :2098, life.rs:859,
polity.rs:2075, seed_probe.rs:337). Leave loan due dates and seed keeping on the real harvest.

Then save a few numbers per household, counted in transfer(): food given for goods or work, food had
that way, a sale aim blended by a third a year, and the share of its own need it still grows. Update
them on the household's own review day, never for everyone at one midnight.

Then, each its own push: unmet food demand, never above what the buyer can pay; the sale aim in
sowing, seed and land review, own needs always first; pay counted as food, only the share really had
last year and only up to grain on offer now, with a yearly limit on cutting and a floor in days; pay
in move_worth (reasons 38 and 173).

Larger fields do not fix the ground. The loss is random siting, not gaps: 73 of 180.6 ha are packed
because find_site tries 24 random spots. Site new fields beside existing ones, as its own commit
with its own paired run.

Plough, lent teams, drill, reaper, thresher and the verbs come last, after B20d and B05. A place has
under one ox a family, so teams are lent from the start.

Do not promise a town. By hoe one worker feeds about 2.4 people, and one hearth 180 to 230. 2,000
people need about 810 ha and carried food (B12); 10,000 do not fit the present map. Record what
happens.

Hiring stays at 21 hours a week until B11, so scenes need two earners or a workshop.

Log NUDGE for years blended, share of unmet, yearly cut, floor days. Never weaken a hunger test. If
hunger rises in the paired run, hold the commit.

### Note for the reviewer

Check first that commit 1 is digest-equal and that loan due dates and seed keeping still use the
real harvest. In the counting commit, gifts, relief and loans must not count as pay. In the land
review, no sale aim may take ground from a family short of its own need. In the pay commit, the
share counted must be last year's real food, capped by grain on offer, and the yearly cut must hold
after a load. Ask for the failed-harvest scene's list by family, in both day modes, and its baseline
from before the change. Look for new passes over all households at midnight. Hunger rows of the
paired dashboards decide; a larger settlement alone is no success. Field siting is judged on its own
pair.

### Not checked

- Nothing was built, tested or lived. All people-fed, hours, loads and wage figures are my
  arithmetic from content/core; the packing figures come from a small toy script on a clear square,
  not from the engine's map.
- How many default sites match world 2's 180.6 ha; only that one hearth is on record.
- Whether giving-up and yearly moves complete in household-resolved days, where the Move activity is
  not taken.
- The wording of B08's means rule as it will land, and L10's exact edits to population.rs.
- Whether a firm's food income drawn by its owner always goes through the Owner channel; I saw the
  calls, not every path.
- Common store levy and relief rules beyond the relief term in life.rs, and the other readers of
  outlook (war, factions, patronage, duties, privileges, founding), which step 5 must leave
  unchanged.
- The light ceiling against emmer's present yield.
- The builders' worktrees: only the lists of committed changed files, not uncommitted work.
- mill-and-scale-prep.md and most of wave-b-prep.md were read by heading and search, not whole.

## B13. Health, births and chemistry

### State

Not ready as written. Most of its rows would be built and change nothing, and three things it leans
on do not exist: wounds that kill later, illness that arises by itself, and a couple's choice about
children.

WHAT A LIFE IS TODAY

- Birth: an open woman living with her partner draws a daily chance (0.10 a month at her best ages),
then a pregnancy, then 20 months (sd 7) of recovery. Nobody chooses a number of children.

- Illness: only cholera, dysentery and smallpox exist, and no world has them until the observer
brings one.

- Wound: a blow kills on the spot by a draw or costs 3-21 days off work. Nothing kills later and
nothing is treated.

- Death: one unnamed baseline draw (1q0 216, 5q0 358 per 1,000; e0 34), hunger, childbirth, and rare
violence, collapse, fire and water.

WANTED, MADE AND USED?

- Soap (B05): yes. It is wanted as comfort, so a health effect can ride on it.

- Treated water: only if the vessel also `serves` something. Lowering water doses alone is inert
without an outbreak.

- Dressings, spirits, sleep for surgery: inert, nothing to treat.

- Sulfa, antibiotic: nothing in the default world but the baseline and childbed fever; nobody would
want or make them for `health` alone.

- Contraception: yes, but only with a couple's choice, a want and a conception factor written for
it.

- Fertiliser: slight. Soil nitrogen does not bind on fresh ground.

- Acids, dyes, rubber, plastics: no use of their own (E3010), or only B05 comfort.

- Oil fuel, tractor: inert. Engine and motor spirit moved to B23, and I read no slice that drives
field work.

It waits for B05 (health hook, worth, soap) and is better after B06. It does not need B25.
Fertiliser alone needs B09.

### Can start now

- Step 1 only: name the shares of the baseline hazard in content and add a pure function in
  demography.rs that scales them. It is neutral, does not touch B05's or B06's files, but takes a
  content API number at landing.
- Rewrite the B13 spec: drop wounds, surgery, tractor, dyes, rubber and plastics, fix the file list,
  change the waits to B05 and B06.
- Nothing in life.rs mortality, population.rs or civ-land fields.rs until B05 has landed: B05 owns
  those hooks.

### The choice, as the reader put it

How should made things lower deaths?

A. As specified: medicines, surgery, chemistry, tractor. Large, and most rows have no risk to lower
or nobody who wants them.

B. Coarse: split today's baseline into a few named risks, and let goods people already want for
comfort (soap, then a water filter jar) lower one of them. Add a couple's choice to have no more
children now, open only where a technique is known.

C. First model wounds and everyday disease, then medicines. Truest and dearest: daily episodes for
everybody at 50,000 to 1,000,000 people.

Recommend B. It lowers deaths through things made, sold and worn out under B05's rules, costs one
factor on a draw already made, and needs no new save. C goes on the deepen-later list; medicines
follow it.

Ship health and births in the same batch. Fewer deaths without chosen births only turns illness
deaths into hunger and leaving.

### The sceptic's verdict, which stands

Option B is the right direction, but its order and size need changing. A is mostly inert. C costs
daily episodes for everybody and belongs on the deepen-later list.

As recommended, B would probably land green and change nothing. Soap waits on lamps and 20 kg of
game meat a kilogram, the illness trouble cannot see an illness death, and nobody has a stated way
to find the birth craft.

I would choose a smaller B:

1. After B05, B06 and B20, one commit: author the baseline's shares, including an 'other' share
nothing lowers, and make `health` live. The factor goes in both of mortality()'s draws, scaled by
the share of people served.

2. Soap lowers the gut and fever share. Paired run from a taught start, judged first by counts made
and held.

3. Births: the neutral factor, then the craft, tried at everyday work and answering hunger, with the
couple weighing living children, her age and food. No contraceptive good at first.

Drop the water filter jar. Replace step 5 with the plain rule that any death at home not from
hunger, age or violence is a trouble, or leave it for later. Age can be judged from the person's
years, not from the saved cause.

Births can go before soap: they do not depend on fat, and they are the half that eases a full
valley. Do not hold either back for the other, and do not call one batch a safeguard. Nothing in B13
is worth starting now except rewriting its spec.

### Refuted: do not build from these claims

- **Claim:** Step 5: after B06, a death at home from illness or childbirth counts as trouble, so
  soap, filter and clean hands are sought. **Truth:** This cannot be built beside step 2, which
  keeps the saved cause Unspecified. Every baseline death is Cause::Unspecified, labelled 'illness
  or accident' (kernel/crates/civ-agents/src/history.rs:581-600, :639; demography.rs:93-94). A look
  at a household cannot tell gut fever from a mishap or old age. In a default world only childbirth
  would count, at 0.75 % of births (early_farmers.toml:281). Either any Unspecified death counts,
  openly, or the share that killed is drawn and named in the death's chronicle key, as die_named
  does for 'disease:cholera' (population/life.rs:516-518).
- **Claim:** Step 7: a technique of sparing births, unknown to founders, gives couples a choice.
  **Truth:** The plan never says how anyone finds it, so it could be built and change nothing. A
  technique is found only through its `tried_in` work or by trying
  (population/knowledge.rs:419-433). B06's troubles are spoiling, work, a lacked good, and four
  hazards: fire, flood, illness, hunger (b06 worktree, civ-agents/src/params.rs:821-830;
  population/trying.rs:331-350). None is 'too many mouths'. Curiosity picks only among techniques
  tried at work the household has done (trying.rs:354-376). It must therefore name everyday work and
  answer `hunger`. A later-pack technique must also name a skill as its domain or it is refused
  (civ-content/src/lib.rs:763-772).
- **Claim:** Nothing ties births to the death rate; with the health effect on and the technique
  unknown, births are unaffected. **Truth:** They are already tied, correctly. When a nursing child
  dies, the mother's recovery is cut to two months (population/life.rs:569-583;
  weaned_recovery_months = 2.0, early_farmers.toml:324-325). Saving infants lowers births by itself.
  In my own cohort arithmetic from the content's rates, births a woman fall from about 6.9 to 6.7
  when child deaths halve. Only the daily chance for an open woman stays equal. A proof or reviewer
  that demands equal births would call correct code wrong.
- **Claim:** Hunger is a separate part, must stay untouched, and hunger deaths will be equal.
  **Truth:** Hunger's part is the baseline times (ratio - 1), plus exhaustion (params.rs:2008-2019).
  The content says hunger 'makes illness deadlier; it modifies this hazard'
  (early_farmers.toml:270-273). If only the base part is lowered, a person at half reserve gets
  about 1/2.63 of the relative benefit. That may be an acceptable coarse choice, but it must be
  stated. On the same draw the deaths also change hands: the boundary p*base/total moves
  (demography.rs:87-97), so some spared baseline deaths are recorded as Starvation and some hunger
  deaths are avoided. Hunger deaths match only in chance, never person by person.
- **Claim:** Soap is the first real change to lived worlds. It waits only for B05, and is better
  after B06. **Truth:** It probably changes nothing until beasts exist. B05's prep says 'Soap will
  be rare until beasts (B20)' and 'may never be made in a default world'
  (docs/briefs/wave-b-prep.md:97, :151). Tallow needs 20 kg of game meat a kilogram and the lamps
  technique (content/core/recipe/render_tallow.toml:9-17). Lamps are not brought by founders and are
  found while drying meat (content/core/technique/lamps.toml:3-17). The scout lists rarity as a risk
  but does not add B20 to the waits. The live health effect should wait for a source of fat.
- **Claim:** A water filter jar can be sized from 05-04's 11-12 %. **Truth:** That figure is the
  change in infant mortality from filtration works in 25 US cities, 1900-1940
  (research/05-demography-health/04-urban-penalty-sanitation.md:102). It is not a home jar, and not
  a share of all ages' gut deaths. Used on the gut and fever share at every age it is an authored
  prior. The jar also lowers the same share as soap, so it adds a second good and a second run
  without a second mechanism.
- **Claim:** Land soap and births in the same batch, and fewer deaths will not simply become hunger.
  **Truth:** One batch does not make one world hold both. Crafts are found separately and by chance
  (population/knowledge.rs:419-465), so a valley can have soap for centuries with no way to limit
  births. Bundling is a fair release choice, not a safeguard. Leaving and hunger remain the bound
  (population/life.rs:5-9, :754).
- **Claim:** Violence is drawn elsewhere, so it must be left out of the shares, which then sum to 1.
  **Truth:** The Siler table is all-cause, and the research says explicitly simulated causes should
  replace part of it (research/05-demography-health/01-historical-demography.md:80-99). Dropping
  violence and rescaling the rest gives its 17 % to illness, making illness about 73 % instead of 61
  %. That inflates what soap can save. Keep an 'other' share that nothing lowers.
- **Claim:** No figure for soap at home was found in the research. **Truth:** There is one for use,
  though none for its effect on health: 'Soap, candles, lamp oil: 1.3 kg each' per reference person
  a year (research/08-economy/15-prices-budgets.md:247). As tallow, even a part of 1.3 kg means many
  kilograms of game meat a person. This supports waiting for beasts.

### Left out by the reader

- B20 (beasts, hence fat) must be a wait, or another good that people already make must carry the
  first health effect. Otherwise all the proofs pass on fixtures and the lived pair shows nothing.
- How the birth-sparing craft is found, taught and lost. Name everyday work in `tried_in`, `hunger`
  as its trouble, a domain skill, and learning at home. Prove it is found by count in a long run,
  not only reachable.
- Blessings and curses. mortality() draws `natural` first, then the moved chance, and notes a turned
  fate if they differ (life.rs:427-443). The health factor must be in both calls, or a death that
  soap prevented is logged as the observer's blessing.
- How much one bar covers. A household holding one soap must not protect ten people in full: scale
  by the share of people served, as B05's worth does. Goods decay by half-life without ever reaching
  nought (person.rs:1464-1481), so a threshold for 'held whole' is needed or the effect never ends.
- Step 1 alone authors numbers nothing reads and spends a content API number. Fold it into the
  commit that makes `health` live.
- B05 gives effect goods no worth when stores are short. Hungry homes, where deaths are highest,
  will therefore not hold soap. Report who holds it.
- If fertiliser is ever built: supply_n is replaced at each 1 January turn (civ-land/src/soil.rs,
  release), so what is spread before the turn is lost. Test that timing.
- Even a small effect matters in a world without end. In my arithmetic, child deaths down 15 % and
  adult deaths down 10 % raise growth from about 1.6 to 1.9 % a year, about 2.4 times the people
  after 300 years where food allows. Short paired runs will not show this.
- Not checked by me: nothing was built or run; the B05, B08 and B20 code does not exist to read; the
  engine cost of ten times the births; how lamps and tallow fare in a taught start; whether B20's
  slaughter yields tallow.

### Held when attacked

- No illness starts by itself. The infect callers are contagion from a case, visits, inoculation and
  the observer's plague (population/sickness.rs:256, :1303, :1404; inoculation.rs:380). Dressings,
  sulfa and antibiotics have nothing to act on.
- No lasting wound exists. A harm holds only days off work or a killing (crime.rs:874-885,
  hurt_until :924). The spec's scene of a treated wounded person cannot be built.
- All ordinary deaths come from one daily draw, scaled whole by one factor. Childbirth and disease
  are drawn elsewhere (demography.rs:79-101; population/life.rs:419-447, birth() from :252;
  sickness.rs:205).
- best_make refuses a good that is not a tool, preservation, store, building material, tool material
  or food (population.rs:6952-7078). A good with only `health` is never made.
- Effects: Health and Risk exist and LIVE is empty (effects.rs:22, :70, :86). Birth care joins by
  the largest effect for a complication (sickness.rs:1157-1163), so multiplying would break it.
- Clean hands and birth attending are tried only at tending the sick (both technique files,
  `tried_in`), so a healthy default world never practises that work. In B06's tree the illness
  trouble reads only ill days (trying.rs, harm_share).
- Growth: my own cohort arithmetic agrees closely. Today about 1.6 % a year and x130 in 300 years.
  Child deaths halved and adult deaths down a quarter: 2.6 %, x2,450. The same with 80 % effective
  limiting after two living children: 1.2 %, x35. Limiting with today's deaths: 0.4 %, x3. None is
  steady. These assume food and a partner for all.
- No population cap turned up in my search. What bounds numbers is hunger, lower conception when
  hungry, and households leaving (life.rs:5-9). The records of the dead are inserted and I found no
  removal (life.rs:312).
- Soil: I reproduced the figures from the content. The season holds 900 kg/ha for about 29 years,
  then 539 at year 75 and 307 at year 300. 20 kg N a year gives 851 at year 100; 30 kg holds 900.
  The harvest is the lesser of season and soil (civ-land/src/fields.rs:528-538), so fertiliser
  cannot raise the ceiling.
- The stale file list is right: population/births.rs and civ-agents/tests are absent, and tractors
  do not appear in the research.

### Stale in the spec

- Files: `population/births.rs` and `civ-agents/src/life.rs` do not exist, and civ-agents has no
  `tests/` folder. Births, conceptions and deaths are all in
  kernel/crates/civ-agents/src/population/life.rs (birth :252, mortality :419, conceptions :1475).
- 'demography.rs:79-109' as named risks: death_today is :74-76 and death_today_scaled :79-101. It
  scales the whole baseline by one number and returns only Unspecified or Starvation. There are no
  named risks to lower.
- 'life.rs:420-450' covers only the baseline. Childbirth deaths are drawn in birth() and disease
  deaths in population/sickness.rs, so B05's health_factor reaches neither.
- 'A scene in which a wounded person is treated and the dressing is used up' cannot be built: no
  wound exists. A blow kills at once (kill_share 0.02) or sets hurt_until (crime.rs:874-940,
  force.rs:356-373, war.rs:599-608).
- 'The core already has clean hands ...' is true as content but not in effect: all are tried only at
  tending the sick, nobody is ill in a default world, so nobody can find them. In B06's tree the
  illness trouble reads ill days (trying.rs:403), so it also stays nought, and birth attending gets
  no answer.
- 'Shares join by multiplying what is left': birth care joins by the largest single effect for each
  complication (sickness.rs:1157-1163). That already gives the joint ceiling the spec asks for;
  multiplying would break it.
- 03-04 :276-280 holds no fertiliser amounts, only yields. The usable lines are :291 (51-68 % of
  fertiliser nitrogen recovered) and :122, :132-135 for manure.
- 05-01 :333-339 is a synthetic example in which growth rises from 0.08 to 1.59 % a year as survival
  improves. It does not show births falling. :107 and :260-266 do support keeping births apart from
  deaths.
- 05-05: 'abilities, not a ladder' holds. It also rejects a general mortality bonus. Its figures are
  for wards and named diseases (hand washing 11.3 to 2.0 %, sulfa -17 to -65 % by disease), not a
  household's baseline.
- 05-04: filtration's share is disputed, 11-12 % lower infant mortality (:102) against 38 % of the
  decline (:103).
- I found nothing in the research on tractors.
- 'Waits for B25' and 'oil, fuel, tractor': since 2026-12-24 B25 keeps only steam, dynamo and motor;
  motor spirit and the four-stroke engine moved to B23.
- 'Leave population.rs to B11' hides a need: best_make refuses anything that is not a tool, food,
  preservation, store, building material or tool material (population.rs:7078). A good with only
  `health` or `soil` is made by nobody unless B05 or B09 gives it worth.
- `effects.rs`: Verb::Health and Target::Risk exist, but LIVE is empty and content using them is
  refused (E3012).

### Steps (as the reader had them)

- 1. Named risks, no change to any world. In early_farmers.toml, [mortality.risks] with 3-4 shares
  by age band that sum to 1: gut and fever, chest, mishap, age. Prior for ages 15-59: 05-01 :272ff
  (about 61 % illness, 13 % accident, 9 % degenerative, 17 % violence, which the engine draws
  elsewhere and must be left out). Child shares are authored; log NUDGE. Loader checks the sum. Pure
  function `baseline_left(shares, age, lowered)` in demography.rs with a floor for each risk.
- 2. (After B05) `health` goes LIVE. Target::Risk is checked against those names. B05's
  health_factor returns baseline_left for what the household holds, multiplied with a blessing or
  curse in mortality(). Same draw, cause still Unspecified, hunger's part untouched. Neutral while
  no good has the effect.
- 3. Soap lowers the gut and fever share, by an authored prior in its file (NUDGE). First real
  change to lived worlds: own paired run.
- 4. A water filter jar: a pot with sand and charcoal, `serve` for clean water plus `health` on the
  same share, sized from 05-04's 11-12 %. Own invention file, own paired run.
- 5. (After B06) A death at home counts as trouble. The household's look adds members lost to
  illness or childbirth this season, so soap, filter, clean hands and birth attending can be sought.
  Own paired run, since it moves every world.
- 6. Births, neutral: conceptions() multiplies the chance by a factor of 1.0 unless the couple
  limits births.
- 7. Births, live: a technique of sparing births, unknown to founders. A couple who know it want no
  more now, weighed from living children at home, her age and food security; derived each time,
  never saved. The technique alone works partly; a held `serve` good, used up, works better. Weights
  are NUDGE.
- 8. (After B09, only if yields are seen to fall in long runs) Fertiliser as a `soil` good:
  `fertilised(kg)` in civ-land adds to the field's supply_n, not to the slow pools as manure does.
- Deepen later: everyday disease and lasting wounds, then dressings, spirits, surgery, sulfa,
  antibiotic; filtered water lowering outbreak doses; clinics (B24); acids, dyes, rubber, plastics;
  oil, fuel and tractor (B23); causes of death shown by risk.

### Touchpoints

- content/core/people/early_farmers.toml:264-291, [mortality] and
  [mortality.birth]: the new risk shares.
- kernel/crates/civ-agents/src/params.rs:2008-2019 MortalityParams::hazards:
  returns baseline and hunger apart; only the first is lowered.
- kernel/crates/civ-agents/src/demography.rs:74-101 death_today,
  death_today_scaled; conception_chance just below.
- kernel/crates/civ-agents/src/population/life.rs:419-447 mortality (B05's hook)
  and :1475-1516 conceptions (B13's hook).
- kernel/crates/civ-agents/src/effects.rs: LIVE gains `health`.
- B05's new population/worth.rs: health_factor and household_wants. A couple's want for a
  contraceptive good belongs there, not in population.rs.
- B06's population/trying.rs look_at and Hazard::Illness, and tallies.rs: only after B06 lands. A
  new tally field would need a save change; adding to the existing ill share would not.
- kernel/crates/civ-content/src/lib.rs (schema, checks, KERNEL_CONTENT_API, now
  248: the integrator gives the number) and content/later/invention/*.toml.
- Fertiliser only: kernel/crates/civ-land/src/soil.rs (supply_n; balance test
  near :304) and fields.rs harvest_kg.
- Proof scenes: a new file in kernel/crates/civ-sim/tests/. Leave population.rs,
  sickness.rs and temperate_valley.toml alone.

### Risks

- Runaway numbers, from my own arithmetic on the content's rates (no world run; assumes food and a
  partner for all, no widowhood, so high). Today: about 7.3 births a woman, 1.8 % a year, x250 in
  300 years. Child deaths halved and adult baseline down a quarter: 2.7 %, x3,000. The same with 80
  % effective limiting after two living children: 1.2 %, x36. Limiting with today's deaths: 0.5 %,
  x4.5. No case is steady.
- What bounds numbers today is food. I found no cap and no steady inflow. Hunger kills and lowers
  conception, and households leave the map. One hearth feeds about 150-270 by hoe (live-scale.md).
  So in a full valley, fewer illness deaths mean more hunger and leaving unless births fall too.
- For a million people, more births are a cost, not a way there. The records of the dead, episodes
  and unions I read are kept for ever and grow with every birth; birth() also scans the living for a
  name.
- Fertiliser cannot give the 4 t/ha that live-scale.md assumes for a million. Harvest is the lesser
  of season (900 kg/ha for emmer) and soil, so nitrogen only holds yields up; the season cap is
  B09's.
- Nitrogen binds late. By my arithmetic, unbroken cropping without manure keeps 900 kg/ha for some
  28 years, then 540 by year 75 and 307 by year 300. 20 kg N a hectare a year gives 851 at year 100;
  30 kg holds 900 throughout. Fallow and manure already do this work.
- Gas liquor is too thin a source: by outside knowledge, not the repository, about 2 kg N a tonne of
  coal, so some 15 t of coal for each hectare a year.
- Soap may be rare: a kilogram of tallow takes 20 kg of game meat and people must know lamps. The
  death rate may not move visibly; say so rather than raise the effect.
- Double counting: later diseases must take their share out of the baseline (05-01 :80-99), or
  deaths are added twice.
- Effects that reach everyone by rule would break the project's rule. Only the household holding the
  good may gain.
- The 1.4 % a year in live-scale.md's births table moves with this slice.

### Proofs

- Own risk only: many draws at fixed ages with a fake effect on one share. Deaths fall by that share
  and by no other; hunger deaths are equal. Fails if the whole baseline is scaled.
- Neutral: with shares authored and no `health` good held, every lived-world digest except content
  and meta equals the parent commit.
- Floor and joining: ten effects on one risk stop at its floor and leave the others untouched.
- Joint ceiling: core birth care with a later good against the same complication gives no more than
  the larger effect.
- Holder only: two alike households, one with soap. Only its chance falls, and it returns when the
  soap is worn out. Same result in a detailed and a household-resolved day.
- Made, not given: a scene where a household that knows soap makes it, holds it and uses it up;
  without tallow it has none and no effect.
- Sought: after step 5 a household that lost a member at home tries toward an answering technique;
  the same household without a death does not.
- Births: among couples who know the technique, conceptions fall only for those who want no more
  now; for those with few children or without the technique they equal the parent commit's.
- Births and deaths are not tied: with the health effect on and the technique unknown, the
  conception chance is unchanged.
- Reach report: soap, filter and contraceptive are each wanted, made and costed (no E3009 to E3011).
- Paired runs, default and taught start, several seeds: deaths by age and cause, hunger, households
  leaving, births, goods made and worn out. Judge by hunger and leaving, not by numbers alone.
- If fertiliser is built: nitrogen in equals nitrogen out over 100 years, and a worn field yields
  more with it while a fresh one yields the same.

### Note for the builder

Build the coarse version of B13, not the text in breadth-first-slices.md. Start only when B05 has
landed; do step 5 only after B06.

Facts to build on. All ordinary deaths come from one unnamed baseline draw in population/life.rs
mortality(). Hunger is a separate part and stays so. There are no lasting wounds and no illness
unless the observer brings one, so dressings, surgery and medicines have nothing to act on.
best_make in population.rs makes no good that lacks a use it knows, so a good with only a `health`
effect is never made. It must also `serve` a want under B05.

Do, one commit each:

1. Author the baseline's shares by age (gut and fever, chest, mishap, age) in early_farmers.toml,
with a sum check and a pure function in demography.rs. No world changes.

2. Make `health` live in effects.rs. B05's health_factor lowers one named share for what the
household holds, with a floor. Keep the same random draw and the saved cause Unspecified.

3. Soap lowers the gut and fever share. Paired run.

4. A water filter jar that serves clean water and lowers the same share. Paired run.

5. After B06: a death from illness or childbirth at home counts as trouble, so health crafts are
sought. Paired run.

6. A neutral factor in conceptions().

7. A technique of sparing births, unknown at the start. A couple that knows it decides from living
children, her age and food security, worked out each time and not saved. A held good, used up, makes
it work better. Paired run.

Land 3 and 7 in the same batch: fewer deaths alone means more hunger once the land is full.

Do not add wounds, surgery, sulfa, antibiotics, acids, dyes, rubber, plastics, oil, a tractor or new
deposits. Fertiliser waits for B09 and for a long run that shows yields falling; it can only hold
yields up to the season's cap.

Join birth care by the largest effect for a complication, as sickness.rs does, never by multiplying.
Never let an effect reach people who do not hold the good. Log NUDGE for the child shares, soap's
effect and the couple's weights. Ask the integrator for the content API number. Leave population.rs,
sickness.rs and the land file alone.

Every number for growth and soil in this plan is hand arithmetic, not a run. Measure before quoting
it.

### Note for the reviewer

Check that an effect lowers one named share and only for the household that holds the good; that
hunger, childbirth and brought diseases are untouched; that the random draw is the same one, so
worlds without the good are identical. Check the shares sum to one at every age and leave out
violence, which is drawn elsewhere. Check that soap and the filter are really made in a default or
taught world, by count, not only reachable. For births, check the choice is worked out and not
saved, and that nothing ties births to the death rate. In the paired runs read hunger and households
leaving first: a larger population that starves is not a success. Refuse any medicine, tractor or
acid with nothing to act on.

### Not checked

- Nothing was built, tested or run; this is reading only. Growth and soil figures are my own small
  calculations from the content's numbers.
- B05, B08, B09 and B23 are not built: what I say they leave comes from their specs and the prep
  briefs. I did not check how B09 would value a `soil` good.
- B06 and B17 were read in part from their worktrees and may change before landing. For B17 I read
  the spec that it drives making tasks, not every use of a drive.
- Whether soap is made often enough to move deaths: depends on game meat and on lamps being known.
- The research was searched, not read whole. I found no figure for soap at home and none for how
  well early contraception works; both would be authored.
- Whether a technique with no good passes the reach checks for a later pack.
- That no other rule bounds or feeds a population: I searched the code and briefs and found none,
  which is not proof. The observer's migration wave does bring people.
- The ammonia yield of coal is outside knowledge, not from the repository.
- Line numbers are for head 72624610; population.rs moves with every batch.

## B16. Designs found in this world, with B26 after it

### State

Not ready as written. The goal is sound and the loader's order already suits it, but the scheme
specified (each find appends a full random definition, capped per settlement and year) has no limit
over time and runs out of technique indices. With small design records whose identity is what the
design IS, it becomes bounded, and ordinary readers in the kernel and saves need no special case.
The wire and web need one addition. The groundwork is startable now. The first lived template needs
B06 landed; it does not need B08 or B20.

### Can start now

- The sleeping-rows probe: append N compiled rows that nobody knows to a catalog, require an
  identical world, and report the cost per person-day. No save, wire or content change.
- designs.rs as a pure module: the record, compiling it to an ordinary technique + recipe + make
  activity, and the physical check, tested over every eligible base, direction and step. Nothing
  calls it yet.
- Reserve the pack name `world` in the content loader, so no file pack can ever own `world:` ids.
- A draft of ADR-0049 with the decision below. The last ADR in decisions/ is 0046; 0047, 0048 and
  0049 are already earmarked for B05, B08 and B16 (docs/briefs/breadth-first.md, the 'Three ADRs'
  item).

### The choice, as the reader put it

What does a world save when it finds something of its own?

(A) As specified: every find appends a full random definition, capped per settlement and year. No
bound over time, and full definitions age with every content API change.

(B) Improvement levels only (B14): one number per settlement and technique. Cheapest and bounded,
but only 'faster': no trade-off that suits one place and not another, nothing with a maker, and
nothing for B26 to stand on.

(C) Small design records, identified by what they are (base, direction, step), compiled at load and
at midnight into ordinary rows after the content's rows.

(D) Expand templates into content for every world: no save or wire work, but every world has the
same list and pays for every row from day one.

RECOMMENDED: C, kept small, with B14's levels carrying plain 'gets better with use'. If only one can
be built soon, build B's levels first: they give most of the visible progress for the least cost. C
earns its place by trade-offs (a kiln way that spares fuel but takes longer, chosen where wood is
dear) and as the container B26 needs. A fails on arithmetic (mine, not measured): 1,000,000 people
in about 3,300 settlements at one a year is 3.3 million designs in 1,000 years. Technique indices
are u16, so 65,535 are used up in about 20 years. Uncapped, B06's pace would give very roughly
15,000 finds a year. Under C the count depends on the vocabulary, not on people or years: 6 bases x
2 directions x 2 steps is at most 24 rows for ever. That matters because
docs/briefs/breadth-first.md:324-326 records that one invention nobody knows costs about 0.5% of the
people's own work, and seventy about a third.

Forgetting: people forget as they do today, and the row stays. Never drop rows at load, or a loaded
world may stop going on alike.

Expensive to reverse, so for ADR-0049: the record's shape, what identity means, the `world:` id
form, append order, saving the drawn numbers, and 'the base is always content, never another
design'.

### The sceptic's verdict, which stands

I would choose otherwise. The scout is right to refuse the spec as written (A), and right that
identity must bound the count. But C as drawn is a fixed list of 24 that every world shares. The
first draw freezes each entry for ever, bad ones included, and the price is a save format that is
hard to undo. It would look like invention and run dry.

Recommended order:

1. Build B14's levels first, coarse, with two numbers for each settlement and technique: hours, and
fuel the content declares as fuel. Each has a ceiling, and one shared function applies level and
skill together. This gives most of the visible progress and the difference between places, with no
rows and no ADR for catalog growth.

2. Run the sleeping-rows probe now. It serves every later slice. Include a purchase between
settlements in it, because `see_made_with` will fail it.

3. Do not write ADR-0049 as settled yet. Keep a draft. Settle it when the first thing arrives that a
content file cannot list in advance: a composed machine (B26), or a crop strain after B20. Design
the record for goods from the start.

If the owner wants designs before then, C can be made sound with these changes:

- No random ratio inside an identity. Either fix the numbers by step, or make identity include
coarse buckets of hours, fuel and batch size, so the space is hundreds while a world-wide limit
keeps the rows in use to a few tens.

- A `base_of` link read by finding, tallies, batches, seeing and teaching.

- Leave out batch recipes, or count batches by base.

- Wait for F01 and B19 as well as B06.

- Check that a beginner can make some in one session.

- Count success as households outside the finder's family using the design.

Safe to start now under any choice: the probe, and reserving the pack name `world`. The pure
designs.rs module should wait for the decision on identity, since that is what it would encode.

### Refuted: do not build from these claims

- **Claim:** Identity is (base, direction, step), and the record also saves drawn ratios. A second
  finder of the same design learns the existing row. NUDGE logs a 'useless share'. **Truth:** These
  three do not fit together. The slot is world-wide and permanent, and the first finder's draw fixes
  its numbers for everyone for ever. A useless first draw therefore kills that base, direction and
  step for the whole world. The next step requires the previous one (the scout's `requires = [[base
  technique, previous step]]`), so it is blocked too. Two settlements that never met also get
  identical numbers, credited to the first finder. The spec does intend useless designs
  (docs/briefs/breadth-first-slices.md:628-650, build point 2). Fix it one of two ways: fix the
  numbers by step with no draw, or put coarse buckets of the numbers into the identity.
- **Claim:** A design's row can be appended with 'ordinary readers in the kernel needing no special
  case', and N sleeping rows leave the world identical. **Truth:** False in at least one reader.
  `see_made_with` teaches a visitor of a technique from a bought good only if EVERY recipe of that
  good needs the same technique (kernel/crates/civ-agents/src/population/knowledge.rs:1015-1041;
  called at population/market.rs:2362). Copper, bloom, quicklime, charcoal and pots each have one
  recipe as first output (content/core/recipe/*.toml). A design row with its own technique, known to
  nobody or only in a far settlement, would stop buyers everywhere hearing of copper smelting.
  Finding draws themselves do not move, because they are keyed by content id (knowledge.rs,
  PURPOSE_FIND key in `discover`). The probe must include a purchase between settlements, and this
  reader must count a design as its base.
- **Claim:** A compiled technique plus a new make activity, with tried_in, needs and answers empty,
  is learned, used and lost by ordinary paths with no side effect on finding. **Truth:** Adopting a
  design cuts a household off from later finds. Routine finding asks `d.tried_in.contains(&def)`
  (kernel/crates/civ-agents/src/population/knowledge.rs, `discover`, about :395-430), and content
  names only base activities: charcoal_burning.toml:11 (burn_lime, fire_bricks, smelt_copper),
  bloomery.toml:13, blast_furnace.toml:13, copper_smelting.toml:14, portland_cement.toml:11,
  forging.toml:10. Work at the design's own activity counts toward none of them. On B06's branch
  `curious_about` and `Trouble::Work` also read hours by activity id (claude/trying-and-pace,
  population/trying.rs and tallies.rs), so splitting the hours lowers both. A better kiln would slow
  the arc. The design's activity must count as its base's in `tried_in`, `answers` and the tallies.
- **Claim:** The draw is 'hours at the base's activity x the experiment share, once a season', read
  from B06's saved tallies. **Truth:** Two faults. (1) `Tallies::hours_at` sums the current season
  AND the last (claude/trying-and-pace, kernel/crates/civ-agents/src/tallies.rs, `read` and
  `hours_at`), so a once-a-season draw counts the same hours twice. It must read `last.hours` alone.
  (2) Once a household uses step 1, its hours are tallied under the design's activity, so the base's
  hours fall to nothing and step 2 is not reached by the people who use step 1.
- **Claim:** 'People forget as they do today, and the row stays.' **Truth:** Nobody forgets today.
  decisions/0008-knowledge-carried-by-people.md:107 says 'Nothing is forgotten: unpractised
  knowledge and skills do not fade'. A technique is lost only when its last knower dies or leaves
  (:171). I found no code that clears `known`. So a design also set as `upbringing` passes to every
  child of the house, and the question of how designs are forgotten is unanswered.
- **Claim:** No template hazard beyond feedstock: any of about six fuel-heavy recipes will do, and
  the physical check catches bad designs. **Truth:** Recipes with `elapsed_days` (burn_charcoal,
  smelt_iron, coke_coal, burn_clinker) are limited to one batch PER RECIPE: `b.recipe != ri` in
  make_work (kernel/crates/civ-agents/src/population.rs, about :9350-9380), the Burning check (about
  :6923-6946) and the works' twin (population/firm.rs:578-642). With a base and two designs known,
  one household can run three mounds at once. The materials wanted count goods held, not batches
  under way (population/market.rs, `MaterialWants::toward`). `could_make` returns 0 for a way whose
  batch is burning (population/ways.rs:270-277), so `beaten` lets even a worse design start. That is
  extra throughput and extra wood burnt for one need. Either count batches by base recipe or leave
  these recipes out of the first template.
- **Claim:** The fuel-heavy firing recipes are free to use as bases, with 'spares fuel but takes
  longer' as the trade. The touchpoints list B06, B17, L01/L02 and L03a, but not F01. **Truth:** F01
  owns five firing recipes (docs/briefs/wave-c-prep.md:157) and is changing their hours and fuel:
  fire_bricks goes from session_h 8, unit_h 0.03, 100 kg wood to 2, 0.05, 135 kg (diff of
  claude/firings-that-fit). At this head fire_bricks and burn_lime take 8 h before the first unit
  (content/core/recipe) in an activity of at most 480 minutes (content/core/activity). `units_in`
  gives max(0, hours - session_h) (kernel/crates/civ-agents/src/make.rs:568-585), so anyone at or
  below normal pace makes nothing, and a design that takes longer makes it worse. B16's template
  must wait for F01. The check on each design must also be 'a beginner can make some in one
  session', not only mass and energy.
- **Claim:** The first lived template needs only B06 (and B03). The scene ends with 'a neighbour
  learns it'. **Truth:** It also needs B19 to leave the family. `gate` lets a person learn only by
  upbringing, beside a household member, or as a hired hand
  (kernel/crates/civ-agents/src/population/knowledge.rs, `gate`). Enrolment uses `technique_making`,
  which returns the FIRST recipe's technique for a good (population/learning.rs:41-61). Design rows
  are appended last, so it always gives the base. The scout called this 'inferred'; I traced it, and
  it is certain. A household that already knows the base is not even considered for enrolment.
  Without B19, or a change here, the neighbour scene cannot pass by the ordinary paths.
- **Claim:** C is chosen over D because D means 'every world has the same list'. C's count is 'at
  most 24 rows for ever'. **Truth:** C with this identity IS the same list. Six bases x two
  directions x two steps are fixed by the template file, so every world has the same 24 names, and
  only the drawn ratio and the finder differ. A world lived for ever, at 50,000 to 1,000,000 people,
  uses up the list and then finds nothing more. This does not meet the slice's own goal, 'designs
  that no content file holds' (docs/briefs/breadth-first-slices.md, B16 GOAL). It buys an
  irreversible save format for something D or B14 gives with less.
- **Claim:** C 'earns its place as the container B26 needs'. **Truth:** Weak. B26 makes machines
  (motion x material x activity), so it needs new GOODS, and the hard parts are growing dense
  per-household stores, market vectors and the wire's goods list. C's first template leaves goods
  out on purpose, so it proves none of that. B26 itself waits for B15 as well
  (docs/briefs/breadth-first-slices.md, B26 header). Settling ADR-0049's record shape now would
  settle it before its real user is known.
- **Claim:** New file `decisions/ADR-0049-definitions-made-by-a-world.md`. **Truth:** Files are
  named `decisions/00NN-title.md` (decisions/0046-whether-to-propose-and-what.md). The spec carries
  the same slip. The number itself is right (docs/briefs/breadth-first.md, 'Three ADRs').

### Left out by the reader

- Would sink it: there is no 'same work as' link from a design's activity, recipe and technique to
  its base. One link (`base_of`) should serve `see_made_with`, `tried_in`, `answers`, B06's tallies,
  batches under way, `technique_making`, and any page that sums hours by craft. The scout's
  'appended rows only, no new fields' forbids the thing that makes it safe.
- Would sink it: F01 is missing from the waits and file overlaps, though it owns the recipes named
  as the first bases.
- Built but changing nothing: a design found by one family stays in it until B19, and most crafts
  are held by one or two households (docs/briefs/wave-b-prep.md, point 1). The dashboard would show
  finds and almost no use. The proof must count households USING a design outside the finder's, not
  designs found.
- Built but changing nothing: gains may be too small to be chosen or seen. At F01's figures a full
  brick firing is 17 h of work and 135 kg of wood, so sparing a fifth of the wood is worth the
  gathering of 27 kg against any added hours. Work out for each base, before writing the template,
  at what wood cost each direction wins. If one direction always wins, it is only a level.
- The market does not see the gain: asks rest on `own_costs`, which ignores session fuel. For kiln
  goods, either fix that first or choose bases whose fuel is a per-unit input (smelt_copper, 40 kg
  of firewood a kilogram).
- The simplest rival was not considered fairly: B14's level with TWO numbers for each settlement and
  technique, hours and declared fuel, each with a ceiling. That gives trade-offs by place, needs no
  rows, no added catalog walk, no ids, no wire vocabulary and no growth at midnight, and is bounded
  by settlements x techniques in use.
- `requires = [[base, previous step]]` also bars someone taught the better way first.
- No answer was given for the observer's 'introduce a technique' tool, the Progress totals
  (kernel/crates/civ-sim/src/frames/progress.rs:43) and the arc command's count of techniques
  (kernel/crates/civ-host/src/arc.rs:355). All count catalog.techniques, so designs would inflate
  'techniques known' and could read as progress along the arc.
- The 'no version bump' effect was not discussed: an additive field alone would let an older build
  load the save and silently drop the designs. The save number must rise so that older builds refuse
  it.
- Not checked by me: nothing was built or run. I did not open every web page or wire frame that
  takes an index, civ-ffi, the hired-hand path with a design in use, or the uncommitted work of the
  builders. I read the wave-b, wave-c, wave-d and mill-and-scale briefs only in part.

### Held when attacked

- The arithmetic against the spec as written holds on its own assumption of about 3,300 settlements:
  one find per settlement a year has no bound over time. Techniques are held to a u16 index at
  content load (kernel/crates/civ-content/src/lib.rs, E3001, about :2226), so 65,535 are gone in
  about 20 years. I did not check the settlement count or the '15,000 finds a year'.
- Load order suits it. The content section is read and the rules compiled
  (kernel/crates/civ-sim/src/persist.rs, about :912 and :963) before `agents::decode`. `table
  Content` has ids 0 and 1 only (tce_save.fbs:70), so id 2 is free.
- The people reader maps activities, goods, skills and techniques by saved string id
  (kernel/crates/civ-sim/src/persist/agents.rs:5975-5996), and batches by recipe id (:7238-7243).
  Vanished content is let go today, including a batch whose recipe is gone. The mass in it is lost.
- `Rules` derives Debug only, is held in an Arc, and `Ctx` borrows it inside the Day arm
  (kernel/crates/civ-sim/src/lib.rs:215-250, :437, :2148-2240). A stale reference across midnight
  cannot compile. Growing after the last `ctx` use looks possible; I did not build it.
- B06 never aims at a technique known at home: `open` filters by `!known_at_home`
  (claude/trying-and-pace, population/trying.rs, `try_option`). With empty answers and tried_in, B06
  never reaches a design either. B16 does need its own draw.
- B03 chooses among all makers of a good by hours, session fuel included (value.rs:287-317 `way_h`;
  make.rs `cheapest`; ways.rs `beaten`). Rows appended last leave `first_maker` on the base
  (make.rs:319-347).
- `own_costs` leaves out session inputs and session hours
  (kernel/crates/civ-agents/src/value.rs:196-262), so a way that spares a firing's wood changes
  choices but not what the household asks for the good.
- Welcome's lists come from the ContentRegistry, not from the world
  (kernel/crates/civ-host/src/protocol.rs:888-970). The web looks up activities by index in the
  welcome (web/src/ui.ts:1137, 1705, 2933; web/src/main.ts:66-72). Something must carry the added
  rows.
- `segment_ok` refuses a name starting with a digit (kernel/crates/civ-content/src/lib.rs:351-356),
  so `world:<kind>/<number>` is not a valid id.
- Cost: docs/briefs/breadth-first.md:324-326 does record about 0.5% per invention nobody knows and
  about a third for seventy. By that figure 24 rows would be about 12% at worst; rows without goods
  should cost less, unmeasured. Probing first is right.
- Schema numbers hold: tree save 235 and wire 1.124; B17 save 236; B06 save 237 and wire 1.125.
  civ-agents has no tests directory, content/later holds only invention, skill and pack.toml, and
  'plough' appears in content only in temperate_valley.toml.

### Stale in the spec

- 'Waits for B06, B08, B20' is too broad. A way of making needs B06 (and B03, which has landed).
  Only a crop strain needs B20; only engines need B17/B25 and wants for machines.
- 'Rules (civ-sim/src/lib.rs:214-250) must be cloneable': the struct starts at :215, its impl runs
  to about :244, and it derives Debug only. `rules_mut_for_tests` (:1945) is the only mutable way
  in.
- 'Nothing may hold a stale reference across midnight' is already enforced: Ctx borrows the rules,
  so the borrow checker refuses it. The real hazard is LENGTH: vectors sized by the old counts
  (Household.stores, Market's vectors, Climatology's per-crop arrays).
- Ids `world:<kind>/<number>` fail `segment_ok` (civ-content/src/lib.rs:351-363), which needs a
  leading lowercase letter. A running number also says nothing about what the design is.
- 'A yearly cap for each settlement' does not bound a world; see the decision.
- 'Asleep designs are skipped in every loop' is not possible today: goods are dense vectors per
  household, decide::candidates walks every activity, and `discover` walks every technique after
  each piece of work.
- 'When someone who works with a base tries at it (B06)': on B06's branch the open list holds only
  techniques NOT known at home, so nobody tries at a way they already know. B16 must add its own
  draw.
- 'Save section read BEFORE people': the content section already is. persist.rs reads it at about
  :913 and compiles the rules at about :965, before people are decoded. One additive field on `table
  Content` (tce_save.fbs:71, next id 2) is enough; no new section is needed.
- 'A design is a full definition' ages badly: GoodDef and RecipeDef gain fields with nearly every
  content API change.
- content/later/template does not exist (content/later holds invention, skill and pack.toml), and
  `template` is a new content kind that the loader does not know.
- kernel/crates/civ-agents/tests/physics.rs, named by B26, does not exist; civ-agents has no tests
  directory. No content check looks at mass or energy: recipe.rs `problems()` checks ranges only.
- The proof scene 'a household's better plough' has no plough behind it: grep finds the word in
  content only in core/land/temperate_valley.toml. Use a kiln or forging way instead.
- 'Pages name them plainly' is more than a message: Welcome's vocabulary is built from the
  ContentRegistry (civ-host/src/protocol.rs:889), not from the world, and frames send indices into
  it.
- `own_costs` (value.rs) ignores session fuel and session hours, while `way_h` counts them, so a way
  that spares session fuel looks better to one and unchanged to the other.
- B26's 'a drive gives turning': on B17's branch any drive fills a recipe's drive place, so a
  composed machine should not name its drive. That leaves motion x material x activity, a much
  smaller set.
- B26's 'cap by settlement and year as B16 does' has the same fault; identity by parts bounds it.
- B14's level 'must not stack with B16's designs past the ceiling' names no owner for that ceiling.
  It needs one shared function.
- Numbers: tree is save 235, wire 1.124, content API 248. B17's branch has save 236; B06's has save
  237, wire 1.125, API 250. Take numbers at landing.
- Holds: research 07-03 :83-91 and :271 do support combining known parts inside authored physical
  limits.

### Steps (as the reader had them)

- 1. Probe (exact, no format change): append N sleeping rows (technique + recipe + activity), prove
  the world lives identically, and report cost at 0, 24, 100 and 200 rows. Its result sets the row
  budget. If 24 rows cost more than a few percent, first do the listed deepening 'walk only what a
  household holds, knows or wants'.
- 2. designs.rs, pure: DesignRecord { template, base id, direction, step, drawn ratios, first
  finder, place, day }; compile(record, catalog) -> rows or a reason; physical check. Exhaustive
  tests. Nothing calls it.
- 3. `Rules: Clone` and a grow function that appends rows through Arc::make_mut at the Day boundary,
  then resizes everything counted by activity and technique. Exercised by a test hook only. Digests
  unchanged.
- 4. Saves: additive `Content.designs` (id 2). Load compiles the records after the content's rows
  and before people are decoded. An older save has none; a world with none writes nothing. ADR-0049
  lands here, because this is the step that is hard to undo.
- 5. Wire and web: a design revision in the snapshot and a GetDesigns query (or an addition to
  WorldInfo) carrying the appended ActivityInfo and TechniqueInfo. The web appends them to its
  stored welcome, so existing look-ups by index need no change.
- 6. Content kind `template` and one file, 'way of making', for about six fuel-heavy recipes, naming
  the direction, the numbers that may move, the ceiling and the fuel floor. Which inputs are fuel is
  written there, never guessed. Content API bump.
- 7. The draw, once a season per household at midnight, from B06's saved tallies: hours at the
  base's activity x the experiment share, with its own RNG key by world, person and day. New rows
  are appended in id order. A second finder of the same design learns the existing row. This is the
  first step that changes lived worlds.
- 8. Pages: 'Sparing way of firing bricks, first worked out by <name> at <place>', a Progress row,
  NUDGE entries (gain size, useless share, draw rate), and a paired dashboard.
- 9. Later, separately: B14's levels with the shared ceiling (or before step 6 if progress matters
  more than variety); engines, only when goods are sparse or kept to a few tens, after B17/B25; crop
  strains after crops are plural and the climatology is shared by base; then B26 through the same
  record, identified by motion, material and activity.

### Touchpoints

- New: kernel/crates/civ-agents/src/designs.rs; decisions/ADR-0049-definitions-made-by-a-world.md;
  content/later/template/*.toml; a template reader in kernel/crates/civ-content/src/
- kernel/crates/civ-agents/src/params.rs: Catalog (:865), RecipeDef (:785), TechniqueDef (:823),
  ActivityDef (:273); appended rows only, no new fields on them
- kernel/crates/civ-sim/src/lib.rs: Rules (:215), climatology() (:246), rules: Arc<Rules> (:437),
  the Day boundary (about :2148-2240). L01 holds this file now, L02 after it
- kernel/crates/civ-sim/src/persist.rs: content section read (about :913) and Rules::started (about
  :965); writing in encode_sections (about :804). L03a overlaps
- kernel/crates/civ-schema/schema/tce_save.fbs:71 (`table Content`, next id 2); tce_wire.fbs
  (snapshot revision, query, reply)
- kernel/crates/civ-sim/src/persist/agents.rs: no change expected; it already maps activities,
  goods, skills and techniques by saved id. Tests only
- kernel/crates/civ-content/src/lib.rs: reserve pack `world`; the u16 technique check (:2227) needs
  a twin at growth
- The seasonal draw: a new file under civ-agents/src/population/, with one call from the midnight
  step. It reads B06's tallies.rs and does not edit trying.rs
- kernel/crates/civ-agents/src/population/ways.rs and value.rs: read only. B03 already picks among
  all makers of a good. own_costs' session fuel is a separate fix; B17 owns value.rs and ways.rs
  until it lands
- kernel/crates/civ-host/src/protocol.rs:889 (welcome_payload) and the query handler;
  web/src/main.ts:66-72 (welcome handling), plus the Progress page
- Compiled technique: requires = [[base technique, previous step]]; tried_in, needs and answers
  empty, so ordinary finding never reaches it; taught, watched and lost by the ordinary paths

### Risks

- Cost: every row is walked by every decision. About 0.5% of people's work per unknown invention, by
  B02's count. A design without a new good should cost less, but that is unmeasured. The row budget
  must be decided from step 1.
- Free energy or free matter. Charcoal and firewood are fuel in some recipes and the raw material in
  others (burning charcoal, smelting, coking, making gas). A template that cuts 'fuel' blindly would
  make goods from nothing. Rule: never change feedstock or outputs; move only hours, declared fuel,
  kWh a unit and batch size, with floors.
- Gains counted twice: skill already changes speed (milling 0.6 to 1.3), B14 would add a level, and
  B16 a design. One ceiling, applied once.
- A loaded world going on differently if row order changes or unused rows are dropped. Save the
  records in append order and keep them all.
- Content that changes under a save: if the base recipe is gone, the design must be let go as
  vanished content is today. If the base's numbers changed, the saved ratios apply to the new base
  and the check runs again.
- New goods are dearer than new ways: 200 extra goods at 8 bytes over about 220,000 households is
  about 350 MB for stores alone (arithmetic). Hence no goods in the first template.
- Little may be visible: this is parametric and gives no new function. Say so in the ADR and on the
  page.
- Teaching follows goods sold, and a design's output is the base good, so a buyer's child may be
  sent to learn the base way and not the design (inferred from the spec's enrolment rule, not traced
  in learning code).
- File overlap with B06, B17, L01/L02 and L03a. Land steps 3 to 5 after them.

### Proofs

- With N sleeping rows, all digests but the content and meta ones equal those of a world without
  them; cost per person-day is printed for each N. Fails if any draw or choice depends on the
  catalog's length.
- Every design that every eligible base, direction and step can give passes the check: outputs' mass
  and food energy unchanged, fuel and kWh at or above the floor, better in one number and worse in
  another. A planted template that cuts feedstock is refused. Fails without the check, since content
  validation has none.
- Save on the day a design is found, load, live 30 days: equal to the world never saved. Fails if
  the rows are compiled after people are decoded, or in another order.
- A save from before the change loads with no designs; a world with none writes the same content
  section bytes as before.
- The same seed gives the same designs; two finders of one design give one row and two knowers.
- Load with an extra content recipe that sorts before the base: the design still points at its base.
  Load with the base removed: the design is let go, its knowers keep living, nothing panics.
- Row count never exceeds bases x directions x steps in a forced run at the fastest pace. Fails
  under the per-settlement cap.
- Scene: two like settlements, wood near one and far from the other. The sparing kiln way is taken
  up in the second and not the first, and a neighbour learns it. Fails if the trade-off is not
  weighed.
- Web test: a person whose activity index lies past Welcome's list shows the design's name, not '?'
  or 'activity N'.
- Paired dashboard: hunger, deaths, hours at the base's work, designs found, known and in use.

### Note for the builder

Build B16 as small design RECORDS, not full definitions.

A record holds: template, base content id, direction (e.g. sparing or quick), step, the drawn
ratios, first finder, place and day. Its id says what it is, e.g.
`world:recipe/fire_bricks_sparing_2` (segments must start with a lowercase letter:
civ-content/src/lib.rs:351). Two people who find the same thing find one row. The base is always a
content row, never another design. So the number of rows is bases x directions x steps, whatever the
population or the years. Start with about six fuel-heavy recipes, two directions, two steps: at most
24 rows.

Compile a record into an ordinary technique, recipe and make activity, appended after the content's
rows in saved order. On load do it straight after `Rules::started` in civ-sim/src/persist.rs, before
people are decoded; the people reader already maps by saved id, so it needs no change. In a running
world do it at the Day boundary through Arc::make_mut (Rules needs Clone). Save records in an
additive field on `table Content`. Never drop a row, even if nobody knows it.

Physics: change only hours, fuel the template declares as fuel, kWh a unit and batch size; one gets
better, another worse. Never touch feedstock or outputs. Charcoal, firewood and coal are feedstock
in some recipes. Check every compiled row against its base and the template's floor, at find and at
load.

Finding: B06 never aims at a technique already known at home, so add your own draw, once a season
per household at midnight, from B06's saved hours by activity times the experiment share, with its
own RNG key. It must work the same in both day modes. Leave the compiled technique's tried_in, needs
and answers empty.

B03 already picks the best way among a good's makers. Do not add a chooser.

Pages: Welcome's lists come from content, so send the world's extra rows separately and let the web
append them to its stored welcome.

Order: probe of sleeping rows; pure designs.rs; growth at midnight; save field with ADR-0049; wire
and web; template content; the draw; pages and paired dashboard. The first two can start now and
touch no builder's files. The draw waits for B06.

Do the probe first: B02 counted about 0.5% of people's work per invention nobody knows. If 24 rows
cost more than a few percent, fix the walks before going on.

Leave out: new goods, engines, crop strains, B26. Take save, wire and API numbers at landing. Log
gain size, useless share and draw rate as NUDGE.

### Note for the reviewer

Check first that the row count is bounded by the vocabulary, not by a yearly cap. Then: (1) no
template can cut feedstock; look hard at charcoal, smelting, coking and gas. (2) Rows are compiled
before people are decoded and in saved order; ask for the save-on-the-day-of-find test. (3) Nothing
sized by activity or technique count keeps its old length after midnight. (4) Skill, B14's level and
a design meet one ceiling once. (5) A removed or changed base is handled. (6) The sleeping-rows cost
is a measured number, not an estimate. (7) The record says plainly that this is parametric and gives
no new functions.

### Not checked

- Nothing was built, run or measured. Finds a year, designs in 1,000 years and memory are my
  arithmetic from assumed settlement and household sizes.
- The 0.5% per unknown invention is B02's recorded figure for an invention that includes a good; I
  did not re-derive it.
- Whether every wire frame and web page tolerates an index past Welcome's lists. I found about 40-60
  readers by grep and did not open each.
- How often the snapshot is sent, and what an added revision would cost.
- Every place sized by activity or technique count; step 3 needs a full list.
- The catalog's side tables for effects, and civ-ffi's use of the catalog.
- learning.rs, school.rs and firm.rs beyond grep lines, so how designs would be taught or used in a
  works is inferred.
- B06 after b79071a9; B17's branch beyond its drive code, README and schema numbers; the uncommitted
  work of running builders.
- The wave-b, wave-c, wave-d and mill-and-scale briefs were read in part, not whole; PROJECT_PLAN.md
  only by grep.
- Whether each recipe's authored numbers already balance in mass; I read them and did not sum them
  all.
- Exact line numbers given as 'about' will move as builders land.
