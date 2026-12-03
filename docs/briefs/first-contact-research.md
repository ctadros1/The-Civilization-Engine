# How farming hamlets beyond daily reach first come to know each other

Research note for PROJECT_PLAN §8 list 29, item 3. It serves the owner's open choice in
`docs/briefs/unseen-neighbours.md` §7: (d) longer trips, (e) word from outsiders, (f) seeking out
neighbours, or (g) leave it. Written 2026-12-01. Research only: nothing in the repository was
changed and nothing was built.

Labels used throughout:

- **Measured**: a figure read in the source itself (or its abstract, from PubMed).
- **Secondary**: a figure as another work or a summary reports it; the original was not seen.
- **Inference**: my reasoning from the figures.
- **Opinion**: my judgement.

## Summary

- **Recommendation: (d), moderately strong.** Make the hunting trips that already exist spread
  out with distance, as ethnographic hunting does, instead of always going to the best patch
  nearest home.
- **(f) as second choice.** Use it only if (d) proves not to reach, for example in a world where
  nobody hunts.
- **(e) is the weakest.** **(g) is contradicted** by every exploration-range figure found.

Why:

1. Farmers with a daily round of 1 to 2 km still range much farther:
   - Hunting is the clearest case. Amazonian village hunting reaches a maximum of about 10 km
     from the settlement, and effort falls off with distance.
   - A model range of 40 to 80 hunts per hunter a year is used for one such people (Matsigenka).
   - Over a lifetime, villagers have visited places a median 18 to 22 km from home (Tsimane;
     village Bofi-Aka).
   - Hamlets 6 km apart sit well inside these ranges.
2. The engine already has a hunt that may walk 120 minutes (about 8 km on open ground), so the
   reach is there. What the engine lacks is the spread:
   - Its choice takes the best-value patch nearest first.
   - With game to spare near home, every hunt stays within about 2 km.
3. No source describes the first meeting of two unacquainted hamlets directly. Most travel is to
   kin, and kin cannot explain a first contact. Ranging for wild resources can, and only it needs
   no new kind of decision.

## 1. Findings

### 1.1 Ranging beyond the daily round

