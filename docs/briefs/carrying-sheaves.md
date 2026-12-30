# Brief: carrying the sheaves home

Status: **chosen and built** (proposed 2026-11-30; the owner chose on 2026-11-30, "go with your
recommendations on all four briefs": option (a), `carry_kg` kept at 20 kg, sheaves left at the field
losing at the standing crop's rate once its days are up, the state saved and the farming ADR
amended; built 2026-11-30 on `claude/carrying-sheaves`, plan §9 "Carrying the sheaves home built",
ADR-0004 §8 (amended 2026-11-30), content API 243, saves 221 appended. The sheaves at home are kept
on the field record (`Field::home_kg`), not in a household store by crop, as ADR-0004 §8 records;
a load of 20 kg of sheaf holds 10 kg of emmer grain, the straw weighing as much; a load also takes
`farm.carry_load_min` = 2 minutes to load and set down, a design prior. Awaiting the chain, a node3
bench against M9 and a long run before promotion). Was: **proposed** (2026-11-30). This is plan §8
28, eighth item ("carrying the sheaves home, a
walk counted (a brief and a haul figure)"), and the "Not yet" of the 2026-11-03 slice on fields
worked by those who stayed. Nothing here is built until the owner chooses (§5): it changes every
world's farm work and adds saved state.

## 1. What there is now

- A reaped field keeps its sheaves (`Field::sheaves_kg`, saved). Threshing reads them as if they
  lay at home: "threshing is at home for every field", so nobody ever walks the harvest home.
- Reaping costs `reap_h_per_ha` = 280 h/ha, which is research 08-02 §3.2's "harvest and field
  collection", 35 days of 8 hours, for fully hoed early cereal. Threshing costs `thresh_h_per_kg`
  0.1 h/kg.
- Fields lie up to `farm.max_walk_minutes` = 30 minutes from home.
- A household's member carries `household.carry_kg` = 20 kg a load ("a load carried home on foot,
  a tuning value"). This is the figure giving up uses.

## 2. What the research says

- 08-02 §3.2: the task budgets "include routine field work, collection and initial post-harvest
  handling. They exclude cooking, milling, **distant transport**…". Carrying the crop from the
  field to the homestead is the transport the engine leaves out.
- 12-05 §2.3: a routine porter payload of **20 to 30 kg** ("a gameplay/calibration starting
  range"); §2.2: a human porter about 25 kg (Hassig, medium-low). The content's 20 kg sits at the
  bottom of that range.
- **The haul figure** (worked here, not sourced): emmer yields 900 kg/ha of grain, with as much
  straw (`straw_kg_per_kg` 1.0), so about 1,800 kg/ha of sheaves. At 20 kg a load that is 90 loads
  a hectare, each a walk there and back.
  - Field 10 minutes away: 90 × 20 minutes = **30 h/ha**, 11 % on top of reaping.
  - Field 30 minutes away: **90 h/ha**, 32 % on top of reaping.

  That is the size of the error now: a far field costs as little as a near one.

## 3. Options

- **(a) Carry the sheaves home before threshing (recommended).** A reaped field's sheaves lie at
  the field. A member of a household with sheaves there may carry a load (`carry_kg`) home,
  walked and timed as any trip, at the person's pace. The load leaves the field's `sheaves_kg` and
  joins a household store of sheaves at home (new saved state: kilograms by crop). Threshing reads
  that store. Hired reapers carry for their employer as they reap for it. Sheaves lying out lose
  what a standing crop does after its days (`standing_loss_per_day`) once rain comes, so leaving
  them costs something.
- **(b) Thresh at the field, then carry the grain and straw.** This is historically common, on a
  threshing floor by the fields, and the mass is the same. It needs a threshing place at the field
  and the straw's carriage as well, so it gains nothing over (a) while adding a place.
- **(c) Leave it.** It stays cheap and wrong by up to a third of the harvest's work for far fields.

## 4. What it changes

- Every farming household's harvest days: far fields become dearer, which is the point (10-01
  §2.3's walk to a field). Whether households now crop fewer far fields is left to them; it is not
  tuned.
- Hiring: carrying is work an employer may offer, as reaping is (bounded hiring's search,
  unchanged).
- Saves: the household's sheaves at home (an appended table or field) and the field's sheaves
  meaning "at the field". A save from before keeps every reaped field's sheaves as at home, as now,
  so nothing already reaped has to be carried.

## 5. Choices for the owner

1. **Which option?** (a) is recommended.
2. **The load:** keep `carry_kg` 20 kg, the bottom of 12-05 §2.3's 20 to 30 kg? Or 25 kg, §2.2's
   porter figure?
3. **Sheaves left at the field lose** at the standing crop's rate once its days are up? Or nothing?
4. **The saved state** (a household's sheaves at home) and an amendment recording (a) in the
   farming ADR, under the standing authority once 1 to 3 are chosen.

## 6. Tests and gates, once chosen

- **Scene:** a household reaps a field 20 minutes off. Its people walk the sheaves home in 20 kg
  loads before threshing. The hours carrying are within 10 % of the loads times the walk.
- **Scene:** the same field beside the home costs almost no carrying.
- **Fail-before:** with the carry skipped, the first scene's hours fall to the second's.
- **Save and load:** a world saved with sheaves half carried goes on alike.
- **Gates:** a node3 bench, and a long run whose dashboard keeps its population and food rows.
  Hours worked rise, and no row is graded on that.

## 7. By cart (slice B23a, written 2026-12-30)

- **Where a made cart stands at the door**, the hours a kilogram takes are the cart's: out empty,
  home with no more than it holds, loaded and unloaded by hand, over ground that takes its wheels;
  on foot where that is less. One cart gives a day's work a day. Carriers, choices, offers and wages
  read the one figure (`Population::carry_h_per_kg`).
- **A way** no cart takes is eased across the slope at 5 % (research 10-07 §2.4), a trail's tread
  wide, by the household that gains, where the hours it spares over ten years are more than its
  laying takes.
- **The sums**, by hand and not from a run: a family's 2.5 t of sheaves walked home from 8.5 minutes
  off take some 40 hours a year; by a handcart on a made way 13 to 15, and the cart costs about 6 a
  year. What is left repays about 520 m of new way in ten years, and the way there is about 600 m.
  So one family alone does not quite gain by laying the whole of it over bare ground; it gains where
  part is trail already or another's way serves it too.
- **Not yet:** the loads walked on foot still wear no ground, so no trail comes of carrying;
  neighbours do not lay a way together; an eased way does not wear out.
