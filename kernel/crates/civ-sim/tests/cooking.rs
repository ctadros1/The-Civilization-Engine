//! Cooking fuel apart from the fire kept in (ADR-0033 §1, amended 2026-12-16;
//! `docs/briefs/cooking-fuel.md` §6): a household's hearth is one stock of fuel put to two uses,
//! the fire kept in (the daily burn as built) and the dishes (`cook_wood_kg`, research 08-24's
//! wood for a fire lit for the dish). Where the wood of its next day of meals (its reserve) is less
//! than a day's burning, the fire kept in burns only the fuel beyond the reserve; at the reserve,
//! the fire is lit for meals and each dish takes its own wood, once.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::params::GoodUse;
use civ_agents::person::Flow;
use civ_agents::population;
use civ_content::ContentRegistry;
use civ_core::{PermanentId, SimTime};
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};

const PRESET: &str = "core:worldgen/river_valley";
const HOUR: i64 = 60;
const DAY: i64 = 24 * HOUR;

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

fn new_world() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Hearths".to_owned(),
            seed: 3,
            preset_id: PRESET.to_owned(),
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
    .expect("world")
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect(id)
}

/// One person of `age` alone in the largest household of a new world in its first March (a
/// day's burning 1.3 kg), holding only `food` (good id, kilograms) to eat and `wood` kilograms of
/// firewood, fed to the minute. Gives the world, the household and the person.
fn hearth(food: &[(&str, f64)], wood: f64, age: f64) -> (Sim, PermanentId, PermanentId) {
    let mut sim = new_world();
    let now = sim.now();
    assert_eq!(now.date().month, 3, "March");
    let (hh, members) = sim
        .people()
        .households
        .iter()
        .max_by_key(|(_, h)| (h.members.len(), std::cmp::Reverse(h.id)))
        .map(|(_, h)| (h.id, h.members.clone()))
        .expect("a household");
    let who = members[0];
    for &m in &members[1..] {
        sim.die_for_tests(m);
    }
    let goods = sim.rules().catalog.goods.clone();
    let food: Vec<(usize, f64)> = food.iter().map(|&(id, kg)| (good(&sim, id), kg)).collect();
    let firewood = good(&sim, "core:good/firewood");
    let params = sim.rules().people.clone();
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == who) {
        p.born = SimTime::from_minutes(now.minutes() - (age * 365.0 * DAY as f64) as i64);
        p.energy_kcal = 0.0;
        p.needs_at = now;
    }
    for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id == hh) {
        assert_eq!(x.members, vec![who], "alone");
        x.stores = population::stores_now(x, now, &params, &goods);
        x.stores_at = now;
        for (g, d) in goods.iter().enumerate() {
            if matches!(d.purpose, GoodUse::Food | GoodUse::Fuel) {
                x.stores[g] = 0.0;
            }
        }
        for &(g, kg) in &food {
            x.stores[g] = kg;
        }
        x.stores[firewood] = wood;
        x.fuel_credit_kg = 0.0;
    }
    (sim, hh, who)
}

/// The wood of a day of a person's meals from `stores`, eaten in the short order and priced at
/// each dish's `cook_wood_kg`, reckoned here from the content and the lean meal as built.
fn day_of_dishes(sim: &Sim, stores: &[f64]) -> f64 {
    let goods = &sim.rules().catalog.goods;
    let mut after = stores.to_vec();
    let kcal = sim.rules().people.household.daily_kcal_per_person;
    population::eat_from_by(&mut after, goods, kcal, false, true);
    stores
        .iter()
        .zip(&after)
        .zip(goods)
        .map(|((b, a), g)| (b - a).max(0.0) * g.cook_wood_kg)
        .sum()
}

fn at(sim: &Sim, minutes: i64) -> SimTime {
    SimTime::from_minutes(sim.now().minutes() + minutes)
}

/// The household's stores at `t` by its hearth.
fn stores_at(sim: &Sim, hh: PermanentId, t: SimTime) -> Vec<f64> {
    let x = sim.people().household(hh).expect("household");
    population::stores_now(x, t, &sim.rules().people, &sim.rules().catalog.goods)
}

