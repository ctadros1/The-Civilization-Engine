# Brief: grades for report-only dashboard rows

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

## 5. Two more rows: Travel and Justice (added 2026-12-04)

Added for plan §8 32, tenth item. As above, the criteria are the owner's; nothing changes a
grade until the owner chooses. Both rows are gray today (`travel` and `justice` in
`dashboard.rs`).

| Row | Reading: 47107697757 | Reading: 47177094014 |
|---|---|---|
| Travel | averages a day: workshop households 37 min, farming 46, other 74, the young 12; all on foot; no waits | workshop 37, farming 43, other 44, the young 13; all on foot; no waits |
| Justice | 3,404 cases before the gathering and 300 before forums; 3,314 of them for a breach of a stubble law; 2,215 found, 65 not found, 1,112 unheard, 294 lapsed, 10 settled, 8 withdrawn; 2.5 days to closure | 2,765 and 117; 2,472 for a stubble law; 2,062 found, 110 not found, 445 unheard, 242 lapsed, 16 settled, 8 withdrawn; 1 law struck down; 2.3 days |

### Travel (12-05 §2.3)

12-05 §2.3 gives 45–90 minutes a person a day as a *sensitivity range*, "never a compulsory
allocation or hard cap", with low confidence, drawn from towns. A village's fields and water are
near, so a shorter day is expected.

- **Green:** every household group's average day lies between 15 and 180 minutes. That is twice
  as wide as 12-05's range on each side: it catches people who never leave home or who walk most
  of the day, not a village that walks less than a town.
- **Amber:** any group outside it.
- **The young, mode shares and waits stay reported.** Children's travel is not adults' (no
  source gives theirs), and no source gives a share for the others in a village.
- **Today:** green (37 to 74 minutes).

### Justice (09-07 §1.1, §2.2)

09-07 gives no rate at which villages go to law. Its one measured share (§2.2: of people with a
legal problem, 17 % approached any third party, court or not) is for modern problems, not for
breaches of a village law.

- **Claude's recommendation: keep the row gray,** and add to its words the share of cases that
  come from the one law most often broken.
- **Why:** in both runs about 97 % of the gathering's cases are breaches of a stubble law (3,314
  of 3,404, and 2,472 of 2,765). Bringing one is already weighed: each grown witness weighs their
  stance on the law and the norms they hold against the cost of reporting and their regard for
  the gleaner (`weigh_stubble_cases`), and only the keenest brings it. Whether that leaves the
  share 09-07 §1.1 leads one to expect (people ignore, avoid or negotiate first) is a question
  for a probe: breaches known (`compliance.broken`) against cases brought. Not a grade.
- **The probe (2026-12-04, scratch `claude/yield-probe`, `yield_probe --justice`; world 1 of
  long run 47177094014, its seat's polity as it stood when it emptied):** the 97 % is
  structural, not a rate of going to law. Of the village laws broken, only a stubble law's
  breach can become a case: the curfew was broken 7,739 times and the three laws refusing tips
  1,185 to 1,811 times each, with no case under any (curfews keep no sanction by the forums'
  design, §9's sixth answer; a refused tip is counted, not heard). Under the stubble law, of 277
  breaches known, 129 (47 %) were seen by someone, 69 brought (54 % of those seen, 25 % of all),
  60 left unbrought past the days a taking is remembered, and 23 found (8 % of all); a seen
  breach had 3.2 witnesses, and a case came a mean 79 days after it. That most breaches never
  reach a forum is what 09-07 §1.1 leads one to expect. So the row's words should name the share
  as the one law with a way to a case, and a grade on one law's share would grade the design,
  not the world. The five worlds' figures come with the paired dashboard runs of §8 32's
  fourteenth item, whose saves are kept from year 44.
- **If the owner wants a grade anyway:** amber when one law accounts for more than half of all
  cases in a world that passed more than one law, green otherwise. That would be amber today.


## 6. One more row: Vital rates (added 2026-12-04; plan §8 35, tenth item)

The row (built 2026-12-04, `535bd03e`) is gray. It is where a world that falls shows while
Population stays green, so a grade has a use. Readings: the room-48 paired dashboard (run
47403335895), all five worlds, fifty years.

| Measure | Today | Research |
|---|---|---|
| Life expectancy at birth | 31.7 to 34.9 years | 20–35 for early farming, 25–40 established (05-01 §2.1; "calibration search ranges", not observed limits) |
| Deaths before one, a thousand born | 159 to 215 | 150–300 (05-01 §2.1) |
| A world's worst year, share of its people dying | 6.1 to 12.1 % against a mean of 2.7 to 3.1 % | a severe famine near 4.6 % excess deaths over months (05-02 §4.4, Somalia 2010–12) |
| Mothers dead in childbirth | 9 in 1,388 births; none attended in any world | ADR-0035's revisit needs attended births: not checkable here |

- **Claude's recommendation: grade the row on the worst year only,** and keep the rest reported.
  - **Green:** in every world, the worst year's deaths are within its mean yearly deaths plus
    05-02's severe-famine excess (about 4.6 points).
  - **Amber:** any world beyond it: a year worse than the research's severe famine.
  - **Why the worst year alone:** life expectancy and infant deaths are wide calibration ranges
    that today's worlds sit inside; grading them would add a row that cannot fail for the
    reasons that matter. The worst year is what the Population row misses (a world falling from
    106 to 25 in a year stayed green).
  - **Today:** amber (world 1: 12.1 % against 3.1 % + 4.6). The other four green.
- **Not graded:** births attended and maternal deaths (no world attends a birth; only the M10
  demo can test ADR-0035's condition).
