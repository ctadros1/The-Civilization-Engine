# Brief: seed for a household that has none

Status: **A and B built, not promoted** (2026-12-04, on verification; promotion waits on the
notables' gate, plan §8 31, fifteenth item; C waits until B is measured in long runs). Plan §8 31, twelfth item ("a household with grain but no seed
cannot sow"). Decided by Claude under standing owner authority: no part changes saved meaning,
the boundary schema or an ADR, so each part is built as soon as the one before it is measured
(§4).

## 1. What there is now

- A crop's seed is its own good (`seed_grain`, `crop.seed_good`): not shared, kept back, never
  eaten. Grain becomes seed in one place only: at threshing (`population.rs`, `to_seed`), up to
  what the household's plan for the coming season sows (`farm::seed_to_keep`), before any grain
  is eaten.
- A field is prepared only as far as the seed held sows it (2026-12-04, `farm::best` and
  `reapers::sowing_offer`), and sown only with seed held.
- So a household that comes to fields with no seed (a new one, a founder's split, a household
  whose last harvest failed) never sows again, whatever it holds or can get. Two Sedgestead
  households held 450 to 580 kg of grain and no seed in year 32. In world 2's fall, four of them
  had neither seed nor grain, and lived for years on gifts from the stocked households (about
  2,200 person-days from 1 January to 15 July of year 43). When the lean year came, the givers'
  stores ran out in July and their children starved (plan §8 31, twelfth item).
- Credit (ADR-0027, M7d slices CA to CC) lends food at review to a household short before its
  harvest, in the food good the lender holds most of, due a week after the borrower's harvest. A
  seedless household's "harvest" is the crop's calendar, which brings it nothing, so its loan
  fails and its pledge is taken. ADR-0027 §2 and the M7 money brief (`m7-money.md`, "Need has a
  purpose") name "seed before sowing" among the asks; that ask was never built.

## 2. What the research says

- 08-01 §1.5: seed requirement = planned planted area × seed rate, never a share of the harvest.
- 08-02 §2.3: seed is a physical stock. "Households can eat seed during a crisis, but doing so
  reduces next season's feasible sowing unless seed is borrowed, purchased or redistributed."
- 08-02 §2.6: "Granaries and seed lenders move stocks across households and seasons, potentially
  preventing seed consumption."
- 08-02, planning behaviour: the first step of a household's plan is "protect a minimum viable
  seed reserve", before consumption and obligations.
- 08-02 §7.1: edible and seed stock are stored as identifiable lots. Grain from one's own store is the
  same kind of grain as the seed lot. Which lot it sits in is the household's own choice.

## 3. Proposal

**A. Seed from one's own grain (small).** On its review day within the crop's window for
preparing ground, a household whose seed is short of what its plan still sows sets grain aside
as seed, up to the shortfall and no more than the grain it holds beyond what it eats until its
harvest, after its other food (research 08-02 §2.3: in a crisis seed is eaten, so grain that
will be eaten is not sown; built so on 2026-12-04, after the first build took food grain and
households living on it reconsidered on their outlook). This is the threshing rule
(`seed_to_keep` from `plan_area_ha`) applied again at the window, less the area already sown,
with no allowance for loss in store because sowing is now. The flows are counted as at
threshing: got as seed, not as grain. It comes before the day's borrowing, so a household that
puts its grain into seed borrows food against the harvest that seed will bring.

**B. Seed asked of neighbours (medium).** On the same review day and in the same window, a
household whose seed and spare grain together fall short of what its plan sows of the ground it
holds unsown asks for the shortfall in the crop's grain (new ground its plan wants is not
borrowed for: the window may close before it is broken), through the existing credit book (`weigh_borrowing`): the same
lenders, regard, pledges, guarantors and beliefs, the same due day (a week after its harvest),
but the good is the crop's grain and the amount is the seed short. Lenders lend from their spare
grain only: `spare_food_kcal` already leaves out what is kept back, so another household's seed
is never lent. A keeper that lends in its notes lends in them as before (they are redeemed in
grain). Part A sets the lent grain aside as seed at its next review in the window. A seed loan is a `Loan` like
any other, so repaying, refusing, word of it and taking the pledge are unchanged.

**C. Seed from the common store (later).** Under `LendFromStore`, the store lends grain for seed
before food. This waits until B is measured. A store holds food goods, and whether one holds
grain at the window is a question for the long runs.

**Not proposed:** a household buying seed at the market (prices and asks for seed are a
different change, and seed is not shared); eating seed in a crisis (seed stays never eaten, as
now).

## 4. Order and checks

1. A: a unit test where a household with grain and no seed sets aside the plan's seed in the
   window and not outside it, and not beyond its grain. The workspace stays green. Replay from
   world 2's year-40 save: sown area and the seedless households' sowing, before and after.
2. B: tests that a seedless household with no grain borrows grain for seed from a neighbour
   with spare grain, never from kept-back seed, and sows it. Replay as in 1, plus the loans asked,
   made and failed.
3. Both go through the chain and a long run before promotion, as any change to who eats.
