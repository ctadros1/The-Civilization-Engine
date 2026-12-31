//! The day lived by household spread over the clock (live-scale slice L06.4, ADR-0032 as amended
//! 2026-12-30): off, it changes nothing; on, a world wholly lived by household is by the last minute
//! of each day the world its whole midnights make; and a save made between two of its households
//! goes on with the day as if never made.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::Approximations;
use civ_agents::person::Flow;
use civ_agents::population::{LAST_DUE_MIN, SavedCrew, SavedDay};
use civ_content::ContentRegistry;
use civ_core::time::MINUTES_PER_DAY;
use civ_core::{PermanentId, SimTime};
use civ_sim::persist::agents::SECTION_DAY_QUEUE;
use civ_sim::persist::{self, SECTION_META};
use civ_sim::{NewWorld, SPEED_1X, SPEED_MAX, Sim};
use commons_persist::{SaveDir, SaveKind};

/// Noon, when some households of a day spread over it have lived it and others have not.
const NOON: i64 = 12 * 60;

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

/// Two founding groups on a river valley with a fixed identity, lived ten days to a midnight: no
/// works, no bands and no water over the ground.
fn two_settlements() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Spread".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    sim.advance_to_midnight().expect("advances");
    sim
}

fn places(sim: &Sim) -> Vec<PermanentId> {
    sim.land().settlements.iter().map(|s| s.id).collect()
}

/// [`two_settlements`], both lived by household from now on, their days spread or whole.
fn by_household(spread: bool) -> Sim {
    let mut sim = two_settlements();
    sim.set_household_days_spread(spread);
    let all = places(&sim);
    sim.set_household_resolved(all);
    sim
}

/// The people living in settlement `s`.
fn residents(sim: &Sim, s: PermanentId) -> Vec<PermanentId> {
    let people = sim.people();
    people
        .people
        .iter()
        .filter(|(_, p)| {
            people
                .household(p.household)
                .is_some_and(|x| x.settlement == Some(s))
        })
        .map(|(_, p)| p.id)
        .collect()
}

/// Whether every one of settlement `s` is parked, or if not `parked`, about a day of their own.
fn all_parked(sim: &Sim, s: PermanentId, parked: bool) -> bool {
    residents(sim, s).iter().all(|id| {
        let p = sim.people().person(*id).expect("lives");
        p.act.steps.is_empty() == parked
    })
}

fn left(sim: &Sim) -> usize {
    sim.people().households_left().count()
}

/// Advances to minute `minute` of the day that is `days` midnights ahead.
fn advance_to(sim: &mut Sim, days: i64, minute: i64) {
    for _ in 0..days {
        sim.advance_to_midnight().expect("advances");
    }
    let ahead = minute - sim.now().minute_of_day();
    assert!(ahead >= 0, "minute {minute} is gone");
    sim.advance_minutes(ahead).expect("advances");
}

fn save(sim: &mut Sim, dir: &Path) -> PathBuf {
    let saves = SaveDir::create(dir, civ_schema::SAVE_EXTENSION).expect("save dir");
    persist::save(sim, &saves, SaveKind::Manual, "spread")
        .expect("saves")
        .path
}

fn load(path: &Path) -> Sim {
    persist::load(path, content()).expect("loads")
}

/// The sections that differ but for `meta`, and for the queue if not `with_queue`.
fn differing(a: &Sim, b: &Sim, with_queue: bool) -> Vec<String> {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len(), "as many sections");
    a.iter()
        .zip(&b)
        .filter(|(x, _)| x.tag != SECTION_META && (with_queue || x.tag != SECTION_DAY_QUEUE))
        .filter(|(x, y)| x.tag != y.tag || x.bytes != y.bytes)
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

fn assert_same(what: &str, a: &Sim, b: &Sim) {
    let d = differing(a, b, true);
    assert!(d.is_empty(), "{what}: sections differ: {d:?}");
}

