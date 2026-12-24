# B20, B25, B12 and L08, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (40163a77): a reader for each slice
and a sceptic for each reader. Nothing was built or run. It goes on from mill-and-scale-prep.md;
where they differ, this page is the later reading, and in each piece the sceptic's verdict stands
over the reader's. Hours, sizes and seconds are arithmetic from content files and small bench worlds
unless it says otherwise. Line numbers will move as B17, L01 and B06 land.

## B20. A second crop, flax and beasts

### State

Partly. The spec as written would not work if built literally, because a household's farming treats
  every field it has as emmer. That fix is startable now and changes no world. After it, the pulse,
  the beasts and founding need nothing from B05. Only flax and wool do, since nothing wants fibre
  until B05. Split B20 into six pieces: crops plural; pulse and rotation; beasts; founding; flax;
  wool and linen after B05.

### The choice, as the reader put it

How to keep beasts. (A) A count per household in its existing `stores`, under a new good use
  `beast`, with a yearly grazing limit per settlement. (B) A new saved list on Household. (C) Herds
  with ages and sexes, on the map. I recommend A. Tools and pots are already counts in `stores`,
  which is saved by good id, inherited, moved, shared at a split and booked in flows, so A needs no
  save field and no ward class; a new GoodUse makes the compiler list every place that must decide
  about beasts. B costs a save field and a rule in each of those paths for the same behaviour. C is
  the deepen-later version, and the counts in A can seed it. Second, for the owner (the spec lists
  it at :804): how many beasts bands bring. (1) Few and uneven: most families 0-1 cattle and 0-4
  sheep or goats, some none. (2) The spec's full 0-3 and 0-10 for every family. (3) Either, with the
  545 days of provisions cut. I recommend 1 with provisions left alone, declared as a double count
  and logged as one NUDGE, because the provisions already stand for the herds
  (early_farmers.toml:172-174) and cutting them in the same change would hide which one moved
  hunger.

### The sceptic's verdict, which stands

Keep option A, counts in the household's stores, but not for the reason given and not as cheaply as
  claimed. The compiler will not find the places. A needs its own rules in moving, keeping, pricing
  and killing, and 'last year' on the pages would need a saved field or an estimate. It is still
  cheaper than B, whose new field would need rules in the same places plus saving, inheriting and
  splitting, and C is too fine for now.
I would change five things.
1. Kill whole animals, and count only the meat a family can eat or dry before it rots.
2. Give beasts a worth, and let them walk when a family moves.
3. Give grazing a winter, and step each household's beasts on its own review day, not every
  household every midnight.
4. Do not promise that per-household counts will pull ploughs. At places of 2,000 there is well
  under one ox a family, so B09 needs beasts lent within the place from its first version.
5. Let the pulse replace a fixed share of the grain a family plans, on ground it already crops. On
  rested ground it runs the soil down compared with rest, and on top of a full grain plan it is
  either never sown or free extra food.
On founding, I agree with few and uneven beasts and one NUDGE. I would also cut provisions by the
  food value of the beasts brought, in the same declared change. The content says that part of the
  provisions stands for the herds, so leaving both knowingly keeps a double count. One pair can
  still separate them if a third run has beasts without the cut. If the owner wants only one change
  at a time, the scout's order is acceptable. In either case say whether later newcomers bring
  beasts too, because the same function serves them.
The order of work should be: step 1 (exact) now; then the crop on harvest records, with the
  threshing seed rule; then the pulse as part of the grain need; then beasts with the moving,
  pricing and whole-kill rules in the same landing; then founding. Flax and wool wait for B05 and
  for an agreed cost of by-products.

### Refuted: do not build from these claims

- **Claim:** Decision A: 'a new GoodUse makes the compiler list every place that must decide about
  beasts.' **In the code:** False, and it is the main argument for A. I found only about five
  matches on a good's purpose that the compiler can break, besides the name and word tables:
  decide.rs:1502, market.rs:262, population.rs:6578 and :6587, civ-content/src/good.rs:766 (I did
  not check whether that last one has a fall-through arm). There are 107 lines of `purpose ==` or
  `purpose !=` in the kernel's src folders (grep; some are in unit tests). Each will compile and
  silently treat a beast as 'not food, not material, not fuel'. Examples: person.rs:1557 stock_kcal,
  giving_up.rs:2206 in_hand, life.rs:1898 the share at a split, and market.rs:876-976 keep and want.
  The brief needs its own list of those places.
- **Claim:** Decision A: counts in `stores` are 'moved ... inherited, shared at a split' with no new
  rule in those paths. **In the code:** Inheritance and splits hold (life.rs:1176-1198 and
  :1888-1907). Moving does not. A move loads food first, then the rest 'by worth a kilogram, dearest
  first', where worth is the household's own cost of the good and is 0 where there is none
  (giving_up.rs:1090-1102 for the plan, :1683-1700 on arrival). Own costs come from gathering,
  growing and recipes (value.rs:181 on), and food_by_energy fills in only food (value.rs:158-174). A
  beast has none of these, so its worth is 0. It is loaded last, left behind and booked as
  Flow::Abandoned. If there is room, a cow takes 1 kg of a load, because amounts are read as
  kilograms. The plan's `left` term also prices the lost herd at nothing (:1106-1111). So a family
  that moves drops its herd, and moving looks free. Beasts need a rule here: they walk, and they
  have a worth.
- **Claim:** Step 3: a household sows pulses 'on ground it holds and would rest', and this helps the
  soil. **In the code:** In this soil model rest is worth more than a pulse. A field with no harvest
  last year regains fast_turnover x native fast plus slow_turnover x native slow: 0.3 x 100 + 0.02 x
  2600 = 82 kg of nitrogen a hectare (soil.rs:153-161; temperate_valley.toml:118-121). Any harvest,
  a pulse's included, forfeits all of it. I copied the soil.rs arithmetic into a small script (my
  own pulse priors: 60 % of its nitrogen from the air, 0.065 kg taken up and 0.040 carried off in
  the grain per kg, 800 kg/ha; no dung, average weather). On ground cropped for 100 years, emmer
  after one rest year may give about 598 kg/ha, after a pulse 469, after emmer 448. After ten such
  rounds: 845, 454 and 405. So a pulse is a little better than emmer after emmer and much worse than
  rest. The scout's proofs compare only with emmer after emmer, so they would pass and hide this.
  The pulse should replace emmer on cropped ground, not take rested ground, unless a catch crop
  keeps part of the wild cover's credit.
- **Claim:** The pulse's nitrogen is a useful effect that a default-world pair can show; the scout
  says only that 'on native ground there is no difference'. **In the code:** For decades there is no
  difference. Native ground of average richness allows about 1,660 kg/ha against a season's 900. In
  the same arithmetic, emmer every year is first held back by the soil after about 30 harvests (23
  on ground of 1.4, 51 on ground of 0.6). The harvest is the least of season and soil
  (fields.rs:529-543), so until then extra nitrogen from pulse or dung adds nothing. People also
  dung only fields that have given less than new ground (farm.rs best_to_manure, `short_kg`). A pair
  from the default start of a few decades will show almost nothing from pulse nitrogen or beast
  dung. The proof must start from worn ground, and the brief should say so.
- **Claim:** Step 3: sow pulses 'after the grain plan, then on new ground, within the hands left, up
  to a coarse share of its food need'. **In the code:** As written this either almost never happens
  or is surplus food. The household plans to grow all of its year's food as grain
  (early_farmers.toml `grain_share = 1.0`; farm.rs need_grain_kg). FarmView::wants_new_field returns
  false once grain need is met, and cropping() stops there too (farm.rs, `all + 1e-9 >=
  self.need_kg` and `grown + 1e-9 >= self.need_kg`), so new ground for pulses needs a new rule.
  Families still short of grain have no hands left. A likely pulse shares emmer's spring window, 1
  March to 5 May. When a pulse is sown it is extra food on a full plan, which is the hunger shift
  the scout fears. Take the pulse's energy out of need_grain_kg instead.
- **Claim:** The trap in plan_sow_ha is a matter for sowing.rs (seed_short_kg, protected_seed_of,
  seed_from_grain). **In the code:** The worst reader is at threshing and is not named.
  population.rs:10183-10191 takes the crop of the field being worked and calls plan_sow_ha for it,
  which sizes that crop to feed the whole family for a year (sowing.rs:95-110; farm.rs need_area_ha
  divides by net yield). The first pulse or linseed threshed is therefore put into that crop's seed
  up to a whole-family area. With a separate seed good, almost all of the small crop becomes
  kept-back seed that nobody eats or spins. It looks built and gives nothing. plan_sow_ha must
  return the household's real plan for that crop.
- **Claim:** Step 5: 'Care hours come off the day's labour', by the same code in both modes. **In
  the code:** There is no such quantity to take from. labour_per_day (population.rs:9950-9957) is a
  planning figure from ages, read by the farm view (:5923), sowing.rs:104, reapers.rs, rules.rs and
  building plans. Taking care hours from it makes a family plan less ground or hire more, but nobody
  spends a minute with the beasts: people's time is spent by activities in both modes. Care would be
  free in lived time, and hours-of-work readings would not show it. Either add a small care activity
  to the household day's shared list, or say plainly that care only shrinks the farm plan. The scout
  lists 'how to charge care' as not checked, yet the steps state it as settled.
- **Claim:** Step 5: 'fractional counts' with whole numbers 'only where something pulls or is
  shown', and live beasts count at slaughter value in the outlook and the leaving gate. **In the
  code:** Fractional killing makes a cow a larder that never spoils: a family can take a twentieth
  of a cow each day. A whole kill mostly rots. Meat halves in 3 days, roof or no roof
  (content/core/good/meat.toml). A family of 4.4 eats about 6 kg of meat a day at 1,500 kcal/kg, so
  of about 87 kg from one cow it eats roughly 44 % (my arithmetic, living on meat alone; a sheep's
  10 kg is about 85 % eaten). Counting full slaughter value would hold families in the valley on
  food they cannot use. Kill whole animals, count what would be eaten before it spoils or can be
  dried (content/core/recipe/dry_meat.toml), and keep fractions only for births.
- **Claim:** Counts per household can feed later plough and cart slices without a rewrite: 'whole
  beasts times a pull figure on the good will serve ploughs'. **In the code:** Probably not at the
  owner's scale. Splits share stores by members (`amount: kg * share`, life.rs:1880-1907), so herds
  break into fractions. The scout's own grazing limit then leaves well under one ox a family. The
  one measured hearth has 180.6 ha of breakable ground within the walk (PROJECT_PLAN.md:14919). At
  0.5 t/ha usable that is about 90 t, or 40 cattle, before any field is taken from it, for 450
  households in a place of 2,000. Even an unobstructed circle of 2.0-2.3 km gives about 0.2-0.4 a
  family after fields (my arithmetic). Whole beasts per household is then 0 nearly everywhere and no
  plough is pulled. Shared or hired teams within a settlement are needed in B09's first version, not
  'later rules'.
- **Claim:** Step 5: grazing has 'one yearly limit per settlement', and winter must bite. **In the
  code:** These contradict each other. A single yearly limit has no winter. The report the scout
  cites says so: 'Annual feed sufficiency is not enough. Winter or dry-season shortages should
  constrain survival' (research/08-economy/02-agrarian-production.md §5.4). Use the yearly amount
  with a seasonal curve, or let grazing give nothing in the winter months so that stored straw
  matters. The limit also has no rule for two settlements whose walks overlap: both would be
  credited with the same ground.
- **Claim:** Step 9: flax stems as `straw_good` and wool 'in one recipe' to B05's bast and yarn,
  with no other work. **In the code:** Neither would have a price. grown_costs prices only `c.good`
  and `c.seed_good`, never the straw good (value.rs:28-60), and nothing prices wool. Ways::price
  then finds nothing: unpriced_h answers only for dug goods and salvage (picking.rs:175-181). So the
  hours of a recipe that uses them are None (ways.rs price and hours_at). Thatch is priced only
  because reeds are gathered. A way with no known cost cannot be compared in B03's best-way choice,
  so linen and woollen may never be picked. A joint cost for by-products (stems, wool, hide, milk)
  is needed, and it lies in value.rs and the worth chain, which B05 owns.
- **Claim:** Step 8: pages show 'what they gave last year'. **In the code:** Not after a load. Flows
  are 'Counters, not world state: never saved' (person.rs:771-772). Showing last year's milk or wool
  needs either a saved field, which option A says it avoids, or an expected yearly yield worked out
  from the present count and feed.
- **Claim:** Founding: 'beasts per family' in found.rs :690-790 changes only new default worlds; an
  old save loads with none. **In the code:** add_family is also what every later arrival uses: wave
  households, and sent families and lone newcomers (found.rs:680, called at :1066 and :1557). Beasts
  put there arrive with each newcomer in every world, old saves included. That may be welcome, since
  otherwise families without beasts can get them only by marriage, inheritance or merging while
  beasts are not for sale. But it is a new unlimited source and must be declared, or the beasts must
  be given only at :1066.

### Left out by the reader

- Rest against a pulse was never compared. Add the proof: three equal worn fields, one rested, one
  under pulse, one under emmer, each followed by emmer. State the expected order as the soil model
  gives it.
- The threshing seed rule at population.rs:10183-10191. Without a change there, a second crop with
  its own seed good turns almost wholly into seed.
