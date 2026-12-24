//! Diagnostic (scratch, never merged): the survey of slice B29, step 0. On the ground worlds have,
//! how many settlements have a site in reach where a water wheel grinds faster than a saddle quern
//! or a rotary quern when the river is low, how long a race it needs, how many families it could
//! grind for, and whether it pays one family, a few neighbours or nobody.
//!
//! ```sh
//! mill_sites presets                                      # every worldgen preset's id
//! mill_sites <preset id> <seed> <groups> <band> <days> <budget minutes>
//! mill_sites table <files the runs were written to>...
//! ```
//!
//! Everything is the engine's own: sites by `mill_site`, power by `Installation::power_kw`, flows by
//! the world's weather and water, hours a kilogram by `value::way_h`, whole-diet flour by
//! `needs_a_year`. The sums over days, families and years, and whether a neighbour gains by a mill,
//! are worked out here: the engine weighs those inside `review_mill`, at a pace no wheel limits.
//!
//! Each figure of a settlement's line:
//! - `site`: whether any of its homes has a site; `homes_site`, `homes_quern_low` and
//!   `homes_rotary_low` how many have one at all, and one that beats each quern at low flow. The rest
//!   is of the strongest site at low flow of all its homes'.
//! - `kw_engine`: the power at low flow the engine's own siting sees. It takes a tail in a lake or
//!   the sea at the bed's height, not the water's; every other figure is with the water's.
//! - `far_m` from that home to the wheel in a straight line, `home_min` and `walk_min` from it and
//!   from the hearth on foot, a dash beyond the walk to a mill the content allows.
//! - `head_m`, the fall at the wheel; `race_m` and `dig_h`, its headrace and the digging of it;
//!   `race_m3s`, what the headrace carries full.
//! - `ground_h`: the same digging were the race cut or banked to its line through the ground as it
//!   lies, which the engine does not look at; `cut_m` and `fill_m` the most the ground stands over
//!   and under that line, `wet_m` how much of it lies over water past its intake.
//! - `mean_m3s` the reach's mean flow; `low_share` the low flow as a share of it: of 30 years of the
//!   world's own weather, the median of each year's leanest calendar month's mean flow; `low_m3s`
//!   the two together; `q95_share` the flow passed on 95 days in 100, for comparison.
//! - `kw_mean`, `kw_low`, `kgh_mean`, `kgh_low`: power and kilograms of flour an hour at each.
//! - `quern_kgh`, `rotary_kgh`: the same by hand, at `level`, the median household's best miller's
//!   skill; `quern_mid`, `rotary_mid` at middling skill.
//! - `race_quern_m`, `race_rotary_m`: the shortest race of any home's that beats each at low flow.
//! - `need_kg`, flour a family (the median household, `family` people) would need a year were it all
//!   it ate; `lived_kg`, what a household here really made, by the year, after its first year.
//! - `fams_low`: families of `need_kg` the mill grinds for in the leanest month of a middling year,
//!   `hours` a day; `fams_year` over the whole of a mean year; `fams_low_24h` were it never to stop.
//! - `fams_eaten`: `fams_low` at `lived_kg` a family, not `need_kg`.
//!
//! What a mill pays is asked of every home's sites, the strongest and those of less digging and less
//! power, and the best answer told; left out where too little was lived to know `lived_kg`:
//! - `gain_quern`, `gain_rotary`: other households that would gain by its toll, walk and wait at low
//!   flow, were each quern what they had.
//! - `pay_quern`, `pay_rotary`: neighbours' whole custom its owner needs for the mill to pay over a
//!   ditch's years, at low flow and `lived_kg`: 0 alone, `never` where more than gain or the wheel can
//!   serve, or its owner cannot walk there. `own_quern`, `own_rotary`: families it would take to pay
//!   were it theirs in common, each walking there; `never` past those who live there.
//! - `payg_*`, `owng_*`: the same by the ground's digging, and `payg_race_*`, `payg_dig_*` the race
//!   that does it.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use civ_agents::Behavior;
use civ_agents::irrigation::DitchPlanParams;
use civ_agents::params::{GoodDef, RecipeDef, interpolate};
use civ_agents::person::Flow;
use civ_agents::population::{Population, cell_of};
use civ_agents::value::{Power, WayAt, way_h};
use civ_core::PermanentId;
use civ_core::time::DAYS_PER_YEAR;
use civ_land::day_of_year;
use civ_land::power::Installation;
use civ_land::weather::month_of;
use civ_sim::{NewWorld, SPEED_MAX, Sim};
use civ_world::{WATER_LAKE, WATER_LAND, WATER_OCEAN, WorldMap};

