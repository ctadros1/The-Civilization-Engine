//! Gate C's food row, taken apart (ADR-0032 §5; PROJECT_PLAN §9, "The household day's field block
//! goes on to the next field"): a Gate C fixture's compared year lived Detailed and
//! household-resolved, and the food held at its end told by what made it: the stores at the start
//! and the end, by good and by holder; every food flow of the year in kilocalories (got, made,
//! used, eaten, spoiled, sown, given, lost); what was eaten a person-day against what the
//! people's energy says they burned; how often they went to bed short; and who died, and of what.
//! Nothing here changes what anyone does; it reads each midnight and prints.
//!
//! ```sh
//! cargo run --release -p civ-host --example gatec_food -- [fixture 1|2] [save dir] [runs]
//! ```
//!
//! `runs` is a comma-separated list of `detailed:STREAM` and `household:STREAM` (default
//! `detailed:1,detailed:2,household:101`), lived two at a time. The fixture is made as
//! `consistency` makes it and kept in the save folder (`fixture-N/kept.tcesave`), so that a second
//! probe starts from the same save.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_agents::params::GoodUse;
use civ_agents::person::{Flow, Flows};
use civ_content::ContentRegistry;
use civ_core::SimTime;
use civ_core::time::MINUTES_PER_DAY;
use civ_host::consistency::{FIXTURES, RUN_YEAR, SIZE};
use civ_schema::SAVE_EXTENSION;
use civ_sim::{Approximations, NewWorld, SPEED_1X, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let fixture: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "gatec-fixtures".to_owned()));
    let runs = args
        .next()
        .unwrap_or_else(|| "detailed:1,detailed:2,household:101".to_owned());
    match probe(fixture.clamp(1, FIXTURES.len()) - 1, &dir, &runs) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gatec_food: {e}");
            ExitCode::FAILURE
        }
    }
}

fn probe(index: usize, dir: &Path, runs: &str) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let save = fixture_save(&content, dir, index)?;
    let specs: Vec<(bool, u64)> = runs
        .split(',')
        .filter_map(|r| {
            let (side, stream) = r.split_once(':')?;
            Some((side == "household", stream.parse().ok()?))
        })
        .collect();
    let mut years: Vec<(bool, u64, Year)> = Vec::new();
    for pair in specs.chunks(2) {
        let lived: Vec<Result<(bool, u64, Year), String>> = std::thread::scope(|s| {
            let handles: Vec<_> = pair
                .iter()
                .map(|&(household, stream)| {
                    let (content, save) = (&content, &save);
                    s.spawn(move || {
                        live(content, save, stream, household).map(|y| (household, stream, y))
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| {
                    h.join()
                        .unwrap_or_else(|_| Err("a run panicked".to_owned()))
                })
                .collect()
        });
        for y in lived {
            years.push(y?);
        }
    }
    for (household, stream, y) in &years {
        y.print(&format!("{} {stream}", side(*household)));
    }
    for household in [false, true] {
        let of: Vec<&Year> = years
            .iter()
            .filter(|y| y.0 == household)
            .map(|y| &y.2)
            .collect();
        if !of.is_empty() {
            mean_of(&of).print(&format!("{} mean of {}", side(household), of.len()));
        }
    }
    Ok(())
}

fn side(household: bool) -> &'static str {
    if household { "household" } else { "detailed" }
}

/// The fixture's save, made as `consistency::fixture` makes it, or kept from an earlier probe.
fn fixture_save(content: &ContentRegistry, dir: &Path, index: usize) -> Result<PathBuf, String> {
    let sub = dir.join(format!("fixture-{}", index + 1));
    let kept = sub.join(format!("kept.{SAVE_EXTENSION}"));
    if kept.exists() {
        return Ok(kept);
    }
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
    let start = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0)
        .ok_or("no first of January")?
        .minutes();
    sim.advance_minutes(start - sim.now().minutes())
        .map_err(|e| e.to_string())?;
    let saves = SaveDir::create(&sub, SAVE_EXTENSION).map_err(|e| e.to_string())?;
    let saved =
        persist::save(&mut sim, &saves, SaveKind::Manual, "gate b").map_err(|e| e.to_string())?;
    std::fs::copy(&saved.path, &kept).map_err(|e| e.to_string())?;
    Ok(kept)
}

