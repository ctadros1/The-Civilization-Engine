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

#[test]
fn smaller_home_options_keep_needs_budgets_and_replacement_gain() {
    let def = &content().catalog.buildings[program("core:building/hut")];
    let chosen = Shape::Round { radius: 400 };
    let need = HomeNeed {
        residents: 3,
        storage_kg: 1_200.0,
    };
    let choices = build::smaller_alternatives(def, chosen, &need, 0.0, CARRY, &|_| true);
    assert_eq!(choices.len(), build::SMALLER_SHAPES);
    let radius = |s| match s {
        Shape::Round { radius } => radius,
        _ => panic!("hut"),
    };
    assert!(choices.windows(2).all(|w| radius(w[0]) > radius(w[1])));
    let sufficient: Vec<_> = def
        .shapes
        .iter()
        .filter(|c| c.shape != chosen && c.living_m2 >= 20.4 && c.storage_kg >= 1_200.0)
        .collect();
    let smallest = sufficient
        .iter()
        .min_by_key(|c| radius(c.shape))
        .expect("sufficient hut");
    assert_eq!(
        choices.last(),
        Some(&smallest.shape),
        "always try the smallest sufficient footprint"
    );
    let budget = smallest.hours(CARRY);
    assert_eq!(
        build::smaller_alternatives(def, chosen, &need, 0.0, CARRY, &|h| h <= budget),
        vec![smallest.shape]
    );
    assert!(build::smaller_alternatives(def, chosen, &need, 0.0, CARRY, &|_| false).is_empty());
    let minimum = 30.0 * (1.0 + build::REBUILD_GAIN);
    let replacements = build::smaller_alternatives(def, chosen, &need, minimum, CARRY, &|_| true);
    assert!(!replacements.is_empty());
    for shape in replacements {
        let c = def.shapes.iter().find(|c| c.shape == shape).expect("shape");
        assert!(c.floor_m2 >= minimum && c.living_m2 >= 20.4 && c.storage_kg >= 1_200.0);
    }
    let shortage = HomeNeed {
        residents: 3,
        storage_kg: 100_000.0,
    };
    assert!(
        build::smaller_alternatives(def, chosen, &shortage, 0.0, CARRY, &|_| true).is_empty(),
        "do not make an existing storage shortfall worse"
    );
}

#[test]
fn framed_homes_can_reduce_bays_without_losing_needed_rooms() {
    let def = &content().catalog.buildings[program("core:building/longhouse")];
    let base = def
        .shapes
        .iter()
        .max_by(|a, b| a.floor_m2.total_cmp(&b.floor_m2))
        .expect("frame shapes");
    let need = HomeNeed {
        residents: 4,
        storage_kg: 600.0,
    };
    let options = build::smaller_alternatives(def, base.shape, &need, 40.0, CARRY, &|h| {
        h <= base.hours(CARRY)
    });
    assert!(!options.is_empty() && options.len() <= build::SMALLER_SHAPES);
    let bays = |s| match s {
        Shape::Bays { bays, .. } => bays,
        _ => panic!("frame"),
    };
    for shape in options {
        let c = def.shapes.iter().find(|c| c.shape == shape).expect("shape");
        assert!(bays(shape) < bays(base.shape));
        assert!(c.floor_m2 >= 40.0 && c.floor_m2 < base.floor_m2);
        assert!(c.living_m2 >= 25.2 && c.storage_kg >= need.storage_kg);
        assert!(c.hours(CARRY) <= base.hours(CARRY));
    }
}

