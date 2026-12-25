//! Discovery and the first new crafts (M3b slice N, ADR-0008 §3): people try at a problem at
//! home and may find a technique that answers it, a find the chronicle names by its kind; what is
//! found is used (dried meat keeps); a find needs what it needs at home; and the rotary quern, a
//! far technique, comes in practice from elsewhere, as the observer's introduction.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::ChronicleKind;
use civ_agents::history::FOUND_FIRST_ANYWHERE;
use civ_agents::person::KnowSource;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim};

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

/// The core content with drying found by nearly every hour's trying (half of those trying find
/// it in three minutes), and needing `needs` at home to try.
fn quick_drying(needs: Option<&str>) -> ContentRegistry {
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
    if let Some(id) = needs {
        let g = c.catalog.goods.iter().position(|g| g.id == id).expect(id);
        c.catalog.techniques[t].needs = vec![g];
    }
    c
}

fn world(content: &ContentRegistry, seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Finds".to_owned(),
            seed,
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

/// Gives the first household of two or more far more meat than it can eat before it spoils, and
/// firewood; its id and members.
fn stock_meat(sim: &mut Sim) -> (PermanentId, Vec<PermanentId>) {
    let (meat, firewood) = (good(sim, "core:good/meat"), good(sim, "core:good/firewood"));
    let pop = sim.people_mut_for_tests();
    let (_, h) = pop
        .households
        .iter_mut()
        .filter(|(_, h)| h.members.len() >= 2)
        .min_by_key(|(_, h)| h.id)
        .expect("a household");
    h.stores[meat] += 150.0;
    h.stores[firewood] += 60.0;
    (h.id, h.members.clone())
}

fn knowers(sim: &Sim, t: usize) -> Vec<PermanentId> {
    sim.people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.knows(t))
        .map(|p| p.id)
        .collect()
}

fn stores_of(sim: &Sim, household: PermanentId, g: usize) -> f64 {
    sim.people()
        .households
        .iter()
        .find(|(_, h)| h.id == household)
        .map_or(0.0, |(_, h)| h.stores[g])
}

#[test]
fn a_household_with_meat_spoiling_tries_finds_drying_and_dries_its_meat() {
    let variant = quick_drying(None);
    let mut sim = world(&variant, 3);
    let drying = technique(&sim, "core:technique/drying");
    assert!(knowers(&sim, drying).is_empty(), "nobody knows it at first");
    let (household, members) = stock_meat(&mut sim);
    let mut found = None;
    for _ in 0..20 {
        sim.advance_minutes(6 * 60).expect("advances");
        found = sim
            .people()
            .chronicle
            .iter()
            .find(|e| e.kind == ChronicleKind::TechniqueFound)
            .cloned();
        if found.is_some() {
            break;
        }
    }
    let found = found.expect("someone tried at the spoiling meat and found drying");
    let finder = found.people[0];
    assert!(
        members.contains(&finder),
        "a member of the household with the meat"
    );
    assert_eq!(found.number.round() as i64, FOUND_FIRST_ANYWHERE);
    let p = sim.people().person(finder).expect("alive");
    assert_eq!(p.know(drying).map(|k| k.source), Some(KnowSource::Found));
    assert!(p.tried.is_some(), "they had tried");
    // The settlement's record names the find.
    assert!(
        sim.people()
            .knowledge
            .iter()
            .any(|e| usize::from(e.technique) == drying && e.person == finder)
    );
    // And the household dries what would spoil.
    let dried = good(&sim, "core:good/dried_meat");
    let mut made = 0.0;
    for _ in 0..12 {
        sim.advance_minutes(6 * 60).expect("advances");
        made = stores_of(&sim, household, dried);
        if made > 0.0 {
            break;
        }
    }
    assert!(made > 0.0, "the household dried some of its meat");
}

#[test]
fn nobody_tries_toward_what_they_lack_the_means_for() {
    // Drying needs dried meat at home to try here: nobody has any, so nobody tries or finds it.
    let variant = quick_drying(Some("core:good/dried_meat"));
    let mut sim = world(&variant, 3);
    let drying = technique(&sim, "core:technique/drying");
    stock_meat(&mut sim);
    sim.advance_minutes(3 * 24 * 60).expect("advances");
    assert!(knowers(&sim, drying).is_empty());
    assert!(sim.people().people.iter().all(|(_, p)| p.tried.is_none()));
}

