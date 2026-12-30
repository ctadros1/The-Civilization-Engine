//! What a household wants, listed in one place (slice B05): its decision, what it keeps back from
//! sale and the measures read of it all name the same goods, and as many of each. And what a good
//! does beyond being wanted, each effect moving its own number and no other, in a day lived minute
//! by minute and in one resolved by the household.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::effects::{BASELINE_RISK, GoodEffect, Per, Target, Verb, WantDef};
use civ_agents::history::Reason;
use civ_agents::make::SPARE_TOOL;
use civ_agents::market::{Market, Offer};
use civ_agents::params::Behavior;
use civ_agents::person::{KnowSource, Step};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_land::{Field, FieldSoil, FieldStage, HarvestRecord, Party, RectCm};
use civ_sim::{NewWorld, Sim};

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

/// A band of thirty a day after it settled.
fn world() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Worth".to_owned(),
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
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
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
                .is_some_and(|p| p.age_years(now) >= 20.0)
        })
        .collect();
    (hh.id, grown)
}

/// Sets what household `h` holds of each good named, by index.
fn set(sim: &mut Sim, h: PermanentId, kg: &[(usize, f64)]) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = civ_agents::population::stores_now(x, now, &params, &goods);
            x.stores.resize(goods.len(), 0.0);
            x.stores_at = now;
            for &(g, v) in kg {
                x.stores[g] = v;
            }
        }
    }
}

/// `who` comes to know technique `t`.
fn teach(sim: &mut Sim, who: PermanentId, t: usize) {
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.learn(t, 1_000.0, who, 1.0, now);
        }
    }
}

/// Nobody of household `h` has so much as heard of technique `t`.
fn unheard(sim: &mut Sim, h: PermanentId, t: usize) {
    let members = sim.people().household(h).expect("them").members.clone();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            p.knows.retain(|k| usize::from(k.technique) != t);
        }
    }
}

/// `who` hears of technique `t`, no more.
fn hears(sim: &mut Sim, who: PermanentId, t: usize) {
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.hear_of(t, KnowSource::Founder, now);
        }
    }
}

/// Those who found nobody offering good `g` in household `h`'s settlement wanted `units` of it,
/// worth `hours` in all.
fn found_none(sim: &mut Sim, h: PermanentId, g: usize, units: f64, hours: f64) {
    let settlement = sim
        .people()
        .household(h)
        .and_then(|x| x.settlement)
        .expect("settled");
    let (n, day) = (sim.rules().catalog.goods.len(), sim.now().day_index());
    let pop = sim.people_mut_for_tests();
    if !pop.markets.iter().any(|m| m.settlement == settlement) {
        pop.markets.push(Market::new(settlement, n, day));
    }
    pop.markets
        .iter_mut()
        .find(|m| m.settlement == settlement)
        .expect("a market")
        .record_unmet(g, units, hours);
}

