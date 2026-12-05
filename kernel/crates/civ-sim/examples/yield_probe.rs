//! A diagnostic probe (scratch branch, never merged): what each settlement's fields gave, year
//! by year, from their harvest records (`FieldSoil::record`), against the grain its people need.
//! Loads each save given and prints, per settlement and calendar year reaped, the fields and
//! hectares reaped, the mean yield a hectare, the grain in all, what held the harvests back, and
//! the settlement's people at the save against their year's grain need. Nothing is lived.
//!
//! ```sh
//! cargo run --profile simcheck -p civ-sim --example yield_probe -- <save> [<save> ...]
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
    let live_years = args
        .iter()
        .position(|a| a == "--live")
        .and_then(|i| args.get(i + 1))
        .and_then(|y| y.parse::<u32>().ok());
    let saves: Vec<PathBuf> = args
        .iter()
        .filter(|a| !a.starts_with("--") && a.parse::<u32>().is_err())
        .map(PathBuf::from)
        .collect();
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
    if let Some(days) = args
        .iter()
        .position(|a| a == "--floods-live")
        .and_then(|i| args.get(i + 1))
        .and_then(|d| d.parse::<i64>().ok())
    {
        return match saves.first().map(|s| floods_live(s, days)) {
            Some(Ok(())) => ExitCode::SUCCESS,
            Some(Err(e)) => {
                eprintln!("yield_probe: {e}");
                ExitCode::FAILURE
            }
            None => ExitCode::FAILURE,
        };
    }
    if args.iter().any(|a| a == "--spoil") {
        return match run_spoil(&saves) {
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
#[allow(clippy::collapsible_if)]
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
                if f.stage == FieldStage::Sown && f.sown_day >= year * DAYS_PER_YEAR {
                    if let Some(s) = sim
                        .people()
                        .household(f.household)
                        .and_then(|h| h.settlement)
                    {
                        *sown.entry(s).or_default() += f.area_ha();
                    }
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

fn run_spoil(saves: &[PathBuf]) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    for save in saves {
        let sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
        println!("== {} ({})", sim.date(), save.display());
        count_spoil(&sim, &content);
    }
    Ok(())
}

/// The food household `h` keeps now on raised floors, in lofts and on other floors under its
/// roofs, and in the open, kilograms (as `check_household_at` shares it out).
fn food_by_room(sim: &Sim, content: &civ_content::ContentRegistry, h: PermanentId) -> [f64; 4] {
    let pop = sim.people();
    let goods = &content.catalog.goods;
    let Some(x) = pop.household(h) else {
        return [0.0; 4];
    };
    let mut room = [0.0; 3];
    for b in sim.land().buildings.iter().filter(|b| b.household == h) {
        for (a, v) in room
            .iter_mut()
            .zip(civ_agents::population::room_of(b, &content.catalog))
        {
            if v.is_finite() {
                *a += v;
            }
        }
    }
    let stores = civ_agents::population::stores_now(x, sim.now(), &content.people.params, goods);
    let fill = civ_agents::person::Keeping::fill(&stores, goods, room);
    let kept = [0, 1, 2].map(|k| fill[k].iter().sum::<f64>());
    let food: f64 = stores
        .iter()
        .zip(goods.iter())
        .filter(|(_, g)| g.sheltered_half_life_days > 0.0)
        .map(|(kg, _)| kg.max(0.0))
        .sum();
    [kept[0], kept[1], kept[2], food - kept.iter().sum::<f64>()]
}

/// Stores spoiled by floods (plan §8 36, third): the high waters that spoiled stores, by year
/// and by reach (its order, mean flow, bankfull and drainage area); the households that
/// remember a store lost to water (the last `memory_years`), with their home's height above
/// drainage (HAND), its compartment's reach, the buildings of theirs the water has stood in and
/// where their food lies now (raised floors, lofts, other floors, the open); and per settlement
/// its buildings by the HAND of their cell.
fn count_spoil(sim: &Sim, content: &civ_content::ContentRegistry) {
    use civ_core::time::DAYS_PER_YEAR;
    let pop = sim.people();
    let land = sim.land();
    let map = sim.map();
    let fp = &land.floodplain;
    let cell_of = |p: (f32, f32)| civ_agents::population::cell_of(map, p);
    let hand = |c: usize| fp.cell_hand.get(c).copied().unwrap_or(f32::NAN);
    let reach_of = |c: usize| fp.cell_reach.get(c).copied().unwrap_or(u32::MAX);
    let year = |day: i64| day.div_euclid(DAYS_PER_YEAR) + 1;
    let name = |s: Option<PermanentId>| {
        s.and_then(|s| land.settlements.iter().find(|t| t.id == s))
            .map_or_else(|| "-".to_owned(), |t| t.name.clone())
    };
    println!(
        "  map {}x{} cells of {} m; {} reaches",
        map.width,
        map.height,
        map.cell_size_m,
        map.reaches.len()
    );
    let hws = &pop.floods.high_waters;
    let total: f64 = hws.iter().map(|h| f64::from(h.spoiled_kg)).sum();
    let spoiling = hws.iter().filter(|h| h.spoiled_kg > 0.0).count();
    println!(
        "  high waters {}, {} of them spoiled stores, {:.0} kg in all",
        hws.len(),
        spoiling,
        total
    );
    let mut by_year: BTreeMap<i64, (u32, u32, f64)> = BTreeMap::new();
    let mut by_reach: BTreeMap<u16, (u32, u32, f64, f32, Option<PermanentId>)> = BTreeMap::new();
    for h in hws {
        let y = by_year.entry(year(h.began.day_index())).or_default();
        y.0 += 1;
        let r = by_reach.entry(h.reach).or_default();
        r.0 += 1;
        r.3 = r.3.max(h.peak_discharge);
        r.4 = r.4.or(h.settlement);
        if h.spoiled_kg > 0.0 {
            y.1 += 1;
            y.2 += f64::from(h.spoiled_kg);
            r.1 += 1;
            r.2 += f64::from(h.spoiled_kg);
        }
    }
    let years: Vec<String> = by_year
        .iter()
        .filter(|(_, v)| v.2 > 0.0)
        .map(|(y, v)| format!("{y}: {:.0} kg in {} of {}", v.2, v.1, v.0))
        .collect();
    println!("  by year: {}", years.join("; "));
    let mut reaches: Vec<_> = by_reach.iter().filter(|(_, v)| v.2 > 0.0).collect();
    reaches.sort_by(|a, b| b.1.2.total_cmp(&a.1.2));
    for (r, v) in reaches.iter().take(12) {
        let rr = &map.reaches[usize::from(**r)];
        let rh = fp.reaches.get(usize::from(**r));
        println!(
            "    reach {r} ({}): order {}, mean {:.2} m³/s, bankfull {:.2}, width {:.1} m, {:.1} km², {} own cells, terminus {:?}; {} high waters (peak {:.1}), {} spoiling, {:.0} kg ({:.1} %)",
            name(v.4),
            rr.order,
            rr.discharge_m3s,
            rh.map_or(f64::NAN, |x| x.bankfull_discharge_m3s),
            rr.width_m,
            rr.drainage_area_km2,
            rr.own_cells().len(),
            rr.terminus,
            v.0,
            v.3,
            v.1,
            v.2,
            100.0 * v.2 / total.max(1e-9)
        );
    }
    // Households remembering stores spoiled by water (a loss with no hours: a crop's has them).
    let mut rows: Vec<(f64, String)> = Vec::new();
    let mut all_kcal = 0.0;
    for (_, h) in pop.households.iter() {
        let lost: Vec<_> = h
            .flood_losses
            .iter()
            .filter(|l| l.hours == 0.0 && l.kcal > 0.0)
            .collect();
        if lost.is_empty() {
            continue;
        }
        let kcal: f64 = lost.iter().map(|l| f64::from(l.kcal)).sum();
        all_kcal += kcal;
        let mut cells: Vec<u32> = lost.iter().map(|l| l.cell).collect();
        cells.sort_unstable();
        cells.dedup();
        let cells: Vec<String> = cells
            .iter()
            .map(|&c| {
                format!(
                    "{c} (HAND {:.2}, reach {})",
                    hand(c as usize),
                    reach_of(c as usize)
                )
            })
            .collect();
        let mine: Vec<_> = land
            .buildings
            .iter()
            .filter(|b| b.household == h.id)
            .collect();
        let wet: Vec<String> = mine
            .iter()
            .filter(|b| b.last_flood_depth_cm > 0)
            .map(|b| {
                let c = cell_of(civ_agents::build::centre_m(&b.spec));
                format!(
                    "{} @{c} HAND {:.2} deepest {} cm, wet {}",
                    b.spec.program,
                    hand(c),
                    b.last_flood_depth_cm,
                    b.days_wet
                )
            })
            .collect();
        let room = food_by_room(sim, content, h.id);
        let home = cell_of(h.home);
        rows.push((
            kcal,
            format!(
                "    hh {} ({}, {} people): {:.0} kcal (~{:.0} kg) over {} day-places, years {}-{}, deepest {} cm; home cell {home} HAND {:.2} reach {}; {} buildings, wet: [{}]; food now raised {:.0} kg, loft {:.0}, floor {:.0}, open {:.0}; loss cells {}",
                h.id.get(),
                name(h.settlement),
                h.members.len(),
                kcal,
                kcal / 3340.0,
                lost.len(),
                year(lost.iter().map(|l| l.day).min().unwrap_or(0)),
                year(lost.iter().map(|l| l.day).max().unwrap_or(0)),
                lost.iter().map(|l| l.depth_cm).max().unwrap_or(0),
                hand(home),
                reach_of(home),
                mine.len(),
                wet.join("; "),
                room[0],
                room[1],
                room[2],
                room[3],
                cells.join(", ")
            ),
        ));
    }
    println!(
        "  households remembering stores spoiled by water: {} ({:.0} kcal, about {:.0} kg of grain)",
        rows.len(),
        all_kcal,
        all_kcal / 3340.0
    );
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, line) in rows.iter().take(20) {
        println!("{line}");
    }
    // The same losses by the reach whose compartment the loss cell drains to, apart from a
    // drowned crop's (a cell some field's centre is in, now): whether that reach's floods are
    // recorded at all (`floods_day` opens a high water only on a reach of bankfull 2 m³/s or
    // more; the water and the spoiling come from every reach's excess).
    let field_cells: std::collections::BTreeSet<usize> = land
        .fields
        .iter()
        .map(|f| cell_of(f.rect.centre_m()))
        .collect();
    let mut by_loss_reach: BTreeMap<u32, (f64, usize, usize, f64)> = BTreeMap::new();
    let (mut crop_kcal, mut crop_n) = (0.0, 0usize);
    for (_, h) in pop.households.iter() {
        for l in h.flood_losses.iter().filter(|l| l.kcal > 0.0) {
            if l.hours > 0.0 || field_cells.contains(&(l.cell as usize)) {
                crop_kcal += f64::from(l.kcal);
                crop_n += 1;
                continue;
            }
            let e = by_loss_reach.entry(reach_of(l.cell as usize)).or_default();
            e.0 += f64::from(l.kcal);
            e.1 += 1;
            e.3 = e.3.max(f64::from(l.depth_cm));
        }
    }
    for (r, e) in &mut by_loss_reach {
        e.2 = hws.iter().filter(|h| u32::from(h.reach) == *r).count();
    }
    let (mut seen_kcal, mut unseen_kcal) = (0.0, 0.0);
    for (r, e) in &by_loss_reach {
        let rr = map.reaches.get(*r as usize);
        let rh = fp.reaches.get(*r as usize);
        let q_bf = rh.map_or(f64::NAN, |x| x.bankfull_discharge_m3s);
        if q_bf >= 2.0 {
            seen_kcal += e.0;
        } else {
            unseen_kcal += e.0;
        }
        println!(
            "    stores lost by reach {r}: {:.0} kg of grain's kcal over {} day-places (deepest {:.0} cm); order {}, mean {:.3} m³/s, bankfull {:.3}, {:.1} km²; {} high waters on it{}",
            e.0 / 3340.0,
            e.1,
            e.3,
            rr.map_or(0, |x| x.order),
            rr.map_or(f32::NAN, |x| x.discharge_m3s),
            q_bf,
            rr.map_or(f32::NAN, |x| x.drainage_area_km2),
            e.2,
            if q_bf >= 2.0 {
                ""
            } else {
                " (below 2 m³/s bankfull: never recorded)"
            }
        );
    }
    println!(
        "  remembered store losses: on recorded reaches ~{:.0} kg, on unrecorded ~{:.0} kg; drowned crops {:.0} kg over {crop_n}",
        seen_kcal / 3340.0,
        unseen_kcal / 3340.0,
        crop_kcal / 3340.0
    );
    // Every settlement's buildings by the HAND of their cell, and its households' food by room.
    for s in &land.settlements {
        let ids: Vec<PermanentId> = pop
            .households
            .iter()
            .filter(|(_, h)| h.settlement == Some(s.id) && !h.members.is_empty())
            .map(|(_, h)| h.id)
            .collect();
        if ids.is_empty() {
            continue;
        }
        let mut bands = [0u32; 5];
        let mut wet = [0u32; 5];
        for b in land.buildings.iter().filter(|b| ids.contains(&b.household)) {
            let hd = hand(cell_of(civ_agents::build::centre_m(&b.spec)));
            let i = if hd < 0.5 {
                0
            } else if hd < 1.0 {
                1
            } else if hd < 1.5 {
                2
            } else if hd < 3.0 {
                3
            } else {
                4
            };
            bands[i] += 1;
            if b.last_flood_depth_cm > 0 {
                wet[i] += 1;
            }
        }
        let hc = cell_of(s.hearth_m);
        let mut kept = [0.0f64; 4];
        for &h in &ids {
            for (a, v) in kept.iter_mut().zip(food_by_room(sim, content, h)) {
                *a += v;
            }
        }
        println!(
            "  {} ({} households; hearth cell {hc} HAND {:.2} reach {}): buildings by HAND <0.5 {} (wet {}), 0.5-1 {} ({}), 1-1.5 {} ({}), 1.5-3 {} ({}), >=3 {} ({}); food raised {:.0} kg, loft {:.0}, floor {:.0}, open {:.0}",
            s.name,
            ids.len(),
            hand(hc),
            reach_of(hc),
            bands[0],
            wet[0],
            bands[1],
            wet[1],
            bands[2],
            wet[2],
            bands[3],
            wet[3],
            bands[4],
            wet[4],
            kept[0],
            kept[1],
            kept[2],
            kept[3]
        );
    }
}

/// The flood record over `days` days lived from save `save` at Max (plan §8 36, third: what
/// watching every reach above its banks adds): high waters opened (on reaches whose banks hold
/// under 2 m³/s and the rest), flood episodes, chronicle entries, kilograms the high waters
/// counted spoiled, and the store losses households remember (kcal as grain).
fn floods_live(save: &Path, days: i64) -> Result<(), String> {
    use civ_core::time::MINUTES_PER_DAY;
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let mut sim = persist::load(save, &content).map_err(|e| format!("{}: {e}", save.display()))?;
    sim.set_speed(civ_sim::SPEED_MAX)
        .map_err(|e| e.to_string())?;
    if sim.now().minutes().rem_euclid(MINUTES_PER_DAY) != 0 {
        sim.advance_to_midnight().map_err(|e| e.to_string())?;
    }
    let counts = |sim: &Sim| {
        let pop = sim.people();
        let fp = &sim.land().floodplain;
        let small = pop
            .floods
            .high_waters
            .iter()
            .filter(|h| {
                fp.reaches
                    .get(usize::from(h.reach))
                    .is_some_and(|r| r.bankfull_discharge_m3s < 2.0)
            })
            .count();
        let spoiled: f64 = pop
            .floods
            .high_waters
            .iter()
            .map(|h| f64::from(h.spoiled_kg))
            .sum();
        let remembered: f64 = pop
            .households
            .iter()
            .flat_map(|(_, h)| h.flood_losses.iter())
            .filter(|l| l.hours == 0.0)
            .map(|l| f64::from(l.kcal))
            .sum();
        (
            pop.floods.high_waters.len(),
            small,
            pop.floods.flood_episodes.len(),
            pop.chronicle.len(),
            spoiled,
            remembered / 3340.0,
        )
    };
    let a = counts(&sim);
    let start = std::time::Instant::now();
    sim.advance_minutes(days * MINUTES_PER_DAY)
        .map_err(|e| e.to_string())?;
    let b = counts(&sim);
    println!(
        "== {} after {days} days from {} ({:.0} s): high waters +{} (+{} on reaches under 2 m³/s bankfull), episodes +{}, chronicle +{} (now {}), spoiled counted +{:.0} kg, remembered store losses {:+.0} kg",
        sim.date(),
        save.display(),
        start.elapsed().as_secs_f64(),
        b.0 - a.0,
        b.1 - a.1,
        b.2 - a.2,
        b.3 - a.3,
        b.3,
        b.4 - a.4,
        b.5 - a.5
    );
    Ok(())
}
