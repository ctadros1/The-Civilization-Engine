//! The kernel's advance is the same however it is cut (ADR-0011 §5, Gate A): a world lived in one
//! stretch, in days, or saved at a midnight, loaded and lived on, ends in the same bytes; an
//! Accelerated clock stops only at midnight, where a change of mode takes effect; and Accelerated
//! mode without its declared approximations lives as Detailed mode does. So too when it is stopped
//! between any two pieces of work, with a midnight's or a minute's work begun and not ended.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::rng::Rng64;
use civ_core::time::{MINUTES_PER_DAY, SimTime};
use civ_sim::persist::{self, SECTION_META};
use civ_sim::{Approximations, Mode, NewWorld, SPEED_1X, SPEED_MAX, Sim};
use commons_persist::{SaveDir, SaveKind, SectionData};

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the core content loads")
    })
}

/// World `seed` with a fixed identity, so it lives the same life every run (its identity orders
/// the events of an instant): what holds here holds for any.
fn new_world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Modes".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// Two founding groups that know of each other, with a fixed identity as [`new_world`] has.
fn new_neighbours() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Neighbours".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

fn save(sim: &mut Sim, dir: &Path, label: &str) -> PathBuf {
    let saves = SaveDir::create(dir, civ_schema::SAVE_EXTENSION).expect("save dir");
    persist::save(sim, &saves, SaveKind::Manual, label)
        .expect("saves")
        .path
}

/// The sections whose bytes differ, but for the save's own metadata.
fn differing(a: &[SectionData], b: &[SectionData]) -> Vec<String> {
    if a.len() != b.len() {
        return vec![format!("{} sections against {}", a.len(), b.len())];
    }
    a.iter()
        .zip(b)
        .filter(|(x, y)| x.tag != SECTION_META && (x.tag != y.tag || x.bytes != y.bytes))
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

/// Panics naming the sections in which `a` and `b` differ.
fn assert_same(what: &str, a: &Sim, b: &Sim) {
    let d = differing(&persist::encode_sections(a), &persist::encode_sections(b));
    assert!(d.is_empty(), "{what}: sections differ: {d:?}");
}

/// A river-valley world lived 40 days from its founding (across a month's survey of the paths)
/// to a midnight, and saved there: where each test starts.
fn founded(dir: &Path) -> PathBuf {
    let mut sim = new_world(3);
    sim.advance_minutes(40 * MINUTES_PER_DAY).expect("advances");
    sim.advance_to_midnight().expect("advances");
    assert_eq!(sim.now().minute_of_day(), 0);
    save(&mut sim, dir, "founded")
}

fn load(path: &Path) -> Sim {
    persist::load(path, content()).expect("loads")
}

#[test]
fn a_world_saved_at_midnight_lives_on_as_if_never_saved() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let mut straight = load(&start);
    straight
        .advance_minutes(40 * MINUTES_PER_DAY)
        .expect("advances");
    let mut saved = load(&start);
    saved
        .advance_minutes(11 * MINUTES_PER_DAY)
        .expect("advances");
    let mid = save(&mut saved, dir.path(), "midnight");
    let mut resumed = load(&mid);
    resumed
        .advance_minutes(29 * MINUTES_PER_DAY)
        .expect("advances");
    assert_same("saved and loaded at a midnight", &straight, &resumed);
}

#[test]
fn two_settlements_live_the_same_however_saved_or_cut() {
    // Two founding groups (ADR-0018 §6): the second settlement is lived as exactly as the first.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = new_neighbours();
    assert_eq!(sim.land().settlements.len(), 2);
    assert!(
        !sim.people().known_places.known.is_empty(),
        "each knows the other"
    );
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    sim.advance_to_midnight().expect("advances");
    let start = save(&mut sim, dir.path(), "founded");
    let mut straight = load(&start);
    straight
        .advance_minutes(20 * MINUTES_PER_DAY)
        .expect("advances");
    let mut saved = load(&start);
    saved
        .advance_minutes(7 * MINUTES_PER_DAY)
        .expect("advances");
    let mid = save(&mut saved, dir.path(), "midnight");
    let mut resumed = load(&mid);
    resumed
        .advance_minutes(13 * MINUTES_PER_DAY)
        .expect("advances");
    assert_same("saved and loaded at a midnight", &straight, &resumed);
    let mut cut = load(&start);
    let (total, mut done) = (20 * MINUTES_PER_DAY, 0);
    while done < total {
        let step = 433.min(total - done);
        cut.advance_minutes(step).expect("advances");
        done += step;
    }
    assert_same("twenty days cut every 433 minutes", &straight, &cut);
}

