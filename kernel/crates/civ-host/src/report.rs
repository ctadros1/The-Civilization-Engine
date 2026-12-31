//! `civ-host run`: lives one world for some years and reports, at each year's end, how its people
//! live: how many there are, what they hold, their tools and skills, and how adults spend their
//! days. A tool for calibration (plan §4.7), not a test: it checks nothing.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use civ_agents::ledger::{Channel, Transfers};
use civ_agents::params::{GoodDef, GoodUse};
use civ_agents::person::{Flow, Flows, Step};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::{DEFAULT_WORLD_START, MINUTES_PER_YEAR};
use civ_sim::{NewWorld, Sim};

/// What to run.
#[derive(Clone, Debug, Default)]
pub struct RunOptions {
    /// The world-generation preset, or the default one.
    pub preset: Option<String>,
    /// The world seed.
    pub seed: u64,
    /// Map side, cells.
    pub size: u32,
    /// Founding band size (0: the content's default).
    pub band: u32,
    /// Neighbouring founding groups' sizes (0: the content's default), and whether the groups know
    /// where the others camped. `run` founds one band and leaves these empty; `arc` fills them.
    pub neighbours: Vec<u32>,
    pub neighbours_known: bool,
    /// Years to live.
    pub years: u32,
    /// The property regime, or the content's default.
    pub regime: Option<String>,
    /// The start (techniques founders bring besides the people profile's), or none.
    pub start: Option<String>,
    /// The culture prior the band's founders are drawn under, if any (at most one: `run` founds
    /// one band).
    pub cultures: Vec<String>,
    /// Families the observer sends to the village as it is founded.
    pub families: u32,
    /// Techniques the observer introduces to the band's eldest grown founder as the world begins,
    /// by id.
    pub introduce: Vec<String>,
    /// The world's identity, which orders the events of an instant: the same seed, build and
    /// identity make the same world and live the same life. A fresh one when absent.
    pub identity: Option<[u8; 16]>,
    /// A save to live on from instead of making a world: its years are numbered on from the whole
    /// years it had lived, and the spans "since the run began" run from the world's first day, so
    /// a save `save_at` kept lives on with the report the unbroken run gave (but the giving-up
    /// counters, which no save keeps: those count from the load).
    pub load: Option<PathBuf>,
    /// The years (as the report numbers them) at whose end the world is saved, each a manual save
    /// in the world's folder in `saves`, as `civ-host new` makes it.
    pub save_at: Vec<u32>,
    /// The saves folder, for `save_at`.
    pub saves: PathBuf,
}

/// Lives the world and writes a report to `out`.
pub fn run(
    content: &ContentRegistry,
    options: &RunOptions,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    // `began`: the first minute of the run's first year, whose spans "since the run began" run
    // from; `lived`: the whole years lived before this invocation's first.
    let (mut sim, began, lived, tally) = match &options.load {
        Some(path) => {
            let sim = civ_sim::persist::load(path, content)
                .map_err(|e| anyhow::anyhow!("cannot load {}: {e}", path.display()))?;
            // Printed so that the world can be made again from its seed (`--identity`).
            writeln!(out, "identity {}", sim.meta().world_id_hex())?;
            let began = DEFAULT_WORLD_START.minutes();
            let lived = u32::try_from((sim.now().minutes() - began).div_euclid(MINUTES_PER_YEAR))
                .unwrap_or(0);
            writeln!(
                out,
                "{} seed {} on a {}-cell map under {}: {} people, {}; lived on from {} after {lived} \
                 years",
                sim.meta().preset_id,
                sim.meta().seed,
                sim.map().width,
                sim.regime().name.to_lowercase(),
                sim.people().living(),
                sim.date(),
                path.display()
            )?;
            check_save_at(options, lived)?;
            (sim, began, lived, "since the save was loaded")
        }
        None => {
            check_save_at(options, 0)?;
            let sim = make(content, options, out)?;
            let began = sim.now().minutes();
            (sim, began, 0, "run so far")
        }
    };
    let last = lived + options.years;
    let mut observation = civ_sim::observation::Observation::from_env(&sim);
    observation.poll(&sim);
    let start = sim.now().minutes();
    let mut flows_before = sim.people().flows();
    let mut moved_before = sim.people().transfers.clone();
    let mut wealth_shown = sim.people().wealth_years.len();
    for (i, year) in (lived + 1..=last).enumerate() {
        let mut hours: BTreeMap<u16, f64> = BTreeMap::new();
        let mut adult_hours = 0.0;
        let end = start + (i as i64 + 1) * MINUTES_PER_YEAR;
        while sim.now().minutes() < end {
            let step = (end - sim.now().minutes()).min(60);
            sim.advance_minutes(step)
                .map_err(|e| anyhow::anyhow!("the world stopped: {e}"))?;
            observation.poll(&sim);
            let now = sim.now();
            for (_, p) in sim.people().people.iter() {
                if p.age_years(now) < 15.0 {
                    continue;
                }
                let h = step as f64 / 60.0;
                adult_hours += h;
                let doing = match p.act.steps.get(p.act.step as usize) {
                    Some(Step::Work { .. } | Step::Walk { .. } | Step::Deposit) => p.act.def,
                    _ => u16::MAX,
                };
                *hours.entry(doing).or_default() += h;
            }
        }
        let year_began = end - MINUTES_PER_YEAR;
        report_year(&sim, year, year_began, &hours, adult_hours, out)?;
        let flows = sim.people().flows();
        report_food(&sim, &flows_before, &flows, out)?;
        giving_up(&sim, civ_core::SimTime::from_minutes(began), tally, out)?;
        // Ovens and the hearth's keep since the run began, or since the save was loaded, as
        // its counters are never saved (the cooking-fuel brief's §3.6 (a) count): reported,
        // read by no decision.
        writeln!(
            out,
            "  ovens and the keep ({tally}): {}",
            crate::dashboard::OvensSeen::of(&sim).words()
        )?;
        // Boats and carts left behind, and the sewage-farm probe, since the run began or the
        // save was loaded (the deferred-mechanisms brief's A6 counter and D6 probe): reported,
        // read by no decision.
        writeln!(
            out,
            "  vehicles left ({tally}): {}",
            crate::dashboard::VehiclesLeftSeen::of(&sim).words()
        )?;
        writeln!(
            out,
            "  field work on loaded ground ({tally}): {}",
            crate::dashboard::HandledSeen::of(&sim).words()
        )?;
        flows_before = flows;
        let moved = sim.people().transfers.clone();
        report_moved(&sim, &moved_before, &moved, out)?;
        report_market(&sim, &moved_before, &moved, out)?;
        report_prices(&sim, out)?;
        report_firms(&sim, civ_core::SimTime::from_minutes(began), out)?;
        report_land(&sim, &moved_before, &moved, out)?;
        report_wealth(&sim, &mut wealth_shown, out)?;
        report_crafts(&sim, civ_core::SimTime::from_minutes(year_began), out)?;
        moved_before = moved;
        if options.save_at.contains(&year) {
            let saved =
                crate::commands::save_world(&mut sim, &options.saves, &format!("year {year}"))?;
            writeln!(out, "  saved {}", saved.path.display())?;
        }
    }
    Ok(())
}

