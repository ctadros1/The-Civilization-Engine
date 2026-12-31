//! Beasts for families (slice B20d; `docs/briefs/wave-d-prep.md`): founders of a start that names
//! beasts drive a few in and carry that much less other food. A herd lives a week at a time, on its
//! household's own day of it: it grazes by the season and by its settlement's ground, eats its
//! household's straw after that, and falls when neither is enough. A family whose food will not
//! reach its harvest kills whole beasts, does not leave beside a herd, and takes its beasts with it
//! when it moves. A world whose start names none holds, counts and tends none.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::beasts::{self, FEWEST, ROOF_KEEP_KG, STRAW_WORTH};
use civ_agents::giving_up::{MoveTo, Mover, MoverState, PendingMove};
use civ_agents::needs::Sex;
use civ_agents::params::{BeastDef, Behavior};
use civ_agents::person::Flow;
use civ_agents::population::{self, beasts::HerdCount};
use civ_content::ContentRegistry;
use civ_core::time::MINUTES_PER_DAY;
use civ_core::{PermanentId, SimTime};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

const START: &str = "core:start/herds";
const CATTLE: &str = "core:good/cattle";
const SHEEP: &str = "core:good/sheep_and_goats";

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

fn world_of(start: &str, neighbours_known: bool) -> Sim {
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Beasts".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known,
            regime_id: String::new(),
            start_id: start.to_owned(),
            cultures: Vec::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert!(sim.founding_problem().is_none(), "both groups settle");
    sim
}

fn world(start: &str) -> Sim {
    world_of(start, false)
}

fn good(id: &str) -> usize {
    let goods = &content().catalog.goods;
    goods.iter().position(|g| g.id == id).expect("the good")
}

fn beast(id: &str) -> BeastDef {
    content().catalog.goods[good(id)].beast.expect("a beast")
}

fn beast_goods() -> Vec<usize> {
    let goods = &content().catalog.goods;
    (0..goods.len())
        .filter(|&g| goods[g].beast.is_some())
        .collect()
}

/// The household with the lowest id, whose herd most scenes follow.
fn first(sim: &Sim) -> PermanentId {
    sim.people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement.is_some())
        .map(|(_, x)| x.id)
        .min()
        .expect("a household")
}

/// What household `who` holds of good `g`.
fn held(sim: &Sim, who: PermanentId, g: usize) -> f64 {
    sim.people().household(who).expect("the household").stores[g]
}

/// Nobody has a beast but household `who`, which has `herd`.
fn only(sim: &mut Sim, who: PermanentId, herd: &[(&str, f64)]) {
    let kinds = beast_goods();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        for &g in &kinds {
            x.stores[g] = 0.0;
        }
        if x.id == who {
            for &(id, heads) in herd {
                x.stores[good(id)] = heads;
            }
        }
    }
}

/// Household `who` holds `kg` of good `g`, as it stands now.
fn hold(sim: &mut Sim, who: PermanentId, g: usize, kg: f64) {
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == who {
            x.stores[g] = kg;
            x.stores_at = now;
        }
    }
}

/// The first of household `who`'s own days of the week from tomorrow on that falls in `month`.
fn its_day(sim: &Sim, who: PermanentId, month: u8) -> SimTime {
    let today = sim.now().day_index();
    (today + 1..today + 400)
        .map(|day| SimTime::from_minutes(day * MINUTES_PER_DAY))
        .find(|t| t.date().month == month && (t.day_index() + who.get() as i64).rem_euclid(7) == 0)
        .expect("a day of each month within the year")
}

/// The herds' midnight at `at`, with nothing else of the world lived up to it: what came of it.
fn lived(sim: &mut Sim, at: SimTime) -> HerdCount {
    let before = sim.people().beasts.clone();
    sim.with_ctx_for_tests(|pop, ctx| {
        let now = ctx.now;
        ctx.now = at;
        pop.beasts_day_for_tests(ctx);
        ctx.now = now;
    });
    let after = &sim.people().beasts;
    HerdCount {
        weeks: after.weeks - before.weeks,
        short: after.short - before.short,
        wasting: after.wasting - before.wasting,
        crowded: after.crowded - before.crowded,
        asked_kg: after.asked_kg - before.asked_kg,
        grass_kg: after.grass_kg - before.grass_kg,
        straw_kg: after.straw_kg - before.straw_kg,
        born: after.born - before.born,
        died: after.died - before.died,
        killed_for_food: after.killed_for_food - before.killed_for_food,
        killed_for_winter: after.killed_for_winter - before.killed_for_winter,
        killed_unfed: after.killed_unfed - before.killed_unfed,
        milk_kg: after.milk_kg - before.milk_kg,
        wool_kg: after.wool_kg - before.wool_kg,
        meat_kg: after.meat_kg - before.meat_kg,
        hide_kg: after.hide_kg - before.hide_kg,
        dung_n_kg: after.dung_n_kg - before.dung_n_kg,
        care_asked_h: after.care_asked_h - before.care_asked_h,
    }
}