/// One run's year of food.
#[derive(Clone, Debug, Default)]
struct Year {
    /// Living at the start and the end.
    living: (f64, f64),
    /// Daily need a person, kcal (the row's denominator).
    need: f64,
    /// Food held, kcal: at the start and the end, by households and by all holders.
    held_hh: (f64, f64),
    held_all: (f64, f64),
    /// Food held at the end by good, kcal.
    end_by_good: BTreeMap<String, f64>,
    /// Each flow of food over the year, kcal (out of the store positive for flows that leave).
    flows: BTreeMap<String, f64>,
    /// Eaten, by good, kcal.
    eaten_by_good: BTreeMap<String, f64>,
    /// Spoiled, by good, kcal.
    spoiled_by_good: BTreeMap<String, f64>,
    /// Person-days lived (the living counted at each midnight).
    person_days: f64,
    /// The people's energy, kcal, summed: at the start and the end.
    energy: (f64, f64),
    /// Person-midnights below no surplus, and below a day's need short.
    short: (f64, f64),
    /// Mean energy at the midnights, kcal a person.
    energy_mean: f64,
    /// Food held at each month's first midnight, in days of the people's need.
    monthly_days: Vec<f64>,
    /// Deaths in the year: (age, cause); births.
    deaths: Vec<(f64, String)>,
    births: f64,
    /// Deaths, as a mean over runs.
    deaths_mean: f64,
    /// Energy burned by what was being done (`GATEC_SAMPLE`): hours and kcal, summed.
    /// Hours, kcal burned, and kcal at a level of 1 (the basal rate).
    burn: BTreeMap<String, (f64, f64, f64)>,
    /// Time use over the year, hours a person-day, by behaviour and walking.
    time: BTreeMap<String, f64>,
}

impl Year {
    fn days(&self, kcal: f64) -> f64 {
        kcal / (self.living.1.max(1.0) * self.need)
    }

    fn print(&self, label: &str) {
        println!("== {label}");
        println!(
            "  living {:.2} -> {:.2}; births {:.2}; deaths {:.2} {:?}",
            self.living.0,
            self.living.1,
            self.births,
            self.deaths_mean.max(self.deaths.len() as f64),
            self.deaths
        );
        println!(
            "  food held (kcal, days of need at the end): households {:.0} -> {:.0} ({:.1} d); \
             all {:.0} -> {:.0} ({:.1} d)",
            self.held_hh.0,
            self.held_hh.1,
            self.days(self.held_hh.1),
            self.held_all.0,
            self.held_all.1,
            self.days(self.held_all.1)
        );
        let at_end: Vec<String> = self
            .end_by_good
            .iter()
            .filter(|(_, k)| k.abs() > 1.0)
            .map(|(g, k)| format!("{g} {:.1} d", self.days(*k)))
            .collect();
        println!("  held at the end by good: {}", at_end.join(", "));
        let flows: Vec<String> = self
            .flows
            .iter()
            .filter(|(_, k)| k.abs() > 1.0)
            .map(|(f, k)| format!("{f} {:.0} ({:.1} d)", k, self.days(*k)))
            .collect();
        println!(
            "  flows (kcal, days of need at the end): {}",
            flows.join(", ")
        );
        let eaten: Vec<String> = self
            .eaten_by_good
            .iter()
            .filter(|(_, k)| k.abs() > 1.0)
            .map(|(g, k)| format!("{g} {:.0}", k / self.person_days.max(1.0)))
            .collect();
        println!("  eaten a person-day by good (kcal): {}", eaten.join(", "));
        let spoiled: Vec<String> = self
            .spoiled_by_good
            .iter()
            .filter(|(_, k)| k.abs() > 1.0)
            .map(|(g, k)| format!("{g} {:.1} d", self.days(*k)))
            .collect();
        println!(
            "  spoiled by good (days of need at the end): {}",
            spoiled.join(", ")
        );
        let eaten_all = self.flows.get("Eaten").copied().unwrap_or(0.0);
        let burned = eaten_all - (self.energy.1 - self.energy.0);
        println!(
            "  person-days {:.0}; eaten {:.0} kcal a person-day; burned (eaten less the energy \
             change) {:.0}; energy summed {:.0} -> {:.0}; mean at midnight {:.0}; \
             person-midnights in deficit {:.0}, short a day's need {:.0}",
            self.person_days,
            eaten_all / self.person_days.max(1.0),
            burned / self.person_days.max(1.0),
            self.energy.0,
            self.energy.1,
            self.energy_mean,
            self.short.0,
            self.short.1
        );
        let pd = self.person_days.max(1.0);
        let burn: Vec<String> = self
            .burn
            .iter()
            .map(|(k, (h, kcal, base))| {
                format!(
                    "{k} {:.2} h {:.0} kcal (level {:.2})",
                    h / pd,
                    kcal / pd,
                    kcal / base.max(1e-9)
                )
            })
            .collect();
        let time: Vec<String> = self
            .time
            .iter()
            .filter(|(_, h)| **h > 0.005)
            .map(|(k, h)| format!("{k} {h:.2}"))
            .collect();
        println!("  time use, hours a person-day: {}", time.join(", "));
        if !burn.is_empty() {
            println!(
                "  burned a person-day by what was done: {}",
                burn.join("; ")
            );
        }
        let months: Vec<String> = self
            .monthly_days
            .iter()
            .map(|d| format!("{d:.1}"))
            .collect();
        println!(
            "  food held a month's first midnight (days): {}",
            months.join(" ")
        );
    }
}

