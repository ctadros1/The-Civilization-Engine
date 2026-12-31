# Brief: four deferred mechanisms, proposed as designs

Status: **design only, awaiting approval** (2026-12-16). Written under the owner's decision of
2026-12-10, item 12 (plan §9, "The owner's decisions on the review of 2026-12-10"): "separate
concrete proposals for delayed vehicle inheritance (explicit ownership and delivery states); wage
agreements (favouring the terms accepted at the offer unless the contract is explicitly
contingent); valuing durable assets over their useful lives, consistently; sewage-farm workers'
exposure through a specified disease and exposure mechanism; and the other deferred service and
infrastructure mechanisms. These are design assignments, not permission to build every deferred
mechanism." The review that decision answered listed the four under "Mechanisms that need a new
ADR" (plan §8 37, "For the owner"), carried from §8 23's fourteenth, fifteenth, eighteenth and
nineteenth items. **Nothing here is built and no kernel code changed.** Each section ends with
numbered questions for the owner; a mechanism is built only once its section is approved.

Each section is self-contained: the gap as recorded, the research it rests on, the smallest
design that fits the kernel as it is (read on `claude/claude-verification`), what it does to
saves and the schema, acceptance scenes, what to measure, and the open questions. §5 lists the
other deferred mechanisms found that could be given the same treatment, without designing them.
Lightning, blessings, arson by raiders and giving up's later slices are left out: the owner keeps
them deferred (item 11).

**Schema numbers.** Saves stand at 221 (`civ_schema::SAVE_SCHEMA_VERSION`). Two designs already
waiting on the owner claim the next numbers: partial sowing (`partial-sowing.md`, 222) and the
crowding calculation (`destination-crowding-calculation.md`, 222, the second taken becoming 223).
So each saved change below is written as "the next free number when built", one bump a slice,
with an explicit migration (ADR-0002: refusal, never repair).

---

## 1. Delayed vehicle inheritance: an heir kept beside the vehicle

### 1.1 The gap as recorded

- When a household is no more and its people join a household of another settlement, its made
  boats and carts pass to that household only if they stand within a fetch's walk of the heir's
  home **and a way would bring them there today** (plan §7, backlog D, ninth item, 2026-11-02;
  `Population::vehicles_pass`, `civ-agents/src/population/boating.rs`; called once, from
  `life.rs` as the household goes). One the heir could not bring today stays the gone
  household's, and so is "nobody's": any household that would make one of its own may take it up
  where it stands (backlog D, eleventh item; `nobodys_vehicle`, `nobodys_usable`).
- The ninth item's "Not yet" names the case: "a boat or cart that a way would bring only later
  passing then". §8 23's fourteenth item: "the heir would have to be kept beside the vehicle, a
  saved field. **Needs the owner's decision** (a save-format change)." §8 37 carries it as "the
  heir of a vehicle a way brings later".
- What closes a way for a day and opens it later is already in the kernel: a boat's reach is
  navigable only where its stage at today's discharge exceeds the hull's draft, so "low water
  closes reaches; there is no season by calendar" (ADR-0029 §5; `Rivers::floats`, `route`); a
  cart's way changes as crossings and ways are built, worn or flooded (`Land::cart_way`). A motor
  cart passes only where the heir holds the fuel its drive home burns (backlog D, ninth item,
  2026-11-21), which is also a condition that can come true later.

### 1.2 Research basis

- 04-13 §1.1: "Every asset needs a rights holder and a rights type"; transfer only the deceased's
  transferable rights.
- 04-13 §5.2, second step: "Missing heirs require explicit fallback rules rather than disappearing
  property"; fourth step: "Separate the recognized claim from possession." Today the kernel
  merges them: the claim is recognised only if possession can follow the same day.
- 08-09 §1.2: claims form by possession, investment and membership, and "what nobody holds any
  more is taken up" (the rule `nobodys_vehicle` already cites). A standing heir's claim is the
  stronger one while it stands; once it lapses, the take-up rule applies as now.
- ADR-0029 §2: a vehicle is a record that is owned and "stands where it was left"; §5: the
  navigability rule above.

### 1.3 The design

**Ownership states, explicit and saved.** A vehicle (`civ_land::Boat`, used for boats and carts
alike) is in one of three states, told apart by two saved fields:

| State | `owner` | `heir` | Meaning |
|---|---|---|---|
| **Held** | a household that exists | none | as today |
| **Promised** | the gone household | the heir household, since a day | the heir's claim is recognised; possession waits for a way |
| **Nobody's** | a gone household | none | as today: taken up by the existing rule |

- **Entering Promised.** In `vehicles_pass`, a **made** vehicle of `from` that does not pass today
  becomes Promised to `to` when it stands within a fetch's walk of `to`'s home (the existing
  `within`) and the only condition that fails is the way (`way_home` none today), or, for a motor
  cart, the fuel (`drive_home` some, fuel short). A vehicle beyond a fetch's walk, or one still
  being made, stays Nobody's as now (the latter is a separate "Not yet", §5).
- **Passing later.** Once a day, at the day's turn after the river's discharges are set, each
  Promised vehicle is tried by the same test `vehicles_pass` uses (`way_home`, or `drive_home`
  with the heir's fuel). Where it holds, `owner` becomes the heir, `heir` is cleared and
  `Boats::changed()` is called; from then on it is Held and away from home, and the existing
  *Fetch* option (`vehicle_fetch_facts`) brings it home. Promised vehicles are few (at most the