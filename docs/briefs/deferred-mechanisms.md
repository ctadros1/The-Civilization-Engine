# Brief: four deferred mechanisms, as designs

Status: **design only, returned for approval** (2026-12-16). The owner's decisions of 2026-12-10,
item 12 (plan §9, "The owner's decisions on the review of 2026-12-10"), asked for separate,
concrete proposals for ADR-dependent mechanisms, "design assignments, not permission to build
every deferred mechanism". This note covers three of them, all listed in plan §8 37, "For the
owner", "Mechanisms that need a new ADR" (from §8 23's fourteenth, fifteenth and nineteenth
items):

- **A.** a boat or cart owed to an heir that a way would bring only later;
- **B.** a hired hand paid the wage agreed at the offer, not the wage read at the work;
- **C.** a durable valued over its discounted life, consistently, wherever a decision weighs one.

**Nothing here is built, and no kernel code changed.** A sewage farm's workers' exposure (§8 23,
eighteenth; research 12-12) is also in item 12's list. It was left out of the first version of
this note and is added as **Part D** under the owner's decisions of 2026-12-16, item 5 (plan §9,
"The owner's decisions on the designs of 2026-12-16"): "prepare the design if permitted".

**Saves.** Saves are at schema 221. Partial sowing (`partial-sowing.md`) and the corrected
crowding calculation (`destination-crowding-calculation.md`) already claim 222 and 223. A and B
each change what a saved record means, so each takes a later number of its own, the next free one
when it is built (224 and 225 if both follow those two, in the order built). C changes no save.
D appends a list of pending doses and takes the next free number too (D4).

