//! Two readings of default worlds, taken before anything is built on them: how families without a
//! sown field are fed (B09), and how far the harvest is carried home (B23). It only reads.
//!
//! Every world is lived by household, as a skip lives it. With `--cut-year` each is lived twice,
//! once as it is and once with that year's standing crop cut to `--cut-to` of itself the day
//! before the first of it can be ripe, and every family then living is followed in both for two
//! years. Until that day the second is lived with nobody reading it, and the saves of the two are
//! compared there: the same, or the reading changed the world.
//!
//! ```sh
//! cargo run --release -p civ-sim --example fed_and_carried -- \
//!     --seeds 1,2,3,4,5 --years 20 --cut-year 4 --minutes 200
//! ```
//!
//! Founders know no wheel. `--teach core:technique/wheel_and_axle` has the first member of every
//! founding household know it from the first day, to read what a cart does for the harvest (B23a).
//!
//! It ends with its checks, and fails if the world read is not the world unread or if goods moved
//! that it did not hear of. A world out of time says NOT FINISHED and is read as far as it came.
//!
//! What it does not see: nothing here is lived by the minute; a day lived by household makes no
//! trip to another settlement to buy, to carry or to mill; and what a household had and did on
//! the day it ended is lost with it.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use civ_agents::history::Cause;
use civ_agents::ledger::{self, Channel, Heard, Margins, Transfers};
use civ_agents::market::{Offer, month_of};
use civ_agents::params::{GoodUse, VehicleDef, VehicleMode};
use civ_agents::person::{Flow, Flows, Household, stock_kcal};
use civ_agents::population::{cell_of, home_hearth};
use civ_content::ContentRegistry;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{PermanentId, SimTime};
use civ_land::carting::Wheels;
use civ_land::ways::{Segment, Surface};
use civ_land::{Field, FieldStage};
use civ_sim::{NewWorld, Sim, persist};
use civ_world::nav::TravelField;
use commons_persist::{SaveDir, SaveKind, SectionTag, SnapshotReader};

const IDENTITY: [u8; 16] = [7; 16];
/// Months the families of a failed harvest are followed for.
const FOLLOW_MONTHS: usize = 24;
/// A family with less food than this many days' is counted as short.
const SHORT_DAYS: f64 = 30.0;
/// A harvest a head under this share of its world's middle one is called a failed one.
const LOW_SHARE: f64 = 0.6;
/// The mean walk to a field, minutes, at which carts for the harvest go ahead (fixed before the
/// reading was taken), and how near to it is too near to call.
const GO_MIN: f64 = 5.0;
const NEAR_MIN: f64 = 0.5;
/// Upper ends of the bands of walks, minutes; the last band is all beyond.
const WALKS: [f64; 9] = [1.0, 2.0, 3.0, 5.0, 7.5, 10.0, 15.0, 20.0, 30.0];
const BANDS: usize = WALKS.len() + 1;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const NONE: &str = "NOT MEASURED";

type Id = PermanentId;
type Point = (f32, f32);
type Digests = Vec<(SectionTag, u32, u64)>;

struct Asked {
    seeds: Vec<u64>,
    years: i64,
    size: u32,
    band: u32,
    minutes: f64,
    threads: usize,
    /// The year whose crop is cut in the second life of each world; 0 for none.
    cut_year: i64,
    cut_to: f64,
    /// Techniques one of each founding household knows from the first day.
    teach: Vec<String>,
}

/// What land a family had when the sowing window last closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Sown,
    Unsown,
    Lets,
    Landless,
    New,
    Unread,
}

const CLASSES: [&str; 6] = [
    "with a field sown",
    "works land, none sown",
    "holds land, works none",
    "no land at all",
    "begun since the sowing",
    "before the first reading",
];
const HEADS: [&str; 6] = [
    "sown",
    "none sown",
    "lets it all",
    "no land",
    "begun since",
    "before",
];
/// Who sells and buys: a family of each class, and then these.
const KINDS: usize = CLASSES.len() + 3;
const WORKSHOP: usize = CLASSES.len();
const STORE: usize = WORKSHOP + 1;
const ELSE: usize = STORE + 1;

fn kind_name(kind: usize) -> &'static str {
    match kind {
        WORKSHOP => "a workshop",
        STORE => "a common store",
        ELSE => "a load on the road, or other",
        c => CLASSES[c],
    }
}

/// The ways food changes hands, as they are printed.
const GROUPS: [(&str, &[Channel]); 10] = [
    ("trade", &[Channel::Barter, Channel::Sale]),
    ("wages", &[Channel::Wage]),
    ("a workshop of their own", &[Channel::Owner]),
    ("rent of a field", &[Channel::Rent]),
    ("gifts", &[Channel::Gift]),
    ("a kill shared out", &[Channel::Share]),
    ("loans made", &[Channel::Lent]),
    ("loans repaid", &[Channel::Repaid]),
    ("the common store", &[Channel::Levy, Channel::Relief]),
    (
        "a household set up or ended",
        &[Channel::Allocation, Channel::Inherit],
    ),
];
const TRADE: usize = 0;
const GIFTS: usize = 4;
const LOANS: usize = 6;
const COMMON: usize = 8;
const WAYS: usize = GROUPS.len() + 1;

fn way(channel: Channel) -> usize {
    GROUPS
        .iter()
        .position(|(_, channels)| channels.contains(&channel))
        .unwrap_or(GROUPS.len())
}

fn way_name(way: usize) -> &'static str {
    GROUPS.get(way).map_or("any other way", |(name, _)| name)
}

fn add_all(to: &mut [f64], more: &[f64]) {
    for (a, b) in to.iter_mut().zip(more) {
        *a += b;
    }
}

/// Where the food of a class of families came from and went, kcal.
#[derive(Clone, Default)]
struct Fed {
    family_days: f64,
    person_days: f64,
    field: f64,
    wild: f64,
    brought: f64,
    came: [f64; WAYS],
    went: [f64; WAYS],
    made: f64,
    eaten: f64,
    spoiled: f64,
    gone: f64,
    /// What the stores grew by.
    held: f64,
    /// Months' ends read, those with too little food, and the days' food held at them.
    months: u32,
    short: u32,
    food_days: f64,
    hunger: u32,
    died: u32,
    left: u32,
}

impl Fed {
    fn add(&mut self, o: &Fed) {
        self.family_days += o.family_days;
        self.person_days += o.person_days;
        self.field += o.field;
        self.wild += o.wild;
        self.brought += o.brought;
        add_all(&mut self.came, &o.came);
        add_all(&mut self.went, &o.went);
        self.made += o.made;
        self.eaten += o.eaten;
        self.spoiled += o.spoiled;
        self.gone += o.gone;
        self.held += o.held;
        self.months += o.months;
        self.short += o.short;
        self.food_days += o.food_days;
        self.hunger += o.hunger;
        self.died += o.died;
        self.left += o.left;
    }

    /// What came in less what went out and what the stores grew by: nothing, if all is counted.
    fn unexplained(&self) -> f64 {
        let came: f64 = self.came.iter().sum();
        let went: f64 = self.went.iter().sum();
        let out = went + self.eaten + self.spoiled + self.gone;
        self.field + self.wild + self.brought + came + self.made - out - self.held
    }
}

/// A household as a day ended.
struct Home {
    flows: Flows,
    food_kcal: f64,
    members: Vec<Id>,
    settlement: Option<Id>,
    at: Point,
}

/// A field as a day ended: the crops it has given, and itself while sheaves lie at it.
struct Lying {
    harvests: u16,
    with_sheaves: Option<Field>,
}

#[derive(Clone, Default)]
struct Year {
    year: i64,
    days: u32,
    /// Lived to its end.
    ended: bool,
    people: usize,
    families: usize,
    /// Families of the first four classes as the sowing window closed; none if the year never
    /// came to it.
    classes: Option<[u32; 4]>,
    sown_ha: f64,
    /// Grain reaped, kilograms, with what was dropped at reaping.
    reaped_kg: f64,
    person_days: f64,
    grain_sold_kg: f64,
    came: [f64; WAYS],
    hunger: u32,
    died: u32,
    left: u32,
}

impl Year {
    /// Grain reaped for each of its people, kilograms.
    fn harvest_a_head(&self) -> Option<f64> {
        per(self.reaped_kg * f64::from(self.days), self.person_days)
    }
}

/// What was on offer at a settlement as a month ended.
struct Offered {
    month: usize,
    /// Families the grain, and all the food, would feed for a month.
    grain: f64,
    food: f64,
    sellers: usize,
    families: usize,
    fieldless: usize,
}

/// The harvest carried home, kilograms of grain.
#[derive(Clone, Default)]
struct Carried {
    by_walk: [f64; BANDS],
    sheaves_by_walk: [f64; BANDS],
    kg: f64,
    kg_min: f64,
    hours: f64,
    /// Carried from fields no walk was found to.
    no_walk_kg: f64,
    /// What the world itself counted: carried, the hours it took, and lost in sheaves.
    counted_kg: f64,
    counted_h: f64,
    lost_kg: f64,
    /// Of that, what a cart at the door helped home and the hours it spared; the made carts there
    /// were at the end, and the ways then laid across a slope, or being laid.
    carted_kg: f64,
    spared_h: f64,
    carts: usize,
    eased: usize,
}

impl Carried {
    fn add(&mut self, o: &Carried) {
        add_all(&mut self.by_walk, &o.by_walk);
        add_all(&mut self.sheaves_by_walk, &o.sheaves_by_walk);
        self.kg += o.kg;
        self.kg_min += o.kg_min;
        self.hours += o.hours;
        self.no_walk_kg += o.no_walk_kg;
        self.counted_kg += o.counted_kg;
        self.counted_h += o.counted_h;
        self.lost_kg += o.lost_kg;
        self.carted_kg += o.carted_kg;
        self.spared_h += o.spared_h;
        self.carts += o.carts;
        self.eased += o.eased;
    }
}

