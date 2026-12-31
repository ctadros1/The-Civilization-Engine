//! The host's side of the observer protocol (ADR-0001): requests decoded from commons-wire
//! frames, and the payloads that belong to the session rather than the world (handshake,
//! snapshot, events, save lists, acknowledgements and errors). World payloads come from
//! `civ_sim::frames`.

use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use civ_agents::knowledge::Pace;
use civ_content::ContentRegistry;
use civ_schema::flatbuffers::{self, FlatBufferBuilder, WIPOffset};
use civ_schema::{WIRE_SCHEMA, wire};
use civ_sim::frames::RasterQuery;
use civ_sim::frames::kept::Kept;
use civ_sim::frames::view::{self, PeopleQuery, PeopleRows, Rect};
use civ_sim::{NewWorld, Sim};
use commons_wire::{FrameKind, FrameMeta, Sequencer, WireError};

use crate::pace::Keeping;

/// Bounds on frames from clients: requests are small.
pub const CLIENT_LIMITS: commons_wire::Limits = commons_wire::Limits {
    max_payload_len: 64 * 1024,
};

/// Something a client asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Generate a world, where things are found out at a pace (wire 1.125).
    NewWorld(NewWorld, Pace),
    /// Save the current world.
    SaveWorld {
        /// Label for the save browser.
        label: String,
    },
    /// Load a save, by its path relative to the saves directory.
    LoadWorld {
        /// The `file` of a save-list entry.
        file: String,
    },
    /// Pause, resume or change speed.
    SetClock {
        /// Stop the clock.
        paused: bool,
        /// Simulated seconds per real second.
        speed: f32,
    },
    /// Cancel the running task.
    CancelTask,
    /// Accept or dismiss the recovery offer.
    RecoverWorld {
        /// Load the offered save.
        accept: bool,
    },
    /// Send families to a point on the map (god tool).
    SpawnFamily {
        /// Where, metres from the map's north-west corner.
        at: (f32, f32),
        /// How many come together (at least one).
        families: u32,
    },
    /// Run ahead to a time, unpaced: at the speed set, or as a skip (wire 1.95, ADR-0032 §7).
    RunUntil {
        /// Simulation minute to stop at.
        minute: i64,
        /// Skip: Accelerated Max with every settlement household-resolved, put back after.
        skip: bool,
        /// The kinds of chronicle entry that stop a skip ([`civ_sim::skip::stop`]).
        stop_on: u8,
    },
    /// A living person comes to know a technique, or only hears of it (god tool, ADR-0008 §6).
    IntroduceTechnique {
        /// Permanent id.
        person: u64,
        /// Index into the welcome's techniques.
        technique: u32,
        /// They only hear of it.
        aware_only: bool,
    },
    /// Whisper a true claim to a living adult (god tool, M4c slice AJ, ADR-0016 §5).
    Whisper {
        /// Permanent id.
        person: u64,
        /// The claim's number.
        claim: u32,
    },
    /// Tell a living adult of an ideology (god tool, M4c slice AJ, ADR-0016 §5).
    TellOfIdeology {
        /// Permanent id.
        person: u64,
        /// Index into the welcome's ideologies.
        ideology: u32,
    },
    /// Send one adult newcomer holding an ideology (god tool, M4c slice AJ, ADR-0016 §5).
    SendAgitator {
        /// Metres from the map's north-west corner.
        at: (f32, f32),
        /// Index into the welcome's ideologies.
        ideology: u32,
    },
    /// Send a migration wave (god tool, M5a slice AN, ADR-0016 §5).
    SendWave {
        /// Metres from the map's north-west corner.
        at: (f32, f32),
        /// Households it brings (5–50).
        households: u32,
        /// Days over which they come (1–7).
        days: u32,
        /// Months of food each carries (0–12).
        months: u32,
    },
    /// Bless or curse a living person for a while (god tool, M4c slice AJ, ADR-0016 §5).
    Bless {
        /// Permanent id.
        person: u64,
        /// A curse, not a blessing.
        curse: bool,
        /// How many days it holds.
        days: u32,
        /// The share of their way it moves a draw.
        share: f32,
    },
    /// Bring a disease to a living person, as if they took it elsewhere (god tool, M6a slice AZ,
    /// ADR-0021 §8).
    Plague {
        /// Permanent id.
        person: u64,
        /// An index into `Welcome.diseases`.
        disease: u32,
    },
    /// Set a building's covering alight (god tool, M6b slice BC, ADR-0022 §14).
    SetFire {
        /// Its permanent id.
        building: u64,
    },
    /// Raise reach runoff for stated days (god tool, M6b slice BF; ADR-0022 §14).
    RaiseRiver {
        reach: u32,
        discharge_m3s: f32,
        days: u32,
    },
    /// Send a storm today of chosen strength and direction (god tool, M6b slice BF; ADR-0022 §14).
    SendStorm {
        wind_speed_ms: f32,
        direction_deg: f32,
    },
    /// Hand the driving to another connection to the observer socket (wire 1.110, ADR-0039 §6).
    /// The socket's server answers it; the engine refuses it from anywhere else.
    HandOver {
        /// The connection's id, as `Viewers` lists it.
        to: u64,
    },
    /// Have settlements away from the observer's focus household-resolved, or not (wire 1.93,
    /// M9b slice DK, ADR-0032 §6). A run setting.
    SetResolution {
        /// Choose resolutions by the focus.
        by_focus: bool,
        /// The settlement the observer follows or centres, or 0 for none.
        focus: u64,
        /// The settlements it holds Detailed.
        pins: Vec<u64>,
        /// The person it follows, or 0 for none (wire 1.94).
        follow: u64,
    },
    /// Shake the ground under a settlement, or the whole map (god tool, M8d slice DA; ADR-0031
    /// §4).
    Shake {
        /// The lateral share of every building's weight, 0.02 to 0.6.
        strength: f32,
        /// The settlement's id, or 0 for the whole map.
        settlement: u64,
    },
    /// Force the background climate (god tool, wire 1.96, M9c slice DM, ADR-0032 §9).
    ForceClimate {
        /// °C added to every temperature normal, -10 to 10.
        offset_c: f32,
        /// Factor on every wet day's amount, 0.25 to 4.
        wet_factor: f32,
        /// Whole years to reach it, 0 to 100.
        ramp_years: u32,
    },
    /// Set how fast things are found out from now on (wire 1.125).
    SetFindingPace(Pace),
    /// Hold back the rain over the settlement for a while (god tool, M6a slice BA, ADR-0021 §8).
    Drought {
        /// How many months it holds, 3 to 24.
        months: u32,
        /// How dry, in standard deviations of the slow wet-or-dry spell, 0 to 3.
        depth: f32,
    },
    /// Lay down a deposit (god tool, ADR-0010 §1).
    PlaceDeposit {
        /// Metres from the map's north-west corner.
        at: (f32, f32),
        /// The good's content id.
        good: String,
        /// Radius, metres.
        radius_m: f32,
        /// It shows at the surface.
        exposed: bool,
    },
    /// Take what is left in a deposit out of the ground (god tool, wire 1.117; ADR-0010 §1,
    /// amended 2026-12-03).
    RemoveDeposit {
        /// The deposit's permanent id.
        deposit: u64,
    },
    /// Read part of a raster.
    GetRaster(RasterQuery),
    /// Read the rivers and lakes.
    GetHydrography {
        /// Polyline simplification tolerance, metres.
        tolerance_m: f32,
    },
    /// List the saves.
    ListSaves,
    /// Read the routes of trips under way.
    GetTrips {
        /// Trip ids.
        ids: Vec<u64>,
    },
    /// Read about one person.
    GetPerson {
        /// Permanent id.
        id: u64,
        /// Decision receipts to include.
        decisions: u32,
    },
    /// Read chronicle entries.
    GetChronicle {
        /// Entries after this sequence number.
        after_seq: u64,
        /// Most entries to return.
        limit: u32,
    },
    /// Read every field.
    GetFields,
    /// Read every building.
    GetBuildings,
    /// Read the worn ground and the trails.
    GetPaths,
    /// Read every settlement's market.
    GetMarkets,
    /// Read every workshop, in brief.
    GetFirms,
    /// Read one workshop's page.
    GetFirm {
        /// Permanent id.
        id: u64,
    },
    /// Read every settlement's wealth measures.
    GetWealth,
    /// Read what every settlement knows.
    GetKnowledge,
    /// The rows of facts of one person, household, workshop or settlement (wire 1.124).
    GetFacts {
        /// Whose rows.
        subject: wire::FactSubject,
        /// Permanent id.
        id: u64,
    },
    /// What the world has found, uses and lost (wire 1.124).
    GetProgress,
    /// Read every deposit and who knows it.
    GetDeposits,
    /// Read every earthwork and the tiles of ground they have changed.
    GetEarthworks,
    /// Read every month's weather (wire 1.24).
    GetWeather,
    /// Every settlement's standing (wire 1.26).
    GetStanding,
    /// Every settlement's polity, its laws and their histories (wire 1.27).
    GetGovernment,
    /// Takings: what happened, and what people believe and chose (wire 1.30).
    GetOrder,
    /// Every crossing over water (wire 1.60).
    GetCrossings,
    /// Every way people have worked on (wire 1.84, ADR-0029 §9).
    GetWays,
    /// Every boat and cart (wire 1.86, ADR-0029 §9).
    GetVehicles,
    /// Every plan put forward or in force (wire 1.88).
    GetPlans,
    /// The land map: every plot, what was paid for it and what it was reckoned worth (wire
    /// 1.89).
    GetLand,
    /// The wells, springs and water drawn today (wire 1.61).
    GetWater,
    /// A page of incidents of every kind, newest first (wire 1.64, ADR-0015 §8).
    GetIncidents {
        /// A settlement's permanent id, or 0 for every settlement.
        settlement: u64,
        /// 0 for every kind; 1 takings; 2 cases of illness.
        kind: u8,
        /// Where the page goes on from: (minute, kind, number) of the last row before it.
        before: Option<(i64, u8, u32)>,
        /// Rows asked: 0 for the default.
        limit: u32,
    },
    /// One incident's page (wire 1.64).
    GetIncident {
        /// 1 a taking; 2 a case of illness.
        kind: u8,
        /// Its number among incidents of its kind.
        id: u32,
    },
    /// One outbreak's page (wire 1.64).
    GetOutbreak {
        /// Its number.
        id: u32,
        /// Cases to list: 0 for the default.
        limit: u32,
    },
    /// One conflagration's page (wire 1.68).
    GetConflagration {
        /// Its number.
        id: u32,
    },
    /// A lens read per home (wire 1.66): the Water lens's *could reach* and *did come*.
    GetCoverage {
        /// The settlement whose homes, 0 for every settlement.
        settlement: u64,
        /// 1: water.
        lens: u8,
    },
    /// A flood episode's page (wire 1.69).
    GetFlood { id: u32 },
    /// A storm episode's page (wire 1.69).
    GetStorm { id: u32 },
    /// A shaking's page (wire 1.91).
    GetQuake { id: u32 },
    /// The people of a rectangle, and those named (wire 1.127): answered from the last snapshot's
    /// rows by whoever holds the connection, and only by the engine if it is asked itself.
    GetPeople(PeopleQuery),
}