/// Household `who` has a finished hut beside its home.
fn give_a_home(sim: &mut Sim, who: PermanentId) {
    let catalog = &content().catalog;
    let hut = &catalog.buildings[catalog
        .building_index("core:building/hut")
        .expect("the hut")];
    let home = sim.people().household(who).expect("the household").home;
    let spec = civ_agents::build::design_shape(
        hut,
        &catalog.goods,
        civ_agents::build::Shape::Round { radius: 310 },
        (home.0 + 12.0, home.1),
        None,
    )
    .expect("a hut");
    sim.place_building_for_tests(who, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0)
}

fn all_places(sim: &Sim) -> Vec<PermanentId> {
    sim.land().settlements.iter().map(|s| s.id).collect()
}

fn assert_same(what: &str, a: &Sim, b: &Sim) {
    let (x, y) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(x.len(), y.len());
    let differ: Vec<String> = x
        .iter()
        .zip(&y)
        .filter(|(p, q)| p.tag != persist::SECTION_META && p.bytes != q.bytes)
        .map(|(p, _)| p.tag.to_string())
        .collect();
    assert!(differ.is_empty(), "{what}: sections differ: {differ:?}");
}

/// The same people come to the same homes with the same goods, but for the beasts some of them
/// drive in and the food those beasts would be: a few heads, whole, not in every family.
#[test]
fn founders_bring_a_few_beasts_unevenly_and_that_much_less_food() {
    let (plain, sim) = (world(""), world(START));
    let kinds = beast_goods();
    let goods = &content().catalog.goods;
    let food = sim.rules().people.band.provisions_good;
    let (mut with, mut without) = (0, 0);
    for (_, x) in sim.people().households.iter() {
        let y = plain.people().household(x.id).expect("the same household");
        assert_eq!((&x.members, x.home), (&y.members, y.home));
        for (g, (a, b)) in x.stores.iter().zip(&y.stores).enumerate() {
            if g != food && !kinds.contains(&g) {
                assert_eq!(a, b, "good {g}");
            }
        }
        let meat: f64 = kinds
            .iter()
            .map(|&g| {
                let of = goods[g].beast.expect("a beast").meat;
                x.stores[g] * of.kg * goods[of.good.expect("meat")].kcal_per_kg
            })
            .sum();
        assert!(
            kinds
                .iter()
                .all(|&g| y.stores[g] == 0.0 && x.stores[g].fract() == 0.0 && x.stores[g] <= 4.0)
        );
        let less = y.stores[food] - x.stores[food];
        let most = beasts::MOST_OFF_PROVISIONS * y.stores[food];
        assert!(
            close(less, (meat / goods[food].kcal_per_kg).min(most)),
            "{less} kg less food for {meat} kcal of meat"
        );
        if meat > 0.0 {
            with += 1;
        } else {
            without += 1;
        }
    }
    assert!(with > 0 && without > 0, "{with} with, {without} without");
}

/// A world whose start names no beasts holds none, counts none and spends no hour on any.
#[test]
fn a_world_without_the_start_has_no_beasts_and_does_nothing_for_them() {
    let mut sim = world("");
    assert!(sim.rules().people.band.beasts.is_empty());
    sim.advance_minutes(8 * MINUTES_PER_DAY)
        .expect("lives a week");
    assert_eq!(sim.people().beasts, HerdCount::default());
    let catalog = sim.rules().catalog.clone();
    assert!(sim.people().beasts_held(&catalog).is_empty());
    let day = sim.now().day_index();
    for (_, x) in sim.people().households.iter() {
        assert_eq!(sim.people().herd_hours(&catalog, x, day), 0.0);
    }
}

