//! What each way of making costs a household, by one rule: the hours of its own work a unit takes
//! by it, counting the hands, fuel, tools and makings it asks ([`value::way_h`]). The ways of
//! making a tool, a tool's materials and a workshop's line, what is made at home when another way
//! is at hand, and whether a tool is worth having are all weighed by it (slice B03,
//! `docs/briefs/breadth-first.md` §5).

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;

use civ_core::PermanentId;

use super::drive::{Water, crew_of};
use super::market::MATERIAL_DEPTH;
use super::{Ctx, Person, Population};
use crate::make::{self, Weigh};
use crate::params::{ActivityDef, Behavior, Catalog, GoodUse, RecipeDef, interpolate};
use crate::person::Household;
use crate::{decide, value};

/// Hours of work a batch is taken as where its recipe sets no most and nothing says how much is
/// wanted: a day's, over which a session's own work and fuel are spread (a tuning value).
const DAYS_WORK_H: f64 = 8.0;

/// The ways of making of one household, holding `stores`, weighed for one question: each answer is
/// worked out once and dropped with it.
pub(crate) struct Ways<'a, 'c> {
    pop: &'a Population,
    ctx: &'a Ctx<'c>,
    hh: &'a Household,
    /// Whose power turns what is weighed: the household, or its workshop.
    holder: PermanentId,
    stores: &'a [f64],
    /// Its own costs of each good (`Population::own_costs_of`), asked for only where there is a
    /// choice.
    costs: &'a dyn Fn() -> Vec<Option<f64>>,
    own: OnceCell<Vec<Option<f64>>>,
    workable: RefCell<BTreeMap<usize, bool>>,
    /// By good and how many steps back it was priced.
    prices: RefCell<BTreeMap<(usize, u32), Option<f64>>>,
    /// The tools that serve for each tool and the recipes that make each good.
    lookup: make::Lookup<'a>,
    /// Whether what it can neither get nor make is priced at what buying it takes.
    buys: bool,
}

impl<'a, 'c> Ways<'a, 'c> {
    /// The ways of household `hh`, holding `stores`, its own costs of goods given by `costs`.
    pub(crate) fn new(
        pop: &'a Population,
        ctx: &'a Ctx<'c>,
        hh: &'a Household,
        stores: &'a [f64],
        costs: &'a dyn Fn() -> Vec<Option<f64>>,
    ) -> Self {
        Ways {
            pop,
            ctx,
            hh,
            holder: hh.id,
            stores,
            costs,
            own: OnceCell::new(),
            workable: RefCell::default(),
            prices: RefCell::default(),
            lookup: make::Lookup::of(ctx.catalog),
            buys: false,
        }
    }

    /// The same, with what it can neither get nor make priced at what a neighbour offers it for, or
    /// with none offered at what it last fetched in the settlement (slice B08): one who cannot
    /// smelt can still say what a machine of copper would cost it, and still can once it has bought
    /// all there was.
    pub(super) fn or_bought(self) -> Self {
        Ways { buys: true, ..self }
    }

    /// The same, worked at its workshop `firm`, by the power there.
    pub(super) fn at_works(self, firm: PermanentId) -> Self {
        Ways {
            holder: firm,
            ..self
        }
    }

