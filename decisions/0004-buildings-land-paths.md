# ADR-0004: Building specs, land state and paths

Status: Accepted
Date: 2026-10-03
Milestone: M1
Amended: 2026-10-10, M5c slice AW: §4's walking ground changes with crossings (§7).
Amended: 2026-11-30, carrying the sheaves home: a field's reaped crop lies at the field until
carried, and the field keeps what is home (§8).
Amended: 2026-12-17, partial sowing: a field partly sown when its sowing window closes keeps
the share sown as a crop on part of the field (§9; save schema 229).

## Context

M1's people forage, cut wood, clear fields, build huts and wear paths into the ground (plan §7).
That makes four kinds of world state that will be saved for years and read by Unreal from M2:

1. **Buildings.** The plan's pipeline stores only a small `BuildingSpec` and derives geometry
   from it with `civ-grammar`, the same crate Unreal will call over FFI (plan §3.4).
2. **Land.** Wild food, game, fish and wood grow back and are used up; fields are cleared, sown,
   harvested and left fallow.
3. **Plots**: who has claimed which ground, for which use.
4. **Paths**: wear left by walking, which slowly becomes the first road network (plan §5.1).

Reports read: 11-03 (shape grammars), 01-12 (computational geometry), 10-03 (organic urban form),
10-09 (procedural city generation), 03-06 (ecology and foraging), 08-01 (forager and early-farming
economy), 10-01 (site selection), 03-02 (hydrology); 10-06 and 11-04 for hut sizes and labour.

Their main points:

- **Store realised decisions, not seeds.** A footprint chosen by its builder must survive grammar
  changes; re-deriving it from a seed after an upgrade silently rewrites history (11-03 §4.8,
  01-12 §3).
- **Expansion must be a pure function**, tested with golden hashes, and every part needs a
  construction stage (11-03 §4.1, §4.8, §5.2).
- **Integer coordinates** for anything with an exact boundary; floating point for drawing only
  (01-12 §4.1).
- **Habitat depends on content thresholds and seeded noise**, so rebuilding it on load could
  change which stocks a saved world has; store it (03-06 §5.1, 10-01 §5.5).
- **Wild stocks need one growth model with no respawn timers** (03-06 §1.1–1.3).
- **Path wear is path-dependent**: whether a trail survives depends on its history (hysteresis),
  so its state must be saved, while road polylines can be derived (10-03 §1.1, §2.2).

## Decision

### 1. Coordinates

