//! The mill town lived (slice B10), read by the rule written beforehand in PROJECT_PLAN §9
//! (2026-12-30): a world made from `later:start/mill_town` is lived for a season in detail, as an
//! observer would watch it, and then by household to the end of its third year. It is read whether
//! the wheels it was given grind its flour, who goes hungry and who dies. The same bands with no
//! scenario (`plain`) are lived beside it and only told: they say what is the founding's own.
//!
//! ```sh
//! mill_town <seed> <town|plain> <budget minutes>     # one world, and its sums
//! mill_town table <files the runs were written to>... # the rule, line by line
//! ```

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use civ_agents::history::Cause;
use civ_agents::person::{Flow, Flows};
use civ_agents::population::{DriveBy, may_eat_reserve, unaccounted};
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{DEFAULT_MAP_SIZE, NewWorld, SPEED_MAX, Sim};

const START: &str = "later:start/mill_town";
const PRESET: &str = "core:worldgen/river_valley";
/// A season, and three years in all.
const SEASON: i64 = DAYS_PER_YEAR / 4;
const ALL: i64 = 3 * DAYS_PER_YEAR;
/// What a line of sums begins with, for the table.
const SUMS: &str = "SUMS";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "table") {
        table(&args[1..]);
        return;
    }
    let usage = "<seed> <town|plain> <budget minutes>";
    let seed: u64 = args.first().and_then(|a| a.parse().ok()).expect(usage);
    let town = match args.get(1).map(String::as_str) {
        Some("town") => true,
        Some("plain") => false,
        _ => panic!("{usage}"),
    };
    let budget: u64 = args.get(2).and_then(|a| a.parse().ok()).expect(usage);
    run(seed, town, Duration::from_secs(60 * budget));
}

/// What has been counted of a world so far; the difference of two is what a stretch of days gave.
#[derive(Clone, Copy, Default)]
struct Count {
    /// Flour ground by wheels their owners', at home and for neighbours, and all flour made.
    own_kg: f64,
    neighbours_kg: f64,
    made_kg: f64,
    dead: usize,
    starved: usize,
    left: usize,
}

fn count(sim: &Sim) -> Count {
    let people = sim.people();
    let own = people.turned_out.iter();
    let powered = |r: usize| sim.rules().catalog.recipes[r].id == "core:recipe/grind_grain_water";
    let own_kg = own
        .filter(|((_, r), _)| powered(*r))
        .map(|(_, kg)| kg)
        .sum();
    let [detailed, by_household] = &people.mill_trips;
    let died = || people.records.iter().filter_map(|(_, r)| r.died);
    Count {
        own_kg,
        neighbours_kg: detailed.and(by_household).flour_kg,
        made_kg: people.flows().get(Flow::Made, good(sim, "flour")),
        dead: died().count(),
        starved: died().filter(|&(_, c)| c == Cause::Starvation).count(),
        left: people
            .records
            .iter()
            .filter(|(_, r)| r.left.is_some())
            .count(),
    }
}

impl Count {
    fn since(&self, before: &Count) -> Count {
        Count {
            own_kg: self.own_kg - before.own_kg,
            neighbours_kg: self.neighbours_kg - before.neighbours_kg,
            made_kg: self.made_kg - before.made_kg,
            dead: self.dead - before.dead,
            starved: self.starved - before.starved,
            left: self.left - before.left,
        }
    }
}

/// Members counted day by day, and those of them hungry enough to eat their seed.
#[derive(Clone, Copy, Default)]
struct Mouths {
    members: u64,
    hungry: u64,
}

