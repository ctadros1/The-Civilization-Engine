//! What a payment weighs, and what is not sold because of it, read by the rule written beforehand
//! in PROJECT_PLAN §9 (2026-12-30, "A payment is carried, not refused"). One world is lived by
//! household for some months, its grown people taught to weave at the start or not; then it is said
//! which rows of offers were refused for their weight, what each family has of grain beyond its
//! keep, what each weaver wants of it, how many families had a chance to buy a garment, how many
//! were sold and for how many kilograms, how many stand unsold, and how the people ate, died and
//! worked their fields.
//!
//! ```sh
//! payment_weighs <seed> <people> <months> taught|some|untaught <budget minutes>   # one world
//! payment_weighs table <files with one side's worlds>... -- <the other side's>...   # the rule
//! ```
//!
//! The readings are asked at a month's end and stand apart from the world: two builds that live
//! alike print alike. Teaching is the observer's doing: every grown person (`taught`, the rule's
//! worlds), or those of one family in three (`some`, a reading the rule does not ask for), so that
//! there are families who cannot make a garment themselves.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use civ_agents::history::Cause;
use civ_agents::market::Offer;
use civ_agents::params::Behavior;
use civ_agents::person::{Flow, Household};
use civ_agents::population::{Chances, FamilyMeans};
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, SPEED_MAX, Sim};

const GRAIN: &str = "core:good/grain";
const GARMENT: &str = "later:good/garment";
const WEAVING: &str = "later:technique/weaving";
/// What weaving takes knowing.
const CRAFTS: [&str; 3] = [
    "later:technique/cordage",
    "later:technique/hand_spinning",
    WEAVING,
];
/// What a line of sums begins with, for the table.
const SUMS: &str = "SUMS";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "table") {
        let mut sides = args[1..].split(|a| a == "--");
        let without = worlds_in(sides.next().unwrap_or_default());
        let with = worlds_in(sides.next().unwrap_or_default());
        table(&without, &with);
        return;
    }
    let usage = "<seed> <people> <months> taught|some|untaught <budget minutes>";
    let number = |i: usize| -> u64 { args.get(i).and_then(|a| a.parse().ok()).expect(usage) };
    let taught = match args.get(3).map(String::as_str) {
        Some("taught") => 1,
        Some("some") => 3,
        Some("untaught") => 0,
        _ => panic!("{usage}"),
    };
    let people = u32::try_from(number(1)).expect(usage);
    run(
        number(0),
        people,
        number(2),
        taught,
        Duration::from_secs(60 * number(4)),
    );
}

fn founded(seed: u64, people: u32) -> Sim {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    // As the reading of the wants founds its village (`wants::three_years`).
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Wants".to_owned(),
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
    sim.advance_minutes(MINUTES_PER_DAY)
        .expect("the world lives on");
    sim
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.good_index(id).expect("a good")
}

