//! How a live world keeps up (live-scale slice L01): lives a world minute by minute as the host's
//! engine thread does (`Engine::run` and `Engine::tick`: slices of at most 40 ms, stopped between
//! any two pieces of work, one after another while there is living to do and else every 50 ms; the
//! host's own account of what the world is owed; a snapshot at most every 100 ms, an autosave every
//! five minutes and at each month's end), waiting in virtual time, so a day at 1x takes the time
//! its work takes and not 900 s. `bench_village` tells how fast a world can be lived; this tells
//! what the person watching one would feel.
//!
//! ```sh
//! cargo run --release -p civ-host --example bench_live -- --workload places --scale 0.1
//! ```
//!
//! For each day it tells: the engine thread's processor seconds beside wall seconds, of living, of
//! publishing and of autosaves; every stretch in which the thread answers nothing (a *hold*), how
//! long a request waits, and what the longest holds were spent on; the time the clock lost, which
//! is what the account dropped, and the time still owed at the day's end; and the midnight by system,
//! `polity_day`, `band_day` and the household days in their parts (beginning a place, settling and
//! the night, weighing, living, the household's water, closing a place), with work outside
//! household days as its own row. At the end: a publish by its parts, its bytes, a save split into
//! encoding, compressing, writing and checking, and memory by structure with bytes a cell. Lines
//! beginning `LIVE` are the same figures by tab, for `tools/ci/bench-compare.sh`. The line beginning
//! `VIEW` is the people in view (slice L08): the engine's walk of everybody at a publish and the
//! bytes of its rows, then what the connections make of them, which is not in the publish's time.
//!
//! Autosaves go to a temporary directory (`TMPDIR` says where; the host keeps the last five), and
//! are counted from the first measured day on, through every day and speed of the run. They leave
//! the world as it was but for its save's own number, in `meta`.
//!
//! **Workloads** (`--workload`), each with one place Detailed and the rest by household, a day
//! each at 1x, 3x and 10x, the last day ending a month:
//!
//! - `places`: 10 places of 2,000 people on 2,048 cells.
//! - `towns`: 5 towns of 10,000 on 2,048 cells.
//! - `hamlets`: 80 hamlets of 200 on 4,096 cells, a map made for the bench.
//! - `aged`: a lived-in world, `--load FILE` (year 3 or later), ten days at 1x. Run it twice, with
//!   `--detailed all` and `--detailed none`. What the first day after loading takes is told apart.
//! - `vocabulary`: 3 places of 1,000 on 1,024 cells; run it with and without `--double-content`,
//!   which adds a made-up pack holding every good and recipe again.
//! - `ground`: one band of 150 on `--size` cells, one day: the bytes a cell. Run it at 768, 2,048
//!   and 4,096.
//! - `shares`: what a household day's processor time goes to, day by day and unpaced (live-scale
//!   slice L13's first reading, `bench_live/shares.rs`): 4 places of 1,500 to 4,500 on 2,048 cells,
//!   all by household, 82 days.
//!
//! **Options**, over the workload's own: `--people N` a place, `--groups N`, `--size N`, `--seed N`,
//! `--places N,N,...` (people of each place, instead of `--people` and `--groups`),
//! `--scale F` (people a place, times F), `--load FILE`, `--speeds 1,3,10`, `--days N` (at each
//! speed, one after another), `--detailed one|all|none`, `--settle N` (days lived first, unpaced),
//! `--month-end yes|no`, `--pace wall|cpu` (what the virtual clock runs on; `cpu` where other work
//! shares the machine), `--double-content`, `--fresh-snapshots` (nothing kept from one snapshot to
//! the next), `--save-to DIR` (keeps the world made ready, before the measured days),
//! `--timers off`, `--minutes F` (`shares` begins no day that would end later), `--digest` (of
//! every section a save would hold, at the end: the same with the timers on and off).

use std::collections::BTreeMap;
use std::fmt::{Debug, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use civ_content::ContentRegistry;
use civ_core::laps;
use civ_core::time::MINUTES_PER_DAY;
use civ_host::engine::{EngineConfig, LIVING_SHARE, MAX_STEP, SNAPSHOT_INTERVAL};
use civ_host::pace::Pace as Account;
use civ_host::protocol::{SnapshotParts, snapshot_body};
use civ_schema::flatbuffers::FlatBufferBuilder;
use civ_sim::frames::view::{self, PeopleQuery, PeopleRows};
use civ_sim::frames::{self, kept::Kept};
use civ_sim::{Advance, Mode, NewWorld, Sim, persist};
use commons_persist::{Limits, SaveDir, SaveKind, SnapshotInfo, SnapshotReader, SnapshotWriter};

#[path = "bench_live/shares.rs"]
mod shares;

/// The host's tick, seconds ([`civ_host::engine::EngineConfig`]'s default).
const TICK_S: f64 = 0.05;

// ---- Clocks ----

/// A reading of the clocks, or the difference of two, seconds.
#[derive(Clone, Copy, Debug, Default)]
struct Spent {
    wall: f64,
    /// This thread's processor time.
    cpu: f64,
    /// Every thread's.
    all: f64,
}

#[derive(Clone, Copy, Debug)]
struct Stamp {
    wall: Instant,
    cpu: f64,
    all: f64,
}

#[cfg(unix)]
fn processor(thread: bool) -> f64 {
    use rustix::time::{ClockId, clock_gettime};
    let t = clock_gettime(if thread {
        ClockId::ThreadCPUTime
    } else {
        ClockId::ProcessCPUTime
    });
    t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
}

/// Without a processor clock every figure is wall time.
#[cfg(not(unix))]
fn processor(_thread: bool) -> f64 {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

impl Stamp {
    fn now() -> Stamp {
        Stamp {
            wall: Instant::now(),
            cpu: processor(true),
            all: processor(false),
        }
    }

    fn spent(&self) -> Spent {
        let now = Stamp::now();
        Spent {
            wall: (now.wall - self.wall).as_secs_f64(),
            cpu: now.cpu - self.cpu,
            all: now.all - self.all,
        }
    }
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Spent) {
    let t = Stamp::now();
    let r = f();
    (r, t.spent())
}

/// A line of `/proc`'s status of this process, MB (0 where there is none).
fn status(key: &str) -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            let line = s.lines().find(|l| l.starts_with(key))?.to_owned();
            line.split_whitespace().nth(1)?.parse::<f64>().ok()
        })
        .map_or(0.0, |kb| kb / 1024.0)
}

