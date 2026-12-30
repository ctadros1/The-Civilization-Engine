//! Diagnostic (scratch, never merged): a field ledger. Founding bands of 125 sow too little and
//! starve where bands of 50 do not. This lives one founding band from 1 March of year 1 to the
//! close of the sowing window of year 2 and prints, month by month, what its hours at the fields
//! bought and what kept each household, each day, from marking out new ground. It only reads: all
//! it asks of the world it asks through `&Sim`.
//!
//! It tells besides what days lived by household claimed of what they wanted (`dealt`), people's
//! hours by what they did beside the hours those days wanted, and ground sown with each piece of
//! ground counted once.
//!
//! And of the time those days had to share it tells, by the part of the day, what was not lived and
//! why (`dealt.unlived`; lines `LIMIT`, `UNLIVED`, `ENDED` and `OPEN`), and by either way of living
//! the hours in which nobody did anything (`NOBODY'S`).
//! In the month of the founding `NOBODY'S` holds the six hours before the first morning.
//!
//! For ground still lacked out of the season (`claude/autumn-ground`) it tells besides, month by
//! month: whose people worked at fields on the days the ground at the hearth could be worked, by
//! what the day was to their household, beside the hours that household plans by (`FIELDS`); capable
//! adults a head (`HANDS`); the fuel in store and the water fetched (`STORE`); and the hours of
//! making by what was made, cooking among it (`MADE`). Last it prints the digest of each saved
//! section (`DIGEST`), to be held against another build's. What `arc` tells is not told here:
//! roofs, ground lapsed or left unsown, deaths. Made for the branch that lets a reading hear the
//! work at fields: it does not compile against an earlier one.
//!
//! `field_ledger -- [seed] [band] [household|minute] [size]`
//!
//! The world is the one `civ-host arc --groups 1 --band <band> --size <size> --seed <seed>
//! --identity 07...07` makes, lived as `arc` lives it (`--detailed` for `minute`).
//!
//! By household a day is lived at the midnight it begins, so its gates are asked just after: of the
//! people as that midnight left them, of the ground and seed as the day before did (with the
//! midnight's own work on the fields done) and of the weather that midnight brought. By the minute
//! they are asked at the midnight before the day is lived. The day of the founding, from six in the
//! morning, is lived by the minute either way.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::thread;

use civ_agents::farm::{self, FarmView, Site};
use civ_agents::history::{Cause, Reason};
use civ_agents::ledger::{self, FieldWork};
use civ_agents::params::{Behavior, GoodUse, interpolate};
use civ_agents::person::{fuel_kg, stock_kcal};
use civ_agents::population::{
    CLAIMS, DAY_PARTS, Dealt, LOSSES, PREPARING_EARLIER, PREPARING_ON, TimeUse, WISHES, cell_of,
    home_hearth,
};
use civ_content::ContentRegistry;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{PermanentId, SimTime};
use civ_land::{CropParams, Field, FieldStage, FieldTask, RectCm, Unworkable};
use civ_sim::{Mode, NewWorld, Rules, Sim, persist};
use civ_world::nav::TravelField;
use commons_persist::{SaveDir, SaveKind, SectionTag, SnapshotReader};

const IDENTITY: u8 = 7;
/// Seed or hours enough that no gate refuses for want of them.
const MANY: f64 = 1e12;
/// Kinds of ground by the clearing it needs: none, some, and all of it woodland's.
const KINDS: [&str; 3] = ["open", "mixed", "woodland"];
/// Contradictions shown in full.
const SHOWN: usize = 10;

#[derive(Clone, Copy)]
struct Asked {
    seed: u64,
    band: u32,
    by_household: bool,
    size: u32,
    groups: u32,
    identity: u8,
}

/// What a household's day was, as to new ground: the first of these that holds of it, but that a
/// day on which it marked a new field out is `Begun` whatever its gates said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Enough,
    Seed,
    SeedStanding,
    Labour,
    NoSite,
    Weather,
    Idle,
    HeldFirst,
    Begun,
}

const STATES: [(State, &str); 9] = [
    (State::Enough, "has enough ground"),
    (State::Seed, "refused for seed"),
    (
        State::SeedStanding,
        "refused for seed, only for a standing crop's",
    ),
    (State::Labour, "refused for labour"),
    (State::NoSite, "no site found"),
    (State::Weather, "wet, snow or frozen"),
    (State::Idle, "wanted and free, nothing begun"),
    (
        State::HeldFirst,
        "wanted and free, ground it holds comes first",
    ),
    (State::Begun, "begun"),
];

/// A household as a day opens.
#[derive(Clone)]
struct Home {
    id: PermanentId,
    at: (f32, f32),
    settlement: Option<PermanentId>,
    members: usize,
    /// Its people's hands, as so many capable adults.
    capable: f64,
    labour_per_day: f64,
    seed_kg: f64,
    food_kcal: f64,
    /// Fuel in store, kilograms of firewood by heat.
    fuel_kg: f64,
}

/// The households and every field, as a day opens.
#[derive(Clone)]
struct Standing {
    homes: Vec<Home>,
    fields: Vec<Field>,
}

/// The ground a household chooses new fields from: walks from its hearth, and the cells in reach a
/// field could be broken on.
struct Ground {
    reach: TravelField,
    cells: Vec<(u32, f32)>,
}

/// What a household's day said of new ground.
struct Gate {
    state: State,
    /// Refused for seed, and it would have been for labour too.
    both: bool,
    /// Refused for labour only by the clearing the site needs.
    dear: bool,
    weather: Option<Unworkable>,
    beyond_walk: Vec<PermanentId>,
    near_enough: bool,
    /// The gates taken one by one say what `wants_new_field` says.
    agrees: bool,
    /// The same with the seed line asked only in the window.
    agrees_in_window_only: bool,
    ground: PermanentId,
}

struct Gates {
    of: BTreeMap<PermanentId, Gate>,
    grounds: BTreeMap<PermanentId, Ground>,
    /// The ground at the first hearth cannot be worked this day.
    shut: bool,
}

/// Households on days the ground at the first hearth could be worked, all in one state: their
/// number, their people, their hands as so many capable adults, the hours they plan by, and the
/// hours of a capable adult's work their people gave at fields, their own or for hire, and of those
/// what went into preparing ground.
#[derive(Clone, Copy, Default)]
struct AtFields {
    homes: u32,
    people: f64,
    capable: f64,
    plan_h: f64,
    hours: f64,
    prepare_h: f64,
}

impl AtFields {
    fn add(&mut self, o: &AtFields) {
        self.homes += o.homes;
        self.people += o.people;
        self.capable += o.capable;
        self.plan_h += o.plan_h;
        self.hours += o.hours;
        self.prepare_h += o.prepare_h;
    }

    /// Its sums, for whoever adds months, and the same a head and a capable adult.
    fn words(&self) -> String {
        let of = |x: f64, by: f64| if by > 0.0 { x / by } else { 0.0 };
        format!(
            "{} household-days, {:.0} person-days, {:.2} capable, planned {:.2} h, worked {:.2} h, \
             preparing {:.2} h; a head {:.2} h of {:.2} planned, a capable adult {:.2}",
            self.homes,
            self.people,
            self.capable,
            self.plan_h,
            self.hours,
            self.prepare_h,
            of(self.hours, self.people),
            of(self.plan_h, self.people),
            of(self.hours, self.capable)
        )
    }
}

/// What was counted over some days.
#[derive(Clone, Default)]
struct Tally {
    days: u32,
    shut_days: u32,
    people_days: f64,
    home_days: u32,
    /// Hours of a capable adult's work the engine counts: preparing, and all field work.
    prepare_h: f64,
    field_h: f64,
    /// People's hours: building, all work, walking, and walking for field work.
    build_h: f64,
    work_h: f64,
    walk_h: f64,
    walk_farm_h: f64,
    /// Preparing as counted at the fields, the same with clearing left out, and of the first what
    /// went into ground not yet broken.
    counted_h: f64,
    counted_bare_h: f64,
    breaking_h: f64,
    /// Hectares, by kind of ground.
    marked: [f64; 3],
    broken: [f64; 3],
    prepared: [f64; 3],
    sown: [f64; 3],
    walks: [Vec<f64>; 3],
    states: [u32; STATES.len()],
    both: u32,
    dear: u32,
    weather: [u32; 3],
    /// People's own hours, walks included, by behaviour in [`Behavior::ALL`] order.
    own_h: Vec<f64>,
    /// What days lived by household wanted and were dealt.
    dealt: Dealt,
    /// Work at fields on the days of `days` that were not `shut_days`, by the state of the household
    /// whose people gave it, and all of it on any day, from whoever it was.
    at_fields: [AtFields; STATES.len()],
    heard_h: f64,
    /// Capable adults, summed over the days, and litres of water drawn.
    capable_days: f64,
    water_l: f64,
    /// People's hours of making, by the activity's place in the catalogue.
    made_h: BTreeMap<u16, f64>,
}

/// What was counted between `before` and `now`.
fn dealt_since(before: &Dealt, now: &Dealt) -> Dealt {
    let mut d = now.clone();
    for k in 0..CLAIMS.len() {
        for w in 0..WISHES.len() {
            d.parts[k][w] -= before.parts[k][w];
            d.wanted[k][w] -= before.wanted[k][w];
            d.variance[k][w] -= before.variance[k][w];
            d.dealt[k][w] -= before.dealt[k][w];
        }
    }
    d.laid -= before.laid;
    d.to_share -= before.to_share;
    d.lived -= before.lived;
    for (a, b) in d.want_min.iter_mut().zip(before.want_min) {
        *a -= b;
    }
    d.unlived = now.unlived.since(&before.unlived);
    d
}

