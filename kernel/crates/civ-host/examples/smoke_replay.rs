//! Recreate a smoke world's recorded identity and retain yearly snapshots for diagnosis.
//! Usage: smoke_replay <preset> <seed> <32-hex-identity> <years> <output-folder>.
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 6 || args[3].len() != 32 || !args[3].is_ascii() {
        return Err(
            "usage: smoke_replay <preset> <seed> <32-hex-identity> <years> <output-folder>".into(),
        );
    }
    let seed: u64 = args[2].parse()?;
    let years: u32 = args[4].parse()?;
    let mut identity = [0; 16];
    for (i, byte) in identity.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&args[3][2 * i..2 * i + 2], 16)?;
    }
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content root")?;
    let content = civ_content::load(&root).registry.ok_or("content")?;
    let regimes = &content.catalog.regimes;
    let regime = regimes
        .get((seed.max(1) - 1) as usize % regimes.len().max(1))
        .map_or_else(String::new, |r| r.id.clone());
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: format!("Smoke {seed}"),
            seed,
            preset_id: args[1].clone(),
            size_cells: 1024,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            regime_id: regime,
        },
        &content,
        identity,
    )?;
    let saves = SaveDir::create(Path::new(&args[5]), civ_schema::SAVE_EXTENSION)?;
    persist::save(&mut sim, &saves, SaveKind::Manual, "replay start")?;
    let founded = sim.now().minutes();
    sim.advance_minutes(civ_host::smoke::DAYS * MINUTES_PER_DAY)?;
    let mut run = civ_host::smoke::LongRun::begin(&sim);
    for year in 1..=years {
        run.live_to(&mut sim, founded + i64::from(year) * MINUTES_PER_YEAR)?;
        let failures = run.year_end(&sim, year);
        println!(
            "YEAR {year} people={} trails={} failures={failures:?}",
            sim.people().living(),
            sim.land().wear.trails().len()
        );
        for polity in &sim.people().polities {
            for law in &polity.laws {
                let (present, support, oppose) = law.counts();
                if present > law.eligible {
                    println!(
                        "OVERFULL law={} decided={:?} kind={:?} eligible={} present={present} support={support} oppose={oppose} outcome={:?}",
                        law.id, law.decided, law.kind, law.eligible, law.outcome
                    );
                    for version in &polity.versions {
                        println!("VERSION {version:?}");
                    }
                    for election in &polity.elections {
                        println!(
                            "ELECTION {} called={} ended={:?} seats={} winners={:?}",
                            election.id,
                            election.called,
                            election.ended,
                            election.seats.n,
                            election.winners
                        );
                    }
                }
            }
        }
        if year == 1 {
            for settlement in &sim.land().settlements {
                let p = settlement.hearth_m;
                let mut trails: Vec<_> = sim
                    .land()
                    .wear
                    .trails()
                    .iter()
                    .map(|t| {
                        let near = t
                            .points
                            .windows(2)
                            .map(|w| {
                                let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                                let u = (((p.0 - w[0].0) * dx + (p.1 - w[0].1) * dy)
                                    / (dx * dx + dy * dy).max(0.0001))
                                .clamp(0.0, 1.0);
                                (p.0 - w[0].0 - u * dx).hypot(p.1 - w[0].1 - u * dy)
                            })
                            .fold(f32::INFINITY, f32::min);
                        (near, t.length_m(), t.points.len())
                    })
                    .collect();
                trails.sort_by(|a, b| a.0.total_cmp(&b.0));
                println!(
                    "TRAILS {} hearth={p:?} nearest={:?}",
                    settlement.name,
                    &trails[..trails.len().min(20)]
                );
            }
        }
        let saved = persist::save(
            &mut sim,
            &saves,
            SaveKind::Manual,
            &format!("replay year {year}"),
        )?;
        println!("SAVE {}", saved.path.display());
    }
    Ok(())
}
