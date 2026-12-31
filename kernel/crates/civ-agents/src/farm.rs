//! Farming (plan §7 M1): what a household plans to grow, which of its fields needs which work and
//! what that work is worth, where it marks out new ground, and what field work does to its
//! stores. The research's planning order (08-02 §10): keep the seed, estimate needs, and check
//! each labour window; the area sown is the least of the land, the seed and the labour
//! (08-20 §1.1).

use civ_core::{PermanentId, Rng64};
use civ_land::{CropParams, Field, FieldStage, FieldTask, Land, LandParams, RectCm};
use civ_world::nav::{NavGrid, TravelField};
use civ_world::{WATER_LAND, WorldMap};

use crate::decide::FieldOption;
use crate::history::Reason;
use crate::params::{Catalog, GoodDef, GoodUse, PeopleParams};

/// Purpose tag for choosing new ground (ADR-0003 keyed randomness).
pub const PURPOSE_SITE: u64 = 0x7369_7465_3030_3031; // "site0001"
/// Least distance between a new field and another field, centimetres.
const FIELD_GAP_CM: i32 = 200;
/// Least distance between a new field and a home or the hearth, metres.
const HOME_GAP_M: f32 = 15.0;
/// [`HOME_GAP_M`] in whole centimetres.
const HOME_GAP_CM: i32 = 1_500;
/// Years over which new ground is weighed: clearing and breaking it is paid once, its crops come
/// every year (research 10-01 §2.3: households plan two to five years ahead).
const PLAN_YEARS: f64 = 3.0;
/// Days from a crop ripening until reaping and threshing bring its first grain in (a tuning
/// value).
const HARVEST_IN_DAYS: f64 = 7.0;

/// What fields are read against (slice B20a): every crop the content has, by which a field is
/// read as its own, and the grain the people live by, by which they plan (`farm.crop`).
#[derive(Clone, Copy, Debug)]
pub struct Crops<'a> {
    all: &'a [CropParams],
    goods: &'a [GoodDef],
    grain: usize,
}

impl<'a> Crops<'a> {
    /// The crops `all`, giving `goods`, of which `grain` is the grain: `None` where there is no
    /// such crop.
    pub fn new(all: &'a [CropParams], goods: &'a [GoodDef], grain: usize) -> Option<Crops<'a>> {
        (grain < all.len()).then_some(Crops { all, goods, grain })
    }

    /// The crops of `catalog`, with the grain `params` names.
    pub fn of(catalog: &'a Catalog, params: &PeopleParams) -> Option<Crops<'a>> {
        Crops::new(&catalog.crops, &catalog.goods, params.farm.crop)
    }

    /// The grain the people live by.
    pub fn grain(&self) -> &'a CropParams {
        &self.all[self.grain]
    }

    /// Food energy of what `crop` gives, kcal per kilogram.
    fn kcal_per_kg(&self, crop: &CropParams) -> f64 {
        self.goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg)
    }

    /// Whether people eat what crop `ci` gives: the grain always, and any other whose good is
    /// food. A fibre feeds nobody.
    fn feeds(&self, ci: usize) -> bool {
        ci == self.grain
            || self
                .all
                .get(ci)
                .and_then(|c| self.goods.get(c.good))
                .is_some_and(|g| g.purpose == GoodUse::Food && g.kcal_per_kg > 0.0)
    }

    /// The crop of field `f`, if people eat what it gives.
    pub fn feeding(&self, f: &Field) -> Option<&'a CropParams> {
        let ci = usize::from(f.crop);
        self.all.get(ci).filter(|_| self.feeds(ci))
    }
}

/// A crop as a household grows it: what its fields under that crop are read by (slice B20a).
#[derive(Clone, Copy, Debug)]
pub struct Grown<'a> {
    /// Its index in the content's crops, which fields name it by.
    pub ci: usize,
    /// The crop.
    pub crop: &'a CropParams,
    /// Food energy of what it gives, kcal per kilogram (0 for one nobody eats).
    pub kcal_per_kg: f64,
    /// Its seed in store, kilograms.
    pub seed_kg: f64,
    /// The share of the days of its sowing window the ground can usually be worked.
    pub workable_share: f64,
    /// What a kilogram of dung is known to add to its next harvest ([`Manuring::grain_per_kg`]).
    pub dung_kg_per_kg: f64,
}

/// What a household knows of its farming on one day.
#[derive(Clone, Debug)]
pub struct FarmView<'a> {
    /// The grain it lives by, and by which it plans its ground.
    pub crop: &'a CropParams,
    /// The grain's index in the content's crops.
    pub ci: usize,
    /// The other crops its fields are under, each with its own seed, calendar and worth (slice
    /// B20a); empty for a household that grows the grain alone. Every other field is read as the
    /// grain's.
    pub others: Vec<Grown<'a>>,
    /// Food energy of the crop's grain, kcal per kilogram.
    pub kcal_per_kg: f64,
    /// Its fields.
    pub fields: Vec<&'a Field>,
    /// Those of its fields that lie beyond the farthest walk to a field the content authors
    /// (`farm.max_walk_minutes`), by id (plan §8 37, seventh). They are worked at their walk's
    /// cost, after the ground near home, until near ground replaces them
    /// ([`FarmView::near_enough`]). New ground is weighed against the near ground alone, so a
    /// household whose ground lies beyond the walk marks out ground near home; in the sowing
    /// season, only once the far ground it means to crop is sown.
    pub beyond_walk: Vec<PermanentId>,
    /// Whether the ground it holds within a field's walk is as much as it needs, as the land
    /// review reckons need (its area against [`need_area_ha`] at the yield its fields are
    /// expected to give). Then near ground has replaced the ground beyond the walk, which it
    /// neither plans, prepares nor sows, though a crop already standing there is still brought in
    /// (the owner's decision of 2026-12-17).
    pub near_enough: bool,
    /// The day.
    pub day: i64,
    /// Hours of a capable adult's field work the household can give a day.
    pub labour_per_day: f64,
    /// Seed in store, kilograms.
    pub seed_kg: f64,
    /// How much more grain is worth to it, 0–1.
    pub room: f64,
    /// The grain it means to grow for its needs, kilograms ([`need_grain_kg`]).
    pub need_kg: f64,
    /// The share of what it expects of a field it counts on when it plans (research 10-01 §2.3:
    /// plan on a poor harvest).
    pub plan_yield_share: f64,
    /// The share of the days of the sowing window the ground can usually be worked (ADR-0012
    /// §5): how pressing the work left is, of the days left.
    pub workable_share: f64,
    /// Field work a capable adult gives on a day at a peak, against an ordinary day's: what makes
    /// up the days the weather takes when it plans spring work.
    pub peak_ratio: f64,
    /// What it knows of the weather's years, to judge a growing crop by the water its season so
    /// far has brought (ADR-0012 §4); `None` judges every crop by an average year.
    pub climatology: Option<&'a civ_land::Climatology>,
    /// Its midden and what dung is known to bring; `None` when it has none.
    pub manuring: Option<Manuring<'a>>,
    /// Kilograms of sheaf (grain and straw) a member carries home from a field in a load
    /// (`household.carry_kg`).
    pub carry_kg: f64,
    /// Minutes to load a load of sheaves and set it down at home (`farm.carry_load_min`).
    pub carry_load_min: f64,
    /// Hours the sheaves of a kilogram of grain take to bring home by the cart at its door, by
    /// field, where that is less than carrying them (slice B23a); empty without one.
    pub by_cart: Vec<(PermanentId, f64)>,
}

/// What a household knows of dunging its fields from its midden (M3c slice V).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manuring<'a> {
    /// Kilograms in its midden.
    pub midden_kg: f64,
    /// Grain a kilogram of dung is known to add to the next harvest of ground that gives less
    /// than new ground of its kind, kilograms: the nitrogen in it the year's crop can draw on,
    /// over what the crop takes up for a kilogram of grain. What people know of manuring, not of
    /// any field's soil (ADR-0012 §4).
    pub grain_per_kg: f64,
    /// How the midden is carried.
    pub midden: &'a crate::params::MiddenParams,
}

/// The grain a household of `members` means to grow in a year for its needs, kilograms: the
/// share of a year's food it grows, with what is lost before it is eaten, of grain of `kcal` a
/// kilogram.
pub fn need_grain_kg(members: usize, params: &PeopleParams, kcal: f64) -> f64 {
    let year = members as f64 * params.household.daily_kcal_per_person * 365.0;
    year * params.farm.grain_share / (1.0 - params.farm.loss_share).max(0.05) / kcal.max(1.0)
}

/// The area a household of `members` plans to crop for its needs, hectares: its grain
/// ([`need_grain_kg`]) at a cautious share of the yield it expects, `yield_kg_ha`, less the seed
/// (research 10-01 §2.3: plan on a poor harvest, keep seed apart).
pub fn need_area_ha(
    members: usize,
    params: &PeopleParams,
    crop: &CropParams,
    kcal: f64,
    yield_kg_ha: f64,
) -> f64 {
    need_area_beside_ha(members, params, crop, kcal, yield_kg_ha, 0.0)
}

/// [`need_area_ha`] where other crops are expected to bring as much food as `instead_kg` kilograms
/// of the grain, which it then need not grow (slice B20c).
pub fn need_area_beside_ha(
    members: usize,
    params: &PeopleParams,
    crop: &CropParams,
    kcal: f64,
    yield_kg_ha: f64,
    instead_kg: f64,
) -> f64 {
    let net = yield_kg_ha * params.farm.plan_yield_share - crop.seed_kg_per_ha;
    (need_grain_kg(members, params, kcal) - instead_kg).max(0.0) / net.max(1.0)
}

/// The ground a household of `members` would put under a crop it grows beside its grain, hectares:
/// what grows `share` of the food it plans to grow, of a crop whose good holds `kcal` a kilogram,
/// at a cautious share of the yield the crop gives on average ground, less the seed, as it
/// reckons its grain's ([`need_area_ha`]). 0 for a crop that would not bring back its seed, or
/// that nobody eats (slice B20c). In fields: [`whole_fields_ha`].
pub fn second_share_ha(
    members: usize,
    params: &PeopleParams,
    crop: &CropParams,
    kcal: f64,
    share: f64,
) -> f64 {
    let net = crop.yield_kg_per_ha * params.farm.plan_yield_share - crop.seed_kg_per_ha;
    if net <= 0.0 || kcal <= 0.0 {
        return 0.0;
    }
    // A year's food in kilocalories: the kilograms of a food of one a kilogram.
    share * need_grain_kg(members, params, 1.0) / (kcal * net)
}

/// The whole fields that fit in `ha` hectares, hectares: a field is under one crop, and a crop
/// grown beside the grain takes no more than its share (slice B20c).
pub fn whole_fields_ha(ha: f64, params: &PeopleParams) -> f64 {
    let field = params.farm.field_ha();
    if field <= 0.0 {
        return 0.0;
    }
    (ha / field + 1e-9).floor().max(0.0) * field
}

/// The yield a household expects of its fields of crop `ci` on `day`, kilograms a hectare: what
/// each has given ([`Field::expected_kg_per_ha`]) weighted by its area, or with none under that
/// crop what it gives on average ground (ADR-0012 §4). Fields under another crop say nothing of
/// this one (slice B20a).
pub fn expected_yield_kg_ha<'a>(
    fields: impl Iterator<Item = &'a Field>,
    crop: &CropParams,
    ci: usize,
    day: i64,
) -> f64 {
    let year = civ_land::calendar_year(day);
    let (mut kg, mut ha) = (0.0, 0.0);
    for f in fields.filter(|f| usize::from(f.crop) == ci) {
        kg += f.expected_kg_per_ha(crop, year) * f.area_ha();
        ha += f.area_ha();
    }
    if ha > 0.0 {
        kg / ha
    } else {
        crop.yield_kg_per_ha
    }
}

/// The food an ordinary harvest of `fields` brings, kcal, as their records say on `day`: each
/// crop's that people eat, at the yield its own fields are expected to give
/// ([`expected_yield_kg_ha`]) less its own seed (slice B20a). 0 without such a field.
pub fn expected_harvest_kcal<'a>(
    crops: &Crops,
    fields: impl Iterator<Item = &'a Field> + Clone,
    day: i64,
) -> f64 {
    let mut kcal = 0.0;
    for (ci, crop) in crops.all.iter().enumerate() {
        if !crops.feeds(ci) {
            continue;
        }
        let area: f64 = fields
            .clone()
            .filter(|f| usize::from(f.crop) == ci)
            .map(Field::area_ha)
            .sum();
        if area <= 0.0 {
            continue;
        }
        let per_ha = expected_yield_kg_ha(fields.clone(), crop, ci, day);
        kcal += (per_ha - crop.seed_kg_per_ha).max(0.0) * area * crops.kcal_per_kg(crop);
    }
    kcal
}

/// Seed a household never eats, `(good, kg)`: the seed for the ground it means to crop and has
/// yet to sow before its next harvest (research 08-02, planning behaviour: protect a minimum
/// viable seed reserve first). Its plan is `plan_ha` hectares ([`plan_area_ha`]), `sown_ha` of
/// them sown already. Seed kept beyond it, for ground it holds but rests, can be eaten in a crisis
/// (§2.3; brief `protected-seed`), and so can the seed for ground already sown (the brief's §5):
/// while it can still sow on `day` it keeps the seed for its plan less that ground; once the
/// window has closed on ground it has sown, nothing more is sown before that ground's harvest,
/// which brings the next sowing's seed, and it keeps none. `None` when it plans no ground.
pub fn protected_seed(
    crop: &CropParams,
    plan_ha: f64,
    sown_ha: f64,
    day: i64,
) -> Option<(usize, f64)> {
    if plan_ha <= 0.0 {
        return None;
    }
    let to_sow = if sown_ha > 0.0 && !crop.can_sow(day) {
        0.0
    } else {
        (plan_ha - sown_ha).max(0.0)
    };
    Some((crop.seed_good, to_sow * crop.seed_kg_per_ha))
}

