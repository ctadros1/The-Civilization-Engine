//! The M11 demo (plan §7, M11d; ADR-0036): a world of several settlements lived ahead at Max until
//! whoever will has turned a dynamo, strung a line of current, set a gas engine, kept a telegraph
//! office or driven a motor cart; what was built where and what the others did instead. Whether
//! any settlement electrifies is the people's.
//!
//! The observer acts only as the demo asks, each act logged: on the first day, in every other
//! settlement (the first, the third, ...), the eldest of its largest household comes to know the
//! M10 vocabulary that M11 stands on and the M11 vocabulary by the god tool (ADR-0008 §6,
//! `INTRODUCED`); the others are left as founded, the control. Resolution is by focus on the first
//! settlement, as the M9 and M10 demos have it. Nothing else is set and nothing is nudged.
//!
//! Each year it prints, settlement by settlement, what of the M11 vocabulary is in use there: who
//! knows any of it, dynamos held, stations, lines of current (strung of begun), homes hooked up
//! and lit on their last evening, gas engines, telegraph offices, telegraph wires (strung of
//! begun), telegrams waiting, motor carts, and the M11 law in force; and world-wide what has been
//! paid by the meter and in telegram fees; and for each taught settlement the way there: how many
//! households knowing any of it want a dynamo, a gas engine or a telegraph instrument, what they
//! hold of copper ore, copper, iron ore and iron (and keep of the last two) and coal gas, and the
//! water installations owned there. At the
//! end it prints the M11 laws proposed, saves,
//! loads, and says whether the control settlements took any of it up.
//!
//! Each month it prints, for each taught settlement (slice B08, ADR-0048), what is short for the
//! dynamo and the gas engine and who works at it: how many households want one, the most of one
//! that stands built, how many weigh it over its life, and what holds the others back; what is asked
//! of the neighbours toward it, what is on record and offered, and how many would fill it; and who
//! chose work for a machine, or to meet what the market is short of, and what of its makings was
//! bought.
//!
//! The second trial says two things more, in any settlement: day by day, what became of a machine
//! part built when the household that had it no longer has as much of it (where its people live
//! now and what is held there, or how much has been left behind, taken off the map or burnt in
//! all); and each month, household by household, who builds one or wants one: their people and how
//! many know the craft, how much stands built and how much of that is the month's, what they hold
//! of what it is made of and of what that is made of, what they made of it in the month, what is
//! still wanting, and what they reckon one would save them and take.
//!
//! What it is to show, written before it was run. **Go**: within the years lived, some taught
//! settlement has finished a whole dynamo or gas engine. **No-go**: none has. The months then say
//! what held each household back (food, no way to a makings, nothing to turn it or not worth its
//! cost) and where the work stopped: nothing asked, asked and nobody to fill it, or filled and not
//! bought. One pass of tuning may answer that, logged as a `NUDGE`; still none after it, nothing that
//! waits on such a machine is built, and none is given to anyone. Where no taught household ever has
//! a way to both copper and iron, it is the land that says no, and nothing is tuned for it. The
//! atmospheric engine is not judged: nobody here is taught it.
//!
//! ```sh
//! cargo run --release -p civ-sim --example m11_world -- <saves folder> [groups] [people] [years] [size]
//! ```
//!
//! On the homelab, eight years as when none was built (the owner's to dispatch; the record is kept
//! as the artifact `homelab-m11_world-demo`):
//!
//! ```sh
//! gh workflow run homelab.yml --ref claude/make-what-is-short -f suite=demo -f demo=m11_world \
//!   -f years=8 -f max_minutes=720
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use civ_agents::history::Reason;
use civ_agents::ledger::Channel;
use civ_agents::params::PowerSource;
use civ_agents::person::{Flow, Household};
use civ_agents::polity::{LawStatus, PolicyKind};
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, SimTime};
use civ_sim::{NewWorld, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

/// Founding groups, unless given: three that learn and three that do not.
const GROUPS: u32 = 6;
/// People in each founding group, unless given.
const PEOPLE: u32 = 120;
/// Years lived, unless given: the time box.
const YEARS: i64 = 15;
/// The map's side in cells, unless given.
const SIZE: u32 = 2048;
const DAY: i64 = 24 * 60;
const NAME: &str = "Current and Wire";
/// Days between two readings of the work toward the machines.
const MONTH: i64 = 30;
/// The machines whose making is read by the month.
const MACHINES: [&str; 2] = ["core:good/dynamo", "core:good/gas_engine"];
/// A machine at least this much of one has been finished: it wears from the day it is.
const FINISHED: f64 = 0.95;
/// The most households told of as building one kind of machine or wanting it, a month.
const MOST_BUILDERS: usize = 6;

/// What M11 stands on (M10's power, metals and the charcoal they are smelted and forged with, gas
/// and letters) and M11's own vocabulary (plan §7, M11; ADR-0036): the dynamo, the gas engine, the
/// road engine and telegraphy.
const VOCABULARY: [&str; 17] = [
    "core:technique/water_wheel",
    "core:technique/charcoal_burning",
    "core:technique/coal_burning",
    "core:technique/coking",
    "core:technique/bloomery",
    "core:technique/forging",
    "core:technique/copper_smelting",
    "core:technique/lamps",
    "core:technique/gas_making",
    "core:technique/reckoning",
    "core:technique/reading",
    "core:technique/writing",
    "core:technique/wheel_and_axle",
    "core:technique/dynamo",
    "core:technique/gas_engine",
    "core:technique/road_engine",
    "core:technique/telegraphy",
];

/// The law kinds M11 brought.
const LAWS: [PolicyKind; 1] = [PolicyKind::LayCurrent];

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(saves) = args.next().map(PathBuf::from) else {
        eprintln!("usage: m11_world <saves folder> [groups] [people] [years] [size]");
        return ExitCode::FAILURE;
    };
    let groups: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(GROUPS);
    let people: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(PEOPLE);
    let years: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(YEARS);
    let size: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(SIZE);
    match make(&saves, groups, people, years, size) {
        // Each line was printed as it came, so a run cut short still says how far it got.
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("the demo failed: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Prints a line of the demo's record as it comes.
fn say(line: String) {
    use std::io::Write;
    println!("{line}");
    let _ = std::io::stdout().flush();
}

/// The eldest living member of settlement `s`'s largest household.
fn eldest_of_largest(sim: &Sim, s: PermanentId) -> Option<PermanentId> {
    let now = sim.now();
    let pop = sim.people();
    pop.households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(s) && !h.members.is_empty())
        .max_by_key(|h| (h.members.len(), std::cmp::Reverse(h.id)))
        .and_then(|h| {
            h.members
                .iter()
                .filter_map(|&m| pop.person(m))
                .max_by(|a, b| a.age_years(now).total_cmp(&b.age_years(now)))
                .map(|p| p.id)
        })
}

fn settlement_name(sim: &Sim, s: PermanentId) -> String {
    sim.land()
        .settlements
        .iter()
        .find(|x| x.id == s)
        .map_or_else(|| "another settlement".to_owned(), |x| x.name.clone())
}

/// What of the M11 vocabulary settlement `s` uses now, in words, and whether it uses any.
fn in_use(sim: &Sim, s: PermanentId, known: &[usize]) -> (String, bool) {
    let pop = sim.people();
    let land = sim.land();
    let goods = &sim.rules().catalog.goods;
    let households: Vec<_> = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(s))
        .collect();
    let here = |id: PermanentId| households.iter().any(|h| h.id == id);
    let residents: usize = households.iter().map(|h| h.members.len()).sum();
    let knowers = households
        .iter()
        .flat_map(|h| h.members.iter())
        .filter(|&&m| {
            pop.person(m)
                .is_some_and(|p| known.iter().any(|&t| p.knows(t)))
        })
        .count();
    let held = |pick: &dyn Fn(&civ_agents::params::GoodDef) -> bool| -> f64 {
        households
            .iter()
            .map(|h| {
                goods
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| pick(d))
                    .map(|(g, _)| h.stores.get(g).copied().unwrap_or(0.0).floor())
                    .sum::<f64>()
            })
            .sum()
    };
    let dynamos = held(&|d| d.power.is_some_and(|p| p.source == PowerSource::Shaft));
    // An engine burning refuse is a destructor (M11f, fourth part; ADR-0038 §5).
    let burns_refuse = |d: &civ_agents::params::GoodDef| {
        d.power
            .and_then(|p| p.fuel)
            .is_some_and(|f| goods[f].id == civ_agents::population::REFUSE)
    };
    let gas_engines = held(&|d| {
        d.power
            .is_some_and(|p| p.source == PowerSource::Fuel && p.fuel.is_some())
            && !burns_refuse(d)
    });
    let destructors = held(&|d| burns_refuse(d));
    let wires = &land.wires;
    let stations: BTreeSet<PermanentId> = wires
        .lines
        .iter()
        .filter(|l| here(l.station))
        .map(|l| l.station)
        .collect();
    let lines: Vec<_> = wires
        .lines
        .iter()
        .filter(|l| here(l.station) && l.length_m >= 1e-3)
        .collect();
    let strung = lines.iter().filter(|l| l.whole()).count();
    let hookups: Vec<_> = wires.hookups.iter().filter(|k| here(k.household)).collect();
    let lit = hookups
        .iter()
        .filter(|k| k.lit_until >= 0 && k.cause == civ_land::wire::Cause::Served)
        .count();
    let offices = households
        .iter()
        .filter(|h| {
            pop.office_of(&sim.rules().catalog, &sim.rules().people, sim.now(), h.id)
                .is_some()
        })
        .count();
    let telegraphs: Vec<_> = wires.telegraphs.iter().filter(|t| here(t.a)).collect();
    let wired = telegraphs.iter().filter(|t| t.whole()).count();
    let waiting = pop.reports.telegrams.keys().filter(|&&h| here(h)).count();
    let road_engine = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/road_engine");
    let motor_carts = land
        .carts
        .list
        .iter()
        .filter(|c| here(c.owner) && c.made() && road_engine == Some(usize::from(c.vehicle)))
        .count();
    let laws: Vec<&str> = pop
        .polities
        .iter()
        .filter(|p| p.settlement == s)
        .flat_map(|p| p.laws.iter())
        .filter(|l| l.status == LawStatus::InForce && LAWS.contains(&l.kind))
        .map(|l| l.kind.name())
        .collect();
    let any = dynamos + gas_engines + destructors > 0.0
        || !lines.is_empty()
        || !hookups.is_empty()
        || offices > 0
        || !telegraphs.is_empty()
        || motor_carts > 0
        || !laws.is_empty();
    (
        format!(
            "{residents} people, {knowers} knowing any of it; {dynamos:.0} dynamos, {} stations, \
             {strung} of {} lines of current strung, {} homes hooked up ({lit} lit on their last \
             evening), {gas_engines:.0} gas engines, {destructors:.0} refuse destructors; {offices} telegraph offices, {wired} of {} \
             telegraph wires strung, {waiting} telegrams waiting; {motor_carts} motor carts; \
             laws: {}",
            stations.len(),
            lines.len(),
            hookups.len(),
            telegraphs.len(),
            if laws.is_empty() {
                "none of M11's".to_owned()
            } else {
                laws.join(", ")
            }
        ),
        any,
    )
}