#[test]
fn a_household_reduces_surplus_floor_only_when_its_preferred_home_has_no_site() {
    use civ_land::{Plot, PlotUse, RectCm};
    let mut sim = world(3);
    // After the first roof deadline there is time to plan surplus floor for next year.
    sim.advance_minutes(250 * 24 * 60)
        .expect("lives into the next building window");
    let timber = content()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/timber")
        .expect("timber");
    let grain = content()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/grain")
        .expect("grain");
    let household = sim
        .people()
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .expect("household")
        .1
        .id;
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[timber] += 10_000.0;
            h.stores[grain] = 1_800.0;
        }
    }
    let preferred = sim
        .with_ctx_for_tests(|pop, ctx| pop.first_home_parcel_for_tests(ctx, household))
        .expect("preferred home")
        .0;
    let def = &content().catalog.buildings[program("core:building/hut")];
    assert_eq!(preferred.program, def.id);
    let rect = build::plot_rect(&preferred, def);
    assert!(matches!(
        preferred.footprint,
        civ_grammar::Footprint::Round { radius: 400, .. }
    ));
    // Real claims leave a square ten centimetres too narrow for the preferred roof, including
    // the required walking gap. They do not change the household's knowledge, goods or needs.
    let gap = build::PLOT_GAP_CM;
    let hole = RectCm {
        x: rect.x + 5 - gap,
        y: rect.y + 5 - gap,
        w: rect.w - 10 + 2 * gap,
        h: rect.h - 10 + 2 * gap,
    };
    let extent = (sim.map().width as f32 * sim.map().cell_size_m * 100.0) as i32;
    let claims = [
        RectCm {
            x: 0,
            y: 0,
            w: hole.x,
            h: extent,
        },
        RectCm {
            x: hole.x + hole.w,
            y: 0,
            w: extent - hole.x - hole.w,
            h: extent,
        },
        RectCm {
            x: hole.x,
            y: 0,
            w: hole.w,
            h: hole.y,
        },
        RectCm {
            x: hole.x,
            y: hole.y + hole.h,
            w: hole.w,
            h: extent - hole.y - hole.h,
        },
    ];
    for rect in claims {
        let id = sim.allocate_id_for_tests();
        let since = sim.now();
        sim.land_mut_for_tests().plots.push(Plot {
            id,
            household,
            rect,
            use_: PlotUse::Store,
            since,
            receipt: None,
            allotted: None,
        });
    }
    assert!(!build::plot_clear(sim.land(), sim.map(), sim.nav(), &rect));
    let adapted = sim
        .with_ctx_for_tests(|pop, ctx| pop.first_home_parcel_for_tests(ctx, household))
        .expect("smaller sufficient home finds the gap")
        .0;
    let before = civ_grammar::expand(&preferred, &def.rules).expect("preferred expands");
    let after = civ_grammar::expand(&adapted, &def.rules).expect("adapted expands");
    assert!(after.floor_area_m2 < before.floor_area_m2);
    assert!(after.floor_by_use[civ_grammar::SpaceUse::Living.index()] >= 30.0);
    assert!(after.storage_total_kg() >= 1_800.0);
    assert!(build::plot_clear(
        sim.land(),
        sim.map(),
        sim.nav(),
        &build::plot_rect(&adapted, def)
    ));
    let begun = sim
        .with_ctx_for_tests(|pop, ctx| pop.begin_home_for_tests(ctx, household))
        .expect("claims and begins its adapted design");
    let building = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == begun)
        .expect("authoritative building");
    assert_eq!(building.spec, adapted);
    assert_eq!(building.stage, 0, "construction is still required");
    let dir = tempfile::tempdir().expect("temporary saves");
    let saves = commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION)
        .expect("save directory");
    let saved = civ_sim::persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "adapted home",
    )
    .expect("saves");
    let mut loaded = civ_sim::persist::load(&saved.path, content()).expect("loads");
    for minutes in [0, 24 * 60] {
        sim.advance_minutes(minutes).expect("lives");
        loaded.advance_minutes(minutes).expect("loaded world lives");
        let a = civ_sim::persist::encode_sections(&sim);
        let b = civ_sim::persist::encode_sections(&loaded);
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.tag, y.tag);
            assert!(
                x.bytes == y.bytes,
                "section {} after {minutes} minutes",
                x.tag
            );
        }
    }
}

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
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

#[test]
fn material_trip_observations_follow_real_loads_without_changing_the_world() {
    use civ_agents::person::Flow;
    use civ_sim::persist::encode_sections;

    // Independent new worlds have different creation timestamps.
    let dir = tempfile::tempdir().expect("temporary saves");
    let saves = commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION)
        .expect("save directory");
    let saved = civ_sim::persist::save(
        &mut world(3),
        &saves,
        commons_persist::SaveKind::Manual,
        "before gathering",
    )
    .expect("saves");
    let load = || civ_sim::persist::load(&saved.path, content()).expect("loads");
    let mut sim = load();
    let mut control = load();
    let timber = sim
        .rules()
        .catalog
        .good_index("core:good/timber")
        .expect("timber");
    assert!(sim.people().gathering_windows().is_empty());
    let before = sim.people().flows().get(Flow::Got, timber);
    sim.measure_gathering();
    for run in [&mut sim, &mut control] {
        run.advance_minutes(20 * 24 * 60).expect("advances");
    }
    let mut delivered = 0.;
    let mut chosen = 0;
    for (&index, window) in sim.people().gathering_windows() {
        let activity = &sim.rules().catalog.activities[usize::from(index)];
        let resource = &sim.rules().land.resources[activity.resource.expect("gathering resource")];
        if resource.good != timber {
            continue;
        }
        assert_eq!(
            window.offered,
            window.chosen + window.alternatives.values().sum::<u64>()
        );
        assert_eq!(
            window.harvests,
            window
                .destinations
                .values()
                .map(|v| v.harvests)
                .sum::<u64>()
        );
        assert!(
            (window.carried_kg
                - window
                    .destinations
                    .values()
                    .map(|v| v.carried_kg)
                    .sum::<f64>())
            .abs()
                < 1e-5
        );
        assert!(
            window.carried_kg
                <= window.harvests as f64 * sim.rules().people.household.carry_kg + 1e-4
        );
        assert!(window.recipients.len() as u64 <= window.deliveries);
        delivered += window.delivered_kg;
        chosen += window.chosen;
    }
    assert!(chosen > 0 && delivered > 0.);
    assert!((delivered - (sim.people().flows().get(Flow::Got, timber) - before)).abs() < 1e-5);
    assert!(encode_sections(&sim) == encode_sections(&control));
    sim.measure_gathering();
    assert!(sim.people().gathering_windows().values().all(|w| {
        w.offered == 0 && w.deliveries == 0 && w.excluded.is_empty() && w.destinations.is_empty()
    }));
}

