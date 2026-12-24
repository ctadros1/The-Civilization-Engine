//! Snapshots without repeated work (live-scale slice L01): what a host keeps between snapshots
//! changes nothing that is told of a settlement, byte for byte, against the way each was read
//! before (every household looked through for each settlement, and each settlement's records,
//! buildings and contacts looked through for itself); and the numbers that tell a page to ask
//! again are hashed at most once a simulated hour while the clock runs, and always when it stands.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::person::stock_kcal;
use civ_agents::population::stores_now;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::flatbuffers::{FlatBufferBuilder, ForwardsUOffset, Vector, WIPOffset};
use civ_schema::wire;
use civ_sim::frames::kept::Kept;
use civ_sim::frames::knowledge::knowledge_rev;
use civ_sim::frames::markets::markets_rev;
use civ_sim::frames::people as told;
use civ_sim::frames::wealth::wealth_rev;
use civ_sim::{NewWorld, Sim};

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

/// Two groups who know of each other.
fn world() -> Sim {
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Snapshots".to_owned(),
            seed: 1,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: true,
            regime_id: String::new(),
            start_id: String::new(),
            cultures: vec!["core:culture/households_first".to_owned()],
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert!(sim.founding_problem().is_none(), "every group settles");
    sim
}

type Briefs<'a> = WIPOffset<Vector<'a, ForwardsUOffset<wire::SettlementBrief<'a>>>>;

/// The settlements' briefs as they were made before this slice.
fn scanned<'a>(fbb: &mut FlatBufferBuilder<'a>, sim: &Sim) -> Briefs<'a> {
    let (people, land) = (sim.people(), sim.land());
    let (params, goods) = (&sim.rules().people, &sim.rules().catalog.goods);
    let food_days = |s: PermanentId| {
        let mut households: Vec<_> = people
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.settlement == Some(s) && !x.members.is_empty())
            .collect();
        households.sort_by_key(|x| x.id);
        let (mut kcal, mut members) = (0.0, 0usize);
        for x in households {
            kcal += stock_kcal(&stores_now(x, sim.now(), params, goods), goods);
            members += x.members.len();
        }
        (members > 0)
            .then(|| kcal / (members as f64 * params.household.daily_kcal_per_person).max(1.0))
    };
    let briefs: Vec<_> = land
        .settlements
        .iter()
        .map(|s| {
            let population: usize = people
                .households
                .iter()
                .filter(|(_, h)| h.settlement == Some(s.id))
                .map(|(_, h)| h.members.len())
                .sum();
            let name = fbb.create_string(&s.name);
            let food_days = food_days(s.id);
            let founding = fbb.create_string(&told::founding_words(sim, s));
            let year = fbb.create_string(&told::year_words(sim, s.id));
            let contacts = fbb.create_string(&told::contacts_words(sim, s.id));
            let style = fbb.create_string(&told::style_clock_words(sim, s.id));
            let coalitions: Vec<_> = told::coalition_words(sim, s.id)
                .iter()
                .map(|w| fbb.create_string(w))
                .collect();
            let coalitions = fbb.create_vector(&coalitions);
            let culture = sim.founding_culture(s.id);
            let founding_culture = culture.map(|(id, _)| fbb.create_string(id));
            let founding_culture_name = culture.map(|(_, name)| fbb.create_string(name));
            wire::SettlementBrief::create(
                fbb,
                &wire::SettlementBriefArgs {
                    id: s.id.get(),
                    name: Some(name),
                    hearth: Some(&wire::Vec2::new(s.hearth_m.0, s.hearth_m.1)),
                    founded_minute: s.founded.minutes(),
                    population: population as u32,
                    food_days: food_days.unwrap_or(0.0) as f32,
                    food_short: s.food_short,
                    harvest_kg: s.harvest_kg as f32,
                    founding: Some(founding),
                    year: Some(year),
                    abandoned_minute: s.abandoned.map_or(-1, |t| t.minutes()),
                    contacts: Some(contacts),
                    coalitions: Some(coalitions),
                    style: Some(style),
                    household_resolved: sim.household_resolved().contains(&s.id)
                        && !people.held_detailed().contains(&s.id),
                    founding_culture,
                    founding_culture_name,
                },
            )
        })
        .collect();
    fbb.create_vector(&briefs)
}

