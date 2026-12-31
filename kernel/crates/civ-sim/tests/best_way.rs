//! The best way a household can work (slice B03; `docs/briefs/breadth-first.md` §5): of two ways
//! of making a thing the one that costs it least of its own hours, a tool wanted only when it
//! pays, and what a store is made of made as a tool's materials are.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::history::Reason;
use civ_agents::market::Market;
use civ_agents::params::GoodUse;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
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

fn world() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Ways".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [5; 16],
    )
    .expect("generates")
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

fn activity(id: &str) -> u16 {
    let id = format!("core:activity/{id}");
    let all = &content().catalog.activities;
    all.iter().position(|a| a.id == id).expect("an activity") as u16
}

/// The largest household and its grown members.
fn a_household(sim: &Sim) -> (PermanentId, Vec<PermanentId>) {
    let now = sim.now();
    let hh = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .max_by_key(|x| (x.members.len(), std::cmp::Reverse(x.id)))
        .expect("a household");
    let grown = hh
        .members
        .iter()
        .copied()
        .filter(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 18.0)
        })
        .collect();
    (hh.id, grown)
}

/// Sets what household `h` holds of each good named.
fn set(sim: &mut Sim, h: PermanentId, kg: &[(&str, f64)]) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let goods = &content().catalog.goods;
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = civ_agents::population::stores_now(x, now, &params, goods);
            x.stores.resize(goods.len(), 0.0);
            x.stores_at = now;
            for &(id, v) in kg {
                x.stores[good(id)] = v;
            }
        }
    }
}

fn teach(sim: &mut Sim, who: &[PermanentId], techniques: &[&str]) {
    for &p in who {
        for t in techniques {
            sim.introduce_technique(p, &format!("core:technique/{t}"), false)
                .expect("introduced");
        }
    }
}

/// Clay showing near the hearth, which the settlement knows, so what is made of it has a figure.
fn known_clay(sim: &mut Sim, finder: PermanentId) {
    known_body(sim, finder, "core:good/clay");
}

/// A body of `good` showing near the hearth, which the settlement knows.
fn known_body(sim: &mut Sim, finder: PermanentId, good: &str) {
    let (settlement, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.hearth_m)
    };
    let deposit = [(60.0, 0.0), (-60.0, 0.0), (0.0, 60.0), (0.0, -60.0)]
        .iter()
        .find_map(|&(dx, dy)| {
            sim.place_deposit((hearth.0 + dx, hearth.1 + dy), good, 12.0, true)
                .ok()
        })
        .expect("dry land by the hearth");
    let at = sim.now();
    sim.people_mut_for_tests()
        .deposits_known
        .push(civ_agents::population::DepositKnown {
            settlement,
            deposit,
            finder,
            at,
        });
}

/// Two days of household `h` with nothing to eat but `flour` kilograms of flour, set again each
/// hour, wood to bake with and a whole oven: the bakings begun at the hearth while nobody was at
/// the oven, and those begun in the oven.
fn bakings(sim: &mut Sim, h: PermanentId, flour: f64) -> (usize, usize) {
    let (hearth, oven) = (activity("bake_bread"), activity("bake_bread_oven"));
    let mut held: Vec<(&str, f64)> = content()
        .catalog
        .goods
        .iter()
        .filter(|d| d.purpose == GoodUse::Food)
        .filter_map(|d| Some((d.id.strip_prefix("core:good/")?, 0.0)))
        .collect();
    held.extend([("flour", flour), ("firewood", 800.0), ("oven", 1.0)]);
    let mut before: Vec<(PermanentId, u16)> = Vec::new();
    let mut begun = (0, 0);
    for minute in (0..2 * DAY).step_by(5) {
        if minute % 60 == 0 {
            set(sim, h, &held);
        }
        sim.advance_minutes(5).expect("advances");
        let now: Vec<(PermanentId, u16)> = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| p.household == h && (p.act.def == hearth || p.act.def == oven))
            .map(|(_, p)| (p.id, p.act.def))
            .collect();
        let busy = now.iter().chain(&before).any(|x| x.1 == oven);
        for x in now.iter().filter(|x| !before.contains(x)) {
            if x.1 == oven {
                begun.1 += 1;
            } else if !busy {
                begun.0 += 1;
            }
        }
        before = now;
    }
    begun
}