impl Request {
    /// Whether answering it changes nothing: it asks for part of the world or of the saves. What
    /// is not listed is taken for a command.
    pub fn only_reads(&self) -> bool {
        matches!(
            self,
            Request::GetRaster(_)
                | Request::GetHydrography { .. }
                | Request::ListSaves
                | Request::GetTrips { .. }
                | Request::GetPerson { .. }
                | Request::GetChronicle { .. }
                | Request::GetFields
                | Request::GetBuildings
                | Request::GetPaths
                | Request::GetMarkets
                | Request::GetFirms
                | Request::GetFirm { .. }
                | Request::GetWealth
                | Request::GetKnowledge
                | Request::GetFacts { .. }
                | Request::GetProgress
                | Request::GetDeposits
                | Request::GetEarthworks
                | Request::GetWeather
                | Request::GetStanding
                | Request::GetGovernment
                | Request::GetOrder
                | Request::GetCrossings
                | Request::GetWays
                | Request::GetVehicles
                | Request::GetPlans
                | Request::GetLand
                | Request::GetWater
                | Request::GetIncidents { .. }
                | Request::GetIncident { .. }
                | Request::GetOutbreak { .. }
                | Request::GetConflagration { .. }
                | Request::GetCoverage { .. }
                | Request::GetFlood { .. }
                | Request::GetStorm { .. }
                | Request::GetQuake { .. }
                | Request::GetPeople(_)
        )
    }

    /// Whether it changes what the people live in, by the observer's hand: done between two
    /// minutes, never part way through one. The clock, its speed and the resolutions are not of
    /// these: the kernel holds their change for a midnight itself.
    pub fn changes_the_world(&self) -> bool {
        matches!(
            self,
            Request::SpawnFamily { .. }
                | Request::IntroduceTechnique { .. }
                | Request::PlaceDeposit { .. }
                | Request::RemoveDeposit { .. }
                | Request::Whisper { .. }
                | Request::TellOfIdeology { .. }
                | Request::SendAgitator { .. }
                | Request::SendWave { .. }
                | Request::Bless { .. }
                | Request::Plague { .. }
                | Request::Drought { .. }
                | Request::ForceClimate { .. }
                | Request::SetFindingPace(_)
                | Request::SetFire { .. }
                | Request::RaiseRiver { .. }
                | Request::SendStorm { .. }
                | Request::Shake { .. }
        )
    }
}

/// A long-running operation, as the snapshot shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskView {
    /// What is running.
    pub name: String,
    /// What it is doing now.
    pub stage: String,
    /// Completion, 0–1.
    pub fraction: f32,
    /// Whether it can be cancelled.
    pub cancellable: bool,
}

/// How the world keeps up with the Detailed speed chosen for it, as the snapshot shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaceView {
    /// The speed it is really lived at, simulated seconds per real second; none until it is known.
    pub achieved_speed: Option<f64>,
    /// Real time it is owed.
    pub owed: Duration,
    /// Whether it keeps up.
    pub keeping: Keeping,
}

/// The save offered after an unclean shutdown or an internal error.
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveryOffer {
    /// Why recovery is offered.
    pub reason: String,
    /// The save, relative to the saves directory.
    pub file: String,
    /// Its label.
    pub label: String,
    /// Its simulation time, minutes.
    pub sim_minute: i64,
    /// The world's name.
    pub world_name: String,
}

/// One entry of the event log.
#[derive(Clone, Debug, PartialEq)]
pub struct EventRecord {
    /// Position in the log, from 1.
    pub id: u64,
    /// Simulation time when it happened (0 without a world).
    pub sim_minute: i64,
    /// Wall-clock time, Unix milliseconds.
    pub unix_ms: i64,
    /// What kind of event.
    pub kind: wire::EventKind,
    /// What happened, in plain words.
    pub text: String,
}

/// One save, as the save browser lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveEntry {
    /// Path relative to the saves directory, with `/` separators.
    pub file: String,
    /// World name.
    pub world_name: String,
    /// World id, hex.
    pub world_id: String,
    /// Save label.
    pub label: String,
    /// `manual`, `auto` or `crash`.
    pub kind: String,
    /// Generation number.
    pub generation: u64,
    /// When it was written, Unix milliseconds.
    pub created_unix_ms: i64,
    /// Simulation time, minutes.
    pub sim_minute: i64,
    /// File size.
    pub size_bytes: u64,
    /// This build can load it.
    pub compatible: bool,
    /// It was made with different content than is loaded now.
    pub content_changed: bool,
    /// Why it cannot be loaded, or a remark.
    pub note: String,
    /// What its world says of itself where it was made from a labelled scenario (wire 1.128).
    pub scenario_mark: Option<&'static str>,
    /// The line it is on: 0 for the line its world began, `n` for branch `n` (wire 1.119).
    pub branch: u32,
    /// Where its branch left its parent line, from the branch's sidecar; `None` on the first line
    /// and on a branch made before the sidecar was written (wire 1.119).
    pub left: Option<crate::session::BranchOrigin>,
}

/// Wraps a payload in a frame of `kind`, numbered by `seq`.
pub fn frame(
    seq: &mut Sequencer,
    kind: FrameKind,
    correlation: u64,
    sim_time: i64,
    payload: &[u8],
) -> Result<Vec<u8>, WireError> {
    let meta = FrameMeta {
        kind,
        schema: WIRE_SCHEMA,
        epoch: seq.epoch(),
        sequence: seq.next(kind),
        correlation,
        sim_time,
    };
    commons_wire::encode(&meta, payload, false)
}

/// A client's frame after it was checked, on any transport.
#[derive(Clone, Debug, PartialEq)]
pub enum Incoming {
    /// A request for the engine, and the correlation id its reply must carry.
    Request(u64, Request),
    /// Nothing to do: a heartbeat, or a hello once the session is open.
    Nothing,
}

/// A client's frame the host refuses: the correlation id to answer and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The refused frame's correlation id, or 0 when the frame could not be read at all.
    pub correlation: u64,
    /// The error to report.
    pub code: wire::ErrorCode,
    /// What was wrong, in words.
    pub message: String,
}

/// Reads a client's frame once the session is open: a command or query in a schema this host
/// speaks, or a heartbeat.
pub fn read_request(bytes: &[u8]) -> Result<Incoming, Refusal> {
    read_frame(bytes).map(|(_, incoming)| incoming)
}

/// [`read_request`], with the frame's kind: a command changes the world or its time, a query only
/// reads (ADR-0001), which is what a spectator may send (ADR-0039 §6).
pub fn read_frame(bytes: &[u8]) -> Result<(FrameKind, Incoming), Refusal> {
    let refuse = |correlation, code, message: String| Refusal {
        correlation,
        code,
        message,
    };
    let frame = commons_wire::decode(bytes, &CLIENT_LIMITS).map_err(|e| {
        refuse(
            0,
            wire::ErrorCode::BadRequest,
            format!("malformed frame: {e}"),
        )
    })?;
    let meta = frame.header.meta;
    match meta.kind {
        FrameKind::Command | FrameKind::Query => {}
        FrameKind::Heartbeat | FrameKind::Hello => return Ok((meta.kind, Incoming::Nothing)),
        other => {
            return Err(refuse(
                meta.correlation,
                wire::ErrorCode::BadRequest,
                format!("the host does not accept {other} frames"),
            ));
        }
    }
    if !meta.schema.is_compatible_with(&WIRE_SCHEMA) {
        return Err(refuse(
            meta.correlation,
            wire::ErrorCode::Incompatible,
            format!("this host speaks {WIRE_SCHEMA}, not {}", meta.schema),
        ));
    }
    decode_request(meta.kind, frame.payload)
        .map(|request| (meta.kind, Incoming::Request(meta.correlation, request)))
        .map_err(|why| refuse(meta.correlation, wire::ErrorCode::BadRequest, why))
}

