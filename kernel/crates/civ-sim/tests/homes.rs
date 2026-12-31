//! Homes chosen among building programs (M3b slice O, ADR-0009 §1): a household builds the
//! cheapest home, hut or bays, that covers its members and its goods, and its means buy more
//! floor; goods beyond the room under its roofs keep as in the open, and a storehouse beside its
//! home raises them when they would lose more there than it costs (ADR-0009 §7).

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::build::{self, HomeNeed, Shape, StoreNeed};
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

fn program(id: &str) -> usize {
    content()
        .catalog
        .building_index(id)
        .unwrap_or_else(|| panic!("{id}"))
}

const CARRY: f64 = 20.0;

/// The floor of `shape` of program `p`, its living floor and its room for goods.
fn gives(p: usize, shape: Shape) -> (f64, f64, f64) {
    let def = &content().catalog.buildings[p];
    let c = def
        .shapes
        .iter()
        .find(|c| c.shape == shape)
        .expect("a shape of the program");
    (c.floor_m2, c.living_m2, c.storage_kg)
}

fn hours(p: usize, shape: Shape) -> f64 {
    let def = &content().catalog.buildings[p];
    def.shapes
        .iter()
        .find(|c| c.shape == shape)
        .expect("a shape of the program")
        .hours(CARRY)
}

#[test]
fn five_with_nothing_spare_get_the_cheaper_hut_and_room_to_live() {
    let (hut, longhouse) = (
        program("core:building/hut"),
        program("core:building/longhouse"),
    );
    let need = HomeNeed {
        residents: 5,
        storage_kg: 1_200.0,
    };
    let buildings = &content().catalog.buildings;
    let (p, shape) =
        build::first_home(buildings, &[hut, longhouse], need, CARRY, 0.0, 1e9).expect("a home");
    assert_eq!(p, hut, "a hut costs less than bays for five");
    let (floor, living, room) = gives(p, shape);
    assert!(living >= 30.0, "{living} m² to live in");
    assert!(room >= 1_200.0, "room for its goods: {room} kg");
    assert_eq!(floor, living);
    // The longhouse that would cover them costs more.
    let cheapest_bays = buildings[longhouse]
        .shapes
        .iter()
        .filter(|c| c.living_m2 >= 30.0 && c.storage_kg >= 1_200.0)
        .map(|c| c.hours(CARRY))
        .fold(f64::INFINITY, f64::min);
    assert!(cheapest_bays > hours(p, shape));
    // A household that may build only huts gets what it got before programs: the hut its
    // members need, a decimetre at a time.
    let only_huts = build::first_home(buildings, &[hut], need, CARRY, 0.0, 1e9);
    assert_eq!(only_huts, Some((hut, Shape::Round { radius: 310 })));
}

#[test]
fn surplus_grain_gets_a_loft_large_enough() {
    let (hut, longhouse) = (
        program("core:building/hut"),
        program("core:building/longhouse"),
    );
    let buildings = &content().catalog.buildings;
    // More grain than the largest hut holds.
    let largest_hut = buildings[hut]
        .shapes
        .iter()
        .map(|c| c.storage_kg)
        .fold(0.0, f64::max);
    let need = HomeNeed {
        residents: 5,
        storage_kg: largest_hut + 2_000.0,
    };
    let (p, shape) =
        build::first_home(buildings, &[hut, longhouse], need, CARRY, 0.0, 1e9).expect("a home");
    assert_eq!(p, longhouse);
    let Shape::Bays { lofts, .. } = shape else {
        panic!("{shape:?}");
    };
    assert!(
        lofts > 0,
        "a loft is cheaper room for goods than a bay: {shape:?}"
    );
    let (_, living, room) = gives(p, shape);
    assert!(
        room >= need.storage_kg,
        "{room} kg for {} kg",
        need.storage_kg
    );
    assert!(living >= 30.0);
    // A household that cannot build bays does what it can: the hut that holds the most.
    let (p, shape) = build::first_home(buildings, &[hut], need, CARRY, 0.0, 1e9).expect("a hut");
    assert_eq!(p, hut);
    assert_eq!(gives(p, shape).2, largest_hut);
}

#[test]
fn more_means_never_give_less_floor() {
    let (hut, longhouse) = (
        program("core:building/hut"),
        program("core:building/longhouse"),
    );
    let buildings = &content().catalog.buildings;
    for (programs, need) in [
        (
            vec![hut, longhouse],
            HomeNeed {
                residents: 5,
                storage_kg: 1_000.0,
            },
        ),
        (
            vec![hut, longhouse],
            HomeNeed {
                residents: 12,
                storage_kg: 2_500.0,
            },
        ),
        (
            vec![longhouse],
            HomeNeed {
                residents: 4,
                storage_kg: 800.0,
            },
        ),
    ] {
        let mut last = 0.0;
        for budget in [0.0, 50.0, 100.0, 200.0, 400.0, 800.0, 1_600.0, 3_200.0, 1e9] {
            let (p, shape) =
                build::first_home(buildings, &programs, need, CARRY, budget, 1e9).expect("a home");
            let (floor, _, _) = gives(p, shape);
            assert!(floor + 1e-9 >= last, "{budget} h: {floor} m² after {last}");
            last = floor;
        }
        // Short of time, never less than what covers its need.
        let (p, shape) =
            build::first_home(buildings, &programs, need, CARRY, 1e9, 0.0).expect("a home");
        let (p0, base) =
            build::first_home(buildings, &programs, need, CARRY, 0.0, 1e9).expect("a home");
        assert_eq!((p, shape), (p0, base));
    }
    // A household of twelve outgrows the largest hut, and bays house it.
    let (p, shape) = build::first_home(
        buildings,
        &[hut, longhouse],
        HomeNeed {
            residents: 12,
            storage_kg: 2_500.0,
        },
        CARRY,
        0.0,
        1e9,
    )
    .expect("a home");
    assert_eq!(p, longhouse);
    assert!(gives(p, shape).1 >= 6.0 + 4.8 * 12.0);
}

/// The fewest hours of a new home (`new_home_least_h`, the bound a household with a home is
/// passed over by before its means are worked out) are those at which `new_home` first finds
/// one: at a budget of them it finds a home of them, a whisker below them none; and where there
/// are none, it finds none at any budget.
#[test]
fn a_new_homes_fewest_hours_are_the_budget_new_home_first_finds_one_at() {
    let (hut, longhouse) = (
        program("core:building/hut"),
        program("core:building/longhouse"),
    );
    let buildings = &content().catalog.buildings;
    let hours = |p: usize, shape: Shape| {
        buildings[p]
            .shapes
            .iter()
            .find(|c| c.shape == shape)
            .map(|c| c.hours(CARRY))
            .expect("a shape of its program")
    };
    let mut found = 0;
    for (programs, need) in [
        (
            vec![hut, longhouse],
            HomeNeed {
                residents: 5,
                storage_kg: 1_000.0,
            },
        ),
        (
            vec![hut, longhouse],
            HomeNeed {
                residents: 12,
                storage_kg: 2_500.0,
            },
        ),
        (
            vec![longhouse],
            HomeNeed {
                residents: 4,
                storage_kg: 800.0,
            },
        ),
    ] {
        for current in [0.0, 10.0, 25.0, 40.0, 80.0, 150.0, 400.0] {
            for time_h in [1e9, 400.0, 150.0, 60.0] {
                let least =
                    build::new_home_least_h(buildings, &programs, need, current, CARRY, time_h);
                let at = |budget: f64| {
                    build::new_home(buildings, &programs, need, current, CARRY, budget, time_h)
                };
                let Some(least) = least else {
                    assert_eq!(
                        at(1e12),
                        None,
                        "{current} m², {time_h} h: none at any budget"
                    );
                    continue;
                };
                found += 1;
                let (p, shape) = at(least).unwrap_or_else(|| {
                    panic!("{current} m², {time_h} h: a home at its fewest hours, {least}")
                });
                assert_eq!(hours(p, shape), least, "{current} m², {time_h} h");
                assert_eq!(
                    at(least * (1.0 - 1e-9)),
                    None,
                    "{current} m², {time_h} h: none below its fewest hours, {least}"
                );
            }
        }
    }
    assert!(found > 10, "new homes within reach: {found}");
}

#[test]
fn a_frame_home_stands_where_it_is_designed_with_its_door_toward_the_hearth() {
    let longhouse = program("core:building/longhouse");
    let def = &content().catalog.buildings[longhouse];
    let shape = Shape::Bays {
        bays: 3,
        storeys: 1,
        lofts: 1,
    };
    // The hearth lies 20 m south.
    let spec = build::design_shape(
        def,
        &content().catalog.goods,
        shape,
        (100.0, 100.0),
        Some((100.0, 120.0)),
    )
    .expect("a design");
    let rules = &def.rules;
    let e = civ_grammar::expand(&spec, rules).expect("it expands");
    let (dx, dy, facing) = e.door;
    assert_eq!(facing, 16_384, "the door faces south, toward the hearth");
    assert!(dy > 10_000 && (dx - 10_000).abs() <= 1, "{dx} {dy}");
    assert_eq!(build::floor_m2(&spec), e.floor_area_m2);
    assert_eq!(build::centre_m(&spec), (100.0, 100.0));
    // A hut shape is no frame design.
    assert!(
        build::design_shape(
            def,
            &content().catalog.goods,
            Shape::Round { radius: 300 },
            (0.0, 0.0),
            None
        )
        .is_none()
    );
}

