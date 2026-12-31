//! What a mill is worth where people live (slice B29, steps 3 and 4), read by the rule written
//! beforehand in PROJECT_PLAN §9 (2026-12-30). A world of the mill survey's own kind is lived for
//! two years by household; one grown member of every home is taught the water wheel; every home's
//! answer is read, and none builds. Then the reviews build as they will, for two years more, and
//! it is read what toll came against what was counted on, and whether those who dug went hungry.
//!
//! ```sh
//! mill_worth <seed> <days before> <days after> <budget minutes>   # one world, and its sums
//! mill_worth table <files the runs were written to>...            # the sums of all, and the rule
//! ```
//!
//! Teaching is the observer's doing: worlds left alone may come to the wheel much later or never.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use civ_agents::decide::MIN_TOOL;
use civ_agents::ledger::Channel;
use civ_agents::population::{MillReckoning, MillWeighed, may_eat_reserve};
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, SPEED_MAX, Sim};

const PRESET: &str = "core:worldgen/river_valley";
/// Bands a world is founded with, each of the default size.
const BANDS: usize = 4;
const WHEEL: &str = "core:technique/water_wheel";
/// What a line of sums begins with, for the table.
const SUMS: &str = "SUMS";
/// The answers that name water, digging or custom, and those that want a figure.
const NAMED: [&str; 4] = ["no fall", "little water", "digging", "little custom"];
const WANTING: [&str; 3] = ["too soon", "nothing ground", "no figure"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "table") {
        table(&args[1..]);
        return;
    }
    let number = |i: usize| -> i64 {
        args.get(i)
            .and_then(|a| a.parse().ok())
            .expect("<seed> <days before> <days after> <budget minutes>")
    };
    let budget = Duration::from_secs(60 * number(3).unsigned_abs());
    run(number(0).unsigned_abs(), (number(1), number(2)), budget);
}

/// A mill begun: its owner and settlement, what it was reckoned at, whether its owner farmed then,
/// the day its race was dug, and the days since then with a wheel and without.
struct Begun {
    owner: PermanentId,
    settlement: Option<PermanentId>,
    told: MillReckoning,
    farmed: bool,
    dug: bool,
    turned_days: u32,
    waited_days: u32,
}

/// Members counted day by day, and those of them going hungry.
#[derive(Clone, Copy, Default)]
struct Mouths {
    members: u64,
    hungry: u64,
}

