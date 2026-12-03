//! A diagnostic probe (scratch branch, never merged): does a settlement sow more as its
//! carryover falls? Loads each save given (`civ_sim::persist::load`, as the observer does) and
//! prints, per settlement, its people and households, its fields by stage with their hectares,
//! the area-weighted ground, and the food in its households' stores; then, from the last save's
//! chronicle, the harvests declared in, by year and settlement. Nothing is lived: it reads.
//!
//! ```sh
//! cargo run --release -p civ-sim --example sowing_probe -- <save> [<save> ...]
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_agents::ChronicleKind;
use civ_agents::params::GoodUse;
use civ_agents::population::stores_now;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_land::fields::FieldStage;
use civ_sim::{SPEED_MAX, Sim, persist};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--live") {
        let (Some(save), Some(years)) = (
            args.iter()
                .find(|a| !a.starts_with("--") && a.parse::<u32>().is_err()),
            args.get(i + 1).and_then(|y| y.parse::<u32>().ok()),
        ) else {
            eprintln!("usage: sowing_probe --live <years> <save>");
            return ExitCode::FAILURE;
        };
        return match live(Path::new(save), years) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("sowing_probe: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let saves: Vec<PathBuf> = args.iter().map(PathBuf::from).collect();
    if saves.is_empty() {
        eprintln!("usage: sowing_probe <save> [<save> ...] | --live <years> <save>");
        return ExitCode::FAILURE;
    }
    match run(&saves) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sowing_probe: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(saves: &[PathBuf]) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let mut last = None;
    for save in saves {
        let sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
        println!("== {} ({})", sim.date(), save.display());
        for s in &sim.land().settlements {
            let (people, households) = residents(&sim, s.id);
            if people == 0 {
                continue;
            }
            let mut ha: BTreeMap<&str, (u32, f64)> = BTreeMap::new();
            let (mut ground, mut area, mut broken) = (0.0, 0.0, 0.0);
            for f in &sim.land().fields {
                if sim
                    .people()
                    .household(f.household)
                    .and_then(|h| h.settlement)
                    != Some(s.id)
                {
                    continue;
                }
                let stage = match f.stage {
                    FieldStage::Fallow => "fallow",
                    FieldStage::Prepared => "prepared",
                    FieldStage::Sown => "sown",
                    FieldStage::Reaped => "reaped",
                };
                let e = ha.entry(stage).or_default();
                e.0 += 1;
                e.1 += f.area_ha();
                ground += f64::from(f.ground) * f.area_ha();
                area += f.area_ha();
                if f.broken {
                    broken += f.area_ha();
                }
            }
            let stages: Vec<String> = ha
                .iter()
                .map(|(k, (n, h))| format!("{k} {n} ({h:.1} ha)"))
                .collect();
            println!(
                "  {:<12} {people:>4} people in {households:>3} hh | fields {:.1} ha ({:.1} broken, \
                 {:.2} ha a head), ground {:.2} | {} | food {:.0} kg",
                s.name,
                area,
                broken,
                area / people as f64,
                if area > 0.0 { ground / area } else { 0.0 },
                stages.join(", "),
                food_kg(&sim, s.id),
            );
        }
        for f in &sim.land().fields {
            if f.stage != FieldStage::Reaped {
                continue;
            }
            let h = sim.people().household(f.household);
            println!(
                "    reaped field {:?}: {:.2} ha, since {}, sheaves {:.4} kg at the field + {:.4} \
                 at home, household {:?} ({} members, settlement {:?}), left_by {:?}, lease {}",
                f.id,
                f.area_ha(),
                f.stage_since.date(),
                f.sheaves_kg,
                f.home_kg,
                f.household,
                h.map_or(0, |h| h.members.len()),
                h.and_then(|h| h.settlement),
                f.left_by,
                f.lease.is_some(),
            );
            if let Some(h) = h {
                for m in &h.members {
                    if let Some(p) = sim.people().person(*m) {
                        println!("      member {:?} aged {:.1}", m, p.age_years(sim.now()));
                    }
                }
            }
        }
        last = Some(sim);
    }
    let Some(sim) = last else {
        return Ok(());
    };
    println!("== harvests declared in, by year (the last save's chronicle)");
    let names: BTreeMap<PermanentId, String> = sim
        .land()
        .settlements
        .iter()
        .map(|s| (s.id, s.name.clone()))
        .collect();
    let mut by: BTreeMap<i64, BTreeMap<String, f64>> = BTreeMap::new();
    for e in &sim.people().chronicle {
        if e.kind == ChronicleKind::HarvestIn
            && let Some(s) = e.settlement
        {
            let name = names.get(&s).cloned().unwrap_or_else(|| e.name.clone());
            *by.entry(i64::from(e.at.date().year))
                .or_default()
                .entry(name)
                .or_default() += e.number;
        }
    }
    for (y, m) in by {
        let parts: Vec<String> = m.iter().map(|(n, kg)| format!("{n} {kg:.0} kg")).collect();
        println!("  year {y}: {}", parts.join(", "));
    }
    Ok(())
}