| What | Figure | Source | Kind | Confidence |
|---|---|---|---|---|
| Daily territory of a farming community | 1 hour, about 4 to 5 km | *Neolithic Spaces* vol. 1 ch. 4, as cited in the brief §3 | Secondary | Medium |
| Firewood | Most women collect twice a week, within 2 km | Repo 08-23 (a Nigerian project report, via a search summary) | Secondary | Low to medium |
| Reach to fields, from priors | 1.5 to 5 km one way | Repo 10-05 §"priors" | Inference (the repo's own) | Low |
| Amazonian village hunting: maximum distance | About 10 km radius | Levi et al. 2009, *J. Appl. Ecol.* 46:804–814, doi:10.1111/j.1365-2664.2009.01661.x | See below | Medium to high |
| Shape of hunting effort | Declines with distance from the settlement | Levi et al. 2009 | See below | Medium |
| Hunting frequency | 40 to 80 hunts per hunter (men 14 to 49) per year | Levi et al. 2009, Table 1 | See below | Medium |
| Hunting forays recorded | 619 forays by 56 hunters, November 2004 to December 2005 | Ohl-Schacherer et al. 2007, as cited by Levi et al. 2009 | See below | Medium |
| Hunting zones in the literature | Typically up to about 300 km² | Levi et al. 2009, citing several studies | Secondary | Medium |
| Tsimane trips that involved hunting or fishing | Averaged 30.6 km (hunting) and 31.1 km (fishing) | Miner et al. 2014, *Proc. R. Soc. B* 281:20141476, doi:10.1098/rspb.2014.1476 | Measured (interviews; read through a page extract) | Medium |
| Aka hunting and gathering areas | Lie "well within their 37 km half-range"; travelled to "regularly" | Hewlett, van de Koppel & Cavalli-Sforza 1982, *Man* 17(3):418–430 | Measured | Medium (foragers in a farming region) |
| Neolithic cattle at Arbon Bleiche 3 (Switzerland, about 3400 BC) | 8 of 25 grazed locally; 5 moved seasonally; 12 were kept mostly away all year, most within about 15 km | Gerling et al. 2017, *PLoS ONE* 12(7):e0180164, doi:10.1371/journal.pone.0180164 | Measured (strontium isotopes) | Medium to high for that site |
| New Guinea expeditions for salt or stone blades | 4 to 7 days' walk; about twice a year; about 15 people | Pétrequin & Pétrequin 1993, as cited by Ortega et al. 2016, *Systems* 4(2):18, doi:10.3390/systems4020018 | Secondary | Medium |
| New Guinea trade expeditions | 4 to 10 days' walk | Pospisil 1963, Godelier 1977 and Lemonnier 1981, as cited by Ortega et al. 2016 | Secondary | Medium |
| Ordinary foot travel | About 25 km a day | Repo 09-16 (Ramsay 1925) | Secondary | Medium |

Notes on the table:

- **Levi et al. 2009 is measured, but the figures come from different places in the paper.**
  - The 10 km figure is the paper's summary of field studies: Alvard 1997 and Smith 2008 for gun
    hunters, Ohl-Schacherer 2007 for bow hunters. The paper says the maximum is about the same
    "regardless of the state of spider monkey populations", because multi-day forays cost too
    much effort.
  - The decline of effort with distance comes from field data (Sirén 2004, Ohl-Schacherer 2007,
    Smith 2008). The paper then models that effort as a 2-D Gaussian centred on each settlement.
  - The 40 to 80 hunts a year is the paper's parameter range, worked out from those data.
- **Arbon Bleiche 3 is an early-farming herding analogue.** The engine has no herds.

**Reading (inference).**

- The daily round of 1 to 2 km is not the whole of a farming household's range.
  - Horticulturalists hunt over several kilometres, dozens of times a year per man.
  - Neolithic herds were taken up to about 15 km.
  - Salt and stone were fetched on trips of several days.
- Of these, only hunting is both frequent and already in the engine.
- Hunting reaches 6 km routinely, and it reaches 10 km at the far end.

### 1.2 How neighbouring groups first come to know each other

No source found describes the moment two unacquainted farming hamlets first learned of each
other. What exists is evidence about what drives people's travel and how far it reaches.

1. **Lifetime exploration ranges are tens of kilometres, and the chance of having visited a place
   decays exponentially with distance.**
   - The probability of having visited a place at distance x is p = e^(−x/k). The half-range is
     0.693k. Across all Aka pooled, k = 43 km and the half-range is 30 km. Village-dwelling
     Bofi-Aka had a half-range of 22 km (men and women alike).
     - Source: Hewlett et al. 1982, *Man* 17(3), read from the PDF. Measured. High confidence
       for that population.
   - Tsimane forager-horticulturalists (Bolivia) had lifetime half-ranges of 18.3 km (women) and
     22.1 km (men). Exploration ranges were 20.4 km and 25.1 km.
     - Source: Miner et al. 2014. Measured. Medium confidence; it is modern and includes trips
       to a market town.
   - **Inference.** With k = 26 to 32 km (half-range 18 to 22 km), a person has a 79 to 83 %
     chance of having been, over a lifetime, to a place 6 km away. In a hamlet of several
     households, someone will all but certainly have been there.
2. **Mating distance tracks exploration range.**
   - "The average distance between birthplaces of mates is very similar to the mean exploration
     range."
     - Source: Cavalli-Sforza & Hewlett 1982, *Ann. Hum. Genet.* 46(3):257–270,
       doi:10.1111/j.1469-1809.1982.tb00717.x, from the PubMed abstract. Measured. High
       confidence for the principle.
   - The older "neighbourhood knowledge" theory was the same idea: one marries among the places
     one knows.
     - Sources: Boyce, Küchemann & Harrison 1967, *Ann. Hum. Genet.* 30(4):335–338; Fix 1974 on
       the Semai, swidden horticulturalists, *Ann. Hum. Genet.* 37(3):327–332. Both verified as
       titles only; their figures were not seen.
3. **What the travel is for (measured).**
   - **Aka.** "Visit family" was the main reason: 0.81 of visits at Bagandou and 0.45 at N'Dele.
     "Hunting-gathering" came next: 0.13 and 0.19. Dances, trade, bride service, porterage and a
     "walk around/look" category (*tambula*) were also listed. The values of the smaller rows are
     unreadable in the scanned table.
   - **Tsimane.** For women and men respectively:
     - visiting relatives, 67.6 % and 43.6 % of reported visits;
     - drinking parties, 49.8 % and 57.9 %;
     - parties, 47.8 % and 46.6 %;
     - fishing, 27.9 % and 36.3 %;
     - hunting, 28.4 % (men only).
   - Visits could have several reasons. Adolescent men travelled 5.26 km more a year and visited
     3.67 more communities a year than adolescent women. The authors tie this to mate search.
4. **Feasts and gatherings bring otherwise separate circles together, but among people already
   linked.**
   - Yanomamö villages visit allies in the dry season "to feast, trade and politic". Feasts build
     ties between villages not linked by marriage. Source: course and ethnographic summaries via
     search. Low to medium confidence.
   - The Maring kaiko feast mobilised neighbouring allies (Rappaport 1968, via summaries).
   - Repo 09-16 §1.3 calls a gathering "an encounter between otherwise separated social circles".
5. **Exchange in the early Near East passed between neighbours.**
   - Renfrew's down-the-line model has each community keep part of the obsidian it receives and
     pass the rest on. Within about 240 to 320 km of a source, about 80 % of chipped stone was
     obsidian.
     - Source: Renfrew, Dixon & Cann 1966, *PPS* 32, via a summary. Secondary. Low to medium
       confidence.
   - That chain assumes neighbours already in contact. It does not say how contact began.
6. **New Guinea highlands.**
   - Valleys were linked "through marriage, ritual, travel, and trade long before 'first
     contact'". Source: *Papuan Borderlands*, University of Michigan Press, publisher's blurb.
   - A summary of the 1930s patrols says people knew of the tribes in the neighbouring valleys.
     Source: a weak secondary web page.
   - Low to medium confidence. It fits the picture that one's neighbours are known and distant
     groups are known through them.

**Reading (inference).**

- The ethnography gives three ways a place becomes known. In order of how much travel each drives:
  1. visiting kin;
  2. ranging for wild resources (hunting, fishing, gathering);
  3. gatherings, trade and wandering.
- Kin visits and gatherings presuppose an existing link, so they cannot explain a first contact.
  Ranging for resources and simply walking around can.
- Strangers passing through (option (e)) appear as traders' expeditions of 4 to 10 days. Those
  walk to partners who are already known, through other groups' land.

### 1.3 Marriage and exchange catchments

| What | Figure | Source | Kind | Confidence |
|---|---|---|---|---|
| New Guinea exchange neighbourhood | "Most transactions take place between villages… one or two days walking"; the model uses 50 km as its neighbourhood and 180 km as the maximum trip | Ortega et al. 2016, citing Pétrequin & Pétrequin 1993 | Secondary | Medium |
| Mating distance compared with exploration range | About equal (Aka) | Cavalli-Sforza & Hewlett 1982 | Measured | High |
| Population density and marriage distance | Lower density, greater marriage distance (a study of foragers and horticulturalists) | Ember & Ember textbook (Pearson), unnamed study | Secondary | Low |
| !Kung, foragers, for scale | Spouses lived on average 65 km apart before marriage | Same textbook | Secondary | Low |
| Neolithic Gurgy, France, about 4850–4500 BC | Patrilocal; adult women non-local by strontium; the incoming women were not related to each other, so they came from a network of nearby communities | Rivollat et al. 2023, *Nature*, doi:10.1038/s41586-023-06350-8 (via PMC10432279 and the MPG press release) | See below | Medium to high |
| LBK cemeteries | More non-local strontium among women than men, read as patrilocality | Bentley et al. 2012 (PMC3386065), via search | Secondary | Medium |
| Size of a mating network | Wobst's simulated minimum equilibrium sizes were 79 to 332 people, against the often-quoted about 500 | Wobst 1974, *Am. Antiquity* 39:147–178, as summarised by JASSS 20(4):9 (2017) | Secondary | Medium |
| A market catchment in historical China (not early farming) | Market centres 7.79 km apart | Repo 10-01 (Skinner) | Secondary | Medium regionally, low elsewhere |

Notes on the table:

- **Gurgy.** That the women were non-local is measured. The distance they came from was not given
  in what I saw.
- **Wobst** studied foragers, but the arithmetic carries over to farmers.

**Reading (inference).**

- A hamlet of a few dozen people cannot keep marrying within itself.
  - A mating network of about 80 to 500 people means several hamlets.
  - Early-farming genetics (Gurgy) shows wives drawn from several outside communities.
- At farming densities that network spans kilometres to tens of kilometres, which is the same as
  the exploration ranges in §1.2.
- Hamlets 4.5 to 6 km apart are well inside one marriage and exchange catchment by every figure
  found. The brief's §3 reading stands.

## 2. Which option the evidence supports

| Option | Support | Why |
|---|---|---|
| **(d) Longer trips that exist go farther** | **Best; moderately strong** | See below |
| (f) Seeking out neighbours | Second; moderate as a motive, weak as a first-contact mechanism | See below |
| (e) Word from outsiders | Weakest for this case | See below |
| (g) Leave it | Contradicted | See below |

- **(d) Longer trips that exist go farther.**
  - Measured ethnography has farmers' hunting reaching about 10 km, dozens of times a year per
    hunter, with effort falling off with distance. It is the second most common reason for
    travel among the Aka and among Tsimane men.
  - It explains a *first* contact without any prior link.
  - The engine already has the trip (`hunt`, with a 120-minute walk), the sight line (option (a),
    built) and word at the hearth.
- **(f) Seeking out neighbours.**
  - Partner search and kin visits are the largest drivers of travel (Tsimane adolescents; Aka
    family visits), and mating range tracks exploration range.
  - But that travel goes to places people already know. A walk to look for unknown people has
    only the Aka "walk around/look" row as evidence, and no frequency.
  - It also needs a new decision, which is a bigger build than (d).
- **(e) Word from outsiders.**
  - Travellers in the sources (traders, salt and stone expeditions) go to known partners along
    chains of neighbours, and they are rare: about twice a year in the New Guinea case.
  - The engine has no such travellers between unknown settlements. They would be a new kind of
    agent or trip, and they would still need a route someone already knows.
- **(g) Leave it.**
  - Lifetime exploration half-ranges of 18 to 37 km put 6 km neighbours within reach with about
    80 % odds for each person.
  - Fifty years without contact is not plausible, as the brief already judged. It might hold only
    where neither group ranges at all, which no source describes for farmers.

**How strong (opinion).**

- The case against (g) is strong.
- The case for (d) over (f) is moderate. It rests on two things:
  - hunting being the frequent, already-modelled trip that needs no prior link;
  - (d) being cheaper.
- It does not rest on any source that saw a first meeting happen on a hunt. No such source was
  found.
- The Neolithic European record weighs against hunting being large for farmers there. Wild
  animals were often a small part of the bones in LBK sites, by my recollection; I did not check
  this in this pass.
- For the engine's temperate-valley early farmers, (d) by hunting is therefore an analogue from
  horticulturalists, and herding (Arbon, up to about 15 km) is the stronger European parallel. The
  engine has no herds.

## 3. What the engine would need for (d), with (f) as fallback

### 3.1 Trip kinds that exist today

These are read from `content/core/activity/*.toml` and `civ-agents/src/params.rs` `Behavior`.

| Activity (behaviour) | `max_walk_minutes` |
|---|---|
| `hunt`, `hunt_with_spear` (Gather, resource `game`, ages 15 to 60, 2 to 6 h, daylight) | 120 |
| `visit` (to known settlements), `fetch` (to a seller known by report), `walk_owed_goods`, `go_with_band` | 120 |
| `gather_plants`, `gather_flint`, `gather_ore`, `gather_bog_ore` | 90 |
| `gather_stone`, `quarry_stone`, `dig_clay`, `dig_flint`, `dig_ore`, `dig_coal`, `fish`, `glean`, `pick_*` | 60 |
| `gather_wood`, `fetch_water`, `cut_rods`, `cut_reeds`, `cut_poles`, `carry_grain_to_mill` | 45 |
| Field work and most building work | 30 |

The brief's world 5 walk was 6.09 km in 1.49 h, about 4.1 km/h. At that pace a 120-minute hunt
reaches about 8 km and a 90-minute gathering trip about 6 km. **The reach already covers the
neighbour. What keeps trips short is how a place is chosen.**

### 3.2 Why every walk stays within about 2 km

This comes from reading `population.rs` `find_patch` (around line 5683) and `decide.rs` (around
line 1372).

- **How a patch is chosen.** For a Gather activity the household scores each place, nearest
  first. The score is the expected kg per hour, weighed by the share of the session spent working
  rather than walking: rate × h / (h + 2·walk/60).
  - It takes the best-scoring place.
  - It stops searching once even the best rate seen anywhere, that far off, could not win.
- **Game near home is never exhausted, so no hunt has reason to go farther.**
  - Game regrows logistically toward its habitat's capacity (`civ-land` `lib.rs`).
  - At hamlet scale the near places keep their game.
  - The choice is deterministic, so no hunt goes past the nearest good place.
- **Digging can reach unknown ground; hunting cannot.**
  - A household short of a tool's raw material, and knowing no deposit of it, may take a
    `ProspectWalk`: out, across fresh ground and home (M11d, `deposits::Prospect`).
  - That is the one existing walk that goes out to look over ground nobody knows.
- **Meeting outsiders in the field teaches nothing.**
  - `share_places` runs only from `ties.rs` at the hearth.
  - Two hunters from different hamlets working the same block learn nothing of each other.
  - This is so although the content says "someone from elsewhere always says where they are
    from" and the household already records "days people of another settlement worked the same
    place" (`use_half_life_days`, content API 59).

### 3.3 What (d) needs (design priors, with their sources)

**Step 0: probe before building.** In world 5, count hunts and gathering trips by activity:
each walk's farthest point from home, and game stock against capacity in the blocks hunted. This
shows whether hunting happens at all in these worlds, and whether the near game is untouched.
Nothing here is known yet.

**Step 0 measured (2026-12-03, plan §8 30, second item).** A five-year dashboard (seeds 1 to 5,
1024² cells) was run with a scratch probe (`claude/hunts-probe`, never merged). The probe counted
each gathering step by activity and its distance from home, and game stock against capacity.

- **World 5 hunts, but near home.** There were 281 spear hunts (1,671 hours, 20 animals). The mean
  hunt was 911 m from home and the farthest 2,580 m; 5 hunts went beyond 2 km. Game in the patches
  hunted stood at 84 % of capacity, and at 96 % everywhere: the near game is barely touched.
  Plant gathering, fishing and reed cutting reach 2.4 to 2.9 km. Nothing came near the other
  hearth, 6.1 km away.
- **Where game thins, hunts already range out.** World 2 made 5,139 hunts, and 3,154 of them went
  beyond 2 km; the farthest reached 7.0 km. Its hunted patches held 45 % of capacity, and 60 %
  overall. World 1 reached 3.7 km and world 3 reached 3.6 km.

So walks that could meet a neighbour already exist, wherever game near home runs short. World 5's
problem is that its game never runs short. For (d), this favours option A of §3.3 (fresh ground is
worth more to a hunter, so hunts rotate outward) over a fixed share of roving hunts. Even so, world 5's
hunting is light enough that rotation alone may not carry hunters 6 km. The owner's choice stands.


**(d1) Hunts spread with distance.** Two ways, both pure functions of state and the seeded RNG:

- **Option A (preferred, opinion): fresh ground is worth more to a hunter.**
  - A hunter's value for a block discounts game in ground hunted recently. Hunted game grows wary
    and scarce near villages (the depletion near settlements reported in the Amazon literature
    above).
  - Hunts then rotate outward, as Hames's "hunting zone rotation" (1980; title only, via search)
    describes.
  - This is closest to "the engine authors the vocabulary, not the plot".
- **Option B: a share of hunts are roving.**
  - They walk a loop out to a point and home, hunting along the way, reusing the `ProspectWalk`
    shape.
  - The point's distance is drawn from a Rayleigh distribution with σ (the 2-D Gaussian of Levi
    et al.), capped by the hunt's 120 minutes. Its bearing is drawn too, perhaps weighted toward
    ground not walked lately.

