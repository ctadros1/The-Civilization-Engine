# Brief: a field partly sown when the sowing window closes

Status: **built on `claude/partial-sowing` (2026-12-17), save schema 229; to be measured alone
with its dashboard pair.** Approved as written under the owner's decision of 2026-12-17 ("All
other decisions I missed, go with what you recommend"; plan §9, "Pending questions settled as
recommended", item 1), with §10 settled as recommended. What was built, and where it departs
from the text below, is in §12, "As built". The owner approved the direction in principle on
2026-12-10, together with the save-format amendment it needs (plan §9, "The owner's decisions on
the review of 2026-12-10", item 2): at the window's close the share actually sown is kept and
grows, instead of the whole planting being discarded. Source: plan §8 36, thirtieth item (a); §8
37, "For the owner".

## 1. What happens now, and what it costs

- A field goes Fallow → Prepared → Sown → Reaped (`civ-land/src/fields.rs`). While it is
  Prepared, `work_h` counts the sowing hours done, and `stage_work_h` is
  `sow_h_per_ha × area`.
- **Seed goes in with the work, in proportion** (`Field::work`, task `Sow`): each hour of sowing
  takes `seed_kg_per_ha / sow_h_per_ha` kilograms from the household's store (emmer: 90 / 120 =
  0.75 kg an hour). A field whose sowing is 40 % done has 40 % of its seed in the ground.
