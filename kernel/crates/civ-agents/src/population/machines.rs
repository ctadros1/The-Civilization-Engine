//! What a machine that takes or gives power would bring a household over its life (slice B08;
//! ADR-0048): the hours of its own work it would save a year, by the reckonings its reviews make of
//! a drive, of an engine at a pit and of light by wire, each year to come counting for less, against
//! all the hours the machine takes from the ground up. Worked out when a decision asks, for a
//! machine wanted and not yet standing; nothing is kept.

use std::collections::{BTreeMap, BTreeSet};

use civ_core::PermanentId;
use civ_core::time::DAYS_PER_YEAR;

use super::drive::{self, MAX_DRIVE_YEARS, Saves};
use super::ways::{Ways, full_batch};
use super::{Ctx, Population, gas, market, mills, wires};
use crate::make::{self, Weigh};
use crate::params::{GoodPower, PowerSource};
use crate::person::Household;
use crate::valuation::ValuationParams;

/// The hours a year a home's light burns.
const LIT_H_A_YEAR: f64 = gas::GAS_EVENING_H * DAYS_PER_YEAR as f64;

/// What a household reckons a machine would bring it, against what it would take, for tests and the
/// demos ([`Population::machine_weighed_for_tests`]).
#[doc(hidden)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MachineWeighed {
    /// Hours of its own work it would save a year, and for how many years.
    pub year_h: f64,
    pub years: f64,
    /// Those hours over its life, each year to come counting for less.
    pub whole_h: f64,
    /// All the hours it takes from the ground up, with what must stand beside it: `None` where
    /// nothing says what some part would cost.
    pub cost_h: Option<f64>,
    /// How safe the household's food is, 0-1, which the worth is taken times.
    pub food: f64,
}

/// The household that asks what a machine would bring it, and what its decision has worked out.
pub(super) struct Asking<'a, 'c> {
    pub hh: &'a Household,
    pub stores: &'a [f64],
    /// The techniques anyone in it knows.
    pub knows: &'a dyn Fn(usize) -> bool,
    /// Its own costs of each good.
    pub costs: &'a [Option<f64>],
    pub weigh: &'a Ways<'a, 'c>,
    /// The recipe it would make each tool by.
    pub way: &'a dyn Fn(usize) -> Option<usize>,
}

impl Asking<'_, '_> {
    /// All the hours one of tool `t` would take it, by the way it would make it.
    fn whole_h(&self, t: usize) -> Option<f64> {
        (self.way)(t).and_then(|r| self.weigh.hours(r, t, 1.0))
    }

    /// What good `x` costs it with nothing but hands to turn a machine: its own cost, or, of what
    /// a powered way it knows makes, the least by a way that takes no power. Its own cost counts a
    /// wheel as soon as the headrace is dug, before there is a wheel.
    fn by_hand_h(&self, ctx: &Ctx, x: usize) -> Option<f64> {
        let recipes = &ctx.catalog.recipes;
        let makers = self.weigh.makers(x);
        let powered = |r: usize| recipes[r].kwh_per_unit > 0.0;
        if !makers
            .iter()
            .any(|&r| powered(r) && recipes[r].technique.is_none_or(self.knows))
        {
            return self.costs.get(x).copied().flatten();
        }
        makers
            .iter()
            .filter(|&&r| !powered(r) && self.weigh.can_work(r))
            .filter_map(|&r| self.weigh.hours(r, x, full_batch(&recipes[r])))
            .reduce(f64::min)
    }
}

