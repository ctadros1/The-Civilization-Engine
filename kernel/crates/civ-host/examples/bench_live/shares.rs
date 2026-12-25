//! What a household day's processor time goes to (live-scale slice L13, "Now, no code"): weighing
//! what to do, finding routes, and the rest, with the midnight's other work beside them, on an
//! ordinary day, on a day of the polities' weekly review and on the day after a path survey.
//!
//! **The rule, fixed before any reading:** L13 would spread weighing and the finding of routes over
//! several cores and keep the rest on one. If the two together are under about 70 % of the
//! household day, that plan is chosen again. "About" is two points here.
//!
//! **The mode:** every day is lived in Detailed mode, as at 1x to 10x, so with none of Accelerated
//! mode's approximations. The clock is not paced: a midnight does the same work however long the
//! day before it was waited for.
//!
//! **How it is counted:** the kernel names its steps as it ends them ([`laps`]), and what is heard
//! here reads this thread's processor clock at each. The stretches of finding ways are named
//! inside the steps ([`laps::within`]) and are taken out of the step that asked, so a route found
//! while weighing is a route and not a weighing. With `--timers off` nothing listens and the shares
//! are not measured: the same days are lived and `--digest` tells that they were the same.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::time::Instant;

use civ_core::time::MINUTES_PER_DAY;
use civ_core::{PermanentId, laps};
use civ_sim::{Mode, Sim};
use civ_world::nav::route_work;

use super::{Options, load, processor, status, timed};

/// The least share weighing and routes must have between them, and how near it is too near.
const LINE: f64 = 0.70;
const NEAR: f64 = 0.02;

/// The stretches the kernel names while it finds ways. The first [`ROUTES`] are what one person's
/// walk asks for; the others are the ground many walks are found on, and stay with the rest.
const WAYS: [&str; 6] = [
    "ways: searches",
    "ways: drawn straight",
    "ways: whether ends join",
    "ways: walking fields",
    "ways: landmarks laid",
    "ways: ground compared",
];
const ROUTES: usize = 3;
const SEARCHES: usize = 0;
const LANDMARKS: usize = 4;

/// How the names of a household day's steps begin, of those of weighing, and of the first step of
/// each place.
const HOUSEHOLD: &str = "household days";
const WEIGHING: &str = "household days: weighing";
const BEGINNING: &str = "household days: beginning a place";

/// Times the clock is read to learn what reading it takes.
const READINGS: u32 = 100_000;

// ---- What is heard ----

/// What a step took, CPU seconds, once or many times over, and what of it went to finding ways.
#[derive(Clone, Copy, Debug, Default)]
struct Part {
    times: u64,
    cpu: f64,
    ways: [f64; WAYS.len()],
}

impl Part {
    fn add(&mut self, other: &Part) {
        self.times += other.times;
        self.cpu += other.cpu;
        for (a, b) in self.ways.iter_mut().zip(other.ways) {
            *a += b;
        }
    }

    /// The step's own time, the finding of ways taken out.
    fn own(&self) -> f64 {
        self.cpu - self.ways.iter().sum::<f64>()
    }

    fn routes(&self) -> f64 {
        self.ways[..ROUTES].iter().sum()
    }

    fn ground(&self) -> f64 {
        self.ways[ROUTES..].iter().sum()
    }
}

/// A household day, of one place or of all.
#[derive(Clone, Copy, Debug, Default)]
struct Lived {
    weighing: Part,
    /// Every other step of it.
    other: Part,
}

impl Lived {
    fn add(&mut self, other: &Lived) {
        self.weighing.add(&other.weighing);
        self.other.add(&other.other);
    }

    fn whole(&self) -> f64 {
        self.weighing.cpu + self.other.cpu
    }

    fn weighed(&self) -> f64 {
        self.weighing.own()
    }

    fn routes(&self) -> f64 {
        self.weighing.routes() + self.other.routes()
    }

    fn ground(&self) -> f64 {
        self.weighing.ground() + self.other.ground()
    }

    fn rest(&self) -> f64 {
        self.other.own()
    }

    /// The share weighing and routes have between them, or none of a day that took no time.
    fn spread(&self) -> Option<f64> {
        (self.whole() > 0.0).then(|| (self.weighed() + self.routes()) / self.whole())
    }
}