/// A snapshot of nothing but settlements, as bytes.
fn snapshot<'a>(mut fbb: FlatBufferBuilder<'a>, settlements: Briefs<'a>) -> Vec<u8> {
    let root = wire::Snapshot::create(
        &mut fbb,
        &wire::SnapshotArgs {
            settlements: Some(settlements),
            ..Default::default()
        },
    );
    fbb.finish(root, None);
    fbb.finished_data().to_vec()
}

fn same(sim: &Sim, kept: &mut Kept, when: &str) {
    let mut old = FlatBufferBuilder::new();
    let briefs = scanned(&mut old, sim);
    let mut new = FlatBufferBuilder::new();
    let from = told::settlement_briefs_from(&mut new, sim, kept);
    assert!(
        snapshot(old, briefs) == snapshot(new, from),
        "{when}, at {}: the settlements are told as they were before",
        sim.now()
    );
}

#[test]
fn settlements_are_told_byte_for_byte_as_when_every_household_was_scanned() {
    let mut sim = world();
    let mut kept = Kept::default();
    same(&sim, &mut kept, "as founded");
    for hours in 0..30 {
        sim.advance_minutes(60).expect("lives");
        same(&sim, &mut kept, &format!("after {} hours", hours + 1));
    }
    // The observer sends a family, someone dies in the middle of a day, and another is sent away:
    // the year's words tell of each at once, though nothing was forgotten.
    let years = |sim: &Sim| -> Vec<String> {
        let all = sim.land().settlements.iter();
        all.map(|s| told::year_words(sim, s.id)).collect()
    };
    let before = years(&sim);
    let hearth = sim.land().settlements[0].hearth_m;
    sim.spawn_family(hearth).expect("a family arrives");
    assert_ne!(years(&sim), before, "an arrival is in the year's words");
    same(&sim, &mut kept, "a family sent");
    let before = years(&sim);
    let someone = sim.people().people.iter().next().map(|(_, p)| p.id);
    sim.die_for_tests(someone.expect("someone lives"));
    assert_ne!(years(&sim), before, "a death is in the year's words");
    same(&sim, &mut kept, "a death");
    let another = sim.people().people.iter().last().map(|(_, p)| p.id);
    sim.exile_for_tests(another.expect("someone lives"));
    same(&sim, &mut kept, "someone sent away");
    // One place lived by household, and on until homes stand in both.
    let ids: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(ids[1..].to_vec());
    let housed = |sim: &Sim| -> Vec<Vec<PermanentId>> {
        let whole =
            |x: &&civ_land::Building| x.finished() && x.state == civ_land::BuildingState::Standing;
        let of = |s: PermanentId| {
            let land = sim.land();
            let there =
                |x: &&civ_land::Building| sim.people().building_settlement(land, x) == Some(s);
            let list = land.buildings.iter().filter(whole).filter(there);
            list.map(|x| x.id).collect()
        };
        ids.iter().map(|&s| of(s)).collect()
    };
    let mut days = 0;
    while housed(&sim).iter().filter(|h| h.len() > 1).count() < 2 {
        days += 1;
        assert!(days < 200, "homes are built in half a year");
        sim.advance_minutes(MINUTES_PER_DAY + 7).expect("lives");
        if days < 10 || days % 5 == 0 {
            same(&sim, &mut kept, &format!("{days} days on"));
        }
    }
    // A home that followed one that followed one in another settlement, and one that follows
    // itself: chains that cross, and one that never ends.
    let homes: Vec<Vec<PermanentId>> = housed(&sim).into_iter().filter(|h| h.len() > 1).collect();
    let follows = [
        (homes[0][0], homes[0][1]),
        (homes[0][1], homes[1][0]),
        (homes[1][1], homes[1][1]),
    ];
    for x in &mut sim.land_mut_for_tests().buildings {
        if let Some(f) = follows.iter().find(|f| f.0 == x.id) {
            x.style_from = Some(f.1);
        }
    }
    assert!(
        ids.iter()
            .any(|&s| told::style_clock_words(&sim, s).contains(" after a building elsewhere"))
    );
    same(&sim, &mut kept, "homes that follow others");
    // Every kind of thing that passes between settlements, last year and this.
    let this = sim.date().year - 1;
    let contacts = &mut sim.people_mut_for_tests().contacts;
    for year in [this - 1, this] {
        for (i, &a) in ids.iter().enumerate() {
            for (j, &b) in ids.iter().enumerate() {
                let n = (i * 3 + j) as u32;
                contacts.visit(year, a, b, 40 * n);
                if n.is_multiple_of(2) {
                    contacts.marriage(year, a, b);
                    contacts.moved(year, a, b, n + 1);
                }
                if !n.is_multiple_of(3) {
                    contacts.bought(year, a, b);
                    contacts.missed(year, a, b, civ_agents::reports::Missed::ALL[0]);
                }
            }
        }
    }
    for &s in &ids {
        assert!(!told::contacts_words(&sim, s).is_empty());
    }
    same(&sim, &mut kept, "after much between them");
}

