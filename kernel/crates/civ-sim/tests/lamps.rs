//! Lamps (M10b slice DU; ADR-0034 §9): work at home after dark by lamplight burns the lamp's
//! fuel by the hour and wears the lamp; work in daylight burns none; and once a lamp has been
//! lit, the dark shortens sight where no lamp's light falls.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim};

fn content() -> &'static ContentRegistry {
    static C: OnceLock<ContentRegistry> = OnceLock::new();
    C.get_or_init(|| {
        civ_content::load(
            &civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("root"),
        )
        .registry
        .expect("content")
    })
}

fn world() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Lampwick".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

fn index(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect(id)
}

/// An adult of some household, by household and person.
fn adult(sim: &Sim) -> (PermanentId, PermanentId) {
    let now = sim.now();
    sim.people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let p = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, p))
        })
        .expect("an adult")
}

#[test]
fn work_at_home_after_dark_burns_the_lamps_tallow_and_none_in_daylight() {
    let worked = |end_minute: i64| {
        let mut sim = world();
        let minute = sim.now().minute_of_day();
        sim.advance_minutes((end_minute - minute).rem_euclid(1440) + 1440)
            .expect("advances");
        let (lamp, tallow, clay, wood) = (
            index(&sim, "core:good/fat_lamp"),
            index(&sim, "core:good/tallow"),
            index(&sim, "core:good/clay"),
            index(&sim, "core:good/firewood"),
        );
        let pots = sim
            .rules()
            .catalog
            .activities
            .iter()
            .position(|a| a.id == "core:activity/make_pots")
            .expect("pots");
        let (hh, who) = adult(&sim);
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == hh {
                x.stores[lamp] = 1.0;
                x.stores[tallow] = 1.0;
                x.stores[clay] += 100.0;
                x.stores[wood] += 100.0;
            }
        }
        let held = |sim: &Sim, g: usize| sim.people().household(hh).expect("household").stores[g];
        let before = (held(&sim, tallow), held(&sim, lamp));
        sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, pots, 120));
        (
            before.0 - held(&sim, tallow),
            before.1 - held(&sim, lamp),
            sim.rules().catalog.goods[lamp]
                .tool
                .as_ref()
                .expect("a tool")
                .life_h,
            sim.people().order.lamp_first_lit,
        )
    };
    // Two hours of making pots ending at two in the morning: all in the dark, by lamplight.
    let (burned, worn, life_h, first) = worked(2 * 60);
    assert!((burned - 2.0 * 0.008).abs() < 1e-9, "burned {burned} kg");
    assert!((worn - 2.0 / life_h).abs() < 1e-9, "wore {worn}");
    assert!(first.is_some(), "the world's first lamp lit is remembered");
    // The same ending at one in the afternoon: daylight, no lamp lit.
    let (burned, worn, _, first) = worked(13 * 60);
    assert_eq!((burned, worn, first), (0.0, 0.0, None));
}

/// A household-resolved day lays each repetition of its making within its part, the evening's
/// ending at turning in (ADR-0032 §2): one its shares round past turning in is cut short there,
/// and its lamp burns only for the minutes left it, not for its whole session counted back over
/// the block before it. Until 2026-12-16 an evening's session of two hours and twenty-one
/// minutes, with eighty-four minutes of the evening left, burned tallow for all of them.
#[test]
fn a_household_resolved_session_cut_short_at_turning_in_burns_tallow_only_for_its_minutes() {
    let mut sim = world();
    let (lamp, tallow, clay, wood) = (
        index(&sim, "core:good/fat_lamp"),
        index(&sim, "core:good/tallow"),
        index(&sim, "core:good/clay"),
        index(&sim, "core:good/firewood"),
    );
    let pots = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/make_pots")
        .expect("pots");
    let (hh, who) = adult(&sim);
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[lamp] = 1.0;
            x.stores[tallow] = 1.0;
            x.stores[clay] += 100.0;
            x.stores[wood] += 100.0;
        }
    }
    let held = |sim: &Sim| sim.people().household(hh).expect("household").stores[tallow];
    // Tomorrow's evening, in the dark: 21:00 to turning in at 22:30.
    let midnight = civ_core::SimTime::from_minutes((sim.now().day_index() + 1) * 1440);
    let (nine, half_ten) = (
        midnight.plus_minutes(21 * 60),
        midnight.plus_minutes(22 * 60 + 30),
    );
    // A session of two hours laid whole within the evening burns two hours of tallow.
    let before = held(&sim);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.make_work_within_for_tests(ctx, who, pots, 120, (nine.plus_minutes(-30), half_ten));
    });
    let burned = before - held(&sim);
    assert!((burned - 2.0 * 0.008).abs() < 1e-9, "burned {burned} kg");
    // The same session begun at 21:00 is cut short at 22:30: an hour and a half of tallow.
    let before = held(&sim);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.make_work_within_for_tests(ctx, who, pots, 120, (nine, half_ten));
    });
    let burned = before - held(&sim);
    assert!((burned - 1.5 * 0.008).abs() < 1e-9, "burned {burned} kg");
    // One its shares put after turning in has no minutes of the evening, and burns none.
    let before = held(&sim);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.make_work_within_for_tests(ctx, who, pots, 120, (half_ten, half_ten));
    });
    assert_eq!(before - held(&sim), 0.0);
}