#[test]
fn roof_materials_must_cover_a_real_builders_session_or_the_last_minutes() {
    let mut sim = world(3);
    sim.advance_minutes(20 * 24 * 60).expect("advances");
    let mut hut = sim
        .land()
        .buildings
        .iter()
        .find(|b| {
            sim.people().household(b.household).is_some_and(|h| {
                h.members
                    .iter()
                    .filter_map(|&id| sim.people().person(id))
                    .any(|p| (18.0..=50.0).contains(&p.age_years(sim.now())))
            })
        })
        .expect("a hut with adult builders")
        .clone();
    hut.stage = civ_grammar::Stage::Roof.index() as u8;
    hut.work_h = 0.0;
    let def = &content().catalog.buildings[program(&hut.spec.program)];
    let stages = civ_grammar::expand(&hut.spec, &def.rules)
        .expect("expands")
        .stages;
    let mut work = build::HomeWork::of(&hut, stages);
    let check = |sim: &mut Sim, work: &build::HomeWork, kg: f64, axes: f64| {
        for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
            if h.id == hut.household {
                h.stores.fill(0.0);
                h.stores[good("core:good/thatch")] = kg;
                h.stores[good("core:good/axe")] = axes;
            }
        }
        sim.people().build_session_available(
            sim.now(),
            &sim.rules().people,
            &sim.rules().catalog,
            &hut,
            work,
        )
    };
    assert_eq!(check(&mut sim, &work, 100.0, 0.0), None);
    assert_eq!(check(&mut sim, &work, 0.0, 5.0), Some(false));
    assert_eq!(check(&mut sim, &work, 1.0, 5.0), Some(false));
    assert_eq!(check(&mut sim, &work, 100.0, 5.0), Some(true));
    work.done_h = work.needs().expect("roof").labour_h - 0.05;
    assert_eq!(check(&mut sim, &work, 1.0, 5.0), Some(true));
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
    // Before anyone plans a home: the eldest adult still able to build learns jointed framing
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
            .filter(|p| {
                let build = sim
                    .rules()
                    .catalog
                    .activities
                    .iter()
                    .find(|a| a.behavior == civ_agents::Behavior::Build)
                    .expect("building");
                let age = p.age_years(now);
                age >= build.min_age_years.max(18.0) && age <= build.max_age_years
            })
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
/// good `id`, and a working-age adult who knows jointed framing: its id and its home.
fn housed_framers(seed: u64, id: &str, extra: f64) -> (Sim, PermanentId, (f32, f32)) {
    let mut sim = world(seed);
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
            .filter(|p| {
                let build = sim
                    .rules()
                    .catalog
                    .activities
                    .iter()
                    .find(|a| a.behavior == civ_agents::Behavior::Build)
                    .expect("building");
                let age = p.age_years(now);
                age >= build.min_age_years.max(18.0) && age <= build.max_age_years
            })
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
fn a_workpiece_needs_a_live_recipe_and_the_owners_materials() {
    use civ_schema::{flatbuffers, wire};
    let (mut sim, owner, _) = housed_framers(3, "core:good/timber", 5.0);
    let firm = busy_firm(&mut sim, owner, 1);
    let worker = sim.people().household(owner).expect("owner").members[0];
    let def = content()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/make_sickle")
        .expect("recipe");
    let flint = good("core:good/toolstone");
    let timber = good("core:good/timber");
    let now = sim.now();
    sim.people_mut_for_tests()
        .at_work_for_tests(worker, def, firm, now);
    let read = |sim: &Sim| {
        let mut fbb = flatbuffers::FlatBufferBuilder::new();
        let people = civ_sim::frames::people::person_briefs(&mut fbb, sim);
        let frame = wire::Snapshot::create(
            &mut fbb,
            &wire::SnapshotArgs {
                people: Some(people),
                ..Default::default()
            },
        );
        fbb.finish(frame, None);
        let b = flatbuffers::root::<wire::Snapshot>(fbb.finished_data())
            .expect("snapshot")
            .people()
            .expect("people")
            .iter()
            .find(|b| b.id() == worker.get())
            .expect("worker");
        assert_eq!(b.action(), wire::PersonAction::Making);
        (b.work_material(), b.work_material_kg())
    };
    for (stone, wood, expected) in [
        (0., 5., (-1, 0.)),
        (0.3, 0., (-1, 0.)),
        (0.15, 5., (flint as i32, 0.15)),
        (1., 5., (flint as i32, 0.3)),
    ] {
        let (_, h) = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, h)| h.id == owner)
            .expect("household");
        h.stores[flint] = stone;
        h.stores[timber] = wood;
        assert_eq!(read(&sim), expected);
        assert_eq!(
            sim.people().household(owner).expect("owner").stores[flint],
            stone
        );
    }
    sim.people_mut_for_tests().at_work_for_tests(
        worker,
        def,
        PermanentId::from_raw(999999).expect("missing firm"),
        now,
    );
    assert_eq!(read(&sim), (-1, 0.0));
}

