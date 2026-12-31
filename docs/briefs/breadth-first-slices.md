# Breadth first: the slices, in full

Status: **design; a slice that is built says so under its title** (2026-12-23). The specs an agent builds from, one for each slice of
[breadth-first.md](breadth-first.md), which gives the reasons, the order and the waves. Line numbers are those of
`a2a41f13` and will move: read the code before trusting one. Save, wire and content API numbers are taken at landing.

## B01. The arc, by decade: a command that says how far a world got

- **Branch:** `claude/arc-command`. **Size:** S. **Waits for:** nothing.
- **Saves and wire:** none
- **What changes in lived worlds:** None: it only reads.
- **Files:** `kernel/crates/civ-host/src/arc.rs`, `kernel/crates/civ-host/src/main.rs`, `kernel/crates/civ-host/src/commands.rs`, `kernel/crates/civ-host/tests/arc.rs`, `README.md`

GOAL. A read-only host command that runs a world and prints one row every N years, so every later slice can say whether worlds advance.

BUILD. `civ-host arc --start <name> --groups <n> --seed <n> --years <n> --every <n, default 10> [--detailed] [--json]`. New module kernel/crates/civ-host/src/arc.rs, wired in main.rs and commands.rs. Create the world exactly as `run` does; advance with Sim::begin_skip / end_skip (civ-sim/src/skip.rs; see engine.rs about line 1859 and civ-sim/tests/resolution.rs about line 622 for use), or in the detailed mode with --detailed.

ROWS: people; settlements; largest settlement; share of work hours spent farming; households fed mostly by pay or purchase; techniques known, by domain; techniques found and lost since the last row; non-food goods made; energy by source; installations in use; deaths by cause; births; pay in kg of grain an hour; food bought; hectares sown against hectares workable in reach (one recorded hearth packs 73 of 180.6 ha, PROJECT_PLAN.md:18719); wall seconds per simulated year. Where the kernel keeps no count, print `-` and say so in the README; do not add counters to the kernel. TimeUse counters are not saved (population.rs:659-672), so a loaded world shows `-` until they refill. Header: seed, start, groups, content digest, pace (1 until B06 adds --pace).

RULES. No RNG draw, no mutation, no words for eras. Use the Sim's own readers, not a second computation.

BASELINE (run by the integrator, not the builder): 2 groups and 8 groups (about 1,000 people), ten skipped years each, and one short detailed run. Record seconds per simulated year: this decides whether the household week moves off the deepen list.

COMMON RULES. Branch from the head that holds the in-flight branches. Follow AGENTS.md. Never weaken a test. Never claim what was not run.

**Proof.** A test runs the same seed with and without the command and compares digests exactly. A test checks people, settlements and known techniques against the Sim's own readers. JSON output parses. Workspace tests, clippy and smoke pass.

## B02. One file for one invention, and a check that people can reach it

**Built 2026-12-24** (content API 248; `PROJECT_PLAN.md` §7 M11 and §9, "One file for one invention"). Where it
departs from this spec, and why:

- *Codes.* Beside E3008 (unreachable), E2007 (the core names another pack), E3009 (a needed good nobody would want
  before, or no work to try it at that anybody would do), E3010 (no use), E3011 (no cost) and E3012 (a verb not read yet).
- *The report is an example,* `cargo run --release -p civ-sim --example reach [-- --scale 6 --seed 3]`: it makes a
  default world to count its ore, which `civ-content` cannot, and `civ-host` was B01's.
- *`population.rs` was touched* (one closure): a household wants no store nobody in it can make. Without it every
  household would have cut reeds for sacks it cannot plait. For B03 to keep as it moves that block.
- *Plaiting does not answer grain's spoilage:* that would set every household with a full store trying at once.
  B06 names it with the other troubles.
- *No want is shipped:* one that nothing serves does nothing. B05 brings the first with its goods.

What B05, B06 and B27 make people want must be added to `wanted` in `civ-content/src/reach.rs`, or its report and E3009
will still call it unwanted.

- **Branch:** `claude/invention-files`. **Size:** M. **Waits for:** nothing.
- **Saves and wire:** none; content API raised
- **What changes in lived worlds:** Households that know how plait sacks and keep grain in them.
- **Files:** `content/later/**`, `content/README.md`, `kernel/crates/civ-content/src/lib.rs`, `kernel/crates/civ-content/src/invention.rs`, `kernel/crates/civ-content/src/want.rs`, `kernel/crates/civ-content/src/reach.rs`, `kernel/crates/civ-content/src/technique.rs`, `kernel/crates/civ-content/src/good.rs`, `kernel/crates/civ-content/tests/content.rs`, `kernel/crates/civ-agents/src/effects.rs`, `kernel/crates/civ-agents/src/lib.rs`, `kernel/crates/civ-agents/src/params.rs`

GOAL. Let a whole invention be added as one content file, in a second pack, and refuse one that does nothing or that nobody could ever find.

PACK. content/later/pack.toml (id `later`). The core never names a `later` id; add a check. Raw goods, digging and gathering activities and deposits belong in core, because exactly one land profile is allowed (E3004). civ-content/tests/content.rs asserts one pack (about :139) and its fixture loader copies only core files (:30-107): change the one-pack assertion openly with the reason, keep the core-only fixtures, add a second loader that carries both packs.

KIND `invention` (content/later/invention/<name>.toml): one [technique], [[good]], [[recipe]], optional [[dig]] / [[gather]] tables that point at core goods. The loader expands them into ordinary entries plus a generated make activity for each recipe, ids `later:<kind>/<name>`. These files are exempt from the one-id-per-path rule (check_identity, civ-content/src/lib.rs about :2180); test the exemption. Errors name the file and table.

KIND `want` (content/later/want/<name>.toml): id, name, hours_per_year, per person or household, needs. Compiled only; B05 makes it live.

EFFECTS. New civ-agents/src/effects.rs. A good may carry `[[effect]]` with a verb from a closed list: serve, work, season, soil, health, know, tell, drive, hands; plus target, amount, quality. Compile to side tables in ONE new field of Catalog (civ-agents/src/params.rs:865). `const LIVE: &[Verb]` starts empty; a file that uses a verb not in LIVE is refused with a clear error. Each later slice adds its verb when the kernel reads it. Effect goods are tools with per_worker 0 so they wear and are held like tools.

SKILLS. content/later/skill: textiles, machining, chemistry, electrical work, medicine, computing; founder_level 0. Every later technique names a domain. Mind resolve_starts (civ-content/src/lib.rs:1700-1797).

REACH, new code E3008 (codes end at E3007): build on the `beyond_finding` walk that claude/inventable-electric added to civ-content/tests/content.rs; move it into civ-content/src/reach.rs over all packs. No exceptions list. It also prints a report: cheapest route to each technique in finding hours, and expected years at 150, 1,000 and 5,000 people (assumptions: 70 % grown, a third of those trying 100 h a year, mean = e50_h/ln 2, every find shared), and iron and copper needed by the cheapest path against the ore a default world holds.

RULES FOR PACKS OTHER THAN CORE: every good has a use (food, tool, material, building, store, fuel, money, policy, burial or a live effect); every good's own cost resolves in value.rs's rounds; no technique has e50_h above 600,000. For core these are reported only: slag, coal tar, gas liquor and sludge are true byproducts. There is no limit on chain depth.

FIRST CHAIN. A sack plaited in ONE recipe from gathered thatch or reeds, a grain store. It works through the existing store branch like a pot from clay. Do not make it from cloth: an intermediate made material for a store returns NotNeeded until B03.

Optional fields `look` and `field` (field size a tool allows, read by B09). Raise KERNEL_CONTENT_API from 247 to the next free number everywhere it is written.

COMMON RULES. Land after claude/inventable-electric. Numbers of saves, wire and content API are taken at landing. Vocabulary only, no events or eras. Never weaken a test.

**Proof.** An invention file compiles to exactly what hand-written entries give. One failing fixture for each error. A scene in which a household plaits a sack and keeps grain in it. A save made before the slice loads. Digests cannot match, because saves hold the id lists (civ-sim/src/persist/agents.rs:242-263), so the decoded world is compared by content id. Wall cost per added good is reported.

## B03. The best way it can work

