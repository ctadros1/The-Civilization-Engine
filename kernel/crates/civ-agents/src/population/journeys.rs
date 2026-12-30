//! Journeys to another place in days lived by household (slice B12, ADR-0032 as amended
//! 2026-12-30). A household-resolved day is lived at once, at home and about it, so a visit to
//! another settlement had no place in it, and word stopped at the edge of every place lived that
//! way. Here a member's own weighed trips are journeys: each part of their day weighs those there
//! and back on foot beside what it shares its hours among, and at most one a day is drawn, by a key
//! of its own. Its minutes, its effort and the company it goes without are the person's from then
//! on. What it does at the far end is queued, and settled once every place's day is lived, one
//! journey at a time in the order of the people's ids, so that it can stop and be saved.
//!
//! Nothing here says how often two places meet: no number of trips is written anywhere. It is a run
//! setting, off unless set and never saved; the journeys of a day under way are saved with it.

use super::resolution::{Planned, behavior_of, once, option_minutes, wanted};
use super::*;

/// The key of whether a person sets out, and on what.
const PURPOSE_JOURNEY: u64 = 0x6a6f_7572_6e65_7931; // "journey1"

/// The behaviours lived as journeys, in the order [`JourneyCounts`] keeps them.
pub const JOURNEYS: [Behavior; 3] = [Behavior::Visit, Behavior::Fetch, Behavior::Carry];

/// The minutes of the day between which the journeys of a day spread over the clock are settled:
/// after the last household's ([`LAST_DUE_MIN`]), and done before the midnight that ends the day.
const FIRST_SETTLED_MIN: i64 = LAST_DUE_MIN + 1;
const LAST_SETTLED_MIN: i64 = 23 * 60 + 50;

/// Most reports of prices elsewhere a household holds while places lived by household hear of one
/// another, those of the latest days kept; without a bound every household comes to hold one of
/// every good, in every payment, of every market in reach (docs/briefs/wave-d-prep.md, B12).
/// `NUDGE:` a guess: a dozen goods in four markets.
pub const REPORTS_HELD: usize = 48;

/// What a journey's works count from, for their draws ([`Population::enacted_works`]): past any a
/// person's own day and their trips for water hold.
const JOURNEY_WORKS: u32 = 1_200;

/// A journey drawn and paid for, whose far end is still to be lived or was today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Journey {
    /// Who goes. Nobody goes twice in a day.
    pub who: PermanentId,
    /// What for, an index into the catalog's activities.
    pub activity: u16,
    /// The settlement they live in.
    pub from: PermanentId,
    /// The settlement they go to.
    pub to: PermanentId,
    /// Whose door they go to buy at, if they do: a household, or a workshop (`true`).
    pub seller: Option<(PermanentId, bool)>,
    /// Minutes of work at each place on the way they stop to work at.
    pub work: u32,
    /// Minutes of their day it took, the walks as the travel field gave them.
    pub takes: u32,
}

/// The journeys of a day under way as a save keeps them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedJourneys {
    /// All of today's, by who goes.
    pub list: Vec<Journey>,
    /// How many of them, from the first, have been lived to their end.
    pub lived: u32,
}

/// What has come of journeys (counters, never saved; read by no decision).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JourneyCounts {
    /// Journeys wanted, summed over the parts of days they were weighed in.
    pub wanted: f64,
    /// Set out on, by kind ([`JOURNEYS`]).
    pub drawn: [u32; JOURNEYS.len()],
    /// Come to their far end, by kind.
    pub came: [u32; JOURNEYS.len()],
    /// Not lived: who set out had died, moved, or lives by the minute now.
    pub gone: u32,
    /// Not lived: what they went for is not there any more (the place left, the seller gone from
    /// it, a payment no longer theirs to carry). A seller with nothing left to sell is come to, and
    /// is among the trips that bought nothing ([`crate::places::Contact`]).
    pub not_there: u32,
    /// Turned back: no way there on foot, or a crossing that gave way.
    pub no_way: u32,
    /// Minutes charged for journeys drawn, and minutes those lived took by their routes.
    pub charged_min: u64,
    pub lived_min: u64,
}

