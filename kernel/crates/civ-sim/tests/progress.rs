//! What the world has found, uses and lost (wire 1.124; breadth first, slice B04): every
//! technique anyone knows is told once, with who truly brought or found it; one nobody knows any
//! more is told as lost; what a household could find now comes with its expected hours, and the
//! hours put into trying are counted; machines and settlements are described by what stands; and
//! a save of an older release answers too.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::person::KnowSource;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::wire;
use civ_sim::frames::facts::{Row, rows};
use civ_sim::frames::progress::{Technique, progress_response, techniques};
use civ_sim::{NewWorld, Sim, look, persist};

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

/// The core content with drying found by nearly every hour's trying, as the discovery scenes'.
fn quick_drying() -> ContentRegistry {
    let mut c = content().clone();
    let t = c
        .catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    c.catalog.techniques[t].e50_h = 0.05;
    // Food spoiling is the one trouble tried at here, as it was the only one there was before slice
    // B06: the others, and trying for its own sake, have scenes of their own (`trying.rs`).
    for d in &mut c.catalog.techniques {
        d.answers = Default::default();
    }
    let k = &mut c.people.params.knowledge.trying;
    (k.curious_share, k.blind_share) = (0.0, 0.0);
    c
}

fn world(content: &ContentRegistry) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Progress".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates")
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect(id)
}

fn technique(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.technique_index(id).expect(id)
}

/// The first household of two or more, by id.
fn a_household(sim: &Sim) -> (PermanentId, Vec<PermanentId>) {
    sim.people()
        .households
        .iter()
        .filter(|(_, h)| h.members.len() >= 2)
        .map(|(_, h)| (h.id, h.members.clone()))
        .min()
        .expect("a household")
}

/// Gives household `h` `amount` more of good `id`.
fn give(sim: &mut Sim, h: PermanentId, id: &str, amount: f64) {
    let g = good(sim, id);
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores[g] += amount;
        }
    }
}

fn told(sim: &Sim, t: usize) -> Technique {
    let mut of: Vec<Technique> = techniques(sim)
        .into_iter()
        .filter(|x| x.technique == t)
        .collect();
    assert_eq!(of.len(), 1, "told once");
    of.remove(0)
}

fn fact<'r>(rows: &'r [Row], key: &str) -> Option<&'r Row> {
    rows.iter().find(|r| r.key == key)
}