fn mean_of(years: &[&Year]) -> Year {
    let n = years.len() as f64;
    let pair = |f: &dyn Fn(&Year) -> (f64, f64)| {
        let s = years.iter().fold((0.0, 0.0), |a, y| {
            let v = f(y);
            (a.0 + v.0, a.1 + v.1)
        });
        (s.0 / n, s.1 / n)
    };
    let one = |f: &dyn Fn(&Year) -> f64| years.iter().map(|y| f(y)).sum::<f64>() / n;
    let map = |f: &dyn Fn(&Year) -> &BTreeMap<String, f64>| {
        let mut out: BTreeMap<String, f64> = BTreeMap::new();
        for y in years {
            for (k, v) in f(y) {
                *out.entry(k.clone()).or_default() += v / n;
            }
        }
        out
    };
    let months = years
        .iter()
        .map(|y| y.monthly_days.len())
        .min()
        .unwrap_or(0);
    Year {
        living: pair(&|y| y.living),
        need: years.first().map_or(0.0, |y| y.need),
        held_hh: pair(&|y| y.held_hh),
        held_all: pair(&|y| y.held_all),
        end_by_good: map(&|y| &y.end_by_good),
        flows: map(&|y| &y.flows),
        eaten_by_good: map(&|y| &y.eaten_by_good),
        spoiled_by_good: map(&|y| &y.spoiled_by_good),
        person_days: one(&|y| y.person_days),
        energy: pair(&|y| y.energy),
        short: pair(&|y| y.short),
        energy_mean: one(&|y| y.energy_mean),
        monthly_days: (0..months).map(|i| one(&|y| y.monthly_days[i])).collect(),
        deaths: Vec::new(),
        births: one(&|y| y.births),
        deaths_mean: one(&|y| y.deaths.len() as f64),
        time: map(&|y| &y.time),
        burn: {
            let mut out: BTreeMap<String, (f64, f64, f64)> = BTreeMap::new();
            for y in years {
                for (k, v) in &y.burn {
                    let e = out.entry(k.clone()).or_default();
                    e.0 += v.0 / n;
                    e.1 += v.1 / n;
                    e.2 += v.2 / n;
                }
            }
            out
        },
    }
}

/// Food held, kcal: by households, and by every holder.
fn food_held(sim: &Sim) -> (f64, f64, BTreeMap<String, f64>) {
    let goods = &sim.rules().catalog.goods;
    let people = sim.people();
    let food = |v: &[f64], by: &mut Option<&mut BTreeMap<String, f64>>| -> f64 {
        v.iter()
            .zip(goods)
            .filter(|(_, g)| g.purpose == GoodUse::Food)
            .map(|(kg, g)| {
                let k = kg.max(0.0) * g.kcal_per_kg;
                if let Some(b) = by.as_mut() {
                    *b.entry(g.name.clone()).or_default() += k;
                }
                k
            })
            .sum()
    };
    let hh: f64 = people
        .households
        .iter()
        .map(|(_, h)| food(&h.stores, &mut None))
        .sum();
    let mut by = BTreeMap::new();
    let all = food(&people.goods_held(), &mut Some(&mut by));
    (hh, all, by)
}

