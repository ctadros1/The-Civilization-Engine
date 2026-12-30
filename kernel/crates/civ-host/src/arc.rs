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
use civ_agents::history::{Cause, FOUND_FIRST_ANYWHERE, Origin, PersonRecord};
use civ_agents::knowledge::Pace;
use civ_agents::ledger::WageKind;
use civ_agents::market::month_of;
use civ_agents::params::{Behavior, GoodDef, GoodUse, PowerSource};
use civ_agents::person::{Flow, Flows};
use civ_agents::population::{
    CLAIMS, DAY_PARTS, Dealt, LOSSES, PREPARING_EARLIER, PREPARING_ON, Unlived, WISHES, cell_of,
};
use civ_content::ContentRegistry;
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR};
use civ_core::{PermanentId, SimTime};
use civ_land::ways::Way;
use civ_land::{Field, FieldStage, FieldTask};
use civ_sim::{Mode, Sim};
use serde::Serialize;

use crate::consistency::roofed_households;
use crate::report::{self, RunOptions, food_mcal};

/// Years between rows, unless asked otherwise.
pub const EVERY: u32 = 10;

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
    /// How fast things are found out (breadth-first slice B06); a loaded world keeps its own when
    /// absent, and a new one begins at the content's.
    pub pace: Option<Pace>,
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
    /// The size asked for each of them (0: the content's default), and whether they knew where the
    /// others camped; `None` for a loaded world likewise.
    pub band: Option<u32>,
    pub known: Option<bool>,
    /// The save lived on from, if one was.
    pub loaded: Option<PathBuf>,
    /// The pace of finding, as a number of times the content's own.
    pub pace: f64,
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
    /// Put into making, engines and gas lamps, gigajoules by fuel. Fuel turned into another fuel
    /// counts, and so does the fuel it became when that is used, so these are not to be summed.
    /// Tallow has no heat in the content, so fat lamps are not here.
    pub making_gj: BTreeMap<String, f64>,
    /// Work from falling water and current from dynamos: no count is kept.
    pub water_gj: Option<f64>,
    pub current_gj: Option<f64>,
}

/// One kind of claim (new ground, a home, a workshop) in the days lived by household, by how much
/// of one a part of a day wanted ([`WISHES`]).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Claims {
    pub of: &'static str,
    /// Parts of a day that wanted it, and how many were wanted and dealt in them.
    pub parts: [u32; WISHES.len()],
    pub wanted: [f64; WISHES.len()],
    pub dealt: [u32; WISHES.len()],
    /// The variance of a count dealt as often as wanted, to tell chance from loss.
    pub variance: [f64; WISHES.len()],
}

/// Blocks left as their field task was finished, and the hours that left over.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Ended {
    pub times: u32,
    pub left_h: f64,
    /// Of those hours, the ones no later block of the part used, by how preparing stood in the
    /// part's list before them ([`PREPARING_EARLIER`]).
    pub unused_h: BTreeMap<&'static str, f64>,
}

/// One part of the day (morning, afternoon, evening) in the days lived by household: what of its
/// hours was not lived, and why. Hours are everybody's, walks included, by what people did.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PartOfDay {
    pub of: &'static str,
    /// Hours there were to share, and of them the hours with nothing to choose.
    pub to_share_h: f64,
    pub no_choice_h: f64,
    /// Hours something had once a day was chosen for past its one time, and nobody had; and what
    /// each has of the hours past those limits where they are shared among the rest.
    pub past_limit_h: BTreeMap<&'static str, f64>,
    pub shared_out_h: BTreeMap<&'static str, f64>,
    /// Hours wanted and not lived, by what took them ([`LOSSES`]): less than nothing is time lived
    /// beyond what was wanted.
    pub unlived_h: BTreeMap<&'static str, BTreeMap<&'static str, f64>>,
    /// Field tasks finished before a block of them was lived.
    pub ended: BTreeMap<&'static str, Ended>,
    /// Times preparing was open to someone, and of them the times it was scored at or below nought,
    /// by its ground ([`PREPARING_ON`]).
    pub preparing: BTreeMap<&'static str, (u32, u32)>,
}

/// Fields that share ground with one marked out before them: how many, and their area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Shared {
    pub fields: u32,
    pub ha: f64,
}

/// How the ground stood at the midnight after the sowing window closed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Closed {
    pub people: usize,
    /// Ground under a crop, hectares, and the same with each piece of ground counted once.
    pub sown_ha: f64,
    pub sown_once_ha: f64,
    /// Ground prepared at the window's last midnight and fallow at this, its season lost.
    pub lapsed_ha: f64,
    /// Ground broken and fallow at both, which nobody prepared again: its breaking bought no crop
    /// this season.
    pub unsown_ha: f64,
    pub on_anothers_ground: Shared,
}

/// Those who died of hunger in the last year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Starved {
    /// By the month they died in, year and month ("2-04").
    pub by_month: BTreeMap<String, u32>,
    /// Those who died before the year's first threshing was read, and after it.
    pub before_threshing: u32,
    pub after_threshing: u32,
    /// Whether anything was threshed in the year.
    pub threshed: bool,
}

/// Where food came from and went, millions of kilocalories. Grain set aside as seed is the
/// crop's too, but is counted apart from it, as the kernel counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Food {
    pub crop_mcal: f64,
    pub seed_mcal: f64,
    pub elsewhere_mcal: f64,
    pub spoiled_mcal: f64,
    /// Kilocalories eaten a head a day.
    pub eaten_kcal_head_day: Option<f64>,
}

