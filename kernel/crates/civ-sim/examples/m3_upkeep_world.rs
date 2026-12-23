//! Observe naturally built, weathered and mended thatch without injecting designs or damage.
//! Usage: m3_upkeep_world <output-directory> [seed=2] [days=1825].

use std::path::{Path, PathBuf};
use std::time::Instant;

use civ_agents::{build, condition, person::Flow};
use civ_core::PermanentId;
use civ_grammar::GroupKind;
use civ_land::Building;
use civ_sim::{NewWorld, Sim, frames, persist};
use commons_persist::{SaveDir, SaveKind};

type Error = Box<dyn std::error::Error>;

fn capture(sim: &mut Sim, folder: &Path, label: &str) -> Result<(), Error> {
    let dir = SaveDir::create(folder.join(label), civ_schema::SAVE_EXTENSION)?;
    let saved = persist::save(sim, &dir, SaveKind::Manual, label)?;
    std::fs::write(
        folder.join(format!("{label}.bin")),
        frames::buildings::buildings_response(sim),
    )?;
    if folder.join("target.txt").exists() {
        let id = std::fs::read_to_string(folder.join("target.txt"))?
            .trim()
            .parse::<u64>()?;
        let b = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.id.get() == id)
            .ok_or("capture target")?;
        let repair = if let Some(r) = b.repair {
            let def = &sim.rules().catalog.buildings[sim
                .rules()
                .catalog
                .building_index(&b.spec.program)
                .ok_or("program")?];
            let e = civ_grammar::expand(&b.spec, &def.rules)?;
            let needs =
                condition::mend_needs(&e, r.group, f64::from(r.share)).ok_or("repair needs")?;
            Some(
                serde_json::json!({"group":r.group,"share":r.share,"work_h":r.work_h,
                "needed_h":needs.labour_h,"progress":f64::from(r.work_h)/needs.labour_h}),
            )
        } else {
            None
        };
        std::fs::write(
            folder.join(format!("{label}.json")),
            serde_json::to_vec_pretty(&serde_json::json!({
                "minute":sim.now().minutes(),"building":id,"repair":repair,
                "people":sim.people().people.len(),"buildings":sim.land().buildings.len()
            }))?,
        )?;
    }
    println!(
        "M3_UPKEEP_CAPTURE phase={label} save={}",
        saved.path.display()
    );
    Ok(())
}

fn building(sim: &Sim, id: PermanentId) -> Result<&Building, Error> {
    sim.land()
        .buildings
        .iter()
        .find(|b| b.id == id)
        .ok_or("observed building disappeared".into())
}