const FLOW_YEARS: usize = 30;
const YEAR: f64 = DAYS_PER_YEAR as f64;
/// Hours a wheel, its shaft and its stones cost, all told (civ-content's tests/later.rs), where no
/// household here can put its own figure on one.
const WHEEL_H: f64 = 373.0;
/// Powers a cheaper site than the strongest is looked for at, as multiples of what beats a saddle
/// quern: by the root of two, to a wheel's full rating.
const POWERS: [f64; 10] = [1.0, 1.41, 2.0, 2.83, 4.0, 5.66, 8.0, 11.3, 16.0, 22.6];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let content = || {
        let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the content loads")
    };
    match args.first().map(String::as_str) {
        Some("presets") => {
            for p in &content().presets {
                println!("{}", p.id);
            }
        }
        Some("table") => table(&args[1..]),
        Some(preset) => {
            let number = |i: usize| -> u64 {
                args.get(i)
                    .and_then(|s| s.parse().ok())
                    .expect("<preset> <seed> <groups> <band> <days> <budget minutes>")
            };
            let (seed, groups, band) = (number(1), number(2), number(3) as u32);
            run(
                &content(),
                preset,
                (seed, groups, band),
                number(4) as i64,
                Duration::from_secs(60 * number(5)),
            );
        }
        None => panic!("say presets, table or a preset's id"),
    }
}

/// Lives a world until it is settled, or for as long as `budget` allows, and surveys it.
fn run(
    content: &civ_content::ContentRegistry,
    preset: &str,
    (seed, groups, band): (u64, u64, u32),
    days: i64,
    budget: Duration,
) {
    let began = Instant::now();
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Mills".to_owned(),
            seed,
            preset_id: preset.to_owned(),
            size_cells: 2048,
            band_size: band,
            neighbours: vec![band; groups.saturating_sub(1) as usize],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("the world generates");
    if let Some(problem) = sim.founding_problem() {
        println!("founding: {problem}");
    }
    sim.set_speed(SPEED_MAX).expect("Max is a speed");
    println!(
        "{preset} seed {seed}, {groups} groups of {band} (0: the default), generated in {:.0} s",
        began.elapsed().as_secs_f64()
    );
    let flour = good_index(&sim, "core:good/flour");
    let made = |sim: &Sim| -> BTreeMap<PermanentId, f64> {
        sim.people()
            .households
            .iter()
            .map(|(_, h)| (h.id, h.flows.get(Flow::Made, flour)))
            .collect()
    };
    // Flour is counted once they have a year behind them: the first is lived on carried food.
    let mut before = BTreeMap::new();
    let mut lived = 0;
    let mut places = usize::MAX;
    while lived < days && began.elapsed() < budget {
        // Settlements founded since live by household days too.
        if places != sim.land().settlements.len() {
            places = sim.land().settlements.len();
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        sim.advance_minutes(1440).expect("the world lives on");
        lived += 1;
        if lived == DAYS_PER_YEAR {
            before = made(&sim);
        }
    }
    println!(
        "lived {lived} days of {days} in {:.0} s; {} people in {} households",
        began.elapsed().as_secs_f64(),
        sim.people().people.iter().count(),
        sim.people().households.iter().count()
    );
    let counted = lived - DAYS_PER_YEAR;
    let after = made(&sim);
    // Less than half a year misses a season's grinding: no figure rather than a poor one.
    let lived_kg: BTreeMap<PermanentId, f64> = if counted * 2 >= DAYS_PER_YEAR {
        before
            .iter()
            .filter_map(|(h, b)| Some((*h, (after.get(h)? - b).max(0.0) * YEAR / counted as f64)))
            .collect()
    } else {
        BTreeMap::new()
    };
    let world = format!(
        "preset={} seed={seed} groups={groups} band={band} days={lived}",
        preset.rsplit('/').next().unwrap_or(preset)
    );
    survey(&mut sim, &world, &lived_kg);
    println!("END after {:.0} s", began.elapsed().as_secs_f64());
}

fn good_index(sim: &Sim, id: &str) -> usize {
    let goods = &sim.rules().catalog.goods;
    goods.iter().position(|g| g.id == id).expect(id)
}

fn recipe<'a>(sim_rules: &'a civ_sim::Rules, id: &str) -> &'a RecipeDef {
    let recipes = &sim_rules.catalog.recipes;
    recipes.iter().find(|r| r.id == id).expect(id)
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    (!v.is_empty()).then(|| (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2.0)
}

/// Hours of somebody's time a kilogram of what `r` makes takes at `speed`, its power `kw` (no bound
/// for work by hand): [`way_h`] with its makings and tools for nothing, which every way alike pays.
fn hours_a_kg(goods: &[GoodDef], r: &RecipeDef, speed: f64, kw: f64) -> f64 {
    if r.kwh_per_unit > 0.0 && kw <= 0.0 {
        return f64::INFINITY;
    }
    let at = WayAt {
        units: 1.0,
        per: r.outputs.first().map_or(1.0, |o| o.1),
        speed,
        crew: 1.0,
        power: Power {
            kw,
            kwh_h: 0.0,
            wheel: true,
        },
    };
    way_h(goods, r, at, &|_| Some(0.0)).unwrap_or(f64::INFINITY)
}

