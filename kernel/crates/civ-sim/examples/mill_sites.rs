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
//! - `far_m` from that home to the wheel in a straight line, `walk_min` from the hearth on foot.
//! - `head_m`, the fall at the wheel; `race_m` and `dig_h`, its headrace and the digging of it;
//!   `race_m3s`, what the headrace carries full.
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
//! - `gain_quern`, `gain_rotary`: other households that would gain by its toll, walk and wait at low
//!   flow, were each quern what they had.
//! - `pay_quern`, `pay_rotary`: neighbours' whole custom its owner needs for the mill to pay over a
//!   ditch's years, at low flow and `lived_kg`: 0 alone, `never` where more than gain or the wheel can
//!   serve; `own_quern`, `own_rotary`: families it would take to pay were it theirs in common.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use civ_agents::Behavior;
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

const FLOW_YEARS: usize = 30;
const YEAR: f64 = DAYS_PER_YEAR as f64;
/// Hours a wheel, its shaft and its stones cost, all told (civ-content's tests/later.rs), where no
/// household here can put its own figure on one.
const WHEEL_H: f64 = 373.0;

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
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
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
    while lived < days && began.elapsed() < budget {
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
    let life_years = rules.people.ditches.life_years;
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
            h.best = pop.mill_site_for_survey(ctx, h.id, f64::INFINITY);
            let speed = speed_at(levels.get(&h.settlement).copied().unwrap_or(0.5));
            for k in 0..2 {
                // A little over, as the flows are kept in single precision.
                let kw = beats_kw(k, speed) * 1.000_01;
                h.over[k] = pop
                    .mill_site_for_survey(ctx, h.id, kw)
                    .filter(|s| low_kw(s) >= beats_kw(k, speed));
            }
        }
    });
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
             lived_kg={} low_share={low:.3} q95_share={q95:.3}",
            here.len(),
            1.0 / hand[0],
            1.0 / hand[1],
            mid[0],
            mid[1],
            told(lived_kg),
        );
        let best = here
            .iter()
            .filter_map(|h| Some((*h, h.best.as_ref()?)))
            .max_by(|a, b| {
                let kw = low_kw(a.1).total_cmp(&low_kw(b.1));
                kw.then(b.1.2.total_cmp(&a.1.2))
            });
        let Some((owner, site)) = best else {
            println!("{line} site=no");
            continue;
        };
        let wheel = site.0;
        let q = f64::from(means[wheel.reach as usize]);
        let kw = [wheel.power_kw(q, max_share), low_kw(site)];
        let by_wheel = kw.map(|kw| hours_a_kg(goods, by_water, speed, kw));
        // The walk, taken from the wheel outward: the engine walks it from the home, which differs
        // by the slope alone.
        let walk = sim.nav().travel_field(
            &sim.map().elevation,
            cell_of(sim.map(), (wheel.at[0] as f32, wheel.at[1] as f32)),
            trip.max_walk_minutes as f32 * 60.0,
            &|c| sim.land().wear.factor(c),
        );
        let minutes = |at| {
            walk.seconds_to(cell_of(sim.map(), at))
                .map(|s| f64::from(s) / 60.0)
        };
        let beating = |k: usize| here.iter().filter(|h| h.over[k].is_some()).count();
        let shortest = |k: usize| {
            here.iter()
                .filter_map(|h| h.over[k].as_ref().map(race_m))
                .reduce(f64::min)
        };
        // Kilograms a day at each day's own flow, against what a family's people need.
        let kg_day = |f: f64| {
            mill_hours / hours_a_kg(goods, by_water, speed, wheel.power_kw(q * f, max_share))
        };
        let need_day = (need_kg / YEAR).max(1e-9);
        let lean = median(years.iter().map(|y| leanest(y, &kg_day)).collect()).unwrap_or(0.0);
        let all: f64 = years.iter().flatten().map(|d| kg_day(d.1)).sum::<f64>();
        let year_kg = all / years.len() as f64;
        let fams_low = lean / need_day;
        line += &format!(
            " site=yes homes_site={} homes_quern_low={} homes_rotary_low={} far_m={:.0} walk_min={} \
             head_m={:.2} race_m={:.0} dig_h={:.0} race_m3s={:.3} mean_m3s={q:.3} low_m3s={:.3} \
             kw_mean={:.3} kw_low={:.3} kgh_mean={:.2} kgh_low={:.2} race_quern_m={} race_rotary_m={} \
             hours={mill_hours} fams_low={fams_low:.2} fams_year={:.2} fams_low_24h={:.2}",
            here.iter().filter(|h| h.best.is_some()).count(),
            beating(0),
            beating(1),
            (wheel.at[0] - f64::from(owner.at.0)).hypot(wheel.at[1] - f64::from(owner.at.1)),
            told(minutes(hearth)),
            wheel.head_m,
            race_m(site),
            site.2,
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
        );
        // Whether a neighbour gains: as `review_mill` weighs grinding for a toll, but at the wheel's
        // pace, and with no more in a trip than its session grinds.
        let unit_h = by_wheel[1] * per;
        let load = (rules.people.household.carry_kg / per_in)
            .min(f64::from(trip.max_minutes) / 60.0 / unit_h);
        let gaining = |k: usize| {
            here.iter()
                .filter(|h| h.id != owner.id)
                .filter_map(|h| minutes(h.at))
                .filter(|m| unit_h + 2.0 * m / 60.0 / load < hand[k] * per * (1.0 - toll))
                .count()
        };
        // Whether the mill pays its owner: `mill_site`'s own weighing (what it saves, less its
        // keeping, over a ditch's years, against the digging and the wheel), at low flow's pace, with
        // the toll's flour worth its grain and what grinding it here takes.
        let eats = lived_kg.unwrap_or(need_kg);
        let wheel_h = median(here.iter().filter_map(|h| h.wheel_h).collect());
        let grain_h = median(here.iter().filter_map(|h| h.grain_h).collect()).unwrap_or(0.0);
        let owes = (site.2 + wheel_h.unwrap_or(WHEEL_H)) / life_years + upkeep_h;
        let can_kg = lean * YEAR;
        let custom_kg = eats / (1.0 - toll);
        line += &format!(
            " wheel_h={:.0}{} grain_h={grain_h:.3}",
            wheel_h.unwrap_or(WHEEL_H),
            if wheel_h.is_some() { "" } else { "?" }
        );
        for (k, by) in ["quern", "rotary"].into_iter().enumerate() {
            let gain = gaining(k);
            let saves = (hand[k] - by_wheel[1]) * eats.min(can_kg);
            let toll_h = custom_kg * toll * (grain_h * per_in / per + by_wheel[1]);
            let room = ((can_kg - eats).max(0.0) / custom_kg.max(1e-9)).floor();
            let wanted = if saves >= owes {
                0.0
            } else {
                ((owes - saves) / toll_h.max(1e-9)).ceil()
            };
            // A wheel slower than its own stones is no mill its owner would use.
            let pays = by_wheel[1] < hand[k] && wanted <= room.min(gain as f64);
            let common = (hand[k] - by_wheel[1]) * eats;
            let own = (common > 0.0).then(|| (owes / common).ceil());
            let own = own.filter(|n| n * eats <= can_kg.max(eats));
            line += &format!(
                " gain_{by}={gain} pay_{by}={} own_{by}={}",
                if pays {
                    format!("{wanted:.0}")
                } else {
                    "never".to_owned()
                },
                told(own)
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
    let share = |what: &str, is: &dyn Fn(&BTreeMap<String, String>) -> bool| {
        let n = rows.iter().filter(|r| is(r)).count();
        println!(
            "  {what:60} {n:4}  {:5.1} %",
            100.0 * n as f64 / rows.len() as f64
        );
    };
    let more = |r: &BTreeMap<String, String>, a: &str, b: &str| {
        number(r, a).zip(number(r, b)).is_some_and(|(a, b)| a > b)
    };
    share("with any site", &|r| r["site"] == "yes");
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
        share(&format!("pays its owner alone, against a {name}"), &|r| {
            number(r, &format!("pay_{by}")) == Some(0.0)
        });
        share(
            &format!("pays with neighbours' toll, against a {name}"),
            &|r| number(r, &format!("pay_{by}")).is_some_and(|n| n > 0.0),
        );
        share(&format!("pays no single owner, against a {name}"), &|r| {
            r.get(&format!("pay_{by}")).is_none_or(|p| p == "never")
        });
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
        "kgh_mean",
        "kgh_low",
        "quern_kgh",
        "rotary_kgh",
        "kw_low",
        "head_m",
        "race_m",
        "dig_h",
        "race_quern_m",
        "race_rotary_m",
        "far_m",
        "mean_m3s",
        "low_m3s",
        "low_share",
        "need_kg",
        "lived_kg",
        "own_quern",
        "own_rotary",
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
