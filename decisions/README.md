# Architecture decision records

ADRs exist only for decisions that are **expensive to reverse**: schema, persistence, and the
FFI boundary ([plan §1, rule 7](../PROJECT_PLAN.md#non-negotiable-rules)). Everything else is a
one-line entry in the plan's decisions log (§9). If a milestone needs more than about three ADRs,
the milestone is too big and gets split.

| ADR | Title | Status | Milestone |
|---|---|---|---|
| [0001](0001-boundary-schema.md) | Boundary schema: `commons-wire` envelope with FlatBuffers payloads | Accepted | M0 |
| [0002](0002-snapshot-container.md) | Snapshots: `commons-persist` chunked container with FlatBuffers sections | Accepted | M0 |
| [0003](0003-people-movement-history.md) | People, movement and history in the kernel, saves and boundary | Accepted | M1 |
| [0004](0004-buildings-land-paths.md) | Building specs, land state and paths | Accepted | M1 |
| [0005](0005-kernel-c-interface.md) | The kernel's C interface | Accepted | M2 |
| [0006](0006-goods-ledger-firms.md) | Goods, the ledger, prices and firms | Accepted | M3a |
| [0007](0007-claims-property-regimes.md) | Claims and property regimes | Accepted | M3a |
| [0008](0008-knowledge-carried-by-people.md) | Knowledge carried by people | Accepted | M3b |
| [0009](0009-building-components.md) | Building components: grammar v2, condition and trust | Accepted | M3b |
| [0010](0010-ground-people-change.md) | The ground people change: deposits and earthworks | Accepted | M3b |
| [0011](0011-execution-modes.md) | Execution modes: Detailed and Accelerated | Accepted | M3c |
| [0012](0012-weather-and-soil.md) | Weather and the soil | Accepted | M3c |
| [0013](0013-polity-offices-laws.md) | The polity, its offices and its laws | Accepted | M4a |
| [0014](0014-ties-standing-notables.md) | Ties, standing and notables | Accepted | M4a |
| [0015](0015-incidents-cases-obligations.md) | Incidents, cases and obligations | Accepted | M4b |
| [0016](0016-grievances-claims-opinions.md) | Grievances, claims and opinions, and the interventions that touch them | Accepted | M4c |
| [0017](0017-factions-episodes-regime-change.md) | Factions, episodes and changes of regime | Accepted | M4c |
| [0018](0018-settlements-residence-movement.md) | Several settlements: identities, residence and movement | Accepted | M5a |
| [0019](0019-exchange-between-settlements.md) | Exchange between settlements: reach by reports, trades where they settle | Accepted | M5b |
| [0020](0020-relations-between-polities.md) | Relations between polities: agreements ratified by each custom, views held by people | Accepted | M5c |
| [0021](0021-water-and-sickness.md) | Water and sickness: sources people choose, loads that are conserved, infections no choice reads | Accepted | M6a |
| [0022](0022-fire-floods-and-storms.md) | Fire, floods and storms: hazards from what people do and what the weather brings, damage on parts, rules people propose | Accepted | M6b |
| [0023](0023-force-between-polities.md) | Force between polities: takings across the boundary, bands, encounters, enclosures, and a polity over several settlements | Accepted | M6c |
| [0024](0024-seats-offices-and-elections.md) | Seats, offices and elections | Accepted | M7a |
| [0025](0025-forums-precedent-and-review.md) | Forums, precedent and review | Accepted | M7b |
| [0026](0026-organizations-privileges-and-trade-policy.md) | Organizations, privileges and trade policy | Accepted | M7c |
| [0027](0027-claims-and-coin.md) | Claims and coin | Accepted | M7d |
| [0028](0028-scale-and-the-m8-gate.md) | Scale and the M8 gate | Accepted | M8a |
| [0029](0029-ways-modes-and-traffic.md) | Ways, modes and traffic | Accepted | M8b |
| [0030](0030-planning-and-land.md) | Planning and land | Accepted | M8c |
| [0031](0031-tall-public-buildings-and-shaking.md) | Tall buildings, public buildings and shaking | Accepted | M8d |
| [0032](0032-resolution-per-settlement.md) | Resolution per settlement, the household day and time skips | Accepted | M9 |
| [0033](0033-power-fuel-and-the-works.md) | Power, fuel and the works | Accepted | M10 |
| [0034](0034-rail-and-gas-light.md) | Rail and gas light | Accepted | M10 |
| [0035](0035-services-letters-and-notes.md) | Services, letters and notes | Accepted | M10 |
| [0036](0036-electricity-and-the-telegraph.md) | Electricity and the telegraph | Accepted | M11 |
| [0037](0037-frames-of-steel-and-concrete.md) | Frames of steel and concrete | Accepted | M11 |
| [0038](0038-refuse-tips-and-residues.md) | Refuse, tips and residues | Accepted | M11 |
| [0039](0039-a-model-deliberator-and-viewers.md) | A model deliberator, and more than one viewer | Accepted | M12 |
| [0040](0040-letting-rooms.md) | Letting rooms | Accepted | M11 (deferrals) |
| [0041](0041-sewers-and-treatment.md) | Sewers and treatment | Accepted | M11 (deferrals) |
| [0042](0042-climbing-lifts-taller-frames-and-wind.md) | Climbing, lifts, taller frames and wind | Accepted | M11 (deferrals) |
| [0043](0043-what-is-left-and-where-people-have-looked.md) | What is left of a source, and where people have looked | Accepted | M11 (M11d's demo) |
| [0044](0044-salvage-sewage-farms-and-sewer-mending.md) | Salvage, sewage farms and mending sewers | Accepted | M11 (deferrals) |
| [0045](0045-food-batch-identity.md) | Food that carries what its maker shed | Accepted | M6a (deferral) |
| [0046](0046-whether-to-propose-and-what.md) | Whether to propose, and what | Option D accepted (2026-12-16); B and C not | M4c (deliberation) |
| [0047](0047-wants-and-effects.md) | What people want beyond food and tools, and what goods do for them | Accepted | M11 (breadth first, B05) |
| [0048](0048-a-want-weighed-over-years.md) | A want weighed over years | Accepted for the pull toward machines | M11 (breadth first, B08) |

## Template

```markdown
# ADR-NNNN: Title

Status: Proposed | Accepted | Superseded by ADR-XXXX
Date: YYYY-MM-DD
Milestone: Mn

## Context
What forces the decision; which research reports were read.

## Decision
What we do, precisely enough that code review can check it.

## Consequences
What gets easier, what gets harder, what is now forbidden.

## Alternatives considered
Each with the reason it lost.

## Revisit when
The concrete condition that would reopen this.
```
