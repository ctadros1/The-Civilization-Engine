# Brief: neighbours that never see each other

Status: **(a) chosen by the owner and built 2026-11-30; it does not reach worlds 2 and 5 (§7, an
open question).** First proposed 2026-11-30. This comes from backlog E, the dashboard's Moves row, which
was amber in long runs 159 and 162. Nothing here is built until the owner chooses (§5): it changes
how every world of several settlements makes contact.

## 1. What was seen

In both long runs, the dashboard's world 5 (Willowfield and Sedgemere, seed 5) had **no visits,
marriages or moves between its two settlements in fifty years**. World 2 had none in run 162. The
dashboard founds its groups not knowing of each other (`neighbours_known: false`). A temporary probe
measured each world as the dashboard founds it:

| world | hearths apart | a walk between, unworn | visits a year (long 159 / 162) |
|---|---|---|---|
| 3 | 3.09 km | 0.69 h | 236 / 435 |
| 4 | 3.09 km | 0.69 h | 892 / 831 |
| 1 | 4.49 km | 1.19 h | 230 / 106 |
| 2 | 5.79 km | 1.40 h | 4.8 / 0 |
| 5 | 6.09 km | 1.49 h | 0 / 0 |

Nothing blocks the way between them: the walk is an hour and a half on open ground. They never learn
of each other.

## 2. Why (checked against the code)

A household knows another settlement only by contact (ADR-0018 §4). Once the founders know nothing
of each other, it learns of one only by seeing it: a walk passing within `places.sight_m` = 500 m
of its hearth (`population/places.rs` `see_places`). The content calls the 500 m "a design prior":
"the research gives no distance at which a village of huts and hearth smoke is seen".

Daily walks stay within 30 to 60 minutes of home: fields, gathering, water and wood. Neighbours 6 km
apart therefore never come within 500 m of each other's hearths, and with nobody seen, nobody is
told, visited or married.

The same `sight_m` also decides which map edges a household knows as exits (`edge_in_sight`, giving
up slice 1). Changing it changes that too.

## 3. What the research says

- 13-01 §1.1 and 09-16 §1.2: places are known by contact. Nothing in the research sets how far a
  village is seen.
- A search (2026-11-30) found no measured figure for hearth smoke. One loosely sourced outdoors page
  says dense smoke from a fire marks it for "several kilometres in clear weather". Large wildfire
  plumes are seen at 16 to 32 km, but they are far bigger than a hearth's smoke and are not
  comparable. Any figure here is a design prior.
- Plausibility: two farming hamlets an hour and a half apart on open valley ground, living fifty
  years without ever knowing of each other, is not what a reader would believe (04-04 §3.1, 04-08
  §1.1: neighbouring settlements are where partners and visitors come from).
- How far apart neighbours are who do know each other (a second search, 2026-11-30; not in the
  research reports):
  - An agent-based study of the first Near Eastern villages takes its exchange neighbourhood from
    New Guinea ethnography, where most exchange is between villages one or two days' walk apart
    (*Systems* 4(2):18, 2016).
  - A study of Italy's first farmers adopts a one-hour radius, about 4 to 5 km, as an agricultural
    community's daily territory.

  Neighbours 1.5 hours apart sit well inside the distance at which villages are known and
  visited. What fails here is how they come to know of each other, not whether they would.

## 4. Options

- **(a) A settlement is seen along a sight line (recommended).** Its hearth smoke and roofs are seen
  from a walk's point within `places.smoke_sight_m` (prior: 3 km) when no ground between rises above
  the line of sight. Each settlement keeps a derived viewshed, the cells within that distance from
  which its hearth can be seen, worked out from the elevation grid when it is founded or its hearth
  moves. It is never saved; it is a pure function of the map and the hearth (ADR-0011 §4). A walk
  then checks its points against that set, a lookup per point. `sight_m` keeps its job for exits
  and for seeing homes close by.
  - Cost: one ray cast per cell within 3 km, per settlement, when the viewshed is worked out. That
    is about 440,000 cells at 8 m cells, once per settlement, plus a set lookup per walk point. It
    needs a node3 bench and a long run.
