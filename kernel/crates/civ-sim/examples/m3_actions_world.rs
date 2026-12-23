//! Capture ordinary decisions for native work/rest presentation checks. No injected activities.
//! Usage: m3_actions_world <output-directory> [seed=3] [--crew | --mixed-homes | --farm-cycle].

use std::path::{Path, PathBuf};

use civ_schema::{flatbuffers::FlatBufferBuilder, wire};
use civ_sim::{NewWorld, Sim, frames, persist};
use commons_persist::{SaveDir, SaveKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(
        args.next()
            .ok_or("usage: m3_actions_world <directory> [seed]")?,
    );
    let seed = args.next().map_or(Ok(3), |x| x.parse::<u64>())?;
    let option = args.next();
    let crew = option.as_deref() == Some("--crew");
    let mixed = option.as_deref() == Some("--mixed-homes");
    std::fs::create_dir_all(&folder)?;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content root")?;
    let content = civ_content::load(&root).registry.ok_or("content invalid")?;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "People at work and rest".into(),
            seed,
            preset_id: "core:worldgen/river_valley".into(),
            size_cells: 512,
            band_size: if mixed { 125 } else { 32 },
            neighbours: vec![],
            neighbours_known: false,
            regime_id: String::new(),
        },
        &content,
        [16; 16],
    )?;
    if mixed {
        return mixed_homes(sim, &folder, &content);
    }
    use wire::{FarmOperation as Op, PersonAction as A};
    let farm = option.as_deref() == Some("--farm-cycle");
    let targets = if farm {
        [
            (A::Farming, "prepare", Some(Op::Prepare)),
            (A::Farming, "sow", Some(Op::Sow)),
            (A::Farming, "tend", Some(Op::Tend)),
            (A::Farming, "reap", Some(Op::Reap)),
            (A::Farming, "thresh", Some(Op::Thresh)),
        ]
    } else {
        [
            (A::Sleeping, "sleeping", None),
            (A::Walking, "walking", None),
            (A::Building, "building", None),
            (A::Farming, "farming", None),
            (A::Gathering, "gathering", None),
        ]
    };
    let mut captured = [false; 5];
    let interval = if crew || farm { 15 } else { 60 };
    let days = if farm {
        365
    } else if crew {
        90
    } else {
        30
    };
    for _ in 0..1440 * days / interval {
        sim.advance_minutes(interval)?;
        let mut fbb = FlatBufferBuilder::new();
        let people = frames::people::person_briefs(&mut fbb, &sim);
        let snapshot = wire::Snapshot::create(
            &mut fbb,
            &wire::SnapshotArgs {
                people: Some(people),
                ..Default::default()
            },
        );
        fbb.finish(snapshot, None);
        let frame = civ_schema::flatbuffers::root::<wire::Snapshot>(fbb.finished_data())?;
        if crew {
            // Observe a real overlap during the day. Do not move, retask or equip anyone.
            if !(8..17).contains(&(sim.now().minutes().rem_euclid(1440) / 60)) {
                continue;
            }
            let people = frame.people().ok_or("people")?;
            for site in &sim.land().buildings {
                if site.stage != civ_grammar::Stage::Walls.index() as u8 {
                    continue;
                }
                let centre = civ_agents::build::centre_m(&site.spec);
                let workers: Vec<_> = people
                    .iter()
                    .filter(|p| {
                        p.work_building() == site.id.get()
                            && p.pos().is_some_and(|pos| (pos.x(), pos.y()) == centre)
                    })
                    .map(|p| p.id())
                    .collect();
                if workers.len() < 2 {
                    continue;
                }
                let building = site.id.get();
                let dir = SaveDir::create(folder.join("crew"), civ_schema::SAVE_EXTENSION)?;
                let saved = persist::save(&mut sim, &dir, SaveKind::Manual, "crew")?;
                let receipt = serde_json::json!({
                    "seed":seed, "minute":sim.now().minutes(), "building":building,
                    "workers":workers, "focus_x":centre.0, "focus_y":centre.1,
                    "source":"ordinary agent decisions", "save":saved.path
                });
                std::fs::write(
                    folder.join("crew.json"),
                    serde_json::to_vec_pretty(&receipt)?,
                )?;
                println!("M3_CREW_OK {receipt}");
                return Ok(());
            }
            continue;
        }
        for (i, (action, label, operation)) in targets.iter().enumerate() {
            if captured[i] {
                continue;
            }
            let Some(person) = frame.people().and_then(|people| {
                people.iter().find(|p| {
                    p.action() == *action
                        && p.age_years() >= 16.
                        && operation
                            .is_none_or(|op| p.farm_operation() == op && p.work_field() != 0)
                })
            }) else {
                continue;
            };
            let pos = person.pos().ok_or("person position")?;
            let dir = SaveDir::create(folder.join(label), civ_schema::SAVE_EXTENSION)?;
            let saved = persist::save(&mut sim, &dir, SaveKind::Manual, label)?;
            std::fs::write(
                folder.join(format!("{label}.json")),
                serde_json::to_vec_pretty(&serde_json::json!({
                    "seed":seed,"minute":sim.now().minutes(),"person":person.id(),
                    "action":label,"focus_x":pos.x(),"focus_y":pos.y(),"save":saved.path,
                    "work_field":person.work_field(),"operation":person.farm_operation().variant_name(),
                    "source":"ordinary agent decisions"
                }))?,
            )?;
            println!(
                "M3_ACTION_CAPTURE action={label} person={} minute={} save={}",
                person.id(),
                sim.now().minutes(),
                saved.path.display()
            );
            captured[i] = true;
        }
        if captured.iter().all(|x| *x) {
            println!("M3_ACTIONS_OK seed={seed}");
            return Ok(());
        }
    }
    if crew {
        return Err("no shared daytime wall work observed".into());
    }
    Err(format!("not all physical actions observed: {captured:?}").into())
}

