//! Learning a craft from another household (M10c slice EB, second part; ADR-0035 §5): a household
//! weighs sending a child to learn, the teacher and the learner give the days to it, the fee is
//! paid and the hours count. Learning at home and beside a member at work is in `knowledge`.

use civ_core::{FastMap, PermanentId, Rng64, SimTime};

use super::knowledge::SESSION_MIN;
use super::{Ctx, Population, cell_of, stores_now};
use crate::decide;
use crate::knowledge::Enrolment;
use crate::params::{Behavior, Catalog, PeopleParams};
use crate::person::{Household, KnowSource, stock_kcal};

/// Keyed-randomness purpose of a household's day of the year for weighing a child's enrolment.
const PURPOSE_ENROL: u64 = 0x656e_726f_6c6d_656e; // "enrolmen"

/// Days without a lesson after which an enrolment ends: a lean season is waited out, a teacher or
/// a learner who has given it up is not (a tuning value). What was learnt stays with the learner.
const LAPSE_DAYS: i64 = 90;

/// What asking for a craft reads besides the people: what a decision has, and a page too.
#[derive(Clone, Copy)]
struct Asking<'a> {
    params: &'a PeopleParams,
    catalog: &'a Catalog,
    now: SimTime,
}

impl<'a> Asking<'a> {
    fn of(ctx: &Ctx<'a>) -> Asking<'a> {
        Asking {
            params: ctx.params,
            catalog: ctx.catalog,
            now: ctx.now,
        }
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

impl Population {
    /// Households whose day of the year it is weigh sending a child to learn a craft (M10c
    /// slice EB, second part); none while no market remembers a trade.
    pub(super) fn enrol_reviews(&mut self, ctx: &mut Ctx, day: i64) {
        self.prune_untaught(day);
        if self.markets.iter().all(|m| m.recent.is_empty()) {
            return;
        }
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

    /// The technique working a recipe that makes good `g` needs, if any: the first such recipe's
    /// own, or the activity's that works it.
    fn technique_making(catalog: &Catalog, g: usize) -> Option<usize> {
        catalog
            .recipes
            .iter()
            .enumerate()
            .filter(|(_, r)| r.outputs.iter().any(|&(o, _)| o == g))
            .find_map(|(ri, r)| {
                r.technique.or_else(|| {
                    catalog
                        .activities
                        .iter()
                        .find(|a| a.recipe == Some(ri))
                        .and_then(|a| catalog.technique_of(a))
                })
            })
    }

    /// Household `h` weighs sending a child to learn a craft (M10c slice EB, second part;
    /// ADR-0035 §5; brief §3.2: a household sends a child for what it can see learning brings):
    /// its oldest child of the study activity's age and under the age of independence not
    /// enrolled, to learn the technique of a good it bought at least twice from one household of
    /// its market, in the trades the market remembers, where none of it knows that technique or is
    /// enrolled to learn it and someone grown of the seller's household knows it; with the seller's most skilled knower, kin
    /// asking no fee and others the fee for a day of care for each day of study, which it must
    /// hold. One enrolment a review.
    fn review_enrolment(&mut self, ctx: &mut Ctx, h: PermanentId) {
        let catalog = ctx.catalog;
        let Some(x) = self.household(h) else {
            return;
        };
        let Some(market) = x.settlement.and_then(|s| self.market(s)) else {
            return;
        };
        let now = ctx.now;
        let from = catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Study)
            .map_or(f64::INFINITY, |a| a.min_age_years);
        let until = ctx.params.family.independent_age;
        let Some(child) = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .filter(|p| (from..until).contains(&p.age_years(now)))
            .filter(|p| !self.enrolments.iter().any(|e| e.learner == p.id))
            .min_by_key(|p| (p.born, p.id))
            .map(|p| p.id)
        else {
            return;
        };
        let mut bought: std::collections::BTreeMap<(PermanentId, u16), u32> = Default::default();
        for t in market
            .recent
            .iter()
            .filter(|t| t.buyer == h && t.seller != h)
        {
            *bought.entry((t.seller, t.good)).or_default() += 1;
        }
        let knows = |pop: &Self, members: &[PermanentId], t: usize| {
            members
                .iter()
                .any(|&m| pop.person(m).is_some_and(|p| p.knows(t)))
        };
        let members = x.members.clone();
        let grown = 16.0;
        let mut chosen = None;
        for ((seller, good), n) in bought {
            if n < 2 {
                continue;
            }
            let Some(t) = Self::technique_making(catalog, usize::from(good)) else {
                continue;
            };
            // Nor a technique someone of it is already enrolled to learn.
            if knows(self, &members, t)
                || self
                    .enrolments
                    .iter()
                    .any(|e| usize::from(e.technique) == t && members.contains(&e.learner))
            {
                continue;
            }
            // A school the polity keeps takes the child first, without a fee (M10c slice EB,
            // third part).
            if let Some(teacher) = self.school_for(h, t) {
                chosen = Some((teacher, seller, t, true));
                break;
            }
            let Some(teacher) = self.knower_in(ctx, seller, t, None, None) else {
                continue;
            };
            if self
                .person(teacher)
                .is_none_or(|p| p.age_years(now) < grown)
            {
                continue;
            }
            chosen = Some((teacher, seller, t, false));
            break;
        }
        // Else letters, for what they visibly bring (M10c slice EE, fourth part; brief
        // m10-services §3.2): where its polity pays the holder of an office that asks a
        // technique, the child is sent to learn it, or the first of what it requires the child
        // does not know, from a school, or else from the holder.
        if chosen.is_none()
            && let Some((holder, office_t)) = self.paid_office_technique(ctx, h)
        {
            let t = self.first_needed(catalog, child, office_t);
            let enrolled = self
                .enrolments
                .iter()
                .any(|e| usize::from(e.technique) == t && members.contains(&e.learner));
            let holder_home = self.person(holder).map(|p| p.household);
            if !knows(self, &members, t) && !enrolled {
                if let Some(teacher) = self.school_for(h, t) {
                    chosen = holder_home.map(|s| (teacher, s, t, true));
                } else if self.person(holder).is_some_and(|p| p.knows(t))
                    && holder_home.is_some_and(|s| s != h)
                {
                    chosen = holder_home.map(|s| (holder, s, t, false));
                }
            }
        }
        let Some((teacher, seller, t, school)) = chosen else {
            return;
        };
        let Ok(technique) = u16::try_from(t) else {
            return;
        };
        self.refresh_kin();
        let kin = school
            || members.iter().any(|&m| {
                self.close_kin(m)
                    .iter()
                    .any(|k| self.person(*k).is_some_and(|q| q.household == seller))
            });
        let Some(x) = self.household(h) else {
            return;
        };
        let fee = if kin { 0.0 } else { self.call_fee(ctx, x) };
        let (params, goods) = (ctx.params, &catalog.goods);
        if crate::person::stock_kcal(&super::stores_now(x, now, params, goods), goods) < fee {
            // Remembered a year, for a school (M10c slice EB, third part).
            self.note_untaught(h, technique, now.day_index());
            return;
        }
        self.untaught
            .retain(|u| !(u.household == h && u.technique == technique));
        self.enrolments.push(Enrolment {
            teacher,
            learner: child,
            technique,
            fee_kcal: fee as f32,
            payer: h,
            since: now.day_index(),
            paid: -1,
        });
        self.index_courses();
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

    /// Household `h` weighs sending a child to learn a craft now: for tests.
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

    /// Whether a lesson of enrolment `e` is held today: its fee, if it has one, is paid only out of
    /// food beyond the days the paying household tries to keep. A course it cannot spare the fee
    /// for waits till it can (slice B19).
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

    /// The household paying for enrolment `e` gives the teacher's the fee of a lesson had, out of
    /// what it holds beyond the days of food it tries to keep.
    fn pay_for_lesson(&mut self, ctx: &Ctx, e: &Enrolment) {
        let Some(to) = self.person(e.teacher).map(|q| q.household) else {
            return;
        };
        let Some(x) = self.household(e.payer) else {
            return;
        };
        let a = Asking::of(ctx);
        let fee = f64::from(e.fee_kcal).min(a.food(x) - a.kept_kcal(x));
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
        let kept: Vec<_> = self
            .enrolments
            .iter()
            .copied()
            .filter(|e| {
                let t = usize::from(e.technique);
                alive(self, e.learner)
                    && self.person(e.teacher).is_some_and(|q| q.knows(t))
                    && self.person(e.learner).is_some_and(|q| !q.knows(t))
                    && yesterday - e.since.max(e.paid) < LAPSE_DAYS
            })
            .collect();
        self.enrolments = kept;
        self.index_courses();
    }
}
