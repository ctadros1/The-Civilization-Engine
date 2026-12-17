//! A world where walkers waited at gates, for the observer's end-to-end tests of the Traffic lens
//! and of waits told as incidents (M8b slice CN). A village of 30 passes a 2.5 m gate in a
//! fraction of a second and never waits a quarter of an hour, so a natural run has no wait worth
//! telling. Here, as in `tests/bottlenecks.rs`, a band lives inside a whole palisade put round its
//! hearth for three days, then two days with the gates made slow (a walker every five minutes
//! each way), so that some wait a quarter of an hour or more; then the gates' own pace is put back
//! and the world is saved. Test scaffolding: the observer never edits the world.
//!
//! ```sh
//! cargo run --release -p civ-sim --example wait_world -- <saves folder>
//! ```

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_land::enclosures::{Enclosure, ring};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

const DAY: i64 = 24 * 60;

fn main() -> ExitCode {
    let Some(saves) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: wait_world <saves folder>");
        return ExitCode::FAILURE;
    };
    match make(&saves) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("wait_world: {e}");
            ExitCode::FAILURE
        }
    }
}

/// A whole palisade 80 m round the first settlement's hearth with the content's gates, put in
/// the world and laid on the walking grid (as `tests/bottlenecks.rs` puts it).
fn enclose(sim: &mut Sim) -> Result<(), String> {
    let s = sim.land().settlements.first().ok_or("nobody settled")?;
    let (settlement, hearth) = (s.id, s.hearth_m);
    let ep = sim.rules().people.enclosures.clone();
    let sectors = ring(
        hearth,
        80.0,
        ep.sector_m as f32,
        ep.gates as usize,
        0.0,
        ep.palisade_h_per_m as f32,
        sim.map().cell_size_m,
        sim.map().width,
        sim.map().height,
    );
    let id = sim.allocate_id_for_tests();
    let mut e = Enclosure {
        id,
        owner: settlement,
        law: settlement,
        settlement,
        centre: hearth,
        radius_m: 80.0,
        sectors,
        work_h: 0.0,
        shares: Vec::new(),
        crew: (0, 0),
        begun: sim.now(),
        finished: Some(sim.now().day_index()),
        upkeep_h: 0.0,
    };
    e.work_h = e.labour_h();
    let land = sim.land_mut_for_tests();
    land.enclosures.list = vec![e];
    land.enclosures.changed();
    sim.lay_decks_for_tests();
    Ok(())
}

fn make(saves: &Path) -> Result<String, String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load: run `civ-host content validate`")?;
    // The bottlenecks scene's world and identity, which lives the same life every run.
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Gate Valley".to_owned(),
            seed: 1,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .map_err(|e| e.to_string())?;
    enclose(&mut sim)?;
    sim.advance_minutes(3 * DAY).map_err(|e| e.to_string())?;
    sim.people_mut_for_tests().traffic.test_headway_s = Some(300.0);
    for _ in 0..(2 * 24) {
        sim.advance_minutes(60).map_err(|e| e.to_string())?;
    }
    sim.people_mut_for_tests().traffic.test_headway_s = None;
    let long = sim.people().traffic.long_waits.len();
    if long == 0 {
        return Err("nobody waited a quarter of an hour".to_owned());
    }
    let dir = SaveDir::create(
        saves.join(persist::world_dir_name(sim.meta())),
        civ_schema::SAVE_EXTENSION,
    )
    .map_err(|e| e.to_string())?;
    let saved = persist::save(&mut sim, &dir, SaveKind::Manual, "Waits at the gates")
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "saved {} with {long} wait(s) of a quarter of an hour or more",
        saved.path.display()
    ))
}