**ADRs.** A would amend ADR-0029 §2 (vehicles owned and standing where left). B would amend
ADR-0006 §5 (a firm's wage offers), with field hire under it. C needs a new ADR: a new decision
principle (§9, "A want weighed over years, deferred: needs an ADR"), at the next free number
(0047 when this was written). D would amend ADR-0021 §4–§5 (§8 23, eighteenth). The plan's
budget is about three ADRs a milestone (§1 rule 7).

Values marked **tuning** are design priors to be measured, not research figures.

---

## Part A. A boat or cart owed to an heir that a way would bring only later

### A1. The gap as recorded

- **Plan §7, backlog D, ninth item (2026-11-02), "Not yet":** "a boat or cart that a way would
  bring only later passing then". The same line's motor cart to an heir far off was built on
  2026-11-21 (§9, "A motor cart to an heir far off"). Its "one being made" passing far off is
  not covered here.
- **§8 23, fourteenth:** "the heir would have to be kept beside the vehicle, a saved field.
  **Needs the owner's decision** (a save-format change)."
- **Item 12's wording:** "delayed vehicle inheritance (explicit ownership and delivery states)".

**What the code does now** (read 2026-12-16 on `claude/claude-verification`, `04469e57`):

- `merge_household` (`civ-agents/src/population/life.rs`, about line 1245) calls
  `Population::vehicles_pass` (`population/boating.rs`) when a household is no more and its
  people join another.
- In the same settlement (`near`), every boat and cart passes.
- To an heir in another settlement, a made boat or cart passes only when **both** of these hold
  **on that day**:
  - it stands within a fetch's walk of the heir's home (`fetch_range_m`: the *Fetch* activity's
    `max_walk_minutes`, at an off-trail pace);
  - a way brings it today: `way_home` for a boat or cart (the quickest way by water to a bank
    that floats it, or for its wheels to the door), or `drive_home` for a motor cart, whose fuel
    the heir must hold, reckoned across its motor carts.
- **Otherwise it stays in the gone household's name.** That makes it nobody's. It weathers as
  made things do (`Boats::age`, the `nobodys` closure in `civ-sim/src/lib.rs`'s day cadence). Any
  household that would make one may take it up (`nobodys_vehicle`, at `begin_boats`). The heir
  gets no second chance.
- **The heir is not recorded anywhere.** The saved vehicle (`BoatSave`, `tce_save.fbs` about line
  4228, used by both the `boats` and `carts` sections) has its owner but no heir. The history's
  `gone_households` / `gone_whose` (backlog D, twenty-third item) keep only whose household it
  had been, for the chronicle's words.
- **Why the "today" test can fail and later pass:**
  - ADR-0029 §5: "Low water closes reaches; there is no season by calendar". A reach closed on
    the day of the death may open with the next rise.
  - A cart's way may be cut that day, as `cart_way` finds it.
  - A motor cart's heir may lack the fuel that day and hold it a month later.

### A2. Research basis

- **04-13 §1.1:** "every asset needs a rights holder and a rights type. Distinguish ownership,
  management, use…". Transfer the deceased's transferable rights; the physical estate can be
  preserved while its manager changes.
- **04-13 §5.2:**
  - first, establish the estate boundary;
  - "Missing heirs require explicit fallback rules rather than disappearing property";
  - fourth, "Separate the recognized claim from possession".
- **04-13 §4, "Formal rights should not always equal effective control":** recognized claims,
  assets actually received and assets controlled can diverge.
- **08-09 §1.2:** claims form by possession and first use. The frontier rule already takes up
  what nobody holds (backlog D, eleventh item).
- **ADR-0029 §2:** a vehicle "is made by a recipe, owned, stands where it was left, and wears as
  tools do". **§5:** whether a reach carries a boat is a daily condition.

No report gives a time after which an unclaimed inheritance lapses. So no timer is proposed.

### A3. The design

**Ownership and delivery as separate states.** A boat or cart is in one of four states. Two are
new, two exist now:

| State | Owner | Heir | Who may use it | How it leaves the state |
|---|---|---|---|---|
| **Held, at home** (exists) | a living household | none | its owner | used, moved, passes at a death |
| **Held, standing away** (exists) | a living household | none | its owner, once fetched (`vehicle_fetch_facts`) | fetched home |
| **Owed, awaiting a way** (new) | the gone household | a living household | nobody | passes to the heir on a day a way brings it; or the claim lapses (below) |
| **Nobody's** (exists) | the gone household | none | whoever takes it up | taken up, or weathers away |

- **Chosen: the claim is kept beside the vehicle; ownership passes on delivery.** This is the
  heir field §8 23 named: `Boat.heir: Option<PermanentId>`, on boats and carts alike.
- **Rejected: ownership passes at once, with the vehicle marked undeliverable.**
  - A household makes no boat or cart while it holds one (`begin_boats`: `list.of(household)`),
    and 2026-11-02's §9 entry gives this as the reason for the "today" test: "an heir far off
    given a boat it cannot reach would never make its own".
  - Some reaches never open: ADR-0029 §5's amendment found the steepest upstream reaches always
    closed. Ownership at once would need the making rule changed to count only boats that can be
    brought, every day, for every household.
  - It would also need a rule for when to give up a boat that is never brought, which no research
    provides.

**When a claim is made.** In `vehicles_pass`, for an heir in another settlement, a made boat or
cart that stands within a fetch's walk of the heir's home, but that no way brings today (or whose
drive home needs fuel the heir does not hold), gets `heir = to`. Its owner stays `from`, as now.

- Beyond a fetch's walk: as now. No claim is made; it is nobody's.
- One being made: as now. No claim is made; that is its own "Not yet".
- Wagons: as now. They pass with their line (`lines_pass`).

**When an owed vehicle passes.** Each day, after vehicles age (the same cadence), every vehicle
with an heir is tested by the same rule `vehicles_pass` uses: within a fetch's walk of the heir's
home, and `way_home` today, or `drive_home` with the heir holding the fuel across its motor carts.

- Where the test passes, `owner = heir` and `heir = None`. It stands where it is, held away. The
  existing *Fetch* option (`vehicle_fetch_facts`, `decide::VehicleFetch`) then brings it home by
  the heir's own weighing, as any vehicle standing away is brought.
- Owed vehicles are few, so the daily test is cheap. Its cost is measured (A6).

**When a claim lapses** (the vehicle becomes nobody's: `heir = None`):

- **The heir household ends with nobody to continue it.** Where the heir's people join another
  household, or the heir moves whole (a new id, `vehicles_move`), the claim follows to that
  household: one helper rewrites `heir` from `from` to `to` in both places, as the vehicle itself
  would have passed.
- **The heir's home is now beyond a fetch's walk** (it moved, or the claim followed a merge far
  off).
- **Another household takes it up** (A8, question 2). Recommended: the claim does not stop taking
  up (04-13 §4; 08-09 §1.2). A neighbour who could use the boat where it stands takes it, by its
  own weighing at `nobodys_vehicle`, as now. The chronicle says it was owed to the heir.
- **It weathers past use.** `Boats::age` removes it as now: a made boat ages whoever holds it.

**Beliefs, not hidden truth.** The heir knows where the vehicle is: its people are the gone
household's people, and what people know goes with them (ADR-0008; `merge_household` brings what
they knew of places). Whether a way brings it today is read as the existing passing and fetch
read it (`way_home`, `drive_home`). The delivery test adds no knowledge the existing rule does not
already use. The fetch remains the heir's own weighing.

**Words.** The chronicle says, for example:

- at the death: "Bo's household's boat, drawn up at the ford, is Cai's household's once the water
  carries it home";
- at passing: "…passed to Cai's household, the river carrying it now";
- at a lapse: "…owed to Cai's household, was taken up by Dee's household", or "…is nobody's now".

The inspector's vehicle page says "owed to Cai's household". Optionally the vehicles layer
(`frames/vehicles.rs`) appends the heir. The web only shows the words.

**Household resolution (ADR-0032).** Passing and the daily test are land and household records,
not an executor's. A *Fetch* is never taken in a household-resolved settlement (`NOT_TAKEN`). An
owed vehicle that passes there stays held away until the settlement is Detailed again, as any
vehicle standing away does now.

### A4. Saves and schema

- **`SAVE_SCHEMA_VERSION`:** the next free number when built (224 if it follows partial sowing
  and crowding). A new `Schema::V2xx` in `persist/agents.rs`, the previous number mapped as 220
  and 221 are now.
- **`tce_save.fbs`, table `BoatSave`, appended:** `heir: ulong (id: 11)`, 0 for none. Both the
  `boats` and `carts` sections use `BoatSave`, so one field serves both.
- **Domain:** `civ_land::boats::Boat.heir: Option<PermanentId>`. Schema types stay in civ-sim
  (ADR-0001).
- **Refusal, never repair** (ADR-0002 §2). A save of the new number is refused when:
  - a vehicle has an heir and its owner is a living household;
  - its heir is not a living household;
  - its heir is set on a vehicle not yet made.
- **Migration from older saves:** every vehicle loads with no heir.
  - This is the truth: the old rule never made a claim.
  - **Nothing is revived.** A vehicle the old rule left nobody's stays nobody's. The gone
    household's record does not name whom its people joined, so no heir can be rebuilt, and none
    is guessed.
- **Round trip:** save → load → save keeps a claim exactly.
- **The gone-household record** (`gone_households`, dropped monthly once nothing stands in its
  name) needs no change. An owed vehicle stands in the gone household's name, so the record that
  names whose it had been is kept while the claim stands.
- **No content change.** No new value: no timer, no range. The walk is the *Fetch* activity's.

### A5. Acceptance scenes

Each fails with the rule off and passes with it on, unless it says otherwise.

1. **Way open today (unchanged).** The existing boats scene (world 34, two settlements): the made
   boat and cart pass and are fetched exactly as before. It passes with the rule off too.
2. **Reach closed today, open later.** As scene 1, but the reach between the boat's bank and the
   heir's nearest bank is too low that day. Passes when:
   - at the death, the boat is still the gone household's, with the heir named;
   - the heir may begin its own boat meanwhile, by its own weighing;
   - nobody takes the owed boat up while nobody else could use it;
   - on the first day the reach carries it, it passes to the heir, standing where it was;
   - someone of the heir's fetches it home (a paddle);
   - the chronicle says each step.
3. **Beyond a fetch's walk.** No claim is made; it is nobody's at once, as now.
4. **Motor cart, fuel later.** The heir holds no coal at the death, so the cart is owed. When the
   heir holds the drive's coal, it passes, and is driven home with that coal burned. With two
   owed motor carts and fuel for one drive, one passes.
5. **Taken up first.** A household of the old settlement that would make a boat finds the owed
   one where it could use it. It takes it up (the recommended rule), the claim lapses, and the
   words say whose it was owed to. Under question 2's alternative, it does not take it up.
6. **The claim follows.** The heir's people join a third household of the heir's settlement, and
   the claim names that household. Then the third household's people move away beyond the walk,
   and the claim lapses.
7. **The heir line ends.** Everyone of the heir household dies with nobody to join: the claim
   lapses, and the boat is nobody's.
8. **Weathered.** An owed boat that never passes is removed at the end of its life, as any made
   boat is.
9. **Saves.**
   - A save on a day an owed boat waits, loaded and lived to the day it passes, matches the world
     lived straight through in every section's digest. Save → load → save is exact.
   - An older save loads with no heir anywhere and lives exactly as before.
   - The refusals in A4 each refuse.
10. **Household-resolved.** The owed boat passes while its heir's settlement is household-resolved
    and stays held away. It is fetched once the settlement is Detailed.
11. **Nothing else moves.** A world with no vehicles keeps every digest. The notables' gate shows
    0 of 40 runs changed, as the ninth item's slices did.

### A6. What to measure

- **First, whether it happens at all (report only, before building).** A `Margins` counter, never
  saved, read on the five dashboard worlds and the kept saves of 47607406345, of vehicles left
  nobody's at a passing in four kinds:
  - beyond a fetch's walk;
  - within it, but no way today;
  - within it, but no fuel;
  - being made.

  The 2026-11-22 lived-world samples (§7, "The 2026-11-21 behaviour slices in lived worlds: two
  50-year samples") counted, in both runs of the dashboard's five worlds, no motor cart passed far
  off and no boat or cart nobody held taken up. They did not count vehicles left for want of a way
  today. If the second and third kinds are zero across the dashboard's fifty years, the mechanism
  has little value now (question 1).
- **Once built:**
  - claims made, passed, lapsed and by which cause;
  - the days owed;
  - the daily test's cost on the node3 bench;
  - the dashboard pair.

### A7. Risks

- **A claim nobody can fulfil.** A boat on a reach that never opens is owed for its whole life
  (twelve years for the dugout). Under the recommended rule, a neighbour can still take it up, so
  nothing is held idle against a local's need. Under the alternative, it may lie unused for twelve
  years.
- **Two boats.** An heir that made its own while one was owed holds two once the owed one passes.
  This already happens when a near heir inherits while holding one (`vehicles_pass` does not check
  what the heir holds). A household holding two makes none, as now.
- **Approximation declared:** whether a way brings it is tested once a day, not hour by hour.
- **Small value.** The mechanism may rarely fire (A6). That is why the measurement comes first.

### A8. Questions for the owner

1. **Measure first:** build the A6 counter first, and the mechanism only if the second and third
   kinds occur in lived worlds. **Recommended.**
2. **Does a claim stop taking up?**
   - **(a), recommended:** no. A household that could use the vehicle where it stands takes it,
     and the claim lapses, as recognized right and effective control may diverge (04-13 §4).
   - **(b):** yes, while the heir lives and the claim stands. The vehicle may then lie unused for
     its whole life where no way ever opens.
3. **Ownership on delivery** (a claim beside the vehicle, recommended) or **ownership at once**
   with an undeliverable state, which changes the making rule for every household.
4. **A household that moves away** (backlog D, twenty-fifth item) also leaves in its old name the
   vehicles no way brings that day. Should the same claim be made for them, with the moved
   household as heir? It is the same record and test. **Recommended:** yes, in the same slice,
   since leaving behind what it could take later is the same odd case.
5. **Where it is written:** an amendment to ADR-0029 §2 (recommended), or a new ADR.

---

## Part B. A hired hand paid the wage agreed at the offer

### B1. The gap as recorded

- **Plan §9, "The thirteenth coverage pass" (2026-11-21):** "The sowing wage read at the work, not
  the offer, is left as built: it is reaping's rule, and the coordinator's to change." §7's entry
  for that pass: "the sowing wage is read from the field as it stands when the work is done, as
  reaping's is, so ground prepared since the offer pays more an hour than the offer said."
- **§8 23, fifteenth:** "**Needs the owner's decision.**"
- **Item 12's wording:** "wage agreements (favouring the terms accepted at the offer unless the
  contract is explicitly contingent)".

**What the code does now:**

- **The offer.** `reaping_offer` and `sowing_offer` (`population/reapers.rs`) build a `ReapOffer`
  with `kg_per_hour`.
  - Reaping: `reap_wage`, the custom's share (`firm.wage_share`) of the expected grain over the
    hours still needed, bid up by `HARVEST_BID_PER_DAY` (0.05) for each day ripe.
  - Preparing and sowing: `sow_wage`, the same share, not bid up.
  - Carrying: `carry_wage`, per kilogram by the walk.
  - Threshing: `wage_share / thresh_h_per_kg`.
- **The weighing.** `best_job` (`population/firm.rs`) weighs `o.kg_per_hour × minutes / 60` of the
  grain against what else the worker could do. A workshop's job is weighed at its posted
  `w.per_hour` in `w.pay`.
- **Nothing of the offer is kept.** The chosen activity (`person::Activity`; saved table
  `Activity`, `tce_save.fbs` about line 303) holds the target field or firm and the steps, but no
  rate and no good.
- **At the work, the wage is read again:**
  - `hired_reaping` calls `reap_wage(ctx, fi, day)` on the work's day.
  - `hired_sowing` calls `sow_wage`.
  - `hired_work` (`firm.rs`) reads the workshop's current `f.wage`: `per_hour` and the `pay`
    good, which `plan_wage_for` may have revised at a wage review (`wage_review_days`,
    `wage_max_change`), even changing the good paid.
- **The drift.** Between the weighing and the work, the rate moves:
  - Reaping's rate rises with the bid as days pass.
  - Sowing's moves as other hands work the field: the hours left fall, and the expected crop
    falls with timeliness.
  - A workshop's moves when a review falls between.

  The hand is paid what the field or the review says then, not what it accepted. Threshing's and
  carrying's rates do not drift: they depend only on content and the field's walk.
- **When the employer runs short:**
  - field work stops "no longer than it can pay for" (`can / kg_per_hour`); nothing is owed;
  - a workshop asks its owners to put in, and owes the rest as a wage claim (`owe_wages`,
    M7d slice CB).

### B2. Research basis

- **08-10 §1.1:** a wage contract "specifies remuneration, work, duration, payment dates,
  termination rights, and enforcement, not simply a wage number". Payment can be by time, task or
  output.
- **08-10 §1.4:** contract form allocates risk. A wage worker "receives more predictable
  contractual compensation" than a share tenant, who bears output risk.
- **08-10 §2.4:** "distinguish wages **promised**, **accrued**, and **paid**", so contractual
  series and realized earnings can both be read.
- **08-10 §5.3:** posted offers. Workers "compare expected take-home resources". Unfilled
  vacancies inform **later** wage revisions.
- **08-10 §5.6:** an employer reviews its wage every 14 to 30 days, faster for urgent seasonal
  tasks, by about 1 to 5 % a review. **A review revises the offer, not a bargain already
  struck.**
- **08-10 §5.4:** obligation due, then comply or default, then detection, then enforcement:
  enforcement is separate from compliance.
- **ADR-0006 §5:** a firm's record holds "its posted terms, its wage offers".

The research supports terms fixed at acceptance for the agreed work, with offers revised for
later hires. It gives no figure the design needs.

### B3. The design

**An agreement is the accepted offer's rate and good, kept on the hired activity for that
session.**

- **At acceptance.** When a person's decision chooses a job (`JobOption`), the activity it begins
  carries `agreed: Option<(good: u16, per_hour: f32)>`:
  - for field work, the offer's `good` and `kg_per_hour`;
  - for a workshop, `w.pay` and `w.per_hour` as weighed.

  `JobOption` gains the two values, a domain change only.
- **At the work.** `hired_reaping`, `hired_sowing`, `hired_threshing`, `hired_carrying` and
  `hired_work` pay the agreed rate in the agreed good where the activity has one. Otherwise they
  read it as now.
- **Duration.** The session the activity is: at most the hire activity's `max_minutes`, or the
  shift under a works' bell. The next session is a new offer, weighed again at the rate then
  offered. That is how a review or the harvest bid reaches the hand (08-10 §5.6). No longer
  contract is added.
- **The unit is unchanged:** the rate is per hour of a capable adult's work, as the hours are
  counted now (`eff`, the field's hours done).
- **The employer short of the agreed pay.**
  - **Field work keeps today's rule:** the hand works only as long as the employer can pay at the
    **agreed** rate, and nothing is owed. A wage a household owes needs a saved kind on the
    credit claim (§8 23, tenth, "needs a save-format change"), which this design does not add
    (question 3).
  - **Workshops keep theirs:** owners put in, then a wage claim for the rest at the agreed rate.
- **"Unless the contract is explicitly contingent."** No present form is contingent.
  - The harvest bid is the employer's review of its offer. Sowing's rate is the custom's share
    of what an hour brings, computed when offered. Both become fixed once accepted.
  - Threshing's and carrying's rates do not drift, so fixing them changes nothing.
  - A contingent term, such as pay as a share of what the work brings read when it is done,
    would be declared on the content's hire activity, a new authored primitive. It is **not**
    built here (question 2).
- **Promised, accrued, paid (08-10 §2.4).** New report counters (`Margins`, never saved), by task:
  - hours and kilograms promised at acceptance;
  - kilograms paid;
  - kilograms not paid because the employer could not pay (field work stopped short);
  - the kilograms the old rule would have paid (the rate read at the work), so the change can be
    sized on lived worlds without a second run.
- **Beliefs, not hidden truth.** The hand weighs the rate the employer offers. Fixing it removes
  the hand's exposure to field state it never saw (the hours others put in since). Nothing new is
  read.
- **Household resolution (ADR-0032).** Hire is a shared behaviour (`resolution.rs`, `SHARED`). The
  household day's hire goes through the same work functions, so it pays the agreed rate where its
  activity carries one. To be checked in the slice: whether a hire session can be under way at a
  resolution switch's midnight. Parking replaces the activity, so its agreement ends with it, as
  any session ends there.

### B4. Saves and schema

- **`SAVE_SCHEMA_VERSION`:** the next free number when built (225 if A is built first, 224 if
  not). A new `Schema::V2xx`.
- **`tce_save.fbs`, table `Activity`, appended:**
  - `agreed_good: int = -1 (id: 10)`: the good the session is paid in, as an index into
    `People.goods`; -1 for none;
  - `agreed_per_hour: float (id: 11)`: its pay an hour, in that good.
- **Domain:** `person::Activity.agreed: Option<(u16, f32)>`.
- **Refusal** for the new number. A save is refused when:
  - an activity has an agreement and is not a *Hire* activity;
  - `agreed_good` is out of range;
  - `agreed_per_hour` is negative or not finite;
  - one of the two is set without the other.
- **Migration from older saves.** No activity has an agreement, so a hire session under way in an
  older save is paid as read at the work, exactly as the build that saved it would have paid it.
  Every later session is agreed.
- **Why a new number for an appended field.** The old meaning is kept when the field is absent.
  But a build that predates the field would load a new save and silently drop each agreement.
  The bump makes such a build refuse instead (ADR-0002 §2).
- **Round trip:** exact with a session under way, its agreement kept.
- **No content change** unless the owner wants contingent terms (question 2).
- **No wire change needed.** Optionally, `FieldInfo`'s offer fields (wire 1.115) stay the offer,
  and the person's words say "reaping for 1.2 kg of emmer an hour, as agreed".

### B5. Acceptance scenes

1. **Sowing, ground prepared since the offer.** A hand accepts preparing at the offered rate.
   Before the hand's work step, the household's own people prepare part of the field, so
   `sow_wage` would now be higher. The hand is paid the accepted rate for the hours done. Any
   existing scene that pins the rate read at the work is updated (the thirteenth coverage pass
   pays a hand whose seed ran out "at the field's rate as it stands").
2. **Reaping, the bid rising.** A hand accepts on a field ripe 12 days. The work step ends on a
   day the field has stood 13. Paid the day-12 rate. The next session's offer is the day-13 rate.
3. **Workshop review between.** A workshop's review raises its wage, or changes the good it pays
   in, between a hand's acceptance and the end of the work step. The session is paid the
   accepted rate in the accepted good. The next session is weighed at the new rate.
4. **Employer short, field.** The employer's spare falls below the agreed pay for the session.
   The hand works the hours the spare pays at the agreed rate, and stops. Nothing is owed. The
   counters show promised above paid.
5. **Employer short, workshop.** Unchanged: owners put in, then a wage claim, at the agreed rate.
6. **Threshing and carrying.** Paid exactly as before: the rate did not drift.
7. **Saves.**
   - Saved mid-session, loaded and lived on, it matches the world lived straight through.
   - Save → load → save is exact.
   - An older save with a hire under way pays that session as before, and the next as agreed.
   - Each refusal refuses.
8. **Accounting.**
   - The ledger's `Wage` channel equals the sum over sessions of the agreed rate times the hours
     paid.
   - Promised minus paid equals the shortfall counter.
   - Every good's total balances.
9. **Household-resolved.** The same hire lived household-resolved pays the agreed rate.
10. **Nothing else moves.** A world with no hiring keeps every digest.

### B6. What to measure

- **First, the size of the gap (report only, before building).** The "would have paid" counter
  can be run as a probe on the head, reading both rates at every hired work step and changing
  nothing. Measure on the dashboard's five worlds and the kept saves of 47607406345:
  - the share of hired sessions whose rate drifted;
  - the mean and largest drift by task.

  §8 37's eleventh item already plans reading the sowing wage with threshing's.
- **Once built:**
  - the counters by task;
  - Gate C, since the household day hires too;
  - the notables' gate;
  - a dashboard pair, read on Harvest margins and the hired hours.

### B7. Risks

- **Small effect, every world.** Sessions are short (at most a day), so drift is mostly a few
  percent. But every hired session in every world pays slightly differently, so digests move
  everywhere hiring happens. It must be measured alone, per the owner's priority on attributable
  changes.
- **Direction.**
  - Sowing's drift is mostly upward (hours left fall as others work), so hands are paid a little
    less than now.
  - Reaping's bid rises daily, so hands accepted the day before are paid a little less.
  - Employers keep a little more grain.

  Whether that moves who hires or who is hired is what the pair reads.
- **Old saves:** a session under way on load is paid by the old rule (declared).
- **No longer contract.** A season's engagement (§8 23's tenth, pay owed until threshing; 08-10
  §1.1's duration and payment dates) is not designed here. It needs the saved claim kind.

### B8. Questions for the owner

1. **The agreement's span:** one session (recommended), so that reviews and the harvest bid reach
   the next session's offer, as 08-10 §5.6 has it. The alternative is a contract over several
   days with a saved end. That is larger, and it wants §8 23's tenth item's claim kind.
2. **Contingent terms:** none now (recommended). Or declare a contingent form in content (pay as
   a share of what the work brings, read at the work), with the share contract of 08-10 §1.4 as
   its research.
3. **The employer short:** keep field work stopping at what can be paid at the agreed rate
   (recommended now). Or let the hand work and be owed, which needs a wage claim kind saved on the
   credit book (§8 23, tenth).
4. **Measure first:** run the drift probe (B6) before building. **Recommended.**
5. **Where it is written:** an amendment to ADR-0006 §5 (recommended; it names firms' wage
   offers), with field hire's agreement under it.

---

## Part C. A durable valued over its discounted life

### C1. The gap as recorded

- **Plan §9, "A want weighed over years, deferred: needs an ADR" (2026-11-20):**
  - The question began with tools. A trip toward a dynamo's 2,080 kg of ore pulls as one toward a
    hoe does (`toward(kg)`, a flat pull that loses to leisure).
  - A narrow form was sketched for large tools: a trip scored by its share of the shortfall times
    the tool's discounted life value.
  - Its open questions: whether a tool's yearly value comes from its life or from what it brings;
    and whether the rule extends to wells, buildings and stores.
  - Deferred because "valuing a durable over its discounted life is a new decision principle …
    it would set the precedent for wells, buildings and stores".
- **§8 22, second; §8 23, nineteenth:** "**Needs an ADR (the owner's).**"
- **Item 12's wording:** "valuing durable assets over their useful lives, consistently".

**What the code does now.** Every decision that weighs a durable against its labour counts the
yearly saving times its life, undiscounted, as `saving × life − labour`. A polity's vote spreads
a household's share of the work evenly over the life (`share / life`). Read 2026-12-16, in
`civ-agents/src`:

| Kind | Where the life multiplies or divides |
|---|---|
| Wells | `population/wells.rs`: `PublicWell::pooled_net_h`; `public_well_reviews`; `review_well` (twice) |
| Ways (works, passing places, keeping) | `population/way_works.rs`: `PublicWay::pooled_net_h`; `review_way_work`; `way_facts`; `way_keeping_reviews` |
| Flood banks | `population/levees.rs`: `PublicBank::pooled_net_h` |
| Crossings | `population/crossings.rs`: `pooled_net_h`; `review_crossing`; `crossing_facts` |
| Ditches | `population/ditches.rs`: `ditch_site` |
| Mills | `population/mills.rs`: `mill_site` |
| Gas mains | `population/gas.rs`: `main_reckonings` and its build check |
| Wire lines | `population/wires.rs`: `wire_line_reckonings` and its build check |
| Engines on rails | `population/trains.rs`: `review_locomotive` |
| Boats and carts | `population/boating.rs`: `begin_boats`; `boat_facts` and `cart_facts` (`saves_per_hour`); `nobodys_vehicle`; `vehicle_fetch_facts` |
| Palisades | `population/enclosures.rs`: `public_enclosure` (the life its share is spread over) |
| Sewers | `population/sewers.rs`: `public_sewer` (as a `PublicWay`) |
| A polity's vote on any of these | `population/polity.rs`: `gain`, seven arms of `share_h() / life` |

That is about a dozen kinds in about twenty functions. The slice finds every one by `life_years`
and `.life`; this table is the read, not a guarantee. The same rule is spelled in each place, so
the principle is already consistent. Only the arithmetic would change.

### C2. Research basis

- **04-07 §1.6:** present bias and long-run discounting, `D(Δ) = 1` now and `β e^{−rΔ}` later.
  - "Apply β once to the future stream at a decision, not once for every elapsed day."
  - "Define 'now' using the activity's … action window."
  - "Model spoilage, mortality, liquidity, and counterparty reliability separately. Otherwise,
    impatience will absorb missing economic mechanisms."
- **04-07 §2.2, starting values (design priors, not historical estimates):**
  - `r` = 0.05 a year, continuously compounded, range 0 to 0.20;
  - β = 0.9 for effort and immediate consumption, range 0.8 to 1.0.
- **04-07 §2.1:** Augenblick et al. (2015) found β = 0.888 for real effort and 0.988 for money.
  These decisions trade hours of work now against hours of walking or labour saved later, so the
  effort figure applies.
- **08-09 §1.3:** an investment's NPV is `−C + Σ q·s·E[ΔV] / (1 + r)^t`, with `q` the perceived
  chance of enjoying the return personally or through successors. The horizon `T` depends on the
  improvement.
- **ADR-0029 §6:** a way is built "where recorded losses would repay the work over its life".
  ADR-0003: utility-based choice. ADR-0006 §1: a tool's life is its unit.

Both `r` and β are **tuning** values in the research's own words: "a design prior".

### C3. The design

**One function, used everywhere a life is multiplied or divided.**

`durable_years(L) = β × (1 − e^{−r·L}) / r`, and `β × L` when `r` is 0.

This is the present weight of one hour a year saved over `L` years, a continuous stream starting
now, with β applied once to the whole future stream (04-07 §1.6). The labour is spent now and is
not discounted.

- **Lifetime worth:** `saving × life − labour` becomes `saving × durable_years(life) − labour`,
  in every `pooled_net_h`, `net_h`, reckoning `net` and `saves_per_hour`.
- **A vote's spread share:** `share / life` becomes `share / durable_years(life)`. This is the
  same comparison, put per year: the yearly saving against the yearly charge that repays the share
  at that discounting.
- **A used durable's remaining life:**
  - Today, `vehicle_fetch_facts` and `nobodys_vehicle` scale the whole life's worth by
    `(1 − wear)`. That becomes `durable_years(life × (1 − wear))`.
  - The sewer's `life_left` likewise.
- **Caps stay:** `LONGEST_LIFE_YEARS` (wells 50, bridges 100) is applied to `L` before
  discounting.

**Content** (strict TOML, `civ-content`, new diagnostic codes): a `[valuation]` table in the
people profile (`content/core/people/early_farmers.toml`):

- `discount_rate_per_year = 0.05`, refused outside [0, 1) or not finite;
- `present_bias = 0.9`, refused outside (0, 1].

Both are marked as 04-07 §2.2's design priors. **`r = 0, β = 1` gives today's numbers exactly**,
the switch for the acceptance scenes. One value per world (question 4).

**What it does to the numbers** (`durable_years(L) / L`, at `r` = 0.05 and β = 0.9):

| Life, years (content) | 8 (handcart) | 10 (passing place) | 12 (dugout) | 15 (posts, wagon) | 20 (engines) | 40 | 50 (sewer, wells' cap) | 100 (bridges' cap) |
|---|---|---|---|---|---|---|---|---|
| Undiscounted, `r` 0, β 1 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| Discounted only, β 1 | 0.82 | 0.79 | 0.75 | 0.70 | 0.63 | 0.43 | 0.37 | 0.20 |
| With β 0.9 | 0.74 | 0.71 | 0.68 | 0.63 | 0.57 | 0.39 | 0.33 | 0.18 |

So a work whose undiscounted saving is under about 1.4 times its labour (a ten-year life), or
under about 3 times (a fifty-year life), is no longer worth doing. Long-lived works lose most.

**Beliefs, not hidden truth.** The yearly savings are each household's own reckoning, as now:

- the walk to water as it last walked it;
- the losses it remembers;
- the hours a boat would save it, `saves_h_year`.

The life comes from content and the expected quality of the work. Discounting adds a preference,
not knowledge.

**Kept out of this design** (each a question):

- **The large tool's gathering pull,** the original 2026-11-20 sketch. It is a new decision term,
  not a re-weighting: a trip scored by its share of a big tool's shortfall times
  `durable_years(tool life)`, above a threshold of loads that would be a **tuning** value with no
  research figure. **Recommended:** a later slice, once this one is measured (question 2).
- **Survival and tenure, 08-09 §1.3's `q`.** An old household with no heir, or a tenant on a short
  lease, would value a work less. 04-07 §1.6 says to model mortality and counterparty risk apart
  from impatience, so it is not folded into `r` (question 3).
- **Stores and homes.** A store is weighed by `store_horizon_days` (ADR-0009) and a home by need,
  not by a life of savings. Neither multiplies a life, so neither changes.

### C4. Saves and schema

**No save change.** `r` and β are content. A world saved before loads on the new build, and the
save browser notes the changed content (ADR-0002 §2: a content-fingerprint difference is not a
refusal). From the load on, it lives under the new rule. No saved field holds an undiscounted
value:

- a boat's `saves_h_year` is a yearly figure;
- the polity's sites and reckonings are rebuilt from the world.

No wire change.

### C5. Acceptance scenes

1. **The switch.** With `r` = 0 and β = 1, a short world of each kind's scene (the wells, crossing,
   levee, ditch, mill, gas, wire, engine, boat and way scenes that exist) gives every section's
   bytes as before the change, apart from `meta`.
2. **The function.**
   - `durable_years(0) = 0`.
   - It is increasing in `L`, and never above β·L.
   - With `r` = 0 it is β·L.
   - At `r` = 0.05, β = 0.9, L = 10 it equals 0.9 × (1 − e^{−0.5}) / 0.05 (about 7.082) to
     1e-6.
3. **One rule everywhere.** For each kind, a scene whose undiscounted worth is 1.3 times its labour
   on a ten-year life (0.92 of its labour once discounted):
   - it is proposed, begun or voted for with the switch off;
   - it is not, with the switch on.

   One at three times its labour (2.1 once discounted) is taken either way. Every kind in C1's
   table has such a scene, and a check lists every call that multiplies or divides by a life, so
   none is missed.
4. **The vote.** A household's gain on a well vote is its yearly saving's food against its share
   over `durable_years(life)`. With the switch off, it is as today.
5. **Worn vehicles.** A fetched or taken-up boat half worn is worth `durable_years(L/2)`, not
   `durable_years(L)/2`.
6. **Content.** Each out-of-range value is refused with its diagnostic code. The core content
   validates.
7. **Loading an older save** on the new content loads, notes the content changed, and lives on.

### C6. What to measure

- **Before:** count, per world, what is built in a dashboard run: wells, crossings, banks, ditches,
  mills, ways laid and kept, mains, lines, engines, boats and carts.
- **After, a dashboard pair alone:**
  - the same counts;
  - the rows that lean on them: water and sickness, floods, travel, the economy;
  - the notables' gate, since votes on works change;
  - Gate B and Gate C.
- **Sensitivity:** one run each at `r` 0.02 and 0.10, and at β 1.0, so the owner sees how much
  hangs on the priors (04-07 §2.2 calls them sensitivity starters).

### C7. Risks

- **Every world changes, most for long-lived works.**
  - Wells and bridges at their caps count at a third or less of today's.
  - Fewer wells may mean more sickness from surface water (ADR-0021).
  - Fewer crossings may mean more wading and more drownings.

  This is the plausible direction, since people do discount, but the size rests on two design
  priors.
- **Emergence time-box (§1 rule 3).** If worlds stop building a work they used to, and nothing else
  explains it, the remedy is tuning within 04-07's ranges or a logged NUDGE, not a scripted work.
- **Interplay.** Partial sowing, crowding and the household day all move the same worlds. This
  must be measured alone, after them, with its own pair.
- **Declared:**
  - one `r` and β for everyone;
  - a continuous stream from now, with no delay while the work is built;
  - no survival or tenure term.

### C8. Questions for the owner

1. **Adopt the principle** as a new ADR (0047, or the next free number): every durable weighed by
   `durable_years`, `r` 0.05 and β 0.9 from 04-07 §2.2 as content priors. **Recommended.**
2. **The large tool's pull** (the original deferral): a later slice once this is measured
   (recommended), or in this one.
3. **Survival and tenure (`q`, 08-09 §1.3):** leave out (recommended now), or add a household's
   expected tenure, from its members' ages and heirs, as a separate factor.
4. **One `r` and β per world** (recommended now), or drawn per person within 04-07's ranges, which
   research suggests ("vary by person and domain") but which would need saved traits.
5. **Whether β applies at all:** 04-07 gives β for effort, and these decisions trade effort. The
   alternative is `r` alone (β = 1), which weighs ten-year works at 0.79 rather than 0.71.

---

## Part D. Sewage-farm workers' exposure

Added 2026-12-16 under the owner's decisions of that day, item 5. Design only: nothing is built.
It stays at the level of the kernel's existing abstractions (loads at nodes, doses, the day's one
draw) and cites the research by section; it adds no disease detail.

### D1. The gap as recorded

- **ADR-0044 §4:** a sewage farm's disease loads go to `Node::Field` (contagion code 8), "which
  washes and seeps from the field's place by the links a tip uses". "Suspicion is unchanged:
  people tally water sources, not fields."
- **ADR-0044 §7** defers "produce and workers' exposure on a farm (no food or handling route)".
  Its "Revisit when": "A food or handling route exists". ADR-0045's food route met it.
- **Plan §9, "Research 12-12" (2026-11-19):** "the workers' half needs a new disease route (a
  model decision under ADR-0021, likely an amendment)".