/// Whether every settlement was told to live by household; asked again as places are founded.
fn by_household(sim: &mut Sim, places: &mut usize) {
    if *places != sim.land().settlements.len() {
        *places = sim.land().settlements.len();
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
}

fn run(seed: u64, people: u32, months: u64, one_in: usize, budget: Duration) {
    let began = Instant::now();
    let mut sim = founded(seed, people);
    if one_in > 0 {
        let now = sim.now();
        let mut homes: Vec<PermanentId> = {
            let homes = sim.people().households.iter().map(|(_, h)| h);
            homes
                .filter(|h| !h.members.is_empty())
                .map(|h| h.id)
                .collect()
        };
        homes.sort_unstable();
        let homes: Vec<PermanentId> = homes.into_iter().step_by(one_in).collect();
        let grown = sim.people().people.iter().map(|(_, p)| p);
        let who: Vec<PermanentId> = grown
            .filter(|p| p.age_years(now) >= 15.0 && homes.contains(&p.household))
            .map(|p| p.id)
            .collect();
        for p in who {
            for t in CRAFTS {
                sim.introduce_technique(p, t, false).expect("taught");
            }
        }
    }
    let (grain, garment) = (good(&sim, GRAIN), good(&sim, GARMENT));
    let weaving = sim
        .rules()
        .catalog
        .technique_index(WEAVING)
        .expect("a craft");
    let mut chances = Chances::default();
    let (mut hungry, mut field_h, mut lived) = (0.0, 0.0, 0);
    let mut places = usize::MAX;
    for month in 1..=months {
        for _ in 0..MONTH_DAYS {
            by_household(&mut sim, &mut places);
            sim.advance_minutes(MINUTES_PER_DAY)
                .expect("the world lives on");
        }
        lived = month;
        let now_chances = sim.with_ctx_for_tests(|pop, ctx| pop.chances_of(ctx, garment));
        chances.add(now_chances);
        let (share, hours) = how_they_live(&sim);
        hungry += share;
        field_h += hours;
        let sold = sim.people().terms_weighed.sold_of(garment);
        println!(
            "month {month}: hungry share {share:.3}, field hours a head {hours:.1}; wanting a \
             garment {}, one to be had {}, could pay {}, worth it {}; sold so far {:.1} for {:.0} \
             kg; {:.1} beyond their keep",
            now_chances.wanting,
            now_chances.offered,
            now_chances.payable,
            now_chances.worth_it,
            sold.units,
            sold.paid_kg,
            spare(&means(&mut sim, garment, None)),
        );
        asked_for(&mut sim, garment);
        if began.elapsed() > budget {
            println!("no time left after {month} months of {months}");
            break;
        }
    }

    println!("grain beyond the keep, and what each family wants of it (0 to 1):");
    let families = means(&mut sim, grain, Some(weaving));
    for f in &families {
        println!(
            "  family {}: {:.1} kg to spare, wants {:.2}{}",
            f.household,
            f.spare,
            f.want,
            if f.knows { ", weaves" } else { "" }
        );
    }
    println!("what reviews posted, refused and sold:");
    for line in sim.people().terms_weighed.lines(&sim.rules().catalog.goods) {
        println!("  {line}");
    }

    let unsold = spare(&means(&mut sim, garment, None));
    let counted = &sim.people().terms_weighed;
    let sold = counted.sold_of(garment);
    let of_garment = |g: &(u16, u16)| usize::from(g.0) == garment;
    let pop = sim.people();
    let died = |hunger: bool| {
        let of = pop.records.values().filter_map(|r| r.died);
        of.filter(|(_, why)| !hunger || *why == Cause::Starvation)
            .count() as f64
    };
    let made: f64 = pop
        .households
        .iter()
        .map(|(_, h)| h.flows.get(Flow::Made, garment))
        .sum::<f64>()
        + pop.flows_gone.get(Flow::Made, garment);
    let refused: u64 = counted
        .refused
        .iter()
        .filter(|x| of_garment(x.0))
        .map(|x| x.1)
        .sum();
    let weavers = families.iter().filter(|f| f.knows);
    let accept = sim.rules().people.market.accept_want;
    let sums = [
        ("months", lived as f64),
        ("people", pop.people.iter().count() as f64),
        ("deaths", died(false)),
        ("deaths_of_hunger", died(true)),
        ("hungry_share", hungry / lived.max(1) as f64),
        ("field_hours", field_h / lived.max(1) as f64),
        ("wanting", f64::from(chances.wanting)),
        ("offered", f64::from(chances.offered)),
        ("payable", f64::from(chances.payable)),
        ("chances", f64::from(chances.worth_it)),
        ("garments_made", made),
        ("garments_sold", sold.units),
        ("garments_unsold", unsold),
        ("paid_kg", sold.paid_kg),
        ("garment_rows_refused", refused as f64),
        ("rows_refused", pop.terms_weighed.refused_rows() as f64),
        ("spare_grain_kg", spare(&families)),
        ("weavers", weavers.clone().count() as f64),
        (
            "weavers_taking_grain",
            weavers.filter(|f| f.want >= accept).count() as f64,
        ),
    ];
    let words: Vec<String> = sums.iter().map(|(n, x)| format!("{n}={x:.4}")).collect();
    println!(
        "{SUMS} seed={seed} taught={} {}",
        u8::from(one_in == 1),
        words.join(" ")
    );
    println!("{:.0} s in all", began.elapsed().as_secs_f64());
}

/// Days of a month, near enough for a reading.
const MONTH_DAYS: u32 = 30;

fn means(sim: &mut Sim, g: usize, technique: Option<usize>) -> Vec<FamilyMeans> {
    sim.with_ctx_for_tests(|pop, ctx| pop.means_of_families(ctx, g, technique))
}

/// What a garment is put up for, and what every family would ask for one.
fn asked_for(sim: &mut Sim, garment: usize) {
    let market = &sim.rules().people.market;
    let first = sim.land().settlements.first().map(|s| s.id);
    let money = sim.people().money_of(first, market);
    let names: Vec<String> = {
        let goods = &sim.rules().catalog.goods;
        let short = |id: &str| id.rsplit('/').next().unwrap_or(id).to_owned();
        goods.iter().map(|g| short(&g.id)).collect()
    };
    let of_one = |rows: &[Offer]| -> Vec<String> {
        rows.iter()
            .filter(|o| usize::from(o.good) == garment)
            .map(|o| format!("{:.2} {}", o.price, names[usize::from(o.payment)]))
            .collect()
    };
    let pop = sim.people();
    let homes = pop.households.iter().map(|(_, h)| h.offers.as_slice());
    let shops = pop.firms.iter().map(|f| f.offers.as_slice());
    let posted: Vec<String> = homes
        .chain(shops)
        .map(of_one)
        .filter(|rows| !rows.is_empty())
        .map(|rows| rows.join(", "))
        .collect();
    println!("  put up by {}: [{}]", posted.len(), posted.join("] ["));
    let living = pop.households.iter().map(|(_, h)| h);
    let ids: Vec<PermanentId> = living
        .filter(|h| h.settlement.is_some() && !h.members.is_empty())
        .map(|h| h.id)
        .collect();
    let edible: Vec<bool> = {
        let goods = &sim.rules().catalog.goods;
        goods.iter().map(|g| g.kcal_per_kg > 0.0).collect()
    };
    // By payment good: the families that ask for it, the least and the most of it they ask, and
    // how many of them would then hold more than twice what they keep, but for the settlement's
    // money and food.
    let mut asked: BTreeMap<usize, (u32, f64, f64, u32)> = BTreeMap::new();
    let (mut none, mut food) = (0, 0);
    sim.with_ctx_for_tests(|pop, ctx| {
        for &id in &ids {
            let rows = pop.terms_for_tests(ctx, id, &[(garment, 1.0)]);
            none += u32::from(rows.is_empty());
            food += u32::from(rows.iter().any(|o| edible[usize::from(o.payment)]));
            let keep = pop.keep_for_tests(ctx, id);
            for o in &rows {
                let (p, n) = (usize::from(o.payment), f64::from(o.price));
                let held = pop.household(id).map_or(0.0, |h| h.stores[p]);
                let x = asked.entry(p).or_insert((0, f64::INFINITY, 0.0, 0));
                *x = (x.0 + 1, x.1.min(n), x.2.max(n), x.3);
                x.3 += u32::from(!edible[p] && money != Some(p) && held + n > 2.0 * keep[p] + 1e-6);
            }
        }
    });
    let words: Vec<String> = asked
        .iter()
        .map(|(&p, (n, low, high, past))| {
            format!(
                "{} {n}: {low:.2} to {high:.2}, {past} past twice the keep",
                names[p]
            )
        })
        .collect();
    println!(
        "  would ask, of {} families ({none} no terms, {food} some food; the money here is {}): {}",
        ids.len(),
        money.map_or("none", |g| names[g].as_str()),
        words.join("; ")
    );
}

fn spare(families: &[FamilyMeans]) -> f64 {
    families.iter().map(|f| f.spare).sum()
}

/// The share of its time a household went hungry, and the hours of field work a head, over the
/// season it is in and the one before, a mean over the households and over the people.
fn how_they_live(sim: &Sim) -> (f64, f64) {
    let day = sim.now().day_index();
    let homes: Vec<&Household> = sim.people().households.iter().map(|(_, h)| h).collect();
    let field: Vec<u16> = sim
        .rules()
        .catalog
        .activities
        .iter()
        .enumerate()
        .filter(|(_, a)| a.behavior == Behavior::Farm)
        .map(|(i, _)| i as u16)
        .collect();
    let hungry: f64 = homes.iter().map(|h| h.tallies.hungry(day)).sum();
    let hours: f64 = homes
        .iter()
        .flat_map(|h| field.iter().map(move |&a| h.tallies.hours_at(day, a)))
        .sum();
    let heads: usize = homes.iter().map(|h| h.members.len()).sum();
    (
        hungry / homes.len().max(1) as f64,
        hours / heads.max(1) as f64,
    )
}

/// The sums of a world, by name.
type World = BTreeMap<String, f64>;

/// The taught worlds in `files`, by seed.
fn worlds_in(files: &[String]) -> BTreeMap<u64, World> {
    let mut out = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(file).expect("a run's file");
        for line in text.lines().filter_map(|l| l.strip_prefix(SUMS)) {
            let world: World = line
                .split_whitespace()
                .filter_map(|w| w.split_once('='))
                .map(|(n, x)| (n.to_owned(), x.parse().expect("a number")))
                .collect();
            if world.get("taught") == Some(&1.0) {
                out.insert(world["seed"] as u64, world);
            }
        }
    }
    out
}