/// In July a herd finds all it asks in the open; in January nothing, and it eats its household's
/// straw, less what the roof keeps, and gives less for it; with neither it wastes, and its
/// household kills one of it. Straw is not fed by a household without a finished home.
#[test]
fn a_herd_is_fed_by_grass_in_summer_and_straw_in_winter_and_falls_with_neither() {
    let straw = {
        let crop = &content().catalog.crops[world(START).rules().people.farm.crop];
        crop.straw.expect("emmer gives straw").0
    };
    let (cow, cattle) = (beast(CATTLE), good(CATTLE));
    let run = |month: u8, home: bool, kg: f64| {
        let mut sim = world(START);
        let who = first(&sim);
        only(&mut sim, who, &[(CATTLE, 4.0)]);
        if home {
            give_a_home(&mut sim, who);
        }
        hold(&mut sim, who, straw, kg);
        let at = its_day(&sim, who, month);
        let n = lived(&mut sim, at);
        assert_eq!(n.weeks, 1, "month {month}");
        assert!(close(n.asked_kg, 4.0 * cow.feed_kg_day * 7.0));
        assert!(close(
            held(&sim, who, cattle),
            4.0 + n.born - n.died - n.killed_unfed - n.killed_for_food
        ));
        assert_eq!(n.killed_for_food, 0.0, "it has food for a year");
        (n, held(&sim, who, straw))
    };
    let (summer, _) = run(7, true, 5_000.0);
    assert!(close(summer.grass_kg, summer.asked_kg));
    assert_eq!(
        (
            summer.straw_kg,
            summer.short,
            summer.crowded,
            summer.killed_unfed
        ),
        (0.0, 0, 0, 0.0)
    );
    assert!(summer.born > summer.died && summer.milk_kg > 0.0);

    let (winter, left) = run(1, true, 5_000.0);
    assert_eq!(winter.grass_kg, 0.0);
    assert!(close(winter.straw_kg, winter.asked_kg), "straw enough");
    assert!(close(winter.milk_kg, summer.milk_kg * STRAW_WORTH));
    assert_eq!(
        (winter.short, winter.wasting, winter.killed_unfed),
        (1, 0, 0.0)
    );
    assert!(left >= ROOF_KEEP_KG);

    let (bare, _) = run(1, true, 0.0);
    assert_eq!(
        (bare.grass_kg, bare.straw_kg, bare.milk_kg),
        (0.0, 0.0, 0.0)
    );
    assert_eq!((bare.wasting, bare.born), (1, 0.0));
    assert!(bare.died > winter.died, "{} {}", bare.died, winter.died);
    assert_eq!(bare.killed_unfed, 1.0, "one, whole, while it is worth it");
    assert!(close(bare.meat_kg, cow.meat.kg));

    let (houseless, left) = run(1, false, 5_000.0);
    assert_eq!(houseless.straw_kg, 0.0);
    assert!(left > 0.0, "it waits for the roof");
}

