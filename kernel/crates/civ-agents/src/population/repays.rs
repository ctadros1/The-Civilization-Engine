//! Whether a machine is worth having for what a household makes with it in a year (slice B07).
//!
//! A tool that only serves to make what meets people's wants (thread, cloth, garments, books, and
//! the parts of machines that make them) is used as little as those are renewed. Whether its way
//! costs fewer hours a unit, its wear counted ([`Population::cap_unpaid_wants`]), says nothing of
//! that: a jenny spins for a fifth of a wheel's hours, and a family that needs three kilograms of
//! thread a year would never win back what it took to build. So here the hours a year of it saves,
//! over the years it lasts, are set against what it costs. Every other tool is wanted as before.

use civ_core::PermanentId;

use super::market::MATERIAL_DEPTH;
use super::ways::{Ways, full_batch};
use super::worth::meets_want;
use super::{Ctx, Population};
use crate::decide;
use crate::effects::{self, Per, Target, Verb};
use crate::make::{self, Weigh};
use crate::params::{Catalog, GoodUse, RecipeDef};
use crate::person::Household;

/// The most steps from a material to the good it ends in that a year's use is followed over: a
/// guard against a circle of recipes, not a tuning value.
const STEPS: u32 = 8;

/// Whether good `g` is of use in nothing but making: a material nobody burns, pays with or builds
/// with, or a tool no other work asks for, that gives neither power, light nor word.
fn only_made_with(catalog: &Catalog, g: usize) -> bool {
    let Some(d) = catalog.goods.get(g) else {
        return false;
    };
    let plain = match d.purpose {
        GoodUse::Material => {
            d.kcal_per_kg <= 0.0 && d.fuel.is_none() && d.money.is_none() && d.timber.is_none()
        }
        GoodUse::Tool => {
            d.power.is_none()
                && d.light.is_none()
                && d.telegraph.is_none()
                && d.holder.is_none()
                && d.lift.is_none()
                && d.tool.as_ref().is_some_and(|x| x.serves.is_none())
        }
        GoodUse::Food | GoodUse::Fuel | GoodUse::Store => false,
    };
    plain
        && !catalog.activities.iter().any(|a| a.tools.contains(&g))
        && !catalog.buildings.iter().any(|b| b.materials.contains(&g))
        && !catalog.bridges.iter().any(|b| b.good == g)
        && !catalog
            .vehicles
            .iter()
            .any(|v| v.good == g || v.tool == Some(g))
}

/// Whether recipe `r` is worked with good `g`, or takes some of it.
fn asks_for(r: &RecipeDef, g: usize) -> bool {
    r.tools.contains(&g)
        || r.inputs
            .iter()
            .chain(&r.session_inputs)
            .any(|&(x, _)| x == g)
}

/// Whether all that is ever made with tool `t`, whoever knows how, ends in goods that meet a want.
fn only_for_wants(catalog: &Catalog, t: usize) -> bool {
    let mut asked = vec![t];
    let mut next = 0;
    let mut meets = false;
    while let Some(&g) = asked.get(next) {
        next += 1;
        if meets_want(catalog, g) {
            meets = true;
            continue;
        }
        if !only_made_with(catalog, g) {
            return false;
        }
        let mut used = false;
        for r in catalog.recipes.iter().filter(|r| asks_for(r, g)) {
            let Some(&(o, _)) = r.outputs.first() else {
                return false;
            };
            used = true;
            if !asked.contains(&o) {
                asked.push(o);
            }
        }
        // A thing made of nothing else is for some use this does not know.
        if !used {
            return false;
        }
    }
    meets
}

/// What one household goes through in a year of what is made to meet its wants.
struct Year<'a, 'c> {
    pop: &'a Population,
    ctx: &'a Ctx<'c>,
    hh: &'a Household,
    knows: &'a dyn Fn(usize) -> bool,
    /// How safe its food is, 0 to 1: it makes nothing for its wants while it goes short.
    safe: f64,
}

