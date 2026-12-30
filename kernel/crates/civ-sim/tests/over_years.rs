//! What a machine is worth wanting for (breadth first, slice B08; ADR-0048): a held engine has its
//! fuel made for it.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Reason;
use civ_agents::params::Behavior;
use civ_agents::person::Flow;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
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
    gas_is_quick(&mut sim);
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
    }
    let gas = made(&sim) - before;
    assert!((gas - 18.0).abs() < 0.5, "{gas} kg of gas");
}