fn world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Homes".to_owned(),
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

#[test]
fn founders_who_know_only_huts_build_huts() {
    let mut sim = world(3);
    sim.advance_minutes(20 * 24 * 60).expect("advances");
    assert!(!sim.land().buildings.is_empty(), "homes are begun");
    for b in &sim.land().buildings {
        assert_eq!(b.spec.program, "core:building/hut");
    }
}

#[test]
fn a_household_that_knows_framing_and_has_grain_to_keep_builds_bays_with_lofts() {
    let mut sim = world(3);
    let grain = content()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/grain")
        .expect("grain");
    // Before anyone plans a home: the eldest adult of the first household learns jointed framing
    // from the observer, and the household holds more grain than the largest hut has room for.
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
            h.stores[grain] += 7_000.0;
        }
    }
    sim.introduce_technique(who, "core:technique/jointed_frame", false)
        .expect("introduced");
    let mut home = None;
    for _ in 0..20 {
        sim.advance_minutes(24 * 60).expect("advances");
        home = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.household == household)
            .cloned();
        if home.is_some() {
            break;
        }
    }
    let home = home.expect("it begins a home");
    assert_eq!(home.spec.program, "core:building/longhouse");
    let lofts = home.spec.params[civ_grammar::frame_params::LOFT_BAYS];
    assert!(lofts != 0, "lofts for its grain");
    let def = &content().catalog.buildings[program("core:building/longhouse")];
    let e = civ_grammar::expand(&home.spec, &def.rules).expect("expands");
    assert!(
        e.storage_total_kg() >= 7_000.0,
        "{} kg",
        e.storage_total_kg()
    );
    // Every other household knows only huts.
    for b in sim
        .land()
        .buildings
        .iter()
        .filter(|b| b.household != household)
    {
        assert_eq!(b.spec.program, "core:building/hut");
    }
}

fn good(id: &str) -> usize {
    content()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn a_granary_must_save_more_than_it_costs_and_be_paid_for() {
    let granary = program("core:building/granary");
    let (buildings, goods) = (&content().catalog.buildings, &content().catalog.goods);
    let grain = good("core:good/grain");
    let hours: Vec<f64> = buildings[granary]
        .shapes
        .iter()
        .map(|c| c.hours(CARRY))
        .collect();
    let cheapest = hours.iter().copied().fold(f64::INFINITY, f64::min);
    // Grain worth half an hour a kilogram, over three years.
    let cost = vec![0.5; goods.len()];
    let mut overflow = vec![0.0; goods.len()];
    let choose = |overflow: &[f64], budget: f64, time: f64| {
        build::storehouse(
            buildings,
            &[granary],
            &StoreNeed {
                overflow,
                cost_h: &cost,
                raised_factor: 2.0,
                horizon_days: 1095.0,
            },
            goods,
            CARRY,
            budget,
            time,
        )
    };
    // A tonne beyond the room saves less than any granary costs.
    overflow[grain] = 1_000.0;
    assert_eq!(choose(&overflow, 1e9, 1e9), None);
    // Eight tonnes are worth raising: the granary chosen saves more than it costs.
    overflow[grain] = 8_000.0;
    let (p, shape) = choose(&overflow, 1e9, 1e9).expect("a granary");
    assert_eq!(p, granary);
    let c = buildings[granary]
        .shapes
        .iter()
        .find(|c| c.shape == shape)
        .expect("its shape");
    let saves = build::store_saves_h(&overflow, goods, &cost, c.room_kg, 2.0, 1095.0);
    assert!(
        saves > c.hours(CARRY),
        "{saves} h saved for {} h",
        c.hours(CARRY)
    );
    // On a raised floor grain loses a quarter as fast as in the open here: 5 % a year under a
    // roof, twice as long raised, against 16 % in the open.
    let open = 0.5f64.powf(1095.0 / 1560.0);
    let raised = 0.5f64.powf(1095.0 / (4932.0 * 2.0));
    let held = c.room_kg[civ_grammar::storage::RAISED].min(8_000.0);
    assert!(
        (saves - held * (raised - open) * 0.5).abs() < 1e-6,
        "{saves}"
    );
    // Without the means to pay for one in full, or the time to build it, none.
    assert_eq!(choose(&overflow, cheapest - 1.0, 1e9), None);
    assert_eq!(choose(&overflow, 1e9, cheapest - 1.0), None);
    // Goods that keep no better under a roof are not worth one.
    let mut meat = vec![0.0; goods.len()];
    meat[good("core:good/meat")] = 8_000.0;
    assert_eq!(choose(&meat, 1e9, 1e9), None);
}

/// World `seed`'s first household, given a finished hut at its home, `extra` kilograms more of
/// good `id`, and an eldest adult who knows jointed framing: its id and its home.
fn housed_framers(seed: u64, id: &str, extra: f64) -> (Sim, PermanentId, (f32, f32)) {
    let mut sim = world(seed);
    without_clay(&mut sim);
    let (household, who, home) = {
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
        (h.id, who, h.home)
    };
    let hut = &content().catalog.buildings[program("core:building/hut")];
    let spec = build::design_shape(
        hut,
        &content().catalog.goods,
        Shape::Round { radius: 310 },
        home,
        None,
    )
    .expect("a hut");
    sim.place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
    let g = good(id);
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[g] += extra;
        }
    }
    sim.introduce_technique(who, "core:technique/jointed_frame", false)
        .expect("introduced");
    (sim, household, home)
}

/// No body of clay to be found and dug: what a household builds, and the earth its building
/// moves, are not drawn by a find of clay on its first days. In world 3 a household of the first
/// settlement walks past a body of clay on the first day once trips go where the harvest is
/// richest (M11d, thirteenth part), and then digs it and makes pots for weeks.
fn without_clay(sim: &mut Sim) {
    let clay = good("core:good/clay");
    sim.land_mut_for_tests()
        .deposits
        .retain(|d| usize::from(d.body.good) != clay);
    sim.people_mut_for_tests().rebuild_indexes();
}

/// The first building other than its hut that `household` begins within `days` days.
fn second_building(sim: &mut Sim, household: PermanentId, days: u32) -> Option<civ_land::Building> {
    for _ in 0..days {
        sim.advance_minutes(24 * 60).expect("advances");
        let found = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.household == household && b.spec.program != "core:building/hut")
            .cloned();
        if found.is_some() {
            return found;
        }
    }
    None
}

#[test]
fn with_grain_beyond_its_roof_and_the_means_a_household_raises_a_granary_beside_its_home() {
    let (mut sim, household, home) = housed_framers(3, "core:good/grain", 8_000.0);
    let b = second_building(&mut sim, household, 20).expect("it begins a store");
    assert_eq!(b.spec.program, "core:building/granary");
    let (x, y) = build::centre_m(&b.spec);
    let away = f64::from(x - home.0).hypot(f64::from(y - home.1));
    assert!(away <= 30.0 + 1e-3, "{away} m from home");
    let plot = sim
        .land()
        .plots
        .iter()
        .find(|p| p.id == b.plot)
        .expect("its plot");
    assert_eq!(plot.use_, civ_land::PlotUse::Store);
    // Its door faces the home, and the household lives where it did.
    let def = &content().catalog.buildings[program("core:building/granary")];
    let e = civ_grammar::expand(&b.spec, &def.rules).expect("expands");
    let (dx, dy) = (
        f64::from(e.door.0) / 100.0 - f64::from(x),
        f64::from(e.door.1) / 100.0 - f64::from(y),
    );
    let (hx, hy) = (f64::from(home.0 - x), f64::from(home.1 - y));
    assert!(
        dx * hx + dy * hy > 0.0,
        "door ({dx}, {dy}) and home ({hx}, {hy})"
    );
    let lives = sim
        .people()
        .households
        .iter()
        .find(|(_, h)| h.id == household)
        .map(|(_, h)| h.home)
        .expect("the household");
    assert_eq!(lives, home);
}

#[test]
fn lacking_the_means_a_household_raises_no_granary() {
    // As much beyond its roof, but seed it keeps for sowing: it has nothing to spare for one.
    let (mut sim, household, _) = housed_framers(3, "core:good/seed_grain", 8_000.0);
    assert_eq!(second_building(&mut sim, household, 20), None);
}

