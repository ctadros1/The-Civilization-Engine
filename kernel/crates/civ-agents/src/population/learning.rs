//! Learning a craft from another household (M10c slice EB, second part; ADR-0035 §5): a household
//! weighs sending someone to learn, those who know are asked and may refuse, the teacher and the
//! learner give the days to it, the fee is paid and the hours count. Learning at home and beside
//! a member at work is in `knowledge`.
//!
//! A craft leaves the family that found it here (slice B19): whom a household may ask is its own
//! kin, those it buys from and those it has ties with, never everybody, so what a review costs is
//! its people's ties and not the settlement's size. What moves it to ask is a good it bought or
//! holds and cannot make, a good it goes without, work that would take it far fewer hours, a
//! trouble hard enough that its people would try to find a way out of it themselves, or plain
//! curiosity about something it has heard of; never what a craft may lead to.

use std::cell::OnceCell;

use civ_core::{FastMap, PermanentId, Rng64, SimTime};
use civ_land::Land;

use super::knowledge::SESSION_MIN;
use super::sickness::CALL_FEE_FOOD_DAYS;
use super::{Ctx, Population, cell_of, stores_now};
use crate::decide;
use crate::knowledge::{Enrolment, one_of};
use crate::make::Lookup;
use crate::params::{Behavior, Catalog, PeopleParams};
use crate::person::{Household, KnowSource, Person, stock_kcal};

/// Keyed-randomness purpose of a household's day of the year for weighing a child's enrolment.
const PURPOSE_ENROL: u64 = 0x656e_726f_6c6d_656e; // "enrolmen"

/// Keyed-randomness purpose of what a household asks to be taught for curiosity's sake: its own, so
/// that no other draw moves.
const PURPOSE_WONDER: u64 = 0x776f_6e64_6572; // "wonder"

/// Keyed-randomness purpose of which of several crafts wanted alike a household asks for first: its
/// own, so that no other draw moves.
const PURPOSE_FIRST: u64 = 0x6372_6166_7431_7374; // "craft1st"

/// Keyed-randomness purpose of telling a companion of a craft: its own, so that no other draw of the
/// hearth moves.
const PURPOSE_CRAFT_NEWS: u64 = 0x6372_6166_746e_6577; // "craftnew"

/// The youngest who are asked to teach someone of another household, years: the age teaching is
/// done from.
const TEACHES_FROM: f64 = 16.0;

/// Regard ([`crate::ties::Tie::regard_at`]) from which someone counts as a friend, who will teach:
/// a bargain kept has just that much on the day it is struck, some seventy hours of company come
/// to it (a tuning value).
const FRIEND_REGARD: f64 = 0.5;

/// Bargains between two households, among those their market remembers, that make them regular
/// trade partners.
const REGULAR_DEALS: usize = 2;

/// What one remembered bargain weighs with a household asked to teach, in units of regard: as much
/// as the bargain itself wrote into its tie (`[ties]`, `traded`). Its sales of what the craft makes
/// weigh against teaching alike.
const DEAL_WEIGHT: f64 = 0.5;

/// What an open workshop making the craft's goods weighs against teaching it, in the same units: a
/// household that set one up means to live by it (a tuning value).
const WORKSHOP_WEIGHT: f64 = 2.0;

/// The least share of the whole fee a friend asks: teaching takes their day whoever learns.
const LEAST_FEE_SHARE: f64 = 0.25;

/// The most households besides kin asked for one craft in a review.
const MOST_ASKED: usize = 12;

/// Days without a lesson after which an enrolment ends: a lean season is waited out, a teacher or
/// a learner who has given it up is not (a tuning value). What was learnt stays with the learner.
const LAPSE_DAYS: i64 = 90;

/// The most households whose people someone thinks of for company before a session of trying, the
/// best regarded first (a tuning value, NUDGE, slice B19): an evening is spent with a friend, not
/// with the village.
const MOST_COMPANY: usize = 3;

/// The hours a grown person works, chores and all, where a household has no hands to spare: a
/// peak's long day (research 04-02 §2.4: ten hours at a peak, six on an ordinary day).
const FULL_DAY_H: f64 = 10.0;

/// The oldest whose hands are counted on, years.
const HANDS_UNTIL: f64 = 60.0;

/// Days before its harvest begins to come in, or while it does, when a household sends no second
/// learner.
const HARVEST_NEAR_DAYS: f64 = 21.0;

/// Days of lessons whose fees a household must have food for, beyond what it keeps for itself,
/// before it sends a second learner.
const LESSONS_AHEAD: f64 = 30.0;

/// Another household's way of making a thing is clearly quicker at this share of one's own hours
/// or less.
const CLEARLY_FEWER: f64 = 0.75;

/// Years over which the hours a quicker way saves must come to the hours learning it takes.
const LEARNT_BACK_YEARS: f64 = 2.0;

/// Why a household that knows a craft would not teach it to another (slice B19): what stands
/// behind [`crate::history::Reason::WouldNotTeach`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WontTeach {
    /// It believes someone of theirs took from it or from those it regards (ADR-0015 §3).
    TookFromUs,
    /// It thinks worse of them than of a stranger.
    IllWill,
    /// They are neither kin, friends nor regular trade partners.
    Strangers,
    /// It lives by selling what the craft makes, and would lose more by it than they are worth to
    /// it.
    LivesByIt,
}

impl WontTeach {
    /// In words, after the name of the one asked.
    pub fn words(self) -> &'static str {
        match self {
            WontTeach::TookFromUs => "believes one of them took what was not theirs",
            WontTeach::IllWill => "thinks ill of them",
            WontTeach::Strangers => "hardly knows them",
            WontTeach::LivesByIt => "lives by selling what it makes",
        }
    }
}

/// What asking for a craft reads besides the people: what a decision has, and a page too. The
/// land says when a household's next harvest is.
#[derive(Clone, Copy)]
pub(super) struct Asking<'a> {
    pub(super) params: &'a PeopleParams,
    pub(super) catalog: &'a Catalog,
    pub(super) land: &'a Land,
    pub(super) now: SimTime,
}

impl<'a> Asking<'a> {
    pub(super) fn of(ctx: &'a Ctx) -> Asking<'a> {
        Asking {
            params: ctx.params,
            catalog: ctx.catalog,
            land: ctx.land,
            now: ctx.now,
        }
    }

    /// The ages study is open to, years.
    fn study_ages(&self) -> (f64, f64) {
        self.study()
            .map_or((f64::INFINITY, 0.0), |a| (a.min_age_years, a.max_age_years))
    }

    /// The longest walk to a lesson, minutes.
    fn longest_walk(&self) -> f64 {
        self.study().map_or(0.0, |a| f64::from(a.max_walk_minutes))
    }

    fn study(&self) -> Option<&'a crate::params::ActivityDef> {
        self.catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Study)
    }

    /// A day's food of household `x`, kcal.
    fn day_kcal(&self, x: &Household) -> f64 {
        x.members.len() as f64 * self.params.household.daily_kcal_per_person
    }

    /// The food household `x` holds, kcal.
    fn food(&self, x: &Household) -> f64 {
        let goods = &self.catalog.goods;
        stock_kcal(&stores_now(x, self.now, self.params, goods), goods)
    }

    /// The food household `x` pays no fee out of, kcal: the days of it it tries to keep.
    fn kept_kcal(&self, x: &Household) -> f64 {
        self.params.household.food_target_days * self.day_kcal(x)
    }

    /// The whole fee household `x` offers for a lesson: what it offers for a day of care.
    fn whole_fee(&self, x: &Household) -> f64 {
        CALL_FEE_FOOD_DAYS * self.day_kcal(x)
    }
}

/// What makes a household want a craft, in the order it asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Cause {
    /// It bought what the craft makes.
    Bought,
    /// It holds a tool the craft makes.
    Holds,
    /// It goes without what the craft makes.
    Lacks,
    /// The craft would take it fewer hours.
    Quicker,
    /// The craft might ease a trouble it feels.
    Eases,
    /// One of it has heard of the craft.
    Wonders,
}

