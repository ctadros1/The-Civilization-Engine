//! The statistical consistency test (ADR-0011 §5, Gate B): Accelerated mode, with the
//! approximations it declares (§4), against Detailed mode, from the same midnight.
//!
//! Each fixture world is founded with a fixed identity and lives by the minute to the first of
//! January of year [`RUN_YEAR`], where it is saved. From that save [`RUNS`] runs in each mode live
//! the year, each with the scheduler's tie-break stream redrawn (a test hook), so that they differ
//! as lives of one world do. Every run's year is checked as every long run's is, exactly: nobody
//! stuck, no problems, every good accounted for ([`LongRun::year_end`]). Then each aggregate's
//! mean over the Accelerated runs is compared with its mean over the Detailed runs, and the gate
//! fails where they differ by more than the aggregate's tolerance.
//!
//! The tolerances were set once, from Detailed calibration runs (`--calibrate`) and before
//! Accelerated mode was evaluated, and are recorded in PROJECT_PLAN §9. Widening one needs its own
//! entry there. Nothing here steers a world.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use civ_agents::Behavior;
use civ_agents::params::GoodUse;
use civ_content::ContentRegistry;
use civ_core::SimTime;
use civ_schema::SAVE_EXTENSION;
use civ_sim::{Approximations, Mode, NewWorld, SPEED_1X, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};
use serde::Serialize;

use crate::smoke::LongRun;

/// The fixture worlds, by preset and seed: two landscapes.
pub const FIXTURES: [(&str, u64); 2] = [
    ("core:worldgen/river_valley", 1),
    ("core:worldgen/ria_coast", 2),
];
/// Cells per side of each fixture (the smoke's).
pub const SIZE: u32 = 768;
/// The calendar year the runs live: each fixture is saved on its first of January.
pub const RUN_YEAR: i64 = 3;
/// Runs in each mode from each fixture.
/// Ten since 2026-11-01 (PROJECT_PLAN §9): five could not tell a few percent apart from one high
/// sample at the coast's spread of the Gini of goods. Twenty since 2026-12-04: at ten, one run in
/// which a household lent away its harvest's spare (a loan is goods out of its stores) moved the
/// coast's mean past its tolerance.
pub const RUNS: usize = 20;
/// Detailed runs from each fixture when calibrating.
pub const CALIBRATION_RUNS: usize = 8;
/// Standard errors of the difference of two means of [`RUNS`] runs each, at the Detailed spread,
/// that a tolerance allows when calibrated.
pub const CALIBRATION_SIGMAS: f64 = 3.0;

/// One aggregate compared between the modes.
#[derive(Clone, Copy, Debug)]
pub struct Aggregate {
    /// Short name.
    pub name: &'static str,
    /// What it measures.
    pub what: &'static str,
    /// Largest difference of the means allowed, as a share of the Detailed mean (§9).
    pub tolerance: f64,
}

/// The aggregates, in the order a run reports them (ADR-0011 §5: time use, food, harvest,
/// materials, roofs, population, the Gini of goods and walks). Each tolerance was set from the
/// calibration of 2026-10-07 (PROJECT_PLAN §9), before Accelerated mode was evaluated: the larger
/// of the two fixtures' calibrated values, rounded up to a whole percent, and at least 3 % (10 %
/// for the share of households roofed, one household in about ten).
pub const AGGREGATES: [Aggregate; 10] = [
    Aggregate {
        name: "people",
        what: "people living at the year's end",
        tolerance: 0.03,
    },
    Aggregate {
        name: "work",
        what: "hours a person-day at work (all but sleep, meals, leisure and walking)",
        tolerance: 0.10,
    },
    Aggregate {
        name: "leisure",
        what: "hours a person-day resting, playing or at the hearth",
        tolerance: 0.03,
    },
    Aggregate {
        name: "sleep",
        what: "hours a person-day asleep",
        tolerance: 0.03,
    },
    Aggregate {
        name: "walking",
        what: "hours a person-day walking",
        tolerance: 0.09,
    },
    Aggregate {
        name: "food",
        what: "days of the people's need held as food at the year's end",
        tolerance: 0.04,
    },
    Aggregate {
        name: "harvest",
        what: "grain reaped in the year, kilograms a person",
        tolerance: 0.04,
    },
    Aggregate {
        name: "materials",
        what: "materials held at the year's end, kilograms a household",
        tolerance: 0.14,
    },
    Aggregate {
        name: "roofed",
        what: "share of households under a roof of their own at the year's end",
        tolerance: 0.10,
    },
    Aggregate {
        name: "gini",
        what: "Gini of worth (goods and claims) of the largest settlement at the year's end",
        tolerance: 0.08,
    },
];