fn energy(sim: &Sim) -> (f64, f64, f64, f64) {
    let need = sim.rules().people.household.daily_kcal_per_person;
    let (mut sum, mut n, mut deficit, mut short) = (0.0, 0.0, 0.0, 0.0);
    for (_, p) in sim.people().people.iter() {
        let e = f64::from(p.energy_kcal);
        sum += e;
        n += 1.0;
        if e < 0.0 {
            deficit += 1.0;
        }
        if e < -need {
            short += 1.0;
        }
    }
    (sum, n, deficit, short)
}

fn live(
    content: &ContentRegistry,
    save: &Path,
    stream: u64,
    household: bool,
) -> Result<Year, String> {
    let mut sim = persist::load(save, content).map_err(|e| e.to_string())?;
    sim.redraw_tiebreak_for_tests(stream);
    if household {
        // As Gate C lives it: the first day Accelerated, household-resolved from the next midnight.
        sim.set_approximations(Approximations {
            leisure_blocks: true,
            household_view: true,
            views_by_party: true,
        });
        sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
        sim.advance_minutes(1).map_err(|e| e.to_string())?;
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    } else {
        sim.set_approximations(Approximations::NONE);
        sim.set_speed(SPEED_1X).map_err(|e| e.to_string())?;
    }
    let goods = sim.rules().catalog.goods.clone();
    let start_t = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0).map_or(0, |t| t.minutes());
    let end = SimTime::from_date(RUN_YEAR + 1, 1, 1, 0, 0).map_or(0, |t| t.minutes());
    let flows0: Flows = sim.people().flows();
    let (hh0, all0, _) = food_held(&sim);
    let (e0, n0, _, _) = energy(&sim);
    let ids0: BTreeSet<u64> = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p.id.get())
        .collect();
    let mut y = Year {
        need: sim.rules().people.household.daily_kcal_per_person,
        ..Year::default()
    };
    let (mut e_sum, mut e_n) = (0.0, 0.0);
    let sample = std::env::var_os("GATEC_SAMPLE").is_some();
    let params = sim.rules().people.clone();
    let behavior_of = |def: u16| {
        sim.rules()
            .catalog
            .activities
            .get(usize::from(def))
            .map_or("none".to_owned(), |a| format!("{:?}", a.behavior))
    };
    let names: Vec<String> = (0..sim.rules().catalog.activities.len())
        .map(|i| behavior_of(i as u16))
        .collect();
    while sim.now().minutes() < end {
        let step = if sample && !household {
            10
        } else {
            (end - sim.now().minutes()).min(MINUTES_PER_DAY - sim.now().minute_of_day())
        };
        // Detailed: each living person's burn over the ten minutes, by what they are doing.
        if step == 10 {
            for (_, p) in sim.people().people.iter() {
                let what = if p.asleep {
                    "asleep".to_owned()
                } else if p.trip.is_some() {
                    "walking".to_owned()
                } else {
                    names
                        .get(usize::from(p.act.def))
                        .cloned()
                        .unwrap_or_else(|| "none".to_owned())
                };
                let base = civ_agents::population::bmr(p, sim.now(), &params) / 1440.0 * 10.0;
                let e = y.burn.entry(what).or_default();
                e.0 += 10.0 / 60.0;
                e.1 += f64::from(p.burn_kcal_min) * 10.0;
                e.2 += base;
            }
        }
        sim.advance_minutes(step).map_err(|e| e.to_string())?;
        if sim.now().minute_of_day() != 0 {
            continue;
        }
        // Household-resolved: the night to sunrise at the sleep rate, the rest of the day at the
        // rate the day's blocks set (read at the midnight that lived it).
        if sample && household {
            let rules = sim.rules().clone();
            let sun = civ_agents::needs::daylight(
                rules.people.latitude_deg,
                civ_land::day_of_year(sim.now().day_index()),
            );
            let rise = sun.0.clamp(0, MINUTES_PER_DAY) as f64;
            let sleep_par = rules
                .catalog
                .activities
                .iter()
                .find(|a| a.behavior == civ_agents::Behavior::Sleep)
                .map_or(1.0, |a| a.par);
            let par_of = |def: u16| {
                rules
                    .catalog
                    .activities
                    .get(usize::from(def))
                    .map_or(1.0, |a| a.par)
            };
            let now = sim.now();
            for (_, p) in sim.people().people.iter() {
                let base = civ_agents::population::bmr(p, now, &params) / 1440.0;
                let e = y
                    .burn
                    .entry("~actual: night to sunrise".to_owned())
                    .or_default();
                e.0 += rise / 60.0;
                e.1 += base * sleep_par * rise;
                e.2 += base * rise;
                let e = y
                    .burn
                    .entry("~actual: day from sunrise".to_owned())
                    .or_default();
                e.0 += (1440.0 - rise) / 60.0;
                e.1 += f64::from(p.burn_kcal_min) * (1440.0 - rise);
                e.2 += base * (1440.0 - rise);
                // The blocks the observer is shown, each priced at its activity's level.
                for m in (0..MINUTES_PER_DAY).step_by(10) {
                    let Some(b) = sim.people().day_block(p.id, now.plus_minutes(m)) else {
                        continue;
                    };
                    let (what, par) = if b.asleep {
                        ("asleep".to_owned(), sleep_par)
                    } else {
                        (
                            names
                                .get(usize::from(b.def))
                                .cloned()
                                .unwrap_or_else(|| "none".to_owned()),
                            par_of(b.def),
                        )
                    };
                    let e = y.burn.entry(format!("block {what}")).or_default();
                    e.0 += 10.0 / 60.0;
                    e.1 += base * 10.0 * par;
                    e.2 += base * 10.0;
                }
            }
        }
        let (e, n, deficit, short) = energy(&sim);
        y.person_days += n;
        e_sum += e;
        e_n += n;
        y.short.0 += deficit;
        y.short.1 += short;
        if sim.now().date().day == 1 {
            let (_, all, _) = food_held(&sim);
            let living = sim.people().living().max(1) as f64;
            y.monthly_days.push(all / (living * y.need));
        }
    }
    let flows1 = sim.people().flows();
    let (hh1, all1, by) = food_held(&sim);
    let (e1, n1, _, _) = energy(&sim);
    y.living = (n0, n1);
    y.held_hh = (hh0, hh1);
    y.held_all = (all0, all1);
    y.end_by_good = by;
    y.energy = (e0, e1);
    y.energy_mean = e_sum / e_n.max(1.0);
    for f in Flow::ALL {
        let mut k = 0.0;
        for (g, def) in goods.iter().enumerate() {
            if def.purpose != GoodUse::Food {
                continue;
            }
            let d = (flows1.get(f, g) - flows0.get(f, g)) * def.kcal_per_kg;
            k += d;
            if f == Flow::Eaten && d.abs() > 0.0 {
                *y.eaten_by_good.entry(def.name.clone()).or_default() += d;
            }
            if f == Flow::Spoiled && d.abs() > 0.0 {
                *y.spoiled_by_good.entry(def.name.clone()).or_default() += d;
            }
        }
        y.flows.insert(format!("{f:?}"), k);
    }
    let people = sim.people();
    let t = &people.time_use;
    let total: f64 = t.work.iter().sum::<f64>() + t.walking + t.waiting;
    for (b, m) in civ_agents::Behavior::ALL.iter().zip(t.work.iter()) {
        y.time.insert(format!("{b:?}"), 24.0 * m / total.max(1.0));
    }
    y.time
        .insert("~walking".to_owned(), 24.0 * t.walking / total.max(1.0));
    y.time
        .insert("~waiting".to_owned(), 24.0 * t.waiting / total.max(1.0));
    for (id, r) in &people.records {
        if let Some((at, cause)) = r.died
            && at.minutes() >= start_t
        {
            let age = (at.minutes() - r.born.minutes()) as f64 / (365.0 * MINUTES_PER_DAY as f64);
            y.deaths.push((age, format!("{cause:?} {}", id.get())));
        }
    }
    y.births = people
        .people
        .iter()
        .filter(|(_, p)| !ids0.contains(&p.id.get()) && p.born.minutes() >= start_t)
        .count() as f64;
    Ok(y)
}