#[test]
fn bread_is_baked_by_the_batch_in_the_oven_and_by_the_loaf_at_the_hearth() {
    // Flour for days: the oven's firing, spread over the batch, costs less than the hearth's
    // wood and hours a loaf, and nobody bakes at the hearth while the oven is free.
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    known_clay(&mut sim, grown[0]);
    let (hearth, oven) = bakings(&mut sim, h, 40.0);
    assert!(
        hearth == 0 && oven > 0,
        "the batch: {hearth} at the hearth, {oven} in the oven"
    );
    // Two kilograms: the firing alone is more than the hearth's wood and longer work.
    let mut sim = world();
    known_clay(&mut sim, grown[0]);
    let (hearth, oven) = bakings(&mut sim, h, 2.0);
    assert!(
        hearth > 0 && oven == 0,
        "the loaf: {hearth} at the hearth, {oven} in the oven"
    );
}

#[test]
fn a_household_resolved_day_bakes_by_the_same_rule() {
    // The day lived at its midnight (ADR-0032 §2) weighs the ways as a Detailed one does: flour
    // for days goes to the oven, which wears, and two kilograms to the hearth.
    use civ_agents::person::Flow;
    let day_of = |flour: f64| {
        let mut sim = world();
        sim.advance_minutes(DAY).expect("advances");
        let (h, grown) = a_household(&sim);
        known_clay(&mut sim, grown[0]);
        let settlement = sim.land().settlements[0].id;
        sim.set_household_resolved([settlement]);
        sim.advance_to_midnight().expect("advances");
        let read = |sim: &Sim| {
            let x = sim.people().household(h).expect("household");
            (
                x.flows.get(Flow::Made, good("bread")),
                x.flows.get(Flow::Worn, good("oven")),
            )
        };
        let mut held: Vec<(&str, f64)> = content()
            .catalog
            .goods
            .iter()
            .filter(|d| d.purpose == GoodUse::Food)
            .filter_map(|d| Some((d.id.strip_prefix("core:good/")?, 0.0)))
            .collect();
        // Half a day's bread is in the house: with nothing there one of them goes hunting, and on the
        // meat brought home the others want no bread of their own that day.
        let goods = &content().catalog.goods;
        let day_kcal = sim.rules().people.household.daily_kcal_per_person;
        let of_them = sim.people().household(h).expect("household").members.len() as f64;
        let bread = 0.5 * of_them * day_kcal / goods[good("bread")].kcal_per_kg;
        held.extend([
            ("bread", bread),
            ("flour", flour),
            ("firewood", 800.0),
            ("oven", 1.0),
        ]);
        set(&mut sim, h, &held);
        // Their neighbours have ten days of ready food and so none to sell: a household that bought
        // what it eats would want no bread of its own that day (ADR-0032 §2, amended 2026-12-31).
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            let mut left = 10.0 * day_kcal * x.members.len() as f64;
            for (kg, d) in x.stores.iter_mut().zip(goods) {
                if d.edible() && !d.kept_back() {
                    *kg = kg.min(left / d.kcal_per_kg);
                    left -= *kg * d.kcal_per_kg;
                }
            }
        }
        let handed = |sim: &Sim| -> f64 {
            let x = sim.people().household(h).expect("household");
            let edible = goods.iter().enumerate().filter(|(_, d)| d.edible());
            edible.map(|(g, _)| x.flows.get(Flow::Received, g)).sum()
        };
        let (before, given) = (read(&sim), handed(&sim));
        sim.advance_to_midnight().expect("advances");
        assert!(
            sim.people().household_resolved().contains(&settlement),
            "lived by households"
        );
        assert_eq!(handed(&sim), given, "food came from another household");
        let after = read(&sim);
        (after.0 - before.0, after.1 - before.1)
    };
    let (bread, worn) = day_of(40.0);
    assert!(bread > 0.0 && worn > 0.0, "{bread} kg, {worn} worn");
    let (bread, worn) = day_of(2.0);
    assert!(bread > 0.0 && worn == 0.0, "{bread} kg, {worn} worn");
}

#[test]
fn a_batch_whose_days_are_past_is_opened_though_another_way_costs_less() {
    // Loaves left a day at the hearth, their work and flour already spent: they are taken out,
    // though the oven is the cheaper way to bake the flour still at hand. One of the household
    // alone can bake, so the oven stands free whenever they choose.
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    known_clay(&mut sim, grown[0]);
    let hearth = recipe("bake_bread");
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .recipes[hearth]
        .elapsed_days = 1.0;
    let baking = ["hearth_baking", "oven_baking"].map(|t| {
        let id = format!("core:technique/{t}");
        content().catalog.technique_index(&id).expect("baking") as u16
    });
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.household == h && p.id != grown[0] {
            p.knows.retain(|k| !baking.contains(&k.technique));
        }
    }
    let ends_day = sim.now().day_index() - 1;
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.batches.push(civ_agents::person::Batch {
                recipe: hearth,
                units: 6.0,
                quality: 1.0,
                ends_day,
            });
        }
    }
    bakings(&mut sim, h, 40.0);
    let x = sim.people().household(h).expect("household");
    assert!(
        x.batches.iter().all(|b| b.ends_day > ends_day),
        "its finished batch stands unopened: {:?}",
        x.batches
    );
}

