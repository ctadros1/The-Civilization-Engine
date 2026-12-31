//! What beasts do to a founding (slice B20d): one world lived three ways, by household. As the
//! default start sets it down (`plain`); by `core:start/herds` (`herds`), whose families drive a
//! few beasts in and carry that much less other food; and by that start with the food it cut given
//! back (`uncut`), which keeps what the beasts do apart from what the cut does. Told each year:
//! people, deaths and those of hunger, how much of life was hunger, and what the herds ate, gave
//! and asked. The rule it is read by was written before any run: `PROJECT_PLAN.md` section 7,
//! "Beasts for families".
//!
//! `cargo run --release -p civ-sim --example herds -- SEED ARM [years] [people]`, and then
//! `... --example herds -- table FILE...` over the outputs of the seeds, which reads each line of
//! the rule.

use std::collections::BTreeMap;
use std::path::Path;

use civ_agents::person::Flow;
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, Sim};

const START: &str = "core:start/herds";
const ARMS: [&str; 3] = ["plain", "herds", "uncut"];

/// The figures of a year, by the names the outputs carry.
type Figures = BTreeMap<String, f64>;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "table") {
        table(&args[1..]);
        return;
    }
    let number = |i: usize, or: u64| {
        args.get(i)
            .map_or(or, |a| a.parse().expect("a whole number"))
    };
    let seed = number(0, 1);
    let arm = args.get(1).map_or("herds", String::as_str);
    assert!(ARMS.contains(&arm), "one of {ARMS:?}");
    let (years, people) = (number(2, 5), number(3, 60) as u32);

    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let found = |start: &str| village(&content, seed, people, start);
    let mut sim = found(if arm == "plain" { "" } else { START });
    if arm == "uncut" {
        give_back(&mut sim, &found(""));
    }
    for year in 1..=years {
        // Places founded in a year are lived by household from the next.
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
        let before = totals(&sim);
        let from = sim.now();
        sim.advance_minutes(DAYS_PER_YEAR * MINUTES_PER_DAY)
            .expect("advances");
        let mut told = totals(&sim);
        for (name, was) in before {
            *told.entry(name).or_default() -= was;
        }
        let deaths: Vec<String> = sim
            .people()
            .records
            .values()
            .filter_map(|r| r.died)
            .filter(|(at, _)| *at > from)
            .map(|(_, cause)| {
                // The kind of death alone, without what it names.
                let said = format!("{cause:?}");
                said.split(|c: char| !c.is_alphanumeric())
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        told.insert("deaths".to_owned(), deaths.len() as f64);
        for cause in deaths {
            *told.entry(format!("deaths:{cause}")).or_default() += 1.0;
        }
        told.extend(standing(&sim));
        for (name, value) in told {
            println!("figure {seed} {arm} {year} {name} {value:.4}");
        }
    }
}

fn village(content: &civ_content::ContentRegistry, seed: u64, people: u32, start: &str) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Herds".to_owned(),
            seed,
            preset_id: content.default_preset().id.clone(),
            size_cells: 1024,
            band_size: people,
            neighbours: vec![people],
            neighbours_known: true,
            start_id: start.to_owned(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates")
}

/// The founders of `sim` hold the food the same founders without beasts hold.
fn give_back(sim: &mut Sim, plain: &Sim) {
    let food = sim.rules().people.band.provisions_good;
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if let Some(y) = plain.people().household(x.id) {
            x.stores[food] = y.stores[food];
        }
    }
}

/// What has been counted since the world was founded.
fn totals(sim: &Sim) -> Figures {
    let (pop, goods) = (sim.people(), &sim.rules().catalog.goods);
    let flows = pop.flows();
    let n = &pop.beasts;
    let mut out: Figures = [
        ("herd_weeks", n.weeks as f64),
        ("herd_weeks_short", n.short as f64),
        ("herd_weeks_wasting", n.wasting as f64),
        ("herd_weeks_crowded", n.crowded as f64),
        ("feed_asked_kg", n.asked_kg),
        ("grass_kg", n.grass_kg),
        ("straw_kg", n.straw_kg),
        ("born", n.born),
        ("died", n.died),
        ("killed_for_food", n.killed_for_food),
        ("killed_unfed", n.killed_unfed),
        ("killed_for_winter", n.killed_for_winter),
        ("dung_n_kg", n.dung_n_kg),
        ("care_asked_h", n.care_asked_h),
    ]
    .into_iter()
    .map(|(name, v)| (name.to_owned(), v))
    .collect();
    let mut all = 0.0;
    for (g, d) in goods.iter().enumerate() {
        let kcal = flows.get(Flow::Eaten, g) * d.kcal_per_kg;
        all += kcal;
        if ["core:good/milk", "core:good/meat", "core:good/dried_meat"].contains(&d.id.as_str()) {
            let name = d.id.trim_start_matches("core:good/");
            out.insert(format!("eaten_{name}_kg"), flows.get(Flow::Eaten, g));
            out.insert(format!("lost_{name}_kg"), flows.get(Flow::Spoiled, g));
        }
        if d.beast.is_some() {
            out.insert(
                format!("brought_{}", d.id.trim_start_matches("core:good/")),
                flows.get(Flow::Brought, g),
            );
        }
    }
    out.insert("eaten_kcal".to_owned(), all);
    out
}

