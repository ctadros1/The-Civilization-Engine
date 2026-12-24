//! Homes made of what they are designed in (slice B27): a building is charged the materials its
//! design names. A roof designed in tile takes tile and no thatch; walls of rubble, mud brick or
//! fired brick take stone and brick and no timber; what is short for them is made; and nobody goes
//! without a roof for want of them.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::build::{self, FireDesign, Shape};
use civ_agents::params::BuildingDef;
use civ_agents::person::Flow;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_grammar::{BuildingSpec, Stage, expand, frame_materials, frame_params};
use civ_land::Building;
use civ_sim::{NewWorld, Sim};

const DAY: i64 = 24 * 60;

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

fn world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Tileham".to_owned(),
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
        content(),
        [7; 16],
    )
    .expect("generates")
}

fn good(id: &str) -> usize {
    content()
        .catalog
        .good_index(id)
        .unwrap_or_else(|| panic!("{id}"))
}

fn longhouse() -> &'static BuildingDef {
    let catalog = &content().catalog;
    &catalog.buildings[catalog
        .building_index("core:building/longhouse")
        .expect("the longhouse")]
}

fn building(sim: &Sim, id: PermanentId) -> &Building {
    sim.land()
        .buildings
        .iter()
        .find(|b| b.id == id)
        .expect("the building")
}

/// The first household of `sim`, whose people are all taught `techniques`, and its home.
fn taught(sim: &mut Sim, techniques: &[&str]) -> (PermanentId, (f32, f32)) {
    let (household, home, members) = {
        let (_, h) = sim
            .people()
            .households
            .iter()
            .min_by_key(|(_, h)| h.id)
            .expect("a household");
        (h.id, h.home, h.members.clone())
    };
    for m in members {
        for t in techniques {
            let _ = sim.introduce_technique(m, t, false);
        }
    }
    (household, home)
}

/// A longhouse of two bays at `at`, as builders of fear `fire` design it.
fn designed(at: (f32, f32), fire: FireDesign) -> BuildingSpec {
    build::design_cautious(
        longhouse(),
        &content().catalog.goods,
        Shape::Bays {
            bays: 2,
            storeys: 1,
            lofts: 0,
        },
        at,
        None,
        1.0,
        None,
        Some(fire),
    )
    .expect("a longhouse")
}

/// Kilograms of each good `household` has built into buildings.
fn built(sim: &Sim, household: PermanentId, good: usize) -> f64 {
    sim.people()
        .household(household)
        .expect("the household")
        .flows
        .get(Flow::Built, good)
}

/// A household with a longhouse designed `fire` under way at stage `stage`, holding plenty of
/// `material` and of the program's own `instead`, works on that stage until it is done: the
/// kilograms it built in of each, against what the stage's design asks of its slot.
fn one_stage(fire: FireDesign, stage: Stage, material: usize, instead: usize) -> (f64, f64, f64) {
    let mut sim = world(3);
    let (household, home) = taught(&mut sim, &["core:technique/jointed_frame"]);
    let spec = designed((home.0 + 30.0, home.1), fire);
    let e = civ_grammar::expand(&spec, &longhouse().rules).expect("expands");
    let slot = match stage {
        Stage::Roof => civ_grammar::frame_materials::COVERING,
        _ => civ_grammar::frame_materials::WATTLE,
    };
    let asked = e.stages[stage.index()].materials_kg[usize::from(slot)];
    let id = sim
        .place_building_for_tests(household, spec, stage.index() as u8)
        .expect("placed");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            // Mud brick weathers in the open before it is laid.
            h.stores[material] += asked * 1.5;
            h.stores[instead] += asked * 1.5;
        }
    }
    let before = (
        built(&sim, household, material),
        built(&sim, household, instead),
    );
    for _ in 0..90 {
        sim.advance_minutes(DAY).expect("advances");
        if usize::from(building(&sim, id).stage) > stage.index() {
            break;
        }
    }
    assert!(
        usize::from(building(&sim, id).stage) > stage.index(),
        "the stage is done: {}",
        civ_sim::frames::buildings::status(&sim, building(&sim, id))
    );
    (
        built(&sim, household, material) - before.0,
        built(&sim, household, instead) - before.1,
        asked,
    )
}

const AFRAID: f64 = 2.0;

#[test]
fn a_roof_designed_in_tile_takes_tile_and_no_thatch() {
    let fire = FireDesign {
        caution_thatch: AFRAID,
        caution_wattle: 1.0,
        knows_firing: true,
        ..Default::default()
    };
    let (tile, thatch, asked) = one_stage(
        fire,
        Stage::Roof,
        good("core:good/roof_tile"),
        good("core:good/thatch"),
    );
    assert!((tile - asked).abs() < 1.0, "{tile} kg of tile of {asked}");
    assert_eq!(thatch, 0.0, "no thatch on a tiled roof");
}

#[test]
fn walls_designed_in_stone_and_brick_take_stone_and_brick() {
    for (fire, material) in [
        (
            FireDesign {
                knows_rubble: true,
                ..Default::default()
            },
            "core:good/stone",
        ),
        (
            FireDesign {
                knows_mud_brick: true,
                ..Default::default()
            },
            "core:good/mud_brick",
        ),
        (
            FireDesign {
                knows_firing: true,
                knows_lime: true,
                ..Default::default()
            },
            "core:good/brick",
        ),
    ] {
        let fire = FireDesign {
            caution_thatch: 1.0,
            caution_wattle: AFRAID,
            ..fire
        };
        let (masonry, timber, asked) =
            one_stage(fire, Stage::Walls, good(material), good("core:good/timber"));
        assert!(
            (masonry - asked).abs() < 1.0,
            "{masonry} kg of {material} of {asked}"
        );
        assert!(timber < 1.0, "{timber} kg of timber in walls of {material}");
    }
}

