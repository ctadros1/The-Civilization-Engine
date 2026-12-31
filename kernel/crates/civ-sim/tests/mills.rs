//! Water mills set by choice (M10a slice DR, third part; ADR-0033 §5-6): a household whose people
//! know the water mill and have lately ground flour by hand weighs the hours a wheel would save
//! against digging a headrace and building the wheel, sets one where a race along a reach near
//! home leaves the wheel a fall, digs the race as a ditch is dug, and only then grinds cheaper;
//! when it weighed one is saved; and a household that knows no water way never weighs one.
//! What a mill is worth (breadth first, slice B29) is reckoned at low water, by the flour its
//! owner's people grind and by the toll of the neighbours who would come.
//! A household near a neighbour's working mill carries its grain there and grinds it for a toll
//! (the fourth part), and weighs a mill of its own against that. It does so however its days are
//! lived, and for no longer than it gains by (breadth first, slice B29).

use civ_agents::ledger::Channel;
use civ_agents::person::{Step, Target};
use civ_agents::population::{
    DRIVE_HOURS, DriveBy, DriveDay, MillReckoning, MillTrips, MillWeighed,
};
use civ_agents::tallies::{LOOK_DAYS, Season, Tallies, season_of};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::earth::EarthKind;
use civ_sim::frames::facts::rows;
use civ_sim::{NewWorld, Sim, persist};
use civ_world::{Lake, WATER_LAKE, WATER_RIVER};
use commons_persist::{SaveDir, SaveKind};
use std::{path::Path, sync::OnceLock};

const DAY: i64 = 1440;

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

/// A village of seed 3 as it is founded.
fn founded() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Millrace".to_owned(),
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

/// A lived village of seed 3, forty days on.
fn village() -> Sim {
    let mut sim = founded();
    sim.advance_minutes(40 * DAY).expect("advances");
    sim
}

fn good(sim: &Sim, id: &str) -> usize {
    let id = format!("core:good/{id}");
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect("a good")
}

/// Each household with a grown member, and that member.
fn grown(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    let now = sim.now();
    sim.people()
        .households
        .iter()
        .filter_map(|(_, h)| {
            let who = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, who))
        })
        .collect()
}

/// `who` comes to know the ways named, but those they know already.
fn learn(sim: &mut Sim, who: PermanentId, ways: &[&str]) {
    for t in ways {
        let t = format!("core:technique/{t}");
        let i = sim.rules().catalog.technique_index(&t).expect(&t);
        if !sim.people().person(who).is_some_and(|p| p.knows(i)) {
            sim.introduce_technique(who, &t, false).expect("introduced");
        }
    }
}

/// The water mill and the ways it is come to by.
const MILL_WAYS: [&str; 3] = ["rotary_quern", "jointed_frame", "water_wheel"];

/// The looks, a week apart, that a year's grinding is read from: ninety days and one more.
const LOOKS: u16 = 13;

/// Leaves `household` with `hours` of grinding by hand and no other work in its memory, over
/// `looks` weeks.
fn ground(sim: &mut Sim, household: PermanentId, hours: f32, looks: u16) {
    let season = season_of(sim.now().day_index());
    let mut kinds = sim.rules().catalog.activities.iter();
    let by = kinds.position(|a| a.id == "core:activity/grind_grain");
    let by = by.expect("grinding by hand") as u16;
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.tallies = Tallies {
                season,
                now: Season {
                    hours: vec![(by, hours)],
                    looks,
                    ..Season::default()
                },
                last: Season::default(),
            };
        }
    }
}

/// Every household's people but `household`'s ground for `hours` hours lately.
fn others_ground(sim: &mut Sim, household: PermanentId, hours: f32) {
    for (h, _) in grown(sim) {
        if h != household {
            ground(sim, h, hours, LOOKS);
        }
    }
}

/// So many hours over the looks that they would eat no more flour than those make: a year's flour
/// is reckoned at what they could eat.
const ALL_THEY_EAT: f32 = 1000.0;

/// What `household`, one of whose people knows the water mill, finds when it weighs one now.
fn weighs(sim: &mut Sim, household: PermanentId) -> MillWeighed {
    sim.with_ctx_for_tests(|pop, ctx| pop.weigh_mill_for_tests(ctx, household))
        .expect("it knows the way")
}

/// The mill `household` reckons when it weighs one now.
fn reckoned(sim: &mut Sim, household: PermanentId) -> MillReckoning {
    let w = weighs(sim, household);
    *w.reckoning().unwrap_or_else(|| panic!("no mill: {w}"))
}

/// `household`, by a fall it could use, has ground so much lately as makes `kg` a year, whatever its
/// people's pace.
fn grinds(sim: &mut Sim, household: PermanentId, kg: f64) {
    let few = 20.0;
    ground(sim, household, few, LOOKS);
    let read = reckoned(sim, household).own_kg;
    ground(sim, household, (f64::from(few) * kg / read) as f32, LOOKS);
}

/// Every river carries `m3s` over a mean year.
fn carry(sim: &mut Sim, m3s: f32) {
    for r in &mut sim.map_mut_for_tests().reaches {
        r.discharge_m3s = m3s;
    }
}