#[test]
fn a_household_keeps_the_lamp_it_wants_and_every_caller_lists_the_same() {
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    let (lamp, tallow) = (good("core:good/fat_lamp"), good("core:good/tallow"));
    // Both for the work alone, so that this turns on no hunting and no pit found.
    for r in &mut sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .recipes
    {
        if r.outputs
            .first()
            .is_some_and(|o| o.0 == tallow || o.0 == lamp)
        {
            r.inputs.clear();
        }
    }
    let lists = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| {
            (
                pop.tools_wanted_for_tests(ctx, h),
                pop.keep_for_tests(ctx, h),
            )
        })
    };
    // What nobody in it could make is not wanted, and one held is a spare.
    set(&mut sim, h, &[(lamp, 1.0), (tallow, 5.0)]);
    let (wants, keep) = lists(&mut sim);
    assert_eq!((wants[lamp], keep[lamp]), (0.0, 0.0));
    // Known, one is wanted for its light, and so one is kept.
    let lamps = content()
        .catalog
        .technique_index("core:technique/lamps")
        .expect("lamps");
    teach(&mut sim, grown[0], lamps);
    let (wants, keep) = lists(&mut sim);
    assert_eq!(wants[lamp], 1.0);
    // As many of each tool are kept as are wanted, and the share the next is begun at.
    let goods = &content().catalog.goods;
    for (g, d) in goods.iter().enumerate().filter(|(_, d)| d.tool.is_some()) {
        if wants[g] > 0.0 {
            assert!(keep[g] >= wants[g] + SPARE_TOOL, "{}", d.id);
        }
    }
    assert_eq!(keep[lamp], 1.0 + SPARE_TOOL);
    // So one a little over is not offered to the neighbours, and two more are.
    let offers = |sim: &mut Sim, held: f64| {
        set(sim, h, &[(lamp, held)]);
        sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, h));
        let x = sim.people().household(h).expect("the household");
        x.offers.iter().any(|o| usize::from(o.good) == lamp)
    };
    assert!(!offers(&mut sim, 1.5));
    assert!(offers(&mut sim, 3.5));
    // The decision lists them too: weighing what it might make to sell, it checks what it keeps
    // by its own list against what it would keep asked afresh (`Population::for_sale`).
    set(&mut sim, h, &[(lamp, 1.5)]);
    found_none(&mut sim, h, lamp, 5.0, 500.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, grown[0]));
}

/// Tallow does `amount` of `verb` for whoever holds a kilogram of it, in this world alone.
fn tallow_does(sim: &mut Sim, verb: Verb, target: Target, amount: f64) {
    let good = good("core:good/tallow");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.catalog.effects.goods = vec![GoodEffect {
        good,
        verb,
        target,
        amount,
        quality: 1.0,
    }];
}

/// Every household holds a kilogram of tallow.
fn hand_out_tallow(sim: &mut Sim) {
    let tallow = good("core:good/tallow");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.stores[tallow] = 1.0;
    }
}

fn activity(id: &str) -> usize {
    let list = &content().catalog.activities;
    list.iter().position(|a| a.id == id).expect(id)
}

/// To the middle of the next morning.
fn to_morning(sim: &mut Sim) {
    let to = (9 * 60 - sim.now().minute_of_day()).rem_euclid(MINUTES_PER_DAY);
    sim.advance_minutes(to).expect("advances");
}

#[test]
fn a_good_that_speeds_making_speeds_it_alike_in_either_kind_of_day() {
    let pots = activity("core:activity/make_pots");
    let (pot, clay, wood) = (
        good("core:good/pot"),
        good("core:good/clay"),
        good("core:good/firewood"),
    );
    let recipe = content().catalog.activities[pots].recipe.expect("a recipe");
    // What a session of three hours made, none of it spent on setting up.
    let worked = |on: usize, amount: f64, resolved: bool| {
        let mut sim = world();
        to_morning(&mut sim);
        let (h, grown) = a_household(&sim);
        tallow_does(&mut sim, Verb::Work, Target::Activity(on), amount);
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.catalog.recipes[recipe].session_h = 0.0;
        set(&mut sim, h, &[(clay, 200.0), (wood, 900.0), (pot, 0.0)]);
        hand_out_tallow(&mut sim);
        let now = sim.now();
        sim.with_ctx_for_tests(|pop, ctx| {
            if resolved {
                // As a household-resolved day enacts a session, within a part of the day.
                let part = (now, now.plus_minutes(6 * 60));
                pop.make_work_within_for_tests(ctx, grown[0], pots, 180, part);
            } else {
                pop.make_work_for_tests(ctx, grown[0], pots, 180);
            }
        });
        let made = sim.people().household(h).expect("the household").stores[pot];
        assert!(made > 0.0);
        made
    };
    for resolved in [false, true] {
        let plain = worked(pots, 1e-12, resolved);
        let faster = worked(pots, 0.5, resolved);
        assert!(
            (faster - 1.5 * plain).abs() < 1e-6 * plain,
            "{faster} pots for {plain}"
        );
        // Help at something else is none here.
        let other = worked(activity("core:activity/cut_reeds"), 0.5, resolved);
        assert!((other - plain).abs() < 1e-6 * plain);
    }
}

