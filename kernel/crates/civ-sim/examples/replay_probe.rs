//! A diagnostic probe for a population collapse (scratch branch, never merged): loads a save
//! with the loader the observer and `civ-host twin` use (`civ_sim::persist::load`) and lives it
//! a day at a time at Max, printing at each year's end (and each month's with `--monthly`) one
//! line per settlement and the world's totals since the line before: people and households,
//! born, died (by cause), came and went (and off the map), food in households' stores, the
//! harvest threshed and the sheaves lying unthreshed, the giving-up tally's deltas and the
//! vehicles moves pulled. Nothing here changes what anyone does; it prints the counts.
//!
//! ```sh
//! cargo run --release -p civ-sim --example replay_probe -- <save path> <years> [--monthly]
//! ```
//!
//! Each line covers from the line before up to one minute past its midnight: the clock stops
//! after a midnight's day of work and before that minute's events, so the probe steps the one
//! minute more to count them (the run report's year end counts to the same minute). The first
//! line also counts the day of work at the save's own midnight, done before it was saved. The
//! giving-up tally is never saved, so it begins at zero at the load.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_agents::giving_up::{GivingUpTally, MoveTo};
use civ_agents::history::Cause;
use civ_agents::params::GoodUse;
use civ_agents::population::stores_now;
use civ_agents::ChronicleKind;
use civ_core::PermanentId;
use civ_core::SimTime;
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR};
use civ_sim::{SPEED_MAX, Sim, persist};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let monthly = args.iter().any(|a| a == "--monthly");
    let plain: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let (Some(save), Some(years)) = (
        plain.first().map(PathBuf::from),
        plain.get(1).and_then(|y| y.parse::<u32>().ok()),
    ) else {
        eprintln!("usage: replay_probe <save path> <years> [--monthly]");
        return ExitCode::FAILURE;
    };
    match run(&save, years, monthly) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("replay_probe: {e}");
            ExitCode::FAILURE
        }
    }
}

/// What the vehicles of the moves decided since the last line came to.
#[derive(Default)]
struct PulledSeen {
    /// Moves decided, to a settlement and to an exit.
    to_place: u32,
    to_exit: u32,
    /// Of them, those pulling any vehicle, and the vehicles: boats and carts.
    with_vehicles: u32,
    boats: u32,
    carts: u32,
    /// Vehicles neither among the household's boats nor its carts at the decision.
    unknown: u32,
}

/// A settlement's readings at the last line, for its deltas.
#[derive(Clone, Copy, Default)]
struct Before {
    people: u32,
    /// Grain threshed and not yet declared in (`Settlement::harvest_kg`), kilograms.
    threshing_kg: f64,
}

