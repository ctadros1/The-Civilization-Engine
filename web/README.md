# Web observer

The web observer (the M0 shell, M1's people, families, fields, huts, trails and god tool, M3a's tools, skills, market panel, workshops panel, land tenure and wealth panel, M3b's knowledge panel, and M3c's speeds, weather panel and the season on the map): TypeScript, Vite and PixiJS 8,
without a UI framework. `civ-host serve` serves
the built files from `web/dist` and the observer socket at `/ws` from the same origin.

```sh
npm ci                 # once
npm run build          # type-check, then build dist/
npm test               # unit tests (vitest): envelope golden vectors, payloads, shading, calendar
npm run test:e2e       # browser tests (Playwright); needs dist/ and a built civ-host
npm run dev            # Vite on http://127.0.0.1:5173, forwarding /ws to civ-host on :7420
```

`npm run dev` expects a host already running (`civ-host serve`); set `TCE_HOST=host:port` to use
another port. `?host=127.0.0.1:7421` in the page URL connects to a host directly.

## Layout

| Path | What |
|---|---|
| `src/wire/envelope.ts` | The commons-wire envelope, hand-written; must match `commons/crates/commons-wire/tests/golden.json`. |
| `src/net/messages.ts` | Builds commands and queries, decodes the host's payloads. The only module that touches generated code. |
| `src/net/client.ts` | The WebSocket: handshake, correlation ids, reconnect with backoff. |
| `src/map/` | Terrain shading with the season (`shade.ts`) and the PixiJS map with detail tiles, people, fields, huts, worn ground and trails (`view.ts`). `crowd.ts` places people at one spot in a ring, finds who is in view and who is under the pointer by grid, and draws the dots as sprites kept from frame to frame. |
| `src/people.ts`, `src/fields.ts`, `src/buildings.ts`, `src/paths.ts` | How people, fields, buildings and paths look on the map and what lies under a point: pure functions, unit tested. Buildings are drawn from the shape the kernel expands, as marks (`buildingMarks`) the map only renders, and trails from the lines it traces; neither is designed here. A click on a building with nobody under the pointer opens its page in the People panel: the kernel's words in labelled parts (`buildingRows`), its household linked, its fire opening the fire's page; Escape or × gives back what the panel showed. |
| `src/pace.ts` | How long to wait before asking again for something the host sends whole: unit tested. |
| `src/format.ts` | Numbers, distances and simulated times in words. |
| `src/market.ts` | What the market panel says about amounts, terms, payments and the price history: pure functions, unit tested. Terms, trades and money come from the kernel; the panel only words and draws them. |
| `src/firm.ts` | What the workshops panel says about a workshop's goods, holdings, monthly statements and hours: pure functions, unit tested. Records, wages and book lines come in words from the kernel. |
| `src/wealth.ts` | What the wealth panel says about a settlement's measures, its households and its yearly history, and the Gini chart's lines: pure functions, unit tested. The measures are the kernel's. |
| `src/settlement-page.ts` | What a settlement's page says about its people a year (wire 1.118) and its travel (wire 1.121): the tables' rows, the chart's line and their words, pure and unit tested. A settlement's name, wherever it is a link, opens its page in the People panel and centres the map on it, as the name always did; the page gives the kernel's words for it, its people a year as a chart and a table, and its Ginis at each year's end; Locate centres the map again, and Escape or × gives back what the panel showed. |
| `src/knowledge.ts` | What the knowledge panel and the inspector say about who knows, is learning and has heard of each technique, and which techniques can be introduced to someone: pure functions, unit tested. States, sources and histories come in words from the kernel. |
| `src/progress.ts` | How the Progress page orders and words what the world has found, uses and lost, and how any page shows a row of facts (wire 1.124): pure functions, unit tested. Every fact and its words are the kernel's. |
| `src/weather.ts` | What the weather panel says about the months and years lived against what each usually brings, and calendar years summed from their months: pure functions, unit tested. The weather and its words are the kernel's. |
| `src/ui.ts`, `src/state.ts`, `src/main.ts` | Panels, dialogs, the store, and wiring. |
| `src/schema/generated/` | FlatBuffers TypeScript from `kernel/crates/civ-schema/schema/tce_wire.fbs`. Never edit; run `tools/gen-schema.sh`. |
| `e2e/` | Playwright specs; they start their own `civ-host` against a temporary saves folder. The workshops spec builds its world with `cargo run --release -p civ-sim --example workshop_world`, so it needs cargo. `e2e/query-gate.ts` puts a gate on a page's socket that holds the host's answers to the queries named, or answers them with an error frame, for the panels' loading and error states (`e2e/page-states.spec.ts`). |

