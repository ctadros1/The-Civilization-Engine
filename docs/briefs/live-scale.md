# Brief: a live world of fifty thousand to a million people

Status: **design; built so far: L03's first part** (2026-12-23), **L03a, L04, L01, L08a, L05a but for its helper thread** (2026-12-24 and 25) **and L02** (2026-12-30; L01's full measurements still to run). It joins six studies and two designs. Code was
read at `d5317d1b` on `claude/owner-decisions-1223`. Three kinds of claim are kept apart:

- **Measured:** a recorded run. The newest are the *live probe* of 2026-12-23: a scratch program
  that drove the kernel as the host does, up to 20,000 people, on a 4-core container with a load of
  27 to 34. Its seconds are **CPU seconds of the main thread**, because wall time there ran 3 to 4
  times longer. The same day lived twice differed by up to 1.5 times.
- **Read:** seen in the code, with the place.
- **Extrapolated:** arithmetic from the above. Nothing above 20,000 people was run for this brief.

Revised the same day after two reviews; §14 says what they changed and what was kept.

Plan: §9, "Fifty thousand to a million people, lived as it is watched (2026-12-23)". Beside it:
[breadth-first.md](breadth-first.md), which still leads.

## 1. The owner's direction

"I want these simulations to eventually run with 50,000-1,000,000 people. They don't have to (and
shouldn't so the simulation can run forever theoretically) process the whole simulation before
starting the viewer. It should continuously simulate as it renders, so it only has to run fast enough
to render real time since fast forwarding events simplify the simulation and most of the time it will
be running in real time or maybe slightly sped up with speed controls."

So the measure is **a steady live run**: the clock keeps its pace at 1x and a little above, nothing
freezes, the viewer is attached from the start, and there is no end. A day may take 900 s at 1x, 300 s
at 3x and 90 s at 10x (`PROJECT_PLAN.md` §4.4). Speed at Max is no longer the main measure.

What stays fixed: every person is an individual record; the kernel owns truth; older saves load;
exact cuts keep digests; approximations are declared, switchable and tested (ADR-0011 §4); tests are
not weakened.

## 2. In short

- **The average is nearly there; the bursts are not.** At 20,000 people in ten places, nine or all of them
  lived by household, a day at 1x took 61 to 73 s of the 900, snapshots included. But 9 to 16 s of it fell in one
  uninterruptible step at midnight (measured).
- **Spread the bursts first, on one core.** That should hold 50,000 people at 1x and 3x in places of about
  2,000, and at 1x in towns of 10,000. In places of 2,000 it is fast enough for 200,000 at 1x (extrapolated).
- **Speed is not the only limit: the ground is.** The largest map planned holds about 320 places. At today's
  hoe farming that is about 64,000 people. More needs the arc's better farming.
- **Nothing in the first plan made a larger world.** Births alone take some 80 years from 64,000 to 200,000 and
  almost 200 to a million: 309 and 747 real days at 1x. So a start that is **already peopled** is now a slice
  (L15), and it needs the owner's yes.
- **A million is a goal, not a promise.** It fits at about 3,100 a place, needs places lived side by side on
  several cores, and holds 1x only if a person-day stays within about twice today's cost.
- **Sixteen slices:** four now, eight between breadth waves, four after the arc.

## 3. What is measured

| World | Work a day, CPU s | Longest single step, CPU s | Snapshot, CPU ms |
|---|---|---|---|
| 1,000, Detailed | 1.2-2.0 | 0.03-0.07, waking; 0.2 on a review day | 1.1-1.2 |
| 3,000, Detailed | 4.9-8.9 | 0.09-0.34, waking | 2.1-3.0 |
| 10,055 in one town, Detailed | 70-114 | 1.7-3.5, midnight; 2.2, waking | 8.8-11.3 |
| 10,055 in one town, by household | 16.8-25.1 | 16.7-25.0, midnight | about 10 |
| 20,000 in ten places, Detailed | 55-77 | 2.0-3.9, waking | 25-32 |
| 20,000 in ten, nine by household | 16.6-22.9 | 9.3-10.8, midnight | 31-35 |
| 20,000 in ten, all by household | 11.9-16.5 | 11.7-16.3, midnight | 33-37 |
| 783 in six places, year 3, Detailed | 3.6-5.5 | 2.1, midnight | 4.7 |

- **The clock kept its pace up to 3,000 people**, losing at most 2.3 s a day under that load. At 10,000
  and above it did not.
- **A household day costs 0.5 to 0.8 ms a person in places of 2,000** and 1.5 to 2.3 ms in a town of
  10,000. It was 90 to 99 % of its midnight.
- **A save** took 1.7 s at 10,000 and 2.7 s at 20,000, about half of it encoding, and memory rose by
  about half. Decision receipts were 246 of the 362 MB at 20,000. An older one at 100,000
  took 7.9 s of wall time (`PROJECT_PLAN.md:5636`).
- **100,000 people** in ten towns of 10,000 took 119 to 138 s a day and 2.59 GB, at Max with
  approximations that 1x to 10x switch off (`PROJECT_PLAN.md:421`, `:453`). A live day costs more.
- **Snapshots** cost two to three times the simulation in worlds lived by household, and 15 to 60 % of it in
  today's Detailed ones.
- **A town's own midnight is long too.** `polity_day` took 1.4 to 3.0 s in one town of 10,000, against 0.04 to
  0.09 s for ten places of 2,000. That rises far faster than people, so part of it is probably a repeated scan,
  or comes with the town's greater age (inferred).
- **Waking in Detailed places:** one simulated minute took 2.0 to 2.6 s in ten places of 2,000 and 2.2 s in a town of
  10,000. It is thousands of short events, the longest 45 ms, so L02 can stop between them.
- **A lived-in world costs about twice as much a person.** One village of about 150, lived six years, cost 1.1 ms
  a person-day in year 1 and 1.6 to 2.4 after, levelling from year 3. The 783 people of year 3 cost 4.6 to 7 ms,
  but much of that came just after loading. Without the first step, a landmark search and one 1.6 s `band_day` it is
  2.5 to 3 ms, against 1.2 to 2 in a young village of 1,000. All were Detailed. **Ageing has never been measured
  for household days or in a large world**, which is the largest doubt over every figure below. §9 therefore also
  gives two and four times the cost.
- **Memory of the ground.** Just after loading, two worlds differ by 63 bytes a cell. After a day's living it is
  about 80 to 200 (worked out from several runs, people and travel fields taken off).
- **One event can hold everything.** On the first day after loading that world, one person's step took
  37 s of wall time and about 1 s of main-thread CPU. It was probably the search for route landmarks
  on helper threads (inferred).

**Corrections to what was believed**

- **The world can be read from several threads at once.** `Sim`, `Population` and `Land` are `Send` and `Sync`: a
  scratch crate that demands it compiles (checked 2026-12-23).