Priors for either:

| Prior | Value | Basis |
|---|---|---|
| Hunts per hunter a year | 40 to 80 | Levi et al. 2009, a model parameter fitted to Matsigenka data. Engine hamlets may hunt far less (an inference about European farmers); step 0 tells |
| Farthest a hunt goes | About 10 km at most | Levi et al. 2009, citing Amazonian field studies. The engine's 120-minute cap (about 8 km) is close enough |
| Spread of hunting distance | σ = 2 to 3 km (a prior range of 1.5 to 3.5) | Inference. The sources give the Gaussian shape and the 10 km maximum, not σ. With σ = 2 to 3 km, 10 km lies 3 to 5 σ out |
| Who hunts | Adults 15 to 60, as the content has it; in the sources mostly men 14 to 49 | Levi et al. 2009; Hewlett et al. 1982 (Aka men twice as mobile as women) |

**What that would give (an illustrative calculation, not a simulation).**

The setup:

- Straight out-and-back hunts.
- Farthest point drawn from Rayleigh(σ), capped at 9 km, at a random bearing.
- The other hearth seen if the walk comes within 500 m.
- Within 3 km, seen with probability v = 0.07 to 0.19: the share of ground within 3 km that sees
  the smoke, from the brief §7.
- 200 to 800 hunts a hamlet a year (5 hunters × 40 to 10 × 80).
- The script is
  `/tmp/claude-0/-home-user/bd5ef89e-7e5f-5d80-b6eb-89b55275d9a4/scratchpad/w2/calc/reach.py`.

