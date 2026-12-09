//! A diagnostic (scratch branch, never merged; plan §8 36, first): does a saved world go on as the
//! world it was saved from? Makes the M10 demo's world small (its founding, its observer's
//! teaching, and, unless `plain`, its resolution by the observer's focus), lives it to day `n`,
//! saves it, then lives the original and the loaded save side by side for `m` days, saving both
//! each midnight and comparing their sections' raw digests. Prints the first day and the
//! sections that differ.
//!
//! Modes: `focus` (as the demo: the original under the focus policy, the loaded save without
//! it, since the policy is a setting never saved), `refocus` (the loaded save given the same
//! focus policy again), `plain` (neither under it: every settlement Detailed).
//!
//! ```sh
//! cargo run --release -p civ-sim --example continuity -- <dir> [mode] [groups] [people] [size] [n] [m]
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_core::PermanentId;
use civ_sim::{NewWorld, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

const DAY: i64 = 24 * 60;

/// Some of the M10 vocabulary, as the demo's observer teaches it.
const VOCABULARY: [&str; 6] = [
    "core:technique/water_wheel",
    "core:technique/charcoal_burning",
    "core:technique/bloomery",
    "core:technique/reading",
    "core:technique/writing",
    "core:technique/variolation",
];

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next().map(PathBuf::from) else {
        eprintln!("usage: continuity <dir> [focus|refocus|plain] [groups] [people] [size] [n] [m]");
        return ExitCode::FAILURE;
    };
    let mode = args.next().unwrap_or_else(|| "focus".to_owned());
    let mut num = |d: u32| args.next().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (groups, people, size, n, m) = (num(6), num(30), num(512), num(120), num(60));
    match run(
        &dir,
        &mode,
        groups,
        people,
        size,
        i64::from(n),
        i64::from(m),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("continuity: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Saves `sim` into `dir`, keeping only the latest, and returns each section chunk's raw digest.
fn digests(sim: &mut Sim, dir: &SaveDir) -> Result<BTreeMap<(String, u32), u64>, String> {
    let saved =
        persist::save(sim, dir, SaveKind::Manual, "continuity").map_err(|e| e.to_string())?;
    dir.prune(SaveKind::Manual, 1).map_err(|e| e.to_string())?;
    Ok(saved
        .chunks
        .iter()
        .map(|c| ((c.tag.to_string(), c.index), c.raw_digest))
        .collect())
}

fn run(
    dir: &Path,
    mode: &str,
    groups: u32,
    people: u32,
    size: u32,
    n: i64,
    m: i64,
) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    // Loaded as the probe loads a save: the content as it is.
    let plain = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    // `CONT_COMPARE=<save>,<save>`: the sections of two saves of the same day (each loaded and
    // saved again, which the round trip keeps exact), compared.
    if let Ok(pair) = std::env::var("CONT_COMPARE") {
        let (x, y) = pair.split_once(',').ok_or("CONT_COMPARE wants two saves")?;
        let mut maps = Vec::new();
        for (i, p) in [x, y].iter().enumerate() {
            let mut s = persist::load(Path::new(p), &plain).map_err(|e| format!("{p}: {e}"))?;
            let d = SaveDir::create(dir.join(format!("compare{i}")), civ_schema::SAVE_EXTENSION)
                .map_err(|e| e.to_string())?;
            println!("{p}: {}, {} people", s.date(), s.people().living());
            maps.push(digests(&mut s, &d)?);
        }
        report(0, &maps[0], &maps[1]);
        // The first entry of their chronicles that differs: when the two went apart, and how.
        let a = persist::load(Path::new(x), &plain).map_err(|e| e.to_string())?;
        let b = persist::load(Path::new(y), &plain).map_err(|e| e.to_string())?;
        let (ca, cb) = (&a.people().chronicle, &b.people().chronicle);
        let show = |e: &civ_agents::history::ChronicleEvent| {
            format!(
                "day {} {:?} at {:?} people {:?} number {} {}",
                e.at.day_index(),
                e.kind,
                e.settlement,
                e.people,
                e.number,
                e.name
            )
        };
        match ca
            .iter()
            .zip(cb.iter())
            .position(|(p, q)| show(p) != show(q) || p.at != q.at)
        {
            Some(i) => {
                println!("chronicles part at entry {i}:");
                for k in i.saturating_sub(2)..(i + 4) {
                    if let Some(e) = ca.get(k) {
                        println!(
                            "  first  {k}: {}",
                            show(e).chars().take(200).collect::<String>()
                        );
                    }
                    if let Some(e) = cb.get(k) {
                        println!(
                            "  second {k}: {}",
                            show(e).chars().take(200).collect::<String>()
                        );
                    }
                }
            }
            None => println!("chronicles agree over {} entries", ca.len().min(cb.len())),
        }
        return Ok(());
    }
    // `CONT_FROM=<save>`: the original is that save, loaded and given the demo's resolution
    // (its first settlement in focus, every other one lived in household-resolved).
    if let Ok(from) = std::env::var("CONT_FROM") {
        let mut sim = persist::load(Path::new(&from), &plain).map_err(|e| e.to_string())?;
        sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
        let first = sim.land().settlements.first().map(|s| s.id);
        let lived: Vec<PermanentId> = sim
            .land()
            .settlements
            .iter()
            .filter(|s| s.abandoned.is_none())
            .map(|s| s.id)
            .collect();
        sim.set_resolution_by_focus(true);
        sim.set_focus(first);
        if lived.len() > civ_sim::DETAILED_UP_TO {
            sim.set_household_resolved(lived.into_iter().filter(|&s| Some(s) != first));
        }
        for _ in 0..n {
            sim.advance_minutes(DAY).map_err(|e| e.to_string())?;
        }
        println!("from {from}, lived {n} days");
        return side_by_side(sim, &plain, dir, mode, first, m);
    }
    // Made as the demo makes its world: the band limits widened for the founding.
    let mut content = plain.clone();
    let band = &mut content.people.params.band;
    band.max_size = band.max_size.max(people);
    band.min_size = band.min_size.min(people);
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Continuity".to_owned(),
            seed: 1,
            preset_id: content.default_preset().id.clone(),
            size_cells: size,
            band_size: people,
            neighbours: vec![people; groups.saturating_sub(1) as usize],
            neighbours_known: true,
            regime_id: String::new(),
        },
        &content,
        [10; 16],
    )
    .map_err(|e| e.to_string())?;
    let settlements: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    let first = *settlements.first().ok_or("nothing was founded")?;
    sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
    if mode != "plain" {
        sim.set_resolution_by_focus(true);
        sim.set_focus(Some(first));
    }
    for (i, &s) in settlements.iter().enumerate() {
        if i % 2 == 1 {
            continue;
        }
        let now = sim.now();
        let eldest = sim
            .people()
            .households
            .iter()
            .map(|(_, h)| h)
            .filter(|h| h.settlement == Some(s))
            .flat_map(|h| h.members.iter().copied())
            .filter_map(|p| sim.people().person(p))
            .max_by(|a, b| a.age_years(now).total_cmp(&b.age_years(now)))
            .map(|p| p.id);
        if let Some(p) = eldest {
            for t in VOCABULARY {
                sim.introduce_technique(p, t, false)?;
            }
        }
    }
    sim.advance_to_midnight().map_err(|e| e.to_string())?;
    println!(
        "{mode}: {} settlements, {} people; living to day {}",
        settlements.len(),
        sim.people().living(),
        sim.now().day_index() + n
    );
    for _ in 0..n {
        sim.advance_minutes(DAY).map_err(|e| e.to_string())?;
    }
    side_by_side(sim, &plain, dir, mode, Some(first), m)
}

