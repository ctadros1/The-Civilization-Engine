# Brief: culture priors for founding groups

Status: **built as a candidate, held until measured** (2026-12-17, branch
`claude/culture-priors`; §6 below); **its observer slice built** (2026-12-17, branch
`claude/item10-observer`, wire 1.123: a culture select per group in the Create dialog and the
settlement page's "Founded by"; §6 item 9). The dashboard measure stays deferred. Proposed 2026-12-04; the owner approved optional culture
priors as an isolated implementation candidate on 2026-12-10 (plan §9, "The owner's decisions on
the review of 2026-12-10", item 10: "overlapping initial distributions that change through life
and contact, never permanent group traits or biological differences"). Written by Claude under
standing owner authority for plan §8 34, tenth item. Plan §2 (core loop 1) promises "founding groups (count,
size, culture priors)"; no ADR, brief or §9 entry says what culture priors are. It would add a
content kind, wire and saved fields, and amend ADR-0018 §6, so nothing is built until the owner
chooses. Knowledge and skills are left to `start-technology.md`, which it sits beside.

## 1. The gap

- **Creation takes no culture.** `NewWorld` carries the first band's size, each further group's,
  and whether they know each other's camps, nothing else per group (`tce_wire.fbs:492-508`,
  `civ-sim/src/lib.rs:97-117`); the dialog takes the sizes as one field (`web/index.html:289-292`).
- **One profile for everyone.** Content allows exactly one people profile (`civ-content`
  `lib.rs:84`, checked at `:615-631`, E3004). Every founder of every group draws from it.
- **What differs between groups today:** size, site (chosen jointly, ADR-0018 §6), kin (within
  the band only) and **the way of building**: each band's tradition is drawn once, keyed by the
  settlement it founds, around the profile's `[style]` tradition, and each household strays a
  little from it (`style.rs:20-52`, `found.rs:757`, `:1079-1084`; `early_farmers.toml:444-467`);
  the founding way is saved (`persist/agents.rs:1454-1458`). The dialog's "each with its own
  people and way of building" (`web/src/ui.ts:392-397`) is true in that sense only.
- **Drawn per person, alike for every group:** personality, a standard normal fixed in code
  (`found.rs:821-828`); skills from each skill's `founder_level` (`:878-883`); techniques from
  `[knowledge]` (`:884-891`); the objection to taking from `[crime]` (`:895-900`); a name from the
  one list (`early_farmers.toml:8`). On the first midnight, each value about its content mean
  (`population/values.rs:16-34`; all three 0, spread 0.8), each norm's endorsement
  (`population/norm.rs:22-61`; means 0 and 0.4) and each ideology at its `founders` share
  (`population/ideology.rs:47-53`; 0.1). Groups differ in these by sampling only.
- **Descendants regress to the content's mean.** A child's value, endorsement or objection is
  standardised about the content's mean and pulled toward its parents' by heritability
  (`values.rs:96-112`, `norm.rs:235-257`): a group's offset would halve each generation at 0.5.

## 2. What the research says

