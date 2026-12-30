//! How fast a village of a given size lives (M3a slice L): founds a band of `--people` (beyond the
//! content's band limits if asked; the content itself is not changed), then lives `--days` days at
//! full detail and prints the wall time per simulated day, in windows, with the village's size.
//!
//! ```sh
//! cargo run --release -p civ-sim --example bench_village -- --people 200 --days 30
//! ```
//!
//! Every world is made with one fixed identity, so a seed lives the same life each run (an
//! identity orders the events of an instant); compare seeds, or profile one (for example under `valgrind --tool=callgrind --toggle-collect='*advance_minutes*'`).
//! `--save-to DIR` saves the world when the days are lived, and `--load FILE` lives on from a
//! save instead of making a world, so a profile can start in the middle of a year. Days after
//! `--profile-after N` are lived through `profiled_day`, for
//! `valgrind --tool=callgrind --toggle-collect='*profiled_day*'` to measure them alone.
//! `--digest` prints a digest of every section a save would hold, to check that a change meant
//! to make the engine faster leaves what happens exactly as it was. `--families N` sends N
//! families to the village once it is founded, in groups as the observer's god tool sends them.
//! `--max` lives the days at Max, in Accelerated mode from the first midnight with the
//! approximations it declares (ADR-0011 §4); `--exact` with it switches them off, and `--only
//! leisure` or `--only view` keeps one. `--digest` also prints how people spent their time.
//! `--groups N` founds N groups of `--people` each, their sites chosen together (ADR-0018 §6);
//! `--known` has them know where each other camped. `--stop-trade` stops purchases between
//! settlements (the twin harness, ADR-0019 §8), `--every-adult` switches the notables' tier off
//! (every adult weighs moves at each review), `--participation N` gives each member a periodic
//! turn at one review in N under the tier (both settings, never saved), and `--no-sights` has
//! nobody note the buildings they see in other settlements (M5b slice AR). Each settlement's
//! residents, plots, footprint and home plots are printed at the end (M8c slice CX). `--household
//! N` makes the last N settlements household-resolved and lives to the next midnight before the
//! measured days, so each measured day is a whole household day (M9b slice DJ); `--save-to` also
//! prints each save section's bytes a person. `--turnout` prints, for each household-resolved
//! settlement, how many of its body had heard of each gathering and how many came, then every
//! polity's laws by how they ended, the polity and word sections' bytes and each weekly review's time
//! (LAWS1, `docs/briefs/wave-g-prep.md`). `--parts` prints what the polity section of a save is made
//! of: who stood where, who knows each law (and how many of those rows are of people no more), the
//! laws themselves, and elections by part, each for what is new and what is over two years old (L10,
//! `docs/briefs/wave-f-prep.md`); with `--load FILE --days 0` it reads one save. `--mill KW` gives the first household of each settlement a
//! ready water wheel of that power at its home, turning whatever the river (slice B29); `--digest`
//! prints the trips its neighbours made to it. Measure speed with `--release`: the simcheck
//! profile's debug checks scan whole tables.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

use civ_agents::polity::Outcome;
use civ_core::PermanentId;
use civ_core::laps::{self, Listener};
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

struct Args {
    people: u32,
    days: u32,
    seed: u64,
    size: u32,
    regime: String,
    window: u32,
    save_to: Option<String>,
    load: Option<String>,
    profile_after: u32,
    digest: bool,
    families: u32,
    max: bool,
    exact: bool,
    only: String,
    groups: u32,
    household: usize,
    known: bool,
    stop_trade: bool,
    no_sights: bool,
    every_adult: bool,
    participation: u32,
    turnout: bool,
    parts: bool,
    mill: f64,
}

fn args() -> Args {
    let mut a = Args {
        people: 200,
        days: 30,
        seed: 2,
        size: 768,
        regime: String::new(),
        window: 10,
        save_to: None,
        load: None,
        profile_after: 0,
        digest: false,
        families: 0,
        max: false,
        exact: false,
        only: String::new(),
        groups: 1,
        household: 0,
        known: false,
        stop_trade: false,
        no_sights: false,
        every_adult: false,
        participation: civ_agents::DEFAULT_PARTICIPATION_EVERY,
        turnout: false,
        parts: false,
        mill: 0.0,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        if flag == "--digest" {
            a.digest = true;
            continue;
        }
        if flag == "--turnout" {
            a.turnout = true;
            continue;
        }
        if flag == "--parts" {
            a.parts = true;
            continue;
        }
        if flag == "--max" {
            a.max = true;
            continue;
        }
        if flag == "--exact" {
            a.exact = true;
            continue;
        }
        if flag == "--known" {
            a.known = true;
            continue;
        }
        if flag == "--stop-trade" {
            a.stop_trade = true;
            continue;
        }
        // Nobody notes buildings seen elsewhere (M5b slice AR): the content's `seen_most` 0.
        if flag == "--no-sights" {
            a.no_sights = true;
            continue;
        }
        // The notables' tier off: every adult weighs moves at each review (ADR-0014 §4).
        if flag == "--every-adult" {
            a.every_adult = true;
            continue;
        }
        let value = it.next().unwrap_or_default();
        match flag.as_str() {
            "--people" => a.people = value.parse().expect("--people N"),
            "--days" => a.days = value.parse().expect("--days N"),
            "--seed" => a.seed = value.parse().expect("--seed N"),
            "--size" => a.size = value.parse().expect("--size CELLS"),
            "--regime" => a.regime = value,
            "--window" => a.window = value.parse().expect("--window DAYS"),
            "--save-to" => a.save_to = Some(value),
            "--load" => a.load = Some(value),
            "--profile-after" => a.profile_after = value.parse().expect("--profile-after DAYS"),
            "--families" => a.families = value.parse().expect("--families N"),
            "--only" => a.only = value,
            "--groups" => a.groups = value.parse().expect("--groups N"),
            // The last N settlements household-resolved (M9a slice DF, ADR-0032 §1).
            "--household" => a.household = value.parse().expect("--household N"),
            // A ready water wheel for the first household of each settlement (slice B29).
            "--mill" => a.mill = value.parse().expect("--mill KW"),
            // Periodic participation under the tier: each member weighs at one review in N.
            "--participation" => a.participation = value.parse().expect("--participation N"),
            other => panic!("unknown flag {other}"),
        }
    }
    a
}