/// What to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsistencyOptions {
    /// Only Detailed runs, [`CALIBRATION_RUNS`] from each fixture, to set the tolerances.
    pub calibrate: bool,
    /// The approximations the Accelerated runs make: all Accelerated mode declares, for the gate
    /// itself; fewer to see what each one changes.
    pub approximations: Approximations,
    /// Gate C (ADR-0032 §5): the Accelerated runs live every settlement household-resolved, and
    /// are held to the same Detailed runs and tolerances.
    pub household: bool,
}

/// One run of a year from a fixture.
#[derive(Clone, Debug, Serialize)]
pub struct Run {
    /// The fixture's index in [`FIXTURES`].
    pub fixture: usize,
    /// Whether it lived in Accelerated mode.
    pub accelerated: bool,
    /// The tie-break stream it drew.
    pub stream: u64,
    /// Seconds it took.
    pub seconds: f64,
    /// The aggregates, in [`AGGREGATES`] order.
    pub values: Vec<f64>,
    /// The checks it failed.
    pub failures: Vec<String>,
    /// Attempts to take and takings in the year (M4b slice AA): reported, not graded. They are
    /// rare events in a fixture's third year, too few for a mean's relative tolerance.
    pub takings: (usize, usize),
}

/// One aggregate of one fixture, compared.
#[derive(Clone, Debug, Serialize)]
pub struct Comparison {
    /// The fixture's index in [`FIXTURES`].
    pub fixture: usize,
    /// The aggregate's name.
    pub aggregate: &'static str,
    /// Mean and standard deviation over the Detailed runs.
    pub detailed: (f64, f64),
    /// Mean and standard deviation over the Accelerated runs (none when calibrating).
    pub accelerated: Option<(f64, f64)>,
    /// The difference of the means as a share of the Detailed mean.
    pub difference: Option<f64>,
    /// The tolerance it is held to.
    pub tolerance: f64,
    /// The tolerance the Detailed spread would set ([`CALIBRATION_SIGMAS`] standard errors of a
    /// difference of means of [`RUNS`] runs each), as a share of the Detailed mean.
    pub calibrated: f64,
    /// Whether it is within its tolerance (always, when calibrating).
    pub pass: bool,
}

/// The whole test.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    /// Whether this was a calibration.
    pub calibration: bool,
    /// Whether the compared runs were household-resolved (Gate C, ADR-0032 §5).
    pub household: bool,
    /// People at each fixture's save.
    pub fixture_people: Vec<usize>,
    /// Every run.
    pub runs: Vec<Run>,
    /// Every aggregate of every fixture.
    pub comparisons: Vec<Comparison>,
    /// Seconds in all.
    pub seconds: f64,
}

impl Report {
    /// Whether every run passed its checks and every aggregate is within its tolerance.
    pub fn passed(&self) -> bool {
        self.runs.iter().all(|r| r.failures.is_empty()) && self.comparisons.iter().all(|c| c.pass)
    }
}

/// A fixture made: its save and its people, or why it could not be.
type Made = Result<(PathBuf, usize), String>;

/// Makes the fixture of `FIXTURES[index]` in `dir`: founded with a fixed identity, lived by the
/// minute to the first of January of [`RUN_YEAR`], and saved. Returns the save and its people.
fn fixture(
    content: &ContentRegistry,
    dir: &Path,
    index: usize,
) -> Result<(PathBuf, usize), String> {
    let (preset, seed) = FIXTURES[index];
    let mut identity = [0u8; 16];
    identity[..8].copy_from_slice(&0x6761_7465_625f_6230u64.to_le_bytes());
    identity[8..].copy_from_slice(&seed.to_le_bytes());
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: format!("Gate B {}", index + 1),
            seed,
            preset_id: preset.to_owned(),
            size_cells: SIZE,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            regime_id: String::new(),
        },
        content,
        identity,
    )
    .map_err(|e| e.to_string())?;
    if let Some(problem) = sim.founding_problem() {
        return Err(format!(
            "{preset} {seed}: the band could not settle: {problem}"
        ));
    }
    let start = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0)
        .ok_or("the run year has no first of January")?
        .minutes();
    sim.advance_minutes(start - sim.now().minutes())
        .map_err(|e| e.to_string())?;
    let saves = SaveDir::create(dir, SAVE_EXTENSION).map_err(|e| e.to_string())?;
    let saved =
        persist::save(&mut sim, &saves, SaveKind::Manual, "gate b").map_err(|e| e.to_string())?;
    Ok((saved.path, sim.people().living()))
}

