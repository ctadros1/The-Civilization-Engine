//! What a household short of a machine's makings asks others for (slice B08; ADR-0048 §8): the good,
//! how much of it, and the most it would give.
//! Worked out when a review, a purchase or a decision asks; nothing is kept but the demand its
//! market remembers, as it does a tool's.

use super::machines::Asking;
use super::market::{self, Holding, MATERIAL_DEPTH, MIN_OFFER_KG, MIN_OFFER_TOOL, MaterialWants};
use super::shortfall::ShortList;
use super::ways::Ways;
use super::{Ctx, Population, fuel_per_day};
use crate::make;
use crate::market::Offer;
use crate::params::GoodUse;
use crate::person::Household;
use civ_core::PermanentId;

/// A good a household would buy toward a machine it wants.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ask {
    pub good: usize,
    /// How much of it, no more than its spare goods could pay for beside all else it asks for.
    pub kg: f64,
    /// The most it would give for a kilogram, hours of its own work: what a kilogram brings it
    /// over the machine's life.
    pub most_h: f64,
}

/// `asks` cut alike so that together they come to no more than `means` hours: nothing is asked for
/// that could not be paid for.
fn within_means(mut asks: Vec<Ask>, means: f64) -> Vec<Ask> {
    let whole: f64 = asks.iter().map(|a| a.kg * a.most_h).sum();
    let part = if whole > means {
        (means / whole).max(0.0)
    } else {
        1.0
    };
    for a in &mut asks {
        a.kg *= part;
    }
    asks.retain(|a| a.kg > 1e-6);
    asks
}

/// Adds `kg` of `good` at `most_h` to `asks`: asked for twice, at the mean by the kilogram.
fn add_ask(asks: &mut Vec<Ask>, good: usize, kg: f64, most_h: f64) {
    if !(kg > 0.0 && most_h > 0.0 && most_h.is_finite()) {
        return;
    }
    match asks.iter_mut().find(|a| a.good == good) {
        Some(a) => {
            a.most_h = (a.kg * a.most_h + kg * most_h) / (a.kg + kg);
            a.kg += kg;
        }
        None => asks.push(Ask { good, kg, most_h }),
    }
}

impl Population {
    /// What household `hh`, holding `stores` and keeping `holding`, asks its neighbours for toward
    /// the machines it wants and has none of in use, each worth more over its life than it costs
    /// ([`Self::times_over`]): what it cannot make itself of what is still to be built of one, and,
    /// of what it does make, what that is made of. The most it would give for a kilogram is its own
    /// cost of one as many times over as the machine repays its hours. Of a machine it could not
    /// put a figure on for want of one part alone, that part, at what is left of the worth.
    ///
    /// Never more altogether than what it holds beyond its keep would pay for, and nothing while
    /// its food is not safe. Its own costs are `own`, and `known` what the decision asking worked
    /// out. Its purchases ask the same ([`Self::find_deal`]), so whoever answers finds a buyer.
    pub(super) fn asks(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        own: &[Option<f64>],
        holding: &Holding,
        known: Option<market::Known<'_>>,
    ) -> Vec<Ask> {
        let (params, catalog) = (ctx.params, ctx.catalog);
        let goods = &catalog.goods;
        if hh.settlement.is_none() {
            return Vec::new();
        }
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let lookup_here = make::Lookup::of(catalog);
        let lookup = known.map_or(&lookup_here, |k| k.lookup);
        // Most households keep no machine, and are asked nothing more.
        let machines: Vec<(usize, f64)> = holding
            .keep
            .iter()
            .enumerate()
            .filter(|&(_, &keep)| keep > 0.0)
            .filter_map(|(t, &keep)| {
                let d = goods.get(t).filter(|d| d.power.is_some())?;
                if d.tool.as_ref()?.serves.is_some() {
                    return None;
                }
                let wanted = (keep - make::SPARE_TOOL).max(0.0);
                let need = make::tool_need(wanted, lookup.serving(t).map(held).sum());
                let idle = make::tools_for_by(goods, lookup, t, &held) < crate::decide::MIN_TOOL;
                (need > 0.0 && idle).then_some((t, need))
            })
            .collect();
        if machines.is_empty() {
            return Vec::new();
        }
        let costs = || own.to_vec();
        let knows = |t: usize| self.household_knows(&hh.members, t);
        let weigh = Ways::new(self, ctx, hh, stores, &costs);
        let bought = Ways::new(self, ctx, hh, stores, &costs).or_bought();
        let way = |t: usize| match known {
            Some(k) => k.way_to_tool(catalog, t, &weigh),
            None => make::way_to_tool(catalog, lookup, t, &weigh),
        };
        let fuel_day = fuel_per_day(params, hh.members.len().max(1), ctx.now.day_index());
        let beyond_hearth =
            |g: usize| (held(g) - market::hearth_keep(params, goods, g, fuel_day, &knows)).max(0.0);
        let mut asks: Vec<Ask> = Vec::new();
        let mut short = ShortList::default();
        for (t, need) in machines {
            let Some(ri) = way(t) else {
                continue;
            };
            let Some(r) = catalog.recipes.get(ri) else {
                continue;
            };
            let asking = Asking {
                hh,
                stores,
                knows: &knows,
                costs: own,
                weigh: &bought,
                way: &way,
            };
            let part = make::still_to_build(goods, t, need);
            let times = self.times_over(ctx, &asking, t);
            if times > 0.0 {
                let mut wanting = MaterialWants {
                    short: &mut short,
                    counts: 1.0,
                    times,
                    beyond_hearth: &beyond_hearth,
                    lookup,
                    weigh: &weigh,
                };
                for &(g, amount) in &r.inputs {
                    wanting.toward(
                        catalog,
                        &held,
                        (t, need, true),
                        (g, amount * part),
                        MATERIAL_DEPTH,
                    );
                }
            } else if let Some((g, most_h)) = self.most_for_one_part(ctx, &asking, t, ri)
                && self.may_ask(ctx, g)
            {
                let amount: f64 = r.inputs.iter().filter(|i| i.0 == g).map(|i| i.1).sum();
                add_ask(&mut asks, g, amount * part - held(g), most_h);
            }
        }
        for s in short.rows() {
            // What it makes itself it asks the makings of, so that no one thing is asked for twice.
            if s.life_kg <= 0.0 || s.made_for.is_some() || !self.may_ask(ctx, s.good) {
                continue;
            }
            if let Some(cost) = bought.price(s.good, MATERIAL_DEPTH) {
                add_ask(&mut asks, s.good, s.life_kg, cost * s.times_over());
            }
        }
        if asks.is_empty() {
            return asks;
        }
        // What it could pay with, as its neighbours would see it offered.
        let pay = self.pay_costs(ctx, hh, stores, own.to_vec());
        let means: f64 = holding
            .keep
            .iter()
            .enumerate()
            .filter(|&(p, _)| held(p) > 0.0 && !asks.iter().any(|a| a.good == p))
            .filter_map(|(p, &keep)| {
                let d = goods.get(p)?;
                let least = if d.tool.is_some() {
                    MIN_OFFER_TOOL
                } else {
                    MIN_OFFER_KG
                };
                let spare = held(p) - keep;
                let worth = pay.get(p).copied().flatten()?;
                (market::can_offer(d) && spare >= least).then_some(spare * worth)
            })
            .sum();
        within_means(asks, means)
    }

