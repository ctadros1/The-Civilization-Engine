//! What the content lets people come to, and what it would take (slice B02): the cheapest route to
//! each technique in hours of finding and in years for 150, 1,000 and 5,000 people, the ore it
//! takes against what a default world holds, the finds that wait on goods nobody would want, and
//! the goods without a use or a cost. See `civ_content::reach`.
//!
//! ```sh
//! cargo run --release -p civ-sim --example reach                      # hours as authored
//! cargo run --release -p civ-sim --example reach -- --scale 6 --seed 3
//! ```

use std::path::Path;

use civ_content::reach::ORES;
use civ_sim::{NewWorld, Sim};

fn main() {
    let mut scale = 1.0;
    let mut seed = 1;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let value = args.next().expect("each option takes a value");
        match a.as_str() {
            "--scale" => scale = value.parse().expect("--scale takes a number"),
            "--seed" => seed = value.parse().expect("--seed takes a whole number"),
            other => panic!("unknown option {other} (known: --scale, --seed)"),
        }
    }
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Reach".to_owned(),
            seed,
            preset_id: content.default_preset().id.clone(),
            size_cells: 2048,
            band_size: 0,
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
    let goods = &content.catalog.goods;
    let held = ORES.map(|id| {
        let g = goods.iter().position(|g| g.id == id).expect(id);
        let dug: f64 = sim
            .land()
            .deposits
            .iter()
            .filter(|d| usize::from(d.body.good) == g)
            .map(|d| d.left_kg() * f64::from(d.body.quality))
            .sum();
        let loose: f64 = content
            .land
            .params
            .resources
            .iter()
            .enumerate()
            .filter(|(_, r)| r.good == g)
            .map(|(i, r)| {
                let stock: f64 = sim.land().stocks[i].iter().map(|&s| f64::from(s)).sum();
                stock * r.unit_kg
            })
            .sum();
        dug + loose
    });
    println!("A default world of seed {seed}, on 2,048 cells a side.\n");
    print!(
        "{}",
        content.reach.report(&content.catalog, scale, Some(held))
    );
}
