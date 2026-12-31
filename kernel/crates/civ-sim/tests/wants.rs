//! Cloth and soap, and the wants they meet (slice B05): a family that knows how makes itself
//! garments from cut reeds and new ones as they wear out, in either kind of day, and none while its
//! food is short; one that cannot buys them; and the pages say who goes without. How a want is
//! weighed at all is `worth.rs`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::decide::loads_carried;
use civ_agents::history::Reason;
use civ_agents::ledger::Trade;
use civ_agents::market::Offer;
use civ_agents::params::{Answers, Behavior};
use civ_agents::person::{Flow, Household, Step, Target};
use civ_agents::population::stores_now;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::wire::FactSubject;
use civ_sim::frames::facts::{Row, rows};
use civ_sim::{NewWorld, Sim, persist};

const GARMENT: &str = "later:good/garment";
const BLANKET: &str = "later:good/blanket";
const SOAP: &str = "later:good/soap";

/// What weaving takes knowing.
const CRAFTS: [&str; 3] = [
    "later:technique/cordage",
    "later:technique/hand_spinning",
    "later:technique/weaving",
];

/// The works from cut reeds to a garment.
const STEPS: [&str; 5] = [
    "later:activity/strip_bast",
    "later:activity/twist_cord",
    "later:activity/spin_yarn",
    "later:activity/weave_cloth",
    "later:activity/make_garment",
];

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the content loads")
    })
}

/// The content with cloth and all that is made of it a fifth of the work, so that a scene is weeks
/// and not a season, and nobody making a little of what they have never had to see what it is good
/// for, so that whatever is made is made for a want.
fn quick() -> &'static ContentRegistry {
    static QUICK: OnceLock<ContentRegistry> = OnceLock::new();
    QUICK.get_or_init(|| {
        let mut c = content().clone();
        let knowing = CRAFTS.map(technique);
        for r in &mut c.catalog.recipes {
            if r.technique.is_some_and(|t| knowing.contains(&t)) {
                r.unit_h *= 0.2;
            }
        }
        c.people.params.knowledge.trying.curious_share = 0.0;
        c
    })
}

/// A band of `people` a day after it settled.
fn world(content: &ContentRegistry, seed: u64, people: u32) -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Wants".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: people,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [5; 16],
    )
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

fn activity(id: &str) -> usize {
    let list = &content().catalog.activities;
    list.iter().position(|a| a.id == id).expect(id)
}

fn technique(id: &str) -> usize {
    content().catalog.technique_index(id).expect(id)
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
    let grown = |m: &PermanentId| {
        let p = sim.people().person(*m);
        p.is_some_and(|p| p.age_years(now) >= 20.0)
    };
    (hh.id, hh.members.iter().copied().filter(grown).collect())
}

/// Sets what household `h` holds of each good named, by index.
fn set(sim: &mut Sim, h: PermanentId, amounts: &[(usize, f64)]) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = stores_now(x, now, &params, &goods);
            x.stores.resize(goods.len(), 0.0);
            x.stores_at = now;
            for &(g, v) in amounts {
                x.stores[g] = v;
            }
        }
    }
}

/// Household `h` holds food for `days` days, all of it grain.
fn feed(sim: &mut Sim, h: PermanentId, days: f64) {
    let goods = &content().catalog.goods;
    let a_day = sim.rules().people.household.daily_kcal_per_person;
    let people = sim.people().household(h).expect("them").members.len() as f64;
    let grain = good("core:good/grain");
    let mut food: Vec<(usize, f64)> = (0..goods.len())
        .filter(|&g| goods[g].kcal_per_kg > 0.0)
        .map(|g| (g, 0.0))
        .collect();
    food.push((grain, days * people * a_day / goods[grain].kcal_per_kg));
    set(sim, h, &food);
}

fn households(sim: &Sim) -> Vec<PermanentId> {
    sim.people().households.iter().map(|(_, h)| h.id).collect()
}

fn held(sim: &Sim, h: PermanentId, g: usize) -> f64 {
    let hh = sim.people().household(h).expect("them");
    stores_now(
        hh,
        sim.now(),
        &sim.rules().people,
        &sim.rules().catalog.goods,
    )[g]
}

/// How much of good `g` household `h` has made.
fn made(sim: &Sim, h: PermanentId, g: usize) -> f64 {
    let hh = sim.people().household(h).expect("them");
    hh.flows.get(Flow::Made, g)
}

/// Each of `who` comes to know every technique named.
fn teach(sim: &mut Sim, who: &[PermanentId], techniques: &[&str]) {
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if who.contains(&p.id) {
            for t in techniques {
                p.learn(technique(t), 1_000.0, p.id, 1.0, now);
            }
        }
    }
}

/// Household `h` has reeds enough to weave of and wood to burn: a scene that begins with cut reeds
/// turns on nobody's sickle.
fn cut_reeds(sim: &mut Sim, h: PermanentId) {
    let (reeds, wood) = (good("core:good/thatch"), good("core:good/firewood"));
    set(sim, h, &[(reeds, 2_000.0), (wood, 3_000.0)]);
}

/// Every settlement lives by household from the next midnight on.
fn by_household(sim: &mut Sim) {
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
}

/// Lives up to `days` days, stopping at the first midnight `done` says to; whether it did.
fn live(sim: &mut Sim, days: u32, mut done: impl FnMut(&mut Sim) -> bool) -> bool {
    (0..days).any(|_| {
        sim.advance_to_midnight().expect("advances");
        done(sim)
    })
}

