# Brief: cooking fuel apart from the fire kept in, and the lean hearth

Status: **taken** (2026-12-17; measured alone, plan §9 "Cooking fuel apart from the fire kept in: measured and taken"; built as a candidate on `claude/cooking-fuel` 2026-12-16; the oven's count and the household page's words, report-only, §12, 2026-12-17). The
owner's decisions on the designs of 2026-12-16 (plan §9, item 1): "Proceed with the cooking-fuel
and fixed-wage candidates, measured separately. Protect cooking wood, count fuel once, and
preserve each worker's accepted payment terms." What was built, and the questions of §10 decided
under that item, are in §11. The design as returned follows unchanged. The owner approved a scoped design on 2026-12-10 (plan §9, "The
owner's decisions on the review of 2026-12-10", item 9):

- cooking fuel is separated from warmth and the hearth's other uses;
- the earlier cooking estimate does not replace the whole existing hearth burn;
- the design shows how shortages change feasible meals and hearth use;
- there is no double counting, no blanket fuel cut, and no tuning toward every household always
  having wood.

The design and an amendment to ADR-0033 come back before anything is built. The amendment is
appended to [ADR-0033](../../decisions/0033-power-fuel-and-the-works.md) as a proposed section;
its accepted text is unchanged.

Sources in the plan: §8 19, ninth; §8 20, eleventh; §8 23, twentieth; §8 36, twelfth (a) and
(b), and thirtieth (b); §8 37, "For the owner", "The lean hearth"; §9 entries named below.

Code read (on `04469e57`): `civ-agents` `person.rs` (`Household::stores_and_ash_at_time`,
`settle_stores`, `fuel_credit_kg`, `fuel_kg`), `population.rs` (`fuel_per_day`, `stores_now`,
`spare_fuel_kg`, `fire_wanted_kg`, `eat`, `eat_from`, `eat_from_by`, `LEAN_FUEL_DAYS`, the
making path's `hearth_kept`, the tool-materials walk's `beyond_hearth`), `population/market.rs`
(`hearth_keep`, the sale keep, `fuel_short`), `decide.rs` (the fuel patch's terms), `make.rs`
(`units_in`, `start`, `in_use`, `fire_waiting_kcal`), `params.rs` (`fuel_ratio`). Content read:
`people/early_farmers.toml` (`fuel_kg_per_person_day`, `fuel_target_days`), goods `firewood`,
`groats`, `meat`, `fish`, `bread` and `oven`, recipes `bake_bread`, `bake_bread_oven` and
`build_oven`.

Research read: 08-23 (all), 08-24 (all), 08-16 §1.4, 07-06 §2.3, 03-06 §2.5.

## 1. What happens now, and what it costs

### 1.1 The hearth as built

- **One daily burn.** A household's hearth burns `fuel_kg_per_person_day` by calendar month
  times its members: 0.7 kg a person in June to August, up to 1.5 in December and January
  (`fuel_per_day`). It is reckoned in kilograms of the first fuel (firewood). Other fuels burn by
  their heat (`fuel_ratio`). The burn runs continuously between settlings, in catalogue order of
  the fuels held, until none is left (`stores_and_ash_at_time`).
- **What the burn holds.** Baking carries its own fuel in its recipe: 0.5 kg of wood a kilogram
  of flour on the hearth, 3 kg a firing in the oven. The content's comment says the month table
  was lowered by 0.3 kg a person to leave bread out. The boiled dishes (groats, meat and fresh
  fish, `cook_wood_kg` 1.4, 0.75 and 0.6) are inside the burn. Measured on 2026-11-20 in a lived
  world, they were **6 to 13 % of it**. The rest is the fire's warmth and other uses (§9, "A meal
  tied to its fuel, measured and not built").
- **Short of fuel, as built** (§9, "Dishes skipped when the hearth is short", 2026-11-20). Below
  a day's burning (`LEAN_FUEL_DAYS` = 1.0, a design prior), a household eats what needs no fire
  first, and its boiled dishes cheapest in wood a kcal first. The wood of the dishes it so skips
  is credited (`fuel_credit_kg`, saved), and its hearth burns that much less. Where nothing is
  skipped, the burn is the old one to the bit.
- **With no fuel at all**, food eaten cooked cannot be eaten (`eat_from_by`), and fuel is wanted
  before food when food waits on a fire (`fire_wanted_kg`).
- **Nothing else follows from a cold hearth.** The kernel gives no warmth, health or comfort
  effect to a hearth that has gone out. Fuel matters to people only through cooked meals, making,
  sale and the gathering that refills it.

### 1.2 Short households, measured

- **Before the kiln's fix** (river_valley seed 1, 30 people, 120 days): 13.5 % of household-days
  held under a day's burning, and 9.4 % none at midnight. Every one of those nights followed a
  pot firing that took the hearth's last wood (§9, "Households short of fuel at night: the pottery
  fire took the hearth's wood").
- **The half-rate lean hearth, deferred** (§9, "A hearth short of fuel cooking leaner, deferred",
  2026-11-20). Below a day it burned half the rate (`LEAN_BURN_SHARE` 0.5, no research behind the
  share). The notables' gate failed, with 38 of 40 runs changed and fixture 2's enacted outside
  its tolerance. Being short was ordinary, so a fixed cut moved every household's gathering. This
  is the "blanket fuel cut" the owner's decision rules out.
- **The kiln's fix** (same entry): household-days with no fuel at midnight fell from 61, 81 and
  74 to none on three seeds, and those under a day from 94, 98 and 97 to 30, 11 and 16 (of 732,
  960 and 840).
- **Now, on the dashboard's worlds** (homelab 47597148220, counters never saved; §8 36, twelfth
  (a)):
  - household-days under a day's burning at midnight: 3.4, 4.8, 4.5, 4.0 and 2.9 % by world;
  - with none: 1.0, 1.8, 1.5, 1.3 and 1.3 %;
  - households under a day for 30 days running or more: 2, 7, 6, 5 and 2;
  - the longest such stretch: 167, 104, 104, 262 and 59 days.

  The `LEAN_FUEL_DAYS` NUDGE is due for this tail. Its named remedy is the lean hearth (§9, "NUDGE:
  a day's burning as the edge of a short hearth", revisited 2026-12-09).

### 1.3 What the hearth's keep holds back: the oven

- **The keep.** A household keeps `fuel_target_days` (3.0) of its burn of each fuel its hearth
  can use (`hearth_keep`). The keep is held back from sale, and from any recipe whose output is
  not food (the making path's `hearth_kept`). For a household of five, it is 10.5 kg in summer and
  22.5 kg in winter (*derived from content*).
- **It stops the oven, and nothing else.** Homelab 48351573470 (§8 36, thirtieth (b); §9, "The
  hearth's keep and early threshers, read", 2026-12-10) found:
  - every heated recipe the keep held back, in all five worlds, was **building an oven**, and
    none was a household's trade;
  - not begun 180,502, 86,690, 138,250 and 243,436 times in worlds 1 to 4;
  - cut short 148,513, 59,806, 104,823 and 197,984 times;
  - households held back at least once a year: 33.9, 14.3, 23.7 and 37.5 on average;
  - the longest run held back: 370, 235, 553 and **1,109 days**.

  World 5's only heated recipe weighed was baking bread, which takes the hearth's fuel.
- **Why it can last years** (*a reading of the code*). Two different measures of the same wood
  disagree:
  - The tool-materials walk measures the oven's 30 kg of wood against **all** the household
    holds. That is M11d's seventh part, which narrowed the sixth after four scenario targets
    failed. So a household holding the keep and a little more is not short for its oven, and its
    gathering gains nothing toward it.
  - The making path lets the oven take only wood **beyond** the keep.
  - Gathering is weighed toward the keep (`fuel_target_days`), with only a small "useful work"
    term beyond it.

  So a household can want an oven, hold its clay and never hold enough wood beyond the keep.
- **The oven's wood goes in as it is built.** `build_oven` asks 30 kg of wood "for the curing
  fire" (its content comment). But a recipe's inputs go in with each session's share of the unit
  (`units_in`, `start`). So the oven takes 1.2 kg of wood an hour of building, through its 25
  hours (a 5-hour session takes 6 kg and 60 kg of clay), not at a curing at the end. Each session
  is weighed against the keep afresh.

### 1.4 Gaps in the present reckoning that the design must not hide

- **Dishes dearer than the burn.** At content figures, a person's whole day of one dish takes
  (*derived*):

  | Dish | Wood a person-day | Wood a 1,000 kcal |
  |---|---|---|
  | Groats (3,340 kcal/kg) | 0.88 kg | 0.42 kg |
  | Meat (1,500 kcal/kg) | 1.05 kg | 0.50 kg |
  | Fish (600 kcal/kg) | 2.10 kg | 1.00 kg |
  | Bread from the hearth | | 0.15 kg |
  | Bread from the oven, full firing | | 0.075 kg |

  Against the burn of 0.7 to 1.5 kg a person, a day of mostly fish, mostly meat in the warm
  months, or all porridge in summer needs more wood than the burn holds. Today the burn is a cap:
  such dishes cost nothing beyond it. How often this happens is not counted.
- **Warmth by the month, not the weather.** ADR-0033 §1 says the hearth's need is heat "by the
  weather and the household". As built, it is a calendar-month table times members, with no
  weather and no shelter. 08-16 §1.4 asks for heating by buildings and weather.
- **Catalogue order, not cheapest first.** ADR-0033 §1 says the hearth burns "cheapest by its own
  hours a megajoule first". As built, it burns in catalogue order, coal before firewood. The plan
  recorded this as waiting for a second hearth fuel (§7, M10a "fuel by heat"), and coal is now
  one.

None of these three is changed here. Each is a question in §10, or recorded only.

## 2. What the research says

- **Fuel demand has parts** (08-16 §1.4). Demand is cooking + space heating + processing +
  industry. "Cooking demand should partly scale with household meals; heating should depend on
  buildings and weather, not simply population. Bakeries, breweries, kilns, metalworking, and
  other activities need separate fuel recipes." This is the split the owner asks for.
- **Cooking efficiencies are for cooking** (07-06 §2.3). An open fire puts 5 to 15 % of its heat
  into a cooking task. "Do not apply a cooking-pot efficiency to space heating or a kiln."
- **A dish's wood is measured for a fire lit for it** (08-24 §1, §2). Specific fuel consumption is
  the wood burned to cook one batch. It "does not count wood burned for warmth, light or water
  heating outside the dish", and the daily totals per person include those. Porridge takes about
  0.35 kg of wood a kilogram cooked, pulses about 0.6, beef 0.76. A household meal for five took
  1.56 kg on a three-stone fire, about 0.3 kg a person. The figures are modern, tropical and
  mostly institutional, and a household's smaller pot burns more a kilogram (*uncertain*).
- **The fire kept in** (08-24 §5). "Pottage simmered for hours on a fire kept in for warmth is the
  European pattern. The marginal wood of the dish is then small against the fire's own burn"
  (*inference, uncertain*). This matches the 6 to 13 % measured in §1.1.
- **Short households protect meals** (08-23 §4). They cook fewer sessions and composite meals,
  prefer quick-cooking foods, and cut the fuel-hungry foods (meat, fish, pulses) first. They skip
  or undercook meals at the end. The evidence is modern and regional; for the past it is an
  inference (*uncertain*).
- **Warmth given up before meals: no direct evidence.** The reports do not measure a household
  letting its fire go out between meals to save wood for cooking. That order is a design reading
  of 08-23 §4 and 08-24 §5: meals are what households protect, and the fire kept in is the larger,
  more elastic use. It is plausible, not proven.
- **Daily totals** (03-06 §2.5; 08-16; 08-23 §5). About 1 to 2 kg a person a day in mild climates,
  1.8 kg in a Nepali winter sample, up to 7 to 10 kg in Scandinavian estimates. TCE's 0.7 to 1.5
  kg sits at the mild end.
- **The oven** (08-24 §3). Clay ovens take hours to come to heat and were kept going for many
  uses: baking, slow cooking and drying. Bread in an oven takes 0.5 to 0.9 kg of wood a kilogram of
  flour in bakeries. Nothing gives a figure for building or curing an oven. `build_oven`'s 30 kg is
  a tuning value, as its content says.

## 3. The design

### 3.1 The hearth reckoned in two parts

A household's hearth is reckoned as two uses of one stock of fuel. It is not two stocks.

1. **The fire kept in:** warmth, light, water and drying, with the day's pots simmering on it. Its
   rate is today's daily burn, `fuel_kg_per_person_day` by month times members, unchanged. While
   the fire is kept in, the boiled dishes cost nothing beyond it, as today.
2. **The dishes:** each kilogram of food eaten cooked takes its `cook_wood_kg`. These are 08-24's
   figures for a fire lit for the dish. They are charged on their own **only when the fire is not
   kept in**.

Baking and the other food recipes carry their fuel in their recipes, as today, in either case.

So the burn is not re-expressed as the dishes' sum. The owner's decision rules that out, and
§1.1's measure shows it would cut nine tenths. Where a household holds enough fuel, nothing it
does changes.

### 3.2 The household's cooking reckoning

The **reserve** `R` is the wood of the household's next day of meals:

- its members' daily need (`members × daily_kcal_per_person`);
- eaten from its own stores in the order it eats when short (`eat_from_by` with `lean`: what needs
  no fire first, then boiled dishes cheapest in wood a kcal first);
- each kilogram eaten cooked priced at its `cook_wood_kg`;
- over `LEAN_FUEL_DAYS` (1.0) days.

**What it reads.** `R` reads only what the household knows of itself: its own stores, its own
members' need and the wood its own pots take. It reads nothing of the world beyond the household:
not its patches' stock, not its neighbours' offers, not tomorrow's gathering. It is computed when
needed and never saved.

**Examples** (*derived from content*):

- A household eating provisions and bread has `R` near 0. Nothing it eats needs the hearth.
- A household of five eating 5 to 21 % of its energy as groats (§1.1's measured diet) has `R` of
  0.22 to 0.92 kg. That is 3 to 26 % of a day's burning, by season.

### 3.3 Feasible meals, by the fuel held

Let `B` be a day's burning, `R` the reserve, and `F` the fuel held, by heat. The table gives what
a household can eat and what its hearth does. The last band is the new rule.

| Fuel held | What it eats | What the hearth does |
|---|---|---|
| `F ≥ B` | as it likes (`eat_from`) | the fire kept in, at `B` a day, as today |
| `R < F < B` | what needs no fire first, then the dishes cheapest in wood a kcal (built 2026-11-20) | the fire kept in, less the wood of dishes skipped (`fuel_credit_kg`), as today |
| `0 < F ≤ R`, where `R < B` | the same order | **the fire lit for meals**: no burn between meals; each dish eaten takes its own wood |
| `F = 0` | only what needs no fire | out, as today |

### 3.4 The fire let go before the meal: the lean hearth

**The rule.** Where a household's reserve `R` is less than a day's burning, the fire kept in burns
only the fuel beyond `R`. When the fuel held comes down to `R`:

- the fire is no longer kept in;
- each boiled dish eaten takes its own wood, by `cook_wood_kg`, from the fuel held, at the meal;
- baking takes its recipe's fuel, as now.

When gathering, buying or a gift lifts the fuel held above `R`, the fire is kept in again from the
wood beyond `R`. There is no new threshold or lag: the line is `R` itself, read from the stores.

**Where `R` is a day's burning or more**, the fire is kept in to the last stick, as today. These
are households whose day of dishes would take more wood than the fire kept in (§1.4's
fish-, meat- or porridge-heavy days). For them, keeping the fire in is the cheaper way to cook, so
letting it go saves nothing.

**Why it is not a blanket cut:**

- No share of the burn is taken off in advance, and no household holding more than `R` burns any
  less than today.
- The saving is never more than the fire kept in would have burned on `R`. It depends on what the
  household holds and eats, not on a figure chosen for it.
- In the lit band, fuel lasts `F / R` days of meals against `F / B` of the fire kept in, with
  `R < B` by the band's own condition. So a short household always has as many cooked meals as
  today, or more, and never fewer.

**What it costs the household.** It loses the fire's warmth and other uses for the hours it is not
kept in. Today the kernel gives those no effect on people (§1.1). The design counts the hours, so
they can be seen and judged. It invents no effect for them (§10, question 4).

**What it does not change:**

- Gathering is still weighed by the fuel held over the day's burning and the target
  (`decide.rs`'s fuel terms).
- `fire_wanted_kg`, the sale keep and buying (`fuel_short`) are unchanged.
- No weight, target or rate moves toward households holding more wood.

### 3.5 Counting once

Each kilogram burned is charged to exactly one use:

- **To the fire kept in,** by the continuous burn. The day's dishes are inside it, and the
  credit for skipped dishes is taken off it, as built.
- **To a dish lit for,** at the meal. This happens only in the lit band, where the continuous burn
  is stopped, so the dish's wood is not also in a burn.
- **To a recipe** (baking, and making within the keep's limits), by the recipe, as now.

**No credit in the lit band.** No dish credit accrues there, since no burn is running for it to
reduce. A credit already owed lapses as the settling already lapses it, by the full burn of the time
elapsed.

**One ledger.** Wood leaving the stores for a dish is booked as `Flow::Burned`, and its ash goes to
the household's heap, as the continuous burn's does (ADR-0038 §2).

### 3.6 The hearth's keep, the kiln and the oven

**What stays.**

- The keep held back from sale stays as it is.
- The keep held back from recipes that make no food stays as it is: the kiln's fix and its NUDGE.
  The owner's 2026-12-10 reading found it holds back no trade (§1.3).

**What the split changes about the keep.** Read through the split, the keep is three days of the
fire kept in, with the dishes inside it. The new rule (§3.4) already protects the next day's
dishes inside the household's own burn. It does not need the keep to do so.

**The oven.** The oven is the one recipe the keep holds back, and the reason is the mismatch in
§1.3. Three ways are put to the owner (§10, question 6):

- **(a) Measure, then let a hearth tool draw on the fire kept in** (recommended).
  - *First, count:* households that know oven baking; ovens standing; the days from a household's
    first weighing of `build_oven` to its oven standing; and how often its wood was held back by
    the keep.
  - *Then, if ovens wait for years:* a recipe whose output is a **fixed tool every known use of
    which makes food** is reckoned as hearth work. It may draw the fuel held down to `R ×
    fuel_target_days / LEAN_FUEL_DAYS`: the keep's days of the household's dishes, not of the
    whole burn.
  - *What that means:* the oven's curing wood comes from the fire kept in. That fire may then go
    unkept for a day or two, but the household's meals stay protected.
  - *Why the test is structural:* it reads the catalogue and the household's own knowledge, not
    an id. In the core pack it picks out the oven alone, since `bake_bread_oven` makes bread and
    the kiln's recipes make bricks and tiles.
  - *What the oven gives back* (*derived from content*): at a full firing (12 kg of flour, 3 kg of
    wood) it halves bread's wood against the hearth (0.25 kg a kilogram of flour against 0.5). Its
    30 kg is about ten full firings' saving. Smaller batches save less (the recipe's own comment),
    and batch sizes in lived worlds are not measured.
- **(b) The oven's wood gathered as its own errand**, beyond the keep, narrowed to fixed hearth
  tools. This is the form deferred twice for pots (§9, "A firing's wood as its own errand,
  deferred"). The first form failed the notables' gate. The narrow second passed it, but still
  moved a scene's world through its neighbours' firewood offers.
- **(c) Leave it.** Ovens wait until wood beyond the keep is held, which is plausible only if
  lived worlds show them built in the end.

This brief proposes (a)'s count with the lean hearth, and its rule as a separate later slice.

### 3.7 What is not proposed

- Re-expressing the burn as the sum of the dishes (owner's decision; §1.1).
- A fixed lean share of the burn (the deferred form).
- Any change to `fuel_kg_per_person_day`, `fuel_target_days`, the gathering weights, buying or the
  sale keep.
- Warmth by weather or shelter (ADR-0033 §1's words; 08-16 §1.4). This is question 5.
- Any effect of cold on people. This is question 4.
- Charging fish, meat or porridge beyond the burn while the fire is kept in. This is question 3.
- Burning the cheapest fuel first (§1.4). Recorded only.

### 3.8 Values used

None is new.

| Value | Where | Basis |
|---|---|---|
| `fuel_kg_per_person_day` | content | 03-06 §2.5 and tuning (as built) |
| `cook_wood_kg` (1.4, 0.75, 0.6) | content | 08-24 §2, §7, §8 (fish a design prior) |
| `LEAN_FUEL_DAYS` (1.0) | code constant | design prior, NUDGE of 2026-11-20; reused as `R`'s horizon |
| `fuel_target_days` (3.0) | content | 08-23 §6 (as built); reused only in option (a)'s oven keep |
| `daily_kcal_per_person` | content | 05-02 §2.2 (as built) |

## 4. Saves, schema, content and wire

- **Saves: no change.** The two hearth states (fire kept in, fire lit for meals) are derived from
  each household's saved stores and members, and from the catalogue, at every settling and meal.
  `fuel_credit_kg` exists already (saves 220). `SAVE_SCHEMA_VERSION` stays as it is. Save → load
  → save stays exact, because nothing new is kept.
- **Content: no change.** No new value, no content API bump.
- **Wire: none needed.** Words on the household page could say whether the fire is kept in or lit
  for meals, and the day's cooking wood. They are offered as a choice (§10, question 7). If they
  need a new wire field, it is appended and the wire bumps, as ever.
- **Option (a)'s oven rule**, if taken later, also changes no save, content or wire.

## 5. Cases

- **Household resolution (ADR-0032).** The burn is `Household::stores_and_ash_at_time`, and both
  resolutions eat through the same `Population::eat`. So the rule is the same code in Detailed and
  household-resolved settlements, and a switch keeps it (no state).
- **The reserve inside a settling.** `R` is read from the stores at the settling's start. Food that
  spoils within the interval is not re-read (*an approximation, declared*). Settlings happen at
  every meal, trade and making, so intervals are short.
- **Moves, merges and splits.** `fuel_credit_kg` carries as today (`life.rs`, `moving.rs`). The
  hearth's state needs nothing carried.
- **Sale, gifts and credit.** Unchanged. A household in the lit band holds less than its keep, so
  it offers no fuel.
- **Making.** Unchanged: recipes that make no food are held to the whole keep, which is larger than
  `R`. Food recipes (baking, drying) take the hearth's fuel as now, and may take it into `R`. That
  is the cheaper use, since bread takes 0.15 kg of wood a 1,000 kcal against groats' 0.42.
- **Coal and other fuels.** `R` and the dishes' wood are reckoned in the first fuel's kilograms,
  and taken from the fuels held by heat, as the burn takes them.

## 6. Acceptance scenes

Each is a test that fails with the rule turned off, and passes with it on, unless it says the rule
must change nothing.

1. **Plenty: nothing changes.** A small world lived a year in which no household falls to its
   reserve. Every section's digest is as before the change, apart from `meta`.
2. **Between the reserve and a day: as built.** A household holding half a day's wood and
   provisions eats its provisions, keeps its groats, and burns less by 1.4 kg a kilogram of groats
   it would have boiled. This is the 2026-11-20 scene, unchanged.
3. **The fire lit for meals.** One adult in January (a day's burning 1.5 kg) holds only groats and
   0.5 kg of wood. Its reserve is 0.88 kg, under 1.5. Passes when:
   - no wood burns between meals;
   - each meal of groats takes 1.4 kg of wood a kilogram eaten;
   - it eats more groats before its wood is gone than the same household with the rule off;
   - its wood is never taken for warmth below the reserve.
4. **Dishes dearer than the fire.** The same adult in July (0.7 kg a day), groats only. Its
   reserve is 0.88 kg, at or over a day's burning, so the fire is kept in. Burn and meals match the
   rule off to the bit.
5. **Nothing waits on the fire.** A household with provisions and bread only has a reserve of 0,
   and burns as today to the last stick.
6. **Back above the reserve.** The scene 3 household gathers 5 kg. The fire is kept in again from
   the wood beyond the reserve, and the reserve is not burned for warmth.
7. **Counted once.** Over scenes 3 and 6, the wood leaving the stores equals the burn of the fire
   kept in, plus the dishes charged in the lit band, plus the recipes' fuel, to 1e-9 kg. `Burned`
   flows and the heap's ash agree with it. No credit accrues in the lit band.
8. **Saved in the lit band.** A world saved with a household in the lit band, loaded and lived on,
   matches the world lived straight through in every section's digest. Save → load → save is exact.
9. **Resolutions.** Scene 3 lived household-resolved gives the same wood and meals as Detailed,
   and a switch during the lit band keeps them.
10. **The keep unchanged.** The kiln's scene passes unchanged: six hours of making pots burn only
    the wood beyond the hearth's days. So does the sale keep's scene.
11. **The lived tail.** river_valley seed 1, 30 people, two years. Reported, not graded:
    - household-days in the lit band;
    - household-days with no fuel at midnight;
    - cooked kcal eaten in the lit band;
    - no household holding more than its reserve ever burning less than today.

**Option (a)'s scene, if its rule is taken later.** A household that knows oven baking, holding
clay and wood beyond its dishes' keep but under its whole keep, builds its oven. A pot firing of
the same household is still held back.

## 7. Measurements to read

All are report-only counters, never saved and read by no decision, as the NUDGE counters were
(§8 36, twelfth).

- **The hearth,** by world: household-days at midnight in each band of §3.3; hours in the lit band;
  stretches under a day of 30 days or more, and the longest. These are the `LEAN_FUEL_DAYS`
  NUDGE's tail.
- **Meals:** cooked kcal eaten in the lit band; household-days with cooked food held and uneaten for
  want of fire.
- **Wood:** burned by the fire kept in; charged to dishes in the lit band; credited for skipped
  dishes; taken by recipes.
- **The edge:** household-days whose reserve is a day's burning or more, by month and by the dish
  that makes it (fish, meat, groats). This is question 3's evidence.
- **The oven** (option (a)'s count): households that know oven baking; ovens standing; days from
  first weighing to built; times held back by the keep.
- **Not tuned toward wood:** hours gathering fuel and the firewood drawn from patches, against the
  baseline. Neither should rise.
- **People:** hunger deaths, households giving up, moves.
- **The gates:** smoke; the notables' gate; Gate C on both fixtures; a dashboard pair at identity 3c
  against the baseline of the day; a node3 bench of a 2,000-person settlement for the reserve's
  cost.

## 8. Cost

Small to medium: one slice, then the measurements.

1. **civ-agents:**
   - the burn's floor at `R` in `stores_and_ash_at_time`, which needs a floor passed in beside the
     burn's rate;
   - the reserve's reckoning (a lean `eat_from_by` on a copy of the stores, as the lean branch of
     `eat` already makes, priced by `cook_wood_kg`), made only when the burn would take the stores
     under a day's burning;
   - the lit band's charge in `eat`;
   - the counters.
2. **civ-host:** the counters on the dashboard (report only).
3. **ADR-0033 amended;** plan §7 and §9 records; the `LEAN_FUEL_DAYS` NUDGE revisited.

## 9. Risks

- **The world moves where households run low.** That is 2.9 to 4.8 % of household-days at the
  last count. The dishes-skipped build changed all 40 of the notables' gate's runs while passing.
  This change must be taken alone, with its own dashboard pair, per the owner's rule on
  attributable changes.
- **Warmth costs nothing in the model.** Letting the fire go is free to a household, beyond the
  hours counted. The rule orders uses; it does not price warmth. Anyone reading the counters must
  not take the lit band's hours as a harm the kernel models.
- **The dearer dishes stay undercharged while the fire is kept in** (§1.4). The design leaves the
  present cap alone, so fishers' cooking wood stays inside the burn. The counter in §7 says how
  often this happens.
- **No pre-industrial evidence** for letting the fire go before the meal (§2). It is an inference
  from modern studies and the European pattern, marked so.
- **Option (a) changes who builds ovens and when.** Ovens change baking's hours and wood. Its
  rule, if taken, is measured alone after the lean hearth. Its lit-band days could look like
  "cold hearths come back by another route", the kiln NUDGE's revisit condition. They should be
  read as that rule's intended effect, not a fault.
- **Cost.** The reserve's reckoning is a lean meal over a copy of the stores. It is made only for
  households whose burn would take them under a day's burning, which the lean meal already
  reckons at every meal. It is benched before it is taken.

## 10. Questions for the owner

1. **The lean hearth's form.** Approve the fire kept in giving way to the next day's dishes: below
   the reserve, the fire is lit for meals and each dish takes its own wood. This replaces the
   deferred half-rate form. **Recommended:** yes, as §3.4 and the ADR-0033 amendment write it.
2. **The reserve's horizon.** Is it one day of the household's dishes (`LEAN_FUEL_DAYS`, reused),
   or the keep's three days (`fuel_target_days`)? The second lets the fire go sooner and saves more
   wood for meals, but more households would spend more days unwarmed. **Recommended:** one day.
3. **Dishes dearer than the fire.** Where a household's day of dishes takes more wood than a day's
   burning (fish-, meat- or porridge-heavy days), there are two choices:
   - keep the fire in and the dishes inside the burn, as today;
   - burn the larger of the two, which charges such households more where they are not short.

   **Recommended:** as today, with the edge counted first (§7).
4. **A cold hearth's consequence.** Should a hearth not kept in have any effect on people? This
   design adds none and counts the hours. An effect, such as exposure or sickness, needs its own
   research note and ADR. **Recommended:** none now; decide after the counters read.
5. **Warmth by the weather.** ADR-0033 §1 says the hearth's heat follows the weather and the
   household, and 08-16 §1.4 says heating follows buildings and weather. The burn is a month
   table. Should the fire kept in follow the day's weather and the household's shelter as a later
   design? That would change every world. **Recommended:** a later design, not this slice.
6. **The oven against the keep.** Choose (a), (b) or (c) of §3.6. **Recommended:** (a), counting
   ovens with the lean hearth's measurements, and the hearth-tool rule as its own slice only if
   ovens wait for years.
7. **The observer.** Should this slice give words on the household page ("its fire kept in", "its
   fire lit only for meals", the day's cooking wood), or leave them for later? **Recommended:** in
   this slice, without a wire change if existing text fields serve.
8. **Order.** **Recommended:** build after the household-day candidate (item 4 of 2026-12-10) and
   the held fixes are taken, and measure alone with its own dashboard pair.

## 11. As built (2026-12-16): the candidate

Built on `claude/cooking-fuel` from verification's `19103edd`, under the owner's decisions on the
designs of 2026-12-16, item 1. It is measured alone with its own dashboard pair (§9, "Risks"),
apart from the fixed-wage candidate.

**What was built** (§8's slice, without the oven):

- `civ-agents` `person.rs`: a hearth is passed to the burn as `HearthBurn` (its daily rate and
  its reserve). Where the burn would leave less than a day's burning and the reserve is less than
  that, the fire kept in burns only the fuel beyond the reserve (`stores_and_ash_at_time`). A bare
  daily rate reckons no reserve, so every other caller is as before. The burn's take from the
  fuels is one function, `burn_fuel`, shared with the meal.
- `population.rs`: `HomeHearth` (a household's hearth by the profile) and `reserve_wood_kg` (§3.2:
  a lean meal of `LEAN_FUEL_DAYS × members × daily_kcal_per_person` on a copy of the stores, each
  kilogram eaten cooked at its `cook_wood_kg`, nothing kept back). Every household settling and
  reading of stores goes through `HomeHearth`.
- `Population::eat`: in the lit band (fuel held above 0, at or under the reserve, the reserve
  under a day's burning), the meal is the lean meal with each dish held to the wood left
  (`eat_lit_from`), and the dishes' wood is burned at the meal (`Flow::Burned`, ash to the heap).
  No credit accrues there. Between the reserve and a day, the 2026-11-20 lean meal is unchanged.
- Report-only counters, never saved and read by no decision: `Population::hearths_lit` (meals by
  a fire lit for them, their dishes' wood, kcal eaten), and a grey dashboard row, "Hearths lit for
  meals".
- No save, schema, content or wire change. `SAVE_SCHEMA_VERSION` stays 221; no new value.

**Questions of §10 decided** (Decided by Claude under standing owner authority (2026-12-16), each
the most conservative reading of "protect cooking wood, count fuel once"):

1. *The form*: as §3.4, approved by item 1 itself.
2. *The reserve's horizon*: one day (`LEAN_FUEL_DAYS`, reused). It lets the fire go latest, so the
   fewest households go unwarmed, and needs no new value.
3. *Dishes dearer than the fire*: as today, inside the burn. Charging the larger of the two would
   charge households that are not short, which item 1 did not ask for.
4. *A cold hearth's consequence*: none. Nothing is invented without research and an ADR.
5. *Warmth by the weather*: a later design. It would move every world.
6. *The oven*: neither the rule (a) nor its count is built in this slice. The keep is unchanged
   (§3.6, "What stays"). The count is the first part of a later oven slice.
7. *The observer's words*: not in this slice. The dashboard row is report-only; no wire change.
8. *Order*: measured alone, with its own dashboard pair.

**Details decided in the build** (same authority):

- *When the reserve is read.* §5 reads it at the settling's start. As built, it is read from the
  stores at the settling's end, spoiled and not yet burned, so the meal at that instant reads the
  same reserve the burn stopped at. Spoilage within the interval is taken into the reserve rather
  than left out. The day's burning it is weighed against is that of the settling's first day.
- *A meal with less wood than its dishes take.* No more of a dish is eaten than the wood held
  cooks. The wood of a dish is taken whole or the dish is not eaten (§3.4: "each dish eaten takes
  its own wood").
- *Seed* (goods kept back) is not in the reserve: the household's next day of meals is reckoned
  as it eats when not in hunger.
- *The reserve is reckoned only when needed*: when the full burn would leave less than a day's
  burning. Where it would not, nothing is read and the burn is the old one to the bit.

**No new coefficient.** The rule reuses `LEAN_FUEL_DAYS` (1.0, the NUDGE of 2026-11-20),
`daily_kcal_per_person` (2,100 kcal, 05-02 §2.2), `cook_wood_kg` (08-24 §2) and
`fuel_kg_per_person_day` (03-06 §2.5). The "eight hours" and "a third of a day" in scene 3 are
derived from these.

**Scenes** (`kernel/crates/civ-sim/tests/cooking.rs`; the world starts in March, a day's burning
1.3 kg a person, so scene 4 uses fish, 2.1 kg of wood a person-day, in place of July's groats):

| Brief §6 | Scene | Rule off |
|---|---|---|
| 3, 7 | `a_hearth_down_to_the_wood_of_its_meals_is_lit_only_for_them` | fails |
| 6, 7 | `above_the_wood_of_its_meals_the_fire_is_kept_in_from_the_wood_beyond_it` | fails |
| 2's edge | `between_its_reserve_and_a_day_the_fire_is_kept_in_down_to_the_reserve` | fails |
| 4 | `where_a_day_of_dishes_takes_more_than_the_fire_it_is_kept_in_to_the_last_stick` | passes (must change nothing) |
| 5 | `with_nothing_waiting_on_a_fire_the_hearth_burns_to_the_last_stick` | passes (must change nothing) |
| 8 | `a_hearth_lit_for_meals_saves_and_loads_as_it_was` | fails |
| 9, 7 | `lived_in_detail_or_by_household_wood_leaves_a_lit_hearth_only_with_its_dishes` | fails |

Scene 2 is the 2026-11-20 scene in `people.rs`, run unchanged. Scene 10 is the kiln's scene and
the hearth's-keep scenes in `people.rs`, run unchanged. Scene 8 checks the stores, the hearth's next days, the next meal and save
→ load → save; it does not compare a world lived on after a load, which the open save-continuity
gap (plan §9, the release candidate of 2026-12-16) would confound. Scene 9 lives the first day in
detail and switches to household resolution for the second. Scenes 1 and 11 are left to the
dashboard pair and the bench digests.

**Still to do:** the oven's count and §7's other measurements (bands at midnight, hours in the lit
band, the edge by dish), each report-only; the observer's words, if the owner wants them.


## 12. As built (2026-12-17): the oven's count and the household page's words

Built on `claude/oven-count` from `2ab8098c`, under the owner's decisions on the designs of
2026-12-16, item 1. It is report-only: §3.6 (a)'s **count**, not its rule. The rule that would let
a hearth tool draw on the fire kept in is not built, and the keep is unchanged.

**The count** (`Population::ovens`, an `OvenCount`; counters never saved and read by no decision):

- *Which tool.* A **hearth tool** is read from the catalogue, not an id (`make::hearth_tool`): a
  tool that stays where it is made, which some recipe works with, every such recipe making food.
  In the core pack it is the oven alone (the kiln's recipes make bricks and tiles; the water
  wheel also grinds cement). The rule of §3.6 (a), if taken, can use the same test.
- *Households that know oven baking* and *ovens standing* are read when asked
  (`Population::ovens_now`): living households where someone knows the technique of a recipe
  making a hearth tool, and those holding a whole one (`make::in_use`).
- *The wait.* A household's wait opens on the day one of its members first weighs building a
  hearth tool toward the household's need while it holds none whole (the `MakeWorth::Tool` arm of
  the making choice). It ends at the first midnight at which one stands, counted as the days from
  the day of that first weighing to the day it stood; or when the household is gone. Waits still
  open are reported as open, with the days they have run.
- *Held back by the keep.* At each such weighing, the units the session could build with the
  hearth's keep set aside are set against the units with all the household holds, each to the
  most the session would build. Where the keep lowers them, the weighing is counted as **not
  begun** (none could be begun) or **cut short** (fewer), by household. Clay or anything else
  short is not counted as the keep's.
- *Saves.* Nothing is saved. A loaded world counts afresh: a wait open at the save starts again at
  its household's next weighing, so a wait that spans a load is undercounted. The bench, smoke,
  dashboard and `civ-host run` live without a load, so none is affected. `SAVE_SCHEMA_VERSION`
  is unchanged.

**Where it shows:** a line each year of `civ-host run` ("ovens and the keep (run so far)"), a line
of `bench_village --digest`, and a grey dashboard row, **Ovens and the keep**, reported and never
graded (`OvensSeen`).

**The words** (§10, item 7): `frames::people::hearth_words` gives the household's hearth by the
bands `Population::eat` reads (`population::hearth_now`): "Their household's fire is kept in,
burning 1.3 kg of wood a day; its next day of meals takes 0.9 kg of wood" (or "... needs no
fire"), "Their household's fire is lit only for meals: its 0.5 kg of wood is no more than its next
day of meals takes, 0.9 kg", or "Their household's fire is out: it holds no wood to cook on". The
day's cooking wood is the reserve of §3.2, the wood of the next day of meals. It goes first in the
person's existing `light` text field (§3.1: the fire kept in is warmth and light), before any lamp
or main's words, and the inspector's section is titled "Fire and light". **No wire change** (the wire
stays TCE 1.122; only the schema's comment on `light` is updated, which generates no code).

**Scenes** (`kernel/crates/civ-sim/tests/cooking.rs`):

- `an_oven_waited_for_is_counted_from_its_first_weighing_to_its_standing`: the oven is the core
  pack's only hearth tool; a household given an oven's clay and only the keep's wood weighs building
  it on the first day and the keep holds its wood back (not begun); its oven standing two days on,
  the wait closes at the next midnight with those days; a loaded world's count is empty and its
  ovens stand as saved. Lived on with wood and clay kept up, the household's sessions came days
  apart and its oven, weighed some thirty times a day at about 0.7 points, was outweighed at every
  weighing, so the scene sets it whole rather than wait on that; building one is
  `deposits::a_household_builds_an_oven_of_clay_it_digs_and_bakes_in_it`.
- `the_household_page_says_whether_its_fire_is_kept_in_or_lit_only_for_meals`: the words in
  each band, from scene 3's adult (groats only, March).

**What it shows** (`civ-host run --seed 1 --years 10`): 12 households know how to build an oven
and 12 ovens stand at the end; every wait ended with an oven standing, median 85 days, longest
160, none open; the keep held back an oven's wood at 20,944 weighings (15,145 not begun, 5,799 cut
short) by all 12 households, at most 3,350 at one. In `bench_village`'s village500 (90 days), 78
of 107 households had an oven standing, their waits 42 to 87 days, 29 open, and the keep held back
144,899 weighings by all 107. So in these worlds ovens do not wait for years, though the keep is
what holds most of them back while they wait. §3.6 (a)'s rule is for "if ovens wait for years";
the dashboard's fifty-year worlds are where that is read.

**Defaults unchanged:** `bench_village --digest` on village500, three400 and ten60 against
`2ab8098c`: every section equal but `meta` (65, 65 and 113 sections).