/// What has been heard since a day began.
#[derive(Debug, Default)]
struct Ear {
    /// The clock at the last step's end.
    last: f64,
    /// When each stretch now being lived began, the outermost first.
    open: Vec<f64>,
    /// Finding ways since the last step's end.
    ways: [f64; WAYS.len()],
    /// Stretches of each kind that ended, those inside another included.
    ended: [u64; WAYS.len()],
    steps: BTreeMap<&'static str, Part>,
    events: Part,
    /// The household day of each place, in the order they were lived.
    places: Vec<Lived>,
    readings: u64,
    /// What came that has no place in the count.
    strange: Vec<&'static str>,
}

thread_local! {
    /// Each thread hears itself alone: the engine thread is this one.
    static EAR: RefCell<Ear> = RefCell::new(Ear::default());
}

impl Ear {
    /// The step that has just ended.
    fn step(&mut self) -> Part {
        let cpu = processor(true) - self.last;
        self.readings += 2;
        if !self.open.is_empty() {
            self.strange.push("a step that ended inside a stretch");
        }
        Part {
            times: 1,
            cpu,
            ways: std::mem::take(&mut self.ways),
        }
    }
}

fn on_lap(name: &'static str) {
    EAR.with_borrow_mut(|e| {
        let part = e.step();
        e.steps.entry(name).or_default().add(&part);
        if name.starts_with(HOUSEHOLD) {
            if name == BEGINNING {
                e.places.push(Lived::default());
            }
            match e.places.last_mut() {
                Some(p) if name.starts_with(WEIGHING) => p.weighing.add(&part),
                Some(p) => p.other.add(&part),
                None => e.strange.push(name),
            }
        }
        e.last = processor(true);
    });
}

fn on_event(_what: &dyn Debug) {
    EAR.with_borrow_mut(|e| {
        let part = e.step();
        e.events.add(&part);
        e.last = processor(true);
    });
}

fn begins() {
    EAR.with_borrow_mut(|e| {
        e.readings += 1;
        e.open.push(processor(true));
    });
}

fn ends(name: &'static str) {
    let now = processor(true);
    EAR.with_borrow_mut(|e| {
        e.readings += 1;
        let (Some(began), Some(k)) = (e.open.pop(), WAYS.iter().position(|w| *w == name)) else {
            e.strange.push(name);
            return;
        };
        e.ended[k] += 1;
        // One inside another is the outer one's.
        if e.open.is_empty() {
            e.ways[k] += now - began;
        }
    });
}

// ---- Days and their kinds ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Ordinary,
    Review,
    AfterSurvey,
    MonthFirst,
    Changed,
    Several,
}

const KINDS: [(Kind, &str); 6] = [
    (Kind::Ordinary, "an ordinary day"),
    (Kind::Review, "a weekly review day"),
    (Kind::AfterSurvey, "the day after a path survey"),
    (Kind::MonthFirst, "the first of a month"),
    (
        Kind::Changed,
        "a day whose ways were let go (a flood, a deck, a fence)",
    ),
    (Kind::Several, "more than one of these at once"),
];

/// The kinds the rule is held to.
const ASKED: [Kind; 3] = [Kind::Ordinary, Kind::Review, Kind::AfterSurvey];

impl Kind {
    fn of(review: bool, survey: bool, first: bool, changed: bool) -> Kind {
        let marks = [
            (review, Kind::Review),
            (survey, Kind::AfterSurvey),
            (first, Kind::MonthFirst),
            (changed, Kind::Changed),
        ];
        let mut held = marks.iter().filter(|m| m.0).map(|m| m.1);
        match (held.next(), held.next()) {
            (None, _) => Kind::Ordinary,
            (Some(kind), None) => kind,
            _ => Kind::Several,
        }
    }

    fn words(self) -> &'static str {
        KINDS.iter().find(|k| k.0 == self).map_or("", |k| k.1)
    }
}