#[test]
fn a_design_is_charged_what_it_names_and_an_older_one_its_programs_own() {
    let (def, goods) = (longhouse(), &content().catalog.goods);
    let shape = Shape::Bays {
        bays: 3,
        storeys: 1,
        lofts: 0,
    };
    let design = |fire: FireDesign, beyond: build::Beyond| {
        build::design_within(
            def,
            goods,
            shape,
            (0.0, 0.0),
            None,
            1.0,
            None,
            Some(fire),
            beyond,
        )
        .expect("a design")
    };
    let wary = FireDesign {
        caution_thatch: 2.0,
        caution_wattle: 2.0,
        knows_rubble: true,
        knows_mud_brick: true,
        knows_firing: true,
        knows_lime: true,
        ..FireDesign::default()
    };
    let of = |spec: &BuildingSpec| build::materials_of(spec, def, goods).into_owned();
    // Nobody afraid: the program's own, and the spec says nothing of it.
    let plain = design(FireDesign::default(), build::Beyond::default());
    assert_eq!(plain.params[frame_params::NAMED], 0);
    assert_eq!(of(&plain), def.materials);
    // Afraid: brick walls and a tile roof, and they are what it is made of.
    let brick = design(wary, build::Beyond::default());
    assert_eq!(brick.params[frame_params::WALL_KIND], 3);
    assert_eq!(
        of(&brick)[1..3],
        [good(build::WALL_GOODS[2]), good(build::ROOF_TILE)]
    );
    assert_eq!(of(&brick)[0], def.materials[0], "its timber is timber");
    assert!(build::tiled(&brick, def));
    // The next best where the best is beyond them.
    for (beyond, kind) in [([false, false, true], 2), ([false, true, true], 1)] {
        let spec = design(
            wary,
            build::Beyond {
                tile: true,
                walls: beyond,
            },
        );
        assert_eq!(spec.params[frame_params::WALL_KIND], kind);
        assert_eq!(
            of(&spec)[1..3],
            [good(build::WALL_GOODS[kind as usize - 1]), def.materials[2]]
        );
    }
    let none = design(
        wary,
        build::Beyond {
            tile: true,
            walls: [true; 3],
        },
    );
    assert_eq!(none, plain, "all of it beyond them: as they always built");
    // One begun before the slice names tile and is charged thatch, as it began.
    let mut older = brick.clone();
    older.params[frame_params::NAMED] = 0;
    assert_eq!(of(&older), def.materials);
    assert!(!build::tiled(&older, def));
    assert_eq!(build::at_hand(&older, def, goods, true, true), None);
    // Made in what is at hand: the roof alone, the walls alone, and both.
    let thatched = build::at_hand(&brick, def, goods, true, false).expect("thatched");
    assert_eq!(thatched.params[frame_params::WALL_KIND], 3);
    assert_eq!(
        of(&thatched)[1..3],
        [good(build::WALL_GOODS[2]), def.materials[2]]
    );
    let daubed = build::at_hand(&brick, def, goods, false, true).expect("daubed");
    assert_eq!(daubed.params[frame_params::WALL_KIND], 0);
    assert!(build::tiled(&daubed, def));
    assert_eq!(build::at_hand(&brick, def, goods, true, true), Some(plain));
    // It stands on the ground it had.
    assert_eq!(
        build::plot_rect(&daubed, def),
        build::plot_rect(&brick, def)
    );
    // The design weighs what its goods weigh: 65 kg of tile a square metre of roof.
    let roof_kg = |spec: &BuildingSpec| {
        let e = expand(spec, &def.rules).expect("expands");
        e.stages[Stage::Roof.index()].materials_kg[usize::from(frame_materials::COVERING)]
            / e.groups
                .iter()
                .filter(|g| g.kind == civ_grammar::GroupKind::Covering)
                .map(|g| g.area_m2)
                .sum::<f64>()
    };
    assert!((roof_kg(&brick) - 65.0).abs() < 1e-6, "{}", roof_kg(&brick));
    assert!(roof_kg(&thatched) < 65.0);
}

/// World 3, whose homes are longhouses, on its first day: its first household knows `techniques`
/// beside framing, has no home, and fears fire as a settlement does that has seen a home of
/// `walls` under thatch burn; no clay lies anywhere, unless it is given some. Its household and
/// home.
fn afraid(techniques: &[&str], walls: u8) -> (Sim, PermanentId, (f32, f32)) {
    let mut sim = world(3);
    sim.rules_mut_for_tests()
        .expect("the only holder")
        .people
        .build
        .programs = vec![
        content()
            .catalog
            .building_index("core:building/longhouse")
            .expect("the longhouse"),
    ];
    let mut known = vec!["core:technique/jointed_frame"];
    known.extend(techniques);
    let (household, home) = taught(&mut sim, &known);
    let now = sim.now();
    let settlement = sim
        .people()
        .household(household)
        .and_then(|h| h.settlement)
        .expect("settled");
    sim.people_mut_for_tests()
        .fire_trust
        .push(civ_agents::caution::FireTrust {
            losses: 5.0,
            years: 5.0,
            ..civ_agents::caution::FireTrust::new(settlement, false, walls, now)
        });
    let clay = good("core:good/clay");
    sim.land_mut_for_tests()
        .deposits
        .retain(|d| usize::from(d.body.good) != clay);
    (sim, household, home)
}

/// Puts `kg` kilograms of each good into `household`'s store.
fn give(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            for &(id, kg) in kg {
                h.stores[good(id)] += kg;
            }
        }
    }
}