/// The fields under a crop as each harvest began, and what a handcart could do at them.
#[derive(Clone, Default)]
struct Reach {
    harvests: u32,
    fields: u32,
    ha: f64,
    ownerless: u32,
    by_walk_ha: [f64; BANDS],
    walked_ha: f64,
    walk_ha_min: f64,
    door_ha: f64,
    door_ha_min: f64,
    /// Fields asked of a handcart: none if the content has none.
    asked: u32,
    /// Empty out and loaded home, today's rule; and loaded both ways.
    rule: u32,
    rule_ha: f64,
    loaded: u32,
    loaded_ha: f64,
    no_door: u32,
    no_edge: u32,
    no_way: u32,
    empty_only: u32,
    /// There and back by cart and on foot from the door, over the fields the rule reaches.
    cart_ha_min: f64,
    foot_ha_min: f64,
    both_ha: f64,
}

impl Reach {
    fn add(&mut self, o: &Reach) {
        self.harvests += o.harvests;
        self.fields += o.fields;
        self.ha += o.ha;
        self.ownerless += o.ownerless;
        add_all(&mut self.by_walk_ha, &o.by_walk_ha);
        self.walked_ha += o.walked_ha;
        self.walk_ha_min += o.walk_ha_min;
        self.door_ha += o.door_ha;
        self.door_ha_min += o.door_ha_min;
        self.asked += o.asked;
        self.rule += o.rule;
        self.rule_ha += o.rule_ha;
        self.loaded += o.loaded;
        self.loaded_ha += o.loaded_ha;
        self.no_door += o.no_door;
        self.no_edge += o.no_edge;
        self.no_way += o.no_way;
        self.empty_only += o.empty_only;
        self.cart_ha_min += o.cart_ha_min;
        self.foot_ha_min += o.foot_ha_min;
        self.both_ha += o.both_ha;
    }
}

/// A followed family at a month's end: the days its food would last, and what came that month.
struct Month {
    days: f64,
    came: [f64; WAYS],
}

struct Followed {
    class: Class,
    members: Vec<Id>,
    ha: f64,
    settlement: Option<Id>,
    moved: bool,
    /// By month's end, none once the household was no more.
    months: Vec<Option<Month>>,
    /// Hectares under a crop as each later sowing closed.
    resown: Vec<Option<f64>>,
    hunger: u32,
    died: u32,
    left: u32,
}

/// The families living as a harvest began, for two years.
struct Follow {
    families: BTreeMap<Id, Followed>,
    months: usize,
    closed: bool,
}

/// What the reading counted against what the world counted.
#[derive(Clone, Default)]
struct Checks {
    heard_off: f64,
    counted: f64,
    /// Food a household's books say it was given or gave that was not heard, kcal.
    unheard_kcal: f64,
    /// Trades heard that were not a good sold and then its payment.
    odd_trades: u32,
    trades: u32,
    market_trades: u32,
    grain_kg: f64,
    market_grain_kg: f64,
    lost_track: u32,
    families_ended: u32,
}

struct Reader {
    /// By good: kcal in a unit of what is food (seed is not), and whether it is a crop's grain.
    kcal: Vec<f64>,
    grain: Vec<bool>,
    /// Days of the year: the first after the sowing window, and the first a crop can be ripe.
    sown_by: i64,
    ripe: i64,
    homes: BTreeMap<Id, Home>,
    class: BTreeMap<Id, Class>,
    fields: BTreeMap<Id, Lying>,
    /// Walks from each hearth, as the year's first asking found them.
    walks: BTreeMap<Id, (i64, TravelField)>,
    month_came: BTreeMap<Id, [f64; WAYS]>,
    month_trades: u32,
    month_grain_kg: f64,
    /// The first month whose every trade is heard: a market writes its trades up by the month.
    whole_from: u32,
    follow: Option<Follow>,
    fed: [Fed; CLASSES.len()],
    years: Vec<Year>,
    offers: Vec<Offered>,
    /// Families of each class at one sowing by what they were at the next; the last is gone.
    turned: [[u32; 5]; CLASSES.len()],
    sold: [[f64; KINDS]; KINDS],
    paid: [[f64; KINDS]; KINDS],
    carried: Carried,
    reach: Reach,
    transfers: Transfers,
    margins: Margins,
    heard: BTreeMap<(Channel, usize), f64>,
    checks: Checks,
}

struct World {
    ended: SimTime,
    finished: bool,
    died_out: bool,
    seconds: f64,
    reader: Option<Reader>,
    digests: Option<Digests>,
}

type Worlds = BTreeMap<(u64, bool), Result<World, String>>;

/// The land each household has, and the hectares it has under a crop.
fn classify(sim: &Sim) -> BTreeMap<Id, (Class, f64)> {
    let mut works: BTreeMap<Id, f64> = BTreeMap::new();
    let mut holds: BTreeSet<Id> = BTreeSet::new();
    for f in &sim.land().fields {
        let ha = if f.stage == FieldStage::Sown {
            f.crop_ha()
        } else {
            0.0
        };
        *works.entry(f.household).or_default() += ha;
        holds.extend(f.holder.household());
    }
    let class = |h: &Household| match works.get(&h.id) {
        Some(&ha) if ha > 0.0 => (Class::Sown, ha),
        Some(_) => (Class::Unsown, 0.0),
        None if holds.contains(&h.id) => (Class::Lets, 0.0),
        None => (Class::Landless, 0.0),
    };
    sim.people()
        .households
        .iter()
        .map(|(_, h)| (h.id, class(h)))
        .collect()
}

/// Walks from `origin` as far as `minutes` go, on the paths as they are worn.
fn travel(sim: &Sim, origin: Point, minutes: f64) -> TravelField {
    let (map, land) = (sim.map(), sim.land());
    let most_s = (minutes * 60.0) as f32;
    sim.nav()
        .travel_field(&map.elevation, cell_of(map, origin), most_s, &|c| {
            land.wear.factor(c)
        })
}

/// The farthest walk looked for: half as far again as people go to break ground.
fn farthest_min(sim: &Sim) -> f64 {
    sim.rules().people.farm.max_walk_minutes * 1.5
}

/// Where the engine counts `household`'s walks to its fields from: its settlement's hearth, or its
/// own home with no settlement.
fn hearth(sim: &Sim, homes: &BTreeMap<Id, Home>, household: Id) -> Option<(Id, Point)> {
    let (settlement, home) = match sim.people().household(household) {
        Some(x) => (x.settlement, x.home),
        None => homes.get(&household).map(|x| (x.settlement, x.at))?,
    };
    let at = settlement.and_then(|s| sim.land().settlements.iter().find(|t| t.id == s));
    Some(at.map_or((household, home), |t| (t.id, t.hearth_m)))
}

/// Minutes' walk from the hearth `from` to `to`, by the walks first asked for this year.
fn walk_min(
    sim: &Sim,
    walks: &mut BTreeMap<Id, (i64, TravelField)>,
    (key, from): (Id, Point),
    to: Point,
) -> Option<f64> {
    let year = sim.date().year;
    if walks.get(&key).is_none_or(|(y, _)| *y != year) {
        walks.insert(key, (year, travel(sim, from, farthest_min(sim))));
    }
    let (_, reach) = walks.get(&key)?;
    let seconds = reach.seconds_to(cell_of(sim.map(), to))?;
    Some(f64::from(seconds) / 60.0)
}

fn band(minutes: f64) -> usize {
    WALKS
        .iter()
        .position(|&to| minutes < to)
        .unwrap_or(WALKS.len())
}

/// The days `h`'s food would feed it.
fn food_days(sim: &Sim, h: &Household) -> f64 {
    let rules = sim.rules();
    let goods = &rules.catalog.goods;
    let members = h.members.len().max(1);
    let stores = h.stores_by_hearth(sim.now(), goods, &home_hearth(&rules.people, members));
    let a_day = members as f64 * rules.people.household.daily_kcal_per_person;
    stock_kcal(&stores, goods) / a_day
}

fn food_kcal(kcal: &[f64], stores: &[f64]) -> f64 {
    stores.iter().zip(kcal).map(|(kg, k)| kg * k).sum()
}

impl Reader {
    /// Begins to read `sim` as it stands. `standing` says its families are known by the crop now
    /// standing; otherwise by the first sowing to close.
    fn new(sim: &Sim, standing: bool) -> Reader {
        let rules = sim.rules();
        let goods = &rules.catalog.goods;
        let mut grain = vec![false; goods.len()];
        for c in &rules.catalog.crops {
            grain[c.good] = true;
        }
        let kcal = goods
            .iter()
            .map(|g| {
                if g.purpose == GoodUse::Food && !g.kept_back() {
                    g.kcal_per_kg.max(0.0)
                } else {
                    0.0
                }
            })
            .collect();
        let crop = &rules.catalog.crops[rules.people.farm.crop];
        let class = classify(sim)
            .into_iter()
            .map(|(id, (class, _))| (id, if standing { class } else { Class::Unread }))
            .collect();
        let mut out = Reader {
            kcal,
            grain,
            sown_by: i64::from(crop.sow_until_day) + 1,
            ripe: first_ripe(sim),
            homes: BTreeMap::new(),
            class,
            fields: BTreeMap::new(),
            walks: BTreeMap::new(),
            month_came: BTreeMap::new(),
            month_trades: 0,
            month_grain_kg: 0.0,
            // Nothing was sold before the founding, so its month is whole.
            whole_from: month_of(sim.now()) + u32::from(standing),
            follow: None,
            fed: Default::default(),
            years: Vec::new(),
            offers: Vec::new(),
            turned: Default::default(),
            sold: Default::default(),
            paid: Default::default(),
            carried: Carried::default(),
            reach: Reach::default(),
            transfers: sim.people().transfers.clone(),
            margins: sim.people().margins,
            heard: BTreeMap::new(),
            checks: Checks::default(),
        };
        out.remember(sim);
        out
    }