Mean years to the first sighting:

| Neighbour at | σ = 1.5 km | σ = 2.0 km | σ = 2.5 km | σ = 3.0 km |
|---|---|---|---|---|
| 6.0 km (world 5) | 0.5 to 4.8 | 0.15 to 1.5 | 0.1 to 0.75 | 0.06 to 0.5 |
| 4.5 km (world 1) | 0.06 to 0.6 | 0.04 to 0.33 | 0.03 to 0.24 | 0.03 to 0.19 |

**Inference.**

- Any spread in line with the ethnography makes 6 km neighbours known within months to a few
  years.
- The result is not sensitive to the exact σ, so the prior need not be precise.
- Real walks follow terrain, and the valley hides more than this simple model does, so the times
  are a lower bound.
- Even at 10 times longer, the times stay well inside a 50-year run.

**(d2) Meeting in the field teaches where someone is from (optional, small).**

- When people of different settlements work the same block on the same day (already recorded for
  claims, content API 59), each learns the other's settlement by `PlaceHow::Told`, or a new
  `Met` value.
- It follows the content's own rule, "someone from elsewhere always says where they are from".
- It also matches the ethnographic picture of hunting overlap: Tsimane trips that combine visiting
  with hunting, and Amazonian hunting zones that overlap when settlements are under about 20 km
  apart (Levi et al. 2009: "<20 km apart… contiguous regions of local extinction").