fn stored(sim: &Sim, household: PermanentId, id: &str) -> f64 {
    let h = sim.people().household(household).expect("the household");
    civ_agents::population::stores_now(
        h,
        sim.now(),
        &sim.rules().people,
        &sim.rules().catalog.goods,
    )[good(id)]
}

fn flow(sim: &Sim, household: PermanentId, flow: Flow, id: &str) -> f64 {
    sim.people()
        .household(household)
        .expect("the household")
        .flows
        .get(flow, good(id))
}

/// The home of `household`, begun or standing, if it has one.
fn home_of(sim: &Sim, household: PermanentId) -> Option<&Building> {
    sim.land()
        .buildings
        .iter()
        .find(|b| b.household == household && sim.rules().catalog.is_dwelling(&b.spec.program))
}

/// Lives day by day until `household` has a home with its roof on, no later than the day it wants
/// it by: that home.
fn roofed_by_winter(sim: &mut Sim, household: PermanentId) -> PermanentId {
    let deadline = build::roof_deadline(sim.now().day_index(), longhouse().roof_by_day);
    loop {
        sim.advance_minutes(DAY).expect("advances");
        if let Some(b) = home_of(sim, household).filter(|b| b.roofed()) {
            return b.id;
        }
        assert!(
            sim.now().day_index() <= deadline,
            "no roof by {}: {:?}",
            sim.now().date(),
            home_of(sim, household).map(|b| civ_sim::frames::buildings::status(sim, b))
        );
    }
}

#[test]
fn a_household_that_fires_tile_and_fears_fire_builds_a_tiled_house() {
    let (mut sim, household, _) = afraid(&["core:technique/firing"], 1);
    // The makings at hand, thatch among them, and no tile: what it lacks for its roof it fires.
    give(
        &mut sim,
        household,
        &[
            ("core:good/kiln", 1.0),
            ("core:good/clay", 9_000.0),
            ("core:good/firewood", 4_000.0),
            ("core:good/timber", 6_000.0),
            ("core:good/thatch", 4_000.0),
        ],
    );
    let id = roofed_by_winter(&mut sim, household);
    let spec = building(&sim, id).spec.clone();
    assert!(build::tiled(&spec, longhouse()), "a roof of tile: {spec:?}");
    let e = expand(&spec, &longhouse().rules).expect("expands");
    let asked = e.stages[Stage::Roof.index()].materials_kg[usize::from(frame_materials::COVERING)];
    let (fired, laid, left) = (
        flow(&sim, household, Flow::Made, "core:good/roof_tile"),
        flow(&sim, household, Flow::Built, "core:good/roof_tile"),
        stored(&sim, household, "core:good/roof_tile"),
    );
    assert!((laid - asked).abs() < 1.0, "{laid} kg laid of {asked}");
    assert!(
        (fired - laid - left).abs() < 1.0,
        "{fired} kg fired: {laid} laid, {left} left"
    );
    assert_eq!(
        flow(&sim, household, Flow::Built, "core:good/thatch"),
        0.0,
        "no thatch on it"
    );
    // Nothing is made of nothing: the tile, and the tenth that breaks, took its clay (its pots
    // took some too).
    let clay = flow(&sim, household, Flow::Used, "core:good/clay");
    assert!(
        clay > fired / 0.9 - 1.0,
        "{fired} kg of tile of {clay} kg of clay"
    );
    assert!(
        flow(&sim, household, Flow::Used, "core:good/firewood") > 0.0,
        "the kiln was fired"
    );
    // It does not catch, where a home built before the slice, charged thatch, does.
    assert!(sim.set_fire(id).is_err(), "tile does not catch");
}

/// A household that knows how to lay brick and fears fire, holding a kiln and the clay, wood and
/// timber for a home of it and no brick, whose best at the kiln has `level` of skill at it and the
/// rest `others`.
fn would_be_brickmakers(level: f64, others: f64) -> (Sim, PermanentId) {
    let (mut sim, household, _) =
        afraid(&["core:technique/firing", "core:technique/lime_burning"], 0);
    let pottery = content()
        .catalog
        .skills
        .iter()
        .position(|s| s.id == "core:skill/pottery")
        .expect("pottery");
    let best = sim
        .people()
        .household(household)
        .expect("the household")
        .members[0];
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.household == household {
            p.set_skill(pottery, if p.id == best { level } else { others });
        }
    }
    give(
        &mut sim,
        household,
        &[
            ("core:good/kiln", 1.0),
            ("core:good/clay", 60_000.0),
            ("core:good/firewood", 30_000.0),
            ("core:good/timber", 6_000.0),
            ("core:good/thatch", 4_000.0),
        ],
    );
    assert_eq!(stored(&sim, household, "core:good/brick"), 0.0);
    (sim, household)
}

/// The kind of wall `household` would give its home, planned today.
fn walls_planned(sim: &mut Sim, household: PermanentId) -> i32 {
    let spec = sim
        .with_ctx_for_tests(|pop, ctx| pop.first_home_for_tests(ctx, household))
        .expect("a home");
    spec.params[frame_params::WALL_KIND]
}

#[test]
fn a_household_of_potters_that_fears_fire_fires_its_own_brick_and_lays_walls_of_it() {
    fires_its_own_brick(1.0, 1.0);
}

#[test]
fn one_skilled_potter_is_enough_for_a_household_to_lay_walls_of_its_own_brick() {
    fires_its_own_brick(0.8, 0.0);
}