/// Refuses a `save_at` year the run does not live to the end of, `lived` years having been lived
/// before its first.
fn check_save_at(options: &RunOptions, lived: u32) -> anyhow::Result<()> {
    let last = lived + options.years;
    match options.save_at.iter().find(|&&y| y <= lived || y > last) {
        Some(y) => anyhow::bail!(
            "--save-at {y}: this run reports years {} to {last}",
            lived + 1
        ),
        None => Ok(()),
    }
}

/// Makes the world `options` asks for, prints its identity, and sends the families and
/// introduces the techniques asked.
pub(crate) fn make(
    content: &ContentRegistry,
    options: &RunOptions,
    out: &mut dyn Write,
) -> anyhow::Result<Sim> {
    let preset = options
        .preset
        .clone()
        .unwrap_or_else(|| content.default_preset().id.clone());
    let request = NewWorld {
        name: format!("Run {}", options.seed),
        seed: options.seed,
        preset_id: preset.clone(),
        size_cells: options.size,
        band_size: options.band,
        neighbours: options.neighbours.clone(),
        neighbours_known: options.neighbours_known,
        start_id: options.start.clone().unwrap_or_default(),
        cultures: options.cultures.clone(),
        regime_id: options.regime.clone().unwrap_or_default(),
    };
    let mut sim = match options.identity {
        Some(id) => Sim::create_for_tests(&request, content, id),
        None => Sim::create(&request, content, &mut |_| {}, &AtomicBool::new(false)),
    }
    .map_err(|e| anyhow::anyhow!("generation failed: {e}"))?;
    // Printed so that this world can be made again exactly (`--identity`).
    writeln!(out, "identity {}", sim.meta().world_id_hex())?;
    if let Some(problem) = sim.founding_problem() {
        anyhow::bail!("the band could not settle: {problem}");
    }
    if options.families > 0 {
        let people = sim.send_families_to_hearth(options.families);
        writeln!(
            out,
            "{} families sent: {people} people came",
            options.families
        )?;
    }
    // Said only when a start was chosen, so a world without one reports as before.
    if let Some(start) = content.start(&sim.meta().start_id) {
        writeln!(
            out,
            "founders brought the start {} ({})",
            start.name.to_lowercase(),
            start.id
        )?;
    }
    // Said only of a world made from a labelled scenario (slice B10): its mark, and what its people
    // found in place on the first day or were not given.
    if let Some(mark) = sim.scenario_mark() {
        writeln!(out, "{mark}")?;
        for told in sim.told_in_place() {
            writeln!(out, "in place: {told}")?;
        }
    }
    // Said only when a group was founded under a culture prior, so a world without one reports
    // as before.
    for (settlement, id) in &sim.meta().cultures {
        let name = sim
            .land()
            .settlements
            .iter()
            .find(|s| s.id == *settlement)
            .map_or("a settlement", |s| s.name.as_str());
        let culture = content.culture(id).map_or(id.as_str(), |c| c.name.as_str());
        writeln!(
            out,
            "{name}'s founders were drawn under the culture prior {} ({id})",
            culture.to_lowercase()
        )?;
    }
    for technique in &options.introduce {
        let who = crate::commands::introduce(&mut sim, technique)?;
        writeln!(out, "the observer introduced {technique} to {who}")?;
    }
    writeln!(
        out,
        "{preset} seed {} on a {}-cell map under {}: {} people, {}",
        options.seed,
        options.size,
        sim.regime().name.to_lowercase(),
        sim.people().living(),
        sim.date()
    )?;
    Ok(sim)
}

/// What people came to know and lost, what gave way and how builders answered, and how they built,
/// in the year since `since` (M3b): the chronicle's finds, crafts learnt beside a knower, crafts
/// lost and introduced; crafts known by five people or fewer, and who; what each settlement's
/// builders have seen of each technique that has failed there, and how they build for it; the
/// buildings begun in the year and those built after an admired one; and the roof pitches of
/// every building and every household's taste.
fn report_crafts(sim: &Sim, since: civ_core::SimTime, out: &mut dyn Write) -> anyhow::Result<()> {
    use civ_agents::ChronicleKind as K;
    let people = sim.people();
    let year: Vec<_> = people.chronicle.iter().filter(|e| e.at >= since).collect();
    let named = |e: &civ_agents::history::ChronicleEvent| {
        let who = e
            .people
            .first()
            .map_or_else(|| "someone".to_owned(), |&p| people.name_of(p));
        format!("{who}: {}", e.name)
    };
    for (kind, label) in [
        (K::TechniqueIntroduced, "introduced"),
        (K::TechniqueFound, "found"),
        (K::TechniqueLearned, "learnt beside a knower"),
        (K::TechniqueLost, "lost"),
        (K::BuildingFailed, "gave way"),
    ] {
        let lines: Vec<String> = year
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| named(e))
            .collect();
        if !lines.is_empty() {
            writeln!(out, "  {label}: {}", lines.join("; "))?;
        }
    }
    let catalog = &sim.rules().catalog;
    // Crafts known by a few, and by whom.
    let few: Vec<String> = catalog
        .techniques
        .iter()
        .enumerate()
        .filter_map(|(t, def)| {
            let knowers: Vec<&str> = people
                .people
                .iter()
                .filter(|(_, p)| p.knows(t))
                .map(|(_, p)| p.given.as_str())
                .collect();
            (!knowers.is_empty() && knowers.len() <= 5)
                .then(|| format!("{} ({})", def.name, knowers.join(", ")))
        })
        .collect();
    if !few.is_empty() {
        writeln!(out, "  known by few: {}", few.join("; "))?;
    }
    for t in people.trust.iter().filter(|t| t.failures > 0.0) {
        let technique = catalog
            .techniques
            .get(usize::from(t.technique))
            .map_or("?", |d| d.name.as_str());
        let (_, words) =
            civ_sim::frames::knowledge::trust_words(sim, t.settlement, usize::from(t.technique));
        writeln!(out, "  caution: {technique} {words}")?;
    }
    let buildings = &sim.land().buildings;
    let begun: Vec<_> = buildings.iter().filter(|b| b.started >= since).collect();
    let followed = begun.iter().filter(|b| b.style_from.is_some()).count();
    let pitch = |b: &civ_land::Building| {
        catalog
            .building_index(&b.spec.program)
            .and_then(|i| catalog.buildings.get(i))
            .map(|d| civ_agents::style::traits_of(&b.spec, d).pitch_centideg / 100.0)
    };
    let span = |v: &[f32]| {
        v.iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)))
    };
    let pitches: Vec<f32> = buildings.iter().filter_map(pitch).collect();
    let tastes: Vec<f32> = people
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.taste.pitch_centideg / 100.0)
        .collect();
    if !pitches.is_empty() && !tastes.is_empty() {
        let ((b0, b1), (t0, t1)) = (span(&pitches), span(&tastes));
        writeln!(
            out,
            "  style: {} buildings begun, {followed} after an admired one; roofs pitched {b0:.1}-{b1:.1}°, \
             households' tastes {t0:.1}-{t1:.1}°",
            begun.len()
        )?;
    }
    Ok(())
}

