//! Hired field work at the harvest, slice 1 (§8 17, fourth; research 08-10 §1.3: a household
//! allocates its hands across its own land and wage work by season): a household whose reaping
//! outruns its own hands before the standing crop loses a quarter of itself hires reapers as a
//! workshop hires hands. The offer is read from the field and the household as they are when
//! someone weighs it, so nothing is kept for it: the hours its own people cannot give before the
//! standing loss, less those hired reapers already on their way have taken, and a wage in the
//! crop's grain at the share of what an hour of the harvest's work brings that a workshop pays of
//! what an hour adds (`firm.wage_share`, the same custom), as far as the household holds the grain
//! to pay. Whoever weighs it sets the pay against what the time would do at home, as any wage.

use civ_core::{Handle, PermanentId};
use civ_land::{Field, FieldStage, FieldTask};

use super::{Ctx, Population, peak_ratio, stores_now};
use crate::decide::MIN_TOOL;
use crate::ledger::{Channel, Leg, WageKind};
use crate::make;
use crate::params::{Behavior, interpolate};
use crate::person::{Agreed, Person, Step, Target};

/// Field work a household would hire, reaping, carrying or threshing: the field it is for, where
/// it is done, the hours wanted and the pay for an hour of a capable adult's work, kilograms of
/// the good `good`.
#[derive(Clone, Copy, Debug)]
pub(super) struct ReapOffer {
    /// The work: reaping, carrying the sheaves home (the owner's choice of 2026-11-30), or
    /// threshing (§8 21, twelfth).
    pub task: FieldTask,
    /// The field to reap (the one ripe longest), whose sheaves to carry (the one reaped longest)
    /// or whose sheaves to thresh.
    pub field: PermanentId,
    /// Where it is done, metres: the field's centre to reap or carry from, the household's home
    /// to thresh.
    pub at: (f32, f32),
    /// Hours of a capable adult's reaping wanted.
    pub hours: f64,
    /// Pay for an hour, kilograms.
    pub kg_per_hour: f64,
    /// The good paid: the crop's grain.
    pub good: usize,
}

/// Field work a household would hire now, as the observer is shown it (wire 1.115): what
/// [`Population::field_hire`] reads of the offer someone weighing it would weigh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldHire {
    /// The work: reaping, carrying, threshing, or preparing and sowing (`Sow`).
    pub task: FieldTask,
    /// The field it is for.
    pub field: PermanentId,
    /// Hours of a capable adult's work wanted.
    pub hours: f64,
    /// Pay for an hour, kilograms of `good`.
    pub kg_per_hour: f64,
    /// The good paid: the crop's grain.
    pub good: usize,
}

impl ReapOffer {
    /// The offer as the observer is shown it.
    fn shown(self) -> FieldHire {
        FieldHire {
            task: self.task,
            field: self.field,
            hours: self.hours,
            kg_per_hour: self.kg_per_hour,
            good: self.good,
        }
    }
}

/// The field person `p` is out for hire on, if they are: work for hire (`Behavior::Hire`) on a
/// field ([`Population::hired_set_out`]).
fn hired_on_field(ctx: &Ctx, p: &Person) -> Option<PermanentId> {
    let Target::Field(f) = p.act.target else {
        return None;
    };
    ctx.catalog
        .activities
        .get(usize::from(p.act.def))
        .is_some_and(|a| a.behavior == Behavior::Hire)
        .then_some(f)
}

/// Whether the weather keeps a hand hired for `task` off field `f` today: the rule a household's
/// own field work keeps (ADR-0012 §5; `FarmView::best`), the same predicate at the same point,
/// where the field to work is chosen. Only work that turns the soil waits for the ground
/// ([`FieldTask::turns_soil`]: preparing and sowing); reaping and carrying go on in the weather,
/// and threshing is done at home, as a household's own do (plan §9, 2026-10-05).
fn kept_off(ctx: &Ctx, f: &Field, task: FieldTask) -> bool {
    task.turns_soil() && super::ground_unworkable(ctx, &f.rect).is_some()
}

/// Whether someone `age` years old could earn the harvest wage (§8 17, fourth, slice 2; research
/// 08-22 §1: the bylaws barred from gleaning anyone who could earn a penny a day): of an age to
/// work for hire, as the content's work for hire allows.
pub(super) fn could_earn(catalog: &crate::params::Catalog, age: f64) -> bool {
    catalog
        .activities
        .iter()
        .any(|a| a.behavior == Behavior::Hire && (a.min_age_years..=a.max_age_years).contains(&age))
}

/// How much a household short of hands bids up the harvest wage's share for each day its crop has
/// stood ripe while hours go untaken (§8 21, twelfth; research 08-10 §5.6: an ordinary review
/// moves a wage 1-5 %, every 14-30 days, faster for urgent seasonal tasks): the top of that range,
/// reviewed daily at the harvest. A design prior.
pub const HARVEST_BID_PER_DAY: f64 = 0.05;

impl Population {
    /// The pay household `employer`'s field `fi` offers for an hour of a capable adult's reaping
    /// on day `day`: `firm.wage_share` of the grain the field is expected to give over the hours
    /// of work still needed to bring it in, its sheaves' carrying home by the walk from its
    /// household's home counted ([`Self::field_carry_h_per_kg`]), bid up by [`HARVEST_BID_PER_DAY`] for each day the
    /// crop has stood ripe, a clock on the standing crop, not a count of hours left untaken
    /// (§8 21, twelfth; research 08-10 §5.6: faster
    /// wage review for urgent seasonal tasks, harvest bidding), never past all of what the hour
    /// brings (0 when it is not ripe standing).
    fn reap_wage(&self, ctx: &Ctx, fi: usize, day: i64) -> f64 {
        let f = &ctx.land.fields[fi];
        let Some(crop) = ctx.catalog.crops.get(usize::from(f.crop)) else {
            return 0.0;
        };
        if f.task(crop, day) != Some(FieldTask::Reap) {
            return 0.0;
        }
        let water = match f.stage {
            FieldStage::Sown => ctx.land.climatology.expected_crop_factor(
                usize::from(f.crop),
                f64::from(f.need_mm),
                f64::from(f.got_mm),
            ),
            _ => 1.0,
        };
        let expected = f.expected_kg(crop, day, water);
        let remaining = f.remaining_work_h(crop, day, expected, self.field_carry_h_per_kg(ctx, fi));
        if remaining <= 0.0 {
            return 0.0;
        }
        let stood = (day - f.ripe_day(crop)).max(0) as f64;
        let share = (ctx.params.firm.wage_share * (1.0 + HARVEST_BID_PER_DAY * stood)).min(1.0);
        share * expected / remaining
    }