/// Makes the ground level about every river and lake but for a fall of two metres in a river near
/// the home of `household`, whose people know the water mill, where it would set one as it is now:
/// with all the flour it can eat ground by hand and plenty of water. The river's reach and the first
/// of its cells below the fall; `None` where no such place would do. Only weighed, never lived: the
/// rest of the world keeps the ground it was made with.
fn a_fall_for(sim: &mut Sim, household: PermanentId) -> Option<(usize, usize)> {
    let x = sim.people().household(household)?;
    let (home, settlement) = (x.home, x.settlement?);
    let hearth = hearth(sim, settlement);
    ground(sim, household, ALL_THEY_EAT, LOOKS);
    let map = sim.map().clone();
    let far = |c: u32, p: (f32, f32)| {
        let at = |v: u32| (v as f32 + 0.5) * map.cell_size_m;
        (at(c % map.width) - p.0).hypot(at(c / map.width) - p.1)
    };
    // Clear of the hearth, so that another mill may stand there.
    let mut near = Vec::new();
    for (r, reach) in map.reaches.iter().enumerate() {
        for (i, &c) in reach.cells.iter().enumerate().skip(1) {
            let river = map.water[c as usize] == WATER_RIVER;
            if river && far(c, home) < 350.0 && far(c, hearth) > 80.0 {
                near.push((far(c, home), r, i));
            }
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, r, i) in near {
        let level = sim.map_mut_for_tests();
        level.elevation.fill(100.0);
        for lake in &mut level.lakes {
            lake.level_m = 100.0;
        }
        for reach in &mut level.reaches {
            (reach.discharge_m3s, reach.width_m) = (2.0, 4.0);
        }
        for &c in &map.reaches[r].cells[i..] {
            level.elevation[c as usize] = 98.0;
        }
        if matches!(weighs(sim, household), MillWeighed::Begun(_)) {
            return Some((r, i));
        }
    }
    None
}

/// Where settlement `s` has its hearth.
fn hearth(sim: &Sim, s: PermanentId) -> (f32, f32) {
    let s = sim.land().settlements.iter().find(|x| x.id == s);
    s.expect("a settlement").hearth_m
}

/// A village on level ground, all of whose homes know the water mill, by a river that falls two
/// metres near one of them ([`a_fall_for`]): the world, that household, one of its people, and the
/// fall. It has ground all it can eat and its neighbours nothing, and it rains alike every day.
struct ByAFall {
    sim: Sim,
    household: PermanentId,
    who: PermanentId,
    fall: (usize, usize),
    /// The world's water before anybody asked how low the rivers fall, which is worked out once.
    unasked: civ_land::Water,
}

fn by_a_fall() -> ByAFall {
    let mut sim = village();
    let unasked = sim.land().water.clone();
    let mut most = grown(&sim);
    for &(_, who) in &most {
        learn(&mut sim, who, &["water_wheel"]);
    }
    rain(&mut sim, |_| true);
    let mouths = |sim: &Sim, h| sim.people().household(h).expect("one").members.len();
    most.sort_by_key(|&(h, _)| std::cmp::Reverse(mouths(&sim, h)));
    for (household, who) in most {
        others_ground(&mut sim, household, 0.0);
        if let Some(fall) = a_fall_for(&mut sim, household) {
            return ByAFall {
                sim,
                household,
                who,
                fall,
                unasked,
            };
        }
    }
    panic!("no home here has a river near it")
}

/// The landscape's years leave over the same water a year as they did, but all of it on the days
/// of the year that `wet` says, alike.
fn rain(sim: &mut Sim, wet: impl Fn(i64) -> bool) {
    let year = civ_core::time::DAYS_PER_YEAR;
    let days = (0..year).filter(|&d| wet(d)).count() as f64;
    let c = &mut sim.land_mut_for_tests().climatology;
    let each = c.surplus_mm_per_day * year as f64 / days;
    c.years_surplus_mm = (0..10 * year)
        .map(|d| if wet(d % year) { each } else { 0.0 })
        .collect();
}

/// The hours a year that keeping a mill asks.
const KEEPING_H: f64 = 100.0;

/// The hours `r` leaves its owner over `years` years.
fn left_h(r: &MillReckoning, years: f64) -> f64 {
    (r.gain_h - KEEPING_H) * years - r.dig_h - r.wheel_h
}

fn review(sim: &mut Sim, household: PermanentId) {
    sim.with_ctx_for_tests(|pop, ctx| pop.review_mill_for_tests(ctx, household));
}

/// Slice B29, the reading of 2026-12-31: how low the rivers fall takes years of the ground's water
/// to say, a minute and more on some maps, and the household that first weighed a mill stood the
/// world still for it. It is worked out beside the world from the day it is made or loaded, and a
/// save keeps it once a household has asked, so that nobody works it out again, but for a world loaded
/// with other content, whose ground may be another.
#[test]
fn the_rivers_low_flow_is_worked_out_before_a_household_asks_and_kept_once_it_has() {
    let reloaded_with = |sim: &mut Sim, content: &ContentRegistry| {
        let d = tempfile::tempdir().expect("dir");
        let saves = SaveDir::create(d.path(), civ_schema::SAVE_EXTENSION).expect("saves");
        let saved = persist::save(sim, &saves, SaveKind::Manual, "low flow").expect("saves");
        persist::load(&saved.path, content).expect("loads")
    };
    let reloaded = |sim: &mut Sim| reloaded_with(sim, content());
    let mut sim = founded();
    let water = &sim.land().water;
    assert!(water.low_flow_begun(), "a new world begins it");
    assert_eq!(water.low_flow_asked(), None, "nobody has asked");
    let mut loaded = reloaded(&mut sim);
    let water = &loaded.land().water;
    assert!(water.low_flow_begun(), "and so does one loaded unasked");
    assert_eq!(
        water.low_flow_asked(),
        None,
        "a save says only what was asked"
    );
    let asks =
        |sim: &mut Sim| sim.with_ctx_for_tests(|_, ctx| ctx.land.low_flow_share(ctx.land_params));
    let share = asks(&mut sim);
    assert!(share > 0.0 && share < 1.0, "{share}");
    assert_eq!(asks(&mut loaded).to_bits(), share.to_bits());
    let kept = reloaded(&mut sim);
    assert_eq!(kept.land().water.low_flow_asked(), Some(share));
    let mut other = content().clone();
    other.fingerprint[0] ^= 1;
    let changed = reloaded_with(&mut sim, &other);
    let water = &changed.land().water;
    assert_eq!(water.low_flow_asked(), None, "of other content");
    assert!(water.low_flow_begun(), "and begun again");
}

/// Slice B29, the reading of 2026-12-31: a world somebody watches does not stand still for how low its
/// rivers fall. It is asked for from the first night a household could weigh a mill, though none is
/// to review one for months, so that every save made after says it; and a world loaded without it,
/// where any night may ask, is not handed over before it is there.
#[test]
fn from_the_night_a_mill_could_be_weighed_no_loaded_world_waits_for_its_rivers() {
    let reloaded = |sim: &mut Sim| {
        let d = tempfile::tempdir().expect("dir");
        let saves = SaveDir::create(d.path(), civ_schema::SAVE_EXTENSION).expect("saves");
        let saved = persist::save(sim, &saves, SaveKind::Manual, "low flow").expect("saves");
        persist::load(&saved.path, content()).expect("loads")
    };
    let mut sim = founded();
    let (h, who) = grown(&sim)[0];
    learn(&mut sim, who, &MILL_WAYS);
    sim.advance_to_midnight().expect("lives");
    let water = &sim.land().water;
    assert_eq!(water.low_flow_asked(), None, "nobody could weigh one yet");
    let young = reloaded(&mut sim);
    let water = &young.land().water;
    assert!(
        water.low_flow_begun() && !water.low_flow_at_hand(),
        "nor soon"
    );

    ground(&mut sim, h, 20.0, LOOKS);
    let loaded = reloaded(&mut sim);
    let water = &loaded.land().water;
    assert!(water.low_flow_at_hand(), "loading waits for it");
    assert_eq!(water.low_flow_asked(), None, "and says nothing of it");
    sim.advance_to_midnight().expect("lives");
    let seen = sim
        .people()
        .households
        .iter()
        .any(|(_, x)| x.mill_seen.is_some());
    assert!(!seen, "nobody has weighed one");
    let asked = sim.land().water.low_flow_asked();
    assert!(asked.is_some(), "known for whoever does");
    assert_eq!(reloaded(&mut sim).land().water.low_flow_asked(), asked);
}

/// Slice B29: a household whose neighbours grind nothing builds for its own flour alone, where that
/// pays for the race, the wheel and the mill's keeping; its page says so, and its people dig by what
/// they built for.
#[test]
fn a_household_builds_a_mill_for_its_own_flour_alone_where_that_pays() {
    let ByAFall {
        mut sim,
        household: h,
        ..
    } = by_a_fall();
    let years = sim.rules().people.ditches.life_years;
    let r = reckoned(&mut sim, h);
    assert_eq!((r.homes, r.custom_kg, r.toll_kg()), (0, 0.0, 0.0), "{r}");
    assert!(r.own_kg > 0.0 && r.gain_h > KEEPING_H, "{r}");
    assert!(left_h(&r, years) > 0.0, "{r}");
    // A race of a few cells is as good as a long one.
    assert!(r.race_m < 100.0 && r.head_m > 1.5 && r.head_m <= 2.0, "{r}");
    // Its people eat no more than so much.
    let mouths = sim.people().household(h).expect("one").members.len() as f64;
    let p = &sim.rules().people.household;
    let kcal = sim.rules().catalog.goods[good(&sim, "flour")].kcal_per_kg;
    let eaten = mouths * p.daily_kcal_per_person * 365.0 / kcal;
    assert!(
        (r.own_kg - eaten).abs() < 1e-6,
        "{} of {eaten} kg",
        r.own_kg
    );

    let told = |sim: &Sim| {
        let all = rows(sim, civ_schema::wire::FactSubject::Household, h.get()).expect("rows");
        all.into_iter().find(|r| r.key == "mill.weighed")
    };
    assert_eq!(told(&sim), None, "it has not weighed one for itself");
    review(&mut sim, h);
    let set = &sim.land().installations;
    assert_eq!(set.iter().map(|i| i.owner).collect::<Vec<_>>(), [h]);
    assert_eq!(set[0].head_m, r.head_m);
    let row = told(&sim).expect("a row");
    assert_eq!(row.value, "worth building");
    assert!(row.why.contains("kW at low water"), "{}", row.why);
    // Each hour they dig, or build the wheel, spares so many over its years.
    let worth = f64::from(sim.people().household(h).expect("one").ditch_worth);
    let of_all = (r.gain_h - KEEPING_H) * years / (r.dig_h + r.wheel_h);
    assert!((worth / of_all - 1.0).abs() < 1e-6, "{worth} of {of_all}");
    assert!(worth > 1.0);
}

/// Slice B29: a household whose own flour falls short of paying for a mill builds none, and builds
/// one once its neighbours have grain they would bring to it.
#[test]
fn a_household_builds_a_mill_since_its_neighbours_would_come() {
    let ByAFall {
        mut sim,
        household: h,
        ..
    } = by_a_fall();
    let years = sim.rules().people.ditches.life_years;
    // A tenth less than its own flour would have to be to pay for it.
    let r = reckoned(&mut sim, h);
    let pays = (KEEPING_H + (r.dig_h + r.wheel_h) / years) * r.own_kg / r.gain_h;
    assert!(pays < r.own_kg, "{pays} kg would pay for it: {r}");
    grinds(&mut sim, h, 0.9 * pays);
    let alone = weighs(&mut sim, h);
    assert!(
        matches!(
            alone,
            MillWeighed::NotWorth(_) | MillWeighed::LittleCustom(_)
        ),
        "{alone}"
    );
    let alone = *alone.reckoning().expect("one");
    assert!(left_h(&alone, years) < 0.0 && alone.homes == 0, "{alone}");
    review(&mut sim, h);
    assert!(sim.land().installations.is_empty(), "its own is too little");

    others_ground(&mut sim, h, ALL_THEY_EAT);
    let served = weighs(&mut sim, h);
    assert!(matches!(served, MillWeighed::Begun(_)), "{served}");
    let served = *served.reckoning().expect("one");
    assert!(served.homes > 0 && served.homes as usize <= grown(&sim).len());
    assert!((served.own_kg - alone.own_kg).abs() < 1e-6, "{served}");
    assert!((served.toll_kg() - served.custom_kg / 16.0).abs() < 1e-9);
    assert!(served.gain_h > alone.gain_h, "{served}, not {alone}");
    review(&mut sim, h);
    let set = &sim.land().installations;
    assert_eq!(set.iter().map(|i| i.owner).collect::<Vec<_>>(), [h]);
}

/// Slice B29: no mill is built for tolls nobody pays. Neighbours who would not come are not counted:
/// where another's mill as strong is nearer them, though its race is still to dig; where the walk is
/// too long; and where the toll and the wait at a weak wheel leave them no better off than their own stones,
/// though its owner, who pays no toll, still would be.
#[test]
fn neighbours_who_would_not_come_to_a_mill_are_not_counted() {
    let ByAFall {
        mut sim,
        household: h,
        ..
    } = by_a_fall();
    others_ground(&mut sim, h, ALL_THEY_EAT);
    // Everybody grinds as well as the best of its people: a neighbour much slower at the quern
    // would still gain by a wheel too weak to spare its owner anything.
    let milling = sim.rules().catalog.skill_index("core:skill/milling");
    let milling = milling.expect("a skill");
    let its = sim.people().people.iter().filter(|(_, p)| p.household == h);
    let best = its.map(|(_, p)| p.skill(milling)).fold(0.0, f64::max);
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        p.set_skill(milling, best);
    }
    let all = reckoned(&mut sim, h);
    assert!(all.homes > 0 && all.custom_kg > 0.0, "{all}");
    let nobody = |r: MillReckoning, why: &str| {
        assert_eq!((r.homes, r.custom_kg), (0, 0.0), "{why}: {r}");
        assert!((r.own_kg - all.own_kg).abs() < 1e-6, "its own is its own");
        assert!(r.gain_h < all.gain_h, "{r}, not {all}");
    };

    // Another household's, at the hearth every one of them walks from.
    let s = sim.people().household(h).expect("one").settlement;
    let s = s.expect("a village");
    let mut others = grown(&sim).into_iter().map(|(o, _)| o);
    let other = others.find(|&o| o != h).expect("a neighbour");
    // One that grinds as quickly: a weaker one would not keep them (slice B29, 2026-12-31).
    wheel_of(&mut sim, other, all.kw);
    let at = hearth(&sim, s);
    let mills = &mut sim.land_mut_for_tests().installations;
    mills.last_mut().expect("it").at = [f64::from(at.0), f64::from(at.1)];
    nobody(reckoned(&mut sim, h), "a mill nearer them");
    sim.land_mut_for_tests().installations.clear();
    assert_eq!(reckoned(&mut sim, h), all, "as before");

    // Their hearth as far away as the ground allows.
    let map = sim.map().clone();
    let home = sim.people().household(h).expect("one").home;
    let middle = |c: usize| {
        let at = |v: usize| (v as f32 + 0.5) * map.cell_size_m;
        (at(c % map.width as usize), at(c / map.width as usize))
    };
    let far = |c: usize| {
        let p = middle(c);
        (p.0 - home.0).hypot(p.1 - home.1)
    };
    let away = (0..map.elevation.len())
        .filter(|&c| sim.nav().walkable(c))
        .max_by(|&a, &b| far(a).total_cmp(&far(b)))
        .expect("ground to walk");
    assert!(
        far(away) > 3800.0,
        "{} m, over three quarters of an hour",
        far(away)
    );
    let moved = middle(away);
    let to = |sim: &mut Sim, at: (f32, f32)| {
        let places = &mut sim.land_mut_for_tests().settlements;
        places.iter_mut().find(|x| x.id == s).expect("it").hearth_m = at;
    };
    to(&mut sim, moved);
    nobody(reckoned(&mut sim, h), "too far");
    to(&mut sim, at);
    assert_eq!(reckoned(&mut sim, h).homes, all.homes, "back again");

    // Less and less water, until nobody would come and its owner's people still would.
    let mut m3s = 2.0;
    let weak = loop {
        m3s *= 0.9;
        carry(&mut sim, m3s);
        let r = reckoned(&mut sim, h);
        if r.homes == 0 {
            break r;
        }
    };
    assert!(weak.kw > 0.0 && weak.kw < all.kw, "{weak}");
    nobody(weak, "a toll and a wait above their own grinding");
}