    /// Reads the day just lived, and what moved in it.
    fn day(&mut self, sim: &Sim, heard: &[Heard]) {
        let now = sim.now();
        let (day, date) = (now.day_index(), now.date());
        if self.years.last().is_none_or(|y| y.year != date.year) {
            self.years.push(Year {
                year: date.year,
                ..Year::default()
            });
        }
        self.food(sim, heard);
        self.trades(sim, heard);
        self.carrying(sim);
        let of_year = day.rem_euclid(DAYS_PER_YEAR);
        if of_year == self.sown_by {
            self.sowing_closed(sim);
        }
        if of_year == self.ripe {
            self.harvest_begins(sim);
        }
        let next = SimTime::from_minutes((day + 1) * MINUTES_PER_DAY).date();
        if next.day == 1 {
            self.month_ends(sim, usize::from(date.month) - 1);
        }
        self.remember(sim);
    }

    /// Where each family's food came from and went.
    fn food(&mut self, sim: &Sim, heard: &[Heard]) {
        let people = sim.people();
        let mut came: BTreeMap<Id, [f64; WAYS]> = BTreeMap::new();
        let mut went: BTreeMap<Id, [f64; WAYS]> = BTreeMap::new();
        for m in heard {
            *self.heard.entry((m.channel, m.good)).or_default() += m.amount;
            let kcal = m.amount * self.kcal[m.good];
            if kcal > 0.0 {
                let w = way(m.channel);
                came.entry(m.to).or_default()[w] += kcal;
                went.entry(m.from).or_default()[w] += kcal;
            }
        }
        let (kcal, grain, homes) = (&self.kcal, &self.grain, &self.homes);
        let checks = &mut self.checks;
        let Some(year) = self.years.last_mut() else {
            return;
        };
        year.days += 1;
        year.people = people.living();
        year.families = people.households.len();
        let none = Flows::default();
        for (_, h) in people.households.iter() {
            let class = *self.class.entry(h.id).or_insert(Class::New);
            let fed = &mut self.fed[class as usize];
            let then = homes.get(&h.id);
            let before = then.map_or(&none, |t| &t.flows);
            let moved = |flow: Flow, of: &dyn Fn(usize) -> bool| -> f64 {
                kcal.iter()
                    .enumerate()
                    .filter(|&(g, &k)| k > 0.0 && of(g))
                    .map(|(g, &k)| (h.flows.get(flow, g) - before.get(flow, g)) * k)
                    .sum()
            };
            let all = |flow: Flow| moved(flow, &|_| true);
            let into = came.get(&h.id).copied().unwrap_or_default();
            let out = went.get(&h.id).copied().unwrap_or_default();
            let eaters = h.members.len() as f64;
            fed.family_days += 1.0;
            fed.person_days += eaters;
            year.person_days += eaters;
            fed.field += moved(Flow::Got, &|g| grain[g]);
            fed.wild += moved(Flow::Got, &|g| !grain[g]);
            fed.brought += all(Flow::Brought);
            fed.made += all(Flow::Made) - all(Flow::Used);
            fed.eaten += all(Flow::Eaten);
            fed.spoiled += all(Flow::Spoiled);
            for flow in [
                Flow::Sown,
                Flow::Departed,
                Flow::Lost,
                Flow::Abandoned,
                Flow::Burned,
                Flow::Worn,
                Flow::Built,
            ] {
                fed.gone += all(flow);
            }
            fed.held += food_kcal(kcal, &h.stores) - then.map_or(0.0, |t| t.food_kcal);
            add_all(&mut fed.came, &into);
            add_all(&mut fed.went, &out);
            add_all(&mut year.came, &into);
            add_all(self.month_came.entry(h.id).or_default(), &into);
            let given = all(Flow::Given) - out.iter().sum::<f64>();
            let received = all(Flow::Received) - into.iter().sum::<f64>();
            checks.unheard_kcal += given.abs() + received.abs();
        }
        for (id, then) in homes {
            checks.families_ended += u32::from(people.household(*id).is_none());
            let class = self.class.get(id).copied().unwrap_or(Class::New);
            let fed = &mut self.fed[class as usize];
            for m in &then.members {
                if people.person(*m).is_some() {
                    continue;
                }
                match people.records.get(m).map(|r| (r.died, r.left)) {
                    Some((Some((_, Cause::Starvation)), _)) => {
                        fed.hunger += 1;
                        year.hunger += 1;
                    }
                    Some((Some(_), _)) => {
                        fed.died += 1;
                        year.died += 1;
                    }
                    Some((None, Some(_))) => {
                        fed.left += 1;
                        year.left += 1;
                    }
                    _ => checks.lost_track += 1,
                }
            }
        }
    }

    /// Who sold grain to whom, and who paid with it.
    fn trades(&mut self, sim: &Sim, heard: &[Heard]) {
        let people = sim.people();
        let legs: Vec<&Heard> = heard
            .iter()
            .filter(|m| matches!(m.channel, Channel::Barter | Channel::Sale))
            .collect();
        let class = &self.class;
        let kind = |id: Id| {
            if let Some(class) = class.get(&id) {
                *class as usize
            } else if people.firms.iter().any(|f| f.id == id) {
                WORKSHOP
            } else if people.polities.iter().any(|p| p.id == id) {
                STORE
            } else {
                ELSE
            }
        };
        for pair in legs.chunks(2) {
            let &[sold, paid] = pair else {
                self.checks.odd_trades += 1;
                continue;
            };
            if sold.from != paid.to {
                self.checks.odd_trades += 1;
                continue;
            }
            self.month_trades += 1;
            if self.grain[sold.good] {
                self.sold[kind(sold.from)][kind(sold.to)] += sold.amount;
                self.month_grain_kg += sold.amount;
                if let Some(y) = self.years.last_mut() {
                    y.grain_sold_kg += sold.amount;
                }
            }
            if self.grain[paid.good] {
                self.paid[kind(paid.from)][kind(paid.to)] += paid.amount;
            }
        }
    }

    /// The grain carried home that day, field by field: what lay there after the night's weather,
    /// and what was reaped, less what lies there now.
    fn carrying(&mut self, sim: &Sim) {
        let (rules, now) = (sim.rules(), sim.now());
        let capacity_mm = rules.land.weather.soil_water_mm;
        let (carry_kg, load_min) = (
            rules.people.household.carry_kg,
            rules.people.farm.carry_load_min,
        );
        for f in &sim.land().fields {
            let Some(crop) = rules.catalog.crops.get(usize::from(f.crop)) else {
                continue;
            };
            let then = self.fields.get(&f.id);
            let mut lay = 0.0;
            if let Some(mut was) = then.and_then(|t| t.with_sheaves.clone()) {
                was.new_day(crop, now.day_index(), now, capacity_mm);
                lay = f64::from(was.sheaves_kg);
            }
            let mut reaped = 0.0;
            if then.is_some_and(|t| f.harvests > t.harvests) {
                let taken = f.soil.record.last().map_or(0.0, |r| r.kg(f.area_ha()));
                reaped = taken * (1.0 - crop.left_share.clamp(0.0, 1.0));
                if let Some(y) = self.years.last_mut() {
                    y.reaped_kg += taken;
                }
            }
            let kg = lay + reaped - f64::from(f.sheaves_kg);
            if kg <= 1e-3 {
                continue;
            }
            let c = &mut self.carried;
            let walk = hearth(sim, &self.homes, f.household)
                .and_then(|h| walk_min(sim, &mut self.walks, h, f.rect.centre_m()));
            let Some(walk) = walk else {
                c.no_walk_kg += kg;
                continue;
            };
            let straw = crop.straw.map_or(0.0, |(_, kg)| kg.max(0.0));
            c.by_walk[band(walk)] += kg;
            c.sheaves_by_walk[band(walk)] += kg * (1.0 + straw);
            c.kg += kg;
            c.kg_min += kg * walk;
            c.hours += kg * crop.carry_h_per_kg(carry_kg, walk, load_min);
        }
    }

    /// The sowing window has closed: what land each family has for the year to come.
    fn sowing_closed(&mut self, sim: &Sim) {
        let read = classify(sim);
        for (id, was) in &self.class {
            let now = read.get(id).map_or(4, |(class, _)| *class as usize);
            self.turned[*was as usize][now] += 1;
        }
        let mut classes = [0; 4];
        for (class, _) in read.values() {
            classes[*class as usize] += 1;
        }
        if let Some(y) = self.years.last_mut() {
            y.classes = Some(classes);
            y.sown_ha = read.values().map(|(_, ha)| ha).sum();
        }
        if let Some(follow) = self.follow.as_mut().filter(|f| !f.closed) {
            for (id, x) in &mut follow.families {
                x.resown.push(read.get(id).map(|(_, ha)| *ha));
            }
        }
        self.class = read.into_iter().map(|(id, (c, _))| (id, c)).collect();
    }

