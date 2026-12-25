//! What a household wants: the one place its wants are listed (slice B05). A decision, what the
//! household keeps back from sale and what it would buy all read this list, so nothing it wants
//! for itself is offered to its neighbours, and nothing is made that it would not keep.

use super::{Ctx, Population};
use crate::make;
use crate::person::Household;

impl Population {
    /// How many of each good household `hh`, holding `stores`, wants, by good
    /// ([`make::tool_need`] says how much of one it still lacks): tools for the work of its
    /// members ([`make::tool_wants_for`]), a machine only where it could stand and pay
    /// ([`Self::cap_power_wants`]), and no tool that costs more than it saves
    /// ([`Self::cap_unpaid_wants`]). `knows` the techniques anyone in it knows, `costs` its own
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
        wants
    }
}