/// A family with a cow and four sheep, from October to the grass of April. With feed for them, less
/// than fills them, it spreads that over the winter and keeps them all; with none, it kills them a
/// week at a time in October and November, the cow first, for their meat and hides, and has as many
/// left as what it held feeds.
#[test]
fn a_family_keeps_through_winter_the_beasts_its_feed_carries_and_kills_the_others_in_autumn() {
    let straw = {
        let crop = &content().catalog.crops[world(START).rules().people.farm.crop];
        crop.straw.expect("emmer gives straw").0
    };
    let (cow, sheep) = (beast(CATTLE), beast(SHEEP));
    let (cattle_i, sheep_i) = (good(CATTLE), good(SHEEP));
    for feed in [1_000.0, 150.0, 0.0] {
        let mut sim = world(START);
        let who = first(&sim);
        give_a_home(&mut sim, who);
        only(&mut sim, who, &[(SHEEP, 4.0), (CATTLE, 1.0)]);
        hold(&mut sim, who, straw, ROOF_KEEP_KG + feed);
        // It is October's stack: what rotted since the start is not looked at.
        let mut at = its_day(&sim, who, 10);
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == who {
                x.stores_at = at;
            }
        }
        // From November on, all they could eat is more than it has.
        let ask = cow.feed_kg_day + 4.0 * sheep.feed_kg_day;
        let ahead = beasts::winter_ahead(305);
        assert!(ask * beasts::winter_feed(&ahead, 1.0) > feed);
        let mut killed = 0.0;
        while at.date().month != 4 {
            let month = at.date().month;
            let had = held(&sim, who, cattle_i) + held(&sim, who, sheep_i);
            let n = lived(&mut sim, at);
            assert_eq!(n.weeks, u64::from(had > 0.0));
            let what = format!("{feed} kg, month {month}: {n:?}");
            assert_eq!(n.killed_for_food, 0.0, "it has food for a year; {what}");
            if n.killed_for_winter > 0.0 {
                assert!(beasts::AUTUMN.contains(&month), "{what}");
                assert_eq!(n.killed_unfed, 0.0, "{what}");
                let with = if killed == 0.0 { cow } else { sheep };
                assert!(
                    close(n.meat_kg, n.killed_for_winter * with.meat.kg),
                    "{what}"
                );
                assert!(n.killed_for_winter < 1.0 + FEWEST, "one a week; {what}");
            }
            killed += n.killed_for_winter;
            if feed > 500.0 {
                assert_eq!((n.wasting, n.killed_unfed), (0, 0.0), "{what}");
                assert_eq!(n.killed_for_winter, 0.0, "{what}");
                assert!(n.straw_kg < n.asked_kg, "it is spread; {what}");
            }
            at = SimTime::from_minutes(at.minutes() + 7 * MINUTES_PER_DAY);
        }
        let (cows, flock) = (held(&sim, who, cattle_i), held(&sim, who, sheep_i));
        if feed > 500.0 {
            assert!(
                cows >= FEWEST && flock > 3.0,
                "{cows} cattle, {flock} sheep"
            );
        } else {
            assert_eq!(cows, 0.0, "{feed} kg do not carry a cow");
            assert!(killed > 1.0, "{killed} killed");
            assert_eq!(flock > 0.0, feed > 0.0, "{flock} sheep on {feed} kg");
        }
    }
}

/// While the winter lasts a family with beasts and a home cuts and carries home what they want of
/// reeds and grass, in both kinds of day; the same family without beasts does not.
#[test]
fn a_family_cuts_feed_for_its_beasts_winter_with_its_own_hours() {
    let straw = {
        let crop = &content().catalog.crops[world(START).rules().people.farm.crop];
        crop.straw.expect("emmer gives straw").0
    };
    let cut = content()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/cut_reeds")
        .expect("cutting reeds") as u16;
    for by_household in [false, true] {
        let brought = |cattle: f64| {
            let mut sim = world(START);
            let who = first(&sim);
            only(&mut sim, who, &[(CATTLE, cattle)]);
            give_a_home(&mut sim, who);
            hold(&mut sim, who, straw, ROOF_KEEP_KG);
            if by_household {
                let all = all_places(&sim);
                sim.set_household_resolved(all);
            }
            sim.advance_minutes(8 * MINUTES_PER_DAY).expect("lives");
            let day = sim.now().day_index();
            let x = sim.people().household(who).expect("the household");
            let fed = sim.people().beasts.straw_kg;
            (x.stores[straw] + fed, x.tallies.hours_at(day, cut))
        };
        let ((with, hours), (without, idle)) = (brought(4.0), brought(0.0));
        assert!(with > ROOF_KEEP_KG + 20.0, "{by_household}: {with} kg");
        assert!(hours > 0.0, "{by_household}: {hours} h");
        assert!(
            without <= ROOF_KEEP_KG && idle == 0.0,
            "{by_household}: {without} kg"
        );
    }
}

