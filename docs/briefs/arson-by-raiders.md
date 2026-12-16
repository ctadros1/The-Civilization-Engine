# Brief: raiders who set a fire

Status: **proposed** (2026-12-04). Written by Claude under standing owner authority for plan §8
32, ninth item. It would amend ADR-0022 (what kindles a fire) and ADR-0023 (what a band does),
and add a saved fire cause, so nothing is built until the owner chooses.

## 1. The gap

- **Each brief sent arson to the other.** `m6-fire.md` §1.1 and its table say arson "belongs
  with force and war". `m6-war.md`'s table sends "arson by raiders" to "M6's fire slice".
  Neither built it.
- **Both halves exist.**
  - Bands go out to take food (`BandPurpose::Take`) or to take back what was taken
    (`TakeBack`), meet the household they came for and clash (`population/war.rs`, `clash`).
  - Fires begin in three ways (`Kindled` in `fire.rs`): the observer's influence, a burning
    neighbour's heat, or a fire in use escaping its keeping. Once begun, a fire burns, spreads,
    is noticed and fought by the fire's own rules.
- **No raid lights a fire.** A raid can kill, wound and carry off food, but no house burns
  unless a hearth catches it by chance.

## 2. What the research says

- **Destruction is not seizure** (13-09 §1.5). A burned store is destroyed; a looted one has
  changed hands; the two have different consequences and must not be folded into one loss.
- **Deliberate burning comes from someone's choice** (12-03 §1.1). It is not a random ignition
  rate, and archaeology cannot tell a burned village's cause from the ash (12-03, early farming
  row).
- **No source gives how often raiders burned.** So the brief proposes a choice with reasons and
  costs, not a rate.

## 3. Options

### (a) Burning for a grievance (Claude's recommendation)

A member of a band whose side held the field, before going home, weighs setting the target
household's roofed building alight.

- **For it:** their grievance against that household (`keenness` with
  `Blamed::Household(target)`, the same that moved them to join), above what the band took
  back.
- **Against it:** their own objection to harming others, as theft weighs it (the crime
  profile's `objection` trait and `w_objection`), their regard for the household's people, and
  the chance that the burned household and its kin come for them (the raid reports already
  kept: `raiders_known`).
- **If they do,** the fire begins as any fire does and is fought or not by whoever is there. The
  fire's own rules decide what burns.
- **What follows:** the burned household blames the one who lit it, by ADR-0016's rule of harm
  (harm, expectation, blame). A grievance can then call another band, so a feud can turn to
  fire and back without anything scripted.
- **Smallest change:** one choice at the end of a clash, one new way a fire begins, one
  grievance kind.

### (b) Also burning what cannot be carried

A `Take` band that leaves a store with more food than it can carry burns the rest, so the
household cannot recover and come after them.

- **Closer to war's denial** (13-09 §1.5: seed, stores and tools matter most to early farmers).
- **But it needs a reckoning** of what was left and of the band's fear of pursuit, which the
  kernel does not keep. Better after (a), once burning has been seen.

### (c) Leave it out until sieges

Fire as a weapon belongs with walls and sieges (13-08). Village raids would stay as they are.
Not recommended: raids already happen, and the gap is visible now.

## 4. If the owner chooses (a)

- **Kernel.**
  - Append `Kindled::Band { band, person }` (codes append only). The fire's record says who
    set it.
  - The choice is weighed by each arrived member still standing, in id order, after the
    clash's taking and before the walk home. The first who chooses to burn lights one roofed
    building of the target household: its home, else its store.
  - A tie-break stream with its own purpose tag; the weights live in the people profile
    (`[bands]`), tuning.
- **Grievance.** A new blamed act, "burned our home", feeds ADR-0016's opinions as theft and
  violence do. The chronicle says who set the fire and why ("to answer what Wren's household
  took").
- **Saves and wire.** The fire's saved cause gains a code and its band and person. Saves bump a
  version; an old save reads with no band fires. The wire's fire record names the cause
  (append). Content gains the weights.
- **ADRs.** ADR-0022 §1's list of what kindles a fire gains "a raider's choice"; ADR-0023 §3's
  band gains "may set a fire after holding the field".
- **Tests.**
  - A band with a grievance larger than what it took back, and no norm against burning, sets
    the target's home alight, and the fire's record names the band.
  - With a strong objection, or no grievance, nobody does.
  - A save taken mid-fire round-trips.
  - A determinism replay is unchanged for worlds with no band.
- **Measure.** Count band fires in the dashboard's worlds over 50 years. If raids are as rare as
  they have been, expect none or a few; that is fine, as nothing is meant to make it common.

## 5. Not in this brief

Fields burned standing (vegetation fuel is not modelled; `m6-fire.md` table); fire arrows and
burning in a siege (13-08); arson within a settlement by a person with a grudge (it belongs with
crime, ADR-0016's cases, and could reuse (a)'s choice later).