/// The way to the M11 vocabulary in taught settlement `s`, in words: the households whose people
/// know any of it, how many of them want a dynamo, a gas engine or a telegraph instrument (what
/// they keep of it, from their stores now), what they hold of what those are made of, and the
/// water installations its households own, where a dynamo could be set. Why none is built yet, if
/// none is.
fn way_there(sim: &mut Sim, s: PermanentId, known: &[usize]) -> String {
    let index = |id: &str| sim.rules().catalog.good_index(id);
    let [dynamo, engine, instrument, ore, copper, iron_ore, iron, gas] = [
        "core:good/dynamo",
        "core:good/gas_engine",
        "core:good/telegraph_instrument",
        "core:good/copper_ore",
        "core:good/copper",
        "core:good/iron_ore",
        "core:good/iron",
        "core:good/coal_gas",
    ]
    .map(index);
    let homes: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(s))
        .filter(|h| {
            h.members.iter().any(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| known.iter().any(|&t| p.knows(t)))
            })
        })
        .map(|h| h.id)
        .collect();
    let keeps: Vec<Vec<f64>> = homes
        .iter()
        .map(|&h| sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h)))
        .collect();
    let wanting = |g: Option<usize>| {
        g.map_or(0, |g| {
            keeps
                .iter()
                .filter(|k| k.get(g).is_some_and(|&x| x > 0.0))
                .count()
        })
    };
    let kept = |g: Option<usize>| -> f64 {
        g.map_or(0.0, |g| {
            keeps.iter().map(|k| k.get(g).copied().unwrap_or(0.0)).sum()
        })
    };
    let pop = sim.people();
    let held = |g: Option<usize>| -> f64 {
        g.map_or(0.0, |g| {
            homes
                .iter()
                .filter_map(|&h| pop.household(h))
                .map(|h| h.stores.get(g).copied().unwrap_or(0.0))
                .sum()
        })
    };
    let ours: BTreeSet<PermanentId> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(s))
        .map(|(_, h)| h.id)
        .collect();
    let installations = sim
        .land()
        .installations
        .iter()
        .filter(|i| ours.contains(&i.owner))
        .count();
    format!(
        "the way there: {} households knowing any of it; wanting a dynamo {}, a gas engine {}, a \
         telegraph instrument {}; holding copper ore {:.0} kg, copper {:.0} kg, iron ore {:.0} \
         of {:.0} kg kept, iron {:.0} of {:.0} kg kept, coal gas {:.0}; {installations} water \
         installations owned here",
        homes.len(),
        wanting(dynamo),
        wanting(engine),
        wanting(instrument),
        held(ore),
        held(copper),
        held(iron_ore),
        kept(iron_ore),
        held(iron),
        kept(iron),
        held(gas),
    )
}