/// The household's stores at `t` by the fire kept in to the last stick, as before the rule.
fn stores_kept_in(sim: &Sim, hh: PermanentId, t: SimTime) -> Vec<f64> {
    let x = sim.people().household(hh).expect("household");
    let params = sim.rules().people.clone();
    let members = x.members.len();
    x.stores_at_time(t, &sim.rules().catalog.goods, &|d| {
        population::fuel_per_day(&params, members, d)
    })
}

fn held(sim: &Sim, hh: PermanentId, g: usize) -> f64 {
    sim.people().household(hh).expect("household").stores[g]
}

/// Scene 3 (and 7, counted once): one adult in March holds only groats and half a kilogram of
/// wood. Her reserve, a day of groats at 1.4 kg of wood a kilogram, is 0.88 kg, under a day's
/// burning of 1.3. So her fire is lit only for meals: no wood burns between them, each meal of
/// groats takes 1.4 kg of wood a kilogram eaten, her wood is never taken for warmth below the
/// reserve, and its half kilogram cooks more groats than the fire kept in would have lasted for
/// (0.38 of a day of meals: with the fire kept in, it is gone in nine hours and a quarter).
#[test]
fn a_hearth_down_to_the_wood_of_its_meals_is_lit_only_for_them() {
    let (mut sim, hh, who) = hearth(&[("core:good/groats", 3.0)], 0.5, 38.0);
    let params = sim.rules().people.clone();
    let (groats, wood) = (
        good(&sim, "core:good/groats"),
        good(&sim, "core:good/firewood"),
    );
    let burn = population::fuel_per_day(&params, 1, sim.now().day_index());
    assert!(
        (burn - 1.3).abs() < 1e-12,
        "a day's burning in March: {burn}"
    );
    let stores = sim
        .people()
        .household(hh)
        .expect("household")
        .stores
        .clone();
    let reserve = day_of_dishes(&sim, &stores);
    assert!(
        (reserve - 2100.0 / 3340.0 * 1.4).abs() < 1e-9 && reserve < burn && 0.5 < reserve,
        "her reserve is a day of groats' wood, under a day's burning: {reserve}"
    );
    // The fire kept in, as before, would leave nothing by the tenth hour.
    assert_eq!(stores_kept_in(&sim, hh, at(&sim, 10 * HOUR))[wood], 0.0);
    // No wood burns between meals.
    for t in [HOUR, 5 * HOUR, DAY, 3 * DAY] {
        assert_eq!(
            stores_at(&sim, hh, at(&sim, t))[wood],
            0.5,
            "no wood burned by minute {t}"
        );
    }
    let ash_before = sim.people().household(hh).expect("household").midden.ash_kg;
    let lit_before = sim.people().hearths_lit;
    // Each meal of groats takes 1.4 kg of wood a kilogram eaten, until the wood is gone.
    let (mut eaten_kg, mut meals) = (0.0, 0);
    while held(&sim, hh, wood) > 0.0 {
        assert!(meals < 20, "the wood lasts no more than its meals");
        let (g0, w0) = (held(&sim, hh, groats), held(&sim, hh, wood));
        sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
        let (g1, w1) = (held(&sim, hh, groats), held(&sim, hh, wood));
        assert!(g1 < g0, "meal {meals}: she ate groats");
        assert!(
            ((w0 - w1) - 1.4 * (g0 - g1)).abs() < 1e-12,
            "meal {meals}: {} kg of wood for {} kg of groats",
            w0 - w1,
            g0 - g1
        );
        let x = sim.people().household(hh).expect("household");
        assert_eq!(
            x.fuel_credit_kg, 0.0,
            "no credit accrues by a fire lit for meals"
        );
        eaten_kg += g0 - g1;
        meals += 1;
    }
    assert!(meals >= 2, "{meals} meals by her fire lit for them");
    assert!(
        (eaten_kg - 0.5 / 1.4).abs() < 1e-9,
        "the half kilogram cooked {eaten_kg} kg of groats"
    );
    let kept_in = 0.5 / burn * params.household.daily_kcal_per_person;
    assert!(
        eaten_kg * 3340.0 > kept_in,
        "{} kcal cooked against the {kept_in} kcal of meals the fire kept in lasts for",
        eaten_kg * 3340.0
    );
    // With no fuel, food eaten cooked cannot be eaten.
    let g0 = held(&sim, hh, groats);
    sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    assert_eq!(held(&sim, hh, groats), g0, "no groats eaten without a fire");
    // Counted once: the wood that left the stores is what was burned, all of it at meals, and its
    // ash is on the heap.
    let x = sim.people().household(hh).expect("household");
    assert!((x.flows.get(Flow::Burned, wood) - 0.5).abs() < 1e-12);
    assert!((x.midden.ash_kg - ash_before - 0.5 * 0.005).abs() < 1e-12);
    let lit = sim.people().hearths_lit;
    assert_eq!(lit.meals - lit_before.meals, meals);
    assert!((lit.dish_wood_kg - lit_before.dish_wood_kg - 0.5).abs() < 1e-12);
    assert!((lit.kcal - lit_before.kcal - eaten_kg * 3340.0).abs() < 1e-6);
}

