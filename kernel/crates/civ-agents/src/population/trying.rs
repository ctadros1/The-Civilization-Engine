//! Trying toward a technique not known yet: what a household's trouble makes worth an hour of
//! trying (ADR-0008 §3).

use civ_core::Handle;
use civ_core::time::MINUTES_PER_DAY;

use super::{Ctx, Population};
use crate::decide;
use crate::history::Reason;
use crate::person::{Household, Person};

impl Population {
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