/// A household whose best potter has `level` of skill and the rest `others`, holding no brick,
/// plans walls of it, fires it all and has its roof on by winter.
fn fires_its_own_brick(level: f64, others: f64) {
    let (mut sim, household) = would_be_brickmakers(level, others);
    assert_eq!(
        walls_planned(&mut sim, household),
        3,
        "brick it has yet to fire is within its means"
    );
    let id = roofed_by_winter(&mut sim, household);
    let spec = building(&sim, id).spec.clone();
    assert_eq!(spec.params[frame_params::WALL_KIND], 3, "{spec:?}");
    let e = expand(&spec, &longhouse().rules).expect("expands");
    let asked = e.stages[Stage::Walls.index()].materials_kg[usize::from(frame_materials::WATTLE)];
    let [fired, laid, bought] = [Flow::Made, Flow::Built, Flow::Received]
        .map(|f| flow(&sim, household, f, "core:good/brick"));
    eprintln!(
        "{fired:.0} kg of brick fired and {laid:.0} laid of {asked:.0} by {}",
        sim.now().date()
    );
    assert!(asked > 10_000.0, "{asked} kg of brick");
    assert!((laid - asked).abs() < 1.0, "{laid} kg laid of {asked}");
    assert_eq!(bought, 0.0, "nobody offered any");
    let left = stored(&sim, household, "core:good/brick");
    assert!(
        (fired - laid - left).abs() < 1.0,
        "{fired} kg fired: {laid} laid, {left} left"
    );
    let clay = flow(&sim, household, Flow::Used, "core:good/clay");
    assert!(
        clay > fired / 0.9 - 1.0,
        "{fired} kg of brick, and the tenth that breaks, of {clay} kg of clay"
    );
}

/// What making a home's goods would take a household is reckoned at the pace of its best at it, as
/// every way of making is weighed and as they would make it (F01): one master potter puts walls of
/// brick within a household's means, a middling one only those of mud brick, which asks no kiln,
/// beside the tile of its roof, and a beginner neither.
#[test]
fn what_is_within_a_households_means_is_reckoned_at_its_best_potters_pace() {
    for (level, kind) in [(0.0, 0), (0.5, 2), (1.0, 3)] {
        let (mut sim, household) = would_be_brickmakers(level, 0.0);
        assert_eq!(walls_planned(&mut sim, household), kind, "at skill {level}");
    }
}

/// [`would_be_brickmakers`] of whom only the first, `age` years old and a master, knows how to
/// fire: or none, where `age` is `None`.
fn sole_potter(age: Option<f64>) -> (Sim, PermanentId) {
    let (mut sim, household) = would_be_brickmakers(1.0, 0.0);
    let catalog = &content().catalog;
    let kilns = ["core:technique/firing", "core:technique/lime_burning"].map(|id| {
        catalog
            .techniques
            .iter()
            .position(|t| t.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    });
    let now = sim.now();
    let first = sim
        .people()
        .household(household)
        .expect("the household")
        .members[0];
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.household != household {
            continue;
        }
        match age.filter(|_| p.id == first) {
            Some(age) => {
                p.born = now.plus_minutes(-(age * civ_core::time::MINUTES_PER_YEAR as f64) as i64);
            }
            None => p
                .knows
                .retain(|k| !kilns.contains(&usize::from(k.technique))),
        }
    }
    (sim, household)
}

/// A potter too young or too old to work a kiln puts nothing fired within the household's means
/// (F01): it plans the home it would without them, and waits for no brick or tile of theirs.
#[test]
fn a_potter_who_may_not_work_the_kiln_is_not_reckoned_on() {
    let roofed = |age: Option<f64>| {
        let (mut sim, household) = sole_potter(age);
        let spec = sim
            .with_ctx_for_tests(|pop, ctx| pop.first_home_for_tests(ctx, household))
            .expect("a home");
        let (kind, tiled) = (
            spec.params[frame_params::WALL_KIND],
            build::tiled(&spec, longhouse()),
        );
        let began = sim.now().day_index();
        roofed_by_winter(&mut sim, household);
        let days = sim.now().day_index() - began;
        eprintln!("a potter of {age:?}: walls {kind}, tiled {tiled}, roofed after {days} days");
        (kind == 3 || tiled, days)
    };
    let without = roofed(None);
    assert!(!without.0, "nobody could fire anything");
    assert!(roofed(Some(40.0)).0, "a grown master may");
    for age in [10.0, 77.0] {
        let (fired, days) = roofed(Some(age));
        assert!(!fired, "a potter of {age} fires nothing");
        assert!(
            days <= without.1 + 30,
            "roofed after {days} days, {} without a potter",
            without.1
        );
    }
}

#[test]
fn a_household_without_the_means_builds_as_before_and_has_its_roof_by_winter() {
    // It knows how to fire tile and fears fire, but there is no clay to be had: it plans a home
    // of what is at hand, and is under it by winter.
    let (mut sim, household, _) = afraid(&["core:technique/firing"], 1);
    give(
        &mut sim,
        household,
        &[
            ("core:good/kiln", 1.0),
            ("core:good/firewood", 2_000.0),
            ("core:good/timber", 5_000.0),
        ],
    );
    let planned = sim
        .with_ctx_for_tests(|pop, ctx| pop.first_home_for_tests(ctx, household))
        .expect("a home");
    assert_eq!(planned.params[frame_params::NAMED], 0, "{planned:?}");
    let id = roofed_by_winter(&mut sim, household);
    let spec = &building(&sim, id).spec;
    assert!(!build::tiled(spec, longhouse()));
    assert!(flow(&sim, household, Flow::Built, "core:good/thatch") > 0.0);
}

