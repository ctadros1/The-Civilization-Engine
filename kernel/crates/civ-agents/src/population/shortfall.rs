//! What a household is short of toward what it would make: how it would make each tool it needs or
//! would sell, and what that, its lamps, its gas mains and its stores are made of (ADR-0006 §2;
//! M7d slice CE; M11d).

use super::{Ctx, LAMP_FUEL_HOURS, Population, market};
use crate::person::Household;
use crate::{decide, make};

/// What a household would make, by good, which its shortfall is reckoned toward.
pub(super) struct Toward<'a> {
    /// How much of each tool it still wants ([`make::tool_need`]).
    pub tools: &'a [f64],
    /// What each tool is worth making to sell (`Population::for_sale`).
    pub for_sale: &'a [f64],
    /// The stores it would gain from ([`crate::build::pots_wanted`]).
    pub pots: &'a [(f64, f64)],
    /// The first fuel its hearth burns a day, kilograms.
    pub fuel_day: f64,
}

/// What a household is short of toward what it would make, by good.
pub(super) struct Shortfall {
    /// How much of each material it must still bring or make.
    pub need: Vec<f64>,
    /// Whether that is for a tool its work waits on.
    pub blocked: Vec<bool>,
    /// Whether it is wanted as what a material is made of ([`market::MaterialWants::raw`]).
    pub raw: Vec<bool>,
    /// The tool each material it makes itself is for, and how much that tool is needed.
    pub made_for: Vec<Option<(usize, f64)>>,
    /// Kilograms of each fuel beyond its hearth's keep that a material it makes is made of.
    pub fuel: Vec<f64>,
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
            for_sale,
            pots,
            fuel_day,
        } = toward;
        let held_of = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let mut tool_material = vec![0.0; goods.len()];
        let mut tool_material_blocked = vec![false; goods.len()];
        let mut tool_material_raw = vec![false; goods.len()];
        // How each tool it needs is made: its own recipe, or a tool that serves for it that costs
        // fewer of its hours for each hour of use (M7d slice CE). And the materials those ways
        // need that it makes itself (copper for a copper axe): the tool each is for, and how
        // much of it.
        let can_work = |r: &crate::params::RecipeDef| self.can_work_way(ctx, hh, stores, r);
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
                    known.way_to_tool(catalog, t, &can_work, costs)
                }
            })
            .collect();
        let dug = |g: usize| self.unpriced_h(ctx, hh, g);
        let mut made_for: Vec<Option<(usize, f64)>> = vec![None; goods.len()];
        // A fuel goes toward what a tool's materials are made of beyond what its hearth keeps
        // (M11d, sixth part); the tool's own fuel and a pot's firing wood are weighed as before.
        let mut tool_fuel = vec![0.0; goods.len()];
        let beyond_hearth = |g: usize| {
            (held_of(g) - market::hearth_keep(params, goods, g, fuel_day, knows)).max(0.0)
        };
        for (t, need) in tool_need.iter().enumerate() {
            if *need <= 0.0 && for_sale.get(t).copied().unwrap_or(0.0) <= 0.0 {
                continue;
            }
            let Some(r) = ways[t].and_then(|r| catalog.recipes.get(r)) else {
                continue;
            };
            let blocked = make::tools_for_by(goods, known.lookup, t, &held_of) < decide::MIN_TOOL;
            let mut wanting = market::MaterialWants {
                need: &mut tool_material,
                blocked: &mut tool_material_blocked,
                made_for: &mut made_for,
                raw: &mut tool_material_raw,
                fuel: &mut tool_fuel,
                beyond_hearth: &beyond_hearth,
                costs,
                dug: &dug,
            };
            for &(g, amount) in &r.inputs {
                wanting.toward(
                    catalog,
                    &held_of,
                    &can_work,
                    (t, *need, blocked),
                    (g, amount),
                    market::MATERIAL_DEPTH,
                );
            }
        }
        // A whole lamp it holds wants its fuel, to `LAMP_FUEL_HOURS` of light: made as a tool's
        // material is, for the lamp (M10b slice DU).
        if let Some((lamp, fuel, kg_h)) = goods.iter().enumerate().find_map(|(g, d)| {
            let l = d.light.as_ref().filter(|l| !l.piped)?;
            (make::in_use(goods, g, held_of(g)) >= decide::MIN_TOOL).then_some((
                g,
                l.fuel?,
                l.kg_per_hour,
            ))
        }) {
            let reserve = kg_h * LAMP_FUEL_HOURS;
            let short = (reserve - held_of(fuel)).max(0.0);
            if short > 0.0 && reserve > 0.0 {
                made_for[fuel] = Some((lamp, short / reserve));
                if let Some(m) = tool_material.get_mut(fuel) {
                    *m += short;
                }
            }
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
            if short > 0.0
                && let Some(t) = tool_material.get_mut(p.good)
            {
                *t += short;
            }
        }
        // And what the pots it would gain from are made of, a session's worth at most.
        for (t, &(want, _)) in pots.iter().enumerate() {
            // Recipes are searched only for a pot it wants: most goods are not pots.
            if want <= 0.0 {
                continue;
            }
            let Some((r, per_unit)) = catalog.recipes.iter().find_map(|r| {
                r.outputs
                    .iter()
                    .find(|&&(g, _)| g == t)
                    .map(|&(_, amount)| (r, amount))
            }) else {
                continue;
            };
            if per_unit <= 0.0 {
                continue;
            }
            let units = (want / per_unit).min(r.max_units.max(1.0));
            for &(g, amount) in &r.inputs {
                if let Some(m) = tool_material.get_mut(g) {
                    *m += (amount * units - held_of(g)).max(0.0);
                }
            }
        }
        Shortfall {
            need: tool_material,
            blocked: tool_material_blocked,
            raw: tool_material_raw,
            made_for,
            fuel: tool_fuel,
            ways,
        }
    }
}
