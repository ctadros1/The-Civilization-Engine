# Brief: grades for three report-only dashboard rows

Status: **proposed** (2026-12-04). Written by Claude under standing owner authority. The rows'
criteria are the owner's, so nothing here changes a grade until the owner chooses. Source: plan
§8 31, third item: "grades proposed for 'Floods and storms', 'Harvest margins' and 'Land',
whose criteria are the owner's".

## 1. What the three rows show now

All three are gray: reported, never graded (`civ-host/src/dashboard.rs`: `floods`, `margins`,
`land`). The readings below come from the two long runs that reached the dashboard:
47107697757 on `d02aa0c3` and 47177094014 on `48a8e6ce`. Each lived five worlds for about fifty
years.

| Row | Reading (both runs) |
|---|---|
| Floods and storms | 1,275 flood episodes (33,190 high waters); 54,203 to 62,568 buildings inundated; **0 fields lost**; 7,079 to 17,022 kg spoiled; 63 or 64 storm episodes (702 to 739 damages) |
| Harvest margins | per world, 391 to 1,541 sessions of reaping hired; 3,923 to 9,758 kg gleaned, 47 % to 76 % of it by those who could earn the harvest wage (of the eight worlds the log shows whole); 69 to 123 t of fuel sold; one or two stubble laws passed |
| Land | footprint densities 9 to 91 people a hectare; one settlement of 6 people on a 20.2 ha footprint (0.3 a hectare); 0 kcal paid for ground; plans reserving ground, none given out |

Two things found while reading:

- **The floods row cites the wrong report.** Its source reads "research 12-05 §2", which is urban
  mobility. The hazards report is 03-07 (`research/03-world/07-natural-hazards.md`). This is a
  slip in the row's words, fixed with this brief: the row now cites 03-07 §2 and §4.
- **No field was lost to a flood in either run.** Across 1,275 episodes over ten world-lives,
  no field was lost. A field is lost after five days under water (`submerged_days >= 5`), so
  floods in these worlds never lie on a field that long. 03-07 §4 holds that "local agricultural
  devastation can coexist with modest regional averages". Zero in every world is a reading worth
  a probe of its own, whatever grade is chosen. It is recorded as a question, not acted on.

## 2. Proposed grades

Each row keeps its words; only the colour changes. Gray stays for a run with nothing to grade.

### Floods and storms (03-07 §2.1, §2.3, §4)

- **Green:** flood episodes happened, and at least one world lost a field or spoiled stores to
  them.
- **Amber:** at least 50 flood episodes across the worlds, with no field lost and nothing
  spoiled anywhere. That would be floods without the agricultural loss 03-07 §4 expects. Also
  amber if any of the observer's high waters or storm damages were counted (the fix of
  2026-12-03 keeps them out; amber would catch a regression).
- **Gray:** no flood episode in any world.
- **Today:** green (spoilage is non-zero), with the zero fields lost noted in its words.

### Harvest margins (08-22 §1, §3; 08-10 §1.3)

08-22 §3 puts gleanable grain at 2–3 % of the crop (design prior 2 %). The row does not carry
the harvest, so a share cannot be read from it today.

- **First, a reporting change:** add each world's harvest to the row, and print gleaned grain as
  a share of it.
- **Green:** every world's gleaned share lies between 0.5 % and 5 % of its harvest. That is
  08-22's 2–3 %, widened for a small sample and for gleaning that stops when nobody needs it.
- **Amber:** any world outside that range, or a world with a harvest and no gleaning at all.
- **Hired reaping and fuel stay reported**, with no grade: no source gives a share to hold them
  to.

### Land (10-08 §1.1)

10-08 §1.1: "dispersed agricultural communities with only a few residents per hectare; villages
with tens; compact preindustrial settlements and districts with hundreds".

- **Green:** every settlement standing at the end has a footprint density between 1 and 1,000
  people a hectare.
- **Amber:** any settlement outside that range. On today's readings that is the settlement of
  6 people on 20.2 ha: a footprint left behind by a settlement that shrank, which the row
  should name.
- **Ground paid for and plans' shares stay reported**: ADR-0030 §7 says "measured, never set".

## 3. Options for the owner

1. **Adopt the three proposals as written** (Claude's recommendation). They are small code
   changes in `dashboard.rs`, with tests; there is no save or wire change. The harvest-margins
   reporting change comes first.
2. **Adopt some, keep others gray.** Land's density band rests on the widest range the research
   gives, so it is the safest. Harvest margins' band rests on one parish estimate (08-22 §3
   says so), so it is the weakest.
3. **Keep all three gray.** Then only the citation fix and the question about fields lost
   stand.

## 4. What is done without waiting

- The floods row cites 03-07 §2 and §4 instead of 12-05 §2.
- The zero fields lost is recorded in §8 as a probe to run: why no flood lies five days on a
  field in any lived world.
