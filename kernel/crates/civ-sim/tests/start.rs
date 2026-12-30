//! A world created with a start (the owner's decisions of 2026-12-10, item 10; brief
//! `docs/briefs/start-technology.md`, option (a), built as a candidate held until measured): its
//! founders bring the start's techniques besides the people profile's, and the skill of that work
//! to those who bring it, and nothing else: no goods but the movable tools known work needs, no
//! building, field or institution. A world without one is as it was. A save keeps the start, and
//! one whose start the loaded content lacks is refused, never given the profile's founders.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::knowledge::KnowledgeEventKind;
use civ_agents::person::KnowSource;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::SAVE_SCHEMA_VERSION;
use civ_sim::persist::{self, LoadError};
use civ_sim::{NewWorld, Rules, Sim, SimError};
use commons_persist::{DEFAULT_ZSTD_LEVEL, Limits, SaveDir, SaveKind, SnapshotReader};

const START: &str = "core:start/kilns_and_copper";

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

fn create(content: &ContentRegistry, start: &str) -> Result<Sim, SimError> {
    Sim::create_for_tests(
        &NewWorld {
            name: "Start".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: false,
            regime_id: String::new(),
            start_id: start.to_owned(),
            cultures: Vec::new(),
        },
        content,
        [7; 16],
    )
}

fn world(start: &str) -> Sim {
    let sim = create(content(), start).expect("generates");
    assert!(sim.founding_problem().is_none(), "both groups settle");
    sim
}

fn technique(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.technique_index(id).expect(id)
}

fn smithing(sim: &Sim) -> usize {
    sim.rules()
        .catalog
        .skill_index("core:skill/smithing")
        .expect("smithing")
}

/// The start the observer is told the world was created with (wire 1.123): its id and name.
fn told(sim: &Sim) -> (String, String) {
    use civ_schema::flatbuffers::{self, FlatBufferBuilder};
    let mut fbb = FlatBufferBuilder::new();
    let world = civ_sim::frames::world_info(&mut fbb, sim);
    fbb.finish(world, None);
    let w = flatbuffers::root::<civ_schema::wire::WorldInfo>(fbb.finished_data()).expect("decodes");
    (
        w.start_id().unwrap_or_default().to_owned(),
        w.start_name().unwrap_or_default().to_owned(),
    )
}

/// Each settlement's residents, by settlement.
fn residents(sim: &Sim) -> Vec<(PermanentId, Vec<PermanentId>)> {
    let mut out: Vec<(PermanentId, Vec<PermanentId>)> = Vec::new();
    for s in &sim.land().settlements {
        let mut people: Vec<PermanentId> = sim
            .people()
            .households
            .iter()
            .filter(|(_, h)| h.settlement == Some(s.id))
            .flat_map(|(_, h)| h.members.iter().copied())
            .collect();
        people.sort_unstable();
        out.push((s.id, people));
    }
    out
}

#[test]
fn a_world_without_a_start_is_as_it_was() {
    let sim = world("");
    let c = content();
    assert!(sim.meta().start_id.is_empty());
    // Its rules are the content's: the profile's founders alone, and no start's skill.
    assert_eq!(sim.rules().people, c.people.params);
    assert_eq!(Rules::of(c).people, c.people.params);
    assert!(sim.rules().people.knowledge.start_skills.is_empty());
    // Nobody knows what the profile does not give, and nobody brings smithing.
    let profile: Vec<usize> = c
        .people
        .params
        .knowledge
        .founders
        .iter()
        .map(|&(t, _)| t)
        .collect();
    let k = smithing(&sim);
    for (_, p) in sim.people().people.iter() {
        assert!(
            p.knows
                .iter()
                .all(|x| profile.contains(&usize::from(x.technique))),
            "{} knows only the profile's techniques",
            p.given
        );
        assert_eq!(p.skill(k), 0.0, "{} brings no smithing", p.given);
    }
    // Its save names no start (a world without one saves its meta as before).
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = sim;
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "none").expect("saves");
    let loaded = persist::load(&saved.path, c).expect("loads");
    assert!(loaded.meta().start_id.is_empty());
    assert_eq!(loaded.rules().people, c.people.params);
    // The observer is told of no start, before and after the save (wire 1.123).
    assert_eq!(told(&sim), (String::new(), String::new()));
    assert_eq!(told(&loaded), (String::new(), String::new()));
}