#[test]
fn working_builders_report_the_same_site_and_progress_as_the_building_inspector() {
    use civ_agents::{Step, Target};
    use civ_schema::{flatbuffers, wire};
    use civ_sim::frames::{buildings, people};

    for (good, extra, name) in [
        ("core:good/timber", 40_000.0, "workshop"),
        ("core:good/grain", 8_000.0, "granary"),
    ] {
        let (mut sim, household, _) = housed_framers(3, good, extra);
        if name == "workshop" {
            busy_firm(&mut sim, household, 3);
        }
        let mut saw_work = false;
        for _ in 0..20 * 24 {
            sim.advance_minutes(60).expect("ordinary decisions");
            for (_, p) in sim.people().people.iter() {
                let Target::Building(id) = p.act.target else {
                    continue;
                };
                if p.household != household
                    || !matches!(
                        p.act.steps.get(usize::from(p.act.step)),
                        Some(Step::Work { .. })
                    )
                    || sim.rules().catalog.activities[usize::from(p.act.def)].behavior
                        != civ_agents::Behavior::Build
                {
                    continue;
                }
                let b = sim
                    .land()
                    .buildings
                    .iter()
                    .find(|b| b.id == id)
                    .expect("site");
                if b.spec.program != format!("core:building/{name}") || b.work_h <= 0.0 {
                    continue;
                }
                assert_eq!(
                    p.pos,
                    build::centre_m(&b.spec),
                    "builder must reach the {name} before working"
                );
                let mut fbb = flatbuffers::FlatBufferBuilder::new();
                let briefs = people::person_briefs(&mut fbb, &sim);
                let frame = wire::Snapshot::create(
                    &mut fbb,
                    &wire::SnapshotArgs {
                        people: Some(briefs),
                        ..Default::default()
                    },
                );
                fbb.finish(frame, None);
                let brief = flatbuffers::root::<wire::Snapshot>(fbb.finished_data())
                    .expect("snapshot")
                    .people()
                    .expect("people")
                    .iter()
                    .find(|brief| brief.id() == p.id.get())
                    .expect("builder");
                assert_eq!(brief.action(), wire::PersonAction::Building);
                assert_eq!(brief.work_building(), id.get());
                let bytes = people::person_response(&sim, p.id.get(), 0).expect("person");
                let info = flatbuffers::root::<wire::Response>(&bytes)
                    .expect("response")
                    .body_as_person_info()
                    .expect("inspector");
                let text = info.doing().expect("work description");
                assert!(text.contains(name) && !text.contains("hut"), "{text}");
                let sites = buildings::buildings_response(&sim);
                let site = flatbuffers::root::<wire::Response>(&sites)
                    .expect("response")
                    .body_as_buildings()
                    .expect("buildings")
                    .buildings()
                    .expect("sites")
                    .iter()
                    .find(|site| site.id() == id.get())
                    .expect("active site");
                assert!(text.contains(site.status().expect("stage")), "{text}");
                assert!(site.progress() > 0.0 && text.contains('%'), "{text}");
                saw_work = true;
                break;
            }
            if saw_work {
                break;
            }
        }
        assert!(saw_work, "observe paid work on the {name}");
    }
}

#[test]
fn a_firm_with_more_at_work_than_a_home_has_room_for_builds_a_workshop() {
    // Its means are timber it can spare, which takes no room under a roof: no store is wanted.
    let (mut sim, household, home) = housed_framers(3, "core:good/timber", 40_000.0);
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

/// One occupied small shell, then larger and middle-sized idle shells, in that id order.
fn workshop_reuse_world() -> (Sim, PermanentId, [PermanentId; 3]) {
    let (mut sim, household, home) = housed_framers(3, "core:good/grain", 0.0);
    let firm = busy_firm(&mut sim, household, 5);
    let catalog = &content().catalog;
    let def = &catalog.buildings[program("core:building/workshop")];
    let mut ids = Vec::new();
    for (bays, at) in [
        (1, (home.0 + 15.0, home.1)),
        (3, (home.0 - 15.0, home.1)),
        (2, (home.0, home.1 + 20.0)),
    ] {
        let shape = Shape::Bays {
            bays,
            storeys: 1,
            lofts: 0,
        };
        let spec = build::design_shape(def, &catalog.goods, shape, at, Some(home)).expect("design");
        ids.push(
            sim.place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
                .expect("shell"),
        );
    }
    sim.land_mut_for_tests()
        .buildings
        .iter_mut()
        .find(|b| b.id == ids[0])
        .expect("small")
        .firm = Some(firm);
    (sim, firm, [ids[0], ids[1], ids[2]])
}

#[test]
fn workshop_reuse_keeps_fixed_stations_and_unfinished_batches_at_their_site() {
    let (mut sim, firm, _) = workshop_reuse_world();
    let oven = good("core:good/oven");
    let day = sim.now().day_index();
    sim.people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("firm")
        .stores[oven] = 0.5;
    let mut land = sim.land().clone();
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, day);
    assert_eq!(
        &land,
        sim.land(),
        "even a worn fixed station prevents an implicit move"
    );
    let business = sim
        .people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("firm");
    business.stores[oven] = 0.0;
    business.batches.push(civ_agents::person::Batch {
        recipe: content()
            .catalog
            .recipes
            .iter()
            .position(|r| r.id == "core:recipe/burn_charcoal")
            .expect("charcoal recipe"),
        units: 1.0,
        quality: 1.0,
        ends_day: day + 3,
    });
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, day);
    assert_eq!(
        &land,
        sim.land(),
        "processing batches stay at their existing site"
    );
    sim.people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("firm")
        .batches
        .clear();
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, day);
    assert_ne!(&land, sim.land(), "an empty workshop can relocate again");
}

