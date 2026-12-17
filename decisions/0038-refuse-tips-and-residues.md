# ADR-0038: Refuse, tips and residues

Status: Accepted (2026-10-30, by Claude under the owner's standing authority)
Date: 2026-10-30
Milestone: M11
Amends: ADR-0021 §4 (a tip joins the contamination links), ADR-0033 (recipes keep their residues;
an engine may burn refuse), ADR-0035 §7 (a law may name where refuse goes)

## Context

Plan §7's M11 lists "waste". Its research is 12-10 (modern waste), which builds on 12-02, digested
with 11-14 in `docs/briefs/m11-building-waste.md`. Refuse follows fuel: coal leaves about 11 % ash
against well under 1 % for wood, and ash was most of a coal town's refuse (12-10 §1.1, §2.1). Ash
is inert. Today's household heap decays its whole mass with one half-life, `make_gas` loses 0.21 kg
of each kilogram of coal, and the pig-iron recipes leave no slag, so mass does not close (12-02
§5.2; 12-10 §5.2). Collection is logistics with a destination (12-10 §1.3); tips have capacity and
neighbours (§1.4); destructors burned refuse as a poor fuel (§1.5); laws followed seen nuisance
(§1.9).

## Decision

### 1. Parts

M11f builds this ADR in four parts: the heap's ash and the works' residues (§2), tips and the law
that names one (§3), the refuse round (§4), and the destructor with the observer (§5).

### 2. The heap's ash, and residues as goods

- **The heap gains an inert share.** `Midden` keeps its decaying share (with its nitrogen and
  half-life) and adds kilograms of ash that never decay, are not dung and carry no load to water.
- **Fuels carry an ash share** (content, `ash_share` on a good: firewood 0.005, coal 0.11, coke and
  charcoal their own; 12-10 §2.1–§2.2). What a household burns adds its ash to its heap; what a
  works burns adds it to the works' store as `ash`.
- **Recipes keep their residues as goods:** `make_gas` gives tar and ammoniacal liquor besides gas
  and coke (12-10 §5.7); smelting and steelmaking give `slag`. Residues are held like any good,
  take store floor, and nobody wants them unless a recipe takes them.
- This changes what heaps weigh in every world, and so the store floor a works needs: the slice
  records new baselines and says so. What washes from a heap is unchanged, since ash carries none.

### 3. Tips, and a law that names one

- **A tip is a site record:** a place, who opened it (a household, a firm or a polity), kilograms
  tipped by kind (decaying refuse, ash, each residue), and the day it was opened. It is a node of
  the contamination links (ADR-0021 §4) by its decaying share alone, as a heap is.
- **Who tips.** A holder over its store floor, or under a law, may carry refuse or residues to a
  tip it may use: its own, on ground it holds, or one a polity opened. Carrying is walked and
  timed as `clear_middens`'s carrying is.
- **`refuse_to_tip`** (a `PolicyKind`, appended) names a tip and asks households to carry their
  heap's ash and decaying share there each `every_days`; it answers `source_suspected` as
  `clear_middens` does and a new issue, `heaps_near` (a household's heap grew past a content size
  near others' homes). Kept by choice; breaches come only as cases (ADR-0025).
- **No tip without a place:** opening one needs clear ground a holder may use; its siting obeys
  rules the opener keeps (`midden_from_wells`).

### 4. The refuse round

- **A household firm with a vehicle may post a refuse round**, as a road line posts runs (ADR-0036
  §7): the homes it calls at, its days, and the tip it carries to. A home on a round pays a fee per
  call in food on a new ledger channel, `Refuse`, and its heap is emptied into the cart.
- **Households weigh it in hours:** carrying their own heap against the fee by their `hour_kcal`;
  under `refuse_to_tip` the carrying is what the law asks.
- **A polity may run one by law** (`collect_refuse`, appended), paid from its store as common work
  (ADR-0035's `pay_work`).
- **No round loads without its tip.**

### 5. The destructor

- **A destructor is an engine whose fuel is refuse** (ADR-0033's engines): it burns a heap's
  decaying share at a content energy (a tenth to a fifth of coal's, 12-10 §2.2), drives a shaft and
  so may drive a dynamo (ADR-0036 §2), and leaves clinker (25–35 % of what it burns, a design
  prior).
- Its keeper weighs it as a station is weighed: by what its shaft or connections would repay.

### 6. Deferred, by the time box

Sewers and treatment (no sewer in the kernel; 12-10 §5.8 gives their shape); salvage trades beyond
what a recipe already takes; toxicity of residues; covering, compaction and burning tips; hog
feeding (no beasts).

## Consequences

- Mass closes: every recipe, round and tip conserves it, and a test sums it.
- Coal-burning works pile ash and slag that must go somewhere; where nobody burns coal, little
  changes beyond each heap's ash.
- A town may never post a round or pass a law: households carrying their own heap is a correct
  outcome.

## Alternatives considered

- **A cleanliness score or a nuisance radius.** Forbidden (12-02 §5.1, 12-10 §5.10).
- **Residues vanishing at the works.** Simpler, but it breaks the ledger (12-02 §5.2).
- **Collection as a service a polity simply provides.** Collection is runs, hours and fees.

## Revisit when

- Sewers are designed: treatment follows 12-10 §5.8.
- Beasts are kept: garbage as feed, and the laws against it.
- A non-pathogen harm model exists: residues get a dose.

## Amendment (2026-11-05): covering, as built

Decided by Claude under the owner's standing authority (plan §9, "A covered tip"). Of §6's
"covering, compaction and burning tips", covering is built as a policy kind of its own,
`cover_tip` (content API 230): where a polity keeps an open tip, what lies open on it and each load
tipped after are asked covered, 0.15 m³ of earth to a cubic metre of loose refuse (220 kg) at the
people's digging hours a cubic metre (12-10 §2.4, §5.4), as common work at the tip; while all of
it lies under earth nothing washes off the tip in rain, and it seeps as before. Each tip saves the
kilograms under earth (saves 220, appended). Compaction (no roller or engine tool, and tips have
no capacity) and burning tips stay deferred.

## Amendment (2026-11-18): a tip takes ground

Decided by Claude under the owner's standing authority (plan §9, "A tip takes ground"). A tip a
polity opens now keeps its footprint as land, as a well's ground is kept: `Land::tips` holds each
tip's ground, saved with the land section (saves 220, a field appended to its table), and no
plot, building, plan, field, pit or ditch is laid on it. Its footprint is a square of two square
metres for each person of the settlement that opens it, about its place (research 12-10 §2.5: a
hectare for a town of 5,000), and the tip is sited only where that footprint is clear. A tip
opened before keeps no ground, so nothing already standing where it lies is moved. Capacity, a
tip filling its ground, and a `tip_full` issue are not built.

## Amendment (2026-11-30): how much a tip holds, and a full tip

Decided by Claude under the owner's standing authority (plan §9, "Tip capacity built"), building
the owner's choice of 2026-11-30 ("go with your recommendations on all four briefs":
`docs/briefs/tip-capacity.md` §3 as written). The previous amendment's deferral is built:

- **Capacity is a pure function of saved state**, with no saved field (ADR-0011 §4): a tip holds
  its ground's area (`Land::tips`) times the tip terms' `fill_m` (content API 242; the core's 2 m,
  research 12-10 §2.5's worked example). What fills it is every kilogram tipped there, decaying
  share, ash and discards alike at one loose density, plus the earth covering what lies under
  earth. **The density is taken from the content's covered-tip template** (`cover.loose_kg_m3`, the
  core's 220 kg/m³, within 12-10 §5.4's 157-290, with its `cover_share` of 0.15 m³ of earth a cubic
  metre covered), so one figure reckons both the covering's hours and the tip's fill; only where
  the content has no covered tip does the tip terms' own `loose_kg_m3` (220 in the core) apply,
  with no earth counted. No bulk density for ash alone is invented: a coal town's tip fills
  somewhat fast, as ash is denser.
- **A full tip** (filled at or past its capacity) **takes no more.** Its law asks nothing of a
  household, so no carrier sets out and the heap stays at home; nobody breaks it (ADR-0025: a law
  asking what cannot be done is not broken); its households fall back to whatever else asks of them,
  `clear_middens` where in force; a round whose tip is full does not load (12-10 §5.3), and a
  posted round to it is withdrawn when next weighed. A destructor may still draw from it and a
  picker still pick over it, which makes room. Where a polity keeps several tips, a household
  carries to the first whose law is in force and that is not full.
- **`tip_full`, an appended issue (saved code 44).** A household of the polity sees it when it has
  a heap to carry and every tip the laws in force name is open and full (a law whose tip found no
  place asks nothing, as before, and raises nothing). It is weighed as `heaps_near` is, its
  households' elders deliberating, and a `refuse_to_tip` template answering it may be proposed
  though one is in force. Passed, the new law opens its own tip by the same siting, which already
  keeps clear of every tip's ground; the full tip's law stays in force, its tip standing, seeping
  and washing as before. No new law supersedes it.
- **A tip opened before 2026-11-18 keeps no ground, so no capacity: it never fills** (the owner's
  choice (a); nothing standing is moved).
- **The observer** reads a tip's fill in the words of its ground (`GetWater`: "full, 164 of its 164
  m³" or "12 of its 164 m³ filled"), and since wire 1.116 (2026-12-01) in numbers too:
  `TipInfo.filled_m3` and `capacity_m3`, capacity 0 for a tip with no ground.

Not built, as the brief proposed: compaction, burning a tip, raising it higher by work, densities
by stream, and a price for another's tip.

## Amendment (2026-12-17): §6's salvage trades taken up

Decided by Claude under the owner's standing authority (plan §9, "Salvage picked to sell"). §6's
deferral of "salvage trades beyond what a recipe already takes" is taken up: by ADR-0044
(2026-11-01: discards on heaps and tips, picking for use, a round's sorting) and by its amendment
of 2026-12-17, building the owner's approval of 2026-12-10 (item 10): salvage picked to sell on
demand from a household's own heap or its polity's open tip, a buyer's want on record, the picking
hours and walk weighed, every kilogram accounted for. Residues' uses (slag as fill or way metal,
tar as fuel) and carrying residues to tips stay deferred, as do toxicity, compaction and burning
tips, and hog feeding.
