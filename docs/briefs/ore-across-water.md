# Brief: ore near as the crow flies, far by the way

Status: **proposed** (2026-12-04); **option (a) built** (2026-12-05, §9 "A river entering from
beyond the map is not walked round"), as the fault it is whichever else is chosen. This answers
M11d's open question (backlog A): why Stonefield's showing body of copper ore, 0.5 km from its
hearth in the m11 demo world, is hours away on foot. A defect found on the way is fixed (§9,
"Brooks carry their own flow"); what is left, (b) to (f), is a design question for the owner and
is not built until the owner chooses.

## 1. What there is now

Probed on the demo's world (seed 1, 2,048 cells of 8 m, founded as `m11_world` founds it, on its
founding day 59; a probe example, not kept). Walking: 5 km/h on the flat on a trail, 0.6 of that
off the trails, a river waded at a quarter of the pace where its mean and today's discharge are at
most `ford_max_discharge_m3s` = 3 m³/s, and never crossed on foot above that.

- **Stonefield's body lies across a big river.** From the hearth (cell 995,212) to the body
  (971,269), 499 m, the straight line crosses the valley's trunk river at cells (990,223) and
  (990,224): reach 292, 16.9 m³/s mean, 16.4 m wide, draining 1,776 km² (1,605 km² of it entering
  the map from beyond its eastern edge). Nobody wades it, and no crossing is built over a river
  nobody wades (crossings are sited by the wades people make, and a log spans 2-8 m). With every
  river fordable the walk would be 14 minutes.
- **The hours are a walk round the river's end at the map's edge.** The fastest walk (6.9 hours,
  2,165 cells, as far as 8.5 km out) goes up the north bank to where the trunk enters the map at
  cell (2046,85), steps round it through the map's last column (2047,85), and comes back down the
  south bank, wading seven brooks on the way. Beyond the map the river goes on: that way round
  does not exist. It costs no one anything today (nobody walks 7 hours to dig), but it is how two
  banks of an entering river reach each other in the engine at all.
- **Was 7.8 hours by a defect, now fixed.** A reach ending at a confluence was measured on the
  confluence cell, which holds the other branch too, so a brook running into the trunk carried the
  trunk's flow and could be waded nowhere along its length: brook 148 (2 km², its own flow
  0.02 m³/s) beside Stonefield's body was recorded at 16.9 m³/s and 16.5 m wide. On this map 19 of
  the 284 reaches ending at a confluence were unfordable only by that. Measured on their own last
  cell (and the confluence cell left to the river it belongs to, so a brook opens no ford across the
  trunk), the walk to the body is 6.9 hours, not 7.8. It changes more elsewhere: Sedgehollow's
  rich bog-ore patches 2.0-2.7 km out (46-52 units) fall from 84-93 minutes' walk to 43-57, inside
  the 90-minute bog-ore walk; a 2.2 km patch of Stonefield's from 139 minutes to 50.
- **Stonefield is hemmed in by the river either way.** Its rich bog-ore patches 554 m and 630 m
  off (49 units each) are across it too: 409 and 410 minutes (474 before the fix). Of its patches
  within 3 km, 62 are more than three times the straight walk away (76 before).
- **Thorndale has no such detour.** Its nearest copper body, 3.5 km off, is 1.4 hours' walk (70
  minutes at the off-trail pace in a straight line), wading one brook (0.84 m³/s); its bog ore lies
  from 74 m off (no walk), the richest patches 1.3 km (42 units, 25 minutes) and 2.5 km (43 units,
  55 minutes) out, and none of its patches within 3 km is more than three times the straight walk
  away, before the fix or after. Its iron and copper are not a question of the way.

## 2. What the research says

- 11-07 (bridges): at a place to cross, a society weighs "a ford, stepping stones, ferry,
  seasonal bridge, permanent bridge, or detour" (§1.1); foraging societies cross by logs, stones,
  cordage and **rafts** (§3.1); travellers facing a dear bridge "use a ferry, wait for low water,
  reduce trips, or abandon trade" (§4.2); a crossing under repair is served by a ferry (§5.7).
- 01-08 (routing): boats need directed river costs, landing places, loading and boarding (§5); a
  cancelled ferry is one of the scenes a router must survive ("What to measure").
- 03-08 (prospecting) and ADR-0043: a body is found by walking past it within 50 m, and the ground
  looked over is the reachable ground of the right kind. A body across water nobody crosses is
  never found, which is right, so long as nobody could cross.