    /// The work done an hour against recipe `r`'s rates, and the standard tools a tool made by it
    /// is worth, at the skill of the best of the household who know its technique and are of an age
    /// to work it: `None` where nobody is.
    fn pace(&self, r: &RecipeDef) -> Option<(f64, f64)> {
        // A way nobody at home knows has none, whoever's age its work asks: most of the catalogue's
        // are, so it is asked before anything is read of them (an exact cut, ADR-0028 §1).
        let unknown = |t| !self.pop.household_knows(&self.hh.members, t);
        if r.technique.is_some_and(unknown) {
            return None;
        }
        // At a workshop hired hands may do what none of its owners is of an age for.
        let hired = self.holder != self.hh.id;
        let ages: Vec<_> = if hired {
            Vec::new()
        } else {
            works(self.ctx.catalog, r)
                .map(|a| a.min_age_years..=a.max_age_years)
                .collect()
        };
        let of_age = |p: &Person| {
            hired || ages.is_empty() || {
                let age = p.age_years(self.ctx.now);
                ages.iter().any(|a| a.contains(&age))
            }
        };
        let skill = |p: &Person| r.skill.map_or(0.0, |k| p.skill(k));
        let level = self
            .hh
            .members
            .iter()
            .filter_map(|m| self.pop.person(*m))
            .filter(|p| r.technique.is_none_or(|t| p.knows(t)) && of_age(p))
            .map(skill)
            .reduce(f64::max)?;
        let catalog = self.ctx.catalog;
        let Some(s) = r.skill.and_then(|k| catalog.skills.get(k)) else {
            return Some((1.0, 1.0));
        };
        let tool = r
            .outputs
            .first()
            .and_then(|&(o, _)| catalog.goods.get(o))
            .is_some_and(|d| d.tool.is_some());
        let quality = if tool {
            interpolate(&s.quality, level)
        } else {
            1.0
        };
        Some((interpolate(&s.speed, level).max(1e-6), quality.max(1e-6)))
    }

    /// The recipes that make good `g`, in the catalogue's order.
    pub(super) fn makers(&self, g: usize) -> &[usize] {
        self.lookup.makers(g)
    }

    /// The pace of [`Self::pace`] alone.
    pub(super) fn speed(&self, r: &RecipeDef) -> Option<f64> {
        self.pace(r).map(|(speed, _)| speed)
    }

    /// Hours of the household's work a unit of good `g` costs it, however it gets it: its own
    /// cost; salvage at the fewer of picking it and of buying it; a dug good, which its own costs
    /// leave out, at its hours of digging; or, for what is made of such a good (an oven of clay),
    /// the least of the ways it knows of making it, `depth` steps back.
    pub(super) fn price(&self, g: usize, depth: u32) -> Option<f64> {
        if let Some(&p) = self.prices.borrow().get(&(g, depth)) {
            return p;
        }
        let own = self
            .own
            .get_or_init(|| (self.costs)())
            .get(g)
            .copied()
            .flatten();
        let price = match own {
            Some(own) if make::is_salvage(&self.ctx.catalog.goods, g) => Some(
                self.pop
                    .unpriced_h(self.ctx, self.hh, g)
                    .map_or(own, |bought| own.min(bought)),
            ),
            Some(own) => Some(own),
            None => self.pop.unpriced_h(self.ctx, self.hh, g),
        };
        let price = price.or_else(|| {
            let back = depth.checked_sub(1)?;
            let recipes = &self.ctx.catalog.recipes;
            // Those that make it first, in the catalogue's order; content gives every output an
            // amount above nothing.
            self.lookup
                .makers(g)
                .iter()
                .filter_map(|&r| recipes.get(r))
                .filter_map(|r| self.hours_at(r, g, (full_batch(r), self.holder), back, None))
                .reduce(f64::min)
        });
        let price = price.or_else(|| {
            if !self.buys {
                return None;
            }
            self.pop.bought_h(self.ctx, self.hh, g).or_else(|| {
                let at = self.pop.market(self.hh.settlement?)?;
                at.price_h(g).filter(|&h| h > 0.0)
            })
        });
        self.prices.borrow_mut().insert((g, depth), price);
        price
    }

    /// [`Weigh::hours`] of `amount` by the power of `holder`, its makings priced `depth` steps
    /// back, and good `free` at nothing.
    fn hours_at(
        &self,
        r: &RecipeDef,
        g: usize,
        (amount, holder): (f64, PermanentId),
        depth: u32,
        free: Option<usize>,
    ) -> Option<f64> {
        let goods = &self.ctx.catalog.goods;
        let per = r.outputs.iter().find(|&&(o, a)| o == g && a > 0.0)?.1;
        let (speed, quality) = self.pace(r)?;
        let units = amount / (per * quality);
        let price = |x| self.price(x, depth);
        let power = self.pop.power_at(
            self.ctx,
            holder,
            r,
            (units, units * r.unit_h / speed),
            &price,
        )?;
        value::way_h(
            goods,
            r,
            value::WayAt {
                units,
                per: per * quality,
                speed,
                crew: f64::from(crew_of(goods, r)),
                power,
            },
            &|x| {
                if free == Some(x) { Some(0.0) } else { price(x) }
            },
        )
    }