#[test]
fn a_stretch_lived_at_once_by_the_day_or_cut_anywhere_ends_the_same() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let total = 30 * MINUTES_PER_DAY;
    let mut once = load(&start);
    once.advance_minutes(total).expect("advances");
    let mut daily = load(&start);
    for _ in 0..30 {
        daily.advance_minutes(MINUTES_PER_DAY).expect("advances");
    }
    assert_same("thirty days one at a time", &once, &daily);
    // Cut at odd minutes, as a paced clock cuts Detailed time.
    let mut cut = load(&start);
    let mut done = 0;
    while done < total {
        let step = 433.min(total - done);
        cut.advance_minutes(step).expect("advances");
        done += step;
    }
    assert_same("thirty days cut every 433 minutes", &once, &cut);
}

#[test]
fn an_accelerated_clock_lives_a_day_at_a_time_and_stops_at_midnight() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = load(&founded(dir.path()));
    sim.set_paused(false);
    // At a midnight a change of mode takes effect at once.
    sim.set_speed(60.0 * SPEED_1X).expect("60x");
    assert_eq!(sim.mode(), Mode::Accelerated);
    let start = sim.now();
    // A real second at 60x is 5,760 simulated seconds: not yet a day.
    assert_eq!(sim.advance_real(1.0).expect("ok").minutes, 0);
    // Fourteen more make 86,400: a day, to the next midnight.
    let day = sim.advance_real(14.0).expect("ok");
    assert_eq!((day.days, day.minutes), (1, MINUTES_PER_DAY));
    assert_eq!(sim.now().minutes() - start.minutes(), MINUTES_PER_DAY);
    // Max lives a day each call, however short.
    sim.set_speed(SPEED_MAX).expect("Max");
    assert_eq!(sim.advance_real(0.001).expect("ok").days, 1);
    assert_eq!(sim.now().minute_of_day(), 0);
    // Back to 1x at a midnight: Detailed at once, by the minute.
    sim.set_speed(SPEED_1X).expect("1x");
    assert_eq!(sim.mode(), Mode::Detailed);
    assert_eq!(sim.advance_real(10.0).expect("ok").minutes, 16);
    // Between midnights a change of mode is held for the next one: an Accelerated speed first
    // lives the rest of the day, and the mode changes at midnight.
    sim.set_speed(600.0 * SPEED_1X).expect("600x");
    assert_eq!(sim.mode(), Mode::Detailed);
    let rest = sim.advance_real(0.05).expect("ok");
    assert_eq!(rest.minutes, MINUTES_PER_DAY - 16);
    assert_eq!(sim.now().minute_of_day(), 0);
    assert_eq!(sim.mode(), Mode::Accelerated);
}

#[test]
fn an_accelerated_day_lived_in_chunks_is_the_day_lived_whole() {
    // The host lives Max a chunk at a time to stay responsive (ADR-0028 §5): a day so lived is
    // the same, section for section, and the clock still stops only at its midnight.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let mut whole = load(&start);
    whole.set_paused(false);
    whole.set_speed(SPEED_MAX).expect("Max");
    let mut chunked = load(&start);
    chunked.set_paused(false);
    chunked.set_speed(SPEED_MAX).expect("Max");
    for _ in 0..3 {
        assert_eq!(whole.advance_real(0.001).expect("ok").days, 1);
        let mut calls = 0;
        loop {
            let a = chunked.advance_real_in_chunks(0.001, 30).expect("ok");
            calls += 1;
            assert!(
                a.minutes <= 30,
                "a chunk is at most 30 minutes: {}",
                a.minutes
            );
            if chunked.now().minute_of_day() == 0 {
                break;
            }
        }
        assert_eq!(calls, MINUTES_PER_DAY / 30, "a day is lived in 48 chunks");
        assert_eq!(chunked.now(), whole.now());
    }
    assert_same("three days at Max, whole and in chunks", &whole, &chunked);
}