- **(b) Raise `places.sight_m` to about 3 km.** This is one content value. But a settlement would
  be "seen" through hills, and every household would come to know the map's edges far sooner, so
  giving up's exits would change too.
- **(c) Leave it.** Worlds whose founders camp more than about 5 km apart never meet. That is
  honest to the rule as it stands, and it reads as a defect.

## 5. Choices for the owner

1. **Which option?** (a) is recommended.
2. **The distance:** 3 km, a design prior with no measured source (§3)? Or a shorter, more
   cautious 2 km?
3. **Should exits stay on the 500 m sight** (`edge_in_sight`) under (a)? Recommended, so that
   giving up's exits are unchanged.
4. **An ADR-0018 §4 amendment** recording the sight line, under the standing authority once 1 to 3
   are chosen.

## 6. Tests and gates, once chosen

- **Scene:** two settlements 6 km apart on open ground. A walk to the top of the rise between them
  sees the other, and the household knows it.
- **Scene:** with a ridge between them, the same walk does not see it.
- **Fail-before:** with the viewshed check removed, the first scene fails.
- **Save and load:** a world saved after a sighting goes on alike. The viewshed is derived, so a
  load works out the same set.
- **Gates:** a node3 bench (the viewshed's cost at founding and per walk), and a long run in which
  the dashboard's worlds 2 and 5 should show visits. Nothing is graded on how many: the Moves row
  stays as it is.

Sources for §3's searches: [Smoke density (outdoors.nordling.de)](https://outdoors.nordling.de/area/smoke-density.md);
[Leave No Trace on seeing smoke](https://lnt.org/?p=35398);
[Systems of interaction between the first sedentary villages in the Near East](https://doi.org/10.3390/systems4020018);
[Neolithic Spaces, vol. 1, ch. 4](https://www.researchgate.net/publication/385171968_Neolithic_Spaces_vol_1_Social_and_Sensory_Landscapes_of_the_First_Farmers_of_Italy_Chapter_4_Methodology_and_Methods).

## 7. What the build found (2026-11-30), and the question it leaves

(a) is built as chosen (`claude/unseen-neighbours`, 9a8b9041; plan §9, "Unseen neighbours built").
It works where a walk comes within 3 km of a hearth the ground does not hide. **It does not reach
world 5, and the brief's premise was wrong about why.**

- In world 5's first year, 10,183 walks went at most 1.8 km and 2.1 km from home. The nearest any
  came to the other hearth was 4.9 km and 4.1 km, so the sight line was never even tried. World 2
  and world 1 were the same (nearest 3.3 km and 3.2 km).
- Only 19 % and 7 % of the ground within 3 km of each hearth can see its smoke, so the valley hides
  them as well.
- §2 named the cause correctly ("daily walks stay within 30 to 60 minutes of home"). §4's option (a)
  then assumed a walk would reach the rise between them, which no daily walk does. The fault is the
  brief's, not the build's.

**The question.** How do farming households come to know a settlement beyond their daily reach,
1.5 hours away, when nobody from either has met the other? This needs the owner's choice; nothing is
built.

- **(d) Longer trips that already exist go farther.** Gathering wood, wild food or stone, or
  looking for new field ground, sometimes takes a day's round trip rather than an hour. The sight
  line built here then does the rest. This needs a reason in the research for such trips and their
  frequency.
- **(e) Word from outside.** A trader, a herder or a stranger passing through tells of places. This
  needs travellers the engine does not have between unknown settlements.
- **(f) Seeking out neighbours.** A household looking for marriage partners or help, finding no one
  it knows, walks out to look. This needs a decision that does not exist today.
- **(g) Leave it.** Hamlets hidden from each other in a valley, with no reason to walk that far, may
  not meet for a long time. The dashboard's Moves row stays amber for such worlds.

No recommendation yet: each of (d) to (f) needs the research read first (13-01, 09-16, 04-04 and
04-08 on how contact between villages begins). That reading is the next step before a choice.

**The research, read 2026-11-30 (no recommendation yet).**

- 09-16 §1: "Model information as something carried, communicated, interpreted… not as an
  expanding radius around an event." Contacts should come from "daily routines", and markets and
  gatherings are "a scheduled group-contact event… an encounter between otherwise separated
  social circles" (§1.3).
- 04-04: villages are bridged by "visitors, marriage partners, traders, external kin".
- 04-08: a partner pool comes from "actual social exposure: neighboring settlements, kin
  introductions, employment, markets".
- None of them says how two groups that have never met first come to know each other.

So the research favours contact carried by people over a longer sight. It argues against (g)
being the end of it, and points to (e) and (f), carried by people on trips that have a reason.
It gives no figure for how often such trips happen.

One more option, from reading the dashboard rather than the research:

- **(h) Founders know the land they came through.** Checked and set aside.
  - This already exists as a world-creation choice: `NewWorld.neighbours_known` (ADR-0018 §6,
    M5a slice AM), "whether the founding groups know where each other camped when they arrive;
    otherwise each finds the others only by contact".
  - The dashboard sets it false for its worlds on purpose, to watch contact happen. Changing that
    would hide the question rather than answer it.
  - So the open choice is among (d) to (g).

**Research read, and a recommendation (2026-12-01; §8 29, third item; the full note with its
sources and confidence is kept with the plan's research: `first-contact-research.md`).**

- **What was found** (each from its own source; figures marked second-hand are taken from another
  paper's account):
  - Amazonian village hunters range to about 10 km, the farther the fewer; hunters make some 40-80
    hunts a year (Levi et al. 2009, *J. Appl. Ecol.* 46:804, reviewing field studies).
  - Half of the places people have ever been lie within about 18-22 km of home (Tsimane, Miner et
    al. 2014, *Proc. R. Soc. B*; Bofi-Aka 22 km, Hewlett et al. 1982, *Man* 17), and marriage
    distances match those ranges (Cavalli-Sforza and Hewlett 1982).
  - Early farmers: at Gurgy wives came from several outside communities (Rivollat et al. 2023,
    *Nature*); at Arbon Bleiche 3 most cattle were herded away from the village, within about
    15 km (Gerling et al. 2017, *PLoS ONE*). New Guinea salt and stone trips of 4-7 days, about
    twice a year (second-hand, via the 2016 *Systems* paper cited in §3).
  - No source describes how two hamlets that never met first learned of each other. Most travel
    goes to kin, who cannot explain a first meeting; trips for game and wild food can.
- **What it means in the engine** (read in the code): reach is not what stops it. `hunt` may walk
  120 minutes (about 8 km) and gathering 90, but `find_patch` always takes the best patch net of the
  walk, nearest first, and game regrows, so hunts never leave the first 2 km. Two hunters of
  different hamlets on the same patch also learn nothing of each other: places are shared only at
  the hearth.
- **Recommended: (d), moderately strongly.** Hunts spread out as real hunting does, by letting
  ground not hunted lately be worth more to a hunter (or a share of hunts made as roving loops,
  as the ore prospect walk is). Design priors: 40-80 hunts a hunter a year and a 10 km reach
  (Levi et al.); the typical distance (a spread of about 2-3 km) is an inference, not measured. A
  rough calculation, not a simulation, puts a hamlet 6 km off first seen within months to about
  five years, little changed by that spread. A probe of world 5 (how often its people hunt, how
  far, and how much game lies near home) comes first. (f) is the fallback; (e)'s travellers in
  the sources go to partners already known; the evidence argues against (g).
- **Uncertain:** hunting may matter little to temperate Neolithic farmers, for whom herding is the
  closer analogue, and the engine has no herds. Whether people of two hamlets meeting at the same
  patch should learn each other's settlement there is a further choice (it may need a new way a
  place is known, a save and wire question).
