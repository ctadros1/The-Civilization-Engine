# ADR-0048: A want weighed over years

Status: Accepted (2026-12-30) for the pull toward machines only, built by slice B08; not yet run or
measured
Date: 2026-12-30
Milestone: M11, breadth first (`docs/briefs/breadth-first.md`, slice B08)
Amends: ADR-0003 (what a choice is worth), ADR-0006 §1 (tools wanted by the work they do)

## Context

A trip for ore was worth one load, two thirds of a missing tool, whether the ore was for a hoe or
for a dynamo that takes two tonnes of it. A whole day's work on the dynamo itself was worth no more
than knapping an axe, and cost a day's effort. Three taught settlements built none in eight years.
Read closely (PROJECT_PLAN.md §7, M11d's fourteenth part) the want never pressed against water, wood,
fields and an easy year's leisure. "A want weighed over years" was then put off until it had an ADR
(PROJECT_PLAN.md §9, 2026-11-20).

The owner has kept lifetime discounting an experiment, "with current defaults unchanged" (§9, the
decisions of 2026-12-16, item 4; part C "nothing is proposed for adoption until it reads"). The
later breadth-first plan gives this ADR to B08. Both hold: the discount is used for one new thing,
and every weighing there was before keeps its numbers.

Research read: 04-07 §1.6 and §2.2 (a long-run rate of 0.05 a year, range 0 to 0.20; a present bias
of 0.9 for effort, range 0.8 to 1.0), `docs/briefs/what-machines-cost.md`.

## Decision

1. **What is weighed.** A machine that takes or gives power (a wheel, an engine, a motor, a dynamo)
   that a household wants and has none of in use. A hoe, an oven and every other good pull as they
   did, to the bit.
2. **Its worth.** The hours of its own work it would save the household a year, times
   `0.9 × (1 − e^(−0.05 L)) / 0.05` for the `L` years it lasts at that work (at most 20, as the
   reviews count): 11.4 years for 20. The hours are those the household's own reviews reckon: work
   done by power in place of by hand, a pit not bailed, light. A dynamo is credited what its owner
   gets, its own home's light and what its neighbours would pay by the meter, less the lines and what
   turns it, and never what the neighbours save. The neighbours are taken to be as the owner is, each
   with a straight line to itself; the reviews ask each of them, and choose the lines, once it stands.
   Water is taken to run a race full, since the machine is weighed for its years and not for today.
3. **Its cost.** All the hours it takes from the ground up, by the ways the household would use, and
   for an engine that is to turn a dynamo not yet made, the dynamo's too.
   Where nothing says what some part would cost, there is no worth over its life, and the pull is as
   before. So it is while no body of its ore is known.
4. **A step is worth its share.** The worth, times the share of the whole work the step does: a load
   of ore by the hours a kilogram costs the household, a session by its hours. It is told in points as
   a walk is, `w_walk_hour` an hour, and counts in place of the old pull where it is the greater,
   under the reason "what it would bring over its life".
5. **Guards.** Nothing where the worth is no more than the cost. The worth falls with the household's
   food security (ADR-0047 §2), to nothing at three quarters of the way to the harvest. One step is
   worth at most `w_food`, what an empty store is.
6. **The share is of the whole work, not of what is left.** Divided by what is left, the last loads
   would each be worth nearly a whole machine, every pull would end at the cap, and the cap, a number
   somebody chose, would decide instead of the discount.
7. **A long session is chosen by what it brings.** Work toward such a machine lasts until its worth
   reaches the cap, within the activity's shortest and longest. One that asks a setup each time (a
   charcoal mound) is sized by its makings, as before.
8. **What it cannot make it asks for, and others may answer.** A household asks its settlement's
   market for the materials and fuel its machine is short of, each at no more than its own cost of
   one times the times over the machine repays itself. Of a machine with one part it has no way to,
   it asks for that part, at what the worth leaves once all the rest is paid. All it asks for together
   is no more than what it holds beyond its keep would pay for, and its purchases use the same
   figures, so that whoever answers finds a buyer. Whoever is housed, sure of
   its food and able to gather, dig or make such a thing for less than that weighs doing so, for the
   share of the price its own hours leave, under the reason "it is short in the market". Finished
   machines that stay where they are made are still not sold.

The reviews that set a mill, an engine, a line, a well or a bridge go on counting their years whole.

No save, wire or content number: everything is worked out when asked.

## Consequences

- A household sure of its food may spend its slack hours for seasons on one machine, where that repays
  it.
- Two measures of one thing stand side by side: a review may say yes to a machine that repays its work
  over whole years and not over discounted ones. It is then wanted and pulls as before.
- An hour of light counts as an hour of work, or as what an hour of the lamp it has costs, as in every
  other choice about light. So a home without a lamp finds a dynamo worth more than one with a lamp
  does. That is generous, and it decides most of a dynamo's worth.
- A load worth more than the cap is worth the cap. Long hauls for a very good machine and for a good
  one therefore pull alike.
- What is asked for toward a machine is wanted by the same record as any other want, so its price, the
  wages offered to make it and the errands to another market move with it.
- An order is brought up to date at the weekly review, so it can be some days out of date. A machine
  with two parts nobody can put a figure on asks for neither.
- What is asked for toward a machine, worked metal too, is bought as far as what the household holds of
  the payment beyond its keep will buy, a load at most and from a kilogram up; less than a kilogram only
  where less is all it is short of (the owner's decision, 2026-12-31; until then worked metal was bought
  by the whole load or not at all, and the first trial, homelab run 52862959774, was lived so), or where
  a kilogram costs more than one person can carry there, and then for a full load of payment. What is
  dug, gathered or burnt is bought no further than its order, or a kilogram where that is less. Worked
  metal wanted for no machine worth asking toward is bought by the whole load, or all that is short, as
  before.
- Forbidden: a rule for a named machine, and a worth credited to one household for what another saves.

## Alternatives considered

- **Raising `w_tools`.** It would pull hoes and dynamos alike.
- **The share of what is left** (the first spec). See 6.
- **Counting the years whole.** One measure less, but it takes no account of a wait of many years.
- **Discounting the reviews too.** The owner's experiment, not ours to adopt here.
- **A plan of work kept in the save.** Nothing asks for one yet: what is short says what is left.

## Revisit when

- The discounting experiment is adopted or dropped: then one measure for all.
- A paired world shows hunger, cold or untended fields beside the same world without the pull.
- Wells, buildings, boats, or works that no hours speak for (a kiln, a furnace) are to be weighed.
