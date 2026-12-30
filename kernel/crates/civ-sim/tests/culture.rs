//! Culture priors for founding groups (the owner's decisions of 2026-12-10, item 10; brief
//! `docs/briefs/culture-priors.md`, option (a), built as a candidate held until measured): a group
//! created under one has its founders' values, norm endorsements and ideologies drawn about moved
//! priors, by each founder's own key, and nothing else differs. The prior is let go on the first
//! midnight: those born later draw about the content's mean, pulled toward their parents', and no
//! one carries a culture. A world without one is as it was. A save keeps which groups were created
//! under which culture, and one whose culture the loaded content lacks is refused.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Origin;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::SAVE_SCHEMA_VERSION;
use civ_sim::persist::{self, LoadError, agents};
use civ_sim::{NewWorld, Sim, SimError};
use commons_persist::{DEFAULT_ZSTD_LEVEL, Limits, SaveDir, SaveKind, SnapshotReader};

const CULTURE: &str = "core:culture/households_first";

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

fn create(content: &ContentRegistry, cultures: &[&str]) -> Result<Sim, SimError> {
    Sim::create_for_tests(
        &NewWorld {
            name: "Culture".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: false,
            regime_id: String::new(),
            start_id: String::new(),
            cultures: cultures.iter().map(|&c| c.to_owned()).collect(),
        },
        content,
        [7; 16],
    )
}

fn world(cultures: &[&str]) -> Sim {
    let sim = create(content(), cultures).expect("generates");
    assert!(sim.founding_problem().is_none(), "both groups settle");
    sim
}