#[test]
fn walls_and_roofs_are_designed_only_where_they_can_be_had_and_are_worth_their_hours() {
    let kind = |sim: &mut Sim, household| {
        let spec = sim
            .with_ctx_for_tests(|pop, ctx| pop.first_home_for_tests(ctx, household))
            .expect("a home");
        (
            spec.params[frame_params::WALL_KIND],
            build::tiled(&spec, longhouse()),
        )
    };
    // It knows every wall there is and fears fire: with nothing at hand each asks too much of it.
    let all = [
        "core:technique/rubble_walling",
        "core:technique/mud_brick",
        "core:technique/firing",
        "core:technique/lime_burning",
    ];
    let (mut sim, household, _) = afraid(&all, 0);
    assert_eq!(kind(&mut sim, household), (0, false), "as before");
    // Stone enough lying at home, and it builds in stone; then mud brick; then fired brick; and
    // with tile at hand too, in all of what does not burn.
    for (id, kinds) in [
        ("core:good/stone", (1, false)),
        ("core:good/mud_brick", (2, false)),
        ("core:good/brick", (3, false)),
        ("core:good/roof_tile", (3, true)),
    ] {
        give(&mut sim, household, &[(id, 90_000.0)]);
        assert_eq!(kind(&mut sim, household), kinds, "with {id}");
    }
    // One whose settlement has lost nothing to fire builds as before whatever it holds.
    sim.people_mut_for_tests().fire_trust.clear();
    assert_eq!(kind(&mut sim, household), (0, false));
}

/// A household with a longhouse designed in tile and rubble under way at stage `stage`, `share`
/// of it done, and nothing to finish it in tile or stone: the world, the household, the house.
fn stranded(stage: Stage, share: f64) -> (Sim, PermanentId, PermanentId) {
    let (mut sim, household, home) = afraid(&["core:technique/firing"], 1);
    let spec = designed(
        (home.0 + 30.0, home.1),
        FireDesign {
            caution_thatch: AFRAID,
            caution_wattle: AFRAID,
            knows_rubble: true,
            knows_firing: true,
            ..Default::default()
        },
    );
    let e = expand(&spec, &longhouse().rules).expect("expands");
    let id = sim
        .place_building_for_tests(household, spec, stage.index() as u8)
        .expect("placed");
    let work_h = (e.stages[stage.index()].labour_h * share) as f32;
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.id == id {
            b.work_h = work_h;
        }
    }
    (sim, household, id)
}

#[test]
fn a_house_that_cannot_have_its_tile_is_roofed_in_thatch_by_winter() {
    let (mut sim, household, id) = stranded(Stage::Roof, 0.25);
    let e = expand(&building(&sim, id).spec, &longhouse().rules).expect("expands");
    let work_h = building(&sim, id).work_h;
    let laid =
        0.25 * e.stages[Stage::Roof.index()].materials_kg[usize::from(frame_materials::COVERING)];
    let tile = stored(&sim, household, "core:good/roof_tile");
    let built = flow(&sim, household, Flow::Built, "core:good/roof_tile");
    // It waits a month for tile, with the year before it, and then makes do: lived, as midnight
    // comes, and not asked for.
    let mut waited = 0;
    while build::tiled(&building(&sim, id).spec, longhouse()) {
        assert_eq!(
            building(&sim, id).work_h,
            work_h,
            "nothing to lay, and what is laid stays"
        );
        assert!(waited <= 31, "still waiting after {waited} days");
        sim.advance_minutes(DAY).expect("advances");
        waited += 1;
    }
    assert!(waited >= 30, "{waited} days are no wait");
    let b = building(&sim, id);
    assert!(!build::tiled(&b.spec, longhouse()), "in thatch now");
    assert_eq!(
        b.spec.params[frame_params::WALL_KIND],
        1,
        "its walls, already up, stay"
    );
    assert_eq!(b.stage, Stage::Roof.index() as u8);
    assert_eq!(b.work_h, 0.0, "no thatch on it yet");
    // What was laid comes back to it, and is no longer built in.
    let back = stored(&sim, household, "core:good/roof_tile") - tile;
    assert!((back - laid).abs() < 1.0, "{back} of {laid} kg back");
    let unbuilt = built - flow(&sim, household, Flow::Built, "core:good/roof_tile");
    assert!((unbuilt - laid).abs() < 1.0, "{unbuilt} of {laid} kg");
    // And it is under its roof before the winter.
    assert_eq!(roofed_by_winter(&mut sim, household), id);
    assert!(flow(&sim, household, Flow::Built, "core:good/thatch") > 0.0);
    for b in &sim.land().buildings {
        let def = &sim.rules().catalog.buildings[sim
            .rules()
            .catalog
            .building_index(&b.spec.program)
            .expect("its program")];
        let e = expand(&b.spec, &def.rules).expect("expands");
        assert_eq!(
            b.condition.len(),
            e.groups
                .iter()
                .filter(|g| g.stage.index() < usize::from(b.stage))
                .count(),
            "exactly the parts of its finished stages stand"
        );
    }
}

#[test]
fn a_house_that_cannot_have_its_stone_goes_back_to_a_frame_of_posts() {
    let (mut sim, household, id) = stranded(Stage::Walls, 0.5);
    // Its settlement knows of no stone, nor could it have the walls up in time.
    let started = building(&sim, id).started;
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.id == id {
            b.started = started.plus_minutes(-400 * DAY);
        }
    }
    let kg_in = |b: &Building| -> std::collections::BTreeMap<usize, f64> {
        let e = expand(&b.spec, &longhouse().rules).expect("expands");
        let of = build::materials_of(&b.spec, longhouse(), &content().catalog.goods);
        let mut kg = std::collections::BTreeMap::new();
        for (i, s) in e.stages.iter().enumerate().take(usize::from(b.stage) + 1) {
            let share = if i < usize::from(b.stage) {
                1.0
            } else {
                f64::from(b.work_h) / s.labour_h
            };
            for (slot, m) in s.materials_kg.iter().enumerate() {
                *kg.entry(of[slot]).or_insert(0.0) += m * share;
            }
        }
        kg
    };
    let (stone, timber) = (good("core:good/stone"), good("core:good/timber"));
    let before = kg_in(building(&sim, id));
    let had = [
        stored(&sim, household, "core:good/stone"),
        stored(&sim, household, "core:good/timber"),
    ];
    sim.with_ctx_for_tests(|pop, ctx| pop.homes_at_hand_for_tests(ctx));
    let b = building(&sim, id);
    assert_eq!(b.spec.params[frame_params::NAMED], 0, "all of it at hand");
    assert_eq!(b.stage, Stage::Frame.index() as u8, "its posts are to come");
    let after = kg_in(b);
    for (g, had, name) in [
        (stone, had[0], "core:good/stone"),
        (timber, had[1], "core:good/timber"),
    ] {
        let of = |kg: &std::collections::BTreeMap<usize, f64>| kg.get(&g).copied().unwrap_or(0.0);
        let back = stored(&sim, household, name) - had;
        assert!(
            (of(&before) - of(&after) - back).abs() < 1.0,
            "{name}: {} kg in it, then {} and {back} back",
            of(&before),
            of(&after)
        );
    }
    assert!(of_stone(&before, stone) > 1_000.0);
    assert_eq!(of_stone(&after, stone), 0.0);
}