    /// [`Weigh::hours`] with good `free` had for nothing: what the way costs beside it.
    pub(crate) fn hours_beside(
        &self,
        r: &RecipeDef,
        g: usize,
        amount: f64,
        free: usize,
    ) -> Option<f64> {
        self.hours_at(r, g, (amount, self.holder), MATERIAL_DEPTH, Some(free))
    }
}

/// Someone at home who would make something now, and what they have to make it with.
pub(super) struct Hands<'a> {
    pub person: &'a Person,
    pub age: f64,
    /// Their work done an hour, against a grown adult's.
    pub capacity: f64,
    pub dark: bool,
    /// The tools nobody else of the household is at work with.
    pub free_tools: &'a [f64],
    /// The workshop they would make it at.
    pub shop: Option<PermanentId>,
    /// What they could put into a recipe of each good.
    pub have: &'a dyn Fn(usize) -> f64,
}

impl Ways<'_, '_> {
    /// Whether making `made` of good `g` by recipe `ri` costs the household more hours a unit than
    /// another recipe of it that `hands` could work here and now, toward the `wanted` of it.
    pub(super) fn beaten(
        &self,
        lookup: &make::Lookup<'_>,
        ri: usize,
        g: usize,
        (made, wanted): (f64, f64),
        hands: &Hands<'_>,
    ) -> bool {
        let makers = lookup.makers(g);
        if makers.len() < 2 {
            return false;
        }
        let holder = hands.shop.unwrap_or(self.hh.id);
        let hours = |r: usize, amount: f64| {
            let def = self.ctx.catalog.recipes.get(r)?;
            self.hours_at(def, g, (amount, holder), MATERIAL_DEPTH, None)
        };
        let mine = OnceCell::new();
        makers.iter().filter(|&&o| o != ri).any(|&o| {
            let could = self.could_make(o, g, wanted, hands);
            could > 1e-6
                && hours(o, could).is_some_and(|h| {
                    mine.get_or_init(|| hours(ri, made))
                        .is_some_and(|m: f64| h < m * (1.0 - 1e-9))
                })
        })
    }