- The move rule (giving_up.rs:1090-1102 and :1683-1700). Without a change there, moving households
  abandon their herds and weigh that loss at nothing. Proof needed: a family with ten sheep moves to
  another place and still has ten.
- A sweep of the 107 `purpose ==` / `!=` lines, with one answer each for beasts, since the compiler
  will flag only about five.
- A cost for by-products (flax stems, wool, hide), agreed with B05 before either lands. Until then
  linen and woollen recipes have no hours and may never be chosen.
- How a family without beasts ever gets any. With beasts not for sale at first and some families
  given none, only marriage, inheritance, merging or newcomers bring them. In a world meant to go on
  for ever, ownership freezes by descent. A plain swap between neighbours, or a gift at pairing, may
  be needed in the first version.
- Shared or hired teams. At places of 2,000 whole oxen per household are nearly always none, so
  B09's plough would exist and never be pulled. Put a settlement-level answer (beasts of the place,
  lent at a cost) in B09's brief now.
- Overlapping walks of neighbouring settlements: one patch of grazing would feed two places' herds.
  In 25 places of 2,000 this matters.
- Cost at 50,000 to 1,000,000 people. A daily pass over every household that settles its stores is
  work outside household days, which has a budget of 1 CPU second at 50,000 people
  (live-scale-slices.md:28), and L05b wants no new world scans. A step on each household's own
  review day, by exact rates over the days since, would be cheaper and just as coarse. Grazing
  ground per settlement should be worked out only when fields or homes change.
- Grain-only laws and payments: threshing passes any crop's kilograms and good to the common store's
  levy, faction dues, pledges and rent (population.rs field_work, after :10183). Whether a pulse or
  linseed should pay all of these was not asked.
- The fallback cost of food: grown_costs runs over all crops (value.rs:36) and food_by_energy takes
  the cheapest food by energy as the measure for all food with no cost of its own
  (value.rs:158-174). A pulse cheaper by energy than emmer would shift those food worths as soon as
  its content lands, before anybody sows one. So step 3's content is not digest-neutral.
- What I did not check: nothing was built or run. The soil figures are my own copy of soil.rs in a
  scratch script with pulse numbers I chose. I did not read how much ground default families rest,
  how market offers behave for goods with no cost, or B05's code, which does not exist yet. I did
  not verify the scout's '18 % for a full herd', '59 days', or the claim that the Create dialog
  needs no change.

### Held when attacked

- Today's farm view works all of a household's fields under `params.farm.crop`
  (population.rs:5943-5975), and expected_yield_kg_ha and days_to_harvest take any field given
  (farm.rs:123-140, :235-263). A flax field would get emmer's calendar and count as the next food
  harvest. Step 1, crops made plural with no world change, is the right first step.
- A field's crop is set at marking out (population.rs:7614). Grep finds no later assignment except
  in farm.rs unit tests (:1504, :1506). Harvest records carry no crop (soil.rs HarvestRecord), so
  changing a field's crop would mix yields.
- `farm.crop` is read on 45 lines in civ-agents and civ-host src, not 'about twenty places'.
- `population/found.rs` does not exist; families' stores are built in civ-agents/src/found.rs from
  :690.
- No commit on the b06, b17, f01, l01 or l02a branches touches farm.rs, sowing.rs or reapers.rs, by
  branch diff. I looked at only the first ten uncommitted files in each worktree and saw none of the
  three.
- The midnight step's place is right: live_day is called once, at population.rs:11384, before
  departures, for all households whatever their day mode. So the step itself would be the same code
  in both modes.
- Nothing in soil.rs takes nitrogen from the air by crop, so a new crop number is needed. 07-04 :70
  and :121 and 03-04 (§2.4) say what the scout reports; the spec's 'takes little or no nitrogen'
  misreads them. My reading of 03-04 found the 'do not give every legume field a fixed effect' line
  at :155, under §2.4, not §5.5.
- 08-02 :288 and :245 are quoted correctly, with both cautions the spec dropped. 07-04 §1.7 says
  milk, wool and pull did not all come at once and later specialisations depended on breeding;
  'heavy milk and wool came later' is a fair reading.
- The double count is real: early_farmers.toml says the 545 days also stand for the herds, and the
  NUDGE says to revisit when animals arrive (PROJECT_PLAN.md:17794 at 40163a77, :17822 at the head I
  read).
- Three cows' milk is about 9 % of a 4.4-person family's food (252 kg x 0.587 x 3 at my 650 kcal/kg:
  8.6 %), and 23 full herds need about 218 t of dry matter a year (my figure 217.6). So a feed limit
  must be in the first version.
- The save numbers are as stated: 235 at the head, 236 on b17, 237 on b06. The midden's fixed
  1/182.5 kg of nitrogen a kilogram is right (params.rs:2494; [midden] 0.5 kg a day, 1.0 kg a year).
- MATERIAL_DEPTH is 3, so avoiding an extra retted good is sound advice.
- ADR-0029 rejected a minimal beast and names a husbandry design as a trigger (:192, :201); ADR-0012
  names livestock and a second crop (:160-161).

### Stale in the spec

- `population/found.rs` does not exist. Founding stores are built in
  civ-agents/src/found.rs:690-790. population/founding.rs is the founding of daughter settlements.
- `params.farm.crop` is used 'in about twenty places': my grep finds about 45-50 outside tests, in
  civ-agents and civ-host (smoke, economy, report, arc).
- 'Fields already store their own crop index' is true but misleading. It is set once, when ground is
  marked out (population.rs:7614), and I found no later assignment outside tests. FarmView
  (population.rs:5945-5985) puts all of a household's fields under the one farm crop, so a flax
  field would get emmer's calendar, hours and value.
- 'Leave it as the grain and add other_crops' is not enough. farm::expected_yield_kg_ha and
  farm::days_to_harvest (farm.rs:123, :218) take any field, so sown flax would count as the next
  food harvest in giving up (life.rs:747 on), borrowing, polity `pressed` and outlook
  (polity.rs:2010-2080).
- 'Then may sow others by expected worth' in sowing.rs: plan_sow_ha takes a crop, but sizes it by
  the family's yearly grain need (sowing.rs:95-110). seed_short_kg, protected_seed_of and
  seed_from_grain read only the farm crop.
- The pulse 'takes little or no nitrogen, 07-04 :70, :121': the report does not say so. :70 says
  legumes can add fixed nitrogen, and that removing grain or fodder removes nutrients. :121 says a
  harvested legume is not a green manure and exporting it changes the balance. 03-04 §5.5 (:143-155)
  says not to give every legume field a fixed fertility effect.
- Nothing in civ-land/src/soil.rs fixes nitrogen by crop. Rotation does not exist, so a pulse's
  nitrogen could never reach a later emmer crop today.
- HarvestRecord (soil.rs) carries no crop, so changing a field's crop would mix pulse and emmer
  yields in what the household expects.
- 08-02 :288 gives 0-3 cows, 0-2 oxen owned or in reach, and 0-10 sheep or goats, as 'scenario
  choices, not historical averages', and asks for livestock-poor households and shared teams. The
  spec drops the oxen and both cautions.
- 08-02 :245's 1.75 kg greasy is right for Awassi ewes, but the report says not to assign wool to
  every sheep population. 07-04 §1.7 says heavy milk and wool came later, with breeding.
- 'No pasture model ... grazing hours' leaves breeding with no limit. In a world that goes on for
  ever, that is free food without end.
- 'Saves: beasts by household, additive' is not needed with counts in `stores`. The number is needed
  for the harvest record's crop instead.
- 'Dung goes to fields through the existing soil terms' is right, but the route is the midden: its
  mass comes from people alone (person.rs Midden; early_farmers [midden]) and manure_field
  (population.rs:9962) turns kilograms into nitrogen at a fixed 1/182.5.
- 'Existing carts' cannot be pulled by cattle: the handcart is authored for one person (200 N, 75 W,
  content/core/vehicle/handcart.toml).
- The Create dialog lists no goods. web/src/founding.ts:49-51 shows only techniques or the start's
  description, so no change is needed there.
- The founding provisions already stand for the herds: early_farmers.toml:172-174 and the NUDGE at
  PROJECT_PLAN.md:17794 ('Revisit when animals arrive'). The spec does not mention it.
- ADR-0029 rejected a minimal beast (:192) and says to revisit when a husbandry design lands (:201);
  ADR-0012 :160-161 says the same of livestock and a second crop. The spec cites neither.

### Steps (as the reader had them)

- 1. Crops plural, exact. Give FarmView each field's own crop. Make days_to_harvest, expected yield,
  area held and seed read food crops, and grain fields where grain is meant. Callers: life.rs,
  polity.rs, credit.rs, payments.rs, land.rs, sowing.rs, reapers.rs, market.rs, search.rs. No
  content. Digests equal.
- 2. A field's crop may change while it lies fallow with no work begun; harvest records carry their
  crop. Save the crops of records as a parallel vector, written only where one differs from the
  field's crop, as `record_sown` was. Older saves read the field's crop. Digests equal with one
  crop.
- 3. The pulse. Add `fixed_n_share` to CropFile and CropParams (default 0): that share of the crop's
  nitrogen comes from the air and is booked as such. Add the pulse crop and good, and `[farm]
  other_crops`. After its grain plan, a household sows pulses on ground it holds and would rest,
  then on new ground, within the hands left, up to a coarse share of its food need. Use one good for
  seed and food, with a new rule protecting that seed.
- 4. Loader only. A `beast` GoodUse and a `[beast]` block: live weight, feed a day and feed goods,
  care hours, milk, wool and dung a year, meat and hide, births, deaths, offtake. Goods:
  sheep_and_goats, cattle, milk, wool, hide. can_offer says no for beasts at first. Nobody has any,
  so digests compare equal by content id.
- 5. population/beasts.rs: one step in live_day before `departures`, over households in id order,
  with no random draws. Order: feed from grazing up to the settlement's share, then straw above the
  roof's need; yields fall with the share fed; births and deaths by daily rates on fractional
  counts; ordinary offtake; dung to the midden; milk to stores. A household whose food will not
  reach harvest kills beasts first. Care hours come off the day's labour.
- 6. Live beasts count at slaughter value in the outlook, in `pressed` and in the giving-up gate, so
  nobody leaves beside a herd.
- 7. Founding: beasts per family from their own random stream; seed for other crops; the NUDGE line;
  the note at early_farmers.toml:172-174 corrected. This is the one declared change to default
  worlds. Paired dashboard here.
- 8. Pages: beasts, their feed and what they gave last year in frames/facts.rs household_rows and
  settlement_rows. No wire change.
- 9. After B05: flax, with linseed as `good` and stems as `straw_good`, which the loader already
  allows. Stems make B05's bast in one recipe; wool makes its yarn in one; linen and woollen cloth
  reuse its ids. Hides wait for leather.
- 10. Deepen later: oxen, training and shared teams (B09, B23); pasture on the map, folding, hay;
  ages and sexes; breeds; wool and milk rising with selection (B16); beast disease; selling beasts;
  pigs; more crops and set rotations.

### Touchpoints

- civ-agents/src/farm.rs: expected_yield_kg_ha :123, protected_seed, begun_ha, sown_ha,
  plan_area_ha, days_to_harvest :218, FarmView and best_to_manure about :300-760; its only two-crop
  test is at :1504
- civ-agents/src/population/sowing.rs: seed_short_kg, plan_sow_ha, protected_seed_of,
  seed_from_grain
