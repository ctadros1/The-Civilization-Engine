//! Renderer diagnostic of the existing building vocabulary, not an emergent settlement demo.
//! Writes a loadable world and exact kernel responses for sound, failed and repaired parts.

use civ_agents::build::{self, Shape};
use civ_grammar::{Footprint, GroupKind, frame_params as fp};
use civ_land::{BuildingState, GroupState};
use civ_sim::{NewWorld, Sim, frames, persist};
use commons_persist::{SaveDir, SaveKind};
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: m3_visual_fixture <folder>")?;
    std::fs::create_dir_all(&folder)?;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content root")?;
    let content = civ_content::load(&root).registry.ok_or("content invalid")?;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "M3 renderer diagnostic (placed designs)".into(),
            seed: 12,
            preset_id: "core:worldgen/river_valley".into(),
            size_cells: 512,
            band_size: 32,
            neighbours: vec![],
            neighbours_known: false,
            regime_id: String::new(),
        },
        &content,
        [13; 16],
    )?;
    let (household, home) = sim
        .people()
        .households
        .iter()
        .next()
        .map(|(_, h)| (h.id, h.home))
        .ok_or("household")?;
    let mut designs = Vec::new();
    let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for (i, (name, bays, storeys, stage)) in [
        ("longhouse", 3, 2, 5),
        ("granary", 2, 1, 5),
        ("workshop", 3, 1, 5),
        ("longhouse", 2, 1, 2),
        ("longhouse", 3, 1, 3),
        ("hut", 0, 1, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let program = format!("core:building/{name}");
        let def = &content.catalog.buildings
            [content.catalog.building_index(&program).ok_or("program")?];
        let shape = if bays == 0 {
            Shape::Round { radius: 310 }
        } else {
            Shape::Bays {
                bays,
                storeys,
                lofts: 0,
            }
        };
        let site = (
            home.0 + (i % 3) as f32 * 22.0,
            home.1 + (i / 3) as f32 * 22.0,
        );
        let mut spec =
            build::design_shape(def, &content.catalog.goods, shape, site, None).ok_or("design")?;
        if name == "longhouse" && stage == 5 {
            spec.params[fp::OPENINGS] = 200;
            spec.params[fp::OPENINGS + 1] = 100;
        }
        let plot = build::plot_rect(&spec, def);
        bounds[0] = bounds[0].min(plot.x);
        bounds[1] = bounds[1].min(plot.y);
        bounds[2] = bounds[2].max(plot.x + plot.w);
        bounds[3] = bounds[3].max(plot.y + plot.h);
        designs.push((spec, stage));
    }
    // A generated household may settle at the map edge. Keep the entire diagnostic
    // array (including roof overhangs) inside the map without changing its designs.
    let map = sim.map();
    let width_cm = (map.width as f64 * f64::from(map.cell_size_m) * 100.0) as i32;
    let height_cm = (map.height as f64 * f64::from(map.cell_size_m) * 100.0) as i32;
    if bounds[2] - bounds[0] > width_cm || bounds[3] - bounds[1] > height_cm {
        return Err("diagnostic building array does not fit the map".into());
    }
    let dx = 0.clamp(-bounds[0], width_cm - bounds[2]);
    let dy = 0.clamp(-bounds[1], height_cm - bounds[3]);
    for (mut spec, stage) in designs {
        match &mut spec.footprint {
            Footprint::Round { x, y, .. } | Footprint::Rect { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
        }
        sim.place_building_for_tests(household, spec, stage)
            .ok_or("placement")?;
    }
    let directory = SaveDir::create(
        folder.join("worlds").join(sim.meta().world_id_hex()),
        civ_schema::SAVE_EXTENSION,
    )?;
    let save = persist::save(&mut sim, &directory, SaveKind::Manual, "M3 diagnostic")?;
    // Rebuild derived caches as a real client does before comparing presentations.
    let sim = persist::load(&save.path, &content)?;
    let sound = frames::buildings::buildings_response(&sim);
    std::fs::write(folder.join("sound.bin"), &sound)?;
    let mut damaged = sim;
    let original = damaged.land().buildings.clone();
    for b in &mut damaged.land_mut_for_tests().buildings {
        if b.finished() {
            b.state = BuildingState::Damaged;
            for c in &mut b.condition {
                if GroupKind::of_group(c.group) == Some(GroupKind::Covering) {
                    c.state = GroupState::Failed;
                    c.loss = 1.0;
                } else {
                    c.loss = 0.5;
                }
            }
        }
    }
    std::fs::write(
        folder.join("damaged.bin"),
        frames::buildings::buildings_response(&damaged),
    )?;
    damaged.land_mut_for_tests().buildings = original;
    let repaired = frames::buildings::buildings_response(&damaged);
    if sound != repaired {
        return Err("repair did not restore presentation".into());
    }
    std::fs::write(folder.join("repaired.bin"), repaired)?;
    write_raised_ground(&mut damaged, &folder)?;
    std::fs::write(
        folder.join("focus.txt"),
        format!(
            "{} {}",
            home.0 + 22.0 + dx as f32 / 100.0,
            home.1 + 11.0 + dy as f32 / 100.0
        ),
    )?;
    println!(
        "M3_VISUAL_FIXTURE_OK buildings=6 save={} shift_cm={dx},{dy} condition_restore=exact; placed designs, not agent adoption",
        save.path.display()
    );
    Ok(())
}

/// A local test fill under the one finished round roof. The saved world still has the original ground.
fn write_raised_ground(sim: &mut Sim, folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let centre = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.finished() && matches!(b.spec.footprint, Footprint::Round { .. }))
        .ok_or("no round roof for ground test")?
        .spec
        .footprint
        .centre();
    let map = sim.map();
    let (width, height, cell) = (map.width, map.height, f64::from(map.cell_size_m));
    let x0 = (f64::from(centre.0) / 100.0 / cell - 0.5).floor() as i32;
    let y0 = (f64::from(centre.1) / 100.0 / cell - 0.5).floor() as i32;
    for y in y0.max(0)..=(y0 + 1).min(height as i32 - 1) {
        for x in x0.max(0)..=(x0 + 1).min(width as i32 - 1) {
            let at = ((f64::from(x) + 0.5) * cell, (f64::from(y) + 0.5) * cell);
            sim.land_mut_for_tests().ground.add(at, 0.4 * cell * cell);
        }
    }
    let query = frames::RasterQuery {
        layer: civ_schema::wire::RasterLayer::Elevation,
        level: 0,
        x0: 0,
        y0: 0,
        width,
        height,
    };
    let raster = frames::raster_response(
        sim.map(),
        &sim.land().ground,
        sim.stats(),
        &sim.land().flood_depths,
        &query,
    )?;
    std::fs::write(folder.join("raised-ground.bin"), raster)?;
    Ok(())
}