/// Checks a client's `Hello`. Returns the client's name.
pub fn check_hello(frame: &commons_wire::Frame<'_>) -> Result<String, String> {
    if frame.header.meta.kind != FrameKind::Hello {
        return Err(format!(
            "the first frame must be hello, not {}",
            frame.header.meta.kind
        ));
    }
    let schema = frame.header.meta.schema;
    if !schema.is_compatible_with(&WIRE_SCHEMA) {
        return Err(format!(
            "this host speaks schema {WIRE_SCHEMA}; the client speaks {schema}"
        ));
    }
    let hello = flatbuffers::root::<wire::Hello>(frame.payload)
        .map_err(|e| format!("hello does not decode: {e}"))?;
    Ok(hello.client().unwrap_or("unknown client").to_owned())
}

/// A pace of finding asked for in thousandths, or why it cannot be set.
fn finding_pace(thousandths: u32) -> Result<Pace, String> {
    Pace::new(thousandths).ok_or_else(|| Pace::refusal(thousandths))
}

/// Decodes a command or query payload.
pub fn decode_request(kind: FrameKind, payload: &[u8]) -> Result<Request, String> {
    let missing = |what: &str| format!("the {what} has no body");
    match kind {
        FrameKind::Command => {
            let command = flatbuffers::root::<wire::Command>(payload)
                .map_err(|e| format!("command does not decode: {e}"))?;
            match command.body_type() {
                wire::CommandBody::NewWorld => {
                    let b = command
                        .body_as_new_world()
                        .ok_or_else(|| missing("command"))?;
                    let pace = finding_pace(b.finding_pace())?;
                    let world = NewWorld {
                        name: b.name().unwrap_or_default().to_owned(),
                        seed: b.seed(),
                        preset_id: b.preset_id().unwrap_or_default().to_owned(),
                        size_cells: b.size_cells(),
                        band_size: b.band_size(),
                        neighbours: b
                            .neighbours()
                            .map(|v| v.iter().collect())
                            .unwrap_or_default(),
                        neighbours_known: b.neighbours_known(),
                        start_id: b.start_id().unwrap_or_default().to_owned(),
                        cultures: b
                            .cultures()
                            .map(|v| v.iter().map(str::to_owned).collect())
                            .unwrap_or_default(),
                        regime_id: b.regime_id().unwrap_or_default().to_owned(),
                    };
                    Ok(Request::NewWorld(world, pace))
                }
                wire::CommandBody::SaveWorld => {
                    let b = command
                        .body_as_save_world()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::SaveWorld {
                        label: b.label().unwrap_or_default().to_owned(),
                    })
                }
                wire::CommandBody::LoadWorld => {
                    let b = command
                        .body_as_load_world()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::LoadWorld {
                        file: b.file().unwrap_or_default().to_owned(),
                    })
                }
                wire::CommandBody::SetClock => {
                    let b = command
                        .body_as_set_clock()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::SetClock {
                        paused: b.paused(),
                        speed: b.speed(),
                    })
                }
                wire::CommandBody::CancelTask => Ok(Request::CancelTask),
                wire::CommandBody::RecoverWorld => {
                    let b = command
                        .body_as_recover_world()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::RecoverWorld { accept: b.accept() })
                }
                wire::CommandBody::SpawnFamily => {
                    let b = command
                        .body_as_spawn_family()
                        .ok_or_else(|| missing("command"))?;
                    let at = b
                        .at()
                        .map(|v| (v.x(), v.y()))
                        .ok_or_else(|| missing("point"))?;
                    Ok(Request::SpawnFamily {
                        at,
                        families: b.families().max(1),
                    })
                }
                wire::CommandBody::RunUntil => {
                    let b = command
                        .body_as_run_until()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::RunUntil {
                        minute: b.minute(),
                        skip: b.skip(),
                        stop_on: b.stop_on(),
                    })
                }
                wire::CommandBody::IntroduceTechnique => {
                    let b = command
                        .body_as_introduce_technique()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::IntroduceTechnique {
                        person: b.person(),
                        technique: b.technique(),
                        aware_only: b.aware_only(),
                    })
                }
                wire::CommandBody::PlaceDeposit => {
                    let b = command
                        .body_as_place_deposit()
                        .ok_or_else(|| missing("command"))?;
                    let at = b.at().ok_or_else(|| missing("deposit place"))?;
                    Ok(Request::PlaceDeposit {
                        at: (at.x(), at.y()),
                        good: b.good().unwrap_or_default().to_owned(),
                        radius_m: b.radius_m(),
                        exposed: b.exposed(),
                    })
                }
                wire::CommandBody::RemoveDeposit => {
                    let b = command
                        .body_as_remove_deposit()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::RemoveDeposit {
                        deposit: b.deposit(),
                    })
                }
                wire::CommandBody::Whisper => {
                    let b = command
                        .body_as_whisper()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::Whisper {
                        person: b.person(),
                        claim: b.claim(),
                    })
                }
                wire::CommandBody::TellOfIdeology => {
                    let b = command
                        .body_as_tell_of_ideology()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::TellOfIdeology {
                        person: b.person(),
                        ideology: b.ideology(),
                    })
                }
                wire::CommandBody::SendAgitator => {
                    let b = command
                        .body_as_send_agitator()
                        .ok_or_else(|| missing("command"))?;
                    let at = b.at().ok_or_else(|| missing("where to send them"))?;
                    Ok(Request::SendAgitator {
                        at: (at.x(), at.y()),
                        ideology: b.ideology(),
                    })
                }
                wire::CommandBody::SendWave => {
                    let b = command
                        .body_as_send_wave()
                        .ok_or_else(|| missing("command"))?;
                    let at = b.at().ok_or_else(|| missing("where to send it"))?;
                    Ok(Request::SendWave {
                        at: (at.x(), at.y()),
                        households: b.households(),
                        days: b.days(),
                        months: b.months(),
                    })
                }
                wire::CommandBody::Bless => {
                    let b = command.body_as_bless().ok_or_else(|| missing("command"))?;
                    Ok(Request::Bless {
                        person: b.person(),
                        curse: b.curse(),
                        days: b.days(),
                        share: b.share(),
                    })
                }
                wire::CommandBody::Plague => {
                    let b = command.body_as_plague().ok_or_else(|| missing("command"))?;
                    Ok(Request::Plague {
                        person: b.person(),
                        disease: b.disease(),
                    })
                }
                wire::CommandBody::Drought => {
                    let b = command
                        .body_as_drought()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::Drought {
                        months: b.months(),
                        depth: b.depth(),
                    })
                }
                wire::CommandBody::HandOver => {
                    let b = command
                        .body_as_hand_over()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::HandOver { to: b.to() })
                }
                wire::CommandBody::ForceClimate => {
                    let b = command
                        .body_as_force_climate()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::ForceClimate {
                        offset_c: b.offset_c(),
                        wet_factor: b.wet_factor(),
                        ramp_years: b.ramp_years(),
                    })
                }
                wire::CommandBody::SetFindingPace => {
                    let b = command
                        .body_as_set_finding_pace()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::SetFindingPace(finding_pace(b.thousandths())?))
                }
                wire::CommandBody::SetFire => {
                    let b = command
                        .body_as_set_fire()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::SetFire {
                        building: b.building(),
                    })
                }
                wire::CommandBody::RaiseRiver => {
                    let b = command
                        .body_as_raise_river()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::RaiseRiver {
                        reach: b.reach(),
                        discharge_m3s: b.discharge_m3s(),
                        days: b.days(),
                    })
                }
                wire::CommandBody::SendStorm => {
                    let b = command
                        .body_as_send_storm()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::SendStorm {
                        wind_speed_ms: b.wind_speed_ms(),
                        direction_deg: b.direction_deg(),
                    })
                }
                wire::CommandBody::Shake => {
                    let b = command.body_as_shake().ok_or_else(|| missing("command"))?;
                    Ok(Request::Shake {
                        strength: b.strength(),
                        settlement: b.settlement(),
                    })
                }
                wire::CommandBody::SetResolution => {
                    let b = command
                        .body_as_set_resolution()
                        .ok_or_else(|| missing("command"))?;
                    Ok(Request::SetResolution {
                        by_focus: b.by_focus(),
                        focus: b.focus(),
                        pins: b.pins().map(|v| v.iter().collect()).unwrap_or_default(),
                        follow: b.follow_person(),
                    })
                }
                other => Err(format!("unknown command {}", other.0)),
            }
        }
        FrameKind::Query => {
            let query = flatbuffers::root::<wire::Query>(payload)
                .map_err(|e| format!("query does not decode: {e}"))?;
            match query.body_type() {
                wire::QueryBody::GetRaster => {
                    let b = query.body_as_get_raster().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetRaster(RasterQuery::from_wire(&b)))
                }
                wire::QueryBody::GetHydrography => {
                    let b = query
                        .body_as_get_hydrography()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetHydrography {
                        tolerance_m: b.tolerance_m(),
                    })
                }
                wire::QueryBody::ListSaves => Ok(Request::ListSaves),
                wire::QueryBody::GetTrips => {
                    let b = query.body_as_get_trips().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetTrips {
                        ids: b.ids().map(|v| v.iter().collect()).unwrap_or_default(),
                    })
                }
                wire::QueryBody::GetPerson => {
                    let b = query.body_as_get_person().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetPerson {
                        id: b.id(),
                        decisions: b.decisions(),
                    })
                }
                wire::QueryBody::GetChronicle => {
                    let b = query
                        .body_as_get_chronicle()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetChronicle {
                        after_seq: b.after_seq(),
                        limit: b.limit(),
                    })
                }
                wire::QueryBody::GetFields => Ok(Request::GetFields),
                wire::QueryBody::GetBuildings => Ok(Request::GetBuildings),
                wire::QueryBody::GetPaths => Ok(Request::GetPaths),
                wire::QueryBody::GetMarkets => Ok(Request::GetMarkets),
                wire::QueryBody::GetFirms => Ok(Request::GetFirms),
                wire::QueryBody::GetFirm => {
                    let b = query.body_as_get_firm().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetFirm { id: b.id() })
                }
                wire::QueryBody::GetWealth => Ok(Request::GetWealth),
                wire::QueryBody::GetKnowledge => Ok(Request::GetKnowledge),
                wire::QueryBody::GetFacts => {
                    let b = query.body_as_get_facts().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetFacts {
                        subject: b.subject(),
                        id: b.id(),
                    })
                }
                wire::QueryBody::GetProgress => Ok(Request::GetProgress),
                wire::QueryBody::GetDeposits => Ok(Request::GetDeposits),
                wire::QueryBody::GetEarthworks => Ok(Request::GetEarthworks),
                wire::QueryBody::GetWeather => Ok(Request::GetWeather),
                wire::QueryBody::GetStanding => Ok(Request::GetStanding),
                wire::QueryBody::GetGovernment => Ok(Request::GetGovernment),
                wire::QueryBody::GetOrder => Ok(Request::GetOrder),
                wire::QueryBody::GetCrossings => Ok(Request::GetCrossings),
                wire::QueryBody::GetWays => Ok(Request::GetWays),
                wire::QueryBody::GetVehicles => Ok(Request::GetVehicles),
                wire::QueryBody::GetPlans => Ok(Request::GetPlans),
                wire::QueryBody::GetLand => Ok(Request::GetLand),
                wire::QueryBody::GetWater => Ok(Request::GetWater),
                wire::QueryBody::GetIncidents => {
                    let b = query
                        .body_as_get_incidents()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetIncidents {
                        settlement: b.settlement(),
                        kind: b.kind(),
                        before: b.before().map(|k| (k.minute(), k.kind(), k.id())),
                        limit: b.limit(),
                    })
                }
                wire::QueryBody::GetIncident => {
                    let b = query
                        .body_as_get_incident()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetIncident {
                        kind: b.kind(),
                        id: b.id(),
                    })
                }
                wire::QueryBody::GetOutbreak => {
                    let b = query
                        .body_as_get_outbreak()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetOutbreak {
                        id: b.id(),
                        limit: b.limit(),
                    })
                }
                wire::QueryBody::GetConflagration => {
                    let b = query
                        .body_as_get_conflagration()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetConflagration { id: b.id() })
                }
                wire::QueryBody::GetCoverage => {
                    let b = query
                        .body_as_get_coverage()
                        .ok_or_else(|| missing("query"))?;
                    Ok(Request::GetCoverage {
                        settlement: b.settlement(),
                        lens: b.lens(),
                    })
                }
                wire::QueryBody::GetFlood => {
                    let b = query.body_as_get_flood().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetFlood { id: b.id() })
                }
                wire::QueryBody::GetStorm => {
                    let b = query.body_as_get_storm().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetStorm { id: b.id() })
                }
                wire::QueryBody::GetQuake => {
                    let b = query.body_as_get_quake().ok_or_else(|| missing("query"))?;
                    Ok(Request::GetQuake { id: b.id() })
                }
                wire::QueryBody::GetPeople => {
                    let b = query.body_as_get_people().ok_or_else(|| missing("query"))?;
                    let at = |v: &wire::Vec2| (v.x(), v.y());
                    Ok(Request::GetPeople(PeopleQuery {
                        view: b.from().zip(b.to()).map(|(from, to)| Rect {
                            from: at(from),
                            to: at(to),
                        }),
                        ids: b.ids().map(|v| v.iter().collect()).unwrap_or_default(),
                        households: b
                            .households()
                            .map(|v| v.iter().collect())
                            .unwrap_or_default(),
                        limit: b.limit(),
                    }))
                }
                other => Err(format!("unknown query {}", other.0)),
            }
        }
        other => Err(format!("{other} frames are not requests")),
    }
}

