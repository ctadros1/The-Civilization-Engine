# Brief: food carried beyond the year

Status: **built and measured: no effect on the fall it was for; not adopted** (2026-12-04,
scratch `claude/carryover`, `96f65dce`, the default 0; §5). Written by Claude under standing
owner authority, for plan §8 32, thirteenth item. It changes who eats, so it is built and measured before any promotion,
and it is promoted only once §8 31's fifteenth item (the notables' gate) is decided. No save,
wire or ADR change is proposed; a new people-profile parameter with a default is.

## 1. What was seen

World 1 has fallen in four of five long runs. The probe of plan §8 32, third item (scratch
`claude/yield-probe`, saves of long run 47177094014) read Otterfield's fields' harvest records:

| Calendar years | Reaped | Yield | Grain | Needed by its people |
|---|---|---|---|---|
| 40 to 45 | 29 to 32 ha | 856 to 941 kg/ha | 26 to 28 t | about 23 to 26 t |
| 46 | 35 ha | 590 kg/ha (season-limited on 137 of 141 fields) | 20.8 t | about 28 t |
| 47 | 39 ha | 529 kg/ha (150 of 155) | 20.5 t | about 25 t |

- **Hands never bound the plan.** They allowed 53 to 66 ha against needs of 38 to 52 ha.
- **The plan is sown.** Replayed on today's code, Otterfield sowed 39.5 of 46.0 ha planned in
  year 46 and 40.2 of 44.1 ha in year 47, with no prepared ground left unsown.
- **The plan's caution works as designed.** It plans on 0.8 of the yield expected (research
  10-01 §2.3: the 10th to 30th percentile). That year came in 6 of years 22 to 47.
- **But it covers one year and nothing beyond.** In normal years the store is a little above
  one year's need. Two lean years in a row come about once in twenty years, and the second
  finds no store. World 2's Sedgestead showed the same, at about 0.4 ha a head (plan §9,
  "Sowing does follow a falling carryover").

## 2. What the research says

- 08-20, the carryover rule, distinguishes three stocks:
  - food to bridge the ordinary interval between harvests;
  - precautionary stocks carried beyond that interval;
  - seed and fodder, eaten only at the cost of future production.
- 08-20's parameter table gives a desired precautionary carryover of **0 to 90 days** of
  household consumption beyond ordinary needs, as a design prior. Actual attainment depends on
  wealth, expectations and storage costs.
- 08-20 also warns that a full granary after harvest is not necessarily a large reserve, and
  that pre-industrial grain could survive more than one year, though carryover was generally
  small.

The content has the first and third stocks; it has no second.

## 3. Options

### (a) Plan to carry some days beyond the year (Claude's recommendation)

A household plans to grow its year's grain, as now, plus what its store will lack of
`carry_days` days of food at the next harvest.

- **The amount to add:** `carry_days` × daily need, less the food it expects to hold at the
  next harvest. That expected store is its food now, less its need until that harvest.
- **Self-limiting.** A household whose store already carries the days plans no more than now.
  One that ate its store in a lean year plans more the next spring, as research 08-20's
  carryover rule describes. Nothing is set aside or locked: the stock is ordinary food, eaten
  first in a crisis, unlike seed.
- **Where it applies:** `farm::need_area_ha` gains the shortfall as extra grain; the plan is
  still bounded by hands and never less than ground begun (`plan_area_ha` unchanged).
- **Seed kept at threshing follows the larger plan,** as it follows the plan now. This is the
  cost: seed protected for more ground.
- **`carry_days` chosen by replay:** 30, 60 and 90 days from world 1's year-46 save and world
  2's year-40 save, against today's code, reading year 47 and 48's dead. Take the smallest
  that saves most of them; the long run then checks that worlds do not grow too fast (the
  Population row's bound).
- **Cost:** hands allowed about 20 % more than the need in Otterfield, so 60 days (about 16 %
  more grain) mostly fits; households bound by their hands sow what they can, as now.

### (b) Plan on a more cautious yield

Lower `plan_yield_share` from 0.8 to, for example, 0.7.

- **One number, cheaper.**
- **But it plans every year as if poor** whatever the household holds. It does not respond to
  an emptied store, and its source is a percentile of one year, not a carryover. Not
  recommended.

### (c) Leave it

Falls in a lean pair of years are history's too. But four in five long runs in one world says
the margin is thinner than 08-20's prior allows. Not recommended.

## 4. If (a) is built

1. Add `farm.carry_days` (default 0 while measuring) and the shortfall in the plan, with unit
   tests:
   - a household holding the days plans as now;
   - one holding nothing plans the days more, bounded by its hands.
2. Replays at 30, 60 and 90 days, reading the dead, the area sown and the stores at each
   1 January of years 46 to 49.
3. Set the default; chain; a long run (the dashboard's Population, Vital rates and Gini rows).
4. Held for promotion with the rest until §8 31's fifteenth item is decided.

## 5. Measured (2026-12-04): not adopted

Option (a) was built on scratch `claude/carryover` (`96f65dce`, `farm.carry_days`, content API
244, the default 0) and world 1's year-46 save replayed three years at 0, 30, 60 and 90 days:

| Days | Sown, years 46 / 47 / 48 | Otterfield's food on 1 January 47 / 48 | Year 48 |
|---|---|---|---|
| 0 | 39.5 / 40.0 / 45.2 ha | 365 / 265 days | Otterfield empties; its neighbour 12 to 51 people, 59 starved |
| 30 | 40.2 / 40.8 / 44.8 | 369 / 266 | empties; neighbour 72, 32 starved (9 at Otterfield) |
| 60 | 39.5 / 39.8 / 44.8 | 367 / 255 | empties; neighbour 28, 75 starved |
| 90 | 39.8 / 41.0 / 45.5 | 367 / 259 | 8 left (13 starved); neighbour 37, 50 starved |

- **The plan found nothing to add.** In each spring Otterfield's store held about a year's food,
  so its store at the coming harvest was already beyond any days asked. The area sown did not
  move.
- **The settlement as a whole was not short.** On 1 January of year 48 it held 255 to 266 days
  of food, enough to reach August's harvest.
- **The fall is one of who holds the food and where people go.** Most households held days, a
  few held the rest (plan §8 31, thirteenth item: 20 of 25 households held 2 to 8 days in
  April 48, fed by six givers). When the givers ran dry, households gave up and crowded into a
  small neighbour that could not feed them, where most of the dead died. That is the case of
  [destination-crowding](destination-crowding.md), which waits on the owner.

So (a) is not adopted: it adds a rule and a parameter that did nothing for the fall it was
built for. The scratch branch keeps it if a world is ever found short in aggregate.