/// Scene 6 (and 7, counted once): the scene above's household, after a meal by its fire lit for
/// it, gathers 5 kg. Its fire is kept in again, at the full rate, from the wood beyond the
/// reserve, and the reserve is not burned for warmth: ten days on, it holds the wood of its next
/// day of meals, where the fire kept in to the last stick would have left nothing. Every kilogram
/// that left the stores was burned once, at a meal or by the fire kept in.
#[test]
fn above_the_wood_of_its_meals_the_fire_is_kept_in_from_the_wood_beyond_it() {
    let (mut sim, hh, who) = hearth(&[("core:good/groats", 3.0)], 0.5, 38.0);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let (groats, wood) = (
        good(&sim, "core:good/groats"),
        good(&sim, "core:good/firewood"),
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    let meal_wood = 0.5 - held(&sim, hh, wood);
    assert!(meal_wood > 0.0, "the meal took its wood");
    let start = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[wood] += 5.0;
            x.flows.add(Flow::Got, wood, 5.0);
        }
    }
    let held0 = held(&sim, hh, wood);
    let burn = population::fuel_per_day(&params, 1, start.day_index());
    // Kept in at the full rate, as before, while it holds more than its reserve.
    let six = at(&sim, 6 * HOUR);
    assert_eq!(
        stores_at(&sim, hh, six)[wood].to_bits(),
        stores_kept_in(&sim, hh, six)[wood].to_bits(),
        "the fire kept in as before"
    );
    assert!((stores_at(&sim, hh, six)[wood] - (held0 - burn / 4.0)).abs() < 1e-12);
    // Down to its reserve, and no further.
    for days in [5, 10, 20] {
        let t = at(&sim, days * DAY);
        let s = stores_at(&sim, hh, t);
        let reserve = day_of_dishes(&sim, &s);
        assert!(
            reserve > 0.5 && s[groats] > 2.0,
            "groats kept for its meals"
        );
        assert!(
            (s[wood] - reserve).abs() < 1e-9,
            "day {days}: {} kg held, its reserve {reserve}",
            s[wood]
        );
        assert_eq!(
            stores_kept_in(&sim, hh, t)[wood],
            0.0,
            "kept in to the last stick"
        );
    }
    // Counted once, settled in pieces: what left the stores is what burned, its ash on the heap.
    let mut x = sim.people().household(hh).expect("household").clone();
    let ash0 = x.midden.ash_kg;
    for m in [3 * HOUR, 7 * HOUR, DAY + 5, 3 * DAY, 10 * DAY] {
        x.settle_stores(
            SimTime::from_minutes(start.minutes() + m),
            &goods,
            &population::home_hearth(&params, 1),
        );
    }
    let left = held0 - x.stores[wood];
    assert!((x.flows.get(Flow::Burned, wood) - (meal_wood + left)).abs() < 1e-12);
    assert!((x.midden.ash_kg - ash0 - left * 0.005).abs() < 1e-12);
    assert!((x.stores[wood] - day_of_dishes(&sim, &x.stores)).abs() < 1e-9);
    assert_eq!(x.fuel_credit_kg, 0.0);
}