/// A craft a household would have someone learn, what for, how much before others of the same cause
/// (the greater the sooner), and those it buys what the craft makes from.
#[derive(Clone, Debug, PartialEq)]
struct Want {
    technique: usize,
    cause: Cause,
    urgency: f64,
    sellers: Vec<PermanentId>,
}

impl Want {
    fn new(technique: usize, cause: Cause, urgency: f64) -> Want {
        Want {
            technique,
            cause,
            urgency,
            sellers: Vec::new(),
        }
    }

    /// Whether this one is asked for before `other`: by the cause, then the more urgent.
    fn before(&self, other: &Want) -> std::cmp::Ordering {
        let cause = self.cause.cmp(&other.cause);
        cause.then(other.urgency.total_cmp(&self.urgency))
    }
}

/// A bargain the market remembers, a workshop's under the household that owns it.
struct Deal {
    seller: PermanentId,
    buyer: PermanentId,
    good: usize,
}

/// Whom a household may ask for any craft, and what the asking turns on, worked out once for all it
/// asks in a review: nothing a review does changes any of it.
struct Asked {
    /// Its people's close kin near enough for lessons, the nearest first.
    kin: Vec<PermanentId>,
    /// The homes near enough that its people have ties with, the best regarded first, kin too.
    tied: Vec<PermanentId>,
    /// The trades its market remembers.
    deals: Vec<Deal>,
    /// The food it holds, and the part of it that pays no fee, kcal.
    held: f64,
    kept: f64,
}

/// The walking field a household plans from, by its key, and the map; `None` for a page, which has
/// none worked out: then a home of its settlement counts as near.
type Afoot<'m> = Option<(PermanentId, &'m civ_world::WorldMap)>;

/// What came of asking for one craft.
#[derive(Default)]
struct Answer {
    /// Who will teach it, and the fee for a lesson, kcal.
    teacher: Option<(PermanentId, f64)>,
    /// Someone would, for a fee the household does not hold.
    too_dear: bool,
    /// Who would not, and why.
    refused: Vec<(PermanentId, WontTeach)>,
}

/// People of another household as company for a session of trying (slice B19): what they know that
/// those who try do not, and which of it they would show them.
pub(super) struct Company<'a> {
    people: &'a Population,
    a: Asking<'a>,
    /// The household that tries.
    x: &'a Household,
    /// The two are close kin.
    kin: bool,
    /// The techniques anyone of theirs knows that nobody of `x` does, in order.
    knows: Vec<usize>,
    /// Those of them that someone grown and well knows, and who does.
    could_show: Vec<(usize, PermanentId)>,
    /// The trades their market remembers, looked at only where who agrees turns on them.
    deals: OnceCell<Vec<Deal>>,
}

impl Company<'_> {
    /// Whether anyone of theirs knows technique `t`, which nobody of the household that tries does.
    pub(super) fn knows(&self, t: usize) -> bool {
        self.knows.binary_search(&t).is_ok()
    }

    /// Who of them would show technique `t`: whoever knows it and would teach it to that household
    /// ([`Population::would_teach`]). They ask no fee: it is an evening's company, and nobody there
    /// learns what they are shown well enough to do it by themselves.
    pub(super) fn shows(&self, t: usize) -> Option<PermanentId> {
        // Kin show whatever they know: their trades are nothing to it.
        let deals = || {
            let all = || self.people.deals(self.x.settlement);
            (!self.kin).then(|| self.deals.get_or_init(all).as_slice())
        };
        self.could_show
            .iter()
            .filter(|&&(u, _)| u == t)
            .map(|&(_, q)| q)
            .find(|&q| {
                self.people
                    .would_teach(&self.a, q, self.x, t, self.kin, deals())
                    .is_ok()
            })
    }
}

/// Where in the enrolments each person teaches or learns, so that a decision need not look through
/// all of them. Derived, never saved: worked out again whenever this file changes who is enrolled.
/// Where it was worked out for another number of them (a world just loaded), it is not used.
#[derive(Debug, Default)]
pub(super) struct Courses {
    of: usize,
    by: FastMap<PermanentId, Vec<u32>>,
}

/// A day's minutes at lessons, by who gave them and the technique.
type Minutes = FastMap<(PermanentId, u16), f32>;