    /// Hours of a capable adult's work to carry home the sheaves of a kilogram of field `fi`'s
    /// grain, by the walk from the home of the household that works it
    /// ([`Self::carry_h_per_kg`]): what the wages read of the work a field still needs
    /// (2026-12-01). None where it cannot be reached.
    fn field_carry_h_per_kg(&self, ctx: &Ctx, fi: usize) -> f64 {
        let household = ctx.land.fields[fi].household;
        self.hh_index
            .get(&household)
            .and_then(|&hh| self.carry_h_per_kg(ctx, hh, fi))
            .unwrap_or(0.0)
    }

    /// What household `employer` would hire of reaping now, its hours and its pay for an hour:
    /// for tests.
    #[doc(hidden)]
    pub fn reap_offer_for_tests(&self, ctx: &Ctx, employer: PermanentId) -> Option<(f64, f64)> {
        self.reap_offer(ctx, employer)
            .map(|o| (o.hours, o.kg_per_hour))
    }

    /// What household `employer` would hire of field work now, if anything: the offer someone
    /// weighing work for hire would weigh ([`Self::reap_offer`]), read only, for the observer.
    pub fn field_hire(&self, ctx: &Ctx, employer: PermanentId) -> Option<FieldHire> {
        self.reap_offer(ctx, employer).map(ReapOffer::shown)
    }

    /// [`Self::field_hire`] of each of `households` that would hire any, in the order given. The
    /// hands already out for hire are gathered once for them all, when first wanted, as one who
    /// weighs many employers at a moment gathers them (live-scale slice L09a): one by one, each
    /// household read everyone out for hire again.
    pub fn field_hires(
        &self,
        ctx: &Ctx,
        households: &[PermanentId],
    ) -> Vec<(PermanentId, FieldHire)> {
        let hired = std::cell::OnceCell::new();
        let set_out = |ids: &[PermanentId]| {
            Self::hours_on(hired.get_or_init(|| self.hired_set_out(ctx)), ids)
        };
        households
            .iter()
            .filter_map(|&h| {
                let fields = self.field_indices(ctx.land, h);
                let offer = self.reap_offer_with(ctx, h, &fields, &set_out)?;
                Some((h, offer.shown()))
            })
            .collect()
    }

    /// Person `person` works `minutes` for hire on `field`, as a session out for hire ends:
    /// reaping, threshing, preparing or sowing, by what the field needs: for tests.
    #[doc(hidden)]
    pub fn hired_field_work_for_tests(
        &mut self,
        ctx: &mut Ctx,
        person: PermanentId,
        field: PermanentId,
        minutes: u32,
    ) {
        if let Some(&h) = self.index.get(&person) {
            self.hired_reaping(ctx, h, field, minutes, None);
        }
    }

    /// The pay for an hour of field work for hire on `field` as read from it now, by the work it
    /// needs (reaping, carrying, threshing, preparing or sowing): what an offer for it says, and
    /// what a session with no agreement is paid at the work. 0 where none is offered: for tests.
    #[doc(hidden)]
    pub fn hire_rate_for_tests(&self, ctx: &Ctx, field: PermanentId) -> f64 {
        let day = ctx.now.day_index();
        let Some(fi) = ctx.land.field_at(field) else {
            return 0.0;
        };
        let f = &ctx.land.fields[fi];
        let Some(crop) = ctx.catalog.crops.get(usize::from(f.crop)) else {
            return 0.0;
        };
        match f.task(crop, day) {
            Some(FieldTask::Reap) => self.reap_wage(ctx, fi, day),
            Some(FieldTask::Prepare | FieldTask::Sow) => self.sow_wage(ctx, fi, day),
            Some(FieldTask::Carry) => self
                .hh_index
                .get(&f.household)
                .and_then(|&hh| self.carry_h_per_kg(ctx, hh, fi))
                .map_or(0.0, |h_per_kg| Self::carry_wage(ctx, crop, h_per_kg)),
            Some(FieldTask::Thresh) => ctx.params.firm.wage_share / crop.thresh_h_per_kg.max(1e-9),
            _ => 0.0,
        }
    }

    /// What household `employer` would hire of field work now, whether reaping or threshing, its
    /// hours and its pay for an hour: for tests.
    #[doc(hidden)]
    pub fn field_hire_for_tests(
        &self,
        ctx: &Ctx,
        employer: PermanentId,
    ) -> Option<(FieldTask, f64, f64)> {
        self.reap_offer(ctx, employer)
            .map(|o| (o.task, o.hours, o.kg_per_hour))
    }

    /// What household `employer` would hire of reaping now, if anything: its fields ripe standing
    /// need more hours than its members give at a peak's hours before the first of them has lost a
    /// quarter of its crop (the grace of [`crate::farm::FarmView::urgency`]), less the hours of
    /// hired reapers already set out for them, and no more than the grain it holds pays for.
    pub(super) fn reap_offer(&self, ctx: &Ctx, employer: PermanentId) -> Option<ReapOffer> {
        let fields = self.field_indices(ctx.land, employer);
        self.reap_offer_with(ctx, employer, &fields, &|ids| {
            self.hired_hours_set_out(ctx, ids)
        })
    }