- Household days are planned one after another, not in parallel (ADR-0032, amendment of 2026-12-04).
- Living by household away from the view is **off** in every new or loaded world until the observer
  turns it on (`civ-sim/src/lib.rs`, `focus_policy: None`). Large worlds today are all Detailed.
- The 4 GB budget was met in worlds of ten settlements. Many hamlets are another matter (§4).

## 4. What breaks first

| | 50,000 | 200,000 | 1,000,000 |
|---|---|---|---|
| **Household midnight, one step** | 25-40 s in places of 2,000; 75-115 s in towns of 10,000 | 100-160 s; 300-460 s | 500-800 s; 1,500-2,300 s |
| **Towns' own midnight** | under 1 s in places of 2,000; 7-15 s in towns of 10,000 | 30-60 s in towns of 10,000 | - |
| **Snapshot of everyone** | 0.13 s each, 185 s of a 1x day | about 1.5 s each: slower than the clock's minute | about 30 s each; near the 64 MiB frame limit |
| **Autosave, clock stopped** | 7-8 s | 27-33 s | 135-165 s |
| **One save section over 1 GiB** | history after some 37 years | receipts at some 85,000 Detailed people; ties near 280,000 | at once |
| **Ground** | hoe farming needs a map 40-66 km a side; the most offered is 16.4, the generator's limit 32.8 | the same, four times over | 180-235 km a side |
| **Founding** | 30 groups of 125 at most: 3,750 people | no start makes it | no start makes it |
| **Memory** | 10 GB of travel fields for 250 hamlets on 8,192 cells, and 5-13 GB of ground | the ground, and about 11 GB if all Detailed | the ground, and 25-31 GB |

All extrapolated, in CPU seconds; people in Detailed places cost more. Why each happens (read):

- **The midnight.** `Sim::advance_minutes` lives every household-resolved place inside one daily
  callback. The host answers nothing until it returns, credits at most 250 ms a tick
  (`civ-host/src/engine.rs`, `MAX_STEP`) and never catches up. No viewer is told.
- **The snapshot.** It lists every person, and for each settlement scans every household twice
  (`civ-sim/src/frames/people.rs:195`). `GetBuildings` returns every part of every building and looks
  through all plots twice for each (`frames/buildings.rs`).
- **The save.** All of it runs on the engine thread. Each section is one chunk; the limit is checked
  only **after** the file is published (`persist.rs`, `save`), and a failed autosave is not pruned.
  Mended 2026-12-24 (L03a): both are now checked before a file has a save's name.
- **The ground.** Hearths stand 3 km apart and one feeds about 150 to 270 people. The bench worlds of
  10,000 a town live on carried food and would starve after some 18 months. **They are engine tests, not
  worlds.** From 3,750 people, births alone reach 50,000 in about 185 years.
- **Travel fields.** Each place keeps its walking times over a box sized by two hours' walk at top
  speed (`civ-world/src/nav.rs`, `travel_field`): up to 52 MB on a large map, 16 MB on today's.
- **Forever.** Uncapped records add about 1.1 to 1.8 KB a person-year (sizes measured in small worlds). In the one
  village measured year by year, the polity section grew 119 to 208 KB a year and the chronicle 54 to 94. No law is
  ever removed, and each keeps the stance of everyone who took part (read). A chronicle entry's number is its place in
  the list (`population.rs`, `chronicle_push`), so it cannot be trimmed today.

## 5. The design

1. **A clock that can stop.** The kernel can return to the host between two events, and between two
   households at midnight. The order of work is the same, so lives are the same. The host pays back a
   small debt of time and says the speed really kept.
2. **The household day spread over the day.** Each household away from the view is lived at its own fixed
   minute between 00:01 and 22:00, dated to its midnight as now. The minute depends on saved state only,
   never on speed, load or the view.
3. **One unit for everything: the settlement.** Daily work, household days, save chunks, later the work
   of a core, are all cut by settlement.
4. **Saves in many chunks**, written away from the engine thread, later captured a piece at a time.
5. **The viewer gets what it looks at:** people and buildings in view, counts elsewhere, anyone by name.
6. **History leaves memory.** Recent years stay; older entries go to sealed chunks read on demand.
7. **Side by side, later.** A place is lent to a worker as a small world of its own, lives its day with
   the same code, and is taken back at a fixed minute, in id order.
8. **Many hamlets, not a few towns.** They can feed themselves and cost less a person.

**How exact the spread day is.** Today every household lives its day at one midnight, before anything else of that day
happens. Spread out, the day's other events fall between them. The causes found by reading, and what is done:

| Cause | Where | What L06 does |
|---|---|---|
| The month's path survey and the year's wealth record run after the household days | `civ-sim/src/lib.rs`, `advance_minutes` | First commit: household days last. **Declared order** |
| The change of mode, the holds and the queued events follow them today | same, 2195-2207 | They move with them, in today's order |
| Every live event but a stale step ends by paying for common work | `population.rs`, `on_event`; `mint.rs`, `pay_for_work_given` | Hours given in a household day are paid when that day's queue is empty |
| Each walk leaves a stale step in the schedule, drawing from the one tie-break stream | `scheduler.rs` | Nothing is scheduled for someone parked. **Declared once** |
| Gas and current lit in the evening | `population.rs:5724`; `wires.rs`, `wire_evening` | Light lit since midnight does not count, as today |
| Gas and current paid for, fuel burnt, trains unloaded, telegrams, gates, bands, fires | `gas.rs`, `wires.rs`, `trains.rs` | Later households meet the world as it then stands. **Declared** |
| The walking grid changes with a crossing, gate or flood | `civ-sim/src/lib.rs`, `refresh_nav` | They walk the present grid. **Declared** |
| A Detailed neighbour settles a waiting person's needs early | `settle` | Dealings with someone not yet lived do not settle them |

So it should be **exact on a day when nothing else happens, and it is a declared, switchable change of order on any
other.**

## 6. The slices, in order

Sizes as in the breadth brief. Save and wire numbers are taken at landing, one such slice at a time, in
the same queue as the breadth slices. L05 of the first plan is now L05a and L05b; L15 is new and comes
before L13.