- **Plan §9, "A sewage farm's exposure blocked, not built" (2026-11-19):** no existing route
  carries hands and soil, and that milestone's ADR budget was spent. *Revisit when* "the owner
  takes up ADR-0021's routes".
- **§8 23, eighteenth:** "a new disease route, by hands and soil. **Needs an ADR (the owner's)**,
  an ADR-0021 amendment." §8 37 lists it under "Mechanisms that need a new ADR".
- **ADR-0021 §4–§5:** loads move between places by four routes, each move recorded. Exposure is
  summed over routes each day and drawn once. "No choice reads an episode's acquisition record, a
  source's load, or anyone's infection beyond what is seen."

**What the code does now:**

- **The load on a field.** `Node::Field(field)` (`contagion.rs`) holds two kinds of load, not told
  apart:
  - what a sewer's farm takes (`sewer_loads`, `population/sewers.rs`; `How::Carried`);
  - what someone shedding by water sheds while working the field (`contagion_day`, from the
    `worked` list; `How::Shed`; ADR-0021 §4).

  It decays by its disease's `decay_per_day`, and washes and seeps toward wells and banks as a
  heap does.
- **Who works a field.** `end_step` (`population.rs`) calls `note_worked` in two places: a member's
  own field work (`Behavior::Farm`, any task) and hire on a field (`Behavior::Hire`,
  `Target::Field`). The household-resolved day (ADR-0032) lives each step through `enact`, which
  ends it with `end_step`, so both resolutions pass there.