/// The rivers' flow against their mean on each day of the next [`FLOW_YEARS`] whole years, with its
/// month, by the world's own weather and water lived on without its people.
fn flow_years(sim: &Sim) -> Vec<Vec<(usize, f64)>> {
    let (land, params) = (sim.land(), &sim.rules().land);
    let (mut weather, mut water) = (land.weather.clone(), land.water.clone());
    let mut years = Vec::new();
    let mut year = Vec::new();
    while years.len() < FLOW_YEARS {
        let day = weather.today.day;
        let got = weather.live(&params.weather, &land.climatology);
        water.day(&params.water, got.surplus_mm);
        if year.is_empty() && day_of_year(day) != 0 {
            continue;
        }
        let share = water.flow_factor(&params.water, land.climatology.surplus_mm_per_day);
        year.push((month_of(day), share));
        if year.len() == DAYS_PER_YEAR as usize {
            years.push(std::mem::take(&mut year));
        }
    }
    years
}

/// The least of a year's months, each the mean of `of` over its days.
fn leanest(year: &[(usize, f64)], of: &dyn Fn(f64) -> f64) -> f64 {
    let mut months = [(0.0f64, 0.0f64); 12];
    for &(m, f) in year {
        months[m].0 += of(f);
        months[m].1 += 1.0;
    }
    months
        .iter()
        .filter(|m| m.1 > 0.0)
        .map(|m| m.0 / m.1)
        .fold(f64::INFINITY, f64::min)
}

/// A site: the wheel, its intake and the hours its headrace takes to dig.
type Site = (Installation, [f64; 2], f64);

/// A home as the survey sees it.
struct Home {
    id: PermanentId,
    settlement: PermanentId,
    at: (f32, f32),
    people: f64,
    /// Its best miller's level, of those who know hand grinding.
    level: Option<f64>,
    need_kg: f64,
    /// What a kilogram of grain and a water wheel cost it, hours.
    grain_h: Option<f64>,
    wheel_h: Option<f64>,
    best: Option<Site>,
    over: [Option<Site>; 2],
    /// The least dug at each of [`POWERS`], up to the strongest.
    tried: Vec<Site>,
    /// What the engine's own siting makes its strongest site give at low flow.
    kw_engine: f64,
}

/// What the ground along a headrace asks, which the engine's siting does not look at: the hours of
/// digging it, the most it stands over and under the race's line, and its length over water.
struct Ground {
    dig_h: f64,
    cut_m: f64,
    fill_m: f64,
    wet_m: f64,
}

/// The ground along `site`'s headrace, its bed falling at `gradient` from the intake: each stretch
/// dug, or banked up, as a ditch so much deeper, by the engine's own hours.
fn ground_of(map: &WorldMap, dp: &DitchPlanParams, gradient: f64, site: &Site) -> Ground {
    let (a, b) = (site.1, site.0.at);
    let length = race_m(site).max(1e-6);
    let cell = f64::from(map.cell_size_m);
    let steps = (length * 4.0 / cell).ceil().max(1.0) as u32;
    let each = length / f64::from(steps);
    let top = civ_land::height_at(map, a[0] as f32, a[1] as f32);
    let mut out = Ground {
        dig_h: 0.0,
        cut_m: 0.0,
        fill_m: 0.0,
        wet_m: 0.0,
    };
    for i in 0..steps {
        let along = (f64::from(i) + 0.5) * each;
        let t = along / length;
        let at = (
            (a[0] + (b[0] - a[0]) * t) as f32,
            (a[1] + (b[1] - a[1]) * t) as f32,
        );
        let over = civ_land::height_at(map, at.0, at.1) - (top - gradient * along);
        let deep = DitchPlanParams {
            depth_m: dp.depth_m + over.abs(),
            ..dp.clone()
        };
        out.dig_h += deep.dig_hours(each);
        out.cut_m = out.cut_m.max(over);
        out.fill_m = out.fill_m.max(-over);
        if along > 1.5 * cell && map.water[cell_of(map, at)] != WATER_LAND {
            out.wet_m += each;
        }
    }
    out
}

/// What a mill is worth to a settlement against one quern: neighbours who would gain by it, the
/// custom its owner needs of them, and the families it would take to own it together.
#[derive(Clone, Copy)]
struct Worth {
    gain: usize,
    pay: Option<f64>,
    own: Option<f64>,
}

/// The fewest families so far, with the digging and the length of the race that asks so few.
type Fewest = Option<[f64; 3]>;

fn fewer(best: &mut Fewest, n: Option<f64>, dig_h: f64, race_m: f64) {
    if let Some(n) = n
        && best.is_none_or(|b| (n, dig_h) < (b[0], b[1]))
    {
        *best = Some([n, dig_h, race_m]);
    }
}

fn race_m(s: &Site) -> f64 {
    (s.0.at[0] - s.1[0]).hypot(s.0.at[1] - s.1[1])
}