impl Population {
    /// How many times over tool `t`, a machine none of which is in use at home, would repay all
    /// the hours it takes household `a.hh`: what it would save over its life, each year to come
    /// counting for less, by what it costs from the ground up, for as far as the household's food
    /// is safe. 0 for a tool that takes or gives no power, where it would not repay them, and where
    /// nothing says what it would save or cost.
    pub(super) fn times_over(&self, ctx: &Ctx, a: &Asking<'_, '_>, t: usize) -> f64 {
        if ctx.catalog.goods.get(t).is_none_or(|d| d.power.is_none()) {
            return 0.0;
        }
        let Some(own_h) = a.whole_h(t) else {
            return 0.0;
        };
        let times = self
            .machine_saves(ctx, a, t)
            .into_iter()
            .map(|(s, beside_h)| {
                let worth = ValuationParams::PRIORS.durable_years(s.years) * s.year_h;
                worth / (own_h + beside_h).max(1e-9)
            })
            .filter(|x| x.is_finite())
            .fold(0.0, f64::max);
        if times > 1.0 {
            times * self.food_security(ctx, a.hh, a.stores)
        } else {
            0.0
        }
    }

    /// Where no figure can be put on machine `t`, made by recipe `way`, for want of one part of it
    /// alone, which the household can neither make nor find on offer: that part, and the most it
    /// would give for a unit of it, hours of its own work, which is what the machine would save it
    /// over its life ([`Self::times_over`]) less all the rest it takes. `None` where two parts have
    /// no figure, since nothing says which of them is worth what is left.
    pub(super) fn most_for_one_part(
        &self,
        ctx: &Ctx,
        a: &Asking<'_, '_>,
        t: usize,
        way: usize,
    ) -> Option<(usize, f64)> {
        let r = ctx.catalog.recipes.get(way)?;
        if a.weigh.hours(way, t, 1.0).is_some() {
            return None;
        }
        let (part, amount, rest_h) = r.inputs.iter().find_map(|&(g, amount)| {
            let rest_h = a.weigh.hours_beside(r, t, 1.0, g)?;
            (amount > 0.0).then_some((g, amount, rest_h))
        })?;
        let worth = self
            .machine_saves(ctx, a, t)
            .into_iter()
            .map(|(s, beside_h)| {
                ValuationParams::PRIORS.durable_years(s.years) * s.year_h - beside_h
            })
            .filter(|x| x.is_finite())
            .fold(0.0, f64::max);
        let most = (worth * self.food_security(ctx, a.hh, a.stores) - rest_h) / amount;
        (most.is_finite() && most > 0.0).then_some((part, most))
    }

    /// What machine `t` would save household `a.hh`, by each use it has for one, and the hours of
    /// what must be made to stand beside it for that.
    fn machine_saves(&self, ctx: &Ctx, a: &Asking<'_, '_>, t: usize) -> Vec<(Saves, f64)> {
        let Some(p) = ctx.catalog.goods.get(t).and_then(|d| d.power) else {
            return Vec::new();
        };
        match (p.source, p.fuel) {
            (PowerSource::Water, _) => self
                .wheel_saves(ctx, a, (t, &p))
                .map(|s| (s, 0.0))
                .into_iter()
                .collect(),
            (PowerSource::Fuel, None) => self
                .pit_engine_saves(ctx, a, (t, &p))
                .map(|s| (s, 0.0))
                .into_iter()
                .collect(),
            (PowerSource::Shaft, _) => self
                .turned_dynamo_saves(ctx, a, t)
                .map(|s| (s, 0.0))
                .into_iter()
                .collect(),
            (PowerSource::Fuel | PowerSource::Sky | PowerSource::Current, _) => {
                self.drive_saves_by_use(ctx, a, (t, &p))
            }
        }
    }

    /// [`Self::times_over`] of tool `t` for household `household` by what it holds now, for tests.
    #[doc(hidden)]
    pub fn times_over_for_tests(&self, ctx: &Ctx, household: PermanentId, t: usize) -> f64 {
        self.asking_for_tests(ctx, household, |a| self.times_over(ctx, a, t))
            .unwrap_or(0.0)
    }

