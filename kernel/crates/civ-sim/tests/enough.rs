//! When enough is made (ADR-0032 §2, amended 2026-12-31): someone who wants a day's worth of bread
//! makes a day's worth, in a day lived by the minute and in one lived by household; what one session
//! does not make another does; and what is left of the time goes to other work. That a day spread
//! over the clock makes as much as a whole one is `spread_day.rs`'s.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::params::{Behavior, GoodDef, GoodUse};
use civ_agents::person::{Flow, Household};
use civ_agents::population;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, Sim};

/// A minute of the quickest baking: what a session kept in whole minutes may pass its want by.
const A_MINUTES_BREAD_KCAL: f64 = 300.0;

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

fn good(sim: &Sim, id: &str) -> usize {
    let mut goods = sim.rules().catalog.goods.iter();
    goods.position(|g| g.id == id).expect(id)
}

fn baking(sim: &Sim) -> usize {
    let mut all = sim.rules().catalog.activities.iter();
    all.position(|a| a.id == "core:activity/bake_bread")
        .expect("baking at the hearth")
}

/// Whether `d` counts as food in hand.
fn ready(d: &GoodDef) -> bool {
    d.edible() && !d.kept_back()
}

/// Someone grown alone in a home of a world ten days old, lived by household if `resolved`, at a
/// midnight whose day is still to be lived: with `days` of bread, no other food but plenty of flour,
/// and plenty of wood. A session of baking takes at most `longest` minutes, where given, none of them
/// for setting up, so that a slow hand too makes some in it.
fn alone(resolved: bool, days: f64, longest: Option<u32>) -> (Sim, PermanentId, PermanentId) {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Enough".to_owned(),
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
        [7; 16],
    )
    .expect("world");
    if let Some(longest) = longest {
        let bake = baking(&sim);
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let def = &mut rules.catalog.activities[bake];
        def.max_minutes = longest;
        let recipe = def.recipe.expect("a recipe");
        rules.catalog.recipes[recipe].session_h = 0.0;
    }
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    let now = sim.now();
    let grown = |sim: &Sim, m: PermanentId| {
        let p = sim.people().person(m).expect("lives");
        (20.0..50.0).contains(&p.age_years(now))
    };
    let (home, who, others) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, x)| {
            let who = x.members.iter().copied().find(|&m| grown(&sim, m))?;
            let others = x.members.iter().copied().filter(|&m| m != who);
            Some((x.id, who, others.collect::<Vec<_>>()))
        })
        .expect("a home with someone grown");
    for m in others {
        sim.die_for_tests(m);
    }
    if resolved {
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    sim.advance_to_midnight().expect("advances");
    let now = sim.now();
    let (bread, flour, wood) = (
        good(&sim, "core:good/bread"),
        good(&sim, "core:good/flour"),
        good(&sim, "core:good/firewood"),
    );
    let goods = sim.rules().catalog.goods.clone();
    let params = sim.rules().people.clone();
    let day_kcal = params.household.daily_kcal_per_person;
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id == home) {
        assert_eq!(x.members, vec![who], "alone");
        x.stores = population::stores_now(x, now, &params, &goods);
        x.stores_at = now;
        for (kg, d) in x.stores.iter_mut().zip(&goods) {
            if d.purpose == GoodUse::Food {
                *kg = 0.0;
            }
        }
        x.stores[bread] = days * day_kcal / goods[bread].kcal_per_kg;
        x.stores[flour] = 100.0;
        x.stores[wood] = 300.0;
    }
    (sim, home, who)
}

fn household(sim: &Sim, home: PermanentId) -> &Household {
    sim.people().household(home).expect("lives")
}

/// Ready food household `home` has made since its books began, and all of it that has gone from its
/// stores by whatever way, kcal.
fn made_and_gone(sim: &Sim, home: PermanentId) -> (f64, f64) {
    let x = household(sim, home);
    let (mut made, mut gone) = (0.0, 0.0);
    for (g, d) in sim.rules().catalog.goods.iter().enumerate() {
        if !ready(d) {
            continue;
        }
        made += x.flows.get(Flow::Made, g) * d.kcal_per_kg;
        for flow in Flow::ALL {
            if !matches!(
                flow,
                Flow::Brought | Flow::Got | Flow::Made | Flow::Received
            ) {
                gone += x.flows.get(flow, g) * d.kcal_per_kg;
            }
        }
    }
    (made, gone)
}

/// Minutes of the day `who` last lived by household that their blocks show at what `at` picks out.
fn minutes_at(sim: &Sim, who: PermanentId, at: impl Fn(usize) -> bool) -> usize {
    let midnight = sim.now();
    (0..MINUTES_PER_DAY)
        .filter_map(|m| sim.people().day_block(who, midnight.plus_minutes(m)))
        .filter(|b| at(usize::from(b.def)))
        .count()
}