- **Within-group variation exceeds between-group** (04-03 §3.3), so offsets stay small beside
  each spread; **no biological differences between cultures** by default (04-03 §2.3's table).
- **Differences are learned, never an inherited tag.** Country differences "should not become
  inherited ethnic traits" (06-05 §3); "do not inherit an ideology identifier" (04-03 §5.2).
  Culture names summarise agents and never overwrite them (04-05 §5.1; plan §9, M5b design (7):
  cultures stay derived). A prior on how founders are drawn is consistent with all three.
- **Permeability is per domain** (04-05 §1.7): migrants keep some practices and take up others.
  A culture is separate priors (values, norms, ideologies, building), not one vector.
- **Tightness is an output before an input** (06-05 §1.7, §5.5), and no culture "intrinsically
  suppresses violence" (04-09 §3.1): a culture shifts what people endorse, never a sanction
  multiplier, expectations (beliefs learned from acts) or the objection to taking.
- **Style comes from specific causes, not regional temperaments** (11-02 §3, §5.1): a group's
  tradition is what its builders bring; what follows is the M5b rules' drift.
- **Entrants change an opinion stock with no one converting** (06-04 §1.7); initial conditions
  are a scenario mode, said openly (02-07 §4.E's table).
- **Silent:** no report gives how far founding groups' values, endorsements, ideologies or
  traditions differ. Every culture's numbers are authoring priors (as 04-05 §2.3, 06-05 §2.2 and
  11-02 §2.2 call theirs).

## 3. Options

### (a) A content culture per group that offsets the profile's priors (Claude's recommendation)

A content kind, `culture`, offsets each value's mean and each norm's endorsement mean, sets each
ideology's founder share and the tradition its band's way is drawn around. The Create dialog
chooses one per group; none chosen is today's group.

- **Founders only.** Everyone who arrived with the band, its children too, draws with the same
  keyed stream about the shifted mean; anyone born here, or sent later from the wider world,
  draws about the content's, pulled toward their parents'. Whether a difference lasts is the
  world's: kin, marriage across groups, ideologies told at the hearth, buildings copied, laws.
- **Paired by construction.** Draws keep their keys, so one seed with and without a culture gives
  the same people with shifted holdings: a value becomes `tanh(atanh(v) + offset)`.
- **Against:** a value's offset fades in two generations at today's heritability, so worlds
  diverge less than the label suggests. That is the honest reading of 04-03 §5.2 and 06-05 §3.

### (b) Several people profiles, one per group (lifting E3004)

**For:** anything can differ: crop, diet, fertility, every weight. **Against:** the profile is
1,695 lines of physiology, farming, polity, crime and fire rules. Every system would read the
profile of a person's group, a flag carried by each person and their children (06-05 §3; ADR-0018
forbids "a settlement-wide flag copied to arrivals"); groups would differ in biology (04-03
§2.3); each profile needs its own tuning. The largest change.

### (c) Leave groups as drawn

Record in §9 that a group's culture is its drawn way of building, and correct plan §2's words.
**For:** no change. **Against:** the promise stays unmet, and groups stay samples of one people.

## 4. If the owner chooses (a)

