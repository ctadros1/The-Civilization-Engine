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
use civ_land::fields::FieldStage;
use civ_sim::{Sim, persist};

fn main() -> ExitCode {
    let saves: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if saves.is_empty() {
        eprintln!("usage: sowing_probe <save> [<save> ...]");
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
                if sim.people().household(f.household).and_then(|h| h.settlement) != Some(s.id) {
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
