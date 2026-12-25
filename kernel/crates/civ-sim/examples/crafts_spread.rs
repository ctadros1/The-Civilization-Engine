//! How a craft gets about once somebody has it (slice B19): some crafts nobody knows are given, after
//! a first year, each to one grown person of a home of its own in every settlement, as if they had
//! worked it out, and nobody else can find them. Told is how many households of each settlement know
//! each of them one, three and five years on, and how its knowers came by it: with learning from
//! another household as it is, and with it taken out (nobody goes to another's home for lessons, nor
//! has anyone of it for company when they try). Marriage, moving and hired work carry crafts in both,
//! and so does news of them, which teaches nothing.
//!
//! Told besides, of everything else people work out by themselves meanwhile: how many finds, and how
//! many of them with what someone of another home showed the finder.
//!
//! `cargo run --release -p civ-sim --example crafts_spread -- [seeds] [people a band] [bands]
//! [years after] [first seed]`

use std::path::Path;
use std::time::Instant;

use civ_agents::ChronicleKind;
use civ_agents::params::Behavior;
use civ_agents::person::KnowSource;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, Sim};

/// The crafts given: from a few days' lessons to a season's, and none a founder brings.
const CRAFTS: [&str; 5] = [
    "core:technique/drying",
    "core:technique/rotary_quern",
    "core:technique/charcoal_burning",
    "core:technique/firing",
    "core:technique/jointed_frame",
];

/// Years after the crafts were given at which their knowers are counted.
const LOOKS: [u64; 3] = [1, 3, 5];

/// How a craft's living knowers came by it, in the order told.
const WAYS: [&str; 5] = ["given", "taught", "brought up with it", "read", "otherwise"];

/// The households of a place, and for each craft how many of them know it.
#[derive(Clone, Default)]
struct Homes {
    all: usize,
    know: [usize; CRAFTS.len()],
}

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .map(|a| a.parse::<u64>().expect("a whole number"));
    let seeds = args.next().unwrap_or(3);
    let people = args.next().unwrap_or(60) as u32;
    let bands = args.next().unwrap_or(3).max(1) as usize;
    let years = args.next().unwrap_or(5);
    let first = args.next().unwrap_or(1);
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    // By arm (learning as it is, and taken out) and look, over all seeds.
    let mut sums: [Vec<Homes>; 2] = [
        vec![Homes::default(); LOOKS.len()],
        vec![Homes::default(); LOOKS.len()],
    ];
    for seed in first..first + seeds {
        for (arm, sums) in sums.iter_mut().enumerate() {
            let begun = Instant::now();
            live(&content, (seed, people, bands), (arm == 0, years), sums);
            println!("  {:.0} s", begun.elapsed().as_secs_f64());
        }
    }
    println!("\nhouseholds that know each craft, of all, over {seeds} seeds");
    for (c, id) in CRAFTS.iter().enumerate() {
        println!("{id}");
        for (arm, words) in ["learning as it is", "learning taken out"]
            .iter()
            .enumerate()
        {
            let looks: Vec<String> = LOOKS
                .iter()
                .zip(&sums[arm])
                .filter(|(_, h)| h.all > 0)
                .map(|(y, h)| {
                    let share = 100.0 * h.know[c] as f64 / h.all as f64;
                    format!("year {y}: {} of {} ({share:.0} %)", h.know[c], h.all)
                })
                .collect();
            println!("  {words:<20}{}", looks.join("; "));
        }
    }
}

/// A world of `seed`, `bands` bands of `people`, lives a year and `years` more by household, its
/// people learning from one another's households or not; each look is told and added to `sums`.
fn live(
    content: &ContentRegistry,
    (seed, people, bands): (u64, u32, usize),
    (learning, years): (bool, u64),
    sums: &mut [Homes],
) {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Crafts spread".to_owned(),
            seed,
            preset_id: content.default_preset().id.clone(),
            size_cells: 2048,
            band_size: people,
            neighbours: vec![people; bands - 1],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates");
    let crafts: Vec<usize> = CRAFTS
        .iter()
        .map(|id| sim.rules().catalog.technique_index(id).expect(id))
        .collect();
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for &t in &crafts {
        rules.catalog.techniques[t].e50_h = 1e15;
    }
    if !learning {
        // Nobody is of an age to study, and no home is near enough to go to for it.
        let activities = &mut rules.catalog.activities;
        for a in activities
            .iter_mut()
            .filter(|a| a.behavior == Behavior::Study)
        {
            a.min_age_years = f64::INFINITY;
            a.max_walk_minutes = 0;
        }
    }
    let arm = if learning {
        "learning as it is"
    } else {
        "learning taken out"
    };
    println!(
        "\nseed {seed}, {arm}: {} people founded",
        sim.people().people.len()
    );
    live_a_year(&mut sim);
    let given = give(&mut sim, &crafts);
    println!("  {given} given");
    let before = sim.people().chronicle.len();
    for year in 1..=years {
        live_a_year(&mut sim);
        if let Some(i) = LOOKS.iter().position(|&y| y == year) {
            look(&sim, &crafts, year, &mut sums[i]);
        }
    }
    let after = &sim.people().chronicle[before..];
    let told = |kind: ChronicleKind| after.iter().filter(move |e| e.kind == kind);
    println!(
        "  {} crafts learnt from another household; {} found, {} of them with what someone of \
         another showed; {} people",
        told(ChronicleKind::TechniqueLearned).count(),
        told(ChronicleKind::TechniqueFound).count(),
        told(ChronicleKind::TechniqueFound)
            .filter(|e| e.people.len() > 1)
            .count(),
        sim.people().people.len()
    );
}

