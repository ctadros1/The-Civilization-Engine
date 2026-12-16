# Brief: keeping routes across a day's wear

Status: **measured and dropped** (2026-12-03), decided by Claude under standing owner authority.
Measured first: every route kept would be none. See §7.
Source: plan §9 "The harvest window profiled" (2026-12-02) and §8 29, eighth item. Related:
`m8-scale.md` (sizing the route cache, reverse fields), which this does not change.

## 1. Why

In village500's harvest windows (days 182–191 and 272–281), the giving-up screen's route
searches are the largest single cost: 12.9 % and 11.2 % of each day's instructions. That is
2,551 searches in ten days, about 2.6 M instructions each, and every night's searches are new.

The reason is that `sync_routes` clears the whole route cache (`routes`, `routes_old`) whenever
the walking costs' revision moves, and worn ground moves it every day. Field reaches (`homes`)
and landmarks already survive such a change wherever the wear tiles they read are unchanged.
Routes do not.

## 2. What a search reads

`NavGrid::search` (`civ-world/src/nav.rs`) finds the fastest route by A*, bounded below by the
top speed (`fastest`, from `trail_max`) and, where given, by landmarks built on the same wear.
Its result depends on three things.

- The walking cost of every cell it **generated**: those it expanded, and the frontier beside
  them. A cell never generated was never beside an expanded cell, so lowering its cost cannot
  lower any route the search could have chosen without first expanding a frontier cell whose
  bound was already no better than the route found.
- The **landmarks** that bounded it. These change only which of several equally fast routes is
  found, but they do change it.
- **`trail_max`**, through `fastest`.

The search is deterministic, so if none of the three changed, searching again returns the same
route, bit for bit.

## 3. The rule

A cached route, a "none" included, is kept across a new walking-cost revision only when all of
these hold:

1. No wear tile holding a cell its search generated has a changed digest.
   - `tile_digests`, as `sync_routes` already works out, compared against the generated cells'
     bounding box.
   - This is the same test `homes` uses on its `reach_box`.
2. The landmarks it was bounded by are the same ones still kept for that region (the same
   `Arc`).
   - Landmarks are already kept by their read tiles and reused from `spare`, so a region whose
     ground did not change keeps them.
3. `trail_max` is unchanged.
   - If it changed, everything is cleared, as today.

Every other route is dropped as today. The cache stays exact: a route kept is the one a search
would find again (ADR-0011 §4: a cache is a pure function of saved state).

## 4. What changes

- **civ-world:** `route_kept` and `route_with` also report the generated cells' bounding box.
  This could be an out-parameter or a field on `Route` and on the not-found results. No
  behaviour change.
- **civ-agents:** `CachedRoute` keeps that box, the landmarks' `Arc` (or none) and nothing else.
  `sync_routes` retains entries by the rule, as it retains `homes`.
  - `rebuild_indexes` still clears all, as after a load.
- **No save, wire or content change.** No simulation change: digest-equal by construction.

## 5. Gates

- Digest-equal against its parent on the four node3 bench worlds and both harvest windows (the
  saves at days 180 and 270).
- A node3 bench against M9 (ADR-0028 §1); the harvest windows timed under callgrind, before and
  after.
- A unit test in civ-world: a route kept, ground changed outside its box, searched again, equal;
  changed inside it, dropped.
- A scene in civ-agents: a household weighing the same place two nights running, wear changed
  elsewhere between, searched once.
- Fail-before: with the box test removed, a route through changed ground is kept and the scene's
  digest differs.

## 6. Risks

- **The box is coarse.** A long route's generated region spans many tiles, so few long routes
  will survive a day near busy paths. The payoff is largest for the routes the screen asks
  every night: home to a far settlement or an exit, through ground nobody walks. The first
  slice measures the share kept before building more.
- **A budget-exhausted search generated about 600,000 cells.** Its box will rarely survive.
  That is right, and costs nothing over today.
- **Memory.** Four numbers and a pointer more for each cached route.

## 7. Measured, and dropped (2026-12-03)

A scratch slice (`claude/route-keep-measure`, never merged) recorded each route search's box
of expanded cells, grown by one. At each clearing of the routes it counted those the rule would
keep. Village500 lived three times:

| Window | Routes searched | Box untouched |
|---|---|---|
| Days 182–192, from the day-180 save | 1,013 | 0 |
| Days 272–282, from the day-270 save | 1,224 | 0 |
| Days 1–90 | 7,007 | 0 |

**Not one route survives.** Every route starts at a home in the settlement, so its search always
expands cells in the settlement's own tiles. Those are the tiles people wear every day, so every
box is touched at every clearing. A finer test (each cell rather than a box) would fail the same
way: the cells beside a home are walked daily.

The cut cannot pay where people live, so it is not built. The screen's searches stay needed
work. A cheaper screen, for example trying the walk's straight-line bound before searching, would
change which plans pass, so it is not an exact cut and would need its own design.
