# Brief: lightning as a cause of fire

Status: **proposed** (2026-12-04), the owner's choice. Written by Claude under standing owner
authority for plan §8 34, eleventh item. ADR-0022 left lightning out of M6b because "no source
gives a rate" (§3), and its "Revisit when: a source gives a lightning rate" is now met by research
03-09. Building it would add a fire cause, a weather flag and saved records, and amend ADR-0022,
so nothing is built until the owner chooses.

## 1. The gap

- **Plan and briefs name lightning; nothing strikes.** Plan §5.4's fire row and M6's contents
  list ignition "from hearths, workshops, lightning and arson" (`PROJECT_PLAN.md:746`, `:2312`).
  `m6-fire.md` deferred it (`:92`, `:261`) and left it as open question 1 (`:300`); ADR-0022 §3
  says "Not in M6b: lightning" (`decisions/0022-fire-floods-and-storms.md:97`).
- **Fires begin in three ways** (`Kindled`, `civ-agents/src/fire.rs:410-434`): the observer
  (`set_fire`, `population/fire.rs:1361`), a burning neighbour's heat (`spread`), and a fire in
  use escaping (`plan_ignitions` at midnight, `:403`, called from `population.rs:10226`; `ignite`,
  `:491`; `grow`, `:1578`). Each goes through `kindle` (`:1438`).
- **The weather names no thunder.** A day has wet or dry, rain, temperatures, wind, gust and
  `fuel_moisture` (`civ-land/src/weather.rs:262-285`). The month's storm is a gust load on one
  day, with no season (`weather.rs:741-751`; `content/core/land/temperate_valley.toml:70-78`): a
  wind, not a thunderstorm. Each draw has its own purpose key (`weather.rs:43-54`).
- **A cause is saved and shown by code.** The save writes `kindled` 0-2 with a `source` id
  (`civ-sim/src/persist/agents.rs:14979-14988`; `tce_save.fbs:3629-3647`) and refuses any other
  code on load (`agents.rs:15233`). The fire page's words and its `caused_by` link are the
  kernel's (`civ-sim/src/frames/incidents/fire.rs:91-168`); the web maps link targets 0-12 and
  reads an unknown one as the observer's (`web/src/net/messages.ts:4188-4207`). The dashboard
  counts fires set, burned and spread (`civ-host/src/dashboard.rs:643-682`).

## 2. What the research says

- **A strike rate from size and place** (03-09 §1): `N_D = N_G · A_D · C_D · 10⁻⁶`
  (IEC 62305-2), `A_D` the ground within three times a building's height. The `C_D` values
  (1 alone, about 0.5 among equals, 0.25 among taller) are from memory, *uncertain*.
- **Ground flash density is a prior** (03-09 §2): 0.5 to 4 a km² a year over temperate land, from
  memory; satellites give only totals. It belongs in content as a climate value.
- **The order of magnitude** (03-09 §3, arithmetic): a hut of 3 m radius and 4 m high collects
  about 710 m², about 7 × 10⁻⁴ strikes a year at `N_G` = 2 and `C_D` = 0.5; a hundred huts are
  struck about once in 14 years. A longhouse or a granary on posts collects several times more.
- **How often a strike burns** (03-09 §4): about 1 % of strikes on modern houses start a reported
  fire (arithmetic on priors). No figure for thatch; "a half or more" when dry is a tuning prior,
  "a wet one much less".
- **Strikes come with storms** (03-09 §5, a design prior): put a year's flashes on warm wet days,
  so lightning finds dry thatch only when a storm follows a dry spell.
- **No storyteller.** RimWorld deals thunderstorms into the story (15-01 §2); TCE's must come
  from the weather. Lightning damage follows kernel state (14-09 §4.1).
- **Silent:** thunder days a year, the hours storms come, and every share for thatch.

## 3. Options

### (a) Thunder from the weather, strikes by area, catching by roof (Claude's recommendation)

- **Thunder days.** A wet day is thundery by a draw of its own key (`[stream, thunder, day]`),
  with a chance rising with the day's warmth above a base (priors), so thunder comes in summer and
  in warm wet spells. No other weather draw moves (ADR-0011 §3).
- **Flashes that day.** `N_G` divided by the thunder days a year the landscape's climatology
  expects (derived, never saved, as `fuel_moisture_mean` is). The long-run strikes keep the
  research's rate whatever the warmth prior; a warm, wet year has more.
- **Each roofed building** is struck with chance `1 − exp(−n_day · A_D · C_D · 10⁻⁶)`. `A_D`
  comes from its footprint and height to the ridge (`civ-agents/src/style.rs:287` gives the
  eaves); `C_D` from its neighbours' heights within `3H`, as `seen_from_m` weighs them (`:303`).
  A strike's minute falls in the day's storm hours. Draws are keyed by seed, building and day
  (ADR-0003 §1.5), so the same day lived at any speed strikes the same roofs.
- **Catching.** A struck covering catches if a draw falls under its good's `struck_catches`
  times `ignition_scale` of the day's fuel moisture (`civ-agents/src/fire.rs:193`, capped at 1),
  which is nothing at the extinction moisture, 0.35 (`people/early_farmers.toml:1337`): a
  downpour's strike does not catch, nor does tile (no `[fire]` table). A catch is fought as any.
