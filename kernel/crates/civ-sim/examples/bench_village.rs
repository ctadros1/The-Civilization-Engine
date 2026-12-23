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
//! settlements (the twin harness, ADR-0019 §8), and `--no-sights` has nobody note the buildings
//! they see in other settlements (M5b slice AR). Each settlement's residents, plots, footprint and
//! home plots are printed at the end (M8c slice CX). `--household N` makes the last N settlements
//! household-resolved and lives to the next midnight before the measured days, so each measured
//! day is a whole household day (M9b slice DJ); `--save-to` also prints each save section's bytes
//! a person. Measure speed with `--release`: the simcheck profile's debug checks scan whole tables.
//! `--architecture` reports learned building programs and actual designs at the start and each
//! reporting window, including household stage deficits and economy-wide flows of construction goods.
//! Gathering decisions count construction demand. Completed steps and deposits include all uses
//! of the resource, each in the window where it finished. Trips can straddle two windows.
//! Session counts screen materials against each household's builders before competing tasks,
//! travel or daylight. A stage with zero hours left may still await its completion event.
//! It observes construction without introducing knowledge, goods or buildings.
//! `--earthworks` reports actual earthmoving footprints and camera focuses without changing them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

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
    architecture: bool,
    earthworks: bool,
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
        architecture: false,
        earthworks: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        if flag == "--earthworks" {
            a.earthworks = true;
            continue;
        }
        if flag == "--architecture" {
            a.architecture = true;
            continue;
        }
        if flag == "--digest" {
            a.digest = true;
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
            other => panic!("unknown flag {other}"),
        }
    }
    a
}

/// One simulated day, where a profiler can see it alone.
#[inline(never)]
fn profiled_day(sim: &mut Sim) {
    sim.advance_minutes(MINUTES_PER_DAY)
        .expect("the world lives on");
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
    let lived = Instant::now();
    let mut material_accounts = a
        .architecture
        .then(|| (sim.now().minutes(), sim.people().flows()));
    if a.architecture {
        report_architecture(&sim);
        sim.measure_gathering();
    }
    if a.earthworks {
        report_earthworks(&sim);
    }
    let mut window = Instant::now();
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
    let cells_before = civ_world::nav::cells_searched();
    let searches_before = civ_world::nav::searches();
    let counts_before = sim.people().route_counts;
    let views_before = sim.people().view_counts;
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
            window = Instant::now();
            if a.earthworks {
                report_earthworks(&sim);
            }
            if a.architecture {
                report_architecture(&sim);
                if let Some((minute, before)) = &mut material_accounts {
                    let after = sim.people().flows();
                    report_material_flows(&sim, *minute, before, &after);
                    sim.measure_gathering();
                    *minute = sim.now().minutes();
                    *before = after;
                }
            }
        }
    }
    let total = lived.elapsed().as_secs_f64();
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
        (civ_world::nav::cells_searched() - cells_before) as f64 / 1e6 / f64::from(a.days.max(1)),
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
        (civ_world::nav::searches() - searches_before) as f64 / days,
        counts.0 - counts_before.0,
        counts.1 - counts_before.1,
    );
    let views = sim.people().view_counts;
    println!(
        "views: {:.0} decisions a day found their household's view kept, {:.0} found none; \
         every view let go {:.0} times a day",
        (views.0 - views_before.0) as f64 / days,
        (views.1 - views_before.1) as f64 / days,
        (views.2 - views_before.2) as f64 / days,
    );
}

#[derive(Default)]
struct HouseholdStage {
    sites: usize,
    no_workable_hours: usize,
    no_builder: usize,
    zero_hours: usize,
    below_session: usize,
    session_ready: usize,
    remaining_h: f64,
    workable_h: f64,
    short_kg: BTreeMap<String, f64>,
}