/// Lives `days` days at `speed`, a real second a call (whole minutes of each in Detailed mode).
fn live_at(sim: &mut Sim, speed: f32, days: i64) {
    sim.set_speed(speed).expect("a speed");
    let until = sim.now().minutes() + days * MINUTES_PER_DAY;
    while sim.now().minutes() < until {
        sim.advance_real(1.0).expect("advances");
    }
    assert_eq!(sim.now().minutes(), until, "a stop at {speed} x/s overshot");
}

#[test]
fn detailed_then_accelerated_then_detailed_reproduces_exactly() {
    // Three days at 10x, ten at Max, three at 10x. Two such runs end in the same bytes, with
    // Accelerated mode's approximations (ADR-0011 §4) and without them; without them they end
    // where sixteen days at 10x do, so Accelerated mode is otherwise Detailed mode a day at a
    // time; and with them they do not, so the approximations are made.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let mixed = |approximations: Approximations| {
        let mut sim = load(&start);
        assert_eq!(sim.approximations(), Approximations::ACCELERATED);
        sim.set_approximations(approximations);
        sim.set_paused(false);
        live_at(&mut sim, 10.0 * SPEED_1X, 3);
        live_at(&mut sim, SPEED_MAX, 10);
        assert_eq!(sim.mode(), Mode::Accelerated);
        live_at(&mut sim, 10.0 * SPEED_1X, 3);
        assert_eq!(sim.mode(), Mode::Detailed);
        sim
    };
    let (a, b) = (
        mixed(Approximations::ACCELERATED),
        mixed(Approximations::ACCELERATED),
    );
    assert_same("two runs of Detailed, Accelerated, Detailed", &a, &b);
    let exact = mixed(Approximations::NONE);
    let mut detailed = load(&start);
    detailed.set_paused(false);
    live_at(&mut detailed, 10.0 * SPEED_1X, 16);
    assert_same(
        "without approximations, with Detailed throughout",
        &exact,
        &detailed,
    );
    assert!(
        !differing(
            &persist::encode_sections(&a),
            &persist::encode_sections(&exact)
        )
        .is_empty(),
        "leisure blocks change how the ten days are lived"
    );
}

#[test]
fn a_save_at_an_accelerated_midnight_lives_on_as_if_never_saved() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let mut straight = load(&start);
    straight.set_paused(false);
    live_at(&mut straight, SPEED_MAX, 12);
    let mut first = load(&start);
    first.set_paused(false);
    live_at(&mut first, SPEED_MAX, 5);
    let mid = save(&mut first, dir.path(), "accelerated");
    let mut resumed = load(&mid);
    assert_eq!(
        resumed.mode(),
        Mode::Accelerated,
        "the speed is kept, and so the mode"
    );
    resumed.set_paused(false);
    live_at(&mut resumed, SPEED_MAX, 7);
    assert_same("saved at an Accelerated midnight", &straight, &resumed);
}

// ---- Stopped between any two pieces of work ----

/// How the days are lived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Detailed,
    Accelerated,
    /// Accelerated without its approximations.
    AcceleratedExact,
    /// Accelerated, every settlement household-resolved, as a skip lives.
    ByHousehold,
    /// Detailed, the second settlement household-resolved.
    OneByHousehold,
}

const WAYS: [Way; 5] = [
    Way::Detailed,
    Way::Accelerated,
    Way::AcceleratedExact,
    Way::ByHousehold,
    Way::OneByHousehold,
];

/// The world saved at `path`, at a midnight, set to be lived so from there.
fn load_to_live(path: &Path, way: Way) -> Sim {
    let mut sim = load(path);
    let mut settlements: Vec<_> = sim.land().settlements.iter().map(|x| x.id).collect();
    match way {
        Way::Detailed => {}
        Way::Accelerated => sim.set_speed(SPEED_MAX).expect("Max"),
        Way::AcceleratedExact => {
            sim.set_speed(SPEED_MAX).expect("Max");
            sim.set_approximations(Approximations::NONE);
        }
        Way::ByHousehold => {
            sim.set_speed(SPEED_MAX).expect("Max");
            sim.set_household_resolved(settlements);
        }
        Way::OneByHousehold => {
            let second = settlements.pop().expect("a settlement");
            sim.set_household_resolved([second]);
        }
    }
    sim
}

