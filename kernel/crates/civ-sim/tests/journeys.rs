//! Goods and word between places lived by household (slice B12, ADR-0032 as amended 2026-12-30):
//! off, days are lived as ever; on, a member's own weighed trips are journeys, at most one a day,
//! and what passes at their far ends is what passes when the trip is lived by the minute. Nothing
//! is lost or made on the way, a save between two journeys goes on as if never made, and a world is
//! the same whole or spread.

use std::collections::BTreeSet;

use civ_agents::ledger::Trade;
use civ_agents::person::{Flows, KnowSource};
use civ_agents::population::{
    JourneyCounts, LAST_DUE_MIN, REPORTS_HELD, SavedJourneys, burn_rate, unaccounted,
};
use civ_agents::reports::{PriceReport, ReportHow};
use civ_agents::{Behavior, Sex};
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::Sim;

use crate::fetch::{Scene, bought_by, contact, good, households_of, plant_reports, scene, world};
use crate::spread_day::{
    advance_to, assert_same, assert_same_by_the_days_end, load, places, residents, save,
};

/// Days a scene waits at most for a trip its people choose for themselves.
const WAIT: usize = 40;

/// Every place is lived by household from the next midnight on, or from this one where the clock
/// stands at one, with journeys or without.
fn by_household_from_now(sim: &mut Sim, journeys: bool) {
    let all = places(sim);
    sim.set_household_resolved(all);
    sim.set_household_journeys(journeys);
}

/// Makes `mother` the mother of up to six of the grown people of `place`, as if they had married
/// away: the kin a visit is worth most for.
fn kin_across(sim: &mut Sim, mother: PermanentId, place: PermanentId) {
    let now = sim.now();
    let mut grown = residents(sim, place);
    grown.sort_unstable();
    grown.retain(|&id| {
        sim.people()
            .person(id)
            .is_some_and(|p| p.age_years(now) >= 16.0)
    });
    assert!(!grown.is_empty(), "someone grown lives there");
    let records = &mut sim.people_mut_for_tests().records;
    for id in grown.into_iter().take(6) {
        records.get_mut(&id).expect("on record").mother = Some(mother);
    }
}

/// A grown woman among `of`, the first by id.
fn a_woman(sim: &Sim, of: &[PermanentId]) -> PermanentId {
    let mut of = of.to_vec();
    of.sort_unstable();
    of.into_iter()
        .find(|&id| {
            sim.people()
                .person(id)
                .is_some_and(|p| p.sex == Sex::Female && p.age_years(sim.now()) >= 18.0)
        })
        .expect("a grown woman")
}

/// Two places an hour and three quarters' walk apart, with a woman of the first who has children
/// grown in the second, at a midnight.
fn kin_in_two_places() -> Sim {
    let mut sim = world(10, 30, &[30]);
    sim.advance_to_midnight().expect("advances");
    let [a, b] = places(&sim)[..] else {
        panic!("two settlements");
    };
    let of_a = residents(&sim, a);
    let mother = a_woman(&sim, &of_a);
    kin_across(&mut sim, mother, b);
    sim
}

/// The buyer is told of the seller's sickles today, as it was first told.
fn told_again(sim: &mut Sim, buyer: PermanentId, told: &[PriceReport]) {
    let day = sim.now().day_index();
    for r in told {
        sim.people_mut_for_tests()
            .reports
            .note(buyer, PriceReport { day, ..*r });
    }
}

/// The scene of the sickles at a midnight, so that no day is half lived by the minute first.
fn sickles() -> Scene {
    let mut s = scene();
    s.sim.advance_to_midnight().expect("advances");
    s
}

/// The reports the buyer is planted with, taken up again each day by [`told_again`].
fn first_told(s: &mut Scene) -> Vec<PriceReport> {
    plant_reports(&mut s.sim, s.buyer, s.seller, s.sickle);
    s.sim
        .people()
        .reports
        .of(s.buyer)
        .iter()
        .filter(|r| r.seller == s.seller && usize::from(r.good) == s.sickle)
        .copied()
        .collect()
}

/// The books, to hold later ones of the same world against: what everyone holds, and what came and
/// went since the counters began, which no save keeps.
struct Books {
    held: Vec<f64>,
    flows: Flows,
}

fn books(sim: &Sim) -> Books {
    Books {
        held: sim.people().goods_held(),
        flows: sim.people().flows(),
    }
}

/// Every good, coin among them, held now is what was held plus what entered less what left.
fn assert_balanced(what: &str, sim: &Sim, before: &Books) {
    let now = books(sim);
    let gaps = unaccounted(
        sim.rules().catalog.goods.len(),
        (&before.held, &before.flows),
        (&now.held, &now.flows),
    );
    assert!(gaps.is_empty(), "{what}: unaccounted for: {gaps:?}");
}