fn add_dealt(to: &mut Dealt, o: &Dealt) {
    for k in 0..CLAIMS.len() {
        for w in 0..WISHES.len() {
            to.parts[k][w] += o.parts[k][w];
            to.wanted[k][w] += o.wanted[k][w];
            to.variance[k][w] += o.variance[k][w];
            to.dealt[k][w] += o.dealt[k][w];
        }
    }
    to.laid += o.laid;
    to.to_share += o.to_share;
    to.lived += o.lived;
    for (a, b) in to.want_min.iter_mut().zip(o.want_min) {
        *a += b;
    }
    to.unlived.add(&o.unlived);
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.days += o.days;
        self.shut_days += o.shut_days;
        self.people_days += o.people_days;
        self.home_days += o.home_days;
        self.prepare_h += o.prepare_h;
        self.field_h += o.field_h;
        self.build_h += o.build_h;
        self.work_h += o.work_h;
        self.walk_h += o.walk_h;
        self.walk_farm_h += o.walk_farm_h;
        self.counted_h += o.counted_h;
        self.counted_bare_h += o.counted_bare_h;
        self.breaking_h += o.breaking_h;
        for k in 0..KINDS.len() {
            self.marked[k] += o.marked[k];
            self.broken[k] += o.broken[k];
            self.prepared[k] += o.prepared[k];
            self.sown[k] += o.sown[k];
            self.walks[k].extend_from_slice(&o.walks[k]);
            self.weather[k] += o.weather[k];
        }
        for (a, b) in self.states.iter_mut().zip(o.states) {
            *a += b;
        }
        self.both += o.both;
        self.dear += o.dear;
        self.own_h.resize(Behavior::ALL.len(), 0.0);
        for (a, b) in self.own_h.iter_mut().zip(&o.own_h) {
            *a += b;
        }
        add_dealt(&mut self.dealt, &o.dealt);
        for (a, b) in self.at_fields.iter_mut().zip(&o.at_fields) {
            a.add(b);
        }
        self.heard_h += o.heard_h;
        self.capable_days += o.capable_days;
        self.water_l += o.water_l;
        for (&def, h) in &o.made_h {
            *self.made_h.entry(def).or_default() += h;
        }
    }

    /// Work at fields by the household's state, hands, water, and what was made.
    fn print_autumn(&self, rules: &Rules) {
        let n = self.people();
        println!(
            "   HANDS capable adults a head {:.4}: {:.2} days of one over {:.0} person-days",
            self.capable_days / self.people_days.max(1e-9),
            self.capable_days,
            self.people_days
        );
        let mut all = AtFields::default();
        let each = STATES.iter().zip(&self.at_fields);
        let open_days = self.days - self.shut_days;
        for ((_, name), at) in each.filter(|(_, at)| at.homes > 0) {
            println!("   FIELDS on {open_days} days, {name}: {}", at.words());
            all.add(at);
        }
        println!("   FIELDS on {open_days} days, all: {}", all.words());
        println!(
            "   WATER fetched {:.1} l over {:.0} person-days, {:.2} a head a day",
            self.water_l,
            self.people_days,
            self.water_l / self.people_days.max(1e-9)
        );
        let (mut food_h, mut other_h) = (0.0, 0.0);
        let mut by = Vec::new();
        for (&def, &h) in &self.made_h {
            let Some(a) = rules.catalog.activities.get(usize::from(def)) else {
                continue;
            };
            let makes = a.recipe.and_then(|i| rules.catalog.recipes.get(i));
            let goods = &rules.catalog.goods;
            let of_food = |&(g, _): &(usize, f64)| goods[g].purpose == GoodUse::Food;
            let food = makes.is_some_and(|m| m.outputs.iter().any(of_food));
            *(if food { &mut food_h } else { &mut other_h }) += h;
            let name = a.id.rsplit('/').next().unwrap_or(&a.id);
            by.push(format!("{name} {:.3}", h / n));
        }
        println!(
            "   MADE hours a head: food {:.3}, other things {:.3} ({}); a dish's own cooking takes \
             its wood and nobody's time",
            food_h / n,
            other_h / n,
            by.join(", ")
        );
    }

    /// The claims wanted and dealt by how much of one was wanted, and people's hours by what they
    /// did beside the hours the days lived by household wanted of it.
    fn print_dealt(&self) {
        let (n, d) = (self.people(), &self.dealt);
        if d.to_share <= 0.0 {
            println!("   no day lived by household");
        } else {
            println!(
                "   minutes lived over minutes to share: {:.3} ({:.0} of {:.0} h); fields laid {}",
                d.lived / d.to_share,
                d.lived / 60.0,
                d.to_share / 60.0,
                d.laid
            );
        }
        for (k, of) in CLAIMS.iter().enumerate() {
            for (w, size) in WISHES.iter().enumerate() {
                if d.parts[k][w] > 0 {
                    println!(
                        "   CLAIMS {of}, {size}: dealt {} of {:.2} wanted, {:.2} of it, in {} \
                         parts of a day; variance {:.3}",
                        d.dealt[k][w],
                        d.wanted[k][w],
                        f64::from(d.dealt[k][w]) / d.wanted[k][w].max(1e-9),
                        d.parts[k][w],
                        d.variance[k][w]
                    );
                }
            }
        }
        let hours: Vec<String> = Behavior::ALL
            .iter()
            .zip(&self.own_h)
            .zip(&d.want_min)
            .map(|((b, own), want)| (b.name(), own / n, want / 60.0 / n))
            .filter(|&(_, own, want)| own.max(want) >= 0.05)
            .map(|(name, own, want)| {
                if d.to_share > 0.0 {
                    format!("{name} {own:.1} (wanted {want:.1})")
                } else {
                    format!("{name} {own:.1}")
                }
            })
            .collect();
        println!(
            "   HOURS a head, people's own with their walks: {}",
            hours.join(", ")
        );
        println!(
            "   NOBODY'S hours a head, in which nobody did anything: {:.3} of {}",
            24.0 * f64::from(self.days) - self.own_h.iter().sum::<f64>() / n,
            24 * self.days
        );
        if d.to_share > 0.0 {
            self.print_unlived();
        }
    }

    /// What of the time to share in days lived by household was not lived, and why, in hours a head
    /// with the walks, by the part of the day.
    fn print_unlived(&self) {
        let (n, d) = (self.people(), &self.dealt);
        let u = &d.unlived;
        let h = |minutes: f64| minutes / 60.0 / n;
        let sum = |of: &[f64]| h(of.iter().sum::<f64>());
        for (p, part) in DAY_PARTS.iter().enumerate() {
            println!(
                "   LIMIT {part}: to share {:.3}, nothing to choose {:.3}",
                h(u.to_share[p]),
                h(u.no_choice[p])
            );
            println!(
                "   LIMIT {part}, cut and given to nobody: {}",
                by_behaviour(&u.cut[p], n)
            );
            println!(
                "   LIMIT {part}, shared among the rest: {}",
                by_behaviour(&u.passed[p], n)
            );
            for (how, by) in LOSSES.iter().zip(&u.lost[p]) {
                if by.iter().any(|&m| m != 0.0) {
                    println!("   UNLIVED {part}, {how}: {}", by_behaviour(by, n));
                }
            }
            for (t, task) in FieldTask::ALL.iter().enumerate() {
                if u.ended[p][t] == 0 {
                    continue;
                }
                let unused: Vec<String> = PREPARING_EARLIER
                    .iter()
                    .zip(&u.unused[p][t])
                    .map(|(stood, &m)| format!("{stood} {:.3}", h(m)))
                    .collect();
                println!(
                    "   ENDED {part}, {}: {} times, left over {:.3}, unused {:.3} ({})",
                    task.name(),
                    u.ended[p][t],
                    h(u.freed[p][t]),
                    sum(&u.unused[p][t]),
                    unused.join("; ")
                );
            }
            for (g, ground) in PREPARING_ON.iter().enumerate() {
                if u.open[p][g] > 0 {
                    println!(
                        "   OPEN {part}, preparing {ground}: in {} parts of a day, scored at or below \
                         nought in {}",
                        u.open[p][g], u.worthless[p][g]
                    );
                }
            }
        }
        // The counts close where what is left over is nothing.
        let (share, lived) = (h(d.to_share), h(d.lived));
        let (wanted, lost) = (sum(&d.want_min), sum(u.lost.as_flattened().as_flattened()));
        let (cut, idle) = (sum(u.cut.as_flattened()), sum(&u.no_choice));
        println!(
            "   UNLIVED all: to share {share:.3}, cut {cut:.3}, nothing to choose {idle:.3}, wanted \
             {wanted:.3}, lived {lived:.3}, lost by its parts {lost:.3}; left over of the time to \
             share {:.3}, of the loss {:.3}",
            share - cut - idle - wanted,
            wanted - lived - lost
        );
    }

    /// People, on a day of these.
    fn people(&self) -> f64 {
        (self.people_days / f64::from(self.days.max(1))).max(1e-9)
    }

    fn print(&self, rules: &Rules) {
        let n = self.people();
        println!(
            "   {} days, {} of them too wet, snowed or frozen at the hearth; {n:.1} people in {:.1} \
             households",
            self.days,
            self.shut_days,
            f64::from(self.home_days) / f64::from(self.days.max(1)),
        );
        println!(
            "   hours a head: preparing {:.1} (all field work {:.1}), as a capable adult's; people's \
             own: building {:.1}, all work {:.1}, walking {:.1} (for the fields {:.1})",
            self.prepare_h / n,
            self.field_h / n,
            self.build_h / n,
            self.work_h / n,
            self.walk_h / n,
            self.walk_farm_h / n,
        );
        println!(
            "   of the preparing, counted at the fields, a head: clearing and breaking new ground {:.1}, \
             preparing broken ground again {:.1}",
            self.breaking_h / n,
            (self.counted_h - self.breaking_h) / n,
        );
        for (name, ha) in [
            ("marked out", &self.marked),
            ("broken", &self.broken),
            ("prepared", &self.prepared),
            ("sown", &self.sown),
        ] {
            println!("   {name:11} {}", by_kind(ha, n));
        }
        let walks: Vec<String> = KINDS
            .iter()
            .zip(&self.walks)
            .map(|(k, w)| {
                let m = median(w).map_or_else(|| "-".to_owned(), |m| format!("{m:.1}"));
                format!("{k} {m} ({} fields)", w.len())
            })
            .collect();
        println!(
            "   median walk to ground marked out, minutes: {}",
            walks.join(", ")
        );
        println!("   household-days ({}):", self.home_days);
        for (i, (state, name)) in STATES.iter().enumerate() {
            let count = self.states[i];
            let more = match state {
                State::Seed => format!("; for labour too {}", self.both),
                State::Labour => {
                    format!("; only for the clearing the site needs {}", self.dear)
                }
                State::Weather => format!(
                    "; wet {}, snow {}, frozen {}",
                    self.weather[0], self.weather[1], self.weather[2]
                ),
                _ => String::new(),
            };
            println!(
                "     {name:46} {count:6} {:5.1} %{more}",
                100.0 * f64::from(count) / f64::from(self.home_days.max(1))
            );
        }
        let free: u32 = STATES
            .iter()
            .zip(self.states)
            .filter(|((s, _), _)| matches!(s, State::Idle | State::HeldFirst | State::Begun))
            .map(|(_, n)| n)
            .sum();
        println!(
            "     so of {free} household-days wanted and free, a field was begun on {}",
            self.states[STATES.len() - 1]
        );
        let of = |state: State| {
            let mut all = STATES.iter().zip(self.states);
            all.find(|((s, _), _)| *s == state).map_or(0, |(_, n)| n)
        };
        let (begun, idle) = (of(State::Begun), of(State::Idle));
        println!(
            "     begun over begun and nothing begun: {:.1} % ({begun} of {})",
            100.0 * f64::from(begun) / f64::from((begun + idle).max(1)),
            begun + idle
        );
        self.print_dealt();
        self.print_autumn(rules);
    }

    /// What breaking new ground took, where any was finished: the hours put into ground not yet
    /// broken (what lies part-broken with it) over the hectares broken.
    fn breaking_words(&self) -> String {
        let broken: f64 = self.broken.iter().sum();
        if broken <= 0.0 {
            return format!("{:.0} h of breaking, no ground broken", self.breaking_h);
        }
        format!(
            "{:.0} h of clearing and breaking, part-broken ground's among them, for {broken:.2} ha \
             broken: {:.0} h a hectare",
            self.breaking_h,
            self.breaking_h / broken
        )
    }
}

