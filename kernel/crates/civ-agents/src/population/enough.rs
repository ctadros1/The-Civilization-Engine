//! When enough is made (ADR-0032 §2, amended 2026-12-31): a day by the minute weighs what is wanted
//! again after every session, and a day lived by household lives the sessions its parts were weighed
//! at. So the want an option was weighed by goes with it ([`Enough`]), and is asked again of the
//! household's stores and books: when a part's time is shared out, and before each repetition.

use super::resolution::work_minutes;
use super::*;
use crate::decide::Enough;
use crate::params::RecipeDef;

/// What of a recipe's output is wanted, as its weighing found it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Want {
    /// What it is counted by.
    pub measure: Measure,
    /// How much of it is wanted beyond what is held, or the level of it.
    pub wanted: f64,
    /// Less than this is not worth a session.
    pub least: f64,
    /// What a unit of the recipe brings toward it.
    pub per_unit: f64,
    /// Whether it comes only whole.
    pub whole: bool,
}

impl Want {
    /// `wanted` more of good `good`, of which a unit of the recipe makes `per_unit`.
    pub(super) fn made(good: usize, wanted: f64, per_unit: f64) -> Self {
        Want {
            measure: Measure::Made(good),
            wanted,
            least: 0.0,
            per_unit,
            whole: false,
        }
    }

    /// When sessions of `units` of `recipe` have met it.
    pub(super) fn enough(self, recipe: &RecipeDef, units: f64) -> Enough {
        let work_h = units.max(0.0) * recipe.unit_h;
        Enough {
            measure: self.measure,
            from: 0.0,
            wanted: self.wanted,
            least: self.least,
            session: units * self.per_unit,
            units,
            setup: recipe.session_h / (recipe.session_h + work_h).max(1e-9),
            whole: self.whole,
        }
    }
}

impl Population {
    /// Notes with each option of `plan`, just weighed for person `h`, what its want had been
    /// counted at then, so that what is made or fetched after it can be told.
    pub(super) fn note_wants(&self, ctx: &Ctx, h: Handle<Person>, plan: &mut resolution::Planned) {
        let Some(x) = self.people.get(h).and_then(|p| self.household(p.household)) else {
            return;
        };
        for c in &mut plan.cands {
            if let Some(e) = &mut c.enough {
                e.from = moved(ctx, x, c.scored.def, e.measure).unwrap_or(0.0);
            }
        }
    }

    /// Minutes of work left to do for person `h` on option `cand`, as a member who weighed it now
    /// would find: none once what it was chosen for is had, or nothing is left to make it of.
    /// `None` where a whole session of it is wanted still, or it has no such measure.
    pub(super) fn minutes_wanted(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        cand: &decide::Candidate,
    ) -> Option<u32> {
        if let Some(left) = self.mill_minutes(ctx, h, cand) {
            return Some(left);
        }
        let sessions = self.sessions_wanted(ctx, h, cand, &OnceCell::new());
        (sessions < 1.0).then(|| (f64::from(work_minutes(cand)) * sessions).round() as u32)
    }

    /// Sessions of option `cand` person `h`'s household wants still, a fraction for one worked only
    /// in part; without limit where it has no such measure. `stores` keeps what the household holds
    /// now from one option to the next.
    pub(super) fn sessions_wanted(
        &self,
        ctx: &Ctx,
        h: Handle<Person>,
        cand: &decide::Candidate,
        stores: &OnceCell<Vec<f64>>,
    ) -> f64 {
        let Some(enough) = cand.enough else {
            return f64::INFINITY;
        };
        let def = ctx.catalog.activities.get(usize::from(cand.scored.def));
        let who = self.people.get(h);
        let home = who.and_then(|p| self.household(p.household));
        let (Some(def), Some(p), Some(x)) = (def, who, home) else {
            return f64::INFINITY;
        };
        let goods = &ctx.catalog.goods;
        let stores = || stores.get_or_init(|| stores_now(x, ctx.now, ctx.params, goods));
        let mut makings = f64::INFINITY;
        if let Some((ri, r)) = def
            .recipe
            .and_then(|ri| Some((ri, ctx.catalog.recipes.get(ri)?)))
        {
            // While a batch of it burns there is nothing to do; one whose days are past is opened,
            // whatever is left to make another of.
            let today = ctx.now.day_index();
            let mut waits = false;
            for b in x.batches.iter().filter(|b| b.recipe == ri) {
                if b.ends_day > today {
                    return 0.0;
                }
                waits = true;
            }
            if !waits {
                makings = self.makings(ctx, (p, x), r, stores());
            }
        }
        let now = match enough.measure {
            Measure::Food { also } => {
                let step = also.map_or(0.0, |g| {
                    let held = stores().get(g).copied().unwrap_or(0.0).max(0.0);
                    held * goods.get(g).map_or(0.0, |d| d.kcal_per_kg)
                });
                food_kcal(stores(), goods).0 + step
            }
            measure => moved(ctx, x, cand.scored.def, measure).unwrap_or(0.0),
        };
        enough.sessions(now, makings, work_minutes(cand))
    }