## The market panel

Each settlement's market (M3a slice I), fetched with `GetMarkets` when the snapshot's
`markets_rev` changes (at most once a second): barter or the settlement's money, with the
kernel's summary; per good, what is offered and by how many households, the lowest terms asked in
each payment good (by the tool, or per 10 kg), what sold lately, what was wanted with none on
offer, its share of payments, the last terms, and a twelve-month line of what a unit was worth to
its sellers in hours of their own work; every household's and workshop's terms; and the latest trades in words.

## The workshops panel

Every household workshop (M3a slice J), fetched with `GetFirms` when the snapshot's `firms_rev`
changes (at most once a second): open ones first, then the closed with why they closed; what each
makes, who owns it, its record in words and the hours of work it would hire. A workshop's name
opens its page (`GetFirm`, read again as it changes): who set it up and since when its owners
have had it, its last sale, what it holds, its terms, its wage, its life in hours, a table of its
last twelve monthly statements and the latest lines of its books. Workshop names in the
chronicle and in the market's list of offers open the same page.

## Land tenure and the wealth panel

The new-world dialog's **Land tenure** lists the content's property regimes (M3a slice K), the
default chosen, with each one's description and its rules in sentences the kernel writes. The
world panel names the regime a world lives under and its rules, and the map's readout says who
holds the field under the pointer: its household, the settlement, or a holder that let it for a
share of its grain until a date.

The dialog's **Pace of finding** (wire 1.125; slice B06) is how fast things are found out, 1, 10 or
100 times: under it, the fewest years in which 150, 1,000 and 5,000 people could find everything, as
the kernel reckons it. It scales the chance alone. The same setting stands in the world panel, and
the Progress panel's **Pace of finding…** changes it at any time, in older worlds too; the chronicle
says each change.

The dialog's **Known techniques** (wire 1.123; brief `docs/briefs/start-technology.md`) lists the
content's starts, "None (the people profile's alone)" first and chosen, with the start's
description and what it adds in the kernel's words; below it, a **culture** select for the first
band and for each further group typed under Neighbouring groups (brief
`docs/briefs/culture-priors.md`), none chosen, each with what the culture shifts. With none chosen
the dialog sends neither, so the world is made as before; a start or culture the kernel lacks is
refused with its reason, shown in the dialog. The world panel's **Founders brought** row names
the start a world was created with, and a settlement's page says **Founded by** a group drawn
under a culture when its founding group was (`src/founding.ts`).

The wealth panel, fetched with `GetWealth` when the snapshot's `wealth_rev` changes (at most
every two seconds; it changes monthly, when households form or end and when a year is
recorded), shows each settlement's measures as they stand: goods (in hours of work at its
prices), land worked, land held and floor area, each with its level and Gini, and beside the
houses the floor under all a household's roofs and its room for goods (M3b slice O, levels
only); the richest tenth's share of goods and who holds and works no land; a table and a chart
of the Ginis at each year's end; and its households, the most goods a head first, with what
they hold, work, let and rent, and their home's floor ("30 m², 45 m² in all" when stores or a
workshop add to it). The same reply carries each settlement's people a year (wire 1.118): for
each year ended since its founding, its people at the year's start, born, died, came and went,
and at its end, counted by the kernel from its residents' histories, and its travel (wire 1.121):
the year before and this year so far, its residents' minutes a day by what their household lives
by and by purpose, its trips by mode and its waits, from the kernel's tally; a settlement's page
shows both, and the comparison of settlements the latest year's minutes a day.

## The knowledge panel

The knowledge panel (M3b slice M), fetched with `GetKnowledge` when the snapshot's
`knowledge_rev` changes (at most every two seconds; it changes when someone comes to know,
learns toward, hears of or loses a technique, and when people arrive, leave or die), lists each
settlement's techniques, those known there first. Each shows its state in the kernel's words
("known by 33", "known by one, Wren, aged 61; nobody learning", "lost in year 9 with Wren"). Open
it to see what a competent person can do with it and its prerequisites, who knows it (eldest
first), how many practised it in the last year, who is learning it, who has only heard of it,
and its history there. The inspector's **Knows** lists what someone knows, is learning (hours of
hours) and has heard of, and how each came. For the living it holds the god tool: choose a
technique they do not know, then **Teach** (they know it at once) or **Tell of it** (they only
hear of it). The inspector holds its redraw while that list has the focus.