| When | Slice | Size | Waits for | Exact? | What it gives |
|---|---|---|---|---|---|
| Built 2026-12-24 | **L01** A live bench; snapshots without repeated work | M | - | yes | True figures; a third or more off snapshots |
| Built 2026-12-30 | **L02** A clock that can stop, and says its pace | M | L01 | yes | No freeze at waking; an honest speed |
| Now, in turn with B18 | **L03** Saves in many chunks, checked first | M | - | yes; mends a fault | No wall at 1 GiB; a loaded world goes on alike |
| Built 2026-12-24 | **L04** Who owns what | M | - | yes | New state is sorted as it is added |
| Built 2026-12-25, its helper thread to come after B06 | **L05a** Less ground kept | M | L01, B18 | yes | Hamlets fit in memory |
| Small commits, from the gap after wave A | **L05b** Midnight in steps | L | L01, L04, B03 | yes | No world scans; towns' reviews can stop |
| During wave C, landed before D | **L06** The household day, spread | L | L02, L03, L05b, B05, B06 | declared order | **The midnight stall goes** |
| During wave C | **L07** Saves written off the engine thread | M | L03 | yes | A save's pause falls from seconds to about one |
| Kernel in wave B, the rest after B06 | **L08** The viewer gets what it looks at | L | L01, L02, B04, B06 | yes | Publishing no longer grows with the world |
| During wave D | **L09** Buildings and fields by tile | M | L08, B21 | yes | Large towns can be opened |
| Gap after wave C | **L10** History that need not stay in memory | L | L03, L07 | lives exact | Long worlds stay bounded |
| During wave D or E | **L11** Large worlds start right; many bands | L | L05a, L05b, L06, B20 | present starts exact | The first large worlds that feed themselves |
| After the arc | **L12** Larger maps, quiet month ends | L | L05a, L11, B12 | mostly | Ground for 320 places |
| After the arc | **L15** A world already peopled | L | L11, L12, B09, B10 | new start only | **200,000 to a million people at all** |
| After the arc | **L13** Places lived side by side | L | L04, L06, L10, B12, L15 | declared, once | 1x at a million, if the budget is kept |
| After the arc | **L14** Piecewise saves, slimmer and folded records | L | L07, L10, L13 | lives exact | Steady saving; memory for a million |

**Dear to change later, so early:** L03 (each new save section adds to it), L04 and the rules of §8
(each new system adds state), L08's idea of a view (each new page would ask for the whole world), and
L10's numbering before waves E and F add records. L01 is early because it judges the rest; L02 because
it is exact and helps every world at once. If only two builders are free, the order is L04, L01, L03,
L02.

**Shared files. No breadth slice waits for a scale slice.**

- **L05b** is four commits of a few files each, so that none needs a whole gap. Each is agreed with the wave's owner
  of its files. One that misses its gap goes to the next.
- **L06** touches `resolution.rs`, which B05 and B06 list in wave B and B12 owns in wave D; it lands between them.
  In wave C it needs one call in files of B08 (`market.rs`, `population.rs`) and B19 (`knowledge.rs`), because L05b
  has already changed the shape there. **If B12 comes first,** L06 is rebuilt on B12's file and lands after it; L11
  then slips by a wave, and nothing else does.
- **L08** starts in new files in the kernel and host. Its change to the day block (`resolution.rs`), its wire number
  and its web part (which B04, B06 and B21 also edit) land after B06 and before B21.
- **L09** follows B21, which owns `frames/buildings.rs` in wave C. **L10** goes before B09 takes `population.rs`.

### L01. A live bench, and snapshots without repeated work (built 2026-12-24)

- `civ-sim/examples/bench_live.rs`, from the probe in the session scratchpad
  (`live-measure/live_probe.rs.txt`, `probe.patch`): 50 ms ticks, steps of at most 250 ms, virtual
  waiting. It reports the longest holds and their cause, time lost, midnight by system **with `polity_day` and
  `band_day` split into their parts**, publish CPU and bytes, save split into encode, compress, write and verify,
  and **memory by structure, with bytes a cell** on maps of 768, 2,048 and 4,096.
- Workloads: 10 places of 2,000; 5 of 10,000; 80 hamlets of 200 (a 4,096 map made for the bench); a lived-in save of
  year 3 or later. Each at 1x, 3x and 10x with one place Detailed, a month's end included.
- **Ageing:** the lived-in world is run for at least ten days after loading, once Detailed and once by household. Time
  after loading is given apart from the steady cost.
- **Vocabulary:** one run with a made-up pack that doubles goods and recipes, to see how cost follows content.
- Snapshots, same bytes: `settlement_briefs` reads the kept settlement index in place of two scans; words
  that change once a day are made once a day. The knowledge, market and wealth numbers are hashed at most
  once a simulated hour, **and at once after any observer command, a load or a pause**, because a page refetches only
  when its number changes (`web/src/main.ts:747, 890, 1112`) and a paused world has no next hour.
- **Proof.** Digests equal with timers on and off. Briefs byte-equal to the old scan's. A technique taught while
  paused shows on the knowledge page. At 20,000 people a publish costs 20 ms or less. The bench runs alone on the
  machine.
- **As built:** the bench is `civ-host/examples/bench_live.rs`, because it makes the host's own snapshots. The kernel
  reads no clock: it names its steps as they end (`civ_core::laps`) to a listener, which only the bench gives it.
- **The full measurements, still to run**, alone on a quiet machine, each three times (its spread is the answer to
  *how sure*). Build once: `cargo build --release -p civ-host --example bench_live`; below, `live` is
  `target/release/examples/bench_live`. Times and memory are extrapolated from small runs on a loaded container.
  It autosaves as the host does and keeps the last five in the temporary directory: 0.5 GB of disk at 20,000
  people, by extrapolation 1.2 GB at 50,000. Set `TMPDIR` to a real disk, so that a save is synced as a host's is.

| Command | Time | Memory at most |
|---|---|---|
| `live --workload places --save-to W/places` | 10-15 min | 2.5 GB |
| `live --workload towns --save-to W/towns` | 45-75 min | 6 GB |
| `live --workload hamlets --save-to W/hamlets` | 12-20 min | 7 GB |
| `live --workload aged --load W/aged/g0000000001-manual.tcesave --detailed all` | 3-6 min | 4 GB |
| the same with `--detailed none` | 3-6 min | 4 GB |
| `live --workload vocabulary`, then with `--double-content` | 1-2 min each | 0.5 GB |
| `live --workload ground --size 768`, then `2048`, then `4096` | 1, 1 and 5 min | 0.2, 0.9 and 1.5 GB |

  The aged world is made once, in 30 to 60 min and 4 GB:
  `live --workload hamlets --groups 6 --people 130 --size 2048 --month-end no --settle 760 --speeds 1 --save-to W/aged`.
  The second and third runs of `places`, `towns` and `hamlets` can begin from what the first saved, just before the
  days it measured, and are a few minutes each: `live --workload aged --load W/places/g0000000001-manual.tcesave
  --speeds 1,3,10 --days 1 --detailed one`.

### L02. A clock that can stop between events, and says its pace

**Built (2026-12-30);** what it reads and what is left: [live-scale-slices.md](live-scale-slices.md), L02, "As built".

- `civ-core/src/scheduler.rs`: an advance that asks a `stop` check after each event and returns with the
  rest still queued. The count that catches an endless loop within one instant must carry over between
  calls, or it would never fire.
