# Brief: how much seed a household protects

Status: **built, not promoted** (2026-12-04, on verification; Gate B passed, and promotion waits
on the notables' gate, plan §8 31, fifteenth item). Plan §8 31, thirteenth item ("world 1's fall"). Decided by
Claude under standing owner authority: no part changes saved meaning, the boundary schema or an
ADR, so it is built once this brief is written, then measured (§4).

## 1. What there is now

- At threshing a household keeps seed for its plan for the coming season
  (`farm::seed_to_keep` from `farm::plan_area_ha`): the area it needs, bounded by the area its
  hands can prepare and sow, **and never less than all the ground it holds** (`.max(held_ha)`,
  where `held_ha` is every field of the household).
- In hunger, a person may eat the household's reserve (`may_eat_reserve`), and seed goes into
  the quern as grain (`make::available`, `make::start`), but only beyond
  `farm::protected_seed`: the seed to sow **every field the household holds**, sown, prepared,
  or resting.
- Yet the household crops only the fields that grow what it needs (`FarmView::cropping`; research
  08-02 §6: "the land a household holds is not the land it sows"), and rests the rest. Both
  floors were written in M10c's first slice, before households rested ground, and no reason for
  either is logged.
- So a household that holds more ground than it crops keeps and protects seed it will never sow.
  World 1's fall (plan §8 31, thirteenth): Otterfield held 67 ha and sowed 39.5 in year 47 and
  about 45 in year 48. On 1 January of year 48 it held 6,354 kg of seed, about 6,030 kg of it
  protected, and 8,620 kg of grain, against about 15,000 kg to reach the August harvest. Once
  about 4,050 kg was sown, the 2,300 kg left stayed protected while 76 of its 97 people died of
  hunger in June and July and 21 left.

## 2. What the research says

- 08-02 §2.3: seed is "viable kilograms per hectare" sown, not a share of the harvest; and
  "households can eat seed during a crisis, but doing so reduces next season's feasible sowing
  unless seed is borrowed, purchased or redistributed".
- 08-02, planning behaviour: "Protect a minimum viable seed reserve" first, then consumption.
  A reserve for ground never sown is not minimum.
- 08-02 §6 and 08-20 §1.1: the land held is not the land sown; the area sown is the least of
  the land, the seed and the labour.
- 08-02 §9.1: next year's seed is kept at threshing and the deficit after it stands (a harvest
  30 % lower turns +190 kg into -458 kg). So the seed for the ground the household sows stays
  kept; only what is beyond it changes.
- 08-01 §1.5: seed requirement = planned planted area × seed rate.

## 3. Proposal

**One area, used twice.** The ground a household means to crop is its plan, `plan_area_ha`
without the held-ground floor: what it needs, bounded by its hands, and never less than the
ground it has already prepared, sown or begun this season (which is committed). Then:

1. **Threshing** keeps seed for that area (as now, with the new floor). A household that holds
   more than it crops keeps more grain as food.
2. **Protected seed** is the seed for that same area, so in hunger, seed beyond the seed for
   the ground it means to crop goes into the quern before anyone starves. Seed for that ground
   stays protected, as research 08-02 keeps it, even when it is sown already: next season's
   seed comes from the harvest it is waiting on, and if that fails, what is in store is all it
   has.

The two parts are one change, because one without the other leaves the rules disagreeing:
threshing keeping less but the quern still guarding seed for every field, or the reverse.

**Unchanged:** a household's need, its cropping (`cropping`), new ground (`wants_new_field`),
seed lent and set aside (`seed-for-sowing.md`), and the hunger threshold (`may_eat_reserve`).
Nothing in content, saves or the wire. `protected_seed` takes the household's plan instead of
its fields.

**Not proposed:** eating the seed for the ground the household crops (that is the minimum
reserve); a common seed store (`seed-for-sowing.md` part C).

## 4. Order and checks

1. Unit tests in `farm`: the plan is not raised to resting ground, and is never less than the
   ground begun; protected seed is the plan's seed. A people test: a hungry household holding
   resting ground mills the seed beyond its plan and not the seed within it. The workspace stays
   green.
2. Replay world 1's year-46 save (Otterfield) and world 2's year-40 save (Sedgestead): seed kept
   and protected, grain left for food, deaths and moves, before and after.
3. Chain and a long run before promotion, as any change to who eats.

## 5. Addendum (2026-12-05): seed for ground already sown, in a famine

Status: **built, measured and taken** (2026-12-05/06; dashboard pair 47542007318 and 47556819307). Plan §8 36, twenty-third
item; §9 "Sown seed eaten in famine". Decided by Claude under standing owner authority
(2026-12-05): it changes who eats, but not saved meaning, the boundary schema or an ADR.

### 5.1 What happened

World 3's fall on `896a952f` (plan §8 36, ninth item; §9 "World 3's fall on `896a952f`
diagnosed"): after the sowing window had closed, with 22 ha sown for 85 people and the harvest
months off, 68 starved in May to July of year 15. Every one of them had drawn 0.84 to 1.00 of
their body's reserve and died in a household holding no food but seed, 3 to 574 kg, all of it
protected by §3's rule ("seed for that ground stays protected … even when it is sown already");
the village held 1.2 to 1.4 t of seed through the dying. A counterfactual on that build with no
seed protected kept 23 alive to the harvest instead of 8.