/// A year, every settlement there is as each month begins living by household.
fn live_a_year(sim: &mut Sim) {
    let mut left = DAYS_PER_YEAR;
    while left > 0 {
        let days = left.min(30);
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
        sim.advance_minutes(days * MINUTES_PER_DAY)
            .expect("advances");
        left -= days;
    }
}

/// Gives each of `crafts` to one grown person of each settlement, each of a home of its own where
/// there are as many; how many were given.
fn give(sim: &mut Sim, crafts: &[usize]) -> usize {
    let now = sim.now();
    let mut to: Vec<(PermanentId, usize)> = Vec::new();
    for s in &sim.land().settlements {
        let mut homes: Vec<(PermanentId, PermanentId)> = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(s.id))
            .filter_map(|(_, x)| {
                let grown = x.members.iter().find(|&&m| {
                    sim.people()
                        .person(m)
                        .is_some_and(|p| (18.0..50.0).contains(&p.age_years(now)))
                })?;
                Some((x.id, *grown))
            })
            .collect();
        homes.sort_unstable();
        if homes.is_empty() {
            continue;
        }
        for i in 0..crafts.len() {
            to.push((homes[i % homes.len()].1, i));
        }
    }
    let mut given = 0;
    for (who, i) in to {
        match sim.introduce_technique(who, CRAFTS[i], false) {
            Ok(()) => given += 1,
            Err(why) => println!("  {} not given: {why}", CRAFTS[i]),
        }
    }
    given
}

/// Tells who knows each of `crafts`, `year` years after they were given, by settlement and by how
/// they came by it, and adds the households to `sum`.
fn look(sim: &Sim, crafts: &[usize], year: u64, sum: &mut Homes) {
    let pop = sim.people();
    let mut places: Vec<(String, Homes)> = Vec::new();
    for s in &sim.land().settlements {
        let mut here = Homes::default();
        for (_, x) in pop.households.iter() {
            if x.settlement != Some(s.id) || x.members.is_empty() {
                continue;
            }
            here.all += 1;
            for (n, &t) in here.know.iter_mut().zip(crafts) {
                let known = |&m: &PermanentId| pop.person(m).is_some_and(|p| p.knows(t));
                *n += usize::from(x.members.iter().any(known));
            }
        }
        if here.all > 0 {
            places.push((s.name.clone(), here));
        }
    }
    println!("  year {year}:");
    for (c, &t) in crafts.iter().enumerate() {
        let mut ways = [0usize; WAYS.len()];
        for (_, p) in pop.people.iter() {
            if let Some(k) = p.know(t).filter(|k| k.known) {
                let way = match k.source {
                    KnowSource::Observer => 0,
                    KnowSource::Taught(_) => 1,
                    KnowSource::Upbringing(_) => 2,
                    KnowSource::Read(_) => 3,
                    _ => 4,
                };
                ways[way] += 1;
            }
        }
        let by_place: Vec<String> = places
            .iter()
            .map(|(name, h)| format!("{name} {} of {}", h.know[c], h.all))
            .collect();
        let by_way: Vec<String> = WAYS
            .iter()
            .zip(ways)
            .filter(|(_, n)| *n > 0)
            .map(|(w, n)| format!("{n} {w}"))
            .collect();
        println!(
            "    {:<34}{}; people: {}",
            CRAFTS[c],
            by_place.join(", "),
            by_way.join(", ")
        );
    }
    for (_, h) in &places {
        sum.all += h.all;
        for (n, more) in sum.know.iter_mut().zip(h.know) {
            *n += more;
        }
    }
}