/// Existing earthmoving records, including unworked plans, for native view comparisons.
fn report_earthworks(sim: &Sim) {
    for work in &sim.land().earthworks {
        println!(
            "earthwork minute={} id={} kind={:?} x={:.2} y={:.2} w={:.2} h={:.2} focus_x={:.2} focus_y={:.2} done={:.6} cut_m3={:.6}",
            sim.now().minutes(),
            work.id.get(),
            work.kind,
            f64::from(work.rect.x) / 100.0,
            f64::from(work.rect.y) / 100.0,
            f64::from(work.rect.w) / 100.0,
            f64::from(work.rect.h) / 100.0,
            (f64::from(work.rect.x) + f64::from(work.rect.w) * 0.5) / 100.0,
            (f64::from(work.rect.y) + f64::from(work.rect.h) * 0.5) / 100.0,
            work.done,
            work.cut_m3,
        );
    }
}

/// Current designs and household capabilities, independent of what the observer draws.
fn report_architecture(sim: &Sim) {
    let catalog = &sim.rules().catalog;
    // Cumulative history explains changes in the households that occupy these structures.
    // Comparing snapshots uses recorded causes, without inferring deaths from missing residents.
    let mut deaths = BTreeMap::<&str, usize>::new();
    for record in sim.people().records.values() {
        if let Some((_, cause)) = record.died {
            *deaths.entry(cause.key()).or_default() += 1;
        }
    }
    for (cause, count) in deaths {
        println!(
            "architecture_population minute={} recorded_death_cause={cause} cumulative_deaths={count}",
            sim.now().minutes()
        );
    }
    println!(
        "architecture_population minute={} cumulative_departures={}",
        sim.now().minutes(),
        sim.people()
            .records
            .values()
            .filter(|r| r.left.is_some())
            .count()
    );
    let mut food = Vec::new();
    for (_, household) in sim.people().households.iter() {
        if household.members.is_empty() {
            continue;
        }
        let stores = civ_agents::population::stores_now(
            household,
            sim.now(),
            &sim.rules().people,
            &catalog.goods,
        );
        let daily =
            household.members.len() as f64 * sim.rules().people.household.daily_kcal_per_person;
        food.push((
            household.id,
            civ_agents::person::stock_kcal(&stores, &catalog.goods) / daily.max(1.0),
            civ_agents::person::food_kcal(&stores, &catalog.goods).0 / daily.max(1.0),
        ));
    }
    food.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    println!(
        "architecture_food minute={} households={} under_week={} ready_under_day={} median_stock_days={:.2}",
        sim.now().minutes(),
        food.len(),
        food.iter().filter(|x| x.1 < 7.0).count(),
        food.iter().filter(|x| x.2 < 1.0).count(),
        food.get(food.len() / 2).map_or(0.0, |x| x.1),
    );
    for (household, stock, ready) in food.iter().take(5) {
        println!(
            "architecture_food_household minute={} household={household} stock_days={stock:.2} ready_before_fuel_days={ready:.2}",
            sim.now().minutes()
        );
    }
    for def in &catalog.buildings {
        let know = sim
            .people()
            .households
            .iter()
            .filter(|(_, h)| {
                def.technique.is_none_or(|technique| {
                    h.members
                        .iter()
                        .filter_map(|id| sim.people().person(*id))
                        .any(|person| person.knows(technique))
                })
            })
            .count();
        let (mut count, mut finished, mut ruined, mut floor) = (0, 0, 0, 0.0);
        let mut unfinished_without_household = 0;
        let mut stages = BTreeMap::<civ_grammar::Stage, HouseholdStage>::new();
        for building in sim
            .land()
            .buildings
            .iter()
            .filter(|b| b.spec.program == def.id)
        {
            count += 1;
            finished += usize::from(building.finished());
            ruined += usize::from(!building.standing());
            let Ok(expanded) = civ_grammar::expand(&building.spec, &def.rules) else {
                continue;
            };
            floor += expanded.floor_area_m2;
            if def.use_ == civ_land::PlotUse::Work {
                let firm = building.firm.and_then(|id| sim.people().firm(id));
                let (x, y) = civ_agents::build::centre_m(&building.spec);
                println!(
                    "architecture_workshop minute={} building={} owner={} firm={} roofed={} places={} recent_workers={} idle={} focus_m={x:.2},{y:.2}",
                    sim.now().minutes(),
                    building.id,
                    building.household,
                    building.firm.map_or(0, |id| id.get()),
                    building.roofed(),
                    expanded.work_places,
                    firm.map_or(0, |f| f.at_once(sim.now().day_index())),
                    sim.people().free_workshop(catalog, building),
                );
            }
            if building.polity.is_some() {
                continue;
            }
            if let Some(plan) = sim.people().assess_loft(
                sim.now(),
                &sim.rules().people,
                catalog,
                &sim.rules().land,
                sim.land(),
                building,
            ) {
                let hours: f64 = plan.quote.stages.iter().map(|s| s.labour_h).sum();
                let short = plan.short_kg.iter().fold(0.0, |total, (_, kg)| total + kg);
                println!(
                    "architecture_loft_quote minute={} building={} bay={} storage_kg={:.1} newly_sheltered_kg={:.1} labour_h={hours:.2} short_kg={short:.2} full_margin={:.3} cost_h={:.2} saved_h={:.2} consider={}",
                    sim.now().minutes(),
                    building.id,
                    plan.bay,
                    plan.quote.storage_kg,
                    plan.newly_sheltered_kg,
                    plan.margin,
                    plan.cost_h,
                    plan.saved_h,
                    plan.worth_considering(),
                );
            }
            let Some(stage) = building.stage() else {
                continue;
            };
            let Some(household) = sim.people().household(building.household) else {
                unfinished_without_household += 1;
                continue;
            };
            let work = civ_agents::build::HomeWork::of(building, expanded.stages);
            let stores = civ_agents::population::stores_now(
                household,
                sim.now(),
                &sim.rules().people,
                &catalog.goods,
            );
            let workable = work.workable_h(&work.held_by_slot(def, &stores));
            let summary = stages.entry(stage).or_default();
            summary.sites += 1;
            match sim.people().build_session_available(
                sim.now(),
                &sim.rules().people,
                catalog,
                building,
                &work,
            ) {
                None => summary.no_builder += 1,
                Some(false) if workable <= 0.0 => summary.zero_hours += 1,
                Some(false) => summary.below_session += 1,
                Some(true) => summary.session_ready += 1,
            }
            summary.no_workable_hours += usize::from(workable <= 1e-6);
            summary.remaining_h += work.hours_left(stage);
            summary.workable_h += workable;
            let shortages = work.need_by_good(def, stage, &stores, catalog.goods.len());
            for (good, kg) in catalog.goods.iter().zip(shortages) {
                if kg > 0.0 {
                    *summary.short_kg.entry(good.id.clone()).or_default() += kg;
                }
            }
        }
        println!(
            "architecture minute={} program={} households_knowing={know} buildings={count} finished={finished} ruins={ruined} designed_floor_m2={floor:.1} unfinished_without_household={unfinished_without_household}",
            sim.now().minutes(),
            def.id
        );
        for (stage, summary) in stages {
            let stage = stage.name();
            println!(
                "architecture_work program={} stage={stage} household_sites={} no_workable_hours={} remaining_h={:.2} workable_h={:.2}",
                def.id,
                summary.sites,
                summary.no_workable_hours,
                summary.remaining_h,
                summary.workable_h,
            );
            println!(
                "architecture_sessions program={} stage={stage} no_builder={} zero_hours={} below_session={} session_ready={}",
                def.id,
                summary.no_builder,
                summary.zero_hours,
                summary.below_session,
                summary.session_ready,
            );
            for (good, kg) in summary.short_kg {
                println!(
                    "architecture_shortage program={} stage={stage} good={good} kg={kg:.2}",
                    def.id
                );
            }
        }
        // One reproducible focus per program lets a native observer inspect the reported
        // structure without injecting a demonstration building or dumping a whole city.
        if let Some(building) = sim
            .land()
            .buildings
            .iter()
            .filter(|b| b.spec.program == def.id)
            .min_by_key(|b| b.id)
        {
            let (x, y) = building.spec.footprint.centre();
            println!(
                "architecture_site program={} building={} stage={} focus_x_m={:.2} focus_y_m={:.2}",
                def.id,
                building.id,
                building.stage,
                f64::from(x) / 100.0,
                f64::from(y) / 100.0
            );
        }
    }
}