fn survey(sim: &mut Sim, world: &str, lived: &BTreeMap<PermanentId, f64>) {
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let by_water = recipe(&rules, "core:recipe/grind_grain_water");
    let by_hand = [
        recipe(&rules, "core:recipe/grind_grain"),
        recipe(&rules, "core:recipe/grind_grain_rotary"),
    ];
    let wheelwright = recipe(&rules, "core:recipe/build_water_wheel");
    let milling = by_water.skill.expect("grinding is skilled");
    let speed_at = |level: f64| interpolate(&rules.catalog.skills[milling].speed, level).max(1e-6);
    let flour = by_water.outputs[0].0;
    let (grain, per_in) = by_water.inputs[0];
    let per = by_water.outputs[0].1;
    let max_share = rules.land.ditches.max_share;
    let [mill_hours, upkeep_h, toll] = Population::mill_terms_for_survey();
    let dp = &rules.people.ditches;
    let gradient = rules.land.ditches.min_gradient;
    let life_years = dp.life_years;
    let trip = rules
        .catalog
        .activities
        .iter()
        .find(|a| a.behavior == Behavior::Mill)
        .expect("grain is carried to mills");

    let years = flow_years(sim);
    let low = median(years.iter().map(|y| leanest(y, &|f| f)).collect()).expect("years");
    let mut every: Vec<f64> = years.iter().flatten().map(|d| d.1).collect();
    every.sort_by(f64::total_cmp);
    let q95 = every[every.len() / 20];
    let mean = every.iter().sum::<f64>() / every.len() as f64;
    let mut lean_months = [0u32; 12];
    let mut by_month = [0.0f64; 12];
    for y in &years {
        let mut m = [(0.0f64, 0.0f64); 12];
        for &(k, f) in y {
            m[k].0 += f;
            m[k].1 += 1.0;
        }
        let means = m.map(|(s, n): (f64, f64)| s / n.max(1.0));
        let least = (0..12).min_by(|&a, &b| means[a].total_cmp(&means[b]));
        lean_months[least.unwrap_or(0)] += 1;
        for (sum, x) in by_month.iter_mut().zip(means) {
            *sum += x / years.len() as f64;
        }
    }
    println!(
        "flow against its mean over {FLOW_YEARS} years: mean {mean:.3}, leanest month of a middling \
         year {low:.3}, passed on 95 days in 100 {q95:.3}, least day {:.3}",
        every[0]
    );
    println!("  January to December: {by_month:.2?}; years each was the leanest: {lean_months:?}");

    let mut homes: Vec<Home> = sim.with_ctx_for_tests(|pop, ctx| {
        pop.households
            .iter()
            .filter(|(_, h)| !h.members.is_empty())
            .filter_map(|(_, h)| {
                let costs = pop.own_costs_for_tests(ctx, h.id);
                let price = |g: usize| costs.get(g).copied().flatten();
                let level = h
                    .members
                    .iter()
                    .filter_map(|m| pop.person(*m))
                    .filter(|p| by_hand[0].technique.is_none_or(|t| p.knows(t)))
                    .map(|p| p.skill(milling))
                    .reduce(f64::max);
                let once = WayAt {
                    units: 1.0,
                    per: 1.0,
                    speed: 1.0,
                    crew: 1.0,
                    power: Power::default(),
                };
                Some(Home {
                    id: h.id,
                    settlement: h.settlement?,
                    at: h.home,
                    people: h.members.len() as f64,
                    level,
                    need_kg: pop.needs_a_year(ctx, h, flour, false),
                    grain_h: price(grain),
                    wheel_h: way_h(&ctx.catalog.goods, wheelwright, once, &price),
                    best: None,
                    over: [None, None],
                    tried: Vec::new(),
                    kw_engine: 0.0,
                })
            })
            .collect()
    });

    // Each settlement's skill at the stones, and the power a wheel needs to beat its querns.
    let settlements: Vec<(PermanentId, String, (f32, f32))> = sim
        .land()
        .settlements
        .iter()
        .map(|s| (s.id, s.name.replace(' ', "_"), s.hearth_m))
        .collect();
    let levels: BTreeMap<PermanentId, f64> = settlements
        .iter()
        .map(|&(id, _, _)| {
            let here = homes.iter().filter(|h| h.settlement == id);
            // Middling where nobody here grinds by hand.
            (
                id,
                median(here.filter_map(|h| h.level).collect()).unwrap_or(0.5),
            )
        })
        .collect();
    // A hair over what grinds as fast: as fast is not faster.
    let beats_kw = |k: usize, speed: f64| {
        by_water.kwh_per_unit / (hours_a_kg(goods, by_hand[k], speed, 0.0) * per) * 1.000_001
    };

    // The engine sites a mill by its reaches' mean flow: at low flow, every reach is given that.
    let means: Vec<f32> = sim.map().reaches.iter().map(|r| r.discharge_m3s).collect();
    for r in &mut sim.map_mut_for_tests().reaches {
        r.discharge_m3s = (f64::from(r.discharge_m3s) * low) as f32;
    }
    let low_kw = |s: &Site| {
        s.0.power_kw(f64::from(means[s.0.reach as usize]) * low, max_share)
    };
    sim.with_ctx_for_tests(|pop, ctx| {
        for h in &mut homes {
            let site = pop.mill_site_for_survey(ctx, h.id, f64::INFINITY);
            h.kw_engine = site.as_ref().map_or(0.0, &low_kw);
        }
    });
    // A reach's last cell may be the lake or sea it ends in, and the engine takes its fall to that
    // cell's bed: there the tail is the water's own surface.
    let drowned: Vec<(usize, f32)> = {
        let map = sim.map();
        let mut ends: Vec<usize> = map
            .reaches
            .iter()
            .filter_map(|r| r.cells.last().map(|&c| c as usize))
            .collect();
        ends.sort_unstable();
        ends.dedup();
        ends.into_iter()
            .filter_map(|c| {
                let level = match map.water[c] {
                    WATER_OCEAN => map.sea_level_m,
                    WATER_LAKE => {
                        let lake = (map.lake_id[c] as usize).checked_sub(1)?;
                        map.lakes.get(lake)?.level_m
                    }
                    _ => return None,
                };
                (level > map.elevation[c]).then_some((c, level))
            })
            .collect()
    };
    let beds: Vec<f32> = drowned.iter().map(|d| sim.map().elevation[d.0]).collect();
    {
        let map = sim.map_mut_for_tests();
        for &(c, level) in &drowned {
            map.elevation[c] = level;
        }
    }
    sim.with_ctx_for_tests(|pop, ctx| {
        for h in &mut homes {
            h.best = pop.mill_site_for_survey(ctx, h.id, f64::INFINITY);
            let speed = speed_at(levels.get(&h.settlement).copied().unwrap_or(0.5));
            for k in 0..2 {
                // A little over, as the flows are kept in single precision.
                let kw = beats_kw(k, speed) * 1.000_01;
                h.over[k] = pop
                    .mill_site_for_survey(ctx, h.id, kw)
                    .filter(|s| low_kw(s) >= beats_kw(k, speed));
            }
            for x in POWERS {
                let kw = beats_kw(0, speed) * x;
                let Some(site) = pop.mill_site_for_survey(ctx, h.id, kw * 1.000_01) else {
                    break;
                };
                h.tried.push(site);
                // Short of what was asked: there is no stronger.
                if low_kw(&site) < kw {
                    break;
                }
            }
            if let Some(site) = h.best
                && !h.tried.contains(&site)
            {
                h.tried.push(site);
            }
        }
    });
    {
        let map = sim.map_mut_for_tests();
        for (&(c, _), &bed) in drowned.iter().zip(&beds) {
            map.elevation[c] = bed;
        }
    }
    for (r, &m) in sim.map_mut_for_tests().reaches.iter_mut().zip(&means) {
        r.discharge_m3s = m;
    }

    for (id, name, hearth) in settlements {
        let here: Vec<&Home> = homes.iter().filter(|h| h.settlement == id).collect();
        if here.is_empty() {
            println!("{name}: nobody lives there");
            continue;
        }
        let level = levels[&id];
        let speed = speed_at(level);
        let hand = by_hand.map(|r| hours_a_kg(goods, r, speed, 0.0));
        let mid = by_hand.map(|r| 1.0 / hours_a_kg(goods, r, speed_at(0.5), 0.0));
        let family = median(here.iter().map(|h| h.people).collect()).unwrap_or(1.0);
        let need_kg = median(here.iter().map(|h| h.need_kg).collect()).unwrap_or(0.0);
        let ground: Vec<f64> = here
            .iter()
            .filter_map(|h| lived.get(&h.id))
            .copied()
            .collect();
        let lived_kg =
            (!ground.is_empty()).then(|| ground.iter().sum::<f64>() / ground.len() as f64);
        let mut line = format!(
            "S {world} place={name} homes={} family={family:.1} level={level:.2} \
             quern_kgh={:.2} rotary_kgh={:.2} quern_mid={:.2} rotary_mid={:.2} need_kg={need_kg:.0} \
             lived_kg={} low_share={low:.3} q95_share={q95:.3} kw_engine={:.3}",
            here.len(),
            1.0 / hand[0],
            1.0 / hand[1],
            mid[0],
            mid[1],
            told(lived_kg),
            here.iter().map(|h| h.kw_engine).fold(0.0, f64::max),
        );
        let best = here
            .iter()
            .enumerate()
            .filter_map(|(i, h)| Some((i, h.best.as_ref()?)))
            .max_by(|(_, a), (_, b)| {
                let kw = low_kw(a).total_cmp(&low_kw(b));
                kw.then(b.2.total_cmp(&a.2))
            });
        let Some((owner, site)) = best else {
            println!("{line} site=no");
            continue;
        };
        let wheel = site.0;
        let ground = ground_of(sim.map(), dp, gradient, site);
        let q = f64::from(means[wheel.reach as usize]);
        let kw = [wheel.power_kw(q, max_share), low_kw(site)];
        let by_wheel = kw.map(|kw| hours_a_kg(goods, by_water, speed, kw));
        // Minutes from the hearth and from each home to a wheel, where the content's walk to a mill
        // reaches. The walk is taken from the wheel outward: the engine walks it from the home, which
        // differs by the slope alone.
        let walk_to = |at: [f64; 2]| -> (Option<f64>, Vec<Option<f64>>) {
            let walk = sim.nav().travel_field(
                &sim.map().elevation,
                cell_of(sim.map(), (at[0] as f32, at[1] as f32)),
                trip.max_walk_minutes as f32 * 60.0,
                &|c| sim.land().wear.factor(c),
            );
            let minutes = |from: (f32, f32)| {
                walk.seconds_to(cell_of(sim.map(), from))
                    .map(|s| f64::from(s) / 60.0)
            };
            let homes: Vec<Option<f64>> = here.iter().map(|h| minutes(h.at)).collect();
            (minutes(hearth), homes)
        };
        let (hearth_min, homes_min) = walk_to(wheel.at);
        let beating = |k: usize| here.iter().filter(|h| h.over[k].is_some()).count();
        let shortest = |k: usize| {
            here.iter()
                .filter_map(|h| h.over[k].as_ref().map(race_m))
                .reduce(f64::min)
        };
        // Kilograms a day at each day's own flow, against what a family's people need.
        let kg_day = |w: &Installation, f: f64| {
            let q = f64::from(means[w.reach as usize]);
            mill_hours / hours_a_kg(goods, by_water, speed, w.power_kw(q * f, max_share))
        };
        let lean_day = |w: &Installation| {
            let least = years.iter().map(|y| leanest(y, &|f| kg_day(w, f)));
            median(least.collect()).unwrap_or(0.0)
        };
        let need_day = (need_kg / YEAR).max(1e-9);
        let lean = lean_day(&wheel);
        let all: f64 = years.iter().flatten().map(|d| kg_day(&wheel, d.1)).sum();
        let year_kg = all / years.len() as f64;
        let fams_low = lean / need_day;
        line += &format!(
            " site=yes homes_site={} homes_quern_low={} homes_rotary_low={} far_m={:.0} home_min={} \
             walk_min={} head_m={:.2} race_m={:.0} dig_h={:.0} ground_h={:.0} cut_m={:.1} \
             fill_m={:.1} wet_m={:.0} race_m3s={:.3} mean_m3s={q:.3} low_m3s={:.3} \
             kw_mean={:.3} kw_low={:.3} kgh_mean={:.2} kgh_low={:.2} race_quern_m={} race_rotary_m={} \
             hours={mill_hours} fams_low={fams_low:.2} fams_year={:.2} fams_low_24h={:.2} \
             fams_eaten={}",
            here.iter().filter(|h| h.best.is_some()).count(),
            beating(0),
            beating(1),
            (wheel.at[0] - f64::from(here[owner].at.0))
                .hypot(wheel.at[1] - f64::from(here[owner].at.1)),
            told(homes_min[owner]),
            told(hearth_min),
            wheel.head_m,
            race_m(site),
            site.2,
            ground.dig_h,
            ground.cut_m,
            ground.fill_m,
            ground.wet_m,
            wheel.race_m3s,
            q * low,
            kw[0],
            kw[1],
            1.0 / by_wheel[0],
            1.0 / by_wheel[1],
            told(shortest(0)),
            told(shortest(1)),
            year_kg / YEAR / need_day,
            fams_low * 24.0 / mill_hours,
            told(lived_kg.filter(|kg| *kg > 0.0).map(|kg| lean * YEAR / kg)),
        );
        // How its people price a wheel and grain.
        let wheel_h = median(here.iter().filter_map(|h| h.wheel_h).collect());
        let grain_h = median(here.iter().filter_map(|h| h.grain_h).collect()).unwrap_or(0.0);
        line += &format!(
            " wheel_h={:.0}{} grain_h={grain_h:.3}",
            wheel_h.unwrap_or(WHEEL_H),
            if wheel_h.is_some() { "" } else { "?" }
        );
        let Some(eats) = lived_kg.filter(|kg| *kg > 0.0) else {
            println!("{line}");
            continue;
        };
        // What the mill at `s`, its race `dig_h` hours' work, is worth to home `me` and those round
        // it. A neighbour gains as `review_mill` weighs grinding for a toll (its flour, and the grain
        // in it, against the walk and the wait), but at the wheel's pace and with no more in a trip
        // than its session grinds. The mill pays its owner as `mill_site` weighs it (what it saves,
        // less its keeping, over a ditch's years, against the digging and the wheel), at low flow's
        // pace, with the toll's flour worth its grain and what grinding it here takes.
        let worth = |me: usize, s: &Site, dig_h: f64, away: &[Option<f64>]| -> [Worth; 2] {
            let pace = hours_a_kg(goods, by_water, speed, low_kw(s));
            let can_kg = lean_day(&s.0) * YEAR;
            let owes = (dig_h + wheel_h.unwrap_or(WHEEL_H)) / life_years + upkeep_h;
            let load = (rules.people.household.carry_kg / per_in)
                .min(f64::from(trip.max_minutes) / 60.0 / (pace * per));
            let walk_h = |minutes: f64| 2.0 * minutes / 60.0 / load;
            let reached: Vec<f64> = away.iter().flatten().copied().collect();
            let custom_kg = eats / (1.0 - toll);
            [0, 1].map(|k: usize| {
                let gain = away
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| i != me)
                    .filter_map(|(_, m)| *m)
                    .filter(|&m| {
                        pace * per + walk_h(m) + toll * per_in * grain_h
                            < hand[k] * per * (1.0 - toll)
                    })
                    .count();
                let saves = (hand[k] - pace) * eats.min(can_kg);
                // A wheel slower than its own stones, or out of its owner's reach, is no mill for it.
                let pay = if away[me].is_none() || pace >= hand[k] {
                    None
                } else if saves >= owes {
                    Some(0.0)
                } else {
                    let toll_h = custom_kg * toll * (grain_h * per_in / per + pace);
                    let wanted = ((owes - saves) / toll_h.max(1e-9)).ceil();
                    let room = ((can_kg - eats).max(0.0) / custom_kg).floor();
                    (wanted <= room.min(gain as f64)).then_some(wanted)
                };
                let common = median(reached.clone())
                    .map_or(0.0, |m| (hand[k] - pace - walk_h(m) / per) * eats);
                let own = (common > 0.0)
                    .then(|| (owes / common).ceil())
                    .filter(|n| n * eats <= can_kg && *n <= reached.len() as f64);
                Worth { gain, pay, own }
            })
        };
        let mut walks = BTreeMap::new();
        let mut gain = [0; 2];
        // By the engine's digging and by the ground's; against each quern.
        let mut pay: [[Fewest; 2]; 2] = Default::default();
        let mut own: [[Fewest; 2]; 2] = Default::default();
        for (me, h) in here.iter().enumerate() {
            for s in &h.tried {
                let at = s.0.at;
                let cell = cell_of(sim.map(), (at[0] as f32, at[1] as f32));
                let (_, away) = walks.entry(cell).or_insert_with(|| walk_to(at));
                let by_ground = ground_of(sim.map(), dp, gradient, s).dig_h;
                for (g, dig_h) in [s.2, by_ground].into_iter().enumerate() {
                    for (k, w) in worth(me, s, dig_h, away).into_iter().enumerate() {
                        gain[k] = w.gain.max(gain[k]);
                        fewer(&mut pay[g][k], w.pay, dig_h, race_m(s));
                        fewer(&mut own[g][k], w.own, dig_h, race_m(s));
                    }
                }
            }
        }
        let families =
            |f: &Fewest| f.map_or_else(|| "never".to_owned(), |f| format!("{:.0}", f[0]));
        for (k, by) in ["quern", "rotary"].into_iter().enumerate() {
            line += &format!(
                " gain_{by}={} pay_{by}={} own_{by}={} payg_{by}={} owng_{by}={} payg_race_{by}={} \
                 payg_dig_{by}={}",
                gain[k],
                families(&pay[0][k]),
                families(&own[0][k]),
                families(&pay[1][k]),
                families(&own[1][k]),
                told(pay[1][k].map(|f| f[2])),
                told(pay[1][k].map(|f| f[1])),
            );
        }
        println!("{line}");
    }
}

