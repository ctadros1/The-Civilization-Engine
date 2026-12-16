# Brief: the observer removes a deposit

Status: **built** (2026-12-03, option (i): `Sim::remove_deposit`, wire 1.117 `RemoveDeposit`,
`removed_kg` and chronicle code 78 within saves 221, the "Remove what is left" map tool; ADR-0010
§1 amended). Written by Claude under standing owner authority. The
recommended option needs no knowledge change, so building it is under standing authority as an
ADR-0010 amendment. If the owner prefers option (ii) of §3, the knowledge part is the owner's.
Source: plan §2 ("Place or remove resource deposits (M3)"); §8 31, seventh item. Only
`PlaceDeposit` exists (ADR-0010 §1), and removal was never built or decided against.

## 1. What a deposit is now (checked in the code, `80372621`)

- **The body:** a body with a permanent id, a good, a disc in plan, cover, thickness, quality,
  whether it shows, and an inventory (`civ-land/src/deposits.rs`).
  - `taken_kg` grows as it is dug, and `left_kg()` is what remains.
  - ADR-0010 §1: "what is taken plus what is left is always the initial amount".
- **References:** other records point at a body by its id:
  - pits and heaps (earthworks link to their deposit);
  - a settlement's knowledge of it, with its finder and date;
  - the chronicle's find and placing entries.
- **A body with nothing left is already handled everywhere:**
  - digging yields nothing (`digging.rs`: the dig returns 0 when `left_kg() <= 0`);
  - picking, the choice of a body to dig, prospecting's targets and a recipe's "needs known"
    all filter on `left_kg() > 0`.
  - A body worked out by people is therefore already dropped from everyone's choices the day it
    empties. That is an existing simplification: nobody has to visit it to learn it is spent.

## 2. What removal should mean

Geology does not vanish, so "remove" is read as the observer **taking what is left out of the
ground**, as placing puts a body in it. The body record stays, so nothing that points at it
dangles. Its inventory becomes zero by a new `removed_kg`. The invariant becomes "taken plus
removed plus left is the initial amount" (an ADR-0010 §1 amendment).

- **A pit already open on it:** its work stops as when people work a body out (the existing
  `left_kg() <= 0` path). The pit and heap stay as earthworks.
- **What people know:** the settlement's knowledge record stays. What changes depends on §3.
- **The chronicle:** one recorded influence: "The observer took the 4,200 kg of clay left at the
  bend below Heronbank out of the ground." This is a new `ChronicleKind` appended within saves
  221, carrying the influence id (ADR-0016 §5, every use is logged).
- **Refused:** a body already empty, or an id that is not a body.

## 3. The choice: when do people learn it is gone?

- **(i) As they learn a worked-out body is gone today (recommended).**
  - The body drops from every choice the day it is emptied, by the existing filters.
  - No knowledge change; the simplification of §1 extends to the observer's removal.
- **(ii) Only when someone next visits or digs it.**
  - This is more faithful: ADR-0016 §5 says interventions are known only as perceived.
  - It needs a per-settlement belief of what is left in a known body. That changes how bodies
    are known (ADR-0043's territory), and it would change worked-out bodies too.
  - This is the owner's choice. It is better taken as its own item for all bodies than smuggled
    in with a god tool.

## 4. The build, if (i)

| Part | Change |
|---|---|
| Kernel | `Sim::remove_deposit(id)`: sets `removed_kg = left_kg()`, logs the influence and the chronicle entry. |
| Saves | `removed_kg` and the chronicle code appended within schema 221 (unreleased); an older save reads 0. |
| Wire | 1.117: the command `RemoveDeposit { deposit: ulong }`. The deposits page shows "removed by the observer" with the kilograms. |
| Web | A "Remove what is left" button on a deposit's page, with a preview of only what is certain (the good, the kilograms left, the settlements that know it, an open pit if any). |
| ADR | ADR-0010 §1's invariant, amended under standing authority. |

## 5. Gates

- **A scene:** a settlement digging a known clay body; the observer removes it mid-dig.
  - The pit's next day yields nothing, and the potter's recipe no longer counts it as known.
  - The chronicle entry names the kilograms, and a save and load in between is exact.
  - It fails before (the command refused or ignored).
- A body placed and then removed leaves "taken plus removed plus left" equal to the initial
  amount.
- The chain with an end-to-end test of the button.

## 6. Size

Medium: one command, one field, one chronicle code, one page line and a button.