#[test]
fn a_start_grants_exactly_what_it_names_and_nothing_else() {
    let plain = world("");
    let sim = world(START);
    let (catalog, params) = (&sim.rules().catalog, &sim.rules().people);
    let start = content().start(START).expect("the core start");
    assert_eq!(sim.meta().start_id, START);
    let profile = &content().people.params.knowledge.founders;
    // The start's techniques follow the profile's, every draw of which is as before.
    assert_eq!(&params.knowledge.founders[..profile.len()], &profile[..]);
    assert_eq!(
        &params.knowledge.founders[profile.len()..],
        &start.founders[..]
    );
    let named: Vec<usize> = start.founders.iter().map(|&(t, _)| t).collect();
    let k = smithing(&sim);
    // The same people, in the same households, at the same places.
    assert_eq!(residents(&sim), residents(&plain));
    for (_, p) in sim.people().people.iter() {
        let q = plain.people().person(p.id).expect("the same founder");
        assert_eq!((p.born, p.pos), (q.born, q.pos));
        for (t, _) in catalog.techniques.iter().enumerate() {
            if named.contains(&t) {
                // Only what the start names is new, and it came with the founder.
                assert!(!q.knows(t));
                if let Some(x) = p.know(t) {
                    assert!(x.known && x.source == KnowSource::Founder, "{}", p.given);
                }
            } else {
                assert_eq!(p.knows(t), q.knows(t), "{} and technique {t}", p.given);
            }
        }
        // Skills as the same seed's, but smithing, which only those who bring smelting have.
        for (s, _) in catalog.skills.iter().enumerate() {
            if s != k {
                assert_eq!(p.skill(s), q.skill(s), "{} and skill {s}", p.given);
            }
        }
        let smelts = catalog
            .techniques
            .iter()
            .enumerate()
            .any(|(t, d)| d.domain == Some(k) && p.knows(t));
        assert_eq!(q.skill(k), 0.0);
        if p.skill(k) > 0.0 {
            assert!(smelts, "{} has smithing without its work", p.given);
            assert!(p.skill(k) <= 0.6 + 1e-6);
        }
    }
    // Every settlement brings at least one knower of each, recorded as brought by its founders.
    for (s, people) in residents(&sim) {
        for &t in &named {
            assert!(
                people
                    .iter()
                    .filter_map(|id| sim.people().person(*id))
                    .any(|p| p.knows(t)),
                "settlement {s:?} has a knower of {}",
                catalog.techniques[t].name
            );
            assert!(sim.people().known_in(s, t));
            assert!(sim.people().knowledge.iter().any(|e| e.settlement == s
                && usize::from(e.technique) == t
                && e.kind == KnowledgeEventKind::Known(KnowSource::Founder)));
        }
    }
    let smelting = technique(&sim, "core:technique/copper_smelting");
    let grown = params.family.independent_age;
    assert!(
        sim.people()
            .people
            .iter()
            .filter(|(_, p)| p.knows(smelting) && p.age_years(sim.now()) >= grown)
            .all(|(_, p)| p.skill(k) >= 0.2 - 1e-6),
        "a grown smelter brings the start's smithing"
    );
    // Households hold what they did, but movable tools the start's work needs: no ore, metal,
    // food or fixed works.
    let mut more_tools = 0;
    for (_, h) in sim.people().households.iter() {
        let g = plain.people().household(h.id).expect("the same household");
        for (i, (a, b)) in h.stores.iter().zip(&g.stores).enumerate() {
            if (a - b).abs() < 1e-9 {
                continue;
            }
            let good = &catalog.goods[i];
            let tool = good.tool.as_ref().expect("only tools differ");
            assert!(!tool.fixed, "{} is built, not brought", good.name);
            assert!(a > b, "{} is more, never less", good.name);
            more_tools += 1;
        }
    }
    // The core start's work needs no movable tool the profile's does not (its recipes need none
    // but the kiln, which is built where it stands): its households hold what the same seed's do.
    assert_eq!(more_tools, 0);
    let kiln = catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/kiln")
        .expect("the kiln");
    assert!(
        sim.people()
            .households
            .iter()
            .all(|(_, h)| h.stores[kiln] == 0.0),
        "nobody brings a kiln"
    );
    // No building, field, plot, workshop or polity is made by the start.
    assert_eq!(sim.land().buildings.len(), plain.land().buildings.len());
    assert_eq!(sim.land().fields.len(), plain.land().fields.len());
    assert_eq!(sim.land().plots.len(), plain.land().plots.len());
    assert_eq!(sim.people().firms.len(), plain.people().firms.len());
    assert_eq!(sim.people().polities.len(), plain.people().polities.len());
    // The same seed and start give the same world again.
    let again = world(START);
    assert_eq!(
        persist::encode_sections(&again)
            .iter()
            .filter(|s| s.tag != persist::SECTION_META)
            .map(|s| s.bytes.clone())
            .collect::<Vec<_>>(),
        persist::encode_sections(&sim)
            .iter()
            .filter(|s| s.tag != persist::SECTION_META)
            .map(|s| s.bytes.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn an_unknown_start_is_refused_before_the_world_is_made() {
    let err = create(content(), "core:start/bronze_age").expect_err("no such start");
    assert!(
        matches!(&err, SimError::UnknownStart(id) if id == "core:start/bronze_age"),
        "{err}"
    );
}

#[test]
fn a_save_keeps_its_start_and_one_whose_start_is_missing_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = world(START);
    sim.advance_minutes(24 * 60).expect("lives a day");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "start").expect("saves");

    // Save, load and save again: the start is kept and every section is as it was.
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.meta().start_id, START);
    assert_eq!(loaded.rules().people, sim.rules().people);
    let again = persist::encode_sections(&loaded);
    for (a, b) in persist::encode_sections(&sim).iter().zip(&again) {
        assert_eq!((a.tag, a.index), (b.tag, b.index));
        assert!(a.bytes == b.bytes, "section {} {} is kept", a.tag, a.index);
    }
    let info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    assert_eq!(info.schema_version, SAVE_SCHEMA_VERSION);
    // A save of schema 227 (the start, before founding cultures) keeps it too.
    let mut v227 = info.clone();
    v227.schema_version = persist::SCHEMA_V227;
    let old = tempfile::tempdir().expect("tempdir");
    let path = commons_persist::publish_file(
        old.path(),
        "g0000000001-manual.tcesave",
        &v227,
        &persist::encode_sections(&sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let from_227 = persist::load(&path, content()).expect("a 227 save loads");
    assert_eq!(from_227.meta().start_id, START);
    assert_eq!(from_227.rules().people, sim.rules().people);
    // And one of schema 228 (the cultures, before a share sown at the window's close was kept).
    let mut v228 = info.clone();
    v228.schema_version = persist::SCHEMA_V228;
    let path = commons_persist::publish_file(
        old.path(),
        "g0000000002-manual.tcesave",
        &v228,
        &persist::encode_sections(&sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let from_228 = persist::load(&path, content()).expect("a 228 save loads");
    assert_eq!(from_228.meta().start_id, START);
    assert_eq!(from_228.rules().people, sim.rules().people);
    // The observer is told the start by id and name, as made and as loaded (wire 1.123).
    let named = (START.to_owned(), "Kilns and copper".to_owned());
    assert_eq!(told(&sim), named);
    assert_eq!(told(&loaded), named);
    assert_eq!(told(&from_227), named);

    // Families the observer sends after loading draw the same set, as people of the wider world.
    let before: Vec<PermanentId> = loaded.people().people.iter().map(|(_, p)| p.id).collect();
    loaded.send_families_to_hearth(20);
    let (catalog, k) = (&loaded.rules().catalog, smithing(&loaded));
    let start = content().start(START).expect("the core start");
    let came: Vec<_> = loaded
        .people()
        .people
        .iter()
        .filter(|(_, p)| !before.contains(&p.id))
        .map(|(_, p)| p)
        .collect();
    assert!(!came.is_empty());
    assert!(
        came.iter()
            .any(|p| start.founders.iter().any(|&(t, _)| p.knows(t))),
        "someone sent knows the start's work"
    );
    for p in &came {
        let smelts = catalog
            .techniques
            .iter()
            .enumerate()
            .any(|(t, d)| d.domain == Some(k) && p.knows(t));
        assert!(p.skill(k) == 0.0 || smelts, "{}", p.given);
    }

    // Content without the start: the save is refused, saying why, and the browser says so.
    let mut lacking = content().clone();
    lacking.starts.retain(|s| s.id != START);
    let err = match persist::load(&saved.path, &lacking) {
        Ok(_) => panic!("a save whose start is missing is refused"),
        Err(e) => e,
    };
    assert!(matches!(err, LoadError::Incompatible(_)), "{err}");
    let why = err.to_string();
    assert!(
        why.contains(START) && why.contains("does not have"),
        "{why}"
    );
    let summary = persist::describe(&saved.path, &lacking);
    assert!(!summary.compatible);
    assert!(summary.note.contains(START), "{}", summary.note);
    assert!(persist::describe(&saved.path, content()).compatible);
}

#[test]
fn a_save_from_before_starts_loads_as_a_world_without_one() {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = world("");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old").expect("saves");
    let mut info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    let sections = persist::encode_sections(&sim);
    // Schema 225, and 226 (the fixed-wage candidate's agreements), the last before a world kept
    // its start, 227 (the start, before founding cultures), 228 (the cultures, before a share
    // sown at the window's close was kept), 229 (the share sown, before the crowding
    // calculation's two slots of an impression), 230 (the two slots, before ferry stage 2's
    // holds), 231 (the holds, before a sewer's leaked mass), 232 (the leaked mass, before the rows
    // people and households stand in), 234 (the rows, before the deposit rules laid were counted)
    // 235 (the count, before a day's work of the drives was kept), 236 (that work, before
    // households' tallies), 237 (the tallies, before the crop of each harvest), 240 (that crop,
    // before laws and elections long over kept counts), 241 (the counts, before a day under way was
    // kept), 242 (that day, before what a place has practised was kept) and 243 (that practice,
    // before a world could be made from a labelled scenario) of this world made without one: each
    // loads, with no start, and is saved again at the current schema.
    for version in [
        persist::SCHEMA_V225,
        persist::SCHEMA_V226,
        persist::SCHEMA_V227,
        persist::SCHEMA_V228,
        persist::SCHEMA_V229,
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
        let mut loaded = persist::load(&path, content())
            .unwrap_or_else(|e| panic!("a {version} save loads: {e}"));
        assert!(loaded.meta().start_id.is_empty(), "schema {version}");
        assert_eq!(loaded.scenario_mark(), None, "schema {version}");
        assert_eq!(loaded.rules().people, content().people.params);
        assert!(loaded.is_dirty(), "an older save is saved again");
        let resaved = persist::save(&mut loaded, &saves, SaveKind::Manual, "again").expect("saves");
        let header = SnapshotReader::open_file(&resaved.path, Limits::default())
            .expect("opens")
            .info()
            .clone();
        assert_eq!(header.schema_version, SAVE_SCHEMA_VERSION);
    }
    // Nothing past this build's schema, nor a number claimed by work not in it, is guessed at: each
    // is refused. (230, the number this start held before it was taken as 227, is now the
    // crowding calculation's, and loads above; 231 is ferry stage 2's holds, 232 a sewer's leaked
    // mass, 234 the rows people and households stand in, 235 the deposit rules laid, 236 a day's
    // work of the drives, 237 households' tallies, 240 the crop of each harvest, 241 laws and
    // elections long over, 242 a day under way and 243 what a place has practised, and all load
    // above.)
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