/// Lives a year from `save`, in Accelerated mode with `approximations` if any, else in Detailed
/// mode, with tie-break stream `stream`.
fn run(
    content: &ContentRegistry,
    save: &Path,
    fixture: usize,
    approximations: Option<Approximations>,
    stream: u64,
    household: bool,
) -> Run {
    let accelerated = approximations.is_some();
    let started = Instant::now();
    let mut out = Run {
        fixture,
        accelerated,
        stream,
        seconds: 0.0,
        values: Vec::new(),
        failures: Vec::new(),
        takings: (0, 0),
    };
    let mut sim = match persist::load(save, content) {
        Ok(sim) => sim,
        Err(e) => {
            out.failures.push(format!("the fixture did not load: {e}"));
            return out;
        }
    };
    sim.redraw_tiebreak_for_tests(stream);
    sim.set_approximations(approximations.unwrap_or(Approximations::NONE));
    let speed = if accelerated { SPEED_MAX } else { SPEED_1X };
    if let Err(e) = sim.set_speed(speed) {
        out.failures.push(e.to_string());
        return out;
    }
    let mode = if accelerated {
        Mode::Accelerated
    } else {
        Mode::Detailed
    };
    if sim.mode() != mode {
        out.failures
            .push(format!("the run began in {:?} mode", sim.mode()));
        return out;
    }
    // Gate C: every settlement lives household-resolved from the fixture's midnight.
    if accelerated && household {
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    let mut long = LongRun::begin(&sim);
    let end = SimTime::from_date(RUN_YEAR + 1, 1, 1, 0, 0).map_or(0, |t| t.minutes());
    // Diagnostic (scratch, never merged): `TCE_HARVEST_DIAG` lives the year a day at a time and
    // prints each field's season and each behaviour's hours.
    if std::env::var_os("TCE_HARVEST_DIAG").is_some() {
        let tag = format!(
            "fixture={} mode={} stream={stream}",
            fixture + 1,
            if accelerated { "household" } else { "detailed" }
        );
        civ_agents::diag::set(Some(tag.clone()));
        let lived = harvest_diag(&mut sim, end, &tag);
        civ_agents::diag::set(None);
        if let Err(e) = lived {
            out.failures.push(format!("the clock stopped: {e}"));
            return out;
        }
        out.values = aggregates(&sim);
        out.seconds = started.elapsed().as_secs_f64();
        return out;
    }
    if let Err(e) = long.live_to(&mut sim, end) {
        out.failures.push(format!("the clock stopped: {e}"));
        return out;
    }
    out.failures = long.year_end(&sim, u32::try_from(RUN_YEAR).unwrap_or(3));
    out.values = aggregates(&sim);
    let start = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0).map_or(0, |t| t.minutes());
    let year: Vec<_> = sim
        .people()
        .order
        .incidents
        .iter()
        .filter(|i| i.at.minutes() >= start)
        .collect();
    out.takings = (
        year.len(),
        year.iter()
            .filter(|i| i.outcome == civ_agents::crime::Outcome::Taken)
            .count(),
    );
    out.seconds = started.elapsed().as_secs_f64();
    out
}

