# Brief: the destination-crowding calculation, corrected for approval

Status: **built (2026-12-18) on `claude/crowding-calc` and integrated on `claude/batch-1218c` (2026-12-18) as save schema 230 and content API 246**, under the owner's decision of 2026-12-17; §10 records what was built, and plan §9 "The crowding calculation taken (2026-12-18)" the integration. Returned for approval 2026-12-10.
This is the calculation the owner asked for in decision 3 of 2026-12-10 (plan §9, "The owner's
decisions on the review of 2026-12-10"). That decision approved principles (f), (a) and (d) of
[`destination-crowding.md`](destination-crowding.md) together:

- households spare food only beyond their own forecast needs and margin;
- migrants account for competition for finite food at a destination;
- moving households weigh the possessions they cannot carry.

The decision asked for the crowding calculation to be revised first. Destination quantities and
other migrants' plans must come from what a household has observed or been told, never from
hidden world truth. Food and abandoned possessions must each be counted once. The rules are
constraints, not outcomes. This brief gives that calculation and the scenes that would accept it.

**Why a separate file.** `destination-crowding.md` records what was seen, why, and the options
the owner chose from. Its option (a) read the residence histories of a household's neighbours,
which the decision now rules out as hidden truth. This brief replaces (a)'s formula and adds
belief records, a save change and acceptance scenes, so it is long enough to stand alone. The
first brief keeps its record and points here.

Code read (on `b12d1beb`): `civ-agents` `giving_up.rs` (`food_belief`, `access`, `coverage`),
`population/giving_up.rs` (`weigh_plans`, `screen`, `holding`, `horizon_days`,
`leave_what_cannot_be_carried`), `population/life.rs` (`departures`, `village_food`),
`population.rs` (`spare_food_kcal`, `best_giver`, `give_food`), `population/credit.rs`,
`places.rs` (`KnownPlace`, `went`, `saw_on_leaving`, `hear_food`), `population/places.rs`
(`share_places`, `visited`), `population/moving.rs` (`relocate_seeing`, `fed_share`,
`draws_toward`), `word.rs` and `population/word.rs` (claims, hearings, pruning, telling),
`value.rs` and `population/market.rs` (`own_costs_of`, the market's food keep).

Research read: 05-06 §1.2, §1.4, §1.5, §4, §5.1, §5.3 to §5.5; 09-16 §1.1, §1.5, §1.6, §2.2,
§5.1 to §5.4; 08-11 §1.8 and its calibration cautions; 08-01 §2.3's seasonal reserve; 07-08 §1.8.

## 1. What the code does today, and what must change

| Today | Problem against decision 3 |
|---|---|
| A destination is weighed by `coverage(own, fed, access)`, with `fed` the believed share of its people not going hungry (`food_belief`). | Being fed is not having food to spare. No plan counts how much there is to share or how many are going. |
| The brief's option (a) counted neighbours who had left for a place from their saved residence histories. | That reads world truth the decider never heard. It is ruled out. |
| `spare_food_kcal` counts as spare anything above 2 × `food_target_days` (10 days), however far off the harvest is. | Hosts give away the food they need (world 1, brief §7). |
| A household's impression of a place is one slot. Word of food reaches a household only when it first learns of the place (`share_places` skips places the listener knows), and word never replaces a sighting. | Arrivals cannot tell what they left. A stale sighting outlives fresh news. |
| The physical screen counts every good of purpose food as food carried, seed grain included (`holding`). Staying counts only `stock_kcal`, which leaves seed out. | Seed counts as food on one side of the comparison only. |
| Goods left behind are booked as abandoned but not weighed. | (d) is not built. |

## 2. The calculation

Notation for a household `h` deciding at midnight on day `t` about a settlement `d` it knows:
`n` its members, `k` = `daily_kcal_per_person`, `H` its horizon at a new place
(`horizon_days`: days to the first harvest it could bring in there, at most a year),
`need_H = n · k · H`.

### 2.1 What a household spares (principle (f))

```
keep_x(t)  = k · n_x · max(2 · food_target_days, wait_x(t) + harvest_margin_days)
spare_x(t) = max(0, stock_kcal(x) − keep_x(t))
```

- `wait_x(t)` is `farm::days_to_harvest` over `x`'s own fields. A household with nothing sown
  waits for the next sowing's harvest. This is the reckoning `food_outlook_days` and the market's
  food keep already use. 08-01 §2.3 gives the seasonal reserve as "until the next reliable food
  opportunity, plus 0–90 days", and 08-11's calibration cautions say reserve targets "must account
  for the next harvest". `harvest_margin_days` (30) is the existing content value. There are no new
  numbers here.
- `spare_food_kcal` keeps its name and callers, and every reader takes the new rule. Those readers
  are gifts (`best_giver`, `give_food`), credit (lenders and guarantors), the hungry outlook's
  "others' spare" and the staying reckoning in `departures` (`village_food`, and a household's
  own spare subtracted from it). Relief from a common store and a faction's aid keep their own
  laws. The market's keep already looks to the harvest and is unchanged.

### 2.2 What going covers (principle (a), corrected)

```
coverage_d = own + (1 − own) · access_d · A_d          (form unchanged; A_d replaces fed)
own        = (F_carried − walk_kcal) / need_H           (unchanged, but F only: §4)
A_d        = F̂_d · R_d                                  (pessimistic: F̂_d^q · R_d)
R_d        = min(1, Ŝ_d / ((1 + Ĝ_d + Û) · gap))         (room)
gap        = max(0, 1 − own) · need_H
```

`A_d` is the share of a newcomer's shortfall the household believes the place would meet. Two
beliefs make it up, each from different evidence:

- **`F̂_d`, whether the hosts are fed.** This is today's Beta belief of the share fed, its mean and
  its `viable_quantile` reading. Two things change: it pools a seen and a told impression (§3), and
  an impression from before the last harvest no longer counts. Hosts who go hungry spare nothing
  under (f), so this factor stays.
- **`R_d`, how much of the claims on their spare it could meet.** `Ŝ_d` is the food the hosts are
  believed able to spare beyond their own wait (§2.3). It is divided among the claimants the
  decider believes in: itself, `Ĝ_d` households it knows to be going there, and `Û` households it
  expects to go without having heard (§2.4). Each claimant is assumed to be short by the same
  `gap` as the decider. That symmetry is a design prior; the research gives no rule (brief §3).
  Staying is reckoned the same way: in `departures`, the spare at home is divided among the
  households short there.

Pessimism stays where it is today, in `F̂`'s quantile. `R_d` is read the same way in both readings.
Where the prior spare covers the household's gap and no one is believed to be going (`R_d` = 1), a
plan weighs exactly as today. Otherwise only evidence of quantity or crowding, or `Û`, moves it
(§2.3).

Plan value and screens:

```
value_d  = coverage_d − stay + worth_d − w_left · L_d   (L_d: §2.5; worth_d unchanged)
viable_d = coverage_d^q ≥ viable_coverage                (unchanged)
```

The survival screen, the rule that exits wait on internal plans, the draw and its temperature are
unchanged. An exit keeps its belief `outside_fed` (off the map is an account, not a place with a
spare: ADR-0018 §3 as amended). `R` does not apply to an exit; `L` does.

### 2.3 What is believed available: `Ŝ_d`

```
Ŝ_d = k · (w0 · s0 · Ĥ_d + w_s · S_s + w_t · S_t) / (w0 + w_s + w_t)
w_s = 0.5^(age_s / fed_half_life_days)              · [same crop year]
w_t = told_share · 0.5^(age_t / fed_half_life_days) · [same crop year]
```

- `S_s` and `S_t` are the spare, in person-days, held in the household's seen slot and told slot
  for `d` (§3). A slot with no spare figure has weight 0 here.
- `w0` = `prior_weight` (2). `s0` is a prior spare per home in person-days. `Ĥ_d` is the number of
  homes in the newest slot that has one; failing that, the households of the decider's own
  settlement ("a place like ours"). The weights and their halving are `food_belief`'s, so one
  impression ages its fed share and its spare together.
- **`[same crop year]`.** An impression counts only if no harvest has begun between its day and
  `t`. The crop calendar is common knowledge: a new crop year starts each year on day
  `sow_from_day + grow_days`. Spare and fed share from before a harvest say little about after it.
  This adds no number.
- **Prior `s0`.** With the content's values, a lone household of four with no impression of spare
  reads `R` close to 1 in a village of 20 to 30 homes: 500 to 750 person-days against a gap of 400
  to 600. Without news, the plan then weighs about as today's `fed · access`. A hamlet's prior
  room is smaller, as its fewer homes have less to spare. The figure follows
  the precautionary-carryover brief's reading that stores run "a little above one year's need", so
  (f)'s spare is about a week a head. It is a design prior: NUDGE.

### 2.4 Who competes: `Ĝ_d` and `Û`

```
Ĝ_d = |{Going claims to d heard by any member of h, held still, decided on or after
         τ_d − 1, not h's own}| + |{kin and ties' households that chose d tonight}|
Û   = φ · max(0, short_home − [h short] − Ĝ_out) / K_h
```

- **Known competitors, `Ĝ_d`.** A Going claim is word that a household has decided to move to `d`
  (§3). It is counted when it was decided on or after the day before `τ_d`, the day of the newest
  slot `Ŝ_d` drew on. A move is walked the day after it is decided, so an earlier party is already
  in that impression; it is counted there and not again. With no slot, every held claim counts.
  Kin and ties who chose a move tonight are the ones `draws_toward(pending)` already counts for
  support, so the same knowledge is used in both places.
- **Unknown competitors, `Û`.** The household knows how many households of its own settlement are
  short, as staying already does (`village_food`'s `short`: what anyone living there sees). It
  expects a share `φ` of those it has not heard about to go too, spread evenly over the `K_h`
  settlements it weighs tonight. `Ĝ_out` counts the Going claims it heard from its own settlement's
  households, which are already counted at their destinations.
  - The research supports the term but gives no number for it. 05-06 §5.3 says to "update origin
    and destination opportunities after migration. Without these feedbacks, the first slightly
    favorable city can absorb the entire world." 05-06 §1.4 says famine migration follows expected
    access, not current hunger. 09-16 §5.1 separates evidence (neighbours short) from inference
    (some will leave).
  - `φ` is a design prior. 05-06 §5.4's acute-displacement settings (10, 50 and 90 % attempting
    departure) are themselves design choices, so `φ` = 0.5 is their middle: NUDGE, swept 0 to 0.9.
  - The term reads nothing about other settlements, and it does not depend on which destination is
    best. Whether to include it is open question 1.

### 2.5 What a move leaves: `L_d` (principle (d))

```
L_d = Σ_{g ∉ F} left_d(g) · h_g · r / need_H
r   = max over food goods f of kcal_per_kg(f) / h_f      (its own food per hour of work)
```

- `left_d(g)` is the kilograms of good `g` that plan `d`'s load leaves (§4). `h_g` is `own_costs_of`
  (`value.rs`): the hours of the household's own work to get one more kilogram. `r` converts those
  hours to food at the household's cheapest own food per hour. `L` is then in shares of the
  horizon's need, the unit every plan score uses. This is the brief's (d) exactly.
- A good the household cannot get by its own work (`h_g` none) weighs 0, as the load order already
  treats it (open question 3).
- `w_left` is 1 (the conversion taken at face value): a design prior, NUDGE. `L` lowers a plan's
  value, never its coverage, so it cannot keep a household home once the survival screen has
  dropped staying (§6).
- Seed grain and every other good that is not in `F` are in `L` when left. Food in `F` never is.

### 2.6 Terms and their sources

| Term | Value | Source |
|---|---|---|
| `harvest_margin_days` | 30 (existing) | 08-01 §2.3: next reliable food plus 0–90 days; 08-11 cautions |
| `prior_fed`, `prior_weight`, `fed_half_life_days`, `told_share`, `viable_quantile`, `viable_coverage`, `survival_margin`, `plan_temperature`, `stranger_access`, `w_*` | existing | existing NUDGEs (giving-up slice 1) |
| crop-year boundary | content crop calendar | design (no number) |
| `s0`, prior spare a home | 25 person-days | design prior (precautionary-carryover brief §1), NUDGE |
| `Ĥ` fallback | the decider's own settlement's households | design prior (no number) |
| claimants' gap equal to the decider's | — | design prior; the research gives no rule (brief §3) |
| `φ`, unknown share | 0.5 | design prior within 05-06 §5.4's design settings, NUDGE |
| `share_going` | 0.4 | 09-16 §2.2: urgent, personally relevant 0.4–0.9 (its low end, as `share_sickness`) |
| `going_days` | 60 | 09-16 §2.2: personally important claims kept 30–180 days (as `news_days`) |
| an account of one's own or former settlement told | `share_urgent` (0.6, existing) | 09-16 §2.2: urgent 0.4–0.9 |
| other places' newer impressions told | `places.share_told` (0.15, existing) | 09-16 §2.2: routine 0.05–0.25 |
| `w_left` | 1.0 | brief (d)'s conversion, design prior, NUDGE |
| `h_g`, `r` | the household's own hours | `value.rs` (08-04 §1.2, 08-15 §2.1) |

New content values (`s0`, `φ`, `w_left` in `[giving_up]`; `share_going`, `going_days` in `[word]`)
go through `civ-content` with a content API bump and are logged as NUDGE in §9 when built.

## 3. Belief records: what exists, what is new, how each forms and ages

### 3.1 Records that exist today

| Record | Holds | Formed | Ages |
|---|---|---|---|
| `KnownPlace` (places section) | how and when known; `food` (share fed), `food_day`, `food_how`, `visited` | a visit (share of those met not drawing on their reserve), leaving (`saw_on_leaving`: 0 on giving up, else as residents see), word on first learning a place | weight `0.5^(age/90)`, told × 0.5, pooled with the prior 0.5 of weight 2; a sighting replaces anything, word fills only an empty or older told slot |
| Word claims and hearings (word section) | claims (raid, sickness, …), who heard each, first and last day, teller, origin | made at first hand, told at home at midnight and at the hearth by keyed chance | pruned by kind (`news_days`, `sickness_days`, …) |
| Kin and ties | close kin, familiarity and warmth | records and company | the ties' own decay |
| `Contacts` (settlement pairs by year) | visits, minutes, marriages, people moved | counted as it happens | kept forever |

`Contacts` and the residence histories are world records, not anyone's belief. No decision reads
them here, and this is the change from the brief's (a).

### 3.2 `KnownPlace`: two slots, spare and homes, word for places already known

Each known place holds a **seen slot** (what a member saw: `food`, `food_day`, and new `spare`
in person-days and `homes`) and a new **told slot** (`told_food`, `told_day`, `told_spare`,
`told_homes`). Ordinary moving and raids keep reading the seen slot only (`seen_food`), so they do
not change.

How each slot is formed (who tells whom, when):

- **A visit** (`visited`, unchanged trigger). The visitor's household writes its seen slot: the
  fed share of those met (as today), `homes` = the households living there (homes are seen from
  the hearth), and `spare` = the mean (f)-spare of the met households, in person-days, times
  `homes`. Spare is only what those met could spare by their own rule. With no one met, all
  three are unknown, as `food` is today.
- **Leaving** (`saw_on_leaving`). On giving up: fed 0, spare 0 ("none of its food was theirs to
  eat", as today), with `homes` as they leave. On a residence review: the fed share and the
  settlement's (f)-spare as anyone living there sees (`fed_share`'s precedent).
- **Word at the hearth** (`share_places`), with three changes:
  1. A teller tells a place the listener already knows when the teller's newest impression of it,
     seen or told, is newer than every impression the listener holds of it. The chance is
     `places.share_told`. The listener's household takes it into its told slot with its original
     date and the teller's household's figures. Telling never makes news fresher. This is the
     price-report rule (`share_reports`).
  2. **Arrivals' accounts.** A teller whose household lived at a place and left it within
     `news_days` tells of that place with the chance `share_urgent`. Its slot is the `Lived` seen
     slot written on leaving. A newcomer from a famished village tells its hosts that it left it
     hungry, which is the fix named in §8 36's first item.
  3. **A resident's account.** Someone from another settlement already always says where they are
     from. Now, with the chance `share_urgent`, they also say how it is there. The listener's told
     slot takes the fed share and the (f)-spare and homes of the teller's own settlement, as
     anyone living there sees, dated today.
- **Which slot wins.** A sighting always replaces the seen slot. A told impression replaces the
  told slot only if it is newer. A told impression dated on or before the seen slot's day is
  dropped, since it adds nothing a member did not see later. Each observation then enters the
  belief once (09-16 §1.6: repetition is not independent evidence).

How it ages: both slots by `food_belief`'s halving, the told one at `told_share`, and both to
weight 0 once a crop year has turned (§2.3). Nothing is deleted on ageing; a newer impression
replaces an older one in its slot. A household that moves brings its records (`Places::bring`), as
today.

### 3.3 Going claims: who is heading where

`ClaimKind::Going` is a new claim kind (code 17, appended).

- **Made** when a household decides a move to a settlement: a giving-up plan in `carry_out`, or
  a residence review's move. Its `settlement` is the destination, `subject` the household's elder
  and `day` the day decided. Every member holds it at first hand, as a household's sickness is
  held. Founding coalitions make none.
- **Told** at the hearth (`share_word`) with the chance `share_going` while it is news. Among
  members at midnight it spreads as other held news does, though all members hold it already.
  Movers carry their hearings with them, so after arrival they tell it at the hosts' hearth too.
- **Aged.** It is pruned `going_days` after it was decided (`Word::prune`, beside raids). Once a
  newer impression of the destination exists, the claim is no longer counted (§2.4), because that
  impression already holds the newcomers.
- A move that turns back leaves its claim standing until it is pruned. A belief can be wrong.

Who learns what, in short: one's own household's plan at once; neighbours' plans by company at
the hearth; a destination's state by visits, by its residents' accounts and by arrivals'
accounts; places far off only by word, at its pace. 05-06 §4 asks for exactly this: "rather than
producing an immediate settlement-wide information update".

## 4. Counting once

### 4.1 Food

There is one definition of food in hand, `F`: goods of purpose food not kept back. It is the set
`stock_kcal` counts. Staying and going both use it (open question 2 covers seed).

The screen and the arrival use one load, so the decision's prediction and the actual leaving
agree:

1. the carried and the walk's water, then a driven motor cart's fuel (as today);
2. `F`, densest first, up to `walk_kcal + need_H`;
3. everything else, extra food and seed included, by worth a kilogram, dearest first, until the
   room is full.

Today the screen loads food without the cap and with seed. It changes to this order, which is
`leave_what_cannot_be_carried`'s.

At the decision, each kilogram the household holds falls in exactly one bin:

| Bin | Counted in |
|---|---|
| `F` loaded in step 2 | `own`, going's coverage |
| `F` left, or `F` beyond the horizon's need | nowhere. Its loss shows once, as the gap between staying's coverage (all of `F`) and going's (`F` carried). Coverage is capped at the horizon, so food beyond it counts in neither plan. |
| other goods and seed loaded in step 3 | nowhere (kept) |
| other goods and seed left | `L_d`, once |

- **Other food is never mixed with the household's own.** `Ŝ_d` is the hosts' food beyond their own
  keep, and staying's `spare` excludes the household's own, as today. Neither contains the
  household's food.
- The walk's food is charged once, in `own`, as today.
- Food deposited with keepers, or redeemable by notes, is in neither staying's nor going's
  coverage today (`departures` reads own stores). That stays so. `stake` is the fields' expected
  harvest, not stores, so it does not overlap `F` or `L`.

### 4.2 Possessions

`L_d` is computed once, at the decision, for each plan; staying's is 0. Nothing remembers it
afterwards. At arrival the actual leaving is booked as `Flow::Abandoned`, which is accounting, not
a second weighing. Fields left are weighed by `stake`, as today. Vehicles and the home are not in
`L` (open question 3).

## 5. Save state and schema impact

- **Places section (`KnownPlaceSave`).** Appended fields:
  - `spare: float = -1` and `homes: uint = 0` for the seen slot;
  - `told_food: float = -1`, `told_day: long = -1`, `told_spare: float = -1` and
    `told_homes: uint = 0` for the told slot.

  `food`, `food_day` and `food_how` become the seen slot. **`SAVE_SCHEMA_VERSION` 221 → 222** with
  an explicit migration (ADR-0002): in a 221 save, an impression with `food_how` = told moves to
  the told slot and the seen slot is left empty. Spare and homes are unknown. A test loads a 221
  save so, as `a_schema_220_save_dates_its_impressions_…` does for 220.
- **Word section.** `ClaimKind::Going` = 17 is appended and saved by its code. By precedent
  (`GuarantorFailed`, `f81309c8`) an appended kind needs no version of its own, so it lands within
  222. Its hearings are ordinary `Heard` records.
- **No other state.** (f), `R`, `Û` and `L` are derived at the decision from saved state, so a
  world loaded on any night weighs alike (ADR-0011 §4). Nothing derived is saved.
- **Content:** five new values, a content API bump, and documentation in `content/README.md`.
- **Wire:** none. The observer's words for the new claim kind go in `civ-sim` `frames/word.rs`;
  that is text, not schema.
- **ADR:** one amendment to ADR-0018 (§4 for the records, §5 for the calculation) once approved,
  under the brief's §5.3.

## 6. What the rules can and cannot produce

**They can:**

- keep hosts from giving away the food they need before their harvest;
- make a household believe a place it has heard is crowded, or seen to have little to spare, will
  meet less of its need;
- make a household weigh the goods a move would leave;
- turn a household away from a place its arrivals say they left hungry;
- let all of this travel at the pace of visits and talk, and age with the season.

**They cannot:**

- **Guarantee a settlement's survival.** Hosts still lose crops to floods, raids and bad years.
  Newcomers still ask for, are given or are lent (f)-spare, and may still starve. Nothing refers to
  a settlement's size or survival.
- **Prevent migration.** No plan is forbidden or capped. `L` lowers only a plan's value. Crowding
  lowers coverage, through `R`. Whenever staying's pessimistic coverage is more than
  `survival_margin` below a move's, staying is dropped and the household goes, whatever it leaves.
  Exits keep their prior.
- **Aim at a spread of destinations.** No term refers to another destination's choice share or to
  a target. `Û` is the same for every destination the household weighs, and `Ĝ_d` counts only
  claims actually heard. A place nobody has heard is crowded is weighed as if it were not.
- **Stop the first movers acting on stale news.** Before any word arrives, a household acts on
  what it holds. The rules make later households learn; they do not make the first ones
  omniscient.
- **See beyond contact.** Crowding by households the decider has no contact with is invisible
  until a visit, an account or an arrival reaches it. This is the point of the decision, and
  scene 2 checks it.

Possible effects to measure (reported, not targeted): (f) shrinks "others' spare" at home, so more
outlooks may read short and more households may reconsider. If many places look crowded, more
households may stay and starve at home. Both are outcomes these constraints can produce.

## 7. Cost

- **(f).** One `days_to_harvest` over the household's indexed fields per spare read. Read once a
  settlement a night in `departures`; once a household of the settlement per ask in `best_giver`
  and per loan search in credit (O(households · fields)). If the 10,000-person bench shows it, the
  keep (not the spare) can be memoized per household per day. That is safe only if it is rebuilt
  identically after a mid-day load, so measure before memoizing.
- **A decision.** It runs only on nights a household reconsiders:
  - one pass over its members' hearings (about 5 × 64) for `Ĝ` and `Ĝ_out`;
  - `own_costs_of` once (today it runs at arrival only);
  - per plan, one load over the goods (about 100) and O(1) for `R`;
  - against today's route search per plan, all of this is small.
- **Visits.** The met households' spare: O(met).
- **Accounts at the hearth.** A resident's account sums its own settlement's spare and fed share,
  O(households there), per cross-settlement meeting that tells (chance 0.6). This is the costliest
  new path, at market hearths. Measure it on the node3 bench and gate100k. If it costs, the fallback
  is the teller's own household's spare per home times the homes they know.
- **Memory.** One claim per move and a few hearings each, pruned after 60 days. Six floats and
  integers more per known place.

## 8. Acceptance scenes

Each is a `civ-sim` scene of the existing kind (`tests/giving_up.rs` reads plans with `plans()`
and `PlanView`). "Fail-before" says what today's code does instead. Draw counts use the keyed draw
over many seeds or days, as the existing scenes do.

1. **A fed neighbour with known crowding.**
   - *Setup.* A village of ten households out of food and worn. Two fed neighbours, near N and far
     F, each visited by every household ten days ago: fed 1.0, spare 300 person-days, 20 homes. Six
     households have decided to move to N in the last three days, and each later household's
     members have heard their Going claims at the hearth.
   - *Checks.* The plans of the four later households.
   - *Passes.* `R_N` is as §2.2 to §2.4 give it, with `Ĝ_N` = 6, to 1e-9. N's value falls by the
     room it lost. Over the keyed draws, N's share is lower than in the same scene with no claims
     heard.
   - *Fail-before.* The share is the same either way.
2. **A fed neighbour with crowding unknown to the decider.**
   - *Setup.* As 1. Eight households of a third village V move to N, but no one in the deciding
     village knows V or has heard its claims.
   - *Passes.* Every deciding household's `PlanView`s are identical, bit for bit, to those of the
     scene in which V's households did not move: no hidden truth leaks. Then a member visits N after
     the arrivals have asked for food. N's spare there is lower by what was given, the seen slot
     takes it, and `R_N` falls.
3. **Stale reports.**
   - *Setup.* A household holds a sighting of N, fed 1.0 and spare 2,000 person-days, from 300 days
     ago, with a harvest between.
   - *Passes.*
     - Its belief of N is exactly the prior (`F̂` = `prior_fed`, `Ŝ` = k·s0·Ĥ).
     - At 45 days in the same crop year, the impression weighs 0.5^(45/90).
     - A told impression from an arrival (fed 0, spare 0, three days old) pools with a 60-day
       sighting of fed 1.0 and lowers the mean below the sighting's alone.
     - A told impression dated before the sighting is dropped.
     - A Going claim to N is pruned on day `going_days` + 1.
   - *Fail-before.* The 300-day sighting still weighs 0.1. Word never reaches a known place.
4. **A household with heavy possessions.** This is the brief's §6 goods scene.
   - *Setup.* Two like households: hungry, food for the walk and 30 % of the horizon, N fed with
     room. X also holds a cart's worth of tools and pots it makes itself, which the move cannot
     carry (`L` ≈ 0.6); Y holds none.
   - *Passes.*
     - Y's value minus X's equals `w_left · L` to 1e-9, and X stays more often than Y over the
       draws.
     - With 600 kg of surplus grain in place of the tools, `L` = 0.
     - With staying's pessimistic coverage more than `survival_margin` below N's, X goes in every
       draw.
   - *Fail-before.* X and Y weigh alike.
5. **Two famished neighbours must not swap on stale beliefs alone.**
   - *Setup.* Villages A and B, eight households each, both out of food on the same day, 120 days
     from harvest. Each household holds 300 kg of building stock it cannot carry, as lived
     households do. Each household's only impression of the other village is a sighting, fed 1.0
     with spare 2,000 person-days, from before the shortage.
   - *Passes.*
     - (a) With that sighting from the previous crop year, the other village weighs at the prior.
       Going there is valued below staying (its `A` is crowded by `Û`, and the goods and fields left
       count against it).
     - (b) Lived on for 30 days with the sighting 70 days old: once a household from B has arrived
       at A and kept company at its hearth, A households that heard its account value B below
       staying. Moves A → B decided after that are at most a quarter of those in the same scene on
       today's code, summed over 20 seeds. The same holds for B → A.
     - (c) No newcomer goes back to the place it left while its `Lived` slot (fed 0, spare 0) is
       its newest impression.
   - *Fail-before.* Today's code swaps; the M10 demo and world 3 show 41 % return moves.
6. **Migration must still happen.**
   - *Setup.* A household with no food (staying covers 0.02) and 800 kg of goods it cannot carry
     (`L` ≈ 1). A neighbour where it has two close kin, seen five days ago, fed 1.0 with spare 6,000
     person-days and 20 homes. Two Going claims heard there, and `Û` on. The neighbour's
     pessimistic coverage stands more than `survival_margin` above staying's.
   - *Passes.* Staying is dropped by the survival screen, and every draw is a move, despite `L`.
   - *Variant.* With every known place so crowded that no plan stands `survival_margin` above
     staying, staying remains eligible and the draw decides. No rule forces either way.
7. **No double counting of food.**
   - *Setup.* A household of two carriers (40 kg room) holds 400 kg of grain, 100 kg of seed grain
     and 300 kg of thatch, with N its plan.
   - *Passes.*
     - The plan's predicted load equals what `end_move` keeps, good by good, when all arrive the
       next day with nothing changed.
     - `own` counts only grain carried in step 2.
     - `L` = (seed left · h_seed + thatch left · h_thatch) · r / need_H to 1e-9.
     - `L` is unchanged when the grain held doubles.
     - Staying counts the grain once, and its own spare is not in others' spare.
   - *Fail-before.* The screen counts seed carried as food while staying does not.
8. **Hosts keep their wait (f).** This is world 1's chain.
   - *Setup.* A host holds 300 days of food, 150 days from harvest. A newcomer asks, and asks again.
   - *Passes.* The host gives at most its food beyond (150 + 30) days and still holds at least that
     much. A lender and a guarantor read the same spare.
   - *Fail-before.* The host gives down to 10 days.
9. **Save and load.**
   - *Setup.* A world saved the night a decision is due, with Going claims held, told slots and
     spare impressions.
   - *Passes.* It saves → loads → saves to identical digests and goes on alike for 60 days. A
     schema-221 save loads with its told impressions in the told slot and spare unknown.

**Gates once built (reported, not targeted):**

- The famine wave against the fixed outlook build's ten runs: return moves, the share going to
  the most-chosen destination, mover deaths within 180 days, and goods left per arrival.
- The M10 exodus's year-5 and year-10 saves (48291158798, kept to 2027-01-08) and world 3's
  year-13 save, replayed with the resolution set: swaps and the hosts' days of food a head.
- A paired dashboard with the notables' gate, a node3 bench and gate100k.

## 9. Open questions for the owner

1. **Unknown competitors.** Should `Û` be on at `φ` = 0.5? It anticipates neighbours who have not
   said they are going, and it is what stops a whole village's first night from rushing one place.
   The alternative is to start at 0 and rely on word alone. Recommended: on, at 0.5.
2. **Seed in both reckonings.** Staying and going must use one food set. The default above is
   food in hand without seed (the owner's hungry-outlook (a)), with seed weighed as a possession.
   §8 37's eighth item asks whether the outlook should count seed held. Whichever the owner
   chooses applies to both sides alike. Recommended: the default, until the eighth item's probe
   reads.
3. **What counts as a possession.** `L` weighs stored goods at the household's own hours, and goods
   it cannot make weigh 0. Vehicles that cannot come stay in the old household's name, and a home
   stays standing; neither is weighed. Recommended: as stated for now. Widen it when giving up's
   later slices bring journeys and possessions (decision 11).
4. **Exact or rounded accounts.** Visitors and residents report the hosts' spare as a figure, as
   the fed share is reported today. 09-16 §1.5 would round quantities as they are retold.
   Recommended: exact first, with rounding a later refinement.

## 10. As built (2026-12-18)

Built on `claude/crowding-calc` from `2ab8098c`, under the owner's decision of 2026-12-17 ("All
other decisions I missed, go with what you recommend"), which settled §9 as recommended: `Û` on
at `φ` = 0.5; food in hand without seed, seed weighed as a possession, until §8 37's eighth item's
probe reads; possessions as §2.5 states them; exact accounts. Built as §2 to §5 give it, with
these differences and choices (each recorded in plan §9, "Decided by Claude under the owner's
decision of 2026-12-17"):

- **Save schema 226 → 230**, one constant (`SAVE_SCHEMA_VERSION`), not 221 → 222: 222 to 226
  were taken on the way, and 227 to 229 were claimed on other branches (`SCHEMA_CLAIMED_ELSEWHERE`);
  integration renumbers. Saves of 221 to 226 migrate explicitly: an impression marked told moves
  to the told slot, spare and homes unknown. *Integrated (2026-12-18):* 227 to 229 are the start,
  culture priors and partial sowing, read as before; 230 stays this calculation's, and saves of
  221 to 229 migrate alike. A 230 save holding a told impression in the seen
  slot, or a told fed share without its day (or the reverse), is refused with the reason.
  `food_how` stays in the record and the save, always `Seen` from 230; nothing is removed.
  `ClaimKind::Going` = 17 is appended within 230.
- **Content API 243 → 244** on the branch, **renumbered 246 at integration** (2026-12-18: 244 and
  245 were taken by the start and culture priors; the ferry, which claimed 246, takes 247). `s0` is `[giving_up] prior_spare_days` (25), `φ` is `unknown_share`
  (0.5), `w_left` (1.0); `[word] share_going` (0.4) and `going_days` (60). Ranges are checked in
  `civ-content`.
- **Going claims** are let go by a separate `Word::prune_going(today, going_days)` beside the
  other kinds' pruning; their key at the hearth is their subject (one claim per household, its
  elder the subject), and `Ĝ_d` counts distinct subjects. A subject is "from here" when its
  household lives now in the decider's settlement. Kin and ties' households choosing tonight
  count only on the second look (`pass > 0`), exactly as `draws_toward(pending)` counts them for
  support; on the first look neither knows tonight's choices.
- **`Ĥ`** is the homes of the newest slot that holds any, whatever its crop year; with none, the
  decider's own settlement's households. **`r`**, the household's food an hour, is the most
  kcal an hour any food it makes yields at its own hours (`own_costs_of`); goods it cannot make
  weigh 0 in `L`.
- **Accounts at the hearth** (`share_places`): a place the teller's household came to know by
  living there (`Lived`) within `news_days` of its first knowing it is told at `share_urgent`; a
  resident's account of its own settlement (`settlement_account`: the fed share as anyone living
  there sees, the sum of its households' (f)-spare in person-days, its homes, today) is told at
  `share_urgent` on its own keyed draw, only to a listener whose newest impression of that place
  is older than today. On giving up, the place left is seen fed 0 and spare 0 with `homes` the
  other households still living there.
- **Scenes** (`civ-sim/tests/giving_up.rs`, "the destination-crowding calculation"): scenes 1 to
  4 and 6 to 9 are built, as §8 lists them, in world 10 with one deciding household and the
  shares read from `PlanView` (the keyed draw's shares) rather than counted over draws. Scene 1's
  competitors are households of a third settlement the decider does not know, so its own
  settlement's unheard short are counted apart. **Scene 5 (two famished neighbours over 20 seeds)
  is not built**: its parts (c) and the arrival's account are checked in scene 3 (the `Lived`
  slot fed 0 and spare 0, told at the hearth, lowering the place's value), and its lived count
  belongs with the gates below.
- **Scenes written before** whose premise moved, re-established without weakening an
  assertion: `giving_up.rs`'s `world_knowing` gives every place room for all
  (`prior_spare_days` = 365,000), since those scenes take a known place's share fed as what going
  covers; `settlements.rs`'s `hungry_before_a_harvest` and the reaping scene's loaded world do the
  same (`room_for_all`); `people.rs`'s failing founding brings ten days' food, not half a day's,
  because seed no longer provisions the walk out, and weighs nothing it leaves (`w_left` = 0),
  as it is already quick to give up; three `giving_up.rs` scenes read the told slot
  or the current crop year where they read one slot or a sighting 400 days old.
- **Gates not run here:** the famine wave against the fixed outlook build, the M10 exodus and
  world 3 replays, the paired dashboard, node3 and gate100k. The bench digests of village500 and
  ten60 against `2ab8098c` are in plan §9's entry.