#[test]
fn a_session_is_planned_by_the_same_pace_it_is_worked_at() {
    let lamp = good("core:good/fat_lamp");
    let making = activity("core:activity/make_fat_lamp");
    let recipe = content().catalog.activities[making]
        .recipe
        .expect("a recipe");
    // The minutes planned for one lamp, and how much of one they make.
    let planned = |amount: f64| {
        let mut sim = world();
        to_morning(&mut sim);
        let (h, grown) = a_household(&sim);
        let who = grown[0];
        let lamps = content()
            .catalog
            .technique_index("core:technique/lamps")
            .expect("lamps");
        teach(&mut sim, who, lamps);
        tallow_does(&mut sim, Verb::Work, Target::Activity(making), amount);
        let tallow = good("core:good/tallow");
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        for (i, r) in rules.catalog.recipes.iter_mut().enumerate() {
            if i == recipe {
                (r.unit_h, r.session_h, r.max_units) = (2.0, 0.0, 1.0);
            }
            if i == recipe || r.outputs.first().is_some_and(|o| o.0 == tallow) {
                r.inputs.clear();
            }
        }
        // Nothing else to do but rest, and time enough in one session for a slow hand's whole lamp:
        // a potter of founding skill may work at half the pace of a practised one.
        for (i, a) in rules.catalog.activities.iter_mut().enumerate() {
            if i == making {
                a.max_minutes = 480;
            } else if a.behavior != Behavior::Rest {
                a.behavior = Behavior::Study;
            }
        }
        set(&mut sim, h, &[(lamp, 0.0)]);
        hand_out_tallow(&mut sim);
        let minutes = (0..100)
            .find_map(|_| {
                sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, who));
                let p = sim.people().person(who).expect("them");
                (usize::from(p.act.def) == making).then(|| {
                    p.act
                        .steps
                        .iter()
                        .find_map(|s| match s {
                            Step::Work { minutes } => Some(*minutes),
                            _ => None,
                        })
                        .expect("a session")
                })
            })
            .expect("they set about a lamp");
        sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, making, minutes));
        let made = sim.people().household(h).expect("the household").stores[lamp];
        (f64::from(minutes), made)
    };
    let (plain, one) = planned(1e-12);
    let (faster, same) = planned(1.0);
    assert!((faster - plain / 2.0).abs() <= 1.5, "{faster} for {plain}");
    assert!(
        (one - same).abs() < 0.02 * one,
        "{same} of a lamp for {one}"
    );
}

/// A small ripe field of household `h`'s beside its home, its ground holding `supply_n` kilograms
/// of nitrogen a hectare for the crop.
fn ripe_field(sim: &mut Sim, h: PermanentId, supply_n: f32) -> PermanentId {
    let id = sim.allocate_id_for_tests();
    let (now, day) = (sim.now(), sim.now().day_index());
    let home = sim.people().household(h).expect("the household").home;
    let index = sim.rules().people.farm.crop;
    let crop = sim.rules().catalog.crops[index].clone();
    let field = Field {
        id,
        household: h,
        holder: Party::Household(h),
        lease: None,
        rect: RectCm {
            x: (home.0 * 100.0) as i32 - 1_000,
            y: (home.1 * 100.0) as i32 - 1_000,
            w: 2_000,
            h: 2_000,
        },
        crop: index as u16,
        stage: FieldStage::Sown,
        stage_since: now,
        work_h: 0.0,
        tended_h: (crop.tend_h_per_ha * 0.04) as f32,
        ground: 1.0,
        clear_h_per_ha: 0.0,
        broken: true,
        sown_day: day - i64::from(crop.grow_days),
        sown_share: 1.0,
        sheaves_kg: 0.0,
        home_kg: 0.0,
        harvests: 0,
        water_mm: 0.0,
        need_mm: 0.0,
        got_mm: 0.0,
        soil: FieldSoil {
            fast_n: 50.0,
            slow_n: 1_000.0,
            supply_n,
            record: Vec::new(),
        },
        last_flood_depth_cm: 0,
        submerged_days: 0,
        reserved: None,
        left_by: None,
    };
    sim.land_mut_for_tests().fields.push(field);
    sim.people_mut_for_tests().forget_views();
    id
}