    /// The first crop can be ripe: the walk to every field under one, and whether a handcart
    /// could go between it and its family's door.
    fn harvest_begins(&mut self, sim: &Sim) {
        let (land, map) = (sim.land(), sim.map());
        let mut by_family: BTreeMap<Id, Vec<&Field>> = BTreeMap::new();
        for f in &land.fields {
            if matches!(f.stage, FieldStage::Sown | FieldStage::Reaped) {
                by_family.entry(f.household).or_default().push(f);
            }
        }
        let on_foot = sim.rules().people.nav.tobler_ms(0.0);
        let wheels: Option<(Wheels, Wheels)> =
            handcart(sim).map(|v| (v.wheels(0.0, on_foot), v.wheels(v.payload_kg, on_foot)));
        let minutes = |w: &Wheels, a: Point, b: Point| {
            land.cart_way(map, w, a, b)
                .map(|(route, legs_s)| (route.seconds + legs_s) / 60.0)
        };
        self.reach.harvests += 1;
        for (family, fields) in by_family {
            let Some(home) = sim.people().household(family).map(|x| x.home) else {
                self.reach.ownerless += fields.len() as u32;
                continue;
            };
            let from = hearth(sim, &self.homes, family);
            let mut walks: Vec<Option<f64>> = Vec::new();
            for f in &fields {
                let to = f.rect.centre_m();
                walks.push(from.and_then(|h| walk_min(sim, &mut self.walks, h, to)));
            }
            // From the door, looking a little farther than from the hearth.
            let most = farthest_min(sim);
            let far = walks.iter().map(|w| w.unwrap_or(most)).fold(0.0, f64::max);
            let door = travel(sim, home, (far * 1.5 + 5.0).min(most));
            let r = &mut self.reach;
            for (f, walk) in fields.into_iter().zip(walks) {
                let (ha, at) = (f.crop_ha(), f.rect.centre_m());
                r.fields += 1;
                r.ha += ha;
                if let Some(walk) = walk {
                    r.by_walk_ha[band(walk)] += ha;
                    r.walked_ha += ha;
                    r.walk_ha_min += ha * walk;
                }
                let own = door
                    .seconds_to(cell_of(map, at))
                    .map(|s| f64::from(s) / 60.0);
                if let Some(own) = own {
                    r.door_ha += ha;
                    r.door_ha_min += ha * own;
                }
                let Some((empty, full)) = &wheels else {
                    continue;
                };
                r.asked += 1;
                let out = minutes(empty, home, at);
                let back = minutes(full, at, home);
                if let (Some(out), Some(back)) = (out, back) {
                    r.rule += 1;
                    r.rule_ha += ha;
                    if let Some(own) = own {
                        r.both_ha += ha;
                        r.cart_ha_min += ha * (out + back);
                        r.foot_ha_min += ha * 2.0 * own;
                    }
                    if minutes(full, home, at).is_some() {
                        r.loaded += 1;
                        r.loaded_ha += ha;
                    }
                } else if land.cart_door(map, home, full).is_none() {
                    r.no_door += 1;
                } else if land.cart_door(map, at, full).is_none() {
                    r.no_edge += 1;
                } else if out.is_some() {
                    r.empty_only += 1;
                } else {
                    r.no_way += 1;
                }
            }
        }
    }

    /// A month has ended: what is on offer, what each family holds, and what its markets wrote.
    fn month_ends(&mut self, sim: &Sim, month: usize) {
        let (people, rules) = (sim.people(), sim.rules());
        if let Some(y) = self.years.last_mut() {
            y.ended = month == 11;
        }
        let a_day = rules.people.household.daily_kcal_per_person;
        let working: BTreeSet<Id> = sim.land().fields.iter().map(|f| f.household).collect();
        for s in &sim.land().settlements {
            let homes: Vec<&Household> = people
                .households
                .iter()
                .map(|(_, h)| h)
                .filter(|h| h.settlement == Some(s.id) && !h.members.is_empty())
                .collect();
            if homes.is_empty() {
                continue;
            }
            let members: usize = homes.iter().map(|h| h.members.len()).sum();
            let family_month = members as f64 / homes.len() as f64 * a_day * 30.0;
            let (mut grain, mut food, mut sellers) = (0.0, 0.0, 0);
            let mut look = |offers: &[Offer]| {
                let (g, f) = self.on_offer(offers);
                grain += g;
                food += f;
                sellers += usize::from(g > 0.0);
            };
            for h in &homes {
                look(&h.offers);
            }
            for f in &people.firms {
                if f.is_open() && f.settlement == Some(s.id) {
                    look(&f.offers);
                }
            }
            self.offers.push(Offered {
                month,
                grain: grain / family_month,
                food: food / family_month,
                sellers,
                families: homes.len(),
                fieldless: homes.iter().filter(|h| !working.contains(&h.id)).count(),
            });
        }
        for (_, h) in people.households.iter() {
            let class = self.class.get(&h.id).copied().unwrap_or(Class::New);
            let fed = &mut self.fed[class as usize];
            let days = food_days(sim, h);
            fed.months += 1;
            fed.short += u32::from(days < SHORT_DAYS);
            fed.food_days += days;
        }
        if let Some(follow) = self.follow.as_mut().filter(|f| !f.closed) {
            for (id, x) in &mut follow.families {
                let home = people.household(*id);
                x.moved |= home.is_some_and(|h| h.settlement != x.settlement);
                x.months.push(home.map(|h| Month {
                    days: food_days(sim, h),
                    came: self.month_came.get(id).copied().unwrap_or_default(),
                }));
            }
            follow.months += 1;
            if follow.months == FOLLOW_MONTHS {
                follow.close(sim);
            }
        }
        self.month_came.clear();
        let (trades, grain_kg) = (
            std::mem::take(&mut self.month_trades),
            std::mem::take(&mut self.month_grain_kg),
        );
        let this = month_of(sim.now());
        if this < self.whole_from {
            return;
        }
        self.checks.trades += trades;
        self.checks.grain_kg += grain_kg;
        for m in people.markets.iter().flat_map(|m| &m.history) {
            if m.month == this {
                self.checks.market_trades += m.trades;
                if self.grain[usize::from(m.good)] {
                    self.checks.market_grain_kg += f64::from(m.units);
                }
            }
        }
    }

    /// The grain and the food in `offers`, kcal: a good has a row for each payment it is offered
    /// for, all of the same units.
    fn on_offer(&self, offers: &[Offer]) -> (f64, f64) {
        let mut units: BTreeMap<usize, f64> = BTreeMap::new();
        for o in offers {
            let most = units.entry(usize::from(o.good)).or_default();
            *most = most.max(f64::from(o.units));
        }
        let (mut grain, mut food) = (0.0, 0.0);
        for (good, units) in units {
            let kcal = units * self.kcal[good];
            food += kcal;
            if self.grain[good] {
                grain += kcal;
            }
        }
        (grain, food)
    }

    /// Keeps the households and the fields as they stand, to read the next day against.
    fn remember(&mut self, sim: &Sim) {
        let homes = sim.people().households.iter().map(|(_, h)| {
            let home = Home {
                flows: h.flows.clone(),
                food_kcal: food_kcal(&self.kcal, &h.stores),
                members: h.members.clone(),
                settlement: h.settlement,
                at: h.home,
            };
            (h.id, home)
        });
        self.homes = homes.collect();
        let fields = sim.land().fields.iter().map(|f| {
            let lies = f.stage == FieldStage::Reaped && f.sheaves_kg > 0.0;
            let lying = Lying {
                harvests: f.harvests,
                with_sheaves: lies.then(|| f.clone()),
            };
            (f.id, lying)
        });
        self.fields = fields.collect();
    }

    /// Follows every family now living.
    fn begin_to_follow(&mut self, sim: &Sim) {
        let read = classify(sim);
        let families = sim.people().households.iter().map(|(_, h)| {
            let (class, ha) = read.get(&h.id).copied().unwrap_or((Class::Landless, 0.0));
            let family = Followed {
                class,
                members: h.members.clone(),
                ha,
                settlement: h.settlement,
                moved: false,
                months: Vec::new(),
                resown: Vec::new(),
                hunger: 0,
                died: 0,
                left: 0,
            };
            (h.id, family)
        });
        self.follow = Some(Follow {
            families: families.collect(),
            months: 0,
            closed: false,
        });
        // The first month counts from now alone, in both lives.
        self.month_came.clear();
    }

    /// The reading ends: what was heard against what the world counted.
    fn finish(&mut self, sim: &Sim) {
        if let Some(follow) = self.follow.as_mut().filter(|f| !f.closed) {
            follow.close(sim);
        }
        let people = sim.people();
        for channel in Channel::ALL {
            for good in 0..self.kcal.len() {
                let then = self.transfers.get(channel, good);
                let counted = people.transfers.get(channel, good) - then;
                let heard = self.heard.get(&(channel, good)).copied().unwrap_or(0.0);
                self.checks.counted += counted;
                self.checks.heard_off += (counted - heard).abs();
            }
        }
        let (m, then) = (&people.margins, &self.margins);
        self.carried.counted_kg = m.carried_kg - then.carried_kg;
        self.carried.counted_h = m.carried_h - then.carried_h;
        self.carried.lost_kg = m.sheaves_lost_kg - then.sheaves_lost_kg;
        self.carried.carted_kg = m.carted_kg - then.carted_kg;
        self.carried.spared_h = m.carted_spared_h - then.carted_spared_h;
        let land = sim.land();
        self.carried.carts = land.carts.list.iter().filter(|c| c.made()).count();
        let across = |s: &Segment| s.surface == Surface::Shaped;
        let ways = land.ways.list.iter();
        self.carried.eased = ways.filter(|w| w.segments.iter().any(across)).count();
    }
}

impl Follow {
    /// What became of those followed, by now.
    fn close(&mut self, sim: &Sim) {
        self.closed = true;
        for x in self.families.values_mut() {
            for m in &x.members {
                match sim.people().records.get(m).map(|r| (r.died, r.left)) {
                    Some((Some((_, Cause::Starvation)), _)) => x.hunger += 1,
                    Some((Some(_), _)) => x.died += 1,
                    Some((None, Some(_))) => x.left += 1,
                    _ => {}
                }
            }
        }
    }
}