/// Scene 4: where a day of the household's dishes takes a day's burning or more (fish in March:
/// 2.1 kg of wood a person-day against 1.3), keeping the fire in is the cheaper way to cook, and it
/// is kept in to the last stick: the burn and the meal are as before, to the bit.
#[test]
fn where_a_day_of_dishes_takes_more_than_the_fire_it_is_kept_in_to_the_last_stick() {
    let (mut sim, hh, who) = hearth(&[("core:good/fish", 6.0)], 0.5, 38.0);
    let (fish, wood) = (
        good(&sim, "core:good/fish"),
        good(&sim, "core:good/firewood"),
    );
    let stores = sim
        .people()
        .household(hh)
        .expect("household")
        .stores
        .clone();
    let reserve = day_of_dishes(&sim, &stores);
    assert!(
        (reserve - 2.1).abs() < 1e-9,
        "a day of fish takes 2.1 kg of wood: {reserve}"
    );
    for t in [HOUR, 5 * HOUR, 7 * HOUR, DAY] {
        let (a, b) = (
            stores_at(&sim, hh, at(&sim, t)),
            stores_kept_in(&sim, hh, at(&sim, t)),
        );
        assert!(
            a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()),
            "minute {t}: as before"
        );
    }
    let lit = sim.people().hearths_lit;
    sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    assert!(held(&sim, hh, fish) < 6.0, "she ate her fish");
    assert_eq!(
        held(&sim, hh, wood),
        0.5,
        "the meal is inside the fire kept in"
    );
    assert_eq!(sim.people().hearths_lit, lit, "no fire lit for a meal");
}

/// Scene 5: a household with provisions and bread, nothing that waits on a fire, has no reserve,
/// and its hearth burns as before to the last stick.
#[test]
fn with_nothing_waiting_on_a_fire_the_hearth_burns_to_the_last_stick() {
    let (mut sim, hh, who) = hearth(
        &[("core:good/provisions", 3.0), ("core:good/bread", 2.0)],
        0.5,
        38.0,
    );
    let wood = good(&sim, "core:good/firewood");
    let stores = sim
        .people()
        .household(hh)
        .expect("household")
        .stores
        .clone();
    assert_eq!(day_of_dishes(&sim, &stores), 0.0);
    for t in [HOUR, 7 * HOUR, 8 * HOUR, 3 * DAY] {
        let (a, b) = (
            stores_at(&sim, hh, at(&sim, t)),
            stores_kept_in(&sim, hh, at(&sim, t)),
        );
        assert!(
            a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()),
            "minute {t}: as before"
        );
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    assert_eq!(held(&sim, hh, wood), 0.5, "nothing eaten took wood");
}

/// Scene 2's edge, from the other side: holding more than its reserve and less than a day's
/// burning (groats, 1.2 kg against 0.88 and 1.3), the household eats as built on 2026-11-20 (no
/// fire lit for the meal) and its fire is kept in at the full rate until it is down to its reserve.
#[test]
fn between_its_reserve_and_a_day_the_fire_is_kept_in_down_to_the_reserve() {
    let (mut sim, hh, who) = hearth(&[("core:good/groats", 3.0)], 1.2, 38.0);
    let wood = good(&sim, "core:good/firewood");
    let lit = sim.people().hearths_lit;
    sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    assert_eq!(
        held(&sim, hh, wood),
        1.2,
        "the meal is inside the fire kept in"
    );
    assert_eq!(sim.people().hearths_lit, lit, "no fire lit for a meal");
    let two = at(&sim, 2 * HOUR);
    assert_eq!(
        stores_at(&sim, hh, two)[wood].to_bits(),
        stores_kept_in(&sim, hh, two)[wood].to_bits(),
        "kept in at the full rate"
    );
    let day = at(&sim, DAY);
    let s = stores_at(&sim, hh, day);
    assert!(
        s[wood] > 0.8 && (s[wood] - day_of_dishes(&sim, &s)).abs() < 1e-9,
        "{} kg left, its reserve",
        s[wood]
    );
    assert_eq!(
        stores_kept_in(&sim, hh, day)[wood],
        0.0,
        "kept in to the last stick"
    );
}