fn run(save: &Path, years: u32, monthly: bool) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load: run `civ-host content validate`")?;
    let mut sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    println!(
        "{} loaded at {} ({}): {} people in {} households, {} settlements{}; living {years} \
         year(s){}",
        save.display(),
        sim.date(),
        sim.now().minutes(),
        sim.people().living(),
        households(&sim, None),
        sim.land().settlements.len(),
        if sim.content_changed() {
            " (the content has changed since it was saved)"
        } else {
            ""
        },
        if monthly { ", a line each month" } else { "" },
    );
    let start = sim.now().minutes();
    let end = start + i64::from(years) * MINUTES_PER_YEAR;
    let mut from = sim.now();
    let mut names: BTreeMap<PermanentId, String> = BTreeMap::new();
    let mut before: BTreeMap<PermanentId, Before> = BTreeMap::new();
    for s in &sim.land().settlements {
        names.insert(s.id, s.name.clone());
        before.insert(
            s.id,
            Before {
                people: sim.people().residents(s.id),
                threshing_kg: s.harvest_kg,
            },
        );
    }
    let mut world_before = sim.people().living() as u32;
    let mut tally = sim.people().giving_up_tally;
    let mut chronicle_seq = sim.people().chronicle.last().map_or(0, |e| e.seq);
    let mut seen_moves: BTreeSet<(PermanentId, i64)> = BTreeSet::new();
    let mut pulled = PulledSeen::default();
    poll_moves(&sim, &mut seen_moves, &mut pulled);
    // The moves already decided at the load are not this replay's.
    pulled = PulledSeen::default();
    while sim.now().minutes() < end {
        let now = sim.now().minutes();
        let next = ((now.div_euclid(MINUTES_PER_DAY) + 1) * MINUTES_PER_DAY).min(end);
        sim.advance_minutes(next - now).map_err(|e| e.to_string())?;
        // Moves are decided in a midnight's day of work, which the clock stops after.
        poll_moves(&sim, &mut seen_moves, &mut pulled);
        let at_year = (next - start) % MINUTES_PER_YEAR == 0;
        let at_month = monthly && sim.date().day == 1;
        if !(at_year || at_month) {
            continue;
        }
        let label = if at_year {
            format!("year {} end", (next - start) / MINUTES_PER_YEAR)
        } else {
            "month".to_owned()
        };
        // The boundary minute's events, so that each line ends where the next begins.
        sim.advance_minutes(1).map_err(|e| e.to_string())?;
        let to = sim.now();
        for s in &sim.land().settlements {
            names.entry(s.id).or_insert_with(|| s.name.clone());
        }
        let harvests_in = harvests_in(&sim, &mut chronicle_seq);
        println!(
            "\n== {} ({label}; {} to {}) ==",
            sim.date(),
            from.minutes(),
            to.minutes()
        );
        let width = names.values().map(String::len).max().unwrap_or(5).max(5);
        let (mut from_off, mut hidden) = (0, 0);
        for (&id, name) in &names {
            let a = sim.people().accounts(id, from, to);
            let alive = sim.land().settlements.iter().any(|s| s.id == id);
            let quiet = a.start == 0 && a.end == 0 && a.births == 0 && a.deaths == 0;
            if quiet && a.arrived() == 0 && a.departed() == 0 {
                hidden += usize::from(alive);
                continue;
            }
            from_off += a.arrivals.get(&None).copied().unwrap_or(0);
            let b = before.get(&id).copied().unwrap_or_default();
            let people = sim.people().residents(id);
            let threshing = sim
                .land()
                .settlements
                .iter()
                .find(|s| s.id == id)
                .map_or(0.0, |s| s.harvest_kg);
            let declared = harvests_in.get(&id).copied().unwrap_or(0.0);
            let threshed = threshing - b.threshing_kg + declared + 0.0;
            let (field_kg, home_kg) = sheaves(&sim, Some(id));
            println!(
                "{name:<width$} {:>4} ({:+}) in {:>3} hh | born {} died {}{} came {} went {} \
                 (off the map {}) | {} | threshed {:.0} kg, in {:.0} kg, sheaves {:.0} at the \
                 field + {:.0} at home{}",
                people,
                i64::from(people) - i64::from(b.people),
                households(&sim, Some(id)),
                a.births,
                a.deaths,
                causes(&sim, Some(id), from, to),
                a.arrived(),
                a.departed(),
                a.departures.get(&None).copied().unwrap_or(0),
                food(&sim, Some(id)),
                threshed,
                declared,
                field_kg,
                home_kg,
                if alive { "" } else { " [no longer a settlement]" },
            );
            before.insert(
                id,
                Before {
                    people,
                    threshing_kg: threshing,
                },
            );
        }
        let pop = sim.people();
        let within = |t: SimTime| from <= t && t < to;
        let born = pop.records.values().filter(|r| within(r.born)).count();
        let died = pop
            .records
            .values()
            .filter(|r| r.died.is_some_and(|(d, _)| within(d)))
            .count();
        let left = pop
            .records
            .values()
            .filter(|r| r.left.is_some_and(within))
            .count();
        let living = pop.living() as u32;
        let (field_kg, home_kg) = sheaves(&sim, None);
        let unheld = sheaves_unheld(&sim);
        println!(
            "{:<width$} {:>4} ({:+}) in {:>3} hh | born {born} died {died}{} left the map {left}, \
             came from off it {from_off} | {} | harvests in {:.0} kg, sheaves {:.0} at the field \
             + {:.0} at home{}{}",
            "WORLD",
            living,
            i64::from(living) - i64::from(world_before),
            households(&sim, None),
            causes(&sim, None, from, to),
            food(&sim, None),
            harvests_in.values().sum::<f64>() + 0.0,
            field_kg,
            home_kg,
            if unheld > 0.0 {
                format!(" (and {unheld:.0} on fields of households in no settlement)")
            } else {
                String::new()
            },
            if hidden > 0 {
                format!("; {hidden} empty settlement(s) not shown")
            } else {
                String::new()
            },
        );
        let now = pop.giving_up_tally;
        print_giving_up(&tally, &now, &pulled);
        tally = now;
        pulled = PulledSeen::default();
        world_before = living;
        from = to;
    }
    Ok(())
}