/// The switch, and the journeys of the day being lived.
#[derive(Debug, Default)]
pub(super) struct Journeys {
    /// Whether the days that begin from now on have journeys.
    pub(super) on: bool,
    /// Whether the day being lived has them. A day lived whole is over once its journeys are; one
    /// spread over the clock lasts to its midnight, and is saved.
    pub(super) today: bool,
    /// Today's, by who goes.
    list: Vec<Journey>,
    /// How many of them, from the first, are done.
    lived: usize,
    counts: JourneyCounts,
}

impl Journeys {
    /// A day begins, with none yet.
    pub(super) fn begin(&mut self) {
        self.today = self.on;
        self.list.clear();
        self.lived = 0;
    }

    /// Whether `who` goes on one of today's.
    fn goes(&self, who: PermanentId) -> bool {
        self.list.binary_search_by_key(&who, |j| j.who).is_ok()
    }

    /// Whether one is to be settled by minute `into` of a day spread over the clock.
    pub(super) fn due(&self, into: i64) -> bool {
        self.lived < self.list.len() && settled_minute(self.lived, self.list.len()) <= into
    }

    pub(super) fn saved(&self) -> Option<SavedJourneys> {
        self.today.then(|| SavedJourneys {
            list: self.list.clone(),
            lived: self.lived as u32,
        })
    }

    pub(super) fn restore(&mut self, saved: Option<SavedJourneys>) {
        self.today = saved.is_some();
        let saved = saved.unwrap_or_default();
        self.lived = saved.lived as usize;
        self.list = saved.list;
    }
}

/// The minute of a day spread over the clock that journey `i` of its `all` is settled at.
fn settled_minute(i: usize, all: usize) -> i64 {
    FIRST_SETTLED_MIN + i as i64 * (LAST_SETTLED_MIN - FIRST_SETTLED_MIN) / (all as i64).max(1)
}

/// Which of the journeys wanted `wants` times each is set out on, if any, by the draw `u` in
/// [0, 1): each as often as it is wanted, and one at most, so that wants together over one are
/// shares of it.
fn picked(wants: &[f64], u: f64) -> Option<usize> {
    let mut at = u * wants.iter().sum::<f64>().max(1.0);
    for (k, &w) in wants.iter().enumerate() {
        if at < w {
            return Some(k);
        }
        at -= w;
    }
    None
}

/// Whether option `c` is a journey there and back on foot: only walks and work.
fn on_foot(ctx: &Ctx, c: &decide::Candidate) -> bool {
    behavior_of(ctx, c).is_some_and(|b| JOURNEYS.contains(&b))
        && c.steps
            .iter()
            .all(|s| matches!(s, Step::Walk { .. } | Step::Work { .. }))
}

/// Where option `c`'s last work is done.
fn far_end(c: &decide::Candidate) -> Option<(f32, f32)> {
    let (mut at, mut far) = (None, None);
    for s in &c.steps {
        match *s {
            Step::Walk { to } => at = Some(to),
            Step::Work { .. } => far = at,
            _ => {}
        }
    }
    far
}

/// A part of a member's day that a journey may be set out from.
pub(super) struct Part<'a> {
    /// What it was weighed to hold.
    pub(super) plan: &'a Planned,
    /// Of those, the options its hours are shared among.
    pub(super) shared: &'a [usize],
    /// Which part it is, for the draw.
    pub(super) which: u64,
    /// Its minutes to share.
    pub(super) minutes: f64,
    /// Its minutes and those of the parts after it.
    pub(super) room: f64,
    /// Whether one of their household has gone to buy elsewhere today already: two would walk for
    /// the same thing, as in a day lived by the minute.
    pub(super) fetched: bool,
}

/// A journey set out on, as the day it is taken from is told of it.
#[derive(Clone, Copy, Debug)]
pub(super) struct SetOut {
    pub(super) activity: u16,
    /// Whether it goes to buy at a door.
    pub(super) fetches: bool,
    /// Where it goes.
    pub(super) at: (f32, f32),
    /// Minutes walking there and back, and minutes in all.
    pub(super) walk: u32,
    pub(super) takes: u32,
}

