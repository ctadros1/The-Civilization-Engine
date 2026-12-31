//! The kernel's composition root (plan §3): one world's authoritative state and the operations
//! the host performs on it.
//!
//! - [`Sim`] owns a world: its identity, the clock and scheduler, the permanent-id counter, the
//!   terrain and water (immutable after generation, shared by `Arc`), the land and its wild
//!   stocks, the people, and the content it runs with. One thread drives it.
//! - [`persist`] saves it as, and loads it from, `commons-persist` generations (ADR-0002).
//! - [`frames`] builds boundary payloads from it (ADR-0001); [`labels`] and [`look`] name what the
//!   world has become, for the observer alone.
//!
//! Advancing time delivers cadence boundaries (a day boundary grows and wastes the land's
//! stocks) and the people's scheduled events, in time order (ADR-0003).

#![forbid(unsafe_code)]

mod equip;
mod focus;
pub mod frames;
pub mod labels;
pub mod look;
pub mod observation;
pub mod persist;
pub mod relations;
pub mod skip;
pub mod ward;

pub use focus::{DETAILED_AT_LEAST_DAYS, DETAILED_UP_TO, FocusPolicy};

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub use civ_agents::Approximations;
use civ_agents::params::{Brought, Catalog, PeopleParams, RegimeDef};
use civ_agents::{AgentEvent, Ctx, Founded, Population, Spawned};
use civ_content::ContentRegistry;
use civ_core::laps;
use civ_core::time::DEFAULT_WORLD_START;
use civ_core::{Cadence, Date, Due, Followups, IdAllocator, ScheduleError, Scheduler, SimTime};
use civ_land::{Land, LandParams};
use civ_world::nav::NavGrid;
use civ_world::{GenError, GenerateRequest, MapStats, Progress, WorldMap};

/// Simulation cell size of new worlds, metres (plan §6).
pub const CELL_SIZE_M: f64 = 8.0;
/// Map sizes offered for new worlds, in cells per side: 2, 4, 8 and 16 km at 8 m cells. The plan's
/// default world is the largest (§6); the smaller ones exist for quick iteration.
pub const MAP_SIZES: [u32; 4] = [256, 512, 1024, 2048];
/// The map size new worlds get unless another is chosen.
pub const DEFAULT_MAP_SIZE: u32 = 2048;
/// Simulated seconds per real second at 1x: one in-game day per 15 real minutes (plan §4.4).
pub const SPEED_1X: f32 = 96.0;
/// The Detailed-mode speeds as multiples of 1x (plan §4.4).
pub const SPEED_MULTIPLIERS: [f32; 3] = [1.0, 3.0, 10.0];
/// The Accelerated-mode speeds as multiples of 1x (ADR-0011): 60x, 600x and Max, which is as fast
/// as the kernel lives, an infinite speed.
pub const ACCELERATED_MULTIPLIERS: [f32; 3] = [60.0, 600.0, f32::INFINITY];
/// The fastest Detailed speed, in simulated seconds per real second: faster ones are Accelerated.
pub const MAX_DETAILED_SPEED: f32 = SPEED_1X * 10.0;
/// The fastest paced speed, in simulated seconds per real second; beyond it there is only Max.
pub const MAX_PACED_SPEED: f32 = SPEED_1X * 600.0;
/// Max: as fast as the kernel lives, a day at a time.
pub const SPEED_MAX: f32 = f32::INFINITY;

/// How the kernel advances (ADR-0011 §1), as its speed implies: a setting, never world state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Up to 10x: every event as it falls, the clock stopping at any minute.
    #[default]
    Detailed,
    /// 60x, 600x and Max: a day at a time, the clock stopping, publishing and saving only at
    /// midnight (ADR-0011 §2), with the approximations it declares (§4).
    Accelerated,
}

impl Mode {
    /// The mode a speed implies.
    pub fn of_speed(speed: f32) -> Mode {
        if speed > MAX_DETAILED_SPEED {
            Mode::Accelerated
        } else {
            Mode::Detailed
        }
    }
}

/// The approximations made in `mode`: those set, in Accelerated mode; none in Detailed mode.
fn in_mode(set: Approximations, mode: Mode) -> Approximations {
    match mode {
        Mode::Accelerated => set,
        Mode::Detailed => Approximations::NONE,
    }
}
/// Longest world name kept, in bytes.
pub const MAX_NAME_LEN: usize = 64;
/// Name given to a world created without one.
pub const DEFAULT_NAME: &str = "Unnamed world";

/// What a new world is made from. Everything else comes from the preset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewWorld {
    /// Display name; normalised by [`normalize_name`].
    pub name: String,
    /// World-generation seed.
    pub seed: u64,
    /// Content id of the world-generation preset, for example `core:worldgen/river_valley`.
    pub preset_id: String,
    /// Cells per side; the map is square.
    pub size_cells: u32,
    /// People in the founding band; 0 means the people profile's default.
    pub band_size: u32,
    /// People in each further founding group, each a band of its own whose site is chosen
    /// together with the first's (ADR-0018 §6); 0 means the default. At most
    /// [`civ_agents::MAX_FOUNDING_GROUPS`] groups in all.
    pub neighbours: Vec<u32>,
    /// Whether the founding groups know where each other camped when they arrive (ADR-0018 §6,
    /// M5a slice AM); otherwise each finds the others only by contact.
    pub neighbours_known: bool,
    /// Content id of the property regime (ADR-0007); empty means the content's default.
    pub regime_id: String,
    /// Content id of the start: techniques founders bring besides the people profile's (brief
    /// `start-technology.md`); empty means the profile's alone, a world as it was before starts.
    pub start_id: String,
    /// Content id of each founding group's culture prior, the first band's first (brief
    /// `culture-priors.md`): how that group's founders are drawn. An empty entry, or none past the
    /// list's end, means the content's own priors, a group as it was before cultures.
    pub cultures: Vec<String>,
}

pub use equip::SCENARIO_MARK;

/// Who and what a world is. Fixed when the world is created.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldMeta {
    /// Stable identity across every save of the world.
    pub world_id: [u8; 16],
    /// Display name.
    pub name: String,
    /// World-generation seed.
    pub seed: u64,
    /// Preset the terrain was generated from.
    pub preset_id: String,
    /// [`civ_world::GENERATOR_VERSION`] of the build that generated the terrain.
    pub generator_version: u32,
    /// Wall-clock creation time, Unix milliseconds.
    pub created_unix_ms: i64,
    /// Effective generation parameters, by name. Provenance only: terrain is saved, never
    /// regenerated from these.
    pub params: Vec<(String, f64)>,
    /// Content id of the property regime the world lives under (ADR-0007), fixed when it is
    /// created; empty for the rules every world lived by before regimes.
    pub regime_id: String,
    /// Content id of the start the world was created with (brief `start-technology.md`), fixed
    /// when it is created; empty for a world whose founders brought the people profile's alone.
    pub start_id: String,
    /// Each founding group created under a culture prior (brief `culture-priors.md`): the
    /// settlement it founded and the culture's content id, in founding order. Provenance and the
    /// founders' first draws only; empty for a world whose groups drew as the content does.
    pub cultures: Vec<(civ_core::PermanentId, String)>,
    /// Whether it was created from a labelled scenario (slice B10), with machines or homes already
    /// in place: true for good, so that [`equip::SCENARIO_MARK`] stands wherever the world is shown.
    pub equipped: bool,
}

impl WorldMeta {
    /// The world id as lowercase hex.
    pub fn world_id_hex(&self) -> String {
        commons_persist::hex(&self.world_id)
    }
}

/// One content pack a world ran with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackStamp {
    /// Pack id.
    pub id: String,
    /// Human-facing version.
    pub version: String,
    /// BLAKE3 of the pack's files.
    pub artifact_fingerprint: [u8; 32],
}

/// The content a world's state was produced with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentStamp {
    /// Semantic fingerprint of the content (see `civ-content`).
    pub fingerprint: [u8; 32],
    /// The packs.
    pub packs: Vec<PackStamp>,
}

impl ContentStamp {
    /// The stamp of the loaded content.
    pub fn of(registry: &ContentRegistry) -> Self {
        ContentStamp {
            fingerprint: registry.fingerprint,
            packs: registry
                .packs
                .iter()
                .map(|p| PackStamp {
                    id: p.id.clone(),
                    version: p.version.clone(),
                    artifact_fingerprint: p.artifact_fingerprint,
                })
                .collect(),
        }
    }
}

/// Events the kernel schedules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimEvent {
    /// A person's activity step ends (ADR-0003).
    Agent(AgentEvent),
}

/// Scheduler phase of people's events.
pub const PHASE_AGENT: u8 = 1;

/// What a world's people and land run by. Compiled from the loaded content, never saved: a world
/// saved with other content runs by the content loaded now (the save browser says so).
#[derive(Debug)]
pub struct Rules {
    /// How people live.
    pub people: PeopleParams,
    /// Habitats and wild resources.
    pub land: LandParams,
    /// The activities people can do.
    pub catalog: Catalog,
}

impl Rules {
    /// The rules of the loaded content.
    pub fn of(content: &ContentRegistry) -> Rules {
        Rules::started(content, None)
    }

    /// The rules of the loaded content for a world created with `start` (brief
    /// `start-technology.md`): the start's techniques follow the people profile's founders, so
    /// every draw of the profile's is as a world without it makes, and the skill levels it gives
    /// go to the founders who bring its work; and the crops it names are grown beside the grain
    /// (slice B20c). Nothing else differs: a start is knowledge people carry, never buildings,
    /// fields or institutions, nor goods but the tools and the seed that work needs.
    pub fn started(content: &ContentRegistry, start: Option<&civ_content::StartDef>) -> Rules {
        let mut people = content.people.params.clone();
        if let Some(start) = start {
            people
                .knowledge
                .founders
                .extend(start.founders.iter().copied());
            people.knowledge.start_skills.clone_from(&start.skills);
            people.farm.second.clone_from(&start.crops);
            if let Some(e) = &start.equipped {
                people.band.brought = Brought {
                    stores: (e.stores.iter())
                        .map(|(good, days, bands)| (*good, *days, bands.0.clone()))
                        .collect(),
                    ready_days: e.provisions_days.unwrap_or(people.band.provisions_days),
                };
            }
        }
        Rules {
            people,
            land: content.land.params.clone(),
            catalog: content.catalog.clone(),
        }
    }
}

/// The climatology of a world's landscape (ADR-0012 §2): drawn from the content's weather and
/// crops, the map's annual precipitation, the people's latitude and the preset. Derived when a
/// world is made or loaded, never saved.
pub(crate) fn climatology(
    rules: &Rules,
    map: &WorldMap,
    preset_id: &str,
    seed: u64,
) -> civ_land::Climatology {
    civ_land::Climatology::new(
        &rules.land.weather,
        &rules.land.water,
        &rules.catalog.crops,
        f64::from(map.climate.precipitation_mm_per_yr),
        rules.people.latitude_deg,
        civ_land::weather::landscape_key(preset_id),
        seed,
    )
}

/// The climatology of preset `preset`'s landscape for a world of `seed`, as a world made from it
/// would have (see [`climatology`]), without making the map: its annual precipitation is the
/// preset's own.
pub fn climatology_of(
    content: &ContentRegistry,
    preset: &civ_content::WorldgenPreset,
    seed: u64,
) -> civ_land::Climatology {
    let rules = Rules::of(content);
    civ_land::Climatology::new(
        &rules.land.weather,
        &rules.land.water,
        &rules.catalog.crops,
        f64::from(preset.params.precipitation_mm_per_yr as f32),
        rules.people.latitude_deg,
        civ_land::weather::landscape_key(&preset.id),
        seed,
    )
}

/// What one advance of the clock did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Advance {
    /// Simulated minutes the clock moved by.
    pub minutes: i64,
    /// Day boundaries crossed.
    pub days: u32,
    /// Month boundaries crossed.
    pub months: u32,
    /// Year boundaries crossed.
    pub years: u32,
    /// The stop check ended it with work left ([`Sim::advance_minutes_or_stop`]): the world may
    /// then stand part way ([`Sim::part_way`]).
    pub stopped: bool,
}

