//! What a machine is worth wanting for (breadth first, slice B08; ADR-0048): a held engine has its
//! fuel made for it, and one yet to be built pulls by what it would bring over its years.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Reason;
use civ_agents::params::Behavior;
use civ_agents::person::Flow;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_land::power::Installation;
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

/// A world a day old.
fn world() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Years".to_owned(),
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
        content(),
        [9; 16],
    )
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    let id = format!("core:good/{id}");
    content().catalog.good_index(&id).expect("a good")
}

fn recipe(id: &str) -> usize {
    let id = format!("core:recipe/{id}");
    let recipes = &content().catalog.recipes;
    recipes.iter().position(|r| r.id == id).expect("a recipe")
}

fn activity(id: &str) -> usize {
    let id = format!("core:activity/{id}");
    let all = &content().catalog.activities;
    all.iter().position(|a| a.id == id).expect("an activity")
}

fn set(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            for &(id, v) in kg {
                h.stores[good(id)] = v;
            }
        }
    }
}

/// The oldest household with a grown member, and one of them.
fn a_home(sim: &Sim) -> (PermanentId, PermanentId) {
    let now = sim.now();
    sim.people()
        .households
        .iter()
        .filter_map(|(_, h)| {
            let who = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| (20.0..60.0).contains(&p.age_years(now)))
            })?;
            Some((h.id, who))
        })
        .min()
        .expect("a household with someone grown")
}

fn teach(sim: &mut Sim, who: PermanentId, techniques: &[&str]) {
    for t in techniques {
        let id = format!("core:technique/{t}");
        let i = content().catalog.technique_index(&id).expect("it");
        if !sim.people().person(who).is_some_and(|p| p.knows(i)) {
            sim.introduce_technique(who, &id, false).expect("taught");
        }
    }
}

/// Two hours after sunrise.
fn to_morning(sim: &mut Sim) {
    let doy = sim.now().day_index().rem_euclid(365);
    let (rise, _) = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    let to = (rise + 120 - sim.now().minute_of_day()).rem_euclid(MINUTES_PER_DAY);
    sim.advance_minutes(to).expect("lives");
}

/// Leaves nothing to choose in this world but the activities in `kept` and rest: study is weighed
/// by none but pupils.
fn nothing_but(sim: &mut Sim, kept: &[usize]) {
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for (i, a) in rules.catalog.activities.iter_mut().enumerate() {
        if !kept.contains(&i) && a.behavior != Behavior::Rest {
            a.behavior = Behavior::Study;
        }
    }
}

/// What a household holds that has a gas engine with a dynamo beside it, all to make gas with, and
/// no gas.
const A_STATION: [(&str, f64); 6] = [
    ("gas_engine", 1.0),
    ("dynamo", 1.0),
    ("gas_holder", 1.0),
    ("gas_retort", 1.0),
    ("coal", 2_000.0),
    ("coal_gas", 0.0),
];

#[test]
fn a_held_engine_is_to_be_fed_where_it_could_be_and_has_something_to_turn() {
    let mut sim = world();
    let (h, who) = a_home(&sim);
    let fed =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.engines_to_feed_for_tests(ctx, h));
    set(&mut sim, h, &A_STATION);
    assert_eq!(fed(&mut sim), [], "no way to any gas");
    teach(&mut sim, who, &["gas_making"]);
    // Eight hours at 3 kW, 24 kWh, at 12 % of gas's 40 MJ a kilogram: 18 kg.
    let one = fed(&mut sim);
    assert_eq!(one.len(), 1);
    assert_eq!((one[0].0, one[0].1), (good("gas_engine"), good("coal_gas")));
    assert!((one[0].2 - 18.0).abs() < 1e-9, "{} kg", one[0].2);
    // Not one half built, nor one with nothing to turn, nor gas there is no holder for.
    for without in ["gas_engine", "dynamo", "gas_holder"] {
        set(&mut sim, h, &[(without, 0.5)]);
        assert_eq!(fed(&mut sim), [], "without a whole {without}");
        set(&mut sim, h, &[(without, 1.0)]);
    }
    assert_eq!(fed(&mut sim).len(), 1);
}