    /// What household `household` reckons of machine `t` by what it holds now, whether or not it
    /// would repay its hours, for tests and the demos.
    #[doc(hidden)]
    pub fn machine_weighed_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        t: usize,
    ) -> MachineWeighed {
        self.asking_for_tests(ctx, household, |a| {
            let saves = self.machine_saves(ctx, a, t);
            let best = saves.into_iter().max_by(|x, y| {
                let of = |(s, _): &(Saves, f64)| {
                    ValuationParams::PRIORS.durable_years(s.years) * s.year_h
                };
                of(x).total_cmp(&of(y))
            });
            let (year_h, years, beside_h) =
                best.map_or((0.0, 0.0, 0.0), |(s, b)| (s.year_h, s.years, b));
            MachineWeighed {
                year_h,
                years,
                whole_h: ValuationParams::PRIORS.durable_years(years) * year_h,
                cost_h: a.whole_h(t).map(|h| h + beside_h),
                food: self.food_security(ctx, a.hh, a.stores),
            }
        })
        .unwrap_or_default()
    }

    /// `of` what household `household` has worked out for a decision by what it holds now.
    fn asking_for_tests<R>(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        of: impl Fn(&Asking<'_, '_>) -> R,
    ) -> Option<R> {
        let hh = self.household(household)?;
        let knows = |x: usize| self.household_knows(&hh.members, x);
        let costs = || self.own_costs_of(ctx, hh);
        let own = costs();
        let weigh = Ways::new(self, ctx, hh, &hh.stores, &costs);
        let lookup = make::Lookup::of(ctx.catalog);
        let asking = Asking {
            hh,
            stores: &hh.stores,
            knows: &knows,
            costs: &own,
            weigh: &weigh,
            way: &|x| make::way_to_tool(ctx.catalog, &lookup, x, &weigh),
        };
        Some(of(&asking))
    }

    /// What wheel `t` of power `p` would save at the household's best installation whose headrace is
    /// dug, its race running full: what the household makes and needs by a way the wheel turns,
    /// less the mill's upkeep. `None` where it has no such place, or none it would gain at.
    fn wheel_saves(
        &self,
        ctx: &Ctx,
        a: &Asking<'_, '_>,
        (t, p): (usize, &GoodPower),
    ) -> Option<Saves> {
        let kw = Self::own_fall_kw(ctx, a.hh.id)?;
        let p = GoodPower {
            rated_kw: p.rated_kw.min(kw),
            ..*p
        };
        let price = |x: usize| a.by_hand_h(ctx, x);
        let s = self.drive_saves(ctx, a.hh, (t, &p), 0.0, a.knows, &price)?;
        let year_h = s.year_h - mills::MILL_UPKEEP_H;
        (year_h > 0.0).then_some(Saves { year_h, ..s })
    }

    /// The most kilowatts an installation of household `h`'s whose headrace is dug gives with its
    /// race running full: a machine is weighed for its years, not for today's river. `None` where
    /// it has none.
    fn own_fall_kw(ctx: &Ctx, h: PermanentId) -> Option<f64> {
        ctx.land
            .installations
            .iter()
            .enumerate()
            .filter(|&(i, x)| x.owner == h && ctx.land.installation_ready(i))
            .map(|(_, x)| x.power_kw(f64::INFINITY, 1.0))
            .reduce(f64::max)
            .filter(|kw| *kw > 0.0)
    }

    /// What engine `t` of power `p`, which burns any fuel, would save at the pit the household has
    /// chosen to set one at that it bails the most hours of by hand.
    fn pit_engine_saves(
        &self,
        ctx: &Ctx,
        a: &Asking<'_, '_>,
        (t, p): (usize, &GoodPower),
    ) -> Option<Saves> {
        let life_h = make::life_of(&ctx.catalog.goods, t);
        let per_kwh = self.engine_fuel_h(ctx, a.hh, p, a.costs);
        ctx.land
            .pit_bailing
            .iter()
            .filter(|b| {
                ctx.land
                    .engines
                    .iter()
                    .any(|e| e.owner == a.hh.id && e.pit == b.work)
            })
            .filter_map(|b| self.pit_saves(ctx, a.hh, b, (p, life_h), per_kwh))
            .filter(|s| s.year_h > 0.0)
            .max_by(|x, y| x.whole().total_cmp(&y.whole()))
    }

    /// What drive `t` of power `p` (the sky's, an engine on its own fuel or a motor) would save,
    /// by each use the household has for it, with the hours of what must stand beside it: turning
    /// the machine of a way it knows; or, but for a motor, a dynamo it holds or knows how to make,
    /// where no fall of its own would turn that.
    fn drive_saves_by_use(
        &self,
        ctx: &Ctx,
        a: &Asking<'_, '_>,
        (t, p): (usize, &GoodPower),
    ) -> Vec<(Saves, f64)> {
        let goods = &ctx.catalog.goods;
        let price = |x: usize| a.costs.get(x).copied().flatten();
        let Some(kwh_h) = self.fed_kwh_h(ctx, a, p) else {
            return Vec::new();
        };
        let mut uses: Vec<(Saves, f64)> = self
            .drive_saves(ctx, a.hh, (t, p), kwh_h, a.knows, &price)
            .map(|s| (s, 0.0))
            .into_iter()
            .collect();
        if p.source == PowerSource::Current || Self::own_fall_kw(ctx, a.hh.id).is_some() {
            return uses;
        }
        let own_years = make::life_of(goods, t) / LIT_H_A_YEAR;
        for d in Self::dynamo_goods(ctx) {
            let beside_h = if drive::whole(a.stores, d) > 0.0 {
                Some(0.0)
            } else {
                a.whole_h(d)
            };
            let turn = (drive::running_kw(p), kwh_h);
            if let Some((beside_h, s)) = beside_h.zip(self.light_saves(ctx, a, d, turn)) {
                let years = s.years.min(own_years);
                uses.push((Saves { years, ..s }, beside_h));
            }
        }
        uses
    }

    /// What dynamo `t` would save by what the household already has to turn it: its best fall of
    /// water, for nothing, or a drive of the sky's or an engine it holds that turns.
    fn turned_dynamo_saves(&self, ctx: &Ctx, a: &Asking<'_, '_>, t: usize) -> Option<Saves> {
        if let Some(kw) = Self::own_fall_kw(ctx, a.hh.id) {
            return self.light_saves(ctx, a, t, (kw, 0.0));
        }
        ctx.catalog
            .goods
            .iter()
            .enumerate()
            .filter_map(|(g, d)| {
                let p = d.power.filter(|p| {
                    p.source == PowerSource::Sky
                        || p.source == PowerSource::Fuel && p.fuel.is_some()
                })?;
                let n = drive::turning(a.stores, g);
                let kwh_h = (n > 0.0).then(|| self.fed_kwh_h(ctx, a, &p)).flatten()?;
                self.light_saves(ctx, a, t, (n * drive::running_kw(&p), kwh_h))
            })
            .max_by(|x, y| x.whole().total_cmp(&y.whole()))
    }

    /// The hours a kilowatt-hour of the work of a drive of power `p` costs the household
    /// ([`Self::drive_kwh_h`]): nothing where its polity's tip feeds it, which draws its refuse by
    /// itself.
    fn fed_kwh_h(&self, ctx: &Ctx, a: &Asking<'_, '_>, p: &GoodPower) -> Option<f64> {
        if p.fuel.is_some_and(|f| self.refuse_at_hand(ctx, a.hh, f)) {
            return Some(0.0);
        }
        let price = |x: usize| a.costs.get(x).copied().flatten();
        self.drive_kwh_h(ctx, a.hh, p, &price)
    }

    /// What dynamo `t` turned by `kw` kilowatts of shaft, a kilowatt-hour of which costs `kwh_h`,
    /// would bring the household a year: the light of its own finished home, and what the homes of
    /// its settlement that no wire lights yet would pay it by the meter, the nearest first, as many
    /// as the current serves, each less a line to it over the line's life and what turns the
    /// dynamo for it.
    ///
    /// The neighbours are taken to be as the household is: they would have the wire where its price
    /// is less than an hour's light costs here. Each has a straight line to itself, longer than the
    /// lines a review finds along the ways, which many homes share. Neither asks their own costs of
    /// every neighbour at a decision. What they save by it is theirs, and counts for nothing here.
    fn light_saves(
        &self,
        ctx: &Ctx,
        a: &Asking<'_, '_>,
        t: usize,
        (kw, kwh_h): (f64, f64),
    ) -> Option<Saves> {
        let goods = &ctx.catalog.goods;
        let wire = ctx.land_params.wire.as_ref()?;
        let p = goods.get(t)?.power?;
        let homes = (kw.min(p.rated_kw) * p.efficiency / wires::HOME_LIGHT_KW + 1e-9).floor();
        if homes < 1.0 || p.efficiency <= 0.0 {
            return None;
        }
        let mut left = homes as usize;
        let turn_h = wires::HOME_LIGHT_KW / p.efficiency * kwh_h * LIT_H_A_YEAR;
        let light_h = Self::light_hour_h(a.hh, goods, a.costs);
        let (own, others) = self.unlit_homes(ctx, a.hh);
        let mut year_h = 0.0;
        let own_h = light_h * LIT_H_A_YEAR - turn_h;
        if own && own_h > 0.0 {
            year_h += own_h;
            left -= 1;
        }
        let metre_h = a
            .weigh
            .price(wire.good, market::MATERIAL_DEPTH)
            .map(|h| (wire.lay_h_m + wire.good_kg_m * h) / wire.life_years.max(1e-9));
        // An hour of a home's current, in the household's hours for the food it is paid in.
        let paid_h = wires::hours_per_kcal(goods, a.costs)
            .map(|h| wires::HOME_LIGHT_KW * wires::meter_kcal_kwh(ctx) * h)
            .filter(|h| *h < light_h);
        if let Some((metre_h, paid_h)) = metre_h.zip(paid_h) {
            for m in others.into_iter().take(left) {
                let net = paid_h * LIT_H_A_YEAR - turn_h - m * metre_h;
                if net <= 0.0 {
                    break;
                }
                year_h += net;
            }
        }
        (year_h > 0.0).then(|| Saves {
            year_h,
            years: (make::life_of(goods, t) / LIT_H_A_YEAR).min(MAX_DRIVE_YEARS),
        })
    }

    /// Whether household `hh`'s own finished home is lit by no wire, and how far off the other such
    /// homes of its settlement stand, metres, the nearest first.
    fn unlit_homes(&self, ctx: &Ctx, hh: &Household) -> (bool, Vec<f64>) {
        // Gathered once: a town has many homes, and many of them lit.
        let lit: BTreeSet<PermanentId> =
            ctx.land.wires.hookups.iter().map(|k| k.household).collect();
        let mut found: BTreeMap<PermanentId, f64> = BTreeMap::new();
        for b in &ctx.land.buildings {
            if !b.finished()
                || !b.standing()
                || found.contains_key(&b.household)
                || !ctx.catalog.is_dwelling(&b.spec.program)
            {
                continue;
            }
            let Some(x) = self.household(b.household).filter(|x| {
                x.id == hh.id || x.settlement == hh.settlement && !x.members.is_empty()
            }) else {
                continue;
            };
            if !lit.contains(&x.id) {
                let (dx, dy) = (x.home.0 - hh.home.0, x.home.1 - hh.home.1);
                found.insert(x.id, f64::from(dx).hypot(f64::from(dy)));
            }
        }
        let own = found.remove(&hh.id).is_some();
        let mut others: Vec<f64> = if hh.settlement.is_some() {
            found.into_values().collect()
        } else {
            Vec::new()
        };
        others.sort_unstable_by(f64::total_cmp);
        (own, others)
    }
}