- **For:** every input is the world's: the season, the spell, the roof, the height, the
  neighbours. Nobody lit it, so nobody is blamed (ADR-0016); the `burned` issue opens as for any
  loss. A tall granary is struck more, so a later rule or rod has something to answer.
- **Against:** the largest of the three: a weather flag, a record kind and priors with no source.

### (b) A fixed annual rate per building, no weather link

Each roofed building is struck daily with chance `N_G · A_D · C_D · 10⁻⁶ / 365`, catching by
roof and dryness as in (a). **For:** no weather change. **Against:** strikes in snow and on
clear days alike; the dryness scale then favours the driest fine days, the reverse of 03-09 §5,
and the observer sees a fire on a calm day with nothing to explain it.

### (c) Leave it out

**For:** no cost; at about 10 hearth ignitions per 1,000 household-years (ADR-0022 §3), hearths
dwarf it. **Against:** the plan names it; the fire nobody lit is a distinct case for blame and
for rules, and 03-09 met the ADR's condition.

## 4. If the owner chooses (a)

- **Kernel.** `WeatherDay.thunder` from its own key (`PURPOSE_THUNDER`), with the storm's hours.
  `Climatology` gains the expected thunder days a year. At midnight, beside `plan_ignitions`,
  each roofed building draws its strike (`PURPOSE_STRIKE`, building and day) and schedules an
  appended `AgentEvent::Strike`. Household-resolved settlements are skipped, as ignitions are
  (`population/fire.rs:423-430`). At its minute a `Strike` record is kept: id, time, building,
  household, settlement, moisture and the fire it became. A catch calls `kindle` with an appended
  `Kindled::Lightning { strike }`. `fire_month` adds "Last month's lightning: 2 strikes; 1 caught."
- **Saves.** `kindled` code 3 with the strike as `source`, a `strikes` list beside `ignitions`
  and the appended event kind. `thunder` is drawn again on load from its key, not saved. Version
  221 to 222, or within 221 while unreleased; an old save loads with no strikes.
- **Wire** (1.117 to 1.118, appended). `DayWeather.thunder`; `IncidentLink` target 13, a day's
  weather (id the day); a step "Struck by lightning" on the fire's page.
- **Web.** `LINK_TARGETS` gains "weather", or a lightning fire reads as the observer's
  (`messages.ts:4207`). The weather panel says "thunder"; the fire page, "struck by lightning in
  a thunderstorm, its covering holding water 9% of its dry weight"; the Fire row, fires by cause.
- **Content** (API 243 to 244, or the next free). The land profile's `[weather]` gains
  `ground_flash_density` (2, 03-09 §2's prior; 0 or absent: no lightning) and thunder's base,
  slope and hours (priors). The people profile's `[fire]` gains `location_factor = [1.0, 0.5,
  0.25]` (03-09 §1, *uncertain*). A covering good's `[fire]` gains `struck_catches`: thatch 0.5
  (03-09 §4's prior). The validator refuses a negative density and shares outside [0, 1].
- **ADR-0022 amendment.** §3's "Not in M6b: lightning" becomes: "**Lightning** (amended, research
  03-09). A wet day is thundery by a draw of its own key, likelier the warmer it is. On such a day
  each roofed building is struck by a hazard of the day's flashes, its collection area (the ground
  within three times its height, IEC 62305-2) and a location factor from its neighbours' heights.
  A struck covering catches by a share its good authors, scaled by dryness. Nothing reads a count
  to make the next likelier; nobody lit it, so nobody is blamed." §2 gains thunder; "Revisit when"
  marks the lightning line met.
- **Tests.**
  - A struck thatch hut catches under dry fuel (moisture 0.08), its fire `Kindled::Lightning`;
    at 0.35 or wetter, or on tile, the strike is recorded and nothing catches.
  - `A_D` of a 3 m, 4 m hut is about 710 m²; among taller buildings `C_D` is 0.25.
  - `determinism` passes; the same days at two speeds strike the same roofs; rain, temperature,
    wind and storm draws are unchanged. A save mid-fire with a strike scheduled round-trips.
  - With `ground_flash_density = 0` every digest equals the parent's (`bench_village --digest`)
    and smoke is unchanged. No choice reads a strike (as ADR-0015 §8's test).
- **Measure.** Over 50 years of the dashboard's worlds, compare strikes with
  `Σ N_G·A_D·C_D·10⁻⁶` and count fires by cause (hearth, neighbour, lightning, observer). Expect
  a few lightning fires a world, or none, far fewer than the hearths'. Nothing is nudged.

## 5. Not in this brief

People struck and killed (a cause `Struck`); trees, fields and wildfire (vegetation fuel is not
modelled, `m6-fire.md` table); lightning rods and what people believe of thunder; an observer's
lightning tool (`SendStorm` stays a wind storm); thunder on the monthly wind storm's day; flash
densities for climates other than the temperate valley; rendering's flash and thunder (14-09).
