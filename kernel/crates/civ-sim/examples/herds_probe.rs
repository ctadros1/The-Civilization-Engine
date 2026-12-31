use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, Sim};
fn main() {
    let root =
        civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let content = civ_content::load(&root).registry.unwrap();
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "H".into(),
            seed: 1,
            preset_id: content.default_preset().id.clone(),
            size_cells: 1024,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: true,
            start_id: "core:start/herds".into(),
            cultures: vec![],
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .unwrap();
    let days: i64 = std::env::args().nth(1).map_or(365, |a| a.parse().unwrap());
    let c = sim.rules().catalog.clone();
    let th = c.good_index("core:good/thatch").unwrap();
    let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
    let cut = c
        .activities
        .iter()
        .position(|a| a.id == "core:activity/cut_reeds")
        .unwrap() as u16;
    for d in 0..days {
        let b = sim.people().beasts.clone();
        sim.advance_minutes(MINUTES_PER_DAY).unwrap();
        if d % 7 != 6 {
            if sim.people().beasts.killed_unfed > b.killed_unfed {
                println!("  killed unfed {:?}", sim.now().date());
            }
            continue;
        }
        let a = &sim.people().beasts;
        println!(
            "{:?} straw {:.0} grass {:.0} asked {:.0} short {} wasting {} winter {:.1} unfed {:.1} food {:.1} born {:.1} died {:.1} people {}",
            sim.now().date(),
            a.straw_kg,
            a.grass_kg,
            a.asked_kg,
            a.short,
            a.wasting,
            a.killed_for_winter,
            a.killed_unfed,
            a.killed_for_food,
            a.born,
            a.died,
            sim.people().population()
        );
        for (_, x) in sim.people().households.iter() {
            let n: Vec<String> = x
                .stores
                .iter()
                .zip(&c.goods)
                .filter(|(k, g)| **k > 0.0 && g.beast.is_some())
                .map(|(k, g)| format!("{:.1} {}", k, g.name))
                .collect();
            if !n.is_empty() {
                let mine: Vec<String> = sim
                    .land()
                    .buildings
                    .iter()
                    .filter(|b| b.household == x.id)
                    .map(|b| {
                        format!(
                            "{}:{}{}",
                            b.spec.program.trim_start_matches("core:building/"),
                            b.finished(),
                            b.standing()
                        )
                    })
                    .collect();
                println!(
                    "    {} members {} thatch {:.0} cut {:.1} h {:?} {:?}",
                    x.id.get(),
                    x.members.len(),
                    x.stores[th],
                    x.tallies.hours_at(sim.now().day_index(), cut),
                    n,
                    mine
                );
            }
        }
    }
}