    /// How much of good `g`, up to `wanted`, `hands` could make by recipe `ri` in a session begun
    /// now at home (or at their workshop): 0 where anything it takes is not at hand.
    fn could_make(&self, ri: usize, g: usize, wanted: f64, hands: &Hands<'_>) -> f64 {
        let (catalog, p) = (self.ctx.catalog, hands.person);
        let goods = &catalog.goods;
        let r = &catalog.recipes[ri];
        if r.technique.is_some_and(|t| !p.knows(t)) {
            return 0.0;
        }
        let Some(a) = catalog
            .activities
            .iter()
            .find(|a| a.recipe == Some(ri) && a.behavior == Behavior::Make)
        else {
            return 0.0;
        };
        let longest = f64::from(a.max_minutes);
        let holder = hands.shop.unwrap_or(self.hh.id);
        let kwh = if r.kwh_per_unit > 0.0 {
            let drives = |water| {
                self.pop
                    .shaft(self.ctx, holder, f64::INFINITY, longest / 60.0, water)
            };
            drives(Water::ByWheel).kwh
        } else {
            f64::INFINITY
        };
        let at_shop = |t: usize| {
            hands
                .shop
                .is_some_and(|f| self.pop.station_for(goods, f, t) >= decide::MIN_TOOL)
        };
        let shop_batches = hands
            .shop
            .and_then(|f| self.pop.firm(f))
            .map(|f| f.batches.as_slice())
            .unwrap_or_default();
        let free = |t: usize| hands.free_tools.get(t).copied().unwrap_or(0.0) >= decide::MIN_TOOL;
        if hands.age < a.min_age_years
            || hands.age > a.max_age_years
            || (a.daylight_only && hands.dark)
            || (hands.shop.is_none() && crew_of(goods, r) > 1)
            || kwh <= 0.0
            || self
                .hh
                .batches
                .iter()
                .chain(shop_batches)
                .any(|b| b.recipe == ri)
            || r.tools
                .iter()
                .any(|&t| !free(t) && !at_shop(t) && !self.pop.place_filled(self.ctx, holder, r, t))
        {
            return 0.0;
        }
        let per = r
            .outputs
            .iter()
            .find(|&&(o, _)| o == g)
            .map_or(0.0, |&(_, a)| a);
        let speed = r
            .skill
            .and_then(|k| Some(interpolate(&catalog.skills.get(k)?.speed, p.skill(k))))
            .unwrap_or(1.0)
            * hands.capacity
            * a.rate
            * super::worth::work_factor(catalog, self.stores, a);
        let mut units =
            make::units_from_inputs(r, hands.have).min(make::units_in(r, longest, speed));
        if r.kwh_per_unit > 0.0 {
            units = units.min(kwh / r.kwh_per_unit);
        }
        let made = units * per;
        if made.is_nan() { 0.0 } else { made.min(wanted) }
    }
}

impl Population {
    /// Leaves household `hh`, holding `stores`, wanting no tool it lacks that only serves to make
    /// what it can make now without it, unless the hours the tool would save it over its life are
    /// more than the tool costs it: unless the way with the tool, its wear counted, costs fewer
    /// hours a unit. Food is weighed by no bigger a batch than the days of it the household keeps
    /// made ready, the most it makes at once. A tool some other work needs, one that makes what
    /// nothing else at hand does, one it holds or has begun, and one it can put no figure on are
    /// wanted as before; so are machines that turn others, which are wanted by the place they
    /// would stand (`Population::cap_power_wants`).
    pub(crate) fn cap_unpaid_wants(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
        wants: &mut [f64],
    ) {
        let catalog = ctx.catalog;
        let goods = &catalog.goods;
        let known = |t: Option<usize>| t.is_none_or(knows);
        let weigh = Ways::new(self, ctx, hh, stores, costs);
        let hp = &ctx.params.household;
        let kcal_day = hh.members.len().max(1) as f64 * hp.daily_kcal_per_person;
        let at_once = |g: usize| match goods.get(g) {
            Some(d) if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 => {
                let days = if d.edible() {
                    hp.ready_food_days
                } else {
                    hp.processed_food_days
                };
                days * kcal_day / d.kcal_per_kg
            }
            _ => f64::INFINITY,
        };
        // The recipes it knows, and the work it knows that takes tools of its own, each by index in
        // the catalogue's order and read off it once, for every tool it lacks and every way a tool
        // is weighed against (an exact cut, ADR-0028 §1).
        let ways_once = OnceCell::new();
        let known_ways = || {
            ways_once.get_or_init(|| {
                (0..catalog.recipes.len())
                    .filter(|&r| known(catalog.recipes[r].technique))
                    .collect::<Vec<usize>>()
            })
        };
        let work_once = OnceCell::new();
        let known_work = || {
            work_once.get_or_init(|| {
                catalog
                    .activities
                    .iter()
                    .filter(|a| !a.tools.is_empty() && known(a.technique))
                    .collect::<Vec<_>>()
            })
        };
        for (t, want) in wants.iter_mut().enumerate().filter(|(_, w)| **w > 0.0) {
            if goods.get(t).is_none_or(|d| {
                d.tool.is_none() || d.power.is_some() || d.telegraph.is_some() || d.light.is_some()
            }) {
                continue;
            }
            let held: f64 = weigh
                .lookup
                .serving(t)
                .map(|g| stores.get(g).copied().unwrap_or(0.0).max(0.0))
                .sum();
            let used = |r: &RecipeDef| r.tools.contains(&t);
            if held >= decide::MIN_TOOL || known_work().iter().any(|a| a.tools.contains(&t)) {
                continue;
            }
            let mut uses = known_ways()
                .iter()
                .map(|&ri| (ri, &catalog.recipes[ri]))
                .filter(|(_, r)| used(r))
                .peekable();
            if uses.peek().is_none() {
                continue;
            }
            let unpaid = |(ri, r): (usize, &RecipeDef)| -> bool {
                let Some(&(out, _)) = r.outputs.first() else {
                    return false;
                };
                let others: Vec<usize> = known_ways()
                    .iter()
                    .copied()
                    .filter(|&o| {
                        let x = &catalog.recipes[o];
                        o != ri
                            && x.outputs.first().is_some_and(|&(g, a)| g == out && a > 0.0)
                            && !used(x)
                            && weigh.at_hand(o)
                    })
                    .collect();
                if others.is_empty() {
                    return false;
                }
                let batch = full_batch(r).min(at_once(out));
                if weigh.price(t, MATERIAL_DEPTH).is_none() {
                    return false;
                }
                let Some(with) = weigh.hours(ri, out, batch) else {
                    return false;
                };
                others
                    .iter()
                    .filter_map(|&o| weigh.hours(o, out, batch))
                    .any(|h| h <= with)
            };
            if uses.all(unpaid) {
                *want = 0.0;
            }
        }
    }
}

