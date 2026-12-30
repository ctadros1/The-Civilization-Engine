//! How often people of one settlement visit another and buy there, in one world of many settlements
//! lived four ways (slice B12): by the minute; by the minute again, its events of an instant drawn
//! in another order, to show what chance alone does; by household, as every such day has been; and
//! by household with journeys. All four are the same world until the measured days begin.
//!
//! `cargo run --release -p civ-sim --example links_between -- SEED ARM [people a band] [bands]
//! [days before] [days measured]` lives one world one way (ARM: `minute`, `again`, `off` or `on`)
//! and ends with a `row` line; `links_between table FILE...` reads the rows of many and says what
//! the rule makes of them. The rule was written before any was run (PROJECT_PLAN.md §9, 2026-12-30,
//! "Goods and word between places in skipped time").

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use civ_agents::population::{REPORTS_HELD, unaccounted};
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim};

const ARMS: [&str; 4] = ["minute", "again", "off", "on"];

/// The rule's numbers. Fewer of a kind than this in either world lived by the minute say nothing.
const ENOUGH: f64 = 30.0;
/// The two worlds lived by the minute may differ by this factor, or chance is too great to read by.
const CHANCE: f64 = 1.5;
/// With journeys a kind is as often as by the minute within this factor either way, and beyond the
/// second something is taken to be at fault.
const ALIKE: f64 = 2.0;
const FAULT: f64 = 4.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("table") => table(&args[1..]),
        Some(seed) => {
            let seed = seed.parse().expect("a seed, or `table`");
            let arm = args.get(1).map_or("on", String::as_str);
            let arm = ARMS.iter().position(|&a| a == arm).expect("a known arm");
            let n = |i: usize, or: u64| {
                args.get(i)
                    .map_or(or, |a| a.parse().expect("a whole number"))
            };
            live((seed, arm), (n(2, 60), n(3, 10)), (n(4, 60), n(5, 120)));
        }
        None => println!("usage: links_between SEED ARM [people] [bands] [before] [days]"),
    }
}

/// Visits, purchases and trips that bought nothing between all settlements, all years.
fn contacts(sim: &Sim) -> [u64; 3] {
    let mut sum = [0u64; 3];
    for c in sim.people().contacts.years.values() {
        sum[0] += u64::from(c.visits);
        sum[1] += u64::from(c.bought);
        sum[2] += c.missed.iter().map(|&n| u64::from(n)).sum::<u64>();
    }
    sum
}

fn live((seed, arm): (u64, usize), (people, bands): (u64, u64), (before, days): (u64, u64)) {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Links".to_owned(),
            seed,
            preset_id: content.default_preset().id.clone(),
            size_cells: 2048,
            band_size: people as u32,
            neighbours: vec![people as u32; bands.max(1) as usize - 1],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .expect("generates");
    // Until the measured days begin, by the minute whatever the arm.
    for _ in 0..=before {
        sim.advance_to_midnight().expect("advances");
    }
    println!(
        "seed {seed}, {}: {} people in {} places on {:?}",
        ARMS[arm],
        sim.people().people.len(),
        sim.land().settlements.len(),
        sim.now().date()
    );
    if ARMS[arm] == "again" {
        sim.redraw_tiebreak_for_tests(1);
    }
    let by_household = arm >= 2;
    sim.set_household_journeys(ARMS[arm] == "on");
    let had = contacts(&sim);
    let (held, flows) = (sim.people().goods_held(), sim.people().flows());
    let begun = Instant::now();
    let (mut person_days, mut held_days, mut most, mut gaps) = (0usize, 0usize, 0usize, 0usize);
    for day in 1..=days {
        if by_household {
            // Places come and go: all there are, each day.
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            if all.iter().any(|s| !sim.household_resolved().contains(s)) {
                sim.set_household_resolved(all);
            }
        }
        person_days += sim.people().people.len();
        sim.advance_to_midnight().expect("advances");
        let pop = sim.people();
        held_days += pop.held_detailed().len();
        most = most.max(pop.reports.held.values().map(Vec::len).max().unwrap_or(0));
        // The books, over the measured days so far. Lived by the minute, what someone carries at
        // midnight is in neither: only the days lived by household are read by it.
        if by_household {
            let gap = unaccounted(
                sim.rules().catalog.goods.len(),
                (&held, &flows),
                (&pop.goods_held(), &pop.flows()),
            );
            if !gap.is_empty() {
                gaps += 1;
                println!("  day {day}: unaccounted for: {gap:?}");
            }
        }
        if day % 30 == 0 {
            let c = contacts(&sim);
            println!(
                "  day {day}: {} visits, {} purchases, {} trips for nothing; {:.0} s",
                c[0] - had[0],
                c[1] - had[1],
                c[2] - had[2],
                begun.elapsed().as_secs_f64()
            );
        }
    }
    let (now, pop) = (contacts(&sim), sim.people());
    let holding = pop.reports.held.values().filter(|l| !l.is_empty()).count();
    let rows: usize = pop.reports.held.values().map(Vec::len).sum();
    let c = pop.journey_counts();
    println!("  {c:?}");
    println!(
        "row seed={seed} arm={arm} person_days={person_days} visits={} bought={} missed={} \
         holding={holding} reports={rows} most={most} households={} drawn={} came={} gone={} \
         not_there={} no_way={} charged={} lived={} held_days={held_days} gaps={gaps} people={} \
         seconds={:.0}",
        now[0] - had[0],
        now[1] - had[1],
        now[2] - had[2],
        pop.households.len(),
        c.drawn.iter().sum::<u32>(),
        c.came.iter().sum::<u32>(),
        c.gone,
        c.not_there,
        c.no_way,
        c.charged_min,
        c.lived_min,
        pop.people.len(),
        begun.elapsed().as_secs_f64()
    );
}