- **Content** (API 243 to 244). `kind = "culture"`: `name`, `description`, optional `values`
  (value id to an offset of its mean), `norms` (norm id to an offset of its endorsement mean),
  `ideologies` (id to a founder share) and `tradition` (any of `[style]`'s seven traits). The
  validator refuses an unknown id (E2006), an offset beyond the value's or norm's spread, so groups
  overlap (04-03 §3.3), a share outside [0, 1] and a trait outside its programs' limits (E3001).
  Core ships one, `upland_folk` (priors chosen to be visible, a claim about no people): pitch 52°,
  eaves 1.7 m, more lime-wash; autonomy +0.4; `gathering_binds` −0.5; `own_say` one in four.
- **Kernel.** `NewWorld.cultures` (one per group, first band first; empty = the profile's) goes
  with the sizes to `found_bands` (`civ-sim/src/lib.rs:481-486, :571`); a band's way draws about
  its culture's tradition. `Population::founding_cultures` (settlement to culture) serves the
  first-midnight draws: a person whose first stay is `ResidenceWhy::Founder` there draws under its
  offsets, standardising parents about the same mean. An unknown culture, or more than groups, is
  refused before work begins, as a regime is (`civ-host/src/engine.rs:773-785`); a save whose
  content lost one draws what is left with the profile's. Host and dashboard: `--cultures a,b`.
- **Wire** (1.117 to 1.118, appended; if the start brief lands first, each id moves up one):
  `NewWorld.cultures: [string]` (id 8); `Welcome.cultures` (id 22), each with id, name,
  description and its offsets in words; `SettlementBrief.founding_culture` (id 15), empty for none.
- **Saves.** `Meta.cultures` (id 14), settlement and culture per group that named one, written only
  then (a default world's bytes are unchanged); `founding_cultures` rebuilt from it on load. Saves
  222, or within 221 while unreleased; older saves load as the default.
- **Web.** Under the sizes, a select per group ("as the people profile" first), its hint naming
  what each shifts; the settlement page gains "Founded by", beside its founding way.
- **ADR.** Amend ADR-0018 §6's first point: "Each is a band of its own: its own founding way of
  building (keyed by band), kin only within it, and, when the world is created with one, a content
  culture whose priors its founders are drawn under: value and norm-endorsement means, the share
  bringing each ideology, and the tradition its way is drawn around. A culture is a prior on how
  founders are drawn, never a state: those born later or sent from the wider world draw about the
  content's priors, pulled toward their parents', and a settlement's culture stays derived."
- **Tests.**
  - **Default unchanged:** `determinism`; every section's digest equal to the parent's on
    village500, three400, ten60 and gate100k (`bench_village --digest`); smoke unchanged.
  - **Paired:** seed 1, two groups, the second under `upland_folk`: the first group equals the
    default world's; the second's founders are the same people, autonomy at `tanh(atanh(v) +
    0.4)`, the founding way moved by the tradition's difference; a child born later draws about
    the content's mean. The same choices twice give equal digests.
  - **Saves:** saved before and after the first midnight, loaded, holdings match an unbroken run;
    a 221 save loads as the default; host and validator refuse an unknown culture.
  - **Web:** the dialog sends a culture per group; the settlement page shows it (unit and e2e).
- **Measure.** The dashboard's five valleys (two groups each, `dashboard.rs:113`), default against
  the second group under `upland_folk`, fifty years: per settlement and decade, each value's mean
  among founders and among those born there, holders of `own_say`, laws passed, new buildings'
  pitch against both founding ways, and the Neighbours row. Expect values to fade by the
  grandchildren and roofs to last longer; any result is a reading, and nothing is tuned toward it.

## 5. Not in this brief

Techniques and skills per group (`start-technology.md` §5 defers them); personality offsets
(04-03 §2.3); the objection to taking (04-09 §3.1); name lists per group (a naming rule for
children first, 06-07 §1.1); crops, diet, fertility and other profile numbers ((b)); values
passing between adults (ADR-0016 §4 draws them at birth); families or agitators the observer sends
with a culture; a culture as a stored, drifting entity (plan §9, M5b design (7)).

## 6. Built as a candidate (2026-12-17), held until measured

Option (a), the smallest slice within the owner's item 10 (optional culture priors for founding
groups, as overlapping initial distributions that change through life and contact, never
permanent group traits or biological differences; default worlds unchanged; current schema
versions and explicit migrations; a save needing missing content refused with a clear
explanation, never given a default culture in silence). Branch `claude/culture-priors` from
`claude/start-technology` `5493258d`.

- **Content** (API 245): `kind = "culture"` (`civ-content/src/culture.rs`), with `[values]`,
  `[norms]` and `[ideologies]` tables; `content/README.md` documents it. Core ships
  `core:culture/households_first`: autonomy +0.4, `gathering_binds` −0.5 and `own_say` one founder
  in four, each at half its spread (authoring priors, a claim about no people).
- **Kernel:** `civ_agents::culture::Prior` (offsets by catalog index, and founder shares);
  `NewWorld.cultures` (one per group, the first band's first; empty entries and none past the end
  are groups as before) and `WorldMeta.cultures` (settlement and culture per group given one);
  `SimError::UnknownCulture` and `TooManyCultures` before any work begins. After founding, each
  group's founders (records of origin `Founder` whose first stay is its settlement) are put in
  `Population::founding_priors`; `ensure_values`, `ensure_norm_state` and `take_ideology_starts`
  draw them under it (the value's or endorsement's mean moved, so parents are standardised about
  the moved mean too and a founding child takes the same offset; the ideology's founder share
  replaced for founders with no parents among them), each by the same key as before, so a world
  with a culture has the same people with shifted holdings. The first midnight clears it: nothing
  after founding reads a culture. Those born later, and families the observer sends, draw about
  the content's means as always (a child of two founders under +0.4 takes +0.2 at heritability
  0.5). Personality, skills, knowledge, goods, buildings, expectations, thresholds and the
  objection to taking are never moved.
- **Saves** (schema 228; built as 231, a placeholder, and renumbered at integration, 2026-12-17):
  `Meta.cultures` (id 15, `FoundingCulture` of settlement and culture id), written only when a
  group was given one; 227 and earlier load as worlds without one; 223 and 224 still refused as
  claimed elsewhere, as is any schema past the build's. On load,
  founders still to draw (id above the ideologies' `seen` mark: the world saved before its first
  midnight) are given their group's prior again, so they draw as an unbroken run's; after it,
  nothing is. A save naming a culture the loaded content lacks is refused
  (`LoadError::Incompatible`, naming it and why), and the save browser marks it incompatible.
- **Host:** `civ-host new|run --cultures a,b` (`,core:culture/households_first` for the second
  group alone); `run` says whose founders were drawn under which.
- **ADR-0018 §6** amended as §4 proposed, without the tradition, marked as the candidate's.

Decided by Claude under standing owner authority (2026-12-17):

1. **Values, norm endorsements and ideology shares only; the tradition is left out.** Reason: the
   smallest faithful slice; a band's way of building is a settlement's saved state that its
   builders read for years (`founding_ways`), the nearest thing here to a group trait, and wants
   its own measurement before a culture moves it.
2. **An offset may move a mean by at most half its spread** (§4 said the whole spread). Reason:
   item 10's "overlapping", and 04-03 §3.3: two groups under opposite priors then differ by at
   most one spread, and §4's own figures all sit at half.
3. **A share must lie in (0, 1), differ from the ideology's `founders`, and stay within half the
   spread of holding it (`sqrt(p (1 - p))`) of it.** Reason: the same bound for a share as for a
   mean, and every group's founders may both bring an ideology and not, so none holds or lacks it
   as a group.
4. **The prior is held only until the founders draw, and let go on the first midnight; never
   saved in the population** (§4 kept `Population::founding_cultures` for the world's life).
   Reason: item 10's "never permanent group traits"; the save keeps which group was created
   under which culture in `meta` only, to give it back to founders who have still to draw.
5. **A save whose culture the content lacks is refused** (§4 said it would draw what is left with
   the profile's). Reason: item 10's words govern, as the start's decision 1.
6. **Schema 231, not 222** (renumbered 228 at integration, 2026-12-17, after the start's 227).
   Reason: 222 to 230 were taken or claimed (230 by the start, which this build reads); only `meta`
   changes, so 227 and 228 share the 226 people-and-land decoder.
7. **The core culture is named for what it shifts (`households_first`), not a people or region
   (`upland_folk`).** Reason: a regional name reads as a temperament (11-02 §3, §5.1) and as a
   claim about real people; its numbers are §4's.
8. **The validator also refuses an offset of 0, a share equal to the ideology's own and a culture
   naming nothing.** Reason: each would be silently without effect.
9. **The wire, the Create dialog's select per group, the settlement page's "Founded by" and the
   dashboard measure are left for a later slice.** Reason: they change nothing about what a prior
   does; while the candidate is held it is created and measured with `civ-host`, and an observer
   loading a culture world's save runs it correctly but does not yet name the culture. **Built in
   that slice, but for the dashboard measure** (2026-12-17, `claude/item10-observer`, wire 1.123,
   appended; ids moved up one after the start's, as §4 said): `NewWorld.cultures` (id 9);
   `Welcome.cultures` (id 23), each a `CultureInfo` with id, name, description and what it
   shifts in the kernel's words; `SettlementBrief.founding_culture` (id 15) and, beyond §4,
   `founding_culture_name` (id 16), from `meta`'s record of which group was created under which,
   so the page names it as the kernel does. The Create dialog's select per founding group (one
   for the first band and one for each size typed under "Neighbouring groups", each keeping its
   choice), "None (as the people profile draws them)" first and chosen, its hint the culture's
   description and shifts; the settlement page's "Founded by" line, shown only for a settlement
   whose founding group was created under one. The host refuses a culture the content lacks, or
   more cultures than groups, at once with the kernel's reason; nothing is made in its place.
   With none chosen the dialog sends no cultures (and none past the last chosen), so a default
   world's command is as before. Tested: civ-host's decode, welcome and refusals, the `culture::`
   scenes (what the observer is told after the first midnight and after loading, and of a world
   without one), web unit tests and `e2e/founding.spec.ts`. **The dashboard measure** (§4
   "Measure": the five valleys, fifty years) **stays deferred**: it is a reading for the
   candidate, not part of the observer, and is the next step before the candidate is judged.

**Measured so far:** with no culture, `bench_village --digest` on village500, three400 and ten60
leaves every section as base `5493258d`'s but `meta` and `content`, which carry the content
fingerprint (the new culture file and API 245). Seed 3, two groups, the second under
`households_first`, one minute past the first midnight: every section but values, norms and
ideologies is as the default world's; the second group's 40 founders hold autonomy at a mean
0.302 against the first group's 0.083, every founder's value exactly the default draw moved by
0.4, and 8 more of them hold `own_say`, none fewer; the two groups' autonomy overlaps. **Not yet
measured:** §4's fifty-year run on the dashboard's five valleys (values among founders and the
born, `own_say` holders, laws, the Neighbours row) and gate100k's digest. **Built in the
observer slice** (item 9): the wire (`NewWorld.cultures`, `Welcome.cultures`,
`SettlementBrief.founding_culture` and `founding_culture_name`), the dialog's select per group and
the settlement page's "Founded by", with their unit and browser tests. **Still deferred:** the
tradition (decision 1) and the dashboard measure; §5's exclusions stand.