    /// Whether good `g` is one a household asks for toward a machine: a material or a fuel. Tools
    /// and salvage are asked for as they always were.
    fn may_ask(&self, ctx: &Ctx, g: usize) -> bool {
        let goods = &ctx.catalog.goods;
        goods.get(g).is_some_and(|d| {
            d.tool.is_none()
                && matches!(d.purpose, GoodUse::Material | GoodUse::Fuel)
                && !d.money.as_ref().is_some_and(|m| m.coin || m.note)
        }) && !make::is_salvage(goods, g)
    }

    /// Units of good `g` the households and open workshops of settlement `s` offer now, but those of
    /// household `except`. A seller's rows in several payments are one lot.
    pub(super) fn on_offer(&self, s: PermanentId, g: usize, except: PermanentId) -> f64 {
        let lot = |offers: &[Offer]| {
            offers
                .iter()
                .filter(|o| usize::from(o.good) == g)
                .map(|o| f64::from(o.units))
                .fold(0.0, f64::max)
        };
        let homes: f64 = self
            .homes_in(s)
            .filter(|x| x.id != except)
            .map(|x| lot(&x.offers))
            .sum();
        let shops: f64 = self
            .firms
            .iter()
            .filter(|f| f.is_open() && f.settlement == Some(s) && f.owner != except)
            .map(|f| lot(&f.offers))
            .sum();
        homes + shops
    }

    /// What household `household` asks for toward its machines now ([`Self::asks`]), as (good,
    /// kilograms, the most it would give for one, hours): for tests.
    #[doc(hidden)]
    pub fn asks_for_tests(&self, ctx: &Ctx, household: PermanentId) -> Vec<(usize, f64, f64)> {
        let Some(hh) = self.household(household) else {
            return Vec::new();
        };
        let stores = super::stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let own = self.own_costs_of(ctx, hh);
        let holding = self.holding_of(ctx, hh, &stores);
        self.asks(ctx, hh, &stores, &own, &holding, None)
            .into_iter()
            .map(|a| (a.good, a.kg, a.most_h))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_more_is_asked_for_than_could_be_paid() {
        let mut asks = Vec::new();
        add_ask(&mut asks, 4, 100.0, 2.0);
        add_ask(&mut asks, 9, 50.0, 4.0);
        // Four hundred hours' worth, and a hundred to pay with: a quarter of each.
        let some = within_means(asks.clone(), 100.0);
        let paid: f64 = some.iter().map(|a| a.kg * a.most_h).sum();
        assert!((paid - 100.0).abs() < 1e-9, "{paid}");
        assert_eq!((some[0].kg, some[1].kg), (25.0, 12.5));
        assert_eq!(within_means(asks.clone(), 1_000.0), asks);
        assert!(within_means(asks, 0.0).is_empty());
    }

    #[test]
    fn a_good_for_two_machines_is_asked_for_once() {
        let mut asks = Vec::new();
        add_ask(&mut asks, 4, 30.0, 2.0);
        add_ask(&mut asks, 4, 10.0, 6.0);
        let one = Ask {
            good: 4,
            kg: 40.0,
            most_h: 3.0,
        };
        assert_eq!(asks, [one]);
        // Nothing for nothing, and never at any price.
        add_ask(&mut asks, 5, 0.0, 1.0);
        add_ask(&mut asks, 5, 1.0, 0.0);
        add_ask(&mut asks, 5, 1.0, f64::INFINITY);
        assert_eq!(asks.len(), 1);
    }
}
