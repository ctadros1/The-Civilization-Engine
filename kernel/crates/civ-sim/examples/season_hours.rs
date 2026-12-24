//! Diagnostic (scratch, never merged): where a default household's hours of work go, season by
//! season, and what it is found short of. What a trouble or curiosity can open rests on both.
//!
//! `season_hours -- [seed] [groups] [band] [years] [minute|household]`

use std::collections::BTreeMap;

use civ_agents::tallies::season_of;
use civ_sim::{NewWorld, SPEED_MAX, Sim};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, or: u64| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(or);
    let (seed, groups, band) = (number(0, 1), number(1, 3), number(2, 50) as u32);
    let years = number(3, 4) as i64;
    let by_household = args.get(4).is_some_and(|s| s == "household");
    let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Hours".to_owned(),
            seed,
            preset_id: content.default_preset().id.clone(),
            size_cells: 1024,
            band_size: band,
            neighbours: vec![band; groups.saturating_sub(1) as usize],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .expect("the world generates");
    if let Some(problem) = sim.founding_problem() {
        panic!("the band could not settle: {problem}");
    }
    sim.set_speed(SPEED_MAX).expect("Max is a speed");
    if by_household {
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    let rules = sim.rules().clone();
    let catalog = &rules.catalog;
    println!("seed {seed}, {groups} groups of {band}, {years} years, by household: {by_household}");
    // By year: hours at each work, households in which it took 2 % of the season's work or more,
    // and by good the household-seasons found short at one look in six or more.
    let mut hours: BTreeMap<(i64, u16), f64> = BTreeMap::new();
    let mut felt: BTreeMap<(i64, u16), u32> = BTreeMap::new();
    let mut short: BTreeMap<(i64, u16), u32> = BTreeMap::new();
    let mut seen: BTreeMap<i64, (u32, f64, f64)> = BTreeMap::new();
    let first = season_of(sim.now().day_index());
    let mut done = first;
    for _ in 0..years * 365 + 10 {
        sim.advance_minutes(1440).expect("the world lives on");
        let day = sim.now().day_index();
        let season = season_of(day);
        // Read the season before once every household has had some days in the new one.
        if season == done || season_of(day - 6) != season {
            continue;
        }
        done = season;
        let year = (season - 1 - first).div_euclid(4) + 1;
        for (_, h) in sim.people().households.iter() {
            let t = &h.tallies;
            let past = if t.season == season { &t.last } else { &t.now };
            let all: f64 = past.hours.iter().map(|x| f64::from(x.1)).sum();
            if all <= 0.0 {
                continue;
            }
            let s = seen.entry(year).or_default();
            s.0 += 1;
            s.1 += h.members.len() as f64 / 4.0;
            s.2 += all;
            for &(a, n) in &past.hours {
                *hours.entry((year, a)).or_default() += f64::from(n);
                *felt.entry((year, a)).or_default() += u32::from(f64::from(n) >= 0.02 * all);
            }
            for &(g, n) in &past.lacked {
                *short.entry((year, g)).or_default() += u32::from(n * 6 >= past.looks);
            }
        }
    }
    for (year, &(rows, people, all)) in &seen {
        println!(
            "\nyear {year}: {rows} household-seasons, {people:.0} person-years, {:.0} h of work each",
            all / people
        );
        let mut by: Vec<_> = hours.iter().filter(|x| x.0.0 == *year).collect();
        by.sort_by(|a, b| b.1.total_cmp(a.1));
        for (&(_, a), &n) in by {
            println!(
                "  {:52} {:8.2} h a person-year {:6.2} % felt by {:5.1} %",
                catalog.activities[usize::from(a)].id,
                n / people,
                100.0 * n / all,
                100.0 * f64::from(felt[&(*year, a)]) / f64::from(rows)
            );
        }
        for (&(_, g), &n) in short.iter().filter(|x| x.0.0 == *year && *x.1 > 0) {
            println!(
                "  short of {:43} {:5.1} % of household-seasons",
                catalog.goods[usize::from(g)].id,
                100.0 * f64::from(n) / f64::from(rows)
            );
        }
    }
    println!("\nknown at the end, by how many people:");
    for (t, def) in catalog.techniques.iter().enumerate() {
        let n = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| p.knows(t))
            .count();
        if n > 0 {
            println!("  {:44} {n}", def.id);
        }
    }
}