/// How a journey ended.
enum Ended {
    Came,
    Gone,
    NotThere,
    NoWay,
}

impl Population {
    /// Whether the days lived by household that begin from now on have journeys to other places.
    pub fn journeys_on(&self) -> bool {
        self.journeys.on
    }

    /// Has the days lived by household that begin from now on hold journeys to other places, or
    /// not. A day begun is finished as it was begun. While they do, a household holds and passes on
    /// a bounded number of reports of prices elsewhere ([`REPORTS_HELD`]).
    pub fn set_journeys(&mut self, on: bool) {
        self.journeys.on = on;
        self.bound_reports();
    }

    /// The day beginning now has journeys if days are to have them, none of them drawn yet.
    pub(super) fn begin_journeys(&mut self) {
        self.journeys.begin();
        self.bound_reports();
    }

    /// Takes up the journeys a save kept with a day under way.
    pub(super) fn restore_journeys(&mut self, saved: Option<SavedJourneys>) {
        self.journeys.restore(saved);
        self.bound_reports();
    }

    /// Whether word and goods go between places lived by household, or will from the next midnight.
    pub(super) fn journeys_open(&self) -> bool {
        self.journeys.on || self.journeys.today
    }

    /// Whether `who` is away on a journey in the day under way, or was: no company at home for
    /// whoever comes there by the minute. Only where days are spread over the clock: a day lived
    /// whole is over at its midnight and a save holds nothing of it.
    pub(super) fn away_today(&self, who: PermanentId) -> bool {
        self.journeys.today && self.journeys.goes(who)
    }

    /// The day lived whole is over, its journeys with it: what is left is what a save made now
    /// gives back.
    pub(super) fn end_journeys(&mut self) {
        self.journeys.today = false;
        self.bound_reports();
    }

    fn bound_reports(&mut self) {
        self.reports.most = if self.journeys_open() {
            REPORTS_HELD
        } else {
            0
        };
    }

    /// What has come of journeys since the world was made or loaded.
    pub fn journey_counts(&self) -> &JourneyCounts {
        &self.journeys.counts
    }

    /// The journeys of the day last begun, by who goes, and how many of them are done: for tests.
    #[doc(hidden)]
    pub fn journeys_for_tests(&self) -> (&[Journey], usize) {
        (&self.journeys.list, self.journeys.lived)
    }

    /// The settlement something aimed at `target` is done in, where that is another's hearth or a
    /// seller's door.
    fn far_place(&self, target: Target) -> Option<PermanentId> {
        match target {
            Target::Hearth(s) => Some(s),
            Target::Household(q) => self.household(q)?.settlement,
            Target::Firm(f) => self.firm(f)?.settlement,
            _ => None,
        }
    }

