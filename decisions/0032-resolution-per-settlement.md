# ADR-0032: Resolution per settlement, the household day and time skips

Status: Accepted
Date: 2026-10-20
Milestone: M9
Amends: plan §4.5 (the aggregate model keeps every person; cohorts are a later lever, not the
first), plan §8 open question 1 (time skips kept, as fast runs), ADR-0011 §1 (a resolution per
settlement beside the speed's mode), ADR-0028 §1 and §3 (M9's scale figure; settlements side by
side replaced by parallel household planning), ADR-0012 (the background climate takes a forcing)

## Context

Plan §7's M9 lists a "cohort model, 10–30 settlements, 100k+ agents; **decide time skips**;
climate change god tool". The brief (`docs/briefs/m9-lod.md`) reads 01-04, 01-03 and 03-03, with
16-03 through ADR-0011's gates. Its findings:

- **The gap is three orders of magnitude.** M8 closed with 10,000 people in one settlement at
  53.5 s a simulated day, about 5 ms a person-day; a year a real minute at 100k is 1.6 µs. About
  half a day goes in deciding (14.5 decisions a person-day), a seventh in hearth company, an eighth
  in route searches, under 1 % in midnight's own work. A lightweight person who still decides each
  activity saves 1.3–1.5×.
- **01-04 keeps the population and aggregates computation.** Persistent people, households,
  institutions and assets; resolution as a property of execution; whole settlements switched
  first; switching as a transaction with invariants; rules shared between modes and tested; no
  synthesis over a record. Its first milestone is "switch a settlement repeatedly without changing
  who exists, who owns what, or how much food is present".
- **Plan §4.5's cohorts would delete history.** Bins of age × sex × occupation × wealth × ideology
  with people synthesised on focus cannot give back the marriages, debts, ties, beliefs, offices
  and property every system since M1 keeps by person, which 01-04 §1.1 shows no lifting recovers.
- **A skip is a fast run** (01-04 §4.8, 01-03 §4.2): the same machinery to the next boundary,
  never an average rate over decades.
- **Climate change is specified forcing** (03-03): a change to the background climate as an input,
  not an era flag.

## Decision

### 1. Two resolutions, chosen per settlement

- **Detailed** is the kernel as it is: every person's activities run as events through the day, in
  Detailed or Accelerated mode (ADR-0011).
- **Household** resolves each household's day at the midnight that begins it (§2). Its people,
  households, stores, fields, buildings, projects, claims, ties, beliefs, offices and laws are the
  same records; midnight's work (`land.advance_to_day`, `on_day`, the month and year cadences) runs
  for it unchanged.
- **Cohorts** (counts by group, members chosen when an event happens) are not built in M9 unless
  the household day misses §8's figure; then they are the next lever, designed by amendment.
- **A run setting, not world state.** A settlement's resolution is chosen by the host or the
  bench, is never saved, and takes effect at a midnight. Every save is valid in either resolution,
  as every save is a valid Detailed state (ADR-0011 §1). A save plus a sequence of (mode,
  resolutions, days) reproduces exactly.
- **Speed and resolution are separate.** A household-resolved settlement is lived at midnight at
  every speed; at 1× its people are shown where their day's blocks put them (§6), not walking.
- **Whole settlements only**, as 01-04 §4.2 asks. A settlement holds Detailed while a fire burns
  in it, a band of its polity is out or under way to it, a siege line stands about it, or a
  gathering of its polity is called and not yet held; the host's choice waits until none holds.

### 2. The household day

- **When:** at the midnight that begins the day, after `on_day`, every household of a
  household-resolved settlement is planned, then the plans are applied.
- **Planning is pure.** For each household, the household view (ADR-0011 §4) and each awake
  member's facts at the day's start are built, and `decide::candidates` scores them as it would at
  that member's first decision. Each member's waking hours, less what needs fix (sleep to the
  sleep need, meals to hunger, water fetched to thirst, all by the same needs model), are shared
  among the scored behaviours in proportion to the probabilities `decide::choose`'s softmax gives
  them, each share a block of whole minutes, rounded by largest remainder. Travel to a block's
  target takes the settlement's travel field's time and is part of the block. Nothing is written
  while planning; plans are made in parallel and are independent of thread count.
- **Applying is serial**, household by household in household id order, block by block in plan
  order. A block's effect is the behaviour's own effect function (`field_work`, `build_work`,
  `make_work`, `eat`, `land.harvest`, `deposit`, `give_food`, `settle_trade` and the rest), called
  with the block's minutes, target and goods, as `end_step` calls it; `practise`, `discover`,
  `wear_tools` and time use follow as they do there. A block whose precondition no longer holds
  when applied (the seller's stock gone to a household applied earlier, the field taken, the
  project finished) yields nothing and its minutes go to the household's next block, else to rest;
  nothing is clamped.