/// The peak starts again from what is held now, where the system allows it.
fn reset_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

fn load() -> String {
    std::fs::read_to_string("/proc/loadavg").map_or_else(
        |_| "unknown".to_owned(),
        |s| s.split_whitespace().take(3).collect::<Vec<_>>().join("/"),
    )
}

// ---- What the kernel says it did ----

/// What a name took over a stretch: how many times, in all, and the longest once, CPU seconds.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    times: u64,
    cpu: f64,
    longest: f64,
}

impl Tally {
    fn add(&mut self, cpu: f64) {
        self.times += 1;
        self.cpu += cpu;
        self.longest = self.longest.max(cpu);
    }

    fn merge(&mut self, other: Tally) {
        self.times += other.times;
        self.cpu += other.cpu;
        self.longest = self.longest.max(other.longest);
    }
}

/// What the listener has heard since it was last asked.
#[derive(Debug, Default)]
struct Heard {
    last: f64,
    laps: BTreeMap<&'static str, Tally>,
    events: BTreeMap<String, Tally>,
    /// The longest event, and which it was.
    longest: (f64, String),
}

static HEARD: Mutex<Option<Heard>> = Mutex::new(None);

fn with_heard(f: impl FnOnce(&mut Heard)) {
    if let Ok(mut guard) = HEARD.lock()
        && let Some(h) = guard.as_mut()
    {
        f(h);
    }
}

fn on_lap(name: &'static str) {
    with_heard(|h| {
        let took = processor(true) - h.last;
        h.laps.entry(name).or_default().add(took);
        h.last = processor(true);
    });
}

/// An event's kind: what stands before its fields when it is written out.
struct Kind(String);

impl std::fmt::Write for Kind {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = s.find(|c: char| !c.is_alphanumeric()).unwrap_or(s.len());
        self.0.push_str(&s[..end]);
        if end < s.len() {
            return Err(std::fmt::Error);
        }
        Ok(())
    }
}

fn on_event(what: &dyn Debug) {
    with_heard(|h| {
        let took = processor(true) - h.last;
        let mut kind = Kind(String::new());
        let _ = write!(kind, "{what:?}");
        h.events.entry(kind.0).or_default().add(took);
        if took > h.longest.0 {
            h.longest = (took, format!("{what:?}"));
        }
        h.last = processor(true);
    });
}

/// Starts a stretch afresh.
fn begin() {
    with_heard(|h| {
        *h = Heard {
            last: processor(true),
            ..Heard::default()
        };
    });
}

/// What was heard since [`begin`].
fn heard() -> Heard {
    let mut out = Heard::default();
    with_heard(|h| out = std::mem::take(h));
    out
}

// ---- A day at a speed ----

/// A stretch in which the engine thread answers nothing.
#[derive(Debug)]
struct Hold {
    /// Minutes of the day it began at, and how many it lived.
    at: i64,
    minutes: i64,
    spent: Spent,
    /// Of it, the publish and the autosave.
    publish: f64,
    save: f64,
    events: u64,
    /// What it was spent on, the most first.
    causes: Vec<(String, Tally)>,
    longest_event: (f64, String),
}