/// Why an operation on a world failed.
#[derive(Debug)]
pub enum SimError {
    /// The content has no preset with this id.
    UnknownPreset(String),
    /// The content has no property regime with this id.
    UnknownRegime(String),
    /// The content has no start with this id (brief `start-technology.md`).
    UnknownStart(String),
    /// The content has no culture with this id (brief `culture-priors.md`).
    UnknownCulture(String),
    /// More cultures were named than the world has founding groups.
    TooManyCultures { cultures: usize, groups: usize },
    /// A world is made with at most [`civ_agents::MAX_FOUNDING_GROUPS`] founding groups.
    TooManyGroups(usize),
    /// A founding band must have between the people profile's smallest and largest size.
    InvalidBandSize {
        /// What was asked for.
        size: u32,
        /// The smallest band allowed.
        min: u32,
        /// The largest band allowed.
        max: u32,
    },
    /// Speeds must be from 1 to [`MAX_PACED_SPEED`], or [`SPEED_MAX`].
    InvalidSpeed(f32),
    /// World generation failed or was cancelled.
    Generation(GenError),
    /// The scheduler refused to advance.
    Schedule(ScheduleError),
}

impl fmt::Display for SimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimError::UnknownPreset(id) => write!(f, "there is no world preset `{id}`"),
            SimError::UnknownRegime(id) => write!(f, "there is no property regime `{id}`"),
            SimError::UnknownStart(id) => {
                write!(f, "there is no start `{id}` in the loaded content")
            }
            SimError::UnknownCulture(id) => {
                write!(f, "there is no culture `{id}` in the loaded content")
            }
            SimError::TooManyCultures { cultures, groups } => write!(
                f,
                "{cultures} cultures were named for {groups} founding groups (at most one each)"
            ),
            SimError::TooManyGroups(n) => write!(
                f,
                "{n} founding groups is too many (at most {})",
                civ_agents::MAX_FOUNDING_GROUPS
            ),
            SimError::InvalidBandSize { size, min, max } => write!(
                f,
                "a founding band of {size} is out of range ({min} to {max} people)"
            ),
            SimError::InvalidSpeed(speed) => write!(
                f,
                "speed {speed} is out of range (1 to {MAX_PACED_SPEED} simulated seconds per second, \
                 or Max)"
            ),
            SimError::Generation(e) => e.fmt(f),
            SimError::Schedule(e) => write!(f, "the scheduler stopped: {e}"),
        }
    }
}

impl std::error::Error for SimError {}

/// What a switch of resolution is checked against (ADR-0032 §3): the invariants, what is held
/// and the books.
type SwitchCheck = (
    civ_agents::population::SwitchInvariants,
    Vec<f64>,
    civ_agents::person::Flows,
);

fn switch_check(people: &Population, land: &Land) -> SwitchCheck {
    (
        people.switch_invariants(land),
        people.goods_held(),
        people.flows(),
    )
}

/// With debug checks on (the suite's profile), a switch of resolution changes nobody, no holding
/// and no good beyond what the books account for (ADR-0032 §3).
fn check_switch(before: &SwitchCheck, after: &SwitchCheck) {
    debug_assert_eq!(before.0, after.0, "a switch of resolution changed a record");
    debug_assert!(
        civ_agents::population::unaccounted(
            before.1.len().max(after.1.len()),
            (&before.1, &before.2),
            (&after.1, &after.2),
        )
        .is_empty(),
        "a switch of resolution left goods unaccounted"
    );
}

/// One world and everything the kernel knows about it.
#[derive(Debug)]
pub struct Sim {
    meta: WorldMeta,
    map: Arc<WorldMap>,
    stats: MapStats,
    scheduler: Scheduler<SimEvent>,
    ids: IdAllocator,
    paused: bool,
    speed: f32,
    /// How the kernel advances now, and a change of mode held for the next midnight.
    mode: Mode,
    mode_next: Option<Mode>,
    /// The settlements to be household-resolved from the next midnight (ADR-0032 §1), and
    /// whether people's execution is to be brought in line before the next event (after a load,
    /// or a change made while the clock stands at a midnight). A setting, never saved.
    resolution_next: Option<BTreeSet<civ_core::PermanentId>>,
    reconcile_due: bool,
    /// Resolutions chosen at each midnight from the observer's focus (ADR-0032 §6), when the
    /// observer has turned it on. A setting, never saved.
    focus_policy: Option<FocusPolicy>,
    /// The person the observer follows, whether or not resolutions go by the focus: they keep
    /// their decision receipts (L14). A setting, never saved.
    followed: Option<civ_core::PermanentId>,
    /// The approximations Accelerated mode makes (ADR-0011 §4): all it declares, unless a test
    /// has switched some off. Detailed mode makes none. A setting, never saved.
    approximations: Approximations,
    /// Simulated seconds owed: not yet a whole minute in Detailed mode, not yet a whole day in
    /// Accelerated mode.
    carry_seconds: f64,
    /// The last advance found events without end at the minute the clock stands at. Not saved.
    stuck: bool,
    content: ContentStamp,
    content_changed: bool,
    /// Flood banks whose records were set right as the world was loaded.
    banks_mended: usize,
    /// What the people and land run by (from the loaded content).
    rules: Arc<Rules>,
    /// The world's property regime, from the loaded content by the id the world keeps.
    regime: RegimeDef,
    /// Where people can walk, and how fast. Derived from the map and the rules.
    nav: Arc<NavGrid>,
    /// Habitat patches, wild stocks and settlements.
    land: Land,
    /// People, households and their history.
    people: Population,
    /// Why the founding band could not settle, when it could not. Not saved.
    founding_problem: Option<String>,
    /// The names of the start and the cultures the world was created with, from the loaded
    /// content by the ids its meta keeps, for the observer (wire 1.123). Not saved.
    founding_names: FoundingNames,
    /// The snapshot this state was last written to or loaded from.
    last_snapshot: Option<[u8; 16]>,
    /// That snapshot's generation number (0 = never saved).
    generation: u64,
    /// The state changed since it was last saved or loaded.
    dirty: bool,
}

/// The display names of the start and the cultures a world was created with (wire 1.123),
/// looked up in the loaded content by the ids [`WorldMeta`] keeps. Derived, never saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct FoundingNames {
    /// The start's name; empty for a world created without one.
    start: String,
    /// Each culture's name by content id.
    cultures: Vec<(String, String)>,
}

impl FoundingNames {
    /// The names `meta`'s start and cultures have in `content`; an id it lacks is named by itself
    /// (a world needing a start or culture the content lacks is refused before it gets here).
    fn of(meta: &WorldMeta, content: &ContentRegistry) -> FoundingNames {
        let start = match meta.start_id.as_str() {
            "" => String::new(),
            id => content
                .start(id)
                .map_or_else(|| id.to_owned(), |s| s.name.clone()),
        };
        let mut cultures: Vec<(String, String)> = Vec::new();
        for (_, id) in &meta.cultures {
            if cultures.iter().all(|(known, _)| known != id) {
                let name = content
                    .culture(id)
                    .map_or_else(|| id.clone(), |c| c.name.clone());
                cultures.push((id.clone(), name));
            }
        }
        FoundingNames { start, cultures }
    }
}

/// Normalises a world name: control characters become spaces, runs of whitespace collapse,
/// the result is cut to [`MAX_NAME_LEN`] bytes, and an empty name becomes [`DEFAULT_NAME`].
pub fn normalize_name(name: &str) -> String {
    let words: Vec<&str> = name
        .split(|c: char| c.is_whitespace() || c.is_control())
        .collect();
    let joined = words
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::with_capacity(joined.len().min(MAX_NAME_LEN));
    for c in joined.chars() {
        if out.len() + c.len_utf8() > MAX_NAME_LEN {
            break;
        }
        out.push(c);
    }
    let out = out.trim_end().to_owned();
    if out.is_empty() {
        DEFAULT_NAME.to_owned()
    } else {
        out
    }
}

impl Sim {
    /// Generates a new world. `progress` is called from this thread; raising `cancel` stops
    /// generation with [`GenError::Cancelled`].
    pub fn create(
        request: &NewWorld,
        content: &ContentRegistry,
        progress: &mut dyn FnMut(Progress),
        cancel: &AtomicBool,
    ) -> Result<Sim, SimError> {
        let most = civ_agents::MAX_FOUNDING_GROUPS;
        Sim::create_as(request, content, progress, cancel, None, most)
    }

    /// Generates a new world with the identity `world_id` rather than a fresh one: a test's world
    /// then lives the same life every run (an identity orders the events of an instant).
    #[doc(hidden)]
    pub fn create_for_tests(
        request: &NewWorld,
        content: &ContentRegistry,
        world_id: [u8; 16],
    ) -> Result<Sim, SimError> {
        Sim::create_as(
            request,
            content,
            &mut |_| {},
            &AtomicBool::new(false),
            Some(world_id),
            civ_agents::MAX_FOUNDING_GROUPS,
        )
    }

    /// [`Sim::create_for_tests`] with as many founding groups as are asked for, for a bench of
    /// more settlements than a world may be founded with (live-scale slice L01).
    #[doc(hidden)]
    pub fn create_crowded_for_tests(
        request: &NewWorld,
        content: &ContentRegistry,
        world_id: [u8; 16],
    ) -> Result<Sim, SimError> {
        Sim::create_as(
            request,
            content,
            &mut |_| {},
            &AtomicBool::new(false),
            Some(world_id),
            usize::MAX,
        )
    }

