//! Copper in the beds (B28): copper ore lies in small rich bodies on the uplands and in larger,
//! poorer, often covered beds in gentler ground; what of it lies within reach of the places people
//! settle, and what a dynamo's copper costs by each.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_land::deposits::{Deposit, DepositRule, keyed_by, rule_of};
use civ_sim::{NewWorld, Sim};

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

fn world(preset: &str, seed: u64, size_cells: u32, band: u32, groups: usize) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Copper".to_owned(),
            seed,
            preset_id: format!("core:worldgen/{preset}"),
            size_cells,
            band_size: band,
            neighbours: vec![band; groups - 1],
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [9; 16],
    )
    .expect("generates")
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

/// Kilograms of `input` a unit of recipe `id` takes.
fn takes(id: &str, input: usize) -> f64 {
    let r = content().catalog.recipes.iter().find(|r| r.id == id);
    let r = r.expect(id);
    r.inputs.iter().find(|i| i.0 == input).expect(id).1
}

/// Kilograms of a rule's good fit for use in a cubic metre of its body.
fn fit_kg_m3(density: f64, quality: f64) -> f64 {
    density * quality
}

/// Hours a capable adult digs for a kilogram of ore fit for use at a body: its cover as earth, at
/// the people profile's rate, spread over what lies under it, and the body at its rule's.
fn dig_h_per_kg(rule: &DepositRule, d: &Deposit) -> f64 {
    let earth_h = content().people.params.digging.h_per_m3;
    let (cover, thick) = (
        f64::from(d.body.top_cm) / 100.0,
        f64::from(d.body.thickness_cm) / 100.0,
    );
    (cover * earth_h + thick * rule.dig_h_per_m3)
        / (fit_kg_m3(rule.density_kg_m3, f64::from(d.body.quality)) * thick)
}

/// Copper ore of one kind within a digging walk of a hearth.
#[derive(Clone, Copy, Default)]
struct Near {
    bodies: usize,
    showing: usize,
    /// Kilograms fit for use in all of them, and in those that show.
    fit_kg: f64,
    showing_kg: f64,
    /// The least hours of digging, and walking there and back, for a dynamo's ore at one that
    /// shows, and the minutes' walk to it.
    hours: Option<(f64, f64, f64)>,
}

impl Near {
    /// Whether some body people can find, one that shows, holds a dynamo's ore.
    fn enough(&self, ore_kg: f64) -> bool {
        self.showing_kg >= ore_kg
    }
}

/// What lies about each settlement of `sim`: copper ore in veins, in beds and loose, kilograms.
fn about(sim: &Sim, ore_kg: f64) -> Vec<([Near; 2], f64)> {
    let ore = good("core:good/copper_ore");
    let rules = &sim.rules().land.deposits;
    let activity = |id: &str| {
        let a = content().catalog.activities.iter().find(|a| a.id == id);
        f64::from(a.expect(id).max_walk_minutes)
    };
    let (dig_walk, gather_walk) = (
        activity("core:activity/dig_ore"),
        activity("core:activity/gather_ore"),
    );
    let carry = sim.rules().people.household.carry_kg;
    let r = sim.rules().land.resource("copper_ore").expect("loose ore");
    let map = sim.map();
    let hearths = sim.land().settlements.iter().map(|s| s.hearth_m);
    hearths
        .map(|hearth| {
            let from = civ_agents::population::cell_of(map, hearth);
            let field =
                sim.nav()
                    .travel_field(&map.elevation, from, (gather_walk * 60.0) as f32, &|_| 0.0);
            let walk = |at: (f32, f32)| {
                field
                    .seconds_to(civ_agents::population::cell_of(map, at))
                    .map(|s| f64::from(s) / 60.0)
            };
            let mut near = [Near::default(); 2];
            for d in &sim.land().deposits {
                if usize::from(d.body.good) != ore {
                    continue;
                }
                let at = (d.body.at_cm.0 as f32 / 100.0, d.body.at_cm.1 as f32 / 100.0);
                let Some(w) = walk(at).filter(|&w| w <= dig_walk) else {
                    continue;
                };
                let rule = rule_of(rules, d).expect("a rule");
                let n = &mut near[usize::from(keyed_by(d.id, beds()))];
                let fit = d.left_kg() * f64::from(d.body.quality);
                n.bodies += 1;
                n.fit_kg += fit;
                if d.body.exposed {
                    n.showing += 1;
                    n.showing_kg += fit;
                    let dig = ore_kg * dig_h_per_kg(rule, d);
                    let carried = (ore_kg / carry).ceil() * 2.0 * w / 60.0;
                    if n.hours.is_none_or(|(a, b, _)| dig + carried < a + b) {
                        n.hours = Some((dig, carried, w));
                    }
                }
            }
            let patches = &sim.land().patches;
            let loose = (0..patches.len())
                .filter(|&p| walk(patches.centre_m(p)).is_some_and(|w| w <= gather_walk))
                .map(|p| f64::from(sim.land().stocks[r][p]) * sim.rules().land.resources[r].unit_kg)
                .sum();
            (near, loose)
        })
        .collect()
}