/// What a family's beasts want for the winter it does not offer for sale, and what is left over it
/// does; without beasts it offers all but its roof's, and so in both cases in May.
#[test]
fn a_family_does_not_sell_the_feed_its_beasts_want() {
    let straw = {
        let crop = &content().catalog.crops[world(START).rules().people.farm.crop];
        crop.straw.expect("emmer gives straw").0
    };
    let offered = |sheep: f64, kg: f64, month: u8| {
        let mut sim = world(START);
        let who = first(&sim);
        only(&mut sim, who, &[(SHEEP, sheep)]);
        give_a_home(&mut sim, who);
        hold(&mut sim, who, straw, kg);
        let at = its_day(&sim, who, month);
        sim.with_ctx_for_tests(|pop, ctx| {
            let now = ctx.now;
            ctx.now = at;
            pop.review_offers_for_tests(ctx, who);
            ctx.now = now;
        });
        let x = sim.people().household(who).expect("the household");
        x.offers.iter().any(|o| usize::from(o.good) == straw)
    };
    assert!(offered(0.0, 500.0, 11), "no beast to feed it to");
    assert!(!offered(4.0, 500.0, 11), "four sheep want it");
    assert!(offered(4.0, 2_000.0, 11), "they do not want so much");
    assert!(offered(4.0, 500.0, 5), "the winter is over");
}

/// More beasts than a settlement's unfarmed ground can feed share what it gives, and no more.
#[test]
fn a_settlements_ground_gives_no_more_than_it_grows() {
    let mut sim = world(START);
    let who = first(&sim);
    only(&mut sim, who, &[(CATTLE, 20_000.0)]);
    let at = its_day(&sim, who, 7);
    let n = lived(&mut sim, at);
    assert_eq!((n.weeks, n.crowded, n.short), (1, 1, 1));
    let place = sim
        .people()
        .household(who)
        .and_then(|x| x.settlement)
        .expect("its settlement");
    let ha = sim
        .with_ctx_for_tests(|pop, ctx| pop.grazing_ha(ctx, place))
        .expect("the ground its herds graze");
    assert!(ha > 0.0);
    assert!(
        close(n.grass_kg, 7.0 * beasts::grass_a_day(ha, 7)),
        "{} kg of {ha} ha",
        n.grass_kg
    );
}

/// A family with little food and no harvest near kills whole beasts, the smallest carcass first,
/// until its food reaches its herd's next week, and gets their meat and hides; one with plenty
/// kills none.
#[test]
fn a_hungry_family_kills_whole_beasts_and_no_more_than_it_needs() {
    let sheep = beast(SHEEP);
    let (sheep_i, cattle_i) = (good(SHEEP), good(CATTLE));
    let (meat, hide) = (sheep.meat.good, sheep.hide.and_then(|y| y.good));
    let (meat, hide) = (meat.expect("meat"), hide.expect("a hide"));
    for (hungry, start) in [(false, 40.0), (true, 40.0), (true, 2.0)] {
        let mut sim = world(START);
        let who = first(&sim);
        let goods = sim.rules().catalog.goods.clone();
        let grain = goods.iter().position(|g| g.id == "core:good/grain");
        let grain = grain.unwrap_or(sim.rules().catalog.crops[0].good);
        only(&mut sim, who, &[(SHEEP, start), (CATTLE, 1.0)]);
        if hungry {
            let need = sim.rules().people.household.daily_kcal_per_person;
            let now = sim.now();
            for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
                if x.id == who {
                    for (kg, g) in x.stores.iter_mut().zip(&goods) {
                        if g.kcal_per_kg > 0.0 {
                            *kg = 0.0;
                        }
                    }
                    x.stores[grain] =
                        2.0 * x.members.len() as f64 * need / goods[grain].kcal_per_kg;
                    x.stores_at = now;
                }
            }
        }
        // The July of its first year: no field is sown, so its harvest is far off.
        let at = its_day(&sim, who, 7);
        let n = lived(&mut sim, at);
        let (left, cow) = (held(&sim, who, sheep_i), held(&sim, who, cattle_i));
        if !hungry {
            assert_eq!(n.killed_for_food, 0.0);
            continue;
        }
        assert!(n.killed_for_food > 0.0);
        if start > 10.0 {
            assert!(left > 1.0, "{left} left: it did not kill them all");
            assert!(cow > 0.5, "the cow is the bigger carcass");
            assert!(close(n.killed_for_food, n.killed_for_food.round()), "whole");
            assert!(close(n.meat_kg, n.killed_for_food * sheep.meat.kg));
            assert!(close(held(&sim, who, meat), n.meat_kg));
            let of = sheep.hide.map_or(0.0, |y| y.kg);
            assert!(close(held(&sim, who, hide), n.killed_for_food * of));
        } else {
            assert_eq!(left, 0.0, "two sheep do not reach a week and more");
        }
        assert!(left == 0.0 || left >= FEWEST);
    }
}