/// The progress as a client reads it.
fn read<R>(sim: &Sim, f: impl FnOnce(wire::Progress<'_>) -> R) -> R {
    let bytes = progress_response(sim);
    let r = civ_schema::flatbuffers::root::<wire::Response<'_>>(&bytes).expect("a response");
    f(r.body_as_progress().expect("the progress"))
}

/// Everyone in the world who knows technique `t`.
fn knowers(sim: &Sim, t: usize) -> u32 {
    sim.people()
        .people
        .iter()
        .filter(|(_, p)| p.knows(t))
        .count() as u32
}

/// Every technique anyone knows is told exactly once, how many know it is how many do, and who
/// is told to have first known it is whom that settlement's record names.
fn told_truly(sim: &Sim) {
    let all = techniques(sim);
    let mut seen: Vec<usize> = all.iter().map(|t| t.technique).collect();
    seen.sort_unstable();
    let before = seen.len();
    seen.dedup();
    assert_eq!(seen.len(), before, "each technique once");
    for (t, def) in sim.rules().catalog.techniques.iter().enumerate() {
        let n = knowers(sim, t);
        let row = all.iter().find(|x| x.technique == t);
        if n > 0 {
            assert_eq!(row.map(|x| x.known_by), Some(n), "{}", def.name);
        }
        let first = sim
            .people()
            .knowledge
            .iter()
            .find(|e| usize::from(e.technique) == t);
        assert_eq!(
            row.and_then(|x| x.first.as_ref())
                .map(|e| (e.person, e.at, e.settlement)),
            first.map(|e| (e.person, e.at, e.settlement)),
            "{}",
            def.name
        );
    }
    let sent = read(sim, |p| {
        let list = p.techniques().expect("techniques");
        (0..list.len())
            .map(|i| usize::from(list.get(i).technique()))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        sent,
        all.iter().map(|t| t.technique).collect::<Vec<_>>(),
        "sent in the order first known"
    );
}

#[test]
fn every_known_technique_is_told_once_with_its_true_finder_and_a_lost_one_as_lost() {
    let variant = quick_drying();
    let mut sim = world(&variant);
    told_truly(&sim);
    let emmer = technique(&sim, "core:technique/emmer_growing");
    assert_eq!(told(&sim, emmer).origin, wire::Origin::Brought);
    let latest = read(&sim, |p| p.latest().map_or(0, |l| l.len()));
    assert_eq!(latest, 0, "what founders brought is no find");

    // A household with meat spoiling tries, and one of it finds drying.
    let drying = technique(&sim, "core:technique/drying");
    let (home, members) = a_household(&sim);
    give(&mut sim, home, "core:good/meat", 150.0);
    give(&mut sim, home, "core:good/firewood", 60.0);
    for _ in 0..20 {
        sim.advance_minutes(6 * 60).expect("advances");
        if knowers(&sim, drying) > 0 {
            break;
        }
    }
    told_truly(&sim);
    let found = told(&sim, drying);
    assert_eq!(found.origin, wire::Origin::Found);
    let finder = found.first.expect("its record").person;
    assert!(members.contains(&finder), "of the household with the meat");
    assert_eq!(
        sim.people()
            .person(finder)
            .and_then(|p| p.know(drying))
            .map(|k| k.source),
        Some(KnowSource::Found),
        "the one who worked it out"
    );
    let name = sim.people().name_of(finder);
    let (words, latest) = read(&sim, |p| {
        let list = p.techniques().expect("techniques");
        let row = (0..list.len())
            .map(|i| list.get(i))
            .find(|t| usize::from(t.technique()) == drying)
            .expect("drying");
        assert_eq!(row.person(), finder.get());
        assert_eq!(row.person_name(), Some(name.as_str()));
        assert_eq!(row.lost_minute(), -1);
        let latest = p.latest().expect("latest");
        (
            row.words().unwrap_or_default().to_owned(),
            latest.get(0).words().unwrap_or_default().to_owned(),
        )
    });
    assert!(
        words.starts_with(&format!("Worked out by {name} at ")),
        "{words}"
    );
    assert!(latest.contains(&format!("{name} of ")), "{latest}");

    // The hours that found it are counted, for them, their household and the world.
    let person = rows(&sim, wire::FactSubject::Person, finder.get()).expect("rows");
    let tried = fact(&person, "trying.hours").expect("their hours");
    assert_eq!(tried.unit, "h");
    assert!(
        tried.value.parse::<f64>().expect("a number") > 0.0,
        "{tried:?}"
    );

    // The observer teaches one person the rotary quern; when they die, it is lost with them.
    let rotary = technique(&sim, "core:technique/rotary_quern");
    let already = knowers(&sim, rotary);
    assert_eq!(already, 0, "nobody knows it yet");
    let pupil = *members.iter().find(|m| **m != finder).expect("another");
    sim.introduce_technique(pupil, "core:technique/rotary_quern", false)
        .expect("introduced");
    told_truly(&sim);
    let taught = told(&sim, rotary);
    assert_eq!((taught.origin, taught.lost), (wire::Origin::Observer, None));
    let at = sim.now().minutes();
    sim.die_for_tests(pupil);
    told_truly(&sim);
    let lost = told(&sim, rotary);
    assert_eq!((lost.known_by, lost.known_in, lost.lost), (0, 0, Some(at)));
    let newest = read(&sim, |p| {
        let e = p.latest().expect("latest").get(0);
        (usize::from(e.technique()), e.lost())
    });
    assert_eq!(newest, (rotary, true), "the loss is the latest news");

    // Hours are kept by person only of the living: the finder's join one sum for the world.
    let world = |sim: &Sim| -> f64 { sim.people().trying.hours() };
    let before = world(&sim);
    assert!(sim.people().trying.of(finder).next().is_some());
    sim.die_for_tests(finder);
    assert!(sim.people().trying.of(finder).next().is_none());
    assert_eq!(sim.people().trying.hours_of(finder), 0.0);
    assert!((world(&sim) - before).abs() < 1e-9, "no hour is lost");
    let techniques = sim.rules().catalog.techniques.len();
    let living = sim.people().people.iter().count();
    assert!(sim.people().trying.all().count() <= (living + 1) * techniques);
    let gone = rows(&sim, wire::FactSubject::Person, finder.get()).expect("rows");
    assert!(fact(&gone, "trying.hours").is_none(), "{gone:?}");
}

#[test]
fn an_hour_of_work_that_could_find_several_techniques_is_counted_once() {
    // Raising huts could find several techniques: told toward each, its hours are still those
    // worked.
    let mut sim = world(content());
    let jointed = technique(&sim, "core:technique/jointed_frame");
    let everyone: Vec<PermanentId> = sim.people().people.iter().map(|(_, p)| p.id).collect();
    for p in everyone {
        sim.introduce_technique(p, "core:technique/jointed_frame", false)
            .expect("introduced");
    }
    sim.advance_minutes(20 * 24 * 60).expect("advances");
    let trying = &sim.people().trying;
    let build = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/build_hut")
        .expect("raising a hut");
    let builder = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p.id)
        .find(|p| {
            let by_building = trying.of(*p).filter(|(t, _)| {
                let def = &sim.rules().catalog.techniques[usize::from(*t)];
                def.tried_in.contains(&build)
            });
            by_building.count() >= 2
        })
        .expect("someone whose raising could find two techniques or more");
    let toward: Vec<(u16, f64)> = trying.of(builder).collect();
    assert!(toward.iter().all(|(t, _)| usize::from(*t) != jointed));
    let hours = trying.hours_of(builder);
    let most = toward.iter().map(|x| x.1).fold(0.0, f64::max);
    let summed: f64 = toward.iter().map(|x| x.1).sum();
    assert!(hours + 1e-9 >= most, "{hours} spent, {toward:?}");
    assert!(
        hours + most / 2.0 < summed,
        "an hour toward several is one hour: {hours} spent, {toward:?}"
    );
    let person = rows(&sim, wire::FactSubject::Person, builder.get()).expect("rows");
    let row = fact(&person, "trying.hours").expect("their hours");
    let told: f64 = row.value.parse().expect("a number");
    assert!((told - hours).abs() <= 0.51, "{hours} told as {row:?}");
    assert!(row.why.contains("counts toward each"), "{row:?}");
    // The world's are its people's.
    let all: f64 = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| trying.hours_of(p.id))
        .sum();
    assert!(trying.hours() + 1e-9 >= all);
}