#[test]
fn a_finished_granary_raises_what_the_hut_has_no_room_for() {
    let (mut sim, household, home) = housed_framers(3, "core:good/grain", 8_000.0);
    let goods = &content().catalog.goods;
    let grain = good("core:good/grain");
    let before = sim.people().household(household).expect("it").clone();
    let granary = &content().catalog.buildings[program("core:building/granary")];
    let shape = Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts: 0,
    };
    let spec = build::design_shape(granary, goods, shape, (home.0 + 15.0, home.1), Some(home))
        .expect("a granary");
    sim.place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
    let after = sim.people().household(household).expect("it").clone();
    assert_eq!(after.keeping.raised_kg, 7_500.0);
    assert_eq!(after.keeping.roofed_kg, before.keeping.roofed_kg);
    // A year on, uneaten: the grain the hut had no room for lost 16 % in the open; on the
    // granary's floor it loses about 2.5 %.
    let year = civ_core::SimTime::from_minutes(sim.now().minutes() + 365 * 24 * 60);
    let kept = |h: &civ_agents::Household| h.stores_at_time(year, goods, &|_| 0.0)[grain];
    let (open, raised) = (kept(&before), kept(&after));
    assert!(raised > open + 500.0, "{raised} kg against {open} kg");
}

/// Timber a household of world 3 can spare that pays for a workshop with places for five (999 h
/// of work) but not one for ten (1,783 h): it puts 0.3 of what it can spare, at its own cost of
/// cutting timber, into a building. That cost moves within the household's first day, from
/// 0.125 h a kilogram to 0.083 and back near it, so the means run from 1,095 h to 1,650 h. At
/// 40,000 kg they fell to 998 h at the lower cost, a workshop's hour short, and a household that
/// set to building in that hour began a larger hut instead (2026-12-01: carrying counted in the
/// work a field still needs moved its day by minutes onto that hour).
const WORKSHOP_TIMBER_KG: f64 = 44_000.0;

/// A workshop of `household` making sickles, as if `at_once` of its people had just worked for it
/// at once: its id.
fn busy_firm(sim: &mut Sim, household: PermanentId, at_once: u8) -> PermanentId {
    let (now, goods) = (sim.now(), content().catalog.goods.len());
    let sickle = good("core:good/sickle") as u16;
    let id = sim.allocate_id_for_tests();
    let pop = sim.people_mut_for_tests();
    let (founder, settlement) = {
        let h = pop.household(household).expect("the household");
        (h.members[0], h.settlement)
    };
    let mut firm =
        civ_agents::firm::Firm::new(id, household, founder, settlement, sickle, goods, now);
    firm.saw_at_once(at_once, now.day_index());
    pop.firms.push(firm);
    id
}

#[test]
fn a_firm_with_more_at_work_than_a_home_has_room_for_builds_a_workshop() {
    // Its means are timber it can spare, which takes no room under a roof: no store is wanted.
    let (mut sim, household, home) = housed_framers(3, "core:good/timber", WORKSHOP_TIMBER_KG);
    let firm = busy_firm(&mut sim, household, 3);
    let b = second_building(&mut sim, household, 20).expect("it begins a workshop");
    assert_eq!(b.spec.program, "core:building/workshop");
    assert_eq!(b.firm, Some(firm), "built for the firm");
    let (x, y) = build::centre_m(&b.spec);
    let away = f64::from(x - home.0).hypot(f64::from(y - home.1));
    assert!(away <= 30.0 + 1e-3, "{away} m from home");
    let plot = sim
        .land()
        .plots
        .iter()
        .find(|p| p.id == b.plot)
        .expect("its plot");
    assert_eq!(plot.use_, civ_land::PlotUse::Work);
    // Places for all three, and the household lives where it did.
    let def = &content().catalog.buildings[program("core:building/workshop")];
    let e = civ_grammar::expand(&b.spec, &def.rules).expect("expands");
    assert!(e.work_places >= 3, "{} places", e.work_places);
    let lives = sim.people().household(household).expect("it").home;
    assert_eq!(lives, home);
}

#[test]
fn a_firm_its_home_has_room_for_builds_no_workshop() {
    // Two at work at once fit in a home: a firm alone is no reason to build.
    let (mut sim, household, _) = housed_framers(3, "core:good/timber", 40_000.0);
    busy_firm(&mut sim, household, 2);
    let b = second_building(&mut sim, household, 20);
    assert!(
        b.as_ref()
            .is_none_or(|b| b.spec.program != "core:building/workshop"),
        "{b:?}"
    );
}

#[test]
fn a_firm_works_in_its_workshop_once_roofed_and_the_building_outlasts_it() {
    let (mut sim, household, home) = housed_framers(3, "core:good/grain", 0.0);
    let firm = busy_firm(&mut sim, household, 3);
    let catalog = content().catalog.clone();
    let def = &catalog.buildings[program("core:building/workshop")];
    let shape = Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts: 0,
    };
    let at = (home.0 + 15.0, home.1);
    let spec = build::design_shape(def, &catalog.goods, shape, at, Some(home)).expect("designed");
    let site = build::centre_m(&spec);
    // Walls up but no roof: it works at home.
    let id = sim
        .place_building_for_tests(household, spec, 2)
        .expect("placed");
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == id {
            b.firm = Some(firm);
        }
    }
    assert_eq!(sim.people().firm_site(sim.land(), &catalog, firm), None);
    // Roofed, it works there.
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == id {
            b.stage = civ_grammar::Stage::ALL.len() as u8;
        }
    }
    assert_eq!(
        sim.people().firm_site(sim.land(), &catalog, firm),
        Some(site)
    );
    // Its firm closes; the building stays, and another of the household's firms works in it.
    let now = sim.now();
    for f in sim.people_mut_for_tests().firms.iter_mut() {
        if f.id == firm {
            f.closed = Some((now, civ_agents::firm::Exit::Idle));
        }
    }
    let b = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == id)
        .expect("still standing");
    assert!(sim.people().free_workshop(&catalog, b));
    let next = sim.allocate_id_for_tests();
    {
        let goods = catalog.goods.len();
        let pop = sim.people_mut_for_tests();
        let founder = pop.household(household).expect("it").members[0];
        pop.firms.push(civ_agents::firm::Firm::new(
            next, household, founder, None, 0, goods, now,
        ));
    }
    // Until the building is handed on the new firm works at home; by the next day it has it,
    // and the map hears of the change.
    assert_eq!(sim.people().firm_site(sim.land(), &catalog, next), None);
    let rev = civ_sim::frames::buildings::buildings_rev(&sim);
    sim.advance_minutes(24 * 60).expect("advances");
    assert_eq!(
        sim.people().firm_site(sim.land(), &catalog, next),
        Some(site)
    );
    let b = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == id)
        .expect("still standing");
    assert_eq!(b.firm, Some(next));
    assert_ne!(civ_sim::frames::buildings::buildings_rev(&sim), rev);
}

#[test]
fn a_closed_firms_workshop_goes_to_the_oldest_firm_without_one() {
    let (mut sim, household, home) = housed_framers(3, "core:good/grain", 0.0);
    let catalog = content().catalog.clone();
    let def = &catalog.buildings[program("core:building/workshop")];
    let shape = Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts: 0,
    };
    let spec = build::design_shape(
        def,
        &catalog.goods,
        shape,
        (home.0 + 15.0, home.1),
        Some(home),
    )
    .expect("designed");
    // A workshop no firm works in, and two firms without one.
    let shop = sim
        .place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
    let older = busy_firm(&mut sim, household, 1);
    let newer = busy_firm(&mut sim, household, 1);
    assert!(older < newer);
    sim.advance_minutes(24 * 60).expect("advances");
    let b = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == shop)
        .expect("standing");
    assert_eq!(b.firm, Some(older));
    assert_eq!(sim.people().firm_site(sim.land(), &catalog, newer), None);
}

#[test]
fn a_firm_busier_than_any_workshop_gets_the_largest() {
    let catalog = &content().catalog;
    let shop = program("core:building/workshop");
    let most = catalog.buildings[shop]
        .shapes
        .iter()
        .map(|c| c.work_places)
        .max()
        .expect("shapes");
    let largest = build::workshop(&catalog.buildings, &[shop], most, CARRY, 1e9, 1e9);
    assert!(largest.is_some());
    assert_eq!(
        build::workshop(&catalog.buildings, &[shop], most + 20, CARRY, 1e9, 1e9),
        largest
    );
}