/// What stands at the year's end.
fn standing(sim: &Sim) -> Figures {
    let (pop, catalog) = (sim.people(), &sim.rules().catalog);
    let day = sim.now().day_index();
    let mut out = Figures::new();
    out.insert("people".to_owned(), pop.people.len() as f64);
    let homes: Vec<_> = pop
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| !x.members.is_empty())
        .collect();
    let hungry: f64 = homes.iter().map(|x| x.tallies.hungry(day)).sum();
    out.insert("hungry".to_owned(), hungry / homes.len().max(1) as f64);
    // The hours of the two seasons the tallies hold, a week of them a person.
    let (mut weeks, mut care, mut work, mut keepers) = (0.0, 0.0, 0.0, 0.0);
    for x in &homes {
        let has = x
            .stores
            .iter()
            .zip(&catalog.goods)
            .any(|(n, d)| *n > 0.0 && d.beast.is_some());
        if has {
            keepers += 1.0;
            weeks += x.tallies.days(day) as f64 / 7.0;
            care += pop.herd_hours(catalog, x, day);
            work += x.tallies.hours(day);
        }
    }
    out.insert("households".to_owned(), homes.len() as f64);
    out.insert("keepers".to_owned(), keepers);
    out.insert("care_h_week".to_owned(), care / f64::max(weeks, 1.0));
    out.insert("care_share_of_work".to_owned(), care / f64::max(work, 1.0));
    for (g, heads) in pop.beasts_held(catalog) {
        let name = catalog.goods[g].id.trim_start_matches("core:good/");
        out.insert(format!("heads_{name}"), heads);
    }
    out
}