/// Scene 8: a household whose fire is lit for meals is saved and loaded as it was (nothing new is
/// kept: the hearth's state is read from its stores, members and the catalogue). After the load
/// its stores, its meal and its hearth's next days are the same as the world never saved, and a
/// save of the loaded world is the save, section for section.
#[test]
fn a_hearth_lit_for_meals_saves_and_loads_as_it_was() {
    let (mut sim, hh, who) = hearth(&[("core:good/groats", 3.0)], 0.5, 38.0);
    let wood = good(&sim, "core:good/firewood");
    sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    assert!(held(&sim, hh, wood) < 0.5, "lit for its first meal");
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "lit").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let bits = |s: &[f64]| s.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let stores = |sim: &Sim| {
        sim.people()
            .household(hh)
            .expect("household")
            .stores
            .clone()
    };
    assert_eq!(bits(&stores(&loaded)), bits(&stores(&sim)));
    for t in [HOUR, DAY, 5 * DAY] {
        assert_eq!(
            bits(&stores_at(&loaded, hh, at(&loaded, t))),
            bits(&stores_at(&sim, hh, at(&sim, t)))
        );
    }
    let resaved = persist::save(
        &mut loaded,
        &saves,
        commons_persist::SaveKind::Manual,
        "again",
    )
    .expect("saves again");
    let digests = |chunks: &[commons_persist::ChunkInfo]| {
        chunks
            .iter()
            .map(|c| (c.tag.to_string(), c.index, c.raw_len, c.raw_digest))
            .collect::<Vec<_>>()
    };
    assert_eq!(digests(&resaved.chunks), digests(&saved.chunks));
    for s in [&mut sim, &mut loaded] {
        s.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
    }
    assert_eq!(
        bits(&stores(&loaded)),
        bits(&stores(&sim)),
        "the next meal alike"
    );
}