/// Processor seconds this thread has used, and every thread's (Linux; 0 elsewhere): what a change
/// is judged by where other work shares the machine.
fn processor_s() -> (f64, f64) {
    let ns = |path: &str| -> Option<f64> {
        let line = std::fs::read_to_string(path).ok()?;
        line.split_whitespace().next()?.parse().ok()
    };
    // `/proc/self/stat`: the 14th and 15th fields, in hundredths of a second, after the name.
    let all = std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|s| {
            let rest = s.rsplit_once(')')?.1;
            let mut f = rest.split_whitespace().skip(11);
            let mut next = || f.next()?.parse::<f64>().ok();
            Some((next()? + next()?) / 100.0)
        });
    (
        ns("/proc/thread-self/schedstat").unwrap_or(0.0) / 1e9,
        all.unwrap_or(0.0),
    )
}

/// The processor time and the finding of ways ([`civ_world::nav::route_work`]) of the last `days`
/// days, since `from` was read.
fn print_work(head: &str, from: (civ_world::nav::RouteWork, (f64, f64)), days: u32) {
    let ways = civ_world::nav::route_work().since(from.0);
    let (own, all) = processor_s();
    let days = f64::from(days.max(1));
    println!(
        "{head}processor {:.0} ms a day on this thread, {:.0} on the others; {ways:?}",
        (own - from.1.0) * 1000.0 / days,
        ((all - from.1.1) - (own - from.1.0)).max(0.0) * 1000.0 / days,
    );
}

/// When the kernel last named a step, and how long each weekly review took, in milliseconds.
static REVIEWS: Mutex<(Option<Instant>, Vec<f64>)> = Mutex::new((None, Vec::new()));

/// A step's end, told to `--turnout`: only the weekly review's time is kept.
fn lap(name: &'static str) {
    let mut kept = REVIEWS.lock().expect("one thread lives the world");
    let now = Instant::now();
    if name == "polity_day: review"
        && let Some(since) = kept.0
    {
        kept.1.push((now - since).as_secs_f64() * 1000.0);
    }
    kept.0 = Some(now);
}

/// One gathering of a household-resolved day, as it stood when the day had been lived.
struct Sat {
    settlement: PermanentId,
    /// The members of the body, those of them who had heard by the midnight before (their
    /// households tell them after it), those who had by the end of its evening, and those who came.
    body: usize,
    told: usize,
    heard: usize,
    came: usize,
}

/// The gatherings of household-resolved settlements that sit `ahead` days from now: 0 for those
/// that sat in the day just lived.
fn sitting(sim: &Sim, ahead: i64) -> Vec<Sat> {
    let (pop, today) = (sim.people(), sim.now().day_index() + ahead);
    let word = &pop.word;
    let mut out = Vec::new();
    for (i, p) in pop.polities.iter().enumerate() {
        let Some(g) = p.gathering.as_ref().filter(|g| g.day == today) else {
            continue;
        };
        if !sim.household_resolved().contains(&p.settlement) {
            continue;
        }
        let body = pop.body_members(&sim.land().fields, i, sim.now(), &sim.rules().people);
        let claim = word.gathering(p.settlement, g.day);
        out.push(Sat {
            settlement: p.settlement,
            body: body.len(),
            told: 0,
            heard: body
                .iter()
                .filter(|m| claim.is_some_and(|c| word.has_heard(m.0, c)))
                .count(),
            came: g.present.len(),
        });
    }
    out
}

/// What `--turnout` prints: `sat` is every gathering of the days lived since `from`.
fn print_turnout(sim: &Sim, sat: &[Sat], from: civ_core::time::SimTime) {
    let years = (sim.now().minutes() - from.minutes()) as f64 / (365 * MINUTES_PER_DAY) as f64;
    for s in &sim.land().settlements {
        let of: Vec<&Sat> = sat.iter().filter(|x| x.settlement == s.id).collect();
        if !of.is_empty() {
            let n = of.len() as f64;
            let mean = |f: fn(&Sat) -> usize| of.iter().map(|x| f(x)).sum::<usize>() as f64 / n;
            let (body, heard, came) = (mean(|x| x.body), mean(|x| x.heard), mean(|x| x.came));
            let told = mean(|x| x.told);
            println!(
                "turnout of {} by household: {} gatherings; body {body:.1}, heard the \
                 day before {told:.1} and by its end {heard:.1}, came {came:.1} ({:.0} % of the body, {:.0} % of those who heard); nobody came \
                 to {}",
                s.name,
                of.len(),
                100.0 * came / body.max(1e-9),
                100.0 * came / heard.max(1e-9),
                of.iter().filter(|x| x.came == 0).count()
            );
            let each: Vec<String> = of
                .iter()
                .take(12)
                .map(|x| format!("{}/{}/{}/{}", x.came, x.told, x.heard, x.body))
                .collect();
            println!(
                "  the first, came/told before/heard/body: {}",
                each.join(" ")
            );
        }
        for p in sim
            .people()
            .polities
            .iter()
            .filter(|p| p.settlement == s.id)
        {
            let laws: Vec<_> = p
                .laws
                .iter()
                .filter(|l| l.decided.is_some_and(|t| t.minutes() > from.minutes()))
                .collect();
            let ended = |o: Outcome| laws.iter().filter(|l| l.outcome == Some(o)).count();
            println!(
                "laws of {}: {} decided ({:.1} a year), {} passed, {} turned down, {} tied, {} \
                 without a quorum; {} stances in all; {} people",
                s.name,
                laws.len(),
                laws.len() as f64 / years.max(1e-9),
                ended(Outcome::Passed),
                ended(Outcome::Failed),
                ended(Outcome::Tied),
                ended(Outcome::NoQuorum),
                laws.iter().map(|l| l.stances.len()).sum::<usize>(),
                sim.people().residents(s.id)
            );
        }
    }
    // What the save holds in all, in the polities and in word of mouth, and what that word is of:
    // word of who stands in a town's election was once most of it.
    let sections = persist::encode_sections(sim);
    let bytes = |tag: &str| -> usize {
        let of = sections.iter().filter(|x| x.tag.to_string() == tag);
        of.map(|x| x.bytes.len()).sum()
    };
    println!(
        "polity section: {} bytes; word section: {} bytes; every section: {} bytes, uncompressed",
        bytes("polity"),
        bytes("word"),
        sections.iter().map(|x| x.bytes.len()).sum::<usize>()
    );
    print_word(sim);
    let mut ms = REVIEWS.lock().expect("one thread").1.clone();
    let each: Vec<String> = ms.iter().map(|x| format!("{x:.0}")).collect();
    ms.sort_by(f64::total_cmp);
    println!(
        "weekly reviews: {}; median {:.1} ms, slowest {:.1} ms; in order: {}",
        ms.len(),
        ms.get(ms.len() / 2).copied().unwrap_or(0.0),
        ms.last().copied().unwrap_or(0.0),
        each.join(" ")
    );
}

