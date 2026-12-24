# Design briefs

A milestone's design starts from briefs: each reads a group of research reports in full and
digests what they say for TCE, with citations to report sections (`04-09 §5.3` is section 5.3 of
`research/04-people/09-criminology.md`). The design then takes its decisions in the ADRs
(`decisions/`) and the plan's decision log (`PROJECT_PLAN.md` §9).

A brief is an input, not a decision. Where a brief and an ADR or the plan differ, the ADR or the
plan wins. Check a brief's citations against the reports before relying on one.

| Brief | Milestone | Covers |
|---|---|---|
| [m4-governance.md](m4-governance.md) | M4a | Notables, the `Deliberator`, constitution primitives, succession, the law pipeline, labels |
| [m4-crime.md](m4-crime.md) | M4b | Theft, discovery and community response, the watch, cases without courts, punishments as obligations, policies and compliance, corruption v0 |
| [m4-factions.md](m4-factions.md) | M4c | Ties and grievance, news and rumour, opinion and norms, factions, petitions to revolts, god tools |
| [m4-observer.md](m4-observer.md) | M4 | Notes on god tools, dark content, reference simulations and validation, kept for the synthesis |
| [m5-settlements.md](m5-settlements.md) | M5a | Founding groups at setup, splinter founding, migration and leaving the map, the migration wave, roads and bridges, the compute budget |
| [m5-diffusion.md](m5-diffusion.md) | M5b | Carriers between settlements, techniques and style through contact, provenance, the roof-style demo |
| [m5-trade.md](m5-trade.md) | M5b | Who carries goods and why, price reports, convergence to a band and its row, money between settlements |
| [m5-relations.md](m5-relations.md) | M5c | Knowing a neighbour, views of a polity, treaties as two laws, tribute short of conquest, enclosures, emblems |
| [m6-health.md](m6-health.md) | M6a | Water sources and use, groundwater, springs and wells, waste and contamination, diseases and episodes, tending, what people notice and suspect, responses |
| [m6-fire.md](m6-fire.md) | M6b | Ignition and spread between buildings, fighting fires, floods and storms on what people built, rebuilding and building codes |
| [m6-war.md](m6-war.md) | M6c | Raids and war as choices, fighting and its losses, sieges, surrender and annexation, the fortification kit |
| [m6-observer.md](m6-observer.md) | M6 | Incidents in layers, episodes and typed links, aggregates, coverage lenses, hazard god tools, the chronicle by episode |
| [m7-elections.md](m7-elections.md) | M7 | Offices with terms and selection methods, councils with seats by amendment, elections as chosen steps, coalitions, parties as a label, the republic label |
| [m7-capture.md](m7-capture.md) | M7 | Duties and embargoes as laws, guilds as factions of a shared stake, privileges, corruption and patronage as specific choices, capture as amendments |
| [m7-courts.md](m7-courts.md) | M7 | Forums named by law, procedure, precedent as the saved case, limits and judicial review, carrying out rulings |
| [m7-money.md](m7-money.md) | M7 | Credit in goods, pledges and defaults, keepers and store lending, money's worth to its holder, metal, minting and debasement |
| [m8-scale.md](m8-scale.md) | M8a | The gap measured, local searches made exact, constant factors, routing for a city, parallel and exact, Accelerated at scale, the host and crowds |
| [m8-transport.md](m8-transport.md) | M8b | Ways as records, modes from techniques, boats on reaches, congestion at bottlenecks, goods in transit, ways as public works, grading |
| [m8-planning.md](m8-planning.md) | M8c | Plans as laws, land assembly, allotment, compliance, zoning by use and nuisance, land value from what is paid |
| [m8-building.md](m8-building.md) | M8d | Frame grammar v3, techniques that open structural systems, lateral margins, earthquakes as an observer tool, buildings a polity raises |
| [m9-lod.md](m9-lod.md) | M9 | A resolution per settlement that keeps every person, the household day, switching, many settlements, time skips, the climate tool |
| [m11-power.md](m11-power.md) | M11 | Electricity on what M10 built: a dynamo on a wheel or engine, a wire laid like a gas main, a radial tree dispatched by the hour, light and power by wire, who builds and pays |
| [m11-movement.md](m11-movement.md) | M11 | The combustion engine as a component, motor vehicles on the ways, transit as posted runs, the telegraph as messages between offices |
| [m11-building-waste.md](m11-building-waste.md) | M11 | Frames of steel and concrete and their materials, fire on metal; the heap's ash, residues as goods, tips, the refuse round, the destructor |
| [m12-deliberator-viewers.md](m12-deliberator-viewers.md) | M12 | An optional model deliberator choosing among the kernel's moves, providers and the backend, saved answers; viewers beyond this machine with roles |
| [m10-power.md](m10-power.md) | M10 | Mechanical power as a local service (wheels, then engines), fuel as goods, iron at scale, the works |
| [m10-rail-gas.md](m10-rail-gas.md) | M10 | Rail and gas light |
| [m10-services.md](m10-services.md) | M10 | Capability rungs for industrial services; healthcare and education as full services |
| [m10-money.md](m10-money.md) | M10 | Receipts, notes and fiat money: acceptance from onward exchange and from dues |
| [backlog-c-salvage-sewage.md](backlog-c-salvage-sewage.md) | Backlog C | Salvage beyond recipes, the sewage farm, sewers that wear, block, break and are mended (ADR-0044) |
| [giving-up-plans.md](giving-up-plans.md) | §8 24 to 31 | Giving up as a household's plan: when it reconsiders, where it goes; its unsourced priors read (§10) |
| [bounded-hire.md](bounded-hire.md) | §8 24 | A seeker of work weighs the offers within reach of what it knows (farm hiring) |
| [hungry-outlook.md](hungry-outlook.md) | §8 27 | A household whose outlook is short reconsiders its plan whatever its depletion (chosen and built) |
| [tip-capacity.md](tip-capacity.md) | §8 28 | A tip's capacity from its footprint, a full tip, the `refuse_to_tip` law (chosen and built) |
| [unseen-neighbours.md](unseen-neighbours.md) | §8 28 | Settlements seen from afar along a sight line; (a) built, the rest the owner's |
| [carrying-sheaves.md](carrying-sheaves.md) | §8 28 | Sheaves carried home in loads before threshing (chosen and built) |
| [destination-crowding.md](destination-crowding.md) | §8 29 | Where giving-up households crowd: (f), (a) and (d) approved in principle (2026-12-10) |
| [destination-crowding-calculation.md](destination-crowding-calculation.md) | §8 37 | The corrected crowding calculation: spare beyond the wait, room among believed claimants, goods left weighed once, belief records and their ageing; returned for approval |
| [first-contact-research.md](first-contact-research.md) | §8 29 | Research note: how hamlets beyond daily reach first come to know each other |
| [blessing-fortunes.md](blessing-fortunes.md) | §8 31 | Blessing or cursing a household's or a firm's fortunes: for the owner |
| [remove-deposit.md](remove-deposit.md) | §8 31 | Removing a resource deposit as a god tool (built) |
| [route-cache-across-wear.md](route-cache-across-wear.md) | §8 29 | Keeping routes across a day's wear (measured and dropped) |
| [dashboard-grades.md](dashboard-grades.md) | §8 31, 32, 35 | Grades for the Floods and storms, Harvest margins, Land, Travel, Justice and Vital rates rows: for the owner |
| [notables-tier-reach.md](notables-tier-reach.md) | §8 31 | Whom the notables' tier brings to weigh moves: a weekly rota of the rest, for the owner |
| [precautionary-carryover.md](precautionary-carryover.md) | §8 32 | Food carried beyond the year: built and measured, no effect on world 1's fall; not adopted |
| [arson-by-raiders.md](arson-by-raiders.md) | §8 32 | Raiders who set a fire: a band holding the field may burn for a grievance; proposed, the owner's choice |
| [seed-for-sowing.md](seed-for-sowing.md) | §8 31 | Seed for a household that has none: from its own grain at the window, asked of neighbours as a loan in grain, later from the common store |
| [ore-across-water.md](ore-across-water.md) | Backlog A (M11d) | Ore near on the map but across a river nobody wades or bridges: the way round the map's edge, ferrying one's own across; for the owner |
| [protected-seed.md](protected-seed.md) | §8 31, 36 | How much seed a household protects from the quern in hunger and keeps at threshing: the seed for the ground it means to crop, not for all the ground it holds; addendum (2026-12-05, §5; built, taken (2026-12-06)): once that ground is sown and the window has closed, its seed is eaten in a famine at the same hunger, as the harvest it waits on brings the next sowing's seed |
| [partial-sowing.md](partial-sowing.md) | §8 36, 37 | A field partly sown at the window's close keeps its sown share as a crop (one field with a sown share; saves 222 with a migration); research and design note, returned for the owner's approval (2026-12-10) |
| [ferry.md](ferry.md) | §8 35, 37; owner's decision of 2026-12-10, item 5 | Across a river nobody wades, in stages: crossings wanted recorded (1), ferrying one's own across in one's own boat (2), the household's loads and people (3), a ferry kept for others (4); design returned for approval (2026-12-16) |
| [cooking-fuel.md](cooking-fuel.md) | §8 37 | Cooking fuel apart from the fire kept in: a household's reserve of its next day's dishes, the fire let go before the meal (the lean hearth), the hearth's keep and the oven; no save change; design and ADR-0033's proposed amendment returned for the owner's approval (2026-12-16) |
| [deferred-mechanisms.md](deferred-mechanisms.md) | §8 23, 37 | Three ADR-dependent mechanisms as designs (the owner's decisions of 2026-12-10, item 12): a boat or cart owed to an heir until a way brings it, a hired hand paid the wage agreed at the offer, a durable valued over its discounted life; design only, returned for approval (2026-12-16) |
| [salvage-trades.md](salvage-trades.md) | Backlog C | Salvage picked to sell: a household with no use for scrap or ash picks it when others of its settlement want it, as a tool is made to sell (ADR-0038 §6, ADR-0044 §2); approved 2026-12-10 and built 2026-12-17 (`claude/salvage-sale`; plan §9 "Salvage picked to sell") |
| [start-technology.md](start-technology.md) | §8 33 | A world created with a chosen known-technology set: a content start adds techniques (and skill ranges) to what founders bring, chosen in the Create dialog; tools follow by the existing rule, the rest emerges (plan §2, §9; ADR-0008 §1); proposed, the owner's choice |
| [lightning.md](lightning.md) | §8 34 | Lightning as a cause of fire: thunder on warm wet days from the weather's own key, each roof struck by its collection area (IEC 62305-2, research 03-09), catching by its covering and the fuel's dryness; nobody to blame (ADR-0022 §3); proposed, the owner's choice |
| [culture-priors.md](culture-priors.md) | §8 34 | Culture priors for founding groups: a content culture chosen per group in the Create dialog offsets the profile's priors (value and norm-endorsement means, the share bringing each ideology, the tradition its way of building is drawn around) for founders only; those born later draw as today (04-03 §2.3, 06-05 §3); proposed, the owner's choice |
| [what-machines-cost.md](what-machines-cost.md) | M11; breadth-first K01 | What every tool, engine and vehicle costs in hours from the ground up, what it saves one family and ten, and which could be wanted by whom (built 2026-12-24) |

The M4 briefs were written on 2026-10-07 for the M4 design (plan §9, "M4a design"); the M5
briefs on 2026-10-09 for the M5 design (plan §9, "M5 design"); the M6 briefs on 2026-10-10 for
the M6 design (plan §9, "M6 design"); the M7 briefs on 2026-10-15 for the M7 design; the M8 briefs on 2026-10-17 for the M8 design (plan §9, "M8 design"). Briefs named for a
plan §8 list were written under standing authority from 2026-11-01 on; each opens with its status. The M5 briefs' bridges (in the settlements brief) are
designed with M5c's works.