/// A figure to one place, or a dash for none.
fn told(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| format!("{v:.1}"))
}

/// The settlements' lines of every run, by preset and by how the world was founded.
fn table(files: &[String]) {
    let mut rows: Vec<BTreeMap<String, String>> = Vec::new();
    let mut short = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        // A world whose budget ran out was surveyed as it stood, sooner than was asked.
        let lived = text.lines().find(|l| l.starts_with("lived "));
        if let Some(l) = lived.filter(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            words.get(1) != words.get(4)
        }) {
            println!("surveyed early, {f}: {l}");
        }
        if !text.lines().any(|l| l.starts_with("END ")) {
            let last = text.lines().last().unwrap_or("nothing written");
            short.push(format!("{f}: {last}"));
        }
        rows.extend(text.lines().filter(|l| l.starts_with("S ")).map(|l| {
            l.split_whitespace()
                .filter_map(|w| w.split_once('='))
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect()
        }));
    }
    let mut kinds: Vec<(String, String)> = rows
        .iter()
        .map(|r| (r["preset"].clone(), r["groups"].clone()))
        .collect();
    kinds.sort();
    kinds.dedup();
    for (preset, groups) in kinds {
        let here: Vec<&BTreeMap<String, String>> = rows
            .iter()
            .filter(|r| r["preset"] == preset && r["groups"] == groups)
            .collect();
        summary(&format!("{preset}, {groups} founding bands"), &here);
    }
    summary("every world", &rows.iter().collect::<Vec<_>>());
    println!("\nnot finished: {}", short.len());
    for s in short {
        println!("  {s}");
    }
}