/// Scenes 9 and 7, lived: an elder of 82 (past gathering wood or plants) alone with a month of groats and 0.85 kg
/// of wood, under her reserve, the wild food about gathered bare and nobody else in the world,
/// lives two days, the first in
/// detail and the second household-resolved. In both, wood leaves her stores only with her
/// dishes, each kilogram eaten cooked at its `cook_wood_kg`, and the world's goods are all
/// accounted for.
#[test]
fn lived_in_detail_or_by_household_wood_leaves_a_lit_hearth_only_with_its_dishes() {
    let (mut sim, hh, _) = hearth(&[("core:good/groats", 20.0)], 0.85, 82.0);
    let wood = good(&sim, "core:good/firewood");
    let goods = sim.rules().catalog.goods.clone();
    let wild: Vec<usize> = sim
        .rules()
        .land
        .resources
        .iter()
        .enumerate()
        .filter(|(_, r)| ["wild_plants", "game", "fish"].contains(&r.id.as_str()))
        .map(|(i, _)| i)
        .collect();
    let settlement = sim
        .people()
        .household(hh)
        .expect("household")
        .settlement
        .expect("settled");
    // She is alone in the world: everyone else's goods are taken from it, booked as lost, and
    // they die, so nobody gives, sells or leaves her fuel or food.
    let now = sim.now();
    let others: Vec<PermanentId> = {
        let params = sim.rules().people.clone();
        let pop = sim.people_mut_for_tests();
        let mut others = Vec::new();
        for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id != hh) {
            let members = x.members.len();
            x.settle_stores(now, &goods, &population::home_hearth(&params, members));
            for g in 0..x.stores.len() {
                let kg = std::mem::take(&mut x.stores[g]);
                x.flows.add(Flow::Lost, g, kg);
            }
            others.extend(x.members.iter().copied());
        }
        others
    };
    for p in others {
        sim.die_for_tests(p);
    }
    let live_day = |sim: &mut Sim| {
        for _ in 0..24 {
            for &r in &wild {
                sim.land_mut_for_tests().stocks[r]
                    .iter_mut()
                    .for_each(|s| *s = 0.0);
            }
            sim.advance_minutes(HOUR).expect("lives an hour");
        }
    };
    // Each day begins with 0.85 kg of wood, under her reserve of 0.88.
    let begin = |sim: &mut Sim| {
        let now = sim.now();
        let (params, all) = (
            sim.rules().people.clone(),
            sim.rules().catalog.goods.clone(),
        );
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == hh {
                x.settle_stores(now, &all, &population::home_hearth(&params, 1));
                let add = 0.85 - x.stores[wood];
                x.stores[wood] = 0.85;
                x.flows.add(Flow::Got, wood, add);
            }
        }
        sim.people().household(hh).expect("household").flows.clone()
    };
    let check = |sim: &Sim, before: &civ_agents::person::Flows, day: &str| {
        let x = sim.people().household(hh).expect("household");
        let got = |f: Flow, g: usize| x.flows.get(f, g) - before.get(f, g);
        for (g, d) in goods.iter().enumerate() {
            if matches!(d.purpose, GoodUse::Food | GoodUse::Fuel) {
                for f in [Flow::Got, Flow::Received, Flow::Used, Flow::Made] {
                    assert_eq!(got(f, g), 0.0, "{day}: premise: no {} {f:?}", d.id);
                }
            }
        }
        let burned = got(Flow::Burned, wood);
        let dishes: f64 = goods
            .iter()
            .enumerate()
            .map(|(g, d)| got(Flow::Eaten, g) * d.cook_wood_kg)
            .sum();
        assert!(dishes > 0.0, "{day}: she ate a dish");
        assert!(
            (burned - dishes).abs() < 1e-9,
            "{day}: {burned} kg of wood burned for {dishes} kg of her dishes' wood"
        );
        assert!((x.stores[wood] - (0.85 - burned)).abs() < 1e-9);
    };
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    let day1 = begin(&mut sim);
    live_day(&mut sim);
    check(&sim, &day1, "in detail");
    assert!(sim.household_resolved().is_empty());
    sim.set_household_resolved([settlement]);
    let day2 = begin(&mut sim);
    live_day(&mut sim);
    assert!(sim.household_resolved().contains(&settlement));
    check(&sim, &day2, "by household");
    let gaps = population::unaccounted(
        goods.len(),
        (&held_before, &flows_before),
        (&sim.people().goods_held(), &sim.people().flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
}

/// The household page's words (brief §10, item 7): the hearth's fire kept in, lit only for meals
/// or out, and the wood of the household's next day of meals, read from its stores by the bands
/// the meal reads. One adult in March (a day's burning 1.3 kg) holding only groats: her next day
/// of meals takes 0.88 kg of wood.
#[test]
fn the_household_page_says_whether_its_fire_is_kept_in_or_lit_only_for_meals() {
    use civ_sim::frames::people::hearth_words;
    let groats = [("core:good/groats", 3.0)];
    let (sim, hh, _) = hearth(&groats, 0.5, 38.0);
    let now = population::hearth_now(
        sim.people().household(hh).expect("household"),
        sim.now(),
        &sim.rules().people,
        &sim.rules().catalog.goods,
    );
    assert!(now.lit && (now.reserve_kg - 2100.0 / 3340.0 * 1.4).abs() < 1e-9);
    assert_eq!(
        hearth_words(&sim, hh),
        "Their household's fire is lit only for meals: its 0.5 kg of wood is no more than its \
         next day of meals takes, 0.9 kg"
    );
    let (sim, hh, _) = hearth(&groats, 50.0, 38.0);
    assert_eq!(
        hearth_words(&sim, hh),
        "Their household's fire is kept in, burning 1.3 kg of wood a day; its next day of meals \
         takes 0.9 kg of wood"
    );
    // Between the reserve and a day: the fire is still kept in, down to the reserve.
    let (sim, hh, _) = hearth(&groats, 1.0, 38.0);
    assert!(hearth_words(&sim, hh).starts_with("Their household's fire is kept in, burning 1.3"));
    // Provisions need no fire.
    let (sim, hh, _) = hearth(&[("core:good/provisions", 3.0)], 50.0, 38.0);
    assert_eq!(
        hearth_words(&sim, hh),
        "Their household's fire is kept in, burning 1.3 kg of wood a day; its next day of meals \
         needs no fire"
    );
    let (sim, hh, _) = hearth(&groats, 0.0, 38.0);
    assert_eq!(
        hearth_words(&sim, hh),
        "Their household's fire is out: it holds no wood to cook on"
    );
    assert_eq!(
        hearth_words(&sim, PermanentId::from_raw(u64::MAX - 1).expect("an id")),
        ""
    );
}

/// The oven's count (brief §3.6 (a), "First, count"; §7): counters, never saved, read by no
/// decision. The founders know oven baking and want an oven. A household given an oven's clay and
/// only the hearth's keep of wood weighs building it, and the keep holds its wood back: none can
/// be begun. Given wood beyond the keep, it builds the oven, and its wait, from the day it first
/// weighed building it to the day it stood, is counted once, at the midnight after. The hearth's
/// keep, the oven's rule and every decision are as before: the count only reads them.
#[test]
fn an_oven_waited_for_is_counted_from_its_first_weighing_to_its_standing() {
    let mut sim = new_world();
    let catalog = sim.rules().catalog.clone();
    let goods = &catalog.goods;
    let oven = good(&sim, "core:good/oven");
    let (clay, wood) = (
        good(&sim, "core:good/clay"),
        good(&sim, "core:good/firewood"),
    );
    // The oven alone is a hearth tool in the core pack: the kiln's recipes make bricks and tiles.
    let tools: Vec<&str> = (0..goods.len())
        .filter(|&g| civ_agents::make::hearth_tool(&catalog.recipes, goods, g))
        .map(|g| goods[g].id.as_str())
        .collect();
    assert_eq!(tools, ["core:good/oven"]);
    let (knowing, standing) = sim.people().ovens_now(&catalog);
    assert!(knowing > 0, "founders know oven baking");
    assert_eq!(standing, 0, "and bring no oven");
    let hh = sim
        .people()
        .households
        .iter()
        .max_by_key(|(_, h)| (h.members.len(), std::cmp::Reverse(h.id)))
        .map(|(_, h)| h.id)
        .expect("a household");
    let params = sim.rules().people.clone();
    // Its clay, and its wood no more than the hearth's keep, which the burn then takes below.
    let give = |sim: &mut Sim, clay_kg: f64, wood_kg: Option<f64>| {
        let now = sim.now();
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id == hh) {
            x.stores = population::stores_now(x, now, &params, goods);
            x.stores_at = now;
            x.stores[clay] = clay_kg;
            let keep = params.household.fuel_target_days
                * population::fuel_per_day(&params, x.members.len(), now.day_index());
            x.stores[wood] = wood_kg.unwrap_or(keep);
        }
    };
    give(&mut sim, 300.0, None);
    let first = sim.now().day_index();
    for _ in 0..24 {
        give(&mut sim, 300.0, None);
        sim.advance_minutes(HOUR).expect("advances");
    }
    let count = sim.people().ovens.clone();
    assert_eq!(
        count.waiting.get(&hh),
        Some(&first),
        "it first weighed building one on the first day: {count:?}"
    );
    assert!(
        count.not_begun > 0 && count.held.get(&hh).is_some_and(|&n| n > 0),
        "the keep held its wood back, so none could be begun: {count:?}"
    );
    assert_eq!(held(&sim, hh, oven), 0.0, "nothing built within the keep");
    // Its oven stands two days on, by its own work or not: the count reads what stands at
    // midnight, however it came to stand. (Lived on from here with wood and clay kept up, its
    // sessions came days apart, its oven stood weighed some thirty times a day at about 0.7
    // points and outweighed at every one; and given 200 kg of wood once, it burned and built its
    // way back down to the keep with the oven three quarters built, and waited there, §1.3.
    // Building one is `deposits::a_household_builds_an_oven_of_clay_it_digs_and_bakes_in_it`.)
    sim.advance_minutes(2 * DAY).expect("advances");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[oven] = 1.0;
        }
    }
    let stood = sim.now().day_index();
    assert!(
        sim.people().ovens.waiting.contains_key(&hh),
        "counted at midnight"
    );
    let to_midnight = DAY - sim.now().minutes().rem_euclid(DAY) + HOUR;
    sim.advance_minutes(to_midnight).expect("advances");
    let count = sim.people().ovens.clone();
    assert!(
        !count.waiting.contains_key(&hh),
        "its wait has ended: {count:?}"
    );
    assert!(
        count.waits.contains(&(stood - first)),
        "{} days from its first weighing to its oven standing: {count:?}",
        stood - first
    );
    let (_, standing) = sim.people().ovens_now(&catalog);
    assert!(standing >= 1);
    // Never saved: a loaded world counts afresh.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "ovens").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().ovens, population::OvenCount::default());
    assert_eq!(
        loaded.people().ovens_now(&catalog).1,
        standing,
        "ovens stand as saved"
    );
}