#[test]
fn what_helps_a_season_and_what_feeds_the_ground_each_raise_the_harvest_it_holds_back() {
    // What the field gave a hectare, and the nitrogen its fast pool gained by the harvest.
    let harvest =
        |supply_n: f32, verb: Verb, amount: f64, resolved: bool| -> (HarvestRecord, f64) {
            let mut sim = world();
            let index = sim.rules().people.farm.crop;
            tallow_does(&mut sim, verb, Target::Crop(index), amount);
            let rules = sim.rules_mut_for_tests().expect("rules of its own");
            // It loses nothing standing, nor for the day it was sown on.
            let crop = &mut rules.catalog.crops[index];
            (crop.standing_loss_per_day, crop.late_sowing_loss_per_day) = (0.0, 0.0);
            let (h, _) = a_household(&sim);
            let field = ripe_field(&mut sim, h, supply_n);
            if resolved {
                let settlement = sim.land().settlements[0].id;
                sim.set_household_resolved([settlement]);
            }
            for _ in 0..14 {
                hand_out_tallow(&mut sim);
                sim.advance_to_midnight().expect("advances");
                let f = sim
                    .land()
                    .fields
                    .iter()
                    .find(|f| f.id == field)
                    .expect("the field");
                if let Some(&r) = f.soil.record.last() {
                    return (r, f64::from(f.soil.fast_n) - 50.0);
                }
            }
            panic!("the field was not reaped");
        };
    let crop = {
        let c = content();
        c.catalog.crops[c.people.params.farm.crop].clone()
    };
    let near = |a: f64, b: f64| assert!((a - b).abs() < 0.02 * b, "{a} for {b}");
    let none = 1e-12;
    for resolved in [false, true] {
        // On ground that holds nothing back, the season does.
        let (plain, _) = harvest(10_000.0, Verb::Season, none, resolved);
        let (helped, _) = harvest(10_000.0, Verb::Season, 0.5, resolved);
        let (fed, _) = harvest(10_000.0, Verb::Soil, 20.0, resolved);
        near(
            f64::from(helped.kg_per_ha),
            1.5 * f64::from(plain.kg_per_ha),
        );
        near(f64::from(fed.kg_per_ha), f64::from(plain.kg_per_ha));
        // On poor ground the soil does, and what is added to its nitrogen grows grain as the
        // rest of it does: three times what there was, three times the grain, no more.
        let (poor, _) = harvest(5.0, Verb::Season, 0.5, resolved);
        let (richer, gained) = harvest(5.0, Verb::Soil, 10.0, resolved);
        assert_eq!(poor.limit, civ_land::Limit::Soil);
        near(f64::from(richer.kg_per_ha), 3.0 * f64::from(poor.kg_per_ha));
        // What the crop took up and nobody carried off goes back to the ground, as ever.
        let grown = f64::from(richer.kg_per_ha);
        let straw = crop.straw.map_or(0.0, |(_, kg)| kg);
        let up = grown * crop.crop_n;
        let off = (grown * (crop.grain_n + straw * crop.straw_n)).min(up);
        assert!(up <= 15.0, "no more taken up than there was: {up} kg");
        assert!(
            (gained - (up - off)).abs() < 0.01 * up.max(1.0),
            "{gained} kg went back for {}",
            up - off
        );
    }
}

