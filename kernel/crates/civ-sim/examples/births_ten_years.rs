//! What a craft of sparing births does to a village (slice B13a): the same founding lived twice for
//! ten years, once as it is and once with every grown person knowing the craft from the first day,
//! which no world gives anybody. Told each year of both: births, the children living, how much of
//! life was hunger, deaths, and people. In the first nobody can come to the craft, so the two differ
//! by it and by nothing else that anyone does on purpose; one village is one draw, so read several
//! seeds before reading anything into a difference.
//!
//! `cargo run --release -p civ-sim --example births_ten_years -- [years] [seed] [people] [0 or 1]`
//!
//! With a fourth argument of 0 the days are lived in detail, else by household. On the homelab, whose
//! demo suite takes only its own two examples, from `kernel/` on a runner:
//!
//! ```text
//! for seed in 5 6 7; do cargo run --locked --release -p civ-sim --example births_ten_years -- 10 $seed 120 1; done
//! ```

use std::path::Path;

use civ_agents::params::step_at;
use civ_agents::person::KnowSource;
use civ_agents::{Repro, Sex};
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, Sim};

const SPACING: &str = "later:technique/sparing_births";

/// People younger than this are counted as children, years.
const CHILD: f64 = 15.0;

/// What one year of a village came to.
struct Year {
    births: usize,
    deaths: usize,
    children: usize,
    people: usize,
    /// The share of the last season's looks that found people going hungry.
    hungry: f64,
    /// Women expecting at the year's end, and couples who hold off then.
    expecting: usize,
    waiting: usize,
}

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .map(|a| a.parse::<u64>().expect("a whole number"));
    let years = args.next().unwrap_or(10);
    let seed = args.next().unwrap_or(5);
    let people = args.next().unwrap_or(120) as u32;
    let by_household = args.next() != Some(0);
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let mut content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let t = content.catalog.technique_index(SPACING).expect(SPACING);
    // Nobody finds it in either village: tried at nowhere, answering nothing.
    let craft = &mut content.catalog.techniques[t];
    (craft.tried_in, craft.answers) = (Vec::new(), Default::default());
    craft.e50_h = 1e15;

    let lived = [false, true].map(|known| {
        let mut sim = village(&content, seed, people);
        if known {
            all_know(&mut sim, t);
        }
        if by_household {
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        (0..years)
            .map(|_| live_a_year(&mut sim))
            .collect::<Vec<_>>()
    });
    let how = if by_household {
        "by household"
    } else {
        "in detail"
    };
    println!(
        "seed {seed}, {people} founders, lived {how}; each figure without the craft | with it"
    );
    println!(
        "{:>4} {:>11} {:>11} {:>13} {:>15} {:>11} {:>11} {:>11}",
        "year", "births", "deaths", "children", "hungry %", "expecting", "waiting", "people"
    );
    let [without, with] = &lived;
    for (k, (a, b)) in without.iter().zip(with).enumerate() {
        let pair = |a: usize, b: usize| format!("{a} | {b}");
        println!(
            "{:>4} {:>11} {:>11} {:>13} {:>15} {:>11} {:>11} {:>11}",
            k + 1,
            pair(a.births, b.births),
            pair(a.deaths, b.deaths),
            pair(a.children, b.children),
            format!("{:.1} | {:.1}", 100.0 * a.hungry, 100.0 * b.hungry),
            pair(a.expecting, b.expecting),
            pair(a.waiting, b.waiting),
            pair(a.people, b.people)
        );
    }
    let total = |years: &[Year], of: fn(&Year) -> usize| years.iter().map(of).sum::<usize>();
    println!(
        "in all: {} | {} births, {} | {} deaths",
        total(without, |y| y.births),
        total(with, |y| y.births),
        total(without, |y| y.deaths),
        total(with, |y| y.deaths)
    );
}

fn village(content: &civ_content::ContentRegistry, seed: u64, people: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Births".to_owned(),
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
        content,
        [7; 16],
    )
    .expect("generates")
}

/// Every grown person knows technique `t`: their children learn it at home, as any craft.
fn all_know(sim: &mut Sim, t: usize) {
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.age_years(now) >= CHILD {
            p.come_to_know(t, KnowSource::Founder, now);
        }
    }
}

fn live_a_year(sim: &mut Sim) -> Year {
    let from = sim.now();
    sim.advance_minutes(DAYS_PER_YEAR * MINUTES_PER_DAY)
        .expect("advances");
    let (now, pop, rules) = (sim.now(), sim.people(), sim.rules());
    let records = pop.records.values();
    let (mut births, mut deaths) = (0, 0);
    for r in records {
        births += usize::from(r.born > from);
        deaths += usize::from(r.died.is_some_and(|(at, _)| at > from));
    }
    let living = || pop.people.iter().map(|(_, p)| p);
    let homes: Vec<f64> = pop
        .households
        .iter()
        .map(|(_, h)| h.tallies.hungry(now.day_index()))
        .collect();
    let holds_off = |w: PermanentId| {
        pop.child_plans(sim.land(), &rules.catalog, &rules.people, now, w)
            .is_some_and(|plans| plans.left < 0.9)
    };
    let f = &rules.people.fertility;
    let wives =
        living().filter(|p| p.sex == Sex::Female && step_at(&f.age_factor, p.age_years(now)) > 0.0);
    Year {
        births,
        deaths,
        children: living().filter(|p| p.age_years(now) < CHILD).count(),
        people: pop.people.len(),
        hungry: homes.iter().sum::<f64>() / homes.len().max(1) as f64,
        expecting: living()
            .filter(|p| matches!(p.repro, Repro::Pregnant { .. }))
            .count(),
        waiting: wives.filter(|p| holds_off(p.id)).count(),
    }
}