#[test]
fn the_observer_brings_in_the_rotary_quern_and_its_household_makes_one() {
    let mut sim = world(content(), 3);
    // After the founding rush: in a world's first weeks the eldest can spend every day on fields
    // and the first huts (in about one run in eight they made no quern in 30 days), which is
    // what they would do, but not what this tests.
    sim.advance_minutes(60 * 24 * 60).expect("advances");
    let rotary = technique(&sim, "core:technique/rotary_quern");
    let (stone, timber, quern) = (
        good(&sim, "core:good/stone"),
        good(&sim, "core:good/timber"),
        good(&sim, "core:good/rotary_quern"),
    );
    // The eldest adult of the first household learns it from the observer; the household has
    // stone and wood for one.
    let (household, who) = {
        let pop = sim.people();
        let now = sim.now();
        let (_, h) = pop
            .households
            .iter()
            .min_by_key(|(_, h)| h.id)
            .expect("a household");
        let who = h
            .members
            .iter()
            .filter_map(|m| pop.person(*m))
            .filter(|p| p.age_years(now) >= 18.0)
            .max_by(|a, b| a.age_years(now).total_cmp(&b.age_years(now)))
            .map(|p| p.id)
            .expect("an adult");
        (h.id, who)
    };
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[stone] += 60.0;
            h.stores[timber] += 10.0;
        }
    }
    sim.introduce_technique(who, "core:technique/rotary_quern", false)
        .expect("introduced");
    assert!(sim.people().person(who).is_some_and(|p| p.knows(rotary)));
    let mut has = 0.0;
    for _ in 0..30 {
        sim.advance_minutes(24 * 60).expect("advances");
        has = stores_of(&sim, household, quern);
        if has > 0.0 {
            break;
        }
    }
    assert!(has > 0.0, "the household made a rotary quern");
    // No other household wants one: none knows how to use it.
    let others: f64 = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| h.id != household)
        .map(|(_, h)| h.stores[quern])
        .sum();
    assert_eq!(others, 0.0);
}

/// What one who works at a modern craft knows beside a founder's work: the works, engines and
/// letters its techniques stand on (each scene names its own).
fn core(kind: &str, names: &[&str]) -> Vec<String> {
    names.iter().map(|n| format!("core:{kind}/{n}")).collect()
}

/// The eldest of the first household by id, and the household.
fn eldest(sim: &Sim) -> (PermanentId, PermanentId) {
    let (pop, now) = (sim.people(), sim.now());
    let (_, h) = pop
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .expect("a household");
    let who = h
        .members
        .iter()
        .filter_map(|m| pop.person(*m))
        .max_by(|a, b| a.age_years(now).total_cmp(&b.age_years(now)))
        .expect("a member");
    (h.id, who.id)
}

/// Whether the eldest of the first household finds `name` in `sessions` of eight hours at `work`,
/// knowing a founder's crafts and `knowing`, with ten kilograms of each of `goods` at home and
/// nothing else, a median find taking `e50_h` (as authored where `None`). They, their goods and
/// the odds are left as they were.
fn finds(
    sim: &mut Sim,
    name: &str,
    knowing: &[&str],
    goods: &[&str],
    work: &str,
    (e50_h, sessions): (Option<f64>, i64),
) -> bool {
    let t = technique(sim, &format!("core:technique/{name}"));
    let act = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == format!("core:activity/{work}"))
        .expect(work);
    let known: Vec<usize> = core("technique", knowing)
        .iter()
        .map(|id| technique(sim, id))
        .collect();
    let held: Vec<usize> = core("good", goods).iter().map(|id| good(sim, id)).collect();
    let (household, who) = eldest(sim);
    let now = sim.now();
    let authored = sim.rules().catalog.techniques[t].e50_h;
    if let Some(h) = e50_h {
        sim.rules_mut_for_tests().expect("rules").catalog.techniques[t].e50_h = h;
    }
    let knew = sim.people().person(who).expect("alive").knows.clone();
    let stores = sim
        .people()
        .household(household)
        .expect("a household")
        .stores
        .clone();
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == who) {
        for &u in &known {
            p.come_to_know(u, KnowSource::Observer, now);
        }
        assert!(!p.knows(t), "{name} is not known yet");
    }
    for (_, h) in pop.households.iter_mut().filter(|(_, h)| h.id == household) {
        h.stores.iter_mut().for_each(|s| *s = 0.0);
        for &g in &held {
            h.stores[g] = 10.0;
        }
    }
    for s in 0..sessions {
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.discover_for_tests(ctx, who, act, 8.0, now.plus_minutes(s * 24 * 60));
        });
    }
    let found = sim.people().person(who).expect("alive").know(t).cloned();
    if let Some(k) = &found {
        assert_eq!(k.source, KnowSource::Found);
        assert!(k.known);
        let e = sim.people().chronicle.iter().rev();
        assert!(
            e.clone()
                .any(|e| e.kind == ChronicleKind::TechniqueFound && e.people == [who]),
            "the chronicle tells of it"
        );
    }
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == who) {
        p.knows.clone_from(&knew);
    }
    for (_, h) in pop.households.iter_mut().filter(|(_, h)| h.id == household) {
        h.stores.clone_from(&stores);
    }
    sim.rules_mut_for_tests().expect("rules").catalog.techniques[t].e50_h = authored;
    found.is_some()
}