/// Where the clock was stopped: between two cadences of a midnight, and among a minute's events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Stops {
    at_midnight: u32,
    in_a_minute: u32,
}

/// Lives until minute `until`, each call doing as many pieces of work as `pieces` says.
fn live_in_pieces(sim: &mut Sim, until: i64, mut pieces: impl FnMut() -> u64) -> Stops {
    let mut stops = Stops::default();
    while sim.now().minutes() < until || sim.part_way() {
        let before = sim.now().minutes();
        let mut left = pieces().max(1);
        let lived = sim
            .advance_minutes_or_stop(until - before, &mut || {
                left = left.saturating_sub(1);
                left == 0
            })
            .expect("advances");
        assert_eq!(lived.minutes, sim.now().minutes() - before);
        assert!(sim.is_dirty(), "something was lived");
        if lived.stopped && sim.part_way() {
            if sim.minutes_to_rest() == 0 {
                stops.at_midnight += 1;
            } else {
                stops.in_a_minute += 1;
            }
        }
    }
    assert_eq!(sim.now().minutes(), until);
    stops
}

/// `days` days from the midnight saved at `start`, lived whole and cut at random, for every way of
/// living.
fn whole_and_cut_at_random(start: &Path, days: i64) {
    let mut rng = Rng64::seed_from_u64(7);
    for way in WAYS {
        let mut whole = load_to_live(start, way);
        whole
            .advance_minutes(days * MINUTES_PER_DAY)
            .expect("advances");
        let mut cut = load_to_live(start, way);
        let until = cut.now().minutes() + days * MINUTES_PER_DAY;
        // From one piece to some hundreds: a midnight has at most three, a day thousands.
        let stops = live_in_pieces(&mut cut, until, || 1_u64 << rng.below(9));
        // Settlements all lived by household may have no event at all in a few days.
        assert!(
            stops.in_a_minute > 0 || way == Way::ByHousehold,
            "{way:?}: {stops:?}"
        );
        assert_eq!(cut.mode(), whole.mode());
        assert_same(&format!("{way:?}, {days} days, {stops:?}"), &whole, &cut);
    }
}

/// Two settlements lived from their founding to 29 April's first minute, and saved there: days
/// before a month begins.
fn before_may(dir: &Path) -> PathBuf {
    let mut sim = new_neighbours();
    let eve = SimTime::from_date(1, 4, 29, 0, 0).expect("a date");
    sim.advance_minutes(eve.minutes() - sim.now().minutes())
        .expect("advances");
    save(&mut sim, dir, "before May")
}

#[test]
fn days_cut_at_random_stops_are_the_days_lived_whole() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    whole_and_cut_at_random(&before_may(dir.path()), 3);
}

#[test]
#[ignore = "thirty days twice over, for each way of living"]
fn thirty_days_cut_at_random_stops_are_the_days_lived_whole() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    whole_and_cut_at_random(&before_may(dir.path()), 30);
}

#[test]
fn a_day_stopped_after_every_piece_of_work_is_the_day_lived_whole() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    for way in [Way::Detailed, Way::ByHousehold] {
        let mut whole = load_to_live(&start, way);
        whole.advance_minutes(MINUTES_PER_DAY).expect("advances");
        let mut cut = load_to_live(&start, way);
        let until = cut.now().minutes() + MINUTES_PER_DAY;
        live_in_pieces(&mut cut, until, || 1);
        assert_same(&format!("{way:?}, a piece at a time"), &whole, &cut);
    }
}