/// Slice B29, the reading of 2026-12-31: whoever grinds and pounds goes on pounding beside a mill, so
/// only what they ground is counted on: of all they could eat, the share they had as flour. Pounded
/// grain was counted with it, and the toll that came fell short by it.
#[test]
fn grain_a_household_pounds_is_not_counted_on_at_a_mill() {
    let ByAFall {
        mut sim,
        household: h,
        ..
    } = by_a_fall();
    let kinds = |sim: &Sim| {
        let all = &sim.rules().catalog.activities;
        let of = |id: &str| all.iter().position(|a| a.id == id).expect(id) as u16;
        (
            of("core:activity/grind_grain"),
            of("core:activity/pound_grain"),
        )
    };
    let (grind, pound) = kinds(&sim);
    let work = |sim: &mut Sim, all: bool, hours: [f32; 2]| {
        for (o, _) in grown(sim) {
            if all || o == h {
                ground(sim, o, 0.0, LOOKS);
                let mut homes = sim.people_mut_for_tests().households.iter_mut();
                let (_, x) = homes.find(|(_, x)| x.id == o).expect("it");
                x.tallies.now.hours = vec![(grind, hours[0]), (pound, hours[1])];
            }
        }
    };
    // A little of each: what they pounded adds nothing.
    work(&mut sim, true, [20.0, 0.0]);
    let r = reckoned(&mut sim, h);
    assert!(r.own_kg > 0.0 && r.custom_kg > 0.0, "{r}");
    work(&mut sim, true, [20.0, 20.0]);
    let same = reckoned(&mut sim, h);
    assert_eq!((same.own_kg, same.custom_kg), (r.own_kg, r.custom_kg));
    // More of both than they could eat: their share of flour of it.
    work(&mut sim, true, [ALL_THEY_EAT, 0.0]);
    let all = reckoned(&mut sim, h);
    work(&mut sim, true, [ALL_THEY_EAT, 2.0 * ALL_THEY_EAT]);
    let some = reckoned(&mut sim, h);
    // An hour pounds one kilogram and grinds two, at a pace each that a wheel's reckoning allows for.
    let share = |now: f64, was: f64| now / was;
    assert!(
        (0.4..0.6).contains(&share(some.own_kg, all.own_kg)),
        "{some}, not {all}"
    );
    assert!(
        (0.4..0.6).contains(&share(some.custom_kg, all.custom_kg)),
        "{some}, not {all}"
    );
    // One who only pounds has no flour to grind.
    work(&mut sim, false, [0.0, ALL_THEY_EAT]);
    let why = weighs(&mut sim, h);
    assert!(matches!(why, MillWeighed::NothingGround), "{why}");
}

/// Slice B29, the reading of 2026-12-31: of two mills people go to the one that has their grain
/// ground in the fewest hours, the walk counted, not to the nearest however weak its wheel; and
/// whoever weighs a mill counts on them by the same choice: a weak wheel at their hearth does not
/// keep them, and one as strong does.
#[test]
fn people_take_their_grain_where_it_is_ground_in_the_fewest_hours() {
    let ByAFall {
        mut sim,
        household: h,
        ..
    } = by_a_fall();
    others_ground(&mut sim, h, ALL_THEY_EAT);
    let all = reckoned(&mut sim, h);
    assert!(all.homes > 1, "{all}");
    let s = sim.people().household(h).expect("one").settlement;
    let at = hearth(&sim, s.expect("a village"));
    let homes: Vec<(PermanentId, PermanentId)> =
        grown(&sim).into_iter().filter(|&(o, _)| o != h).collect();
    let (first, second, customer) = (homes[0].0, homes[1].0, homes[2]);
    let stand = |sim: &mut Sim, owner, kw: f64, at: [f64; 2]| {
        let id = wheel_of(sim, owner, kw);
        let mills = &mut sim.land_mut_for_tests().installations;
        mills.last_mut().expect("it").at = at;
        id
    };
    let hearth = [f64::from(at.0), f64::from(at.1)];

    // As a builder counts: but for the owner of the other mill, all of them or none.
    let weak = 0.3 * all.kw;
    stand(&mut sim, first, weak, hearth);
    let beside = reckoned(&mut sim, h);
    assert_eq!(beside.homes, all.homes - 1, "a weak wheel: {beside}");
    sim.land_mut_for_tests().installations.clear();
    stand(&mut sim, first, all.kw, hearth);
    let beside = reckoned(&mut sim, h);
    assert_eq!(beside.homes, 0, "as strong, and nearer: {beside}");
    sim.land_mut_for_tests().installations.clear();

    // As its neighbours choose.
    let near = stand(&mut sim, first, 0.25, hearth);
    let cell = f64::from(sim.map().cell_size_m);
    let strong = stand(&mut sim, second, 1.0, [hearth[0] + 3.0 * cell, hearth[1]]);
    for owner in [first, second] {
        put(&mut sim, owner, &[("water_wheel", 1.0)]);
    }
    put(&mut sim, customer.0, &[("grain", 60.0), ("flour", 0.0)]);
    let goes = |sim: &mut Sim| {
        let seen = sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, customer.1));
        seen.expect("a mill to grind at")
    };
    let to = goes(&mut sim);
    assert_eq!(to.mill, strong, "a little farther and four times as quick");
    let mills = &mut sim.land_mut_for_tests().installations;
    mills.last_mut().expect("the strong one").rated_kw = 0.25;
    let to = goes(&mut sim);
    assert_eq!(to.mill, near, "no quicker, the nearer");
}