fn summary(title: &str, rows: &[&BTreeMap<String, String>]) {
    let number = |r: &BTreeMap<String, String>, k: &str| -> Option<f64> { r.get(k)?.parse().ok() };
    let mut worlds: Vec<&str> = rows.iter().map(|r| r["seed"].as_str()).collect();
    worlds.sort_unstable();
    worlds.dedup();
    let brief = rows
        .iter()
        .filter(|r| number(r, "lived_kg").is_none())
        .count();
    println!(
        "\n{title}: {} settlements on {} seeds; {brief} without a figure for flour lived on",
        rows.len(),
        worlds.len()
    );
    if rows.is_empty() {
        return;
    }
    let share_of = |of: &[&BTreeMap<String, String>],
                    what: &str,
                    is: &dyn Fn(&BTreeMap<String, String>) -> bool| {
        let n = of.iter().filter(|r| is(r)).count();
        println!(
            "  {what:66} {n:4}  {:5.1} %",
            100.0 * n as f64 / of.len().max(1) as f64
        );
    };
    let share = |what: &str, is: &dyn Fn(&BTreeMap<String, String>) -> bool| {
        share_of(rows, what, is);
    };
    // Whether a mill pays is known only where the flour they live on is.
    let known: Vec<&BTreeMap<String, String>> = rows
        .iter()
        .filter(|r| number(r, "lived_kg").is_some_and(|kg| kg > 0.0))
        .copied()
        .collect();
    let more = |r: &BTreeMap<String, String>, a: &str, b: &str| {
        number(r, a).zip(number(r, b)).is_some_and(|(a, b)| a > b)
    };
    share("with any site", &|r| r["site"] == "yes");
    share("the engine's siting sees power no water gives", &|r| {
        number(r, "kw_engine").unwrap_or(0.0) > number(r, "kw_low").unwrap_or(0.0) + 0.005
    });
    for (by, name) in [("quern", "saddle quern"), ("rotary", "rotary quern")] {
        for (at, flow) in [("kgh_mean", "mean"), ("kgh_low", "low")] {
            share(&format!("beats a {name} at {flow} flow, own skill"), &|r| {
                more(r, at, &format!("{by}_kgh"))
            });
        }
        share(
            &format!("beats a {name} at low flow, middling skill"),
            &|r| more(r, "kgh_low", &format!("{by}_mid")),
        );
        share(
            &format!("beats a {name} at low flow, and its home can walk there"),
            &|r| more(r, "kgh_low", &format!("{by}_kgh")) && number(r, "home_min").is_some(),
        );
        println!(
            "  against a {name}, of the {} whose flour is known:",
            known.len()
        );
        for (g, dug) in [("", "a level race"), ("g", "the ground's digging")] {
            let pay = format!("pay{g}_{by}");
            let own = format!("own{g}_{by}");
            share_of(&known, &format!("  pays its owner alone, {dug}"), &|r| {
                number(r, &pay) == Some(0.0)
            });
            share_of(
                &known,
                &format!("  pays its owner with neighbours' toll, {dug}"),
                &|r| number(r, &pay).is_some_and(|n| n > 0.0),
            );
            share_of(&known, &format!("  pays no single owner, {dug}"), &|r| {
                number(r, &pay).is_none()
            });
            share_of(&known, &format!("  pays if held in common, {dug}"), &|r| {
                number(r, &own).is_some()
            });
        }
    }
    // The spread of families served in the leanest month, settlements without a site as none.
    let bins = [0.0, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, f64::INFINITY];
    print!("  families served in the leanest month:");
    for w in bins.windows(2) {
        let n = rows
            .iter()
            .map(|r| number(r, "fams_low").unwrap_or(0.0))
            .filter(|f| *f >= w[0] && *f < w[1])
            .count();
        print!("  {}-{}: {n}", w[0], w[1]);
    }
    println!();
    println!(
        "  of those with a site        least     10 %     25 %   middle     75 %     90 %     most"
    );
    for k in [
        "fams_low",
        "fams_year",
        "fams_eaten",
        "kgh_mean",
        "kgh_low",
        "quern_kgh",
        "rotary_kgh",
        "kw_low",
        "head_m",
        "race_m",
        "dig_h",
        "ground_h",
        "cut_m",
        "fill_m",
        "wet_m",
        "race_quern_m",
        "race_rotary_m",
        "far_m",
        "home_min",
        "walk_min",
        "mean_m3s",
        "low_m3s",
        "low_share",
        "need_kg",
        "lived_kg",
        "gain_quern",
        "gain_rotary",
        "payg_quern",
        "payg_rotary",
        "owng_quern",
        "owng_rotary",
    ] {
        let mut v: Vec<f64> = rows
            .iter()
            .filter(|r| r["site"] == "yes")
            .filter_map(|r| number(r, k))
            .collect();
        v.sort_by(f64::total_cmp);
        print!("  {k:14} ({:3})", v.len());
        for at in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
            match v.get((at * v.len().saturating_sub(1) as f64).round() as usize) {
                Some(x) => print!(" {x:8.2}"),
                None => print!("        -"),
            }
        }
        println!();
    }
}
