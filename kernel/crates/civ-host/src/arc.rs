//! `civ-host arc`: how far a world got, decade by decade (breadth-first slice B01). It makes a
//! world as `civ-host run` does, lives it as a skip lives it (or by the minute), and prints one
//! row every few years: who lives there, what they know, make, burn, earn and buy, and what each
//! simulated year cost to run.
//!
//! It only reads. Every figure comes from what the world already keeps or counts; where it keeps
//! no count the row says `-` (`null` in JSON) rather than an estimate. No figure is judged, and
//! none names an era. Counters the kernel never saves start at nothing when a save is loaded, so
//! a row covers what was lived since the row before it, and the first row has no such figures.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use civ_agents::ChronicleKind;
use civ_agents::farm;
use civ_agents::firm::BookKind;
use civ_agents::history::{Cause, FOUND_FIRST_ANYWHERE, Origin};
use civ_agents::ledger::WageKind;
use civ_agents::market::month_of;
use civ_agents::params::{Behavior, GoodDef, GoodUse, PowerSource};
use civ_agents::person::{Flow, Flows};
use civ_agents::population::cell_of;
use civ_content::ContentRegistry;
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR};
use civ_sim::{Mode, Sim};
use serde::Serialize;

use crate::report::{self, RunOptions};

/// Years between rows, unless asked otherwise.
pub const EVERY: u32 = 10;

/// The pace of finding a world runs at. Nothing changes it yet (breadth-first slice B06).
const PACE: u32 = 1;

/// What to live and how often to say how it stands.
#[derive(Clone, Debug)]
pub struct ArcOptions {
    /// The world-generation preset, or the default one.
    pub preset: Option<String>,
    /// The world seed.
    pub seed: u64,
    /// Map side, cells.
    pub size: u32,
    /// Each founding band's size (0: the content's default).
    pub band: u32,
    /// Founding groups.
    pub groups: u32,
    /// Whether the founding groups know where the others camped.
    pub known: bool,
    /// The property regime, or the content's default.
    pub regime: Option<String>,
    /// The start (techniques founders bring besides the people profile's), or none.
    pub start: Option<String>,
    /// The world's identity, which orders the events of an instant; a fresh one when absent.
    pub identity: Option<[u8; 16]>,
    /// A save to live on from instead of making a world.
    pub load: Option<PathBuf>,
    /// Years to live.
    pub years: u32,
    /// Years between rows.
    pub every: u32,
    /// Live by the minute rather than as a skip.
    pub detailed: bool,
    /// Print JSON, one object a line: the header, then each row.
    pub json: bool,
}

/// What was lived, printed first: enough to live it again.
#[derive(Clone, Debug, Serialize)]
pub struct Header {
    /// The build's version.
    pub version: &'static str,
    /// The content's semantic fingerprint.
    pub content: String,
    /// The world's identity.
    pub identity: String,
    /// The world-generation preset and seed.
    pub preset: String,
    pub seed: u64,
    /// Map side, cells.
    pub size: u32,
    /// The property regime.
    pub regime: String,
    /// The start's content id; empty for none.
    pub start: String,
    /// Founding groups; `None` for a loaded world, whose save does not say.
    pub groups: Option<u32>,
    /// The save lived on from, if one was.
    pub loaded: Option<PathBuf>,
    /// The pace of finding.
    pub pace: u32,
    /// How the years were lived: `skip` or `detailed`.
    pub mode: &'static str,
    /// Years to live and years between rows.
    pub years: u32,
    pub every: u32,
}

/// What is known of one domain's techniques: how many of them someone living knows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Domain {
    /// The skill whose practice they are, or `no skill`.
    pub domain: String,
    /// Techniques of it known to someone living.
    pub known: u32,
    /// Techniques of it in the content.
    pub of: u32,
}

/// Heat in the fuel burned, by source. What water, engines and current delivered as work is not
/// counted by the kernel, so it is always `None`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Energy {
    /// Burned for warmth and cooking, gigajoules by fuel.
    pub hearths_gj: BTreeMap<String, f64>,
    /// Put into making, engines and lamps, gigajoules by fuel. Wood charred for charcoal counts,
    /// and so does the charcoal when it is used.
    pub making_gj: BTreeMap<String, f64>,
    /// Work from falling water and current from dynamos: no count is kept.
    pub water_gj: Option<f64>,
    pub current_gj: Option<f64>,
}