/// A body of ore as [`copper_near`] weighs it: metres from the hearth, whether it shows at the
/// surface, minutes' walk within the digging walk, and its cell.
type OreBody = (f64, bool, Option<f32>, usize);

/// Where the copper lies from settlement `s`'s hearth, in words: the nearest body of copper ore,
/// how far and whether it shows at the surface (where a walker passing within
/// `civ_agents::population::deposits::FIND_M` finds it), whether it lies within the digging
/// walk (`core:activity/dig_ore`'s longest walk, off the trails) and, if not, the nearest that
/// does; and how many lie on the map. A body beyond water nobody can ford is near only on the map
/// (M11d, ninth part: Stonefield's, 0.5 km off, was out of reach on foot), so the walk to the
/// nearest body beyond the digging walk is given, however far round, and one no walk reaches is
/// said to be (§8 21, second). Copper is also picked where it weathers out on upland ground,
/// which this does not measure.
fn copper_near(sim: &Sim, s: PermanentId) -> String {
    let Some(copper) = sim.rules().catalog.good_index("core:good/copper_ore") else {
        return "no copper ore in the content".to_owned();
    };
    let Some(hearth) = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == s)
        .map(|x| x.hearth_m)
    else {
        return "no hearth".to_owned();
    };
    let walk_min = sim
        .rules()
        .catalog
        .activities
        .iter()
        .find(|a| a.id == "core:activity/dig_ore")
        .map_or(60, |a| a.max_walk_minutes);
    let map = sim.map();
    let reach = sim.nav().travel_field(
        &map.elevation,
        civ_agents::population::cell_of(map, hearth),
        (f64::from(walk_min) * 60.0) as f32,
        &|_| 0.0,
    );
    let mut bodies: Vec<OreBody> = sim
        .land()
        .deposits
        .iter()
        .filter(|d| usize::from(d.body.good) == copper)
        .map(|d| {
            let at = (d.body.at_cm.0 as f64 / 100.0, d.body.at_cm.1 as f64 / 100.0);
            let cell = civ_agents::population::cell_of(map, (at.0 as f32, at.1 as f32));
            (
                (at.0 - f64::from(hearth.0)).hypot(at.1 - f64::from(hearth.1)),
                d.body.exposed,
                reach.seconds_to(cell).map(|t| t / 60.0),
                cell,
            )
        })
        .collect();
    bodies.sort_by(|a, b| a.0.total_cmp(&b.0));
    let shows = |exposed: bool| {
        if exposed {
            "showing at the surface"
        } else {
            "buried"
        }
    };
    let Some(&(m, exposed, walk, _)) = bodies.first() else {
        return "copper: no body of its ore on the map".to_owned();
    };
    let reached = match walk {
        Some(w) => format!("{w:.0} minutes' walk"),
        None => {
            // How long a walk the nearest body is, however far round, and a body no walk reaches
            // at all, told apart from one too far to dig from (Stonefield's, 0.5 km off across
            // the river nobody fords, was 6.9 hours' round the river's entry at the map's edge
            // until that way was closed: §9, "A river entering from beyond the map is not walked
            // round"; no walk reaches it now).
            let anywhere = sim.nav().travel_field(
                &map.elevation,
                civ_agents::population::cell_of(map, hearth),
                f32::INFINITY,
                &|_| 0.0,
            );
            let walk_any = bodies.first().map(|b| anywhere.seconds_to(b.3));
            let unreached = walk_any.is_some_and(|t| t.is_none());
            let beyond = match walk_any.flatten() {
                Some(t) => format!(
                    "beyond a walk of {walk_min} minutes from it ({:.1} hours' walk)",
                    t / 3600.0
                ),
                None => "which no walk from it reaches".to_owned(),
            };
            match bodies.iter().find(|b| b.2.is_some()) {
                Some(&(m, exposed, Some(w), _)) => format!(
                    "{beyond}; the nearest within one {:.1} km, {w:.0} minutes' walk, {}",
                    m / 1000.0,
                    shows(exposed)
                ),
                _ if unreached => {
                    format!("{beyond}, and every other lies beyond a walk of {walk_min} minutes")
                }
                _ => format!("{beyond}, as is every other"),
            }
        }
    };
    format!(
        "copper: the nearest body of its ore {:.1} km from the hearth, {}, {reached}; {} on the map",
        m / 1000.0,
        shows(exposed),
        bodies.len()
    )
}

/// What has been paid on `channel`, kcal of food, world-wide.
fn paid(sim: &Sim, channel: Channel) -> f64 {
    let goods = &sim.rules().catalog.goods;
    (0..goods.len())
        .map(|g| sim.people().transfers.get(channel, g) * goods[g].kcal_per_kg)
        .sum()
}