/// The techniques making good `g` may need, one for each recipe worked to make it
/// ([`Lookup::makers`]): the recipe's own, or the activity's that works it; `None` where one needs
/// none.
fn ways_to_make(catalog: &Catalog, lookup: &Lookup, g: usize) -> Vec<Option<usize>> {
    let mut out: Vec<Option<usize>> = lookup
        .makers(g)
        .iter()
        .map(|&ri| technique_of_recipe(catalog, ri))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The goods recipes needing technique `t` make.
fn made_by(catalog: &Catalog, t: usize) -> Vec<usize> {
    catalog
        .recipes
        .iter()
        .enumerate()
        .filter(|&(ri, _)| technique_of_recipe(catalog, ri) == Some(t))
        .flat_map(|(_, r)| r.outputs.iter().map(|&(g, _)| g))
        .collect()
}

/// The technique recipe `ri` needs, if any.
fn technique_of_recipe(catalog: &Catalog, ri: usize) -> Option<usize> {
    catalog
        .recipes
        .get(ri)
        .and_then(|r| r.technique)
        .or_else(|| {
            catalog
                .activities
                .iter()
                .find(|a| a.recipe == Some(ri))
                .and_then(|a| catalog.technique_of(a))
        })
}

impl Population {
    /// Households whose day of the year it is weigh sending someone to learn a craft (M10c slice
    /// EB, second part; slice B19).
    pub(super) fn enrol_reviews(&mut self, ctx: &mut Ctx, day: i64) {
        self.prune_untaught(day);
        let due: Vec<PermanentId> = self
            .households
            .iter()
            .map(|(_, x)| x.id)
            .filter(|h| {
                Rng64::from_key(&[ctx.seed, PURPOSE_ENROL, h.get()]).next_u64()
                    % civ_core::time::DAYS_PER_YEAR as u64
                    == day.rem_euclid(civ_core::time::DAYS_PER_YEAR) as u64
            })
            .collect();
        for h in due {
            self.review_enrolment(ctx, h);
        }
    }

    /// Household `h` weighs sending someone to learn a craft (M10c slice EB, second part; ADR-0035
    /// §5; brief §3.2: a household sends someone for what it can see learning brings): each craft
    /// it wants ([`Population::crafts_wanted`], and what it is curious about,
    /// [`Population::wondered_at`]) in turn, one learner for the first that is to be had, and
    /// another only where it has the hands and the food for it. After them, on the same terms,
    /// letters, where they visibly bring something.
    fn review_enrolment(&mut self, ctx: &mut Ctx, h: PermanentId) {
        self.refresh_kin();
        let Some((settlement, home)) = self
            .household(h)
            .and_then(|x| Some((x.settlement?, x.home)))
        else {
            return;
        };
        let mut wants = self.crafts_wanted(&Asking::of(ctx), h);
        if let Some(technique) = self.wondered_at(ctx, h)
            && wants.iter().all(|w| w.technique != technique)
        {
            wants.push(Want::new(technique, Cause::Wonders, 0.0));
        }
        self.in_turn(ctx, h, &mut wants);
        let mut sent = 0;
        if !wants.is_empty() {
            let (field, _) = self.walking_field_of(ctx, (h, Some(settlement), home));
            let from: Afoot = Some((field, ctx.map));
            let Some(asked) = self
                .household(h)
                .map(|x| self.whom_to_ask(&Asking::of(ctx), x, from))
            else {
                return;
            };
            for want in &wants {
                if sent > 0 && !self.could_send_another(ctx, h) {
                    break;
                }
                if self.send_to_learn(ctx, h, (from, &asked), want) {
                    sent += 1;
                }
            }
        }
        if sent == 0 || self.could_send_another(ctx, h) {
            self.send_for_letters(ctx, h);
        }
    }

    /// Puts the crafts household `h` wants in the order it asks for them: by their cause, then the
    /// most urgent, and those wanted alike by a draw of its own for each, keyed by the craft's
    /// content id: which of several answers to one trouble gets about is never a matter of where
    /// content lists it, and a technique added moves no other draw.
    fn in_turn(&self, ctx: &Ctx, h: PermanentId, wants: &mut [Want]) {
        let day = ctx.now.day_index() as u64;
        let draw = |w: &Want| {
            let id = &ctx.catalog.techniques[w.technique].id;
            let id = crate::found::content_key(id);
            Rng64::from_key(&[ctx.seed, PURPOSE_FIRST, h.get(), day, id]).next_u64()
        };
        wants.sort_by_cached_key(draw);
        wants.sort_by(Want::before);
    }

    /// The crafts household `h` would have someone learn (slice B19), none that one of it knows or
    /// is learning, each under the first cause that holds, in the order it would ask for them
    /// (within a cause, [`Population::in_turn`]):
    ///
    /// - what makes a good it bought in its market, among the trades the market remembers, and
    ///   cannot make: a tool bought once, anything else twice from one household;
    /// - what makes a tool it holds and could not make again;
    /// - what makes a good it has gone without for as much of the last seasons as makes a trouble
    ///   worth trying at;
    /// - another way of making what it spends hours on, clearly quicker, the quickest first, with
    ///   tools it has or could make, whose saving comes to the hours of learning it within
    ///   [`LEARNT_BACK_YEARS`];
    /// - what might ease a trouble it feels, the hardest pressing first: the troubles, and the
    ///   measure of them, that set its people to trying
    ///   ([`super::trying::might_ease`]). Being taught a way out is asked after before it is
    ///   looked for, by the same people for the same reason.
    ///
    /// All of it is what the household sees of its own life. Whether anyone it could ask knows any
    /// of it, it finds out by asking.
    fn crafts_wanted(&self, a: &Asking, h: PermanentId) -> Vec<Want> {
        let Some(x) = self.household(h) else {
            return Vec::new();
        };
        let (catalog, day) = (a.catalog, a.now.day_index());
        let goods = &catalog.goods;
        let learning = self.being_learnt(x);
        let known = |t: usize| self.household_knows(&x.members, t);
        let mut wants: Vec<Want> = Vec::new();
        let mut want = |t: usize, cause: Cause, urgency: f64, seller: Option<PermanentId>| {
            if known(t) || learning.contains(&t) {
                return;
            }
            let at = match wants.iter().position(|w| w.technique == t) {
                Some(i) => i,
                None => {
                    wants.push(Want::new(t, cause, urgency));
                    wants.len() - 1
                }
            };
            if let Some(s) = seller
                && !wants[at].sellers.contains(&s)
            {
                wants[at].sellers.push(s);
            }
        };
        let lookup = Lookup::of(catalog);
        // A good it can make some way already asks for no craft.
        let unmade = |g: usize| -> Vec<usize> {
            let ways = ways_to_make(catalog, &lookup, g);
            if ways.iter().any(|t| t.is_none_or(known)) {
                Vec::new()
            } else {
                ways.into_iter().flatten().collect()
            }
        };
        let mut bought: std::collections::BTreeMap<(PermanentId, usize), usize> =
            Default::default();
        for d in self.deals(x.settlement) {
            if d.buyer == h && d.seller != h {
                *bought.entry((d.seller, d.good)).or_default() += 1;
            }
        }
        for ((seller, g), n) in bought {
            let lasts = goods.get(g).is_some_and(|d| d.tool.is_some());
            let least = if lasts { 1 } else { 2 };
            if n >= least {
                for t in unmade(g) {
                    want(t, Cause::Bought, 0.0, Some(seller));
                }
            }
        }
        let stores = stores_now(x, a.now, a.params, goods);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0) >= decide::MIN_TOOL;
        for (g, d) in goods.iter().enumerate() {
            if d.tool.is_some() && held(g) {
                for t in unmade(g) {
                    want(t, Cause::Holds, 0.0, None);
                }
            }
        }
        let trying = &a.params.knowledge.trying;
        for (g, d) in goods.iter().enumerate() {
            let without = trying.lack_share * x.tallies.lacked(day, g as u16);
            if without <= 0.0 || without < trying.least_share {
                continue;
            }
            // For a tool, what does its work as well will do.
            let serves = |o: &crate::params::GoodDef| {
                d.tool.is_some() && o.tool.as_ref().is_some_and(|t| t.serves == Some(g))
            };
            for (o, od) in goods.iter().enumerate() {
                if o == g || serves(od) {
                    for t in unmade(o) {
                        want(t, Cause::Lacks, 0.0, None);
                    }
                }
            }
        }
        for (share, t) in self.quicker_ways(a, x, &lookup, (&held, &known)) {
            want(t, Cause::Quicker, -share, None);
        }
        for (presses, t) in super::trying::might_ease(self, a, x, &stores) {
            want(t, Cause::Eases, presses, None);
        }
        wants.sort_by(Want::before);
        wants
    }

    /// The techniques someone of household `x` is having lessons in.
    fn being_learnt(&self, x: &Household) -> Vec<usize> {
        x.members
            .iter()
            .flat_map(|&m| {
                self.courses_of(m)
                    .into_iter()
                    .filter(move |e| e.learner == m)
            })
            .map(|e| usize::from(e.technique))
            .collect()
    }

    /// A craft household `h` would have someone learn for no reason but that one of them has heard
    /// of it or begun it (slice B19), which nobody there knows or is learning: in the share of its
    /// reviews that a person's sessions of trying are for curiosity's sake, and any of them alike.
    fn wondered_at(&self, ctx: &Ctx, h: PermanentId) -> Option<usize> {
        let x = self.household(h)?;
        let day = ctx.now.day_index() as u64;
        let mut draw = Rng64::from_key(&[ctx.seed, PURPOSE_WONDER, h.get(), day]);
        if !draw.chance(ctx.params.knowledge.trying.curious_share) {
            return None;
        }
        let learning = self.being_learnt(x);
        let mut heard: Vec<usize> = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .flat_map(|p| p.knows.iter())
            .filter(|k| !k.known)
            .map(|k| usize::from(k.technique))
            .filter(|&t| !learning.contains(&t) && !self.household_knows(&x.members, t))
            .collect();
        heard.sort_unstable();
        heard.dedup();
        one_of(&heard, draw.next_f64())
    }

    /// The techniques none of household `x` knows by which something it spends hours making would
    /// take it clearly fewer, each with the share of them it would: judged by the hours of hands'
    /// work a unit takes in each recipe ([`crate::make::hands_h`]), at one skill and as practised
    /// as the household's settlement is at each ([`Population::hours_share_at`]): the hours of
    /// whoever learnt it there today. Only where the tools the way asks are held (`held`), or could
    /// be made by it or by what the household knows (`known`).
    fn quicker_ways(
        &self,
        a: &Asking,
        x: &Household,
        lookup: &Lookup,
        (held, known): (&dyn Fn(usize) -> bool, &dyn Fn(usize) -> bool),
    ) -> Vec<(f64, usize)> {
        let (catalog, day) = (a.catalog, a.now.day_index());
        let days = x.tallies.days(day) as f64;
        if days <= 0.0 {
            return Vec::new();
        }
        // Hours a unit of good `g` takes by a recipe that makes it.
        let unit_h = |r: &crate::params::RecipeDef, g: usize| {
            r.outputs
                .iter()
                .find(|&&(o, q)| o == g && q > 0.0)
                .map(|&(_, q)| {
                    let practised = self.hours_share_at(catalog, x.settlement, r);
                    crate::make::hands_h(&catalog.goods, r) * practised / q
                })
        };
        let mut found: Vec<(f64, usize)> = Vec::new();
        for (ai, def) in catalog.activities.iter().enumerate() {
            let Some(mine) = def.recipe.and_then(|r| catalog.recipes.get(r)) else {
                continue;
            };
            let hours = x.tallies.hours_at(day, ai as u16);
            let Some(&(g, _)) = mine.outputs.first().filter(|_| hours > 0.0) else {
                continue;
            };
            let Some(now_h) = unit_h(mine, g).filter(|h| *h > 0.0) else {
                continue;
            };
            for &ri in lookup.makers(g) {
                let r = &catalog.recipes[ri];
                let (Some(t), Some(then_h)) = (technique_of_recipe(catalog, ri), unit_h(r, g))
                else {
                    continue;
                };
                let share = then_h / now_h;
                if known(t) || share > CLEARLY_FEWER {
                    continue;
                }
                let saved = hours / days * civ_core::time::DAYS_PER_YEAR as f64 * (1.0 - share);
                let learn_h = catalog
                    .techniques
                    .get(t)
                    .map_or(f64::INFINITY, |d| d.learn_h);
                let tooled = r.tools.iter().all(|&g| {
                    held(g)
                        || ways_to_make(catalog, lookup, g)
                            .iter()
                            .any(|w| w.is_none_or(|w| w == t || known(w)))
                });
                if tooled && saved * LEARNT_BACK_YEARS >= learn_h {
                    match found.iter_mut().find(|(_, o)| *o == t) {
                        Some(f) => f.0 = f.0.min(share),
                        None => found.push((share, t)),
                    }
                }
            }
        }
        found
    }

    /// The trades the market of `settlement` remembers, oldest first, a workshop's sales as its
    /// owners'.
    fn deals(&self, settlement: Option<PermanentId>) -> Vec<Deal> {
        settlement
            .and_then(|s| self.market(s))
            .into_iter()
            .flat_map(|m| &m.recent)
            .map(|t| Deal {
                seller: self.firm(t.seller).map_or(t.seller, |f| f.owner),
                buyer: t.buyer,
                good: usize::from(t.good),
            })
            .collect()
    }

    /// Whom household `x` would send to learn technique `t`, and whether they are grown: whoever has
    /// most hours toward it already, or else its oldest child of an age to study, or else, where it
    /// has hands to spare, its youngest grown member, who has the longest to use it. Nobody already
    /// learning something.
    fn learner_for(&self, a: &Asking, x: &Household, t: usize) -> Option<(PermanentId, bool)> {
        let (from, until) = a.study_ages();
        let grown = a.params.family.independent_age;
        let free: Vec<&Person> = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .filter(|p| (from..=until).contains(&p.age_years(a.now)))
            .filter(|p| self.courses_of(p.id).iter().all(|e| e.learner != p.id))
            .collect();
        let hands = self.hands_free(a, x);
        let is_grown = |p: &Person| p.age_years(a.now) >= grown;
        let toward = |p: &Person| p.know(t).map_or(0.0, |k| k.hours);
        let begun = free
            .iter()
            .filter(|p| toward(p) > 0.0 && (hands || !is_grown(p)))
            .max_by(|p, q| toward(p).total_cmp(&toward(q)).then(q.id.cmp(&p.id)));
        let child = || {
            free.iter()
                .filter(|p| !is_grown(p))
                .min_by_key(|p| (p.born, p.id))
        };
        let adult = || {
            free.iter()
                .filter(|p| hands && is_grown(p))
                .max_by_key(|p| (p.born, p.id))
        };
        begun
            .or_else(child)
            .or_else(adult)
            .map(|p| (p.id, is_grown(p)))
    }

    /// Whether household `x` has the hands for one more to give a session a day to learning: what
    /// its grown members work, by its tallies, leaves that much of a full day's work. Those sent
    /// today are not in its tallies yet, so they are counted here. One not looked at yet has
    /// nothing to say it is busy.
    fn hands_free(&self, a: &Asking, x: &Household) -> bool {
        let day = a.now.day_index();
        let days = x.tallies.days(day) as f64;
        if days <= 0.0 {
            return true;
        }
        let grown = a.params.family.independent_age;
        let hands = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .filter(|p| (grown..=HANDS_UNTIL).contains(&p.age_years(a.now)))
            .count() as f64;
        let session_h = f64::from(SESSION_MIN) / 60.0;
        let sent = self
            .enrolments
            .iter()
            .filter(|e| e.payer == x.id && e.since == day)
            .count() as f64;
        hands * FULL_DAY_H - x.tallies.hours(day) / days - sent * session_h >= session_h
    }

    /// Whether household `h`, having sent someone to learn, could send another (slice B19): with
    /// hands to spare, its harvest not at hand, and food beyond what it keeps till then for a
    /// month's lessons of all it has learning and one more at the whole fee.
    fn could_send_another(&self, ctx: &Ctx, h: PermanentId) -> bool {
        let a = Asking::of(ctx);
        let Some(x) = self.household(h) else {
            return false;
        };
        let harvest =
            !ctx.catalog.crops.is_empty() && self.harvest_wait(ctx, x) <= HARVEST_NEAR_DAYS;
        let fees: f64 = self
            .enrolments
            .iter()
            .filter(|e| e.payer == h)
            .map(|e| f64::from(e.fee_kcal))
            .sum();
        !harvest
            && self.hands_free(&a, x)
            && self.spare_food_of(ctx, x) >= LESSONS_AHEAD * (fees + a.whole_fee(x))
    }

    /// Household `h` sends someone to learn the craft it wants, if it has someone to send and
    /// someone to teach them; returns whether it did. A school the polity keeps takes a child
    /// first, without a fee (M10c slice EB, third part); else whoever of those it may ask agrees
    /// ([`Population::whom_to_ask`]).
    fn send_to_learn(
        &mut self,
        ctx: &Ctx,
        h: PermanentId,
        (from, asked): (Afoot, &Asked),
        want: &Want,
    ) -> bool {
        let t = want.technique;
        let a = Asking::of(ctx);
        let Some((learner, grown)) = self.household(h).and_then(|x| self.learner_for(&a, x, t))
        else {
            return false;
        };
        if !grown && let Some(teacher) = self.school_for(h, t) {
            self.enrol(ctx, h, (teacher, learner, t), 0.0);
            return true;
        }
        let answer = self.ask_to_teach(&a, h, (from, asked), want);
        if let Some((teacher, fee)) = answer.teacher {
            self.enrol(ctx, h, (teacher, learner, t), fee);
            return true;
        }
        // Remembered a year, for a school, which takes children (M10c slice EB, third part): only
        // where a fee was wanting, never where nobody would teach.
        if answer.too_dear
            && !grown
            && let Ok(technique) = u16::try_from(t)
        {
            self.note_untaught(h, technique, ctx.now.day_index());
        }
        false
    }

    /// Whether home `id` is one household `x` could go to for lessons: of its settlement, lived in,
    /// and within a lesson's walk by the walking field `from`, where that is given.
    fn near_enough(&self, a: &Asking, x: &Household, from: Afoot, id: PermanentId) -> bool {
        let reach = from.and_then(|(key, map)| Some((&self.homes.get(&key)?.reach, map)));
        self.household(id).is_some_and(|o| {
            id != x.id
                && !o.members.is_empty()
                && o.settlement.is_some()
                && o.settlement == x.settlement
                && reach.is_none_or(|(reach, map)| {
                    reach
                        .seconds_to(cell_of(map, o.home))
                        .is_some_and(|s| f64::from(s) / 60.0 <= a.longest_walk())
                })
        })
    }

    /// Whom household `x` may ask for a craft ([`Asked`]), planning from the walking field `from`.
    fn whom_to_ask(&self, a: &Asking, x: &Household, from: Afoot) -> Asked {
        let dist = |id: PermanentId| {
            self.household(id).map_or(f64::INFINITY, |o| {
                f64::from(o.home.0 - x.home.0).hypot(f64::from(o.home.1 - x.home.1))
            })
        };
        let near = |id: &PermanentId| self.near_enough(a, x, from, *id);
        let mut kin = self.kin_nearby(x);
        kin.retain(near);
        kin.sort_by(|&p, &q| dist(p).total_cmp(&dist(q)).then(p.cmp(&q)));
        let mut tied = self.tied_households(a, x);
        tied.retain(near);
        Asked {
            kin,
            tied,
            deals: self.deals(x.settlement),
            held: a.food(x),
            kept: a.kept_kcal(x),
        }
    }

    /// The households of close kin of household `x`'s people that a lesson could be had of: by the
    /// index of kin, or where that waits to be worked out again (a world just loaded, or someone
    /// born since), by the records of the homes of its settlement. A review works the index out
    /// first; a page cannot, and must say the same either way.
    fn kin_nearby(&self, x: &Household) -> Vec<PermanentId> {
        if self.children_indexed == self.records.len() {
            return self.kin_households(x);
        }
        self.households
            .iter()
            .map(|(_, o)| o)
            .filter(|o| o.id != x.id && o.settlement == x.settlement && self.of_one_family(x, o))
            .map(|o| o.id)
            .collect()
    }

    /// Household `h` asks for lessons in the craft it wants (slice B19) of those it may ask
    /// (`asked`): its people's close kin of its settlement, the nearest first; then those it buys
    /// what the craft makes from; then those its people have ties with, the best regarded first;
    /// [`MOST_ASKED`] at most besides kin. Only a home near enough ([`Population::near_enough`]),
    /// with someone grown who knows the craft and has room for another learner. The first who would
    /// teach it, for a fee the household holds and can spare, is taken.
    fn ask_to_teach(
        &self,
        a: &Asking,
        h: PermanentId,
        (from, asked): (Afoot, &Asked),
        want: &Want,
    ) -> Answer {
        let mut answer = Answer::default();
        let Some(x) = self.household(h) else {
            return answer;
        };
        let mut others = want.sellers.clone();
        others.retain(|&o| self.near_enough(a, x, from, o));
        for &o in &asked.tied {
            if !others.contains(&o) {
                others.push(o);
            }
        }
        others.retain(|o| !asked.kin.contains(o));
        let (deals, held, kept) = (asked.deals.as_slice(), asked.held, asked.kept);
        let t = want.technique;
        for (homes, kin, most) in [
            (asked.kin.as_slice(), true, usize::MAX),
            (others.as_slice(), false, MOST_ASKED),
        ] {
            let mut left = most;
            for &id in homes {
                if left == 0 {
                    break;
                }
                let Some(o) = self.household(id) else {
                    continue;
                };
                let Some(teacher) = self.knower_with_room(a, o, t) else {
                    continue;
                };
                left -= 1;
                match self.would_teach(a, teacher, x, t, kin, Some(deals)) {
                    Ok(fee) if held < fee => answer.too_dear = true,
                    Ok(fee) if fee > 0.0 && held < fee + kept => {}
                    Ok(fee) => {
                        answer.teacher = Some((teacher, fee));
                        return answer;
                    }
                    Err(why) => answer.refused.push((teacher, why)),
                }
            }
        }
        answer
    }

    /// The households the people of household `x` have ties with and think well of, the best
    /// regarded first (ties: the lower id): by whichever of them regards whichever of those most.
    fn tied_households(&self, a: &Asking, x: &Household) -> Vec<PermanentId> {
        let day = a.now.day_index();
        let mut best: FastMap<PermanentId, f64> = FastMap::default();
        for &m in &x.members {
            for t in self.ties.of(m) {
                let Some(o) = self
                    .person(t.to)
                    .map(|p| p.household)
                    .filter(|&o| o != x.id)
                else {
                    continue;
                };
                let regard = t.regard_at(day, &a.params.ties);
                let e = best.entry(o).or_insert(regard);
                *e = e.max(regard);
            }
        }
        // Nobody asks a favour of someone they think ill of.
        let mut tied: Vec<(PermanentId, f64)> =
            best.into_iter().filter(|&(_, r)| r > 0.0).collect();
        tied.sort_by(|p, q| q.1.total_cmp(&p.1).then(p.0.cmp(&q.0)));
        tied.into_iter().map(|(o, _)| o).collect()
    }

    /// Whom person `p` of household `x` might have as company for a session of trying (slice B19):
    /// the people of the homes of their settlement they have ties with and think well of, the best
    /// regarded first (ties: the lower id), [`MOST_COMPANY`] of them at most, and only where they
    /// know something nobody of `x` does. Nobody where nobody goes to another's home to learn.
    ///
    /// Read from their own ties and the two homes, never from the index of kin, which a world just
    /// loaded has yet to work out: a decision there must be the one it would have been.
    pub(super) fn company_for<'a>(
        &'a self,
        a: Asking<'a>,
        p: &Person,
        x: &'a Household,
    ) -> Vec<Company<'a>> {
        if a.longest_walk() <= 0.0 || x.settlement.is_none() {
            return Vec::new();
        }
        let day = a.now.day_index();
        let mut tied: Vec<(PermanentId, f64)> = Vec::new();
        for t in self.ties.of(p.id) {
            let regard = t.regard_at(day, &a.params.ties);
            if regard <= 0.0 {
                continue;
            }
            let Some(o) = self.person(t.to).map(|q| q.household) else {
                continue;
            };
            match tied.iter_mut().find(|(home, _)| *home == o) {
                Some(best) => best.1 = best.1.max(regard),
                None if o != x.id => tied.push((o, regard)),
                None => {}
            }
        }
        if tied.is_empty() {
            return Vec::new();
        }
        tied.sort_by(|p, q| q.1.total_cmp(&p.1).then(p.0.cmp(&q.0)));
        // What they know themselves, worked out once: every home is held against it, and most know
        // no more than they do.
        let mut known = vec![false; a.catalog.techniques.len()];
        for k in x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .flat_map(|q| q.knows.iter().filter(|k| k.known))
        {
            if let Some(known) = known.get_mut(usize::from(k.technique)) {
                *known = true;
            }
        }
        tied.iter()
            .filter_map(|&(o, _)| self.household(o))
            .filter(|o| o.settlement == x.settlement)
            .filter_map(|o| self.as_company(a, x, &known, o))
            .take(MOST_COMPANY)
            .collect()
    }

    /// The people of household `o` as company for household `x`, whose people know the techniques
    /// `known`; `None` where they know nothing more, or nobody of them grown and well does.
    fn as_company<'a>(
        &'a self,
        a: Asking<'a>,
        x: &'a Household,
        known: &[bool],
        o: &Household,
    ) -> Option<Company<'a>> {
        let day = a.now.day_index();
        let (mut knows, mut could_show) = (Vec::new(), Vec::new());
        for q in o.members.iter().filter_map(|&m| self.person(m)) {
            let able = q.age_years(a.now) >= TEACHES_FROM && !self.sickness.ill(q.id, day);
            for k in q.knows.iter().filter(|k| k.known) {
                let t = usize::from(k.technique);
                if known.get(t).is_some_and(|known| !known) {
                    knows.push(t);
                    if able {
                        could_show.push((t, q.id));
                    }
                }
            }
        }
        if could_show.is_empty() {
            return None;
        }
        knows.sort_unstable();
        knows.dedup();
        Some(Company {
            people: self,
            a,
            x,
            kin: self.of_one_family(x, o),
            knows,
            could_show,
            deals: OnceCell::new(),
        })
    }

    /// Whether anyone of household `x` is parent, child, brother or sister of anyone of household
    /// `o`, by their own records: what [`Population::kin_households`] answers for all homes at once.
    fn of_one_family(&self, x: &Household, o: &Household) -> bool {
        let parents = |m: PermanentId| {
            self.records
                .get(&m)
                .map_or([None, None], |r| [r.mother, r.father])
        };
        x.members.iter().any(|&m| {
            let mine = parents(m);
            o.members.iter().any(|&q| {
                let theirs = parents(q);
                mine.contains(&Some(q))
                    || theirs.contains(&Some(m))
                    || mine.iter().flatten().any(|&p| theirs.contains(&Some(p)))
            })
        })
    }

    /// The most skilled grown member of household `x` who knows technique `t` and has room for
    /// another learner (ties: the lower id): one who teaches nothing, or that craft alone to fewer
    /// than one session serves whole. What the craft itself requires is not asked after: who has
    /// learnt it beside its knower can do it (ADR-0008 §6).
    fn knower_with_room(&self, a: &Asking, x: &Household, t: usize) -> Option<PermanentId> {
        let def = a.catalog.techniques.get(t)?;
        let level = |q: &Person| def.domain.map_or(0.0, |k| q.skill(k));
        let room = |q: &Person| {
            let teaches: Vec<Enrolment> = self
                .courses_of(q.id)
                .into_iter()
                .filter(|e| e.teacher == q.id)
                .collect();
            teaches.iter().all(|e| usize::from(e.technique) == t)
                && teaches.len() < usize::from(def.group.max(1))
        };
        x.members
            .iter()
            .filter_map(|&m| self.person(m))
            .filter(|q| q.knows(t) && q.age_years(a.now) >= TEACHES_FROM && room(q))
            .max_by(|p, q| level(p).total_cmp(&level(q)).then(q.id.cmp(&p.id)))
            .map(|q| q.id)
    }

    /// Whether `teacher` would teach technique `t` to one of household `x`, and for what fee a
    /// lesson, kcal (slice B19; ADR-0035 §5). Kin are taught, and asked nothing. Others are not
    /// where the teacher's household believes one of them took from it, or thinks ill of them; nor,
    /// among neighbours (`deals`, the trades their market remembers; none for one paid to hold an
    /// office that asks the technique, whom anyone may ask), where they are neither friends nor
    /// regular trade partners, or where the household lives by selling what the craft makes and that
    /// weighs more with it than they do: each remembered sale of it, and a workshop making it,
    /// against its regard for them, the trades they have done and the fee.
    fn would_teach(
        &self,
        a: &Asking,
        teacher: PermanentId,
        x: &Household,
        t: usize,
        kin: bool,
        deals: Option<&[Deal]>,
    ) -> Result<f64, WontTeach> {
        if kin {
            return Ok(0.0);
        }
        let Some(home) = self
            .person(teacher)
            .and_then(|p| self.household(p.household))
        else {
            return Err(WontTeach::Strangers);
        };
        if x.members
            .iter()
            .any(|&m| self.refuses_by(a.params, a.now, home.id, m, a.now))
        {
            return Err(WontTeach::TookFromUs);
        }
        let regard = self.regard_for(a, teacher, x);
        if regard < 0.0 {
            return Err(WontTeach::IllWill);
        }
        let fee = self.fee_asked(a, teacher, x);
        let Some(deals) = deals else {
            return Ok(fee);
        };
        let between = deals
            .iter()
            .filter(|d| {
                (d.seller == home.id && d.buyer == x.id) || (d.seller == x.id && d.buyer == home.id)
            })
            .count();
        if regard < FRIEND_REGARD && between < REGULAR_DEALS {
            return Err(WontTeach::Strangers);
        }
        let makes = made_by(a.catalog, t);
        let sales = deals
            .iter()
            .filter(|d| d.seller == home.id && makes.contains(&d.good))
            .count();
        let workshop = self.open_firms().any(|f| {
            let sells = |&g: &u16| makes.contains(&usize::from(g));
            f.owner == home.id && f.lines.iter().any(sells)
        });
        let lost = DEAL_WEIGHT * sales as f64 + if workshop { WORKSHOP_WEIGHT } else { 0.0 };
        // The fee in days of the teacher's household's own food.
        let gained = regard + DEAL_WEIGHT * between as f64 + fee / a.day_kcal(home).max(1.0);
        if gained < lost {
            return Err(WontTeach::LivesByIt);
        }
        Ok(fee)
    }

    /// How `teacher`'s household regards household `x`, as `teacher` and the member who stands for
    /// it do: the most either regards one of them, less the worst they think of any.
    fn regard_for(&self, a: &Asking, teacher: PermanentId, x: &Household) -> f64 {
        let day = a.now.day_index();
        let elder = self
            .person(teacher)
            .and_then(|p| self.elder_of(p.household, a.now, a.params));
        let (mut best, mut worst) = (0.0f64, 0.0f64);
        for holder in std::iter::once(teacher).chain(elder.filter(|&e| e != teacher)) {
            for &m in &x.members {
                let r = self.ties.regard(holder, m, day, &a.params.ties);
                best = best.max(r);
                worst = worst.min(r);
            }
        }
        best + worst
    }

    /// The fee a lesson `teacher` asks of household `x`, not their kin, kcal: the whole fee, less
    /// for a friend the more they regard them, but never below [`LEAST_FEE_SHARE`] of it. Never
    /// nothing: only kin and schools teach for that.
    fn fee_asked(&self, a: &Asking, teacher: PermanentId, x: &Household) -> f64 {
        let over = (self.regard_for(a, teacher, x) - FRIEND_REGARD).max(0.0);
        a.whole_fee(x) * (1.0 / (1.0 + over)).max(LEAST_FEE_SHARE)
    }

    /// The least fee a lesson in technique `t` household `x` would be asked by any of `adults`
    /// (people and their households) who knows it, kcal: what a school saves it.
    pub(super) fn least_fee(
        &self,
        ctx: &Ctx,
        x: &Household,
        t: usize,
        adults: &[(PermanentId, PermanentId)],
    ) -> Option<f64> {
        let a = Asking::of(ctx);
        adults
            .iter()
            .filter(|&&(c, home)| home != x.id && self.person(c).is_some_and(|p| p.knows(t)))
            .map(|&(c, _)| self.fee_asked(&a, c, x))
            .reduce(f64::min)
    }

    /// Enrols `learner` of household `h` with `teacher` for technique `t`, for `fee` a lesson, kcal.
    fn enrol(
        &mut self,
        ctx: &Ctx,
        h: PermanentId,
        (teacher, learner, t): (PermanentId, PermanentId, usize),
        fee: f64,
    ) {
        let Ok(technique) = u16::try_from(t) else {
            return;
        };
        self.untaught
            .retain(|u| !(u.household == h && u.technique == technique));
        self.enrolments.push(Enrolment {
            teacher,
            learner,
            technique,
            fee_kcal: fee as f32,
            payer: h,
            since: ctx.now.day_index(),
            paid: -1,
        });
        self.index_courses();
    }

    /// Letters, for what they visibly bring (M10c slice EE, fourth part; brief m10-services §3.2):
    /// where household `h`'s polity pays the holder of an office that asks a technique, its oldest
    /// child free to learn is sent to learn it, or the first of what it requires the child does not
    /// know, from a school, or else from the holder, who is there to be asked by anyone.
    fn send_for_letters(&mut self, ctx: &Ctx, h: PermanentId) {
        let a = Asking::of(ctx);
        let Some((holder, office_t)) = self.paid_office_technique(ctx, h) else {
            return;
        };
        let Some(x) = self.household(h) else {
            return;
        };
        let (from, _) = a.study_ages();
        let until = a.params.family.independent_age;
        let Some(child) = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .filter(|p| (from..until).contains(&p.age_years(a.now)))
            .filter(|p| self.courses_of(p.id).iter().all(|e| e.learner != p.id))
            .min_by_key(|p| (p.born, p.id))
            .map(|p| p.id)
        else {
            return;
        };
        let t = self.first_needed(a.catalog, child, office_t);
        let learning = x.members.iter().any(|&m| {
            self.courses_of(m)
                .iter()
                .any(|e| e.learner == m && usize::from(e.technique) == t)
        });
        if learning || self.household_knows(&x.members, t) {
            return;
        }
        if let Some(teacher) = self.school_for(h, t) {
            self.enrol(ctx, h, (teacher, child, t), 0.0);
            return;
        }
        let Some(home) = self
            .person(holder)
            .filter(|p| p.knows(t) && p.household != h)
            .map(|p| p.household)
        else {
            return;
        };
        let kin = self.kin_households(x).contains(&home);
        let Ok(fee) = self.would_teach(&a, holder, x, t, kin, None) else {
            return;
        };
        let (held, kept) = (a.food(x), a.kept_kcal(x));
        if held < fee {
            if let Ok(technique) = u16::try_from(t) {
                self.note_untaught(h, technique, a.now.day_index());
            }
        } else if fee <= 0.0 || held >= fee + kept {
            self.enrol(ctx, h, (holder, child, t), fee);
        }
    }

    /// The crafts person `who` would be sent to learn today that nobody their household could ask
    /// would teach them, each with the first who would not and why (slice B19): worked out for a
    /// page as it stands, never saved.
    pub fn lessons_refused(
        &self,
        (params, catalog, land): (&PeopleParams, &Catalog, &Land),
        now: SimTime,
        who: PermanentId,
    ) -> Vec<(u16, PermanentId, WontTeach)> {
        let a = Asking {
            params,
            catalog,
            land,
            now,
        };
        let Some(x) = self.person(who).and_then(|p| self.household(p.household)) else {
            return Vec::new();
        };
        let asked = self.whom_to_ask(&a, x, None);
        self.crafts_wanted(&a, x.id)
            .iter()
            .filter(|w| {
                self.learner_for(&a, x, w.technique)
                    .is_some_and(|(p, grown)| {
                        p == who && (grown || self.school_for(x.id, w.technique).is_none())
                    })
            })
            .filter_map(|w| {
                let answer = self.ask_to_teach(&a, x.id, (None, &asked), w);
                if answer.teacher.is_some() || answer.too_dear {
                    return None;
                }
                let &(teacher, why) = answer.refused.first()?;
                Some((u16::try_from(w.technique).ok()?, teacher, why))
            })
            .collect()
    }

    /// `a` and `b` keep company at the hearth and may tell each other of a craft (slice B19): each,
    /// by the chance of routine talk, of the one craft lately come to them, whether they know it or
    /// have only heard of it, that the other has never heard of. It gives no hours toward it: who
    /// has heard of a craft knows there is such a thing to try for or to ask after (ADR-0008 §2).
    /// Only the grown are told, and only of what nobody at their home knows: children learn that
    /// there.
    pub(crate) fn share_crafts(&mut self, ctx: &Ctx, a: PermanentId, b: PermanentId) {
        for (teller, listener) in [(a, b), (b, a)] {
            let key = [
                ctx.seed,
                PURPOSE_CRAFT_NEWS,
                teller.get(),
                listener.get(),
                ctx.now.minutes() as u64,
            ];
            if Rng64::from_key(&key).next_f64() >= ctx.params.word.share_routine {
                continue;
            }
            let (Some(p), Some(q)) = (self.person(teller), self.person(listener)) else {
                continue;
            };
            if q.age_years(ctx.now) < ctx.params.family.independent_age {
                continue;
            }
            let at_home = |t: usize| {
                self.household(q.household)
                    .is_some_and(|x| self.household_knows(&x.members, t))
            };
            // Those come to them at one time, by a draw for each and not by where content lists it.
            let of_these = |t: usize| {
                let id = ctx.catalog.techniques.get(t).map_or("", |d| d.id.as_str());
                let mut key = key.to_vec();
                key.push(crate::found::content_key(id));
                Rng64::from_key(&key).next_u64()
            };
            let news = p
                .knows
                .iter()
                .filter(|k| q.know(usize::from(k.technique)).is_none())
                .filter(|k| !at_home(usize::from(k.technique)))
                .max_by_key(|k| (k.since, of_these(usize::from(k.technique))))
                .map(|k| usize::from(k.technique));
            if let Some(t) = news
                && let Some(q) = self.person_mut_by_id(listener)
            {
                q.hear_of(t, KnowSource::Taught(teller), ctx.now);
            }
        }
    }

    /// [`Population::share_crafts`]: for tests.
    #[doc(hidden)]
    pub fn share_crafts_for_tests(&mut self, ctx: &Ctx, a: PermanentId, b: PermanentId) {
        self.share_crafts(ctx, a, b);
    }

    /// The holder of an office of household `h`'s polity that asks a technique, and the
    /// technique, where a law in force pays common work (M10c slice EE, fourth part): the office
    /// visibly paid.
    fn paid_office_technique(&self, ctx: &Ctx, h: PermanentId) -> Option<(PermanentId, usize)> {
        let pi = self.polity_of(self.household(h)?.settlement?)?;
        self.work_pay_of(ctx, pi)?;
        self.polities[pi].laws.iter().find_map(|l| {
            if l.status != crate::polity::LawStatus::InForce {
                return None;
            }
            let t = ctx
                .catalog
                .policies
                .get(usize::from(l.policy))?
                .holder_needs?;
            Some((l.holder?, t))
        })
    }

    /// The first technique person `child` would learn toward `t`: `t` where they know what it
    /// requires, else the first of its first requirement they do not know, and so on.
    fn first_needed(&self, catalog: &Catalog, child: PermanentId, t: usize) -> usize {
        let knows = |u: usize| self.person(child).is_some_and(|p| p.knows(u));
        let mut at = t;
        for _ in 0..8 {
            let Some(def) = catalog.techniques.get(at) else {
                break;
            };
            if def.requires.is_empty() || def.requires.iter().any(|r| r.iter().all(|&u| knows(u))) {
                break;
            }
            match def.requires[0].iter().copied().find(|&u| !knows(u)) {
                Some(u) => at = u,
                None => break,
            }
        }
        at
    }

    /// Household `h` weighs sending someone to learn a craft now: for tests.
    #[doc(hidden)]
    pub fn review_enrolment_for_tests(&mut self, ctx: &mut Ctx, h: PermanentId) {
        self.review_enrolment(ctx, h);
    }

    /// Works out again where in the enrolments each person is ([`Courses`]).
    fn index_courses(&mut self) {
        let courses = &mut self.courses;
        courses.by.clear();
        for (i, e) in self.enrolments.iter().enumerate() {
            for who in [e.teacher, e.learner] {
                courses.by.entry(who).or_default().push(i as u32);
            }
        }
        courses.of = self.enrolments.len();
    }

    /// The enrolments person `who` teaches or learns in, in the order enrolled.
    fn courses_of(&self, who: PermanentId) -> Vec<Enrolment> {
        let looked_through = || -> Vec<Enrolment> {
            self.enrolments
                .iter()
                .copied()
                .filter(|e| e.teacher == who || e.learner == who)
                .collect()
        };
        if self.courses.of != self.enrolments.len() {
            return looked_through();
        }
        let found: Vec<Enrolment> = self
            .courses
            .by
            .get(&who)
            .into_iter()
            .flatten()
            .map(|&i| self.enrolments[i as usize])
            .collect();
        debug_assert!(
            found == looked_through(),
            "{who}'s lessons are out of step with the enrolments"
        );
        found
    }

    /// Whether a lesson of enrolment `e` is held today: one with a fee is asked for only while the
    /// paying household holds it beyond the days of food it tries to keep. A course it cannot spare
    /// the fee for waits till it can (slice B19).
    fn lesson_held(&self, a: &Asking, e: &Enrolment) -> bool {
        e.fee_kcal <= 0.0
            || self
                .household(e.payer)
                .is_some_and(|x| a.food(x) >= a.kept_kcal(x) + f64::from(e.fee_kcal))
    }

    /// The technique person `who` teaches today, if learners are enrolled with them for one
    /// they know that the learner does not yet, whose lesson is held today, and they have not held
    /// today's session (M10c slice EB, second part): the one with the most learners, counted up to
    /// its group, the first enrolled of two alike.
    pub(super) fn teach_facts(&self, ctx: &Ctx, who: PermanentId) -> Option<decide::TeachFacts> {
        if self.enrolments.is_empty() {
            return None;
        }
        let mut mine = self.courses_of(who);
        mine.retain(|e| e.teacher == who);
        if mine.is_empty() {
            return None;
        }
        let a = Asking::of(ctx);
        let p = self.person(who)?;
        let session = SESSION_MIN as f32;
        let mut best: Option<decide::TeachFacts> = None;
        let mut seen: Vec<u16> = Vec::new();
        for e in &mine {
            let t = e.technique;
            if seen.contains(&t) {
                continue;
            }
            seen.push(t);
            if !p.knows(usize::from(t))
                || crate::knowledge::tallied(&self.taught, who, t) >= session
            {
                continue;
            }
            let group = ctx
                .catalog
                .techniques
                .get(usize::from(t))
                .map_or(1, |d| u32::from(d.group.max(1)));
            let learners = mine
                .iter()
                .filter(|o| o.technique == t)
                .filter(|o| {
                    self.person(o.learner)
                        .is_some_and(|q| !q.knows(usize::from(t)))
                        && self.lesson_held(&a, o)
                })
                .count() as u32;
            let learners = learners.min(group);
            if learners > 0 && best.is_none_or(|b| learners > b.learners) {
                best = Some(decide::TeachFacts {
                    technique: t,
                    learners,
                });
            }
        }
        best
    }

    /// The technique person `who` studies today, if they are enrolled to learn one they do not
    /// yet know, whose lesson is held today, and have not studied today's session, with where its
    /// teacher lives and the walk there from `field_key`'s travel field (M10c slice EB, second
    /// part).
    pub(super) fn study_facts(
        &self,
        ctx: &Ctx,
        who: PermanentId,
        field_key: PermanentId,
    ) -> Option<decide::StudyFacts> {
        if self.enrolments.is_empty() {
            return None;
        }
        let mut mine = self.courses_of(who);
        mine.retain(|e| e.learner == who);
        if mine.is_empty() {
            return None;
        }
        let a = Asking::of(ctx);
        let p = self.person(who)?;
        let e = mine.iter().find(|e| {
            !p.knows(usize::from(e.technique))
                && crate::knowledge::tallied(&self.studied, who, e.technique) < SESSION_MIN as f32
                && self.lesson_held(&a, e)
        })?;
        let home = self.household(self.person(e.teacher)?.household)?.home;
        let secs = self
            .homes
            .get(&field_key)?
            .reach
            .seconds_to(cell_of(ctx.map, home))?;
        Some(decide::StudyFacts {
            technique: e.technique,
            at: home,
            walk_min: f64::from(secs) / 60.0,
        })
    }

    /// The household paying for enrolment `e` gives the teacher's the fee of a lesson had, as far as
    /// it holds the food. The fee could be spared when the lesson was asked for
    /// ([`Population::lesson_held`]) and is owed since, whatever the day's meals have left.
    fn pay_for_lesson(&mut self, ctx: &Ctx, e: &Enrolment) {
        let Some(to) = self.person(e.teacher).map(|q| q.household) else {
            return;
        };
        let fee = f64::from(e.fee_kcal);
        if fee > 0.0 && to != e.payer {
            self.pay_food(ctx, e.payer, to, fee);
        }
    }

    /// Yesterday's sessions are credited (M10c slice EB, second part; ADR-0035 §5, amending
    /// ADR-0008 §4): each learner who studied a technique is credited the hours they studied it,
    /// up to the hours their teacher taught it, shared beyond its group among those of that
    /// teacher who studied it; learnt so, they know it from their teacher. The fee is paid for a
    /// day on which hours were credited and no other (slice B19), and the day is noted. Enrolments
    /// end once the learner knows it, or either is no more or the teacher no longer knows it, or
    /// when [`LAPSE_DAYS`] have gone without a lesson.
    pub(super) fn credit_study(&mut self, ctx: &mut Ctx) {
        if self.enrolments.is_empty() {
            self.taught.clear();
            self.studied.clear();
            return;
        }
        let (taught, studied) = (
            std::mem::take(&mut self.taught),
            std::mem::take(&mut self.studied),
        );
        let now = ctx.now;
        let yesterday = now.day_index() - 1;
        let list = self.enrolments.clone();
        // Schoolteachers are paid for yesterday's hours, where work is paid (M10c slice EB, third
        // part).
        self.pay_school(ctx, &taught, &studied, &list);
        // Each session looked up by who and what, and how many came to each teacher's: a town's
        // lessons are too many to look through for every learner.
        let by = |sessions: &[crate::knowledge::Session]| {
            let mut out = Minutes::default();
            for s in sessions {
                *out.entry((s.person, s.technique)).or_default() += s.minutes;
            }
            out
        };
        let (taught, studied) = (by(&taught), by(&studied));
        let minutes =
            |of: &Minutes, who: PermanentId, t: u16| of.get(&(who, t)).copied().unwrap_or(0.0);
        let mut came: FastMap<(PermanentId, u16), usize> = FastMap::default();
        for o in &list {
            if minutes(&studied, o.learner, o.technique) > 0.0 {
                *came.entry((o.teacher, o.technique)).or_default() += 1;
            }
        }
        for (i, e) in list.iter().enumerate() {
            let t = e.technique;
            let attended = minutes(&studied, e.learner, t);
            let held = minutes(&taught, e.teacher, t);
            if attended <= 0.0 || held <= 0.0 {
                continue;
            }
            let Some(def) = ctx.catalog.techniques.get(usize::from(t)) else {
                continue;
            };
            let came = came.get(&(e.teacher, t)).copied().unwrap_or(1).max(1);
            let group = usize::from(def.group.max(1));
            let share = if came <= group {
                held
            } else {
                held * group as f32 / came as f32
            };
            let hours = f64::from(attended.min(share)) / 60.0;
            let learn_h = def.learn_h;
            let learnt = self.person_mut_by_id(e.learner).is_some_and(|p| {
                !p.knows(usize::from(t)) && p.learn(usize::from(t), hours, e.teacher, learn_h, now)
            });
            self.note_tie(
                ctx,
                e.learner,
                e.teacher,
                crate::ties::Act::LearnedFrom,
                hours,
                0.0,
            );
            // Once a day; a world saved before fees fell due at midnight may have paid this one.
            if e.paid < yesterday {
                self.enrolments[i].paid = yesterday;
                self.pay_for_lesson(ctx, e);
            }
            if learnt {
                self.on_known(
                    ctx,
                    e.learner,
                    usize::from(t),
                    KnowSource::Taught(e.teacher),
                );
            }
        }
        let alive = |pop: &Self, id: PermanentId| pop.person(id).is_some();
        // A day of -1 is no day: a course nobody has had a lesson of counts from its beginning.
        let last = |e: &Enrolment| {
            if e.paid < 0 {
                e.since
            } else {
                e.since.max(e.paid)
            }
        };
        let kept: Vec<_> = self
            .enrolments
            .iter()
            .copied()
            .filter(|e| {
                let t = usize::from(e.technique);
                alive(self, e.learner)
                    && self.person(e.teacher).is_some_and(|q| q.knows(t))
                    && self.person(e.learner).is_some_and(|q| !q.knows(t))
                    && yesterday - last(e) < LAPSE_DAYS
            })
            .collect();
        self.enrolments = kept;
        self.index_courses();
    }
}