/// In a household-resolved settlement (ADR-0032 §2) a day's making is lived at midnight, and a
/// lamp burns only for the minutes of it that would have fallen after dark.
#[test]
fn a_household_resolved_day_burns_tallow_only_for_making_after_dark() {
    let mut sim = world();
    sim.advance_minutes(2 * 1440).expect("advances");
    sim.advance_to_midnight().expect("advances");
    let settlements: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(settlements);
    burns_tallow_only_for_making_after_dark(&mut sim, 5, 0);
}

/// A day lived by household counts on no light by gas or the wire, as nobody knows at its midnight
/// whether its evening will be served: whoever makes something after dark burns their own tallow,
/// though their home's wire is live. So a day lived later than its midnight, once some homes have
/// been lit, is the day it would have been.
#[test]
fn a_household_resolved_day_counts_no_light_by_the_wire() {
    use civ_land::wire::{Cause, Hookup};
    let mut sim = world();
    sim.advance_minutes(2 * 1440).expect("advances");
    sim.advance_to_midnight().expect("advances");
    let settlements: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(settlements);
    let until = sim.now().plus_minutes(30 * 1440).minutes();
    // Every household's, whether its home is built yet or not: such light is asked after by
    // household.
    let households: Vec<PermanentId> = sim.people().households.iter().map(|(_, x)| x.id).collect();
    let line = sim.allocate_id_for_tests();
    for household in households {
        let building = sim.allocate_id_for_tests();
        sim.land_mut_for_tests().wires.hookups.push(Hookup {
            building,
            household,
            line,
            ask_kw: 0.3,
            cut_off: false,
            lit_until: until,
            cause: Cause::Served,
            asked: 1,
            served: 1,
        });
    }
    // Half an hour's tallow is twice what the days' check lets pass, so unburned it would be seen.
    let dark = burns_tallow_only_for_making_after_dark(&mut sim, 15, 30);
    assert!(dark >= 30, "nobody made much after dark: {dark} minutes");
}

/// Lives days of `sim`, every place of which is lived by household, with a lamp and tallow in every
/// home, until there was making by daylight and a household made for `until_dark` minutes after dark
/// in a day, at most `days`: each day each household's tallow burned is its making after dark. The
/// most minutes a household made after dark in a day.
fn burns_tallow_only_for_making_after_dark(sim: &mut Sim, days: usize, until_dark: i64) -> i64 {
    let (lamp, tallow) = (
        index(sim, "core:good/fat_lamp"),
        index(sim, "core:good/tallow"),
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.stores[lamp] = 1.0;
        x.stores[tallow] = 10.0;
    }
    // Day by day, the tallow burned is the making after dark, until a day has had making by
    // daylight too to tell the two apart.
    let (mut lit_day, mut checked, mut most_dark) = (0i64, 0usize, 0i64);
    for _ in 0..days {
        let before: Vec<(PermanentId, f64)> = sim
            .people()
            .households
            .iter()
            .map(|(_, x)| (x.id, x.stores[tallow]))
            .collect();
        sim.advance_minutes(1440).expect("advances");
        let day = sim.now();
        let catalog = &sim.rules().catalog;
        let latitude = sim.rules().people.latitude_deg;
        let sun = civ_agents::needs::daylight(latitude, civ_land::day_of_year(day.day_index()));
        let by_lamp = |def: u16| {
            catalog.activities.get(usize::from(def)).is_some_and(|a| {
                a.daylight_only
                    && a.behavior == civ_agents::params::Behavior::Make
                    && a.max_walk_minutes == 0
            })
        };
        for (id, had) in before {
            let Some(x) = sim.people().household(id) else {
                continue;
            };
            // The minutes its members' blocks put them making by lamp after sunset.
            let mut dark = 0i64;
            for &m in &x.members {
                for minute in 0..1440i64 {
                    let Some(b) = sim.people().day_block(m, day.plus_minutes(minute)) else {
                        continue;
                    };
                    if by_lamp(b.def) {
                        if minute >= sun.1 {
                            dark += 1;
                        } else {
                            lit_day += 1;
                        }
                    }
                }
            }
            let burned = had - x.stores[tallow];
            let expected = dark as f64 / 60.0 * 0.008;
            assert!(
                (burned - expected).abs() <= 0.002 + 0.1 * expected,
                "household {id:?} burned {burned} kg for {dark} minutes after dark"
            );
            most_dark = most_dark.max(dark);
            checked += 1;
        }
        if lit_day > 0 && most_dark >= until_dark {
            break;
        }
    }
    assert!(checked > 0, "no household lived the day");
    assert!(
        lit_day > 0,
        "nobody made anything by daylight to tell the two apart"
    );
    most_dark
}