fn of_stone(kg: &std::collections::BTreeMap<usize, f64>, stone: usize) -> f64 {
    kg.get(&stone).copied().unwrap_or(0.0)
}

/// Building `id` of `sim` finished, `loss` of its covering gone.
fn finished(sim: &mut Sim, id: PermanentId, loss: f32) {
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.id == id {
            b.stage = Stage::ALL.len() as u8;
            b.work_h = 0.0;
            for c in b.condition.iter_mut().filter(|c| {
                civ_grammar::GroupKind::of_group(c.group) == Some(civ_grammar::GroupKind::Covering)
            }) {
                c.loss = loss;
                c.state = if loss >= 1.0 {
                    civ_land::GroupState::Failed
                } else {
                    civ_land::GroupState::Symptom
                };
            }
        }
    }
}

/// The share of building `id`'s covering that is gone.
fn covering_lost(sim: &Sim, id: PermanentId) -> f32 {
    building(sim, id)
        .condition
        .iter()
        .filter(|c| {
            civ_grammar::GroupKind::of_group(c.group) == Some(civ_grammar::GroupKind::Covering)
        })
        .map(|c| c.loss)
        .fold(0.0, f32::max)
}

/// A neighbour of `household` offers 20 t of tile at ten grams of grain a kilogram, or none.
fn neighbour_offers(sim: &mut Sim, household: PermanentId, tile: bool) {
    let settlement = sim
        .people()
        .household(household)
        .and_then(|h| h.settlement)
        .expect("settled");
    let (roof_tile, grain) = (good("core:good/roof_tile"), good("core:good/grain"));
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.settlement == Some(settlement) && h.id != household {
            h.offers.retain(|o| usize::from(o.good) != roof_tile);
            h.stores[roof_tile] = 0.0;
        }
    }
    if tile {
        let seller = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.settlement == Some(settlement) && h.id != household)
            .expect("a neighbour");
        seller.stores[roof_tile] = 20_000.0;
        seller.offers.push(civ_agents::market::Offer {
            good: roof_tile as u16,
            payment: grain as u16,
            price: 0.01,
            units: 20_000.0,
            ask_h: 0.05,
        });
    }
}

#[test]
fn a_tile_roof_no_tile_can_be_had_for_is_laid_again_in_thatch() {
    let (mut sim, household, id) = stranded(Stage::Finish, 1.0);
    let tiled = |sim: &mut Sim, loss: f32| {
        finished(sim, id, loss);
        sim.with_ctx_for_tests(|pop, ctx| pop.homes_at_hand_for_tests(ctx));
        build::tiled(&building(sim, id).spec, longhouse())
    };
    // A leak that has only begun waits for tile.
    assert!(tiled(&mut sim, 0.152), "a leak just begun waits");
    let words = civ_agents::condition::symptoms(building(&sim, id), &longhouse().upkeep);
    assert!(words.contains("the tiled roof leaks"), "{words}");
    // One that has leaked for years does not, and its sound tiles are kept.
    let had = stored(&sim, household, "core:good/roof_tile");
    assert!(!tiled(&mut sim, 0.3), "an old leak does not");
    let e = expand(&building(&sim, id).spec, &longhouse().rules).expect("expands");
    let whole = 65.0
        * e.groups
            .iter()
            .filter(|g| g.kind == civ_grammar::GroupKind::Covering)
            .map(|g| g.area_m2)
            .sum::<f64>();
    let back = stored(&sim, household, "core:good/roof_tile") - had;
    assert!((back - 0.7 * whole).abs() < 1.0, "{back} of {whole} kg");
    // Its people lay it in thatch, and the house is sound again.
    let mut days = 0;
    while covering_lost(&sim, id) > 0.1 {
        sim.advance_minutes(DAY).expect("advances");
        days += 1;
        assert!(days <= 60, "no roof on it after {days} days");
    }
    assert!(flow(&sim, household, Flow::Built, "core:good/thatch") > 0.0);
}