fn make(saves: &Path, groups: u32, people: u32, years: i64, size: u32) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let mut content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load: run `civ-host content validate`")?;
    // Founded large: the content's band limits widened for this run only, as the bench does.
    let band = &mut content.people.params.band;
    band.max_size = band.max_size.max(people);
    band.min_size = band.min_size.min(people);
    let made = Instant::now();
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: NAME.to_owned(),
            seed: 1,
            preset_id: content.default_preset().id.clone(),
            size_cells: size,
            band_size: people,
            neighbours: vec![people; groups.saturating_sub(1) as usize],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        // A fixed identity, so the demo lives the same life every run.
        [11; 16],
    )
    .map_err(|e| e.to_string())?;
    if let Some(problem) = sim.founding_problem() {
        return Err(format!("the founding groups could not settle: {problem}"));
    }
    let settlements: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    say(format!(
        "world (seed 1, {size} cells): {} people in {} settlements, founded in {:.1} s",
        sim.people().living(),
        settlements.len(),
        made.elapsed().as_secs_f64()
    ));
    let first = *settlements.first().ok_or("nothing was founded")?;
    sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
    sim.set_resolution_by_focus(true);
    sim.set_focus(Some(first));
    // The observer: the vocabulary to one person of every other settlement.
    let known: Vec<usize> = VOCABULARY
        .iter()
        .filter_map(|t| sim.rules().catalog.technique_index(t))
        .collect();
    if known.len() != VOCABULARY.len() {
        return Err("the content lacks a technique of the demo's vocabulary".to_owned());
    }
    let mut taught: BTreeSet<PermanentId> = BTreeSet::new();
    for (i, &s) in settlements.iter().enumerate() {
        let name = settlement_name(&sim, s);
        if i % 2 == 1 {
            say(format!("{name}: the control, as founded"));
            continue;
        }
        let Some(p) = eldest_of_largest(&sim, s) else {
            continue;
        };
        for t in VOCABULARY {
            sim.introduce_technique(p, t, false)?;
        }
        taught.insert(s);
        say(format!(
            "day {}: INTRODUCED (observer): {} of {name} comes to know the M11 vocabulary and \
             what it stands on ({} techniques)",
            sim.now().day_index(),
            sim.people().name_of(p),
            VOCABULARY.len()
        ));
        say(format!("  {}", copper_near(&sim, s)));
    }
    let started = Instant::now();
    sim.advance_to_midnight().map_err(|e| e.to_string())?;
    say(format!(
        "the founding day lived to midnight in {:.1} s",
        started.elapsed().as_secs_f64()
    ));
    let world_dir = saves.join(persist::world_dir_name(sim.meta()));
    let dir = SaveDir::create(world_dir, civ_schema::SAVE_EXTENSION).map_err(|e| e.to_string())?;
    let days = years * DAYS_PER_YEAR;
    let mut walls: Vec<f64> = Vec::with_capacity(days as usize);
    // A sewer's leak reaching a well (plan §8 28, seventh: the reach probe, report only): the
    // contagion's moves are kept 400 days, so each day's arrivals are counted as they are made.
    let mut leaks = Leaks::default();
    let mut toward = Toward::new(&sim);
    for day in 1..=days {
        let t = Instant::now();
        sim.advance_minutes(DAY).map_err(|e| e.to_string())?;
        walls.push(t.elapsed().as_secs_f64());
        leaks.count(&sim);
        toward.count(&sim, &taught);
        toward.follow(&sim);
        if sim.people().living() == 0 {
            say(format!("day {}: the land is empty", sim.now().day_index()));
            break;
        }
        if day % MONTH == 0 {
            toward.say_month(&mut sim, &taught);
        }
        if day % DAYS_PER_YEAR == 0 {
            let recent = &walls[walls.len().saturating_sub(DAYS_PER_YEAR as usize)..];
            say(format!(
                "year {}: {} people in {} settlements; {:.2} s a day; paid by the meter {:.0} \
                 kcal, in telegram fees {:.0} kcal",
                day / DAYS_PER_YEAR,
                sim.people().living(),
                sim.land().settlements.len(),
                recent.iter().sum::<f64>() / recent.len().max(1) as f64,
                paid(&sim, Channel::Wire),
                paid(&sim, Channel::Telegraph)
            ));
            let settlements: Vec<(PermanentId, String)> = sim
                .land()
                .settlements
                .iter()
                .map(|s| (s.id, s.name.clone()))
                .collect();
            for (id, name) in settlements {
                let (words, _) = in_use(&sim, id, &known);
                let mark = if taught.contains(&id) {
                    "taught"
                } else {
                    "control"
                };
                say(format!("  {name} ({mark}): {words}"));
                if taught.contains(&id) {
                    say(format!("    {}", way_there(&mut sim, id, &known)));
                }
            }
        }
    }
    say(format!(
        "lived {} days, to day {}; {} people",
        walls.len(),
        sim.now().day_index(),
        sim.people().living()
    ));
    toward.say_end(&sim);
    // The M11 laws put to a gathering, whoever proposed them and how they stand.
    say("the M11 laws proposed:".to_owned());
    let mut proposed = 0usize;
    for p in &sim.people().polities {
        for l in p.laws.iter().filter(|l| LAWS.contains(&l.kind)) {
            say(format!(
                "  day {} at {}: {} proposed by {}: {:?}",
                l.proposed.day_index(),
                settlement_name(&sim, p.settlement),
                l.kind.name(),
                sim.people().name_of(l.sponsor),
                l.status
            ));
            proposed += 1;
        }
    }
    if proposed == 0 {
        say("  none".to_owned());
    }
    reach(&sim, &leaks);
    wanted(&sim);
    // The control: whether any of it reached where nobody was taught (ADR-0036: a world without
    // them lives as before), as people may carry it there.
    for s in &sim.land().settlements {
        if taught.contains(&s.id) {
            continue;
        }
        let (words, any) = in_use(&sim, s.id, &known);
        say(format!(
            "control {}: {}: {words}",
            s.name,
            if any { "took some up" } else { "as before" }
        ));
    }
    let mut sorted = walls.clone();
    sorted.sort_by(f64::total_cmp);
    let mean = walls.iter().sum::<f64>() / walls.len().max(1) as f64;
    let at = |q: f64| sorted[((sorted.len() as f64 - 1.0) * q).round() as usize];
    say(format!(
        "speed: {mean:.2} s a day on average (p50 {:.2} s, p95 {:.2} s), {:.3} simulated years a \
         real minute",
        at(0.5),
        at(0.95),
        60.0 / (mean * DAYS_PER_YEAR as f64)
    ));
    let saved = persist::save(&mut sim, &dir, SaveKind::Manual, "After the years")
        .map_err(|e| e.to_string())?;
    let bytes = std::fs::metadata(&saved.path).map_or(0, |m| m.len());
    let loaded = persist::load(&saved.path, &content).map_err(|e| e.to_string())?;
    say(format!(
        "saved ({:.1} MB) and loaded: {} people against {}",
        bytes as f64 / 1e6,
        loaded.people().living(),
        sim.people().living()
    ));
    Ok(())
}