## The Progress page and rows of facts

The Progress panel (wire 1.124; breadth first, slice B04), fetched with `GetProgress` when what
people know changes and once a simulated day (at most every three seconds), says how many
techniques the world knows and has lost, its latest finds and losses, the machines and lines that
stand with how many are in use where the kernel counts it, each settlement described by its walls
and machines, and each technique once with who brought, found or was taught it, where and when.
**Order techniques by** the time each was first known or the kind of work it is. No age or era is
named. The world's pace of finding (wire 1.125) is its first row; the frame keeps a place for a
labelled beginning, empty until a world has one. The chronicle's **Finds, lessons and losses** keeps the entries about knowledge.

A person, a household (in the inspector and on its building's page), a workshop and a settlement
show the rows of facts `GetFacts` gives, whatever they are: a key, a label, a value, a unit and
why. A new fact is a row added in `civ-sim/src/frames/facts.rs`, with no wire or web change. The
hours put into trying are counted from when the world was opened; they are not saved. The
machines on a building's page are read again at least once a simulated day.

On the map a sound roof is coloured by the walls under it, darker the taller the building; a
diamond marks a works machine (a wheel, an engine, a furnace); a road engine is drawn as an
engine, with steam while it is out.

## The weather panel

The clock tells today's weather on the valley floor in the kernel's words ("9 °C, rain on dry
ground", "-3 °C, snow; snow lying"; wire 1.24, ADR-0012). The weather panel (M3c slice U),
fetched with `GetWeather` when the snapshot's `weather_rev` changes (each day lived, fetched at
most every two seconds), lists the last twelve months, newest first, and each calendar year: rain
and snow against what the months usually bring (in brackets; the month under way against its
usual so far), a word when a month or year was dry or wet, the mean temperature against its
normal, wet days, frost days, days with snow lying, and the soil water under the wild cover. A
new world shows the year before its founding too: its weather began then. A growing field's
readout says how much of the water it needed it has had ("has had 82% of the water it needed").

The map shows the season the clock tells (wire 1.25): its land dulls toward grey-brown from
September to April, most in December and January, yellows from April to October as the soil water
under the wild cover falls below 60 % of what the soil holds, and is white above the snow line,
the lowest height at which the kernel has snow lying. The tints are the observer's (`seasonal` in
`src/map/shade.ts`); the month, the soil water and the snow line are the kernel's. The terrain is
shaded again only when the month, the soil water by tenths or the snow line by 50 m changes
(`seasonKey`), at most every two seconds.

The chronicle notes each month, winter and year whose weather on the valley floor stood out
against what it usually brings, in the kernel's words ("October was wet and cold on the valley
floor: 168 mm fell, 2.1 times what October usually brings; a mean of 3.5 °C, 6.0 °C below its
usual."); the observer shows them as it shows every entry.

## Controls

