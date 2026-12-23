//! Gate C's Gini row, household by household (ADR-0032 §5; PROJECT_PLAN §9, "The household day's
//! field block goes on to the next field"): a Gate C fixture's year lived as the gate lives each
//! run (`consistency`'s `run`: Detailed, or the first day Accelerated and household-resolved from
//! the next midnight, under a tie-break stream), and at its end the largest settlement's
//! households told by their worth a head (goods and claims, hours of work at its prices), with
//! what makes it: goods, claims, land, members, food and grain held. The Gini the gate reads is
//! printed with the same Gini of goods alone and of claims left out. Nothing here changes what
//! anyone does.
//!
//! ```sh
//! cargo run --release -p civ-host --example gatec_gini -- [fixture 1|2] [save dir] [runs]
//! ```
//!
//! `runs` is a comma-separated list of `detailed:STREAM` and `household:STREAM` (default
//! `household:1,household:2,household:3`), lived two at a time, from a fixture's save as the gate
//! makes it, kept in the save folder (`fixture-N/kept.tcesave`). The probe that kept it,
//! `gatec_food`, is on `claude/hday-retarget` only.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_agents::params::GoodUse;
use civ_content::ContentRegistry;
use civ_core::SimTime;
use civ_host::consistency::{FIXTURES, RUN_YEAR};
use civ_host::smoke::LongRun;
use civ_schema::SAVE_EXTENSION;
use civ_sim::{Approximations, SPEED_1X, SPEED_MAX, persist};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let fixture: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(2);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "gatec-fixtures".to_owned()));
    let runs = args
        .next()
        .unwrap_or_else(|| "household:1,household:2,household:3".to_owned());
    match probe(fixture.clamp(1, FIXTURES.len()), &dir, &runs) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gatec_gini: {e}");
            ExitCode::FAILURE
        }
    }
}

fn probe(fixture: usize, dir: &Path, runs: &str) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let save = dir
        .join(format!("fixture-{fixture}"))
        .join(format!("kept.{SAVE_EXTENSION}"));
    if !save.exists() {
        return Err(format!(
            "no fixture at {} (gatec_food, on claude/hday-retarget, makes it)",
            save.display()
        ));
    }
    let specs: Vec<(bool, u64)> = runs
        .split(',')
        .filter_map(|r| {
            let (side, stream) = r.split_once(':')?;
            Some((side == "household", stream.parse().ok()?))
        })
        .collect();
    for pair in specs.chunks(2) {
        let lived: Vec<Result<String, String>> = std::thread::scope(|s| {
            let handles: Vec<_> = pair
                .iter()
                .map(|&(household, stream)| {
                    let (content, save) = (&content, &save);
                    s.spawn(move || live(content, save, stream, household))
                })
                .collect();
            handles
                .into_iter()
                .map(|h| {
                    h.join()
                        .unwrap_or_else(|_| Err("a run panicked".to_owned()))
                })
                .collect()
        });
        for out in lived {
            print!("{}", out?);
        }
    }
    Ok(())
}