    /// [`Self::reap_offer`], reading household `employer`'s fields from `fields` (their indices
    /// among the land's, in the order [`Self::fields_of`] gives them) and the hours hired hands
    /// have set out to give from `set_out` ([`Self::hired_hours_set_out`]): one who weighs many
    /// employers at a moment gathers both once (§8 24, seventh; an exact cut, ADR-0028 §1).
    pub(super) fn reap_offer_with(
        &self,
        ctx: &Ctx,
        employer: PermanentId,
        fields: &[u32],
        set_out: &dyn Fn(&[PermanentId]) -> f64,
    ) -> Option<ReapOffer> {
        self.reaping_offer(ctx, employer, fields, set_out)
            .or_else(|| self.thresh_offer(ctx, employer, fields, set_out))
            .or_else(|| self.sowing_offer(ctx, employer, fields, set_out))
    }

    /// Hired threshing (§8 21, twelfth; research 08-10 §1.3: a household allocates its hands
    /// across its own land and wage work by season; 08-02 §3.2: threshing's hours): a field whose
    /// sheaves wait cannot be prepared or sown until they are threshed, so once the window for
    /// preparing ground is open, a household whose sheaves and the ground it means to sow need
    /// more threshing, preparing and sowing than its members give at a peak's hours over the
    /// workable days left of the window offers the threshing short, less what hired threshers
    /// already set out to give. The wage is
    /// the custom's share (`firm.wage_share`) of the grain an hour threshes, in that grain, paid
    /// from the grain once it is threshed.
    fn thresh_offer(
        &self,
        ctx: &Ctx,
        employer: PermanentId,
        fields: &[u32],
        set_out: &dyn Fn(&[PermanentId]) -> f64,
    ) -> Option<ReapOffer> {
        let (now, params) = (ctx.now, ctx.params);
        let day = now.day_index();
        let x = self.household(employer)?;
        let crop = ctx.catalog.crops.get(params.farm.crop)?;
        if !crop.can_prepare(day) {
            return None;
        }
        let (mut thresh, mut sow, mut begun_ha) = (0.0, 0.0, 0.0);
        let mut first: Option<(PermanentId, usize)> = None;
        let mut ids: Vec<PermanentId> = Vec::new();
        // Ground not begun, to be prepared and sown: (hours a hectare, hectares, hours, id).
        let mut rest: Vec<(f64, f64, f64, PermanentId)> = Vec::new();
        for &fi in fields {
            let fi = fi as usize;
            let f = &ctx.land.fields[fi];
            if usize::from(f.crop) != params.farm.crop {
                continue;
            }
            if f.stage == FieldStage::Reaped && f.unthreshed_kg() > 0.0 {
                thresh += crop.thresh_h_per_kg * f64::from(f.unthreshed_kg());
                // Once threshed it lies fallow, to be prepared and sown.
                let mut fallow = f.clone();
                fallow.stage = FieldStage::Fallow;
                fallow.work_h = 0.0;
                let h = crate::farm::to_sow_h(&fallow, crop);
                rest.push((h / f.area_ha().max(1e-9), f.area_ha(), h, f.id));
                ids.push(f.id);
                // Only sheaves carried home are threshed; carrying is hired as reaping is.
                if f.task(crop, day) == Some(FieldTask::Thresh)
                    && !kept_off(ctx, f, FieldTask::Thresh)
                    && first.is_none_or(|(id, _)| f.id < id)
                {
                    first = Some((f.id, fi));
                }
            } else if matches!(f.stage, FieldStage::Prepared | FieldStage::Sown)
                || (f.stage == FieldStage::Fallow && f.work_h > 0.0)
            {
                begun_ha += f.area_ha();
                sow += crate::farm::to_sow_h(f, crop);
            } else {
                let h = crate::farm::to_sow_h(f, crop);
                rest.push((h / f.area_ha().max(1e-9), f.area_ha(), h, f.id));
            }
        }
        let (field, _) = first?;
        // The sowing its sheaves stand before is the ground it means to sow (research 08-02 §6:
        // the land held is not the land sown): the ground begun, then of the rest, the fewest
        // hours a hectare first, only as far as the seed it will hold sows it, as its own
        // preparing (`farm`) and the sowing offer go: its plan's (`plan_sow_ha`, the seed its
        // threshing sets aside first, `seed_from_grain`) or the seed it holds, if more. Ground it
        // holds and rests is never sown, so it makes no household short of hands (§8 36,
        // thirtieth (d): threshers were hired while the household's own hands could thresh its
        // sheaves many times over).
        let plan = self
            .hh_index
            .get(&employer)
            .and_then(|&hh| self.plan_sow_ha(ctx, hh, params.farm.crop))?;
        let seed = stores_now(x, now, params, &ctx.catalog.goods)
            .get(crop.seed_good)
            .copied()
            .unwrap_or(0.0)
            .max(0.0);
        let sown_ha = crate::farm::sown_ha(
            fields.iter().map(|&fi| &ctx.land.fields[fi as usize]),
            crop,
            params.farm.crop,
        );
        let sows = plan.max(sown_ha + seed / crop.seed_kg_per_ha.max(1e-9));
        let mut room = (sows - begun_ha).max(0.0);
        rest.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.3.cmp(&b.3)));
        for (_, ha, h, _) in rest {
            if room <= 1e-9 {
                break;
            }
            let take = ha.min(room);
            sow += h * take / ha.max(1e-9);
            room -= take;
        }
        let days = (crate::farm::sowing_days_left(crop, day)
            * super::workable_share(ctx.land, params.farm.crop))
        .max(1.0);
        let own = self.labour_per_day(&x.members, now, params) * peak_ratio(params) * days;
        let mut short = (thresh + sow - own).min(thresh);
        if short < 0.5 {
            return None;
        }
        short -= set_out(&ids);
        let kg_per_hour = params.firm.wage_share / crop.thresh_h_per_kg.max(1e-9);
        (short >= 0.5).then_some(ReapOffer {
            task: FieldTask::Thresh,
            field,
            at: x.home,
            hours: short,
            kg_per_hour,
            good: crop.good,
        })
    }

    /// Hired preparing and sowing (§8 21, twelfth, third slice; research 08-10 §1.3; 04-02 §1.3:
    /// field work left over the hours available before the season closes): in the window for
    /// preparing ground, a household whose fields to prepare and sow, with the sheaves it must
    /// thresh first, need more hours than its members give at a peak's hours over the workable
    /// days left of the window offers the preparing and sowing short, less what hired hands
    /// already set out to give, as far as the grain it holds pays for. The wage is the custom's
    /// share of what an hour of the field's work brings (its expected crop over the hours still
    /// needed to bring it in), as reaping's is before it is bid up.
    fn sowing_offer(
        &self,
        ctx: &Ctx,
        employer: PermanentId,
        fields: &[u32],
        set_out: &dyn Fn(&[PermanentId]) -> f64,
    ) -> Option<ReapOffer> {
        let (now, params) = (ctx.now, ctx.params);
        let day = now.day_index();
        let x = self.household(employer)?;
        let crop = ctx.catalog.crops.get(params.farm.crop)?;
        if !crop.can_prepare(day) {
            return None;
        }
        let (mut thresh, mut sow) = (0.0, 0.0);
        let mut first: Option<(PermanentId, usize)> = None;
        let mut ids: Vec<PermanentId> = Vec::new();
        // Ground is prepared only as far as the seed held sows it, the ground prepared or under
        // way first (as the household's own preparing, `farm`): hands hired for more would
        // prepare ground that lapses unsown.
        let seed = stores_now(x, now, params, &ctx.catalog.goods)
            .get(crop.seed_good)
            .copied()
            .unwrap_or(0.0)
            .max(0.0);
        let under_way = |f: &Field| {
            f.stage == FieldStage::Prepared || (f.stage == FieldStage::Fallow && f.work_h > 0.0)
        };
        let mut committed_ha: f64 = fields
            .iter()
            .map(|&fi| &ctx.land.fields[fi as usize])
            .filter(|f| usize::from(f.crop) == params.farm.crop && under_way(f))
            .map(|f| f.area_ha())
            .sum();
        for &fi in fields {
            let fi = fi as usize;
            let f = &ctx.land.fields[fi];
            if usize::from(f.crop) != params.farm.crop {
                continue;
            }
            match f.stage {
                FieldStage::Reaped if f.unthreshed_kg() > 0.0 => {
                    thresh += crop.thresh_h_per_kg * f64::from(f.unthreshed_kg());
                }
                FieldStage::Fallow
                    if !under_way(f)
                        && seed + 1e-9 < (committed_ha + f.area_ha()) * crop.seed_kg_per_ha => {}
                FieldStage::Fallow | FieldStage::Prepared
                    if matches!(f.task(crop, day), Some(FieldTask::Prepare | FieldTask::Sow)) =>
                {
                    if !under_way(f) {
                        committed_ha += f.area_ha();
                    }
                    sow += crate::farm::to_sow_h(f, crop);
                    ids.push(f.id);
                    // Its hours count against the window whatever today's weather; a hand is
                    // offered only ground that can be worked today (ADR-0012 §5).
                    if first.is_none_or(|(id, _)| f.id < id)
                        && f.task(crop, day).is_none_or(|t| !kept_off(ctx, f, t))
                    {
                        first = Some((f.id, fi));
                    }
                }
                _ => {}
            }
        }
        let (field, fi) = first?;
        let days = (crate::farm::sowing_days_left(crop, day)
            * super::workable_share(ctx.land, params.farm.crop))
        .max(1.0);
        let own = self.labour_per_day(&x.members, now, params) * peak_ratio(params) * days;
        let mut short = (sow + thresh - own).min(sow);
        if short < 0.5 {
            return None;
        }
        short -= set_out(&ids);
        // Hours are no more than those short, so none to offer once hired hands cover them: what
        // it could spare, worked out only after (§8 24, seventh: an exact cut, ADR-0028 §1).
        if short < 0.5 {
            return None;
        }
        let kg_per_hour = self.sow_wage(ctx, fi, day);
        if kg_per_hour <= 0.0 {
            return None;
        }
        // It pays only from the grain it can spare: what it holds beyond the food that sees it to
        // its next harvest, as it would offer it for sale (the market's keep; the harvest is
        // months off at the sowing, where reaping's is days).
        let spare = self.spare_of(ctx, x, crop.good);
        let hours = short.min(spare / kg_per_hour);
        (hours >= 0.5).then_some(ReapOffer {
            task: FieldTask::Sow,
            field,
            at: ctx.land.fields[fi].rect.centre_m(),
            hours,
            kg_per_hour,
            good: crop.good,
        })
    }

    /// What household `x` holds of good `g` beyond what it keeps ([`Self::holding_of`]): for food,
    /// beyond what sees it to its next harvest and its margin, as it would spare it for sale.
    fn spare_of(&self, ctx: &Ctx, x: &crate::person::Household, g: usize) -> f64 {
        let stores = stores_now(x, ctx.now, ctx.params, &ctx.catalog.goods);
        let held = stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let keep = self
            .holding_of(ctx, x, &stores)
            .keep
            .get(g)
            .copied()
            .unwrap_or(0.0);
        (held - keep).max(0.0)
    }

    /// The pay field `fi` offers for an hour of a capable adult's preparing or sowing on day
    /// `day`: the custom's share of the grain it is expected to give over the hours still needed
    /// to bring it in, carrying home counted as for reaping (0 when nothing is to be prepared or
    /// sown).
    fn sow_wage(&self, ctx: &Ctx, fi: usize, day: i64) -> f64 {
        let f = &ctx.land.fields[fi];
        let Some(crop) = ctx.catalog.crops.get(usize::from(f.crop)) else {
            return 0.0;
        };
        if !matches!(f.task(crop, day), Some(FieldTask::Prepare | FieldTask::Sow)) {
            return 0.0;
        }
        let expected = f.expected_kg(crop, day, 1.0);
        let remaining = f.remaining_work_h(crop, day, expected, self.field_carry_h_per_kg(ctx, fi));
        if remaining <= 0.0 || expected <= 0.0 {
            return 0.0;
        }
        ctx.params.firm.wage_share * expected / remaining
    }

    /// Hours of hired field work already set out for fields `ids`: what is left of the work steps
    /// of those out for hire on them.
    fn hired_hours_set_out(&self, ctx: &Ctx, ids: &[PermanentId]) -> f64 {
        Self::hours_on(&self.hired_set_out(ctx), ids)
    }

    /// The hours on fields `ids` of `set_out` ([`Self::hired_set_out`]), summed in its order.
    pub(super) fn hours_on(set_out: &[(PermanentId, f64)], ids: &[PermanentId]) -> f64 {
        let mut hours = 0.0;
        for &(f, h) in set_out {
            if ids.contains(&f) {
                hours += h;
            }
        }
        hours
    }

    /// Each hand out for hire on a field, in the order people are kept: the field and the hours
    /// left of their work steps.
    pub(super) fn hired_set_out(&self, ctx: &Ctx) -> Vec<(PermanentId, f64)> {
        let mut out = Vec::new();
        let mut read = |p: &Person| {
            if let Some(f) = hired_on_field(ctx, p) {
                let left: u32 = p
                    .act
                    .steps
                    .iter()
                    .skip(usize::from(p.act.step))
                    .map(|s| match s {
                        Step::Work { minutes } => *minutes,
                        _ => 0,
                    })
                    .sum();
                out.push((f, f64::from(left) / 60.0));
            }
        };
        // Those who may be out for hire, in the order people are kept, else everyone (§8 24,
        // seventh: an exact cut, ADR-0028 §1). One no longer out for hire, or no more, is passed
        // over as a scan of everyone passes them over.
        match &self.hired_hands {
            Some(list) => {
                for &h in list {
                    if let Some(p) = self.people.get(h) {
                        read(p);
                    }
                }
            }
            None => {
                for (_, p) in self.people.iter() {
                    read(p);
                }
            }
        }
        #[cfg(debug_assertions)]
        if self.hired_hands.is_some() {
            let every: Vec<PermanentId> = self
                .people
                .iter()
                .filter_map(|(_, p)| hired_on_field(ctx, p))
                .collect();
            let listed: Vec<PermanentId> = out.iter().map(|&(f, _)| f).collect();
            debug_assert_eq!(
                listed, every,
                "someone out for hire on a field is not listed"
            );
        }
        out
    }

    /// Makes the list of those who may be out for hire on a field ([`Self::hired_hands`]) if it
    /// is missing, by looking at everyone.
    pub(super) fn index_hired(&mut self, ctx: &Ctx) {
        if self.hired_hands.is_some() {
            return;
        }
        let list: Vec<Handle<Person>> = self
            .people
            .iter()
            .filter(|(_, p)| hired_on_field(ctx, p).is_some())
            .map(|(h, _)| h)
            .collect();
        self.hired_hands = Some(list);
    }

    /// Person `h` has taken up hired field work: kept with those who may be out for hire, in
    /// the order people are kept.
    pub(super) fn note_hired(&mut self, h: Handle<Person>) {
        if let Some(list) = self.hired_hands.as_mut() {
            let key = |x: &Handle<Person>| (x.index(), x.generation());
            if let Err(i) = list.binary_search_by_key(&key(&h), key) {
                list.insert(i, h);
            }
        }
    }

    /// The pay for an hour of a capable adult's carrying of a field's sheaves home, `h_per_kg`
    /// hours a kilogram of grain: the custom's share (`firm.wage_share`) of the grain an hour of
    /// carrying and threshing it brings in, as threshing's wage is of an hour's threshing.
    fn carry_wage(ctx: &Ctx, crop: &civ_land::CropParams, h_per_kg: f64) -> f64 {
        ctx.params.firm.wage_share / (h_per_kg + crop.thresh_h_per_kg).max(1e-9)
    }

    /// The reaping household `employer` would hire now ([`Self::reap_offer`]'s reaping), with
    /// the carrying home of the sheaves its reaped fields leave at the field (the owner's choice
    /// of 2026-11-30: hired reapers carry for their employer as they reap for it): each field's
    /// before the first of them begins to spoil ([`Field::sheaves_grace_days`] from reaping).
    /// Once nothing is left to reap, the carrying is offered.
    fn reaping_offer(
        &self,
        ctx: &Ctx,
        employer: PermanentId,
        fields: &[u32],
        set_out: &dyn Fn(&[PermanentId]) -> f64,
    ) -> Option<ReapOffer> {
        let (now, params) = (ctx.now, ctx.params);
        let day = now.day_index();
        let x = self.household(employer)?;
        let mut work = 0.0;
        let mut days = f64::INFINITY;
        // The field ripe longest is reaped first: (ripe day, field id, index).
        let mut first: Option<(i64, PermanentId, usize)> = None;
        // The field reaped longest is carried first: (reaped day, field id, index, hours a
        // kilogram of its grain takes to carry home).
        let mut carry: Option<(i64, PermanentId, usize, f64)> = None;
        let hh = self.hh_index.get(&employer).copied();
        let mut ids: Vec<PermanentId> = Vec::new();
        for &fi in fields {
            let fi = fi as usize;
            let f = &ctx.land.fields[fi];
            let Some(crop) = ctx.catalog.crops.get(usize::from(f.crop)) else {
                continue;
            };
            let task = f.task(crop, day);
            if task == Some(FieldTask::Carry) {
                let Some(h_per_kg) = hh.and_then(|hh| self.carry_h_per_kg(ctx, hh, fi)) else {
                    continue;
                };
                work += f64::from(f.sheaves_kg) * h_per_kg;
                let reaped = f.stage_since.day_index();
                let grace = Field::sheaves_grace_days(crop);
                days = days.min((grace - (day - reaped) as f64).max(1.0));
                ids.push(f.id);
                if !kept_off(ctx, f, FieldTask::Carry)
                    && carry.is_none_or(|(r, id, _, _)| (reaped, f.id) < (r, id))
                {
                    carry = Some((reaped, f.id, fi, h_per_kg));
                }
                continue;
            }
            if task != Some(FieldTask::Reap) {
                continue;
            }
            let grace = 0.25 / crop.standing_loss_per_day.max(1e-6);
            work += (f.stage_work_h(crop) - f64::from(f.work_h)).max(0.0);
            let ripe = f.ripe_day(crop);
            days = days.min((grace - (day - ripe) as f64).max(1.0));
            ids.push(f.id);
            if !kept_off(ctx, f, FieldTask::Reap)
                && first.is_none_or(|(r, id, _)| (ripe, f.id) < (r, id))
            {
                first = Some((ripe, f.id, fi));
            }
        }
        if first.is_none() && carry.is_none() {
            return None;
        }
        let own = self.labour_per_day(&x.members, now, params) * peak_ratio(params) * days;
        let mut short = work - own;
        if short < 0.5 {
            return None;
        }
        // Hours hired reapers have already set out to give its fields.
        short -= set_out(&ids);
        // Hours are no more than those short, so none to offer once hired reapers cover them:
        // the wage and the grain held are read only after (an exact cut, as sowing's).
        if short < 0.5 {
            return None;
        }
        let Some((_, field, fi)) = first else {
            // Nothing left to reap: the sheaves are carried for hire.
            let (_, field, fi, h_per_kg) = carry?;
            let crop = ctx
                .catalog
                .crops
                .get(usize::from(ctx.land.fields[fi].crop))?;
            let kg_per_hour = Self::carry_wage(ctx, crop, h_per_kg);
            let held = stores_now(x, now, params, &ctx.catalog.goods)
                .get(crop.good)
                .copied()
                .unwrap_or(0.0)
                .max(0.0);
            let hours = short.min(held / kg_per_hour.max(1e-9));
            return (hours >= 0.5).then_some(ReapOffer {
                task: FieldTask::Carry,
                field,
                at: ctx.land.fields[fi].rect.centre_m(),
                hours,
                kg_per_hour,
                good: crop.good,
            });
        };
        let kg_per_hour = self.reap_wage(ctx, fi, day);
        let crop = ctx
            .catalog
            .crops
            .get(usize::from(ctx.land.fields[fi].crop))?;
        let good = crop.good;
        let held = stores_now(x, now, params, &ctx.catalog.goods)
            .get(good)
            .copied()
            .unwrap_or(0.0)
            .max(0.0);
        if kg_per_hour <= 0.0 {
            return None;
        }
        let hours = short.min(held / kg_per_hour);
        (hours >= 0.5).then_some(ReapOffer {
            task: FieldTask::Reap,
            field,
            at: ctx.land.fields[fi].rect.centre_m(),
            hours,
            kg_per_hour,
            good,
        })
    }

    /// Person `h` has reaped `minutes` for hire on `field`: the work is done as the field's
    /// household's own would be (its grain goes to that household's store), at the rate of the
    /// best reaping the worker's household holds the tools for, wearing them; and the field's
    /// household pays the worker's household the wage for the hours through the ledger (the
    /// `wage` channel), working no longer than it can pay for. The wage is the one `agreed` when
    /// the session was taken up, in its good, whatever the field offers now (ADR-0006 §5 as
    /// amended, 2026-12-16: the bid and the work done since reach the next session's offer, not
    /// this one), else the field's as it stands. Whatever the field needs by the time the work
    /// is done, carrying, threshing, preparing or sowing, is done on the same terms.
    pub(super) fn hired_reaping(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        field: PermanentId,
        minutes: u32,
        agreed: Option<Agreed>,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let day = now.day_index();
        let Some((who, worker, age)) = self
            .people
            .get(h)
            .map(|p| (p.id, p.household, p.age_years(now)))
        else {
            return;
        };
        let Some(fi) = ctx.land.field_at(field) else {
            return;
        };
        let employer = ctx.land.fields[fi].household;
        if employer == worker {
            return;
        }
        let Some(crop) = ctx.catalog.crops.get(usize::from(ctx.land.fields[fi].crop)) else {
            return;
        };
        // Sheaves at the field are carried home for hire (the owner's choice of 2026-11-30), and
        // those at home threshed there (§8 21, twelfth).
        if ctx.land.fields[fi].stage == FieldStage::Reaped {
            match ctx.land.fields[fi].task(crop, day) {
                Some(FieldTask::Carry) => self.hired_carrying(ctx, h, field, minutes, agreed),
                Some(FieldTask::Thresh) => self.hired_threshing(ctx, h, field, minutes, agreed),
                _ => {}
            }
            return;
        }
        // Ground to prepare or sow is worked for hire (§8 21, twelfth, third slice).
        if let Some(task @ (FieldTask::Prepare | FieldTask::Sow)) =
            ctx.land.fields[fi].task(crop, day)
        {
            self.hired_sowing(ctx, h, field, task, minutes, agreed);
            return;
        }
        let left = (ctx.land.fields[fi].stage_work_h(crop) - f64::from(ctx.land.fields[fi].work_h))
            .max(0.0);
        let read = self.reap_wage(ctx, fi, day);
        let (good, kg_per_hour) = terms(agreed, crop.good, read);
        if kg_per_hour <= 0.0 || left <= 0.0 {
            return;
        }
        // The best reaping the worker's household has the tools for.
        let Some(held) = self
            .household(worker)
            .map(|x| stores_now(x, now, params, &ctx.catalog.goods))
        else {
            return;
        };
        let goods = &ctx.catalog.goods;
        let tool = |t: &usize| {
            make::tools_for(goods, *t, &|g| held.get(g).copied().unwrap_or(0.0)) >= MIN_TOOL
        };
        let Some(def) = ctx
            .catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Farm && a.task == Some(FieldTask::Reap))
            .filter(|a| a.tools.iter().all(tool))
            .max_by(|a, b| a.rate.total_cmp(&b.rate))
            .cloned()
        else {
            return;
        };
        let can = self
            .household(employer)
            .map(|x| stores_now(x, now, params, goods))
            .and_then(|s| s.get(good).copied())
            .unwrap_or(0.0)
            .max(0.0);
        let eff = interpolate(&params.capacity_by_age, age) * def.rate;
        let full = f64::from(minutes) / 60.0 * eff;
        let hours = full.min(left).min(can / kg_per_hour);
        if hours <= 1e-6 {
            return;
        }
        let short = kg_per_hour * (full.min(left) - hours).max(0.0);
        self.field_work(ctx, who, employer, field, FieldTask::Reap, hours);
        // The tools are worn for the time they were used.
        let used = f64::from(minutes) / 60.0 * (hours / full.max(1e-9));
        self.wear_tools(ctx, worker, &def.tools, used);
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let leg = [Leg {
            from: employer,
            to: worker,
            good,
            amount: kg_per_hour * hours,
        }];
        if self.transfer(now, params, goods, &leg, Channel::Wage) {
            // For the record (§8 18, first): it changes nothing.
            self.margins.reapings += 1;
            self.margins.reaped_h += hours;
            self.margins.reaped_paid_kg += kg_per_hour * hours;
            self.note_field_agreed(
                WageKind::Reap,
                agreed,
                (good, crop.good),
                read,
                hours,
                short,
            );
            // The worker saw the wages paid; the field's household saw the work done (ADR-0014
            // §2).
            let (wages, work) = (crate::ties::Act::WagesPaid, crate::ties::Act::WorkSeen);
            self.note_between(ctx, Some(who), worker, employer, wages, work, 0.0);
        }
    }

    /// A session of field work for hire paid `hours` at the rate `agreed` (the fixed-wage
    /// candidate), counted by `kind` for the report beside what the rate `read` at the work in
    /// the crop's grain would have paid (`goods`: the agreed good and the crop's), and the pay
    /// the employer fell `short` of. Nothing for a session with no agreement; it changes nothing.
    fn note_field_agreed(
        &mut self,
        kind: WageKind,
        agreed: Option<Agreed>,
        (good, grain): (usize, usize),
        read: f64,
        hours: f64,
        short: f64,
    ) {
        if let Some(a) = agreed {
            let drifted = good != grain || (read - a.per_hour).abs() > 1e-9 * a.per_hour.max(1.0);
            let paid = (a.per_hour * hours, read * hours);
            self.note_agreed(kind, (hours, paid.0, paid.1), drifted, short);
        }
    }

    /// Person `h` has threshed `minutes` for hire of `field`'s sheaves (§8 21, twelfth): as the
    /// field's household's own would, at the best threshing the worker's household has the tools
    /// for, wearing them; the grain goes into that household's store, which then pays the worker's
    /// household the threshing wage out of it through the ledger (the `wage` channel), no more than
    /// it holds.
    fn hired_threshing(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        field: PermanentId,
        minutes: u32,
        agreed: Option<Agreed>,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let Some((who, worker, age)) = self
            .people
            .get(h)
            .map(|p| (p.id, p.household, p.age_years(now)))
        else {
            return;
        };
        let Some(fi) = ctx.land.field_at(field) else {
            return;
        };
        let employer = ctx.land.fields[fi].household;
        let Some(crop) = ctx.catalog.crops.get(usize::from(ctx.land.fields[fi].crop)) else {
            return;
        };
        let per_kg = crop.thresh_h_per_kg.max(1e-9);
        let read = params.firm.wage_share / per_kg;
        let (good, kg_per_hour) = terms(agreed, crop.good, read);
        let left = per_kg * f64::from(ctx.land.fields[fi].home_kg);
        let Some(held) = self
            .household(worker)
            .map(|x| stores_now(x, now, params, &ctx.catalog.goods))
        else {
            return;
        };
        let goods = &ctx.catalog.goods;
        let tool = |t: &usize| {
            make::tools_for(goods, *t, &|g| held.get(g).copied().unwrap_or(0.0)) >= MIN_TOOL
        };
        let Some(def) = ctx
            .catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Farm && a.task == Some(FieldTask::Thresh))
            .filter(|a| a.tools.iter().all(tool))
            .max_by(|a, b| a.rate.total_cmp(&b.rate))
            .cloned()
        else {
            return;
        };
        let eff = interpolate(&params.capacity_by_age, age) * def.rate;
        let full = f64::from(minutes) / 60.0 * eff;
        let hours = full.min(left);
        if hours <= 1e-6 {
            return;
        }
        self.field_work(ctx, who, employer, field, FieldTask::Thresh, hours);
        let used = f64::from(minutes) / 60.0 * (hours / full.max(1e-9));
        self.wear_tools(ctx, worker, &def.tools, used);
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let can = self
            .household(employer)
            .map(|x| stores_now(x, now, params, goods))
            .and_then(|s| s.get(good).copied())
            .unwrap_or(0.0)
            .max(0.0);
        let pay = (kg_per_hour * hours).min(can);
        if pay <= 1e-9 {
            return;
        }
        let leg = [Leg {
            from: employer,
            to: worker,
            good,
            amount: pay,
        }];
        if self.transfer(now, params, goods, &leg, Channel::Wage) {
            if let Some(a) = agreed {
                let drifted =
                    good != crop.good || (read - a.per_hour).abs() > 1e-9 * a.per_hour.max(1.0);
                let short = (kg_per_hour * hours - pay).max(0.0);
                self.note_agreed(WageKind::Thresh, (hours, pay, read * hours), drifted, short);
            }
            let (wages, work) = (crate::ties::Act::WagesPaid, crate::ties::Act::WorkSeen);
            self.note_between(ctx, Some(who), worker, employer, wages, work, 0.0);
        }
    }

    /// Person `h` has carried `field`'s sheaves home for hire for `minutes` (the owner's choice of
    /// 2026-11-30: hired reapers carry for their employer as they reap for it): to the field's
    /// household's home, by the walk from it, as its own would, at the best carrying the worker's
    /// household has the tools for; paid [`Self::carry_wage`] for the hours the sheaves took,
    /// out of the grain the field's household holds, no more than it holds.
    fn hired_carrying(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        field: PermanentId,
        minutes: u32,
        agreed: Option<Agreed>,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let Some((who, worker, age)) = self
            .people
            .get(h)
            .map(|p| (p.id, p.household, p.age_years(now)))
        else {
            return;
        };
        let Some(fi) = ctx.land.field_at(field) else {
            return;
        };
        let employer = ctx.land.fields[fi].household;
        let Some(crop) = ctx.catalog.crops.get(usize::from(ctx.land.fields[fi].crop)) else {
            return;
        };
        let Some(h_per_kg) = self
            .hh_index
            .get(&employer)
            .and_then(|&hh| self.carry_h_per_kg(ctx, hh, fi))
        else {
            return;
        };
        let read = Self::carry_wage(ctx, crop, h_per_kg);
        let (good, kg_per_hour) = terms(agreed, crop.good, read);
        let left = h_per_kg * f64::from(ctx.land.fields[fi].sheaves_kg);
        let Some(held) = self
            .household(worker)
            .map(|x| stores_now(x, now, params, &ctx.catalog.goods))
        else {
            return;
        };
        let goods = &ctx.catalog.goods;
        let tool = |t: &usize| {
            make::tools_for(goods, *t, &|g| held.get(g).copied().unwrap_or(0.0)) >= MIN_TOOL
        };
        let Some(def) = ctx
            .catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Farm && a.task == Some(FieldTask::Carry))
            .filter(|a| a.tools.iter().all(tool))
            .max_by(|a, b| a.rate.total_cmp(&b.rate))
            .cloned()
        else {
            return;
        };
        let can = self
            .household(employer)
            .map(|x| stores_now(x, now, params, goods))
            .and_then(|s| s.get(good).copied())
            .unwrap_or(0.0)
            .max(0.0);
        let eff = interpolate(&params.capacity_by_age, age) * def.rate;
        let full = f64::from(minutes) / 60.0 * eff;
        let hours = full.min(left).min(can / kg_per_hour.max(1e-9));
        if hours <= 1e-6 {
            return;
        }
        let short = kg_per_hour * (full.min(left) - hours).max(0.0);
        let grain = crop.good;
        self.field_work(ctx, who, employer, field, FieldTask::Carry, hours);
        let used = f64::from(minutes) / 60.0 * (hours / full.max(1e-9));
        self.wear_tools(ctx, worker, &def.tools, used);
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let leg = [Leg {
            from: employer,
            to: worker,
            good,
            amount: kg_per_hour * hours,
        }];
        if self.transfer(now, params, goods, &leg, Channel::Wage) {
            self.note_field_agreed(WageKind::Carry, agreed, (good, grain), read, hours, short);
            let (wages, work) = (crate::ties::Act::WagesPaid, crate::ties::Act::WorkSeen);
            self.note_between(ctx, Some(who), worker, employer, wages, work, 0.0);
        }
    }

    /// Person `h` has prepared or sown (`task`) `field` for hire for `minutes` (§8 21, twelfth,
    /// third slice): as the field's household's own would, its seed from that household's store,
    /// at the best of that work the worker's household has the tools for, wearing them; paid for
    /// the hours the field took, the custom's share of what an hour of it brings, out of the grain
    /// the field's household holds.
    fn hired_sowing(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        field: PermanentId,
        task: FieldTask,
        minutes: u32,
        agreed: Option<Agreed>,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let day = now.day_index();
        let Some((who, worker, age)) = self
            .people
            .get(h)
            .map(|p| (p.id, p.household, p.age_years(now)))
        else {
            return;
        };
        let Some(fi) = ctx.land.field_at(field) else {
            return;
        };
        let employer = ctx.land.fields[fi].household;
        let Some(crop) = ctx.catalog.crops.get(usize::from(ctx.land.fields[fi].crop)) else {
            return;
        };
        let read = self.sow_wage(ctx, fi, day);
        let (good, kg_per_hour) = terms(agreed, crop.good, read);
        let Some(held) = self
            .household(worker)
            .map(|x| stores_now(x, now, params, &ctx.catalog.goods))
        else {
            return;
        };
        let goods = &ctx.catalog.goods;
        let tool = |t: &usize| {
            make::tools_for(goods, *t, &|g| held.get(g).copied().unwrap_or(0.0)) >= MIN_TOOL
        };
        let Some(def) = ctx
            .catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Farm && a.task == Some(task))
            .filter(|a| a.tools.iter().all(tool))
            .max_by(|a, b| a.rate.total_cmp(&b.rate))
            .cloned()
        else {
            return;
        };
        // Paid from what it can spare beyond the food that sees it to its next harvest.
        let can = self
            .household(employer)
            .map_or(0.0, |x| self.spare_of(ctx, x, good));
        if kg_per_hour <= 0.0 {
            return;
        }
        let eff = interpolate(&params.capacity_by_age, age) * def.rate;
        let session = f64::from(minutes) / 60.0 * eff;
        let full = session.min(can / kg_per_hour);
        if full <= 1e-6 {
            return;
        }
        // The hours the field took: its stage's work done, as far as its seed allowed.
        let (stage, before) = {
            let f = &ctx.land.fields[fi];
            (f.stage, f64::from(f.work_h))
        };
        let left = (ctx.land.fields[fi].stage_work_h(crop) - before).max(0.0);
        let short = kg_per_hour * (session.min(left) - full.min(left)).max(0.0);
        let grain = crop.good;
        self.field_work(ctx, who, employer, field, task, full);
        let f = &ctx.land.fields[fi];
        let done = if f.stage != stage {
            left
        } else {
            (f64::from(f.work_h) - before).max(0.0)
        }
        .min(full);
        if done <= 1e-6 {
            return;
        }
        let used = f64::from(minutes) / 60.0 * (done / (f64::from(minutes) / 60.0 * eff).max(1e-9));
        self.wear_tools(ctx, worker, &def.tools, used);
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let leg = [Leg {
            from: employer,
            to: worker,
            good,
            amount: kg_per_hour * done,
        }];
        if self.transfer(now, params, goods, &leg, Channel::Wage) {
            self.note_field_agreed(WageKind::Sow, agreed, (good, grain), read, done, short);
            let (wages, work) = (crate::ties::Act::WagesPaid, crate::ties::Act::WorkSeen);
            self.note_between(ctx, Some(who), worker, employer, wages, work, 0.0);
        }
    }
}

/// The good and the pay for an hour a session of field work for hire is paid at: as `agreed` when
/// it was taken up (ADR-0006 §5 as amended, 2026-12-16), else the crop's `grain` at the rate
/// `read` from the field at the work, the rule before agreements.
fn terms(agreed: Option<Agreed>, grain: usize, read: f64) -> (usize, f64) {
    agreed.map_or((grain, read), |a| (usize::from(a.good), a.per_hour))
}
