# Brief: whom the notables' tier brings to weigh moves

Status: **proposed** (2026-12-04). Written by Claude under standing owner authority, for the
owner's choice in plan §8 31, fifteenth item (option (b)). It would amend ADR-0014 §4, so
nothing is built until the owner chooses.

## 1. The problem

ADR-0014 §4 makes notables a compute tier. Each week, institutional moves are weighed only by:

- the settlement's notables: its most influential adults, about 1 % with a floor of three;
- those something reached since the last review: households whose food will not last, those
  robbed, flooded, burned or sick, those who came to a gathering or learnt a law, and the
  other triggers listed in `population/polity.rs`.

With the tier off, every adult weighs moves weekly. The notables' gate compares the two.

Since `c893454e` (ground prepared only as far as the seed held sows it), the gate fails on the
coast fixture:

| Laws passed, coast, per run | Tier | Every adult | Gap | Tolerance |
|---|---|---|---|---|
| Before `c893454e` | 5.6 | 7.9 | +41 % | 55 % |
| After, 20 runs a side | 5.9 | 9.55 | +62 % (t 4.7) | 55 % |

- **The tier's side did not move; every adult's rose.** The rise is mostly keepers of the
  common store (1.2 to 1.7 a run) and changes of the custom (2.7 to 3.1), the rest spread
  thin. No law is passed again and again.
- **Adding one more trigger did not help.** Bringing in households that could not sow any of
  their ground for want of seed left the gate unchanged to the run.

So the tier misses pressures that reach ordinary adults through many small paths, not one
named hardship. Adding triggers one at a time chases each new livelihood as it is built.
Before `c893454e` the gap was already +41 %, within tolerance but not small.

## 2. Options

### (a) A weekly rota of the rest (Claude's recommendation)

Besides the notables and those reached, every other adult weighs moves one week in `k`. Who
deliberates in week `w` is fixed by their id: `(id + w) mod k == 0`. No random draw is used,
so tie-break streams are untouched.

- **What it keeps:** the tier stays a compute tier. The flag still grants nothing, and no
  choice reads the rota.
- **What it fixes:** every adult is heard, at a known rate. The tier stops depending on which
  pressures someone thought to list. Pressure that lasts more than `k` weeks reaches
  everyone it touches.
- **Cost:** about `1/k` of the every-adult cost on top of today's tier. At `k = 4`, a
  settlement of 40 adults adds about 10 deliberators a week. At the 1,000-person scale ADR-0014
  cites from plan §9, that is about 250 a week; the bench decides whether that is affordable.
- **How `k` is chosen:** run the notables' gate at `k` = 2, 4 and 8, take the largest `k` that
  passes both fixtures, then run the bench at the 1,000-person scale.
- **ADR change:** ADR-0014 §4's "everyone else considers them when something reaches them"
  gains "and one week in `k` in any case". Saves, the wire and content are unchanged; `k` is a
  new parameter of the people profile with a default.

### (b) More notables in small settlements

Raise the floor from three, for example to a tenth of the adults in settlements under 100.

- **Cheaper to build** (one number).
- **But notables are the most influential adults,** so it adds more of the same kind of voice;
  the ones the gate misses are probably ordinary households. Not recommended.

### (c) More named triggers

Add each pressure as it is found, as with seed shortage.

- **Tried once, with no effect.** Every new livelihood would need its own trigger. Not
  recommended.

## 3. Alternatives outside this brief

These are the other two answers in §8 31, fifteenth item: widen the enacted row's tolerance to
about 80 %, or revert `c893454e`.

## 4. If the owner chooses (a)

1. Build the rota behind the people-profile parameter, with a unit test that each adult
   deliberates exactly once in any `k` consecutive weeks.
2. Run the notables' gate locally at `k` = 2, 4 and 8, about 20 minutes each.
3. Bench at the 1,000-person scale on the homelab.
4. Amend ADR-0014 §4; push to verification; chain and a long run; promote.
