# ADR-0018: Several settlements: identities, residence and movement

Status: Accepted
Date: 2026-10-09
Milestone: M5a

## Context

Until M5 a world is one settlement in practice. A family the observer sends more than 600 m
from a lived-in hearth founds its own (`SPAWN_JOIN_M`), but the two never meet, trade or know of
each other. A household that gives up leaves the world (`life.rs::leave`), and so does an exile.
Partners, trade, company and learning are found only within one's own settlement. Until this
milestone even company at the hearth was not: `hearth_company` gathered everyone whose target was
"the hearth", whichever settlement's it was (fixed with a test before this design).

M5 (plan §7) asks for 2–3 settlements, founded at setup and by splitting, with migration between
them, roads, trade, diffusion through contact and relations between their polities, at 3–8k people
(plan §4.3). How settlements, residence and moves are identified and saved is expensive to reverse:
every later M5 piece (trade, diffusion, treaties) reads it, and M6's conquest and secession will
change it.

Reports read: 05-06 (migration), 10-01 (site selection), 10-02 (urban scaling), 01-03 (multi-rate
time), 01-08 (routing at scale), 09-16 (information flow), 07-02 (technology diffusion) and 11-02
(style evolution), digested in the M5 briefs (`docs/briefs/m5-settlements.md`,
`m5-diffusion.md`, `m5-trade.md`, `m5-relations.md`). Their main points:

- **Households choose.** Migration is a household choosing among plans it can carry out, not a
  flow toward the most attractive place (05-06 §5.1; 10-01; 10-02 §2.3). Wanting to leave and
  being able to are separate (05-06 §1.2). The moving party is a household, not one roll per
  member (05-06 §1.2).
- **Founding is a project.** A coalition drawn from real relationships founds in stages and can
  fail (05-06 §1.3, §5.2; 10-01 §1.5, §5.2). No population threshold splits a village (05-06 §1.3;
  10-01 §1.5).
- **No world truth.** Choices use remembered or reported conditions; a place nobody has seen or
  heard of cannot be chosen (05-06 §5.1; 10-01 §5.3).
- **People are conserved.** ΔN = B − D + I − O for each settlement; people in transit stay
  counted; an off-map reservoir must be explicit (05-06 §1.1). Settlement sizes are outputs,
  never controllers (10-02 §6.2, §6.4).
- **Separate identities.** Site, community and political identity need their own identifiers,
  and abandonment is a process (10-01 §1.8, §5.1; 10-02 §6.1).
- **Order must not choose.** "Do not let entity update order decide which settlers receive the
  best land" (10-01 §5.5).
- **One model.** One authoritative model at every speed and camera position; coarsen execution
  time before people or causal state (01-03 §1.1, §4.1). Turning one person into hundreds, or
  letting a performance ceiling become a demographic rule, is forbidden (10-02 §6.4). The plan
  agrees: everyone is simulated in full through v1 (§4.5).

## Decision

### 1. Settlements are permanent records; each has its own polity

- A settlement's record is never deleted. It gains:
  - **its parent**: the settlement its founders came from, if they came from one;
  - **how it was founded**: a founding group at setup, a family the observer sent, a migration
    wave, or a coalition of households already in the world;
  - **when it was abandoned**: the day its last resident left or died, if it was.
- An abandoned settlement keeps its name, hearth, fields and buildings on the land, as ADR-0004
  and ADR-0007 already keep them. People who later settle there found a new settlement on the
  same ground; the old record keeps its history.
- **One polity per settlement** (ADR-0013 §1 stands). A settlement founded by people of another
  polity founds its own, under a copy of the constitution its founders lived under when they
  left: the body, its rule and the offices, without holders, laws or history. A settlement founded
  by newcomers from off the map founds under the content's founding custom, as now. A polity over
  several settlements (jurisdiction over distance) is not built.

### 2. Residence is the household's settlement; presence is where one is

- A person's **residence** is their household's settlement, and their polity is its polity
  (ADR-0013 §1: membership is residence).
- **Presence** is where their trip or activity has them. A visit, a trading trip or work for a
  neighbour's workshop never changes residence, household or membership, and never triggers the
  loss checks that leaving does (ADR-0008 §5).
