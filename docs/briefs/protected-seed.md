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