/// Sight in the dark (M10b slice DU; ADR-0034 §9): someone awake 20 m from a store sees a taking
/// there at night by day sight until the world has lit a lamp, not once it has, and again where
/// a lamp lit for work lights the place.
#[test]
fn once_a_lamp_is_lit_a_taking_in_the_dark_is_seen_from_nearer_unless_lamplight_falls_there() {
    use civ_agents::person::Step;
    let seen = |lamp_ever: bool, lamplight: bool| -> bool {
        let mut sim = world();
        let minute = sim.now().minute_of_day();
        sim.advance_minutes((23 * 60 - minute).rem_euclid(1440) + 1440)
            .expect("advances");
        {
            let crime = &mut sim.rules_mut_for_tests().expect("rules").people.crime;
            crime.notice_chance = 0.0;
            crime.wake_chance = 0.0;
            if lamplight {
                crime.lit_m = 100_000.0;
            }
        }
        let (lamp, tallow, food) = (
            index(&sim, "core:good/fat_lamp"),
            index(&sim, "core:good/tallow"),
            index(&sim, "core:good/provisions"),
        );
        let axe_making = sim
            .rules()
            .catalog
            .activities
            .iter()
            .position(|a| a.id == "core:activity/make_axe")
            .expect("axe making") as u16;
        let homes: Vec<(PermanentId, (f32, f32), Vec<PermanentId>)> = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
            .map(|(_, x)| (x.id, x.home, x.members.clone()))
            .collect();
        assert!(homes.len() >= 4, "{} households", homes.len());
        let (victim, home, _) = homes[0].clone();
        let (taker, observer, worker) = (homes[1].2[0], homes[2].2[0], homes[3].2[0]);
        let lamp_home = homes[3].1;
        let now = sim.now();
        let pop = sim.people_mut_for_tests();
        if lamp_ever {
            pop.order.lamp_first_lit = Some(now);
        }
        for (_, x) in pop.households.iter_mut() {
            if x.id == victim {
                x.stores[food] += 50.0;
            }
            // The taker's household has nothing to eat, so wants what it can carry.
            if x.id == homes[1].0 {
                x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            }
            if lamplight && x.id == homes[3].0 {
                x.stores[lamp] = 1.0;
                x.stores[tallow] = 1.0;
            }
        }
        for (_, p) in pop.people.iter_mut() {
            p.asleep = !(p.id == taker || p.id == observer || (lamplight && p.id == worker));
            if p.id == observer {
                p.trip = None;
                p.pos = (home.0 + 20.0, home.1);
            }
            if p.id == worker {
                p.trip = None;
                p.pos = lamp_home;
                p.act.def = axe_making;
                p.act.steps = vec![Step::Work { minutes: 300 }];
                p.act.step = 0;
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.take_from_for_tests(ctx, taker, victim));
        let incident = sim.people().order.incidents.last().expect("an incident");
        assert_eq!(incident.outcome, civ_agents::crime::Outcome::Taken);
        incident.seen_by.contains(&observer)
    };
    assert!(
        seen(false, false),
        "day sight in the dark before any lamp is lit"
    );
    assert!(!seen(true, false), "dark sight once one has been");
    assert!(
        seen(true, true),
        "lamplight restores day sight where it falls"
    );
}

/// The world's first lamp lit is saved (schema 179), and a world that never lit one saves none.
#[test]
fn the_first_lamp_lit_is_kept_through_a_save() {
    use civ_sim::persist;
    use commons_persist::{SaveDir, SaveKind};
    let round = |lit: Option<civ_core::time::SimTime>| {
        let mut sim = world();
        sim.people_mut_for_tests().order.lamp_first_lit = lit;
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
        let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
        let path = persist::save(&mut sim, &saves, SaveKind::Manual, "lamp")
            .expect("saves")
            .path;
        persist::load(&path, content())
            .expect("loads")
            .people()
            .order
            .lamp_first_lit
    };
    assert_eq!(round(None), None);
    let at = civ_core::time::SimTime::from_minutes(12_345);
    assert_eq!(round(Some(at)), Some(at));
}

/// The lamp by choice (M10b slice DU, fourth part): a household that knows how to make a lamp,
/// for which an hour lit costs fewer of its hours than the hour of home work it gives, makes
/// one, and then renders tallow to burn in it.
#[test]
fn a_household_that_knows_lamps_makes_one_and_renders_tallow_for_it() {
    let mut sim = world();
    let (hh, _) = adult(&sim);
    let grown: Vec<PermanentId> = {
        let now = sim.now();
        let x = sim.people().household(hh).expect("household");
        x.members
            .iter()
            .copied()
            .filter(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 15.0)
            })
            .collect()
    };
    for &p in &grown {
        // Founders know pottery; lamps is new to them.
        sim.introduce_technique(p, "core:technique/lamps", false)
            .expect("introduced");
    }
    let (lamp, tallow, clay, wood, meat) = (
        index(&sim, "core:good/fat_lamp"),
        index(&sim, "core:good/tallow"),
        index(&sim, "core:good/clay"),
        index(&sim, "core:good/firewood"),
        index(&sim, "core:good/meat"),
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[clay] += 50.0;
            x.stores[wood] += 100.0;
            x.stores[meat] += 100.0;
        }
    }
    let (mut made_lamp, mut rendered) = (false, false);
    for _ in 0..30 {
        sim.advance_minutes(1440).expect("advances");
        let x = sim.people().household(hh).expect("household");
        made_lamp |= x.stores[lamp] > 0.0;
        rendered |= x.stores[tallow] > 0.0;
        if made_lamp && rendered {
            break;
        }
    }
    let x = sim.people().household(hh).expect("household");
    assert!(
        made_lamp && rendered,
        "lamp {made_lamp} ({:.2}), tallow {rendered} ({:.3} kg), meat {:.1} kg, clay {:.1} kg",
        x.stores[lamp],
        x.stores[tallow],
        x.stores[meat],
        x.stores[clay]
    );
}

