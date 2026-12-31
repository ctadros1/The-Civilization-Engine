//! Lives a dashboard world by household, as `civ-host arc` lives a skip, and looks at its flood
//! banks every midnight with the land's own check (plan §7, "A bank that failed its own check"). At
//! the first midnight a bank fails it, the bank, its earthwork and its pit are printed as they stood
//! the midnight before and as they stand, with the hours given to it and what the chronicle told of
//! that day, and the world is saved and loaded once, to see whether the save can be. Earth no pit
//! gave can come and go again while a bank is laid, and the dashboard looked only at years' ends: so
//! the world is lived on to the first year's end at which a bank fails, which is what a dashboard
//! would have told, and it ends there.
//!
//! ```sh
//! cargo run --release -p civ-sim --example bank_watch -- <seed> <years> <saves folder>
//! ```

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_core::PermanentId;
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR};
use civ_land::{banks::BankSegment, earth::Earthwork};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

/// The identity the dashboard's worlds are given for a pair (`dashboard --identity`): the same byte
/// sixteen times, so that a world lives the life a run saw.
const IDENTITY: [u8; 16] = [0x3c; 16];

/// A bank at a midnight: its segment, its earthwork, its pit, and the hours each household has
/// given to it.
#[derive(Clone)]
struct Seen {
    bank: BankSegment,
    work: Option<Earthwork>,
    pit: Option<Earthwork>,
    given: Vec<(PermanentId, f32)>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let asked = match args.as_slice() {
        [seed, years, saves] => seed
            .parse::<u64>()
            .ok()
            .zip(years.parse::<i64>().ok())
            .map(|(s, y)| (s, y, PathBuf::from(saves))),
        _ => None,
    };
    let Some((seed, years, saves)) = asked else {
        eprintln!("usage: bank_watch <seed> <years> <saves folder>");
        return ExitCode::from(2);
    };
    match watch(seed, years, &saves) {
        Ok(true) => ExitCode::SUCCESS,
        // A reading, not a failure of the program.
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("bank_watch: {e}");
            ExitCode::from(3)
        }
    }
}

/// Every bank of the world as it stands.
fn banks_of(sim: &Sim) -> Vec<Seen> {
    let land = sim.land();
    let work_of = |id: PermanentId| land.earthworks.iter().find(|w| w.id == id).copied();
    let mut out = Vec::new();
    for b in &land.banks {
        let mut given = Vec::new();
        for p in &sim.people().polities {
            for (law, site) in &p.banks {
                if site.work == Some(b.work) {
                    let hours = p.bank_given.iter().filter(|g| g.0 == *law);
                    given.extend(hours.map(|g| (g.1, g.2)));
                }
            }
        }
        out.push(Seen {
            bank: *b,
            work: work_of(b.work),
            pit: work_of(b.borrow),
            given,
        });
    }
    out
}

/// A bank in words: its line and section, its earth beside its pit's, its wear and its hours.
fn words(s: &Seen) -> String {
    let (b, laid, dug) = (
        &s.bank,
        s.work.map_or(0.0, |w| f64::from(w.cut_m3)),
        s.pit.map_or(0.0, |p| f64::from(p.cut_m3)),
    );
    let foot = s.work.map_or_else(
        || "no earthwork".to_owned(),
        |w| {
            format!(
                "ground {:?}, which {} its foot",
                w.rect,
                if b.inside_envelope(w.rect) {
                    "holds"
                } else {
                    "DOES NOT HOLD"
                }
            )
        },
    );
    format!(
        "from {:?} to {:?}, {} m high, {foot}; done {:?}, laid {laid} m³ of {}, put back {} m³, \
         washed off {} m³, pit {} dug {dug} m³ of ground {:?}, short {:.9} m³; settled {} m, worn \
         {} m, seeped {}, breached {}; {:.3} h given by {} households",
        b.a,
        b.b,
        b.height_m,
        s.work.map(|w| w.done),
        b.fill_m3(),
        b.refill_m3,
        b.sediment_m3,
        b.borrow,
        s.pit.map(|p| p.rect),
        laid + b.refill_m3 - dug * b.compacted_per_bank,
        b.settlement_m,
        b.erosion_m,
        b.piping,
        b.breached,
        s.given.iter().map(|g| f64::from(g.1)).sum::<f64>(),
        s.given.len(),
    )
}

/// The land's own check, its words about banks alone.
fn faults(sim: &Sim) -> Vec<String> {
    sim.land()
        .problems(
            sim.map(),
            sim.rules().land.habitats.len(),
            sim.ids().peek_next(),
        )
        .into_iter()
        .filter(|p| p.starts_with("bank "))
        .collect()
}