- civ-agents/src/population.rs: 5945-5985 FarmView, 7614 crop at marking out, 9962 manure_field,
  10140-10330 harvest (harvest_kg adds any crop's kilograms), 11384 live_day call
- civ-agents/src/population/life.rs: live_day :136, departures from :747, splitting a household
  about :1886-1912
- Single-crop readers: population/polity.rs 2019/2074/6848, payments.rs 461, credit.rs 121, land.rs
  269, market.rs 516/862, founding.rs 263/652, reapers.rs 263-434, search.rs 295-360, giving_up.rs
  649/1355, seed_probe.rs 263, stubble.rs 48
- civ-agents/src/params.rs: GoodUse :320, GoodDef; exhaustive GoodUse matches: decide.rs :1554,
  population.rs :6580-6595, market.rs :259 can_offer, civ-content good.rs, civ-host report.rs,
  civ-content consistency.rs
- civ-agents/src/found.rs :690-790 (family stores); population/beasts.rs is new
- civ-land/src/soil.rs (demand, up less off, HarvestRecord), civ-land/src/lib.rs crop readers
- civ-content/src/crop.rs, good.rs and people.rs; KERNEL_CONTENT_API (248 now)
- civ-sim/src/persist/agents.rs about :8915 (record_sown precedent) and :8997 (a field whose crop is
  missing is dropped); civ-schema/schema/tce_save.fbs; SAVE_SCHEMA_VERSION (235 now, 236 B17, 237
  B06, 238 B19 planned: take the next free one)
- civ-sim/src/frames/facts.rs household_rows :294, settlement_rows :302; one function per slice
- content/core/crop, content/core/good, content/core/people/early_farmers.toml [farm] and [band];
  linen and wool recipes in content/later, since core may not name later's ids
- L04 ward tables: untouched with option A; a new Household, Field or Settlement field must be
  classed in ward.rs
- PROJECT_PLAN.md NUDGE :17794; notes on ADR-0012 and ADR-0029

### Risks

- Hunger balance, the main risk. My arithmetic from 08-02 §5: three cows' milk is about 9 % of a
  4.4-person family's food and a full herd about 18 %, on top of a plan that already grows all its
  food as grain. More food all year means fewer deaths, more people and more land.
- Double count: provisions of 545 days stand for the herds. A full herd killed at once is only about
  59 days of a family's food, so the beasts' steady yield matters more than their meat.
- No grazing limit means endless growth. 23 households with full herds would eat about 218 t of dry
  matter a year, or 218-436 ha at 0.5-1 t/ha. The limit must be in the first version, and winter
  must bite.
- Straw: one 250 kg cow eats about 2.3 t a year and a family's fields give about 1.1 t of straw.
  That straw is also thatch for roofs and B05's source of bast. Roof straw must be kept first.
- Food that is not counted: stock_kcal reads only Food, so a family with cattle would be judged out
  of food, ask neighbours and give up unless step 6 lands with step 5.
- Food that is miscounted: a pulse or linseed field must not make the grain harvest look near or the
  grain plan look met. `harvest_kg` in the chronicle adds any crop's kilograms.
- Meat is `shared` only when carried home by a hunter. Meat from a killed beast should stay with its
  owner unless the code says otherwise.
- Care hours fall in the sowing window. Charge them out of the day's labour in both day modes by the
  same code, or the modes drift apart (ADR-0032).
- Midden mass is read by tips, sewers and refuse picking as well as manuring. Beast dung added there
  makes more refuse work and may add to sickness.
- The midden's kilograms come from headcount and its half-life. Add dung as kilograms of equal
  nitrogen, after a settle, or the balance will not close.
- Crop order: tests use crops[0]. Ids sort, so flax, lentil or pea leave emmer first; barley would
  not.
- Fractional beasts: births and shares give parts of animals. Use whole numbers only where something
  pulls or is shown.
- Seed that is also the food (a pulse) escapes today's seed protection, which returns early when
  `crop.good == crop.seed_good`.
- The engine must not author the plot: breeding, feed and killing follow from content numbers and
  hunger, with no scripted herd growth.
- B09 also changes sowing.rs. B20 must land first, as the spec's ownership line says.

### Proofs

- Step 1: a household with an emmer and a second-crop field, sown on different days. Its next food
  harvest, expected yield and field task follow each field's crop. Today all three use emmer's.
- Step 1: default worlds' digests equal before and after, in both day modes.
- Step 2: a field that gave a poor pulse then turns to emmer is expected to give emmer's yield. Save
  and load at that point and both worlds live on the same. An old save loads and saves unchanged.
- Step 3: soil balance of a pulse year: nitrogen before, plus air, equals nitrogen after plus
  nitrogen carried off, to rounding. Harvesting the grain and the straw leaves less than ploughing
  the straw in. Setting `fixed_n_share` to 0 fails the test.
- Step 3: emmer after pulse on run-down ground gives more than emmer after emmer; on native ground
  there is no difference.
- Step 3: hungry people do not eat the pulse seed set aside for ground still to sow.
- Step 5: feed in = growth + milk + wool + dung + losses, in mass and in nitrogen, over a year.
- Step 5: a settlement's beasts level off over 100 simulated years of the step alone, at a number
  that doubles when the forage doubles. Without the limit it fails.
- Step 5: same beasts, stores and dung whether the settlement is lived in detail or by the household
  day.
- Step 5, scene: a hungry spring in which a household kills beasts, eats, and lives. With slaughter
  turned off it starves or leaves.
- Step 6: a household out of grain with ten sheep does not leave the valley.
- Step 7: a new default world holds beasts, some families hold none, and an old save loads with none
  and runs. Founders' people, names and places are unchanged from before, which shows the separate
  random stream.
- Step 7: paired dashboard from the default start: population, hunger deaths, land sown, hours of
  work, roofs thatched, beasts by year. Read against the run spread, one pass.
- Step 9, scene: a household sows flax and its members wear linen, with thatch and wild fibre out of
  reach. Removing the flax recipe fails it.
- Bench: midnight cost with beasts against without on the largest world at hand.

### Not checked

- Nothing was run: no build, test, world or bench. All effects on hunger, herd size and time are
  arithmetic or reading.
- How much ground default households hold and rest, so whether pulses would mostly use rested ground
  or need new fields.
- How much unfarmed ground lies within a field's walk in the default worlds, so where the grazing
  limit would settle.
- How far a larger midden raises sickness. contagion.rs:629 on and sickness.rs `middens_day` use
  where middens lie; I did not follow whether their mass matters.
- How care hours would best be charged against a day already planned, in each day mode.
- The code of carts and wagons beyond the vehicle files, so what a beast-drawn vehicle needs in
  detail.
- The exact list of GoodUse matches: found by grep, and the compiler will give the true one.
- B05's real shape, which exists only as a spec and the wave-b-prep page. Its ids and depth may
  change.
- Uncommitted work in the running worktrees beyond a short file list. The branch comparison is of
  commits only.
- Whether hired reaping and threshing should cover other crops; reapers.rs now skips fields not of
  the farm crop in most places.
- The existing old-save tests and which saves they load.
- Outside sources behind the research reports. I checked only what the reports say.

## B25. Steam, current and motors

### State

PARTLY. Two invention files, the vehicle files and a cost table can be written and reach-checked now
  as content only: a rotary steam engine, and motor spirit with its engine. The motor needs B17.
  Battery, electric light, transformer, coal-tar fuel, telephone and radio cannot be written
  honestly as the spec has them. Nothing here will be built by a lived world until B08's go or no-go
  passes, and no car until B23.
THE WALK
1. Core steps (charcoal, copper, bloomery, forging, wheel, coal, engine, dynamo). Stops: finds too
  slow, goods nobody wants yet, finds that stay in one family. B06 and B19 remove them. By the wheel
  the e50s sum to about 1.07 M h; at find_scale 6 that is about 11 years for 1,000 people and 73 for
  150, at the reach report's best case.
2. Starting a big machine. A building session has a flat worth, raw materials cannot be bought, and
  a dynamo's worth is computed nowhere. B08 removes this only with the wave-c-prep amendments.
3. Condenser alone. The core pit engine works only at a bailed pit. NO SLICE. Fold the condenser
  into the rotary engine.
4. Rotary engine. Today a named-fuel engine turns only a dynamo. B17 removes this.
5. Turbine. No load: line 6 kW, home 0.2 kW. NO EARLY SLICE. B15 names a turbine with nuclear heat.
6. Battery. A good without a use is refused (E3010), and there is no brine or salt. NO SLICE gives
  it a use.
7. Motor. Source `current` is refused today. B17 removes this.
8. Light. population/wires.rs already lights a hooked-up home with no lamp, so there is nothing to
  add.
9. Fuel from tar. The gas retort has per_worker 0, so reach never works it, and make.rs seeks only a
  recipe's first output, which tar is not. NO SLICE.
10. Road engine and car. boating.rs:1085-1120 needs all the metal already in store and takes the
  first cart by id. shortfall.rs never asks for a vehicle's metal. B23 names both the choice and the
  wanting.

### The choice, as the reader put it

What should B25 contain?
A) Four things that work: rotary steam engine (condenser inside), motor, motor spirit from coal with
  a four-stroke engine, and lorry and car files. Strike or defer the rest.
B) All ten as specified. At least four would do nothing or be refused by the loader.
C) Steam and motor only; move fuel, lorry and car into B23.
Recommended: A, landed in the order steam, motor, then fuel and vehicles, with the last two held to
  land beside B23. It keeps the whole path to the car in content, which is the owner's breadth rule,
  and adds nothing that claims an effect it does not have. If B23 is far off, land only the steam
  and motor part, which is C in effect.

### The sceptic's verdict, which stands

I would not choose A. Two of its four 'things that work' (motor spirit with the four-stroke engine;
  lorry and car) do nothing on landing, and 'beside B23' is circular because B23 waits for B25. The
  rotary engine, at the proposed size, can turn a mill but would never be wanted for one household's
  milling; the only want that would fire is B17's unweighed one, which is the harmful one.
I choose C, sharpened: B25 is steam, dynamo by steam, and motor. Move spirit, four-stroke engine,
  lorry and car into B23 in the plan.
1. Now (built 2026-12-24: [what-machines-cost.md](what-machines-cost.md)): the cost table, with gathering counted and with hours saved beside hours spent. No engine
  file yet, as its numbers should come from the table.
2. Ask B17, before it lands or as a follow-up, to weigh worth in the 'known dynamo and fuel held'
  want, and to leave the hearth's keep alone.
3. Ask B08 to add a held engine's want for its fuel, and later a vehicle's.
4. Then the steam engine, at a weight in line with the core's engines, with its own grinding recipe;
  a separate 'dynamo turned by steam' invention, which opens the electric path away from rivers; and
  the motor, which is the one item here that truly pays.
5. State openly that the steam engine is for a workshop or a neighbours' mill, not a home, and that
  its worth waits on B29 or B08 counting customers.
This keeps breadth: the path to current and motors opens for everyone, and the car moves to the
  slice that can choose and fuel it. Where the scout was right: strike battery, lamp, transformer
  and tar fuel, and run no pairs before B08's go. Deepen later: turbine, battery and salt, lamps,
  transformer, tar and gasworks, wire drawing, telephone and radio.

### Refuted: do not build from these claims

- **Claim:** Motor spirit and a four-stroke engine are among 'four things that work' and can be
  written now as useful content. **In the code:** Nobody would ever make the spirit. `best_make`
  offers a recipe only if its first output is a tool, a way of preserving food, a store, a material
  its building is short of, a material on a wanted tool's chain, or food. Coin and vaccine have
  their own cases. Anything else ends in NotNeeded
  (kernel/crates/civ-agents/src/population.rs:7078). Shortfall asks for fuel only for a whole lamp
  (population/shortfall.rs:123-141), never for a drive or a vehicle. `for_sale` covers tools only
  (population/market.rs:3623; wave-c-prep.md, B08 trade gate c). So the spirit fails the scout's own
  review test, 'nothing lands that does nothing'. It still passes the loader, because `used` accepts
  any good with [fuel] or named as a drive's fuel, and `wanted` marks every known vehicle's metal
  and fuel as wanted (civ-content/src/reach.rs, last loop of `wanted`). The kernel does neither.
- **Claim:** A four-stroke engine that burns the spirit is safe to land, at worst unused. **In the
  code:** It can be wanted with no fuel in the world. B17's `pays()` branch does not ask whether
  fuel is held (b17 worktree, population/drive.rs:1169-1186). `drive_pays` falls back to the fuel's
  heat priced as firewood where the fuel has no cost (`fuel_h`, drive.rs:1045). The spirit would
  have none: it is made of coal, and coal is only a [[deposit]] (temperate_valley.toml:538), while
  `gathered_costs` prices only [[resource]] goods (value.rs:63-100). So an engine cheap enough to
  'pay' would be built and stand idle. B17's builder or reviewer has an uncommitted probe on this
  question, `rv_want_without_fuel` in civ-sim/tests/drives.rs.
- **Claim:** The rotary steam engine (900 h, 400 kg iron, 60 kg copper, about 8 kW) costs about
  5,800 h and 'may never pay for one household'. **In the code:** The true cost by content is about
  14,700 to 17,000 h, and B17's rule will refuse it for a household's own milling. One kg of bar
  takes 1.25 kg of bloom at 12 kg of charcoal each, plus 8 kg of charcoal (recipe/smelt_iron.toml,
  forge_bar.toml). That is 23 kg of charcoal, or 115 kg of wood at 5 to 1 (burn_charcoal.toml). Wood
  comes at 6 kg an hour at the very best (temperate_valley.toml:304-311), and `own_costs` counts
  gathering, with 1.25 for the trip (value.rs:17). So bar is 32 to 38 h/kg, not 11.4. Milling saves
  a family of five 0.23 h x 1,170 kg = 269 h a year. The coal it burns, valued as B17 does, takes
  back about 84 h. That leaves about 3,700 h over the 20-year cap, against `> drive_h`
  (drive.rs:946). With blast-furnace bar (about 8.6 h/kg) it still costs about 5,300 h. The scene,
  where the engine is given to the household, would pass while no household wants one for milling.
- **Claim:** The engine's size, about 8 kW from 400 kg of iron and 60 of copper, is a fair prior.
  **In the code:** It is far lighter for its power than the core's own engines: about 58 kg of metal
  a kW, against 210 for the gas engine (build_gas_engine.toml: 630 kg for 3 kW), about 113 plus 3 t
  of stone for the atmospheric engine (450 kg for 4 kW), and 667 for the road engine (4,000 kg for 6
  kW). A family's flour needs about 70 kWh a year, so 8 kW is nearly 1,000 times too large for the
  home it is sold to. An honest weight makes it dearer still.
- **Claim:** Motor about 620 h, and it 'pays easily'. **In the code:** About 1,600 to 1,900 h with
  gathering, by the same arithmetic. It does still pay on a line: some 5,000 h of gain over 20
  years. The conclusion stands and the number does not. A builder told 'if yours differ widely, find
  out why' would chase a false discrepancy, because `way_h` reads prices that include gathering.
- **Claim:** The spec's dynamo figure of about 8,200 hours is stale; it is 3,600. **In the code:**
  The spec is right. With wood and ore gathered it comes to 600 h + 200 kg x 32 + 120 kg x 16.7,
  about 9,000 h. The 3,600 leaves out about 28 t of wood, which wave-c-prep.md records in B08's
  risks. Do not list it as stale.