/// What happened since the row before.
#[derive(Clone, Debug, Serialize)]
pub struct Since {
    /// Years since the row before.
    pub years: u32,
    /// The share of work time spent on the household's own fields: work is every activity but
    /// sleep, meals, company, rest and play, without the walk to it (as Gate B counts it).
    pub farming_share: Option<f64>,
    /// The share of households fed mostly by pay or purchase: no count is kept.
    pub fed_by_pay_or_purchase: Option<f64>,
    /// Finds, by technique, and those of them that were the first anywhere.
    pub found: BTreeMap<String, u32>,
    pub first_found: BTreeSet<String>,
    /// Times the last knower in a settlement died or left, by technique.
    pub lost: BTreeMap<String, u32>,
    /// Techniques someone knew at the row before that nobody living knows now.
    pub known_to_nobody: Vec<String>,
    /// Goods made that are not food, in each good's own unit.
    pub made: BTreeMap<String, f64>,
    /// Heat in the fuel burned.
    pub energy: Energy,
    /// Births, and deaths by cause.
    pub births: u32,
    pub deaths: BTreeMap<String, u32>,
    /// Field work for hire: the hours paid for, and the grain an hour of it earned, kg.
    pub field_hire_h: f64,
    pub field_pay_kg_h: Option<f64>,
    /// Work for hire at workshops that pay in food: the hours, and the food an hour of it earned,
    /// kg of grain of the same energy.
    pub workshop_hire_h: f64,
    pub workshop_pay_kg_h: Option<f64>,
    /// Food sold at the settlements' markets, millions of kilocalories, and what was eaten.
    pub food_bought_mcal: f64,
    pub food_eaten_mcal: f64,
    /// The most ground under a crop on any day of the last year, hectares.
    pub sown_ha: f64,
    /// Seconds of the machine's time a simulated year took.
    pub wall_s_per_year: f64,
}

/// How the world stands at a year's end.
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    /// Whole years lived since the first row.
    pub year: u32,
    /// The world's date.
    pub date: String,
    /// People living.
    pub people: usize,
    /// Settlements with someone living in them.
    pub settlements: u32,
    /// The name and people of the largest.
    pub largest: Option<(String, u32)>,
    /// Techniques known to someone living, and by domain.
    pub known: u32,
    pub domains: Vec<Domain>,
    /// Machines and lines standing, by kind.
    pub installations: BTreeMap<String, u64>,
    /// Ground that could be broken for a field within a field's walk of a lived-in settlement's
    /// hearth, hectares, whether or not something stands on it: gaps between fields and homes
    /// leave less than this to sow.
    pub workable_ha: f64,
    /// What happened since the row before; `None` for the first.
    pub since: Option<Since>,
}