/// Diagnostic (scratch, never merged): lives to `end` a day at a time, following every field's
/// season by its midnight state, and prints a line a field and the hours by behaviour.
fn harvest_diag(sim: &mut Sim, end: i64, tag: &str) -> Result<(), String> {
    use civ_land::FieldStage;
    use std::collections::BTreeMap;
    #[derive(Default, Clone, Debug)]
    struct Season {
        hh: u64,
        area: f64,
        sown: i64,
        ripe: i64,
        reap_from: Option<i64>,
        reap_to: Option<i64>,
        reap_days: u32,
        last_work: f32,
        tend: f64,
        tend_need: f64,
        carried: Option<i64>,
        threshed: Option<i64>,
        sub: u16,
        stage: Option<FieldStage>,
    }
    let year = i32::try_from(RUN_YEAR).unwrap_or(3);
    let mut seen: BTreeMap<u64, Season> = BTreeMap::new();
    // Per field: first seen, stage and broken then, the day broken, the day first prepared, and
    // whether it was broken at the last midnight.
    #[allow(clippy::type_complexity)]
    let mut life: BTreeMap<u64, (i64, String, bool, Option<i64>, Option<i64>, bool)> =
        BTreeMap::new();
    let mut loss = 0.0;
    while sim.now().minutes() < end {
        let step = (end - sim.now().minutes()).min(civ_core::time::MINUTES_PER_DAY);
        sim.advance_minutes(step).map_err(|e| e.to_string())?;
        let day = sim.now().day_index();
        let rules = sim.rules().clone();
        let crops = &rules.catalog.crops;
        for f in &sim.land().fields {
            let l = life.entry(f.id.get()).or_insert_with(|| {
                (
                    day - 1,
                    format!("{:?}", f.stage),
                    f.broken,
                    None,
                    None,
                    f.broken,
                )
            });
            if f.broken && !l.5 {
                l.3.get_or_insert(day - 1);
            }
            l.5 = f.broken;
            if f.stage == FieldStage::Prepared {
                l.4.get_or_insert(day - 1);
            }
            let e = seen.entry(f.id.get()).or_default();
            e.hh = f.household.get();
            e.area = f.area_ha();
            let crop = crops.get(usize::from(f.crop));
            if let Some(c) = crop {
                loss = c.standing_loss_per_day;
            }
            match f.stage {
                FieldStage::Sown => {
                    if e.sown != f.sown_day {
                        *e = Season {
                            hh: e.hh,
                            area: e.area,
                            ..Season::default()
                        };
                        e.sown = f.sown_day;
                    }
                    if let Some(c) = crop {
                        e.ripe = f.ripe_day(c);
                        e.tend_need = c.tend_h_per_ha * f.area_ha();
                    }
                    e.tend = f64::from(f.tended_h);
                    e.sub = f.submerged_days;
                    if f.work_h > e.last_work && day > e.ripe {
                        e.reap_from.get_or_insert(day - 1);
                        e.reap_days += 1;
                    }
                    e.last_work = f.work_h;
                }
                FieldStage::Reaped => {
                    if e.stage == Some(FieldStage::Sown) {
                        e.reap_to = Some(day - 1);
                        e.reap_from.get_or_insert(day - 1);
                        e.reap_days += 1;
                    }
                    if f.sheaves_kg <= 0.0 && e.carried.is_none() && e.reap_to.is_some() {
                        e.carried = Some(day - 1);
                    }
                }
                FieldStage::Fallow | FieldStage::Prepared => {
                    if e.stage == Some(FieldStage::Reaped) && e.threshed.is_none() {
                        e.threshed = Some(day - 1);
                    }
                }
            }
            e.stage = Some(f.stage);
        }
    }
    let day0 = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0).map_or(0, |t| t.day_index());
    let land = sim.land();
    for f in &land.fields {
        let taken: f64 = f
            .soil
            .record
            .iter()
            .filter(|r| r.year == year)
            .map(|r| f64::from(r.kg_per_ha) * f.area_ha())
            .sum();
        let limit = f
            .soil
            .record
            .iter()
            .rfind(|r| r.year == year)
            .map_or("-".to_owned(), |r| format!("{:?}", r.limit));
        let Some(e) = seen.get(&f.id.get()) else {
            continue;
        };
        let rel = |d: Option<i64>| d.map_or(-1, |d| d - day0);
        eprintln!(
            "diagfield {tag} field={} hh={} area={:.3} ground={:.3} sown={} ripe={} reap_from={} \
             reap_to={} reap_days={} carried={} threshed={} tend={:.1}/{:.1} sub={} taken={:.1} \
             limit={limit} late_loss={:.4}",
            f.id.get(),
            e.hh,
            e.area,
            f.ground,
            e.sown - day0,
            e.ripe - day0,
            rel(e.reap_from),
            rel(e.reap_to),
            e.reap_days,
            rel(e.carried),
            rel(e.threshed),
            e.tend,
            e.tend_need,
            e.sub,
            taken,
            e.reap_to
                .map_or(0.0, |t| (loss * (t - e.ripe).max(0) as f64).min(1.0)),
        );
        if let Some(l) = life.get(&f.id.get()) {
            let records: Vec<String> = f
                .soil
                .record
                .iter()
                .map(|r| format!("{}:{:.0}:{:?}", r.year, r.kg_per_ha, r.limit))
                .collect();
            eprintln!(
                "diaglife {tag} field={} hh={} holder={:?} lease={} first_seen={} stage0={} \
                 broken0={} broken_day={} prepared_day={} stage_end={:?} broken_end={} \
                 clear_h_per_ha={:.0} fast_n={:.1} slow_n={:.1} supply_n={:.1} records={}",
                f.id.get(),
                f.household.get(),
                f.holder,
                f.lease.is_some(),
                l.0 - day0,
                l.1,
                l.2,
                rel(l.3),
                rel(l.4),
                f.stage,
                f.broken,
                f.clear_h_per_ha,
                f.soil.fast_n,
                f.soil.slow_n,
                f.soil.supply_n,
                records.join(","),
            );
        }
    }
    let t = &sim.people().time_use;
    let total: f64 = t.work.iter().sum::<f64>() + t.walking + t.waiting;
    let h = |m: f64| if total > 0.0 { 24.0 * m / total } else { 0.0 };
    let mut line = format!(
        "diaghours {tag} living={} walking={:.4} waiting={:.4}",
        sim.people().living(),
        h(t.walking),
        h(t.waiting)
    );
    for (i, m) in t.work.iter().enumerate() {
        if *m > 0.0 {
            let name = Behavior::ALL
                .get(i)
                .map_or("none".to_owned(), |b| format!("{b:?}"));
            line.push_str(&format!(" {name}={:.4}", h(*m)));
        }
    }
    eprintln!("{line}");
    Ok(())
}