/// Hours a head of `n` people of `minutes` by behaviour: their sum, then each that is anything.
fn by_behaviour(minutes: &[f64], n: f64) -> String {
    let h = |m: f64| m / 60.0 / n;
    let each: Vec<String> = Behavior::ALL
        .iter()
        .zip(minutes)
        .map(|(b, &m)| (b.name(), h(m)))
        .filter(|&(_, hours)| hours.abs() >= 0.0005)
        .map(|(name, hours)| format!("{name} {hours:.3}"))
        .collect();
    let all = h(minutes.iter().sum::<f64>());
    format!("{all:.3} ({})", each.join(", "))
}

/// Hectares by kind of ground, their sum, and that a head of `n` people.
fn by_kind(ha: &[f64; 3], n: f64) -> String {
    let all: f64 = ha.iter().sum();
    format!(
        "{all:7.2} ha ({:.3} a head): open {:.2}, mixed {:.2}, woodland {:.2}",
        all / n,
        ha[0],
        ha[1],
        ha[2]
    )
}

fn median(of: &[f64]) -> Option<f64> {
    let mut of = of.to_vec();
    of.sort_by(f64::total_cmp);
    of.get(of.len() / 2).copied()
}

fn verdict(ok: bool) -> &'static str {
    if ok { "PASS" } else { "FAIL" }
}

/// The crop the content's households grow.
fn crop_of(rules: &Rules) -> &CropParams {
    &rules.catalog.crops[rules.people.farm.crop]
}

/// The most clearing any arable ground needs, person-hours a hectare: woodland's.
fn woodland_h(rules: &Rules) -> f64 {
    let arable = rules.land.habitats.iter().filter(|h| h.arable);
    arable.map(|h| h.clear_h_per_ha).fold(0.0, f64::max)
}

/// Which of [`KINDS`] ground is that needs `clear` hours a hectare of clearing.
fn kind(clear: f64, woodland: f64) -> usize {
    if clear <= 0.0 {
        0
    } else if clear + 0.5 >= woodland {
        2
    } else {
        1
    }
}

/// Ground under every crop, as `arc` reads it, hectares.
fn sown_ha(rules: &Rules, fields: &[Field]) -> f64 {
    let crops = rules.catalog.crops.iter().enumerate();
    crops
        .map(|(ci, crop)| farm::sown_ha(fields.iter(), crop, ci))
        .sum()
}

/// The same with each piece of ground counted once: of fields on the very same rectangle, the one
/// most sown.
fn sown_once_ha(rules: &Rules, fields: &[Field]) -> f64 {
    let mut most: BTreeMap<(i32, i32, i32, i32), f64> = BTreeMap::new();
    for f in fields {
        let ci = usize::from(f.crop);
        if let Some(crop) = rules.catalog.crops.get(ci) {
            let ha = farm::sown_ha(std::iter::once(f), crop, ci);
            let r = f.rect;
            let held = most.entry((r.x, r.y, r.w, r.h)).or_default();
            *held = held.max(ha);
        }
    }
    most.values().sum()
}

fn make(content: &ContentRegistry, asked: Asked) -> Result<Sim, String> {
    let request = NewWorld {
        name: format!("Run {}", asked.seed),
        seed: asked.seed,
        preset_id: content.default_preset().id.clone(),
        size_cells: asked.size,
        band_size: asked.band,
        neighbours: vec![asked.band; asked.groups.saturating_sub(1) as usize],
        neighbours_known: false,
        start_id: String::new(),
        cultures: Vec::new(),
        regime_id: String::new(),
    };
    let mut sim = Sim::create_for_tests(&request, content, [asked.identity; 16])
        .map_err(|e| format!("{e:?}"))?;
    if let Some(problem) = sim.founding_problem() {
        return Err(format!("the band could not settle: {problem}"));
    }
    // As `arc` lives: a skip by household, or a speed lived by the minute.
    if asked.by_household {
        let _ = sim.begin_skip();
    } else if Mode::of_speed(sim.speed()) != Mode::Detailed {
        sim.set_speed(1.0).map_err(|e| format!("{e:?}"))?;
    }
    Ok(sim)
}

/// The day index on which the sowing window of the second year closes: the last read.
fn last_day(rules: &Rules) -> i64 {
    DAYS_PER_YEAR + i64::from(crop_of(rules).sow_until_day)
}