fn finish<T>(mut fbb: FlatBufferBuilder<'_>, root: WIPOffset<T>) -> Vec<u8> {
    fbb.finish(root, None);
    fbb.finished_data().to_vec()
}

/// The `Welcome` the host answers a `Hello` with.
pub fn welcome_payload(content: &ContentRegistry) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let presets: Vec<_> = content
        .presets
        .iter()
        .map(|p| {
            let id = fbb.create_string(&p.id);
            let name = fbb.create_string(&p.name);
            let description = fbb.create_string(&p.description);
            wire::PresetInfo::create(
                &mut fbb,
                &wire::PresetInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    description: Some(description),
                    is_default: p.is_default,
                },
            )
        })
        .collect();
    let presets = fbb.create_vector(&presets);
    let activities: Vec<_> = content
        .catalog
        .activities
        .iter()
        .map(|a| {
            let id = fbb.create_string(&a.id);
            let name = fbb.create_string(&a.name);
            let doing = fbb.create_string(&a.doing);
            wire::ActivityInfo::create(
                &mut fbb,
                &wire::ActivityInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    doing: Some(doing),
                },
            )
        })
        .collect();
    let activities = fbb.create_vector(&activities);
    let goods: Vec<_> = content
        .catalog
        .goods
        .iter()
        .map(|g| {
            let id = fbb.create_string(&g.id);
            let name = fbb.create_string(&g.name);
            let purpose = fbb.create_string(g.purpose.name());
            let eaten = fbb.create_string(g.eaten.name());
            wire::GoodInfo::create(
                &mut fbb,
                &wire::GoodInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    purpose: Some(purpose),
                    kcal_per_kg: g.kcal_per_kg as f32,
                    eaten: Some(eaten),
                    tool_life_h: g.tool.as_ref().map_or(0.0, |t| t.life_h as f32),
                },
            )
        })
        .collect();
    let goods = fbb.create_vector(&goods);
    let skills: Vec<_> = content
        .catalog
        .skills
        .iter()
        .map(|k| {
            let id = fbb.create_string(&k.id);
            let name = fbb.create_string(&k.name);
            wire::SkillInfo::create(
                &mut fbb,
                &wire::SkillInfoArgs {
                    id: Some(id),
                    name: Some(name),
                },
            )
        })
        .collect();
    let skills = fbb.create_vector(&skills);
    let techniques = civ_sim::frames::knowledge::technique_infos(&mut fbb, &content.catalog);
    let ideologies = civ_sim::frames::word::ideology_infos(&mut fbb, &content.catalog);
    let diseases = civ_sim::frames::sickness::disease_infos(&mut fbb, &content.catalog);
    let starts = civ_sim::frames::founding::start_infos(&mut fbb, content);
    let cultures = civ_sim::frames::founding::culture_infos(&mut fbb, content);
    let regimes: Vec<_> = content
        .catalog
        .regimes
        .iter()
        .map(|r| {
            let id = fbb.create_string(&r.id);
            let name = fbb.create_string(&r.name);
            let description = fbb.create_string(&r.description);
            let rules: Vec<_> = civ_sim::frames::wealth::regime_rules(r)
                .iter()
                .map(|s| fbb.create_string(s))
                .collect();
            let rules = fbb.create_vector(&rules);
            wire::RegimeInfo::create(
                &mut fbb,
                &wire::RegimeInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    description: Some(description),
                    is_default: r.is_default,
                    rules: Some(rules),
                },
            )
        })
        .collect();
    let regimes = fbb.create_vector(&regimes);
    let crops: Vec<_> = content
        .catalog
        .crops
        .iter()
        .map(|c| {
            let id = fbb.create_string(&c.id);
            let name = fbb.create_string(&c.name);
            wire::CropInfo::create(
                &mut fbb,
                &wire::CropInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    good: c.good as u16,
                    seed_good: c.seed_good as u16,
                },
            )
        })
        .collect();
    let crops = fbb.create_vector(&crops);
    let reasons: Vec<_> = civ_agents::Reason::ALL
        .iter()
        .map(|r| {
            let label = fbb.create_string(r.label());
            wire::ReasonInfo::create(
                &mut fbb,
                &wire::ReasonInfoArgs {
                    code: *r as u16,
                    label: Some(label),
                },
            )
        })
        .collect();
    let reasons = fbb.create_vector(&reasons);
    let band = &content.people.params.band;
    let map_sizes = fbb.create_vector(&civ_sim::MAP_SIZES);
    let multipliers = fbb.create_vector(&civ_sim::SPEED_MULTIPLIERS);
    let accelerated = fbb.create_vector(&civ_sim::ACCELERATED_MULTIPLIERS);
    let host = fbb.create_string("civ-host");
    let version = fbb.create_string(env!("CARGO_PKG_VERSION"));
    let fingerprint = fbb.create_string(&content.fingerprint_hex());
    let known = &content.people.params.knowledge;
    let founders: Vec<usize> = known.founders.iter().map(|&(t, _)| t).collect();
    let finding: Vec<_> = civ_content::reach::FINDING_PEOPLE
        .iter()
        .map(|&people| {
            let years = civ_content::reach::years_to_find_all(
                &content.catalog,
                &founders,
                known.find_scale,
                people,
            ) as f32;
            let args = wire::FindingYearsArgs { people, years };
            wire::FindingYears::create(&mut fbb, &args)
        })
        .collect();
    let finding = fbb.create_vector(&finding);
    let root = wire::Welcome::create(
        &mut fbb,
        &wire::WelcomeArgs {
            host: Some(host),
            version: Some(version),
            presets: Some(presets),
            map_sizes: Some(map_sizes),
            cell_size_m: civ_sim::CELL_SIZE_M as f32,
            content_fingerprint: Some(fingerprint),
            default_map_size: civ_sim::DEFAULT_MAP_SIZE,
            speed_1x: civ_sim::SPEED_1X,
            speed_multipliers: Some(multipliers),
            activities: Some(activities),
            reasons: Some(reasons),
            band_size_min: band.min_size,
            band_size_max: band.max_size,
            band_size_default: band.default_size,
            goods: Some(goods),
            crops: Some(crops),
            skills: Some(skills),
            regimes: Some(regimes),
            techniques: Some(techniques),
            accelerated_multipliers: Some(accelerated),
            ideologies: Some(ideologies),
            diseases: Some(diseases),
            starts: Some(starts),
            cultures: Some(cultures),
            finding: Some(finding),
        },
    );
    finish(fbb, root)
}