- **Claim:** Riverless people must know the water mill before an engine can grind, and a later
  engine cannot open the dynamo, because core may not name later. Presented as limits B25 cannot
  move. **In the code:** E2007 bars only the core from naming later
  (civ-content/src/lib.rs:2602-2612). A later file may hold another recipe for a core good. (a) A
  grinding recipe in the steam engine's file, tool core:good/water_wheel, kwh_per_unit 0.06, is open
  by the engine's own technique. The tool is a place any drive fills (b17 drive.rs, `is_place`), and
  `drive_pays` reads any known recipe with such a place. (b) A separate invention, 'a dynamo turned
  by steam', requiring the rotary engine, copper smelting and forging, with a recipe that outputs
  core:good/dynamo: `recipe_known` accepts any known recipe that makes it. It needs a technique of
  its own, since a recipe names only one. This is the piece that would open the path away from
  rivers. I read it and did not run it.
- **Claim:** Lorry, car, spirit and four-stroke engine are 'held to land beside B23'. **In the
  code:** That is circular. B23 waits for B12 and B25 (docs/briefs/breadth-first-slices.md, B23
  header; breadth-first.md §7 table). Held this way they never land in B25, so option A becomes
  option C under another name, or B25 stays open for ever. They have to be moved into B23 in the
  plan.
- **Claim:** 'Kernel code should not change.' **In the code:** It must, or half the slice is inert:
  something has to make a holder of an engine or motor vehicle want its fuel. The pattern is the
  lamp block at population/shortfall.rs:123-141. No slice's spec or prep page that I read gives this
  to anyone. The scout's own step 8 (rows in civ-sim/src/frames/facts.rs) is kernel code as well.
- **Claim:** A dynamo's light brings about 73,000 kcal a home a year. **In the code:** 61,320 kcal,
  about 18 kg of grain. The meter is 0.1 day of food a kWh (wires.rs:29), a home takes 0.8 kWh an
  evening, and daily_kcal_per_person is 2,100 (early_farmers.toml:100). The scout used the 2,500 in
  a code comment. A small error; the conclusion that few stations will stand is unhurt.
- **Claim:** The knowledge path is about 1.07 M h: 11 years for 1,000 people, 73 for 150. **In the
  code:** The sum is right, but it is the road to the dynamo by the water wheel only. It leaves out
  coal burning and the atmospheric engine (e50 2,000 and 400,000), which the scout's own step lists
  and the steam engine requires. That makes about 1.47 M, or 15 and 101 years. It also adds nothing
  for B25's own finds, for which the scout proposes no e50_h at all. Six more at 300,000 to 600,000
  would add 1.8 to 3.6 M h, more than doubling the road to the car.

### Left out by the reader

- WOULD SINK IT: the want for fuel. Give a held engine or motor vehicle a want for its own fuel, as
  a whole lamp has, before any engine lands whose fuel is not already on the hearth. Best home: B08,
  which owns shortfall.rs. Proof: a household with the engine and no fuel goes and gets some, and
  one with no way to get it does not want the engine.
- LOOKS BUILT, CHANGES NOTHING: the scout's scene 'a grown person makes each good once from held
  materials and uses it once' bypasses wanting, so spirit, four-stroke engine, lorry and car would
  all pass it. Require instead that a household told nothing chooses to make each good (the
  plaited_sack scene in civ-sim/tests/inventions.rs is the pattern), or that the record says it does
  not.
- THE HEARTH: B17's engine burns the household's stores with no regard to the hearth's keep (b17
  drive.rs:409-414 reads stores straight; `best_make` does hold back `hearth_keep`). Once coal is an
  engine's fuel, milling can burn tonight's cooking and heating. It takes about 245 kg a year for
  one family's flour, more for tolls. Needs a scene and a rule before the coal engine lands. The
  scout only listed it as unchecked.
- Any later fuel must have purpose `material`, as coke and coal gas do. With purpose `fuel` it
  becomes hearth fuel. The builder note does not say so.
- Four of the six invention files have no proposed `tried_in`, `needs` or e50_h, so 'passes reach
  today' is not yet a claim about any real file. The motor's work is done at electrical_work level
  0, half speed, so its hours double for the first makers.
- Two ways of grinding in one place: if the steam engine's file gains a grinding recipe,
  `powered_ways` (b17 mills.rs:678) and `review_mill` will see it as a water way too. Test that
  someone who knows only the engine does not start a headrace.
- On copper and iron together, the slice's true gate is cheap iron. With blast-furnace bar (about
  8.6 h/kg) the engine drops to about 5,300 h and the dynamo to about 4,300. The start `Current and
  motors` should bring charcoal burning, coal burning, bloomery and the blast furnace, or its
  founders cannot afford what they know. The furnace itself needs a drive and a crew, so it waits on
  a works.
- A cost table that passes everything below 'a stated number of years' proves little. Add for each
  drive the table's other half: hours saved a year for one family and for ten customers, so a
  machine that never pays is visible in the test output.
- At 50,000 to 1,000,000 people `cap_power_wants` runs `drive_pays` over every recipe for each
  household that knows a drive. I did not measure it. Ask B17 for the cost before several more drive
  goods are added.
- NOT CHECKED: nothing was compiled or run. My hours are hand sums at the best gathering rate,
  without skill below par, ore digging or timber felling. I did not read firm.rs, facts.rs or B12,
  B13 and B15, and read web tests only around founding.spec.ts:39. The b17 and b06 worktrees are
  moving.

### Held when attacked

- Today an engine that names its fuel turns only a dynamo, and one that burns any fuel is only set
  at pits. B17 opens the first to any machine: b17 population/drive.rs `is_other_drive`, engines.rs.
  Naming coal as the fuel is right.
- Source `current` is refused today and accepted by B17: b17 civ-content/src/good.rs, `power.source`
  list (water, fuel, shaft, sky, current), content API 248.
- Coal tar cannot be come by, and a fuel made from it would be refused. The gas retort has
  per_worker 0 and fixed (good/gas_retort.toml), so reach.rs `unwanted_tool` never works it.
  `own_costs` reads only a recipe's first output (value.rs:206), and tar is the third
  (recipe/make_gas.toml). The refusal I expect is E3011; not run.
- Electric light adds nothing as content: `wire_evening` lights any hooked-up home that is served,
  with no lamp good read (population/wires.rs:785-825; HOME_LIGHT_KW 0.2 at :24).
- Battery as specified: E3010 without a use. No brine or salt good is in content/core/good, and the
  telegraph instrument already contains its cells (good/telegraph_instrument.toml).
- Vehicles cannot carry a `serve` want: civ-content/src/vehicle.rs has no effect field and denies
  unknown ones; effects::LIVE is empty at this head (civ-agents/src/effects.rs:70).
- An invention file cannot hold a vehicle (civ-content/src/invention.rs, the allowed keys). A
  technique named only by a vehicle passes E3005 (lib.rs `knowledge_problems`). The scout's open
  question is answered: it also passes the start's `knowing_age` check, because `work_age` falls
  back to the age of growing up (civ-agents/src/knowledge.rs:113-125).
- cart_it_could_make returns none if a cart is held, else the first by id whose material is in store
  (population/boating.rs:1085-1120). Vehicles sort by id (civ-content/src/lib.rs:1666), so `later:`
  comes after every core cart.
- B17's other want has no worth in it: with no wheel site, a household that knows the engine and a
  dynamo and holds any of its fuel wants one (b17 drive.rs:1180-1185). With coal as the fuel this
  reaches every coal-burning home that knows both. The scout is right that it is the main danger,
  and at about 15,000 h it is nearly three times what he feared.
- Stale notes confirmed: civ-agents has no tests directory; civ-content/tests holds only content.rs;
  scenes are listed in civ-sim/tests/scenes.rs; starts hold founders and skills only (lib.rs:1989
  on); web/e2e/founding.spec.ts:39 asserts the exact list of starts.
- The mill's saving of about 270 h a year holds with the real figures (2,100 kcal a day, 3,340 kcal
  a kg, 0.25 h against 0.02 h). A motor needs a hookup first (`line_to`, b17 drive.rs).

### Stale in the spec

- `civ-agents/tests/later_arc.rs` and `civ-agents/tests/physics.rs`: civ-agents has no tests
  directory. Scenes live in kernel/crates/civ-sim/tests and are listed in scenes.rs
- `civ-content/tests/later.rs` does not exist (only content.rs). The reach report is
  kernel/crates/civ-content/src/reach.rs
- "Give the car a `serve` want": impossible. Effects belong to goods; civ-content/src/vehicle.rs has
  no effect field, and effects::LIVE is empty (E3012)
- "Refined fuel from coal tar": nobody can come by tar (gas_retort per_worker 0; make.rs offers only
  first outputs). For the same reason the gas engine has no fuel in practice, so the dynamo's
  gas-engine route gives knowledge only
- "Battery from copper, iron and brine": no salt or brine good exists (B07 plans salt), the core
  telegraph instrument already contains its cells, and nothing would use a battery
- "Electric light": wires.rs already lights a wired home at 0.2 kW with no lamp good, so a lamp
  changes nothing
- Transformer: fails the spec's own test (it changes no number)
- "A motor turns a loom": no loom exists, and B07's is not yet a powered one. B17's drives.rs
  already has a motor-on-a-line mill scene, with the gas engine's numbers altered to stand in for a
  motor
- "Lorry and car as vehicle entries" in invention files: an invention holds one technique, goods,
  recipes, digs and gathers, and no vehicle
- "Dynamo about 8,200 hours": 3,600 h by my arithmetic without gathering; the figure is plausible
  only with ore and wood gathered
- "Tools" in the start: starts have founders and skills only
- web/e2e/founding.spec.ts:39 still asserts the exact list of starts
- Still right: boating.rs:1085-1120, e50 cap 600,000, and coal tar having no use

### Steps (as the reader had them)

- 1. NOW. Cost and physics table test in civ-content/tests/later.rs. For each machine: hours, iron,
  copper, ore, wood and coal down the whole chain by value::way_h. Check fuel heat and mass balance.
  Print it, and fail a later machine above a stated number of spare-hour years. Tests only
- 2. NOW. Rotary steam engine file. Requires atmospheric_engine and forging; tried in dig_coal,
  forge_bar and build_atmospheric_engine; needs coal and iron. Update the content hash or count
  tests it moves
- 3. AFTER B17. A scene: the steam engine turns the mill and hammer away from water within its
  rating and its coal's heat
- 4. AFTER B17. Motor file: source current, about 2 kW at 0.75, requires dynamo, domain
  later:skill/electrical_work. Scene: a real motor on a neighbour's line turns the mill, limited by
  line and purse, and is paid by the meter
- 5. AFTER B17. Start `Current and motors`, and founding.spec.ts changed to check that each expected
  start is present
- 6. Motor spirit and four-stroke engine. Hold for B23 unless the owner wants them earlier
- 7. Lorry and car files with technique-only inventions. The file and the plan say plainly that none
  is chosen or driven before B23. Hold with step 6
- 8. Rows through frames/facts.rs: power by source, engines and motors held, homes lit. Reuse B17's
  rows; add only what is missing
- 9. AFTER B08's go. Default pair for harm, a second pair from the new start for three years or more
  with counts of machines made, m11_world with the new names, then the arc at pace 1 and 10
- 10. Records: plan entry, one NUDGE line for the sizes, and this deepen-later list: battery, salt
  and brine, turbine, transformer, lamps, telephone and radio (B12), tar and the gasworks, wire
  drawing, lines between settlements, selling whole machines

### Touchpoints

- NEW content/later/invention/rotary_steam_engine.toml, motor.toml, motor_spirit.toml,
  four_stroke_engine.toml, lorry.toml, car.toml (pattern: plaited_sack.toml)
- NEW content/later/vehicle/lorry.toml, car.toml (pattern: content/core/vehicle/road_engine.toml)
- NEW content/later/start/current_and_motors.toml (pattern:
  content/core/start/kilns_and_copper.toml; checked by resolve_starts, civ-content/src/lib.rs:1989)
- NEW kernel/crates/civ-content/tests/later.rs (shared with B07)
- NEW kernel/crates/civ-sim/tests/later_arc.rs, registered in civ-sim/tests/scenes.rs
- kernel/crates/civ-sim/src/frames/facts.rs
- kernel/crates/civ-sim/examples/m11_world.rs, only to count later engines and motors
- web/e2e/founding.spec.ts:39
- content/later/pack.toml content API only if a field is added; none is needed after B17
- DO NOT TOUCH: drive.rs, mills.rs, engines.rs, wires.rs, value.rs (B17); market.rs, shortfall.rs,
  population.rs (B05, then B08); boating.rs (B23); reach.rs `wanted` (B05); [knowledge] and core
  technique files (B06)

### Risks

- The steam engine may never pay for one household. It costs about 5,800 h before gathering. A mill
  saves a household of five about 270 h a year over the rotary quern, or about 5,400 h in 20 years,
  before coal. B17's drive_pays counts only what the household eats and its own workshop's market.
  B29 is the slice that counts neighbours
- B17's other want has no worth in it: a household that knows engine and dynamo, holds any coal and
  has no wheel wants an engine outright (cap_power_wants in drive.rs). With steam burning coal,
  coal-burning homes could start gathering for a 5,800 h engine. Read hunger and hours first in the
  pair