fn main() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(
        args.next()
            .ok_or("usage: m3_upkeep_world <directory> [seed] [days]")?,
    );
    let seed = args.next().map_or(Ok(2), |x| x.parse::<u64>())?;
    let days = args.next().map_or(Ok(1825), |x| x.parse::<u32>())?;
    std::fs::create_dir_all(&folder)?;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content root")?;
    let content = civ_content::load(&root).registry.ok_or("content invalid")?;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Naturally maintained homes".into(),
            seed,
            preset_id: "core:worldgen/river_valley".into(),
            size_cells: 512,
            band_size: 32,
            neighbours: vec![],
            neighbours_known: false,
            regime_id: String::new(),
        },
        &content,
        [14; 16],
    )?;
    let start = sim.now();
    let elapsed = Instant::now();
    let mut target: Option<(Building, u32, f64)> = None;
    let mut during = false;
    let mut used_before_reload = 0.0;
    let mut required_thatch = 0.0;
    let thatch = content
        .catalog
        .good_index("core:good/thatch")
        .ok_or("thatch")?;
    for hour in 1..=u64::from(days) * 24 {
        sim.advance_minutes(60)?;
        if sim.people().people.is_empty() {
            let mut causes = std::collections::BTreeMap::new();
            for record in sim.people().records.values() {
                if let Some((_, cause)) = record.died {
                    *causes.entry(cause.key()).or_insert(0u32) += 1;
                }
            }
            let departed = sim
                .people()
                .records
                .values()
                .filter(|r| r.left.is_some())
                .count();
            capture(&mut sim, &folder, "empty")?;
            return Err(format!("no residents after {} days, deaths={causes:?}, departed={departed}; no maintenance outcome forced", hour/24).into());
        }
        if hour % (30 * 24) == 0 {
            println!(
                "M3_UPKEEP_LIVED day={} people={} buildings={} seconds={:.1}",
                hour / 24,
                sim.people().people.len(),
                sim.land().buildings.len(),
                elapsed.elapsed().as_secs_f64()
            );
        }
        if target.is_none() {
            let found = sim.land().buildings.iter().find_map(|b| {
                if !b.finished() || !b.standing() || b.repair.is_some() {
                    return None;
                }
                let def =
                    &content.catalog.buildings[content.catalog.building_index(&b.spec.program)?];
                if !def.materials.contains(&thatch) {
                    return None;
                }
                let repair = condition::repair_of(b, &def.upkeep)?;
                if GroupKind::of_group(repair.group) != Some(GroupKind::Covering)
                    || repair.share <= 0.05
                {
                    return None;
                }
                let used = sim
                    .people()
                    .household(b.household)?
                    .flows
                    .get(Flow::Built, thatch);
                Some((b.clone(), repair.group, used))
            });
            if let Some((b, group, used)) = found {
                let centre = build::centre_m(&b.spec);
                std::fs::write(
                    folder.join("focus.txt"),
                    format!("{} {}", centre.0, centre.1),
                )?;
                std::fs::write(folder.join("target.txt"), b.id.to_string())?;
                println!(
                    "M3_UPKEEP_TARGET building={} group={group} day={} loss={:.6}",
                    b.id,
                    (sim.now().minutes() - start.minutes()) / 1440,
                    b.group(group).ok_or("group")?.loss
                );
                capture(&mut sim, &folder, "before")?;
                target = Some((b, group, used));
            }
        }
        let Some((original, group, used_before)) = &target else {
            continue;
        };
        let b = building(&sim, original.id)?;
        if b.spec != original.spec {
            return Err("maintenance changed the saved design".into());
        }
        let c = b.group(*group).ok_or("observed component disappeared")?;
        if c.repaired > original.group(*group).ok_or("original group")?.repaired {
            if !during {
                return Err("repair completed between samples; no in-progress evidence".into());
            }
            let used = sim
                .people()
                .household(b.household)
                .ok_or("household")?
                .flows
                .get(Flow::Built, thatch)
                + used_before_reload
                - used_before;
            if c.loss >= original.group(*group).ok_or("original group")?.loss
                || used <= 0.0
                || used + 1.0 < required_thatch
            {
                return Err("repair did not reduce wear and consume thatch".into());
            }
            println!(
                "M3_UPKEEP_DONE building={} group={group} day={} loss={:.6} household_thatch_built_kg={used:.3} repair_thatch_needed_kg={required_thatch:.3}",
                b.id,
                (sim.now().minutes() - start.minutes()) / 1440,
                c.loss
            );
            capture(&mut sim, &folder, "after")?;
            println!(
                "M3_UPKEEP_OK seed={seed} seconds={:.1} designs=agent_built damage=natural materials=consumed",
                elapsed.elapsed().as_secs_f64()
            );
            return Ok(());
        }
        if !during && let Some(r) = b.repair.filter(|r| r.group == *group) {
            let def = &content.catalog.buildings[content
                .catalog
                .building_index(&b.spec.program)
                .ok_or("program")?];
            let e = civ_grammar::expand(&b.spec, &def.rules)?;
            let needs =
                condition::mend_needs(&e, r.group, f64::from(r.share)).ok_or("repair needs")?;
            let fraction = f64::from(r.work_h) / needs.labour_h;
            if (0.25..1.0).contains(&fraction) {
                required_thatch = def
                    .materials
                    .iter()
                    .zip(&needs.materials_kg)
                    .filter(|(g, _)| **g == thatch)
                    .map(|(_, kg)| kg)
                    .sum();
                println!(
                    "M3_UPKEEP_WORK building={} group={group} work_h={:.3} needed_h={:.3} progress={fraction:.6}",
                    b.id, r.work_h, needs.labour_h
                );
                capture(&mut sim, &folder, "during")?;
                // Continue the actual run from its snapshot, not a parallel reconstructed world.
                let dir = SaveDir::create(folder.join("during"), civ_schema::SAVE_EXTENSION)?;
                let saved = persist::save(&mut sim, &dir, SaveKind::Manual, "roundtrip")?;
                // Flow counters are diagnostics and intentionally start anew on loading.
                used_before_reload += sim
                    .people()
                    .household(original.household)
                    .ok_or("household")?
                    .flows
                    .get(Flow::Built, thatch);
                sim = persist::load(&saved.path, &content)?;
                let again = persist::save(&mut sim, &dir, SaveKind::Manual, "roundtrip again")?;
                let digests = |chunks: &[commons_persist::ChunkInfo]| {
                    chunks
                        .iter()
                        .map(|c| {
                            (
                                c.tag.to_string(),
                                c.index,
                                c.version,
                                c.raw_len,
                                c.raw_digest,
                            )
                        })
                        .collect::<Vec<_>>()
                };
                if digests(&saved.chunks) != digests(&again.chunks) {
                    return Err("in-progress repair save digests changed".into());
                }
                println!("M3_UPKEEP_SAVE_LOAD exact_chunks={}", saved.chunks.len());
                during = true;
            }
        }
    }
    Err(format!("no complete observed roof-maintenance cycle within {days} days (seed {seed}); no state was forced").into())
}