/// Everything a snapshot shows.
#[derive(Debug, Default)]
pub struct SnapshotParts<'a> {
    /// The current world.
    pub sim: Option<&'a Sim>,
    /// The running task.
    pub task: Option<&'a TaskView>,
    /// The recovery offer.
    pub recovery: Option<&'a RecoveryOffer>,
    /// The last failure, for the error banner.
    pub last_error: Option<&'a str>,
    /// When the current world was last autosaved, Unix milliseconds (0 = not yet).
    pub last_autosave_unix_ms: i64,
    /// How it keeps up, while its clock runs at a Detailed speed.
    pub pace: Option<PaceView>,
}

/// A snapshot but for its list of people, with everybody living as plain rows beside it. The
/// engine makes this much. The payload is made of it by whoever first needs one, off the engine's
/// thread and once for all who watch: with everybody listed, or with a sample of them for those
/// who ask for the people in their view (live-scale slice L08).
pub struct SnapshotBody {
    /// Everything of the payload but the people and the root, as it was written from the end back,
    /// eight bytes to a number.
    rest: Vec<u64>,
    /// The root's fields, each but what is told of the people.
    args: wire::SnapshotArgs<'static>,
    people: Option<PeopleRows>,
    whole: OnceLock<Vec<u8>>,
    sampled: OnceLock<Vec<u8>>,
}

impl fmt::Debug for SnapshotBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SnapshotBody")
            .field("people", &self.people.as_ref().map(|p| p.rows.len()))
            .finish_non_exhaustive()
    }
}

impl SnapshotBody {
    /// Everybody living; `None` without a world.
    pub fn people(&self) -> Option<&PeopleRows> {
        self.people.as_ref()
    }

    /// The payload with everybody listed.
    pub fn whole(&self) -> &[u8] {
        self.whole.get_or_init(|| self.listing(usize::MAX))
    }

    /// The payload with at most [`view::SAMPLE`] people listed: the same as [`Self::whole`] where
    /// no more live.
    pub fn sampled(&self) -> &[u8] {
        let many = |p: &PeopleRows| p.rows.len() > view::SAMPLE;
        if !self.people.as_ref().is_some_and(many) {
            return self.whole();
        }
        self.sampled.get_or_init(|| self.listing(view::SAMPLE))
    }

    fn listing(&self, most: usize) -> Vec<u8> {
        // A builder cannot be copied, so what it wrote is laid at the very end of another: every
        // place told in `args` is counted from the end, and so still holds.
        let mut fbb = FlatBufferBuilder::with_capacity(self.rest.len() * 8 + 1024);
        fbb.create_vector(&self.rest);
        let living = self.people.as_ref().map_or(0, |p| p.rows.len());
        let people = self
            .people
            .as_ref()
            .map(|p| view::briefs(&mut fbb, p.sampled(most)));
        let root = wire::Snapshot::create(
            &mut fbb,
            &wire::SnapshotArgs {
                people,
                living: living as u32,
                people_sampled: living > most,
                ..self.args
            },
        );
        finish(fbb, root)
    }
}

/// A snapshot, made with what `kept` holds from the world's last one.
pub fn snapshot_body(parts: &SnapshotParts<'_>, kept: &mut Kept) -> SnapshotBody {
    let mut fbb = FlatBufferBuilder::new();
    let world = parts
        .sim
        .map(|sim| civ_sim::frames::world_info(&mut fbb, sim));
    let clock = parts.sim.map(|sim| civ_sim::frames::clock(&mut fbb, sim));
    let settlements = parts
        .sim
        .map(|sim| civ_sim::frames::people::settlement_briefs_from(&mut fbb, sim, kept));
    let bands = parts
        .sim
        .map(|sim| civ_sim::frames::people::band_briefs(&mut fbb, sim));
    let chronicle_head = parts.sim.map_or(0, civ_sim::frames::people::chronicle_head);
    let fields_rev = parts.sim.map_or(0, civ_sim::frames::fields::fields_rev);
    let buildings_rev = parts
        .sim
        .map_or(0, civ_sim::frames::buildings::buildings_rev);
    let paths_rev = parts.sim.map_or(0, civ_sim::frames::paths::paths_rev);
    let page_revs = parts
        .sim
        .map_or_else(Default::default, |sim| kept.page_revs(sim));
    let firms_rev = parts.sim.map_or(0, civ_sim::frames::firms::firms_rev);
    let deposits_rev = parts.sim.map_or(0, civ_sim::frames::deposits::deposits_rev);
    let earthworks_rev = parts
        .sim
        .map_or(0, civ_sim::frames::earthworks::earthworks_rev);
    let weather_rev = parts.sim.map_or(0, civ_sim::frames::weather::weather_rev);
    let crossings_rev = parts
        .sim
        .map_or(0, civ_sim::frames::crossings::crossings_rev);
    let water_rev = parts.sim.map_or(0, civ_sim::frames::water::water_rev);
    let ways_rev = parts.sim.map_or(0, civ_sim::frames::ways::ways_rev);
    let vehicles_rev = parts.sim.map_or(0, civ_sim::frames::vehicles::vehicles_rev);
    let plans_rev = parts.sim.map_or(0, civ_sim::frames::plans::plans_rev);
    let land_rev = parts.sim.map_or(0, civ_sim::frames::land::land_rev);
    let incidents_rev = parts
        .sim
        .map_or(0, civ_sim::frames::incidents::incidents_rev);
    let task = parts.task.map(|t| {
        let name = fbb.create_string(&t.name);
        let stage = fbb.create_string(&t.stage);
        wire::Task::create(
            &mut fbb,
            &wire::TaskArgs {
                name: Some(name),
                stage: Some(stage),
                fraction: t.fraction,
                cancellable: t.cancellable,
            },
        )
    });
    let recovery = parts.recovery.map(|r| {
        let reason = fbb.create_string(&r.reason);
        let save_file = fbb.create_string(&r.file);
        let save_label = fbb.create_string(&r.label);
        let world_name = fbb.create_string(&r.world_name);
        wire::Recovery::create(
            &mut fbb,
            &wire::RecoveryArgs {
                reason: Some(reason),
                save_file: Some(save_file),
                save_label: Some(save_label),
                sim_minute: r.sim_minute,
                world_name: Some(world_name),
            },
        )
    });
    let last_error = parts.last_error.map(|e| fbb.create_string(e));
    let pace = parts.pace.map(|p| {
        let words = fbb.create_string(p.keeping.word());
        wire::Pace::create(
            &mut fbb,
            &wire::PaceArgs {
                achieved_speed: p.achieved_speed.unwrap_or(0.0) as f32,
                owed_seconds: p.owed.as_secs_f32(),
                words: Some(words),
            },
        )
    });
    // Filled up to eight bytes, by which every part of a payload is aligned at most.
    fbb.push(0u64);
    let rest = fbb
        .unfinished_data()
        .chunks_exact(8)
        .map(|b| u64::from_le_bytes(b.try_into().expect("eight bytes")))
        .collect();
    SnapshotBody {
        rest,
        args: wire::SnapshotArgs {
            world,
            clock,
            task,
            recovery,
            last_error,
            last_autosave_unix_ms: parts.last_autosave_unix_ms,
            settlements,
            chronicle_head,
            fields_rev,
            buildings_rev,
            paths_rev,
            markets_rev: page_revs.markets,
            firms_rev,
            wealth_rev: page_revs.wealth,
            knowledge_rev: page_revs.knowledge,
            deposits_rev,
            earthworks_rev,
            weather_rev,
            crossings_rev,
            water_rev,
            incidents_rev,
            bands,
            ways_rev,
            vehicles_rev,
            plans_rev,
            land_rev,
            pace,
            // Told when the people are listed.
            people: None,
            living: 0,
            people_sampled: false,
        },
        people: parts.sim.map(|sim| kept.people(sim)),
        whole: OnceLock::new(),
        sampled: OnceLock::new(),
    }
}

