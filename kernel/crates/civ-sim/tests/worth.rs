//! What a household wants, listed in one place (slice B05): its decision, what it keeps back from
//! sale and the measures read of it all name the same goods, and as many of each.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::make::SPARE_TOOL;
use civ_agents::market::Market;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, Sim};

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the content loads")
    })
}

/// A band of thirty a day after it settled.
fn world() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Worth".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [5; 16],
    )
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

/// The largest household and its grown members.
fn a_household(sim: &Sim) -> (PermanentId, Vec<PermanentId>) {
    let now = sim.now();
    let hh = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .max_by_key(|x| (x.members.len(), std::cmp::Reverse(x.id)))
        .expect("a household");
    let grown = hh
        .members
        .iter()
        .copied()
        .filter(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 20.0)
        })
        .collect();
    (hh.id, grown)
}

/// Sets what household `h` holds of each good named, by index.
fn set(sim: &mut Sim, h: PermanentId, kg: &[(usize, f64)]) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = civ_agents::population::stores_now(x, now, &params, &goods);
            x.stores.resize(goods.len(), 0.0);
            x.stores_at = now;
            for &(g, v) in kg {
                x.stores[g] = v;
            }
        }
    }
}

/// `who` comes to know technique `t`.
fn teach(sim: &mut Sim, who: PermanentId, t: usize) {
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.learn(t, 1_000.0, who, 1.0, now);
        }
    }
}

/// Those who found nobody offering good `g` in household `h`'s settlement wanted `units` of it,
/// worth `hours` in all.
fn found_none(sim: &mut Sim, h: PermanentId, g: usize, units: f64, hours: f64) {
    let settlement = sim
        .people()
        .household(h)
        .and_then(|x| x.settlement)
        .expect("settled");
    let (n, day) = (sim.rules().catalog.goods.len(), sim.now().day_index());
    let pop = sim.people_mut_for_tests();
    if !pop.markets.iter().any(|m| m.settlement == settlement) {
        pop.markets.push(Market::new(settlement, n, day));
    }
    pop.markets
        .iter_mut()
        .find(|m| m.settlement == settlement)
        .expect("a market")
        .record_unmet(g, units, hours);
}

#[test]
fn a_household_keeps_the_lamp_it_wants_and_every_caller_lists_the_same() {
    let mut sim = world();
    let (h, grown) = a_household(&sim);
    let (lamp, tallow) = (good("core:good/fat_lamp"), good("core:good/tallow"));
    // Both for the work alone, so that this turns on no hunting and no pit found.
    for r in &mut sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .recipes
    {
        if r.outputs
            .first()
            .is_some_and(|o| o.0 == tallow || o.0 == lamp)
        {
            r.inputs.clear();
        }
    }
    let lists = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| {
            (
                pop.tools_wanted_for_tests(ctx, h),
                pop.keep_for_tests(ctx, h),
            )
        })
    };
    // What nobody in it could make is not wanted, and one held is a spare.
    set(&mut sim, h, &[(lamp, 1.0), (tallow, 5.0)]);
    let (wants, keep) = lists(&mut sim);
    assert_eq!((wants[lamp], keep[lamp]), (0.0, 0.0));
    // Known, one is wanted for its light, and so one is kept.
    let lamps = content()
        .catalog
        .technique_index("core:technique/lamps")
        .expect("lamps");
    teach(&mut sim, grown[0], lamps);
    let (wants, keep) = lists(&mut sim);
    assert_eq!(wants[lamp], 1.0);
    // As many of each tool are kept as are wanted, and the share the next is begun at.
    let goods = &content().catalog.goods;
    for (g, d) in goods.iter().enumerate().filter(|(_, d)| d.tool.is_some()) {
        if wants[g] > 0.0 {
            assert!(keep[g] >= wants[g] + SPARE_TOOL, "{}", d.id);
        }
    }
    assert_eq!(keep[lamp], 1.0 + SPARE_TOOL);
    // So one a little over is not offered to the neighbours, and two more are.
    let offers = |sim: &mut Sim, held: f64| {
        set(sim, h, &[(lamp, held)]);
        sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, h));
        let x = sim.people().household(h).expect("the household");
        x.offers.iter().any(|o| usize::from(o.good) == lamp)
    };
    assert!(!offers(&mut sim, 1.5));
    assert!(offers(&mut sim, 3.5));
    // The decision lists them too: weighing what it might make to sell, it checks what it keeps
    // by its own list against what it would keep asked afresh (`Population::for_sale`).
    set(&mut sim, h, &[(lamp, 1.5)]);
    found_none(&mut sim, h, lamp, 5.0, 500.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, grown[0]));
}
