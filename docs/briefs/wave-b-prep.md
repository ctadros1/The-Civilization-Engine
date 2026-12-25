# Wave B, checked against the code

Written 2026-12-24 by a read-only pass over batch 1224c (2f564505): three readers took the specs of
B05, B06 and B21 in `breadth-first-slices.md` against the code as it is, and a fourth read the three
against each other. Nothing was built or run for it. Where this page and the specs differ on a fact of
the code, this page is the later reading; check a line number before leaning on it.

Decided by Claude under standing owner authority (2026-12-24): **B19 (crafts pass between families)
starts as soon as B06 lands**, ahead of B07 and B20, because without it a chain of finds stays inside
one family; and B06 also takes the rule of point 2 below, since charcoal and coke answer no trouble
anybody has. B21 is on nobody's path to a first machine and yields its place to B05 and B06.

## What would still stop a default world between firing and a first machine

- 1. FINDS DO NOT LEAVE THE FAMILY. This is the largest gap. A person learns only from a knower of their own household, as a hired hand of a firm whose owners know, by upbringing, or by enrolment (population/knowledge.rs, `gate` ~669 and `bring_up` ~1120). Enrolment needs a good bought at least twice from one seller (review_enrolment ~288), and brick, charcoal and bloom are not made for sale. So after firing is found, the same family line must find charcoal, the bloomery and forging in turn, or other families must find each again. My arithmetic with find_scale 6: about 41,000 hours of trying after firing. Three people trying every second day, all at the right thing, need about 75 years; at one session a week about 260. The plan's table assumes every find is shared at once (breadth-first.md §3). Pooling inside a household does not change this; B19 does.
- 2. CHARCOAL ANSWERS NO TROUBLE ANYONE HAS. In content every recipe that uses charcoal is iron work or the gas burner, and its purpose is 'material', so the hearth does not burn it. B06 rightly forbids answers that name a successor, but then no session can honestly aim at charcoal. What remains is 1 % of brick, lime and copper work: about 1.2 million hours of that work on average, even at scale 6. The bloomery needs charcoal at home, so iron stays shut. Coking has the same gap. A rule that writes no plot: a small share of sessions goes to any technique that could be found and whose `tried_in` includes work the household did last season. Before B06 writes content, list for each step from pottery to forging the trouble that opens it. No step may be blank.
- 3. ORE IS NOT LOOKED FOR UNTIL IT IS WANTED, AND NOT WANTED UNTIL SMELTING IS KNOWN. Prospecting needs a raw want (population.rs ~6400). The plan records this itself (PROJECT_PLAN.md ~13386). B06's deposit rule helps only where a daily walk passes within 50 m of a body showing at the surface. It misses loose ore and bog ore altogether (see `corrections`). Report per seed how many settlements know any copper or iron source in years 1, 10 and 50, before judging finds.
- 4. SMALL TROUBLES SCORE BELOW ZERO, so the shorter gap alone gives few sessions. See `corrections`. This would make B06 look as if it had been built and changed nothing.
- 5. THE FIRST MACHINE IS A WATER MILL, NOT AN ENGINE. It needs no metal: rotary quern (100,000 h), jointed frame (300 h) and water wheel (200,000 h). None of the three plans follows this path as its own proof. The trouble is hours of grinding, which people really feel. After the find a household also needs a fall of 0.5 m and a race of at most 400 m near home, and enough flour of its own to save more than the 100 h a year of upkeep (mills.rs). By my arithmetic that is about 425 kg a year against a rotary quern, before skill. Add a scene and a reading for: known, weighed, refused and why, built.
- 6. AN ENGINE OR DYNAMO WILL STILL NOT BE BUILT AFTER THESE SLICES. An atmospheric engine is weighed only by a household that has bailed its own pit for 180 days, over at most 20 years (engines.rs). The engine takes 300 kg of copper and 150 kg of iron, which one household must gather itself: by the recipes about 6 t of copper ore and 12 t of firewood for the copper alone. Making for sale covers tools only (market.rs:3641), so no family can live by supplying bar or copper. That is B08's work, and its brief records three taught settlements building none in eight years. Do not judge B05, B06 or B21 by engines.
- 7. FIRING MAY COST A FAMILY A KILN IT NEVER USES. By my reading, knowing firing makes a kiln a wanted tool (make.rs, tool_wants_for), and cap_unpaid_wants keeps it because nothing else makes brick. That is 40 hours, 400 kg of stone and 300 kg of clay, even where no home wants brick. Brick is wanted only by some homes (B27). Not run; check it in the first B06 pair, because it slows exactly the families that find things.
- 8. WHAT IS 'AT HOME' IS READ AFTER THE WORK HAS USED IT. make_work runs before discover in end_step, so a potter who uses all the clay cannot find firing that session, nor a smelter who uses all the charcoal find forging. For everyday work, count what the session began with. It is a small fix in B06's own files, but it changes lives, so give it its own commit.
- 9. NO SINGLE PROOF OF THE CHAIN IS PLANNED. Each scout proves its own slice. Add one shared scene set, one step each: pottery to firing, firing to charcoal, ore seen to copper, charcoal and ore to bloom, bloom to forging, grinding to wheel. Each starts only from what the step before really leaves in a home, with chances raised by the pace and nothing handed over. Then run arcs at pace 1 and 10 and report the step at which each world stopped.

## Corrections

