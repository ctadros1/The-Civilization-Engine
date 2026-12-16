# Brief: blessing or cursing a household's or a firm's fortunes

Status: **for the owner** (2026-12-03). Written by Claude under standing owner authority; the
build's choices are the owner's (ADR-0016 §5 and §6).
Source: plan §2 ("bless or curse a person or firm"); §8 31, eighth item; §9 2026-10-08, "The
agitator, blessings and curses, as built": "**Not built:** a blessing of a household's or a
firm's fortunes (harvests, spoilage, a building's quality: draws that are not a person's own, or
not drawn)".

## 1. What exists

- **A person's blessing or curse** (wire 1.48, saves 49). For 30 to 1,825 days, the person's own
  chance of illness or accident is scaled by `1 − share` (a curse: `1 / (1 − share)`), and their
  chance of finding a technique the other way about. The draw itself is unchanged, so what the
  blessing turned is exact, counted and told.
- **ADR-0016 §5** names the purposes a blessing may shift: "work quality, spoilage, illness", and
  never "a decision's draw, a vote, a tie, detection or punishment".

## 2. What a household's or a firm's fortunes are drawn from (checked in the code, `80372621`)

| Fortune | Drawn? | Where |
|---|---|---|
| A building's quality | **Yes**, once per building and member group | `civ-agents/src/condition.rs` `draw_quality`, keyed by the world's seed, `PURPOSE_QUALITY`, the building and the group |
| A harvest | **No**, apart from the world's weather | Yields follow weather, soil, water and work; no draw per field (no keyed draw in `civ-land` outside weather, water and deposits) |
| Spoilage | **No** | Rates by good and storage |
| Making (a firm's work) | **No** | Recipes, inputs, hours and skill |

Only one of the three fortunes ADR-0016 names for things (work quality) is drawn, and that draw
belongs to the building.

## 3. The options

**(a) A blessing on a household's or firm's building work (recommended).**
- While blessed, every building the household or firm puts up draws its quality at a shifted
  quantile: the same draw `z`, scaled by `1 − share` for a blessing and `1 / (1 − share)` for a
  curse before the clamp.
- What it turned is exact, as for a person: the quality with and without it.
- It fits ADR-0016 §5 as written ("work quality"). It only reads the October entry's "not a
  person's own" more widely: the target owns the work, so the draw is the target's.
- **Boundary:** the `Bless` command's target widens to a household or firm (wire 1.117). The
  influence record keeps the target kind, appended within saves 221. A chronicle line goes when a
  building it turned stands.
- **Size:** medium.

**(b) A blessing on harvests or spoilage, by a new draw.**
- A draw per field and season (pests, lodging) or per store (rot) would be needed.
- Adding a draw to every world changes every world: unblessed ones too, since the draw would have
  to exist for the blessing to shift it.
- That is a new piece of the world's physics, not luck. It needs research (07-04 and 08-02 on
  yield variance and storage losses) and an ADR-0016 §6 amendment.
- **Not recommended now.**

**(c) A blessing that scales a rate directly** (spoilage times `1 − share`, yields times
`1 + share`).
- No draw is turned. The observer would be rewriting physics invisibly, which ADR-0016 §5's
  "touch only what can be perceived" forbids.
- **Not recommended.**

**(d) Nothing beyond what exists.**
- Blessing each member of a household is already possible. It covers their illness and their
  finds, but not their work.

## 4. Recommendation

(a), and record (b) and (c) as decided against until the world draws harvest or storage variance
for its own reasons. A firm is blessed as its owning household's work, so (a) needs no firm-only
path.

## 5. Gates, if (a) is chosen

- A scene: a blessed and a cursed household each put up a building of the same members and
  skill. The qualities differ from the unblessed draw by the share, and the chronicle line names
  the turn. It fails with the blessing ignored.
- The person blessing's tests are unchanged, and an old save loads with no household blessed.
- The chain, with the observer's tool tested end to end.

## 6. For the owner to decide

1. (a), (d), or another option.
2. Whether a blessing on work quality may read "the target's own" as the work it owns (ADR-0016
   §5 as written), or whether that needs an amendment.