/// The first day of the year a crop sown as the window opens is ripe.
fn first_ripe(sim: &Sim) -> i64 {
    let rules = sim.rules();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    i64::from(crop.sow_from_day) + i64::from(crop.grow_days)
}

fn handcart(sim: &Sim) -> Option<&VehicleDef> {
    let vehicles = &sim.rules().catalog.vehicles;
    vehicles
        .iter()
        .find(|v| v.id == "core:vehicle/handcart" && v.mode == VehicleMode::Cart)
}

fn make(content: &ContentRegistry, asked: &Asked, seed: u64) -> Result<Sim, String> {
    let request = NewWorld {
        name: format!("Run {seed}"),
        seed,
        preset_id: content.default_preset().id.clone(),
        size_cells: asked.size,
        band_size: asked.band,
        neighbours: Vec::new(),
        neighbours_known: false,
        start_id: String::new(),
        cultures: Vec::new(),
        regime_id: String::new(),
    };
    let mut sim =
        Sim::create_for_tests(&request, content, IDENTITY).map_err(|e| format!("{e:?}"))?;
    if let Some(problem) = sim.founding_problem() {
        return Err(format!("the band could not settle: {problem}"));
    }
    let firsts: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter_map(|(_, h)| h.members.first().copied())
        .collect();
    for technique in &asked.teach {
        for &who in &firsts {
            sim.introduce_technique(who, technique, false)?;
        }
    }
    let _ = sim.begin_skip();
    Ok(sim)
}

/// The digest of every section of `sim`'s save but the header, which keeps the wall clock.
fn digests(sim: &mut Sim) -> Result<Digests, String> {
    let folder = tempfile::tempdir().map_err(|e| format!("{e:?}"))?;
    let dir =
        SaveDir::create(folder.path(), civ_schema::SAVE_EXTENSION).map_err(|e| format!("{e:?}"))?;
    let path = persist::save(sim, &dir, SaveKind::Manual, "fed and carried")
        .map_err(|e| format!("{e:?}"))?
        .path;
    let reader =
        SnapshotReader::open_file(&path, Default::default()).map_err(|e| format!("{e:?}"))?;
    Ok(reader
        .chunks()
        .iter()
        .filter(|c| c.tag != persist::SECTION_META)
        .map(|c| (c.tag, c.index, c.raw_digest))
        .collect())
}

/// Lives one world: read from its founding, or, `cut`, unread to the day before the harvest of
/// the year asked, then with that harvest cut and read for two years.
fn live(
    content: &ContentRegistry,
    asked: &Asked,
    (seed, cut): (u64, bool),
    until: Instant,
) -> Result<World, String> {
    let started = Instant::now();
    let life = if cut { "harvest cut" } else { "as it was" };
    ledger::stop_listening();
    let mut sim = make(content, asked, seed)?;
    let last = asked.years * DAYS_PER_YEAR - 1;
    let before_harvest = (asked.cut_year - 1) * DAYS_PER_YEAR + first_ripe(&sim) - 1;
    let watch = (asked.cut_year > 0).then_some(before_harvest);
    let mut reader = None;
    if !cut {
        ledger::listen();
        reader = Some(Reader::new(&sim, false));
    }
    let mut kept = None;
    let mut cut_fields: Vec<(Id, f32)> = Vec::new();
    let mut finished = true;
    while sim.now().day_index() < last {
        if Instant::now() >= until {
            finished = false;
            break;
        }
        sim.advance_to_midnight().map_err(|e| format!("{e:?}"))?;
        let day = sim.now().day_index();
        if let Some(r) = &mut reader {
            r.day(&sim, &ledger::heard());
        }
        give_back(&mut sim, &mut cut_fields);
        if Some(day) == watch {
            kept = Some(digests(&mut sim)?);
            if cut {
                cut_fields = cut_standing(&mut sim, asked.cut_to);
                ledger::listen();
                reader = Some(Reader::new(&sim, true));
            }
            if let Some(r) = &mut reader {
                r.begin_to_follow(&sim);
            }
        }
        let next = SimTime::from_minutes((day + 1) * MINUTES_PER_DAY).date();
        if next.day == 1 && next.month == 1 {
            println!(
                "  seed {seed} {life}: year {} lived, {} people, {:.0} s since it began",
                sim.date().year,
                sim.people().living(),
                started.elapsed().as_secs_f64()
            );
        }
        let follow = reader.as_ref().and_then(|r| r.follow.as_ref());
        if sim.people().living() == 0 || (cut && follow.is_some_and(|f| f.closed)) {
            break;
        }
    }
    if let Some(r) = &mut reader {
        r.finish(&sim);
    }
    ledger::stop_listening();
    Ok(World {
        ended: sim.now(),
        finished,
        died_out: sim.people().living() == 0,
        seconds: started.elapsed().as_secs_f64(),
        reader,
        digests: kept,
    })
}

/// Cuts every standing crop to `share` of what it would give, by the ground it stands on; gives
/// the fields and their ground as it was.
fn cut_standing(sim: &mut Sim, share: f64) -> Vec<(Id, f32)> {
    let mut was = Vec::new();
    for f in &mut sim.land_mut_for_tests().fields {
        if f.stage == FieldStage::Sown {
            was.push((f.id, f.ground));
            f.ground = (f64::from(f.ground) * share) as f32;
        }
    }
    was
}

/// Gives each field its ground back once the cut crop is off it.
fn give_back(sim: &mut Sim, cut: &mut Vec<(Id, f32)>) {
    if cut.is_empty() {
        return;
    }
    let fields = sim.land().fields.iter();
    let standing: BTreeSet<Id> = fields
        .filter(|f| f.stage == FieldStage::Sown)
        .map(|f| f.id)
        .collect();
    if cut.iter().all(|(id, _)| standing.contains(id)) {
        return;
    }
    let land = sim.land_mut_for_tests();
    cut.retain(|&(id, ground)| {
        if standing.contains(&id) {
            return true;
        }
        if let Some(f) = land.fields.iter_mut().find(|f| f.id == id) {
            f.ground = ground;
        }
        false
    });
}

fn per(part: f64, whole: f64) -> Option<f64> {
    (whole > 0.0).then(|| part / whole)
}

fn figure(value: Option<f64>, digits: usize) -> String {
    value.map_or_else(|| NONE.to_owned(), |v| format!("{v:.digits$}"))
}

fn share(part: f64, whole: f64) -> String {
    per(part, whole).map_or_else(|| NONE.to_owned(), |v| format!("{:.1} %", v * 100.0))
}

fn middle(mut of: Vec<f64>) -> Option<f64> {
    of.sort_by(f64::total_cmp);
    of.get(of.len() / 2).copied()
}

fn verdict(holds: bool) -> &'static str {
    if holds { "holds" } else { "DOES NOT HOLD" }
}

/// The worlds read as they were, by seed.
fn whole(worlds: &Worlds) -> Vec<(u64, &Reader)> {
    worlds
        .iter()
        .filter(|((_, cut), _)| !cut)
        .filter_map(|((seed, _), w)| Some((*seed, w.as_ref().ok()?.reader.as_ref()?)))
        .collect()
}

fn print_worlds(worlds: &Worlds, asked: &Asked) {
    println!("\nWORLDS");
    for ((seed, cut), world) in worlds {
        let life = if *cut { "harvest cut" } else { "as it was" };
        match world {
            Err(e) => println!("  seed {seed} {life}: NOT MEASURED: {e}"),
            Ok(w) => {
                let state = if !w.finished {
                    "NOT FINISHED, out of time"
                } else if w.died_out {
                    "ended, nobody left"
                } else {
                    "finished"
                };
                println!(
                    "  seed {seed} {life}: {state}, lived to {} ({} years asked), {:.0} s",
                    w.ended, asked.years, w.seconds
                );
            }
        }
    }
}

fn print_land(read: &[(u64, &Reader)]) {
    println!("\nB09.1 FAMILIES WITH NO LAND, OR NONE SOWN");
    println!("  read once a year, the day after the sowing window closes");
    let mut all = [0u32; 4];
    let mut counted = 0;
    for (seed, r) in read {
        let mut here = [0u32; 4];
        let readings: Vec<&[u32; 4]> = r.years.iter().filter_map(|y| y.classes.as_ref()).collect();
        for classes in &readings {
            for (a, b) in here.iter_mut().zip(classes.iter()) {
                *a += b;
            }
        }
        for (a, b) in all.iter_mut().zip(here) {
            *a += b;
        }
        counted += readings.len();
        let families: u32 = here.iter().sum();
        if readings.is_empty() {
            println!("  seed {seed}: {NONE}");
            continue;
        }
        let ever = readings.iter().filter(|c| c[2] + c[3] > 0).count();
        println!(
            "  seed {seed}: {} readings, {:.1} families at each; no land {} of {families}, land \
             all let {}, works land but none sown {}; {ever} readings had a family working none",
            readings.len(),
            f64::from(families) / readings.len() as f64,
            here[3],
            here[2],
            here[1],
        );
    }
    let families = f64::from(all.iter().sum::<u32>());
    println!("  all worlds, {counted} readings:");
    for (name, n) in CLASSES.iter().zip(all) {
        println!("    {name:<26}{n:>6}  {}", share(f64::from(n), families));
    }
    println!("  what a family was at one reading, and at the next (its members may have joined");
    println!("  another household where it is gone):");
    println!(
        "    {:<26}{:>10}{:>10}{:>12}{:>10}{:>8}",
        "", HEADS[0], HEADS[1], HEADS[2], HEADS[3], "gone"
    );
    for (c, name) in CLASSES.iter().enumerate() {
        let mut row = [0u32; 5];
        for (_, r) in read {
            for (a, b) in row.iter_mut().zip(r.turned[c]) {
                *a += b;
            }
        }
        println!(
            "    {name:<26}{:>10}{:>10}{:>12}{:>10}{:>8}",
            row[0], row[1], row[2], row[3], row[4]
        );
    }
}