- Residence changes only when a household moves (with all its members), when a person joins a
  household of another settlement (marriage), when a coalition founds, or by exile. Each change is
  appended to the person's **residence history**: settlement, since, and why (born, founding
  group, arrived, moved, married, founded, exiled, left the map). Saved.
- **Each settlement's hearth is its own.** The hearth target names its settlement, and company at
  a hearth is whoever is present there: its residents and any visitors.

### 3. People are conserved, and off the map is an account

- For each settlement and year, the accounts are births, deaths, arrivals by origin (a named
  settlement or off the map) and departures by destination (a named settlement or off the map).
  They are **derived** from the residence histories and the records of births and deaths, which
  are kept forever (ADR-0003), never kept beside them as a second truth.
- The hard check, in tests and on the dashboard: every living person's last residence is their
  household's settlement, everyone who died or left has a closed history, and for every
  settlement B − D + I − O equals the change in its residents.
- **Off the map is an account, not a place.** It records who left the map and who came from it:
  sent families, waves and the agitator. Nobody returns from it in M5, and it holds no stock to
  draw people from; a wave's people are new people, counted as arrivals from off the map.
- **Leaving the map keeps its meaning:** the household's people are no longer simulated and
  their records keep the day they left. What it promises stays the content prior it has been
  since M4a slice Z, now weighed beside the places the household knows.

### 4. Households know places only by contact

- Each household keeps the places it knows: a settlement, when it was first and last heard of,
  how (founded together at setup, seen, kin there, visited, told), and its impressions of food and
  land when last heard, from what a member saw or was told. Saved.
- A choice may name another settlement only if the household knows it. No choice reads another
  settlement's truth (its stores, prices, laws or numbers); impressions come only from what
  members saw or heard.
- Claims about another settlement cross only with people, at a hearth or at home, under ADR-0016
  §3's rules unchanged.

### 5. Where to live is a household's choice among plans it knows

- The moving party is a household, or a couple forming one. It chooses among the plans it knows:
  stay, join a known settlement, found with others, or leave the map. Each is scored in its own
  units: the food it forecasts there against here, kin and ties near, grievances held against its
  own polity, and the work of breaking fields and building before the first harvest. The walk
  counts once, as the work and hours it costs, never as a second distance penalty (05-06 §5.1).
- A household reconsiders at events (a household formed, an inheritance, land short at the yearly
  allocation, a refused petition) and once a year on a keyed day; one out of food reconsiders
  daily, as it does now. Reconsidering is not moving.
- **Founding from within the world is a coalition,** a saved project: its organizer, member
  households, the site chosen, goods set aside, a stage (forming, scouting, moving, camped,
  established, failed) and the dates of each. Members stay who they are. A coalition that fails
  dissolves, and its households choose again, which may mean going back. The settlement's record
  is written at the first night in camp.

### 6. Founding groups at setup are placed together

- A new world takes 1–3 founding groups. Each is a band of its own: its own founding way of
  building (keyed by band) and kin only within it.
- *Amended 2026-12-17 (a candidate held until measured; brief `docs/briefs/culture-priors.md`,
  the owner's decisions of 2026-12-10, item 10):* each is a band of its own: its own founding way
  of building (keyed by band), kin only within it, and, when the world is created with one, a
  content culture whose priors its founders are drawn under: value and norm-endorsement means,
  each moved by at most half its spread, and the share bringing each ideology. A culture is a
  prior on how founders are drawn, never a state: it is let go once they have drawn, those born
  later or sent from the wider world draw about the content's priors, pulled toward their
  parents', and a settlement's culture stays derived. A save names each group's culture (schema
  231), and one whose culture the content lacks is refused.
- Their sites are chosen together. Each group draws candidates as `choose_site` does, and one
  joint assignment is drawn over the summed scores of the assignments whose fields' reaches do not
  overlap, so the order in which groups are listed cannot decide who gets the best land.
- Whether the groups know one another's sites when they arrive is a setup choice.

### 7. Detail stays whole; searches stay local