fn percentile(values: &[f64], share: f64) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(((v.len().max(1) - 1) as f64 * share).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

/// How long a request waits that comes at a moment drawn from the whole time, at `share`: holds of
/// `busy` seconds in `whole` seconds.
fn wait(busy: &[f64], whole: f64, share: f64) -> f64 {
    let longer = |x: f64| busy.iter().map(|b| (b - x).max(0.0)).sum::<f64>() / whole.max(1e-9);
    let (mut lo, mut hi) = (0.0, busy.iter().copied().fold(0.0, f64::max));
    for _ in 0..50 {
        let mid = (lo + hi) / 2.0;
        if longer(mid) > 1.0 - share {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// The host's clocks in virtual time, seconds, carried from one measured day into the next.
struct Pace {
    /// Now, at the start of a tick.
    clock: f64,
    /// Since the tick before began.
    elapsed: f64,
    published: f64,
    /// When the last autosave began, and whether a month has ended since.
    saved: f64,
    month_ended: bool,
    /// What the world is owed, as the host keeps it, and the time already told to it as spent
    /// living.
    account: Account,
    told: f64,
    /// Simulated seconds paid past the end of the day before.
    over: f64,
    autosave_interval: f64,
    keep_autosaves: usize,
    saves: SaveDir,
    /// Holds the autosaves until the run ends.
    _dir: tempfile::TempDir,
}

/// Whether the world stands where the host may save it and end an Accelerated day.
fn at_rest(sim: &Sim) -> bool {
    !sim.part_way() && (sim.mode() != Mode::Accelerated || sim.rests_at_midnight())
}

/// Lives one slice as `Engine::tick` does, but begins no more once minute `end` is reached, and says
/// what was lived. `gone` tells the seconds spent in it so far.
fn slice(sim: &mut Sim, pace: &mut Pace, end: i64, gone: impl Fn() -> f64) -> Advance {
    let mut stop = || gone() >= TICK_S * LIVING_SHARE;
    let elapsed = Duration::from_secs_f64(pace.elapsed);
    let told = Duration::from_secs_f64(std::mem::take(&mut pace.told));
    let mut step = elapsed.min(MAX_STEP);
    let mut told_to = 0.0;
    let mut sum = Advance::default();
    pace.account.set_paused(sim.paused());
    let sync = |sim: &Sim, account: &mut Account| {
        account.set_speed((!sim.lives_by_day()).then(|| sim.speed()));
    };
    sync(sim, &mut pace.account);
    pace.account.pass(elapsed.saturating_sub(told));
    loop {
        if at_rest(sim) && (sim.now().minutes() >= end || pace.save_due(sim, gone())) {
            break;
        }
        sync(sim, &mut pace.account);
        let by_day = sim.lives_by_day();
        let lived = if by_day {
            sim.advance_by_day_or_stop(std::mem::take(&mut step).as_secs_f64(), &mut stop)
        } else {
            // What is paid past the day's end is given to the next day, so that a run ends on the
            // same minute on any machine and its digest can be compared.
            let paid = pace.over + pace.account.pay(sim.unlived());
            let room = (end - sim.now().minutes()).max(0) as f64 * 60.0;
            pace.over = (paid - room).max(0.0);
            sim.advance_paid_or_stop(paid.min(room), &mut stop)
        }
        .expect("the clock goes on");
        let spent = (gone() - told_to).max(0.0);
        told_to += spent;
        pace.told += spent;
        pace.account.pass_living(Duration::from_secs_f64(spent));
        if lived == Advance::default() {
            break;
        }
        pace.account.lived(lived.minutes);
        pace.month_ended |= lived.months > 0;
        sum = Advance {
            minutes: sum.minutes + lived.minutes,
            days: sum.days + lived.days,
            months: sum.months + lived.months,
            years: sum.years + lived.years,
            stopped: lived.stopped,
        };
        let show = pace.clock + gone() - pace.published >= SNAPSHOT_INTERVAL.as_secs_f64();
        if lived.stopped || stop() || (by_day && show && at_rest(sim)) {
            break;
        }
    }
    sum
}

impl Pace {
    /// Whether an autosave is due `gone` seconds into a slice.
    fn save_due(&self, sim: &Sim, gone: f64) -> bool {
        sim.is_dirty()
            && (self.month_ended || self.clock + gone - self.saved >= self.autosave_interval)
    }

    /// As the host is when it has just been given a world.
    fn new(content: Arc<ContentRegistry>) -> Pace {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let saves =
            SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("a save directory");
        let host = EngineConfig::new(content, dir.path().to_owned());
        Pace {
            clock: 0.0,
            elapsed: TICK_S,
            published: f64::NEG_INFINITY,
            saved: 0.0,
            month_ended: false,
            account: Account::default(),
            told: 0.0,
            over: 0.0,
            autosave_interval: host.autosave_interval.as_secs_f64(),
            keep_autosaves: host.keep_autosaves,
            saves,
            _dir: dir,
        }
    }
}

/// Lives one day at `speed` as the host does, and tells of it. Returns the engine thread's CPU
/// seconds of living and of publishing.
fn paced_day(
    sim: &mut Sim,
    kept: &mut Kept,
    pace: &mut Pace,
    speed: f32,
    o: &Options,
    note: &str,
) -> (f64, f64) {
    sim.set_speed(speed * civ_sim::SPEED_1X).expect("a speed");
    sim.set_paused(false);
    kept.renew();
    let start = sim.now().minutes();
    let end = start + MINUTES_PER_DAY;
    let day0 = start.div_euclid(MINUTES_PER_DAY) * MINUTES_PER_DAY;
    let began = pace.clock;
    let mut holds: Vec<Hold> = Vec::new();
    let mut busy: Vec<f64> = Vec::new();
    let mut publishes: Vec<f64> = Vec::new();
    let mut autosaves: Vec<f64> = Vec::new();
    let (mut live, mut publish, mut save) = (Spent::default(), Spent::default(), Spent::default());
    let (mut late_days, mut bytes, mut changed) = (0.0, 0usize, false);
    let dropped = pace.account.dropped();
    let mut midnight: BTreeMap<&'static str, Tally> = BTreeMap::new();
    let mut events: BTreeMap<String, Tally> = BTreeMap::new();
    let before = load();
    let more = |a: &mut Spent, b: Spent| {
        a.wall += b.wall;
        a.cpu += b.cpu;
        a.all += b.all;
    };
    let paced = |s: Spent| if o.pace_cpu { s.cpu } else { s.wall };
    // The day ends where its last minute is over, never part way through the next.
    while sim.now().minutes() < end || !at_rest(sim) {
        begin();
        let at = sim.now().minutes();
        let by_day = sim.lives_by_day();
        let from = Stamp::now();
        let (advance, mut hold) = timed(|| {
            slice(sim, pace, end, || {
                if o.pace_cpu {
                    processor(true) - from.cpu
                } else {
                    from.wall.elapsed().as_secs_f64()
                }
            })
        });
        let told = heard();
        let lived_some = advance != Advance::default();
        if lived_some {
            changed = true;
            more(&mut live, hold);
        }
        // Accelerated days are published and saved only at a midnight (ADR-0011 §2), and no world
        // is saved part way through a minute.
        let rests = at_rest(sim);
        let mut saved = None;
        if rests && pace.save_due(sim, paced(hold)) {
            pace.saved = pace.clock + paced(hold);
            pace.month_ended = false;
            let ((), took) = timed(|| {
                persist::save(sim, &pace.saves, SaveKind::Autosave, "Autosave").expect("saves");
                pace.saves
                    .prune(SaveKind::Autosave, pace.keep_autosaves)
                    .expect("old autosaves go");
            });
            more(&mut save, took);
            more(&mut hold, took);
            autosaves.push(took.cpu);
            saved = Some(took.cpu);
        }
        // An autosave is told of at once.
        let now = pace.clock + paced(hold);
        let mut published_cpu = 0.0;
        if (rests || sim.mode() != Mode::Accelerated)
            && (saved.is_some()
                || (changed && now - pace.published >= SNAPSHOT_INTERVAL.as_secs_f64()))
        {
            if o.fresh_snapshots {
                *kept = Kept::default();
            }
            let parts = SnapshotParts {
                sim: Some(sim),
                ..SnapshotParts::default()
            };
            let (body, took) = timed(|| snapshot_body(&parts, kept));
            // Encoded by the connection that sends it, off the engine's thread (slice L08).
            bytes += body.whole().len();
            more(&mut publish, took);
            more(&mut hold, took);
            publishes.push(took.cpu);
            published_cpu = took.cpu;
            pace.published = pace.clock + paced(hold);
            changed = false;
        }
        let took = paced(hold);
        busy.push(took);
        // The host goes on at once while there is living to do.
        pace.elapsed = if sim.unlived() {
            took
        } else {
            took.max(TICK_S)
        };
        pace.clock += pace.elapsed;
        // By the day no account is kept: what the next step will not count is lost there.
        if by_day {
            late_days += (pace.elapsed - MAX_STEP.as_secs_f64()).max(0.0);
        }
        if !lived_some && saved.is_none() {
            continue;
        }
        let mut causes: Vec<(String, Tally)> = told
            .laps
            .iter()
            .map(|(&k, &t)| (k.to_owned(), t))
            .chain(told.events.iter().map(|(k, &t)| (format!("{k} events"), t)))
            .chain(saved.map(|cpu| {
                let mut t = Tally::default();
                t.add(cpu);
                ("autosave".to_owned(), t)
            }))
            .collect();
        causes.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu));
        causes.truncate(3);
        for (k, t) in &told.laps {
            midnight.entry(k).or_default().merge(*t);
        }
        let mut lived = 0;
        for (k, t) in told.events {
            lived += t.times;
            events.entry(k).or_default().merge(t);
        }
        holds.push(Hold {
            at: at - day0,
            minutes: advance.minutes,
            spent: hold,
            publish: published_cpu,
            save: saved.unwrap_or(0.0),
            events: lived,
            causes,
            longest_event: told.longest,
        });
    }
    // The last hold, often the midnight's and the longest, is not yet told to the account: it is
    // owed or lost in the next day's figure, and shown here as owed.
    let lost = (pace.account.dropped() - dropped).as_secs_f64() + late_days;
    let owed = pace.account.owed().as_secs_f64() + (pace.elapsed - pace.told).max(0.0);
    let people = sim.people().living();
    let budget = 900.0 / f64::from(speed);
    let date = sim.date();
    println!(
        "\nDAY to year {} month {} day {} at {speed}x{note}: {people} people. Living {:.2} CPU s \
         ({:.2} wall, {:.2} on every thread); {} publishes {:.2} CPU s ({:.2} wall); {} autosaves \
         {:.2} CPU s ({:.2} wall); {:.0} s of virtual time against {budget:.0}; the clock lost \
         {lost:.1} s and owes {owed:.1}; load {before} -> {}",
        date.year,
        date.month,
        date.day,
        live.cpu,
        live.wall,
        live.all,
        publishes.len(),
        publish.cpu,
        publish.wall,
        autosaves.len(),
        save.cpu,
        save.wall,
        pace.clock - began,
        load(),
    );
    let held: Vec<f64> = holds.iter().map(|h| h.spent.cpu).collect();
    let over = |ms: f64| held.iter().filter(|&&c| c * 1e3 > ms).count();
    println!(
        "  holds that lived a minute or saved, CPU ms: p50 {:.2}, p90 {:.2}, p99 {:.1}, longest \
         {:.1}; over 50 ms {}, over 250 ms {}. A request waits {:.1} ms at p99, {:.1} at worst",
        percentile(&held, 0.5) * 1e3,
        percentile(&held, 0.9) * 1e3,
        percentile(&held, 0.99) * 1e3,
        percentile(&held, 1.0) * 1e3,
        over(50.0),
        over(250.0),
        wait(&busy, pace.clock - began, 0.99) * 1e3,
        percentile(&busy, 1.0) * 1e3,
    );
    holds.sort_by(|a, b| b.spent.cpu.total_cmp(&a.spent.cpu));
    for h in holds.iter().take(4) {
        let causes: Vec<String> = h
            .causes
            .iter()
            .map(|(k, t)| format!("{k} {:.1} ({} times)", t.cpu * 1e3, t.times))
            .collect();
        println!(
            "    at {:02}:{:02}, {} min: {:.1} CPU ms, {:.1} wall ({:.1} publishing, {:.1} saving), \
             {} events; most in {}; longest event {:.1} {}",
            (h.at / 60) % 24,
            h.at % 60,
            h.minutes,
            h.spent.cpu * 1e3,
            h.spent.wall * 1e3,
            h.publish * 1e3,
            h.save * 1e3,
            h.events,
            causes.join(", "),
            h.longest_event.0 * 1e3,
            h.longest_event.1,
        );
    }
    println!(
        "  a publish, CPU ms: p50 {:.2}, p99 {:.2}, longest {:.2}; {:.0} KB each",
        percentile(&publishes, 0.5) * 1e3,
        percentile(&publishes, 0.99) * 1e3,
        percentile(&publishes, 1.0) * 1e3,
        bytes as f64 / 1e3 / publishes.len().max(1) as f64,
    );
    let household: f64 = midnight
        .iter()
        .filter(|(k, _)| k.starts_with("household days"))
        .map(|(_, t)| t.cpu)
        .sum();
    let all: f64 = midnight.values().map(|t| t.cpu).sum();
    println!(
        "  midnight: {:.1} CPU ms, of it household days {:.1}; outside household days {:.1}",
        all * 1e3,
        household * 1e3,
        (all - household) * 1e3
    );
    table("    ", &midnight, 24);
    println!("  events, CPU ms:");
    table("    ", &events, 6);
    println!(
        "LIVE\t{}\t{speed}\t{people}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.1}",
        o.workload,
        live.cpu,
        publish.cpu,
        save.cpu,
        percentile(&held, 1.0),
        all,
        all - household,
        lost
    );
    (live.cpu, publish.cpu)
}

fn table<K: std::fmt::Display>(head: &str, rows: &BTreeMap<K, Tally>, most: usize) {
    let mut rows: Vec<_> = rows.iter().filter(|(_, t)| t.cpu > 5e-5).collect();
    rows.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu));
    for (k, t) in rows.iter().take(most) {
        println!(
            "{head}{:9.1} {k} ({} times, longest {:.1})",
            t.cpu * 1e3,
            t.times,
            t.longest * 1e3
        );
    }
}

