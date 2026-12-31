//! Why the mill town starves (slice B10), read by what was written beforehand in PROJECT_PLAN §9
//! (2026-12-31): the same three bands lived with the town's parts taken one at a time, the content
//! changed in memory only, a season in detail and then by household, and told month by month: food
//! in store by kind, made, eaten, spoiled and sown, hours by work, ground sown, and who starved
//! beside whom.
//!
//! ```sh
//! mill_hunger <seed>
//!     <plain|known|mill|grain|town>[+room][+homes][+hands][+grain<days>][+half<days>] <days>
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

use civ_agents::history::Cause;
use civ_agents::ledger::Channel;
use civ_agents::person::{Flow, Flows};
use civ_agents::population::{may_eat_reserve, stores_now};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_land::{FieldStage, FieldTask};
use civ_sim::{DEFAULT_MAP_SIZE, NewWorld, SPEED_MAX, Sim};

const START: &str = "later:start/mill_town";
const SEASON: i64 = DAYS_PER_YEAR / 4;
const MONTH: i64 = 30;
/// Food, and what food is made of.
const FOODS: [&str; 6] = [
    "provisions",
    "grain",
    "seed_grain",
    "flour",
    "bread",
    "groats",
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "<seed> <plain|known|mill|grain|town>[+room][+hands] <days>";
    let seed: u64 = args.first().and_then(|a| a.parse().ok()).expect(usage);
    let arm = args.get(1).expect(usage);
    let days: i64 = args.get(2).and_then(|a| a.parse().ok()).expect(usage);
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")));
    let mut content = civ_content::load(&root.expect("content/ is above the crate"))
        .registry
        .expect("the content loads");
    let start = set(&mut content, arm);
    live(seed, arm, days, &content, start);
}

/// Makes of `content` what arm `arm` asks for; the id of the start its world is made with.
fn set(content: &mut ContentRegistry, arm: &str) -> &'static str {
    let mut parts = arm.split('+');
    let kind = parts.next().unwrap_or_default();
    let start = content.starts.iter_mut().find(|s| s.id == START);
    let e = start.and_then(|s| s.equipped.as_mut()).expect("the town");
    let (mill, grain) = match kind {
        "plain" | "known" => (false, false),
        "mill" => (true, false),
        "grain" => (false, true),
        "town" => (true, true),
        _ => panic!("no such arm: {kind}"),
    };
    if !mill {
        e.machines.clear();
    }
    if !grain {
        e.stores.clear();
        e.provisions_days = None;
    }
    for switch in parts {
        match switch {
            "room" => content.people.params.farm.grain_target_days = 1e12,
            // Grain is what founders bring to live on, in place of provisions and all 545 days of
            // it: never means for a home, as provisions are none.
            "homes" => {
                let goods = &content.catalog.goods;
                let grain = goods.iter().position(|g| g.id == "core:good/grain");
                content.people.params.band.provisions_good = grain.expect("grain");
                let start = content.starts.iter_mut().find(|s| s.id == START);
                let e = start.and_then(|s| s.equipped.as_mut()).expect("the town");
                e.stores.clear();
                e.provisions_days = None;
            }
            "hands" => {
                for r in &mut content.catalog.recipes {
                    let name = r.id.trim_start_matches("core:recipe/");
                    if ["grind_grain", "pound_grain", "bake_bread"].contains(&name) {
                        r.unit_h *= 0.01;
                        r.session_h *= 0.01;
                    }
                }
            }
            // So many days of grain in the store it brings, or a harvest worth half at so many.
            _ => match (switch.strip_prefix("grain"), switch.strip_prefix("half")) {
                (Some(n), _) => {
                    let start = content.starts.iter_mut().find(|s| s.id == START);
                    let e = start.and_then(|s| s.equipped.as_mut()).expect("the town");
                    e.stores[0].1 = n.parse().expect("days of grain");
                }
                (_, Some(n)) => {
                    content.people.params.farm.grain_target_days = n.parse().expect("days");
                }
                _ => panic!("no such switch: {switch}"),
            },
        }
    }
    if kind == "plain" { "" } else { START }
}

