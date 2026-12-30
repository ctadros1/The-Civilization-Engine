//! What a household wants: the one place its wants are listed (slice B05). A decision, what the
//! household keeps back from sale and what it would buy all read this list, so nothing it wants
//! for itself is offered to its neighbours, and nothing is made that it would not keep.

use civ_core::PermanentId;
use civ_land::CropAid;

use super::{Ctx, Population, light_hour_cost, stores_now};
use crate::effects::{self, Per, Target, Verb};
use crate::farm;
use crate::make;
use crate::params::{ActivityDef, Catalog};
use crate::person::{Household, stock_kcal};

/// How many times faster activity `def` goes for a household that holds `stores` (the verb
/// `work`): 1 without a good that helps at it. What plans the work and what does it both ask
/// here, so that a session is planned to make what it makes. Read by making, at home and at a
/// workshop, and by a household's work in its fields; the hours a way of making is weighed by, and
/// hired reapers and sowers, do not count it yet.
pub(super) fn work_factor(catalog: &Catalog, stores: &[f64], def: &ActivityDef) -> f64 {
    let is = |a: usize| catalog.activities.get(a).is_some_and(|x| x.id == def.id);
    catalog.effects.work(stores, &is)
}

/// What the goods in `stores` do for a field of crop `crop` (the verbs `season` and `soil`):
/// nothing without a good that helps.
pub(super) fn crop_aid(catalog: &Catalog, stores: &[f64], crop: usize) -> CropAid {
    CropAid {
        season: catalog.effects.season(stores, crop),
        soil_n_kg_ha: catalog.effects.soil(stores, crop),
    }
}

/// The share of the food that would see it to its next harvest a household holds before it counts
/// anything beyond food, fuel, tools and a roof as worth an hour: from here its wants rise in
/// proportion, to their whole at all of it (a tuning value, slice B05).
const SECURE_FROM: f64 = 0.75;

/// The most of one good for a want a household weighs keeping: a guard for the count, not a
/// tuning value.
const MOST_WEIGHED: f64 = 256.0;

/// The most of its worth making a good that meets a want is taken to leave: short of all of it, by
/// which it is told from a tool, whose materials count whole.
pub(super) const MOST_SHARE: f64 = 0.999;

/// The share of `worth` left to one who gets for `cost` hours what is worth that, 0 to
/// [`MOST_SHARE`]: nothing where nobody can say what it costs.
pub(super) fn left_of(worth: f64, cost: Option<f64>) -> f64 {
    match cost {
        Some(c) if worth > 0.0 => (1.0 - c / worth).clamp(0.0, MOST_SHARE),
        _ => 0.0,
    }
}