/// Slice B29, the reading of 2026-12-31: a strong mill farther off than anyone walks draws nobody from
/// a weak one near by, neither as people choose nor as a builder counts them; and whoever has only
/// a little grain goes to the near one, for the walk is as long for a kilogram as for a load.
#[test]
fn a_strong_mill_too_far_to_walk_to_keeps_nobody_from_a_near_one() {
    let ByAFall {
        mut sim,
        household: h,
        ..
    } = by_a_fall();
    others_ground(&mut sim, h, ALL_THEY_EAT);
    // Little water, so that a strong mill's quicker stones are worth the longer walk.
    carry(&mut sim, 1.0);
    let all = reckoned(&mut sim, h);
    assert!(all.homes > 1, "{all}");
    let s = sim.people().household(h).expect("one").settlement;
    let at = hearth(&sim, s.expect("a village"));
    let homes: Vec<(PermanentId, PermanentId)> =
        grown(&sim).into_iter().filter(|&(o, _)| o != h).collect();
    let (first, second, customer) = (homes[0].0, homes[1].0, homes[2]);
    let stand = |sim: &mut Sim, owner, kw: f64, at: [f64; 2]| {
        let id = wheel_of(sim, owner, kw);
        let mills = &mut sim.land_mut_for_tests().installations;
        mills.last_mut().expect("it").at = at;
        id
    };
    let farthest = |sim: &mut Sim, minutes: u32| {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let mut acts = rules.catalog.activities.iter_mut();
        let trip = acts.find(|a| a.id == "core:activity/carry_grain_to_mill");
        trip.expect("the trip").max_walk_minutes = minutes;
    };

    // As its neighbours choose.
    let near = stand(&mut sim, first, 0.35, [f64::from(at.0), f64::from(at.1)]);
    let strong = stand(&mut sim, second, 1.0, [0.0, 0.0]);
    for owner in [first, second] {
        put(&mut sim, owner, &[("water_wheel", 1.0)]);
    }
    let goes = |sim: &mut Sim, grain: f64| {
        put(sim, customer.0, &[("grain", grain), ("flour", 0.0)]);
        let seen = sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, customer.1));
        seen.expect("a mill to grind at")
    };
    // The strong one on ground some six minutes' walk from the hearth, farther than any site near.
    let map = sim.map().clone();
    let middle = |c: usize| {
        let at = |v: usize| (v as f64 + 0.5) * f64::from(map.cell_size_m);
        [at(c % map.width as usize), at(c / map.width as usize)]
    };
    let off = |c: usize| {
        let p = middle(c);
        (p[0] - f64::from(at.0)).hypot(p[1] - f64::from(at.1))
    };
    let mut around: Vec<usize> = (0..map.elevation.len())
        .filter(|&c| (200.0..500.0).contains(&off(c)) && sim.nav().walkable(c))
        .collect();
    around.sort_by(|&a, &b| off(a).total_cmp(&off(b)));
    let away = around.into_iter().find(|&c| {
        let mills = &mut sim.land_mut_for_tests().installations;
        mills.last_mut().expect("the strong one").at = middle(c);
        let to = goes(&mut sim, 60.0);
        to.mill == strong && (5.0..7.0).contains(&to.walk_min)
    });
    let away = middle(away.expect("ground so far off"));
    let to = goes(&mut sim, 60.0);
    assert_eq!(to.mill, strong, "a load");
    assert_eq!(goes(&mut sim, 1.2).mill, near, "a kilogram");
    let short = to.walk_min.ceil() as u32 - 1;
    farthest(&mut sim, short);
    assert_eq!(goes(&mut sim, 60.0).mill, near, "nobody walks so far");
    sim.land_mut_for_tests().installations.clear();

    // As a builder counts.
    farthest(&mut sim, 45);
    stand(&mut sim, first, 4.0 * all.kw, away);
    let beside = reckoned(&mut sim, h);
    assert_eq!(beside.homes, 0, "quicker, {to:?}: {beside}, not {all}");
    farthest(&mut sim, short);
    let beside = reckoned(&mut sim, h);
    assert_eq!(beside.homes, all.homes - 1, "too far: {beside}");
}

/// Slice B29: a site is weighed by the water its wheel is lived with. By a stream that runs alike
/// all year a household builds; by one that carries as much in a year, all of it in spring, and is
/// near dry in late summer, it does not, for all that the stream runs stronger in spring.
#[test]
fn a_stream_strong_in_spring_and_near_dry_in_late_summer_turns_no_mill() {
    let ByAFall {
        mut sim,
        household: h,
        unasked,
        ..
    } = by_a_fall();
    // The least water, by fifths, it would build by were it as much in every month.
    let mut m3s = 2.0;
    loop {
        carry(&mut sim, m3s * 0.8);
        if !matches!(weighs(&mut sim, h), MillWeighed::Begun(_)) {
            break;
        }
        m3s *= 0.8;
    }
    carry(&mut sim, m3s);
    let even = weighs(&mut sim, h);
    assert!(matches!(even, MillWeighed::Begun(_)), "{even}");
    let kw = |w: &MillWeighed| match w {
        MillWeighed::LittleWater { kw } => *kw,
        w => w.reckoning().unwrap_or_else(|| panic!("no mill: {w}")).kw,
    };
    let share = |sim: &Sim| sim.land().low_flow_share(&sim.rules().land);
    let steady = share(&sim);
    let fed_in = |sim: &mut Sim, wet: &dyn Fn(i64) -> bool| {
        rain(sim, wet);
        sim.land_mut_for_tests().water = unasked.clone();
    };
    // March to the end of May.
    fed_in(&mut sim, &|d| (59..151).contains(&d));
    let low = share(&sim);
    assert!(low > 0.0 && low < 0.8 * steady, "{low}, not {steady}");
    let dry = weighs(&mut sim, h);
    assert!(!matches!(dry, MillWeighed::Begun(_)), "{dry}");
    assert!(
        (kw(&dry) / kw(&even) - low / steady).abs() < 0.02,
        "by its low water: {dry}, not {even}"
    );
    review(&mut sim, h);
    assert!(sim.land().installations.is_empty(), "near dry, none");
    fed_in(&mut sim, &|_| true);
    review(&mut sim, h);
    assert_eq!(sim.land().installations.len(), 1, "alike all year, one");
}

/// Slice B29: where a river runs into a lake its water falls to the lake's surface, not to its bed: a
/// lake that stands level with the river turns no wheel however deep it is, and one that stands
/// two metres lower gives two metres of fall.
#[test]
fn a_lake_beside_the_site_is_taken_at_its_surface_and_never_at_its_bed() {
    let ByAFall {
        mut sim,
        household: h,
        fall: (r, i),
        ..
    } = by_a_fall();
    let was = reckoned(&mut sim, h);
    let stands = |sim: &mut Sim, level_m: f32| {
        let map = sim.map_mut_for_tests();
        let id = map.lakes.len() as u32 + 1;
        let under = map.reaches[r].cells[i..].to_vec();
        for &c in &under {
            let c = c as usize;
            (map.water[c], map.lake_id[c], map.elevation[c]) = (WATER_LAKE, id, 90.0);
        }
        map.lakes.push(Lake {
            id,
            level_m,
            spill_m: level_m,
            closed: false,
            cell_count: under.len() as u32,
            area_m2: 64.0 * under.len() as f64,
            volume_m3: 640.0 * under.len() as f64,
            catchment_m2: 64.0 * under.len() as f64,
            outlet_cell: None,
            centroid_m: (0.0, 0.0),
        });
    };
    stands(&mut sim, 100.0);
    let level = weighs(&mut sim, h);
    assert_eq!(level, MillWeighed::NoFall, "{level}");
    stands(&mut sim, 98.0);
    let lower = reckoned(&mut sim, h);
    assert!(
        lower.head_m > 1.5 && lower.head_m <= 2.0,
        "{lower}, and by the river {was}"
    );
}