/// Technique `name` is found, where the odds are made near certain, by one who knows any whole
/// one of `routes`, with `goods` at home, at each work of `works`; not without any one craft of a
/// route, nor any one good, nor at other work; and at its authored odds a year at the work is no
/// sure find.
fn found_only_by_those_who_could(name: &str, routes: &[&[&str]], goods: &[&str], works: &[&str]) {
    let mut sim = world(content(), 3);
    let sure = (Some(1e-3), 1);
    for route in routes {
        for work in works {
            assert!(
                finds(&mut sim, name, route, goods, work, sure),
                "{name} at {work}, knowing {route:?}"
            );
        }
        for lacking in *route {
            let rest: Vec<&str> = route.iter().copied().filter(|r| r != lacking).collect();
            for work in works {
                assert!(
                    !finds(&mut sim, name, &rest, goods, work, sure),
                    "{name} at {work} without {lacking}"
                );
            }
        }
        for lacking in goods {
            let rest: Vec<&str> = goods.iter().copied().filter(|g| g != lacking).collect();
            assert!(
                !finds(&mut sim, name, route, &rest, works[0], sure),
                "{name} with no {lacking} at home"
            );
        }
        assert!(
            !finds(&mut sim, name, route, goods, "grind_grain", sure),
            "{name} at other work"
        );
        // One percent of a year's 2,000 hours against some hundreds of thousands: a chance only.
        assert!(
            !finds(&mut sim, name, route, goods, works[0], (None, 250)),
            "{name} is no sure find"
        );
    }
}

#[test]
fn a_smith_of_iron_and_copper_with_a_shaft_to_turn_it_can_find_the_dynamo() {
    found_only_by_those_who_could(
        "dynamo",
        &[
            &["forging", "copper_smelting", "water_wheel"],
            &["forging", "copper_smelting", "gas_engine"],
        ],
        &["copper", "iron"],
        &[
            "forge_bar",
            "forge_bar_by_hammer",
            "smelt_copper",
            "cast_copper_axe",
            "grind_grain_water",
            "build_telegraph_instrument",
            "build_gas_engine",
        ],
    );
}

#[test]
fn a_smith_who_frames_timber_can_find_the_first_engine_with_or_without_a_pit() {
    // Tried with wood to burn, not coal, so that a place without coal is not shut out (slice B30).
    found_only_by_those_who_could(
        "atmospheric_engine",
        &[&["forging", "jointed_frame"]],
        &["firewood", "iron"],
        &["dig_coal", "forge_bar"],
    );
}

#[test]
fn a_smith_who_knows_gas_and_engines_can_find_the_gas_engine() {
    found_only_by_those_who_could(
        "gas_engine",
        &[&["forging", "gas_making", "atmospheric_engine"]],
        &["coal", "iron"],
        &[
            "forge_bar",
            "build_atmospheric_engine",
            "dig_coal",
            "coke_coal",
            "make_gas",
        ],
    );
}

#[test]
fn one_who_knows_engines_and_wheels_can_find_the_road_engine() {
    found_only_by_those_who_could(
        "road_engine",
        &[
            &["forging", "atmospheric_engine", "wheel_and_axle"],
            &["locomotive", "wheel_and_axle"],
        ],
        &["coal", "iron"],
        &[
            "dig_coal",
            "build_atmospheric_engine",
            "work_with_wood_on_handcart",
        ],
    );
}

#[test]
fn a_smith_who_writes_can_find_the_telegraph() {
    found_only_by_those_who_could(
        "telegraphy",
        &[&["writing", "forging", "copper_smelting"]],
        &["copper", "iron"],
        &[
            "forge_bar",
            "smelt_copper",
            "cast_copper_axe",
            "write_a_record",
        ],
    );
}

