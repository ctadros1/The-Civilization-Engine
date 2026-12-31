//! What a machine is worth wanting for (breadth first, slice B08; ADR-0048): a held engine has its
//! fuel made for it, and one yet to be built pulls by what it would bring over its years.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Reason;
use civ_agents::market::Offer;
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

/// Takes away all that household `h` has and none of it eats, then has it hold `grain` kilograms of
/// grain beyond what it keeps, and of flint, of which it keeps little, `flint` beyond what it keeps.
fn purse(sim: &mut Sim, h: PermanentId, grain: f64, flint: f64) {
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores.fill(0.0);
        }
    }
    // What it keeps does not hang on what it holds of these.
    set(sim, h, &[("grain", 100_000.0), ("toolstone", 0.0)]);
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
    set(
        sim,
        h,
        &[
            ("grain", keep[good("grain")] + grain),
            ("toolstone", keep[good("toolstone")] + flint),
        ],
    );
}

/// A household whose dynamo wants 40 kg of iron and a hundred hours' work, which has no way to
/// iron of its own; a neighbour with 200 kg of iron that asks `price` kilograms of flint for one.
/// The buyer, one of its people and the seller.
fn iron_for_flint(sim: &mut Sim, price: f32) -> (PermanentId, PermanentId, PermanentId) {
    for_flint(sim, "iron", price)
}

/// As [`iron_for_flint`], what the dynamo is made of and the neighbour offers being good `id`.
fn for_flint(sim: &mut Sim, id: &str, price: f32) -> (PermanentId, PermanentId, PermanentId) {
    let (h, who) = a_house(sim, &["dynamo"]);
    give_fall(sim, h, 2.0);
    costs(sim, "dynamo", 100.0);
    let (dynamo, of) = (good("dynamo"), good(id));
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for r in &mut rules.catalog.recipes {
        if r.outputs.first().is_some_and(|o| o.0 == dynamo) {
            r.inputs = vec![(of, 40.0)];
        }
    }
    let home = sim.people().household(h).expect("a home").settlement;
    let people = sim.people_mut_for_tests();
    let mut seller = None;
    for (_, x) in people.households.iter_mut() {
        x.offers.clear();
        if x.id != h && x.settlement == home && !x.members.is_empty() && seller.is_none() {
            seller = Some(x.id);
            x.stores[of] = 200.0;
            x.offers = vec![Offer {
                good: of as u16,
                payment: good("toolstone") as u16,
                price,
                units: 200.0,
                ask_h: 1.0,
            }];
        }
    }
    (h, who, seller.expect("a neighbour"))
}

fn holds(sim: &Sim, h: PermanentId, id: &str) -> f64 {
    sim.people().household(h).expect("a home").stores[good(id)]
}

/// The iron household `h` asks for.
fn asks_for_iron(sim: &mut Sim, h: PermanentId) -> f64 {
    let asks = sim.with_ctx_for_tests(|pop, ctx| pop.asks_for_tests(ctx, h));
    asks.iter()
        .filter(|a| a.0 == good("iron"))
        .map(|a| a.1)
        .sum()
}

/// The kilograms of iron household `h` would buy at a neighbour's door now.
fn would_buy(sim: &mut Sim, h: PermanentId, seller: PermanentId) -> f64 {
    let deal =
        sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, h, Some(seller)));
    deal.map_or(0.0, |(g, units, _)| {
        assert_eq!(g, good("iron"));
        units
    })
}

#[test]
fn one_who_can_pay_for_five_of_the_forty_kilograms_its_machine_wants_buys_five() {
    let mut sim = world();
    let (h, who, seller) = iron_for_flint(&mut sim, 2.0);
    // Flint for five kilograms, and grain it could pay with if anybody asked for grain.
    purse(&mut sim, h, 5_000.0, 10.0);
    let asked = asks_for_iron(&mut sim, h);
    assert!((asked - 40.0).abs() < 1e-6, "{asked} kg asked for");
    let kept = holds(&sim, h, "toolstone") - 10.0;
    let (iron, flint) = (
        holds(&sim, seller, "iron"),
        holds(&sim, seller, "toolstone"),
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.buy_at_door_for_tests(ctx, h, seller, who));
    let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
    let bought = holds(&sim, h, "iron");
    assert!(near(bought, 5.0), "{bought} kg bought");
    // Its keep is whole, and what left one came to the other.
    assert!(near(holds(&sim, h, "toolstone"), kept), "of {kept} kg kept");
    assert!(near(iron - holds(&sim, seller, "iron"), 5.0));
    assert!(near(holds(&sim, seller, "toolstone") - flint, 10.0));
    let offers = &sim.people().household(seller).expect("a neighbour").offers;
    assert!(near(f64::from(offers[0].units), 195.0), "{offers:?}");
    // Nothing is left to pay with but what it keeps, and that it does not spend.
    assert_eq!(would_buy(&mut sim, h, seller), 0.0);
    // With all it could wish to pay with it buys what one person carries, as it did.
    purse(&mut sim, h, 5_000.0, 500.0);
    let load = would_buy(&mut sim, h, seller);
    let carry = sim.rules().people.household.carry_kg;
    assert!(near(load, carry.min(carry / 2.0)), "{load} kg");
}