- The motor pays easily (about 620 h) but only for a home already on a line. Lines are strung one at
  a time inside one settlement, and a dynamo's light brings about 73,000 kcal a home a year, some 20
  kg of grain, so few stations may ever stand
- The mill way still asks for the core water_wheel technique, so riverless people must know the
  water mill before an engine can grind for them. A later engine also cannot open the core dynamo,
  because core may not name later (E2007)
- An engine burns only what its household holds. Coal is dug for the hearth, not for the engine;
  nothing makes motor spirit for a car
- Materials: road engine 4,000 kg of iron, about 48,000 h by bloomery or 9,700 h by blast furnace; a
  600 kg car about 8,300 h by bloomery; wire about 420 h per 100 m
- Gasworks (retort and holder) about 37,000 h, beyond any household
- After B23 a poor lorry file could replace better carts, so weigh its numbers there
- Every size and efficiency is an authoring prior except the 2-5 % for condensing steam (research
  07-06, line 239)

### Proofs

- Loader: each new technique has a route and no E3008, E3009, E3010 or E3011. Control: the same fuel
  recipe asking for core:good/coal_tar must be refused; that shows why coal is used
- Cost table: fails if a machine's chain exceeds the stated years, or if a recipe gives out more
  mass than it takes in
- Physics: work out is at most fuel heat times efficiency; steam within 2-5 %; the motor gives less
  than it draws
- Scene: a household with no water site, holding the steam engine and coal, grinds flour. With the
  coal removed the receipt says no drive and nothing is ground. This cannot pass before B17
- Scene: the real motor good on a neighbour's line grinds; cut the line and it grinds nothing; the
  station's daily tally never passes its rating or the line's 6 kW
- Scene: a grown person taught each technique makes each good once from held materials and uses it
  once
- What nobody knows changes no life: a default world with and without the new files lives alike
  until someone finds one (pattern in civ-sim/tests/inventions.rs)
- Vehicle test: lorry and car load and burn spirit by distance when given to a household. A second
  assertion records that a household with a handcart does not choose them, so B23 has a test to turn
  over
- founding.spec.ts passes with the new start present
- Paired runs report counts of machines made; none made is recorded as proving nothing

### Not checked

- Nothing was compiled or run: reach results, costs and scenes above come from reading and hand
  arithmetic
- Gathering hours for wood, ore, coal and stone are not in my cost figures
- The mill saving assumes five people at about 2,200 kcal a day and flour near 3,400 kcal a
  kilogram; I did not read either from content
- B17 is not finished: its worktree has uncommitted test changes, so names and line numbers may move
- Whether a technique that only a vehicle names passes the start's `knowing_age` check
- What sharing of the engine's coal with the hearth does over a winter
- Whether the core gas engine's lack of fuel has shown in any lived run
- The research's linked sources; I read only the tables in 07-06, 07-12 and 07-13
- Specs of B11, B13, B15 and B24 beyond a search for turbine, fuel, salt, telephone and radio
- Which frames/facts.rs rows B17 already adds

## B12. Goods and word between places in skipped time

### State

Not ready as written; ready to build once re-cut as below. The spec asks for a new carrier model
  with its own gain and a "trips per pair" nudge. The code already weighs every visit, fetch and
  carry for each member in a household day and then discards them (population/resolution.rs:
  NOT_TAKEN :149, `shares` about :353-407; the planning exit in population.rs about :7441), so B12
  should live those choices, not model them again. WHAT LANDS FIRST ALONE: word. People who move
  already go in household days (reviews, marriage and founding are midnight's work). Goods cannot
  start before word, because a household learns another place's offers only from a member at a
  seller's door or from someone heard at a hearth (content [reports]; population/places.rs
  share_reports :188). Order: word, goods on foot, dues, wheels and boats, `tell`. WALKING GRID:
  yes, make it a slice of its own now and strike it from B12. It is exact, small and shares no agent
  code. It is the largest cost outside household days, but only 102.9 of 3,648 CPU ms a midnight
  (about 2.8 %) at 6,001 people in 30 hamlets on 4,096 squared cells. The reason to do it is the
  clock hold on larger maps, not throughput. B12's own wait on B08 is not needed for its first
  commits. Its real wait is the ownership of resolution.rs: B06, then B29's mill trip, then L06.

### The choice, as the reader put it

How a trip to another place is lived in a household day. A: as an ordinary block at once inside the
  household's own day, like the mill trip. Simplest, but it touches places not yet lived that day,
  breaks L13's rule that effects on others are messages at B12's boundary, and `whole_counts` would
  round rare trips to never. B: a separate carrier step with its own gain, load and trips-per-pair
  number, as the spec says. Cheapest per day, but it is a second model of one thing with a fitted
  coefficient, which ADR-0032 forbids. C (recommended): journeys. The member's own weighings give
  the expected number of trips. One keyed draw a member a day takes at most one. Its minutes come
  out of the carrier's day. The far end is settled at the close of the day, in id order, by the same
  functions a Detailed trip uses. Why C: it keeps one model, conserves through the existing ledger,
  puts nobody in two places, costs in proportion to trips, needs no new coefficient, and is already
  the message boundary that L06 and L13 need.

### The sceptic's verdict, which stands

Take C, live the member's own weighed trips, with changes. A does reach into places not yet lived
  that day and breaks the message rule. B is a second model with a fitted number, which ADR-0032
  forbids. C is one model, conserves through the existing ledger, and fits L13.
As written it would go wrong in five ways, so I would change it:
1. Make the close queued work, one journey at a time in id order, able to stop and be saved. It must
  not be one step at 22:00.
2. Charge the trip's minutes, energy and company to the day when it is drawn, then put the person's
  energy rate and company back after the journey is lived.
3. Draw from SHARED plus journeys on foot, not from every option weighed. Take the walk's time from
  the travel field.
4. Bound what is told and held about other places before word is switched on.
5. Do not let a parked carrier read as still fetching, and let a cart errand fall back to the walk.
On what lands first alone: the paired reading of a many-settlement world, which needs no change to
  the simulation. Then one batch with word as its first commit and goods on foot as its second. I
  would not land word by itself. Dues follow cheaply. Put work seen elsewhere, vehicles and `tell`
  on the deepen-later list or with B13 or B25. Keep the edge with Detailed places in the first
  batch, since the watched town is always at that edge.
On the walking grid: strike it from B12, but do not open a slice for it now. It is 2.8 % of a hold
  that L06 must break up anyway, and a wet map may gain nothing. Add a count of days the ground
  changed to the live bench. If quiet days are common, make it a small commit in L05a that mends
  only the changed cells; otherwise leave it to L12, which already plans it.
On readiness: I agree that code waits for resolution.rs, and L06 before B12 is the better order.

### Refuted: do not build from these claims

- **Claim:** What lands first alone is word, as a step on its own (visits before goods). **In the
  code:** The order of work is right, but landing word alone is not neutral. Once a household holds
  any report, its weekly review anchors its asking prices on what fetching from elsewhere would cost
  (kernel/crates/civ-agents/src/population/market.rs:1142-1157, replacement_cost :2461) and plans
  errands to sell (:1209-1290). With Fetch still not taken, home prices would lean on goods nobody
  can bring, and errands would be planned and thrown away every week. Word can be the first commit,
  but word and goods on foot must land in the same batch.
- **Claim:** Expected trips n = waking minutes in the part, times the option's probability, over the
  mean minutes of all options weighed. **In the code:** This is the wrong pool. The planned options
  include sleep, eating, fetching water and vehicle trips. `shares` drops those before it takes
  probabilities (resolution.rs:351-386), and the waking minutes already leave out meals and the
  night. Using every option weighed makes n too small, because probabilities() is a softmax whose
  temperature depends on the pool (decide.rs:3092-3118). The pool must be SHARED plus the journeys
  on foot, with vehicle options left out.
- **Claim:** Under whole_counts a rare trip is lived never. This is the reason for the draw, and
  proof 2 expects never. **In the code:** The need for a draw stands; 'never' does not. whole_counts
  gives a spare repetition to the largest remainder (resolution.rs:317-341). The unit test there has
  a once-a-day option wanted 0.4 times lived once whenever it is the largest remainder beside 1.3.
  So a rare option may be lived every like day or on none. A twin scene that asserts 'never' could
  fail for the wrong reason. Assert the frequency under the new draw only.
- **Claim:** At the close: walk, settle, walk home, park. The traps are listed, and the closing step
  is safe after every place is lived. **In the code:** The worst trap is missing. start_walk sets
  p.company to 0 (population.rs:8299) and end_step sets the burn rate to idle (population.rs:9110).
  The day's energy rate and company were already set when the person was lived (resolution.rs about
  :980 and :1049), and the next midnight settles the whole day at whatever stands. A traveller would
  therefore burn idle energy and count as alone all day, become lonelier, and visit more. The code
  already hit the energy half of this and saves and restores the rate for water trips
  (resolution.rs:983-1030). Journeys must restore both, and the walked and visited minutes must go
  into the day's energy and company sums when the trip is drawn.
- **Claim:** One fetch a household a day, by one explicit rule, settles the 'another member goes'
  matter. **In the code:** Parking keeps the last activity's number (`def: p.act.def`,
  resolution.rs:624). The check at population.rs:6715-6732 reads only that number, and so does the
  vehicle check in population/boating.rs about :865-880. A carrier parked after a journey still
  reads as fetching the next day, so every member weighed before that carrier's own next block is
  refused with AnotherGoes. A parked person must not count as going, or the number must be cleared.
  The proof needs two fetches on two days running by different members.
- **Claim:** C costs in proportion to trips. The scaling risks named are route searches, travel
  fields and record_convergence. **In the code:** Spreading word starts tables that grow with
  places. PriceReports keeps one row per market, good and payment for each household, with no cap
  but 120 days (reports.rs PriceReport::key, note :300, prune about :363-380). share_reports walks
  every row the teller holds and makes a keyed draw for each row that is newer, at every meeting
  (places.rs:188-270). best_fetch, plan_errand and replacement_cost walk them again. visit_options
  does a linear search of all settlements for each known place, at each weighing
  (places.rs:367-420). My arithmetic, as an upper bound: 300 places x about 100 rows x about 56
  bytes is some 1.7 MB a household. None of this shows today in fully resolved worlds, because
  reports age out there.
- **Claim:** The close of the day is one step, run once L06's queue is empty, and is already the
  boundary L06 needs. **In the code:** L06 finishes the queue by 22:00 and its proof allows no hold
  over 250 ms at 50,000 people in places of 2,000 (docs/briefs/live-scale-slices.md, L06). Living
  every journey in the world in one step at 22:00 brings back a hold of the kind L06 removes, with
  new door-to-door route searches inside it. The close must be queued work that can stop between
  journeys, in id order, and saved. The place facts worked out once a day must then be saved or
  exactly recomputable.
- **Claim:** Leave out options by boat, cart or ride at first; that is only a smaller scope. **In
  the code:** It switches off some trade that would go on foot. plan_errand keeps one errand and one
  way for it, whichever keeps the largest share (market.rs:3185-3215), and errand_trip returns only
  that way (market.rs:3409-3500). A household with a cart will often hold a cart errand, so in
  household days it would run no errand to sell at all. When the way is by vehicle, fall back to the
  walk with a hand load if priced on foot, and count what is left out. Purchases for its own need
  (best_fetch, :2743) are always on foot and unaffected.
- **Claim:** The walking grid should be its own slice now, struck from B12, comparing one derived
  key and sharing the ground if equal; the proof is a count of nought full grids on days with no
  class changed. **In the code:** The figures held, but the case for doing it now is weak. The lap
  is 102.9 of 3,648 ms, 2.8 % of the midnight, and household days are 3,464 ms of the same hold. The
  key is for the whole map, so one ford or one flooded cell anywhere costs the full relay. The plan
  recorded this trouble on 2026-11-19: in a wet world a day's flood changes thousands of cells
  inside the walk from both hearths, and a related way of keeping travel fields would have kept none
  of 939 (PROJECT_PLAN.md:19362). The scout did not cite it. The proposed count passes even if such
  quiet days never come. live-scale.md's L12 already plans the grid 'worked only where something
  moved'.
- **Claim:** ADR-0032 is silent on where a fetch settles, so A, B and C are open. **In the code:**
  Section 4 of decisions/0032-resolution-per-settlement.md already says that 'a household-resolved
  fetch within reach of its settlement is a block whose goods are in its stores when applied'. That
  is option A for a fetch, and it sits badly with section 2's list of what is not taken. C may still
  be better, but the amendment must replace that sentence, and the scout does not mention it.

### Left out by the reader

- SINKS IT: the traveller's energy rate and company are overwritten at the close, so everyone who
  goes burns idle energy and counts as alone all day. Required scene: a visitor's energy over the
  day is higher, and their loneliness lower, than a twin who stayed at home.
- SINKS IT AT SCALE: price reports and known places grow with the number of places. Give the coarse
  rule in the word step: hold and tell only reports of markets a household could reach by its own
  ways, or a small cap of the newest. Make visit_options look settlements up by id. Bench report
  rows and MB a household at 10, 30 and 45 hamlets, because the scout's cost proof reads only CPU.
- LOOKS BUILT, CHANGES NOTHING: a scene with two well-placed villages passes while large worlds
  hardly trade. No one has read how often visits and fetches happen even in Detailed worlds. Do the
  paired reading first, and set beforehand how few trips would mean the scoring is at fault in both
  modes, as was done for the mill trip.