/// Each settlement as the observer is told of it (wire 1.123): its id, and the culture its founding
/// group was created under by id and name, empty for none.
fn founded_by(sim: &Sim) -> Vec<(u64, String, String)> {
    use civ_schema::flatbuffers::{self, FlatBufferBuilder};
    use civ_schema::wire;
    let mut fbb = FlatBufferBuilder::new();
    let settlements = civ_sim::frames::people::settlement_briefs(&mut fbb, sim);
    let snapshot = wire::Snapshot::create(
        &mut fbb,
        &wire::SnapshotArgs {
            settlements: Some(settlements),
            ..Default::default()
        },
    );
    fbb.finish(snapshot, None);
    let decoded = flatbuffers::root::<wire::Snapshot>(fbb.finished_data()).expect("decodes");
    decoded
        .settlements()
        .expect("settlements")
        .iter()
        .map(|s| {
            (
                s.id(),
                s.founding_culture().unwrap_or_default().to_owned(),
                s.founding_culture_name().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

/// The sections of what people hold of values, norms and ideologies.
const HOLDINGS: &[commons_persist::SectionTag] = &[
    agents::SECTION_VALUES,
    agents::SECTION_NORMS,
    agents::SECTION_IDEOLOGIES,
];

/// Minutes from the world's start to one minute past its first midnight, when founders draw.
fn to_first_midnight(sim: &Sim) -> i64 {
    let now = sim.now().minutes();
    MINUTES_PER_DAY - now.rem_euclid(MINUTES_PER_DAY) + 1
}

/// Lives `sim` to one minute past its first midnight.
fn past_first_midnight(mut sim: Sim) -> Sim {
    let minutes = to_first_midnight(&sim);
    sim.advance_minutes(minutes).expect("lives to midnight");
    sim
}

/// Every section but `meta` (which holds the creation time and the cultures) and those `skip`
/// names.
fn sections(sim: &Sim, skip: &[commons_persist::SectionTag]) -> Vec<(String, u32, Vec<u8>)> {
    persist::encode_sections(sim)
        .into_iter()
        .filter(|s| s.tag != persist::SECTION_META && !skip.contains(&s.tag))
        .map(|s| (s.tag.to_string(), s.index, s.bytes))
        .collect()
}

/// The founders of each settlement, in settlement order.
fn founders(sim: &Sim) -> Vec<(PermanentId, Vec<PermanentId>)> {
    sim.land()
        .settlements
        .iter()
        .map(|s| {
            let people = sim
                .people()
                .records
                .values()
                .filter(|r| {
                    r.origin == Origin::Founder
                        && r.residence.first().and_then(|x| x.settlement) == Some(s.id)
                })
                .map(|r| r.id)
                .collect();
            (s.id, people)
        })
        .collect()
}

fn value(sim: &Sim, id: &str) -> u16 {
    sim.rules()
        .catalog
        .values
        .iter()
        .position(|v| v.id == id)
        .expect(id) as u16
}

fn norm(sim: &Sim, id: &str) -> u16 {
    sim.rules()
        .catalog
        .norms
        .iter()
        .position(|n| n.id == id)
        .expect(id) as u16
}

fn ideology(sim: &Sim, id: &str) -> u16 {
    sim.rules()
        .catalog
        .ideologies
        .iter()
        .position(|i| i.id == id)
        .expect(id) as u16
}

fn held(sim: &Sim, who: PermanentId, k: u16) -> f64 {
    f64::from(sim.people().values.get(who, k).expect("holds the value"))
}

fn moved(v: f64, offset: f64) -> f64 {
    (v.clamp(-0.999_999, 0.999_999).atanh() + offset).tanh()
}

fn logit(p: f64) -> f64 {
    (p / (1.0 - p)).ln()
}

#[test]
fn a_world_without_a_culture_is_as_it_was() {
    let plain = world(&[]);
    let named_none = world(&["", ""]);
    assert!(plain.meta().cultures.is_empty());
    assert!(named_none.meta().cultures.is_empty());
    assert!(plain.people().founding_priors.is_empty());
    assert!(named_none.people().founding_priors.is_empty());
    assert_eq!(sections(&named_none, &[]), sections(&plain, &[]));
    // So after its first midnight, when founders draw what they hold.
    let (plain, named_none) = (past_first_midnight(plain), past_first_midnight(named_none));
    assert_eq!(sections(&named_none, &[]), sections(&plain, &[]));
    // Its save names no culture, and loads as a world without one.
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = plain;
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "none").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert!(loaded.meta().cultures.is_empty());
    assert!(loaded.people().founding_priors.is_empty());
}

#[test]
fn a_prior_shifts_its_founders_draws_by_what_it_names_and_nothing_else() {
    let culture = content().culture(CULTURE).expect("the core culture");
    let plain = world(&[]);
    let sim = world(&["", CULTURE]);
    let groups = founders(&sim);
    assert_eq!(groups, founders(&plain), "the same founders");
    assert_eq!(groups.len(), 2);
    assert_eq!(sim.meta().cultures, vec![(groups[1].0, CULTURE.to_owned())]);
    // Before the first midnight the worlds are the same but for the prior waiting to be drawn
    // (and any norm a founder was asked to abide by before then, drawn under it).
    assert_eq!(sections(&sim, HOLDINGS), sections(&plain, HOLDINGS));
    assert_eq!(sim.people().founding_priors.len(), 1);
    assert_eq!(sim.people().founding_priors[0].founders, groups[1].1);
    assert_eq!(sim.people().founding_priors[0].prior, culture.prior);

    let (plain, sim) = (
        past_first_midnight(plain),
        past_first_midnight(world(&["", CULTURE])),
    );
    // Every founder has drawn, and the prior is let go: nothing keeps it.
    assert!(sim.people().founding_priors.is_empty());
    // Nothing differs but what founders hold of values, norms and ideologies: no person, skill,
    // knowledge, good, building, field, polity or record.
    assert_eq!(sections(&sim, HOLDINGS), sections(&plain, HOLDINGS));

    let autonomy = value(&sim, "core:value/autonomy");
    let binds = norm(&sim, "core:norm/gathering_binds");
    let own_say = ideology(&sim, "core:ideology/own_say");
    let (values, norms, ideas) = (
        sim.rules().catalog.values.len() as u16,
        sim.rules().catalog.norms.len() as u16,
        sim.rules().catalog.ideologies.len() as u16,
    );
    let (mut more, mut fewer) = (0, 0);
    for (g, (_, people)) in groups.iter().enumerate() {
        for &who in people {
            let name = &sim.people().person(who).expect("a founder").given;
            // Values: the second group's autonomy moved by the prior's offset, the rest the same.
            for k in 0..values {
                let (a, b) = (held(&plain, who, k), held(&sim, who, k));
                if g == 1 && k == autonomy {
                    assert!((b - moved(a, 0.4)).abs() < 1e-5, "{name}: {a} {b}");
                } else {
                    assert_eq!(a, b, "{name} value {k}");
                }
            }
            // Norms: the endorsement of `gathering_binds` moved, never the belief of what others
            // do nor the threshold.
            for k in 0..norms {
                let a = *plain.people().norms.state(who, k).expect("a state");
                let b = *sim.people().norms.state(who, k).expect("a state");
                assert_eq!((a.expect, a.threshold), (b.expect, b.threshold), "{name}");
                if g == 1 && k == binds {
                    let want = logit(f64::from(a.endorse)) - 0.5;
                    let got = logit(f64::from(b.endorse));
                    assert!((got - want).abs() < 1e-4, "{name}: {want} {got}");
                } else {
                    assert_eq!(a.endorse, b.endorse, "{name} norm {k}");
                }
            }
            // Ideologies: a founder with no parents among them brings `own_say` by the prior's
            // share (one in four against one in ten), by the same draw: everyone who brought it
            // still does. A founding child takes up a parent's as any child does.
            for k in 0..ideas {
                let (a, b) = (
                    plain.people().ideologies.holds(who, k),
                    sim.people().ideologies.holds(who, k),
                );
                if g == 1 && k == own_say {
                    assert!(b || !a, "{name} keeps what the same draw brought");
                    more += usize::from(b && !a);
                    fewer += usize::from(a && !b);
                } else {
                    assert_eq!(a, b, "{name} ideology {k}");
                }
            }
        }
    }
    assert_eq!(fewer, 0);
    eprintln!("own_say: {more} more founders of the second group bring it");

    // The two groups overlap: some founder of the second group holds autonomy less dear than
    // some founder of the first.
    let of = |g: usize| -> Vec<f64> {
        groups[g]
            .1
            .iter()
            .map(|&w| held(&sim, w, autonomy))
            .collect()
    };
    let (first, second) = (of(0), of(1));
    let lowest = second.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = first.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!(lowest < highest, "the groups overlap: {lowest} {highest}");
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    eprintln!(
        "autonomy: first group {:.3} (n {}), second {:.3} (n {})",
        mean(&first),
        first.len(),
        mean(&second),
        second.len()
    );

    // The same choices again give the same world.
    let again = past_first_midnight(world(&["", CULTURE]));
    assert_eq!(sections(&again, &[]), sections(&sim, &[]));
}

#[test]
fn descendants_draw_about_the_content_and_take_after_their_parents_as_before() {
    let plain = past_first_midnight(world(&[]));
    let mut sim = past_first_midnight(world(&["", CULTURE]));
    let mut plain = plain;
    assert!(sim.people().founding_priors.is_empty());
    let groups = founders(&sim);
    let autonomy = value(&sim, "core:value/autonomy");
    // A founder of the second group with a partner of it gives birth in both worlds.
    let mother = groups[1]
        .1
        .iter()
        .copied()
        .find(|&w| {
            sim.people().person(w).is_some_and(|p| {
                p.sex == civ_agents::Sex::Female
                    && p.partner.is_some_and(|f| groups[1].1.contains(&f))
            })
        })
        .expect("a couple among the second group's founders");
    let father = sim.people().person(mother).and_then(|p| p.partner);
    let child = sim.give_birth_for_tests(mother).expect("born");
    assert_eq!(plain.give_birth_for_tests(mother), Some(child));
    // The child draws at the next midnight, about the content's mean and pulled toward its
    // parents' (heritability 0.5): half its parents' shift, never the culture's whole offset.
    sim.advance_minutes(MINUTES_PER_DAY).expect("lives a day");
    plain.advance_minutes(MINUTES_PER_DAY).expect("lives a day");
    let p = sim.people().person(child).expect("the child");
    assert_eq!((p.mother, p.father), (Some(mother), father));
    let record = &sim.people().records[&child];
    assert_eq!(record.origin, Origin::Born);
    let (a, b) = (held(&plain, child, autonomy), held(&sim, child, autonomy));
    assert!((b - moved(a, 0.5 * 0.4)).abs() < 1e-4, "{a} {b}");
    // Every other value of the child's is the same seed's.
    for k in 0..sim.rules().catalog.values.len() as u16 {
        if k != autonomy {
            assert_eq!(held(&plain, child, k), held(&sim, child, k));
        }
    }
    // Founders keep what they drew; nothing re-draws them under the culture now.
    for &w in &groups[1].1 {
        if sim.people().person(w).is_some() {
            assert!(sim.people().values.get(w, autonomy).is_some());
        }
    }
    assert!(sim.people().founding_priors.is_empty());
}

#[test]
fn an_unknown_culture_or_one_too_many_is_refused_before_the_world_is_made() {
    let err = create(content(), &["core:culture/nobody"]).expect_err("no such culture");
    assert!(
        matches!(&err, SimError::UnknownCulture(id) if id == "core:culture/nobody"),
        "{err}"
    );
    let err = create(content(), &[CULTURE, CULTURE, CULTURE]).expect_err("two groups");
    assert!(
        matches!(
            err,
            SimError::TooManyCultures {
                cultures: 3,
                groups: 2
            }
        ),
        "{err}"
    );
}

#[test]
fn a_save_keeps_its_cultures_and_one_whose_culture_is_missing_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");

    // Saved before the first midnight: loaded, its founders draw under the prior as an unbroken
    // run's do.
    let mut early = world(&["", CULTURE]);
    let unbroken = past_first_midnight(world(&["", CULTURE]));
    let saved = persist::save(&mut early, &saves, SaveKind::Manual, "early").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.meta().cultures, early.meta().cultures);
    assert_eq!(
        loaded.people().founding_priors,
        early.people().founding_priors
    );
    let minutes = to_first_midnight(&loaded);
    loaded.advance_minutes(minutes).expect("lives to midnight");
    assert!(loaded.people().founding_priors.is_empty());
    for tag in [
        agents::SECTION_VALUES,
        agents::SECTION_NORMS,
        agents::SECTION_IDEOLOGIES,
    ] {
        let of = |sim: &Sim| {
            persist::encode_sections(sim)
                .into_iter()
                .find(|s| s.tag == tag)
                .map(|s| s.bytes)
        };
        assert!(of(&loaded) == of(&unbroken), "section {tag} as unbroken");
    }

    // Saved after it: kept, every section as it was, and nothing given back to draw.
    let mut sim = unbroken;
    sim.advance_minutes(60).expect("lives an hour");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "late").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.meta().cultures, sim.meta().cultures);
    assert_eq!(loaded.meta().cultures.len(), 1);
    assert!(loaded.people().founding_priors.is_empty());
    // The observer is told which settlement's founding group was created under it, by id and
    // name, after the prior is let go and after loading (wire 1.123); the other, of none.
    let second = sim.meta().cultures[0].0.get();
    let told = founded_by(&sim);
    assert_eq!(told.len(), 2, "{told:?}");
    for (id, culture, name) in &told {
        if *id == second {
            assert_eq!(
                (culture.as_str(), name.as_str()),
                (CULTURE, "Households first")
            );
        } else {
            assert!(culture.is_empty() && name.is_empty(), "{told:?}");
        }
    }
    assert_eq!(founded_by(&loaded), told);
    for (a, b) in persist::encode_sections(&sim)
        .iter()
        .zip(&persist::encode_sections(&loaded))
    {
        assert_eq!((a.tag, a.index), (b.tag, b.index));
        assert!(a.bytes == b.bytes, "section {} {} is kept", a.tag, a.index);
    }
    let info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    assert_eq!(info.schema_version, SAVE_SCHEMA_VERSION);
    // A save of schema 228 (the cultures, before a share sown at the window's close was kept)
    // keeps them too.
    let mut v228 = info.clone();
    v228.schema_version = persist::SCHEMA_V228;
    let old = tempfile::tempdir().expect("tempdir");
    let path = commons_persist::publish_file(
        old.path(),
        "g0000000001-manual.tcesave",
        &v228,
        &persist::encode_sections(&sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let from_228 = persist::load(&path, content()).expect("a 228 save loads");
    assert_eq!(from_228.meta().cultures, sim.meta().cultures);
    assert_eq!(founded_by(&from_228), told);

    // Content without the culture: the save is refused, naming it and why, and the browser says
    // so.
    let mut lacking = content().clone();
    lacking.cultures.retain(|c| c.id != CULTURE);
    let err = match persist::load(&saved.path, &lacking) {
        Ok(_) => panic!("a save whose culture is missing is refused"),
        Err(e) => e,
    };
    assert!(matches!(err, LoadError::Incompatible(_)), "{err}");
    let why = err.to_string();
    assert!(
        why.contains(CULTURE) && why.contains("does not have"),
        "{why}"
    );
    let summary = persist::describe(&saved.path, &lacking);
    assert!(!summary.compatible);
    assert!(summary.note.contains(CULTURE), "{}", summary.note);
    assert!(persist::describe(&saved.path, content()).compatible);
    // A world without one loads with the same content.
    let mut plain = world(&[]);
    let saved = persist::save(&mut plain, &saves, SaveKind::Manual, "plain").expect("saves");
    assert!(persist::load(&saved.path, &lacking).is_ok());
    assert!(
        founded_by(&plain)
            .iter()
            .all(|(_, culture, name)| culture.is_empty() && name.is_empty())
    );
}

#[test]
fn a_save_from_before_cultures_loads_as_a_world_without_one() {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = world(&[]);
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old").expect("saves");
    let mut info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    let sections = persist::encode_sections(&sim);
    // Schemas 227 (the start, the last before cultures), 226 (the fixed-wage candidate's
    // agreements) and 225: each loads, with no culture, and is saved again at the current schema
    // (231, ferry stage 2's holds).
    for version in [
        persist::SCHEMA_V227,
        persist::SCHEMA_V226,
        persist::SCHEMA_V225,
    ] {
        info.schema_version = version;
        let old = tempfile::tempdir().expect("tempdir");
        let path = commons_persist::publish_file(
            old.path(),
            "g0000000001-manual.tcesave",
            &info,
            &sections,
            DEFAULT_ZSTD_LEVEL,
        )
        .expect("publishes")
        .path;
        let mut loaded = persist::load(&path, content()).expect("an older save loads");
        assert!(loaded.meta().cultures.is_empty(), "schema {version}");
        assert!(loaded.people().founding_priors.is_empty());
        assert!(loaded.is_dirty(), "an older save is saved again");
        let resaved = persist::save(&mut loaded, &saves, SaveKind::Manual, "again").expect("saves");
        let header = SnapshotReader::open_file(&resaved.path, Limits::default())
            .expect("opens")
            .info()
            .clone();
        assert_eq!(header.schema_version, SAVE_SCHEMA_VERSION);
    }
    // 231, the number culture priors held before they were taken as 228, is now the ferry's holds
    // (2026-12-18); it loads, as do 230 (the crowding calculation's two slots of an impression),
    // 232 (a sewer's leaked mass), 234 (the rows people and households stand in), 235 (the
    // deposit rules laid), 236 (a day's work of the drives), 237 (households' tallies), 240 (the
    // crop of each harvest), 241 (laws and elections long over), 242 (a day under way) and 243
    // (what a place has practised), and a
    // world made without cultures has none at any.
    for version in [
        persist::SCHEMA_V230,
        persist::SCHEMA_V231,
        persist::SCHEMA_V232,
        persist::SCHEMA_V234,
        persist::SCHEMA_V235,
        persist::SCHEMA_V236,
        persist::SCHEMA_V237,
        persist::SCHEMA_V240,
        persist::SCHEMA_V241,
        persist::SCHEMA_V242,
        persist::SCHEMA_V243,
        SAVE_SCHEMA_VERSION,
    ] {
        info.schema_version = version;
        let dir = tempfile::tempdir().expect("tempdir");
        let path = commons_persist::publish_file(
            dir.path(),
            "g0000000001-manual.tcesave",
            &info,
            &sections,
            DEFAULT_ZSTD_LEVEL,
        )
        .expect("publishes")
        .path;
        let loaded = persist::load(&path, content())
            .unwrap_or_else(|e| panic!("a {version} save loads: {e}"));
        assert!(loaded.meta().cultures.is_empty(), "schema {version}");
    }
    // Nothing past this build's schema, nor a number claimed by work not in it, is guessed at: each
    // is refused.
    for version in persist::SCHEMA_CLAIMED_ELSEWHERE
        .into_iter()
        .chain([SAVE_SCHEMA_VERSION + 1, SAVE_SCHEMA_VERSION + 2])
    {
        info.schema_version = version;
        let dir = tempfile::tempdir().expect("tempdir");
        let path = commons_persist::publish_file(
            dir.path(),
            "g0000000001-manual.tcesave",
            &info,
            &sections,
            DEFAULT_ZSTD_LEVEL,
        )
        .expect("publishes")
        .path;
        assert!(persist::load(&path, content()).is_err(), "schema {version}");
    }
}
