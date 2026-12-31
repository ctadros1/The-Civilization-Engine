//! The engine thread: owns the current world and applies requests to it one at a time (the kernel
//! owns truth, plan §1).
//!
//! - While unpaused, the clock follows real time at the chosen speed. At a Detailed speed the
//!   account of [`crate::pace`] says how much the world is owed and may live now, so a stalled host
//!   makes up for it gently or drops it and counts it, and never leaps.
//! - The world is lived in slices of at most four fifths of a tick, stopped between any two pieces
//!   of work, and every message waiting is answered between two slices. The world may stand part
//!   way through a minute there: it is read and shown so, but saved, replaced and changed by the
//!   observer only once that minute is over (at an Accelerated speed, the day).
//! - A snapshot is made as the world's own facts and one plain row for each person. Its payloads
//!   and the people of a viewer's rectangle are made of those by the connections, off this thread
//!   ([`SnapshotOut`]), so another viewer costs the engine nothing.
//! - Connections say when they come and go ([`Channels::watch`]). While nobody watches, no snapshot
//!   is made, but for an Accelerated world's midnights; whoever comes is shown the present, or part
//!   way through an Accelerated day its last midnight.
//! - World generation and loading run on worker threads and report back, so the engine stays
//!   responsive and generation can be cancelled.
//! - Autosave (plan §3.5): every in-game month or 5 real minutes, whichever comes first, while
//!   the world has changed; also before a world is replaced and at shutdown. The newest few
//!   autosaves are kept.
//! - A panic is contained: a crash snapshot is attempted for diagnosis, the world is dropped (its
//!   state can no longer be trusted), and the last good save is offered for recovery.

use std::collections::VecDeque;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use civ_core::SimTime;

use civ_agents::knowledge::Pace as FindingPace;
use civ_content::ContentRegistry;
use civ_schema::{SAVE_EXTENSION, wire};
use civ_sim::frames::kept::Kept;
use civ_sim::frames::view::{self, PeopleQuery};
use civ_sim::{Advance, Mode, NewWorld, Sim, SimError, frames, persist};
use civ_world::GenError;
use commons_persist::{SaveDir, SaveKind};
use tokio::sync::{broadcast, oneshot, watch};

use crate::pace::Pace;
use crate::protocol::{
    self, EventRecord, PaceView, RecoveryOffer, Request, SnapshotBody, SnapshotParts, TaskView,
};
use crate::session::{self, PathError, SessionMarker};

/// Longest stretch of real time counted at once towards the next day at an Accelerated speed. At
/// the Detailed speeds [`Pace`] keeps account.
pub const MAX_STEP: Duration = Duration::from_millis(250);
/// Least time between snapshots while only the clock is changing.
pub const SNAPSHOT_INTERVAL: Duration = Duration::from_millis(100);
/// Least time between progress reports from a worker.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
/// Events kept for observers that connect later.
const HISTORY: usize = 200;
/// Share of a tick the world is lived for before the messages waiting are answered: 40 ms of the
/// 50. A single piece of work is not cut, so a midnight's day of a large world takes longer.
pub const LIVING_SHARE: f64 = 0.8;
/// Longest run ahead asked for at once, simulated minutes (a hundred years).
const MAX_RUN_AHEAD_MINUTES: i64 = 100 * civ_core::time::MINUTES_PER_YEAR;

/// How the engine runs.
#[derive(Clone, Debug)]
pub struct EngineConfig {
    /// The loaded content.
    pub content: Arc<ContentRegistry>,
    /// Where worlds' save directories live.
    pub saves_root: PathBuf,
    /// Real time between autosaves of a changing world.
    pub autosave_interval: Duration,
    /// Autosaves kept per world.
    pub keep_autosaves: usize,
    /// How often the clock is advanced.
    pub tick: Duration,
    /// How notables choose their moves in every world this session installs (ADR-0039 §3).
    pub deliberator: crate::deliberator::DeliberatorSetting,
}

impl EngineConfig {
    /// The plan's defaults: autosave every 5 real minutes, keep 5, tick at 20 Hz.
    pub fn new(content: Arc<ContentRegistry>, saves_root: PathBuf) -> Self {
        EngineConfig {
            content,
            saves_root,
            autosave_interval: Duration::from_secs(5 * 60),
            keep_autosaves: 5,
            tick: Duration::from_millis(50),
            deliberator: crate::deliberator::DeliberatorSetting::Rule,
        }
    }
}

/// The engine's answer to a request.
#[derive(Debug)]
pub enum Reply {
    /// A finished `Response` payload.
    Response(Vec<u8>),
    /// The request failed.
    Error(wire::ErrorCode, String),
}

/// A message to the engine thread.
#[derive(Debug)]
pub enum Msg {
    /// A request and where to send the answer.
    Request(Request, oneshot::Sender<Reply>),
    /// A worker reporting progress or its result.
    Worker(WorkerReport),
    /// Somebody came to watch; answered once the latest snapshot is one they may be shown. Sent by
    /// [`Channels::watch`].
    Came(oneshot::Sender<()>),
    /// Somebody who watched has gone.
    Gone,
    /// Stop: autosave if needed, remove the session marker and exit.
    Shutdown,
}

/// What a worker thread reports.
#[derive(Debug)]
pub enum WorkerReport {
    /// Progress of a running task.
    Progress {
        /// Task id.
        task: u64,
        /// What it is doing.
        stage: String,
        /// Completion, 0–1.
        fraction: f32,
    },
    /// The task finished.
    Done {
        /// Task id.
        task: u64,
        /// How it ended.
        outcome: Box<Outcome>,
    },
}

/// How a task ended.
#[derive(Debug)]
pub enum Outcome {
    /// World generation finished or failed.
    Created(Result<Sim, String>),
    /// Loading finished or failed.
    Loaded {
        /// The save, relative to the saves root.
        file: String,
        /// The world, or why it was refused.
        result: Result<Sim, String>,
    },
    /// The task was cancelled.
    Cancelled,
}

/// The latest snapshot, ready to be framed.
#[derive(Debug)]
pub struct SnapshotOut {
    /// World epoch (ADR-0001): increments whenever the world is replaced.
    pub epoch: u32,
    /// Simulation time, minutes.
    pub sim_time: i64,
    /// What it tells, its payload yet to be made.
    pub body: SnapshotBody,
}

impl SnapshotOut {
    /// The `Snapshot` payload for one who watches. Its list of people is cut to a sample, where
    /// many live, only for whoever asks for the people in their view.
    pub fn payload(&self, asks_for_views: bool) -> &[u8] {
        if asks_for_views {
            self.body.sampled()
        } else {
            self.body.whole()
        }
    }

    /// The answer to a `GetPeople`, from this snapshot's rows: of its minute and its world,
    /// whatever the engine is doing. A connection answers so without troubling the engine.
    pub fn people_in_view(&self, query: &PeopleQuery) -> Reply {
        match self.body.people() {
            None => no_world(),
            Some(rows) => match view::people_in_view(rows, self.epoch, query) {
                Ok(payload) => Reply::Response(payload),
                Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e.to_string()),
            },
        }
    }
}

/// Where the engine stands, whoever watches: the latest snapshot may be from long before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Now {
    /// World epoch, as [`SnapshotOut::epoch`].
    pub epoch: u32,
    /// Simulation time, minutes.
    pub sim_time: i64,
}

/// Events as they happen.
#[derive(Debug)]
pub struct EventsOut {
    /// World epoch when they happened.
    pub epoch: u32,
    /// Simulation time, minutes.
    pub sim_time: i64,
    /// The events.
    pub events: Vec<EventRecord>,
}

/// What observers' connections use to talk to the engine.
#[derive(Clone, Debug)]
pub struct Channels {
    /// Requests in.
    pub requests: mpsc::Sender<Msg>,
    /// The latest snapshot (replaceable delivery). It may be an old one until the engine answers
    /// [`Channels::watch`].
    pub snapshot: watch::Receiver<Arc<SnapshotOut>>,
    /// Where the engine stands.
    pub now: watch::Receiver<Now>,
    /// Events (ordered delivery); subscribe before reading `history`.
    pub events: broadcast::Sender<Arc<EventsOut>>,
    /// Recent events, for observers that connect later.
    pub history: Arc<Mutex<VecDeque<EventRecord>>>,
}

impl Channels {
    /// Tells the engine that somebody watches, until the [`Viewer`] is dropped. The receiver is
    /// answered once the latest snapshot is one a newcomer may be shown: the present, or part way
    /// through an Accelerated day its last midnight. It fails if the engine has stopped.
    pub fn watch(&self) -> (Viewer, oneshot::Receiver<()>) {
        let (shown, answered) = oneshot::channel();
        let viewer = Viewer {
            requests: self.requests.clone(),
        };
        let _ = self.requests.send(Msg::Came(shown));
        (viewer, answered)
    }
}

/// Somebody who watches. Dropped, however their connection ends, it tells the engine they are gone.
#[derive(Debug)]
pub struct Viewer {
    requests: mpsc::Sender<Msg>,
}

impl Drop for Viewer {
    fn drop(&mut self) {
        let _ = self.requests.send(Msg::Gone);
    }
}

/// A running engine thread.
#[derive(Debug)]
pub struct EngineHandle {
    /// For connections.
    pub channels: Channels,
    thread: JoinHandle<()>,
}

impl EngineHandle {
    /// Stops the engine and waits for it: the world is autosaved if it changed, and the session
    /// marker is removed.
    pub fn shutdown(self) {
        let _ = self.channels.requests.send(Msg::Shutdown);
        let _ = self.thread.join();
    }
}

/// Starts the engine thread. `previous` is the marker an unclean previous session left behind.
pub fn start(config: EngineConfig, previous: Option<SessionMarker>) -> io::Result<EngineHandle> {
    let (tx, rx) = mpsc::channel();
    let engine = Engine::new(config, tx, previous)?;
    let channels = engine.channels();
    let thread = thread::Builder::new()
        .name("engine".to_owned())
        .spawn(move || engine.run(rx))?;
    Ok(EngineHandle { channels, thread })
}

struct World {
    sim: Sim,
    dir: SaveDir,
    last_autosave: Instant,
    last_autosave_unix_ms: i64,
    /// The newest save in `dir` known to load, and since when, having been loaded whole: the world
    /// came from it, or it is an autosave loaded back before it was kept ([`World::must_prove`]).
    /// Autosaves that were not never push it out.
    proven: Option<(PathBuf, Instant)>,
    /// Whether the last autosave was refused: the world is known not to load again.
    refused: bool,
    /// A pause asked for during an Accelerated day, which stops the clock at its midnight
    /// (ADR-0011 §2).
    pause_at_midnight: bool,
    /// What the world is owed at a Detailed speed.
    pace: Pace,
    /// Real time already told to `pace` as spent living, of the time the next tick will tell.
    told: Duration,
    /// A month ended since the last autosave, which is due for it at the next rest.
    month_ended: bool,
}

/// Whether an autosave is loaded back whole before it is kept, though no fault is found in the
/// world itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Proof {
    /// It is: there will be no other of this world, and time for it.
    Always,
    /// When [`World::must_prove`] says so.
    WhenDue,
    /// It is not, for the host is being closed: a console window closed in Windows leaves it some
    /// five seconds, which a whole load may take by itself, and the save would be lost.
    NoTime,
}

impl World {
    /// Whether the next autosave must be loaded back whole before it is kept: when none here is
    /// known to load, or the one that is has come to be the oldest of the `keep` kept, unless it
    /// is so recent that it is rather kept in place of the next oldest. At Max the world is saved
    /// at every month's end, seconds apart; so the pause of a whole load comes at most once in
    /// `keep` autosaves *and* once in the time they take at one every `interval`.
    fn must_prove(&self, keep: usize, interval: Duration) -> bool {
        let (Some((proven, since)), Ok(files)) = (&self.proven, self.dir.scan()) else {
            return true;
        };
        let beside = keep.saturating_sub(1);
        // Those still kept beside the next one, the newest first.
        let mut autosaves = files.iter().filter(|g| g.kind == SaveKind::Autosave).rev();
        if autosaves.by_ref().take(beside).any(|g| g.path == *proven) {
            return false;
        }
        let apart = interval.saturating_mul(u32::try_from(beside).unwrap_or(u32::MAX));
        !files.iter().any(|g| g.path == *proven) || since.elapsed() >= apart
    }

    /// Whether the world stands where it may be saved and its mode stop: between two minutes in
    /// Detailed mode, at a midnight in Accelerated (ADR-0011 §2), and nowhere part way.
    fn at_rest(&self) -> bool {
        !self.sim.part_way()
            && (self.sim.mode() != Mode::Accelerated || self.sim.rests_at_midnight())
    }

    /// Whether it may be shown as it stands: anywhere in Detailed mode, at its midnights in
    /// Accelerated, and where its clock stopped for good.
    fn may_show(&self) -> bool {
        self.sim.mode() != Mode::Accelerated || self.at_rest() || self.sim.stuck()
    }

    /// Whether an autosave is due: the world changed, and a month ended or `interval` went by since
    /// the last. One known not to load is tried again only at the interval: each try costs a whole
    /// load.
    fn save_due(&self, interval: Duration) -> bool {
        let month = self.month_ended && !self.refused;
        self.sim.is_dirty() && (month || self.last_autosave.elapsed() >= interval)
    }

    /// Lives on to where the world may be saved: the end of a minute begun, or of an Accelerated
    /// day. A minute the clock is stuck in has no end; there it is saved as it stands.
    fn ready_to_save(&mut self) -> Result<(), SimError> {
        if self.at_rest() || self.sim.stuck() {
            return Ok(());
        }
        let lived = if self.sim.mode() == Mode::Accelerated {
            self.sim.advance_to_midnight()?
        } else {
            self.sim.settle()?
        };
        self.lived(&lived);
        Ok(())
    }

    /// Tells the account the speed chosen and whether the clock runs. It has none while the world
    /// lives by the day.
    fn sync_pace(&mut self) {
        let paced = !self.sim.lives_by_day();
        self.pace.set_speed(paced.then(|| self.sim.speed()));
        self.pace.set_paused(self.sim.paused());
    }

    /// Real time went by since it was last told here, of which some was told as spent living.
    fn pass(&mut self, real: Duration) {
        let told = std::mem::take(&mut self.told);
        self.pace.pass(real.saturating_sub(told));
    }

    /// Real time was spent living.
    fn worked(&mut self, spent: Duration) {
        self.told += spent;
        self.pace.pass_living(spent);
    }

    /// The world lived this much.
    fn lived(&mut self, lived: &Advance) {
        self.month_ended |= lived.months > 0;
        self.pace.lived(lived.minutes);
    }

    /// How it keeps up with the speed chosen: known only while its clock runs at a Detailed speed.
    fn pace_view(&self) -> Option<PaceView> {
        if self.sim.paused() || self.sim.lives_by_day() {
            return None;
        }
        Some(PaceView {
            achieved_speed: self.pace.achieved_speed(),
            owed: self.pace.owed(),
            keeping: self.pace.keeping()?,
        })
    }
}

struct Task {
    id: u64,
    view: TaskView,
    cancel: Option<Arc<AtomicBool>>,
}

/// Running ahead to a time, as fast as the machine allows (M1 slice G), or skipping there
/// (M9c slice DL, ADR-0032 §7).
struct RunAhead {
    task: u64,
    from: SimTime,
    until: SimTime,
    cancel: Arc<AtomicBool>,
    skip: Option<Skip>,
    /// Paused or not, and the speed, chosen for the clock while it ran ahead part way through a
    /// minute or a day: they take effect where it ends, at the next rest.
    then: Option<(bool, f32)>,
}

impl RunAhead {
    /// What is said of it when it ends short of its time, and when it gets there.
    fn words(&self) -> (&'static str, &'static str) {
        if self.skip.is_some() {
            ("Stopped skipping", "Skipped")
        } else {
            ("Stopped running ahead", "Ran ahead")
        }
    }
}

/// How a run ahead or a skip ends.
enum End {
    /// At its time.
    Arrived,
    /// Short of it, as the observer asked.
    Stopped,
    /// At a chronicle entry the observer marked: its words.
    Marked(String),
    /// The clock cannot go on.
    Failed(SimError),
}

/// A skip under way: what it put aside, the chronicle's head when it began, and the kinds of entry
/// that stop it.
struct Skip {
    restore: civ_sim::skip::SkipRestore,
    from_seq: u64,
    stop_on: u8,
}

enum Origin {
    Created,
    Loaded(String),
}

/// The engine's state. Lives on the engine thread.
pub struct Engine {
    config: EngineConfig,
    to_self: mpsc::Sender<Msg>,
    world: Option<World>,
    task: Option<Task>,
    run_ahead: Option<RunAhead>,
    next_task: u64,
    recovery: Option<RecoveryOffer>,
    last_error: Option<String>,
    epoch: u32,
    next_event: u64,
    marker: SessionMarker,
    snapshot_tx: watch::Sender<Arc<SnapshotOut>>,
    snapshot_rx: watch::Receiver<Arc<SnapshotOut>>,
    now_tx: watch::Sender<Now>,
    /// How many watch now.
    viewers: usize,
    events_tx: broadcast::Sender<Arc<EventsOut>>,
    history: Arc<Mutex<VecDeque<EventRecord>>>,
    changed: bool,
    urgent: bool,
    last_publish: Instant,
    /// What the current world's last snapshot leaves for its next.
    kept: Kept,
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("epoch", &self.epoch)
            .field(
                "world",
                &self.world.as_ref().map(|w| w.sim.meta().name.as_str()),
            )
            .field("task", &self.task.as_ref().map(|t| t.view.name.as_str()))
            .field("recovery", &self.recovery)
            .field("last_error", &self.last_error)
            .finish_non_exhaustive()
    }
}

/// Why a new world's start or cultures are refused (the owner's decisions of 2026-12-10, item
/// 10): one the content lacks, or more cultures than founding groups. `None` when they may be
/// used. The kernel refuses the same before any work begins; asked here, the dialog that sent
/// them hears why at once.
fn founding_refusal(content: &ContentRegistry, request: &NewWorld) -> Option<String> {
    if !request.start_id.is_empty() && content.start(&request.start_id).is_none() {
        return Some(format!(
            "{}; a world is never given other founders' knowledge in its place",
            SimError::UnknownStart(request.start_id.clone())
        ));
    }
    let groups = 1 + request.neighbours.len();
    if request.cultures.len() > groups {
        return Some(
            SimError::TooManyCultures {
                cultures: request.cultures.len(),
                groups,
            }
            .to_string(),
        );
    }
    let unknown = request
        .cultures
        .iter()
        .find(|id| !id.is_empty() && content.culture(id).is_none())?;
    Some(format!(
        "{}; a founding group is never drawn under another in its place",
        SimError::UnknownCulture(unknown.clone())
    ))
}

fn panic_message(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_owned())
}

/// What is said of a save made of a world whose clock stopped part way through a minute.
fn part_way_note(sim: &Sim) -> &'static str {
    if sim.stuck() {
        " It holds the world part way through the minute its clock stopped in."
    } else {
        ""
    }
}

fn ack(message: &str) -> Reply {
    Reply::Response(protocol::ack_response(message))
}

fn no_world() -> Reply {
    Reply::Error(
        wire::ErrorCode::NoWorld,
        "there is no world yet: create or load one".to_owned(),
    )
}

impl Engine {
    /// An engine with no world. Writes this session's marker; offers recovery when `previous`
    /// says the last session ended uncleanly.
    pub fn new(
        config: EngineConfig,
        to_self: mpsc::Sender<Msg>,
        previous: Option<SessionMarker>,
    ) -> io::Result<Engine> {
        std::fs::create_dir_all(&config.saves_root)?;
        let marker = SessionMarker::for_this_process();
        marker.write(&config.saves_root)?;
        let (snapshot_tx, snapshot_rx) = watch::channel(Arc::new(SnapshotOut {
            epoch: 0,
            sim_time: 0,
            body: protocol::snapshot_body(&SnapshotParts::default(), &mut Kept::default()),
        }));
        let (events_tx, _) = broadcast::channel(256);
        let mut engine = Engine {
            config,
            to_self,
            world: None,
            task: None,
            run_ahead: None,
            next_task: 0,
            recovery: None,
            last_error: None,
            epoch: 0,
            next_event: 0,
            marker,
            snapshot_tx,
            snapshot_rx,
            now_tx: watch::Sender::new(Now::default()),
            viewers: 0,
            events_tx,
            history: Arc::new(Mutex::new(VecDeque::new())),
            changed: false,
            urgent: true,
            last_publish: Instant::now(),
            kept: Kept::default(),
        };
        engine.event(
            wire::EventKind::Info,
            format!(
                "civ-host {} started with content {}.",
                env!("CARGO_PKG_VERSION"),
                &engine.config.content.fingerprint_hex()[..12]
            ),
        );
        if let Some(previous) = previous {
            let reason = "The last session did not shut down cleanly.";
            engine.recovery = session::find_recovery(
                &engine.config.saves_root,
                &previous,
                &engine.config.content,
                reason,
            );
            let text = match &engine.recovery {
                Some(offer) => format!(
                    "{reason} “{}” can be recovered from {}.",
                    offer.world_name, offer.file
                ),
                None => format!("{reason} There is no save to recover."),
            };
            engine.event(wire::EventKind::Warning, text);
        }
        engine.publish();
        Ok(engine)
    }

    /// The channels connections use.
    pub fn channels(&self) -> Channels {
        Channels {
            requests: self.to_self.clone(),
            snapshot: self.snapshot_rx.clone(),
            now: self.now_tx.subscribe(),
            events: self.events_tx.clone(),
            history: Arc::clone(&self.history),
        }
    }

    /// Runs until [`Msg::Shutdown`].
    pub fn run(mut self, rx: mpsc::Receiver<Msg>) {
        let mut last_tick = Instant::now();
        'running: loop {
            // While there is living to do, one slice follows another; the messages that came
            // meanwhile are all answered between them.
            let wait = if self.has_work() {
                Duration::ZERO
            } else {
                self.config.tick.saturating_sub(last_tick.elapsed())
            };
            let first = match rx.recv_timeout(wait) {
                Ok(msg) => Some(msg),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            let waiting: Vec<Msg> = first.into_iter().chain(rx.try_iter()).collect();
            for msg in waiting {
                if matches!(msg, Msg::Shutdown) {
                    break 'running;
                }
                self.guarded(|e| e.handle(msg));
            }
            let elapsed = last_tick.elapsed();
            if elapsed >= self.config.tick || self.has_work() {
                last_tick = Instant::now();
                self.guarded(|e| e.tick(elapsed));
            }
            self.publish_if_due();
        }
        self.guarded(Engine::shutdown);
        if self.viewers > 0 {
            self.publish();
        }
    }

    /// Whether the world has time to live now, without waiting for the next tick.
    fn has_work(&self) -> bool {
        self.run_ahead.is_some() || self.world.as_ref().is_some_and(|w| w.sim.unlived())
    }

    /// Runs `f`, containing any panic (plan §3.5).
    pub fn guarded(&mut self, f: impl FnOnce(&mut Engine)) {
        if let Err(panic) = catch_unwind(AssertUnwindSafe(|| f(self))) {
            self.contain_panic(&panic_message(panic.as_ref()));
        }
    }