/// The ground of crop `crop` a household has begun this season, hectares: prepared, sown (the
/// share under its crop, for a share kept at the sowing window's close: the rest is no longer
/// begun), or with preparing under way. Its plan is never less (brief `protected-seed`).
pub fn begun_ha<'a>(fields: impl Iterator<Item = &'a Field>, crop: usize) -> f64 {
    fields
        .filter(|f| usize::from(f.crop) == crop)
        .filter(|f| {
            matches!(f.stage, FieldStage::Prepared | FieldStage::Sown)
                || (f.stage == FieldStage::Fallow && f.work_h > 0.0)
        })
        .map(Field::crop_ha)
        .sum()
}

/// The ground of crop `ci` a household has sown this season, hectares: its fields sown (the share
/// under its crop, for a share kept at the sowing window's close), and the
/// share of a prepared field whose sowing is under way that its sowing has done (seed goes into
/// the ground with the work, in proportion: [`Field::work`]), so that seed is in the ground.
pub fn sown_ha<'a>(fields: impl Iterator<Item = &'a Field>, crop: &CropParams, ci: usize) -> f64 {
    fields
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| match f.stage {
            FieldStage::Sown => f.crop_ha(),
            FieldStage::Prepared => {
                let all = f.stage_work_h(crop);
                if all > 0.0 {
                    f.area_ha() * (f64::from(f.work_h) / all).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            }
            FieldStage::Fallow | FieldStage::Reaped => 0.0,
        })
        .sum()
}

/// The area a household plans to sow in the coming season, hectares: what it needs, as far as
/// its labour can prepare and sow in one sowing season, and never less than the ground it has
/// begun this season (`begun_ha`, [`begun_ha`]) (research 08-20 §1.1: the area sown is the least
/// of the land, the seed and the labour; 08-02 §6: the land a household holds is not the land it
/// sows, so ground it holds and rests is not planned; brief `protected-seed`).
/// `plan_share` is the share of the season's days of ordinary work it counts on ([`plan_share`]).
pub fn plan_area_ha(
    need_ha: f64,
    begun_ha: f64,
    labour_per_day: f64,
    plan_share: f64,
    crop: &CropParams,
) -> f64 {
    let season = f64::from(crop.sow_until_day.saturating_sub(crop.prepare_from_day)) + 1.0;
    let per_ha = (crop.prepare_h_per_ha + crop.sow_h_per_ha).max(1e-6);
    need_ha
        .min(labour_per_day * season * plan_share.clamp(0.0, 1.0) / per_ha)
        .max(begun_ha)
}

/// The share of a sowing season's days of ordinary field work a household counts on when it
/// plans: the days the ground can usually be worked (`workable_share`), each worked at a peak's
/// longer hours (`peak_ratio` of an ordinary day's), and never more than every day's ordinary
/// work (ADR-0012 §5; research 04-02 §2.4: 6 hours ordinary, 10 at a peak; 08-02: the area is
/// what can be done within workable windows).
pub fn plan_share(workable_share: f64, peak_ratio: f64) -> f64 {
    (workable_share.clamp(0.0, 1.0) * peak_ratio.max(1.0)).min(1.0)
}

/// Days from `day` until a household's next harvest of food begins to come in: its first sown field
/// ripening, or with none sown the grain's calendar (sown at the start of the next sowing window it
/// can still use, ripe `grow_days` later), and then the days reaping and threshing take to bring
/// the first grain in. Sheaves waiting to be threshed are grain within days. Each field ripens by
/// its own crop, and one under a crop nobody eats brings no food (slice B20a).
pub fn days_to_harvest<'a>(
    crops: &Crops,
    fields: impl Iterator<Item = &'a Field>,
    day: i64,
) -> f64 {
    let mut next: Option<f64> = None;
    for f in fields {
        let Some(crop) = crops.feeding(f) else {
            continue;
        };
        let days = match f.stage {
            FieldStage::Sown => (f.ripe_day(crop) - day).max(0) as f64 + HARVEST_IN_DAYS,
            FieldStage::Reaped => HARVEST_IN_DAYS,
            FieldStage::Fallow | FieldStage::Prepared => continue,
        };
        next = Some(next.map_or(days, |n: f64| n.min(days)));
    }
    next.unwrap_or_else(|| {
        let crop = crops.grain();
        let year = civ_core::time::DAYS_PER_YEAR;
        let doy = day.rem_euclid(year);
        let sow = if doy <= i64::from(crop.sow_until_day) {
            doy.max(i64::from(crop.sow_from_day))
        } else {
            i64::from(crop.sow_from_day) + year
        };
        (sow - doy) as f64 + f64::from(crop.grow_days) + HARVEST_IN_DAYS
    })
}

/// Seed a household keeps on `day` to sow `plan_ha` hectares: the sowing rate, and what the seed
/// loses in store until sowing begins (research 08-01 §1.5, 08-02 §10: seed is set aside by the
/// planned area before anything is eaten). `half_life_days` is the seed good's (0 = keeps).
pub fn seed_to_keep(plan_ha: f64, crop: &CropParams, half_life_days: f64, day: i64) -> f64 {
    let doy = day.rem_euclid(civ_core::time::DAYS_PER_YEAR);
    let wait = (i64::from(crop.sow_from_day) - doy).rem_euclid(civ_core::time::DAYS_PER_YEAR);
    let loss = if half_life_days > 0.0 {
        (wait as f64 / half_life_days).exp2()
    } else {
        1.0
    };
    plan_ha * crop.seed_kg_per_ha * loss
}

/// Days from `day` to the last day of the crop's sowing window, counting both (0 once past).
pub(crate) fn sowing_days_left(crop: &CropParams, day: i64) -> f64 {
    let doy = day.rem_euclid(civ_core::time::DAYS_PER_YEAR);
    (i64::from(crop.sow_until_day) - doy + 1).max(0) as f64
}

/// Days from `day` until the crop's next window for preparing ground opens (0 within it).
pub(crate) fn days_to_window(crop: &CropParams, day: i64) -> f64 {
    if crop.can_prepare(day) {
        return 0.0;
    }
    let doy = day.rem_euclid(civ_core::time::DAYS_PER_YEAR);
    (i64::from(crop.prepare_from_day) - doy).rem_euclid(civ_core::time::DAYS_PER_YEAR) as f64
}

/// Days in the crop's window for preparing and sowing ground.
fn window_days(crop: &CropParams) -> f64 {
    f64::from(crop.sow_until_day.saturating_sub(crop.prepare_from_day)) + 1.0
}

/// Hours a field still needs before it is sown (0 once sown).
pub(crate) fn to_sow_h(f: &Field, crop: &CropParams) -> f64 {
    let left = (f.stage_work_h(crop) - f64::from(f.work_h)).max(0.0);
    match f.stage {
        FieldStage::Fallow => left + crop.sow_h_per_ha * f.area_ha(),
        FieldStage::Prepared => left,
        FieldStage::Sown | FieldStage::Reaped => 0.0,
    }
}

/// Whether the times for preparing and sowing `a` and `b` overlap, so that one household's hands
/// must do both at once.
fn same_season(a: &CropParams, b: &CropParams) -> bool {
    a.prepare_from_day <= b.sow_until_day && b.prepare_from_day <= a.sow_until_day
}