#[test]
fn a_good_against_illness_and_accident_spares_its_holders_in_either_kind_of_day() {
    // Who is left of the band after a day on which most would die.
    let left = |risk: &str, resolved: bool| {
        let mut sim = world();
        if resolved {
            let settlement = sim.land().settlements[0].id;
            sim.set_household_resolved([settlement]);
        }
        sim.advance_to_midnight().expect("advances");
        tallow_does(&mut sim, Verb::Health, Target::Risk(risk.to_owned()), 1e9);
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let m = &mut rules.people.mortality;
        // Nine in ten of a band of thirty, so that half of it left is no matter of luck.
        (m.siler.c, m.hunger_ratio_at_half) = (800.0, 1.0);
        hand_out_tallow(&mut sim);
        let before = sim.people().people.iter().count();
        sim.advance_to_midnight().expect("advances");
        (before, sim.people().people.iter().count())
    };
    for resolved in [false, true] {
        let (before, after) = left(BASELINE_RISK, resolved);
        assert!(after >= before, "{after} of {before}: nobody died");
        let (before, after) = left("some other risk", resolved);
        assert!(after < before / 2, "{after} of {before} left");
    }
}

/// In this world alone the fat lamp gives no light but comfort, which every person wants
/// `hours` a year, and half of it is worn out in a year; it is made by hand of nothing, ten hours
/// the piece, by those who know lamps.
fn a_comfort(sim: &mut Sim, hours: f64) -> usize {
    let lamp = good("core:good/fat_lamp");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    let catalog = &mut rules.catalog;
    catalog.goods[lamp].light = None;
    catalog.goods[lamp].half_life_days = 365.0;
    for r in &mut catalog.recipes {
        if r.outputs.first().is_some_and(|o| o.0 == lamp) {
            r.inputs.clear();
            (r.unit_h, r.session_h) = (10.0, 0.0);
        }
    }
    catalog.effects.wants = vec![WantDef {
        id: "test:want/comfort".to_owned(),
        name: "Comfort".to_owned(),
        hours_per_year: hours,
        per: Per::Person,
        needs: Vec::new(),
    }];
    catalog.effects.goods = vec![GoodEffect {
        good: lamp,
        verb: Verb::Serve,
        target: Target::Want(0),
        amount: 1.0,
        quality: 1.0,
    }];
    lamp
}

/// Household `h` holds food for years (`true`) or none at all.
fn feed(sim: &mut Sim, h: PermanentId, well: bool) {
    let goods = &content().catalog.goods;
    let mut food: Vec<(usize, f64)> = (0..goods.len())
        .filter(|&g| goods[g].kcal_per_kg > 0.0)
        .map(|g| (g, 0.0))
        .collect();
    if well {
        food.push((good("core:good/grain"), 100_000.0));
    }
    set(sim, h, &food);
}

fn lamps() -> usize {
    content()
        .catalog
        .technique_index("core:technique/lamps")
        .expect("lamps")
}