- World positions on the boundary stay `f32` metres from the map's north-west corner, x east and
  y south (ADR-0001's `Vec2`).
- **Footprints and plots are integer centimetres** (`i32`), angles in 1/65,536 of a turn.

### 2. `BuildingSpec` and `civ-grammar`

- A spec holds what was decided: grammar id (content id), grammar version, footprint (`Round`
  centre and radius, or `Rect` centre, size and angle), storeys, up to eight integer parameters
  (eave height, roof pitch, door direction for a hut), material ids, a style seed, condition,
  and construction progress per stage. **The footprint is authoritative**; the grammar never
  moves it.
- `civ_grammar::expand(spec, rules) -> Expansion` is **pure**: no clock, world access or shared
  randomness. Any draw it makes is keyed by `(style seed, part path)`. The expansion lists
  **parts** (id, kind, construction stage, position, size, material slot), the outline, the
  door, the labour and material each stage needs, and derived facts (floor area, sleeping places).
- Stages are `foundation`, `frame`, `walls`, `roof`, `finish` (plan §3.4).
- Golden-hash tests pin expansions. A change to what a rule produces **bumps the grammar
  version**; existing buildings keep their spec and are expanded with the rules of their version.
- M1 has one program, the hut. Its rules are Rust code with every dimension taken from content;
  authored rule graphs arrive with grammar v2 (M3), when there is more than one program to share
  them.

### 3. Land

- **Habitat patches**: a grid of 128 m patches (16 × 16 terrain cells) with a habitat class and a
  richness value, computed when a world is created, and on the first load of an M0 save, from
  terrain, water, slope and height above the nearest stream, using content thresholds. **Saved.**
- **Stocks** (wild plant food, game, fish, standing and dead wood) live per patch and grow
  logistically with daily steps and a yearly climate factor. **Saved.** Nothing respawns.
- **Fields** are entities: a rectangle in centimetres, the household that works it, a crop, a
  stage, fertility, and the dates each stage started. **Saved.**
- **Plots** are claims: rectangle, use (dwelling, field), claimant, status (provisional, held,
  abandoned), dates. A plot outlives its building. **Saved.**

### 4. Paths

- **Wear** is a saturating value per 8 m terrain cell, kept in sparse 64 × 64-cell tiles, raised by
  completed trips along their route and decaying in closed form when read. Cells cross into and
  out of the **trail** state with hysteresis. **Saved** as `u16` wear plus a trail bit.
- Trail polylines and the junctions between them are **derived** on load and each month from the
  trail cells. Walking cost falls with wear, so used paths attract more use.

### 5. Settlement

- A **settlement** record holds its name (from a naming event), founding date and hearth
  position. Labels such as "camp", "hamlet" or "village" are inferred from what exists (plan §1),
  never stored as state.

### 6. Saves

New sections: `land` (patch classes, richness and stocks), `fields`, `plots`, `builds` (specs and
construction progress), `wear` (tiles), `settle` (settlements). M0 saves load with land computed on
first load and every other section empty.

### 7. Crossings change the walking ground (M5c slice AW)

- The walking grid stays derived and unsaved, but it is no longer the map's alone: the open
  crossings' spans are laid over it, each at its deck's walking factor (never slower than the
  cell is waded). It is built that way when a world is assembled, and built again whenever a
  crossing opens or gives way: the crossings keep a revision, the grid remembers the one it was
  laid from, and the simulation lays it again after any step that changed it.
- Routes, the landmarks that bound their search, and each settlement's travel field are kept
  against one routing revision, the paths' survey and the crossings' together, so a crossing that
  opens or falls is planned around at once rather than at the next survey (01-08 §4, §7).
  *(2026-12-25, slice L05a: landmarks are laid for the survey and the decks alone, not for each
  day's water; ADR-0028 §4.)*
- A walk under way over a crossing that gives way stops where the walker is; whoever is on it
  falls. No cached route crosses a fallen crossing.
- A diagonal step passes through one of the two cells at its corner, so it is walked no faster
  than the better of them allows and not at all when neither can be walked; a straight line
  through a corner is held to the same. Until step three of slice AW found it, a walker could
  step past a river running from corner to corner without wading it, and so cross a river too big
  to wade wherever it ran diagonally; wadeable streams were crossed that way dry.
- Crossings are records of their own in land, saved (schema 68), each with its spanned water cells
  in order, its banks, its members and its state.
- Each walk counts, for the walker's household, every river cell it wades (not walked on a deck),
  fading as what a household holds of the places it works does; this is what a household weighs
  a crossing by (step two, saved with the crossings from schema 69).

### 8. Sheaves carried home before they are threshed (amended 2026-11-30)

The owner's choice of 2026-11-30 ("go with your recommendations on all four briefs":
`docs/briefs/carrying-sheaves.md` option (a), loads of `carry_kg` 20 kg, sheaves left at the field
losing at the standing crop's rate once their days are up, the state saved). This ADR owns the
field record and the `fields` save section (§3, §6); no ADR names reaping and threshing, so the
change to them is recorded here.

- **Where the sheaves are.** A reaped field keeps two amounts of grain in sheaves: `sheaves_kg`,
  what still lies at the field, and `home_kg`, what has been carried home and waits to be
  threshed. Both are grain kilograms: a sheaf is grain and its straw (`straw_kg_per_kg`, 1 for the
  core's emmer), so a load of `carry_kg` kilograms of sheaf holds `carry_kg / (1 + straw)` of grain.
- **Kept on the field, not in a household store by crop.** The brief proposed "a household store
  of sheaves at home (kilograms by crop)". The field already names its crop and the household that
  works it, and its sheaves are threshed into that household's store with its lease's rent, levy
  and dues as before, so the sheaves at home are kept where their crop and household already are.
  The cost: a household's sheaves at home are not one pile it could sell or give before threshing.
- **The order of work.** Reaping leaves the sheaves at the field. A reaped field's task is
  `carry` (`FieldTask::Carry`, appended last; tasks are named, not coded, in content and saves)
  while any lie there, then `thresh` from `home_kg`. Threshing never reads sheaves still at the
  field. A field is in use (not between crops, held by its crop's household, kept by one that
  moves away) while either amount is above zero; when threshing finishes, both are zero and the
  field lies fallow.
- **Carrying is walked.** An hour of a capable adult's carrying moves `carry_kg / (1 + straw)`
  kilograms of grain over `(2 × walk + farm.carry_load_min) / 60` hours a load, by the walk the
  household's decisions read from home to the field; `carry_load_min` (2 minutes) is a design
  prior. Households weigh it as other field work, the walk to a session discounting it, its value
  the grain an hour of carrying and threshing brings in, its urgency the carrying left over the
  work the household can give before the first field's sheaves begin to spoil. Hired reapers carry
  for their employer as they reap for it: carrying counts toward the hands a harvest is short of,
  and once nothing is left to reap the carrying is offered for the custom's share of what an hour
  of carrying and threshing brings in.
- **Sheaves left at the field spoil.** Once `0.25 / standing_loss_per_day` days have passed since
  reaping (the grace a standing crop has before a quarter of it is lost, which farming and hiring
  already read), the sheaves at the field lose `standing_loss_per_day` of themselves each day;
  those at home lose nothing. A field whose sheaves are all lost there lies fallow. *Amended
  2026-12-03 under standing owner authority (plan §8 31, tenth item):* what still lies at the
  field once the grace and then `1 / standing_loss_per_day` days have passed (as long as a ripe
  crop left standing takes to be wholly lost, when it lapses) is lost, since a loss of a share a
  day never ends: remnants of 0.4 to 2.7 kg nobody walked out for held fields reaped for more than
  eighteen months in a lived world, their grain at home unthreshed and their settlement's harvest
  never in. The field then goes on to threshing what waits at home, or lies fallow.
- **Saves.** The `Field` table appends `home_known` and `home_kg` (ids 34 and 35) within the
  unreleased saves 221. A save without `home_known` (every save before this amendment) loads every
  reaped field's sheaves as at home, as they were then, so nothing reaped is carried again. On
  the wire (1.116, 2026-12-01) the observer's `sheaves_kg` reads both amounts together, as
  before, and the appended `home_kg` the part of it at home; a hired carrier's task is the
  appended `HiredTask.Carry`, no longer shown as reaping.

### 9. A share sown when the sowing window closes is kept (amended 2026-12-17)

`docs/briefs/partial-sowing.md`, approved as written under the owner's decision of 2026-12-17
(plan §9, "Pending questions settled as recommended", item 1). This ADR owns the field record and
the `fields` section, so the change is recorded here, as §8's was.

- **One field with a sown share.** `Field.sown_share` is the share of the field's area under its
  crop while it is sown: 1 for a whole field. At the midnight that begins the day after
  `sow_until_day`, a prepared field with a minute's sowing or more (`KEPT_SOWING_H`, a numerical
  guard) becomes sown with `sown_share = work_h / (sow_h_per_ha × area)`; less lapses as before.
  The share counts as sown on its last sowing day: a prepared field's `sown_day` is now the last
  day seed went in (`Field::work`), which a field that finishes overwrites with its finishing day
  as before. Its tending, water had and need start at 0, and its root zone at field capacity.
  The rest of the field holds nothing and is prepared again, whole, next season.
- **Crop against ground.** `Field::crop_ha` (area × share) is what the crop needs and gives:
  tending, reaping, the season's grain, the soil's limit, the flood loss, a ditch's gain and the
  water it delivers. The footprint, holding, soil pools, manuring and wealth stay whole-field.
  Nitrogen is still taken off per hectare of the field.
- **Harvest record per hectare sown.** `HarvestRecord.sown_share` keeps the share beside the yield,
  which is per hectare sown, so expectations learn the ground's yield; `HarvestRecord::kg` turns it
  back into kilograms for the readers that sum harvests (Gate C, the notables' gate, the soil
  report).
- **Saves: schema 229** (after 227, the start a world was created with, and 228, the founding
  groups' culture priors, both kept in `meta` and read with 226's people and land). `Field` appends
  `sown_share: float = 1.0` (id 36) and `record_sown: [float]` (id 37, beside `record`, since
  `HarvestRecord` is a struct). Both are stored as the share, not its complement as the brief
  wrote, so a share round-trips exactly; whole fields and harvests write neither. Refused: a share
  not in (0, 1], a share below 1 on a field not sown, a `record_sown` whose length differs from
  `record`'s or holding a share not in (0, 1], and any of these in a save before 229. Migrated:
  a save before 229 loads every field and harvest whole; a prepared field in it with sowing done
  takes the save's day as its last sowing day (its saved `sown_day` is last season's).

## Consequences

- A saved hut looks the same after any later grammar change, and Unreal can expand a spec with
  the same code the kernel uses for its facts.
- Land state costs about 0.3 MB per 16 km world plus a few kilobytes per village; wear tiles exist
  only where people walk.
- Content changes to habitat thresholds affect new worlds only.
- Forbidden from now on: geometry stored as authoritative state; seeds as the only record of a
  realised design; respawn timers; grid-wide sweeps over idle wear cells.

## Alternatives considered

- **A TOML rule language for the hut now.** It is the plan's direction, but with one program in M1
  it would be designed against a single example; it waits for grammar v2.
- **Habitat derived on every load.** Smaller saves, but a content change would silently remap the
  stocks of saved worlds.
- **Wear on a 1 m raster.** Truer path widths, but sixty-four times the cells and a second routing
  resolution; M1 draws trails as smoothed polylines instead, and the raster can be refined later.
- **An ID-stable road graph now.** Needed once roads are built and maintained (M3 onwards); in M1
  trails are only worn, so derived polylines suffice.

## M2 renderer geometry (2026-11-03)

Wire 1.107 appends `BuildingInfo.parts`: the existing grammar expansion's stable part id,
kind code, stage, integer-centimetre position and size, turn-unit angle, centidegree tilt,
and material slot. This is a derived presentation query, not a second saved design. Unreal
maps kind codes to cooked kit meshes and reveals them from the kernel's stage and progress.
It does not parse dimensions from descriptive prose or infer a new building specification.
No save format, grammar version, or generator version changes. Existing readers may ignore
the appended vector. Tests compare every emitted part with the kernel expansion exactly.

## Revisit when

- A second building program arrives (grammar v2), or Unreal needs part data the expansion lacks.
- People build or maintain roads deliberately, and road edges need identities of their own.
- Wear tiles or land stocks exceed 10 MB in a save.