/// Makes gas light work, so that whether it is made says whether it is wanted.
fn gas_is_quick(sim: &mut Sim) {
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    let r = &mut rules.catalog.recipes[recipe("make_gas")];
    (r.unit_h, r.session_h) = (0.001, 0.0);
}

#[test]
fn someone_makes_the_gas_their_engine_stands_idle_without() {
    let mut sim = world();
    let (h, who) = a_home(&sim);
    let making = activity("make_gas");
    teach(&mut sim, who, &["gas_making"]);
    gas_is_quick(&mut sim);
    to_morning(&mut sim);
    nothing_but(&mut sim, &[making]);
    set(&mut sim, h, &A_STATION);
    let receipt = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, who));
        let p = sim.people().person(who).expect("them");
        p.receipts.back().expect("a receipt").clone()
    };
    let r = receipt(&mut sim);
    let weighed = [Some(&r.chosen), r.runner_up.as_ref()]
        .into_iter()
        .flatten()
        .find(|s| usize::from(s.def) == making)
        .unwrap_or_else(|| panic!("making gas was not weighed: {:?}", r.excluded));
    assert!(weighed.terms.iter().any(|t| t.reason == Reason::Tools));
    // With a day's gas in the holder no more is made.
    set(&mut sim, h, &[("coal_gas", 18.0)]);
    let r = receipt(&mut sim);
    let why = r.excluded.iter().find(|e| usize::from(e.0) == making);
    assert_eq!(why.map(|e| e.1), Some(Reason::NotNeeded));
}

#[test]
fn a_household_resolved_day_makes_it_too() {
    let mut sim = world();
    let (h, who) = a_home(&sim);
    teach(&mut sim, who, &["gas_making"]);
    let settlement = sim.land().settlements[0].id;
    sim.set_household_resolved([settlement]);
    sim.advance_to_midnight().expect("advances");
    set(&mut sim, h, &A_STATION);
    let made = |sim: &Sim| {
        let x = sim.people().household(h).expect("a home");
        x.flows.get(Flow::Made, good("coal_gas"))
    };
    let before = made(&sim);
    // Days of plenty at home, so that some of one is free for it.
    let mut gas = Vec::new();
    for _ in 0..5 {
        set(
            &mut sim,
            h,
            &[("bread", 40.0), ("grain", 900.0), ("firewood", 900.0)],
        );
        sim.advance_to_midnight().expect("advances");
        assert!(
            sim.people().household_resolved().contains(&settlement),
            "lived by households"
        );
        gas.push(made(&sim) - before);
    }
    // The two halves of a day are weighed before either is lived, so each may make a day's gas, at
    // the hours that takes: one session fills most of half a day. With that in the holder, no more
    // is made on any day after.
    let enough = gas.iter().position(|kg| *kg > 17.99);
    let enough = enough.unwrap_or_else(|| panic!("never a day's gas: {gas:?} kg"));
    assert!(
        enough < 4,
        "too late to see whether more is made: {gas:?} kg"
    );
    assert!(gas[enough] < 36.5, "{gas:?} kg of gas");
    assert!(gas[enough..].iter().all(|kg| *kg == gas[enough]), "{gas:?}");
}

/// The largest household with a home begun and someone grown, and one of those, ten days on. Its
/// home is finished, it has food for years and no lamp, and that one knows `techniques`.
fn a_house(sim: &mut Sim, techniques: &[&str]) -> (PermanentId, PermanentId) {
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("lives");
    let now = sim.now();
    let (_, building, h, who) = sim
        .land()
        .buildings
        .iter()
        .filter(|b| sim.rules().catalog.is_dwelling(&b.spec.program))
        .filter_map(|b| {
            let x = sim.people().household(b.household)?;
            let who = x.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| (20.0..60.0).contains(&p.age_years(now)))
            })?;
            Some((x.members.len(), b.id, x.id, who))
        })
        .max()
        .expect("a home with someone grown");
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.id == building {
            b.stage = civ_grammar::Stage::ALL.len() as _;
        }
    }
    teach(sim, who, techniques);
    set(sim, h, &[("grain", 100_000.0)]);
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        for (kg, g) in x.stores.iter_mut().zip(&content().catalog.goods) {
            if g.light.is_some() {
                *kg = 0.0;
            }
        }
    }
    (h, who)
}