/// The activities that work recipe `r`, one of `catalog`'s own.
pub(super) fn works<'a>(
    catalog: &'a Catalog,
    r: &'a RecipeDef,
) -> impl Iterator<Item = &'a ActivityDef> {
    catalog.activities.iter().filter(move |a| {
        a.recipe
            .and_then(|i| catalog.recipes.get(i))
            .is_some_and(|x| std::ptr::eq(x, r))
    })
}

/// The most of its first output a session of recipe `r` gives, or a day's work of it where it
/// sets no most.
pub(super) fn full_batch(r: &RecipeDef) -> f64 {
    let per = r.outputs.first().map_or(1.0, |&(_, a)| a);
    let units = if r.max_units > 0.0 {
        r.max_units
    } else if r.unit_h > 0.0 {
        DAYS_WORK_H / r.unit_h
    } else {
        1.0
    };
    units * per
}

impl Weigh for Ways<'_, '_> {
    fn can_work(&self, r: usize) -> bool {
        let known = self.workable.borrow().get(&r).copied();
        known.unwrap_or_else(|| {
            let can = self
                .ctx
                .catalog
                .recipes
                .get(r)
                .is_some_and(|def| self.pop.can_work_way(self.ctx, self.hh, self.stores, def));
            self.workable.borrow_mut().insert(r, can);
            can
        })
    }

    /// Whether what recipe `r` is worked with is at hand at home: a tool in use of each it needs,
    /// the power it asks, and no machine that wants a crew, which only a works brings together
    /// (M10a slice DT; ADR-0033 §8).
    fn at_hand(&self, r: usize) -> bool {
        let goods = &self.ctx.catalog.goods;
        let held = |g: usize| self.stores.get(g).copied().unwrap_or(0.0);
        self.ctx.catalog.recipes.get(r).is_some_and(|r| {
            crew_of(goods, r) <= 1
                && r.tools.iter().all(|&t| {
                    make::tools_for_by(goods, &self.lookup, t, &held) >= decide::MIN_TOOL
                        || self.pop.place_filled(self.ctx, self.holder, r, t)
                })
                && self.pop.turns(self.ctx, self.holder, r)
        })
    }

    fn hours(&self, r: usize, g: usize, amount: f64) -> Option<f64> {
        let r = self.ctx.catalog.recipes.get(r)?;
        self.hours_at(r, g, (amount, self.holder), MATERIAL_DEPTH, None)
    }
}