/// Days of one kind, added up.
#[derive(Debug, Default)]
struct Seen {
    days: u32,
    /// People of places lived by household, a day each.
    person_days: f64,
    /// The engine thread's processor time, every other thread's, and the wall's.
    cpu: f64,
    helpers: f64,
    wall: f64,
    lived: Lived,
    /// The midnight's work outside household days.
    midnight: Part,
    events: Part,
    /// Each day's share of weighing and routes.
    spreads: Vec<f64>,
    steps: BTreeMap<&'static str, Part>,
}

// ---- Telling ----

fn share(part: f64, whole: f64) -> String {
    if whole > 0.0 {
        format!("{:.1} %", part * 100.0 / whole)
    } else {
        "NOT MEASURED".to_owned()
    }
}

/// People by the settlement their household belongs to.
fn residents(sim: &Sim) -> BTreeMap<PermanentId, usize> {
    let mut out = BTreeMap::new();
    for (_, h) in sim.people().households.iter() {
        if let Some(s) = h.settlement
            && !h.members.is_empty()
        {
            *out.entry(s).or_default() += h.members.len();
        }
    }
    out
}

/// Tells how the world is peopled, and what keeps these from being the places asked about.
fn tell_places(sim: &Sim, o: &Options, when: &str) -> Vec<String> {
    let people = residents(sim);
    let by_household = sim.household_resolved();
    println!("\nPLACES {when} ({} people in all):", sim.people().living());
    let mut sizes: Vec<usize> = Vec::new();
    for s in &sim.land().settlements {
        let n = people.get(&s.id).copied().unwrap_or(0);
        let how = if by_household.contains(&s.id) {
            if n > 0 {
                sizes.push(n);
            }
            "by household, its day at the midnight that begins it"
        } else {
            "by the minute, as a place being watched is"
        };
        println!("    {n:6} in {}, lived {how}", s.name);
    }
    let mut short = Vec::new();
    if sizes.len() < 3 {
        short.push(format!("{} places by household, not three", sizes.len()));
    }
    let (least, most) = (
        sizes.iter().copied().min().unwrap_or(0),
        sizes.iter().copied().max().unwrap_or(0),
    );
    if most * 2 < least * 3 {
        short.push(format!("places all much alike ({least} to {most})"));
    }
    let mean = sizes.iter().sum::<usize>() / sizes.len().max(1);
    if !(2000..=4000).contains(&mean) {
        short.push(format!("{mean} people a place and not about 3,000"));
    }
    if o.load.is_none() && when == "at first" {
        println!(
            "    How it was peopled: every place was founded at once, on 1 March of year 1, by a \
             band of its size, with the food, seed and tools a founding band brings (`Sim::\
             create_crowded_for_tests`; the content's limit on a band's size is lifted). No world \
             has grown to this. All are young: few buildings, laws, workshops or old records, and \
             polities founded on one day, whose weekly reviews fall together."
        );
    }
    short
}

/// The lines of one kind of day.
fn tell_kind(name: &str, seen: Option<&Seen>, timers: bool) {
    let Some(s) = seen else {
        println!("\n{name}: NOT MEASURED, no such day was lived");
        return;
    };
    let days = f64::from(s.days);
    println!(
        "\n{name}, {} lived: {:.2} CPU s a day on the engine thread, {:.2} on others, {:.2} wall",
        s.days,
        s.cpu / days,
        s.helpers / days,
        s.wall / days
    );
    if !timers {
        println!("    its shares: NOT MEASURED, the timers are off");
        return;
    }
    let (d, whole) = (&s.lived, s.lived.whole());
    let of = |x: f64| share(x, whole);
    let low = s.spreads.iter().copied().fold(f64::INFINITY, f64::min);
    let high = s.spreads.iter().copied().fold(0.0, f64::max);
    println!(
        "    the household day: {:.2} CPU s a day, {:.3} ms a person",
        whole / days,
        whole * 1e3 / s.person_days.max(1.0)
    );
    println!("        {:>7} weighing, routes taken out", of(d.weighed()));
    println!("        {:>7} finding routes", of(d.routes()));
    println!(
        "        {:>7} weighing and routes together (by day from {:.1} to {:.1} %)",
        of(d.weighed() + d.routes()),
        low * 100.0,
        high * 100.0
    );
    println!(
        "        {:>7} the rest, of it {} the ground ways are found on",
        of(d.rest() + d.ground()),
        of(d.ground())
    );
    println!("      finding ways by its parts, of the household day:");
    for (k, name) in WAYS.iter().enumerate() {
        let (in_weighing, elsewhere) = (d.weighing.ways[k], d.other.ways[k]);
        println!(
            "        {:>7} {name} ({} asked for in weighing, {} in the rest)",
            of(in_weighing + elsewhere),
            of(in_weighing),
            of(elsewhere)
        );
    }
    let midnight = s.midnight.cpu;
    println!(
        "    the midnight's other work beside it: {:.2} CPU s a day, {} of the two together, of it \
         {} finding ways",
        midnight / days,
        share(midnight, midnight + whole),
        share(s.midnight.routes() + s.midnight.ground(), midnight),
    );
    println!(
        "    weighing and routes of the two together: {}",
        share(d.weighed() + d.routes(), midnight + whole)
    );
    if s.events.times > 0 {
        println!(
            "    places lived by the minute, in neither: {:.2} CPU s a day, {} events",
            s.events.cpu / days,
            s.events.times
        );
    }
    let mut rows: Vec<_> = s.steps.iter().collect();
    rows.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu));
    println!("      the dearest steps, CPU ms a day with the ways they asked for (times a day):");
    for (step, p) in rows.iter().take(14) {
        println!(
            "        {:9.1} {step} ({:.0})",
            p.cpu * 1e3 / days,
            p.times as f64 / days
        );
    }
}