impl<'a> FarmView<'a> {
    /// The crop field `f` is under, as the household grows it (slice B20a).
    fn own(&self, f: &Field) -> Grown<'a> {
        let ci = usize::from(f.crop);
        self.others
            .iter()
            .find(|g| g.ci == ci)
            .copied()
            .unwrap_or_else(|| Grown {
                ci: self.ci,
                crop: self.crop,
                kcal_per_kg: self.kcal_per_kg,
                seed_kg: self.seed_kg,
                workable_share: self.workable_share,
                dung_kg_per_kg: self.manuring.map_or(0.0, |m| m.grain_per_kg),
            })
    }

    /// Whether field `f` is under the grain the household plans its ground by.
    fn is_grain(&self, f: &Field) -> bool {
        self.others.iter().all(|g| g.ci != usize::from(f.crop))
    }

    /// What field `f` is expected to give a hectare beyond its seed, as the household plans it: a
    /// cautious share of what it has given ([`Field::expected_kg_per_ha`]).
    fn net_kg_ha(&self, f: &Field) -> f64 {
        let crop = self.own(f).crop;
        let expected = f.expected_kg_per_ha(crop, civ_land::calendar_year(self.day));
        (expected * self.plan_yield_share - crop.seed_kg_per_ha).max(0.0)
    }

    /// Whether field `f` lies beyond a field's walk ([`FarmView::beyond_walk`]).
    fn far(&self, f: &Field) -> bool {
        self.beyond_walk.contains(&f.id)
    }

    /// Whether field `f` counts in the household's plan: a crop stands on it, which is brought in
    /// wherever it lies; or it lies within a field's walk; or near ground has not yet replaced
    /// the ground beyond it (plan §8 37, seventh; the owner's decision of 2026-12-17). With
    /// `near_only`, ground beyond the walk counts only for its standing crop: what new ground is
    /// weighed against.
    fn in_plan(&self, f: &Field, near_only: bool) -> bool {
        f.stage == FieldStage::Sown || !self.far(f) || !(near_only || self.near_enough)
    }

    /// The fields the household means to crop in the coming season (ADR-0012 §4): those
    /// prepared, sown or begun, then the others, ground within a field's walk before ground
    /// beyond it and best first by the grain each is expected to give for the work it needs
    /// before it is sown, until they are expected to grow what the household needs. The fields
    /// it can spare rest (research 08-02 §6: the land a household holds is not the land it
    /// sows), and ground beyond a field's walk rests once near ground replaces it
    /// ([`FarmView::near_enough`]). Its fields under other crops it means to crop as they are:
    /// they grow none of the grain it needs, so they neither fill that plan nor wait on it
    /// (slice B20a).
    pub fn cropping(&self) -> Vec<&'a Field> {
        self.cropping_beside(0.0)
    }

    /// [`FarmView::cropping`] beside new ground near home expected to grow `new_kg` beyond its
    /// seed, which counts after the ground within a field's walk and before the ground beyond it
    /// not yet begun: the ground it would replace.
    fn cropping_beside(&self, new_kg: f64) -> Vec<&'a Field> {
        let crop = self.crop;
        let mut chosen: Vec<&'a Field> = Vec::new();
        let mut spare: Vec<(bool, f64, &'a Field)> = Vec::new();
        for &f in &self.fields {
            if !self.in_plan(f, false) {
                continue;
            }
            let begun = matches!(f.stage, FieldStage::Prepared | FieldStage::Sown)
                || (f.stage == FieldStage::Fallow && f.work_h > 0.0);
            if begun || !self.is_grain(f) {
                chosen.push(f);
            } else {
                let kg = self.net_kg_ha(f) * f.area_ha();
                spare.push((self.far(f), kg / to_sow_h(f, crop).max(1e-6), f));
            }
        }
        let mut grown: f64 = chosen
            .iter()
            .filter(|f| self.is_grain(f))
            .map(|f| self.net_kg_ha(f) * f.area_ha())
            .sum();
        let mut new_kg = new_kg;
        spare.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(b.1.total_cmp(&a.1))
                .then(a.2.id.cmp(&b.2.id))
        });
        for (far, _, f) in spare {
            if far {
                grown += std::mem::take(&mut new_kg);
            }
            if grown + 1e-9 >= self.need_kg {
                break;
            }
            grown += self.net_kg_ha(f) * f.area_ha();
            chosen.push(f);
        }
        chosen
    }

    /// Whether the household would mark out a new field of `ha` hectares, needing
    /// `clear_h_per_ha` of clearing, today: all its fields within a field's walk cropped would
    /// not grow what it needs, it has the seed for the new ground and every field it would mean
    /// to crop beside it, and it can work them all in time. In the sowing season that is
    /// clearing, breaking and sowing the new ground and the rest before the window closes. Out of
    /// it (ADR-0012 §4: break ground outside the sowing season) it is clearing and breaking the
    /// new ground before the next window opens, and preparing and sowing everything in that
    /// window. Ground beyond a field's walk counts toward what it needs only for a crop standing
    /// on it, so a household whose ground lies beyond the walk wants ground near home; the new
    /// ground, counted at the crop's yield on average ground, takes the place in the plan of
    /// ground beyond the walk not yet begun, which is otherwise still worked (plan §8 37,
    /// seventh; the owner's decision of 2026-12-17). New ground is for the grain: ground under
    /// another crop grows none of what it needs and takes none of the grain's seed, but its work
    /// takes the household's hands when its season is the grain's (slice B20a).
    pub fn wants_new_field(&self, ha: f64, clear_h_per_ha: f64) -> bool {
        let crop = self.crop;
        let all: f64 = self
            .fields
            .iter()
            .filter(|f| self.is_grain(f) && self.in_plan(f, true))
            .map(|f| self.net_kg_ha(f) * f.area_ha())
            .sum();
        if all + 1e-9 >= self.need_kg {
            return false;
        }
        let new_kg = ha * (crop.yield_kg_per_ha * self.plan_yield_share - crop.seed_kg_per_ha);
        let cropping = self.cropping_beside(new_kg.max(0.0));
        let share = plan_share(self.workable_share, self.peak_ratio);
        let with_grain = |f: &Field| self.is_grain(f) || same_season(self.own(f).crop, crop);
        if crop.can_prepare(self.day) {
            let unsown: f64 = cropping
                .iter()
                .filter(|f| {
                    self.is_grain(f) && matches!(f.stage, FieldStage::Fallow | FieldStage::Prepared)
                })
                .map(|f| f.area_ha())
                .sum();
            if self.seed_kg + 1e-9 < (unsown + ha) * crop.seed_kg_per_ha {
                return false;
            }
            let left: f64 = cropping
                .iter()
                .filter(|f| with_grain(f))
                .map(|f| to_sow_h(f, self.own(f).crop))
                .sum();
            let new = ha * (crop.break_h_per_ha + clear_h_per_ha + crop.sow_h_per_ha);
            return left + new <= self.labour_per_day * sowing_days_left(crop, self.day) * share;
        }
        let next: f64 = cropping
            .iter()
            .filter(|f| self.is_grain(f))
            .map(|f| f.area_ha())
            .sum::<f64>()
            + ha;
        if self.seed_kg + 1e-9 < next * crop.seed_kg_per_ha {
            return false;
        }
        let breaking: f64 = cropping
            .iter()
            .filter(|f| !f.broken && with_grain(f))
            .map(|f| (f.stage_work_h(self.own(f).crop) - f64::from(f.work_h)).max(0.0))
            .sum::<f64>()
            + ha * (crop.break_h_per_ha + clear_h_per_ha);
        let beside: f64 = cropping
            .iter()
            .filter(|f| !self.is_grain(f) && with_grain(f))
            .map(|f| {
                let own = self.own(f).crop;
                f.area_ha() * (own.prepare_h_per_ha + own.sow_h_per_ha)
            })
            .sum();
        let spring = next * (crop.prepare_h_per_ha + crop.sow_h_per_ha) + beside;
        breaking <= self.labour_per_day * days_to_window(crop, self.day) * share
            && spring <= self.labour_per_day * window_days(crop) * share
    }

    /// Whether the season for preparing and sowing any crop it grows is open today.
    fn sowing_season(&self) -> bool {
        self.crop.can_prepare(self.day) || self.others.iter().any(|g| g.crop.can_prepare(self.day))
    }

    /// Field work left for `task` over the work the household can still give it before its
    /// season closes (research 04-02 §1.3: remaining person-hours over available hours before
    /// the deadline). Threshing has no deadline. Each field's work is its own crop's, against the
    /// first of their deadlines (slice B20a).
    pub fn urgency(&self, task: FieldTask) -> f64 {
        let day = self.day;
        let (work, days): (f64, f64) = match task {
            // Ground broken out of the season has no deadline yet.
            FieldTask::Prepare | FieldTask::Sow if !self.sowing_season() => (0.0, f64::INFINITY),
            FieldTask::Prepare | FieldTask::Sow => {
                let mut work = 0.0;
                let mut days = f64::INFINITY;
                for f in self.cropping() {
                    let own = self.own(f);
                    if !own.crop.can_prepare(day) || f.task(own.crop, day).is_none() {
                        continue;
                    }
                    let left = to_sow_h(f, own.crop);
                    if left > 0.0 {
                        work += left;
                        // Of the days left of its window, those the ground can usually be worked.
                        days = days.min(
                            sowing_days_left(own.crop, day) * own.workable_share.clamp(0.0, 1.0),
                        );
                    }
                }
                (work, days)
            }
            FieldTask::Tend => {
                let mut work = 0.0;
                let mut days = f64::INFINITY;
                for f in &self.fields {
                    let crop = self.own(f).crop;
                    if f.task(crop, day) == Some(FieldTask::Tend) {
                        let needed = crop.tend_h_per_ha * f.crop_ha();
                        work += (needed - f64::from(f.tended_h)).max(0.0);
                        days = days.min((f.ripe_day(crop) - day).max(1) as f64);
                    }
                }
                (work, days)
            }
            FieldTask::Reap => {
                let mut work = 0.0;
                let mut days = f64::INFINITY;
                for f in &self.fields {
                    let crop = self.own(f).crop;
                    if f.task(crop, day) == Some(FieldTask::Reap) {
                        // Reaping is due before a quarter of the ripe crop is lost standing.
                        let grace = 0.25 / crop.standing_loss_per_day.max(1e-6);
                        work += (f.stage_work_h(crop) - f64::from(f.work_h)).max(0.0);
                        let standing = (day - f.ripe_day(crop)) as f64;
                        days = days.min((grace - standing).max(1.0));
                    }
                }
                (work, days)
            }
            // Carrying's work is walked: [`FarmView::carry_urgency`].
            FieldTask::Thresh | FieldTask::Manure | FieldTask::Carry => (0.0, f64::INFINITY),
        };
        if work <= 0.0 || !days.is_finite() {
            return 0.0;
        }
        work / (self.labour_per_day * days).max(1e-6)
    }

    /// Hours of a capable adult's work to carry home the sheaves of a kilogram of grain from field
    /// `f`, `walk` minutes' walk from home ([`CropParams::carry_h_per_kg`]), or by its cart.
    fn carry_h_per_kg(&self, f: &Field, walk: f64) -> f64 {
        let foot = self
            .own(f)
            .crop
            .carry_h_per_kg(self.carry_kg, walk, self.carry_load_min);
        let cart = self.by_cart.iter().find(|c| c.0 == f.id);
        cart.map_or(foot, |c| c.1.min(foot))
    }

    /// The carrying left over the work the household can still give it before the first field's
    /// sheaves begin to spoil at the field ([`Field::sheaves_grace_days`] from reaping), as
    /// [`FarmView::urgency`] reckons reaping's: each field's sheaves in loads, walked there and
    /// back.
    fn carry_urgency(&self, walk_min: &dyn Fn(&Field) -> Option<f64>) -> f64 {
        let (mut work, mut days) = (0.0, f64::INFINITY);
        for f in &self.fields {
            let crop = self.own(f).crop;
            if f.task(crop, self.day) != Some(FieldTask::Carry) {
                continue;
            }
            let Some(walk) = walk_min(f) else {
                continue;
            };
            work += f64::from(f.sheaves_kg) * self.carry_h_per_kg(f, walk);
            let grace = Field::sheaves_grace_days(crop);
            let lying = (self.day - f.stage_since.day_index()) as f64;
            days = days.min((grace - lying).max(1.0));
        }
        if work <= 0.0 || !days.is_finite() {
            return 0.0;
        }
        work / (self.labour_per_day * days).max(1e-6)
    }

    /// What carrying field `f`'s sheaves home, `walk` minutes' walk away, is worth: the food the
    /// grain brings per hour of carrying and threshing it, and the hours of carrying left.
    fn carry_worth(&self, f: &Field, walk: f64) -> (f64, f64) {
        let own = self.own(f);
        let h_per_kg = self.carry_h_per_kg(f, walk);
        let per_hour = own.kcal_per_kg / (h_per_kg + own.crop.thresh_h_per_kg).max(1e-9);
        (per_hour, f64::from(f.sheaves_kg) * h_per_kg)
    }

    /// What `task` on field `f`, `walk` minutes' walk from home, is worth: the food its expected
    /// harvest brings per hour of the work it still needs, its sheaves' carrying home counted
    /// (2026-12-01), and the hours this task still needs.
    fn worth(&self, f: &Field, task: FieldTask, walk: f64) -> (f64, f64) {
        let own = self.own(f);
        let crop = own.crop;
        let water = match (self.climatology, f.stage) {
            (Some(c), FieldStage::Sown) => c.expected_crop_factor(
                usize::from(f.crop),
                f64::from(f.need_mm),
                f64::from(f.got_mm),
            ),
            _ => 1.0,
        };
        let expected = f.expected_kg(crop, self.day, water);
        let remaining = f.remaining_work_h(crop, self.day, expected, self.carry_h_per_kg(f, walk));
        let per_hour = expected * own.kcal_per_kg / remaining.max(1e-6);
        let left = match task {
            FieldTask::Tend => (crop.tend_h_per_ha * f.crop_ha() - f64::from(f.tended_h)).max(0.0),
            _ => (f.stage_work_h(crop) - f64::from(f.work_h)).max(0.0),
        };
        (per_hour, left)
    }

    /// The best field to dung from the midden today (M3c slice V): among the fields it means to
    /// crop that lie broken or dug for sowing and have given less than new ground of their kind
    /// ([`Field::expected_kg_per_ha`]), the most grain an hour of the work brings, the walk there
    /// and back with each load counted. Dung is carried while it can make up the shortfall, and
    /// once the heap holds an hour's carrying at least.
    fn best_to_manure(
        &self,
        walk_min: &dyn Fn(&Field) -> Option<f64>,
    ) -> Result<FieldOption, Reason> {
        let Some(m) = self.manuring else {
            return Err(Reason::NoFieldWork);
        };
        if m.midden_kg < m.midden.load_kg {
            return Err(Reason::NoFieldWork);
        }
        let year = civ_land::calendar_year(self.day);
        let mut best: Option<FieldOption> = None;
        for f in self.cropping() {
            let ready =
                (f.stage == FieldStage::Fallow && f.broken) || f.stage == FieldStage::Prepared;
            let own = self.own(f);
            let crop = own.crop;
            if !ready || own.dung_kg_per_kg <= 0.0 {
                continue;
            }
            let new_ground = crop.yield_kg_per_ha * f64::from(f.ground);
            let short_kg = (new_ground - f.expected_kg_per_ha(crop, year)).max(0.0) * f.area_ha();
            let usable = m.midden_kg.min(short_kg / own.dung_kg_per_kg);
            let Some(walk) = walk_min(f) else {
                continue;
            };
            let h_per_kg = m.midden.h_per_kg(walk).max(1e-9);
            // A session's work is an hour at least: the heap waits until it holds that much.
            if usable < m.midden.load_kg.max(1.0 / h_per_kg) {
                continue;
            }
            let option = FieldOption {
                field: Some(f.id),
                walk_min: walk,
                at: f.rect.centre_m(),
                kcal_per_hour: own.dung_kg_per_kg * own.kcal_per_kg / h_per_kg,
                hours_left: usable * h_per_kg,
                room: self.room,
                urgency: 0.0,
                at_home: false,
                soon: false,
            };
            if best
                .as_ref()
                .is_none_or(|b| option.kcal_per_hour > b.kcal_per_hour)
            {
                best = Some(option);
            }
        }
        best.ok_or(Reason::NoFieldWork)
    }

    /// The best field for `task` today, among the household's fields and, for preparing, new
    /// ground at `site`: the most food per hour once the walk there and back is counted for a
    /// session of `session_h` hours. `walk_min` gives the walk to a field from home, and
    /// `weather` why the ground at a place cannot be worked today, if it cannot (ADR-0012 §5):
    /// only work that turns the soil waits for it ([`FieldTask::turns_soil`]).
    pub fn best(
        &self,
        task: FieldTask,
        session_h: f64,
        site: Option<&Site>,
        walk_min: &dyn Fn(&Field) -> Option<f64>,
        weather: &dyn Fn(&RectCm) -> Option<Reason>,
    ) -> Result<FieldOption, Reason> {
        let crop = self.crop;
        let mut any = false;
        let mut held_back: Option<Reason> = None;
        let mut best: Option<(f64, FieldOption)> = None;
        if task == FieldTask::Manure {
            return self.best_to_manure(walk_min);
        }
        let urgency = if task == FieldTask::Carry {
            self.carry_urgency(walk_min)
        } else {
            self.urgency(task)
        };
        // Ground is prepared and sown only where the household means to crop; the rest rests.
        let cropping: Vec<PermanentId> = match task {
            FieldTask::Prepare | FieldTask::Sow => self.cropping().iter().map(|f| f.id).collect(),
            _ => Vec::new(),
        };
        // In the window, ground is prepared only as far as the seed held will sow it (research
        // 08-20 §1.1: the area sown is the least of the land, the seed and the labour; seed is
        // not shared, so none comes before sowing). Ground prepared, or under way, takes its seed
        // first; prepared beyond it, the ground would lapse unsown. Each crop's ground asks its own
        // seed (slice B20a).
        let to_sow = |f: &Field| {
            f.stage == FieldStage::Prepared || (f.stage == FieldStage::Fallow && f.work_h > 0.0)
        };
        let committed_ha = |ci: usize| -> f64 {
            self.fields
                .iter()
                .filter(|f| to_sow(f) && self.own(f).ci == ci)
                .map(|f| f.area_ha())
                .sum()
        };
        let grain_committed_ha = committed_ha(self.ci);
        let mut seedless = false;
        // Ground to prepare or sow beyond every walk a decision reads (`walk_min` gives none) is
        // out of reach (plan §8 37, seventh).
        let mut beyond = false;
        let consider = |option: FieldOption, best: &mut Option<(f64, FieldOption)>| {
            let walk_h = if option.at_home {
                0.0
            } else {
                2.0 * option.walk_min / 60.0
            };
            let value = option.kcal_per_hour * session_h / (session_h + walk_h);
            if best.is_none_or(|(v, _)| value > v) {
                *best = Some((value, option));
            }
        };
        for f in &self.fields {
            let own = self.own(f);
            if f.task(own.crop, self.day) != Some(task) {
                continue;
            }
            let sowing = matches!(task, FieldTask::Prepare | FieldTask::Sow);
            if sowing && !cropping.contains(&f.id) {
                continue;
            }
            any = true;
            if task == FieldTask::Sow && own.seed_kg <= 1e-6 {
                seedless = true;
                continue;
            }
            if task == FieldTask::Prepare && own.crop.can_prepare(self.day) {
                let committed = if own.ci == self.ci {
                    grain_committed_ha
                } else {
                    committed_ha(own.ci)
                };
                let others = committed - if to_sow(f) { f.area_ha() } else { 0.0 };
                if own.seed_kg + 1e-9 < (others + f.area_ha()) * own.crop.seed_kg_per_ha {
                    seedless = true;
                    continue;
                }
            }
            let at_home = task == FieldTask::Thresh;
            if task.turns_soil()
                && let Some(why) = weather(&f.rect)
            {
                held_back.get_or_insert(why);
                continue;
            }
            let walk = if at_home { Some(0.0) } else { walk_min(f) };
            let Some(walk) = walk else {
                beyond |= sowing;
                continue;
            };
            // Carrying is walked a load at a time: its hours are the walk's (the owner's choice of
            // 2026-11-30).
            let (per_hour, left) = if task == FieldTask::Carry {
                self.carry_worth(f, walk)
            } else {
                self.worth(f, task, walk)
            };
            consider(
                FieldOption {
                    field: Some(f.id),
                    walk_min: walk,
                    at: f.rect.centre_m(),
                    kcal_per_hour: per_hour,
                    hours_left: left,
                    room: self.room,
                    urgency,
                    at_home,
                    soon: matches!(task, FieldTask::Reap | FieldTask::Carry | FieldTask::Thresh),
                },
                &mut best,
            );
        }
        let site = site.filter(|s| match weather(&s.rect) {
            Some(why) if task == FieldTask::Prepare => {
                held_back.get_or_insert(why);
                false
            }
            _ => true,
        });
        // In the sowing season, while ground beyond a field's walk it means to crop is unsown, no
        // new ground is broken: it sows the ground it holds before breaking ground near home to
        // replace it, which it does out of the season or once that ground is sown (plan §8 37,
        // seventh; the owner's decision of 2026-12-17). New ground is for the grain, so it is the
        // grain's ground that it waits for.
        let far_waiting = || {
            crop.can_prepare(self.day)
                && self.fields.iter().any(|f| {
                    self.is_grain(f)
                        && self.far(f)
                        && cropping.contains(&f.id)
                        && matches!(f.stage, FieldStage::Fallow | FieldStage::Prepared)
                })
        };
        if task == FieldTask::Prepare
            && let Some(site) = site
            && !far_waiting()
            && self.wants_new_field(site.rect.area_ha(), site.clear_h_per_ha)
        {
            any = true;
            let ground = Field {
                id: site.placeholder,
                household: site.placeholder,
                holder: civ_land::Party::Household(site.placeholder),
                lease: None,
                rect: site.rect,
                crop: self.ci as u16,
                stage: FieldStage::Fallow,
                stage_since: civ_core::SimTime::ZERO,
                work_h: 0.0,
                tended_h: 0.0,
                ground: site.ground as f32,
                clear_h_per_ha: site.clear_h_per_ha as f32,
                broken: false,
                sown_day: 0,
                sown_share: 1.0,
                sheaves_kg: 0.0,
                home_kg: 0.0,
                harvests: 0,
                water_mm: 0.0,
                need_mm: 0.0,
                got_mm: 0.0,
                soil: civ_land::FieldSoil::default(),
                last_flood_depth_cm: 0,
                submerged_days: 0,
                reserved: None,
                left_by: None,
            };
            let (per_hour, left) = self.worth(&ground, task, site.walk_min);
            consider(
                FieldOption {
                    field: None,
                    walk_min: site.walk_min,
                    at: site.rect.centre_m(),
                    kcal_per_hour: per_hour,
                    hours_left: left,
                    room: self.room,
                    urgency,
                    at_home: false,
                    soon: false,
                },
                &mut best,
            );
        }
        match best {
            Some((_, option)) => Ok(option),
            None if let Some(why) = held_back => Err(why),
            None if seedless => Err(Reason::NoSeed),
            None if beyond => Err(Reason::Unreachable),
            None if task == FieldTask::Sow && any => Err(Reason::NoSeed),
            None if task == FieldTask::Prepare && self.fields.is_empty() => Err(Reason::NoPlace),
            None => Err(Reason::NoFieldWork),
        }
    }
}