/// The works those of household `h` last chose for a want of theirs that it would serve.
fn done_for_a_want(sim: &Sim, h: PermanentId) -> BTreeSet<usize> {
    let hh = sim.people().household(h).expect("them");
    let people = hh.members.iter().filter_map(|m| sim.people().person(*m));
    people
        .flat_map(|p| &p.receipts)
        .filter(|r| r.chosen.terms.iter().any(|t| t.reason == Reason::Served))
        .map(|r| usize::from(r.chosen.def))
        .collect()
}

#[test]
fn a_family_dresses_itself_from_cut_reeds_and_again_when_that_is_worn_out() {
    let garment = good(GARMENT);
    for resolved in [false, true] {
        let mut sim = world(quick(), 3, 30);
        let (h, grown) = a_household(&sim);
        teach(&mut sim, &grown, &CRAFTS);
        feed(&mut sim, h, 800.0);
        cut_reeds(&mut sim, h);
        if resolved {
            by_household(&mut sim);
        }
        let mut worked = BTreeSet::new();
        let dressed = live(&mut sim, 150, |sim| {
            worked.extend(done_for_a_want(sim, h));
            held(sim, h, garment) >= 1.0
        });
        let has = held(&sim, h, garment);
        assert!(dressed, "{has} of a garment, by household: {resolved}");
        for id in STEPS {
            assert!(worked.contains(&activity(id)), "{id}: {resolved}");
        }
        // Lying there, half of it is worn out in a year.
        let year = sim.now().plus_minutes(365 * MINUTES_PER_DAY);
        let (params, goods) = (&sim.rules().people, &sim.rules().catalog.goods);
        let hh = sim.people().household(h).expect("them");
        let left = stores_now(hh, year, params, goods)[garment];
        assert!((left - has / 2.0).abs() < 0.01 * has, "{left} of {has}");
        // Three years on, an eighth of all they wear is left, and they make more.
        let blanket = good(BLANKET);
        let worn = [garment, blanket].map(|g| (g, held(&sim, h, g) / 8.0));
        set(&mut sim, h, &worn);
        feed(&mut sim, h, 800.0);
        let before = made(&sim, h, garment);
        let again = live(&mut sim, 150, |sim| held(sim, h, garment) >= 1.0);
        assert!(again, "by household: {resolved}");
        assert!(made(&sim, h, garment) - before > 0.5);
    }
}

#[test]
fn a_family_short_of_food_makes_nothing_to_wear() {
    let wares = ["yarn", "cloth", "garment", "blanket"].map(|x| good(&format!("later:good/{x}")));
    for resolved in [false, true] {
        let mut sim = world(quick(), 3, 30);
        let (h, grown) = a_household(&sim);
        teach(&mut sim, &grown, &CRAFTS);
        cut_reeds(&mut sim, h);
        if resolved {
            by_household(&mut sim);
        }
        // A month's food each midnight, and the harvest most of a year away: for nobody of the
        // settlement is it safe, so nobody asks for cloth either.
        let short = |sim: &mut Sim| {
            for x in households(sim) {
                feed(sim, x, 30.0);
            }
            let hh = sim.people().household(h).expect("them");
            assert!(!hh.members.is_empty());
            assert_eq!(done_for_a_want(sim, h), BTreeSet::new());
            false
        };
        short(&mut sim);
        live(&mut sim, 60, short);
        for g in wares {
            assert_eq!(made(&sim, h, g), 0.0, "{g}, by household: {resolved}");
        }
    }
}

/// The garments a family that weaves begins with where another is to buy one of it: more than it
/// keeps for itself, by what one more is worth to it and costs it there.
const GARMENTS: f64 = 60.0;

#[test]
fn a_family_that_cannot_weave_buys_a_garment_for_no_more_than_it_is_worth_to_it() {
    let garment = good(GARMENT);
    let weaving = CRAFTS.map(technique);
    for resolved in [false, true] {
        let mut sim = world(quick(), 3, 30);
        let (h, _) = a_household(&sim);
        let hh = sim.people().household(h).expect("them");
        let settlement = hh.settlement.expect("settled");
        // A neighbour who weaves has more than it wears, and little to eat.
        let seller = households(&sim)
            .into_iter()
            .find(|&x| x != h && sim.people().household(x).expect("them").members.len() > 1)
            .expect("a neighbour");
        let weavers: Vec<PermanentId> = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| p.household == seller && p.age_years(sim.now()) >= 15.0)
            .map(|(_, p)| p.id)
            .collect();
        teach(&mut sim, &weavers, &CRAFTS);
        set(&mut sim, seller, &[(garment, GARMENTS)]);
        feed(&mut sim, seller, 30.0);
        // Weaving takes a fifth of its hours here, so garments are cheap to them: they keep many
        // apiece, and have more than they wear only past those.
        let keeps = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, seller))[garment];
        assert!(keeps + 2.0 < GARMENTS, "they keep {keeps} of {GARMENTS}");
        feed(&mut sim, h, 800.0);
        cut_reeds(&mut sim, h);
        if resolved {
            by_household(&mut sim);
        }
        let worth = sim
            .with_ctx_for_tests(|pop, ctx| pop.next_worth_for_tests(ctx, h, garment))
            .expect("a good for a want");
        assert!(worth > 0.0);
        let bought = live(&mut sim, 90, |sim| held(sim, h, garment) > 0.0);
        assert!(bought, "nothing bought, by household: {resolved}");
        let hh = sim.people().household(h).expect("them");
        let knows = |t: &usize| {
            let who = |m: &PermanentId| sim.people().person(*m).is_some_and(|p| p.knows(*t));
            hh.members.iter().any(who)
        };
        assert!(!weaving.iter().all(knows), "they came to weave");
        assert_eq!(made(&sim, h, garment), 0.0);
        let market = sim.people().market(settlement).expect("a market");
        let sale = |t: &&Trade| t.buyer == h && usize::from(t.good) == garment;
        let trade = *market.recent.iter().find(sale).expect("a sale");
        // What they gave, by the hours it costs them to come by it. Those hours are asked at the
        // day's end and moved a little since the sale.
        let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h));
        let an_hour = costs[usize::from(trade.payment)].expect("a cost");
        let gave = an_hour * f64::from(trade.paid);
        let most = worth * f64::from(trade.units);
        assert!(gave > 0.0 && gave <= 1.05 * most, "{gave} h for {most} h");
    }
}