/// What the rule says of the days lived.
fn verdict(seen: &BTreeMap<Kind, Seen>, short: &[String]) {
    println!(
        "\nTHE RULE: weighing and routes together, of the household day, at least about {:.0} %",
        LINE * 100.0
    );
    let (mut under, mut near, mut missing) = (false, false, false);
    for kind in ASKED {
        let Some(s) = seen.get(&kind).and_then(|s| s.lived.spread()) else {
            println!("    {}: NOT MEASURED", kind.words());
            missing = true;
            continue;
        };
        let says = if s < LINE - NEAR {
            under = true;
            "under"
        } else if s <= LINE + NEAR {
            near = true;
            "too near to call"
        } else {
            "over"
        };
        println!("    {}: {:.1} %, {says}", kind.words(), s * 100.0);
        // What eight cores that waited for nothing would make of it: arithmetic, not a reading.
        println!(
            "        by arithmetic alone, at most {:.1} times as fast on 8 cores",
            1.0 / (1.0 - s + s / 8.0)
        );
    }
    if !short.is_empty() {
        println!(
            "    NO ANSWER: these are not the places asked about: {}",
            short.join("; ")
        );
    } else if under {
        println!(
            "    THE PLAN FOR SEVERAL CORES IS CHOSEN AGAIN: under the line on a day asked for"
        );
    } else if missing {
        println!("    NO ANSWER YET: a kind of day asked for was not lived");
    } else if near {
        println!("    TOO NEAR TO CALL on a day asked for");
    } else {
        println!("    THE PLAN STANDS: over the line on every kind of day asked for");
    }
}

const LEFT_OUT: &str = "
WHAT THESE COUNTS LEAVE OUT
  - Publishing snapshots and saving, which the engine thread of a watched world also does:
    `--workload places` tells them.
  - Ways by river and for carts, found in civ-land and not told apart: they are with the step that
    asked, weighing or the rest. A way remembered and only looked up is with that step too.
  - Where a household's fetcher weighs the water trip again, the last steps of that weighing are with
    the rest and a little of the trip is with weighing.
  - A place held by the minute for a day, for a fire or a band, has no household day then: such days
    say fewer places than there are, and its events are told apart.
  - Events, told beside a midnight, are those of the day that ended there.
  - What other threads do: landmarks are laid by up to several, whose time is `on others`.
  - An aged world, unless one was loaded, and every season but the one lived.";

// ---- The run ----