/// Days after which `--parts` calls a decision old: past every window a rule looks back over.
const OLD_DAYS: i64 = 732;

/// The bytes of a vector of a save, its length with it; none for an absent one.
fn vector_bytes<T>(v: Option<civ_schema::flatbuffers::Vector<'_, T>>) -> usize {
    v.map_or(0, |v| 4 + v.bytes().len())
}

/// What the polity section of a save made now is made of (L10): rows and bytes of each part, for
/// laws and elections by whether they still run or were decided lately, and of the old ones. The
/// bytes of tables are their own and the offset that names them; what is left over (the lists the
/// laws' works keep, stores, the padding) is printed as the rest.
fn print_polity_parts(sim: &Sim) {
    use civ_schema::{flatbuffers, save};
    let sections = persist::encode_sections(sim);
    let Some(polity) = sections.iter().find(|x| x.tag.to_string() == "polity") else {
        return;
    };
    let opts = flatbuffers::VerifierOptions {
        max_tables: (polity.bytes.len() / 4).max(1_000_000),
        ..flatbuffers::VerifierOptions::default()
    };
    let root = flatbuffers::root_with_opts::<save::Polities>(&opts, &polity.bytes)
        .expect("the polity section decodes");
    let today = sim.now().day_index();
    let mut parts: BTreeMap<(&str, &str), (usize, usize)> = BTreeMap::new();
    let mut add = |age: &'static str, part: &'static str, rows: usize, bytes: usize| {
        let x = parts.entry((part, age)).or_default();
        x.0 += rows;
        x.1 += bytes;
    };
    let gone =
        |raw: u64| PermanentId::from_raw(raw).is_none_or(|p| sim.people().person(p).is_none());
    let mut known_of_gone = 0;
    for p in root.polities().iter().flatten() {
        let old = p.old_laws().into_iter().flatten();
        for l in p.laws().into_iter().flatten().chain(old) {
            let decided = civ_core::time::SimTime::from_minutes(l.decided_at()).day_index();
            // Proposed (0) and in force (1) are not over, whenever they were decided.
            let age = if l.status() <= 1 {
                "standing"
            } else if today - decided <= OLD_DAYS {
                "ended, decided lately"
            } else {
                "ended, old"
            };
            let table = l._tab.vtable().object_inline_num_bytes() + 4;
            add(age, "laws", 1, table);
            let stances = vector_bytes(l.stances())
                + vector_bytes(l.stance_opinions())
                + vector_bytes(l.stance_values())
                + vector_bytes(l.stance_views())
                + vector_bytes(l.stance_owed());
            add(
                age,
                "laws: who stood where",
                l.stances().map_or(0, |v| v.len()),
                stances,
            );
            let known = l.known().map_or(0, |v| v.len());
            add(age, "laws: who knows them", known, vector_bytes(l.known()));
            known_of_gone += l
                .known()
                .iter()
                .flatten()
                .filter(|k| gone(k.person()))
                .count();
        }
        for e in p.elections().iter().flatten() {
            let age = if e.ended() < 0 {
                "standing"
            } else if today - e.ended() <= OLD_DAYS {
                "ended, decided lately"
            } else {
                "ended, old"
            };
            let table = e._tab.vtable().object_inline_num_bytes() + 4;
            add(age, "elections", 1, table);
            let considered = e.considered().map_or(0, |v| v.len());
            add(
                age,
                "elections: who thought of standing",
                considered,
                vector_bytes(e.considered()),
            );
            let ballots = e
                .ballots()
                .iter()
                .flatten()
                .map(|b| b._tab.vtable().object_inline_num_bytes() + 4 + vector_bytes(b.named()))
                .sum::<usize>();
            add(
                age,
                "elections: ballots",
                e.ballots().map_or(0, |v| v.len()),
                ballots,
            );
            let slates = e
                .endorsements()
                .iter()
                .flatten()
                .map(|b| b._tab.vtable().object_inline_num_bytes() + 4 + vector_bytes(b.named()))
                .sum::<usize>();
            add(
                age,
                "elections: positions, slates and alliances",
                e.positions().map_or(0, |v| v.len()) + e.endorsements().map_or(0, |v| v.len()),
                vector_bytes(e.positions()) + slates + vector_bytes(e.alliances()),
            );
            add(
                age,
                "elections: who stood, the count and the seated",
                e.candidates().map_or(0, |v| v.len()),
                vector_bytes(e.candidates())
                    + vector_bytes(e.candidate_districts())
                    + vector_bytes(e.totals())
                    + vector_bytes(e.winners())
                    + vector_bytes(e.districts()),
            );
        }
    }
    let all = polity.bytes.len();
    let share = |b: usize| 100.0 * b as f64 / all.max(1) as f64;
    println!(
        "the polity section by part, day {today}, {} people: {all} bytes, uncompressed",
        sim.people().living()
    );
    let told: usize = parts.values().map(|x| x.1).sum();
    for ((part, age), (rows, bytes)) in &parts {
        println!(
            "  {part}, {age}: {rows} rows, {bytes} bytes ({:.1} %)",
            share(*bytes)
        );
    }
    let rest = all.saturating_sub(told);
    println!("  the rest: {rest} bytes ({:.1} %)", share(rest));
    println!("  rows of people no more among those who know a law: {known_of_gone}");
}

