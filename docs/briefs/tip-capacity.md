# Brief: how much a tip holds, and what a full tip does

Status: **chosen and built** (proposed 2026-11-29; the owner chose §3 as written on 2026-11-30, "go
with your recommendations on all four briefs": fill 2 m, one loose density of 220 kg/m³, tips
without ground keeping no capacity, the ADR-0038 amendment and an appended `tip_full`; built
2026-11-30 on `claude/tip-capacity`, plan §9 "Tip capacity built", ADR-0038's amendment of
2026-11-30, content API 242; the density is the covered tip's `loose_kg_m3`, with the tip terms'
own as a fallback where no covered tip is content; awaiting the chain, a node3 bench against M9 and
a long run before promotion). Was: **proposed** (2026-11-29). Plan §8 28, eighth item ("a tip's capacity and what a full tip
does"). This is ADR-0038's deferral, which its amendment of 2026-11-18 left open: "Capacity, a tip
filling its ground, and a `tip_full` issue are not built." Nothing here is built until the owner
chooses (§5): it changes saved meaning (an appended issue code), and amends ADR-0038.

## 1. What there is now

- A tip a polity opens under `refuse_to_tip` keeps its place, the day it opened, kilograms tipped by
  stream (`kg` decaying, `ash_kg`, `discards` by good) and `covered_kg` (`civ-agents/src/polity.rs`
  `Tip`). Since 2026-11-18 it also keeps a footprint in `Land::tips`: a square of 2 m² for each
  person of the settlement when it opened (`TIP_M2_PER_PERSON`; research 12-10 §2.5's worked
  example, a hectare for a town of 5,000).
- Nothing reads the footprint's volume. A tip takes refuse for ever, so a law opened once is never
  asked again, and a growing town's tip never pushes it to find another site.
- Tips opened before 2026-11-18 keep no ground.

## 2. What the research says

- 12-10 §1.5, §5.4: "Every disposal route is a site with capacity, cost and neighbours." A disposal
  site is a place record with "volume remaining", and covering and compaction stretch capacity.
- 12-10 §5.3: "No round without a destination. A run whose destination is full or refuses it does
  not load."
- 12-10 §5.9: `tip_full` is one of the candidate issues that people measure from what they saw. The
  laws answering it are kept by choice: "Nothing is cleaned by enactment."
- 12-10 §2.1–§2.5 figures:
  - Loose household refuse weighs 157–290 kg/m³ (UK 1968 and 1935; **M**).
  - Landfill in place, under modern compactors, weighs about 600–770 kg/m³ (**M**). Historic tips
    were lower.
  - The worked example: 1,100 t a year, a 1-ha tip raised 2 m (20,000 m³), lasts about 5 years
    loose.
- **Assumed, not sourced:** the research gives ash as a share of refuse (57–91 % in coal towns) but
  no bulk density for ash and cinder on its own. The content already reckons loose refuse at
  220 kg/m³ (`loose_kg_m3` in `core:policy/zestfully_zone_a_covered_tip`, within 157–290). I would
  use that one figure for every stream, ash included, rather than invent an ash density. A coal
  town's tip then fills somewhat too fast, since ash is denser.

## 3. Proposal

1. **Capacity is a pure function of saved state.** It needs no new saved field (ADR-0011 §4).
   - capacity_m3 = footprint area × `tip_fill_m` (content: 2.0, the worked example's raise).
   - filled_m3 = tipped_kg / `loose_kg_m3` (the existing 220) + the covering earth
     (`covered_kg` / 220 × `cover_share` 0.15 m³, as `cover_tip` already reckons it).
   - Check against the worked example: 2 m² × 2 m = 4 m³ a person. At 0.61 kg a person a day
     loose, that is about 1.0 m³ a year, so about 4 years, or about 3½ under cover. 12-10 §2.5
     gives 5 years at 290 kg/m³; the gap is the density alone.
2. **A full tip takes no more.**
   - It is full when filled_m3 ≥ capacity_m3.
   - A carrier bound for it does not set out, so the heap stays at home. Its household is then
     under no tip law, and `clear_middens` holds for it again if in force.
   - A round whose destination is full does not load (12-10 §5.3; ADR-0038 §4's rounds).
   - It is no breach: a law asking what cannot be done is not broken (ADR-0025).
3. **`tip_full`, an appended `IssueKind`.**
   - A household of the polity sees it when it carried there, or would have, and could not.
   - It weighs as `heaps_near` does, and proposals answering it are a new `refuse_to_tip` law: the
     same siting, now also clear of the full tip's ground. Repealing the old law leaves its tip
     closed but standing: it seeps and washes as before (the contagion links do not change).
4. **The observer** shows a tip's fill (filled ÷ capacity) beside its kilograms. Gate C adds no new
   gate; a scene test covers it (§6).

## 4. What is not proposed

- **Compaction:** no roller or engine tool exists (ADR-0038 §6 keeps it deferred).
- **Burning a tip.**
- **Raising a tip higher with work.**
- **Varying density by stream** beyond the one loose figure.
- **A price for using another's tip.**

## 5. Choices for the owner

1. **Build capacity and the full tip as in §3?** Recommended. Without it a tip is a sink without
   bottom, and the plan's own research asks for capacity first.
2. **Fill height** `tip_fill_m` = 2.0 (the worked example)? Recommended. A deeper raise is cheaper
   in ground but has no source here.
3. **One loose density** for every stream, ash included: the content's existing 220 kg/m³ (§2's
   assumption)? Recommended over inventing an ash density. The alternative is 12-10's 1935 figure
   of 290 kg/m³, which makes a tip last about a third longer.
4. **Tips opened before 2026-11-18, with no ground:**
   - (a) they keep no capacity, so they never fill (recommended, as nothing standing is moved);
   - (b) they take a footprint now if one is clear.
5. **The ADR-0038 amendment** recording §3, plus the appended `tip_full` issue code: approve
   writing it under the standing authority once 1–4 are chosen.

## 6. Tests and gates, once chosen

- **Scene:** a small tip filled to capacity.
  - The next carrier does not set out and the heap stays.
  - `tip_full` rises, and the next law sites a second tip off the first's ground.
  - Fail-before: with the full check removed, the scene must fail.
- **Save mid-fill and load:** the world goes on alike, as fill is a pure function.
- **Bench:** every carry does a cheap sum over the tip's discards. It needs no node3 bench unless
  the chain's timings move.
- **Long run:** report tips opened, tips full, and the years each took to fill, against the worked
  example's five.