/// The digest of every section of `sim`'s save but the header, which keeps the wall clock.
fn digests(sim: &mut Sim) -> Result<Vec<(SectionTag, u32, u64)>, String> {
    let folder = tempfile::tempdir().map_err(|e| format!("{e:?}"))?;
    let dir =
        SaveDir::create(folder.path(), civ_schema::SAVE_EXTENSION).map_err(|e| format!("{e:?}"))?;
    let path = persist::save(sim, &dir, SaveKind::Manual, "ledger")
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

/// Lives `sim` on to where its next day is read: midnight, but that by household the day of the
/// founding stops a minute short of it, as at that midnight the next day is lived whole.
fn step(sim: &mut Sim, by_household: bool) -> Result<(), String> {
    let into = sim.now().minute_of_day();
    let lived = if by_household && founding_day(sim) {
        sim.advance_minutes(MINUTES_PER_DAY - 1 - into)
    } else {
        sim.advance_to_midnight()
    };
    lived.map(|_| ()).map_err(|e| format!("{e:?}"))
}

/// Whether the clock stands within the day of the founding, which begins in the morning.
fn founding_day(sim: &Sim) -> bool {
    let into = sim.now().minute_of_day();
    into != 0 && into != MINUTES_PER_DAY - 1
}

/// Whether every day to `last` is lived: by household it is once its own midnight is.
fn over(sim: &Sim, by_household: bool, last: i64) -> bool {
    let day = sim.now().day_index();
    if by_household {
        day >= last
    } else {
        day > last
    }
}

/// The same world lived the same days with nothing read of it, and its digests.
fn unread(content: &ContentRegistry, asked: Asked) -> Result<Vec<(SectionTag, u32, u64)>, String> {
    let mut sim = make(content, asked)?;
    let last = last_day(sim.rules());
    while !over(&sim, asked.by_household, last) {
        step(&mut sim, asked.by_household)?;
    }
    digests(&mut sim)
}

fn standing(sim: &Sim) -> Standing {
    let (now, rules, people) = (sim.now(), sim.rules(), sim.people());
    let (params, goods) = (&rules.people, &rules.catalog.goods);
    let seed_good = crop_of(rules).seed_good;
    let households = people.households.iter().map(|(_, h)| h);
    let homes = households
        .filter(|h| !h.members.is_empty())
        .map(|h| {
            let stores = h.stores_by_hearth(now, goods, &home_hearth(params, h.members.len()));
            let capable: f64 = h
                .members
                .iter()
                .filter_map(|&m| people.person(m))
                .map(|p| interpolate(&params.capacity_by_age, p.age_years(now)))
                .sum();
            Home {
                id: h.id,
                at: h.home,
                settlement: h.settlement,
                members: h.members.len(),
                capable,
                labour_per_day: capable * params.farm.work_hours_per_day,
                seed_kg: stores.get(seed_good).copied().unwrap_or(0.0).max(0.0),
                food_kcal: stock_kcal(&stores, goods),
                fuel_kg: fuel_kg(&stores, goods),
            }
        })
        .collect();
    Standing {
        homes,
        fields: sim.land().fields.clone(),
    }
}

impl Standing {
    fn of(&self, household: PermanentId) -> Vec<&Field> {
        let all = self.fields.iter();
        all.filter(|f| f.household == household).collect()
    }

    /// As a household-resolved `day` finds it. Its people, their labour, their homes and whose
    /// each field is are `closing`'s: births, deaths, new households and the land's changing hands
    /// come at the midnight, before the day is lived. The midnight's own work on the fields is done
    /// (a prepared field's window closing, a crop lost), and in the window the seed is what a
    /// household set aside from its grain or borrowed at the midnight, read back from what
    /// `closing` holds and the day sowed.
    fn at_midnight(&self, rules: &Rules, closing: &Standing, day: i64) -> Standing {
        let crop = crop_of(rules);
        let ci = rules.people.farm.crop;
        let midnight = SimTime::from_minutes(day * MINUTES_PER_DAY);
        let worked_by: BTreeMap<PermanentId, PermanentId> =
            closing.fields.iter().map(|f| (f.id, f.household)).collect();
        let mut fields = self.fields.clone();
        fields.retain(|f| worked_by.contains_key(&f.id));
        for f in &mut fields {
            if let Some(&household) = worked_by.get(&f.id) {
                f.household = household;
            }
            if let Some(c) = rules.catalog.crops.get(usize::from(f.crop)) {
                let _ = f.new_day(c, day, midnight, 0.0);
            }
        }
        let sown = |of: &[Field], household: PermanentId| {
            farm::sown_ha(of.iter().filter(|f| f.household == household), crop, ci)
        };
        let mut homes = closing.homes.clone();
        for h in &mut homes {
            let went = (sown(&closing.fields, h.id) - sown(&fields, h.id)).max(0.0);
            let could = h.seed_kg + went * crop.seed_kg_per_ha;
            h.seed_kg = match self.homes.iter().find(|x| x.id == h.id) {
                Some(before) if crop.can_prepare(day) => before.seed_kg.max(could),
                Some(before) => before.seed_kg,
                None => could,
            };
        }
        Standing { homes, fields }
    }
}

/// What `home` knows of its farming on `day`, as `Population::decide` puts it together, holding
/// `fields`. What only the worth of work already sown, of a harvest more, or of dung reads is left
/// out: no gate on new ground, and no choice between fields to prepare, does.
fn view<'a>(
    rules: &'a Rules,
    fields: Vec<&'a Field>,
    home: &Home,
    (beyond_walk, near_enough): (Vec<PermanentId>, bool),
    workable_share: f64,
    day: i64,
) -> FarmView<'a> {
    let (crop, params) = (crop_of(rules), &rules.people);
    let grain = rules.catalog.goods.get(crop.good);
    let kcal_per_kg = grain.map_or(0.0, |g| g.kcal_per_kg);
    let still_worked = |f: &&Field| {
        f.reserved.is_none() || matches!(f.stage, FieldStage::Sown | FieldStage::Reaped)
    };
    FarmView {
        crop,
        kcal_per_kg,
        fields: fields.into_iter().filter(still_worked).collect(),
        beyond_walk,
        near_enough,
        day,
        labour_per_day: home.labour_per_day,
        seed_kg: home.seed_kg,
        room: 1.0,
        need_kg: farm::need_grain_kg(home.members.max(1), params, kcal_per_kg),
        plan_yield_share: params.farm.plan_yield_share,
        workable_share,
        peak_ratio: params.farm.peak_work_hours_per_day / params.farm.work_hours_per_day.max(1e-9),
        climatology: None,
        manuring: None,
        carry_kg: params.household.carry_kg,
        carry_load_min: params.farm.carry_load_min,
    }
}

/// Whether the engine asks, out of the window, for seed for the ground under a standing crop when new
/// ground is marked out: of a household short of ground, with hands enough, whose one field is under
/// a crop and whose seed is for the new ground alone. (`claude/autumn-ground` stops asking for it in
/// its seed line.)
fn charged_for_standing(view: &FarmView, ha: f64, clear: f64) -> bool {
    let mut standing = view.fields.iter().filter(|f| f.stage == FieldStage::Sown);
    let Some(&field) = standing.next() else {
        return false;
    };
    let mut v = view.clone();
    (v.fields, v.beyond_walk) = (vec![field], Vec::new());
    (v.need_kg, v.labour_per_day) = (MANY, MANY);
    v.seed_kg = ha * v.crop.seed_kg_per_ha;
    !v.wants_new_field(ha, clear)
}

/// The gate that keeps a household from marking out `ha` of new ground needing `clear` hours a
/// hectare of clearing, if one does, and whether, refused for seed, it is short of labour too. Each
/// gate is the engine's own `wants_new_field`, asked with the other's want met: seed, as the engine
/// asks it, before labour. Out of the window, where the seed of the ground under a standing crop is
/// asked for as well ([`charged_for_standing`]), one that it alone held back wants the ground given
/// that seed. `seed_all_year` false asks for seed in the window only, which is wrong: it is there to
/// see the check fail.
fn refusal(view: &FarmView, ha: f64, clear: f64, seed_all_year: bool) -> Option<(State, bool)> {
    let wants = |seed_kg: f64, labour_per_day: f64| {
        let mut v = view.clone();
        (v.seed_kg, v.labour_per_day) = (seed_kg, labour_per_day);
        v.wants_new_field(ha, clear)
    };
    let in_window = view.crop.can_prepare(view.day);
    if !wants(MANY, MANY) {
        return Some((State::Enough, false));
    }
    if (in_window || seed_all_year) && !wants(view.seed_kg, MANY) {
        let sown = view.fields.iter().filter(|f| f.stage == FieldStage::Sown);
        let standing_kg = sown.map(|f| f.area_ha()).sum::<f64>() * view.crop.seed_kg_per_ha;
        if !in_window
            && charged_for_standing(view, ha, clear)
            && wants(view.seed_kg + standing_kg, view.labour_per_day)
        {
            return Some((State::SeedStanding, false));
        }
        return Some((State::Seed, !wants(MANY, view.labour_per_day)));
    }
    if !wants(MANY, view.labour_per_day) {
        return Some((State::Labour, false));
    }
    None
}

/// The share of the sowing window's days the ground can usually be worked.
fn workable_share(sim: &Sim) -> f64 {
    let share = &sim.land().climatology.workable_share;
    let ci = sim.rules().people.farm.crop;
    share.get(ci).copied().unwrap_or(1.0)
}

/// Walks from `origin`, as far as the household's decisions plan, and the ground in a field's walk.
fn ground(sim: &Sim, origin: (f32, f32)) -> Ground {
    let (map, nav, land, rules) = (sim.map(), sim.nav(), sim.land(), sim.rules());
    let walks = rules.catalog.activities.iter().map(|a| a.max_walk_minutes);
    let most_s = (f64::from(walks.max().unwrap_or(60)) * 60.0 * 1.2) as f32;
    let reach = nav.travel_field(&map.elevation, cell_of(map, origin), most_s, &|c| {
        land.wear.factor(c)
    });
    let cells = farm::breakable_in_reach(map, nav, land, &rules.land, &reach, &rules.people);
    Ground { reach, cells }
}

/// Minutes' walk to `rect` by `reach`.
fn walk_min(sim: &Sim, reach: &TravelField, rect: &RectCm) -> Option<f64> {
    let cell = cell_of(sim.map(), rect.centre_m());
    reach.seconds_to(cell).map(|s| f64::from(s) / 60.0)
}

/// The hearth `home` plans its walks from: its settlement's, or its own.
fn hearth(sim: &Sim, home: &Home) -> (PermanentId, (f32, f32)) {
    let all = sim.land().settlements.iter();
    all.filter(|s| Some(s.id) == home.settlement)
        .map(|s| (s.id, s.hearth_m))
        .next()
        .unwrap_or((home.id, home.at))
}

/// The ground `home` plans from, worked out in `grounds` if it is not there: the walks from its
/// settlement's hearth, or from its own door where water cuts it off from them, as the engine takes
/// them.
fn ground_of(sim: &Sim, home: &Home, grounds: &mut BTreeMap<PermanentId, Ground>) -> PermanentId {
    let (key, origin) = hearth(sim, home);
    let from = grounds.entry(key).or_insert_with(|| ground(sim, origin));
    let door = cell_of(sim.map(), home.at);
    let flooded = sim.land().flood_depths.get(door).is_some_and(|&d| d > 0.0);
    if key == home.id || flooded || from.reach.seconds_to(door).is_some() {
        return key;
    }
    grounds
        .entry(home.id)
        .or_insert_with(|| ground(sim, home.at));
    home.id
}

