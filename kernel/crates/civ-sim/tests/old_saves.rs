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

/// The fields of the save at `path` as written: id, stage, work done, last sowing day.
fn saved_fields(path: &Path) -> Vec<(u64, civ_schema::save::FieldStage, f32, i64)> {
    let mut reader = SnapshotReader::open_file(path, Default::default()).expect("opens");
    let chunks = reader
        .require_section(persist::agents::SECTION_FIELDS)
        .expect("a fields section");
    let root = civ_schema::flatbuffers::root::<civ_schema::save::Fields>(&chunks[0].bytes)
        .expect("fields root");
    root.fields()
        .expect("fields")
        .iter()
        .map(|f| {
            assert!(f.record_sown().is_none(), "no harvest part-sown before 229");
            assert_eq!(f.sown_share(), 1.0, "no field part-sown before 229");
            (f.id(), f.stage(), f.work_h(), f.sown_day())
        })
        .collect()
}

/// A save from before schema 229 (`docs/briefs/partial-sowing.md` §4), when a field partly sown
/// at its window's close lapsed whole: main's real schema-219 save, and a field of it made
/// prepared with sowing under way and last season's sowing day, published as 226, 227 and 228
/// (the newest schema before 229, lived on to the close). Every field loads whole or
/// unsown as it was saved, its stage as saved, every harvest whole; a field with sowing under way
/// counts its seed as gone in on the save's day, so at the close its share is kept as sown then,
/// never as a crop sown a year before and lost at once; every other field's sowing day is as
/// saved.
#[test]
fn a_save_from_before_229_loads_every_field_whole_and_keeps_a_share_from_its_next_close() {
    let check = |path: &Path, sim: &Sim| {
        let day = sim.now().day_index();
        let saved = saved_fields(path);
        assert_eq!(saved.len(), sim.land().fields.len());
        for (id, stage, work_h, sown_day) in saved {
            let f = sim
                .land()
                .fields
                .iter()
                .find(|f| f.id.get() == id)
                .expect("every field loads");
            let as_saved = match stage {
                civ_schema::save::FieldStage::Fallow => civ_land::FieldStage::Fallow,
                civ_schema::save::FieldStage::Prepared => civ_land::FieldStage::Prepared,
                civ_schema::save::FieldStage::Sown => civ_land::FieldStage::Sown,
                _ => civ_land::FieldStage::Reaped,
            };
            assert_eq!(f.stage, as_saved, "field {id} as saved");
            assert_eq!(f.sown_share, 1.0, "field {id} whole");
            assert!(f.soil.record.iter().all(|r| r.sown_share == 1.0));
            assert_eq!(f.work_h, work_h);
            let under_way = as_saved == civ_land::FieldStage::Prepared && work_h > 0.0;
            assert_eq!(
                f.sown_day,
                if under_way { day } else { sown_day },
                "field {id}"
            );
        }
    };
    let mut sim = persist::load(&main_219(), content()).expect("the schema 219 save loads");
    check(&main_219(), &sim);
    let day = sim.now().day_index();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    assert!(crop.can_sow(day), "saved in the sowing window, day {day}");

    // One of its fields with 40 % of its sowing done, last sown a season ago, and no seed left to
    // its household; saved, then published as 226, 227 and 228.
    let id = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == rules.people.farm.crop)
        .map(|f| f.id)
        .min()
        .expect("a field of the crop");
    let hh = {
        let land = sim.land_mut_for_tests();
        let f = land
            .fields
            .iter_mut()
            .find(|f| f.id == id)
            .expect("the field");
        f.stage = civ_land::FieldStage::Prepared;
        f.broken = true;
        f.work_h = (0.4 * f.stage_work_h(&crop)) as f32;
        f.sown_day = day - 300;
        f.household
    };
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[crop.seed_good] = 0.0;
            x.stores_at = now;
        }
    }
    sim.people_mut_for_tests().forget_views();
    let dir = tempfile::tempdir().expect("temp folder");
    let saved = persist::save(
        &mut sim,
        &SaveDir::create(dir.path().join("a"), SAVE_EXTENSION).expect("save dir"),
        SaveKind::Manual,
        "mid-sowing",
    )
    .expect("saves");
    let publish = |version: u32| {
        let mut info = SnapshotReader::open_file(&saved.path, Default::default())
            .expect("opens")
            .info()
            .clone();
        info.schema_version = version;
        let out = dir.path().join(format!("v{version}"));
        std::fs::create_dir_all(&out).expect("a folder for the version");
        commons_persist::publish_file(
            &out,
            "g0000000002-manual.tcesave",
            &info,
            &persist::encode_sections(&sim),
            commons_persist::DEFAULT_ZSTD_LEVEL,
        )
        .expect("publishes")
        .path
    };
    // 226, 227 (the start, in `meta`) and 228 (the founding cultures, in `meta`) share one
    // people-and-land layout: each loads alike.
    for version in [persist::SCHEMA_V226, persist::SCHEMA_V227] {
        let old = publish(version);
        let loaded = persist::load(&old, content())
            .unwrap_or_else(|e| panic!("a {version} save loads: {e}"));
        check(&old, &loaded);
        let f = loaded
            .land()
            .fields
            .iter()
            .find(|f| f.id == id)
            .cloned()
            .expect("the field");
        assert_eq!(
            (f.stage, f.sown_day),
            (civ_land::FieldStage::Prepared, day),
            "{version}"
        );
    }
    let old = publish(persist::SCHEMA_V228);
    let mut loaded = persist::load(&old, content()).expect("a schema 228 save loads");
    check(&old, &loaded);
    let f = loaded
        .land()
        .fields
        .iter()
        .find(|f| f.id == id)
        .cloned()
        .expect("the field");
    assert_eq!((f.stage, f.sown_day), (civ_land::FieldStage::Prepared, day));

    // Lived to the close: its share is kept, as sown on the save's day.
    let close =
        day - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + i64::from(crop.sow_until_day) + 1;
    while loaded.now().day_index() < close {
        loaded
            .advance_minutes(24 * 60)
            .expect("lives on to the close");
    }
    let f = loaded
        .land()
        .fields
        .iter()
        .find(|f| f.id == id)
        .cloned()
        .expect("the field");
    assert_eq!(f.stage, civ_land::FieldStage::Sown, "{f:?}");
    assert_eq!(f.sown_day, day, "sown on the save's day");
    assert!(
        (f64::from(f.sown_share) - 0.4).abs() < 1e-6,
        "{}",
        f.sown_share
    );
    assert!(
        f.ripe_day(&crop) > loaded.now().day_index(),
        "not ripe at once"
    );
    assert_eq!(problems(&loaded), Vec::<String>::new());
}