/// The observer's view of light (wire 1.99): homes lit for work now are counted once the world
/// has lit a lamp, and a person's page says they work by lamplight and how long the fuel lasts.
#[test]
fn the_observer_counts_lit_homes_and_says_who_works_by_lamplight() {
    use civ_agents::person::Step;
    use civ_sim::frames::people::light_words;
    let mut sim = world();
    let minute = sim.now().minute_of_day();
    sim.advance_minutes((23 * 60 - minute).rem_euclid(1440) + 1440)
        .expect("advances");
    let (lamp, tallow) = (
        index(&sim, "core:good/fat_lamp"),
        index(&sim, "core:good/tallow"),
    );
    let axe_making = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/make_axe")
        .expect("axe making") as u16;
    let (hh, who) = adult(&sim);
    let lit = |sim: &Sim| {
        sim.people().lit_homes(
            &sim.rules().catalog,
            &sim.rules().people,
            sim.land(),
            sim.now(),
        )
    };
    assert_eq!(light_words(&sim, who), "", "no lamp held");
    let home = sim.people().household(hh).expect("household").home;
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut() {
        if x.id == hh {
            x.stores[lamp] = 1.0;
            x.stores[tallow] = 0.1;
        }
    }
    for (_, p) in pop.people.iter_mut() {
        if p.id == who {
            p.asleep = false;
            p.trip = None;
            p.pos = home;
            p.act.def = axe_making;
            p.act.steps = vec![Step::Work { minutes: 300 }];
            p.act.step = 0;
        }
    }
    // Until the world has lit a lamp, no home counts as lit.
    assert_eq!(lit(&sim), 0);
    let now = sim.now();
    sim.people_mut_for_tests().order.lamp_first_lit = Some(now);
    assert_eq!(lit(&sim), 1);
    assert_eq!(
        light_words(&sim, who),
        "Working by lamplight at home; their household's fat lamp has tallow for 12 hours"
    );
    // Asleep, they only hold it; with its tallow gone, it has none to burn.
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.asleep = true;
        }
    }
    assert_eq!(lit(&sim), 0);
    assert_eq!(
        light_words(&sim, who),
        "Their household holds a fat lamp, with tallow for 12 hours of light"
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[tallow] = 0.0;
        }
    }
    assert_eq!(
        light_words(&sim, who),
        "Their household holds a fat lamp, with no tallow"
    );
}
