//! What an ordinary default village tries at (slice B06): a founding of the default size on a
//! default map lives some years in detail, nothing given or changed, and every session of trying
//! chosen is counted by what it was aimed at and by the trouble that turned people to it.
//!
//! `cargo run --release -p civ-sim --example trying_year -- [years] [seed] [people]`

use std::collections::BTreeMap;
use std::path::Path;

use civ_agents::history::Reason;
use civ_agents::params::{Behavior, Hazard};
use civ_agents::person::{Household, Target};
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, Sim};

/// How often the choices people made are read, in minutes: often enough that none has been
/// crowded out of the few receipts each keeps.
const READ_MIN: i64 = 60;

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .map(|a| a.parse::<u64>().expect("a whole number"));
    let years = args.next().unwrap_or(1);
    let seed = args.next().unwrap_or(1);
    let people = args.next().unwrap_or(0) as u32;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Trying year".to_owned(),
            seed,
            preset_id: content.default_preset().id.clone(),
            size_cells: 2048,
            band_size: people,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .expect("generates");
    let begun = sim.people().people.len();
    println!("seed {seed}: {begun} people founded, lived in detail");
    for year in 1..=years {
        live_a_year(&mut sim, year);
    }
}

fn live_a_year(sim: &mut Sim, year: u64) {
    // By technique and why, the sessions chosen; and those that were held to their end.
    let mut chosen: BTreeMap<(String, String), u32> = BTreeMap::new();
    let mut held = 0;
    let techniques = sim.rules().catalog.techniques.len();
    let hours_before = hours(sim);
    let (records, known) = (
        sim.people().records.len(),
        (0..techniques).map(|t| finders(sim, t)).collect::<Vec<_>>(),
    );
    let (mut present, mut reads) = (0.0, 0.0);
    for _ in 0..DAYS_PER_YEAR * MINUTES_PER_DAY / READ_MIN {
        let since = sim.now();
        sim.advance_minutes(READ_MIN).expect("advances");
        let (pop, catalog) = (sim.people(), &sim.rules().catalog);
        present += pop.people.len() as f64;
        reads += 1.0;
        for (_, p) in pop.people.iter() {
            held += u32::from(p.tried.is_some_and(|t| t > since));
            for r in p.receipts.iter().filter(|r| r.at > since) {
                let def = &catalog.activities[usize::from(r.chosen.def)];
                let (Behavior::Try, Target::Technique(t)) = (def.behavior, r.chosen.target) else {
                    continue;
                };
                let why = r.chosen.terms.iter().map(|x| x.reason);
                let why = why
                    .into_iter()
                    .find(|r| matches!(r, Reason::Problem | Reason::Trouble | Reason::Curiosity))
                    .map_or("no reason told".to_owned(), |r| match r {
                        Reason::Problem => "food spoiling".to_owned(),
                        Reason::Curiosity => "curiosity".to_owned(),
                        _ => pop
                            .households
                            .iter()
                            .find(|(_, h)| h.id == p.household)
                            .map_or(String::new(), |(_, h)| trouble(sim, h, usize::from(t))),
                    });
                let name = catalog.techniques[usize::from(t)].name.clone();
                *chosen.entry((name, why)).or_default() += 1;
            }
        }
    }
    let total: u32 = chosen.values().sum();
    println!(
        "\nyear {year}: {total} sessions chosen, {held} held to their end; {:.0} hours that count \
         toward a find, everyday work's share included; {:.1} people on average, {} at the end, \
         {} came or were born, {} food days",
        hours(sim) - hours_before,
        present / reads,
        sim.people().people.len(),
        sim.people().records.len() - records,
        food_days(sim),
    );
    println!("{:>6}  {:<34}for", "", "at");
    let mut rows: Vec<_> = chosen.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for ((name, why), n) in rows {
        println!("{n:>6}  {name:<34}{why}");
    }
    for (t, before) in known.into_iter().enumerate() {
        let after = finders(sim, t);
        if after > before {
            let name = &sim.rules().catalog.techniques[t].name;
            println!("found: {name}, by {}", after - before);
        }
    }
}

/// Hours that have counted toward a find.
fn hours(sim: &Sim) -> f64 {
    sim.people().trying.all().map(|x| x.1).sum()
}

/// Those alive who found technique `t` themselves.
fn finders(sim: &Sim, t: usize) -> usize {
    let found = civ_agents::person::KnowSource::Found;
    let people = sim.people().people.iter();
    people
        .filter(|(_, p)| p.know(t).is_some_and(|k| k.known && k.source == found))
        .count()
}

/// Days the village's stores would feed it, at 2,000 kcal a person.
fn food_days(sim: &Sim) -> i64 {
    let (pop, goods) = (sim.people(), &sim.rules().catalog.goods);
    let kcal: f64 = pop
        .households
        .iter()
        .flat_map(|(_, h)| h.stores.iter().zip(goods))
        .map(|(kg, g)| kg * g.kcal_per_kg)
        .sum();
    (kcal / (2_000.0 * pop.people.len().max(1) as f64)) as i64
}

/// The trouble of those technique `t` might ease that takes most of household `h`'s life, by its
/// own tallies. A receipt says only that there was one, and it is drawn by how hard each presses:
/// where `t` eases several, a lesser one may have been the one they tried at.
fn trouble(sim: &Sim, h: &Household, t: usize) -> String {
    let (catalog, day) = (&sim.rules().catalog, sim.now().day_index());
    let (answers, tallies) = (&catalog.techniques[t].answers, &h.tallies);
    let lack = sim.rules().people.knowledge.trying.lack_share;
    let works = answers.activities.iter().map(|&a| {
        let share = tallies.hours_at(day, a as u16) / tallies.hours(day).max(200.0);
        (share, format!("the hours of {}", catalog.activities[a].id))
    });
    let lacks = answers.goods.iter().map(|&g| {
        let share = lack * tallies.lacked(day, g as u16);
        (share, format!("want of {}", catalog.goods[g].id))
    });
    let harms = answers.hazards.iter().map(|&z| match z {
        Hazard::Illness => (tallies.ill(day), "sickness".to_owned()),
        Hazard::Hunger => (tallies.hungry(day), "hunger".to_owned()),
        Hazard::Fire => (0.0, "fire".to_owned()),
        Hazard::Flood => (0.0, "flood".to_owned()),
    });
    works
        .chain(lacks)
        .chain(harms)
        .reduce(|a, b| if b.0 > a.0 { b } else { a })
        .map_or(String::new(), |x| x.1)
}