#[test]
fn half_a_kilogram_is_bought_only_where_half_a_kilogram_is_all_that_is_short() {
    let mut sim = world();
    let (h, _, seller) = iron_for_flint(&mut sim, 2.0);
    purse(&mut sim, h, 5_000.0, 1.0);
    assert_eq!(would_buy(&mut sim, h, seller), 0.0, "of forty");
    purse(&mut sim, h, 5_000.0, 2.0);
    let one = would_buy(&mut sim, h, seller);
    assert!((one - 1.0).abs() < 1e-4, "{one} kg");
    purse(&mut sim, h, 5_000.0, 1.0);
    set(&mut sim, h, &[("iron", 39.5)]);
    let asked = asks_for_iron(&mut sim, h);
    assert!((asked - 0.5).abs() < 1e-6, "{asked} kg asked for");
    let last = would_buy(&mut sim, h, seller);
    assert!((last - 0.5).abs() < 1e-4, "{last} kg");
    // One whose flint is all it could pay with asks for no more than that would pay for: less than
    // a kilogram, but forty are still short, and it is not at a door for every crumb.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == seller {
            x.offers[0].price = 12.0;
        }
    }
    purse(&mut sim, h, 0.0, 6.0);
    let asked = asks_for_iron(&mut sim, h);
    assert!(asked > 0.0 && asked < 1.0, "{asked} kg asked for");
    assert_eq!(would_buy(&mut sim, h, seller), 0.0, "of forty");
}

/// Where a kilogram costs more than one person carries, a load of payment buys what it buys: what it
/// has enough for without the machine's order it has enough for with it.
#[test]
fn where_a_kilogram_costs_more_than_one_carries_a_whole_load_of_payment_is_enough() {
    let mut sim = world();
    let (h, who, seller) = iron_for_flint(&mut sim, 30.0);
    let carry = sim.rules().people.household.carry_kg;
    // Flint for a load and a little more, less than a kilogram of iron costs.
    purse(&mut sim, h, 5_000.0, carry + 5.0);
    let kept = holds(&sim, h, "toolstone") - carry - 5.0;
    let some = would_buy(&mut sim, h, seller);
    assert!((some - carry / 30.0).abs() < 1e-4, "{some} kg");
    sim.with_ctx_for_tests(|pop, ctx| pop.buy_at_door_for_tests(ctx, h, seller, who));
    let left = holds(&sim, h, "toolstone") - kept;
    assert!((left - 5.0).abs() < 1e-4, "{left} kg of flint left");
    // Less than a load of payment is a crumb, as elsewhere.
    assert_eq!(would_buy(&mut sim, h, seller), 0.0);
}

/// Ore, which is dug and not made: an order cut to the purse at what the machine is worth is no
/// bound under a kilogram on what the purse buys at the price asked.
#[test]
fn one_whose_order_its_purse_cuts_to_a_crumb_buys_a_kilogram_where_it_can_pay_for_one() {
    let mut sim = world();
    let (h, _, seller) = for_flint(&mut sim, "copper_ore", 2.0);
    let ore = good("copper_ore");
    let asked = |sim: &mut Sim| {
        let asks = sim.with_ctx_for_tests(|pop, ctx| pop.asks_for_tests(ctx, h));
        asks.iter().filter(|a| a.0 == ore).map(|a| a.1).sum::<f64>()
    };
    let buys = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, h, Some(seller)))
            .map_or(0.0, |d| d.1)
    };
    purse(&mut sim, h, 5_000.0, 10.0);
    let kg = asked(&mut sim);
    assert!((kg - 40.0).abs() < 1e-6, "{kg} kg asked for");
    let five = buys(&mut sim);
    assert!((five - 5.0).abs() < 1e-4, "{five} kg");
    purse(&mut sim, h, 0.0, 6.0);
    let kg = asked(&mut sim);
    assert!(kg > 0.0 && kg < 1.0, "{kg} kg asked for");
    let one = buys(&mut sim);
    assert!((one - 1.0).abs() < 1e-4, "{one} kg");
}