- **The close lapses the field whole** (`Field::new_day`, at the midnight that begins day 126,
  6 May, for emmer's window 80 to 125): a Prepared field goes back to Fallow, with `work_h`,
  `tended_h` and `submerged_days` set to 0. The ground stays broken. The seed already sown, and
  the crop it would grow, are lost. Nothing records the loss.
- **The replay** (plan §8 36, thirtieth (a), read 2026-12-09): six windows a world from the saves
  of years 45 to 50 of homelab run 47607406345 (identity 3c, `f8f0d250`). Prepared ground was
  unsown at 60 of 65 settlement-closes: 56.75 ha in 227 fields, every one a quarter-hectare
  field. **37.3 ha of it was already sown in hectare-equivalents**, so **3.4 t of seed** (37.3 ×
  90 kg) went into ground that then lapsed whole, about 56 kg a close. By kind: mid-field with
  the holders at work on the last day, 110 fields (79 % sown on average); prepared in the last
  two days and under half sown, 45 fields; the last day too wet to work, 38 fields; a sliver at
  99.5 % or more, 19 fields; could have been finished but was not, 15 fields (90 % sown). No
  household lacked the seed to finish.
- **Not in this note:** the sliver (a field within a minute's work of sown and never finished)
  is a separate fault with its own fix (`8c9d4dc8`, `claude/unsown-fix2`; §8 37, third item
  (a)). Late preparing on the window's last days is §8 37's sixth item. Ground part-*prepared*
  at the close is also out of scope. It is Fallow, which `new_day` never lapses, so it keeps its
  preparing hours into the next window (noted, not changed).

## 2. What the research says

The research index (`research/README.md`) has no report on late sowing, partial stands or yield
by sowing date. What it has:

- **08-01 §1.2 and §1.3:** yield depends on "the area successfully prepared and planted, seed or
  planting material, soil, moisture, crop traits, weeds, and the timing of labor". Every
  operation has an `earliest_start`, a `latest_useful_date`, `labor_remaining` and a
  `delay_response`. "The crop should continue developing while labor is unavailable."
- **08-02 §1:** count *sown hectares* apart from *physical cropland*. **08-02 §2.1:** timely work,
  not annual labour, is the binding constraint. **08-02 §2.3** and **08-01 §1.2:** the seed
  needed is the planned planted area times the seed rate, a physical stock, not a share of the
  harvest.
- **Emmer's content** (`content/core/crop/emmer.toml`): 90 kg/ha of seed (08-02 §4.2), 900 kg/ha
  of yield (03-06 §2.7). Its sowing calendar and `late_sowing_loss_per_day = 0.005` are tuning
  values: "sown at the end of the window, a crop loses about a fifth".

Gathered for this note (outside the index; abstracts and extension pages, not read in full, so
plausible only):

- **Yield against sowing date.** For modern spring wheat in the northern Plains, extension
  services put the loss at about 1 % a day past the best date (University of Minnesota, "Late
  planting spring small grains") to 1.5 % (NDSU, 2013 news release, "Planting small grains late
  can reduce yields"). In cool weather the loss may be small or nil. These are whole-season
  figures: they include the hotter, drier grain fill that a late crop meets.
- **Emmer.** In one North American trial (ASA 2016 poster, "emmer, einkorn and spring wheat
  across planting dates"), emmer lost about 6 % from the first to the second planting date,
  against about 40 % for spring wheat. In another trial it lost 26 % against 41 %. Emmer kept
  more tillers per plant at late dates. So emmer tolerates late sowing better than modern spring
  wheat does. The content's 0.5 % a day, a fifth over the 45-day window, sits plausibly below the
  wheat figures.
- **Edges.** Outer rows of small cereal plots yield more than inner rows: by tens of percent and
  more where the plot borders an alley (*J. Agric. Sci.*, "Edge effects on yield, yield
  components and other physiological characteristics in cereals and oilseed crops", and the
  durum and barley trial in the same journal). The gain comes from less competition, mostly as
  more ears. It reaches into one or two rows, about 0.3 to 0.5 m.

What follows for a part-sown field:

- **It is a smaller field, not a thinner stand.** Seed goes in at the full rate on the ground
  that is sown (`Field::work`), so the sown share is a full stand on part of the field. The
  research on seed rate and plant density (tillering that makes up for a thin stand) does not
  apply.
- **The edge is too small to model.** A quarter-hectare field is 50 m × 50 m. A boundary one or
  two rows deep between the sown share and the bare ground is about 1 % of the sown area. Even
  at +50 %, that changes the share's yield by under 1 %. The bare prepared ground beside it is
  also where weeds come in first. No edge or density term is added (§3.6).

## 3. The design

### 3.1 Planted area: one field with a sown share (chosen)

**Chosen:** the field stays one record and gains a **sown share**: the share of its area under
its crop, 1 for a whole field. At the close, a Prepared field with sowing done becomes Sown with
`sown_share = work_h / stage_work_h`. The crop's own area is
`crop_ha = area_ha × sown_share`. A new accessor `Field::crop_ha()` replaces `area_ha()` wherever
the crop, not the ground, is meant.

**Rejected: split the field into a sown and an unsown part.** A field is an identity many records
point at:

- the holder and the lease (ADR-0007);
- the plan law that reserved it (ADR-0030);
- `left_by` (ADR-0018 §5);
- ditches (`Ditch.field`) and sewage farms;
- the soil's nitrogen pools and harvest record (ADR-0012 §3);
- the stubble bar's blocks;
- the observer's map.

A split would have to copy or divide each of these. It would cut the rectangle at a fraction in
whole centimetres, and add a field id every close. Fields would then fragment year on year unless
a merge rule put them back together, and nothing in the research or the model asks for one. A
share is one number, needs no geometry, and does not change who holds what.

**Kept whole-field:**

- the field's footprint, claims and holding;
- its soil pools: nitrogen is kept in kilograms a hectare over the whole field, and the next
  year's preparing works the whole field;
- manuring and the sewage farm's dung, spread over the ground;
- wealth's held and worked hectares, and ground per member when a couple settles.

**Scaled by the share:** everything the crop needs or gives (§3.5, §3.6).

### 3.2 Seed already spent

The seed stays in the ground, and **nothing is refunded**. It was taken from the store as it went
in. The share keeps exactly that seed: `sown_share × seed_kg_per_ha × area_ha` equals the seed
`Field::work` took for the field this season, because seed is proportional to sowing hours. A
share below **a minute's sowing** (`work_h < 1/60 h`: on a quarter-hectare emmer field, about
0.06 % of it, 13 g of seed) still lapses as now, so float dust makes no crop. Its seed is lost, as
all such seed is today. This floor is a numerical guard, not a tuning value, so it is a code
constant, not content.

### 3.3 Sowing timing

- **When the share counts as sown.** Today `sown_day` is set when sowing finishes, and the whole
  field then counts as sown on its last day: its timeliness (`CropParams::timeliness`), its
  ripening (`ripe_day = sown_day + grow_days`) and its water balance all start from it. The share
  is treated the same way. `Field::work` records the day in `sown_day` every time seed goes in,
  so a Prepared field's `sown_day` is **the last day sowing went on**. At the close, the share
  keeps that day. For a field that finishes, this is the finishing day, as now, so whole fields
  are unchanged.
- **One timeliness term and one water balance, nothing added.** The share's yield takes
  `timeliness(sown_day)` (0.5 % a day after 21 March for emmer) and its own water balance from
  `sown_day`, exactly as a whole field sown that day does. No term for being part-sown, late or
  thin is added.
- **Double counting.** Plan §9, "NUDGE: late sowing is counted twice in part" (2026-10-05):
  emmer's authored 0.5 % a day stood for everything a later season costs. The water balance now
  also charges a late crop for the drier weeks of July and August: 6.2 % of the authored 22.5 %
  in the valley (about a quarter) and 3.3 % on the coast (about a seventh). The kept share is
  exposed to that same overlap and no more: one authored term and one water balance, as any field
  sown that day. This design does not widen the overlap, and it does not net it out. Netting it
  out (for example, about 0.38 to 0.43 % a day of authored loss) would change every world's
  every field, and stays the NUDGE's (slice W's tuning). It is an open question (§10).
- **Where the water balance starts.** The land waters the day just ended before people's
  `on_day` turns the fields (`civ-sim` `lib.rs`: `land.advance_to_day(D − 1)`, then
  `people.on_day`). A share made Sown at the midnight that begins day 126 therefore misses the
  balance's start (`water_fields`, at `t == 0`). The close sets the share's root-zone water to
  field capacity (`land.weather.soil_water_mm`), and its need and its water had so far to 0.
  This is what ADR-0012 §6's migration assumed for a crop growing in an older save. From the
  next day the balance runs at `t = day − sown_day`, so the crop's coefficient (`kc`) is at the
  right stage. The days between the last sowing and the close (usually none to one; a few in
  the wet-last-day cases) go uncounted, at the initial coefficient of 0.4: a few millimetres of
  about 450. Declared, not tuned.

### 3.4 The remaining ground

The unsown share is prepared but unsown. **It lapses as a whole prepared field does now:** its
preparing is lost, and its ground stays broken. Inside the field it holds nothing and needs no
work. Nobody can sow it, because the window has closed. When the crop is reaped the whole field
goes Fallow, and next season the whole field is prepared again at `prepare_h_per_ha`.

**Rejected: stays prepared for next year.** A seedbed does not keep a year: weeds and the weather
undo it. Keeping it would need state for the share and a discount on next year's preparing,
which no report gives. **Rejected: decays slowly.** No figure exists, and lapsing is the existing
rule for prepared ground.

The field is not idle while its share grows (`lies_idle` is false while Sown). A reserving plan
law, building and the field-site search treat it as a sown field, as now.

### 3.5 Later work

Each of these takes `crop_ha` in place of `area_ha` while the field is Sown:

- **Tending:** `tend_h_per_ha × crop_ha` (`Field::task`, `tending`, `Field::work`'s `Tend`,
  `farm.rs`'s tending urgency and hours left, and the field's frame `share` in
  `civ-sim/src/frames/fields.rs`).
- **Reaping:** `stage_work_h` for Sown is `reap_h_per_ha × crop_ha`.
- **Threshing and carrying** follow the grain already: `thresh_h_per_kg` and `carry_h_per_kg`
  per kilogram.

So does every labour estimate and plan built on these:

- `Field::remaining_work_h` (tending and reaping left; the harvest to carry and thresh, from
  `expected_kg`);
- `FarmView::worth`;
- `reap_wage`, `reaping_offer` and hired carrying (`population/reapers.rs`);
- the tending and reaping urgencies;
- the hours short that hiring counts.

`farm::sown_ha` counts a Sown field at `crop_ha` (the protected seed then reads the share sown).
`farm::begun_ha` counts a Sown field at `crop_ha`, since its unsown share is no longer begun.
`plan_area_ha` needs no change: it plans from the yield expected per sown hectare (§3.6).

### 3.6 Yield

- **Proportional to the sown area, never a whole field's harvest.** `season_kg` uses `crop_ha`,
  so a share of 0.4 gives 0.4 of what a whole field sown that day, on that ground and with that
  water, would give. No edge or density effect is added (§2).
- **The soil's limit** in `harvest_kg` is `soil_kg_per_ha × crop_ha`: the share draws on its own
  ground's nitrogen, the pool being one figure a hectare over the field.
- **Nitrogen** is taken off per hectare of the field (`grown / area_ha`, `taken / area_ha` into
  the pools). The unsown share takes up none, so the mass balance holds.
- **The harvest record** is kept **per sown hectare**, with the harvest's sown share beside it
  (`HarvestRecord.sown_share`). Households' expectations (`expected_kg_per_ha`, ADR-0012 §4) then
  learn the ground's yield, not the share's: a field half-sown one year is not judged poor
  ground, and is not given up for new ground on that account (`farm.rs`, the shortfall a new
  field's site is weighed against).
- **Every reader that turns the record into kilograms multiplies by the share:**
  - `civ-host/src/consistency.rs`, Gate C's harvest;
  - `civ-host/src/report.rs`, `report_soil`.

  Leaving the record per field hectare instead would bias every expectation downward after a
  partial year. Recording per sown hectare without the share would overstate Gate C's harvest.
- **The flood loss** booked for a drowned crop (`population.rs`, `FloodLoss.kcal`) is the seed of
  `crop_ha`. The irrigation gain a ditch is weighed by (`population/ditches.rs`) is the crop's
  `crop_ha`.

## 4. Saves: the schema bump and the migration

The rule changes what a saved field means: a Sown field may cover part of its area, a Prepared
field's `sown_day` is the last day sowing went on, and a harvest record is per sown hectare.
Under AGENTS.md ("a change to a section's meaning bumps its version … and needs an explicit
migration") and ADR-0002 §5, this is a bump. Appending within the unreleased saves 221, as
earlier slices did, is not enough. Historical 221 saves exist and are replay inputs (§9).

- **`SAVE_SCHEMA_VERSION` 221 → 222** (`civ-schema/src/lib.rs`). `persist/agents.rs` gains
  `Schema::V222`. Loading 221 maps to `Schema::V221` through a new `SCHEMA_V221` constant, as
  220 is mapped now.
- **`tce_save.fbs`, table `Field`, appended:**
  - `unsown_share: float (id: 36)`: the share of the field's area not under its crop while Sown.
    Default 0 means whole. Stored as the complement so that whole fields write nothing.
  - `record_unsown: [float] (id: 37)`: for each entry of `record`, the share of the field unsown
    at that harvest. Absent or empty means every harvest was whole. Written only when one was
    not.
  - `HarvestRecord` is a FlatBuffers *struct* and cannot grow, hence the parallel vector.
- **Domain:** `Field.sown_share: f32` (1.0 whole) and `HarvestRecord.sown_share: f32` in
  civ-land. The schema types stay in civ-sim (ADR-0001).
- **Refusal, never repair**, for a 222 save. The load refuses any of these:
  - an `unsown_share` that is not finite, is outside [0, 1), or is above 0 on a field that is not
    Sown;
  - a `record_unsown` whose length differs from `record`'s;
  - a `record_unsown` entry outside [0, 1).
- **Migration from 221 and older** (in `decode_fields`, which is given the save's day from
  `meta`). Its output is written as a new generation, per ADR-0002 §5.
  1. Every field loads with `sown_share` 1 and every harvest record with share 1. This holds by
     construction: both appended values read their default of 0 unsown. It is also the truth,
     since the old rule never kept a partial crop.
  2. **A field already lapsed stays lapsed. No crop is revived.** A lapsed field was saved as
     Fallow with `work_h` 0, so nothing about the share it had is left to revive, and the
     migration reads nothing else. A historical record of a past year's harvests is left as it
     was.
  3. **A field mid-sowing in an older save comes under the new rule from the next close only,
     and changes nothing before it.** A Prepared field with `work_h > 0` in a save older than
     222 gets **`sown_day` set to the save's day index**. Its sowing went on at or before that
     day, and its saved `sown_day` is last season's, which the new close would read as a crop
     sown a year ago, ripe and lost at once. Sowing after the load writes the true day over it.
     If none follows, the share counts as sown on the day of the save, a few days late at most
     for the saves of 47607406345 (1 April, day 90). Prepared fields with no sowing done, and
     all other stages, are untouched. Until the close, the field lives exactly as before. At the
     close, its share is kept by §3.
- **The round trip** (save → load → save, identical raw section digests) covers a kept share and
  a record with a partial harvest.
- **Wire (optional, the same slice or the next):** `FieldInfo` appends the sown share (wire
  1.123), and the field's words say "emmer on 0.10 of its 0.25 ha, the rest not sown before the
  window closed". The web only shows the words. No content change.
- **ADR:** an amendment to ADR-0004 (it owns the field record and the `fields` section, as its §8
  amendment for carrying did), not a new ADR.

## 5. Cases

### 5.1 At the close

The close is the midnight that begins the day after `sow_until_day`. Emmer's window is days 80
to 125, so the close is the midnight that begins day 126.

| Field at the close | Now | Under this design |
|---|---|---|
| Prepared, no sowing (`work_h` 0) | Fallow, broken; no seed was taken | Unchanged |
| Prepared, under a minute's sowing | Fallow; its seed lost | Unchanged (§3.2's floor) |
| Prepared, partly sown | Fallow; its seed and crop lost | Sown, `sown_share = work_h / stage_work_h`, `sown_day` the last day sown; `work_h`, `tended_h`, need and water had set to 0; root zone at field capacity |
| Prepared, 99.5 % or more (a sliver) | Fallow; nearly all its seed lost | Sown at its share (0.995 or more); the sliver fix may finish it first |
| Sown before the close (finished) | Grows | Unchanged: `sown_share` 1 |

### 5.2 Save and reload

- **Mid-sowing, on the new build:** the share's `work_h` and `sown_day` are saved. A world loaded
  mid-sowing keeps the same share and day, and goes on alike.
- **After the close:** the share is saved as `unsown_share`. A world loaded after the close tends
  and reaps the same share, and records the same harvest.
- **Older saves:** handled by §4's migration.

### 5.3 Accounting

- **Seed:** the seed taken from stores for a field in a season equals `sown_share ×
  seed_kg_per_ha × area_ha`, to float precision. Nothing is refunded.
- **New report counters** (`Margins`, never saved): the seed lost in lapsed ground (only the floor
  and empty preparations remain), and the area kept part-sown at closes. The dashboard's
  **Harvest margins** row reports both. Reported, not graded: the owner's decision 6 keeps any
  new acceptance rule apart.
- **Area:** `crop_ha ≤ area_ha`, always. The sum of kept shares at a close equals the sown
  hectare-equivalents that used to lapse.
- **Harvest:**
  - a kept share's reaped grain is at most `sown_share` × what the same field would give whole;
  - its grain reaches the store by the existing path (sheaves at the field, home, threshed), so
    the ledger's goods totals and the leases' shares need no change;
  - Gate C and `report_soil` multiply the record by its share.
- **The dashboard's population and food accounting** (`accounting`, ADR-0018 §3, and the food
  rows) read births, deaths, moves and stores. The rule adds no flow of its own to them: grain
  that grows on a kept share is counted where it lies, as any harvest is. They move only because
  people eat that grain.

### 5.4 Household resolution (ADR-0032)

- **The close runs in `people.on_day`**, for every field in the world, before the midnight's
  resolution change takes effect and before the household day is planned (`civ-sim` `lib.rs`).
  So the rule is the same for Detailed, Accelerated and household-resolved settlements.
- **The day's plan sees the kept share** as a Sown field needing tending.
- **Sowing in a household block** goes through the same `field_work` → `Field::work`. It
  records `sown_day` and takes seed in proportion exactly as a Detailed session does.
- **A switch, including a focus change, at the close's midnight:** the close is applied first, so
  either side inherits the same kept share.
- **A switch mid-sowing:** `work_h` and `sown_day` are land state, which no executor holds.
- **ADR-0032 §3's switch invariants** (the same holder of every field; every good's total
  unchanged) are untouched. Both sides gain the same field state.
- **Gate C** (household against Detailed): the household day is known to sow less finely (§8 37,
  item 4; the owner's decision 4). It may leave more part-sown fields, which the rule now keeps,
  so Gate C's valley harvest gap may narrow. It is measured before and after on the same head,
  and its tolerances are not widened.

## 6. Acceptance scenes

Each is a test that fails with the rule turned off, and passes with it on.

1. **Empty at the close.** A quarter-hectare emmer field is prepared but not sown by day 125. On
   day 126 it is Fallow and broken, with no crop, and no seed was taken: as before.
2. **Partly sown.** The same field is 40 % sown by day 123, and nothing more. Passes when:
   - on day 126 it is Sown with share 0.4 and sown on day 123;
   - 9 kg of seed went in, and none came back;
   - its tending needs 40 % of a whole field's hours;
   - reaped, it gives 0.4 of what the same field sown whole on day 123 gives in the same world,
     within float precision, and never more;
   - its record reads the same yield a hectare as that whole field's.
3. **Fully sown.** A field finished on day 100 grows and is reaped exactly as before.
   - A short world lived through a window where every field either finishes or never starts
     sowing gives every section's bytes as before the change, apart from `meta` and the version.
   - So the rule moves nothing where nothing was part-sown.
4. **The floor and the sliver.** A field with half a minute's sowing lapses, as before. A field
   99.7 % sown is kept at 0.997 and is not sown further.
5. **Saved mid-sowing.** A world is saved on day 120 with a field 30 % sown, loaded, and lived to
   day 130. Passes when:
   - it matches the world lived straight through, in every section's digest;
   - save → load → save is exact.
6. **Saved after the close.** A world is saved on day 130 with a kept share, loaded, and lived to
   the harvest. Passes when it reaps the same grain as the world lived straight through, and the
   round trip is exact.
7. **An older save mid-sowing.**
   - A hand-built 221 save on day 90 has a field 30 % sown and last season's `sown_day`. It loads
     with `sown_day` 90 and share 1. It lives the window unchanged, and at the close keeps its
     share.
   - The kept 221 saves of 47607406345 (artifact 16355438543) also load, and are written again
     as 222.
8. **An older save after a lapse.** A 221 save of day 127 has lapsed fields. It loads with every
   lapsed field Fallow and `work_h` 0, and every harvest record unchanged. No field is Sown that
   was not Sown in the save.
9. **Refusals.** A 222 save is refused when:
   - a field that is not Sown is part-sown;
   - a share is outside [0, 1) or not finite;
   - a record share's length differs from the record's.
10. **Accounting.** Over a window in a small world, the seed taken from stores equals the shares
    sown times the rate, to 1e-6 kg. Every field's crop area is within its area. The ledger's
    totals balance, and the population accounting row balances.
11. **Resolutions.**
    - The partly sown scene lived household-resolved keeps the same share as Detailed, given the
      same sowing hours.
    - A switch at the close's midnight, and a switch mid-sowing, keep the share and pass
      ADR-0032 §3's switch invariants.
12. **The replay.** The 30(a) closes are replayed from the kept saves (years 45 to 50 of
    47607406345) through day 126, then through the harvest. Reported, not graded:
    - the part-sown ground kept (expected near 37.3 ha over the same closes, as lives differ
      after the first);
    - the seed lost at closes (expected near 0 against 3.4 t);
    - the grain reaped from kept shares;
    - that no kept share ripens before it was sown, and none was revived from a lapse before the
      save.

    Then a dashboard alone at identity 3c, against 47607406345: Population, Harvest margins, the
    notables' gate, and Gate C before and after.

## 7. What it is worth

At the replay's figures, about 0.57 ha a settlement-close is kept (37.3 ha over 65). At 900 kg/ha
and the end of the window's timeliness (0.775), that is about **400 kg of grain a close** before
ground, water and tending, and about **330 hours of work**:

- tending, 200 h/ha;
- reaping, 280 h/ha;
- threshing, about 70 h/ha;
- carrying, about 30 h/ha at 10 minutes.

## 8. Cost

Medium: two slices, then the measurements.

1. **civ-land:**
   - `crop_ha`;
   - the close in `new_day`;
   - `sown_day` recorded in `Field::work`;
   - `season_kg`, `harvest_kg`, `stage_work_h`, `tending`, `task`, `expected_kg` and
     `remaining_work_h`;
   - nitrogen per field hectare;
   - `HarvestRecord.sown_share`.
2. **civ-agents:**
   - `farm.rs` (`sown_ha`, `begun_ha`, the tending urgencies);
   - the flood loss;
   - the ditch gain;
   - the report counters.
3. **civ-sim:**
   - the schema (two appended fields, regenerated);
   - `Schema::V222`;
   - `decode_fields`' migration and refusals;
   - the field frame's tending share;
   - the observer's words, optionally with wire 1.123.
4. **civ-host:** Gate C's harvest, `report_soil`, and the Harvest margins row.
5. **ADR-0004 amended;** plan §7 and §9 records.

The tests are §6's scenes. The measurements are the chain, the replay, a dashboard alone, Gate C
and a node3 bench (the close adds one branch a field a day, so no cost is expected).

## 9. Risks

- **Every world changes.** More grain in years with part-sown closes means more food, and the
  smoke seeds, dashboard and gates move. The change must be taken alone, with its own dashboard
  pair, per the owner's priority on attributable changes.
- **Interplay with the held fixes:**
  - the sliver fix (`8c9d4dc8`) shrinks one kind of part-sown field;
  - the late-preparing item (§8 37, sixth) concerns ground prepared and left;
  - hired field work keeping the weather (`0126f842`) moves the wet-last-day fields.

  Each is taken or measured first, or with its own pair, so each one's effect is read apart.
- **Incentives:** none of the decision code anticipates keeping a part-sown share. Sowing is
  valued per hour against the field's whole expected crop (`FarmView::worth`). That is close to
  right now that every hour's seed grows, so no decision change is planned. If lived worlds show
  households preparing more ground late because part of it will be kept, that reads with item
  six.
- **Approximations declared:**
  - the share's timeliness and ripening from its last sowing day, as whole fields from their
    finishing day;
  - the water balance starting at field capacity at the close;
  - no edge effect;
  - one nitrogen pool a field.
- **Old replays:** a build before this change cannot load 222 saves. Replays of the kept 221
  saves load on both builds, so before-and-after comparisons start from them.
- **The double counting** of late sowing stays as the NUDGE left it (§3.3). The rule exposes more
  late-sown ground to it, about 37 ha over 65 closes.

## 10. Open questions for the owner

1. **Representation and bump:** one field with a sown share, and saves 222 with the §4 migration,
   rather than a split field, or appending within the unreleased 221. **Recommended:** as
   written.
2. **Timing:** the share counts as sown on **its last sowing day** (recommended, as whole fields
   count from their finishing day). The simpler alternative counts every kept share as sown on
   the close's day. That needs no change to `sown_day`'s meaning while Prepared, and no
   migration of mid-sowing saves, but it starts the share one or more days late and ripens it
   that much later.
3. **The double counting:** leave emmer's 0.5 % a day as it is (recommended now), or net out the
   water balance's share (to about 0.38 to 0.43 % a day). That changes every field in every
   world and belongs to slice W's tuning, not to this rule.
4. **The water start:** accept field capacity at the close (ADR-0012 §6's precedent), or have the
   land keep the day's soil water so the share starts from the ground it is in.
5. **The observer:** show the share in this slice (wire 1.123 and the field's words), or after.
6. **Order:** build after the sliver fix is measured (§8 37, third item (a)), and measure alone
   with a dashboard pair. Recommended.

## 11. Replay inputs kept

The saves read for §1 and to be replayed for §6 scene 12 are homelab run 47607406345's artifact
15990233483, "homelab-long-reports", about 383 MB, which expires on 2026-12-20. It holds
`dashboard.json`, `notables.json` and `saves/dashboard-1` to `-5`, each with eleven save
generations.

A scratch workflow run copied it on 2026-12-10, before it expired:

- **The run:** homelab validation run 48450629299, on the scratch branch
  `claude/keep-replay-inputs` (`abc940b8`, never to be merged). On that branch only, its
  `routing-check` job is a GitHub-hosted job that downloads the artifact by id with the job's
  token and uploads it again.
- **The copy:** **artifact 16355438543, "replay-inputs-47607406345"**, 383,017,233 bytes, 59
  files: the 57 originals, plus the source's metadata and the zip's SHA-256.
- **Integrity:** the downloaded zip's SHA-256 matched the source's digest (`a9b496c1…`).
- **Expiry:** 2027-03-10 01:42 UTC. That is the repository's longest retention: the repository is
  public, and its limit is 90 days. The upload asked for 400 days and was clipped, with a
  warning.

To keep the saves longer, run the same step again before 2027-03-10, or keep them as release
assets, which do not expire. Release assets are the owner's choice, as they are outward-facing.

## 12. As built (2026-12-17)

Built on `claude/partial-sowing` from `2ab8098c` (the sliver fix already on it), approved as
written under the owner's decision of 2026-12-17, §10 settled as recommended: one field with a sown
share and a save bump with its migration (Q1); the share counts as sown on its last sowing day
(Q2); emmer's 0.5 % a day unchanged (Q3); the root zone at field capacity at the close (Q4); no
observer words and no wire change (Q5); measured alone with a dashboard pair (Q6). One slice.

**What was built.**

- **civ-land.** `Field.sown_share` (1 whole) and `Field::crop_ha`. `Field::work` records the day
  in `sown_day` whenever seed goes in. The close (`Field::new_day`, which now takes the field
  capacity, and `Field::close_sowing`): a prepared field past its window with `work_h ≥
  KEPT_SOWING_H` (1/60 h) becomes sown at `work_h / stage_work_h`, its `sown_day` kept, work,
  tending, need and water had 0, root zone at capacity, submersion 0; less lapses as before.
  `Field::sowing_share` reads the share sown while prepared. `crop_ha` replaces `area_ha` in
  `task`'s tending, `stage_work_h` (sown), `tending`, `season_kg`, `harvest_kg`'s soil limit,
  `expected_kg` (sown) and `remaining_work_h`. Reaped, the harvest is recorded per hectare sown
  (`FieldSoil::harvested_sown`; `harvested` is it at share 1) with `HarvestRecord.sown_share`,
  nitrogen still per field hectare, and the share returns to 1; a sown field that lapses (left
  standing, drowned) or goes to the wild stocks returns to 1 too. A ditch waters the crop's
  area alone (`Land::irrigate`).
- **civ-agents.** `farm::sown_ha` and `begun_ha` count a sown field at `crop_ha`; the tending
  urgency and a tending session's hours left read `crop_ha`; the flood loss is the seed of
  `crop_ha`; a ditch's gain is weighed by `crop_ha`. Report counters (`Margins`, never saved):
  `sowing_kept`, `sowing_kept_ha` and `sowing_lapsed_seed_kg`.
- **civ-sim.** Save schema **229** (`SAVE_SCHEMA_VERSION`, the one constant to change if the
  number is taken at integration). Built with `persist::SCHEMA_SKIPPED` (227 and 228) refused;
  at integration on 2026-12-18 those were the start and the founding cultures, so the skip was
  dropped and `SCHEMA_V228` names the last before). `Field.sown_share` (id 36) and `record_sown` (id 37),
  generated code regenerated with flatc 25.12.19. The field frame's tending progress reads
  `crop_ha`. No wire change.
- **civ-host.** Gate C's harvest, the notables' gate's and `report_soil` read `HarvestRecord::kg`
  (and `report_soil` divides by hectares sown); the water report weights by `crop_ha`; the
  dashboard's Harvest margins row adds "N fields kept part-sown at a close, X ha under the shares;
  Y kg of seed lost in ground that lapsed". `bench_village --digest` prints the same counters.

**Where it departs from the text above, and why.**

1. **The saved value is the share, not its complement.** §4 named `unsown_share` (default 0)
   and `record_unsown`. Built as `sown_share: float = 1.0` and `record_sown`: a FlatBuffers
   default of 1 writes nothing for a whole field just as well, and the domain value is saved
   exactly. Stored as `1 − share` in `f32`, a share below one half does not come back bit for bit
   (`1 − (1 − s) ≠ s`), so a world loaded after a close would differ from the one lived
   straight through. The refusals read accordingly: a share not in (0, 1], below 1 on a field
   not sown, a `record_sown` of another length or with a share not in (0, 1], and any of them in
   a save before 229.
2. **Schema 229, not 222**, which is long taken (223 and 224 are claimed elsewhere; 227 and 228
   are the start and the founding cultures, kept in `meta`). Loading 226, 227 and 228 maps to
   `Schema::V226` (as built, before integration, 227 and 228 were refused).
3. **A share's tending, rounded.** `tended_h` is an `f32`, and a share's need (`tend_h_per_ha ×
   area × share`) is rarely one, so the hours could stop a hair short and the field ask to be
   tended for a crumb until ripe. For a share, within 1e-4 h of its need counts as tended. A
   whole field compares exactly, as it always has, so nothing moves where nothing is part-sown.
4. **The ditch's water.** Not named in §3.5: a ditch now fills the root zone of the crop's area
   only, as its gain is weighed by it.
5. **The migration's test save.** §6 scene 7 names a hand-built 221 save. Built against main's
   real schema-219 save (`tests/fixtures`) and a field of it made part-sown and published as 226,
   the newest older schema this build reads. The kept 221 saves of 47607406345 (artifact
   16355438543) are not in this container and were not loaded (§6 scene 12, the replay, is
   likewise not run).

**Scenes.** Each fails with the rule off (the field lapses to fallow at the close) and passes
with it on.

- `civ-land` units: a field 40 % sown on day 123 keeps 0.4 sown on day 123 at the close, 4 kg of
  10 in and none back, its tending and reaping 0.4 of a whole field's, its harvest 0.4 of the same
  field sown whole that day within the `f32` hours' precision and never more, its record the same
  yield a hectare; half a minute's sowing lapses, an empty field lapses, a 99.7 % sliver is kept
  at 0.997 and not sown further, a whole field sown before the close is untouched; a kept share
  left standing lapses whole again.
- `tests/sowing.rs`: the share is kept at the close, sown on its last day, root zone at capacity,
  its water balance running after, in a Detailed settlement and a household-resolved one alike
  (scene 2 and 11); a world saved on day 120 with a field 30 % sown goes on as the world lived
  straight through, every section alike to day 130, both keeping the same share (scene 5); a world
  saved on day 130 tends and reaps the same share, records the same harvest per hectare sown with
  its share, every section alike to the harvest (scene 6); the refusals (scene 9).
- `tests/old_saves.rs`: main's schema-219 save loads with every field as saved and whole, a field
  with sowing under way counting its seed as gone in on the save's day; a field of it made 40 %
  sown with last season's day, published as 226, loads so and at the close keeps 0.4 sown on the
  save's day, not ripe at once (scenes 7 and 8); at integration, 226 and 227 load alike and the
  228 save is the one lived to the close.
- `tests/roundtrip.rs`: every schema since 171 loads, but 223 and 224, refused (as built, 227 and
  228 were refused too, until integration).

With the close turned off (the field left to lapse, as before), the three new `civ-land` units and
the five new scenes fail; main's 219 scene still passes. Run with the rule on (simcheck): civ-land
lib 160, civ-agents lib 351, civ-sim lib 35, civ-host lib 112; scenes `sowing:: people:: hiring::
soil:: carrying:: giving_up:: roundtrip:: old_saves:: determinism::` 301, all passed.

**Measured (bench digests, against `2ab8098c`).** `bench_village --digest` with
`tools/ci/bench-compare.sh`'s flags, release:

- **village500** (days 59 to 149, through the close on day 126): every section identical but
  `meta`, which holds the wall-clock creation time and differs on every run. No field was part-sown
  at the close (0 kept, 0 kg of seed lapsed): scene 3 of §6, measured.
- **ten60** (days 60 to 100, before the close): `meta` and `fields` differ. The fields differ only
  in a prepared field's `sown_day`, now the last day seed went in: rebuilt with that one line
  disabled, ten60's every section but `meta` matched the base exactly.

Not yet measured: a dashboard pair at identity 3c against 47607406345, Gate C before and after,
and the replay (§6 scene 12). These need the homelab.
