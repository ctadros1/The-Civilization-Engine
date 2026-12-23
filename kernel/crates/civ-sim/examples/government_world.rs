//! A decided common-store proposal for the observer's government-panel test.
//! As in tests/polity.rs, a fixed-identity village lives 95 days, then loses its
//! food reserves. A low deliberation temperature makes the proposal reproducible;
//! the kernel still chooses its sponsor, gathers, votes and records the outcome.
//! This is test scaffolding, not a natural-world demo or a production preset.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_agents::params::GoodUse;
use civ_agents::polity::PolicyKind;
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

fn main() -> ExitCode {
    let Some(saves) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: government_world <saves folder>");
        return ExitCode::FAILURE;
    };
    match make(&saves) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("government_world: {error}");
            ExitCode::FAILURE
        }
    }
}

fn make(saves: &Path) -> Result<String, String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let mut content = civ_content::load(&root)
        .registry
        .ok_or("core content does not load")?;
    content.people.params.polity.temperature = 0.05;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Gathering Valley".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .map_err(|e| e.to_string())?;
    const DAY: i64 = 24 * 60;
    sim.advance_minutes(95 * DAY).map_err(|e| e.to_string())?;
    let goods = sim.rules().catalog.goods.clone();
    for (_, household) in sim.people_mut_for_tests().households.iter_mut() {
        for (kg, good) in household.stores.iter_mut().zip(&goods) {
            if good.purpose == GoodUse::Food {
                *kg = 0.0;
            }
        }
    }
    let ready = |sim: &Sim| {
        sim.people().polities.first().is_some_and(|polity| {
            polity.laws.iter().any(|law| {
                law.kind == PolicyKind::CommonStore
                    && law.outcome.is_some()
                    && !law.stances.is_empty()
            })
        })
    };
    for _ in 0..30 {
        sim.advance_minutes(DAY).map_err(|e| e.to_string())?;
        if ready(&sim) {
            break;
        }
    }
    if !ready(&sim) {
        return Err("no decided common-store proposal with recorded stances in 30 days".to_owned());
    }
    let directory = SaveDir::create(
        saves.join(persist::world_dir_name(sim.meta())),
        civ_schema::SAVE_EXTENSION,
    )
    .map_err(|e| e.to_string())?;
    let saved = persist::save(
        &mut sim,
        &directory,
        SaveKind::Manual,
        "A gathering decided",
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("saved {} with a decided law", saved.path.display()))
}