impl Year<'_, '_> {
    /// Units of good `g` it uses up a year, wanting `wants` of each good: what its own wants wear
    /// out, what is made of it for them, a machine's share of its life, and what its settlement's
    /// market asks of a workshop of its own.
    fn uses(&self, g: usize, wants: &[f64], steps: u32) -> f64 {
        let catalog = self.ctx.catalog;
        let Some(d) = catalog.goods.get(g) else {
            return 0.0;
        };
        let wanted = wants.get(g).copied().unwrap_or(0.0).max(0.0);
        let years = effects::years_of_use(d.half_life_days);
        let own = if meets_want(catalog, g) {
            if wanted > 0.0 {
                self.serving_all(g, wants) * self.safe / years
            } else {
                0.0
            }
        } else if d.tool.is_some() {
            wanted / years
        } else {
            self.made_of(g, wants, steps)
        };
        let sells = self.pop.firms.iter().any(|f| {
            f.is_open() && f.owner == self.hh.id && f.lines.iter().any(|&l| usize::from(l) == g)
        });
        if sells {
            own + self.pop.needs_a_year(self.ctx, self.hh, g, true)
        } else {
            own
        }
    }

    /// Units of good `g` that go into what it makes of it in a year, by the way it knows that takes
    /// the most of it.
    fn made_of(&self, g: usize, wants: &[f64], steps: u32) -> f64 {
        let Some(steps) = steps.checked_sub(1) else {
            return 0.0;
        };
        let mut most: Vec<(usize, f64)> = Vec::new();
        for r in &self.ctx.catalog.recipes {
            let takes: f64 = r.inputs.iter().filter(|x| x.0 == g).map(|x| x.1).sum();
            if takes <= 0.0 || !r.technique.is_none_or(self.knows) {
                continue;
            }
            let Some(&(o, per)) = r.outputs.first().filter(|x| x.1 > 0.0) else {
                continue;
            };
            match most.iter_mut().find(|x| x.0 == o) {
                Some(x) => x.1 = x.1.max(takes / per),
                None => most.push((o, takes / per)),
            }
        }
        most.iter()
            .map(|&(o, each)| each * self.uses(o, wants, steps))
            .sum()
    }

    /// How many of good `g` would serve all of them, shared evenly with whatever else they want
    /// that meets the same want.
    fn serving_all(&self, g: usize, wants: &[f64]) -> f64 {
        let catalog = self.ctx.catalog;
        let people = self.hh.members.len() as f64;
        let mut most: f64 = 0.0;
        for e in catalog.effects.of(g).filter(|e| e.verb == Verb::Serve) {
            let Target::Want(w) = e.target else {
                continue;
            };
            let Some(want) = catalog.effects.wants.get(w) else {
                continue;
            };
            if e.amount <= 0.0 || !want.needs.iter().all(|&t| (self.knows)(t)) {
                continue;
            }
            let served = match want.per {
                Per::Person => people,
                Per::Household => people.min(1.0),
            };
            let meets = |x: usize| {
                let mut of = catalog.effects.of(x);
                of.any(|e| e.verb == Verb::Serve && e.target == Target::Want(w))
            };
            let alike = wants.iter().enumerate();
            let alike = alike.filter(|&(x, &n)| n > 0.0 && meets(x)).count();
            most = most.max(served / e.amount / alike.max(1) as f64);
        }
        most
    }
}

impl Population {
    /// Leaves household `hh`, holding `stores`, wanting no tool it lacks that only serves to make
    /// what meets its wants ([`only_for_wants`]), unless what it goes through in a year of it
    /// ([`Year::uses`]) would win back the tool's cost over the years it lasts, against the best
    /// way at hand without it. One whose product nobody at home has a use for is not wanted at all;
    /// one that makes what nothing else at hand does, and is used, is wanted as before. What it can
    /// put no figure on counts for the work alone. Read last, when the goods that meet its wants
    /// are known.
    pub(super) fn cap_wants_by_the_year(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
        wants: &mut [f64],
    ) {
        let catalog = ctx.catalog;
        if !catalog.effects.has(Verb::Serve) {
            return;
        }
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let mut lacks: Vec<usize> = (0..wants.len())
            .filter(|&t| {
                wants[t] > 0.0
                    && held(t) < decide::MIN_TOOL
                    && !meets_want(catalog, t)
                    && only_for_wants(catalog, t)
            })
            .collect();
        if lacks.is_empty() {
            return;
        }
        let year = Year {
            pop: self,
            ctx,
            hh,
            knows,
            safe: self.food_security(ctx, hh, stores),
        };
        let weigh = Ways::new(self, ctx, hh, stores, costs);
        // A machine not worth having needs none of the parts another would make, so what is left is
        // asked again until all of it is worth having.
        while let Some(i) = lacks
            .iter()
            .position(|&t| !repays(&year, &weigh, t, wants, knows))
        {
            wants[lacks.remove(i)] = 0.0;
        }
    }

