//! Observe agent-selected replacement of an unfinished home after controlled post failure.
//! Usage: m3_rebuild_world <output-directory> [seed=3]. Damage is injected; designs are not.

use std::path::{Path, PathBuf};

use civ_agents::{build, condition, person::Flow};
use civ_core::PermanentId;
use civ_grammar::{GroupKind, Stage};
use civ_land::{Building, BuildingState};
use civ_sim::{NewWorld, Sim, frames, persist};
use commons_persist::{SaveDir, SaveKind};

type Error = Box<dyn std::error::Error>;

fn building(sim: &Sim, id: PermanentId) -> Result<&Building, Error> {
    sim.land()
        .buildings
        .iter()
        .find(|b| b.id == id)
        .ok_or("observed building disappeared".into())
}

fn capture(
    sim: &mut Sim,
    folder: &Path,
    label: &str,
    id: PermanentId,
) -> Result<commons_persist::Published, Error> {
    let b = building(sim, id)?.clone();
    let centre = build::centre_m(&b.spec);
    let dir = SaveDir::create(folder.join(label), civ_schema::SAVE_EXTENSION)?;
    let saved = persist::save(sim, &dir, SaveKind::Manual, label)?;
    std::fs::write(
        folder.join(format!("{label}.bin")),
        frames::buildings::buildings_response(sim),
    )?;
    std::fs::write(
        folder.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&serde_json::json!({
            "minute":sim.now().minutes(), "building":id.get(), "household":b.household.get(),
            "focus_x":centre.0, "focus_y":centre.1, "stage":b.stage,
            "state":format!("{:?}", b.state), "work_h":b.work_h,
            "people":sim.people().people.len(), "buildings":sim.land().buildings.len(),
            "damage":"controlled post failure", "designs":"agent-selected",
            "save":saved.path
        }))?,
    )?;
    println!(
        "M3_REBUILD_CAPTURE phase={label} building={id} save={}",
        saved.path.display()
    );
    Ok(saved)
}

fn main() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(
        args.next()
            .ok_or("usage: m3_rebuild_world <directory> [seed]")?,
    );
    let seed = args.next().map_or(Ok(3), |x| x.parse::<u64>())?;
    std::fs::create_dir_all(&folder)?;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content root")?;
    let content = civ_content::load(&root).registry.ok_or("content invalid")?;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Recovery from controlled frame collapse".into(),
            seed,
            preset_id: "core:worldgen/river_valley".into(),
            size_cells: 512,
            band_size: 32,
            neighbours: vec![],
            neighbours_known: false,
            regime_id: String::new(),
        },
        &content,
        [15; 16],
    )?;
    // Inspect daily at daylight; capture the real date and weather without replacing them.
    sim.advance_minutes((780 - sim.now().minute_of_day()).rem_euclid(1440))?;
    let mut target = None;
    for _ in 0..60 {
        sim.advance_minutes(1440)?;
        target = sim
            .land()
            .buildings
            .iter()
            .find(|b| {
                b.spec.program == "core:building/hut"
                    && matches!(b.stage(), Some(Stage::Walls | Stage::Roof))
                    && b.standing()
            })
            .cloned();
        if target.is_some() {
            break;
        }
    }
    let original = target.ok_or("no agent-built frame in 60 days; no design injected")?;
    capture(&mut sim, &folder, "before", original.id)?;
    let def = &content.catalog.buildings[content
        .catalog
        .building_index(&original.spec.program)
        .ok_or("building program")?];
    let b = sim
        .land_mut_for_tests()
        .buildings
        .iter_mut()
        .find(|b| b.id == original.id)
        .ok_or("original building")?;
    b.condition
        .iter_mut()
        .find(|c| GroupKind::of_group(c.group) == Some(GroupKind::Posts))
        .ok_or("installed posts")?
        .loss = 0.999;
    condition::wear_month(b, &def.upkeep, 10.0, 1.0);
    if b.state != BuildingState::Ruin {
        return Err("controlled failure did not collapse frame".into());
    }
    let abandoned = b.clone();
    let now = sim.now();
    let land = sim.land().clone();
    let rules = sim.rules().clone();
    sim.people_mut_for_tests().buildings_changed(
        now,
        &land,
        &rules.catalog,
        &rules.people,
        original.household,
    );
    let collapsed = capture(&mut sim, &folder, "collapsed", original.id)?;
    // Continue through the real snapshot reader, checking every authoritative section.
    sim = persist::load(&collapsed.path, &content)?;
    let dir = SaveDir::create(folder.join("roundtrip"), civ_schema::SAVE_EXTENSION)?;
    let again = persist::save(&mut sim, &dir, SaveKind::Manual, "roundtrip")?;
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
    if digests(&collapsed.chunks) != digests(&again.chunks)
        || building(&sim, original.id)? != &abandoned
    {
        return Err("collapsed snapshot roundtrip changed authoritative state".into());
    }
    let mut during = false;
    for days in 1..=240 {
        sim.advance_minutes(1440)?;
        if let Some(ruin) = sim.land().buildings.iter().find(|b| b.id == original.id)
            && (ruin.stage != abandoned.stage
                || ruin.work_h != abandoned.work_h
                || ruin.state != BuildingState::Ruin)
        {
            return Err("construction continued on the abandoned ruin".into());
        }
        let replacement = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.household == original.household && b.id != original.id && b.standing())
            .cloned();
        let Some(b) = replacement else {
            continue;
        };
        if !during && matches!(b.stage(), Some(Stage::Walls | Stage::Roof)) {
            capture(&mut sim, &folder, "during", b.id)?;
            during = true;
        }
        if !b.roofed() {
            continue;
        }
        let h = sim
            .people()
            .household(original.household)
            .ok_or("household")?;
        if !during
            || !h.sheltered
            || h.home != build::centre_m(&b.spec)
            || sim.land().buildings.iter().any(|b| b.id == original.id)
        {
            return Err("replacement did not clear the ruin and shelter its household".into());
        }
        let materials = content
            .catalog
            .goods
            .iter()
            .enumerate()
            .filter_map(|(i, good)| {
                let kg = h.flows.get(Flow::Built, i);
                (kg > 0.0).then_some(serde_json::json!({"good":good.id,"kg":kg}))
            })
            .collect::<Vec<_>>();
        if materials.is_empty() {
            return Err("replacement consumed no materials".into());
        }
        std::fs::write(
            folder.join("result.json"),
            serde_json::to_vec_pretty(&serde_json::json!({
                "seed":seed,"days_after_failure":days,"original":original.id.get(),
                "replacement":b.id.get(),"household":original.household.get(),
                "household_construction_materials_since_reload":materials,
                "snapshot_digests_exact":true,"ruin_removed":true,"sheltered":true,
                "damage":"controlled post failure","designs":"agent-selected"
            }))?,
        )?;
        capture(&mut sim, &folder, "after", b.id)?;
        println!(
            "M3_REBUILD_OK seed={seed} days={days} original={} replacement={} damage=controlled designs=agent_selected snapshot=exact materials=consumed",
            original.id, b.id
        );
        return Ok(());
    }
    Err("no roofed replacement within 240 days; no outcome forced".into())
}