/// The report B28 asks for, for worlds of `groups` settlements by `sites` (preset and seed), printed
/// with `--nocapture`: copper ore about each settlement, in veins, in beds and loose, against a
/// dynamo's, and the hours of a dynamo's copper by each. A reading, not a promise: where bodies
/// lie is an authoring prior, and one near is still to be found. Returns how many worlds have
/// some settlement with a dynamo's ore in bodies that show within a digging walk, and how many
/// would by the veins alone, as every world was before the beds.
fn report(groups: usize, sites: &[(&str, u64)]) -> (usize, usize) {
    let (copper, ore) = (good("core:good/copper"), good("core:good/copper_ore"));
    let firewood = good("core:good/firewood");
    let copper_kg = takes("core:recipe/build_dynamo", copper);
    let smelt = "core:recipe/smelt_copper";
    let ore_kg = copper_kg * takes(smelt, ore);
    let smelting = content().catalog.recipes.iter().find(|r| r.id == smelt);
    let mut out = format!(
        "worlds of {groups}: a dynamo takes {copper_kg:.0} kg of copper: {ore_kg:.0} kg of ore, \
         {:.0} h of smelting and {:.0} kg of firewood, from any body\n",
        copper_kg * smelting.expect(smelt).unit_h,
        copper_kg * takes(smelt, firewood)
    );
    let (mut held, mut by_veins) = (0usize, 0usize);
    let (mut some, mut some_veins) = (0usize, 0usize);
    for &(preset, seed) in sites {
        let band = if groups == 1 { 0 } else { 30 };
        let sim = world(preset, seed, civ_sim::DEFAULT_MAP_SIZE, band, groups);
        let rows = about(&sim, ore_kg);
        assert_eq!(rows.len(), groups, "{preset} {seed}");
        let of = |f: &dyn Fn(&[Near; 2]) -> bool| rows.iter().filter(|r| f(&r.0)).count();
        let with_vein = of(&|n| n[0].enough(ore_kg));
        let with = of(&|n| n.iter().any(|k| k.enough(ore_kg)));
        held += usize::from(with > 0);
        by_veins += usize::from(with_vein > 0);
        some += with;
        some_veins += with_vein;
        let on_map = |bed: bool| {
            let all = sim.land().deposits.iter();
            all.filter(|d| usize::from(d.body.good) == ore)
                .filter(|d| keyed_by(d.id, beds()) == bed)
                .count()
        };
        out.push_str(&format!(
            "  {preset} {seed}: {with} of {groups} have enough showing ({with_vein} in veins); on \
             the map {} veins, {} beds\n",
            on_map(false),
            on_map(true)
        ));
        for (near, loose) in &rows {
            out.push_str("    ");
            for (name, n) in ["veins", "beds"].iter().zip(near) {
                out.push_str(&format!(
                    "{name} {} ({} showing) {:.0} t",
                    n.bodies,
                    n.showing,
                    n.fit_kg / 1000.0
                ));
                if let Some((dig, carried, w)) = n.hours {
                    out.push_str(&format!(
                        " [{dig:.0} h dug, {carried:.0} h carried, {w:.0} min]"
                    ));
                }
                out.push_str("; ");
            }
            out.push_str(&format!("loose {loose:.0} kg\n"));
        }
    }
    let worlds = sites.len();
    println!(
        "{out}  of {worlds} worlds {held} hold enough showing by some settlement ({by_veins} in \
         veins); of {} settlements {some} ({some_veins} in veins)",
        worlds * groups
    );
    (held, by_veins)
}

/// Twelve default sites, in two halves so the harness can live them side by side. One place may
/// lack copper: some do.
#[test]
fn copper_within_reach_of_default_sites_in_the_valley_is_told_beside_what_a_dynamo_takes() {
    let sites: Vec<_> = (1..=6).map(|s| ("river_valley", s)).collect();
    let (held, veins) = report(1, &sites);
    assert!(held >= veins && held < sites.len(), "{held} of six");
}

