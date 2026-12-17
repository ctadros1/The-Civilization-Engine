# Brief: salvage picked to sell

Status: **approved, built and taken** (measured 2026-12-17, plan §9 "Salvage picked to sell: measured and taken"; approved by the owner 2026-12-10, the review's item 10, "salvage
collected for sale on demand, keeping ownership, collection costs and material accounting";
built 2026-12-17 on `claude/salvage-sale` as option (a), plan §9 "Salvage picked to sell",
ADR-0044's amendment of that day). Proposed 2026-12-04, the owner's choice. Written by Claude under standing owner
authority for ADR-0038 §6's "salvage trades beyond what a recipe already takes". ADR-0044 (backlog
C, built 2026-11-01 and 2026-11-02) took up most of it. What is left is the question the plan has
carried since as the owner's: "picking salvage only to sell (ADR-0044 §2)" (§8 28, eighth;
§8 30). It would amend ADR-0044 §2, so nothing is built until the owner chooses.

## 1. The gap

- **What a recipe already takes, as built.** Salvage is the ash good or the scrap a tool names
  (`civ-agents/src/make.rs:629-655`). Two recipes take it: `forge_scrap` (1.1 kg of scrap and
  4 kg of charcoal to a kilogram of bar) and `fire_bricks_with_ash` (a quarter of the clay).
  Only the iron axe, hoe and sickle name `[scrap]` (0.6, 0.4 and 0.2 kg). As a tool wears, its
  scrap goes onto the holding household's heap (`make.rs:778`). Heaps and tips keep discards by
  good, and carrying, tipping and a round move them whole (`population/tips.rs:464`).
- **Who picks, and why.** A member sorts only its own heap or its polity's open tips
  (`population/picking.rs:36`). It picks only while its household wants the good: the option is
  dropped when `need_kg` and `tool_need_kg` are both zero (`population.rs:5675-5683`). It does
  not pick where a neighbour sells for fewer of its hours (`picking.rs:254`).
- **Who buys and sells.** Buyers buy salvage only toward what they keep (`population/market.rs:
  1465-1475`). Unmet demand is recorded, and making to sell weighed, for tools alone
  (`market.rs:1023-1038`, `:2985`). Only a posted round's keeper sells salvage nobody of its own
  wants: it sorts its cart for what its settlement is short of, and its fee may fall below zero
  (`population/rounds.rs:197`, `:253`, `:321`). That needs a cart, an open tip and homes.