fn print_fed(read: &[(u64, &Reader)]) {
    println!("\nB09.2 HOW FAMILIES WERE FED");
    println!("  kcal a person a day, by what land the family had at the last sowing; a family");
    println!("  keeps its class until the next reading. Flour and bread count as the grain does.");
    let mut fed: [Fed; CLASSES.len()] = Default::default();
    for (_, r) in read {
        for (to, from) in fed.iter_mut().zip(&r.fed) {
            to.add(from);
        }
    }
    let row = |name: &str, of: &dyn Fn(&Fed) -> Option<f64>, digits: usize| {
        print!("  {name:<38}");
        for f in &fed {
            print!("{:>14}", figure(of(f), digits));
        }
        println!();
    };
    print!("  {:<38}", "");
    for h in HEADS {
        print!("{h:>14}");
    }
    println!();
    row(
        "family-years lived",
        &|f| Some(f.family_days / DAYS_PER_YEAR as f64),
        1,
    );
    row(
        "people in a family",
        &|f| per(f.person_days, f.family_days),
        1,
    );
    row(
        "+ grain threshed or gleaned",
        &|f| per(f.field, f.person_days),
        0,
    );
    row(
        "+ gathered, hunted, fished",
        &|f| per(f.wild, f.person_days),
        0,
    );
    row(
        "+ brought from off the map",
        &|f| per(f.brought, f.person_days),
        0,
    );
    for w in 0..WAYS {
        let name = format!("+ had by {}", way_name(w));
        row(&name, &|f| per(f.came[w], f.person_days), 0);
        let name = format!("- gave by {}", way_name(w));
        row(&name, &|f| per(f.went[w], f.person_days), 0);
    }
    row(
        "+ gained making food of food",
        &|f| per(f.made, f.person_days),
        0,
    );
    row("- eaten", &|f| per(f.eaten, f.person_days), 0);
    row("- spoiled", &|f| per(f.spoiled, f.person_days), 0);
    row(
        "- lost, left behind or used up",
        &|f| per(f.gone, f.person_days),
        0,
    );
    row("= stores grew by", &|f| per(f.held, f.person_days), 0);
    row(
        "  unexplained (should be 0)",
        &|f| per(f.unexplained(), f.person_days),
        1,
    );
    row(
        "food held at a month's end, days",
        &|f| per(f.food_days, f64::from(f.months)),
        0,
    );
    row(
        "month's ends under 30 days' food, %",
        &|f| per(f64::from(f.short) * 100.0, f64::from(f.months)),
        1,
    );
    let a_thousand = 1000.0 * DAYS_PER_YEAR as f64;
    row(
        "died of hunger, a 1,000 people a year",
        &|f| per(f64::from(f.hunger) * a_thousand, f.person_days),
        1,
    );
    row(
        "died otherwise, the same",
        &|f| per(f64::from(f.died) * a_thousand, f.person_days),
        1,
    );
    row(
        "left the valley, the same",
        &|f| per(f64::from(f.left) * a_thousand, f.person_days),
        1,
    );
    println!("  left out: pay in what is not food, which feeds nobody until it is traded; grain");
    println!("  put by for seed, already off what was threshed; and the last day of a household");
    println!("  that ended.");
}

fn print_offers(read: &[(u64, &Reader)]) {
    println!("\nB09.3 GRAIN ON OFFER AS EACH MONTH ENDS");
    println!("  in families it would feed for a month (that settlement's mean family, 30 days),");
    println!("  a row for each month of the year over every settlement with people in it");
    println!(
        "  {:<5}{:>8}{:>10}{:>8}{:>8}{:>8}{:>8}{:>10}{:>10}{:>10}{:>10}",
        "",
        "read",
        "none on",
        "least",
        "middle",
        "mean",
        "most",
        "all food",
        "sellers",
        "families",
        "no field"
    );
    for (m, name) in MONTHS.iter().enumerate() {
        let offers = read.iter().flat_map(|(_, r)| &r.offers);
        let rows: Vec<&Offered> = offers.filter(|o| o.month == m).collect();
        if rows.is_empty() {
            println!("  {name:<5}{NONE:>16}");
            continue;
        }
        let n = rows.len() as f64;
        let mean = |of: &dyn Fn(&Offered) -> f64| rows.iter().map(|o| of(o)).sum::<f64>() / n;
        let grain: Vec<f64> = rows.iter().map(|o| o.grain).collect();
        println!(
            "  {name:<5}{:>8}{:>10}{:>8.1}{:>8}{:>8.1}{:>8.1}{:>10.1}{:>10.1}{:>10.1}{:>10.1}",
            rows.len(),
            rows.iter().filter(|o| o.grain <= 0.0).count(),
            grain.iter().copied().fold(f64::INFINITY, f64::min),
            figure(middle(grain.clone()), 1),
            mean(&|o| o.grain),
            grain.iter().copied().fold(0.0, f64::max),
            mean(&|o| o.food),
            mean(&|o| o.sellers as f64),
            mean(&|o| o.families as f64),
            mean(&|o| o.fieldless as f64),
        );
    }
    let offers = read.iter().flat_map(|(_, r)| &r.offers);
    let needed: Vec<&Offered> = offers.filter(|o| o.fieldless > 0).collect();
    let enough = needed
        .iter()
        .filter(|o| o.grain >= o.fieldless as f64)
        .count();
    println!(
        "  months a settlement had a family working no field: {}; the grain on offer would have",
        needed.len()
    );
    println!(
        "  fed them all that month in {} of them",
        share(enough as f64, needed.len() as f64)
    );
    println!("  left out: offers are put up at a weekly review and hold only what a seller means");
    println!("  to part with, so grain kept back is not in them, and some may be gone since.");
}

fn print_table(name: &str, table: &[[f64; KINDS]; KINDS], years: f64) {
    let all: f64 = table.iter().flatten().sum();
    println!("  {name}: {all:.0} kg, {} a year", per_kg(all, years));
    for (from, row) in table.iter().enumerate() {
        for (to, &kg) in row.iter().enumerate() {
            if kg > 0.0 {
                println!(
                    "    {:<30} to {:<30}{kg:>12.0} kg  {}",
                    kind_name(from),
                    kind_name(to),
                    share(kg, all)
                );
            }
        }
    }
}

fn per_kg(kg: f64, years: f64) -> String {
    per(kg, years).map_or_else(|| NONE.to_owned(), |v| format!("{v:.0} kg"))
}

fn print_sold(read: &[(u64, &Reader)]) {
    println!("\nB09.4 GRAIN SOLD, AND TO WHOM");
    let mut sold = [[0.0; KINDS]; KINDS];
    let mut paid = [[0.0; KINDS]; KINDS];
    let mut years = 0.0;
    for (_, r) in read {
        for (to, from) in sold.iter_mut().zip(&r.sold) {
            add_all(to, from);
        }
        for (to, from) in paid.iter_mut().zip(&r.paid) {
            add_all(to, from);
        }
        let days: u32 = r.years.iter().map(|y| y.days).sum();
        years += f64::from(days) / DAYS_PER_YEAR as f64;
    }
    print_table("grain sold, by seller and buyer", &sold, years);
    print_table(
        "grain paid for other goods, by payer and seller",
        &paid,
        years,
    );
    println!("  every sale is counted, so grain bought and sold again counts twice: the rows of");
    println!("  B09.2 are what each kind of family had and gave. Flour and bread are not in it.");
}

fn print_years(read: &[(u64, &Reader)]) {
    println!("\nB09.5 HARVESTS THAT FAILED BY THEMSELVES, AND THE YEAR AFTER");
    println!("  LOW: grain reaped a head under {LOW_SHARE} of that world's middle year");
    // Of the years after a low harvest, and after the others: their number, and the sums.
    let mut after = [[0.0f64; 9]; 2];
    for (seed, r) in read {
        let ended: Vec<&Year> = r.years.iter().filter(|y| y.ended).collect();
        let heads = ended.iter().filter_map(|y| y.harvest_a_head()).collect();
        let Some(middle) = middle(heads) else {
            println!("  seed {seed}: {NONE}");
            continue;
        };
        println!("  seed {seed}: middle year {middle:.0} kg a head");
        println!(
            "    {:>5}{:>7}{:>9}{:>9}{:>11}{:>8}{:>8}{:>8}{:>8}{:>9}  ",
            "year",
            "people",
            "families",
            "sown ha",
            "kg a head",
            "sold kg",
            "hunger",
            "died",
            "left",
            "no land"
        );
        let low = |y: &Year| y.harvest_a_head().is_some_and(|h| h < middle * LOW_SHARE);
        for y in &r.years {
            println!(
                "    {:>5}{:>7}{:>9}{:>9.1}{:>11}{:>8.0}{:>8}{:>8}{:>8}{:>9}  {}",
                y.year,
                y.people,
                y.families,
                y.sown_ha,
                figure(y.harvest_a_head(), 0),
                y.grain_sold_kg,
                y.hunger,
                y.died,
                y.left,
                y.classes.map_or("-".to_owned(), |c| c[3].to_string()),
                match (y.ended, low(y)) {
                    (false, _) => "NOT FINISHED",
                    (true, true) => "LOW",
                    (true, false) => "",
                }
            );
        }
        for pair in ended.windows(2) {
            let (year, next) = (pair[0], pair[1]);
            let to = &mut after[usize::from(!low(year))];
            let sums = [
                1.0,
                next.person_days,
                f64::from(next.hunger),
                f64::from(next.died),
                f64::from(next.left),
                next.sown_ha * f64::from(next.days),
                next.came[LOANS],
                next.came[GIFTS] + next.came[COMMON],
                next.came[TRADE],
            ];
            add_all(to, &sums);
        }
    }
    for (name, s) in ["after a LOW harvest", "after any other"].iter().zip(after) {
        if s[0] <= 0.0 {
            println!("  the year {name}: {NONE}, there was none");
            continue;
        }
        let a_year = 1000.0 * DAYS_PER_YEAR as f64;
        println!(
            "  the year {name} ({:.0} years): of 1,000 people died of hunger {}, otherwise {}, \
             left {}; sown {} ha a head; kcal a head a day lent {}, given or from the common \
             store {}, had by trade {}",
            s[0],
            figure(per(s[2] * a_year, s[1]), 1),
            figure(per(s[3] * a_year, s[1]), 1),
            figure(per(s[4] * a_year, s[1]), 1),
            figure(per(s[5], s[1]), 2),
            figure(per(s[6], s[1]), 1),
            figure(per(s[7], s[1]), 1),
            figure(per(s[8], s[1]), 1),
        );
    }
}