fn run(seed: u64, (before, after): (i64, i64), budget: Duration) {
    let began = Instant::now();
    let mut sim = founded(seed);
    rivers(&sim);
    // Half the time is kept for the years with mills.
    let lived = live(&mut sim, before, began, budget / 2, &mut |_| {});
    println!(
        "seed {seed}: {lived} days of {before} lived in {:.0} s; {} people in {} households",
        began.elapsed().as_secs_f64(),
        sim.people().people.iter().count(),
        sim.people().households.iter().count()
    );

    let homes = taught(&mut sim);
    let (answers, longest_s) = asked(&mut sim, &homes);
    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    let mut add = |name: &str, x: f64| *sums.entry(name.replace(' ', "_")).or_default() += x;
    let places: BTreeSet<PermanentId> = answers.iter().filter_map(|a| a.1).collect();
    let worth: BTreeSet<PermanentId> = answers
        .iter()
        .filter(|a| matches!(a.2, MillWeighed::Begun(_)))
        .filter_map(|a| a.1)
        .collect();
    add("settlements", places.len() as f64);
    add("settlements worth", worth.len() as f64);
    for (_, _, why) in &answers {
        add(&format!("why {}", why.name()), 1.0);
    }

    let flour = good(&sim, "flour");
    let wheel = good(&sim, "water_wheel");
    let toll = |sim: &Sim| sim.people().transfers.get(Channel::Toll, flour);
    let trips = |sim: &Sim| {
        let [detailed, by_household] = &sim.people().mill_trips;
        detailed.and(by_household)
    };
    let (toll_before, trips_before) = (toll(&sim), trips(&sim));
    let mut mills: BTreeMap<PermanentId, Begun> = BTreeMap::new();
    let (mut digging, mut others) = (Mouths::default(), Mouths::default());
    let lived = live(&mut sim, after, began, budget, &mut |sim| {
        mills_today(sim, wheel, &mut mills);
        hungry_today(sim, &mills, &mut digging, &mut others);
    });
    let came = toll(&sim) - toll_before;
    let a_day = |m: &Begun| m.told.toll_kg() / DAYS_PER_YEAR as f64;
    let counted_on: f64 = mills
        .values()
        .map(|m| a_day(m) * f64::from(m.turned_days))
        .sum();
    println!(
        "{lived} days more of {after}, {:.0} s in all; {came:.0} kg of toll came, {counted_on:.0} counted \
         on; {}",
        began.elapsed().as_secs_f64(),
        trips(&sim).since(&trips_before)
    );
    let mut left_fields = 0.0;
    for (id, m) in &mills {
        let lives = sim.people().household(m.owner);
        let left = m.farmed && lives.is_some() && !farms(&sim, m.owner);
        left_fields += f64::from(u8::from(left));
        println!(
            "mill {id} of {}: {}; {}, {} days with a wheel and {} without{}",
            m.owner,
            m.told,
            if m.dug { "dug" } else { "still to dig" },
            m.turned_days,
            m.waited_days,
            if left { "; no longer farms" } else { "" }
        );
    }
    add("mills", mills.len() as f64);
    add("mills dug", mills.values().filter(|m| m.dug).count() as f64);
    add("mills turned", {
        let turned = mills.values().filter(|m| m.turned_days > 0);
        turned.count() as f64
    });
    add("toll counted on", counted_on);
    add("toll came", came);
    add("digging members", digging.members as f64);
    add("digging hungry", digging.hungry as f64);
    add("other members", others.members as f64);
    add("other hungry", others.hungry as f64);
    add("left their fields", left_fields);
    add("longest s", longest_s);
    let all: Vec<String> = sums.iter().map(|(k, x)| format!("{k}={x}")).collect();
    println!("{SUMS} seed={seed} {}", all.join(" "));
}

fn founded(seed: u64) -> Sim {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Mill worth".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 2048,
            band_size: 0,
            neighbours: vec![0; BANDS - 1],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        [7; 16],
    )
    .expect("the world generates");
    if let Some(problem) = sim.founding_problem() {
        println!("founding: {problem}");
    }
    sim.set_speed(SPEED_MAX).expect("the fastest is a speed");
    sim
}

/// How long the rivers' low flow takes to work out: what whoever weighs a mill first stands still for
/// at most, where a world was loaded a moment ago from a save without it. The weighings read later
/// come long after a world's own is done, and say nothing of it. The world is left as it was.
fn rivers(sim: &Sim) {
    let (land, params) = (sim.land(), &sim.rules().land.water);
    let mut water = civ_land::Water::default();
    water.aquifer = land.water.aquifer.clone();
    let c = &land.climatology;
    let from = Instant::now();
    let low = water.low_flow_share(params, c.surplus_mm_per_day, &c.years_surplus_mm);
    println!(
        "the rivers' low flow, {low:.3}, takes {:.1} s to work out, at {} steps a day",
        from.elapsed().as_secs_f64(),
        water.aquifer.substeps
    );
}