#[test]
fn one_who_burns_lime_or_brick_can_find_settling_at_common_work_on_a_sewer() {
    found_only_by_those_who_could(
        "settling",
        &[&["lime_burning"], &["firing"]],
        &["brick"],
        &["work_with_wooden_spade_on_passing_place"],
    );
}

/// The dynamo's way on from a find: a practised smith whose household keeps a water wheel finds,
/// over a day at the forge, how one is made; the household, living on, builds one of the metals it
/// holds, and its home is lit by its own current. Only the odds and the build's hours are
/// shortened, and its first home is up.
#[test]
fn a_smith_who_finds_the_dynamo_builds_one_and_lights_the_home_by_it() {
    let mut variant = content().clone();
    let c = &mut variant.catalog;
    let t = c.technique_index("core:technique/dynamo").expect("dynamo");
    c.techniques[t].e50_h = 0.01;
    let build = c
        .recipes
        .iter()
        .position(|r| r.id == "core:recipe/build_dynamo")
        .expect("its recipe");
    c.recipes[build].unit_h = 10.0;
    let mut sim = world(&variant, 3);
    let household = eldest(&sim).0;
    // Its first home, where and as it would lay it out now, put up finished; and a wheel turning
    // by it.
    let spec = sim
        .with_ctx_for_tests(|pop, ctx| {
            let id = pop.begin_home_for_tests(ctx, household)?;
            let begun = ctx.land.buildings.iter().find(|b| b.id == id)?.clone();
            ctx.land.buildings.retain(|b| b.id != id);
            ctx.land.plots.retain(|p| p.id != begun.plot);
            ctx.land.earthworks.retain(|w| w.plot != Some(begun.plot));
            Some(begun.spec)
        })
        .expect("a first home");
    sim.place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
    let reach = (0..sim.land().reach_discharges.len())
        .max_by(|&a, &b| sim.land().reach_discharges[a].total_cmp(&sim.land().reach_discharges[b]))
        .expect("a reach") as u32;
    let at = sim.people().household(household).expect("household").home;
    let mill = sim.allocate_id_for_tests();
    sim.land_mut_for_tests()
        .installations
        .push(civ_land::power::Installation {
            id: mill,
            reach,
            at: [f64::from(at.0), f64::from(at.1)],
            head_m: 2.0,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: 3.0,
            owner: household,
            building: None,
        });
    let held = [
        ("water_wheel", 1.0),
        ("copper", 300.0),
        ("iron", 600.0),
        ("timber", 1500.0),
    ]
    .map(|(id, kg)| (good(&sim, &format!("core:good/{id}")), kg));
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            for (g, kg) in held {
                h.stores[g] += kg;
            }
        }
    }
    let now = sim.now();
    let grown: Vec<PermanentId> = sim
        .people()
        .household(household)
        .expect("household")
        .members
        .iter()
        .copied()
        .filter(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 18.0)
        })
        .collect();
    for &who in &grown {
        for id in core("technique", &["forging", "copper_smelting", "water_wheel"]) {
            sim.introduce_technique(who, &id, false)
                .expect("introduced");
        }
    }
    let smithing = sim
        .rules()
        .catalog
        .skills
        .iter()
        .position(|k| k.id == "core:skill/smithing")
        .expect("smithing");
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if grown.contains(&p.id) {
            p.set_skill(smithing, 1.0);
        }
    }
    let dynamo_known = technique(&sim, "core:technique/dynamo");
    let forge = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/forge_bar")
        .expect("forging bar");
    let finder = grown[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.discover_for_tests(ctx, finder, forge, 8.0, now));
    assert_eq!(
        sim.people()
            .person(finder)
            .and_then(|p| p.know(dynamo_known))
            .map(|k| k.source),
        Some(KnowSource::Found)
    );
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::TechniqueFound && e.people == [finder])
    );
    let dynamo = good(&sim, "core:good/dynamo");
    let mut lit = false;
    for _ in 0..60 {
        sim.advance_minutes(24 * 60).expect("advances");
        lit = sim
            .land()
            .wires
            .hookups
            .iter()
            .any(|k| k.household == household && k.cause == civ_land::wire::Cause::Served);
        if lit {
            break;
        }
    }
    let made = stores_of(&sim, household, dynamo);
    assert!(made >= 1.0 - 1e-9, "a whole dynamo built: {made}");
    assert!(lit, "its home is lit by its own current");
}