/// The content at its full hours, but for nobody making a little of what they have never had to see
/// what it is good for.
fn full() -> &'static ContentRegistry {
    static FULL: OnceLock<ContentRegistry> = OnceLock::new();
    FULL.get_or_init(|| {
        let mut c = content().clone();
        c.people.params.knowledge.trying.curious_share = 0.0;
        c
    })
}

/// Household `h` has more than twice every tool it keeps, so it takes none in payment, and no terms
/// in tools stand before those in grain.
fn well_found(sim: &mut Sim, h: PermanentId) {
    let goods = &content().catalog.goods;
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
    let tools: Vec<(usize, f64)> = (0..goods.len())
        .filter(|&g| goods[g].tool.is_some() && goods[g].id != GARMENT && keep[g] > 0.0)
        .map(|g| (g, 2.0 * keep[g] + 1.0))
        .collect();
    set(sim, h, &tools);
}

/// A weaver's garments at full hours, and a neighbour with grain for them.
struct Shop {
    sim: Sim,
    /// The largest family, that cannot weave and has food for 800 days, and its grown members.
    buyer: PermanentId,
    grown: Vec<PermanentId>,
    seller: PermanentId,
    /// The seller's terms for a garment in grain.
    row: Offer,
    /// The loads those come to.
    loads: u32,
}

fn a_garment_for_grain() -> Shop {
    let (garment, grain) = (good(GARMENT), good("core:good/grain"));
    let mut sim = world(full(), 3, 30);
    let (buyer, grown) = a_household(&sim);
    let seller = households(&sim)
        .into_iter()
        .find(|&x| x != buyer && sim.people().household(x).expect("them").members.len() > 1)
        .expect("a neighbour");
    let weavers = sim
        .people()
        .household(seller)
        .expect("them")
        .members
        .clone();
    teach(&mut sim, &weavers, &CRAFTS);
    set(&mut sim, seller, &[(garment, GARMENTS)]);
    feed(&mut sim, seller, 30.0);
    feed(&mut sim, buyer, 800.0);
    well_found(&mut sim, seller);
    let rows =
        sim.with_ctx_for_tests(|pop, ctx| pop.terms_for_tests(ctx, seller, &[(garment, 5.0)]));
    let row = *rows
        .iter()
        .find(|o| usize::from(o.payment) == grain)
        .unwrap_or_else(|| {
            let takes = sim.with_ctx_for_tests(|pop, ctx| pop.takes_for_tests(ctx, seller));
            let goods = &content().catalog.goods;
            let named: Vec<_> = takes.iter().map(|t| (&goods[t.0].id, t.1)).collect();
            panic!("no terms for grain: {rows:?} of {named:?}")
        });
    let carry = sim.rules().people.household.carry_kg;
    let loads = loads_for(f64::from(row.price), carry);
    assert!(loads > 1, "{} kg of grain for a garment", row.price);
    let mut shop = Shop {
        sim,
        buyer,
        grown,
        seller,
        row,
        loads,
    };
    put_up(&mut shop.sim, seller, row);
    shop
}

/// Loads of `carry` kilograms that `kg` goes in, prices being kept to a few places.
fn loads_for(kg: f64, carry: f64) -> u32 {
    (kg / carry - 1e-4).ceil().max(1.0) as u32
}

/// `row` is all that is offered, at the door of `seller`: what each reviews is not the matter.
fn put_up(sim: &mut Sim, seller: PermanentId, row: Offer) {
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.offers.clear();
        if x.id == seller {
            x.offers.push(row);
        }
    }
}