    fn create_as(
        request: &NewWorld,
        content: &ContentRegistry,
        progress: &mut dyn FnMut(Progress),
        cancel: &AtomicBool,
        identity: Option<[u8; 16]>,
        most_groups: usize,
    ) -> Result<Sim, SimError> {
        let preset = content
            .preset(&request.preset_id)
            .ok_or_else(|| SimError::UnknownPreset(request.preset_id.clone()))?;
        let band = &content.people.params.band;
        let size_of = |size: u32| match size {
            0 => Ok(band.default_size),
            size if (band.min_size..=band.max_size).contains(&size) => Ok(size),
            size => Err(SimError::InvalidBandSize {
                size,
                min: band.min_size,
                max: band.max_size,
            }),
        };
        let groups = 1 + request.neighbours.len();
        if groups > most_groups {
            return Err(SimError::TooManyGroups(groups));
        }
        let mut sizes = vec![size_of(request.band_size)?];
        for &size in &request.neighbours {
            sizes.push(size_of(size)?);
        }
        // A start the content does not have is refused before any work begins, never replaced.
        let start = match request.start_id.as_str() {
            "" => None,
            id => Some(
                content
                    .start(id)
                    .ok_or_else(|| SimError::UnknownStart(id.to_owned()))?,
            ),
        };
        // So is a culture it does not have, or more than there are groups (brief
        // `culture-priors.md`).
        if request.cultures.len() > groups {
            return Err(SimError::TooManyCultures {
                cultures: request.cultures.len(),
                groups,
            });
        }
        let mut cultures = Vec::with_capacity(request.cultures.len());
        for id in &request.cultures {
            cultures.push(match id.as_str() {
                "" => None,
                id => Some(
                    content
                        .culture(id)
                        .ok_or_else(|| SimError::UnknownCulture(id.to_owned()))?,
                ),
            });
        }
        let generate = GenerateRequest {
            seed: request.seed,
            width_cells: request.size_cells,
            height_cells: request.size_cells,
            cell_size_m: CELL_SIZE_M,
            params: preset.params.clone(),
        };
        let map = civ_world::generate(&generate, progress, cancel).map_err(SimError::Generation)?;
        let regime = if request.regime_id.is_empty() {
            content.catalog.default_regime()
        } else {
            content.catalog.regime(&request.regime_id)
        };
        let regime_id = match regime {
            Some(r) => r.id.clone(),
            None if request.regime_id.is_empty() => String::new(),
            None => return Err(SimError::UnknownRegime(request.regime_id.clone())),
        };
        let world_id = identity
            .map_or_else(commons_persist::random_id, Ok)
            .unwrap_or_else(|_| {
                // No OS randomness: fall back to time and seed. Identity only needs to be unique
                // among this player's worlds.
                let t = commons_persist::now_unix_ms() as u64;
                let a = civ_core::rng::key(&[t, request.seed]);
                let b = civ_core::rng::key(&[a, t]);
                let mut id = [0u8; 16];
                id[..8].copy_from_slice(&a.to_le_bytes());
                id[8..].copy_from_slice(&b.to_le_bytes());
                id
            });
        let meta = WorldMeta {
            world_id,
            name: normalize_name(&request.name),
            seed: request.seed,
            preset_id: preset.id.clone(),
            generator_version: civ_world::GENERATOR_VERSION,
            created_unix_ms: commons_persist::now_unix_ms(),
            params: preset
                .params
                .named_values()
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
            regime_id,
            start_id: start.map(|s| s.id.clone()).unwrap_or_default(),
            cultures: Vec::new(),
            equipped: start.is_some_and(|s| s.equipped.is_some()),
        };
        let tiebreak_seed = civ_core::rng::key(&[
            request.seed,
            u64::from_le_bytes(world_id[..8].try_into().unwrap_or([0; 8])),
        ]);
        let scheduler = Scheduler::new(DEFAULT_WORLD_START, tiebreak_seed);
        let rules = Arc::new(Rules::started(content, start));
        progress(Progress {
            stage: "Growing wild plants",
            fraction: 1.0,
        });
        let climatology = climatology(&rules, &map, &meta.preset_id, meta.seed);
        let land = Land::create(
            &map,
            &rules.land,
            request.seed,
            DEFAULT_WORLD_START.day_index(),
            climatology,
        );
        let mut sim = Sim::assemble(
            meta,
            map,
            scheduler,
            IdAllocator::new(),
            ContentStamp::of(content),
            rules,
            land,
            Population::new(),
        );
        progress(Progress {
            stage: "The first people arrive",
            fraction: 1.0,
        });
        // Groups that find no room apart are left out, the last listed first, and the problem
        // kept to tell.
        let mut placed = sizes.len();
        let mut settled = Vec::new();
        while placed > 0 {
            match sim.settle_bands(&sizes[..placed], !sim.meta.equipped) {
                Ok(founded) if founded.len() == sizes.len() => {
                    if request.neighbours_known {
                        let day = sim.now().day_index();
                        sim.people.know_each_other(&founded, day);
                    }
                    settled = founded;
                    break;
                }
                Ok(founded) => {
                    if request.neighbours_known {
                        let day = sim.now().day_index();
                        sim.people.know_each_other(&founded, day);
                    }
                    sim.founding_problem = Some(format!(
                        "only {} of {} founding groups found room for fields apart",
                        founded.len(),
                        sizes.len()
                    ));
                    settled = founded;
                    break;
                }
                Err(why) if placed == 1 => {
                    sim.founding_problem = Some(why);
                    break;
                }
                Err(_) => placed -= 1,
            }
        }
        // Each group founded under a culture prior: its founders draw under it on the first
        // midnight, and the world records which group that was (brief `culture-priors.md`). A
        // group that found no room takes its culture with it.
        for (group, culture) in settled.iter().zip(&cultures) {
            if let Some(culture) = culture {
                sim.people
                    .give_founding_prior(group.settlement, culture.prior.clone());
                sim.meta
                    .cultures
                    .push((group.settlement, culture.id.clone()));
            }
        }
        // Deposits are laid down once, after the band arrives so its founding draws are as they
        // were before deposits existed (ADR-0010 §1).
        sim.land
            .place_deposits(&sim.map, &sim.rules.land, sim.meta.seed, &mut sim.ids);
        // What a labelled scenario's bands find on the first day (slice B10): they decide what to do
        // first only now that it is there.
        if let Some(equipped) = start.and_then(|s| s.equipped.as_ref()) {
            sim.equip(equipped, &settled);
        }
        sim.name_founding(content);
        Ok(sim)
    }

    /// Lays down, in a world being loaded, the bodies of the content's deposit rules added since
    /// its own were laid ([`civ_land::Land::place_new_deposits`]), each good told once in the
    /// chronicle (B18). Its people looked over the ground when these did not lie in it, so where
    /// they have looked is forgotten: ground is worth looking over again. Returns whether the
    /// world changed: once saved, it gains nothing the next time.
    pub(crate) fn gain_new_deposits(&mut self) -> bool {
        let (laid, before) = (self.land.deposit_rules, self.land.deposits.len());
        self.land
            .place_new_deposits(&self.map, &self.rules.land, self.meta.seed, &mut self.ids);
        let mut gained = std::collections::BTreeMap::<u16, u32>::new();
        for d in &self.land.deposits[before..] {
            *gained.entry(d.body.good).or_default() += 1;
        }
        if !gained.is_empty() {
            self.people.ground_looked = civ_agents::population::GroundLooked::default();
        }
        let now = self.now();
        for (good, bodies) in gained {
            let name = self.rules.catalog.goods[usize::from(good)]
                .name
                .to_lowercase();
            self.people.chronicle_push(
                now,
                civ_agents::history::ChronicleKind::DepositsGained,
                Vec::new(),
                None,
                None,
                f64::from(bodies),
                name,
            );
        }
        self.land.deposit_rules != laid
    }

    /// Brings a founding band of `size` people to the world now. They choose where to camp.
    pub fn found_band(&mut self, size: u32) -> Result<Founded, String> {
        self.found_bands(&[size]).map(|mut all| all.remove(0))
    }

    /// Brings founding groups of `sizes` people to the world now, each a band of its own, their
    /// sites chosen together (ADR-0018 §6).
    pub fn found_bands(&mut self, sizes: &[u32]) -> Result<Vec<Founded>, String> {
        self.settle_bands(sizes, true)
    }