// ---- A publish, a save and the memory, at rest ----

/// A part of a snapshot, made alone.
type Part = (&'static str, fn(&Sim));

/// Every part of a snapshot by name.
const PARTS: [Part; 21] = {
    use std::hint::black_box as hide;
    [
        ("everybody walked, a row each", |s| {
            hide(PeopleRows::of(s));
        }),
        ("settlement briefs, nothing kept", |s| {
            hide(frames::people::settlement_briefs(
                &mut FlatBufferBuilder::new(),
                s,
            ));
        }),
        ("band briefs", |s| {
            hide(frames::people::band_briefs(
                &mut FlatBufferBuilder::new(),
                s,
            ));
        }),
        ("knowledge number", |s| {
            hide(frames::knowledge::knowledge_rev(s));
        }),
        ("markets number", |s| {
            hide(frames::markets::markets_rev(s));
        }),
        ("wealth number", |s| {
            hide(frames::wealth::wealth_rev(s));
        }),
        ("buildings number", |s| {
            hide(frames::buildings::buildings_rev(s));
        }),
        ("fields number", |s| {
            hide(frames::fields::fields_rev(s));
        }),
        ("paths number", |s| {
            hide(frames::paths::paths_rev(s));
        }),
        ("firms number", |s| {
            hide(frames::firms::firms_rev(s));
        }),
        ("deposits number", |s| {
            hide(frames::deposits::deposits_rev(s));
        }),
        ("earthworks number", |s| {
            hide(frames::earthworks::earthworks_rev(s));
        }),
        ("weather number", |s| {
            hide(frames::weather::weather_rev(s));
        }),
        ("crossings number", |s| {
            hide(frames::crossings::crossings_rev(s));
        }),
        ("water number", |s| {
            hide(frames::water::water_rev(s));
        }),
        ("ways number", |s| {
            hide(frames::ways::ways_rev(s));
        }),
        ("vehicles number", |s| {
            hide(frames::vehicles::vehicles_rev(s));
        }),
        ("plans number", |s| {
            hide(frames::plans::plans_rev(s));
        }),
        ("land number", |s| {
            hide(frames::land::land_rev(s));
        }),
        ("incidents number", |s| {
            hide(frames::incidents::incidents_rev(s));
        }),
        ("world and clock", |s| {
            let mut fbb = FlatBufferBuilder::new();
            hide(frames::world_info(&mut fbb, s));
            hide(frames::clock(&mut fbb, s));
        }),
    ]
};

fn snapshot_report(sim: &mut Sim, kept: &mut Kept) {
    const TIMES: usize = 15;
    let mut whole = |sim: &Sim, fresh: bool| {
        let mut took = Vec::new();
        let mut len = 0;
        for _ in 0..TIMES {
            if fresh {
                *kept = Kept::default();
            }
            let parts = SnapshotParts {
                sim: Some(sim),
                ..SnapshotParts::default()
            };
            let (body, s) = timed(|| snapshot_body(&parts, kept));
            took.push(s.cpu * 1e3);
            len = body.whole().len();
        }
        (percentile(&took, 0.5), percentile(&took, 1.0), len)
    };
    // The clock runs while a world is watched, which is when the pages' numbers are kept.
    sim.set_paused(false);
    let (cold, _, _) = whole(sim, true);
    let (warm, most, len) = whole(sim, false);
    let people = sim.people().living().max(1) as f64;
    println!(
        "\nPUBLISH of {people} people in {} settlements: {len} bytes ({:.0} a person); CPU ms p50 \
         {warm:.2}, longest {most:.2}; with nothing kept p50 {cold:.2}; load {}",
        sim.land().settlements.len(),
        len as f64 / people,
        load()
    );
    let mut rows: Vec<(f64, &str)> = PARTS
        .iter()
        .map(|(name, part)| {
            let took: Vec<f64> = (0..TIMES)
                .map(|_| timed(|| part(sim)).1.cpu * 1e3)
                .collect();
            (percentile(&took, 0.5), *name)
        })
        .collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, name) in rows.iter().filter(|r| r.0 >= 0.01) {
        println!("    {ms:9.2} {name}");
    }
}