/// The families followed in a world lived `cut` or not, if it came so far.
fn followed(worlds: &Worlds, seed: u64, cut: bool) -> Option<&Follow> {
    let world = worlds.get(&(seed, cut))?.as_ref().ok()?;
    world.reader.as_ref()?.follow.as_ref()
}

fn print_cut(worlds: &Worlds, asked: &Asked) {
    println!("\nB09.6 A HARVEST MADE TO FAIL, AGAINST THE SAME WORLD WITH IT WHOLE");
    if asked.cut_year == 0 {
        println!("  {NONE}: not asked for");
        return;
    }
    println!(
        "  every standing crop of year {} gave {:.0} % of itself; the families then living are",
        asked.cut_year,
        asked.cut_to * 100.0
    );
    println!("  followed in both lives to the same month's end");
    let mut pairs: Vec<[&Follow; 2]> = Vec::new();
    for &seed in &asked.seeds {
        let both = followed(worlds, seed, false).zip(followed(worlds, seed, true));
        match both {
            Some((a, b)) if a.months == b.months && a.months > 0 => {
                let state = if a.months < FOLLOW_MONTHS {
                    "NOT FINISHED"
                } else {
                    "finished"
                };
                println!(
                    "  seed {seed}: {} families, {} months followed, {state}",
                    a.families.len(),
                    a.months
                );
                pairs.push([a, b]);
            }
            Some((a, b)) => println!(
                "  seed {seed}: NOT FINISHED, {} months one way and {} the other: left out",
                a.months, b.months
            ),
            None => println!("  seed {seed}: {NONE}"),
        }
    }
    if pairs.is_empty() {
        return;
    }
    println!("  at each month's end, whole | cut (a family that ended is in neither column):");
    println!(
        "    {:>5}{:>16}{:>18}{:>18}{:>16}{:>16}{:>16}",
        "month",
        "families",
        "days' food, mid",
        "under 30 days, %",
        "lent to, %",
        "given to, %",
        "bought, %"
    );
    for k in 0..FOLLOW_MONTHS {
        let side = |life: usize| -> [String; 6] {
            let months: Vec<&Month> = pairs
                .iter()
                .flat_map(|p| p[life].families.values())
                .filter_map(|x| x.months.get(k)?.as_ref())
                .collect();
            let n = months.len() as f64;
            let had = |of: &dyn Fn(&Month) -> bool| {
                let some = months.iter().filter(|m| of(m)).count();
                figure(per(some as f64 * 100.0, n), 0)
            };
            [
                months.len().to_string(),
                figure(middle(months.iter().map(|m| m.days).collect()), 0),
                had(&|m| m.days < SHORT_DAYS),
                had(&|m| m.came[LOANS] > 0.0),
                had(&|m| m.came[GIFTS] + m.came[COMMON] > 0.0),
                had(&|m| m.came[TRADE] > 0.0),
            ]
        };
        let (a, b) = (side(0), side(1));
        if a[0] == "0" && b[0] == "0" {
            continue;
        }
        let cell = |i: usize| format!("{} | {}", a[i], b[i]);
        println!(
            "    {:>5}{:>16}{:>18}{:>18}{:>16}{:>16}{:>16}",
            k + 1,
            cell(0),
            cell(1),
            cell(2),
            cell(3),
            cell(4),
            cell(5)
        );
    }
    println!("  what became of those families and their people, whole | cut:");
    for (c, name) in CLASSES.iter().enumerate().take(4) {
        let side = |life: usize| -> Vec<&Followed> {
            pairs
                .iter()
                .flat_map(|p| p[life].families.values())
                .filter(|x| x.class as usize == c)
                .collect()
        };
        let (a, b) = (side(0), side(1));
        if a.is_empty() {
            println!("    {name}: no family was, {NONE}");
            continue;
        }
        let both = |of: &dyn Fn(&Followed) -> f64| {
            let sum = |s: &[&Followed]| s.iter().map(|x| of(x)).sum::<f64>();
            format!("{:.0} | {:.0}", sum(&a), sum(&b))
        };
        let once = |yes: bool| f64::from(u8::from(yes));
        println!("    {name}: {} families", a.len());
        println!("      people: {}", both(&|x| x.members.len() as f64));
        println!("      died of hunger: {}", both(&|x| f64::from(x.hunger)));
        println!("      died otherwise: {}", both(&|x| f64::from(x.died)));
        println!("      left the valley: {}", both(&|x| f64::from(x.left)));
        println!(
            "      families that ended (their people may live on in others): {}",
            both(&|x| once(x.months.last().is_some_and(Option::is_none)))
        );
        println!(
            "      families that went to another settlement: {}",
            both(&|x| once(x.moved))
        );
        println!(
            "      ever under 30 days' food at a month's end: {}",
            both(&|x| once(x.months.iter().flatten().any(|m| m.days < SHORT_DAYS)))
        );
        println!(
            "      ever lent food: {}",
            both(&|x| once(x.months.iter().flatten().any(|m| m.came[LOANS] > 0.0)))
        );
        for k in 0..2 {
            let read = |s: &[&Followed]| s.iter().any(|x| x.resown.len() > k);
            if !read(&a) || !read(&b) {
                println!("      sowing {} after it: {NONE}", k + 1);
                continue;
            }
            println!(
                "      families that sowed at sowing {} after it: {}; hectares for each 100 \
                 before: {}",
                k + 1,
                both(&|x| once(resown(x, k) > 0.0)),
                [&a, &b]
                    .map(|s| {
                        let sown: f64 = s.iter().map(|x| resown(x, k)).sum();
                        let before: f64 = s.iter().map(|x| x.ha).sum();
                        figure(per(sown * 100.0, before), 0)
                    })
                    .join(" | ")
            );
        }
    }
    println!("  left out: people who joined a followed family later, and what a family that ended");
    println!("  held. The cut crop was as poor for everyone: no family had a good year to lend");
    println!("  from.");
}

/// Hectares `x` had under a crop at the `k`th sowing after it was first read: none if it ended.
fn resown(x: &Followed, k: usize) -> f64 {
    x.resown.get(k).copied().flatten().unwrap_or(0.0)
}

fn band_name(b: usize) -> String {
    match b {
        0 => format!("under {}", WALKS[0]),
        b if b < WALKS.len() => format!("{} to {}", WALKS[b - 1], WALKS[b]),
        _ => format!("{} or more", WALKS[WALKS.len() - 1]),
    }
}

/// What was fixed beforehand, said of a mean walk.
fn go(mean: Option<f64>) -> String {
    match mean {
        None => format!("{NONE}: nothing was carried home"),
        Some(m) if (m - GO_MIN).abs() < NEAR_MIN => {
            format!("{m:.1} minutes, too near to {GO_MIN} to call: a person decides")
        }
        Some(m) if m > GO_MIN => format!("{m:.1} minutes: carts for the harvest go ahead"),
        Some(m) => format!("{m:.1} minutes: carts for the harvest do NOT go ahead"),
    }
}

fn print_carried(read: &[(u64, &Reader)]) {
    println!("\nB23.1 THE HARVEST CARRIED HOME, BY LENGTH OF WALK");
    println!("  one way, as the engine counts it: from the settlement's hearth (from the family's");
    println!("  home where it has no settlement) to the middle of the field, on paths as worn");
    println!("  when the year's harvest began. Sheaves are the grain and its straw.");
    let mut all = Carried::default();
    for (seed, r) in read {
        all.add(&r.carried);
        println!(
            "  seed {seed}: mean walk {}",
            go(per(r.carried.kg_min, r.carried.kg))
        );
    }
    println!(
        "  {:<14}{:>14}{:>16}{:>10}{:>12}",
        "minutes", "grain, kg", "sheaves, kg", "share", "and nearer"
    );
    let mut nearer = 0.0;
    for (b, (kg, sheaves)) in all.by_walk.iter().zip(all.sheaves_by_walk).enumerate() {
        nearer += kg;
        println!(
            "  {:<14}{kg:>14.0}{sheaves:>16.0}{:>10}{:>12}",
            band_name(b),
            share(*kg, all.kg),
            share(nearer, all.kg)
        );
    }
    println!(
        "  from fields no walk was found to, in none of these: {:.0} kg",
        all.no_walk_kg
    );
    println!(
        "  hours carrying it took: {:.0}; {} for each 100 kg of grain",
        all.counted_h,
        figure(per(all.counted_h * 100.0, all.counted_kg), 2)
    );
    println!(
        "  by cart: {:.1} t of it, sparing {:.0} hours; at the end {} carts made and {} ways laid \
         across a slope",
        all.carted_kg / 1000.0,
        all.spared_h,
        all.carts,
        all.eased
    );
    println!(
        "  VERDICT, all worlds, the walk weighted by the grain carried: {}",
        go(per(all.kg_min, all.kg))
    );
}