/// Gives `owner` a fall of water, its headrace dug, that turns a wheel at `kw` kilowatts.
fn give_fall(sim: &mut Sim, owner: PermanentId, kw: f64) {
    let id = sim.allocate_id_for_tests();
    let home = sim.people().household(owner).expect("a home").home;
    let land = sim.land_mut_for_tests();
    land.installations.push(Installation {
        id,
        reach: 0,
        at: [f64::from(home.0), f64::from(home.1)],
        head_m: 2.0,
        race_m3s: 0.5,
        efficiency: 0.3,
        rated_kw: kw,
        owner,
        building: None,
    });
    land.reach_discharges[0] = 50.0;
}

/// Makes good `id` take `hours` of work to build and nothing else, in this world alone.
fn costs(sim: &mut Sim, id: &str, hours: f64) {
    let g = good(id);
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for r in &mut rules.catalog.recipes {
        if r.outputs.first().is_some_and(|o| o.0 == g) {
            r.unit_h = hours;
            r.inputs.clear();
            r.session_inputs.clear();
            r.tools.clear();
        }
    }
}

/// How many times over machine `id` would repay household `h`.
fn times(sim: &mut Sim, h: PermanentId, id: &str) -> f64 {
    sim.with_ctx_for_tests(|pop, ctx| pop.times_over_for_tests(ctx, h, good(id)))
}

#[test]
fn a_dynamo_is_worth_the_light_of_its_years_to_a_household_sure_of_its_food() {
    let mut sim = world();
    let (h, _) = a_house(&mut sim, &["dynamo"]);
    costs(&mut sim, "dynamo", 600.0);
    assert_eq!(times(&mut sim, h, "dynamo"), 0.0, "nothing to turn it");
    give_fall(&mut sim, h, 2.0);
    let whole = times(&mut sim, h, "dynamo");
    assert!(whole > 1.0, "{whole}");
    // What it reckons, told in hours, is what it is weighed by.
    let m =
        sim.with_ctx_for_tests(|pop, ctx| pop.machine_weighed_for_tests(ctx, h, good("dynamo")));
    let told = m.whole_h * m.food / m.cost_h.expect("a cost");
    assert!((told - whole).abs() < 1e-9, "{told}, not {whole}: {m:?}");
    // Twice the work is worth half as much of it, and one of more work than it saves, nothing.
    costs(&mut sim, "dynamo", 1_200.0);
    let half = times(&mut sim, h, "dynamo");
    assert!((half / whole - 0.5).abs() < 1e-9, "{half} of {whole}");
    costs(&mut sim, "dynamo", 1.0e6);
    assert_eq!(times(&mut sim, h, "dynamo"), 0.0);
    costs(&mut sim, "dynamo", 600.0);
    // Five years of evenings in place of twenty: more than a quarter of the worth, since the first
    // years count for most.
    let life = |sim: &mut Sim, hours: f64| {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let d = &mut rules.catalog.goods[good("dynamo")];
        std::mem::replace(&mut d.tool.as_mut().expect("a tool").life_h, hours)
    };
    let was = life(&mut sim, 5.0 * 4.0 * 365.0);
    let short = times(&mut sim, h, "dynamo") / whole;
    let expected = (1.0 - (-0.25f64).exp()) / (1.0 - (-1.0f64).exp());
    assert!((short - expected).abs() < 1e-9, "{short}, not {expected}");
    life(&mut sim, was);
    // Its own home's light is most of it: without a roof over it, less.
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.household == h {
            b.stage = 0;
        }
    }
    assert!(times(&mut sim, h, "dynamo") < whole);
}

#[test]
fn an_engine_is_charged_for_the_dynamo_it_has_yet_to_stand_beside() {
    let mut sim = world();
    let (h, _) = a_house(&mut sim, &["dynamo", "gas_engine"]);
    costs(&mut sim, "dynamo", 600.0);
    costs(&mut sim, "gas_engine", 800.0);
    let both = times(&mut sim, h, "gas_engine");
    assert!(both > 1.0, "{both}");
    set(&mut sim, h, &[("dynamo", 1.0)]);
    let alone = times(&mut sim, h, "gas_engine");
    assert!((alone / both - 1_400.0 / 800.0).abs() < 1e-9, "{alone}");
    // Where water falls, that would turn the dynamo for nothing.
    give_fall(&mut sim, h, 2.0);
    assert_eq!(times(&mut sim, h, "gas_engine"), 0.0);
}