/// The one new site `home` is shown on `day`, found by the engine's own search.
fn site(sim: &Sim, home: &Home, from: &Ground, day: i64) -> Option<Site> {
    let rules = sim.rules();
    let settled = |s: Option<PermanentId>| s.is_some() && s == home.settlement;
    let mut homes: Vec<(f32, f32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| x.id == home.id || settled(x.settlement))
        .map(|x| x.home)
        .collect();
    let settlements = sim.land().settlements.iter();
    homes.extend(
        settlements
            .filter(|s| settled(Some(s.id)))
            .map(|s| s.hearth_m),
    );
    let key = [
        sim.meta().seed,
        farm::PURPOSE_SITE,
        home.id.get(),
        day as u64,
    ];
    farm::find_site(
        sim.map(),
        sim.nav(),
        sim.land(),
        &rules.land,
        &from.cells,
        &homes,
        &rules.people,
        crop_of(rules),
        &key,
        home.id,
    )
}

/// What `day` said of new ground to each household of `opening`, by the weather and the ground of
/// `sim` as it stands.
fn gates(sim: &Sim, opening: &Standing, day: i64) -> Gates {
    let (rules, land) = (sim.rules(), sim.land());
    let (crop, params) = (crop_of(rules), &rules.people);
    let field_ha = params.farm.field_m * params.farm.field_m / 10_000.0;
    let share = workable_share(sim);
    let kcal = rules.catalog.goods.get(crop.good);
    let kcal = kcal.map_or(0.0, |g| g.kcal_per_kg);
    let acts = rules.catalog.activities.iter();
    let session_h = acts
        .filter(|a| a.behavior == Behavior::Farm && a.task == Some(FieldTask::Prepare))
        .map(|a| f64::from(a.max_minutes) / 60.0)
        .next()
        .unwrap_or(4.0);
    let unworkable = |r: &RectCm| land.unworkable_at(&rules.land, sim.map(), r.centre_m());
    let weather = |r: &RectCm| {
        unworkable(r).map(|why| match why {
            Unworkable::Wet => Reason::WetGround,
            Unworkable::Snow => Reason::SnowCover,
            Unworkable::Frozen => Reason::FrozenGround,
        })
    };
    let mut grounds: BTreeMap<PermanentId, Ground> = BTreeMap::new();
    let mut of = BTreeMap::new();
    for home in &opening.homes {
        let key = ground_of(sim, home, &mut grounds);
        let from = &grounds[&key];
        let fields = opening.of(home.id);
        let (mut beyond_walk, mut near_ha) = (Vec::new(), 0.0);
        for f in &fields {
            match walk_min(sim, &from.reach, &f.rect) {
                Some(m) if m <= params.farm.max_walk_minutes => near_ha += f.area_ha(),
                _ => beyond_walk.push(f.id),
            }
        }
        let expected = farm::expected_yield_kg_ha(fields.iter().copied(), crop, day);
        let need_ha = farm::need_area_ha(home.members, params, crop, kcal, expected);
        let near_enough = beyond_walk.is_empty() || near_ha >= need_ha;
        let v = view(
            rules,
            fields,
            home,
            (beyond_walk.clone(), near_enough),
            share,
            day,
        );
        let refused = refusal(&v, field_ha, 0.0, true);
        let wants = v.wants_new_field(field_ha, 0.0);
        let mut gate = Gate {
            state: State::Idle,
            both: false,
            dear: false,
            weather: None,
            beyond_walk,
            near_enough,
            agrees: refused.is_none() == wants,
            agrees_in_window_only: refusal(&v, field_ha, 0.0, false).is_none() == wants,
            ground: key,
        };
        if let Some((state, both)) = refused {
            (gate.state, gate.both) = (state, both);
        } else if let Some(s) = site(sim, home, from, day) {
            let walk = |f: &Field| walk_min(sim, &from.reach, &f.rect);
            if let Some(why) = unworkable(&s.rect) {
                (gate.state, gate.weather) = (State::Weather, Some(why));
            } else if !v.wants_new_field(s.rect.area_ha(), s.clear_h_per_ha) {
                (gate.state, gate.dear) = (State::Labour, true);
            } else if !v
                .best(FieldTask::Prepare, session_h, Some(&s), &walk, &weather)
                .is_ok_and(|o| o.field.is_none())
            {
                gate.state = State::HeldFirst;
            }
        } else {
            gate.state = State::NoSite;
        }
        of.insert(home.id, gate);
    }
    let first = land.settlements.first();
    let shut = first.is_some_and(|s| {
        let why = land.unworkable_at(&rules.land, sim.map(), s.hearth_m);
        why.is_some()
    });
    Gates { of, grounds, shut }
}

/// Hours of preparing a field took between two readings: the work on it, ground broken or prepared
/// between them at its full cost. `clearing` false leaves the clearing out of the cost, which is
/// wrong: it is there to see the check fail.
fn preparing_h(before: Option<&Field>, f: &Field, crop: &CropParams, clearing: bool) -> f64 {
    let fallow = before.is_none_or(|b| b.stage == FieldStage::Fallow);
    let broken = before.is_some_and(|b| b.broken);
    let done = before.map_or(0.0, |b| f64::from(b.work_h));
    let now = if f.stage == FieldStage::Fallow {
        f64::from(f.work_h)
    } else {
        0.0
    };
    // Broken ground grown over since takes up no hours.
    if !fallow || (broken && !f.broken) {
        return now;
    }
    if f.stage == FieldStage::Fallow && f.broken == broken {
        return now - done;
    }
    let clear = if clearing {
        f64::from(f.clear_h_per_ha)
    } else {
        0.0
    };
    let whole = if broken {
        crop.prepare_h_per_ha
    } else {
        crop.break_h_per_ha + clear
    };
    whole * f.area_ha() - done + now
}

/// What the reading checks as it goes.
#[derive(Default)]
struct Checks {
    disagree: u32,
    disagree_in_window_only: u32,
    /// Days a household marked a field out, those of them its gates had refused it as the day
    /// opened, and those they refuse asked as the day closes instead.
    begun: u32,
    begun_refused: u32,
    begun_refused_at_close: u32,
    /// Fields marked out by households formed the day they did.
    formed_that_day: u32,
}

/// Each household's hours at each activity that is work, in the season its tallies are in and the
/// one before.
type Made = BTreeMap<PermanentId, (i64, Vec<(u16, f32)>, Vec<(u16, f32)>)>;

fn made_by(sim: &Sim) -> Made {
    let homes = sim.people().households.iter().map(|(_, h)| h);
    homes
        .map(|h| {
            let t = &h.tallies;
            (h.id, (t.season, t.now.hours.clone(), t.last.hours.clone()))
        })
        .collect()
}

/// Hours of making between two readings of the households' tallies, by activity. A season's hours
/// are let go as the season after the next begins, and those of a household that is no more with it.
fn made_since(before: &Made, now: &Made, rules: &Rules) -> BTreeMap<u16, f64> {
    let none = (0, Vec::new(), Vec::new());
    let mut made: BTreeMap<u16, f64> = BTreeMap::new();
    for (id, (season, this, last)) in now {
        let (was_season, was_this, was_last) = before.get(id).unwrap_or(&none);
        // What was already told of the season `s`.
        let told = |s: i64, def: u16| {
            let of = match was_season - s {
                0 => was_this,
                1 => was_last,
                _ => return 0.0,
            };
            let was = of.iter().find(|x| x.0 == def);
            was.map_or(0.0, |x| f64::from(x.1))
        };
        for (s, hours) in [(*season, this), (*season - 1, last)] {
            for &(def, h) in hours {
                let a = rules.catalog.activities.get(usize::from(def));
                if a.is_some_and(|a| a.behavior == Behavior::Make) {
                    *made.entry(def).or_default() += f64::from(h) - told(s, def);
                }
            }
        }
    }
    made
}

