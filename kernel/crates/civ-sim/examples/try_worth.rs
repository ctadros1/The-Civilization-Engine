//! What a session of trying must be worth to be held at all (slice B06): one village in which every
//! household has the same trouble, lived a fortnight once for each worth, in points, that an hour's
//! trying at it is given, and the sessions held against those the gap between them allows.
//!
//! `cargo run --release -p civ-sim --example try_worth [people] [days]`

use std::path::Path;

use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, Sim};

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<i64>());
    let people = args.next().map_or(60, |a| a.expect("people")) as u32;
    let days = args.next().map_or(14, |a| a.expect("days"));
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let mut content = civ_content::load(&root)
        .registry
        .expect("the core content loads");
    // Drying, tried toward and never found: nothing else turns anyone to trying here.
    let t = content
        .catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    for d in &mut content.catalog.techniques {
        d.tried_in = Vec::new();
        d.answers = Default::default();
    }
    content.catalog.techniques[t].needs = Vec::new();
    content.catalog.techniques[t].e50_h = 1e12;
    let gap = 7.0;
    println!("{people} people, {days} days, a session every {gap} days allowed");
    println!(
        "{:>8}{:>16}{:>16}{:>18}",
        "points", "held, detailed", "held, household", "deaths, both"
    );
    for points in [0.1, 0.2, 0.4, 0.6, 0.8, 1.0, 1.2, 1.4, 1.6, 2.0] {
        let mut line = format!("{points:>8.1}");
        let mut deaths = 0;
        for household in [false, true] {
            let mut sim = Sim::create_for_tests(
                &NewWorld {
                    name: "Worth".to_owned(),
                    seed: 5,
                    preset_id: "core:worldgen/river_valley".to_owned(),
                    size_cells: 512,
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
            let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
            (k.try_gap_days, k.w_try) = (gap, points);
            // As pressing or not, the same worth and the same gap.
            (k.trying.w_least, k.trying.hard_gap_days) = (points, gap);
            (k.trying.curious_share, k.trying.blind_share) = (0.0, 0.0);
            let meat = {
                let goods = &sim.rules().catalog.goods;
                goods.iter().position(|g| g.id == "core:good/meat")
            }
            .expect("meat");
            if household {
                let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
                sim.set_household_resolved(all);
            }
            sim.advance_to_midnight().expect("advances");
            let before = sim.people().trying.hours();
            for _ in 0..days {
                // So much meat that nearly all of it will spoil: the trouble's share is 1.
                for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
                    h.stores[meat] = 2_000.0;
                }
                sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
            }
            let pop = sim.people();
            let held = pop.trying.hours() - before;
            let (now, def) = (sim.now(), try_ages(&sim));
            let able = pop
                .people
                .iter()
                .filter(|(_, p)| (def.0..=def.1).contains(&p.age_years(now)))
                .count();
            let allowed = able as f64 * (days as f64 / gap).ceil();
            line += &format!("{:>15.0}%", 100.0 * held / allowed);
            deaths += pop.records.len() - pop.people.len();
        }
        println!("{line}{deaths:>18}");
    }
}

/// The ages between which people try.
fn try_ages(sim: &Sim) -> (f64, f64) {
    let defs = &sim.rules().catalog.activities;
    defs.iter()
        .find(|a| a.behavior == civ_agents::params::Behavior::Try)
        .map(|a| (a.min_age_years, a.max_age_years))
        .expect("trying")
}
