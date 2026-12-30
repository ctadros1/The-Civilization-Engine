//! What a household plans to sow, and the seed it keeps for it: the ground its people, land and
//! hands would sow this season, the seed that plan is short of, and the grain set aside for it
//! (briefs `seed-for-sowing` and `protected-seed`).

use civ_core::{Handle, PermanentId};
use civ_land::{CropParams, Field, FieldStage};

use super::{
    Ctx, Population, home_hearth, manure_grain_per_kg, peak_ratio, stores_now, workable_share,
};
use crate::farm;
use crate::params::GoodDef;
use crate::person::{Flow, Household, stock_kcal};

/// Grain a household holding `stores` may put into seed, kilograms: what it holds beyond what it
/// eats until its harvest, `to_harvest` days off, after its other food, at `need_day` kcal a
/// day (brief `seed-for-sowing` §3 A; research 08-02 §2.3: in a crisis seed is eaten, so grain
/// that will be eaten is not sown).
fn grain_for_seed(
    stores: &[f64],
    goods: &[GoodDef],
    crop: &CropParams,
    need_day: f64,
    to_harvest: f64,
) -> f64 {
    let grain = stores.get(crop.good).copied().unwrap_or(0.0).max(0.0);
    let per_kg = goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
    if per_kg <= 0.0 {
        return grain;
    }
    let other = stock_kcal(stores, goods) - grain * per_kg;
    let eaten = ((need_day * to_harvest - other).max(0.0) / per_kg).min(grain);
    grain - eaten
}

impl Population {
    /// Every household with grain puts what its seed is short into seed now, as at its review
    /// day in the window (brief `seed-for-sowing` §3 A): for tests.
    #[doc(hidden)]
    pub fn seed_from_grain_for_tests(&mut self, ctx: &Ctx) {
        self.seed_from_grain(ctx, ctx.now.day_index(), true);
    }

    /// [`Self::seed_short_kg`] today: for tests.
    #[doc(hidden)]
    pub fn seed_short_kg_for_tests(&self, ctx: &Ctx, id: PermanentId) -> f64 {
        self.seed_short_kg(ctx, id, ctx.now.day_index())
    }

    /// Seed household `id` is short at the window for preparing ground, beyond what its grain
    /// would make up, kilograms (0 outside the window or under a tenth of a hectare's seed): what
    /// its plan still sows of the ground it holds unsown, less the seed it holds and the grain it
    /// need not eat before its harvest (brief `seed-for-sowing` §3 B).
    pub(super) fn seed_short_kg(&self, ctx: &Ctx, id: PermanentId, day: i64) -> f64 {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let ci = params.farm.crop;
        let Some(crops) = farm::Crops::of(ctx.catalog, params) else {
            return 0.0;
        };
        let crop = crops.grain();
        if !crop.can_prepare(day) || crop.good == crop.seed_good {
            return 0.0;
        }
        let Some(&hh) = self.hh_index.get(&id) else {
            return 0.0;
        };
        let Some(x) = self.households.get(hh) else {
            return 0.0;
        };
        let Some(plan) = self.plan_sow_ha(ctx, hh, ci) else {
            return 0.0;
        };
        // A field part-sown has the seed for its sown part in it: that part is sown, not unsown.
        let sown = farm::sown_ha(self.fields_of(ctx.land, id), crop, ci);
        let held: f64 = self
            .fields_of(ctx.land, id)
            .filter(|f| usize::from(f.crop) == ci && f.stage != FieldStage::Reaped)
            .map(Field::area_ha)
            .sum();
        let unsown = (held - sown).max(0.0);
        let stores = stores_now(x, now, params, goods);
        let need_day = x.members.len() as f64 * params.household.daily_kcal_per_person;
        let to_harvest = farm::days_to_harvest(&crops, self.fields_of(ctx.land, id), day);
        let free = grain_for_seed(&stores, goods, crop, need_day, to_harvest);
        let seed = stores.get(crop.seed_good).copied().unwrap_or(0.0).max(0.0);
        // Only the ground it holds: new ground its plan wants is broken and sown from its own
        // grain, not borrowed for (the window may close before it is ready).
        let short = (plan - sown).clamp(0.0, unsown) * crop.seed_kg_per_ha - seed - free;
        if short < 0.1 * crop.seed_kg_per_ha {
            return 0.0;
        }
        short
    }

