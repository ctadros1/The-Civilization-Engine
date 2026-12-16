# Brief: when a hungry household weighs leaving

Status: **chosen and built** (proposed 2026-11-29; the owner chose option (a) on 2026-11-30, "go
with your recommendations on all four briefs"; plan §9 "Four briefs decided by the owner"). Plan §8 27, sixth item, from the giving-up slice 1 run report's
reason counts. Nothing here is built before the owner chooses (§5); the giving-up brief's slice-1
choices of 2026-11-28 stand.

## 1. What was seen

The giving-up slice 1 lets a household that gives up weigh staying, the places it knows and the
exits it knows, each plan first passing a physical screen (`population/giving_up.rs` `screen`). In
one four-year run of the famine-wave scene (`neighbours --years 4 --wave-year 1 --wave-households
20 --wave-months 1`; each run draws its own world, so one sample), 297 households reconsidered and
248 stayed, 244 of them with no other feasible plan, and none of those 244 knew no place to go. Of
8,329 plans screened out, 5,377 had no walker at all, 1,961 could not carry their carried, 970
lacked the walk's food, 11 water, 9 a walker's collapse and 1 a route. The hungry know where to go;
by the time they weigh it, they cannot walk there.

## 2. Why (checked against the code, `d5d6bc31`)

- **The trigger** (`life.rs` `departures`): a household weighs leaving only once its food is below
  a day's need **and** its members' mean depletion is at least `leave_at_depletion` (0.3), with no
  crop of its own ripe within `leave_unless_ripe_within_days`; then it draws daily against
  `leave_chance`, at most `leave_per_day` (0.1).
- **The screen**: a member past `collapse_depletion` (0.6) is carried, as are those under
  `walking_age_years` (4) and the sick.
- So a household starts weighing when its members average 0.3 into their reserve, waits ten days
  or more for its draw, and by then its youngest and weakest are past 0.6: carried, by fewer and
  weaker carriers. The window between the two thresholds is where a move is still possible, and
  the trigger opens it late and narrowly.
- **The ordinary review** (`moving.rs` `review_residence`, ADR-0018 §5) already weighs the food
  forecast there against here, but only on a household's keyed day of the year and at the events
  that call it early (`review_due`: a raid, a faction, word told, a household formed, suspicion,
  sickness). A short outlook is not one of them, and a move there needs the same place to win
  several reviews running (`leanings`).

## 3. What the research says

Research 05-06 §1.4: "Famine migration should respond to expected access to food, not only current
hunger. Households may send workers, seek relatives, sell assets, seek relief, or move together...
Starvation can also make travel impossible." 05-02 §4.1: work capacity falls with lean tissue,
illness and fatigue, not linearly with yesterday's food; the depleted reduce voluntary activity.
Both support the screen (the starving cannot walk far) and point at the trigger: the choice
should come from what a household expects, while it can still act on it.

## 4. Options

- **(a) Reconsider on the outlook (recommended).** The same nightly reconsideration among screened
  plans (slice 1: staying always among them, the survival screen, the keyed draw) is also opened
  when a household's **outlook** is short: its food in hand plus what its fields should bring
  before its next harvest, and its share of others' spare, covering less than `outlook_short` of
  its need over the wait, whatever its depletion. Reconsidering is not leaving: with food still in
  hand, most such households will draw staying, and those that go walk while they can. Read from
  saved state (stores, fields, the outlook already computed for `move_worth`), so no save change;
  one more keyed purpose. The depletion gate stays for the hazard as now; the outlook opens a
  second, earlier door to the same choice.
- **(b) A short outlook as one of ADR-0018 §5's review events.** `review_due` gains the household
  whose outlook is short; the ordinary review weighs it. Smaller, but that review moves only after
  several winning reviews and has no physical screen, so a household could decide to go the day
  it can no longer walk, and the plan it weighs is not slice 1's.
- **(c) Lower `leave_at_depletion` or raise `leave_per_day`.** A tuning toward fewer deaths in one
  scene; it keeps the trigger on hunger, not expectation. Not recommended.

Out of scope, as the owner chose on 2026-11-28: splitting a household (sending workers ahead),
which the research also names; it waits until asked.

## 5. For the owner to choose

1. Option (a), (b) or (c), or none (record the finding and leave the trigger as it is).
2. If (a): whether a household that reconsidered on its outlook may do so again only after a
   cool-down (`outlook_review_days`, a prior) or nightly while short; the brief's lean is a
   cool-down of a week, so staying is chosen afresh as the outlook worsens without a draw a night.
3. The prior `outlook_short` (the brief's lean: 0.5 of the wait's need covered), logged as a NUDGE
   with the scene figures that set it, never tuned toward a death count.
4. ADR-0018 §5 amended in one paragraph (a short outlook is a reason to reconsider among screened
   plans); no new ADR, no save change, content API bump for the two priors.

## 6. Tests and measures (if built)

- A household with a month's food and no harvest within the wait reconsiders while its members are
  under the walking threshold; one with a harvest coming within the wait does not; one with food
  for the wait does not.
- Staying remains drawn by most households with food in hand (the survival screen unchanged).
- Determinism: the draw keyed by purpose, household, day and pass, as slice 1's; a world saved the
  night it reconsidered on its outlook lives on alike.
- Reported, never targeted: the famine-wave scene's reason counts and deaths before and after, over
  several runs (each draws its own world).