/// Stress the observer with storage pressure and a mix of construction knowledge.
/// Only the initial stock and knowledge are supplied. All choices and work are live.
fn mixed_homes(
    mut sim: Sim,
    folder: &Path,
    content: &civ_content::ContentRegistry,
) -> Result<(), Box<dyn std::error::Error>> {
    let grain = content
        .catalog
        .good_index("core:good/grain")
        .ok_or("grain")?;
    let now = sim.now();
    let mut adults = Vec::new();
    for (_, h) in sim.people().households.iter() {
        if let Some(person) = h
            .members
            .iter()
            .filter_map(|id| sim.people().person(*id))
            .filter(|p| p.age_years(now) >= 18.0)
            .min_by_key(|p| p.id)
        {
            adults.push((h.id, person.id));
        }
    }
    adults.sort_unstable();
    let mut initial = std::collections::BTreeSet::new();
    for &(household, adult) in adults.iter().step_by(2) {
        sim.introduce_technique(adult, "core:technique/jointed_frame", false)?;
        initial.insert(household);
    }
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if initial.contains(&h.id) {
            h.stores[grain] += 7_000.0;
        }
    }
    println!(
        "M3_HOMES_SETUP seed={} taught={} extra_grain_kg_each=7000",
        sim.meta().seed,
        initial.len()
    );
    sim.advance_minutes((720 - sim.now().minute_of_day()).rem_euclid(1440))?;
    for (days, label) in [
        (15, "day15"),
        (45, "day60"),
        (60, "day120"),
        (120, "day240"),
    ] {
        sim.advance_minutes(1440 * days)?;
        let mut sites = Vec::new();
        let mut rectangular = 0;
        let mut roofed = 0;
        for b in &sim.land().buildings {
            let centre = civ_agents::build::centre_m(&b.spec);
            let rect = matches!(b.spec.footprint, civ_grammar::Footprint::Rect { .. });
            rectangular += usize::from(rect);
            roofed += usize::from(rect && b.roofed());
            sites.push(serde_json::json!({
                "building":b.id.get(), "household":b.household.get(),
                "program":b.spec.program, "rect":rect, "roofed":b.roofed(),
                "stage":b.stage, "focus_x":centre.0, "focus_y":centre.1,
                "standing":b.standing(), "finished":b.finished(), "storeys":b.spec.storeys,
                "introduced":initial.contains(&b.household),
            }));
        }
        let dir = SaveDir::create(folder.join(label), civ_schema::SAVE_EXTENSION)?;
        let save = persist::save(&mut sim, &dir, SaveKind::Manual, label)?;
        sim = persist::load(&save.path, content)?;
        let again = persist::save(&mut sim, &dir, SaveKind::Manual, "roundtrip")?;
        let signature =
            |c: &commons_persist::ChunkInfo| (c.tag, c.index, c.version, c.raw_len, c.raw_digest);
        if !save
            .chunks
            .iter()
            .map(signature)
            .eq(again.chunks.iter().map(signature))
        {
            return Err("mixed homes save changed on reload".into());
        }
        let receipt = serde_json::json!({
            "seed":sim.meta().seed,"minute":sim.now().minutes(),"people":sim.people().living(),
            "setup":"jointed framing and 7000 kg extra grain in alternating households with adults",
            "introduced":initial.len(),"sites":sites,"rect":rectangular,"roofed_rect":roofed,"save":save.path
        });
        std::fs::write(
            folder.join(format!("{label}.json")),
            serde_json::to_vec_pretty(&receipt)?,
        )?;
        println!(
            "M3_HOMES_OK {label} people={} buildings={} rectangular={rectangular} sheltered_rect={roofed} snapshot=exact",
            sim.people().living(),
            sites.len()
        );
    }
    Ok(())
}
