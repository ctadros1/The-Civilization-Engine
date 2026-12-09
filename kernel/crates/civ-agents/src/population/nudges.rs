//! What the NUDGE revisits' counters read of the world (plan §8 36, twelfth; [`crate::nudges`]):
//! called only while they are switched on, and changing nothing but them.

use std::collections::BTreeMap;

use civ_core::PermanentId;
use civ_core::time::DAYS_PER_YEAR;
use civ_land::{FieldStage, FieldTask};

use super::{
    Ctx, LEAN_FUEL_DAYS, Population, fuel_per_day, market, peak_ratio, reapers, stores_now,
    workable_share,
};
use crate::nudges::{LEISURE, NudgeCounters, is_fuel, sheaf_band, third};
use crate::params::Behavior;
use crate::person::{Target, fuel_kg};

impl Population {
    /// At midnight, before the day turns the fields: each household's hearth, the quarter's
    /// works' fuel, and the window's last day and close (§8 36, twelfth (a), (b), (e)).
    pub(super) fn nudges_midnight(&mut self, ctx: &Ctx) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let day = now.day_index();
        let mut n = std::mem::take(&mut self.nudges);
        n.heat_seen.clear();
        // (a) The hearth at midnight.
        for (_, h) in self.households.iter() {
            if h.settlement.is_none() || h.members.is_empty() {
                continue;
            }
            let held = fuel_kg(&stores_now(h, now, params, goods), goods);
            let burn = fuel_per_day(params, h.members.len(), day);
            n.hearth(h.id, held < LEAN_FUEL_DAYS * burn, held <= 1e-9);
        }
        // (b) A quarter's works' fuel: the last closed, and what each household with open works
        // holds for them now beyond its hearth's keep.
        let date = now.date();
        if date.day == 1 && matches!(date.month, 1 | 4 | 7 | 10) {
            n.close_works_quarter();
            let owners: std::collections::BTreeSet<PermanentId> = self
                .firms
                .iter()
                .filter(|f| f.is_open())
                .map(|f| f.owner)
                .collect();
            for id in owners {
                let Some(h) = self.household(id) else {
                    continue;
                };
                let knows = |t: usize| self.household_knows(&h.members, t);
                let works = self.works_fuel_keep(ctx, h, &knows);
                let target: f64 = works.iter().sum();
                if target <= 0.0 {
                    continue;
                }
                let stores = stores_now(h, now, params, goods);
                let fuel_day = fuel_per_day(params, h.members.len(), day);
                let kept: f64 = works
                    .iter()
                    .enumerate()
                    .map(|(g, &w)| {
                        let hearth = market::hearth_keep(params, goods, g, fuel_day, &knows);
                        let held = stores.get(g).copied().unwrap_or(0.0);
                        (held - hearth).clamp(0.0, w)
                    })
                    .sum();
                n.works_target_kg += target;
                n.works_open.insert(id, (kept, 0.0));
            }
        }
        // (e) The window for preparing and sowing: its last day begun, or just ended.
        if let Some(crop) = ctx.catalog.crops.get(params.farm.crop) {
            let doy = day.rem_euclid(DAYS_PER_YEAR);
            let last = i64::from(crop.sow_until_day);
            if doy == (last + 1).rem_euclid(DAYS_PER_YEAR) && n.last_day == Some(day - 1) {
                self.window_closed(ctx, &mut n);
            }
            if doy == last {
                n.last_day = Some(day);
                n.day_work.clear();
            }
        }
        self.nudges = n;
    }

    /// (e) The window just closed: each settlement's sheaves unthreshed and prepared ground
    /// unsown, and the hours of a peak day its able left unworked on the last day.
    fn window_closed(&self, ctx: &Ctx, n: &mut NudgeCounters) {
        let params = ctx.params;
        let crop = params.farm.crop;
        // Per settlement: sheaves unthreshed, kg; ground prepared and unsown, ha; ground under
        // preparation, ha.
        let mut left: BTreeMap<PermanentId, (f64, f64, f64)> = BTreeMap::new();
        for f in &ctx.land.fields {
            if usize::from(f.crop) != crop {
                continue;
            }
            let Some(s) = self.household(f.household).and_then(|x| x.settlement) else {
                continue;
            };
            let e = left.entry(s).or_default();
            match f.stage {
                FieldStage::Reaped => e.0 += f64::from(f.unthreshed_kg()),
                FieldStage::Prepared => e.1 += f.area_ha(),
                FieldStage::Fallow if f.work_h > 0.0 => e.2 += f.area_ha(),
                _ => {}
            }
        }
        // Per settlement: the able, and the hours of a peak day they left unworked.
        let peak = params.farm.peak_work_hours_per_day;
        let mut able: BTreeMap<PermanentId, (u64, f64)> = BTreeMap::new();
        for (_, p) in self.people.iter() {
            if !reapers::could_earn(ctx.catalog, p.age_years(ctx.now)) {
                continue;
            }
            let Some(s) = self.household(p.household).and_then(|x| x.settlement) else {
                continue;
            };
            let worked = n.day_work.get(&p.id).copied().unwrap_or(0.0) / 60.0;
            let e = able.entry(s).or_default();
            e.0 += 1;
            e.1 += (peak - worked).max(0.0);
        }
        for (s, (kg, ha, part)) in left {
            let (people, idle) = able.get(&s).copied().unwrap_or_default();
            n.windows += 1;
            n.sheaves_kg += kg;
            n.unsown_ha += ha;
            n.part_ha += part;
            n.windows_sheaves += u64::from(kg > 0.0);
            n.windows_unsown += u64::from(ha > 0.0);
            n.able_days += people;
            n.unworked_h += idle;
            if kg > 0.0 || ha > 0.0 {
                n.able_days_left += people;
                n.unworked_h_left += idle;
            }
        }
        n.day_work.clear();
    }

    /// (e) Someone's step of `minutes` under activity behaviour `b` ended: counted as work on the
    /// window's last day unless it is leisure.
    pub(super) fn nudge_step(&mut self, who: PermanentId, b: Behavior, minutes: f64, day: i64) {
        if self.nudges.last_day == Some(day) && !LEISURE.contains(&b) {
            *self.nudges.day_work.entry(who).or_default() += minutes;
        }
    }

    /// (e) A session of hired field work at `task` gave `hours` today.
    pub(super) fn nudge_hired(&mut self, ctx: &Ctx, task: FieldTask, hours: f64) {
        let Some(i) = Self::nudge_third(ctx) else {
            return;
        };
        let n = &mut self.nudges;
        if task == FieldTask::Thresh {
            n.thresh_hired[i] += 1;
            n.thresh_h[i] += hours;
        } else {
            n.sow_hired[i] += 1;
            n.sow_h[i] += hours;
        }
    }

    /// (e) The third of the window for preparing and sowing today falls in ([`THIRDS`]).
    pub(super) fn nudge_third(ctx: &Ctx) -> Option<usize> {
        let crop = ctx.catalog.crops.get(ctx.params.farm.crop)?;
        let day = ctx.now.day_index();
        let left = if crop.can_prepare(day) {
            crate::farm::sowing_days_left(crop, day)
        } else {
            0.0
        };
        let window = f64::from(crop.sow_until_day.saturating_sub(crop.prepare_from_day)) + 1.0;
        Some(third(left, window))
    }

    /// (thirtieth (d)) The band ([`SHEAF_BANDS`]) of household `employer`'s sheaves of the crop
    /// still to thresh, in hours of threshing, against the hours its members give at a peak's
    /// hours over the workable days left of the window, as its threshing offer weighs them
    /// (`thresh_offer`); at least a day, as there.
    pub(super) fn nudge_sheaves_band(&self, ctx: &Ctx, employer: PermanentId) -> usize {
        let params = ctx.params;
        let (Some(crop), Some(x)) = (
            ctx.catalog.crops.get(params.farm.crop),
            self.household(employer),
        ) else {
            return 0;
        };
        let day = ctx.now.day_index();
        let thresh: f64 = ctx
            .land
            .fields
            .iter()
            .filter(|f| f.household == employer && usize::from(f.crop) == params.farm.crop)
            .filter(|f| f.stage == FieldStage::Reaped)
            .map(|f| crop.thresh_h_per_kg * f64::from(f.unthreshed_kg()))
            .sum();
        let left = if crop.can_prepare(day) {
            crate::farm::sowing_days_left(crop, day)
        } else {
            0.0
        };
        let days = (left * workable_share(ctx.land, params.farm.crop)).max(1.0);
        let own = self.labour_per_day(&x.members, ctx.now, params) * peak_ratio(params) * days;
        sheaf_band(thresh, own)
    }

    /// (c) The share of the field area within the gathering block at `target` held by polity
    /// `pi`'s households (the stubble bar's reach, [`Self::own_stubble`]); 0 with no field there.
    pub(super) fn stubble_share(&self, ctx: &Ctx, pi: usize, r: usize, target: Target) -> f64 {
        let Target::Patch(centre) = target else {
            return 0.0;
        };
        let Some(res) = ctx.land_params.resources.get(r) else {
            return 0.0;
        };
        let patches = &ctx.land.patches;
        let cols = patches.cols.max(1);
        let k = res.range_patches;
        let (cx, cy) = (centre % cols, centre / cols);
        let (mut all, mut own) = (0.0, 0.0);
        for f in &ctx.land.fields {
            let (x, y) = f.rect.centre_m();
            let fp = patches.of_point(x, y) as u32;
            let (fx, fy) = (fp % cols, fp / cols);
            if fx.abs_diff(cx) > k || fy.abs_diff(cy) > k {
                continue;
            }
            let a = f.area_ha();
            all += a;
            if self
                .household(f.household)
                .and_then(|x| x.settlement)
                .is_some_and(|s| self.polities[pi].holds(Some(s)))
            {
                own += a;
            }
        }
        if all > 0.0 { own / all } else { 0.0 }
    }

    /// (c) The gleaning resource of activity `def` and the polity of `hh`, where the stubble bar
    /// would weigh it.
    pub(super) fn glean_of(
        &self,
        ctx: &Ctx,
        settlement: Option<PermanentId>,
        def: u16,
    ) -> Option<(usize, usize)> {
        let r = ctx
            .catalog
            .activities
            .get(usize::from(def))
            .filter(|a| a.behavior == Behavior::Gather)
            .and_then(|a| a.resource)
            .filter(|&r| ctx.land_params.resources.get(r).is_some_and(|r| r.reaped))?;
        Some((r, self.polity_of(settlement?)?))
    }

    /// (b) Fuel moved from `from` by sale or barter today.
    pub(super) fn nudge_fuel_out(&mut self, from: PermanentId, day: i64) {
        self.nudges.fuel_out.insert(from, day);
    }

    /// (b) Works of `owner` burned `kg` of fuel.
    pub(super) fn nudge_works_burned(&mut self, owner: PermanentId, kg: f64) {
        if let Some(e) = self.nudges.works_open.get_mut(&owner) {
            e.1 += kg;
        }
    }
}

/// (b) Kilograms of fuel among goods `used`.
pub(super) fn fuel_used(goods: &[crate::params::GoodDef], used: &[(usize, f64)]) -> f64 {
    used.iter()
        .filter(|&&(g, _)| goods.get(g).is_some_and(is_fuel))
        .map(|&(_, kg)| kg)
        .sum()
}