/// A firm of ten or fewer still gets a workshop where its household could build a works hall, one
/// of eleven or more a hall with places for them, and one whose means or time are short of any
/// hall the largest workshop, as before there were halls (slice B21).
#[test]
fn a_firm_past_a_workshops_places_gets_a_hall_where_it_can_pay_for_one() {
    let (shop, hall) = (
        program("core:building/workshop"),
        program("core:building/workshop_hall"),
    );
    let buildings = &content().catalog.buildings;
    let choose = |at_once: u32, budget: f64, time: f64| {
        build::workshop(buildings, &[shop, hall], at_once, CARRY, budget, time)
    };
    let places = |(p, shape): (usize, Shape)| {
        buildings[p]
            .shapes
            .iter()
            .find(|c| c.shape == shape)
            .expect("a shape of its program")
            .work_places
    };
    let most = |p: usize| {
        buildings[p]
            .shapes
            .iter()
            .map(|c| c.work_places)
            .max()
            .expect("shapes")
    };
    let least_h = |p: usize| {
        buildings[p]
            .shapes
            .iter()
            .map(|c| c.hours(CARRY))
            .fold(f64::INFINITY, f64::min)
    };
    let (shop_most, hall_most) = (most(shop), most(hall));
    // Up to a workshop's places, what it got when workshops were all there was.
    for at_once in 1..=shop_most {
        let alone = build::workshop(buildings, &[shop], at_once, CARRY, 1e9, 1e9);
        assert_eq!(choose(at_once, 1e9, 1e9), alone, "{at_once} at once");
    }
    // Past them, a hall with places for all; past the largest hall's, the largest.
    for at_once in shop_most + 1..=hall_most {
        let got = choose(at_once, 1e9, 1e9).expect("a hall");
        assert_eq!(got.0, hall, "{at_once} at once");
        assert!(places(got) >= at_once, "{at_once} at once: {got:?}");
    }
    let largest = choose(hall_most + 9, 1e9, 1e9).expect("the largest hall");
    assert_eq!((largest.0, places(largest)), (hall, hall_most));
    // An hour short of the least hall, in means or in time, the largest workshop; short of that
    // too, none.
    let largest_shop = build::workshop(buildings, &[shop], shop_most, CARRY, 1e9, 1e9);
    let short = least_h(hall) - 1.0;
    assert_eq!(choose(shop_most + 1, short, 1e9), largest_shop);
    assert_eq!(choose(shop_most + 1, 1e9, short), largest_shop);
    let shop_h = largest_shop.map(|(p, shape)| hours(p, shape));
    let shop_h = shop_h.expect("the largest workshop");
    assert_eq!(choose(shop_most + 1, shop_h - 1.0, 1e9), None);
}

/// A firm leaves the building it works in only for one with places for all it needs and a quarter
/// more than it has, at the hours that takes and no other; never while it has room, and never for
/// one its household cannot pay for (slice B21).
#[test]
fn a_firm_leaves_its_workshop_only_for_a_roomier_one_it_can_pay_for() {
    let (shop, hall) = (
        program("core:building/workshop"),
        program("core:building/workshop_hall"),
    );
    let buildings = &content().catalog.buildings;
    let choose = |programs: &[usize], now: u32, need: u32, budget: f64, time: f64| {
        build::roomier_workshop(buildings, programs, (now, need), CARRY, budget, time)
    };
    let of = |(p, shape): (usize, Shape)| {
        let def = &buildings[p];
        let c = def.shapes.iter().find(|c| c.shape == shape);
        let c = c.expect("a shape of its program");
        (c.work_places, c.hours(CARRY))
    };
    let both = [shop, hall];
    // Room for all it needs: none. One more: a workshop with a quarter more places.
    assert_eq!(choose(&both, 5, 5, 1e9, 1e9), None);
    assert_eq!(choose(&both, 5, 0, 1e9, 1e9), None);
    let next = choose(&both, 5, 6, 1e9, 1e9).expect("a workshop");
    let (places, hours) = of(next);
    assert_eq!(next.0, shop);
    assert!(places >= 7, "{places} places");
    // Its hours in means and in time, not an hour less of either.
    assert_eq!(choose(&both, 5, 6, hours, hours), Some(next));
    assert_eq!(choose(&both, 5, 6, hours - 1.0, 1e9), None);
    assert_eq!(choose(&both, 5, 6, 1e9, hours - 1.0), None);
    // In the largest workshop there is, only a hall is roomier: none for those who know of none,
    // or whose means are a workshop's.
    let most = buildings[shop].shapes.iter().map(|c| c.work_places).max();
    let most = most.expect("shapes");
    assert_eq!(choose(&[shop], most, most + 1, 1e9, 1e9), None);
    let into = choose(&both, most, most + 1, 1e9, 1e9).expect("a hall");
    let (places, hours) = of(into);
    assert_eq!(into.0, hall);
    assert!(f64::from(places) >= f64::from(most) * 1.25, "{places}");
    assert_eq!(choose(&both, most, most + 1, hours - 1.0, 1e9), None);
}

/// A house for drives is asked for by more kilowatts than its program names and not by as many,
/// has a place for each, at the hours that takes and no other; and no firm is given one for a
/// workshop (slice B21).
#[test]
fn a_power_house_is_for_more_drives_than_a_workshop_has_room_for() {
    let (shop, power) = (
        program("core:building/workshop"),
        program("core:building/workshop_power_house"),
    );
    let buildings = &content().catalog.buildings;
    let asked = buildings[power].when.drive_kw;
    let choose = |kw: f64, drives: u32, budget: f64, time: f64| {
        build::power_house(buildings, &[shop, power], (kw, drives), CARRY, budget, time)
    };
    assert_eq!(choose(0.0, 0, 1e9, 1e9), None);
    assert_eq!(choose(asked, 2, 1e9, 1e9), None);
    let (p, shape) = choose(asked + 0.1, 2, 1e9, 1e9).expect("a power house");
    assert_eq!(p, power);
    let least = hours(p, shape);
    assert_eq!(choose(asked + 0.1, 2, least, least), Some((p, shape)));
    assert_eq!(choose(asked + 0.1, 2, least - 1.0, 1e9), None);
    assert_eq!(choose(asked + 0.1, 2, 1e9, least - 1.0), None);
    let places = |shape: Shape| {
        let c = buildings[power].shapes.iter().find(|c| c.shape == shape);
        c.expect("its shape").work_places
    };
    let most = buildings[power].shapes.iter().map(|c| c.work_places).max();
    let most = most.expect("shapes");
    for drives in 1..=most {
        let (_, shape) = choose(100.0, drives, 1e9, 1e9).expect("room for them");
        assert!(places(shape) >= drives);
    }
    assert_eq!(choose(1_000.0, most + 1, 1e9, 1e9), None);
    for at_once in [1, 8, 30] {
        let alone = build::workshop(buildings, &[shop], at_once, CARRY, 1e9, 1e9);
        assert_eq!(
            build::workshop(buildings, &[shop, power], at_once, CARRY, 1e9, 1e9),
            alone
        );
        assert_eq!(
            build::workshop(buildings, &[power], at_once, CARRY, 1e9, 1e9),
            None
        );
    }
}

/// A household with a dynamo and the engine that turns it, one its own and one its firm's, raises
/// a house for them; with either alone, or any number of wheels, it does not. It has one, which no
/// firm is given; and when that has fallen it builds another and the ruin goes. While one is only
/// roofed, what it builds with is kept to finish it, so it begins nothing else.
#[test]
fn a_household_houses_its_drives_and_gives_the_house_to_no_firm() {
    let catalog = &content().catalog;
    let (dynamo, engine) = ("core:good/dynamo", "core:good/gas_engine");
    for (seed, own, its_firms) in [(3, dynamo, engine), (4, engine, dynamo)] {
        let (mut sim, household, _) = housed_framers(seed, "core:good/timber", MUCH_TIMBER_KG);
        add(&mut sim, household, "core:good/thatch", 40_000.0);
        let who = sim.people().household(household).expect("it").members[0];
        let firm = busy_firm(&mut sim, household, 1);
        add(&mut sim, household, "core:good/water_wheel", 6.0);
        assert_eq!(begins(&mut sim, household), None, "six wheels");
        add(&mut sim, household, own, 1.0);
        assert_eq!(begins(&mut sim, household), None, "and {own}");
        let g = good(its_firms);
        for f in sim.people_mut_for_tests().firms.iter_mut() {
            if f.id == firm {
                f.stores[g] = 1.0;
            }
        }
        let house = begins(&mut sim, household).expect("a power house");
        let b = building(&sim, house).expect("begun").clone();
        assert_eq!(b.spec.program, "core:building/workshop_power_house");
        assert_eq!(b.firm, None);
        assert_eq!(begins(&mut sim, household), None, "one is going up");
        roof(&mut sim, who, house);
        assert_eq!(begins(&mut sim, household), None, "one stands");
        // Its firm works at home still, now and on the days after, and once busy gets a workshop:
        // when the house is finished, for until then its timber is kept for that.
        let stands = building(&sim, house).expect("it");
        assert!(!stands.finished());
        assert!(!sim.people().free_workshop(catalog, stands));
        sim.with_ctx_for_tests(|pop, ctx| pop.hand_on_workshops(ctx.land, ctx.catalog));
        assert_eq!(building(&sim, house).expect("it").firm, None);
        assert_eq!(sim.people().firm_site(sim.land(), catalog, firm), None);
        at_work(&mut sim, firm, 4);
        assert_eq!(begins(&mut sim, household), None, "the house first");
        finish(&mut sim, who, house);
        let shop = begins(&mut sim, household).expect("a workshop");
        let b = building(&sim, shop).expect("begun");
        assert_eq!(b.spec.program, "core:building/workshop");
        assert_eq!(b.firm, Some(firm));
        finish(&mut sim, who, shop);
        assert_eq!(building(&sim, house).expect("it").firm, None);
        assert_eq!(begins(&mut sim, household), None, "both stand");
        // It falls: another is built, and the ruin cleared as its roof goes on.
        for x in sim.land_mut_for_tests().buildings.iter_mut() {
            if x.id == house {
                x.stage = civ_grammar::Stage::ALL.len() as u8;
                x.state = civ_land::BuildingState::Ruin;
            }
        }
        let again = begins(&mut sim, household).expect("another power house");
        let b = building(&sim, again).expect("begun");
        assert_eq!(b.spec.program, "core:building/workshop_power_house");
        roof(&mut sim, who, again);
        assert!(building(&sim, house).is_none(), "the ruin is cleared");
    }
}