- Adding a `PlaceHow` value is a save and wire question for the owner, which is why I note it here.

**Gates (opinion, matching the brief §6).**

- A scene: two hamlets 6 km apart with game near home. With (d1), a hunt sees the other within a
  bounded number of seeded years. Without it, it does not (the fail-before).
- A save and load mid-hunt.
- A node3 bench, because the patch search now looks farther.
- A long run in which worlds 2 and 5 show visits.

### 3.4 If (f) is chosen instead, or as a fallback

- **The hook exists.**
  - `Population::seeks_elsewhere`: an unpartnered adult of seeking age who looked for a partner at
    home within `seek_days` = 180 and found nobody.
  - It only raises the worth of visits to *known* settlements (`places.w_seek` = 6).
- **What (f) would add.** When `seeks_elsewhere` holds and `visit_options` is empty, offer a
  daylight exploratory walk in the `ProspectWalk` shape:
  - out up to the visit's 120 minutes, across and home;
  - worth `w_seek` scaled by the chance such a walk finds someone, falling as the ground nearby
    is walked without result, as the prospect walk's `fresh` does.
- **Priors.**
  - Who: mostly adolescents and young adults. Tsimane adolescent men visited 3.67 more
    communities a year than women of the same age.
  - How far: up to the visit's 120 minutes.
  - How often: no source gives a figure. A design prior would have to be set, for example a
    few walks a year while seeking.
