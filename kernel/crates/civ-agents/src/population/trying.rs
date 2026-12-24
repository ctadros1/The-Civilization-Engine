//! Trying toward a technique not known yet: what a household's trouble makes worth an hour of
//! trying (ADR-0008 §3).

use civ_core::Handle;
use civ_core::time::MINUTES_PER_DAY;

use super::{Ctx, LEAN_FUEL_DAYS, Population, energy_now, fuel_kg, fuel_per_day, stores_now};
use crate::history::Reason;
use crate::params::GoodUse;
use crate::person::{Household, Person};
use crate::tallies::{LOOK_DAYS, Look};
use crate::{decide, make};

impl Population {
    /// The week's look at the households whose day it is ([`LOOK_DAYS`]): what each goes without
    /// that it needs, and who in it is ill or hungry, kept in its tallies (slice B06). It reads
    /// households one at a time, each by itself, and changes nothing else.
    pub(super) fn look_at_households(&mut self, ctx: &Ctx) {
        let day = ctx.now.day_index();
        let due: Vec<_> = self
            .households
            .iter()
            .filter(|(_, x)| {
                !x.members.is_empty() && (day + x.id.get() as i64).rem_euclid(LOOK_DAYS) == 0
            })
            .map(|(hd, x)| (hd, self.look_at(ctx, x)))
            .collect();
        for (hd, look) in due {
            if let Some(x) = self.households.get_mut(hd) {
                x.tallies.looked(day, &look);
            }
        }
    }

    /// What a look at household `x` finds today: each tool its work needs of which it has not one
    /// in working order, fuel when it has less than a day's, and the shares of its members ill and
    /// short of a day's food in their bodies.
    fn look_at(&self, ctx: &Ctx, x: &Household) -> Look {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let day = now.day_index();
        let stores = stores_now(x, now, params, goods);
        let members = || x.members.iter().filter_map(|&m| self.person(m));
        let ages: Vec<f64> = members().map(|p| p.age_years(now)).collect();
        let knows = |t: usize| members().any(|p| p.knows(t));
        let wants = make::tool_wants_for(ctx.catalog, &ages, params.family.independent_age, &knows);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0);
        let mut lacked: Vec<u16> = (0..goods.len())
            .filter(|&g| wants[g] > 0.0 && make::tools_for(goods, g, &held) < 1.0)
            .map(|g| g as u16)
            .collect();
        let fuel_day = fuel_per_day(params, x.members.len(), day);
        if fuel_kg(&stores, goods) < LEAN_FUEL_DAYS * fuel_day
            && let Some(g) = goods.iter().position(|g| g.purpose == GoodUse::Fuel)
        {
            lacked.push(g as u16);
        }
        let share = |n: usize| n as f32 / x.members.len().max(1) as f32;
        let short = -params.household.daily_kcal_per_person;
        Look {
            lacked,
            ill: share(members().filter(|p| self.sickness.ill(p.id, day)).count()),
            hungry: share(
                members()
                    .filter(|p| energy_now(p, now, params) <= short)
                    .count(),
            ),
        }
    }

    /// Trying toward a technique that would answer a problem at home (ADR-0008 §3): the one
    /// whose problem would cost household `hh`, holding `stores` and eating `kcal_day` a day, the
    /// most food, among those the person at `h` could find.
    pub(super) fn try_option(
        &self,
        ctx: &Ctx,
        h: Handle<Person>,
        hh: &Household,
        stores: &[f64],
        kcal_day: f64,
    ) -> Result<decide::TryOption, Reason> {
        let (now, params, catalog) = (ctx.now, ctx.params, ctx.catalog);
        let goods = &catalog.goods;
        let try_gap_min = (params.knowledge.try_gap_days * MINUTES_PER_DAY as f64) as i64;
        let p = self.people.get(h).ok_or(Reason::NoProblem)?;
        if p.tried
            .is_some_and(|t| now.minutes() - t.minutes() < try_gap_min)
        {
            return Err(Reason::TriedLately);
        }
        let half = (params.decision.trip_half_worth_days * kcal_day).max(1.0);
        let knows = |t: usize| p.knows(t);
        let mut best: Option<(f64, usize)> = None;
        for (t, def) in catalog.techniques.iter().enumerate() {
            if def.answers_spoilage.is_empty()
                || p.knows(t)
                || !crate::knowledge::could_find(catalog, t, &knows, stores)
            {
                continue;
            }
            let kcal = crate::knowledge::spoiling_kcal(
                goods,
                stores,
                hh.sheltered,
                kcal_day,
                &def.answers_spoilage,
            );
            let share = kcal / (kcal + half);
            if best.is_none_or(|(b, _)| share > b) {
                best = Some((share, t));
            }
        }
        let (share, t) = best
            .filter(|&(share, _)| share >= crate::knowledge::MIN_PROBLEM_SHARE)
            .ok_or(Reason::NoProblem)?;
        Ok(decide::TryOption {
            technique: t as u16,
            points: params.knowledge.w_try * share,
        })
    }
}