/// Dates the chronicle by the day alone: an entry of a day spread is of the minute it was lived,
/// where one of a whole midnight is of midnight. Nothing reads more than its day.
fn date_the_chronicle_by_the_day(sim: &mut Sim) {
    for e in &mut sim.people_mut_for_tests().chronicle {
        e.at = SimTime::from_minutes(e.at.day_index() * MINUTES_PER_DAY);
    }
}

/// Two worlds one of whose days are spread are the same by 23:59, when all have lived the day.
fn assert_same_by_the_days_end(whole: &mut Sim, spread: &mut Sim) {
    for sim in [&mut *whole, &mut *spread] {
        advance_to(sim, 0, MINUTES_PER_DAY - 1);
        date_the_chronicle_by_the_day(sim);
        assert_eq!(left(sim), 0, "everyone has lived the day");
    }
    assert_eq!(whole.now(), spread.now());
    let d = differing(whole, spread, false);
    assert!(
        d.is_empty(),
        "{:?}: sections differ whole and spread: {d:?}",
        spread.now().date()
    );
}

/// Lives `days` days whole and spread side by side, compared at the end of each. How many of them
/// were the first of a month.
fn lives_the_same_whole_and_spread(days: usize) -> usize {
    let (mut whole, mut spread) = (by_household(false), by_household(true));
    let mut firsts = 0;
    for _ in 0..days {
        advance_to(&mut whole, 1, NOON);
        advance_to(&mut spread, 1, NOON);
        assert_eq!(left(&whole), 0, "lived at midnight");
        assert!(left(&spread) > 0, "still being lived at noon");
        firsts += usize::from(spread.now().date().day == 1);
        assert_same_by_the_days_end(&mut whole, &mut spread);
    }
    firsts
}

#[test]
fn spread_and_undone_before_a_midnight_the_days_are_lived_as_ever() {
    let mut straight = by_household(false);
    assert!(!straight.household_days_spread(), "off unless set");
    let mut undone = two_settlements();
    undone.set_household_days_spread(true);
    undone.set_household_days_spread(false);
    let all = places(&undone);
    undone.set_household_resolved(all);
    advance_to(&mut straight, 0, NOON);
    advance_to(&mut undone, 0, NOON);
    undone.set_household_days_spread(true);
    undone.set_household_days_spread(false);
    for day in 1..=4 {
        advance_to(&mut straight, 1, NOON);
        advance_to(&mut undone, 1, NOON);
        assert!(!undone.people().day_under_way());
        assert_same(&format!("day {day}"), &straight, &undone);
    }
}

#[test]
fn every_household_is_due_once_in_the_order_of_a_whole_midnight() {
    let mut sim = by_household(true);
    sim.advance_to_midnight().expect("advances");
    let people = sim.people();
    let due: Vec<(PermanentId, u16)> = people.households_left().collect();
    let once: BTreeSet<PermanentId> = due.iter().map(|&(h, _)| h).collect();
    let all: BTreeSet<PermanentId> = people.households.iter().map(|(_, h)| h.id).collect();
    assert_eq!(due.len(), once.len(), "each once");
    assert_eq!(once, all, "everyone's");
    assert_eq!(due.first().expect("households").1, 1, "from 00:01");
    assert!(due.windows(2).all(|w| w[0].1 <= w[1].1));
    assert!(due.iter().all(|&(_, m)| i64::from(m) <= LAST_DUE_MIN));
    let place = |h: PermanentId| people.household(h).and_then(|x| x.settlement);
    assert!(
        due.windows(2).all(|w| place(w[0].0) <= place(w[1].0)),
        "places in id order"
    );
    // Each lives at its minute, whoever is due later still waits, and nobody is late.
    let halfway = due[due.len() / 2].1;
    advance_to(&mut sim, 0, i64::from(halfway));
    let still: Vec<(PermanentId, u16)> = sim.people().households_left().collect();
    let expected: Vec<(PermanentId, u16)> =
        due.iter().copied().filter(|&(_, m)| m > halfway).collect();
    assert_eq!(still, expected);
    advance_to(&mut sim, 0, LAST_DUE_MIN);
    assert_eq!(left(&sim), 0);
    assert!(sim.people().day_under_way(), "parked until midnight");
    assert!(sim.people().resolution_problems().is_empty());
}