/// The journeys of the day as a save would keep them.
fn todays(sim: &Sim) -> SavedJourneys {
    let (list, lived) = sim.people().journeys_for_tests();
    SavedJourneys {
        list: list.to_vec(),
        lived: lived as u32,
    }
}

/// Of a day's journeys: nobody goes twice, each goes from where they live to another place, and one
/// at most of a household goes to buy.
fn assert_sound(sim: &Sim, of: &SavedJourneys) {
    let pop = sim.people();
    assert!(of.list.windows(2).all(|w| w[0].who < w[1].who), "{of:?}");
    let mut buying = BTreeSet::new();
    for j in &of.list {
        assert_ne!(j.from, j.to);
        assert!(i64::from(j.takes) <= MINUTES_PER_DAY, "{j:?}");
        if let Some(p) = pop.person(j.who)
            && j.seller.is_some()
        {
            assert!(buying.insert(p.household), "two of a household: {of:?}");
        }
    }
}

/// Off, and set and unset again before a midnight, nobody so much as weighs a journey, in places
/// whose people would: with it on the same days hold them.
#[test]
fn journeys_set_and_unset_before_a_midnight_leave_the_days_as_ever() {
    let [mut straight, mut undone, mut on] = [0; 3].map(|_| kin_in_two_places());
    assert!(!straight.household_journeys(), "off unless set");
    by_household_from_now(&mut straight, false);
    by_household_from_now(&mut undone, false);
    by_household_from_now(&mut on, true);
    for day in 1..=5 {
        undone.set_household_journeys(true);
        undone.set_household_journeys(false);
        advance_to(&mut on, 1, 12 * 60);
        for sim in [&mut straight, &mut undone] {
            advance_to(sim, 1, 12 * 60);
            assert_eq!(todays(sim), SavedJourneys::default());
            assert_eq!(*sim.people().journey_counts(), JourneyCounts::default());
        }
        assert_same(&format!("day {day}"), &straight, &undone);
    }
    let wanted = on.people().journey_counts().wanted;
    assert!(wanted > 0.0, "on, they are weighed");
}

/// Lives the scene of the sickles by household for up to [`WAIT`] days, until somebody of the
/// first place has bought there for food. The purchase, if any.
fn bought_for_food(s: &mut Scene, journeys: bool) -> Option<Trade> {
    let told = first_told(s);
    by_household_from_now(&mut s.sim, journeys);
    let (before, from) = (books(&s.sim), s.sim.now());
    let mut found = None;
    for _ in 0..WAIT {
        s.sim.advance_to_midnight().expect("advances");
        assert_balanced("a day lived by household", &s.sim, &before);
        assert_sound(&s.sim, &todays(&s.sim));
        let goods = &s.sim.rules().catalog.goods;
        found = bought_by(&s.sim, s.b, s.a).into_iter().find(|t| {
            t.at >= from
                && t.seller == s.seller
                && usize::from(t.good) == s.sickle
                && goods[usize::from(t.payment)].kcal_per_kg > 0.0
        });
        if found.is_some() {
            break;
        }
        told_again(&mut s.sim, s.buyer, &told);
    }
    found
}

/// The first place has grain for years and no sickle; a household of the second has sickles to
/// spare and hardly any food. Both lived by household, someone walks over, and the grain one had
/// over is what the other eats. Without journeys nothing passes, however long they are told.
#[test]
fn what_one_place_has_over_feeds_another_when_both_are_lived_by_household() {
    let mut s = sickles();
    let trade = bought_for_food(&mut s, true).expect("someone went over and paid in food");
    assert!(trade.units > 0.0 && trade.paid > 0.0, "{trade:?}");
    assert_eq!(trade.from, Some(s.a));
    let pop = s.sim.people();
    let home = pop.household(trade.buyer).expect("the buyer's household");
    assert_eq!(home.settlement, Some(s.a));
    assert!(home.stores[s.sickle] > 0.0, "the sickle came home");
    assert!(contact(&s.sim, s.a, s.b).0 > 0, "counted between the two");
    let counts = pop.journey_counts();
    assert!(counts.came[1] > 0, "{counts:?}");
    assert!(counts.lived_min > 0 && counts.charged_min > 0);
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    assert!(pop.resolution_problems().is_empty());

    let mut off = sickles();
    let had = contact(&off.sim, off.a, off.b);
    assert_eq!(bought_for_food(&mut off, false), None);
    assert_eq!(contact(&off.sim, off.a, off.b), had, "nobody went");
}