**Built 2026-12-24** on its branch; the paired dashboard is still to run (`PROJECT_PLAN.md` §9, "The best way it can
work").

- **Branch:** `claude/best-way`. **Size:** L. **Waits for:** nothing.
- **Saves and wire:** none
- **What changes in lived worlds:** Households, workshops and hired hands use the way that costs them least, and make the parts of what they are making.
- **Files:** `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/population/trying.rs`, `kernel/crates/civ-agents/src/population/shortfall.rs`, `kernel/crates/civ-agents/src/population/sowing.rs`, `kernel/crates/civ-agents/src/population/drive.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/make.rs`, `kernel/crates/civ-agents/src/history.rs`

GOAL. People choose the cheapest way they can actually use, and make the parts a thing is made of. Today a tool's way is the first recipe by index (civ-agents/src/make.rs:240-410), a material's the first workable one unless salvage differs (population/market.rs:3800-3835), and a firm's the first crewed workable one (population/firm.rs:905-1003).

COMMIT 0, pure moves, digests exactly equal, landed alone: from civ-agents/src/population.rs move the `trying` closure (about :7148-7190) to population/trying.rs; the material shortfall block (about :6072-6200) to population/shortfall.rs; plan_sowing/plan_sow_ha (about :10141) to population/sowing.rs; the power helpers (about :9195, :11849-12095) to population/drive.rs. In the same commit set aside receipt reasons once, in civ-agents/src/history.rs (numbered by hand, saved, append only; in use are 0-33 and 100-169, re-check after the in-flight branches): 34 a want served, 35 worth over its life, 36 a trouble tried at, 37 short in the market, 38 pay, 39 goods that move people; 170 nothing came of the trying, 171 no drive, 172 would not teach, 173 cannot pay, 174 spare. Add their words where labels are written.

COMMIT 1, one cost rule used in four places (tools, materials, hiring, and best_make's BetterWay reason): the household's own hours per unit, counting tool wear, fuel and energy, crew, and inputs at own cost (value.rs `own_costs` already takes the cheapest over recipes). Among ways the household can work now, take the least; ties keep today's order. If a better way needs a tool it lacks, want the tool only when the hours saved over the tool's life exceed its cost.

COMMIT 2, a store good's made materials walk through market::MaterialWants::toward with made_for set, as tool wants do (population.rs:6095-6131). Today :6170-6195 raises tool_material only, so yarn or cloth for a sack would never be made.

Do not raise MATERIAL_DEPTH (3, market.rs about :3904) or value.rs ROUNDS (4) unless both move together with a measured cost; B08 lets deeper intermediates be bought instead.

In core, pig iron, brick, flour, iron and bread have several recipes, so default worlds may move: explain each change found in a one-year run.

OWNS population.rs, market.rs and firm.rs in wave A. START only after claude/ferry-ask, claude/hday-retarget-1223 and claude/batch-1223b have landed: they edit the same files.

COMMON RULES. Works in the detailed and the household-resolved day. No plot, no guaranteed outcome. Never weaken a test.

**Proof.** Exact digests for commit 0. Unit tests with two recipes for one good: the cheaper wins, a tie keeps the old order, a missing tool is wanted only when it pays. A scene in which a store good with a made intermediate is completed. A one-year default run with each difference explained. A paired dashboard if more than bread moves.

## B04. See it advance

- **Branch:** `claude/see-it-advance`. **Size:** M. **Waits for:** nothing.
- **Saves and wire:** wire: next free minor, additive; no save change
- **What changes in lived worlds:** None: only what the watcher sees.
- **Files:** `kernel/crates/civ-schema/schema/*.fbs`, `kernel/crates/civ-schema/src/generated/**`, `kernel/crates/civ-sim/src/frames/progress.rs`, `kernel/crates/civ-sim/src/frames/facts.rs`, `kernel/crates/civ-sim/src/frames/buildings.rs`, `kernel/crates/civ-sim/src/labels.rs`, `web/src/**`, `web/e2e/progress.spec.ts`

GOAL. The watcher can see what a world has found, uses and lost, and later slices can show new facts without touching the wire again.

PROGRESS. One new frame `progress` in civ-sim/src/frames, built from saved histories: each technique with who found or brought it, when and where, how many know it now, whether it was lost; machines standing and in use; latest finds and losses. Web: a Progress page and a chronicle filter. Order by domain and by time found. Never an era name, and nothing in civ-agents may read it.

DESCRIPTION. A small table beside civ-sim's labels.rs that describes a settlement by what stands there (wall materials, chimneys, wheels, lines). On the map colour buildings by wall material, shade by height, mark installations, and show a powered road engine as powered.

FACT ROWS. A generic wire table Fact { key, label, value, unit, why } and civ-sim/src/frames/facts.rs that gathers rows for a person, household, firm and settlement. The four pages show any row they are given. Later slices (wants met, power used, projects, health) add rows only here, with no wire change. First rows: hours put into trying and the expected hours of each technique a household could find now.

Leave places on the page and in the frame for the pace of finding (B06) and a scenario label (B10).

Take the next free wire minor after 123 at landing; regenerate with tools/gen-schema.sh (flatc 25.12.19), never merge generated files. OWNS civ-sim/src/frames/buildings.rs in wave A.

COMMON RULES. The kernel owns truth; the web only shows it. Plain words. Accessible names for new controls. Never weaken a test.

**Proof.** Exact world digests before and after. Kernel test: every known technique in a scene appears once with its true finder. Web unit and end-to-end tests with a small world and an old save. tools/gen-schema.sh --check passes.

## B18. Iron in the ground, and new ores for worlds already saved

**Built 2026-12-24** on `claude/iron-in-the-ground`, saves 235 (`PROJECT_PLAN.md` §7 M11 and §9,
"Iron in the ground"). It departs from the text below in one thing: a save with no count is taken as
having counted no rules, not five, and gains the bodies of each keyed rule that has none in it, so
a world from before coal gains coal too. The dashboard pair is still to be run.

- **Branch:** `claude/iron-in-the-ground`. **Size:** S. **Waits for:** nothing.
- **Saves and wire:** save: one additive number
- **What changes in lived worlds:** Iron can be dug from ore bodies as well as picked from bogs, in old worlds too.
- **Files:** `content/core/land/temperate_valley.toml`, `content/core/activity/dig_iron_ore.toml`, `kernel/crates/civ-land/src/deposits.rs`, `kernel/crates/civ-land/src/lib.rs`, `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`, `kernel/crates/civ-schema/src/lib.rs`, `kernel/crates/civ-content/tests/content.rs`

GOAL. End the shortage of iron that would stop engines and works, and let ores added later reach old worlds. Today the only iron is bog ore, 30 kg/ha of wetland and 3 of floodplain, never renewed (content/core/land/temperate_valley.toml:419-441). A kilogram of bar takes about 10 kg of ore by the bloomery and 2.7 by the blast furnace.

CONTENT (core). Append, LAST in the file, an iron_ore [[deposit]] with keyed_ids = true, as coal does (:534-556). Priors: upland, about 0.4 bodies per km2, radius 20-60 m, thickness 0.5-2 m, density about 1,500 kg/m3, quality 0.4-0.8. Add core activity dig_iron_ore modelled on dig_ore.toml. Keep bog ore. Correct the old comment that says iron cannot be a deposit because ids would move: keyed ids solved that.

PLACEMENT IN OLDER WORLDS. Each rule has its own RNG key (civ-land/src/deposits.rs:150) and keyed ids by rule index (:63), so an appended rule moves nothing else. Today placement on load happens only for saves before schema 19 (civ-sim/src/persist/agents.rs about :1641, persist.rs about :1024). Save one number: how many deposit rules this world has placed. Absent means five for schema 19 and later. On load, place only the bodies of keyed rules beyond that number, once, note it in the world's record, and save the new number. place_deposits is in civ-land/src/lib.rs:934. Add a test that the core rule order is append-only.

REPORT. A test table: iron and copper ore within digging reach of default sites against what the cheapest path to each core machine needs. Copper matters as much: one M11 run had 408 kg of iron and no copper ore, another 121 kg of copper and no iron.

Note in the slice's record that this is an authoring prior for a temperate valley, not a guarantee near any settlement: bodies are still found by walking within 50 m or by prospecting (population/deposits.rs).

FILES THAT SAVE CHANGES TOUCH: tce_save.fbs, generated code, civ-schema/src/lib.rs, persist.rs, persist/agents.rs. Take the save number at landing (next free is 237 after batch 1224d).

COMMON RULES. Older saves load. Never weaken a test.

**Proof.** A new world has the bodies and all other bodies keep their ids and places. A save from before gains them once and not again on the next load. A scene in which a household digs iron ore and smelts it. A default-start dashboard pair, which may be batched with another wave A slice.

## B28. Copper in the beds

**Built 2026-12-24** on `claude/copper-in-the-beds`, no new save number (`PROJECT_PLAN.md` §7 M11 and
§9, "Copper in the beds"). The dashboard pair is still to be run.

- **Branch:** `claude/copper-in-the-beds`, from `claude/iron-in-the-ground`. **Size:** S. **Waits for:** B18.
- **Saves and wire:** none; B18's count of the rules laid is used.
- **What changes in lived worlds:** Copper ore lies in a second kind of body, older worlds included, and people short of copper look over gentler ground too.
- **Files:** `content/core/land/temperate_valley.toml`, `kernel/crates/civ-land/src/deposits.rs`, `kernel/crates/civ-land/src/lib.rs`, `kernel/crates/civ-agents/src/population/deposits.rs`, `kernel/crates/civ-agents/src/population/digging.rs`, `kernel/crates/civ-content/tests/content.rs`, `kernel/crates/civ-sim/tests/copper.rs`

GOAL. A world's people can come by enough copper for the electric age without being handed it. B18's report found bodies of iron ore in reach of five default sites of five, and of copper ore of two; the other three have 128 to 1,290 kg of loose ore, against 2,400 kg for one dynamo. Copper is patchy and many valleys hold none (research 03-05 §1.1), so the present rule is not made denser. The research names a second family the world lacks, copper hosted in sediments (03-05, the copper row of §1.1 and the USGS sediment-hosted models of its sources): larger bodies of poorer ore in basins, beside today's small rich bodies on upland slopes.

CONTENT (core). One more copper_ore [[deposit]], LAST in the file, keyed_ids = true: larger, poorer and often covered beds in gentle low ground. Terrain, depth, thickness, grade and exposure from the research where it gives figures, else marked as authoring priors. No new good, activity, recipe or technique, and the dynamo's recipe is not touched.

POOR ORE COSTS MORE. A body's `quality` is the share of what is dug that is fit for use: a kilogram of rock from a poorer body gives less ore, and an hour's digging brings less home. What comes home is picked ore, the same from any body, so it smelts alike. Use that; add no second grade.

TWO RULES FOR ONE GOOD. The kernel took a good's first rule for how a body is dug, what water it passes and where people look. Each body must follow its own rule, and those who look must go over the ground of every rule for the good.

OLDER WORLDS gain the beds once, by B18's count, with no new save number.

REPORT. B18's table for copper, over at least twelve default sites and for worlds of three and ten settlements: bodies in reach by kind, how much, how many settlements of several have some, and the hours of digging and smelting for one dynamo's copper by each. A single place may still lack it: that is the point of trade. The aim is that most worlds of several settlements hold enough somewhere people can find it. One NUDGE entry for the counts, one pass of tuning.

SAY PLAINLY whether finding, digging and carrying it happens by today's rules, and what would stop it, with file and line. Do not build those. No scripted find, no guarantee.

COMMON RULES. Older saves load. Never weaken a test.

**Proof.** The report as a scene. A scene in which a settlement looks for, finds and digs such a bed. An older world gains it once and not twice. Mass and grade tests. An old save loads. New worlds change, so digests differ: say how. The paired dashboard is the integrator's.

## B05. Wants, and the goods that meet them

**Written, not yet run** (2026-12-30, on `claude/wants-and-goods`; no save or wire number, content API 251,
ADR-0047). **Nothing here has been compiled**, so the proof below, the table of costs, the digests and the paired
dashboard are all still to come. Where it departs from this spec, and why:

- *Two places list wants in a running world, not three;* the third is a test's. All of them now read
  `population/worth.rs`, and so do lamps, which a household used to offer for sale while it wanted one.
- *What such a good is made of is scored by the share of worth the good leaves,* not as a tool's materials are, or reeds
  for a blanket would press as hard as a missing sickle.
- *Those who cannot make a good want it once they have heard of the craft or can see it for sale.* Before, only who could
  make a thing ever asked for one.
- *Season is a factor and soil is kilograms of nitrogen a hectare*, so that no harvest comes of nothing.
- *A first garment is a wrap of 660 g, not the 242-hour tunic of the research:* some 56 hours of a practised hand and 100
  of a beginner's, from cut stems.
- *A blanket covers two at half the quality.* An hour spent on either brings much the same.
- *A little of a material nobody at home has is made to see what it is good for* (left over from B06). It changes lives
  wherever someone knows charcoal, the bloomery, forging or mud brick.

Reckon with, when it is read: every household whose food is safe now has a want unmet from its first day, which takes
sessions of trying that went to other troubles before, so the long scenes of B06 and B30 may come out otherwise. Soap
will be rare until there are beasts (B20): a kilogram of tallow is twenty of game. In the default start cloth waits on
three finds one after another, and a pair of worlds with no cloth in it says nothing about cloth: read a taught village
too. Its command, three years taught beside untaught, is in `kernel/crates/civ-sim/tests/wants.rs`, the scenes too.

**Left for later:** cold and season, sizes and age, mending and hand-me-downs, dye and status, any effect on health, wool
and flax (B20), selling yarn and cloth as such (B08), other wants for the slices whose goods meet them.

- **Branch:** `claude/wants-and-goods`. **Size:** L. **Waits for:** B02, B03.
- **Saves and wire:** none expected: goods are held in existing stores
- **What changes in lived worlds:** Families make, trade, use and wear out clothes, blankets and soap when food is safe.
- **Files:** `decisions/ADR-0047-wants-and-effects.md`, `kernel/crates/civ-agents/src/population/worth.rs`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-agents/src/population/picking.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-agents/src/effects.rs`, `kernel/crates/civ-sim/src/frames/facts.rs`, `content/later/invention/*.toml`, `content/later/want/*.toml`

GOAL. People want more than food, tools and shelter, and make, buy, sell and wear out goods for it. ADR-0047 `wants and effects` (check the next free ADR number).

ONE WORTH. New population/worth.rs: a single function that returns tool, lamp and effect wants together. Call it at all three live places where wants are listed today through make.rs:90 tool_wants_for: population.rs about :5932 (deciding), population/market.rs about :878 (what a household holds back from sale), population/picking.rs about :553 (salvage). Founders' two uses (found.rs about :725, population.rs about :2366) stay on tool wants. Test that the three places agree for the same household.

WORTH OF A GOOD = want's hours a year x people served x ln(1 + quality) x food security. Food security is 1 with stores to the next harvest and falls toward 0 as they shorten, so nobody weaves while the family goes hungry. More quality is always worth a little more: no ceiling. Goods already held for a want count first.

DECIDING. Add a branch for effect goods to best_make (population.rs about :6900-7040), and use the same worth in unmet demand, offers and purchase choice. For this slice an effect good may be ordered and sold as tools are; materials are B08. Reason code 34 on the receipt.

VERB `serve` goes LIVE. Three more hooks are added now and are neutral (1.0) until content uses them, with the holder in their signature so later slices need not touch the callers: work_factor(ctx, stores, activity); growth terms (ctx, stores, crop, field) in two parts, season and soil; health_factor(ctx, household, person, risk). Call them in the detailed and in the household-resolved day (population/resolution.rs), and prove each with a made-up live effect in a test fixture.

CONTENT (invention files). Cordage, spinning by hand, weaving, with bast from reeds so that it works before flax and wool exist (07-07 TX01-TX06); garment, blanket; soap from tallow and wood ash (authoring prior). Wants: warmth and dress, cleanliness. Clothing changes comfort only here; no health claim.

PAGES. Rows for wants met and unmet and by what, through civ-sim/src/frames/facts.rs. If B04 has not landed, wait for it to land for this part.

COST. Skip goods that are unknown, unheld and not on offer. Report wall time per simulated year.

NUDGE to log: hours a year for each want and the fall-off with food, one pass.

OWNS population.rs and market.rs in wave B.

COMMON RULES. Older saves load. No plot. Never weaken a test. The later pack is never named by core.

**Proof.** Unit tests of worth, including no effect goods made when stores are short. The three call places agree. A scene from reeds to a worn-out garment that is replaced; a second household buys one. Hooks proved with a fake effect in both day modes. Paired dashboard from the default start that reports how many garments, blankets and soaps were made.

## B06. Trying at any trouble, and the pace of finding

**Built 2026-12-24** on `claude/trying-and-pace`, wire 1.125, saves 237, content API 250 (`PROJECT_PLAN.md` §7 M11 and
§9, "Trying at any trouble"); the paired dashboards and the arcs at pace 1 and 10 are still to run. Where it departs
from this spec, and why:

- *The first batch and the trouble of an unmet want* are not built: they read B05's making and `worth.rs`. Their places
  are marked in `population/trying.rs`. Until then a bloom and charcoal are at nobody's home before they are wanted, and the
  reach report still lists the bloomery, forging and what follows.
- *A trouble is felt from 5 % of a household's life, but one kind of work from 2 % of its work.* Grinding is about 2 % of
  waking hours and 6 to 9 % of work: a floor of a twentieth of life would have left the water mill's own trouble unfelt.
- *Points run from 1.4 to 2.0,* not in proportion to the share: rest is worth 1, and nothing under it is chosen.
- *The pace multiplies the hours inside the chance,* not the chance: at 100 times the chance would pass one.
- *Curiosity's quarter and the fifth at what cannot come off* were added by wave B's review and by "Trying at nothing".
- *No `NewWorld` field:* the pace is set on the world just made, before its first minute.

- **Branch:** `claude/trying-and-pace`. **Size:** L. **Waits for:** B02, B03.
- **Saves and wire:** save: pace and tallies, additive; wire: additive
- **What changes in lived worlds:** People try at what troubles them most, more often when it hurts, and finds come about six times as quickly as today.
- **Files:** `kernel/crates/civ-agents/src/population/trying.rs`, `kernel/crates/civ-agents/src/population/knowledge.rs`, `kernel/crates/civ-agents/src/decide.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-content/src/technique.rs`, `content/core/people/early_farmers.toml`, `content/core/technique/*.toml`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/*.fbs`, `kernel/crates/civ-host/src/arc.rs`, `web/src/**`

GOAL. Finding happens at a rate a watcher can live with, for reasons people feel. Today a try session (60 minutes, at most one in 7 days) answers only spoilage, and the rest of finding is 1 % of hours in the activities named by `tried_in`. The chance is 1 - exp(-ln 2 x h / e50_h) (population/knowledge.rs:147-152).

TROUBLES. Widen content `[answers]` to name wants, activities, goods and hazards. Score a trouble by the share of life it costs: spoilage, fire, flood, illness, hunger, an unmet want, an activity that eats many hours, a good always lacked. Never score by what the unfound thing would give: people do not know it. Reason 36.

TALLIES. A small saved table per household: hours by activity last season, and goods lacked. Fill it in both day modes; test a save made in mid-season.

TIME. The gap between sessions falls from 7 days to 2 as the trouble's share of life rises from 0.05 to 0.5, and still competes with leisure and work. The research gives ordinary craft workers 0-10 % of working time (07-11 section 2.2). A quarter of the time is for paid researchers, B14.

TOGETHER. Members of one household pool the prerequisites they know in a session (today one person must know them all: population.rs about :7165, knowledge.rs about :782). B19 widens this to tied households.

A FIRST BATCH (added 2026-12-23, after `claude/inventable-electric` found the early steps shut). A household that knows how to make a thing which nobody it knows of has, and which one of its wants, tools or designs could use or which it has not yet seen used, may make one small batch to see what it is good for: charcoal, lime, a bloom, coke. It is a try session like any other, scored by curiosity's small share of time and not by what might follow, and each such thing is tried once in a while, not every season. Without it a find that needs charcoal or a bloom at home waits for a good nobody wants. B02's reach report must also list, for every technique, the needed goods that nobody would want before it is known, and this slice must leave that list empty from firing to forging.

TRYING AT NOTHING. Some sessions aim at a technique that cannot be found yet; could_find refuses it as today, and the receipt says nothing came of it (reason 170). No new kind of target. `needs` may be met by a known deposit or a sample as well as a store.

VERB `know` LIVE: a good raises the hours a session counts for, with a ceiling.

SCALE. `[knowledge] find_scale = 6` in content/core/people/early_farmers.toml divides every e50_h. Record why in the content and the plan: the hardest core step, 600,000 h, becomes 100,000 h, the top of the grid 07-01 section 2.3 tests; a world of hundreds stands for a wider one. Do not edit any e50_h.

PACE. `finding_pace`, an integer in thousandths, 100 to 100,000, default 1,000. It multiplies the chance only. Saved. Set at creation through a setter on NewWorld (built in about 173 places: do not add a required field), and at any time as a logged observer control like force_climate (civ-sim/src/lib.rs about :1150), in older worlds too, with a chronicle entry and the value in the header. Create dialog: 1, 10 and 100, each with the expected years for 150, 1,000 and 5,000 people from B02's report. Add `--pace` to `civ-host arc` if B01 has landed.

Tests of the core that assert find times change only by the stated scale, openly.

NUDGE to log: weights of troubles, share of time, find_scale; one pass.

This slice adds no route to the dynamo, gas engine, road engine or telegraph: claude/inventable-electric does. Leave population.rs to B05 except the call into population/trying.rs, which B03 moved out.

COMMON RULES. Older saves load at pace 1. No dates, no guaranteed find.

**Proof.** Statistical test of the chance at paces 1 and 10. Pace 1 with find_scale 1 and one-person trying gives the old chance. Mid-season save and load continue exactly. A changed pace is in the chronicle and survives a save. Paired dashboard, hunger and hours lost to trying read first. Arc runs at pace 1 and 10.

## B30. Doors to metal

**Written 2026-12-25** on `claude/doors-to-metal`, no new save, wire or content API number. **It compiles
and lints; none of it has been run or measured yet**, so the proof below, the reach report and the paired dashboard are all still to come.
Where it departs from this spec, and why:

- *The handful asks that a good be a material or a fuel,* and the first thing its recipe makes: nobody makes a handful of
  an engine, nor smelts for the slag. Three makings are allowed, one after another (`HANDFUL_STEPS`, NUDGE).
- *A trouble is one trouble however many techniques answer it,* and which of its answers people happen on is a draw of
  its own, or the three answers to the want of an axe would make it three times the trouble.
- *Forging's own work* is making axes, hoes and sickles of stone and wood, and copper work. *The dynamo* is also tried at
  copper work and at minding a mill's wheel; *the gas engine* at digging and coking coal; *telegraphy* at smelting copper
  and at writing. Lighting lamps was thought of for the gas engine and left: it is one paid round, not everyday work.
- *The first engine's second place is the forge.* That alone would not have been enough: it also asked for coal at home.
  It is tried with firewood now, as it burns any fuel. Bailing iron and clay pits would have been the truer place, but
  only coal lets water into a pit here.
- *No new content API number:* these are values of keys the content has, and content files alone never raised it.

Reckon with, when it is read: one hour in a hundred of all wood gathered counts toward charcoal now, for whoever can
fire and has wood at home, beside the sessions; and each gathering by someone who does not know charcoal reads the
household's stores once more. Firing, not touched here, is still tried only at making pots, and is the first door.

The scenes are in `kernel/crates/civ-sim/tests/doors.rs`. The long ones, three foundings of 120 people for up to ten
years with everything in place and ten with a part taken out, are ignored and carry their command; how long they take is
not known. The parts taken out are the handful and the new work. The third, whose turn it is, has no switch: the scene
says which two files to put back to see it fail without. The spec's reasons are in `wave-h-prep.md`.

- **Branch:** `claude/doors-to-metal`. **Size:** S to M. **Waits for:** B06, and a reading of where a default year's hours go (`claude/season-hours-diag`).
- **Saves and wire:** none; the content API number at landing.
- **What changes in lived worlds:** A default world can come from its pots to charcoal, copper and iron by its own trying.

**Why** (`wave-h-prep.md`, first part). B06 opens the quern and the water wheel and then stops. Firing is tried only at making pots; charcoal and copper only at kilns nobody lights before bricks are wanted; the bloomery only at burning charcoal, which nobody does before iron, or at smelting copper, which a family does about once in 30 years; forging only at smelting iron. A try also asks for each made good at home already, so a bloom has to be there before anyone could think of a bloom.

1. **A handful will do.** In `could_try` a made good counts when someone at home knows its recipe, its raw things can be fetched and any fixed tool is held, at most three steps deep. The reach report uses the same rule. NUDGE.
2. **Work people really do.** Content only: charcoal is also tried at making pots, firing tiles and gathering wood; copper at making pots and firing tiles; the bloomery at making pots, firing tiles and gathering bog ore, and it answers the lack of an axe, a hoe and a sickle, as forging does; forging gets everyday work of its own; the dynamo, the gas engine and telegraphy get work done by then; the first engine gets a second place to be tried, so that a place without coal is not shut out. A technique names a trouble people have or work they do, never the invention that should follow.
3. **Whose turn it is.** Curiosity is drawn evenly among the open techniques whose work the household does, not by hours, as grinding and wood take nearly all of them. A session at a trouble is drawn among the felt troubles by how hard each presses, not always the single worst, or everything waits behind grinding. NUDGE.

**Proof.** Lived, at pace 1: a household without copper that knows firing and charcoal holds sessions at the bloomery within a season, and does not once its new line is taken out; the hours tried at each step are printed. A household that knows the bloomery and charcoal and can fetch iron ore can try forging. At the greatest pace a settlement comes from pots to a forged tool over a few seeds, and does not with each of the three parts taken out in turn. The reach report alone proves nothing: it goes clean with the bloomery still shut. With trying switched off, lives are equal but for the content id. A paired dashboard for harm: hunger, field hours, hours spent trying.

**Then B19 at once.** It edits the same files, so not beside this slice; before it, a find dies in one family and no arc reading can be judged.

## B17. Any drive, by the day

**Built 2026-12-24** on its branch, saves 236 and content API 249; the paired dashboard is still to run
(`PROJECT_PLAN.md` §7 M11 and §9, "Any drive, by the day").

- **Branch:** `claude/any-drive`. **Size:** L. **Waits for:** B03.
- **Saves and wire:** save: one additive table
- **What changes in lived worlds:** Mills, hammers, looms and lifts can be turned by engines and current as well as by water, within one day's power.
- **Files:** `kernel/crates/civ-agents/src/population/drive.rs`, `kernel/crates/civ-agents/src/population/mills.rs`, `kernel/crates/civ-agents/src/population/lifts.rs`, `kernel/crates/civ-agents/src/population/wires.rs`, `kernel/crates/civ-agents/src/population/engines.rs`, `kernel/crates/civ-agents/src/population/destructor.rs`, `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/make.rs`, `kernel/crates/civ-content/src/good.rs`, `kernel/crates/civ-sim/src/frames/buildings.rs`, `kernel/crates/civ-sim/src/frames/water.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`

GOAL. A machine that needs turning may be turned by a water wheel, an engine or a motor, and nothing ever gives more than its rating or its fuel.

TODAY. The rating is read separately in population.rs:9196 and :11849, population/firm.rs:535, lifts.rs:77, wires.rs:836, mills.rs:287, 359 and 430 (powered_ways :630-653 takes only PowerSource::Water), engines.rs:54, 283, 327, 381, destructor.rs:25, make.rs:422 and 449, and in frames/buildings.rs:1053-1062 and frames/water.rs:105, 315. Each session may draw the full rating.

BUILD, in population/drive.rs (made by B03).
1. A recipe tool with [power] is a drive place. It can be filled by any drive the household can use: water, a fuel engine, a shaft, or two new sources, `sky` (with a share of the day's capacity) and `current` (from a line or dynamo). Recipes keep naming the wheel; no recipe file is rewritten. Verb `drive` LIVE for later goods.
2. One function that every reader above draws through.
3. A daily tally for each holder: kWh given by source and fuel burned, saved, reset at midnight. A drive gives at most rated_kw x hours a day in total across milling for others, hired sessions, own making, lifts and evening light.
4. Fuel is burned by energy: kWh / efficiency, taken from stores.
5. Public mills take any drive.
6. cap_power_wants (:12018-12100) lets a household want an engine or motor for a powered way it knows, if the hours saved over its life exceed its cost.

CONTENT RULES in civ-content/src/good.rs: sources sky and current; allow rated_kw above 1,000; keep efficiency at most 1.

If nothing suitable turns, the receipt says no drive (reason 171). Rows for power given and fuel burned through frames/facts.rs.

Do not edit population.rs beyond the calls B03 left: B05 owns it in this wave. Land after B04, which owns frames/buildings.rs in wave A.

COMMON RULES. Both day modes. Older saves load with an empty tally. Take the save number at landing.

**Proof.** A mill toll, a hired session and evening light in one day never pass the rating. For every drive, work out is at most its fuel's heat. Midday save and load continue exactly. A scene in which an engine turns the wheel's hammer. The whole existing mill, lift, wire and engine suite passes. Paired dashboard.

## B08. Make what is short, weighed over its life

- **Branch:** `claude/make-what-is-short`. **Size:** L. **Waits for:** B05.
- **Saves and wire:** none expected; if posted demand must persist, one additive table
- **What changes in lived worlds:** Households keep working toward a big machine over seasons, and others gather, dig and make parts to sell to them.
- **Files:** `decisions/ADR-0048-a-want-weighed-over-years.md`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/population/shortfall.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-agents/src/population/picking.rs`, `kernel/crates/civ-agents/src/decide.rs`, `kernel/crates/civ-sim/examples/m11_world.rs`

GOAL. Remove the recorded reason that three taught settlements built no dynamo or engine in eight years (PROJECT_PLAN.md:18637, :18778; demos/m11). A trip for ore pulls w_tools x the share of ONE load, the same for a hoe as for a dynamo's 2,080 kg (civ-agents/src/decide.rs:1479-1486, 1563-1570), and loses to leisure (w_tools 4, w_play 3, w_social 5). ADR-0048 `a want weighed over years` (check the number).

ALSO (2026-12-24, `wave-d-prep.md`): a held engine that burns fuel wants its fuel, as a whole lamp does (population/shortfall.rs, the lamp block), and never the fuel the hearth keeps. Proof: a household with the engine and no fuel goes and gets some, and one with no way to get it does not want the engine.

COMMIT 1, digests equal: one list per household of good, amount short, worth, and for what, replacing the parallel arrays tool_material, _blocked and _raw in population/shortfall.rs, with the same amounts.

COMMIT 2, worth over life. The pull toward a durable's materials is the greater of today's pull and: the share of the remaining shortfall this trip or session closes x the good's discounted worth over its life, divided by the hours of the trip, in the same units as other choices. Discount: b x sum of e^(-r y) x yearly hours saved, r = 0.05 a year, b = 0.9 (04-07 section 1.6; the plan's own sketch is at PROJECT_PLAN.md:18637). Everyday tools keep today's pull. Scope: goods and machines; wells and buildings later. A boat may be weighed the same way for an ore body across water. Reason 35.

COMMIT 3, demand for what is short. Market demand today counts only tools (population/market.rs:1156-1175) and people sell only tools, holding one spare (:3615-3683). Sum posted demand for any good or material with the best price a buyer can pay, and let people gather, dig or make for it and sell it, effect goods included. A part more than three recipes deep (MATERIAL_DEPTH) is ordered instead of refused. Guards: a buyer's posted demand is limited by what it can pay; demand fades if unmet and unwanted; no order may chase itself round a loop; food held back as today. Reason 37.

COMMIT 4, GO OR NO-GO. Re-run civ-sim/examples/m11_world.rs (homelab demo suite; the integrator dispatches it). At least one taught settlement must build a dynamo or an engine. Read copper as well as iron: finding copper was the other recorded cause. If none builds, record exactly what was short, allow one logged NUDGE pass, and do not land B25.

OWNS population.rs, market.rs, shortfall.rs, picking.rs, digging and decide.rs in wave C.

COMMON RULES. Both day modes. No plot. Never weaken a test. A world that still does not advance is recorded, not tuned until it does.

**Proof.** Exact digests for commit 1. Unit tests: a hoe's pull unchanged, a dynamo's larger and falling with a shorter life; demand never exceeds means; no loop of orders. A scene in which one household sells ore to another that is building a machine. Paired dashboard. The m11_world rerun, recorded whatever it shows.

## B19. Crafts pass between families

**Built 2026-12-30** on `claude/learn-from-others` (written 2026-12-25 on top of B06 and B30, first compiled and run on
2026-12-30); no new save, wire or content API number (`PROJECT_PLAN.md` §7 M11 and §9, "Crafts pass between
families"). The paired dashboard and the full reading below are still to run. The rules are in
`population/learning.rs`; ADR-0035 §5 and ADR-0008 §3 are amended. Where it departs from this spec, and why:

- *What a household asks to learn,* in turn: what it bought and could not make, what it holds or goes without and cannot
  make, what it would make in far fewer hours, then the crafts that might ease its hardest felt trouble by B06's own
  score, and last one craft it has only heard of, when one of its people is curious (`curious_share`, one draw a
  review). Crafts wanted alike go by a draw for each, never by content's order. Only curiosity asks that the craft be heard of; the others bring a want to those a household may ask, and come to
  nothing where none of them knows the craft. *Pay* prompts nothing by itself but the letters a paid office asks for,
  which come after the crafts: beside one where a second learner can be sent, else only where no craft was to be had.
- *Agreement* is worked out when it is asked for and never saved, so there is no table for it: kin always and for
  nothing, friends and regular trade partners for a fee lessened by regard, and not those who live by selling the craft's
  goods (reason 172). A fee is owed only for a day a lesson was had.
- *Trying together* needs no meeting and no agreement kept. Whoever tries may have for company the grown and well people
  of homes of the settlement they themselves have a tie with and think well of, the best regarded first, three homes at
  most (`MOST_COMPANY`, NUDGE), who would teach what they show by the same rule as for lessons. It is one session with
  one draw. The find is the finder's, who then knows it as any finder does; the chronicle names who showed the rest.
  What the other home knows already is not found with it: that is asked after as lessons. Nobody is paid, and the
  other's hour is not counted against their day.
- *How far a craft can be written* is in 42 of the content's technique files, authored priors. The number is the hours of
  reading for an hour beside a teacher, so high means hard, not easy as this spec had it. In a default world nobody
  reads or writes at first, so it does nothing there until someone does.
- *Who taught whom* is told on person and household pages in rows, from what the living remember of how they came to
  know: a pupil who has died is no longer told of. No new wire field.

Reckon with, when it is read: tries that were shut to a household alone are open now, so scenes that count tries or finds
may move; each decision to try looks at the ties of whoever decides; a household page works out the same for its members.

The scenes are in `kernel/crates/civ-sim/tests/learning.rs`, among them this spec's five. **How many households know a
craft one, three and five years on** is a reading of its own, `examples/crafts_spread.rs`: five crafts nobody knows are
given after a first year, each to one home in every settlement, nobody else can find them, and each seed is lived twice,
with learning from another household and with it taken out, and told by settlement. From `kernel/`:

`cargo run --release -p civ-sim --example crafts_spread -- 3 60 3 5 1`

Three seeds, three bands of 60, a first year and five after, lived by household: 36 world years. One seed of
two bands (`-- 1 60 2 5`, twelve world years) took an hour and a half on one core of a busy machine and is told in
`PROJECT_PLAN.md` §7: after five years the quern was in every home and the other four crafts in a fifth to a half of
them, against one home a settlement or two without learning from others. The full reading is some seven hours. No
suite of the homelab workflow runs it: it needs a scratch branch of its own, as the other readings had.

- **Branch:** `claude/learn-from-others`. **Size:** M. **Waits for:** B06.
- **Saves and wire:** none expected, or one additive table for agreements to teach
- **What changes in lived worlds:** Grown people and children learn crafts from kin, friends and trade partners, and some are refused.
- **Files:** `kernel/crates/civ-agents/src/population/knowledge.rs`, `kernel/crates/civ-agents/src/population/school.rs`, `kernel/crates/civ-agents/src/population/letters.rs`, `kernel/crates/civ-agents/src/population/trying.rs`, `content/core/technique/*.toml`, `kernel/crates/civ-sim/src/frames/facts.rs`

GOAL. A find leaves the family that made it. In M11 only one or two households in a settlement ever knew any of it.

TODAY (civ-agents/src/population/knowledge.rs). `gate` (:606-660) lets a person learn beside a knower of the same household, as a hired hand of a firm whose owners know, or beside a teacher. review_enrolment (:235-300) sends ONE oldest child to learn, and only the craft of a good bought twice or more from one seller. Schools and fees exist (school.rs). Learning from a page works at a technique's `codified` rate (letters.rs:324-355), but almost no technique sets it.

BUILD.
1. Grown people as well as children may learn, beside a knower of a tied household (kin, friend, regular trade partner) that agrees. Agreement depends on the tie, on a fee, and on rivalry: a household that lives by selling the good may refuse (reason 172).
2. Learning is prompted by a felt trouble (B06's score), a lasting shortage or pay, as well as by buying.
3. More than one enrolment in a review when the household has hands to spare in the season.
4. Set `codified` on techniques in content by how far they can be written down: recipes and measured work high, feel of the hand low. Authoring priors. No new rule.
5. News of a find travels as existing talk does and makes a household aware that the thing exists; awareness is not knowledge.
6. A try session may include members of a tied household who agree, pooling what they know, as B06 does inside one household.

Works in the detailed and the household-resolved day: Teach, Study, Read and Write are shared by both (population/resolution.rs). Show on pages who taught whom, through frames/facts.rs.

OWNS knowledge.rs, school.rs and letters.rs in wave C. Leave population.rs to B08.

COMMON RULES. Older saves load. No world is given a craft by rule; it may still be lost. Never weaken a test.

**Proof.** Scenes: a neighbour's child learns weaving; a grown friend learns; a rival refuses; two tied households together find what neither could alone; a craft written down outlives its last knower. A count of households knowing a craft one, three and five years after its find, before and after. Paired dashboard, which may be batched.

## B29. Grain to a neighbour's mill, and what a mill is worth

**Steps 1 and 2 built 2026-12-30 on `claude/grain-to-the-mill` (B29a; plan §7, "Grain to a neighbour's mill, however days are lived"). Steps 3 and 4 written 2026-12-30 on `claude/what-a-mill-is-worth` (B29b; plan §7, "What a mill is worth"), without a compiler and not yet run.** The trip's weighing charges the hours sat, and the mill's worth counts as customers those the same rule would send. Owed: the first build, and the reading by the rule of §9; then the arc at pace 1 and 10.

**The survey is read and says go (2026-12-25; PROJECT_PLAN.md §9, "A mill is worth building in about one settlement in four").** It changes BUILD step 3: weigh each site at low flow, not at mean flow; price the race by the engine's own digging through the real ground, trying short races as well as the strongest; read a lake's surface and not its bed; and count the neighbours, without whom a mill repays its owner in 7 % of settlements against saddle querns and in none against rotary ones. Expect no mill in most settlements: that is right, not a fault.

- **Branch:** `claude/what-a-mill-is-worth`. **Size:** M. **Waits for:** B17 for the trip; B17, B06 and the reading below for the worth.
- **Saves and wire:** none expected.
- **What changes in lived worlds:** In settlements lived by household days, families carry grain to a neighbour's mill as they do in detailed ones, and a mill is weighed for the flour its neighbours want too.
- **Files:** `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-agents/src/population/mills.rs`, `kernel/crates/civ-sim/tests/mills.rs`, `decisions/0032-resolution-per-settlement.md`

GOAL. The first machine a default world can reach is a water mill: it needs no metal. Today an ordinary household that knows how to build one turns it down, and where settlements are lived by household days nobody but its owner can use it.

READ FIRST: `mill-and-scale-prep.md`, whose sceptic's verdict stands over the plan there.

BEFORE BUILDING, a survey (read only, an example): over default sites and seeds, how many founded settlements have a site where a wheel grinds faster than a rotary quern, and than a saddle quern, AT LOW FLOW. A wheel that merely turns is not enough: at 0.17 kW a kilogram takes about 0.35 h of somebody's waiting, against 0.25 h at a rotary quern and 0.5 h at a saddle quern (arithmetic from the content).

BUILD.
1. The trip, pushable alone. `Behavior::Mill` leaves NOT_TAKEN and joins SHARED, not ONCE, so that a part of a trip is a shorter session. A repeat stops when the flour is full or the wheel's day is spent. It is lived through the detailed day's own facts, scoring and effect. Amend ADR-0032 section 2, which never excluded it by name.
2. A short reading in both modes: trips, kilograms, toll, hours sat against hours of grinding saved. If nobody goes in detailed days either, mend the scoring or the wheel's figures for both modes first.
3. The mill's worth: the wheel's real pace by B17's cost rule, for owner and neighbours alike; flour wanted from people and diet, never from `flows`, which restart at each load; only neighbours who would gain after the toll and the walk; each output reviewed apart, for B17's drives and B07's loom.
4. Say on the page why a site was refused.

**Proof.** Scenes: neighbours grind at a mill in household days, and grain, flour and toll balance; one member's morning and afternoon stop at the wheel's day; a household with a strong site and few mouths builds for its neighbours and is paid, and alone does not; a weak wheel is not built. Then the arc command at pace 1 and 10 on several seeds: who found each step, who learned it from whom, which sites were weighed and why they were refused.

## B20. A second crop, flax and beasts

**Changed 2026-12-24** (`wave-d-prep.md`; its sceptic's verdict wins over the text below): built in five landings. **B20a**, exact, now that B17 is about to land: field views, days to harvest, expected yield, the seed rule at threshing and the land review read each field's own crop (today a flax field would be farmed as emmer, and the first pulse threshed would nearly all be kept as seed). **B20b**: a field may change crop, and a harvest record knows its crop (a save number). **B20c**: the pulse takes a fixed share of the grain a family plans, on ground it already crops, never on ground it would rest. **B20d**: beasts as counts in a household's stores, with their own rules for moving, worth and whole kills, grazing with a winter, and a step on each household's review day; founding bands bring few and uneven beasts, and their provisions fall by the food value of what they bring. **B20e**, after B05: flax and wool, with a cost for by-products. Say how a family without beasts comes to have any.

- **Branch:** `claude/crops-and-beasts`. **Size:** L. **Waits for:** B05.
- **Saves and wire:** save: beasts by household, additive
- **What changes in lived worlds:** New worlds keep sheep, goats and cattle, and some fields grow pulses and flax.
- **Files:** `content/core/crop/*.toml`, `content/core/good/*.toml`, `content/core/people/early_farmers.toml`, `kernel/crates/civ-agents/src/population/beasts.rs`, `kernel/crates/civ-agents/src/population/sowing.rs`, `kernel/crates/civ-agents/src/population/found.rs`, `kernel/crates/civ-agents/src/params.rs`, `kernel/crates/civ-content/src/good.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`

GOAL. Widen the farm: fibre, pulses, milk, wool, dung and pull. Today there is one crop, emmer, and no animals kept.

CROPS (core). params.farm.crop is used as the grain in about twenty places: leave it as the grain and add `other_crops`. Fields already store their own crop index. Add a pulse (food; takes little or no nitrogen from the soil, 07-04 :70, :121) and flax (fibre and seed). In population/sowing.rs a household first sows its grain need as today, then may sow others by expected worth, within its hands and land. Flax joins B05's spinning as a second way to make yarn.

BEASTS. A `[beast]` block on a good, read by new population/beasts.rs: feed a day and what it eats, care hours, yearly milk, wool and dung, meat and hide when killed, breeding, and pull. Kept as counts by a household; one step at midnight in both day modes. No herds on the map, no pasture model (on the deepen list): feed is charged from stores and from grazing hours. Sheep or goats, and cattle. Priors: a small household 0-3 cattle and 0-10 sheep or goats (08-02 :288); wool about 1.75 kg of greasy fleece a ewe a year, greasy wool not being clean fibre (08-02 :245). Dung goes to fields through the existing soil terms. Hungry beasts give less, then die; a hungry household kills some.

Cattle pull a plough or cart later through B09 and existing carts; here record pull only if something reads it.

FOUNDING. Default bands bring a few animals and some seed. This is a declared change to new default worlds, an authoring prior. Older worlds get none by themselves and lose nothing: cloth from reeds still works.

Raw goods (milk, wool, hide, pulse, flax, seed) are core. Beasts, fields and stores show on pages through frames/facts.rs. Update the founding summary in the Create dialog if it lists what bands bring.

OWNS population/sowing.rs, beasts.rs and founding in wave C.

NUDGE to log: beasts brought, one pass.

COMMON RULES. Mass of feed in, products and dung out must balance. Take the save number at landing. Never weaken a test.

**Proof.** Unit tests of feed, products, breeding and death, and of mass balance. A scene in which a household sows flax and wears linen; one in which beasts are killed in a hungry spring. An old save loads with no beasts and runs. Paired dashboard from the default start: hunger, land sown and hours of work.

## B07. Cloth, glass, paper and machine tools

- **Branch:** `claude/later-cloth-to-tools`. **Size:** L. **Waits for:** B05, B06, B17.
- **Saves and wire:** none; content API raised if a field is added
- **What changes in lived worlds:** Worlds that find them can have spinning wheels, looms, glass, spectacles, paper, books, clocks and lathes.
- **Files:** `content/later/invention/*.toml`, `content/later/start/cloth_and_paper.toml`, `content/core/good/sand.toml`, `content/core/good/salt.toml`, `content/core/activity/dig_sand.toml`, `content/core/activity/dig_salt.toml`, `content/core/land/temperate_valley.toml`, `kernel/crates/civ-content/tests/later.rs`, `kernel/crates/civ-agents/tests/later_arc.rs`, `web/e2e/founding.spec.ts`

GOAL. The workshop age between the farm village and the engine, as content only, one invention file each in content/later/invention. The engines, current and vehicles are B25.

CONTENT, one or two recipes each.
- Spinning wheel; multi-spindle jenny; powered loom; sewing machine (07-07 :421-423; 07-12). Powered ones take any drive (B17).
- Glass from sand and ash; lens and spectacles; microscope (`know`). Sand and salt are new core raw goods with core digging activities and keyed deposits appended LAST to the land file: B18 places them in older worlds.
- Paper from fibre; press; book (`know`, and a high `codified` rate for what it holds); clock (07-09 :327-346).
- Lathe, machine tools, wire drawing (07-07 :412; machine tools an authoring prior). They make existing metal goods in fewer hours.
- Brewing and distilling to spirits, used by B13.
The telling side of the press waits for B12, which makes `tell` live and adds the line to these files.

RULES. Every technique: domain among B02's skills, `requires` routes, `tried_in` or `[answers]`, e50_h in the same authored unit as core and at most 600,000. Every new way must beat the way before it in own hours at realistic use, or it will not be chosen (B03). At most two people to a machine. Sources cited, or `authoring prior` written.

COST TABLE (test). Built by K01 ([what-machines-cost.md](what-machines-cost.md)): add a line to `use_of` and one to `HELD` for each new tool. What was asked: for every good, the whole chain's hours, iron, copper and fuel. Fail any machine that would take one household more than a stated number of years of spare hours (built instead as exact named lists and held figures).

START. One knowledge-only start, `Cloth and paper`, with the right skills (see resolve_starts, civ-content/src/lib.rs:1700-1797), for proof runs and for the watcher. It gives knowledge, skills and tools only, as owner policy of Dec 10 allows. web/e2e/founding.spec.ts:39 asserts the exact list of starts: change it to check that each expected start is present.

Files may be written while B08 is being built; the paired runs wait for B08.

COMMON RULES. Later never named by core. No event, date or era word. Each invention does something on the day it lands.

**Proof.** All E3008 routes hold. The cost table passes. Each good is made and used once in a scene. A pair from the default start for harm. A second pair from the new start for three years or more, which reports how many of each good was made; none made is recorded as proving nothing.

## B21. Works halls, storeyed rooms and power houses

- **Branch:** `claude/later-buildings`. **Size:** M. **Waits for:** B03.
- **Saves and wire:** none expected: programs are saved by content id
- **What changes in lived worlds:** Settlements with many hired hands, lodgers or large machines build halls, storeyed rooms and power houses.
- **Files:** `content/core/building/works_hall.toml`, `content/core/building/rooms.toml`, `content/core/building/power_house.toml`, `content/core/building/shop.toml`, `content/core/people/early_farmers.toml`, `kernel/crates/civ-agents/src/population/later_buildings.rs`, `kernel/crates/civ-sim/src/frames/buildings.rs`, `web/src/**`

GOAL. Towns that have machines and let rooms look and work differently, coarsely. There are seven buildings today; frames, storeys, lifts and letting of rooms already exist.

CONTENT (core building kind, and the `[build] programs` list in content/core/people/early_farmers.toml): works hall (many bays, wide, one storey, many work places), storeyed block of rooms to let, machine shed or power house for a large installed drive, and shop. Follow the fields of hall.toml, longhouse.toml and workshop.toml. Use only existing uses (Work, Dwelling, Store, Hall) if they suffice; programs_for a Work building is in civ-agents/src/population.rs about :4915.

CHOICE, by existing needs, never by date: a works hall when a workshop has more hands or set machines than places; a storeyed block when rooms to let are asked for and the builder's material and frame knowledge allow; a power house when a drive is too large for a workshop; a shop when sales from home are many. A household that cannot pay or lacks the hands does not build. The planner, the structural checks and siting rules apply as they do now; do not loosen any.

PAGES AND MAP. Footprint and mark by what stands inside. Use B04's description table and facts.

What walls and roofs are charged in is B27's. Leave population.rs otherwise to B08; put the choice in a small module and one call.

COMMON RULES. Default worlds that need none of these must not change: show it by exact comparison by content id. Older saves load.

**Proof.** Each building passes the structural and siting checks in a scene, stands, is used and can be cleared. Need rules unit-tested both ways. A default world that needs none is the same by content id. Web test of the new marks.

## B25. Steam, current and motors: the first working path to the motor age

**Changed 2026-12-24** (`wave-d-prep.md`; its sceptic's verdict wins over the text below): B25 is steam, a dynamo turned by steam, and the motor. Motor spirit, the four-stroke engine, the lorry and the car move to B23, which can choose and fuel them; battery, lamp, transformer, coal-tar fuel, telephone and radio go to the deepen-later list or to the slice that gives them something to do (B05's `serve`, B12's `tell`). A cost table comes first (K01, **built 2026-12-24**: [what-machines-cost.md](what-machines-cost.md)): every hour gathered and burned counted, and beside it the hours saved a year for one family and for ten customers. Metal for each kilowatt stays in line with the core's engines. B08 gives a held engine a want for its own fuel, and no engine may burn what the hearth keeps.

- **Branch:** `claude/steam-current-motors`. **Size:** L. **Waits for:** B08, B17, B18, B19, B30 (not B07: only the parts dropped above needed its glass and wire).
- **Saves and wire:** none
- **What changes in lived worlds:** Worlds that get there can have steam power away from rivers, motors, electric light, telephones, radio and cars.
- **Files:** `content/later/invention/*.toml`, `content/later/vehicle/*.toml`, `content/later/start/current_and_motors.toml`, `kernel/crates/civ-content/tests/later.rs`, `kernel/crates/civ-agents/tests/later_arc.rs`, `kernel/crates/civ-agents/tests/physics.rs`, `web/e2e/founding.spec.ts`

GOAL. The first path a world can walk from the core's engines to motors, light, radio and the car. Do not land before B08's go or no-go has passed.

CONTENT, invention files, one or two recipes each, in this order of prerequisites.
- Separate condenser, rotary steam engine, turbine (07-12; 07-13 E09).
- Battery from copper, iron and brine, so it needs no bulk acid (07-13 E01).
- Electric motor (source `current`), electric light; induction as knowledge only if something reads it; a transformer only if it changes a number, otherwise leave it out (07-13 E04, E08).
- Refined fuel from coal tar, which is a core byproduct with no use today; oil is added by B13 (07-13 C01-C05). Four-stroke engine.
- Lorry and car as vehicle entries (07-13 C06-C08). civ-agents/src/population/boating.rs:1085-1120 takes the first cart by id and none if a cart is held, so neither will be chosen until B23. Until then give the car a `serve` want (getting about) and write plainly that no lorry is driven yet.
- Telephone and radio (07-13 T03-T09), `serve` for news and company; B12 adds `tell`.
The dynamo, gas engine, road engine and telegraph are core and made findable by claude/inventable-electric: add routes from them, do not redefine them.

PHYSICS (test). No drive gives more work than its fuel's heat; efficiencies within published ranges; fuel and tar mass balance.

COST TABLE. It is built (K01, `tests/later.rs`): add each machine's line to `use_of` and to `HELD` (its own hours, weight, life and power; more than half as much again off fails), and widen its metal range only with a source. For scale: a dynamo by the bloomery is about 9,500 hours of labour with its charcoal.

START. A second knowledge-only start, `Current and motors`: knowledge, skills and tools only. Update the presence check in web/e2e/founding.spec.ts.

PAGES. Power by source, light and machines in use through frames/facts.rs.

COMMON RULES. e50_h at most 600,000. No era word, no date, no guarantee: a world with this start may still build nothing, and then the record says why.

**Proof.** Reach check, cost table and physics table pass. Each good made and used once in a scene; a motor turns a loom on a line within the day's power. A default pair for harm and a second pair from the new start, three years or more, with counts of machines made. Arc runs at pace 1 and 10 after the wave.

## B09. Food for those who do not farm

**Changed 2026-12-24** (`wave-e-prep.md`; its sceptic's verdict wins over the text below): three pushes, and no plough in them. It waits for B17, B08, B20a and L10. **Before any of it, readings only:** how many default worlds have a landless family at all, grain on offer by month and how many paid families it would feed, and the failed-harvest scene on today's code. **B09a, record only:** three saved numbers a household: food had for work or goods this year, net of what it resold or put into a workshop; the same for last year; and food sold from its own threshing, blended over years. They are copied at a move and shared at a marriage or an exile. Say what rent is. They fill the arc's `fed by pay or purchase`. **B09b:** last year's food by pay counts where the question is whether a family is in trouble (pressed, the outlook door, credit), and **never** in how long food should last: a pay family must go on buying in autumn with a month in hand (a test). **B09c:** farm to sell: a sale aim, own need first, a stepped fall in what a family grows for itself that binds sowing only, and unmet food (days not covered before the next pay or harvest, not a store below its target) divided among those who could sow for it. Slices of their own: siting a field beside another; the plough, teams and machines (after B20d and B05); moving for pay, once a visit leaves a saved record of pay at a place. By hoe this gives a minority living by pay in a village: promise no town. Beasts lent within a place stay in the first version (B20).

- **Branch:** `claude/food-for-others`. **Size:** L. **Waits for:** B08, B20.
- **Saves and wire:** save: food demand over three years, additive
- **What changes in lived worlds:** Some families farm to sell, others live by craft and pay, and people move for work when there is food to buy.
- **Files:** `kernel/crates/civ-agents/src/farm.rs`, `kernel/crates/civ-agents/src/population/sowing.rs`, `kernel/crates/civ-agents/src/population/moving.rs`, `kernel/crates/civ-agents/src/population/reapers.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/effects.rs`, `kernel/crates/civ-land/src/fields.rs`, `kernel/crates/civ-land/src/lib.rs`, `content/later/invention/*.toml`, `kernel/crates/civ-sim/src/persist/agents.rs`

GOAL. A town can live partly by pay. Today a household sows for itself (civ-agents/src/farm.rs need_area_ha :108-118, plan_area_ha :208-221), and moving has no term for pay (population/moving.rs:201-254).

BUILD.
1. Demand. Record food asked for and not found, with what the buyer could have paid. A household sows for its own need, plus what it sold, plus a small share of what went unmet, averaged over about three years. It keeps a carry-over store of grain meant for sale.
2. Safety. A household may cut its own sowing by no more than a set share in a year. Pay counts as food only up to grain now on offer in reach and recent real sales, never a promise.
3. Moving. Add a term for expected pay in move_worth, less the food risk. Reason 38; reason 173 when it cannot pay.
4. Verbs LIVE: `work` through B05's work_factor; `season` and `soil` through B05's growth terms. Harvest is the least of what the season and the soil allow (civ-land/src/fields.rs:505-544, called about :722; soil allowance civ-land/src/lib.rs about :1498; population/land.rs:110). A season effect moves the first; a soil effect adds kilograms to the nitrogen pool with mass balance, never a bare multiplier.
5. Ceiling: no crop turns more than 4.6 % (C3) or 6 % (C4) of the season's light into plant matter.
6. Field size follows the tool: 50 m by hoe, about 100 m behind a plough and beasts, so less ground falls between fields (B02's `field`).
7. The content rule that limits an activity's rate to 4 rises to 60 for effects only.

CONTENT. Iron plough (pulled by B20's cattle), seed drill, reaper, thresher.

SCENE that must be kept as a test: a town with families that live by pay has one failed harvest; follow it for two years and report who went hungry.

The 50 m lattice is recorded for one hearth: 73 ha packed of 180.6 in reach (PROJECT_PLAN.md:18719). Report the same figure after.

OWNS population.rs, market.rs, sowing.rs, moving.rs and civ-land/src/fields.rs in wave D. Sales to other settlements are B12.

NUDGE to log: years averaged, share of unmet demand a new seller takes, limit on cutting.

COMMON RULES. Both day modes. Older saves load. Never weaken a food or hunger test.

**Proof.** Unit tests of demand, the cut limit and the light ceiling. Nitrogen in equals out plus change. The failed-harvest scene. A ploughed field sown in fewer hours. Paired dashboards from the default start and from a late start; hunger rows decide.

## B12. Goods and word between places in skipped time

**Changed 2026-12-24** (`wave-d-prep.md`; its sceptic's verdict wins over the text below): no new model and no trips-per-pair number. The member's own weighed trips are lived as journeys: at most one a day, drawn by its own key, its minutes, energy and company charged when drawn, settled at the far end as queued work in id order that can stop and be saved. It comes **after L06**. First a paired reading of how often visits and fetches happen in a world of many settlements, both ways; then one batch with word first and goods on foot second, with a bound on the reports a household holds and tells. Grain to a mill is B29's. The walking grid is not part of it (a count goes into the live bench; mend changed cells in L05a if quiet days are common). Vehicles and `tell` come later.

- **Branch:** `claude/skipped-links`. **Size:** L. **Waits for:** B08.
- **Saves and wire:** save: trips under way, additive if a trip can span a save
- **What changes in lived worlds:** In skipped years people still trade, move and hear news between settlements.
- **Files:** `kernel/crates/civ-agents/src/population/trade_step.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-agents/src/effects.rs`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-world/src/nav.rs`, `content/later/invention/*.toml`, `decisions/ADR-0032-*.md`

GOAL. Long runs keep trade and news. In household-resolved days Visit, Fetch, Carry, Band, Mill and Move are not taken (civ-agents/src/population/resolution.rs:142-153), and centuries are lived mostly in such days. Amend ADR-0032.

BUILD.
1. New population/trade_step.rs, run at midnight between household-resolved settlements. Named carriers make trips: chosen by gain, limited by the load of what they own, the route and the season, their hours charged. Settle through the existing settle_trade. Carries goods, food for sale, and grain to a mill and back.
2. People whose move is decided go.
3. Word travels by the same functions a visit uses: prices, finds, awareness.
4. Verb `tell` LIVE: a press, telephone or radio carries word without a trip, to those who have one at both ends or can read. Add the effect to those invention files.
5. A detailed settlement and a resolved one may trade; no one is in two places.

WALKING GRID. civ-land/src/lib.rs:829-844 raises flood_revision every day, so refresh_nav (civ-sim/src/lib.rs:2302-2311) lays the grid again daily. Do NOT change flood_revision: it is saved and the water page reads it. Discharges change nearly daily, so raising it on change would save little. Instead work out a derived key of only what walking depends on (which reaches are above the ford limit, and each cell's depth class: none, up to 0.5 m, over 0.5 m; civ-world/src/nav.rs:716-790) and skip laying the grid when it is equal. nav.rs:800 already keeps route caches when costs are equal, so only the rebuild is saved. Measure before and after; drop it if the gain is small.

OWNS resolution.rs and trade_step.rs in wave D; B09 owns market.rs: call into it only.

NUDGE to log: trips per pair of settlements, set by comparison with detailed runs, one pass.

COMMON RULES. Goods conserved. Order of settlements fixed, own RNG keys. Never weaken Gate C.

**Proof.** Detailed runs keep exact digests with no `tell` goods. Goods and money conserved over a skip. A scene of two resolved settlements in which one's surplus grain feeds the other. The resolution comparison (Gate C) is no worse on any row. Wall time per skipped year rises by at most 10 %.

## B11. Works that hire, and gain

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): not built as written, as nearly every step would change nothing: only tools are ever a works' line, nobody sets a machine in a works, and the weekly draw would take it home again. In this order.
- **B11a (built 2026-12-25, `claude/one-shift-one-machine`; `PROJECT_PLAN.md` §7), right after B17, faults in code that exists:** a machine's hours are counted once a shift, by one rule in both day modes (today N hands round one furnace of four run it N-3 times over); its wear too; and the crew enters the wage, the backlog and the works' own cost, which leave it out. Lived worlds should not move, as none sets a crew machine.
- **B11b:** crew machines set in the works stay there. No pay without the inputs and a whole crew.
- **B11c, after B05 and B08:** any good may be a line, with the demand for bar carried back to pig iron, and owners able to work at it. Hours are posted in whole shifts for a whole crew: the least of the backlog, the inputs, the pay a full crew needs and the machines held. The page names which one it was. The flat 21 hours stays for hand-tool workshops.
- **B11d:** a further machine out of the gain, by B17's sum of what is needed a year. Without this, do not call it works that gain. Then the price and wage steps, on the mended cost.
- Dropped for now: closing after a year at a loss, which could hardly ever fire. A household remembers its last closing, so that it does not open the same works again next day.
- **Now, reading only (built 2026-12-25 with B11a; the hours offered in all the years between two rows are not kept, and print as `-`; those worked are the books'):** open workshops by line, most hands at once (in a day, where life is lived by household), hours open and taken, in the arc report; and a table of how many families' wants keep one and ten hands busy.

- **Branch:** `claude/works-that-gain`. **Size:** L. **Waits for:** B08, B09.
- **Saves and wire:** save: posts, price and wage state, additive
- **What changes in lived worlds:** Workshops with a better way can hire many hands, gain, grow, fail and close.
- **Files:** `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-agents/src/population/credit.rs`, `kernel/crates/civ-agents/src/population.rs`, `content/core/people/early_farmers.toml`, `kernel/crates/civ-sim/src/frames/facts.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`

GOAL. A household with a better way can grow a works, if people want what it makes. No factory by quota or date.

TODAY (civ-agents/src/population/firm.rs). One owning household (:265-272). Hiring (:905-1003) takes unmet demand plus a share of sales less stock; hours are the least of the work wanted, max_hire_hours (21, content/core/people/early_farmers.toml:420) and what pay the store covers; the wage follows from price less inputs.

BUILD.
1. A firm may make any good with demand, not only tools.
2. Machines are set in the works (put_in_station :173, add_line :314) and stay there.
3. Hours offered follow the backlog, limited by payroll the store covers, hands per machine, daylight or light, and people willing. Replace the flat cap of 21 with these limits; keep the profile value as the cap for a firm with no set machine.
4. Wages rise a little when posts stay empty and fall slowly when many apply.
5. A works with a cheaper way prices a little under the going price until rivals know the way too. Gain is what remains.
6. Gain is spent by the household's own worth rule (B05, B08): another machine if its life worth exceeds its cost, a hall (B21), or living better. Borrowing through existing credit.rs.
7. A works that loses for a year lets hands go and may close; machines are sold.

Every hire is a named person; hours, pay and why on the receipts and pages.

OWNS firm.rs, population.rs, market.rs and credit.rs in wave E. Shares are B24, on purpose: first see whether works grow at all.

NUDGE to log: under-price share, wage steps, years a machine must pay back in.

COMMON RULES. Both day modes. Pay only from what the store holds. Older saves load. Never weaken a test.

**Proof.** Unit tests of hours, wages and price against backlog. Pay is conserved. A scene in which a weaving works grows with orders and shrinks when they stop. Paired dashboards from the default and a late start; report hired hours, the largest works, hunger and inequality.

## B13. Health, births and chemistry

**Changed 2026-12-24** (`wave-e-prep.md`; its sceptic's verdict wins over the text below): smaller, and no longer waiting for B25. Dropped: dressings, surgery, sulfa and antibiotics (nobody has a wound or an illness they would act on: a wound kills at once or costs days, and no illness starts by itself), the water filter jar, acids, dyes, rubber, plastics, and the tractor (B23). **B13a, births, after B06:** a neutral factor on conception, then a craft of sparing births that founders do not know, found at everyday work that names `hunger` among what it answers, with a domain skill, learned at home; a couple who know it weigh the children living, her age and food, worked out each time and never saved. It is proved found, by count, in a long run. **B13b, soap, after B05, B06 and B20d** (it needs fat): the baseline's risks named in content, with an `other` share that nothing lowers; `health` made live in both of mortality's draws, scaled by the share of people one bar serves; soap lowers the gut and fever share. Neither waits for the other. Fertiliser waits until long runs show yields falling. Everyday disease and lasting wounds are on the deepen-later list, and medicines after them.

**B13a, births. Written, not yet run** (2026-12-25, `claude/sparing-births`, on the batch with B06 and B30; nothing was compiled). In four commits:

1. *Exact.* A woman's chance to conceive takes a last factor, what the couple's own doing leaves of it; at 1 it is the old chance to the bit. Both kinds of day come to conceptions at the same midnight, so there is one place.
2. *Exact.* Content API 252: a technique's `spares_births` and the people profile's `[fertility.plans]`. How far a couple who know the craft (either will do) are minded to wait is `(1 - 0.5^(children living / 2))` of 0.2, and 0.5 by how far their food falls short of the next harvest, and 0.3 by her age from 25 to 40. It is worked out when asked, only for a woman who would conceive that day and on the same draw, and kept nowhere. No number of children is wanted or allowed, and nobody counts the people there are. No save, no wire, no new field of the population.
3. *Changes lives.* `later:technique/sparing_births`, "Spacing births": domain medicine, learnt at home, no founder's. It is tried at in gathering plants and in tending the sick, and answers `hunger`. By reading B30's rules it is open to anyone from the first day: it needs no other craft, no good and nothing in the ground; curiosity comes to it wherever a household gathered plants this season or last, and hunger, once felt, has drying and this for its answers. A person's page says for both of a couple why they hold off, when they do.
4. The reading below.

**What to know when reading it.** With one craft more to come upon, what people try at is drawn otherwise in every world with the later pack, before anyone knows it; births change only for those who do. A household that lives by pay holds few days of food and is counted as short, as it is when it weighs leaving. Children who have left the valley are not counted among the living. The craft gates no work, so nobody learns it by working beside someone: it goes from parents to children, and to others by what `claude/learn-from-others` brings. The household has no page of its own on the wire (its people's pages carry the sentence), and a receipt is of work chosen, so holding off leaves none: the receipt of a session that tried at it says for what trouble.

**NUDGE:** the weights, `spares_births` 0.8 and `e50_h` 10,000. No report gives any of them. They were set by hand so that a couple of 30 with three children and food for half the wait have births some 45 months apart against 41, inside research 05-01 §2.2's 24 to 48 and by the 44 of its §3.3.

**To run.** `births::` among the scenes, `demography::` in civ-agents, and two tests in civ-content's `content.rs`. Then the reading: a village where every grown person knows it from the first day beside the same village where nobody can come to it, ten years, by year: births, deaths, children living, hunger, people. On a homelab runner, from `kernel/` (the demo suite takes only its own two examples, so it wants a step of its own on a diagnostic branch):

```sh
for seed in 5 6 7; do cargo run --locked --release -p civ-sim --example births_ten_years -- 10 $seed 120 1; done
```

Still to be proved after that, as the change above asks: that it is come to, by count, in a long run where nobody is shown it.

- **Branch:** `claude/health-and-chemistry`. **Size:** L. **Waits for:** B09, B25.
- **Saves and wire:** none expected; couples' choice additive if it must persist
- **What changes in lived worlds:** Where people find and make them, medicines lower deaths, couples choose family size, and fertiliser feeds fields.
- **Files:** `kernel/crates/civ-agents/src/demography.rs`, `kernel/crates/civ-agents/src/life.rs`, `kernel/crates/civ-agents/src/effects.rs`, `kernel/crates/civ-agents/src/population/births.rs`, `content/core/land/temperate_valley.toml`, `content/core/good/*.toml`, `content/later/invention/*.toml`, `kernel/crates/civ-agents/tests/physics.rs`

GOAL. Fewer deaths and chosen family size through things people make, and chemistry that feeds fields. The core already has clean hands, salt-and-sugar drink, vaccination, variolation and birth attending: do NOT add them again.

HEALTH. Verb `health` LIVE through B05's health_factor. An effect lowers ONE named risk (civ-agents/src/demography.rs:79-109; life.rs:420-450), never death as a whole, never below a floor. Shares join by multiplying what is left. A test holds that core birth care and later medicine together never exceed the larger published effect for that risk.
Content (05-05 :109-208: abilities, not a ladder): spirits and dressings for wounds; sleep for surgery (from spirits and acid); sulfa from tar dyes; an antibiotic with the microscope as one route; treated water (05-04).

BIRTHS. Contraception as a `serve` good for couples who want no more children now, chosen by each couple. Births fall for reasons apart from deaths (05-01 :107, 260-266, 333-339): do not hard-link the two.

CHEMISTRY. Append keyed oil and rare-mineral deposits LAST in the core land file, with core goods and activities. Acid by a salt or ore route, alkali, ammonia from the core's gas liquor, fertiliser (`soil`, kilograms of nitrogen, mass balanced; 03-04 :276-280), dyes, fuel from oil, tractor, rubber, plastics. Most are authoring priors: say so in each file.

Every medicine is made, held, used up and paid for by people. No medicine reaches anyone by rule.

FILES. Content plus demography.rs, life.rs and effects.rs. Leave population.rs to B11.

NUDGE to log: weights in the couple's choice.

COMMON RULES. Older saves load; new ores reach them once through B18. e50_h at most 600,000. Physics and mass tests extended.

**Proof.** Statistical test that an effect moves its own risk and no other. The joint-ceiling test. Nitrogen balance with fertiliser. A scene in which a wounded person is treated and the dressing is used up. Paired dashboards from the default and a late start; deaths by cause and births reported with counts of medicine made.

## B22. Arms and protection by content

**Changed 2026-12-24** (`wave-h-prep.md`; its sceptic's verdict wins over the text below): in one piece with a reason to want it, after B05, B08 and B12, when a raided household can want protection and a band can set out in household days. **Now, useful by themselves:** `hurt_until` (**built 2026-12-25**, plan §7) reads an index that catches up from the lists it has already read (exact); and one small lived change, so that worn tools and metal axes count in a fight: today a spear used for one hunt counts as bare hands, as whole tools are counted. (**Built 2026-12-25**, plan §9, "What people could still work with, they can fight with": a tool counts for as many as could work with it, and what serves as an axe at work serves as one in a fight.)

- **Branch:** `claude/weapons-from-content`. **Size:** S. **Waits for:** B25.
- **Saves and wire:** save: the content id of what is held, additive
- **What changes in lived worlds:** Fights are decided by what each person holds and wears, up to firearms and armoured cars where they exist.
- **Files:** `kernel/crates/civ-agents/src/population/war.rs`, `kernel/crates/civ-agents/src/war.rs`, `kernel/crates/civ-content/src/good.rs`, `content/core/good/spear.toml`, `content/core/good/axe.toml`, `content/later/invention/*.toml`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`

GOAL. Fighting uses what people actually hold, so a motor-age town does not fight with stone spears.

TODAY. civ-agents/src/population/war.rs:1313-1331 names the core spear and axe in code; war.rs:187-215 holds saved codes Hands, Axe and Spear with chances of 0.03, 0.06 and 0.08.

BUILD. A `[weapon]` block on a good: chance a blow or shot lands, reach, protection, hands needed, what it uses up (arrows, powder and shot, fuel). Give the core spear and axe blocks with exactly today's numbers. Read the block instead of the names. Keep the saved codes; save the good's content id beside them, additively, so older saves load. Protection lowers the chance of a wound to its holder. A weapon without its ammunition counts as its fallback.

CONTENT (07-10; arms are not a ladder, :7). Core or later as fits: bow, blade, shield and body armour; later: powder from charcoal and saltpetre out of middens (authoring prior), firearm, armoured car. Handling takes practice (07-10 :162-164): use existing skill gain.

WHO MAKES THEM. Only a felt reason: a feud, a raid suffered, a law that asks for arms, or orders. No scripted war, no new cause of war, and no change to when polities fight.

No page or text shows more than the existing fight records do; add what was held.

COMMON RULES. With only spear and axe present, results must be exactly as before. Older saves load. No plot.

**Proof.** The existing war suite passes unchanged, and a war scene with only spear and axe matches exactly. Unit tests of reach, protection and running out. An old save made in the middle of a war loads and ends. Every new weapon's chain is reachable.

## B23. Vehicles chosen by worth; ships and flight

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): split, and most of it later. **No default world can make a handcart today:** founders do not know the wheel and axle, no start file gives it, and it takes 50,000 hours to find. Generated hearths lie 3 to 6 km apart, where motors gain nobody anything.
- **Now:** the wagon, locomotive and road engine are given weights that agree with what they are made of (**built 2026-12-25**, [what-machines-cost.md](what-machines-cost.md); plan §9, "A vehicle takes what it weighs"). And three readings: sheaves by length of walk, the share of fields a loaded handcart can reach, and the year the wheel is found on a B06 build.
- **B23a, after B06, and only if the mean walk to a field is about 5 minutes or more:** a held cart carries the harvest home, by one travel field for carts a settlement, read alike by choice, work, offers and wages. In the same slice the wish for a cart is formed at the weekly review, apart from errands, with its timber wanted; without that there are no carts to use.
- **B23b, later:** the choice between kinds, the lorry, the car and the powered boat wait for a road at least 2 m wide (B24), a want for fuel (B08), B25, B11 and a works or merchant with hundreds of tonnes a year to move.
- **Flight** goes on the deepen-later list until maps pass about 100 km or something light and urgent has to travel. A **rocket** exists only inside B15's relay file.

**Changed 2026-12-24** (`wave-d-prep.md`; its sceptic's verdict wins over the text below): takes motor spirit, the four-stroke engine, the lorry and the car over from B25, so that they land with somebody to choose them. A held vehicle wants its own fuel.

- **Branch:** `claude/vehicles-by-worth`. **Size:** M. **Waits for:** B12, B25.
- **Saves and wire:** save: additive only if a new mode needs state; wire additive for the new mode
- **What changes in lived worlds:** Households replace carts with better vehicles, ride to far fields, and may fly goods and word.
- **Files:** `kernel/crates/civ-agents/src/population/boating.rs`, `kernel/crates/civ-agents/src/population/trade_step.rs`, `kernel/crates/civ-agents/src/population/land.rs`, `kernel/crates/civ-content/src/vehicle.rs`, `content/later/vehicle/*.toml`, `content/later/invention/*.toml`, `kernel/crates/civ-sim/src/frames/**`, `web/src/**`

GOAL. Lorries, powered boats and aircraft get wanted, made and used. Today civ-agents/src/population/boating.rs:1085-1120 returns nothing if a household holds any cart, and otherwise the first cart by id whose whole material is already in store, so a road engine, lorry or car is never chosen.

BUILD.
1. Choose by the hours a vehicle would save this household over its life (its loads, trips and routes last year), less fuel and upkeep, using B08's worth. Keep the present choice where only one kind can be made, so early worlds do not move.
2. A household with a worse cart may want a better one, posts its materials as a want (B08) and sells or keeps the old.
3. People ride: travel time to fields, market and work falls for those aboard, and fields may be farther by time, not distance. The 30-minute walk limit becomes 30 minutes by the means held.
4. Modes today are Boat, Cart and Rail. Add a powered boat, and an air mode that needs only a cleared strip at each end. An aircraft is a faster trip for word, light goods and people in the trip code and B12's step: no flight physics. Limits: load, fuel by distance.
5. A rocket technique as a route to B15's orbital relay; it serves nothing by itself, so it is written as part of the relay's file if it would otherwise do nothing.

Show who rides what, and the load, on pages and map.

Reason 39. Fuel is burned by distance and conserved. OWNS boating.rs, routes and the vehicle kind in wave E; leave population.rs to B11 and use one call.

COMMON RULES. Both day modes. Older saves load. No person in two places.

**Proof.** Unit tests: the vehicle that saves most is chosen, a cart is replaced when it pays, none when it does not. With only core vehicles a default world's choice of first cart is unchanged. A scene in which a lorry carries grain to another settlement and one in which an aircraft carries word. Paired dashboard from the late start with counts of vehicles made.

## B16. Designs found in this world

**Changed 2026-12-24** (`wave-e-prep.md`; its sceptic's verdict wins over the text below): not built as written, and after B14a. A random definition at every find has no bound over time and uses up the 65,535 technique numbers in about 20 years of a world of a million; the reader's list of 24 is the same in every world and runs dry. **Now, exact:** the sleeping-rows probe (rows nobody knows added to a catalog: what they cost, and what they change; a purchase between settlements must be in it, since `see_made_with` is expected to fail), and the pack name `world` reserved. **ADR-0049 is settled when the first thing comes that a file cannot list in advance:** a composed machine (B26) or a crop strain (after B20). The record is then designed for goods from the start, a design carries a link to its base read by finding, tallies, batches, seeing and teaching, identity takes coarse buckets of its numbers, a world has a limit on rows in use, and success is counted as households using a design outside its finder's. Its file is `decisions/0049-…`.

- **Branch:** `claude/world-definitions`. **Size:** L. **Waits for:** B06, B08, B20.
- **Saves and wire:** save: a definitions section, additive; wire: additive message
- **What changes in lived worlds:** Makers and farmers find their own improved engines, methods and strains, which spread or are forgotten.
- **Files:** `decisions/ADR-0049-definitions-made-by-a-world.md`, `kernel/crates/civ-agents/src/designs.rs`, `kernel/crates/civ-agents/src/params.rs`, `kernel/crates/civ-agents/src/population/trying.rs`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/*.fbs`, `content/later/template/*.toml`, `web/src/**`

GOAL. A world makes designs that no content file holds, and keeps them. ADR-0049 `definitions made by a world` (check the number): it is expensive to reverse because saves will hold definitions.

BUILD.
1. Three templates in content: engine, way of making (recipe), crop strain. Alloy, medicine and controller come later by the same path. A template names a base, the numbers that may move, what must get worse when another gets better, and the ceiling (physics, or the crop light limit).
2. When someone who works with a base tries at it (B06) and succeeds, one design may come of it: 5-30 % better in one number, worse in another, gains shrinking toward the ceiling. Some are useless and nobody keeps them.
3. A design is a full definition, appended to the catalogue at midnight. Rules (civ-sim/src/lib.rs:214-250) must be cloneable and shared; nothing may hold a stale reference across midnight. Indices only grow; content ids `world:<kind>/<number>`.
4. Save section of definitions, read BEFORE people, stores and fields, since they refer to goods by content id. A world with none writes nothing.
5. A wire message for definitions; pages name them plainly by maker, place and base.
6. Learned, made, sold and lost as any other: B03 picks the best way, B19 spreads it.
7. A yearly cap for each settlement; designs nobody knows or holds are asleep and skipped in every loop.

SAY IN THE RECORD: this is parametric improvement and gives no new functions. It does not make invention endless. B26 joins parts, and even that only within listed motions.

NUDGE to log: sizes of gain, useless share, yearly cap.

COMMON RULES. Determinism: own RNG key by world, person and day. Physics test on every design made in the tests. Older saves load.

**Proof.** The same seed gives the same designs. Save and load in the same day as a design continue exactly. A thousand generated designs all pass physics and trade-off checks. A world with no designs is unchanged. A scene in which a household's better plough is learned next door. Wall cost with 200 designs asleep and 20 in use is reported.

## B10. Equipped starts: labelled scenarios

**First landing written 2026-12-30** (the mill town, `claude/mill-town-start`; save 244, wire 1.128, content API 258)
and first run on 2026-12-31; what it decided and the rule it is read by are in the plan, §9, what it showed in §7. The motor town is left.

- **Branch:** `claude/equipped-starts`. **Size:** M. **Waits for:** B21, B25.
- **Saves and wire:** save: one additive mark; wire: additive
- **What changes in lived worlds:** None in ordinary worlds. A labelled scenario begins with a working town.
- **Files:** `kernel/crates/civ-sim/src/equip.rs`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-content/src/start.rs`, `kernel/crates/civ-schema/schema/*.fbs`, `content/later/start/mill_town.toml`, `content/later/start/motor_town.toml`, `web/src/**`, `web/e2e/founding.spec.ts`

APPROVED by the owner on 2026-12-23 as labelled scenarios, never the default. **Two landings** (Decided by Claude under standing owner authority, 2026-12-24; `mill-and-scale-prep.md`): the mill town first, after B17 and B29's survey and trip, from things the code already has; the motor town after B21 and B25. The mill town is three bands, gives the water wheel and the jointed frame but no rotary quern, one mill a settlement at its strongest site, and grain in place of most ready food. It is accepted only on flour ground by the wheel over a season lived in detail, with nobody starving; a wheel that stands and is not used is a failure.

Owner policy of Dec 10 says a start gives knowledge, skills and tools only, never industries or prosperous cities made automatically.

GOAL. Let the watcher open a town that already has machines and buildings, plainly marked, to see later life without waiting.

BUILD.
1. An optional `[equipped]` table on a start: buildings by program, machines set in them, vehicles, stores for a year, lines, and which bands have what. The validator accepts only known content whose techniques the start also gives.
2. New civ-sim/src/equip.rs, run after deposits are placed at creation (civ-sim/src/lib.rs:570-745). It uses the ordinary building, siting and structural checks, and refuses what the ground does not allow, saying so. Goods enter the accounts through a flow named Brought, so conservation tests hold.
3. A scenario mark saved with the world, shown in the header, the world list, the Progress page and every export, with this text: `This world was started with machines and buildings already in place. What it shows is not evidence that a world would reach them.`
4. Create dialog: a separate group `Scenarios`, never the default. The arc command prints the mark.
5. Two files: a mill town; a town with current and motors. Three to five ordinary bands each: large single starts have starved (PROJECT_PLAN.md:18719).

No scenario world may be used in a dashboard as evidence that worlds advance.

COMMON RULES. Older saves load without the mark. Nothing is topped up after the first day: such a town may fail.

**Proof.** Both scenarios live three years on three seeds with hunger, deaths and machines in use reported. Goods conserved from the first tick. The mark survives save, load and export and is on every page named. A refusal test on bad ground. End-to-end test of the dialog.

## B14. Paid research, and ways that get better

**B14a written 2026-12-30** (`claude/ways-get-better`, steps 1 to 5 of `wave-h-prep.md`; not compiled when written): six crafts get better with a place's practice, in hours alone. The decisions, the two judged numbers with what moves each, the rule for reading them and the deepen-later list are in `PROJECT_PLAN.md` section 9. Owed: the reading of practice hours a year, the paired runs. Fuel by practice (B14a-6) and paid research (B14b) are not built.

**Changed 2026-12-24** (`wave-h-prep.md`; its sceptic's verdict wins over the text below): B14a as below, with these points settled. A place's level stays with the place. Movers bring its hours times the share of its knowers who moved, at most half, as the larger of the two and never a sum; old hours are read before any loss, and losses and carries are queued, saved and applied at one point at midnight after the day is lived. **First a reading** of how many hours a year each found craft is practised in one settlement: the hours that make half a level come from it, for a village and for a city. The firm's hiring sums (`population/firm.rs`, two places) change in the same commit, or practised towns would pay less. The ceiling sits a stated step above the skill's own top, so that a master gains too. The loader refuses levels on a technique no recipe uses. Fuel is a later slice of its own: too many places read a recipe's fuel, and asking prices would not show it.

**Changed 2026-12-24** (`wave-e-prep.md`; its sceptic's verdict wins over the text below): the levels come first, and before B16. **B14a:** two numbers for each settlement and technique, hours and the fuel its content declares as fuel, each with a ceiling, and one function that applies level and skill together. No new rows, ids or wire words, and bounded for ever. It needs neither B11 nor paid research, which stay as **B14b**.

- **Branch:** `claude/paid-research`. **Size:** L. **Waits for:** B11, B19.
- **Saves and wire:** save: projects and levels, additive
- **What changes in lived worlds:** Some people are paid to find things out, and a settlement gets quicker at what it does often.
- **Files:** `kernel/crates/civ-agents/src/population/projects.rs`, `kernel/crates/civ-agents/src/population/levels.rs`, `kernel/crates/civ-agents/src/population/trying.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-sim/src/frames/facts.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`

GOAL. Some people can live by finding things out, and known ways slowly improve with use.

PROJECTS. New population/projects.rs. A household, works or polity with a store to spare may sponsor a project at one trouble (B06's scores) or one technique it has heard of. It hires named people. What they know is pooled. Progress in a day is hours capped by the speciality the team is shortest of (07-01 :380), with skills from B02. Protected time about a quarter of working hours; the research range is 10-50 % for funded specialists (07-01 section 2.3) and 25-75 % for supported scholars (07-11 :124). `know` goods help within their ceiling. Projects may end with nothing. A sponsor stops when the store runs low or hope fades with hours spent; it knows hours spent, not the odds.
The find belongs to those who made it. The sponsor may keep it quiet for a while; B19's rules spread it.

WAYS THAT GET BETTER. For each settlement and technique, a level that rises with total output, by a learning curve with a small rate and a ceiling per technique, and falls slowly when the craft is unused. It lowers hours only, never mass or energy below the physical least. Read in work_factor (B05). It must not stack with B16's designs past the ceiling.

PAGES. Projects with sponsor, people, hours and outcome; level of each craft, through facts rows.

Scope: learning from ties, `codified`, `know` and `tell` are already built in B06, B12 and B19. B24 owns population.rs and firm.rs in wave F: this slice lives in projects.rs with one call from each.

COMMON RULES. Both day modes. Pay only from stores. Own RNG key. No guaranteed find. Take the save number at landing.

**Proof.** Unit tests of the scarcest-speciality cap and of the ceiling on levels. A scene in which a works funds a project that succeeds, and one that is stopped. Pay conserved. Save and load in mid-project. Paired dashboards from the default and a late start, with projects begun, ended and found.

## B24. Shares, public works and services by law

**Changed 2026-12-24** (`wave-h-prep.md`; its sceptic's verdict wins over the text below): no general service policy: school, watch, register, lamps, refuse, common store and sickhouse are laws already. **What stops them is that nobody can come to a gathering away from the view (LAWS1), not pay.** In this order.
- LAWS1, then a census on m10's save lived on by household: laws of each kind proposed, passed and finished, and what stopped the rest.
- **B24a**, only if the census shows work stopped for want of pay: the store pays in grain, above the 30-day reserve the code already keeps and less what notes promise; the forecast is capped by the hours the works ask; the template's id sorts after all others.
- An election is not called where nobody is left to vote. Small now, and safe. The recall rule for small councils waits for the reading after LAWS1.
- **B24b, roads between places,** after B12 and B23: new siting and worth, not a longer passing place. **B24c** school building, clinic and power house after B21 and B13; a town's own power station after B17 and B21. **B24d** shares, after B11.

- **Branch:** `claude/services-and-shares`. **Size:** L. **Waits for:** B11, B13.
- **Saves and wire:** save: shares and services, additive; policy codes appended
- **What changes in lived worlds:** Families can own a works together, and settlements can choose clinics, police, fire crews, post and relief.
- **Files:** `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/population/shares.rs`, `kernel/crates/civ-agents/src/population/services.rs`, `kernel/crates/civ-agents/src/polity.rs`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-content/src/policy.rs`, `content/later/policy/*.toml`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`, `PROJECT_PLAN.md`

GOAL. Works larger than one family can own, and public services run by named people. Today a firm has one owning household (civ-agents/src/population/firm.rs:265-272). Polities can already keep a school, a register, street lights, a watch and a sickhouse; policy codes are saved and append only (polity.rs).

SHARES. A works may be owned in shares by several households or by a polity. Shares are bought with goods or money when a works needs more than its owner has; gain is paid out by share after wages and upkeep; shares pass by inheritance and sale through existing rules. Larger owners decide, others may sell. An older save's owner becomes one share of the whole.

SERVICES BY LAW. One general policy, `service`, whose content row names: who may be served, hands per hundred people, skill, building, goods used up, and what it does through existing effects or hooks. It is proposed and voted as laws are now, paid from the common store by taxes that exist, and hires named people. If the store cannot pay, posts fall empty. Rows: clinic (gives B13's medicines), police (built on the watch), fire crew, post (built on letters), relief for the hungry. Reuse the school, sickhouse and watch code: do not write them twice.

COARSE GOVERNMENT. A few later laws as content, only where something reads them (work hours, safety, schooling). Form of rule as existing polity state, not a ladder. No ideology or uprising is scripted.

Record as an entry in PROJECT_PLAN.md section 9; no ADR.

PAGES. Owners and pay-outs of a works; services, staff and cost of a settlement.

OWNS population.rs, firm.rs, market.rs and polity.rs in wave F.

COMMON RULES. Both day modes. Accounts conserved. Never weaken a test. Take the save number at landing.

**Proof.** An older save's works keeps its owner and accounts. Pay-outs sum to the gain. Scenes: three households start a works none could alone; a settlement votes a clinic, it treats someone, then closes when the store is empty. Paired dashboards; inequality, hunger and tax reported. Arc runs after the wave.

## B15. Electronics and beyond

**Changed 2026-12-24** (`wave-h-prep.md`; its sceptic's verdict wins over the text below): split, one row at a time, each only when it has something that reads it and somebody who wants it. Most of the list would do nothing today or be refused at load.
- **First, for every row to come:** a decision walks only the goods, recipes and activities a household holds, knows or wants. Sixty more inventions made people's own code 30 % slower, whether or not anyone had them. Goes with the sleeping-rows probe agreed under B16.
- **B15a transistor, then computer** (`know`, live since B06): waits for glass, pure sand and current, and for something that wants a good which helps knowing (schools, or B14b). It needs no valve.
- **Wireless, telephone and home receiver:** after B12's journeys and `tell`, and only if a count shows more than a handful of errands a year that would ask. The research gives no reach for an early set: an authoring prior.
- **Panels:** after the transistor, as a source of current. A lamp fed by a daily charge has to save the charge used, or its light is free.
- **Robots** when `hands` has a reader. **Nuclear, relay, fusion, station, tank food, slower ageing:** the deepen-later list, with their limits written there. A labelled start (B10) is where to see them early.
- **How the arc goes on without a list:** B14a's levels under physical ceilings first, then B26.

- **Branch:** `claude/electronics-and-beyond`. **Size:** L. **Waits for:** B12, B13, B14, B23.
- **Saves and wire:** none expected beyond existing tables
- **What changes in lived worlds:** Worlds that get so far can have computers, networks, robots, nuclear and fusion power, engineered crops and relays in orbit.
- **Files:** `content/later/invention/*.toml`, `content/later/start/computing.toml`, `kernel/crates/civ-agents/src/population/hands.rs`, `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/effects.rs`, `kernel/crates/civ-agents/src/demography.rs`, `kernel/crates/civ-content/src/good.rs`, `kernel/crates/civ-agents/tests/physics.rs`, `web/e2e/founding.spec.ts`

GOAL. The coarse arc through computers and past the present, each step a thing people make and use. Most rows are authoring priors; those past today are speculative priors. Write which in each file.

VERB `hands` LIVE. New population/hands.rs and one hook in firm.rs: a machine gives work hours in named activities with no person, limited by its rating, current, upkeep and one minder for several machines. It never takes a person's place in the records: hired hours simply fall.

CONTENT, invention files, one or two recipes each.
- Transistor, integrated circuit, computer (`know`), network and pocket telephone (`tell`) (07-13 T10-T13).
- Machine control and robots (`hands`).
- Solar panel (source sky), storage, nuclear heat with a turbine (07-13 E12-E13).
- Bred and engineered crops (`season`), engineered medicine (`health`).
- Speculative: fusion; food grown in tanks from current; slower ageing, which lowers only risks that rise with age; rocket and orbital relay (`tell`); an orbital station, a good that serves a want and uses up goods each year, with no one living there; a research machine (`know`), which is a tool and not a person.

FUEL. fuel.mj_per_kg is limited to 1-60 in civ-content/src/good.rs. Do not lift that. Add a separate `[fuel] element` field for reactor and fusion fuel, read only by drives, so no hearth or fuel ratio can treat it as firewood.

LIMITS (tests; general knowledge, check each when writing). Fusion about 3.4e14 J/kg with about 80 % in neutrons, 30-45 % of heat to current, about 56 kg of bred tritium a GW-year. Panel 34 % for one junction, 69 % stacked. Storage below liquid fuel's 43-46 MJ/kg. Low orbit about 9.4 km/s. 3e-21 J a bit wiped. Tank food at most its current's energy. A person in space about 0.8 kg oxygen, 0.6 kg dry food and 3 kg water a day.

START. A knowledge-only start `Computing`.

COMMON RULES. e50_h at most 600,000 as authored. Everything reachable. No era word, no guarantee, no ending. Minds as persons is the owner's decision.

**Proof.** The physics table holds for every drive, store, food and way. The element fuel cannot be burned in a hearth. Reach check and cost table pass. Each good made and used once in a scene; a robot works in a works with its minder. A default pair for harm, and a pair from the computing start with counts made. Arc runs at pace 1 and 10.

## B26. Machines nobody wrote

**Changed 2026-12-24** (`wave-h-prep.md`; its sceptic's verdict wins over the text below): it does not wait for B15. One slice, checker and living half together, once B20 makes `work` live. Before that only a throwaway table inside a test, printing which joins of motion, drive and material would be accepted: a fixed drive reaches no field, wood or pit, so the list may be no more than threshing and pounding, and then power has to be able to reach the field first. A drive's rated power is already what it delivers: do not take its losses twice. How a forgotten machine's row is used again is still unsolved; `wave-e-prep.md` says rows are never dropped at load.

- **Branch:** `claude/composed-machines`. **Size:** L. **Waits for:** B15, B16.
- **Saves and wire:** save: uses B16's definitions section, additive fields
- **What changes in lived worlds:** People can build machines for their own heaviest work that no content file describes.
- **Files:** `kernel/crates/civ-agents/src/composed.rs`, `kernel/crates/civ-agents/src/designs.rs`, `kernel/crates/civ-content/src/activity.rs`, `kernel/crates/civ-content/src/motion.rs`, `content/core/activity/*.toml`, `content/later/motion/*.toml`, `kernel/crates/civ-agents/tests/physics.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`

GOAL. A world can produce a machine for work that no file wrote a machine for, by joining known parts (07-03 :83-91, 271).

BUILD.
1. Activities get an optional `[motion]` block in content: one of cut, press, turn, strike, pull, pump, carry, and the kWh it needs per hour of a person's work. A person gives about 75 W, so about 0.075 kWh. Activities with no motion, such as teaching, can never be mechanised this way.
2. Parts have typed ends: a drive (B17) gives turning or pull; a motion function takes it and does one of the listed motions; a material gives strength and mass. Write a few motion functions as content.
3. When people who know a drive, the motion and the material try at an activity that eats their hours (B06), a machine may come of it. It is saved as a definition through B16's path.
4. Its speed is drive kW x efficiency / motion need, at most 60 times a person. Mass, cost, fuel and wear come from its parts. It works through the `work` verb. It is refused if the physics check fails, if parts do not fit, or if it would save nothing.
5. Named plainly by what it does and who made it.
6. Useless joins are possible, are tried, and are forgotten.

SAY IN THE RECORD AND PLAN, exactly: new machines for work that content does not list by hand, within the listed motions and drives. New functions beyond that list still need content. Do not claim that invention has no end.

COST. Cap by settlement and year as B16 does; asleep definitions are skipped.

COMMON RULES. Determinism with its own RNG key. Older saves load. No person is replaced in the records.

**Proof.** Every machine that all drives, motions and materials can make passes mass, energy and speed checks. In a scene a machine appears for an activity that has none in content, is made, used and learned next door. The same seed gives the same machine. Save and load on the day it is found. Paired dashboard from a late start with counts.

## B27. Homes made of what they are designed in

**Built 2026-12-23, amended 2026-12-24 after review** on its branch; the paired dashboard is still to run
(`PROJECT_PLAN.md` §9, "Homes made of what they are designed in"). Tile is wanted where homes have burned and a household
knows framing and firing; brick walls only where one of the household of an age for the kiln is a skilled potter (F01; 0.8
of skill was enough in a scene), and stone not yet, as their weight costs too much. Read tile and kilns made in
the dashboard before counting the kiln branch open.

- **Branch:** `claude/homes-of-what-they-are`. **Size:** M. **Waits for:** nothing.
- **Saves and wire:** none expected: a building already saves its design.
- **What changes in lived worlds:** Homes designed with tile roofs or mud brick, rubble or fired brick walls need, take and show those goods. Fewer or later such homes are likely, and more brick, tile, stone and clay is dug, fired and sold.
- **Files:** `kernel/crates/civ-agents/src/build.rs`, `kernel/crates/civ-agents/src/population.rs` (`use_materials` and its callers only), `kernel/crates/civ-grammar/src/frame.rs`, `kernel/crates/civ-land/src/lib.rs`

GOAL. What a building is charged is what its design says it is made of. Today the design may set the covering to tile and the walls to mud brick, rubble or fired brick, but `held_by_slot`, `need_by_good` and `use_materials` read the building program's own list, so such a home is built of timber and thatch. This is a fault, and it also shuts the arc: nobody wants a brick, so nobody fires a kiln, and lime, charcoal and copper are found at kilns.

BUILD. One function gives a building's materials by slot, from its saved design where it has one and from the program where it has not, and every reader uses it: what is held, what is needed, what is used, what upkeep and mending take, what salvage and collapse give back, what fire burns, and what the pages say. Weights by slot must be those of the material really used: a tiled roof weighs what tiles weigh, and the frame that carries it is already checked for it. Find every reader of the program's materials and say what each now reads.

THE CHOICE MUST KNOW ITS PRICE. A household may design in brick or tile only if it can come by them: it or someone it knows can make them, or they are on offer, and the hours they cost are weighed with the rest. Otherwise it builds as before. Nobody goes without a roof for want of bricks: under the deadline for a roof, the design falls back to what is at hand, and a test holds it.

OLD WORLDS. Buildings that stand keep what they were charged; a building under way when an older save loads finishes in what it began with. Say how the two are told apart, and test both.

**Proof.** A scene in which a household that knows firing and fears fire builds a tiled house: tiles are fired, carried and used up, mass closes, and no thatch is taken for the roof. The same for fired brick, mud brick and rubble walls. Each fails before the change. A household without the means still has a roof by winter. Older saves load, with a house half built. A paired fifty-year dashboard: people without a roof, building hours, brick and tile made, and techniques found.

## F01. Firings that fit a day

**Built 2026-12-24** on its branch (`PROJECT_PLAN.md` §9, "Firings that fit"). Found while B27 and B03 were read.

- **Branch:** `claude/firings-that-fit`. **Size:** S. **Waits for:** B27.
- **Saves and wire:** none.
- **What changes in lived worlds:** Anybody who knows how can fire brick, tile, lime or clinker in a day, where only the skilled could. A household weighs brick, tile and lime at the pace of its own best potter of an age for the kiln.

GOAL. A firing began with more hours than a beginner has in a day at the kiln, so a household that found firing could fire nothing. And what a home of brick or tile would cost was reckoned at a middling pace, whoever was to fire it.

**Proof.** A household that fears fire, with a kiln, clay and wood and no brick to be had, reckons brick within its means, fires it and lays walls of it; a beginner burns lime in a day; and every recipe somebody works can be begun by one of no skill. Each fails without the change.

## Nudges to log

- B05: hours a year each want is worth (warmth and dress 150 a person, between the 110 and 207 that budget shares of 8.4
  to 15.8 % give; cleanliness 24, half of what soap's 4 % gives), and how fast wants fall away when food is short (all of
  it between the whole of the food to the next harvest and three quarters of that, `SECURE_FROM`). Also: a good serves
  until half of it is worn (`FIT` 0.5); nobody counts on one for more than 20 years (`MOST_YEARS`); a first lot of a
  material is 1 kg (`LOT_KG`), scored as the faintest trouble is; the half-lives of a garment (a year), a blanket (a year
  and a half) and soap (half a year); and the rates of stripping bast and twisting cord, for which the research has no
  hours. None has a reading behind it yet.
- B06: find_scale = 6, the weights of troubles, and the range of time spent trying.
- B08: the discount (5 % a year, 0.9 for effort now), and how fast unmet demand fades.
- B09: years averaged for food demand, the share a new seller sows for, and the yearly limit on cutting one's own sowing.
- B11: how far a works prices under rivals, the wage steps, and the years a machine must pay back in.
- B12: trips per pair of settlements in skipped time, set by comparison with detailed runs.
- B13: the weights in a couple's choice of family size.
- B14: the share of protected time, the learning rate and the ceilings of known ways.
- B16: the size of improvements, the share of useless designs and the yearly cap.
- B18: the number and size of iron ore bodies.
- B20: how many beasts new bands bring.
- For all of these: one time-boxed pass, logged as NUDGE. A world that still stalls is recorded as a finding and not tuned until it advances.