/// A line of the JSON output.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Line<'a> {
    Header(&'a Header),
    Row(&'a Row),
}

/// Makes (or loads) the world `options` asks for, lives it and prints its header and rows to
/// `out`; returns the world as it then stands.
pub fn run(
    content: &ContentRegistry,
    options: &ArcOptions,
    out: &mut dyn Write,
) -> anyhow::Result<Sim> {
    if options.every == 0 {
        anyhow::bail!("--every takes one year or more");
    }
    let mut sim = match &options.load {
        Some(path) => civ_sim::persist::load(path, content)
            .map_err(|e| anyhow::anyhow!("cannot load {}: {e}", path.display()))?,
        None => {
            let Some(others) = options.groups.checked_sub(1) else {
                anyhow::bail!("--groups takes one group or more");
            };
            let made = RunOptions {
                preset: options.preset.clone(),
                seed: options.seed,
                size: options.size,
                band: options.band,
                neighbours: vec![options.band; others as usize],
                neighbours_known: options.known,
                regime: options.regime.clone(),
                start: options.start.clone(),
                identity: options.identity,
                ..RunOptions::default()
            };
            // What `run` says of a world it makes is in the header here.
            report::make(content, &made, &mut std::io::sink())?
        }
    };
    let header = Header {
        version: env!("CARGO_PKG_VERSION"),
        content: content.fingerprint_hex(),
        identity: sim.meta().world_id_hex(),
        preset: sim.meta().preset_id.clone(),
        seed: sim.meta().seed,
        size: sim.map().width,
        regime: sim.regime().id.clone(),
        start: sim.meta().start_id.clone(),
        groups: options.load.is_none().then_some(options.groups),
        loaded: options.load.clone(),
        pace: PACE,
        mode: if options.detailed { "detailed" } else { "skip" },
        years: options.years,
        every: options.every,
    };
    if options.json {
        writeln!(out, "{}", serde_json::to_string(&Line::Header(&header))?)?;
    } else {
        writeln!(out, "{}", header_words(&header))?;
    }
    live(&mut sim, options, &mut |row| {
        if options.json {
            writeln!(out, "{}", serde_json::to_string(&Line::Row(row))?)?;
        } else {
            writeln!(out, "{}", row_words(row))?;
        }
        // Seen as it comes: a long run is watched, and may be stopped.
        out.flush()?;
        Ok(())
    })?;
    Ok(sim)
}

/// Lives `sim` the years asked, from its next midnight, handing on a row there, one every
/// `every` years and one at the last year's end. A world nobody is left in ends early, with a
/// row at that year's end.
fn live(
    sim: &mut Sim,
    options: &ArcOptions,
    each: &mut dyn FnMut(&Row) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let stopped = |e: civ_sim::SimError| anyhow::anyhow!("the world stopped: {e}");
    // A save may have been kept at a speed that lives a day at a time.
    let kept_at = sim.speed();
    let slowed = options.detailed && Mode::of_speed(kept_at) != Mode::Detailed;
    if slowed {
        sim.set_speed(1.0).map_err(stopped)?;
    }
    let skip = (!options.detailed).then(|| sim.begin_skip());
    sim.advance_to_midnight().map_err(stopped)?;
    let start = sim.now().minutes();
    let mut before = Counts::of(sim);
    each(&row(sim, 0, &before, None))?;
    let mut traded = Traded::from(sim);
    let mut last_row = 0;
    let mut wall_s = 0.0;
    for year in 1..=options.years {
        let end = start + i64::from(year) * MINUTES_PER_YEAR;
        let mut sown_ha = 0.0f64;
        while sim.now().minutes() < end {
            let step = (end - sim.now().minutes()).min(MINUTES_PER_DAY);
            let began = Instant::now();
            sim.advance_minutes(step).map_err(stopped)?;
            wall_s += began.elapsed().as_secs_f64();
            sown_ha = sown_ha.max(sown(sim));
        }
        // Read every year: a market's history keeps only its last twenty.
        traded.read_on(sim);
        let over = sim.people().living() == 0;
        if year % options.every == 0 || year == options.years || over {
            let now = Counts::of(sim);
            let years = year - last_row;
            let since = since(sim, &before, &now, &traded, years, sown_ha, wall_s);
            each(&row(sim, year, &now, Some(since)))?;
            (before, last_row, wall_s) = (now, year, 0.0);
            (traded.food_kcal, traded.wages_kcal, traded.wages_h) = (0.0, 0.0, 0.0);
        }
        if over {
            break;
        }
    }
    if let Some(restore) = skip {
        sim.end_skip(restore);
    }
    if slowed {
        sim.set_speed(kept_at).map_err(stopped)?;
    }
    Ok(())
}

/// What the world has counted by a moment; a row's figures are the difference of two.
struct Counts {
    /// Every technique, whether someone living knows it.
    known: Vec<bool>,
    chronicle: u64,
    births: u32,
    deaths: Vec<u32>,
    flows: Flows,
    work: [f64; Behavior::ALL.len()],
    field_hire_h: f64,
    field_paid_kg: f64,
}

impl Counts {
    fn of(sim: &Sim) -> Counts {
        let people = sim.people();
        let techniques = sim.rules().catalog.techniques.len();
        let mut deaths = vec![0; Cause::ALL.len()];
        for (_, cause) in people.records.values().filter_map(|r| r.died) {
            if let Some(i) = Cause::ALL.iter().position(|&c| c == cause) {
                deaths[i] += 1;
            }
        }
        // Field work is paid in the crops' grain, by the hour agreed.
        let field = WageKind::ALL
            .iter()
            .filter(|&&k| k != WageKind::Workshop)
            .map(|&k| &people.margins.agreed[k as usize]);
        Counts {
            known: (0..techniques)
                .map(|t| people.people.iter().any(|(_, p)| p.knows(t)))
                .collect(),
            chronicle: sim.chronicle_head(),
            births: people
                .records
                .values()
                .filter(|r| r.origin == Origin::Born)
                .count() as u32,
            deaths,
            flows: people.flows(),
            work: people.time_use.work,
            field_hire_h: field.clone().map(|a| a.paid_h).sum(),
            field_paid_kg: field.map(|a| a.paid).sum(),
        }
    }
}

/// Food sold and wages paid in food since the row before, read from the months the markets and
/// the workshops' books keep.
#[derive(Default)]
struct Traded {
    food_kcal: f64,
    wages_kcal: f64,
    wages_h: f64,
    /// The month under way at the last reading, and what it held then.
    month: u32,
    held: [f64; 3],
}

impl Traded {
    /// Begins at `sim`'s present, with nothing sold or paid.
    fn from(sim: &Sim) -> Traded {
        let month = month_of(sim.now());
        Traded {
            month,
            held: Self::since_month(sim, month),
            ..Traded::default()
        }
    }

    /// Adds what was sold and paid since the last reading.
    fn read_on(&mut self, sim: &Sim) {
        let [food, wages, hours] = Self::since_month(sim, self.month);
        self.food_kcal += (food - self.held[0]).max(0.0);
        self.wages_kcal += (wages - self.held[1]).max(0.0);
        self.wages_h += (hours - self.held[2]).max(0.0);
        self.month = month_of(sim.now());
        self.held = Self::since_month(sim, self.month);
    }

    /// From the start of month `month`: the energy of the food sold at every market, that of the
    /// food workshops paid as wages, and the hours hired for it. A workshop's month with wages in
    /// something else besides is left out whole, as its hours are not kept apart by what paid
    /// them.
    fn since_month(sim: &Sim, month: u32) -> [f64; 3] {
        let people = sim.people();
        let goods = &sim.rules().catalog.goods;
        let kcal = |g: u16| food_kcal(goods, usize::from(g));
        let food = people
            .markets
            .iter()
            .flat_map(|m| &m.history)
            .filter(|h| h.month >= month)
            .filter_map(|h| Some(f64::from(h.units) * kcal(h.good)?))
            .sum();
        let (mut wages, mut hours) = (0.0, 0.0);
        for s in people.firms.iter().flat_map(|f| &f.books.months) {
            if s.month < month || s.hired_h <= 0.0 {
                continue;
            }
            let paid: Option<f64> = s
                .lines
                .iter()
                .filter(|(k, _, _)| *k == BookKind::Wages)
                .map(|&(_, g, amount)| Some(f64::from(amount) * kcal(g)?))
                .sum();
            if let Some(paid) = paid.filter(|&p| p > 0.0) {
                wages += paid;
                hours += f64::from(s.hired_h);
            }
        }
        [food, wages, hours]
    }
}

/// The energy of a kilogram of good `g`, if it is food.
fn food_kcal(goods: &[GoodDef], g: usize) -> Option<f64> {
    goods
        .get(g)
        .filter(|d| d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0)
        .map(|d| d.kcal_per_kg)
}

/// Ground under a crop today, hectares.
fn sown(sim: &Sim) -> f64 {
    let fields = &sim.land().fields;
    let crops = &sim.rules().catalog.crops;
    crops
        .iter()
        .enumerate()
        .map(|(ci, crop)| farm::sown_ha(fields.iter(), crop, ci))
        .sum()
}

/// Ground a field could be broken on within a field's walk of a lived-in settlement's hearth,
/// hectares: the cells the kernel itself looks for a field among, each counted once.
fn workable(sim: &Sim) -> f64 {
    let (map, nav, land, rules) = (sim.map(), sim.nav(), sim.land(), sim.rules());
    let walk_s = (rules.people.farm.max_walk_minutes * 60.0) as f32;
    let mut cells: BTreeSet<u32> = BTreeSet::new();
    for s in &land.settlements {
        if sim.people().residents(s.id) == 0 {
            continue;
        }
        let hearth = cell_of(map, s.hearth_m);
        let reach = nav.travel_field(&map.elevation, hearth, walk_s, &|c| land.wear.factor(c));
        let found = farm::breakable_in_reach(map, nav, land, &rules.land, &reach, &rules.people);
        cells.extend(found.into_iter().map(|(c, _)| c));
    }
    cells.len() as f64 * f64::from(map.cell_size_m).powi(2) / 10_000.0
}

/// Machines and lines standing, by kind: installations by falling water whose headrace is dug,
/// engines set at pits, every engine, dynamo, lift and telegraph instrument held, and lines,
/// mains, wires and hookups that are whole.
fn installations(sim: &Sim) -> BTreeMap<String, u64> {
    let land = sim.land();
    let goods = &sim.rules().catalog.goods;
    let mut out = BTreeMap::new();
    let mut add = |name: &str, n: usize| {
        if n > 0 {
            *out.entry(name.to_lowercase()).or_default() += n as u64;
        }
    };
    let ready = (0..land.installations.len()).filter(|&i| land.installation_ready(i));
    add("water wheels at work", ready.count());
    add("engines set at pits", land.engines.len());
    for (d, held) in goods.iter().zip(sim.people().goods_held()) {
        let machine = d.power.is_some_and(|p| p.source != PowerSource::Water)
            || d.lift.is_some()
            || d.telegraph.is_some();
        if machine {
            add(&format!("{} held", d.name), held.max(0.0).floor() as usize);
        }
    }
    let tracks = land.ways.list.iter().filter(|w| w.track.is_some());
    add("rail lines", tracks.count());
    let mains = land.gas.mains.iter().filter(|m| m.whole() && !m.broken);
    add("gas mains", mains.count());
    let on_gas = land.gas.connections.iter().filter(|c| !c.cut_off);
    add("homes on gas", on_gas.count());
    let lines = land.wires.lines.iter().filter(|l| l.whole() && !l.broken);
    add("lines of current", lines.count());
    let on_current = land.wires.hookups.iter().filter(|h| !h.cut_off);
    add("homes on current", on_current.count());
    let wires = land.wires.telegraphs.iter();
    add(
        "telegraph wires",
        wires.filter(|t| t.whole() && !t.broken).count(),
    );
    out
}

/// How `sim` stands, `counts` being its counts now.
fn row(sim: &Sim, year: u32, counts: &Counts, since: Option<Since>) -> Row {
    let catalog = &sim.rules().catalog;
    let lived: Vec<(&str, u32)> = sim
        .land()
        .settlements
        .iter()
        .map(|s| (s.name.as_str(), sim.people().residents(s.id)))
        .filter(|&(_, n)| n > 0)
        .collect();
    let mut domains: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for (t, &known) in catalog.techniques.iter().zip(&counts.known) {
        let skill = t.domain.and_then(|k| catalog.skills.get(k));
        let d = domains
            .entry(skill.map_or("no skill", |s| s.name.as_str()))
            .or_default();
        d.0 += u32::from(known);
        d.1 += 1;
    }
    Row {
        year,
        date: sim.date().to_string(),
        people: sim.people().living(),
        settlements: lived.len() as u32,
        largest: lived
            .iter()
            .rev()
            .max_by_key(|(_, n)| *n)
            .map(|&(name, n)| (name.to_owned(), n)),
        known: counts.known.iter().filter(|&&k| k).count() as u32,
        domains: domains
            .into_iter()
            .map(|(domain, (known, of))| Domain {
                domain: domain.to_lowercase(),
                known,
                of,
            })
            .collect(),
        installations: installations(sim),
        workable_ha: workable(sim),
        since,
    }
}

/// What happened between the counts `before` and `now`.
fn since(
    sim: &Sim,
    before: &Counts,
    now: &Counts,
    traded: &Traded,
    years: u32,
    sown_ha: f64,
    wall_s: f64,
) -> Since {
    let rules = sim.rules();
    let (catalog, goods) = (&rules.catalog, &rules.catalog.goods);
    // Work as Gate B counts it (`consistency.rs`): every activity but these.
    let not_work = [
        Behavior::Sleep,
        Behavior::Eat,
        Behavior::Socialize,
        Behavior::Rest,
        Behavior::Play,
    ];
    let (mut work, mut farmed) = (0.0, 0.0);
    for (i, b) in Behavior::ALL.iter().enumerate() {
        let spent = now.work[i] - before.work[i];
        if !not_work.contains(b) {
            work += spent;
        }
        if *b == Behavior::Farm {
            farmed += spent;
        }
    }
    let (mut found, mut lost) = (BTreeMap::new(), BTreeMap::new());
    let mut first_found = BTreeSet::new();
    let entries = sim.people().chronicle.iter().rev();
    for e in entries.take_while(|e| e.seq > before.chronicle) {
        match e.kind {
            ChronicleKind::TechniqueFound => {
                *found.entry(e.name.clone()).or_default() += 1;
                if e.number.round() as i64 == FOUND_FIRST_ANYWHERE {
                    first_found.insert(e.name.clone());
                }
            }
            ChronicleKind::TechniqueLost => *lost.entry(e.name.clone()).or_default() += 1,
            _ => {}
        }
    }
    let moved = |flow: Flow, g: usize| now.flows.get(flow, g) - before.flows.get(flow, g);
    let by_good = |amount: &dyn Fn(usize, &GoodDef) -> f64| -> BTreeMap<String, f64> {
        goods
            .iter()
            .enumerate()
            .map(|(g, d)| (d.name.to_lowercase(), amount(g, d)))
            .filter(|&(_, x)| x > 1e-9)
            .collect()
    };
    let heat = |flow: Flow| {
        by_good(&|g, d| {
            d.fuel
                .map_or(0.0, |f| moved(flow, g) * f.mj_per_kg / 1000.0)
        })
    };
    let mcal = |flow: Flow| {
        let kcal = (0..goods.len()).filter_map(|g| Some(moved(flow, g) * food_kcal(goods, g)?));
        kcal.sum::<f64>() / 1e6
    };
    let grain_kcal = catalog
        .crops
        .get(rules.people.farm.crop)
        .and_then(|c| food_kcal(goods, c.good));
    let per_hour = |amount: f64, hours: f64| (hours > 1e-9).then(|| amount / hours);
    let field_hire_h = now.field_hire_h - before.field_hire_h;
    Since {
        years,
        farming_share: (work > 0.0).then(|| farmed / work),
        fed_by_pay_or_purchase: None,
        found,
        first_found,
        lost,
        known_to_nobody: catalog
            .techniques
            .iter()
            .enumerate()
            .filter(|&(t, _)| before.known[t] && !now.known[t])
            .map(|(_, t)| t.name.clone())
            .collect(),
        made: by_good(&|g, d| {
            if d.purpose == GoodUse::Food {
                0.0
            } else {
                moved(Flow::Made, g)
            }
        }),
        energy: Energy {
            hearths_gj: heat(Flow::Burned),
            making_gj: heat(Flow::Used),
            water_gj: None,
            current_gj: None,
        },
        births: now.births - before.births,
        deaths: Cause::ALL
            .iter()
            .enumerate()
            .map(|(i, c)| (c.label().to_owned(), now.deaths[i] - before.deaths[i]))
            .filter(|&(_, n)| n > 0)
            .collect(),
        field_hire_h,
        field_pay_kg_h: per_hour(now.field_paid_kg - before.field_paid_kg, field_hire_h),
        workshop_hire_h: traded.wages_h,
        workshop_pay_kg_h: grain_kcal.and_then(|k| per_hour(traded.wages_kcal / k, traded.wages_h)),
        food_bought_mcal: traded.food_kcal / 1e6,
        food_eaten_mcal: mcal(Flow::Eaten),
        sown_ha,
        wall_s_per_year: wall_s / f64::from(years.max(1)),
    }
}

/// The header in words.
pub fn header_words(h: &Header) -> String {
    let mut s = format!(
        "arc: {} seed {} on a {}-cell map, {}, start {}, regime {}, content {}, pace {}\nidentity \
         {}; {} years, a row every {}, lived {}; `-` is a figure the kernel keeps no count of",
        h.preset,
        h.seed,
        h.size,
        h.groups
            .map_or_else(|| "a loaded world".to_owned(), |n| format!("{n} groups")),
        if h.start.is_empty() { "none" } else { &h.start },
        h.regime,
        h.content,
        h.pace,
        h.identity,
        h.years,
        h.every,
        if h.mode == "skip" {
            "by household as a skip"
        } else {
            "by the minute"
        },
    );
    if let Some(path) = &h.loaded {
        let _ = write!(s, "\nlived on from {}", path.display());
    }
    s
}

/// A row in words: its year on a line, then what it says of each thing on its own.
pub fn row_words(r: &Row) -> String {
    let mut s = format!(
        "\nyear {} ({}): {} people in {} settlements",
        r.year, r.date, r.people, r.settlements
    );
    if let Some((name, n)) = &r.largest {
        let _ = write!(s, ", the largest {name} with {n}");
    }
    let mut line = |name: &str, text: String| {
        let _ = write!(s, "\n  {name}: {text}");
    };
    let domains = r
        .domains
        .iter()
        .map(|d| format!("{} {} of {}", d.domain, d.known, d.of));
    line(
        "techniques known",
        format!("{} ({})", r.known, listed(domains)),
    );
    let since = r.since.as_ref();
    let or_dash = |f: &dyn Fn(&Since) -> String| since.map_or_else(|| "-".to_owned(), f);
    line(
        "found",
        or_dash(&|x| {
            listed(x.found.iter().map(|(t, n)| {
                let first = if x.first_found.contains(t) {
                    ", the first anywhere"
                } else {
                    ""
                };
                format!("{t} ({n}{first})")
            }))
        }),
    );
    line(
        "lost from a settlement",
        or_dash(&|x| listed(x.lost.iter().map(|(t, n)| format!("{t} ({n})")))),
    );
    line(
        "known to nobody any more",
        or_dash(&|x| listed(x.known_to_nobody.iter().cloned())),
    );
    line(
        "farming, share of work hours",
        percent(since.and_then(|x| x.farming_share)),
    );
    line(
        "households fed mostly by pay or purchase",
        percent(since.and_then(|x| x.fed_by_pay_or_purchase)),
    );
    line("made, besides food", or_dash(&|x| amounts(&x.made)));
    line(
        "heat in fuel, GJ",
        or_dash(&|x| {
            format!(
                "warmth and cooking {}; making, engines and lamps {}",
                amounts(&x.energy.hearths_gj),
                amounts(&x.energy.making_gj)
            )
        }),
    );
    line("work from water and current", "-".to_owned());
    line(
        "installations",
        listed(r.installations.iter().map(|(k, n)| format!("{k} {n}"))),
    );
    line("births", or_dash(&|x| x.births.to_string()));
    line(
        "deaths",
        or_dash(&|x| {
            let by = listed(x.deaths.iter().map(|(c, n)| format!("{c} {n}")));
            format!("{} ({by})", x.deaths.values().sum::<u32>())
        }),
    );
    line(
        "pay, kg of grain an hour",
        or_dash(&|x| {
            let pay = |kg: Option<f64>, h: f64| match kg {
                Some(kg) => format!("{kg:.2} over {h:.0} h"),
                None => "none hired".to_owned(),
            };
            format!(
                "field work {}; workshops {}",
                pay(x.field_pay_kg_h, x.field_hire_h),
                pay(x.workshop_pay_kg_h, x.workshop_hire_h)
            )
        }),
    );
    line(
        "food bought",
        or_dash(&|x| {
            let share = x.food_bought_mcal / x.food_eaten_mcal;
            format!(
                "{:.1} Mcal, {} of the {:.1} eaten",
                x.food_bought_mcal,
                percent(share.is_finite().then_some(share)),
                x.food_eaten_mcal
            )
        }),
    );
    line(
        "hectares sown, of those workable in reach",
        format!(
            "{} of {:.1}",
            or_dash(&|x| format!("{:.1}", x.sown_ha)),
            r.workable_ha
        ),
    );
    line(
        "wall seconds a simulated year",
        or_dash(&|x| format!("{:.1}", x.wall_s_per_year)),
    );
    s
}

fn listed(parts: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = parts.collect();
    if all.is_empty() {
        "none".to_owned()
    } else {
        all.join(", ")
    }
}

/// Amounts by name, to the tenth where small.
fn amounts(by: &BTreeMap<String, f64>) -> String {
    listed(by.iter().map(|(name, x)| {
        if *x < 10.0 {
            format!("{name} {x:.1}")
        } else {
            format!("{name} {x:.0}")
        }
    }))
}

fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "-".to_owned(), |x| format!("{:.1} %", x * 100.0))
}