/// Counts one lived `day`: `raw` as the day before left the world, `opening` as the day found it.
#[allow(clippy::too_many_arguments)]
fn count_day(
    sim: &Sim,
    day: i64,
    raw: &Standing,
    opening: &Standing,
    closing: &Standing,
    gates: &Gates,
    (time, field_h, dealt): (&TimeUse, &[f64; 7], &Dealt),
    (heard, water_l, made): (&[FieldWork], f64, &Made),
    checks: &mut Checks,
) -> Tally {
    let rules = sim.rules();
    let woodland = woodland_h(rules);
    let share = workable_share(sim);
    let mut t = Tally {
        days: 1,
        shut_days: u32::from(gates.shut),
        people_days: opening.homes.iter().map(|h| h.members as f64).sum(),
        home_days: opening.homes.len() as u32,
        dealt: dealt_since(dealt, &sim.people().dealt),
        capable_days: opening.homes.iter().map(|h| h.capable).sum(),
        water_l: sim.people().water_draws.litres - water_l,
        made_h: made_since(made, &made_by(sim), rules),
        ..Tally::default()
    };
    // Hours: work as `arc` counts it, every activity but these.
    let people = sim.people();
    let not_work = [
        Behavior::Sleep,
        Behavior::Eat,
        Behavior::Socialize,
        Behavior::Rest,
        Behavior::Play,
    ];
    for (i, b) in Behavior::ALL.iter().enumerate() {
        let spent = (people.time_use.work[i] - time.work[i]) / 60.0;
        let walked = (people.time_use.walking_for[i] - time.walking_for[i]) / 60.0;
        t.own_h.push(spent + walked);
        if !not_work.contains(b) {
            t.work_h += spent;
        }
        if *b == Behavior::Build {
            t.build_h += spent;
        }
        if *b == Behavior::Farm {
            t.walk_farm_h += walked;
        }
    }
    t.walk_h = (people.time_use.walking - time.walking) / 60.0;
    for (i, task) in FieldTask::ALL.iter().enumerate() {
        let spent = people.margins.field_h[i] - field_h[i];
        t.field_h += spent;
        if *task == FieldTask::Prepare {
            t.prepare_h += spent;
        }
    }
    // The fields.
    let before: BTreeMap<PermanentId, &Field> = raw.fields.iter().map(|f| (f.id, f)).collect();
    let mut new: BTreeMap<PermanentId, &Field> = BTreeMap::new();
    for f in &closing.fields {
        let Some(crop) = rules.catalog.crops.get(usize::from(f.crop)) else {
            continue;
        };
        let was = before.get(&f.id).copied();
        let k = kind(f64::from(f.clear_h_per_ha), woodland);
        let hours = preparing_h(was, f, crop, true);
        t.counted_h += hours;
        if !was.is_some_and(|b| b.broken) {
            t.breaking_h += hours;
        }
        t.counted_bare_h += preparing_h(was, f, crop, false);
        let stage = was.map_or(FieldStage::Fallow, |b| b.stage);
        if was.is_none() {
            t.marked[k] += f.area_ha();
            let from = gates.of.get(&f.household).map(|g| g.ground);
            let walk = from
                .and_then(|g| gates.grounds.get(&g))
                .and_then(|g| walk_min(sim, &g.reach, &f.rect));
            t.walks[k].extend(walk);
            new.entry(f.household).or_insert(f);
        }
        if f.broken && !was.is_some_and(|b| b.broken) {
            t.broken[k] += f.area_ha();
        }
        let ready = f.stage == FieldStage::Prepared
            || (f.stage == FieldStage::Sown && stage == FieldStage::Fallow);
        if ready && stage != FieldStage::Prepared {
            t.prepared[k] += f.area_ha();
        }
        // Ground is sown as its seed goes in, whichever day the field is finished or its window
        // closes on it.
        let sown = |f: &Field| farm::sown_ha(std::iter::once(f), crop, usize::from(f.crop));
        t.sown[k] += (sown(f) - was.map_or(0.0, sown)).max(0.0);
    }
    // Hours at fields, by the household of whoever gave them.
    let mut gave: BTreeMap<PermanentId, (f64, f64)> = BTreeMap::new();
    for w in heard {
        t.heard_h += w.hours;
        let home = sim.people().person(w.who).map(|p| p.household);
        let of = gave.entry(home.unwrap_or(w.household)).or_default();
        of.0 += w.hours;
        if w.task == FieldTask::Prepare {
            of.1 += w.hours;
        }
    }
    // The households.
    for home in &opening.homes {
        let Some(gate) = gates.of.get(&home.id) else {
            continue;
        };
        checks.disagree += u32::from(!gate.agrees);
        checks.disagree_in_window_only += u32::from(!gate.agrees_in_window_only);
        let mut state = gate.state;
        if let Some(f) = new.remove(&home.id) {
            state = State::Begun;
            checks.begun += 1;
            let walks = || (gate.beyond_walk.clone(), gate.near_enough);
            let (ha, clear) = (f.area_ha(), f64::from(f.clear_h_per_ha));
            let v = view(rules, opening.of(home.id), home, walks(), share, day);
            if let Some((why, _)) = refusal(&v, ha, clear, true) {
                checks.begun_refused += 1;
                if checks.begun_refused as usize <= SHOWN {
                    println!(
                        "   refused and yet begun: household {} on day {day}, {why:?}, {:.1} kg of \
                         seed, {:.1} h a day, {:.2} ha held, clearing {clear:.0} h/ha",
                        home.id,
                        home.seed_kg,
                        home.labour_per_day,
                        v.fields.iter().map(|f| f.area_ha()).sum::<f64>()
                    );
                }
            }
            if let Some(after) = closing.homes.iter().find(|h| h.id == home.id) {
                let v = view(rules, closing.of(home.id), after, walks(), share, day);
                let refused = refusal(&v, ha, clear, true).is_some();
                checks.begun_refused_at_close += u32::from(refused);
            }
        } else {
            t.both += u32::from(gate.both);
            t.dear += u32::from(gate.dear);
            match gate.weather {
                Some(Unworkable::Wet) => t.weather[0] += 1,
                Some(Unworkable::Snow) => t.weather[1] += 1,
                Some(Unworkable::Frozen) => t.weather[2] += 1,
                None => {}
            }
        }
        if let Some(i) = STATES.iter().position(|&(s, _)| s == state) {
            t.states[i] += 1;
            if !gates.shut {
                let (hours, prepare_h) = gave.get(&home.id).copied().unwrap_or_default();
                t.at_fields[i].add(&AtFields {
                    homes: 1,
                    people: home.members as f64,
                    capable: home.capable,
                    plan_h: home.labour_per_day,
                    hours,
                    prepare_h,
                });
            }
        }
    }
    checks.formed_that_day += new.len() as u32;
    t
}

/// Food and seed held as a day opens.
fn held_words(rules: &Rules, s: &Standing) -> String {
    let day_kcal = rules.people.household.daily_kcal_per_person;
    let people: f64 = s.homes.iter().map(|h| h.members as f64).sum();
    let days = |h: &Home| h.food_kcal / (h.members as f64 * day_kcal).max(1.0);
    let each: Vec<f64> = s.homes.iter().map(days).collect();
    let all: f64 = s.homes.iter().map(|h| h.food_kcal).sum();
    let seed: f64 = s.homes.iter().map(|h| h.seed_kg).sum();
    format!(
        "food for {:.0} days (the median household {:.0}; {} of {} households under 30 days); seed \
         {:.1} kg a head, enough for {:.3} ha a head",
        all / (people * day_kcal).max(1.0),
        median(&each).unwrap_or(0.0),
        each.iter().filter(|&&d| d < 30.0).count(),
        each.len(),
        seed / people.max(1.0),
        seed / people.max(1.0) / crop_of(rules).seed_kg_per_ha,
    )
}

/// The fuel in store.
fn print_store(s: &Standing) {
    let people: f64 = s.homes.iter().map(|h| h.members as f64).sum();
    let fuel: f64 = s.homes.iter().map(|h| h.fuel_kg).sum();
    let bare = s.homes.iter().filter(|h| h.fuel_kg < 1.0).count();
    println!(
        "   STORE as it closed, {people:.0} people: fuel {fuel:.1} kg of firewood by heat, {:.2} a \
         head; {bare} of {} households with none",
        fuel / people.max(1.0),
        s.homes.len()
    );
}

/// The ground held: what lies unbroken, what is broken, and what is under crop.
fn print_ground(rules: &Rules, s: &Standing) {
    let woodland = woodland_h(rules);
    let people: f64 = s.homes.iter().map(|h| h.members as f64).sum();
    let mut of = [[0.0f64; 3]; 4];
    for f in &s.fields {
        let k = kind(f64::from(f.clear_h_per_ha), woodland);
        let row = match (f.broken, f.work_h > 0.0) {
            (false, false) => 0,
            (false, true) => 1,
            (true, _) => 2,
        };
        of[row][k] += f.area_ha();
        if f.stage == FieldStage::Sown {
            of[3][k] += f.crop_ha();
        }
    }
    let names = ["marked only", "part-broken", "broken", "(its crop)"];
    for (name, ha) in names.iter().zip(&of) {
        println!("   held, {name:11} {}", by_kind(ha, people.max(1.0)));
    }
    let once = sown_once_ha(rules, &s.fields);
    println!(
        "   under crop, each piece of ground once {once:.2} ha ({:.3} a head)",
        once / people.max(1.0)
    );
}

fn print_founding(sim: &Sim, opening: &Standing) {
    let (map, land, rules) = (sim.map(), sim.land(), sim.rules());
    let woodland = woodland_h(rules);
    let cell_ha = f64::from(map.cell_size_m).powi(2) / 10_000.0;
    for s in &land.settlements {
        let cell = cell_of(map, s.hearth_m);
        let width = map.width as usize;
        println!(
            "hearth of {}: {:.0} m east, {:.0} m south (cell {}, {})",
            s.name,
            s.hearth_m.0,
            s.hearth_m.1,
            cell % width,
            cell / width
        );
        let from = ground(sim, s.hearth_m);
        let mut ha = [0.0f64; 3];
        let mut walks: [Vec<f64>; 3] = Default::default();
        for &(c, secs) in &from.cells {
            let p = land.patches.of_cell(c as usize, map.width);
            let class = land.patches.class.get(p);
            let habitat = class.and_then(|&h| rules.land.habitats.get(usize::from(h)));
            let k = kind(habitat.map_or(0.0, |h| h.clear_h_per_ha), woodland);
            ha[k] += cell_ha;
            walks[k].push(f64::from(secs) / 60.0);
        }
        println!(
            "   arable in a field's walk: open {:.0} ha (median walk {:.1} min), partly wooded {:.0}, \
             woodland {:.0} ha (median walk {:.1} min)",
            ha[0],
            median(&walks[0]).unwrap_or(0.0),
            ha[1],
            ha[2],
            median(&walks[2]).unwrap_or(0.0)
        );
    }
    let (crop, params) = (crop_of(rules), &rules.people);
    let people: usize = opening.homes.iter().map(|h| h.members).sum();
    let grain = rules.catalog.goods.get(crop.good);
    let kcal = grain.map_or(0.0, |g| g.kcal_per_kg);
    println!(
        "{people} people in {} households; clearing woodland {woodland:.0} h/ha, breaking {:.0}, \
         preparing again {:.0}, sowing {:.0}; the kernel plans {:.3} ha a head; the ground can \
         usually be worked on {:.0} % of the window's days",
        opening.homes.len(),
        crop.break_h_per_ha,
        crop.prepare_h_per_ha,
        crop.sow_h_per_ha,
        farm::need_area_ha(1, params, crop, kcal, crop.yield_kg_per_ha),
        100.0 * workable_share(sim)
    );
}