- **What is lost.**
  - **Scrap on heaps where no round runs.** A household with a worn axe and no smith never picks
    its 0.6 kg, and nobody else may, so a smith next door short of bar cannot have it at any price.
    12-10 §1.6's link from discards to their users exists only through a round.
  - **Works' residues.** Slag, tar, ammoniacal liquor and sludge lie in the maker's store,
    offered by nobody (no own cost) and taken by no recipe (`good/slag.toml`: "later, as fill or
    way metal"). Residues take no room under a roof (plan, M11f first part), so ADR-0038 §3's "a
    holder over its store floor may carry ... residues to a tip" never fires.

## 2. What the research says

- **Salvage's worth follows substitutes and haul** (12-10 §1.6, §3, §4). London's dust went from
  bought to paid-for-removal once the brickfields were built over; rags fell to wood pulp.
  Salvage fractions are goods with market prices, and a collector's margin is 12-02 §5.5's.
  Recycling should compete with replacement and conserve the metal (07-05 §6.5).
- **Rubbish (rags, bones, metal, glass) is the sortable stream** (12-10 §1.2). Ash and cinder
  were brick material and fill; slag later went to road base. Residues are sold where a market
  exists, kept on works land, or carried to a site (§1.8, §5.7).
- **Taking what others leave is custom and law** (08-22 §1, §6; 12-02 §1.7). In England after
  1788, gleaning another's field was at the owner's leave; in France it was reserved for the poor.
  Workers are never a property of a group.
- **No figure exists** for sorting rates, earnings, scrap shares or salvage prices (12-10 §6).
  `sort_kg_h` (100 kg an hour) and scrap at half a tool's bar are ADR-0044's design priors;
  nothing here adds a rate.
- **Arithmetic on those priors.** After a year, a household of five's heap holds about 660 kg
  (0.5 kg a person a day, a 365-day half-life). One axe's 0.6 kg in it is 0.09 %. Picking it costs
  about 11 hours a kilogram, 6.6 hours in all, and welding then takes 2 hours and 4 kg of charcoal
  a kilogram of bar. Whether that beats smelting is each smith's own weighing.

## 3. Options

### (a) Picking to sell, as a tool is made to sell (Claude's recommendation)

A household with no use for a salvage good weighs picking it when others of its settlement want
it, by making to sell's test (08-04 §1.2: produce for funded demand).

- **Others want it.** A buyer short of a salvage good it keeps records the want at its weekly
  review, as tool wants are, while nobody of its settlement offers it. The want is worth the
  buyer's own picking cost, or else the hours the salvage way saves it against the first way to
  the material, as `way_to_material` reckons (`market.rs:3178`).
- **The household picks it** while the share it keeps, `1 − own picking hours × (1 + margin) /
  worth`, is above zero, taking no more than is wanted, a load, or what lies there.
- **It is sold** like any material held beyond what is kept: offered at the next review, asked at
  its own cost, and bought by the buyer's existing branch.
- **For:** it closes the commonest loss, scrap reaching a smith in a village with no tip. Every
  part exists: wants on record, the share kept, picking, offers and buying. Who picks follows
  `hour_kcal`, and nothing names a picker, a price or a trade.
- **Against:** it compares two households' hours, as making to sell does. Errands read unmet
  demand (`market.rs:2328`), so salvage may be fetched from other settlements: trade too, to be
  measured. Scrap is thin on a heap, so this may seldom pay, which would be a correct outcome.

### (b) Picking another household's heap

A member may sort a neighbour's heap, with leave or by open custom, as the first gleaning slice
allowed (08-22 §6). **For:** the smith reaches the scrap directly. **Against:** taking from a
heap at another's home is the crime model's question (trespass without leave, 08-22 §1), leave
needs a new exchange, the holder gains nothing, and many small heaps cost more hours a kilogram.

### (c) Works' residues into use and onto tips

A recipe would take slag as fill or way metal (12-10 §5.7) and tar as fuel. Residues would get
store room, and ADR-0038 §3's carrying of residues to a tip would be built. **For:** these are
the largest masses. **Against:** it is the largest change (way materials, residue room, every
works' floor), and it matters only where works smelt or make gas. It should have its own brief.

## 4. If the owner chooses (a)

- **Kernel.** The market's review records unmet salvage wants beside tools' (`record_unmet`,
  `market.rs:1092`). A `salvage_for_sale` pass beside `for_sale` gives the share kept for each
  salvage good the household does not keep, none while a neighbour offers it or the household
  holds a load to sell. The pick closure (`population.rs:5675`) takes a `sale_kg` beside its
  needs, and the decision (`decide.rs:1437`) loads it and weighs it under `Reason::ForSale`, as
  making to sell is. `pick_at` is unchanged: it already moves exactly what is carried and leaves
  disease where it lies. The order record tallies kilograms picked by good, for use and to sell,
  as `Order::gleaned` does.
- **Saves.** Unmet tallies are already saved by good (`civ-sim/src/persist/agents.rs:9300-9302`),
  so the new wants change no format. The tally is appended within saves 221 while it is
  unreleased, else in saves 222, migrated as "none counted".
- **Wire, web and content.** None: the activity's words already say "picking over refuse for
  scrap iron", its reason reads "to sell", and content API 243 stays (244 only if the owner wants
  a margin of salvage's own).
- **ADR wording.** ADR-0044 §2, amended: "A member may also pick a good its household does not
  want when others of its settlement want it and what they would give beats its picking hours
  with its margin, as a tool is made to sell; buyers' wants of salvage are recorded as tools'
  are." ADR-0038, an amendment to §6: "Salvage trades: taken up by ADR-0044 and its amendment of
  (date), picking to sell; residues' uses and their carrying to tips stay deferred."
- **Tests**, in the `salvage` target:
  - **The sale.** With no tip, household A holds 0.6 kg of scrap on its heap and has no use for
    it; smith B is short of scrap toward an iron tool. A picks, offers and sells it, and B welds
    it. The test fails without the new pass. Nobody picks where nobody is short of scrap, or where
    A's share kept is at or below zero.
  - **The mass sum.** Each day, the scrap and ash in every heap, tip, store, round load and carried
    load, plus what `forge_scrap` and `fire_bricks_with_ash` took on the books, equals the start.
    It counts the recipe's input: `forge_scrap`'s tenth lost to scale leaves no good yet.
  - **Save and replay.** A save taken mid-pick goes on alike. Where no household is short of
    salvage, `determinism` is unchanged and every section's digest equals the parent's on
    village500, three400, ten60 and gate100k; a world that differs is reported, with who picked to
    sell and why. Then the chain, the notables' gate, a long run (node3 if timings move).
- **Measure.** The gray Harvest margins row adds kilograms picked by good, for use and to sell,
  the share picked by households short of food, and the scrap lying on heaps and tips at the end.
  If the five worlds wear no iron tool through in fifty years, every figure is zero: that is the
  first reading. The M11d demo world, where iron is scarce, is where to look for a sale.

## 5. Not in this brief

Picking another's heap ((b)) and a tip's access as a law's term; works' residues ((c)); a law's
round sorting its load; buying salvage toward what a household builds; rags, paper, glass and
bones (meat is hunted, but nothing takes bones; 12-10 §5.10); scrap from copper axes, engines and
mills (content for ADR-0044 §1's list); forging's scale and slag; pickers' exposure.