#[test]
fn a_tool_it_can_do_without_is_wanted_only_when_it_saves_more_than_it_costs() {
    // How many ovens a household wants that knows how to build one in `hours`, alone or whole.
    let wanted = |hours: f64, held: f64, hearth: bool, alone: bool| {
        let mut sim = world();
        let (h, grown) = a_household(&sim);
        known_clay(&mut sim, grown[0]);
        if alone {
            let members = sim
                .people()
                .household(h)
                .expect("household")
                .members
                .clone();
            for m in members.into_iter().filter(|&m| m != grown[0]) {
                sim.die_for_tests(m);
            }
        }
        sim.rules_mut_for_tests()
            .expect("rules of its own")
            .catalog
            .recipes[recipe("build_oven")]
        .unit_h = hours;
        set(&mut sim, h, &[("oven", held)]);
        if !hearth {
            let baking = content()
                .catalog
                .technique_index("core:technique/hearth_baking")
                .expect("baking") as u16;
            for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
                p.knows.retain(|k| k.technique != baking);
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.tools_wanted_for_tests(ctx, h))[good("oven")]
    };
    // As authored it saves a family its cost many times over in its life.
    assert_eq!(wanted(25.0, 0.0, true, false), 1.0);
    // Someone alone never bakes a batch that pays the firing.
    assert_eq!(wanted(25.0, 0.0, true, true), 0.0);
    // At a hundred times the hours it would save nobody its cost.
    assert_eq!(wanted(2_500.0, 0.0, true, false), 0.0);
    // It is wanted at any cost where nothing else at hand bakes, and one begun is finished.
    assert_eq!(wanted(2_500.0, 0.0, false, false), 1.0);
    assert_eq!(wanted(2_500.0, 0.4, true, false), 1.0);
}

#[test]
fn bar_iron_is_forged_by_the_way_at_hand_not_the_first_in_the_catalogue() {
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    teach(
        &mut sim,
        &grown,
        &[
            "charcoal_burning",
            "bloomery",
            "forging",
            "water_hammer",
            "blast_furnace",
        ],
    );
    set(
        &mut sim,
        h,
        &[
            ("iron_bloom", 20.0),
            ("charcoal", 400.0),
            ("water_wheel", 0.0),
            ("tilt_hammer", 0.0),
        ],
    );
    // Fining pig iron comes first in the catalogue and wants a wheel, a hammer and a crew: with
    // none of them at home, bar is forged by hand.
    assert!(recipe("fine_pig_iron") < recipe("forge_bar"));
    let way = sim.with_ctx_for_tests(|pop, ctx| pop.material_way_for_tests(ctx, h, good("iron")));
    assert_eq!(way.as_deref(), Some("core:recipe/forge_bar"));
}

#[test]
fn a_workshop_hires_for_the_way_that_costs_its_owners_least() {
    // The recipe a workshop with a quern and a rotary quern hires for to make flour, by the hours
    // the rotary quern takes a kilogram.
    let hires = |rotary_h: f64, rotary: f64| {
        let mut sim = world();
        sim.advance_minutes(DAY).expect("advances");
        let (h, grown) = a_household(&sim);
        teach(&mut sim, &grown, &["rotary_quern"]);
        sim.rules_mut_for_tests()
            .expect("rules of its own")
            .catalog
            .recipes[recipe("grind_grain_rotary")]
        .unit_h = rotary_h;
        set(
            &mut sim,
            h,
            &[
                ("grain", 5_000.0),
                ("quern", 1.0),
                ("rotary_quern", rotary),
                ("flour", 0.0),
            ],
        );
        let flour = good("flour");
        let firm = sim
            .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, h, grown[0], flour))
            .expect("a workshop");
        let day = sim.now().day_index();
        let settlement = sim
            .people()
            .household(h)
            .and_then(|x| x.settlement)
            .expect("settled");
        let n = content().catalog.goods.len();
        let pop = sim.people_mut_for_tests();
        if !pop.markets.iter().any(|m| m.settlement == settlement) {
            pop.markets.push(Market::new(settlement, n, day));
        }
        let m = pop
            .markets
            .iter_mut()
            .find(|m| m.settlement == settlement)
            .expect("a market");
        m.record_unmet(flour, 60.0, 600.0);
        let wage = sim
            .with_ctx_for_tests(|pop, ctx| pop.plan_wage_for_tests(ctx, firm, flour))
            .expect("it hires");
        content().catalog.activities[usize::from(wage.activity)]
            .id
            .clone()
    };
    let (saddle, turned) = (
        "core:activity/grind_grain",
        "core:activity/grind_grain_rotary",
    );
    assert_eq!(hires(0.25, 1.0), turned, "half the hours a kilogram");
    assert_eq!(hires(5.0, 1.0), saddle, "dearer, it is left");
    assert_eq!(hires(0.25, 0.0), saddle, "nor is it hired for without one");
}