#[test]
fn what_meets_a_want_is_wanted_while_it_is_worth_its_cost_and_food_is_safe() {
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    let people = sim.people().household(h).expect("them").members.len() as f64;
    let lamp = a_comfort(&mut sim, 1_000.0);
    let read = |sim: &mut Sim, held: f64| {
        set(sim, h, &[(lamp, held)]);
        sim.with_ctx_for_tests(|pop, ctx| {
            (
                pop.tools_wanted_for_tests(ctx, h)[lamp],
                pop.keep_for_tests(ctx, h)[lamp],
                pop.next_worth_for_tests(ctx, h, lamp).expect("a comfort"),
            )
        })
    };
    feed(&mut sim, h, true);
    unheard(&mut sim, h, lamps());
    // Neither held, heard of by any of them, offered nor ever sold here: not looked at.
    let (wanted, keep, worth) = read(&mut sim, 0.0);
    assert_eq!((wanted, keep), (0.0, 0.0));
    // Worth a year of its hours, halving each year as it does: 1,000 x ln 2 / ln 2.
    assert!((worth - 1_000.0).abs() < 1e-6, "{worth}");
    teach(&mut sim, grown[0], lamps());
    assert_eq!(read(&mut sim, 0.0).0, 1.0);
    // What is held counts first: one more than it is wanted while someone goes without, and
    // another round of them is worth less.
    let (wanted, keep, worth) = read(&mut sim, people - 1.0);
    assert_eq!((wanted, keep), (people, people + SPARE_TOOL));
    assert!((worth - 1_000.0).abs() < 1e-6, "{worth}");
    let (_, _, again) = read(&mut sim, people);
    assert!(again > 0.0 && again < 0.6 * worth, "{again} after {worth}");
    // Short of food, no more is wanted, and what is held is kept.
    feed(&mut sim, h, false);
    assert_eq!(read(&mut sim, 0.0), (0.0, 0.0, 0.0));
    let (wanted, keep, worth) = read(&mut sim, 1.0);
    assert_eq!(worth, 0.0);
    assert!(wanted > 0.0 && keep < 1.0 && keep > 0.8, "{keep} kept");
    assert_eq!(civ_agents::make::tool_need(wanted, 1.0), 0.0);
    // A want too faint for ten hours' work gets nothing made for it, and what serves nobody new
    // is spare.
    a_comfort(&mut sim, 1.0);
    feed(&mut sim, h, true);
    assert_eq!(read(&mut sim, 0.0).0, 0.0);
    let (wanted, keep, _) = read(&mut sim, people + 3.0);
    assert_eq!(civ_agents::make::tool_need(wanted, people + 3.0), 0.0);
    assert!(keep > people - 1.0 && keep < people, "{keep} for {people}");
}

#[test]
fn what_meets_a_want_is_made_for_it_and_by_nobody_short_of_food() {
    let making = activity("core:activity/make_fat_lamp");
    // Of three hundred choices of one who could make it, in the morning at home, the reasons of
    // those that were to.
    let chosen = |hours: f64, fed: bool| {
        let mut sim = world();
        to_morning(&mut sim);
        let (h, grown) = a_household(&sim);
        teach(&mut sim, grown[0], lamps());
        let lamp = a_comfort(&mut sim, hours);
        feed(&mut sim, h, fed);
        set(&mut sim, h, &[(lamp, 0.0)]);
        let mut whys = Vec::new();
        for _ in 0..300 {
            sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, grown[0]));
            let p = sim.people().person(grown[0]).expect("them");
            let receipt = p.receipts.back().expect("a receipt");
            let terms = &receipt.chosen.terms;
            assert!(fed || terms.iter().all(|t| t.reason != Reason::Served));
            if usize::from(receipt.chosen.def) == making {
                whys.push(terms.iter().map(|t| t.reason).collect::<Vec<_>>());
            }
        }
        whys
    };
    let whys = chosen(1_000.0, true);
    assert!(!whys.is_empty(), "nobody made any in 300 choices");
    for w in &whys {
        assert!(
            w.contains(&Reason::Served) && !w.contains(&Reason::Tools),
            "{w:?}"
        );
    }
    // Not by those whose food is short, however much they want it, nor for a want worth less
    // than the work.
    assert!(chosen(2_000.0, false).is_empty());
    assert!(chosen(1.0, true).is_empty());
}