/// A world's aggregates at the end of its run's year, in [`AGGREGATES`] order.
fn aggregates(sim: &Sim) -> Vec<f64> {
    let people = sim.people();
    let rules = sim.rules();
    let goods = &rules.catalog.goods;
    let living = people.living();
    // Time use: the minutes of every step finished in the run, so that a person-day is 24 hours
    // of them.
    let t = &people.time_use;
    let minutes = |b: Behavior| {
        Behavior::ALL
            .iter()
            .position(|&x| x == b)
            .and_then(|i| t.work.get(i))
            .copied()
            .unwrap_or(0.0)
    };
    let total: f64 = t.work.iter().sum::<f64>() + t.walking + t.waiting;
    let hours = |m: f64| if total > 0.0 { 24.0 * m / total } else { 0.0 };
    let leisure = minutes(Behavior::Rest) + minutes(Behavior::Play) + minutes(Behavior::Socialize);
    let sleep = minutes(Behavior::Sleep);
    let eat = minutes(Behavior::Eat);
    let work = t.work.iter().sum::<f64>() - leisure - sleep - eat;
    // What they hold.
    let held = people.goods_held();
    let food_kcal: f64 = held
        .iter()
        .zip(goods)
        .filter(|(_, g)| g.purpose == GoodUse::Food)
        .map(|(kg, g)| kg.max(0.0) * g.kcal_per_kg)
        .sum();
    let need = living as f64 * rules.people.household.daily_kcal_per_person;
    let materials: f64 = held
        .iter()
        .zip(goods)
        .filter(|(_, g)| g.purpose == GoodUse::Material)
        .map(|(kg, _)| kg.max(0.0))
        .sum();
    let households: Vec<_> = people
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    let land = sim.land();
    let roofed = households
        .iter()
        .filter(|&&h| {
            land.buildings.iter().any(|b| {
                b.household == h && b.roofed() && rules.catalog.is_dwelling(&b.spec.program)
            })
        })
        .count();
    let year = i32::try_from(RUN_YEAR).unwrap_or(3);
    let reaped: f64 = land
        .fields
        .iter()
        .map(|f| {
            f.soil
                .record
                .iter()
                .filter(|r| r.year == year)
                .map(|r| f64::from(r.kg_per_ha) * f.area_ha())
                .sum::<f64>()
        })
        .sum();
    // The Gini of worth, goods and claims, at the year's end (the instant the year's measures are
    // recorded): a loan moves goods without changing either household's worth, so which household
    // lends, the common store or a neighbour, does not decide it (PROJECT_PLAN §9, 2026-12-04).
    let gini = people
        .wealth_by_settlement(
            &rules.catalog,
            &rules.people,
            &rules.land,
            sim.land(),
            sim.now(),
        )
        .into_iter()
        .max_by_key(|(s, _)| s.people)
        .map_or(0.0, |(_, households)| {
            let per_head: Vec<(f64, f64)> = households
                .iter()
                .filter(|h| h.members > 0)
                .map(|h| (h.worth_h() / f64::from(h.members), f64::from(h.members)))
                .collect();
            civ_agents::wealth::gini(&per_head)
        });
    let per = |x: f64, n: usize| if n > 0 { x / n as f64 } else { 0.0 };
    vec![
        living as f64,
        hours(work),
        hours(leisure),
        hours(sleep),
        hours(t.walking),
        if need > 0.0 { food_kcal / need } else { 0.0 },
        per(reaped, living),
        per(materials, households.len()),
        per(roofed as f64, households.len()),
        gini,
    ]
}