/// The world saved at `eve`, a midnight, lived through its day and stopped after the next
/// midnight's day of work, with a month's work still due there.
fn stopped_after_the_days_step(eve: &Path) -> Sim {
    let mut sim = load(eve);
    sim.advance_minutes(MINUTES_PER_DAY - 1).expect("advances");
    let last = loop {
        let lived = sim
            .advance_minutes_or_stop(1, &mut || true)
            .expect("advances");
        if sim.now().minute_of_day() == 0 {
            break lived;
        }
    };
    assert_eq!((last.days, last.months, last.years), (1, 0, 0));
    assert!(last.stopped && sim.part_way());
    sim
}

#[test]
fn a_clock_stopped_after_the_days_step_settles_its_month_and_year_at_that_midnight() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = load(&founded(dir.path()));
    // Ten months by household, the quickest way there.
    let settlements: Vec<_> = sim.land().settlements.iter().map(|x| x.id).collect();
    sim.set_household_resolved(settlements);
    for (month, years) in [(1, 1), (2, 0)] {
        let first = SimTime::from_date(2, month, 1, 0, 0).expect("a date");
        sim.advance_minutes(first.minutes() - MINUTES_PER_DAY - sim.now().minutes())
            .expect("advances");
        let eve = save(&mut sim, dir.path(), "eve");
        let mut whole = load(&eve);
        whole.advance_minutes(MINUTES_PER_DAY).expect("advances");

        let mut cut = stopped_after_the_days_step(&eve);
        assert_eq!(cut.now(), first, "the clock already reads that midnight");
        assert!(!cut.rests_at_midnight() && !cut.may_be_saved());
        // A save there would lose the month's work, so it is refused.
        let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
        let refused = persist::save(&mut cut, &saves, SaveKind::Manual, "part way");
        assert!(refused.is_err() && cut.is_dirty());
        // As is one the host makes, which first asks the world whether it would load.
        let kind = SaveKind::Autosave;
        let refused = persist::save_loadable(&mut cut, &saves, kind, "part way", content(), false);
        assert!(refused.is_err() && cut.is_dirty());
        // A change of mode waits for a midnight whose day is still to come.
        cut.set_speed(SPEED_MAX).expect("Max");
        assert_eq!(cut.mode(), Mode::Detailed);
        cut.set_speed(SPEED_1X).expect("1x");
        // Settled where it stands: the month and the year, and no minute lived.
        assert_eq!((cut.minutes_to_rest(), cut.minutes_to_midnight()), (0, 0));
        let settled = cut.settle().expect("settles");
        assert_eq!(
            (settled.minutes, settled.days, settled.months, settled.years),
            (0, 0, 1, years)
        );
        assert!(cut.rests_at_midnight() && cut.may_be_saved());
        assert_eq!(cut.now(), first);
        assert_same("settled at its midnight", &whole, &cut);

        // Saved, loaded and lived on, as if never stopped.
        let mut resumed = load(&save(&mut cut, dir.path(), "settled"));
        resumed.advance_minutes(MINUTES_PER_DAY).expect("advances");
        whole.advance_minutes(MINUTES_PER_DAY).expect("advances");
        assert_same("the day after", &whole, &resumed);

        // A change of resolution waits as a change of mode does.
        let mut waiting = stopped_after_the_days_step(&eve);
        let all: Vec<_> = waiting.land().settlements.iter().map(|x| x.id).collect();
        waiting.set_household_resolved(all);
        assert!(waiting.household_resolved().is_empty());
        waiting.settle().expect("settles");
        assert!(waiting.household_resolved().is_empty());
        waiting.advance_minutes(MINUTES_PER_DAY).expect("advances");
        assert!(!waiting.household_resolved().is_empty());
    }
}

/// Lives on, a piece at a time, until the clock stands among a minute's events.
fn stop_in_a_minute(sim: &mut Sim) {
    while sim.minutes_to_rest() == 0 {
        sim.advance_minutes_or_stop(60, &mut || true)
            .expect("advances");
    }
}

#[test]
fn a_minute_begun_is_finished_while_paused_and_no_other_is_begun() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = load(&founded(dir.path()));
    sim.set_paused(false);
    stop_in_a_minute(&mut sim);
    let at = sim.now().minutes();
    sim.set_paused(true);
    assert!(sim.unlived() && !sim.may_be_saved());
    // However much is paid and however often it is stopped, a minute on and no further.
    while sim.unlived() {
        sim.advance_paid_or_stop(1e6, &mut || true)
            .expect("advances");
    }
    assert_eq!(sim.now().minutes(), at + 1);
    assert!(!sim.part_way() && sim.may_be_saved());
    let more = sim.advance_paid_or_stop(1e6, &mut || true).expect("ok");
    assert_eq!(more, civ_sim::Advance::default());
}