    /// The crops other than the grain that household `household`'s fields are under, each with
    /// what its fields are read by and the seed it holds for it in `stores` (slice B20a): none
    /// where it grows the grain alone.
    pub(super) fn other_crops<'c>(
        &self,
        ctx: &Ctx<'c>,
        household: PermanentId,
        stores: &[f64],
    ) -> Vec<farm::Grown<'c>> {
        let mut others: Vec<farm::Grown<'c>> = Vec::new();
        for f in self.fields_of(ctx.land, household) {
            let ci = usize::from(f.crop);
            if ci == ctx.params.farm.crop || others.iter().any(|g| g.ci == ci) {
                continue;
            }
            let Some(crop) = ctx.catalog.crops.get(ci) else {
                continue;
            };
            others.push(farm::Grown {
                ci,
                crop,
                kcal_per_kg: ctx
                    .catalog
                    .goods
                    .get(crop.good)
                    .map_or(0.0, |g| g.kcal_per_kg),
                seed_kg: stores.get(crop.seed_good).copied().unwrap_or(0.0).max(0.0),
                workable_share: workable_share(ctx.land, ci),
                dung_kg_per_kg: manure_grain_per_kg(ctx.params, ctx.land_params, crop),
            });
        }
        others
    }

    /// Hectares the household at `hh` plans to sow of crop `ci` in its coming season, bounded by
    /// its ground and its hands ([`farm::plan_area_ha`]): of the grain, what its people need; of
    /// another crop, the ground it holds under it, so that no small field is taken for a year's
    /// food and its harvest kept back whole as seed (slice B20a). The plan seed is kept by, at
    /// threshing and, for the grain, again at the window.
    pub(super) fn plan_sow_ha(&self, ctx: &Ctx, hh: Handle<Household>, ci: usize) -> Option<f64> {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let crop = ctx.catalog.crops.get(ci)?;
        let x = self.households.get(hh)?;
        let begun = farm::begun_ha(self.fields_of(ctx.land, x.id), ci);
        let need: f64 = if ci == params.farm.crop {
            let kcal = goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
            let fields = self.fields_of(ctx.land, x.id);
            let expected = farm::expected_yield_kg_ha(fields, crop, ci, now.day_index());
            farm::need_area_ha(x.members.len(), params, crop, kcal, expected)
        } else {
            // Ground a plan reserved begins no crop again (M8c slice CU).
            self.fields_of(ctx.land, x.id)
                .filter(|f| usize::from(f.crop) == ci && f.reserved.is_none())
                .map(Field::area_ha)
                .sum()
        };
        let labour = self.labour_per_day(&x.members, now, params);
        let share = farm::plan_share(workable_share(ctx.land, ci), peak_ratio(params));
        Some(farm::plan_area_ha(need, begun, labour, share, crop))
    }

    /// [`Self::protected_seed_of`]: for tests.
    #[doc(hidden)]
    pub fn protected_seed_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<(usize, f64)> {
        self.protected_seed_of(ctx, household)
    }

    /// The seed household `household` never eats, `(good, kg)`: its plan's, less the ground it
    /// has sown, and none once the window has closed on ground sown ([`farm::protected_seed`];
    /// brief `protected-seed`, §5). Asked only of one hungry enough to eat the reserve
    /// ([`may_eat_reserve`]), so a meal does not plan.
    pub(super) fn protected_seed_of(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<(usize, f64)> {
        let ci = ctx.params.farm.crop;
        let crop = ctx.catalog.crops.get(ci)?;
        let hh = *self.hh_index.get(&household)?;
        // A field part-sown has the seed for its sown part in it.
        let sown = farm::sown_ha(self.fields_of(ctx.land, household), crop, ci);
        farm::protected_seed(
            crop,
            self.plan_sow_ha(ctx, hh, ci)?,
            sown,
            ctx.now.day_index(),
        )
    }

    /// Seed set aside from a household's own grain at the window (brief `seed-for-sowing` §3 A;
    /// research 08-02 §2.3, planning behaviour: the seed reserve comes first): on its review day
    /// while ground may be prepared for the crop, a household whose seed falls short of what its
    /// plan still sows puts grain into seed, up to the shortfall and the grain it holds beyond
    /// what it eats until its harvest ([`grain_for_seed`]). Counted as at threshing: got as seed,
    /// not as grain.
    /// `everyone`: every household now, whatever its review day (for tests).
    pub(super) fn seed_from_grain(&mut self, ctx: &Ctx, day: i64, everyone: bool) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let ci = params.farm.crop;
        let Some(crops) = farm::Crops::of(ctx.catalog, params) else {
            return;
        };
        let crop = crops.grain();
        if !crop.can_prepare(day) || crop.good == crop.seed_good {
            return;
        }
        let review = i64::from(params.credit.review_days.max(1));
        let due: Vec<Handle<Household>> = self
            .households
            .iter()
            .filter(|(_, x)| {
                x.settlement.is_some()
                    && !x.members.is_empty()
                    && (everyone || (x.id.get() as i64 + day).rem_euclid(review) == 0)
                    && x.stores.get(crop.good).is_some_and(|&g| g > 1e-9)
            })
            .map(|(h, _)| h)
            .collect();
        for hh in due {
            let Some(id) = self.households.get(hh).map(|x| x.id) else {
                continue;
            };
            // The ground still to sow: a field part-sown has the seed for its sown part in it.
            let sown = farm::sown_ha(self.fields_of(ctx.land, id), crop, ci);
            let Some(plan) = self.plan_sow_ha(ctx, hh, ci) else {
                continue;
            };
            let want = (plan - sown).max(0.0) * crop.seed_kg_per_ha;
            let to_harvest = farm::days_to_harvest(&crops, self.fields_of(ctx.land, id), day);
            let Some(x) = self.households.get_mut(hh) else {
                continue;
            };
            let members = x.members.len();
            x.settle_stores(now, goods, &home_hearth(params, members));
            x.stores.resize(goods.len(), 0.0);
            let need_day = members as f64 * params.household.daily_kcal_per_person;
            let free = grain_for_seed(&x.stores, goods, crop, need_day, to_harvest);
            let to_seed = (want - x.stores[crop.seed_good].max(0.0)).clamp(0.0, free);
            if to_seed <= 1e-9 {
                continue;
            }
            x.stores[crop.good] -= to_seed;
            x.stores[crop.seed_good] += to_seed;
            x.flows.add(Flow::Got, crop.good, -to_seed);
            x.flows.add(Flow::Got, crop.seed_good, to_seed);
        }
    }
}