/// Rooms to let are weighed with a home only when they give as much floor to sleep on, hold what
/// it holds, are roomier than the home there is, and are within the means (slice B21).
#[test]
fn rooms_are_weighed_with_a_home_they_sleep_as_many_as() {
    let (house, rooms) = (
        program("core:building/longhouse"),
        program("core:building/yard_rooms"),
    );
    let buildings = &content().catalog.buildings;
    let of = |p: usize, shape: Shape| {
        let c = buildings[p].shapes.iter().find(|c| c.shape == shape);
        c.expect("a shape of its program")
    };
    let need = |storage_kg: f64| HomeNeed {
        residents: 5,
        storage_kg,
    };
    let weigh = |chosen: Shape, storage_kg: f64, current: f64, means: f64| {
        build::rooms_alternatives(
            buildings,
            &[rooms],
            &need(storage_kg),
            (house, chosen),
            current,
            CARRY,
            &|h| h <= means,
        )
    };
    // Eight bays with lofts over all: half its floor is for sleeping.
    let long = Shape::Bays {
        bays: 8,
        storeys: 1,
        lofts: 8,
    };
    let sleeps = of(house, long).living_m2;
    let found = weigh(long, 500.0, 30.0, 1e9);
    assert_eq!(found.len(), 2, "{found:?}");
    let shapes = &buildings[rooms].shapes;
    for &(p, shape) in &found {
        assert_eq!(p, rooms);
        assert!(of(p, shape).living_m2 >= sleeps);
    }
    let open = || shapes.iter().filter(move |c| c.living_m2 >= sleeps);
    let least = open().map(|c| c.hours(CARRY)).fold(f64::INFINITY, f64::min);
    let most = open().map(|c| c.living_m2).fold(0.0, f64::max);
    assert_eq!(hours(rooms, found[0].1), least);
    assert_eq!(of(rooms, found[1].1).living_m2, most);
    // Within the means, not an hour past them.
    assert_eq!(weigh(long, 500.0, 30.0, least), [found[0]]);
    assert!(weigh(long, 500.0, 30.0, least - 1.0).is_empty());
    // Not where what the house would hold has no room in them, nor where they would be no
    // roomier than the home there is, nor beside a house that sleeps more than any of them.
    let held = of(house, long).storage_kg;
    assert!(shapes.iter().all(|c| c.storage_kg < held));
    assert!(weigh(long, held, 30.0, 1e9).is_empty());
    assert!(weigh(long, 500.0, 200.0, 1e9).is_empty());
    for c in &buildings[house].shapes {
        for (p, shape) in weigh(c.shape, 500.0, 30.0, 1e9) {
            assert!(of(p, shape).living_m2 + 1e-9 >= c.living_m2);
        }
    }
}

/// Teaches the eldest grown member of `household` technique `id`: who that is.
fn teach(sim: &mut Sim, household: PermanentId, id: &str) -> PermanentId {
    let who = {
        let (pop, now) = (sim.people(), sim.now());
        let h = pop.household(household).expect("the household");
        h.members
            .iter()
            .filter_map(|m| pop.person(*m))
            .filter(|p| p.age_years(now) >= 18.0)
            .max_by(|a, b| a.age_years(now).total_cmp(&b.age_years(now)))
            .map(|p| p.id)
            .expect("an adult")
    };
    sim.introduce_technique(who, id, false).expect("introduced");
    who
}

/// Puts `kg` more of good `id` into `household`'s stores, or takes it out, never below none.
fn add(sim: &mut Sim, household: PermanentId, id: &str, kg: f64) {
    let g = good(id);
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[g] = (h.stores[g] + kg).max(0.0);
        }
    }
}

/// `n` people have just worked for `firm` at once.
fn at_work(sim: &mut Sim, firm: PermanentId, n: u8) {
    let day = sim.now().day_index();
    for f in sim.people_mut_for_tests().firms.iter_mut() {
        if f.id == firm {
            f.most_at_once = n;
            f.most_at_once_day = day;
        }
    }
}

/// A finished workshop of `bays` bays beside `household`'s home at `home`, `firm`'s: its id.
fn give_workshop(
    sim: &mut Sim,
    household: PermanentId,
    home: (f32, f32),
    bays: i32,
    firm: PermanentId,
) -> PermanentId {
    let catalog = &content().catalog;
    let spec = build::design_shape(
        &catalog.buildings[program("core:building/workshop")],
        &catalog.goods,
        Shape::Bays {
            bays,
            storeys: 1,
            lofts: 0,
        },
        (home.0 + 15.0, home.1),
        Some(home),
    )
    .expect("designed");
    let id = sim
        .place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == id {
            b.firm = Some(firm);
        }
    }
    id
}

fn building(sim: &Sim, id: PermanentId) -> Option<&civ_land::Building> {
    sim.land().buildings.iter().find(|b| b.id == id)
}

fn places(b: &civ_land::Building) -> u32 {
    let def = &content().catalog.buildings[program(&b.spec.program)];
    civ_grammar::expand(&b.spec, &def.rules)
        .expect("expands")
        .work_places
}

/// The building `household` would begin beside its home now, begun, with hands enough about it
/// that the season is not what stops it, its home being all it wants.
fn begins(sim: &mut Sim, household: PermanentId) -> Option<PermanentId> {
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_for_tests(ctx, household, 100.0, Some(1e9)))
}

/// `who` works on building `id` until its roof is on.
fn roof(sim: &mut Sim, who: PermanentId, id: PermanentId) {
    for _ in 0..civ_grammar::Stage::ALL.len() {
        if building(sim, id).is_some_and(civ_land::Building::roofed) {
            return;
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.build_work_for_tests(ctx, who, id, 1e5));
    }
    let b = building(sim, id).expect("it stands");
    assert!(b.roofed(), "at stage {} after {} h", b.stage, b.work_h);
}

/// `who` works on building `id` until it is finished.
fn finish(sim: &mut Sim, who: PermanentId, id: PermanentId) {
    roof(sim, who, id);
    sim.with_ctx_for_tests(|pop, ctx| pop.build_work_for_tests(ctx, who, id, 1e5));
    let b = building(sim, id).expect("it stands");
    assert!(b.finished(), "at stage {} after {} h", b.stage, b.work_h);
}

/// Timber enough for any of the works these scenes raise.
const MUCH_TIMBER_KG: f64 = 400_000.0;

#[test]
fn a_firm_with_no_room_left_for_its_hands_begins_a_roomier_workshop() {
    let (mut sim, household, home) = housed_framers(3, "core:good/timber", MUCH_TIMBER_KG);
    let firm = busy_firm(&mut sim, household, 3);
    let old = give_workshop(&mut sim, household, home, 2, firm);
    let room = places(building(&sim, old).expect("it"));
    assert_eq!(begins(&mut sim, household), None, "room for three");
    at_work(&mut sim, firm, room as u8);
    assert_eq!(begins(&mut sim, household), None, "room for all {room}");
    // One more than it has places for.
    at_work(&mut sim, firm, room as u8 + 1);
    let new = begins(&mut sim, household).expect("a roomier workshop");
    let b = building(&sim, new).expect("begun");
    assert_eq!(b.spec.program, "core:building/workshop");
    assert_eq!(b.firm, Some(firm));
    assert!(places(b) > room, "{} places", places(b));
    // Until its roof is on the firm works where it did, and no other is begun.
    let catalog = &content().catalog;
    let site = build::centre_m(&building(&sim, old).expect("it").spec);
    assert_eq!(
        sim.people().firm_site(sim.land(), catalog, firm),
        Some(site)
    );
    at_work(&mut sim, firm, 9);
    assert_eq!(begins(&mut sim, household), None, "one is going up");
}

/// The machines set in a works want places for their crews, whoever has lately been at work.
#[test]
fn a_firm_whose_machines_want_more_hands_than_its_places_begins_a_hall() {
    let (mut sim, household, home) = housed_framers(3, "core:good/timber", MUCH_TIMBER_KG);
    teach(&mut sim, household, "core:technique/trussed_roof");
    let firm = busy_firm(&mut sim, household, 1);
    let old = give_workshop(&mut sim, household, home, 4, firm);
    let room = places(building(&sim, old).expect("it"));
    let goods = &content().catalog.goods;
    let set = |sim: &mut Sim, id: &str| -> u32 {
        let g = good(id);
        for f in sim.people_mut_for_tests().firms.iter_mut() {
            if f.id == firm {
                f.stores[g] = 1.0;
            }
        }
        u32::from(goods[g].tool.as_ref().expect("a machine").crew)
    };
    let mut hands = 0;
    for id in ["blast_furnace", "rolling_mill", "converter"] {
        assert!(hands <= room, "{hands} hands of {room} places");
        assert_eq!(begins(&mut sim, household), None, "{hands} of {room}");
        hands += set(&mut sim, &format!("core:good/{id}"));
    }
    assert!(hands > room, "{hands} hands of {room} places");
    let new = begins(&mut sim, household).expect("a hall");
    let b = building(&sim, new).expect("begun");
    assert_eq!(b.spec.program, "core:building/workshop_hall");
    assert!(places(b) >= hands, "{} places", places(b));
}

