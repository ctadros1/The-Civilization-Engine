//! A diagnostic probe (scratch branch, never merged): what each settlement's fields gave, year
//! by year, from their harvest records (`FieldSoil::record`), against the grain its people need.
//! Loads each save given and prints, per settlement and calendar year reaped, the fields and
//! hectares reaped, the mean yield a hectare, the grain in all, what held the harvests back, and
//! the settlement's people at the save against their year's grain need. Nothing is lived.
//!
//! ```sh
//! cargo run --profile simcheck -p civ-sim --example yield_probe -- <save> [<save> ...]
//! ```

#![allow(clippy::too_many_arguments, clippy::collapsible_if)]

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
        count_ditches(sim, &ids);
    }
}

/// Plan §8 33, eleventh item: the fields each ditch of these households serves, and whether
/// ditches run side by side from one reach (intakes within 16 m, lines within 8 m over at least
/// half the shorter's length).
fn count_ditches(sim: &Sim, ids: &[PermanentId]) {
    let land = sim.land();
    let mine: Vec<_> = land
        .ditches
        .iter()
        .filter(|d| {
            land.earthworks
                .iter()
                .any(|e| e.id == d.work && ids.contains(&e.household))
        })
        .collect();
    if mine.is_empty() {
        return;
    }
    let mut fields: Vec<PermanentId> = mine.iter().map(|d| d.field).collect();
    fields.sort_unstable();
    fields.dedup();
    let mut reaches: BTreeMap<u32, Vec<_>> = BTreeMap::new();
    for d in &mine {
        reaches.entry(d.reach).or_default().push(*d);
    }
    let seg_dist = |p: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = (vx * vx + vy * vy).max(1e-9);
        let t = (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l2).clamp(0.0, 1.0);
        (p[0] - a[0] - t * vx).hypot(p[1] - a[1] - t * vy)
    };
    let open = mine.iter().filter(|d| d.open).count();
    let lengths: Vec<f64> = mine.iter().map(|d| d.length_m()).collect();
    println!(
        "    ditches: {} ({} open) serving {} distinct fields (one field each by construction: `DitchSegment::field`); lengths {:.0}..{:.0} m, mean {:.0} m; by reach {:?}",
        mine.len(),
        open,
        fields.len(),
        lengths.iter().cloned().fold(f64::INFINITY, f64::min),
        lengths.iter().cloned().fold(0.0, f64::max),
        lengths.iter().sum::<f64>() / lengths.len() as f64,
        reaches
            .iter()
            .map(|(r, v)| (*r, v.len()))
            .collect::<Vec<_>>()
    );
    for (reach, ds) in &reaches {
        let (mut close_intakes, mut side_by_side) = (0usize, 0usize);
        let mut nearest: Vec<f64> = Vec::new();
        for (i, d) in ds.iter().enumerate() {
            let mut best = f64::INFINITY;
            for (j, e) in ds.iter().enumerate() {
                if i == j {
                    continue;
                }
                best = best.min((d.a[0] - e.a[0]).hypot(d.a[1] - e.a[1]));
                if j < i {
                    continue;
                }
                let intakes = (d.a[0] - e.a[0]).hypot(d.a[1] - e.a[1]);
                if intakes <= 16.0 {
                    close_intakes += 1;
                }
                let (s, l) = if d.length_m() <= e.length_m() {
                    (d, e)
                } else {
                    (e, d)
                };
                let n = 10;
                let near = (0..=n)
                    .filter(|k| {
                        let t = *k as f64 / n as f64;
                        let p = [
                            s.a[0] + (s.b[0] - s.a[0]) * t,
                            s.a[1] + (s.b[1] - s.a[1]) * t,
                        ];
                        seg_dist(p, l.a, l.b) <= 8.0
                    })
                    .count();
                if near * 2 > n {
                    side_by_side += 1;
                }
            }
            nearest.push(best);
        }
        nearest.sort_by(f64::total_cmp);
        let med = nearest.get(nearest.len() / 2).copied().unwrap_or(f64::NAN);
        println!(
            "      reach {reach}: {} ditches; intake to nearest other intake median {med:.0} m (min {:.0}); pairs with intakes within 16 m: {close_intakes}; pairs running side by side: {side_by_side}",
            ds.len(),
            nearest.first().copied().unwrap_or(f64::NAN)
        );
    }
}
