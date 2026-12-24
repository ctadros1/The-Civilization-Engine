//! Learning a craft from another household (M10c slice EB, second part; ADR-0035 §5): a household
//! weighs sending a child to learn, the teacher and the learner give the days to it, the fee is
//! paid and the hours count. Learning at home and beside a member at work is in `knowledge`.

use civ_core::{PermanentId, Rng64};

use super::knowledge::SESSION_MIN;
use super::{Ctx, Population, cell_of};
use crate::decide;
use crate::params::{Behavior, Catalog};
use crate::person::KnowSource;

/// Keyed-randomness purpose of a household's day of the year for weighing a child's enrolment.
const PURPOSE_ENROL: u64 = 0x656e_726f_6c6d_656e; // "enrolmen"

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
        self.enrolments.push(crate::knowledge::Enrolment {
            teacher,
            learner: child,
            technique,
            fee_kcal: fee as f32,
            payer: h,
            since: now.day_index(),
            paid: -1,
        });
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

    /// The technique person `who` teaches today, if learners are enrolled with them for one
    /// they know that the learner does not yet, and they have not held today's session (M10c
    /// slice EB, second part): the one with the most learners, counted up to its group, the
    /// first enrolled of two alike.
    pub(super) fn teach_facts(&self, ctx: &Ctx, who: PermanentId) -> Option<decide::TeachFacts> {
        if self.enrolments.is_empty() {
            return None;
        }
        let p = self.person(who)?;
        let session = SESSION_MIN as f32;
        let mut best: Option<decide::TeachFacts> = None;
        for e in self.enrolments.iter().filter(|e| e.teacher == who) {
            let t = e.technique;
            if !p.knows(usize::from(t))
                || crate::knowledge::tallied(&self.taught, who, t) >= session
                || best.is_some_and(|b| b.technique == t)
            {
                continue;
            }
            let group = ctx
                .catalog
                .techniques
                .get(usize::from(t))
                .map_or(1, |d| u32::from(d.group.max(1)));
            let learners = self
                .enrolments
                .iter()
                .filter(|o| o.teacher == who && o.technique == t)
                .filter(|o| {
                    self.person(o.learner)
                        .is_some_and(|q| !q.knows(usize::from(t)))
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
    /// yet know and have not studied today's session, with where its teacher lives and the walk
    /// there from `field_key`'s travel field (M10c slice EB, second part).
    pub(super) fn study_facts(
        &self,
        ctx: &Ctx,
        who: PermanentId,
        field_key: PermanentId,
    ) -> Option<decide::StudyFacts> {
        if self.enrolments.is_empty() {
            return None;
        }
        let p = self.person(who)?;
        let e = self.enrolments.iter().find(|e| {
            e.learner == who
                && !p.knows(usize::from(e.technique))
                && crate::knowledge::tallied(&self.studied, who, e.technique) < SESSION_MIN as f32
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

    /// Learner `who` studied technique `t` today (M10c slice EB, second part): the household
    /// paying for it gives the teacher's the day's fee, once a day; one that cannot pay it all
    /// pays what it holds, and the enrolment ends.
    pub(super) fn pay_study_fee(&mut self, ctx: &Ctx, who: PermanentId, t: u16) {
        let day = ctx.now.day_index();
        let Some(i) = self
            .enrolments
            .iter()
            .position(|e| e.learner == who && e.technique == t && e.paid < day)
        else {
            return;
        };
        self.enrolments[i].paid = day;
        let e = self.enrolments[i];
        let fee = f64::from(e.fee_kcal);
        let Some(to) = self.person(e.teacher).map(|q| q.household) else {
            return;
        };
        if fee > 0.0 && self.pay_food(ctx, e.payer, to, fee) + 1e-6 < fee {
            self.enrolments
                .retain(|o| !(o.learner == who && o.technique == t));
        }
    }

    /// Yesterday's sessions are credited (M10c slice EB, second part; ADR-0035 §5, amending
    /// ADR-0008 §4): each learner who studied a technique is credited the hours they studied it,
    /// up to the hours their teacher taught it, shared beyond its group among those of that
    /// teacher who studied it; learnt so, they know it from their teacher. Enrolments end once
    /// the learner knows it, or either is no more or the teacher no longer knows it.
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
        let list = self.enrolments.clone();
        // Schoolteachers are paid for yesterday's hours, where work is paid (M10c slice EB, third
        // part).
        self.pay_school(ctx, &taught, &studied, &list);
        for e in &list {
            let t = e.technique;
            let attended = crate::knowledge::tallied(&studied, e.learner, t);
            let held = crate::knowledge::tallied(&taught, e.teacher, t);
            if attended <= 0.0 || held <= 0.0 {
                continue;
            }
            let Some(def) = ctx.catalog.techniques.get(usize::from(t)) else {
                continue;
            };
            let came = list
                .iter()
                .filter(|o| o.teacher == e.teacher && o.technique == t)
                .filter(|o| crate::knowledge::tallied(&studied, o.learner, t) > 0.0)
                .count()
                .max(1);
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
            })
            .collect();
        self.enrolments = kept;
    }
}