#[test]
fn copper_within_reach_of_default_sites_on_the_coast_is_told_beside_what_a_dynamo_takes() {
    let sites: Vec<_> = (1..=6).map(|s| ("ria_coast", s)).collect();
    let (held, veins) = report(1, &sites);
    assert!(held > veins && held < sites.len(), "{held} of six");
}

/// The worlds of several settlements [`report`] is read over.
const WORLDS: [(&str, u64); 6] = [
    ("river_valley", 1),
    ("river_valley", 2),
    ("river_valley", 3),
    ("ria_coast", 1),
    ("ria_coast", 2),
    ("ria_coast", 3),
];

#[test]
fn most_worlds_of_three_settlements_hold_a_dynamos_copper_where_someone_can_find_it() {
    let (held, _) = report(3, &WORLDS);
    assert!(2 * held > WORLDS.len(), "{held} of {}", WORLDS.len());
}

#[test]
fn most_worlds_of_ten_settlements_hold_a_dynamos_copper_where_someone_can_find_it() {
    // The first and last of them, the two with fewest such settlements when all six were read
    // (plan §7, "Copper in the beds"): a world of ten takes long to make.
    let worlds = [WORLDS[0], WORLDS[5]];
    let (held, _) = report(10, &worlds);
    assert!(2 * held > worlds.len(), "{held} of {}", worlds.len());
}

/// The land profile's rule for the beds, by index: its last for copper ore, with keyed ids.
fn beds() -> usize {
    let ore = good("core:good/copper_ore");
    let rules = &content().land.params.deposits;
    let i = rules.iter().rposition(|r| r.good == ore).expect("a rule");
    assert!(rules[i].keyed_ids, "the beds' rule is not the veins'");
    i
}

/// A body such as rule `rule` lays at `at`, the middle of every range, showing, under no cover.
fn middling(rule: &DepositRule, at: (f32, f32)) -> civ_land::deposits::Body {
    let mid = |(lo, hi): (f64, f64)| (lo + hi) / 2.0;
    let (r, thick) = (mid(rule.radius_m), mid(rule.thickness_m));
    civ_land::deposits::Body {
        good: rule.good as u16,
        at_cm: (
            (f64::from(at.0) * 100.0) as i64,
            (f64::from(at.1) * 100.0) as i64,
        ),
        radius_cm: (r * 100.0).round() as i32,
        top_cm: 0,
        thickness_cm: (thick * 100.0).round() as i32,
        quality: mid(rule.quality) as f32,
        exposed: true,
        initial_kg: std::f64::consts::PI * r * r * thick * rule.density_kg_m3,
    }
}

/// Mass and grade: a bed holds more ore fit for use than a vein's body, and copper within the
/// research's prior for a bulk body (03-05 §2.2: 0.2-1.0 % of the rock), but an hour's digging
/// brings less than half of what it brings at a vein's, even with nothing over it. What is carried
/// home is picked ore either way, so the smelting is the same: poor ore costs in the digging, the
/// sorting and the heap.
#[test]
fn a_bed_holds_more_copper_than_a_vein_and_gives_less_for_an_hour() {
    let rules = &content().land.params.deposits;
    let ore = good("core:good/copper_ore");
    let vein = rules.iter().find(|r| r.good == ore).expect("the veins");
    let bed = &rules[beds()];
    let of = |rule: &DepositRule| Deposit {
        id: civ_core::PermanentId::from_raw(1).expect("an id"),
        body: middling(rule, (100.0, 100.0)),
        taken_kg: 0.0,
        removed_kg: 0.0,
    };
    let fit = |d: &Deposit| d.left_kg() * f64::from(d.body.quality);
    let (v, b) = (of(vein), of(bed));
    assert!(fit(&b) > 5.0 * fit(&v), "{} and {}", fit(&b), fit(&v));
    let (vh, bh) = (dig_h_per_kg(vein, &v), dig_h_per_kg(bed, &b));
    assert!(bh > 2.0 * vh, "{bh} and {vh} hours a kilogram");
    // The bed's own rock, all of it, at the 8 % the picked ore holds and three fifths of its
    // copper picked out.
    for (q, grade) in [(bed.quality.0, 0.002), (bed.quality.1, 0.010)] {
        assert!((q * 0.08 / 0.6 - grade).abs() < 1e-9, "{q}");
    }
    assert!(bed.per_km2 < vein.per_km2, "beds are fewer than veins");
}

