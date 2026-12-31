//! What the posts of a saved world's buildings can bear, building by building: its storeys, bays,
//! lofts and height to the eaves, its posts' girth, age, quality and loss, and their margin in
//! still weather and under a storm of 600 Pa (one month in fourteen brings as much). Given saves of
//! one world from the oldest on, it then says of each building that gave way what its design was,
//! as the newest save before it was cleared has it, and how many died in such falls. It reads the
//! saves and changes nothing.
//!
//! ```sh
//! cargo run --profile simcheck -p civ-sim --example posts_stand -- SAVE...
//! ```

use std::path::Path;
use std::process::ExitCode;

use civ_core::time::MINUTES_PER_YEAR;
use civ_grammar::{GroupKind, frame_params as fp};
use civ_sim::persist;

/// The storm the margins are read under, pascals on a roof's plan.
const STORM_PA: f64 = 600.0;

fn main() -> ExitCode {
    match read() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("posts_stand: {e}");
            ExitCode::FAILURE
        }
    }
}

fn read() -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    println!(
        "save\tyear\tprogram\tlived\tstoreys\tbays\tlofts\teave\tpost\tbuilt\tquality\tloss\tcalm\tstorm"
    );
    // Every building seen, by where it stands, and the chronicle of the last save.
    let mut seen: std::collections::BTreeMap<(i32, i32), String> =
        std::collections::BTreeMap::new();
    let mut told: Vec<(i32, (i32, i32), String)> = Vec::new();
    let (mut dead, mut under) = (0, 0);
    for save in std::env::args().skip(1) {
        let mut sim =
            persist::load(Path::new(&save), &content).map_err(|e| format!("{save}: {e}"))?;
        let year = sim.now().minutes() / MINUTES_PER_YEAR;
        for b in &sim.land().buildings {
            let (frame, p) = (
                matches!(b.spec.footprint, civ_grammar::Footprint::Rect { .. }),
                &b.spec.params,
            );
            let sizes = if frame {
                format!(
                    "{} storeys, {} bays, eave {}, posts {}",
                    b.spec.storeys,
                    p[fp::BAYS],
                    p[fp::EAVE_CM],
                    p[fp::POST_CM]
                )
            } else {
                "round".to_owned()
            };
            seen.insert(
                b.spec.footprint.centre(),
                format!("{}: {sizes}", b.spec.program),
            );
        }
        told = sim
            .people()
            .chronicle
            .iter()
            .filter(|e| e.kind == civ_agents::ChronicleKind::BuildingFailed && !e.people.is_empty())
            .filter_map(|e| {
                let (x, y) = e.place?;
                let cm = |m: f32| (f64::from(m) * 100.0).round() as i32;
                Some((e.at.date().year as i32, (cm(x), cm(y)), e.name.clone()))
            })
            .collect();
        let deaths = |of: Option<&str>| {
            let of_kind =
                |e: &&civ_agents::ChronicleEvent| e.kind == civ_agents::ChronicleKind::Died;
            let died = sim.people().chronicle.iter().filter(of_kind);
            died.filter(|e| of.is_none_or(|key| e.name == key)).count()
        };
        (dead, under) = (
            deaths(None),
            deaths(Some(civ_agents::Cause::Collapse.key())),
        );
        let mut owners: Vec<_> = sim.land().buildings.iter().map(|b| b.household).collect();
        owners.sort_unstable();
        owners.dedup();
        for household in owners {
            let lived = sim
                .people()
                .households
                .iter()
                .any(|(_, h)| h.id == household && !h.members.is_empty());
            let (calm, storm) = sim.with_ctx_for_tests(|pop, ctx| {
                (
                    pop.margins_for_tests(ctx, household, 0.0),
                    pop.margins_for_tests(ctx, household, STORM_PA),
                )
            });
            // The weakest post group of each building.
            let mut weakest: std::collections::BTreeMap<usize, (u32, f64, f64)> =
                std::collections::BTreeMap::new();
            for (&(i, group, calm), &(_, _, storm)) in calm.iter().zip(&storm) {
                if GroupKind::of_group(group) != Some(GroupKind::Posts) {
                    continue;
                }
                let w = weakest.entry(i).or_insert((group, calm, storm));
                if storm < w.2 {
                    *w = (group, calm, storm);
                }
            }
            for (i, (group, calm, storm)) in weakest {
                let b = &sim.land().buildings[i];
                let Some(c) = b.condition.iter().find(|c| c.group == group) else {
                    continue;
                };
                let frame = matches!(b.spec.footprint, civ_grammar::Footprint::Rect { .. });
                let p = |i: usize| if frame { b.spec.params[i] } else { 0 };
                println!(
                    "{save}\t{year}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{calm:.2}\t{storm:.2}",
                    b.spec.program,
                    u8::from(lived),
                    b.spec.storeys,
                    p(fp::BAYS),
                    p(fp::LOFT_BAYS).count_ones(),
                    p(fp::EAVE_CM),
                    p(fp::POST_CM),
                    c.installed.minutes() / MINUTES_PER_YEAR,
                    c.quality,
                    c.loss,
                );
            }
        }
    }
    for (year, (x, y), name) in told {
        // The chronicle keeps metres as they round, so a centimetre or two apart is the same place.
        let was = seen
            .iter()
            .find(|((a, b), _)| (a - x).abs() <= 2 && (b - y).abs() <= 2)
            .map_or("cleared before any save", |(_, s)| s);
        println!("fell\t{year}\t{name}\t{was}");
    }
    println!("died\t{dead}\twhen a building gave way\t{under}");
    Ok(())
}