/// Households with members in settlement `s` (none: the world's).
fn households(sim: &Sim, s: Option<PermanentId>) -> usize {
    sim.people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty() && (s.is_none() || h.settlement == s))
        .count()
}

/// " [starvation 3, disease 1]": the deaths from `from` up to `to` by cause, of residents of `s`
/// (none: everyone), where they lived when they died; empty when nobody died.
fn causes(sim: &Sim, s: Option<PermanentId>, from: SimTime, to: SimTime) -> String {
    let mut by: BTreeMap<&'static str, u32> = BTreeMap::new();
    for r in sim.people().records.values() {
        let Some((d, cause)) = r.died else {
            continue;
        };
        if !(from <= d && d < to) {
            continue;
        }
        let home = r
            .residence
            .iter()
            .take_while(|x| x.since <= d)
            .last()
            .and_then(|x| x.settlement);
        if s.is_some() && home != s {
            continue;
        }
        *by.entry(cause.key()).or_default() += 1;
    }
    if by.is_empty() {
        return String::new();
    }
    // Starvation and disease first, the rest after.
    let mut parts = Vec::new();
    for c in [Cause::Starvation, Cause::Disease] {
        if let Some(n) = by.remove(c.key()) {
            parts.push(format!("{} {n}", c.key()));
        }
    }
    parts.extend(by.into_iter().map(|(k, n)| format!("{k} {n}")));
    format!(" [{}]", parts.join(", "))
}

/// "food 3210 kg, 1.9 Mcal a head, 9.5 days": food in the stores of `s`'s households (none:
/// everyone's), as `stores_now` reads them.
fn food(sim: &Sim, s: Option<PermanentId>) -> String {
    let goods = &sim.rules().catalog.goods;
    let params = &sim.rules().people;
    let now = sim.now();
    let (mut kg, mut kcal, mut members) = (0.0, 0.0, 0usize);
    for (_, h) in sim.people().households.iter() {
        if h.members.is_empty() || (s.is_some() && h.settlement != s) {
            continue;
        }
        members += h.members.len();
        for (g, amount) in stores_now(h, now, params, goods).into_iter().enumerate() {
            let Some(def) = goods.get(g) else {
                continue;
            };
            if def.purpose == GoodUse::Food && amount > 0.0 {
                kg += amount;
                kcal += amount * def.kcal_per_kg;
            }
        }
    }
    if members == 0 {
        return format!("food {kg:.0} kg, nobody to eat it");
    }
    let head = kcal / members as f64;
    format!(
        "food {kg:.0} kg, {:.1} Mcal a head, {:.1} days",
        head / 1000.0,
        head / params.household.daily_kcal_per_person.max(1.0),
    )
}

/// Grain reaped and not yet threshed on the fields of `s`'s households (none: the fields of
/// every household in a settlement), kilograms: lying at the field, and carried home.
fn sheaves(sim: &Sim, s: Option<PermanentId>) -> (f64, f64) {
    let pop = sim.people();
    sim.land()
        .fields
        .iter()
        .filter(|f| {
            let home = pop.household(f.household).and_then(|h| h.settlement);
            home.is_some() && (s.is_none() || home == s)
        })
        .fold((0.0, 0.0), |(a, b), f| {
            (a + f64::from(f.sheaves_kg), b + f64::from(f.home_kg))
        })
}

/// Grain reaped and not yet threshed on fields whose household is in no settlement (gone,
/// or left the map), kilograms: lying at the field and carried home, together.
fn sheaves_unheld(sim: &Sim) -> f64 {
    let pop = sim.people();
    sim.land()
        .fields
        .iter()
        .filter(|f| pop.household(f.household).and_then(|h| h.settlement).is_none())
        .map(|f| f64::from(f.unthreshed_kg()))
        .sum::<f64>()
        + 0.0
}