/// A settlement prospects and digs a bed (B28): a household short only of copper for its
/// instrument, knowing how to smelt it, with no loose ore and no other body on the land, goes out
/// to look over ground too gentle for the veins, finds a bed showing there some way off, digs it
/// and smelts what it picked out. The bed is laid by the test as its rule lays them, showing, on
/// ground the household would look over; nothing else is given.
#[test]
fn a_household_short_of_copper_looks_over_gentle_ground_finds_a_bed_and_smelts_its_ore() {
    use crate::telegraph::{pair, set, teach};
    let mut sim = crate::telegraph::world();
    let [(a, sa, _), (b, _, _)] = pair(&sim);
    let [instrument, copper, timber, iron, ore] = [
        "core:good/telegraph_instrument",
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/copper_ore",
    ]
    .map(good);
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/copper_smelting",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    set(&mut sim, a, iron, 8.0);
    set(&mut sim, a, timber, 4.0);
    let r = sim.rules().land.resource("copper_ore").expect("loose ore");
    let land = sim.land_mut_for_tests();
    land.stocks[r].fill(0.0);
    land.deposits.retain(|d| usize::from(d.body.good) != ore);
    sim.people_mut_for_tests().rebuild_indexes();
    // Its walking field is drawn as it lives its first day here.
    sim.advance_minutes(24 * 60).expect("advances");
    let (max_walk, dig) = {
        let acts = &sim.rules().catalog.activities;
        let dig = acts
            .iter()
            .position(|x| x.id == "core:activity/dig_ore")
            .expect("digging ore");
        (f64::from(acts[dig].max_walk_minutes), dig as u16)
    };
    let rules = sim.rules().land.deposits.clone();
    let vein = rules.iter().find(|r| r.good == ore).expect("the veins");
    let bed = &rules[beds()];
    // Ground it would look over on one of the coming days, fit for a bed and too gentle for a
    // vein.
    let today = sim.now().day_index();
    let at = (today + 1..today + 60)
        .find_map(|day| {
            sim.with_ctx_for_tests(|pop, ctx| {
                pop.prospect_points_for_tests(ctx, a, ore, max_walk, day)
                    .filter(|p| {
                        let cell = civ_agents::population::cell_of(ctx.map, p.at);
                        let slope = f64::from(civ_world::terrain::slope_at(ctx.map, cell));
                        (15.0..35.0).contains(&p.walk_min)
                            && slope >= bed.slope.0
                            && slope < vein.slope.0
                    })
            })
            .map(|p| p.at)
        })
        .expect("gentle ground to look over within half an hour of home");
    let id = civ_land::deposits::keyed_id(beds(), 999);
    sim.land_mut_for_tests().deposits.push(Deposit {
        id,
        body: middling(bed, at),
        taken_kg: 0.0,
        removed_kg: 0.0,
    });
    let (mut looked, mut most_ore, mut made) = (false, 0.0f64, 0.0f64);
    for _ in 0..90 * 24 {
        sim.advance_minutes(60).expect("advances");
        looked |= sim
            .people()
            .people
            .iter()
            .any(|(_, p)| p.act.def == dig && p.act.target == civ_agents::Target::None);
        let s = &sim.people().household(a).expect("household").stores;
        most_ore = most_ore.max(s[ore]);
        // Its copper, and the copper built into the instrument so far.
        made = made.max(s[copper] + 10.0 * s[instrument]);
    }
    let d = sim.land().deposits.iter().find(|d| d.id == id).copied();
    let d = d.expect("the bed");
    let picked = d.taken_kg * f64::from(d.body.quality);
    println!(
        "looked {looked}, {:.0} kg of rock dug, {picked:.0} kg of ore picked, {most_ore:.1} kg held \
         at most, {made:.2} kg of copper",
        d.taken_kg
    );
    assert!(looked, "someone went out to look for a body");
    assert!(sim.people().knows_deposit(sa, id), "the bed was found");
    assert!(d.taken_kg > 0.0, "it was dug");
    // Mass: what is left and what was taken make the whole, and no more ore came home than was
    // picked from the rock, nor more copper than that ore gives.
    assert!((d.left_kg() + d.taken_kg - d.body.initial_kg).abs() < 1e-6 * d.body.initial_kg);
    assert!(most_ore <= picked + 1e-6, "{most_ore} of {picked}");
    let ore_a_kg = takes("core:recipe/smelt_copper", ore);
    assert!(made > 0.0, "copper was smelted from it");
    assert!(made <= picked / ore_a_kg + 1e-6, "{made} from {picked}");
}