/// The work toward the machines in the taught settlements (slice B08), counted day by day since the
/// last month was told.
struct Toward {
    /// The machines read, by good, with what each is made of.
    machines: Vec<(usize, Vec<usize>)>,
    /// What they are made of, and what that is made of.
    makings: BTreeSet<usize>,
    /// Up to when choices and trades are counted.
    since: SimTime,
    /// By settlement: who chose work for a machine or for what the market is short of.
    who: BTreeMap<PermanentId, BTreeSet<PermanentId>>,
    /// By settlement, activity and whether it was for the market: such choices.
    choices: BTreeMap<(PermanentId, u16, bool), usize>,
    /// By settlement and good: units of the makings bought. A market remembers its latest trades
    /// only, so a very busy day is counted short.
    bought: BTreeMap<(PermanentId, usize), f64>,
    /// By settlement and machine: the day the first was finished.
    finished: BTreeMap<(PermanentId, usize), i64>,
    /// By household and machine, in any settlement: what it has of one part built.
    begun: BTreeMap<(PermanentId, usize), Begun>,
    /// By household and good: what it had made of the makings when the month began.
    made: BTreeMap<(PermanentId, usize), f64>,
}

/// A machine part built, as last seen.
struct Begun {
    amount: f64,
    /// How much of it stood when the month began.
    at_month: f64,
    people: Vec<PermanentId>,
    settlement: Option<PermanentId>,
}

/// What is short of one good in a settlement, over its households.
#[derive(Default)]
struct Short {
    /// Kilograms asked for, by how many, and the most one would give for a kilogram, hours.
    kg: f64,
    askers: usize,
    most_h: f64,
    /// Households that would gather, dig or make it to sell.
    fillers: usize,
}

impl Toward {
    fn new(sim: &Sim) -> Toward {
        let catalog = &sim.rules().catalog;
        let made_of = |g: usize| -> BTreeSet<usize> {
            catalog
                .recipes
                .iter()
                .filter(|r| r.outputs.iter().any(|o| o.0 == g))
                .flat_map(|r| r.inputs.iter().map(|i| i.0))
                .collect()
        };
        let machines: Vec<(usize, Vec<usize>)> = MACHINES
            .iter()
            .filter_map(|id| catalog.good_index(id))
            .map(|g| (g, made_of(g).into_iter().collect()))
            .collect();
        let parts: BTreeSet<usize> = machines.iter().flat_map(|m| m.1.iter().copied()).collect();
        let mut makings = parts.clone();
        for &g in &parts {
            makings.extend(made_of(g));
        }
        Toward {
            machines,
            makings,
            since: sim.now(),
            who: BTreeMap::new(),
            choices: BTreeMap::new(),
            bought: BTreeMap::new(),
            finished: BTreeMap::new(),
            begun: BTreeMap::new(),
            made: BTreeMap::new(),
        }
    }

    /// Counts the choices and trades made in the taught settlements since the last count, and any
    /// machine finished.
    fn count(&mut self, sim: &Sim, taught: &BTreeSet<PermanentId>) {
        let pop = sim.people();
        for (_, h) in pop.households.iter() {
            let Some(s) = h.settlement.filter(|s| taught.contains(s)) else {
                continue;
            };
            for &(t, _) in &self.machines {
                if h.stores.get(t).copied().unwrap_or(0.0) >= FINISHED {
                    self.finished
                        .entry((s, t))
                        .or_insert_with(|| sim.now().day_index());
                }
            }
            for p in h.members.iter().filter_map(|&m| pop.person(m)) {
                let new = p.receipts.iter().rev().take_while(|r| r.at > self.since);
                for r in new {
                    let for_it = |why: Reason| {
                        let mut terms = r.chosen.terms.iter();
                        terms.any(|t| t.reason == why && t.points > 0.0)
                    };
                    let market = for_it(Reason::MarketShort);
                    if market || for_it(Reason::OverItsLife) {
                        self.who.entry(s).or_default().insert(p.id);
                        *self.choices.entry((s, r.chosen.def, market)).or_default() += 1;
                    }
                }
            }
        }
        for m in pop
            .markets
            .iter()
            .filter(|m| taught.contains(&m.settlement))
        {
            for t in m.recent.iter().rev().take_while(|t| t.at > self.since) {
                let g = usize::from(t.good);
                if self.makings.contains(&g) {
                    *self.bought.entry((m.settlement, g)).or_default() += f64::from(t.units);
                }
            }
        }
        self.since = sim.now();
    }

    /// Follows every machine part built, wherever it is, and says at once where one went that the
    /// household which had it has less of.
    fn follow(&mut self, sim: &Sim) {
        let pop = sim.people();
        let mut now: BTreeMap<(PermanentId, usize), Begun> = BTreeMap::new();
        for (_, h) in pop.households.iter() {
            for &(t, _) in &self.machines {
                let amount = h.stores.get(t).copied().unwrap_or(0.0);
                if amount > 0.0 {
                    let was = self.begun.get(&(h.id, t));
                    now.insert(
                        (h.id, t),
                        Begun {
                            amount,
                            at_month: was.map_or(0.0, |w| w.at_month),
                            people: h.members.clone(),
                            settlement: h.settlement,
                        },
                    );
                }
            }
        }
        for (&(h, t), was) in &self.begun {
            let left = now.get(&(h, t)).map_or(0.0, |x| x.amount);
            if was.amount >= FINISHED || left > was.amount - 1e-6 {
                continue;
            }
            let mut living = was.people.iter().filter_map(|&p| pop.person(p));
            let where_now = living.next().map_or_else(
                || "none of them lives here now".to_owned(),
                |p| {
                    let x = pop.household(p.household);
                    let place = x.and_then(|x| x.settlement);
                    format!(
                        "{} lives in household {} of {}, which holds {:.3}",
                        pop.name_of(p.id),
                        p.household,
                        place.map_or("no settlement".to_owned(), |s| settlement_name(sim, s)),
                        x.and_then(|x| x.stores.get(t).copied()).unwrap_or(0.0)
                    )
                },
            );
            let flows = pop.flows();
            say(format!(
                "  day {}: household {h} of {} had {:.3} of a {} and has {left:.3}: {where_now}; in \
                 all, {:.3} of them left behind, {:.3} gone from the map, {:.3} lost to fire",
                sim.now().day_index(),
                was.settlement
                    .map_or("no settlement".to_owned(), |s| settlement_name(sim, s)),
                was.amount,
                short_id(&sim.rules().catalog.goods[t].id),
                flows.get(Flow::Abandoned, t),
                flows.get(Flow::Departed, t),
                flows.get(Flow::Lost, t),
            ));
        }
        self.begun = now;
    }