#[test]
fn a_mending_in_tile_given_up_half_way_gives_its_tile_back() {
    let (mut sim, household, id) = stranded(Stage::Finish, 1.0);
    finished(&mut sim, id, 1.0);
    let group = building(&sim, id)
        .condition
        .iter()
        .map(|c| c.group)
        .find(|&g| civ_grammar::GroupKind::of_group(g) == Some(civ_grammar::GroupKind::Covering))
        .expect("a covering");
    let e = expand(&building(&sim, id).spec, &longhouse().rules).expect("expands");
    let needs = civ_agents::condition::mend_needs(&e, group, 1.0).expect("a slope of the roof");
    let laid = 0.5 * needs.materials_kg[usize::from(frame_materials::COVERING)];
    assert!(laid > 500.0, "{laid} kg");
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.id == id {
            b.repair = Some(civ_land::Repair {
                group,
                share: 1.0,
                work_h: (needs.labour_h * 0.5) as f32,
            });
        }
    }
    let had = stored(&sim, household, "core:good/roof_tile");
    let built = flow(&sim, household, Flow::Built, "core:good/roof_tile");
    sim.with_ctx_for_tests(|pop, ctx| pop.homes_at_hand_for_tests(ctx));
    assert!(!build::tiled(&building(&sim, id).spec, longhouse()));
    assert_eq!(building(&sim, id).repair, None);
    let back = stored(&sim, household, "core:good/roof_tile") - had;
    assert!((back - laid).abs() < 1.0, "{back} of {laid} kg back");
    let unbuilt = built - flow(&sim, household, Flow::Built, "core:good/roof_tile");
    assert!((unbuilt - laid).abs() < 1.0, "{unbuilt} of {laid} kg");
}

#[test]
fn a_tile_roof_torn_away_is_laid_again_in_a_neighbours_tile() {
    // It cannot fire tile, having no clay, and a neighbour offers it: it buys what the mending
    // takes, though its home is finished.
    let (mut sim, household, id) = stranded(Stage::Finish, 1.0);
    give(&mut sim, household, &[("core:good/grain", 2_000.0)]);
    finished(&mut sim, id, 1.0);
    let (at, now) = (build::centre_m(&building(&sim, id).spec), sim.now());
    sim.people_mut_for_tests()
        .floods
        .storm_damages
        .push(civ_agents::floods::StormDamage {
            origin: Default::default(),
            id: 1,
            building: id,
            household,
            settlement: None,
            at,
            time: now,
            wind_speed_ms: 60.0,
            uplift_pa: 2_600.0,
            episode: None,
        });
    let mut days = 0;
    while covering_lost(&sim, id) > 0.1 {
        neighbour_offers(&mut sim, household, true);
        sim.advance_minutes(DAY).expect("advances");
        days += 1;
        assert!(days <= 30, "no roof on it after {days} days");
    }
    assert!(build::tiled(&building(&sim, id).spec, longhouse()));
    assert!(flow(&sim, household, Flow::Received, "core:good/roof_tile") > 1_000.0);
    assert_eq!(flow(&sim, household, Flow::Built, "core:good/thatch"), 0.0);
}

#[test]
fn an_offer_that_lapses_for_a_night_does_not_strip_a_roof() {
    let (mut sim, household, id) = stranded(Stage::Roof, 0.1);
    give(&mut sim, household, &[("core:good/grain", 2_000.0)]);
    for day in 0..60 {
        neighbour_offers(&mut sim, household, day != 2);
        let laid = building(&sim, id).work_h;
        sim.advance_minutes(DAY).expect("advances");
        let b = building(&sim, id);
        assert!(build::tiled(&b.spec, longhouse()), "in thatch on day {day}");
        if b.roofed() {
            assert!(day > 2, "the night without an offer came first");
            return;
        }
        assert!(b.work_h >= laid, "what was laid stays");
    }
    panic!("no roof on it");
}

/// `sim` as saved and loaded again.
fn reloaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = civ_sim::persist::save(sim, &saves, commons_persist::SaveKind::Manual, "roofs")
        .expect("saves");
    let loaded = civ_sim::persist::load(&saved.path, content()).expect("loads");
    let (a, b) = (
        civ_sim::persist::encode_sections(sim),
        civ_sim::persist::encode_sections(&loaded),
    );
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
    loaded
}

#[test]
fn a_house_half_built_when_saved_is_finished_in_what_it_began_with() {
    // Two houses designed in tile, alike but that one was begun before a design was charged what
    // it names, as every save from before the slice holds them: it goes on in thatch, the other in
    // tile, after a save and a load.
    for (named, takes, leaves) in [
        (0, "core:good/thatch", "core:good/roof_tile"),
        (1, "core:good/roof_tile", "core:good/thatch"),
    ] {
        let (mut sim, household, id) = stranded(Stage::Roof, 0.5);
        for b in &mut sim.land_mut_for_tests().buildings {
            if b.id == id {
                b.spec.params[frame_params::NAMED] = named;
            }
        }
        give(&mut sim, household, &[(takes, 6_000.0), (leaves, 6_000.0)]);
        let mut sim = reloaded(&mut sim);
        let spec = building(&sim, id).spec.clone();
        assert_eq!(spec.params[frame_params::NAMED], named);
        let e = expand(&spec, &longhouse().rules).expect("expands");
        let half = 0.5
            * e.stages[Stage::Roof.index()].materials_kg[usize::from(frame_materials::COVERING)];
        let before = [
            flow(&sim, household, Flow::Built, takes),
            flow(&sim, household, Flow::Built, leaves),
        ];
        assert_eq!(roofed_by_winter(&mut sim, household), id);
        assert_eq!(building(&sim, id).spec, spec, "as it was designed");
        let used = flow(&sim, household, Flow::Built, takes) - before[0];
        assert!((used - half).abs() < 1.0, "{used} kg of {takes} of {half}");
        assert_eq!(flow(&sim, household, Flow::Built, leaves), before[1]);
    }
}