#[test]
fn a_household_that_grinds_by_hand_sets_a_mill_where_a_race_falls_and_turns_it_once_dug() {
    let mut sim = village();
    let (flour, wheel) = (good(&sim, "flour"), good(&sim, "water_wheel"));
    let households = grown(&sim);
    assert!(!households.is_empty());
    let lived_on = sim.map().clone();
    // A household that knows no water way does not weigh one, nor count for it.
    let (h0, _) = households[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.review_mill_for_tests(ctx, h0));
    assert!(sim.people().household(h0).expect("h").mill_seen.is_none());
    assert!(sim.land().installations.is_empty());
    // Every household's grown member learns the water mill, and each has lately ground by hand all
    // the flour it eats; near one of their homes the river falls.
    for &(_, who) in &households {
        learn(&mut sim, who, &MILL_WAYS);
    }
    others_ground(&mut sim, h0, ALL_THEY_EAT);
    ground(&mut sim, h0, ALL_THEY_EAT, LOOKS);
    let falls = households
        .iter()
        .any(|&(h, _)| a_fall_for(&mut sim, h).is_some());
    assert!(falls, "a river near a home");
    let before: Vec<_> = households
        .iter()
        .map(|&(h, _)| {
            sim.with_ctx_for_tests(|pop, ctx| pop.tool_way_for_tests(ctx, h, wheel).1[flour])
        })
        .collect();
    for &(h, _) in &households {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_mill_for_tests(ctx, h));
    }
    let set = sim.land().installations.clone();
    assert!(!set.is_empty(), "no household found a site for a mill");
    // One to a household, each with its race: a ditch from its intake to its wheel that waters
    // no field, an undug earthwork of the household's, and a fall of its own at the wheel.
    let params = sim.rules().land.clone();
    for (i, x) in set.iter().enumerate() {
        assert_eq!(set.iter().filter(|y| y.owner == x.owner).count(), 1);
        assert!(x.head_m >= 0.5 && x.race_m3s > 0.0 && x.valid());
        let d = sim
            .land()
            .ditches
            .iter()
            .find(|d| d.work == x.id)
            .expect("a race");
        assert_eq!((d.field, d.b, d.reach), (x.id, x.at, x.reach));
        let e = sim
            .land()
            .earthworks
            .iter()
            .find(|e| e.id == x.id)
            .expect("its earthwork");
        assert_eq!(
            (e.kind, e.household, e.done),
            (EarthKind::Ditch, x.owner, 0.0)
        );
        let home = sim.people().household(x.owner).expect("owner").home;
        for p in [d.a, d.b] {
            let far = (p[0] - f64::from(home.0)).hypot(p[1] - f64::from(home.1));
            assert!(far <= 400.0, "{far} m from home");
        }
        // Undug, it turns nothing.
        assert_eq!(sim.land().installation_kw(&params, i), 0.0);
    }
    assert!(sim.land().problems(sim.map(), 5, u64::MAX).is_empty());
    // A second review sets no second mill.
    let (owner, digger) = households
        .iter()
        .copied()
        .find(|&(h, _)| h == set[0].owner)
        .expect("the owner");
    sim.with_ctx_for_tests(|pop, ctx| pop.review_mill_for_tests(ctx, owner));
    assert_eq!(sim.land().installations.len(), set.len());
    // Its people dig the race as a ditch; dug, the wheel's site turns and grinding by it is the
    // household's cheapest way to flour.
    let facts = sim
        .with_ctx_for_tests(|pop, ctx| pop.ditch_facts_for_tests(ctx, digger))
        .expect("the race to dig");
    assert_eq!(facts.ditch, set[0].id);
    assert!(facts.saves_per_hour > 0.0);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.ditch_work_by_for_tests(ctx, digger, set[0].id, 100_000.0)
    });
    let e = sim
        .land()
        .earthworks
        .iter()
        .find(|e| e.id == set[0].id)
        .expect("earthwork");
    assert_eq!(e.done, 1.0);
    assert!(sim.land().installation_ready(0));
    let q = f64::from(sim.land().reach_discharges[set[0].reach as usize]);
    assert_eq!(sim.land().installation_kw(&params, 0) > 0.0, q > 0.0);
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.name.contains("finished digging a headrace"))
    );
    let k = households.iter().position(|&(h, _)| h == owner).expect("k");
    let after = sim.with_ctx_for_tests(|pop, ctx| pop.tool_way_for_tests(ctx, owner, wheel).1);
    let (was, now) = (
        before[k].expect("flour had a cost"),
        after[flour].expect("flour has a cost"),
    );
    assert!(now < was, "flour at {now} h/kg against {was} by hand");
    // Saved and loaded, the weighings and the mills are as they were, to the byte: on the ground the
    // world was made with.
    sim.map_mut_for_tests().clone_from(&lived_on);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "mill").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.land().installations, sim.land().installations);
    assert_eq!(
        loaded.people().household(owner).expect("h").mill_seen,
        sim.people().household(owner).expect("h").mill_seen
    );
    for (x, y) in persist::encode_sections(&sim)
        .iter()
        .zip(&persist::encode_sections(&loaded))
    {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

#[test]
fn a_household_grinds_at_a_neighbours_mill_for_its_toll_and_builds_none_of_its_own() {
    let mut sim = village();
    let (grain, flour, wheel) = (
        good(&sim, "grain"),
        good(&sim, "flour"),
        good(&sim, "water_wheel"),
    );
    let households = grown(&sim);
    assert!(households.len() >= 2);
    let (owner, _) = households[0];
    let (customer, carrier) = households
        .iter()
        .copied()
        .find(|&(h, _)| {
            h != owner
                && sim.people().household(h).expect("h").settlement
                    == sim.people().household(owner).expect("o").settlement
        })
        .expect("a neighbour of the same settlement");
    // The owner's mill: a ready installation (no race to dig) at its home on the reach that
    // carries most today, its wheel in the owner's store.
    let reach = (0..sim.land().reach_discharges.len())
        .max_by(|&a, &b| sim.land().reach_discharges[a].total_cmp(&sim.land().reach_discharges[b]))
        .expect("a reach") as u32;
    let home = sim.people().household(owner).expect("o").home;
    let mill = PermanentId::from_raw(9_000_002).expect("id");
    sim.land_mut_for_tests()
        .installations
        .push(civ_land::power::Installation {
            id: mill,
            reach,
            at: [f64::from(home.0), f64::from(home.1)],
            head_m: 2.0,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: 3.0,
            owner,
            building: None,
        });
    let n = sim.rules().catalog.goods.len();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.stores.resize(x.stores.len().max(n), 0.0);
        if x.id == owner {
            x.stores[wheel] = 1.0;
        }
        if x.id == customer {
            x.stores[grain] = 60.0;
            x.stores[flour] = 0.0;
        }
    }
    let params = sim.rules().land.clone();
    let kw = sim.land().installation_kw(&params, 0);
    assert!(kw > 0.0, "the river turns the wheel");
    // M11a, second part (ADR-0036 §2): the wheel's shaft gives no current without a dynamo, and
    // 80 % of its power, up to 10 kW, with one whole dynamo set beside it.
    assert_eq!(
        sim.with_ctx_for_tests(|pop, ctx| pop.electric_kw(ctx, owner)),
        0.0
    );
    let dynamo = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/dynamo")
        .expect("the dynamo");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == owner {
            x.stores[dynamo] = 1.0;
        }
    }
    let current = sim.with_ctx_for_tests(|pop, ctx| pop.electric_kw(ctx, owner));
    assert!(
        (current - (0.8 * kw).min(10.0)).abs() < 1e-9,
        "{current} of {kw}"
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == owner {
            x.stores[dynamo] = 0.0;
        }
    }
    // The observer sees the mill on the water layer, its power today and whose it is (wire 1.97).
    assert_ne!(civ_sim::frames::water::water_rev(&sim), 0);
    let payload = civ_sim::frames::water::water_response(&sim);
    let water = civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&payload)
        .expect("a response")
        .body_as_water()
        .expect("water");
    let seen = water.mills().expect("mills");
    assert_eq!(seen.len(), 1);
    let m = seen.get(0);
    assert_eq!(
        (m.id(), m.household(), m.dug()),
        (mill.get(), owner.get(), true)
    );
    assert!((f64::from(m.kw()) - kw).abs() < 1e-3);
    let words = m.words().expect("words");
    assert!(
        words.contains("water mill") && words.contains("kW today"),
        "{words}"
    );
    // The neighbour sees the mill: a load's grinding, and hours spared.
    let facts = sim
        .with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, carrier))
        .expect("a mill to grind at");
    assert_eq!(facts.mill, mill);
    assert!(facts.left_h > 0.0 && facts.saves_per_hour > 0.0);
    // The owner grinds at home: it sees no neighbour's mill.
    let owner_person = households[0].1;
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, owner_person))
            .is_none()
    );
    let stores = |sim: &Sim, h: PermanentId| {
        let x = sim.people().household(h).expect("household");
        civ_agents::population::stores_now(
            x,
            sim.now(),
            &sim.rules().people,
            &sim.rules().catalog.goods,
        )
    };
    let (c0, o0) = (stores(&sim, customer), stores(&sim, owner));
    sim.with_ctx_for_tests(|pop, ctx| pop.mill_grind_for_tests(ctx, carrier, mill, 120));
    let (c1, o1) = (stores(&sim, customer), stores(&sim, owner));
    let ground = c0[grain] - c1[grain];
    assert!(ground > 0.0, "grain was ground");
    assert!(
        ground <= sim.rules().people.household.carry_kg + 1e-9,
        "{ground} kg is no more than a load"
    );
    // The flour is the customer's but a sixteenth, which is the owner's toll.
    let made = ground * 0.98;
    assert!((c1[flour] - c0[flour] - made * 15.0 / 16.0).abs() < 1e-6);
    assert!((o1[flour] - o0[flour] - made / 16.0).abs() < 1e-6);
    // The owner's wheel wore by the hours it turned.
    assert!(o1[wheel] < o0[wheel]);
    // A customer that knows the mill and grinds 400 kg a year, by a fall of its own, would build for
    // that and for its neighbours' tolls; with a working mill nearer them all it weighs its own
    // against the toll there, and sets none.
    learn(&mut sim, carrier, &MILL_WAYS);
    others_ground(&mut sim, customer, ALL_THEY_EAT);
    let mut theirs = sim.land_mut_for_tests().installations.remove(0);
    a_fall_for(&mut sim, customer).expect("a river near its home");
    grinds(&mut sim, customer, 400.0);
    let without = weighs(&mut sim, customer);
    assert!(matches!(without, MillWeighed::Begun(_)), "{without}");
    let s = sim.people().household(customer).expect("one").settlement;
    let at = hearth(&sim, s.expect("a village"));
    theirs.at = [f64::from(at.0), f64::from(at.1)];
    sim.land_mut_for_tests().installations.push(theirs);
    review(&mut sim, customer);
    assert_eq!(sim.land().installations.len(), 1, "no second mill");
    let why = sim.people().mill_weighed[&customer];
    assert!(matches!(why, MillWeighed::Neighbour(_)), "{why}");
}