#[test]
fn one_who_cannot_make_what_meets_a_want_buys_it_for_no_more_than_its_worth() {
    let mut sim = world();
    let (h, _) = a_household(&sim);
    let seller = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x.id)
        .find(|&x| x != h)
        .expect("a neighbour");
    // Worth half an hour of their work, so that firewood pays for it.
    let lamp = a_comfort(&mut sim, 0.5);
    let wood = good("core:good/firewood");
    unheard(&mut sim, h, lamps());
    // What they would buy of the neighbour, asking `price` of firewood for one, and what it saves.
    let deal = |sim: &mut Sim, price: f64, fed: bool| {
        feed(sim, h, fed);
        set(sim, h, &[(lamp, 0.0), (wood, 2_000.0)]);
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            x.offers.clear();
            if x.id == seller {
                x.offers.push(Offer {
                    good: u16::try_from(lamp).expect("a good"),
                    payment: u16::try_from(wood).expect("a good"),
                    price: price as f32,
                    units: 3.0,
                    ask_h: 0.01,
                });
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| {
            // Wanted by all who ask what it wants, or by none.
            let wants = pop.tools_wanted_for_tests(ctx, h)[lamp];
            let keep = pop.keep_for_tests(ctx, h)[lamp];
            assert_eq!(keep, if fed { wants + SPARE_TOOL } else { 0.0 });
            let worth = pop.next_worth_for_tests(ctx, h, lamp).expect("a comfort");
            (worth, pop.neighbours_deal_for_tests(ctx, h, Some(seller)))
        })
    };
    let (worth, cheap) = deal(&mut sim, 0.1, true);
    assert!((worth - 0.5).abs() < 1e-9, "{worth}");
    let (g, units, saves) = cheap.expect("a bargain");
    assert_eq!((g, units), (lamp, 1.0));
    // Never worth more than its worth to one who cannot make it, let alone without limit.
    assert!(saves > 0.0 && saves < worth, "{saves} of {worth}");
    let limit = 0.1 * worth / (worth - saves);
    assert!(limit < 1_500.0, "they hold what it is worth: {limit} kg");
    assert!(deal(&mut sim, limit * 0.99, true).1.is_some());
    assert!(deal(&mut sim, limit * 1.01, true).1.is_none());
    // Nor at any price while food is short.
    assert!(deal(&mut sim, 0.1, false).1.is_none());
}

#[test]
fn one_who_has_only_heard_of_what_meets_a_want_is_known_to_want_it() {
    // What household `h` puts on record of it at its review, and what it is worth to it.
    let asked = |heard: bool, fed: bool| {
        let mut sim = world();
        let (h, grown) = a_household(&sim);
        let lamp = a_comfort(&mut sim, 100.0);
        unheard(&mut sim, h, lamps());
        if heard {
            hears(&mut sim, grown[0], lamps());
        }
        feed(&mut sim, h, fed);
        set(&mut sim, h, &[(lamp, 0.0)]);
        let pop = sim.people_mut_for_tests();
        pop.markets.clear();
        for (_, x) in pop.households.iter_mut() {
            x.offers.clear();
        }
        let worth = sim.with_ctx_for_tests(|pop, ctx| {
            assert_eq!(pop.own_costs_for_tests(ctx, h)[lamp], None);
            let worth = pop.next_worth_for_tests(ctx, h, lamp);
            pop.review_offers_for_tests(ctx, h);
            worth.expect("a comfort")
        });
        let settlement = sim.people().household(h).and_then(|x| x.settlement);
        let market = sim.people().market(settlement.expect("settled"));
        (worth, market.and_then(|m| m.unmet_worth(lamp)))
    };
    let (worth, unmet) = asked(true, true);
    let unmet = unmet.expect("a want on record");
    assert!((unmet - worth).abs() < 1e-6 * worth, "{unmet} for {worth}");
    // Not by one who never heard of it, nor by one short of food.
    assert_eq!(asked(false, true).1, None);
    assert_eq!(asked(true, false).1, None);
}