/// A payment is carried, not refused (plan §9): at full hours a garment costs more grain than one
/// person carries, and is bought for no more than it is worth, the grain walked over load by load,
/// in either kind of day. Before, no terms for grain were posted.
#[test]
fn a_family_buys_a_garment_for_more_grain_than_one_person_carries() {
    let (garment, grain) = (good(GARMENT), good("core:good/grain"));
    for resolved in [false, true] {
        let Shop {
            mut sim,
            buyer,
            seller,
            row,
            loads,
            ..
        } = a_garment_for_grain();
        let carry = sim.rules().people.household.carry_kg;
        let hh = sim.people().household(buyer).expect("them");
        let settlement = hh.settlement.expect("settled");
        let worth = sim
            .with_ctx_for_tests(|pop, ctx| pop.next_worth_for_tests(ctx, buyer, garment))
            .expect("a good for a want");
        let deal = sim
            .with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, buyer, Some(seller)));
        assert!(
            deal.is_some_and(|(g, units, saves)| g == garment && units == 1.0 && saves > 0.0),
            "{deal:?} at {row:?}, worth {worth} h"
        );
        // Lived by the minute, the loads of each trip of theirs to that door.
        let mut walked = BTreeSet::new();
        let bought = if resolved {
            by_household(&mut sim);
            live(&mut sim, 90, |sim| {
                put_up(sim, seller, row);
                held(sim, buyer, garment) > 0.0
            })
        } else {
            let activities = &sim.rules().catalog.activities;
            let trade = activities
                .iter()
                .position(|a| a.behavior == Behavior::Trade)
                .expect("trading");
            (0..90 * MINUTES_PER_DAY).any(|_| {
                sim.advance_minutes(1).expect("advances");
                if sim.now().minutes() % MINUTES_PER_DAY == 0 {
                    put_up(&mut sim, seller, row);
                }
                let mut out = 0;
                for (_, p) in sim.people().people.iter() {
                    if p.household == buyer
                        && usize::from(p.act.def) == trade
                        && p.act.target == Target::Household(seller)
                    {
                        walked.insert(loads_carried(&p.act.steps));
                        let to_come = &p.act.steps[usize::from(p.act.step)..];
                        out += u32::from(to_come.iter().any(|s| matches!(s, Step::Work { .. })));
                    }
                }
                assert!(out <= 1, "{out} of them carry the same payment at once");
                held(&sim, buyer, garment) > 0.0
            })
        };
        assert!(bought, "nothing bought, by household: {resolved}");
        assert_eq!(made(&sim, buyer, garment), 0.0);
        let market = sim.people().market(settlement).expect("a market");
        let sale = |t: &&Trade| t.buyer == buyer && usize::from(t.good) == garment;
        let trade = *market.recent.iter().find(sale).expect("a sale");
        assert_eq!(usize::from(trade.payment), grain);
        let paid = f64::from(trade.paid);
        assert_eq!(loads_for(paid, carry), loads, "{paid} kg");
        if !resolved {
            assert!(walked.contains(&loads), "{walked:?} loads, for {loads}");
        }
        let sold = sim.people().terms_weighed.sold_of(garment);
        assert!(sold.loads >= 2 * sold.deals, "{sold:?}");
        // What they gave, by the hours it costs them to come by it, asked at the day's end.
        let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, buyer));
        let gave = costs[grain].expect("a cost") * paid;
        let most = worth * f64::from(trade.units);
        assert!(gave > 0.0 && gave <= 1.05 * most, "{gave} h for {most} h");
    }
}

/// One of a household carries such a payment at a time: while one is on the way with it, nobody
/// else of theirs sets out with the same loads, though within two days one does where nobody is.
#[test]
fn no_two_of_a_household_carry_the_same_payment_at_once() {
    for on_the_way in [false, true] {
        let Shop {
            mut sim,
            buyer,
            grown,
            seller,
            loads,
            ..
        } = a_garment_for_grain();
        assert!(grown.len() > 1, "{} grown", grown.len());
        let activities = &sim.rules().catalog.activities;
        let trade = activities
            .iter()
            .position(|a| a.behavior == Behavior::Trade)
            .expect("trading");
        if on_the_way {
            // Held at the first of its walks: what was planned for them is of an older version.
            let door = |h: PermanentId| sim.people().household(h).expect("them").home;
            let there = Step::Walk { to: door(seller) };
            let back = Step::Walk { to: door(buyer) };
            let mut steps = [there, back].repeat(loads as usize - 1);
            steps.extend([there, Step::Work { minutes: 30 }, back]);
            for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
                if p.id == grown[0] {
                    p.act.def = trade as u16;
                    p.act.target = Target::Household(seller);
                    p.act.steps = steps.clone();
                    p.act.step = 0;
                    p.act.version = p.act.version.wrapping_add(1);
                }
            }
        }
        let others = &grown[usize::from(on_the_way)..];
        let sets_out = (0..2 * MINUTES_PER_DAY).any(|_| {
            sim.advance_minutes(1).expect("advances");
            sim.people().people.iter().any(|(_, p)| {
                others.contains(&p.id)
                    && usize::from(p.act.def) == trade
                    && loads_carried(&p.act.steps) > 1
            })
        });
        assert_eq!(sets_out, !on_the_way);
    }
}

/// Each load is a walk there and back: taken next door, refused where the walks cost more than the
/// garment is worth beyond its price though one walk would not, and where they outlast the light.
#[test]
fn several_loads_are_taken_next_door_and_not_far_off_or_late() {
    let garment = good(GARMENT);
    let Shop {
        mut sim,
        buyer,
        seller,
        loads,
        ..
    } = a_garment_for_grain();
    let deal = sim
        .with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, buyer, Some(seller)))
        .expect("a deal at the door");
    let saves = deal.2;
    assert!(saves.is_finite() && saves > 0.0, "{saves} h");
    let mut would = |walk: f64, light: f64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.purchase_for_tests(ctx, buyer, walk, light))
    };
    let taken = Some((garment, seller, loads));
    // The walk at which every load's walks come to what it saves.
    let far = saves * 60.0 / f64::from(2 * loads);
    assert_eq!(would(0.99 * far, f64::INFINITY), taken);
    assert_eq!(would(1.01 * far, f64::INFINITY), None);
    // A walk of a sixteenth of that, with the light for it all and a minute less.
    let near = far / 16.0;
    let walks = 2.0 * near * f64::from(loads);
    assert_eq!(would(near, walks), taken);
    assert_eq!(would(near, walks - 1.0), None);
}