/// The people in view (live-scale slice L08): what the engine's walk takes a publish and the bytes
/// of its rows, and what is made of them off its thread: a snapshot's list, whole and cut, and the
/// answer to a view of everybody, 10,000 at most.
fn view_report(sim: &Sim) {
    const TIMES: usize = 15;
    let median = |f: &mut dyn FnMut() -> usize| {
        let mut bytes = 0;
        let took: Vec<f64> = (0..TIMES)
            .map(|_| {
                let (n, s) = timed(&mut *f);
                bytes = n;
                s.cpu * 1e3
            })
            .collect();
        (percentile(&took, 0.5), percentile(&took, 1.0), bytes)
    };
    let (walk, longest, table) =
        median(&mut || PeopleRows::of(sim).rows.len() * size_of::<view::PersonRow>());
    let parts = SnapshotParts {
        sim: Some(sim),
        ..SnapshotParts::default()
    };
    // Encoding alone: each body encodes each of its two payloads once, so a new one each time.
    let listed = |cut: bool| {
        let mut bodies: Vec<_> = (0..TIMES)
            .map(|_| snapshot_body(&parts, &mut Kept::default()))
            .collect();
        median(&mut || {
            let body = bodies.pop().expect("one each time");
            if cut {
                body.sampled().len()
            } else {
                body.whole().len()
            }
        })
    };
    let (whole, _, whole_bytes) = listed(false);
    let (cut, _, cut_bytes) = listed(true);
    let rows = PeopleRows::of(sim);
    let (width, height) = sim.map().extent_m();
    let query = PeopleQuery {
        view: Some(view::Rect {
            from: (0.0, 0.0),
            to: (width as f32, height as f32),
        }),
        ..PeopleQuery::default()
    };
    let (answer, _, answer_bytes) = median(&mut || {
        view::people_in_view(&rows, 1, &query)
            .expect("answers")
            .len()
    });
    println!(
        "VIEW\tpeople {}\twalk ms {walk:.2} (longest {longest:.2})\trows bytes {table}\tsnapshot \
         whole ms {whole:.2} bytes {whole_bytes}\tsnapshot cut ms {cut:.2} bytes {cut_bytes}\t\
         answer ms {answer:.2} bytes {answer_bytes}\tload {}",
        rows.rows.len(),
        load()
    );
}