/// The lesser of two costs, of those there are.
fn least(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// Whether good `g` is held only to meet a want: one that is a light or gives power, or that work
/// needs, is wanted for that.
pub(super) fn meets_want(catalog: &Catalog, g: usize) -> bool {
    catalog.effects.serves(g)
        && catalog.goods.get(g).is_some_and(|d| {
            d.light.is_none()
                && d.power.is_none()
                && d.tool
                    .as_ref()
                    .is_some_and(|t| t.per_worker <= 0.0 && t.serves.is_none())
        })
}

/// What one more of good `g` is worth over its life to a household of `people` who hold
/// `held(good)` of each, their food safe, and whether some of them go without what it gives:
/// hours of their own work. For each want it meets, of those the household has (`knows` the
/// techniques one of them knows), the want's hours a year by what the good adds
/// ([`effects::Met::gain`]), what is held counted first, for its mean life.
fn worth_over_life(
    catalog: &Catalog,
    people: f64,
    held: &dyn Fn(usize) -> f64,
    knows: &dyn Fn(usize) -> bool,
    g: usize,
) -> (f64, bool) {
    let mut a_year = 0.0;
    let mut anew = false;
    for e in catalog.effects.of(g).filter(|e| e.verb == Verb::Serve) {
        let Target::Want(w) = e.target else {
            continue;
        };
        let Some(want) = catalog.effects.wants.get(w) else {
            continue;
        };
        if !want.needs.iter().all(|&t| knows(t)) {
            continue;
        }
        let people = match want.per {
            Per::Person => people,
            Per::Household => people.min(1.0),
        };
        let met = catalog.effects.met(w, held);
        a_year += want.hours_per_year * met.gain(people, e.amount, e.quality);
        anew |= met.leaves_some(people);
    }
    let half_life = catalog.goods.get(g).map_or(0.0, |d| d.half_life_days);
    (a_year * effects::years_of_use(half_life), anew)
}

impl Population {
    /// Days of food household `hh` looks ahead to: to its next harvest, and the margin it likes.
    pub(super) fn food_outlook_days(&self, ctx: &Ctx, hh: &Household) -> f64 {
        let (params, catalog) = (ctx.params, ctx.catalog);
        catalog.crops.get(params.farm.crop).map_or(0.0, |c| {
            farm::days_to_harvest(c, self.fields_of(ctx.land, hh.id), ctx.now.day_index())
                + params.household.harvest_margin_days
        })
    }

    /// How safe household `hh`, holding `stores`, is in its food, 0 to 1: what its wants beyond
    /// food, fuel, tools and a roof count for. Whole with food to its next harvest, and nothing
    /// from [`SECURE_FROM`] of that down, so that nobody weaves, buys or fetches for it while
    /// they go short.
    pub(super) fn food_security(&self, ctx: &Ctx, hh: &Household, stores: &[f64]) -> f64 {
        let food = stock_kcal(stores, &ctx.catalog.goods);
        if food <= 0.0 {
            return 0.0;
        }
        let a_day = hh.members.len().max(1) as f64 * ctx.params.household.daily_kcal_per_person;
        let enough = self.food_outlook_days(ctx, hh) * a_day;
        if enough <= 0.0 {
            return 1.0;
        }
        ((food / enough - SECURE_FROM) / (1.0 - SECURE_FROM)).clamp(0.0, 1.0)
    }

    /// What one more of good `g` is worth to household `hh`, holding `stores`, over its life,
    /// hours of its own work: the most it would spend on it, in work or in payment
    /// ([`worth_over_life`], by how safe its food is). `None` for a good that meets no want,
    /// whose worth is the work it does.
    pub(super) fn next_worth(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        knows: &dyn Fn(usize) -> bool,
        g: usize,
    ) -> Option<f64> {
        if !meets_want(ctx.catalog, g) {
            return None;
        }
        let held = |x: usize| stores.get(x).copied().unwrap_or(0.0).max(0.0);
        let people = hh.members.len() as f64;
        let (worth, _) = worth_over_life(ctx.catalog, people, &held, knows, g);
        if worth <= 0.0 {
            return Some(0.0);
        }
        Some(worth * self.food_security(ctx, hh, stores))
    }

    /// The most household `hh`, holding `stores`, would give for one of good `g`, hours of its own
    /// work, whose own cost of one is `own`: that cost, and for a good that meets a want no more
    /// than its worth over its life ([`Self::next_worth`]). `None` where it can neither make it
    /// nor say what it is worth.
    pub(super) fn most_for(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        g: usize,
        own: Option<f64>,
    ) -> Option<f64> {
        let knows = |t: usize| self.household_knows(&hh.members, t);
        match self.next_worth(ctx, hh, stores, &knows, g) {
            Some(worth) => Some(own.map_or(worth, |c| c.min(worth))),
            None => own,
        }
    }

    /// By good, the share of its worth each good that meets a want, of those household `hh`
    /// `needs`, leaves it over its own cost of making one: what the work of making it, and of
    /// fetching what it is made of, counts for beside a tool's whole. 1 for every other good, and
    /// empty where no good meets a want.
    pub(super) fn want_shares(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
        needs: &[f64],
    ) -> Vec<f64> {
        if !ctx.catalog.effects.has(Verb::Serve) {
            return Vec::new();
        }
        let own = std::cell::OnceCell::new();
        let share = |g: usize| {
            if needs[g] <= 0.0 {
                return 1.0;
            }
            let Some(worth) = self.next_worth(ctx, hh, stores, knows, g) else {
                return 1.0;
            };
            let own: &Vec<Option<f64>> = own.get_or_init(costs);
            left_of(worth, own.get(g).copied().flatten())
        };
        (0..needs.len()).map(share).collect()
    }

    /// What going without want `want` costs household `hh`, holding `stores`, hours of its own work
    /// a year: what meeting it is worth for each of them nothing it holds serves, by how safe its
    /// food is, and nothing for a want it does not have.
    pub(super) fn unmet_hours(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        want: usize,
    ) -> f64 {
        let effects = &ctx.catalog.effects;
        let Some(w) = effects.wants.get(want) else {
            return 0.0;
        };
        if !w
            .needs
            .iter()
            .all(|&t| self.household_knows(&hh.members, t))
        {
            return 0.0;
        }
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let people = hh.members.len() as f64;
        let people = match w.per {
            Per::Person => people,
            Per::Household => people.min(1.0),
        };
        let without = people - effects.met(want, &held).people;
        if without <= 0.0 {
            return 0.0;
        }
        w.hours_per_year * without * self.food_security(ctx, hh, stores)
    }

    /// [`Self::unmet_hours`] of want `want` for household `household` as it stands: for tests.
    #[doc(hidden)]
    pub fn unmet_hours_for_tests(&self, ctx: &Ctx, household: PermanentId, want: usize) -> f64 {
        self.household(household).map_or(0.0, |hh| {
            let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
            self.unmet_hours(ctx, hh, &stores, want)
        })
    }

    /// What one more of good `g` is worth to household `household` as it stands
    /// ([`Self::next_worth`]): for tests.
    #[doc(hidden)]
    pub fn next_worth_for_tests(&self, ctx: &Ctx, household: PermanentId, g: usize) -> Option<f64> {
        let hh = self.household(household)?;
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let knows = |t: usize| self.household_knows(&hh.members, t);
        self.next_worth(ctx, hh, &stores, &knows, g)
    }

    /// [`work_factor`] of household `id`, by what its stores last stood at: 1 for one that is not
    /// there.
    pub(super) fn work_factor_of(&self, ctx: &Ctx, id: PermanentId, def: &ActivityDef) -> f64 {
        if !ctx.catalog.effects.has(Verb::Work) {
            return 1.0;
        }
        self.household(id)
            .map_or(1.0, |x| work_factor(ctx.catalog, &x.stores, def))
    }

    /// The share left of the risk named `risk` to those of household `id` (the verb `health`): 1
    /// without a good of theirs that lowers it.
    pub(super) fn health_factor(&self, ctx: &Ctx, id: PermanentId, risk: &str) -> f64 {
        if !ctx.catalog.effects.has(Verb::Health) {
            return 1.0;
        }
        self.household(id)
            .map_or(1.0, |x| ctx.catalog.effects.health(&x.stores, risk))
    }

    /// How many of each good household `hh`, holding `stores`, wants, by good
    /// ([`make::tool_need`] says how much of one it still lacks): tools for the work of its
    /// members ([`make::tool_wants_for`]), a machine only where it could stand and pay
    /// ([`Self::cap_power_wants`]), no tool that costs more than it saves
    /// ([`Self::cap_unpaid_wants`]), a light worth its fuel, and the goods that meet its wants
    /// ([`Self::add_served_wants`]), with no machine to make those that a year's making would not
    /// repay ([`Self::cap_wants_by_the_year`]). `knows` the techniques anyone in it knows, `costs`
    /// its own costs of each good.
    pub(super) fn household_wants(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
    ) -> Vec<f64> {
        let ages: Vec<f64> = hh
            .members
            .iter()
            .filter_map(|m| self.person(*m))
            .map(|p| p.age_years(ctx.now))
            .collect();
        let grown = ctx.params.family.independent_age;
        let mut wants = make::tool_wants_for(ctx.catalog, &ages, grown, knows);
        self.cap_power_wants(ctx, hh, knows, costs, &mut wants);
        self.cap_unpaid_wants(ctx, hh, stores, knows, costs, &mut wants);
        if ages.iter().any(|&a| a >= grown) {
            self.add_light_wants(ctx, hh, knows, costs, &mut wants);
        }
        self.add_served_wants(ctx, hh, stores, knows, costs, &mut wants);
        self.cap_wants_by_the_year(ctx, hh, stores, knows, costs, &mut wants);
        wants
    }

    /// Adds to `wants` the lights household `hh`, someone of it grown, wants: one it knows how to
    /// make, where an hour lit costs it less of its own hours, in fuel and in the lamp's wear,
    /// than the hour of making at home it gives after dark (M10b slice DU; brief §2.3).
    fn add_light_wants(
        &self,
        ctx: &Ctx,
        hh: &Household,
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
        wants: &mut [f64],
    ) {
        let catalog = ctx.catalog;
        let goods = &catalog.goods;
        for (g, d) in goods.iter().enumerate() {
            let Some(light) = d.light.as_ref() else {
                continue;
            };
            let known = catalog
                .recipes
                .iter()
                .any(|r| r.outputs.iter().any(|&(o, _)| o == g) && r.technique.is_none_or(knows));
            if !known {
                continue;
            }
            // A piped burner's light comes by a main, not from what the household makes: the works
            // of a main laid whole keeps one by it to fit the next home that connects (M10b slice
            // DY, fourth part).
            let wanted = if light.piped {
                ctx.land
                    .gas
                    .mains
                    .iter()
                    .any(|m| m.works == hh.id && m.whole() && !m.broken)
            } else {
                // Its fuel decides: the lamp's own hours, spread over its life, count where the
                // household can put a figure on them (its clay may come from a pit it has not
                // found).
                light_hour_cost(goods, &costs(), g).is_some_and(|per_hour| per_hour < 1.0)
            };
            if wanted && let Some(w) = wants.get_mut(g) {
                *w = w.max(1.0);
            }
        }
    }

    /// Adds to `wants` the goods that meet what people want beyond food, fuel, tools and a roof
    /// (content's wants; slice B05): one more of each worth at least what it would cost, made at
    /// home, at the least a neighbour asks or at the price it last fetched here, and what is held
    /// of it for as long as it serves someone or would pay again. Where nobody can say what one
    /// costs but one of them has heard of the craft, it is wanted while someone goes without, at
    /// no more than its worth. A good neither held, known of, offered nor ever sold here is passed
    /// over before anything is reckoned.
    fn add_served_wants(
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
        let people = hh.members.len() as f64;
        let market = hh.settlement.and_then(|s| self.market(s));
        // The goods some of it have at least heard how to make, read off the recipes once.
        let heard = |t: usize| {
            let has = |m: &PermanentId| self.person(*m).is_some_and(|p| p.know(t).is_some());
            hh.members.iter().any(has)
        };
        let mut heard_of = vec![false; catalog.goods.len()];
        for r in &catalog.recipes {
            for &(o, _) in &r.outputs {
                if meets_want(catalog, o) && !heard_of[o] {
                    heard_of[o] = r.technique.is_none_or(heard);
                }
            }
        }
        let own = std::cell::OnceCell::new();
        let secure = std::cell::OnceCell::new();
        for (g, wanted) in wants.iter_mut().enumerate() {
            if !meets_want(catalog, g) {
                continue;
            }
            let price = least(market.and_then(|m| m.price_h(g)), self.least_ask(hh, g));
            if held(g) <= 0.0 && !heard_of[g] && price.is_none() {
                continue;
            }
            // Were it to hold `n` of this one, beside all else it holds.
            let next = |n: f64| {
                let held = |x: usize| if x == g { n } else { held(x) };
                worth_over_life(catalog, people, &held, knows, g)
            };
            let own: &Vec<Option<f64>> = own.get_or_init(costs);
            let cost = least(own.get(g).copied().flatten(), price);
            let pays = |worth: f64, anew: bool| {
                worth > 0.0 && cost.map_or(anew && heard_of[g], |c| worth >= c)
            };
            let (worth, anew) = next(held(g));
            let secure = || *secure.get_or_init(|| self.food_security(ctx, hh, stores));
            if pays(worth, anew) && pays(worth * secure(), anew) {
                *wanted = wanted.max(held(g) + 1.0);
                continue;
            }
            // No more of it, for now: what it holds is kept in hunger too, and what serves nobody
            // new and would not be got again is spare.
            let mut kept: f64 = 0.0;
            while kept < held(g).min(MOST_WEIGHED) {
                let (worth, anew) = next(kept);
                if !(worth > 0.0 && (anew || pays(worth, anew))) {
                    break;
                }
                kept = (kept + 1.0).min(held(g));
            }
            // As a tool is kept, a little less, so that none is begun in its place.
            *wanted = wanted.max(kept - 1.5 * make::SPARE_TOOL);
        }
    }
}