/// A craft that nobody of the scene's places may know of but whom it is given to.
const CRAFT: &str = "core:technique/rotary_quern";

/// The scene of the sickles, where a woman of the seller's household has grown children in the first
/// place, and alone knows of [`CRAFT`]; nobody of the first place holds a price of the second's.
/// With news of crafts told whenever two sit together. The scene and the craft.
fn news_to_tell() -> (Scene, usize) {
    let mut s = sickles();
    s.sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .word
        .share_routine = 1.0;
    let of_the_seller = s
        .sim
        .people()
        .household(s.seller)
        .expect("seller")
        .members
        .clone();
    let who = a_woman(&s.sim, &of_the_seller);
    kin_across(&mut s.sim, who, s.a);
    let craft = s
        .sim
        .rules()
        .catalog
        .technique_index(CRAFT)
        .expect("the craft");
    let pop = s.sim.people_mut_for_tests();
    pop.reports.held.clear();
    for (_, p) in pop.people.iter_mut() {
        p.knows.retain(|k| usize::from(k.technique) != craft);
    }
    s.sim
        .introduce_technique(who, CRAFT, false)
        .expect("she finds it");
    (s, craft)
}

/// Whether a household of the first place holds a price of the seller's told by someone of the
/// second, and whether anyone there has heard of `craft` from someone of the second.
fn heard_across(s: &Scene, craft: usize) -> (bool, bool) {
    let pop = s.sim.people();
    let there: BTreeSet<PermanentId> = residents(&s.sim, s.b).into_iter().collect();
    let price = households_of(&s.sim, s.a).into_iter().any(|h| {
        pop.reports.of(h).iter().any(|r| {
            r.market == s.b
                && r.how == ReportHow::Told
                && r.from.is_some_and(|p| there.contains(&p))
        })
    });
    let find = residents(&s.sim, s.a).into_iter().any(|m| {
        pop.person(m)
            .and_then(|p| p.know(craft))
            .is_some_and(|k| matches!(k.source, KnowSource::Taught(q) if there.contains(&q)))
    });
    (price, find)
}

/// Kin in the next place are visited from a place lived by household, and what is asked there for
/// goods, and a craft lately found there, are heard of at its hearth. Without journeys neither ever
/// is.
#[test]
fn a_price_and_a_find_are_heard_of_in_the_next_place() {
    let (mut s, craft) = news_to_tell();
    assert_eq!(heard_across(&s, craft), (false, false), "nothing yet");
    by_household_from_now(&mut s.sim, true);
    let mut days = 0;
    while heard_across(&s, craft) != (true, true) {
        assert!(days < WAIT, "heard: {:?}", heard_across(&s, craft));
        s.sim.advance_to_midnight().expect("advances");
        days += 1;
    }
    let pop = s.sim.people();
    assert!(pop.journey_counts().came[0] > 0, "by visits");
    let visits: u32 = pop.contacts.years.values().map(|c| c.visits).sum();
    assert!(visits >= pop.journey_counts().came[0], "each is counted");
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());

    let (mut off, craft) = news_to_tell();
    by_household_from_now(&mut off.sim, false);
    for _ in 0..days {
        off.sim.advance_to_midnight().expect("advances");
        assert_eq!(heard_across(&off, craft), (false, false));
    }
}