/// A save as the host makes one, and apart: what each of its four parts takes.
fn save_report(sim: &mut Sim, content: &ContentRegistry) {
    let Ok(dir) = tempfile::tempdir() else {
        println!("SAVE: no temporary directory");
        return;
    };
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("a save directory");
    let rss = status("VmRSS:");
    reset_peak();
    let (published, whole) =
        timed(|| persist::save(sim, &saves, SaveKind::Manual, "bench").expect("saves"));
    let peak = status("VmHWM:");
    let len = std::fs::metadata(&published.path).map_or(0, |m| m.len());
    let (sections, encode) = timed(|| persist::encode_sections(sim));
    let raw: usize = sections.iter().map(|s| s.bytes.len()).sum();
    let info = SnapshotInfo::new(
        civ_schema::SAVE_ENGINE_TAG,
        civ_schema::SAVE_SCHEMA_VERSION,
        [7; 16],
    );
    let (_, compress) = timed(|| {
        let mut w = SnapshotWriter::new(std::io::sink(), &info).expect("a writer");
        for s in &sections {
            w.add_chunk(s.tag, s.index, s.version, &s.bytes, s.compression)
                .expect("a chunk");
        }
        w.finish().expect("finished").file_len
    });
    // The writing alone: the file's own bytes again, synced as a save is.
    let bytes = std::fs::read(&published.path).unwrap_or_default();
    let again = dir.path().join("again.part");
    let ((), write) = timed(|| {
        let mut f = std::fs::File::create(&again).expect("a file");
        std::io::Write::write_all(&mut f, &bytes).expect("written");
        f.sync_all().expect("synced");
    });
    drop(bytes);
    let (_, verify) = timed(|| {
        SnapshotReader::open_file(&published.path, Limits::default())
            .and_then(|mut r| r.verify_all())
            .expect("a sound file")
    });
    // What a save is asked before it is kept: every time, and when it is loaded back whole.
    let (_, ask) = timed(|| sim.problems().len());
    let (_, load_back) = timed(|| drop(persist::load(&published.path, content).expect("loads")));
    let people = sim.people().living().max(1) as f64;
    let part = |name: &str, s: Spent| format!("{name} {:.0} ({:.0})", s.cpu * 1e3, s.wall * 1e3);
    println!(
        "\nSAVE: {:.1} MB, {:.1} decoded ({:.0} bytes a person). CPU ms (wall): {}, of it {}, {}, \
         {}, {}; {}, {}; memory {rss:.0} MB, {peak:.0} at most; load {}",
        len as f64 / 1e6,
        raw as f64 / 1e6,
        raw as f64 / people,
        part("whole", whole),
        part("encode", encode),
        part("compress", compress),
        part("write", write),
        part("check", verify),
        part("asked before it", ask),
        part("loaded back whole", load_back),
        load()
    );
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for s in &sections {
        *by.entry(s.tag.to_string()).or_default() += s.bytes.len();
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|x| std::cmp::Reverse(x.1));
    let by: Vec<String> = by
        .iter()
        .take(12)
        .map(|(k, v)| format!("{k} {:.0}", *v as f64 / 1e3))
        .collect();
    println!("    sections, KB: {}", by.join(", "));
}

fn memory_report(sim: &Sim) {
    let cells = sim.map().cell_count().max(1) as f64;
    let people = sim.people().living().max(1) as f64;
    let rss = status("VmRSS:") * 1024.0 * 1024.0;
    let mut held = sim.heap_bytes();
    let counted: usize = held.iter().map(|h| h.1).sum();
    let (fields, field_bytes) = sim.people().travel_fields();
    println!(
        "\nMEMORY: {:.0} MB held by the process, {:.0} counted below; {} cells a side, {people} \
         people; {fields} travel fields of {:.1} MB each",
        rss / 1e6,
        counted as f64 / 1e6,
        sim.map().width,
        field_bytes as f64 / 1e6 / fields.max(1) as f64
    );
    let row = |name: &str, bytes: f64| {
        println!(
            "    {:9.2} MB {:8.2} bytes a cell {:9.0} a person  {name}",
            bytes / 1e6,
            bytes / cells,
            bytes / people
        );
    };
    let whole_map: usize = held
        .iter()
        .filter(|(k, _)| k.starts_with("map") || k.starts_with("land") || *k == "walking grid")
        .filter(|(k, _)| *k != "land: fields, plots, buildings")
        .map(|h| h.1)
        .sum();
    row("ALL THE MAP AND ITS GROUND", whole_map as f64);
    held.sort_by_key(|h| std::cmp::Reverse(h.1));
    for (name, bytes) in held.iter().filter(|h| h.1 >= 10_000) {
        row(name, *bytes as f64);
    }
    row("not counted", (rss - counted as f64).max(0.0));
    println!(
        "    Not counted: {}. A table's room is counted whole, though the process holds only the \
         pages used.",
        Sim::heap_not_counted().join("; ")
    );
}