/// Goods change hands at the last load's coming: one who has walked for fewer than the payment
/// weighs has moved nothing, and with them all buys.
#[test]
fn a_trip_short_of_a_load_moves_no_goods() {
    let (garment, grain) = (good(GARMENT), good("core:good/grain"));
    let Shop {
        mut sim,
        buyer,
        grown,
        seller,
        loads,
        ..
    } = a_garment_for_grain();
    let door = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("them").home;
    let there = Step::Walk {
        to: door(&sim, seller),
    };
    let back = Step::Walk {
        to: door(&sim, buyer),
    };
    let grain_before = held(&sim, buyer, grain);
    for carried in 1..=loads {
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if p.id == grown[0] {
                let mut steps = [there, back].repeat(carried as usize - 1);
                steps.extend([there, Step::Work { minutes: 30 }, back]);
                p.act.steps = steps;
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.settle_for_tests(ctx, buyer, seller, grown[0]));
        let gave = grain_before - held(&sim, buyer, grain);
        if carried < loads {
            assert_eq!((held(&sim, buyer, garment), gave), (0.0, 0.0), "{carried}");
        } else {
            assert_eq!(held(&sim, buyer, garment), 1.0);
            assert!(gave > 0.0);
        }
    }
}

/// A heavy payment takes the place of no light one: a seller short of firewood, clay, timber and
/// food posts every term whose least lot goes in one load that it posted before, first and in the
/// order it had them, and the heavier after, the fewest loads first.
#[test]
fn a_seller_short_of_much_posts_every_term_of_one_load_it_did_before() {
    let mut sim = world(full(), 3, 30);
    let (h, grown) = a_household(&sim);
    teach(&mut sim, &grown, &CRAFTS);
    let core = |x: &str| good(&format!("core:good/{x}"));
    let short = ["firewood", "clay", "timber"].map(|x| (core(x), 0.0));
    set(&mut sim, h, &short);
    feed(&mut sim, h, 5.0);
    // Tools are taken too: a quern and a spear, but wanted less than the wood and the food, as they
    // have a little more than they keep of them, and no other, as they have more than twice that.
    well_found(&mut sim, h);
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
    let some = ["quern", "spear"].map(|x| (core(x), 1.25 * keep[core(x)]));
    assert!(some.iter().all(|x| x.1 > 0.0));
    set(&mut sim, h, &some);
    let wares = [good(GARMENT), good(BLANKET), core("sickle"), core("axe")];
    let offered = wares.map(|g| (g, 3.0));
    let (takes, rows) = sim.with_ctx_for_tests(|pop, ctx| {
        (
            pop.takes_for_tests(ctx, h),
            pop.terms_for_tests(ctx, h, &offered),
        )
    });
    let carry = sim.rules().people.household.carry_kg;
    let goods = &content().catalog.goods;
    // No coin was ever struck here: a kilogram of all it takes weighs one, and a tool what it is
    // made of.
    let coin = core("coin");
    assert!(takes.len() > 4 && takes.iter().all(|t| t.0 != coin));
    let loads = |p: usize, price: f64| {
        let kg = full().catalog.piece_kg[p];
        loads_for(price * if kg > 0.0 { kg } else { 1.0 }, carry)
    };
    // What of `p`, the next of which is worth `next` hours, is worth `ask` hours, a little at a
    // time, until they would take no more of it: none, then. Food they are far short of.
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
    let price_in = |(p, next): (usize, f64), ask: f64| {
        if goods[p].kcal_per_kg > 0.0 {
            return Some(ask / next);
        }
        let (has, keeps) = (held(&sim, h, p), keep[p]);
        let whole = next / (keeps / has).min(1.0);
        let (mut paid, mut left) = (0.0, ask);
        let part = ask / next / 1e5;
        while left > 0.0 {
            left -= part * whole * (keeps / (has + paid + 0.5 * part)).min(1.0);
            paid += part;
            if keeps < 0.5 * (has + paid) {
                return None;
            }
        }
        Some(paid)
    };
    let (mut heavier, mut behind) = (0, 0);
    for g in wares {
        let of_it: Vec<&Offer> = rows.iter().filter(|o| usize::from(o.good) == g).collect();
        let ask = f64::from(of_it.first().expect("terms").ask_h);
        let fits = |t: (usize, f64)| {
            let p = t.0;
            let whole = |price: f64| goods[p].tool.is_none() || price >= 0.5;
            p != g && price_in(t, ask).is_some_and(|x| whole(x) && loads(p, x) == 1)
        };
        let before = takes.iter().copied().filter(|&t| fits(t));
        let before: Vec<usize> = before.map(|t| t.0).take(4).collect();
        let now: Vec<(usize, u32)> = of_it
            .iter()
            .map(|o| usize::from(o.payment))
            .zip(of_it.iter().map(|o| f64::from(o.price)))
            .map(|(p, price)| (p, loads(p, price)))
            .collect();
        assert!(now.len() <= 4);
        for o in &of_it {
            let p = usize::from(o.payment);
            let taken = *takes.iter().find(|t| t.0 == p).expect("they take it");
            let (posted, worth) = (f64::from(o.price), price_in(taken, ask).expect("wanted"));
            assert!((posted / worth - 1.0).abs() < 1e-3, "{posted} for {worth}");
        }
        let light: Vec<usize> = now.iter().filter(|x| x.1 == 1).map(|x| x.0).collect();
        assert_eq!(light, before, "{}: {now:?}", goods[g].id);
        assert!(now.is_sorted_by_key(|x| x.1), "{now:?}");
        // Something heavier they would have before a light one, and it comes after for its weight.
        let load = |t: &(usize, f64)| price_in(*t, ask).map_or(0, |x| loads(t.0, x));
        let asked: Vec<u32> = takes.iter().filter(|t| t.0 != g).map(load).collect();
        let last = asked.iter().rposition(|&x| x == 1).unwrap_or(0);
        behind += u32::from(asked[..last].iter().any(|&x| x > 1));
        heavier += asked.iter().filter(|&&x| x > 1).count();
    }
    assert!(heavier > 0, "nothing it takes is heavier than a load");
    assert!(
        behind > 0,
        "nothing heavy would have come before a light one"
    );
    // Of what they have to spare themselves, some is offered for four things that go in one load
    // each, and heavier terms had no place: the count says so.
    sim.people_mut_for_tests().terms_weighed = Default::default();
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, h));
    let count = &sim.people().terms_weighed;
    let (&(g, p), _) = count.no_place.iter().next().expect("one left no place");
    let hh = sim.people().household(h).expect("them");
    let of_it: Vec<&Offer> = hh.offers.iter().filter(|o| o.good == g).collect();
    assert!(of_it.len() == 4 && of_it.iter().all(|o| o.payment != p));
}