- `Sim` reports the minutes really lived. The month's and year's work are steps of a kept list, so the
  check is asked between them. Saves and changes to the world wait for the list's end; questions are
  answered at any stop.
- `civ-host/src/engine.rs`: 40 ms of work a tick, then every waiting message. Owed time is kept up to 30 s
  and repaid at no more than 1.25 times the chosen speed; a pause or a new speed clears it.
- `civ-host/src/server.rs`: a connection tells the engine it has come or gone. Nothing is published while nobody is
  connected, and a newcomer's first snapshot is made after they come, never the one kept from before.
- After B04's wire change: the achieved speed, seconds owed and a plain word (keeping pace, catching up,
  behind) on the clock, shown by the web.
- **What it does not cure:** the household midnight and a town's reviews (L05b, L06), and a single long event such
  as a landmark search (L05a).
- **Proof.** Thirty days cut at random stops equal thirty uncut, in every mode. A pause sent while 10,000
  people wake is answered within 250 ms. A made-up slow world shows its true speed within 5 %. A page opened after
  an hour unwatched shows the present minute.

### L03. Saves in many chunks, checked before they are published

- **First, a fault shown and mended (built 2026-12-23, save schema 234).** Saves write people and households in id
  order, and loading filled the tables in that order (`persist/agents.rs`, `sorted_people`, `encode_people`). In a
  running world a freed row is reused first (`civ-core/src/ids.rs`, `insert`), and households are lived in row order
  (`households_in`). So after a household had gone and another come, a loaded world lived in another order than one
  never saved. Run on a village of 66: household-resolved it differed at the first midnight, Accelerated on day 54,
  Detailed on day 61, which is why tests of 5 to 40 days passed (plan §9, "A loaded world goes on alike").
- **The mend:** the `rows` section keeps who stands in each row, the free rows in order and the order markets opened
  in, and loading puts them back. A running world's life does not change; a loaded one goes on alike for a year each
  way (`civ-sim/tests/going_on_alike.rs`). Older saves load as before. *Not chosen:* walking everyone in id order
  everywhere, which changes every world; and a place in each person's record, which would change those sections'
  bytes for nothing the section of its own does not give.
- One shared helper writes a section as chunks of 1 to 16 MiB and reads one or more. Because `rows` says where
  everyone stands, any split is safe. The first split is runs of that order; by settlement can follow without another format.
- Sizes are checked before publishing, and a file is checked before it takes a save's name (built 2026-12-24, L03a),
  so a failed save leaves nothing to delete or prune. The chunks are not built.
- People, households, ties, receipts, opinion, places and history first. Older saves are the one-chunk
  case.
- **Proof.** The fault's test passes. One world saved as 1, 7 and many chunks loads to equal digests and lives on
  equally for thirty days. With a small test limit, an over-size section is refused before anything is on disk, and
  ten failed autosaves leave no files. Every kept old save loads.
- **Save:** one number.

### L04. Who owns what (built 2026-12-24)

- Functions that name every field with no `..`, giving each a class: owned by a place, household or person; read by
  all; a message between places; a count; or derived. They cover `Population`, `Land` **and the types that hold most
  state and will grow most**: `Sim`, `Person`, `Household`, `Settlement`, `Building`, `Field`, `Firm`, `Polity`,
  `Law`, `Market`. A new field in any of these does not compile until it is classed. A test prints the ledger and
  **lists the nested types not covered**, so the claim stays honest. In new files, one line in each module.
- **Proof.** Digests equal; a dummy field in `Population` and one in `Firm` each break the build, shown once and
  removed.

### L05a. Less ground kept

**Built 2026-12-25, all but the helper thread, and otherwise than below** (PROJECT_PLAN.md §7, "slice
L05a"): landmarks are laid on the fastest ground there can be, so no flood lays them again; a cut-off place
is known by a fill from both ends; a travel field is cut to its box, 9.2 MB a place in the year-3 world.
Row spans and the hunt's copy are not built.

- `civ-world/src/nav.rs` and `civ-land/src/lib.rs` only, which no slice of wave B owns.
- **Landmarks** are built while a world loads, on the loading thread, and after a survey on a helper
  thread; the first search that needs them waits, so the result is the same.
- **Travel fields:** cut to the box reached. That alone leaves up to some 33 MB a hamlet on a large map
  (arithmetic), so the list of cells by nearness is also held as row spans and sorted when asked.
  Rebuilding fields each day to save memory is **not** planned: a search over millions of cells for every
  hamlet every day would cost more than its household days (inferred). Times in two bytes would halve it
  again; that rounds, so it is a declared step taken only if the bench asks.
- Hunting copies the whole map's stock at each hunt (`civ-land/src/lib.rs:1948`): copy the block touched.
- **Proof.** Every digest equal over 60 days on a village, ten settlements and a lived-in save. Travel fields at
  most 10 MB a place, or the shortfall recorded. No single event over 250 ms of CPU on the first day after loading.

### L05b. Midnight in steps, a settlement at a time

Four exact commits, each landed alone:

1. **The household day's helpers.** `resolving` is one flag for the whole world, and two lists (`crew_held`,
   `alongside`) are taken whole (`firm.rs:393, 541`, `knowledge.rs:157, 621-704`). The flag becomes a value handed in,
   and both lists are keyed by settlement. In the gap after wave A, before B06 and B17 edit those files.
2. **Reviews that can stop.** `polity_day` becomes a list of its own parts for each polity, and `band_day` one person
   at a time; L02's check is asked between them. Then mend what is exact. One cause is already seen: every person due
   a look at raiding walks every household of the places they know (`war.rs`, `prospect`). `population/polity.rs` and
   `war.rs` are free until wave E.
3. **`population/day_steps.rs`:** `on_day` becomes a list of steps, each for the world or for one settlement, in
   today's order.
4. **Scans become kept indexes**, each with a debug check against the scan: harvest in, food days, opinion, land
   review, field and building by id, firms by place, children. The market's part is agreed with B05's owner.

- **Proof.** Every digest equal over 60 days on a village, ten settlements, a town of 10,000 and a lived-in save. On
  80 hamlets, the midnight outside household days grows no faster than people. In a town of 10,000 no part of
  `polity_day` holds the thread over 250 ms; the parts over 50 ms are listed for L06.

### L06. The household day, spread

- **First commit:** household days last at their midnight, after the month's and year's work, with the holds, the
  queued events and the change of mode that follow them today, in the same order. Walks by someone parked schedule
  nothing. Declared; the rest is compared against it.
- Split `live_household_days` into begin a place, live one household, close a place. The day's households are listed
  at midnight, in today's order. One with `c` members before it, of `N`, is due at minute `1 + floor(c x 1320 / N)`. A
  household is lived whole and dated to its midnight; an event it makes for a time already past is moved
  up to now, not lost. One that has gone since midnight is passed over. All is done by 22:00.
