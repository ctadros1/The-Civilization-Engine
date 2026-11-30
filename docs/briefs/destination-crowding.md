# Brief: where everyone goes at once, and what a move leaves behind

Status: **proposed** (2026-11-30). This comes from measuring the hungry outlook (plan §9, "the hungry
outlook's churn measured and fixed"). Nothing here is built until the owner chooses (§5). Both are
properties of giving up's slice 1, not of the outlook rule, which only made them show.

## 1. What was seen

In ten famine-wave runs (`civ-host neighbours --years 4 --wave-year 1 --wave-households 20
--wave-months 1`) on the fixed outlook build:

- **41 % of moves by households with food in hand went back to the place they had left.** Most of
  them went to a place they had last seen fed on a visit.
- **The goods left behind are almost all goods other than food.** Across 606 arrivals, 262 t of other
  goods were left against 14 t of food. The median arrival left 307 kg of other goods and none of
  its food.
- A mover's chance of dying within 180 days was 42 %, against 36 % for a household that stayed with
  another plan open. The movers are chosen for the worst outlooks, so this suggests, but does not
  prove, that the moves cost lives.

## 2. Why (checked against the code)

- **A destination is weighed by how fed it is believed, not by how much it can spare.**
  - `giving_up.rs` `coverage(own, fed, access)`: of the need not covered by what is carried, the share
    covered there is the share fed believed there times the newcomer's access to what others could
    spare (`access`, rising with kin and acquaintances).
  - Staying is reckoned on the spare its own settlement actually holds now (`departures`, the
    hazard's reach).
  - So staying reads the truth at home and going reads a belief elsewhere. No plan counts how much
    there is to share there, nor how many others are heading for the same place.
  - When a famine hits a whole valley, every household reads the same fed neighbour, and they all
    go. The first arrivals eat its spare, and the rest find it gone.
  - A household that left a place records it as fed 0 (`saw_on_leaving`). One fresh sighting weighs 1
    against the prior's 2, so the place is still believed a third fed, and one visit resets it.
- **A move counts food left behind as lost, but not other goods.** Coverage counts only the food
  carried, so food that cannot be carried is lost. Other goods (tools, seed grain held as goods,
  stores) are left without being weighed (`leave_what_cannot_be_carried`, booked as abandoned).
  Their worth in hours of work a kilogram is already known (`value.rs`).

## 3. What the research says (to check before building)

- 05-06 §1.4: "Famine migration should respond to expected access to food, not only current
  hunger." Households "may send workers, seek relatives, sell assets, seek relief, or move
  together." It also warns that escape is not survival, and that crowding's toll should emerge from
  its causes, not from a modifier.
- That expected access at a place falls as others go there is my inference from the "expected
  access" wording. The research gives no figure or rule for it.
- 07-08 §1.8: in migration "households carry people, dependent animals, tools, and selected
  possessions. Allow them to abandon or sell bulky property." The reports do not say how a
  household weighs what it would abandon. Weighing it before going is a design choice, not a
  research finding.
- No figure is proposed here; any rule's numbers would be design priors, logged as NUDGE.

## 4. Options

### Crowding

- **(a) Divide the expected spare among those known to be going (recommended).**
  - A household knows which households of its own settlement have left for a place within the
    impression's half-life. The residence history is saved, so this needs no new state.
  - Its believed share fed there is scaled down by that crowding: `fed / (1 + going / households
    there)`.
  - Cost: a count per known place per decision.
- **(b) Make a fresh sighting of a hungry place count for more.**
  - Raise the fresh impression's weight against the prior. This is one content value, but it changes
    how every place belief ages, not just this case.
- **(c) Leave it.**

### Goods left behind

- **(d) Weigh what a move leaves behind (recommended).**
  - A plan subtracts the worth of the goods it cannot carry (`value.rs` hours a kilogram, converted
    to a share of the horizon's need at the household's own food per hour of work) from its value.
  - No save change.
- **(e) Leave it.** This keeps slice 1's §9.4(a) as approved: goods left behind are booked as lost
  but not weighed.

## 5. Choices for the owner

1. **Crowding:** (a), (b) or (c)? (a) is recommended.
2. **Goods left behind:** (d) or (e)? (d) is recommended.
3. **Records:** an ADR-0018 §5 amendment recording both, under the standing authority once 1 and 2
   are chosen.

## 6. Tests and gates, once chosen

- **Crowding scene:** two fed neighbours and a hungry settlement of ten households. With others
  already gone to the nearer neighbour, later households choose the farther one more often than in
  the same scene with nobody gone. Fail-before: without the crowding term, the choices match.
- **Goods scene:** a household with a cart's worth of tools and food for the wait stays, where the
  same household without the tools goes. Fail-before: without the term, both go.
- **Save and load:** a world saved the night a decision is due goes on alike.
- **Gates:** the famine-wave spread against the fixed outlook build's ten runs (reported, not graded),
  a node3 bench and a long run.