/// A works hall from its need to its end (slice B21): only for those who know trusses and can pay;
/// begun, saved and loaded half built; the firm moves in the moment it is roofed and leaves its
/// workshop to the household's next; and once it has fallen the firm builds again and its ruin is
/// cleared. Whichever way the days are lived.
#[test]
fn a_firm_moves_into_the_hall_it_builds_and_leaves_its_workshop_to_the_next() {
    use civ_sim::persist;
    let catalog = &content().catalog;
    for resolved in [false, true] {
        let (mut sim, household, home) = housed_framers(3, "core:good/timber", MUCH_TIMBER_KG);
        if resolved {
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        let firm = busy_firm(&mut sim, household, 12);
        let old = give_workshop(&mut sim, household, home, 4, firm);
        assert!(places(building(&sim, old).expect("it")) < 12);
        // Nobody knows trusses: no building it can raise is roomier.
        assert_eq!(begins(&mut sim, household), None);
        let who = teach(&mut sim, household, "core:technique/trussed_roof");
        // Known, and nothing to pay with.
        add(&mut sim, household, "core:good/timber", -MUCH_TIMBER_KG);
        assert_eq!(begins(&mut sim, household), None);
        add(&mut sim, household, "core:good/timber", MUCH_TIMBER_KG);
        add(&mut sim, household, "core:good/thatch", 20_000.0);
        let hall = begins(&mut sim, household).expect("a works hall");
        let b = building(&sim, hall).expect("begun").clone();
        assert_eq!(b.spec.program, "core:building/workshop_hall");
        assert_eq!(b.firm, Some(firm));
        assert!(places(&b) >= 12, "{} places", places(&b));
        // Half built, saved and loaded, it is the same world and goes on alike.
        sim.with_ctx_for_tests(|pop, ctx| pop.build_work_for_tests(ctx, who, hall, 40.0));
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
        let saves =
            commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
        let kind = commons_persist::SaveKind::Manual;
        let saved = persist::save(&mut sim, &saves, kind, "hall").expect("saves");
        let mut loaded = persist::load(&saved.path, content()).expect("loads");
        loaded.set_household_resolved(sim.household_resolved().clone());
        let same = |x: &Sim, y: &Sim, when: &str| {
            let (x, y) = (persist::encode_sections(x), persist::encode_sections(y));
            assert_eq!(x.len(), y.len());
            for (p, q) in x.iter().zip(&y) {
                assert!(p.bytes == q.bytes, "section `{}` differs {when}", p.tag);
            }
        };
        same(&sim, &loaded, "on loading");
        // Its roof on, the firm works there and nowhere else, in both; the workshop it leaves
        // stands, spare.
        for x in [&mut sim, &mut loaded] {
            roof(x, who, hall);
            let site = build::centre_m(&b.spec);
            assert_eq!(x.people().firm_site(x.land(), catalog, firm), Some(site));
            let left = building(x, old).expect("still standing");
            assert_eq!(left.firm, None);
            assert!(x.people().free_workshop(catalog, left));
        }
        same(&sim, &loaded, "once roofed");
        // The household's next firm has it by the next day.
        let next = busy_firm(&mut sim, household, 1);
        sim.advance_minutes(24 * 60).expect("advances");
        assert_eq!(building(&sim, old).expect("it").firm, Some(next));
        assert_eq!(building(&sim, hall).expect("it").firm, Some(firm));
        // The hall falls: the firm has nowhere of its own, builds again, and the ruin goes.
        for x in sim.land_mut_for_tests().buildings.iter_mut() {
            if x.id == hall {
                x.stage = civ_grammar::Stage::ALL.len() as u8;
                x.state = civ_land::BuildingState::Ruin;
            }
        }
        assert_eq!(sim.people().firm_site(sim.land(), catalog, firm), None);
        at_work(&mut sim, firm, 12);
        let again = begins(&mut sim, household).expect("it builds again");
        let who = sim.people().household(household).expect("it").members[0];
        roof(&mut sim, who, again);
        assert!(building(&sim, hall).is_none(), "the ruin is cleared");
        assert_eq!(building(&sim, again).expect("it").firm, Some(firm));
        assert_eq!(building(&sim, old).expect("it").firm, Some(next));
    }
}

/// The month's storm of about one month in a thousand (the land's weather: a median of 0.25 kPa,
/// its log spread 0.6) with the snow that may lie under it, pascals on a roof's plan.
const HARD_PEAK_PA: f64 = 1_500.0;

/// The least margin any group of a building of `shape` of program `p` keeps with its floors and
/// lofts full, people on every floor off the ground and [`HARD_PEAK_PA`] on its roof, laid at the
/// quality middling builders reach on average, and that group's kind: roofed in tile or in the
/// program's own covering, its walls the program's own (`wall` 0) or masonry of a kind (1 to 3),
/// to the taste `style`.
fn least_margin(
    p: usize,
    shape: Shape,
    tile: bool,
    wall: u8,
    style: Option<[i32; civ_agents::params::Taste::TRAITS]>,
) -> (f64, civ_grammar::GroupKind) {
    use civ_agents::structure::{self, G, Loads, Timber};
    use civ_grammar::{GroupKind, Level, Stage, frame_materials, storage};
    let catalog = &content().catalog;
    let def = &catalog.buildings[p];
    let wary = |yes: bool| if yes { 2.0 } else { 1.0 };
    let fire = build::FireDesign {
        caution_thatch: wary(tile),
        caution_wattle: wary(wall > 0),
        knows_rubble: wall == 1,
        knows_mud_brick: wall == 2,
        knows_firing: tile || wall == 3,
        knows_lime: wall == 3,
        knows_systems: [true, true, false, false, false],
    };
    let spec = build::design_cautious(
        def,
        &catalog.goods,
        shape,
        (100.0, 100.0),
        None,
        1.0,
        style,
        Some(fire),
    )
    .unwrap_or_else(|| panic!("{}: {shape:?} designed", def.id));
    let e = civ_grammar::expand(&spec, &def.rules)
        .unwrap_or_else(|e| panic!("{}: {shape:?}: {e}", def.id));
    let masonry = e.groups.iter().any(|g| g.kind == GroupKind::MassWall);
    assert_eq!(masonry, wall > 0, "{}: {shape:?} walls", def.id);
    let area = |on: &dyn Fn(Level) -> bool| -> f64 {
        e.spaces
            .iter()
            .filter(|s| on(s.level))
            .map(|s| s.area_m2)
            .sum()
    };
    let per = |kg: f64, m2: f64| if m2 > 0.0 { kg * G / m2 } else { 0.0 };
    let slopes: f64 = e
        .groups
        .iter()
        .filter(|g| g.kind == GroupKind::Covering)
        .map(|g| g.area_m2)
        .sum();
    let covering =
        e.stages[Stage::Roof.index()].materials_kg[usize::from(frame_materials::COVERING)];
    let upper = area(&|l| l.above_ground());
    let floors = area(&|l| l == Level::Ground) + upper;
    let loads = Loads {
        covering_pa: per(covering, slopes),
        peak_pa: HARD_PEAK_PA,
        loft_pa: per(e.storage_kg[storage::LOFT], area(&|l| l == Level::Loft)),
        raised_pa: per(e.storage_kg[storage::RAISED], area(&|l| l == Level::Ground)),
        upper_pa: if upper > 0.0 {
            per(e.storage_kg[storage::FLOOR], floors)
        } else {
            0.0
        },
        live_pa: civ_agents::population::LIVE_PA,
        infill_n: structure::infill_weight_n(&e, &def.rules),
        casing_kg_m3: 0.0,
        frame_kg_m3: structure::frame_kg_m3(&def.rules),
    };
    let quality = civ_agents::condition::expected_quality(
        civ_agents::condition::MIDDLING_SKILL,
        content().people.params.build.quality_spread,
    ) as f32;
    let start = civ_core::SimTime::from_minutes(0);
    let mut least = (f64::INFINITY, GroupKind::Posts);
    for g in &e.groups {
        // As the daily check weighs them: a mass wall by its kind's figures, the rest by what
        // they are made of.
        let made_of = if g.kind == GroupKind::MassWall {
            let (strength, density) = civ_agents::rules::masonry(&def.rules, g.spacing_cm);
            Some(Timber {
                bending_pa: 0.0,
                compression_pa: strength,
                stiffness_pa: 0.0,
                creep: 0.0,
                sustained: 1.0,
                density_kg_m3: density,
                burnt_keeps: None,
                cast: None,
                protection_min: 0.0,
            })
        } else {
            structure::group_timber(&catalog.goods, def, g)
        };
        let Some(made_of) = made_of else { continue };
        let c = civ_land::GroupCondition {
            group: g.id,
            quality,
            loss: 0.0,
            installed: start,
            repaired: start,
            state: civ_land::GroupState::Sound,
        };
        let m = structure::margin(g, &c, &e, &loads, &made_of).strength;
        if m < least.0 {
            least = (m, g.kind);
        }
    }
    least
}

/// Every shape of the building programs slice B21 adds stands full, in a hard storm, as middling
/// builders lay it: under thatch and under tile, on its own walls and on each kind of masonry,
/// to its usual design and to every mix of the plainest and the showiest its program allows (a
/// builder may try something new in one trait alone, and a truss bears least under a low roof).
#[test]
fn every_shape_of_the_later_buildings_stands() {
    use civ_agents::params::Taste;
    // Every way that would fall, not the first alone.
    let mut falls = Vec::new();
    for id in [
        "core:building/workshop_hall",
        "core:building/yard_rooms",
        "core:building/workshop_power_house",
    ] {
        let p = program(id);
        let def = &content().catalog.buildings[p];
        let tastes = [f32::MIN, f32::MAX]
            .map(|v| civ_agents::style::held_to(&Taste::from_traits([v; Taste::TRAITS]), def));
        // Each trait at its least or its most.
        let mixes = || {
            (0..1usize << Taste::TRAITS)
                .map(|m| Some(std::array::from_fn(|k| tastes[(m >> k) & 1][k])))
        };
        assert!(!def.shapes.is_empty(), "{id} has shapes");
        for tile in [false, true] {
            for wall in 0..=3 {
                let mut least = (f64::INFINITY, civ_grammar::GroupKind::Posts);
                let mut of = None;
                for c in &def.shapes {
                    for style in std::iter::once(None).chain(mixes()) {
                        let m = least_margin(p, c.shape, tile, wall, style);
                        if m.0 < least.0 {
                            least = m;
                            of = Some((c.shape, style));
                        }
                    }
                }
                let (margin, kind) = least;
                let told =
                    format!("{id}: tile {tile}, walls {wall}: {margin:.3} at {kind:?}, {of:?}");
                println!("{told}");
                if margin <= 1.0 || margin.is_nan() {
                    falls.push(told);
                }
            }
        }
    }
    assert!(falls.is_empty(), "{falls:#?}");
}

#[test]
fn a_firm_too_busy_to_house_leaves_the_next_firm_its_workshop() {
    // The means pay for a small workshop, not the largest: the busiest firm gets none, and the
    // next gets its own rather than nothing being built.
    let (mut sim, household, _) = housed_framers(3, "core:good/timber", WORKSHOP_TIMBER_KG);
    let crowded = busy_firm(&mut sim, household, 60);
    let busy = busy_firm(&mut sim, household, 3);
    let b = second_building(&mut sim, household, 20).expect("it begins a workshop");
    assert_eq!(b.spec.program, "core:building/workshop");
    assert_eq!(b.firm, Some(busy), "not for {crowded}");
}

#[test]
fn a_building_nobody_can_work_on_holds_nothing_else_up() {
    let (mut sim, household, _) = housed_framers(3, "core:good/grain", 8_000.0);
    let granary = second_building(&mut sim, household, 20).expect("it begins a store");
    assert_eq!(granary.spec.program, "core:building/granary");
    // Nobody in the household knows framing any more: the granary waits.
    let framing = content()
        .catalog
        .technique_index("core:technique/jointed_frame")
        .expect("framing") as u16;
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.household == household {
            p.knows.retain(|k| k.technique != framing);
        }
    }
    let catalog = &content().catalog;
    for _ in 0..30 {
        sim.advance_minutes(24 * 60).expect("advances");
        // Something else is planned, or begun, while it waits.
        let planned = sim
            .people()
            .planned_home(household)
            .is_some_and(|spec| spec.program == "core:building/hut");
        let begun = sim
            .land()
            .buildings
            .iter()
            .any(|b| b.household == household && b.id != granary.id && !b.finished());
        if planned || begun {
            let g = sim
                .land()
                .buildings
                .iter()
                .find(|b| b.id == granary.id)
                .expect("still there");
            assert_eq!(g.stage, granary.stage, "nobody works on it");
            assert!(catalog.building_index(&g.spec.program).is_some());
            return;
        }
    }
    panic!("the household planned nothing else in thirty days");
}