/// Every family out of food and worn down weighs leaving at midnight; with a herd beside it, none
/// does: its beasts are food, and nobody starves out beside them.
#[test]
fn a_hungry_family_does_not_leave_beside_a_herd() {
    let weighed = |sheep: f64| {
        let mut sim = world(START);
        let to = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - 10;
        sim.advance_minutes(to).expect("lives");
        let (now, kinds) = (sim.now(), beast_goods());
        let rules = sim.rules_mut_for_tests().expect("the rules are held once");
        rules.people.household.leave_per_day = 1.0;
        let params = sim.rules().people.clone();
        let crop = sim.rules().catalog.crops[0].good;
        let kcal = sim.rules().catalog.goods[crop].kcal_per_kg;
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut() {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            let need = x.members.len() as f64 * params.household.daily_kcal_per_person;
            x.stores[crop] = 0.5 * need / kcal;
            for &g in &kinds {
                x.stores[g] = 0.0;
            }
            x.stores[good(SHEEP)] = sheep;
            x.stores_at = now;
        }
        for (_, p) in pop.people.iter_mut() {
            let reserve = population::reserve_kcal(p, now, &params);
            p.energy_kcal = (-0.35 * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = now;
        }
        pop.forget_views();
        let before = sim.people().giving_up_tally.reconsidered;
        sim.advance_minutes(20).expect("lives");
        sim.people().giving_up_tally.reconsidered - before
    };
    assert!(weighed(0.0) > 0, "with nothing, some weigh leaving");
    assert_eq!(weighed(20.0), 0);
}

/// What a herd counts as killed is less than all its meat, as a carcass is not eaten before it
/// rots, and the more of it the more people there are to eat.
#[test]
fn a_herd_counts_as_the_meat_a_family_can_eat() {
    let mut sim = world(START);
    let homes: Vec<(PermanentId, usize)> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.members.len()))
        .collect();
    let small = homes.iter().min_by_key(|h| (h.1, h.0)).expect("a home");
    let large = homes.iter().max_by_key(|h| (h.1, h.0)).expect("a home");
    let cow = beast(CATTLE);
    let meat = &content().catalog.goods[cow.meat.good.expect("meat")];
    let whole = cow.meat.kg * meat.kcal_per_kg;
    let of = [small.0, large.0].map(|who| {
        only(&mut sim, who, &[(CATTLE, 1.0)]);
        sim.with_ctx_for_tests(|pop, ctx| pop.herd_kcal_for_tests(ctx, who))
    });
    assert!(of.iter().all(|&kcal| kcal > 0.0 && kcal < whole), "{of:?}");
    if small.1 < large.1 {
        assert!(of[0] < of[1], "{of:?}");
    }
}

/// What a family cannot carry it leaves, and its beasts walk: all of them come, and it carries as
/// much else as it would without them.
#[test]
fn a_family_that_moves_takes_its_beasts() {
    let kinds = beast_goods();
    let stone = good("core:good/stone");
    let arrives_with = |herd: &[(&str, f64)]| {
        let mut sim = world_of(START, true);
        let who = first(&sim);
        only(&mut sim, who, herd);
        hold(&mut sim, who, stone, 5_000.0);
        let x = sim.people().household(who).expect("the household").clone();
        let to = all_places(&sim)
            .into_iter()
            .find(|&s| Some(s) != x.settlement)
            .expect("the other settlement");
        let day = sim.now().day_index();
        let movers = x.members.iter().map(|&person| Mover {
            person,
            state: MoverState::Arrived,
            carrier: true,
        });
        sim.people_mut_for_tests().moves.insert(
            who,
            PendingMove {
                to: MoveTo::Settlement(to),
                day,
                pace: 0.8,
                food_kcal: 0.0,
                water_kg: 0.0,
                movers: movers.collect(),
                pulled: Vec::new(),
            },
        );
        let kept = sim.with_ctx_for_tests(|pop, ctx| pop.kept_on_arrival_for_tests(ctx, who));
        let left = sim.people().flows();
        for &g in &kinds {
            assert_eq!(left.get(Flow::Abandoned, g), 0.0);
        }
        kept
    };
    let kept = arrives_with(&[(SHEEP, 6.0), (CATTLE, 2.0)]);
    let alone = arrives_with(&[]);
    assert!(kept[stone] < 5_000.0, "{} kg of stone", kept[stone]);
    assert_eq!((kept[good(SHEEP)], kept[good(CATTLE)]), (6.0, 2.0));
    for g in (0..kept.len()).filter(|g| !kinds.contains(g)) {
        assert_eq!(kept[g], alone[g], "good {g}: a herd takes room in the load");
    }
}

