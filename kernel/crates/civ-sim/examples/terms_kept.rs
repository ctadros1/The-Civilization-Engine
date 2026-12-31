//! How often posted terms are not kept (PROJECT_PLAN §9, "Posted terms stay true"): one village is
//! lived for some months by the minute or by household, and it is said how often a buyer set out
//! for more than the seller had left, what came of it at the door, where the goods had gone and how
//! long the terms stood so; and how the people ate, died and bought.
//!
//! ```sh
//! terms_kept <seed> <people> <months> minute|house [digest]
//! ```
//!
//! With `digest`, nothing is counted and only a digest of what a save would hold is printed: with
//! and without the count it is the same world, which the last line lets one check.

use std::path::Path;

use civ_agents::history::Cause;
use civ_agents::params::Behavior;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, SPEED_MAX, Sim};

const MONTH_DAYS: u64 = 30;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "terms_kept <seed> <people> <months> minute|house [digest]";
    let number = |i: usize| -> u64 { args.get(i).expect(usage).parse().expect(usage) };
    let (seed, months) = (number(0), number(2));
    let people = u32::try_from(number(1)).expect(usage);
    let house = args.get(3).expect(usage) == "house";
    let watched = args.get(4).is_none();

    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Terms".to_owned(),
            seed,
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
        [5; 16],
    )
    .expect("the world generates");
    sim.set_speed(SPEED_MAX).expect("the fastest is a speed");
    if watched {
        sim.people_mut_for_tests().watch_terms();
    }
    let trading: Vec<u16> = {
        let all = sim.rules().catalog.activities.iter().enumerate();
        all.filter(|(_, a)| a.behavior == Behavior::Trade)
            .map(|(i, _)| i as u16)
            .collect()
    };
    let (mut hungry, mut lived, mut trade_h) = (0.0, 0.0, 0.0);
    let mut places = usize::MAX;
    for day in 1..=months * MONTH_DAYS {
        if house && places != sim.land().settlements.len() {
            places = sim.land().settlements.len();
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        sim.advance_minutes(MINUTES_PER_DAY)
            .expect("the world lives on");
        if day % MONTH_DAYS == 0 {
            let today = sim.now().day_index();
            for (_, h) in sim.people().households.iter() {
                hungry += h.tallies.hungry(today);
                lived += 1.0;
                for &a in &trading {
                    trade_h += h.tallies.hours_at(today, a);
                }
            }
        }
    }
    let pop = sim.people();
    let died = |hunger: bool| {
        let of = pop.records.values().filter_map(|r| r.died);
        of.filter(|(_, why)| !hunger || *why == Cause::Starvation)
            .count()
    };
    if let Some(kept) = &pop.terms_kept {
        for line in kept.lines(&sim.rules().catalog.goods) {
            println!("{line}");
        }
    }
    let weighed = &pop.terms_weighed;
    println!(
        "SUMS seed={seed} house={} people={} deaths={} deaths_of_hunger={} hungry_share={:.4} \
         trade_h={trade_h:.0} deals={} chronicle={}",
        u8::from(house),
        pop.people.iter().count(),
        died(false),
        died(true),
        hungry / f64::max(lived, 1.0),
        weighed.sold.values().map(|s| s.deals).sum::<u64>(),
        pop.chronicle.len(),
    );
    let held = format!("{:?}", pop.households.iter().collect::<Vec<_>>());
    let digest = held.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |d, b| {
        (d ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    println!("households {digest:016x}");
}