fn residents(sim: &Sim, s: PermanentId) -> (usize, usize) {
    sim.people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty() && h.settlement == Some(s))
        .fold((0, 0), |(p, n), (_, h)| (p + h.members.len(), n + 1))
}

fn food_kg(sim: &Sim, s: PermanentId) -> f64 {
    let goods = &sim.rules().catalog.goods;
    let params = &sim.rules().people;
    let now = sim.now();
    let mut kg = 0.0;
    for (_, h) in sim.people().households.iter() {
        if h.members.is_empty() || h.settlement != Some(s) {
            continue;
        }
        for (g, amount) in stores_now(h, now, params, goods).into_iter().enumerate() {
            if goods.get(g).is_some_and(|d| d.purpose == GoodUse::Food) && amount > 0.0 {
                kg += amount;
            }
        }
    }
    kg
}

/// Lives the save `years` years a day at a time, counting per settlement and calendar year the
/// hectares whose sowing finished and the prepared hectares that lapsed unsown, and printing
/// at each calendar year's turn its people, food, fields and those counts.
fn live(save: &Path, years: u32) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let mut sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    let end = sim.now().minutes() + i64::from(years) * 365 * MINUTES_PER_DAY;
    let mut stage: BTreeMap<PermanentId, (FieldStage, i64)> = BTreeMap::new();
    // (sown ha, lapsed prepared ha, seasons' sowings) by settlement name, this calendar year.
    let mut year_counts: BTreeMap<String, (f64, f64, u32)> = BTreeMap::new();
    let mut year = sim.date().year;
    let names = |sim: &Sim| -> BTreeMap<PermanentId, String> {
        sim.land()
            .settlements
            .iter()
            .map(|s| (s.id, s.name.clone()))
            .collect()
    };
    for f in &sim.land().fields {
        stage.insert(f.id, (f.stage, f.sown_day));
    }
    println!(
        "{} lived from {} for {years} year(s)",
        save.display(),
        sim.date()
    );
    while sim.now().minutes() < end {
        sim.advance_minutes(MINUTES_PER_DAY)
            .map_err(|e| e.to_string())?;
        let by_name = names(&sim);
        for f in &sim.land().fields {
            let before = stage.insert(f.id, (f.stage, f.sown_day));
            let Some(home) = sim
                .people()
                .household(f.household)
                .and_then(|h| h.settlement)
            else {
                continue;
            };
            let name = by_name.get(&home).cloned().unwrap_or_default();
            let e = year_counts.entry(name).or_default();
            match (before, f.stage) {
                (Some((FieldStage::Prepared, _)), FieldStage::Sown) => {
                    e.0 += f.area_ha();
                    e.2 += 1;
                }
                (Some((FieldStage::Prepared, _)), FieldStage::Fallow) => e.1 += f.area_ha(),
                _ => {}
            }
        }
        if sim.date().year != year {
            println!("== calendar year {year}");
            for s in &sim.land().settlements {
                let (people, households) = residents(&sim, s.id);
                let area: f64 = sim
                    .land()
                    .fields
                    .iter()
                    .filter(|f| {
                        sim.people()
                            .household(f.household)
                            .and_then(|h| h.settlement)
                            == Some(s.id)
                    })
                    .map(|f| f.area_ha())
                    .sum();
                let (sown, lapsed, n) = year_counts.get(&s.name).copied().unwrap_or_default();
                if people == 0 && sown == 0.0 {
                    continue;
                }
                println!(
                    "  {:<12} {people:>4} people in {households:>3} hh | sown {sown:.1} ha in {n} \
                     sowings ({:.2} ha a head), prepared and lapsed unsown {lapsed:.1} ha | fields \
                     {area:.1} ha | food {:.0} kg",
                    s.name,
                    sown / (people.max(1) as f64),
                    food_kg(&sim, s.id),
                );
            }
            year_counts.clear();
            year = sim.date().year;
        }
    }
    Ok(())
}