/// When someone marries out, the beasts that go with them go whole, as near their share as whole
/// ones come; when a household is taken in, all its beasts go; and none is made or lost by either.
#[test]
fn beasts_go_whole_with_who_marries_out_and_all_with_who_is_taken_in() {
    let mut sim = world(START);
    let (now, sheep) = (sim.now(), good(SHEEP));
    let catalog = sim.rules().catalog.clone();
    let grown = sim.rules().people.family.independent_age;
    let of = |sex: Sex| -> Vec<(PermanentId, PermanentId, usize)> {
        let pop = sim.people();
        let mut out: Vec<_> = pop
            .people
            .iter()
            .filter(|(_, p)| p.sex == sex && p.partner.is_none())
            .filter(|(_, p)| (grown..45.0).contains(&p.age_years(now)))
            .map(|(_, p)| {
                let home = pop.household(p.household).expect("their household");
                (p.id, p.household, home.members.len())
            })
            .filter(|x| x.2 > 2)
            .collect();
        out.sort_unstable();
        out
    };
    let men = of(Sex::Male);
    let (woman, man) = of(Sex::Female)
        .into_iter()
        .find_map(|w| men.iter().find(|m| m.1 != w.1).map(|&m| (w, m)))
        .expect("two who can marry, of two homes with others in them");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        for g in beast_goods() {
            x.stores[g] = 0.0;
        }
        if x.id == woman.1 || x.id == man.1 {
            x.stores[sheep] = 7.0;
        }
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.marry_for_tests(ctx, woman.0, man.0));
    assert_eq!(
        sim.people().beasts_held(&catalog),
        vec![(sheep, 14.0)],
        "none made, none lost"
    );
    let herds: Vec<(PermanentId, f64)> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.stores[sheep]))
        .filter(|h| h.1 > 0.0)
        .collect();
    assert!(herds.iter().all(|h| h.1.fract() == 0.0), "whole: {herds:?}");
    assert!(herds.iter().any(|h| h.1 != 7.0), "some went: {herds:?}");

    // One of those with a herd is taken in by a household that had none.
    let (from, heads) = herds[0];
    let to = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.id != from && x.stores[sheep] == 0.0 && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .min()
        .expect("a household without beasts");
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, from, to));
    assert_eq!(held(&sim, to, sheep), heads);
    assert_eq!(sim.people().beasts_held(&catalog), vec![(sheep, 14.0)]);
}

/// Over a year of its herd's weeks, with nothing else of the world lived, all the dung a herd gives
/// lies on its household's heap, less what the air and the rain took of it; and it holds less
/// nitrogen than what the beasts ate.
#[test]
fn a_years_dung_lies_on_its_households_heap() {
    let (mut sim, mut without) = (world(START), world(START));
    let who = first(&sim);
    only(&mut sim, who, &[(CATTLE, 3.0), (SHEEP, 5.0)]);
    only(&mut without, who, &[]);
    let midden = sim.rules().people.midden.clone();
    let mut at = its_day(&sim, who, sim.now().date().month);
    let (mut heap, mut dung, mut ate) = (0.0, 0.0, 0.0);
    for week in 0..52 {
        if week > 0 {
            at = at.plus_minutes(7 * MINUTES_PER_DAY);
            // What a heap of nobody's keeps of itself over a week.
            heap = midden.after(heap, 0, 7.0);
        }
        let n = lived(&mut sim, at);
        assert_eq!(n.weeks, u64::from(n.asked_kg > 0.0));
        heap += n.dung_n_kg / midden.n_per_kg();
        dung += n.dung_n_kg;
        ate += n.grass_kg + n.straw_kg;
    }
    assert!(dung > 0.0);
    // Grass and straw hold a hundredth of their weight of nitrogen or more (0.5 % for straw, 1.5 %
    // and up for grass).
    assert!(dung < 0.01 * ate, "{dung} kg of nitrogen of {ate} kg eaten");
    let on = |sim: &Sim| {
        let x = sim.people().household(who).expect("the household");
        x.midden.at_time(at, x.members.len(), &midden)
    };
    let more = on(&sim) - on(&without);
    assert!((more - heap).abs() < 1e-6 * heap, "{more} kg, not {heap}");
}