/// Reads the rule over the outputs in `files`, seed by seed and over them all.
fn table(files: &[String]) {
    // By seed, arm and figure: its value in each year.
    let mut read: BTreeMap<(u64, String, String), BTreeMap<u64, f64>> = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let ["figure", seed, arm, year, name, value] = w[..] else {
                continue;
            };
            let (Ok(seed), Ok(year), Ok(value)) = (seed.parse(), year.parse(), value.parse())
            else {
                continue;
            };
            read.entry((seed, arm.to_owned(), name.to_owned()))
                .or_default()
                .insert(year, value);
        }
    }
    // Only seeds lived all three ways to the same year count.
    let years = |seed: u64, arm: &str| {
        read.get(&(seed, arm.to_owned(), "people".to_owned()))
            .and_then(|y| y.keys().max().copied())
    };
    let mut seeds: Vec<u64> = read.keys().map(|k| k.0).collect();
    seeds.dedup();
    seeds.retain(|&s| {
        let whole =
            years(s, "plain").is_some() && ARMS.iter().all(|a| years(s, a) == years(s, "plain"));
        if !whole {
            println!("seed {s} left out: not lived all three ways to one year");
        }
        whole
    });
    let of = |seed: u64, arm: &str, name: &str| {
        read.get(&(seed, arm.to_owned(), name.to_owned()))
            .cloned()
            .unwrap_or_default()
    };
    let sum = |seed: u64, arm: &str, name: &str| of(seed, arm, name).values().sum::<f64>();
    let last = |seed: u64, arm: &str, name: &str| {
        let end = years(seed, arm).unwrap_or(0);
        of(seed, arm, name).get(&end).copied().unwrap_or(0.0)
    };
    let mean = |seed: u64, arm: &str, name: &str| {
        let all = of(seed, arm, name);
        all.values().sum::<f64>() / all.len().max(1) as f64
    };
    println!("each figure: plain | herds | uncut");
    for &s in &seeds {
        println!("seed {s}, {} years", years(s, "plain").unwrap_or(0));
        let row = |name: &str, f: &dyn Fn(&str) -> f64| {
            let v = ARMS.map(|a| format!("{:.3}", f(a)));
            println!("  {name:<28} {}", v.join(" | "));
        };
        for name in [
            "people",
            "households",
            "keepers",
            "heads_sheep_and_goats",
            "heads_cattle",
        ] {
            row(name, &|a| last(s, a, name));
        }
        for name in ["hungry", "care_h_week", "care_share_of_work"] {
            row(name, &|a| mean(s, a, name));
        }
        let mut summed: Vec<&str> = read
            .keys()
            .filter(|k| k.0 == s && k.2.starts_with("deaths"))
            .map(|k| k.2.as_str())
            .collect();
        summed.sort_unstable();
        summed.dedup();
        summed.extend([
            "eaten_kcal",
            "eaten_milk_kg",
            "eaten_meat_kg",
            "eaten_dried_meat_kg",
            "lost_milk_kg",
            "lost_meat_kg",
            "grass_kg",
            "straw_kg",
            "feed_asked_kg",
            "born",
            "died",
            "killed_for_food",
            "killed_unfed",
            "killed_for_winter",
            "herd_weeks",
            "herd_weeks_short",
            "herd_weeks_wasting",
            "herd_weeks_crowded",
            "dung_n_kg",
        ]);
        for name in summed {
            row(name, &|a| sum(s, a, name));
        }
    }
    if seeds.is_empty() {
        println!("RULE UNREAD: no seed lived all three ways");
        return;
    }
    let all = |arm: &str, name: &str| seeds.iter().map(|&s| sum(s, arm, name)).sum::<f64>();
    let say = |line: &str, verdict: &str, why: String| println!("RULE {line}: {verdict}. {why}");
    // 1. Faults: beasts where none were brought, or a herd that ate more than it asked.
    let stray = all("plain", "herd_weeks");
    let over = ["herds", "uncut"]
        .iter()
        .any(|a| all(a, "grass_kg") + all(a, "straw_kg") > all(a, "feed_asked_kg") + 1.0);
    say(
        "1, no fault",
        if stray > 0.0 || over {
            "FAULT"
        } else {
            "HOLDS"
        },
        format!("{stray} weeks of herds in plain worlds; ate more than asked: {over}"),
    );
    // 2. Herds last: some family still keeps beasts at the end, in two seeds of three.
    let lasting = seeds
        .iter()
        .filter(|&&s| last(s, "herds", "keepers") > 0.0)
        .count();
    say(
        "2, herds last",
        if 3 * lasting >= 2 * seeds.len() {
            "HOLDS"
        } else {
            "FAILS"
        },
        format!(
            "{lasting} of {} seeds have a keeper at the end",
            seeds.len()
        ),
    );
    // 3. Hunger and deaths, herds against plain.
    let hunger =
        |arm: &str| seeds.iter().map(|&s| mean(s, arm, "hungry")).sum::<f64>() / seeds.len() as f64;
    let (dead, was) = (all("herds", "deaths"), all("plain", "deaths"));
    let verdict = if was + dead < 30.0 {
        "UNREAD"
    } else if dead > 1.25 * was || hunger("herds") > hunger("plain") + 0.05 {
        "FAILS"
    } else {
        "HOLDS"
    };
    say(
        "3, no worse off",
        verdict,
        format!(
            "deaths {was} plain, {dead} herds, {} uncut; hungry {:.3}, {:.3}, {:.3}",
            all("uncut", "deaths"),
            hunger("plain"),
            hunger("herds"),
            hunger("uncut")
        ),
    );
    // 4. Milk and meat eaten: some, and not a people of herders.
    let share = |arm: &str| {
        let kcal = 650.0 * all(arm, "eaten_milk_kg")
            + 1_500.0 * (all(arm, "eaten_meat_kg") - all("plain", "eaten_meat_kg")).max(0.0);
        kcal / all(arm, "eaten_kcal").max(1.0)
    };
    let s = share("herds");
    say(
        "4, a part of what is eaten",
        if s <= 0.0 || s > 0.5 {
            "FAILS"
        } else {
            "HOLDS"
        },
        format!(
            "milk, and meat beyond the plain worlds', {:.1} % of what is eaten",
            100.0 * s
        ),
    );
    // 5. Hours: a keeper's care is under a quarter of its work.
    let care = seeds
        .iter()
        .map(|&s| mean(s, "herds", "care_share_of_work"))
        .sum::<f64>()
        / seeds.len() as f64;
    say(
        "5, hours of care",
        if care <= 0.0 || care > 0.25 {
            "FAILS"
        } else {
            "HOLDS"
        },
        format!(
            "{:.1} % of the hours of those who keep beasts",
            100.0 * care
        ),
    );
    // 6. The grazing limit: told, whichever way it falls.
    let weeks = all("herds", "herd_weeks").max(1.0);
    say(
        "6, the grazing limit",
        if all("herds", "herd_weeks_crowded") > 0.0 {
            "REACHED"
        } else {
            "NOT REACHED"
        },
        format!(
            "{:.1} % of the herds' weeks on ground that gave less than the season would",
            100.0 * all("herds", "herd_weeks_crowded") / weeks
        ),
    );
}
