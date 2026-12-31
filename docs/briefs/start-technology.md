# Brief: a world created with a chosen known-technology set

Status: **built as a candidate, held until measured** (2026-12-17, branch
`claude/start-technology`; §6 below); **its observer slice built** (2026-12-17, branch
`claude/item10-observer`, wire 1.123: the Create dialog's "Known techniques" and the world panel's
"Founders brought"; §6 item 8). Proposed 2026-12-04; the owner approved option (a) as an
isolated implementation candidate on 2026-12-10 (plan §9, "The owner's decisions on the review of
2026-12-10", item 10). Written by Claude under standing owner authority for plan §8 33, tenth item. Plan §2 (core loop 1) promises "the known-technology set at
founding (default: early agrarian)", and §9 "start point configurable as a known-technology set".
It would add a content kind, a wire field and a saved field, and amend ADR-0008 §1, so nothing is
built until the owner chooses. **One exception since** (owner, 2026-12-23; slice B10): a start with an
`[equipped]` table is a labelled scenario, never the default, whose bands find a mill or homes in
place on the first day; its world says so for good. Every other start is still knowledge alone.

## 1. The gap

- **Creation takes no techniques.** `NewWorld` carries a seed, preset, size, name, band size,
  regime and neighbours, and nothing about knowledge, on the wire (`tce_wire.fbs:492-508`) and in
  the kernel (`civ-sim/src/lib.rs:97-117`). The Create dialog matches it (`web/index.html:258-290`,
  `web/src/ui.ts:118-131`).
- **Founders' knowledge is one list.** The single people profile (exactly one is allowed:
  `civ-content` E3004) gives fifteen techniques with a share each
  (`content/core/people/early_farmers.toml:503-525`). Each founder draws once per entry, in order,
  keyed by seed and person (`civ-agents/src/knowledge.rs:248-273`, `found.rs:884-891`). A band
  brings at least one knower of each (`population/knowledge.rs:954`, `found.rs:1076-1079`).
- **Tools already follow knowledge; nothing else does.** A household brings provisions, seed for
  the profile's one crop, and the tools its founders' known work needs, but fixed ones (an oven),
  which it builds (`found.rs:696-731`, `make.rs:90-113`). No other goods, building, field or
  institution exist at founding. Skills are drawn from each skill's `founder_level`, not from what
  is known; smithing's is `[0.0, 0.0]` (`skill/smithing.toml:11`).
- **The god tool teaches one person after founding** (`tce_wire.fbs:553-558`,
  `civ-sim/src/lib.rs:861`), as the observer's, with no prerequisites (ADR-0008 §6).
- **The list is read later too:** by families and waves the observer sends (`add_family`), and on
  loading a save from older content (`persist/agents.rs:1047-1057`).
- **Content has no plough or bronze.** Founders bring 15 of 59 techniques; later ones include
  firing, copper smelting, the bloomery, forging, wheels and writing. `requires` (alternative
  routes, each a set) gates only discovery and a school's first lesson (`knowledge.rs:189-204`,
  `population/knowledge.rs:395-413`).

## 2. What the research says