#[test]
fn a_household_is_told_it_could_try_at_what_answers_nothing_once_it_does_the_work() {
    // Trying for curiosity's sake is at the work a household does (slice B06).
    let mut variant = content().clone();
    let t = variant
        .catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    let gather = variant
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/gather_wood")
        .expect("gathering");
    let d = &mut variant.catalog.techniques[t];
    (d.answers_spoilage, d.answers) = (Vec::new(), Default::default());
    (d.needs, d.tried_in) = (Vec::new(), vec![gather]);
    let mut sim = world(&variant);
    let (home, _) = a_household(&sim);
    let why = |sim: &Sim| {
        let rows = rows(sim, wire::FactSubject::Household, home.get()).expect("rows");
        let row = fact(&rows, "find.core:technique/drying").expect("it could find drying");
        row.why.clone()
    };
    let before = why(&sim);
    assert!(!before.contains("trying in spare hours"), "{before}");
    let day = sim.now().day_index();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.tallies.worked(day, gather as u16, 2.0);
    }
    let after = why(&sim);
    assert!(after.contains("trying in spare hours"), "{after}");
}

#[test]
fn a_household_is_told_what_it_could_find_and_how_long_it_may_take() {
    let mut sim = world(content());
    let (home, members) = a_household(&sim);
    give(&mut sim, home, "core:good/firewood", 60.0);
    let ask = |sim: &Sim| rows(sim, wire::FactSubject::Household, home.get()).expect("rows");
    // It has no use to try at what it lacks the goods for, and hours are counted from none.
    let tried = ask(&sim);
    assert_eq!(fact(&tried, "trying.hours").expect("hours").value, "0");
    // Drying: anyone of an age to try could find it, in e50 / ln 2 hours on average, by the scale
    // the content sets (slice B06) and the world's pace.
    let drying = technique(&sim, "core:technique/drying");
    let ease = sim.people().find_ease(&sim.rules().people.knowledge);
    let e50 = sim.rules().catalog.techniques[drying].e50_h / ease;
    let row = fact(&ask(&sim), "find.core:technique/drying")
        .cloned()
        .expect("it could find drying");
    let hours: f64 = row.value.parse().expect("a number");
    assert!(
        (hours - e50 / std::f64::consts::LN_2).abs() < 0.6,
        "{row:?}"
    );
    assert_eq!(row.unit, "h");
    assert!(row.why.contains("trying in spare hours"), "{row:?}");
    // Once all of it know the technique there is nothing to find.
    for m in &members {
        sim.introduce_technique(*m, "core:technique/drying", false)
            .expect("introduced");
    }
    assert!(fact(&ask(&sim), "find.core:technique/drying").is_none());

    // The other pages: a settlement is described by what stands, and nobody's rows are an error.
    let place = sim.land().settlements[0].id;
    let here = rows(&sim, wire::FactSubject::Settlement, place.get()).expect("rows");
    assert_eq!(
        fact(&here, "stands").expect("a description").value,
        look::describe(&sim, place)
    );
    for subject in [
        wire::FactSubject::Person,
        wire::FactSubject::Household,
        wire::FactSubject::Firm,
        wire::FactSubject::Settlement,
        wire::FactSubject(99),
    ] {
        assert!(rows(&sim, subject, 0).is_err(), "{subject:?}");
        assert!(rows(&sim, subject, u64::MAX).is_err(), "{subject:?}");
    }
}