/// Every good asked for in payment is still wanted once it is paid, and weighs what it is made of. A
/// weaver short of food who has the tools they keep, and no more, asks for a garment no more of any
/// tool than leaves them at twice that, and takes grain for it; before, they asked for a score of
/// sickles, and for nothing to eat (plan §9, "What is asked for in payment is worth its price to the
/// seller"). A thing that costs a tool or so is sold for one as it was. Whatever they sell, a price
/// in a tool is as many of it as are worth the ask to them, each worth less than the one before.
#[test]
fn a_family_asks_for_no_more_of_a_tool_than_it_would_still_want() {
    let goods = &content().catalog.goods;
    let mut sim = world(full(), 3, 30);
    let (h, grown) = a_household(&sim);
    teach(&mut sim, &grown, &CRAFTS);
    feed(&mut sim, h, 30.0);
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
    let kept: Vec<(usize, f64)> = (0..goods.len())
        .filter(|&g| goods[g].tool.is_some() && goods[g].id != GARMENT && keep[g] > 0.0)
        .map(|g| (g, keep[g]))
        .collect();
    set(&mut sim, h, &kept);
    // The garment, a hoe, and every other tool, so that some cost what one tool more is worth and
    // some what several are.
    let hoe = good("core:good/hoe");
    let mut offered = vec![(good(GARMENT), 3.0), (hoe, 3.0)];
    offered.extend(kept.iter().map(|x| (x.0, 3.0)).filter(|x| x.0 != hoe));
    let (keep, rows, takes) = sim.with_ctx_for_tests(|pop, ctx| {
        (
            pop.keep_for_tests(ctx, h),
            pop.terms_for_tests(ctx, h, &offered),
            pop.takes_for_tests(ctx, h),
        )
    });
    let of = |g: usize| rows.iter().filter(move |o| usize::from(o.good) == g);
    let tool = |o: &&Offer| goods[usize::from(o.payment)].tool.is_some();
    let mut dearer = 0;
    for o in rows.iter().filter(tool) {
        let p = usize::from(o.payment);
        // They hold what they keep, so the next is worth its whole, and one after `x` more as
        // much less as they then hold more than they keep: summed a little at a time.
        let next = takes.iter().find(|t| t.0 == p).expect("they take it").1;
        let (price, parts) = (f64::from(o.price), 10_000);
        let part = price / f64::from(parts);
        let worth: f64 = (0..parts)
            .map(|i| next * keep[p] / (keep[p] + (f64::from(i) + 0.5) * part) * part)
            .sum();
        let ask = f64::from(o.ask_h);
        assert!((worth / ask - 1.0).abs() < 1e-4, "{worth} h paid for {ask}");
        dearer += u32::from(price > 1.2 * ask / next);
        let after = held(&sim, h, p) + f64::from(o.price);
        let (name, of_it) = (&goods[p].id, &goods[usize::from(o.good)].id);
        assert!(
            after <= 2.0 * keep[p] + 1e-6,
            "{} of {name} for {of_it}: {after} with what they have, and they keep {}",
            o.price,
            keep[p]
        );
    }
    assert!(dearer > 0, "nothing costs more than the first is worth");
    let garment: Vec<&Offer> = of(offered[0].0).collect();
    let to_eat = |o: &&&Offer| goods[usize::from(o.payment)].kcal_per_kg > 0.0;
    assert!(garment.iter().any(|o| to_eat(&o)), "{garment:?}");
    assert!(of(offered[1].0).any(|o| tool(&o)), "a hoe for no tool");
}

/// Everything counted by the piece that can be carried off weighs something, by what its recipe
/// takes: nothing is authored for it.
#[test]
fn a_tool_weighs_what_goes_into_it() {
    let catalog = &full().catalog;
    let kg = |id: &str| catalog.piece_kg[good(id)];
    for (g, d) in catalog.goods.iter().enumerate() {
        let made = catalog.recipes.iter();
        let made = made.flat_map(|r| &r.outputs).any(|o| o.0 == g);
        match &d.tool {
            Some(t) if !t.fixed && made => {
                assert!(catalog.piece_kg[g] > 0.0, "{} weighs nothing", d.id);
            }
            None if d.store.is_none() => assert_eq!(catalog.piece_kg[g], 0.0, "{}", d.id),
            _ => {}
        }
    }
    // A flake and its haft; a stone; cloth and the cord that sews it; metal, its charcoal burned.
    assert!((kg("core:good/sickle") - 0.8).abs() < 1e-9);
    assert!((kg("core:good/quern") - 30.0).abs() < 1e-9);
    assert!((kg(GARMENT) - 0.71).abs() < 1e-9);
    assert!((kg("core:good/iron_hoe") - 1.8).abs() < 1e-9);
}