/// Word of mouth as it stands: how many hearings of how many claims, by kind.
fn print_word(sim: &Sim) {
    let word = &sim.people().word;
    let mut by: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for c in &word.claims {
        by.entry(format!("{:?}", c.kind)).or_default().0 += 1;
    }
    for h in word.heard.iter() {
        if let Some(c) = word.claim(h.claim) {
            by.entry(format!("{:?}", c.kind)).or_default().1 += 1;
        }
    }
    let each: Vec<String> = by
        .iter()
        .map(|(kind, (claims, heard))| format!("{kind} {heard} of {claims}"))
        .collect();
    println!("hearings of claims, by kind: {}", each.join(", "));
}

/// One simulated day, where a profiler can see it alone.
#[inline(never)]
fn profiled_day(sim: &mut Sim) {
    sim.advance_minutes(MINUTES_PER_DAY)
        .expect("the world lives on");
}

/// Gives the first household of each settlement a ready wheel of `kw` kilowatts at its home, on
/// the reach that carries most, with its race at that power.
fn give_mills(sim: &mut Sim, kw: f64) {
    let wheel = sim.rules().catalog.good_index("core:good/water_wheel");
    let wheel = wheel.expect("the content has a water wheel");
    let flows = &sim.land().reach_discharges;
    let reach = (0..flows.len()).max_by(|&a, &b| flows[a].total_cmp(&flows[b]));
    let reach = reach.expect("a river") as u32;
    let mut given = std::collections::BTreeSet::new();
    let owners: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| !x.members.is_empty() && given.insert(x.settlement))
        .map(|(_, x)| (x.id, x.home))
        .collect();
    for (owner, home) in owners {
        let id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.installations.push(civ_land::power::Installation {
            id,
            reach,
            at: [f64::from(home.0), f64::from(home.1)],
            head_m: 2.0,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: kw,
            owner,
            building: None,
        });
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == owner {
                x.stores.resize(x.stores.len().max(wheel + 1), 0.0);
                x.stores[wheel] = 1.0;
            }
        }
    }
}