/// The wealth measures recorded since the last report (slice K; ADR-0007 §4): each settlement's
/// at the end of each calendar year.
fn report_wealth(sim: &Sim, shown: &mut usize, out: &mut dyn Write) -> anyhow::Result<()> {
    let years = &sim.people().wealth_years;
    for y in years.iter().skip(*shown) {
        let s = &y.spread;
        let name = sim
            .land()
            .settlements
            .iter()
            .find(|x| x.id == s.settlement)
            .map_or("a settlement", |x| x.name.as_str());
        let count = |share: f64| (share * f64::from(s.households)).round();
        writeln!(
            out,
            "  wealth at the end of year {} in {name}: Gini of goods {:.2}, land worked {:.2}, \
             land held {:.2}, floor area {:.2}; the top tenth have {:.0}% of the goods; {} of {} \
             households hold no land ({:.1} ha held in common) and {} work none; {:.0} h of goods \
             and {:.2} ha worked a head, {:.0} m² a house",
            y.year,
            s.gini_goods,
            s.gini_worked,
            s.gini_held,
            s.gini_floor,
            s.top_tenth_goods * 100.0,
            count(s.holding_none),
            s.households,
            s.common_ha,
            count(s.working_none),
            s.goods_h_per_head,
            s.worked_ha_per_head,
            s.floor_m2_per_house,
        )?;
    }
    *shown = years.len();
    Ok(())
}

/// The energy of the food that went by `flow` between the counts `before` and `after`, millions of
/// kilocalories.
pub(crate) fn food_mcal(goods: &[GoodDef], before: &Flows, after: &Flows, flow: Flow) -> f64 {
    goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.purpose == GoodUse::Food)
        .map(|(i, g)| (after.get(flow, i) - before.get(flow, i)) * g.kcal_per_kg)
        .sum::<f64>()
        / 1e6
}

/// What became of food over the year, millions of kilocalories: gathered and harvested, made and
/// put into recipes, eaten, spoiled, sown, and taken away by households that left.
fn report_food(
    sim: &Sim,
    before: &Flows,
    after: &Flows,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let goods = &sim.rules().catalog.goods;
    let mcal = |flow: Flow| food_mcal(goods, before, after, flow);
    writeln!(
        out,
        "  food (Mcal): got {:.1}, brought {:.1}; eaten {:.1}, spoiled {:.1}, sown {:.1}, left with \
         leavers {:.1}; recipes took {:.1} and made {:.1}",
        mcal(Flow::Got),
        mcal(Flow::Brought),
        mcal(Flow::Eaten),
        mcal(Flow::Spoiled),
        mcal(Flow::Sown),
        mcal(Flow::Departed),
        mcal(Flow::Used),
        mcal(Flow::Made),
    )?;
    Ok(())
}

/// What households that gave up weighed and did since the run began (the giving-up brief §6's
/// metrics: reported, never targeted), and the settlements' accounts over the same span.
pub fn report_giving_up(
    sim: &Sim,
    since: civ_core::SimTime,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    giving_up(sim, since, "run so far", out)
}

/// [`report_giving_up`], its counters (never saved) said to cover `tally`.
fn giving_up(
    sim: &Sim,
    since: civ_core::SimTime,
    tally: &str,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let pop = sim.people();
    let t = pop.giving_up_tally;
    writeln!(
        out,
        "  giving up ({tally}): {} reconsidered ({} on their outlook alone); {} stayed ({} with no other feasible plan, {} \
         of them knowing no place or exit), {} chose a place, {} an exit, {} held by the bound; \
         {} plans weighed, {} screened out (no walkers {}, no route {}, water {}, carrying {}, \
         provisions {}, a walker's collapse {}), {} exits held back, {} dropped as \
         survival-dominated; {} moved, {} left the map, {} turned back; {:.0} kg left behind; {} vehicles \
         pulled or driven, {} of them came",
        t.reconsidered,
        t.on_outlook,
        t.stayed,
        t.trapped,
        t.trapped_unaware,
        t.chose_move,
        t.chose_exit,
        t.held_by_bound,
        t.plans,
        t.screened_out,
        t.screened.walkers,
        t.screened.route,
        t.screened.water,
        t.screened.carry,
        t.screened.provisions,
        t.screened.collapse,
        t.exits_held_back,
        t.survival_dropped,
        t.moved,
        t.left_map,
        t.turned_back,
        t.abandoned_kg,
        t.vehicles_pulled,
        t.vehicles_came,
    )?;
    let u = pop.unwalked;
    writeln!(
        out,
        "  where to live (run so far): left out as no walk reaches them today, {} settlements \
         worth moving to and {} sites to found; of unknown reach, {} and {}; {} households of \
         coalitions that went stayed home",
        u.moves_no_route, u.sites_no_route, u.moves_unknown, u.sites_unknown, u.founders_left,
    )?;
    // The settlements' accounts since the run began (ADR-0018 §3): born less died plus came less
    // went is who lives there now.
    let to = sim.now().plus_minutes(1);
    let (mut balanced, mut born, mut died, mut came, mut from_off, mut went, mut off) =
        (0, 0, 0, 0, 0, 0, 0);
    let settlements = &sim.land().settlements;
    for s in settlements {
        let a = pop.accounts(s.id, since, to);
        if a.balance() && a.end == pop.residents(s.id) {
            balanced += 1;
        }
        born += a.births;
        died += a.deaths;
        came += a.arrived();
        from_off += a.arrivals.get(&None).copied().unwrap_or(0);
        went += a.departed();
        off += a.departures.get(&None).copied().unwrap_or(0);
    }
    writeln!(
        out,
        "  accounts since the run began: {balanced} of {} settlements balance; {born} born, {died} \
         died, {came} came ({from_off} from off the map), {went} went ({off} off the map); {} \
         residence problems",
        settlements.len(),
        pop.residence_problems().len(),
    )?;
    for line in seed_probe_lines(sim) {
        writeln!(out, "  {line}")?;
    }
    Ok(())
}

