//! What a household is short of toward what it would make: how it would make each tool it needs or
//! would sell, and what that, its lamps, engines, gas mains and stores are made of (ADR-0006 §2;
//! M7d slice CE; M11d).

use super::ways::Ways;
use super::{Ctx, LAMP_FUEL_HOURS, MIN_PRESERVE_DAYS, Population, machines, market, worth};
use crate::params::GoodUse;
use crate::person::Household;
use crate::{decide, make};

/// What a household would make, by good, which its shortfall is reckoned toward.
pub(super) struct Toward<'a> {
    /// How much of each tool it still wants ([`make::tool_need`]).
    pub tools: &'a [f64],
    /// The share of its worth each good that meets a want leaves, made
    /// (`Population::want_shares`): empty where nothing does, and all others whole.
    pub shares: &'a [f64],
    /// What each tool is worth making to sell (`Population::for_sale`).
    pub for_sale: &'a [f64],
    /// The stores it would gain from ([`crate::build::pots_wanted`]).
    pub pots: &'a [(f64, f64)],
    /// The first fuel its hearth burns a day, kilograms.
    pub fuel_day: f64,
    /// Kilograms of each fuel already wanted beyond its hearth's keep for what a building's
    /// materials are made of (slice B27), which what is wanted here adds to.
    pub fuel: &'a [f64],
}

/// One good a household is short of toward what it would make: how much, how it counts, and what
/// for.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Short {
    pub good: usize,
    /// How much of it, as a material, it must still bring or make.
    pub kg: f64,
    /// Whether that is for a tool its work waits on.
    pub blocked: bool,
    /// Whether it is wanted as what a material is made of (ore for a metal), not as one of a
    /// tool's own materials (M11d: what a household goes prospecting for).
    pub raw: bool,
    /// The most any one thing it is wanted for counts for, 0-1: 1 for a tool or a store, and for a
    /// good that meets a want the share of its worth it leaves (slice B05).
    pub share: f64,
    /// Kilograms of it as a fuel, beyond its hearth's keep, that a material it makes is made of
    /// (wood for charcoal), which gathering it is weighed toward (M11d, sixth part).
    pub fuel_kg: f64,
    /// The tool or store it is for, where the household makes it itself, and how much that is
    /// needed: a tool's need, by the share of its worth it leaves for one that meets a want, or
    /// the share of a trip's worth of food the store's making would keep.
    pub made_for: Option<(usize, f64)>,
    /// Units of it that go toward a machine worth more over its life than it costs (slice B08;
    /// ADR-0048), and each unit times how many times over that repays its hours: of the machine
    /// itself, what is still to be built of it.
    pub life_kg: f64,
    pub life_times: f64,
    /// Hours of the household's work a unit of that costs it: 0 where nothing says.
    pub cost_h: f64,
}

impl Short {
    /// `amount` more of it goes toward a machine that repays its hours `times` over.
    pub(super) fn over_life(&mut self, amount: f64, times: f64) {
        if times > 0.0 {
            self.life_kg += amount;
            self.life_times += amount * times;
        }
    }

    /// How many times over the machines it is for would repay an hour spent on it: 0 for none.
    pub(super) fn times_over(&self) -> f64 {
        if self.life_kg > 0.0 {
            self.life_times / self.life_kg
        } else {
            0.0
        }
    }

    /// What bringing it home is worth over the life of the machines it is for, if it is for any.
    pub(super) fn trip_over_life(&self) -> Option<decide::OverLife> {
        let hours_kg = self.cost_h * self.times_over();
        (hours_kg > 0.0).then_some(decide::OverLife {
            kg: self.life_kg,
            hours_kg,
        })
    }
}

/// What a household is short of, one row a good, in the catalogue's order. A handful of goods, so
/// a row is found among them and none is kept for the rest.
#[derive(Debug, Default)]
pub(super) struct ShortList(Vec<Short>);

impl ShortList {
    /// What it is short of good `g`: nothing where it has no row.
    pub(super) fn of(&self, g: usize) -> Short {
        self.0
            .binary_search_by_key(&g, |s| s.good)
            .map_or(Short::default(), |i| self.0[i])
    }

