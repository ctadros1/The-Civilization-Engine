# Live scale: the slices and the rules, in full

Status: **design; built so far: L03's first part, a loaded world that goes on alike** (2026-12-23), **L03a, a save checked before it takes its name, L04, who owns what, L01, a live bench and cheaper snapshots, L08a, crowds on screen, in the web alone, L05a but for its helper thread, landmarks no flood makes wrong** (2026-12-24 and 25), **L02, a clock that can stop and says its pace** (2026-12-30; L01's full measurements still to run), **and L08, the people in view asked for** (2026-12-30; written and not yet compiled or run). Of L05b and L06.1 only the exact parts are built (2026-12-24, noted under each); neither slice is. The specs an agent builds from, for
[live-scale.md](live-scale.md), which gives the measurements, the reasons and the order beside the
breadth-first waves. Save and wire numbers are taken at landing.

## Rules every new slice follows, breadth slices included

- Write daily, monthly and yearly work as a function of one settlement. World-wide work gives its reason.
- Never scan every household, field, building, firm, person or chronicle entry for each household, place or lookup. Links between places go by nearness, trade or reports, never all pairs.
- An effect on another settlement is a message, taken up at a boundary in id order. This binds B12 most.
- New state belongs to a person, household or settlement, and is classed in L04's ledger.
- Weighing and searching change nothing (added 2026-12-25, for L13). Every write belongs in the doing (`take_up`, `end_step`), never in `decide` or a `*_facts` function, but for a kept answer that is the same whether kept or not.
- No new "being lived now" field on `Population`: hand it in. A household day asks nothing of the whole world, such as "first anywhere" or "next number", except through one named function; ids are taken only in the doing.
- Whoever touches another place's goods, people or books does it in one function that names both places; money moves only through `transfer`; what several places share (a spring, a wood, a deposit, a common store) is taken through one function that returns what was really taken.
- Never number a record by a list's length. Use a permanent id or a saved counter.
- Every new record states its bound or how it folds, and a test holds it. A fact that a rule needs is a field, not a search of the chronicle.
- A household-resolved day uses the day it is given, never the hour of the clock.
- Nothing in the world depends on speed, wall time, threads or what is looked at, except the focus setting. Draws are keyed by person, place and day.
- No new query returns a whole world, no snapshot gains a list of everyone, and nothing new is hashed over the world at each snapshot.
- No new table over every map cell. Goods and techniques a person does not own, know or want cost nothing.
- New save sections use L03's many-chunk helper once it lands. One save- or wire-changing slice lands at a time.
- No piece of work longer than 50 ms at 10,000 people unless it can stop and go on. Each slice reports its cost a person-day at 1x, not at Max.
- The arc has a budget: at its end, an aged person lived by household in a place of 3,000 costs at most 2 ms a day on the bench. Over it, something is made cheaper before more is added.

## Targets

- Response, after L06, saves apart: a request is answered within 50 ms at the 99th percentile and 250 ms at worst, at 50,000 people in places of about 2,000. For a town of 10,000, 250 ms at worst once its reviews are spread. Today one midnight step holds the thread 9 to 25 CPU seconds at 10,000 to 20,000 people lived by household (measured).
- Pause from a save, after L07, at 50,000 people and four free cores: 0.5 s in a young world and 1.5 s in a lived-in one. Under 100 ms a tick after L14.
- Clock at 1x: never more than 2 s behind on an ordinary day in places of 2,000, 10 s with a town of 10,000 in view, 30 s at a month's end. Owed time is repaid at no more than 1.25 times the chosen speed, and the achieved speed is always shown.
- Midnight work outside household days has its own row in every bench: at most 1 CPU second at 50,000 people in places of 2,000.
- Engine thread at 1x with 50,000 people: busy at most a quarter of the time in places of 2,000 and a third with towns of 10,000. Expected 49 to 69 s and 170 to 255 s of a 900 s day (extrapolated, young worlds).
- Snapshots: 20 ms or less at 20,000 people after L01 (24 to 37 ms measured today). After L08, at most 4 ms of engine time with 10,000 people in view, whatever the world's size up to 320 places, and under 1 MB for that view.
- Saves: no chunk over 64 MiB decoded, no failed file left behind, and a loaded world lives a year exactly as one never saved.
- Memory, a save included, by map: 4 GB for 50,000 on today's 2,048-cell map; 8 GB for 50,000 in 250 bands on 8,192 cells; 12 GB for 200,000; 16 GB aimed at for a million, with 32 GB the limit proposed to the owner.
- Ground: at most 24 bytes a cell for whole-map data after L12, against 63 just after loading and about 80 to 200 after a day today (derived from logs). Travel fields: at most 10 MB a place, or the shortfall recorded.
- Cost budget for the breadth arc: at its end, an aged person lived by household in a place of 3,000 costs at most 2 ms a day on the bench. Today's young figure is 0.65 to 1.05 ms (interpolated).
- Forever: in a 150-person world lived 30 years, total memory after year 5 grows no faster than the stated bounds, and a midnight in year 30 takes at most 1.3 times year 5's for the same number of people.
- Determinism: equal digests however time is cut, for any split of save chunks, and at 1, 2, 4 and 8 workers after L13.
- First real 50,000 (L12): 250 bands of 200 on 8,192 cells live two years, past their carried food. First 200,000 (L15): 100 places of 2,000 live two years at 1x, past their stores. Hunger and deaths are recorded in both.

## L01. A live bench, and snapshots without repeated work