/// The outlook's seed probe since the run began or the save was loaded (plan §8 37, eighth item;
/// never saved, read by no decision), in words: what households that weighed giving up held of
/// food in hand and of seed, and what they drew; what they would have drawn had their food set
/// counted the seed held as food in hand, or the crop it would sow; plans refused at the
/// provisions screen that seed counted as walk food would pass, and what came of the households
/// refused so.
pub fn seed_probe_lines(sim: &Sim) -> Vec<String> {
    use civ_agents::population::{SeedDecision as D, SeedSample, SeedWhy};
    let pop = sim.people();
    let p = &pop.seed_probe;
    let s = &p.samples;
    let mut lines = Vec::new();
    let whys = [(SeedWhy::Hazard, "hazard"), (SeedWhy::Outlook, "outlook")];
    let decisions = [
        (D::Stayed, "stayed"),
        (D::Trapped, "trapped"),
        (D::Place, "chose a place"),
        (D::Exit, "an exit"),
        (D::Held, "held by the bound"),
    ];
    let median = |mut v: Vec<f64>| -> String {
        if v.is_empty() {
            return "-".to_owned();
        }
        v.sort_by(f64::total_cmp);
        let m = if v.len() % 2 == 1 {
            v[v.len() / 2]
        } else {
            (v[v.len() / 2 - 1] + v[v.len() / 2]) / 2.0
        };
        format!("{m:.1}")
    };
    let held = |of: &[&SeedSample]| {
        let seeded = of.iter().filter(|x| x.seed_days > 0.0).count();
        format!(
            "{} ({} with seed; medians, days a head: food {}, seed {}, protected {})",
            of.len(),
            seeded,
            median(of.iter().map(|x| x.food_days).collect()),
            median(of.iter().map(|x| x.seed_days).collect()),
            median(of.iter().map(|x| x.protected_days).collect()),
        )
    };
    lines.push(format!(
        "the outlook's seed (run so far; a probe, read by no decision): {} reconsidered, {} \
         holding seed; door reckonings that disagreed with the rule's {}",
        s.len(),
        s.iter().filter(|x| x.seed_days > 0.0).count(),
        p.mismatched,
    ));
    for (why, name) in whys {
        let of: Vec<&SeedSample> = s.iter().filter(|x| x.why == why).collect();
        let parts: Vec<String> = decisions
            .iter()
            .filter_map(|&(d, dn)| {
                let by: Vec<&SeedSample> = of.iter().copied().filter(|x| x.real == d).collect();
                (!by.is_empty()).then(|| format!("{dn} {}", held(&by)))
            })
            .collect();
        if of.is_empty() {
            lines.push(format!("  by the {name}: none"));
        } else {
            lines.push(format!(
                "  by the {name}: {}; drew: {}",
                held(&of),
                parts.join("; ")
            ));
        }
    }
    // Reconsidered and left, by seed held a head.
    let bands = [0.0, 1e-9, 10.0, 30.0, 90.0, f64::INFINITY];
    let band_parts: Vec<String> = bands
        .windows(2)
        .map(|w| {
            let of: Vec<&SeedSample> = s
                .iter()
                .filter(|x| x.seed_days >= w[0] && x.seed_days < w[1].max(1e-9))
                .collect();
            let left = of.iter().filter(|x| x.real.leaves()).count();
            format!("{} ({} left)", of.len(), left)
        })
        .collect();
    lines.push(format!(
        "  by seed held a head (none, under 10 days, 10 to 30, 30 to 90, 90 or more): {}",
        band_parts.join(", ")
    ));
    for (v, name) in [
        (0, "with seed counted as food in hand"),
        (1, "with the crop its seed would sow counted"),
        (2, "with the seed a move carries as walk food only"),
    ] {
        let leavers: Vec<&SeedSample> = s.iter().filter(|x| x.real.leaves()).collect();
        let stayers: Vec<&SeedSample> = s.iter().filter(|x| !x.real.leaves()).collect();
        let count = |of: &[&SeedSample], d: D| of.iter().filter(|x| x.cf[v] == d).count();
        let still = leavers.iter().filter(|x| x.cf[v].leaves()).count();
        let only = &p.variant_only_days[v];
        let dry = |d: D| {
            p.variant_weighed
                .iter()
                .filter(|w| w.0 == v && w.5 == d)
                .count()
        };
        let mut dry_leaving: Vec<PermanentId> = p
            .variant_weighed
            .iter()
            .filter(|w| w.0 == v && w.5.leaves())
            .map(|w| w.1)
            .collect();
        dry_leaving.sort_unstable();
        dry_leaving.dedup();
        let mut line = format!(
            "  {name}: of {} reconsidered under the rule, {} also under it, and {} more under it \
             alone (hazard {}, outlook {}; medians, days a head: food {}, seed {}; weighed with \
             routes read, not kept: stayed {}, trapped {}, a place {}, an exit {} ({} households \
             drawing a move), held {}); the \
             rule's {} leavers: {} still \
             leave (a place {}, an exit {}), {} stay weighing (stayed {}, trapped {}, held {}), \
             {} do not weigh; the rule's {} who stayed: {} leave (a place {}, an exit {})",
            s.len(),
            s.iter().filter(|x| x.cf[v] != D::NotWeighed).count(),
            p.variant_only[v],
            p.variant_only_why[v][0],
            p.variant_only_why[v][1],
            median(only.iter().map(|d| d.0).collect()),
            median(only.iter().map(|d| d.1).collect()),
            dry(D::Stayed),
            dry(D::Trapped),
            dry(D::Place),
            dry(D::Exit),
            dry_leaving.len(),
            dry(D::Held),
            leavers.len(),
            still,
            count(&leavers, D::Place),
            count(&leavers, D::Exit),
            count(&leavers, D::Stayed) + count(&leavers, D::Trapped) + count(&leavers, D::Held),
            count(&leavers, D::Stayed),
            count(&leavers, D::Trapped),
            count(&leavers, D::Held),
            count(&leavers, D::NotWeighed),
            stayers.len(),
            stayers.iter().filter(|x| x.cf[v].leaves()).count(),
            count(&stayers, D::Place),
            count(&stayers, D::Exit),
        );
        if v == 0 {
            let refused: Vec<&SeedSample> = s
                .iter()
                .filter(|x| x.refused_for_seed.iter().any(|&n| n > 0))
                .collect();
            line.push_str(&format!(
                "; doors: the hazard's shut by seed {}, the outlook's opened {}; at the provisions \
                 screen {} plans refused (settlements {}, exits {}), {} of them passing with seed \
                 (settlements {}, exits {}), in {} reckonings, {} of which would draw a move \
                 with seed (a place {}, an exit {}) and {} with seed as walk food only; exits a \
                 variant would weigh unscreened {}",
                p.hazard_shut,
                p.outlook_opened,
                p.provisions_refused[0] + p.provisions_refused[1],
                p.provisions_refused[0],
                p.provisions_refused[1],
                p.provisions_seed_pass[0] + p.provisions_seed_pass[1],
                p.provisions_seed_pass[0],
                p.provisions_seed_pass[1],
                refused.len(),
                refused.iter().filter(|x| x.cf[0].leaves()).count(),
                count(&refused, D::Place),
                count(&refused, D::Exit),
                refused.iter().filter(|x| x.cf[2].leaves()).count(),
                p.exits_unscreened,
            ));
        }
        lines.push(line);
    }
    // What came of the households refused for want of seed counted, 180 days on.
    let now = sim.now().day_index();
    let (mut pending, mut moved, mut off, mut starved, mut starved_people, mut both, mut neither) =
        (0, 0, 0, 0, 0, 0, 0);
    for (_, day, members) in &p.refused {
        let until = day + 180;
        if now < until {
            pending += 1;
            continue;
        }
        let within = |t: civ_core::SimTime| t.day_index() > *day && t.day_index() <= until;
        let records: Vec<&civ_agents::history::PersonRecord> =
            members.iter().filter_map(|m| pop.records.get(m)).collect();
        let went_off = records.iter().any(|r| r.left.is_some_and(within));
        let went_on = records.iter().any(|r| {
            let before = r.residence_at(civ_core::SimTime::from_minutes(
                day * civ_core::time::MINUTES_PER_DAY + 1,
            ));
            r.residence
                .iter()
                .any(|st| within(st.since) && st.settlement.is_some() && st.settlement != before)
        });
        let hungry_dead = records
            .iter()
            .filter(|r| {
                r.died
                    .is_some_and(|(t, c)| within(t) && c == civ_agents::history::Cause::Starvation)
            })
            .count();
        moved += u32::from(went_on && !went_off);
        off += u32::from(went_off);
        let left = went_on || went_off;
        if hungry_dead > 0 {
            starved += 1;
            starved_people += hungry_dead;
            both += u32::from(left);
        }
        neither += u32::from(!left && hungry_dead == 0);
    }
    lines.push(format!(
        "  households first refused at the provisions screen for want of seed counted: {}; \
         within 180 days {} left later (moved {}, off the map {}), {} lost members to hunger ({} \
         people; {} of these households also left), {} neither; {} still within their 180 days",
        p.refused.len(),
        moved + off,
        moved,
        off,
        starved,
        starved_people,
        both,
        neither,
        pending,
    ));
    lines
}