#[test]
fn a_settlement_is_described_by_the_walls_and_machines_that_stand_there() {
    let mut sim = world(content());
    let place = sim.land().settlements[0].id;
    assert_eq!(
        look::describe(&sim, place),
        "No finished building stands; no machine stands."
    );
    sim.advance_minutes(60 * 24 * 60).expect("advances");
    let (home, _) = a_household(&sim);
    // Two wheels and a half: the half built does not stand. No race turns them.
    give(&mut sim, home, "core:good/water_wheel", 2.5);
    let engine = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/road_engine")
        .expect("a road engine");
    let cart = sim.allocate_id_for_tests();
    let land = sim.land_mut_for_tests();
    land.carts.list.push(civ_land::boats::Boat {
        id: cart,
        vehicle: engine as u16,
        owner: home,
        at: 0,
        made: 1,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    land.carts.changed();
    let words = look::describe(&sim, place);
    assert!(words.starts_with("Walls of wattle and daub ("), "{words}");
    // Each finished building is told by what it is, with how many there are.
    let mut kinds: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    let catalog = &sim.rules().catalog;
    for b in &sim.land().buildings {
        let lives_in = || {
            sim.people()
                .household(b.household)
                .and_then(|h| h.settlement)
        };
        if b.finished() && b.standing() && b.settlement.or_else(lives_in) == Some(place) {
            let i = catalog
                .building_index(&b.spec.program)
                .expect("its program");
            *kinds
                .entry(catalog.buildings[i].name.to_lowercase())
                .or_default() += 1;
        }
    }
    assert!(!kinds.is_empty(), "{words}");
    for (kind, n) in &kinds {
        assert!(words.contains(&format!("{kind} ({n})")), "{words}");
    }
    assert!(words.contains("2 water wheels"), "{words}");
    assert!(words.contains("1 road engine"), "{words}");
    let of = |key: &str| {
        look::installed(&sim, None)
            .into_iter()
            .find(|m| m.key == key)
            .map(|m| (m.standing, m.in_use))
    };
    assert_eq!(of("core:good/water_wheel"), Some((2, Some(0))));
    assert_eq!(of("core:vehicle/road_engine"), Some((1, Some(0))));
    assert!(
        look::installed(&sim, Some(home)).is_empty(),
        "a place with nobody has nothing"
    );

    // The page's row for the place says what its own description does.
    let sent = read(&sim, |p| {
        let row = p.places().expect("places").get(0);
        assert_eq!(row.settlement(), place.get());
        row.words().map(str::to_owned)
    });
    assert_eq!(sent, Some(words));

    // The map's building and vehicle rows say the same.
    let bytes = civ_sim::frames::buildings::buildings_response(&sim);
    let r = civ_schema::flatbuffers::root::<wire::Response<'_>>(&bytes).expect("a response");
    let list = r
        .body_as_buildings()
        .and_then(|b| b.buildings())
        .expect("buildings");
    let first = (0..list.len())
        .map(|i| list.get(i))
        .find(|b| b.household() == home.get());
    if let Some(b) = first {
        assert_eq!(b.walls(), Some("wattle and daub"));
        assert!(b.works());
        assert!(b.machines().unwrap_or_default().contains("2 water wheels"));
    }
    let bytes = civ_sim::frames::vehicles::vehicles_response(&sim);
    let r = civ_schema::flatbuffers::root::<wire::Response<'_>>(&bytes).expect("a response");
    let list = r
        .body_as_vehicles()
        .and_then(|b| b.vehicles())
        .expect("vehicles");
    let road = (0..list.len())
        .map(|i| list.get(i))
        .find(|v| v.id() == cart.get())
        .expect("the road engine");
    assert!(road.powered());
}

#[test]
fn a_save_of_an_older_release_tells_its_progress() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/schema-219-main-f619d501.tcesave");
    let sim = persist::load(&path, content()).expect("a schema 219 save loads");
    told_truly(&sim);
    assert!(!techniques(&sim).is_empty());
    let place = sim.land().settlements[0].id;
    // Its founders have begun their first eight huts and finished none.
    assert_eq!(sim.land().buildings.len(), 8);
    assert!(sim.land().buildings.iter().all(|b| !b.finished()));
    assert_eq!(
        look::describe(&sim, place),
        "No finished building stands; no machine stands."
    );
}