#[test]
fn a_world_wholly_by_household_is_the_same_at_each_days_end_whole_or_spread() {
    // Forty days hold a month's end wherever they begin.
    assert!(lives_the_same_whole_and_spread(40) > 0, "a month began");
}

/// What a day stops making at (ADR-0032 §2, amended 2026-12-31) is asked of the household's own
/// stores and books, so a day spread over the clock stops where a whole one does: with every home
/// out of bread, and flour and wood for months, as much is baked in both, and no home's bread passes
/// what it keeps.
#[test]
fn a_day_that_stops_once_enough_is_made_is_the_same_whole_or_spread() {
    let (mut whole, mut spread) = (by_household(false), by_household(true));
    let rules = whole.rules().clone();
    let (goods, params) = (rules.catalog.goods.clone(), rules.people.clone());
    let good = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (bread, flour) = (good("core:good/bread"), good("core:good/flour"));
    let wood = good("core:good/firewood");
    for sim in [&mut whole, &mut spread] {
        advance_to(sim, 1, MINUTES_PER_DAY - 1);
    }
    for sim in [&mut whole, &mut spread] {
        let now = sim.now();
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            x.stores = civ_agents::population::stores_now(x, now, &params, &goods);
            x.stores_at = now;
            for (kg, d) in x.stores.iter_mut().zip(&goods) {
                if d.edible() && !d.kept_back() {
                    *kg = 0.0;
                }
            }
            x.stores[flour] = 300.0;
            x.stores[wood] = 1_000.0;
        }
    }
    let baked = |sim: &Sim| -> f64 {
        let homes = sim.people().households.iter();
        homes.map(|(_, x)| x.flows.get(Flow::Made, bread)).sum()
    };
    let before = baked(&whole);
    for _ in 0..3 {
        advance_to(&mut whole, 1, NOON);
        advance_to(&mut spread, 1, NOON);
        assert_same_by_the_days_end(&mut whole, &mut spread);
        for (_, x) in whole.people().households.iter() {
            let keeps = params.household.ready_food_days
                * params.household.daily_kcal_per_person
                * x.members.len() as f64;
            let held = x.stores[bread] * goods[bread].kcal_per_kg;
            // A minute of the quickest baking beyond it, as sessions are kept in whole minutes.
            assert!(held <= keeps + 300.0, "{held:.0} of {keeps:.0} kcal kept");
        }
    }
    assert!(baked(&whole) > before, "nobody baked");
}

// The year takes tens of minutes, so it is run by hand:
// `cargo test -p civ-sim --profile simcheck --test scenes spread_day:: -- --ignored`.
#[test]
#[ignore = "a year of life twice over"]
fn a_year_wholly_by_household_is_the_same_at_each_days_end_whole_or_spread() {
    assert!(lives_the_same_whole_and_spread(366) >= 12);
}