/// An `Events` payload.
pub fn events_payload(events: &[EventRecord]) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let items: Vec<_> = events
        .iter()
        .map(|e| {
            let text = fbb.create_string(&e.text);
            wire::Event::create(
                &mut fbb,
                &wire::EventArgs {
                    id: e.id,
                    sim_minute: e.sim_minute,
                    unix_ms: e.unix_ms,
                    kind: e.kind,
                    text: Some(text),
                },
            )
        })
        .collect();
    let items = fbb.create_vector(&items);
    let root = wire::Events::create(
        &mut fbb,
        &wire::EventsArgs {
            events: Some(items),
            viewers: None,
        },
    );
    finish(fbb, root)
}

/// An `ErrorInfo` payload.
pub fn error_payload(code: wire::ErrorCode, message: &str) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let message = fbb.create_string(message);
    let root = wire::ErrorInfo::create(
        &mut fbb,
        &wire::ErrorInfoArgs {
            code,
            message: Some(message),
        },
    );
    finish(fbb, root)
}

fn response<T>(
    mut fbb: FlatBufferBuilder<'_>,
    body_type: wire::ResponseBody,
    body: WIPOffset<T>,
) -> Vec<u8> {
    let root = wire::Response::create(
        &mut fbb,
        &wire::ResponseArgs {
            body_type,
            body: Some(body.as_union_value()),
        },
    );
    finish(fbb, root)
}

/// A `Response` acknowledging a command.
pub fn ack_response(message: &str) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let message = fbb.create_string(message);
    let ack = wire::Ack::create(
        &mut fbb,
        &wire::AckArgs {
            message: Some(message),
        },
    );
    response(fbb, wire::ResponseBody::Ack, ack)
}

/// One connection to the observer socket, as `Viewers` lists it (wire 1.110, ADR-0039 §6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerEntry {
    /// The connection's id, from 1.
    pub id: u64,
    /// The client's name from its hello.
    pub name: String,
    /// Connects from a loopback address.
    pub local: bool,
}

fn viewer_role(driver: bool) -> wire::ViewerRole {
    if driver {
        wire::ViewerRole::Driver
    } else {
        wire::ViewerRole::Spectator
    }
}

/// The `Events` payload telling connection `you` who watches and who drives, with no events:
/// `driver` is 0 when nobody does (wire 1.110, ADR-0039 §6).
pub fn viewers_payload(you: u64, driver: u64, viewers: &[ViewerEntry]) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let list: Vec<_> = viewers
        .iter()
        .map(|v| {
            let name = fbb.create_string(&v.name);
            wire::ViewerInfo::create(
                &mut fbb,
                &wire::ViewerInfoArgs {
                    id: v.id,
                    name: Some(name),
                    local: v.local,
                    role: viewer_role(v.id == driver),
                },
            )
        })
        .collect();
    let list = fbb.create_vector(&list);
    let body = wire::Viewers::create(
        &mut fbb,
        &wire::ViewersArgs {
            you,
            role: viewer_role(you == driver && driver != 0),
            driver,
            viewers: Some(list),
        },
    );
    let events = fbb.create_vector::<flatbuffers::WIPOffset<wire::Event>>(&[]);
    let root = wire::Events::create(
        &mut fbb,
        &wire::EventsArgs {
            events: Some(events),
            viewers: Some(body),
        },
    );
    finish(fbb, root)
}