#[test]
fn a_store_of_something_made_is_finished_and_what_it_is_made_of_is_made_first() {
    let mut sim = world();
    // A store built of what is itself made: a pot's clay comes as moulded brick, which nobody
    // brings home and only its making gives.
    let brick = good("mud_brick");
    let pot = good("pot");
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .recipes[recipe("make_pots")]
    .inputs = vec![(brick, 2.0), (good("firewood"), 2.0)];
    sim.advance_minutes(DAY).expect("advances");
    let (h, grown) = a_household(&sim);
    known_clay(&mut sim, grown[0]);
    let moulding = activity("mould_mud_brick");
    let mut moulded = false;
    let mut stands = false;
    let mut whys: Vec<Vec<Reason>> = Vec::new();
    for _ in 0..60 {
        // Fed, warm and under a roof, its grain on the floor, with clay at home.
        set(
            &mut sim,
            h,
            &[
                ("grain", 900.0),
                ("firewood", 900.0),
                ("clay", 200.0),
                ("bread", 40.0),
            ],
        );
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == h {
                x.sheltered = true;
                x.keeping.roofed_kg = 2_000.0;
            }
        }
        sim.advance_minutes(DAY).expect("advances");
        for &m in &grown {
            let receipts = sim.people().person(m).map(|p| &p.receipts);
            whys.extend(
                receipts
                    .into_iter()
                    .flatten()
                    .filter(|r| r.chosen.def == moulding)
                    .map(|r| r.chosen.terms.iter().map(|t| t.reason).collect()),
            );
        }
        let x = sim.people().household(h).expect("household");
        moulded |= x.flows.get(civ_agents::person::Flow::Made, brick) > 0.0;
        if x.flows.get(civ_agents::person::Flow::Made, pot) > 0.0 {
            stands = true;
            break;
        }
    }
    // The brick is weighed as the pot is, by the food the pot would keep, not as a tool's
    // material.
    assert!(!whys.is_empty(), "somebody chose to mould");
    assert!(
        whys.iter()
            .all(|w| w.contains(&Reason::Spoiling) && !w.contains(&Reason::Tools)),
        "why the brick was moulded: {whys:?}"
    );
    let x = sim.people().household(h).expect("household");
    assert!(
        moulded,
        "its brick was moulded: {:.1} held",
        x.stores[brick]
    );
    assert!(
        stands,
        "and its pot made: {:.1} brick held",
        x.stores[brick]
    );
    assert!(x.flows.get(civ_agents::person::Flow::Used, brick) > 0.0);
}

#[test]
fn coke_a_home_retort_would_only_leave_over_does_not_stop_its_coking() {
    // Gas making leaves coke over and costs fewer hours a kilogram of it, but nobody at home
    // wants the gas, so it is never offered: a household with a retort and a use for coke cokes
    // its coal, and is not told that a better way is at hand.
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    let coke = good("coke");
    known_body(&mut sim, grown[0], "core:good/coal");
    let (coal, retort) = (("coal", 2_000.0), ("gas_retort", 1.0));
    teach(
        &mut sim,
        &grown,
        &["charcoal_burning", "coal_burning", "coking", "gas_making"],
    );
    let sickle = recipe("make_sickle");
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .recipes[sickle]
        .inputs
        .push((coke, 60.0));
    set(&mut sim, h, &[coal, retort, ("sickle", 0.0)]);
    let way = sim.with_ctx_for_tests(|pop, ctx| pop.material_way_for_tests(ctx, h, coke));
    assert_eq!(way.as_deref(), Some("core:recipe/coke_coal"));
    let made = |sim: &Sim| {
        let x = sim.people().household(h).expect("household");
        x.flows.get(civ_agents::person::Flow::Made, coke)
    };
    for _ in 0..25 {
        set(
            &mut sim,
            h,
            &[coal, retort, ("grain", 900.0), ("bread", 40.0)],
        );
        sim.advance_minutes(DAY).expect("advances");
        if made(&sim) > 0.0 {
            return;
        }
    }
    panic!("no coke in twenty-five days beside a retort");
}