/// A digest of every section a save would hold (FNV-1a over its chunks).
fn digest_report(sim: &Sim) {
    let mut by: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    for s in persist::encode_sections(sim) {
        let d = by
            .entry(s.tag.to_string())
            .or_insert((0, 0xcbf2_9ce4_8422_2325));
        d.0 += s.bytes.len();
        for b in &s.bytes {
            d.1 = (d.1 ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    for (tag, (len, d)) in by {
        println!("digest {tag} {len} {d:016x}");
    }
}

// ---- The worlds ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detailed {
    One,
    All,
    None,
}

#[derive(Clone, Debug)]
struct Options {
    workload: String,
    people: u32,
    groups: u32,
    /// People of each place, where they are not alike; else empty.
    places: Vec<u32>,
    size: u32,
    seed: u64,
    scale: f64,
    load: Option<PathBuf>,
    save_to: Option<PathBuf>,
    speeds: Vec<f32>,
    days: u32,
    settle: i64,
    month_end: bool,
    detailed: Detailed,
    pace_cpu: bool,
    double_content: bool,
    fresh_snapshots: bool,
    timers: bool,
    /// Most minutes the measured days may take; 0 for no end.
    minutes: f64,
    digest: bool,
}

/// What `--workload` sets: people a place, places, cells a side, speeds, days at each, whether the
/// last day ends a month, and who is Detailed.
fn workload(name: &str) -> Option<Options> {
    let of = |people, groups, size, speeds: &[f32], days, month_end, detailed| Options {
        workload: name.to_owned(),
        people,
        groups,
        places: Vec::new(),
        size,
        seed: 2,
        scale: 1.0,
        load: None,
        save_to: None,
        speeds: speeds.to_vec(),
        days,
        settle: 0,
        month_end,
        detailed,
        pace_cpu: false,
        double_content: false,
        fresh_snapshots: false,
        timers: true,
        minutes: 0.0,
        digest: false,
    };
    let each = [1.0, 3.0, 10.0];
    Some(match name {
        "places" => of(2000, 10, 2048, &each, 1, true, Detailed::One),
        "towns" => of(10_000, 5, 2048, &each, 1, true, Detailed::One),
        "hamlets" => of(200, 80, 4096, &each, 1, true, Detailed::One),
        "aged" => of(0, 0, 0, &[1.0], 10, false, Detailed::All),
        "vocabulary" => of(1000, 3, 1024, &[1.0], 2, false, Detailed::One),
        "ground" => of(150, 1, 768, &[1.0], 1, false, Detailed::All),
        // From 12 March to 2 June: the day after each of three path surveys, and twelve weeks.
        "shares" => Options {
            places: vec![1500, 2500, 3500, 4500],
            settle: 10,
            ..of(0, 0, 2048, &[1.0], 82, false, Detailed::None)
        },
        _ => return None,
    })
}

const USAGE: &str = "--workload places|towns|hamlets|aged|vocabulary|ground|shares [--people N] \
[--groups N] [--places N,N,...] [--size N] [--seed N] [--scale F] [--load FILE] [--save-to DIR] \
[--speeds 1,3,10] [--days N] [--minutes F] [--settle N] [--month-end yes|no] \
[--detailed one|all|none] [--pace wall|cpu] [--double-content] [--fresh-snapshots] \
[--timers on|off] [--digest]";

fn parse<T: std::str::FromStr>(flag: &str, v: &str) -> Result<T, String> {
    v.parse().map_err(|_| format!("{flag} cannot be {v}"))
}

fn options() -> Result<Options, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args
        .iter()
        .position(|a| a == "--workload")
        .and_then(|i| args.get(i + 1))
        .ok_or("--workload is needed")?;
    let mut o = workload(name).ok_or(format!("no workload {name}"))?;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--double-content" => o.double_content = true,
            "--fresh-snapshots" => o.fresh_snapshots = true,
            "--digest" => o.digest = true,
            _ => {
                let v = it.next().ok_or(format!("{flag} needs a value"))?;
                match flag.as_str() {
                    "--workload" => {}
                    "--people" => o.people = parse(flag, v)?,
                    "--groups" => o.groups = parse(flag, v)?,
                    "--places" => {
                        o.places = v
                            .split(',')
                            .map(|x| parse(flag, x))
                            .collect::<Result<_, _>>()?;
                    }
                    "--minutes" => o.minutes = parse(flag, v)?,
                    "--size" => o.size = parse(flag, v)?,
                    "--seed" => o.seed = parse(flag, v)?,
                    "--scale" => o.scale = parse(flag, v)?,
                    "--load" => o.load = Some(PathBuf::from(v)),
                    "--save-to" => o.save_to = Some(PathBuf::from(v)),
                    "--days" => o.days = parse(flag, v)?,
                    "--settle" => o.settle = parse(flag, v)?,
                    "--speeds" => {
                        o.speeds = v
                            .split(',')
                            .map(|x| parse(flag, x))
                            .collect::<Result<_, _>>()?;
                    }
                    "--month-end" => o.month_end = v == "yes",
                    "--timers" => o.timers = v != "off",
                    "--pace" => o.pace_cpu = v == "cpu",
                    "--detailed" => {
                        o.detailed = match v.as_str() {
                            "one" => Detailed::One,
                            "all" => Detailed::All,
                            "none" => Detailed::None,
                            _ => return Err(format!("--detailed cannot be {v}")),
                        }
                    }
                    _ => return Err(format!("no option {flag}")),
                }
            }
        }
    }
    if o.workload == "aged" && o.load.is_none() {
        return Err("aged needs --load FILE, a save of year 3 or later".to_owned());
    }
    o.people = (f64::from(o.people) * o.scale).round() as u32;
    for n in &mut o.places {
        *n = (f64::from(*n) * o.scale).round() as u32;
    }
    Ok(o)
}

/// The content, with a made-up pack beside it if asked: every good and recipe of the core pack
/// again under another name. What recipes make they make of the new goods; what no recipe makes
/// (wood, clay, wild food) is found as before, and techniques and skills are the core pack's own.
fn content(double: bool) -> ContentRegistry {
    let root =
        civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("the content");
    if !double {
        return civ_content::load(&root).registry.expect("sound content");
    }
    let dir = tempfile::tempdir().expect("a temporary directory");
    copy(&root.join("core"), &dir.path().join("core"));
    let head = std::fs::read_to_string(root.join("core/pack.toml")).expect("the pack");
    let pack = dir.path().join("double");
    std::fs::create_dir_all(&pack).expect("the pack");
    let head = head
        .replace("id = \"core\"", "id = \"double\"")
        .replace("name = \"Core\"", "name = \"Double\"");
    std::fs::write(pack.join("pack.toml"), head).expect("the pack");
    let read = |kind: &str| -> Vec<(String, String)> {
        let list = std::fs::read_dir(root.join("core").join(kind)).expect("a kind");
        let mut files: Vec<_> = list.flatten().map(|e| e.path()).collect();
        files.sort();
        files
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "toml"))
            .map(|p| {
                let name = p.file_name().unwrap_or_default().to_string_lossy();
                let text = std::fs::read_to_string(&p).expect("read");
                (name.into_owned(), text)
            })
            .collect()
    };
    let (goods, recipes) = (read("good"), read("recipe"));
    // What some recipe makes: the goods its `outputs` name.
    let mut made: Vec<String> = Vec::new();
    for (_, text) in &recipes {
        let outputs = text.split_once("\noutputs").map_or("", |x| x.1);
        let outputs = outputs.split_once(']').map_or(outputs, |x| x.0);
        for x in outputs.split("\"core:good/").skip(1) {
            made.extend(x.split('"').next().map(str::to_owned));
        }
    }
    for (kind, files) in [("good", &goods), ("recipe", &recipes)] {
        std::fs::create_dir_all(pack.join(kind)).expect("a kind");
        for (name, text) in files {
            let own = format!("id = \"core:{kind}/");
            let mut text = text.replace(&own, &format!("id = \"double:{kind}/"));
            for g in &made {
                text = text.replace(
                    &format!("\"core:good/{g}\""),
                    &format!("\"double:good/{g}\""),
                );
            }
            std::fs::write(pack.join(kind).join(name), text).expect("written");
        }
    }
    let report = civ_content::load(dir.path());
    for d in &report.diagnostics {
        println!("{d}");
    }
    report.registry.expect("the made-up pack is sound")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for e in std::fs::read_dir(from).expect("a directory").flatten() {
        let (from, to) = (e.path(), to.join(e.file_name()));
        if from.is_dir() {
            copy(&from, &to);
        } else {
            std::fs::copy(&from, &to).expect("copied");
        }
    }
}