#[test]
fn a_household_seeks_level_ground_before_it_levels_and_never_builds_on_ground_too_steep() {
    let sim = world(3);
    let catalog = &content().catalog;
    let hut = &catalog.buildings[program("core:building/hut")];
    let home = sim
        .people()
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .map(|(_, h)| h.home)
        .expect("a household");
    let shape = Shape::Round { radius: 250 };
    let design_at = |at: (f32, f32)| build::design_shape(hut, &catalog.goods, shape, at, None);
    let site = |levelling: &dyn Fn(&civ_land::RectCm) -> Option<f64>| {
        build::home_site(
            sim.land(),
            sim.map(),
            sim.nav(),
            hut,
            &design_at,
            home,
            None,
            30.0,
            levelling,
        )
        .map(|spec| build::plot_rect(&spec, hut))
    };
    // Level ground at home: it builds there.
    let at_home = site(&|_| Some(0.0)).expect("a site");
    // Home's ground would have to be levelled and there is level ground beside it: it builds
    // beside it.
    let beside = site(&|r| Some(if *r == at_home { 0.8 } else { 0.0 })).expect("a site");
    assert_ne!(beside, at_home);
    // All of it would have to be levelled: the plot that needs least, the nearest among equals.
    assert_eq!(
        site(&|r| Some(if *r == at_home { 1.5 } else { 0.6 })),
        Some(beside)
    );
    assert_eq!(
        site(&|r| Some(if *r == at_home { 0.6 } else { 1.5 })),
        Some(at_home)
    );
    // Too steep at home and level beside it: beside it. Too steep everywhere: nowhere.
    assert_eq!(site(&|r| (*r != at_home).then_some(0.0)), Some(beside));
    assert_eq!(site(&|_| None), None);
}

/// A pit on the ground it would take sends a household beside it, clear of the pit: the search
/// holds a plot only against the pits near home, which must be all that matter.
#[test]
fn a_household_seeks_ground_clear_of_a_pit_dug_where_it_would_build() {
    use civ_land::earth::{EarthKind, Earthwork};
    let sim = world(3);
    let catalog = &content().catalog;
    let hut = &catalog.buildings[program("core:building/hut")];
    let home = sim
        .people()
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .map(|(_, h)| h.home)
        .expect("a household");
    let shape = Shape::Round { radius: 250 };
    let design_at = |at: (f32, f32)| build::design_shape(hut, &catalog.goods, shape, at, None);
    let site = |land: &civ_land::Land| {
        build::home_site(
            land,
            sim.map(),
            sim.nav(),
            hut,
            &design_at,
            home,
            None,
            30.0,
            &|_| Some(0.0),
        )
        .map(|spec| build::plot_rect(&spec, hut))
    };
    let mut land = sim.land().clone();
    land.earthworks.clear();
    let first = site(&land).expect("a site");
    let id = PermanentId::from_raw(1).expect("not nought");
    let mut dig = |kind| {
        land.earthworks = vec![Earthwork {
            id,
            kind,
            rect: first,
            level_cm: 0,
            side_run_cm: 0,
            plot: None,
            deposit: None,
            heap: None,
            household: id,
            cut_m3: 10.0,
            done: 0.0,
            version: 1,
            begun: sim.now(),
        }];
        let taken = site(&land).expect("a site beside it");
        assert!(build::plot_clear(&land, sim.map(), sim.nav(), &taken));
        taken
    };
    for kind in [EarthKind::Pit, EarthKind::Spoil] {
        let beside = dig(kind);
        assert!(!beside.near(&first, 0), "{beside:?} on {first:?}");
    }
    // A platform is the ground of a plot, not a hole in it.
    assert_eq!(dig(EarthKind::Platform), first);
}

/// Ground above the water a household remembers is taken before ground under it, level or not
/// (ADR-0022 §8, amended 2026-12-18); under it all, the search is as it was.
#[test]
fn a_household_seeks_ground_above_the_water_it_remembers_before_level_ground() {
    let sim = world(3);
    let catalog = &content().catalog;
    let hut = &catalog.buildings[program("core:building/hut")];
    let home = sim
        .people()
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .map(|(_, h)| h.home)
        .expect("a household");
    let shape = Shape::Round { radius: 250 };
    let design_at = |at: (f32, f32)| build::design_shape(hut, &catalog.goods, shape, at, None);
    let site = |levelling: &dyn Fn(&civ_land::RectCm) -> Option<f64>,
                under: &dyn Fn(&civ_land::RectCm) -> bool| {
        build::home_site_above(
            sim.land(),
            sim.map(),
            sim.nav(),
            hut,
            &design_at,
            home,
            None,
            30.0,
            levelling,
            &|spec| under(&build::plot_rect(spec, hut)),
        )
        .map(|spec| build::plot_rect(&spec, hut))
    };
    let level = |_: &civ_land::RectCm| Some(0.0);
    let never = |_: &civ_land::RectCm| false;
    let everywhere = |_: &civ_land::RectCm| true;
    let at_home = site(&level, &never).expect("a site");
    // Home's ground would have to be levelled.
    let home_levelled = |r: &civ_land::RectCm| Some(if *r == at_home { 0.8 } else { 0.0 });
    let only_home_buildable = |r: &civ_land::RectCm| (*r == at_home).then_some(0.0);
    let over_home = |r: &civ_land::RectCm| *r == at_home;
    let but_home = |r: &civ_land::RectCm| *r != at_home;
    let beside = site(&home_levelled, &never).expect("a site");
    // Remembered water over home's level ground: beside it.
    assert_eq!(site(&level, &over_home), Some(beside));
    // Over all but home, where the ground must be levelled: home, levelled.
    assert_eq!(site(&home_levelled, &but_home), Some(at_home));
    // Over all of it: as though none were remembered.
    assert_eq!(site(&level, &everywhere), Some(at_home));
    assert_eq!(site(&home_levelled, &everywhere), Some(beside));
    // Above it only where the ground is too steep to build on: under it, at home.
    assert_eq!(site(&only_home_buildable, &over_home), Some(at_home));
}