    /// Whether person `h` sets out on a journey in this part of their day, and on which: those
    /// there and back on foot are weighed with what the part's hours are shared among, each as
    /// often as they would choose it in those hours ([`wanted`]), and one is drawn. It lasts the
    /// walk there and back by the household's travel field, at the person's pace, and its work; one
    /// that would not end within the day is none. It is queued here; what its minutes cost is the
    /// caller's to take from the day.
    pub(super) fn set_out(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        hh: &Household,
        part: &Part<'_>,
    ) -> Option<SetOut> {
        let from = hh.settlement.filter(|_| self.journeys.today)?;
        if part.minutes <= 0.0 {
            return None;
        }
        let cands = &part.plan.cands;
        if !cands.iter().any(|c| on_foot(ctx, c)) {
            return None;
        }
        let (field, _) = self.walking_field_of(ctx, (hh.id, hh.settlement, hh.home));
        let (me, pace) = self.people.get(h).map(|p| {
            let age = p.age_years(ctx.now);
            let pace = interpolate(&ctx.params.walk_speed_by_age, age).max(0.05);
            (p.id, pace)
        })?;
        let reach = &self.homes.get(&field)?.reach;
        let there_and_back = |c: &decide::Candidate| {
            let fetches = behavior_of(ctx, c) == Some(Behavior::Fetch);
            if fetches && part.fetched {
                return None;
            }
            let at = far_end(c)?;
            let to = self.far_place(c.scored.target).filter(|&s| s != from)?;
            let seconds = f64::from(reach.seconds_to(cell_of(ctx.map, at))?);
            let walk = (2.0 * seconds / 60.0 / pace).ceil() as u32;
            let work: u32 = c.steps.iter().map(work_of).sum();
            let out = SetOut {
                activity: c.scored.def,
                fetches,
                at,
                walk,
                takes: walk + work,
            };
            (f64::from(out.takes) <= part.room && out.takes > 0).then_some((to, out))
        };
        let far: Vec<(usize, (PermanentId, SetOut))> = (0..cands.len())
            .filter(|&i| on_foot(ctx, &cands[i]))
            .filter_map(|i| Some((i, there_and_back(&cands[i])?)))
            .collect();
        if far.is_empty() {
            return None;
        }
        // What is shared, then the journeys.
        let mut totals = Vec::with_capacity(part.shared.len() + far.len());
        let (mut lengths, mut caps) = (Vec::new(), Vec::new());
        for &i in part.shared {
            totals.push(cands[i].scored.total);
            lengths.push(option_minutes(ctx, &cands[i], hh.home));
            caps.push(if once(ctx, &cands[i]) {
                1.0
            } else {
                f64::INFINITY
            });
        }
        for (i, (_, out)) in &far {
            totals.push(cands[*i].scored.total);
            lengths.push(f64::from(out.takes));
            caps.push(1.0);
        }
        let probs = decide::probabilities(&totals, &ctx.params.decision);
        let want = wanted(&probs, &lengths, &caps, part.minutes)?;
        let mine = &want[part.shared.len()..];
        self.journeys.counts.wanted += mine.iter().sum::<f64>();
        let key = [
            ctx.seed,
            PURPOSE_JOURNEY,
            me.get(),
            ctx.now.day_index() as u64,
            part.which,
        ];
        let k = picked(mine, Rng64::from_key(&key).next_f64())?;
        let (i, (to, out)) = far[k];
        let seller = match cands[i].scored.target {
            Target::Household(q) => Some((q, false)),
            Target::Firm(f) => Some((f, true)),
            _ => None,
        };
        let work = cands[i].steps.iter().map(work_of).find(|&m| m > 0);
        let list = &mut self.journeys.list;
        if let Err(at) = list.binary_search_by_key(&me, |j| j.who) {
            list.insert(
                at,
                Journey {
                    who: me,
                    activity: out.activity,
                    from,
                    to,
                    seller,
                    work: work.unwrap_or(0),
                    takes: out.takes,
                },
            );
        }
        let counts = &mut self.journeys.counts;
        if let Some(n) = kind_of(ctx, out.activity) {
            counts.drawn[n] += 1;
        }
        counts.charged_min += u64::from(out.takes);
        Some(out)
    }

    /// The journeys of the day are lived at their far ends, those left, in the order of the
    /// people's ids: all of them, or those due by minute `until` of a day spread over the clock.
    /// The clock of `ctx` stands at the day's midnight.
    pub(super) fn live_journeys(&mut self, ctx: &mut Ctx, until: Option<i64>) {
        while let Some(&j) = self.journeys.list.get(self.journeys.lived) {
            if until.is_some_and(|m| !self.journeys.due(m)) {
                break;
            }
            self.resolving = true;
            self.enacted_works = Some(JOURNEY_WORKS);
            let ended = self.live_journey(ctx, &j);
            self.enacted_works = None;
            self.resolving = false;
            self.journeys.lived += 1;
            let counts = &mut self.journeys.counts;
            match ended {
                Ended::Came => {
                    if let Some(n) = kind_of(ctx, j.activity) {
                        counts.came[n] += 1;
                    }
                }
                Ended::Gone => counts.gone += 1,
                Ended::NotThere => counts.not_there += 1,
                Ended::NoWay => counts.no_way += 1,
            }
        }
        laps::lap("household days: journeys to other places");
    }