    /// Units of good `g` household `household` goes through in a year for its wants as it stands
    /// ([`Year::uses`]): for tests. Nothing for a household that is not there.
    #[doc(hidden)]
    pub fn uses_a_year_for_tests(&self, ctx: &Ctx, household: PermanentId, g: usize) -> f64 {
        let Some(hh) = self.household(household) else {
            return 0.0;
        };
        let stores = super::stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let knows = |t: usize| self.household_knows(&hh.members, t);
        let costs = || self.own_costs_of(ctx, hh);
        let wants = self.household_wants(ctx, hh, &stores, &knows, &costs);
        let year = Year {
            pop: self,
            ctx,
            hh,
            knows: &knows,
            safe: self.food_security(ctx, hh, &stores),
        };
        year.uses(g, &wants, STEPS)
    }
}

/// Whether tool `t` is worth having for what `year`'s household makes in a year, wanting `wants` of
/// each good: whether the hours it saves a unit, for the units it would make over its life, come to
/// more than it costs.
fn repays(
    year: &Year<'_, '_>,
    weigh: &Ways<'_, '_>,
    t: usize,
    wants: &[f64],
    knows: &dyn Fn(usize) -> bool,
) -> bool {
    let catalog = year.ctx.catalog;
    let Some(d) = catalog.goods.get(t) else {
        return true;
    };
    let years = effects::years_of_use(d.half_life_days);
    let life_h = make::life_of(&catalog.goods, t);
    let known = |r: &RecipeDef| r.technique.is_none_or(knows);
    // Of each good it makes, the hours it saves over its life by the best way it is worked in.
    let mut saves: Vec<(usize, f64)> = Vec::new();
    for (ri, r) in catalog.recipes.iter().enumerate() {
        if !r.tools.contains(&t) || !known(r) {
            continue;
        }
        let Some(&(out, per)) = r.outputs.first().filter(|x| x.1 > 0.0) else {
            continue;
        };
        let a_year = year.uses(out, wants, STEPS);
        if a_year <= 0.0 {
            continue;
        }
        // No more at once than a year of it: a machine set up for one thing costs its setting up.
        let batch = full_batch(r).min(a_year);
        let others: Vec<usize> = weigh
            .makers(out)
            .iter()
            .copied()
            .filter(|&o| {
                let x = &catalog.recipes[o];
                o != ri && !x.tools.contains(&t) && known(x) && weigh.at_hand(o)
            })
            .collect();
        let least = |hours: &dyn Fn(usize) -> Option<f64>| {
            let all = others.iter().copied();
            all.filter_map(hours).reduce(f64::min)
        };
        let priced =
            least(&|o| weigh.hours(o, out, batch)).zip(weigh.hours_beside(r, out, batch, t));
        // Where it can put no figure on what they are made of, by the work alone.
        let Some((without, with)) =
            priced.or_else(|| least(&|o| weigh.work_h(o, out)).zip(weigh.work_h(ri, out)))
        else {
            return true;
        };
        let most = if r.unit_h > 0.0 {
            life_h * per / r.unit_h
        } else {
            f64::INFINITY
        };
        let saved = (without - with).max(0.0) * (a_year * years).min(most);
        match saves.iter_mut().find(|x| x.0 == out) {
            Some(x) => x.1 = x.1.max(saved),
            None => saves.push((out, saved)),
        }
    }
    if saves.is_empty() {
        return false;
    }
    let saved: f64 = saves.iter().map(|x| x.1).sum();
    // One it can put no figure on, for want of anywhere to get its iron, costs the work of making it
    // at the least.
    let work = || {
        let ways = weigh.makers(t).iter().copied();
        ways.filter_map(|m| weigh.work_h(m, t)).reduce(f64::min)
    };
    let cost = weigh.price(t, MATERIAL_DEPTH).or_else(work);
    cost.is_none_or(|cost| saved > cost)
}