#[test]
fn a_crowded_workshop_begins_a_larger_paid_design_without_abandoning_its_old_site() {
    let (mut sim, household, home) = housed_framers(3, "core:good/timber", 40_000.0);
    let catalog = &content().catalog;
    let def = &catalog.buildings[program("core:building/workshop")];
    let old_spec = build::design_shape(
        def,
        &catalog.goods,
        Shape::Bays {
            bays: 1,
            storeys: 1,
            lofts: 0,
        },
        (home.0 + 15.0, home.1),
        Some(home),
    )
    .expect("small design");
    let old_site = build::centre_m(&old_spec);
    let old_places = civ_grammar::expand(&old_spec, &def.rules)
        .expect("expansion")
        .work_places;
    let old = sim
        .place_building_for_tests(
            household,
            old_spec.clone(),
            civ_grammar::Stage::ALL.len() as u8,
        )
        .expect("old shell");
    let firm = busy_firm(&mut sim, household, (old_places + 2) as u8);
    sim.land_mut_for_tests()
        .buildings
        .iter_mut()
        .find(|b| b.id == old)
        .expect("old")
        .firm = Some(firm);
    let mut replacement = None;
    for _ in 0..20 {
        sim.advance_minutes(24 * 60).expect("ordinary decisions");
        replacement = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.firm == Some(firm) && b.id != old)
            .cloned();
        if replacement.is_some() {
            break;
        }
    }
    let next = replacement.expect("crowding starts a replacement");
    assert!(
        civ_grammar::expand(&next.spec, &def.rules)
            .expect("new expansion")
            .work_places
            > old_places
    );
    assert!(
        !next.roofed(),
        "a new workshop must be built, not spawned complete"
    );
    assert!(
        next.stage > 0 || next.work_h > 0.0,
        "actual construction work"
    );
    assert_eq!(
        sim.people().firm_site(sim.land(), catalog, firm),
        Some(old_site)
    );
    assert_eq!(
        sim.land()
            .buildings
            .iter()
            .find(|b| b.id == old)
            .expect("old retained")
            .spec,
        old_spec
    );
    let dir = tempfile::tempdir().expect("saves");
    let saves = commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION)
        .expect("directory");
    let saved = civ_sim::persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "workshop under construction",
    )
    .expect("save");
    let loaded = civ_sim::persist::load(&saved.path, content()).expect("load");
    for (a, b) in civ_sim::persist::encode_sections(&sim)
        .iter()
        .zip(civ_sim::persist::encode_sections(&loaded))
    {
        assert_eq!(a.tag, b.tag);
        assert_eq!(a.bytes, b.bytes, "{}", a.tag);
    }
    let count = sim
        .land()
        .buildings
        .iter()
        .filter(|b| b.firm == Some(firm))
        .count();
    sim.advance_minutes(24 * 60).expect("continue work");
    assert_eq!(
        sim.land()
            .buildings
            .iter()
            .filter(|b| b.firm == Some(firm))
            .count(),
        count,
        "no duplicate replacement"
    );
    let evidence =
        std::env::var_os("TCE_WORKSHOP_REPLACEMENT_EVIDENCE").map(std::path::PathBuf::from);
    if let Some(folder) = &evidence {
        workshop_growth_capture(&mut sim, folder, "started", old, next.id, firm);
    }
    let mut roof_recorded = false;
    let mut builder_recorded = false;
    let mut maker_recorded = false;
    let expanded = civ_grammar::expand(&next.spec, &def.rules).expect("replacement expansion");
    let roof_capture_h = expanded.stages[civ_grammar::Stage::Roof.index()].labour_h * 0.3;
    let wall_h = expanded.stages[civ_grammar::Stage::Walls.index()].labour_h;
    let mut sampled = [false; 20];
    for (days, label) in [(9, "day10"), (20, "day30"), (30, "day60"), (30, "day90")] {
        if let Some(folder) = &evidence {
            for _ in 0..days {
                for _ in 0..24 {
                    sim.advance_minutes(60)
                        .expect("live construction observation");
                    // Keep the original operating site distinct from the new build.
                    // Sample the same clock as the construction captures.
                    if !maker_recorded && let Some(person) = workshop_maker(&sim, old, firm) {
                        println!(
                            "TCE_WORKSHOP_MAKER id={} building={}",
                            person.get(),
                            old.get()
                        );
                        workshop_growth_capture(&mut sim, folder, "maker", old, next.id, firm);
                        maker_recorded = true;
                    }
                    // Retain the first occupied wall and sample subsequent work
                    // in five-percent bands without prescribing a design or pace.
                    let Some(site) = sim.land().buildings.iter().find(|b| b.id == next.id) else {
                        continue;
                    };
                    if usize::from(site.stage) == civ_grammar::Stage::Walls.index() && wall_h > 0.0
                    {
                        let band = ((f64::from(site.work_h) / wall_h * 20.0) as usize).min(19);
                        if !sampled[band] {
                            let label = if builder_recorded {
                                format!("wall-{:02}", band * 5)
                            } else {
                                "wall-work".to_owned()
                            };
                            if capture_wall_work(&mut sim, folder, old, next.id, firm, &label) {
                                builder_recorded = true;
                                sampled[band] = true;
                            }
                        }
                    }
                }
                if !roof_recorded
                    && sim.land().buildings.iter().any(|b| {
                        b.id == next.id && b.stage == 3 && f64::from(b.work_h) >= roof_capture_h
                    })
                {
                    workshop_growth_capture(&mut sim, folder, "roof-underway", old, next.id, firm);
                    roof_recorded = true;
                }
            }
        } else {
            sim.advance_minutes(days * 24 * 60)
                .expect("live construction observation");
        }
        if let Some(folder) = &evidence {
            workshop_growth_capture(&mut sim, folder, label, old, next.id, firm);
        }
    }
    let completed = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == next.id)
        .expect("replacement remains");
    assert!(completed.finished(), "normal work completes all stages");
    assert_eq!(
        sim.people().firm_site(sim.land(), catalog, firm),
        Some(build::centre_m(&completed.spec))
    );
    let retained = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == old)
        .expect("old workshop retained");
    assert_eq!(retained.spec, old_spec);
    assert_ne!(
        retained.firm,
        Some(firm),
        "the growing firm releases its old shell"
    );
    if let Some(taker) = retained.firm {
        assert_eq!(
            sim.people().firm(taker).expect("successor firm").owner,
            household
        );
        assert_eq!(
            sim.people().firm_site(sim.land(), catalog, taker),
            Some(old_site),
            "a successor really works in the retained shell"
        );
    }
    let mut required = vec![0.0; catalog.goods.len()];
    for stage in build::stage_needs(&completed.spec, def).expect("material requirements") {
        for (slot, kg) in stage.materials_kg.iter().enumerate() {
            required[def.materials[slot]] += kg;
        }
    }
    let flows = &sim.people().household(household).expect("builder").flows;
    for (good, kg) in required.iter().enumerate().filter(|(_, kg)| **kg > 0.0) {
        assert!(
            flows.get(civ_agents::person::Flow::Built, good) >= kg * 0.999,
            "{}: construction must consume at least {kg} kg",
            catalog.goods[good].id
        );
    }
}