    /// [`Sim::found_bands`], whose people decide what to do first only where `begin` says so: a
    /// labelled scenario's wait for what they find in place ([`Sim::equip`]).
    fn settle_bands(&mut self, sizes: &[u32], begin: bool) -> Result<Vec<Founded>, String> {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let founded = {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            if begin {
                civ_agents::found_bands(&mut self.people, &mut ctx, sizes)
            } else {
                civ_agents::found_bands_waiting(&mut self.people, &mut ctx, sizes)
            }
        };
        for (at, event) in pending {
            // Agent events are never scheduled before the next minute.
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
        self.dirty = true;
        founded
    }

    /// The observer sends a family to `at` (god tool): it joins the settlement there or makes
    /// camp (see [`civ_agents::spawn_family`]).
    pub fn spawn_family(&mut self, at: (f32, f32)) -> Result<Spawned, String> {
        self.spawn_families(at, 1).map(|mut all| all.remove(0))
    }

    /// The observer lays down a deposit of good `good` (a content id) at `at` (metres), a disc of
    /// `radius_m` showing at the surface or under the cover the land profile's rule for the good
    /// gives (god tool, ADR-0010 §1). Its thickness, quality and density are the middle of that
    /// rule's ranges, or a metre, 0.6 and 1,800 kg/m³ for a good the profile lays down none of.
    /// Refused off the map, on water, for an unknown good or a radius outside 1 to 200 m.
    pub fn place_deposit(
        &mut self,
        at: (f32, f32),
        good: &str,
        radius_m: f32,
        exposed: bool,
    ) -> Result<civ_core::PermanentId, String> {
        let g = self
            .rules
            .catalog
            .good_index(good)
            .ok_or_else(|| format!("there is no good `{good}`"))?;
        if !(1.0..=200.0).contains(&radius_m) {
            return Err(format!(
                "a deposit's radius must be 1 to 200 m (got {radius_m})"
            ));
        }
        let cell_m = self.map.cell_size_m;
        let (cx, cy) = (at.0 / cell_m, at.1 / cell_m);
        if !(cx >= 0.0 && cy >= 0.0 && cx < self.map.width as f32 && cy < self.map.height as f32) {
            return Err("that is off the map".to_owned());
        }
        let cell = cy as usize * self.map.width as usize + cx as usize;
        if self.map.water[cell] != civ_world::WATER_LAND {
            return Err("a deposit must lie under dry land".to_owned());
        }
        let rule = self.rules.land.deposits.iter().find(|r| r.good == g);
        let mid = |(lo, hi): (f64, f64)| (lo + hi) / 2.0;
        let thickness = rule.map_or(1.0, |r| mid(r.thickness_m)).max(0.05);
        let quality = rule.map_or(0.6, |r| mid(r.quality)).clamp(0.0, 1.0);
        let density = rule.map_or(1_800.0, |r| r.density_kg_m3).max(0.0);
        let top = if exposed {
            0.0
        } else {
            rule.map_or(1.0, |r| r.top_m.1).max(0.1)
        };
        let r = f64::from(radius_m);
        let body = civ_land::deposits::Body {
            good: g as u16,
            at_cm: (
                (f64::from(at.0) * 100.0) as i64,
                (f64::from(at.1) * 100.0) as i64,
            ),
            radius_cm: (r * 100.0).round() as i32,
            top_cm: (top * 100.0).round() as i32,
            thickness_cm: (thickness * 100.0).round() as i32,
            quality: quality as f32,
            exposed,
            initial_kg: std::f64::consts::PI * r * r * thickness * density,
        };
        let id = self.ids.allocate();
        self.land.deposits.push(civ_land::deposits::Deposit {
            id,
            body,
            taken_kg: 0.0,
            removed_kg: 0.0,
        });
        let nearest = self
            .land
            .settlements
            .iter()
            .min_by(|a, b| {
                let d = |s: &civ_land::Settlement| (s.hearth_m.0 - at.0).hypot(s.hearth_m.1 - at.1);
                d(a).total_cmp(&d(b))
            })
            .map(|s| s.id);
        let what = self.rules.catalog.goods[g].name.to_lowercase();
        let words = if exposed {
            format!("{what} showing at the surface")
        } else {
            format!("{what} under the ground")
        };
        let now = self.now();
        self.people.chronicle_push(
            now,
            civ_agents::history::ChronicleKind::DepositPlaced,
            Vec::new(),
            nearest,
            Some(at),
            0.0,
            words,
        );
        self.dirty = true;
        Ok(id)
    }

    /// The observer takes what is left in deposit `id` out of the ground (god tool, ADR-0010 §1,
    /// amended 2026-12-03). The body stays, with nothing left in it, so pits, heaps, what people
    /// know of it and the chronicle keep their references; a pit on it yields nothing more, as at
    /// a body people worked out. One recorded influence, told in the chronicle with the kilograms.
    /// Returns the influence's number. Refused for an id that is not a body and for a body
    /// already empty.
    pub fn remove_deposit(&mut self, id: civ_core::PermanentId) -> Result<u32, String> {
        let i = self
            .land
            .deposits
            .iter()
            .position(|d| d.id == id)
            .ok_or_else(|| format!("there is no deposit {id}"))?;
        let d = self.land.deposits[i];
        let left = d.left_kg();
        if left <= 0.0 {
            return Err("that deposit has nothing left in it to remove".to_owned());
        }
        self.land.deposits[i].removed_kg += left;
        let at = (
            (d.body.at_cm.0 as f64 / 100.0) as f32,
            (d.body.at_cm.1 as f64 / 100.0) as f32,
        );
        let nearest = self.land.settlements.iter().min_by(|a, b| {
            let d = |s: &civ_land::Settlement| (s.hearth_m.0 - at.0).hypot(s.hearth_m.1 - at.1);
            d(a).total_cmp(&d(b))
        });
        let what = self
            .rules
            .catalog
            .goods
            .get(usize::from(d.body.good))
            .map_or_else(|| "a deposit".to_owned(), |g| g.name.to_lowercase());
        let near = nearest.map_or_else(|| "there".to_owned(), |s| format!("near {}", s.name));
        let words = format!("{left:.0} kg of {what} left {near}");
        let settlement = nearest.map(|s| s.id);
        let now = self.now();
        let kg = left.round().min(f64::from(u32::MAX)) as u32;
        let record = self.people.influences.add(
            now,
            civ_agents::influence::InfluenceKind::DepositRemoved,
            id,
            kg,
        );
        self.people.chronicle_push(
            now,
            civ_agents::history::ChronicleKind::DepositRemoved,
            Vec::new(),
            settlement,
            Some(at),
            f64::from(record),
            words,
        );
        self.dirty = true;
        Ok(record)
    }

    /// The observer sends `families` families to the world's first settlement, for runs of
    /// villages larger than a founding band: in groups as large as the god tool sends
    /// ([`civ_agents::MAX_SPAWN_FAMILIES`]), each group about its own point 150 m from the hearth.
    /// Returns the people who came.
    pub fn send_families_to_hearth(&mut self, families: u32) -> usize {
        let Some(hearth) = self.land.settlements.first().map(|s| s.hearth_m) else {
            return 0;
        };
        let (mut left, mut group, mut people) = (families, 0u32, 0);
        while left > 0 {
            let n = left.min(civ_agents::MAX_SPAWN_FAMILIES);
            let angle = 2.4 * f64::from(group);
            let at = (
                hearth.0 + (150.0 * angle.cos()) as f32,
                hearth.1 + (150.0 * angle.sin()) as f32,
            );
            if let Ok(sent) = self.spawn_families(at, n) {
                people += sent.iter().map(|s| s.people.len()).sum::<usize>();
            }
            left -= n;
            group += 1;
        }
        people
    }

    /// The observer sends `count` families together (at most [`civ_agents::MAX_SPAWN_FAMILIES`]):
    /// the first where it placed them and the others around it (see
    /// [`civ_agents::spawn_families`]).
    pub fn spawn_families(&mut self, at: (f32, f32), count: u32) -> Result<Vec<Spawned>, String> {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let spawned = {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            civ_agents::spawn_families(&mut self.people, &mut ctx, at, count)
        };
        for (when, event) in pending {
            let _ = self
                .scheduler
                .schedule(when, PHASE_AGENT, SimEvent::Agent(event));
        }
        if spawned.is_ok() {
            self.people.forget_views();
            self.dirty = true;
        }
        spawned
    }

    /// The observer introduces a technique (god tool, ADR-0008 §6): living person `person` comes
    /// to know technique `technique` (by content id), or with `aware_only` only hears of it. The
    /// chronicle records it.
    pub fn introduce_technique(
        &mut self,
        person: civ_core::PermanentId,
        technique: &str,
        aware_only: bool,
    ) -> Result<(), String> {
        let t = self
            .rules
            .catalog
            .technique_index(technique)
            .ok_or_else(|| format!("there is no technique `{technique}`"))?;
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let done = {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            self.people
                .introduce_technique(&mut ctx, person, t, aware_only)
        };
        for (when, event) in pending {
            let _ = self
                .scheduler
                .schedule(when, PHASE_AGENT, SimEvent::Agent(event));
        }
        if done.is_ok() {
            self.people.forget_views();
            self.dirty = true;
        }
        done
    }

    /// The observer whispers claim `claim` to `person` (god tool, M4c slice AJ, ADR-0016 §5): a
    /// true claim their settlement's word holds, placed in their hearing as if heard. The
    /// chronicle records it as one recorded influence.
    pub fn whisper(
        &mut self,
        person: civ_core::PermanentId,
        claim: u32,
    ) -> Result<civ_agents::population::Reached, String> {
        let words = self
            .people
            .word
            .claim(claim)
            .map(|c| frames::word::claim_words(self, c))
            .ok_or_else(|| format!("there is no news {claim} to whisper"))?;
        self.influence(|people, ctx| people.whisper(ctx, person, claim, &words))
    }

    /// The observer tells `person` of ideology `ideology` (by content id; god tool, M4c slice AJ,
    /// ADR-0016 §5): they weigh it as one heard of from no one. The chronicle records it as one
    /// recorded influence.
    pub fn tell_of_ideology(
        &mut self,
        person: civ_core::PermanentId,
        ideology: &str,
    ) -> Result<civ_agents::population::Reached, String> {
        let k = self
            .rules
            .catalog
            .ideologies
            .iter()
            .position(|d| d.id == ideology)
            .and_then(|k| u16::try_from(k).ok())
            .ok_or_else(|| format!("there is no ideology `{ideology}`"))?;
        self.influence(|people, ctx| people.tell_of_ideology(ctx, person, k))
    }

    /// The observer sends an agitator (god tool, M4c slice AJ, ADR-0016 §5): one adult newcomer
    /// holding ideology `ideology` (by content id) arrives at `at`, metres, as a family is sent.
    /// Returns what arrived and the intervention's number.
    pub fn send_agitator(
        &mut self,
        at: (f32, f32),
        ideology: &str,
    ) -> Result<(Spawned, u32), String> {
        let k = self
            .rules
            .catalog
            .ideologies
            .iter()
            .position(|d| d.id == ideology)
            .and_then(|k| u16::try_from(k).ok())
            .ok_or_else(|| format!("there is no ideology `{ideology}`"))?;
        self.influence(|people, ctx| civ_agents::send_agitator(people, ctx, at, k))
    }

    /// The observer sends a migration wave (god tool, M5a slice AN, ADR-0016 §5): `households`
    /// households of one band come to `at`, metres, from the map's edge nearest it over `days`
    /// days, each carrying `months` months of food (see [`civ_agents::send_wave`]). Returns the
    /// intervention's number and the households that came at once.
    pub fn send_wave(
        &mut self,
        at: (f32, f32),
        households: u32,
        days: u32,
        months: u32,
    ) -> Result<(u32, Vec<Spawned>), String> {
        self.influence(|people, ctx| {
            civ_agents::send_wave(people, ctx, at, households, days, months)
        })
    }

    /// The observer blesses `person`, or with `curse` curses them, for `days` days moving their
    /// own draws for illness or accident and for finding things out by `share` of their way (god
    /// tool, M4c slice AJ, ADR-0016 §5).
    pub fn bless(
        &mut self,
        person: civ_core::PermanentId,
        curse: bool,
        days: u32,
        share: f32,
    ) -> Result<civ_agents::population::Reached, String> {
        self.influence(|people, ctx| people.bless(ctx, person, curse, days, share))
    }

    /// The observer brings disease `disease` (its content id) to `person`, as if they took it
    /// elsewhere (god tool, M6a slice AZ, ADR-0021 §8). Whether it goes further is the disease's
    /// and people's.
    pub fn plague(
        &mut self,
        person: civ_core::PermanentId,
        disease: &str,
    ) -> Result<civ_agents::population::Reached, String> {
        let index = self
            .rules
            .catalog
            .disease_index(disease)
            .ok_or_else(|| format!("the content has no disease `{disease}`"))?;
        self.influence(|people, ctx| people.plague(ctx, person, index))
    }

    /// The observer holds back the rain for `months` months, the weather's slow anomaly held
    /// `depth` standard deviations dry (god tool, M6a slice BA, step five; ADR-0021 §8). What
    /// follows, in the soil, the rivers, the water table, wells, springs and harvests, is the
    /// world's.
    pub fn drought(
        &mut self,
        months: u32,
        depth: f64,
    ) -> Result<civ_agents::population::Reached, String> {
        self.influence(|people, ctx| people.drought(ctx, months, depth))
    }

    /// The observer forces the background climate (god tool, M9c slice DM; ADR-0032 §9): every
    /// temperature normal `offset_c` °C warmer or cooler and wet days' amounts times
    /// `wet_factor`, reached over `ramp_years` years from tomorrow and held after. What follows,
    /// in snow, water, dryness, soils and harvests, is the world's.
    pub fn force_climate(
        &mut self,
        offset_c: f64,
        wet_factor: f64,
        ramp_years: u32,
    ) -> Result<civ_agents::population::Reached, String> {
        self.influence(|people, ctx| people.force_climate(ctx, offset_c, wet_factor, ramp_years))
    }

    /// The observer sets how fast things are found out here from now on (slice B06): the chance
    /// that hours of work or trying find something is scaled by it, and nothing else. Logged and
    /// told in the chronicle.
    pub fn set_finding_pace(
        &mut self,
        pace: civ_agents::knowledge::Pace,
    ) -> Result<civ_agents::population::Reached, String> {
        self.influence(|people, ctx| people.set_finding_pace(ctx, pace))
    }

    /// Makes a world just created one where things are found out at `pace` from the start: part of
    /// what it was made as, like its preset, so nothing of it is told in the chronicle.
    pub fn begin_at_pace(&mut self, pace: civ_agents::knowledge::Pace) {
        self.people.finding_pace = pace;
        self.dirty = true;
    }

    /// How fast things are found out here ([`Self::set_finding_pace`]).
    pub fn finding_pace(&self) -> civ_agents::knowledge::Pace {
        self.people.finding_pace
    }

    /// The observer sets building `building`'s covering alight (god tool, M6b slice BC; ADR-0022
    /// §14). It burns as any fire does: whether it spreads, and what it takes, is the fire's and
    /// the weather's.
    pub fn set_fire(
        &mut self,
        building: civ_core::PermanentId,
    ) -> Result<civ_agents::population::Reached, String> {
        self.influence(|people, ctx| people.set_fire(ctx, building))
    }

    /// The observer raises river reach `reach` to `discharge_m3s` for `days` days (god tool, M6b
    /// slice BF; ADR-0022 §13). What follows, in the floodplain, fords, fields and stores, is the
    /// world's.
    pub fn raise_river(
        &mut self,
        reach: usize,
        discharge_m3s: f32,
        days: u32,
    ) -> Result<civ_agents::population::Reached, String> {
        if reach >= self.map.reaches.len() {
            return Err(format!("no river reach {reach} exists"));
        }
        if !discharge_m3s.is_finite() || discharge_m3s <= 0.0 {
            return Err("discharge must be finite and positive".to_owned());
        }
        if !(1..=365).contains(&days) {
            return Err("a river rise lasts 1 to 365 days".to_owned());
        }
        let reached =
            self.influence(|people, ctx| people.raise_river(ctx, reach, discharge_m3s, days))?;
        refresh_nav(&mut self.nav, &self.map, &self.rules, &self.land);
        Ok(reached)
    }

    /// The observer sends a gale with `wind_speed_ms` and `direction_deg` across the world (god
    /// tool, M6b slice BF; ADR-0022 §13). Roofs meet dynamic uplift pressure and may tear.
    pub fn send_storm(
        &mut self,
        wind_speed_ms: f32,
        direction_deg: f32,
    ) -> Result<civ_agents::population::Reached, String> {
        if !wind_speed_ms.is_finite() || wind_speed_ms <= 0.0 {
            return Err("wind speed must be finite and positive".to_owned());
        }
        if !direction_deg.is_finite() || !(0.0..360.0).contains(&direction_deg) {
            return Err("wind direction must be finite and in 0 to 360 degrees".to_owned());
        }
        self.influence(|people, ctx| people.send_storm(ctx, wind_speed_ms, direction_deg))
    }

    /// The observer shakes the ground under `settlement`, or the whole map, with a lateral share
    /// `strength` of every building's weight (god tool, M8d slice DA; ADR-0031 §4). Every standing
    /// building is checked once in its lateral modes.
    pub fn shake(
        &mut self,
        strength: f64,
        settlement: Option<civ_core::PermanentId>,
    ) -> Result<civ_agents::population::Reached, String> {
        if !strength.is_finite() {
            return Err("a shaking's strength must be finite".to_owned());
        }
        self.influence(|people, ctx| people.shake(ctx, strength, settlement))
    }

    /// Runs god tool `tool` on the people with a context for now, then schedules what it planned.
    fn influence<T>(
        &mut self,
        tool: impl FnOnce(&mut Population, &mut Ctx) -> Result<T, String>,
    ) -> Result<T, String> {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let done = {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            tool(&mut self.people, &mut ctx)
        };
        for (when, event) in pending {
            let _ = self
                .scheduler
                .schedule(when, PHASE_AGENT, SimEvent::Agent(event));
        }
        if done.is_ok() {
            self.people.forget_views();
            self.dirty = true;
        }
        done
    }

    /// Puts a world together from its parts, paused at 1x and never saved.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn assemble(
        mut meta: WorldMeta,
        map: WorldMap,
        mut scheduler: Scheduler<SimEvent>,
        ids: IdAllocator,
        content: ContentStamp,
        rules: Arc<Rules>,
        mut land: Land,
        mut people: Population,
    ) -> Sim {
        // Subscriptions are code, not state (civ-core scheduler docs).
        for cadence in CADENCES {
            scheduler.subscribe(cadence);
        }
        // A world saved in the middle of a day spread over the clock goes on with it, its people as
        // they stand: parked where the day has them so (slice L06.4).
        let day_under_way = people.day_under_way();
        if day_under_way {
            scheduler.subscribe(Cadence::Minute);
        }
        // The routing view and the trails are drawn from the worn ground, unless the save kept
        // the view people planned on (schema 23): then routes are planned as they were.
        if !land.wear.has_view() {
            land.wear
                .survey(scheduler.now().day_index(), &rules.land.paths);
        }
        let stats = map.stats();
        let nav = Arc::new(nav_with_decks(&map, &rules, &land));
        people.rebuild_indexes();
        // The world's regime by the id it keeps; a world from before regimes, or whose regime the
        // content no longer has, lives under the content's default (ADR-0007 §5).
        let regime = rules
            .catalog
            .regime(&meta.regime_id)
            .or_else(|| rules.catalog.default_regime())
            .cloned()
            .unwrap_or_else(RegimeDef::legacy);
        meta.regime_id.clone_from(&regime.id);
        Sim {
            meta,
            map: Arc::new(map),
            stats,
            scheduler,
            ids,
            paused: true,
            speed: SPEED_1X,
            mode: Mode::Detailed,
            mode_next: None,
            resolution_next: None,
            reconcile_due: !day_under_way,
            focus_policy: None,
            followed: None,
            approximations: Approximations::ACCELERATED,
            carry_seconds: 0.0,
            stuck: false,
            content,
            content_changed: false,
            banks_mended: 0,
            rules,
            regime,
            nav,
            land,
            people,
            founding_problem: None,
            founding_names: FoundingNames::default(),
            last_snapshot: None,
            generation: 0,
            dirty: true,
        }
    }