- **The reviews L05b lists** take a place in the same queue, before their settlement's households. Declared, on the
  same switch.
- Every cause of difference in §5 is handled as its row says.
- **The chronicle** stays in time order: an entry made by a household day carries the minute it is added.
- **Saved:** the day, the list of households not yet lived with their minutes, hours of common work still to be paid,
  and what each half-lived settlement holds (company, crews, learning). A place already lived today stays at rest
  until midnight after loading. Today, a save loaded in mid-day would live part of the day twice.
- **Shown:** people away from the view are shown the day they lived yesterday, and their page says so.
  Otherwise they would jump when their turn came. The place in focus is Detailed and never behind.
- The whole-midnight way stays as a switch, for comparison. One new ADR (its number at landing) amends
  ADR-0032 §2 to §4 and carries the table of §5.
- **Proof.** (1) All places by household, in a world with no works, bands or floods: digests at each midnight equal
  with the switch on and off for forty days, a month's end among them, chronicle times compared by day. (2) A world
  with gas, current, trains, a gate and a crossing: each day that differs is put down to a row of the table, or the
  row is added; goods, money and people conserved. (3) One place Detailed: a paired five-year run, by row. (4) Gate C
  no worse on any row. (5) A save at a random minute lives on as if never made, **also with a crossing opened and a
  flood risen earlier that day**. (6) A mode changed on the first of a month. (7) At 50,000 people in places of 2,000
  no hold over 250 ms on an ordinary day; five towns of 10,000 reported beside it.
- **Save:** one number, additive.

### L07. Saves written off the engine thread

- `persist::save` splits into a capture on the engine thread and one worker that compresses, writes, syncs,
  verifies and prunes. The dirty flag becomes a revision number. The last good save moves on only after
  verification.
- The capture is the encoding, and encoding alone would still stop the clock about 3.5 to 4 s at 50,000 people
  (extrapolated from 1.35 s at 20,000 and 0.82 s at 10,000). Three cuts, all in this slice:
  - **Receipts kept only for people in Detailed places and those followed.** A household day writes none, so what
    others hold is left over from their last Detailed day. No rule reads a receipt (read). That is 68 % of the bytes.
    *Corrected 2026-12-24 (L04):* since `9a35cb83` one rule does: someone stranded across the water does not ask again
    whom their own receipts say they asked in the last day (`giver_across`). L07 makes that a field first.
    Their page says why there are none.
  - **Terrain encoded once** and kept.
  - **Chunks encoded side by side.** The world can be shared for reading (checked), and L03 cuts the large sections.
- Expected pause at 50,000 (extrapolated from bytes): 0.8 s on one core and 0.3 s on four in a young world; 2 to 5 s
  and 0.6 to 1.6 s in a lived-in one.
- Autosaves are at least 5 minutes apart and at least 20 times the capture. The monthly one, which now falls on the
  busiest midnight (`engine.rs:1305`), waits until no time is owed, at most three days. The time since the last good
  save is shown.
- **Proof.** Byte-equal to the old way but for ids, times and the receipts named. Exit, a kill and a change during a
  write each lose nothing already saved. At 20,000 people the clock waits 0.5 s or less on an idle 4-core machine.
  The pause is given on one core as well.

### L08. The viewer gets what it looks at

**L08a is built (2026-12-24), in the web alone:** the grid, the cut to the view and the batched sprites below. The rest
is changed as `wave-d-prep.md` says and not built: the snapshot still sends everybody.

- Each connection sends its rectangle, detail and followed people. The snapshot keeps the clock, totals and
  settlements with their people counted. People in view come on the Delta frame, which exists and is unused, with
  entered, left and died told apart. ADR-0028 §5 decided this and it was put off.
- **No frame of the whole world is made.** The engine keeps, for each settlement, its box on the map and its count,
  and a list of people on the way between places. For a publish it visits only settlements whose box meets some open
  view, copies out a small plain row for each person there, and hands the rows over. Each connection's own task cuts
  and encodes its part. Elsewhere the viewer gets a count by settlement, and by tile inside places in view.
- A click asks the engine, which after L02 answers within its 40 ms of work.
- The knowledge, market and wealth numbers are worked out only for a page that is open, by settlement.
- A day's block gains when they set off, when they arrive, and between which cells, so people away from the
  focus walk and do not jump. Never saved or read by the simulation.
- The web draws only what is in view, as batched sprites, groups with a grid, and takes the chronicle a
  page at a time. Above 10,000 in view it shows **a sample of real people with the true count stated**. A
  client that sends no view gets everyone up to 5,000 people, and a labelled sample beyond.
- **Proof.** People sent equal the full list inside the view, and counts elsewhere add up to the living. A publish
  costs the engine 4 ms or less with 10,000 people in view, **measured with 20,000 real people and with a made-up
  world of a million rows in 320 places**, where it may differ by no more than 1 ms. A view of 10,000 is under 1 MB.
  World digests equal. Frame times at 1,000, 5,000 and 10,000 in view are recorded.
- **Wire:** additive.

### L09. Buildings and fields by tile

- First, plots found by id, with the same bytes out. Then tile and detail as arguments: outline, height and
  state when far; parts when near; words on the building's own page. A revision a tile, raised where
  something changes. Fields and worn paths the same way. The old whole-world answer stays for small worlds
  and older clients.
- **Proof.** All tiles together equal the whole answer. One wall raised changes one tile's number. A tile
  costs the same in a world of 1,000 and of 10,000.
- **Wire:** additive.

### L10. History that need not stay in memory

- **A saved counter** numbers entries, in place of the list's length (`population.rs:2813`, checked at 2727).
- **What rules search the chronicle for becomes fields**, filled from older saves on loading: first sowing, roof and
  trail; lean years and lean of late (`polity.rs:2041, 2090`); a stay told lately (`giving_up.rs:390`).
- **One reader for all.** An iterator over old and recent entries replaces the list everywhere it is read whole: the
  host's `report.rs`, `dashboard.rs`, `economy.rs`, `neighbours.rs`, `smoke.rs`, `commands.rs`, and `civ-sim`'s
  `skip.rs`, `frames/order.rs`, `frames/people.rs`, `frames/incidents/quake.rs` (which uses the number as a place in
  the list) and `population/residence.rs`. The list itself becomes private, so a missed reader does not compile.
- **Where old entries live.** The last two years stay open in memory. Older ones go into sealed, compressed blocks that
  never change. Up to 64 MB of blocks stay in memory; beyond that they go to a working file in the world's folder.
  **Every save holds every block**, so a file copied alone is whole, pruning loses nothing, and loading an older save
  brings its own history. The working file is thrown away and made again from the save at each load, so a crash loses
  only what was not saved.
- **The polity section**, the fastest-growing one measured. A decided law keeps its text and result for good. Who
  stood where moves to a sealed block once the longest time any rule reads it has passed (`vote_memory_days`,
  `remember_days` and the review period are the ones seen; the slice lists them all).
