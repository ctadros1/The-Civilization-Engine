# ADR-0047: What people want beyond food and tools, and what goods do for them

Status: Accepted (2026-12-30), built by slice B05; not yet run or measured
Date: 2026-12-30
Milestone: M11, breadth first (`docs/briefs/breadth-first.md` §5; slices B02 and B05)
Amends: ADR-0006 (what a household keeps back, buys and records as wanted), ADR-0008 §3 (what turns
people to trying)

## Context

A household made, kept and bought what its work needed and what it ate. Nobody wanted anything else,
so cloth, soap, books or a wireless could be invented and never made. Every such good could have had
a rule of its own in the kernel; the arc has dozens of them.

Research read: 07-07 (textiles: a hand-spun tunic is 242 hours; a tunic and a cloak every two years),
08-15 §2.3 ("other (clothing)" took 8.4 to 15.8 % of labourers' budgets, soap 4.0 %), 04-02 (a
farmer's day).

## Decision

1. **A want is content; what meets it is content; the kernel knows neither by name.** A want (`kind =
   "want"`) has the hours a year it is worth, for each person or each household, and may ask that
   someone knows a technique. A good says what it does by an **effect**: a verb from a closed list in
   the kernel, a target, an amount and a quality. A verb nothing reads yet is refused.
2. **One worth.** One more of a good is worth, over its life,

   `hours a year × people it serves × ln(1 + quality) × years of use × food security`

   - What is held counts first: one that serves nobody new is worth only what it betters.
   - More quality is always worth a little more; there is no ceiling.
   - Years of use are the mean life by the good's half-life. No work wears such a good.
   - **Food security** is 1 with food to the next harvest and 0 at three quarters of it, so nobody
     weaves, buys or cuts reeds for cloth while they go short.
3. **One list of wants.** `population/worth.rs` alone lists what a household wants: tools, machines
   that pay, lamps, and these goods. Its decisions, what it keeps back and what it buys read that
   list.
4. **Making.** A good for a want, and what it is made of, is scored by the share of its worth left
   after its cost, under the reason *a want of theirs it would serve*. A tool still counts whole.
5. **The market.** A buyer gives no more than the lesser of its own cost and the good's worth. One who
   cannot make it, but has heard of it or sees it for sale, puts its want on record, and others make
   it to sell. Nothing sets a price.
6. **Trying.** A want that goes unmet is a trouble people try at, as spoiling food is.
7. **Four more verbs have their one place each** in the kernel, neutral until a good uses them:
   faster work, a better season, nitrogen to the ground (kilograms, never a multiple of the harvest),
   and a lower everyday risk of death.
8. **Clothing and soap are comfort.** Neither claims any effect on health.

No save changes: goods lie in stores as others do, and how far a want is met is worked out when asked.

## Consequences

- An invention that people would like is a file: a good, how it is made, and the want it meets.
- Each want competes with rest and with every other want for the same hours, so the hours a year in
  content decide a good deal and are to be tuned in one pass and logged (NUDGE).
- A household that never holds food toward a harvest has food security 0 and wants none of this:
  people who live by foraging or by wages. Slice B09 has to give them a measure of their own.
- A craft that costs more than its want is worth is known and not used. A beginner's garment keeps
  about a third of its worth, a practised hand's three fifths.
- The chain from a good back to what is gathered can be three makings of materials deep and no more,
  and a garment uses them all.
- Forbidden: a rule in the kernel for one consumer good, and a good that claims an effect nothing
  reads.

## Alternatives considered

- **A need for each kind of thing**, as hunger and sleep are, that grows until met. It forces a
  purchase whatever it costs, and every new want would be kernel code and saved state.
- **A budget share for clothing, soap and the rest.** Research reports shares, but they are results of
  prices and incomes, and most of these households have no budget. The shares set the size of the
  hours instead.
- **Satiation at a ceiling.** Simple, and then nothing better than the first good is ever wanted.
- **Buying at any price what one cannot make**, as tools were bought. A garment would have taken
  everything a family had.

## Revisit when

- A paired world shows hunger rising, or field work falling, beside the same world without the goods.
- A want is worth meeting for a season or a climate and not another (cold is not read yet).
- Two goods that serve one want need telling apart by more than quality: size, age, fashion, status.
- A verb is needed whose amount cannot be read from what is held.