/// A trip to buy is drawn, paid for in minutes and waits its turn. The books balance before it is
/// lived, once it is, and in a world saved while it waited, which goes on as the one never saved.
#[test]
fn goods_and_money_are_conserved_over_a_day_and_over_a_save_between_its_journeys() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut s = sickles();
    let told = first_told(&mut s);
    by_household_from_now(&mut s.sim, true);
    s.sim.set_household_days_spread(true);
    let before = books(&s.sim);
    let to_the_seller = Some((s.seller, false));
    let mut waited = 0;
    loop {
        assert!(waited < WAIT, "nobody set out for the seller's door");
        waited += 1;
        s.sim.advance_to_midnight().expect("advances");
        told_again(&mut s.sim, s.buyer, &told);
        advance_to(&mut s.sim, 0, LAST_DUE_MIN);
        let today = todays(&s.sim);
        assert_eq!(today.lived, 0, "none is lived before the last household");
        assert_sound(&s.sim, &today);
        assert_balanced("before the journeys", &s.sim, &before);
        if today.list.iter().any(|j| j.seller == to_the_seller) {
            break;
        }
        advance_to(&mut s.sim, 0, MINUTES_PER_DAY - 1);
        assert_balanced("after the journeys", &s.sim, &before);
    }
    let bought = contact(&s.sim, s.a, s.b).0;
    let path = save(&mut s.sim, dir.path());
    let mut loaded = load(&path);
    // Rules and settings are never saved: what the scene set is set again.
    let rules = loaded.rules_mut_for_tests().expect("rules of its own");
    rules.people = s.sim.rules().people.clone();
    rules.catalog = s.sim.rules().catalog.clone();
    assert_eq!(todays(&loaded), todays(&s.sim), "they wait as they waited");
    assert_same("as saved", &s.sim, &loaded);
    by_household_from_now(&mut loaded, true);
    loaded.set_household_days_spread(true);
    let as_loaded = books(&loaded);
    for (sim, before) in [(&mut s.sim, &before), (&mut loaded, &as_loaded)] {
        advance_to(sim, 0, MINUTES_PER_DAY - 1);
        let today = todays(sim);
        assert_eq!(today.lived as usize, today.list.len(), "all are done");
        assert_balanced("the day's end", sim, before);
        assert!(contact(sim, s.a, s.b).0 > bought, "someone bought");
    }
    assert_same("at the day's end", &s.sim, &loaded);
    for (sim, before) in [(&mut s.sim, &before), (&mut loaded, &as_loaded)] {
        advance_to(sim, 1, 12 * 60);
        assert_balanced("the next noon", sim, before);
    }
    assert_same("at the next noon", &s.sim, &loaded);
}

/// The far ends of a day's journeys are lived after every place's day, whole or spread, in one
/// order: by the last minute of each day the two are one world, and as much was wanted, drawn and
/// lived in both.
#[test]
fn a_world_with_journeys_is_the_same_at_each_days_end_whole_or_spread() {
    let (mut whole, mut spread) = (kin_in_two_places(), kin_in_two_places());
    for sim in [&mut whole, &mut spread] {
        by_household_from_now(sim, true);
    }
    spread.set_household_days_spread(true);
    for _ in 0..25 {
        for sim in [&mut whole, &mut spread] {
            advance_to(sim, 1, 0);
        }
        assert_same_by_the_days_end(&mut whole, &mut spread);
        let today = todays(&whole);
        assert_sound(&whole, &today);
        assert_eq!(today, todays(&spread));
        assert_eq!(
            whole.people().journey_counts(),
            spread.people().journey_counts()
        );
        for sim in [&whole, &spread] {
            assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
            assert!(sim.people().resolution_problems().is_empty());
        }
    }
    let counts = whole.people().journey_counts();
    assert!(counts.came[0] > 0, "kin were visited: {counts:?}");
}

/// Whoever goes burns what their walk asks over the day and keeps the company they found: being
/// set down at home after the far end leaves them neither idle nor alone for the day.
#[test]
fn whoever_goes_pays_for_the_walk_and_keeps_the_company_they_found() {
    let mut sim = kin_in_two_places();
    by_household_from_now(&mut sim, true);
    let mut seen = 0;
    for _ in 0..WAIT {
        sim.advance_to_midnight().expect("advances");
        let (now, today) = (sim.now(), todays(&sim));
        let away: BTreeSet<PermanentId> = today.list.iter().map(|j| j.who).collect();
        let (params, activities) = (&sim.rules().people, &sim.rules().catalog.activities);
        let par_of = |b: Behavior| {
            let found = activities.iter().find(|a| a.behavior == b);
            found.map(|a| a.par).expect("in the content")
        };
        let doy = civ_land::day_of_year(now.day_index());
        let sunrise = civ_agents::needs::daylight(params.latitude_deg, doy).0;
        let awake = (MINUTES_PER_DAY - sunrise) as f64;
        for j in &today.list {
            if activities[usize::from(j.activity)].behavior != Behavior::Visit {
                continue;
            }
            let p = sim.people().person(j.who).expect("lives");
            // At the least at rest but for the walk, and no company but what they found.
            let rest = par_of(Behavior::Rest).min(params.energy.idle_par);
            let walk = f64::from(j.takes - j.work);
            let par = rest + (params.energy.walk_par - rest) * walk / awake;
            let least = burn_rate(p, now, params, par);
            assert!(
                p.burn_kcal_min >= least * 0.999,
                "{} of {least}",
                p.burn_kcal_min
            );
            let there = residents(&sim, j.to);
            let there = there.iter().filter(|m| !away.contains(m)).count();
            let quality = (params.social.quality_per_companion * there as f64).min(1.0);
            let found = quality * f64::from(j.work) / awake;
            assert!(
                found > 0.0 && f64::from(p.company) >= found * 0.999,
                "{found}"
            );
            seen += 1;
        }
        if seen > 0 {
            return;
        }
    }
    panic!("nobody set out on a visit");
}