    /// Tells who builds a machine or wants one, household by household, in any settlement: those
    /// with the most of one first, and no more than `MOST_BUILDERS` of each machine.
    fn say_builders(&mut self, sim: &mut Sim) {
        for (t, parts) in &self.machines {
            let homes: Vec<PermanentId> = {
                let all = sim.people().households.iter();
                all.map(|(_, h)| h)
                    .filter(|h| h.settlement.is_some() && !h.members.is_empty())
                    .map(|h| h.id)
                    .collect()
            };
            let mut builders: Vec<(f64, PermanentId, Vec<f64>)> = Vec::new();
            for h in homes {
                let held = (sim.people().household(h))
                    .and_then(|x| x.stores.get(*t).copied())
                    .unwrap_or(0.0);
                let keeps = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, h));
                if held < FINISHED && (held > 0.0 || keeps.get(*t).is_some_and(|&k| k > 0.0)) {
                    builders.push((held, h, keeps));
                }
            }
            builders.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            for (held, h, keeps) in builders.into_iter().take(MOST_BUILDERS) {
                let was = self.begun.get(&(h, *t)).map_or(0.0, |b| b.at_month);
                let words = self.builder_words(sim, (h, *t), (held, was), parts, &keeps);
                say(format!("    {words}"));
            }
        }
        for b in self.begun.values_mut() {
            b.at_month = b.amount;
        }
        self.made.clear();
        for (_, h) in sim.people().households.iter() {
            for &g in &self.makings {
                let kg = h.flows.get(Flow::Made, g);
                if kg > 0.0 {
                    self.made.insert((h.id, g), kg);
                }
            }
        }
    }

    /// Household `h`, which has `held` of machine `t`, `was` of it when the month began, and would
    /// keep `keeps` of each good, in words.
    fn builder_words(
        &self,
        sim: &mut Sim,
        (h, t): (PermanentId, usize),
        (held, was): (f64, f64),
        parts: &[usize],
        keeps: &[f64],
    ) -> String {
        let m = sim.with_ctx_for_tests(|pop, ctx| pop.machine_weighed_for_tests(ctx, h, t));
        let catalog = &sim.rules().catalog;
        let name = |g: usize| short_id(&catalog.goods[g].id);
        let Some(x) = sim.people().household(h) else {
            return String::new();
        };
        let of = |x: &Household, g: usize| x.stores.get(g).copied().unwrap_or(0.0);
        let craft = catalog
            .recipes
            .iter()
            .filter(|r| r.outputs.iter().any(|o| o.0 == t));
        let craft: Vec<usize> = craft.filter_map(|r| r.technique).collect();
        let people = x.members.iter().filter_map(|&p| sim.people().person(p));
        let know = people.filter(|p| craft.iter().any(|&c| p.knows(c))).count();
        let held_of: Vec<String> = (self.makings.iter())
            .filter(|&&g| of(x, g) >= 0.05)
            .map(|&g| format!("{} {:.1}", name(g), of(x, g)))
            .collect();
        let made: Vec<String> = (self.makings.iter())
            .filter_map(|&g| {
                let now = x.flows.get(Flow::Made, g);
                let was = self.made.get(&(h, g)).copied().unwrap_or(0.0);
                let kg = now - was;
                (kg >= 0.01).then(|| format!("{} {kg:.2}", name(g)))
            })
            .collect();
        let wanting: Vec<String> = parts
            .iter()
            .filter_map(|&g| {
                let kg = keeps.get(g).copied().unwrap_or(0.0) - of(x, g);
                (kg > 0.05).then(|| format!("{} {kg:.1}", name(g)))
            })
            .collect();
        let lamp = catalog.goods.iter().enumerate();
        let lamp = lamp
            .filter(|(_, d)| d.light.is_some())
            .any(|(g, _)| of(x, g) >= FINISHED);
        let land = sim.land();
        let mut own = land
            .buildings
            .iter()
            .filter(|b| b.household == h && b.finished());
        let home = own.any(|b| b.standing() && catalog.is_dwelling(&b.spec.program));
        let falls: Vec<String> = (land.installations.iter().enumerate())
            .filter(|(_, i)| i.owner == h)
            .map(|(i, x)| {
                let dug = if land.installation_ready(i) {
                    ""
                } else {
                    " not dug"
                };
                format!("{:.1} kW{dug}", x.power_kw(f64::INFINITY, 1.0))
            })
            .collect();
        format!(
            "{} {}: household {h}, {} people, {know} knowing the craft, {}, {}, falls of its own: \
             {}; {held:.4} built ({:+.4} this \
             month); holds {}; made this month: {}; wants yet: {}; one would save {:.0} h a year for \
             {:.0} years, {:.0} h in all, times {:.2} for its food, and take {}",
            name(t),
            x.settlement
                .map_or(String::new(), |s| settlement_name(sim, s)),
            x.members.len(),
            if home {
                "a finished home"
            } else {
                "no finished home"
            },
            if lamp { "a lamp" } else { "no lamp" },
            or_nothing(&falls),
            held - was,
            or_nothing(&held_of),
            or_nothing(&made),
            or_nothing(&wanting),
            m.year_h,
            m.years,
            m.whole_h,
            m.food,
            m.cost_h
                .map_or("what it cannot say".to_owned(), |c| format!("{c:.0} h")),
        )
    }

    /// Tells the month of each taught settlement, and begins the next.
    fn say_month(&mut self, sim: &mut Sim, taught: &BTreeSet<PermanentId>) {
        let day = sim.now().day_index();
        for &s in taught {
            let homes: Vec<PermanentId> = {
                let all = sim.people().households.iter();
                all.map(|(_, h)| h)
                    .filter(|h| h.settlement == Some(s) && !h.members.is_empty())
                    .map(|h| h.id)
                    .collect()
            };
            if homes.is_empty() {
                continue;
            }
            say(format!(
                "  day {day}, {}: toward a machine:",
                settlement_name(sim, s)
            ));
            for (t, parts) in &self.machines {
                say(format!("    {}", machine_words(sim, &homes, *t, parts)));
            }
            say(format!("    {}", short_words(sim, s, &homes)));
            say(format!("    {}", self.work_words(sim, s)));
        }
        say(format!(
            "  day {day}: who builds one or wants one, anywhere:"
        ));
        self.say_builders(sim);
        self.who.clear();
        self.choices.clear();
        self.bought.clear();
    }

    /// Who worked at it this month in settlement `s`, at what, and what was bought, in words.
    fn work_words(&self, sim: &Sim, s: PermanentId) -> String {
        let catalog = &sim.rules().catalog;
        let choices: Vec<String> = self
            .choices
            .iter()
            .filter(|((at, ..), _)| *at == s)
            .map(|(&(_, def, market), n)| {
                let id = catalog
                    .activities
                    .get(usize::from(def))
                    .map_or("?", |a| short_id(&a.id));
                let why = if market { "to sell" } else { "for its own" };
                format!("{id} {why} {n}")
            })
            .collect();
        let bought: Vec<String> = self
            .bought
            .iter()
            .filter(|((at, _), _)| *at == s)
            .map(|(&(_, g), units)| format!("{} {units:.1}", short_id(&catalog.goods[g].id)))
            .collect();
        format!(
            "at it this month: {} people; chosen: {}; of the makings bought: {}",
            self.who.get(&s).map_or(0, BTreeSet::len),
            or_nothing(&choices),
            or_nothing(&bought)
        )
    }

    /// Whether any was finished, where and when: the reading the go or no-go is taken from.
    fn say_end(&self, sim: &Sim) {
        say("dynamos and gas engines finished in the taught settlements (slice B08):".to_owned());
        for (&(s, t), day) in &self.finished {
            say(format!(
                "  {}: the first {} on day {day}",
                settlement_name(sim, s),
                short_id(&sim.rules().catalog.goods[t].id)
            ));
        }
        say(if self.finished.is_empty() {
            "  none: NO-GO; the months above say what stopped them".to_owned()
        } else {
            "  GO".to_owned()
        });
    }
}

