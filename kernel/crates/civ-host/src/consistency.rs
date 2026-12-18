//! The statistical consistency test (ADR-0011 §5, Gate B): Accelerated mode, with the
//! approximations it declares (§4), against Detailed mode, from the same midnight.
//!
//! Each fixture world is founded with a fixed identity and lives by the minute to the first of
//! January of year [`RUN_YEAR`], where it is saved. From that save [`RUNS`] runs in each mode live
//! the year, each with the scheduler's tie-break stream redrawn (a test hook), so that they differ
//! as lives of one world do. Every run's year is checked as every long run's is, exactly: nobody
//! stuck, no problems, every good accounted for ([`LongRun::year_end`]). Then each aggregate's
//! mean over the Accelerated runs is compared with its mean over the Detailed runs, and the gate
//! fails where they differ by more than the aggregate's tolerance. Gate C (ADR-0032 §5) compares
//! [`HOUSEHOLD_RUNS`] household-resolved runs a fixture with the same Detailed runs, by their
//! mean, as Gate B compares its Accelerated runs.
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
use crate::spreads::{self, spread};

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
/// Gate C's household-resolved runs from each fixture (ADR-0032 §5 as amended 2026-12-17;
/// PROJECT_PLAN §9, "Gate C's household side lives three runs a fixture"). Three, so that a per-head
/// aggregate is not decided by one event in one run, an infant who dies or lives. Each lives the
/// fixture's first day Accelerated under its own tie-break stream (see `run`), since a
/// household-resolved world draws nothing a stream orders; their mean is held to the Detailed
/// mean by the same tolerances.
pub const HOUSEHOLD_RUNS: usize = 3;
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
    /// Welch's t of the difference: the difference of the means over the standard error both
    /// modes' spreads and run counts give (none when calibrating, when either mode has fewer than
    /// two runs to give a spread, or when neither varies). Read, not graded.
    pub t: Option<f64>,
    /// The least difference, as a share of the Detailed mean, that [`CALIBRATION_SIGMAS`] of
    /// those standard errors would tell from none: what the runs can detect (none when calibrating
    /// or when either mode has fewer than two runs). Read, not graded.
    pub detectable: Option<f64>,
    /// Whether the difference is beyond [`Comparison::detectable`] (|t| above
    /// [`CALIBRATION_SIGMAS`]): the notables' gate's grade by both sides' spreads (§8 37,
    /// sixteenth). None when calibrating, or when either mode has fewer than two runs and so no
    /// spread: unavailable, not guessed. Reported beside the tolerance, never in its place:
    /// [`Report::passed`] reads the tolerance alone.
    pub beyond_detectable: Option<bool>,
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

    /// The comparisons graded by both modes' spreads in words, beside the tolerances' verdict:
    /// those beyond what the runs detect, those out of tolerance yet within it (a difference the
    /// runs cannot tell from noise), and those not graded for want of a spread. None when
    /// calibrating.
    pub fn spreads_words(&self) -> Option<String> {
        if self.calibration {
            return None;
        }
        let graded: Vec<spreads::Graded> = self
            .comparisons
            .iter()
            .map(|c| spreads::Graded {
                name: format!("fixture {}'s {}", c.fixture + 1, c.aggregate),
                difference: c.difference,
                detectable: c.detectable,
                beyond: c.beyond_detectable,
                pass: c.pass,
            })
            .collect();
        Some(spreads::words(&graded))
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
            start_id: String::new(),
            cultures: Vec::new(),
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
/// mode, with tie-break stream `stream`. A `household` Accelerated run (Gate C) lives the first day
/// so and every later day household-resolved.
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
    let mut long = LongRun::begin(&sim);
    // Gate C: every settlement lives household-resolved from the fixture's second midnight. The
    // first day is lived Accelerated, as Gate B's compared runs live it, in the order the run's
    // own tie-break stream gives the events of an instant: a household-resolved world draws
    // nothing a stream orders (its plans share hours by expectation and are applied in a fixed
    // order), so runs household-resolved from the fixture's midnight are one run lived again,
    // figure for figure (homelab run 47410629990, and again on 2026-12-17). Keyed draws, a death's
    // among them, stay the world's, as the Detailed runs' do (PROJECT_PLAN §9, "Gate C's household
    // side lives three runs a fixture").
    if accelerated && household {
        // A resolution set after a midnight takes effect at the next one.
        let first = sim.now().minutes() + 1;
        if let Err(e) = long.live_to(&mut sim, first) {
            out.failures.push(format!("the clock stopped: {e}"));
            return out;
        }
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    let end = SimTime::from_date(RUN_YEAR + 1, 1, 1, 0, 0).map_or(0, |t| t.minutes());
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
                .map(|r| r.kg(f.area_ha()))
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

/// One aggregate of one fixture compared: its `detailed` runs' values with its `accelerated`
/// runs' (Gate B's Accelerated runs, or Gate C's household-resolved ones; none when calibrating).
fn compare(
    fixture: usize,
    agg: &Aggregate,
    detailed: &[f64],
    accelerated: Option<&[f64]>,
) -> Comparison {
    let detailed_runs = detailed.len();
    let detailed = spread(detailed);
    let scale = detailed.0.abs().max(1e-9);
    let calibrated = CALIBRATION_SIGMAS * detailed.1 * (2.0 / RUNS as f64).sqrt() / scale;
    let compared = accelerated.map(|xs| (spread(xs), xs.len()));
    let accelerated = compared.map(|(acc, _)| acc);
    let difference = accelerated.map(|acc| (acc.0 - detailed.0) / scale);
    // The difference graded by both modes' spreads and run counts, as the notables' gate grades
    // its own; a mode with fewer than two runs has no spread, so no grade.
    let graded = compared
        .filter(|&(_, n)| n >= 2 && detailed_runs >= 2)
        .map(|(acc, n)| {
            spreads::grade(
                (detailed, detailed_runs),
                (acc, n),
                scale,
                CALIBRATION_SIGMAS,
            )
        });
    Comparison {
        fixture,
        aggregate: agg.name,
        detailed,
        accelerated,
        difference,
        tolerance: agg.tolerance,
        calibrated,
        t: graded.and_then(|g| g.t),
        detectable: graded.map(|g| g.detectable),
        beyond_detectable: graded.map(|g| g.beyond),
        pass: difference.is_none_or(|d| d.abs() <= agg.tolerance),
    }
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
    // Gate C lives [`HOUSEHOLD_RUNS`] household runs a fixture, each with its own stream and its
    // first day Accelerated (see `run`), and their mean is compared as Gate B's is. It lived one
    // from 2026-12-05 to 2026-12-17, when its runs, household-resolved from the fixture's
    // midnight, were identical (plan §8 33, twelfth; homelab run 47410629990); one run decided a
    // per-head row by one infant's life (PROJECT_PLAN §9, "Gate C's household side lives three
    // runs a fixture"). Gate B's Accelerated runs differ by stream and keep all [`RUNS`].
    let compared_each = if options.household {
        HOUSEHOLD_RUNS.min(runs_each)
    } else {
        runs_each
    };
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
            let accelerated = (!options.calibrate).then(|| values(true));
            comparisons.push(compare(f, agg, &values(false), accelerated.as_deref()));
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
            "  {:<10} {:>18} {:>18} {:>10} {:>10} {:>10} {:>7} {:>9} {:>8}",
            "aggregate",
            "Detailed",
            compared,
            "difference",
            "tolerance",
            "calibrated",
            "t",
            "detects",
            "spreads"
        );
        for c in report.comparisons.iter().filter(|c| c.fixture == f) {
            let acc = c
                .accelerated
                .map_or("-".to_owned(), |(m, s)| format!("{m:.3} ± {s:.3}"));
            let diff = c
                .difference
                .map_or("-".to_owned(), |d| format!("{:+.1} %", 100.0 * d));
            let t = c.t.map_or("-".to_owned(), |t| format!("{t:+.2}"));
            let detects = c
                .detectable
                .map_or("-".to_owned(), |d| format!("{:.1}%", 100.0 * d));
            let spreads = match c.beyond_detectable {
                Some(true) => "beyond",
                Some(false) => "within",
                None => "-",
            };
            println!(
                "  {:<10} {:>18} {:>18} {:>10} {:>9.1}% {:>9.1}% {:>7} {:>9} {:>8}{}",
                c.aggregate,
                format!("{:.3} ± {:.3}", c.detailed.0, c.detailed.1),
                acc,
                diff,
                100.0 * c.tolerance,
                100.0 * c.calibrated,
                t,
                detects,
                spreads,
                if c.pass { "" } else { "  OUT OF TOLERANCE" }
            );
        }
    }
    println!();
    if let Some(words) = report.spreads_words() {
        println!("{words}");
    }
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

    /// Twenty runs alternating `a` and `b`.
    fn alternating(a: f64, b: f64) -> Vec<f64> {
        (0..RUNS).map(|i| if i % 2 == 0 { a } else { b }).collect()
    }

    /// §8 37, sixteenth, carried to Gates B and C: a difference is graded by both modes' spreads
    /// and run counts (|t| above three), beside its tolerance, which alone decides.
    #[test]
    fn a_difference_is_graded_by_what_both_modes_runs_detect_beside_its_tolerance() {
        let people = &AGGREGATES[0];
        let detailed = alternating(99.5, 100.5);
        // +2 % on a spread of about half a person: within the 3 % tolerance and beyond what twenty
        // runs a mode detect.
        let c = compare(0, people, &detailed, Some(&alternating(101.5, 102.5)));
        assert!(c.pass);
        assert_eq!(c.beyond_detectable, Some(true));
        assert!(c.t.expect("a t") > 3.0);
        // +0.1 % on the same spreads: within both.
        let c = compare(0, people, &detailed, Some(&alternating(99.6, 100.6)));
        assert!(c.pass);
        assert_eq!(c.beyond_detectable, Some(false));
        // Gate C's shape: twenty Detailed runs 100 ± 20 and three household runs 105 ± 10, +5 %:
        // out of the 3 % tolerance, inside what the runs detect.
        let wide = alternating(80.0, 120.0);
        let c = compare(0, people, &wide, Some(&[95.0, 105.0, 115.0]));
        assert!(!c.pass);
        assert_eq!(c.beyond_detectable, Some(false));
        // Calibrating grades nothing.
        let c = compare(0, people, &detailed, None);
        assert!(c.pass && c.difference.is_none());
        assert!(c.t.is_none() && c.detectable.is_none() && c.beyond_detectable.is_none());
        // A mode with one run has no spread: no grade rather than a guess, the tolerance as before.
        let c = compare(0, people, &detailed, Some(&[110.0]));
        assert!(!c.pass && c.difference.is_some());
        assert!(c.t.is_none() && c.detectable.is_none() && c.beyond_detectable.is_none());
        let c = compare(0, people, &[100.0], Some(&detailed));
        assert!(c.pass && c.beyond_detectable.is_none());
    }

    #[test]
    fn the_grade_reads_both_modes_spreads_and_counts_and_exactly_three_errors_is_within() {
        let people = &AGGREGATES[0];
        // Detailed 10 ± 2 over four runs, the compared mode 15 ± 4 over three: the standard error
        // is √(2²/4 + 4²/3), not either mode's alone, nor with the counts swapped.
        let detailed = [7.0, 11.0, 11.0, 11.0];
        let compared = [11.0, 15.0, 19.0];
        assert_eq!(spread(&detailed), (10.0, 2.0));
        assert_eq!(spread(&compared), (15.0, 4.0));
        let c = compare(0, people, &detailed, Some(&compared));
        let se = (4.0_f64 / 4.0 + 16.0 / 3.0).sqrt();
        assert!((c.t.expect("a t") - 5.0 / se).abs() < 1e-12);
        assert!((c.detectable.expect("detects") - 3.0 * se / 10.0).abs() < 1e-12);
        // t ≈ 1.99: within, though out of tolerance.
        assert_eq!(c.beyond_detectable, Some(false));
        assert!(!c.pass);
        // No Detailed spread: the compared mode's alone gives the error, over its own count.
        let c = compare(0, people, &[10.0; 4], Some(&compared));
        let se = (16.0_f64 / 3.0).sqrt();
        assert!((c.detectable.expect("detects") - 3.0 * se / 10.0).abs() < 1e-12);
        // Exactly three standard errors is not beyond: |t| must pass three. Detailed 10 ± 2 over
        // four runs (a standard error of 1), every compared run 13.
        let c = compare(0, people, &detailed, Some(&[13.0; 5]));
        assert_eq!(c.t, Some(3.0));
        assert_eq!(c.beyond_detectable, Some(false));
        let c = compare(0, people, &detailed, Some(&[13.5; 5]));
        assert_eq!(c.beyond_detectable, Some(true));
        // Neither mode varies: no t, and any difference is beyond.
        let c = compare(0, people, &[10.0; 4], Some(&[10.5; 4]));
        assert!(c.t.is_none() && c.detectable == Some(0.0));
        assert_eq!(c.beyond_detectable, Some(true));
    }

    #[test]
    fn gate_bs_report_tells_the_spreads_grade_beside_the_tolerances() {
        let wide = alternating(80.0, 120.0);
        let narrow = alternating(99.5, 100.5);
        let noisy = compare(1, &AGGREGATES[0], &wide, Some(&[95.0, 105.0, 115.0]));
        let beyond = compare(0, &AGGREGATES[5], &narrow, Some(&alternating(101.5, 102.5)));
        let quiet = compare(0, &AGGREGATES[3], &narrow, Some(&narrow));
        let lone = compare(1, &AGGREGATES[9], &narrow, Some(&[100.0]));
        let report = |comparisons: Vec<Comparison>, calibration: bool| Report {
            calibration,
            household: true,
            fixture_people: vec![45, 45],
            runs: Vec::new(),
            comparisons,
            seconds: 0.0,
        };
        assert_eq!(
            report(vec![quiet.clone()], false)
                .spreads_words()
                .as_deref(),
            Some(
                "By both runs' spreads, no difference is beyond what the runs detect. Read beside \
                 the tolerances, which alone decide."
            )
        );
        let r = report(
            vec![beyond.clone(), quiet.clone(), noisy.clone(), lone.clone()],
            false,
        );
        assert_eq!(
            r.spreads_words().expect("graded"),
            format!(
                "By both runs' spreads, 1 difference is beyond what the runs detect: fixture 1's \
                 food (+2.0 %, detects {:.1} %); out of tolerance but within what the runs detect: \
                 fixture 2's people (detects {:.1} %); not graded, a side having fewer than two \
                 runs: fixture 2's gini. Read beside the tolerances, which alone decide.",
                100.0 * beyond.detectable.expect("detects"),
                100.0 * noisy.detectable.expect("detects"),
            )
        );
        // The tolerances alone decide the gate: the noisy row fails it, the beyond row does not.
        assert!(!r.passed());
        assert!(report(vec![beyond, quiet], false).passed());
        // Calibrating: nothing to grade.
        assert_eq!(report(Vec::new(), true).spreads_words(), None);
    }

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
                start_id: String::new(),
                cultures: Vec::new(),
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
