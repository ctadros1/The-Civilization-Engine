//! Export authoritative terrain from a snapshot without advancing or changing it.
use civ_sim::persist;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 && !(args.len() == 4 && args[3] == "--compare-generation") {
        return Err(
            "usage: terrain_inspect <snapshot> <output-folder> [--compare-generation]".into(),
        );
    }
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content root not found")?;
    let content = civ_content::load(&root).registry.ok_or("invalid content")?;
    let sim = persist::load(Path::new(&args[1]), &content)?;
    let map = sim.map();
    let folder = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&folder)?;
    let floats = |name: &str, values: &[f32]| -> std::io::Result<()> {
        let bytes: Vec<_> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(folder.join(name), bytes)
    };
    floats("bed.f32", &map.elevation)?;
    if args.len() == 4 {
        let preset = content
            .preset(&sim.meta().preset_id)
            .ok_or("missing preset")?;
        let mut request = civ_world::GenerateRequest {
            seed: sim.meta().seed,
            width_cells: map.width,
            height_cells: map.height,
            cell_size_m: f64::from(map.cell_size_m),
            params: preset.params.clone(),
        };
        for name in ["regenerated.f32", "without-floodplains.f32"] {
            let started = std::time::Instant::now();
            let generated = civ_world::generate(
                &request,
                &mut |_| {},
                &std::sync::atomic::AtomicBool::new(false),
            )?;
            floats(name, &generated.elevation)?;
            let difference = generated
                .elevation
                .iter()
                .zip(&map.elevation)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f32, f32::max);
            println!(
                "{name}: maximum difference from saved bed {difference} m; generation {:.3} s",
                started.elapsed().as_secs_f64()
            );
            request.params.floodplain_width_factor = 0.0;
        }
    }
    floats("drainage.f32", &map.drainage_area_m2)?;
    let changes: Vec<_> = (0..map.elevation.len())
        .map(|i| sim.land().ground.at(i))
        .collect();
    floats("earthwork.f32", &changes)?;
    std::fs::write(folder.join("water.u8"), &map.water)?;
    std::fs::write(folder.join("receivers.u8"), &map.receivers)?;
    let trails: Vec<_> = sim
        .land()
        .wear
        .trails()
        .iter()
        .map(|t| serde_json::json!({"points_m":t.points,"length_m":t.length_m()}))
        .collect();
    std::fs::write(
        folder.join("trails.json"),
        serde_json::to_vec_pretty(&trails)?,
    )?;
    let reaches: Vec<_> = map.reaches.iter().zip(&sim.land().floodplain.reaches).map(|(reach, hydro)| {
        let points: Vec<_> = reach.cells.iter().map(|&c| (
            ((c % map.width) as f32 + 0.5) * map.cell_size_m,
            ((c / map.width) as f32 + 0.5) * map.cell_size_m,
        )).collect();
        let sections: Vec<_> = civ_world::channels::sections(&points, reach.width_m).into_iter().map(|s| {
            serde_json::json!({"centre_m":s.centre_m,"half_span_m":s.half_span_m})
        }).collect();
        serde_json::json!({"id":reach.id,"width_m":reach.width_m,"discharge_m3s":reach.discharge_m3s,
            "mean_stage_m":hydro.stage(f64::from(reach.discharge_m3s)),"bankfull_stage_m":hydro.bankfull_stage_m,
            "sections":sections})
    }).collect();
    std::fs::write(
        folder.join("channels.json"),
        serde_json::to_vec_pretty(&reaches)?,
    )?;
    let settlements: Vec<_> = sim
        .land()
        .settlements
        .iter()
        .map(|s| serde_json::json!({"name": s.name, "hearth_m": s.hearth_m}))
        .collect();
    let metadata = serde_json::json!({
        "source": args[1], "width": map.width, "height": map.height,
        "seed": sim.meta().seed, "preset": sim.meta().preset_id,
        "saved_generator_version": sim.meta().generator_version,
        "current_generator_version": civ_world::GENERATOR_VERSION,
        "cell_size_m": map.cell_size_m, "sample_origin": "cell centres",
        "format": "row-major little-endian f32; water and receivers are u8",
        "earthwork_cells": changes.iter().filter(|&&v| v != 0.0).count(),
        "earthwork_max_abs_m": changes.iter().fold(0.0_f32, |a, b| a.max(b.abs())),
        "settlements": settlements,
    });
    std::fs::write(
        folder.join("metadata.json"),
        serde_json::to_vec_pretty(&metadata)?,
    )?;
    println!("{metadata}");
    Ok(())
}