- **Weakness.** It adds a decision the research does not quantify, and it models travel to the
  unknown, which the sources do not document.

### 3.5 How far a hearth's smoke is seen (research gap, read 2026-12-03)

The unseen-neighbours build set `smoke_sight_m = 3000` and `smoke_height_m = 10` as design priors
with no source. A search found no measurement of a domestic hearth's smoke seen by eye. Two
bounds exist:

- **Below the prior:** ground smoke detectors 1–2 km from fires saw large fires (50–600 ha) on
  most occasions, but only 30 % of fires of 1 ha or smaller. Small sources are hard to see even
  at that range. These are instruments and wildfires, not eyes and hearths.
- **Far above it:** deliberate signal smoke, made dense and lit on heights, is reported seen 20–50
  miles (30–80 km) on the North American Plains. Those figures are secondary and unmeasured. Terrain and
  the earth's curve set the limit.

A household's cooking fire is far smaller than either, and its smoke disperses near the ground.
A few kilometres on open ground, and less in a valley, stays the honest reading. The priors are
kept as NUDGEs. A source that measures smoke from small fires seen by eye would replace them.

## 4. What remains uncertain

- **No direct evidence for the first meeting.** No source records how two unacquainted farming
  hamlets first learned of each other. The recommendation rests on exploration ranges and the
  reasons people give for travel, not on observed first contacts.