- LOOKS BUILT, CHANGES NOTHING: Fetch taken while the stale 'another goes' number, or a cart errand,
  quietly refuses it. Count refusals by reason in the bench: another goes, no report, vehicle way,
  out of time.
- Time taken must come from the travel field (reach.seconds_to), not option_minutes, which is a
  straight line at off-trail pace (resolution.rs:221-236). A winding route makes the real walk
  longer than the time taken from the day, so 24 hours would not add up. If the real route is longer
  at the close, or start_walk finds none, say what the person did instead and count it.
- The day blocks shown to the observer need a journey block (resolution.rs, day_blocks), or a page
  shows someone at home while the record has them trading elsewhere.
- Under L06 a pending journey can lose its ground before the close: the carrier or seller dies, a
  household moves, a place becomes held Detailed, or the mode switches. Each needs one stated
  outcome and a save scene in that gap.
- Word across places also carries sickness (the `met` list in keep_company), and what people saw of
  other places feeds residence and giving-up choices. More moves by households giving up hold both
  ends Detailed (giving_up.rs:1975), which is the dearest way to live a place. Count places held
  Detailed per day before and after. That holds will rise is my inference, not measured.
- For the grid, first read on how many days the ground really changed, on the 30- and 45-hamlet
  benches over a wet season. Then mend changed cells in place instead of using a whole-map key. The
  hash over the whole ground is probably a large part of the 102.9 ms, but nobody has split that
  lap.
- Not checked by me: nothing was built or run. I did not read disease exposure, the ranking inside
  best_deal_among, trains or ferries in full, or how B06's final household loop will look. The
  memory figure for reports is an upper-bound calculation.

### Held when attacked

- Visits, fetches and carrying dues are weighed in a household day and then dropped: plan_day runs
  `decide`, which stops at the planning exit (population.rs about :7441), and shares filters
  NOT_TAKEN (resolution.rs:149-160, :371-378). No second carrier model is needed.
- Taking Visit off the list is not enough. Its effects are in start_work (population.rs:8317-8385),
  and enact never calls start_work (resolution.rs:1174 on).
- Fetch and Carry settle in end_step (population.rs:8825-8838), which enact does call. Goods bought
  on foot go straight into the buyer's store at the door (market.rs, settle_trade, the legs), so the
  ledger conserves them and no deposit is needed.
- settle_trade reads walking hours from the clock (market.rs:2230), which stands still at midnight,
  so the walked minutes must be passed in.
- watch_work sees only people with a Work step under way (population/knowledge.rs:957-1010), so at
  midnight it finds nobody in a resolved place.
- keep_company draws by person and minute (ties.rs, PURPOSE_HEARTH key), so a second session at the
  same midnight repeats the draws unless it has its own key.
- Per-visit costs are real: hearth_company returns every parked resident, `visited` reads each one's
  household, and note_sights filters every building in the world (ties.rs:97-157, places.rs:523 on,
  taste.rs:158-200).
- Gate C proves nothing here: its fixtures are founded with no neighbours
  (kernel/crates/civ-host/src/consistency.rs:268-269) and its ten rows (:79-126) hold no trade,
  visit, word or price.
- A trip is there and back in one day: visit, fetch and carry each allow at most 120 minutes a way
  (content/core/activity/visit.toml, fetch.toml, walk_owed_goods.toml).
- Household resolution is off in every new world (ADR-0032, amendment for slice DK; focus.rs), so
  default worlds should not change.
- LIVE is empty at this head and I found no content using a verb. On B06's branch it already holds
  Know, so the 'empty list' line goes stale when B06 lands.
- `flood_revision` rises at every update_floods, wanted or not (civ-land/src/lib.rs:848); the wading
  factor is one number, so depth class is enough for the ground; travel fields are 40.9 MB each on
  4,096 cells (l01/hamlets-full2.txt).
- record_convergence works over every pair of settlements and all their goods each month
  (market.rs:2532 on).
- A mill trip never leaves its settlement and belongs to B29 (mill-and-scale-prep.md). L01, B06, B17
  and L06 do share the files the scout names; B17 does not touch resolution.rs.

### Stale in the spec

- Spec: `NOT_TAKEN` at resolution.rs:142-153. Now :149-160, with 10 behaviours including Mill, which
  ADR-0032 section 2 does not list.
- Spec: `refresh_nav` at civ-sim/src/lib.rs:2302-2311. Now about :2338-2349.
- Spec: `update_floods` at civ-land/src/lib.rs:829-844. Now :834-849; `flood_revision` is raised
  every day at :848.
- Spec item 1, "grain to a mill and back": struck by mill-and-scale-prep.md. Mills serve their own
  settlement and B29 lives that trip.
- Spec item 2, "People whose move is decided go": already true. Ordinary moves, marriage and
  founding are midnight's work. `Behavior::Move` is only a giving-up household's walk, and
  `moves_hold` (population/giving_up.rs:1975) keeps both ends Detailed for it.
- Spec save line, "trips under way": visit and fetch are at most 120 minutes each way, so a trip is
  there and back the same day. Nothing spans a midnight save. Only L06's half-lived day needs the
  pending list saved.
- Spec NUDGE, trips per pair of settlements: not needed, and a fitted coefficient ADR-0032 forbids.
  Keep it as a reading.
- Spec proof, "Gate C no worse": proves nothing here. consistency.rs founds its two fixtures with no
  neighbours, and its ten rows hold no trade, visit, word or price.
- `tell`: the name parses (effects.rs `Verb::Tell`), but `LIVE` is an empty list and content using a
  verb outside it is refused (E3012). Nothing in the simulation reads it.
- Implied by the spec, that taking Visit off the list is enough: false. A visit's effects
  (`visited`, company at the hearth) are in `start_work` (population.rs about :8317-8385), which
  `enact` never calls. It would give a walk and no word. Fetch and Carry settle in `end_step`
  (:8825-8838), so they do work through `enact`.
- The test at civ-sim/tests/resolution.rs:443 and the unit test at the foot of resolution.rs state
  today's list and must change with it.

### Steps (as the reader had them)

- 0. OWN SLICE, now. Walking grid. Hold the ground costs behind an `Arc` in `NavGrid`. When
  crossings and enclosures are unchanged, compare a derived key: each reach's ford open or shut, and
  each wet cell's depth class (none, up to 0.5 m, over 0.5 m). The shallow factor must be keyed
  exactly if it varies with depth. If equal, make a new grid with new revision numbers sharing the
  ground: no 64 MB copy, no hash. Leave `flood_revision` alone. Debug builds lay the full grid and
  compare. Drop it if the lap does not fall.
- 1. Reading only: the paired many-settlement measure in civ-host. Record Detailed and household
  figures before any change.
- 2. Rare options, pure code and unit tests: from the weights, waking minutes and part length, the
  expected trips n; one keyed draw (seed, own purpose, person, day, part) takes at most one a member
  a day. No caller yet.
- 3. WORD. New population/journeys.rs. Visit moves from NOT_TAKEN to a new list, JOURNEYS. A drawn
  visit takes its minutes from the part, any excess from the next, and is pushed as person,
  activity, target and minute. At the close, after every resolved place is lived, journeys are lived
  in id order: walk, `visited`, one company session, walk home, park. ADR-0032 amendment. The far
  place's facts (who was in company, how fed, spare food, homes, new buildings) are worked out once
  a day per place that receives someone.
- 4. Work seen elsewhere: the techniques worked in a place that day, kept as a small set as the day
  is lived, stand in for `watch_work`, which finds nobody at work at midnight.
- 5. GOODS on foot. Fetch joins JOURNEYS: one a household a day by an explicit rule, the walked
  minutes passed to `settle_trade` for the convergence record, then deposit at home. Leaving out
  boats, carts and rides.
- 6. The edge between a Detailed and a resolved place, both ways: a resolved visitor to a Detailed
  hearth meets that place's adult residents; a resolved buyer buys at a Detailed door, and the
  reverse.
- 7. DUES. Carry joins JOURNEYS; `hand_over` already does the rest.
- 8. Bench at 10, 30 and 45 hamlets, then 300 once L05a is in. Repeat step 1's paired reading.
  Record both.
- 9. Carts, boats and road rides: `enact` learns Haul, Paddle, Cross and Handle for journeys only.
  May be its own later slice.
- 10. `tell`: add it to `LIVE` with one reader, together with the first good that uses it. Better
  given to B13 or B25 than held here.
- DEEPEN LATER: journeys of more than a day, caravans, bands in skipped time, dangers and season on
  the road, arrivals drawn in a watched place, richer company pools, letters and wires in skipped
  time.

### Touchpoints