/// Saves `sim`, loads the save as its twin (given the focus again as `mode` says), and lives
/// both `m` days, comparing their sections each midnight.
fn side_by_side(
    mut sim: Sim,
    plain: &civ_content::ContentRegistry,
    dir: &Path,
    mode: &str,
    first: Option<PermanentId>,
    m: i64,
) -> Result<(), String> {
    let a = SaveDir::create(dir.join("original"), civ_schema::SAVE_EXTENSION)
        .map_err(|e| e.to_string())?;
    let b = SaveDir::create(dir.join("loaded"), civ_schema::SAVE_EXTENSION)
        .map_err(|e| e.to_string())?;
    let saved =
        persist::save(&mut sim, &a, SaveKind::Manual, "day n").map_err(|e| e.to_string())?;
    let mut twin = persist::load(&saved.path, plain).map_err(|e| e.to_string())?;
    twin.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
    if mode == "refocus" || mode == "restore" {
        twin.set_resolution_by_focus(true);
        twin.set_focus(first);
    }
    // The settlements household-resolved when it was saved, a setting the save does not keep
    // (ADR-0032 §1: a world loaded is wholly Detailed until it is set again).
    if mode == "restore" {
        twin.set_household_resolved(sim.household_resolved().iter().copied());
    }
    println!(
        "household-resolved at the save: {:?}; loaded: {:?}",
        sim.household_resolved(),
        twin.household_resolved()
    );
    println!(
        "saved on day {} ({} people); the original and the loaded save live on",
        sim.now().day_index(),
        sim.people().living()
    );
    let (x, y) = (digests(&mut sim, &a)?, digests(&mut twin, &b)?);
    report(0, &x, &y);
    for day in 1..=m {
        sim.advance_minutes(DAY).map_err(|e| e.to_string())?;
        twin.advance_minutes(DAY).map_err(|e| e.to_string())?;
        let (x, y) = (digests(&mut sim, &a)?, digests(&mut twin, &b)?);
        if report(day, &x, &y) {
            println!(
                "first divergence on day {} after the save (day {}): original {} people, loaded {}",
                day,
                sim.now().day_index(),
                sim.people().living(),
                twin.people().living()
            );
            return Ok(());
        }
    }
    println!(
        "continuous for {m} days: original {} people, loaded {}",
        sim.people().living(),
        twin.people().living()
    );
    Ok(())
}

/// Prints the sections (other than meta) whose digests differ; whether any did.
fn report(day: i64, x: &BTreeMap<(String, u32), u64>, y: &BTreeMap<(String, u32), u64>) -> bool {
    let mut differ: Vec<String> = Vec::new();
    for (k, v) in x {
        if k.0 != "meta" && y.get(k) != Some(v) {
            differ.push(format!("{}#{}", k.0, k.1));
        }
    }
    for k in y.keys() {
        if k.0 != "meta" && !x.contains_key(k) {
            differ.push(format!("{}#{} (loaded only)", k.0, k.1));
        }
    }
    if day == 0 || !differ.is_empty() {
        println!(
            "day +{day}: {} sections, {} differ (meta aside): {}",
            x.len(),
            differ.len(),
            differ.join(", ")
        );
    }
    !differ.is_empty()
}