fn main() {
    let a = args();
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let mut content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let band = &mut content.people.params.band;
    band.max_size = band.max_size.max(a.people);
    band.min_size = band.min_size.min(a.people);
    if a.no_sights {
        content.people.params.style.seen_most = 0;
    }
    let started = Instant::now();
    let mut sim = match &a.load {
        Some(file) => persist::load(Path::new(file), &content).expect("the save loads"),
        None => Sim::create_for_tests(
            &NewWorld {
                name: "Bench".to_owned(),
                seed: a.seed,
                preset_id: content.default_preset().id.clone(),
                size_cells: a.size,
                band_size: a.people,
                neighbours: vec![a.people; a.groups.saturating_sub(1) as usize],
                neighbours_known: a.known,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: a.regime.clone(),
            },
            &content,
            [7; 16],
        )
        .expect("the world generates"),
    };
    if let Some(problem) = sim.founding_problem() {
        panic!("the band could not settle: {problem}");
    }
    if a.max {
        sim.set_speed(SPEED_MAX).expect("Max is a speed");
    }
    if a.exact {
        sim.set_approximations(civ_sim::Approximations::NONE);
    }
    if a.stop_trade {
        sim.stop_trade_between(true);
    }
    if a.every_adult {
        sim.set_notable_tier(false);
    }
    sim.set_participation_every(a.participation);
    match a.only.as_str() {
        "" => {}
        "leisure" => sim.set_approximations(civ_sim::Approximations {
            leisure_blocks: true,
            household_view: false,
            views_by_party: false,
        }),
        "view" => sim.set_approximations(civ_sim::Approximations {
            leisure_blocks: false,
            household_view: true,
            views_by_party: true,
        }),
        other => panic!("--only leisure or view, not {other}"),
    }
    if a.mill > 0.0 {
        give_mills(&mut sim, a.mill);
    }
    if a.families > 0 {
        let people = sim.send_families_to_hearth(a.families);
        println!("{} families sent: {people} people came", a.families);
    }
    println!(
        "seed {} on {} cells: {} people in {} households, made in {:.1} s",
        sim.meta().seed,
        sim.map().width,
        sim.people().living(),
        sim.people()
            .households
            .iter()
            .filter(|(_, h)| !h.members.is_empty())
            .count(),
        started.elapsed().as_secs_f64()
    );
    if a.household > 0 {
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        let resolved = all[all.len().saturating_sub(a.household)..].to_vec();
        println!(
            "household-resolved from the next midnight: {} of {} settlements",
            resolved.len(),
            all.len()
        );
        sim.set_household_resolved(resolved);
        // The days measured are whole household days: lived to the next midnight first.
        let to_midnight = (MINUTES_PER_DAY - sim.now().minute_of_day()) % MINUTES_PER_DAY;
        if to_midnight > 0 {
            let t = Instant::now();
            sim.advance_minutes(to_midnight)
                .expect("the world lives on");
            println!(
                "lived to midnight ({to_midnight} minutes) in {:.1} s; {} people, {} fields, {} \
                 buildings; peak memory {}",
                t.elapsed().as_secs_f64(),
                sim.people().living(),
                sim.land().fields.len(),
                sim.land().buildings.len(),
                peak_memory()
            );
        }
    }
    if a.turnout {
        laps::listen(Listener {
            lap,
            event: |_| {},
            begins: || {},
            ends: |_| {},
        });
    }
    let turnout_from = sim.now();
    let mut sat: Vec<Sat> = Vec::new();
    let mut called: Vec<Sat> = Vec::new();
    let lived = Instant::now();
    let mut window = Instant::now();
    let mut window_work = (civ_world::nav::route_work(), processor_s());
    let work_before = window_work;
    let (mut slowest, mut slowest_day) = (0.0f64, 0);
    // Errands to fetch goods to sell at home (M5b slice AQ, step two), as planned: those still
    // waiting at a day's end, by household and day planned (a lower bound: one planned and run
    // within a day is not seen).
    let mut errands: BTreeMap<(u64, i64), String> = BTreeMap::new();
    // Buildings of other settlements people saw (M5b slice AR), as held at a day's end, by person
    // and building; and each settlement's mean taste at the start.
    let mut sights: std::collections::BTreeSet<(u64, u64)> = Default::default();
    let tastes_before = mean_tastes(&sim);
    let lived_from = sim.now().minutes();
    // Each day's wall time, and the cells route searches on this thread expanded (M8a slice CF;
    // the landmarks' own threads are not counted).
    let mut days_ms: Vec<f64> = Vec::with_capacity(a.days as usize);
    let counts_before = sim.people().route_counts;
    let views_before = sim.people().view_counts;
    let hire_before = sim.people().hire_tally();
    for day in 1..=a.days {
        let t = Instant::now();
        if day > a.profile_after && a.profile_after > 0 {
            profiled_day(&mut sim);
        } else {
            sim.advance_minutes(MINUTES_PER_DAY)
                .expect("the world lives on");
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        days_ms.push(ms);
        if a.turnout {
            let mut today = sitting(&sim, 0);
            for x in &mut today {
                x.told = called
                    .iter()
                    .find(|c| c.settlement == x.settlement)
                    .map_or(0, |c| c.heard);
            }
            sat.extend(today);
            called = sitting(&sim, 1);
        }
        if a.digest {
            for (p, list) in &sim.people().seen_away {
                sights.extend(list.iter().map(|b| (p.get(), b.get())));
            }
            for (h, e) in &sim.people().reports.errands {
                errands
                    .entry((h.get(), e.day))
                    .or_insert_with(|| sim.rules().catalog.goods[usize::from(e.good)].id.clone());
            }
        }
        if ms > slowest {
            (slowest, slowest_day) = (ms, day);
        }
        if day % a.window == 0 || day == a.days {
            let n = (day - 1) % a.window + 1;
            println!(
                "days {:>4}-{:<4} {:>8.1} ms a day; {} people, {} fields, {} buildings",
                day + 1 - n,
                day,
                window.elapsed().as_secs_f64() * 1000.0 / f64::from(n),
                sim.people().living(),
                sim.land().fields.len(),
                sim.land().buildings.len(),
            );
            print_work("    ", window_work, n);
            window = Instant::now();
            window_work = (civ_world::nav::route_work(), processor_s());
        }
    }
    let total = lived.elapsed().as_secs_f64();
    if a.turnout {
        print_turnout(&sim, &sat, turnout_from);
    }
    if a.parts {
        print_polity_parts(&sim);
    }
    if a.digest {
        use std::hash::{DefaultHasher, Hash, Hasher};
        for section in persist::encode_sections(&sim) {
            let mut h = DefaultHasher::new();
            section.bytes.hash(&mut h);
            println!(
                "digest {} {} {:016x}",
                section.tag,
                section.index,
                h.finish()
            );
        }
    }
    if a.digest {
        // Field work given since the world began, by task (own and hired), and the carrying of
        // sheaves home (2026-11-30): what its loads took and what was lost at the field.
        let m = &sim.people().margins;
        let mut line = String::from("field work, hours given:");
        for (t, h) in civ_land::FieldTask::ALL.iter().zip(&m.field_h) {
            line.push_str(&format!(" {} {h:.1}", t.name()));
        }
        println!(
            "{line}; carrying took {:.1} h for {:.1} kg of grain; {:.1} kg lost in sheaves at the \
             field",
            m.carried_h, m.carried_kg, m.sheaves_lost_kg
        );
        // Ovens and the hearth's keep (the cooking-fuel brief's §3.6 (a) count): counters, never
        // saved, read by no decision.
        let (knowing, standing) = sim.people().ovens_now(&sim.rules().catalog);
        let o = &sim.people().ovens;
        println!(
            "ovens and the keep: {knowing} households know how to build one, {standing} standing; \
             waits ended {:?} days, {} open, {} with the household gone; the keep held back the \
             wood at {} weighings ({} not begun, {} cut short) by {} households",
            o.waits,
            o.waiting.len(),
            o.gone,
            o.not_begun + o.cut_short,
            o.not_begun,
            o.cut_short,
            o.held.len()
        );
        // Prepared ground at its sowing window's close (`docs/briefs/partial-sowing.md`): the
        // fields kept part-sown and the seed lost in ground that lapsed.
        println!(
            "sowing closes: {} fields kept part-sown, {:.3} ha under the shares; {:.3} kg of seed \
             lost in ground that lapsed; lived from day {} to day {}",
            m.sowing_kept,
            m.sowing_kept_ha,
            m.sowing_lapsed_seed_kg,
            lived_from.div_euclid(MINUTES_PER_DAY),
            sim.now().day_index()
        );
    }
    if a.digest {
        // Hours a person-day by what people did (every finished step's minutes).
        let t = &sim.people().time_use;
        let total: f64 = t.work.iter().sum::<f64>() + t.walking + t.waiting;
        let h = |m: f64| 24.0 * m / total.max(1.0);
        let mut line = String::from("time use, hours a person-day:");
        for (b, m) in civ_agents::Behavior::ALL.iter().zip(&t.work) {
            if *m > 0.0 {
                line.push_str(&format!(" {} {:.3}", b.name(), h(*m)));
            }
        }
        println!(
            "{line} walking {:.3} waiting {:.3}",
            h(t.walking),
            h(t.waiting)
        );
        // Grain to neighbours' mills (slice B29), each way of living a day apart.
        let trips = &sim.people().mill_trips;
        println!(
            "grain to neighbours' mills: days by the clock, {}; days by household, {}",
            trips[0], trips[1]
        );
        // Visits between settlements (M5a slice AM).
        let (visits, minutes, marriages, moved) = sim
            .people()
            .contacts
            .years
            .values()
            .fold((0u32, 0u64, 0u32, 0u32), |(v, m, w, d), c| {
                (v + c.visits, m + c.minutes, w + c.marriages, d + c.moved)
            });
        let left = sim
            .people()
            .records
            .values()
            .filter(|r| r.left.is_some())
            .count();
        println!(
            "contacts: {visits} visits, {:.0} hours at others' hearths, {marriages} marriages, \
             {moved} people moved between settlements, {left} left the map",
            minutes as f64 / 60.0
        );
        // Crossings wanted across water no walk crosses (the ferry brief, stage 1), by kind.
        {
            let wants = sim.people().wants();
            let half = sim.rules().people.places.use_half_life_days;
            let day = sim.now().day_index();
            let mut kinds = [0.0f64; civ_agents::wants::WantKind::ALL.len()];
            let mut banks = std::collections::BTreeSet::new();
            for (_, w) in wants.all_held(day, half) {
                kinds[usize::from(w.kind.code())] += f64::from(w.wants);
                banks.insert(w.bank);
            }
            let by: Vec<String> = civ_agents::wants::WantKind::ALL
                .iter()
                .zip(kinds)
                .map(|(k, n)| format!("{} {n:.1}", k.word()))
                .collect();
            println!(
                "crossings wanted: {} households at {} near banks, days wanted by kind: {}",
                wants.households.len(),
                banks.len(),
                by.join(", ")
            );
        }
        // Ferrying one's own across (the ferry brief §7.12, stage 2), all years and settlements.
        {
            let f = sim.people().travel.years.values().fold(
                civ_agents::travel::FerryYear::default(),
                |mut a, y| {
                    a.crossings += y.ferry.crossings;
                    a.across_minutes += y.ferry.across_minutes;
                    a.closed_on_holder += y.ferry.closed_on_holder;
                    a.held_dropped += y.ferry.held_dropped;
                    a.no_boat += y.ferry.no_boat;
                    a
                },
            );
            let held = sim.land().boats.holds().count();
            println!(
                "ferrying: {} crossings by households' own boats, {held} boats held now, {} \
                 options dropped for a boat another member held, {} crossings found no boat, {} \
                 found closed on a holder across, {:.1} person-days across ended",
                f.crossings,
                f.held_dropped,
                f.no_boat,
                f.closed_on_holder,
                f.across_minutes / 1440.0
            );
        }
        // Buying between settlements by report (M5b slice AP).
        let pop = sim.people();
        let (bought, missed) = pop.contacts.years.values().fold(
            (0u32, [0u32; civ_agents::reports::Missed::COUNT]),
            |(b, mut m), c| {
                for (x, n) in m.iter_mut().zip(c.missed) {
                    *x += n;
                }
                (b + c.bought, m)
            },
        );
        println!(
            "reports: {} held by {} households; {bought} purchases between settlements, trips \
             that bought nothing: {} sold out, {} terms, {} payment, {} no longer needed",
            pop.reports.held.values().map(Vec::len).sum::<usize>(),
            pop.reports.held.len(),
            missed[0],
            missed[1],
            missed[2],
            missed[3]
        );
        // What the latest trades each market remembers sold to buyers from elsewhere.
        let mut from_elsewhere: BTreeMap<&str, usize> = BTreeMap::new();
        for t in pop
            .markets
            .iter()
            .flat_map(|m| m.recent.iter())
            .filter(|t| t.from.is_some())
        {
            let id = &sim.rules().catalog.goods[usize::from(t.good)].id;
            *from_elsewhere.entry(id.as_str()).or_default() += 1;
        }
        println!("bought by people of other settlements, latest trades: {from_elsewhere:?}");
        // What people carried home from other settlements' markets, all months (ADR-0019 §7).
        let (mut trips, mut walk_h) = (0u32, 0.0f64);
        let mut carried: BTreeMap<&str, f64> = BTreeMap::new();
        for c in pop.convergence.carried.values() {
            trips += c.trips;
            walk_h += f64::from(c.walk_h);
            for &(g, u) in &c.goods {
                let id = &sim.rules().catalog.goods[usize::from(g)].id;
                *carried.entry(id.as_str()).or_default() += f64::from(u);
            }
        }
        println!(
            "carried between settlements: {trips} trips, {walk_h:.0} hours walked, units {carried:?}"
        );
        let mut planned: BTreeMap<&str, usize> = BTreeMap::new();
        for g in errands.values() {
            *planned.entry(g.as_str()).or_default() += 1;
        }
        println!(
            "errands to sell at home seen planned: {} by {} households: {planned:?}",
            errands.len(),
            errands
                .keys()
                .map(|k| k.0)
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        );
        let u = pop.errands_unwalked;
        println!(
            "errands to sell left out as no walk reaches the door today: {} (no route), {} \
             (reach unknown)",
            u.no_route, u.unknown
        );
        // Diffusion through contact (M5b slice AR): what was seen elsewhere, the households whose
        // taste a building elsewhere moved most, and how far apart settlements' tastes are.
        let admired_away = pop
            .households
            .iter()
            .filter(|(_, h)| !h.members.is_empty())
            .filter(|(_, h)| {
                h.admired
                    .and_then(|b| sim.land().buildings.iter().find(|x| x.id == b))
                    .and_then(|b| pop.household(b.household))
                    .is_some_and(|o| o.settlement != h.settlement)
            })
            .count();
        println!(
            "buildings seen elsewhere: {} sightings by {} people of {} buildings; {admired_away} \
             households admire a building elsewhere",
            sights.len(),
            sights
                .iter()
                .map(|s| s.0)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            sights
                .iter()
                .map(|s| s.1)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
        );
        // Techniques known of by sight elsewhere, and the record's arrivals from and losses with
        // another settlement (M5b slice AR, step two).
        let mut seen_of: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, p) in pop.people.iter() {
            for k in &p.knows {
                if matches!(k.source, civ_agents::person::KnowSource::Seen(_)) && !k.known {
                    let id = &sim.rules().catalog.techniques[usize::from(k.technique)].id;
                    *seen_of.entry(id.as_str()).or_default() += 1;
                }
            }
        }
        let (brought, lost_near) = pop.knowledge.iter().filter(|e| e.elsewhere.is_some()).fold(
            (0, 0),
            |(b, l), e| match e.kind {
                civ_agents::knowledge::KnowledgeEventKind::Lost => (b, l + 1),
                _ => (b + 1, l),
            },
        );
        println!(
            "techniques known of by sight elsewhere, people: {seen_of:?}; the record: {brought} \
             brought from another settlement, {lost_near} lost while known where kin or friends live"
        );
        // The record's entries made while the days were lived, by kind and technique.
        let mut made: BTreeMap<String, usize> = BTreeMap::new();
        for e in pop.knowledge.iter().filter(|e| e.at.minutes() > lived_from) {
            let what = match e.kind {
                civ_agents::knowledge::KnowledgeEventKind::Lost => "lost",
                _ => "known",
            };
            let t = &sim.rules().catalog.techniques[usize::from(e.technique)].id;
            let key = format!(
                "{what} {t}{}",
                if e.elsewhere.is_some() {
                    " (elsewhere)"
                } else {
                    ""
                }
            );
            *made.entry(key).or_default() += 1;
        }
        println!("knowledge record entries made: {made:?}");
        if std::env::var_os("BENCH_KNOWLEDGE").is_some() {
            for e in pop.knowledge.iter().filter(|e| e.at.minutes() > lived_from) {
                println!(
                    "  {} settlement {} technique {} person {} {:?} elsewhere {:?}",
                    e.at, e.settlement, e.technique, e.person, e.kind, e.elsewhere
                );
            }
        }
        // Each settlement's way of building on the three clocks (M5b slice AR, step three).
        for x in &sim.land().settlements {
            let words = civ_sim::frames::people::style_clock_words(&sim, x.id);
            if !words.is_empty() {
                println!("style {} ({}): {words}", x.name, x.id);
            }
        }
        let tastes_after = mean_tastes(&sim);
        let keys: Vec<u64> = tastes_after.keys().copied().collect();
        for (i, x) in keys.iter().enumerate() {
            for y in keys.iter().skip(i + 1) {
                let gap = |m: &BTreeMap<u64, [f64; 3]>| {
                    let (Some(a), Some(b)) = (m.get(x), m.get(y)) else {
                        return f64::NAN;
                    };
                    a.iter()
                        .zip(b)
                        .map(|(p, q)| (p - q).powi(2))
                        .sum::<f64>()
                        .sqrt()
                };
                println!(
                    "taste {x}-{y}: mean apart {:.1} at the start, {:.1} at the end \
                     (centidegrees and centimetres)",
                    gap(&tastes_before),
                    gap(&tastes_after)
                );
            }
        }
        // The convergence record (M5b slice AQ): per pair, the goods offered in both and the mean
        // of |log(ask there / ask here)| over them, in the first and last months recorded.
        // By pair: (month, goods offered in both, the mean gap) for each month on record.
        type Months = Vec<(u32, usize, f64)>;
        let mut pairs: BTreeMap<(u64, u64), Months> = BTreeMap::new();
        for (&(month, x, y), gaps) in &pop.convergence.gaps {
            let mean = gaps
                .iter()
                .map(|g| (f64::from(g.ask_h[0]) / f64::from(g.ask_h[1])).ln().abs())
                .sum::<f64>()
                / gaps.len().max(1) as f64;
            pairs
                .entry((x.get(), y.get()))
                .or_default()
                .push((month, gaps.len(), mean));
        }
        for ((x, y), months) in &pairs {
            let first: Vec<String> = months
                .iter()
                .take(3)
                .map(|(m, n, g)| format!("m{m} {n} goods {g:.3}"))
                .collect();
            let last: Vec<String> = months
                .iter()
                .rev()
                .take(3)
                .rev()
                .map(|(m, n, g)| format!("m{m} {n} goods {g:.3}"))
                .collect();
            println!(
                "convergence {x}-{y}: {} months; first {}; last {}",
                months.len(),
                first.join(", "),
                last.join(", ")
            );
        }
        // Ties (ADR-0014): how many, and what last moved them.
        let ties = &sim.people().ties;
        let holders = ties.holders();
        let most = holders.iter().map(|x| ties.of(*x).len()).max().unwrap_or(0);
        let mut by_act = [0usize; civ_agents::ties::ACTS];
        for x in &holders {
            for t in ties.of(*x) {
                if let Some(r) = t.reason {
                    by_act[r.act as usize] += 1;
                }
            }
        }
        let mut line = format!(
            "ties: {} held by {} of {} people ({:.1} each, most {most}), {} let go; reasons:",
            ties.len(),
            holders.len(),
            sim.people().living(),
            ties.len() as f64 / holders.len().max(1) as f64,
            ties.let_go,
        );
        for (act, n) in civ_agents::ties::Act::ALL.iter().zip(by_act) {
            if n > 0 {
                line.push_str(&format!(" {} {n}", act.name()));
            }
        }
        println!("{line}");
        // Standing (ADR-0014 §3-4), as last worked out.
        let table = &sim.people().standing;
        for s in &sim.land().settlements {
            let rows: Vec<_> = table.in_settlement(s.id).collect();
            let esteemed = rows.iter().filter(|r| r.total() > 0.05).count();
            let most = rows.iter().map(|r| r.influence).max().unwrap_or(0);
            let notables: Vec<String> = rows
                .iter()
                .filter(|r| r.notable)
                .map(|r| {
                    format!(
                        "{} (influence {}, esteem {:.1})",
                        sim.people().name_of(r.person),
                        r.influence,
                        r.total()
                    )
                })
                .collect();
            println!(
                "standing of {}: {} adults, {esteemed} esteemed by others, most influence {most}; notables: {}",
                s.name,
                rows.len(),
                notables.join(", ")
            );
        }
    }
    if let Some(dir) = &a.save_to {
        let saves = SaveDir::create(Path::new(dir), civ_schema::SAVE_EXTENSION).expect("save dir");
        let t = Instant::now();
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "bench").expect("saves");
        let bytes = std::fs::metadata(&saved.path).map_or(0, |m| m.len());
        println!(
            "saved {} ({:.1} MB in {:.2} s)",
            saved.path.display(),
            bytes as f64 / 1e6,
            t.elapsed().as_secs_f64()
        );
        // Where the bytes go, before compression, the largest sections first (M9b slice DJ).
        let mut sections: BTreeMap<String, usize> = BTreeMap::new();
        for section in persist::encode_sections(&sim) {
            *sections.entry(section.tag.to_string()).or_default() += section.bytes.len();
        }
        let mut sections: Vec<(String, usize)> = sections.into_iter().collect();
        sections.sort_by_key(|(_, b)| std::cmp::Reverse(*b));
        let living = sim.people().living().max(1) as f64;
        let line: Vec<String> = sections
            .iter()
            .take(12)
            .map(|(tag, b)| {
                format!(
                    "{tag} {:.1} MB ({:.0} B a person)",
                    *b as f64 / 1e6,
                    *b as f64 / living
                )
            })
            .collect();
        println!("save sections, uncompressed: {}", line.join("; "));
    }
    println!(
        "{} days in {:.1} s: {:.1} ms a day on average ({:.1} s a year); slowest day {} at {:.0} ms",
        a.days,
        total,
        total * 1000.0 / f64::from(a.days.max(1)),
        total * 365.0 / f64::from(a.days.max(1)),
        slowest_day,
        slowest
    );
    // The scale line (M8a slice CF, ADR-0028 §1): days at p50, p95 and worst, simulated years a
    // real minute at the mean, route search work and peak memory.
    let mut sorted = days_ms.clone();
    sorted.sort_by(f64::total_cmp);
    let at = |q: f64| {
        sorted
            .get(((sorted.len() as f64 - 1.0) * q).round() as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let mean_s = total / f64::from(a.days.max(1));
    let year = civ_core::time::DAYS_PER_YEAR as f64;
    println!(
        "scale: {} people; day p50 {:.0} ms, p95 {:.0} ms, worst {:.0} ms; {:.4} years a minute \
         ({:.0} s a {}-day year); {:.1} M route cells a day; peak memory {}",
        sim.people().living(),
        at(0.5),
        at(0.95),
        at(1.0),
        60.0 / (mean_s * year).max(1e-9),
        mean_s * year,
        year,
        civ_world::nav::route_work().since(work_before.0).cells as f64
            / 1e6
            / f64::from(a.days.max(1)),
        peak_memory()
    );
    // How densely each settlement lives (M8c slice CX): residents a hectare of its footprint and
    // of its home plots, the dashboard's Land row's denominators.
    for st in &sim.land().settlements {
        let residents = sim.people().residents(st.id);
        let (footprint, homes) = civ_sim::frames::land::ground_ha(&sim, st.id);
        let per = |ha: f64| {
            if ha > 0.0 {
                f64::from(residents) / ha
            } else {
                0.0
            }
        };
        println!(
            "land: {} {residents} residents, {} plots; footprint {footprint:.1} ha ({:.0} a \
             hectare), home plots {homes:.2} ha ({:.0} a hectare)",
            st.name,
            sim.land()
                .plots
                .iter()
                .filter(|p| sim
                    .people()
                    .household(p.household)
                    .and_then(|h| h.settlement)
                    == Some(st.id))
                .count(),
            per(footprint),
            per(homes),
        );
    }
    let counts = sim.people().route_counts;
    let days = f64::from(a.days.max(1));
    println!(
        "routes: {:.0} searches a day; the cache cleared {} times and full {} times",
        civ_world::nav::route_work().since(work_before.0).searches as f64 / days,
        counts.0 - counts_before.0,
        counts.1 - counts_before.1,
    );
    print_work("all days: ", work_before, a.days);
    let views = sim.people().view_counts;
    println!(
        "views: {:.0} decisions a day found their household's view kept, {:.0} found none; \
         every view let go {:.0} times a day",
        (views.0 - views_before.0) as f64 / days,
        (views.1 - views_before.1) as f64 / days,
        (views.2 - views_before.2) as f64 / days,
    );
    // The search for field work (bounded hiring; the brief's §4.2b): what each search worked out
    // and read, and the kept lists of employers it read them from. Counted only, never saved.
    let (h, b) = (sim.people().hire_tally(), hire_before);
    let searches = (h.decisions - b.decisions).max(1) as f64;
    let per = |x: u64, y: u64| (x - y) as f64 / searches;
    println!(
        "hiring: {} searches ({:.0} a day); a search {:.2} offers worked out (most {}, {} at the \
         limit), {:.2} slots, {:.2} passed over, {:.2} reach lookups; contacts {:.2} read, {:.2} \
         within reach, {:.2} weighed; {:.1} employers listed; lists built {} times ({:.0} reach \
         lookups each), read kept {} times",
        h.decisions - b.decisions,
        (h.decisions - b.decisions) as f64 / days,
        per(h.offers, b.offers),
        h.most_offers,
        h.capped - b.capped,
        per(h.slots, b.slots),
        per(h.passed_over, b.passed_over),
        per(h.offer_lookups, b.offer_lookups),
        per(h.contacts_read, b.contacts_read),
        per(h.contacts_eligible, b.contacts_eligible),
        per(h.contacts_weighed, b.contacts_weighed),
        per(h.pool_size, b.pool_size),
        h.pool_builds - b.pool_builds,
        (h.pool_lookups - b.pool_lookups) as f64 / (h.pool_builds - b.pool_builds).max(1) as f64,
        h.pool_reads - b.pool_reads,
    );
}

/// The process's peak resident memory, from `/proc` where there is one.
fn peak_memory() -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .map(|l| l.trim_start_matches("VmHWM:").trim().to_owned())
        })
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Each settlement's mean taste over its households with anyone in them: pitch (centidegrees),
/// eaves (cm) and overhang (cm).
fn mean_tastes(sim: &Sim) -> BTreeMap<u64, [f64; 3]> {
    let mut sum: BTreeMap<u64, ([f64; 3], f64)> = BTreeMap::new();
    for (_, h) in sim.people().households.iter() {
        let Some(s) = h.settlement.filter(|_| !h.members.is_empty()) else {
            continue;
        };
        let e = sum.entry(s.get()).or_default();
        for (x, t) in e.0.iter_mut().zip(h.taste.traits()) {
            *x += f64::from(t);
        }
        e.1 += 1.0;
    }
    sum.into_iter()
        .map(|(s, (t, n))| (s, t.map(|x| x / n)))
        .collect()
}