    /// Where journey `j`, to do `behavior`, goes and what it is aimed at, as things stand now: its
    /// steps there and back to `home`. `None` where what it went for is not there any more.
    fn way_of(
        &mut self,
        ctx: &Ctx,
        j: &Journey,
        behavior: Behavior,
        (household, home): (PermanentId, (f32, f32)),
    ) -> Option<(Target, Vec<Step>)> {
        let hearth = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == j.to && s.abandoned.is_none())?
            .hearth_m;
        let there = |to: (f32, f32)| {
            vec![
                Step::Walk { to },
                Step::Work { minutes: j.work },
                Step::Walk { to: home },
            ]
        };
        match behavior {
            Behavior::Visit => Some((Target::Hearth(j.to), there(hearth))),
            Behavior::Fetch => {
                let (seller, firm) = j.seller?;
                let door = self.seller_home(seller, firm, j.to)?;
                let target = if firm {
                    Target::Firm(seller)
                } else {
                    Target::Household(seller)
                };
                Some((target, there(door)))
            }
            Behavior::Carry => {
                // The payment as it waits now, and still theirs to carry, by daylight.
                let (field, _) = self.walking_field_of(ctx, (household, Some(j.from), home));
                let c = self
                    .carry_facts(ctx, j.who, field, false)
                    .filter(|c| c.settlement == j.to)?;
                let mut steps = vec![Step::Walk { to: c.store }, Step::Work { minutes: j.work }];
                steps.extend(there(c.hearth));
                Some((Target::Hearth(j.to), steps))
            }
            _ => None,
        }
    }

    /// Lives journey `j`: the one place where anything of a day lived by household crosses from
    /// one settlement to another, from `j.from` to `j.to` and home again. Whoever goes walks there
    /// by the route, does there what someone who came by the minute does, walks home and is parked
    /// there as they were: their day was paid for when the journey was drawn, all but the company
    /// they found, which is added to it.
    ///
    /// What passes: word at the far hearth, by the talk of everyone's company
    /// ([`Self::keep_company_at`]); goods bought and what is paid for them, by one exchange
    /// ([`Self::settle_trade`]); a payment owed, by one handing over ([`Self::hand_over`]). Both of
    /// the last two go through [`Self::transfer`], from one party's stores into another's, so that
    /// nothing is ever on the road, in two stores or in none.
    fn live_journey(&mut self, ctx: &mut Ctx, j: &Journey) -> Ended {
        let Some(&h) = self.index.get(&j.who) else {
            return Ended::Gone;
        };
        let Some(behavior) = ctx
            .catalog
            .activities
            .get(usize::from(j.activity))
            .map(|a| a.behavior)
        else {
            return Ended::Gone;
        };
        if !self.parked(h) {
            return Ended::Gone;
        }
        let Some((household, home)) = self
            .people
            .get(h)
            .and_then(|p| self.household(p.household))
            .filter(|x| x.settlement == Some(j.from))
            .map(|x| (x.id, x.home))
        else {
            return Ended::Gone;
        };
        let Some((target, steps)) = self.way_of(ctx, j, behavior, (household, home)) else {
            return Ended::NotThere;
        };
        // An errand here planned by boat, cart or ride, before days had journeys, is run on foot.
        if let Target::Household(q) | Target::Firm(q) = target
            && let Some(e) = self.reports.errands.get_mut(&household)
            && e.seller == q
        {
            (e.by_boat, e.by_cart, e.by_ride) = (None, None, None);
        }
        let works = steps.iter().filter(|s| work_of(s) > 0).count();
        let Some(p) = self.people.get_mut(h) else {
            return Ended::Gone;
        };
        let (def, burn, company) = (p.act.def, p.burn_kcal_min, p.company);
        p.act = Activity {
            def: j.activity,
            target,
            steps: steps.clone(),
            step: 0,
            started: ctx.now,
            step_started: ctx.now,
            step_ends: ctx.now,
            version: p.act.version.wrapping_add(1),
            agreed: None,
        };
        let (mut walked, mut worked, mut met) = (0i64, 0usize, 0.0);
        for (i, step) in steps.iter().enumerate() {
            if let Some(p) = self.people.get_mut(h) {
                p.act.step = i as u8;
            }
            match *step {
                Step::Walk { to } => match self.walk_leg(ctx, h, to) {
                    Some(minutes) => walked += minutes,
                    None => break,
                },
                Step::Work { minutes } => {
                    // They set off as long ago as they walked, and the work took its minutes, as
                    // what is done there reads both.
                    if let Some(p) = self.people.get_mut(h) {
                        p.act.started = ctx.now.plus_minutes(-walked);
                        p.act.step_started = ctx.now.plus_minutes(-i64::from(minutes));
                    }
                    if behavior == Behavior::Visit {
                        met = self.keep_company_abroad(ctx, j) * f64::from(minutes);
                    }
                    self.end_step(ctx, h);
                    self.enacted_works = self.enacted_works.map(|n| n + 1);
                    worked += 1;
                }
                _ => {}
            }
        }
        self.park_where(ctx, h, true);
        // Awake from sunrise to the midnight that ends the day, as its close reckons company.
        let doy = civ_land::day_of_year(ctx.now.day_index());
        let sunrise = needs::daylight(ctx.params.latitude_deg, doy).0;
        let span = (MINUTES_PER_DAY - sunrise).max(1) as f64;
        if let Some(p) = self.people.get_mut(h) {
            p.act.def = def;
            p.burn_kcal_min = burn;
            p.company = (f64::from(company) + met / span).min(1.0) as f32;
        }
        // What the household sees of its options was seen before this.
        self.views.remove(&household);
        if worked < works {
            return Ended::NoWay;
        }
        let work: u32 = steps.iter().map(work_of).sum();
        self.journeys.counts.lived_min += walked.max(0) as u64 + u64::from(work);
        Ended::Came
    }

    /// Person `h` walks to `to` at once, by the route; the minutes it took, or `None` with no way.
    fn walk_leg(&mut self, ctx: &mut Ctx, h: Handle<Person>, to: (f32, f32)) -> Option<i64> {
        if !self.walk_off(ctx, h, to) {
            return None;
        }
        let p = self.people.get_mut(h)?;
        let took = (p.act.step_ends.minutes() - ctx.now.minutes()).max(0);
        p.act.step_started = ctx.now.plus_minutes(-took);
        self.end_step(ctx, h);
        Some(took)
    }

    /// Whoever goes on `j` sits at the far hearth with the people of the place who are not on a
    /// journey themselves today, nor, where they live by the minute, on a trip elsewhere: they see the place, are counted there, and hear and tell what
    /// company at a hearth does. How good the company was, 0 to 1.
    fn keep_company_abroad(&mut self, ctx: &Ctx, j: &Journey) -> f64 {
        let mut present: Vec<PermanentId> = self
            .households_in(j.to)
            .flat_map(|x| x.members.iter().copied())
            .filter(|&m| m != j.who && !self.journeys.goes(m))
            .filter(|&m| self.person(m).is_some_and(|q| at_home_to_all(ctx, q)))
            .collect();
        present.sort_unstable();
        present.dedup();
        self.visited(ctx, j.who, j.to, &present, j.work);
        if present.is_empty() {
            return 0.0;
        }
        let session = ctx
            .catalog
            .activities
            .get(usize::from(j.activity))
            .map_or(j.work, |a| a.min_minutes)
            .max(1);
        let sessions = ((j.work + session / 2) / session).max(1);
        self.keep_company_at(ctx, j.who, &present, j.work, sessions, Some(j.to));
        (ctx.params.social.quality_per_companion * present.len() as f64).min(1.0)
    }
}

