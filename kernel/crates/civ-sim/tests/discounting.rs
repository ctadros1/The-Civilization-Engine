//! A durable valued over its discounted life (`docs/briefs/deferred-mechanisms.md` part C), an
//! experiment behind a switch, off by default (the owner's decisions on the designs of
//! 2026-12-16, item 4): with the switch on, each work is weighed by its yearly saving over
//! `durable_years` of its life rather than over the life itself, and the labour now against it.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::valuation::ValuationParams;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim};

const PRESET: &str = "core:worldgen/river_valley";
const DAY: i64 = 24 * 60;

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the core content loads")
    })
}

/// A village of world `seed`, with a fixed identity so it lives the same life every run.
fn village(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Wellfield".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: true,
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// Lives on to `minute` past the next midnight.
fn to_morning(sim: &mut Sim, minute: i64) {
    let rest = DAY - sim.now().minutes().rem_euclid(DAY) + minute;
    sim.advance_minutes(rest).expect("advances");
}

/// Households with people, by id.
fn households(sim: &Sim) -> Vec<PermanentId> {
    let mut out: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    out.sort_unstable();
    out
}

/// Weighs durables in `sim` with `valuation` from now on.
fn set_valuation(sim: &mut Sim, valuation: ValuationParams) {
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .valuation = valuation;
}

/// The well settlement `settlement`'s people could dig together if digging a cubic metre took
/// `dig_h_per_m3` hours, weighed with `valuation`: the site, the hours a year it would save the
/// households together, and the years they are weighed over.
fn public_well_at(
    sim: &mut Sim,
    settlement: PermanentId,
    dig_h_per_m3: f64,
    valuation: ValuationParams,
) -> Option<(civ_agents::polity::WellSite, f64, f64)> {
    set_valuation(sim, valuation);
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .digging
        .h_per_m3 = dig_h_per_m3;
    sim.with_ctx_for_tests(|pop, ctx| pop.public_well_for_tests(ctx, settlement))
        .map(|(site, saves, life)| (site, saves.iter().map(|s| s.1).sum::<f64>(), life))
}

/// The hours a cubic metre's digging would take for the well settlement `settlement`'s people
/// could dig together to repay `times` its labour over its life, undiscounted.
fn digging_for(sim: &mut Sim, settlement: PermanentId, times: f64) -> f64 {
    let ratio = |sim: &mut Sim, h: f64| {
        public_well_at(sim, settlement, h, ValuationParams::OFF)
            .map_or(0.0, |(site, saves, life)| {
                saves * life / f64::from(site.labour_h)
            })
    };
    let (mut lo, mut hi) = (1e-3f64, 1e6f64);
    assert!(
        ratio(sim, lo) > times,
        "quick digging makes it worth {times} times its work"
    );
    for _ in 0..200 {
        let mid = (lo * hi).sqrt();
        if ratio(sim, mid) >= times {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

// Brief C5, scenes 3 and 4, for a well dug together (M6a slice BA, step four), where the hours
// its digging takes are set so that it repays a given multiple of its labour over its life.
#[test]
fn a_well_dug_together_is_weighed_over_its_discounted_life_and_voted_on_so() {
    use civ_agents::polity::PolicyKind;
    let mut sim = village(6);
    for _ in 0..3 {
        to_morning(&mut sim, 8 * 60);
    }
    let all = households(&sim);
    let settlement = sim
        .people()
        .household(all[0])
        .and_then(|x| x.settlement)
        .expect("settled");
    // Its people walked far for water: a quarter of an hour each way, as far as the people
    // profile's use of water begins to fall with the walk (as the scene of a well dug together
    // by law sets it, wells.rs).
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.water_walk_min = 15.0;
    }
    let on = ValuationParams::PRIORS;
    // At 1.3 times its labour over its life, the switch off finds it worth digging together; on,
    // it repays under its labour (at most 0.92 of it over a ten-year life, a third over fifty)
    // and is not proposed.
    let h = digging_for(&mut sim, settlement, 1.3);
    let (site, saves, life) =
        public_well_at(&mut sim, settlement, h, ValuationParams::OFF).expect("worth it off");
    let labour = f64::from(site.labour_h);
    assert!(
        saves * life > labour && saves * life < 1.31 * labour,
        "{saves} {life} {labour}"
    );
    assert!(
        on.durable_years(life) * saves < labour,
        "{} {saves} {labour}",
        on.durable_years(life)
    );
    assert!(
        public_well_at(&mut sim, settlement, h, on).is_none(),
        "not worth digging together over its discounted life"
    );
    // At four times, it is worth it either way, weighed over `durable_years` of the same life.
    let h = digging_for(&mut sim, settlement, 4.0);
    let (site, saves, life) =
        public_well_at(&mut sim, settlement, h, ValuationParams::OFF).expect("worth it off");
    let (site_on, saves_on, years) =
        public_well_at(&mut sim, settlement, h, on).expect("worth it on");
    assert_eq!(site_on, site);
    assert_eq!(saves_on, saves);
    assert!(life > 0.0 && life <= 50.0, "{life}");
    assert!(
        (years - on.durable_years(life)).abs() < 1e-9,
        "{years} {life}"
    );
    assert!(years < 0.9 * life);
    // The vote: each household's gain is its yearly saving's food against its share of the work
    // spread over the years weighed, so every gain is lower with the switch on, by the same
    // share spread over fewer years; with the switch off, as before.
    let gains = |sim: &mut Sim, v: ValuationParams| {
        public_well_at(sim, settlement, h, v);
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.site_gains_for_tests(ctx, settlement, PolicyKind::DigWell, site.cell)
        })
    };
    let off_gains = gains(&mut sim, ValuationParams::OFF);
    let on_gains = gains(&mut sim, on);
    assert!(!off_gains.is_empty() && off_gains.len() == on_gains.len());
    for (a, b) in off_gains.iter().zip(&on_gains) {
        assert_eq!(a.0, b.0);
        assert!(b.1 < a.1, "{a:?} {b:?}");
    }
    assert_eq!(gains(&mut sim, ValuationParams::OFF), off_gains);
}