- Price gaps between places are kept only for pairs that traded or hold reports of each other, for 240
  months. Nothing else is dropped. Folding is L14's and waits for the owner.
- **Proof.** Twenty years live the same with and without it. Every old page and report reads the same. **Growth from
  year 10 to year 20 is given for total memory and for every save section**, for the same number of people; none grows
  but sealed blocks and those listed with their reason and rate. A kill, a branch from an older save and a save copied
  alone each keep their history.
- **Save:** one number.

### L11. Large worlds start right, and many bands

- The observer's focus setting is saved as the observer's setting and applied before anyone decides.
  ADR-0032 forbids saving a *resolution* as world state, so the amendment must say plainly that this is
  not one.
- A place may be household-resolved from its first minute, living the parts of the day that are left. The
  first part-day at 50,000 people took 636 s all Detailed (`PROJECT_PLAN.md:18782`).
- A start given by **a count and a size**. Hearths fill the map by the 3 km rule, and the page says how many
  fit before founding. Bands arrive over some weeks through the wave schedule that exists, so the viewer
  opens at once. They bring what bands bring now, so the owner's rule of 2026-12-10 on starts holds.
- Today's 2,048-cell map took 22 groups of the 30 asked for (measured). The 4,096 one, about 80, is offered only if the
  bench shows memory and a day within target: its searches take another, slower way through the code
  (`nav.rs:561`), and one set of landmarks there would take about 1.1 GB (arithmetic).
- **Proof.** Present starts keep digests. **On 2,048 cells:** 20 bands of 200, some arriving later, live two years, past
  their carried food, with hunger and deaths recorded; a start of 20 places reaches its first midnight in a tenth of
  today's CPU. **On 4,096,** route searches, memory and a day are benched first; if they pass, 80 bands live the same
  two years. If not, the slice still lands and says so.

### L12. Larger maps, and quiet month ends

- Search tables by tile, made when touched. Landmarks for each place's own ground, with a coarse graph from
  place to place; regions alone were tried and were slower between places. Floods, plants and the walking
  grid worked only where something moved. Then 8,192 cells a side, 65.5 km, at the same 8 m.
- **At most 24 bytes a cell** for what covers the whole map, against 63 after loading and 80 to 200 after a day today.
  8,192 cells a side is 67 million cells: 1.6 GB at 24 bytes, 4.2 at 63, and up to 13 at 200.
- A route is dropped only when ground it read has changed, not when anything anywhere did. After a survey,
  routes are dear for four or five days: 12.5 s a day against 6.7 at 10,000 (`PROJECT_PLAN.md:18940`).
- **Proof.** Equal route times on present maps. A 4,096 map within 1.2 times a 2,048 one for the same people.
  Bytes a cell by structure. Then **250 bands of 200 on 8,192 cells for two years: the first real world of 50,000**,
  within 8 GB.

### L15. A world already peopled

- **Waits for the owner's yes** (§13, question 2). It uses B10's scenario mark, group and pages, and says on every page
  that the world was begun with its people in place.
- A start gives places, people a place, and what they know. Each place's people are **held to what its own ground
  feeds** with those techniques, by the kernel's own reckoning of a harvest; the page says what was cut and why.
- Every person is an individual: age, family, home, land, skills, stores to the next harvest and ties near home, drawn
  by keys of world, place and person. Houses and fields pass the ordinary checks. **No past is made up:** the chronicle
  begins that day, and nothing is topped up after it.
- The place in view is set down first and the clock starts. The others follow over the first simulated day, each lived
  by household from the start (L11).
- **Proof.** 200,000 people in 100 places of 2,000 live two years, past their stores, on 8,192 cells, with hunger and
  deaths recorded, at 1x. A million in 320 places of about 3,100 lives thirty days at whatever speed it can, giving L13
  its bench. Goods conserved from the first tick. The mark survives save, load and export. No such world is used as
  evidence that worlds grow so large.
- **Save and wire:** B10's mark, additive.

### L13. Places lived side by side

1. *Census.* Record, by call site, everything one place's day reads or writes in another's. Known: takings
   from homes seen elsewhere, shared water, trodden ground, shared gathering ground, numbers handed out,
   firms walked at a purchase. The list is not complete.
2. *Lending on one thread.* A place's people, stores and land become a small `Population` and `Land`, live
   L06's day with the same code, and return in id order, each to its own row. Effects on other places are messages, on
   B12's boundary. Ids come from blocks leased at midnight. Shared ground is taken against an allowance.
3. *Threads.* A private pool, the dearest place first, joined at a fixed minute. If a day is late the clock
   waits; wall time never changes a result.
4. *A town's own reviews* run in its lent day.

- **Go or no-go after step 2:** the lending cost, and the speed on 8 free cores. Under 2 times, stop. The
  fallback is to split weighing from doing, weigh one person from each of several places at once, and apply
  on one thread: at most about 3 times (estimated), with no lending.
- ADR-0032 refused this when household days were some 140 times too slow and cores could not close the gap.
  The gap is now a few times. The amendment records the reversal.
- **Proof.** Equal digests at 1, 2, 4 and 8 workers. The one change of order compared by paired runs and
  Gate C. Goods, money and people conserved. L15's million at 1x for a simulated month on the target PC, with the
  speed kept. It cannot be shown on the shared 4-core container. **If the owner says no to L15,** L13 is benched on a made
  world that is never offered to players, or waits.

### L14. Piecewise saves, slimmer and folded records

- Capture a few milliseconds a tick; a chunk about to change is taken first. Chunks go to the writer
  through a small queue, so memory rises by tens of megabytes. Loading decodes chunks on several threads
  and adds them in order.
- **A budget by section**, taken from a lived-in world of at least 1,000 people, comes before any cut. Today's sizes a
  person, without receipts: 3.5 KB in young places of 2,000 (ground taken off), about 9.5 in the world of 783, and 27 in
  the village of 166, where `word` alone is 8, polities 5.5 and ties 4. Some of that is a cost a settlement, not a person.
- Cuts, in the order the budget gives: `word`, opinion, places and ties; goods tables that hold only what is owned.
- Closed firms, cases, debts, fires and ended laws leave memory after the longest time any rule reads them.
  The long dead keep one short record each. Folding routine entries needs the owner's word and an amendment
  to ADR-0003.
- **Proof.** A capture spread over random ticks equals one made with the world stopped, fifty times. Fifty
  years live the same with folding on and off. **Eleven KB a person or less in memory** in an aged world of places of
  1,000 and more, which is what 16 GB for a million allows; or the figure reached, with the memory a million then needs.

**After these, not sliced:** the Unreal client on the view and tiles, on the Windows PC; a repeated day for
households out of view at 3x and above, if 3x at a million is wanted; districts inside one great city.
**Small and at any time:** Unreal asks for all missing trips at once and the host refuses more than 256.

