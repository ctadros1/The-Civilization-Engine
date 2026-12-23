# Persistence and Interfaces

This describes the integrated `main` tree as of 2026-10-24. Current versions are TCE wire **1.104**, save schema **192**, and content API **179**. They can advance on later commits; the schema constants and content pack remain authoritative.

## Content loading

`civ-content` reads the `content/` TOML packs into strict typed definitions. IDs name a pack, kind and item. The compiler checks file identity, references, numeric ranges, activity and recipe constraints, policy vocabulary and dependencies before constructing an immutable `ContentRegistry`. Stable diagnostics include codes and source locations for command-line and agent tooling.

The registry retains an artifact fingerprint over the source files and a semantic fingerprint over compiled content. World metadata keeps content identity so a save can report the rules it used. Formatting-only source changes need not alter the semantic fingerprint.

## Wire envelope and payloads

`commons-wire` defines an engine-neutral binary envelope; `civ-schema` defines FlatBuffers payloads. The observer and host use the same versioned messages. The envelope records the payload schema, message kind, world epoch and ordering/correlation data needed for the frame's delivery class.

| Direction | Payloads | Semantics |
| --- | --- | --- |
| Host to observer | `Welcome`, `Snapshot`, `Events`, query `Response`, `Error` | Initial state, replaceable current view, ordered records and replies |
| Observer to host | `Hello`, `Command`, `Query`, `Heartbeat` | Connection, explicit state-changing intent, read request and liveness |

Snapshots can be superseded by newer snapshots. Events and command/query replies are ordered and correlated. A new world epoch separates messages for a loaded or newly created world from stale messages of the prior world. `civ-host` validates frames and requests before dispatch.

Wire changes are append-only within a major version: append fields and enum values, never renumber, retype or remove existing fields. `tools/gen-schema.sh` generates Rust, TypeScript and C++ readers from the pinned FlatBuffers compiler; CI checks generated files against the schemas. The web adapter keeps generated TypeScript behind `web/src/net/messages.ts`.

## Snapshots and migration

`commons-persist` stores named sections in a versioned, checksummed container. It records engine and schema identity, world and snapshot IDs, lengths and section checksums, and applies configured compression. Readers enforce limits and reject corrupt or incompatible data.

`civ-sim` maps authoritative state into sections for the clock and scheduler, terrain and land, households and people, buildings, economy, knowledge, institutions, social memory, settlements and residence histories. M5 adds household price reports, cross-settlement trade and convergence records, remembered buildings and provenance, polity claims and views, agreements and payments, and crossings and work contributions. M6 adds aquifer and runoff state, springs and wells, water draws and contaminant loads, infections and outbreaks, observation and suspicion records, drought influence, fire state and ignitions, conflagrations and per-fire response actions. M9 adds resolution settings, household day blocks and climate influence records. M10a adds fixed water-power installations, fuel and works; M10b adds lamps, rail, trains and gas infrastructure; M10c adds care and initial birth-care state. Derived power remains calculated from river discharge and installation properties, not saved as a competing source of truth. The sections expand as new facts become authoritative. Derived indexes, market summaries, relationship labels and annual settlement accounts are reconstructed from their source records rather than persisted as competing truth.

Supported older saves use explicit migrations. Save-schema meaning changes require a version bump and migration. The policy is **refusal, never repair**: if identity, checksum, version or invariants fail, the loader reports the problem rather than guessing at intent. Save → load → save tests compare raw section digests.

Snapshots preserve state, not a deterministic event replay. World generation is reproducible from its seed and inputs on one build; the simulation run is not promised to repeat. Continuing a saved world preserves the same future state as continuing without the save at the supported boundary, as checked by Gate A ([ADR-0011](../../decisions/0011-execution-modes.md) §5).

## C interface

`civ-ffi` exports one symbol, `tce_get_api`, which returns a versioned table of function pointers. A host creates a kernel, submits `commons-wire` frames, polls ordered output, copies the latest snapshot into caller-owned memory, optionally serves observer panels, and destroys the kernel. The interface avoids Rust-owned buffers and catches panics so they cannot unwind through C/C++.

The generated header and C harness check ABI layout and runtime framing. The Windows Unreal plugin and packaged M2 client use this boundary; the simulation remains independent of Unreal. See [ADR-0005](../../decisions/0005-kernel-c-interface.md).

## Cross-boundary feature path

Features with persisted observer state usually cross these layers:

1. A domain crate owns the state and rules.
2. `civ-sim` composes the domain behavior and maps authoritative state to save sections.
3. `civ-schema` appends wire payload fields; `civ-sim/src/frames/` builds the observer representation.
4. `civ-host` validates commands and queries and dispatches them.
5. `web/src/net/messages.ts` decodes messages; panels render state and send commands.
6. Content additions go through `civ-content`; generated schema artifacts are regenerated from the source schema.

M4 illustrates the path: `civ-agents` owns polities, laws and claims, save sections preserve durable histories, and Government and Order frames expose kernel-authored views. M5 extends it across settlements; M6 adds water, sickness, fire, floods and war; M7 adds elections, courts and precedent, organizations, trade policy, credit, debts and coin. M8 adds saved ways and traffic, vehicles, planning, land and structural response. M9 adds per-settlement resolution and climate commands. M10 adds powered works, rail and gas lighting, then care and birth-care systems. These features append fields to the boundary and add versioned save sections with explicit migrations; see the focused guides for current scope. The observer renders those facts and forwards commands. It does not decide outcomes. See [development history](development-history.md) and the corresponding milestone entries in [the project plan](../../PROJECT_PLAN.md#7-milestones) for current feature and migration details.

See [AGENTS.md](../../AGENTS.md) for the complete schema and save change checklist, and [architecture and data flow](architecture-and-data-flow.md) for the process boundaries.