fn live(
    content: &ContentRegistry,
    save: &Path,
    stream: u64,
    household: bool,
) -> Result<String, String> {
    let mut sim = persist::load(save, content).map_err(|e| e.to_string())?;
    sim.redraw_tiebreak_for_tests(stream);
    let mut long = LongRun::begin(&sim);
    if household {
        sim.set_approximations(Approximations {
            leisure_blocks: true,
            household_view: true,
            views_by_party: true,
        });
        sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
        let first = sim.now().minutes() + 1;
        long.live_to(&mut sim, first)?;
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    } else {
        sim.set_approximations(Approximations::NONE);
        sim.set_speed(SPEED_1X).map_err(|e| e.to_string())?;
    }
    let end = SimTime::from_date(RUN_YEAR + 1, 1, 1, 0, 0).map_or(0, |t| t.minutes());
    // `GATEC_WATCH=FROM,TO`: each midnight of those days of the year, each household of the
    // largest settlement's food held in days of its need, and its fields' stages and sheaves.
    let watch: Option<(i64, i64)> = std::env::var("GATEC_WATCH").ok().and_then(|w| {
        let (a, b) = w.split_once(',')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    });
    let mut watched = String::new();
    if let Some((from, to)) = watch {
        let day0 = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0).map_or(0, |t| t.day_index());
        let day_min = civ_core::time::MINUTES_PER_DAY;
        while sim.now().minutes() < end {
            let next = ((sim.now().minutes() / day_min) + 1) * day_min;
            long.live_to(&mut sim, next.min(end))?;
            let doy = sim.now().day_index() - day0;
            if doy < from || doy > to {
                continue;
            }
            let rules = sim.rules();
            let goods = &rules.catalog.goods;
            let people = sim.people();
            let crops = &rules.catalog.crops;
            let mut line = format!("  day {doy}:");
            let mut ids: Vec<_> = people
                .households
                .iter()
                .map(|(_, h)| h)
                .filter(|h| !h.members.is_empty())
                .collect();
            ids.sort_by_key(|h| h.id);
            for h in ids {
                let need = h.members.len() as f64 * rules.people.household.daily_kcal_per_person;
                let food: f64 = h
                    .stores
                    .iter()
                    .zip(goods)
                    .filter(|(_, g)| g.purpose == GoodUse::Food)
                    .map(|(kg, g)| kg.max(0.0) * g.kcal_per_kg)
                    .sum();
                let fields: Vec<String> = sim
                    .land()
                    .fields
                    .iter()
                    .filter(|f| f.household == h.id)
                    .map(|f| {
                        let task = crops
                            .get(usize::from(f.crop))
                            .and_then(|c| f.task(c, sim.now().day_index()))
                            .map_or("-".to_owned(), |t| format!("{t:?}"));
                        format!("{:?}/{task}/{:.0}", f.stage, f.sheaves_kg)
                    })
                    .collect();
                let owes = people.order.credit.owes(h.id);
                line.push_str(&format!(
                    " [{} {:.0}d{} {}]",
                    h.id.get(),
                    food / need.max(1.0),
                    if owes { " owes" } else { "" },
                    fields.join(",")
                ));
            }
            watched.push_str(&line);
            watched.push('\n');
        }
    } else {
        long.live_to(&mut sim, end)?;
    }
    let rules = sim.rules();
    let goods = &rules.catalog.goods;
    let people = sim.people();
    let Some((spread, households)) = people
        .wealth_by_settlement(
            &rules.catalog,
            &rules.people,
            &rules.land,
            sim.land(),
            sim.now(),
        )
        .into_iter()
        .max_by_key(|(s, _)| s.people)
    else {
        return Err("no settlement".to_owned());
    };
    let gini = |f: &dyn Fn(&civ_agents::wealth::HouseholdWealth) -> f64| {
        let per_head: Vec<(f64, f64)> = households
            .iter()
            .filter(|h| h.members > 0)
            .map(|h| (f(h) / f64::from(h.members), f64::from(h.members)))
            .collect();
        civ_agents::wealth::gini(&per_head)
    };
    let mut out = format!(
        "== {} {stream}: {} living, largest settlement {} people in {} households; Gini of worth \
         {:.3}, of goods alone {:.3}\n",
        if household { "household" } else { "detailed" },
        people.living(),
        spread.people,
        households.iter().filter(|h| h.members > 0).count(),
        gini(&|h| h.worth_h()),
        gini(&|h| h.goods_h.max(0.0)),
    );
    // The year's loans: made in it, by month, and what stands open at its end.
    let start_day = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0).map_or(0, |t| t.day_index());
    let mut by_month = [(0u32, 0.0f64); 12];
    let mut standing: std::collections::BTreeMap<String, (u32, f64)> = Default::default();
    let mut open_by_creditor: std::collections::BTreeMap<u64, (u32, f64, i64, i64)> =
        Default::default();
    for c in &people.order.credit.claims {
        let name = goods
            .get(usize::from(c.good))
            .map_or("?", |g| g.name.as_str());
        if c.made >= start_day {
            let m = ((c.made - start_day) * 12 / 365).clamp(0, 11) as usize;
            by_month[m].0 += 1;
            by_month[m].1 += f64::from(c.lent);
            let e = standing
                .entry(format!("{:?} {name}", c.standing))
                .or_default();
            e.0 += 1;
            e.1 += f64::from(c.lent);
        }
        if c.standing == civ_agents::credit::Standing::Open {
            let e =
                open_by_creditor
                    .entry(c.creditor.get())
                    .or_insert((0, 0.0, i64::MAX, i64::MIN));
            e.0 += 1;
            e.1 += c.left();
            e.2 = e.2.min(c.made - start_day);
            e.3 = e.3.max(c.due - start_day);
        }
    }
    out.push_str(&format!(
        "  loans made by month (count/kg): {}\n  the year's loans by standing at its end (count/kg \
         lent): {:?}\n  open at the end by creditor (count, kg left, first made day, last due \
         day): {:?}\n",
        by_month
            .iter()
            .map(|(n, kg)| format!("{n}/{kg:.0}"))
            .collect::<Vec<_>>()
            .join(" "),
        standing,
        open_by_creditor
    ));
    out.push_str(&watched);
    let mut rows: Vec<_> = households.iter().filter(|h| h.members > 0).collect();
    rows.sort_by(|a, b| {
        (b.worth_h() / f64::from(b.members)).total_cmp(&(a.worth_h() / f64::from(a.members)))
    });
    for h in rows {
        let (mut food_kcal, mut grain_kg, mut other_kg) = (0.0, 0.0, 0.0);
        if let Some(x) = people.household(h.household) {
            for (kg, g) in x.stores.iter().zip(goods) {
                if g.purpose == GoodUse::Food {
                    food_kcal += kg.max(0.0) * g.kcal_per_kg;
                    if g.name.contains("rain") {
                        grain_kg += kg.max(0.0);
                    }
                } else {
                    other_kg += kg.max(0.0);
                }
            }
        }
        let need = f64::from(h.members) * rules.people.household.daily_kcal_per_person;
        out.push_str(&format!(
            "  hh {:>4} members {} worth/head {:>7.0} h goods {:>7.0} h claims {:>6.0} h held {:.2} \
             ha worked {:.2} ha food {:>5.0} d grain {:>6.0} kg other {:>7.0} kg\n",
            h.household.get(),
            h.members,
            h.worth_h() / f64::from(h.members),
            h.goods_h,
            h.claims_h,
            h.held_ha,
            h.worked_ha,
            food_kcal / need.max(1.0),
            grain_kg,
            other_kg,
        ));
    }
    Ok(out)
}