    /// Identity and provenance.
    pub fn meta(&self) -> &WorldMeta {
        &self.meta
    }

    /// The property regime the world lives under (ADR-0007).
    pub fn regime(&self) -> &RegimeDef {
        &self.regime
    }

    /// Terrain and water. Immutable; clone the `Arc` to read it from another thread.
    pub fn map(&self) -> &Arc<WorldMap> {
        &self.map
    }

    /// Summary figures of the map, computed once.
    pub fn stats(&self) -> &MapStats {
        &self.stats
    }

    /// The current simulation time.
    pub fn now(&self) -> SimTime {
        self.scheduler.now()
    }

    /// The current calendar date.
    pub fn date(&self) -> Date {
        self.now().date()
    }

    /// Whether the clock is stopped.
    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Simulated seconds per real second while running ([`SPEED_MAX`] for Max).
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// How the kernel advances now. A change of speed that changes the mode takes effect at the
    /// next midnight (ADR-0011 §2).
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The approximations Accelerated mode makes (ADR-0011 §4).
    pub fn approximations(&self) -> Approximations {
        self.approximations
    }

    /// Switches Accelerated mode's approximations on or off, each on its own: for the tests that
    /// show what each changes (ADR-0011 §5). A setting, never saved: a loaded world makes them all.
    pub fn set_approximations(&mut self, approximations: Approximations) {
        self.approximations = approximations;
        self.people.forget_views();
    }

    /// The demo's twin harness (ADR-0019 §8): stops purchases between settlements, or lets them
    /// be again. A setting, never saved and never content's: a loaded world buys as it may.
    pub fn stop_trade_between(&mut self, stop: bool) {
        // Read at each choice, outside any cached view: nothing else changes until the first
        // purchase it stops.
        self.people.stop_trade_between = stop;
    }

    /// Whether purchases between settlements are stopped (the twin harness).
    pub fn trade_between_stopped(&self) -> bool {
        self.people.stop_trade_between
    }

    /// Whether the notables' tier is on (ADR-0014 §4): only the notables and those an issue
    /// reaches weigh institutional moves at the weekly review.
    pub fn notable_tier(&self) -> bool {
        !self.people.every_adult_deliberates
    }

    /// Switches the notables' tier on or off; off, every adult weighs institutional moves at the
    /// weekly review: for the gate that checks the tier (ADR-0014 §4). A setting, never saved: a
    /// loaded world has the tier on.
    pub fn set_notable_tier(&mut self, on: bool) {
        self.people.every_adult_deliberates = !on;
    }

    /// Periodic participation under the notables' tier (the owner's decisions of 2026-12-10, item
    /// 7): each member of a polity's body also weighs moves at one weekly review in every `every`,
    /// at their own keyed phase; 0 gives no periodic turn. On by default at
    /// [`civ_agents::DEFAULT_PARTICIPATION_EVERY`] (four; the owner's decision of 2026-12-17). A
    /// setting, never saved: a loaded world has the default until set. With the tier off every
    /// adult weighs at every review and it changes nothing.
    pub fn set_participation_every(&mut self, every: u32) {
        self.people.participation_every = every;
    }

    /// Reviews in which each member has one periodic turn; 0 when there is no periodic turn.
    pub fn participation_every(&self) -> u32 {
        self.people.participation_every
    }

    /// Sets how notables choose their moves (ADR-0039 §3): rules alone, answers read back from
    /// saved ones, or a provider the host owns. A session setting, never saved: a loaded world
    /// is rule-only until set.
    pub fn set_deliberation(&mut self, mode: civ_agents::deliberation::DeliberationMode) {
        self.people.deliberation.mode = mode;
    }

    /// How notables choose their moves now (ADR-0039 §3).
    pub fn deliberation(&self) -> &civ_agents::deliberation::DeliberationMode {
        &self.people.deliberation.mode
    }

    /// The model's answers saved so far (ADR-0039 §4), for replay with
    /// [`civ_agents::deliberation::DeliberationMode::Recorded`].
    pub fn saved_answers(&self) -> &civ_agents::deliberation::Answers {
        &self.people.deliberation.answers
    }

    /// Redraws the scheduler's tie-break stream from `seed` (with the world's seed), so that the
    /// events of an instant from now on fall in another order: a test's hook for several lives of
    /// one world from one save (ADR-0011 §5, Gate B). A world never does it.
    #[doc(hidden)]
    pub fn redraw_tiebreak_for_tests(&mut self, seed: u64) {
        self.scheduler.redraw_tiebreak(civ_core::rng::key(&[
            self.meta.seed,
            seed,
            0x6761_7465_6221,
        ]));
    }

    /// The settlements household-resolved now (ADR-0032 §1).
    pub fn household_resolved(&self) -> &BTreeSet<civ_core::PermanentId> {
        self.people.household_resolved()
    }

    /// Makes `settlements` the household-resolved ones (ADR-0032 §1, §3), the rest Detailed: at
    /// the next midnight, after the day's work there, their people parked and their day lived
    /// then; or, if the clock stands at a midnight, before the next event, the day there already
    /// lived. A setting, never saved: a world loaded is wholly Detailed until it is set again, but
    /// for the rest of a day spread over the clock ([`Self::set_household_days_spread`]), which
    /// its places stay parked for.
    pub fn set_household_resolved(
        &mut self,
        settlements: impl IntoIterator<Item = civ_core::PermanentId>,
    ) {
        let set: BTreeSet<_> = settlements.into_iter().collect();
        if self.rests_at_midnight() {
            self.people.set_household_resolved(set);
            self.resolution_next = None;
            self.reconcile_due = true;
        } else {
            self.resolution_next = Some(set);
        }
    }

    /// Has the days lived by household spread over the clock from the next midnight on, each
    /// household living its own at a minute between 00:01 and 22:00, or lived all at their midnight,
    /// as they are unless this is set (ADR-0032, amended 2026-12-30; slice L06.4). A setting, never
    /// saved; the day under way is, and is finished as it was begun.
    pub fn set_household_days_spread(&mut self, on: bool) {
        self.people.set_days_spread(on);
        if on {
            self.scheduler.subscribe(Cadence::Minute);
        }
    }

    /// Whether the days lived by household are spread over the clock from the next midnight on.
    pub fn household_days_spread(&self) -> bool {
        self.people.days_spread()
    }

    /// Has the settlements household-resolved chosen at each midnight from the observer's focus
    /// (ADR-0032 §6), or, turned off, every settlement Detailed from the next midnight. Off is
    /// how every world begins (ADR-0032 §5). A setting, never saved.
    pub fn set_resolution_by_focus(&mut self, on: bool) {
        match (on, self.focus_policy.is_some()) {
            (true, false) => self.focus_policy = Some(FocusPolicy::default()),
            (false, true) => {
                self.focus_policy = None;
                self.set_household_resolved(std::iter::empty());
            }
            _ => {}
        }
    }

    /// The focus policy, when resolutions are chosen by the observer's focus.
    pub fn focus_policy(&self) -> Option<&FocusPolicy> {
        self.focus_policy.as_ref()
    }

    /// The settlement the observer follows or centres; under the focus policy, Detailed from the
    /// next midnight.
    pub fn set_focus(&mut self, settlement: Option<civ_core::PermanentId>) {
        if let Some(p) = self.focus_policy.as_mut() {
            p.focus = settlement;
        }
    }

    /// The person the observer follows, who keeps their decision receipts however their place is
    /// lived; under the focus policy, their settlement is Detailed from the next midnight,
    /// wherever they live then.
    pub fn set_follow(&mut self, person: Option<civ_core::PermanentId>) {
        self.followed = person;
        if let Some(p) = self.focus_policy.as_mut() {
            p.follow = person;
        }
    }

    /// Pins a settlement Detailed under the focus policy, or lets it go.
    pub fn pin_detailed(&mut self, settlement: civ_core::PermanentId, pinned: bool) {
        if let Some(p) = self.focus_policy.as_mut() {
            if pinned {
                p.pins.insert(settlement);
            } else {
                p.pins.remove(&settlement);
            }
        }
    }

    /// Brings people's execution in line with the resolutions in force, now.
    fn reconcile_now(&mut self) {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            self.people.reconcile_resolutions(&mut ctx);
            self.people.keep_holds(&mut ctx);
        }
        for (at, event) in pending {
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
    }

    /// The approximations made now, in the mode in force.
    fn approximations_now(&self) -> Approximations {
        in_mode(self.approximations, self.mode)
    }

    /// The permanent-id counter.
    pub fn ids(&self) -> &IdAllocator {
        &self.ids
    }

    /// The content the state is produced with.
    pub fn content(&self) -> &ContentStamp {
        &self.content
    }

    /// The world was saved with different content than it runs with now.
    pub fn content_changed(&self) -> bool {
        self.content_changed
    }

    /// How many of its flood banks had a record set right as the world was loaded: a save written
    /// before 2026-12-31 could hold roundings its own check refused. None for a sound save.
    pub fn banks_mended(&self) -> usize {
        self.banks_mended
    }

    /// What of its land and people no sound world has, in words, as a load of its save would
    /// find it: nothing, unless the kernel is at fault.
    pub fn problems(&self) -> Vec<String> {
        persist::problems(self)
    }

    /// What the people and land run by.
    pub fn rules(&self) -> &Arc<Rules> {
        &self.rules
    }

    /// Where people can walk.
    pub fn nav(&self) -> &Arc<NavGrid> {
        &self.nav
    }

    /// Bytes the world holds in memory, by structure, for a bench's account of it
    /// ([`civ_core::heap`]): the map and the ground first, then the people. The tables route
    /// searches work in are the calling thread's, so call it on the thread that lives the world.
    /// What it leaves out ([`Sim::heap_not_counted`]) shows as the difference from what the
    /// process holds.
    pub fn heap_bytes(&self) -> Vec<(&'static str, usize)> {
        let mut out = self.map.heap_bytes().to_vec();
        out.push(("walking grid", self.nav.heap_bytes()));
        out.push((
            "route search tables of this thread",
            civ_world::nav::search_tables_heap_bytes(),
        ));
        out.extend(self.land.heap_bytes());
        out.extend(self.people.heap_bytes());
        out
    }