#[test]
fn what_others_want_is_made_to_sell_by_one_who_has_enough() {
    let making = activity("core:activity/make_fat_lamp");
    let mut sim = world();
    to_morning(&mut sim);
    let (h, grown) = a_household(&sim);
    let people = sim.people().household(h).expect("them").members.len() as f64;
    teach(&mut sim, grown[0], lamps());
    // Too little for another round of them at home, and four wanted next door for far more.
    let lamp = a_comfort(&mut sim, 5.0);
    feed(&mut sim, h, true);
    set(&mut sim, h, &[(lamp, people)]);
    found_none(&mut sim, h, lamp, 4.0, 400.0);
    let mut whys = Vec::new();
    for _ in 0..300 {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, grown[0]));
        let p = sim.people().person(grown[0]).expect("them");
        let chosen = &p.receipts.back().expect("a receipt").chosen;
        if usize::from(chosen.def) == making {
            whys.push(chosen.terms.iter().map(|t| t.reason).collect::<Vec<_>>());
        }
    }
    assert!(!whys.is_empty(), "nobody made any to sell in 300 choices");
    for w in &whys {
        assert!(
            w.contains(&Reason::ForSale) && !w.contains(&Reason::Served),
            "{w:?}"
        );
    }
}

#[test]
fn a_want_goes_unmet_by_those_it_leaves_without_and_only_while_food_is_safe() {
    let mut sim = world();
    let (h, _) = a_household(&sim);
    let people = sim.people().household(h).expect("them").members.len() as f64;
    let lamp = a_comfort(&mut sim, 300.0);
    let mut unmet = |held: f64, fed: bool| {
        feed(&mut sim, h, fed);
        set(&mut sim, h, &[(lamp, held)]);
        sim.with_ctx_for_tests(|pop, ctx| pop.unmet_hours_for_tests(ctx, h, 0))
    };
    assert!((unmet(0.0, true) - 300.0 * people).abs() < 1e-6);
    assert!((unmet(people - 1.0, true) - 300.0).abs() < 1e-6);
    assert_eq!(unmet(people, true), 0.0);
    assert_eq!(unmet(0.0, false), 0.0);
}

#[test]
fn a_little_of_what_nobody_there_has_is_made_to_see_what_it_is_good_for() {
    let burning = activity("core:activity/burn_charcoal");
    let (coal, wood) = (good("core:good/charcoal"), good("core:good/firewood"));
    let technique = content()
        .catalog
        .technique_index("core:technique/charcoal_burning")
        .expect("charcoal");
    // Of three hundred choices of one of a household that knows charcoal burning and no other
    // craft, those to burn some, and why.
    let chosen = |curious: f64, held: f64, burnt_lately: bool| {
        let mut sim = world();
        to_morning(&mut sim);
        let (h, grown) = a_household(&sim);
        let members = sim.people().household(h).expect("them").members.clone();
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if members.contains(&p.id) {
                p.knows.clear();
            }
        }
        teach(&mut sim, grown[0], technique);
        {
            let people = &mut sim.rules_mut_for_tests().expect("rules of its own").people;
            people.knowledge.trying.curious_share = curious;
            // As likely to take up anything worth doing as anything else.
            people.decision.min_temperature = 1e6;
            people.decision.w_effort = 0.0;
        }
        feed(&mut sim, h, true);
        set(&mut sim, h, &[(coal, held), (wood, 3_000.0)]);
        if burnt_lately {
            let day = sim.now().day_index();
            for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
                if x.id == h {
                    x.tallies.worked(day, burning as u16, 2.0);
                }
            }
        }
        let mut whys = Vec::new();
        for _ in 0..300 {
            sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, grown[0]));
            let p = sim.people().person(grown[0]).expect("them");
            let c = &p.receipts.back().expect("a receipt").chosen;
            if usize::from(c.def) == burning {
                whys.push(c.terms.iter().map(|t| t.reason).collect::<Vec<_>>());
            }
        }
        whys
    };
    let whys = chosen(1.0, 0.0, false);
    assert!(!whys.is_empty(), "nobody burnt any in 300 choices");
    for w in &whys {
        assert!(w.contains(&Reason::Curiosity), "{w:?}");
    }
    // Not by the incurious, nor where some lies at home, nor again so soon.
    assert!(chosen(0.0, 0.0, false).is_empty());
    assert!(chosen(1.0, 1.0, false).is_empty());
    assert!(chosen(1.0, 0.0, true).is_empty());
}