type Row = BTreeMap<String, f64>;

/// Reads the rows of `files` and says of each line of the rule whether it holds.
fn table(files: &[String]) {
    let mut worlds: BTreeMap<u64, BTreeMap<usize, Row>> = BTreeMap::new();
    for f in files {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        for line in text.lines().filter_map(|l| l.strip_prefix("row ")) {
            let row: Row = line
                .split_whitespace()
                .filter_map(|w| w.split_once('='))
                .filter_map(|(k, v)| Some((k.to_owned(), v.parse().ok()?)))
                .collect();
            worlds
                .entry(row["seed"] as u64)
                .or_default()
                .insert(row["arm"] as usize, row);
        }
    }
    let whole: Vec<_> = worlds
        .iter()
        .filter(|(_, arms)| arms.len() == ARMS.len())
        .collect();
    println!(
        "worlds lived all four ways: {:?}; of {} begun",
        whole.iter().map(|(s, _)| **s).collect::<Vec<_>>(),
        worlds.len()
    );
    if whole.is_empty() {
        println!("NOTHING IS SAID: no world was lived all four ways");
        return;
    }
    let sum =
        |arm: usize, key: &str| -> f64 { whole.iter().map(|(_, arms)| arms[&arm][key]).sum() };
    let rate = |arm: usize, key: &str| 1000.0 * sum(arm, key) / sum(arm, "person_days").max(1.0);
    println!("\nin a thousand days of a person's life");
    println!(
        "{:<26}{:>10}{:>10}{:>10}{:>10}",
        "", "minute", "again", "off", "on"
    );
    for (key, words) in [
        ("visits", "visits"),
        ("bought", "purchases"),
        ("missed", "trips for nothing"),
    ] {
        print!("{words:<26}");
        for arm in 0..ARMS.len() {
            print!("{:>10.3}", rate(arm, key));
        }
        println!();
    }
    println!("\nin all");
    for key in [
        "people",
        "households",
        "holding",
        "reports",
        "held_days",
        "seconds",
    ] {
        print!("{key:<26}");
        for arm in 0..ARMS.len() {
            print!("{:>10.0}", sum(arm, key));
        }
        println!();
    }
    println!("\nworld by world, visits and purchases");
    for (seed, arms) in &whole {
        print!("seed {seed:<21}");
        for arm in 0..ARMS.len() {
            let cell = format!("{:.0}+{:.0}", arms[&arm]["visits"], arms[&arm]["bought"]);
            print!("{cell:>10}");
        }
        println!();
    }
    println!("\nTHE RULE, LINE BY LINE");
    let say = |holds: bool, words: String| {
        println!("{} {words}", if holds { "HOLDS  " } else { "FAILS  " });
    };
    let none = sum(2, "visits") + sum(2, "bought") + sum(2, "missed");
    let held = sum(2, "held_days");
    say(
        none == 0.0 || held > 0.0,
        format!(
            "1. without journeys nobody goes: {none} trips, {held} days of a place held by the minute"
        ),
    );
    let gaps = sum(2, "gaps") + sum(3, "gaps");
    say(
        gaps == 0.0,
        format!("2. the books balance: {gaps} days on which they did not"),
    );
    let most = whole
        .iter()
        .map(|(_, arms)| arms[&3]["most"])
        .fold(0.0, f64::max);
    say(
        most <= REPORTS_HELD as f64,
        format!("3. no household holds more than {REPORTS_HELD} prices: {most} at most"),
    );
    let (drawn, came) = (sum(3, "drawn"), sum(3, "came"));
    say(
        came >= 0.95 * drawn && drawn > 0.0,
        format!("4. those who set out come there: {came} of {drawn}"),
    );
    let took = sum(3, "lived") / sum(3, "charged").max(1.0);
    say(
        (0.8..=1.25).contains(&took),
        format!("5. a journey takes what it was charged: {took:.2} of it"),
    );
    for (n, key, words) in [(6, "visits", "visits"), (7, "bought", "purchases")] {
        let (a, b, on) = (sum(0, key), sum(1, key), rate(3, key));
        let (ra, rb) = (rate(0, key), rate(1, key));
        let apart = ra.max(rb) / ra.min(rb).max(1e-9);
        if a.min(b) < ENOUGH || apart > CHANCE {
            println!(
                "UNREAD  {n}. {words}: {a} and {b} by the minute, a factor {apart:.2} apart: too few, \
                 or too much chance, to read by"
            );
            continue;
        }
        let of = on / (0.5 * (ra + rb));
        let words = format!("{n}. {words} are as often as by the minute: {of:.2} of it");
        if !(1.0 / FAULT..=FAULT).contains(&of) {
            println!("FAULT   {words}");
        } else {
            say((1.0 / ALIKE..=ALIKE).contains(&of), words);
        }
    }
    let slower = sum(3, "seconds") / sum(2, "seconds").max(1.0);
    say(
        slower <= 1.25,
        format!("8. they cost little: {slower:.2} times as long to live as without"),
    );
    println!("The switch may be proposed on only if every line HOLDS.");
}