## 7. Targets

A *hold* is a stretch in which the engine thread answers nothing. *Behind* is time owed by the clock. Each target
names the kind of world it is for; towns of 10,000 are harder than places of 2,000.

- **Holds, after L06:** a request answered within 50 ms at the 99th percentile and 250 ms at worst at 50,000 people in
  places of about 2,000, a save apart. A town of 10,000: 250 ms at worst once L05b's list is spread.
- **Holds from a save, after L07:** at 50,000 and four free cores, 0.5 s in a young world and 1.5 s in a lived-in
  one. Under 100 ms a tick after L14.
- **Clock at 1x:** never more than 2 s behind on an ordinary day in places of 2,000, 10 s with a town of 10,000 in
  view, 30 s at a month's end. The achieved speed always shown.
- **Midnight outside household days:** its own row in every bench. At most 1 s of CPU at 50,000 in places of 2,000.
- **Engine thread:** at 1x with 50,000 people, busy at most a quarter of the time in places of 2,000, and a third with
  towns of 10,000.
- **Publish, after L08:** at most 4 ms of the engine's time with 10,000 people in view, whatever the world's size up
  to 320 places.
- **Saves:** no chunk over 64 MiB decoded; no failed file left behind.
- **Memory** is ground, places and people, a save included:

| World | Ground | Travel fields | People | Target |
|---|---|---|---|---|
| 50,000 on 2,048 cells (bench towns) | 0.3-0.8 GB, as today | under 0.1 | 1.3 at 26 KB | **4 GB** |
| 50,000 in 250 bands on 8,192 cells (L12) | 1.6 at 24 bytes | 2.5 | 1.3 | **8 GB** |
| 200,000 in 100 places on 8,192 (L15) | 1.6 | 1.0 | 5.2 | **12 GB** |
| 1,000,000 in 320 places on 8,192 (L14) | 1.6 | 3.2 | 11 at 11 KB; 26 at today's | **16 GB aimed at, 32 the limit** |

- **Forever:** in a thirty-year world of 150 people, total memory after year 5 grows no faster than the stated
  bounds, and a midnight in year 30 takes at most 1.3 times year 5's for the same number of people.
- **A person-day:** at most 2 ms at the arc's end, aged, by household, in places of 3,000 (§8, rule 13).

## 8. Rules for new work, from now

The breadth slices follow these at once. They cost little now and much later.

1. Daily, monthly and yearly work is a function of one settlement. World-wide work gives its reason.
2. Nothing scans every household, field, building, firm, person or chronicle entry for each household, place
   or lookup. Links between places go by nearness, trade or reports, never all pairs.
3. An effect on another settlement is a message, taken up at a boundary in id order. This binds B12 most.
4. New state belongs to a person, household or settlement, and is classed in L04's ledger.
5. No record is numbered by a list's length. Use a permanent id or a saved counter.
6. Every new record states its bound or how it folds, and a test holds it. A fact a rule needs is a field.
7. A household-resolved day uses the day it is given, never the hour of the clock.
8. Nothing in the world depends on speed, wall time, threads or what is looked at, but for the focus setting.
   Draws are keyed by person, place and day.
9. No new query returns a whole world, no snapshot gains a list of everyone, and nothing new is hashed over
   the world at each snapshot.
10. No new table over every map cell. What a person does not own, know or want costs them nothing.
11. New save sections use L03's helper once it lands.
12. No piece of work longer than 50 ms at 10,000 people unless it can stop and go on. Each slice reports its
    cost a person-day **at 1x**.
13. **The arc has a budget.** At its end, an aged person lived by household in a place of 3,000 costs at most 2 ms a
    day on the bench. Today's young figure is 0.65 to 1.05 (interpolated). Over it, something is made cheaper before
    more is added.

## 9. Honest reach

*Steady* means the clock keeps pace with no hold over a quarter of a second outside a save. **All of this but the
first row of the last table is extrapolated** from young worlds of 10,000 to 20,000. Speed, ground and a way to
begin are three separate limits, and a world needs all three.

**How many people fit.** Hearths stand 3 km apart: 22 of 30 found room on 2,048 cells (measured), so 20 is used here.

| Map | Hearths | Bands of 200, by hoe | Places of 2,000 | Places of 3,000 |
|---|---|---|---|---|
| 2,048 cells, 16 km (today) | 20 | 4,000 | 40,000 | 60,000 |
| 4,096 cells, 33 km (L11, if its bench passes) | 80 | 16,000 | 160,000 | 240,000 |
| 8,192 cells, 66 km (L12) | 320 | **64,000** | 640,000 | **960,000** |

One hearth feeds about 150 to 270 people by hoe. Places of 2,000 and 3,000 need 7 to 20 times that from the same
ground: better farming (B09, B13), or carried food for as long as it lasts. **A million means about 3,100 a place.**

**How fast.** Seconds of engine work a simulated day, one settlement Detailed. To keep pace with room to catch up a
day should stay under 720 s at 1x, 240 at 3x and 72 at 10x. *Twice* is about what one lived-in village cost. *Four
times* is twice for age and twice again for the arc's added goods and techniques, which is an assumption.

| World | Today's young cost | Twice | Four times |
|---|---|---|---|
| 50,000 in places of 2,000 | 49-69: 1x, 3x, just 10x | 98-138: 1x, 3x | 196-276: 1x, hardly 3x |
| 50,000 in towns of 10,000 | 170-255: 1x; 3x has no room | 340-510: 1x | 680-1,020: hardly 1x |
| 200,000 in places of 2,000 | 130-195: 1x, 3x | 260-390: 1x | 520-780: hardly 1x |
| 200,000 in towns of 10,000 | 425-635: 1x | 850-1,270: needs L13 | needs L13 |
| 1,000,000 in places of 3,000, after L13 | 225-315: 1x; hardly 3x | 450-630: 1x | 900-1,260: **no** |

The last row assumes 8 workers at 60 % efficiency, which has never been measured. It is why rule 13 gives the arc a
budget.

**So, stage by stage:**

| Stage | Steady live run | People who can really be there |
|---|---|---|
| Today (measured) | About 3,000 at 1x to 10x, but for short hitches at waking; not 10,000 | 3,750 at most can be founded |
| After the four now | Commands answered in Detailed worlds of 10,000 at 1x and 3x. **Midnight still freezes larger ones** | the same |
| After those between waves | 50,000 at 1x and 3x in places of 2,000; at 1x in towns of 10,000. A pause of up to about 1.5 s at each save. Off by default until question 1 is answered | about 4,000 on today's map; about 16,000 if the 4,096 map passes its bench. Larger ones are engine tests |
| After L12 | the same speeds | **50,000 to 64,000**, if bands of 200 last |
| After L15 | 200,000 at 1x in places of 2,000 | **200,000**, with the arc's farming |
| After L13 and L14 | a million at 1x in places of about 3,000, if a person-day stays within its budget | a million, with better farming still (an assumed 4 t/ha) |