- kernel/crates/civ-agents/src/population/journeys.rs (new; replaces the spec's trade_step.rs): the
  draw, the list, the close, the per-place day facts
- kernel/crates/civ-agents/src/population/resolution.rs: SHARED :105, NOT_TAKEN :149, ONCE :165,
  `shares` about :353, `live_household_days` about :668-1062 (the draw after each weighing, the
  close at the end), `enact` about :1180, the unit test at the foot
- kernel/crates/civ-agents/src/population.rs: the visit effects in `start_work` about :8317-8385
  taken into one function both paths call; the "another member goes" check about :6718; one field
  for the list; `start_walk` :8197 used as it is
- kernel/crates/civ-agents/src/population/market.rs: `settle_trade` :2160, only the walked hours
  passed in. B09 owns this file in wave D and B17 edits it now
- kernel/crates/civ-agents/src/population/ties.rs: `keep_company` :161-304, a pool given to it and a
  key distinct from the home session
- kernel/crates/civ-agents/src/population/places.rs: `settlement_account` :164 and `visited` :523,
  taking the day's worked-out facts
- kernel/crates/civ-agents/src/knowledge.rs: `watch_work` :957. B06 edits this file
- kernel/crates/civ-agents/src/population/payments.rs: `hand_over` :333, unchanged, now reached
- kernel/crates/civ-sim/tests/resolution.rs :443 and new scenes; helpers `two_settlements` :31 and
  `five_settlements` :472
- decisions/0032-resolution-per-settlement.md: amendment
- Grid slice: kernel/crates/civ-world/src/nav.rs `with_decks_and_flood` :709-792 and
  `reuse_unchanged_ground` :800; kernel/crates/civ-sim/src/lib.rs `refresh_nav`
- Under L06 only: the pending list in L06's save section

### Risks

- Looks built and changes nothing: taking Visit off the list gives walks without word, and rounding
  gives rare trips never. Steps 2 and 3 exist for these.
- Cost that grows as visits times residents. `hearth_company` returns every parked resident,
  `settlement_account` weighs every household's spare food, and `note_sights` scans every building
  of the world, each per visit. Hence facts once per receiving place per day.
- Route searches are the one new cost not known: each trip is a new door-to-door pair. If it exceeds
  the budget, share one hearth-to-hearth route per pair of places.
- Memory: travel fields are about 41 MB each on a 4,096 map. At 300 places that is about 12 GB
  (arithmetic), so 300 needs L05a first. B12 does not enlarge a field.
- `record_convergence` (market.rs:2532) works over pairs of settlements times goods each month. 300
  places make about 45,000 pairs, so L10 must bound it.
- Key collisions: `keep_company` draws by person and minute, and every parked person is at midnight.
  Without its own key, a visitor's far session repeats the home session's draws.
- At the close a seller may be sold out: the hours are spent and the errand is counted as missed.
  That is honest, but could run higher than in Detailed worlds. Read it in step 8.
- Lived results will change in resolved worlds of several places: disease, takings, opinions and
  claims now travel by company, and food moves. Household resolution is off by default, so default
  worlds should not change.
- Order: earlier ids buy first. Declare it in the ADR. L13 needs it to be independent of threads.
- Merge conflicts: B06, L01, B29 and L06 all edit resolution.rs. If B12 goes before L06, L06 must be
  rebuilt on it, as live-scale.md allows.
- Two hours each way remains the reach. Places farther apart trade only through those between them,
  so sparse worlds may still trade little.

### Proofs

- Word: two resolved settlements, one household knowing the other place and holding kin there. After
  60 days a visit is counted, and it holds a report of a price there. Today both stay at none.
- Rare trips: a visit wanted 0.1 times a day is lived about 1 day in 10 over some hundreds of
  person-days. Under `whole_counts` it is lived never.
- Goods: grain to spare in one resolved place, hunger in the other. After a skip grain has crossed,
  payment has crossed back, and hunger is lower than in the twin with trade between places stopped.
  Today nothing crosses.
- Conservation: every good and every unit of money accounted for over the skip, with nothing
  unexplained, in step 5's and step 6's scenes.
- Nobody in two places: each carrier's day sums to 24 hours, no two blocks overlap, and home company
  that day leaves out the hours away.
- One fetch a household a day, with two members who would both go. It fails if the explicit rule is
  removed.
- Edge: a Detailed place and a resolved one trade and visit both ways. A resolved visitor to a
  Detailed hearth meets someone. Today it finds nobody at midnight.
- Exactness: digests unchanged for Detailed worlds, and for a resolved world of one settlement.
- Going on alike: a world saved at midnight, and one skipped in two cuts, end the same as one
  unbroken run.
- Dues: something owed at another place's hearth is handed over in a resolved skip. Today it stays
  owed.
- Cost: midnight CPU per person at 10, 30 and 45 hamlets does not rise with the number of places,
  and the whole is at most 10 % over the baseline.
- Grid: a count of full grids laid is zero over days with no ford or depth class changed, where
  today it is one a day. Digests equal, and the lap falls on the same bench.

### Not checked

- Nothing was built, run or tested. All proofs and cost claims for the new code are designs, not
  results.
- How often visits and fetches happen in Detailed worlds of many places, so whether resolved worlds
  would trade enough to matter.
- The cost of a route search per trip. The figures for 300 places are arithmetic from smaller runs.
- How many days a year the walking grid could be left alone: whether reaches near the ford limit or
  shallow flood cells change often. The 102.9 ms lap also includes vehicles ageing.
- Whether any good under content/later/invention carries a `tell` effect: my search for telephone,
  radio and press found nothing, and I did not read those files.
- Not read in full: ferry, boating, wagons, trains and notes code; duties and disease exposure; the
  ranking inside `best_deal_among`; population/word.rs; the errand rows in civ-host's trade.rs and
  neighbours.rs beyond their opening notes.
- The specs of B08 and B09 beyond the parts that touch this one, m9-lod.md beyond its opening, and
  wave-b-prep.md and wave-c-prep.md beyond searches. mill-and-scale-prep.md was read in part.
- The running builders' work was read as it stood earlier in this pass and may have moved. Line
  numbers are for 40163a77.
- Whether B06's or B29's final form of the household loop leaves room for the draw where it is
  placed here.

## L08. The viewer gets what it looks at

### State

Partly. Two pieces can start now in new files: the web's crowd drawing and the kernel's pure "people
  in a rectangle" reader. The wire, host and client parts wait for L01 to merge, then for B06 and
  L02. B06 has uncommitted edits in engine.rs, protocol.rs, frames.rs and tce_wire.fbs. L02 owns
  engine.rs, server.rs and messages.ts next. L08 needs no save number. It takes the next free wire
  number at landing: 1.127 if B06 (1.125) and L02 (1.126) land first.

### The choice, as the reader put it

How do people in view reach the client?
A. The client asks. A new additive query, GetPeople {rectangle, ids, limit}, is answered with
  PeopleInView {rows, true count, sampled}. The snapshot stays one payload for everybody: everyone
  up to 5,000 people, and above that a labelled, stable sample of 5,000 with the true total.
B. The host pushes, as the spec says: each connection registers a view, and entered, left and died
  rows travel on Delta frames.
C. The snapshot carries no people at all.
Recommended: A. It needs no view kept for each connection, no change to Hello and no guard for the C
  interface. Spectators may ask, because only Commands are refused to them. It passes through
  civ-ffi's `submit` unchanged, and old clients still draw a town. L01's bench put a whole snapshot
  of 20,002 people at 1,030,800 bytes (52 a person), so a full list of 10,000 in view is about 0.5
  MB, inside the 1 MB target without deltas. B sends less and encodes off the engine thread, but
  needs a Delta payload table, a list of viewers in the engine and two kinds of payload; put it on
  the deepen-later list. C breaks the old web page ("Nobody lives here"), the Unreal observer and
  civ-ffi/tests/api.rs.
Smaller choice: find people in view with one light pass over everyone for each request, not with
  kept settlement boxes. The pass is exact and simple. Boxes go stale as people walk, with no event
  to refresh them. Revisit before several hundred thousand people.
This departs from the letter of ADR-0028 section 5 ("people move to the delta stream") but keeps its
  substance ("the people in view... the rest by query"). It needs a dated note there.

### The sceptic's verdict, which stands

Keep the wire half of A, change where it is answered, and move the building fix forward.
**What is right in A.** An additive query beats pushed Delta views now, and an empty people list
  must never be sent to old clients. The sample may go in only after the web asks for its view.
**What would go wrong with A as written.**
- Each request walks everybody again on the engine thread, so the cost is people times viewers times
  ten a second.
- It cannot meet the slice's proof of 4 ms whatever the world's size.
- It gives nothing during a midnight hold.
- In Accelerated its rows may be of another minute than the clock shown.
**What I would choose.** At each publish the engine walks everybody once and makes a small plain row
  for each person. The position rule is applied there and nowhere else. The rows go out with the
  snapshot, shared, in `SnapshotOut` (which both server.rs and civ-ffi already hold).
- The snapshot's sample is cut from those rows.
- GetPeople is answered from the same rows by a helper in civ-host, called from server.rs `on_frame`
  (as HandOver already is) and from civ-ffi's `submit`. It does not go to the engine.
- Rows then always match the clock, panning works through a midnight, and a second viewer costs the
  engine nothing.
- `only_reads()` no longer decides the matter, but list GetPeople there anyway.
- By my estimate the table is about 2 to 3 MB at 50,000 people.
It still walks everybody once a publish, so the 1 ms proof at a million rows must be put on the
  deepen-later list openly. Later the walk can go settlement by settlement. The dated note in
  ADR-0028 section 5 is still needed.
**Order I would build.**
1. Now, in the web: the grid, the cut to the view and the pooled dots in view.ts. This helps every
  world of a few thousand. **Built 2026-12-24 as L08a (`claude/crowds-on-screen`), with the page's
  part of 3, buildings asked for less often. 2, the kernel's part of 3, and 4 to 6 are not built.**
2. Now, in the kernel: view.rs as pure functions over plain rows, with a test that they equal
  `person_briefs`. Do not touch people.rs until L01 and B17 are in.
3. After L01, and agreed with B21 and L09: plots found by id in `buildings_response`, and buildings
  asked for less often in large worlds. This goes before the sample.
4. After B06 and L02: the row table, GetPeople and PeopleInView with their minute, the totals, and a
  host cap on `limit`.
5. The web asks only when zoomed in, keeps view rows apart from the sample, and draws counts by
  settlement when zoomed out. Field and building pages stop reading who lives from the people list.
6. Only then the sample above 5,000. Then one watched run on the 50,000 save, with by-focus turned
  on and one midnight passed.
So the first landing that truly lets somebody watch a town at 50,000 is these six together, not the
  scout's first six. Until L06 it will still freeze for about a minute or more at each midnight in
  towns of 10,000 (an estimate), and the page should say so.

### Refuted: do not build from these claims

- **Claim:** Step 6 (after steps 1 to 5) is the smallest landing that lets somebody watch a town in
  a world of 50,000. The building fixes wait for step 7. **In the code:** Not shown, and probably
  false once houses stand. The page asks for every building on the map up to twice a second while
  buildings_rev moves (web/src/main.ts:190, 237-262). That number moves with each minute of work on
  any building (civ-sim/src/frames/buildings.rs:83-94, with work_h at 88). Each answer expands every
  building and searches all plots twice per building (626-628, 639-641). Where a gap rule is in
  force it also compares each building with every other and searches the plots for each one (222-240
  with civ-agents/src/rules.rs:147-159). It all runs on the engine thread, and the page then redraws
  every building (web/src/map/view.ts:920-928). Sampling people leaves this untouched. The id map,
  and asking less often or only for the view, belong before step 6. The cost at 50,000 is
  unmeasured. The bench world begins with few or no houses (my inference), so a first look could
  pass and hide it.
- **Claim:** Appending total living and total households to the Snapshot is what `livingHouseholds`
  (main.ts:1705) and the household pages need. Nothing breaks, only a number is wrong. **In the
  code:** `livingHouseholds` returns a set of ids, not a count (web/src/main.ts:1705-1707), and
  `tenureText` tests membership in it (web/src/fields.ts:56-61). With a sample of 5,000 in 50,000, a
  field whose household is not sampled reads 'nobody holds it now' or 'its tenant is gone'. A
  building's page says '(nobody of it lives now)' and loses its link (web/src/ui.ts:2141 and 2175;
  web/src/buildings.ts:419-431). `focusPerson` no longer moves the map for anybody outside the
  sample (main.ts:1815-1816). These are false statements about the world, in the new client as well
  as old ones. A total cannot mend them. The kernel must say it, for example a 'worked' flag and an
  eldest member on the field and building answers.
- **Claim:** Two viewers at 10 a second are fine at 50,000 by L01's figures; one light pass over
  everyone for each request is enough. **In the code:** L01's figures do not show this. Its table
  gives 4.6 ms at the median and 14.6 at most for 20,002 people all by household, and 9.0 and 21.0
  with one place Detailed (PROJECT_PLAN.md on claude/live-bench, about 13537-13541). A later log
  reads p50 9.82 ms at load 14 (scratchpad rev-l01/s10-1x-final.txt:35). Scaled up, that is about 11
  to 25 ms at 50,000 (my extrapolation). The plan keeps a whole pass for the snapshot's sample,
  unless `person_briefs` stops collecting and sorting everybody (frames/people.rs:45-90), and adds
  one per viewer. Each person costs up to two hash lookups in `day_block` (resolution.rs:442-453).
  The slice's own proof is 4 ms or less with 10,000 in view, differing by no more than 1 ms between
  20,000 people and a million rows (live-scale-slices.md:143). A pass over everyone cannot meet that
  by construction. The scout should have asked for the proof to be changed.
- **Claim:** The 50,000 world can be proved by `bench_live --workload towns --save-to`, loaded in
  the host and watched by hand. **In the code:** A loaded world does not keep which places live by
  household: 'A setting, never saved: a world loaded is wholly Detailed until it is set again'
  (civ-sim/src/lib.rs:1494-1510; the same for by-focus, 1512-1525). The bench sets it by hand before
  saving. Loaded in the host, all 50,000 are Detailed until the observer ticks the box and a
  midnight passes. That midnight is estimated at 75 to 115 s of household days, plus 7 to 15 s of
  the towns' own work, for towns of 10,000 (live-scale.md:104-105). The recipe must be: load paused,
  turn on by-focus, choose the town, then pass one midnight.
- **Claim:** The kernel reader can start now in a new file, needing only one `pub mod view;` line,
  while step 3 has `person_briefs` call the shared position rule. **In the code:** These two
  contradict. `person_briefs` is in civ-sim/src/frames/people.rs, which L01 changes heavily (84
  lines in its diff) and B17 changes too (branch claude/any-drive, about line 1027).
  observation.rs:137-140 would need the edit as well. What can start is view.rs with its own copy of
  the rule and a test that it equals `person_briefs`. Making the two one waits for L01 and B17 to
  merge.
- **Claim:** `spread` makes about 12.5 million comparisons at 5,000 people, so the 16.7 ms budget
  goes at 2,000 to 4,000. **In the code:** The formula is right only when everybody stands apart,
  which the scout does say. The code compares each person with the spots taken so far, not with
  every person (web/src/people.ts:141-153). A household at home is one spot, so at night 5,000
  people in about 1,000 homes make some 2.5 million (my arithmetic). The 2,000 to 4,000 range is a
  worst case. It is still the first thing to mend, and it does run twice a frame while following
  (view.ts:992-998 and 1069-1074).

### Left out by the reader

- No minute or world on the answer. Responses are framed with sim_time 0 (server.rs:466), and the
  client matches them by correlation only, never by epoch (client.ts:170). A reply in flight while
  another world loads would draw people of the wrong world. PeopleInView must carry its minute, and
  the web must check epoch and world id as `fetchTrips` checks its generation.
- Rows and clock can disagree in Accelerated. Snapshots wait for a midnight (engine.rs:2086-2091),
  but a query is answered partway through the day, so people would stand at mid-day places under a
  midnight clock.
- Panning during the midnight hold. The engine answers nothing for 15 to 27 s at 20,000 people, and
  an estimated 75 to 115 s in a 50,000 world of towns of 10,000. With one request in flight and a
  120 s timeout (client.ts:48), a pan or zoom in that time shows no new people at all. Today
  everybody is already in the browser, so panning still shows them. This is a new loss, not 'exactly
  as now'.
- The first view is the whole map: `show` calls `fit()` (view.ts:1203). So the first request is for
  everybody, and the client gets the limit's worth of rows on top of the 5,000 in the snapshot, ten
  times a second. The proposal gives no value for `limit`, no cap in the host (the client may ask
  for any number) and no rule for a far zoom. Zoomed out, draw settlement markers with their counts
  and ask for nobody. That is cheap and the numbers are already sent.
- Merging the two lists. `setPeople` replaces the list and prunes routes at every snapshot. If the
  sample is passed to it, people flicker between a tenth and all of the town, and routes are thrown
  away and fetched again. View rows must be held apart from the snapshot's rows.
- Panels-only mode, used inside Unreal (main.ts:54, 1670, 2514), has no map and no rectangle. It
  must still ask by id for the person selected and followed.
- The town must be the focus to look alive. Only a Detailed place has walkers; away from it people
  stand at their day's blocks. Selecting a person or a settlement sets the focus, but panning does
  not (main.ts:216-221, 1645-1651). Panning to a town shows people who jump, so the page should say
  so and offer 'live this place in detail'.
- What would look built while changing nothing: the grid and the sprites (steps 1 and 2) with tests
  on made-up points, while the snapshot still sends and decodes everybody. A test with a lowered
  limit on a small world would also pass. It would not exercise buildings, fields, the chronicle or
  midnight. Ask for one real run on the 50,000 save after houses stand, recording engine time by
  request kind, bytes a second and frame times.