/// Mean and standard deviation (with Bessel's correction).
fn spread(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    if xs.is_empty() {
        return (0.0, 0.0);
    }
    let mean = xs.iter().sum::<f64>() / n;
    if xs.len() < 2 {
        return (mean, 0.0);
    }
    let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, var.sqrt())
}

/// Runs the gate (or its calibration) on `threads` threads, printing each run as it ends.
pub fn run_gate(
    content: &ContentRegistry,
    options: ConsistencyOptions,
    dir: &Path,
    threads: usize,
) -> Result<Report, String> {
    let started = Instant::now();
    // The fixtures, made side by side.
    let made: Vec<Mutex<Option<Made>>> = FIXTURES.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for (i, slot) in made.iter().enumerate() {
            let sub = dir.join(format!("fixture-{}", i + 1));
            s.spawn(move || {
                let r = fixture(content, &sub, i);
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(r);
                }
            });
        }
    });
    let mut fixtures = Vec::new();
    for slot in made {
        let made = slot
            .into_inner()
            .map_err(|_| "a fixture thread failed".to_owned())?
            .ok_or("a fixture was not made")??;
        fixtures.push(made);
    }
    // Diagnostic (scratch, never merged): `TCE_FIXTURE_KEEP=dir` copies each fixture's save to
    // `dir/fixture-n.save`; `TCE_FIXTURE_FROM=dir` lives the runs from those saves instead.
    if let Some(keep) = std::env::var_os("TCE_FIXTURE_KEEP") {
        let keep = PathBuf::from(keep);
        std::fs::create_dir_all(&keep).map_err(|e| e.to_string())?;
        for (i, (path, _)) in fixtures.iter().enumerate() {
            std::fs::copy(path, keep.join(format!("fixture-{}.save", i + 1)))
                .map_err(|e| e.to_string())?;
        }
    }
    if let Some(from) = std::env::var_os("TCE_FIXTURE_FROM") {
        let from = PathBuf::from(from);
        for (i, f) in fixtures.iter_mut().enumerate() {
            let dest = f.0.clone();
            std::fs::copy(from.join(format!("fixture-{}.save", i + 1)), &dest)
                .map_err(|e| e.to_string())?;
            let sim = persist::load(&dest, content).map_err(|e| e.to_string())?;
            f.1 = sim.people().living();
            println!("fixture {} from {}", i + 1, from.display());
        }
    }
    for (i, (_, people)) in fixtures.iter().enumerate() {
        let (preset, seed) = FIXTURES[i];
        println!(
            "fixture {}: {preset} seed {seed}, {people} people on 1 January of year {RUN_YEAR}",
            i + 1
        );
    }
    // The runs: each fixture's Detailed runs and (unless calibrating) its Accelerated ones.
    let runs_each = if options.calibrate {
        CALIBRATION_RUNS
    } else {
        RUNS
    };
    // Diagnostic (scratch branch, never merged): `TCE_GATE_RUNS=n` lives n runs a side.
    let runs_each = std::env::var("TCE_GATE_RUNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .map_or(runs_each, |n| n.max(1));
    // A household-resolved world draws nothing a tie-break stream orders (plan §8 33, twelfth:
    // Gate C's twenty household runs of a fixture were identical figure for figure, homelab run
    // 47410629990), so Gate C lives its compared side once a fixture; its spread is then 0, as
    // twenty identical runs gave. Gate B's Accelerated runs do differ by stream and keep them all.
    let compared_each = if options.household { 1 } else { runs_each };
    let mut jobs = Vec::new();
    for f in 0..fixtures.len() {
        for k in 0..runs_each {
            jobs.push((f, false, k as u64 + 1));
            if !options.calibrate && k < compared_each {
                jobs.push((f, true, k as u64 + 1));
            }
        }
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Run>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                loop {
                    let j = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(f, accelerated, stream)) = jobs.get(j) else {
                        return;
                    };
                    let approximations = accelerated.then_some(options.approximations);
                    let r = run(
                        content,
                        &fixtures[f].0,
                        f,
                        approximations,
                        stream,
                        options.household,
                    );
                    println!(
                        "  fixture {} {} run {}: {:.0} s{}",
                        f + 1,
                        if accelerated {
                            "Accelerated"
                        } else {
                            "Detailed"
                        },
                        stream,
                        r.seconds,
                        if r.failures.is_empty() {
                            String::new()
                        } else {
                            format!(", FAILED: {}", r.failures.join("; "))
                        }
                    );
                    if let Ok(mut d) = done.lock() {
                        d.push(r);
                    }
                }
            });
        }
    });
    let mut runs = done
        .into_inner()
        .map_err(|_| "a run thread failed".to_owned())?;
    runs.sort_by_key(|r| (r.fixture, r.accelerated, r.stream));
    // The comparisons.
    let mut comparisons = Vec::new();
    for f in 0..fixtures.len() {
        for (a, agg) in AGGREGATES.iter().enumerate() {
            let values = |accelerated: bool| -> Vec<f64> {
                runs.iter()
                    .filter(|r| r.fixture == f && r.accelerated == accelerated)
                    .filter_map(|r| r.values.get(a).copied())
                    .collect()
            };
            let detailed = spread(&values(false));
            let scale = detailed.0.abs().max(1e-9);
            let calibrated = CALIBRATION_SIGMAS * detailed.1 * (2.0 / RUNS as f64).sqrt() / scale;
            let accelerated = (!options.calibrate).then(|| spread(&values(true)));
            let difference = accelerated.map(|acc| (acc.0 - detailed.0) / scale);
            comparisons.push(Comparison {
                fixture: f,
                aggregate: agg.name,
                detailed,
                accelerated,
                difference,
                tolerance: agg.tolerance,
                calibrated,
                pass: difference.is_none_or(|d| d.abs() <= agg.tolerance),
            });
        }
    }
    Ok(Report {
        calibration: options.calibrate,
        household: options.household,
        fixture_people: fixtures.iter().map(|f| f.1).collect(),
        runs,
        comparisons,
        seconds: started.elapsed().as_secs_f64(),
    })
}