/// What happened since the row before.
#[derive(Clone, Debug, Serialize)]
pub struct Since {
    /// Years since the row before.
    pub years: u32,
    /// The share of work time spent on fields, the household's own or another's for hire: work is
    /// every activity but sleep, meals, company, rest and play, without the walk to it (as Gate B
    /// counts it). Hired field work is the hours paid for, a capable adult's.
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
    /// Work for hire at workshops: all its hours; of those, the hours of workshops' months paid in
    /// food alone; and the food an hour of these earned, kg of grain of the same energy. `None`
    /// where hours were hired but none can be told in grain: what a month paid is kept by good,
    /// its hours are not.
    pub workshop_hire_h: f64,
    pub workshop_food_paid_h: f64,
    pub workshop_pay_kg_h: Option<f64>,
    /// Food sold at the settlements' markets, millions of kilocalories, and what was eaten.
    pub food_bought_mcal: f64,
    pub food_eaten_mcal: f64,
    pub food: Food,
    /// Of the days lived by household: claims wanted and dealt, fields laid, and the hours their
    /// blocks took of those there were to share.
    pub claims: Vec<Claims>,
    pub fields_laid: u32,
    pub lived_h: f64,
    pub to_share_h: f64,
    /// And what of those hours was not lived, by the part of the day.
    pub parts: Vec<PartOfDay>,
    /// The most ground under a crop on any day of the last year, hectares, and the same with each
    /// piece of ground counted once, however many fields lie on it.
    pub sown_ha: f64,
    pub sown_once_ha: f64,
    /// As the last year's sowing window closed, if it did.
    pub window_closed: Option<Closed>,
    pub starved: Starved,
    /// Households without a dwelling of their own under a roof on the last year's 1 November, and
    /// households in all.
    pub roofless: Option<(usize, usize)>,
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
    /// Fields that lie on another field's ground: one piece of ground gives one crop, so there
    /// should be none.
    pub on_anothers_ground: Shared,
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
    let made = options.load.is_none();
    // A new world begins at it; one lived on from is changed as an observer changes it.
    if let Some(pace) = options.pace {
        if made {
            sim.begin_at_pace(pace);
        } else if pace != sim.finding_pace() {
            sim.set_finding_pace(pace).map_err(|e| anyhow::anyhow!(e))?;
        }
    }
    let header = Header {
        version: env!("CARGO_PKG_VERSION"),
        content: content.fingerprint_hex(),
        identity: sim.meta().world_id_hex(),
        preset: sim.meta().preset_id.clone(),
        seed: sim.meta().seed,
        size: sim.map().width,
        regime: sim.regime().id.clone(),
        start: sim.meta().start_id.clone(),
        groups: made.then_some(options.groups),
        band: made.then_some(options.band),
        known: made.then_some(options.known),
        loaded: options.load.clone(),
        pace: sim.finding_pace().times(),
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
    let mut days = Days::default();
    for year in 1..=options.years {
        let end = start + i64::from(year) * MINUTES_PER_YEAR;
        days.new_year();
        while sim.now().minutes() < end {
            let step = (end - sim.now().minutes()).min(MINUTES_PER_DAY);
            let began = Instant::now();
            sim.advance_minutes(step).map_err(stopped)?;
            days.wall_s += began.elapsed().as_secs_f64();
            days.read(sim, sim.now());
        }
        // Read every year: a market's history keeps only its last twenty.
        traded.read_on(sim);
        let over = sim.people().living() == 0;
        if year % options.every == 0 || year == options.years || over {
            let now = Counts::of(sim);
            let years = year - last_row;
            let since = since(sim, &before, &now, &traded, years, &days);
            each(&row(sim, year, &now, Some(since)))?;
            (before, last_row) = (now, year);
            (days.person_days, days.wall_s) = (0.0, 0.0);
            traded.sums = Sums::default();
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

/// What is read at each midnight between two rows.
#[derive(Debug, Default)]
struct Days {
    /// People living, summed over the days, and the seconds the days took.
    person_days: f64,
    wall_s: f64,
    /// Of the year under way, as [`Since`] says them.
    sown_ha: f64,
    sown_once_ha: f64,
    window_closed: Option<Closed>,
    roofless: Option<(usize, usize)>,
    /// The fields prepared at the sowing window's last midnight, until the next is read.
    prepared: Option<BTreeSet<PermanentId>>,
    /// The hours of threshing counted by the last midnight read, and the first midnight of the year
    /// at which there were more.
    thresh_h: Option<f64>,
    threshed_at: Option<SimTime>,
}

impl Days {
    fn new_year(&mut self) {
        (self.sown_ha, self.sown_once_ha) = (0.0, 0.0);
        (self.window_closed, self.roofless, self.threshed_at) = (None, None, None);
    }

    /// Reads `sim` as it stands at the midnight `at`.
    fn read(&mut self, sim: &Sim, at: SimTime) {
        let (people, fields) = (sim.people().living(), &sim.land().fields);
        self.person_days += people as f64;
        let (sown_ha, sown_once_ha) = (sown(sim), sown_once(sim));
        self.sown_ha = self.sown_ha.max(sown_ha);
        self.sown_once_ha = self.sown_once_ha.max(sown_once_ha);
        let (day, rules) = (at.day_index(), sim.rules());
        if let Some(crop) = rules.catalog.crops.get(rules.people.farm.crop) {
            if let Some(were) = self.prepared.take()
                && !crop.can_prepare(day)
            {
                let lapsed = |f: &&Field| f.stage == FieldStage::Fallow && were.contains(&f.id);
                let unsown =
                    |f: &&Field| f.stage == FieldStage::Fallow && f.broken && !were.contains(&f.id);
                self.window_closed = Some(Closed {
                    people,
                    sown_ha,
                    sown_once_ha,
                    lapsed_ha: fields.iter().filter(lapsed).map(Field::area_ha).sum(),
                    unsown_ha: fields.iter().filter(unsown).map(Field::area_ha).sum(),
                    on_anothers_ground: on_anothers_ground(fields),
                });
            }
            if crop.can_prepare(day) && !crop.can_prepare(day + 1) {
                let prepared = fields.iter().filter(|f| f.stage == FieldStage::Prepared);
                self.prepared = Some(prepared.map(|f| f.id).collect());
            }
        }
        let tasks = FieldTask::ALL.iter().zip(sim.people().margins.field_h);
        let threshing = tasks.filter(|&(&task, _)| task == FieldTask::Thresh);
        let thresh_h: f64 = threshing.map(|(_, h)| h).sum();
        if self.thresh_h.is_some_and(|h| h < thresh_h) && self.threshed_at.is_none() {
            self.threshed_at = Some(at);
        }
        self.thresh_h = Some(thresh_h);
        let date = at.date();
        if (date.month, date.day) == (11, 1) {
            let (households, roofed) = roofed_households(sim);
            self.roofless = Some((households - roofed, households));
        }
    }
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
    dealt: Dealt,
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
            dealt: people.dealt.clone(),
            field_hire_h: field.clone().map(|a| a.paid_h).sum(),
            field_paid_kg: field.map(|a| a.paid).sum(),
        }
    }
}

/// What the markets' and the workshops' books say of some months.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sums {
    /// Energy of the food sold at every market.
    food_kcal: f64,
    /// Hours hired at workshops.
    hired_h: f64,
    /// Of those, the hours of workshops' months whose wages were all food, and its energy.
    food_paid_h: f64,
    wages_kcal: f64,
}

/// Food sold and work hired at workshops since the row before, read from the months the markets
/// and the workshops' books keep.
struct Traded {
    sums: Sums,
    /// The month under way at the last reading, and what it held then.
    month: u32,
    held: Sums,
}

impl Traded {
    /// Begins at `sim`'s present, with nothing sold or paid.
    fn from(sim: &Sim) -> Traded {
        let month = month_of(sim.now());
        Traded {
            sums: Sums::default(),
            month,
            held: Self::since_month(sim, month),
        }
    }

    /// Adds what was sold and paid since the last reading.
    fn read_on(&mut self, sim: &Sim) {
        let (now, held) = (Self::since_month(sim, self.month), self.held);
        // A month under way that was paid in food alone and then in something else besides takes
        // its hours back: less than nothing is nothing.
        let more = |now: f64, held: f64| (now - held).max(0.0);
        self.sums.food_kcal += more(now.food_kcal, held.food_kcal);
        self.sums.hired_h += more(now.hired_h, held.hired_h);
        self.sums.food_paid_h += more(now.food_paid_h, held.food_paid_h);
        self.sums.wages_kcal += more(now.wages_kcal, held.wages_kcal);
        self.month = month_of(sim.now());
        self.held = Self::since_month(sim, self.month);
    }