- **Hunting may matter little for European farmers.** It may be a small activity for temperate
  Neolithic farmers, so the Amazonian 40 to 80 hunts a year may be far too high for the engine's
  people. Whether hunting happens at all in worlds 2 and 5 is unknown until step 0's probe.
  Herding, the better European analogue at up to about 15 km (Arbon), is not in the engine.
- **The figures that set σ are not measured.** The Gaussian shape and the about 10 km maximum
  are; σ itself is not. The Levi et al. supplement, not read, holds the fitted values.
- **Several figures are secondary, from abstracts or search summaries:**
  - the Tsimane numbers (read from a page extract);
  - the Renfrew supply zone (a summary);
  - the New Guinea expedition frequencies (via Ortega et al.);
  - Wobst (via JASSS);
  - the Ember textbook claims.
  The Aka table of reasons is partly unreadable in the scan, so only the clear rows are used.
- **Not found, with only titles verified:**
  - Fix 1974 (Semai marriage distances) and Boyce et al. 1967;
  - English parish marriage-distance studies (Perry 1969; Jeffries et al. 1976, *J. Biosoc.
    Sci.* 8:155–160, doi:10.1017/S0021932000010592);
  - Hughes 1977, *New Guinea Stone Age Trade*;
  - Burton 1984 on Wahgi axe-quarry expeditions.
  No figures from these are used.
- **The calculation in §3.3 is crude.** It uses straight walks and treats visibility per hunt, not
  per point. It shows the order of magnitude only.

## Sources