/// What is counted from the world's beginning, for months to be the difference of.
#[derive(Clone, Default)]
struct Sums {
    flows: Flows,
    /// Hours by activity.
    hours: BTreeMap<u16, f64>,
    field_h: [f64; 7],
    member_days: f64,
    hungry: f64,
    starved: usize,
    dead: usize,
    left: usize,
    mill_kg: f64,
}

/// What the tallies of each household said when last looked at: its season, and hours by activity.
type Seen = BTreeMap<PermanentId, (i64, BTreeMap<u16, f32>)>;

fn live(seed: u64, arm: &str, days: i64, content: &ContentRegistry, start: &str) {
    let began = Instant::now();
    let bands = content.start(START).and_then(|s| s.equipped.as_ref());
    let bands = bands.map_or(1, |e| e.bands) as usize;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Mill town".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: DEFAULT_MAP_SIZE,
            band_size: 0,
            neighbours: vec![0; bands - 1],
            neighbours_known: true,
            start_id: start.to_owned(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("the world generates");
    for told in sim.told_in_place() {
        println!("in place: {told}");
    }
    for s in &sim.land().settlements {
        println!("camp {} at {:.0} {:.0}", s.name, s.hearth_m.0, s.hearth_m.1);
    }
    println!("mills {}", sim.land().installations.len());
    let foods: Vec<usize> = FOODS.iter().map(|g| good(&sim, g)).collect();
    let (mut now, mut seen, mut before) = (Sums::default(), Seen::new(), Sums::default());
    let mut starved: BTreeSet<PermanentId> = BTreeSet::new();
    let mut lived_with: BTreeMap<PermanentId, (PermanentId, Option<PermanentId>)> = BTreeMap::new();
    let mut sown: BTreeSet<(PermanentId, i64)> = BTreeSet::new();
    let mut places = usize::MAX;
    sim.advance_to_midnight().expect("the world lives on");
    for day in 0..days {
        if day >= SEASON && places != sim.land().settlements.len() {
            places = sim.land().settlements.len();
            sim.set_speed(SPEED_MAX).expect("the fastest is a speed");
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        sim.advance_minutes(MINUTES_PER_DAY).expect("lives");
        look(&sim, &mut now, &mut seen);
        mourn(&sim, day, &mut starved, &lived_with);
        lived_with = (sim.people().people.iter())
            .map(|(_, p)| (p.id, p.household))
            .map(|(p, h)| (p, (h, sim.people().household(h).and_then(|h| h.settlement))))
            .collect();
        for f in &sim.land().fields {
            if f.stage == FieldStage::Sown && sown.insert((f.id, f.sown_day)) {
                println!(
                    "sown day {day} {:.3} ha by {}",
                    f.rect.area_ha() * f64::from(f.sown_share),
                    f.household
                );
            }
        }
        if (day + 1) % MONTH == 0 || day + 1 == days {
            month(&sim, arm, seed, day + 1, &foods, &now, &before);
            before = now.clone();
        }
    }
    println!(
        "lived {days} days in {:.0} s",
        began.elapsed().as_secs_f64()
    );
}

fn good(sim: &Sim, id: &str) -> usize {
    let id = format!("core:good/{id}");
    let mut goods = sim.rules().catalog.goods.iter();
    goods.position(|g| g.id == id).expect("a good")
}

fn look(sim: &Sim, now: &mut Sums, seen: &mut Seen) {
    let people = sim.people();
    for (_, x) in people.households.iter() {
        let was = seen.entry(x.id).or_default();
        let t = &x.tallies;
        // A season's last hours are kept a season more.
        if t.season != was.0 {
            for &(a, h) in t.last.hours.iter().filter(|_| t.season == was.0 + 1) {
                let had = was.1.get(&a).copied().unwrap_or(0.0);
                *now.hours.entry(a).or_default() += f64::from(h - had);
            }
            *was = (t.season, BTreeMap::new());
        }
        for &(a, h) in &t.now.hours {
            let had = was.1.insert(a, h).unwrap_or(0.0);
            *now.hours.entry(a).or_default() += f64::from(h - had);
        }
    }
    now.flows = people.flows();
    now.field_h = people.margins.field_h;
    let (t, params) = (sim.now(), &sim.rules().people);
    for (_, p) in people.people.iter() {
        now.member_days += 1.0;
        now.hungry += f64::from(u8::from(may_eat_reserve(p, t, params)));
    }
    let died = || people.records.values().filter_map(|r| r.died);
    now.dead = died().count();
    now.starved = died().filter(|&(_, c)| c == Cause::Starvation).count();
    now.left = people.records.values().filter(|r| r.left.is_some()).count();
    let powered = |r: usize| sim.rules().catalog.recipes[r].id == "core:recipe/grind_grain_water";
    let own = people.turned_out.iter().filter(|((_, r), _)| powered(*r));
    let [detailed, by_household] = &people.mill_trips;
    now.mill_kg = own.map(|(_, kg)| kg).sum::<f64>() + detailed.and(by_household).flour_kg;
}

/// Days of food in the stores of household `x` at its people's needs, seed apart.
fn food_days(sim: &Sim, x: &civ_agents::person::Household) -> f64 {
    let params = &sim.rules().people;
    let goods = &sim.rules().catalog.goods;
    let seed = good(sim, "seed_grain");
    let kcal: f64 = (stores_now(x, sim.now(), params, goods).iter().enumerate())
        .filter(|&(g, _)| g != seed)
        .map(|(g, kg)| kg.max(0.0) * goods[g].kcal_per_kg)
        .sum();
    kcal / (x.members.len().max(1) as f64 * params.household.daily_kcal_per_person)
}

/// Tells of each who starved since the last look what their household and its neighbours held.
fn mourn(
    sim: &Sim,
    day: i64,
    starved: &mut BTreeSet<PermanentId>,
    lived_with: &BTreeMap<PermanentId, (PermanentId, Option<PermanentId>)>,
) {
    let people = sim.people();
    for r in people.records.values() {
        if !r.died.is_some_and(|(_, c)| c == Cause::Starvation) || !starved.insert(r.id) {
            continue;
        }
        let Some(&(home, place)) = lived_with.get(&r.id) else {
            continue;
        };
        let own = people.household(home).map_or(0.0, |x| food_days(sim, x));
        let mut near: Vec<f64> = (people.households.iter())
            .filter(|(_, x)| x.id != home && x.settlement == place && !x.members.is_empty())
            .map(|(_, x)| food_days(sim, x))
            .collect();
        near.sort_by(f64::total_cmp);
        let near: Vec<String> = near.iter().map(|d| format!("{d:.0}")).collect();
        println!(
            "starved day {day} of {home}: {own:.1} days of food at home; neighbours' {}",
            near.join(" ")
        );
    }
}

fn month(sim: &Sim, arm: &str, seed: u64, day: i64, foods: &[usize], now: &Sums, was: &Sums) {
    let (people, rules) = (sim.people(), sim.rules());
    let goods = &rules.catalog.goods;
    let mouths = people.people.iter().count().max(1) as f64;
    let a_day = rules.people.household.daily_kcal_per_person;
    let mut held = vec![0.0; goods.len()];
    for (_, x) in people.households.iter() {
        for (h, kg) in held
            .iter_mut()
            .zip(stores_now(x, sim.now(), &rules.people, goods))
        {
            *h += kg.max(0.0);
        }
    }
    let days_of = |g: usize, kg: f64| kg * goods[g].kcal_per_kg / a_day;
    let stage = |s: FieldStage| -> f64 {
        let all = sim.land().fields.iter().filter(|f| f.stage == s);
        all.map(|f| f.rect.area_ha() * f64::from(f.sown_share))
            .sum()
    };
    let lived = (now.member_days - was.member_days).max(1.0);
    println!(
        "MONTH {arm} seed {seed} day {day}: {mouths} people, starved {} dead {} left {}, hungry \
         {:.1} %; mills {}",
        now.starved,
        now.dead,
        now.left,
        100.0 * (now.hungry - was.hungry) / lived,
        sim.land().installations.len()
    );
    let line = |what: &str, of: &dyn Fn(usize) -> f64| {
        let told: Vec<String> = (foods.iter().zip(FOODS))
            .map(|(&g, name)| format!("{name} {:.3}", of(g)))
            .collect();
        println!("  {what}: {}", told.join(", "));
    };
    line("held, days a head", &|g| days_of(g, held[g]) / mouths);
    let other: f64 = (0..goods.len())
        .filter(|g| !foods.contains(g))
        .map(|g| days_of(g, held[g]) / mouths)
        .sum();
    println!("  other food held {other:.2}");
    let mut elsewhere = vec![0.0; goods.len()];
    let firms = people.firms.iter().map(|f| &f.stores);
    for stores in firms.chain(people.polities.iter().map(|p| &p.stores)) {
        for (h, kg) in elsewhere.iter_mut().zip(stores) {
            *h += kg.max(0.0);
        }
    }
    line("held by firms and polities, days a head", &|g| {
        days_of(g, elsewhere[g]) / mouths
    });
    let moved: Vec<String> = (Channel::ALL.iter())
        .map(|&c| {
            let all = foods
                .iter()
                .map(|&g| days_of(g, people.transfers.get(c, g)));
            (c, all.sum::<f64>() / mouths)
        })
        .filter(|(_, d)| *d > 0.05)
        .map(|(c, d)| format!("{c:?} {d:.1}"))
        .collect();
    println!(
        "  food moved since the first day, days a head: {}",
        moved.join(", ")
    );
    for (what, flow) in [
        ("got", Flow::Got),
        ("made", Flow::Made),
        ("used", Flow::Used),
        ("eaten", Flow::Eaten),
        ("spoiled", Flow::Spoiled),
        ("sown", Flow::Sown),
        ("gone", Flow::Departed),
        ("abandoned", Flow::Abandoned),
        ("lost", Flow::Lost),
        ("handed over", Flow::Given),
    ] {
        let gave = |g: usize| now.flows.get(flow, g) - was.flows.get(flow, g);
        line(&format!("{what}, days a head-day"), &|g| {
            days_of(g, gave(g)) / lived
        });
        if flow == Flow::Eaten {
            let other: f64 = (0..goods.len())
                .filter(|g| !foods.contains(g))
                .map(|g| days_of(g, gave(g)) / lived)
                .sum();
            println!("  other food eaten {other:.3}");
        }
    }
    println!("  flour by water {:.0} kg", now.mill_kg - was.mill_kg);
    let fields: Vec<String> = (FieldTask::ALL.iter().zip(now.field_h).zip(was.field_h))
        .map(|((t, a), b)| format!("{t:?} {:.3}", (a - b) / lived))
        .collect();
    println!("  field hours a head-day: {}", fields.join(", "));
    let mut hours: Vec<(f64, &str)> = (now.hours.iter())
        .map(|(a, h)| {
            let d = h - was.hours.get(a).copied().unwrap_or(0.0);
            (
                d / lived,
                rules.catalog.activities[usize::from(*a)].id.as_str(),
            )
        })
        .collect();
    hours.sort_by(|a, b| b.0.total_cmp(&a.0));
    let all: f64 = hours.iter().map(|h| h.0).sum();
    let told: Vec<String> = (hours.iter().filter(|h| h.0 > 0.004))
        .map(|(h, a)| format!("{} {h:.3}", a.trim_start_matches("core:activity/")))
        .collect();
    println!("  hours a head-day {all:.2}: {}", told.join(", "));
    println!(
        "  ground a head, ha: prepared {:.4}, sown {:.4}, reaped {:.4}, fallow {:.4}",
        stage(FieldStage::Prepared) / mouths,
        stage(FieldStage::Sown) / mouths,
        stage(FieldStage::Reaped) / mouths,
        stage(FieldStage::Fallow) / mouths
    );
    for s in &sim.land().settlements {
        let of: Vec<_> = people
            .homes_in(s.id)
            .filter(|x| !x.members.is_empty())
            .collect();
        let n: usize = of.iter().map(|x| x.members.len()).sum();
        if n > 0 {
            let mut food: Vec<f64> = of.iter().map(|x| food_days(sim, x)).collect();
            food.sort_by(f64::total_cmp);
            let food: Vec<String> = food.iter().map(|d| format!("{d:.0}")).collect();
            println!(
                "  {} {n}: days of food by household {}",
                s.name,
                food.join(" ")
            );
        }
    }
}