/// Sample a real work step. A fixed hour on a predetermined date can miss every builder.
fn capture_wall_work(
    sim: &mut Sim,
    folder: &Path,
    old: PermanentId,
    next: PermanentId,
    firm: PermanentId,
    label: &str,
) -> bool {
    use civ_agents::{Step, Target};
    let hour = sim.now().minutes().rem_euclid(1440) / 60;
    if !(9..=16).contains(&hour) {
        return false;
    }
    let Some(site) = sim.land().buildings.iter().find(|b| b.id == next) else {
        return false;
    };
    if usize::from(site.stage) != civ_grammar::Stage::Walls.index() || site.work_h <= 0.0 {
        return false;
    }
    let worker = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| {
            p.act.target == Target::Building(next)
                && matches!(
                    p.act.steps.get(usize::from(p.act.step)),
                    Some(Step::Work { .. })
                )
                && sim.rules().catalog.activities[usize::from(p.act.def)].behavior
                    == civ_agents::Behavior::Build
        })
        .min_by_key(|p| p.id);
    let Some(worker) = worker else {
        return false;
    };
    assert_eq!(worker.pos, build::centre_m(&site.spec));
    println!(
        "TCE_SITE_WORKER id={} building={}",
        worker.id.get(),
        next.get()
    );
    workshop_growth_capture(sim, folder, label, old, next, firm);
    true
}

/// Look for a working resident at this particular shop, excluding workers still in transit.
fn workshop_maker(sim: &Sim, shop: PermanentId, firm: PermanentId) -> Option<PermanentId> {
    use civ_agents::{Behavior, Step, Target};
    let catalog = &sim.rules().catalog;
    let centre = sim.people().firm_site(sim.land(), catalog, firm)?;
    let building = sim.land().buildings.iter().find(|b| b.id == shop)?;
    if building.firm != Some(firm)
        || !building.roofed()
        || build::centre_m(&building.spec) != centre
    {
        return None;
    }
    sim.people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| {
            p.trip.is_none()
                && p.pos == centre
                && p.act.target == Target::Firm(firm)
                && matches!(
                    p.act.steps.get(usize::from(p.act.step)),
                    Some(Step::Work { .. })
                )
                && matches!(
                    catalog.activities[usize::from(p.act.def)].behavior,
                    Behavior::Make | Behavior::Hire
                )
        })
        .map(|p| p.id)
        .min()
}