#[test]
fn iron_for_no_machine_worth_asking_toward_is_bought_by_the_load_as_before() {
    let mut sim = world();
    let (h, _, seller) = iron_for_flint(&mut sim, 0.5);
    let carry = sim.rules().people.household.carry_kg;
    // A dynamo of more work than it would ever save is still wanted, as any tool is, and its iron
    // kept, but nothing is asked for toward it.
    let dynamo = good("dynamo");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for r in &mut rules.catalog.recipes {
        if r.outputs.first().is_some_and(|o| o.0 == dynamo) {
            r.unit_h = 1.0e6;
        }
    }
    purse(&mut sim, h, 5_000.0, 2.5);
    assert_eq!(asks_for_iron(&mut sim, h), 0.0);
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
    assert!(keep[good("iron")] >= 40.0 - 1e-6, "its iron is kept");
    assert_eq!(would_buy(&mut sim, h, seller), 0.0, "five of forty");
    purse(&mut sim, h, 5_000.0, carry);
    let load = would_buy(&mut sim, h, seller);
    assert!((load - carry).abs() < 1e-4, "{load} kg");
}

#[test]
fn a_smith_bought_out_a_little_at_a_time_still_has_the_iron_for_his_own_work() {
    let mut sim = world();
    let (h, who, smith) = iron_for_flint(&mut sim, 2.0);
    // His home stands finished: until it does he sells nothing he could build with.
    for b in &mut sim.land_mut_for_tests().buildings {
        if b.household == smith {
            b.stage = civ_grammar::Stage::ALL.len() as _;
        }
    }
    // The smith wants a dynamo of his own and keeps the iron for it.
    let hand = sim.people().household(smith).expect("a home").members[0];
    teach(
        &mut sim,
        hand,
        &["dynamo", "charcoal_burning", "bloomery", "forging"],
    );
    give_fall(&mut sim, smith, 2.0);
    let mut keeps = |kg: f64| {
        set(&mut sim, smith, &[("iron", kg)]);
        let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, smith));
        keep[good("iron")]
    };
    let keep = keeps(1_000.0);
    assert!(keep >= 40.0 - 1e-6, "{keep} kg kept");
    // He holds eighteen kilograms more than that.
    assert_eq!(keeps(keep + 18.0), keep);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, smith));
    let offers = &sim.people().household(smith).expect("a home").offers;
    let offer = *offers
        .iter()
        .find(|o| usize::from(o.good) == good("iron"))
        .unwrap_or_else(|| panic!("no iron offered: {offers:?}"));
    assert!((f64::from(offer.units) - 18.0).abs() < 1e-3);
    // Bought a kilogram or two at a time, for as long as he will sell.
    let pay = usize::from(offer.payment);
    let mut times = 0;
    for _ in 0..60 {
        purse(&mut sim, h, 5_000.0, 0.0);
        let kept = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == h {
                x.stores[pay] = kept[pay] + f64::from(offer.price) * 1.5;
            }
        }
        let before = holds(&sim, smith, "iron");
        sim.with_ctx_for_tests(|pop, ctx| pop.buy_at_door_for_tests(ctx, h, smith, who));
        times += i32::from(holds(&sim, smith, "iron") < before);
    }
    assert!(times >= 3, "bought {times} times");
    let left = holds(&sim, smith, "iron");
    assert!(left >= keep - 1e-3, "{left} kg left of {keep} kept");
    assert!(left < keep + 1.0 + 1e-3, "{left} kg left of {keep} kept");
}

#[test]
fn nobody_walks_further_for_a_kilogram_than_the_kilogram_is_worth() {
    let mut sim = world();
    let (h, _, _) = iron_for_flint(&mut sim, 2.0);
    let far = |sim: &mut Sim, min: f64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.deal_a_walk_off_for_tests(ctx, h, min))
    };
    purse(&mut sim, h, 5_000.0, 2.0);
    let (_, one, worth_h) = far(&mut sim, 0.0).expect("a kilogram at the next door");
    assert!((one - 1.0).abs() < 1e-4, "{one} kg");
    // Half of what it saves for the way there, and half for the way home.
    let even = worth_h * 60.0 / 2.0;
    let (_, _, left_h) = far(&mut sim, even * 0.9).expect("still worth it");
    assert!((left_h - worth_h * 0.1).abs() < 1e-3, "{left_h} h");
    assert_eq!(far(&mut sim, even * 1.01), None);
    // Five are worth five times the walk.
    purse(&mut sim, h, 5_000.0, 10.0);
    let (_, five, _) = far(&mut sim, even * 1.01).expect("worth it for five");
    assert!((five - 5.0).abs() < 1e-4, "{five} kg");
}