/// The sections of two worlds that differ, but for the one that names the world.
fn differing(a: &Sim, b: &Sim) -> Vec<String> {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(&b)
        .filter(|(x, y)| x.tag != persist::SECTION_META && (x.tag != y.tag || x.bytes != y.bytes))
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

#[test]
fn a_want_nobody_knows_how_to_meet_changes_no_life() {
    // Nobody tries at anything: what goes unmet is a trouble people try at (`trying.rs`).
    let mut with = content().clone();
    let k = &mut with.people.params.knowledge;
    (k.w_try, k.trying.w_least) = (0.0, 0.0);
    for t in &mut with.catalog.techniques {
        t.answers = Answers::default();
    }
    let mut without = with.clone();
    without.catalog.effects.wants.clear();
    without.catalog.effects.goods.clear();
    for resolved in [false, true] {
        let [mut a, mut b] = [&with, &without].map(|c| {
            let mut sim = world(c, 3, 30);
            // Their food safe, so that they want all they can.
            for h in households(&sim) {
                feed(&mut sim, h, 800.0);
            }
            if resolved {
                by_household(&mut sim);
            }
            sim
        });
        let (h, _) = a_household(&a);
        let unmet = a.with_ctx_for_tests(|pop, ctx| pop.unmet_hours_for_tests(ctx, h, 0));
        assert!(unmet > 0.0, "they want nothing");
        for day in 0..40 {
            a.advance_to_midnight().expect("advances");
            b.advance_to_midnight().expect("advances");
            let none: Vec<String> = Vec::new();
            assert_eq!(differing(&a, &b), none, "day {day}, {resolved}");
        }
    }
}

#[test]
fn a_family_saved_with_its_cloth_half_made_goes_on_alike() {
    let (yarn, garment) = (good("later:good/yarn"), good(GARMENT));
    for resolved in [false, true] {
        let mut sim = world(quick(), 3, 30);
        let (h, grown) = a_household(&sim);
        teach(&mut sim, &grown, &CRAFTS);
        feed(&mut sim, h, 800.0);
        cut_reeds(&mut sim, h);
        if resolved {
            by_household(&mut sim);
        }
        let begun = live(&mut sim, 100, |sim| held(sim, h, yarn) > 0.0);
        assert!(begun, "nothing spun, by household: {resolved}");
        assert!(held(&sim, h, garment) < 1.0);
        let dir = tempfile::tempdir().expect("tempdir");
        let saves =
            commons_persist::SaveDir::create(dir.path().join("w"), civ_schema::SAVE_EXTENSION)
                .expect("dir");
        let kind = commons_persist::SaveKind::Manual;
        let saved = persist::save(&mut sim, &saves, kind, "mid").expect("saves");
        let mut loaded = persist::load(&saved.path, quick()).expect("loads");
        // How a settlement's days are lived is set anew by whoever loads.
        loaded.set_household_resolved(sim.household_resolved().clone());
        let none: Vec<String> = Vec::new();
        assert_eq!(differing(&sim, &loaded), none, "as saved, {resolved}");
        let dressed = live(&mut sim, 100, |sim| {
            loaded.advance_to_midnight().expect("advances");
            assert_eq!(differing(sim, &loaded), none, "{resolved}");
            held(sim, h, garment) >= 1.0
        });
        assert!(dressed, "by household: {resolved}");
    }
}

#[test]
fn soap_is_boiled_to_be_clean_by_those_with_fat_and_ash_and_food() {
    let boiling = activity("later:activity/boil_soap");
    let (tallow, ash) = (good("core:good/tallow"), good("core:good/ash"));
    // Of three hundred choices of one who could, in the morning at home, how many were to boil some
    // for themselves.
    let chosen = |days: f64| {
        // Tallow for the work alone, so that its cost turns on no hunting.
        let mut content = content().clone();
        for r in &mut content.catalog.recipes {
            if r.outputs.first().is_some_and(|o| o.0 == tallow) {
                r.inputs.clear();
            }
        }
        let mut sim = world(&content, 3, 30);
        let to = (9 * 60 - sim.now().minute_of_day()).rem_euclid(MINUTES_PER_DAY);
        sim.advance_minutes(to).expect("advances");
        let (h, grown) = a_household(&sim);
        let knows = ["core:technique/lamps", "later:technique/soap_boiling"];
        teach(&mut sim, &grown[..1], &knows);
        feed(&mut sim, h, days);
        let lamp = good("core:good/fat_lamp");
        let wood = good("core:good/firewood");
        set(
            &mut sim,
            h,
            &[(tallow, 5.0), (ash, 5.0), (lamp, 3.0), (wood, 900.0)],
        );
        // There is more ash in its heap, so that it knows what ash costs.
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == h {
                x.midden.ash_kg = 20.0;
            }
        }
        let mut times = 0;
        for _ in 0..300 {
            sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, grown[0]));
            let p = sim.people().person(grown[0]).expect("them");
            let c = &p.receipts.back().expect("a receipt").chosen;
            if usize::from(c.def) == boiling {
                assert!(c.terms.iter().any(|t| t.reason == Reason::Served));
                times += 1;
            }
        }
        times
    };
    assert!(chosen(800.0) > 0, "nobody boiled any in 300 choices");
    assert_eq!(chosen(30.0), 0);
}