/// Food moved between households over the year, millions of kilocalories, by channel.
fn report_moved(
    sim: &Sim,
    before: &Transfers,
    after: &Transfers,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let goods = &sim.rules().catalog.goods;
    let lines: Vec<String> = Channel::ALL
        .iter()
        .map(|&c| {
            let mcal = goods
                .iter()
                .enumerate()
                .filter(|(_, g)| g.purpose == GoodUse::Food)
                .map(|(i, g)| (after.get(c, i) - before.get(c, i)) * g.kcal_per_kg)
                .sum::<f64>()
                / 1e6;
            format!("{} {mcal:.1}", c.label())
        })
        .collect();
    writeln!(
        out,
        "  food moved between households (Mcal): {}",
        lines.join(", ")
    )?;
    Ok(())
}

/// The year's exchange: what households offer, what changed hands by barter and by sale (both
/// sides of each trade), and each settlement's money, if it has one.
fn report_market(
    sim: &Sim,
    before: &Transfers,
    after: &Transfers,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let pop = sim.people();
    let goods = &sim.rules().catalog.goods;
    let market = &sim.rules().people.market;
    let offering = pop
        .households
        .iter()
        .filter(|(_, h)| !h.offers.is_empty())
        .count();
    let mut offered: Vec<usize> = pop
        .households
        .iter()
        .flat_map(|(_, h)| h.offers.iter().map(|o| usize::from(o.good)))
        .collect();
    offered.sort_unstable();
    offered.dedup();
    let names = |list: &[usize]| {
        list.iter()
            .filter_map(|&g| goods.get(g).map(|d| d.name.clone()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let moved = |c: Channel| {
        goods
            .iter()
            .enumerate()
            .filter_map(|(g, d)| {
                let v = after.get(c, g) - before.get(c, g);
                (v > 0.005).then(|| format!("{} {v:.1}", d.name))
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let money: Vec<String> = pop
        .markets
        .iter()
        .map(|m| {
            let shares = m.acceptance();
            match m.money(market.money_share, market.money_min_trades) {
                Some(g) => format!(
                    "{} ({:.0}% of payments)",
                    goods.get(g).map_or("?", |d| d.name.as_str()),
                    shares[g] * 100.0
                ),
                None => "none".to_owned(),
            }
        })
        .collect();
    writeln!(
        out,
        "  trade: {offering} households offer {}; barter moved {}; sales moved {}; money: {}",
        if offered.is_empty() {
            "nothing".to_owned()
        } else {
            names(&offered)
        },
        or_none(moved(Channel::Barter)),
        or_none(moved(Channel::Sale)),
        if money.is_empty() {
            "none".to_owned()
        } else {
            money.join("; ")
        }
    )?;
    let u = pop.errands_unwalked;
    writeln!(
        out,
        "  errands to sell (run so far): left out as no walk reaches the seller's door today, {}; \
         of unknown reach, {}",
        u.no_route, u.unknown
    )?;
    Ok(())
}

/// Each settlement's prices as the year ends, hours of the seller's own work a unit: per good,
/// the middle of what its sellers ask (one ask a seller, households and workshops), and what
/// its trades of the last twelve months paid on average.
fn report_prices(sim: &Sim, out: &mut dyn Write) -> anyhow::Result<()> {
    let pop = sim.people();
    let goods = &sim.rules().catalog.goods;
    let month = civ_agents::market::month_of(sim.now());
    for m in &pop.markets {
        let name = sim
            .land()
            .settlements
            .iter()
            .find(|s| s.id == m.settlement)
            .map_or("a settlement", |s| s.name.as_str());
        let mut asks: Vec<Vec<f64>> = vec![Vec::new(); goods.len()];
        let mut seller = |offers: &[civ_agents::market::Offer]| {
            let mut seen: Vec<u16> = Vec::new();
            for o in offers {
                if !seen.contains(&o.good)
                    && let Some(a) = asks.get_mut(usize::from(o.good))
                {
                    seen.push(o.good);
                    a.push(f64::from(o.ask_h));
                }
            }
        };
        for (_, h) in pop.households.iter() {
            if h.settlement == Some(m.settlement) {
                seller(&h.offers);
            }
        }
        for f in pop.open_firms() {
            if f.settlement == Some(m.settlement) {
                seller(&f.offers);
            }
        }
        let mut paid: Vec<(f64, f64)> = vec![(0.0, 0.0); goods.len()];
        for h in m.history.iter().filter(|h| h.month + 12 > month) {
            if let Some(p) = paid.get_mut(usize::from(h.good)) {
                p.0 += f64::from(h.units);
                p.1 += f64::from(h.paid_h);
            }
        }
        let mut parts = Vec::new();
        for (g, d) in goods.iter().enumerate() {
            let a = &mut asks[g];
            let (units, hours) = paid[g];
            if a.is_empty() && units <= 0.0 {
                continue;
            }
            let mut words = d.name.to_lowercase();
            if !a.is_empty() {
                a.sort_by(f64::total_cmp);
                let n = a.len();
                let mid = if n % 2 == 1 {
                    a[n / 2]
                } else {
                    (a[n / 2 - 1] + a[n / 2]) / 2.0
                };
                words.push_str(&format!(" asked {mid:.2} ({n})"));
            }
            if units > 0.0 {
                words.push_str(&format!(" paid {:.2} ({units:.0} sold)", hours / units));
            }
            parts.push(words);
        }
        writeln!(
            out,
            "  prices in {name} (hours a unit; sellers, units sold in the last twelve months): {}",
            or_none(parts.join("; "))
        )?;
    }
    Ok(())
}

/// Land under the regime (slice K): the fields and who holds them, how much is let, how many
/// households work no field, and the rent paid over the year.
fn report_land(
    sim: &Sim,
    before: &Transfers,
    after: &Transfers,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let fields = &sim.land().fields;
    let ha = |f: &civ_land::Field| f.rect.area_ha();
    // (An empty sum of floats is -0.0; adding 0.0 prints it as 0.0.)
    let total: f64 = fields.iter().map(ha).sum::<f64>() + 0.0;
    let by_settlement: f64 = fields
        .iter()
        .filter(|f| matches!(f.holder, civ_land::Party::Settlement(_)))
        .map(ha)
        .sum::<f64>()
        + 0.0;
    let let_out: Vec<&civ_land::Field> = fields.iter().filter(|f| f.lease.is_some()).collect();
    let pop = sim.people();
    let vacant = fields
        .iter()
        .filter(|f| pop.household(f.household).is_none())
        .count();
    let living: Vec<PermanentId> = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| !h.members.is_empty())
        .map(|h| h.id)
        .collect();
    let landless = living
        .iter()
        .filter(|&&h| !fields.iter().any(|f| f.household == h))
        .count();
    let holding = living
        .iter()
        .filter(|&&h| {
            fields
                .iter()
                .any(|f| f.holder == civ_land::Party::Household(h))
        })
        .count();
    let rules = sim.rules();
    let crop = rules.catalog.crops.get(rules.people.farm.crop);
    let rent: f64 = crop.map_or(0.0, |c| {
        [c.good, c.seed_good]
            .into_iter()
            .map(|g| after.get(Channel::Rent, g) - before.get(Channel::Rent, g))
            .sum()
    });
    writeln!(
        out,
        "  land: {} fields ({total:.1} ha), {by_settlement:.1} ha held by settlements; {} of {} \
         households hold land and {landless} work none; {} fields let ({:.1} ha), {vacant} vacant; \
         rent {rent:.0} kg of grain",
        fields.len(),
        holding,
        living.len(),
        let_out.len(),
        let_out.iter().map(|f| ha(f)).sum::<f64>() + 0.0,
    )?;
    Ok(())
}

/// The workshops (slice J): which are open, which closed and why, and what they made and sold
/// since `start`, from their books' months.
fn report_firms(sim: &Sim, start: civ_core::SimTime, out: &mut dyn Write) -> anyhow::Result<()> {
    use civ_agents::firm::BookKind;
    let pop = sim.people();
    let goods = &sim.rules().catalog.goods;
    let name = |f: &civ_agents::firm::Firm| f.name(&pop.name_of(f.founder), goods);
    let open: Vec<String> = pop.open_firms().map(name).collect();
    let closed: Vec<String> = pop
        .firms
        .iter()
        .filter_map(|f| {
            f.closed
                .map(|(_, why)| format!("{} ({})", name(f), why.text()))
        })
        .collect();
    let months = civ_agents::market::month_of(start)..civ_agents::market::month_of(sim.now());
    let total = |kind: BookKind| {
        goods
            .iter()
            .enumerate()
            .filter_map(|(g, d)| {
                let v: f32 = pop
                    .firms
                    .iter()
                    .flat_map(|f| f.books.months.iter())
                    .filter(|m| months.contains(&m.month))
                    .map(|m| m.amount(kind, g as u16))
                    .sum();
                (v > 0.005).then(|| format!("{} {v:.1}", d.name))
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let hours: (f32, f32) = pop
        .firms
        .iter()
        .flat_map(|f| f.books.months.iter())
        .filter(|m| months.contains(&m.month))
        .fold((0.0, 0.0), |(o, h), m| (o + m.owner_h, h + m.hired_h));
    writeln!(
        out,
        "  workshops: {} open{}; {} closed{}; made {}; sold {}; worked {:.0} h by their owners, {:.0} h hired",
        open.len(),
        if open.is_empty() {
            String::new()
        } else {
            format!(" ({})", open.join(", "))
        },
        closed.len(),
        if closed.is_empty() {
            String::new()
        } else {
            format!(" ({})", closed.join(", "))
        },
        or_none(total(BookKind::Made)),
        or_none(total(BookKind::Sold)),
        hours.0,
        hours.1
    )?;
    Ok(())
}

fn or_none(s: String) -> String {
    if s.is_empty() {
        "nothing".to_owned()
    } else {
        s
    }
}

/// The past twelve whole months' weather on the valley floor, against what those months usually
/// bring, and the water this season's crops had (ADR-0012): what lies behind the harvest.
fn report_weather(sim: &Sim, held: &[&civ_land::Field], out: &mut dyn Write) -> anyhow::Result<()> {
    let land = sim.land();
    let whole: Vec<&civ_land::MonthRecord> = land
        .weather
        .months
        .iter()
        .rev()
        .filter(|m| {
            i64::from(m.days) == civ_core::time::MONTH_LENGTHS[usize::from(m.month.min(11))]
        })
        .take(12)
        .collect();
    if whole.is_empty() {
        return Ok(());
    }
    let rain: f64 = whole.iter().map(|m| f64::from(m.precip_mm)).sum();
    let usual: f64 = whole
        .iter()
        .map(|m| land.climatology.month_precip_mm[usize::from(m.month.min(11))])
        .sum();
    let days: f64 = whole.iter().map(|m| f64::from(m.days)).sum();
    let mean = whole.iter().map(|m| f64::from(m.temp_sum_c)).sum::<f64>() / days.max(1.0);
    let count = |f: &dyn Fn(&civ_land::MonthRecord) -> u8| -> u32 {
        whole.iter().map(|m| u32::from(f(m))).sum()
    };
    // This season's crops, weighted by area: the share of their water need they had, and the
    // share of an average year's harvest that allows.
    let sown: Vec<_> = held.iter().filter(|f| f.need_mm > 0.0).collect();
    let area: f64 = sown.iter().map(|f| f.crop_ha()).sum();
    let water = if area > 0.0 {
        let need: f64 = sown
            .iter()
            .map(|f| f64::from(f.need_mm) * f.crop_ha())
            .sum();
        let got: f64 = sown.iter().map(|f| f64::from(f.got_mm) * f.crop_ha()).sum();
        let factor: f64 = sown
            .iter()
            .map(|f| land.water_factor(f) * f.crop_ha())
            .sum::<f64>()
            / area;
        format!(
            "; the crops had {:.0}% of the water they needed (harvest {factor:.2} of an average              year's)",
            100.0 * got / need.max(1e-9)
        )
    } else {
        String::new()
    };
    writeln!(
        out,
        "  weather over {} months: {rain:.0} mm ({usual:.0} usual) in {} wet days, mean {mean:.1} °C,          {} frost days, {} with snow lying{water}",
        whole.len(),
        count(&|m| m.wet_days),
        count(&|m| m.frost_days),
        count(&|m| m.snow_days)
    )?;
    Ok(())
}

/// The soil under the fields held (ADR-0012 §3): the last calendar year's harvests per hectare
/// and how many of them the soil held back, and the nitrogen the soil supplies this year against
/// what native ground of the same richness would.
fn report_soil(sim: &Sim, held: &[&civ_land::Field], out: &mut dyn Write) -> anyhow::Result<()> {
    if held.is_empty() {
        return Ok(());
    }
    let soil = &sim.rules().land.soil;
    let last = i32::try_from(sim.now().date().year - 1).unwrap_or(i32::MIN);
    let (mut reaped, mut kg, mut ha, mut by_soil) = (0usize, 0.0, 0.0, 0usize);
    for f in held {
        if let Some(r) = f.soil.record.iter().rev().find(|r| r.year == last) {
            reaped += 1;
            // Per hectare sown: a share kept at the sowing window's close counts its own ground.
            kg += r.kg(f.area_ha());
            ha += f.area_ha() * f64::from(r.sown_share);
            by_soil += usize::from(r.limit == civ_land::Limit::Soil);
        }
    }
    let area: f64 = held.iter().map(|f| f.area_ha()).sum();
    let supply: f64 = held
        .iter()
        .map(|f| f64::from(f.soil.supply_n) * f.area_ha())
        .sum();
    let native: f64 = held
        .iter()
        .map(|f| {
            f64::from(civ_land::FieldSoil::native(soil, f64::from(f.ground)).supply_n) * f.area_ha()
        })
        .sum();
    // Cropped ground grown over in a long rest, to be broken again (ADR-0012 §4).
    let grown = held.iter().filter(|f| !f.broken && f.harvests > 0).count();
    // What the households' middens hold, against what they would hold if none were carried out:
    // a steady household's heap settles where what it adds matches what wastes. Their ash, which
    // never wastes, is told apart (ADR-0038 §2).
    let midden = &sim.rules().people.midden;
    let now = sim.now();
    let (mut heaped, mut ash, mut members) = (0.0, 0.0, 0usize);
    for (_, h) in sim.people().households.iter() {
        heaped += h.midden.at_time(now, h.members.len(), midden);
        ash += h.midden.ash_kg;
        members += h.members.len();
    }
    let steady = midden.after(0.0, members, 365.0 * 100.0);
    writeln!(
        out,
        "  soil: {reaped} of {} fields reaped in year {last} gave {:.0} kg/ha, {by_soil} held \
         back by the soil; {grown} grown over; it supplies {:.0} kg N/ha this year, {:.0}% of \
         native ground's; middens hold {:.1} t, of it {:.2} t ash ({:.1} t besides ash if none \
         were carried out)",
        held.len(),
        kg / ha.max(1e-9),
        supply / area.max(1e-9),
        100.0 * supply / native.max(1e-9),
        (heaped + ash) / 1000.0,
        ash / 1000.0,
        steady / 1000.0
    )?;
    Ok(())
}

/// What each settlement's gathering heard and decided this year, and what its laws in force asked
/// and gave (ADR-0013): the chronicle's words, then the store and each law's tallies.
fn report_polity(sim: &Sim, from: i64, out: &mut dyn Write) -> anyhow::Result<()> {
    use civ_agents::polity::LawStatus;
    let pop = sim.people();
    let names = |id| pop.name_of(id);
    for e in pop.chronicle.iter().filter(|e| {
        e.at.minutes() >= from
            && matches!(
                e.kind,
                civ_agents::ChronicleKind::LawProposed | civ_agents::ChronicleKind::LawDecided
            )
    }) {
        let words: String = civ_agents::history::render(e, &names)
            .into_iter()
            .map(|s| match s {
                civ_agents::history::Span::Text(t)
                | civ_agents::history::Span::Person(_, t)
                | civ_agents::history::Span::Settlement(_, t)
                | civ_agents::history::Span::Firm(_, t) => t,
            })
            .collect();
        writeln!(out, "  {}: {words}", e.at.date())?;
    }
    let goods = &sim.rules().catalog.goods;
    for p in &pop.polities {
        // What it would be called, worked out from its history (ADR-0013 §6).
        let label = civ_sim::labels::label_of(sim, p);
        let place = sim
            .land()
            .settlements
            .iter()
            .find(|s| s.id == p.settlement)
            .map_or("", |s| s.name.as_str());
        let qualified = if label.modifiers.is_empty() {
            String::new()
        } else {
            format!(": {}", label.modifiers.join("; "))
        };
        writeln!(
            out,
            "  {place} would be called {}{qualified} (confidence {:.2})",
            label.in_prose(),
            label.confidence
        )?;
        if p.laws.iter().all(|l| l.status != LawStatus::InForce) {
            continue;
        }
        let held: Vec<String> = goods
            .iter()
            .zip(&p.stores)
            .filter(|(_, kg)| **kg > 0.5)
            .map(|(g, kg)| format!("{} {kg:.0} kg", g.name.to_lowercase()))
            .collect();
        let held = if held.is_empty() {
            "nothing".to_owned()
        } else {
            held.join(", ")
        };
        writeln!(out, "  the common store holds {held}")?;
        for l in p.laws.iter().filter(|l| l.status == LawStatus::InForce) {
            let c = &l.compliance;
            writeln!(
                out,
                "  law {}: {} know it; paid {} times ({:.0} kg), could not {}, kept back {}, \
                 unaware {} ({:.0} kg withheld); relief {} times ({:.0} kg), {} unanswered",
                l.id,
                l.knowers(),
                c.complied,
                c.levied_kg,
                c.could_not,
                c.evaded,
                c.unaware,
                c.withheld_kg,
                c.relieved,
                c.relief_kg,
                c.unanswered
            )?;
        }
    }
    Ok(())
}

fn report_year(
    sim: &Sim,
    year: u32,
    from: i64,
    hours: &BTreeMap<u16, f64>,
    adult_hours: f64,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let now = sim.now();
    let pop = sim.people();
    let catalog = &sim.rules().catalog;
    let goods = &catalog.goods;
    let within = |t: Option<civ_core::SimTime>| t.is_some_and(|t| t.minutes() >= from);
    let born = pop
        .records
        .values()
        .filter(|r| r.born.minutes() >= from)
        .count();
    let died = pop
        .records
        .values()
        .filter(|r| within(r.died.map(|(t, _)| t)))
        .count();
    let left = pop.records.values().filter(|r| within(r.left)).count();
    let households: Vec<_> = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| !h.members.is_empty())
        .collect();
    writeln!(
        out,
        "\nYear {year} ({}): {} people in {} households; {born} born, {died} died, {left} left",
        sim.date(),
        pop.living(),
        households.len()
    )?;
    // Harvests and shortages noted this year, and the fields people hold.
    let noted = |kind: civ_agents::ChronicleKind| {
        pop.chronicle
            .iter()
            .filter(|e| e.kind == kind && e.at.minutes() >= from)
            .map(|e| e.number)
            .collect::<Vec<f64>>()
    };
    let harvests = noted(civ_agents::ChronicleKind::HarvestIn);
    let short = noted(civ_agents::ChronicleKind::FoodRanShort);
    let held: Vec<_> = sim
        .land()
        .fields
        .iter()
        .filter(|f| {
            pop.household(f.household)
                .is_some_and(|h| !h.members.is_empty())
        })
        .collect();
    let area: f64 = held.iter().map(|f| f.area_ha()).sum();
    writeln!(
        out,
        "  harvest {:.0} kg; {} fields, {area:.1} ha held; food ran short {} times",
        harvests.iter().sum::<f64>(),
        held.len(),
        short.len()
    )?;
    report_weather(sim, &held, out)?;
    report_soil(sim, &held, out)?;
    report_polity(sim, from, out)?;
    // Stores, summed over households.
    let mut totals = vec![0.0; goods.len()];
    for h in &households {
        let stores = civ_agents::population::stores_now(h, now, &sim.rules().people, goods);
        for (t, s) in totals.iter_mut().zip(stores) {
            *t += s.max(0.0);
        }
    }
    let line = |purpose: GoodUse| {
        goods
            .iter()
            .zip(&totals)
            .filter(|(g, t)| g.purpose == purpose && **t > 0.005)
            .map(|(g, t)| {
                if purpose == GoodUse::Tool {
                    format!("{} {t:.1}", g.name)
                } else {
                    format!("{} {t:.0}", g.name)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    writeln!(out, "  food (kg): {}", line(GoodUse::Food))?;
    writeln!(
        out,
        "  fuel and materials (kg): {}; {}",
        line(GoodUse::Fuel),
        line(GoodUse::Material)
    )?;
    writeln!(out, "  tools (standard tools): {}", line(GoodUse::Tool))?;
    let lacking: Vec<String> = goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.tool.as_ref().is_some_and(|t| t.per_worker > 0.0))
        .map(|(i, g)| {
            let without = households
                .iter()
                .filter(|h| h.stores.get(i).copied().unwrap_or(0.0) < 0.02)
                .count();
            format!("{} {without}", g.name)
        })
        .collect();
    writeln!(out, "  households without: {}", lacking.join(", "))?;
    // Skills of adults.
    let adults: Vec<_> = pop
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) >= 15.0)
        .collect();
    let skills: Vec<String> = catalog
        .skills
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let levels: Vec<f64> = adults.iter().map(|p| p.skill(k)).collect();
            let mean = levels.iter().sum::<f64>() / levels.len().max(1) as f64;
            let best = levels.iter().copied().fold(0.0, f64::max);
            format!("{} {mean:.2} (best {best:.2})", s.name)
        })
        .collect();
    writeln!(out, "  adult skills: {}", skills.join(", "))?;
    // Days: hours per adult per day by activity.
    let adult_days = (adult_hours / 24.0).max(1e-9);
    let mut by: Vec<(String, f64)> = hours
        .iter()
        .map(|(&def, &h)| {
            let name = catalog
                .activities
                .get(usize::from(def))
                .map_or_else(|| "waiting".to_owned(), |a| a.name.clone());
            (name, h / adult_days)
        })
        .collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    let day: Vec<String> = by
        .iter()
        .filter(|(_, h)| *h >= 0.05)
        .map(|(n, h)| format!("{n} {h:.1}"))
        .collect();
    writeln!(out, "  an adult's day (h): {}", day.join(", "))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn content() -> ContentRegistry {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root).registry.expect("content loads")
    }

    fn report(content: &ContentRegistry, options: &RunOptions) -> String {
        let mut out = Vec::new();
        run(content, options, &mut out).expect("the run lives");
        String::from_utf8(out).expect("the report is text")
    }

    /// The report's block of year `year`, from its heading to the next year's.
    fn year_block(report: &str, year: u32) -> Vec<&str> {
        let heading = format!("Year {year} (");
        report
            .lines()
            .skip_while(|l| !l.starts_with(&heading))
            .take_while(|l| !l.is_empty())
            .collect()
    }

    /// The save the report says it kept at year `year`'s end.
    fn saved(report: &str, year: u32) -> &str {
        year_block(report, year)
            .into_iter()
            .find_map(|l| l.strip_prefix("  saved "))
            .unwrap_or_else(|| panic!("no save reported at year {year}'s end: {report}"))
    }

    /// The raw digests of every section of a save but the world's header, which keeps the
    /// wall-clock time the world was made at.
    fn digests(save: &str) -> Vec<(commons_persist::SectionTag, u32, u64)> {
        let reader =
            commons_persist::SnapshotReader::open_file(Path::new(save), Default::default())
                .expect("the save opens");
        reader
            .chunks()
            .iter()
            .filter(|c| c.tag != civ_sim::persist::SECTION_META)
            .map(|c| (c.tag, c.index, c.raw_digest))
            .collect()
    }

    /// A small world of seed 3 lived `years` with identity `3c…3c`, saved at `save_at` in `saves`.
    fn options(years: u32, save_at: Vec<u32>, saves: &Path) -> RunOptions {
        RunOptions {
            seed: 3,
            size: 256,
            band: 30,
            years,
            identity: Some([0x3c; 16]),
            save_at,
            saves: saves.to_owned(),
            ..RunOptions::default()
        }
    }

    #[test]
    fn a_save_kept_at_a_year_lives_on_as_the_unbroken_run() {
        // A world seen to die off must be replayable (plan §9, seed 3's die-off): a save
        // `--save-at` kept lives the next year exactly as the unbroken run lived it, and its
        // report is the unbroken run's.
        let content = content();
        let saves = tempfile::tempdir().expect("temp dir");
        let unbroken = report(&content, &options(2, vec![1, 2], saves.path()));
        let continued = report(
            &content,
            &RunOptions {
                years: 1,
                load: Some(PathBuf::from(saved(&unbroken, 1))),
                save_at: vec![2],
                saves: saves.path().to_owned(),
                ..RunOptions::default()
            },
        );
        assert!(
            continued.starts_with(&format!("identity {}\n", "3c".repeat(16))),
            "the save's identity is the continued run's first line: {continued}"
        );
        let (was, now) = (year_block(&unbroken, 2), year_block(&continued, 2));
        assert!(was.len() > 5, "year 2 is reported: {unbroken}");
        assert_eq!(was.len(), now.len(), "{was:#?}\n{now:#?}");
        for (w, n) in was.iter().zip(&now) {
            // The giving-up, oven, vehicles-left and loaded-ground counters are never saved: the
            // continued run's count from the load, and say so. Every other line is the unbroken
            // run's.
            let never_saved = [
                "giving up",
                "ovens and the keep",
                "vehicles left",
                "field work on loaded ground",
            ]
            .into_iter()
            .find(|k| w.starts_with(&format!("  {k} (run so far): ")));
            match never_saved {
                Some(k) => assert!(
                    n.starts_with(&format!("  {k} (since the save was loaded): ")),
                    "{n}"
                ),
                None if w.starts_with("  saved ") => {}
                None => assert_eq!(w, n, "year 2 lived on from the save"),
            }
        }
        // And year 2's end is the same state: the continued run's save, in the same world
        // folder, has every section the unbroken run's has.
        assert_ne!(saved(&unbroken, 2), saved(&continued, 2));
        assert!(
            digests(saved(&unbroken, 2)) == digests(saved(&continued, 2)),
            "year 2's saves differ"
        );
    }

    #[test]
    fn an_identity_lives_a_run_again() {
        // The run prints the identity its world was made with first, and the same seed, options
        // and identity make the same world live the same year, its save the same but for the
        // folder it went in.
        let content = content();
        let (first, second) = (
            tempfile::tempdir().expect("temp dir"),
            tempfile::tempdir().expect("temp dir"),
        );
        let (one, two) = std::thread::scope(|s| {
            let one = s.spawn(|| report(&content, &options(1, vec![1], first.path())));
            let two = s.spawn(|| report(&content, &options(1, vec![1], second.path())));
            (
                one.join().expect("the first run lives"),
                two.join().expect("the second run lives"),
            )
        });
        assert!(
            one.starts_with(&format!("identity {}\n", "3c".repeat(16))),
            "the identity is the run's first line: {one}"
        );
        assert!(one.contains("  saved "), "{one}");
        assert_eq!(
            one.replace(&first.path().display().to_string(), "<saves>"),
            two.replace(&second.path().display().to_string(), "<saves>"),
            "the identity makes the same world live the same year"
        );
        // And the same state: every section of the two saves alike but the world's header, which
        // keeps the wall-clock time each was made at.
        let (a, b) = (digests(saved(&one, 1)), digests(saved(&two, 1)));
        assert!(a.len() > 10, "{a:?}");
        assert!(a == b, "the two saves' sections differ");
    }

    #[test]
    fn a_save_at_year_outside_the_run_is_refused() {
        let content = content();
        let saves = tempfile::tempdir().expect("temp dir");
        let mut out = Vec::new();
        let refused = run(
            &content,
            &RunOptions {
                seed: 3,
                size: 256,
                band: 30,
                years: 1,
                save_at: vec![2],
                saves: saves.path().to_owned(),
                ..RunOptions::default()
            },
            &mut out,
        );
        let error = refused
            .expect_err("year 2 is past a one-year run")
            .to_string();
        assert!(error.contains("reports years 1 to 1"), "{error}");
    }
}