/// The last part of a content id.
fn short_id(id: &str) -> &str {
    id.rsplit('/').next().unwrap_or(id)
}

fn or_nothing(words: &[String]) -> String {
    if words.is_empty() {
        "nothing".to_owned()
    } else {
        words.join(", ")
    }
}

/// How households `homes` stand toward machine `t`, made of `parts`, in words: who wants it, how
/// much of one is built, who weighs it over its life, and what holds each of the others back, the
/// first that does of food, a part they have no way to, and what it would bring.
fn machine_words(sim: &mut Sim, homes: &[PermanentId], t: usize, parts: &[usize]) -> String {
    let (mut wanting, mut whole, mut weighing) = (0usize, 0usize, 0usize);
    let (mut hungry, mut not_worth) = (0usize, 0usize);
    let (mut built, mut most_times) = (0.0f64, 0.0f64);
    let mut no_way: BTreeMap<usize, usize> = BTreeMap::new();
    for &h in homes {
        let held = sim
            .people()
            .household(h)
            .and_then(|x| x.stores.get(t).copied())
            .unwrap_or(0.0);
        built = built.max(held);
        if held >= FINISHED {
            whole += 1;
            continue;
        }
        let (wants, times, costs, (short, keep)) = sim.with_ctx_for_tests(|pop, ctx| {
            let keeps = pop.keep_for_tests(ctx, h);
            (
                keeps.get(t).is_some_and(|&k| k > 0.0),
                pop.times_over_for_tests(ctx, h, t),
                pop.own_costs_for_tests(ctx, h),
                pop.food_short_for_tests(ctx, h),
            )
        });
        if !wants {
            continue;
        }
        wanting += 1;
        most_times = most_times.max(times);
        let lacking: Vec<usize> = parts
            .iter()
            .copied()
            .filter(|&g| costs.get(g).copied().flatten().is_none())
            .collect();
        if times > 0.0 {
            weighing += 1;
        } else if short > 0.25 * keep {
            hungry += 1;
        } else if lacking.is_empty() {
            not_worth += 1;
        } else {
            for g in lacking {
                *no_way.entry(g).or_default() += 1;
            }
        }
    }
    let goods = &sim.rules().catalog.goods;
    let no_way: Vec<String> = no_way
        .iter()
        .map(|(&g, n)| format!("{} {n}", short_id(&goods[g].id)))
        .collect();
    format!(
        "{}: whole in {whole}, wanted by {wanting}, the most of one built {built:.3}; weighed over \
         its life by {weighing} (at most {most_times:.1} times its cost); held back by food \
         {hungry}, by no way of their own to: {}, by nothing to turn it or its worth {not_worth}",
        short_id(&goods[t].id),
        or_nothing(&no_way)
    )
}