/// New ground a household could mark out as a field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Where.
    pub rect: RectCm,
    /// Walk there from home, minutes.
    pub walk_min: f64,
    /// How good its ground is (the mean richness of its patches).
    pub ground: f64,
    /// Work to clear it before it is first broken, person-hours per hectare (the mean over its
    /// ground).
    pub clear_h_per_ha: f64,
    /// Any id, for the placeholder field the option is valued with.
    pub placeholder: PermanentId,
}

/// What new ground of quality `ground` that needs `clear_h_per_ha` of clearing is worth, a walk
/// of `walk_min` from home: grain over the work it takes across a few years (clearing and
/// breaking once, then the yearly round), less for the walk to a working session.
pub fn site_value(crop: &CropParams, ground: f64, clear_h_per_ha: f64, walk_min: f64) -> f64 {
    let grain = crop.yield_kg_per_ha * ground;
    let yearly = crop.prepare_h_per_ha
        + crop.sow_h_per_ha
        + crop.tend_h_per_ha
        + crop.reap_h_per_ha
        + crop.thresh_h_per_kg * grain;
    let work = crop.break_h_per_ha + clear_h_per_ha - crop.prepare_h_per_ha + PLAN_YEARS * yearly;
    let session_h = 4.0;
    PLAN_YEARS * grain / work.max(1e-6) * session_h / (session_h + 2.0 * walk_min / 60.0)
}

/// Whether new ground could be broken on `cell`: dry, walkable and arable.
fn breakable(
    map: &WorldMap,
    nav: &NavGrid,
    land: &Land,
    land_params: &LandParams,
    cell: usize,
) -> bool {
    let p = land.patches.of_cell(cell, map.width);
    map.water[cell] == WATER_LAND
        && nav.walkable(cell)
        && land
            .patches
            .class
            .get(p)
            .and_then(|&c| land_params.habitats.get(usize::from(c)))
            .is_some_and(|h| h.arable)
}

/// The cells within a field walk of a home (`reach`, its walking times) where new ground could be
/// broken, with those times, in cell order: what [`find_site`] picks from. The ground does not
/// change, so this is worked out once for each home's walking times.
pub fn breakable_in_reach(
    map: &WorldMap,
    nav: &NavGrid,
    land: &Land,
    land_params: &LandParams,
    reach: &TravelField,
    params: &PeopleParams,
) -> Vec<(u32, f32)> {
    let max_s = (params.farm.max_walk_minutes * 60.0) as f32;
    // Cells in reach, in a fixed order (the field's own order is not stable): those within a
    // field's walk read in cell order over the box they lie in, not every cell a longer walk
    // reaches read and then sorted (plan §8 36).
    let mut cells = reach.within_by_cell(max_s);
    cells.retain(|&(c, _)| breakable(map, nav, land, land_params, c as usize));
    cells
}

/// The ground [`find_site`] looks at for a field on one of `cells`: the box around every field it
/// could mark out there, widened by the gap kept between fields. Fields, plots and earthworks
/// outside it cannot change what it finds (M5a slice AL). `None` when there are no cells.
pub fn site_ground(map: &WorldMap, cells: &[(u32, f32)], params: &PeopleParams) -> Option<RectCm> {
    let w = map.width as usize;
    let side_cm = (params.farm.field_m * 100.0).round() as i32;
    let cell_cm = (map.cell_size_m * 100.0).round() as i32;
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(cell, _) in cells {
        let (cx, cy) = ((cell as usize % w) as i32, (cell as usize / w) as i32);
        (x0, x1) = (x0.min(cx), x1.max(cx));
        (y0, y1) = (y0.min(cy), y1.max(cy));
    }
    (x0 <= x1).then(|| {
        let corner = |c: i32| c * cell_cm + cell_cm / 2 - side_cm / 2 - FIELD_GAP_CM;
        RectCm {
            x: corner(x0),
            y: corner(y0),
            w: (x1 - x0) * cell_cm + side_cm + 2 * FIELD_GAP_CM,
            h: (y1 - y0) * cell_cm + side_cm + 2 * FIELD_GAP_CM,
        }
    })
}

/// How far a home at `(hx, hy)` (metres) lies from `rect`, metres, measured on whole centimetres
/// as [`find_site`] measures the gap a field keeps from a home.
pub(crate) fn home_gap(rect: &RectCm, h: (f32, f32)) -> f32 {
    let (dx, dy) = home_offsets_cm(rect, h);
    (dx as f32 / 100.0).hypot(dy as f32 / 100.0)
}

/// How far a home at `(hx, hy)` (metres) lies from `rect` along each axis, whole centimetres
/// ([`home_gap`]).
fn home_offsets_cm(rect: &RectCm, (hx, hy): (f32, f32)) -> (i32, i32) {
    let x = (hx * 100.0) as i32;
    let y = (hy * 100.0) as i32;
    let dx = (rect.x - x).max(x - (rect.x + rect.w)).max(0);
    let dy = (rect.y - y).max(y - (rect.y + rect.h)).max(0);
    (dx, dy)
}

/// Whether a home at `h` can bear on a search for a field on `ground` ([`site_ground`]): only a
/// home nearer than the gap a field keeps from homes to the box round every candidate is checked
/// ([`find_site`]), and that box lies within `ground`, so a home this far or farther from
/// `ground` cannot change what the search finds.
pub(crate) fn home_near_ground(ground: &RectCm, h: (f32, f32)) -> bool {
    // A home farther than the gap along either axis is farther than it all told (the distance is
    // never less than either offset), so its distance is not worked out (an exact cut, ADR-0028
    // §1: every home of a settlement is asked at every search for a field).
    let (dx, dy) = home_offsets_cm(ground, h);
    let near = dx <= HOME_GAP_CM && dy <= HOME_GAP_CM && home_gap(ground, h) < HOME_GAP_M;
    debug_assert_eq!(near, home_gap(ground, h) < HOME_GAP_M);
    near
}

/// Whether `rect` comes within `reach_cm` of a body's centre `at_cm`: onto its outcrop, or
/// into the gap a field keeps from it.
fn on_outcrop(rect: &RectCm, at_cm: (i64, i64), reach_cm: i64) -> bool {
    let (x0, y0) = (i64::from(rect.x), i64::from(rect.y));
    let (x1, y1) = (x0 + i64::from(rect.w), y0 + i64::from(rect.h));
    let dx = (x0 - at_cm.0).max(at_cm.0 - x1).max(0);
    let dy = (y0 - at_cm.1).max(at_cm.1 - y1).max(0);
    (dx as f64).hypot(dy as f64) < reach_cm as f64
}