#[test]
fn a_wheel_is_worth_the_grinding_it_spares() {
    let mut sim = world();
    let (h, _) = a_house(&mut sim, &["rotary_quern", "jointed_frame", "water_wheel"]);
    costs(&mut sim, "water_wheel", 100.0);
    assert_eq!(times(&mut sim, h, "water_wheel"), 0.0, "no fall to turn it");
    give_fall(&mut sim, h, 2.0);
    let worth = times(&mut sim, h, "water_wheel");
    assert!(worth > 1.0, "{worth}");
    costs(&mut sim, "water_wheel", 1.0e6);
    assert_eq!(times(&mut sim, h, "water_wheel"), 0.0);
}

#[test]
fn someone_builds_a_machine_for_its_years_and_a_hungry_house_does_not() {
    let mut sim = world();
    let building = activity("build_dynamo");
    let (h, who) = a_house(&mut sim, &["dynamo"]);
    give_fall(&mut sim, h, 2.0);
    costs(&mut sim, "dynamo", 600.0);
    to_morning(&mut sim);
    nothing_but(&mut sim, &[building]);
    let points = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, who));
        let p = sim.people().person(who).expect("them");
        let r = p.receipts.back().expect("a receipt");
        let weighed = [Some(&r.chosen), r.runner_up.as_ref()]
            .into_iter()
            .flatten()
            .find(|s| usize::from(s.def) == building)
            .unwrap_or_else(|| panic!("building was not weighed: {:?}", r.excluded));
        let of = |reason| -> f32 {
            let terms = weighed.terms.iter().filter(|t| t.reason == reason);
            terms.map(|t| t.points).sum()
        };
        (of(Reason::OverItsLife), of(Reason::Tools))
    };
    let w = sim.rules().people.decision.clone();
    let (life, tools) = points(&mut sim);
    assert!(f64::from(life) > w.w_tools, "{life}");
    assert!(f64::from(life) <= w.w_food + 1e-5, "{life}");
    assert_eq!(tools, 0.0);
    // One of more work than it saves is wanted as any tool is.
    costs(&mut sim, "dynamo", 1.0e6);
    let (life, tools) = points(&mut sim);
    assert_eq!(life, 0.0);
    assert!(tools > 0.0);
    // And so is a good one by a household with nothing to eat.
    costs(&mut sim, "dynamo", 600.0);
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            for (kg, g) in x.stores.iter_mut().zip(&content().catalog.goods) {
                if g.kcal_per_kg > 0.0 {
                    *kg = 0.0;
                }
            }
        }
    }
    let (life, tools) = points(&mut sim);
    assert_eq!(life, 0.0);
    assert!(tools > 0.0);
}

#[test]
fn a_household_resolved_day_builds_it_for_its_years_too() {
    // With a tool counting for nothing as a tool, and nobody at home left to learn the craft by
    // working at it, only what one would bring over its life is left.
    let built = |hours: f64| {
        let mut sim = world();
        let (h, _) = a_house(&mut sim, &["dynamo"]);
        let members = sim.people().household(h).expect("a home").members.clone();
        for m in members {
            teach(&mut sim, m, &["dynamo"]);
        }
        give_fall(&mut sim, h, 2.0);
        costs(&mut sim, "dynamo", hours);
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.decision.w_tools = 0.0;
        let home = sim.people().household(h).expect("a home");
        let settlement = home.settlement.expect("a settled home");
        sim.set_household_resolved([settlement]);
        for _ in 0..5 {
            sim.advance_to_midnight().expect("advances");
            set(
                &mut sim,
                h,
                &[("bread", 40.0), ("grain", 100_000.0), ("firewood", 900.0)],
            );
        }
        assert!(
            sim.people().household_resolved().contains(&settlement),
            "lived by households"
        );
        sim.people().household(h).expect("a home").stores[good("dynamo")]
    };
    assert_eq!(built(1.0e6), 0.0);
    assert!(built(600.0) > 0.0);
}
