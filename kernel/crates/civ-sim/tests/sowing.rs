//! A field partly sown when its sowing window closes (`docs/briefs/partial-sowing.md`; the owner's
//! decision of 2026-12-17): at the midnight that begins the day after the window, a prepared field
//! with a minute's sowing done or more keeps the share sown as a crop on part of the field,
//! counted as sown on the last day seed went in, its root zone at field capacity. Before, the
//! whole field lapsed to fallow and the seed in it was lost. Scenes: the share is kept, in a
//! Detailed settlement and a household-resolved one alike; a world saved mid-sowing and one saved
//! after the close go on alike and round-trip exactly; a save of schema 229 that is part-sown
//! where it cannot be is refused.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::ledger;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::{Field, FieldStage, FieldTask};
use civ_schema::flatbuffers::{self, FlatBufferBuilder};
use civ_schema::save;
use civ_sim::persist::{self, SECTION_META, agents};
use civ_sim::{NewWorld, Sim};
use commons_persist::{Published, SaveDir, SaveKind, SectionData};

const PRESET: &str = "core:worldgen/river_valley";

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

fn temp_saves(name: &str) -> (tempfile::TempDir, SaveDir) {
    let dir = tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    (dir, saves)
}

/// The days of the farm crop's sowing window left on `day`, counting `day` (1: its last day).
fn left(sim: &Sim, day: i64) -> i64 {
    let crop = &sim.rules().catalog.crops[sim.rules().people.farm.crop];
    i64::from(crop.sow_until_day) - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + 1
}

/// World 2 (as the sliver scenes in `people.rs` live it) saved at the first midnight with six
/// days of its sowing window to run, day 120 of its year, a household holding a field of the
/// crop. Lived once; each scene loads its own copy.
fn at_day_120() -> &'static Path {
    static SAVED: OnceLock<(tempfile::TempDir, PathBuf)> = OnceLock::new();
    &SAVED
        .get_or_init(|| {
            let mut sim = Sim::create_for_tests(
                &NewWorld {
                    name: "Sowing".to_owned(),
                    seed: 2,
                    preset_id: PRESET.to_owned(),
                    size_cells: 512,
                    band_size: 0,
                    neighbours: Vec::new(),
                    neighbours_known: false,
                    start_id: String::new(),
                    cultures: Vec::new(),
                    regime_id: String::new(),
                },
                content(),
                [7; 16],
            )
            .expect("generates");
            let ci = sim.rules().people.farm.crop;
            for _ in 0..800 {
                let day = sim.now().day_index();
                let midnight = (-sim.now().minute_of_day()).rem_euclid(24 * 60);
                let held = sim.land().fields.iter().any(|f| usize::from(f.crop) == ci);
                if held && midnight == 0 && left(&sim, day) == 6 {
                    break;
                }
                sim.advance_minutes(if midnight == 0 { 24 * 60 } else { midnight })
                    .expect("lives");
            }
            let day = sim.now().day_index();
            assert_eq!(
                (
                    left(&sim, day),
                    day.rem_euclid(365),
                    sim.now().minute_of_day()
                ),
                (6, 120, 0),
                "the midnight that begins day 120"
            );
            let (dir, saves) = temp_saves("sowing-120-");
            let path = persist::save(&mut sim, &saves, SaveKind::Manual, "day 120")
                .expect("saves")
                .path;
            (dir, path)
        })
        .1
}

/// A copy of the world at day 120.
fn load() -> Sim {
    persist::load(at_day_120(), content()).expect("loads")
}

/// The lowest-numbered household with a field of the crop, and that field (its lowest-numbered).
fn farm(sim: &Sim) -> (PermanentId, PermanentId) {
    let ci = sim.rules().people.farm.crop;
    sim.land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| (f.household, f.id))
        .min()
        .expect("a household with a field of the crop")
}

fn field(sim: &Sim, id: PermanentId) -> Field {
    sim.land()
        .fields
        .iter()
        .find(|f| f.id == id)
        .cloned()
        .expect("the field")
}