- Chronicle: a page joining a large, old world reads the whole of it, 256 entries at a time, copies
  the array and renders the page after each batch (main.ts:113-148). The kernel scans from the start
  of the chronicle for each batch (people.rs:768-778). The scout puts this on the deepen-later list,
  but it can stall the page at joining. A cheap answer is to ask only for the newest entries first.
- `peopleOnScreen` is used by e2e/people.spec.ts and e2e/building.spec.ts. If the drawing hook cuts
  it to the view, those still seem to hold, but `briefs()` and `state().people`, used by many specs,
  must stay the snapshot's list.
- Not checked by me: any timing, since nothing was built or run; PixiJS sprite cost; the size of a
  GetBuildings answer at 10,000 homes against the 64 MiB frame limit; whether an old client handles
  every other page in a large world; the contents of the builders' uncommitted work beyond file
  lists and some hunk headers.

### Held when attacked

- The path out and the click back are as traced: engine.rs `publish` 2098, snapshots at most every
  100 ms, `snapshot_payload`, client.ts `onFrame`, `personBriefs` (messages.ts 4029), `setPeople`,
  `drawPeople`. GetPerson works by id with no snapshot row (frames/people.rs:1746). One slip: the
  match on requests is in `fn request` at engine.rs:463, not in `handle`.
- A Query reaches the engine from a spectator and a Command does not (server.rs `on_frame`: only
  `kind == Command && !drives` is refused).
- Leaving GetPeople out of L01's `only_reads()` would rehash the three page numbers at every
  request: `handle` calls `kept.renew()` for whatever is not listed (engine.rs 456-470 on
  claude/live-bench).
- The Delta frame has an envelope kind and no payload table; the web client drops it in `default`,
  and it is an ordered kind (commons-wire/src/lib.rs:39 and 111; client.ts `onFrame`).
- civ-ffi's `submit` forwards any decoded request and `poll` returns the answer, so a new query
  needs no ABI change. Its test does wait for a non-empty people list
  (civ-ffi/src/kernel.rs:452-468; tests/api.rs about 371).
- An empty people list makes the web say 'Nobody lives here' (web/src/ui.ts:2280-2320). So the order
  'web asks first, host samples after' is right, and option C is rightly refused.
- view.ts is free: L01's diff does not touch it, and B06's, B17's, F01's and l02a's uncommitted file
  lists do not include it. B06's open changes are in protocol.rs, engine.rs, tce_wire.fbs,
  frames.rs, main.ts and ui.ts, as said. Only an old branch, claude/building-page (4 December),
  changes view.ts.
- 1,030,800 bytes for 20,002 people, 52 a person, is in L01's log. So 10,000 rows are about 0.5 MB,
  or about 0.8 MB with a sample of 5,000 beside it.
- `trips_response` refuses more than 256 ids and scans every living person for each query
  (people.rs:709-727), and the web asks one batch at a time (view.ts 1008-1024). Unreal asks for all
  missing routes at once and shows the length of the list as the population (ObserverMode.cpp about
  135 and 198-211).
- A grid can give exactly the same places as `spread` for the same input, if it takes the earliest
  spot among the nine cells round a point.
- SettlementBrief.population is already on the wire (id 4), and PixiJS is 8.22.0
  (web/package.json:16).

### Stale in the spec

- 'The Delta frame, which exists and is unused': only the envelope kind exists (commons-wire
  FrameKind::Delta = 4). tce_wire.fbs defines no payload table for it, the web client drops it, and
  it is an ordered kind, where a gap means asking for a snapshot again.
- Snapshots at 24 to 37 ms: with L01, 20,002 people measured p50 4.6 ms with all places by household
  and 9.0 ms with one place Detailed; longest 14.6 and 21.0 ms. These are single runs on a loaded
  machine.
- 'Every household scanned twice for each settlement': ended by L01's kept index; still true on
  batch-1224d until L01 merges.
- The live bench is civ-host/examples/bench_live.rs, not in civ-sim.
- 'Waits for B04': B04 has landed. The wire is at 1.124.
- 'Settlements with counts' as new content: SettlementBrief.population (id 4) is already on the
  wire.
- 'A click asks the engine': it already does, by id, through GetPerson. Only finding who is under
  the pointer is done in the browser.
- 'Knowledge, market and wealth numbers only for an open page': L01 now hashes them at most once a
  simulated hour. The larger cost left is that web/src/main.ts asks for the buildings, markets,
  firms, wealth, knowledge and progress answers whether or not their page is open.
- The spec's file list leaves out web/src/net/messages.ts, civ-sim/src/frames/people.rs,
  civ-sim/src/observation.rs (a second copy of the position rule), civ-schema/src/lib.rs and
  generated code, civ-ffi/tests/api.rs, and the e2e tests that count `state().people`.
- 'Each connection sends its rectangle' assumes the engine can tell viewers apart. It cannot:
  on_frame passes a request with no connection id, and the C interface reads the same snapshot
  channel unseen.
- ADR-0003's revisit trigger (64 KB of people, about 1,500) passed long ago, as ADR-0028 already
  says.

### Steps (as the reader had them)

- 1. web: crowd.ts and its unit tests, unused. No behaviour change.
- 2. web: view.ts draws through crowd.ts. Positions are worked out once a frame, cut to the view,
  spread by grid and drawn as pooled sprites; click, follow and vehicles use the same positions.
  Record frame times at 1,000, 5,000 and 10,000 in view.
- 3. kernel: frames/view.rs and tests. One position rule (day block, else position_at; trips hidden
  when Accelerated), which person_briefs then calls too. Snapshot bytes unchanged.
- 4. After L01, B06 and L02, wire and host: append GetPeople and PeopleInView; append the total
  living, total households and a sampled flag to Snapshot; add the Request to `only_reads()`. The
  snapshot still lists everybody.
- 5. web: decode the new parts. When the snapshot says it is a sample, ask for the visible rectangle
  plus a margin after each snapshot, one request in flight, always naming the followed and selected
  people. Counts shown to the user come from the totals, with a 'showing N of M' label. Until step 6
  a test-only limit exercises this.
- 6. host: above 5,000 living, the snapshot carries the sample. Must land after step 5. This is the
  smallest landing that lets somebody watch a town in a world of 50,000. Add the note to ADR-0028.
- 7. web: ask for whole-world pages only while their page is open; buildings and fields redrawn only
  for the view. Agree with B21 (buildings.ts) first. kernel: find plots through an id map in
  buildings_response in place of the linear searches near lines 222, 285, 685 and 698; exact, and
  already L09's first commit, so whoever comes first takes it.
- Deepen later: pushed Delta views with entered, left and died; encoding off the engine thread; kept
  settlement boxes and a list of people between places; counts by map tile; walk legs in the day
  block; the chronicle by pages; routes sent with the rows; buildings and fields by tile (L09);
  Unreal on the new query.

### Touchpoints

- The path out: Person.trip or day_block ->
  kernel/crates/civ-sim/src/frames/people.rs `person_briefs` (about 46-90;
  collects and sorts everyone) -> civ-host/src/protocol.rs `snapshot_payload` (1087-1193) ->
  civ-host/src/engine.rs `publish` (2098; at most every 100 ms) -> watch channel ->
  civ-host/src/server.rs `connection` (about 320) -> web/src/net/client.ts `onFrame` ->
  web/src/net/messages.ts `personBriefs` (4028) -> web/src/map/view.ts `setPeople` (481),
  `fetchTrips` (1008), `drawnPositions` (1062), `drawPeople` (1069).
- The click back: view.ts `personAt` (1124) -> web/src/main.ts select and refreshPerson -> GetPerson
  -> server.rs `on_frame` -> engine.rs `Request::GetPerson` (559) -> frames/people.rs
  `person_response` (1746). It needs no snapshot row.
- kernel/crates/civ-schema/schema/tce_wire.fbs: PersonBrief 347, Snapshot 421
  (last id 26; 27 is proposed for L02's Pace), QueryBody and ResponseBody (append at the end). Then
  tools/gen-schema.sh with flatc 25.12.19, and civ-schema/src/lib.rs near 58 and 130.
- kernel/crates/civ-host/src/protocol.rs: the `Request` enum (26),
  `decode_request` (505), and L01's `only_reads()`.
- kernel/crates/civ-host/src/engine.rs: one arm in `handle` (452), beside
  GetPerson.
- kernel/crates/civ-sim/src/observation.rs: use the shared position rule; it has
  its own copy and an 8,000 cap.
- web/src/main.ts: snapshot handler 73-104, `followSelected` 1666 (drops a person
  who is not in the snapshot), `livingHouseholds` 1705, `focusPerson` 1815, test hooks 2136, 2442
  and 2444.
- web/src/ui.ts: 1687 (the selected person's block), 2141 (household members),
  2280 (the people list, which says 'Nobody lives here' for an empty list). B06 and L02 hold other
  parts of this file.
- kernel/crates/civ-ffi/tests/api.rs:371 needs a non-empty people list; the
  sample keeps it true. No ABI change.
- unreal/Source/TCE/ObserverMode.cpp: 198 reads all snapshot people, 207 asks for
  every missing route at once (the host refuses more than 256), 135 shows the length of the list as
  the population.

### Risks

- Where the web fails, by arithmetic and not measured. 5,000 people: `spread` compares every person
  with every spot taken, over the whole world, every frame, and twice while following: about 12.5
  million comparisons when all stand apart, likely over 100 ms a frame. The 16.7 ms budget would go
  at roughly 2,000 to 4,000 people. Rebuilding one Graphics with a circle and an outline for each
  person comes second. 20,000: `spread` is 16 times worse, and about 1 MB is decoded ten times a
  second. 100,000: about 5 MB a snapshot, ten a second, so decoding alone could fill the main
  thread.
- Older clients. An old web page and Unreal given a sample will state 5,000 as the population, and
  will drop a followed person who is outside the sample. Nothing breaks, but the number is wrong.
  The sample starts only above 5,000, which those clients could not draw smoothly anyway.
- Leaving GetPeople out of L01's `only_reads()` would rehash the three page numbers on every camera
  move, undoing L01.
- GetPeople as a Command would be refused to spectators. It must be a Query.
- Holds. L01 measured 15 s or more of engine time at 23:59 with 20,000 people. Until L06 and L02 the
  view freezes then, exactly as now. L08 does not fix midnight.
- People away from the focus are drawn from day_block, standing where the work is done, so they jump
  and do not walk. That stays until walk legs land.
- The rows come one round trip after the snapshot, and a fast pan shows an empty edge until the
  answer. Ask for a margin and keep the last rows until then.
- Routes come 256 a query, one query at a time, and `trips_response` (709) scans every living person
  for each. Many walkers in view at waking stand still until their route arrives.
- An Accelerated world publishes only at midnight, so the web must also ask when the camera moves,
  not only after a snapshot.
- The light pass costs each viewer a scan of everyone. Two viewers at 10 a second are fine at 50,000
  by L01's figures; not shown at 1,000,000.
- Vehicles and band lines whose people are outside the answer must fall back to their own position.

### Proofs

- Rows from view.rs equal the full person_briefs list filtered by the rectangle, field for field,
  for worlds that are Detailed, by household and mixed, and with people on trips crossing the edge.
  A box taken from settlement centres alone fails this.
- The true count equals the filtered length when the limit is lower, and a rectangle over the whole
  map counts everyone in `living()`.
- Named ids come back even when far outside the rectangle; dead or unknown ids do not.
- With 5,000 people or fewer, the snapshot's people vector is the same as before. With 5,001, it
  holds exactly 5,000 living ids, the flag is set and the total is 5,001.
- Two snapshots with no birth or death between them hold the same sampled ids. A sample by position
  in the list or by time fails.
- World digests are equal with a viewer asking every tick and with none.
- Asking GetPeople leaves L01's kept page numbers unhashed. Fails if it is missing from
  `only_reads()`.
- A spectator's GetPeople is answered. Fails if it is a Command.
- A civ-ffi test submits GetPeople and reads the answer through `poll`.
- Web unit tests: the grid spread equals the old `spread` on random and crowded points; 20,000
  points finish within a few ms, which the old one cannot do; 100,000 rows outside the view create
  no sprites.
- Playwright with a lowered limit: pan to a town, dots appear, a click opens that person, following
  continues past the view's edge, and the population shown is the total and not the sample.
- bench_live before and after: a view of 10,000 under 1 MB and within 4 ms of engine time. Then
  `--workload towns --save-to` for the 50,000 world, loaded in the host and watched by hand.

### Not checked

- Nothing was built, run or measured. Every web frame time is arithmetic; the engine figures are
  L01's recorded single runs on a loaded machine.
- The 50,000 `towns` workload has not been run in full, so publish cost, GetBuildings time and
  memory at that size are unknown.
- PixiJS 8.22's cost for each circle, sprite or particle was neither measured nor looked up.
- The contents of uncommitted changes in the builders' worktrees were not read, only their file
  lists. Ownership of view.ts comes from the prep briefs and those lists.
- About 50 other worktrees (agent-* and wf_*) were not checked for edits to view.ts or
  frames/people.rs.
- Whether every e2e test stays within 5,000 people; those I read are small worlds.
- The Unreal plugin beyond ObserverMode.cpp, and whether it is built against the current wire.
- Whether SettlementBrief already carries a household count that could replace the proposed
  household total.
- How people who belong to no settlement (moving bands) appear in every page that reads
  snapshot.people.
- The exact encoded size of one PersonBrief: 52 bytes is the whole snapshot divided by its people.