fn run(seed: u64, town: bool, budget: Duration) {
    let began = Instant::now();
    let kind = if town { "town" } else { "plain" };
    let mut sim = founded(seed, town);
    if let Some(mark) = sim.scenario_mark() {
        println!("{mark}");
    }
    for told in sim.told_in_place() {
        println!("in place: {told}");
    }
    let first_out = out_of_balance(&sim);
    let given: BTreeMap<PermanentId, PermanentId> = (sim.land().installations.iter())
        .map(|m| (m.id, m.owner))
        .collect();
    sim.advance_to_midnight().expect("the world lives on");

    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    let mut add = |name: &str, x: f64| *sums.entry(name.to_owned()).or_default() += x;
    add("mills", given.len() as f64);
    add("out_of_balance_first", first_out as f64);

    // The season in detail: each wheel's work read before its day's midnight, when its row is
    // cleared.
    let mut turned: BTreeMap<PermanentId, (f64, i64)> = BTreeMap::new();
    let mut mouths = Mouths::default();
    let from = count(&sim);
    let mut lived = 0;
    while lived < SEASON && began.elapsed() < budget {
        sim.advance_minutes(MINUTES_PER_DAY - 30).expect("lives");
        let day = sim.now().day_index();
        for (&mill, &owner) in &given {
            let row = sim.people().drive_day(owner, day);
            let kwh = row.and_then(|d| d.given.get(&DriveBy::Site(mill)));
            if let Some(&kwh) = kwh.filter(|k| **k > 0.0) {
                turned.entry(mill).or_insert((0.0, lived + 1)).0 += kwh;
            }
        }
        hungry_today(&sim, &mut mouths);
        sim.advance_minutes(30).expect("lives");
        lived += 1;
    }
    let season = count(&sim).since(&from);
    println!(
        "seed {seed} {kind}: {lived} days of {SEASON} in detail in {:.0} s",
        began.elapsed().as_secs_f64()
    );
    tell(&sim, "season", &season, &mouths);
    for (mill, owner) in &given {
        match turned.get(mill) {
            Some((kwh, first)) => println!(
                "mill {mill} of {owner}: {kwh:.1} kWh in the season, first turned on day {first}"
            ),
            None => println!("mill {mill} of {owner}: never turned in the season"),
        }
    }
    add("season_days", lived as f64);
    add("mills_turned", turned.len() as f64);
    add("season_out_of_balance", out_of_balance(&sim) as f64);
    sums_of(&mut add, "season", &season, &mouths);

    // The rest of three years by household, settlements founded meanwhile too.
    sim.set_speed(SPEED_MAX).expect("the fastest is a speed");
    let (after, mut mouths) = (count(&sim), Mouths::default());
    let mut places = usize::MAX;
    while lived >= SEASON && lived < ALL && began.elapsed() < budget {
        if places != sim.land().settlements.len() {
            places = sim.land().settlements.len();
            let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
        sim.advance_minutes(MINUTES_PER_DAY).expect("lives");
        hungry_today(&sim, &mut mouths);
        lived += 1;
    }
    let later = count(&sim).since(&after);
    println!(
        "seed {seed} {kind}: {lived} days of {ALL} in all in {:.0} s; {} mills stand",
        began.elapsed().as_secs_f64(),
        sim.land().installations.len()
    );
    tell(&sim, "after", &later, &mouths);
    add("days", lived as f64);
    add("mills_at_end", sim.land().installations.len() as f64);
    add("people_at_end", sim.people().people.iter().count() as f64);
    sums_of(&mut add, "after", &later, &mouths);
    let all: Vec<String> = sums.iter().map(|(k, x)| format!("{k}={x}")).collect();
    println!("{SUMS} kind={kind} seed={seed} {}", all.join(" "));
}

fn tell(sim: &Sim, what: &str, c: &Count, m: &Mouths) {
    println!(
        "{what}: {:.0} kg of flour, {:.0} by wheels at their owners' homes and {:.0} for neighbours; \
         {} dead, {} of them starved; {} left; hungry {} of {} person-days; {} people now",
        c.made_kg,
        c.own_kg,
        c.neighbours_kg,
        c.dead,
        c.starved,
        c.left,
        m.hungry,
        m.members,
        sim.people().people.iter().count()
    );
}

fn sums_of(add: &mut dyn FnMut(&str, f64), what: &str, c: &Count, m: &Mouths) {
    for (name, x) in [
        ("own_kg", c.own_kg),
        ("neighbours_kg", c.neighbours_kg),
        ("made_kg", c.made_kg),
        ("dead", c.dead as f64),
        ("starved", c.starved as f64),
        ("left", c.left as f64),
        ("members", m.members as f64),
        ("hungry", m.hungry as f64),
    ] {
        add(&format!("{what}_{name}"), x);
    }
}

fn founded(seed: u64, town: bool) -> Sim {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let start = content.start(START).expect("the mill town");
    let bands = start.equipped.as_ref().map_or(1, |e| e.bands) as usize;
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Mill town".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: DEFAULT_MAP_SIZE,
            band_size: 0,
            neighbours: vec![0; bands - 1],
            neighbours_known: true,
            start_id: if town {
                START.to_owned()
            } else {
                String::new()
            },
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
    sim
}

fn good(sim: &Sim, id: &str) -> usize {
    let id = format!("core:good/{id}");
    let mut goods = sim.rules().catalog.goods.iter();
    goods.position(|g| g.id == id).expect("a good")
}

/// How many goods are held that never came into the world by the accounts, or came and are gone
/// from them, counted from nothing.
fn out_of_balance(sim: &Sim) -> usize {
    let (held, flows) = (sim.people().goods_held(), sim.people().flows());
    let goods = &sim.rules().catalog.goods;
    let out = unaccounted(goods.len(), (&[], &Flows::default()), (&held, &flows));
    for (g, kg) in &out {
        println!("out of balance: {kg} of {}", goods[*g].id);
    }
    out.len()
}

fn hungry_today(sim: &Sim, mouths: &mut Mouths) {
    let (now, params) = (sim.now(), &sim.rules().people);
    for (_, p) in sim.people().people.iter() {
        mouths.members += 1;
        mouths.hungry += u64::from(may_eat_reserve(p, now, params));
    }
}

/// One world's sums, by name.
type Sums = BTreeMap<String, f64>;

/// The rule of PROJECT_PLAN §9 (2026-12-30), line by line, over the worlds in `files`.
fn table(files: &[String]) {
    let mut worlds: BTreeMap<(String, String), Sums> = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let Some(line) = text.lines().rfind(|l| l.starts_with(SUMS)) else {
            println!("{file}: no sums");
            continue;
        };
        let (mut kind, mut seed, mut sums) = (String::new(), String::new(), Sums::new());
        for (k, x) in line.split_whitespace().filter_map(|w| w.split_once('=')) {
            match k {
                "kind" => x.clone_into(&mut kind),
                "seed" => x.clone_into(&mut seed),
                _ => {
                    sums.insert(k.to_owned(), x.parse().unwrap_or(f64::NAN));
                }
            }
        }
        println!("{line}");
        worlds.insert((kind, seed), sums);
    }
    let towns: Vec<(&str, &Sums)> = (worlds.iter())
        .filter(|((kind, _), _)| kind == "town")
        .map(|((_, seed), s)| (seed.as_str(), s))
        .collect();
    let of = |s: &Sums, name: &str| s.get(name).copied().unwrap_or(f64::NAN);
    let line = |what: &str, held: bool, why: String| {
        println!("{} {what}: {why}", if held { "HELD  " } else { "FAILED" });
        held
    };
    println!("THE RULE, LINE BY LINE");
    let lived = |s: &Sums| of(s, "season_days") >= SEASON as f64;
    let whole = towns.len() >= 3 && towns.iter().all(|(_, s)| lived(s));
    let mut all = line(
        "1 three worlds lived a whole season in detail",
        whole,
        format!("{} read", towns.iter().filter(|(_, s)| lived(s)).count()),
    );
    let mills: f64 = towns.iter().map(|(_, s)| of(s, "mills")).sum();
    all &= line(
        "2 at least one mill stood on the first day",
        mills >= 1.0,
        format!("{mills} in all"),
    );
    let each = |name: &str| -> String {
        let told = towns
            .iter()
            .map(|(n, s)| format!("seed {n} {}", of(s, name)));
        told.collect::<Vec<_>>().join(", ")
    };
    let balanced =
        |s: &Sums| of(s, "out_of_balance_first") == 0.0 && of(s, "season_out_of_balance") == 0.0;
    all &= line(
        "3 the accounts balance on the first minute and after the season",
        !towns.is_empty() && towns.iter().all(|(_, s)| balanced(s)),
        each("season_out_of_balance"),
    );
    all &= line(
        "4 every mill that stood was turned in the season",
        mills >= 1.0
            && towns
                .iter()
                .all(|(_, s)| of(s, "mills_turned") >= of(s, "mills")),
        each("mills_turned"),
    );
    let by_wheel = |s: &Sums| of(s, "season_own_kg") + of(s, "season_neighbours_kg");
    let with_mills = || towns.iter().filter(|(_, s)| of(s, "mills") > 0.0);
    all &= line(
        "5 flour was ground by the wheel in every world that has one",
        with_mills().count() > 0 && with_mills().all(|(_, s)| by_wheel(s) > 0.0),
        with_mills()
            .map(|(n, s)| {
                let made = of(s, "season_made_kg");
                format!("seed {n} {:.0} of {made:.0} kg", by_wheel(s))
            })
            .collect::<Vec<_>>()
            .join(", "),
    );
    all &= line(
        "6 nobody starved in the season",
        !towns.is_empty() && towns.iter().all(|(_, s)| of(s, "season_starved") == 0.0),
        each("season_starved"),
    );
    println!("{}", if all { "ACCEPTED" } else { "NOT ACCEPTED" });
    println!("Told, not judged: the rest of three years, and the same bands with no scenario.");
    for ((kind, seed), s) in &worlds {
        let share = |a: &str, b: &str| 100.0 * of(s, a) / of(s, b).max(1.0);
        println!(
            "{kind} seed {seed}: season {} dead ({} starved), hungry {:.1} % of person-days; then to \
             day {}: {} dead ({} starved), {} left, hungry {:.1} %, {:.0} kg of {:.0} by the wheel; \
             {} people and {} mills at the end",
            of(s, "season_dead"),
            of(s, "season_starved"),
            share("season_hungry", "season_members"),
            of(s, "days"),
            of(s, "after_dead"),
            of(s, "after_starved"),
            of(s, "after_left"),
            share("after_hungry", "after_members"),
            of(s, "after_own_kg") + of(s, "after_neighbours_kg"),
            of(s, "after_made_kg"),
            of(s, "people_at_end"),
            of(s, "mills_at_end")
        );
    }
}