/// Coverage (backlog E; M10a slice DR, third part; slice B29): a household weighs a mill on a year's
/// grinding read from what it remembers of at least ninety days: one that remembers fewer sets no
/// mill however much it ground in them, nor does one that ground nothing; one that ground all it
/// eats sets one where a site serves; and a household that owns a mill sets no second.
#[test]
fn a_mill_is_weighed_on_ninety_days_of_grinding_and_one_household_sets_one() {
    let ByAFall {
        mut sim,
        household: h,
        who,
        ..
    } = by_a_fall();
    learn(&mut sim, who, &MILL_WAYS);
    let today = sim.now().day_index();
    let mills_of = |sim: &Sim, h: PermanentId| {
        sim.land()
            .installations
            .iter()
            .filter(|i| i.owner == h)
            .count()
    };
    let seen = |sim: &Sim, h: PermanentId| {
        let x = sim.people().household(h).expect("h");
        x.mill_seen.expect("weighed")
    };
    for (o, _) in grown(&sim) {
        // Twelve weeks remembered.
        ground(&mut sim, o, ALL_THEY_EAT, LOOKS - 1);
        review(&mut sim, o);
        assert_eq!(mills_of(&sim, o), 0, "too few days remembered");
        assert_eq!((seen(&sim, o).day, seen(&sim, o).kg), (today, 0.0));
        let days = LOOK_DAYS * i64::from(LOOKS - 1);
        let why = sim.people().mill_weighed[&o];
        assert_eq!(why, MillWeighed::TooSoon { days }, "{why}");
        // A week more, and nothing ground in it all.
        ground(&mut sim, o, 0.0, LOOKS);
        review(&mut sim, o);
        assert_eq!(mills_of(&sim, o), 0, "nothing made, nothing saved");
        let why = sim.people().mill_weighed[&o];
        assert_eq!(why, MillWeighed::NothingGround, "{why}");
    }
    // As much ground as it eats, and by its neighbours.
    others_ground(&mut sim, h, ALL_THEY_EAT);
    ground(&mut sim, h, ALL_THEY_EAT, LOOKS);
    review(&mut sim, h);
    assert_eq!(mills_of(&sim, h), 1, "a household that sets a mill");
    assert_eq!(seen(&sim, h).day, today);
    assert!(seen(&sim, h).kg > 0.0);
    // Owning one, it sets no second, however much it grinds.
    ground(&mut sim, h, 10.0 * ALL_THEY_EAT, LOOKS);
    review(&mut sim, h);
    assert_eq!(mills_of(&sim, h), 1, "one to a household");
    assert_eq!(sim.people().mill_weighed[&h], MillWeighed::Busy);
}

/// Coverage (backlog E; M10a slice DR, fourth part): a neighbour's mill is one to grind at only
/// while its owner holds a wheel for it, and only for a household with grain to grind: with the
/// owner's wheel gone the neighbour sees none, with it back it sees the mill again, and holding
/// no grain it sees none.
#[test]
fn a_neighbours_mill_is_seen_only_with_its_wheel_and_by_one_with_grain() {
    let mut sim = village();
    let (grain, flour, wheel) = (
        good(&sim, "grain"),
        good(&sim, "flour"),
        good(&sim, "water_wheel"),
    );
    let households = grown(&sim);
    let (owner, _) = households[0];
    let (customer, carrier) = households
        .iter()
        .copied()
        .find(|&(h, _)| {
            h != owner
                && sim.people().household(h).expect("h").settlement
                    == sim.people().household(owner).expect("o").settlement
        })
        .expect("a neighbour of the same settlement");
    let reach = (0..sim.land().reach_discharges.len())
        .max_by(|&a, &b| sim.land().reach_discharges[a].total_cmp(&sim.land().reach_discharges[b]))
        .expect("a reach") as u32;
    let home = sim.people().household(owner).expect("o").home;
    let mill = PermanentId::from_raw(9_000_003).expect("id");
    sim.land_mut_for_tests()
        .installations
        .push(civ_land::power::Installation {
            id: mill,
            reach,
            at: [f64::from(home.0), f64::from(home.1)],
            head_m: 2.0,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: 3.0,
            owner,
            building: None,
        });
    let n = sim.rules().catalog.goods.len();
    let set = |sim: &mut Sim, h: PermanentId, g: usize, kg: f64| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            x.stores.resize(x.stores.len().max(n), 0.0);
            if x.id == h {
                x.stores[g] = kg;
            }
        }
    };
    set(&mut sim, owner, wheel, 1.0);
    set(&mut sim, customer, grain, 60.0);
    set(&mut sim, customer, flour, 0.0);
    let facts = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, carrier))
            .map(|f| f.mill)
    };
    assert_eq!(facts(&mut sim), Some(mill), "a mill to grind at");
    set(&mut sim, owner, wheel, 0.0);
    assert_eq!(facts(&mut sim), None, "no wheel, no mill");
    set(&mut sim, owner, wheel, 1.0);
    assert_eq!(facts(&mut sim), Some(mill));
    set(&mut sim, customer, grain, 0.0);
    assert_eq!(facts(&mut sim), None, "no grain to grind");
}

/// Breadth first, slice B17: a household's yearly review weighs a mill of its own against a
/// neighbour's engine that grinds for a toll, opened at the same midnight, as it does against a
/// neighbour's wheel.
#[test]
fn a_household_beside_an_engine_that_grinds_for_a_toll_sets_no_mill_at_its_review() {
    /// The kernel's purpose tag for the day of the year a household weighs a mill.
    const PURPOSE_MILL_REVIEW: u64 = 0x6d69_6c6c_7276_7631;
    // The wheel alone, by the observer's hand, so that a household pays for a mill by its own flour:
    // its neighbours have ground none, so none of theirs is counted on.
    let teach = |sim: &mut Sim| {
        for (_, who) in grown(sim) {
            learn(sim, who, &["water_wheel"]);
        }
    };
    let would_set = |sim: &mut Sim, h: PermanentId| {
        others_ground(sim, h, 0.0);
        a_fall_for(sim, h).is_some() && {
            grinds(sim, h, 500.0);
            matches!(weighs(sim, h), MillWeighed::Begun(_))
        }
    };
    // Of the households that would set a mill, the one whose day of the year comes first.
    let mut sim = village();
    teach(&mut sim);
    let today = sim.now().day_index();
    let wait = |h: PermanentId| {
        let due = civ_core::Rng64::from_key(&[3, PURPOSE_MILL_REVIEW, h.get()]).next_u64() % 365;
        (due as i64 - today - 1).rem_euclid(365) + 1
    };
    let mut due: Vec<_> = grown(&sim).iter().map(|&(h, _)| (wait(h), h)).collect();
    due.sort_unstable();
    let (days, h) = due
        .into_iter()
        .find(|&(_, h)| would_set(&mut sim, h))
        .expect("a household that would set a mill");
    let set_by_review = |gas: f64| {
        let mut sim = village();
        teach(&mut sim);
        // To the last minute before it: the world does not begin at a midnight.
        let into = sim.now().minute_of_day();
        sim.advance_minutes(days * DAY - into - 1)
            .expect("advances");
        let home = sim.people().household(h).expect("it is there").settlement;
        let neighbour = grown(&sim)
            .into_iter()
            .map(|(o, _)| o)
            .find(|&o| o != h && sim.people().household(o).expect("o").settlement == home)
            .expect("a neighbour");
        let (engine, fuel) = (good(&sim, "gas_engine"), good(&sim, "coal_gas"));
        // Gas with no holder is lost to the air before the midnight comes.
        let holder = good(&sim, "gas_holder");
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == neighbour {
                (x.stores[engine], x.stores[holder]) = (1.0, 1.0);
                x.stores[fuel] = gas;
            }
        }
        // The ground is made level for that last minute alone.
        assert!(would_set(&mut sim, h), "with no mill open yet it would");
        sim.advance_minutes(1).expect("past midnight");
        let seen = sim.people().household(h).expect("h").mill_seen;
        assert_eq!(
            seen.expect("a count").day,
            sim.now().day_index(),
            "reviewed at this midnight"
        );
        let opened = sim.people().drive_days.get(&neighbour);
        assert_eq!(opened.is_some_and(|d| d.mill), gas > 0.0);
        let why = sim.people().mill_weighed[&h];
        let beside = matches!(why, MillWeighed::Neighbour(_));
        assert_eq!(beside, gas > 0.0, "{why}");
        sim.land().installations.iter().any(|i| i.owner == h)
    };
    assert!(set_by_review(0.0), "with no mill near, it sets its own");
    assert!(!set_by_review(100.0), "beside an engine's mill, none");
}

