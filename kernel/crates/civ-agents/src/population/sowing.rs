//! What a household plans to sow, and the seed it keeps for it: the ground its people, land and
//! hands would sow this season, the seed that plan is short of, and the grain set aside for it
//! (briefs `seed-for-sowing` and `protected-seed`); and which of its ground bears a crop grown
//! beside its grain (slice B20c).

use civ_core::{Handle, PermanentId};
use civ_land::{CropParams, Field, FieldStage};

use super::{
    Ctx, Population, cell_of, home_hearth, manure_grain_per_kg, peak_ratio, stores_now,
    workable_share,
};
use crate::farm;
use crate::params::{GoodDef, SecondCrop};
use crate::person::{Flow, Household, stock_kcal};

/// The share of a field's seed a household must hold to turn the field to a second crop (slice
/// B20c). NUDGE: a tuning value. Seed kept two winters for ground to sow it on loses about a tenth
/// of its weight under a roof and a quarter without one (research 08-02 §7.1's store losses), and
/// ground short of seed is sown in part; with less than this the field would do better in grain.
const SEED_TO_TURN: f64 = 0.75;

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
    /// its ground and its hands ([`farm::plan_area_ha`]): of the grain, what its people need beyond
    /// what its second crops bring; of a second crop, its share, in whole fields (slice B20c); of
    /// any other, the ground it holds under it, so that no small field is taken for a year's food
    /// and its harvest kept back whole as seed (slice B20a). The plan seed is kept by, at
    /// threshing and again as the season opens.
    pub(super) fn plan_sow_ha(&self, ctx: &Ctx, hh: Handle<Household>, ci: usize) -> Option<f64> {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let crop = ctx.catalog.crops.get(ci)?;
        let x = self.households.get(hh)?;
        let begun = farm::begun_ha(self.fields_of(ctx.land, x.id), ci);
        let need: f64 = if ci == params.farm.crop {
            let kcal = goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
            let fields = self.fields_of(ctx.land, x.id);
            let expected = farm::expected_yield_kg_ha(fields, crop, ci, now.day_index());
            let instead = self.instead_kg(ctx, x.id);
            farm::need_area_beside_ha(x.members.len(), params, crop, kcal, expected, instead)
        } else if let Some(second) = params.farm.second.iter().find(|s| s.crop == ci) {
            let kcal = goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
            let share = farm::second_share_ha(x.members.len(), params, crop, kcal, second.share);
            farm::whole_fields_ha(share, params)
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

    /// The grain's of [`Self::protected_seed_of`]: for tests.
    #[doc(hidden)]
    pub fn protected_seed_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<(usize, f64)> {
        let seed = ctx.catalog.crops.get(ctx.params.farm.crop)?.seed_good;
        self.protected_seed_of(ctx, household)
            .into_iter()
            .find(|&(g, _)| g == seed)
    }

    /// The seed household `household` never eats, `(good, kg)` of each crop its people grow: its
    /// plan's, less the ground it has sown, and none once the window has closed on ground sown
    /// ([`farm::protected_seed`]; brief `protected-seed`, §5). Asked only of one hungry enough to
    /// eat the reserve ([`may_eat_reserve`]), so a meal does not plan.
    pub(super) fn protected_seed_of(&self, ctx: &Ctx, household: PermanentId) -> Vec<(usize, f64)> {
        let Some(&hh) = self.hh_index.get(&household) else {
            return Vec::new();
        };
        ctx.params
            .farm
            .grown()
            .filter_map(|ci| {
                let crop = ctx.catalog.crops.get(ci)?;
                // A field part-sown has the seed for its sown part in it.
                let sown = farm::sown_ha(self.fields_of(ctx.land, household), crop, ci);
                let plan = self.plan_sow_ha(ctx, hh, ci)?;
                farm::protected_seed(crop, plan, sown, ctx.now.day_index())
            })
            .collect()
    }

    /// Seed set aside from a household's own grain at the window (brief `seed-for-sowing` §3 A;
    /// research 08-02 §2.3, planning behaviour: the seed reserve comes first): on its review day
    /// while ground may be prepared for the crop, a household whose seed falls short of what its
    /// plan still sows puts grain into seed, up to the shortfall and the grain it holds beyond
    /// what it eats until its harvest ([`grain_for_seed`]). Counted as at threshing: got as seed,
    /// not as grain.
    /// `everyone`: every household now, whatever its review day (for tests).
    pub(super) fn seed_from_grain(&mut self, ctx: &Ctx, day: i64, everyone: bool) {
        let params = ctx.params;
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
            self.put_into_seed(ctx, hh, crop, want, to_harvest);
        }
    }

    /// The household at `hh` puts what it holds of `crop` into seed until it has `want` kilograms
    /// of it, but for what it eats until its harvest, `to_harvest` days off ([`grain_for_seed`]).
    fn put_into_seed(
        &mut self,
        ctx: &Ctx,
        hh: Handle<Household>,
        crop: &CropParams,
        want: f64,
        to_harvest: f64,
    ) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(x) = self.households.get_mut(hh) else {
            return;
        };
        let members = x.members.len();
        x.settle_stores(now, goods, &home_hearth(params, members));
        x.stores.resize(goods.len(), 0.0);
        let need_day = members as f64 * params.household.daily_kcal_per_person;
        let free = grain_for_seed(&x.stores, goods, crop, need_day, to_harvest);
        let to_seed = (want - x.stores[crop.seed_good].max(0.0)).clamp(0.0, free);
        if to_seed <= 1e-9 {
            return;
        }
        x.stores[crop.good] -= to_seed;
        x.stores[crop.seed_good] += to_seed;
        x.flows.add(Flow::Got, crop.good, -to_seed);
        x.flows.add(Flow::Got, crop.seed_good, to_seed);
    }

    /// The grain household `household` need not grow for what its second crops are expected to
    /// bring, kilograms: the food of each of their fields at a cautious share of what the field is
    /// expected to give, less its seed, as its grain's ground is reckoned (slice B20c). 0 where
    /// its people grow the grain alone.
    pub(super) fn instead_kg(&self, ctx: &Ctx, household: PermanentId) -> f64 {
        let (params, catalog) = (ctx.params, ctx.catalog);
        if params.farm.second.is_empty() {
            return 0.0;
        }
        let kcal_of =
            |crop: &CropParams| catalog.goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
        let grain = catalog.crops.get(params.farm.crop).map_or(0.0, kcal_of);
        if grain <= 0.0 {
            return 0.0;
        }
        let year = civ_land::calendar_year(ctx.now.day_index());
        let mut kcal = 0.0;
        for f in self.second_fields(ctx, household) {
            let Some(crop) = catalog.crops.get(usize::from(f.crop)) else {
                continue;
            };
            let expected = f.expected_kg_per_ha(crop, year) * params.farm.plan_yield_share;
            kcal += (expected - crop.seed_kg_per_ha).max(0.0) * f.area_ha() * kcal_of(crop);
        }
        kcal / grain
    }

    /// Hectares household `household` works under its second crops (slice B20c).
    pub(super) fn second_ground_ha(&self, ctx: &Ctx, household: PermanentId) -> f64 {
        if ctx.params.farm.second.is_empty() {
            return 0.0;
        }
        self.second_fields(ctx, household)
            .fold(0.0, |ha, f| ha + f.area_ha())
    }

    /// The fields household `household` works under a second crop, but for ground a plan reserved,
    /// which begins no crop again (M8c slice CU).
    fn second_fields<'l>(
        &self,
        ctx: &'l Ctx,
        household: PermanentId,
    ) -> impl Iterator<Item = &'l Field> {
        self.fields_of(ctx.land, household).filter(move |f| {
            f.reserved.is_none()
                && ctx
                    .params
                    .farm
                    .second
                    .iter()
                    .any(|s| s.crop == usize::from(f.crop))
        })
    }

    /// Every household settles which of its ground bears its second crops now, as at its review
    /// day as the season opens ([`Self::turn_fields`]): for tests.
    #[doc(hidden)]
    pub fn turn_fields_for_tests(&mut self, ctx: &mut Ctx) {
        let day = ctx.now.day_index();
        self.turn_fields(ctx, day, true);
    }

    /// Households settle which of their ground bears the crops they grow beside their grain
    /// (slice B20c), each at its last review before ground may be prepared for the grain and at
    /// those from then until the grain may be sown ([`Self::turn_for`]). Does nothing where people
    /// grow the grain alone. `everyone`: every household now, whatever its review day, on any day
    /// (for tests).
    pub(super) fn turn_fields(&mut self, ctx: &mut Ctx, day: i64, everyone: bool) {
        let params = ctx.params;
        if params.farm.second.is_empty() {
            return;
        }
        let Some(grain) = ctx.catalog.crops.get(params.farm.crop) else {
            return;
        };
        let review = i64::from(params.credit.review_days.max(1));
        let opening = !grain.can_sow(day) && farm::days_to_window(grain, day) < review as f64;
        if !(opening || everyone) {
            return;
        }
        let due: Vec<Handle<Household>> = self
            .households
            .iter()
            .filter(|(_, x)| {
                x.settlement.is_some()
                    && !x.members.is_empty()
                    && (everyone || (x.id.get() as i64 + day).rem_euclid(review) == 0)
            })
            .map(|(h, _)| h)
            .collect();
        for hh in due {
            for &second in &params.farm.second {
                self.turn_for(ctx, hh, second, day);
            }
        }
    }

    /// The household at `hh` settles which of its fields bear `second` this year (slice B20c;
    /// research 03-04 §2.4, 07-04 §1.6: a rotation is the sequence of crops on a piece of ground).
    /// Ground that has borne it, and ground it has no seed for, goes back to the grain. Then, with
    /// seed for them, it turns whole fields to it up to its share ([`farm::second_share_ha`]), and
    /// up to the same share of the ground it works while that is less than it needs: of the fields
    /// it would crop with the grain this year, those that would give the least grain for their
    /// work, and only where the last harvest was of the grain. So it takes no ground that would
    /// rest and no new ground, and none that gave it at its last harvest. It turns no field let to
    /// it, nor one kept for a crop come back for.
    fn turn_for(&mut self, ctx: &mut Ctx, hh: Handle<Household>, second: SecondCrop, day: i64) {
        let (now, params, catalog) = (ctx.now, ctx.params, ctx.catalog);
        let goods = &catalog.goods;
        let (Some(crops), Some(crop)) = (
            farm::Crops::of(catalog, params),
            catalog.crops.get(second.crop),
        ) else {
            return;
        };
        let (grain_ci, second_ci) = (params.farm.crop as u16, second.crop as u16);
        let Some((id, members)) = self.households.get(hh).map(|x| (x.id, x.members.len())) else {
            return;
        };
        let good = goods.get(crop.good);
        let share = farm::second_share_ha(
            members,
            params,
            crop,
            good.map_or(0.0, |g| g.kcal_per_kg),
            second.share,
        );
        let half_life = goods.get(crop.seed_good).map_or(0.0, |g| g.half_life_days);
        let last_of = |f: &Field| f.soil.record.last().map(|r| r.crop);
        // Seed for its share, from what it holds of the crop beyond what it eats.
        if crop.good != crop.seed_good {
            let want = farm::whole_fields_ha(share, params);
            let want = farm::seed_to_keep(want, crop, half_life, day);
            let to_harvest = farm::days_to_harvest(&crops, self.fields_of(ctx.land, id), day);
            self.put_into_seed(ctx, hh, crop, want, to_harvest);
        }
        let seed = self.households.get(hh).map_or(0.0, |x| {
            let stores = stores_now(x, now, params, goods);
            stores.get(crop.seed_good).copied().unwrap_or(0.0).max(0.0)
        });
        // Ground that has borne it goes back to the grain, and all of it with seed for less than
        // half of the ground it is under: well below what it takes to turn it, so that what was
        // turned a review ago is not turned back for what its seed has lost in store since.
        let under: f64 = self
            .fields_of(ctx.land, id)
            .filter(|f| f.crop == second_ci && last_of(f) != Some(second_ci))
            .fold(0.0, |ha, f| ha + f.area_ha());
        let seedless = seed < 0.5 * under * crop.seed_kg_per_ha;
        let back: Vec<PermanentId> = self
            .fields_of(ctx.land, id)
            .filter(|f| f.crop == second_ci && (seedless || last_of(f) == Some(second_ci)))
            .map(|f| f.id)
            .collect();
        for f in back {
            if let Some(i) = ctx.land.field_at(f) {
                ctx.land.fields[i].turn_to(grain_ci);
            }
        }
        // Its share, and of ground short of its need the same share.
        let worked = self
            .fields_of(ctx.land, id)
            .filter(|f| f.harvests > 0 && crops.feeding(f).is_some())
            .fold(0.0, |ha, f| ha + f.area_ha());
        let grain = crops.grain();
        let grain_kcal = goods.get(grain.good).map_or(0.0, |g| g.kcal_per_kg);
        let fields = self.fields_of(ctx.land, id);
        let expected = farm::expected_yield_kg_ha(fields, grain, params.farm.crop, day);
        let need = farm::need_area_ha(members, params, grain, grain_kcal, expected);
        let most = farm::whole_fields_ha(share * (worked / need.max(1e-9)).min(1.0), params);
        let mut under: f64 = self
            .fields_of(ctx.land, id)
            .filter(|f| f.crop == second_ci)
            .fold(0.0, |ha, f| ha + f.area_ha());
        let seed_for = |ha: f64| SEED_TO_TURN * farm::seed_to_keep(ha, crop, half_life, day);
        if under + 1e-9 >= most || seed + 1e-9 < seed_for(under + params.farm.field_ha()) {
            return;
        }
        for f in self.grain_plan(ctx, hh).into_iter().rev() {
            let Some(i) = ctx.land.field_at(f) else {
                continue;
            };
            let f = &ctx.land.fields[i];
            let with = under + f.area_ha();
            if f.crop != grain_ci
                || last_of(f) != Some(grain_ci)
                || f.lease.is_some()
                || f.left_by.is_some()
                || with > most + 1e-9
                || seed + 1e-9 < seed_for(with)
            {
                continue;
            }
            if ctx.land.fields[i].turn_to(second_ci) {
                under = with;
            }
        }
    }

    /// The fields the household at `hh` would crop with the grain in the season about to open,
    /// what its second crops already bring counted: as its decisions choose them
    /// ([`farm::FarmView::cropping`]), those it would soonest rest last.
    fn grain_plan(&mut self, ctx: &Ctx, hh: Handle<Household>) -> Vec<PermanentId> {
        let (now, params, catalog) = (ctx.now, ctx.params, ctx.catalog);
        let ci = params.farm.crop;
        let Some(crops) = farm::Crops::of(catalog, params) else {
            return Vec::new();
        };
        let Some((id, settlement, home, members)) = self
            .households
            .get(hh)
            .map(|x| (x.id, x.settlement, x.home, x.members.len()))
        else {
            return Vec::new();
        };
        let (key, _) = self.walking_field_of(ctx, (id, settlement, home));
        let walk_s = params.farm.max_walk_minutes * 60.0;
        let walks = self.homes.get(&key).map(|h| &h.reach);
        let (mut beyond_walk, mut near_ha) = (Vec::new(), 0.0);
        for f in self.fields_of(ctx.land, id) {
            let within = walks
                .and_then(|r| r.seconds_to(cell_of(ctx.map, f.rect.centre_m())))
                .is_some_and(|s| f64::from(s) <= walk_s);
            if !within {
                beyond_walk.push(f.id);
            } else if crops.feeding(f).is_some() {
                near_ha += f.area_ha();
            }
        }
        let near_enough = beyond_walk.is_empty() || near_ha >= self.need_ha(ctx, id, members);
        let Some(x) = self.households.get(hh) else {
            return Vec::new();
        };
        let stores = stores_now(x, now, params, &catalog.goods);
        let crop = crops.grain();
        let kcal = catalog.goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
        let need_kg = farm::need_grain_kg(members, params, kcal) - self.instead_kg(ctx, id);
        let view = farm::FarmView {
            crop,
            ci,
            others: self.other_crops(ctx, id, &stores),
            kcal_per_kg: kcal,
            fields: self
                .fields_of(ctx.land, id)
                .filter(|f| f.reserved.is_none())
                .collect(),
            beyond_walk,
            near_enough,
            day: now.day_index(),
            labour_per_day: self.labour_per_day(&x.members, now, params),
            seed_kg: stores.get(crop.seed_good).copied().unwrap_or(0.0).max(0.0),
            room: 1.0,
            need_kg: need_kg.max(0.0),
            plan_yield_share: params.farm.plan_yield_share,
            workable_share: workable_share(ctx.land, ci),
            peak_ratio: peak_ratio(params),
            climatology: None,
            manuring: None,
            carry_kg: params.household.carry_kg,
            carry_load_min: params.farm.carry_load_min,
            // What it crops does not hang on how its harvest comes home.
            by_cart: Vec::new(),
        };
        view.cropping().into_iter().map(|f| f.id).collect()
    }
}