fn print_reach(read: &[(u64, &Reader)]) {
    println!("\nB23.2 THE FIELDS UNDER A CROP, AND A HANDCART");
    let mut all = Reach::default();
    for (_, r) in read {
        all.add(&r.reach);
    }
    if all.fields == 0 {
        println!("  {NONE}: no harvest was reached");
        return;
    }
    println!(
        "  {} fields read over {} harvests, each as the harvest began; {:.1} ha",
        all.fields, all.harvests, all.ha
    );
    println!(
        "  mean walk by hectares sown: {} minutes from the hearth, {} from the family's own door",
        figure(per(all.walk_ha_min, all.walked_ha), 1),
        figure(per(all.door_ha_min, all.door_ha), 1)
    );
    println!(
        "  no walk found: {} of the hectares from the hearth, {} from the door",
        share(all.ha - all.walked_ha, all.ha),
        share(all.ha - all.door_ha, all.ha)
    );
    println!("  hectares by minutes' walk from the hearth:");
    for (b, ha) in all.by_walk_ha.iter().enumerate() {
        println!("    {:<14}{}", band_name(b), share(*ha, all.ha));
    }
    if all.asked == 0 {
        println!("  a handcart: {NONE}, the content has none");
        return;
    }
    let n = f64::from(all.asked);
    println!("  a handcart from the family's own door, carrying all it can:");
    println!(
        "    by today's rule, empty out and loaded home: {} of fields, {} of hectares",
        share(f64::from(all.rule), n),
        share(all.rule_ha, all.ha)
    );
    println!(
        "    loaded out as well: {} of fields, {} of hectares",
        share(f64::from(all.loaded), n),
        share(all.loaded_ha, all.ha)
    );
    println!("    why not, for the rest:");
    for (why, count) in [
        ("no ground for its wheels by the door", all.no_door),
        ("no ground for its wheels by the field", all.no_edge),
        ("there empty, but not home loaded", all.empty_only),
        ("no way for wheels between the two", all.no_way),
    ] {
        println!("      {why:<40}{count:>7}  {}", share(f64::from(count), n));
    }
    println!(
        "    there and back to those it reaches: {} minutes by cart, {} on foot",
        figure(per(all.cart_ha_min, all.both_ha), 1),
        figure(per(all.foot_ha_min, all.both_ha), 1)
    );
    println!(
        "  left out: {} fields whose household is no more. Nobody need know the wheel or own a",
        all.ownerless
    );
    println!("  cart: this is what one could do. By weight alone: 150 kg of sheaves may not fit.");
}

/// Prints what was checked; whether the reading can be believed.
fn print_checks(worlds: &Worlds, asked: &Asked) -> bool {
    println!("\nCHECKS");
    let mut sound = true;
    for ((seed, cut), world) in worlds {
        let Some(r) = world.as_ref().ok().and_then(|w| w.reader.as_ref()) else {
            continue;
        };
        let (c, carried) = (&r.checks, &r.carried);
        println!(
            "  seed {seed} {}",
            if *cut { "harvest cut" } else { "as it was" }
        );
        let heard = c.heard_off <= 1e-6 * c.counted.abs() + 1e-6;
        println!(
            "    goods heard to move are those the world counted: {} (off by {:.6} of {:.0})",
            verdict(heard),
            c.heard_off,
            c.counted
        );
        let eaten: f64 = r.fed.iter().map(|f| f.eaten).sum();
        let unexplained: f64 = r.fed.iter().map(|f| f.unexplained().abs()).sum();
        let fed = unexplained <= 1e-3 * eaten;
        println!(
            "    food in less food out is what stores grew by: {} ({} of what was eaten)",
            verdict(fed),
            share(unexplained, eaten)
        );
        println!(
            "    food in a household's books that was not heard: {} of what was eaten",
            share(c.unheard_kcal, eaten)
        );
        let grain = (c.grain_kg - c.market_grain_kg).abs() <= 1e-3 * c.grain_kg + 0.1;
        println!(
            "    grain sold is what the markets wrote, over whole months: {} ({:.1} against {:.1} \
             kg; trades {} against {}; {} heard out of order)",
            verdict(grain && c.trades == c.market_trades && c.odd_trades == 0),
            c.grain_kg,
            c.market_grain_kg,
            c.trades,
            c.market_trades,
            c.odd_trades
        );
        let placed = carried.kg + carried.no_walk_kg;
        println!(
            "    grain carried is what the world counted: {} ({placed:.0} against {:.0} kg; {:.0} \
             kg more was lost in sheaves)",
            verdict((placed - carried.counted_kg).abs() <= 5e-3 * carried.counted_kg + 1.0),
            carried.counted_kg,
            carried.lost_kg
        );
        println!(
            "    hours by the walks read here against the world's: {} (1 is the same; the walks \
             here are read once a year)",
            figure(per(carried.hours, carried.counted_h), 3)
        );
        println!(
            "    households that ended, whose last day is in no row: {}; people lost track of: {}",
            c.families_ended, c.lost_track
        );
        sound &= heard && fed;
    }
    for &seed in &asked.seeds {
        let kept = |cut: bool| worlds.get(&(seed, cut))?.as_ref().ok()?.digests.as_ref();
        match (kept(false), kept(true)) {
            (Some(a), Some(b)) => {
                let same = a == b;
                sound &= same;
                println!(
                    "  seed {seed}: the world read is the world not read, on the day before the \
                     harvest of year {}: {} ({} saved sections)",
                    asked.cut_year,
                    verdict(same),
                    a.len()
                );
            }
            _ => println!("  seed {seed}: the world read against the world not read: {NONE}"),
        }
    }
    sound
}

fn ask() -> Asked {
    let mut asked = Asked {
        seeds: vec![1, 2, 3, 4, 5],
        years: 20,
        size: civ_sim::DEFAULT_MAP_SIZE,
        band: 0,
        minutes: 200.0,
        threads: thread::available_parallelism().map_or(1, |n| n.get()),
        cut_year: 0,
        cut_to: 0.3,
        teach: Vec::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let value = args.next().expect("each option takes a value");
        match a.as_str() {
            "--seeds" => {
                asked.seeds = value
                    .split(',')
                    .map(|s| s.parse().expect("--seeds takes whole numbers and commas"))
                    .collect();
            }
            "--years" => asked.years = value.parse().expect("--years takes a whole number"),
            "--size" => asked.size = value.parse().expect("--size takes a number of cells"),
            "--band" => asked.band = value.parse().expect("--band takes a number of people"),
            "--minutes" => asked.minutes = value.parse().expect("--minutes takes a number"),
            "--threads" => asked.threads = value.parse().expect("--threads takes a number"),
            "--cut-year" => asked.cut_year = value.parse().expect("--cut-year takes a year"),
            "--cut-to" => asked.cut_to = value.parse().expect("--cut-to takes a share"),
            "--teach" => asked.teach = value.split(',').map(str::to_owned).collect(),
            other => panic!(
                "unknown option {other} (known: --seeds, --years, --size, --band, --minutes, \
                 --threads, --cut-year, --cut-to, --teach)"
            ),
        }
    }
    asked.seeds.sort_unstable();
    asked.seeds.dedup();
    assert!(
        (0..=asked.years).contains(&asked.cut_year),
        "--cut-year is 0 for none, or one of the years lived"
    );
    asked
}

fn main() -> ExitCode {
    let started = Instant::now();
    let asked = ask();
    let until = started + Duration::from_secs_f64(asked.minutes.max(0.0) * 60.0);
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    println!(
        "fed and carried: seeds {:?}, {} years each, a {}-cell map, a band of {}, by household, \
         no more than {} minutes in all, {} at once",
        asked.seeds,
        asked.years,
        asked.size,
        if asked.band == 0 {
            "the content's size".to_owned()
        } else {
            asked.band.to_string()
        },
        asked.minutes,
        asked.threads.max(1)
    );
    // The worlds as they were first: they are the longer, and the most is read from them.
    let mut jobs: Vec<(u64, bool)> = asked.seeds.iter().map(|&s| (s, false)).collect();
    if asked.cut_year > 0 {
        jobs.extend(asked.seeds.iter().map(|&s| (s, true)));
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Worlds> = Mutex::new(BTreeMap::new());
    thread::scope(|scope| {
        for _ in 0..asked.threads.clamp(1, jobs.len().max(1)) {
            scope.spawn(|| {
                while let Some(&job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let lived =
                        catch_unwind(AssertUnwindSafe(|| live(&content, &asked, job, until)))
                            .unwrap_or_else(|_| Err("it panicked, see above".to_owned()));
                    done.lock()
                        .expect("nobody panics holding it")
                        .insert(job, lived);
                }
            });
        }
    });
    let worlds = done.into_inner().expect("nobody panicked holding it");
    let read = whole(&worlds);
    print_worlds(&worlds, &asked);
    print_land(&read);
    print_fed(&read);
    print_offers(&read);
    print_sold(&read);
    print_years(&read);
    print_cut(&worlds, &asked);
    print_carried(&read);
    print_reach(&read);
    let sound = print_checks(&worlds, &asked);
    println!("\ntook {:.0} s", started.elapsed().as_secs_f64());
    if sound {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
