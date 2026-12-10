//! A diagnostic probe (scratch branch, never merged): what each settlement's fields gave, year
//! by year, from their harvest records (`FieldSoil::record`), against the grain its people need.
//! Loads each save given and prints, per settlement and calendar year reaped, the fields and
//! hectares reaped, the mean yield a hectare, the grain in all, what held the harvests back, and
//! the settlement's people at the save against their year's grain need. Nothing is lived.
//!
//! ```sh
//! cargo run --profile simcheck -p civ-sim --example yield_probe -- <save> [<save> ...]
//! cargo run --profile simcheck -p civ-sim --example yield_probe -- --exodus <m10 save>
//! cargo run --release -p civ-sim --example yield_probe -- --sowers Elmbank --trace 68 [--reasons] <m10 year-9 save> --check <year-10 save>
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_core::PermanentId;
use civ_land::soil::Limit;
use civ_sim::{Sim, persist};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let window = args.iter().any(|a| a == "--window");
    let buildings = args.iter().any(|a| a == "--buildings");
    let ties = args.iter().any(|a| a == "--ties");
    let justice = args.iter().any(|a| a == "--justice");
    let salvage = args.iter().any(|a| a == "--salvage");
    let caps = args.iter().any(|a| a == "--caps");
    let banks = args.iter().any(|a| a == "--banks");
    let findings = args.iter().any(|a| a == "--findings");
    let fall = args.iter().any(|a| a == "--fall");
    let exodus = args.iter().any(|a| a == "--exodus");
    let trace_days = args
        .iter()
        .position(|a| a == "--trace")
        .and_then(|i| args.get(i + 1))
        .and_then(|y| y.parse::<u32>().ok());
    let live_years = args
        .iter()
        .position(|a| a == "--live")
        .and_then(|i| args.get(i + 1))
        .and_then(|y| y.parse::<u32>().ok());
    // `--check <save>`: after a trace, the save it should have reached, to compare against.
    let check = args
        .iter()
        .position(|a| a == "--check")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);
    // `--sowers <settlement>`: with `--trace <days>`, each household's sowing there.
    let sowers_of = args
        .iter()
        .position(|a| a == "--sowers")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let saves: Vec<PathBuf> = args
        .iter()
        .filter(|a| !a.starts_with("--") && a.parse::<u32>().is_err())
        .filter(|a| Some(*a) != sowers_of.as_ref())
        .map(PathBuf::from)
        .filter(|p| Some(p) != check.as_ref())
        .collect();
    if let (Some(name), Some(days), Some(save)) = (&sowers_of, trace_days, saves.first()) {
        return match sowers(
            save,
            days,
            check.as_deref(),
            name,
            args.iter().any(|a| a == "--reasons"),
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if saves.is_empty() {
        eprintln!("usage: yield_probe <save> [<save> ...]");
        return ExitCode::FAILURE;
    }
    if let Some(years) = live_years {
        return match saves.first().map(|s| live(s, years)) {
            Some(Ok(())) => ExitCode::SUCCESS,
            Some(Err(e)) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
            None => ExitCode::FAILURE,
        };
    }
    if let Some(days) = trace_days {
        let focus_first = args.iter().any(|a| a == "--focus-first");
        return match saves
            .first()
            .map(|s| trace(s, days, check.as_deref(), focus_first))
        {
            Some(Ok(())) => ExitCode::SUCCESS,
            Some(Err(e)) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
            None => ExitCode::FAILURE,
        };
    }
    if exodus {
        return match saves.first().map(|s| run_exodus(s)) {
            Some(Ok(())) => ExitCode::SUCCESS,
            Some(Err(e)) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
            None => ExitCode::FAILURE,
        };
    }
    if fall {
        return match run_fall(&saves) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if findings {
        return match run_findings(&saves) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
        };
    }
    match run(
        &saves, window, buildings, ties, justice, salvage, caps, banks,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("yield_probe: {e}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Default)]
struct Year {
    fields: u32,
    ha: f64,
    kg: f64,
    season: u32,
    soil: u32,
}

#[allow(clippy::too_many_arguments)]
fn run(
    saves: &[PathBuf],
    window: bool,
    buildings: bool,
    ties: bool,
    justice: bool,
    salvage: bool,
    caps: bool,
    banks: bool,
) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    for save in saves {
        let mut sim =
            persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
        println!("== {} ({})", sim.date(), save.display());
        if window {
            after_window(&mut sim, &content)?;
            continue;
        }
        if buildings {
            count_buildings(&sim, &content);
            continue;
        }
        if ties {
            count_ties(&sim, &content);
            continue;
        }
        if justice {
            count_justice(&sim, &content);
            continue;
        }
        if salvage {
            count_salvage(&sim, &content);
            continue;
        }
        if banks {
            count_banks(&mut sim);
            continue;
        }
        if caps {
            count_ties(&sim, &content);
            count_caps(&sim, &content);
            continue;
        }
        for s in &sim.land().settlements {
            let people: usize = sim
                .people()
                .households
                .iter()
                .filter(|(_, h)| h.settlement == Some(s.id))
                .map(|(_, h)| h.members.len())
                .sum();
            let mut years: BTreeMap<i32, Year> = BTreeMap::new();
            let (mut held, mut seen) = (0.0, 0u32);
            for f in &sim.land().fields {
                if sim
                    .people()
                    .household(f.household)
                    .and_then(|h| h.settlement)
                    != Some(s.id)
                {
                    continue;
                }
                held += f.area_ha();
                seen += 1;
                for r in &f.soil.record {
                    let y = years.entry(r.year).or_default();
                    y.fields += 1;
                    y.ha += f.area_ha();
                    y.kg += f64::from(r.kg_per_ha) * f.area_ha();
                    match r.limit {
                        Limit::Season => y.season += 1,
                        Limit::Soil => y.soil += 1,
                    }
                }
            }
            if people == 0 && seen == 0 {
                continue;
            }
            // 2,100 kcal a day, all from grain of 3,340 kcal a kilogram, a tenth lost in store.
            let need = people as f64 * 2100.0 * 365.0 / 0.9 / 3340.0;
            println!(
                "  {}: {people} people, {seen} fields of {held:.1} ha held; a year's grain for them \
                 {need:.0} kg",
                s.name
            );
            plan_parts(&sim, &content, s.id);
            for (year, y) in &years {
                println!(
                    "    reaped in {year}: {} fields, {:.1} ha, {:.0} kg/ha, {:.0} kg; held back by \
                     the season {}, the soil {}",
                    y.fields,
                    y.ha,
                    if y.ha > 0.0 { y.kg / y.ha } else { 0.0 },
                    y.kg,
                    y.season,
                    y.soil
                );
            }
        }
    }
    Ok(())
}

/// The parts of each household's plan for the coming sowing, summed over settlement `s`: the area
/// its people need at a cautious share of the yield its fields have given, the most its hands can
/// prepare and sow in the window, and the ground begun this season (`farm::plan_area_ha`).
fn plan_parts(sim: &Sim, content: &civ_content::ContentRegistry, s: PermanentId) {
    use civ_agents::farm;
    let params = &content.people.params;
    let Some(crop) = content.catalog.crops.first() else {
        return;
    };
    let kcal = content
        .catalog
        .goods
        .get(crop.good)
        .map_or(0.0, |g| g.kcal_per_kg);
    let day = sim.now().day_index();
    let workable = sim
        .land()
        .climatology
        .workable_share
        .first()
        .copied()
        .unwrap_or(1.0);
    let share = farm::plan_share(
        workable,
        params.farm.peak_work_hours_per_day / params.farm.work_hours_per_day.max(1e-9),
    );
    let season = f64::from(crop.sow_until_day.saturating_sub(crop.prepare_from_day)) + 1.0;
    let per_ha = crop.prepare_h_per_ha + crop.sow_h_per_ha;
    let (mut need, mut labour, mut begun, mut plan, mut bound) = (0.0, 0.0, 0.0, 0.0, 0u32);
    let mut households = 0u32;
    for (_, x) in sim.people().households.iter() {
        if x.settlement != Some(s) || x.members.is_empty() {
            continue;
        }
        households += 1;
        let fields = || sim.land().fields.iter().filter(|f| f.household == x.id);
        let expected = farm::expected_yield_kg_ha(fields(), crop, day);
        let n = farm::need_area_ha(x.members.len(), params, crop, kcal, expected);
        let cap: f64 = x
            .members
            .iter()
            .filter_map(|m| sim.people().person(*m))
            .map(|q| {
                civ_agents::params::interpolate(&params.capacity_by_age, q.age_years(sim.now()))
            })
            .sum();
        let l = cap * params.farm.work_hours_per_day * season * share / per_ha;
        let b = farm::begun_ha(fields(), 0);
        need += n;
        labour += l;
        begun += b;
        plan += farm::plan_area_ha(n, b, cap * params.farm.work_hours_per_day, share, crop);
        bound += u32::from(l < n);
    }
    println!(
        "    plans of {households} households: need {need:.1} ha, hands allow {labour:.1}, begun \
         {begun:.1}, planned {plan:.1}; hands bind in {bound} (workable {workable:.2}, share \
         {share:.2})"
    );
}

/// Lives `sim` to the day after its crop's sowing window closes and prints, per settlement, the
/// plan's parts as the window opened (read at the load) against the ground sown this season.
fn after_window(sim: &mut Sim, content: &civ_content::ContentRegistry) -> Result<(), String> {
    use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
    use civ_land::fields::FieldStage;
    let crop = content.catalog.crops.first().ok_or("no crop")?;
    for s in sim.land().settlements.clone() {
        println!("  {} as loaded:", s.name);
        plan_parts(sim, content, s.id);
    }
    sim.set_speed(civ_sim::SPEED_MAX)
        .map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    let year = sim.now().day_index().div_euclid(DAYS_PER_YEAR);
    let close = year * DAYS_PER_YEAR + i64::from(crop.sow_until_day) + 1;
    while sim.now().day_index() <= close {
        sim.advance_minutes(MINUTES_PER_DAY)
            .map_err(|e| e.to_string())?;
    }
    println!("  after the window, {}:", sim.date());
    for s in &sim.land().settlements {
        let (mut sown, mut prepared, mut fallow) = (0.0, 0.0, 0.0);
        for f in &sim.land().fields {
            if sim
                .people()
                .household(f.household)
                .and_then(|h| h.settlement)
                != Some(s.id)
            {
                continue;
            }
            match f.stage {
                FieldStage::Sown if f.sown_day >= year * DAYS_PER_YEAR => sown += f.area_ha(),
                FieldStage::Prepared => prepared += f.area_ha(),
                FieldStage::Fallow => fallow += f.area_ha(),
                _ => {}
            }
        }
        println!(
            "    {}: sown this season {sown:.1} ha, prepared and unsown {prepared:.1}, fallow \
             {fallow:.1}",
            s.name
        );
    }
    Ok(())
}

/// Lives the save `save` for `years` years, printing each calendar year per settlement: the
/// ground sown that season (read the day after the window closes), and at the year's turn its
/// people, its households' food in days, and the deaths of the year by cause.
fn live(save: &Path, years: u32) -> Result<(), String> {
    use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
    use civ_land::fields::FieldStage;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let crop = content.catalog.crops.first().ok_or("no crop")?;
    let mut sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    sim.set_speed(civ_sim::SPEED_MAX)
        .map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    let end = sim.now().day_index() + i64::from(years) * DAYS_PER_YEAR;
    let mut sown: BTreeMap<PermanentId, f64> = BTreeMap::new();
    while sim.now().day_index() < end {
        sim.advance_minutes(MINUTES_PER_DAY)
            .map_err(|e| e.to_string())?;
        let day = sim.now().day_index();
        let doy = day.rem_euclid(DAYS_PER_YEAR);
        let year = day.div_euclid(DAYS_PER_YEAR);
        if doy == i64::from(crop.sow_until_day) + 1 {
            sown.clear();
            for f in &sim.land().fields {
                if f.stage == FieldStage::Sown
                    && f.sown_day >= year * DAYS_PER_YEAR
                    && let Some(s) = sim
                        .people()
                        .household(f.household)
                        .and_then(|h| h.settlement)
                {
                    *sown.entry(s).or_default() += f.area_ha();
                }
            }
        }
        if doy != 0 {
            continue;
        }
        let pop = sim.people();
        println!("== {}", sim.date());
        for s in &sim.land().settlements {
            let (mut people, mut kcal) = (0usize, 0.0);
            for (_, h) in pop.households.iter() {
                if h.settlement == Some(s.id) {
                    people += h.members.len();
                    kcal += civ_agents::population::stores_now(
                        h,
                        sim.now(),
                        &content.people.params,
                        &content.catalog.goods,
                    )
                    .iter()
                    .zip(&content.catalog.goods)
                    .map(|(kg, g)| kg.max(0.0) * g.kcal_per_kg)
                    .sum::<f64>();
                }
            }
            let mut deaths: BTreeMap<String, u32> = BTreeMap::new();
            for r in pop.records.values() {
                if let Some((t, cause)) = r.died
                    && t.day_index().div_euclid(DAYS_PER_YEAR) == year - 1
                    && r.residence_at(t) == Some(s.id)
                {
                    *deaths.entry(format!("{cause:?}")).or_default() += 1;
                }
            }
            let sown_ha = sown.get(&s.id).copied().unwrap_or(0.0);
            if people == 0 && deaths.is_empty() && sown_ha == 0.0 {
                continue;
            }
            let days = kcal
                / (people.max(1) as f64 * content.people.params.household.daily_kcal_per_person);
            println!(
                "  {}: sown {sown_ha:.1} ha; {people} people, food {days:.0} days; died {:?}",
                s.name, deaths
            );
        }
    }
    Ok(())
}

/// Buildings standing and finished at the save, by program and storeys, with who holds them: a
/// household alone, a firm, or a polity (plan §8 32, sixth item: do households build anything
/// but huts?). Unfinished ones are counted apart by program.
fn count_buildings(sim: &Sim, content: &civ_content::ContentRegistry) {
    let mut done: BTreeMap<(String, u8), (u32, u32, u32)> = BTreeMap::new();
    let mut begun: BTreeMap<String, u32> = BTreeMap::new();
    for b in &sim.land().buildings {
        if !b.standing() {
            continue;
        }
        if !b.finished() {
            *begun.entry(b.spec.program.clone()).or_default() += 1;
            continue;
        }
        let e = done
            .entry((b.spec.program.clone(), b.spec.storeys))
            .or_default();
        if b.polity.is_some() {
            e.2 += 1;
        } else if b.firm.is_some() {
            e.1 += 1;
        } else {
            e.0 += 1;
        }
    }
    for ((program, storeys), (hh, firm, polity)) in &done {
        println!(
            "  {program}, {storeys} storeys: {hh} a household's, {firm} a firm's, {polity} a polity's"
        );
    }
    if !begun.is_empty() {
        println!("  begun, not finished: {begun:?}");
    }
    for name in [
        "core:technique/roundhouse",
        "core:technique/wood_shaping",
        "core:technique/jointed_frame",
    ] {
        let Some(t) = content.catalog.technique_index(name) else {
            continue;
        };
        let (mut alive, mut known, mut trying, mut most) = (0u32, 0u32, 0u32, 0.0f32);
        for (_, p) in sim.people().people.iter() {
            alive += 1;
            match p.know(t) {
                Some(k) if k.known => known += 1,
                Some(k) => {
                    trying += 1;
                    most = most.max(k.hours);
                }
                None => {}
            }
        }
        println!(
            "  {name}: {known} of {alive} living know it; {trying} part-way, the most {most:.0} h"
        );
    }
}

/// How full people's room for ties is at the save (plan §8 32, seventh item; ADR-0014 §2's
/// revisit is "binds for more than a tenth of adults"): adults (15 and over, the probe's line) by
/// ties kept, against the room.
fn count_ties(sim: &Sim, content: &civ_content::ContentRegistry) {
    let room = content.people.params.ties.room;
    let now = sim.now();
    let pop = sim.people();
    let mut kept: Vec<usize> = pop
        .people
        .iter()
        .filter(|(_, p)| p.age_years(now) >= 15.0)
        .map(|(_, p)| pop.ties.of(p.id).len())
        .collect();
    kept.sort_unstable();
    let n = kept.len();
    if n == 0 {
        println!("  no adults");
        return;
    }
    let full = kept.iter().filter(|&&k| k >= room).count();
    let near = kept.iter().filter(|&&k| k * 10 >= room * 9).count();
    let mean = kept.iter().sum::<usize>() as f64 / n as f64;
    println!(
        "  {n} adults; room {room}; at the room {full} ({:.1} %), within a tenth of it {near}; ties kept mean {mean:.1}, median {}, most {}; let go since load {}",
        100.0 * full as f64 / n as f64,
        kept[n / 2],
        kept[n - 1],
        pop.ties.let_go
    );
}

/// Breaches known against cases brought, law by law (plan §8 32, tenth item;
/// `docs/briefs/dashboard-grades.md` §5, Justice): each polity's laws with the breaches counted
/// (`compliance.broken`, and broken unaware), and for a stubble law the breaches someone saw
/// (`stubble_breaches`), how many became a case, how many lapsed unbrought past the days a taking
/// is remembered, the witnesses a breach had, and the cases under the law by how they ended.
fn count_justice(sim: &Sim, content: &civ_content::ContentRegistry) {
    use civ_agents::crime::CaseStage;
    let pop = sim.people();
    let day = sim.now().day_index();
    let remember = i64::from(content.people.params.crime.remember_days);
    let name = |id: PermanentId| {
        sim.land()
            .settlements
            .iter()
            .find(|s| s.id == id)
            .map_or_else(|| format!("{id:?}"), |s| s.name.clone())
    };
    let mut all_cases: BTreeMap<String, usize> = BTreeMap::new();
    for c in &pop.order.cases {
        let kind = pop
            .polities
            .iter()
            .flat_map(|p| p.laws.iter())
            .find(|l| l.id == c.law)
            .map_or_else(
                || "no law (a taking)".to_owned(),
                |l| format!("{:?}", l.kind),
            );
        *all_cases.entry(kind).or_default() += 1;
    }
    println!(
        "  cases {} in all, by the law's kind: {all_cases:?}",
        pop.order.cases.len()
    );
    for p in &pop.polities {
        println!("  polity of {}:", name(p.settlement));
        for l in &p.laws {
            let cases: Vec<_> = pop.order.cases.iter().filter(|c| c.law == l.id).collect();
            if cases.is_empty() && l.compliance.broken == 0 && l.compliance.broken_unaware == 0 {
                continue;
            }
            let mut stages: BTreeMap<String, usize> = BTreeMap::new();
            for c in &cases {
                *stages.entry(format!("{:?}", c.stage)).or_default() += 1;
            }
            println!(
                "    {:?} ({:?}): broken {} known, {} unaware; {} cases {stages:?}",
                l.kind,
                l.status,
                l.compliance.broken,
                l.compliance.broken_unaware,
                cases.len()
            );
            let seen: Vec<_> = p
                .stubble_breaches
                .iter()
                .filter(|b| b.law == l.id)
                .collect();
            if seen.is_empty() {
                continue;
            }
            let brought = seen.iter().filter(|b| b.case.is_some()).count();
            let lapsed = seen
                .iter()
                .filter(|b| b.case.is_none() && b.day < day - remember)
                .count();
            let witnesses =
                seen.iter().map(|b| b.seen_by.len()).sum::<usize>() as f64 / seen.len() as f64;
            let lag: Vec<i64> = seen
                .iter()
                .filter_map(|b| {
                    let id = b.case?;
                    pop.order
                        .cases
                        .iter()
                        .find(|c| c.id == id)
                        .map(|c| c.opened - b.day)
                })
                .collect();
            let found = cases.iter().filter(|c| c.stage == CaseStage::Found).count();
            println!(
                "      seen {} of {} broken ({:.1} %); brought {brought} ({:.1} % of seen, {:.1} % of broken); unbrought past remembering {lapsed}; witnesses a breach {witnesses:.2}; days to bring mean {:.1}; found {found} ({:.1} % of broken)",
                seen.len(),
                l.compliance.broken,
                100.0 * seen.len() as f64 / f64::from(l.compliance.broken.max(1)),
                100.0 * brought as f64 / seen.len() as f64,
                100.0 * brought as f64 / f64::from(l.compliance.broken.max(1)),
                lag.iter().sum::<i64>() as f64 / lag.len().max(1) as f64,
                100.0 * found as f64 / f64::from(l.compliance.broken.max(1)),
            );
        }
    }
}

/// `--findings`: each save's stubble findings (plan §8 36, twelfth (d)).
fn run_findings(saves: &[PathBuf]) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    for save in saves {
        let sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
        println!("== {} ({})", sim.date(), save.display());
        count_findings(&sim);
    }
    Ok(())
}

/// Sums of one or more stubble laws' findings.
#[derive(Default)]
struct Tally {
    laws: u32,
    broken: u64,
    seen: usize,
    brought: usize,
    cases: usize,
    found: usize,
    repeat: usize,
    households_found: usize,
    households_breaching: usize,
    breach_years: usize,
    found_years: usize,
    breach_years_found: usize,
    first_year: Option<i64>,
}

impl Tally {
    fn line(&self) -> String {
        format!(
            "broken {} (bouts); seen {} by {} households in {} household-years (first in year {:?}); brought {} ({:.1} % of seen); cases {}; found {} against {} households; findings a breaching household-year {:.3}; household-years found {} ({:.1} % of breaching ones), findings a household-year found {:.2}; a household's second or later finding under the law {} ({:.1} % of findings)",
            self.broken,
            self.seen,
            self.households_breaching,
            self.breach_years,
            self.first_year,
            self.brought,
            100.0 * self.brought as f64 / self.seen.max(1) as f64,
            self.cases,
            self.found,
            self.households_found,
            self.found as f64 / self.breach_years.max(1) as f64,
            self.found_years,
            100.0 * self.breach_years_found as f64 / self.breach_years.max(1) as f64,
            self.found as f64 / self.found_years.max(1) as f64,
            self.repeat,
            100.0 * self.repeat as f64 / self.found.max(1) as f64,
        )
    }

    fn add(&mut self, o: &Tally) {
        self.laws += o.laws;
        self.broken += o.broken;
        self.seen += o.seen;
        self.brought += o.brought;
        self.cases += o.cases;
        self.found += o.found;
        self.repeat += o.repeat;
        self.households_found += o.households_found;
        self.households_breaching += o.households_breaching;
        self.breach_years += o.breach_years;
        self.found_years += o.found_years;
        self.breach_years_found += o.breach_years_found;
        self.first_year = match (self.first_year, o.first_year) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }
}

/// Findings of stubble breaches by law and accused household (plan §8 36, twelfth (d); the
/// stubble fine's `STUBBLE_FINDINGS_A_YEAR`): per law keeping the stubble, and summed over the
/// world, the cases brought and found, the households found, the household-years with a breach
/// someone saw (`stubble_breaches` records only those seen; an unseen breach is counted in
/// `compliance.broken` alone, by bout, with no household), findings over those household-years,
/// the share of findings that are a household's second or later under the same law, and the
/// breaches broken, seen and brought. Neither cases nor breaches are pruned.
fn count_findings(sim: &Sim) {
    use civ_agents::crime::CaseStage;
    use civ_agents::polity::PolicyKind;
    use std::collections::BTreeSet;
    let pop = sim.people();
    let year = |day: i64| day.div_euclid(civ_core::time::DAYS_PER_YEAR) + 1;
    let mut world = Tally::default();
    let mut stages_all: BTreeMap<String, usize> = BTreeMap::new();
    let mut unmatched_all = 0;
    for p in &pop.polities {
        for l in p.laws.iter().filter(|l| l.kind == PolicyKind::KeepStubble) {
            let seen: Vec<_> = p
                .stubble_breaches
                .iter()
                .filter(|b| b.law == l.id)
                .collect();
            let case_ids: BTreeSet<u32> = seen.iter().filter_map(|b| b.case).collect();
            let mut cases: Vec<_> = pop.order.cases.iter().filter(|c| c.law == l.id).collect();
            cases.sort_by_key(|c| c.id);
            let unmatched = cases.iter().filter(|c| !case_ids.contains(&c.id)).count();
            unmatched_all += unmatched;
            let mut stages: BTreeMap<String, usize> = BTreeMap::new();
            for c in &cases {
                *stages.entry(format!("{:?}", c.stage)).or_default() += 1;
                *stages_all.entry(format!("{:?}", c.stage)).or_default() += 1;
            }
            let found: Vec<_> = cases
                .iter()
                .filter(|c| c.stage == CaseStage::Found)
                .collect();
            // A household's second or later finding under this law, in the order cases opened.
            let mut before: BTreeMap<PermanentId, usize> = BTreeMap::new();
            let mut repeat = 0;
            for c in &found {
                let n = before.entry(c.accused_household).or_default();
                if *n > 0 {
                    repeat += 1;
                }
                *n += 1;
            }
            // The year of a finding: the year of the breach it was brought of (else opened).
            let breach_day = |id: u32| seen.iter().find(|b| b.case == Some(id)).map(|b| b.day);
            let found_years: BTreeSet<(PermanentId, i64)> = found
                .iter()
                .map(|c| {
                    (
                        c.accused_household,
                        year(breach_day(c.id).unwrap_or(c.opened)),
                    )
                })
                .collect();
            let breach_years: BTreeSet<(PermanentId, i64)> =
                seen.iter().map(|b| (b.household, year(b.day))).collect();
            let breaching: BTreeSet<PermanentId> = seen.iter().map(|b| b.household).collect();
            let t = Tally {
                laws: 1,
                broken: u64::from(l.compliance.broken),
                seen: seen.len(),
                brought: seen.iter().filter(|b| b.case.is_some()).count(),
                cases: cases.len(),
                found: found.len(),
                repeat,
                households_found: before.len(),
                households_breaching: breaching.len(),
                breach_years: breach_years.len(),
                found_years: found_years.len(),
                breach_years_found: found_years.intersection(&breach_years).count(),
                first_year: seen.iter().map(|b| year(b.day)).min(),
            };
            println!(
                "  law {:?} ({:?}) of the polity of {:?}: {}; cases {stages:?}, {unmatched} not from a recorded breach",
                l.id,
                l.status,
                p.settlement,
                t.line()
            );
            world.add(&t);
        }
    }
    let other = pop.order.cases.len() - world.cases;
    println!(
        "  WORLD ({} stubble laws): {}; cases {stages_all:?}, {unmatched_all} not from a recorded breach; other cases in the record {other}",
        world.laws,
        world.line()
    );
}

/// What lies thrown away whole at the save (`docs/briefs/salvage-trades.md`, its first reading:
/// does a lived world ever wear an iron tool through?): kilograms of each discarded good on the
/// households' heaps and on the polities' tips, with the ash beside, and how many heaps hold any.
fn count_salvage(sim: &Sim, content: &civ_content::ContentRegistry) {
    let pop = sim.people();
    let name = |g: u16| {
        content
            .catalog
            .goods
            .get(usize::from(g))
            .map_or_else(|| format!("good {g}"), |x| x.id.clone())
    };
    let mut heaps: BTreeMap<String, f64> = BTreeMap::new();
    let (mut with, mut ash) = (0usize, 0.0);
    for (_, h) in pop.households.iter() {
        if !h.midden.discards.is_empty() {
            with += 1;
        }
        ash += h.midden.ash_kg;
        for &(g, kg) in &h.midden.discards {
            *heaps.entry(name(g)).or_default() += kg;
        }
    }
    let mut tips: BTreeMap<String, f64> = BTreeMap::new();
    let (mut n, mut tip_ash) = (0usize, 0.0);
    for p in &pop.polities {
        for t in &p.tips {
            n += 1;
            tip_ash += t.ash_kg;
            for &(g, kg) in &t.discards {
                *tips.entry(name(g)).or_default() += kg;
            }
        }
    }
    println!(
        "  heaps: {} households, {with} with discards, ash {ash:.0} kg; discards {heaps:.1?}",
        pop.households.len()
    );
    println!("  tips: {n}, ash {tip_ash:.0} kg; discards {tips:.1?}");
}

/// The record caps besides the room for ties (plan §8 33, third item; ADR-0016's and ADR-0003's
/// "Revisit when"): grievances held a person against the content's `max_grievances`; the
/// considerations a kept receipt holds against the eight a decision keeps (a receipt at eight
/// may have had more); receipts a person keeps against the ring; the chronicle's length against
/// ADR-0003's 100,000.
fn count_caps(sim: &Sim, content: &civ_content::ContentRegistry) {
    let pop = sim.people();
    let cap = content.people.params.word.max_grievances as usize;
    let mut held: BTreeMap<PermanentId, usize> = BTreeMap::new();
    for g in &pop.word.grievances {
        *held.entry(g.holder).or_default() += 1;
    }
    let holders = held.len();
    let at = held.values().filter(|&&n| n >= cap).count();
    let living = pop.people.len();
    println!(
        "  grievances: {} held by {holders} of {living} living (or dead) holders; at the cap of {cap} {at} ({:.1} % of holders, {:.1} % of the living)",
        pop.word.grievances.len(),
        100.0 * at as f64 / holders.max(1) as f64,
        100.0 * at as f64 / living.max(1) as f64
    );
    let (mut receipts, mut full, mut ring_full, mut most) = (0usize, 0usize, 0usize, 0usize);
    for (_, p) in pop.people.iter() {
        most = most.max(p.receipts.len());
        receipts += p.receipts.len();
        full += p
            .receipts
            .iter()
            .filter(|r| r.chosen.terms.len() >= 8)
            .count();
    }
    for (_, p) in pop.people.iter() {
        if p.receipts.len() == most && most > 0 {
            ring_full += 1;
        }
    }
    println!(
        "  receipts: {receipts} kept, {full} ({:.1} %) with the chosen's eight considerations (possibly cut); a person keeps at most {most}, {ring_full} of {living} at that",
        100.0 * full as f64 / receipts.max(1) as f64
    );
    println!(
        "  chronicle: {} entries ({:.1} % of ADR-0003's 100,000)",
        pop.chronicle.len(),
        pop.chronicle.len() as f64 / 1000.0
    );
}

/// Why no flood bank (plan §8 33, second and eleventh items): per settlement, the households
/// remembering a flood's loss and what they remember, whether a bank would repay its work there
/// now (`public_bank`, which the `flooded` issue holds on), the banks and ditches standing.
fn count_banks(sim: &mut Sim) {
    use civ_land::earth::EarthKind;
    let settlements: Vec<(PermanentId, String)> = sim
        .land()
        .settlements
        .iter()
        .map(|s| (s.id, s.name.clone()))
        .collect();
    let day = sim.now().day_index();
    for (id, name) in settlements {
        let bank = sim.with_ctx_for_tests(|pop, ctx| pop.public_bank_for_tests(ctx, id));
        let pop = sim.people();
        let homes: Vec<_> = pop
            .households
            .iter()
            .filter(|(_, h)| h.settlement == Some(id) && !h.members.is_empty())
            .map(|(_, h)| h)
            .collect();
        if homes.is_empty() {
            continue;
        }
        let losing: Vec<_> = homes
            .iter()
            .filter(|h| !h.flood_losses.is_empty())
            .collect();
        let (mut kcal, mut hours, mut deepest, mut newest) = (0.0f64, 0.0f64, 0u16, i64::MIN);
        let mut losses = 0usize;
        for h in &losing {
            for l in &h.flood_losses {
                losses += 1;
                kcal += f64::from(l.kcal);
                hours += f64::from(l.hours);
                deepest = deepest.max(l.depth_cm);
                newest = newest.max(l.day);
            }
        }
        let ids: Vec<PermanentId> = homes.iter().map(|h| h.id).collect();
        let ditches = sim
            .land()
            .earthworks
            .iter()
            .filter(|e| e.kind == EarthKind::Ditch && ids.contains(&e.household))
            .count();
        let banks_standing = sim
            .land()
            .earthworks
            .iter()
            .filter(|e| e.kind == EarthKind::Bank && ids.contains(&e.household))
            .count();
        let verdict = match &bank {
            Some((_, saves)) => format!(
                "a bank would repay: saves {:.0} h a year over {} households",
                saves.iter().map(|x| x.1).sum::<f64>(),
                saves.len()
            ),
            None => "no bank repays its work".to_owned(),
        };
        println!(
            "  {name}: {} households, {} remember flood losses ({losses} records, {:.0} kcal, {:.0} h, deepest {deepest} cm, newest {} days ago); {verdict}; banks {banks_standing}, ditches {ditches}",
            homes.len(),
            losing.len(),
            kcal,
            hours,
            if newest == i64::MIN { -1 } else { day - newest }
        );
    }
}

/// A settlement's name, or its id when it is not on the land.
fn place_name(sim: &Sim, s: Option<PermanentId>) -> String {
    match s {
        None => "off-map".to_string(),
        Some(id) => sim
            .land()
            .settlements
            .iter()
            .find(|x| x.id == id)
            .map_or_else(|| format!("#{}", id.get()), |x| x.name.clone()),
    }
}

/// Food a household holds now, kilocalories.
fn household_kcal(
    sim: &Sim,
    content: &civ_content::ContentRegistry,
    h: &civ_agents::Household,
) -> f64 {
    civ_agents::population::stores_now(h, sim.now(), &content.people.params, &content.catalog.goods)
        .iter()
        .zip(&content.catalog.goods)
        .map(|(kg, g)| kg.max(0.0) * g.kcal_per_kg)
        .sum::<f64>()
}

/// World 3's fall (plan §8 36, ninth): from the last save's records, each calendar year's births,
/// deaths by cause and age, and moves out by reason and destination, by settlement; the people
/// each month; and from every save the settlement's food and the chronicle's harvests and short
/// food.
fn run_fall(saves: &[PathBuf]) -> Result<(), String> {
    use civ_agents::{Cause, ResidenceWhy};
    use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let daily = content.people.params.household.daily_kcal_per_person;
    // Each save: food by settlement.
    for save in saves {
        let sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
        println!("== {} ({})", sim.date(), save.display());
        for s in &sim.land().settlements {
            let mut hh: Vec<(usize, f64)> = Vec::new();
            for (_, h) in sim.people().households.iter() {
                if h.settlement == Some(s.id) && !h.members.is_empty() {
                    hh.push((h.members.len(), household_kcal(&sim, &content, h)));
                }
            }
            let people: usize = hh.iter().map(|x| x.0).sum();
            let kcal: f64 = hh.iter().map(|x| x.1).sum();
            let mut days: Vec<f64> = hh.iter().map(|(n, k)| k / (*n as f64 * daily)).collect();
            days.sort_by(f64::total_cmp);
            let (mut held, mut fields) = (0.0, 0u32);
            for f in &sim.land().fields {
                if sim
                    .people()
                    .household(f.household)
                    .and_then(|h| h.settlement)
                    == Some(s.id)
                {
                    held += f.area_ha();
                    fields += 1;
                }
            }
            println!(
                "  {:<11} {:>3} people in {:>2} households; food {:>5.0} days a head (households \
                 min {:.0}, median {:.0}, max {:.0}); {fields} fields {held:.1} ha held; \
                 harvest_kg {:.0}; short {}; abandoned {:?}",
                s.name,
                people,
                hh.len(),
                kcal / (people.max(1) as f64 * daily),
                days.first().copied().unwrap_or(0.0),
                days.get(days.len() / 2).copied().unwrap_or(0.0),
                days.last().copied().unwrap_or(0.0),
                s.harvest_kg,
                s.food_short,
                s.abandoned.map(|t| t.day_index().div_euclid(DAYS_PER_YEAR)),
            );
        }
    }
    let last = saves.last().ok_or("no save")?;
    let sim = persist::load(last, &content).map_err(|e| format!("{}: {e}", last.display()))?;
    let pop = sim.people();
    // The dashboard's years: a world begins on 1 April (day 90) of its first year, and its year
    // N runs from 1 April of calendar year N to 1 April of N + 1.
    let year_of = |t: civ_core::SimTime| (t.day_index() - 90).div_euclid(DAYS_PER_YEAR) + 1;
    let (y0, y1) = (year_of(sim.now()) - 13, year_of(sim.now()) - 1);
    println!(
        "== records of {} ({} people ever)",
        sim.date(),
        pop.records.len()
    );
    // The chronicle: harvests, food short and recovered, foundings.
    use civ_agents::ChronicleKind as K;
    for e in &pop.chronicle {
        if year_of(e.at) < y0 {
            continue;
        }
        let what = match e.kind {
            K::HarvestIn => "harvest in, kg",
            K::FoodRanShort => "food ran short, days",
            K::FoodRecovered => "food recovered, days",
            K::SettlementFounded => "founded",
            _ => continue,
        };
        println!(
            "  chronicle year {} (day {:>3} of the calendar): {:<11} {what} {:.0}",
            year_of(e.at),
            e.at.day_index().rem_euclid(DAYS_PER_YEAR),
            place_name(&sim, e.settlement),
            e.number
        );
    }
    // Monthly people by settlement, from the records.
    let ids: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    println!(
        "  1 April +    {}",
        ids.iter()
            .map(|&i| format!("{:>11}", place_name(&sim, Some(i))))
            .collect::<String>()
    );
    for y in y0..=y1 {
        for m in 0..12 {
            let t = civ_core::SimTime::from_minutes(
                ((y - 1) * DAYS_PER_YEAR + 90 + m * 30) * MINUTES_PER_DAY,
            );
            if t > sim.now() {
                break;
            }
            let mut n: BTreeMap<PermanentId, usize> = BTreeMap::new();
            for r in pop.records.values() {
                if r.born <= t
                    && r.died.is_none_or(|(d, _)| d > t)
                    && r.left.is_none_or(|l| l > t)
                    && let Some(s) = r.residence_at(t)
                {
                    *n.entry(s).or_default() += 1;
                }
            }
            println!(
                "  {y} +{:<2}mo    {}",
                m,
                ids.iter()
                    .map(|i| format!("{:>11}", n.get(i).copied().unwrap_or(0)))
                    .collect::<String>()
            );
        }
    }
    // Year by year, settlement by settlement.
    type MoveKey = (Option<PermanentId>, Option<PermanentId>, String);
    for y in y0..=y1 {
        println!("-- dashboard year {y}");
        let mut births: BTreeMap<Option<PermanentId>, u32> = BTreeMap::new();
        let mut deaths: BTreeMap<Option<PermanentId>, BTreeMap<String, u32>> = BTreeMap::new();
        let mut moves: BTreeMap<MoveKey, (u32, std::collections::BTreeSet<i64>)> = BTreeMap::new();
        for r in pop.records.values() {
            if year_of(r.born) == y && r.origin == civ_agents::Origin::Born {
                *births
                    .entry(r.residence.first().and_then(|s| s.settlement))
                    .or_default() += 1;
            }
            if let Some((t, cause)) = r.died
                && year_of(t) == y
            {
                let age = (t.day_index() - r.born.day_index()) as f64 / DAYS_PER_YEAR as f64;
                let band = if age < 1.0 {
                    "<1"
                } else if age < 15.0 {
                    "1-14"
                } else if age < 60.0 {
                    "15-59"
                } else {
                    "60+"
                };
                // A newcomer: their last stay began within two years before, by a move.
                let stay = r.residence.iter().take_while(|s| s.since < t).last();
                let newcomer = stay.is_some_and(|s| {
                    matches!(
                        s.why,
                        ResidenceWhy::Moved | ResidenceWhy::Fled | ResidenceWhy::Founded
                    ) && t.day_index() - s.since.day_index() < 2 * DAYS_PER_YEAR
                });
                let key = format!(
                    "{}{} {band}",
                    if cause == Cause::Starvation {
                        "hunger"
                    } else {
                        cause.key()
                    },
                    if newcomer { "(new)" } else { "" }
                );
                *deaths
                    .entry(r.residence_at(t))
                    .or_default()
                    .entry(key)
                    .or_default() += 1;
            }
            for w in r.residence.windows(2) {
                let (a, b) = (w[0], w[1]);
                if year_of(b.since) != y
                    || matches!(b.why, ResidenceWhy::Born | ResidenceWhy::Founder)
                {
                    continue;
                }
                let e = moves
                    .entry((a.settlement, b.settlement, format!("{:?}", b.why)))
                    .or_default();
                e.0 += 1;
                e.1.insert(b.since.minutes());
            }
        }
        for s in std::iter::once(None).chain(ids.iter().map(|&i| Some(i))) {
            let b = births.get(&s).copied().unwrap_or(0);
            let d = deaths.get(&s);
            let out: Vec<String> = moves
                .iter()
                .filter(|((from, _, _), _)| *from == s)
                .map(|((_, to, why), (n, hh))| {
                    format!("{n} ({} hh) {why}->{}", hh.len(), place_name(&sim, *to))
                })
                .collect();
            if b == 0 && d.is_none() && out.is_empty() {
                continue;
            }
            println!(
                "  {:<11} born {b}; died {}; out: {}",
                place_name(&sim, s),
                d.map_or(String::from("0"), |d| format!(
                    "{} {:?}",
                    d.values().sum::<u32>(),
                    d
                )),
                out.join(", ")
            );
        }
    }
    Ok(())
}

/// What a person's household was the night before: its id, members, food (kcal) and settlement.
type Before = (PermanentId, usize, f64, Option<PermanentId>);
/// A household's move seen today: members, food days a head, from, to, why.
type Seen = (usize, f64, Option<PermanentId>, Option<PermanentId>, String);

/// Lives `save` forward `days` days, day by day, printing each settlement's people, food and
/// deaths, every move with the food of the household going, of the place it leaves and of the
/// place it goes, and each settlement's food flows by month.
/// Gives a loaded milestone-demo save back the resolution the demo lived it at, a setting no save
/// keeps (ADR-0032 §1, §6: a world loaded is wholly Detailed until it is set again). The demos
/// (m9, m10, m11) hold their first settlement in focus, so every other settlement lived in is
/// household-resolved whenever more than `DETAILED_UP_TO` are; with the focus fixed, the policy's
/// hysteresis never holds another one Detailed.
fn restore_focus(sim: &mut Sim) {
    let Some(first) = sim.land().settlements.first().map(|s| s.id) else {
        return;
    };
    let lived: Vec<PermanentId> = sim
        .land()
        .settlements
        .iter()
        .filter(|s| s.abandoned.is_none())
        .map(|s| s.id)
        .collect();
    sim.set_resolution_by_focus(true);
    sim.set_focus(Some(first));
    if lived.len() > civ_sim::DETAILED_UP_TO {
        sim.set_household_resolved(lived.into_iter().filter(|&s| s != first));
    }
}

fn trace(save: &Path, days: u32, check: Option<&Path>, focus_first: bool) -> Result<(), String> {
    use civ_agents::person::Flow;
    use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let daily = content.people.params.household.daily_kcal_per_person;
    let mut sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    sim.set_speed(civ_sim::SPEED_MAX)
        .map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    if focus_first {
        restore_focus(&mut sim);
    }
    println!(
        "== trace from {} ({}); household-resolved {:?}",
        sim.date(),
        save.display(),
        sim.household_resolved()
    );
    let flows = [
        Flow::Got,
        Flow::Made,
        Flow::Eaten,
        Flow::Spoiled,
        Flow::Lost,
        Flow::Given,
        Flow::Received,
        Flow::Abandoned,
        Flow::Departed,
        Flow::Sown,
        Flow::Used,
    ];
    let kcal_flows = |h: &civ_agents::Household| -> Vec<f64> {
        flows
            .iter()
            .map(|&f| {
                content
                    .catalog
                    .goods
                    .iter()
                    .enumerate()
                    .map(|(g, def)| h.flows.get(f, g) * def.kcal_per_kg)
                    .sum::<f64>()
            })
            .collect()
    };
    let mut seen_flows: BTreeMap<PermanentId, Vec<f64>> = BTreeMap::new();
    let mut month_flows: BTreeMap<PermanentId, Vec<f64>> = BTreeMap::new();
    let mut tally = sim.people().giving_up_tally;
    let end = sim.now().day_index() + i64::from(days);
    let goods = &content.catalog.goods;
    let leave_at = content.people.params.household.leave_at_depletion;
    // What the households that moved left, by good (stores before the day less those they
    // arrived with), and by the door their decision came through.
    let mut left_by_good = vec![0.0f64; goods.len()];
    let mut doors: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    // The starved: how many, how many in a household holding seed, and that seed.
    let (mut starved, mut starved_seed, mut starved_seed_kg) = (0u32, 0u32, 0.0f64);
    while sim.now().day_index() < end {
        // Before the day: each person's household, its food and settlement; each settlement's.
        let mut person: BTreeMap<PermanentId, Before> = BTreeMap::new();
        let mut detail: BTreeMap<PermanentId, String> = BTreeMap::new();
        let mut place: BTreeMap<PermanentId, (usize, f64)> = BTreeMap::new();
        // Each household's stores, stock and seed in days a head, and mean depletion; and each
        // person's household seed, kg.
        type Held = (Vec<f64>, f64, f64, f64);
        let mut held: BTreeMap<PermanentId, Held> = BTreeMap::new();
        let mut seed_of: BTreeMap<PermanentId, f64> = BTreeMap::new();
        for (_, h) in sim.people().households.iter() {
            if h.members.is_empty() {
                continue;
            }
            let k = household_kcal(&sim, &content, h);
            let stores = civ_agents::population::stores_now(
                h,
                sim.now(),
                &content.people.params,
                &content.catalog.goods,
            );
            let goods = &content.catalog.goods;
            let n = h.members.len() as f64 * daily;
            let stock = civ_agents::person::stock_kcal(&stores, goods) / n;
            let seed = civ_agents::person::reserve_food_kcal(&stores, goods) / n;
            let ready = civ_agents::person::food_kcal(&stores, goods).0 / n;
            let fuel = civ_agents::person::fuel_kg(&stores, goods);
            let (mut sown_ha, mut held_ha) = (0.0, 0.0);
            for f in sim.land().fields.iter().filter(|f| f.household == h.id) {
                held_ha += f.area_ha();
                if f.stage == civ_land::fields::FieldStage::Sown {
                    sown_ha += f.area_ha();
                }
            }
            let worn = h
                .members
                .iter()
                .filter_map(|m| sim.people().person(*m))
                .map(|p| civ_agents::population::depleted(p, sim.now(), &content.people.params))
                .sum::<f64>()
                / h.members.len() as f64;
            held.insert(h.id, (stores.clone(), stock, seed, worn));
            for &m in &h.members {
                seed_of.insert(m, seed * n / 3340.0);
            }
            for &m in &h.members {
                person.insert(m, (h.id, h.members.len(), k, h.settlement));
                if let Some(p) = sim.people().person(m) {
                    let d = civ_agents::population::depleted(p, sim.now(), &content.people.params);
                    detail.insert(
                        m,
                        format!(
                            "age {:.0} depleted {d:.2}; household of {}: stock {stock:.0} days \
                             (ready {ready:.0}), seed {seed:.0} ({:.0} kg), fuel {fuel:.0} kg; \
                             fields {held_ha:.1} ha, sown {sown_ha:.1}",
                            p.age_years(sim.now()),
                            h.members.len(),
                            seed * n / 3340.0,
                        ),
                    );
                }
            }
            if let Some(s) = h.settlement {
                let e = place.entry(s).or_default();
                e.0 += h.members.len();
                e.1 += k;
            }
        }
        let start = sim.now();
        sim.advance_minutes(MINUTES_PER_DAY)
            .map_err(|e| e.to_string())?;
        let day = sim.now().day_index();
        let label = format!(
            "{} d{:>3}",
            day.div_euclid(DAYS_PER_YEAR),
            day.rem_euclid(DAYS_PER_YEAR)
        );
        let pop = sim.people();
        // Moves today, grouped by the household left.
        let mut moved: BTreeMap<PermanentId, Seen> = BTreeMap::new();
        let mut mover: BTreeMap<PermanentId, PermanentId> = BTreeMap::new();
        let mut died: BTreeMap<(String, String), u32> = BTreeMap::new();
        for r in pop.records.values() {
            if let Some((t, cause)) = r.died
                && t > start
            {
                let new = r
                    .residence
                    .iter()
                    .take_while(|s| s.since < t)
                    .last()
                    .is_some_and(|s| {
                        matches!(s.why, civ_agents::ResidenceWhy::Moved)
                            && t.day_index() - s.since.day_index() < 180
                    });
                let hh_days = person
                    .get(&r.id)
                    .map_or(-1.0, |p| p.2 / (p.1 as f64 * daily));
                if cause == civ_agents::Cause::Starvation {
                    starved += 1;
                    let kg = seed_of.get(&r.id).copied().unwrap_or(0.0);
                    if kg > 0.5 {
                        starved_seed += 1;
                        starved_seed_kg += kg;
                    }
                    println!(
                        "{}-{} starved {}: {}",
                        t.day_index().div_euclid(DAYS_PER_YEAR),
                        t.day_index().rem_euclid(DAYS_PER_YEAR),
                        r.given,
                        detail.get(&r.id).map_or("-", String::as_str)
                    );
                }
                *died
                    .entry((
                        place_name(&sim, r.residence_at(t)),
                        format!(
                            "{}{}{}",
                            cause.key(),
                            if new { "(new)" } else { "" },
                            if hh_days > 1.0 { "(hh had food)" } else { "" }
                        ),
                    ))
                    .or_default() += 1;
            }
            if let Some(stay) = r.residence.last()
                && stay.since > start
                && !matches!(
                    stay.why,
                    civ_agents::ResidenceWhy::Born | civ_agents::ResidenceWhy::Founder
                )
                && let Some(&(h, n, k, from)) = person.get(&r.id)
            {
                mover.entry(h).or_insert(r.id);
                moved.entry(h).or_insert((
                    n,
                    k / (n as f64 * daily),
                    from,
                    stay.settlement,
                    format!("{:?}", stay.why),
                ));
            }
        }
        for (h, (n, d, from, to, why)) in &moved {
            let at = |s: &Option<PermanentId>| {
                s.and_then(|s| place.get(&s))
                    .map_or(String::from("-"), |(p, k)| {
                        format!("{p} people {:.0} days", k / ((*p).max(1) as f64 * daily))
                    })
            };
            // The door its decision came through, from the night before: the hungry hazard's
            // (out of food, worn to `leave_at_depletion`) or the outlook's (food in hand).
            let mut door = String::from("-");
            let mut gone = String::new();
            if let Some((stores, stock, seed, worn)) = held.get(h) {
                door = if *stock < 1.0 {
                    if *worn >= leave_at {
                        "hungry hazard".into()
                    } else {
                        "out of food, not worn".into()
                    }
                } else {
                    "outlook".into()
                };
                // What it holds now, where it went, against what it held.
                let now = mover
                    .get(h)
                    .and_then(|m| pop.person(*m))
                    .and_then(|p| pop.household(p.household))
                    .map(|x| {
                        civ_agents::population::stores_now(
                            x,
                            sim.now(),
                            &content.people.params,
                            goods,
                        )
                    })
                    .unwrap_or_else(|| vec![0.0; goods.len()]);
                let mut lost: Vec<(f64, usize)> = Vec::new();
                for (g, kg) in stores.iter().enumerate() {
                    let l = (kg.max(0.0) - now.get(g).copied().unwrap_or(0.0)).max(0.0);
                    if why == "Moved" {
                        left_by_good[g] += l;
                    }
                    if l > 0.5 {
                        lost.push((l, g));
                    }
                }
                lost.sort_by(|a, b| b.0.total_cmp(&a.0));
                gone = format!(
                    "; stock {stock:.1} days, seed {seed:.0} days, worn {worn:.2}; left {}",
                    lost.iter()
                        .take(5)
                        .map(|(kg, g)| format!("{} {kg:.0} kg", goods[*g].name))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let e = doors.entry(door.clone()).or_default();
                e.0 += 1;
                e.1 += *n as u32;
            }
            println!(
                "{label} move {why} ({door}): household of {n} with {d:.0} days a head, {} ({}) \
                 -> {} ({}){gone}",
                place_name(&sim, *from),
                at(from),
                place_name(&sim, *to),
                at(to)
            );
        }
        for ((s, c), n) in &died {
            println!("{label} died {s}: {n} {c}");
        }
        let t = pop.giving_up_tally;
        if t.reconsidered != tally.reconsidered {
            println!(
                "{label} giving up: reconsidered +{} (outlook +{}), stayed +{}, trapped +{}, moved \
                 +{}, exit +{}, screened +{}",
                t.reconsidered - tally.reconsidered,
                t.on_outlook - tally.on_outlook,
                t.stayed - tally.stayed,
                t.trapped - tally.trapped,
                t.chose_move - tally.chose_move,
                t.chose_exit - tally.chose_exit,
                t.screened_out - tally.screened_out,
            );
        }
        tally = t;
        // Food flows by settlement.
        for (_, h) in pop.households.iter() {
            let now = kcal_flows(h);
            let before = seen_flows
                .get(&h.id)
                .cloned()
                .unwrap_or_else(|| vec![0.0; flows.len()]);
            if let Some(s) = h.settlement {
                let e = month_flows
                    .entry(s)
                    .or_insert_with(|| vec![0.0; flows.len()]);
                for (i, v) in now.iter().enumerate() {
                    e[i] += v - before[i];
                }
            }
            seen_flows.insert(h.id, now);
        }
        let doy = day.rem_euclid(DAYS_PER_YEAR);
        if doy % 30 == 0 || sim.now().day_index() >= end {
            println!("== {} ({label})", sim.date());
            for s in &sim.land().settlements {
                let mut hh: Vec<f64> = Vec::new();
                let (mut people, mut kcal) = (0usize, 0.0);
                let mut bands = [0u32; 5];
                let (mut t_stock, mut t_seed, mut t_ready, mut t_sown) = (0.0, 0.0, 0.0, 0.0);
                for (_, h) in pop.households.iter() {
                    if h.settlement == Some(s.id) && !h.members.is_empty() {
                        let k = household_kcal(&sim, &content, h);
                        people += h.members.len();
                        kcal += k;
                        hh.push(k / (h.members.len() as f64 * daily));
                        let st = civ_agents::population::stores_now(
                            h,
                            sim.now(),
                            &content.people.params,
                            &content.catalog.goods,
                        );
                        let goods = &content.catalog.goods;
                        t_stock += civ_agents::person::stock_kcal(&st, goods);
                        t_seed += civ_agents::person::reserve_food_kcal(&st, goods);
                        t_ready += civ_agents::person::food_kcal(&st, goods).0;
                        t_sown += sim
                            .land()
                            .fields
                            .iter()
                            .filter(|f| {
                                f.household == h.id && f.stage == civ_land::fields::FieldStage::Sown
                            })
                            .map(|f| f.area_ha())
                            .sum::<f64>();
                        for &m in &h.members {
                            if let Some(p) = pop.person(m) {
                                let d = civ_agents::population::depleted(
                                    p,
                                    sim.now(),
                                    &content.people.params,
                                );
                                bands[((d * 4.0) as usize).min(4)] += 1;
                            }
                        }
                    }
                }
                hh.sort_by(f64::total_cmp);
                let pd = people.max(1) as f64 * daily;
                println!(
                    "  {:<11} depleted by quarter of the reserve {bands:?}; a head: stock {:.0} \
                     days (ready {:.0}), seed {:.0} days ({:.0} kg in all); sown {t_sown:.1} ha",
                    s.name,
                    t_stock / pd,
                    t_ready / pd,
                    t_seed / pd,
                    t_seed / 3340.0
                );
                let f = month_flows.remove(&s.id).unwrap_or_default();
                if people == 0 && f.iter().all(|v| *v == 0.0) {
                    continue;
                }
                println!(
                    "  {:<11} {people:>3} people {:>2} hh, food {:>4.0} days a head (hh {:?}); \
                     month's food in person-days: {}",
                    s.name,
                    hh.len(),
                    kcal / (people.max(1) as f64 * daily),
                    hh.iter().map(|d| d.round() as i64).collect::<Vec<_>>(),
                    flows
                        .iter()
                        .zip(f.iter())
                        .filter(|(_, v)| v.abs() > 0.5 * daily)
                        .map(|(fl, v)| format!("{fl:?} {:.0}", v / daily))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
        // At the sowing window's opening and close, and after it: what each settlement's
        // households sowed, newcomers (moved in within the year) against those already there,
        // with the ground they hold, their seed and their plans.
        if let Some(crop) = content.catalog.crops.get(content.people.params.farm.crop)
            && [
                i64::from(crop.sow_from_day),
                i64::from(crop.sow_until_day) + 1,
                i64::from(crop.sow_until_day) + 30,
            ]
            .contains(&doy)
        {
            println!("== sowing at day {doy} ({label})");
            for s in &sim.land().settlements {
                // (households, people, ha held, ha sown, seed kg, with nothing sown)
                let mut part = [[0.0f64; 6]; 2];
                for (_, h) in pop.households.iter() {
                    if h.settlement != Some(s.id) || h.members.is_empty() {
                        continue;
                    }
                    let since = h
                        .members
                        .iter()
                        .filter_map(|m| pop.records.get(m)?.residence.last())
                        .filter(|st| st.why == civ_agents::ResidenceWhy::Moved)
                        .map(|st| st.since.day_index())
                        .max();
                    let new = since.is_some_and(|d| day - d < DAYS_PER_YEAR);
                    let st = civ_agents::population::stores_now(
                        h,
                        sim.now(),
                        &content.people.params,
                        goods,
                    );
                    let (mut ha, mut sown) = (0.0, 0.0);
                    for f in sim.land().fields.iter().filter(|f| f.household == h.id) {
                        ha += f.area_ha();
                        if matches!(
                            f.stage,
                            civ_land::fields::FieldStage::Sown
                                | civ_land::fields::FieldStage::Reaped
                        ) {
                            sown += f.area_ha();
                        }
                    }
                    let p = &mut part[usize::from(new)];
                    p[0] += 1.0;
                    p[1] += h.members.len() as f64;
                    p[2] += ha;
                    p[3] += sown;
                    p[4] += civ_agents::person::reserve_food_kcal(&st, goods) / 3340.0;
                    p[5] += f64::from(u8::from(sown <= 0.0));
                }
                if part[0][0] + part[1][0] == 0.0 {
                    continue;
                }
                for (i, who) in ["there before", "newcomers"].iter().enumerate() {
                    let p = part[i];
                    if p[0] == 0.0 {
                        continue;
                    }
                    println!(
                        "  {:<11} {who}: {} hh {} people; {:.1} ha held, {:.1} ha sown ({:.2} a \
                         head); seed {:.0} kg; {} hh with nothing sown",
                        s.name,
                        p[0],
                        p[1],
                        p[2],
                        p[3],
                        p[3] / p[1].max(1.0),
                        p[4],
                        p[5]
                    );
                }
                plan_parts(&sim, &content, s.id);
            }
        }
    }
    println!("== trace's moves by door (households, people): {doors:?}");
    let mut left: Vec<(f64, usize)> = left_by_good
        .iter()
        .enumerate()
        .map(|(g, kg)| (*kg, g))
        .filter(|x| x.0 > 0.5)
        .collect();
    left.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!(
        "== left by moving households: {:.0} kg; food {:.0} person-days: {}",
        left.iter().map(|x| x.0).sum::<f64>(),
        left.iter()
            .map(|(kg, g)| kg * goods[*g].kcal_per_kg)
            .sum::<f64>()
            / daily,
        left.iter()
            .take(15)
            .map(|(kg, g)| format!("{} {kg:.0}", goods[*g].name))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "== starved {starved}; in a household holding seed {starved_seed} ({starved_seed_kg:.0} \
         kg a member summed)"
    );
    if let Some(next) = check {
        let other =
            persist::load(next, &content).map_err(|e| format!("{}: {e}", next.display()))?;
        let print = |what: &str, s: &Sim| {
            let pop = s.people();
            let kcal: f64 = pop
                .households
                .iter()
                .map(|(_, h)| household_kcal(s, &content, h))
                .sum();
            let worn: f64 = pop
                .households
                .iter()
                .flat_map(|(_, h)| h.members.iter())
                .filter_map(|m| pop.person(*m))
                .map(|p| civ_agents::population::depleted(p, s.now(), &content.people.params))
                .sum();
            let by: Vec<String> = s
                .land()
                .settlements
                .iter()
                .map(|x| {
                    let n: usize = pop
                        .households
                        .iter()
                        .filter(|(_, h)| h.settlement == Some(x.id))
                        .map(|(_, h)| h.members.len())
                        .sum();
                    format!("{} {n}", x.name)
                })
                .collect();
            println!(
                "== check {what}: {}; living {}, households {}, records {}, chronicle {}, food \
                 {:.6e} kcal, depletion summed {worn:.6}; {}",
                s.date(),
                pop.living(),
                pop.households
                    .iter()
                    .filter(|(_, h)| !h.members.is_empty())
                    .count(),
                pop.records.len(),
                pop.chronicle.len(),
                kcal,
                by.join(", ")
            );
        };
        print("traced", &sim);
        print("saved ", &other);
    }
    Ok(())
}

/// The M10 demo's exodus (plan §8 36, first): from its last save's records and chronicle, each
/// settlement's people at each demo year's end and month, every household's move by route (a
/// giving-up move leaves goods behind; a residence review's does not), the kin each mover had
/// where it went and where it left, deaths by cause, the chronicle's food, harvest, flood,
/// outbreak and stayed entries, and what became of each settlement's people in its worst year.
/// The m10 world begins on day 60, so demo year N runs from day 60 + 365 (N - 1).
fn run_exodus(save: &Path) -> Result<(), String> {
    use civ_agents::{Cause, ChronicleKind as K, ResidenceWhy as W};
    use civ_core::SimTime;
    use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
    use std::collections::{BTreeSet, HashMap};
    #[derive(Default)]
    struct Agg {
        households: u32,
        people: u32,
        kin_there: u32,
        kin_home: u32,
        no_kin_there: u32,
        left_kg: f64,
        days: Vec<i64>,
        back: u32,
    }
    impl Agg {
        fn add(&mut self, people: usize, there: u32, home: u32, kg: f64, day: i64, back: bool) {
            self.back += u32::from(back);
            self.households += 1;
            self.people += people as u32;
            self.kin_there += there;
            self.kin_home += home;
            self.no_kin_there += u32::from(there == 0);
            self.left_kg += kg;
            self.days.push(day);
        }
        fn show(&self) -> String {
            let mut d = self.days.clone();
            d.sort_unstable();
            format!(
                "{} hh ({} going back) {} people; kin there {} home {}; hh with no kin there {}; \
                 left {:.0} kg; days {}..{} (median {})",
                self.households,
                self.back,
                self.people,
                self.kin_there,
                self.kin_home,
                self.no_kin_there,
                self.left_kg,
                d.first().copied().unwrap_or(0),
                d.last().copied().unwrap_or(0),
                d.get(d.len() / 2).copied().unwrap_or(0)
            )
        }
    }
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    let pop = sim.people();
    let start = 60i64;
    let year_of = |d: i64| (d - start).div_euclid(DAYS_PER_YEAR) + 1;
    let mo_of = |d: i64| (d - start).rem_euclid(DAYS_PER_YEAR) / 30;
    let t_of = |d: i64| SimTime::from_minutes(d * MINUTES_PER_DAY);
    let last_year = year_of(sim.now().day_index() - 1);
    println!(
        "== exodus of {} ({}), {} records",
        sim.date(),
        save.display(),
        pop.records.len()
    );
    println!("tally {:?}", pop.giving_up_tally);
    for s in &sim.land().settlements {
        println!(
            "settlement #{} {}: abandoned {:?}",
            s.id.get(),
            s.name,
            s.abandoned.map(|t| (year_of(t.day_index()), t.day_index()))
        );
    }
    let ids: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    let name = |s: Option<PermanentId>| place_name(&sim, s);
    let alive_in = |r: &civ_agents::PersonRecord, t: SimTime| -> Option<Option<PermanentId>> {
        if r.born <= t && r.died.is_none_or(|(d, _)| d > t) && r.left.is_none_or(|l| l > t) {
            Some(r.residence_at(t))
        } else {
            None
        }
    };
    let count_at = |t: SimTime| -> BTreeMap<PermanentId, usize> {
        let mut n = BTreeMap::new();
        for r in pop.records.values() {
            if let Some(Some(s)) = alive_in(r, t) {
                *n.entry(s).or_default() += 1;
            }
        }
        n
    };
    let header: String = ids
        .iter()
        .map(|&i| format!("{:>12}", name(Some(i))))
        .collect();
    println!("-- people at each demo year's end\n  year {header}");
    let mut ends: Vec<BTreeMap<PermanentId, usize>> = Vec::new();
    for y in 0..=last_year {
        let n = count_at(t_of(start + y * DAYS_PER_YEAR));
        println!(
            "  {y:>4} {}",
            ids.iter()
                .map(|i| format!("{:>12}", n.get(i).copied().unwrap_or(0)))
                .collect::<String>()
        );
        ends.push(n);
    }
    println!("-- people by month, years 5 to 12\n  y  mo {header}");
    for y in 5..=12.min(last_year) {
        for m in 0..12 {
            let n = count_at(t_of(start + (y - 1) * DAYS_PER_YEAR + m * 30));
            println!(
                "  {y:>2} {m:>2} {}",
                ids.iter()
                    .map(|i| format!("{:>12}", n.get(i).copied().unwrap_or(0)))
                    .collect::<String>()
            );
        }
    }
    // Kin, from the records: parents, their other children, and one's own children.
    let mut children: HashMap<PermanentId, Vec<PermanentId>> = HashMap::new();
    for r in pop.records.values() {
        for p in [r.mother, r.father].into_iter().flatten() {
            children.entry(p).or_default().push(r.id);
        }
    }
    let kin_of = |id: PermanentId| -> Vec<PermanentId> {
        let Some(r) = pop.records.get(&id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for p in [r.mother, r.father].into_iter().flatten() {
            out.push(p);
            out.extend(children.get(&p).into_iter().flatten().filter(|&&c| c != id));
        }
        out.extend(children.get(&id).into_iter().flatten());
        out.sort_unstable();
        out.dedup();
        out
    };
    // Giving-up moves: a LeftBehind entry the day they went, with the kilograms left.
    let mut left_behind: HashMap<(i64, PermanentId), f64> = HashMap::new();
    for e in &pop.chronicle {
        if e.kind == K::LeftBehind {
            for &p in &e.people {
                left_behind.insert((e.at.day_index(), p), e.number);
            }
        }
    }
    // Each household's move, from the chronicle's Moved and Fled entries.
    type MonthKey = (i64, i64, String, String, &'static str);
    type YearKey = (i64, String, String, &'static str);
    let mut by_month: BTreeMap<MonthKey, Agg> = BTreeMap::new();
    let mut by_year: BTreeMap<YearKey, Agg> = BTreeMap::new();
    for e in &pop.chronicle {
        if !matches!(e.kind, K::Moved | K::Fled) || e.people.is_empty() {
            continue;
        }
        let day = e.at.day_index();
        let before = SimTime::from_minutes(e.at.minutes() - 1);
        let from = pop
            .records
            .get(&e.people[0])
            .and_then(|r| r.residence_at(before));
        let route: &'static str = if e.kind == K::Fled {
            "fled"
        } else if e
            .people
            .iter()
            .any(|&p| left_behind.contains_key(&(day, p)))
        {
            "giving-up"
        } else {
            "review"
        };
        let kg = e
            .people
            .iter()
            .find_map(|&p| left_behind.get(&(day, p)).copied())
            .unwrap_or(0.0);
        let members: BTreeSet<PermanentId> = e.people.iter().copied().collect();
        let (mut there, mut home) = (0u32, 0u32);
        let mut seen = BTreeSet::new();
        for &m in &e.people {
            for k in kin_of(m) {
                if members.contains(&k) || !seen.insert(k) {
                    continue;
                }
                match pop.records.get(&k).and_then(|r| alive_in(r, before)) {
                    Some(s) if s == e.settlement => there += 1,
                    Some(s) if s == from => home += 1,
                    _ => {}
                }
            }
        }
        // Going back: a member lived where it goes before.
        let back = e.people.iter().any(|m| {
            pop.records.get(m).is_some_and(|r| {
                r.residence
                    .iter()
                    .any(|s| s.since < e.at && s.settlement == e.settlement)
            })
        });
        by_month
            .entry((
                year_of(day),
                mo_of(day),
                name(from),
                name(e.settlement),
                route,
            ))
            .or_default()
            .add(e.people.len(), there, home, kg, day, back);
        by_year
            .entry((year_of(day), name(from), name(e.settlement), route))
            .or_default()
            .add(e.people.len(), there, home, kg, day, back);
    }
    println!("-- moves by year, from, to, route");
    for ((y, f, t, r), a) in &by_year {
        println!("  y{y:>2} {f} -> {t} {r}: {}", a.show());
    }
    println!("-- moves by month, years 4 to 12");
    for ((y, m, f, t, r), a) in &by_month {
        if (4..=12).contains(y) {
            println!("  y{y:>2} m{m:>2} {f} -> {t} {r}: {}", a.show());
        }
    }
    // Deaths by year, place and cause; a newcomer had moved within two years.
    println!("-- deaths by year and place");
    let mut deaths: BTreeMap<(i64, String), BTreeMap<String, u32>> = BTreeMap::new();
    for r in pop.records.values() {
        let Some((t, cause)) = r.died else { continue };
        let stay = r.residence.iter().take_while(|s| s.since < t).last();
        let new = stay.is_some_and(|s| {
            matches!(s.why, W::Moved | W::Fled | W::Founded)
                && t.day_index() - s.since.day_index() < 2 * DAYS_PER_YEAR
        });
        let age = (t.day_index() - r.born.day_index()) as f64 / DAYS_PER_YEAR as f64;
        let band = if age < 1.0 {
            "<1"
        } else if age < 15.0 {
            "1-14"
        } else if age < 60.0 {
            "15-59"
        } else {
            "60+"
        };
        let c = if cause == Cause::Starvation {
            "hunger"
        } else {
            cause.key()
        };
        *deaths
            .entry((year_of(t.day_index()), name(r.residence_at(t))))
            .or_default()
            .entry(format!("{c}{} {band}", if new { "(new)" } else { "" }))
            .or_default() += 1;
    }
    for ((y, s), d) in &deaths {
        println!("  y{y:>2} {s}: {} {d:?}", d.values().sum::<u32>());
    }
    // Deaths of hunger by month and place (month 0 begins on calendar day 60).
    let mut hunger: BTreeMap<(i64, i64, String), u32> = BTreeMap::new();
    for r in pop.records.values() {
        if let Some((t, Cause::Starvation)) = r.died {
            let d = t.day_index();
            *hunger
                .entry((year_of(d), mo_of(d), name(r.residence_at(t))))
                .or_default() += 1;
        }
    }
    println!("-- deaths of hunger by month");
    for ((y, m, s), n) in &hunger {
        println!("  y{y:>2} m{m:>2} {s}: {n}");
    }
    // The chronicle's entries that bear on leaving.
    println!("-- chronicle, years 3 to 12");
    let mut stayed: BTreeMap<(i64, i64, String, i64), u32> = BTreeMap::new();
    for e in &pop.chronicle {
        let day = e.at.day_index();
        let y = year_of(day);
        if !(3..=12).contains(&y) {
            continue;
        }
        let what = match e.kind {
            K::Stayed => {
                *stayed
                    .entry((y, mo_of(day), name(e.settlement), e.number as i64))
                    .or_default() += 1;
                continue;
            }
            K::FoodRanShort => "food ran short, days",
            K::FoodRecovered => "food recovered, days",
            K::HarvestIn => "harvest in, kg",
            K::Flood => "flood",
            K::Outbreak => "outbreak",
            K::Raid => "raid",
            K::Fire => "fire",
            K::Coalition => "coalition step",
            K::SettlementFounded => "founded",
            K::Left => "left the map, people",
            K::StormDamage => "storm damage",
            K::LawDecided => "law decided",
            K::RevoltCalled | K::CoupCalled | K::Seceded => "unrest",
            _ => continue,
        };
        println!(
            "  y{y:>2} m{:>2} d{day} {:<12} {what} {:.0} {}",
            mo_of(day),
            name(e.settlement),
            e.number,
            e.name
        );
    }
    println!("-- stayed (number 1: stayed over another plan, 2: trapped), by month");
    for ((y, m, s, n), c) in &stayed {
        println!("  y{y:>2} m{m:>2} {s} stayed({n}) x{c}");
    }
    // What became of each settlement's people in its worst year.
    println!("-- fates in each settlement's worst year");
    for &s in &ids {
        let worst = (1..last_year)
            .filter_map(|y| {
                let a = ends.get(y as usize - 1)?.get(&s).copied().unwrap_or(0) as i64;
                let b = ends.get(y as usize)?.get(&s).copied().unwrap_or(0) as i64;
                (a >= 40).then_some((a - b, y))
            })
            .max();
        let Some((drop, y)) = worst else { continue };
        if drop < 40 {
            continue;
        }
        let t0 = t_of(start + (y - 1) * DAYS_PER_YEAR);
        for span in [1i64, 2] {
            let t1 = t_of(start + (y - 1 + span) * DAYS_PER_YEAR);
            let mut fate: BTreeMap<String, u32> = BTreeMap::new();
            let mut cohort = 0;
            for r in pop.records.values() {
                if alive_in(r, t0) != Some(Some(s)) {
                    continue;
                }
                cohort += 1;
                let k = match alive_in(r, t1) {
                    Some(Some(x)) if x == s => "stayed".to_string(),
                    Some(Some(x)) => format!("alive in {}", name(Some(x))),
                    Some(None) => "alive off-map".to_string(),
                    None => match r.died.filter(|(d, _)| *d <= t1) {
                        Some((d, cause)) => {
                            let at = r.residence_at(d);
                            let c = if cause == Cause::Starvation {
                                "hunger"
                            } else {
                                cause.key()
                            };
                            if at == Some(s) {
                                format!("died at home of {c}")
                            } else {
                                format!("died after moving to {} of {c}", name(at))
                            }
                        }
                        None => "left the map".to_string(),
                    },
                };
                *fate.entry(k).or_default() += 1;
            }
            println!(
                "  {} year {y} (+{span}): {cohort} at the start; {fate:?}",
                name(Some(s))
            );
        }
    }
    // The world's ledger by demo year: births, deaths by cause, those who left the map.
    println!("-- the world by year: people at the start, born, died by cause, left the map");
    for y in 1..=last_year {
        let (a, b) = (start + (y - 1) * DAYS_PER_YEAR, start + y * DAYS_PER_YEAR);
        let within = |t: SimTime| (a..b).contains(&t.day_index());
        let (mut born, mut left, mut arrived) = (0, 0, 0);
        let mut died: BTreeMap<&str, u32> = BTreeMap::new();
        for r in pop.records.values() {
            if within(r.born) && r.origin == civ_agents::Origin::Born {
                born += 1;
            }
            if r.residence
                .iter()
                .any(|s| s.why == W::Arrived && within(s.since))
            {
                arrived += 1;
            }
            if let Some((t, c)) = r.died
                && within(t)
            {
                *died
                    .entry(if c == Cause::Starvation {
                        "hunger"
                    } else {
                        c.key()
                    })
                    .or_default() += 1;
            }
            if r.left.is_some_and(within) {
                left += 1;
            }
        }
        let at: usize = ends.get(y as usize - 1).map_or(0, |n| n.values().sum());
        println!(
            "  y{y:>2}: {at} at the start; born {born}; arrived {arrived}; died {} {died:?}; left \
             the map {left}",
            died.values().sum::<u32>()
        );
    }
    // When in the year each settlement's newcomers came, against the sowing window.
    if let Some(crop) = content.catalog.crops.get(content.people.params.farm.crop) {
        let (from, until) = (i64::from(crop.sow_from_day), i64::from(crop.sow_until_day));
        println!("-- arrivals by move against the sowing window (days {from} to {until})");
        let mut when: BTreeMap<(i64, String), [u32; 3]> = BTreeMap::new();
        for e in &pop.chronicle {
            if e.kind != K::Moved {
                continue;
            }
            let doy = e.at.day_index().rem_euclid(DAYS_PER_YEAR);
            let i = if doy < from {
                0
            } else if doy <= until {
                1
            } else {
                2
            };
            when.entry((year_of(e.at.day_index()), name(e.settlement)))
                .or_default()[i] += e.people.len() as u32;
        }
        for ((y, s), n) in &when {
            println!(
                "  y{y:>2} into {s}: before {}, within {}, after {}",
                n[0], n[1], n[2]
            );
        }
    }
    // What the ground about each hearth gave, by the year reaped (calendar year N's harvest is
    // demo year N's): each field's harvest records, the field counted to its nearest hearth.
    println!("-- reaped by nearest hearth: hectares, tonnes, and kg a head of the year's end");
    let mut reaped: BTreeMap<(i32, PermanentId), (f64, f64)> = BTreeMap::new();
    for f in &sim.land().fields {
        let (x, y) = f.rect.centre_m();
        let Some(near) = sim.land().settlements.iter().min_by(|a, b| {
            let da = (a.hearth_m.0 - x).hypot(a.hearth_m.1 - y);
            let db = (b.hearth_m.0 - x).hypot(b.hearth_m.1 - y);
            da.total_cmp(&db)
        }) else {
            continue;
        };
        for r in &f.soil.record {
            let e = reaped.entry((r.year, near.id)).or_default();
            e.0 += f.area_ha();
            e.1 += f64::from(r.kg_per_ha) * f.area_ha();
        }
    }
    for ((y, s), (ha, kg)) in &reaped {
        let people = ends
            .get(*y as usize)
            .and_then(|n| n.get(s))
            .copied()
            .unwrap_or(0);
        // A field keeps its last eight harvests (`soil::RECORD_KEPT`): years before 8 are partial.
        if !(8..=12).contains(y) || *kg < 1.0 {
            continue;
        }
        println!(
            "  y{y:>2} {:<12} {ha:>6.1} ha {:>6.1} t; {} people at the year's end, {:.0} kg a head",
            name(Some(*s)),
            kg / 1000.0,
            people,
            kg / people.max(1) as f64
        );
    }
    Ok(())
}

/// One household of the settlement read at the sowing window (plan §8 37, seventh): what it held
/// and planned as the window opened, and what its people and hired hands did there day by day.
#[derive(Default)]
struct Sower {
    members: usize,
    labour: f64,
    arrived: Option<i64>,
    from: String,
    home_to_hearth_m: f64,
    daily: Vec<(i64, f64, f64)>,
    minutes: BTreeMap<String, f64>,
    hired_in_min: f64,
    offered: Vec<(i64, f64, f64)>,
    sown_this_season: f64,
}

/// Lives `save` `days` days with the demo's resolution restored (`restore_focus`), and for every
/// household of settlement `name` prints, as the sowing window opens and at its close, the ground
/// it holds (area, stage, walk from its home and the hearth, the settlement whose hearth is
/// nearest), its seed and its plan; and through the window, each day, the hours its own fields
/// were brought on, its members' blocks by activity, hired hands' blocks on its fields, and the
/// sowing it offered for hire. Read only: nothing is changed.
fn sowers(
    save: &Path,
    days: u32,
    check: Option<&Path>,
    name: &str,
    reasons: bool,
) -> Result<(), String> {
    use civ_agents::farm;
    use civ_core::SimTime;
    use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
    use civ_land::fields::FieldStage;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let params = &content.people.params;
    let goods = &content.catalog.goods;
    let crop = content
        .catalog
        .crops
        .get(params.farm.crop)
        .ok_or("no crop")?
        .clone();
    let kcal = goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
    let daily_kcal = params.household.daily_kcal_per_person;
    let mut sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    sim.set_speed(civ_sim::SPEED_MAX)
        .map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    restore_focus(&mut sim);
    let begun = sim.now();
    let mut sown_at_close: BTreeMap<PermanentId, f64> = BTreeMap::new();
    let mut close_day = 0i64;
    let mut place_fields: std::collections::BTreeSet<PermanentId> = Default::default();
    let place = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.name == name)
        .map(|s| (s.id, s.hearth_m))
        .ok_or("no such settlement")?;
    println!(
        "== sowers of {name} from {} ({}); household-resolved {:?}",
        sim.date(),
        save.display(),
        sim.household_resolved()
    );
    let dist = |a: (f32, f32), b: (f32, f32)| f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1));
    let to_sow = |f: &civ_land::Field| -> f64 {
        let left = (f.stage_work_h(&crop) - f64::from(f.work_h)).max(0.0);
        match f.stage {
            FieldStage::Fallow => left + crop.sow_h_per_ha * f.area_ha(),
            FieldStage::Prepared => left,
            _ => 0.0,
        }
    };
    let workable = sim
        .land()
        .climatology
        .workable_share
        .first()
        .copied()
        .unwrap_or(1.0);
    let share = farm::plan_share(
        workable,
        params.farm.peak_work_hours_per_day / params.farm.work_hours_per_day.max(1e-9),
    );
    let mut book: BTreeMap<PermanentId, Sower> = BTreeMap::new();
    let end = sim.now().day_index() + i64::from(days);
    let (open, close) = (
        i64::from(crop.sow_from_day),
        i64::from(crop.sow_until_day) + 1,
    );
    let prepare = i64::from(crop.prepare_from_day);
    // Describes household `h` now: its ground, seed, plan and hunger.
    let describe = |sim: &Sim, h: &civ_agents::Household| -> String {
        let day = sim.now().day_index();
        let st = civ_agents::population::stores_now(h, sim.now(), params, goods);
        let seed = st.get(crop.seed_good).copied().unwrap_or(0.0);
        let grain = st.get(crop.good).copied().unwrap_or(0.0);
        let n = h.members.len().max(1) as f64 * daily_kcal;
        let stock = civ_agents::person::stock_kcal(&st, goods) / n;
        let fields: Vec<&civ_land::Field> = sim
            .land()
            .fields
            .iter()
            .filter(|f| f.household == h.id)
            .collect();
        let held: f64 = fields.iter().map(|f| f.area_ha()).sum();
        let expected = farm::expected_yield_kg_ha(fields.iter().copied(), &crop, day);
        let need = farm::need_area_ha(h.members.len(), params, &crop, kcal, expected);
        let cap: f64 = h
            .members
            .iter()
            .filter_map(|m| sim.people().person(*m))
            .map(|q| {
                civ_agents::params::interpolate(&params.capacity_by_age, q.age_years(sim.now()))
            })
            .sum();
        let labour = cap * params.farm.work_hours_per_day;
        let begun = farm::begun_ha(fields.iter().copied(), params.farm.crop);
        let plan = farm::plan_area_ha(need, begun, labour, share, &crop);
        let sown: f64 = fields
            .iter()
            .filter(|f| f.stage == FieldStage::Sown)
            .map(|f| f.area_ha())
            .sum();
        let protected = farm::protected_seed(&crop, plan, sown, day).map_or(0.0, |p| p.1);
        let view = farm::FarmView {
            crop: &crop,
            kcal_per_kg: kcal,
            fields: fields.clone(),
            day,
            labour_per_day: labour,
            seed_kg: seed.max(0.0),
            room: 0.5,
            need_kg: farm::need_grain_kg(h.members.len(), params, kcal),
            plan_yield_share: params.farm.plan_yield_share,
            workable_share: workable,
            peak_ratio: params.farm.peak_work_hours_per_day
                / params.farm.work_hours_per_day.max(1e-9),
            climatology: Some(&sim.land().climatology),
            manuring: None,
            carry_kg: params.household.carry_kg,
            carry_load_min: params.farm.carry_load_min,
        };
        let cropping: Vec<PermanentId> = view.cropping().iter().map(|f| f.id).collect();
        let worn = h
            .members
            .iter()
            .filter_map(|m| sim.people().person(*m))
            .map(|p| civ_agents::population::depleted(p, sim.now(), params))
            .fold(0.0f64, f64::max);
        let mut out = format!(
            "{} people, labour {labour:.1} h/day; seed {seed:.0} kg (protected {protected:.0}), \
             grain {grain:.0} kg, stock {stock:.0} days a head, most worn {worn:.2}; held \
             {held:.2} ha, need {need:.2}, begun {begun:.2}, plan {plan:.2}, cropping {:.2} ha; \
             fields:",
            h.members.len(),
            fields
                .iter()
                .filter(|f| cropping.contains(&f.id))
                .map(|f| f.area_ha())
                .sum::<f64>()
        );
        for f in &fields {
            let c = f.rect.centre_m();
            let near = sim
                .land()
                .settlements
                .iter()
                .min_by(|a, b| dist(a.hearth_m, c).total_cmp(&dist(b.hearth_m, c)))
                .map_or("-".to_string(), |s| s.name.clone());
            let holder = match f.holder {
                civ_land::Party::Household(x) if x == h.id => "own".to_string(),
                civ_land::Party::Household(x) => format!("hh{}", x.get()),
                civ_land::Party::Settlement(_) => "settlement".to_string(),
            };
            out += &format!(
                " [#{} {:.2} ha {:?} {:.0}h{} home {:.0} m, hearth {:.0} m, near {near}, \
                 {holder}{}{}{}]",
                f.id.get(),
                f.area_ha(),
                f.stage,
                f.work_h,
                if f.broken { "" } else { " unbroken" },
                dist(h.home, c),
                dist(place.1, c),
                if f.left_by.is_some() { ", left_by" } else { "" },
                if f.reserved.is_some() {
                    ", reserved"
                } else {
                    ""
                },
                if cropping.contains(&f.id) {
                    ", cropping"
                } else {
                    ", resting"
                },
            );
        }
        out
    };
    while sim.now().day_index() < end {
        let day0 = sim.now().day_index();
        let doy0 = day0.rem_euclid(DAYS_PER_YEAR);
        let in_window = (prepare..=close).contains(&doy0);
        // Before the day: each household of the place, and its fields' work to sow.
        let mut before: BTreeMap<PermanentId, (PermanentId, f64)> = BTreeMap::new();
        let mut field_of: Vec<(civ_land::RectCm, PermanentId)> = Vec::new();
        if in_window {
            let offers = sim.field_hire_offers();
            for (_, h) in sim.people().households.iter() {
                if h.settlement != Some(place.0) || h.members.is_empty() {
                    continue;
                }
                let e = book.entry(h.id).or_default();
                if e.members == 0 {
                    e.members = h.members.len();
                    e.home_to_hearth_m = dist(h.home, place.1);
                    // The latest move among its members, and where from.
                    for m in &h.members {
                        let Some(r) = sim.people().records.get(m) else {
                            continue;
                        };
                        let n = r.residence.len();
                        if let Some(last) = r.residence.last()
                            && last.why == civ_agents::ResidenceWhy::Moved
                            && e.arrived.is_none_or(|d| last.since.day_index() > d)
                        {
                            e.arrived = Some(last.since.day_index());
                            e.from = if n >= 2 {
                                place_name(&sim, r.residence[n - 2].settlement)
                            } else {
                                "-".into()
                            };
                        }
                    }
                }
                if let Some((_, o)) = offers.iter().find(|(x, _)| *x == h.id) {
                    e.offered.push((doy0, o.hours, o.kg_per_hour));
                }
                e.labour = h
                    .members
                    .iter()
                    .filter_map(|m| sim.people().person(*m))
                    .map(|q| {
                        civ_agents::params::interpolate(
                            &params.capacity_by_age,
                            q.age_years(sim.now()),
                        )
                    })
                    .sum::<f64>();
            }
            for f in &sim.land().fields {
                if book.contains_key(&f.household) {
                    before.insert(f.id, (f.household, to_sow(f)));
                    field_of.push((f.rect, f.household));
                }
            }
            if doy0 == open {
                place_fields = before.keys().copied().collect();
            }
            if doy0 == open || doy0 == close || doy0 == prepare + 1 {
                println!("== {name} at day {doy0} ({})", sim.date());
                for (_, h) in sim.people().households.iter() {
                    if h.settlement != Some(place.0) || h.members.is_empty() {
                        continue;
                    }
                    let e = book.get(&h.id);
                    println!(
                        "  hh{} (arrived {} from {}, home {:.0} m from the hearth): {}",
                        h.id.get(),
                        e.and_then(|e| e.arrived)
                            .map_or("-".to_string(), |d| format!(
                                "{}-{}",
                                d.div_euclid(DAYS_PER_YEAR),
                                d.rem_euclid(DAYS_PER_YEAR)
                            )),
                        e.map_or("-", |e| e.from.as_str()),
                        e.map_or(0.0, |e| e.home_to_hearth_m),
                        describe(&sim, h)
                    );
                }
            }
        }
        // `--reasons`: what each household's own preparing and sowing options found today
        // (`FarmView::best`, as the decision reads it, with the walks its people's decisions
        // read): the field chosen, or the `Reason` none was. It borrows a context the way a
        // test does, which lays the walking grid again: the run after it is a sibling path.
        if reasons && (doy0 == open || doy0 == open + 20) {
            let ids: Vec<PermanentId> = sim
                .people()
                .households
                .iter()
                .filter(|(_, h)| h.settlement == Some(place.0) && !h.members.is_empty())
                .map(|(_, h)| h.id)
                .collect();
            let session = |task: civ_land::FieldTask| {
                content
                    .catalog
                    .activities
                    .iter()
                    .filter(|a| a.task == Some(task))
                    .map(|a| f64::from(a.max_minutes) / 60.0)
                    .fold(0.0, f64::max)
            };
            let lines = sim.with_ctx_for_tests(|pop, ctx| {
                let mut out = Vec::new();
                for id in ids {
                    let Some(h) = pop.household(id) else { continue };
                    let day = ctx.now.day_index();
                    let st = civ_agents::population::stores_now(h, ctx.now, params, goods);
                    let seed = st.get(crop.seed_good).copied().unwrap_or(0.0).max(0.0);
                    let fields: Vec<&civ_land::Field> =
                        ctx.land.fields.iter().filter(|f| f.household == id).collect();
                    let cap: f64 = h
                        .members
                        .iter()
                        .filter_map(|m| pop.person(*m))
                        .map(|q| {
                            civ_agents::params::interpolate(&params.capacity_by_age, q.age_years(ctx.now))
                        })
                        .sum();
                    let view = farm::FarmView {
                        crop: &crop,
                        kcal_per_kg: kcal,
                        fields: fields.clone(),
                        day,
                        labour_per_day: cap * params.farm.work_hours_per_day,
                        seed_kg: seed,
                        room: 0.5,
                        need_kg: farm::need_grain_kg(h.members.len(), params, kcal),
                        plan_yield_share: params.farm.plan_yield_share,
                        workable_share: workable,
                        peak_ratio: params.farm.peak_work_hours_per_day
                            / params.farm.work_hours_per_day.max(1e-9),
                        climatology: Some(&ctx.land.climatology),
                        manuring: None,
                        carry_kg: params.household.carry_kg,
                        carry_load_min: params.farm.carry_load_min,
                    };
                    let walk = |f: &civ_land::Field| pop.walk_to_field_for_tests(ctx, id, f.id);
                    let dry = |_: &civ_land::RectCm| None;
                    let cropping = view.cropping();
                    let walks: Vec<String> = cropping
                        .iter()
                        .map(|f| walk(f).map_or("-".to_string(), |w| format!("{w:.0}")))
                        .collect();
                    let show = |r: Result<civ_agents::decide::FieldOption, civ_agents::Reason>| {
                        match r {
                            Ok(o) => format!(
                                "field #{} walk {:.0} min, {:.0} kcal/h, {:.1} h left, urgency {:.2}",
                                o.field.map_or(0, |f| f.get()),
                                o.walk_min,
                                o.kcal_per_hour,
                                o.hours_left,
                                o.urgency
                            ),
                            Err(why) => format!("none: {why:?}"),
                        }
                    };
                    let prep = view.best(
                        civ_land::FieldTask::Prepare,
                        session(civ_land::FieldTask::Prepare),
                        None,
                        &walk,
                        &dry,
                    );
                    let sow = view.best(
                        civ_land::FieldTask::Sow,
                        session(civ_land::FieldTask::Sow),
                        None,
                        &walk,
                        &dry,
                    );
                    out.push(format!(
                        "  hh{} seed {seed:.0} kg; cropping walks (min) [{}]; new ground wanted {}; \
                         prepare: {}; sow: {}",
                        id.get(),
                        walks.join(" "),
                        view.wants_new_field(
                            params.farm.field_m * params.farm.field_m / 10_000.0,
                            0.0
                        ),
                        show(prep),
                        show(sow)
                    ));
                }
                out
            });
            println!("== {name}'s own field options at day {doy0} (dry ground assumed)");
            for l in lines {
                println!("{l}");
            }
        }
        sim.advance_minutes(MINUTES_PER_DAY)
            .map_err(|e| e.to_string())?;
        if !in_window {
            continue;
        }
        // The day's field work on each household's own fields, hours to sow brought on.
        let mut done: BTreeMap<PermanentId, f64> = BTreeMap::new();
        for f in &sim.land().fields {
            if let Some(&(hh, was)) = before.get(&f.id)
                && hh == f.household
            {
                *done.entry(hh).or_default() += (was - to_sow(f)).max(0.0);
            }
        }
        // Each member's blocks of the day just lived, by activity, sampled every five minutes;
        // and anyone's work for hire on a field of the place's households.
        let now = sim.now();
        let probe_at = |m: PermanentId| -> Option<SimTime> {
            for base in [now, now.plus_minutes(-MINUTES_PER_DAY)] {
                if sim.people().day_block(m, base.plus_minutes(720)).is_some()
                    || sim.people().day_block(m, base.plus_minutes(60)).is_some()
                {
                    return Some(base);
                }
            }
            None
        };
        let mut hired: BTreeMap<PermanentId, f64> = BTreeMap::new();
        for (_, h) in sim.people().households.iter() {
            for &m in &h.members {
                let Some(base) = probe_at(m) else { continue };
                let mine = h.settlement == Some(place.0);
                for k in (0..MINUTES_PER_DAY).step_by(5) {
                    let Some(b) = sim.people().day_block(m, base.plus_minutes(k)) else {
                        continue;
                    };
                    if b.asleep {
                        continue;
                    }
                    let a = &content.catalog.activities[usize::from(b.def)];
                    if a.behavior == civ_agents::Behavior::Hire {
                        let x = (b.at.0 * 100.0) as i32;
                        let y = (b.at.1 * 100.0) as i32;
                        if let Some((_, owner)) = field_of
                            .iter()
                            .find(|(r, _)| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
                        {
                            *hired.entry(*owner).or_default() += 5.0;
                        }
                    }
                    if mine && let Some(e) = book.get_mut(&h.id) {
                        *e.minutes.entry(a.name.clone()).or_default() += 5.0;
                    }
                }
            }
        }
        let doy = sim.now().day_index().rem_euclid(DAYS_PER_YEAR);
        for (id, e) in book.iter_mut() {
            let d = done.get(id).copied().unwrap_or(0.0);
            let hi = hired.get(id).copied().unwrap_or(0.0);
            e.hired_in_min += hi;
            e.daily.push((doy0, d, hi / 60.0));
        }
        if doy == close + 1 {
            // Ground sown this season, by household.
            for f in &sim.land().fields {
                if f.stage == FieldStage::Sown
                    && f.sown_day >= sim.now().day_index() - DAYS_PER_YEAR / 2
                    && let Some(e) = book.get_mut(&f.household)
                {
                    e.sown_this_season += f.area_ha();
                    sown_at_close.insert(f.id, f.area_ha());
                    close_day = sim.now().day_index();
                }
            }
            println!(
                "== {name}'s households through the window (to {})",
                sim.date()
            );
            for (id, e) in &book {
                let alive = sim.people().household(*id).is_some();
                let mins: Vec<String> = e
                    .minutes
                    .iter()
                    .filter(|(_, m)| **m >= 60.0)
                    .map(|(k, m)| format!("{k} {:.0}", m / 60.0))
                    .collect();
                let field_h: f64 = e.daily.iter().map(|d| d.1).sum();
                println!(
                    "  hh{}{} members {} capacity {:.2}, arrived {} from {}; sown {:.2} ha; own \
                     fields brought on {field_h:.0} h, hired in {:.0} h; offered on {} days \
                     (last {:?}); hours by activity: {}",
                    id.get(),
                    if alive { "" } else { " (gone)" },
                    e.members,
                    e.labour,
                    e.arrived.map_or("-".to_string(), |d| format!(
                        "{}-{}",
                        d.div_euclid(DAYS_PER_YEAR),
                        d.rem_euclid(DAYS_PER_YEAR)
                    )),
                    e.from,
                    e.sown_this_season,
                    e.hired_in_min / 60.0,
                    e.offered.len(),
                    e.offered.last(),
                    mins.join(", ")
                );
                println!(
                    "    daily field hours: {}",
                    e.daily
                        .iter()
                        .map(|d| format!(
                            "{}:{:.1}{}",
                            d.0,
                            d.1,
                            if d.2 > 0.0 {
                                format!("+{:.1}", d.2)
                            } else {
                                String::new()
                            }
                        ))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
        }
    }
    if let Some(next) = check {
        let other =
            persist::load(next, &content).map_err(|e| format!("{}: {e}", next.display()))?;
        for (what, s) in [("replayed", &sim), ("saved", &other)] {
            let pop = s.people();
            let by: Vec<String> = s
                .land()
                .settlements
                .iter()
                .map(|x| {
                    let n: usize = pop
                        .households
                        .iter()
                        .filter(|(_, h)| h.settlement == Some(x.id))
                        .map(|(_, h)| h.members.len())
                        .sum();
                    format!("{} {n}", x.name)
                })
                .collect();
            println!(
                "== check {what}: {}; living {}, records {}, chronicle {}; {}",
                s.date(),
                pop.living(),
                pop.records.len(),
                pop.chronicle.len(),
                by.join(", ")
            );
        }
        // The run's own record to the replay's day, read from the later save: the chronicle,
        // deaths and moves dated from the load to now; and the fields of the place's households
        // sown this window in the replay against those the run reaped the harvest after it.
        let (from, until) = (begun, sim.now());
        let chron = |s: &Sim| -> Vec<String> {
            s.people()
                .chronicle
                .iter()
                .filter(|c| c.at > from && c.at <= until)
                .map(|c| {
                    format!(
                        "{} {:?} {:?} {:?}",
                        c.at.minutes(),
                        c.kind,
                        c.settlement,
                        c.people
                    )
                })
                .collect()
        };
        let (a, b) = (chron(&sim), chron(&other));
        let first = a.iter().zip(&b).position(|(x, y)| x != y);
        println!(
            "== check chronicle {}..{}: replayed {} entries, saved {}; first difference at entry \
             {:?}: {:?} against {:?}",
            from.day_index(),
            until.day_index(),
            a.len(),
            b.len(),
            first,
            first.and_then(|i| a.get(i)),
            first.and_then(|i| b.get(i))
        );
        type Ev = std::collections::BTreeSet<(i64, u64, String)>;
        let events = |s: &Sim| -> (Ev, Ev) {
            let (mut died, mut moved) = (Ev::new(), Ev::new());
            for r in s.people().records.values() {
                if let Some((t, cause)) = r.died
                    && t > from
                    && t <= until
                {
                    died.insert((t.minutes(), r.id.get(), format!("{cause:?}")));
                }
                for st in &r.residence {
                    if st.since > from && st.since <= until {
                        moved.insert((
                            st.since.minutes(),
                            r.id.get(),
                            format!("{:?} {:?}", st.why, st.settlement),
                        ));
                    }
                }
            }
            (died, moved)
        };
        let ((da, ma), (db, mb)) = (events(&sim), events(&other));
        println!(
            "== check deaths: replayed {}, saved {}, in both {}; residences begun: replayed {}, \
             saved {}, in both {}; first death apart {:?}; first move apart {:?}",
            da.len(),
            db.len(),
            da.intersection(&db).count(),
            ma.len(),
            mb.len(),
            ma.intersection(&mb).count(),
            da.symmetric_difference(&db).next(),
            ma.symmetric_difference(&mb).next()
        );
        let year = civ_land::calendar_year(close_day);
        let reaped: BTreeMap<PermanentId, f64> = other
            .land()
            .fields
            .iter()
            .filter(|f| f.soil.record.iter().any(|r| r.year == year))
            .map(|f| (f.id, f.area_ha()))
            .collect();
        let (mut both, mut only_replay, mut only_run) = (0.0, 0.0, 0.0);
        for (id, ha) in &sown_at_close {
            if reaped.contains_key(id) {
                both += ha;
            } else {
                only_replay += ha;
            }
        }
        for (id, ha) in &reaped {
            if place_fields.contains(id) && !sown_at_close.contains_key(id) {
                only_run += ha;
            }
        }
        println!(
            "== check {name}'s fields (those its households worked at the window's opening): \
             sown in the replay and reaped by the run in year {year} {both:.2} ha; sown in the \
             replay only {only_replay:.2}; reaped by the run only {only_run:.2}"
        );
    }
    Ok(())
}