**Without L15 the ceiling is about 64,000 founded**, and births after that: some 81 years to 200,000 and 196 to a
million at 1.4 % a year. At 1x that is about 309 and 747 real days without a stop.

- **Not promised:** a million at 3x or 10x; 50,000 at 3x with towns of 10,000; one city far above 10,000 people in
  Detailed at more than 1x; a million grown by births.

## 10. What stays coarse

- People away from the view are lived by household, shown a day behind, and do not make every small journey.
- One settlement in view is Detailed, or the few of a small world. No part of a town alone is.
- What happens between two places away from the view crosses at a boundary, up to a day late, after B12.
- A crowd too large to draw is a sample with its count. Far places are counts and simple blocks.
- Skipping stays a fast run of the same machinery. No cohorts, no days that are not lived.
- A peopled start (L15) sets down made-up people, as founders are, each an individual. Its page says so.

## 11. Decisions, and what was not taken

Decided by Claude under standing owner authority (2026-12-23):

1. **Spread the day, and do not only make midnight resumable.** *Reason:* resumable work frees commands but
   leaves the clock standing for minutes at 100,000 people.
2. **From 00:01 to 22:00, not only before sunrise.** *Reason:* the night is 150 to 290 s at 1x: too short at
   3x.
3. **The household day keeps its midnight date.** Living morning, afternoon and evening at their own hours
   is truer, but changes the model. It waits.
4. **Later households meet the world as it then stands**, its ground included. *Reason:* keeping midnight's grid means
   two grids in memory (a step table is up to 134 MB on today's map), more in every save, and people walking over a
   bridge that has gone. The cost is that the spread day is exact only when nothing else happens.
5. **Lend whole places to workers, in preference to weighing many people at once.** *Reason:* lending leaves the
   decision code alone, which every breadth wave edits, takes the doing off the engine thread as well as the
   weighing, and by estimate gains more. Its cost is unknown, so it has a go or no-go and a fallback.
6. **Save rows keep their place, and the free places too.** *Reason:* §6, L03.
7. **Receipts only for people lived in detail or followed, brought forward to L07.** *Reason:* two thirds of a save.
8. **The past sealed, the present in memory.** Packing or paging quiet settlements is not planned: every place
   lives every day, so it would be unpacked every day.
9. **No running ahead of the viewer** to hide pauses: every command would land that much later.
10. **Each save file complete in itself.** One damaged shared store could break many saves.
11. **Hamlets before towns, and no larger bands.** A founded town of thousands starves. L15's places are held to
    what their ground feeds, and are marked as scenarios.
12. **No larger map than 8,192 cells, and hearths stay 3 km apart.** A million fits at 3,100 a place.

## 12. Risks

- **Ageing and new content multiply.** At four times today's cost a million does not hold 1x. L01's first report gives
  both factors for household days. If ageing alone is over three, the household day's cost comes before L11.
- **Gate C does not pass today** (`PROJECT_PLAN.md:19102`), and most of this rests on household days. L06 may
  not make any row worse, and no tolerance is widened.
- **The spread day has a cause of difference nobody has seen.** The switch, the forty days and the world with works are
  there to find it.
- **A town's reviews may not split below 250 ms.** Then towns of 10,000 are not called steady until L13.
- **A place's day may touch others in more ways than are known.** The census comes first, and the no-go is real.
- **24 bytes a cell may not be reached.** At today's 63 the first real 50,000 takes about 2.6 GB more.
- **Bands of 200 may not last.** Ten groups grew for ten years, while an October record says a band of 125
  joined by 20 families never fed itself. Two years of 20 bands, then 80, will tell.
- **Too much at once.** Four slices beside wave A share four cores. Benches run alone, so they queue.
- **Unreal lags.** Until its own work, in a large world it gets the labelled sample.

## 13. For the owner

1. **May places you are not looking at be lived by household from the start, in worlds of more than three
   settlements and about 10,000 people?** It is off today, and its comparison with full detail (Gate C) does
   not pass. Recommended: yes, said on the Create page, with smaller worlds unchanged. Without it, 50,000
   cannot run steadily. L11 needs the answer; nothing earlier does.
2. **May a large world begin with its people already there, as a labelled scenario?** You approved starts with
   machines in place on that footing. Without it the most that can be founded is about 64,000, and 200,000 would take
   some 81 simulated years more. Recommended: yes, never the default, every page saying so. L15 needs the answer.
3. **Is it all right that people away from your view are shown living yesterday's day, with a line saying
   so?** Recommended: yes. L06 needs the answer.
4. **How much memory may a million people use on your 64 GB PC, beside Unreal?** Recommended: aim for 16 GB,
   never over 32. Only L14 needs it.
5. **How far back must ordinary events be readable in full?** Recommended: everything important for ever;
   routine moves and births as yearly counts after fifty years. Until answered nothing is folded, and saves
   go on growing.

## 14. What the reviews changed, and what was challenged and kept

**Changed.** Two reviews raised 29 points. Nearly all were right, in whole or in part. The largest:

- No slice made a world above some 64,000 people (L15), and a million does not fit in places of 2,000 (§9).
- The spread day had more causes of difference than three (§5).
- Saves already lose the order people are kept in; saving a place in a sorted list would not have mended it (L03).
- Towns' own midnight work was left until after the arc (L05b, L06).
- Memory left out the ground of a large map (§7, L12).
- Publishing from one frame of everybody could not have been independent of the population (L08).
- L05 was too large for any gap; it is now two slices and four small commits.

**Challenged and kept:**

- **"Single minutes of 2.6 s at waking break the 250 ms target."** They are 6,000 short events, none over 45 ms (same
  log). After L02 the thread can answer between them. What remains is a clock a few seconds behind, which has its own
  target, looser with a town of 10,000 in view.
- **"Keeping midnight's walking grid costs a second table."** True of the first plan. The present grid is used instead,
  so the table, and the extra state in a save, are not needed.
- **"Encoding on several threads hangs on a check that may fail."** The check was made and passes (§3).
- **"The factor of three is mostly the cost of loading."** The figure was wrong and is corrected to about two. A harsher
  case is still shown, for age and content together: neither is measured for household days.
- **"Walk everyone in id order instead."** Simpler, but it changes every world's life. Saving the places changes none.
- **"Bring piecewise saving forward."** Not needed yet: dropping stale receipts and encoding side by side do most of it.
  If L07 misses its target, L14's first part comes next.
- **"Raise the 4 GB target to what a large map costs."** Half: the target is now by map, and the map must also shrink to
  24 bytes a cell.
- **Lending places to workers** stays the first choice for a million, with its go or no-go.