- **What `note_worked` keeps.** Only the hours of those shedding by water (`sheds_by_water`). The
  list (`Population::worked`, saved in the sickness section) places shedding on the field. It
  never makes a dose.
- **The routes that dose** (`population/sickness.rs`): the household, company at the hearth, the
  sickhouse, water drunk (`water_doses`) and food eaten (`contagion.eaten`, ADR-0045). None reads
  a field's load. A field's load reaches people only once it has washed or seeped into a well or
  a river and been drawn.
- **Routes in content** (`DiseaseRoute`, `params.rs`): `water`, `household`, `company`. The
  core's two enteric diseases pass by water and household.

So a farm's own workers are exposed to it only as anyone drawing water below it is.

### D2. Research basis

- **12-12 §3:** those who work a farm watered with untreated sewage carry more than those who eat
  its produce, and what carries it is hands and soil, "the handling route ADR-0044 deferred". Its
  figures are modern, regional, for diseases the core does not author, and reached by search
  summary; none is load-bearing.
- **12-12 §5**, qualitatively: it depends on treatment before the field, the time since the last
  watering, how the work is done, and how long the load lasts in soil.
- **12-12 §6:** "Hours worked on a loaded field dose the worker by the field's load (*design
  prior*, unquantified here)." Barriers a polity may make come later, "after a route exists".