/// Both kinds of day give a herd its care, off the day's hours, and its household what it gives.
#[test]
fn beasts_are_tended_in_both_kinds_of_day() {
    for by_household in [false, true] {
        let mut sim = world(START);
        if by_household {
            let all = all_places(&sim);
            sim.set_household_resolved(all);
        }
        sim.advance_minutes(21 * MINUTES_PER_DAY).expect("lives");
        let catalog = sim.rules().catalog.clone();
        let (day, pop) = (sim.now().day_index(), sim.people());
        let tend = catalog
            .activities
            .iter()
            .position(|a| a.behavior == Behavior::Herd)
            .expect("tending beasts") as u16;
        let (mut hours, mut asked) = (0.0, 0.0);
        for (_, x) in pop.households.iter() {
            let given = pop.herd_hours(&catalog, x, day);
            assert_eq!(given, x.tallies.hours_at(day, tend));
            hours += given;
            asked += beast_goods()
                .iter()
                .map(|&g| x.stores[g] * catalog.goods[g].beast.map_or(0.0, |b| b.care_h_day))
                .sum::<f64>()
                * 21.0;
        }
        assert!(asked > 0.0 && hours > 0.0, "{by_household}: {hours} h");
        // The turns under way as the last week is counted are given over what is owed.
        assert!(hours < 1.5 * asked, "{by_household}: {hours} h of {asked}");
        assert!(pop.beasts.weeks > 0 && pop.beasts.milk_kg > 0.0);
        let flows = pop.flows();
        let milk = flows.get(Flow::Got, good("core:good/milk"));
        assert!(close(milk, pop.beasts.milk_kg), "{milk} kg of milk booked");
    }
}

/// A year by household: every good is accounted for, beasts among them, and each kind of what they
/// gave was booked as it came.
#[test]
fn a_year_with_herds_leaves_nothing_unaccounted() {
    let mut sim = world(START);
    let goods = sim.rules().catalog.goods.len();
    let all = all_places(&sim);
    sim.set_household_resolved(all);
    let before = (sim.people().goods_held(), sim.people().flows());
    sim.advance_minutes(365 * MINUTES_PER_DAY).expect("lives");
    let pop = sim.people();
    let after = (pop.goods_held(), pop.flows());
    let gaps = population::unaccounted(goods, (&before.0, &before.1), (&after.0, &after.1));
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    let n = &pop.beasts;
    assert!(n.weeks > 0 && n.grass_kg > 0.0);
    assert!(n.grass_kg + n.straw_kg <= n.asked_kg + 1e-6);
    let got = |g: usize| after.1.get(Flow::Got, g) - before.1.get(Flow::Got, g);
    assert!(close(got(good("core:good/milk")), n.milk_kg));
    assert!(close(got(good("core:good/wool")), n.wool_kg));
    assert!(close(got(good("core:good/hide")), n.hide_kg));
    let born: f64 = beast_goods().iter().map(|&g| got(g)).sum();
    assert!(close(born, n.born));
    for (_, x) in pop.households.iter() {
        for g in beast_goods() {
            assert!(
                x.stores[g] == 0.0 || x.stores[g] >= FEWEST,
                "{}",
                x.stores[g]
            );
        }
    }
}

/// A world saved in the middle of a day, between its herds' weeks, goes on as if never saved.
#[test]
fn a_world_with_herds_saved_in_the_middle_goes_on_alike() {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = world(START);
    sim.advance_minutes(9 * MINUTES_PER_DAY + 700)
        .expect("lives");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "herds").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.rules().people, sim.rules().people);
    let catalog = sim.rules().catalog.clone();
    let held = sim.people().beasts_held(&catalog);
    assert!(!held.is_empty());
    assert_eq!(loaded.people().beasts_held(&catalog), held);
    for s in [&mut sim, &mut loaded] {
        s.advance_minutes(8 * MINUTES_PER_DAY).expect("lives");
    }
    assert_same("herds saved in the middle", &sim, &loaded);
}