    /// Handles one message.
    pub fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Request(request, reply) => {
                let commands = !request.only_reads();
                let answer = self.request(request);
                // A page open on what was commanded is told at once.
                if commands {
                    self.kept.renew();
                }
                let _ = reply.send(answer);
            }
            Msg::Worker(report) => self.worker(report),
            Msg::Came(shown) => {
                self.came();
                let _ = shown.send(());
            }
            Msg::Gone => self.viewers = self.viewers.saturating_sub(1),
            Msg::Shutdown => {}
        }
    }

    /// Somebody came to watch. The latest snapshot is made anew if anything changed since it, as it
    /// has if nobody watched while the world lived. Part way through an Accelerated day it cannot be
    /// (ADR-0011 §2): the last midnight's was kept for them.
    fn came(&mut self) {
        self.viewers += 1;
        let may_show = self.world.as_ref().is_none_or(World::may_show);
        if may_show && (self.changed || self.urgent) {
            self.publish();
        }
    }

    /// Finishes a minute begun before the observer changes the world, so that what they do falls
    /// between two minutes, as ever. The refusal, when that minute has no end.
    fn finish_minute(&mut self) -> Option<Reply> {
        let world = self.world.as_mut().filter(|w| w.sim.part_way())?;
        if !world.sim.stuck() {
            match world.sim.settle() {
                Ok(lived) => {
                    world.lived(&lived);
                    self.changed = true;
                    return None;
                }
                Err(e) => self.clock_stopped(&e),
            }
        }
        Some(Reply::Error(
            wire::ErrorCode::BadRequest,
            "the clock stopped part way through a minute, so the world cannot be changed; it can \
             still be saved"
                .to_owned(),
        ))
    }

    /// The clock cannot go on: it is paused, and the observer told what they can still do.
    fn clock_stopped(&mut self, why: &SimError) {
        if let Some(world) = self.world.as_mut() {
            world.sim.set_paused(true);
            world.pause_at_midnight = false;
            world.sync_pace();
        }
        self.fail(format!(
            "The clock stopped: {why}. The world can still be saved, as it stands part way through \
             that minute."
        ));
    }

    fn request(&mut self, request: Request) -> Reply {
        if request.changes_the_world()
            && let Some(refused) = self.finish_minute()
        {
            return refused;
        }
        match request {
            Request::NewWorld(new_world, pace) => self.start_new_world(new_world, pace),
            Request::SaveWorld { label } => self.save_manual(&label),
            Request::LoadWorld { file } => self.start_load(file),
            Request::SetClock { paused, speed } => self.set_clock(paused, speed),
            Request::CancelTask => self.cancel_task(),
            Request::RecoverWorld { accept } => self.recover(accept),
            Request::SpawnFamily { at, families } => self.spawn_families(at, families),
            Request::RunUntil {
                minute,
                skip,
                stop_on,
            } => self.start_run_ahead(minute, skip, stop_on),
            Request::IntroduceTechnique {
                person,
                technique,
                aware_only,
            } => self.introduce_technique(person, technique, aware_only),
            Request::PlaceDeposit {
                at,
                good,
                radius_m,
                exposed,
            } => self.place_deposit(at, &good, radius_m, exposed),
            Request::RemoveDeposit { deposit } => self.remove_deposit(deposit),
            Request::Whisper { person, claim } => self.whisper(person, claim),
            Request::TellOfIdeology { person, ideology } => self.tell_of_ideology(person, ideology),
            Request::SendAgitator { at, ideology } => self.send_agitator(at, ideology),
            Request::SendWave {
                at,
                households,
                days,
                months,
            } => self.send_wave(at, households, days, months),
            Request::Bless {
                person,
                curse,
                days,
                share,
            } => self.bless(person, curse, days, share),
            Request::Plague { person, disease } => self.plague(person, disease),
            Request::Drought { months, depth } => self.drought(months, depth),
            Request::ForceClimate {
                offset_c,
                wet_factor,
                ramp_years,
            } => self.force_climate(offset_c, wet_factor, ramp_years),
            Request::SetFindingPace(pace) => self.set_finding_pace(pace),
            Request::SetFire { building } => self.set_fire(building),
            Request::HandOver { .. } => Reply::Error(
                wire::ErrorCode::BadRequest,
                "only a connection to the observer socket can hand over the driving".to_owned(),
            ),
            Request::RaiseRiver {
                reach,
                discharge_m3s,
                days,
            } => self.raise_river(reach, discharge_m3s, days),
            Request::SendStorm {
                wind_speed_ms,
                direction_deg,
            } => self.send_storm(wind_speed_ms, direction_deg),
            Request::Shake {
                strength,
                settlement,
            } => self.shake(strength, settlement),
            Request::SetResolution {
                by_focus,
                focus,
                pins,
                follow,
            } => self.set_resolution(by_focus, focus, &pins, follow),
            Request::GetRaster(query) => match &self.world {
                None => no_world(),
                Some(w) => match frames::raster_response(
                    w.sim.map(),
                    &w.sim.land().ground,
                    w.sim.stats(),
                    &w.sim.land().flood_depths,
                    &query,
                ) {
                    Ok(payload) => Reply::Response(payload),
                    Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e.to_string()),
                },
            },
            Request::GetHydrography { tolerance_m } => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::hydrography_response(w.sim.map(), tolerance_m)),
            },
            Request::GetPeople(query) => {
                let latest = Arc::clone(&self.snapshot_rx.borrow());
                latest.people_in_view(&query)
            }
            Request::GetTrips { ids } => match &self.world {
                None => no_world(),
                Some(w) => match frames::people::trips_response(&w.sim, &ids) {
                    Ok(payload) => Reply::Response(payload),
                    Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e.to_string()),
                },
            },
            Request::GetPerson { id, decisions } => match &self.world {
                None => no_world(),
                Some(w) => match frames::people::person_response(&w.sim, id, decisions) {
                    Ok(payload) => Reply::Response(payload),
                    Err(e) => Reply::Error(wire::ErrorCode::NotFound, e.to_string()),
                },
            },
            Request::GetChronicle { after_seq, limit } => match &self.world {
                None => no_world(),
                Some(w) => {
                    Reply::Response(frames::people::chronicle_response(&w.sim, after_seq, limit))
                }
            },
            Request::GetFields => match &mut self.world {
                None => no_world(),
                // Mutable only to lend the land to the offers' read (wire 1.115); nothing changes.
                Some(w) => Reply::Response(frames::fields::fields_response(&mut w.sim)),
            },
            Request::GetBuildings => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::buildings::buildings_response(&w.sim)),
            },
            Request::GetPaths => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::paths::paths_response(&w.sim)),
            },
            Request::GetMarkets => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::markets::markets_response(&w.sim)),
            },
            Request::GetFirms => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::firms::firms_response(&w.sim)),
            },
            Request::GetFirm { id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::firms::firm_response(&w.sim, id) {
                    Ok(payload) => Reply::Response(payload),
                    Err(e) => Reply::Error(wire::ErrorCode::NotFound, e.to_string()),
                },
            },
            Request::GetWealth => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::wealth::wealth_response(&w.sim)),
            },
            Request::GetKnowledge => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::knowledge::knowledge_response(&w.sim)),
            },
            Request::GetFacts { subject, id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::facts::facts_response(&w.sim, subject, id) {
                    Ok(payload) => Reply::Response(payload),
                    Err(e) => Reply::Error(wire::ErrorCode::NotFound, e.to_string()),
                },
            },
            Request::GetProgress => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::progress::progress_response(&w.sim)),
            },
            Request::GetStanding => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::standing::standing_response(&w.sim)),
            },
            Request::GetGovernment => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::government::government_response(&w.sim)),
            },
            Request::GetOrder => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::order::order_response(&w.sim)),
            },
            Request::GetDeposits => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::deposits::deposits_response(&w.sim)),
            },
            Request::GetEarthworks => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::earthworks::earthworks_response(&w.sim)),
            },
            Request::GetCrossings => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::crossings::crossings_response(&w.sim)),
            },
            Request::GetVehicles => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::vehicles::vehicles_response(&w.sim)),
            },
            Request::GetPlans => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::plans::plans_response(&w.sim)),
            },

            Request::GetLand => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::land::land_response(&w.sim)),
            },
            Request::GetWays => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::ways::ways_response(&w.sim)),
            },
            Request::GetWater => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::water::water_response(&w.sim)),
            },
            Request::GetIncidents {
                settlement,
                kind,
                before,
                limit,
            } => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::incidents::incidents_response(
                    &w.sim,
                    civ_core::PermanentId::from_raw(settlement),
                    kind,
                    before,
                    limit as usize,
                )),
            },
            Request::GetIncident { kind, id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::incidents::incident_response(&w.sim, kind, id) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::NotFound,
                        format!("no incident of kind {kind} numbered {id}"),
                    ),
                },
            },
            Request::GetOutbreak { id, limit } => match &self.world {
                None => no_world(),
                Some(w) => match frames::incidents::outbreak_response(&w.sim, id, limit as usize) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::NotFound,
                        format!("no outbreak numbered {id}"),
                    ),
                },
            },
            Request::GetConflagration { id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::incidents::conflagration_response(&w.sim, id) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::NotFound,
                        format!("no conflagration numbered {id}"),
                    ),
                },
            },
            Request::GetFlood { id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::incidents::flood_response(&w.sim, id) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::NotFound,
                        format!("no flood episode numbered {id}"),
                    ),
                },
            },
            Request::GetStorm { id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::incidents::storm_response(&w.sim, id) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::NotFound,
                        format!("no storm episode numbered {id}"),
                    ),
                },
            },
            Request::GetQuake { id } => match &self.world {
                None => no_world(),
                Some(w) => match frames::incidents::quake_response(&w.sim, id) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::NotFound,
                        format!("no shaking numbered {id}"),
                    ),
                },
            },
            Request::GetCoverage { settlement, lens } => match &self.world {
                None => no_world(),
                Some(w) => match frames::coverage::coverage_response(
                    &w.sim,
                    civ_core::PermanentId::from_raw(settlement),
                    lens,
                ) {
                    Some(payload) => Reply::Response(payload),
                    None => Reply::Error(
                        wire::ErrorCode::BadRequest,
                        format!("no lens numbered {lens}"),
                    ),
                },
            },
            Request::GetWeather => match &self.world {
                None => no_world(),
                Some(w) => Reply::Response(frames::weather::weather_response(&w.sim)),
            },
            Request::ListSaves => {
                match session::list_saves(&self.config.saves_root, &self.config.content) {
                    Ok(entries) => Reply::Response(protocol::save_list_response(&entries)),
                    Err(e) => Reply::Error(
                        wire::ErrorCode::Internal,
                        format!("the saves folder could not be read: {e}"),
                    ),
                }
            }
        }
    }

    fn busy(&self) -> Option<Reply> {
        self.task.as_ref().map(|t| {
            Reply::Error(
                wire::ErrorCode::Busy,
                format!("{} is still running", t.view.name),
            )
        })
    }

    fn begin_task(&mut self, name: String, cancel: Option<Arc<AtomicBool>>) -> u64 {
        self.next_task += 1;
        self.task = Some(Task {
            id: self.next_task,
            view: TaskView {
                name,
                stage: "Starting".to_owned(),
                fraction: 0.0,
                cancellable: cancel.is_some(),
            },
            cancel,
        });
        self.last_error = None;
        self.urgent = true;
        self.next_task
    }

    fn start_new_world(&mut self, request: NewWorld, pace: FindingPace) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(preset) = self.config.content.preset(&request.preset_id) else {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!("there is no world preset `{}`", request.preset_id),
            );
        };
        if !civ_sim::MAP_SIZES.contains(&request.size_cells) {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!(
                    "a {} cell map is not offered; choose one of {:?}",
                    request.size_cells,
                    civ_sim::MAP_SIZES
                ),
            );
        }
        if !request.regime_id.is_empty()
            && self
                .config
                .content
                .catalog
                .regime(&request.regime_id)
                .is_none()
        {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!("there is no property regime `{}`", request.regime_id),
            );
        }
        // A start or culture the content lacks is refused with the reason, never replaced by
        // none (the owner's decisions of 2026-12-10, item 10).
        if let Some(why) = founding_refusal(&self.config.content, &request) {
            return Reply::Error(wire::ErrorCode::BadRequest, why);
        }
        let name = civ_sim::normalize_name(&request.name);
        let request = NewWorld {
            name: name.clone(),
            ..request
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let task = self.begin_task(
            format!("Creating “{name}” ({})", preset.name),
            Some(Arc::clone(&cancel)),
        );
        let tx = self.to_self.clone();
        let content = Arc::clone(&self.config.content);
        let spawned = thread::Builder::new()
            .name("worldgen".to_owned())
            .spawn(move || {
                let mut last: Option<Instant> = None;
                let mut progress = |p: civ_world::Progress| {
                    if last.is_none_or(|t| t.elapsed() >= PROGRESS_INTERVAL) || p.fraction >= 1.0 {
                        last = Some(Instant::now());
                        let _ = tx.send(Msg::Worker(WorkerReport::Progress {
                            task,
                            stage: p.stage.to_owned(),
                            fraction: p.fraction,
                        }));
                    }
                };
                let result = catch_unwind(AssertUnwindSafe(|| {
                    let mut sim = Sim::create(&request, &content, &mut progress, &cancel)?;
                    sim.begin_at_pace(pace);
                    Ok(sim)
                }));
                let outcome = match result {
                    Ok(Ok(sim)) => Outcome::Created(Ok(sim)),
                    Ok(Err(SimError::Generation(GenError::Cancelled))) => Outcome::Cancelled,
                    Ok(Err(e)) => Outcome::Created(Err(e.to_string())),
                    Err(panic) => Outcome::Created(Err(format!(
                        "world generation crashed ({})",
                        panic_message(panic.as_ref())
                    ))),
                };
                let _ = tx.send(Msg::Worker(WorkerReport::Done {
                    task,
                    outcome: Box::new(outcome),
                }));
            });
        if let Err(e) = spawned {
            self.task = None;
            return Reply::Error(
                wire::ErrorCode::Internal,
                format!("world generation could not start: {e}"),
            );
        }
        ack(&format!("Creating “{name}”"))
    }

    fn start_load(&mut self, file: String) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let path = match session::resolve(&self.config.saves_root, &file) {
            Ok(path) => path,
            Err(PathError::Invalid(why)) => return Reply::Error(wire::ErrorCode::BadRequest, why),
            Err(PathError::NotFound(why)) => return Reply::Error(wire::ErrorCode::NotFound, why),
        };
        let task = self.begin_task(format!("Loading {file}"), None);
        let tx = self.to_self.clone();
        let content = Arc::clone(&self.config.content);
        let reported = file.clone();
        let spawned = thread::Builder::new()
            .name("load".to_owned())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| persist::load(&path, &content)));
                let result = match result {
                    Ok(Ok(sim)) => Ok(sim),
                    Ok(Err(e)) => Err(e.to_string()),
                    Err(panic) => Err(format!(
                        "loading crashed ({})",
                        panic_message(panic.as_ref())
                    )),
                };
                let _ = tx.send(Msg::Worker(WorkerReport::Done {
                    task,
                    outcome: Box::new(Outcome::Loaded {
                        file: reported,
                        result,
                    }),
                }));
            });
        if let Err(e) = spawned {
            self.task = None;
            return Reply::Error(
                wire::ErrorCode::Internal,
                format!("loading could not start: {e}"),
            );
        }
        ack(&format!("Loading {file}"))
    }

    fn save_manual(&mut self, label: &str) -> Reply {
        let label = match persist::clean_label(label) {
            l if l.is_empty() => "Manual save".to_owned(),
            l => l,
        };
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        if let Err(e) = world.ready_to_save() {
            self.clock_stopped(&e);
        }
        self.changed = true;
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        // Loaded back whole before it is kept: it is the save the player means to come back to.
        let content = &self.config.content;
        let kind = SaveKind::Manual;
        match persist::save_loadable(&mut world.sim, &world.dir, kind, &label, content, true) {
            Ok(published) => {
                let file = session::relative(&self.config.saves_root, &published.path);
                let text = format!(
                    "Saved “{}” as “{label}” (generation {}).{}",
                    world.sim.meta().name,
                    world.sim.generation(),
                    part_way_note(&world.sim)
                );
                self.marker.last_good.clone_from(&file);
                self.write_marker();
                self.event(wire::EventKind::Saved, text);
                self.urgent = true;
                ack(&format!("Saved {}", file.unwrap_or_default()))
            }
            Err(e) => {
                let text = format!("Saving failed: {e}");
                self.fail(text.clone());
                Reply::Error(wire::ErrorCode::Internal, text)
            }
        }
    }

    /// Settlements away from the observer's focus household-resolved, or not (ADR-0032 §6): the
    /// kernel chooses them at each midnight; ids that name no settlement or person are ignored.
    fn set_resolution(&mut self, by_focus: bool, focus: u64, pins: &[u64], follow: u64) -> Reply {
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let id = |raw: u64| civ_core::PermanentId::from_raw(raw);
        world.sim.set_resolution_by_focus(by_focus);
        world.sim.set_focus(id(focus));
        world.sim.set_follow(id(follow));
        let wanted: std::collections::BTreeSet<_> = pins.iter().filter_map(|&p| id(p)).collect();
        let held: Vec<_> = world
            .sim
            .focus_policy()
            .map(|p| p.pins.iter().copied().collect())
            .unwrap_or_default();
        for p in held {
            world.sim.pin_detailed(p, wanted.contains(&p));
        }
        for &p in &wanted {
            world.sim.pin_detailed(p, true);
        }
        self.urgent = true;
        ack(if by_focus {
            "Settlements away from the focus are lived by household from the next midnight"
        } else {
            "Every settlement is lived in detail from the next midnight"
        })
    }

    fn set_clock(&mut self, paused: bool, speed: f32) -> Reply {
        if !Sim::takes_speed(speed) {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                SimError::InvalidSpeed(speed).to_string(),
            );
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        if let Some(run) = self.run_ahead.as_mut() {
            // It ends where the world can rest: part way through a minute or an Accelerated day
            // the slices after this answer go on to its end, and no further.
            if !world.at_rest() && !world.sim.stuck() {
                run.then = Some((paused, speed));
                let by_day = world.sim.mode() == Mode::Accelerated;
                return ack(match (paused, by_day) {
                    (true, true) => "Pausing at midnight",
                    (false, true) => "Stopping at midnight",
                    (true, false) => "Pausing",
                    (false, false) => "Stopping",
                });
            }
            let (stopped, _) = run.words();
            self.finish_run_ahead(stopped);
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        if let Err(e) = world.sim.set_speed(speed) {
            return Reply::Error(wire::ErrorCode::BadRequest, e.to_string());
        }
        self.urgent = true;
        // An Accelerated day begun is lived to its midnight, where the clock stops; a minute begun
        // is finished in the slices after this answer.
        let day_begun = world.sim.mode() == Mode::Accelerated && !world.at_rest();
        world.pause_at_midnight = paused && !world.sim.paused() && day_begun;
        if world.pause_at_midnight {
            world.sync_pace();
            return ack("Pausing at midnight");
        }
        world.sim.set_paused(paused);
        world.sync_pace();
        ack(if paused { "Paused" } else { "Running" })
    }

    fn cancel_task(&mut self) -> Reply {
        match self.task.as_ref().and_then(|t| t.cancel.as_ref()) {
            Some(cancel) => {
                cancel.store(true, Ordering::Relaxed);
                ack("Cancelling")
            }
            None => Reply::Error(
                wire::ErrorCode::BadRequest,
                "there is nothing to cancel".to_owned(),
            ),
        }
    }

    fn recover(&mut self, accept: bool) -> Reply {
        let Some(offer) = self.recovery.clone() else {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                "there is no recovery offer".to_owned(),
            );
        };
        if !accept {
            self.recovery = None;
            self.urgent = true;
            self.event(wire::EventKind::Info, "Recovery was dismissed.");
            return ack("Dismissed");
        }
        let reply = self.start_load(offer.file);
        if matches!(reply, Reply::Response(_)) {
            self.recovery = None;
        }
        reply
    }

    fn worker(&mut self, report: WorkerReport) {
        match report {
            WorkerReport::Progress {
                task,
                stage,
                fraction,
            } => {
                if let Some(t) = self.task.as_mut().filter(|t| t.id == task) {
                    t.view.stage = stage;
                    t.view.fraction = fraction;
                    self.changed = true;
                }
            }
            WorkerReport::Done { task, outcome } => {
                if self.task.as_ref().is_none_or(|t| t.id != task) {
                    return; // abandoned after a contained panic
                }
                self.task = None;
                self.urgent = true;
                match *outcome {
                    Outcome::Created(Ok(sim)) => self.install(sim, Origin::Created),
                    Outcome::Created(Err(why)) => {
                        self.fail(format!("The world could not be created: {why}"));
                    }
                    Outcome::Loaded {
                        file,
                        result: Ok(sim),
                    } => self.install(sim, Origin::Loaded(file)),
                    Outcome::Loaded {
                        file,
                        result: Err(why),
                    } => self.fail(format!("{file} could not be loaded: {why}")),
                    Outcome::Cancelled => {
                        self.event(wire::EventKind::Info, "World creation was cancelled.");
                    }
                }
            }
        }
    }

    fn install(&mut self, mut sim: Sim, origin: Origin) {
        self.preserve_current("Before switching worlds", Proof::Always);
        let left = self.world.as_ref().map(|w| w.dir.path().to_owned());
        let base = persist::world_dir_name(sim.meta());
        let (dir_name, branched) = match &origin {
            Origin::Created => (base, false),
            Origin::Loaded(file) => self.line_of(base, file),
        };
        let dir = match SaveDir::create(self.config.saves_root.join(&dir_name), SAVE_EXTENSION) {
            Ok(dir) => dir,
            Err(e) => {
                self.fail(format!("The world's save folder could not be created: {e}"));
                return;
            }
        };
        // A loaded world's saves go on from the generation it was loaded from, so a save's
        // generation tells its place on its line, a branch's included.
        let dir = match &origin {
            Origin::Loaded(_) => dir.numbered_from(sim.generation() + 1),
            Origin::Created => dir,
        };
        if branched && let Origin::Loaded(file) = &origin {
            // Where the branch left its line, for the save browser's tree.
            let record = session::BranchOrigin {
                parent_folder: file
                    .rsplit_once('/')
                    .map_or_else(String::new, |(folder, _)| folder.to_owned()),
                from_file: file.clone(),
                from_generation: sim.generation(),
                from_sim_minute: sim.now().minutes(),
            };
            if let Err(e) = record.write(dir.path()) {
                tracing::warn!("the branch's record could not be written: {e}");
            }
        }
        if matches!(origin, Origin::Loaded(_)) {
            // A loaded world waits for the player.
            sim.set_paused(true);
        }
        // The session's deliberator, never saved (ADR-0039 §3).
        let mode = self.config.deliberator.mode_for(&sim);
        sim.set_deliberation(mode);
        let name = sim.meta().name.clone();
        let content_changed = sim.content_changed();
        let banks_mended = sim.banks_mended();
        let created_text = {
            let (meta, stats, map) = (sim.meta(), sim.stats(), sim.map());
            let preset = self
                .config
                .content
                .preset(&meta.preset_id)
                .map_or(meta.preset_id.as_str(), |p| p.name.as_str());
            let (km_x, km_y) = map.extent_m();
            format!(
                "Created “{name}” from seed {} ({preset}, {:.0} × {:.0} km): {} river reaches, {} lakes.",
                meta.seed,
                km_x / 1000.0,
                km_y / 1000.0,
                stats.reaches,
                stats.lakes
            )
        };
        let date = sim.date();
        self.kept = Kept::default();
        self.world = Some(World {
            sim,
            dir,
            last_autosave: Instant::now(),
            last_autosave_unix_ms: 0,
            // Known to load, having just been.
            proven: match &origin {
                Origin::Loaded(file) => Some((self.config.saves_root.join(file), Instant::now())),
                Origin::Created => None,
            },
            refused: false,
            pause_at_midnight: false,
            pace: Pace::default(),
            told: Duration::ZERO,
            month_ended: false,
        });
        self.epoch = self.epoch.wrapping_add(1);
        self.recovery = None;
        self.last_error = None;
        // A branch opened and left without a save leaves no empty folder behind.
        if let Some(left) = left.filter(|l| *l != self.config.saves_root.join(&dir_name)) {
            session::remove_if_unsaved(&left);
        }
        self.marker.world_dir = Some(dir_name.clone());
        self.marker.last_good = match &origin {
            Origin::Loaded(file) => Some(file.clone()),
            Origin::Created => None,
        };
        self.write_marker();
        match origin {
            Origin::Created => {
                self.event(wire::EventKind::WorldCreated, created_text);
                self.autosave("World created", Proof::WhenDue);
            }
            Origin::Loaded(file) => {
                let branch = if branched {
                    format!(
                        " It lives on as a new branch in {dir_name}; the line it was loaded from \
                         is kept."
                    )
                } else {
                    String::new()
                };
                self.event(
                    wire::EventKind::Loaded,
                    format!("Loaded “{name}” from {file} ({date}).{branch}"),
                );
                if content_changed {
                    self.event(
                        wire::EventKind::Warning,
                        format!(
                            "“{name}” was saved with different content than is loaded now; it \
                             continues with the current content."
                        ),
                    );
                }
                if banks_mended > 0 {
                    self.event(
                        wire::EventKind::Warning,
                        format!(
                            "“{name}” was saved by an older version whose records of {banks_mended} \
                             flood bank(s) were out by a rounding; they were set right."
                        ),
                    );
                }
            }
        }
        self.urgent = true;
    }

    /// The folder a loaded world lives on in, and whether it is a new branch (plan §2 core loop
    /// 7). Loaded from its folder's newest save, the world carries that line on in place (a save
    /// outside any world's folder carries on in `base`, the world's own, as before). Loaded from
    /// an older one it branches into a new folder beside `base`, so the branch's autosaves never
    /// prune the line the viewer left. Called after the world left was saved, so returning to
    /// the last save of a world changed since is a branch too: the change is kept.
    fn line_of(&self, base: String, file: &str) -> (String, bool) {
        let root = &self.config.saves_root;
        let path = root.join(file);
        if session::is_newest_in_folder(&path) {
            let folder = path
                .parent()
                .and_then(|p| session::relative(root, p))
                .filter(|f| !f.contains('/'));
            return (folder.unwrap_or(base), false);
        }
        (session::new_branch_dir(root, &base), true)
    }

    /// Autosaves the current world, about to be left, if it changed since its last save.
    fn preserve_current(&mut self, label: &str, proof: Proof) {
        if self.world.as_ref().is_none_or(|w| !w.sim.is_dirty()) {
            return;
        }
        if self.autosave(label, proof) {
            return;
        }
        // It could not be saved so that it loads. What it had become is still written down, as
        // after a crash: never offered nor counted as a save, but a later version may mend it.
        let Some(world) = self.world.as_mut() else {
            return;
        };
        match persist::save(&mut world.sim, &world.dir, SaveKind::Crash, label) {
            Ok(p) => tracing::warn!("a snapshot for diagnosis is in {}", p.path.display()),
            Err(e) => tracing::warn!("no snapshot for diagnosis could be written: {e}"),
        }
    }

    /// Autosaves the current world and removes the oldest autosaves past those kept. A world that
    /// would not load again is not saved: the autosaves there stay, it goes on running, and the
    /// failure is told with its cause. An autosave known to load is only ever pushed out by another
    /// ([`World::proven`]). Returns whether the world was saved.
    fn autosave(&mut self, label: &str, proof: Proof) -> bool {
        let Some(world) = self.world.as_mut() else {
            return false;
        };
        world.last_autosave = Instant::now();
        // A world whose clock stops on the way is saved as it stands, and said to be.
        if let Err(e) = world.ready_to_save() {
            self.clock_stopped(&e);
        }
        let Some(world) = self.world.as_mut() else {
            return false;
        };
        world.month_ended = false;
        let keep = self.config.keep_autosaves;
        let prove = match proof {
            Proof::Always => true,
            Proof::WhenDue => world.must_prove(keep, self.config.autosave_interval),
            Proof::NoTime => world.refused,
        };
        let content = &self.config.content;
        let kind = SaveKind::Autosave;
        let saved = persist::save_loadable(&mut world.sim, &world.dir, kind, label, content, prove);
        let kept = saved.is_ok();
        world.refused = !kept;
        match saved {
            Ok(published) => {
                if prove {
                    world.proven = Some((published.path.clone(), Instant::now()));
                }
                world.last_autosave_unix_ms = commons_persist::now_unix_ms();
                let pruned = match &world.proven {
                    Some((proven, _)) if prove => world.dir.prune_sparing(kind, keep, Some(proven)),
                    // Both the one known to load and this one stay.
                    Some((proven, _)) => world.dir.prune_sparing(kind, keep.max(2), Some(proven)),
                    // Saved in haste, none known to load: nothing is pushed out for it.
                    None => Ok(Vec::new()),
                };
                let text = format!(
                    "Autosaved “{}” at {} (generation {}).{}",
                    world.sim.meta().name,
                    world.sim.date(),
                    world.sim.generation(),
                    part_way_note(&world.sim)
                );
                if let Err(e) = pruned {
                    tracing::warn!("old autosaves could not be removed: {e}");
                }
                self.marker.last_good = session::relative(&self.config.saves_root, &published.path);
                self.write_marker();
                self.event(wire::EventKind::Autosaved, text);
            }
            Err(e) => self.fail(format!("Autosave failed: {e}")),
        }
        self.urgent = true;
        kept
    }

    /// Lives the world on for `real` of real time, for one slice at most ([`LIVING_SHARE`]), and
    /// autosaves when due. At a Detailed speed, what its account pays; at Max, day after day; at
    /// other Accelerated speeds a day when its time has come (ADR-0011 §2). A slice may end part
    /// way through a minute or an Accelerated day: the next goes on from there, and what waits for
    /// a rest (a pause, a save) waits for it.
    pub fn tick(&mut self, real: Duration) {
        if self.run_ahead.is_some() {
            self.tick_run_ahead();
            return;
        }
        let budget = self.config.tick.mul_f64(LIVING_SHARE);
        let interval = self.config.autosave_interval;
        let started = Instant::now();
        let mut stop = || started.elapsed() >= budget;
        let Some(world) = self.world.as_mut() else {
            return;
        };
        world.sync_pace();
        world.pass(real);
        let mut step = real.min(MAX_STEP);
        let mut told_to = started;
        let stopped = loop {
            if world.at_rest() && (world.pause_at_midnight || world.save_due(interval)) {
                break None;
            }
            // The mode may have changed at a midnight just lived to.
            world.sync_pace();
            let by_day = world.sim.lives_by_day();
            let lived = if by_day {
                let step = std::mem::take(&mut step).as_secs_f64();
                world.sim.advance_by_day_or_stop(step, &mut stop)
            } else {
                let paid = world.pace.pay(world.sim.unlived());
                world.sim.advance_paid_or_stop(paid, &mut stop)
            };
            let now = Instant::now();
            world.worked(now - told_to);
            told_to = now;
            let lived = match lived {
                Ok(lived) => lived,
                Err(e) => break Some(e),
            };
            if lived == Advance::default() {
                break None;
            }
            world.lived(&lived);
            self.changed = true;
            // By the day, a world is shown only at its midnights: one is shown when it is time.
            let show = self.urgent || self.last_publish.elapsed() >= SNAPSHOT_INTERVAL;
            if lived.stopped || stop() || (by_day && show && world.at_rest()) {
                break None;
            }
        };
        if let Some(e) = stopped {
            self.changed = true;
            self.clock_stopped(&e);
            return;
        }
        // A pause asked for during an Accelerated day takes effect at its midnight.
        if world.pause_at_midnight && world.at_rest() {
            world.pause_at_midnight = false;
            world.sim.set_paused(true);
            world.sync_pace();
            self.urgent = true;
        }
        if world.save_due(interval) && (world.at_rest() || world.sim.stuck()) {
            self.autosave("Autosave", Proof::WhenDue);
        }
    }

    fn spawn_families(&mut self, at: (f32, f32), families: u32) -> Reply {
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        if families > civ_agents::MAX_SPAWN_FAMILIES {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!(
                    "at most {} families can be sent at once",
                    civ_agents::MAX_SPAWN_FAMILIES
                ),
            );
        }
        match world.sim.spawn_families(at, families) {
            Ok(spawned) => {
                let first = &spawned[0];
                let n: usize = spawned.iter().map(|s| s.people.len()).sum();
                let text = match (spawned.len(), first.founded) {
                    (1, true) => format!("A family of {n} made camp at {}", first.name),
                    (1, false) => format!("A family of {n} came to {}", first.name),
                    (k, true) => format!("{k} families, {n} people, made camp at {}", first.name),
                    (k, false) => format!("{k} families, {n} people, came to {}", first.name),
                };
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    fn introduce_technique(&mut self, person: u64, technique: u32, aware_only: bool) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(def) = world
            .sim
            .rules()
            .catalog
            .techniques
            .get(technique as usize)
            .cloned()
        else {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!("there is no technique {technique}"),
            );
        };
        let Some(id) = civ_core::PermanentId::from_raw(person) else {
            return Reply::Error(wire::ErrorCode::NotFound, "nobody has id 0".to_owned());
        };
        let name = world.sim.people().name_of(id);
        match world.sim.introduce_technique(id, &def.id, aware_only) {
            Ok(()) => {
                let what = def.name.to_lowercase();
                let text = if aware_only {
                    format!("{name} heard of {what}")
                } else {
                    format!("{name} learnt {what} from the observer")
                };
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer whispers claim `claim` to `person` (M4c slice AJ, ADR-0016 §5).
    fn whisper(&mut self, person: u64, claim: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(id) = civ_core::PermanentId::from_raw(person) else {
            return Reply::Error(wire::ErrorCode::NotFound, "nobody has id 0".to_owned());
        };
        let name = world.sim.people().name_of(id);
        match world.sim.whisper(id, claim) {
            Ok(r) => {
                let text = if r.repeat {
                    format!("{name} heard it again; it is fresh to them, and nothing more")
                } else {
                    format!("{name} heard it, from no one")
                };
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer tells `person` of ideology `ideology` (M4c slice AJ, ADR-0016 §5).
    fn tell_of_ideology(&mut self, person: u64, ideology: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(def) = world
            .sim
            .rules()
            .catalog
            .ideologies
            .get(ideology as usize)
            .cloned()
        else {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!("there is no ideology {ideology}"),
            );
        };
        let Some(id) = civ_core::PermanentId::from_raw(person) else {
            return Reply::Error(wire::ErrorCode::NotFound, "nobody has id 0".to_owned());
        };
        let name = world.sim.people().name_of(id);
        match world.sim.tell_of_ideology(id, &def.id) {
            Ok(r) => {
                let what = def.name.to_lowercase();
                let came = if r.holds {
                    "and holds to it".to_owned()
                } else {
                    format!(
                        "and did not take it up: it fits what they hold dear by {:+.2}",
                        r.fit
                    )
                };
                let text = if r.repeat {
                    format!("{name} had heard of {what} from the observer already, {came}")
                } else {
                    format!("{name} heard of {what}, {came}")
                };
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer sends an agitator holding ideology `ideology` to `at` (M4c slice AJ).
    fn send_agitator(&mut self, at: (f32, f32), ideology: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(def) = world
            .sim
            .rules()
            .catalog
            .ideologies
            .get(ideology as usize)
            .cloned()
        else {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!("there is no ideology {ideology}"),
            );
        };
        match world.sim.send_agitator(at, &def.id) {
            Ok((sent, _)) => {
                let name = sent
                    .people
                    .first()
                    .map_or_else(String::new, |&p| world.sim.people().name_of(p));
                let text = format!(
                    "{name}, who holds to {}, {} {}",
                    def.name.to_lowercase(),
                    if sent.founded {
                        "made camp at"
                    } else {
                        "came to"
                    },
                    sent.name
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer sends a migration wave to `at` (M5a slice AN).
    fn send_wave(&mut self, at: (f32, f32), households: u32, days: u32, months: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world.sim.send_wave(at, households, days, months) {
            Ok((_, came)) => {
                let Some(first) = came.first() else {
                    return Reply::Error(
                        wire::ErrorCode::BadRequest,
                        "no household of the wave came".to_owned(),
                    );
                };
                let people: usize = came.iter().map(|s| s.people.len()).sum();
                let rest = households as usize - came.len();
                let text = format!(
                    "A wave of {households} households: {} ({people} people) {} {}{}",
                    came.len(),
                    if first.founded {
                        "made camp at"
                    } else {
                        "came to"
                    },
                    first.name,
                    match rest {
                        0 => String::new(),
                        n => format!(", {n} more to come in the days after"),
                    }
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer blesses or curses `person` (M4c slice AJ).
    fn bless(&mut self, person: u64, curse: bool, days: u32, share: f32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(id) = civ_core::PermanentId::from_raw(person) else {
            return Reply::Error(wire::ErrorCode::NotFound, "nobody has id 0".to_owned());
        };
        let name = world.sim.people().name_of(id);
        match world.sim.bless(id, curse, days, share) {
            Ok(r) => {
                let what = if curse { "cursed" } else { "blessed" };
                let text = if r.repeat {
                    format!("{name} was {what} already; it holds at least {days} days from now")
                } else {
                    format!("{name} is {what} for {days} days")
                };
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer brings disease number `disease` (in `Welcome.diseases`) to `person` (M6a
    /// slice AZ, ADR-0021 §8).
    fn plague(&mut self, person: u64, disease: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(id) = civ_core::PermanentId::from_raw(person) else {
            return Reply::Error(wire::ErrorCode::NotFound, "nobody has id 0".to_owned());
        };
        let Some(def) = world.sim.rules().catalog.diseases.get(disease as usize) else {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                format!("no disease numbered {disease}"),
            );
        };
        let (key, what) = (def.id.clone(), def.name.to_lowercase());
        let name = world.sim.people().name_of(id);
        match world.sim.plague(id, &key) {
            Ok(_) => {
                let text = format!("{name} has {what}, as if they took it elsewhere");
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer sets building `building`'s covering alight (M6b slice BC, ADR-0022 §14).
    fn set_fire(&mut self, building: u64) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(id) = civ_core::PermanentId::from_raw(building) else {
            return Reply::Error(wire::ErrorCode::NotFound, "no building has id 0".to_owned());
        };
        let name = frames::incidents::building_words(&world.sim, id);
        match world.sim.set_fire(id) {
            Ok(_) => {
                let text = format!("The observer set alight {name}");
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer raises reach runoff for stated days (M6b slice BF, ADR-0022 §14).
    fn raise_river(&mut self, reach: u32, discharge_m3s: f32, days: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world.sim.raise_river(reach as usize, discharge_m3s, days) {
            Ok(_) => {
                let text = format!(
                    "The observer raised reach {reach} to {discharge_m3s:.1} m³/s for {days} days"
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer sends a storm today of chosen strength and direction (M6b slice BF, ADR-0022 §14).
    fn send_storm(&mut self, wind_speed_ms: f32, direction_deg: f32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world.sim.send_storm(wind_speed_ms, direction_deg) {
            Ok(_) => {
                let text = format!(
                    "The observer sent a gale of {wind_speed_ms:.1} m/s from {direction_deg:.0}°"
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer shakes the ground under settlement `settlement`, or the whole map when it is
    /// 0, with a lateral share `strength` of every building's weight (M8d slice DA, ADR-0031 §4).
    fn shake(&mut self, strength: f32, settlement: u64) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let at = civ_core::PermanentId::from_raw(settlement);
        match world.sim.shake(f64::from(strength), at) {
            Ok(_) => {
                let q = world.sim.people().quakes.list.last();
                let count = |o: civ_agents::quake::Outcome| {
                    q.map_or(0, |q| q.shaken.iter().filter(|s| s.outcome == o).count())
                };
                let text = format!(
                    "The observer shook the ground with {strength:.2} of a building's weight: {} fell, {} cracked",
                    count(civ_agents::quake::Outcome::Fell),
                    count(civ_agents::quake::Outcome::Cracked),
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer sets how fast things are found out from now on (wire 1.125).
    fn set_finding_pace(&mut self, pace: FindingPace) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world.sim.set_finding_pace(pace) {
            Ok(_) => {
                let text = format!(
                    "The observer sets the pace of finding to {} times what it was made for",
                    pace.words()
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer holds back the rain over the settlement for `months` months, `depth`
    /// standard deviations dry (M6a slice BA, ADR-0021 §8).
    /// The observer forces the climate (wire 1.96, ADR-0032 §9): what follows is the world's.
    fn force_climate(&mut self, offset_c: f32, wet_factor: f32, ramp_years: u32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world
            .sim
            .force_climate(f64::from(offset_c), f64::from(wet_factor), ramp_years)
        {
            Ok(_) => {
                let over = match ramp_years {
                    0 => "from tomorrow".to_owned(),
                    1 => "over a year".to_owned(),
                    n => format!("over {n} years"),
                };
                let text = format!(
                    "The observer changes the climate: {offset_c:+.1} °C and wet days' rain \
                     ×{wet_factor:.2}, {over}"
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    fn drought(&mut self, months: u32, depth: f32) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world.sim.drought(months, f64::from(depth)) {
            Ok(reached) => {
                let until = world.sim.land().weather.hold.map_or(0, |(_, until)| until);
                let text = format!(
                    "The observer {} the rain for {months} months, {depth:.1} standard deviations \
                     dry, until {}",
                    if reached.repeat {
                        "again holds back"
                    } else {
                        "holds back"
                    },
                    civ_agents::polity::day_words(SimTime::from_minutes(until * 1440))
                );
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    fn place_deposit(&mut self, at: (f32, f32), good: &str, radius_m: f32, exposed: bool) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        match world.sim.place_deposit(at, good, radius_m, exposed) {
            Ok(_) => {
                let what = world.sim.rules().catalog.good_index(good).map_or_else(
                    || good.to_owned(),
                    |g| world.sim.rules().catalog.goods[g].name.to_lowercase(),
                );
                let text = if exposed {
                    format!("The observer laid down {what} showing at the surface")
                } else {
                    format!("The observer laid down {what} under the ground")
                };
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    /// The observer takes what is left in a deposit out of the ground (wire 1.117; ADR-0010 §1,
    /// amended 2026-12-03).
    fn remove_deposit(&mut self, deposit: u64) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let Some(id) = civ_core::PermanentId::from_raw(deposit) else {
            return Reply::Error(wire::ErrorCode::NotFound, "no deposit has id 0".to_owned());
        };
        match world.sim.remove_deposit(id) {
            Ok(_) => {
                let what = world
                    .sim
                    .people()
                    .chronicle
                    .last()
                    .map_or_else(String::new, |e| e.name.clone());
                let text = format!("The observer took the {what} out of the ground");
                self.changed = true;
                self.urgent = true;
                self.event(wire::EventKind::Info, text.clone());
                ack(&text)
            }
            Err(e) => Reply::Error(wire::ErrorCode::BadRequest, e),
        }
    }

    fn start_run_ahead(&mut self, minute: i64, skip: bool, stop_on: u8) -> Reply {
        if let Some(busy) = self.busy() {
            return busy;
        }
        let Some(world) = self.world.as_mut() else {
            return no_world();
        };
        let from = world.sim.now();
        let until = SimTime::from_minutes(minute);
        if until <= from {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                "that time has already passed".to_owned(),
            );
        }
        if until.minutes() - from.minutes() > MAX_RUN_AHEAD_MINUTES {
            return Reply::Error(
                wire::ErrorCode::BadRequest,
                "running ahead is limited to a hundred years at a time".to_owned(),
            );
        }
        // A skip lives at Accelerated Max with every settlement household-resolved, from the
        // next midnight, until it ends (ADR-0032 §7); at Max the clock stops only at midnights,
        // so it runs to the first at or after the time asked.
        let day = civ_core::time::MINUTES_PER_DAY;
        let until = if skip {
            SimTime::from_minutes((until.minutes() + day - 1).div_euclid(day) * day)
        } else {
            until
        };
        let skip = skip.then(|| Skip {
            from_seq: world.sim.chronicle_head(),
            restore: world.sim.begin_skip(),
            stop_on,
        });
        let cancel = Arc::new(AtomicBool::new(false));
        let name = if skip.is_some() {
            format!("Skipping to {until}")
        } else {
            format!("Running ahead to {until}")
        };
        let skipping = skip.is_some();
        let task = self.begin_task(name, Some(Arc::clone(&cancel)));
        self.run_ahead = Some(RunAhead {
            task,
            from,
            until,
            cancel,
            skip,
            then: None,
        });
        ack(if skipping {
            "Skipping ahead"
        } else {
            "Running ahead"
        })
    }

    /// Lives the world on towards the time asked for, for one slice at most ([`LIVING_SHARE`]),
    /// then shows how far it got. Whatever ends it, and an autosave due on the way, waits for the
    /// world to be at rest: the end of a minute begun, or of an Accelerated day.
    fn tick_run_ahead(&mut self) {
        let budget = self.config.tick.mul_f64(LIVING_SHARE);
        let interval = self.config.autosave_interval;
        let started = Instant::now();
        let mut stop = || started.elapsed() >= budget;
        let (Some(run), Some(world)) = (self.run_ahead.as_ref(), self.world.as_mut()) else {
            self.run_ahead = None;
            return;
        };
        let (task, from, until) = (run.task, run.from, run.until);
        let (stopped, ran) = run.words();
        let ending = run.then.is_some() || run.cancel.load(Ordering::Relaxed);
        let mark = run.skip.as_ref().map(|s| (s.from_seq, s.stop_on));
        let mut lived = false;
        let end = loop {
            let by_day = world.sim.mode() == Mode::Accelerated;
            let save_due = world.sim.is_dirty() && world.last_autosave.elapsed() >= interval;
            if world.at_rest() {
                // A skip looks for the entries that stop it at each midnight.
                if let Some((from_seq, stop_on)) = mark
                    && world.sim.rests_at_midnight()
                    && let Some(e) = world.sim.skip_stop(from_seq, stop_on)
                {
                    break Some(End::Marked(world.sim.chronicle_words(e)));
                }
                if ending {
                    break Some(End::Stopped);
                }
                // At rest: a first of the month has had its month's work, and its year's.
                if world.sim.now() >= until {
                    break Some(End::Arrived);
                }
                // By the day, a world is shown only at its midnights: one is shown when it is time.
                let show = by_day && self.last_publish.elapsed() >= SNAPSHOT_INTERVAL;
                if save_due || (lived && show) {
                    break None;
                }
            }
            if lived && stop() {
                break None;
            }
            // A skip and an Accelerated clock go to each midnight, a Detailed one an hour at a
            // time; with something waiting for a rest, to the end of the minute begun.
            let minutes = if !by_day && (ending || save_due) {
                world.sim.minutes_to_rest()
            } else if by_day || mark.is_some() {
                world.sim.minutes_to_midnight()
            } else {
                // None are left at the midnight asked for with its month's work still due, which
                // is done with no minute lived; nor are there ever less than none.
                (until.minutes() - world.sim.now().minutes()).clamp(0, 60)
            };
            match world.sim.advance_minutes_or_stop(minutes, &mut stop) {
                Ok(_) => {
                    lived = true;
                    self.changed = true;
                }
                Err(e) => break Some(End::Failed(e)),
            }
        };
        match end {
            Some(End::Arrived) => self.finish_run_ahead(ran),
            Some(End::Stopped) => self.finish_run_ahead(stopped),
            Some(End::Marked(words)) => {
                self.finish_run_ahead(stopped);
                self.event(
                    wire::EventKind::Info,
                    format!("The skip stopped at: {words}"),
                );
            }
            Some(End::Failed(e)) => {
                self.finish_run_ahead(stopped);
                self.clock_stopped(&e);
            }
            None => {
                let now = world.sim.now();
                let due = world.at_rest()
                    && world.sim.is_dirty()
                    && world.last_autosave.elapsed() >= interval;
                if let Some(t) = self.task.as_mut().filter(|t| t.id == task) {
                    let span = (until.minutes() - from.minutes()).max(1) as f32;
                    t.view.fraction = (now.minutes() - from.minutes()) as f32 / span;
                    t.view.stage = now.to_string();
                }
                if due {
                    self.autosave("Autosave", Proof::WhenDue);
                }
            }
        }
    }

    /// Ends running ahead, where the world is at rest or its clock cannot go on: the clock is
    /// paused where it got to, and the world is saved. What was chosen for the clock meanwhile
    /// then takes effect.
    fn finish_run_ahead(&mut self, what: &str) {
        let Some(run) = self.run_ahead.take() else {
            return;
        };
        if self.task.as_ref().is_some_and(|t| t.id == run.task) {
            self.task = None;
        }
        let Some(world) = self.world.as_mut() else {
            return;
        };
        // A skip puts back the speed and the resolutions it set aside.
        if let Some(skip) = run.skip {
            world.sim.end_skip(skip.restore);
        }
        world.sim.set_paused(true);
        world.pause_at_midnight = false;
        world.sync_pace();
        let date = world.sim.now();
        let dirty = world.sim.is_dirty();
        let stuck = world.sim.stuck();
        self.urgent = true;
        self.event(wire::EventKind::Info, format!("{what} to {date}"));
        if dirty {
            self.autosave("Autosave", Proof::WhenDue);
        }
        if let Some((paused, speed)) = run.then
            && !stuck
        {
            // Told of when it was chosen.
            let _ = self.set_clock(paused, speed);
        }
    }

    fn contain_panic(&mut self, message: &str) {
        tracing::error!("the engine panicked: {message}");
        if let Some(cancel) = self.task.take().and_then(|t| t.cancel) {
            cancel.store(true, Ordering::Relaxed);
        }
        let mut crash_note = String::new();
        if let Some(mut world) = self.world.take() {
            // For diagnosis only: the state may be inconsistent, so this snapshot is never
            // offered for recovery.
            let crash = catch_unwind(AssertUnwindSafe(|| {
                persist::save(
                    &mut world.sim,
                    &world.dir,
                    SaveKind::Crash,
                    "Crash snapshot",
                )
            }));
            crash_note = match crash {
                Ok(Ok(published)) => format!(
                    " A crash snapshot was written to {}.",
                    session::relative(&self.config.saves_root, &published.path).unwrap_or_default()
                ),
                _ => " No crash snapshot could be written.".to_owned(),
            };
        }
        self.epoch = self.epoch.wrapping_add(1);
        let reason = format!("The engine hit an internal error ({message}).");
        self.recovery = session::find_recovery(
            &self.config.saves_root,
            &self.marker,
            &self.config.content,
            &reason,
        );
        self.fail(format!("{reason}{crash_note}"));
    }

    fn fail(&mut self, text: String) {
        tracing::warn!("{text}");
        self.last_error = Some(text.clone());
        self.event(wire::EventKind::Failure, text);
        self.urgent = true;
    }

    fn shutdown(&mut self) {
        if let Some(cancel) = self.task.as_ref().and_then(|t| t.cancel.as_ref()) {
            cancel.store(true, Ordering::Relaxed);
        }
        self.preserve_current("On exit", Proof::NoTime);
        if let Err(e) = SessionMarker::remove(&self.config.saves_root) {
            tracing::warn!("the session marker could not be removed: {e}");
        }
        self.event(wire::EventKind::Info, "The host stopped.");
    }

    fn write_marker(&mut self) {
        if let Err(e) = self.marker.write(&self.config.saves_root) {
            tracing::warn!("the session marker could not be written: {e}");
        }
    }

    fn event(&mut self, kind: wire::EventKind, text: impl Into<String>) {
        let text = text.into();
        tracing::info!("{text}");
        self.next_event += 1;
        let sim_minute = self.world.as_ref().map_or(0, |w| w.sim.now().minutes());
        let record = EventRecord {
            id: self.next_event,
            sim_minute,
            unix_ms: commons_persist::now_unix_ms(),
            kind,
            text,
        };
        {
            let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
            history.push_back(record.clone());
            while history.len() > HISTORY {
                history.pop_front();
            }
        }
        self.tell_now();
        let _ = self.events_tx.send(Arc::new(EventsOut {
            epoch: self.epoch,
            sim_time: sim_minute,
            events: vec![record],
        }));
    }

    /// Says where the engine stands, to connections that have no snapshot of it yet.
    fn tell_now(&self) {
        let now = Now {
            epoch: self.epoch,
            sim_time: self.world.as_ref().map_or(0, |w| w.sim.now().minutes()),
        };
        self.now_tx
            .send_if_modified(|told| std::mem::replace(told, now) != now);
    }

    fn publish_if_due(&mut self) {
        self.tell_now();
        // Accelerated mode publishes only at a midnight (ADR-0011 §2): what changed or is urgent
        // partway through a day waits for its midnight, the day lived on to it.
        if self.world.as_ref().is_some_and(|w| !w.may_show()) {
            return;
        }
        // Nothing is made for nobody: whoever comes is shown the present as they come. But an
        // Accelerated day cannot be shown part way through, so its midnights are kept for them.
        let accelerated = |w: &World| w.sim.mode() == Mode::Accelerated;
        if self.viewers == 0 && !self.world.as_ref().is_some_and(accelerated) {
            return;
        }
        if self.urgent || (self.changed && self.last_publish.elapsed() >= SNAPSHOT_INTERVAL) {
            self.publish();
        }
    }

    /// Publishes a snapshot of the current state.
    pub fn publish(&mut self) {
        self.tell_now();
        let world = self.world.as_ref();
        let parts = SnapshotParts {
            sim: world.map(|w| &w.sim),
            task: self.task.as_ref().map(|t| &t.view),
            recovery: self.recovery.as_ref(),
            last_error: self.last_error.as_deref(),
            last_autosave_unix_ms: world.map_or(0, |w| w.last_autosave_unix_ms),
            // Running ahead keeps no pace: it goes as fast as the machine allows.
            pace: world
                .filter(|_| self.run_ahead.is_none())
                .and_then(World::pace_view),
        };
        let body = protocol::snapshot_body(&parts, &mut self.kept);
        let sim_time = world.map_or(0, |w| w.sim.now().minutes());
        self.snapshot_tx.send_replace(Arc::new(SnapshotOut {
            epoch: self.epoch,
            sim_time,
            body,
        }));
        self.changed = false;
        self.urgent = false;
        self.last_publish = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_schema::flatbuffers;
    use std::path::Path;

    const PRESET: &str = "core:worldgen/river_valley";
    /// Simulated minutes these tests live into an Accelerated day, to stand part way through it.
    const ACCELERATED_CHUNK_MINUTES: i64 = 30;

    fn content() -> Arc<ContentRegistry> {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        Arc::new(civ_content::load(&root).registry.expect("content loads"))
    }

    struct Harness {
        engine: Engine,
        rx: mpsc::Receiver<Msg>,
        dir: tempfile::TempDir,
    }

    impl Harness {
        fn new(previous: Option<SessionMarker>, dir: Option<tempfile::TempDir>) -> Harness {
            let dir = dir.unwrap_or_else(|| tempfile::tempdir().expect("temp dir"));
            let (tx, rx) = mpsc::channel();
            let config = EngineConfig::new(content(), dir.path().to_owned());
            let engine = Engine::new(config, tx, previous).expect("engine");
            let mut h = Harness { engine, rx, dir };
            h.come();
            h
        }

        /// Somebody comes to watch, and is answered at once.
        fn come(&mut self) {
            let (tx, mut rx) = oneshot::channel();
            self.engine.guarded(|e| e.handle(Msg::Came(tx)));
            rx.try_recv().expect("the newcomer is answered");
        }

        /// Somebody who watched goes.
        fn leave(&mut self) {
            self.engine.guarded(|e| e.handle(Msg::Gone));
        }

        /// Were a snapshot wanted, it would be time for one; the loop then looks whether it is.
        fn publish_time(&mut self) {
            self.engine.last_publish = Instant::now() - 2 * SNAPSHOT_INTERVAL;
            self.engine.publish_if_due();
        }

        fn ask(&mut self, request: Request) -> Reply {
            let (tx, mut rx) = oneshot::channel();
            self.engine.guarded(|e| e.handle(Msg::Request(request, tx)));
            rx.try_recv().unwrap_or(Reply::Error(
                wire::ErrorCode::Internal,
                "no reply".to_owned(),
            ))
        }

        /// Feeds worker reports to the engine until the running task ends.
        fn finish_task(&mut self) {
            while self.engine.task.is_some() {
                let msg = self
                    .rx
                    .recv_timeout(Duration::from_secs(120))
                    .expect("the worker reports");
                self.engine.guarded(|e| e.handle(msg));
            }
        }

        fn create(&mut self, name: &str) {
            let reply = self.ask(Request::NewWorld(
                NewWorld {
                    name: name.to_owned(),
                    seed: 9,
                    preset_id: PRESET.to_owned(),
                    size_cells: 256,
                    band_size: 0,
                    neighbours: Vec::new(),
                    neighbours_known: false,
                    start_id: String::new(),
                    cultures: Vec::new(),
                    regime_id: String::new(),
                },
                FindingPace::ONE,
            ));
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
            self.finish_task();
            assert!(self.engine.world.is_some(), "{:?}", self.engine.last_error);
        }

        fn saves(&mut self) -> Vec<protocol::SaveEntry> {
            session::list_saves(self.dir.path(), &self.engine.config.content).expect("lists")
        }
    }

    fn error_code(reply: &Reply) -> Option<wire::ErrorCode> {
        match reply {
            Reply::Error(code, _) => Some(*code),
            Reply::Response(_) => None,
        }
    }

    #[test]
    fn running_ahead_lives_the_world_on_and_pauses_where_it_arrives() {
        let mut h = Harness::new(None, None);
        h.create("Ahead");
        let start = h.engine.world.as_ref().expect("a world").sim.now();
        let target = start.plus_minutes(2 * civ_core::time::MINUTES_PER_DAY);
        assert!(matches!(
            h.ask(Request::RunUntil {
                minute: target.minutes(),
                skip: false,
                stop_on: 0,
            }),
            Reply::Response(_)
        ));
        let task = h.engine.task.as_ref().map(|t| t.view.clone());
        assert!(
            task.as_ref()
                .is_some_and(|t| t.cancellable && t.name.starts_with("Running ahead")),
            "{task:?}"
        );
        // Another long job waits for it.
        assert_eq!(
            error_code(&h.ask(Request::RunUntil {
                minute: target.minutes() + 10,
                skip: false,
                stop_on: 0,
            })),
            Some(wire::ErrorCode::Busy)
        );
        for _ in 0..10_000 {
            if h.engine.run_ahead.is_none() {
                break;
            }
            h.engine.tick(h.engine.config.tick);
        }
        let world = h.engine.world.as_ref().expect("a world");
        assert_eq!(world.sim.now(), target, "it stops where it was asked to");
        assert!(world.sim.paused(), "and waits there");
        assert!(h.engine.task.is_none());
        let history = h.engine.history.lock().expect("history");
        assert!(history.iter().any(|e| e.text.starts_with("Ran ahead to")));
        drop(history);
        // The past cannot be run to.
        assert_eq!(
            error_code(&h.ask(Request::RunUntil {
                minute: start.minutes(),
                skip: false,
                stop_on: 0,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
    }

    #[test]
    fn at_max_a_pause_asked_for_during_a_day_takes_effect_at_its_midnight() {
        let mut h = Harness::new(None, None);
        h.create("Chunks");
        let world = h.engine.world.as_mut().expect("a world");
        world.sim.set_paused(false);
        world.sim.set_speed(civ_sim::SPEED_MAX).expect("Max");
        // Accelerated from the next midnight; then partway through a day, as the host's chunks
        // leave it.
        world.sim.advance_to_midnight().expect("advances");
        assert_eq!(world.sim.mode(), Mode::Accelerated);
        world
            .sim
            .advance_real_in_chunks(0.001, ACCELERATED_CHUNK_MINUTES)
            .expect("advances");
        assert_eq!(
            world.sim.now().minute_of_day(),
            ACCELERATED_CHUNK_MINUTES,
            "a chunk into the day"
        );
        let reply = h.ask(Request::SetClock {
            paused: true,
            speed: civ_sim::SPEED_MAX,
        });
        assert!(matches!(&reply, Reply::Response(_)), "{reply:?}");
        let world = h.engine.world.as_ref().expect("a world");
        assert!(
            world.pause_at_midnight,
            "the pause waits for the day's midnight"
        );
        assert!(!world.sim.paused(), "the day is lived on to its midnight");
        for _ in 0..10_000 {
            if h.engine.world.as_ref().is_some_and(|w| w.sim.paused()) {
                break;
            }
            h.engine.tick(h.engine.config.tick);
        }
        let world = h.engine.world.as_ref().expect("a world");
        assert!(world.sim.paused(), "the clock stops");
        assert_eq!(world.sim.now().minute_of_day(), 0, "at the day's midnight");
        // A save asked for during a day is made at its midnight.
        let world = h.engine.world.as_mut().expect("a world");
        world.sim.set_paused(false);
        world
            .sim
            .advance_real_in_chunks(0.001, ACCELERATED_CHUNK_MINUTES)
            .expect("advances");
        assert!(matches!(
            h.ask(Request::SaveWorld {
                label: "Midday".to_owned()
            }),
            Reply::Response(_)
        ));
        let world = h.engine.world.as_ref().expect("a world");
        assert_eq!(world.sim.now().minute_of_day(), 0, "saved at the midnight");
    }

    #[test]
    fn at_max_a_paced_speed_chosen_during_a_day_takes_effect_at_its_midnight() {
        let mut h = Harness::new(None, None);
        h.create("Slower");
        let world = h.engine.world.as_mut().expect("a world");
        world.sim.set_paused(false);
        world.sim.set_speed(civ_sim::SPEED_MAX).expect("Max");
        world.sim.advance_to_midnight().expect("advances");
        world
            .sim
            .advance_real_in_chunks(0.001, ACCELERATED_CHUNK_MINUTES)
            .expect("advances");
        let day = world.sim.now().day_index();
        assert_ne!(world.sim.now().minute_of_day(), 0, "partway through a day");
        assert!(matches!(
            h.ask(Request::SetClock {
                paused: false,
                speed: 10.0,
            }),
            Reply::Response(_)
        ));
        // The day is lived on to its midnight in chunks, as at Max, not at ten times real time.
        for _ in 0..100 {
            if h.engine.world.as_ref().expect("a world").sim.mode() == Mode::Detailed {
                break;
            }
            h.engine.tick(h.engine.config.tick);
        }
        let world = h.engine.world.as_ref().expect("a world");
        assert_eq!(world.sim.mode(), Mode::Detailed, "10x from the midnight");
        assert_eq!(world.sim.now().day_index(), day + 1, "that day's midnight");
    }

    #[test]
    fn at_max_nothing_is_published_partway_through_a_day() {
        let mut h = Harness::new(None, None);
        h.create("Midday");
        let world = h.engine.world.as_mut().expect("a world");
        world.sim.set_paused(false);
        world.sim.set_speed(civ_sim::SPEED_MAX).expect("Max");
        world.sim.advance_to_midnight().expect("advances");
        world
            .sim
            .advance_real_in_chunks(0.001, ACCELERATED_CHUNK_MINUTES)
            .expect("advances");
        assert_ne!(world.sim.now().minute_of_day(), 0, "partway through a day");
        // A midnight's change not yet published, and something urgent, partway through the day.
        h.engine.publish();
        let before = h.engine.snapshot_rx.borrow().sim_time;
        h.engine.changed = true;
        h.engine.urgent = true;
        h.engine.last_publish = Instant::now() - 2 * SNAPSHOT_INTERVAL;
        let world = h.engine.world.as_mut().expect("a world");
        world
            .sim
            .advance_real_in_chunks(0.001, ACCELERATED_CHUNK_MINUTES)
            .expect("advances");
        h.engine.publish_if_due();
        assert_eq!(h.engine.snapshot_rx.borrow().sim_time, before, "held");
        assert!(
            h.engine.changed && h.engine.urgent,
            "and kept for the midnight"
        );
        let world = h.engine.world.as_mut().expect("a world");
        world.sim.advance_to_midnight().expect("advances");
        h.engine.publish_if_due();
        let published = h.engine.snapshot_rx.borrow().sim_time;
        assert!(
            published > before && published % (24 * 60) == 0,
            "{published}"
        );
    }

    #[test]
    fn nothing_is_published_while_nobody_watches_and_a_newcomer_sees_the_present() {
        let mut h = Harness::new(None, None);
        let mut seen = h.engine.snapshot_rx.clone();
        // A world made while nobody watches: where the engine stands is said, and nothing shown.
        h.leave();
        seen.borrow_and_update();
        h.create("Unwatched");
        h.publish_time();
        assert!(!seen.has_changed().expect("the engine runs"));
        let now = |h: &Harness| *h.engine.now_tx.borrow();
        assert_eq!((now(&h).epoch, now(&h).sim_time), (1, h.minute()));
        assert_eq!(seen.borrow().epoch, 0, "the one kept is from before it");
        h.come();
        assert!(seen.has_changed().expect("the engine runs"));
        assert_eq!(seen.borrow_and_update().epoch, 1);

        // An hour of it, unwatched.
        h.set_clock(false, civ_sim::SPEED_1X);
        h.publish_time();
        assert!(seen.has_changed().expect("the engine runs"), "watched");
        seen.borrow_and_update();
        h.leave();
        let from = h.minute();
        for _ in 0..100_000 {
            if h.minute() >= from + 60 {
                break;
            }
            h.engine.tick(Duration::from_millis(100));
            h.publish_time();
        }
        assert!(h.minute() >= from + 60);
        assert!(!seen.has_changed().expect("the engine runs"));
        assert_eq!(now(&h).sim_time, h.minute());
        h.come();
        assert!(seen.has_changed().expect("the engine runs"));
        assert_eq!(seen.borrow_and_update().sim_time, h.minute());

        // Where nothing changed since, the snapshot kept is the present, for another newcomer too.
        h.come();
        assert!(!seen.has_changed().expect("the engine runs"));
        // One of the two leaves: the other still watches.
        h.leave();
        h.engine.changed = true;
        h.publish_time();
        assert!(seen.has_changed().expect("the engine runs"));
    }

    #[test]
    fn how_the_world_keeps_up_is_told_at_detailed_speeds_and_nowhere_else() {
        let mut h = Harness::new(None, None);
        h.create("Pace");
        // What a snapshot made now says: the word and the seconds owed.
        let said = |h: &mut Harness| {
            h.engine.publish();
            let out = Arc::clone(&h.engine.snapshot_rx.borrow());
            flatbuffers::root::<wire::Snapshot>(out.payload(false))
                .expect("decodes")
                .pace()
                .map(|p| (p.words().unwrap_or_default().to_owned(), p.owed_seconds()))
        };
        h.set_clock(true, civ_sim::SPEED_1X);
        assert_eq!(said(&mut h), None, "paused");
        h.set_clock(false, civ_sim::SPEED_1X);
        h.engine.tick(Duration::from_millis(100));
        let (word, owed) = said(&mut h).expect("told at 1x");
        assert_eq!(word, "keeping pace");
        assert!(owed <= 2.0, "{owed}");
        // A long hold: it is owed, and told.
        h.engine.tick(Duration::from_secs(20));
        let (word, owed) = said(&mut h).expect("told at 1x");
        assert_eq!(word, "behind");
        assert!((15.0..=30.0).contains(&owed), "{owed}");
        // A longer one: what is over 30 s is dropped, and the word stays.
        h.engine.tick(Duration::from_secs(60));
        let (word, owed) = said(&mut h).expect("told at 1x");
        assert_eq!(word, "behind");
        assert!((15.0..=30.0).contains(&owed), "{owed}");

        // Nothing at Max, before its first midnight and after, nor at 60x.
        h.set_clock(false, civ_sim::SPEED_MAX);
        assert_eq!(h.sim().mode(), Mode::Detailed);
        assert_eq!(said(&mut h), None);
        h.tick_until(|e| {
            e.world
                .as_ref()
                .is_some_and(|w| w.sim.mode() == Mode::Accelerated)
        });
        assert_eq!(said(&mut h), None);
        h.set_clock(false, 60.0 * civ_sim::SPEED_1X);
        h.engine.tick(Duration::from_millis(100));
        assert_eq!(said(&mut h), None);

        // Nor while running ahead, which goes as fast as it can.
        h.set_clock(false, civ_sim::SPEED_1X);
        h.tick_until(|e| {
            e.world
                .as_ref()
                .is_some_and(|w| w.sim.mode() == Mode::Detailed && w.pace.keeping().is_some())
        });
        assert!(said(&mut h).is_some());
        let minute = h.minute() + civ_core::time::MINUTES_PER_YEAR;
        let reply = h.ask(Request::RunUntil {
            minute,
            skip: false,
            stop_on: 0,
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        h.engine.tick(Duration::from_millis(100));
        assert!(h.engine.run_ahead.is_some());
        assert_eq!(said(&mut h), None);
    }

    #[test]
    fn a_newcomer_part_way_through_an_accelerated_day_sees_the_last_midnight_at_once() {
        let mut h = Harness::new(None, None);
        h.create("Last midnight");
        h.leave();
        let sim = h.sim_mut();
        sim.set_paused(false);
        sim.set_speed(civ_sim::SPEED_MAX).expect("Max");
        sim.advance_to_midnight().expect("advances");
        assert_eq!(h.sim().mode(), Mode::Accelerated);
        // Its midnight is kept, though nobody watches.
        h.engine.changed = true;
        h.publish_time();
        let midnight = h.minute();
        assert_eq!(h.engine.snapshot_rx.borrow().sim_time, midnight);
        h.sim_mut()
            .advance_real_in_chunks(0.001, ACCELERATED_CHUNK_MINUTES)
            .expect("advances");
        h.engine.changed = true;
        h.publish_time();
        // `come` is answered before anything more is lived.
        h.come();
        assert_eq!(h.minute(), midnight + ACCELERATED_CHUNK_MINUTES);
        assert_eq!(h.engine.snapshot_rx.borrow().sim_time, midnight);
        assert_eq!(h.engine.now_tx.borrow().sim_time, h.minute());
        // What changed since is shown at the next midnight.
        h.sim_mut().advance_to_midnight().expect("advances");
        h.publish_time();
        assert_eq!(h.engine.snapshot_rx.borrow().sim_time, h.minute());
        assert!(h.minute() > midnight + ACCELERATED_CHUNK_MINUTES);
    }

    /// What an answer about the people in view tells: their ids, how many are in view, the minute
    /// and the epoch.
    fn in_view(reply: Reply) -> (Vec<u64>, u32, i64, u32) {
        let Reply::Response(payload) = reply else {
            panic!("no answer: {reply:?}");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let answer = response.body_as_people_in_view().expect("people");
        (
            answer.people().iter().flatten().map(|p| p.id()).collect(),
            answer.in_view(),
            answer.minute(),
            answer.epoch(),
        )
    }

    /// The whole map asked for (live-scale slice L08).
    fn everywhere() -> PeopleQuery {
        PeopleQuery {
            view: Some(view::Rect {
                from: (0.0, 0.0),
                to: (1e6, 1e6),
            }),
            ..PeopleQuery::default()
        }
    }

    #[test]
    fn a_view_asked_for_during_a_midnight_is_answered_from_the_last_rows_with_their_minute() {
        let mut h = Harness::new(None, None);
        // Nobody to tell of: refused as every other question of no world.
        let nothing = Arc::clone(&h.engine.snapshot_rx.borrow());
        assert_eq!(
            error_code(&nothing.people_in_view(&everywhere())),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("In view");
        h.engine.changed = true;
        h.publish_time();
        let (shown_at, everybody) = (h.minute(), h.sim().people().living());
        // The world lives on through a midnight, and nothing is published in it. The reader's own
        // end of the channel is all a connection has: it answers without the engine.
        let reader = h.engine.snapshot_rx.clone();
        h.sim_mut().set_paused(false);
        h.sim_mut().advance_to_midnight().expect("advances");
        assert!(h.minute() > shown_at);
        let latest = Arc::clone(&reader.borrow());
        let (ids, n, minute, epoch) = in_view(latest.people_in_view(&everywhere()));
        assert_eq!((ids.len(), n as usize), (everybody, everybody));
        assert_eq!(minute, shown_at, "the minute the rows are of");
        assert_eq!(latest.sim_time, shown_at);
        assert_eq!(epoch, h.engine.epoch);
        // Asked itself, the engine gives the same.
        let same = in_view(h.ask(Request::GetPeople(everywhere())));
        assert_eq!(same, (ids, n, minute, epoch));
    }

    #[test]
    fn a_second_viewer_costs_the_engine_no_walk() {
        let mut h = Harness::new(None, None);
        h.create("Two look");
        let publish = |h: &mut Harness| {
            h.sim_mut().advance_minutes(1).expect("advances");
            h.engine.changed = true;
            h.publish_time();
        };
        publish(&mut h);
        let walks = h.engine.kept.walks();
        // Two who watch, each asking of several views and each sent a snapshot, whole and cut.
        let (one, two) = (h.engine.snapshot_rx.clone(), h.engine.snapshot_rx.clone());
        for reader in [&one, &two] {
            let latest = Arc::clone(&reader.borrow());
            for _ in 0..5 {
                in_view(latest.people_in_view(&everywhere()));
            }
            assert!(!latest.payload(false).is_empty());
            assert!(!latest.payload(true).is_empty());
        }
        assert_eq!(h.engine.kept.walks(), walks, "nobody was walked for them");
        // The payload is made once, whoever reads it.
        let (a, b) = (Arc::clone(&one.borrow()), Arc::clone(&two.borrow()));
        assert!(std::ptr::eq(a.payload(false), b.payload(false)));
        drop((a, b));
        // And the next snapshot is one walk, with both still there.
        h.come();
        let before = h.engine.kept.walks();
        publish(&mut h);
        assert_eq!(h.engine.kept.walks(), before + 1);
    }

    #[test]
    fn skipping_lives_at_max_by_household_and_puts_the_speed_back() {
        // M9c slice DL (ADR-0032 §7).
        let mut h = Harness::new(None, None);
        h.create("Skip");
        let world = h.engine.world.as_ref().expect("a world");
        let (start, speed) = (world.sim.now(), world.sim.speed());
        let target = start.plus_minutes(3 * civ_core::time::MINUTES_PER_DAY);
        // At Max the clock stops at midnights: the skip runs to the first at or after it.
        let day = civ_core::time::MINUTES_PER_DAY;
        let midnight = SimTime::from_minutes((target.minutes() + day - 1).div_euclid(day) * day);
        assert!(matches!(
            h.ask(Request::RunUntil {
                minute: target.minutes(),
                skip: true,
                stop_on: 0,
            }),
            Reply::Response(_)
        ));
        let task = h.engine.task.as_ref().map(|t| t.view.name.clone());
        assert!(
            task.as_ref().is_some_and(|n| n.starts_with("Skipping to")),
            "{task:?}"
        );
        // While it runs: Max, and the policy that lives every settlement by household (the
        // kernel's tests show it does; how many days one tick lives depends on the machine).
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        assert_eq!(sim.speed(), civ_sim::SPEED_MAX);
        assert!(sim.focus_policy().is_some());
        for _ in 0..10_000 {
            if h.engine.run_ahead.is_none() {
                break;
            }
            h.engine.tick(h.engine.config.tick);
        }
        let world = h.engine.world.as_ref().expect("a world");
        assert_eq!(world.sim.now(), midnight);
        assert!(world.sim.paused());
        assert_eq!(world.sim.speed(), speed, "the speed put back");
        assert!(world.sim.focus_policy().is_none());
        let history = h.engine.history.lock().expect("history");
        assert!(history.iter().any(|e| e.text.starts_with("Skipped to")));
    }

    #[test]
    fn running_ahead_stops_when_cancelled() {
        let mut h = Harness::new(None, None);
        h.create("Stop");
        let start = h.engine.world.as_ref().expect("a world").sim.now();
        let target = start.plus_minutes(5 * civ_core::time::MINUTES_PER_YEAR);
        assert!(matches!(
            h.ask(Request::RunUntil {
                minute: target.minutes(),
                skip: false,
                stop_on: 0,
            }),
            Reply::Response(_)
        ));
        h.engine.tick(h.engine.config.tick);
        assert!(matches!(h.ask(Request::CancelTask), Reply::Response(_)));
        // The slice may have ended part way through a minute, which is finished first.
        h.tick_until(|e| e.run_ahead.is_none());
        assert!(h.engine.run_ahead.is_none() && h.engine.task.is_none());
        let world = h.engine.world.as_ref().expect("a world");
        assert!(world.sim.now() > start && world.sim.now() < target);
        assert!(world.sim.paused());
    }

    impl Harness {
        fn sim(&self) -> &Sim {
            &self.engine.world.as_ref().expect("a world").sim
        }

        fn sim_mut(&mut self) -> &mut Sim {
            &mut self.engine.world.as_mut().expect("a world").sim
        }

        fn set_clock(&mut self, paused: bool, speed: f32) {
            let reply = self.ask(Request::SetClock { paused, speed });
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        }

        /// From now on a slice is one piece of work, as if each took the whole of it: the most
        /// crowded minutes there could be. Nothing is autosaved for the time gone by.
        fn one_piece_a_slice(&mut self) {
            self.engine.config.tick = Duration::ZERO;
            self.engine.config.autosave_interval = Duration::from_secs(3600);
        }

        /// Ticks, 100 ms of real time each, until `there` says so.
        fn tick_until(&mut self, there: impl Fn(&Engine) -> bool) {
            for _ in 0..1_000_000 {
                if there(&self.engine) {
                    return;
                }
                self.engine.tick(Duration::from_millis(100));
            }
            panic!("it never came to that: {:?}", self.engine);
        }

        /// Lives until the clock stands among the events of a minute.
        fn tick_into_a_minute(&mut self) {
            self.tick_until(|e| {
                e.world
                    .as_ref()
                    .is_some_and(|w| w.sim.minutes_to_rest() == 1)
            });
        }
    }

    #[test]
    fn a_pause_in_a_crowded_minute_is_answered_at_once_and_the_minute_finished() {
        let mut h = Harness::new(None, None);
        h.create("Crowded");
        h.one_piece_a_slice();
        h.set_clock(false, civ_sim::SPEED_1X);
        h.tick_into_a_minute();
        let at = h.minute();
        // It is shown as it stands.
        h.engine.urgent = true;
        h.engine.publish_if_due();
        assert_eq!(h.engine.snapshot_rx.borrow().sim_time, at);
        // Answered before anything more is lived, and paused from then on.
        h.set_clock(true, civ_sim::SPEED_1X);
        assert_eq!(h.minute(), at);
        assert!(h.sim().paused() && h.sim().part_way());
        assert!(h.engine.has_work(), "the minute is finished all the same");
        h.tick_until(|e| !e.has_work());
        assert_eq!(h.minute(), at + 1, "and no other is begun");
        assert!(!h.sim().part_way() && h.sim().paused());
        h.engine.tick(Duration::from_millis(100));
        assert_eq!(h.minute(), at + 1);
    }

    #[test]
    fn a_save_or_a_change_asked_for_part_way_through_a_minute_waits_for_its_end() {
        let mut h = Harness::new(None, None);
        h.create("Part way");
        h.one_piece_a_slice();
        h.set_clock(false, civ_sim::SPEED_1X);
        h.tick_into_a_minute();
        let at = h.minute();
        let reply = h.ask(Request::SaveWorld {
            label: "Crowded".to_owned(),
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        assert_eq!((h.minute(), h.sim().part_way()), (at + 1, false));
        assert!(!h.sim().is_dirty());
        h.tick_into_a_minute();
        let at = h.minute();
        let reply = h.ask(Request::Drought {
            months: 3,
            depth: 1.0,
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        assert_eq!((h.minute(), h.sim().part_way()), (at + 1, false));
    }

    #[test]
    fn a_months_autosave_is_made_at_the_first_rest_after_the_month_ends() {
        let mut h = Harness::new(None, None);
        h.create("Month");
        let first = SimTime::from_date(1, 4, 1, 0, 0).expect("a date");
        let minutes = first.minutes() - 1 - h.minute();
        h.sim_mut().advance_minutes(minutes).expect("advances");
        h.one_piece_a_slice();
        h.set_clock(false, civ_sim::MAX_DETAILED_SPEED);
        // The day's step of 1 April, its month still to come: nothing may be saved yet.
        h.tick_until(|e| e.world.as_ref().is_some_and(|w| w.sim.now() == first));
        assert!(h.sim().part_way() && h.sim().is_dirty());
        h.tick_until(|e| e.world.as_ref().is_some_and(|w| !w.sim.is_dirty()));
        assert_eq!(h.sim().now(), first, "saved at that midnight");
    }

    #[test]
    fn a_run_or_a_skip_that_ends_on_the_first_of_a_month_does_its_months_work() {
        let mut h = Harness::new(None, None);
        h.create("New Year");
        let day = civ_core::time::MINUTES_PER_DAY;
        let content = Arc::clone(&h.engine.config.content);
        for month in [1, 2] {
            let first = SimTime::from_date(2, month, 1, 0, 0).expect("a date");
            // By household, the quickest way to the day before.
            let all: Vec<_> = h.sim().land().settlements.iter().map(|x| x.id).collect();
            h.sim_mut().set_household_resolved(all);
            let minutes = first.minutes() - day - h.minute();
            h.sim_mut().advance_minutes(minutes).expect("advances");
            let reply = h.ask(Request::SaveWorld {
                label: "The day before".to_owned(),
            });
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
            let eve = h.engine.marker.last_good.clone().expect("a save");
            for skip in [false, true] {
                h.load(&eve);
                h.one_piece_a_slice();
                let reply = h.ask(Request::RunUntil {
                    minute: first.minutes(),
                    skip,
                    stop_on: 0,
                });
                assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
                // Stopped after the day's step of that midnight, the time asked for already read
                // on the clock and the month's work still due: it has not arrived.
                h.tick_until(|e| e.world.as_ref().is_some_and(|w| w.sim.now() == first));
                assert!(h.sim().part_way() && h.engine.run_ahead.is_some());
                h.tick_until(|e| e.run_ahead.is_none());
                assert_eq!(h.sim().now(), first, "skip {skip}: not a minute further");
                assert!(h.sim().rests_at_midnight() && h.sim().paused());
                assert!(!h.sim().is_dirty(), "saved there");

                let mut whole = persist::load(&h.dir.path().join(&eve), &content).expect("loads");
                let restore = skip.then(|| whole.begin_skip());
                whole.advance_minutes(day).expect("advances");
                if let Some(restore) = restore {
                    whole.end_skip(restore);
                }
                let differ: Vec<String> = persist::encode_sections(&whole)
                    .iter()
                    .zip(&persist::encode_sections(h.sim()))
                    .filter(|(a, b)| a.tag != persist::SECTION_META && a.bytes != b.bytes)
                    .map(|(a, _)| format!("{} {}", a.tag, a.index))
                    .collect();
                assert!(
                    differ.is_empty(),
                    "skip {skip}: sections differ: {differ:?}"
                );
            }
        }
    }

    #[test]
    fn running_ahead_at_max_is_saved_and_ended_only_at_its_midnights() {
        let mut h = Harness::new(None, None);
        h.create("Midnights");
        h.sim_mut().advance_to_midnight().expect("advances");
        h.set_clock(true, civ_sim::SPEED_MAX);
        assert_eq!(h.sim().mode(), Mode::Accelerated);
        h.one_piece_a_slice();
        let run = |h: &mut Harness| {
            let minute = h.minute() + 30 * civ_core::time::MINUTES_PER_DAY;
            let reply = h.ask(Request::RunUntil {
                minute,
                skip: false,
                stop_on: 0,
            });
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        };
        run(&mut h);
        h.tick_into_a_minute();
        // An autosave due during the day is made at its midnight, and the run goes on.
        let midnight = h.minute() + h.sim().minutes_to_midnight();
        h.engine.config.autosave_interval = Duration::ZERO;
        h.tick_until(|e| e.world.as_ref().is_some_and(|w| !w.sim.is_dirty()));
        assert_eq!(h.minute(), midnight);
        assert!(h.engine.run_ahead.is_some());
        h.engine.config.autosave_interval = Duration::from_secs(3600);

        // A speed the clock does not take changes nothing.
        h.tick_into_a_minute();
        let refused = h.ask(Request::SetClock {
            paused: false,
            speed: -1.0,
        });
        assert_eq!(error_code(&refused), Some(wire::ErrorCode::BadRequest));
        // One it takes is answered at once, and takes effect at the day's midnight.
        let (at, midnight) = (h.minute(), h.minute() + h.sim().minutes_to_midnight());
        h.set_clock(false, civ_sim::SPEED_1X);
        assert!(h.engine.run_ahead.is_some() && h.minute() == at);
        h.tick_until(|e| e.run_ahead.is_none());
        assert_eq!(h.minute(), midnight);
        assert!(!h.sim().paused() && !h.sim().is_dirty());
        assert_eq!(h.sim().speed(), civ_sim::SPEED_1X);
        assert_eq!(h.sim().mode(), Mode::Detailed);

        // So does a cancel.
        h.set_clock(true, civ_sim::SPEED_MAX);
        run(&mut h);
        h.tick_into_a_minute();
        let midnight = h.minute() + h.sim().minutes_to_midnight();
        assert!(matches!(h.ask(Request::CancelTask), Reply::Response(_)));
        h.tick_until(|e| e.run_ahead.is_none());
        assert_eq!(h.minute(), midnight);
        assert!(h.sim().paused() && h.sim().rests_at_midnight());
    }

    #[test]
    fn a_run_to_a_time_passed_by_an_accelerated_day_ends_at_its_midnight_a_months_too() {
        let mut h = Harness::new(None, None);
        h.create("Last of March");
        let first = SimTime::from_date(1, 4, 1, 0, 0).expect("a date");
        let minutes = first.minutes() - civ_core::time::MINUTES_PER_DAY - h.minute();
        h.sim_mut().advance_minutes(minutes).expect("advances");
        // An hour into an Accelerated day, and 1x from its midnight, which begins a month.
        h.set_clock(true, civ_sim::SPEED_MAX);
        h.sim_mut().advance_minutes(60).expect("advances");
        h.set_clock(true, civ_sim::SPEED_1X);
        assert_eq!(h.sim().mode(), Mode::Accelerated);
        h.one_piece_a_slice();
        let reply = h.ask(Request::RunUntil {
            minute: first.minutes() - 12 * 60,
            skip: false,
            stop_on: 0,
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        // The day is lived past the noon asked for, to its midnight, and stopped there before its
        // month's work. The speed chosen waits for the new day, which begins behind that work.
        h.tick_until(|e| e.world.as_ref().is_some_and(|w| w.sim.now() == first));
        assert!(h.sim().part_way() && h.engine.run_ahead.is_some());
        assert_eq!(h.sim().mode(), Mode::Accelerated);
        // One more slice does the month's work and arrives, at a Detailed speed by now.
        h.engine.tick(Duration::from_millis(100));
        h.engine.tick(Duration::from_millis(100));
        assert!(h.engine.run_ahead.is_none());
        assert_eq!(h.sim().now(), first);
        assert_eq!(h.sim().mode(), Mode::Detailed);
        assert!(h.sim().rests_at_midnight() && h.sim().paused());
    }

    #[test]
    fn a_world_whose_minute_never_ends_is_paused_told_of_and_saved_as_it_stands() {
        let mut h = Harness::new(None, None);
        h.create("Endless");
        h.one_piece_a_slice();
        let stop_it = |h: &mut Harness| {
            // Two things in one minute are taken for a minute without end.
            h.sim_mut().set_event_limit_for_tests(1);
            h.set_clock(false, civ_sim::MAX_DETAILED_SPEED);
            h.tick_until(|e| e.world.as_ref().is_some_and(|w| w.sim.stuck()));
            assert!(h.sim().paused());
            assert!(!h.engine.has_work(), "it is not tried again unasked");
        };
        stop_it(&mut h);
        let said = h.engine.last_error.clone().unwrap_or_default();
        assert!(
            said.contains("The clock stopped") && said.contains("can still be saved"),
            "{said}"
        );
        // It is not changed there, but it is saved by hand, and the save says what it holds.
        let refused = h.ask(Request::Drought {
            months: 3,
            depth: 1.0,
        });
        assert_eq!(error_code(&refused), Some(wire::ErrorCode::BadRequest));
        let at = h.minute();
        let reply = h.ask(Request::SaveWorld {
            label: "Stuck".to_owned(),
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        let told = h.engine.history.lock().expect("history");
        assert!(
            told.iter()
                .any(|e| e.text.starts_with("Saved") && e.text.contains("part way"))
        );
        drop(told);
        // That save loads and lives on.
        let saved = h.files()[0].clone();
        h.load(&saved);
        assert_eq!(h.minute(), at);
        h.sim_mut().advance_minutes(60).expect("lives on");
        // It is saved too when it is left for another world, and when the host ends.
        stop_it(&mut h);
        let before = h.files().len();
        h.load(&saved);
        assert_eq!(h.files().len(), before + 1, "saved before the switch");
        stop_it(&mut h);
        h.engine.shutdown();
        assert!(!h.sim().is_dirty(), "saved on the way out");
    }

    /// The number the snapshot now published gives the knowledge page.
    fn knowledge_number(h: &Harness) -> u64 {
        let out = h.engine.snapshot_rx.borrow().clone();
        flatbuffers::root::<wire::Snapshot>(out.payload(false))
            .expect("decodes")
            .knowledge_rev()
    }

    #[test]
    fn a_technique_taught_while_paused_shows_on_the_knowledge_page() {
        let mut h = Harness::new(None, None);
        h.create("Taught");
        // The last technique, of which nobody has heard, to three people in turn.
        let (technique, people) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            let last = sim.rules().catalog.techniques.len() - 1;
            let people: Vec<u64> = sim
                .people()
                .people
                .iter()
                .map(|(_, p)| p)
                .filter(|p| p.knows.iter().all(|k| usize::from(k.technique) != last))
                .map(|p| p.id.get())
                .take(3)
                .collect();
            (last as u32, people)
        };
        let clock = |h: &mut Harness, paused: bool| {
            let reply = h.ask(Request::SetClock {
                paused,
                speed: 60.0,
            });
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
            h.engine.publish_if_due();
        };
        let teach = |h: &mut Harness, person: u64| {
            let reply = h.ask(Request::IntroduceTechnique {
                person,
                technique,
                aware_only: false,
            });
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
            h.engine.publish();
        };
        let known_by = |h: &mut Harness| -> u32 {
            let Reply::Response(bytes) = h.ask(Request::GetKnowledge) else {
                panic!("the page is answered");
            };
            let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
            let page = response.body_as_knowledge().expect("the knowledge page");
            page.settlements()
                .expect("settlements")
                .iter()
                .flat_map(|s| s.techniques().expect("techniques").iter())
                .filter(|t| u32::from(t.technique()) == technique)
                .filter_map(|t| t.knowers())
                .map(|k| k.len() as u32)
                .sum()
        };
        clock(&mut h, true);
        let before = knowledge_number(&h);
        teach(&mut h, people[0]);
        let taught = knowledge_number(&h);
        assert_ne!(
            taught, before,
            "an open page is told to ask again, though no time passes"
        );
        assert_eq!(known_by(&mut h), 1, "and finds who knows it");
        // While the clock runs too: a command is told at once, not at the next hour.
        clock(&mut h, false);
        let running = knowledge_number(&h);
        teach(&mut h, people[1]);
        assert_ne!(knowledge_number(&h), running);
        assert_eq!(known_by(&mut h), 2);
        // What changes without a command waits for the hour, or for a pause.
        let id = civ_core::PermanentId::from_raw(people[2]).expect("an id");
        let name = content().catalog.techniques[technique as usize].id.clone();
        let hour = knowledge_number(&h);
        let world = h.engine.world.as_mut().expect("a world");
        world
            .sim
            .introduce_technique(id, &name, false)
            .expect("learnt");
        h.engine.publish();
        assert_eq!(knowledge_number(&h), hour, "the hour's number stands");
        clock(&mut h, true);
        assert_ne!(knowledge_number(&h), hour, "a pause tells the present");
        assert_eq!(known_by(&mut h), 3);
    }

    #[test]
    fn the_observer_can_send_a_family() {
        let mut h = Harness::new(None, None);
        h.create("Families");
        let (hearth, before) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            (sim.land().settlements[0].hearth_m, sim.people().living())
        };
        let reply = h.ask(Request::SpawnFamily {
            at: hearth,
            families: 1,
        });
        let Reply::Response(ack) = reply else {
            panic!("a family arrives: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(message.starts_with("A family of "), "{message}");
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        assert!(sim.people().living() > before);
        assert_eq!(
            error_code(&h.ask(Request::SpawnFamily {
                at: (-1.0, -1.0),
                families: 1
            })),
            Some(wire::ErrorCode::BadRequest)
        );

        let households = |h: &Harness| {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            sim.people().households.len()
        };
        let before = households(&h);
        let reply = h.ask(Request::SpawnFamily {
            at: hearth,
            families: 3,
        });
        let Reply::Response(ack) = reply else {
            panic!("three families arrive: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(message.starts_with("3 families, "), "{message}");
        assert_eq!(households(&h), before + 3);
        assert_eq!(
            error_code(&h.ask(Request::SpawnFamily {
                at: hearth,
                families: civ_agents::MAX_SPAWN_FAMILIES + 1
            })),
            Some(wire::ErrorCode::BadRequest),
            "no more than the host allows at once"
        );
        assert_eq!(households(&h), before + 3);
    }

    #[test]
    fn the_earthworks_are_read_with_the_tiles_they_changed() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetEarthworks)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Earthworks");
        let (rev, tiles_x, works) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            (
                frames::earthworks::earthworks_rev(sim),
                sim.map().width.div_ceil(civ_land::earth::DELTA_TILE),
                sim.land().earthworks.len(),
            )
        };
        let Reply::Response(payload) = h.ask(Request::GetEarthworks) else {
            panic!("the earthworks are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_earthworks().expect("earthworks");
        assert_eq!(list.rev(), rev);
        assert_eq!(list.tile_cells(), civ_land::earth::DELTA_TILE);
        assert_eq!(list.tiles_x(), tiles_x);
        let listed = list.works().expect("a list");
        assert_eq!(listed.len(), works);
        assert!(
            listed
                .iter()
                .all(|w| !w.words().unwrap_or_default().is_empty())
        );
    }

    #[test]
    fn the_ways_are_read_with_their_stretches_rank_and_keeper() {
        use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetWays)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Ways");
        let read = |h: &mut Harness| {
            let Reply::Response(payload) = h.ask(Request::GetWays) else {
                panic!("the ways are read");
            };
            payload
        };
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_ways().expect("ways");
        assert_eq!(list.rev(), 0);
        assert_eq!(list.ways().map_or(0, |l| l.len()), 0);
        // A lane of ten cells eastward, cleared by the first household today, laid by hand.
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        let household = sim
            .people()
            .households
            .iter()
            .map(|(_, x)| x.id)
            .min()
            .expect("a household");
        let id = sim.allocate_id_for_tests();
        let (w, today) = (sim.map().width, sim.now().day_index());
        let cells: Vec<u32> = (0..10).map(|k| 40 * w + 40 + k).collect();
        sim.land_mut_for_tests().ways.add(Way {
            id,
            begun: today,
            segments: vec![Segment {
                cells,
                corridor_m: 4.0,
                built_m: 1.5,
                usable_m: 1.5,
                surface: Surface::Cleared,
                keeper: Keeper::Household(household),
                kept: today,
            }],
            modes: WALK,
            trips: 0.0,
            trips_day: today,
            rank: Rank::Lane,
            track: None,
        });
        let rev = frames::ways::ways_rev(sim);
        assert_ne!(rev, 0);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_ways().expect("ways");
        assert_eq!(list.rev(), rev);
        let way = list.ways().expect("a list").get(0);
        assert_eq!((way.id(), way.rank(), way.modes()), (id.get(), 0, 1));
        assert_eq!(way.rank_name(), Some("lane"));
        let words = way.words().unwrap_or_default();
        assert!(words.starts_with("Lane of 72 m, 1.5 m wide"), "{words}");
        let s = way.segments().expect("its stretches").get(0);
        // A straight line keeps only its ends.
        assert_eq!(s.points().map_or(0, |p| p.len()), 4);
        assert_eq!((s.usable_m(), s.corridor_m()), (1.5, 4.0));
        assert_eq!(s.surface(), Some("cleared ground"));
        assert!((s.condition() - 1.0).abs() < 1e-6);
        assert!(s.keeper().unwrap_or_default().ends_with("'s household"));
    }

    #[test]
    fn the_boats_and_carts_are_read_with_whose_they_are_and_how_far_made() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetVehicles)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Vehicles");
        let read = |h: &mut Harness| {
            let Reply::Response(payload) = h.ask(Request::GetVehicles) else {
                panic!("the vehicles are read");
            };
            payload
        };
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_vehicles().expect("vehicles");
        assert_eq!(list.rev(), 0);
        assert_eq!(list.vehicles().map_or(0, |l| l.len()), 0);
        // A dugout made and half worn, and a handcart 12 hours into its 40, both of the first
        // household and at its door.
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        let household = sim
            .people()
            .households
            .iter()
            .map(|(_, x)| x.id)
            .min()
            .expect("a household");
        let door = civ_agents::population::cell_of(
            sim.map(),
            sim.people().household(household).expect("it").home,
        ) as u32;
        let index = |sim: &civ_sim::Sim, id: &str| {
            sim.rules().catalog.vehicle_index(id).expect("in the core") as u16
        };
        let (dugout, handcart) = (
            index(sim, "core:vehicle/dugout"),
            index(sim, "core:vehicle/handcart"),
        );
        let (boat, cart) = (sim.allocate_id_for_tests(), sim.allocate_id_for_tests());
        let today = sim.now().day_index();
        let one = |id, vehicle, wear, labour_h, work_h| civ_land::boats::Boat {
            id,
            vehicle,
            owner: household,
            at: door,
            made: today,
            wear,
            labour_h,
            work_h,
            saves_h_year: 0.0,
            crew: (0, 0),
        };
        let land = sim.land_mut_for_tests();
        land.boats.list.push(one(boat, dugout, 0.5, 0.0, 0.0));
        land.boats.changed();
        land.carts.list.push(one(cart, handcart, 0.0, 40.0, 12.0));
        land.carts.changed();
        let rev = frames::vehicles::vehicles_rev(sim);
        assert_ne!(rev, 0);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_vehicles().expect("vehicles");
        assert_eq!(list.rev(), rev);
        let all = list.vehicles().expect("a list");
        assert_eq!(all.len(), 2);
        let (b, c) = (all.get(0), all.get(1));
        assert_eq!(
            (b.id(), b.mode(), b.name()),
            (boat.get(), 0, Some("Dugout"))
        );
        assert_eq!((c.id(), c.mode()), (cart.get(), 1));
        assert_eq!((b.made(), b.out_with(), b.load_kg()), (1.0, 0, 0.0));
        assert!((c.made() - 0.3).abs() < 1e-6 && b.wear() == 0.5);
        assert_eq!(b.owner(), household.get());
        let words = |v: wire::VehicleInfo| v.words().unwrap_or_default().to_owned();
        assert!(
            words(b).ends_with("dugout, made in year 1, half worn"),
            "{}",
            words(b)
        );
        assert!(
            words(c).ends_with("handcart, being made: 12 of 40 hours' work done"),
            "{}",
            words(c)
        );
    }

    #[test]
    fn the_land_map_is_read_from_what_was_recorded_and_changes_nothing() {
        // M8c slice CX (ADR-0030 §1): every plot, labelled paid, reckoned or nothing recorded,
        // drawn from what was recorded; reading it changes no digest.
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetLand)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Land");
        h.engine
            .world
            .as_mut()
            .expect("a world")
            .sim
            .advance_minutes(20 * 1440)
            .expect("lives");
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        let before: Vec<_> = civ_sim::persist::encode_sections(sim)
            .into_iter()
            .map(|s| s.bytes)
            .collect();
        let Reply::Response(payload) = h.ask(Request::GetLand) else {
            panic!("the land map is read");
        };
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        let after: Vec<_> = civ_sim::persist::encode_sections(sim)
            .into_iter()
            .map(|s| s.bytes)
            .collect();
        assert_eq!(before, after, "reading the land map changes nothing");
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let land = response.body_as_land().expect("land");
        assert_eq!(land.rev(), frames::land::land_rev(sim));
        let plots = land.plots().expect("plots");
        assert_eq!(plots.len(), sim.land().plots.len());
        assert!(!plots.is_empty(), "homes were laid");
        assert!(
            plots.iter().any(|p| p.weighed() > 0),
            "a plot chosen by its receipt"
        );
        for (p, q) in plots.iter().zip(&sim.land().plots) {
            assert_eq!(p.weighed(), q.receipt.map_or(0, |r| r.weighed));
            assert_eq!(p.paid_kcal(), frames::land::paid_kcal(sim, q) as f32);
        }
    }

    #[test]
    fn the_plans_are_read_in_their_layers_with_what_stands_on_them() {
        use civ_agents::polity::{Encroachment, IssueKind, LawStatus};
        use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetPlans)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Plans");
        let read = |h: &mut Harness| {
            let Reply::Response(payload) = h.ask(Request::GetPlans) else {
                panic!("the plans are read");
            };
            payload
        };
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_plans().expect("plans");
        assert_eq!(list.rev(), 0);
        assert_eq!(list.plans().map_or(0, |l| l.len()), 0);
        // Two days on, someone of the first household puts the first layout forward.
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        sim.advance_minutes(2 * 24 * 60).expect("lives");
        let settlement = sim.land().settlements[0].id;
        let (household, sponsor) = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
            .map(|(_, x)| (x.id, x.members[0]))
            .min()
            .expect("a household");
        let law = sim
            .with_ctx_for_tests(|pop, ctx| {
                pop.propose_plan_for_tests(ctx, settlement, sponsor, 0, IssueKind::NoGround)
            })
            .expect("a plan put forward");
        let proposed = frames::plans::plans_rev(sim);
        assert_ne!(proposed, 0);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_plans().expect("plans");
        assert_eq!(list.rev(), proposed);
        let all = list.plans().expect("a list");
        assert_eq!(all.len(), 1);
        let p = all.get(0);
        assert_eq!((p.law(), p.version(), p.in_force()), (law.get(), 1, false));
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        let pi = sim
            .people()
            .polities
            .iter()
            .position(|x| x.holds(Some(settlement)))
            .expect("its polity");
        let laid = sim.people().polities[pi]
            .plan_of(law)
            .expect("its plan")
            .layout
            .clone();
        let n = |v: Option<flatbuffers::Vector<'_, wire::PlanRect>>| v.map_or(0, |v| v.len());
        assert_eq!(n(p.streets()), laid.streets.len());
        assert_eq!(n(p.sites()), laid.sites.len());
        assert_eq!(n(p.parcels()), laid.parcels.len());
        assert!(n(p.parcels()) > 0);
        assert_eq!(n(p.occupied()), 0);
        let first = laid.parcels[0].rect;
        let r = p.parcels().expect("parcels").get(0);
        assert_eq!(
            (r.x(), r.y(), r.w(), r.h()),
            (
                first.x as f32 / 100.0,
                first.y as f32 / 100.0,
                first.w as f32 / 100.0,
                first.h as f32 / 100.0
            )
        );
        let words = p.words().unwrap_or_default().to_owned();
        assert!(
            words.contains("version 1") && words.ends_with("put forward"),
            "{words}"
        );
        // A way laid over reserved ground: one cell whose centre lies on a street or the square.
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        let map = sim.map();
        let on = |r: &civ_land::RectCm, c: u32| {
            let (x, y) = civ_agents::population::cell_centre(map, c as usize);
            let (x, y) = (f64::from(x) * 100.0, f64::from(y) * 100.0);
            x >= f64::from(r.x)
                && x < f64::from(r.x + r.w)
                && y >= f64::from(r.y)
                && y < f64::from(r.y + r.h)
        };
        let cell = laid
            .streets
            .iter()
            .chain(laid.sites.iter().map(|s| &s.rect))
            .find_map(|r| {
                let (x0, y0) = (r.x as f32 / 100.0, r.y as f32 / 100.0);
                let (x1, y1) = (x0 + r.w as f32 / 100.0, y0 + r.h as f32 / 100.0);
                let step = map.cell_size_m / 2.0;
                let mut y = y0;
                while y < y1 {
                    let mut x = x0;
                    while x < x1 {
                        let c = civ_agents::population::cell_of(map, (x, y)) as u32;
                        if on(r, c) {
                            return Some(c);
                        }
                        x += step;
                    }
                    y += step;
                }
                None
            })
            .expect("a cell on reserved ground");
        let (id, today) = (sim.allocate_id_for_tests(), sim.now().day_index());
        sim.land_mut_for_tests().ways.add(Way {
            id,
            begun: today,
            segments: vec![Segment {
                cells: vec![cell],
                corridor_m: 4.0,
                built_m: 1.5,
                usable_m: 1.5,
                surface: Surface::Cleared,
                keeper: Keeper::Household(household),
                kept: today,
            }],
            modes: WALK,
            trips: 0.0,
            trips_day: today,
            rank: Rank::Lane,
            track: None,
        });
        assert_ne!(frames::plans::plans_rev(sim), proposed);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let p = response
            .body_as_plans()
            .and_then(|l| l.plans())
            .expect("a list")
            .get(0);
        assert!(n(p.built()) >= 1);
        let words = p.words().unwrap_or_default().to_owned();
        assert!(words.contains("; a way already runs over "), "{words}");
        // In force, with a building of the household's standing on one of its streets.
        let street = *laid.streets.first().expect("a street");
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        let building = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.standing())
            .map(|b| (b.id, b.plot))
            .expect("a building");
        {
            let land = sim.land_mut_for_tests();
            let q = land
                .plots
                .iter_mut()
                .find(|q| q.id == building.1)
                .expect("its plot");
            q.rect.x = street.x;
            q.rect.y = street.y;
        }
        let day = sim.now().day_index();
        {
            let polity = &mut sim.people_mut_for_tests().polities[pi];
            polity.law_mut(law).expect("the law").status = LawStatus::InForce;
            polity.encroachments.push(Encroachment {
                day,
                law,
                household,
                building: building.0,
                seen_by: Vec::new(),
                order: None,
            });
        }
        let rev = frames::plans::plans_rev(sim);
        assert!(rev != 0 && rev != proposed);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let p = response
            .body_as_plans()
            .and_then(|l| l.plans())
            .expect("a list")
            .get(0);
        assert!(p.in_force());
        assert_eq!(n(p.occupied()), 1);
        let words = p.words().unwrap_or_default().to_owned();
        assert!(
            words.contains(", in force")
                && words.ends_with("; 1 building stands on its reserved ground"),
            "{words}"
        );
        // Its sponsor keeps it, and none of its parcels is given yet (M8c slice CU).
        assert!(words.contains(", in force; kept by "), "{words}");
        assert!(words.contains("; 0 of "), "{words}");
    }

    #[test]
    fn the_crossings_are_read_with_their_state_in_words() {
        use civ_land::crossings::{Crossing, CrossingOwner, CrossingState};
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetCrossings)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Crossings");
        let read = |h: &mut Harness| {
            let Reply::Response(payload) = h.ask(Request::GetCrossings) else {
                panic!("the crossings are read");
            };
            payload
        };
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_crossings().expect("crossings");
        assert_eq!(list.rev(), 0);
        assert_eq!(list.crossings().map_or(0, |l| l.len()), 0);
        // A log being built by the first household, laid by hand.
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        let household = sim
            .people()
            .households
            .iter()
            .map(|(_, x)| x.id)
            .min()
            .expect("a household");
        let system = sim
            .rules()
            .catalog
            .bridge_index("core:bridge/log_beam")
            .expect("a log footbridge") as u16;
        let bearing_m = sim.rules().catalog.bridges[usize::from(system)].bearing_m as f32;
        let id = sim.allocate_id_for_tests();
        let (w, now) = (sim.map().width, sim.now());
        let cell = 40 * w + 40;
        sim.land_mut_for_tests().crossings.list.push(Crossing {
            id,
            system,
            banks: [cell - 1, cell + 1],
            cells: vec![cell],
            span_m: 3.0,
            members: 2,
            diameter_cm: 20.0,
            quality: 0.0,
            loss: 0.0,
            owner: CrossingOwner::Household(household),
            labour_h: 72.0,
            skill_h: 0.0,
            begun: now,
            state: CrossingState::Building { work_h: 18.0 },
            shares: Vec::new(),
            crew: (0, 0),
        });
        let rev = frames::crossings::crossings_rev(sim);
        assert_ne!(rev, 0);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let list = response.body_as_crossings().expect("crossings");
        assert_eq!(list.rev(), rev);
        let c = list.crossings().expect("a list").get(0);
        assert_eq!((c.id(), c.state(), c.owner_kind()), (id.get(), 0, 0));
        assert_eq!(c.owner(), household.get());
        assert_eq!(c.system(), Some("Log footbridge"));
        assert!(c.ax() < c.bx() && (c.ay() - c.by()).abs() < 1e-3);
        // Its members are the span and a bearing on either bank long.
        assert!((c.length_m() - (3.0 + 2.0 * bearing_m)).abs() < 1e-4);
        let words = c.words().unwrap_or_default();
        assert!(
            words.contains("log footbridge, being built: 25% of 72 hours"),
            "{words}"
        );
    }

    #[test]
    fn the_water_is_read_with_its_wells_in_words_and_a_household_s_draws_in_the_inspector() {
        use civ_agents::uses::{Place, Worked};
        use civ_land::fields::RectCm;
        use civ_land::wells::{Well, WellState};
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetWater)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Water");
        let read = |h: &mut Harness| {
            let Reply::Response(payload) = h.ask(Request::GetWater) else {
                panic!("the water is read");
            };
            payload
        };
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let water = response.body_as_water().expect("water");
        assert_eq!(water.wells().map_or(0, |l| l.len()), 0);
        assert!(water.flow() > 0.0);
        let before = water.rev();
        // An open well of the first household, its water standing at the water table, and one
        // load drawn there and two at a bank today.
        let sim = &mut h.engine.world.as_mut().expect("a world").sim;
        let household = sim
            .people()
            .households
            .iter()
            .map(|(_, x)| x.id)
            .min()
            .expect("a household");
        let (person, settlement) = {
            let x = sim.people().household(household).expect("the household");
            (x.members[0], x.settlement.expect("a settlement"))
        };
        let system = sim
            .rules()
            .catalog
            .well_index("core:well/timber_lined")
            .expect("a timber-lined well");
        let id = sim.allocate_id_for_tests();
        let (w, now) = (sim.map().width, sim.now());
        let cell = 40 * w + 40;
        let (cx, cy) = civ_agents::population::cell_centre(sim.map(), cell as usize);
        let ground = sim.map().elevation[cell as usize];
        let head = sim.land().ground_water(cell as usize, w, 0.6, 50.0).0;
        let depth = (f64::from(ground) - head + 1.0) as f32;
        sim.land_mut_for_tests().wells.list.push(Well {
            id,
            system,
            cell,
            rect: RectCm {
                x: (cx * 100.0) as i32 - 75,
                y: (cy * 100.0) as i32 - 75,
                w: 150,
                h: 150,
            },
            household,
            polity: None,
            ground_m: ground,
            depth_m: depth,
            target_m: depth,
            work_h: 100.0,
            skill_h: 100.0,
            quality: 0.6,
            loss: 0.1,
            mend_h: 0.0,
            cover_h: 0.0,
            covered: false,
            worth: 1.0,
            level_m: head,
            level_at: now,
            drawn_l: 0.0,
            begun: now,
            state: WellState::Open { since: now },
            crew: (0, 0),
        });
        let bank = cell + 3;
        for place in [
            Place::Source(cell),
            Place::Source(bank),
            Place::Source(bank),
        ] {
            sim.people_mut_for_tests().uses.worked(Worked {
                place,
                day: now.day_index(),
                household,
                settlement,
                kcal: 0.0,
                person: Some(person),
            });
        }
        let rev = frames::water::water_rev(sim);
        assert_ne!(rev, 0);
        assert_ne!(rev, before);
        let payload = read(&mut h);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let water = response.body_as_water().expect("water");
        assert_eq!(water.rev(), rev);
        let well = water.wells().expect("a list").get(0);
        assert_eq!((well.id(), well.state()), (id.get(), 1));
        assert_eq!(well.household(), household.get());
        assert_eq!(well.system(), Some("Timber-lined well"));
        assert!((well.water_m() - 1.0).abs() < 1e-3, "{}", well.water_m());
        let words = well.words().unwrap_or_default();
        assert!(
            words.contains("timber-lined well, open since year 1"),
            "{words}"
        );
        assert!(
            words.contains("1.0 m of water standing") && words.contains("a tenth of its lining"),
            "{words}"
        );
        let banks = water.banks().expect("banks");
        assert_eq!(banks.len(), 1);
        assert_eq!(banks.get(0).trips(), 2);
        // The inspector tells where the household went for water today.
        let Reply::Response(payload) = h.ask(Request::GetPerson {
            id: person.get(),
            decisions: 0,
        }) else {
            panic!("the person is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let info = response.body_as_person_info().expect("a person");
        let words = info.water().unwrap_or_default();
        assert!(
            words.starts_with(
                "Their household went for water 3 times today: twice to the water's edge, \
                 once to its own well; each of them uses"
            ),
            "{words}"
        );
    }

    #[test]
    fn the_weather_is_read_month_by_month_and_told_on_the_clock() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetWeather)),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Weather");
        let (rev, months) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            (
                frames::weather::weather_rev(sim),
                sim.land().weather.months.len(),
            )
        };
        let Reply::Response(payload) = h.ask(Request::GetWeather) else {
            panic!("the weather is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let report = response.body_as_weather_report().expect("a weather report");
        assert_eq!(report.rev(), rev);
        assert!(rev > 0);
        let listed = report.months().expect("months");
        // A new world has lived the year before its founding: twelve months or more.
        assert_eq!(listed.len(), months);
        assert!(months >= 12);
        assert!(listed.iter().all(|m| m.usual_mm() > 0.0 && m.days() > 0));
        let today = report.today().expect("today");
        assert!(today.words().unwrap_or_default().contains("°C"));
        // Wire 1.25: the snow line, infinitely high when snow lies nowhere.
        let line = h
            .engine
            .world
            .as_ref()
            .expect("a world")
            .sim
            .land()
            .weather
            .snow_line_m();
        assert_eq!(f64::from(today.snow_line_m()), line as f32 as f64);
    }

    #[test]
    fn the_observer_can_lay_down_a_deposit_and_read_them_all() {
        let mut h = Harness::new(None, None);
        h.create("Deposits");
        let (hearth, before) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            (
                sim.land().settlements[0].hearth_m,
                sim.land().deposits.len(),
            )
        };
        let reply = h.ask(Request::PlaceDeposit {
            at: hearth,
            good: "core:good/clay".to_owned(),
            radius_m: 8.0,
            exposed: true,
        });
        let Reply::Response(ack) = reply else {
            panic!("clay is laid down: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert_eq!(
            message,
            "The observer laid down clay showing at the surface"
        );
        assert_eq!(
            error_code(&h.ask(Request::PlaceDeposit {
                at: hearth,
                good: "core:good/nothing".to_owned(),
                radius_m: 8.0,
                exposed: true,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        let Reply::Response(payload) = h.ask(Request::GetDeposits) else {
            panic!("the deposits are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let deposits = response.body_as_deposits().expect("deposits");
        let list = deposits.deposits().expect("a list");
        assert_eq!(list.len(), before + 1);
        let laid = list.get(list.len() - 1);
        assert!(laid.exposed());
        assert!((laid.radius_m() - 8.0).abs() < 1e-6);
        assert!((laid.x() - hearth.0).abs() < 0.01 && (laid.y() - hearth.1).abs() < 0.01);
        assert!(laid.left_kg() > 0.0);
        assert_ne!(deposits.rev(), 0);
        // The observer takes it out of the ground again: the page says what was removed, and a
        // second removal, or one of what is not a deposit, is refused.
        let (id, left, rev) = (laid.id(), laid.left_kg(), deposits.rev());
        let Reply::Response(ack) = h.ask(Request::RemoveDeposit { deposit: id }) else {
            panic!("the clay is removed");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(
            message.starts_with(&format!("The observer took the {left:.0} kg of clay left "))
                && message.ends_with(" out of the ground"),
            "{message}"
        );
        assert_eq!(
            error_code(&h.ask(Request::RemoveDeposit { deposit: id })),
            Some(wire::ErrorCode::BadRequest)
        );
        assert_eq!(
            error_code(&h.ask(Request::RemoveDeposit { deposit: 0 })),
            Some(wire::ErrorCode::NotFound)
        );
        let Reply::Response(payload) = h.ask(Request::GetDeposits) else {
            panic!("the deposits are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let deposits = response.body_as_deposits().expect("deposits");
        let list = deposits.deposits().expect("a list");
        let removed = list.iter().find(|d| d.id() == id).expect("the body stays");
        assert_eq!(removed.left_kg(), 0.0);
        assert!((removed.removed_kg() - left).abs() < 1e-6);
        assert_ne!(deposits.rev(), rev, "the revision tells of the removal");
    }

    #[test]
    fn the_observer_can_tell_someone_of_an_ideology_but_not_whisper_what_is_not_news() {
        let mut h = Harness::new(None, None);
        h.create("Influences");
        let person = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            let now = sim.now();
            let grown = sim.rules().people.family.independent_age;
            sim.people()
                .people
                .iter()
                .map(|(_, p)| p)
                .filter(|p| p.age_years(now) >= grown)
                .filter(|p| !sim.people().ideologies.holds(p.id, 0))
                .map(|p| p.id.get())
                .min()
                .expect("an adult")
        };
        let reply = h.ask(Request::TellOfIdeology {
            person,
            ideology: 0,
        });
        let Reply::Response(ack) = reply else {
            panic!("told: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(message.contains("heard of"), "{message}");
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        assert_eq!(sim.people().influences.list.len(), 1);
        assert_eq!(
            error_code(&h.ask(Request::Whisper {
                person,
                claim: 9_999,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        assert_eq!(
            error_code(&h.ask(Request::TellOfIdeology {
                person,
                ideology: 999,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        // A blessing, and an agitator sent to the hearth.
        let Reply::Response(_) = h.ask(Request::Bless {
            person,
            curse: false,
            days: 30,
            share: 0.25,
        }) else {
            panic!("blessed");
        };
        assert_eq!(
            error_code(&h.ask(Request::Bless {
                person,
                curse: true,
                days: 30,
                share: 0.75,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        let hearth = h
            .engine
            .world
            .as_ref()
            .expect("a world")
            .sim
            .land()
            .settlements[0]
            .hearth_m;
        let reply = h.ask(Request::SendAgitator {
            at: hearth,
            ideology: 0,
        });
        let Reply::Response(ack) = reply else {
            panic!("sent: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(message.contains("who holds to"), "{message}");
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        assert_eq!(sim.people().influences.list.len(), 3);
        // A migration wave to the hearth: refused outside its ranges, else the first come at once.
        assert_eq!(
            error_code(&h.ask(Request::SendWave {
                at: hearth,
                households: 51,
                days: 1,
                months: 6,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        let reply = h.ask(Request::SendWave {
            at: hearth,
            households: 6,
            days: 2,
            months: 6,
        });
        let Reply::Response(ack) = reply else {
            panic!("sent: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(
            message.starts_with("A wave of 6 households: 3 ") && message.contains("3 more"),
            "{message}"
        );
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        assert_eq!(sim.people().influences.list.len(), 4);
        assert_eq!(sim.people().influences.waves.len(), 1);
    }

    #[test]
    fn the_observer_can_bring_a_disease_to_someone_once_and_the_inspector_tells_of_it() {
        let mut h = Harness::new(None, None);
        h.create("Sickness");
        let (person, cholera) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            let person = sim
                .people()
                .people
                .iter()
                .map(|(_, p)| p.id.get())
                .min()
                .expect("someone");
            let cholera = sim
                .rules()
                .catalog
                .disease_index("core:disease/cholera")
                .expect("cholera in the core content");
            (person, u32::try_from(cholera).expect("a small index"))
        };
        let reply = h.ask(Request::Plague {
            person,
            disease: cholera,
        });
        let Reply::Response(ack) = reply else {
            panic!("brought: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(
            message.ends_with("has cholera, as if they took it elsewhere"),
            "{message}"
        );
        // Someone already infected cannot be given it again; nor can nobody, nor a disease the
        // content does not have.
        assert_eq!(
            error_code(&h.ask(Request::Plague {
                person,
                disease: cholera,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        assert_eq!(
            error_code(&h.ask(Request::Plague {
                person: 0,
                disease: cholera,
            })),
            Some(wire::ErrorCode::NotFound)
        );
        assert_eq!(
            error_code(&h.ask(Request::Plague {
                person,
                disease: 999,
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        let Reply::Response(payload) = h.ask(Request::GetPerson {
            id: person,
            decisions: 0,
        }) else {
            panic!("the person is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let info = response.body_as_person_info().expect("a person");
        let lines: Vec<&str> = info.sickness().expect("sickness words").iter().collect();
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].starts_with("Took cholera today")
                && lines[0].contains("; brought by the observer, as if they took it elsewhere"),
            "{lines:?}"
        );
    }

    #[test]
    fn the_observer_shakes_the_ground_and_is_told_what_fell() {
        let mut h = Harness::new(None, None);
        let shake = |strength: f32, settlement: u64| Request::Shake {
            strength,
            settlement,
        };
        assert_eq!(
            error_code(&h.ask(shake(0.2, 0))),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Shaking");
        assert_eq!(
            error_code(&h.ask(shake(0.9, 0))),
            Some(wire::ErrorCode::BadRequest)
        );
        assert_eq!(
            error_code(&h.ask(shake(0.2, 999_999))),
            Some(wire::ErrorCode::BadRequest)
        );
        let settlement = h
            .engine
            .world
            .as_ref()
            .expect("a world")
            .sim
            .land()
            .settlements[0]
            .id
            .get();
        // The strongest the tool sends, which reaches the host in single precision.
        let reply = h.ask(shake(0.6, settlement));
        let Reply::Response(ack) = reply else {
            panic!("shaken: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(
            message.starts_with("The observer shook the ground with 0.60 of a building's weight: "),
            "{message}"
        );
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        let q = sim.people().quakes.list.last().expect("a record");
        assert_eq!(q.settlement.map(|s| s.get()), Some(settlement));
    }

    #[test]
    fn what_the_shaking_brings_down_is_kept_out_of_the_failures_row() {
        let mut h = Harness::new(None, None);
        h.create("Shaken failures");
        let failed = |sim: &civ_sim::Sim| {
            sim.people()
                .chronicle
                .iter()
                .filter(|e| e.kind == civ_agents::ChronicleKind::BuildingFailed)
                .count()
        };
        let counted = |sim: &civ_sim::Sim| {
            let mut world = crate::dashboard::WorldRun::default();
            crate::dashboard::count_failures(sim, &mut world);
            world.lived_failures + world.empty_failures
        };
        // A longhouse of two storeys of untied rubble beside the first home, which the strongest
        // shaking overturns.
        {
            use civ_agents::build::{self, FireDesign, Shape};
            let sim = &mut h.engine.world.as_mut().expect("a world").sim;
            let (household, home) = sim
                .people()
                .households
                .iter()
                .map(|(_, x)| (x.id, x.home))
                .min_by_key(|x| x.0)
                .expect("a household");
            let catalog = &sim.rules().catalog;
            let def = &catalog.buildings[catalog
                .building_index("core:building/longhouse")
                .expect("longhouse")];
            let spec = build::design_cautious(
                def,
                &catalog.goods,
                Shape::Bays {
                    bays: 2,
                    storeys: 2,
                    lofts: 0,
                },
                (home.0 + 25.0, home.1),
                None,
                1.0,
                None,
                Some(FireDesign {
                    caution_thatch: 1.0,
                    caution_wattle: 2.0,
                    knows_rubble: true,
                    knows_mud_brick: false,
                    knows_firing: false,
                    knows_lime: false,
                    knows_systems: [false; 5],
                }),
            )
            .expect("design");
            sim.place_building_for_tests(household, spec, 5)
                .expect("placed");
        }
        let (told, before) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            (failed(sim), counted(sim))
        };
        let reply = h.ask(Request::Shake {
            strength: 0.6,
            settlement: 0,
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        assert!(failed(sim) > told, "the longhouse fell and is told");
        assert_eq!(
            counted(sim),
            before,
            "but it is the shaking's, not a failure"
        );
    }

    #[test]
    fn the_shaking_is_listed_with_its_page_and_what_fell_or_cracked() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::GetQuake { id: 1 })),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Shaken incidents");
        // A finished hut beside the first household's home, so the shaking reaches something.
        {
            let sim = &mut h.engine.world.as_mut().expect("a world").sim;
            let (household, home) = sim
                .people()
                .households
                .iter()
                .map(|(_, x)| (x.id, x.home))
                .min_by_key(|x| x.0)
                .expect("a household");
            let catalog = &sim.rules().catalog;
            let def = &catalog.buildings[catalog.building_index("core:building/hut").expect("hut")];
            let spec = civ_agents::build::design_shape(
                def,
                &catalog.goods,
                civ_agents::build::Shape::Round { radius: 310 },
                (home.0 + 40.0, home.1),
                None,
            )
            .expect("a hut");
            sim.place_building_for_tests(household, spec, 5)
                .expect("placed");
        }
        assert_eq!(
            error_code(&h.ask(Request::GetQuake { id: 1 })),
            Some(wire::ErrorCode::NotFound)
        );
        let reply = h.ask(Request::Shake {
            strength: 0.6,
            settlement: 0,
        });
        assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
        let q = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            sim.people().quakes.list.last().expect("a record").clone()
        };
        assert!(!q.shaken.is_empty(), "the hut is reached");
        let count = |o: civ_agents::quake::Outcome| {
            q.shaken.iter().filter(|s| s.outcome == o).count() as u32
        };
        let fell = count(civ_agents::quake::Outcome::Fell);
        let cracked = count(civ_agents::quake::Outcome::Cracked);
        let deaths: u32 = q.shaken.iter().map(|s| u32::from(s.deaths)).sum();
        // The shaking is listed with the counts the kernel recorded.
        let Reply::Response(payload) = h.ask(Request::GetIncidents {
            settlement: 0,
            kind: 12,
            before: None,
            limit: 0,
        }) else {
            panic!("the incidents are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let incidents = response.body_as_incidents().expect("incidents");
        assert_eq!(
            incidents.rows().map_or(0, |r| r.len()),
            0,
            "a shaking has no rows"
        );
        let listed: Vec<_> = incidents.quakes().expect("quakes").iter().collect();
        assert_eq!(listed.len(), 1);
        let row = listed[0];
        assert_eq!(
            (row.id(), row.at(), row.settlement(), row.observer()),
            (q.id, q.at.minutes(), 0, q.influence)
        );
        assert_eq!(
            (row.reached(), row.fell(), row.cracked(), row.deaths()),
            (q.shaken.len() as u32, fell, cracked, deaths)
        );
        assert!(
            row.words()
                .unwrap_or_default()
                .starts_with("The ground shook over the whole map on "),
            "{:?}",
            row.words()
        );
        // Its page: the same row, sent by the observer, and every building that fell or cracked.
        let Reply::Response(payload) = h.ask(Request::GetQuake { id: q.id }) else {
            panic!("its page is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let info = response.body_as_quake_info().expect("a shaking's page");
        let page_row = info.row().expect("its row");
        assert_eq!(
            (
                page_row.reached(),
                page_row.fell(),
                page_row.cracked(),
                page_row.deaths()
            ),
            (q.shaken.len() as u32, fell, cracked, deaths)
        );
        let cause = info.cause_link().expect("its cause");
        assert_eq!(
            (cause.relation(), cause.target(), cause.id()),
            (0, 0, u64::from(q.influence))
        );
        let members: Vec<(u8, u32, u64, u32)> = info
            .incidents()
            .expect("its buildings")
            .iter()
            .map(|r| (r.kind(), r.id(), r.who(), r.quake()))
            .collect();
        let want: Vec<(u8, u32, u64, u32)> = q
            .shaken
            .iter()
            .filter(|s| s.outcome != civ_agents::quake::Outcome::Stood)
            .zip(1u32..)
            .map(|(s, id)| (11, id, s.building.get(), q.id))
            .collect();
        assert_eq!(members, want);
        // Buildings that fell or cracked are incidents of their own, each linked to the shaking.
        let Reply::Response(payload) = h.ask(Request::GetIncidents {
            settlement: 0,
            kind: 11,
            before: None,
            limit: 0,
        }) else {
            panic!("the incidents are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let incidents = response.body_as_incidents().expect("incidents");
        let mut rows: Vec<(u8, u32, u64, u32)> = incidents
            .rows()
            .expect("rows")
            .iter()
            .map(|r| (r.kind(), r.id(), r.who(), r.quake()))
            .collect();
        rows.sort_unstable();
        assert_eq!(rows, want);
        let total = incidents
            .totals()
            .expect("totals")
            .iter()
            .find(|t| t.kind() == 11)
            .expect("a total for buildings shaken");
        assert_eq!(total.all(), fell + cracked);
        if let Some(&(_, id, _, _)) = want.first() {
            let Reply::Response(payload) = h.ask(Request::GetIncident { kind: 11, id }) else {
                panic!("its page is read");
            };
            let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
            let info = response.body_as_incident_info().expect("a page");
            assert!(
                info.links()
                    .expect("links")
                    .iter()
                    .any(|l| l.relation() == 1 && l.target() == 12 && l.id() == u64::from(q.id))
            );
        }
        // The chronicle's entry for the shaking, and for each building that fell, link to it.
        let sim = &h.engine.world.as_ref().expect("a world").sim;
        let linked: Vec<_> = sim
            .people()
            .chronicle
            .iter()
            .filter(|e| e.at == q.at)
            .filter_map(|e| frames::incidents::chronicle_link(sim, e).map(|l| (e.kind, l)))
            .collect();
        assert!(
            linked.contains(&(civ_agents::history::ChronicleKind::Influence, (12, q.id))),
            "{linked:?}"
        );
        let failed = linked
            .iter()
            .filter(|(k, l)| {
                *k == civ_agents::history::ChronicleKind::BuildingFailed && *l == (12, q.id)
            })
            .count();
        assert_eq!(failed as u32, fell);
    }

    #[test]
    fn the_observer_sets_a_hut_alight_and_its_fire_is_listed_with_its_page() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::SetFire { building: 1 })),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Fire");
        // A finished hut beside the first household's home.
        let hut = {
            let sim = &mut h.engine.world.as_mut().expect("a world").sim;
            let (household, home) = sim
                .people()
                .households
                .iter()
                .map(|(_, x)| (x.id, x.home))
                .min_by_key(|x| x.0)
                .expect("a household");
            let catalog = &sim.rules().catalog;
            let def = &catalog.buildings[catalog.building_index("core:building/hut").expect("hut")];
            let spec = civ_agents::build::design_shape(
                def,
                &catalog.goods,
                civ_agents::build::Shape::Round { radius: 310 },
                (home.0 + 40.0, home.1),
                None,
            )
            .expect("a hut");
            // Every stage done: foundation, frame, walls, roof and finish.
            sim.place_building_for_tests(household, spec, 5)
                .expect("placed")
        };
        let reply = h.ask(Request::SetFire {
            building: hut.get(),
        });
        let Reply::Response(ack) = reply else {
            panic!("set alight: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(
            message.starts_with("The observer set alight the hut of "),
            "{message}"
        );
        // Not again while it burns, nor a building that is not there.
        assert_eq!(
            error_code(&h.ask(Request::SetFire {
                building: hut.get()
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        assert_eq!(
            error_code(&h.ask(Request::SetFire { building: 0 })),
            Some(wire::ErrorCode::NotFound)
        );
        let Reply::Response(payload) = h.ask(Request::GetIncidents {
            settlement: 0,
            kind: 4,
            before: None,
            limit: 0,
        }) else {
            panic!("the incidents are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let rows: Vec<(u8, u32, u64)> = response
            .body_as_incidents()
            .and_then(|i| i.rows())
            .expect("rows")
            .iter()
            .map(|r| (r.kind(), r.id(), r.who()))
            .collect();
        assert_eq!(rows, vec![(4, 1, hut.get())]);
        let Reply::Response(payload) = h.ask(Request::GetIncident { kind: 4, id: 1 }) else {
            panic!("its page is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        assert!(response.body_as_incident_info().is_some());
        assert_eq!(
            error_code(&h.ask(Request::GetConflagration { id: 1 })),
            Some(wire::ErrorCode::NotFound)
        );
    }

    #[test]
    fn the_incidents_list_a_case_the_observer_brought_with_its_page_and_its_outbreak() {
        let mut h = Harness::new(None, None);
        let list = Request::GetIncidents {
            settlement: 0,
            kind: 0,
            before: None,
            limit: 0,
        };
        assert_eq!(
            error_code(&h.ask(list.clone())),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Incidents");
        let (person, cholera) = {
            let sim = &h.engine.world.as_ref().expect("a world").sim;
            let person = sim
                .people()
                .people
                .iter()
                .map(|(_, p)| p.id.get())
                .min()
                .expect("someone");
            let cholera = sim
                .rules()
                .catalog
                .disease_index("core:disease/cholera")
                .expect("cholera in the core content");
            (person, u32::try_from(cholera).expect("a small index"))
        };
        let Reply::Response(_) = h.ask(Request::Plague {
            person,
            disease: cholera,
        }) else {
            panic!("brought");
        };
        let Reply::Response(payload) = h.ask(list) else {
            panic!("the incidents are read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let incidents = response.body_as_incidents().expect("incidents");
        let rows: Vec<(u8, u32, u64, u32)> = incidents
            .rows()
            .expect("rows")
            .iter()
            .filter(|r| r.kind() == 2)
            .map(|r| (r.kind(), r.id(), r.who(), r.outbreak()))
            .collect();
        assert_eq!(rows, vec![(2, 1, person, 1)]);
        let Reply::Response(payload) = h.ask(Request::GetIncident { kind: 2, id: 1 }) else {
            panic!("its page is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let info = response.body_as_incident_info().expect("a page");
        assert_eq!(
            info.steps()
                .expect("steps")
                .iter()
                .next()
                .and_then(|s| s.label()),
            Some("Took it")
        );
        let Reply::Response(payload) = h.ask(Request::GetOutbreak { id: 1, limit: 0 }) else {
            panic!("its outbreak is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let outbreak = response.body_as_outbreak_info().expect("an outbreak");
        assert!(
            outbreak
                .cause()
                .is_some_and(|c| c.contains("brought by the observer")),
            "{:?}",
            outbreak.cause()
        );
        assert_eq!(
            error_code(&h.ask(Request::GetIncident { kind: 2, id: 99 })),
            Some(wire::ErrorCode::NotFound)
        );
        assert_eq!(
            error_code(&h.ask(Request::GetOutbreak { id: 99, limit: 0 })),
            Some(wire::ErrorCode::NotFound)
        );
        // The Water lens reads every home (wire 1.66); a lens there is not is refused.
        let Reply::Response(payload) = h.ask(Request::GetCoverage {
            settlement: 0,
            lens: 1,
        }) else {
            panic!("the lens is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let lens = response.body_as_coverage().expect("a lens");
        assert_eq!((lens.lens(), lens.title()), (1, Some("Water")));
        assert!(lens.homes().is_some_and(|h| !h.is_empty()));
        assert_eq!(lens.summary().map(|s| s.len()), Some(2));
        assert_eq!(
            error_code(&h.ask(Request::GetCoverage {
                settlement: 0,
                lens: 9
            })),
            Some(wire::ErrorCode::BadRequest)
        );
    }

    #[test]
    fn the_observer_can_change_the_climate_and_the_weather_panel_tells_of_it() {
        // M9c slice DM (wire 1.96, ADR-0032 §9).
        let mut h = Harness::new(None, None);
        h.create("Warm years");
        let reply = h.ask(Request::ForceClimate {
            offset_c: 2.0,
            wet_factor: 0.8,
            ramp_years: 10,
        });
        let Reply::Response(ack) = reply else {
            panic!("forced: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert_eq!(
            message,
            "The observer changes the climate: +2.0 °C and wet days' rain ×0.80, over 10 years"
        );
        for (offset_c, wet_factor, ramp_years) in [
            (11.0, 1.0, 1),
            (0.0, 0.2, 1),
            (0.0, 1.0, 101),
            (f32::NAN, 1.0, 1),
        ] {
            assert_eq!(
                error_code(&h.ask(Request::ForceClimate {
                    offset_c,
                    wet_factor,
                    ramp_years
                })),
                Some(wire::ErrorCode::BadRequest)
            );
        }
        let Reply::Response(payload) = h.ask(Request::GetWeather) else {
            panic!("the weather is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let report = response.body_as_weather_report().expect("a report");
        let climate = report.climate().expect("the change is told");
        assert!(
            climate.starts_with("The observer has changed the climate: +0.0 °C")
                && climate.contains("reaching +2.0 °C and ×0.80 by"),
            "{climate}"
        );
        let world = h.engine.world.as_ref().expect("a world");
        assert_eq!(world.sim.land().weather.forcings.len(), 1);
    }

    #[test]
    fn the_observer_can_hold_back_the_rain_and_the_weather_panel_tells_of_it() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::Drought {
                months: 6,
                depth: 1.5,
            })),
            Some(wire::ErrorCode::NoWorld)
        );
        h.create("Dry years");
        let reply = h.ask(Request::Drought {
            months: 6,
            depth: 1.5,
        });
        let Reply::Response(ack) = reply else {
            panic!("held: {reply:?}");
        };
        let message = flatbuffers::root::<wire::Response>(&ack)
            .expect("decodes")
            .body_as_ack()
            .and_then(|a| a.message())
            .unwrap_or_default()
            .to_owned();
        assert!(
            message.starts_with(
                "The observer holds back the rain for 6 months, 1.5 standard deviations dry, until"
            ),
            "{message}"
        );
        // Out of bounds, in length or depth, is refused.
        for (months, depth) in [(2, 1.0), (25, 1.0), (6, 0.0), (6, 3.5), (6, f32::NAN)] {
            assert_eq!(
                error_code(&h.ask(Request::Drought { months, depth })),
                Some(wire::ErrorCode::BadRequest),
                "{months} months, {depth} deep"
            );
        }
        let Reply::Response(payload) = h.ask(Request::GetWeather) else {
            panic!("the weather is read");
        };
        let response = flatbuffers::root::<wire::Response>(&payload).expect("decodes");
        let report = response.body_as_weather_report().expect("a report");
        let drought = report.drought().expect("the drought is told");
        assert!(
            drought.starts_with("The observer holds back the rain, 1.5 standard deviations dry"),
            "{drought}"
        );
        let months = report.months().expect("months");
        assert!(
            !months.is_empty() && months.get(months.len() - 1).held(),
            "this month is held"
        );
    }

    #[test]
    fn create_save_list_and_load() {
        let mut h = Harness::new(None, None);
        h.create("River Test");
        assert_eq!(h.engine.epoch, 1);
        let saves = h.saves();
        assert_eq!(saves.len(), 1, "a new world is autosaved at once");
        assert_eq!(saves[0].kind, "auto");
        assert_eq!(saves[0].world_name, "River Test");
        assert!(h.engine.marker.last_good.is_some());

        assert!(matches!(
            h.ask(Request::SaveWorld {
                label: "  Mine  ".to_owned()
            }),
            Reply::Response(_)
        ));
        let saves = h.saves();
        assert_eq!(saves.len(), 2);
        assert_eq!(saves[0].label, "Mine");
        assert!(saves.iter().all(|s| s.compatible));

        let Reply::Response(listed) = h.ask(Request::ListSaves) else {
            panic!("lists saves");
        };
        let listed = flatbuffers::root::<wire::Response>(&listed)
            .expect("decodes")
            .body_as_save_list()
            .expect("a save list");
        assert_eq!(listed.saves().map_or(0, |s| s.len()), 2);

        assert!(matches!(
            h.ask(Request::SetClock {
                paused: false,
                speed: civ_sim::SPEED_1X
            }),
            Reply::Response(_)
        ));
        let file = saves[1].file.clone();
        assert!(matches!(
            h.ask(Request::LoadWorld { file }),
            Reply::Response(_)
        ));
        h.finish_task();
        let world = h.engine.world.as_ref().expect("loaded");
        assert!(world.sim.paused(), "a loaded world waits for the player");
        assert_eq!(h.engine.epoch, 2);
        assert_eq!(h.engine.last_error, None);
    }

    #[test]
    fn bad_and_busy_requests_are_refused() {
        let mut h = Harness::new(None, None);
        assert_eq!(
            error_code(&h.ask(Request::SaveWorld {
                label: String::new()
            })),
            Some(wire::ErrorCode::NoWorld)
        );
        assert_eq!(
            error_code(&h.ask(Request::LoadWorld {
                file: "../x.tcesave".to_owned()
            })),
            Some(wire::ErrorCode::BadRequest)
        );
        assert_eq!(
            error_code(&h.ask(Request::LoadWorld {
                file: "w/g0000000001-manual.tcesave".to_owned()
            })),
            Some(wire::ErrorCode::NotFound)
        );
        let mut new_world = NewWorld {
            name: "X".to_owned(),
            seed: 1,
            preset_id: PRESET.to_owned(),
            size_cells: 300,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        };
        assert_eq!(
            error_code(&h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE))),
            Some(wire::ErrorCode::BadRequest)
        );
        new_world.size_cells = 256;
        new_world.preset_id = "core:worldgen/nowhere".to_owned();
        assert_eq!(
            error_code(&h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE))),
            Some(wire::ErrorCode::BadRequest)
        );
        new_world.preset_id = PRESET.to_owned();
        new_world.regime_id = "core:regime/nobody".to_owned();
        assert_eq!(
            error_code(&h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE))),
            Some(wire::ErrorCode::BadRequest)
        );
        new_world.regime_id = "core:regime/village".to_owned();
        // A start or culture the content lacks, or more cultures than groups, is refused with
        // the reason (item 10), never made as a world without it.
        new_world.start_id = "core:start/nowhere".to_owned();
        let refused = h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE));
        assert_eq!(error_code(&refused), Some(wire::ErrorCode::BadRequest));
        assert!(
            matches!(&refused, Reply::Error(_, why) if why.contains("no start `core:start/nowhere`")),
            "{refused:?}"
        );
        new_world.start_id = "core:start/kilns_and_copper".to_owned();
        new_world.cultures = vec![String::new(), "core:culture/nowhere".to_owned()];
        new_world.neighbours = vec![30];
        let refused = h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE));
        assert!(
            matches!(&refused, Reply::Error(wire::ErrorCode::BadRequest, why)
                if why.contains("no culture `core:culture/nowhere`")),
            "{refused:?}"
        );
        new_world.cultures = vec![
            String::new(),
            String::new(),
            "core:culture/households_first".to_owned(),
        ];
        let refused = h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE));
        assert!(
            matches!(&refused, Reply::Error(wire::ErrorCode::BadRequest, why)
                if why.contains("3 cultures were named for 2 founding groups")),
            "{refused:?}"
        );
        new_world.cultures = vec![String::new(), "core:culture/households_first".to_owned()];
        assert!(matches!(
            h.ask(Request::NewWorld(new_world.clone(), FindingPace::ONE)),
            Reply::Response(_)
        ));
        assert_eq!(
            error_code(&h.ask(Request::NewWorld(new_world, FindingPace::ONE))),
            Some(wire::ErrorCode::Busy)
        );
        h.finish_task();
        assert_eq!(
            error_code(&h.ask(Request::SetClock {
                paused: false,
                speed: 0.0
            })),
            Some(wire::ErrorCode::BadRequest)
        );
    }

    #[test]
    fn cancelled_generation_leaves_no_world() {
        let mut h = Harness::new(None, None);
        assert!(matches!(
            h.ask(Request::NewWorld(
                NewWorld {
                    name: "Big".to_owned(),
                    seed: 3,
                    preset_id: PRESET.to_owned(),
                    size_cells: 2048,
                    band_size: 0,
                    neighbours: Vec::new(),
                    neighbours_known: false,
                    start_id: String::new(),
                    cultures: Vec::new(),
                    regime_id: String::new(),
                },
                FindingPace::ONE
            )),
            Reply::Response(_)
        ));
        assert!(matches!(h.ask(Request::CancelTask), Reply::Response(_)));
        h.finish_task();
        assert!(h.engine.world.is_none());
        assert!(h.saves().is_empty());
        assert_eq!(
            error_code(&h.ask(Request::CancelTask)),
            Some(wire::ErrorCode::BadRequest)
        );
    }

    #[test]
    fn a_panic_is_contained_and_the_last_good_save_offered() {
        let mut h = Harness::new(None, None);
        h.create("Fragile");
        h.engine.guarded(|_| panic!("deliberate test panic"));
        assert!(h.engine.world.is_none());
        let error = h.engine.last_error.clone().unwrap_or_default();
        assert!(error.contains("deliberate test panic"), "{error}");
        let offer = h.engine.recovery.clone().expect("recovery is offered");
        assert!(offer.file.ends_with("-auto.tcesave"), "{offer:?}");
        assert!(
            h.saves().iter().any(|s| s.kind == "crash"),
            "a crash snapshot is written for diagnosis"
        );

        assert!(matches!(
            h.ask(Request::RecoverWorld { accept: true }),
            Reply::Response(_)
        ));
        h.finish_task();
        assert_eq!(
            h.engine.world.as_ref().map(|w| w.sim.meta().name.as_str()),
            Some("Fragile")
        );
        assert!(h.engine.recovery.is_none());
    }

    #[test]
    fn an_unclean_exit_is_offered_for_recovery_next_time() {
        let mut first = Harness::new(None, None);
        first.create("Interrupted");
        let Harness { engine, dir, .. } = first;
        drop(engine); // no shutdown: the marker stays behind

        let previous = SessionMarker::left_behind(dir.path());
        assert!(previous.is_some());
        let mut second = Harness::new(previous, Some(dir));
        let offer = second.engine.recovery.clone().expect("recovery is offered");
        assert_eq!(offer.world_name, "Interrupted");

        second.engine.shutdown();
        assert_eq!(SessionMarker::left_behind(second.dir.path()), None);
    }

    #[test]
    fn autosaves_rotate() {
        let mut h = Harness::new(None, None);
        h.engine.config.autosave_interval = Duration::ZERO;
        h.engine.config.keep_autosaves = 2;
        // A tick long enough on any machine to live what it is paid and come to rest.
        h.engine.config.tick = Duration::from_secs(60);
        h.create("Busy Valley");
        assert!(matches!(
            h.ask(Request::SetClock {
                paused: false,
                speed: civ_sim::MAX_DETAILED_SPEED
            }),
            Reply::Response(_)
        ));
        for _ in 0..4 {
            h.engine.tick(Duration::from_millis(200));
        }
        let autosaves = h.saves().iter().filter(|s| s.kind == "auto").count();
        assert_eq!(autosaves, 2);
        let world = h.engine.world.as_ref().expect("world");
        assert!(world.sim.generation() >= 4);
        assert!(!world.sim.is_dirty());
    }

    /// Whether the save `file` loads, as a player choosing it would find.
    fn loads(h: &Harness, file: &str) -> bool {
        persist::load(&h.dir.path().join(file), &h.engine.config.content).is_ok()
    }

    #[test]
    fn a_world_that_would_not_load_never_pushes_out_the_last_save_that_does() {
        // Two faults of the kernel's own making: one the world's own check finds, and one only
        // reading the save back does (a river raised by nobody).
        type Fault = fn(&mut civ_land::Land, &civ_world::WorldMap);
        let faults: [(&str, Fault, &str); 2] = [
            (
                "a patch of no richness",
                |land, _| land.patches.richness[0] = f32::NAN,
                "a patch has an invalid richness",
            ),
            (
                "a river raised by nobody",
                |land, map| {
                    land.river_forcings.push(civ_land::RiverForcing {
                        reach: map.reaches[0].id,
                        discharge_m3s: 1.0,
                        until_day: 1_000,
                        influence: 999,
                    });
                },
                "invalid observer runoff",
            ),
        ];
        for (what, spoil, why) in faults {
            let mut h = Harness::new(None, None);
            h.engine.config.keep_autosaves = 3;
            h.create("Fragile");
            h.live(4);
            let good = h.files();
            assert_eq!(good.len(), 3, "{what}: {good:?}");
            assert!(good.iter().all(|f| loads(&h, f)), "{what}");
            assert_eq!(h.engine.last_error, None, "{what}");

            let world = h.engine.world.as_mut().expect("a world");
            let map = world.sim.map().clone();
            spoil(world.sim.land_mut_for_tests(), &map);
            let before = h.minute();
            h.live(8);

            // The world goes on, the failure is told with its cause, and a save from before the
            // fault is still there and loads.
            let world = h.engine.world.as_ref().expect("the world goes on");
            assert!(!world.sim.paused() && h.minute() > before, "{what}");
            let told = h.engine.last_error.clone().unwrap_or_default();
            assert!(
                told.starts_with("Autosave failed")
                    && told.contains("would not load again")
                    && told.contains(why),
                "{what}: {told}"
            );
            let files = h.files();
            assert_eq!(files.len(), 3, "{what}: {files:?}");
            assert!(
                files.iter().any(|f| good.contains(f) && loads(&h, f)),
                "{what}: no good save is left of {files:?}"
            );
            // What the world's own check finds takes no save's name even once.
            let at_once = why == "a patch has an invalid richness";
            assert_eq!(files.iter().all(|f| loads(&h, f)), at_once, "{what}");
            // The player asking for a save is refused it in the same words.
            let reply = h.ask(Request::SaveWorld {
                label: "Mine".to_owned(),
            });
            assert_eq!(
                error_code(&reply),
                Some(wire::ErrorCode::Internal),
                "{what}"
            );
            // Left so, what it had become is written down, but not as a save.
            h.engine.shutdown();
            let left = h.saves();
            assert_eq!(left.iter().filter(|s| s.kind == "crash").count(), 1);
            let kept: Vec<_> = left.iter().filter(|s| s.kind != "crash").collect();
            assert!(kept.iter().all(|s| files.contains(&s.file)), "{what}");
            assert_eq!(kept.len(), 3, "{what}");
        }
    }

    #[test]
    fn of_the_autosaves_kept_one_has_been_loaded_back_whole() {
        let mut h = Harness::new(None, None);
        h.engine.config.keep_autosaves = 3;
        h.create("Proven");
        let mut proofs = std::collections::BTreeSet::new();
        for _ in 0..9 {
            h.live(1);
            let proven = proven(&h).expect("one is known to load");
            assert!(proven.exists(), "{proven:?} was pushed out");
            proofs.insert(proven);
        }
        // The first, then one in three: not every one, for a load is a pause.
        assert_eq!(proofs.len(), 4, "{proofs:?}");
        // A world loaded came from one that loads, and needs no other yet.
        let newest = h.files().first().cloned().expect("a save");
        h.load(&newest);
        let world = h.engine.world.as_ref().expect("a world");
        assert_eq!(proven(&h), Some(h.dir.path().join(&newest)));
        assert!(!world.must_prove(3, Duration::ZERO));
    }

    /// The path of the save known to load.
    fn proven(h: &Harness) -> Option<PathBuf> {
        let world = h.engine.world.as_ref()?;
        world.proven.as_ref().map(|(path, _)| path.clone())
    }

    #[test]
    fn saves_seconds_apart_keep_the_one_known_to_load_rather_than_load_another() {
        // As at Max, where every month's end is saved: twelve autosaves within the time four take
        // at the usual interval.
        let mut h = Harness::new(None, None);
        h.engine.config.keep_autosaves = 5;
        h.create("Hasty");
        let first = proven(&h).expect("the first is loaded back");
        for _ in 0..12 {
            assert!(h.engine.autosave("Autosave", Proof::WhenDue));
            assert_eq!(proven(&h).as_ref(), Some(&first), "loaded back too soon");
            assert!(first.exists(), "pushed out by one not known to load");
        }
        let numbers = |h: &mut Harness| -> Vec<u64> {
            let mut all: Vec<u64> = h.saves().iter().map(|s| s.generation).collect();
            all.sort_unstable();
            all
        };
        assert_eq!(numbers(&mut h), [1, 10, 11, 12, 13]);
        // Its time over, the next is loaded back and takes its place.
        h.engine.config.autosave_interval = Duration::ZERO;
        assert!(h.engine.autosave("Autosave", Proof::WhenDue));
        assert_ne!(proven(&h), Some(first));
        assert_eq!(numbers(&mut h), [10, 11, 12, 13, 14]);
    }

    #[test]
    fn a_world_closed_in_haste_pushes_out_no_save_known_to_load() {
        // Closing the host there is no time for a whole load. A fault only that would find is then
        // saved unseen, but beside the good save, however few are kept.
        let mut h = Harness::new(None, None);
        h.engine.config.keep_autosaves = 1;
        h.create("Closed");
        let good = h.files();
        assert_eq!(good.len(), 1);
        h.engine.config.autosave_interval = Duration::from_secs(3600);
        h.engine.tick(Duration::from_millis(200));
        let world = h.engine.world.as_mut().expect("a world");
        let reach = world.sim.map().reaches[0].id;
        let land = world.sim.land_mut_for_tests();
        land.river_forcings.push(civ_land::RiverForcing {
            reach,
            discharge_m3s: 1.0,
            until_day: 1_000,
            influence: 999,
        });
        assert!(h.engine.autosave("On exit", Proof::NoTime));
        let files = h.files();
        assert_eq!(files.len(), 2, "{files:?}");
        assert!(!loads(&h, &files[0]) && loads(&h, &good[0]));
    }

    #[test]
    fn a_month_s_end_tries_no_world_again_that_is_known_not_to_load() {
        // At Max a month ends every few seconds, and each try costs a whole load.
        let mut h = Harness::new(None, None);
        h.create("Tried");
        h.live(1);
        let hour = Duration::from_secs(3600);
        h.engine.config.autosave_interval = hour;
        h.engine.tick(Duration::from_millis(200));
        let world = h.engine.world.as_mut().expect("a world");
        assert!(world.sim.is_dirty() && !world.save_due(hour));
        world.month_ended = true;
        assert!(world.save_due(hour), "a month's end is saved");
        world.refused = true;
        assert!(!world.save_due(hour), "tried again at the month's end");
        assert!(world.save_due(Duration::ZERO), "tried at the interval");
    }

    impl Harness {
        /// Runs the clock at full Detailed speed for `ticks` ticks, each autosaving.
        fn live(&mut self, ticks: usize) {
            self.engine.config.autosave_interval = Duration::ZERO;
            // A tick long enough on any machine to live what it is paid and come to rest.
            self.engine.config.tick = Duration::from_secs(60);
            assert!(matches!(
                self.ask(Request::SetClock {
                    paused: false,
                    speed: civ_sim::MAX_DETAILED_SPEED
                }),
                Reply::Response(_)
            ));
            for _ in 0..ticks {
                self.engine.tick(Duration::from_millis(200));
            }
        }

        fn load(&mut self, file: &str) {
            let reply = self.ask(Request::LoadWorld {
                file: file.to_owned(),
            });
            assert!(matches!(reply, Reply::Response(_)), "{reply:?}");
            self.finish_task();
            assert_eq!(self.engine.last_error, None);
        }

        fn files(&mut self) -> Vec<String> {
            self.saves().into_iter().map(|s| s.file).collect()
        }

        fn minute(&self) -> i64 {
            self.engine
                .world
                .as_ref()
                .expect("a world")
                .sim
                .now()
                .minutes()
        }
    }

    /// Plan §2 core loop 7: loading an older save and living on from it must not prune away the
    /// line the viewer left.
    #[test]
    fn loading_an_older_save_keeps_the_line_left() {
        let mut h = Harness::new(None, None);
        h.create("Forked Valley");
        h.live(3);
        let before = h.files();
        assert!(before.len() >= 4, "{before:?}");
        // The oldest autosave but one: an older save of the line.
        let older = before[before.len() - 2].clone();
        h.engine.config.autosave_interval = Duration::from_secs(3600);
        h.engine.tick(Duration::from_millis(200));
        assert!(
            h.engine.world.as_ref().is_some_and(|w| w.sim.is_dirty()),
            "the viewer leaves a state not yet saved"
        );
        let left_minute = h.minute();

        let first_line = h.engine.marker.world_dir.clone().expect("a world folder");
        h.load(&older);
        let branch = h.engine.marker.world_dir.clone().expect("a world folder");
        assert_eq!(branch, format!("{first_line}-b1"), "an older save branches");
        let after = h.files();
        let left: Vec<&String> = after.iter().filter(|f| !before.contains(f)).collect();
        assert_eq!(
            left.len(),
            1,
            "the state left is saved on the way out: {after:?}"
        );
        let left = left[0].clone();

        h.live(2 * h.engine.config.keep_autosaves + 2);
        let files = h.files();
        assert!(
            files.contains(&left),
            "the state the viewer left was pruned: {left} not in {files:?}"
        );
        for file in &before {
            assert!(files.contains(file), "the line left lost {file}: {files:?}");
        }
        let on_branch = files
            .iter()
            .filter(|f| f.starts_with(&format!("{branch}/")))
            .count();
        assert_eq!(
            on_branch, h.engine.config.keep_autosaves,
            "the branch rotates its own"
        );
        h.load(&left);
        assert_eq!(
            h.minute(),
            left_minute,
            "the line left loads where it stood"
        );
        assert_eq!(
            h.engine.marker.world_dir.as_deref(),
            Some(first_line.as_str()),
            "its newest save carries the line left on in place"
        );
    }

    /// The default path is as before: loading a world's newest save and living on keeps one
    /// folder, rotated as ever.
    #[test]
    fn loading_the_newest_save_carries_its_line_on_in_place() {
        let mut h = Harness::new(None, None);
        h.create("Straight Valley");
        h.live(3);
        let folder = h.engine.marker.world_dir.clone().expect("a world folder");
        let newest = h.files()[0].clone();
        h.load(&newest);
        assert_eq!(h.engine.marker.world_dir.as_deref(), Some(folder.as_str()));
        h.live(2 * h.engine.config.keep_autosaves);
        let files = h.files();
        assert_eq!(files.len(), h.engine.config.keep_autosaves, "{files:?}");
        assert!(
            files.iter().all(|f| f.starts_with(&format!("{folder}/"))),
            "{files:?}"
        );
        let folders = std::fs::read_dir(h.dir.path())
            .expect("reads")
            .filter(|e| e.as_ref().is_ok_and(|e| e.path().is_dir()))
            .count();
        assert_eq!(folders, 1, "no branch folder is made");
    }

    /// A branch's newest save carries the branch on; a branch opened and left unsaved leaves no
    /// folder.
    #[test]
    fn a_branch_carries_on_from_its_newest_save_and_an_unsaved_one_leaves_nothing() {
        let mut h = Harness::new(None, None);
        h.create("Branching Valley");
        h.live(2);
        let first_line = h.engine.marker.world_dir.clone().expect("a world folder");
        let oldest = h.files().last().cloned().expect("saves");
        h.load(&oldest);
        let b1 = format!("{first_line}-b1");
        assert_eq!(h.engine.marker.world_dir.as_deref(), Some(b1.as_str()));
        h.live(2);
        let head = h.files()[0].clone();
        assert!(head.starts_with(&format!("{b1}/")), "{head}");
        h.load(&head);
        assert_eq!(
            h.engine.marker.world_dir.as_deref(),
            Some(b1.as_str()),
            "the branch's newest save carries it on"
        );

        // Open a branch and leave it without living on: its empty folder goes.
        h.load(&oldest);
        let b2 = format!("{first_line}-b2");
        assert_eq!(h.engine.marker.world_dir.as_deref(), Some(b2.as_str()));
        h.load(&head);
        assert!(
            !h.dir.path().join(&b2).exists(),
            "the unsaved branch left a folder"
        );
        assert!(h.dir.path().join(&b1).is_dir());
    }

    /// A branch keeps where it left its line beside its saves, and its generations go on from
    /// the save it was loaded from; a branch of a branch records the branch it left.
    #[test]
    fn a_branch_records_where_it_left_and_goes_on_from_its_generation() {
        let mut h = Harness::new(None, None);
        h.create("Tree Valley");
        h.live(3);
        let first_line = h.engine.marker.world_dir.clone().expect("a world folder");
        let saves = h.saves();
        assert!(
            saves.iter().all(|s| s.branch == 0 && s.left.is_none()),
            "{saves:?}"
        );
        let older = saves[saves.len() - 2].clone();
        h.load(&older.file);
        let b1 = format!("{first_line}-b1");
        assert_eq!(h.engine.marker.world_dir.as_deref(), Some(b1.as_str()));
        let record = session::BranchOrigin::read(&h.dir.path().join(&b1)).expect("a record");
        assert_eq!(
            record,
            session::BranchOrigin {
                parent_folder: first_line.clone(),
                from_file: older.file.clone(),
                from_generation: older.generation,
                from_sim_minute: older.sim_minute,
            }
        );

        h.live(2);
        let on_b1: Vec<protocol::SaveEntry> = h
            .saves()
            .into_iter()
            .filter(|s| s.file.starts_with(&format!("{b1}/")))
            .collect();
        let mut generations: Vec<u64> = on_b1.iter().map(|s| s.generation).collect();
        generations.sort_unstable();
        assert_eq!(
            generations,
            vec![older.generation + 1, older.generation + 2],
            "the branch goes on from the save it left"
        );
        assert!(
            on_b1
                .iter()
                .all(|s| s.branch == 1 && s.left.as_ref() == Some(&record)),
            "{on_b1:?}"
        );

        // A branch of the branch: loaded from b1's older save, it records b1 as the line left.
        let b1_older = on_b1
            .iter()
            .min_by_key(|s| s.generation)
            .cloned()
            .expect("a save");
        h.load(&b1_older.file);
        let b2 = format!("{first_line}-b2");
        assert_eq!(h.engine.marker.world_dir.as_deref(), Some(b2.as_str()));
        h.live(1);
        let on_b2: Vec<protocol::SaveEntry> = h
            .saves()
            .into_iter()
            .filter(|s| s.file.starts_with(&format!("{b2}/")))
            .collect();
        assert_eq!(on_b2.len(), 1, "{on_b2:?}");
        assert_eq!(on_b2[0].generation, b1_older.generation + 1);
        assert_eq!(on_b2[0].branch, 2);
        let left = on_b2[0].left.as_ref().expect("a record");
        assert_eq!(left.parent_folder, b1);
        assert_eq!(left.from_generation, b1_older.generation);
    }

    /// A branch made before the record was written lists as before; so does one whose record
    /// cannot be read.
    #[test]
    fn a_branch_with_no_record_or_a_damaged_one_lists_as_before() {
        let mut h = Harness::new(None, None);
        h.create("Old Branch Valley");
        h.live(2);
        let first_line = h.engine.marker.world_dir.clone().expect("a world folder");
        let oldest = h.files().last().cloned().expect("saves");
        h.load(&oldest);
        h.live(1);
        let b1 = h.dir.path().join(format!("{first_line}-b1"));
        let listed = h.files();

        std::fs::remove_file(b1.join("branch.json")).expect("removes the record");
        let saves = h.saves();
        assert_eq!(
            saves.iter().map(|s| s.file.clone()).collect::<Vec<_>>(),
            listed
        );
        for s in &saves {
            let on_branch = s.file.starts_with(&format!("{first_line}-b1/"));
            assert_eq!(s.branch, u32::from(on_branch), "{s:?}");
            assert_eq!(s.left, None, "{s:?}");
        }

        std::fs::write(b1.join("branch.json"), b"{ \"parent_folder\": 3").expect("writes");
        let saves = h.saves();
        assert_eq!(
            saves.iter().map(|s| s.file.clone()).collect::<Vec<_>>(),
            listed
        );
        assert!(saves.iter().all(|s| s.left.is_none()), "{saves:?}");
        // The save list carries the line on the wire either way.
        let bytes = protocol::save_list_response(&saves);
        assert!(!bytes.is_empty());
    }
}