- Method: everything was read at 2f564505 in /home/user/tce-mig, plus the b02 (bf6a9412) and b17 (5da756af and one uncommitted test file) worktrees. Nothing was built or run. Three `git merge-tree --write-tree` calls left a few loose, unreferenced objects in the shared git store; no ref, index or worktree changed.
- B05, STALE: 'B02 has an uncommitted change in population.rs'. The b02 worktree is now clean at bf6a9412, and the change (`makes_store`) is committed. A trial merge of B02 onto batch-1224c conflicts only in PROJECT_PLAN.md, README.md and the two briefs; population.rs merges by itself. That still needs a build and a semantic check.
- B05, CONFIRMED: the live want lists are at population.rs:6044-6046 and population/market.rs:908-910. The market gets `wants.clone()` (population.rs:6048) before lamps are added below it. cap_unpaid_wants passes over a tool no recipe uses (population/ways.rs, `!catalog.recipes.iter().any(used)`). A good a buyer cannot make is valued at infinity (market.rs:1879). Unmet demand needs an own cost (market.rs:1175-1192). for_sale takes tools only (market.rs:3641-3650).
- B05, ADD: for_sale has debug asserts that the holding worked out from the decision's list equals one worked out afresh by holding_of (market.rs, `debug_assert!(holding.keep == self.holding_of(...).keep)`). If lamps or effect goods enter one path and not the other, debug builds panic. The lamps commit must change both together through the one function.
- B05, CONFIRMED with detail: MATERIAL_DEPTH = 3 (market.rs:3864). From a garment the walk is cloth (3), yarn (2), bast (1), thatch (0), and thatch is still recorded as needed at 0. So the chain fits exactly and one more step does not.
- B06, CONFIRMED: only answers.spoilage opens a session (population/trying.rs:37). The chance is at civ-agents/src/knowledge.rs:147. A bare material nobody asked for is refused (the final `else` of best_make's worth chain, population.rs ~7060). Repetitions in a household-resolved day are all dated midnight less their minutes (resolution.rs, enact), and discover keys its draw on that start, so equal repetitions share a draw. Try is missing from ONCE. There are 59 techniques and 181 `NewWorld {` lines. The last save ids are Household 34 and Meta 15; B17 adds a separate section and touches neither.
- B06, INCOMPLETE: 'the deposit-or-sample rule opens ores' covers dug bodies only. Loose copper ore and bog ore are gathered patches, not deposits. A patch is remembered only after a gathering trip (remember_patch, population.rs ~9762), and nobody makes that trip without a want (decide.rs ~1552, NotNeeded). So a village beside a bog-ore marsh would still count as having none. The rule must also accept loose ore on ground its people have walked over (GroundLooked, population/deposits.rs, with the ground's stock), or a remembered patch.
- B06, WRONG BY OMISSION: shortening the gap from 7 days to 2 will not by itself give more sessions. A session scores w_try 2.0 x share, less effort 0.8 x 0.8 x sleep pressure for its hour (decide.rs:2157-2179; try.toml par 1.8). `choose` drops every option at or below 0 when any other is positive (decide.rs:3125-3134). By my arithmetic from the sleep constants, a share under about 0.09 four hours after waking, or 0.17 after twelve, is never chosen. Even 0.3 loses heavily to rest, which scores 1.0. Spoilage works today because its share can approach 1. The score needs its own scale for shares of life, and sessions held must be measured against the gap allowed.
- B21, CONFIRMED: design_within reads only knows_systems 2, 3 and 4 (build.rs). ROOF_SYSTEM is set to 1 only in test code. The program index seeds the style draw (population.rs ~4449) and the site key, and the catalogue is sorted by id (civ-content/src/lib.rs:857). '_' sorts before 'h', so works_hall would move workshop's index and workshop_hall would not. workshop() caps the need at the most places any program has (build.rs ~1589). A firm with a standing building is refused another in both workshop_plans and begin_home. firm_site takes the first roofed one.
- B21, ADD: workshop_plans works out its time allowance from the FIRST work program the household may build (`programs.first()`, population.rs ~4998, passed to home_means). Append the hall after the workshop in early_farmers.toml:222. If it comes first, its roof deadline governs every workshop.
- B21, WAVE: the plan puts B21 in wave C, waiting only for B03 (docs/briefs/breadth-first.md:237). It can start, as the scout says, but it is on nobody's path to a first machine (path listed at :252). It should yield to B05 and B06 for a builder.
- Not checked: B05's 242-hour garment, B21's post and truss margins, the web side, InfluenceKind 14, old_saves tests, whether B17's working state compiles, and the homelab result on 2f564505.

## Who owns what

- population.rs, want list (6044-6112), worth chain in best_make (~6935-7065), make_work speed (~9236), field hours (~8725): B05 OWNS. B17 already edits the cap_power_wants call, best_make's tool check (~7098) and make_work (units_by_power becomes session_at). Land B17 first; B05 then rebases by passing `costs` inside its single wrapper instead of at four sites.
- population.rs, first batch: B06 needs one branch in the same worth chain B05 is changing. B05 owns the chain. B06 puts its rule in population/trying.rs and adds one call just before the final NotNeeded, after B05's making commit has landed.
- population.rs, end_step (~8985-9080, tallies of hours and the session's end): B06 owns. B05 does not touch it.
- population.rs, home_choice, workshop_plans, begin_home and roof-finished code: B21 owns, with the rules in its own later_buildings.rs. This does not overlap B05's or B06's regions.
- population/market.rs and picking.rs:557: B05 owns. B17's edits there (own_costs_turned, cap_power_wants) land first. B06 and B21 stay out.
- population/shortfall.rs and decide.rs PatchOption (473), TradeWorth (699), MakeWorth (773): B05 owns. Its 'share of worth' carried to materials is exactly what B06's small want for first-batch inputs needs. B06 must use that field and not add a second one. B06 owns only the Behavior::Try arm of decide.rs (2157-2179).
- The unmet-want trouble: B05's population/worth.rs owns the reckoning of wants met and unmet. B06 reads it and does not write its own list.
- population/trying.rs, population/knowledge.rs, civ-agents/src/knowledge.rs, population/resolution.rs (ONCE, enact), influence.rs, technique files and [knowledge] in early_farmers.toml: B06 owns. Nobody else changes them.
- effects.rs LIVE and civ-content/src/reach.rs `wanted` (both arrive with B02): B05 and B06 both edit. B05 owns `wanted`: it adds effect goods and corrects the store part, still marked 'until B03'. B06 then adds first batches and the shared chance function. Each adds only its own verb: Serve for B05, Know for B06.
- frames/facts.rs: B17 adds drive rows, B05 rows for wants, B06 changes the could-find rows (124-230). Give each its own function and land in that order. B06 owns ways_to_find and could_find_rows.
- Save schema, civ-schema/src/lib.rs, persist/agents.rs, ward.rs: B17 then B06, never at the same time. B05 and B21 add no saved field.
- Wire schema, web Create dialog and Progress row: B06 owns. B21 owns web/src/buildings.ts and the legend.
- population/firm.rs and civ-sim/src/look.rs: B17 edits both now (firm_make, wear_stations, in_use). B21 owns free_workshop, hand_on_workshops, firm_site and the description by program afterwards, and starts those commits only on a tree with B17 in it.
- civ-content/tests/content.rs, civ-content/src/lib.rs (KERNEL_CONTENT_API), both pack.toml files, content/README.md, early_farmers.toml, PROJECT_PLAN.md and the two briefs: shared by all. The integrator sets the numbers at landing. Each builder records its text in one separate last commit, because these are the files that always conflict.
- civ-land/src/fields.rs Allowance and population/life.rs mortality: B05 owns alone (season, soil and health hooks).

## Order

- Step 0, integrator, before any new worktree: finish B02's review (its benchmarks are running now) and merge bf6a9412 onto 2f564505 as the common base, for example claude/batch-1224d. Keep save 235 and wire 1.124 from the batch and take content API 248 from B02. Resolve four text files, then check B02's `makes_store` filter against B03's store materials. If the homelab rejects 2f564505, fix it there before anyone branches.
- Machine: three builders is the limit, not a target. The load was 10-15 on 4 cores while I read. Beside B17, start only as many as other finishing jobs leave room for. Give each builder two compile jobs at most and its own target directory. Full suites and dashboards go to the homelab.
- First three seats: B17 (finishing), B06 and B05, both new ones from batch + B02. If only one new builder fits, start B06: it is on the critical path and its first four steps do not touch B05's code.
- B06 now, from that base: hazard function; the draw fix, alone; then the scoring check described in `corrections` before any trouble is written. The pace setting and the tallies may be written, but not landed, until B17's save 236 is in.
- B05 now, from that base: single want list; lamps, separately; neutral hooks; worth functions with their unit tests; then making, market and content. Hold the make_work part of the work hook until B17 lands, because B17 rewrites those lines.
- B21 fourth: it takes B17's seat when B17 lands. Its commit 1 (design systems) and hall content need no other slice, but the move of a firm and the power house need B17's firm.rs and look.rs. If B17 stalls for long and a seat is free, B21 may do commits 1-2 only.
- Landing order: B02; B17 (rebase over B28 and B02; its trial merge onto the batch conflicts only in PROJECT_PLAN.md, and with B02 also on the API number in civ-content/src/lib.rs); B06's no-change commits and draw fix if ready; B05; the rest of B06; B21.
- B06's first-batch commit must follow B05's making commit. B06's unmet-want trouble must follow B05's wants. Everything else in B06 is independent of B05.
- Read lives one slice at a time: one dashboard pair for B05, one for B06 with find_scale still 1, then one with find_scale 6. B21 can share a batch with either, because a default world is expected to build none.
- Consider moving B19 (crafts pass between families) up to start as soon as B06 lands, ahead of B07 and B20. See `missed`: without it a chain of finds stays inside one family.

## Numbers (as proposed; given at landing)

- Now in the tree: save 235, wire 1.124, content API 247 (civ-schema/src/lib.rs:56-76; civ-content/src/lib.rs:60).
- B02: save none, wire none, content API 248. Its branch still reads save 232 and wire 1.123 because its base is older; the merge must keep 235 and 1.124.
- B17: save 236, wire none (its branch is at 1.124), content API 249. Its branch says 248 and must move, because B02 lands first.
- B05: save none, wire none, content API 250 (the `serve` effect becomes usable and content may rely on it). ADR-0047.
- B06: save 237, one number for pace, household tallies and first-batch record together. Wire 1.125. Content API 251 (wider [answers], find_scale, `know` live). Next free flatbuffer ids today: Household 35, Meta 16. B17 uses its own section and takes neither.
- B21: save none, wire none. Content API none if it only adds building files; 252, or the next free, only if the optional `when` key is added.
- If B06 lands before B05, it takes 250 and B05 takes 251. Numbers are given at landing by the integrator; no builder should write tests or fixtures that depend on the exact figure. Rerun the old-save tests after B17 and again after B06.

## B05: Wants, and the goods that meet them

Not yet. It waits for B02, which has an uncommitted change in population.rs and is based on b6eee586, before B03. Its merge onto claude/batch-1224c meets B03's store and shortfall code, so start from the merged tree. B03, B27, B18, B28, L04 and B04's facts.rs are already in 2f564505. It may run beside B17, but B17 edits the same functions: cap_power_wants gains a `costs` argument, at population.rs, market.rs (twice) and picking.rs; best_make's tool check and make_work also change, and so does frames/facts.rs. Best order: land B17 before commit 1, or re-apply commit 1 over it. SAVES: no number needed. Goods live in stores, wants and effects are content, reason 34 already exists, and wants met can be derived for the page. B17 holds 236. If a tally turns out to be needed, take the next free number at landing. CONTENT API: B02 and B17 BOTH claim 248, so whichever lands second must move to 249 and B05 takes the next one after that (probably 250).

### Stale in the spec

- Spec: Three live places list wants: population.rs ~5932, market.rs ~878, picking.rs ~553. Code: Two are live: population.rs:6044 (the decision) and population/market.rs:908 (inside holding_with, only when no `Known` is handed in). picking.rs:557 is the test helper salvage_for_sale_for_tests; the live salvage_for_sale takes `Known`. market.rs:659 is another test helper.
- Spec: make::tool_wants_for is the whole of today's wants. Code: Each household caller follows it with cap_power_wants (population/drive.rs:140) and cap_unpaid_wants (population/ways.rs:312-400), as at population.rs:6044-6046. The one function must wrap all three. cap_unpaid_wants skips tools that no recipe uses, so effect goods pass through it uncapped.
- Spec: One function returns tool, lamp and effect wants, implying the places already agree on lamps. Code: They do not. Lamps are added at population.rs ~6071-6112, after `tool_wants = wants.clone()` was handed to the market, so the holding keeps no lamp and counts a held one as spare. Putting lamps in the shared list changes lives where people know lamps.
- Spec: Founders' uses at found.rs ~725 and population.rs ~2366. Code: found.rs:725 and population.rs:2371.
- Spec: Add an effect branch to best_make at ~6900-7040. Code: best_make is at population.rs:6804-7217 and now has a building-material branch (B27) and ways from shortfall.rs (B03). ~7118-7150 already remaps MakeWorth for materials made for a store; that is the pattern to copy.
- Spec: Use the same worth in unmet demand. Code: review_household_offers (population/market.rs ~1190) records demand only where the household has an own cost `costs[t]`. A family that cannot weave has none, so it never records a want for a garment.
- Spec: Use the same worth in purchase choice, as tools are bought. Code: population/market.rs:1879 values a good the buyer cannot make at f64::INFINITY. A garment would be bought at any price unless capped by its worth.
- Spec: Materials are B08; effect goods are ordered as tools are. Code: Materials for the household's own making are already pulled by shortfall.rs (depth 3). decide.rs:1555-1570 scores gathering for a tool material by the share of a load, without scaling by need, so a faint want would pull reed cutting as hard as a missing sickle.
- Spec: Families wear out clothes, as tools wear. Code: make::wear (make.rs:816) wears only tools a recipe names. A garment has per_worker 0 and is named by no work, so `life_h` never wears it. half_life_days does: person.rs:1464-1481 decays every good in the store, tools included. Reckon worth over half-life, not make::life_of.
- Spec: Bast from reeds works before flax exists. Code: Core has no bast, fibre, yarn or cloth good. Reeds give core:good/thatch by cut_reeds, which needs a sickle. Bast must be made from thatch. Garment-cloth-yarn-bast-thatch just fits MATERIAL_DEPTH = 3; one more step does not.
- Spec: Soap from tallow and wood ash. Code: content/core/recipe/render_tallow.toml takes 20 kg of meat for 1 kg of tallow and is gated by core:technique/lamps. Ash goes to the midden, not the store, and is fetched only by picking (population.rs ~6490-6530). Soap will be rare until beasts (B20).
- Spec: Growth terms, season and soil, are neutral at 1.0. Code: B09's section says soil adds kilograms of nitrogen, never a bare multiplier, and fields.rs:532-545 takes the least of season and soil. So season is a factor (neutral 1.0) and soil an added kg/ha (neutral 0.0).
- Spec: Call the hooks separately in the detailed and the household-resolved day. Code: Work already has one site for both: resolution.rs `enact` calls end_step, which calls make_work (population.rs:9218-9240) and the field branch (~8725). The daily baseline death draw is one midnight site, population/life.rs:421-446. Both modes still need a test.
- Spec: If B04 has not landed, wait for the page part. Code: It has: civ-sim/src/frames/facts.rs, household_rows. B17 adds drive_rows there.
- Spec: Reason code 34 to be added. Code: Already defined and worded: history.rs:254, 383 and 509 (`Served`, "a want of theirs it would serve"). Nothing gives it yet.

### Steps

1. 1. Pure move: population/worth.rs wraps tool_wants_for and both caps; the decision, holding_with and the two test helpers call it. Founders unchanged. Digests exactly equal.
2. 2. Lamps join the shared list, so a household keeps the lamp it wants. Test that all callers agree for one household. A declared change, only where lamps are known. Its own commit so it can be dropped.
3. 3. Three neutral hooks at their single sites, plan and act reading the same value: work factor 1.0, season 1.0, soil +0 kg/ha, health 1.0. Each proved by a fake effect in both day modes. Digests exactly equal.
4. 4. Effect wants, as numbers only: goods held count first, worth = hours a year x people served x ln(1+quality) x food security, spread over the good's life by half-life and set against its cost or asked price. Nothing for goods unknown, unheld and not on offer. `serve` LIVE, with fixture content. Unit tests, short stores included. With no such content, digests equal.
5. 5. Making: the served branch in best_make, reason 34 on the receipt, and the share of worth carried to materials made and gathered. Tools keep share 1.0 and today's numbers.
6. 6. Market: a price limit at worth over life, demand from households that cannot make the good, making to sell from that demand, keep and sale.
7. 7. Cloth content: bast from thatch, cordage, hand-spun yarn, cloth, garment, blanket, and the want 'warmth and dress'. Half-life on every worn good. Content API number, README, reach::wanted. Scene: reeds to a worn-out garment that is replaced; a second household buys one.
8. 8. Soap from tallow and ash, and the want 'cleanliness'. Comfort only, no health claim. Separate so that it can wait.
9. 9. Page rows through frames/facts.rs, after or agreed with B17.
10. 10. ADR-0047, NUDGE entries (hours a year for each want, fall-off with food, one pass), plan and brief records, cost a person-day at 1x, deepen-later list.

### Touchpoints

- NEW kernel/crates/civ-agents/src/population/worth.rs: household_wants (tools, both caps, lamps, effect goods), effect worth, food security, work_factor, growth terms, health_factor. Avoid the names wants.rs and wanting.rs: they already mean crossings wanted.
- civ-agents/src/population.rs:6044-6112: replace the wants and lamp block with one call. Hand the same list to market::Known.wants.
- civ-agents/src/population/market.rs:908 (holding_with) and :659 (test helper), and population/picking.rs:557 (test helper): the same call.
- civ-agents/src/population.rs:6804-7217 best_make: an effect good, and any material made for one (~7135-7150), becomes its own MakeWorth and is scored under Reason::Served.
- civ-agents/src/decide.rs:773 MakeWorth, :2865-2968 scoring, :699 TradeWorth (scored ~:1971 and ~:2103): a served variant carrying its share of worth.
- civ-agents/src/decide.rs:473 PatchOption and :1555-1570: carry a share of worth for materials, 1.0 for tools as now. Literals at population.rs ~6385, ~6505, ~6625 and decide.rs tests ~3669, ~3750.
- civ-agents/src/population/shortfall.rs: keep that share beside made_for as MaterialWants::toward walks an effect good's recipe. A material wanted by both a tool and an effect good keeps the greater share.
- civ-agents/src/population/market.rs ~1165-1200: record demand for an effect good by its worth where the household has no own cost.
- civ-agents/src/population/market.rs:1879 best_deal_among: cap `own` at the good's worth over its life.
- civ-agents/src/population/market.rs:3623-3700 for_sale: works from market.unmet already; check that it accepts effect goods and add no new household scan (on_offer there already scans).
- civ-agents/src/population.rs:9233 (make_work speed) and ~8725 (field hours), with the matching estimates in best_make: work_factor. The plan and the work must read the same number.
- civ-land/src/fields.rs:360-376 Allowance, :505-545, :722 and civ-land/src/lib.rs:1529: season factor and soil kg/ha as values passed in, because civ-land cannot read civ-agents. Other Allowance literals: fields.rs:1123, 1130, 1341; civ-sim/tests/sewers.rs:1065.
- civ-agents/src/population/life.rs:421-446 (death_today_scaled's base_factor): health_factor. It covers the all-cause baseline only; disease and childbirth are drawn elsewhere (sickness.rs:205, life.rs ~380-411), and B13 must hook those by name.
- civ-agents/src/effects.rs:70 (B02): Verb::Serve in LIVE.
- civ-content/src/reach.rs `wanted` (B02): count goods wanted through a want, and correct its 'gathered, never made (until B03)' store part.
- content/later/want/*.toml, content/later/invention/*.toml, both pack.toml files, content/README.md, civ-content/src/lib.rs KERNEL_CONTENT_API.
- civ-sim/src/frames/facts.rs household_rows and settlement_rows: rows for wants met and unmet and by what.
- civ-agents/src/population/ward.rs: only if a field is added to a classed type; it will not build until classed.
- civ-sim/tests/inventions.rs (B02): scene patterns to copy. A new scene module must be registered in civ-sim/tests/scenes.rs.
- decisions/ADR-0047-wants-and-effects.md (0046 is the last there now), PROJECT_PLAN.md, docs/briefs.

### Risks

- Nobody weaves at all. Research 07-07 sections 2 and 3 put one worked-example garment at 242 person-hours with a hand spindle. With quality 1 and a 365-day half-life (mean life about 1.44 years), the spec's worth pays only if the want is about 243 hours a year or more for each person served (my arithmetic). Coarse spliced bast cloth may cost less. Set the hours openly as an authored prior with one NUDGE pass; do not tune until garments appear.
- The default-start pair will probably make none. Textile crafts are found only through 1 % of routine hours until B06. A pair with none proves nothing about benefit and must say so; add a taught world.
- Demand never starts: makers make for themselves, and people who cannot weave ask for nothing until something is on offer. Use a cheap sign: a member has heard of the craft, the good is held, or the settlement's market has a price for it. Never a scan for each household. How far awareness spreads was not checked.
- Buying without limit, if the infinite own cost at market.rs:1879 is left uncapped for effect goods.
- Weaving instead of eating. Security must reach zero while stores are short, for buying and for gathering materials too, not only for making.
- Reed cutting pulled as hard as for a missing tool if the share of worth is not carried.
- Quality counted twice: own_costs (value.rs:178-250) already gives a skilled maker more standard units of a tool good. Use only the content's quality in ln(1+quality).
- Cost: own costs, wants and shortfall run in every decision. Loop over effect goods only, and stop early when none is known, held or offered. B02's 60 extra copies of one invention cost +20 % processor time.
- Conflicts with B17 in population.rs, market.rs, picking.rs, value.rs and facts.rs, and with B02's `makes_store` filter meeting B03's pots code.
- Depth: garment to thatch uses all of MATERIAL_DEPTH = 3. A separate retting or cordage step inside that chain would silently stop it.
- Soap may never be made in a default world: it needs lamps known, much game meat, and ash that is picked from the midden.

### Proofs

- Digests: commits 1 and 3 must equal the parent exactly. Commits 4, 5 and 6 must be equal while no content uses `serve`. Commit 2 may differ only in worlds where someone knows lamps; if another differs, find out why. Commits 7 and 8 change `content`, `meta` and sections that hold good, technique or recipe lists by number, so compare by content id: lives must be equal while nobody knows the new crafts. Use bench_village --digest, on 500 people for 90 days and 600 people in 10 groups for 40 days, as B02 did.
- B02's scene what_nobody_knows_changes_no_life still passes with the new content in the pack.
- Unit tests: worth rises with quality with no ceiling; the second garment is worth less than the first when it serves nobody new; a held good counts first; zero worth, no making, no gathering and no purchase when stores are short; price limit equals worth over life; tools' scores unchanged to the bit.
- Agreement test: the decision, the holding and both helpers list the same wants for the same household, lamps included.
- Hooks: a fake work, season, soil and health effect each moves only its own number, in a detailed and in a household-resolved day; soil through nitrogen balance; planned units equal made units.
- Scene: thatch to bast, yarn, cloth, garment; it decays and is replaced; receipts show reason 34. A second household that cannot weave buys one at or below its worth. The same family with short stores makes none.
- An older save loads and lives on; save and load in mid-scene continues equal.
- Paired dashboard from the default start with counts of garments, blankets and soaps, and a second pair from a taught start of three years or more. Hunger rows decide. Report cost a person-day at 1x and the longest piece of work.
- Not run or measured in this preparation: no build, test or world was run. Not read: 07-07 beyond its tables and sections 2-3, the web side, tests/old_saves.rs, how awareness spreads, and B02's population.rs as it will be after its merge.

### Note for the builder

B05 gives households wants beyond food, tools and shelter, and goods that meet them. Start from claude/batch-1224c with B02 merged. B17 edits the same functions (cap_power_wants gains `costs`), so agree the order first. You own population.rs and population/market.rs.

First make population/worth.rs the only place wants are listed: make::tool_wants_for, then cap_power_wants, then cap_unpaid_wants, called at population.rs:6044 and market.rs:908 and by the two test helpers (market.rs:659, picking.rs:557). Founders stay as they are. That commit must leave digests exactly equal. Then move lamps in as a separate, declared change.

Worth of a good = the want's hours a year x people served x ln(1 + quality) x food security, over the good's life. Security is 1 with stores to the harvest and reaches 0 when short; market.rs:3899 food_short gives the parts. Goods held count first. Skip anything unknown, unheld and not on offer.

Traps in the code:
- An effect good is a [tool] with per_worker 0. Work never wears it; only half_life_days does. Set one on each good and reckon life from it, not from life_h.
- A buyer who cannot make a good values it at infinity (market.rs:1879). Cap it at its worth.
- Unmet demand needs an own cost (market.rs ~1190). Record it by worth for those who cannot make the good, using a cheap sign that they know of it. No scan for each household.
- Gathering for a tool ignores how much it is needed (decide.rs:1555-1570). Carry a share of worth, 1.0 for tools.
- Garment, cloth, yarn, bast, thatch uses the whole material depth of 3.
- Skill already multiplies tool units, so use only the content's quality in the formula.

Hooks: work and season are factors (1.0), soil is added kg/ha (0.0), health is a factor on the baseline death draw (life.rs:421-446). Pass season and soil through civ-land's Allowance. Both day modes already share end_step, and planning must read the same work factor as making.

Content goes in content/later only; core never names it. Make bast from core thatch, then cordage, yarn, cloth, garment, blanket; soap last, since tallow needs lamps known and 20 kg of meat a kilogram. Clothing is comfort, with no health claim. Hours a year are an authored prior: log a NUDGE, one pass. Research 07-07 puts a hand-spun garment near 242 hours, so few may be made. Report that; do not tune until they appear, and never guarantee a find.

No save number: add no saved field. B17 has 236. B02 and B17 both claim content API 248, so take the next free number at landing. The ADR is 0047.

Leave for later: climate and season, sizes and age, dyes and status, repair and hand-me-downs, gifts, health effects, several kinds of clothing at once, wool and flax (B20), selling materials (B08).

Push each commit. Report digests, cost a person-day at 1x, and counts made, zero included.

### Note for the reviewer

Check that commits 1 and 3 leave digests exactly equal, and that tools' scores are unchanged to the bit. Try to make a hungry household weave, buy cloth or cut reeds for it. Try to make a buyer pay more than a good is worth. Confirm that garments really wear out (half-life, not life_h) and that skill is not counted twice. Look for new scans over all households, or over all goods in each decision. Confirm planning and making use the same work factor in both day modes. Confirm nobody is given a craft, core never names the later pack, and no saved field was added without a number. Read counts made: a pair with none proves no benefit. Check the content API number against B02 and B17.

## B06: Trying at any trouble, and the pace of finding

**Built 2026-12-24** (`PROJECT_PLAN.md` §7 M11 and §9, "Trying at any trouble"), but for step 7 and the trouble of an
unmet want, which wait for B05. The list point 2 above asks for, what opens each step from pottery to forging, is in §7;
point 7 above (a kiln nobody needs) holds by the code and is left to the owner of `ways.rs`.

Not yet for landing; the plumbing can start now. It waits for:
(1) B02 (claude/invention-files, bf6a9412) merged onto batch-1224c. B06 needs its reach.rs and effects.rs. A read-only merge-tree conflicts only in PROJECT_PLAN.md, README.md and the two breadth-first briefs, but B02 was built before B03, B18, B27, B28 and L04, and its worktree had an uncommitted population.rs edit when I looked.
(2) B17 (claude/any-drive, still WIP) landed first. It holds save 236 and touches population.rs, ward.rs, facts.rs, persist/agents.rs and tce_save.fbs, which B06 also changes.
SAVES: B06 needs a number of its own, 237 or the next free at landing: one number for the pace, the household tallies and the first-batch record. Wire: 1.125 or next free. Content API: B02 and B17 both claim 248, so one must move; B06 takes the next free after both.
Steps 1 and 2 do not depend on B02's or B17's code and can be written on batch-1224c, with the final numbers put in at landing.
Nothing was built or run for this preparation.

### Stale in the spec

- Spec: The chance of a find is worked out at population/knowledge.rs:147-152. Code: find_chance is in kernel/crates/civ-agents/src/knowledge.rs:147-152; it is applied in population/knowledge.rs:854 (discover).
- Spec: One person must know all prerequisites: population.rs about :7165 and knowledge.rs about :782. Code: population/trying.rs:34,39 (one person's `knows` passed to could_find) and population/knowledge.rs:907-926 (could_find_now); the route rule itself is civ-agents/src/knowledge.rs:189-206.
- Spec: The trying closure is at population.rs:7148-7190. Code: B03 moved it to population/trying.rs:16-62 (try_option); only the call remains, population.rs:7232.
- Spec: Trying answers only spoilage. Code: True (trying.rs:37), and narrower than it sounds: among the 59 core techniques only drying has a non-empty answers.spoilage, so a try session can aim at drying alone. Once it is known every try is refused NoProblem (trying.rs:57).
- Spec: The pace multiplies the chance. Code: It must multiply the hours (divide E50) inside the exponent at civ-agents/src/knowledge.rs:147-152. Multiplying the probability passes 1 at pace 100 and makes the split of hours matter.
- Spec: The first-batch rule opens the shut crafts. Code: It opens only MADE goods (charcoal, then bloom), refused today at population.rs:7062-7064. Copper ore and iron ore are raw, and no known recipe asks for them (shortfall.rs:101-125; way_to_material needs can_work, population/market.rs:3813-3829). Only the known-deposit-or-sample rule opens them.
- Spec: Trying opens spinning. Code: No spinning, yarn or cloth technique, good or recipe exists in content (search found none). It arrives with B05/B07; B02 adds only plaiting.
- Spec: B01 may not have landed, so --pace is conditional. Code: Landed: civ-host/src/arc.rs:37-38 has `const PACE: u32 = 1`, written in the header (:99-100, :259, :742-751). There is no flag, and an integer cannot hold 0.1.
- Spec: The Progress page needs a pace row. Code: The place exists: wire Progress.pace (tce_wire.fbs:3447-3448), sent empty at civ-sim/src/frames/progress.rs:277-280, shown by web/src/ui.ts:4276.
- Spec: Reasons 36 and 170 are to be reserved. Code: Both exist with words: civ-agents/src/history.rs:258 (Trouble 36) and :266 (NothingFound 170).
- Spec: force_climate is near lib.rs:1150; NewWorld is built in about 173 places. Code: force_climate is civ-sim/src/lib.rs:1187-1194; a search finds 181 `NewWorld {` lines. Do not add a required field.
- Spec: Five techniques name no tried_in (breadth-first §2.5); no home wants a brick (§2.13). Code: Only founders' crafts now lack tried_in. B27 lets some homes want brick, only where firing is known and fear of fire or caution is above ordinary (population.rs:6990-7009, made_of.rs).
- Spec: The reach report must be made to list needed goods nobody wants. Code: B02's civ-content/src/reach.rs already has TechniqueReach.unwanted and idle_work, but `wanted()` was written before B03 and B27 and must be brought up to date. Its years figure is private to a text report.
- Spec: The file list, with population.rs left to B05. Code: Also needed: frames/facts.rs:124-230, arc.rs header, population/ward.rs, resolution.rs, influence.rs, params.rs, civ-content/src/people.rs and technique.rs, effects.rs, reach.rs, shortfall.rs, and one branch of population.rs best_make (:7062).

### Steps

1. 1. One hazard function. find_scale (content, set to 1) and finding_pace (in memory, thousandths, 100 to 100,000, default 1,000) both multiply qualified hours inside the exponent; discover, facts and the reach report call it. Unit and statistical tests at pace 1 and 10. Digests equal but meta and content.
2. 2. Give each repetition in a household-resolved day its own draw, and put Try in ONCE. Own commit, because it corrects an existing fault and moves household-resolved worlds; Detailed digests stay equal.
3. 3. The pace as a setting. Saved only when not the default; chosen at creation without a required NewWorld field; observer command with InfluenceKind 14 and a chronicle entry; Progress row; arc --pace and header in thousandths. Create dialog offers 1, 10 and 100 with estimated years for 150, 1,000 and 5,000 people.
4. 4. Household tallies, read by nothing yet. Hours by activity and goods lacked, this season and last, keyed by content id and bounded by the catalog; saved, ward-classed, with a mid-season save test. Only the save's household layout moves.
5. 5. Troubles. [answers] gains wants, activities, goods and hazards (fire, flood, illness, hunger), each optional. Score is the share of the household's life the trouble takes, from its own tallies and records. Gap runs from 7 days to 2 as the share runs 0.05 to 0.5. Household prerequisites pooled for sessions, one draw per session. Fill content for existing techniques, including grain spoilage for B02's plaiting.
6. 6. For sessions only, `needs` may be met by a known deposit or a sample at home. Some sessions go at a trouble nothing findable answers: hours spent, receipt NothingFound (170), no chance, and never a hint of the unfound technique.
7. 7. First batch. A household knowing a recipe for a good it has not seen used may make the smallest batch, once in a while, for a small part of w_try. Real inputs, tools and hours. Saved per household as good and day, bounded. The reach report's wants list reads the same rule.
8. 8. Verb `know` made live: a good with the effect multiplies session hours, with a ceiling.
9. 9. Turn it on: find_scale 6 with its reason beside it, NUDGE entries for scale, weights and time share, briefs, plan and README. Then the paired dashboard and arcs at pace 1 and 10.
10. DEEPEN LATER: trouble weights by culture; tied households pooling knowledge (B19); paid research (B14); samples carried by trade; materials used up by sessions; first batches by firms; per-technique scales.

### Touchpoints

- TRACE, smelting: content technique copper_smelting requires firing (nobody arrives with it), needs copper ore and firewood at home, is tried only in burn_lime and fire_bricks, e50 100,000 h. Nothing fetches ore first: digging needs a build, tool or fuel need (kernel/crates/civ-agents/src/population.rs:6296-6303) and prospecting is refused NotNeeded (decide.rs:1432-1435). No session can aim at it (population/trying.rs:37).
- TRACE, iron: bloomery needs iron ore and charcoal, forging needs bloom and charcoal. A knower of charcoal burning never burns any, because best_make gives a bare material no worth (population.rs:7062-7064). So `needs` (civ-agents/src/knowledge.rs:189-206) never passes.
- TRACE, machines: the engine needs forging + jointed_frame in one person, coal and iron at home, tried only in dig_coal, 400,000 h; the dynamo needs forging + copper_smelting + a prime mover, 400,000 h. The hand-mill and water wheel need no iron, but only routine work at 1 % counts toward them. Spinning: absent from content.
- TRACE, the pace now: chance = 1 - exp(-ln2 x hours / E50). A session counts whole (x3 if the person has heard of it), named work counts 1 % (content/core/people/early_farmers.toml:533,536; population/knowledge.rs:830-854). One 60-minute session per 7 days (early_farmers.toml:551) is 52 h a year. A 100,000 h craft averages 144,000 qualified hours, or 14.4 million hours of named work.
- civ-agents/src/knowledge.rs:147-152: one hazard function takes find_scale and pace; every reader calls it.
- civ-agents/src/population/knowledge.rs:803-905 discover: scale and pace; pooled prerequisites for Try only; NothingFound; a distinct draw key for each repetition in a day. could_find_now :907-926: needs met by a known deposit or sample, for Try only.
- civ-agents/src/population/resolution.rs:166-183 and 1174-1235: Try is not in ONCE, and enact dates every repetition midnight minus its minutes, so equal-length repetitions draw the same number (key at population/knowledge.rs:855-861).
- civ-agents/src/population/trying.rs:16-62: score every trouble by share of life; gap from share; first-batch choice lives here.
- civ-agents/src/decide.rs:2157-2179: term Reason::Trouble (36) for the new troubles, Problem (22) kept for spoilage.
- civ-agents/src/population.rs:9018-9034 (hours by activity at a step's end, which enact also passes through); :7062-7064 (one call to the first-batch rule); :9076-9085 (session end).
- civ-agents/src/population/shortfall.rs:101-125: inputs of a chosen first batch counted as a small want.
- civ-agents/src/params.rs about :820-860 TechniqueDef and :2523-2554 KnowledgeParams (also built in found.rs:1833); civ-content/src/technique.rs `Answers`; civ-content/src/people.rs; content/core/technique/*.toml; early_farmers.toml:533-551.
- civ-agents/src/population/ward.rs: class each new field (pace own!(ReadByAll) like `resolved`; tallies and first-batch record on HOUSEHOLD).
- civ-agents/src/influence.rs:53: InfluenceKind 14, plus its arms in history.rs, frames/word.rs and persist/agents.rs. civ-sim/src/lib.rs:1187 is the pattern for the setter.
- civ-schema save table Meta (last id 15) for pace, Household (last id 34) for tallies and first batch; persist/agents.rs. Recheck ids after B17.
- civ-sim/src/frames/facts.rs:124-230: `could find` rows must use scale, pace, pooling and the new answers. frames/progress.rs:277-280 fills pace.
- civ-host/src/arc.rs:37-38, engine.rs, protocol.rs; tce_wire.fbs:540-564 and :746; web/src/ui.ts Create dialog and command.
- B02's civ-content/src/reach.rs (`wanted`, a structured years function) and civ-agents/src/effects.rs (LIVE gains Know).

### Risks

- Hours: trying competes with food work. Hunger and hours spent trying are the first readings to take, before any count of finds.
- Plaiting plus grain spoilage could set every full store trying at once. Commit that content row separately so it can be taken out alone.
- First batches: a household that learns many crafts could burn its hearth wood or grain making samples. Needs a surplus test on inputs and one record across all goods, not one per good.
- Household-resolved days: repetitions of equal length share one draw today, so finds come out rarer than the hours say. Fixing it raises routine finds there; that is a correction, not an effect of B06.
- Pooling must not turn into several draws. Research 07-01 says a joint project is rolled once, not once per participant.
- Plot by the back door: answers must name troubles people have, never a successor technique, and receipts must not name what was not found. A run where nobody finds iron stays legal.
- find_scale is content, so a loaded old world finds six times faster at once although its pace loads as 1. Say so in the record.
- find_scale 6 speeds early crafts as much as late ones, and alone it does not open iron: 100,000 h still averages 2.4 million hours of named work.
- Ore may still be unknown: a settlement learns of a body only when someone walks within 50 m of one that shows (population/deposits.rs:10, 388-397), and prospecting starts only once ore is wanted. Some sites will never smelt.
- Cost: try_option runs in every decision. Keep a derived list of techniques with answers and test the gap first; no scan over households or people.
- Conflicts with B17 (saves, facts, ward, population.rs) and B05 (population.rs). Content API 248 is claimed twice.
- B02's household-independent checks and wants list were written without B03's ways and B27's brick; its `unwanted` list must be re-read after the merge.

### Proofs

- DIGESTS. Step 1: every section equal but meta and content. Step 2: Detailed worlds equal; household-resolved worlds may change in people, households, knowledge, chronicle and what follows. Step 3: equal at the default pace. Step 4: household layout only, with the lived world shown unchanged. From step 5 every lived section of village500 and ten60 may change; name the first day and first cause. Gate and dashboard baselines move from step 5 and again at step 9.
- find_scale 1, pace 1, one person: the chance equals today's exactly; ten hours in one session or in ten gives the same total chance.
- Statistical test: observed finds match 1 - exp(-ln2 x h x scale x pace / E50) at pace 1 and 10.
- Two members who each know half a route find by session what neither could alone; routine work by either does not. One draw per session.
- A household-resolved day gives different draws to equal repetitions, at most one session a person a day, and its tallies match the same hours lived Detailed.
- Save mid-season and go on alike: tallies, pace, first-batch record. The schema-219 fixture and a 235 save load with pace 1 and empty tallies. A changed pace survives a save and is told in the chronicle.
- Scene: a household knowing charcoal burning burns one smallest batch, mass closes, and it burns no second before the interval. With no spare wood it burns none.
- Scene: with a known iron deposit and charcoal at home a session may aim at the bloomery; with neither, none does.
- Scene: a household with a heavy trouble nothing findable answers spends a session and is told NothingFound, with no technique named.
- Reach report: nothing between firing and forging is shut for want of a good nobody wants.
- Paired dashboard: read deaths by hunger, food days and hours trying first. Then arcs at pace 1 and 10, reported as readings with no pass mark on which crafts appear.
- Milliseconds per person-day before and after on the bench village.

### Note for the builder

Goal: people try at any trouble they really have, at a pace the observer can set. Nothing is scripted, promised or hinted at.

Start from claude/batch-1224c with B02 merged. B17 lands before you with save 236; take the next free save number (237 expected). B02 and B17 both claim content API 248, so check all numbers and flatbuffer ids at landing.

Why nobody tries today. In population/trying.rs:37 only techniques with answers.spoilage can be tried, and in core content that is drying alone. Everything else depends on routine work at 1 %, so a 100,000 h craft averages 14.4 million hours of named work. Iron is also shut because its goods never reach a home: best_make refuses a bare material (population.rs:7062), and nobody digs ore before knowing a use for it. One person must know every prerequisite. Spinning is not in content yet; do not add it here.

Rules to keep:
- Scale and pace multiply qualified hours inside the exponent, never the probability. One function; discover, frames/facts.rs and the reach report all call it.
- Pooled knowledge, and `needs` met by a deposit or sample, are for try sessions only. One draw per session.
- First batch opens made goods (charcoal, bloom). The deposit-or-sample rule opens ores. You need both.
- A household scores only its own tallies and records. No scan of people or households. Test the gap first.
- NothingFound names the trouble, never the unfound technique.
- New state is classed in ward.rs and has a stated bound with a test.
- Pace is stored in thousandths, 100 to 100,000. Write it to saves only when not 1,000. No required NewWorld field (181 literals).

Known fault to fix in its own commit: in a household-resolved day every repetition starts at midnight minus its length (resolution.rs, enact), so equal repetitions share one draw key in discover. Try is also missing from ONCE.

Order: hazard function; draw fix; pace setting and dialog; tallies; troubles; needs and NothingFound; first batch; verb `know`; find_scale 6 with records. Push each. Steps 1, 3 and 4 must leave the lived world unchanged; prove that before going on. Keep find_scale at 1 until the last commit so each change can be read alone.

Put plaiting's grain spoilage in a commit of its own: it may set every full store trying. Update reach.rs `wanted` for B03, B27 and first batches.

Read hunger and hours spent trying before counting finds. If hunger rises, lower the time share, not the scale. Log NUDGE entries for the scale, weights and time share.

Leave for later: weights by culture, tied households, paid research, traded samples, session materials, first batches by firms.

Not checked: the web Create dialog in detail, household persistence code, L05/L06 interplay. Nothing was built or run.

### Note for the reviewer

Try to break these:
- Pace or scale applied to the probability, or missed in facts.rs or the reach report.
- More than one draw per pooled session; pooling leaking into routine work.
- Equal repetitions in a household-resolved day still sharing a draw.
- Answers or receipts that point at a successor technique, or any guaranteed find.
- First batches repeating per good, taking hearth wood or food, or losing mass.
- Tallies unbounded, unclassed, keyed by index in saves, or differing between resolutions.
- Steps 1, 3 and 4 changing the lived world.
- Old saves not loading at pace 1; save, API and flatbuffer ids clashing with B17 or B02.
- Hunger or hours lost to trying hidden behind a count of finds.
- Cost per decision with many techniques.

## B21 Works halls, storeyed rooms and power houses

CAN START NOW from claude/batch-1224c plus B02. B03 is in the tree (2f564505).

B02: not needed for behaviour. Buildings are a core content kind, not invention files. B02 only shares civ-content/src/lib.rs and the content API number.
B05: not needed.
B17: not needed for halls or rooms. The power house is thin without it: today's biggest drives are 3-10 kW, and the worktree's B17 saves what each drive gave, a better need signal later.

ORDERING, not blocking:
- population.rs belongs to B05 in wave B and to B08 in wave C, so keep to a few-line hook and rebase.
- L08's web part lands before B21's web commit. L09 and B10 follow B21.
- B17's worktree today edits look.rs, population.rs and population/firm.rs but not frames/buildings.rs. Put commits 5 and 6 after B17 lands.

NUMBERS:
- Save number: none (235 now, B17 keeps 236), provided no new PlotUse and no saved field is added.
- Wire: none.
- Content API: one number only if the optional `when` key is added. The tree is at 247; the b02 and b17 worktrees both say 248, so take the next free one at landing.

BY CONTENT ALONE: only a first works hall for a firm that has no building yet, and even that needs a small fallback (see risks). The hall would be wide but not trussed. Everything else needs small code: trusses and storeyed posts, moving out of an outgrown workshop, the letting gate, the power-house need, and the shop. The grammar crate itself needs no change.

NOT CHECKED: the research reports themselves (only their citations in briefs and content), the map view's drawing code, where sales physically take place, and all numeric margins by the real checker. Nothing was built or run.

### Stale in the spec

- Spec: programs_for a Work building is in population.rs about :4915. Code: workshop_plans is at kernel/crates/civ-agents/src/population.rs:4988 and programs_for at :5113.
- Spec: A storeyed block is built when the builder's frame knowledge allows, implying that knowing trusses or storeyed posts changes what is built. Code: design_within reads only knows_systems[2], [3] and [4] (kernel/crates/civ-agents/src/build.rs:917, 954, 980). Systems 0 (trussed roof) and 1 (storeyed posts) are never read, and the only code that sets ROOF_SYSTEM = 1 is in tests (civ-sim/tests/fire.rs:2684, style.rs:625). No household ever builds a truss or a storeyed frame today.
- Spec: Frames, storeys, lifts and letting of rooms already exist, so storeyed blocks follow. Code: shapes() costs every shape through design_shape, with no known systems (build.rs:1098-1140), so shapes above four storeys never expand and are never offered. The usable maximum is 4 storeys, and longhouse.toml stops at 2.
- Spec: A storeyed block of rooms to let, as a building of its own. Code: ADR-0040 section 7 defers a landlord who does not live in the building, and let_home (civ-agents/src/population/letting.rs) lets only the owner's own finished home. In this slice the block must be the landlord's own home with spare floors.
- Spec: A works hall when a workshop has more hands than places. Code: A firm with any standing building is never given another: population.rs workshop_plans filter (about :5012) and begin_home (about :5287-5297). firm_site takes the FIRST roofed Work building of the firm (civ-agents/src/population/firm.rs:331-347), so a second building would be ignored.
- Spec: More set machines than places; a drive too large for a workshop. Code: No machine in content has a floor size or a number of places, only tool.crew, and nothing requires a building to house a machine. work_places is only a planning figure (build.rs:1573-1603) and limits nobody.
- Spec: Programs are saved by content id, so default worlds are the same by content id. Code: True for saves (tce_save.fbs:885), but the catalog is sorted by id (civ-content/src/lib.rs:857) and the program's INDEX seeds the style draw (population.rs:4449) and a search key (:4527). works_hall, rooms, power_house and shop all sort before workshop ('_' < 'h', and p, r, s < w), so workshops in existing worlds would be drawn differently.
- Spec: Files: frames/buildings.rs and 'B04's description table'. Code: The table is kernel/crates/civ-sim/src/look.rs, with rows in frames/facts.rs. frames/buildings.rs:496-785 already sends program, storeys, bays, places, walls, machines and the works flag, so it may need no edit. The spec's file list omits look.rs, build.rs and civ-content/tests/content.rs.
- Spec: Power houses and shops can simply be Work buildings. Code: free_workshop treats any standing Work building without an open firm as a spare workshop (firm.rs:322-327). hand_on_workshops then gives it to a firm, and workshop_plans returns nothing while one stands (population.rs:5001).

### Steps

1. 1. Designs use the program's own system. design_within and at_hand set ROOF_SYSTEM or POST_SYSTEM only when the program's own technique is that system. Unit tests both ways. No content change, so exact digests must be equal, content id included.
2. 2. Works hall content: use work, technique trussed_roof, one storey, no lofts, bays about 5-12, width about 8-9 m, the workshop's wall, steel and concrete slots. Add it to programs and update the content tests. workshop() falls back to an affordable older shape. Tests: gated by the technique; every shape stands; at 10 or fewer places a workshop is still chosen.
3. 3. later_buildings.rs and one hook: a firm whose hands, or the summed crew of its set machines, exceed its building's places may plan a program that offers more. When the hall is roofed, the old workshop's firm is cleared so the existing hand-on rule passes it on. Rules both ways; a scene that builds, moves, saves and loads mid-build, and clears.
4. 4. Rooms content: use dwelling, technique storeyed_frame, 3-4 storeys, posts about 20 cm. Offer it in home_choice only where the household's rent credit for spare floor is above zero. Scene: the landlord builds and lives in it, a lodger takes the spare floor, the old home comes down.
5. 5. Power house (after B17 lands): use work. Its need comes from the rated kW of the firm's standing non-water drives being beyond a content threshold. Exclude it from free_workshop and from the firm's workplace. If no drive in the content can meet the need, land the rule with a taught scene and say so.
6. 6. Observer: words by program in look.rs, map marks for hall, rooms and power house, legend, unit test and browser test. No wire change.
7. 7. Shop: build only if sales made at a home are found to have a real cost there; otherwise record it as deferred. Finish with the brief, the plan and the deepen-later list, and run the paired dashboard.
8. DEEPEN LATER: places that limit hands; machine floor area; a landlord living elsewhere; partitions; over 4 storeys and lifts in rooms; shop footfall; fire separation, noise and chimneys of power houses; party-wall rows.

### Touchpoints

- All paths are under /home/user/tce-mig at 2f564505; re-find the lines after rebasing.
- kernel/crates/civ-agents/src/build.rs:800-1000 design_within: if def.technique equals def.systems[0], set ROOF_SYSTEM = 1; if it equals def.systems[1], storeys > 1 and wall_kind is 0, set POST_SYSTEM = 1. All seven existing programs use jointed_frame or roundhouse (technique line of each content/core/building/*.toml), so none changes.
- kernel/crates/civ-agents/src/build.rs:721-766 at_hand: when mass walls fall back to wattle for such a program, set POST_SYSTEM = 1 too.
- kernel/crates/civ-agents/src/build.rs:1573-1603 workshop(): `most` rises to the hall's places, so a firm that cannot pay for a hall would get nothing. Fall back to the largest affordable shape of the older programs.
- content/core/building/: new files whose ids sort after core:building/workshop, for example workshop_hall, workshop_power_house and yard_rooms; the display names stay 'Works hall', 'Power house' and 'Rooms'.
- content/core/people/early_farmers.toml:222 [build] programs: append the new ids at the end.
- kernel/crates/civ-content/src/building.rs (BuildingFile, frame_problems) and civ-content/src/lib.rs:60 and :899-945: optional `when` key and its content API number, only if the key is used.
- kernel/crates/civ-content/tests/content.rs:943-960 (a literal copy of the programs list that is string-replaced) and :995-1000 (the exact list): both must change.
- kernel/crates/civ-agents/src/population/later_buildings.rs (new): the need rules as pure functions, plus the outgrown-workshop move.
- kernel/crates/civ-agents/src/population.rs: home_choice (about :4146, the letting gate on programs), workshop_plans :4988-5036 and begin_home :5285-5297 (relax 'none standing' in the same way in both), and the roof-finished code (about :10599, release the old workshop when the hall is roofed).
- kernel/crates/civ-agents/src/population/firm.rs:295-327 hand_on_workshops and free_workshop: skip programs that are not general workshops. :331-370 firm_site and firm_sites must keep agreeing.
- kernel/crates/civ-agents/src/population/letting.rs:708 rent_credit_h_year: read only, for the rooms gate.
- kernel/crates/civ-agents/src/rules.rs:72-95 techniques_used: already reads ROOF_SYSTEM and POST_SYSTEM; confirm it with a test only.
- kernel/crates/civ-sim/src/look.rs: count standing buildings by program in the settlement description, in the same single pass as walls_by. frames/facts.rs: rows if wanted.
- web/src/buildings.ts: buildingMarks and shapeWords, plus the legend (web/src/ui.ts:2407) and unit tests. Wire unchanged.
- docs/briefs/breadth-first-slices.md:369-388, content/README and PROJECT_PLAN.md section 9: record what was built and what was deferred.

### Risks

- Catalog order: an id that sorts before core:building/workshop shifts the index used in the style draw (population.rs:4449) and silently changes old worlds.
- workshop() caps the need at the most places any program has. With a hall in the list, a busy firm that cannot afford the hall gets no building, where today it gets a 10-place workshop (build.rs:1589-1602).
- new_home takes the MOST floor within means (build.rs:1262-1300). An ungated rooms program would be picked by any rich household that knows the technique, with no lodger in sight.
- Spare Work buildings: a power house or shop without a firm is handed to a firm as its workshop and stops further workshops.
- Two standing buildings for one firm: firm_site and firm_sites take the first in list order, so the old workshop must be released in the same step the hall is roofed, and an exact cut must see the same.
- Structure, by my own rough arithmetic and not the engine's checker: on three storeys, 15 cm through-posts fail and 20 cm through-posts are marginal (about 1.5); on four storeys 20 cm through-posts fail. Storeyed posts of 20 cm pass by a wide margin, so rooms are safe only if POST_SYSTEM is really set, including after at_hand. Trussed spans of 8-9 m look comfortable.
- Probably nothing appears in a default world: both techniques are far from the founders' knowledge, max_hire_hours = 21 limits hired hands, and lodgers are few. Zeros must be reported as zeros, never fixed by loosening affordability or need.
- One-roof-season and budget limits may make halls or rooms unaffordable. That is an honest result; do not loosen them.
- Building rules on height can cut storeys below the rooms program's minimum of 3. That must end as 'no such home', not a panic.
- Merge conflicts in population.rs, firm.rs and look.rs with B05, B08 and B17 (B17's worktree already edits all three).
- Scale: need rules must use the household's own buildings and firms. The existing whole-list scans in hand_on_workshops and firm_site are inherited; do not add more.

### Proofs

- DIGESTS: commit 1 must leave every section equal. For the content commits, compare a default run section by section, resolved by content id: only the meta and content-hash sections may differ. If buildings, people or anything else differs, find the cause (first suspect: id order); do not re-record it. Grammar golden digests must not change at all.
- Say plainly if the compared world has none of these buildings: then the pair proves 'unchanged' and nothing about the new behaviour.
- Content tests: each new id sorts after core:building/workshop; each is offered only to someone who knows its technique; the hall has more places than any workshop; every shape of every new program expands.
- Structure: every shape of every new program passes the real checker under full live load and snow at usual quality, with its lowest margin printed.
- Need rules tested both ways: at the places and one above; rent credit zero and positive; drive below and above the threshold; unable to pay; technique unknown.
- A busy firm that cannot afford a hall still gets a workshop, as civ-sim/tests/homes.rs:818 shows today.
- Scenes: hall built, firm moves, old workshop handed on or left spare; rooms built, landlord sleeps there, lodger housed upstairs; each stands a year, can fall and be cleared; siting and building rules obeyed.
- Save and load mid-build and after the move, and the run continues equal to the unsaved one. Old-save suite loads.
- Detailed day and household-resolved day both run through a build and a move.
- A taught paired run printing counts of each building, person-day cost and longest piece of work, before and after.
- Checks: tests of the touched crates in simcheck, clippy with warnings denied, tools/gen-schema.sh --check shows no change, web unit and browser tests for the marks.

### Note for the builder

Build B21 from claude/batch-1224c plus B02. No save number, no wire change; one content API number only if you add an optional building key (247 in the tree; the b02 and b17 worktrees both claim 248).

Know first:
1. The brief is out of date. Knowing trusses or storeyed posts changes no design today: design_within in civ-agents/src/build.rs reads only systems 2-4. Fix this first: when a program's own technique is its trussed-roof or storeyed-posts system, set that parameter. No existing program has such a technique, so old designs must stay bit-identical.
2. Name new building ids so they sort AFTER core:building/workshop (workshop_hall, workshop_power_house, yard_rooms). The catalog index seeds style draws; the brief's own names would change old worlds.
3. A firm with a standing building never gets another, and works in the first one listed. For a hall, relax that check in both workshop_plans and begin_home, and release the old workshop when the hall is roofed.
4. workshop() caps need at the most places on offer. With a hall listed, a firm too poor for it would get nothing, so fall back to an affordable workshop.
5. Rooms are the landlord's OWN home with spare floors; ADR-0040 defers absent landlords. Offer them only where rent credit is above zero, because new_home always takes the most floor.
6. A Work building with no firm is taken as a spare workshop. Exclude power houses from that.
7. Stay at four storeys or fewer; taller shapes are never costed.

Order: design rule; hall content; outgrown-workshop move in population/later_buildings.rs with one small hook; rooms and gate; power house after B17; observer words in civ-sim/src/look.rs and marks in web/src/buildings.ts; then shop, or defer it with a reason. Push each separately.

Update both programs lists in civ-content/tests/content.rs (about :943 and :995).

Need comes only from hands, set machines' crews, rents seen, or drives standing. No dates, no guarantees. If a default world builds none, report zero. Do not loosen budget, season, siting or structural limits to make them appear.

Prove: exact digests equal by content id except meta and content; grammar goldens untouched; every new shape passes the real structural check; need rules both ways; scenes of building, using, moving, letting, falling and clearing; save and load mid-build; both kinds of day; a taught pair with counts and person-day cost.

Unverified: post and roof margins (my arithmetic suggests 20 cm storeyed posts and 8-9 m trusses are ample), where sales happen, and the map view's drawing code. Read the research the content cites before fixing sizes.

Rebase often: B05, B08 and B17 also edit population.rs, firm.rs or look.rs.

### Note for the reviewer

Check:
- New ids sort after core:building/workshop, and default digests differ only in meta and content.
- Design changes reach no program whose technique is jointed_frame or roundhouse.
- A busy firm that cannot afford a hall still gets a workshop.
- After a move, firm_site, firm_sites and the save agree on one workplace, including when loaded mid-build.
- Power houses never pass as spare workshops.
- Rooms are not chosen where no rent has been seen.
- Mass-wall fallback in at_hand still gives rooms storeyed posts, and every shape passes the real margin check.
- A storey limit below the rooms' minimum gives no home, not a panic.
- No date, era or guarantee drives any need rule, and no limit was loosened.
- Zero counts are reported.
- No new whole-world scan per household.