fn world(o: &Options, content: &mut ContentRegistry) -> Sim {
    if let Some(file) = &o.load {
        return persist::load(file, content).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    }
    let sizes = if o.places.is_empty() {
        vec![o.people; o.groups.max(1) as usize]
    } else {
        o.places.clone()
    };
    let band = &mut content.people.params.band;
    for &n in &sizes {
        band.max_size = band.max_size.max(n);
        band.min_size = band.min_size.min(n);
    }
    let request = NewWorld {
        name: "Bench".to_owned(),
        seed: o.seed,
        preset_id: content.default_preset().id.clone(),
        size_cells: o.size,
        band_size: sizes[0],
        neighbours: sizes[1..].to_vec(),
        neighbours_known: sizes.len() > 1,
        start_id: String::new(),
        cultures: Vec::new(),
        regime_id: String::new(),
    };
    let sim = Sim::create_crowded_for_tests(&request, content, [7; 16]).expect("a world");
    assert!(sim.people().living() > 0, "nobody found a place to live");
    if let Some(problem) = sim.founding_problem() {
        println!("FEWER THAN ASKED: {problem}");
    }
    sim
}

/// Days from the midnight now or next to the first of a month, no fewer than `least`.
fn days_to_month_end(sim: &Sim, least: i64) -> i64 {
    let from = (sim.now().minutes() + MINUTES_PER_DAY - 1).div_euclid(MINUTES_PER_DAY);
    let first = |day: i64| {
        let at = civ_core::SimTime::from_minutes(day * MINUTES_PER_DAY);
        at.date().day == 1
    };
    (from + least.max(1)..).find(|&d| first(d)).unwrap_or(from) - from
}

fn main() {
    let o = match options() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("bench_live: {e}\n{USAGE}");
            std::process::exit(2);
        }
    };
    println!(
        "BENCH {o:?}\n{} processors; {:.0} MB before the world; load {}",
        std::thread::available_parallelism().map_or(0, usize::from),
        status("VmRSS:"),
        load()
    );
    let mut content = content(o.double_content);
    println!(
        "content: {} goods, {} recipes",
        content.catalog.goods.len(),
        content.catalog.recipes.len()
    );
    let (mut sim, took) = timed(|| world(&o, &mut content));
    println!(
        "WORLD {}: {:.1} CPU s on every thread, {:.1} wall; {} people in {} settlements on {} cells \
         a side, at year {} month {} day {}; {:.0} MB",
        if o.load.is_some() { "loaded" } else { "made" },
        took.all,
        took.wall,
        sim.people().living(),
        sim.land().settlements.len(),
        sim.map().width,
        sim.date().year,
        sim.date().month,
        sim.date().day,
        status("VmRSS:")
    );
    let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    let by_household = match o.detailed {
        Detailed::All => &[][..],
        Detailed::One => all.get(1..).unwrap_or_default(),
        Detailed::None => &all[..],
    };
    // While the world is made ready every place lives by household: it is faster, and what is
    // measured begins at the midnight after.
    let days = i64::from(o.days) * o.speeds.len() as i64;
    let to_midnight = (MINUTES_PER_DAY - sim.now().minute_of_day()) % MINUTES_PER_DAY;
    let mut ready = o.settle;
    if o.month_end {
        ready = days_to_month_end(&sim, days + ready) - days;
    }
    if to_midnight > 0 || ready > 0 {
        let first = if ready > 0 { &all[..] } else { by_household };
        sim.set_household_resolved(first.to_vec());
        let ((), took) = timed(|| {
            sim.advance_minutes(to_midnight + (ready - 1).max(0) * MINUTES_PER_DAY)
                .expect("made ready");
            if ready > 0 {
                // A change takes effect at the next midnight; at one, it takes effect there.
                sim.advance_minutes(MINUTES_PER_DAY - 1)
                    .expect("made ready");
                sim.set_household_resolved(by_household.to_vec());
                sim.advance_minutes(1).expect("made ready");
            }
        });
        println!(
            "READY after {to_midnight} min and {ready} days: {:.1} CPU s on every thread, {:.1} \
             wall; {:.0} MB, {:.0} at most; load {}",
            took.all,
            took.wall,
            status("VmRSS:"),
            status("VmHWM:"),
            load()
        );
    } else {
        sim.set_household_resolved(by_household.to_vec());
    }
    if let Some(dir) = &o.save_to {
        let saves = SaveDir::create(dir, civ_schema::SAVE_EXTENSION).expect("a save directory");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "bench").expect("saves");
        println!("saved {}", saved.path.display());
    }
    if o.workload == "shares" {
        let sound = shares::run(&mut sim, &o);
        if o.digest {
            digest_report(&sim);
        }
        if !sound {
            std::process::exit(1);
        }
        return;
    }
    if o.timers {
        if let Ok(mut h) = HEARD.lock() {
            *h = Some(Heard::default());
        }
        laps::listen(laps::Listener {
            lap: on_lap,
            event: on_event,
            // Ways found are told by their counts, and stay in the step that asked for them.
            begins: || {},
            ends: |_| {},
        });
    }
    let mut kept = Kept::default();
    let content = Arc::new(content);
    let mut pace = Pace::new(Arc::clone(&content));
    let (mut lived, mut steady) = (0, (0.0, 0.0, 0.0));
    for &speed in &o.speeds {
        for _ in 0..o.days {
            reset_peak();
            let note = match (lived, o.load.is_some()) {
                (0, true) => " (the first after loading)",
                _ => "",
            };
            let ways = civ_world::nav::route_work();
            let (live, publish) = paced_day(&mut sim, &mut kept, &mut pace, speed, &o, note);
            let ways = civ_world::nav::route_work().since(ways);
            if lived > 0 || o.load.is_none() {
                steady.0 += live;
                steady.1 += publish;
                steady.2 += sim.people().living() as f64;
            }
            lived += 1;
            println!("  ways: {ways:?}");
            println!(
                "  memory {:.0} MB, {:.0} at most",
                status("VmRSS:"),
                status("VmHWM:")
            );
        }
    }
    println!(
        "\nSTEADY{}: {:.3} CPU ms of living a person-day, {:.3} of publishing",
        if o.load.is_some() {
            ", the first day after loading left out"
        } else {
            ""
        },
        steady.0 * 1e3 / steady.2.max(1.0),
        steady.1 * 1e3 / steady.2.max(1.0)
    );
    snapshot_report(&mut sim, &mut kept);
    view_report(&sim);
    memory_report(&sim);
    save_report(&mut sim, &content);
    if o.digest {
        digest_report(&sim);
    }
}