/// A ready wheel of `owner`'s at its home, turning at `kw` kilowatts whatever the season.
fn wheel_of(sim: &mut Sim, owner: PermanentId, kw: f64) -> PermanentId {
    let id = sim.allocate_id_for_tests();
    let home = sim.people().household(owner).expect("a home").home;
    let flows = &sim.land().reach_discharges;
    let reach = (0..flows.len())
        .max_by(|&a, &b| flows[a].total_cmp(&flows[b]))
        .expect("a reach") as u32;
    sim.land_mut_for_tests()
        .installations
        .push(civ_land::power::Installation {
            id,
            reach,
            at: [f64::from(home.0), f64::from(home.1)],
            head_m: 2.0,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: kw,
            owner,
            building: None,
        });
    let rules = sim.rules().land.clone();
    let i = sim.land().installations.len() - 1;
    let turns = sim.land().installation_kw(&rules, i);
    assert!((turns - kw).abs() < 1e-9, "the river turns it: {turns} kW");
    id
}

/// Puts `kg` of each good in `household`'s store.
fn put(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    let kg: Vec<(usize, f64)> = kg.iter().map(|&(id, v)| (good(sim, id), v)).collect();
    let n = sim.rules().catalog.goods.len();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores.resize(x.stores.len().max(n), 0.0);
            for &(g, v) in &kg {
                x.stores[g] = v;
            }
        }
    }
}

/// The kilowatt-hours the wheel's recipe takes a kilogram of grain.
fn kwh_a_kg(sim: &Sim) -> f64 {
    let recipes = &sim.rules().catalog.recipes;
    let r = recipes
        .iter()
        .find(|r| r.id == "core:recipe/grind_grain_water");
    let r = r.expect("the way");
    r.kwh_per_unit / r.inputs[0].1
}

/// A village at a midnight, lived `by_household` or by the clock, with a wheel of `kw` at the home
/// of the first household: the world, that household and the wheel.
fn beside_a_wheel(kw: f64, by_household: bool) -> (Sim, PermanentId, PermanentId) {
    let mut sim = village();
    if by_household {
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    sim.advance_to_midnight().expect("lives");
    let owner = grown(&sim)[0].0;
    let mill = wheel_of(&mut sim, owner, kw);
    (sim, owner, mill)
}

/// Lives `days` days and gives each day's trips, by the clock and by household, every household but
/// `owner` with grain and no flour at each day's start, and `owner` with flour, a wheel and no grain,
/// so that nothing but its neighbours' trips turns it. `each` sees the world after each day.
fn milling_days(
    sim: &mut Sim,
    owner: PermanentId,
    days: usize,
    mut each: impl FnMut(&Sim, &MillTrips),
) -> [MillTrips; 2] {
    let began = sim.people().mill_trips;
    for _ in 0..days {
        for (h, _) in grown(sim) {
            if h == owner {
                let own = [("grain", 0.0), ("flour", 50.0), ("water_wheel", 1.0)];
                put(sim, h, &own);
            } else {
                put(sim, h, &[("grain", 400.0), ("flour", 0.0)]);
            }
        }
        let before = sim.people().mill_trips;
        sim.advance_minutes(DAY).expect("lives");
        let after = sim.people().mill_trips;
        let day = after[0].since(&before[0]).and(&after[1].since(&before[1]));
        each(sim, &day);
    }
    let now = sim.people().mill_trips;
    [now[0].since(&began[0]), now[1].since(&began[1])]
}

/// The kilowatt-hours wheel `mill` of `owner`'s has given today.
fn given(sim: &Sim, owner: PermanentId, mill: PermanentId) -> f64 {
    sim.people()
        .drive_day(owner, sim.now().day_index())
        .and_then(|d| d.given.get(&DriveBy::Site(mill)))
        .copied()
        .unwrap_or(0.0)
}

/// Slice B29, the reading of 2026-12-31: by day, people out of flour, with a day's food ready and with
/// grain and stones of their own, take it to a neighbour's mill that spares them hours of grinding
/// rather than grind it at home. The trip was weighed by the hours it spares alone and never by the
/// flour, so for weeks they went on at their stones beside a mill.
#[test]
fn people_out_of_flour_go_to_the_mill_by_day_and_not_to_their_own_stones() {
    let (mut sim, owner, _) = beside_a_wheel(1.0, false);
    let catalog = &sim.rules().catalog;
    let mut acts = catalog.activities.iter();
    let grind = acts.position(|a| a.id == "core:activity/grind_grain");
    let grind = grind.expect("the way") as u16;
    let ready = catalog.goods.iter().enumerate();
    let ready: Vec<usize> = ready.filter(|(_, g)| g.edible()).map(|(g, _)| g).collect();
    let goods = catalog.goods.len();
    let bread = good(&sim, "bread");
    let (grain, flour, quern) = (
        good(&sim, "grain"),
        good(&sim, "flour"),
        good(&sim, "quern"),
    );
    let by_hand = |sim: &Sim| -> f64 {
        let day = sim.now().day_index();
        let homes = sim.people().households.iter();
        let others = homes.filter(|(_, x)| x.id != owner);
        others.map(|(_, x)| x.tallies.hours_at(day, grind)).sum()
    };
    let (mut there_kg, mut home_kg) = (0.0, 0.0);
    for _ in 0..3 {
        sim.advance_minutes(9 * 60).expect("lives the morning");
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            x.stores.resize(goods.max(x.stores.len()), 0.0);
            for &g in &ready {
                x.stores[g] = 0.0;
            }
            // Its keeper grinds nothing of its own.
            let own = x.id == owner;
            x.stores[bread] = if own { 9.0 } else { 0.9 } * x.members.len() as f64;
            x.stores[grain] = if own { 0.0 } else { 400.0 };
            x.stores[flour] = if own { 50.0 } else { 0.0 };
            x.stores[quern] = 1.0;
        }
        put(&mut sim, owner, &[("water_wheel", 1.0)]);
        let (hand, trips) = (by_hand(&sim), sim.people().mill_trips[0]);
        sim.advance_minutes(5 * 60).expect("lives the day");
        // Two kilograms an hour at the stones, more or less by their skill.
        home_kg += 2.0 * (by_hand(&sim) - hand);
        there_kg += sim.people().mill_trips[0].since(&trips).grain_kg;
        sim.advance_to_midnight().expect("lives the evening");
    }
    assert!(
        there_kg > 20.0 && there_kg > 3.0 * home_kg,
        "{there_kg} kg to the mill and {home_kg} at home"
    );
}

/// Breadth first, slice B29: where days are lived by household, families take their grain to a
/// neighbour's mill as they do by the clock (ADR-0032 §2). The grain, the flour, the toll and what
/// the wheel gave agree, and the trips spare more than they cost. On a river that stands still, or
/// at a wheel slower than their own stones, nobody goes.
#[test]
fn families_lived_by_household_days_grind_at_a_neighbours_mill_for_its_toll() {
    let (mut sim, owner, mill) = beside_a_wheel(0.5, true);
    let (flour, per_kg) = (good(&sim, "flour"), kwh_a_kg(&sim));
    let tolls = |sim: &Sim| sim.people().transfers.get(Channel::Toll, flour);
    let before = tolls(&sim);
    let [clock, told] = milling_days(&mut sim, owner, 4, |sim, day| {
        assert!(day.trips > 0, "somebody goes every day: {day}");
        let turned = given(sim, owner, mill);
        assert!(
            (turned - day.grain_kg * per_kg).abs() < 1e-6,
            "{turned} kWh for {day}"
        );
    });
    assert_eq!(clock, MillTrips::default(), "every day was by household");
    assert_eq!(told.ground, told.trips, "nobody goes for nothing: {told}");
    assert!((told.flour_kg - told.grain_kg * 0.98).abs() < 1e-6);
    assert!((told.toll_kg - told.flour_kg / 16.0).abs() < 1e-6);
    let paid = tolls(&sim) - before;
    assert!((paid - told.toll_kg).abs() < 1e-6, "{paid} kg paid");
    assert!(told.spared_h > told.sat_h, "{told}");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());

    // A twentieth of a kilowatt keeps them longer than their own stones do, and a bed that carries
    // no water turns nothing.
    let changed = |sim: &mut Sim, kw: f64, reach: Option<u32>| {
        for m in &mut sim.land_mut_for_tests().installations {
            m.rated_kw = kw;
            m.reach = reach.unwrap_or(m.reach);
        }
        let [_, told] = milling_days(sim, owner, 1, |_, _| {});
        assert_eq!(told.trips, 0, "{kw} kW: {told}");
    };
    changed(&mut sim, 0.05, None);
    changed(&mut sim, 0.5, Some(u32::MAX));
}