/// Looks for new ground for a field of side `params.farm.field_m` among `cells`, the breakable
/// cells within the farthest field walk of a home ([`breakable_in_reach`]), clear of other fields,
/// of `homes` and of where a body shows at the surface: samples `params.farm.site_candidates` of
/// them with a draw keyed by `key`, and keeps the one worth most for `crop` ([`site_value`]).
#[allow(clippy::too_many_arguments)]
pub fn find_site(
    map: &WorldMap,
    nav: &NavGrid,
    land: &Land,
    land_params: &LandParams,
    cells: &[(u32, f32)],
    homes: &[(f32, f32)],
    params: &PeopleParams,
    crop: &CropParams,
    key: &[u64],
    placeholder: PermanentId,
) -> Option<Site> {
    let w = map.width as usize;
    let habitat = |cell: usize| {
        let p = land.patches.of_cell(cell, map.width);
        land.patches
            .class
            .get(p)
            .and_then(|&c| land_params.habitats.get(usize::from(c)))
    };
    let ok = |cell: usize| breakable(map, nav, land, land_params, cell);
    if cells.is_empty() {
        return None;
    }
    let side_cm = (params.farm.field_m * 100.0).round() as i32;
    let cell_cm = (map.cell_size_m * 100.0).round() as i32;
    let (map_w_cm, map_h_cm) = (map.width as i32 * cell_cm, map.height as i32 * cell_cm);
    // Every candidate is drawn first, one draw each as ever; then only the fields, plots,
    // earthworks and homes that could lie near one of them are kept to check against. Whatever
    // is near a candidate is near the box around them all, so the checks find what they would
    // against the whole world, at the cost of the neighbourhood (M5a slice AL).
    let mut rng = Rng64::from_key(key);
    let picks: Vec<(RectCm, f32)> = (0..params.farm.site_candidates)
        .filter_map(|_| {
            let (cell, secs) = cells[(rng.next_u64() % cells.len() as u64) as usize];
            let (cx, cy) = ((cell as usize % w) as i32, (cell as usize / w) as i32);
            let rect = RectCm {
                x: cx * cell_cm + cell_cm / 2 - side_cm / 2,
                y: cy * cell_cm + cell_cm / 2 - side_cm / 2,
                w: side_cm,
                h: side_cm,
            };
            let inside = rect.x >= 0
                && rect.y >= 0
                && rect.x + rect.w <= map_w_cm
                && rect.y + rect.h <= map_h_cm;
            inside.then_some((rect, secs))
        })
        .collect();
    let around = picks.iter().map(|&(r, _)| r).reduce(|a, b| {
        let (x, y) = (a.x.min(b.x), a.y.min(b.y));
        RectCm {
            x,
            y,
            w: (a.x + a.w).max(b.x + b.w) - x,
            h: (a.y + a.h).max(b.y + b.h) - y,
        }
    })?;
    let taken: Vec<RectCm> = land
        .fields
        .iter()
        .map(|f| f.rect)
        .chain(land.plots.iter().map(|p| p.rect))
        .chain(
            land.earthworks
                .iter()
                .filter(|e| e.kind != civ_land::earth::EarthKind::Platform)
                .map(|e| e.rect),
        )
        .chain(land.wells.list.iter().map(|w| w.rect))
        // A tip's ground is no field's (ADR-0038's amendment of 2026-11-18).
        .chain(land.tips.list.iter().map(|t| t.rect))
        .filter(|r| r.near(&around, FIELD_GAP_CM))
        .collect();
    // Ground where a body shows at the surface is its outcrop, not soil to break (ADR-0010 §1):
    // a field keeps its gap from it, as from a pit, so the body can still be dug.
    let outcrops: Vec<((i64, i64), i64)> = land
        .deposits
        .iter()
        .filter(|d| d.body.exposed)
        .map(|d| {
            (
                d.body.at_cm,
                i64::from(d.body.radius_cm) + i64::from(FIELD_GAP_CM),
            )
        })
        .filter(|&(at, r)| on_outcrop(&around, at, r))
        .collect();
    let near_homes: Vec<(f32, f32)> = homes
        .iter()
        .copied()
        .filter(|&h| home_gap(&around, h) < HOME_GAP_M)
        .collect();
    let mut best: Option<(f64, Site)> = None;
    for (rect, secs) in picks {
        if taken.iter().any(|r| r.near(&rect, FIELD_GAP_CM)) {
            continue;
        }
        if !near_homes.iter().all(|&h| home_gap(&rect, h) >= HOME_GAP_M) {
            continue;
        }
        if outcrops.iter().any(|&(at, r)| on_outcrop(&rect, at, r)) {
            continue;
        }
        // Every cell under it must be arable dry ground; its ground is their patches' richness.
        let (x0, y0) = (rect.x / cell_cm, rect.y / cell_cm);
        let (x1, y1) = (
            (rect.x + rect.w - 1) / cell_cm,
            (rect.y + rect.h - 1) / cell_cm,
        );
        let mut sum = 0.0;
        let mut clear = 0.0;
        let mut n = 0usize;
        let mut fits = true;
        'cells: for y in y0..=y1 {
            for x in x0..=x1 {
                let c = y as usize * w + x as usize;
                if !ok(c) {
                    fits = false;
                    break 'cells;
                }
                let p = land.patches.of_cell(c, map.width);
                sum += f64::from(land.patches.richness.get(p).copied().unwrap_or(1.0));
                clear += habitat(c).map_or(0.0, |h| h.clear_h_per_ha);
                n += 1;
            }
        }
        if !fits || n == 0 {
            continue;
        }
        let (ground, clear_h_per_ha) = (sum / n as f64, clear / n as f64);
        let walk_min = f64::from(secs) / 60.0;
        let value = site_value(crop, ground, clear_h_per_ha, walk_min);
        if best.is_none_or(|(v, _)| value > v) {
            best = Some((
                value,
                Site {
                    rect,
                    walk_min,
                    ground,
                    clear_h_per_ha,
                    placeholder,
                },
            ));
        }
    }
    best.map(|(_, s)| s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_core::SimTime;

    fn crop() -> CropParams {
        CropParams {
            id: "core:crop/emmer".into(),
            name: "Emmer".into(),
            good: 0,
            seed_good: 1,
            seed_kg_per_ha: 90.0,
            yield_kg_per_ha: 800.0,
            prepare_from_day: 59,
            sow_from_day: 80,
            sow_until_day: 125,
            late_sowing_loss_per_day: 0.005,
            grow_days: 120,
            standing_loss_per_day: 0.02,
            left_share: 0.0,
            untended_loss: 0.4,
            break_h_per_ha: 1000.0,
            prepare_h_per_ha: 600.0,
            sow_h_per_ha: 120.0,
            tend_h_per_ha: 200.0,
            reap_h_per_ha: 280.0,
            thresh_h_per_kg: 0.1,
            straw: None,
            kc: [0.4, 1.15, 0.4],
            kc_days: [30, 30, 40, 20],
            ky: 1.15,
            grain_n: 0.020,
            straw_n: 0.006,
            crop_n: 0.035,
            fixed_n: 0.0,
        }
    }

    fn field(id: u64, stage: FieldStage) -> Field {
        Field {
            id: PermanentId::from_raw(id).expect("non-zero"),
            household: PermanentId::from_raw(1).expect("non-zero"),
            holder: civ_land::Party::Household(PermanentId::from_raw(1).expect("non-zero")),
            lease: None,
            rect: RectCm {
                x: 0,
                y: 0,
                w: 5000,
                h: 5000,
            },
            crop: 0,
            stage,
            stage_since: SimTime::ZERO,
            work_h: 0.0,
            tended_h: 0.0,
            ground: 1.0,
            clear_h_per_ha: 0.0,
            broken: true,
            sown_day: 0,
            sown_share: 1.0,
            sheaves_kg: 0.0,
            home_kg: 0.0,
            harvests: 1,
            water_mm: 0.0,
            need_mm: 0.0,
            got_mm: 0.0,
            soil: civ_land::FieldSoil::default(),
            last_flood_depth_cm: 0,
            submerged_days: 0,
            reserved: None,
            left_by: None,
        }
    }

    fn view<'a>(crop: &'a CropParams, fields: Vec<&'a Field>, day: i64) -> FarmView<'a> {
        FarmView {
            crop,
            ci: 0,
            others: Vec::new(),
            kcal_per_kg: 3340.0,
            fields,
            beyond_walk: Vec::new(),
            near_enough: true,
            day,
            labour_per_day: 20.0,
            seed_kg: 100.0,
            room: 1.0,
            // A hectare's worth at full share: 800 kg less 90 of seed.
            need_kg: 710.0,
            plan_yield_share: 1.0,
            workable_share: 1.0,
            peak_ratio: 1.0,
            climatology: None,
            manuring: None,
            carry_kg: 20.0,
            carry_load_min: 2.0,
            by_cart: Vec::new(),
        }
    }

    #[test]
    fn more_land_is_marked_out_only_with_need_seed_and_time_for_it() {
        let c = crop();
        let f = field(2, FieldStage::Fallow);
        // 0.25 ha held, 1 ha needed, 100 kg of seed: enough for 0.25 + 0.25 ha.
        let v = view(&c, vec![&f], 60);
        assert!(v.wants_new_field(0.25, 0.0));
        assert!(!v.wants_new_field(1.0, 0.0), "not enough seed for 1.25 ha");
        let mut late = v.clone();
        late.day = 120;
        assert!(
            !late.wants_new_field(0.25, 0.0),
            "no time left to break new ground"
        );
        // 0.25 ha of woodland on day 100: 180 h on the field held, 530 h to clear, break and
        // sow; 26 days at 20 h.
        let mut wood = v.clone();
        wood.day = 100;
        assert!(wood.wants_new_field(0.25, 0.0));
        assert!(
            !wood.wants_new_field(0.25, 1000.0),
            "no time left to clear woodland"
        );
        let mut fed = v.clone();
        fed.need_kg = 0.25 * 710.0;
        assert!(!fed.wants_new_field(0.25, 0.0), "enough land already");
        // Out of the season it breaks new ground for the next (ADR-0012 §4) with the seed for
        // it in store, if it can break it before the window opens...
        let mut autumn = v.clone();
        autumn.day = 260;
        assert!(autumn.wants_new_field(0.25, 0.0));
        let mut spent = autumn.clone();
        spent.seed_kg = 30.0;
        assert!(!spent.wants_new_field(0.25, 0.0), "no seed for it");
        // ...nine days before the window, 180 h of work against the 250 breaking needs...
        let mut eve = autumn.clone();
        eve.day = 50;
        assert!(!eve.wants_new_field(0.25, 0.0), "no time to break it first");
        // ...and prepare and sow it all in the window: 720 h a hectare against 1,340 h.
        let mut far = autumn.clone();
        far.need_kg = 5.0 * 710.0;
        far.seed_kg = 1000.0;
        assert!(far.wants_new_field(1.0, 0.0));
        assert!(
            !far.wants_new_field(2.0, 0.0),
            "too much to sow in one window"
        );
    }

    fn harvest(year: i32, kg_per_ha: f32) -> civ_land::HarvestRecord {
        harvest_of(0, year, kg_per_ha)
    }

    /// A harvest of crop `ci`.
    fn harvest_of(ci: u16, year: i32, kg_per_ha: f32) -> civ_land::HarvestRecord {
        civ_land::HarvestRecord {
            year,
            kg_per_ha,
            limit: civ_land::Limit::Season,
            sown_share: 1.0,
            crop: ci,
        }
    }

    fn midden() -> crate::params::MiddenParams {
        crate::params::MiddenParams {
            kg_per_person_day: 0.5,
            n_kg_per_person_year: 1.0,
            half_life_days: 365.0,
            load_kg: 25.0,
            spread_h_per_t: 2.0,
            sort_kg_h: 100.0,
        }
    }

    #[test]
    fn a_midden_grows_with_its_household_and_wastes() {
        let m = midden();
        // A person's year adds 182.5 kg, less what wastes on the heap meanwhile.
        let year = m.after(0.0, 1, 365.0);
        assert!(year > 0.6 * 182.5 && year < 182.5, "{year}");
        // A steady household's heap settles where what it adds matches what wastes.
        let steady = m.after(0.0, 4, 36_500.0);
        assert!((steady - 4.0 * 0.5 * 365.0 / std::f64::consts::LN_2).abs() < 1e-6);
        // However the time is split.
        let split = m.after(m.after(100.0, 3, 40.0), 3, 60.0);
        assert!((split - m.after(100.0, 3, 100.0)).abs() < 1e-9);
        // A kilogram of nitrogen in each person's 182.5 kg a year.
        assert!((m.n_per_kg() - 1.0 / 182.5).abs() < 1e-12);
        // 2 h a tonne to dig out and spread, and 40 loads, each 6 minutes there and 6 back.
        assert!((m.h_per_kg(6.0) - (2.0 + 40.0 * 2.0 * 0.1) / 1000.0).abs() < 1e-12);
    }

    #[test]
    fn a_household_dungs_the_nearest_field_that_has_given_less_than_new_ground() {
        let c = crop();
        let m = midden();
        // Two fields that gave 500 kg/ha against new ground's 800, one near and one far, and one
        // that gave what new ground does.
        let mut near = field(2, FieldStage::Fallow);
        near.soil.record = vec![harvest(1, 500.0)];
        let mut far = field(3, FieldStage::Fallow);
        far.soil.record = vec![harvest(1, 500.0)];
        let mut good = field(4, FieldStage::Fallow);
        good.soil.record = vec![harvest(1, 800.0)];
        let mut v = view(&c, vec![&near, &far, &good], 300);
        v.need_kg = 10_000.0;
        v.manuring = Some(Manuring {
            midden_kg: 500.0,
            grain_per_kg: 0.01,
            midden: &m,
        });
        let walk = |f: &Field| Some(if f.id.get() == 3 { 20.0 } else { 3.0 });
        let none = |_: &RectCm| None;
        let dung = v
            .best(FieldTask::Manure, 4.0, None, &walk, &none)
            .expect("a field to dung");
        assert_eq!(dung.field, Some(near.id));
        // It may make up 300 kg/ha over 0.25 ha, 75 kg of grain: 7,500 kg of dung, more than
        // the 500 kg in the heap, all of which goes.
        assert!((dung.hours_left - 500.0 * m.h_per_kg(3.0)).abs() < 1e-9);
        assert_eq!(dung.urgency, 0.0, "nothing presses on it");
        // Not with less than a load in the heap...
        let mut empty = v.clone();
        empty.manuring = Some(Manuring {
            midden_kg: 10.0,
            grain_per_kg: 0.01,
            midden: &m,
        });
        assert!(
            empty
                .best(FieldTask::Manure, 4.0, None, &walk, &none)
                .is_err()
        );
        // ...nor on ground that gives what new ground does, nor on ground under a crop.
        let mut sown = near.clone();
        sown.stage = FieldStage::Sown;
        v.fields = vec![&good, &sown];
        assert!(v.best(FieldTask::Manure, 4.0, None, &walk, &none).is_err());
    }

    #[test]
    fn a_household_crops_its_best_fields_for_its_need_and_rests_the_rest() {
        let c = crop();
        let mut good = field(2, FieldStage::Fallow);
        good.soil.record = vec![harvest(1, 800.0)];
        let mut worn = field(3, FieldStage::Fallow);
        worn.soil.record = vec![harvest(1, 300.0)];
        // No record: what the crop gives on its ground, 800 kg/ha.
        let fresh = field(4, FieldStage::Fallow);
        // 300 kg to grow: two of the three fields' worth (177.5 kg each at full share).
        let mut v = view(&c, vec![&good, &worn, &fresh], 300);
        v.need_kg = 300.0;
        let ids = |v: &FarmView| -> Vec<u64> { v.cropping().iter().map(|f| f.id.get()).collect() };
        assert_eq!(ids(&v), vec![2, 4], "the worn field rests");
        // A field already begun is kept, whatever it gave.
        let mut begun = worn.clone();
        begun.stage = FieldStage::Prepared;
        v.fields = vec![&good, &begun, &fresh];
        assert_eq!(ids(&v), vec![3, 2, 4]);
        // In the window, with the good fields prepared, the worn one is not dug: it rests.
        let (mut a, mut b) = (good.clone(), fresh.clone());
        a.stage = FieldStage::Prepared;
        b.stage = FieldStage::Prepared;
        let mut spring = view(&c, vec![&a, &worn, &b], 70);
        spring.need_kg = 300.0;
        assert_eq!(spring.urgency(FieldTask::Prepare), 0.0);
        let dig = spring.best(FieldTask::Prepare, 4.0, None, &|_| Some(5.0), &|_| None);
        assert_eq!(dig.err(), Some(Reason::NoFieldWork));
        // Short of grain, it digs the worn field too.
        spring.need_kg = 400.0;
        let dig = spring.best(FieldTask::Prepare, 4.0, None, &|_| Some(5.0), &|_| None);
        assert_eq!(dig.expect("the worn field").field, Some(worn.id));
        // Out of the season nothing presses.
        assert_eq!(v.urgency(FieldTask::Prepare), 0.0);
    }

    /// Ground beyond a field's walk (plan §8 37, seventh; the owner's decision of 2026-12-17):
    /// while the ground near home is short of the household's need it is cropped and worked at
    /// its walk's cost, after the near ground, and ground near home is wanted; once the near
    /// ground is enough it rests. Ground beyond every walk a decision reads is out of reach, and
    /// a crop standing beyond the walk is still counted and reaped.
    #[test]
    fn ground_beyond_a_field_s_walk_is_worked_until_near_ground_replaces_it() {
        let c = crop();
        let far = field(2, FieldStage::Fallow);
        let near = field(3, FieldStage::Fallow);
        let ids = |fs: Vec<&Field>| fs.iter().map(|f| f.id).collect::<Vec<_>>();
        let walk = |f: &Field| Some(if f.id == far.id { 90.0 } else { 10.0 });
        let prepare = |v: &FarmView| v.best(FieldTask::Prepare, 4.0, None, &walk, &|_| None);
        // Only far ground, which would grow all it needs.
        let mut v = view(&c, vec![&far], 60);
        v.need_kg = 0.25 * 710.0;
        assert!(
            !v.wants_new_field(0.25, 0.0),
            "enough land, wherever it lies"
        );
        v.beyond_walk = vec![far.id];
        v.near_enough = false;
        assert_eq!(ids(v.cropping()), vec![far.id], "cropped until replaced");
        assert!(v.wants_new_field(0.25, 0.0), "it wants ground near home");
        let dug = prepare(&v).expect("dug");
        assert_eq!(
            (dug.field, dug.walk_min),
            (Some(far.id), 90.0),
            "at its walk"
        );
        // Near ground too, short of the need: the near ground first, the far making up the rest.
        let mut both = view(&c, vec![&far, &near], 60);
        both.beyond_walk = vec![far.id];
        both.near_enough = false;
        both.need_kg = 0.25 * 710.0;
        assert_eq!(ids(both.cropping()), vec![near.id], "the near ground first");
        both.need_kg = 0.5 * 710.0;
        assert_eq!(ids(both.cropping()), vec![near.id, far.id]);
        assert!(
            both.wants_new_field(0.25, 0.0),
            "near ground short: more wanted"
        );
        assert_eq!(prepare(&both).expect("dug").field, Some(near.id));
        // Near ground enough: the far ground is replaced and rests.
        both.near_enough = true;
        assert_eq!(ids(both.cropping()), vec![near.id], "replaced, it rests");
        let mut sown = near.clone();
        sown.stage = FieldStage::Sown;
        sown.sown_day = 60;
        let mut done = view(&c, vec![&far, &sown], 60);
        (done.beyond_walk, done.near_enough) = (vec![far.id], true);
        assert_eq!(prepare(&done).err(), Some(Reason::NoFieldWork), "none dug");
        done.near_enough = false;
        assert_eq!(prepare(&done).expect("dug").field, Some(far.id));
        // New ground near home waits while far ground it means to crop waits to be prepared or
        // sown, and is broken once it does not.
        let site = Site {
            rect: near.rect,
            walk_min: 5.0,
            ground: 1.0,
            clear_h_per_ha: 0.0,
            placeholder: PermanentId::from_raw(99).expect("non-zero"),
        };
        let by_site = |v: &FarmView| v.best(FieldTask::Prepare, 4.0, Some(&site), &walk, &|_| None);
        assert!(v.wants_new_field(0.25, 0.0));
        assert_eq!(
            by_site(&v).expect("dug").field,
            Some(far.id),
            "far ground first"
        );
        let mut dug = far.clone();
        dug.stage = FieldStage::Prepared;
        let mut sowing = view(&c, vec![&dug], 90);
        (sowing.beyond_walk, sowing.near_enough) = (vec![far.id], false);
        sowing.need_kg = 0.5 * 710.0;
        assert!(sowing.wants_new_field(0.25, 0.0));
        assert!(
            by_site(&sowing).is_err(),
            "no new ground before the far ground is sown"
        );
        let mut far_sown = far.clone();
        far_sown.stage = FieldStage::Sown;
        far_sown.sown_day = 90;
        let mut after = view(&c, vec![&far_sown], 90);
        (after.beyond_walk, after.near_enough, after.need_kg) = (vec![far.id], false, 0.5 * 710.0);
        assert_eq!(
            by_site(&after).expect("broken").field,
            None,
            "then new ground"
        );
        // Beyond every walk a decision reads (`walk_min` gives none), ground is not sown.
        let mut dug = far.clone();
        dug.stage = FieldStage::Prepared;
        let late = view(&c, vec![&dug], 90);
        let sow = late.best(FieldTask::Sow, 4.0, None, &|_| None, &|_| None);
        assert_eq!(sow.err(), Some(Reason::Unreachable));
        // A crop standing beyond the walk is still counted and reaped.
        let mut ripe = far.clone();
        ripe.stage = FieldStage::Sown;
        ripe.sown_day = 80;
        let mut summer = view(&c, vec![&ripe], 200);
        (summer.beyond_walk, summer.near_enough) = (vec![ripe.id], true);
        assert_eq!(summer.cropping().len(), 1, "its crop stands");
        let reap = summer.best(FieldTask::Reap, 4.0, None, &|_| Some(90.0), &|_| None);
        assert_eq!(reap.expect("reaped").field, Some(ripe.id));
    }

    #[test]
    fn the_seed_for_the_ground_planned_is_protected_and_not_for_ground_rested() {
        let c = crop();
        // Half a hectare planned at 90 kg/ha.
        let (good, kg) = protected_seed(&c, 0.5, 0.0, 70).expect("plans ground");
        assert_eq!(good, 1);
        assert!((kg - 45.0).abs() < 1e-9);
        assert_eq!(protected_seed(&c, 0.0, 0.0, 70), None);
        // Ground begun counts; ground resting does not, however much is held.
        let rest = field(2, FieldStage::Fallow);
        let sown = field(3, FieldStage::Sown);
        let mut digging = field(4, FieldStage::Fallow);
        digging.work_h = 1.0;
        let ha = begun_ha([&rest, &sown, &digging].into_iter(), 0);
        assert!((ha - 0.5).abs() < 1e-9, "the sown and the dug: {ha}");
    }

    /// Ground sown is the fields sown and the share of a field's sowing done, its seed in the
    /// ground (brief `seed-for-sowing` §3 A: the window's seed is for the ground still to sow).
    #[test]
    fn ground_sown_counts_the_part_of_a_field_whose_sowing_is_under_way() {
        let c = crop();
        let sown = field(2, FieldStage::Sown);
        let mut sowing = field(3, FieldStage::Prepared);
        // A quarter hectare: a fifth of its sowing done.
        sowing.work_h = (0.2 * c.sow_h_per_ha * sowing.area_ha()) as f32;
        let prepared = field(4, FieldStage::Prepared);
        let mut digging = field(5, FieldStage::Fallow);
        digging.work_h = 1.0;
        let reaped = field(6, FieldStage::Reaped);
        let ha = sown_ha(
            [&sown, &sowing, &prepared, &digging, &reaped].into_iter(),
            &c,
            0,
        );
        assert!((ha - 0.3).abs() < 1e-6, "0.25 sown and 0.05 sowing: {ha}");
        // Another crop's ground, sown or sowing, is not this crop's.
        let mut other = field(7, FieldStage::Sown);
        other.crop = 1;
        let mut other_sowing = sowing.clone();
        other_sowing.crop = 1;
        let with_other = sown_ha([&sown, &sowing, &other, &other_sowing].into_iter(), &c, 0);
        assert!((with_other - 0.3).abs() < 1e-6, "{with_other}");
        // A field worked past its sowing counts no more than its ground.
        let mut over = field(8, FieldStage::Prepared);
        over.work_h = (3.0 * c.sow_h_per_ha * over.area_ha()) as f32;
        let ha = sown_ha([&over].into_iter(), &c, 0);
        assert!((ha - 0.25).abs() < 1e-6, "its quarter hectare: {ha}");
        // Where sowing takes no hours, a prepared field counts as unsown, not as a share of none.
        let mut no_work = c.clone();
        no_work.sow_h_per_ha = 0.0;
        let ha = sown_ha([&sown, &sowing].into_iter(), &no_work, 0);
        assert!((ha - 0.25).abs() < 1e-6, "the field sown alone: {ha}");
    }

    /// The seed for ground already sown is not kept from the hungry (brief `protected-seed` §5):
    /// in the window the plan less the ground sown is kept; past it, with ground sown, none; with
    /// none sown, the plan's, whatever the day.
    #[test]
    fn the_seed_for_ground_already_sown_is_not_protected() {
        let c = crop();
        let kept = |plan, sown, day| protected_seed(&c, plan, sown, day).map(|(_, kg)| kg);
        // In the window (days 80 to 125), 0.2 of 0.5 ha sown: the seed for the other 0.3.
        assert!((kept(0.5, 0.2, 100).expect("plans") - 27.0).abs() < 1e-9);
        assert_eq!(kept(0.5, 0.5, 100), Some(0.0), "all of it sown");
        // More sown than it plans now (a plan cut since it sowed): none, not less than none.
        assert_eq!(kept(0.5, 0.8, 100), Some(0.0), "more sown than planned");
        // Past the window, ground sown: none, however much of the plan is unsown.
        assert_eq!(kept(0.5, 0.2, 126), Some(0.0));
        assert_eq!(kept(0.5, 0.5, 200), Some(0.0));
        // Nothing sown, before the window or after it: the plan's seed, for its next harvest.
        assert!((kept(0.5, 0.0, 40).expect("plans") - 45.0).abs() < 1e-9);
        assert!((kept(0.5, 0.0, 200).expect("plans") - 45.0).abs() < 1e-9);
    }

    #[test]
    fn seed_is_kept_for_the_area_planned_and_its_loss_in_store() {
        let c = crop();
        // Labour for 20 h a day over the 67-day season prepares and sows 1340 / 720 ha.
        let workable = 20.0 * 67.0 / 720.0;
        assert!((plan_area_ha(5.0, 0.5, 20.0, 1.0, &c) - workable).abs() < 1e-9);
        // When a fifth of the days are usually too wet or cold, a fifth less, unless longer
        // hours on the others make them up (ADR-0012 §5).
        assert!(
            (plan_area_ha(5.0, 0.5, 20.0, plan_share(0.8, 1.0), &c) - 0.8 * workable).abs() < 1e-9
        );
        assert_eq!(plan_share(0.8, 10.0 / 6.0), 1.0);
        assert!((plan_share(0.5, 10.0 / 6.0) - 0.5 * 10.0 / 6.0).abs() < 1e-12);
        assert_eq!(plan_area_ha(1.0, 0.5, 20.0, 1.0, &c), 1.0, "what it needs");
        assert_eq!(
            plan_area_ha(0.25, 0.5, 20.0, 1.0, &c),
            0.5,
            "the ground it has begun"
        );
        // Threshed on day 236, sowing starts on day 80 of the next year: 209 days in store.
        let kept = seed_to_keep(1.0, &c, 1560.0, 236);
        assert!((kept - 90.0 * (209.0f64 / 1560.0).exp2()).abs() < 1e-9);
        assert_eq!(seed_to_keep(1.0, &c, 0.0, 236), 90.0, "seed that keeps");
        assert_eq!(seed_to_keep(1.0, &c, 1560.0, 80), 90.0, "sowing today");
    }

    #[test]
    fn the_next_harvest_is_the_first_sown_field_ripening_or_the_next_season() {
        let c = crop();
        let crops = Crops::new(std::slice::from_ref(&c), &[], 0).expect("the grain");
        let mut sown = field(2, FieldStage::Sown);
        sown.sown_day = 90;
        let ripe = sown.ripe_day(&c);
        let fallow = field(3, FieldStage::Fallow);
        // A sown field ripens on its day, and the first grain is in a week later.
        let d = days_to_harvest(&crops, [&fallow, &sown].into_iter(), 100);
        assert!((d - ((ripe - 100) as f64 + HARVEST_IN_DAYS)).abs() < 1e-9);
        // With nothing sown, in the sowing window: sown today, ripe the crop's growing days on.
        let d = days_to_harvest(&crops, [&fallow].into_iter(), 100);
        assert!((d - (f64::from(c.grow_days) + HARVEST_IN_DAYS)).abs() < 1e-9);
        // Before the window, from its first day; after it, from next year's.
        let d = days_to_harvest(&crops, std::iter::empty(), 30);
        let first = f64::from(c.sow_from_day) - 30.0;
        assert!((d - (first + f64::from(c.grow_days) + HARVEST_IN_DAYS)).abs() < 1e-9);
        let d = days_to_harvest(&crops, std::iter::empty(), 300);
        let next = f64::from(c.sow_from_day) + 365.0 - 300.0;
        assert!((d - (next + f64::from(c.grow_days) + HARVEST_IN_DAYS)).abs() < 1e-9);
        // Sheaves in the field are grain within days.
        let reaped = field(4, FieldStage::Reaped);
        assert_eq!(
            days_to_harvest(&crops, [&reaped].into_iter(), 200),
            HARVEST_IN_DAYS
        );
    }

    #[test]
    fn new_ground_is_worth_its_grain_over_the_work_and_the_walk() {
        let c = crop();
        let open = site_value(&c, 1.0, 0.0, 5.0);
        assert!(
            site_value(&c, 1.0, 1000.0, 5.0) < open,
            "woodland must be cleared first"
        );
        assert!(site_value(&c, 1.0, 0.0, 30.0) < open, "farther");
        assert!(
            site_value(&c, 1.3, 1000.0, 5.0) > open,
            "much better ground repays clearing"
        );
    }

    #[test]
    fn carrying_is_valued_by_the_walk_and_presses_before_the_sheaves_spoil() {
        let c = crop();
        // Two reaped fields with 100 kg of grain each at the field, reaped on day 300.
        let reaped = |id: u64| {
            let mut f = field(id, FieldStage::Reaped);
            f.sheaves_kg = 100.0;
            f.stage_since = civ_core::SimTime::from_minutes(300 * 24 * 60);
            f
        };
        let (near, far) = (reaped(2), reaped(3));
        let v = view(&c, vec![&near, &far], 302);
        let walk = |f: &Field| Some(if f.id == near.id { 1.0 } else { 20.0 });
        let none = |_: &RectCm| None;
        let best = v
            .best(FieldTask::Carry, 4.0, None, &walk, &none)
            .expect("carrying to do");
        assert_eq!(best.field, Some(near.id), "the nearer pays more an hour");
        assert!(!best.at_home && best.soon);
        // Its hours: 100 kg in loads, walked there and back with the loading.
        let h = c.carry_h_per_kg(20.0, 1.0, 2.0);
        assert!((best.hours_left - 100.0 * h).abs() < 1e-9);
        assert!(
            (best.kcal_per_hour - 3340.0 / (h + c.thresh_h_per_kg)).abs() < 1e-6,
            "{}",
            best.kcal_per_hour
        );
        // It presses: the carrying left over the work before the first sheaves spoil.
        let grace = Field::sheaves_grace_days(&c);
        let work = 100.0 * h + 100.0 * c.carry_h_per_kg(20.0, 20.0, 2.0);
        let want = work / (20.0 * (grace - 2.0));
        assert!((best.urgency - want).abs() < 1e-9, "{}", best.urgency);
        // Threshing waits until they are home.
        assert!(v.best(FieldTask::Thresh, 4.0, None, &walk, &none).is_err());
    }

    #[test]
    fn a_far_field_brings_less_an_hour_by_its_harvests_carrying_home() {
        let c = crop();
        let none = |_: &RectCm| None;
        // One field, its value read at 1 minute's walk and at 30.
        let per_hour = |f: &Field, task: FieldTask, day: i64, walk: f64| {
            let v = view(&c, vec![f], day);
            v.best(task, 4.0, None, &|_: &Field| Some(walk), &none)
                .expect("work to do")
                .kcal_per_hour
        };
        // Ripe on day 205 and tended: 70 h to reap 0.25 ha, 20 h to thresh 200 kg, and the
        // harvest's carrying home at the walk.
        let mut ripe = field(2, FieldStage::Sown);
        ripe.sown_day = 85;
        ripe.tended_h = 50.0;
        let day = 206;
        let expected = ripe.expected_kg(&c, day, 1.0);
        for walk in [1.0, 30.0] {
            let carry = expected * c.carry_h_per_kg(20.0, walk, 2.0);
            let want = expected * 3340.0 / (70.0 + 0.1 * expected + carry);
            let got = per_hour(&ripe, FieldTask::Reap, day, walk);
            assert!(
                (got - want).abs() < 1e-6,
                "{walk} min: {got} against {want}"
            );
        }
        let (near, far) = (
            per_hour(&ripe, FieldTask::Reap, day, 1.0),
            per_hour(&ripe, FieldTask::Reap, day, 30.0),
        );
        assert!(far < 0.95 * near, "reaping {far} far against {near} near");
        // So is the sowing that the harvest is planned on.
        let sow = field(3, FieldStage::Prepared);
        let (near, far) = (
            per_hour(&sow, FieldTask::Sow, 85, 1.0),
            per_hour(&sow, FieldTask::Sow, 85, 30.0),
        );
        assert!(far < near, "sowing {far} far against {near} near");
    }

    #[test]
    fn urgency_is_work_left_over_work_that_can_still_be_done() {
        let c = crop();
        let f = field(2, FieldStage::Fallow);
        // 0.25 ha: 150 h to prepare cropped ground, 30 h to sow; 20 h a day.
        let v = view(&c, vec![&f], 116); // 10 days left in the window
        assert!((v.urgency(FieldTask::Prepare) - 180.0 / 200.0).abs() < 1e-9);
        assert_eq!(v.urgency(FieldTask::Thresh), 0.0);
        // Out of season there is nothing to do, so nothing presses.
        let v = view(&c, vec![&f], 200);
        assert_eq!(v.urgency(FieldTask::Prepare), 0.0);
    }

    #[test]
    fn ground_is_prepared_in_the_window_only_as_far_as_the_seed_held_sows_it() {
        let c = crop();
        let fair = |_: &RectCm| None;
        let walk = |_: &Field| Some(10.0);
        // Four 0.25 ha fields, all needed; one prepared. 50 kg of seed sows 0.55 ha: the
        // prepared field and one more.
        let done = field(2, FieldStage::Prepared);
        let a = field(3, FieldStage::Fallow);
        let b = field(4, FieldStage::Fallow);
        let d = field(5, FieldStage::Fallow);
        let mut v = view(&c, vec![&done, &a, &b, &d], 60);
        v.seed_kg = 50.0;
        assert!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .is_ok_and(|o| o.field.is_some()),
            "seed for a second field"
        );
        // With the second under way, a third would lapse unsown.
        let mut started = a.clone();
        started.work_h = 1.0;
        let mut v = view(&c, vec![&done, &started, &b, &d], 60);
        v.seed_kg = 50.0;
        assert_eq!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Ok(Some(started.id)),
            "the ground under way is finished"
        );
        let mut second = a;
        second.stage = FieldStage::Prepared;
        let mut v = view(&c, vec![&done, &second, &b, &d], 60);
        v.seed_kg = 50.0;
        assert_eq!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Err(Reason::NoSeed)
        );
        // Without seed, none is prepared; with it, sowing goes on.
        v.seed_kg = 0.0;
        assert_eq!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Err(Reason::NoSeed)
        );
        // Out of the window, new ground is broken whatever the seed: the next harvest brings it.
        let mut new = field(6, FieldStage::Fallow);
        new.broken = false;
        let mut v = view(&c, vec![&new], 200);
        v.seed_kg = 0.0;
        assert_eq!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Ok(Some(new.id))
        );
    }

    /// The twenty-eighth coverage pass: ground under way holds its seed even where fresh ground
    /// lies nearer, and seed exactly enough for a field lets it be prepared.
    #[test]
    fn ground_under_way_holds_its_seed_and_seed_exactly_enough_prepares_a_field() {
        let c = crop();
        let fair = |_: &RectCm| None;
        // One field prepared, one under way far off, one fresh nearby; seed for two fields.
        let done = field(2, FieldStage::Prepared);
        let mut started = field(3, FieldStage::Fallow);
        started.work_h = 1.0;
        let near = field(4, FieldStage::Fallow);
        let walk = |f: &Field| Some(if f.id == started.id { 120.0 } else { 10.0 });
        let mut v = view(&c, vec![&done, &started, &near], 60);
        v.seed_kg = (done.area_ha() + started.area_ha()) * c.seed_kg_per_ha;
        assert_eq!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Ok(Some(started.id)),
            "the seed is the ground under way's"
        );
        // Seed exactly enough for the prepared field and one more: that one is prepared.
        let walk = |_: &Field| Some(10.0);
        let mut v = view(&c, vec![&done, &near], 60);
        v.seed_kg = (done.area_ha() + near.area_ha()) * c.seed_kg_per_ha;
        assert_eq!(
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Ok(Some(near.id))
        );
    }

    #[test]
    fn the_best_field_pays_most_food_per_hour_and_sowing_needs_seed() {
        let c = crop();
        let near = field(2, FieldStage::Prepared);
        let mut far = field(3, FieldStage::Prepared);
        far.rect.x = 100_000;
        let walk = |f: &Field| Some(if f.id.get() == 2 { 5.0 } else { 40.0 });
        let fair = |_: &RectCm| None;
        let v = view(&c, vec![&near, &far], 85);
        let best = v
            .best(FieldTask::Sow, 4.0, None, &walk, &fair)
            .expect("a field to sow");
        assert_eq!(best.field, Some(near.id));
        assert!(best.kcal_per_hour > 0.0 && best.hours_left > 0.0);
        let mut no_seed = v.clone();
        no_seed.seed_kg = 0.0;
        assert_eq!(
            no_seed
                .best(FieldTask::Sow, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Err(Reason::NoSeed)
        );
        assert_eq!(
            v.best(FieldTask::Reap, 4.0, None, &walk, &fair)
                .map(|o| o.field),
            Err(Reason::NoFieldWork)
        );
        // Where snow still lies on the near field, higher up, and not on the far one, the far
        // one is worked (ADR-0012 §5). Where neither can be, the weather is the reason.
        let near_rect = near.rect;
        let snow_near = |r: &RectCm| (*r == near_rect).then_some(Reason::SnowCover);
        let best = v
            .best(FieldTask::Sow, 4.0, None, &walk, &snow_near)
            .expect("the far field");
        assert_eq!(best.field, Some(far.id));
        let rain = |_: &RectCm| Some(Reason::WetGround);
        assert_eq!(
            v.best(FieldTask::Sow, 4.0, None, &walk, &rain)
                .map(|o| o.field),
            Err(Reason::WetGround)
        );
        // Only work that turns the soil waits for the weather: a growing crop is weeded in it.
        let mut growing = field(4, FieldStage::Sown);
        growing.sown_day = 85;
        let v = view(&c, vec![&growing], 100);
        assert_eq!(
            v.best(FieldTask::Tend, 4.0, None, &walk, &rain)
                .map(|o| o.field),
            Ok(Some(growing.id))
        );
        assert!(FieldTask::Prepare.turns_soil() && FieldTask::Sow.turns_soil());
        assert!(!FieldTask::Tend.turns_soil() && !FieldTask::Reap.turns_soil());
    }

    // A made-up second crop beside the emmer (slice B20a): a food sown later, ripening sooner,
    // with its own seed, work and food; and a made-up fibre, which nobody eats.

    fn pulse() -> CropParams {
        CropParams {
            id: "test:crop/pulse".into(),
            name: "Pulse".into(),
            good: 2,
            seed_good: 3,
            seed_kg_per_ha: 150.0,
            yield_kg_per_ha: 1000.0,
            prepare_from_day: 90,
            sow_from_day: 110,
            sow_until_day: 150,
            grow_days: 90,
            standing_loss_per_day: 0.05,
            prepare_h_per_ha: 500.0,
            sow_h_per_ha: 160.0,
            tend_h_per_ha: 100.0,
            reap_h_per_ha: 300.0,
            thresh_h_per_kg: 0.2,
            ..crop()
        }
    }

    fn fibre() -> CropParams {
        CropParams {
            id: "test:crop/fibre".into(),
            name: "Fibre".into(),
            good: 4,
            seed_good: 5,
            grow_days: 60,
            ..crop()
        }
    }

    fn good(id: &str, purpose: GoodUse, kcal_per_kg: f64) -> GoodDef {
        GoodDef {
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            money: None,
            id: id.into(),
            name: id.into(),
            purpose,
            kcal_per_kg,
            half_life_days: 0.0,
            sheltered_half_life_days: 0.0,
            eaten: crate::params::Eaten::Never,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: None,
            timber: None,
            store: None,
            fire: None,
        }
    }

    fn goods() -> Vec<GoodDef> {
        vec![
            good("grain", GoodUse::Food, 3340.0),
            good("seed_grain", GoodUse::Food, 3340.0),
            good("pulse", GoodUse::Food, 3400.0),
            good("seed_pulse", GoodUse::Food, 3400.0),
            good("fibre", GoodUse::Material, 0.0),
            good("fibre_seed", GoodUse::Food, 5000.0),
        ]
    }

    /// Field `id` under crop `ci`.
    fn under(ci: u16, id: u64, stage: FieldStage) -> Field {
        Field {
            crop: ci,
            ..field(id, stage)
        }
    }

    /// The pulse as a household beside its emmer grows it, `seed_kg` of its seed in store.
    fn grown(crop: &CropParams, seed_kg: f64) -> Grown<'_> {
        Grown {
            ci: 1,
            crop,
            kcal_per_kg: 3400.0,
            seed_kg,
            workable_share: 1.0,
            dung_kg_per_kg: 0.0,
        }
    }

    #[test]
    fn each_field_ripens_by_its_own_crop_and_a_fibre_brings_no_food() {
        let (all, goods) = ([crop(), pulse(), fibre()], goods());
        let crops = Crops::new(&all, &goods, 0).expect("the grain");
        let sown = |ci: u16, id: u64, day: i64| {
            let mut f = under(ci, id, FieldStage::Sown);
            f.sown_day = day;
            f
        };
        // Emmer sown on day 90 is ripe on day 210; the pulse sown on day 115 on day 205.
        let (emmer, pulse) = (sown(0, 2, 90), sown(1, 3, 115));
        let wait =
            |fields: &[&Field], day: i64| days_to_harvest(&crops, fields.iter().copied(), day);
        assert_eq!(wait(&[&emmer], 150), 60.0 + HARVEST_IN_DAYS);
        assert_eq!(wait(&[&pulse], 150), 55.0 + HARVEST_IN_DAYS);
        assert_eq!(wait(&[&emmer, &pulse], 150), 55.0 + HARVEST_IN_DAYS);
        assert_eq!(wait(&[&pulse, &emmer], 150), 55.0 + HARVEST_IN_DAYS);
        // The fibre is ripe first, and in sheaves, and feeds nobody: the harvest looks no nearer.
        let (flax, sheaves) = (sown(2, 4, 90), under(2, 5, FieldStage::Reaped));
        assert_eq!(
            wait(&[&flax, &sheaves, &emmer], 150),
            60.0 + HARVEST_IN_DAYS
        );
        // Growing the fibre alone, it waits on the grain's calendar, as with nothing sown.
        assert_eq!(wait(&[&flax, &sheaves], 150), wait(&[], 150));
        assert!(crops.feeding(&emmer).is_some_and(|c| c.id == all[0].id));
        assert!(crops.feeding(&pulse).is_some_and(|c| c.id == all[1].id));
        assert!(crops.feeding(&flax).is_none());
        assert!(crops.feeding(&sown(9, 6, 90)).is_none(), "no such crop");
        assert!(Crops::new(&all, &goods, 3).is_none(), "no such grain");
    }

    #[test]
    fn a_fields_harvests_say_what_its_own_crop_gives() {
        let (all, goods) = ([crop(), pulse(), fibre()], goods());
        let crops = Crops::new(&all, &goods, 0).expect("the grain");
        let day = 100;
        let mut emmer = under(0, 2, FieldStage::Fallow);
        emmer.soil.record = vec![harvest(0, 500.0)];
        let mut pulse = under(1, 3, FieldStage::Fallow);
        pulse.soil.record = vec![harvest_of(1, 0, 1300.0)];
        let flax = under(2, 4, FieldStage::Fallow);
        let all_three = [&emmer, &pulse, &flax];
        let expected = |ci: usize| expected_yield_kg_ha(all_three.into_iter(), &all[ci], ci, day);
        assert_eq!(expected(0), 500.0, "the emmer's own, whatever lies beside");
        assert_eq!(expected(1), 1300.0);
        // With no field of a crop, what it gives on average ground.
        let none = expected_yield_kg_ha([&emmer].into_iter(), &all[1], 1, day);
        assert_eq!(none, 1000.0);
        // The food to come is each food crop's, less its own seed; the fibre's is none.
        let kcal = |fields: &[&Field]| expected_harvest_kcal(&crops, fields.iter().copied(), day);
        let ha = emmer.area_ha();
        let grain = (500.0 - 90.0) * ha * 3340.0;
        assert_eq!(kcal(&[&emmer]), grain);
        assert_eq!(kcal(&all_three), grain + (1300.0 - 150.0) * ha * 3400.0);
        assert_eq!(kcal(&[&flax]), 0.0);
        assert_eq!(kcal(&[]), 0.0);
    }

    #[test]
    fn ground_under_another_crop_neither_meets_the_grains_plan_nor_takes_its_seed() {
        let (c, p) = (crop(), pulse());
        let beans = under(1, 3, FieldStage::Fallow);
        // It needs what a quarter of a hectare of emmer grows, and holds that ground in pulse.
        let mut v = view(&c, vec![&beans], 100);
        v.need_kg = 150.0;
        v.others = vec![grown(&p, 40.0)];
        assert!(v.wants_new_field(0.25, 0.0), "it grows none of the grain");
        v.seed_kg = 0.25 * 90.0;
        assert!(v.wants_new_field(0.25, 0.0), "the pulse has its own seed");
        v.seed_kg = 0.2 * 90.0;
        assert!(!v.wants_new_field(0.25, 0.0), "no seed for the new ground");
        // The same ground under emmer is ground enough.
        let grain = under(0, 3, FieldStage::Fallow);
        let mut same = view(&c, vec![&grain], 100);
        same.need_kg = 150.0;
        assert!(!same.wants_new_field(0.25, 0.0));
        // Both crops' ground is worked in the one spring: 165 h on the pulse and 280 h on the new
        // ground, in 26 days.
        v.seed_kg = 100.0;
        v.labour_per_day = 445.5 / 26.0;
        assert!(v.wants_new_field(0.25, 0.0));
        v.labour_per_day = 444.5 / 26.0;
        assert!(!v.wants_new_field(0.25, 0.0), "no hands for both");
        // It means to crop the pulse's ground whether or not its emmer meets its need.
        let emmer = under(0, 2, FieldStage::Fallow);
        let mut both = view(&c, vec![&emmer, &beans], 100);
        both.others = vec![grown(&p, 40.0)];
        both.need_kg = 150.0;
        let ids = |v: &FarmView| -> Vec<u64> { v.cropping().iter().map(|f| f.id.get()).collect() };
        assert_eq!(ids(&both), [3, 2]);
        both.need_kg = 0.0;
        assert_eq!(ids(&both), [3], "the emmer rests, the pulse does not");
    }

    #[test]
    fn a_field_is_sown_in_its_own_crops_season_with_its_own_seed() {
        let (c, p) = (crop(), pulse());
        let (emmer, beans) = (
            under(0, 2, FieldStage::Prepared),
            under(1, 3, FieldStage::Prepared),
        );
        let walk = |_: &Field| Some(5.0);
        let fair = |_: &RectCm| None;
        let sow = |v: &FarmView| {
            v.best(FieldTask::Sow, 4.0, None, &walk, &fair)
                .map(|o| o.field)
        };
        let mut v = view(&c, vec![&emmer, &beans], 100);
        v.others = vec![grown(&p, 40.0)];
        // Day 100 is in the emmer's time for sowing, not the pulse's; day 140 the other way.
        assert_eq!(sow(&v), Ok(Some(emmer.id)));
        v.day = 140;
        assert_eq!(sow(&v), Ok(Some(beans.id)));
        // 40 h of the pulse's sowing, in the 11 days its own window has left; none of the emmer's.
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(v.urgency(FieldTask::Sow), 40.0 / (20.0 * 11.0)));
        v.others[0].workable_share = 0.5;
        assert!(near(v.urgency(FieldTask::Sow), 40.0 / (20.0 * 5.5)));
        // On day 115 both are sown, each with its own seed.
        v.day = 115;
        v.seed_kg = 0.0;
        assert_eq!(sow(&v), Ok(Some(beans.id)));
        (v.seed_kg, v.others[0].seed_kg) = (100.0, 0.0);
        assert_eq!(sow(&v), Ok(Some(emmer.id)));
        v.seed_kg = 0.0;
        assert_eq!(sow(&v), Err(Reason::NoSeed));
        // Ground is prepared as far as its own crop's seed will sow it: a quarter of a hectare
        // asks 37.5 kg of the pulse's.
        let bare = under(1, 4, FieldStage::Fallow);
        let mut v = view(&c, vec![&bare], 115);
        let prepare = |v: &FarmView| {
            v.best(FieldTask::Prepare, 4.0, None, &walk, &fair)
                .map(|o| o.field)
        };
        v.others = vec![grown(&p, 38.0)];
        v.seed_kg = 0.0;
        assert_eq!(prepare(&v), Ok(Some(bare.id)));
        (v.seed_kg, v.others[0].seed_kg) = (100.0, 37.0);
        assert_eq!(prepare(&v), Err(Reason::NoSeed));
    }

    /// Fields under a crop beside the grain are read as they would be were that crop the grain.
    #[test]
    fn another_crops_fields_are_worked_as_they_would_be_were_it_the_grain() {
        let (c, p) = (crop(), pulse());
        let mut growing = under(1, 2, FieldStage::Sown);
        growing.sown_day = 115;
        let mut ripe = under(1, 3, FieldStage::Sown);
        ripe.sown_day = 60;
        let mut lying = under(1, 4, FieldStage::Reaped);
        lying.sheaves_kg = 100.0;
        lying.stage_since = SimTime::from_minutes(155 * 24 * 60);
        let mut home = under(1, 5, FieldStage::Reaped);
        home.home_kg = 80.0;
        let fields = vec![&growing, &ripe, &lying, &home];
        let day = 157;
        let mut beside = view(&c, fields.clone(), day);
        beside.others = vec![grown(&p, 40.0)];
        let mut alone = view(&p, fields.clone(), day);
        (alone.ci, alone.kcal_per_kg, alone.seed_kg) = (1, 3400.0, 40.0);
        let emmer = view(&c, fields.clone(), day);
        let walk = |_: &Field| Some(10.0);
        let fair = |_: &RectCm| None;
        for task in [
            FieldTask::Tend,
            FieldTask::Reap,
            FieldTask::Carry,
            FieldTask::Thresh,
        ] {
            assert_eq!(beside.urgency(task), alone.urgency(task), "{task:?}");
            let (a, b) = (
                beside.best(task, 4.0, None, &walk, &fair),
                alone.best(task, 4.0, None, &walk, &fair),
            );
            assert!(a.is_ok(), "{task:?}: {a:?}");
            let read = |o: FieldOption| (o.field, o.kcal_per_hour, o.hours_left, o.urgency);
            assert_eq!(a.map(read), b.map(read), "{task:?}");
            assert_ne!(
                a.map(|o| o.kcal_per_hour),
                emmer
                    .best(task, 4.0, None, &walk, &fair)
                    .map(|o| o.kcal_per_hour),
                "{task:?}: not as emmer"
            );
        }
        assert_eq!(beside.carry_urgency(&walk), alone.carry_urgency(&walk));
        assert!(beside.carry_urgency(&walk) > 0.0);
        for &f in &fields {
            assert_eq!(beside.net_kg_ha(f), alone.net_kg_ha(f));
        }
    }

    #[test]
    fn dung_goes_where_its_own_crop_takes_it_up() {
        let (c, p, m) = (crop(), pulse(), midden());
        let mut beans = under(1, 2, FieldStage::Prepared);
        beans.soil.record = vec![harvest_of(1, 0, 500.0)];
        let walk = |_: &Field| Some(5.0);
        let mut v = view(&c, vec![&beans], 100);
        v.manuring = Some(Manuring {
            midden_kg: 1000.0,
            grain_per_kg: 0.05,
            midden: &m,
        });
        v.others = vec![grown(&p, 40.0)];
        assert_eq!(
            v.best_to_manure(&walk).map(|o| o.field),
            Err(Reason::NoFieldWork),
            "dung is known to do nothing for it"
        );
        v.others[0].dung_kg_per_kg = 0.04;
        let o = v.best_to_manure(&walk).expect("a field to dung");
        let h_per_kg = m.h_per_kg(5.0);
        assert_eq!(o.field, Some(beans.id));
        assert!((o.kcal_per_hour - 0.04 * 3400.0 / h_per_kg).abs() < 1e-6);
    }

    #[test]
    fn a_second_crop_takes_whole_fields_within_its_share_and_the_grain_grows_the_rest() {
        let params = crate::found::tests::params();
        let emmer = crop();
        let mut beans = pulse();
        (beans.yield_kg_per_ha, beans.seed_kg_per_ha) = (500.0, 80.0);
        // Six people plan to grow 6 x 2,100 kcal x 365 days x 0.75; a tenth of it, at 0.8 of 500 kg
        // less 80 of seed a hectare, is grown on 0.317 ha: one field of a quarter hectare.
        let share =
            |members: usize, share: f64| second_share_ha(members, &params, &beans, 3400.0, share);
        let ha = 0.1 * 6.0 * 2100.0 * 365.0 * 0.75 / (3400.0 * 320.0);
        assert!((share(6, 0.1) - ha).abs() < 1e-9, "{}", share(6, 0.1));
        assert_eq!(whole_fields_ha(share(6, 0.1), &params), 0.25);
        assert_eq!(whole_fields_ha(share(6, 0.2), &params), 0.5);
        // Two people's tenth is less than a field, so they grow none: never more than the share.
        assert_eq!(whole_fields_ha(share(2, 0.1), &params), 0.0);
        assert_eq!(whole_fields_ha(0.75, &params), 0.75, "just what fits");
        // A crop that gives nobody food, or not its own seed back, takes no ground.
        assert_eq!(second_share_ha(6, &params, &beans, 0.0, 0.1), 0.0);
        beans.yield_kg_per_ha = 100.0;
        assert_eq!(second_share_ha(6, &params, &beans, 3400.0, 0.1), 0.0);
        // The grain's ground is less by what the second crop brings in its place; to the bit as it
        // was where none does.
        let need = |instead: f64| need_area_beside_ha(6, &params, &emmer, 3340.0, 800.0, instead);
        let alone = need_area_ha(6, &params, &emmer, 3340.0, 800.0);
        assert_eq!(need(0.0), alone);
        assert!((alone - need(55.0) - 55.0 / (0.8 * 800.0 - 90.0)).abs() < 1e-9);
        assert_eq!(need(1.0e6), 0.0, "all it needs and more");
    }
}