Added 2026-12-03 for §3.5: [Smoke signal (Wikipedia)](https://en.wikipedia.org/wiki/Smoke_signal);
[How do you send a smoke signal? (HowStuffWorks)](https://adventure.howstuffworks.com/survival/wilderness/how-to-send-smoke-signal.htm);
[Fires and plumes (ESA GDA knowledge hub)](https://knowledge-hub-gda.esa.int/eo_capability/fires-and-plumes/);
[Lidar smoke identification for early forest-fire detection (US patent text)](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7164468).

Read in the source itself or its abstract:

- Levi T., Shepard G. H., Ohl-Schacherer J., Peres C. A., Yu D. W. 2009. Modelling the long-term
  sustainability of indigenous hunting in Manu National Park, Peru. *J. Appl. Ecol.* 46:804–814.
  doi:10.1111/j.1365-2664.2009.01661.x
  ([PDF](https://osu-wams-blogs-uploads.s3.amazonaws.com/blogs.dir/4322/files/2021/03/Levietal2009_JAE_Manu-Spatial-Hunting.pdf))
- Hewlett B. S., van de Koppel J. M. H., Cavalli-Sforza L. L. 1982. Exploration ranges of Aka
  Pygmies of the Central African Republic. *Man* 17(3):418–430
  ([PDF](https://anthro.vancouver.wsu.edu/documents/776/Hewlett-ExplorationRangesAka-1982.pdf))
- Cavalli-Sforza L. L., Hewlett B. 1982. Exploration and mating range in African Pygmies. *Ann.
  Hum. Genet.* 46(3):257–270. doi:10.1111/j.1469-1809.1982.tb00717.x (PubMed abstract, PMID
  7125597)
- Miner E. J., Gurven M., Kaplan H., Gaulin S. J. C. 2014. Sex difference in travel is
  concentrated in adolescence and tracks reproductive interests. *Proc. R. Soc. B*
  281:20141476. doi:10.1098/rspb.2014.1476 ([PMC4213637](https://pmc.ncbi.nlm.nih.gov/articles/PMC4213637))
- Gerling C. et al. 2017. High-resolution isotopic evidence of specialised cattle herding in the
  European Neolithic. *PLoS ONE* 12(7):e0180164. doi:10.1371/journal.pone.0180164
  ([PMC5528262](https://pmc.ncbi.nlm.nih.gov/articles/PMC5528262))
- Ortega D., Ibáñez J. J., Campos D., Khalidi L., Méndez V., Teira L. 2016. Systems of
  interaction between the first sedentary villages in the Near East exposed using agent-based
  modelling of obsidian exchange. *Systems* 4(2):18. doi:10.3390/systems4020018
- Rivollat M. et al. 2023. Extensive pedigrees reveal the social organization of a Neolithic
  community. *Nature*. doi:10.1038/s41586-023-06350-8
  ([PMC10432279](https://pmc.ncbi.nlm.nih.gov/articles/PMC10432279))

Verified as titles or by search summary only:

- Boyce A. J., Küchemann C. F., Harrison G. A. 1967. Neighbourhood knowledge and the distribution
  of marriage distances. *Ann. Hum. Genet.* 30(4):335–338. doi:10.1111/j.1469-1809.1967.tb00035.x
- Fix A. G. 1974. Neighbourhood knowledge and marriage distance: the Semai case. *Ann. Hum.
  Genet.* 37(3):327–332. doi:10.1111/j.1469-1809.1974.tb01839.x
- Swedlund A. C. 1972. Observations on the concept of neighbourhood knowledge and the
  distribution of marriage distances. *Ann. Hum. Genet.* 35(3):327–330 (PMID 4220380)
- Wobst H. M. 1974. Boundary conditions for Paleolithic social systems. *Am. Antiquity*
  39:147–178, as summarised in [JASSS 20(4):9](https://www.jasss.org/20/4/9.html)
- Renfrew C., Dixon J. E., Cann J. R. 1966. Obsidian and early cultural contact in the Near East.
  *PPS* 32, via the
  [EBSCO research starter](https://ebsco.com/research-starters/history/renfrew-dixon-and-cann-reconstruct-ancient-near-eastern-trade-routes)
- Nurse G. T. 1981. Marital migration and gene flow on the mainland of New Guinea. *J. Biosoc.
  Sci.* 13(3):357–362. doi:10.1017/S0021932000013559
- Anthony D. W. 1990. Migration in archeology: the baby and the bathwater. *Am. Anthropol.*
  92(4):895–914. doi:10.1525/aa.1990.92.4.02a00030. It is cited only as a lead on scouting before
  migration; its content was not seen.
- *Papuan Borderlands* (University of Michigan Press), [publisher's page](https://press.umich.edu/Books/P/Papuan-Borderlands)
- Ember & Ember, Exogamy and Endogamy, [Pearson textbook section](https://revelpreview.pearson.com/epubs/pearson_ember/OPS/xhtml/ch19_sec_20.xhtml)
- Yanomamö dry-season visiting, [talkbank case study](https://talkbank.org/psyling/tutorial/tutor/case_studies/yanomamo/soc_dist.html)

Repository reports used:

- 04-04 social networks; 04-08 life course;
- 05-06 migration (exploratory travel);
- 08-23 household fuel;
- 09-16 information flow (foot travel 25 km a day; gatherings);
- 10-01 site selection (Skinner market spacing); 10-05 land use;
- 13-01 diplomacy §1.1;
- the brief's own §3 sources.