/// Whether `q` can be met in the place they live in: parked, or neither walking nor about something
/// in another place.
fn at_home_to_all(ctx: &Ctx, q: &Person) -> bool {
    let elsewhere = || {
        let b = ctx.catalog.activities.get(usize::from(q.act.def));
        b.is_some_and(|a| JOURNEYS.contains(&a.behavior) || a.behavior == Behavior::Band)
    };
    q.trip.is_none() && (super::resolution::is_parked(q) || !elsewhere())
}

/// Minutes of work in a step.
fn work_of(s: &Step) -> u32 {
    match s {
        Step::Work { minutes } => *minutes,
        _ => 0,
    }
}

/// Which of [`JOURNEYS`] activity `def` is.
fn kind_of(ctx: &Ctx, def: u16) -> Option<usize> {
    let b = ctx.catalog.activities.get(usize::from(def))?.behavior;
    JOURNEYS.iter().position(|&x| x == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A journey is set out on as often as it is wanted, never two at once, and wants together
    /// over one are shares of it.
    #[test]
    fn a_journey_is_drawn_as_often_as_it_is_wanted() {
        let tally = |wants: &[f64]| {
            let mut n = vec![0u32; wants.len()];
            for day in 0..10_000u64 {
                let u = Rng64::from_key(&[7, PURPOSE_JOURNEY, 3, day, 0]).next_f64();
                if let Some(k) = picked(wants, u) {
                    n[k] += 1;
                }
            }
            n
        };
        let n = tally(&[0.1]);
        assert!((850..1_150).contains(&n[0]), "a day in ten: {n:?}");
        let n = tally(&[0.05, 0.0, 0.3]);
        assert!((380..620).contains(&n[0]), "{n:?}");
        assert_eq!(n[1], 0, "what is not wanted is not done");
        assert!((2_800..3_200).contains(&n[2]), "{n:?}");
        let n = tally(&[1.0, 1.0]);
        assert_eq!(n[0] + n[1], 10_000, "one every day");
        assert!((4_700..5_300).contains(&n[0]), "{n:?}");
        assert_eq!(picked(&[], 0.0), None);
    }

    /// The journeys of a day spread over the clock are settled after its last household and before
    /// the midnight that ends it, in their order.
    #[test]
    fn journeys_are_settled_between_the_last_household_and_midnight() {
        for all in [1, 2, 60, 5_000] {
            let at: Vec<i64> = (0..all).map(|i| settled_minute(i, all)).collect();
            assert!(at[0] > LAST_DUE_MIN);
            assert!(at.windows(2).all(|w| w[0] <= w[1]));
            assert!(at.iter().all(|&m| m <= LAST_SETTLED_MIN));
        }
        const { assert!(LAST_SETTLED_MIN < MINUTES_PER_DAY) };
    }

    /// Those left are due in their order, and none once all are done.
    #[test]
    fn a_journey_is_due_until_it_is_done() {
        let id = |n: u64| PermanentId::from_raw(n).expect("non-zero");
        let j = |n: u64| Journey {
            who: id(n),
            activity: 0,
            from: id(1),
            to: id(2),
            seller: None,
            work: 60,
            takes: 180,
        };
        let mut q = Journeys {
            on: true,
            ..Journeys::default()
        };
        q.begin();
        assert!(q.today && !q.due(MINUTES_PER_DAY));
        q.list = vec![j(5), j(9)];
        assert!(!q.due(LAST_DUE_MIN) && q.due(FIRST_SETTLED_MIN));
        assert!(q.goes(id(9)) && !q.goes(id(6)));
        q.lived = 1;
        assert!(!q.due(FIRST_SETTLED_MIN) && q.due(LAST_SETTLED_MIN));
        // Saved and taken up again, it stands where it stood; a day with none says so.
        let kept = q.saved();
        let mut again = Journeys::default();
        again.restore(kept.clone());
        assert!(again.today && !again.on);
        assert_eq!(again.saved(), kept);
        again.restore(None);
        assert_eq!((again.today, again.saved()), (false, None));
        q.lived = 2;
        assert!(!q.due(MINUTES_PER_DAY));
        q.begin();
        assert!(q.list.is_empty() && q.lived == 0);
    }
}