/// A `Response` listing saves.
pub fn save_list_response(entries: &[SaveEntry]) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let items: Vec<_> = entries
        .iter()
        .map(|s| {
            let file = fbb.create_string(&s.file);
            let world_name = fbb.create_string(&s.world_name);
            let label = fbb.create_string(&s.label);
            let kind = fbb.create_string(&s.kind);
            let note = fbb.create_string(&s.note);
            let world_id = fbb.create_string(&s.world_id);
            let parent_folder = s.left.as_ref().map(|l| fbb.create_string(&l.parent_folder));
            let scenario_mark = s.scenario_mark.map(|m| fbb.create_string(m));
            wire::SaveEntry::create(
                &mut fbb,
                &wire::SaveEntryArgs {
                    file: Some(file),
                    world_name: Some(world_name),
                    label: Some(label),
                    kind: Some(kind),
                    generation: s.generation,
                    created_unix_ms: s.created_unix_ms,
                    sim_minute: s.sim_minute,
                    size_bytes: s.size_bytes,
                    compatible: s.compatible,
                    content_changed: s.content_changed,
                    note: Some(note),
                    world_id: Some(world_id),
                    branch: s.branch,
                    parent_folder,
                    from_generation: s.left.as_ref().map_or(0, |l| l.from_generation),
                    from_sim_minute: s.left.as_ref().map_or(0, |l| l.from_sim_minute),
                    scenario_mark,
                },
            )
        })
        .collect();
    let items = fbb.create_vector(&items);
    let list = wire::SaveList::create(&mut fbb, &wire::SaveListArgs { saves: Some(items) });
    response(fbb, wire::ResponseBody::SaveList, list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_clock_command(paused: bool, speed: f32) -> Vec<u8> {
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::SetClock::create(&mut fbb, &wire::SetClockArgs { paused, speed });
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::SetClock,
                body: Some(body.as_union_value()),
            },
        );
        finish(fbb, root)
    }

    fn load_command(file: &str) -> Vec<u8> {
        let mut fbb = FlatBufferBuilder::new();
        let file = fbb.create_string(file);
        let body = wire::LoadWorld::create(&mut fbb, &wire::LoadWorldArgs { file: Some(file) });
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::LoadWorld,
                body: Some(body.as_union_value()),
            },
        );
        finish(fbb, root)
    }

    #[test]
    fn commands_decode_into_requests() {
        assert_eq!(
            decode_request(FrameKind::Command, &set_clock_command(false, 288.0)),
            Ok(Request::SetClock {
                paused: false,
                speed: 288.0
            })
        );
        assert_eq!(
            decode_request(
                FrameKind::Command,
                &load_command("w-1/g0000000001-manual.tcesave")
            ),
            Ok(Request::LoadWorld {
                file: "w-1/g0000000001-manual.tcesave".to_owned()
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let at = wire::Vec2::new(120.5, 64.0);
        let body = wire::SpawnFamily::create(
            &mut fbb,
            &wire::SpawnFamilyArgs {
                at: Some(&at),
                families: 0,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::SpawnFamily,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::SpawnFamily {
                at: (120.5, 64.0),
                families: 1
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::RunUntil::create(
            &mut fbb,
            &wire::RunUntilArgs {
                minute: 525_600,
                skip: true,
                stop_on: 5,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::RunUntil,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::RunUntil {
                minute: 525_600,
                skip: true,
                stop_on: 5,
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::Whisper::create(
            &mut fbb,
            &wire::WhisperArgs {
                person: 12,
                claim: 3,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::Whisper,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::Whisper {
                person: 12,
                claim: 3
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::TellOfIdeology::create(
            &mut fbb,
            &wire::TellOfIdeologyArgs {
                person: 12,
                ideology: 1,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::TellOfIdeology,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::TellOfIdeology {
                person: 12,
                ideology: 1
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let at = wire::Vec2::new(40.0, 50.0);
        let body = wire::SendAgitator::create(
            &mut fbb,
            &wire::SendAgitatorArgs {
                at: Some(&at),
                ideology: 2,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::SendAgitator,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::SendAgitator {
                at: (40.0, 50.0),
                ideology: 2
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::SendWave::create(
            &mut fbb,
            &wire::SendWaveArgs {
                at: Some(&at),
                households: 12,
                days: 3,
                months: 6,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::SendWave,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::SendWave {
                at: (40.0, 50.0),
                households: 12,
                days: 3,
                months: 6
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::Plague::create(
            &mut fbb,
            &wire::PlagueArgs {
                person: 9,
                disease: 1,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::Plague,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::Plague {
                person: 9,
                disease: 1
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::Drought::create(
            &mut fbb,
            &wire::DroughtArgs {
                months: 9,
                depth: 1.5,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::Drought,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::Drought {
                months: 9,
                depth: 1.5
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::ForceClimate::create(
            &mut fbb,
            &wire::ForceClimateArgs {
                offset_c: 2.0,
                wet_factor: 0.8,
                ramp_years: 10,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::ForceClimate,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::ForceClimate {
                offset_c: 2.0,
                wet_factor: 0.8,
                ramp_years: 10,
            })
        );
        for (thousandths, pace) in [(10_000, Pace::new(10_000)), (100_001, None), (99, None)] {
            let mut fbb = FlatBufferBuilder::new();
            let args = wire::SetFindingPaceArgs { thousandths };
            let body = wire::SetFindingPace::create(&mut fbb, &args);
            let root = wire::Command::create(
                &mut fbb,
                &wire::CommandArgs {
                    body_type: wire::CommandBody::SetFindingPace,
                    body: Some(body.as_union_value()),
                },
            );
            let decoded = decode_request(FrameKind::Command, &finish(fbb, root));
            match pace {
                Some(pace) => assert_eq!(decoded, Ok(Request::SetFindingPace(pace))),
                None => assert!(decoded.is_err(), "{thousandths}"),
            }
        }
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::Shake::create(
            &mut fbb,
            &wire::ShakeArgs {
                strength: 0.25,
                settlement: 7,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::Shake,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::Shake {
                strength: 0.25,
                settlement: 7
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let pins = fbb.create_vector(&[3u64, 5]);
        let body = wire::SetResolution::create(
            &mut fbb,
            &wire::SetResolutionArgs {
                by_focus: true,
                focus: 7,
                pins: Some(pins),
                follow_person: 9,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::SetResolution,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::SetResolution {
                by_focus: true,
                focus: 7,
                pins: vec![3, 5],
                follow: 9,
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::RemoveDeposit::create(&mut fbb, &wire::RemoveDepositArgs { deposit: 41 });
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::RemoveDeposit,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::RemoveDeposit { deposit: 41 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::SetFire::create(&mut fbb, &wire::SetFireArgs { building: 77 });
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::SetFire,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::SetFire { building: 77 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::Bless::create(
            &mut fbb,
            &wire::BlessArgs {
                person: 12,
                curse: true,
                days: 365,
                share: 0.25,
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::Bless,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::Bless {
                person: 12,
                curse: true,
                days: 365,
                share: 0.25
            })
        );
    }

    #[test]
    fn workshop_queries_decode_into_requests() {
        let query = |body_type, body: Option<_>| {
            let mut fbb = FlatBufferBuilder::new();
            let body = body.map(|id| {
                wire::GetFirm::create(&mut fbb, &wire::GetFirmArgs { id }).as_union_value()
            });
            let body = body.or_else(|| {
                Some(wire::GetFirms::create(&mut fbb, &wire::GetFirmsArgs {}).as_union_value())
            });
            let root = wire::Query::create(&mut fbb, &wire::QueryArgs { body_type, body });
            finish(fbb, root)
        };
        assert_eq!(
            decode_request(FrameKind::Query, &query(wire::QueryBody::GetFirms, None)),
            Ok(Request::GetFirms)
        );
        assert_eq!(
            decode_request(FrameKind::Query, &query(wire::QueryBody::GetFirm, Some(42))),
            Ok(Request::GetFirm { id: 42 })
        );
    }

    #[test]
    fn incident_queries_decode_into_requests() {
        let mut fbb = FlatBufferBuilder::new();
        let key = wire::IncidentKey::new(14_400, 2, 7);
        let body = wire::GetIncidents::create(
            &mut fbb,
            &wire::GetIncidentsArgs {
                settlement: 9,
                kind: 2,
                before: Some(&key),
                limit: 25,
            },
        );
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetIncidents,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetIncidents {
                settlement: 9,
                kind: 2,
                before: Some((14_400, 2, 7)),
                limit: 25,
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetIncidents::create(&mut fbb, &wire::GetIncidentsArgs::default());
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetIncidents,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetIncidents {
                settlement: 0,
                kind: 0,
                before: None,
                limit: 0,
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetIncident::create(&mut fbb, &wire::GetIncidentArgs { kind: 1, id: 3 });
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetIncident,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetIncident { kind: 1, id: 3 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetOutbreak::create(&mut fbb, &wire::GetOutbreakArgs { id: 2, limit: 10 });
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetOutbreak,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetOutbreak { id: 2, limit: 10 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetConflagration::create(&mut fbb, &wire::GetConflagrationArgs { id: 4 });
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetConflagration,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetConflagration { id: 4 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetStorm::create(&mut fbb, &wire::GetStormArgs { id: 5 });
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetStorm,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetStorm { id: 5 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetQuake::create(&mut fbb, &wire::GetQuakeArgs { id: 3 });
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetQuake,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetQuake { id: 3 })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetFacts::create(
            &mut fbb,
            &wire::GetFactsArgs {
                subject: wire::FactSubject::Firm,
                id: 9,
            },
        );
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetFacts,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetFacts {
                subject: wire::FactSubject::Firm,
                id: 9
            })
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetProgress::create(&mut fbb, &wire::GetProgressArgs {});
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetProgress,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetProgress)
        );
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetCoverage::create(
            &mut fbb,
            &wire::GetCoverageArgs {
                settlement: 7,
                lens: 1,
            },
        );
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetCoverage,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetCoverage {
                settlement: 7,
                lens: 1
            })
        );
    }

    #[test]
    fn the_wealth_query_and_a_regime_choice_decode() {
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::GetWealth::create(&mut fbb, &wire::GetWealthArgs {});
        let root = wire::Query::create(
            &mut fbb,
            &wire::QueryArgs {
                body_type: wire::QueryBody::GetWealth,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Query, &finish(fbb, root)),
            Ok(Request::GetWealth)
        );
        let mut fbb = FlatBufferBuilder::new();
        let regime_id = fbb.create_string("core:regime/village");
        let body = wire::NewWorld::create(
            &mut fbb,
            &wire::NewWorldArgs {
                seed: 7,
                regime_id: Some(regime_id),
                ..Default::default()
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::NewWorld,
                body: Some(body.as_union_value()),
            },
        );
        match decode_request(FrameKind::Command, &finish(fbb, root)) {
            Ok(Request::NewWorld(w, _)) => {
                assert_eq!((w.seed, w.regime_id.as_str()), (7, "core:regime/village"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_start_and_cultures_decode_and_the_welcome_offers_them() {
        // The command (wire 1.123): the start and a culture per group go to the kernel as sent.
        let mut fbb = FlatBufferBuilder::new();
        let start_id = fbb.create_string("core:start/kilns_and_copper");
        let none = fbb.create_string("");
        let culture = fbb.create_string("core:culture/households_first");
        let cultures = fbb.create_vector(&[none, culture]);
        let neighbours = fbb.create_vector(&[30u32]);
        let body = wire::NewWorld::create(
            &mut fbb,
            &wire::NewWorldArgs {
                seed: 3,
                neighbours: Some(neighbours),
                start_id: Some(start_id),
                cultures: Some(cultures),
                ..Default::default()
            },
        );
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::NewWorld,
                body: Some(body.as_union_value()),
            },
        );
        match decode_request(FrameKind::Command, &finish(fbb, root)) {
            Ok(Request::NewWorld(w, _)) => {
                assert_eq!(w.start_id, "core:start/kilns_and_copper");
                assert_eq!(w.cultures, ["", "core:culture/households_first"]);
            }
            other => panic!("{other:?}"),
        }
        // A command from an older observer names neither: a world as before.
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::NewWorld::create(&mut fbb, &wire::NewWorldArgs::default());
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::NewWorld,
                body: Some(body.as_union_value()),
            },
        );
        match decode_request(FrameKind::Command, &finish(fbb, root)) {
            Ok(Request::NewWorld(w, _)) => {
                assert!(w.start_id.is_empty() && w.cultures.is_empty(), "{w:?}");
            }
            other => panic!("{other:?}"),
        }

        // The welcome offers the content's starts and cultures, with what each adds or shifts.
        let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let payload = welcome_payload(&content);
        let welcome = flatbuffers::root::<wire::Welcome>(&payload).expect("decodes");
        let starts = welcome.starts().expect("starts");
        assert_eq!(starts.len(), content.starts.len());
        let start = starts.get(0);
        assert_eq!(start.id(), Some("core:start/kilns_and_copper"));
        assert_eq!(start.name(), Some("Kilns and copper"));
        let techniques = welcome.techniques().expect("techniques");
        let names: Vec<_> = start
            .techniques()
            .expect("its techniques")
            .iter()
            .map(|t| techniques.get(usize::from(t)).name().unwrap_or_default())
            .collect();
        assert_eq!(
            names,
            [
                "Firing brick and tile",
                "Burning charcoal",
                "Smelting copper",
                "Jointed timber framing"
            ]
        );
        let adds: Vec<_> = start.adds().expect("adds").iter().collect();
        assert_eq!(adds[2], "One founder in ten also knows smelting copper");
        assert_eq!(
            adds[4],
            "Those who know its smithing work bring smithing at 0.20 to 0.60"
        );
        // A labelled scenario says so (wire 1.128), and how many bands it is meant for; a start that
        // is knowledge alone says neither.
        assert!(start.scenario_mark().is_none() && start.bands() == 0);
        let town = starts
            .iter()
            .find(|s| s.id() == Some("later:start/mill_town"));
        let town = town.expect("the mill town");
        assert_eq!(town.scenario_mark(), Some(civ_sim::SCENARIO_MARK));
        assert_eq!(town.bands(), 3);
        let cultures = welcome.cultures().expect("cultures");
        assert_eq!(cultures.len(), content.cultures.len());
        let culture = cultures.get(0);
        assert_eq!(culture.id(), Some("core:culture/households_first"));
        assert_eq!(culture.name(), Some("Households first"));
        let shifts: Vec<_> = culture.shifts().expect("shifts").iter().collect();
        assert_eq!(shifts.len(), 3, "{shifts:?}");
        assert!(
            shifts[0].contains("dearer") && shifts[0].contains("+0.40"),
            "{shifts:?}"
        );
        assert!(
            shifts[1].contains("“the gathering binds” less"),
            "{shifts:?}"
        );
        assert!(
            shifts[2].starts_with("One founder in four with no parents among them brings")
                && shifts[2].ends_with("against one founder in ten as the content draws founders"),
            "{shifts:?}"
        );
    }

    #[test]
    fn junk_and_wrong_kinds_are_refused() {
        assert!(decode_request(FrameKind::Command, &[0, 1, 2, 3]).is_err());
        assert!(decode_request(FrameKind::Snapshot, &[]).is_err());
        let mut fbb = FlatBufferBuilder::new();
        let root = wire::Command::create(&mut fbb, &wire::CommandArgs::default());
        let empty = finish(fbb, root);
        assert!(decode_request(FrameKind::Command, &empty).is_err());
    }

    #[test]
    fn frames_carry_the_schema_and_count_per_kind() {
        let mut seq = Sequencer::new(4);
        let a = frame(&mut seq, FrameKind::Snapshot, 0, 10, &[1, 2]).expect("encodes");
        let b = frame(&mut seq, FrameKind::Snapshot, 0, 11, &[3]).expect("encodes");
        let c = frame(&mut seq, FrameKind::Events, 0, 11, &[]).expect("encodes");
        let limits = commons_wire::Limits::default();
        let a = commons_wire::decode(&a, &limits).expect("decodes");
        let b = commons_wire::decode(&b, &limits).expect("decodes");
        let c = commons_wire::decode(&c, &limits).expect("decodes");
        assert_eq!(a.header.meta.schema, WIRE_SCHEMA);
        assert_eq!(a.header.meta.epoch, 4);
        assert_eq!((a.header.meta.sequence, b.header.meta.sequence), (0, 1));
        assert_eq!(c.header.meta.sequence, 0);
        // Responses must answer a request.
        assert!(frame(&mut seq, FrameKind::Response, 0, 0, &[]).is_err());
    }

    #[test]
    fn the_people_of_a_view_are_asked_for_with_or_without_a_rectangle() {
        let ask = |from: Option<&wire::Vec2>, to: Option<&wire::Vec2>, ids: Option<&[u64]>| {
            let mut fbb = FlatBufferBuilder::new();
            let ids = ids.map(|ids| fbb.create_vector(ids));
            let body = wire::GetPeople::create(
                &mut fbb,
                &wire::GetPeopleArgs {
                    from,
                    to,
                    ids,
                    households: ids,
                    limit: 9,
                },
            );
            let root = wire::Query::create(
                &mut fbb,
                &wire::QueryArgs {
                    body_type: wire::QueryBody::GetPeople,
                    body: Some(body.as_union_value()),
                },
            );
            decode_request(FrameKind::Query, &finish(fbb, root)).expect("decodes")
        };
        let (from, to) = (wire::Vec2::new(1.0, 2.0), wire::Vec2::new(3.0, 4.0));
        let whole = Request::GetPeople(PeopleQuery {
            view: Some(Rect {
                from: (1.0, 2.0),
                to: (3.0, 4.0),
            }),
            ids: vec![7, 8],
            households: vec![7, 8],
            limit: 9,
        });
        assert_eq!(ask(Some(&from), Some(&to), Some(&[7, 8])), whole);
        assert!(whole.only_reads() && !whole.changes_the_world());
        let none = Request::GetPeople(PeopleQuery {
            limit: 9,
            ..PeopleQuery::default()
        });
        assert_eq!(ask(None, None, None), none);
        assert_eq!(ask(Some(&from), None, None), none, "half a rectangle");
    }

    /// A body with `n` people and nothing else of a world.
    fn crowded(n: u64) -> SnapshotBody {
        let mut body = snapshot_body(&SnapshotParts::default(), &mut Kept::default());
        let row = |id| view::PersonRow {
            id,
            at: (id as f32, 1.0),
            activity: 0,
            trip: 0,
            trip_rev: 0,
            sex: wire::Sex::Male,
            age_years: 30.0,
            household: id,
            asleep: false,
            block_until_minute: 0,
        };
        body.people = Some(PeopleRows {
            minute: 5,
            world_id: "ab".to_owned(),
            rows: (1..=n).map(row).collect(),
        });
        body
    }

    #[test]
    fn the_list_is_cut_to_a_sample_only_where_many_live_and_only_when_asked() {
        let told = |payload: &[u8]| {
            let s = flatbuffers::root::<wire::Snapshot>(payload).expect("decodes");
            let ids: Vec<u64> = s.people().iter().flatten().map(|p| p.id()).collect();
            (ids, s.living(), s.people_sampled())
        };
        let most = view::SAMPLE as u64;
        let few = crowded(most);
        let everybody: Vec<u64> = (1..=most).collect();
        assert_eq!(told(few.whole()), (everybody, most as u32, false));
        assert_eq!(few.sampled(), few.whole(), "nobody to leave out");
        let many = crowded(most + 1);
        let (ids, living, sampled) = told(many.whole());
        assert_eq!((ids.len() as u64, living), (most + 1, most as u32 + 1));
        assert!(!sampled, "whoever does not ask is told of everybody");
        let (ids, living, sampled) = told(many.sampled());
        assert_eq!((ids.len() as u64, living), (most, most as u32 + 1));
        assert!(sampled);
        assert!(ids.is_sorted_by(|a, b| a < b));
        // What a connection sends: the cut list only where it has asked for a view.
        let out = crate::engine::SnapshotOut {
            epoch: 1,
            sim_time: 5,
            body: many,
        };
        assert_eq!(told(out.payload(false)).0.len() as u64, most + 1);
        assert_eq!(told(out.payload(true)).0.len() as u64, most);
    }

    #[test]
    fn a_snapshot_says_how_the_world_keeps_up_only_when_told() {
        let said = |pace: Option<PaceView>| {
            let parts = SnapshotParts {
                pace,
                ..SnapshotParts::default()
            };
            let body = snapshot_body(&parts, &mut Kept::default());
            flatbuffers::root::<wire::Snapshot>(body.whole())
                .expect("decodes")
                .pace()
                .map(|p| {
                    let words = p.words().unwrap_or_default().to_owned();
                    (p.achieved_speed(), p.owed_seconds(), words)
                })
        };
        assert_eq!(said(None), None);
        let slow = PaceView {
            achieved_speed: Some(38.5),
            owed: Duration::from_millis(12_500),
            keeping: Keeping::Behind,
        };
        assert_eq!(said(Some(slow)), Some((38.5, 12.5, "behind".to_owned())));
        // Not known yet: 0.
        let begun = PaceView {
            achieved_speed: None,
            owed: Duration::ZERO,
            keeping: Keeping::Pace,
        };
        assert_eq!(
            said(Some(begun)),
            Some((0.0, 0.0, "keeping pace".to_owned()))
        );
    }

    #[test]
    fn a_hand_over_decodes_and_the_viewers_encode() {
        let mut fbb = FlatBufferBuilder::new();
        let body = wire::HandOver::create(&mut fbb, &wire::HandOverArgs { to: 3 });
        let root = wire::Command::create(
            &mut fbb,
            &wire::CommandArgs {
                body_type: wire::CommandBody::HandOver,
                body: Some(body.as_union_value()),
            },
        );
        assert_eq!(
            decode_request(FrameKind::Command, &finish(fbb, root)),
            Ok(Request::HandOver { to: 3 })
        );

        let entries = [
            ViewerEntry {
                id: 1,
                name: "Ada".to_owned(),
                local: true,
            },
            ViewerEntry {
                id: 2,
                name: "tce-web".to_owned(),
                local: false,
            },
        ];
        let bytes = viewers_payload(2, 1, &entries);
        let events = flatbuffers::root::<wire::Events>(&bytes).expect("decodes");
        assert_eq!(events.events().map(|e| e.len()), Some(0));
        let v = events.viewers().expect("viewers");
        assert_eq!(
            (v.you(), v.role(), v.driver()),
            (2, wire::ViewerRole::Spectator, 1)
        );
        let listed: Vec<_> = v
            .viewers()
            .iter()
            .flatten()
            .map(|c| {
                (
                    c.id(),
                    c.name().unwrap_or_default().to_owned(),
                    c.local(),
                    c.role(),
                )
            })
            .collect();
        assert_eq!(
            listed,
            vec![
                (1, "Ada".to_owned(), true, wire::ViewerRole::Driver),
                (2, "tce-web".to_owned(), false, wire::ViewerRole::Spectator),
            ]
        );
        let nobody = viewers_payload(2, 0, &entries);
        let v = flatbuffers::root::<wire::Events>(&nobody)
            .expect("decodes")
            .viewers()
            .expect("viewers");
        assert_eq!((v.role(), v.driver()), (wire::ViewerRole::Spectator, 0));
    }
}