#[test]
fn the_pages_say_who_goes_without_what_they_want_and_what_meets_it() {
    let mut sim = world(content(), 3, 30);
    let (h, _) = a_household(&sim);
    let hh = sim.people().household(h).expect("them");
    let (at_home, settlement) = (hh.members.len(), hh.settlement.expect("settled"));
    let all: usize = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement))
        .map(|(_, x)| x.members.len())
        .sum();
    assert!(at_home >= 3 && all > at_home, "{at_home} of {all}");
    let told = |sim: &Sim, subject: FactSubject, id: PermanentId, want: &str| -> Row {
        let key = format!("want.later:want/{want}");
        let rows = rows(sim, subject, id.get()).expect("rows");
        rows.into_iter().find(|r| r.key == key).expect("a want")
    };
    let here = |sim: &Sim, want: &str| {
        [
            told(sim, FactSubject::Household, h, want),
            told(sim, FactSubject::Settlement, settlement, want),
        ]
    };
    let none = here(&sim, "warmth_and_dress");
    for (row, people) in none.iter().zip([at_home, all]) {
        assert_eq!(row.value, format!("0 of {people}"));
        assert_eq!(row.unit, "people");
        assert!(row.why.contains("nothing held there"), "{}", row.why);
    }
    // A garment for one of them and a blanket between two more.
    set(&mut sim, h, &[(good(GARMENT), 1.0), (good(BLANKET), 1.0)]);
    let some = here(&sim, "warmth_and_dress");
    for (row, people) in some.iter().zip([at_home, all]) {
        assert_eq!(row.value, format!("3 of {people}"));
        let by = &row.why;
        assert!(by.contains("garment 1") && by.contains("blanket 1"), "{by}");
    }
    // Soap for more than there are serves nobody twice, and no neighbour.
    set(&mut sim, h, &[(good(SOAP), 100.0)]);
    let clean = here(&sim, "cleanliness");
    assert_eq!(clean[0].value, format!("{at_home} of {at_home}"));
    assert_eq!(clean[1].value, format!("{at_home} of {all}"));
}

/// Three years of a village whose grown people weave from the start, beside the same village where
/// nobody does: what each made to wear and to wash with, how many are served, and how it ate; how
/// many families had a chance to buy a garment, month by month, how many were sold and for how many
/// kilograms, and how many stand unsold (plan §9, "A payment is carried, not refused"). A reading
/// for the tuning of the wants' hours, which asserts nothing: a village that makes none is an
/// answer too.
#[test]
#[ignore = "three years of a village, taught and untaught, in three worlds: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored wants::three_years --nocapture"]
fn three_years_of_a_village_taught_weaving_and_of_the_same_untaught() {
    let wares = [GARMENT, BLANKET, SOAP].map(good);
    let grain = good("core:good/grain");
    for seed in [5, 6, 7] {
        for taught in [false, true] {
            let mut sim = world(content(), seed, 60);
            let now = sim.now();
            if taught {
                let people = sim.people().people.iter().map(|(_, p)| p);
                let grown = people.filter(|p| p.age_years(now) >= 15.0);
                let who: Vec<PermanentId> = grown.map(|p| p.id).collect();
                teach(&mut sim, &who, &CRAFTS);
            }
            by_household(&mut sim);
            let mut hungry = Vec::new();
            let mut chances = Vec::new();
            for month in 1..=36 {
                sim.advance_minutes(MINUTES_PER_DAY * 365 / 12)
                    .expect("advances");
                let (could, spare) = sim.with_ctx_for_tests(|pop, ctx| {
                    let beyond = pop.means_of_families(ctx, wares[0], None);
                    let spare: f64 = beyond.iter().map(|f| f.spare).sum();
                    (pop.chances_of(ctx, wares[0]), spare)
                });
                chances.push(could.worth_it);
                let (pop, day) = (sim.people(), sim.now().day_index());
                let homes: Vec<&Household> = pop.households.iter().map(|(_, h)| h).collect();
                let share: f64 = homes.iter().map(|h| h.tallies.hungry(day)).sum();
                hungry.push(share / homes.len().max(1) as f64);
                if month % 12 != 0 {
                    continue;
                }
                let ever = |flow: Flow, g: usize| {
                    let here: f64 = homes.iter().map(|h| h.flows.get(flow, g)).sum();
                    here + pop.flows_gone.get(flow, g)
                };
                let made = wares.map(|g| ever(Flow::Made, g));
                let people = pop.people.iter().count();
                let died = pop.records.values().filter(|r| r.died.is_some()).count();
                let known = CRAFTS.map(|t| {
                    let t = technique(t);
                    pop.people.iter().filter(|(_, p)| p.knows(t)).count()
                });
                let served: Vec<String> = sim
                    .land()
                    .settlements
                    .iter()
                    .filter_map(|s| rows(&sim, FactSubject::Settlement, s.id.get()).ok())
                    .flatten()
                    .filter(|r| r.key.starts_with("want."))
                    .map(|r| format!("{} {}", r.label, r.value))
                    .collect();
                println!(
                    "seed {seed}, taught {taught}, year {}: {people} people, {died} died; knowing \
                     {known:?}; garments, blankets, soap made {made:.1?}; {served:?}; grain got \
                     {:.0} kg; hungry share by month {:.2?}",
                    month / 12,
                    ever(Flow::Got, grain),
                    &hungry[month - 12..],
                );
                let count = &pop.terms_weighed;
                let sold = count.sold_of(wares[0]);
                println!(
                    "  families with a chance of a garment by month {:?}, now {could:?}; sold {:.1} \
                     for {:.0} kg, unsold {spare:.1}; rows refused for weight {}",
                    &chances[month - 12..],
                    sold.units,
                    sold.paid_kg,
                    count.refused_rows(),
                );
            }
        }
    }
}