- **When:** now. **Size:** M. **Waits for:** nothing.
- **Saves and wire:** None
- **Exact or not:** Exact for the world. Page revision numbers may be up to a simulated hour late while the clock runs, which is stated.
- **Built (2026-12-24):** the bench and the snapshots (plan §9, "Snapshots without repeated work, and a live bench"). **Left:** the full workloads, on a quiet machine; commands, times and memory in [live-scale.md](live-scale.md), L01.
- **Files:** `kernel/crates/civ-host/examples/bench_live.rs` (it makes the host's own snapshots, which civ-sim cannot), `kernel/crates/civ-core/src/laps.rs`, `kernel/crates/civ-sim/src/frames/kept.rs`, `kernel/crates/civ-sim/src/frames/people.rs`, `kernel/crates/civ-sim/src/frames/knowledge.rs`, `kernel/crates/civ-sim/src/frames/markets.rs`, `kernel/crates/civ-sim/src/frames/wealth.rs`, `kernel/crates/civ-host/src/engine.rs`, `tools/ci/bench-compare.sh`

Add bench_live from the scratch probe: it drives the kernel as the host does, with virtual waiting. It reports longest holds and their cause, time lost, midnight by system with polity_day and band_day split into parts, publish CPU and bytes, save split into four parts, and memory by structure with bytes a cell at 768, 2,048 and 4,096. Workloads: 10 x 2,000, 5 x 10,000, 80 x 200, and a lived-in save of year 3 or later, at 1x, 3x and 10x with one place Detailed and a month's end inside. The lived-in world runs at least ten days after loading, once Detailed and once by household, with load-time cost kept apart. One run uses a made-up pack that doubles goods and recipes. Snapshots keep the same bytes: use the settlement index instead of two household scans per settlement, make once-a-day words once a day, and hash the knowledge, market and wealth numbers at most once a simulated hour, but at once after any observer command, a load or a pause. Leave frames/buildings.rs to B04.

**Proof.** Digests equal with timers on and off. Settlement briefs byte-equal to the old scan's. A technique taught while paused shows on the knowledge page. Publish at 20,000 people 20 ms CPU or less. The bench runs alone on the machine, with its spread stated.

## L02. A clock that can stop between events, and says its pace

- **When:** now. **Size:** M. **Waits for:** L01.
- **Saves and wire:** Wire 1.126, additive (1.125 is left to B06). No save change.
- **Built (2026-12-24 and 30; plan §7 "slice L02", §9 "A clock that can stop, wired"):** the scheduler's stop and `civ-host/src/pace.rs` first (L02a), then the Sim, the engine, the viewers, the wire and the web. What was read and what is left stand under "As built" below.
- **Exact or not:** Exact: only the pace against the wall clock changes.
- **Files:** `kernel/crates/civ-core/src/scheduler.rs`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-host/src/engine.rs`, `kernel/crates/civ-host/src/server.rs`, `kernel/crates/civ-schema/schema/tce_wire.fbs`, `web/src/people.ts`, `web/src/ui.ts`

The scheduler gains an advance with a stop check after each event; the endless-loop count within one instant must carry over between calls. Sim reports the minutes really lived, and month and year work become steps of a kept list. The host works 40 ms a tick, then answers every waiting message. It keeps up to 30 s of owed time and repays it at no more than 1.25x. A connection tells the engine it has come or gone: nothing is published while nobody is connected, and a newcomer's first snapshot is made after they come. After B04's wire change, add achieved speed, seconds owed and a plain word to the clock, shown by the web. This does not cure the household midnight or a town's reviews (L05b, L06), nor one long landmark search (L05a).

**Proof.** Thirty days cut at random stops equal thirty uncut in every mode. A pause sent while 10,000 people wake is answered within 250 ms. Owed time is repaid and never over 30 s. A made-up slow world shows its true speed within 5 %. A page opened after an hour unwatched shows the present minute.

### As built

On `claude/clock-says-its-pace` (written 2026-12-25, built and run 2026-12-30).

- **The Sim and the engine.** An advance may stop between any two pieces of work. The host lives for 40 ms, answers every waiting message, and goes on. Saves and changes by the observer's hand first finish the minute begun, or in Accelerated mode wait for the midnight. Running ahead lives in the same slices.
- **Viewers.** A connection says when it comes and goes; the C interface counts as one while it is linked. While nobody watches, a Detailed world makes no snapshots. **An Accelerated one still makes its midnights',** at most ten a second: part way through a day there is nothing that may be shown, and a newcomer must be shown something at once. A newcomer is sent the welcome, the viewers and the recent events first, then a snapshot made after they came, or the last midnight's.
- **The wire and the web.** `Snapshot.pace` carries the achieved speed, the seconds owed and the word. It is absent while paused, while running ahead, at 60x, 600x and Max, and from older hosts. The web shows all three beside the clock, keeping pace or not, and moves people at the achieved speed.

**The proof, item by item.**

- *Thirty days cut at random equal thirty uncut, in every mode:* `modes::`, two settlements lived by the minute, by the day with and without its approximations, by household, and one of each. **Met:** thirty days from 29 April, stopped at random, end in the same saved sections in all five ways (`#[ignore]`d; 153 s on the loaded machine). Three days of the same are the everyday test.
- *A pause while 10,000 people wake is answered within 250 ms:* **met on the bench, away from midnight and from an autosave.** One town of 9,999 people, every one lived by the minute, on its third day, at 1x (`bench_live --workload towns --groups 1 --people 10000 --detailed all --speeds 1 --days 1 --month-end no --settle 1 --pace cpu`, one run on a machine with three times more work than cores, and one more of a day at 3x and a day at 10x): the longest stretch in which the engine answers nothing was 45 to 48 ms of processor time, 70 to 72 ms on the wall. The longest single event was 3.1 ms at 1x. The bench's loop follows the host's; no client sent a pause to a host with such a world. That a pause is answered before anything more is lived is held by a test in `engine.rs`.
- *What is still longer,* the same day: the midnight's day step (one piece, 132 to 228 ms of processor time in this young town, more in older and larger ones), and the autosaves, 0.56 to 1.08 s. With an autosave a midnight held 1.3 s, 2.3 s on the wall. The day step is L06's, the saves L07's.
- *Owed time is repaid and never over 30 s; a slow world shows its true speed within 5 %:* `pace.rs`'s tests, in virtual time, uneven minutes among them. In the bench's three days the clock lost nothing and owed 1.3 s or less at each end.
- *A page opened after nobody watched shows the present minute:* `tests/ws.rs`, after an hour of the world's time.

**Left.** The full workloads of L01, and any reading of a lived-in town, or with places lived by household beside it. A world that cannot keep its pace now uses a whole core, where the host once rested a fifth of each tick.


## L03. Saves in many chunks, checked first, and a loaded world that goes on alike

**Changed 2026-12-24** (`mill-and-scale-prep.md`): first a small commit (L03a): refuse an over-size chunk before anything is written, and check the file before it takes a save's name. Then the cut, in today's id order, with the five changes the sceptic lists; without them the reader would refuse the writer's own large saves.

- **When:** now. **Size:** M. **Waits for:** nothing.
- **Saves and wire:** Save: one number at landing. Older saves are the one-chunk case and load as today.
- **Exact or not:** Exact for running worlds. A loaded world changes only where it now goes on as if never saved. Section digests change once with the layout.
- **Built (2026-12-23), schema 234:** the fault below was real and is mended (plan §9, "A loaded world goes on alike"). **Left:** the chunks, which take their own number.
- **Built (2026-12-24), L03a, no save number:** an over-size chunk, or too many, is refused before any file is made, and the finished file is checked before it takes a save's name (plan §9, "A save is checked before it takes its name"). A failed save so leaves no file and pushes no good one out. **Saves are not in many chunks yet.** `persist::save` no longer checks a second time after the rename; a test there of a small limit can use `SaveDir::with_limits`.
- **Files:** `commons/crates/commons-persist/src/writer.rs`, `commons/crates/commons-persist/src/format.rs`, `kernel/crates/civ-core/src/ids.rs`, `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`, `kernel/crates/civ-schema/src/lib.rs`, `kernel/crates/civ-host/src/engine.rs`

First, built: saves write people and households in id order, but a running world reuses freed rows and lives households in row order, so after a removal and a new household a loaded world lived in another order. The `rows` section now keeps who stands in each row, the free rows and the order markets opened in, and loading puts them back; running worlds do not change. Then one shared helper writes sections as chunks of 1 to 16 MiB and reads one or more; any split is safe because `rows` says where everyone stands, whichever chunk holds them. Check sizes before publishing, delete a file that fails its check, and prune after failures too, never below the newest good save. Start with people, households, ties, receipts, opinion, places and history. Takes its turn with B18, which also changes saves.

**Proof.** Shown (`going_on_alike.rs`): with one household gone and one founded before the save, a year of life is equal with and without the save. To show: one world saved as 1, 7 and many chunks loads to equal digests and lives on equally for thirty days. With a small test limit, an over-size section is refused before anything is on disk, and ten failed autosaves leave no files. Every kept old save loads.

## L04. Who owns what: a ledger of every field

- **When:** now. **Size:** M. **Waits for:** nothing.
- **Saves and wire:** None
- **Exact or not:** Exact
- **Built (2026-12-24):** twelve tables, 430 fields (plan §9, "Who owns what"). A field added to one of the twelve types does not build until it is classed; `cargo test -p civ-sim --lib ward:: -- --nocapture` prints the ledger and the types it does not look into, 201 of them. **For L13's census:** the notes marked "mixed" name the books found so far to hold more than one owner's entries, which have to be parted first; nothing checks that there are no more. One of them stands against ids from leased blocks: `Ideologies.seen` is the highest person id given a start, so a child born with a lower one would never take up a parent's ideology.
- **Files:** `kernel/crates/civ-agents/src/population/ward.rs`, `kernel/crates/civ-land/src/ward.rs`, `kernel/crates/civ-sim/src/ward.rs`, `kernel/crates/civ-agents/src/population.rs (module line)`, `kernel/crates/civ-land/src/lib.rs (module line)`, `kernel/crates/civ-sim/src/lib.rs (module line)`

Functions that destructure with no `..` and class every field: owned by a place, household or person; read by all; a message between places; a count; or derived. They cover Population and Land, and the types that hold most state and will grow most: Sim, Person, Household, Settlement, Building, Field, Firm, Polity, Law and Market. A new field in any of these does not compile until it is classed. A test prints the ledger and lists the nested types not covered. Code goes in new files, with one line in each module.

**Proof.** Digests equal and clippy clean. A dummy field in Population and one in Firm each break the build, shown once and removed.

## L05a. Less ground kept

**Built 2026-12-25, all but the helper thread** (PROJECT_PLAN.md §7, "slice L05a"; §9 has the rule for sending it back and what two local years read; the homelab's paired wet year is still to be read): counts of the work, a cut-off place known by a fill from both ends, landmarks on the fastest ground with the spare sets gone, and travel fields and landmark scratch in less room. In the year-3 world a travel field is 9.2 MB and landmarks 239 MB, against 22.5 and 956. **Left:** the helper, after B06 and with L02, without which the first walk after a load, a survey or a deck still waits for one build; the 250 ms was not met; the block touched by a hunt, row spans and two-byte times are not built.

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): no longer only a matter of memory. In a year-3 world of 783 people, one morning's step held the clock 14 to 21 s on each of four Detailed days, as landmarks were built again each time a flood changed what can be waded. On 4,096 cells the same would take 40 to 60 s of CPU, by arithmetic, and about 3.5 GB while building. So, in this order:
- **Read again the same day (`wave-g-prep.md`): the bound holds.** A flood, a barrier or a shut gate only ever slows a step, and fords open on mean flow, so `NavGrid::with_decks` already is the fastest ground. Order: a count of builds and a base reading; a cut-off place known at once (first try: once a search has looked at some 20,000 cells, fill outwards from both ends in turn); the fastest ground, with the spare sets dropped in the same commit, as nothing would take them up; a paired wet year at once after, as a point where it may be sent back; the helper last, after B06 and in agreed order with L02, within ADR-0028 §3. The trim and the smaller scratch are exact and may go in at any time. **Do not claim that no hold passes 250 ms:** travel fields are still worked out again on days when the ground changes.
- **First, exact:** each travel field is cut to the ground it reached.
- **Then, declared:** landmarks are built on the fastest ground there can be (fords open, no flood depth, no barrier, decks in place), so that a flood never makes them wrong and only a survey or a new deck builds them again; on a helper, with less scratch memory. This is the sceptic's inference from the triangle bound and must first be shown by a test against true times. Ties between equally fast routes and the search budget may change, so a paired run compares it.

- **When:** between breadth waves. **Size:** M. **Waits for:** L01, B18.
- **Saves and wire:** None
- **Exact or not:** Exact. Two-byte travel times would be a separate declared approximation.
- **Files:** `kernel/crates/civ-world/src/nav.rs`, `kernel/crates/civ-land/src/lib.rs`

During wave B, when no breadth slice owns these files. Build landmarks on the loading thread, and after a survey on a helper that the first search waits for. Cut travel fields to the box reached and hold the reached list as row spans; do not rebuild them daily. Copy only the block a hunt touches. Two-byte times are a declared step, taken only if the bench asks.

**Proof.** Every digest equal over 60 days on a village, ten settlements and a lived-in save. Travel fields 10 MB a place or less, or the shortfall recorded. No single event over 250 ms of CPU on the first day after loading.

## L05b. Midnight in steps, a settlement at a time

**Changed 2026-12-24** (`mill-and-scale-prep.md`): the midnight is not cut yet, since nothing can stop inside the day's step before L06. Now, one small exact slice only: factions_day's forecast in a large town (1.8 s of a midnight of 25 s with 10,000 people in one place), with the prospect and take_target edits as tidying. The step list is built with L06. Judge by the whole midnight, never by the part outside household days, which is under a tenth of it.

**Built 2026-12-24, that one small slice only** (plan §7, "a shorter midnight"): `factions_day` from 1.5-1.7 CPU s to under 1 ms with 10,000 people in one place, by stopping where nothing was bought elsewhere, as nothing can be in a world of one settlement; from 0.07-0.13 s to under 5 ms in ten places of 2,000, where one member's stake works out one household's costs; and, shown by the new laps, the home-ground search inside the weekly review, from 11.8-15.3 CPU s to 7.7-8.8 in ten places of 2,000. That review is still a hold of about 0.8 s a place. **Not built:** everything else here, the four commits and the step list; the `prospect` and `take_target` tidying was left out, having no shown benefit.

- **When:** between breadth waves. **Size:** L. **Waits for:** L01, L04, B03.
- **Saves and wire:** None
- **Exact or not:** Exact
- **Files:** `kernel/crates/civ-agents/src/population/day_steps.rs`, `kernel/crates/civ-agents/src/population/polity.rs`, `kernel/crates/civ-agents/src/population/war.rs`, `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/population/knowledge.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/population/opinion.rs`, `kernel/crates/civ-agents/src/population/land.rs`, `kernel/crates/civ-agents/src/population/places.rs`, `kernel/crates/civ-agents/src/population/market.rs`

Four exact commits, each landed alone and agreed with the wave's file owner; one that misses its gap goes to the next. (1) In the gap after wave A, before B06 and B17: the world-wide `resolving` flag becomes a value handed in, and crew_held and alongside are keyed by settlement. (2) polity_day becomes a list of its own parts for each polity and band_day one person at a time, so both can stop; then mend what is exact, starting with prospect, which walks every household of the places known for each person due. (3) on_day becomes a list of steps for the world or one settlement, in today's order. (4) World scans become kept indexes with debug checks: harvest, food days, opinion, land review, field and building by id, firms by place, children. The market's part is agreed with B05.

**Proof.** Every digest equal over 60 days on a village, ten settlements, a town of 10,000 and a lived-in save. On 80 hamlets the midnight outside household days grows no faster than people. In a town of 10,000 no part of polity_day holds the thread over 250 ms; parts over 50 ms are listed for L06.

## L06. The household day, spread over the day

**Changed 2026-12-24** (`wave-e-prep.md`; its sceptic's verdict wins over the text below): the spread stays, with its queue saved, but it is built otherwise and in this order.
- **L06.0, now:** water never settles backwards, in a household's store and in a well (a late household would else give a well the same hours twice).
- **L06.1, before the spread, exact:** laps inside the household day on the live bench, then an index in place of each scan of the whole world inside it: `housed` over every building, firms by owner, fields by id. Without them no figure above 20,000 people holds.
  **Built 2026-12-24 but for firms by owner, which wait for B08:** the laps, `housed`, fields and buildings by id, and what a trip found told by settlement. At 10,000 to 20,000 people the household day is no shorter within the spread of the runs; what is held, by counting, is that asking whether a household is housed does not grow with the world's buildings. Not timed above 20,000.
- **L06.2, exact, after B06 and B29:** the household days cut into begin a place, live one household, close a place. All views are cleared once at midnight, before the queue. Common work is paid at the end of each household's day, so no owed pay is saved.
- **L06.3, declared:** household days run last at their midnight, in the coarsest cadence due, and a parked person schedules nothing. Household days count no gas or wire light, in weighing or in doing.
- **L06.4, declared, behind a switch:** the households due live in `Cadence::Minute` from 00:01 to 22:00, not as scheduler events, so no tie-break is drawn and the scheduler does not change. The queue is saved (most autosaves of a watched world will fall in it), and a loaded world keeps the day's places parked until midnight, which changes `a_loaded_world_not_set_again_takes_up_its_day_at_once` and must be declared in ADR-0032. The switch's two positions are compared at 23:59, never at a midnight.
  **Written 2026-12-30, not compiled or measured yet; save 242; no wire change:** as above, off by default and set nowhere (`Sim::set_household_days_spread`), with ADR-0032's amendment of that date and its table of causes. The scene named keeps its meaning, as a world whose days are whole has no day under way to save; a day spread has a scene of its own beside it. Still to do: the note on a person's page that it is yesterday's day they are shown in (a wire field), the setting for large worlds (L11), a host switch for the paired run and the bench, L05b's reviews in the same queue, and the proof's long runs.
- Its real waits are B06 and B29 (`resolution.rs`), and L05a's landmarks for the 250 ms proof. L02 is a wait from about 200,000 people. Household living is off until it is turned on, so a watched world gains only with that setting (L11), and the note at landing says so. The proof reports the whole day's longest holds. Yesterday's day is shown with a note, as the owner decided on 2026-12-23.

- **When:** between breadth waves. **Size:** L. **Waits for:** L02, L03, L05b, B05, B06.
- **Saves and wire:** Save: one number, additive. Older saves read as wholly lived. No wire change.
- **Exact or not:** Declared, switchable change of order. Expected exact on days when nothing else happens and all places are lived by household.
- **Files:** `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-agents/src/population/day_queue.rs`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/population/mint.rs`, `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-agents/src/population/knowledge.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-sim/src/frames/people.rs`, `kernel/crates/civ-schema/schema/tce_save.fbs`, `kernel/crates/civ-sim/tests/resolution.rs`, `decisions/`

Built during wave C, after B05 and B06, landed before B12. If B12 comes first, L06 is rebuilt on it and only L11 slips. First commit: household days run last at their midnight, after month and year work, with today's holds, queued events and mode change moved behind them; parked walkers schedule nothing. Then split live_household_days into begin a place, live one household, close a place. The day's households are listed at midnight; one with c members before it, of N, is due at minute 1 + floor(c x 1320 / N), so all is done by 22:00. The reviews L05b lists join the same queue. Pay for common work given in a household day waits until that queue is empty; light lit since midnight does not count; later households walk the present ground and meet the world as it then stands. Dealings with someone not yet lived do not settle their needs. Chronicle entries carry the minute they are added. Save the day, the list still to live, pay owed and each half-lived place's company, crews and learning. People away from the view are shown yesterday's day, and their page says so. The whole-midnight way stays as a switch. A new ADR amends ADR-0032 sections 2 to 4 and carries the table of causes.

**Proof.** All places by household in a world with no works, bands or floods: digests at each midnight equal with the switch on and off for forty days including a month's end. In a world with gas, current, trains, a gate and a crossing, each day that differs is put down to a listed cause, and goods, money and people are conserved. One place Detailed: a paired five-year run by row. Gate C no worse on any row. A save at a random minute lives on as if never made, also after a crossing opened and a flood rose that day. A mode changed on the first of a month. At 50,000 in places of 2,000 no hold over 250 ms on an ordinary day; five towns of 10,000 reported beside it.

## L07. Saves written off the engine thread

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): the split of `persist::save` into capture and publish can be made first, on one thread, but after B06, which changes engine.rs and persist.rs, and in agreed order with L02, which plans a guard in the same function. L10's bounds come before the worker, as they shrink what must be captured.

- **When:** between breadth waves. **Size:** M. **Waits for:** L03.
- **Saves and wire:** None
- **Exact or not:** Exact for lives. Fewer receipts reduce what can be inspected for people lived by household, and their page says so.
- **Files:** `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-agents/src/person.rs`, `kernel/crates/civ-host/src/engine.rs`, `kernel/crates/civ-host/src/session.rs`, `commons/crates/commons-persist/src/writer.rs`

During wave C. Split persist::save into a capture on the engine thread and one worker that compresses, writes, syncs, verifies and prunes. The dirty flag becomes a revision number, and the last good save moves on only after verification. Encoding alone would still stop the clock about 3.5 to 4 s at 50,000 people (extrapolated), so three cuts belong to this slice: keep decision receipts only for people in Detailed places and those followed (68 % of the bytes; household days write none and no rule reads them); encode terrain once and keep it; encode chunks side by side, which a compile check shows is allowed. Space autosaves by at least 5 minutes and 20 times the capture. The monthly one waits until no time is owed, at most three days. Show the time since the last good save.

**Proof.** Files byte-equal to the old way but for ids, times and the receipts named. Exit, a kill and a change during a write each lose nothing already saved. At 20,000 people the clock waits 0.5 s or less on an idle 4-core machine; the one-core pause is given as well.

## L08. The viewer gets what it looks at

**Changed 2026-12-24** (`wave-d-prep.md`; its sceptic's verdict wins over the text below): people in view are asked for, not pushed. At each publish the engine walks everybody once and makes a small plain row each, sent with the snapshot inside the host; a new query, answered from those rows outside the engine, gives the people of a rectangle with the true count, the minute and the world. So panning works through a midnight and a second viewer costs the engine nothing. The snapshot's sample of 5,000 comes only after the web asks for its view. The proof at a million rows waits. **L08a, in the web alone, built 2026-12-24 (`claude/crowds-on-screen`; `PROJECT_PLAN.md` §7, "slice L08a"):** people drawn by a grid, cut to the view, in pooled sprites, and buildings asked for again only after four times what an answer takes. The snapshot still sends everybody, so this alone does not make 50,000 watchable. Then a pure reader in the kernel, then the query, after L01, B06 and L02. A landing is judged on one real world of 50,000 watched in a browser.

**As built 2026-12-30 (`claude/people-in-view`; wire 1.127; `PROJECT_PLAN.md` §7, "slice L08"), written and not run:** the walk is `civ-sim/src/frames/view.rs`, once a publish; the answers and the snapshot's list, whole or a sample, are made by the connections. `GetPeople` and `PeopleInView` as above, with people asked for by id and households asked after. Left: the proof at a million rows and a walk settlement by settlement; blocks with set-off and arrival; the Unreal observer; the watched world of 50,000.

- **When:** between breadth waves. **Size:** L. **Waits for:** L01, L02, B04, B06.
- **Saves and wire:** Wire: next free minor, additive, after B06.
- **Exact or not:** Exact for the world. Samples and counts are labelled.
- **Files:** `kernel/crates/civ-schema/schema/tce_wire.fbs`, `kernel/crates/civ-sim/src/frames/view.rs`, `kernel/crates/civ-host/src/engine.rs`, `kernel/crates/civ-host/src/server.rs`, `kernel/crates/civ-host/src/protocol.rs`, `kernel/crates/civ-agents/src/population/resolution.rs (day block only)`, `web/src/map/view.ts`, `web/src/people.ts`, `web/src/main.ts`, `web/src/ui.ts`, `web/e2e/`

Kernel and host parts begin in new files in wave B; the day block change, wire number and web part land after B06 and before B21. Each connection sends its rectangle, detail and followed people. The snapshot keeps the clock, totals and settlements with counts. No frame of the whole world is made: the engine keeps each settlement's box and count and a list of people between places, visits only settlements whose box meets an open view, and copies small plain rows; each connection's task cuts and encodes its part onto the unused Delta frame. A click asks the engine, which answers after its 40 ms of work. Knowledge, market and wealth numbers are worked out only for an open page. A day's block gains set-off, arrival and end cells, never saved or read by the simulation. The web draws only what is in view, batches sprites, groups by grid and pages the chronicle. Above 10,000 in view it shows a sample of real people with the true count. A client that sends no view gets everyone up to 5,000 and a labelled sample beyond.

**Proof.** People sent equal the full list inside the view, and counts elsewhere add up to the living. A publish costs the engine 4 ms or less with 10,000 in view, measured with 20,000 real people and with a made-up world of a million rows in 320 places, differing by no more than 1 ms. A view of 10,000 is under 1 MB. World digests equal. Frame times at 1,000, 5,000 and 10,000 in view recorded. All present web tests pass.

## L09. Buildings and fields by tile

**Changed 2026-12-25** (`wave-i-prep.md`; its sceptic's verdict wins over the text below): split. **L09a, now, exact, one small builder:** `Land::plot` by halves, used in `frames/buildings.rs` and in the two closures of `population/rules.rs`; one gather an answer (a household's first building, all the fires of each building in order, firms by id, connections and hookups), each building expanded once or twice, `population.rs` untouched; the hired hours gathered once for fields. The fires and firms lists only ever grow, so they are the larger cost in an old world: the proof needs thousands of buildings with years behind them. **After B06:** buildings without their parts for the web, a pace on fields, and an answer too large for the page is refused aloud. Then a real world of 50,000 is watched and measured. **Tiles only if that is not enough**, and then with a number derived from what the page shows, coarse progress, the page keeping what it holds while the world is small enough, and the answer made outside the engine as L08 does for people, or panning during a midnight would show bare ground.

- **Built 2026-12-25, L09a only** (plan §7, "five small slices"): plots by id, one gather an answer, each design expanded twice, hired hours gathered once. How much faster is still to be read on the homelab.

- **When:** between breadth waves. **Size:** M. **Waits for:** L08, B21.
- **Saves and wire:** Wire: next free minor, additive.
- **Exact or not:** Exact
- **Files:** `kernel/crates/civ-sim/src/frames/buildings.rs`, `kernel/crates/civ-sim/src/frames/fields.rs`, `kernel/crates/civ-sim/src/frames/paths.rs`, `kernel/crates/civ-schema/schema/tce_wire.fbs`, `web/src/main.ts`, `web/src/map/view.ts`

During wave D, after B21, which owns frames/buildings.rs in wave C. First find plots by id, with the same bytes out. Then take tile and detail as arguments: outline, height and state when far, parts when near, words on the building's own page. A revision a tile is raised where something changes. Fields and worn paths follow the same way. The old whole-world answer stays for small worlds and older clients.

**Proof.** All tiles together equal the whole answer. One wall raised changes one tile's number. A tile costs the same in a world of 1,000 and of 10,000. World digests equal.

## L10. History that need not stay in memory

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): the plain bounds come first, and the sealed blocks last with no working file yet. What grows is not mainly moves and births: they are 0.01 to 0.03 of about 1.4 KB a person and year. It is laws (who stood where and who knows them), elections, closed firms, and on large maps floods that touched nobody. The order between them differs from world to world. By extrapolation from small worlds a save of 50,000 people passes the 1 GiB a section may hold somewhere between 18 and 110 years, and a million people outgrow 16 GB in a few years.
- **First, exact:** a kept index of open high waters. Then a reading of one present village, the polity section split by part.
- **Ended laws, one slice:** in one yearly sweep the dead and the long-ended leave the lists, counts are saved in their place, and ended laws stand in a list of their own, since over a hundred places walk every law ever made. Held back: a law named by an open payment, an agreement in force, or the last election with the same seats as today's council. An exile who lives on keeps what they know. Pages say that names were not kept, never that nobody came.
- **Then** counted floods, chronicle facts as fields, closed firms, and at the end older entries in compressed blocks, which a million people need as well.
- **Why nearly every law put forward fails (found 2026-12-24, `wave-g-prep.md`): a fault, not people.** In a household-resolved day the evening is weighed at sunset + 60, the minute the gathering ends, so nobody can ever come to a gathering, poll, petition or sitting there. In m10's save 2,951 of 3,178 laws found no quorum and nobody at all came to 2,931 of them (191 passed, 21 were voted down, 15 tied); in m11's 476 of 484. The 2,987 and 479 of the wave-f page are all laws that did not pass. Slice LAWS1 mends it before this one. It makes laws fewer but 25 to 50 times larger each, so **it will not shrink what a world keeps**: size the bound on ended laws on its reading. **LAWS1 is built (2026-12-24):** in villages laws fell from 47 a year to 12 and 21 and 3 of 65 lacked a quorum (181 of 190 before), while the polity section grew from 317 to 457 KB over two years; two gatherings of a whole town of 2,000 came to a quarter of a megabyte (plan §7, "Slice LAWS1").
- **For the owner:** whether floods that touched nobody are only counted, and failed laws become a yearly count after two years. Until then both are kept.

- **Built 2026-12-25, the first piece only** (plan §7, "five small slices"): the index of open high waters. The reading of a present village and the rest are not begun.

- **When:** between breadth waves. **Size:** L. **Waits for:** L03, L07.
- **Saves and wire:** Save: one number.
- **Exact or not:** Exact for lives. Price gaps are bounded, which is declared.
- **Files:** `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-agents/src/history.rs`, `kernel/crates/civ-agents/src/population/polity.rs`, `kernel/crates/civ-agents/src/population/giving_up.rs`, `kernel/crates/civ-agents/src/population/residence.rs`, `kernel/crates/civ-agents/src/population/market.rs`, `kernel/crates/civ-agents/src/polity.rs`, `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-sim/src/skip.rs`, `kernel/crates/civ-sim/src/frames/people.rs`, `kernel/crates/civ-sim/src/frames/order.rs`, `kernel/crates/civ-sim/src/frames/incidents/quake.rs`, `kernel/crates/civ-host/src/report.rs`, `kernel/crates/civ-host/src/dashboard.rs`, `kernel/crates/civ-host/src/economy.rs`, `kernel/crates/civ-host/src/neighbours.rs`, `kernel/crates/civ-host/src/smoke.rs`, `kernel/crates/civ-host/src/commands.rs`, `kernel/crates/civ-host/src/engine.rs`, `commons/crates/commons-persist/src/`, `kernel/crates/civ-schema/schema/tce_save.fbs`

In the gap after wave C, before B09 takes population.rs and before waves E and F add records. A saved counter numbers chronicle entries instead of the list's length. What rules search the chronicle for (first sowing, roof and trail, lean years, a stay told lately) becomes fields, filled from older saves. One iterator over old and recent entries replaces every whole-list read in the host and frames, and the list becomes private so a missed reader does not compile. The last two years stay open in memory. Older entries go into sealed, compressed blocks: up to 64 MB in memory, the rest in a working file. Every save holds every block; the working file is thrown away and rebuilt at each load. The polity section, the fastest-growing one measured, is bounded: a decided law keeps its text and result, and who stood where moves to a sealed block once no rule reads it. Price gaps are kept only for pairs that traded or hold reports, for 240 months.

**Proof.** Twenty years live the same with and without it, compared decoded. Every old page and report reads the same. Facts filled from an old save equal what the scans found. Growth from year 10 to 20 is given for total memory and every save section, for the same number of people; none grows but sealed blocks and those listed with reason and rate. A kill, a branch from an older save and a save copied alone each keep their history.

## L11. Large worlds start right, and many bands

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): ordinary bands on a larger map first, and in this order.
- **0, no code:** 20 bands of 125 on 2,048 cells for two years, as the Create page makes them. If they starve, nothing after this matters.
- **1.** L05a's two parts. **2.** The page says how many of the groups asked for found room; today it asks for 30, places about 22 and says nothing.
- **3.** 4,096 cells with 30 bands of 125, all Detailed, benched through a month's end and ten wet days. Offered only if no hold passes a few seconds, with the peak memory recorded. **4.** More bands, capped by that bench.
- **5.** Living by household from the start is set by the host, with the observer's choice saved, and lands with the first start that can pass 10,000 people; before that it changes nothing.
- The Create page does not offer 50,000 people until 8,192 cells or better farming, L05b, L06, L08's query and L07 stand. By hoe about 240 people live round a hearth: roughly 4,800 on 2,048 cells, 19,000 on 4,096 and 77,000 on 8,192.

- **When:** between breadth waves. **Size:** L. **Waits for:** L05a, L05b, L06, B20.
- **Saves and wire:** Save: additive setting, one number unless landed with L06.
- **Exact or not:** Exact for present starts. The first part-day of places begun household-resolved is a declared change.
- **Files:** `kernel/crates/civ-agents/src/found.rs`, `kernel/crates/civ-agents/src/population/influence.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-sim/src/lib.rs`, `kernel/crates/civ-sim/src/focus.rs`, `kernel/crates/civ-host/src/engine.rs`, `web/src/`

During wave D or E, after B20. Save the observer's focus setting as the observer's setting, not world state, and apply it before anyone decides; the ADR-0032 amendment must say so. Let a place be household-resolved from its first minute, living the parts of the day that are left. Add a start given by a count and a size: hearths fill the map by the 3 km rule, the page says how many fit, and bands arrive over some weeks through the present wave schedule, bringing what bands bring now. Offer the 4,096-cell map only if the bench shows memory, route searches and a day within target; its searches take a slower path in the code. Do not raise the size of a band.

**Proof.** Present starts keep digests. On 2,048 cells: 20 bands of 200, some arriving later, live two years, past their carried food, with hunger and deaths recorded, and a start of 20 places reaches its first midnight in a tenth of today's CPU. On 4,096 cells: searches, memory and a day are benched first; if they pass, 80 bands live the same two years, and if not the slice still lands and says so. Loading a focused world in mid-day equals never having saved.

## L12. Larger maps, and quiet month ends

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): nothing in the Unreal observer has to be raised: its limit is on the raster it asks for, which it halves until it fits, so larger maps only look coarser there.

- **When:** after the arc. **Size:** L. **Waits for:** L05a, L11, B12.
- **Saves and wire:** Save: size limit only.
- **Exact or not:** Exact in route times. Where another equally fast route is chosen, it is stated and compared by a paired run.
- **Files:** `kernel/crates/civ-world/src/lib.rs`, `kernel/crates/civ-world/src/nav.rs`, `kernel/crates/civ-land/src/lib.rs`, `kernel/crates/civ-agents/src/population.rs`, `kernel/crates/civ-sim/src/lib.rs`, `unreal/Source/TCE/ObserverMode.cpp`

Route search tables by tile, made when touched. Landmarks for each place's own ground with a coarse graph from place to place; regions alone were tried and were slower between places. Floods, plants and the walking grid worked only where something moved. At most 24 bytes a cell for whole-map data, against 63 after loading and about 80 to 200 after a day today. A route is dropped only when ground it read has changed. Then raise the limit to 8,192 cells a side at the same 8 m, which gives about 320 hearths.

**Proof.** Equal route times on present maps in a debug check. A 4,096 map within 1.2 times a 2,048 one for the same people. Bytes a cell by structure. No hold over 1 s across a month's end at 50,000. Then 250 bands of 200 on 8,192 cells live two years within 8 GB: the first real world of 50,000.

## L15. A world already peopled

**Changed 2026-12-24** (`wave-f-prep.md`; its sceptic's verdict wins over the text below): composed, not kept as a file: growing 50,000 people by births takes more than a century of lived years, and a save of 20,000 is over 90 MB and stale at each change of the format. A lived world serves as a test fixture or a small scenario. Needs B10's seam and a two-year lived run.

- **When:** after the arc. **Size:** L. **Waits for:** L11, L12, B09, B10.
- **Saves and wire:** B10's mark, additive.
- **Exact or not:** Existing starts are unchanged. The new start is a labelled scenario.
- **Files:** `kernel/crates/civ-sim/src/equip.rs`, `kernel/crates/civ-sim/src/peopled.rs`, `kernel/crates/civ-agents/src/found.rs`, `kernel/crates/civ-content/src/start.rs`, `kernel/crates/civ-sim/src/lib.rs`, `content/later/start/`, `web/src/`

Needs the owner's yes. Comes before L13. Uses B10's scenario mark, group and pages; never the default, and every page says the world was begun with its people in place. A start gives places, people a place and what they know. Each place's people are held to what its own ground feeds with those techniques, by the kernel's own reckoning, and the page says what was cut and why. Every person is an individual with age, family, home, land, skills, stores to the next harvest and ties near home, drawn by keys of world, place and person. Houses and fields pass the ordinary checks. No past is made up and nothing is topped up afterwards. The place in view is set down first and the clock starts; the others follow over the first simulated day, lived by household from the start.

**Proof.** 200,000 people in 100 places of 2,000 live two years, past their stores, on 8,192 cells at 1x, with hunger and deaths recorded. A million in 320 places of about 3,100 lives thirty days at whatever speed it can, giving L13 its bench. Goods conserved from the first tick. The mark survives save, load and export. No such world is used as evidence that worlds grow so large.

## L13. Places lived side by side

**Changed 2026-12-25** (`wave-i-prep.md`; its sceptic's verdict wins over the text below): the census is made; nothing is to be built before L06, B08 and B12. **The order of the two ways is turned round.** First, weigh one person from each of several places at once and find their routes at once, then apply on one thread: weighing was about 70 % of a household day in the exact mode a watched world uses, and routes some 12 % more (one town of 10,000, 2026-12-05). It parts no books and needs no messages, and its preparation is wanted either way. Lending whole places comes only if that misses the gate: money, credit, knowledge, polity stores, the chronicle, ties and wear would each have to be parted and put back, and one missed fails without a sound. **The gate is seconds, not a ratio:** a million people in at most 720 s of wall time a day on 8 workers, the serial midnight in it, on an ordinary day, a review day and the day after a survey, with places of unequal size. **Now, no code:** read the shares of weighing, routes and the rest at about 3,000 people a place; under about 70 % for the first two, choose again.

- **When:** after the arc. **Size:** L. **Waits for:** L04, L06, L10, B12, L15.
- **Saves and wire:** Save: half-lived places in L06's section, additive.
- **Exact or not:** One declared, switchable change of order between places. Threads are exact.
- **Files:** `kernel/crates/civ-agents/src/population/ward.rs`, `kernel/crates/civ-land/src/ward.rs`, `kernel/crates/civ-core/src/ids.rs`, `kernel/crates/civ-agents/src/population/resolution.rs`, `kernel/crates/civ-sim/src/lib.rs`, `decisions/`

Step 1, a census of everything one place's day reads or writes in another's. Step 2, on one thread, lend a place out as a small Population and Land, live L06's day with the same code, and return it in id order, each to its own row; effects on others are messages on B12's boundary, ids come from leased blocks, shared ground is taken against an allowance. Step 3, a private thread pool, dearest first, joined at a fixed minute; the clock waits if a day is late. Step 4, a town's own reviews run in its lent day. Go or no-go after step 2: under 2 times on 8 free cores, stop. Fallback: weigh one person from each of several places at once and apply on one thread, at most about 3 times (estimated). Amend ADR-0032's rejection with the reason. If the owner says no to L15, bench on a made world never offered to players, or wait.

**Proof.** Equal digests at 1, 2, 4 and 8 workers over thirty days on three worlds. The one change of order compared by paired runs and Gate C, no row worse. Goods, money and people conserved. L15's million at 1x for a simulated month on the target PC, with the speed kept; the shared 4-core container cannot show it.

## L14. Piecewise saves, slimmer and folded records

**Changed 2026-12-25** (`wave-i-prep.md`; its sceptic's verdict wins over the text below): four small exact commits come forward, in this order. (1) The memory account counts what it leaves out: receipts' terms, flows, firms, polities, word, opinion, places, and the two search tables of `nav.rs`, 76 bytes a cell. (2) Flow counters only for goods that moved: the only one that helps people lived by household. (3) Receipts let go at the midnight after a place stops being lived in detail, after B06, LAWS1 and L05a. (4) A closed firm's flows and empty stores, after B11a, emptied on loading only when every amount is nought, with an index of open firms, as every firm ever made is searched today. Piecewise capture, parallel loading and folding wait as before. L10's list of what grows for ever must include elections.

- **Built 2026-12-25, (1) and (2)** (plan §7, "five small slices"): a holder's flows count only the goods that moved. So is (1), the true memory count: its figures for a large world are still to be read. (3) and (4) wait for B06 and B11a.

- **When:** after the arc. **Size:** L. **Waits for:** L07, L10, L13.
- **Saves and wire:** Save: one number, additive; older saves convert on loading.
- **Exact or not:** Exact for lives. Any rounding of ties is declared.
- **Files:** `kernel/crates/civ-core/src/ids.rs`, `kernel/crates/civ-sim/src/persist.rs`, `kernel/crates/civ-sim/src/persist/agents.rs`, `kernel/crates/civ-agents/src/person.rs`, `kernel/crates/civ-agents/src/ties.rs`, `kernel/crates/civ-agents/src/word.rs`, `kernel/crates/civ-agents/src/history.rs`, `kernel/crates/civ-agents/src/population/opinion.rs`, `kernel/crates/civ-agents/src/population/places.rs`, `kernel/crates/civ-agents/src/population/firm.rs`, `kernel/crates/civ-host/src/engine.rs`, `decisions/`

Capture a few milliseconds a tick, taking first any chunk about to change; pass chunks through a small queue so memory rises by tens of megabytes. Loading decodes on several threads and adds in order. Make a budget by section from a lived-in world of at least 1,000 people before any cut, then cut in its order: word, opinion, places and ties, and goods tables that hold only what is owned. Closed firms, cases, debts, fires and ended laws leave memory after the longest time any rule reads them; the long dead keep one short record each. Folding routine chronicle entries waits for the owner and an ADR-0003 amendment.

**Proof.** A capture spread over random ticks equals one made with the world stopped, in fifty trials. Fifty years live the same with folding on and off. 11 KB a person or less in memory in an aged world of places of 1,000 and more, or the figure reached with the memory a million then needs. No hold over 100 ms during a save at 100,000.

## Decisions taken

Decided by Claude under standing owner authority (2026-12-23):

- Spread the household day from 00:01 to 22:00. A resumable midnight alone frees commands but leaves the clock standing for minutes at 100,000 people, and the night alone is too short at 3x.
- Later households meet the world as it then stands, its ground included. Keeping midnight's walking grid would need a second grid in memory and more in every save. The spread day is therefore exact only on days when nothing else happens, and the causes of difference are listed in the ADR.
- The household day keeps its midnight date. Living its parts at their own hours is truer but changes the model, so it waits.
- Towns' own midnight reviews are made stoppable in L05b and spread in L06, not left until after the arc.
- Saves keep each row's place and the free places, so a loaded world goes on alike. Walking everyone in id order everywhere is simpler but would change every world.
- Decision receipts are kept only for people lived in detail or followed, brought forward from L14 to L07. They are two thirds of a save, and no rule reads them. *Corrected 2026-12-24 (L04):* one does since `9a35cb83`: someone stranded across the water reads whom they asked in the last day (`giver_across`). L07 makes that a field first.
- Lend whole settlements to workers rather than weigh many people at once. It leaves the decision code alone, which every breadth wave edits. Its cost is unknown, so L13 has a go or no-go and a fallback.
- Travel fields are trimmed, not dropped and rebuilt daily: rebuilding would cost more than the hamlets' own days (inferred).
- Hamlets before towns, and no larger founding bands. Peopled starts are labelled scenarios held to what their ground feeds.
- No map larger than 8,192 cells, and hearths stay 3 km apart. A million fits at about 3,100 people a place.
- Old history leaves memory in sealed blocks that every save also holds. Quiet settlements are not packed, because every settlement lives every day.
- No running ahead of the viewer, no cohorts, and each save file stays complete in itself.
- The dear-to-change parts come early: many-chunk saves (L03), the ownership ledger (L04), views on the wire (L08) and saved chronicle numbers (L10).
- Breadth still leads: no breadth slice waits for a scale slice. The old L05 is split into L05a and four small commits in L05b, because it fitted no gap. With only two builders free, the order is L04, L01, L03, L02.
- Kept against the reviews: the one-minute waking peaks are thousands of short events, so L02 answers between them; and piecewise saving stays in L14 unless L07 misses its target.

## Questions for the owner

**Answered on 2026-12-23,** all as recommended, except the memory a million people may use, which was
not asked and is needed only by L14. PROJECT_PLAN.md §9, "The owner's decisions on the live-scale
design".

- May places you are not looking at be lived by household from the start, in worlds of more than three settlements and about 10,000 people? It is off today, and its comparison with full detail (Gate C) does not pass. Recommended: yes, said on the Create page, with smaller worlds unchanged. Without it 50,000 cannot run steadily. L11 needs the answer.
- May a large world begin with its people already there, as a labelled scenario? You approved starts with machines in place on that footing. Without it about 64,000 people is the most that can be founded, and 200,000 would take some 81 simulated years more. Recommended: yes, never the default, with every page saying so. L15 needs the answer.
- Is it all right that people away from your view are shown living yesterday's day, with a line saying so? The place you watch is always live. Recommended: yes, because otherwise people jump when their turn comes. L06 needs the answer.
- How much memory may a million people use on your 64 GB PC, beside Unreal? Recommended: aim for 16 GB and never exceed 32. Only L14 needs the answer.
- How far back must ordinary events be readable in full? Recommended: everything important for ever, and routine moves and births as yearly counts after fifty years. Nothing is folded until you answer, so saves go on growing.