- **Knowledge is held by people, never by a society** (07-02 §1.1: do not set
  `civilization.knows_iron = true`; ADR-0008's forbidden list). A start must give knowledge to
  founders, person by person, as the profile does now.
- **Learning skips the discovery chain** (07-03 §3.3). Prerequisites are discovery requirements,
  separate from operating requirements (07-03 §3.4): knowing smelting does not supply ore, fuel or
  a furnace, and losing fuel stops production, not understanding. One may work a material without
  extracting it (07-05, opening).
- **Migrants carry practised routines; whether an industry follows depends on inputs, equipment
  and successors** (07-02 §1.2, the Huguenot case). Founders with a later set are such migrants.
- **No complete package arrives at once** (07-04 §3.3, early farming: not "a complete
  cereal-plough-cattle package"; 07-04 §1.2: not "plough = +30 %"). 07-05 rejects "Stone,
  Bronze, Iron" upgrades, and 07-03 §5 a universal rank.
- **Initialize adults with substantial practical knowledge** (06-08 §3), but a specialised stage
  takes 500-5,000 hours to learn (07-02 §2.3), so few would carry one; the profile already gives
  laying out to one founder in ten, an authoring prior (10-04 §4).
- **Creating resources or institutions without causes is a scenario mode, said openly**
  (02-07 §4.E's table), not a hidden correction.
- **Silent:** no report gives the shares of founders who would know a later craft, the skill
  they would bring, or which sets go together. Every start's shares are authoring priors.

## 3. Options

### (a) A content start that adds knowledge only (Claude's recommendation)

A new content kind, `start`, lists techniques founders bring besides the people profile's, each
with a share, and may give a founder skill range for a skill its work needs. The Create dialog
chooses one; none chosen is today's world.

- **What follows by existing rules:** at least one knower of each; the tools that known work needs
  (`found.rs:712`), so smelters bring what smelting takes but no copper; the settlement's record
  saying founders brought it; children learning it at home; families sent later drawing the same
  set, as people of the wider world.
- **What emerges:** ore found or not, a kiln or furnace built when worth it, fields broken, metal
  made, offices and laws. A start with no ore near may never smelt, which is a correct outcome.
- **No closure over prerequisites:** closing over an OR of routes has the engine pick one, and a
  learner needs none (07-03 §3.3). Each start lists what it means, with its reason.
- **Against:** a later world looks early for years. That is the point: the set is knowledge, never
  an era (ADR-0008, Consequences).

### (b) A start package: knowledge, goods, buildings, fields and institutions

**For:** a later start looks later at once. **Against:** it authors a world state: stores of
metal, kilns standing, fields broken, offices held, each needing a place, an owner, a condition
and a history nobody lived. Institutions set at creation break plan §2's "never institutions
directly" and 02-07 §4.E. The largest change, to founding, saves and validation alike.

### (c) The god tool after founding

Teach founders one by one with `IntroduceTechnique`. **For:** no creation change. **Against:** the
source reads "the observer", the tools are already chosen, families sent later do not know it,
and the plan promises it at creation.

## 4. If the owner chooses (a)

- **Content** (API 243 to 244). `kind = "start"`: `name`, `description`, `founders` (as the
  profile's `[knowledge]` founders) and optional `skills` (a skill with its `founder_level`). The
  validator refuses an unknown technique or skill, one the profile already gives, a share outside
  (0, 1] and a range outside [0, 1]. Core ships one, kilns and copper: firing, charcoal burning,
  copper smelting (one founder in ten) and the jointed frame, smithing `[0.2, 0.6]` (priors).
- **Kernel.** `NewWorld.start_id` (empty = the profile's founders) and `WorldMeta.start_id`.
  `Rules::of(content)` becomes `Rules::of(content, start)` (`civ-sim/src/lib.rs:248, :540`;
  `persist.rs:870`): the start's founders appended after the profile's, so every default draw
  stays aligned and a later world's founders know at least what the same seed's do. A skill range
  is drawn from its own keyed stream, so no other skill's level moves. An unknown start is refused
  before work begins, as a regime is (`civ-host/src/engine.rs:773-783`); a save whose start the
  content lost loads with the profile's founders, as a regime falls back (`lib.rs:1158`).
  Host: `--start` beside `--regime`.
- **Wire** (1.117 to 1.118, appended): `NewWorld.start_id` (id 8); `Welcome.starts` (id 22), each
  with id, name, description and its techniques by index into `Welcome.techniques`;
  `WorldInfo.start_id` and `start_name` (ids 23, 24).
- **Saves.** `Meta.start_id` (id 14), written only when one is chosen (a default world's bytes are
  unchanged); saves 222, or within 221 while unreleased; older saves load as the default.
- **Web.** A "Known techniques" select under Land tenure, the default first, its hint naming what
  the start adds; the world panel gains a "Founders brought" row.
- **ADR.** Amend ADR-0008 §1: "The people profile's `[knowledge]` table, and the start a world is
  created with (a content kind adding techniques and skill ranges), give the share of grown
  founders who know each technique. A start is a set people carry, never an era: it gates nothing."
- **Tests.**
  - **Default unchanged:** `determinism` passes, and every section's digest equals the parent's
    on village500, three400, ten60 and gate100k (`bench_village --digest`); smoke unchanged.
  - **A later set:** a world with the core start has a founder knowing copper smelting in every
    settlement, recorded as brought; households carry smelting's tools; no building or field
    exists at founding; each default technique is known by the same founders as the same seed's
    default world. The same seed and start twice give equal digests.
  - **Saves:** a save and load keeps the start, and a family sent after loading knows its set; a
    221 save loads as the default; an unknown start is refused by host and validator.
  - **Web:** the dialog sends the start and the world panel shows it (unit and e2e).
- **Measure.** A paired run, default and kilns and copper, ten years: the first copper smelted,
  the first kiln built, whether ore was found. None is a correct reading.

## 5. Not in this brief

Starts per founding group (a group knowing what its neighbour does not: diffusion's demo); starts
knowing less than early farmers (foragers need a crop choice; `[farm] crop` is one); the plough,
draft animals and bronze (not in the content, 07-03 §5's content horizon); goods, buildings,
fields and institutions at founding ((b)); a god tool teaching a whole settlement; starts for
families sent by the observer that differ from the world's.

## 6. Built as a candidate (2026-12-17), held until measured

Option (a), within the owner's item 10 (knowledge, skills and justified founding tools; never
industries, institutions or prosperous cities made automatically; default worlds unchanged;
current schema versions and explicit migrations; a save needing missing content refused with a
clear explanation). Branch `claude/start-technology` from `claude/take-weather` `a6e624e7`.

- **Content** (API 244): `kind = "start"` (`civ-content/src/start.rs`), `founders` and optional
  `skills`; `content/README.md` documents it. Core ships `core:start/kilns_and_copper`.
- **Kernel:** `NewWorld.start_id` and `WorldMeta.start_id`; `Rules::started(content, start)`
  appends the start's founders after the profile's and sets `knowledge.start_skills`;
  `SimError::UnknownStart` before any work begins. `Population::give_start_skills` gives the
  start's skill to founders (and families the observer sends) who bring a technique of it, from
  its own keyed stream (`PURPOSE_START_SKILLS`, keyed by the skill's id). Tools, at least one
  knower a band, the settlement's record and upbringing follow by the existing rules.
- **Saves** (schema 227; built as 230 and renumbered when integrated after the fixed wage's 226,
  2026-12-17): `Meta.start_id` (id 14), written only when one was chosen; saves of 226 and earlier
  load as worlds without a start; 223 and 224 are refused as claimed by other work, as is any
  schema past the build's; a
  save naming a start the loaded content lacks is refused (`LoadError::Incompatible`, naming the
  start and why), and the save browser marks it incompatible with the same note.
- **Host:** `civ-host new|run --start <id>`; `run` says which start its founders brought.

Decided by Claude under standing owner authority (2026-12-17):

1. **A save whose start the content lacks is refused, not loaded with the profile's founders**
   (§4 said it would fall back as a regime does). Reason: item 10 forbids a default given in
   silence, and the owner's words govern the brief.
2. **Schema 230, not 222** (renumbered 227 at integration, 2026-12-17, once the fixed wage had
   taken 226 and 227 to 229 were free). Reason: 221 to 229 were claimed by other work in flight;
   230 was the number assigned, and only `meta` changes, so 226 and 227 share the people-and-land
   decoder.
3. **A start's skill goes only to founders who bring a technique of that skill**, not to every
   founder as a profile's `founder_level` does. Reason: a specialised stage takes 500-5,000 hours
   to learn (07-02 §2.3), so the skill follows the few who carry the work.
4. **A start may give only a skill the profile's founders bring no level of** (today smithing).
   Reason: no default founder's level moves or is replaced, and a start can only add.
5. **No new tool rule.** Households bring the movable tools of work founders may know, as before;
   fixed ones (the kiln) are built where worth it. Reason: the most conservative reading of
   "justified founding tools". The core start's recipes need no movable tool the profile's work
   does not, so its households hold exactly what the same seed's do.
6. **Every core share is one founder in ten** (firing, charcoal burning, copper smelting, jointed
   framing), smithing `[0.2, 0.6]`. Reason: §4 named one in ten for smelting and no other figure;
   the profile's precedent for a craft few carry is laying out's 0.1 (10-04 §4). All priors.
7. **The validator also refuses a start technique that gates no work a founder could do**, a
   technique or skill named twice, and a skill none of the start's techniques is the work of.
   Reason: each would be silently ignored by the draws.
8. **The wire, the Create dialog and the world panel are left for a later slice.** Reason: they
   change nothing about what a start does; while the candidate is held it is created and measured
   with `civ-host`, and an observer loading a start world's save runs it correctly but does not
   yet name its start. **Built in that slice** (2026-12-17, `claude/item10-observer`, wire
   1.123, appended, field ids as §4 gave them): `NewWorld.start_id` (id 8); `Welcome.starts`
   (id 22), each a `StartInfo` with id, name, description, its techniques by index into
   `Welcome.techniques` and what it adds in the kernel's words; `WorldInfo.start_id` and
   `start_name` (ids 23, 24). The Create dialog's "Known techniques" select under Land tenure,
   "None (the people profile's alone)" first and chosen, its hint the start's description and
   what it adds; the world panel's "Founders brought" row (the start's name and the techniques it
   adds, or "the people profile's techniques alone"). The host refuses a start the content lacks
   at once, with the kernel's reason, so the dialog shows it; nothing is made in its place. With
   none chosen the dialog writes no start field, so a default world's command is byte for byte
   as before. Tested: civ-host `a_start_and_cultures_decode_and_the_welcome_offers_them` and the
   engine's refusals, the `start::` scenes (what the observer is told, as made, loaded and from a
   227 save), web unit tests (`founding.test.ts`, `messages.test.ts`, `people.test.ts`) and
   `e2e/founding.spec.ts`.
9. **ADR-0008 §1 is amended as §4 proposed**, marked as the candidate's.

**Measured so far:** with no start, `bench_village --digest` on village500, three400 and ten60
leaves every section as base `a6e624e7`'s but `meta` and `content`, which carry the content
fingerprint (the new start file and API 244); counts of people, fields and buildings alike day by
day. **Not yet measured:** §4's paired ten-year run (default against kilns and copper: the first
copper smelted, the first kiln built, whether ore was found) and gate100k's digest. **Built in the
observer slice** (item 8): the wire (`NewWorld.start_id`, `Welcome.starts`, `WorldInfo.start_id`
and `start_name`), the Create dialog's "Known techniques" select and the world panel's "Founders
brought" row, with their unit and browser tests. §5's exclusions stand.