/// Optional native evidence from controlled initial crowding, then ordinary daily decisions.
fn workshop_growth_capture(
    sim: &mut Sim,
    folder: &Path,
    label: &str,
    old: PermanentId,
    next: PermanentId,
    firm: PermanentId,
) {
    let b = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == next)
        .expect("observed building")
        .clone();
    let centre = build::centre_m(&b.spec);
    let saves = commons_persist::SaveDir::create(folder.join(label), civ_schema::SAVE_EXTENSION)
        .expect("directory");
    let saved = civ_sim::persist::save(sim, &saves, commons_persist::SaveKind::Manual, label)
        .expect("save");
    let metadata = serde_json::json!({
        "setup": "controlled existing workshop, framing knowledge, discretionary timber and recorded crowding",
        "design_and_construction": "ordinary agent decisions after setup",
        "minute": sim.now().minutes(), "building": next.get(), "old_building": old.get(),
        "firm": firm.get(), "firm_open": sim.people().firm(firm).is_some_and(|f| f.is_open()),
        "firm_site": sim.people().firm_site(sim.land(), &content().catalog, firm),
        "maker_at_old_site": workshop_maker(sim, old, firm).map(|id| id.get()),
        "at_work": sim.people().at_work_for(&content().catalog, firm),
        "focus_x": centre.0, "focus_y": centre.1, "stage": b.stage, "work_h": b.work_h,
        "roofed": b.roofed(), "save": saved.path,
        "old_spec": sim.land().buildings.iter().find(|b| b.id == old).map(|b| format!("{:?}",b.spec)),
        "old_firm": sim.land().buildings.iter().find(|b| b.id == old).and_then(|b| b.firm).map(|f| f.get()),
    });
    std::fs::write(
        folder.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&metadata).expect("json"),
    )
    .expect("metadata");
    println!("TCE_WORKSHOP_GROWTH {label} {metadata}");
}

#[test]
fn a_completed_workshop_replacement_waits_for_equipment_then_frees_the_old_shell() {
    let (mut sim, firm, [small, _, enough]) = workshop_reuse_world();
    let catalog = &content().catalog;
    let oven = good("core:good/oven");
    // A roofed intended replacement is already paid for. Its choice remains meaningful
    // if crowding subsides before the move; installed equipment still prevents teleporting.
    let business = sim
        .people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("firm");
    business.stores[oven] = 0.5;
    let mut land = sim.land().clone();
    land.buildings
        .iter_mut()
        .find(|b| b.id == enough)
        .expect("replacement")
        .firm = Some(firm);
    let before = land.clone();
    sim.people()
        .hand_on_workshops(&mut land, catalog, sim.now().day_index() + 100);
    assert_eq!(land, before, "equipment cannot move implicitly");
    sim.people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("firm")
        .stores[oven] = 0.0;
    sim.people()
        .hand_on_workshops(&mut land, catalog, sim.now().day_index() + 100);
    assert_eq!(
        land.buildings
            .iter()
            .find(|b| b.id == small)
            .expect("old shell retained")
            .firm,
        None
    );
    let next = land
        .buildings
        .iter()
        .find(|b| b.id == enough)
        .expect("new shell");
    assert_eq!(
        sim.people().firm_site(&land, catalog, firm),
        Some(build::centre_m(&next.spec))
    );
}

#[test]
fn workshop_replacement_needs_means_crowding_and_room_to_improve() {
    for (bays, demand, timber, fixed) in [
        (1, 2, 40_000.0, false),  // Existing room is sufficient.
        (1, 5, 0.0, false),       // No discretionary means for another building.
        (1, 5, 40_000.0, true),   // A station needs physical relocation.
        (4, 40, 40_000.0, false), // No known design improves on this shell.
    ] {
        let (mut sim, household, home) = housed_framers(3, "core:good/timber", timber);
        let catalog = &content().catalog;
        let def = &catalog.buildings[program("core:building/workshop")];
        let spec = build::design_shape(
            def,
            &catalog.goods,
            Shape::Bays {
                bays,
                storeys: 1,
                lofts: 0,
            },
            (home.0 + 15.0, home.1),
            Some(home),
        )
        .expect("design");
        let old = sim
            .place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
            .expect("shell");
        let firm = busy_firm(&mut sim, household, demand);
        sim.land_mut_for_tests()
            .buildings
            .iter_mut()
            .find(|b| b.id == old)
            .expect("old")
            .firm = Some(firm);
        if fixed {
            sim.people_mut_for_tests()
                .firms
                .iter_mut()
                .find(|f| f.id == firm)
                .expect("firm")
                .stores[good("core:good/oven")] = 0.5;
        }
        sim.advance_minutes(20 * 24 * 60)
            .expect("ordinary decisions");
        assert!(
            !sim.land()
                .buildings
                .iter()
                .any(|b| b.id != old && b.firm == Some(firm)),
            "unexpected replacement: bays={bays} demand={demand} timber={timber} fixed={fixed}"
        );
    }
}

#[test]
fn workshop_relocation_invalidates_the_building_response() {
    let (mut sim, firm, [small, _, enough]) = workshop_reuse_world();
    let before = civ_sim::frames::buildings::buildings_rev(&sim);
    let mut land = sim.land().clone();
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, sim.now().day_index());
    *sim.land_mut_for_tests() = land;
    assert_ne!(
        civ_sim::frames::buildings::buildings_rev(&sim),
        before,
        "moving the same firm must invalidate observers even though the sum of firm ids is unchanged"
    );
    let bytes = civ_sim::frames::buildings::buildings_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("response");
    let buildings = response.body_as_buildings().expect("buildings");
    let list = buildings.buildings().expect("list");
    assert_eq!(
        list.iter()
            .find(|b| b.id() == small.get())
            .expect("old shell")
            .firm(),
        0
    );
    assert_eq!(
        list.iter()
            .find(|b| b.id() == enough.get())
            .expect("reused shell")
            .firm(),
        firm.get()
    );
}