fn month_of(day: i64) -> (i64, u8) {
    let d = SimTime::from_minutes(day * MINUTES_PER_DAY).date();
    (d.year, d.month)
}

const SEASONS: [&str; 4] = [
    "1 March of year 1 to the window's close",
    "the window's close to the first threshing",
    "the first threshing to 28 February",
    "1 March of year 2 to the window's close",
];

/// Lives the world, printing as it goes; gives what the checks need.
fn read(sim: &mut Sim, by_household: bool) -> (Tally, Checks) {
    let rules: Arc<Rules> = sim.rules().clone();
    let crop = crop_of(&rules);
    let last = last_day(&rules);
    let thresh = FieldTask::ALL
        .iter()
        .position(|&t| t == FieldTask::Thresh)
        .unwrap_or(4);
    let mut checks = Checks::default();
    let mut raw = standing(sim);
    print_founding(sim, &raw);
    println!(
        "a household-day is in the first state of its list that holds, but that one on which it marked \
         a field out is begun: the site and the weather are asked only where neither seed nor labour \
         refuses, so 'wet, snow or frozen' is not every day the ground was shut, and 'nothing begun' \
         holds the days light, age, illness or want of the craft kept them from it as well as those \
         they chose other work; this is one world, and a field is 0.25 ha, so a difference under one \
         field a household may be chance"
    );
    let mut held = held_words(&rules, &raw);
    let (mut all, mut month) = (Tally::default(), Tally::default());
    let mut seasons: [Tally; 4] = Default::default();
    let mut under: Option<(i64, u8)> = None;
    // Those living as each year's ground may first be prepared.
    let mut spring_people = 0.0f64;
    // The most ground under crop in each of `arc`'s years, which begin at the first midnight.
    let mut arc_start: Option<i64> = None;
    let mut arc_sown = [0.0f64; 2];
    ledger::listen_at_fields();
    while !over(sim, by_household, last) {
        let time = sim.people().time_use.clone();
        let field_h = sim.people().margins.field_h;
        let dealt = sim.people().dealt.clone();
        let (water_l, made) = (sim.people().water_draws.litres, made_by(sim));
        let (day, lived, closing, opening, asked) = if by_household && !founding_day(sim) {
            let lived = step(sim, true);
            let day = sim.now().day_index();
            let closing = standing(sim);
            let opening = raw.at_midnight(&rules, &closing, day);
            let asked = gates(sim, &opening, day);
            (day, lived, closing, opening, asked)
        } else {
            let day = sim.now().day_index();
            let asked = gates(sim, &raw, day);
            let lived = step(sim, by_household);
            (day, lived, standing(sim), raw.clone(), asked)
        };
        if let Err(e) = lived {
            println!("the world stopped on day {day}: {e}");
            break;
        }
        let heard = ledger::heard_at_fields();
        // A month's end, before the first day of the next is counted.
        if under != Some(month_of(day)) {
            if let Some((y, m)) = under {
                println!("\n== year {y}, month {m}: as it opened, {held}");
                month.print(&rules);
                print_ground(&rules, &raw);
                print_store(&raw);
                held = held_words(&rules, &raw);
                month = Tally::default();
            }
            under = Some(month_of(day));
        }
        if day.rem_euclid(DAYS_PER_YEAR) == i64::from(crop.prepare_from_day) {
            spring_people = opening.homes.iter().map(|h| h.members as f64).sum();
        }
        let t = count_day(
            sim,
            day,
            &raw,
            &opening,
            &closing,
            &asked,
            (&time, &field_h, &dealt),
            (&heard[..], water_l, &made),
            &mut checks,
        );
        let season = if day >= DAYS_PER_YEAR && crop.can_prepare(day) {
            3
        } else if crop.can_prepare(day) {
            0
        } else if field_h[thresh] > 0.0 {
            2
        } else {
            1
        };
        month.add(&t);
        seasons[season].add(&t);
        all.add(&t);
        // The ground under crop, as `arc` takes it: at every midnight after its first.
        let now = sim.now().day_index();
        let sown = sown_ha(&rules, &closing.fields);
        match arc_start {
            _ if sim.now().minute_of_day() != 0 => {}
            None => arc_start = Some(now),
            Some(start) => {
                let year = ((now - start - 1) / DAYS_PER_YEAR) as usize;
                if let Some(most) = arc_sown.get_mut(year) {
                    *most = most.max(sown);
                }
            }
        }
        if day.rem_euclid(DAYS_PER_YEAR) == i64::from(crop.sow_until_day) {
            let people: f64 = closing.homes.iter().map(|h| h.members as f64).sum();
            println!(
                "\n** the sowing window closes, year {}: {sown:.2} ha under crop, {:.3} a head of \
                 {people:.0}, {:.3} of the {spring_people:.0} living as it opened; since the \
                 founding {}",
                day.div_euclid(DAYS_PER_YEAR) + 1,
                sown / people.max(1.0),
                sown / spring_people.max(1.0),
                all.breaking_words()
            );
            print_ground(&rules, &closing);
        }
        raw = closing;
    }
    ledger::stop_listening_at_fields();
    if let Some((y, m)) = under {
        println!("\n== year {y}, month {m} (cut short): as it opened, {held}");
        month.print(&rules);
        print_ground(&rules, &raw);
        print_store(&raw);
    }
    for (name, t) in SEASONS.iter().zip(&seasons) {
        println!("\n== {name}");
        t.print(&rules);
        println!("   {}", t.breaking_words());
    }
    println!(
        "\nARC the most ground under crop: arc's year 1 {:.1} ha, year 2 {:.1} ha",
        arc_sown[0], arc_sown[1]
    );
    (all, checks)
}

fn print_checks(all: &Tally, checks: &Checks) {
    println!("\n== checks");
    let off = |counted: f64| 100.0 * (counted / all.prepare_h.max(1e-9) - 1.0);
    let (whole, bare) = (off(all.counted_h), off(all.counted_bare_h));
    println!(
        "CHECK hours balance: {} ({:.0} h of preparing counted at the fields, {:.0} by the engine: \
         {whole:+.1} %, 5 % allowed)",
        verdict(whole.abs() <= 5.0),
        all.counted_h,
        all.prepare_h
    );
    println!(
        "   (the engine counts a session whole where a field needed less of it: a reading too low is \
         hours given to ground already done)"
    );
    println!(
        "   with clearing left out it is {bare:+.1} %: the check {}",
        if bare.abs() > 5.0 {
            "is seen to fail"
        } else {
            "could NOT be seen to fail here"
        }
    );
    let heard_off = 100.0 * (all.heard_h / all.field_h.max(1e-9) - 1.0);
    println!(
        "CHECK the hours heard at fields are the engine's: {} ({:.1} h heard, {:.1} counted: \
         {heard_off:+.3} %, 0.1 % allowed)",
        verdict(heard_off.abs() <= 0.1),
        all.heard_h,
        all.field_h
    );
    let by_state: f64 = all.at_fields.iter().map(|a| a.hours).sum();
    println!(
        "   {by_state:.1} h of them in households of a known state on days the ground could be worked"
    );
    let make = Behavior::ALL.iter().position(|b| *b == Behavior::Make);
    let making = make.and_then(|i| all.own_h.get(i)).copied().unwrap_or(0.0);
    let made: f64 = all.made_h.values().sum();
    println!(
        "   hours of making by the households' tallies {made:.1}, by the engine with the walks to it \
         {making:.1}"
    );
    let states: u32 = all.states.iter().sum();
    println!(
        "CHECK states add to every household-day: {} ({states} of {})",
        verdict(states == all.home_days),
        all.home_days
    );
    println!(
        "CHECK the gates one by one say what the engine's wants_new_field says: {} ({} household-days \
         disagree)",
        verdict(checks.disagree == 0),
        checks.disagree
    );
    println!(
        "   with the seed line asked only on days ground can be prepared {} disagree: the check {}",
        checks.disagree_in_window_only,
        if checks.disagree_in_window_only > 0 {
            "is seen to fail"
        } else {
            "could NOT be seen to fail here"
        }
    );
    println!(
        "CHECK none refused on a day it marked a field out: {} ({} of {} such days)",
        verdict(checks.begun_refused == 0),
        checks.begun_refused,
        checks.begun
    );
    println!(
        "   asked as the day closes instead of as it opens {} are refused: the check {}; {} fields \
         by households formed that day are in no state",
        checks.begun_refused_at_close,
        if checks.begun_refused_at_close > 0 {
            "is seen to fail"
        } else {
            "could NOT be seen to fail here"
        },
        checks.formed_that_day
    );
}

/// The site this reading finds for each household now, against the engine's own answer. It writes
/// to what the engine keeps by for the day, so it comes after everything else.
fn print_sites(sim: &mut Sim) {
    let day = sim.now().day_index();
    let homes = standing(sim).homes;
    let mut grounds: BTreeMap<PermanentId, Ground> = BTreeMap::new();
    let mut mine = Vec::new();
    for home in &homes {
        let key = ground_of(sim, home, &mut grounds);
        let from = &grounds[&key];
        mine.push(site(sim, home, from, day).map(|s| (s.rect, s.walk_min)));
    }
    let engine = sim.with_ctx_for_tests(|people, ctx| {
        let asked = homes.iter();
        asked
            .map(|h| people.field_site_for_tests(ctx, h.id))
            .collect::<Vec<_>>()
    });
    let same = mine.iter().zip(&engine).filter(|(a, b)| a == b).count();
    println!(
        "CHECK the site found from outside is the engine's: {} ({same} of {} households, {} with a \
         site)",
        verdict(same == homes.len()),
        homes.len(),
        engine.iter().flatten().count()
    );
}