/// The most minutes together that `who` was at work `def` in the day they last lived by household.
fn longest_at(sim: &Sim, who: PermanentId, def: usize) -> usize {
    let midnight = sim.now();
    let (mut most, mut run) = (0, 0);
    for m in 0..MINUTES_PER_DAY {
        let block = sim.people().day_block(who, midnight.plus_minutes(m));
        let at_it = block.is_some_and(|b| usize::from(b.def) == def);
        run = if at_it { run + 1 } else { 0 };
        most = most.max(run);
    }
    most
}

/// Someone who keeps two days of bread and holds one wants one day's worth, and as much more as they
/// eat meanwhile. Whichever way their days are lived, that is what they make and no more, with flour
/// for months at hand.
#[test]
fn who_wants_a_days_worth_makes_a_days_worth_in_both_kinds_of_day() {
    for resolved in [false, true] {
        let (mut sim, home, who) = alone(resolved, 1.0, None);
        let household_params = &sim.rules().people.household;
        let day_kcal = household_params.daily_kcal_per_person;
        let wanted = (household_params.ready_food_days - 1.0) * day_kcal;
        let (made_before, gone_before) = made_and_gone(&sim, home);
        for day in 1..=4 {
            sim.advance_to_midnight().expect("advances");
            assert_eq!(household(&sim, home).members, vec![who], "alone still");
            let (made, gone) = made_and_gone(&sim, home);
            let (made, gone) = (made - made_before, gone - gone_before);
            assert!(
                made <= wanted + gone + A_MINUTES_BREAD_KCAL,
                "by household {resolved}, day {day}: {made:.0} kcal made, where {wanted:.0} were \
                 wanted and {gone:.0} have gone since"
            );
        }
        let (made, _) = made_and_gone(&sim, home);
        assert!(
            made - made_before > 0.5 * day_kcal,
            "by household {resolved}: {:.0} kcal made in four days",
            made - made_before
        );
    }
}

/// Where a session is too short to make all that is wanted, another follows it at once: the want is
/// a ceiling, not one session.
#[test]
fn a_session_that_is_not_enough_is_repeated() {
    let longest = 20;
    let (mut sim, home, who) = alone(true, 1.0, Some(longest));
    let bake = baking(&sim);
    let day_kcal = sim.rules().people.household.daily_kcal_per_person;
    let target = sim.rules().people.household.ready_food_days * day_kcal;
    let (made_before, gone_before) = made_and_gone(&sim, home);
    let mut most = 0;
    for day in 1..=4 {
        sim.advance_to_midnight().expect("advances");
        most = most.max(longest_at(&sim, who, bake));
        let (made, gone) = made_and_gone(&sim, home);
        let (made, gone) = (made - made_before, gone - gone_before);
        assert!(
            made <= target + gone + A_MINUTES_BREAD_KCAL,
            "day {day}: {made:.0} kcal made of {target:.0} wanted, {gone:.0} gone"
        );
    }
    assert!(
        most > longest as usize,
        "at most {most} minutes together at baking, in sessions of {longest}"
    );
}

/// The time baking leaves once there is enough is other work's and company's: on a day with baking
/// in it, no more of it is baked away than the bread they keep takes at half a practised hand's
/// pace, and most of what they are up for goes to something else.
#[test]
fn the_time_left_goes_to_other_work() {
    let (mut sim, home, who) = alone(true, 1.0, Some(20));
    let bake = baking(&sim);
    let catalog = sim.rules().catalog.clone();
    let recipe = &catalog.recipes[catalog.activities[bake].recipe.expect("a recipe")];
    let bread = good(&sim, "core:good/bread");
    let household_params = &sim.rules().people.household;
    let kept = household_params.ready_food_days * household_params.daily_kcal_per_person
        / catalog.goods[bread].kcal_per_kg;
    let most = kept / recipe.outputs[0].1 * recipe.unit_h * 60.0 / 0.5;
    // Asleep, at meals or idle at home, or baking.
    let not_else = |def: usize| {
        let behavior = catalog.activities[def].behavior;
        def == bake || matches!(behavior, Behavior::Sleep | Behavior::Eat | Behavior::Rest)
    };
    let mut days = 0;
    for day in 1..=6 {
        let before = household(&sim, home).flows.get(Flow::Made, bread);
        sim.advance_to_midnight().expect("advances");
        let baked = household(&sim, home).flows.get(Flow::Made, bread) - before;
        if baked <= 0.0 {
            continue;
        }
        days += 1;
        let at_it = minutes_at(&sim, who, |def| def == bake);
        assert!(
            at_it as f64 <= most,
            "day {day}: {at_it} minutes at baking {baked:.2} kg, where {most:.0} are ample"
        );
        let else_at = minutes_at(&sim, who, |def| !not_else(def));
        assert!(
            else_at > 4 * at_it,
            "day {day}: {else_at} minutes at anything else, and {at_it} at baking"
        );
    }
    assert!(days > 0, "nothing was baked in six days");
}