    /// Units of `recipe` what household `x` holds in `stores` would make now, worked by its member
    /// `p`: what the session itself would find, the hearth's days of fuel kept from what is no food.
    fn makings(
        &self,
        ctx: &Ctx,
        (p, x): (&Person, &Household),
        recipe: &RecipeDef,
        stores: &[f64],
    ) -> f64 {
        let (params, goods) = (ctx.params, &ctx.catalog.goods);
        let reserve_ok = may_eat_reserve(p, ctx.now, params);
        let protected = if reserve_ok {
            self.protected_seed_of(ctx, x.id)
        } else {
            Vec::new()
        };
        let kept = recipe
            .outputs
            .first()
            .and_then(|&(g, _)| goods.get(g))
            .is_some_and(|d| d.purpose != GoodUse::Food);
        let fuel_day = fuel_per_day(params, x.members.len(), ctx.now.day_index());
        let knows = |t: usize| self.household_knows(&x.members, t);
        let have = |g: usize| {
            let held = make::available(stores, goods, g, reserve_ok, &protected);
            if kept {
                (held - market::hearth_keep(params, goods, g, fuel_day, &knows)).max(0.0)
            } else {
                held
            }
        };
        make::units_from_inputs(recipe, &have)
    }
}

/// What household `x`'s books have counted so far of what `measure` counts for activity `def`;
/// `None` where it is a level of the stores, or no good is known for it.
fn moved(ctx: &Ctx, x: &Household, def: u16, measure: Measure) -> Option<f64> {
    let (flow, good) = match measure {
        Measure::Food { .. } => return None,
        Measure::Made(g) => (Flow::Made, g),
        Measure::Used(g) => (Flow::Used, g),
        Measure::Fetched => {
            let a = ctx.catalog.activities.get(usize::from(def))?;
            let grown = || Some(ctx.land_params.resources.get(a.resource?)?.good);
            (Flow::Got, a.digs.or(a.picks).or_else(grown)?)
        }
    };
    Some(x.flows.get(flow, good))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A want of `wanted`, of which a session of ten units brings ten.
    fn want(wanted: f64) -> Enough {
        Enough {
            measure: Measure::Made(0),
            from: 5.0,
            wanted,
            least: 0.0,
            session: 10.0,
            units: 10.0,
            setup: 0.0,
            whole: false,
        }
    }

    #[test]
    fn sessions_are_wanted_for_what_is_left_of_the_want_and_no_more() {
        let many = f64::INFINITY;
        // Fifteen wanted since the books stood at five: a session and half of one.
        assert_eq!(want(15.0).sessions(5.0, many, 100), 1.5);
        assert_eq!(want(15.0).sessions(15.0, many, 100), 0.5);
        assert_eq!(want(15.0).sessions(20.0, many, 100), 0.0);
        assert_eq!(want(15.0).sessions(40.0, many, 100), 0.0);
        // The last half costs its setting up whole: a fifth of a session, and half the rest.
        let slow = Enough {
            setup: 0.2,
            ..want(15.0)
        };
        assert!((slow.sessions(15.0, many, 100) - 0.6).abs() < 1e-12);
        // Less than is worth a session is none.
        let least = Enough {
            least: 6.0,
            ..want(15.0)
        };
        assert_eq!(least.sessions(15.0, many, 100), 0.0);
        assert_eq!(least.sessions(13.0, many, 100), 0.7);
    }

    #[test]
    fn a_session_rounded_to_its_minutes_is_enough() {
        let many = f64::INFINITY;
        // Of a hundred minutes, half a minute's work short is done, and a minute's near the whole
        // is the whole.
        assert_eq!(want(10.0).sessions(14.95, many, 100), 0.0);
        assert_eq!(want(10.05).sessions(5.0, many, 100), 1.0);
        assert_eq!(want(9.95).sessions(5.0, many, 100), 1.0);
        let whole = Enough {
            whole: true,
            ..want(20.0)
        };
        assert_eq!(whole.sessions(5.0, many, 100), 2.0);
        assert_eq!(whole.sessions(14.95, many, 100), 1.0);
        assert_eq!(whole.sessions(17.0, many, 100), 1.0);
        assert_eq!(whole.sessions(24.95, many, 100), 0.0);
    }

    #[test]
    fn a_load_of_which_nothing_has_come_is_gone_for_however_little_is_wanted() {
        let many = f64::INFINITY;
        // Less than a minute's work of it, as fifty grams of what is dug by the basket.
        let little = Enough {
            whole: true,
            ..want(0.05)
        };
        assert_eq!(little.sessions(5.0, many, 100), 1.0);
        assert_eq!(little.sessions(5.01, many, 100), 0.0);
        assert_eq!(little.sessions(15.0, many, 100), 0.0);
        // A session that is all of a minute long is still one.
        let short = Enough {
            whole: true,
            ..want(10.0)
        };
        assert_eq!(short.sessions(5.0, many, 1), 1.0);
        assert_eq!(short.sessions(5.0, 0.0, 1), 0.0);
    }

    #[test]
    fn nothing_is_worked_beyond_its_makings() {
        assert_eq!(want(50.0).sessions(5.0, 20.0, 100), 2.0);
        assert_eq!(want(50.0).sessions(5.0, 3.0, 100), 0.3);
        assert_eq!(want(50.0).sessions(5.0, 0.0, 100), 0.0);
        // Where setting up is all the work, any of it takes the whole session.
        let at_once = Enough {
            setup: 1.0,
            ..want(5.0)
        };
        assert_eq!(at_once.sessions(5.0, 100.0, 100), 1.0);
        assert_eq!(at_once.sessions(5.0, 0.0, 100), 0.0);
        assert_eq!(at_once.sessions(10.0, 100.0, 100), 0.0);
    }
}