#[test]
fn tile_a_neighbour_offers_is_to_be_had_and_is_kept_toward_the_roof() {
    // It fires tile and fears fire, with no clay anywhere: it designs in thatch, until a
    // neighbour offers tile enough at a price it thinks worth it.
    let (mut sim, household, home) = afraid(&["core:technique/firing"], 1);
    let designs_in_tile = |sim: &mut Sim| {
        let spec = sim
            .with_ctx_for_tests(|pop, ctx| pop.first_home_for_tests(ctx, household))
            .expect("a home");
        build::tiled(&spec, longhouse())
    };
    assert!(!designs_in_tile(&mut sim), "none to be had");
    let settlement = sim
        .people()
        .household(household)
        .and_then(|h| h.settlement)
        .expect("settled");
    let mut offer = |price: f32| {
        let (tile, grain) = (good("core:good/roof_tile"), good("core:good/grain"));
        let seller = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.settlement == Some(settlement) && h.id != household)
            .expect("a neighbour");
        seller.offers = vec![civ_agents::market::Offer {
            good: tile as u16,
            payment: grain as u16,
            price,
            units: 20_000.0,
            ask_h: 0.05,
        }];
        designs_in_tile(&mut sim)
    };
    assert!(offer(0.01), "a kilogram of tile for ten grams of grain");
    assert!(!offer(100.0), "for a hundred kilograms");
    // With a tiled house under way it keeps the tile it holds, and what it is short of besides.
    let spec = designed(
        (home.0 + 30.0, home.1),
        FireDesign {
            caution_thatch: AFRAID,
            knows_firing: true,
            ..Default::default()
        },
    );
    let e = expand(&spec, &longhouse().rules).expect("expands");
    let asked = e.stages[Stage::Roof.index()].materials_kg[usize::from(frame_materials::COVERING)];
    sim.place_building_for_tests(household, spec, Stage::Frame.index() as u8)
        .expect("placed");
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, household));
    let kept = keep[good("core:good/roof_tile")];
    assert!((kept - asked).abs() < 1.0, "{kept} kg kept toward {asked}");
}

/// World 3 with every home its people build, whose people all know how to frame, to lay stone and
/// to fire, hold nothing toward a home, know of no clay and have seen homes burn: the world, and
/// its first household.
fn all_taught() -> (Sim, PermanentId) {
    let (mut sim, household, _) = afraid(&[], 1);
    sim.rules_mut_for_tests()
        .expect("the only holder")
        .people
        .build
        .programs = content().people.params.build.programs.clone();
    let everyone: Vec<PermanentId> = sim.people().people.iter().map(|(_, p)| p.id).collect();
    for p in everyone {
        for t in [
            "core:technique/jointed_frame",
            "core:technique/rubble_walling",
            "core:technique/firing",
        ] {
            let _ = sim.introduce_technique(p, t, false);
        }
    }
    (sim, household)
}

/// Clay lies `m` metres from the hearth of `household`'s settlement, which knows of it.
fn clay_at(sim: &mut Sim, household: PermanentId, m: f32) {
    let settlement = sim
        .people()
        .household(household)
        .and_then(|h| h.settlement)
        .expect("settled");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("its settlement")
        .hearth_m;
    let deposit = (0..8)
        .find_map(|k| {
            let a = std::f32::consts::FRAC_PI_4 * k as f32;
            let at = (hearth.0 + m * a.cos(), hearth.1 + m * a.sin());
            sim.place_deposit(at, "core:good/clay", 8.0, true).ok()
        })
        .expect("ground for a clay bed");
    let (finder, at) = (household, sim.now());
    sim.people_mut_for_tests()
        .deposits_known
        .push(civ_agents::population::DepositKnown {
            settlement,
            deposit,
            finder,
            at,
        });
}

#[test]
fn households_that_would_build_huts_frame_tiled_houses_where_they_have_seen_homes_burn() {
    // How each household of the world would build its first home: under tile, or in a hut.
    let homes = |sim: &mut Sim| {
        let mut all: Vec<PermanentId> = sim.people().households.iter().map(|(_, h)| h.id).collect();
        all.sort_unstable();
        let (mut tiled, mut huts) = (Vec::new(), 0);
        for h in all {
            let Some(spec) = sim.with_ctx_for_tests(|pop, ctx| pop.first_home_for_tests(ctx, h))
            else {
                continue;
            };
            if build::tiled(&spec, longhouse()) {
                assert_eq!(spec.program, "core:building/longhouse");
                tiled.push(h);
            } else if spec.program == "core:building/hut" {
                huts += 1;
            }
        }
        (tiled, huts)
    };
    // Fear alone frames no house: with no clay to be had each builds as it always did.
    let (mut sim, first) = all_taught();
    let (tiled, as_before) = homes(&mut sim);
    assert_eq!(tiled, [], "no clay");
    assert!(as_before > 0);
    // Nor does clay near by, where nothing has burned.
    clay_at(&mut sim, first, 300.0);
    let trust = std::mem::take(&mut sim.people_mut_for_tests().fire_trust);
    assert_eq!(
        homes(&mut sim),
        (Vec::new(), as_before),
        "nothing has burned"
    );
    // Both, and those it is worth its hours to give up a hut for a framed house under tile.
    sim.people_mut_for_tests().fire_trust = trust;
    let (tiled, huts) = homes(&mut sim);
    assert!(huts < as_before, "{huts} huts of {as_before}");
    let household = *tiled.first().expect("one that asks for tile");
    // And it does it, given nothing: a kiln built and fired, its tile laid, and no thatch.
    let id = roofed_by_winter(&mut sim, household);
    let b = building(&sim, id);
    assert!(build::tiled(&b.spec, longhouse()), "in tile: {:?}", b.spec);
    assert!(flow(&sim, household, Flow::Made, "core:good/kiln") >= 1.0);
    let (fired, laid) = (
        flow(&sim, household, Flow::Made, "core:good/roof_tile"),
        flow(&sim, household, Flow::Built, "core:good/roof_tile"),
    );
    assert!(
        laid > 1_000.0 && fired >= laid,
        "{fired} fired, {laid} laid"
    );
    assert_eq!(flow(&sim, household, Flow::Built, "core:good/thatch"), 0.0);
}