- The engine already has a paddled hull (the dugout, M8b, ADR-0029: 400 kg, 0.3 m draft,
  4.3 km/h through still water, 200 hours to make) and boats' reaches by the day's stage. ADR-0029
  §5 already decides that "a boat at a bank is the first way across a river too big to wade. Its
  owner carries their own household" (slice CO, "ferrying one's own across"), but that part was
  deferred (plan §7, M8b's close: "ferrying, fishing and owed goods by boat (CO)"): boats carry
  goods along a river today, not people across it.

## 3. Options

- **(a) Close the way round at the map's edge** (a fault, whichever else is chosen). Where a river
  too big to wade enters from beyond the map, the cells between it and the edge are taken as its
  water, so no walk steps round its end. Stonefield's body then reads "which no walk from it
  reaches", as §9 first said. Settlements on opposite banks of an entering river stop reaching each
  other where that was their only way; the demo record would say so.
  **Built (2026-12-05):** in the walking grid only (`nav.rs`, `close_round_entries`): where an
  inflow's river cell cannot be waded today, the cells from it to the nearest edge (one, as
  generation places an inflow on the second ring) are closed; a river leaving the map leaves from
  an edge cell and needs nothing. On the demo's world the trunk's entry at (2046,85) is the only
  such entry; Stonefield's body now reads "which no walk from it reaches" (6.9 hours before), and
  Sedgehollow's buried body 1.7 km off the same (3.6 hours before); Stonefield, between the trunk
  and the north edge, no longer reaches any other settlement on foot. No save, wire, content or
  generation change.
- **(b) Ferries: crossing a big river by boat** (ADR-0029 §5's deferred "ferrying one's own
  across", built). A household's dugout at a bank makes a crossing its own walks can use: boarding and paddling across at the hull's pace (16 m in under a
  minute, a few minutes with boarding), the hull's draft against the day's stage as boats already
  read it, unusable in a flood. Sited, as a bridge is, by what crossing would save, but counted from
  the walks people *want* across (trips weighed and dropped for the walk round, or found no way)
  rather than the wades they made, which a river nobody wades never has. Built by a household or a
  polity as crossings are now; carrying others for a fee waits, as ADR-0029 says, for an agreement
  design. New saved state (where a boat lies, on which bank), a wire field, and the router's
  "crossing that runs" (01-08's cancelled ferry).
- **(c) Longer bridges.** Spans beyond a log's 8 m: a pier in the stream, or a two-log span on a
  trestle. Truer to towns later, but dearer, and still sited only by wades unless (b)'s counting
  comes with it.
- **(d) Low water.** A reach is waded where today's flow is at most 3 m³/s, whatever its mean.
  Cheap (the walking grid already reads today's discharge), but a river of 16.9 m³/s mean would
  have to fall below a fifth of it, which this probe did not measure on the demo's climate.
- **(e) Swimming.** A person crosses an unfordable river swimming, slowly, carrying little and at
  some risk. Opens every bank to every walker, but a digging trip carries ore home, which swimming
  does not.
- **(f) Leave it.** The body is across a river nobody can cross; the ore would come by trade from
  the far bank, which the demo has no one living on.

## 4. Recommendation

**(a) now, and (b) as the vocabulary for the rest.** (a) removes a way that does not exist and
makes the record honest; it is small (the walking grid only) and needs no choice beyond accepting
that some banks stop reaching each other. (b) is the historical answer to a river of this size
(11-07's ferry; the dugout the engine already has) and is already decided in ADR-0029 §5, only
deferred, and the counting it needs (crossings wanted,
not only waded) is what any crossing over big water needs, bridges included. (d) and (e) are
cheap but do not reach this ore or carry it home; (c) can follow (b) once the counting exists.

## 5. What it changes

- (a): the walking grid where a big river enters the map (a few cells a world); routes, landmarks
  and the settlements' walking fields beside them; no saves or wire. It would need the smoke seeds,
  the demo's founding lines and a long run.
- (b): every world with a river too big to wade near people: who crosses, where they dig, gather,
  visit and trade; landings saved, a wire field, a content key or two (a landing's work, a ferry
  crossing's boarding minutes), an ADR amending ADR-0029 (boats) and the crossings' siting. A slice
  of its own, with a demo question: does Stonefield come to dig its copper?