#[test]
fn a_mode_changed_for_the_first_of_a_month_changes_the_day_after_it() {
    // A change held for a midnight comes after that day has begun, whole or spread: the first is
    // lived with the approximations of the month that ended, and the second with the new ones.
    let (mut whole, mut spread) = (by_household(false), by_household(true));
    while spread.now().plus_minutes(MINUTES_PER_DAY).date().day != 1 {
        for sim in [&mut whole, &mut spread] {
            sim.advance_to_midnight().expect("advances");
        }
    }
    let catalog = spread.rules().catalog.clone();
    let approx = |sim: &Sim| sim.people().saved_day(&catalog).expect("under way").approx;
    for (speed, first, second) in [
        (SPEED_MAX, Approximations::NONE, Approximations::ACCELERATED),
        (SPEED_1X, Approximations::ACCELERATED, Approximations::NONE),
    ] {
        for sim in [&mut whole, &mut spread] {
            advance_to(sim, 0, NOON);
            sim.set_speed(speed).expect("a speed");
        }
        assert_same_by_the_days_end(&mut whole, &mut spread);
        for expected in [first, second] {
            for sim in [&mut whole, &mut spread] {
                sim.advance_to_midnight().expect("advances");
            }
            assert_eq!(approx(&spread), expected);
            assert_same_by_the_days_end(&mut whole, &mut spread);
        }
        // The change back is held for the midnight after the day now beginning.
        for sim in [&mut whole, &mut spread] {
            sim.advance_to_midnight().expect("advances");
        }
    }
}

#[test]
fn a_save_in_the_middle_of_the_day_lives_on_as_if_never_made() {
    // One place by household beside one by the minute, saved just after midnight, in the middle of
    // the day and once everyone has lived it.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let s = places(&sim)[1];
    sim.set_household_days_spread(true);
    sim.set_household_resolved([s]);
    advance_to(&mut sim, 1, 0);
    let all = left(&sim);
    for minute in [37, 11 * 60 + 17, 23 * 60] {
        advance_to(&mut sim, 1, minute);
        match minute {
            37 => assert!(left(&sim) > 0),
            1380 => assert_eq!(left(&sim), 0),
            _ => assert!((1..all).contains(&left(&sim)), "half of them have lived it"),
        }
        let path = save(&mut sim, dir.path());
        let mut resumed = load(&path);
        assert_eq!(resumed.household_resolved(), &BTreeSet::from([s]));
        assert!(!resumed.household_days_spread(), "a setting, never saved");
        assert_same(&format!("as saved at {minute}"), &sim, &resumed);
        resumed.set_household_days_spread(true);
        resumed.set_household_resolved([s]);
        for (days, at) in [(0, MINUTES_PER_DAY - 1), (1, 0), (0, NOON), (2, 600)] {
            advance_to(&mut sim, days, at);
            advance_to(&mut resumed, days, at);
            let what = format!("saved at {minute}, then {:?}", sim.now().date());
            assert_same(&what, &sim, &resumed);
        }
    }
}

#[test]
fn a_loaded_world_lives_its_day_out_and_is_detailed_from_the_next_midnight() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let s = places(&sim)[1];
    sim.set_household_days_spread(true);
    sim.set_household_resolved([s]);
    advance_to(&mut sim, 1, NOON);
    let path = save(&mut sim, dir.path());
    // Nobody sets a resolution, nor has days spread.
    let mut loaded = load(&path);
    assert_eq!(left(&loaded), left(&sim));
    assert!(left(&loaded) > 0);
    loaded.advance_minutes(1).expect("advances");
    assert!(all_parked(&loaded, s, true), "none takes the day up twice");
    advance_to(&mut loaded, 0, MINUTES_PER_DAY - 1);
    assert_eq!(left(&loaded), 0, "its households live the rest of it");
    assert!(all_parked(&loaded, s, true));
    loaded.advance_to_midnight().expect("advances");
    assert!(loaded.household_resolved().is_empty());
    assert!(!loaded.people().day_under_way());
    loaded.advance_minutes(1).expect("advances");
    assert!(all_parked(&loaded, s, false), "everyone decided");
    assert!(loaded.people().resolution_problems().is_empty());
}