/// The two sides beside each other, and what the rule says of them.
fn table(without: &BTreeMap<u64, World>, with: &BTreeMap<u64, World>) {
    let get = |w: &World, name: &str| w.get(name).copied().unwrap_or(0.0);
    for (seed, a) in with {
        let Some(b) = without.get(seed) else {
            println!("seed {seed}: no world without to set beside it");
            continue;
        };
        println!("seed {seed}: without, with");
        for name in a.keys().filter(|n| *n != "seed" && *n != "taught") {
            println!("  {name}: {:.3}, {:.3}", get(b, name), get(a, name));
        }
    }
    let pairs: Vec<(&World, &World)> = with
        .iter()
        .filter_map(|(seed, a)| Some((without.get(seed)?, a)))
        .collect();
    if pairs.len() < 3 {
        println!(
            "by the rule: nothing is said of {} pairs, it asks for three",
            pairs.len()
        );
        return;
    }
    // Beyond the spread between seeds: past the highest and lowest of the worlds without, by any
    // world with.
    let mut beyond = Vec::new();
    for (name, only_more) in [
        ("hungry_share", true),
        ("deaths", true),
        ("deaths_of_hunger", true),
        ("field_hours", false),
    ] {
        let before = || pairs.iter().map(|p| get(p.0, name));
        let (low, high) = (
            before().fold(f64::INFINITY, f64::min),
            before().fold(f64::NEG_INFINITY, f64::max),
        );
        let out = pairs.iter().map(|p| get(p.1, name));
        let out = out.filter(|&x| x > high || (!only_more && x < low)).count();
        println!("{name}: {out} worlds with are beyond the {low:.3} to {high:.3} of those without");
        if out > 0 {
            beyond.push(name);
        }
    }
    let chances = pairs.iter().filter(|p| get(p.1, "chances") >= 1.0).count();
    let sold = pairs
        .iter()
        .filter(|p| get(p.1, "garments_sold") > 0.0)
        .count();
    println!(
        "chances occur in {chances} of {}, garments are sold in {sold}",
        pairs.len()
    );
    let harmful = beyond.iter().any(|n| *n != "field_hours");
    println!(
        "by the rule: {}",
        if harmful {
            "HARMFUL: hunger or deaths beyond the spread. Hold it."
        } else if chances < 2 {
            "NOT THE BAR: chances hardly occur. Read spare grain and what sellers want."
        } else if sold == 0 {
            "FAULT: chances occur and nothing is sold."
        } else if sold >= 2 && beyond.is_empty() {
            "WORKED."
        } else {
            "between the lines of the rule: unproved, to be read by hand"
        }
    );
}
