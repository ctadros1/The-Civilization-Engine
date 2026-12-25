//! What a household wants: the one place its wants are listed (slice B05). A decision, what the
//! household keeps back from sale and what it would buy all read this list, so nothing it wants
//! for itself is offered to its neighbours, and nothing is made that it would not keep.

use super::{Ctx, Population, light_hour_cost};
use crate::make;
use crate::person::Household;

impl Population {
    /// How many of each good household `hh`, holding `stores`, wants, by good
    /// ([`make::tool_need`] says how much of one it still lacks): tools for the work of its
    /// members ([`make::tool_wants_for`]), a machine only where it could stand and pay
    /// ([`Self::cap_power_wants`]), no tool that costs more than it saves
    /// ([`Self::cap_unpaid_wants`]), and a light worth its fuel. `knows` the techniques anyone in it knows, `costs` its own
    /// costs of each good.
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
}