    /// Every row, in the catalogue's order.
    pub(super) fn rows(&self) -> &[Short] {
        &self.0
    }

    /// The row of good `g`, made empty where there is none yet.
    pub(super) fn row(&mut self, g: usize) -> &mut Short {
        let i = self
            .0
            .binary_search_by_key(&g, |s| s.good)
            .unwrap_or_else(|i| {
                let empty = Short {
                    good: g,
                    ..Short::default()
                };
                self.0.insert(i, empty);
                i
            });
        &mut self.0[i]
    }
}

/// What a household is short of toward what it would make, and how it would make it.
pub(super) struct Shortfall {
    /// What it must still bring or make, by good.
    pub short: ShortList,
    /// The recipe it would make each tool it needs or would sell by.
    pub ways: Vec<Option<usize>>,
}

impl Population {
    /// What household `hh`, holding `stores`, is short of toward what it would make (`toward`):
    /// `knows` the techniques anyone in it knows, `costs` its own costs of each good, and `known`
    /// what the decision asking already worked out of it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn shortfall(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        known: market::Known<'_>,
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
        toward: Toward<'_>,
    ) -> Shortfall {
        let (params, catalog) = (ctx.params, ctx.catalog);
        let goods = &catalog.goods;
        let Toward {
            tools: tool_need,
            shares,
            for_sale,
            pots,
            fuel_day,
            fuel,
        } = toward;
        let held_of = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let mut short_list = ShortList::default();
        // What a building's materials want of a fuel already is wanted whole.
        for (g, &kg) in fuel.iter().enumerate().filter(|&(_, &kg)| kg > 0.0) {
            let row = short_list.row(g);
            (row.fuel_kg, row.share) = (kg, 1.0);
        }
        // How each tool it needs is made: by the recipe of it, or of a tool that serves for it,
        // that costs the fewest of its hours for each hour of use (M7d slice CE). And the
        // materials those ways need that it makes itself (copper for a copper axe): the tool each
        // is for, and how much of it.
        let weigh = Ways::new(self, ctx, hh, stores, costs);
        // What a machine takes that it can neither get nor make it reckons at what buying it
        // takes, so that it works at the rest of one others sell it the copper for (slice B08).
        let bought = Ways::new(self, ctx, hh, stores, costs).or_bought();
        // Only for a tool it needs or would make to sell: no other way is ever asked for.
        let ways: Vec<Option<usize>> = (0..goods.len())
            .map(|t| {
                if goods[t].tool.is_none()
                    || (tool_need[t] <= 0.0 && for_sale.get(t).copied().unwrap_or(0.0) <= 0.0)
                {
                    None
                } else if goods[t].tool.as_ref().is_some_and(|x| x.serves.is_some()) {
                    known.lookup.first_maker(t)
                } else {
                    known.way_to_tool(catalog, t, &weigh)
                }
            })
            .collect();
        // A fuel goes toward what a tool's materials are made of beyond what its hearth keeps
        // (M11d, sixth part); the tool's own fuel and a pot's firing wood are weighed as before.
        let beyond_hearth = |g: usize| {
            (held_of(g) - market::hearth_keep(params, goods, g, fuel_day, knows)).max(0.0)
        };
        let own_costs = std::cell::OnceCell::new();
        for (t, need) in tool_need.iter().enumerate() {
            if *need <= 0.0 && for_sale.get(t).copied().unwrap_or(0.0) <= 0.0 {
                continue;
            }
            let Some(r) = ways[t].and_then(|r| catalog.recipes.get(r)) else {
                continue;
            };
            // No work waits on a good that meets a want, and what it is made of is fetched and
            // made for the share of its worth that is left, or that selling it leaves.
            let meets_want = worth::meets_want(catalog, t);
            // One half built asks for the other half, and one whole for what mends it.
            let part = make::still_to_build(goods, t, *need);
            let blocked = !meets_want
                && make::tools_for_by(goods, known.lookup, t, &held_of) < decide::MIN_TOOL;
            // A machine it has none of in use is weighed by what it would bring over its life
            // (slice B08; ADR-0048), and so is the work still to be done on it.
            let times = if blocked && *need > 0.0 && goods[t].power.is_some() {
                let asking = machines::Asking {
                    hh,
                    stores,
                    knows,
                    costs: own_costs.get_or_init(costs),
                    weigh: &bought,
                    way: &|x| known.way_to_tool(catalog, x, &weigh),
                };
                self.times_over(ctx, &asking, t)
            } else {
                0.0
            };
            if times > 0.0 {
                short_list.row(t).over_life(part, times);
            }
            let (need, counts) = if meets_want {
                let share = need * shares.get(t).copied().unwrap_or(0.0);
                let share = share.max(for_sale.get(t).copied().unwrap_or(0.0));
                (share, share.min(worth::MOST_SHARE))
            } else {
                (*need, 1.0)
            };
            let mut wanting = market::MaterialWants {
                short: &mut short_list,
                counts,
                times,
                beyond_hearth: &beyond_hearth,
                lookup: known.lookup,
                weigh: &weigh,
            };
            for &(g, amount) in &r.inputs {
                wanting.toward(
                    catalog,
                    &held_of,
                    (t, need, blocked),
                    (g, amount * part),
                    market::MATERIAL_DEPTH,
                );
            }
        }
        // A whole lamp it holds wants its fuel, to `LAMP_FUEL_HOURS` of light: made as a tool's
        // material is, for the lamp (M10b slice DU).
        if let Some((lamp, oil, kg_h)) = goods.iter().enumerate().find_map(|(g, d)| {
            let l = d.light.as_ref().filter(|l| !l.piped)?;
            (make::in_use(goods, g, held_of(g)) >= decide::MIN_TOOL).then_some((
                g,
                l.fuel?,
                l.kg_per_hour,
            ))
        }) {
            let reserve = kg_h * LAMP_FUEL_HOURS;
            let short = (reserve - held_of(oil)).max(0.0);
            if short > 0.0 && reserve > 0.0 {
                let row = short_list.row(oil);
                (row.made_for, row.share) = (Some((lamp, short / reserve)), 1.0);
                row.kg += short;
            }
        }
        // And a whole engine it holds its fuel, to a day's work of it (slice B08): made as the
        // lamp's is, with what it is made of in turn (coal for its gas).
        for (engine, f, reserve) in self.engines_to_feed(ctx, hh, stores, knows, costs) {
            // With the reserve made up, what rounding leaves of the sum is no want.
            let dust = reserve * 1e-6;
            if goods.get(f).is_some_and(|d| d.purpose == GoodUse::Fuel) {
                let more = (reserve - beyond_hearth(f)).max(0.0);
                if more > dust {
                    let row = short_list.row(f);
                    row.fuel_kg += more;
                    row.share = 1.0;
                }
                continue;
            }
            let short = (reserve - held_of(f)).max(0.0);
            if short <= dust {
                continue;
            }
            let mut wanting = market::MaterialWants {
                short: &mut short_list,
                counts: 1.0,
                times: 0.0,
                beyond_hearth: &beyond_hearth,
                lookup: known.lookup,
                weigh: &weigh,
            };
            wanting.toward(
                catalog,
                &held_of,
                (engine, short / reserve, false),
                (f, reserve),
                market::MATERIAL_DEPTH,
            );
        }
        // A works laying a gas main wants the pipe the rest of it takes, as a tool's material is
        // wanted (M10b slice DY, fourth part).
        if let Some(p) = ctx.land_params.gas_main
            && let Some(m) = ctx
                .land
                .gas
                .mains
                .iter()
                .find(|m| m.works == hh.id && !m.whole())
        {
            let need = f64::from(m.length_m - m.laid_m).max(0.0) * p.good_kg_m;
            let short = (need - held_of(p.good)).max(0.0);
            if short > 0.0 {
                let row = short_list.row(p.good);
                row.kg += short;
                row.share = 1.0;
            }
        }
        // And what the stores it would gain from are made of, a session's worth at most: what of
        // that it makes itself (yarn for a woven sack), and what that is made of in turn, walked
        // back as a tool's materials are. It is made for a store only as far as the store would
        // be: where somebody knows how, and the next one would keep food worth making it for.
        let kcal_day = hh.members.len().max(1) as f64 * params.household.daily_kcal_per_person;
        let half = (params.decision.trip_half_worth_days * kcal_day).max(1.0);
        for (t, &(want, kcal)) in pots.iter().enumerate() {
            // Recipes are searched only for a store it wants: most goods are not stores.
            if want <= 0.0 {
                continue;
            }
            let made_by = |r: usize| {
                let r = catalog.recipes.get(r)?;
                let &(_, per) = r.outputs.iter().find(|&&(g, _)| g == t)?;
                (per > 0.0).then_some((r, per))
            };
            let makers = known.lookup.makers(t);
            let way = (makers.len() > 1)
                .then(|| market::way_to_material(catalog, known.lookup, (t, want), &weigh))
                .flatten()
                .map(|(r, _)| r);
            let Some((r, per_unit)) = way.or(known.lookup.first_maker(t)).and_then(made_by) else {
                continue;
            };
            let units = (want / per_unit).min(r.max_units.max(1.0));
            let kept = kcal * per_unit;
            let worth_it = r.technique.is_none_or(knows)
                && kcal >= MIN_PRESERVE_DAYS * params.household.daily_kcal_per_person;
            let mut wanting = market::MaterialWants {
                short: &mut short_list,
                counts: 1.0,
                times: 0.0,
                beyond_hearth: &beyond_hearth,
                lookup: known.lookup,
                weigh: &weigh,
            };
            for &(g, amount) in &r.inputs {
                wanting.toward(
                    catalog,
                    &held_of,
                    (t, kept / (kept + half), false),
                    (g, amount * units),
                    if worth_it { market::MATERIAL_DEPTH } else { 0 },
                );
            }
        }
        for s in short_list.0.iter_mut().filter(|s| s.life_kg > 0.0) {
            let price = bought.price(s.good, market::MATERIAL_DEPTH);
            s.cost_h = price.unwrap_or(0.0);
        }
        Shortfall {
            short: short_list,
            ways,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_list_has_one_row_a_good_and_nothing_of_the_rest() {
        let mut list = ShortList::default();
        list.row(7).kg += 2.0;
        list.row(3).fuel_kg += 5.0;
        list.row(7).kg += 0.5;
        list.row(3).blocked = true;
        let goods: Vec<usize> = list.0.iter().map(|s| s.good).collect();
        assert_eq!(goods, [3, 7]);
        assert_eq!(list.of(7).kg, 2.5);
        assert_eq!((list.of(3).fuel_kg, list.of(3).blocked), (5.0, true));
        assert_eq!(list.of(4), Short::default());
    }

    #[test]
    fn a_good_for_two_machines_is_worth_the_mean_of_them_by_the_kilogram() {
        let mut ore = Short {
            kg: 60.0,
            cost_h: 0.5,
            ..Short::default()
        };
        assert_eq!((ore.times_over(), ore.trip_over_life()), (0.0, None));
        // Toward a hoe, nothing is reckoned over its life.
        ore.over_life(10.0, 0.0);
        assert_eq!(ore.trip_over_life(), None);
        // Thirty kilograms toward one worth its hours twice over, ten toward one worth six times.
        ore.over_life(30.0, 2.0);
        ore.over_life(10.0, 6.0);
        assert_eq!(ore.times_over(), 3.0);
        let trip = decide::OverLife {
            kg: 40.0,
            hours_kg: 1.5,
        };
        assert_eq!(ore.trip_over_life(), Some(trip));
        // Where nothing says what it costs, nothing says what a trip for it brings nearer.
        ore.cost_h = 0.0;
        assert_eq!(ore.trip_over_life(), None);
    }
}