### 5.2 What the research says

- 08-02 §2.3: "households can eat seed during a crisis, but doing so reduces next season's
  feasible sowing unless seed is borrowed, purchased or redistributed". The cost it names is the
  *next* sowing.
- 08-02, planning behaviour: "protect a minimum viable seed reserve" first. The reserve is for a
  sowing; §3 keeps it for the sowing to come.
- 05-02 §1.5: "food shortages usually provoke adaptation before catastrophic mortality";
  "consume seed: supplies calories, less planting next season" is one of the coping choices, with
  its cost, not a step after death.
- 08-20 §1.1: seed is among the stocks "that can be consumed only by sacrificing future
  production"; "households may survive by eating seed", and the area later sown is the least of
  the land, the seed and the labour.
- 08-04 (inventories): "seed reserves should normally be protected, but desperate households may
  consume them, with consequences for the next harvest". 08-01 §1.4 likewise.
- 04-01 §2.5 and §5: "a household must not consume seed grain merely because planting has
  delayed benefits". The gate of real hunger (`eat_reserve_at_deficit`) answers that, and stays.

### 5.3 Reading

What the seed held guards depends on what comes before the household's next harvest. Before its
ground is sown, the seed for that ground *is* the harvest: eaten, the ground goes unsown and the
hunger comes back larger a year on. That is the minimum viable reserve, and it stays protected.
Once the ground is sown and the window has closed, nothing more is sown before that ground is
reaped; the seed still held is next year's sowing, and the harvest it waits on brings next year's
seed (emmer is sown at 90 kg/ha, about an eighth of what a hectare brought in world 3). Eaten, it
costs the next sowing only if that harvest fails, and then the window's seed from grain and seed
borrowed (`seed-for-sowing.md`) are the research's "borrowed, purchased or redistributed". §3's
"if that fails, what is in store is all it has" weighed a failure that may come against deaths
that are coming; the research puts the eating of seed among the ways a household lives through a
famine, at that cost.

### 5.4 Rule

To someone hungry enough to eat food kept back (`may_eat_reserve`, unchanged), the seed a
household keeps from the quern is **the seed for the ground it means to crop and has yet to sow
before its next harvest**: its plan less the ground already sown while it can still sow, and
nothing once the sowing window has closed on ground it has sown. A household with no ground sown
keeps its plan's seed, as before (its next harvest needs a sowing). After the reaping its fields
are no longer sown, and the seed threshing keeps for the coming season is protected in full
again. Nobody short of the gate eats seed at all.

**No new coefficient.** The gate is the one there is. Two other forms were weighed:

- *Nothing protected once a member passes a deeper point.* The code has no depletion it calls
  dangerous; the candidates belong to other rules (`leave_at_depletion` 0.3, when a household
  out of food may give up; `collapse_depletion` 0.6, who must be carried on a walk; the half of
  the reserve at which hunger's hazard ratio is anchored), and borrowing one would tie seed to a
  rule made for something else, or be a new coefficient. The gate itself is already the
  research's crisis for eating next year's sowing: its parameter reads "people go hungry for
  days before they eat next year's sowing", and seed for ground sown is exactly that.
- *A floor kept of the seed for ground sown.* The research gives no share to keep, so it would be
  a new coefficient with no basis; the cost 08-02 names is already in the model's balances (the
  seed eaten is not there to sow, and the area sown is bounded by the seed held).

**Unchanged:** the gate (`eat_reserve_at_deficit`), threshing's seed (`seed_to_keep`), the plan
(`plan_area_ha`), seed from grain at the window (which already wants the plan less the ground
sown), seed lent, new ground. Nothing in content, saves or the wire. The content's comments on
`eat_reserve_at_deficit` and `seed_grain` ("never the seed to sow the ground already cropped")
are left as they are, so that the pack's hash does not move; they still hold until the ground is
sown. `content/README.md`'s line says the new rule.

### 5.5 Checks

1. A scene (`people.rs`,
   `a_starving_household_eats_the_seed_for_ground_already_sown_past_the_window`): past the
   window, ground all sown and ripe in 60 days, no food but the seed for that ground, members at
   half their reserve. Before, the seed stayed whole; now it is ground, baked and eaten. Unit
   tests in `farm` for the rule's three cases. The workspace stays green.
2. **To measure before it is kept:** a dashboard pair, the head against the branch, read for
   deaths of hunger (and in households holding seed, where a probe can tell), seed ground in
   hunger by month, the area sown the year after a hungry year and seed borrowed or set aside at
   the window, and moves. What would show it wrong: more hunger in the year after a famine than
   it saved in the famine (seed eaten that the harvest did not replace), or households sowing
   less for want of seed with nobody to borrow from.
3. The notables' gate, and a long run before promotion, as any change to who eats.