/// What households `homes` of settlement `s` ask for toward their machines, in words, and what
/// would answer: what the market has on record, what is offered, and who would fill it.
fn short_words(sim: &mut Sim, s: PermanentId, homes: &[PermanentId]) -> String {
    let mut short: BTreeMap<usize, Short> = BTreeMap::new();
    for &h in homes {
        let (asks, orders) = sim.with_ctx_for_tests(|pop, ctx| {
            (pop.asks_for_tests(ctx, h), pop.orders_for_tests(ctx, h))
        });
        for (g, kg, most_h) in asks {
            let row = short.entry(g).or_default();
            row.kg += kg;
            row.askers += 1;
            row.most_h = row.most_h.max(most_h);
        }
        for (g, ..) in orders {
            short.entry(g).or_default().fillers += 1;
        }
    }
    let pop = sim.people();
    let goods = &sim.rules().catalog.goods;
    let market = pop.market(s);
    let words: Vec<String> = short
        .iter()
        .map(|(&g, x)| {
            // A household's rows in several payments are one lot.
            let offered: f64 = homes
                .iter()
                .filter_map(|&h| pop.household(h))
                .map(|h| {
                    h.offers
                        .iter()
                        .filter(|o| usize::from(o.good) == g)
                        .map(|o| f64::from(o.units))
                        .fold(0.0, f64::max)
                })
                .sum();
            let on_record = market.and_then(|m| m.unmet.get(g).copied()).unwrap_or(0.0);
            let at_h = market.and_then(|m| m.unmet_worth(g)).unwrap_or(0.0);
            format!(
                "{} {:.1} kg asked by {} (at most {:.2} h a kg), {on_record:.1} on record at \
                 {at_h:.2} h, {offered:.1} offered, {} would fill it",
                short_id(&goods[g].id),
                x.kg,
                x.askers,
                x.most_h,
                x.fillers
            )
        })
        .collect();
    format!("short: {}", or_nothing(&words))
}

/// Each settlement's crossings wanted at the end, by near bank and kind (the ferry brief, stage
/// 1, §6.2): options its households dropped for want of a walk across a river nobody wades.
/// Reported, never graded: nothing here names or targets any settlement.
fn wanted(sim: &Sim) {
    let pop = sim.people();
    let half = sim.rules().people.places.use_half_life_days;
    let day = sim.now().day_index();
    let wants = pop.wants();
    // By settlement, bank and kind: days wanted and hours.
    let mut by: BTreeMap<(PermanentId, u32, civ_agents::wants::WantKind), (f64, f64)> =
        BTreeMap::new();
    for &h in wants.households.keys() {
        let Some(s) = pop.household(h).and_then(|x| x.settlement) else {
            continue;
        };
        for w in wants.held(h, day, half) {
            let e = by.entry((s, w.bank, w.kind)).or_default();
            e.0 += f64::from(w.wants);
            e.1 += f64::from(w.hours);
        }
    }
    say(
        "crossings wanted (the ferry brief, stage 1), by settlement, near bank and kind:"
            .to_owned(),
    );
    if by.is_empty() {
        say("  none held".to_owned());
    }
    let width = sim.map().width;
    let cell = sim.map().cell_size_m;
    for ((s, bank, kind), (n, hours)) in by {
        say(format!(
            "  {}: bank ({},{}) {:.1} km from the hearth: {} {n:.1} days, {hours:.1} hours",
            settlement_name(sim, s),
            bank % width,
            bank / width,
            sim.land()
                .settlements
                .iter()
                .find(|x| x.id == s)
                .map_or(0.0, |x| {
                    let b = (
                        ((bank % width) as f32 + 0.5) * cell,
                        ((bank / width) as f32 + 0.5) * cell,
                    );
                    (b.0 - x.hearth_m.0).hypot(b.1 - x.hearth_m.1) / 1000.0
                }),
            kind.word()
        ));
    }
}

/// Sewer leaks that reached a well, counted day by day as the contagion makes them.
#[derive(Default)]
struct Leaks {
    /// The last day counted.
    day: Option<i64>,
    /// Arrivals at a well from a sewer's leak, and their doses.
    arrived: u64,
    doses: f64,
    /// The wells they reached.
    wells: BTreeSet<PermanentId>,
}

impl Leaks {
    /// Counts the arrivals made since the last day counted.
    fn count(&mut self, sim: &Sim) {
        use civ_agents::contagion::{How, Node};
        let today = sim.now().day_index();
        let since = self.day.unwrap_or(i64::MIN);
        for m in sim.people().contagion.moves.iter().rev() {
            if m.day <= since {
                break;
            }
            if let (How::Arrived, Node::Sewer(_), Node::Well(w)) = (m.how, m.from, m.to) {
                self.arrived += 1;
                self.doses += m.amount;
                self.wells.insert(w);
            }
        }
        self.day = Some(today);
    }
}

/// Whether the conveyance, tip and sewer slices were reached in this life (plan §8 28, seventh;
/// report only): lines and vehicles nobody was left to keep taken up, road lines passed, tips
/// opened and covered, sewers laid and their leaks reaching a well.
fn reach(sim: &Sim, leaks: &Leaks) {
    use civ_agents::history::{ChronicleKind as K, RoadStep};
    let told = |kind: K| {
        sim.people()
            .chronicle
            .iter()
            .filter(|e| e.kind == kind)
            .count()
    };
    let passed = sim
        .people()
        .chronicle
        .iter()
        .filter(|e| e.kind == K::RoadLine && e.number.round() as i64 == RoadStep::Passed as i64)
        .count();
    let polities = &sim.people().polities;
    let tips: usize = polities.iter().map(|p| p.tips.len()).sum();
    let covered = polities
        .iter()
        .flat_map(|p| p.tips.iter())
        .filter(|t| t.covered_kg > 0.0)
        .count();
    let sewers: usize = polities.iter().map(|p| p.sewers.len()).sum();
    // How full each tip is (ADR-0038's amendment of 2026-11-30), and the laws put on `tip_full`.
    for p in polities {
        for t in &p.tips {
            let fill = civ_agents::population::tip_fill(&sim.rules().catalog, sim.land(), p, t)
                .map_or_else(
                    || "no ground".to_owned(),
                    |f| {
                        format!(
                            "{:.1} of {:.1} m³{}",
                            f.filled_m3,
                            f.capacity_m3,
                            if f.full() { ", full" } else { "" }
                        )
                    },
                );
            say(format!(
                "  tip {} opened day {}: {:.0} kg tipped, {fill}",
                t.id,
                t.opened,
                t.tipped_kg()
            ));
        }
    }
    let on_full = polities
        .iter()
        .flat_map(|p| p.laws.iter())
        .filter(|l| l.issue == civ_agents::polity::IssueKind::TipFull)
        .count();
    say(format!("  laws proposed on a full tip: {on_full}"));
    say(format!(
        "reach: lines taken up {}, vehicles taken up {}, road lines passed {passed}; tips {tips} \
         ({covered} covered); sewers {sewers}, their leaks reaching a well {} times ({:.1} doses, \
         {} wells)",
        told(K::LineTakenUp),
        told(K::VehicleTakenUp),
        leaks.arrived,
        leaks.doses,
        leaks.wells.len()
    ));
}