/// The harvests declared in since the last call, kilograms by settlement.
fn harvests_in(sim: &Sim, seq: &mut u64) -> BTreeMap<PermanentId, f64> {
    let mut out = BTreeMap::new();
    let chronicle = &sim.people().chronicle;
    for e in chronicle.iter().rev().take_while(|e| e.seq > *seq) {
        if e.kind == ChronicleKind::HarvestIn
            && let Some(s) = e.settlement
        {
            *out.entry(s).or_default() += e.number;
        }
    }
    if let Some(last) = chronicle.last() {
        *seq = (*seq).max(last.seq);
    }
    out
}

/// Counts the vehicles of the moves decided since the last poll, as they were decided
/// (`PendingMove::pulled`).
fn poll_moves(sim: &Sim, seen: &mut BTreeSet<(PermanentId, i64)>, out: &mut PulledSeen) {
    let land = sim.land();
    for (&h, m) in &sim.people().moves {
        if !seen.insert((h, m.day)) {
            continue;
        }
        match m.to {
            MoveTo::Settlement(_) => out.to_place += 1,
            MoveTo::Exit(_) => out.to_exit += 1,
        }
        if m.pulled.is_empty() {
            continue;
        }
        out.with_vehicles += 1;
        for p in &m.pulled {
            if land.boats.of(h).any(|b| b.id == p.vehicle) {
                out.boats += 1;
            } else if land.carts.of(h).any(|b| b.id == p.vehicle) {
                out.carts += 1;
            } else {
                out.unknown += 1;
            }
        }
    }
}

fn print_giving_up(a: &GivingUpTally, b: &GivingUpTally, p: &PulledSeen) {
    let d = |x: u64, y: u64| y.saturating_sub(x);
    println!(
        "  giving up: {} reconsidered ({} on the outlook alone); {} stayed ({} trapped, {} \
         knowing nowhere); chose {} a place, {} an exit, {} held by the bound; {} moved, {} left \
         the map, {} turned back; {:.0} kg abandoned",
        d(a.reconsidered, b.reconsidered),
        d(a.on_outlook, b.on_outlook),
        d(a.stayed, b.stayed),
        d(a.trapped, b.trapped),
        d(a.trapped_unaware, b.trapped_unaware),
        d(a.chose_move, b.chose_move),
        d(a.chose_exit, b.chose_exit),
        d(a.held_by_bound, b.held_by_bound),
        d(a.moved, b.moved),
        d(a.left_map, b.left_map),
        d(a.turned_back, b.turned_back),
        b.abandoned_kg - a.abandoned_kg,
    );
    let (sa, sb) = (&a.screened, &b.screened);
    let mut reasons = [
        ("carrying", d(sa.carry, sb.carry)),
        ("provisions", d(sa.provisions, sb.provisions)),
        ("water", d(sa.water, sb.water)),
        ("route", d(sa.route, sb.route)),
        ("walkers", d(sa.walkers, sb.walkers)),
        ("collapse", d(sa.collapse, sb.collapse)),
    ];
    reasons.sort_by(|x, y| y.1.cmp(&x.1));
    let reasons: Vec<String> = reasons
        .iter()
        .filter(|r| r.1 > 0)
        .map(|(k, n)| format!("{k} {n}"))
        .collect();
    println!(
        "  plans: {} weighed, {} screened out{}; {} exits held back, {} survival-dropped",
        d(a.plans, b.plans),
        d(a.screened_out, b.screened_out),
        if reasons.is_empty() {
            String::new()
        } else {
            format!(" ({})", reasons.join(", "))
        },
        d(a.exits_held_back, b.exits_held_back),
        d(a.survival_dropped, b.survival_dropped),
    );
    println!(
        "  moves decided: {} to a place, {} to an exit; {} pulling vehicles: {} boats, {} carts{}",
        p.to_place,
        p.to_exit,
        p.with_vehicles,
        p.boats,
        p.carts,
        if p.unknown > 0 {
            format!(", {} not found among the household's", p.unknown)
        } else {
            String::new()
        },
    );
}