The speeds are 1×, 3× and 10×, then 60×, 600× and Max, the Accelerated speeds: the world lives a
day at a time, and the map is shown at each midnight, the clock standing until the next (ADR-0011).
At 1× to 10× the bar says beside the clock whether the world keeps pace (wire 1.126): "keeping
pace", "catching up" or "behind", always with the speed it is really lived at and the real time it
is owed ("keeping pace · 1.0× · 0 s owed"). People on the map walk at that speed. At the other speeds, and paused, it says nothing.
Besides Run and the speeds, **Run ahead…** lives a day, a month, a year, 5 or 10 years at full
detail as fast as the machine allows, shown as a task you can cancel; the world pauses when it
gets there and is autosaved. **Add a family** (on the map) sends a family where you next click:
it joins the nearest settlement within 600 m or camps there. Esc cancels. The list beside it
sends 5, 10 or 20 families together instead: they settle side by side around the click and all
join the settlement the first one joins or founds. Pointing at a hut, the readout gives its floor
area, how many it sleeps and how far its building has gone. A frame building (M3b slice O) is
drawn as its turned walls and posts and then its gabled roof with the ridge; the readout names
its bays, storeys and lofts and its floor by use ("longhouse of 3 bays, a loft over 1 bay, 50 m²,
room for 6, 13 m² to store"). The readout also says what a building's household keeps in it
("loft over 1 bay: 1.2 t of 1.9 t, mostly grain"). A raised store is "raised on posts", and a
firm's workshop goes by the firm's name ("Wren's sickle workshop of 2 bays"). Households build
longhouses, granaries and workshops only once someone in them knows jointed framing. The readout
says what a building shows of its wear ("the thatch leaks; rot at the posts' foot") and what is
being mended ("mending the covering, 40% done"), the kernel's words (M3b slice P); a roof darkens
as it leaks, and a ruin is drawn as its bare posts and the trace of its walls.

## More than one viewer

Each page connected to a host drives or watches (ADR-0039 §6, wire 1.110). The first page on the
host's own machine drives: it commands the world and its time. Every other page watches: it sees
what the driver does and may open any panel, and its command controls are disabled, with the
reason as their tooltip. The status area says which ("You drive", "You are watching; Ada drives";
`?name=Ada` in a page's address names it to the others). The driver may hand over to another page
from the list beside it; when the driver leaves, the oldest page left on the host's machine drives.
`civ-host serve --viewers lan` opens the host to the local network, with a token it prints once in
its address (or `--token`); pages elsewhere on the network open the host's address with that same
`?token=` and watch.

## The people in view

Where more than 5,000 people live, the page asks the host for the people in its view (wire 1.127) and
says under the map how many of how many it draws; a snapshot then lists a sample. `?people=asked` in the
page URL makes it ask in a smaller world too, for tests.

## The panels alone

`?view=panels` shows the panels without the map, for a host that draws the world itself: Unreal's
WebBrowser widget opens the address the kernel library's `panel_url` gives (ADR-0005 §6), which
carries a `?token=` the page passes to its socket. Without a map, showing a place (a settlement
or person link) dispatches a `tce:focus` event on `window` whose `detail` is `{ x, y }` in metres
east and south, for the host to move its camera; the host can open someone in the inspector with
`window.__TCE__.select(id)`. The socket refuses pages from other sites, so a page must be served
from this machine.

## Test hooks

`window.__TCE__` (mirroring Genesis's `window.__OBS__`) exposes plain-data state for tests and
debugging: `state()` (with a summary of each market, workshop, settlement's wealth and knowledge, the workshop page open, what the inspected person knows, and today's weather with its snow line), `map()` (with the season the terrain is shaded for), `pointerAt(x, y)`, `panBy(dx, dy)`, `zoomBy(f)`, `fit()`,
`peopleOnScreen()`, `briefs()` (each person's id, sex and age), `select(id)`, `openFirm(id)`,
`openBuilding(id)` and `introduceTechnique(person, techniqueId, awareOnly)`.

## Recording the demo

`TCE_DEMO_VIDEO=1 npm run test:e2e` records a video of each spec into `test-results/`, and
`TCE_SHOTS_DIR=<dir>` saves step screenshots.

The M3a demo's pictures (`e2e/m3a-demo.spec.ts`: one seed under both property regimes, a village
of hundreds lived five years from the command line, then each world's wealth and market panels
and its village) run only when asked: `TCE_DEMO=1 TCE_SHOTS_DIR=<dir> npx playwright test
m3a-demo` (about 15 minutes; `TCE_DEMO_SEED`, `TCE_DEMO_BAND`, `TCE_DEMO_FAMILIES` and
`TCE_DEMO_DAYS` change the world). The M3b demo's (`e2e/m3b-demo.spec.ts`: a valley lived ten
years after the observer brought jointed timber framing to one founder; its knowledge panel, its
chronicle and a home built after an admired one) likewise: `TCE_DEMO=1 TCE_SHOTS_DIR=<dir> npx
playwright test m3b-demo` (`TCE_DEMO_SEED`, `TCE_DEMO_BAND` and `TCE_DEMO_DAYS` change the
world).

The M1 demo (`e2e/demo.spec.ts`: ten years of a band, then save and reload) runs only when asked,
since it takes about four minutes: `TCE_DEMO=1 TCE_DEMO_VIDEO=1 npx playwright test demo`. It
prints `demo-mark` lines with the seconds at which the long run ahead begins and ends;
`assets/m1/m1-demo.webm` shows that stretch five times faster:

```sh
ffmpeg -i video.webm -filter_complex "[0:v]trim=0:51,setpts=PTS-STARTPTS[a];\
[0:v]trim=51:202,setpts=(PTS-STARTPTS)/5[b];[0:v]trim=202,setpts=PTS-STARTPTS[c];\
[a][b][c]concat=n=3:v=1:a=0,fps=20[out]" -map "[out]" -c:v libvpx-vp9 -crf 40 -b:v 0 m1-demo.webm
```