/// Lives `o.days` days from the midnight `sim` stands at and tells what they went to. Returns
/// whether the counts agree with themselves.
pub(super) fn run(sim: &mut Sim, o: &Options) -> bool {
    if sim.mode() != Mode::Detailed || sim.now().minute_of_day() != 0 {
        println!("NOT MEASURED: the world is not at a midnight in Detailed mode");
        return false;
    }
    let short = tell_places(sim, o, "at first");
    if o.timers {
        laps::listen(laps::Listener {
            lap: on_lap,
            event: on_event,
            begins,
            ends,
        });
    }
    let ((), clock) = timed(|| {
        for _ in 0..READINGS {
            std::hint::black_box(processor(true));
        }
    });
    let reading_s = clock.cpu / f64::from(READINGS);
    println!("\nDAYS, each told at the midnight that begins it, CPU seconds of the engine thread:");
    let mut faults: Vec<String> = Vec::new();
    let mut seen: BTreeMap<Kind, Seen> = BTreeMap::new();
    let mut by_place: BTreeMap<PermanentId, Lived> = BTreeMap::new();
    let (mut whole, mut loose, mut readings, mut unplaced) = (0.0, 0.0, 0u64, 0u32);
    let (mut lived, mut longest) = (0u32, 0.0f64);
    let began = Instant::now();
    for _ in 0..o.days {
        if o.minutes > 0.0 && began.elapsed().as_secs_f64() + longest > o.minutes * 60.0 {
            break;
        }
        let ways = route_work();
        let let_go = sim.people().route_counts.0;
        EAR.with_borrow_mut(|e| {
            *e = Ear {
                last: processor(true),
                ..Ear::default()
            };
        });
        let (advance, spent) = timed(|| sim.advance_minutes(MINUTES_PER_DAY));
        let ear = EAR.with_borrow_mut(std::mem::take);
        advance.expect("the clock goes on");
        let ways = route_work().since(ways);
        lived += 1;
        longest = longest.max(spent.wall);

        // The day that begins at the midnight now reached.
        let (day, date) = (sim.now().day_index(), sim.date());
        let reviews = sim
            .people()
            .polities
            .iter()
            .filter(|p| p.ended.is_none() && p.reviewed == day && p.founded.day_index() != day)
            .count();
        let let_go = sim.people().route_counts.0 - let_go;
        // A month's first midnight surveys the paths last, after the day it begins is lived: the
        // second is the first to be lived on them.
        let survey = date.day == 2 && let_go > 0;
        let kind = Kind::of(reviews > 0, survey, date.day == 1, let_go > 0 && !survey);
        let homes = residents(sim);
        let by_household = sim.household_resolved();
        let people: usize = by_household.iter().filter_map(|s| homes.get(s)).sum();

        let mut household = Lived::default();
        for p in &ear.places {
            household.add(p);
        }
        let mut midnight = Part::default();
        let mut steps = 0.0;
        for (name, p) in &ear.steps {
            steps += p.cpu;
            if !name.starts_with(HOUSEHOLD) {
                midnight.add(p);
            }
        }
        let own_loose = spent.cpu - steps - ear.events.cpu;
        let when = format!("year {} month {} day {}", date.year, date.month, date.day);
        if o.timers {
            let mut fault = |what: String| faults.push(format!("{when}: {what}"));
            if let Some(name) = ear.strange.first() {
                fault(format!(
                    "{} times something strange: {name}",
                    ear.strange.len()
                ));
            }
            if !ear.open.is_empty() {
                fault("a stretch of finding ways never ended".to_owned());
            }
            if (household.whole() + midnight.cpu - steps).abs() > 1e-6 {
                fault("the household day and the rest are not the midnight".to_owned());
            }
            let parts =
                household.weighed() + household.routes() + household.ground() + household.rest();
            if (parts - household.whole()).abs() > 1e-6 {
                fault("the parts are not the household day".to_owned());
            }
            if household.weighed() < -1e-6 || household.rest() < -1e-6 || midnight.own() < -1e-6 {
                fault("ways took longer than the steps they lie in".to_owned());
            }
            if ear.ended[SEARCHES] < ways.searches || ear.ended[LANDMARKS] != ways.landmark_builds {
                fault(format!(
                    "ways heard {:?} are not those counted: {ways:?}",
                    ear.ended
                ));
            }
            // What lies between one step's end and the next one's beginning is the listening.
            if own_loose < -1e-3 || own_loose > (spent.cpu * 0.05).max(0.005) {
                fault(format!(
                    "{own_loose:.3} of {:.3} CPU s are in no step",
                    spent.cpu
                ));
            }
        }
        if ear.places.len() == by_household.len() {
            for (&s, p) in by_household.iter().zip(&ear.places) {
                by_place.entry(s).or_default().add(p);
            }
        } else {
            unplaced += 1;
        }
        if o.timers {
            println!(
                "  {when}: {}; household day {:.2} of {people} people in {} of {} places ({} \
                 weighing, {} routes, {} both); midnight beside it {:.2}; events {:.2}; ways let \
                 go {let_go} times, {} searches; {reviews} reviews; load {}",
                kind.words(),
                household.whole(),
                ear.places.len(),
                by_household.len(),
                share(household.weighed(), household.whole()),
                share(household.routes(), household.whole()),
                share(household.weighed() + household.routes(), household.whole()),
                midnight.cpu,
                ear.events.cpu,
                ways.searches,
                load()
            );
        } else {
            println!(
                "  {when}: {}; the whole {:.2}, its shares NOT MEASURED; {} searches; load {}",
                kind.words(),
                spent.cpu,
                ways.searches,
                load()
            );
        }

        whole += spent.cpu;
        loose += own_loose;
        readings += ear.readings;
        let s = seen.entry(kind).or_default();
        s.days += 1;
        s.person_days += people as f64;
        s.cpu += spent.cpu;
        s.helpers += (spent.all - spent.cpu).max(0.0);
        s.wall += spent.wall;
        s.lived.add(&household);
        s.midnight.add(&midnight);
        s.events.add(&ear.events);
        s.spreads.extend(household.spread());
        for (name, p) in &ear.steps {
            s.steps.entry(*name).or_default().add(p);
        }
    }
    let short_after = tell_places(sim, o, "at the end");
    for (kind, name) in KINDS {
        tell_kind(name, seen.get(&kind), o.timers);
    }
    if o.timers {
        tell_by_place(sim, &by_place, unplaced);
        println!(
            "\nTHE LISTENING: {readings} readings of the clock at {:.2} microseconds, about {:.2} s \
             or {} of the time; {} was in no step, and is in no share",
            reading_s * 1e6,
            readings as f64 * reading_s,
            share(readings as f64 * reading_s, whole),
            share(loose, whole)
        );
    }
    println!("{LEFT_OUT}");
    let short = if short.is_empty() { short_after } else { short };
    if o.timers {
        verdict(&seen, &short);
    } else {
        println!("\nTHE RULE: NOT MEASURED, the timers are off");
    }
    if lived < o.days {
        println!(
            "\nNOT FINISHED: {lived} of {} days, for want of time ({} minutes allowed)",
            o.days, o.minutes
        );
    }
    println!(
        "\n{lived} days in {:.1} minutes; {:.0} MB at most",
        began.elapsed().as_secs_f64() / 60.0,
        status("VmHWM:")
    );
    for f in faults.iter().take(20) {
        println!("DOES NOT AGREE WITH ITSELF: {f}");
    }
    if !faults.is_empty() {
        println!("{} faults: DO NOT USE THESE SHARES", faults.len());
    } else if o.timers {
        println!("The counts agree with themselves on every day lived.");
    }
    faults.is_empty()
}

/// Each place's own household days: a place is lived by one thread in the plan of lending places,
/// and is the last left over in the plan of batches, so the largest one's part bounds both.
fn tell_by_place(sim: &Sim, by_place: &BTreeMap<PermanentId, Lived>, unplaced: u32) {
    let all: f64 = by_place.values().map(Lived::whole).sum();
    let homes = residents(sim);
    println!(
        "\nBY PLACE, over every day lived but {unplaced} on which one was held by the minute:"
    );
    for (id, d) in by_place {
        let name = sim.land().settlements.iter().find(|s| s.id == *id);
        println!(
            "    {:6} people at the end in {}: {} of the household days; {} weighing, {} routes, {} \
             both",
            homes.get(id).copied().unwrap_or(0),
            name.map_or("a place no more", |s| s.name.as_str()),
            share(d.whole(), all),
            share(d.weighed(), d.whole()),
            share(d.routes(), d.whole()),
            share(d.weighed() + d.routes(), d.whole())
        );
    }
}