/// Lives up to `days` days by household, settlements founded meanwhile too, while less than
/// `budget` has gone since `began`; `each` reads every day's end. How many it lived.
fn live(
    sim: &mut Sim,
    days: i64,
    began: Instant,
    budget: Duration,
    each: &mut dyn FnMut(&Sim),
) -> i64 {
    let mut places = usize::MAX;
    for day in 0..days {
        if began.elapsed() > budget {
            return day;
        }
        if places != sim.land().settlements.len() {
            places = sim.land().settlements.len();
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        sim.advance_minutes(MINUTES_PER_DAY)
            .expect("the world lives on");
        each(sim);
    }
    days
}

fn good(sim: &Sim, id: &str) -> usize {
    let id = format!("core:good/{id}");
    let mut goods = sim.rules().catalog.goods.iter();
    goods.position(|g| g.id == id).expect("a good")
}

/// The homes with a grown member, one of whom now knows the water wheel in each.
fn taught(sim: &mut Sim) -> Vec<PermanentId> {
    let wheel = sim.rules().catalog.technique_index(WHEEL).expect("taught");
    let now = sim.now();
    let grown: Vec<(PermanentId, PermanentId, bool)> = sim
        .people()
        .households
        .iter()
        .filter_map(|(_, x)| {
            let members = || x.members.iter().filter_map(|&m| sim.people().person(m));
            let who = members().find(|p| p.age_years(now) >= 20.0)?;
            Some((x.id, who.id, members().any(|p| p.knows(wheel))))
        })
        .collect();
    for &(_, who, knew) in &grown {
        if !knew {
            sim.introduce_technique(who, WHEEL, false).expect("taught");
        }
    }
    grown.into_iter().map(|(h, _, _)| h).collect()
}

/// A home, its settlement and what it answers.
type Answer = (PermanentId, Option<PermanentId>, MillWeighed);

/// Every one of `homes`' answers were it to weigh a mill now, nothing built; and the longest any
/// took, seconds.
fn asked(sim: &mut Sim, homes: &[PermanentId]) -> (Vec<Answer>, f64) {
    let (mut answers, mut longest_s, mut all_s) = (Vec::new(), 0.0_f64, 0.0);
    for (i, &h) in homes.iter().enumerate() {
        let settlement = sim.people().household(h).and_then(|x| x.settlement);
        let from = Instant::now();
        let why = sim.with_ctx_for_tests(|pop, ctx| pop.weigh_mill_for_tests(ctx, h));
        let took = from.elapsed().as_secs_f64();
        if i == 0 {
            println!("the first weighing, the rivers' low flow known: {took:.3} s");
        }
        longest_s = longest_s.max(took);
        all_s += took;
        let Some(why) = why else {
            continue;
        };
        if why.reckoning().is_some() {
            println!("home {h}: {}: {why}", why.name());
        }
        answers.push((h, settlement, why));
    }
    println!(
        "{} homes weighed a mill in {all_s:.2} s, the longest {longest_s:.3} s",
        answers.len()
    );
    (answers, longest_s)
}

fn farms(sim: &Sim, h: PermanentId) -> bool {
    sim.land().fields.iter().any(|f| f.household == h)
}

/// The mills begun since the day before are taken in, and each one's day counted.
fn mills_today(sim: &Sim, wheel: usize, mills: &mut BTreeMap<PermanentId, Begun>) {
    let land = sim.land();
    for (i, x) in land.installations.iter().enumerate() {
        let Some(owner) = sim.people().household(x.owner) else {
            continue;
        };
        let weighed = sim.people().mill_weighed.get(&x.owner);
        if !mills.contains_key(&x.id)
            && let Some(MillWeighed::Begun(told)) = weighed
        {
            println!("day {}: {} begins a mill", sim.now().day_index(), owner.id);
            mills.insert(
                x.id,
                Begun {
                    owner: owner.id,
                    settlement: owner.settlement,
                    told: *told,
                    farmed: farms(sim, owner.id),
                    dug: false,
                    turned_days: 0,
                    waited_days: 0,
                },
            );
        }
        if let Some(m) = mills.get_mut(&x.id)
            && land.installation_ready(i)
        {
            m.dug = true;
            if owner.stores.get(wheel).is_some_and(|&n| n >= MIN_TOOL) {
                m.turned_days += 1;
            } else {
                m.waited_days += 1;
            }
        }
    }
}

/// The hungry today in homes with a race still to dig, and in the other homes of their settlements.
fn hungry_today(
    sim: &Sim,
    mills: &BTreeMap<PermanentId, Begun>,
    digging: &mut Mouths,
    others: &mut Mouths,
) {
    let begun = || mills.values().filter(|m| !m.dug);
    let dig: BTreeSet<PermanentId> = begun().map(|m| m.owner).collect();
    let places: BTreeSet<PermanentId> = begun().filter_map(|m| m.settlement).collect();
    let (now, params) = (sim.now(), &sim.rules().people);
    for (_, x) in sim.people().households.iter() {
        if !x.settlement.is_some_and(|s| places.contains(&s)) {
            continue;
        }
        let of = if dig.contains(&x.id) {
            &mut *digging
        } else {
            &mut *others
        };
        for p in x.members.iter().filter_map(|&m| sim.people().person(m)) {
            of.members += 1;
            of.hungry += u64::from(may_eat_reserve(p, now, params));
        }
    }
}

/// The sums of every world in `files`, and what the rule says of them.
fn table(files: &[String]) {
    let mut all: BTreeMap<String, f64> = BTreeMap::new();
    let mut worlds = 0;
    for file in files {
        let text = std::fs::read_to_string(file).expect("a run's file");
        for line in text.lines().filter_map(|l| l.strip_prefix(SUMS)) {
            worlds += 1;
            for (name, x) in line.split_whitespace().filter_map(|w| w.split_once('=')) {
                let x: f64 = x.parse().expect("a number");
                let sum = all.entry(name.to_owned()).or_default();
                *sum = if name == "longest_s" {
                    sum.max(x)
                } else {
                    *sum + x
                };
            }
        }
    }
    all.remove("seed");
    println!("{worlds} worlds of {} files", files.len());
    for (name, x) in &all {
        println!("  {}: {x:.3}", name.replace('_', " "));
    }
    let get = |name: &str| all.get(&name.replace(' ', "_")).copied().unwrap_or(0.0);
    let share = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
    let worth = share(get("settlements worth"), get("settlements"));
    let (came, counted_on) = (get("toll came"), get("toll counted on"));
    let why = |names: &[&str]| -> f64 { names.iter().map(|n| get(&format!("why {n}"))).sum() };
    let answers: f64 = all
        .iter()
        .filter(|(name, _)| name.starts_with("why_"))
        .map(|(_, x)| x)
        .sum();
    let refusals = answers - get("why begun");
    let hungrier = share(get("digging hungry"), get("digging members"))
        - share(get("other hungry"), get("other members"));
    println!("worth building in {worth:.3} of settlements (works from 0.02 to 0.333)");
    if counted_on > 0.0 {
        println!(
            "the toll that came is {:.2} of what was counted on (works from 0.5, harm under 0.2)",
            came / counted_on
        );
    } else {
        println!("no toll was counted on in time: nothing said of it");
    }
    println!(
        "of the refusals {:.2} name water, digging or custom and {:.2} want a figure",
        share(why(&NAMED), refusals),
        share(why(&WANTING), refusals)
    );
    println!("hungry, those digging less the others: {hungrier:.3} (harm over 0.1)");
    println!(
        "the longest weighing {:.3} s (harm over 2)",
        get("longest s")
    );
    println!(
        "{} owners no longer farm: to be read one by one",
        get("left their fields")
    );
    let harm =
        (counted_on > 0.0 && came < 0.2 * counted_on) || hungrier > 0.1 || get("longest s") > 2.0;
    let works = (0.02..=1.0 / 3.0).contains(&worth)
        && counted_on > 0.0
        && came >= 0.5 * counted_on
        && 2.0 * why(&NAMED) > refusals;
    println!(
        "by the rule: {}",
        if harm {
            "harm"
        } else if works {
            "it works"
        } else if get("mills") == 0.0 && worth == 0.0 {
            "it does nothing: look into the first reason in the counts"
        } else {
            "unproved"
        }
    );
}