#[test]
fn a_crowded_firm_reuses_sufficient_idle_room_and_passes_its_old_shell_on() {
    let (mut sim, firm, [small, large, enough]) = workshop_reuse_world();
    let owner = sim.people().firm(firm).expect("firm").owner;
    let other = busy_firm(&mut sim, owner, 1);
    let mut land = sim.land().clone();
    let mut expected = land.clone();
    for b in &mut expected.buildings {
        if b.id == enough {
            b.firm = Some(firm);
        }
        if b.id == small {
            b.firm = Some(other);
        }
    }
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, sim.now().day_index());
    assert_eq!(
        land, expected,
        "only firm assignments change; geometry, condition and plots stay exact"
    );
    assert_eq!(
        land.buildings
            .iter()
            .find(|b| b.id == large)
            .expect("large")
            .firm,
        None
    );
    let site = build::centre_m(
        &land
            .buildings
            .iter()
            .find(|b| b.id == enough)
            .expect("enough")
            .spec,
    );
    assert_eq!(
        sim.people().firm_site(&land, &content().catalog, firm),
        Some(site)
    );
    let dir = tempfile::tempdir().expect("temporary saves");
    // Optional native-inspection artifacts; ordinary test runs remain temporary.
    let evidence = std::env::var_os("TCE_WORKSHOP_REUSE_EVIDENCE").map(std::path::PathBuf::from);
    let saves = commons_persist::SaveDir::create(
        evidence.as_deref().unwrap_or(dir.path()),
        civ_schema::SAVE_EXTENSION,
    )
    .expect("save directory");
    if evidence.is_some() {
        let before = civ_sim::persist::save(
            &mut sim,
            &saves,
            commons_persist::SaveKind::Manual,
            "before reuse",
        )
        .expect("before save");
        println!(
            "TCE_WORKSHOP_REUSE_BEFORE path={} firm={} old={} next={} focus_m={:.2},{:.2}",
            before.path.display(),
            firm,
            small,
            enough,
            site.0,
            site.1
        );
    }
    // The normal daily review makes the same assignment; loading keeps it exact.
    sim.advance_minutes(24 * 60).expect("daily review");
    assert_eq!(
        sim.land()
            .buildings
            .iter()
            .find(|b| b.id == enough)
            .expect("reused")
            .firm,
        Some(firm)
    );
    let saved = civ_sim::persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "reused workshop",
    )
    .expect("saves");
    if evidence.is_some() {
        println!("TCE_WORKSHOP_REUSE_AFTER path={}", saved.path.display());
    }
    let loaded = civ_sim::persist::load(&saved.path, content()).expect("loads");
    let before = civ_sim::persist::encode_sections(&sim);
    let after = civ_sim::persist::encode_sections(&loaded);
    assert_eq!(before.len(), after.len());
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a.tag, b.tag);
        assert!(a.bytes == b.bytes, "section {}", a.tag);
    }
}

#[test]
fn workshop_reuse_needs_recent_crowding_and_an_usable_owned_shell() {
    let (mut sim, firm, [small, large, enough]) = workshop_reuse_world();
    let day = sim.now().day_index();
    // A past busy spell is not continuing demand.
    let mut land = sim.land().clone();
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, day + 1000);
    assert_eq!(&land, sim.land());
    // The larger shell has no roof, and the sufficient one belongs to another household.
    let other_owner = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h.id)
        .find(|id| *id != sim.people().firm(firm).expect("firm").owner)
        .expect("another household");
    for b in &mut land.buildings {
        if b.id == large {
            b.stage = 2;
        }
        if b.id == enough {
            b.household = other_owner;
        }
    }
    let before = land.clone();
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, day);
    assert_eq!(
        land.buildings
            .iter()
            .find(|b| b.id == small)
            .expect("occupied")
            .firm,
        Some(firm)
    );
    assert_eq!(
        land.buildings.iter().find(|b| b.id == large),
        before.buildings.iter().find(|b| b.id == large)
    );
    // When no shell is sufficient, the greatest available increase is still useful.
    sim.people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("firm")
        .saw_at_once(99, day);
    let mut land = sim.land().clone();
    sim.people()
        .hand_on_workshops(&mut land, &content().catalog, day);
    assert_eq!(
        land.buildings
            .iter()
            .find(|b| b.id == large)
            .expect("largest")
            .firm,
        Some(firm)
    );
}

#[test]
fn a_firm_too_busy_to_house_leaves_the_next_firm_its_workshop() {
    // The means pay for a small workshop, not the largest: the busiest firm gets none, and the
    // next gets its own rather than nothing being built.
    let (mut sim, household, _) = housed_framers(3, "core:good/timber", 40_000.0);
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

#[test]
fn a_hut_on_sloping_ground_has_its_plot_levelled_first_and_the_ground_keeps_it() {
    use civ_land::earth;
    let mut sim = world(3);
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
            // The levelling worker must be able to reach dry, unoccupied ground.
            // A nearby gradient alone may be across a river or on its bank cells.
            if !build::plot_clear(sim.land(), sim.map(), sim.nav(), &rect) {
                continue;
            }
            let from = civ_agents::population::cell_of(sim.map(), home);
            let to = civ_agents::population::cell_of(sim.map(), at);
            if !matches!(
                sim.nav()
                    .route(&sim.map().elevation, from, to, &|_| 0.0, 100_000),
                civ_world::nav::RouteResult::Found(_)
            ) {
                continue;
            }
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