#[test]
fn whoever_has_yet_to_live_the_day_is_shown_living_yesterdays() {
    let mut sim = by_household(true);
    advance_to(&mut sim, 1, MINUTES_PER_DAY - 1);
    // Where the day now ending had everyone two minutes into it.
    let early = sim.now().plus_minutes(2 - sim.now().minute_of_day());
    let everyone: Vec<PermanentId> = sim.people().people.iter().map(|(_, p)| p.id).collect();
    let yesterday: Vec<(PermanentId, String)> = everyone
        .into_iter()
        .filter_map(|id| Some((id, format!("{:?}", sim.people().day_block(id, early)?))))
        .collect();
    advance_to(&mut sim, 1, 2);
    let waiting: BTreeSet<PermanentId> = sim.people().households_left().map(|(h, _)| h).collect();
    let mut shown = 0;
    for (id, block) in yesterday {
        let people = sim.people();
        if !people
            .person(id)
            .is_some_and(|p| waiting.contains(&p.household))
        {
            continue;
        }
        let now = people.day_block(id, sim.now()).expect("shown somewhere");
        assert_eq!(format!("{now:?}"), block);
        shown += 1;
    }
    assert!(shown > 0, "most are still to live the day");
}

/// A day under way in `sim` with something of everything a place half lived holds.
fn a_day_of_everything(sim: &Sim) -> SavedDay {
    let s = places(sim)[1];
    let who = residents(sim, s);
    let home = sim.people().person(who[0]).expect("lives").household;
    let now = sim.now();
    SavedDay {
        midnight: now.plus_minutes(-now.minute_of_day()),
        approx: Approximations {
            leisure_blocks: true,
            household_view: false,
            views_by_party: true,
        },
        resolved: places(sim).into_iter().collect(),
        held: BTreeSet::from([places(sim)[0]]),
        places: vec![(s, vec![(home, 1300)])],
        company: vec![(who[1], 95, 2)],
        relating: vec![(who[1], 400.5, 95.0, 1040.0)],
        crews: vec![SavedCrew {
            works: s,
            who: who[2],
            activity: 3,
            minutes: 240,
        }],
        alongside: vec![(home, 1, Some(who[0]), 2.5), (home, 1, None, 1.25)],
    }
}

#[test]
fn what_a_place_half_lived_holds_is_saved() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let catalog = sim.rules().catalog.clone();
    sim.advance_minutes(NOON).expect("advances");
    let day = a_day_of_everything(&sim);
    sim.people_mut_for_tests()
        .restore_day(day.clone(), &catalog);
    assert_eq!(sim.people().saved_day(&catalog).as_ref(), Some(&day));
    let path = save(&mut sim, dir.path());
    let loaded = load(&path);
    assert_eq!(loaded.people().saved_day(&catalog), Some(day));
}

#[test]
fn a_save_whose_day_under_way_is_another_day_is_refused() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let catalog = sim.rules().catalog.clone();
    sim.advance_minutes(NOON).expect("advances");
    let mut day = a_day_of_everything(&sim);
    day.midnight = day.midnight.plus_minutes(-MINUTES_PER_DAY);
    sim.people_mut_for_tests().restore_day(day, &catalog);
    let path = save(&mut sim, dir.path());
    let Err(why) = persist::load(&path, content()) else {
        panic!("loaded")
    };
    assert!(format!("{why}").contains("day under way"), "{why}");
}

/// The clock may stop part way through a midnight, the day that ends there lived but not yet let
/// go: only a crash save is made there, and it can be looked at.
#[test]
fn a_crash_save_part_way_through_a_midnight_leaves_out_the_day_that_ended_there() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = by_household(true);
    advance_to(&mut sim, 1, MINUTES_PER_DAY - 1);
    // One piece of work at a time, to the first of the midnight's.
    while sim.now().minute_of_day() != 0 {
        sim.advance_minutes_or_stop(1, &mut || true)
            .expect("advances");
    }
    assert!(sim.part_way() && sim.people().day_under_way());
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    assert!(persist::save(&mut sim, &saves, SaveKind::Manual, "spread").is_err());
    let saved = persist::save(&mut sim, &saves, SaveKind::Crash, "spread").expect("saves");
    let loaded = load(&saved.path);
    assert_eq!(loaded.now(), sim.now());
    assert!(!loaded.people().day_under_way());
}