    /// What [`Sim::heap_bytes`] leaves out, in words: the people's part, then the ground's and
    /// the world's own.
    pub fn heap_not_counted() -> Vec<&'static str> {
        let people = Population::NOT_COUNTED.iter().map(|(words, _)| *words);
        people
            .chain([
                "what fields, plots and buildings point to: a building's design and its parts",
                "the ground's other books: settlements, deposits, banks, ditches, crossings, ways, \
                 wells, tips, gas, wires, vehicles and boats, and the weather",
                "the lakes and inflows of the map",
                "the events the clock is to live",
                "the content and the rules read from it",
                "other threads' route search tables",
                "what a host keeps to publish and save, and room freed but not given back",
                "the program itself",
            ])
            .collect()
    }

    /// Habitat patches, wild stocks and settlements.
    pub fn land(&self) -> &Land {
        &self.land
    }

    /// People, households and their history.
    pub fn people(&self) -> &Population {
        &self.people
    }

    /// People, to set up a situation in a test. The observer never edits people: it sends
    /// commands.
    #[doc(hidden)]
    pub fn people_mut_for_tests(&mut self) -> &mut Population {
        self.people.forget_derived();
        &mut self.people
    }

    /// Land, to set up a situation in a test.
    #[doc(hidden)]
    pub fn land_mut_for_tests(&mut self) -> &mut Land {
        self.people.forget_derived();
        &mut self.land
    }

    /// The map, to set up ground for a test (a ridge raised, ground levelled). Nothing derived from
    /// it is rebuilt: the walking grid, drainage and water keep what they were made from, so a test
    /// that goes on living, or saves, puts the map back as it was first.
    #[doc(hidden)]
    pub fn map_mut_for_tests(&mut self) -> &mut WorldMap {
        self.people.forget_derived();
        Arc::make_mut(&mut self.map)
    }

    /// A fresh permanent id, for something a test sets up by hand (a firm, say).
    #[doc(hidden)]
    pub fn allocate_id_for_tests(&mut self) -> civ_core::PermanentId {
        self.dirty = true;
        self.ids.allocate()
    }

    /// Puts up a building to `spec` for `household`, through stage `stage` (the number of stages
    /// for a finished one), on a plot of its own with its program's use, for a test that needs a
    /// building no household designs yet. Its ground is not checked; the groups its finished
    /// stages put in place are sound, as if built at middling skill; its household's goods keep
    /// under it from now. `None` if the content has no such program.
    #[doc(hidden)]
    pub fn place_building_for_tests(
        &mut self,
        household: civ_core::PermanentId,
        spec: civ_grammar::BuildingSpec,
        stage: u8,
    ) -> Option<civ_core::PermanentId> {
        let catalog = &self.rules.catalog;
        let def = catalog
            .building_index(&spec.program)
            .and_then(|i| catalog.buildings.get(i))?;
        let rect = civ_agents::build::plot_rect(&spec, def);
        let use_ = def.use_;
        let now = self.now();
        let (plot, id) = (self.ids.allocate(), self.ids.allocate());
        self.land.plots.push(civ_land::Plot {
            id: plot,
            household,
            rect,
            use_,
            since: now,
            receipt: None,
            allotted: None,
        });
        // Its plot is levelled as one begun would be; past its first stage, it is done.
        let levelling = civ_agents::build::level_plot(
            &mut self.land,
            &self.map,
            &mut self.ids,
            &self.rules.people.build.levelling,
            (plot, rect),
            household,
            now,
        );
        if levelling > 0.0 && stage > 0 {
            let land = &mut self.land;
            for work in land.earthworks.iter_mut().filter(|w| w.plot == Some(plot)) {
                civ_land::earth::advance(work, &self.map, &mut land.ground, 1.0);
            }
        }
        let mut b = civ_land::Building {
            stage,
            settlement: self.people.household(household).and_then(|h| h.settlement),
            ..civ_land::Building::new(id, household, plot, spec, now)
        };
        if let Ok(e) = civ_grammar::expand(&b.spec, &def.rules) {
            let spread = self.rules.people.build.quality_spread;
            civ_agents::condition::reconcile(&mut b, &e, self.meta.seed, spread, now);
        }
        self.land.buildings.push(b);
        self.people.buildings_changed(
            now,
            &self.land,
            &self.rules.catalog,
            &self.rules.people,
            household,
        );
        self.dirty = true;
        Some(id)
    }

    /// Someone dies now (for a test that needs a death on a given day; see
    /// [`Population::die_for_tests`]).
    #[doc(hidden)]
    pub fn die_for_tests(&mut self, person: civ_core::PermanentId) {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            self.people.die_for_tests(&mut ctx, person);
            self.people.keep_holds(&mut ctx);
        }
        for (at, event) in pending {
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
        self.dirty = true;
    }

    /// What each household working a field would hire of field work now
    /// ([`Population::field_hires`]), by household, oldest id first: for the observer's fields
    /// (wire 1.115). Read only: the context is only lent by shared reference, so nothing changes,
    /// nothing is scheduled and the world is not marked dirty. It takes `&mut self` only because
    /// a context holds the land and the id counter mutably.
    pub fn field_hire_offers(&mut self) -> Vec<(civ_core::PermanentId, civ_agents::FieldHire)> {
        let mut households: Vec<civ_core::PermanentId> =
            self.land.fields.iter().map(|f| f.household).collect();
        households.sort_unstable();
        households.dedup();
        if households.is_empty() {
            return Vec::new();
        }
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let ctx = Ctx {
            now,
            seed: self.meta.seed,
            map: &self.map,
            nav: &self.nav,
            land: &mut self.land,
            land_params: &self.rules.land,
            params: &self.rules.people,
            catalog: &self.rules.catalog,
            regime: &self.regime,
            ids: &mut self.ids,
            schedule: &mut pending,
            approx,
        };
        self.people.field_hires(&ctx, &households)
    }

    /// Runs `f` on the people with a context for now, as a day's events would (for a test that
    /// calls a population's test hook; what it schedules is scheduled).
    #[doc(hidden)]
    pub fn with_ctx_for_tests<R>(&mut self, f: impl FnOnce(&mut Population, &mut Ctx) -> R) -> R {
        self.with_ctx(f)
    }

    /// Runs `f` on the people with a context for now, as a day's events would; what it schedules
    /// is scheduled.
    fn with_ctx<R>(&mut self, f: impl FnOnce(&mut Population, &mut Ctx) -> R) -> R {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let out = {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            let out = f(&mut self.people, &mut ctx);
            // Holds whose plans the closure ended, as after an event (the ferry brief §7.5).
            self.people.keep_holds(&mut ctx);
            out
        };
        for (at, event) in pending {
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
        // A crossing the closure opened or felled is walked as it now stands.
        refresh_nav(&mut self.nav, &self.map, &self.rules, &self.land);
        self.dirty = true;
        out
    }

    /// Lays the walking grid again after a test changed the crossings by hand.
    #[doc(hidden)]
    pub fn lay_decks_for_tests(&mut self) {
        refresh_nav(&mut self.nav, &self.map, &self.rules, &self.land);
    }

    /// Someone is exiled now (for a test that needs an exile on a given day; see
    /// [`Population::exile_for_tests`]).
    #[doc(hidden)]
    pub fn exile_for_tests(&mut self, person: civ_core::PermanentId) {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            self.people.exile_for_tests(&mut ctx, person);
        }
        for (at, event) in pending {
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
        self.dirty = true;
    }

    /// `mother` gives birth now (for a test that needs a birth into her household at a given
    /// instant; see [`Population::give_birth_for_tests`]). The child, if one was born.
    #[doc(hidden)]
    pub fn give_birth_for_tests(
        &mut self,
        mother: civ_core::PermanentId,
    ) -> Option<civ_core::PermanentId> {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        let child = {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            self.people.give_birth_for_tests(&mut ctx, mother)
        };
        for (at, event) in pending {
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
        self.dirty = true;
        child
    }

    /// `woman` and `man` marry now and settle as a couple does (for a test that needs a marriage,
    /// and someone moving between households, at a given instant; see
    /// [`Population::marry_for_tests`]).
    #[doc(hidden)]
    pub fn marry_for_tests(&mut self, woman: civ_core::PermanentId, man: civ_core::PermanentId) {
        let now = self.now();
        let approx = self.approximations_now();
        let mut pending = Vec::new();
        {
            let mut ctx = Ctx {
                now,
                seed: self.meta.seed,
                map: &self.map,
                nav: &self.nav,
                land: &mut self.land,
                land_params: &self.rules.land,
                params: &self.rules.people,
                catalog: &self.rules.catalog,
                regime: &self.regime,
                ids: &mut self.ids,
                schedule: &mut pending,
                approx,
            };
            self.people.marry_for_tests(&mut ctx, woman, man);
        }
        for (at, event) in pending {
            let _ = self
                .scheduler
                .schedule(at, PHASE_AGENT, SimEvent::Agent(event));
        }
        self.dirty = true;
    }

    /// The world's rules, to set up a situation in a test (a tuning value pushed to an extreme,
    /// say); `None` once they are shared. A world's rules otherwise come only from its content.
    #[doc(hidden)]
    pub fn rules_mut_for_tests(&mut self) -> Option<&mut Rules> {
        Arc::get_mut(&mut self.rules)
    }

    /// The world's regime, to set up a situation in a test (a review sooner, say). A world's
    /// regime is otherwise fixed when it is created.
    #[doc(hidden)]
    pub fn regime_mut_for_tests(&mut self) -> &mut RegimeDef {
        &mut self.regime
    }

    /// Why the founding band of a new world could not settle, when it could not.
    pub fn founding_problem(&self) -> Option<&str> {
        self.founding_problem.as_deref()
    }

    /// What a world made from a labelled scenario says of itself wherever it is shown (slice B10);
    /// `None` for any other.
    pub fn scenario_mark(&self) -> Option<&'static str> {
        equip::mark(self.meta.equipped)
    }

    /// What the founders of a labelled scenario found in place on the first day and what they were
    /// not given, as the chronicle told it (slice B10); nothing for any other world.
    pub fn told_in_place(&self) -> Vec<&str> {
        self.people
            .chronicle
            .iter()
            .filter(|e| e.kind == civ_agents::history::ChronicleKind::Equipped)
            .map(|e| e.name.as_str())
            .collect()
    }

    /// The name of the start the world was created with (wire 1.123); empty for none.
    pub fn start_name(&self) -> &str {
        &self.founding_names.start
    }

    /// The culture founding group `settlement` was created under, as its content id and name
    /// (wire 1.123): provenance, since nothing after its founders drew reads it. None for a
    /// settlement founded otherwise.
    pub fn founding_culture(&self, settlement: civ_core::PermanentId) -> Option<(&str, &str)> {
        let (_, id) = self.meta.cultures.iter().find(|(s, _)| *s == settlement)?;
        let name = self
            .founding_names
            .cultures
            .iter()
            .find(|(known, _)| known == id)
            .map_or(id.as_str(), |(_, name)| name.as_str());
        Some((id.as_str(), name))
    }

    /// Names the start and cultures the world keeps from the loaded content.
    pub(crate) fn name_founding(&mut self, content: &ContentRegistry) {
        self.founding_names = FoundingNames::of(&self.meta, content);
    }

    /// Number of pending scheduled events.
    pub fn pending_events(&self) -> usize {
        self.scheduler.pending()
    }

    /// The snapshot this state was last written to or loaded from.
    pub fn last_snapshot(&self) -> Option<[u8; 16]> {
        self.last_snapshot
    }

    /// Generation number of that snapshot (0 = never saved).
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether the state changed since it was last saved or loaded.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Whether the clock stands between two pieces of one instant's work, where a stop check left
    /// it: between two cadences of a midnight (its day lived, its month or year not yet), which
    /// [`Sim::settle_or_stop`] ends at that midnight, or among the events of a minute, which only
    /// the next minute ends. Nothing is saved there and no change of mode or resolution is taken.
    /// Else the clock is at rest: after a minute's boundaries and before its events.
    pub fn part_way(&self) -> bool {
        self.scheduler.cadences_left_now() || self.scheduler.events_begun_now()
    }

    /// Whether the clock is at rest at a midnight: its day's work done, and its month's and year's
    /// where they begin, and nothing of the new day lived. Where a mode or a resolution changes.
    pub fn rests_at_midnight(&self) -> bool {
        self.now().minute_of_day() == 0 && !self.part_way()
    }

    /// Whether the last advance found events without end at the minute the clock stands at: the
    /// clock may never leave it.
    pub fn stuck(&self) -> bool {
        self.stuck
    }

    /// Whether a save made now loses nothing: at rest, or stuck among a minute's events, whose
    /// boundaries were all done before them and whose events not yet lived are saved.
    pub fn may_be_saved(&self) -> bool {
        !self.part_way() || (self.stuck && !self.scheduler.cadences_left_now())
    }

    /// Minutes to live before the clock is at rest: none at rest, and none between two cadences,
    /// which are settled where the clock stands; the rest of a minute whose events have begun.
    pub fn minutes_to_rest(&self) -> i64 {
        i64::from(!self.scheduler.cadences_left_now() && self.scheduler.events_begun_now())
    }

    /// Minutes to live before the clock is at rest at a midnight, the next one if it is at rest at
    /// one now: none between two cadences of a midnight, which is the one to come to rest at.
    pub fn minutes_to_midnight(&self) -> i64 {
        if self.scheduler.cadences_left_now() {
            return 0;
        }
        civ_core::time::MINUTES_PER_DAY - self.now().minute_of_day()
    }

    /// Whether the clock now lives by the day, stopping only at midnights: at an Accelerated
    /// speed, and through an Accelerated day begun, whatever speed was chosen since (ADR-0011 §2).
    pub fn lives_by_day(&self) -> bool {
        Mode::of_speed(self.speed) == Mode::Accelerated
            || (self.mode == Mode::Accelerated && !self.rests_at_midnight())
    }

    /// Whether there is time to live now without any more real time passing: a whole minute paid
    /// for, a minute or an Accelerated day begun, or any day at Max. A minute begun is finished
    /// while paused too; one the clock is stuck in is not tried again until it is started.
    pub fn unlived(&self) -> bool {
        if self.paused {
            self.part_way() && !self.stuck
        } else if self.lives_by_day() {
            self.speed == SPEED_MAX || !self.rests_at_midnight()
        } else {
            self.part_way() || self.carry_seconds >= 60.0
        }
    }

    /// Lowers the limit of events at one instant, past which the clock is stuck, so that a test
    /// may see it so. A world never does it.
    #[doc(hidden)]
    pub fn set_event_limit_for_tests(&mut self, limit: usize) {
        self.scheduler.set_max_events_per_instant(limit);
    }

    /// Stops or starts the clock.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.carry_seconds = 0.0;
        }
    }

    /// Whether the clock takes `speed`: from 1 to [`MAX_PACED_SPEED`], or [`SPEED_MAX`].
    pub fn takes_speed(speed: f32) -> bool {
        let paced = speed.is_finite() && (1.0..=MAX_PACED_SPEED).contains(&speed);
        paced || speed == SPEED_MAX
    }

    /// Changes the speed, in simulated seconds per real second: from 1 to [`MAX_PACED_SPEED`], or
    /// [`SPEED_MAX`]. Beyond [`MAX_DETAILED_SPEED`] the kernel advances in Accelerated mode. A
    /// change of mode takes effect now if the clock is at rest at a midnight, else at the next one,
    /// after the day's work there and before the new day's first event (ADR-0011 §2).
    pub fn set_speed(&mut self, speed: f32) -> Result<(), SimError> {
        if !Sim::takes_speed(speed) {
            return Err(SimError::InvalidSpeed(speed));
        }
        let mode = Mode::of_speed(speed);
        if mode != Mode::of_speed(self.speed) {
            // Time owed at one pace is not owed at the other.
            self.carry_seconds = 0.0;
        }
        self.speed = speed;
        if self.rests_at_midnight() {
            self.mode = mode;
            self.mode_next = None;
        } else {
            self.mode_next = (mode != self.mode).then_some(mode);
        }
        Ok(())
    }

    /// Advances by `real_seconds` of wall-clock time at the current speed. Does nothing while
    /// paused. At a Detailed speed, by whole minutes, fractions carried over to the next call. At
    /// an Accelerated speed, a whole day once a day's time has come, never more than one a call
    /// (a host that falls behind stays behind); and when the clock stands between midnights, as
    /// after a change from a Detailed speed, the rest of the day at once.
    pub fn advance_real(&mut self, real_seconds: f64) -> Result<Advance, SimError> {
        if self.paused || !(real_seconds.is_finite() && real_seconds > 0.0) {
            return Ok(Advance::default());
        }
        if Mode::of_speed(self.speed) == Mode::Accelerated {
            if !self.rests_at_midnight() {
                self.carry_seconds = 0.0;
                return self.advance_to_midnight();
            }
            let day = (civ_core::time::MINUTES_PER_DAY * 60) as f64;
            self.carry_seconds =
                (self.carry_seconds + real_seconds * f64::from(self.speed)).min(day);
            if self.carry_seconds < day {
                return Ok(Advance::default());
            }
            self.carry_seconds = 0.0;
            return self.advance_to_midnight();
        }
        let seconds = self.carry_seconds + real_seconds * f64::from(self.speed);
        let minutes = (seconds / 60.0).floor();
        self.carry_seconds = seconds - minutes * 60.0;
        self.advance_minutes(minutes as i64)
    }

    /// As [`Sim::advance_real`], except that an Accelerated day is lived at most `chunk`
    /// minutes a call: a day begun is lived on in later calls, whatever the real time, and the
    /// clock stops at its midnight as before. Cut anywhere, the world lives the same. The host
    /// lives a day by [`Sim::advance_by_day_or_stop`], whose pieces are cut by time.
    pub fn advance_real_in_chunks(
        &mut self,
        real_seconds: f64,
        chunk: i64,
    ) -> Result<Advance, SimError> {
        let day_minutes = civ_core::time::MINUTES_PER_DAY;
        // An Accelerated day begun is lived to its midnight whatever speed was chosen since
        // (ADR-0011 §2): a paced speed takes effect there.
        let day_begun = self.mode == Mode::Accelerated && !self.rests_at_midnight();
        if self.paused
            || !(real_seconds.is_finite() && real_seconds > 0.0)
            || (Mode::of_speed(self.speed) != Mode::Accelerated && !day_begun)
        {
            return self.advance_real(real_seconds);
        }
        let chunk = chunk.clamp(1, day_minutes);
        if !self.rests_at_midnight() {
            self.carry_seconds = 0.0;
            return self.advance_minutes(self.minutes_to_midnight().min(chunk));
        }
        let day = (day_minutes * 60) as f64;
        self.carry_seconds = (self.carry_seconds + real_seconds * f64::from(self.speed)).min(day);
        if self.carry_seconds < day {
            return Ok(Advance::default());
        }
        self.carry_seconds = 0.0;
        self.advance_minutes(chunk)
    }

    /// Advances to the next midnight: through the rest of the day, then the land's and the
    /// people's day there and any change of mode held for it, stopping before the new day's first
    /// event (ADR-0011 §2). Accelerated mode advances only so.
    pub fn advance_to_midnight(&mut self) -> Result<Advance, SimError> {
        self.advance_minutes(self.minutes_to_midnight())
    }

    /// Lives on for `real_seconds` of real time at a speed that lives by the day
    /// ([`Sim::lives_by_day`]), asking `stop` after each piece of work: a day begun is lived to its
    /// midnight whatever the real time, and a new one begins once a day's time has come, or at once
    /// at Max. Never more than one day a call. While paused, only what is part way is finished.
    pub fn advance_by_day_or_stop(
        &mut self,
        real_seconds: f64,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<Advance, SimError> {
        if self.paused {
            return self.finish_paused_or_stop(stop);
        }
        let day = (civ_core::time::MINUTES_PER_DAY * 60) as f64;
        let max = self.speed == SPEED_MAX;
        // At Max no time is counted, and a Detailed speed chosen during the day takes effect at its
        // midnight, with nothing owed.
        let counts = !max && Mode::of_speed(self.speed) == Mode::Accelerated;
        if counts && real_seconds.is_finite() && real_seconds > 0.0 {
            self.carry_seconds =
                (self.carry_seconds + real_seconds * f64::from(self.speed)).min(day);
        }
        if self.rests_at_midnight() {
            if !max && self.carry_seconds < day {
                return Ok(Advance::default());
            }
            self.carry_seconds = 0.0;
        }
        self.advance_minutes_or_stop(self.minutes_to_midnight(), stop)
    }

    /// Lives on at a Detailed speed for `seconds` more of simulated time paid, by whole minutes,
    /// the rest kept for later calls, asking `stop` after each piece of work. A minute begun is
    /// finished whatever is paid, and what is paid but not lived when `stop` ends the call stays
    /// paid ([`Sim::unlived`]). While paused, only what is part way is finished.
    pub fn advance_paid_or_stop(
        &mut self,
        seconds: f64,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<Advance, SimError> {
        if self.paused {
            return self.finish_paused_or_stop(stop);
        }
        if seconds.is_finite() && seconds > 0.0 {
            self.carry_seconds += seconds;
        }
        let paid = (self.carry_seconds / 60.0).floor() as i64;
        self.advance_owed_or_stop(paid.max(self.minutes_to_rest()), stop)
    }

    /// Brings the clock to rest: settles a midnight it stands part way through, or lives the rest
    /// of a minute begun. Does nothing at rest. Paused or not.
    pub fn settle(&mut self) -> Result<Advance, SimError> {
        self.settle_or_stop(&mut || false)
    }

    /// As [`Sim::settle`], asking `stop` after each piece of work: after a stop the clock may still
    /// be part way, to be settled by a later call.
    pub fn settle_or_stop(&mut self, stop: &mut dyn FnMut() -> bool) -> Result<Advance, SimError> {
        self.advance_owed_or_stop(self.minutes_to_rest(), stop)
    }

    /// Finishes what is part way while paused, but not a minute the clock is stuck in: it would
    /// look for the end of the same events at every call.
    fn finish_paused_or_stop(
        &mut self,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<Advance, SimError> {
        if self.stuck {
            return Ok(Advance::default());
        }
        self.settle_or_stop(stop)
    }

    /// Lives `minutes`, taking those lived from what is paid.
    fn advance_owed_or_stop(
        &mut self,
        minutes: i64,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<Advance, SimError> {
        let advance = self.advance_minutes_or_stop(minutes, stop)?;
        self.carry_seconds = (self.carry_seconds - 60.0 * advance.minutes as f64).max(0.0);
        Ok(advance)
    }

    /// Advances by whole simulated minutes, whether or not the clock is paused. The clock stops
    /// after the boundaries of the minute it stops at (a midnight's day of work, say) and before
    /// that minute's events, which come first in the next advance: cut anywhere, the world lives
    /// the same.
    pub fn advance_minutes(&mut self, minutes: i64) -> Result<Advance, SimError> {
        self.advance_minutes_or_stop(minutes, &mut || false)
    }

    /// As [`Sim::advance_minutes`], asking `stop` after each piece of work, a boundary or an event:
    /// it does at least one if any is due, and ends there if `stop` says so with work left
    /// ([`Advance::stopped`]), the minutes given being those the clock moved. The next advance goes
    /// on from there, and the world lives the same. With no minutes it does only the boundaries
    /// still due where the clock stands. A piece is never cut: a midnight's day is one.
    pub fn advance_minutes_or_stop(
        &mut self,
        minutes: i64,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<Advance, SimError> {
        if minutes < 0 || (minutes == 0 && !self.scheduler.cadences_left_now()) {
            return Ok(Advance::default());
        }
        // Whatever ends the advance, something was lived.
        self.dirty = true;
        // Households changed by hand in a test are indexed again before anyone looks.
        self.people.refresh_settled();
        if std::mem::take(&mut self.reconcile_due) {
            self.reconcile_now();
            laps::lap("resolutions reconciled");
        }
        let from = self.now();
        let target = from.plus_minutes(minutes);
        let mut advance = Advance::default();
        let Sim {
            meta,
            map,
            scheduler,
            ids,
            rules,
            regime,
            nav,
            land,
            people,
            mode,
            mode_next,
            resolution_next,
            focus_policy,
            followed,
            approximations,
            ..
        } = self;
        let mut pending = Vec::new();
        let ended = scheduler
            .advance_before_events_or_stop(target, stop, |due, followups| match due {
                Due::Cadence { cadence, at } => match cadence {
                    // Delivered only once days have been spread over the clock, and before a
                    // midnight's other work, so no day is left half lived behind it.
                    Cadence::Minute => live_due_households(
                        at, meta.seed, map, nav, land, rules, regime, ids, people, followups,
                    ),
                    Cadence::Day => {
                        advance.days += 1;
                        // The day that just ended is complete.
                        land.advance_to_day(&rules.land, map, at.day_index() - 1);
                        laps::lap("land.advance_to_day");
                        // Boats, carts and wagons age a day; those past use are gone (M8b slices
                        // CO and CP, M10b slice DV). A boat or cart being made ages too once its
                        // household is no more (backlog D, eleventh item); a wagon stays with
                        // its line.
                        let vehicles = &rules.catalog.vehicles;
                        let life = |v: u16| {
                            vehicles
                                .get(usize::from(v))
                                .map_or(1.0, civ_agents::params::VehicleDef::life_days)
                        };
                        let nobodys = |owner| people.household(owner).is_none();
                        // Holders across the water with a boat that ages away are left there
                        // (the ferry brief §7.6.5).
                        let across: Vec<(civ_core::PermanentId, civ_core::PermanentId)> = land
                            .boats
                            .holds()
                            .filter_map(|(boat, h)| {
                                let at = land.boats.list.iter().find(|b| b.id == boat)?.at;
                                let pair = |a: u32, b: u32| {
                                    land.rivers.far_bank(map, a).is_some_and(|(f, _)| f == b)
                                };
                                (at != h.back && (pair(at, h.back) || pair(h.back, at)))
                                    .then_some((boat, h.holder))
                            })
                            .collect();
                        land.boats.age(life, nobodys);
                        let left: Vec<civ_core::PermanentId> = across
                            .into_iter()
                            .filter(|(boat, _)| land.boats.list.iter().all(|b| b.id != *boat))
                            .map(|(_, holder)| holder)
                            .collect();
                        land.carts.age(life, nobodys);
                        land.wagons.age(life, |_| false);
                        refresh_nav(nav, map, rules, land);
                        let mut ctx = Ctx {
                            now: at,
                            seed: meta.seed,
                            map,
                            nav,
                            land,
                            land_params: &rules.land,
                            params: &rules.people,
                            catalog: &rules.catalog,
                            regime,
                            ids,
                            schedule: &mut pending,
                            approx: in_mode(*approximations, *mode),
                        };
                        laps::lap("vehicles and walking grid");
                        people.left_across(&ctx, &left);
                        people.on_day(&mut ctx);
                        laps::lap("on_day: the rest");
                        // Resolutions per settlement (ADR-0032 §1–§3): a change held for this
                        // midnight takes effect, and people's execution is brought in line. The
                        // household-resolved settlements live the day now beginning once all of
                        // this midnight's work is done ([`begin_day_after`]).
                        // Under the observer's focus, the settlements it does not hold
                        // Detailed, unless a change was set by hand for this midnight.
                        if resolution_next.is_none()
                            && let Some(policy) = focus_policy.as_mut()
                        {
                            let followed = policy
                                .follow
                                .and_then(|p| people.person(p))
                                .and_then(|p| people.household(p.household))
                                .and_then(|h| h.settlement);
                            *resolution_next = policy.next(
                                at.day_index(),
                                &ctx.land.settlements,
                                people.household_resolved(),
                                followed,
                            );
                        }
                        // Whoever loaded the world in the middle of a day lived by household
                        // and set nothing since finds it wholly Detailed from here on.
                        if resolution_next.is_none()
                            && focus_policy.is_none()
                            && people.day_only_loaded()
                        {
                            *resolution_next = Some(BTreeSet::new());
                        }
                        let switched = resolution_next.take().map(|next| {
                            let before = switch_check(people, ctx.land);
                            people.set_household_resolved(next);
                            before
                        });
                        laps::lap("focus and resolution");
                        people.park_resolved(&mut ctx);
                        laps::lap("park_resolved");
                        if let Some(before) = switched {
                            check_switch(&before, &switch_check(people, ctx.land));
                        }
                        people.resume_unresolved(&mut ctx);
                        laps::lap("resume_unresolved");
                        // What people of a place no longer lived in detail chose while it was
                        // goes a few days after, but not of whom the observer follows (L14).
                        people.let_go_receipts(at, *followed);
                        laps::lap("receipts let go");
                        // Newborns decide what to do first.
                        for (t, e) in pending.drain(..) {
                            let _ = followups.schedule(t, PHASE_AGENT, SimEvent::Agent(e));
                        }
                        begin_day_after(
                            cadence,
                            at,
                            meta.seed,
                            map,
                            nav,
                            land,
                            rules,
                            regime,
                            ids,
                            people,
                            *approximations,
                            mode,
                            mode_next,
                            followups,
                        );
                    }
                    Cadence::Month => {
                        advance.months += 1;
                        // People plan their routes on the paths as they stand this month.
                        // Kept ways hold their ground before it is surveyed (ADR-0029 §1).
                        let day = at.day_index();
                        let holds = land.ways.holds(day, &rules.land.paths);
                        land.wear.hold(&holds, day, &rules.land.paths);
                        land.wear.survey(day, &rules.land.paths);
                        land.ways
                            .survey(day, &land.settlements, map.width, map.cell_size_m);
                        people.note_trails(land, at);
                        laps::lap("month: paths surveyed");
                        begin_day_after(
                            cadence,
                            at,
                            meta.seed,
                            map,
                            nav,
                            land,
                            rules,
                            regime,
                            ids,
                            people,
                            *approximations,
                            mode,
                            mode_next,
                            followups,
                        );
                    }
                    Cadence::Year => {
                        advance.years += 1;
                        // Each settlement's wealth as the year ends (ADR-0007 §4).
                        people.record_wealth(
                            &rules.catalog,
                            &rules.people,
                            &rules.land,
                            land,
                            at,
                            at.date().year - 1,
                        );
                        // Taste moves toward the year's admired buildings (M3b slice R).
                        people.review_tastes(&rules.catalog, &rules.people, &rules.land, land, at);
                        laps::lap("year: wealth and tastes");
                        begin_day_after(
                            cadence,
                            at,
                            meta.seed,
                            map,
                            nav,
                            land,
                            rules,
                            regime,
                            ids,
                            people,
                            *approximations,
                            mode,
                            mode_next,
                            followups,
                        );
                    }
                    _ => {}
                },
                Due::Event {
                    at,
                    event: SimEvent::Agent(event),
                    ..
                } => {
                    let mut ctx = Ctx {
                        now: at,
                        seed: meta.seed,
                        map,
                        nav,
                        land,
                        land_params: &rules.land,
                        params: &rules.people,
                        catalog: &rules.catalog,
                        regime,
                        ids,
                        schedule: &mut pending,
                        approx: in_mode(*approximations, *mode),
                    };
                    people.on_event(&mut ctx, event);
                    for (t, e) in pending.drain(..) {
                        // Never before the current instant: agents schedule at least a minute on.
                        let _ = followups.schedule(t, PHASE_AGENT, SimEvent::Agent(e));
                    }
                    refresh_nav(nav, map, rules, land);
                    laps::event(&event);
                }
            })
            .map_err(SimError::Schedule);
        self.stuck = ended.is_err();
        advance.stopped = ended?.stopped;
        advance.minutes = self.now().minutes() - from.minutes();
        // Train runs move on to the minute reached (M10b slice DW): each leg ends and each
        // section is entered at its own minute, however the clock was stepped.
        if !advance.stopped && !self.land.runs.list.is_empty() {
            self.land.runs.advance(target.minutes());
        }
        Ok(advance)
    }
}

/// The boundaries the world has work at. The scheduler delivers those due at one instant finest
/// first, so a midnight's day comes before its month's and its year's.
const CADENCES: [Cadence; 3] = [Cadence::Day, Cadence::Month, Cadence::Year];

/// The boundary whose work comes last at `at`: the coarsest due there, if any is.
fn last_cadence(at: SimTime) -> Option<Cadence> {
    CADENCES.into_iter().filter(|c| c.is_boundary(at)).max()
}

/// If `cadence` is the last with work at the midnight `at`, begins the new day behind all of that
/// work (ADR-0032, amended 2026-12-30): the household-resolved settlements live it, on the ways as
/// a month that begins surveyed them and with the year that ended already reckoned, as whoever
/// lives by the minute does. Then come the holds their plans ended, the events they set, and a
/// change of mode held for this midnight.
#[allow(clippy::too_many_arguments)]
fn begin_day_after(
    cadence: Cadence,
    at: SimTime,
    seed: u64,
    map: &WorldMap,
    nav: &mut Arc<NavGrid>,
    land: &mut Land,
    rules: &Rules,
    regime: &RegimeDef,
    ids: &mut IdAllocator,
    people: &mut Population,
    approximations: Approximations,
    mode: &mut Mode,
    mode_next: &mut Option<Mode>,
    followups: &mut Followups<SimEvent>,
) {
    if last_cadence(at) != Some(cadence) {
        return;
    }
    let mut pending = Vec::new();
    let mut ctx = Ctx {
        now: at,
        seed,
        map,
        nav,
        land,
        land_params: &rules.land,
        params: &rules.people,
        catalog: &rules.catalog,
        regime,
        ids,
        schedule: &mut pending,
        approx: in_mode(approximations, *mode),
    };
    people.live_household_days(&mut ctx);
    // Holds whose plans the day ended (the ferry brief §7.5).
    people.keep_holds(&mut ctx);
    for (t, e) in pending {
        let _ = followups.schedule(t, PHASE_AGENT, SimEvent::Agent(e));
    }
    refresh_nav(nav, map, rules, land);
    // A change of mode held for midnight: after the day's work, before the new day's first event
    // (ADR-0011 §2).
    if let Some(next) = mode_next.take() {
        *mode = next;
    }
    laps::lap("holds and the day's first events");
}

/// The households due at `at` of a day spread over the clock live it (slice L06.4). Then come the
/// holds their plans ended and the events they set, which are due now if the day had them earlier.
#[allow(clippy::too_many_arguments)]
fn live_due_households(
    at: SimTime,
    seed: u64,
    map: &WorldMap,
    nav: &mut Arc<NavGrid>,
    land: &mut Land,
    rules: &Rules,
    regime: &RegimeDef,
    ids: &mut IdAllocator,
    people: &mut Population,
    followups: &mut Followups<SimEvent>,
) {
    if !people.households_due(at) {
        return;
    }
    let mut pending = Vec::new();
    let mut ctx = Ctx {
        now: at,
        seed,
        map,
        nav,
        land,
        land_params: &rules.land,
        params: &rules.people,
        catalog: &rules.catalog,
        regime,
        ids,
        schedule: &mut pending,
        // The day has its own, those of the midnight it was begun at.
        approx: Approximations::NONE,
    };
    people.live_due_households(&mut ctx);
    // Holds whose plans the day ended (the ferry brief §7.5).
    people.keep_holds(&mut ctx);
    for (t, e) in pending {
        let _ = followups.schedule(t.max(at), PHASE_AGENT, SimEvent::Agent(e));
    }
    refresh_nav(nav, map, rules, land);
    laps::lap("household days: holds and events after a minute's");
}

/// The walking grid of `map` with the open crossings' decks and flood depths laid over it (M6b slice BF).
fn nav_with_decks(map: &WorldMap, rules: &Rules, land: &Land) -> NavGrid {
    let decks = land.crossings.decks(|s| {
        rules
            .catalog
            .bridges
            .get(usize::from(s))
            .map_or(0.0, |d| d.deck_factor as f32)
    });
    let barriers = land
        .enclosures
        .barriers(rules.people.nav.climb_factor as f32);
    NavGrid::with_barriers(
        map,
        rules.people.nav,
        &decks,
        land.crossings.revision(),
        Some(&land.reach_discharges),
        Some(&land.flood_depths),
        land.flood_revision,
        &barriers,
        land.enclosures.revision(),
    )
}

/// Lays the walking grid again when a crossing has opened or given way, flood depths have
/// changed, or an enclosure's sector or gate has (01-08 §7, M6b slice BF, M6c slice BK).
fn refresh_nav(nav: &mut Arc<NavGrid>, map: &WorldMap, rules: &Rules, land: &Land) {
    if land.crossings.revision() != nav.revision()
        || land.flood_revision != nav.flood_revision()
        || land.enclosures.revision() != nav.barrier_revision()
    {
        let mut refreshed = nav_with_decks(map, rules, land);
        refreshed.reuse_unchanged_ground(nav);
        *nav = Arc::new(refreshed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_new_day_begins_behind_the_coarsest_boundary_of_its_midnight() {
        let at =
            |year, month, day, hour| SimTime::from_date(year, month, day, hour, 0).expect("a date");
        assert_eq!(last_cadence(at(1, 3, 2, 0)), Some(Cadence::Day));
        assert_eq!(last_cadence(at(1, 4, 1, 0)), Some(Cadence::Month));
        assert_eq!(last_cadence(at(2, 1, 1, 0)), Some(Cadence::Year));
        assert_eq!(last_cadence(at(1, 3, 2, 6)), None, "no boundary");
    }

    #[test]
    fn names_are_normalised() {
        assert_eq!(
            normalize_name("  Old\tRiver \n Valley "),
            "Old River Valley"
        );
        assert_eq!(normalize_name("\u{7}\u{0}"), DEFAULT_NAME);
        assert_eq!(normalize_name(""), DEFAULT_NAME);
        let long = "é".repeat(100);
        let cut = normalize_name(&long);
        assert!(cut.len() <= MAX_NAME_LEN);
        assert!(cut.chars().all(|c| c == 'é'));
    }
}