/// Makes `id` prepared ground with `share` of its sowing done, its seed last sown on `sown_on`
/// (as [`Field::work`] records it), its household's other fields of the crop sown whole, and,
/// with `no_seed`, none of the household's seed left, so nobody sows it further. Returns the
/// field as set.
fn part_sown(sim: &mut Sim, id: PermanentId, share: f64, sown_on: i64, no_seed: bool) -> Field {
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let day = sim.now().day_index();
    let hh = field(sim, id).household;
    let land = sim.land_mut_for_tests();
    for f in land.fields.iter_mut().filter(|f| f.household == hh) {
        if f.id == id {
            f.stage = FieldStage::Prepared;
            f.broken = true;
            f.work_h = (share * f.stage_work_h(&crop)) as f32;
            f.sown_day = sown_on;
        } else if usize::from(f.crop) == rules.people.farm.crop {
            f.stage = FieldStage::Sown;
            f.sown_day = day - 10;
            f.work_h = 0.0;
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
        }
    }
    let set = field(sim, id);
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    if no_seed && let Some((_, x)) = pop.households.iter_mut().find(|(_, x)| x.id == hh) {
        x.stores[crop.seed_good] = 0.0;
        x.stores_at = now;
    }
    pop.forget_views();
    set
}

/// Every section's bytes but `meta`'s that differ between two encodings.
fn differ(a: &[SectionData], b: &[SectionData]) -> Vec<String> {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .filter(|(x, y)| x.tag != SECTION_META && x.bytes != y.bytes)
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

/// `sim` saved and loaded again, the save → load → save exact.
fn round_trip(sim: &mut Sim) -> Sim {
    let (_dir, saves) = temp_saves("sowing-copy-");
    let first = persist::save(sim, &saves, SaveKind::Manual, "copy").expect("saves");
    let mut loaded = persist::load(&first.path, content()).expect("loads");
    let (_dir2, saves2) = temp_saves("sowing-again-");
    let second = persist::save(&mut loaded, &saves2, SaveKind::Manual, "again").expect("saves");
    let digests = |s: &Published| -> Vec<(String, u32, u64)> {
        s.chunks
            .iter()
            .map(|c| (c.tag.to_string(), c.index, c.raw_digest))
            .collect()
    };
    assert_eq!(digests(&first), digests(&second), "save, load, save");
    loaded
}

/// Scene 2 and scene 11 of the brief: a quarter-hectare-class field 40 % sown, its seed last put
/// in on day 119 and nothing more, keeps 0.4 of itself as a crop sown on day 119 when the window
/// closes at the midnight that begins day 126, its root zone full, its tending 40 % of a whole
/// field's; its water balance runs from the next day. A household-resolved settlement keeps the
/// same share. Before, the field lapsed to fallow at that midnight, its seed lost.
#[test]
fn a_field_partly_sown_when_the_window_closes_keeps_its_share() {
    let mut kept = Vec::new();
    for resolved in [false, true] {
        let mut sim = load();
        let (hh, id) = farm(&sim);
        let rules = sim.rules().clone();
        let crop = rules.catalog.crops[rules.people.farm.crop].clone();
        let capacity = rules.land.weather.soil_water_mm;
        if resolved {
            let settlement = sim
                .people()
                .household(hh)
                .and_then(|x| x.settlement)
                .expect("settled");
            sim.set_household_resolved([settlement]);
        }
        let set = part_sown(&mut sim, id, 0.4, 119, true);
        let ha = set.area_ha();
        // To the midnight that begins day 125: still in the window, nobody sowed more.
        sim.advance_minutes(5 * 24 * 60).expect("lives");
        assert_eq!(sim.now().day_index().rem_euclid(365), 125);
        let before = field(&sim, id);
        assert_eq!(
            (before.stage, before.work_h, before.sown_day),
            (FieldStage::Prepared, set.work_h, 119),
            "resolved {resolved}: nothing more sown before the close"
        );
        let margins = sim.people().margins;
        // The close.
        sim.advance_minutes(24 * 60).expect("lives");
        assert_eq!(sim.now().day_index().rem_euclid(365), 126);
        let f = field(&sim, id);
        let share = f64::from(set.work_h) / (crop.sow_h_per_ha * ha);
        assert_eq!(f.stage, FieldStage::Sown, "resolved {resolved}: kept");
        assert_eq!(f.sown_day, 119, "counted as sown on its last sowing day");
        assert!(
            (f64::from(f.sown_share) - share).abs() < 1e-6 && (share - 0.4).abs() < 1e-6,
            "resolved {resolved}: a share {} of {share}",
            f.sown_share
        );
        // The share as kept (an `f32`), and the area under it.
        let kept_share = f64::from(f.sown_share);
        assert!((f.crop_ha() - kept_share * ha).abs() < 1e-12);
        // Its tending begins afresh: a household-resolved settlement's day, lived at the
        // midnight, may have done some already, never more than the share needs.
        assert_eq!(f.work_h, 0.0);
        assert!(
            f64::from(f.tended_h) <= crop.tend_h_per_ha * f.crop_ha() + 1e-3,
            "resolved {resolved}: tended {} h",
            f.tended_h
        );
        assert_eq!((f.need_mm, f.got_mm), (0.0, 0.0));
        assert!(
            (f64::from(f.water_mm) - capacity).abs() < 1e-3,
            "at field capacity"
        );
        assert!(!f.lies_idle());
        let mut untended = f.clone();
        untended.tended_h = 0.0;
        assert_eq!(untended.task(&crop, 126), Some(FieldTask::Tend));
        let whole_tending = crop.tend_h_per_ha * ha;
        assert!(
            (crop.tend_h_per_ha * f.crop_ha() - kept_share * whole_tending).abs() < 1e-9,
            "its tending is {share} of a whole field's"
        );
        // Ripe 120 days from its sowing day, its reaping {share} of a whole field's.
        assert_eq!(f.ripe_day(&crop) - f.sown_day, i64::from(crop.grow_days));
        assert!((f.stage_work_h(&crop) - kept_share * crop.reap_h_per_ha * ha).abs() < 1e-9);
        // Counted: a field kept part-sown, its hectares under the share; no seed lapsed with it.
        let now = sim.people().margins;
        assert!(now.sowing_kept > margins.sowing_kept);
        assert!(now.sowing_kept_ha - margins.sowing_kept_ha >= f.crop_ha() - 1e-12);
        // A few days on: its own water balance runs, it is tended within its share's need, and
        // it grows.
        sim.advance_minutes(5 * 24 * 60).expect("lives");
        let later = field(&sim, id);
        assert_eq!(later.stage, FieldStage::Sown);
        assert_eq!(later.sown_share, f.sown_share);
        assert!(later.need_mm > 0.0 && later.got_mm > 0.0, "{later:?}");
        assert!(f64::from(later.tended_h) <= crop.tend_h_per_ha * later.crop_ha() + 1e-3);
        kept.push((f.sown_share, f.sown_day, f.crop_ha()));
    }
    assert_eq!(
        kept[0], kept[1],
        "Detailed and household-resolved keep the same share"
    );
}

/// Whoever listens at the fields hears every hour the engine counts there, by its task, and who gave
/// it on whose field, in a settlement lived by the minute and in a household-resolved one alike; and
/// the world lives the same three days in every section where nobody listens.
#[test]
fn hours_at_the_fields_are_heard_as_the_engine_counts_them() {
    for resolved in [false, true] {
        let lived = [true, false].map(|listened| {
            let mut sim = load();
            // Left alone, every field of this world is sown and tended before day 120, and nobody
            // works at one in these days: a field a third sown gives its household work there.
            let (_, id) = farm(&sim);
            part_sown(&mut sim, id, 0.3, 119, false);
            if resolved {
                let settlement = sim
                    .people()
                    .household(farm(&sim).0)
                    .and_then(|x| x.settlement)
                    .expect("settled");
                sim.set_household_resolved([settlement]);
            }
            let before = sim.people().margins.field_h;
            if listened {
                ledger::listen_at_fields();
            }
            sim.advance_minutes(3 * 24 * 60).expect("lives");
            let heard = ledger::heard_at_fields();
            ledger::stop_listening_at_fields();
            assert_eq!(heard.is_empty(), !listened, "resolved {resolved}");
            let mut hours = [0.0; FieldTask::ALL.len()];
            for w in &heard {
                let i = FieldTask::ALL.iter().position(|&t| t == w.task);
                hours[i.expect("a task")] += w.hours;
                assert_eq!(field(&sim, w.field).household, w.household, "whose field");
                assert!(sim.people().records.contains_key(&w.who), "one of theirs");
            }
            if listened {
                let counted = sim.people().margins.field_h;
                for (i, task) in FieldTask::ALL.iter().enumerate() {
                    let counted = counted[i] - before[i];
                    assert!(
                        (hours[i] - counted).abs() < 1e-6 * counted.max(1.0),
                        "resolved {resolved}: {task:?} {} of {counted}",
                        hours[i]
                    );
                }
                assert!(hours.iter().sum::<f64>() > 0.0, "resolved {resolved}: some");
            }
            sim
        });
        let [listened, alone] = &lived;
        assert_eq!(
            differ(
                &persist::encode_sections(listened),
                &persist::encode_sections(alone)
            ),
            Vec::<String>::new(),
            "resolved {resolved}"
        );
    }
}

/// Scene 5: a world saved on day 120 with a field 30 % sown, its seed last put in on day 119,
/// goes on as the world lived straight through, in every section, to day 130, past the close,
/// where both keep the same share sown on day 119; save → load → save is exact.
#[test]
fn a_world_saved_mid_sowing_goes_on_alike() {
    let mut straight = load();
    let (_, id) = farm(&straight);
    part_sown(&mut straight, id, 0.3, 119, true);
    let mut loaded = round_trip(&mut straight);
    let f = field(&loaded, id);
    assert_eq!((f.stage, f.sown_day), (FieldStage::Prepared, 119));
    assert_eq!(f.work_h, field(&straight, id).work_h);
    assert_eq!(
        differ(
            &persist::encode_sections(&straight),
            &persist::encode_sections(&loaded)
        ),
        Vec::<String>::new()
    );
    straight.advance_minutes(10 * 24 * 60).expect("lives");
    loaded.advance_minutes(10 * 24 * 60).expect("lives");
    let f = field(&straight, id);
    assert_eq!((f.stage, f.sown_day), (FieldStage::Sown, 119), "{f:?}");
    assert!(
        (f64::from(f.sown_share) - 0.3).abs() < 1e-6,
        "{}",
        f.sown_share
    );
    assert_eq!(f, field(&loaded, id));
    assert_eq!(
        differ(
            &persist::encode_sections(&straight),
            &persist::encode_sections(&loaded)
        ),
        Vec::<String>::new(),
        "lived alike to day 130"
    );
    round_trip(&mut loaded);
}

/// Scene 6: a world saved on day 130 with a kept share tends, grows and reaps the same share as
/// the world lived straight through, recording the same harvest, per hectare sown with its share
/// beside it; the round trip is exact.
#[test]
fn a_world_saved_after_the_close_keeps_the_share() {
    let mut straight = load();
    let (_, id) = farm(&straight);
    part_sown(&mut straight, id, 0.4, 119, true);
    straight.advance_minutes(10 * 24 * 60).expect("lives");
    let f = field(&straight, id);
    assert_eq!(f.stage, FieldStage::Sown);
    assert!(f.sown_share < 1.0, "a share kept: {}", f.sown_share);
    let mut loaded = round_trip(&mut straight);
    assert_eq!(field(&loaded, id), f, "loads as saved");
    for _ in 0..3 {
        straight.advance_minutes(10 * 24 * 60).expect("lives");
        loaded.advance_minutes(10 * 24 * 60).expect("lives");
        assert_eq!(field(&straight, id), field(&loaded, id));
    }
    assert_eq!(
        differ(
            &persist::encode_sections(&straight),
            &persist::encode_sections(&loaded)
        ),
        Vec::<String>::new(),
        "lived alike to day 160"
    );
    // On to the harvest, ripe 120 days after its sowing day (day 239).
    let mut days = 0;
    while field(&straight, id).harvests == f.harvests && days < 160 {
        straight.advance_minutes(24 * 60).expect("lives");
        loaded.advance_minutes(24 * 60).expect("lives");
        assert_eq!(field(&straight, id), field(&loaded, id), "day {days}");
        days += 1;
    }
    let reaped = field(&straight, id);
    assert_eq!(reaped.harvests, f.harvests + 1, "reaped within {days} days");
    assert_eq!(reaped, field(&loaded, id));
    let record = *reaped.soil.record.last().expect("a harvest recorded");
    assert_eq!(record.sown_share, f.sown_share, "{record:?}");
    assert!(record.kg_per_ha > 0.0, "{record:?}");
    assert_eq!(reaped.sown_share, 1.0, "whole again once reaped");
    assert_eq!(
        differ(
            &persist::encode_sections(&straight),
            &persist::encode_sections(&loaded)
        ),
        Vec::<String>::new(),
        "lived alike to the harvest"
    );
    round_trip(&mut loaded);
}

/// `sim`'s sections, with `edit` applied to its fields section, published as a save of schema
/// `version`; whether it loads, and why not.
fn loads(sim: &mut Sim, version: u32, edit: impl FnOnce(&[u8]) -> Vec<u8>) -> Result<(), String> {
    let (_dir, saves) = temp_saves("sowing-saved-");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "x").expect("saves");
    let mut info =
        commons_persist::SnapshotReader::open_file(&saved.path, commons_persist::Limits::default())
            .expect("opens")
            .info()
            .clone();
    info.schema_version = version;
    let mut sections = persist::encode_sections(sim);
    let fields = sections
        .iter_mut()
        .find(|s| s.tag == agents::SECTION_FIELDS)
        .expect("the fields section");
    fields.bytes = edit(&fields.bytes);
    let (_out, dir) = temp_saves("sowing-published-");
    let path = commons_persist::publish_file(
        dir.path(),
        "g0000000009-manual.tcesave",
        &info,
        &sections,
        commons_persist::DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    persist::load(&path, content())
        .map(|_| ())
        .map_err(|e| format!("{e}"))
}

/// The fields section with field `id`'s record of sown shares replaced by `shares`.
fn with_record_sown(bytes: &[u8], id: PermanentId, shares: &[f32]) -> Vec<u8> {
    let root = flatbuffers::root::<save::Fields>(bytes).expect("fields root");
    let mut fbb = FlatBufferBuilder::new();
    let crops: Vec<_> = root
        .crops()
        .map(|c| c.iter().map(|s| fbb.create_string(s)).collect())
        .unwrap_or_default();
    let crops = fbb.create_vector(&crops);
    let mut list = Vec::new();
    for f in root.fields().expect("fields") {
        let record: Vec<save::HarvestRecord> = f
            .record()
            .map(|r| r.iter().copied().collect())
            .unwrap_or_default();
        let record = fbb.create_vector(&record);
        let sown: Option<Vec<f32>> = if f.id() == id.get() {
            Some(shares.to_vec())
        } else {
            f.record_sown().map(|v| v.iter().collect())
        };
        let record_sown = sown.map(|v| fbb.create_vector(&v));
        let reserved = f.reserved();
        list.push(save::Field::create(
            &mut fbb,
            &save::FieldArgs {
                id: f.id(),
                household: f.household(),
                x_cm: f.x_cm(),
                y_cm: f.y_cm(),
                w_cm: f.w_cm(),
                h_cm: f.h_cm(),
                crop: f.crop(),
                stage: f.stage(),
                stage_since: f.stage_since(),
                work_h: f.work_h(),
                tended_h: f.tended_h(),
                ground: f.ground(),
                sown_day: f.sown_day(),
                sheaves_kg: f.sheaves_kg(),
                harvests: f.harvests(),
                clear_h_per_ha: f.clear_h_per_ha(),
                broken: f.broken(),
                holder: f.holder(),
                holder_settlement: f.holder_settlement(),
                leased: f.leased(),
                lease_since: f.lease_since(),
                lease_until: f.lease_until(),
                lease_share: f.lease_share(),
                water_mm: f.water_mm(),
                need_mm: f.need_mm(),
                got_mm: f.got_mm(),
                fast_n: f.fast_n(),
                slow_n: f.slow_n(),
                supply_n: f.supply_n(),
                record: Some(record),
                last_flood_depth_cm: f.last_flood_depth_cm(),
                submerged_days: f.submerged_days(),
                reserved,
                left_by: f.left_by(),
                home_known: f.home_known(),
                home_kg: f.home_kg(),
                sown_share: f.sown_share(),
                record_sown,
            },
        ));
    }
    let list = fbb.create_vector(&list);
    let out = save::Fields::create(
        &mut fbb,
        &save::FieldsArgs {
            crops: Some(crops),
            fields: Some(list),
        },
    );
    fbb.finish(out, None);
    fbb.finished_data().to_vec()
}

/// Scene 9: a save is refused, never repaired, when a field that is not sown is part-sown, a
/// share is outside (0, 1] or not finite, a record of sown shares is not as long as the record
/// of harvests or holds a share outside (0, 1], or a save from before 229 holds any of them.
#[test]
fn a_save_part_sown_where_it_cannot_be_is_refused() {
    let mut sim = load();
    let (_, id) = farm(&sim);
    part_sown(&mut sim, id, 0.4, 119, true);
    sim.advance_minutes(7 * 24 * 60).expect("lives");
    assert!(field(&sim, id).sown_share < 1.0, "a share kept");
    let current = civ_schema::SAVE_SCHEMA_VERSION;
    let same = |b: &[u8]| b.to_vec();
    assert_eq!(loads(&mut sim, current, same), Ok(()));
    // And in a save of 229, which brought it (its people as before the crowding calculation),
    // and of 230 (the crowding calculation's, before ferry stage 2's holds).
    assert_eq!(loads(&mut sim, persist::SCHEMA_V229, same), Ok(()));
    assert_eq!(loads(&mut sim, persist::SCHEMA_V230, same), Ok(()));
    // A kept share in a save from before 229 (each version this build reads after 221).
    for v in [
        persist::SCHEMA_V222,
        persist::SCHEMA_V225,
        persist::SCHEMA_V226,
        persist::SCHEMA_V227,
        persist::SCHEMA_V228,
    ] {
        let err = loads(&mut sim, v, same).expect_err("refused");
        assert!(err.contains("part-sown"), "{v}: {err}");
    }
    let set = |sim: &mut Sim, edit: &dyn Fn(&mut Field)| {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == id {
                edit(f);
            }
        }
    };
    let kept = field(&sim, id);
    // Part-sown but not sown.
    for stage in [FieldStage::Prepared, FieldStage::Fallow, FieldStage::Reaped] {
        set(&mut sim, &|f| f.stage = stage);
        let err = loads(&mut sim, current, same).expect_err("refused");
        assert!(err.contains("part-sown but not sown"), "{stage:?}: {err}");
    }
    set(&mut sim, &|f| f.stage = kept.stage);
    // Shares that are no share.
    for share in [0.0, -0.5, 1.5, f32::NAN, f32::INFINITY] {
        set(&mut sim, &|f| f.sown_share = share);
        let err = loads(&mut sim, current, same).expect_err("refused");
        assert!(err.contains("sown share"), "{share}: {err}");
    }
    set(&mut sim, &|f| f.sown_share = kept.sown_share);
    assert_eq!(loads(&mut sim, current, same), Ok(()));
    // A harvest record of the field, part-sown: written beside the record, and read back.
    set(&mut sim, &|f| {
        f.soil.record.push(civ_land::HarvestRecord {
            year: 0,
            kg_per_ha: 700.0,
            limit: civ_land::Limit::Season,
            sown_share: 0.5,
        })
    });
    assert_eq!(loads(&mut sim, current, same), Ok(()));
    let n = field(&sim, id).soil.record.len();
    // Before 229 there were none.
    let err = loads(&mut sim, persist::SCHEMA_V226, same).expect_err("refused");
    assert!(err.contains("part-sown"), "{err}");
    set(&mut sim, &|f| f.sown_share = 1.0);
    let err = loads(&mut sim, persist::SCHEMA_V226, same).expect_err("refused");
    assert!(err.contains("harvests part-sown"), "{err}");
    set(&mut sim, &|f| f.sown_share = kept.sown_share);
    // A record of shares longer or shorter than the record.
    for len in [n - 1, n + 1] {
        let err = loads(&mut sim, current, |b| {
            with_record_sown(b, id, &vec![0.5; len])
        })
        .expect_err("refused");
        assert!(err.contains("sown shares for"), "{len}: {err}");
    }
    // A share in it that is no share.
    for share in [0.0, 1.5, f32::NAN] {
        let mut shares = vec![1.0; n];
        shares[n - 1] = share;
        let err =
            loads(&mut sim, current, |b| with_record_sown(b, id, &shares)).expect_err("refused");
        assert!(err.contains("a harvest sown on a share"), "{share}: {err}");
    }
    let mut shares = vec![1.0; n];
    shares[n - 1] = 0.25;
    assert_eq!(
        loads(&mut sim, current, |b| with_record_sown(b, id, &shares)),
        Ok(())
    );
}
