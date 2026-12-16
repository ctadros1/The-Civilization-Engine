//! A save written by an older release loads, lives on with its books in order, and saves at the
//! current schema in a form that loads again (ADR-0002: older saves load; refusal, never repair).
//!
//! `fixtures/schema-219-main-f619d501.tcesave` is a real save, not a synthetic one: written by
//! `civ-host new --seed 7 --size 128 --days 30 --name "small lived"` built from `main` at
//! `f619d501` (schema 219), the founding band of 41 having lived its first month on a 1 km map.
//! sha256 `3300ae4953d0d547d6566a37cd72e69943307381baac382a0a49797c0c02df72`, 268 536 bytes.
//! Keep it as it is: it stands for every world saved by that release.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_schema::{SAVE_EXTENSION, SAVE_SCHEMA_VERSION};
use civ_sim::persist;
use civ_sim::{Mode, Sim};
use commons_persist::{ChunkInfo, SaveDir, SaveKind, SnapshotReader};

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the core content loads")
    })
}

fn main_219() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/schema-219-main-f619d501.tcesave")
}

/// The population's and the land's own invariants, and nobody left between events.
fn problems(sim: &Sim) -> Vec<String> {
    let now = sim.now();
    let mut out: Vec<String> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.act.step_ends < now)
        .map(|(_, p)| format!("{} is stuck between events", p.id))
        .collect();
    out.extend(
        sim.people()
            .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len()),
    );
    out.extend(sim.land().problems(
        sim.map(),
        sim.rules().land.habitats.len(),
        sim.ids().peek_next(),
    ));
    out
}

fn digests(chunks: &[ChunkInfo]) -> Vec<(String, u32, u64)> {
    chunks
        .iter()
        .map(|c| (c.tag.to_string(), c.index, c.raw_digest))
        .collect()
}

#[test]
fn a_main_219_save_loads_lives_on_and_resaves_at_the_current_schema() {
    let path = main_219();
    let header = SnapshotReader::open_file(&path, Default::default())
        .expect("the fixture opens")
        .info()
        .clone();
    assert_eq!(
        header.schema_version, 219,
        "the fixture is main's schema 219"
    );

    let mut sim = persist::load(&path, content()).expect("a schema 219 save from main loads");
    // As main's build saved it (read back by main's own build before it was kept).
    assert_eq!(sim.meta().name, "small lived");
    assert_eq!(sim.meta().seed, 7);
    assert_eq!((sim.map().width, sim.map().height), (128, 128));
    assert_eq!(sim.date().to_string(), "year 1, month 3, day 31, 06:00");
    assert_eq!(sim.mode(), Mode::Detailed);
    assert_eq!(sim.people().living(), 41);
    assert_eq!(sim.people().records.len(), 41);
    assert_eq!(sim.land().settlements.len(), 1);
    let settlement = sim.land().settlements[0].id;
    assert_eq!(sim.people().residents(settlement), 41);
    assert_eq!(
        (sim.land().buildings.len(), sim.land().fields.len()),
        (8, 12)
    );
    let held: f64 = sim.people().goods_held().iter().sum();
    assert!((held - 22_021.105).abs() < 0.01, "goods held {held}");
    assert!(
        sim.content_changed(),
        "a save of another release is marked as saved with other content"
    );
    assert_eq!(problems(&sim), Vec::<String>::new());

    // Ten days on: every good held is accounted for and the settlement's accounts balance.
    let from = sim.now();
    let books = (sim.people().goods_held(), sim.people().flows());
    sim.advance_minutes(10 * civ_core::time::MINUTES_PER_DAY)
        .expect("lives on");
    assert_eq!(problems(&sim), Vec::<String>::new());
    let goods = sim.rules().catalog.goods.len();
    let gaps = civ_agents::population::unaccounted(
        goods,
        (&books.0, &books.1),
        (&sim.people().goods_held(), &sim.people().flows()),
    );
    assert_eq!(gaps, Vec::new(), "goods unaccounted for after the load");
    let accounts = sim
        .people()
        .accounts(settlement, from, sim.now().plus_minutes(1));
    assert!(accounts.balance(), "{accounts:?}");
    assert_eq!(accounts.end, sim.people().residents(settlement));
    assert!(sim.people().living() > 0);

    // Saved at the current schema, it loads again, as it was, and saves the same.
    let dir = tempfile::tempdir().expect("temp folder");
    let first = persist::save(
        &mut sim,
        &SaveDir::create(dir.path().join("a"), SAVE_EXTENSION).expect("save dir"),
        SaveKind::Manual,
        "after main",
    )
    .expect("saves");
    let header = SnapshotReader::open_file(&first.path, Default::default())
        .expect("opens")
        .info()
        .clone();
    assert_eq!(header.schema_version, SAVE_SCHEMA_VERSION);
    let mut again = persist::load(&first.path, content()).expect("the resave loads");
    assert!(!again.content_changed());
    assert_eq!(again.now(), sim.now());
    assert_eq!(again.people().living(), sim.people().living());
    assert_eq!(again.people().goods_held(), sim.people().goods_held());
    assert_eq!(problems(&again), Vec::<String>::new());
    let second = persist::save(
        &mut again,
        &SaveDir::create(dir.path().join("b"), SAVE_EXTENSION).expect("save dir"),
        SaveKind::Manual,
        "again",
    )
    .expect("saves again");
    assert_eq!(digests(&first.chunks), digests(&second.chunks));
}