- Searches for other people (a deal, someone to ask, company, a gathering's members) look within
  the searcher's settlement, or among those present where the search is about presence, so cost
  grows with the settlements rather than the world.
- Lower detail for settlements nobody watches is not built (01-03 §1.1–1.2, §4.1; 10-02 §6.4;
  plan §4.5). Speed work on route searches that changes digests once (landmark bounds) is
  recorded in §9, not here.

## Consequences

- Trade (M5b), diffusion (M5b) and relations (M5c) build on one notion of where people live and
  what they know of other places, and none of them may read another settlement's truth.
- Every move, marriage and founding is explainable from saved records: the residence history says
  who went where and why, and the accounts reconcile.
- Visits can carry ties, claims, ideologies and opinions between settlements by the existing
  mechanisms, and only visits, moves and marriages can.
- Harder: every place that treats "the settlement" as the world's only one must now say which.
  Searches, the hearth, the gathering and the market already key by settlement; the slices find
  the rest by test.
- Forbidden: a settlement-wide flag copied to arrivals; a destination nobody knows; a migration
  flow or gravity term; a population threshold that splits a village; a person who is in two
  settlements at once or in none; a polity governing a settlement other than its own.

## Alternatives considered

- **A flow model between settlements** (gravity, attractiveness): rejected by 05-06 §5.1 and
  10-02 §2.3; it moves numbers, not households, and the first slightly better place absorbs the
  world (05-06 §5.3).
- **Splitting a village at a size threshold:** no report gives one, and fission sizes are test
  ranges, not hazards (05-06 §1.3; 10-01 §1.5).
- **A hamlet in its parent's polity** (10-01 §5.1 allows it): needs jurisdiction over distance,
  which ADR-0013 deferred; M6's conquest, federation and secession are where it belongs. Each
  daughter founding its own polity is reversible later by adding several settlements to one.
- **An outside world with stocks of people:** an unbounded source makes migration a tap
  (05-06 §1.1); the off-map account keeps the books without one.
- **Lower detail for unwatched settlements:** it removes the famines and migrations M5 needs and
  makes outcomes depend on the camera (01-03 §2.2, §4.1).
- **Residence per person apart from the household:** only workers sent away need it, and there is
  no wage work between settlements yet (05-06 §1.2).

## Revisit when

- A polity governs more than one settlement (M6: conquest, federation, secession).
- People stay away overnight, or work away for seasons (residence apart from the household).
- The map gains an outside world with stocks and prices (trade or migration beyond the edge).
- Aggregate settlements arrive (M9), when presence and detail may part.

## Amendment (2026-11-28, the owner's choices on the giving-up brief): where a household that gives up goes, slice 1

Decided by the owner (2026-11-28, "go with your migration recommendations"; plan §9), from
`docs/briefs/giving-up-plans.md` §9.

**§3, off the map.** Off the map stays an account, not a place, a stock or a destination: nobody
comes back from it and nothing draws from it. What changes is how a household comes to leave by it:

- **Exits are connections a household knows**, never edges the walking grid can route to. A
  household knows an exit (an edge cell) only through what it holds: a member's walk that came
  within sight of the map's edge there; the edge it came in by (a sent family's or a wave's
  household, the edge nearest where it was set down, as a wave's edge is); or word of it told at
  the hearth, by the places' chance of telling. The record (cell, how, teller, first and last day)
  is saved per household and goes with it as its places do. Founders placed at setup came in by
  no recorded way.
- **Each known exit is screened as any plan is** (below), on today's walking grid: one across an
  unfordable river, a flooded strip or out of a day's reach is not a way out tonight.
- **Off-map is eligible in the emergency only when no internal plan is believed viable**:
  staying, a known settlement within or beyond the day's bound, or one whose reachability is
  unknown. A reachable destination too far to walk to in a day still counts, and still keeps the
  household from the edge. Beyond the map is believed at a content prior (`outside_fed`,
  `outside_weight`), wider than a lived-in place's, with no kin, ties or raids.
- **Leaving is lived**: the household walks to the exit carrying what it can, and is booked off
  the map (its records closed, its goods departed, its land handed over) when its last member
  still on the move reaches the edge.

**§5, where to live.** A household out of food reconsiders daily as before, but reconsidering is
not leaving: a draw under the hazard means it **reconsiders tonight among screened plans, staying
among them**.

- Plans: staying; each known settlement lived in; each known exit (as above). Every plan but
  staying passes a physical screen first: a route on today's grid; the members who cannot walk
  (under the walking age, ill or hurt, or worn past the collapse depletion) carried within the
  carriers' loads with the walk's water; food it holds and can carry for the walk; and no carrier
  worn past the collapse depletion by the walk's end.
- Beliefs are the household's own: a dated impression of the share fed at a place, a member's
  sight or a report told with its original date, discounted by `told_share` and drawn back to a
  content prior `prior_fed` as it ages. A place known only by word is the prior, never no food.
- Each plan's coverage of its need to the first harvest it could bring in there counts what it
  carries beyond the walk's food (the walk charged once) and its access to others' spare, which
  kin and ties raise. A plan is believed viable when its coverage at a pessimistic reading
  reaches a content share. Staying stays eligible whenever it passes the survival screen (the
  owner's call of 2026-11-25); a plan far below the best one's pessimistic coverage is dropped; a
  fixed-temperature keyed draw chooses among the rest. Households reconsider in id order, and one
  that drew an exit is weighed once more after the night's others, kin and ties who chose a move
  counted where they are going.
- **The move is charged and lived within one day.** A move whose walk, at the slowest carrier's
  pace, fits the day's light from first light (at most `walk_hours_day`) is walked the next day
  as an ordinary activity, *moving house*: carriers at its effort, the carried at rest, the
  day's work forgone. Its record, residence, land and carried goods change **on arrival** of the
  last member still on the move, through a small saved pending move (the seed of a later journey
  record), so the accounts agree with where people belong at every minute. What it cannot carry
  (after the carried, the walk's water and food for the horizon, other goods by worth a kilogram)
  is left, booked as abandoned. A move every member abandoned on the way turns back. A move beyond
  the day's bound is not made: the household stays, held by the bound.
- Ordinary moving (the yearly and event reviews) is unchanged. Households that split, founding
  by those who give up and ordinary off-map plans are later slices.

## Amendment (2026-11-30): a short outlook is a reason to reconsider

Decided by the owner (2026-11-30, "go with your recommendations on all four briefs"; plan §9),
option (a) of `docs/briefs/hungry-outlook.md`.

**§5, where to live.** A household reconsiders among the same screened plans (slice 1's: staying
always among them, the physical and survival screens, the keyed draw) not only when its hazard of
giving up fires but also when its **outlook is short**, whatever its depletion: its food in hand,
its share of others' spare and any relief it may ask the common store for, against the wait to its
next harvest (as the hazard reckons them), covering less than `outlook_short` (0.5) of its need
over the wait. The hazard's door, out of food and worn into the body's reserve, stays as it was
and keeps the households out of food (under a day's need): the outlook is a second, earlier door
to the same choice for a household **with food in hand**, so it weighs leaving while its members
can still walk. Reconsidering is still not leaving: with food in hand most stay. A household may
reconsider on its outlook at most once in `outlook_review_days` (7): only on the nights of its own
phase of that period, a phase keyed on the world's seed and the household, and only once its
people have lived where they live for that period (from their saved residences: a move makes a
new household, and the week runs from the move). The cool-down is so a function of saved state and
the day (ADR-0011 §4). Both are content priors (content API 240, NUDGE in plan §9). **No save
change**: nothing new is kept.

Why the two limits (measured 2026-11-30, plan §9): without them the door also took households
out of food, which the hazard holds back by depletion and a daily rate, and re-asked newcomers
within days of a move (the move's new household had a new phase). A newcomer arrives with what it
could carry and no harvest of its own, so its staying reads near nothing against the beliefs it
moved on, and it went again, often back; in the famine-wave scene that churned the valley empty.

## Amendment (2026-11-30): a settlement is seen by its hearth smoke along a line of sight

Decided by the owner (2026-11-30, "go with your recommendations on all four briefs"; plan §9),
option (a) of `docs/briefs/unseen-neighbours.md`, with its distance (3 km) and with exits kept on
the 500 m sight.

**§4, households know places only by contact.** Seeing a settlement stays a contact, and it now
reaches as far as its hearth smoke and roofs can be seen. As before, a walk passing within
`places.sight_m` (500 m) of a lived-in settlement's hearth makes it known, whatever the ground
(homes close by). Beyond that, a settlement the walker's household does not know yet is seen from
a point along the walk within `places.smoke_sight_m` (3,000 m) of its hearth when the line of
sight clears the ground between: from an eye `eye_height_m` (1.6 m) above the walker's ground to the
top of its smoke, `smoke_height_m` (10 m) above the hearth's ground, the line marched a cell at a
time over the map's elevation. The walk is looked along every few cells, and a household learns
the place as seen (`PlaceHow::Seen`) on the day it walks. Settlements a household knows are not
looked for this way, so the work falls to the years before neighbours know each other. Nothing is
kept: whether a point sees a hearth is a function of the map and the hearth (ADR-0011 §4), so
there is no save change. `sight_m` keeps its other job, the map's exits a walk makes known (the
giving-up slice's `edge_in_sight`), which this leaves unchanged. The three values are content
priors (content API 241, NUDGE in plan §9): no source gives a distance at which a village's smoke
is seen, and the smoke's height has no source.

Why: founding groups that camp more than about 5 km apart never came within 500 m of each other's
hearths on daily walks, so on open ground an hour and a half apart they lived fifty years unknown
to each other (the brief §1: the dashboard's worlds 2 and 5). A wider `sight_m` alone would see
through hills and bring the map's edges in sooner. The brief's per-settlement viewshed was not
needed for the cost: the line is tried only for unknown settlements within reach, and stops at the
first blocking cell and the first sighting (plan §9 gives the timing).

## Amendment (2026-12-01): vehicles pulled are carrying capacity when giving up

Building the owner's choice of 2026-11-28 (`docs/briefs/giving-up-plans.md` §3.2, §9.4: "Capacity
is `carry_kg` (20 kg) for each able member not pulling a vehicle, plus each vehicle that a way
would bring (the `vehicles_move` test) and an able member pulls", and "Under §9.3(b) this happens
at arrival, and only for a vehicle someone pulled"), gated on the hungry outlook, which the owner
answered on 2026-11-30 ("go with your recommendations on all four briefs"). Details decided by
Claude under standing owner authority (2026-12-01; plan §9).

**§5, where to live: the carrying test.** A plan to a settlement counts the household's made boats
and carts that a way would bring today to the settlement's hearth (`way_home`, the test
`vehicles_move` uses: a boat to a bank near it where the water carries it, a cart along a way for
its wheels) and that carry more than a back (`carry_kg`). Its able members (the carriers) take
them largest payload first, one each. The party carries `carry_kg` for each carrier not pulling a
vehicle plus the payloads of those pulled, and the carried, the walk's water and its food come out
of that. A plan to an exit counts no vehicle (slice 1). A made motor cart counts where the
household holds the fuel its drive to the hearth burns (`drive_home`, `vehicles_move`'s test, each
besides the drives of those before it), and an able member drives it in the same order. Its payload
counts whole in place of the driver's back; the trip's fuel rides in it and comes off the room
first with the water. A boat's paddler arrives with the walkers; the water journey's own timing is
a later slice's.

**§5: arrival.** The vehicles pulled, and who pulls each, are kept on the saved pending move. On
arrival the household keeps what the arrived carriers' backs and the vehicles pulled there carry:
those whose puller arrived, still the household's and made, and that a way would bring to the
door of the home it is given there (a motor cart, where the household still holds that drive's
fuel). That home is sited on arrival, before what is carried is reckoned, so the payload counted
and the vehicle moved always agree; the plan was weighed by the way to the hearth, since the home
is not sited until then, and a vehicle whose way reaches the hearth but not the door is not
counted and stays (plan §8 29, second item, as first built the arrival tested the hearth, and
such a vehicle's payload came without it). A driven motor cart's fuel is kept apart from the
goods packed, never left, and burnt as it is driven to the new door. Only those vehicles go with
it to its new home. Every other vehicle, including one nobody could
pull, one whose puller never arrived and a motor cart without its trip's fuel, stays where it
stands, in the old household's name. Ordinary moving (the yearly and event reviews) still takes every vehicle a
way would bring, as before.

**Saves stay 221** (unreleased): the pending-move table appends `has_pulled` and `pulled` (vehicle
and puller). A save without them loads every move under way as pulling nothing.