- **Company.** A member's hearth hours are one session drawn against the settlement's hearth pool
  of that day (the members who share hearth hours and Detailed visitors there the day before),
  through `keep_company` once a member-day; word, opinion, ideology, ties and norms move through it.
- **Path wear.** Each block that leaves home lays wear along its route as a walk would, the route
  taken from the route cache or searched once and cached (ADR-0028 §4); its travel time is still
  the travel field's.
- **Not taken while household-resolved** (listed in the code, each with a test that it is never
  chosen): `Visit`, `Fetch` beyond the settlement, `Carry`, `Band`, and the fire behaviours
  (`Douse`, `Strip`, `Salvage`, `Pull`), since no fire starts in a household-resolved settlement
  (§1 keeps a burning one Detailed; ignitions are planned only for Detailed settlements). Every
  other behaviour is resolved as a block, its effect through its own function; a slice may list a
  behaviour as not taken only with a §9 entry naming why.
- **Incidents of the day** (a taking seen, a sighting by the watch, an illness's onset) happen at a
  block's end as `end_step` makes them, at the minute the plan puts the block.

### 3. Switching

- **At a midnight**, as a mode switch is (ADR-0011 §2). Demotion: open activities end as midnight
  finds them, loads carried are banked (`deposit`), everyone is placed at home, pending step
  events are dropped. Promotion: each person begins with a first decision at their next waking,
  as `begin` starts founders, with their needs as midnight left them.
- **Invariants**, checked by a debug function the suite calls at every switch: the same living
  people, households and memberships; the same holder of every field, building, plot, claim and
  firm; every good's total over the ledger's parties unchanged; every person in exactly one
  executor; no pending event for a household-resolved person.
- **Gate A extended:** a settlement switched down and straight back up at the same midnight lives
  on exactly as if never switched; household-resolved days reproduce from a midnight save; thirty
  one-day advances equal one thirty-day advance; plans are equal at 1, 2, 4 and 8 workers.

### 4. The boundary between resolutions

The boundary is midnight. A Detailed visitor at a household-resolved hearth meets company drawn
from that hearth's pool; a Detailed buyer at a household-resolved seller buys from its stores as
the seller's applied day left them; a household-resolved fetch within reach of its settlement is a
block whose goods are in its stores when applied. Moving, marriage, founding, word at gatherings,
holds and agreements are midnight's already and are unchanged.

### 5. Gate C: the household day against Detailed

- `civ-host consistency --resolution household` runs Gate B's fixtures and aggregates with the
  fixtures' settlements household-resolved against the same fixtures Detailed (Accelerated), five
  runs each, tolerances fixed once from the Detailed spread as Gate B's are, before evaluation,
  recorded in §9. Takings, gatherings decided, laws passed and buildings begun are added as
  aggregates, and an intervention (the drought tool) must move both resolutions the same way.
- A ten-year horizon on the dashboard's smoke seeds compares population, food days and harvest,
  ungraded until its tolerances are set.
- Household resolution is not the host's default for any settlement until Gate C passes.

### 6. The observer

- **Focus decides.** In a world of at most `DETAILED_UP_TO` settlements (3) every settlement is
  Detailed, so every v1 world lives as before. Above that, the settlement the observer follows or
  centres is Detailed and others household-resolved, with a minimum residence of 30 days in
  either resolution (01-04 §2's hysteresis). The observer may pin a settlement Detailed.
- The wire carries each settlement's resolution (append-only), and a household-resolved person's
  brief carries the block they are in by the clock, drawn at its target, not interpolated.

### 7. Time skips

Kept (plan §8 question 1 answered). "Skip to" is a host command: Accelerated Max with every
settlement household-resolved, stopping at a date, at the observer's pause or at a chronicle event
the observer marks, and restoring the resolutions after. It is a fast run; nothing is generated
after the fact, and it saves and reproduces as any run does.

### 8. Many settlements and M9's figure

- Worlds may be founded with up to 30 groups on a map large enough (setup, ADR-0018).
- **M9's gate:** 100,000 people in at least ten settlements, all but one household-resolved, living
  a year at Accelerated Max at **≥ 0.1 simulated years a real minute** on the container (1.64 s a
  simulated day), with peak memory measured against plan §4.6's 4 GB at 50k and recorded at 100k.
  The target PC's figure is recorded when the owner runs it. If the gate misses after the time-boxed
  slices, it is amended to the figure reached with the profile as evidence (ADR-0028 §1's rule),
  and cohorts (§1) are designed.

### 9. The climate tool

An observer influence (ADR-0022 §13) sets a forcing on the world's background climate: an offset
in °C to every monthly temperature normal and a factor on wet-day amounts, each reached linearly
over a ramp of whole years from the day given, and held after. The weather generator (ADR-0012)
reads the forced normals; snow, water, dryness, soils and harvests follow through the existing
chain. The harvest factor's long-run mean stays the unforced climate's, so a forced climate is not
renormalised away. Forcings are saved (they are world state), recorded in the chronicle, and
compose by sum (offsets) and product (factors).

## Consequences

- Every person, debt, tie, office and building stays one record at every resolution; the observer
  can follow anyone anywhere, and a settlement brought into focus is the one that was lived.
- A household-resolved settlement costs about one scoring a household a day, not seventy decisions;
  planning runs on every core exactly.
- Every behaviour added after M9 is written once and must name how its effect is applied as a
  block, or be listed as not taken with a §9 entry.
- Forbidden: state that exists in one resolution only; a resolution saved as world state; a
  coefficient fitted and frozen in place of the live scoring; synthesising a person, tie or asset
  on a switch; household resolution as a host default before Gate C passes.

## Alternatives considered

- **Cohorts with synthesis on focus** (plan §4.5 as written). It deletes the history every system
  keeps by person; 01-04 §1.1 shows lifting cannot recover it.
- **Lightweight individuals who still decide each activity.** Saves 1.3–1.5×, three orders short.
- **A learned emulator of a settlement's year.** Extrapolation and drift, no identities, and its
  coefficients go stale whenever a law or technique changes (01-04 §1.4, X4's lesson).
- **Settlements side by side** (ADR-0028 §3's deferral): state split by settlement and messages at
  boundaries. A rewrite of every table for at most the core count; parallel planning of household
  days gets the cores without splitting state.
- **Time skips as a separate history generator.** It would be a second model to keep consistent
  with the first.

## Revisit when

- Gate C fails on an aggregate the household day cannot be brought within (cohorts or a finer
  household day).
- The gate misses by more than the household day's measured share explains.
- A behaviour's effect cannot be applied as a block without a model change.

## Amendment (2026-10-20, M9a slice DG): the household day as built

- **Effects land at midnight**, not at the minute the plan puts a block (§2's last point): the
  clock stands at midnight while a household-resolved day is lived, and records dated later in
  a day not yet lived would come before the Detailed settlements' events of that day. Scoring is
  as at sunrise (the night is lived asleep first); what follows is dated midnight.
- **Hours are shared by expected repetitions**: an option chosen with probability `p` and lasting
  `T` minutes is lived `waking · p / Σ p·T` times, so its share of hours is `p·T / Σ p·T`, as a
  run of decisions would give it.
- **Company's pool** is the settlement's residents who kept company that day; Detailed visitors
  to a household-resolved hearth meet nobody parked there (§4's pool for visitors is slice DH's).
- **Eating** is once a day, what the night and the day before used; **water** is fetched by the
  trip a member would make, until a day's use is in.

## Amendment (2026-10-20, M9a slice DH): what holds a settlement, and what waits

- **A called gathering does not hold a settlement Detailed** (§1 listed it). Coming to a
  gathering, a poll or a petition is now a block counted as an arrival there is, so a
  household-resolved settlement takes part in its polity's decisions; holding it for every
  gathering would have kept settlements Detailed most of the time. Fires and bands still hold.
  **Not true until 2026-12-24.** The day was weighed at sunrise, and from the next amendment on its
  evening at sunset + 60, the minute a gathering ends, so nobody could come to one, nor to a poll, a
  petition or a forum's sitting: in one saved world nobody at all came to 2,931 of 3,178 laws put
  forward. Now that day's planning asks what sits at the hearth at sunset, when the evening it
  weighs begins; everything else is still weighed at sunset + 60. Those who come join the evening's
  pool and keep company, as an arrival does in a Detailed day. Quorums and the cost of proposing are
  as they were. A scene holds the two clocks together: it fails if either the hour or
  `gathering_minutes` is changed alone (plan §7, "slice LAWS1"). Whoever comes and sits at the hearth
  besides keeps one company for both, and nobody comes to both a gathering and a petition of one
  evening, which sit to the same end. The day holds from its midnight who will come; the observer is
  told only once the evening begins.
- **Options moved by a boat or a cart** (paddling, hauling, handling a load) are left out of a
  household-resolved day until slice DJ gives such journeys their block; making a boat or a cart
  is shared.
- **No fire in use is tended in a household-resolved settlement**, so none escapes there: §2's
  "ignitions are planned only for Detailed settlements", as built.

## Amendment (2026-10-21, M9a slice DI): weighed three times a day

§2's "scored once" became three weighings a member-day: at sunrise for the morning, at midday for
the afternoon, and an hour after sunset for the evening until turning in. One weighing at sunrise
shared every waking hour by the morning's priorities and put work 10–16 % above Detailed and
leisure 4–7 % below it on Gate C. The later weighings put each member's needs back as they found
them. A day is still about three decisions a person, not fourteen. The night runs from turning in,
two hours after sunset, to sunrise; the day's energy is each block at its activity's level.
(2026-12-05: a member now turns in when the content's sleep gate opens for the pressure they woke
with, the minute a Detailed day's sleep becomes an option, not two hours after sunset; plan §9,
"The household day turns in at the content's bedtime".)

## Amendment (2026-10-21, M9b slice DK): focus is the observer's to turn on

§6's focus rule is a run setting the observer turns on, off in every world as it begins: while
Gate C fails, §5 forbids household resolution as any host default, and an observer's choice is
not one. Under it, at each midnight every settlement lived in but the one last chosen and those
pinned is household-resolved once there are more than `DETAILED_UP_TO` (3). The 30-day residence
binds only going down: a settlement the observer turns to is Detailed from the next midnight, and
one turned from stays Detailed its 30 days (being looked at keeps the count fresh). Pins are held
Detailed whatever their days. Turning the setting off makes every settlement Detailed from the next
midnight. Neither the setting nor its days are saved.

## Amendment (2026-10-21, M9c slice DN): the gate, amended to the figure reached

§8's gate is not met, and is amended to the figure reached (ADR-0028 §1's rule), the profile as
evidence:

- **Measured** (the container, release build, `bench_village --people 10000 --groups 10 --size
  2048 --known --max --household 10 --days 5`, ten settlements of 10,000, every one
  household-resolved, at Accelerated Max; the M9 demo's run shared the four cores): 100,026 people
  live a day in **224 s** on average (p50 215 s, p95 257 s), **0.0007 simulated years a real
  minute** against §8's 0.1, about 140 times short. The founding day, lived in full detail to the
  first midnight, took 1,146 s. Peak memory **2.3 GB** at 100k (no save encoded; slice DJ measured
  3.5 GB while one is), within plan §4.6's 4 GB at 50k and at 100k.
- **The figure M9 stands at:** 100,000 people in ten settlements are founded, lived
  household-resolved and saved, each still one record, at about 0.0007 years a minute (2.2 ms a
  person-day). Settlements of 2,000 live at about 0.7 ms a person-day (twenty thousand in ten, 14 s
  a day); the cost of a person-day still grows with the size of the settlement.
- **The profile** (gdb samples of the main thread, release): in ten settlements of 2,000 with nine
  household-resolved, a quarter of a review day was the polity's plan forecast looking for the
  site every household without a home would take, done again wherever only a plan's codes were
  read (cut exactly in slice DN); the rest was the household days, the Detailed settlement's
  decisions and routes. In ten small settlements on a large map with the Detailed one followed, 30 %
  of the time went to rebuilding route landmarks over the bounding box of all walked ground (most
  of the map), thrown away whenever walking costs anywhere change.
- **The next levers**, in order: landmarks over each settlement's own walked ground (a change of
  search bounds, which can choose another of equally fast routes, so proven against the route
  times rather than by digest); what a household-resolved decision reads kept by settlement as
  the Detailed caches are (sellers, buildings a household holds, ground near a field site);
  planning household days on every core (DI's second part); then cohorts (§1), designed by a new
  amendment if those do not reach a year a minute at 10,000 in ten settlements.

## Amendment (2026-11-28, the owner's choices on the giving-up brief): a move lived by day holds both ends

Decided by the owner (2026-11-28; plan §9; `docs/briefs/giving-up-plans.md` §9.3(b)).

- **§1, what holds a settlement.** A move under way, decided at a midnight by a household that gave
  up and walked the day after, holds Detailed the settlement it leaves and the one it goes to (an
  exit holds only the home), as a band under way to a place holds both. A demotion at that
  midnight would place everyone at home and drop their step events (§3), and the move's arrival
  is no longer midnight's work.
- **§4, the boundary.** Moving was midnight's; for a household that gave up it is now a day's: the
  decision stays at midnight, but the household's record, residence, land and goods change when
  its last member still on the move arrives, during the day, in Detailed settlements only (as
  held). Ordinary moving, marriage, founding and the rest stay midnight's, unchanged.
- Never saved beyond what makes it: the hold is worked out at each midnight from the saved pending
  moves, as the bands' are from their stages.

## Amendment (2026-12-04, plan §8 34, ninth item): household days are planned serially, in a fixed order

Decided by Claude under standing owner authority (2026-12-04): it records the household day as
built since slice DG and changes nothing that runs (plan §9, "Household days planned in
parallel: probed").

- **Withdrawn:** §2's "nothing is written while planning; plans are made in parallel and are
  independent of thread count", §3's "plans are equal at 1, 2, 4 and 8 workers", the
  Consequences' "planning runs on every core exactly", the Alternatives' "parallel planning of
  household days gets the cores without splitting state", and slice DN's third lever.
- **The order.** At the midnight, household-resolved settlements are lived in id order; in each,
  its households in the settlement's household order, and each household's members in member
  order. A member is weighed (sunrise, midday, an hour after sunset), eats and lives their
  blocks before the next member is weighed, so every weighing reads the world as the households
  and members before it left it: its own stores, a seller's offers and goods, a giver's spare
  food, a workshop's jobs left, the loads a spring has promised, ground marked out, buildings
  begun and worked. Company, the works' crews and learning alongside follow each settlement's
  households, as built. One thread lives the day, so it is independent of thread count; Gate
  A's other checks stand.
- **A weighing writes nothing a later one reads but exact derived state** (the field and hire
  indexes, travel fields and routes, the day's sites and priors) and, in Accelerated mode, the
  household's kept view (ADR-0011 §4), which carries between weighings as between decisions.
  Shown by the probe: plans made first at the day's start and thrown away left every save
  section's digest unchanged with the approximations off, and changed 16 of 65 with them on.
- **Why not in parallel.** Planned from the state at the day's start, as §2 had it, a fifth to a
  quarter of weighings shared their hours differently (in a settlement of 10,000, 19–25 % of
  first members' and 22–28 % of later members', 16–22 % of the shared minutes moved; 13–30 %
  and 6–19 % in settlements of 400), and lived that way for thirty days the members of a
  household chased the same need (building +41 %, gathering +67 %, hired work +85 %, new fields
  +20 % on the bench). Replanning only the weighings whose reads changed would be exact, but
  would track everything the decision and its facts read, for at most 1.5–2× on four cores:
  weighing is 41–46 % of a household day in settlements of 400 and 59–66 % at 10,000.
- **What may still run on every core:** derived structures a weighing reads (site and ground
  searches, travel fields, route landmarks), prepared at midnight under ADR-0028 §3 and applied
  in id order, so the day is unchanged.
- **Revisit when:** a household day is designed whose weighings read only the state at its start
  and a ledger of the day's claims (each household's members against their own earlier blocks),
  with Gate C run again; or a profile shows weighing far above two thirds of a day.

## Note (2026-12-05, plan §8 35, eighth item): the midnight preparation measured, not worth it

Decided by Claude under standing owner authority (2026-12-05); nothing that runs changes (plan
§9, "ADR-0032's midnight preparation measured"). In a settlement of 10,000 household-resolved,
what weighing reads that is a function of the state at midnight is small: field-site searches
that would stand from midnight 1.9 % of a household day, building ground at most 0.8 %, travel
fields under 0.3 %, and no route searches (a weighing reads the travel field; the blocks' routes
are new pairs each day, and after a survey those asked before are about 1.3 % over a month).
At most about 4 %, under 1.05× on four cores, against ADR-0028 §3's pool and its gate of equal
digests at 1, 2, 4 and 8 workers: **not worth it**, and not built. "What may still run on every
core" stands as allowed, not planned. Weighing was 51 % of a steady household day with the
approximations on and 70 % with `--exact`, its scoring (the purchase's walk over every seller,
paid work) the largest part, which reads what earlier households leave.

## Amendment (2026-12-16, the owner's decisions of 2026-12-10, item 4): the fraction of a repetition, and walks between blocks

Decided by the owner (2026-12-10, plan §9, item 4: a focused candidate, not a rewrite), built by
Claude under standing owner authority (plan §9, "The household day lives the fraction of a
repetition"). Amends the DG amendment's "hours are shared by expected repetitions" and §2's blocks:

- **The fraction lived.** Each option of a part is lived its whole repetitions and the fraction of
  one it wants as a last repetition shortened to fit, as a Detailed session fits the light left,
  where that work holds its activity's shortest session and the option is not taken once a day;
  other fractions are rounded by largest remainder as before, and every other option's count is
  what that rounding gave it before any fraction was lived (plan §9, probe of 2026-12-17).
- **Walks between blocks.** Within a part a member sets off from where their last repetition left
  them, walks home first to work at home, and walks home at the part's end for the meal or the
  night, as a Detailed day's next activity does.
- **Unchanged:** effects land at midnight through each behaviour's own function, every member is
  parked at home at the day's end, nothing is saved that was not, and Detailed worlds are
  untouched. Gate C still governs the default (§5); its tolerances are not widened.

## Amendment (2026-12-17, the owner's decisions of 2026-12-17): Gate C's household side lives three runs a fixture

Decided under the owner's "All other decisions I missed, go with what you recommend" (plan §9,
"Pending questions settled as recommended", item 12), built by Claude (plan §9, "Gate C's household
side lives three runs a fixture"). Amends §5's runs:

- *(2026-12-25: three **distinct** household lives a fixture. Two streams often came to one year, so
  a year lived twice is counted once and further streams are lived until enough differ, at most five
  for each life wanted; too few is a red that says so. Plan §9, "A year lived twice is one sample".)*
- **Three household runs a fixture** (`consistency::HOUSEHOLD_RUNS`), against the same twenty
  Detailed runs, so a per-head aggregate is not decided by one event in one run (an infant who dies
  in one run and not another). Since 2026-12-05 the gate had lived one, because household runs
  that differ only by tie-break stream are identical figure for figure.
- **How the runs differ.** Each lives the fixture's first day in Accelerated mode (Gate B's
  compared mode), the events of an instant ordered by its own tie-break stream, and lives
  household-resolved from the second midnight; a resolution set after a midnight takes effect at
  the next, as an observer's switch does. Keyed draws (a death's, a sickness's) stay the world's on
  both sides, as the Detailed runs' do, so the two sides stay paired by those draws and differ by
  the order of events alone, as the Detailed runs differ from each other.
- **The verdict:** for each aggregate, the mean of the three household runs against the mean of the
  Detailed runs, within the aggregate's tolerance, as Gate B's mean of its Accelerated runs is. The
  tolerances are unchanged and are not widened; the calibrated column is still the Detailed runs'
  alone.

## Amendment (2026-12-23, the owner's decision of 2026-12-23): a finished field block goes on to the next field

Adopted by the owner (2026-12-23) on the condition that Gate C, run again on that day's code, came
out no worse, and it did: the base fails on the coast's leisure alone (−3.1 % against 3 %), and
with the rule every row is within its tolerance on both fixtures (plan §9, "The household day's
field block goes on to the next field: adopted"). §2's sentence "A block whose precondition no
longer holds when applied (…) yields nothing and its minutes go to the household's next block,
else to rest" gains:

> A field block whose field's task is done (by an earlier repetition or member) first weighs again,
> as a Detailed member who finishes a field decides again, and lives its other repetitions at the
> same task on the household's next field that needs it; only with none do its minutes go to the
> next block, else to rest.

- **Unchanged:** Detailed worlds, saves, Gate C's tolerances, and what a household reckons its next
  harvest by (`farm::days_to_harvest`) and borrows on, which the owner chose to leave alone.
- §5 still governs the default: this amendment turns household resolution on nowhere.

## Amendment (2026-12-25, breadth-first slice B29): grain goes to a neighbour's mill

Decided by Claude under standing owner authority (2026-12-23), built by Claude (plan §9, "Grain goes
to a neighbour's mill however days are lived"). Amends §2's list of what is not taken: `Mill` was
left out in the code with the journeys to another place, but §2 never named it, and a mill trip never
leaves its settlement.

- **A trip to a neighbour's mill is lived as a block**, through the Detailed day's own facts, scoring
  and effect (`mill_facts`, `mill_grind`); there is no second model of it. Members are weighed and
  lived one after another, so the wheel's day is shared first come, first served, in the household
  day's order.
- **It is not taken once a day:** the fraction of a trip is lived as a shorter session, as the
  2026-12-16 amendment has it.
- **A repetition is weighed again before it is lived**, as a member's parts of the day are weighed
  before any of them is lived: it is cut to the grinding left, and once the household wants no more
  flour or the wheel's day is spent it yields nothing. The minutes go to the part's next block, else
  to rest.
- **Unchanged:** worlds with no mill at a neighbour's, saves, Gate C and its tolerances.

## Amendment (2026-12-30): a claim laid is seen by the rest of the day

Decided by Claude under standing owner authority (2026-12-30; plan §9, "A household day weighs again
after a claim"). A member's morning, afternoon and evening are weighed before any of their day is
lived (amendments of 2026-10-21 and 2026-12-04). §2 gains:

> Once a member has laid a claim (new ground marked out, a home or a workshop begun), each part of
> their day not yet lived is weighed again before it is lived, at the minute it was first weighed at,
> from the home as it now stands. The household sees its options afresh, as after a claim in a
> Detailed day. New ground a home was begun on earlier in the same part is not marked out: its time
> goes to the household's next field that needs the same work, or to the part's next block.

- **Why:** an afternoon weighed onto ground the morning went on to claim marked out a second field on
  the same rectangle, and one piece of ground gave two crops. And within one part a home is begun
  before new ground is marked out (activities stand in id order), and only the home's plot asked
  whether its ground was clear, so a field could be laid over it.
- **Cost:** one or two weighings a member-day with a claim in it, none on any other.
- **Unchanged:** the first weighings, how a part's hours are shared and rounded, Detailed worlds and
  saves. Fields doubled in a save made before this are left as they are: taking one away would take
  a crop from a household. §5 still governs the default, and Gate C is to be read again.

## Amendment (2026-12-30, live-scale slices L06.2 and L06.3): the household day in three parts, last at its midnight

Decided by Claude under standing owner authority (2026-12-23), built by Claude (briefs
`live-scale-slices.md` and `wave-e-prep.md`, L06). It makes ready for a day whose households live it
spread over the clock (L06.4), which is not decided here: every household-resolved day is still
lived whole at its midnight. §2's first point, "at the midnight that begins the day, after
`on_day`", becomes:

> At the midnight that begins the day, behind all of that midnight's work: after the day's, and
> after the month's and the year's where they begin.

- **Why last.** A place lived by household planned the first of a month on last month's ways, while
  its neighbours lived by the minute had the ways just surveyed, and the survey and the year's
  reckoning already held its new day. Now they read the old month's and year's world, whichever way
  a place is lived. The holds its plans end, the events it sets and a mode changed at that midnight
  follow the household days, wherever they stand. On other midnights nothing is moved.
- **Three parts:** a place is begun, each of its households lives its day, the place is closed (its
  machines run by the hands that came, what was learned beside a knower credited, its company met).
  Settlements in id order and households in theirs, as before: at most one place is half lived at a
  time, and none when the clock rests.
- **What weighing keeps** (ADR-0011 §4) is set aside once before the first household lives, and each
  household's own as its day ends, so a save at that midnight still lives on as if never made. It is
  set aside too at a midnight that leaves no place lived by household, once those brought back have
  decided: at Max a save made there lost what the world it came from kept.
- **Common work is paid for as each household's day ends**, where a law has it paid. It waited for
  the next event or midnight, and a save made before then lost it.
- **Whoever lives by household schedules nothing.** A walk of theirs ends as it is begun, so its end
  and the bridges and gates on it are no events. The queue holds only what someone will act on, and
  the draws that settle a minute's order are taken only for those.
- **No light by gas or the wire is counted in such a day**, in weighing or in doing: at its midnight
  its evening is neither lit nor dark yet. Its people burn their own lamps. Street lamps, lit from
  dusk to sunrise, count as they stand at midnight.
- **What changes in lives.** From the first of a month on, where such places walk; once, the order
  of events at one minute for those living by the minute in the same world; the day pay for common
  work arrives, where there is such pay.
- **Unchanged:** worlds lived wholly by the minute; saves, as nothing half lived is saved and the
  resolutions are still a setting, never saved; effects dated midnight; Gate C and its tolerances.

## Amendment (2026-12-30): what is had once leaves the rest of its time to the others

Decided by Claude under standing owner authority (2026-12-23), built by Claude (plan §9, "An hour's
trying takes an hour"). Amends the DG amendment's "hours are shared by expected repetitions" for an
option taken once a day, or a claim on new ground, a home or a workshop:

- **An option wanted more often than once is had once, and the minutes it leaves are shared among
  the part's other options** by their own probabilities, as a Detailed day's next decision weighs
  what is left once it is had. Before, they were spent at home.
- **Why now:** since slice B06 people try at any trouble, and a session of trying, an hour long and
  had once a day, is often the likeliest thing by far. Whoever chose it eight times in ten spent
  one hour of a half-day at it and most of the rest at nothing.
- **Unchanged:** a part in which no such option is wanted more than once, to the bit; Detailed
  worlds; saves; Gate C, which still governs the default (§5), and its tolerances.

## Amendment (2026-12-30, live-scale slice L06.4): the day may be spread over the clock

Decided by Claude under standing owner authority (2026-12-23), built by Claude (briefs
`live-scale.md` §5 and L06, `live-scale-slices.md`); that worlds of more than 3 settlements and
about 10,000 people are to be lived by household from the start, and people away from the view shown
living yesterday's day, was decided by the owner on 2026-12-23. Lived whole, the household day stops
the clock at midnight for as long as it takes. A switch, **off unless set** and set nowhere yet
(`Sim::set_household_days_spread`), has it lived in the day's minutes instead. With it off, nothing
in §2 to §4 changes.

- **At the midnight** nothing is lived. The places are queued in id order, each with its households
  in theirs. A household with `c` members queued before it, of `N`, is due at minute `1 + c × 1320 / N`,
  at the latest 22:00: the minute depends on the world alone, never on speed, load or the view.
- **At its minute** a household lives the whole of its day as it would have at midnight: all of it
  is dated from that midnight, by that midnight's light and with the approximations it began with.
  The minute is a cadence, not a scheduled event, so no tie-break is drawn. It comes before that
  minute's events, and before the next midnight's work, so no day is left half lived.
- **A place closes** behind its last household. Whoever has died since they lived the day is met by
  nobody and works no machine.
- **The day under way is saved** (save 242): what is left of it and what the place half lived holds.
  It is not a setting but a day's unfinished work. §3's "a world loaded is wholly Detailed until set
  again" gains: **but for the rest of the day under way, for which its places stay parked.** They are
  Detailed from the next midnight unless set again. Brought back at once, as a world whose days are
  whole still is, they would live part of the day twice. A save of 241 or earlier has no day under
  way and loads as it did.
- **Shown.** Whoever has yet to live the day is shown in yesterday's block for the minute, where
  there is one, else at home. §6's block by the clock is otherwise as it was.
- **The chronicle** stays in the order of its times: an entry of a day lived later than its midnight
  carries the minute it was lived.

**Where the two may differ.** By the last minute of a day, a world wholly lived by household in
which nothing of the table happens is the same, the chronicle's minutes apart. They are compared
at 23:59, never at a midnight: whole, the day beginning is lived by then, and spread it is not.

| Cause | Whole midnight | Spread |
|---|---|---|
| Neighbours living by the minute use the same springs, wild stocks, wells, goods for sale, jobs, hired fields, mill's day and polity stores | They come after every household | Whoever comes first, by the clock |
| A crossing opens or falls, a gate or an enclosure's sector changes, a building is finished | All walk and look at midnight's world | Later households find it as it then stands |
| A fire or a band in the day | The places it touches were held or lived already | A place queued lives its day beside it; it is held from the next midnight |
| Gas and current paid for, trains unloaded, telegrams, gates kept | After the day | Later households find what they have done; light by gas or the wire is counted in neither |
| Street lamps | As they stand at midnight, lit the evening before | As they stand at the household's minute: out from sunrise, lit again at dusk |
| What a household's day sets for a time of that day already gone | Falls at its time | Falls at the household's minute |
| Someone dies, is born, marries or moves in the day, by an event | They have lived the day already | As the household stands at its minute: the dead do not live it, and whoever was born since midnight, came from a place by the minute or went to one is passed over |
| Boats held for a plan the day ended | Let go once all have lived | Let go at the household's minute |
| Pay for common work where a law has it paid | At the midnight | At the household's minute, from the store as it then stands |
| A run that stops at a midnight: a skip, a year's record, a report | Reads the day beginning as lived | Reads it as not yet lived: one day later in what it counts of days lived by household |
| A world loaded and not set again | Its places take up the day at once, Detailed | Parked to the next midnight |

- **What does not differ:** nobody's needs are settled by a neighbour, only by what they do
  themselves, so waiting costs no one a meal or a night. Stores, wells and water never settle
  backwards. Draws keep their keys, which name the day and not the minute.
- **Unchanged:** every world as it runs today; worlds wholly by the minute; Gate C and its
  tolerances. §5 still governs the default. Before the switch is on by default for any world, a paired
  run with one place by the minute, Gate C, and a town's worst hold are to be read (L06's proof).

## Amendment (2026-12-30, breadth-first slice B12): journeys to other places

§2 lists `Visit`, `Fetch` beyond the settlement and `Carry` as never taken by a day lived by household.
Once most of a world is lived that way, no word, price, craft or load passes between its places. A switch,
**off unless set** and set nowhere yet (`Sim::set_household_journeys`), makes those three **journeys**.
With it off, nothing above changes. `Band` and the fire behaviours stay not taken.

- **Whether.** At the start of each part of their day a member weighs the trips on foot they would
  weigh by the minute, beside what the part's hours are shared among. Each is wanted as often as those
  hours would hold it, one time at most, and one draw, keyed by the person, the day and the part, says
  which if any. One journey a day, and one a household to buy. No number of trips is written anywhere.
- **What it costs** is taken when it is drawn: the minutes there and back by the household's travel
  field at their own pace, and of the work, out of that part of the day and those after it; the effort
  of a walk; and the company they go without.
- **The far end is queued,** and lived once every place's day is: whole, at the end of that midnight's
  days; spread, between 22:01 and 23:50. One at a time, by the person's id, so the order is the same both
  ways. By 23:59 the two worlds are one, as for the rest of the day.
- **One function names both places** (`Population::live_journey`). The person walks there by the
  route, does what someone come by the minute does, by the same functions, walks home and is parked.
  Goods and coin pass only through `transfer`, from one party's stores into another's, and are never
  on the road. The day's shares, which other work may one day plan side by side, stay within one place.
- **§4's sentence** "a household-resolved fetch within reach of its settlement is a block whose goods are
  in its stores when applied" is replaced: it is a journey, its block in the day shown and its goods in the
  stores once its far end is lived. A Detailed place is journeyed to as any other. Its people meet the visitor
  in talk and trade, and their own day is not moved by it.
- **Saved** (save 245, added only): the journeys of a day under way, and how many are done. A
  world loaded finishes that day's, and has none after it unless the switch is set again.
- **A bound on word.** While journeys are open a household holds at most 48 reports of prices elsewhere, the
  latest, and tells 16 in a meeting. Without journeys both are as they were.
- **What differs from a day by the minute,** besides §2's own differences: boats, carts and rides carry
  nobody on a journey, so what is weighed for them is the walk alone; the far company is the people of the place who
  are not on a journey themselves nor, by the minute, on a trip elsewhere, not those at the hearth that
  minute, and two visitors do not meet; someone come by the minute to a place lived by household does not meet
  whoever of it is on a journey that day where days are spread, but may where a day is lived whole, for
  such a day is over at its midnight and no save holds who went; whoever was sent for a good finds what is left after the lower ids; a journey that takes longer
  than reckoned is counted, not cut short.
- **Before the switch is on for any world,** the paired reading of PROJECT_PLAN.md §9 (2026-12-30, "Goods
  and word between places in skipped time") is owed, and Gate C.