#[test]
fn a_hut_on_sloping_ground_has_its_plot_levelled_first_and_the_ground_keeps_it() {
    use civ_land::earth;
    let mut sim = world(3);
    // The platform is the only earth moved: no clay pit is dug meanwhile.
    without_clay(&mut sim);
    let catalog = &content().catalog;
    let hut = &catalog.buildings[program("core:building/hut")];
    let (household, home) = {
        let (_, h) = sim
            .people()
            .households
            .iter()
            .min_by_key(|(_, h)| h.id)
            .expect("a household");
        (h.id, h.home)
    };
    let lev = sim.rules().people.build.levelling;
    // Somewhere near home whose ground drops between levelling's threshold and the most built on.
    let shape = Shape::Round { radius: 250 };
    let mut found = None;
    'search: for r in 1..60 {
        for k in 0..16 {
            let a = f64::from(k) * std::f64::consts::TAU / 16.0;
            let at = (
                home.0 + (f64::from(r) * 8.0 * a.cos()) as f32,
                home.1 + (f64::from(r) * 8.0 * a.sin()) as f32,
            );
            let Some(spec) = build::design_shape(hut, &catalog.goods, shape, at, None) else {
                continue;
            };
            let rect = build::plot_rect(&spec, hut);
            let drop = earth::drop_across(&rect, &|x, y| earth::bed_height(sim.map(), (x, y)));
            if drop > lev.from_m + 0.2 && drop < lev.most_m - 0.2 {
                found = Some(spec);
                break 'search;
            }
        }
    }
    let spec = found.expect("sloping ground near home");
    let house = sim
        .place_building_for_tests(household, spec, 0)
        .expect("placed");
    let plot = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == house)
        .expect("the hut")
        .plot;
    let work = *sim
        .land()
        .earthworks
        .iter()
        .find(|w| w.plot == Some(plot))
        .expect("a platform for its plot");
    assert_eq!(work.done, 0.0);
    assert!(work.cut_m3 > 0.0, "{work:?}");
    // The household levels it with the first stage's first hours.
    for _ in 0..30 {
        sim.advance_minutes(24 * 60).expect("advances");
        let w = sim
            .land()
            .earthworks
            .iter()
            .find(|w| w.id == work.id)
            .expect("there");
        if w.done >= 1.0 {
            break;
        }
    }
    let done = sim
        .land()
        .earthworks
        .iter()
        .find(|w| w.id == work.id)
        .expect("there")
        .done;
    assert!(done > 0.0, "levelling began");
    // The boundary says what it is and which tiles of ground it changed (wire 1.20).
    let bytes = civ_sim::frames::earthworks::earthworks_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("decodes");
    let list = response.body_as_earthworks().expect("earthworks");
    assert_ne!(list.rev(), 0);
    assert_eq!(
        list.rev(),
        civ_sim::frames::earthworks::earthworks_rev(&sim)
    );
    let info = list
        .works()
        .expect("works")
        .iter()
        .find(|w| w.id() == work.id.get())
        .expect("the platform");
    assert_eq!((info.plot(), info.building()), (plot.get(), house.get()));
    let words = info.words().unwrap_or_default();
    assert!(
        words.starts_with("the plot of ") && words.contains("'s hut") && words.contains("levelled"),
        "{words}"
    );
    assert_eq!(list.tile_cells(), earth::DELTA_TILE);
    let tiles = list.tiles().expect("tiles");
    assert!(!tiles.is_empty());
    for t in tiles.iter() {
        assert!(
            sim.land()
                .ground
                .tiles()
                .any(|(i, g)| i == t.index() && g.rev == t.rev())
        );
    }
    // Earth is moved, not made: what is cut is filled, give or take its sides at the map's edge.
    let ground = &sim.land().ground;
    assert!(
        ground.net_m3().abs() < 0.05 * f64::from(work.cut_m3) + 0.5,
        "{} of {}",
        ground.net_m3(),
        work.cut_m3
    );
    // The records reproduce the ground (ADR-0010 §3).
    let map = sim.map();
    let mut replayed = earth::GroundDelta::new(map.width, map.height, map.cell_size_m);
    for w in &sim.land().earthworks {
        earth::replay(w, map, &mut replayed);
    }
    for cell in 0..(map.width * map.height) as usize {
        assert!(
            (replayed.at(cell) - ground.at(cell)).abs() < 1e-3,
            "cell {cell}"
        );
    }
    // A save keeps the records and the ground.
    let dir = tempfile::tempdir().expect("tempdir");
    let saves =
        commons_persist::SaveDir::create(dir.path().join("saves"), civ_schema::SAVE_EXTENSION)
            .expect("dir");
    let saved =
        civ_sim::persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "earth")
            .expect("saves");
    let loaded = civ_sim::persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.land().earthworks, sim.land().earthworks);
    assert_eq!(loaded.land().ground, sim.land().ground);
}

#[test]
fn a_hut_s_daub_is_dug_from_a_pit_beside_it_as_its_walls_go_up() {
    use civ_grammar::Stage;
    use civ_land::earth::{self, EarthKind};
    let mut sim = world(3);
    let catalog = &content().catalog;
    // Until a hut has its walls.
    let walled =
        |b: &civ_land::Building| b.finished() || b.stage().is_some_and(|s| s > Stage::Walls);
    let mut hut = None;
    for _ in 0..60 {
        sim.advance_minutes(24 * 60).expect("advances");
        hut = sim.land().buildings.iter().find(|b| walled(b)).cloned();
        if hut.is_some() {
            break;
        }
    }
    let hut = hut.expect("a hut has its walls");
    let def = &catalog.buildings[program(&hut.spec.program)];
    let daub = civ_grammar::expand(&hut.spec, &def.rules)
        .expect("expands")
        .daub_m3(None);
    assert!(daub > 1.0, "{daub}");
    // Its daub pit holds what its walls do: no more, as nothing has been mended yet.
    let pit = *sim
        .land()
        .earthworks
        .iter()
        .find(|w| w.kind == EarthKind::Pit && w.plot == Some(hut.plot))
        .expect("a daub pit");
    assert_eq!(pit.deposit, None);
    assert!(
        (f64::from(pit.cut_m3) - daub).abs() < 1e-3 * daub,
        "{} of {daub}",
        pit.cut_m3
    );
    // Beside the plot, clear of it, and sized to go about a metre down with it, at least a pit's
    // side across.
    let plot = sim
        .land()
        .plots
        .iter()
        .find(|p| p.id == hut.plot)
        .expect("its plot")
        .rect;
    assert!(!pit.rect.near(&plot, 0), "{pit:?}");
    assert!(pit.rect.near(&plot, 1_300), "{pit:?}");
    let side = f64::from(pit.rect.w) / 100.0;
    assert!(side >= sim.rules().people.digging.pit_side_m, "{side}");
    assert!(pit.depth_m() <= 1.0 + 1e-6, "{}", pit.depth_m());
    // The ground lost it, and the records reproduce the ground.
    let map = sim.map();
    let mut replayed = earth::GroundDelta::new(map.width, map.height, map.cell_size_m);
    for w in &sim.land().earthworks {
        earth::replay(w, map, &mut replayed);
    }
    for cell in 0..(map.width * map.height) as usize {
        assert!(
            (replayed.at(cell) - sim.land().ground.at(cell)).abs() < 1e-3,
            "cell {cell}"
        );
    }
    // Nobody builds on it, and the observer names it.
    assert!(!build::plot_clear(sim.land(), map, sim.nav(), &pit.rect));
    let bytes = civ_sim::frames::earthworks::earthworks_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("decodes");
    let info = response
        .body_as_earthworks()
        .expect("earthworks")
        .works()
        .expect("works")
        .iter()
        .find(|w| w.id() == pit.id.get())
        .expect("the daub pit");
    assert_eq!((info.kind(), info.deposit()), (1, 0));
    let words = info.words().unwrap_or_default();
    assert!(
        words.starts_with("the daub pit of ")
            && words.contains("'s hut, ")
            && words.ends_with(" m deep"),
        "{words}"
    );
}