    /// From the start of month `month` on. A workshop's month with wages in something besides food
    /// (its settlement's money, firewood) gives its hours but no pay, as the hours are not kept
    /// apart by what paid them.
    fn since_month(sim: &Sim, month: u32) -> Sums {
        let people = sim.people();
        let goods = &sim.rules().catalog.goods;
        let kcal = |g: u16| food_kcal(goods, usize::from(g));
        let sold = people.markets.iter().flat_map(|m| &m.history);
        let mut sums = Sums {
            food_kcal: sold
                .filter(|h| h.month >= month)
                .filter_map(|h| Some(f64::from(h.units) * kcal(h.good)?))
                .sum(),
            ..Sums::default()
        };
        for s in people.firms.iter().flat_map(|f| &f.books.months) {
            if s.month < month || s.hired_h <= 0.0 {
                continue;
            }
            let hours = f64::from(s.hired_h);
            sums.hired_h += hours;
            let paid: Option<f64> = s
                .lines
                .iter()
                .filter(|(k, _, _)| *k == BookKind::Wages)
                .map(|&(_, g, amount)| Some(f64::from(amount) * kcal(g)?))
                .sum();
            if let Some(paid) = paid.filter(|&p| p > 0.0) {
                sums.food_paid_h += hours;
                sums.wages_kcal += paid;
            }
        }
        sums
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

/// Ground under a crop today, hectares, each piece of ground counted once: of fields laid on the
/// very same rectangle, the one most sown.
fn sown_once(sim: &Sim) -> f64 {
    let crops = &sim.rules().catalog.crops;
    let mut most: BTreeMap<(i32, i32, i32, i32), f64> = BTreeMap::new();
    for f in &sim.land().fields {
        let ci = usize::from(f.crop);
        if let Some(crop) = crops.get(ci) {
            let ha = farm::sown_ha(std::iter::once(f), crop, ci);
            let r = f.rect;
            let held = most.entry((r.x, r.y, r.w, r.h)).or_default();
            *held = held.max(ha);
        }
    }
    most.values().sum()
}

/// Which of `fields`, in the order they were marked out, share ground with an earlier one.
fn on_anothers_ground(fields: &[Field]) -> Shared {
    // From west to east, so that each is held only against those begun before its east edge.
    let mut order: Vec<usize> = (0..fields.len()).collect();
    order.sort_by_key(|&i| fields[i].rect.x);
    let mut later = BTreeSet::new();
    for (n, &i) in order.iter().enumerate() {
        let r = &fields[i].rect;
        for &j in &order[n + 1..] {
            let other = &fields[j].rect;
            if other.x >= r.x + r.w {
                break;
            }
            if r.near(other, 0) {
                later.insert(i.max(j));
            }
        }
    }
    Shared {
        fields: later.len() as u32,
        ha: later.iter().map(|&i| fields[i].area_ha()).sum(),
    }
}

/// Those of `records` who died of hunger after `start`, on either side of the first threshing.
fn starved<'a>(
    records: impl Iterator<Item = &'a PersonRecord>,
    start: SimTime,
    threshed_at: Option<SimTime>,
) -> Starved {
    let mut s = Starved {
        threshed: threshed_at.is_some(),
        ..Starved::default()
    };
    for (at, cause) in records.filter_map(|r| r.died) {
        if cause != Cause::Starvation || at <= start {
            continue;
        }
        let date = at.date();
        let month = format!("{}-{:02}", date.year, date.month);
        *s.by_month.entry(month).or_default() += 1;
        if threshed_at.is_some_and(|t| at >= t) {
            s.after_threshing += 1;
        } else {
            s.before_threshing += 1;
        }
    }
    s
}

/// Claims wanted and dealt between the counts `before` and `now`, by kind.
fn claims(before: &Dealt, now: &Dealt) -> Vec<Claims> {
    let kinds = CLAIMS.iter().enumerate();
    kinds
        .map(|(k, &of)| Claims {
            of,
            parts: std::array::from_fn(|w| now.parts[k][w] - before.parts[k][w]),
            wanted: std::array::from_fn(|w| now.wanted[k][w] - before.wanted[k][w]),
            dealt: std::array::from_fn(|w| now.dealt[k][w] - before.dealt[k][w]),
            variance: std::array::from_fn(|w| now.variance[k][w] - before.variance[k][w]),
        })
        .collect()
}

/// What was not lived of the minutes `u` counted, by the part of the day, in hours.
fn parts_of_day(u: &Unlived) -> Vec<PartOfDay> {
    let by = |minutes: &[f64]| -> BTreeMap<&'static str, f64> {
        let all = Behavior::ALL.iter().zip(minutes);
        let some = all.filter(|&(_, m)| m.abs() > 1e-6);
        some.map(|(b, m)| (b.name(), m / 60.0)).collect()
    };
    let parts = DAY_PARTS.iter().enumerate();
    parts
        .map(|(p, &of)| PartOfDay {
            of,
            to_share_h: u.to_share[p] / 60.0,
            no_choice_h: u.no_choice[p] / 60.0,
            past_limit_h: by(&u.cut[p]),
            shared_out_h: by(&u.passed[p]),
            unlived_h: LOSSES
                .iter()
                .zip(&u.lost[p])
                .map(|(&how, minutes)| (how, by(minutes)))
                .filter(|(_, by)| !by.is_empty())
                .collect(),
            ended: FieldTask::ALL
                .iter()
                .enumerate()
                .filter(|&(t, _)| u.ended[p][t] > 0)
                .map(|(t, task)| {
                    let unused = PREPARING_EARLIER.iter().zip(&u.unused[p][t]);
                    let unused = unused.filter(|&(_, &m)| m > 1e-6);
                    let ended = Ended {
                        times: u.ended[p][t],
                        left_h: u.freed[p][t] / 60.0,
                        unused_h: unused.map(|(&how, m)| (how, m / 60.0)).collect(),
                    };
                    (task.name(), ended)
                })
                .collect(),
            preparing: PREPARING_ON
                .iter()
                .enumerate()
                .map(|(g, &on)| (on, (u.open[p][g], u.worthless[p][g])))
                .filter(|&(_, (open, _))| open > 0)
                .collect(),
        })
        .collect()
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
/// engines set at pits, every engine, dynamo, lift and telegraph instrument held, vehicles that go
/// by an engine, and lines, mains, wires and hookups that are whole.
fn installations(sim: &Sim) -> BTreeMap<String, u64> {
    let land = sim.land();
    let (goods, vehicles) = (&sim.rules().catalog.goods, &sim.rules().catalog.vehicles);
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
    for (v, d) in vehicles.iter().enumerate() {
        if d.engine.is_some() {
            let all = [&land.boats, &land.carts, &land.wagons];
            let made = all.into_iter().flat_map(|b| &b.list);
            let of_it = made.filter(|b| usize::from(b.vehicle) == v && b.made());
            add(&format!("{} made", d.name), of_it.count());
        }
    }
    // Track whole, laid to its full width on every stretch, as the wagons' rule has it.
    let whole = |w: &Way| w.segments.iter().all(|s| s.built_m + 1e-3 >= s.corridor_m);
    let tracks = land.ways.list.iter();
    let tracks = tracks.filter(|w| w.track.is_some() && whole(w));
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
        on_anothers_ground: on_anothers_ground(&sim.land().fields),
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
    days: &Days,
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
    // Time is kept in minutes. Hired field work is counted with all work for hire, so its hours are
    // read from what was paid for.
    let field_hire_h = now.field_hire_h - before.field_hire_h;
    farmed += field_hire_h * 60.0;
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
    let mcal = |flow: Flow| food_mcal(goods, &before.flows, &now.flows, flow);
    // What the fields gave is got as grain, and as seed what of it is set aside to sow.
    let grain: BTreeSet<usize> = catalog.crops.iter().map(|c| c.good).collect();
    let mut seed: BTreeSet<usize> = catalog.crops.iter().map(|c| c.seed_good).collect();
    seed.retain(|g| !grain.contains(g));
    let got = |of: &BTreeSet<usize>| {
        let kcal = |&g: &usize| Some(moved(Flow::Got, g) * food_kcal(goods, g)?);
        of.iter().filter_map(kcal).sum::<f64>() / 1e6
    };
    let (crop_mcal, seed_mcal, eaten_mcal) = (got(&grain), got(&seed), mcal(Flow::Eaten));
    let (dealt, dealt_before) = (&now.dealt, &before.dealt);
    let grain_kcal = catalog
        .crops
        .get(rules.people.farm.crop)
        .and_then(|c| food_kcal(goods, c.good));
    let per = |amount: f64, of: f64| (of > 1e-9).then(|| amount / of);
    let traded = &traded.sums;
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
        field_pay_kg_h: per(now.field_paid_kg - before.field_paid_kg, field_hire_h),
        workshop_hire_h: traded.hired_h,
        workshop_food_paid_h: traded.food_paid_h,
        workshop_pay_kg_h: grain_kcal.and_then(|k| per(traded.wages_kcal / k, traded.food_paid_h)),
        food_bought_mcal: traded.food_kcal / 1e6,
        food_eaten_mcal: eaten_mcal,
        food: Food {
            crop_mcal,
            seed_mcal,
            elsewhere_mcal: mcal(Flow::Got) - crop_mcal - seed_mcal,
            spoiled_mcal: mcal(Flow::Spoiled),
            eaten_kcal_head_day: per(eaten_mcal * 1e6, days.person_days),
        },
        claims: claims(dealt_before, dealt),
        fields_laid: dealt.laid - dealt_before.laid,
        lived_h: (dealt.lived - dealt_before.lived) / 60.0,
        to_share_h: (dealt.to_share - dealt_before.to_share) / 60.0,
        parts: parts_of_day(&dealt.unlived.since(&dealt_before.unlived)),
        sown_ha: days.sown_ha,
        sown_once_ha: days.sown_once_ha,
        window_closed: days.window_closed,
        starved: starved(
            sim.people().records.values(),
            sim.now().plus_minutes(-MINUTES_PER_YEAR),
            days.threshed_at,
        ),
        roofless: days.roofless,
        wall_s_per_year: days.wall_s / f64::from(years.max(1)),
    }
}

/// Who founded the world, as asked for; a loaded one does not say.
fn founders(h: &Header) -> String {
    let Some(groups) = h.groups else {
        return "a loaded world".to_owned();
    };
    let of = match h.band {
        Some(n) if n > 0 => format!(" of {n}"),
        _ => " of the content's size".to_owned(),
    };
    let known = if h.known == Some(true) {
        ", known to each other (--known)"
    } else {
        ""
    };
    format!("{}{of}{known}", counted(u64::from(groups), "group"))
}

/// The header in words.
pub fn header_words(h: &Header) -> String {
    let mut s = format!(
        "arc: {} seed {} on a {}-cell map, {}, start {}, regime {}, content {}, pace {}\nidentity \
         {}; {} years, a row every {}, lived {}; `-` is a figure the kernel keeps no count of",
        h.preset,
        h.seed,
        h.size,
        founders(h),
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
        "\nyear {} ({}): {} people in {}",
        r.year,
        r.date,
        r.people,
        counted(u64::from(r.settlements), "settlement")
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
                "warmth and cooking {}; making, engines and gas lamps {}",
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
            // The hours hired, and of those the hours the pay is told for.
            let pay = |kg: Option<f64>, told_h: f64, h: f64| match kg {
                _ if h <= 0.0 => "none hired".to_owned(),
                None => format!("- (of {h:.0} h hired, none paid in food alone)"),
                Some(kg) if h - told_h < 0.5 => format!("{kg:.2} over {h:.0} h"),
                Some(kg) => {
                    format!("{kg:.2} over the {told_h:.0} h paid in food alone, of {h:.0} h hired")
                }
            };
            format!(
                "field work {}; workshops {}",
                pay(x.field_pay_kg_h, x.field_hire_h, x.field_hire_h),
                pay(
                    x.workshop_pay_kg_h,
                    x.workshop_food_paid_h,
                    x.workshop_hire_h
                )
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
        "food, Mcal",
        or_dash(&|x| {
            let f = &x.food;
            let a_day = f.eaten_kcal_head_day;
            let a_day = a_day.map_or_else(|| "-".to_owned(), |k| format!("{k:.0}"));
            format!(
                "from the crop {:.1}, of it set aside as seed besides {:.1}, from elsewhere {:.1}, \
                 eaten {:.1} ({a_day} kcal a head a day), spoiled {:.1}",
                f.crop_mcal, f.seed_mcal, f.elsewhere_mcal, x.food_eaten_mcal, f.spoiled_mcal
            )
        }),
    );
    line(
        "claims laid in days lived by household",
        or_dash(&|x| claims_words(&x.claims, x.fields_laid)),
    );
    line(
        "minutes lived over minutes to share, by household",
        or_dash(&|x| {
            if x.to_share_h <= 0.0 {
                return "no day lived so".to_owned();
            }
            let share = percent(Some(x.lived_h / x.to_share_h));
            format!("{share} ({:.0} of {:.0} h)", x.lived_h, x.to_share_h)
        }),
    );
    line(
        "time past a once-a-day limit, by household",
        or_dash(&|x| parts_words(&x.parts, past_limit_words)),
    );
    line(
        "time wanted and not lived, by household",
        or_dash(&|x| parts_words(&x.parts, unlived_words)),
    );
    line(
        "field tasks finished before their time, by household",
        or_dash(&|x| parts_words(&x.parts, ended_words)),
    );
    line(
        "preparing open and scored at or below nought, by household",
        or_dash(&|x| parts_words(&x.parts, preparing_words)),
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
        "hectares sown, each piece of ground once",
        or_dash(&|x| format!("{:.2}", x.sown_once_ha)),
    );
    line(
        "fields on another field's ground",
        shared(&r.on_anothers_ground),
    );
    line(
        "as the sowing window closed",
        or_dash(&|x| x.window_closed.as_ref().map_or_else(none, closed_words)),
    );
    line(
        "ground broken and left unsown as the sowing window closed",
        or_dash(&|x| x.window_closed.as_ref().map_or_else(none, unsown_words)),
    );
    line(
        "deaths of hunger by month",
        or_dash(&|x| starved_words(&x.starved)),
    );
    line(
        "households without a roof on 1 November",
        or_dash(&|x| {
            let told = |(without, of): (usize, usize)| format!("{without} of {of}");
            x.roofless.map_or_else(none, told)
        }),
    );
    line(
        "wall seconds a simulated year",
        or_dash(&|x| format!("{:.1}", x.wall_s_per_year)),
    );
    s
}

fn none() -> String {
    "none".to_owned()
}

/// Claims dealt of those wanted, by kind and by how much of one was wanted, and fields laid.
fn claims_words(claims: &[Claims], laid: u32) -> String {
    let wanted = |c: &&Claims| c.parts.iter().any(|&n| n > 0);
    let mut words: Vec<String> = Vec::new();
    for c in claims.iter().filter(wanted) {
        let sizes = WISHES.iter().enumerate().filter(|&(w, _)| c.parts[w] > 0);
        let sizes = sizes.map(|(w, size)| {
            format!(
                "{size} {} of {:.2} wanted in {} parts of a day (variance {:.2})",
                c.dealt[w], c.wanted[w], c.parts[w], c.variance[w]
            )
        });
        words.push(format!("{}: {}", c.of, listed(sizes)));
    }
    if words.is_empty() {
        return none();
    }
    format!("{}; fields laid {laid}", words.join("; "))
}

/// `of` each part of the day that had hours to share, and of which it says something.
fn parts_words(parts: &[PartOfDay], of: fn(&PartOfDay) -> Option<String>) -> String {
    let told = parts.iter().filter(|p| p.to_share_h > 0.0);
    let told = told.filter_map(|p| Some(format!("{}: {}", p.of, of(p)?)));
    let words: Vec<String> = told.collect();
    if words.is_empty() {
        none()
    } else {
        words.join("; ")
    }
}

/// The sum of `by`; of nothing, nought and not less than nought, which a bare sum would say.
fn total(by: &BTreeMap<&'static str, f64>) -> f64 {
    0.0 + by.values().sum::<f64>()
}

/// Hours by what people did, to the tenth, their sum before them.
fn hours(by: &BTreeMap<&'static str, f64>) -> String {
    let told = by.iter().filter(|(_, h)| h.abs() >= 0.05);
    let told = listed(told.map(|(name, h)| format!("{name} {h:.1}")));
    format!("{:.1} h ({told})", total(by))
}

fn past_limit_words(p: &PartOfDay) -> Option<String> {
    Some(format!(
        "nobody's {} of {:.0} h to share; shared among the rest {}; nothing to choose {:.1} h",
        hours(&p.past_limit_h),
        p.to_share_h,
        hours(&p.shared_out_h),
        p.no_choice_h
    ))
}

fn unlived_words(p: &PartOfDay) -> Option<String> {
    let each = p.unlived_h.iter();
    let each: Vec<String> = each
        .map(|(how, by)| format!("{how} {}", hours(by)))
        .collect();
    (!each.is_empty()).then(|| each.join(", "))
}

fn ended_words(p: &PartOfDay) -> Option<String> {
    let each = p.ended.iter().map(|(task, e)| {
        let unused = e.unused_h.iter().map(|(how, h)| format!("{how} {h:.1}"));
        format!(
            "{task} {} times, {:.1} h left over, unused {:.1} h ({})",
            e.times,
            e.left_h,
            total(&e.unused_h),
            listed(unused)
        )
    });
    let each: Vec<String> = each.collect();
    (!each.is_empty()).then(|| each.join(", "))
}

fn preparing_words(p: &PartOfDay) -> Option<String> {
    let each = p.preparing.iter();
    let each: Vec<String> = each
        .map(|(on, (open, nought))| format!("{on} {nought} of {open}"))
        .collect();
    (!each.is_empty()).then(|| each.join(", "))
}

fn shared(s: &Shared) -> String {
    format!("{} ({:.2} ha)", s.fields, s.ha)
}

fn closed_words(c: &Closed) -> String {
    let head = |ha: f64| ha / (c.people as f64).max(1.0);
    format!(
        "{} people, {:.2} ha sown, {:.2} with each piece of ground once ({:.3} a head), {:.2} \
         prepared and lapsed ({:.3} a head), fields on another's ground {}",
        c.people,
        c.sown_ha,
        c.sown_once_ha,
        head(c.sown_once_ha),
        c.lapsed_ha,
        head(c.lapsed_ha),
        shared(&c.on_anothers_ground)
    )
}

fn unsown_words(c: &Closed) -> String {
    format!(
        "{:.2} ha ({:.3} a head)",
        c.unsown_ha,
        c.unsown_ha / (c.people as f64).max(1.0)
    )
}

fn starved_words(s: &Starved) -> String {
    let each = s.by_month.iter().map(|(month, n)| format!("{month} {n}"));
    let first = if s.threshed {
        "the year's first threshing"
    } else {
        "any threshing, as there was none"
    };
    format!(
        "{}; before {first} {}, after it {}",
        listed(each),
        s.before_threshing,
        s.after_threshing
    )
}

/// `n` of a thing, in words.
fn counted(n: u64, thing: &str) -> String {
    format!("{n} {thing}{}", if n == 1 { "" } else { "s" })
}

fn listed(parts: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = parts.collect();
    if all.is_empty() {
        none()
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

#[cfg(test)]
mod tests {
    use super::*;
    use civ_agents::firm::{Entry, Firm};
    use civ_agents::history::ChronicleEvent;
    use civ_agents::market::{Market, MonthOfTrade};
    use civ_land::boats::Boat;
    use civ_land::ways::{CART, Keeper, RAIL, Rank, Segment, Surface};
    use civ_land::{FieldSoil, Party, RectCm, gas, power, rail, wire};
    use civ_sim::NewWorld;
    use std::path::Path;

    /// One band's world as it is made, to set figures in: nothing is lived in it.
    fn world() -> Sim {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let request = NewWorld {
            name: "Arc".to_owned(),
            seed: 3,
            preset_id: content.default_preset().id.clone(),
            size_cells: 256,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        };
        Sim::create_for_tests(&request, &content, [0x5a; 16]).expect("creates")
    }

    fn pid(n: u64) -> PermanentId {
        PermanentId::from_raw(1_000_000 + n).expect("not zero")
    }

    fn good(sim: &Sim, id: &str) -> usize {
        let goods = &sim.rules().catalog.goods;
        let id = format!("core:good/{id}");
        goods.iter().position(|g| g.id == id).expect("the good")
    }

    /// `books` of a workshop at `at`: hours hired, and what they were paid.
    fn hire(sim: &mut Sim, firm: usize, at: SimTime, hours: f64, paid: &[(usize, f32)]) {
        let goods = sim.rules().catalog.goods.len();
        let firms = &mut sim.people_mut_for_tests().firms;
        while firms.len() <= firm {
            let n = firms.len() as u64;
            firms.push(Firm::new(pid(n), pid(50), pid(51), None, 0, goods, at));
        }
        let books = &mut firms[firm].books;
        books.worked(at, hours, true);
        books.worked(at, 100.0, false);
        for &(good, amount) in paid {
            let entry = Entry {
                at,
                kind: BookKind::Wages,
                good: good as u16,
                amount,
                other: None,
            };
            books.record(entry, 0.0, 10);
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-6 * b.abs().max(1.0)
    }

    /// A row a year after `before`, and its words.
    fn after(sim: &Sim, before: &Counts, traded: &Traded) -> (Since, String) {
        let now = Counts::of(sim);
        let days = Days {
            person_days: 10.0,
            wall_s: 9.0,
            sown_ha: 3.5,
            ..Days::default()
        };
        let since = since(sim, before, &now, traded, 2, &days);
        let words = row_words(&row(sim, 2, &now, Some(since.clone())));
        (since, words)
    }

    #[test]
    fn a_row_tells_each_count_the_world_keeps_and_only_what_came_since_the_row_before() {
        let mut sim = world();
        let [grain, wood, charcoal, tallow, hoe] =
            ["grain", "firewood", "charcoal", "tallow", "hoe"].map(|id| good(&sim, id));
        let count = |sim: &mut Sim, times: f64| {
            let pop = sim.people_mut_for_tests();
            let (_, x) = pop.households.iter_mut().next().expect("a household");
            for (flow, g, amount) in [
                (Flow::Made, hoe, 2.0),
                (Flow::Made, grain, 7.0),
                (Flow::Lost, hoe, 90.0),
                (Flow::Burned, wood, 1_000.0),
                (Flow::Used, wood, 300.0),
                (Flow::Used, charcoal, 50.0),
                (Flow::Used, tallow, 5.0),
                (Flow::Eaten, grain, 400.0),
                (Flow::Eaten, wood, 11.0),
                (Flow::Sown, grain, 13.0),
            ] {
                x.flows.add(flow, g, amount * times);
            }
            for (b, minutes) in [
                (Behavior::Farm, 6_000.0),
                (Behavior::Make, 3_000.0),
                (Behavior::Hire, 3_000.0),
                (Behavior::Sleep, 70_000.0),
                (Behavior::Eat, 7_000.0),
            ] {
                let i = Behavior::ALL.iter().position(|&x| x == b).expect("there");
                pop.time_use.work[i] += minutes * times;
            }
            for (kind, hours, paid) in [
                (WageKind::Reap, 6.0, 12.0),
                (WageKind::Sow, 4.0, 3.0),
                (WageKind::Workshop, 1_000.0, 9_999.0),
            ] {
                let a = &mut pop.margins.agreed[kind as usize];
                a.paid_h += hours * times;
                a.paid += paid * times;
            }
        };
        let tell = |sim: &mut Sim, kind: ChronicleKind, name: &str, number: i64| {
            let (seq, at) = (sim.chronicle_head() + 1, sim.now());
            sim.people_mut_for_tests().chronicle.push(ChronicleEvent {
                seq,
                at,
                kind,
                people: Vec::new(),
                settlement: None,
                place: None,
                number: number as f64,
                name: name.to_owned(),
                firm: None,
            });
        };
        // What came before the row before is not this row's.
        count(&mut sim, 5.0);
        tell(
            &mut sim,
            ChronicleKind::TechniqueFound,
            "Before",
            FOUND_FIRST_ANYWHERE,
        );
        let before = Counts::of(&sim);
        let traded = Traded::from(&sim);
        count(&mut sim, 1.0);
        tell(
            &mut sim,
            ChronicleKind::TechniqueFound,
            "Kilns",
            FOUND_FIRST_ANYWHERE,
        );
        tell(&mut sim, ChronicleKind::TechniqueFound, "Kilns", 1);
        tell(&mut sim, ChronicleKind::TechniqueFound, "Looms", 0);
        tell(&mut sim, ChronicleKind::TechniqueLost, "Boats", 0);
        let (s, words) = after(&sim, &before, &traded);

        let goods = &sim.rules().catalog.goods;
        let gj = |g: usize, kg: f64| kg * goods[g].fuel.expect("a fuel").mj_per_kg / 1000.0;
        let name = |g: usize| goods[g].name.to_lowercase();
        let is = |by: &BTreeMap<String, f64>, want: &[(usize, f64)]| {
            assert_eq!(by.len(), want.len(), "{by:?}");
            for &(g, x) in want {
                assert!(close(by[&name(g)], x), "{by:?}, not {x} of {}", name(g));
            }
        };
        is(&s.made, &[(hoe, 2.0)]);
        is(&s.energy.hearths_gj, &[(wood, gj(wood, 1_000.0))]);
        is(
            &s.energy.making_gj,
            &[(wood, gj(wood, 300.0)), (charcoal, gj(charcoal, 50.0))],
        );
        assert!(close(
            s.food_eaten_mcal,
            400.0 * goods[grain].kcal_per_kg / 1e6
        ));
        // A hundred hours of its own fields and ten for hire, of two hundred worked.
        assert!(close(s.farming_share.expect("worked"), 0.55), "{s:?}");
        assert!(close(s.field_hire_h, 10.0));
        assert!(close(s.field_pay_kg_h.expect("paid"), 1.5));
        assert_eq!(
            s.found,
            BTreeMap::from([("Kilns".to_owned(), 2), ("Looms".to_owned(), 1)])
        );
        assert_eq!(s.first_found, BTreeSet::from(["Kilns".to_owned()]));
        assert_eq!(s.lost, BTreeMap::from([("Boats".to_owned(), 1)]));
        assert_eq!((s.years, s.sown_ha, s.wall_s_per_year), (2, 3.5, 4.5));
        assert!(words.contains("farming, share of work hours: 55.0 %"));
        assert!(words.contains("found: Kilns (2, the first anywhere), Looms (1)"));
        assert!(words.contains("field work 1.50 over 10 h; workshops none hired"));
    }

    #[test]
    fn hours_hired_at_workshops_are_told_whatever_paid_them() {
        let mut sim = world();
        let [grain, bread, wood] = ["grain", "bread", "firewood"].map(|id| good(&sim, id));
        let goods = &sim.rules().catalog.goods;
        let as_grain = goods[bread].kcal_per_kg / goods[grain].kcal_per_kg;
        // The month under way when the row before was read had some of both already.
        let now = sim.now();
        let later = now.plus_minutes(40 * MINUTES_PER_DAY);
        hire(&mut sim, 0, now, 8.0, &[(grain, 80.0)]);
        hire(&mut sim, 1, now, 9.0, &[(wood, 90.0)]);
        let before = Counts::of(&sim);
        let mut traded = Traded::from(&sim);

        // Paid in something else alone: its hours are told, and its pay is not known.
        hire(&mut sim, 1, later, 30.0, &[(wood, 60.0)]);
        traded.read_on(&sim);
        let (s, words) = after(&sim, &before, &traded);
        assert!(close(s.workshop_hire_h, 30.0), "{s:?}");
        assert_eq!((s.workshop_food_paid_h, s.workshop_pay_kg_h), (0.0, None));
        assert!(
            words.contains("workshops - (of 30 h hired, none paid in food alone)"),
            "{words}"
        );

        // The next row: work paid in food, in the month under way and after, and a month of
        // another workshop paid in both.
        traded.sums = Sums::default();
        hire(&mut sim, 0, now, 2.0, &[(grain, 3.0)]);
        hire(&mut sim, 0, later, 8.0, &[(bread, 10.0)]);
        hire(&mut sim, 2, later, 60.0, &[(grain, 1.0), (wood, 1.0)]);
        traded.read_on(&sim);
        let (s, words) = after(&sim, &before, &traded);
        assert!(close(s.workshop_hire_h, 70.0), "{s:?}");
        assert!(close(s.workshop_food_paid_h, 10.0), "{s:?}");
        let pay = (3.0 + 10.0 * as_grain) / 10.0;
        assert!(close(s.workshop_pay_kg_h.expect("paid"), pay), "{s:?}");
        assert!(
            words.contains(&format!(
                "workshops {pay:.2} over the 10 h paid in food alone, of 70 h hired"
            )),
            "{words}"
        );
    }

    #[test]
    fn food_sold_is_told_from_the_markets_months_and_nothing_else_is_food() {
        let mut sim = world();
        let [grain, wood] = ["grain", "firewood"].map(|id| good(&sim, id));
        let goods = sim.rules().catalog.goods.len();
        let month = month_of(sim.now());
        let sold = |sim: &mut Sim, month: u32, good: usize, units: f32| {
            let markets = &mut sim.people_mut_for_tests().markets;
            markets.push(Market::new(pid(1), goods, 0));
            markets
                .last_mut()
                .expect("pushed")
                .history
                .push(MonthOfTrade {
                    month,
                    good: good as u16,
                    trades: 1,
                    units,
                    paid_h: 77.0,
                });
        };
        sold(&mut sim, month, grain, 40.0);
        let before = Counts::of(&sim);
        let mut traded = Traded::from(&sim);
        sold(&mut sim, month.saturating_sub(1), grain, 1_000.0);
        sold(&mut sim, month, grain, 5.0);
        sold(&mut sim, month + 1, grain, 20.0);
        sold(&mut sim, month + 1, wood, 300.0);
        traded.read_on(&sim);
        let (s, _) = after(&sim, &before, &traded);
        let kcal = sim.rules().catalog.goods[grain].kcal_per_kg;
        assert!(close(s.food_bought_mcal, 25.0 * kcal / 1e6), "{s:?}");
    }

    #[test]
    fn food_is_told_by_where_it_came_from_and_a_head() {
        let mut sim = world();
        let [grain, seed, wood] = ["grain", "seed_grain", "firewood"].map(|id| good(&sim, id));
        let goods = &sim.rules().catalog.goods;
        let wild = (0..goods.len())
            .find(|&g| g != grain && g != seed && food_kcal(goods, g).is_some())
            .expect("food that is no crop's");
        let kcal = |g: usize| goods[g].kcal_per_kg;
        let want = Food {
            crop_mcal: 30.0 * kcal(grain) / 1e6,
            seed_mcal: 10.0 * kcal(seed) / 1e6,
            elsewhere_mcal: 6.0 * kcal(wild) / 1e6,
            spoiled_mcal: 4.0 * kcal(grain) / 1e6,
            eaten_kcal_head_day: Some(20.0 * kcal(grain) / 10.0),
        };
        let got = |sim: &mut Sim| {
            let pop = sim.people_mut_for_tests();
            let (_, x) = pop.households.iter_mut().next().expect("a household");
            for (flow, g, kg) in [
                (Flow::Got, grain, 30.0),
                (Flow::Got, seed, 10.0),
                (Flow::Got, wild, 6.0),
                (Flow::Got, wood, 900.0),
                (Flow::Eaten, grain, 20.0),
                (Flow::Spoiled, grain, 4.0),
            ] {
                x.flows.add(flow, g, kg);
            }
        };
        // The row before had as much: it is not this one's.
        got(&mut sim);
        let before = Counts::of(&sim);
        let traded = Traded::from(&sim);
        got(&mut sim);
        let (s, words) = after(&sim, &before, &traded);
        let f = s.food;
        for (says, is) in [
            (f.crop_mcal, want.crop_mcal),
            (f.seed_mcal, want.seed_mcal),
            (f.elsewhere_mcal, want.elsewhere_mcal),
            (f.spoiled_mcal, want.spoiled_mcal),
        ] {
            assert!((says - is).abs() < 1e-9, "{f:?}, not {want:?}");
        }
        let (says, is) = (f.eaten_kcal_head_day, want.eaten_kcal_head_day);
        assert!(close(says.expect("days"), is.expect("days")), "{f:?}");
        assert!(words.contains("kcal a head a day), spoiled "), "{words}");
    }

    #[test]
    fn claims_dealt_are_told_beside_those_wanted_by_the_size_of_the_wish() {
        let mut sim = world();
        let count = |sim: &mut Sim, times: u32| {
            let d = &mut sim.people_mut_for_tests().dealt;
            d.parts[0][0] += 8 * times;
            d.wanted[0][0] += 2.0 * f64::from(times);
            d.variance[0][0] += 1.5 * f64::from(times);
            d.parts[0][3] += times;
            d.wanted[0][3] += f64::from(times);
            d.dealt[0][3] += times;
            d.laid += times;
            d.to_share += 6_000.0 * f64::from(times);
            d.lived += 5_700.0 * f64::from(times);
        };
        count(&mut sim, 3);
        let before = Counts::of(&sim);
        let traded = Traded::from(&sim);
        let (s, words) = after(&sim, &before, &traded);
        assert_eq!((s.fields_laid, s.to_share_h), (0, 0.0));
        assert!(words.contains("claims laid in days lived by household: none"));
        assert!(words.contains("by household: no day lived so"), "{words}");
        count(&mut sim, 1);
        let (s, words) = after(&sim, &before, &traded);
        assert_eq!(s.claims[0].of, "new ground");
        assert_eq!(s.claims[0].parts, [8, 0, 0, 1]);
        assert_eq!(s.claims[0].wanted, [2.0, 0.0, 0.0, 1.0]);
        assert_eq!(s.claims[0].dealt, [0, 0, 0, 1]);
        assert_eq!(s.claims[1].parts, [0; WISHES.len()]);
        assert!(
            words.contains(
                "new ground: under a third 0 of 2.00 wanted in 8 parts of a day (variance 1.50), \
                 a whole one 1 of 1.00 wanted in 1 parts of a day (variance 0.00); fields laid 1"
            ),
            "{words}"
        );
        assert!(words.contains("95.0 % (95 of 100 h)"), "{words}");
    }

    #[test]
    fn hours_not_lived_are_told_by_the_part_of_the_day_and_by_what_took_them() {
        let mut sim = world();
        let place = |b: Behavior| Behavior::ALL.iter().position(|&x| x == b).expect("there");
        let (farm, trying) = (place(Behavior::Farm), place(Behavior::Try));
        let reap = 3;
        assert_eq!(FieldTask::ALL[reap], FieldTask::Reap);
        let count = |sim: &mut Sim, times: u32| {
            let u = &mut sim.people_mut_for_tests().dealt.unlived;
            let hours = |h: f64| h * 60.0 * f64::from(times);
            u.to_share[1] += hours(200.0);
            u.cut[1][trying] += hours(12.0);
            u.passed[1][farm] += hours(3.0);
            u.lost[1][0][farm] += hours(4.0);
            u.lost[1][5][farm] += hours(2.5);
            u.ended[1][reap] += 2 * times;
            u.freed[1][reap] += hours(2.5);
            u.unused[1][reap][2] += hours(1.5);
            u.open[1][0] += 10 * times;
            u.worthless[1][0] += times;
        };
        count(&mut sim, 3);
        let before = Counts::of(&sim);
        let traded = Traded::from(&sim);
        let (_, words) = after(&sim, &before, &traded);
        assert!(words.contains("time past a once-a-day limit, by household: none"));
        assert!(words.contains("time wanted and not lived, by household: none"));
        count(&mut sim, 1);
        let (s, words) = after(&sim, &before, &traded);
        assert_eq!(s.parts.len(), DAY_PARTS.len());
        assert_eq!(
            s.parts[0].to_share_h, 0.0,
            "nothing was lived in the morning"
        );
        let noon = &s.parts[1];
        assert!(close(noon.past_limit_h["try"], 12.0), "{noon:?}");
        assert!(close(noon.ended["reap"].left_h, 2.5), "{noon:?}");
        for told in [
            "limit, by household: afternoon: nobody's 12.0 h (try 12.0) of 200 h to share; shared \
             among the rest 3.0 h (farm 3.0); nothing to choose 0.0 h",
            "not lived, by household: afternoon: fractions dropped 4.0 h (farm 4.0), tasks finished \
             2.5 h (farm 2.5)",
            "time, by household: afternoon: reap 2 times, 2.5 h left over, unused 1.5 h (preparing \
             earlier, ground left to prepare 1.5)",
            "nought, by household: afternoon: ground held 1 of 10",
        ] {
            assert!(words.contains(told), "{told}\nin {words}");
        }
        // What the rows are read by is JSON too.
        assert!(
            serde_json::to_string(&s)
                .expect("told")
                .contains("\"past_limit_h\"")
        );
    }

    /// A quarter of a hectare in `stage`, its north-west corner at `(x, y)` metres.
    fn field(sim: &Sim, n: u64, (x, y): (i32, i32), stage: FieldStage) -> Field {
        Field {
            id: pid(n),
            household: pid(50),
            holder: Party::Household(pid(50)),
            lease: None,
            rect: RectCm {
                x: x * 100,
                y: y * 100,
                w: 5_000,
                h: 5_000,
            },
            crop: sim.rules().people.farm.crop as u16,
            stage,
            stage_since: sim.now(),
            work_h: 0.0,
            tended_h: 0.0,
            ground: 1.0,
            clear_h_per_ha: 0.0,
            broken: true,
            sown_day: 0,
            sown_share: 1.0,
            sheaves_kg: 0.0,
            home_kg: 0.0,
            harvests: 0,
            water_mm: 0.0,
            need_mm: 0.0,
            got_mm: 0.0,
            soil: FieldSoil::default(),
            last_flood_depth_cm: 0,
            submerged_days: 0,
            reserved: None,
            left_by: None,
        }
    }

    #[test]
    fn ground_that_lapsed_or_was_marked_out_twice_is_told_as_the_sowing_window_closes() {
        let mut sim = world();
        let (rules, first) = (sim.rules(), sim.now().day_index());
        let last = i64::from(rules.catalog.crops[rules.people.farm.crop].sow_until_day);
        assert!(first < last, "the window is still to close");
        let midnight = |day: i64| SimTime::from_minutes(day * MINUTES_PER_DAY);
        let (sown, ready, fallow) = (FieldStage::Sown, FieldStage::Prepared, FieldStage::Fallow);
        let laid = [
            ((0, 0), sown),
            // On the very same ground as the first.
            ((0, 0), sown),
            ((100, 0), ready),
            ((200, 0), ready),
            // Over a corner of the third, and one that only touches the fourth's edge.
            ((125, 25), fallow),
            ((250, 0), fallow),
        ];
        let laid = laid.into_iter().enumerate();
        let fields: Vec<Field> = laid
            .map(|(n, (at, stage))| field(&sim, 100 + n as u64, at, stage))
            .collect();
        sim.land_mut_for_tests().fields = fields;
        let mut days = Days::default();
        days.read(&sim, midnight(last - 1));
        days.read(&sim, midnight(last));
        assert_eq!(days.window_closed, None, "not closed yet");
        // The third's season is lost; half the fourth was sown, and is kept.
        let fields = &mut sim.land_mut_for_tests().fields;
        fields[2].stage = fallow;
        (fields[3].stage, fields[3].sown_share) = (sown, 0.5);
        days.read(&sim, midnight(last + 1));
        let want = Closed {
            people: sim.people().living(),
            sown_ha: 0.625,
            sown_once_ha: 0.375,
            lapsed_ha: 0.25,
            // The last two, broken and never prepared.
            unsown_ha: 0.5,
            on_anothers_ground: Shared { fields: 2, ha: 0.5 },
        };
        assert_eq!(days.window_closed, Some(want));
        days.read(&sim, midnight(last + 2));
        assert_eq!(days.window_closed, Some(want), "told as it closed");
        assert_eq!((days.sown_ha, days.sown_once_ha), (0.625, 0.375));
        let words = closed_words(&want);
        assert!(words.contains(" 0.25 prepared and lapsed ("), "{words}");
        assert!(words.ends_with("fields on another's ground 2 (0.50 ha)"));
        assert!(unsown_words(&want).starts_with("0.50 ha ("));
        days.new_year();
        assert_eq!((days.window_closed, days.sown_ha), (None, 0.0));
    }

    #[test]
    fn ground_only_marked_out_is_not_told_as_broken_and_left_unsown() {
        let mut sim = world();
        let rules = sim.rules();
        let last = i64::from(rules.catalog.crops[rules.people.farm.crop].sow_until_day);
        let mut begun = field(&sim, 100, (0, 0), FieldStage::Fallow);
        begun.broken = false;
        let held = field(&sim, 101, (100, 0), FieldStage::Fallow);
        sim.land_mut_for_tests().fields = vec![begun, held];
        let mut days = Days::default();
        for day in [last, last + 1] {
            days.read(&sim, SimTime::from_minutes(day * MINUTES_PER_DAY));
        }
        let closed = days.window_closed.expect("the window closed");
        assert_eq!((closed.unsown_ha, closed.lapsed_ha), (0.25, 0.0));
    }

    /// Those who died of hunger in the year are told by the month and by the side of its first
    /// threshing; another cause, or a year before, is not told.
    #[test]
    fn deaths_of_hunger_are_told_by_month_and_by_the_first_threshing() {
        let mut sim = world();
        let on = |year, month, day| SimTime::from_date(year, month, day, 0, 0).expect("a date");
        let mut days = Days::default();
        days.read(&sim, on(2, 7, 1));
        days.read(&sim, on(2, 7, 2));
        assert_eq!(days.threshed_at, None);
        let thresh = FieldTask::ALL.iter().position(|&t| t == FieldTask::Thresh);
        sim.people_mut_for_tests().margins.field_h[thresh.expect("a task")] = 1.0;
        for day in 3..5 {
            days.read(&sim, on(2, 7, day));
        }
        assert_eq!(days.threshed_at, Some(on(2, 7, 3)), "the first of the year");
        let died = [
            (on(2, 2, 28), Cause::Starvation),
            (on(2, 4, 9), Cause::Starvation),
            (on(2, 4, 20), Cause::Starvation),
            (on(2, 5, 1), Cause::Disease),
            (on(2, 7, 2), Cause::Starvation),
            (on(2, 10, 5), Cause::Starvation),
        ];
        let records = &mut sim.people_mut_for_tests().records;
        assert!(records.len() >= died.len());
        for (r, death) in records.values_mut().zip(died) {
            r.died = Some(death);
        }
        let told = starved(sim.people().records.values(), on(2, 3, 1), days.threshed_at);
        let by_month = [("2-04", 2), ("2-07", 1), ("2-10", 1)];
        assert_eq!(
            told,
            Starved {
                by_month: by_month.map(|(m, n)| (m.to_owned(), n)).into(),
                before_threshing: 3,
                after_threshing: 1,
                threshed: true,
            }
        );
        assert_eq!(
            starved_words(&told),
            "2-04 2, 2-07 1, 2-10 1; before the year's first threshing 3, after it 1"
        );
        days.new_year();
        assert_eq!(days.threshed_at, None);
        days.read(&sim, on(3, 3, 2));
        assert_eq!(days.threshed_at, None, "nothing threshed since");
    }

    #[test]
    fn households_without_a_roof_are_counted_on_the_first_of_november() {
        let mut sim = world();
        let november = SimTime::from_date(1, 11, 1, 0, 0).expect("a date");
        let mut days = Days::default();
        days.read(&sim, november.plus_minutes(-MINUTES_PER_DAY));
        assert_eq!(days.roofless, None);
        days.read(&sim, november);
        let homes = sim.people().households.iter();
        let homes = homes.filter(|(_, x)| !x.members.is_empty()).count();
        assert!(homes > 1);
        assert_eq!(days.roofless, Some((homes, homes)), "nobody has built yet");
        // One home, begun and then with its roof on.
        let household = sim.people().households.iter().next().expect("one").1.id;
        let home = sim
            .with_ctx_for_tests(|people, ctx| people.begin_home_for_tests(ctx, household))
            .expect("a first home begun");
        days.read(&sim, november);
        assert_eq!(days.roofless, Some((homes, homes)), "no roof yet");
        let homes_begun = &mut sim.land_mut_for_tests().buildings;
        let begun = homes_begun.iter_mut().find(|b| b.id == home);
        // Past every stage.
        begun.expect("it").stage = u8::MAX;
        days.read(&sim, november);
        assert_eq!(days.roofless, Some((homes - 1, homes)));
    }

    #[test]
    fn machines_and_lines_are_told_once_whole_and_vehicles_by_their_engine() {
        let mut sim = world();
        assert!(installations(&sim).is_empty(), "{:?}", installations(&sim));
        let engine = good(&sim, "atmospheric_engine");
        let catalog = &sim.rules().catalog;
        let engine_name = catalog.goods[engine].name.to_lowercase();
        let vehicle = |id: &str| {
            let id = format!("core:vehicle/{id}");
            let v = catalog.vehicles.iter().position(|v| v.id == id);
            v.expect("the vehicle") as u16
        };
        let [locomotive, road_engine] = ["locomotive", "road_engine"].map(vehicle);
        let pushed = catalog.vehicles.iter().position(|v| v.engine.is_none());
        let pushed = pushed.expect("one without an engine") as u16;
        let named = |v: u16| {
            let name = catalog.vehicles[usize::from(v)].name.to_lowercase();
            format!("{name} made")
        };
        let mut want = BTreeMap::from([
            (format!("{engine_name} held"), 2),
            ("engines set at pits".to_owned(), 1),
            ("water wheels at work".to_owned(), 1),
            (named(locomotive), 1),
            (named(road_engine), 2),
        ]);
        let pop = sim.people_mut_for_tests();
        let goods = pop.markets.first().map_or(0, |m| m.paid_h.len());
        let (_, x) = pop.households.iter_mut().next().expect("a household");
        x.stores
            .resize(x.stores.len().max(goods).max(engine + 1), 0.0);
        x.stores[engine] = 2.0;
        let made = |vehicle: u16, work_h: f32| Boat {
            id: pid(u64::from(vehicle)),
            vehicle,
            owner: pid(50),
            at: 0,
            made: 0,
            wear: 0.0,
            labour_h: 10.0,
            work_h,
            saves_h_year: 0.0,
            crew: (0, 0),
        };
        let land = sim.land_mut_for_tests();
        land.wagons.list = vec![made(locomotive, 10.0), made(locomotive, 4.0)];
        land.carts.list = vec![
            made(road_engine, 10.0),
            made(road_engine, 10.0),
            made(pushed, 10.0),
        ];
        land.engines.push(power::Engine {
            id: pid(1),
            pit: pid(2),
            owner: pid(50),
            rated_kw: 4.0,
            efficiency: 0.01,
        });
        land.installations.push(power::Installation {
            id: pid(3),
            reach: 0,
            at: [0.0, 0.0],
            head_m: 2.0,
            race_m3s: 0.1,
            efficiency: 0.3,
            rated_kw: 2.0,
            owner: pid(50),
            building: None,
        });
        // Of each line three: one whole, one part laid, one whole but broken (rail breaks not).
        let laid = [(10.0, false), (4.0, false), (10.0, true)];
        for (n, (m, broken)) in laid.into_iter().enumerate() {
            let id = pid(100 + n as u64);
            land.gas.mains.push(gas::Main {
                id,
                works: pid(4),
                cells: vec![0, 1],
                capacity_kg_h: 1.0,
                broken,
                length_m: 10.0,
                laid_m: m as f32,
                worth_h: 0.0,
            });
            let mut connection = gas::Connection::new(pid(5), pid(50), id, 1);
            connection.cut_off = broken;
            land.gas.connections.push(connection);
            land.wires.lines.push(wire::Line {
                id,
                station: pid(6),
                parent: None,
                cells: vec![0, 1],
                rating_kw: 1.0,
                length_m: 10.0,
                laid_m: m,
                broken,
                worth_h: 0.0,
            });
            land.wires.hookups.push(wire::Hookup {
                building: pid(5),
                household: pid(50),
                line: id,
                ask_kw: 0.1,
                cut_off: broken,
                lit_until: -1,
                cause: wire::Cause::Served,
                asked: 0,
                served: 0,
            });
            land.wires.telegraphs.push(wire::Telegraph {
                id,
                a: pid(50),
                b: pid(52),
                cells: vec![0, 1],
                length_m: 10.0,
                laid_m: m,
                broken,
                worth_h: 0.0,
            });
            land.ways.list.push(Way {
                id,
                begun: 0,
                segments: vec![Segment {
                    cells: vec![0, 1],
                    corridor_m: 10.0,
                    built_m: m as f32,
                    usable_m: m as f32,
                    surface: Surface::Track,
                    keeper: Keeper::Household(pid(50)),
                    kept: 0,
                }],
                modes: if broken { CART } else { RAIL },
                trips: 0.0,
                trips_day: 0,
                rank: Rank::Lane,
                track: (!broken).then(|| rail::Track {
                    gauge_m: 1.0,
                    bed: vec![0.0, 0.0],
                    cut_m3: 0.0,
                    fill_m3: 0.0,
                    good_kg: 1.0,
                    labour_h: 1.0,
                }),
            });
        }
        for (name, n) in [
            ("rail lines", 1),
            ("gas mains", 1),
            ("homes on gas", 2),
            ("lines of current", 1),
            ("homes on current", 2),
            ("telegraph wires", 1),
        ] {
            want.insert(name.to_owned(), n);
        }
        assert_eq!(installations(&sim), want);
    }
}