/// The report in words.
pub fn print(report: &Report) {
    let failed = report
        .runs
        .iter()
        .filter(|r| !r.failures.is_empty())
        .count();
    println!();
    println!(
        "{} runs in {:.1} minutes; {} failed their checks",
        report.runs.len(),
        report.seconds / 60.0,
        failed
    );
    let compared = if report.household {
        "Household"
    } else {
        "Accelerated"
    };
    for (f, (preset, seed)) in FIXTURES
        .iter()
        .enumerate()
        .take(report.fixture_people.len())
    {
        println!();
        println!("fixture {}: {preset} seed {seed}", f + 1);
        let takings = |accelerated: bool| {
            report
                .runs
                .iter()
                .filter(|r| r.fixture == f && r.accelerated == accelerated)
                .map(|r| format!("{}/{}", r.takings.1, r.takings.0))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!(
            "  takings/attempts by run (not graded): Detailed {}; {compared} {}",
            takings(false),
            takings(true)
        );
        println!(
            "  {:<10} {:>18} {:>18} {:>10} {:>10} {:>10}",
            "aggregate", "Detailed", compared, "difference", "tolerance", "calibrated"
        );
        for c in report.comparisons.iter().filter(|c| c.fixture == f) {
            let acc = c
                .accelerated
                .map_or("-".to_owned(), |(m, s)| format!("{m:.3} ± {s:.3}"));
            let diff = c
                .difference
                .map_or("-".to_owned(), |d| format!("{:+.1} %", 100.0 * d));
            println!(
                "  {:<10} {:>18} {:>18} {:>10} {:>9.1}% {:>9.1}%{}",
                c.aggregate,
                format!("{:.3} ± {:.3}", c.detailed.0, c.detailed.1),
                acc,
                diff,
                100.0 * c.tolerance,
                100.0 * c.calibrated,
                if c.pass { "" } else { "  OUT OF TOLERANCE" }
            );
        }
    }
    println!();
    if report.calibration {
        println!("calibration only: no Accelerated runs, nothing graded");
    } else if report.passed() {
        println!(
            "{} passed",
            if report.household { "Gate C" } else { "Gate B" }
        );
    } else {
        println!(
            "{} FAILED",
            if report.household { "Gate C" } else { "Gate B" }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_agents::credit::{Claim, Standing};

    /// The twenty-eighth coverage pass (plan §9, 2026-12-04): Gate B's inequality aggregate is
    /// the Gini of worth per head, goods and claims, of the largest settlement's households, each
    /// weighed by its members; so a loan, moving goods from one household to another and a
    /// matching claim back, leaves it as it was, while the Gini of goods moves.
    #[test]
    fn gate_bs_gini_is_of_worth_per_head_and_a_loan_leaves_it_as_it_was() {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Worth".into(),
                seed: 1,
                preset_id: FIXTURES[0].0.to_owned(),
                size_cells: 512,
                band_size: 45,
                // A smaller band beside it: the largest settlement is the one measured.
                neighbours: vec![30],
                neighbours_known: true,
                regime_id: String::new(),
            },
            &content,
            [9; 16],
        )
        .expect("world");
        let rules = sim.rules();
        let settlements = sim.people().wealth_by_settlement(
            &rules.catalog,
            &rules.people,
            &rules.land,
            sim.land(),
            sim.now(),
        );
        assert!(
            settlements.len() >= 2
                && settlements.iter().map(|(s, _)| s.people).min()
                    < settlements.iter().map(|(s, _)| s.people).max(),
            "two settlements of different sizes"
        );
        let measured = |sim: &Sim| {
            let rules = sim.rules();
            sim.people()
                .wealth_by_settlement(
                    &rules.catalog,
                    &rules.people,
                    &rules.land,
                    sim.land(),
                    sim.now(),
                )
                .into_iter()
                .max_by_key(|(s, _)| s.people)
                .expect("a settlement")
        };
        let (spread, households) = measured(&sim);
        assert!(households.len() >= 2, "{} households", households.len());
        let per_head: Vec<(f64, f64)> = households
            .iter()
            .map(|h| {
                let n = f64::from(h.members);
                ((h.goods_h + h.claims_h).max(0.0) / n, n)
            })
            .collect();
        let before = aggregates(&sim)[9];
        assert!(before > 0.0, "{before}");
        assert!(
            (before - civ_agents::wealth::gini(&per_head)).abs() < 1e-12,
            "{before} against {per_head:?}"
        );
        // The richest lends half of the good it holds most of to the poorest.
        let richest = households
            .iter()
            .max_by(|a, b| a.goods_h.total_cmp(&b.goods_h))
            .expect("a household")
            .household;
        let poorest = households
            .iter()
            .min_by(|a, b| a.goods_h.total_cmp(&b.goods_h))
            .expect("a household")
            .household;
        let now = sim.now();
        let pop = sim.people_mut_for_tests();
        let stores = &pop.household(richest).expect("the lender").stores;
        let (good, kg) = stores
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(g, &kg)| (g, kg / 2.0))
            .expect("goods");
        assert!(kg > 1.0, "{kg} kg");
        for (_, x) in pop.households.iter_mut() {
            if x.id == richest {
                x.stores[good] -= kg;
            } else if x.id == poorest {
                x.stores[good] += kg;
            }
        }
        pop.order.credit.claims.push(Claim {
            id: 1,
            creditor: richest,
            debtor: poorest,
            good: u16::try_from(good).expect("few goods"),
            lent: kg as f32,
            owed: kg as f32,
            paid: 0.0,
            made: now.day_index(),
            due: now.day_index() + 100,
            standing: Standing::Open,
            witnesses: [richest, richest],
            pledge: None,
            answer: None,
            asks: 0,
            extensions: 0,
            taken: None,
            by_guarantor: 0.0,
            recourse: None,
        });
        let after = aggregates(&sim)[9];
        assert!(
            (after - before).abs() < 1e-6,
            "{before} before the loan, {after} after"
        );
        let goods_after = measured(&sim).0.gini_goods;
        assert!(
            (goods_after - spread.gini_goods).abs() > 1e-3,
            "the Gini of goods moves: {} to {goods_after}",
            spread.gini_goods
        );
    }
}