#[test]
fn time_paid_is_lived_the_same_however_it_is_stopped() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let mut whole = load(&start);
    whole.set_paused(false);
    whole.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let mut sim = load(&start);
    sim.set_paused(false);
    let (from, mut paid) = (sim.now().minutes(), 0.0);
    let mut rng = Rng64::seed_from_u64(11);
    let day = (MINUTES_PER_DAY * 60) as f64;
    while paid < day || sim.unlived() {
        // Paid while a minute is unlived too: what is not lived yet stays paid.
        let pay = (rng.next_f64() * 400.0).floor().min(day - paid);
        paid += pay;
        let mut left = 1 + rng.below(12);
        sim.advance_paid_or_stop(pay, &mut || {
            left = left.saturating_sub(1);
            left == 0
        })
        .expect("advances");
        let lived = (sim.now().minutes() - from) as f64 * 60.0;
        assert!(lived < paid + 60.0, "{lived} lived of {paid} paid");
    }
    assert_same("a day paid in pieces", &whole, &sim);
}

#[test]
fn an_accelerated_day_stopped_anywhere_ends_at_its_midnight() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = founded(dir.path());
    let mut whole = load_to_live(&start, Way::Accelerated);
    whole
        .advance_minutes(3 * MINUTES_PER_DAY)
        .expect("advances");
    whole.set_speed(SPEED_1X).expect("1x");
    let mut cut = load_to_live(&start, Way::Accelerated);
    cut.set_paused(false);
    let mut rng = Rng64::seed_from_u64(5);
    for day in 1..=3 {
        let midnight = cut.now().minutes() + MINUTES_PER_DAY;
        while cut.now().minutes() < midnight || cut.part_way() {
            assert!(cut.unlived() && cut.lives_by_day());
            let mut left = 1 + rng.below(20);
            cut.advance_by_day_or_stop(0.0, &mut || {
                left = left.saturating_sub(1);
                left == 0
            })
            .expect("advances");
            assert!(cut.now().minutes() <= midnight, "a day at most");
            if day == 3 && cut.now().minutes() < midnight {
                // A Detailed speed chosen now waits for the day to end.
                cut.set_speed(SPEED_1X).expect("1x");
                assert_eq!(cut.mode(), Mode::Accelerated);
            }
        }
    }
    assert_eq!(cut.mode(), Mode::Detailed);
    assert!(!cut.lives_by_day() && !cut.unlived());
    whole.set_paused(false);
    assert_same("three days at Max, stopped anywhere", &whole, &cut);
}

#[test]
fn a_world_whose_minute_never_ends_is_saved_as_it_stands() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = load(&founded(dir.path()));
    sim.set_paused(false);
    // Two things in one minute are taken for a minute without end.
    sim.set_event_limit_for_tests(1);
    let ended = sim.advance_minutes(MINUTES_PER_DAY);
    assert!(ended.is_err());
    assert!(sim.stuck() && sim.part_way() && sim.is_dirty());
    // Paused, it is not tried again.
    sim.set_paused(true);
    assert!(!sim.unlived());
    let tried = sim.advance_paid_or_stop(0.0, &mut || false).expect("ok");
    assert_eq!(tried, civ_sim::Advance::default());
    // Its minute's boundaries were done before its events, so nothing due is lost by a save.
    assert!(sim.may_be_saved());
    let mut loaded = load(&save(&mut sim, dir.path(), "stuck"));
    assert_eq!(loaded.now(), sim.now());
    loaded.advance_minutes(MINUTES_PER_DAY).expect("lives on");
    // And if the minute ends after all, the clock goes on.
    sim.set_event_limit_for_tests(1_000_000);
    sim.advance_to_midnight().expect("lives on");
    assert!(!sim.stuck() && sim.rests_at_midnight());
}