- **05-07 §3–§4:** no grounded hazard between co-workers; shared sources dominate, and a contact
  hazard scaled from the household rate would count them twice. So workers reach each other only
  through what lies in the field, never through a hazard between people.
- **ADR-0045** is the pattern: a load on a thing people handle is taken by the share handled, held
  as a dose and drawn at midnight, for diseases that pass by water, with no new `DiseaseRoute`.

The research gives the shape (a dose by the hours on a loaded field, from that field's load), not
a rate.

### D3. The design

**An hour's work on a loaded field takes a share of that field's load as a dose.**

- **Who.** Whoever's step ends with work counted by `note_worked`'s two calls: the field's
  household's own members at any task, and hands hired onto it. Nobody else: not neighbours, not
  those who eat its grain, not members who stayed home.
- **Where.** A new call beside each `note_worked`, `handle_field(ctx, who, field, hours)`, with
  `hours` the minutes worked over 60, as `note_worked` takes them. It returns at once unless the
  contagion holds a load at `Node::Field(field)` (one map test first, as ADR-0045's hooks test for
  an empty food map).
- **The dose.** For each disease with a load there that passes by water:

  `dose = load × min(1, hours × handled_m2_per_h / (area_ha × 10,000))`

  The load's spread over the field (`Field::area_ha`), times the ground an hour of field work
  brings to hand (`handled_m2_per_h`, a content value, **tuning**; below).
- **Conserved.** The dose is taken from the field's load (`Contagion::take`), as eating takes from
  a stock and drinking from a store. Nothing is created.
- **Drawn at midnight.** The dose waits in a list beside `eaten`: `handled`, of (person, the
  field's node, disease, dose). The day's exposure adds it as a hazard of its size (a dose is a
  hazard of one, ADR-0021 §5), summed with every other route and drawn once.
- **The record.** A case taken mostly this way is `Acquired::Field { field }`, an appended
  acquisition code (36). Words: "took it working" and the field's words. The incidents panel
  already names a field as a sewage farm where a sewer is led onto it.
- **The route.** **No new `DiseaseRoute`.** A disease that passes by water passes to those who
  work a field from the field's load, as ADR-0045 lets it pass by food. A disease that does not
  pass by water never lies on a field. A `soil` route key is the alternative (question 2).
- **Which load.** The field's whole load, whatever put it there: a sewer's farm, or someone
  shedding who worked it. One node, one rule. The second is small, since the ill are kept from
  work (ADR-0021 §5), and it is counted apart (D6).
- **The value.** `[contamination] handled_m2_per_h`. In code it defaults to 0, no dose, so content
  that omits it lives exactly as today. The core sets a **tuning** value from D6's probe,
  oriented by 12-12 §3's direction (those who work a farm carry more than their neighbours), never
  targeted. If it is set to meet a figure, the setting is a `NUDGE:` in §9, as `food_share` was.

**Beliefs, not truth.**

- **Workers do not know the risk and cannot weigh it.** No choice reads a load or an acquisition
  record (ADR-0021 §5). A household takes a sewer's flow for its soil (`would_farm`) and a hand
  weighs a field's offer by its wage. Neither reads a dose, and neither changes.
- **What people see is unchanged:** someone abed, a death among kin (ADR-0021 §6). Suspicion
  tallies water sources only, so a farm household's sickness is tallied against where it draws.
  Its people may suspect their well, and a polity may close it, wrongly. That belief comes from
  what was seen, as ADR-0021 intends; it is reported, never corrected.
- **Learning that a field sickens** would be a tally of fields as sources are tallied: of the
  households a person knows that worked a farmed field, how many had sickness lately. It needs a
  saved claim kind and is a separate design, after lived outbreaks show farm cases (ADR-0021 §6
  waits "until a lived outbreak shows what people would need them for"; question 5). A polity's
  barriers (12-12 §6) would follow from that, not from this.

### D4. Saves and schema

- **`SAVE_SCHEMA_VERSION`:** the next free number when built, after partial sowing's 222, the
  crowding calculation's 223, and whichever of the ferry's stage 1, A and B are built first. A
  new `Schema::V2xx`.
- **`tce_save.fbs`, table `ContagionSave`, appended:** `handled: [EatenSave] (id: 8)`, today's
  doses taken working loaded fields, drawn at midnight; absent while empty. The struct is
  `eaten`'s, its source a field's node.
- **The acquisition code 36** is appended to the codes the sickness section already stores (an
  episode's `acquired` and `source`). No schema field.
- **Why a new number.** A build without the list would ignore it and silently lose a day's pending
  doses. The bump makes it refuse instead (ADR-0002 §2), as B's does. An episode coded 36 it would
  refuse as an unknown code in any case.
- **Refusal:** a `handled` entry whose node is not a field, whose person is unknown, whose disease
  is out of range, or whose dose is negative or not finite.
- **Migration:** none needed. An older save has no pending dose; the next work on a loaded field
  doses as built.
- **Round trip:** exact with doses pending.
- **Content:** API +1 for `handled_m2_per_h`, strict, with a diagnostic for a negative or
  non-finite value, documented in `content/README.md`.
- **No wire change.** The acquisition is told in words, as food's is. The dashboard's epidemic
  counts gain the arm (the match there is exhaustive).
- **ADR:** an amendment to ADR-0021 §4–§5: a dose from a field's load to those who work it, and a
  field as an acquisition record. It lifts ADR-0044 §7's deferral for workers only; produce stays
  deferred. Written once approved, not here.

### D5. Acceptance scenes

1. **No load, nothing moves.** A world with no disease, and one with disease but no load on any
   field, keep every section's digest (but `meta` and the content fingerprint).
2. **The value at 0.** A world with a loaded farm and `handled_m2_per_h` 0 lives exactly as the
   build before.
3. **A farm's own worker.** A sewer is led onto a field, a silent shedder upstream is connected,
   and the field holds a load. A member of the farm's household works it four hours.
   - Their pending dose equals the formula.
   - The field's load falls by the same amount.
   - At midnight the dose is in their exposure; if taken, the record is `Acquired::Field` naming
     the field.
4. **A hired hand.** A hand hired to reap the same field takes the dose for their hours. Their own
   household's members, who stayed home, take none this way.
5. **Neighbours.** A household beside the farm that never works it takes no field dose. It is
   exposed only by water drawn, as now.
6. **Two workers, one load.** Two working the same hours take doses in the order their steps end,
   the second from what the first left.
7. **Area.** The same load and hours on a field twice the area give half the dose.
8. **Not by water.** A disease that does not pass by water is never on a field and never dosed
   this way.
9. **Choices unchanged.** Two worlds alike but for a field's load make the same choices (who farms,
   who is hired, at what wage) until the first infection drawn.
10. **Saves.**
    - Saved with doses pending, loaded and lived on, it matches the world lived straight through.
    - Save → load → save is exact.
    - An older save loads with none pending.
    - Each refusal refuses; code 36 round-trips.
11. **Household-resolved.** The same work lived household-resolved gives the same doses. To be
    checked in the slice: at which midnight a resolved day's doses are drawn.
12. **Accounting.** For each disease, what was carried and shed onto a field equals what lies
    there, plus what washed, seeped and decayed, plus what was handled.

### D6. What to measure

- **First, report only (before building):** a probe on the head that changes nothing. At each
  field work step it sums the would-be dose for a sweep of `handled_m2_per_h` values, by worker
  and by whether a sewer is led onto the field. Read on:
  - a scene world with a sewer, its farm and an outbreak brought upstream by the observer's plague
    tool;
  - any kept world where a sewer is led onto a field. §8 19's sixth item records that no fixture
    keeps a sewage farm over three years, so the lived effect may be nil; the probe says how often
    a load and a worker meet at all.

  Choose the value from it, recorded in §9 and flagged as tuning.
- **Once built:**
  - cases by acquisition, the field arm apart, and on fields no sewer is led onto apart;
  - over an outbreak, the share of farm households' people taken against others in the same
    settlement (oriented by 12-12 §3's direction, not graded);
  - sources suspected and closed in settlements with a farm;
  - Gate B (ADR-0011 §5, which covers cases), the notables' gate, and a dashboard pair, measured
    alone.

### D7. Risks

- **The value decides everything.** A farm can take a whole sewer's flow, so a value set too high
  takes every worker in every outbreak; too low, nothing shows. Probe first, and a `NUDGE:` if it
  is pinned to a figure.
- **The figures are not the core's diseases'.** 12-12 §3's figures are for other diseases in a
  modern setting. Only their direction is used.
- **Ordinary fields.** Reading the whole node also doses those who work a field a silent shedder
  worked: a small route between field workers through the soil. 05-07 §4 found no grounded
  hazard between co-workers, but this is a conserved load, not a hazard between people. It is
  counted apart; question 3 can restrict it to farmed fields.
- **Misattribution.** A farm household's sickness is tallied against its water, so a polity may
  close a source that is not the cause. Plausible, and reported; never corrected by authoring.
- **Plot check.** Nothing names an outcome. No hazard is authored for farms or for any kind of
  worker; doses follow the load, the hours and the area.
- **Old saves:** none pending on load (declared).
- **Other ground** (`Node::Ground`: a pit, a gathering block or a way someone shedding worked) is
  the same physics and is left out (question 6).

### D8. Questions for the owner

1. **Adopt the route** as an amendment to ADR-0021 §4–§5, lifting ADR-0044 §7's deferral for
   workers; produce stays deferred. **Recommended.**
2. **The gate:** diseases that pass by water pass to those who work a loaded field (recommended,
   as ADR-0045's food route), or a new `soil` route key in content (a content API change that lets
   a disease opt in or out).
3. **Which load:** the field's whole load (recommended), or only while a sewer is led onto the
   field.
4. **The value:** `handled_m2_per_h` set from D6's probe as a tuning value, oriented by 12-12 §3's
   direction (recommended), or 0 in the core until a disease that lasts in soil is authored.
5. **Beliefs:** workers neither know nor weigh the risk now (recommended). A tally of fields as
   sources, and a polity's barriers (12-12 §6), come later as their own design, once lived
   outbreaks show farm cases.
6. **Other ground worked** (`Node::Ground`): not now (recommended), or the same rule in the same
   slice.
7. **Measure first:** run D6's probe before building. **Recommended.**

---

## Order and cost

- **A:** measure first (A6's counter, report only), then one slice in civ-land, civ-agents and
  civ-sim: the heir field, passing, the daily test, lapses, words, the schema and refusals.
  **Small to medium.**
- **B:** measure first (B6's probe, report only), then one slice: `JobOption` and `Activity`, five
  payment functions, counters, the schema and refusals. **Small.**
- **C:** one function, about twenty call sites, two content values and their diagnostics, scenes
  per kind. **Medium,** and the largest behavioural change of the three.
- **D:** measure first (D6's probe, report only), then one slice in civ-agents, civ-content and
  civ-sim: two hooks, the pending list, an acquisition code, a content value, words, the schema
  and refusals, with the ADR-0021 amendment. **Small.**

Each is taken alone with its own dashboard pair, after partial sowing and the crowding
calculation, in the order the owner chooses.