/// People dead since the founding, by cause: all, and those not yet five years old.
fn dead(sim: &Sim) -> [[i64; 2]; Cause::ALL.len()] {
    let mut n = [[0; 2]; Cause::ALL.len()];
    for r in sim.people().records.values() {
        let Some((at, cause)) = r.died else { continue };
        if let Some(c) = Cause::ALL.iter().position(|&x| x == cause) {
            let lived = at.minutes() - r.born.minutes();
            n[c][0] += 1;
            n[c][1] += i64::from(lived < 5 * DAYS_PER_YEAR * MINUTES_PER_DAY);
        }
    }
    n
}

/// Ages told apart among those who died of hunger: each under so many years.
const AGES: [(i64, &str); 4] = [
    (5, "under five"),
    (15, "5 to 14"),
    (60, "15 to 59"),
    (i64::MAX, "60 and over"),
];

/// Deaths of hunger after `start`, by month and age.
fn starved_words(sim: &Sim, start: SimTime) -> String {
    let mut by: BTreeMap<(i64, u8), [u32; AGES.len()]> = BTreeMap::new();
    for r in sim.people().records.values() {
        let Some((at, Cause::Starvation)) = r.died else {
            continue;
        };
        if at <= start {
            continue;
        }
        let years = (at.minutes() - r.born.minutes()) / (DAYS_PER_YEAR * MINUTES_PER_DAY);
        let d = at.date();
        let of = by.entry((d.year, d.month)).or_default();
        if let Some(i) = AGES.iter().position(|&(under, _)| years < under) {
            of[i] += 1;
        }
    }
    let months: Vec<String> = by
        .iter()
        .map(|((y, m), n)| {
            let ages: Vec<String> = AGES
                .iter()
                .zip(n)
                .filter(|(_, n)| **n > 0)
                .map(|((_, age), n)| format!("{age} {n}"))
                .collect();
            format!("{y}-{m:02} {} ({})", n.iter().sum::<u32>(), ages.join(", "))
        })
        .collect();
    if months.is_empty() {
        "none".to_owned()
    } else {
        months.join("; ")
    }
}

/// `harm [seed] [band] household [size] [groups] [years] [identity]`: lives the world `arc --groups
/// --band --size --years --every 1 --identity` (sixteen times the byte given) lives, day for day,
/// and tells of it what `arc` does not: deaths under five, and the food and the ground held as each
/// month closed. The other lines are `arc`'s own, read as it reads them, to be held against it.
fn harm(sim: &mut Sim, years: i64) -> Result<(), String> {
    let rules: Arc<Rules> = sim.rules().clone();
    let crop = crop_of(&rules);
    println!(
        "harm: identity {}, {years} years",
        sim.meta().world_id_hex()
    );
    sim.advance_to_midnight().map_err(|e| format!("{e:?}"))?;
    let start = sim.now().minutes();
    let mut before = dead(sim);
    let mut prepared: Option<BTreeSet<PermanentId>> = None;
    for year in 1..=years {
        let (mut closed, mut roofless) = ("none".to_owned(), "none".to_owned());
        while sim.now().minutes() < start + year * DAYS_PER_YEAR * MINUTES_PER_DAY {
            sim.advance_to_midnight().map_err(|e| format!("{e:?}"))?;
            let (day, fields) = (sim.now().day_index(), &sim.land().fields);
            if let Some(were) = prepared.take()
                && !crop.can_prepare(day)
            {
                let lapsed = |f: &&Field| f.stage == FieldStage::Fallow && were.contains(&f.id);
                let lapsed: f64 = fields.iter().filter(lapsed).map(Field::area_ha).sum();
                let (n, once) = (sim.people().living(), sown_once_ha(&rules, fields));
                let head = (n as f64).max(1.0);
                closed = format!(
                    "{n} people, {:.2} ha sown, {once:.2} with each piece of ground once ({:.3} a \
                     head), {lapsed:.2} prepared and lapsed ({:.3} a head)",
                    sown_ha(&rules, fields),
                    once / head,
                    lapsed / head
                );
            }
            if crop.can_prepare(day) && !crop.can_prepare(day + 1) {
                let ready = fields.iter().filter(|f| f.stage == FieldStage::Prepared);
                prepared = Some(ready.map(|f| f.id).collect());
            }
            let date = sim.now().date();
            if (date.month, date.day) == (11, 1) {
                let (catalog, built) = (&rules.catalog, &sim.land().buildings);
                let homes = sim.people().households.iter().map(|(_, h)| h);
                let homes: Vec<_> = homes
                    .filter(|h| !h.members.is_empty())
                    .map(|h| h.id)
                    .collect();
                let roofed = |h: &&PermanentId| {
                    built.iter().any(|b| {
                        b.household == **h && b.roofed() && catalog.is_dwelling(&b.spec.program)
                    })
                };
                let without = homes.len() - homes.iter().filter(roofed).count();
                roofless = format!("{without} of {}", homes.len());
            }
            // By household a day is lived at the midnight it begins: this one is the month's last.
            if month_of(day) != month_of(day + 1) {
                let ((y, m), s) = (month_of(day), standing(sim));
                let n: usize = s.homes.iter().map(|h| h.members).sum();
                let held = held_words(&rules, &s);
                println!("== year {y}, month {m} closed, {n} people: {held}");
                print_ground(&rules, &s);
            }
        }
        let now = dead(sim);
        let since = |k: usize| {
            let each = Cause::ALL.iter().zip(now.iter().zip(&before));
            let each = each.map(|(c, (now, before))| (c.label(), now[k] - before[k]));
            let each: BTreeMap<&str, i64> = each.filter(|&(_, n)| n > 0).collect();
            let by: Vec<String> = each.iter().map(|(c, n)| format!("{c} {n}")).collect();
            let by = if by.is_empty() {
                "none".to_owned()
            } else {
                by.join(", ")
            };
            format!("{} ({by})", each.values().sum::<i64>())
        };
        println!(
            "\nyear {year} ({}): {} people",
            sim.date(),
            sim.people().living()
        );
        println!("  deaths: {}", since(0));
        println!("  deaths under five: {}", since(1));
        let began = SimTime::from_minutes(start + (year - 1) * DAYS_PER_YEAR * MINUTES_PER_DAY);
        println!(
            "  deaths of hunger by month and age: {}",
            starved_words(sim, began)
        );
        println!("  as the sowing window closed: {closed}");
        println!("  households without a roof on 1 November: {roofless}");
        before = now;
        if sim.people().living() == 0 {
            break;
        }
    }
    Ok(())
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let for_harm = args.first().is_some_and(|s| s == "harm");
    if for_harm {
        args.remove(0);
    }
    let number = |i: usize, or: u64| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(or);
    let asked = Asked {
        seed: number(0, 2),
        band: number(1, 50) as u32,
        by_household: args.get(2).is_none_or(|s| s != "minute"),
        size: number(3, 1024) as u32,
        groups: number(4, 1) as u32,
        identity: number(6, u64::from(IDENTITY)) as u8,
    };
    let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    println!(
        "field ledger: seed {}, one band of {}, a {}-cell map, lived by {}",
        asked.seed,
        asked.band,
        asked.size,
        if asked.by_household {
            "household"
        } else {
            "the minute"
        }
    );
    if for_harm {
        let lived = make(&content, asked).and_then(|mut sim| harm(&mut sim, number(5, 4) as i64));
        println!(
            "{}",
            lived.map_or_else(
                |e| format!("the world stopped: {e}"),
                |()| "finished".to_owned()
            )
        );
        return;
    }
    thread::scope(|scope| {
        let twin = scope.spawn(|| unread(&content, asked));
        let mut sim = match make(&content, asked) {
            Ok(sim) => sim,
            Err(e) => {
                println!("no world: {e}");
                return;
            }
        };
        let (all, checks) = read(&mut sim, asked.by_household);
        print_checks(&all, &checks);
        let read_of = digests(&mut sim);
        for (tag, index, digest) in read_of.iter().flatten() {
            println!("DIGEST {tag} {index} {digest:016x}");
        }
        print_sites(&mut sim);
        // Lived a day longer, to see the check below fail.
        let longer = sim
            .advance_to_midnight()
            .map_err(|e| format!("{e:?}"))
            .and_then(|_| digests(&mut sim));
        // Last, as the unread world may still be living.
        match (read_of, twin.join()) {
            (Ok(a), Ok(Ok(b))) => {
                let one: BTreeSet<_> = a.iter().copied().collect();
                let other: BTreeSet<_> = b.iter().copied().collect();
                println!(
                    "CHECK the world is untouched: {} ({} saved sections with the reading, {} \
                     without, {} not in both)",
                    verdict(a == b),
                    a.len(),
                    b.len(),
                    one.symmetric_difference(&other).count()
                );
                println!(
                    "   against a world lived a day longer: the check {}",
                    if longer.is_ok_and(|c| c != b) {
                        "is seen to fail"
                    } else {
                        "could NOT be seen to fail here"
                    }
                );
            }
            (Err(e), _) | (_, Ok(Err(e))) => {
                println!("CHECK the world is untouched: FAIL (no digest: {e})");
            }
            (_, Err(_)) => {
                println!("CHECK the world is untouched: FAIL (the unread world stopped)");
            }
        }
    });
    println!("finished");
}