/// Slice B29: a member's morning, afternoon and evening are weighed before any of them is lived, so
/// a trip planned for the afternoon ends where the morning's left off: nobody sits at a slow mill
/// longer than the flour their household still wants takes, nor past the wheel's day.
#[test]
fn a_day_s_trips_to_a_mill_end_with_the_flour_wanted_and_with_the_wheels_day() {
    let kw = 0.25;
    let sat_grinding = |day: &MillTrips, per_kg: f64| {
        assert_eq!(day.ground, day.trips, "nobody sits for nothing: {day}");
        // Each session is rounded to a minute.
        let needed = day.grain_kg * per_kg / kw;
        assert!(
            (day.sat_h - needed).abs() <= day.trips as f64 / 60.0,
            "{needed} h of grinding: {day}"
        );
    };
    let (mut sim, owner, mill) = beside_a_wheel(kw, true);
    let per_kg = kwh_a_kg(&sim);
    let [_, told] = milling_days(&mut sim, owner, 6, |sim, day| {
        sat_grinding(day, per_kg);
        // No household's flour is brought past its days' store.
        let p = &sim.rules().people.household;
        let kcal = sim.rules().catalog.goods[good(sim, "flour")].kcal_per_kg;
        let mouths: usize = grown(sim)
            .iter()
            .filter(|&&(h, _)| h != owner)
            .map(|&(h, _)| sim.people().household(h).expect("one").members.len())
            .sum();
        let store = p.processed_food_days * mouths as f64 * p.daily_kcal_per_person / kcal;
        let kept = day.flour_kg - day.toll_kg;
        assert!(kept <= store + 1e-6, "{kept} of {store} kg: {day}");
    });
    assert!(told.trips > 0, "{told}");

    // Two hours are left of the wheel's day, six days running: the trips never take more. On most
    // days enough people come to take it all, two trips or more sharing it; on a day when only one
    // household wants flour, it goes home with what it wanted.
    let left_h = 2.0;
    let most = left_h * kw / per_kg;
    let mut days = Vec::new();
    for _ in 0..6 {
        let row = DriveDay {
            day: sim.now().day_index() + 1,
            turned_h: [(mill, DRIVE_HOURS - left_h)].into(),
            ..DriveDay::default()
        };
        sim.people_mut_for_tests().drive_days.insert(owner, row);
        let [_, told] = milling_days(&mut sim, owner, 1, |_, day| sat_grinding(day, per_kg));
        assert!(told.grain_kg <= most + 1e-6, "{most} kg: {told}");
        days.push(told);
    }
    let shared = |d: &&MillTrips| d.trips > 1 && d.grain_kg > most - 1.0;
    let spent = days.iter().filter(shared).count();
    let told: Vec<String> = days.iter().map(ToString::to_string).collect();
    assert!(spent > 3, "all but a kilogram of {most} kg: {told:#?}");
}

/// Slice B29: a mill is weighed by the hours sat at it, for no more than its day still holds and
/// than its household still wants, with what others of them have set out to grind counted as good
/// as home; and one that costs more hours than it spares is not offered.
#[test]
fn a_mill_is_weighed_by_the_hours_sat_at_it_and_by_what_is_left_to_grind() {
    let (mut sim, owner, mill) = beside_a_wheel(0.5, false);
    let per_kg = kwh_a_kg(&sim);
    let (customer, who) = *grown(&sim)
        .iter()
        .find(|&&(h, _)| h != owner && sim.people().household(h).expect("one").members.len() > 1)
        .expect("a neighbour with company");
    put(&mut sim, owner, &[("water_wheel", 1.0)]);
    put(&mut sim, customer, &[("grain", 400.0), ("flour", 0.0)]);
    let facts =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, who));
    let rate = |sim: &mut Sim, kw: f64| {
        let i = sim.land().installations.len() - 1;
        sim.land_mut_for_tests().installations[i].rated_kw = kw;
    };
    let fast = facts(&mut sim).expect("a mill to grind at");
    let kg = fast.left_h * 0.5 / per_kg;
    assert!(kg > 1.0 && kg <= sim.rules().people.household.carry_kg + 1e-9);
    // The same grain takes longer at a slower wheel, and spares less by just the hours more; at a
    // slower one still, none.
    rate(&mut sim, 0.25);
    let slow = facts(&mut sim).expect("worth going yet");
    assert!((slow.left_h - 2.0 * fast.left_h).abs() < 1e-9);
    let net = |f: &civ_agents::decide::MillFacts| f.left_h * f.saves_per_hour;
    let more_sat = slow.left_h - fast.left_h;
    assert!((net(&fast) - net(&slow) - more_sat).abs() < 1e-9);
    rate(&mut sim, 0.05);
    assert_eq!(facts(&mut sim), None, "slower than their own stones");
    rate(&mut sim, 0.25);
    // A wheel with half an hour left is weighed for half an hour, and one with a few minutes is not.
    let spent = |sim: &mut Sim, left_h: f64| {
        let row = DriveDay {
            day: sim.now().day_index(),
            turned_h: [(mill, DRIVE_HOURS - left_h)].into(),
            ..DriveDay::default()
        };
        sim.people_mut_for_tests().drive_days.insert(owner, row);
    };
    spent(&mut sim, 0.5);
    let left = facts(&mut sim).expect("half an hour of it").left_h;
    assert!((left - 0.5).abs() < 1e-6, "{left}");
    spent(&mut sim, 0.1);
    assert_eq!(facts(&mut sim), None, "less than a kilogram's grinding");
    sim.people_mut_for_tests().drive_days.clear();
    // Another of the household on the way there with part of it leaves the rest, and with all of
    // it, none.
    let home = sim.people().household(customer).expect("one").clone();
    let other = home.members.iter().copied().find(|&m| m != who);
    let other = other.expect("company");
    let sets_out = |sim: &mut Sim, minutes: u32| {
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if p.id == other {
                p.act.target = Target::Mill(mill);
                p.act.steps = vec![Step::Walk { to: home.home }, Step::Work { minutes }];
                p.act.step = 0;
            }
        }
    };
    sets_out(&mut sim, 60);
    let left = facts(&mut sim).expect("the rest").left_h;
    assert!((left - (slow.left_h - 1.0)).abs() < 1e-6, "{left}");
    sets_out(&mut sim, 600);
    assert_eq!(facts(&mut sim), None, "it is being seen to");
}

/// Slice B29: whoever comes with grain to a mill whose owner has sold its wheel, moved away or left
/// nobody at home since they set off grinds nothing and pays nobody, however the day is lived; and
/// one whose flour has come another way grinds none.
#[test]
fn a_mill_whose_owner_is_gone_by_the_time_they_come_grinds_nothing() {
    let (mut sim, owner, mill) = beside_a_wheel(0.5, false);
    let (customer, who) = grown(&sim)[1];
    let flour = good(&sim, "flour");
    let comes = |sim: &mut Sim, by_household: bool| {
        put(sim, customer, &[("grain", 100.0)]);
        let toll = sim.people().transfers.get(Channel::Toll, flour);
        let before = sim.people().mill_trips[usize::from(by_household)];
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.resolving_for_tests(ctx, by_household);
            pop.mill_grind_for_tests(ctx, who, mill, 60);
            pop.resolving_for_tests(ctx, false);
        });
        let trip = sim.people().mill_trips[usize::from(by_household)].since(&before);
        let paid = sim.people().transfers.get(Channel::Toll, flour) - toll;
        assert_eq!(trip.trips, 1);
        assert!((paid - trip.toll_kg).abs() < 1e-9);
        trip.grain_kg
    };
    let change = |sim: &mut Sim, f: &dyn Fn(&mut civ_agents::person::Household)| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == owner {
                f(x);
            }
        }
    };
    let there = sim.people().household(owner).expect("one").clone();
    for by_household in [false, true] {
        put(&mut sim, owner, &[("water_wheel", 1.0)]);
        put(&mut sim, customer, &[("flour", 0.0)]);
        assert!(comes(&mut sim, by_household) > 0.0, "it grinds");
        put(&mut sim, customer, &[("flour", 500.0)]);
        assert_eq!(comes(&mut sim, by_household), 0.0, "no flour wanted");
        put(&mut sim, customer, &[("flour", 0.0)]);
        put(&mut sim, owner, &[("water_wheel", 0.0)]);
        assert_eq!(comes(&mut sim, by_household), 0.0, "the wheel is sold");
        put(&mut sim, owner, &[("water_wheel", 1.0)]);
        change(&mut sim, &|x| x.settlement = None);
        assert_eq!(comes(&mut sim, by_household), 0.0, "they have moved");
        change(&mut sim, &|x| x.settlement = there.settlement);
        change(&mut sim, &|x| x.members.clear());
        assert_eq!(comes(&mut sim, by_household), 0.0, "nobody is left");
        change(&mut sim, &|x| x.members.clone_from(&there.members));
        assert!(comes(&mut sim, by_household) > 0.0, "as before");
    }
}

/// Slice B29, breadth-first: the two ways of living a day (ADR-0032 §2) send as much grain to a mill
/// next door, within a tenth. At one half an hour's walk away, where a trip hardly pays, they agree
/// within a third: households go oftener with less (read over fourteen days, a fifth more grain),
/// likely as a household day lives the fraction of a trip it wants as a shorter one.
#[test]
fn days_by_the_clock_and_by_household_send_much_the_same_grain_to_the_mill() {
    for (off, days, within) in [(0.0, 5, 0.1), (1200.0, 10, 1.0 / 3.0)] {
        let ground = [false, true].map(|by_household| {
            let (mut sim, owner, _) = beside_a_wheel(0.5, by_household);
            for m in &mut sim.land_mut_for_tests().installations {
                m.at[0] += off;
            }
            let told = milling_days(&mut sim, owner, days, |_, _| {});
            assert_eq!(told[usize::from(!by_household)], MillTrips::default());
            let told = told[usize::from(by_household)];
            println!("{off} m off, by household {by_household}: {told}");
            assert!(told.spared_h > told.sat_h, "{told}");
            told.grain_kg
        });
        let [clock, household] = ground;
        assert!(clock > 0.0);
        assert!(
            (household / clock - 1.0).abs() < within,
            "{clock} kg by the clock, {household} kg by household, {off} m off"
        );
    }
}