/// Whether a save of the world as it stands can be loaded.
fn save_and_load(
    sim: &mut Sim,
    saves: &Path,
    content: &civ_content::ContentRegistry,
) -> Result<String, String> {
    let dir = SaveDir::create(saves, civ_schema::SAVE_EXTENSION).map_err(|e| e.to_string())?;
    let kept =
        persist::save(sim, &dir, SaveKind::Manual, "bank watch").map_err(|e| e.to_string())?;
    Ok(match persist::load(&kept.path, content) {
        Ok(_) => "SAVE LOADS".to_owned(),
        Err(e) => format!("SAVE REFUSED: {e}"),
    })
}

fn watch(seed: u64, years: i64, saves: &Path) -> Result<bool, String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("no content folder")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let regimes = &content.catalog.regimes;
    let regime = regimes
        .get((seed.max(1) - 1) as usize % regimes.len().max(1))
        .map(|r| r.id.clone())
        .unwrap_or_default();
    // As the dashboard makes and lives its worlds (civ-host, dashboard::run_one and live).
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: format!("Dashboard {seed}"),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 1024,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: regime.clone(),
        },
        &content,
        IDENTITY,
    )
    .map_err(|e| e.to_string())?;
    sim.advance_minutes(30 * MINUTES_PER_DAY)
        .map_err(|e| e.to_string())?;
    let _ = sim.begin_skip();
    sim.advance_to_midnight().map_err(|e| e.to_string())?;
    let start = sim.now().minutes();
    println!(
        "world {seed}, {regime}, {} founders, {years} years by household",
        sim.people().living()
    );
    let mut before = banks_of(&sim);
    let mut failed = false;
    for day in 1..=years * (MINUTES_PER_YEAR / MINUTES_PER_DAY) {
        let told = sim.people().chronicle.len();
        sim.advance_minutes(MINUTES_PER_DAY)
            .map_err(|e| e.to_string())?;
        let after = banks_of(&sim);
        let lived = sim.now().minutes() - start;
        let year = (lived - 1) / MINUTES_PER_YEAR + 1;
        let d = sim.date();
        let when = format!(
            "year {year} of the run, day {day} ({}-{:02}-{:02})",
            d.year, d.month, d.day
        );
        for s in &after {
            let was = before.iter().find(|x| x.bank.work == s.bank.work);
            if was.is_none() {
                println!("BEGUN bank {}, {when}: {}", s.bank.work, words(s));
            }
            let built = |x: &Seen| x.work.is_some_and(|w| w.done >= 1.0);
            if built(s) && !was.is_some_and(built) {
                println!("BUILT bank {}, {when}: {}", s.bank.work, words(s));
            }
        }
        let year_ends = lived % MINUTES_PER_YEAR == 0;
        // After the first failure only the years' ends are looked at, as the dashboard did.
        let wrong = if failed && !year_ends {
            Vec::new()
        } else {
            faults(&sim)
        };
        let named = |s: &Seen| {
            let name = format!("bank {} ", s.bank.work);
            wrong.iter().any(|w| w.starts_with(&name))
        };
        if let (false, Some(first)) = (failed, wrong.first()) {
            println!("FAILED {when}: {} faults, first: {first}", wrong.len());
            for s in after.iter().filter(|s| named(s)) {
                let was = before.iter().find(|x| x.bank.work == s.bank.work);
                println!(
                    "BEFORE bank {}: {}",
                    s.bank.work,
                    was.map_or_else(|| "not begun".to_owned(), words)
                );
                println!("AFTER bank {}: {}", s.bank.work, words(s));
                for (household, hours) in &s.given {
                    let had = was
                        .and_then(|x| x.given.iter().find(|g| g.0 == *household))
                        .map_or(0.0, |g| g.1);
                    if *hours > had {
                        println!(
                            "THAT DAY household {household} gave {:.6} h to bank {}",
                            hours - had,
                            s.bank.work
                        );
                    }
                }
            }
            for e in &sim.people().chronicle[told..] {
                if e.name.contains("bank") || e.name.contains("flood") {
                    println!("THAT DAY was told: {}", e.name);
                }
            }
            println!("{}", save_and_load(&mut sim, saves, &content)?);
            failed = true;
        }
        if year_ends {
            println!(
                "YEAR {year}: {} people, {} banks, {} built, {} breached",
                sim.people().living(),
                after.len(),
                after
                    .iter()
                    .filter(|s| s.work.is_some_and(|w| w.done >= 1.0))
                    .count(),
                after.iter().filter(|s| s.bank.breached).count()
            );
            if let Some(first) = wrong.first() {
                println!(
                    "END OF YEAR {year} FAILED: {} faults, first: {first}",
                    wrong.len()
                );
                for s in after.iter().filter(|s| named(s)) {
                    println!("THEN bank {}: {}", s.bank.work, words(s));
                }
                return Ok(false);
            }
        }
        before = after;
    }
    for s in &before {
        println!("AT THE END bank {}: {}", s.bank.work, words(s));
    }
    if failed {
        println!("NO YEAR'S END FAILED in {years} years, though a midnight did");
        return Ok(false);
    }
    println!("NO BANK FAILED in {years} years");
    println!("{}", save_and_load(&mut sim, saves, &content)?);
    Ok(true)
}
