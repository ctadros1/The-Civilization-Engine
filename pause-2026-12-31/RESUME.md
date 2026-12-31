# Paused by the owner on 2026-12-31: how to go on

The owner (2026-12-31, 16:38 UTC): "Don't interrupt the agents that are working or end any runs, but don't start any
new work. After all the agents finish up, pause work." All eight lanes ended by about 22:15 UTC. Nothing was merged,
promoted or sent to the homelab after the order. Nothing starts again until the owner says so.

This branch is a backup of notes and scripts. It is never merged. `pending-records.md` holds the readings in full; the
scripts name paths of the machine they were written on.

## Where the branches stand

| Branch | Commit | State |
|---|---|---|
| claude/claude-development | f4cd1f99 | the last promoted version, unchanged |
| claude/claude-verification, claude/release-mends | f30211dd | release candidate: chain green, HELD by Gate C (below) |
| claude/batch-1231e | e1c086a3 | next batch; records only so far |
| claude/why-slower | f5434a8e | done, doubted: exact speed mends, and saves that would not load |
| claude/why-posts-fall | 1cea51ee | done, doubted: posts of two-storey houses |
| claude/homes-scenes | 22a0e812 | done, doubted: rooms' walls and rafters |
| claude/hunger-moves | 1ab00acf | done, doubted: scenes only |
| claude/mill-town-hunger | 912f0915 | done, doubted: grain brought is no harvest |
| claude/mill-weighing | dba62b0c | done, doubted: the freeze, and the tolls |
| claude/machine-work | c811fda4 | done, doubted: the no-go stands |
| claude/make-what-is-short | 8493850a | done, doubted: metal by the kilogram |
| claude/a-payment-weighs | 55eb4bc6 | tests green; its three years are not yet read |
| claude/wip-arms-by-content, wip-terms-stay-true, wip-beasts | | unfinished work of three waiting lanes |

## Order of work

1. **The release.** Gate C on 32 more villages (run 52889587262) says by its own rule: the late-summer mend 5f199c8c
   stays, but food held at the year's end is 4.0 % (valley) and 5.2 % (coast) less in household days, tolerance 4 %,
   with and without the mend. Trace it, beginning at the harvest row (artifact 18357328319, kept until 14 January 2027).
   No tolerance is moved. Whether f4cd1f99 has it too is unknown.
2. **Batch 1231e.** Merge in this order: why-slower, why-posts-fall (storeyed posts then take one storey's height in
   post_in_proportion and at_hand), homes-scenes, hunger-moves, mill-town-hunger, mill-weighing. All of them touch
   PROJECT_PLAN.md. Trace the two field_walk:: reds (red on the batch, green in the release). Run upkeep, homes, made_of,
   letting, letting_go, people, doors, salvage, settlements, mill_town, mills, then the chain, then the paired dashboard.
   No chain or dashboard of this line before why-slower is in: its saves would not load.
3. **Homelab runs that are ready:** doubt118/homelab-run.sh (speed, at most 1.35 times the release);
   millworth/run-2.sh (ten worlds with mills); the mill town reading on 912f0915 AND 74a60591; the payments reading
   again with one target folder a side (its first script shared one, so nothing was compared).
4. **Machines:** merge machine-work with make-what-is-short, set head= in machine/run.sh, send the second trial.
5. **Waiting lanes:** r-arms.js, r-terms.js, r-feed.js; then time left over in a household's day (task 121).
6. **Ways that get better (90f6a47b):** the half for smelting copper and burning charcoal goes once to 200 h; trace
   doors::people_who_fire_kilns_and_burn_charcoal_try_at_iron_within_a_season_without_copper on 1231e.

## Questions for the owner

1. Lifetime discounting: confirm it, before the electric slice (B08) joins a batch.
2. Who may own a machine: several households, a workshop, a town?
3. Does a beginner's machine count as half a standard one?
4. Two new wants, "clear sight" (spectacles) and "something to read" (books)?
5. Should the default founders bring lentils? (Recommendation: no.)
6. Is a second spring with nothing to spare what founding should feel like?
7. Pots: do founders bring something to keep food in; do people want everyday pots?
8. May failed laws become a yearly count after two years, and floods that touched nobody only be counted?
9. Metal by the kilogram: two small additions to what was approved; keep them?