#[test]
fn a_year_past_what_was_told_is_told_no_more_though_nothing_new_happened() {
    let mut sim = world();
    let mut kept = Kept::default();
    let hearth = sim.land().settlements[0].hearth_m;
    sim.advance_minutes(90).expect("lives");
    sim.spawn_family(hearth).expect("a family arrives");
    same(&sim, &mut kept, "a family sent");
    let (accounts, until) = sim
        .people()
        .year_accounts(sim.land().settlements.iter().map(|s| s.id), sim.now());
    let first = sim.land().settlements[0].id;
    assert!(accounts[&first].arrived() > 0);
    // Everyone who has come was counted as coming: the founders first, a year from the founding.
    let year = civ_core::time::MINUTES_PER_YEAR;
    let founded = sim.land().settlements[0].founded.minutes();
    assert_eq!(until, founded + year, "the founders' coming is the oldest");
    let (last, _) = sim
        .people()
        .year_accounts([first].into_iter(), civ_core::SimTime::from_minutes(until));
    let (next, _) = sim.people().year_accounts(
        [first].into_iter(),
        civ_core::SimTime::from_minutes(until + 1),
    );
    assert_eq!(last[&first].arrivals, accounts[&first].arrivals);
    assert!(next[&first].arrived() < last[&first].arrived());
    // As one settlement's accounts have them, at each side of that minute.
    for at in [until, until + 1] {
        let at = civ_core::SimTime::from_minutes(at);
        let (all, _) = sim.people().year_accounts([first].into_iter(), at);
        let one = sim
            .people()
            .accounts(first, at.plus_minutes(-year), at.plus_minutes(1));
        assert_eq!(all[&first], one);
    }
}

#[test]
fn the_pages_numbers_wait_for_the_hour_while_the_clock_runs_and_never_when_it_stands() {
    let mut sim = world();
    // Midway through a morning's hour.
    sim.advance_minutes(3 * 60 + 10).expect("lives");
    sim.set_paused(false);
    let mut kept = Kept::default();
    let own = |sim: &Sim| (knowledge_rev(sim), markets_rev(sim), wealth_rev(sim));
    let told = |sim: &Sim, kept: &mut Kept| {
        let r = kept.page_revs(sim);
        (r.knowledge, r.markets, r.wealth)
    };
    let before = own(&sim);
    assert_eq!(told(&sim, &mut kept), before);
    let teach = |sim: &mut Sim, n: usize| {
        let techniques = &sim.rules().catalog.techniques;
        let (at, id) = (0..techniques.len())
            .map(|i| (i, techniques[i].id.clone()))
            .nth(n)
            .expect("a technique");
        let who = sim
            .people()
            .people
            .iter()
            .map(|(_, p)| p)
            .find(|p| p.knows.iter().all(|k| usize::from(k.technique) != at))
            .map(|p| p.id)
            .expect("someone who has not heard of it");
        sim.introduce_technique(who, &id, false).expect("learnt");
    };
    // Something changes within the hour: the numbers told are the hour's.
    let last = sim.rules().catalog.techniques.len() - 1;
    teach(&mut sim, last);
    let changed = own(&sim);
    assert_ne!(changed.0, before.0);
    assert_eq!(told(&sim, &mut kept), before, "the hour's number stands");
    // A command renews them at once.
    kept.renew();
    assert_eq!(told(&sim, &mut kept), changed);
    // A paused world's are always its own.
    teach(&mut sim, last);
    assert_eq!(told(&sim, &mut kept), changed);
    sim.set_paused(true);
    let paused = own(&sim);
    assert_ne!(paused.0, changed.0);
    assert_eq!(told(&sim, &mut kept), paused);
    // And the next hour has its own, commanded or not.
    sim.set_paused(false);
    teach(&mut sim, last);
    assert_eq!(told(&sim, &mut kept), paused);
    sim.advance_minutes(60).expect("lives");
    assert_eq!(told(&sim, &mut kept), own(&sim));
}
