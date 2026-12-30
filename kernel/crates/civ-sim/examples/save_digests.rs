//! Diagnostic (scratch, never merged): lives the world the field ledger lives, household by
//! household, from its founding to the close of the sowing window of its second year, reads nothing
//! of it on the way, and prints the digest of each section of its save but the header, which keeps
//! the wall clock. It asks nothing a build before the ledger's readings lacks, so the two can be
//! held together to the byte: the ledger prints the same lines (`DIGEST`).
//!
//! `save_digests -- [seed] [band] [size]`

use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind, SnapshotReader};

fn main() {
    let number = |i: usize, or: u64| {
        let arg = std::env::args().nth(i);
        arg.and_then(|s| s.parse().ok()).unwrap_or(or)
    };
    let (seed, band, size) = (number(1, 2), number(2, 50) as u32, number(3, 1024) as u32);
    let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let request = NewWorld {
        name: format!("Run {seed}"),
        seed,
        preset_id: content.default_preset().id.clone(),
        size_cells: size,
        band_size: band,
        neighbours: Vec::new(),
        neighbours_known: false,
        start_id: String::new(),
        cultures: Vec::new(),
        regime_id: String::new(),
    };
    let mut sim = Sim::create_for_tests(&request, &content, [7; 16]).expect("a world");
    assert!(
        sim.founding_problem().is_none(),
        "the band could not settle"
    );
    let _ = sim.begin_skip();
    let rules = sim.rules();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    let last = DAYS_PER_YEAR + i64::from(crop.sow_until_day);
    // As the ledger steps: the day of the founding to a minute before its midnight, and then from
    // midnight to midnight, each day lived whole at its own.
    while sim.now().day_index() < last {
        let into = sim.now().minute_of_day();
        if into != 0 && into != MINUTES_PER_DAY - 1 {
            sim.advance_minutes(MINUTES_PER_DAY - 1 - into)
                .expect("the world lives");
        } else {
            sim.advance_to_midnight().expect("the world lives");
        }
    }
    let folder = tempfile::tempdir().expect("a folder");
    let dir = SaveDir::create(folder.path(), civ_schema::SAVE_EXTENSION).expect("a save folder");
    let saved = persist::save(&mut sim, &dir, SaveKind::Manual, "ledger").expect("saves");
    let reader = SnapshotReader::open_file(&saved.path, Default::default()).expect("opens");
    for c in reader.chunks() {
        if c.tag != persist::SECTION_META {
            println!("DIGEST {} {} {:016x}", c.tag, c.index, c.raw_digest);
        }
    }
    println!("finished");
}