/// Flows during this reporting window for materials named by actual building designs.
fn report_material_flows(
    sim: &Sim,
    from: i64,
    before: &civ_agents::person::Flows,
    after: &civ_agents::person::Flows,
) {
    use civ_agents::person::Flow;
    let materials: BTreeSet<_> = sim
        .land()
        .buildings
        .iter()
        .flat_map(|b| &b.spec.materials)
        .collect();
    let catalog = &sim.rules().catalog;
    for material in materials {
        let Some(good) = catalog.good_index(material) else {
            continue;
        };
        let change = |flow| after.get(flow, good) - before.get(flow, good);
        println!(
            "construction_material_flow from_minute={from} to_minute={} good={material} gathered_or_harvested_kg={:.2} made_kg={:.2} built_kg={:.2} recipe_input_kg={:.2} spoiled_kg={:.2} hazard_loss_kg={:.2}",
            sim.now().minutes(),
            change(Flow::Got),
            change(Flow::Made),
            change(Flow::Built),
            change(Flow::Used),
            change(Flow::Spoiled),
            change(Flow::Lost),
        );
        for (&method, window) in sim.people().gathering_windows() {
            let activity = &catalog.activities[usize::from(method)];
            let Some(r) = activity.resource else {
                continue;
            };
            let Some(resource) = sim.rules().land.resources.get(r) else {
                continue;
            };
            if resource.good != good {
                continue;
            }
            let excluded = window
                .excluded
                .values()
                .map(|(reason, n)| format!("{reason:?}={n}"))
                .collect::<Vec<_>>()
                .join(" ");
            let alternatives = window
                .alternatives
                .iter()
                .map(|(&i, n)| format!("{}={n}", catalog.activities[usize::from(i)].id))
                .collect::<Vec<_>>()
                .join(" ");
            println!(
                "construction_choices from_minute={from} to_minute={} good={material} method={} offered={} chosen={} excluded=[{excluded}] alternatives=[{alternatives}]",
                sim.now().minutes(),
                activity.id,
                window.offered,
                window.chosen
            );
            println!(
                "gathering_steps from_minute={from} to_minute={} good={material} method={} work_h={:.2} walk_h={:.2} harvests={} empty={} full={} carried_kg={:.2} deliveries={} delivered_kg={:.2} households={}",
                sim.now().minutes(),
                activity.id,
                window.work_min / 60.,
                window.walking_min / 60.,
                window.harvests,
                window.empty,
                window.full,
                window.carried_kg,
                window.deliveries,
                window.delivered_kg,
                window.recipients.len()
            );
            for (patch, visits) in &window.destinations {
                // Targets are search centres. Their blocks can overlap, so stock
                // here is a snapshot for comparison, never a settlement total.
                let land = sim.land();
                let (stock, best) = land.block(*patch as usize, resource.range_patches).fold(
                    (0.0, 0.0_f64),
                    |(stock, best), p| {
                        (
                            stock + f64::from(land.stocks[r][p]),
                            best.max(land.gather_rate(&sim.rules().land, r, p)),
                        )
                    },
                );
                println!(
                    "gathering_destination from_minute={from} to_minute={} good={material} method={} patch={patch} households={} harvests={} work_h={:.2} carried_kg={:.2} end_block_kg={:.2} end_best_base_kg_h={:.2}",
                    sim.now().minutes(),
                    activity.id,
                    visits.households.len(),
                    visits.harvests,
                    visits.work_min as f64 / 60.0,
                    visits.carried_kg,
                    stock * resource.unit_kg,
                    best * resource.unit_kg,
                );
            }
        }
    }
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