/// The journeys of a day go to places lived by the minute as well, whose people are about their own
/// day; nobody there is moved by it.
#[test]
fn a_place_lived_by_the_minute_is_visited_from_one_lived_by_household() {
    let mut sim = kin_in_two_places();
    let [a, b] = places(&sim)[..] else {
        panic!("two settlements");
    };
    sim.set_household_resolved([a]);
    sim.set_household_journeys(true);
    let mut waited = 0;
    while sim.people().journey_counts().came[0] == 0 {
        assert!(waited < WAIT, "{:?}", sim.people().journey_counts());
        sim.advance_to_midnight().expect("advances");
        waited += 1;
    }
    let today = todays(&sim);
    assert!(today.list.iter().all(|j| j.from == a && j.to == b));
    assert!(sim.people().resolution_problems().is_empty());
    sim.advance_minutes(MINUTES_PER_DAY / 2).expect("advances");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// Someone come by the minute to a place whose day is spread over the clock meets nobody there who
/// is on a journey that day, and everyone else.
#[test]
fn whoever_is_away_on_a_journey_is_not_met_at_home() {
    let mut sim = kin_in_two_places();
    let [a, b] = places(&sim)[..] else {
        panic!("two settlements");
    };
    sim.set_household_resolved([a]);
    sim.set_household_journeys(true);
    sim.set_household_days_spread(true);
    let visitor = residents(&sim, b)[0];
    for _ in 0..WAIT {
        advance_to(&mut sim, 1, LAST_DUE_MIN);
        let away: BTreeSet<PermanentId> = todays(&sim).list.iter().map(|j| j.who).collect();
        let met: BTreeSet<PermanentId> = sim
            .with_ctx_for_tests(|pop, ctx| pop.hearth_company_for_tests(ctx, visitor, a))
            .into_iter()
            .collect();
        for m in residents(&sim, a) {
            assert_eq!(met.contains(&m), !away.contains(&m), "{m}");
        }
        if !away.is_empty() {
            return;
        }
    }
    panic!("nobody set out");
}

/// Reports of prices elsewhere held by one household of the second place, of another good each and
/// a day apart, all dearer than anyone would pay.
fn plant_many(s: &mut Scene, many: usize) -> PermanentId {
    let (today, grain) = (s.sim.now().day_index(), good(&s.sim, "core:good/grain"));
    let goods = s.sim.rules().catalog.goods.len();
    assert!(goods > many + 1, "a good for each");
    let holder = households_of(&s.sim, s.b)[1];
    for (k, g) in (0..goods).filter(|&g| g != grain).take(many).enumerate() {
        s.sim.people_mut_for_tests().reports.note(
            holder,
            PriceReport {
                market: s.a,
                seller: s.buyer,
                firm: false,
                good: g as u16,
                payment: grain as u16,
                price: 1e6,
                ask_h: 1.0,
                units: 1.0,
                day: today - (k as i64) / 10,
                how: ReportHow::Seen,
                from: None,
            },
        );
    }
    holder
}

/// While word goes between places, no household holds more prices of elsewhere than the bound, told
/// however many, and keeps the latest; without journeys it holds what it always did.
#[test]
fn no_household_holds_more_prices_of_elsewhere_than_the_bound() {
    let many = REPORTS_HELD + 12;
    let mut off = sickles();
    let holder = plant_many(&mut off, many);
    assert!(off.sim.people().reports.of(holder).len() >= many);

    let mut s = sickles();
    let of_the_seller = s
        .sim
        .people()
        .household(s.seller)
        .expect("seller")
        .members
        .clone();
    let who = a_woman(&s.sim, &of_the_seller);
    kin_across(&mut s.sim, who, s.a);
    by_household_from_now(&mut s.sim, true);
    s.sim.people_mut_for_tests().reports.held.clear();
    let holder = plant_many(&mut s, many);
    let held = s.sim.people().reports.of(holder);
    assert_eq!(held.len(), REPORTS_HELD);
    let today = s.sim.now().day_index();
    assert!(
        held.iter()
            .all(|r| today - r.day <= (REPORTS_HELD as i64) / 10),
        "the latest are kept"
    );
    for _ in 0..15 {
        s.sim.advance_to_midnight().expect("advances");
        let reports = &s.sim.people().reports;
        assert!(reports.held.values().all(|l| l.len() <= REPORTS_HELD));
    }
    let others = s
        .sim
        .people()
        .reports
        .held
        .iter()
        .filter(|(h, l)| **h != holder && !l.is_empty())
        .count();
    assert!(others > 0, "word of them went round");
}
