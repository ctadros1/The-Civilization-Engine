//! The beasts households keep, lived a week at a time (slice B20d): each household's herd on the
//! day of the week its household is looked at ([`LOOK_DAYS`]), so that no midnight lives them all.
//! It grazes what its settlement's ground gives, is given its household's straw after that, spread
//! over the winter ahead, gives milk, wool and dung to the household whose it is, bears and dies,
//! and is killed when that household's food will not reach its harvest, or in autumn where its feed
//! will not carry them all, or rather than starve.
//!
//! What a household has too little of for the winter it cuts and carries home from July on, as it
//! does reeds and grass for a roof ([`Population::hay_wanted`]): the same good, off the same
//! patches, by the same hours.
//!
//! A world whose founders bring no beasts never has any, and everything here returns at once in it
//! ([`crate::params::BandParams::beasts`]).
//!
//! Nothing here is saved: a herd is its count in its household's store, the care it had is read
//! from the household's tallies, and its week falls by the calendar.
//!
//! Known to be coarse: a week is lived whole at its end, by the month it ends in, so beasts that
//! came in it (with a founding family, or someone who married in) are lived from its start. The
//! grass they take is not drawn from what people gather off the same ground, nor the nitrogen in
//! it from the soil. Killing a beast and cutting it up takes nobody's time, and all of a week's
//! meat comes at one midnight, so more of it rots than is counted for the carcasses one by one.

use std::collections::BTreeMap;

use civ_core::PermanentId;
use civ_core::time::MONTH_STARTS;

use super::{Ctx, Population};
use crate::beasts;
use crate::decide::HerdFacts;
use crate::farm;
use crate::found;
use crate::params::{BeastDef, Behavior, Catalog, GoodDef, GoodUse, PeopleParams};
use crate::person::{Flow, Household};
use crate::tallies::LOOK_DAYS;
use crate::value;

/// What beasts have eaten, given and asked since the world was opened (counters, not saved).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HerdCount {
    /// Weeks lived by a household's herd, and of them those fed less than all they need, those fed
    /// too little to live on, and those whose settlement's ground gave less than the season would.
    pub weeks: u64,
    pub short: u64,
    pub wasting: u64,
    pub crowded: u64,
    /// Dry matter asked and eaten, kilograms.
    pub asked_kg: f64,
    pub grass_kg: f64,
    pub straw_kg: f64,
    /// Heads.
    pub born: f64,
    pub died: f64,
    pub killed_for_food: f64,
    /// Killed in autumn, as the feed will not carry them, and in any month as they had none.
    pub killed_for_winter: f64,
    pub killed_unfed: f64,
    /// What they gave, kilograms.
    pub milk_kg: f64,
    pub wool_kg: f64,
    pub meat_kg: f64,
    pub hide_kg: f64,
    pub dung_n_kg: f64,
    /// Hours of care they asked. Those given are the households' own tallies.
    pub care_asked_h: f64,
}

/// The feed a household wants for its beasts' winter ([`Population::hay_wanted`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hay {
    /// The good it is, the one the grain's straw is kept as.
    pub good: usize,
    /// What it keeps of it for them and its roof, and what it lacks of that, kilograms.
    pub keep_kg: f64,
    pub short_kg: f64,
    /// What it lacks as a share of what fills them, at most 1.
    pub short: f64,
}

/// Which settlement's herds graze which patch of the land, and how much each has that way: worked
/// out again only when a settlement is founded or left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pasture {
    /// The settlements lived in it was worked out for, with their hearths.
    places: Vec<(PermanentId, (f32, f32))>,
    /// By patch: the nearest of them within a field's walk, one more than its place in `places`; 0
    /// for none.
    nearest: Vec<u32>,
    /// Dry ground in those patches, hectares, by its place in `places`.
    dry_ha: Vec<f64>,
}

impl Pasture {
    fn refresh(&mut self, ctx: &Ctx) {
        let places: Vec<(PermanentId, (f32, f32))> = ctx
            .land
            .settlements
            .iter()
            .filter(|s| s.abandoned.is_none())
            .map(|s| (s.id, s.hearth_m))
            .collect();
        let patches = &ctx.land.patches;
        if places == self.places && self.nearest.len() == patches.water.len() {
            return;
        }
        let reach = f64::from(found::field_reach_m(ctx.params)).powi(2);
        self.dry_ha = vec![0.0; places.len()];
        self.nearest = (0..patches.water.len())
            .map(|p| {
                let at = patches.centre_m(p);
                let near = places
                    .iter()
                    .enumerate()
                    .map(|(i, (_, hearth))| {
                        let (dx, dy) = (f64::from(hearth.0 - at.0), f64::from(hearth.1 - at.1));
                        (dx * dx + dy * dy, i)
                    })
                    .filter(|(d2, _)| *d2 <= reach)
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let Some((_, i)) = near else {
                    return 0;
                };
                let dry = (1.0 - f64::from(patches.water[p])).clamp(0.0, 1.0);
                self.dry_ha[i] += patches.area_ha() * dry;
                i as u32 + 1
            })
            .collect();
        self.places = places;
    }

    /// The unfarmed ground each settlement's herds have today, hectares.
    fn open_ha(&self, ctx: &Ctx) -> BTreeMap<PermanentId, f64> {
        let mut ha = self.dry_ha.clone();
        for f in &ctx.land.fields {
            let (x, y) = f.rect.centre_m();
            let at = ctx.land.patches.of_point(x, y);
            if let Some(&n) = self.nearest.get(at)
                && n > 0
            {
                ha[n as usize - 1] -= f.area_ha();
            }
        }
        self.places
            .iter()
            .zip(ha)
            .map(|(&(id, _), ha)| (id, ha.max(0.0)))
            .collect()
    }
}

/// The beasts among `stores`: each kind held, by its good, with how many heads.
fn herds<'a>(
    stores: &'a [f64],
    goods: &'a [GoodDef],
) -> impl Iterator<Item = (usize, BeastDef, f64)> + 'a {
    stores
        .iter()
        .zip(goods)
        .enumerate()
        .filter(|&(_, (&heads, _))| heads > 0.0)
        .filter_map(|(g, (&heads, d))| Some((g, d.beast?, heads)))
}

/// Dry matter the beasts among `stores` ask a day, kilograms.
fn asked_a_day(stores: &[f64], goods: &[GoodDef]) -> f64 {
    herds(stores, goods)
        .map(|(_, b, heads)| heads * b.feed_kg_day)
        .sum()
}

/// Hours of care the beasts among `stores` ask a day.
fn care_a_day(stores: &[f64], goods: &[GoodDef]) -> f64 {
    herds(stores, goods)
        .map(|(_, b, heads)| heads * b.care_h_day)
        .sum()
}

/// Days for half of a food to go, as `x` keeps it; 0 where it keeps.
fn half_life(x: &Household, d: &GoodDef) -> f64 {
    if x.sheltered && d.sheltered_half_life_days > 0.0 {
        d.sheltered_half_life_days
    } else {
        d.half_life_days
    }
}

impl Population {
    /// The midnight's herds: those of the households whose day it is live their week. One pass over
    /// the households sums what each settlement's beasts ask of its ground, for its limit to be
    /// shared by.
    pub(super) fn beasts_day(&mut self, ctx: &Ctx) {
        if ctx.params.band.beasts.is_empty() {
            return;
        }
        let day = ctx.now.day_index();
        let goods = &ctx.catalog.goods;
        let mut asked: BTreeMap<PermanentId, f64> = BTreeMap::new();
        let mut due: Vec<PermanentId> = Vec::new();
        for (_, x) in self
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
        {
            // Beasts neither spoil nor burn, so a store not brought up to now counts them right.
            let kg = asked_a_day(&x.stores, goods);
            if kg <= 0.0 {
                continue;
            }
            if let Some(s) = x.settlement {
                *asked.entry(s).or_default() += kg;
            }
            if (day + x.id.get() as i64).rem_euclid(LOOK_DAYS) == 0 {
                due.push(x.id);
            }
        }
        if due.is_empty() {
            return;
        }
        due.sort_unstable();
        self.pasture.refresh(ctx);
        let open_ha = self.pasture.open_ha(ctx);
        let month = ctx.now.date().month;
        for id in due {
            // What its settlement's ground gives today for each kilogram its beasts ask.
            let ground = self.household(id).and_then(|x| x.settlement).map(|s| {
                let ha = open_ha.get(&s).copied().unwrap_or(0.0);
                let of = asked.get(&s).copied().unwrap_or(0.0);
                beasts::grass_a_day(ha, month) / of.max(1e-9)
            });
            self.herd_week(ctx, id, beasts::open_share(month), ground);
        }
    }

    /// The herds whose day it is on `ctx`'s day live their week, for tests.
    #[doc(hidden)]
    pub fn beasts_day_for_tests(&mut self, ctx: &Ctx) {
        self.beasts_day(ctx);
    }

    /// What household `id`'s beasts would feed it killed, kcal, for tests.
    #[doc(hidden)]
    pub fn herd_kcal_for_tests(&self, ctx: &Ctx, id: PermanentId) -> f64 {
        self.household(id).map_or(0.0, |x| {
            self.herd_kcal(ctx.catalog, ctx.params, x, &x.stores)
        })
    }

    /// Household `id`'s beasts live the week that ends tonight, on ground where they can find
    /// `season` of what they ask and, in a settlement, no more than `ground` of it.
    fn herd_week(&mut self, ctx: &Ctx, id: PermanentId, season: f64, ground: Option<f64>) {
        self.settle_household(ctx, id);
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let days = LOOK_DAYS as f64;
        let Some(x) = self.household(id) else {
            return;
        };
        let held: Vec<(usize, BeastDef, f64)> = herds(&x.stores, goods).collect();
        let asked = asked_a_day(&x.stores, goods) * days;
        let straw = straw_good(ctx.catalog, params);
        // Straw is a roof's before it is fodder: none of it while the household has no finished
        // home, and what mends one is kept back.
        let spare = match straw {
            Some(g) if self.home_stands(ctx, x) => {
                (x.stores.get(g).copied().unwrap_or(0.0) - beasts::ROOF_KEEP_KG).max(0.0)
            }
            _ => 0.0,
        };
        let share = season.min(ground.unwrap_or(f64::INFINITY));
        // What there is is spread over the winter still to come, this week with it, but no thinner
        // than they live on: under that it would be spent on beasts that die all the same.
        let a_day = asked / days;
        let mut winter = beasts::winter_ahead(now.date().day_of_year);
        winter.push((share, days));
        let ration = beasts::share_held(&winter, spare * beasts::STRAW_WORTH / a_day.max(1e-9))
            .max(beasts::LIVES_ON * (1.0 + 1e-9));
        let fed = beasts::feed(asked, asked * share, spare, ration);
        let care = self.care_share(ctx, x);
        let mut n = HerdCount {
            weeks: 1,
            short: u64::from(fed.share < 1.0 - 1e-9),
            wasting: u64::from(fed.share < beasts::LIVES_ON),
            crowded: u64::from(share < season),
            asked_kg: asked,
            grass_kg: fed.grass_kg,
            straw_kg: fed.straw_kg,
            care_asked_h: care_a_day(&x.stores, goods) * days,
            ..HerdCount::default()
        };
        let mut moved: Vec<(Flow, usize, f64)> = Vec::new();
        if let Some(g) = straw {
            moved.push((Flow::Used, g, fed.straw_kg));
        }
        for (g, b, heads) in held {
            let lived = beasts::live(&b, heads, fed.share, care, days);
            let left = beasts::left_of(heads + lived.born - lived.died);
            let died = heads + lived.born - left;
            moved.push((Flow::Got, g, lived.born));
            moved.push((Flow::Lost, g, died));
            for (y, kg) in [(b.milk, lived.milk_kg), (b.wool, lived.wool_kg)] {
                if let Some(of) = y.and_then(|y| y.good) {
                    moved.push((Flow::Got, of, kg));
                }
            }
            n.born += lived.born;
            n.died += died;
            n.milk_kg += lived.milk_kg;
            n.wool_kg += lived.wool_kg;
            n.dung_n_kg += lived.dung_n_kg;
        }
        let n_per_kg = params.midden.n_per_kg();
        if let Some(x) = self.household_mut(id) {
            for (flow, g, kg) in moved {
                book(x, flow, g, kg);
            }
            // Their dung goes on the household's own heap, at the heap's strength, and is carried
            // to its fields as the rest of it is.
            if n_per_kg > 0.0 {
                x.midden.settle(now, x.members.len(), &params.midden);
                x.midden.kg += n.dung_n_kg / n_per_kg;
            }
        }
        self.beasts.add(&n);
        let meat = self.beasts.meat_kg;
        self.kill_beasts(ctx, id, fed.share);
        // One a week is killed for the winter, and none where some were killed tonight already.
        if self.beasts.meat_kg <= meat {
            self.kill_for_winter(ctx, id);
        }
    }

    /// The beasts household `id` kills on the day its herd is lived, whole, the smallest carcass
    /// first, as least of it is lost: until its food lasts [`beasts::KILL_BELOW_DAYS`] days where it
    /// has less and it will not last to the harvest; and one, whatever its food, where they were
    /// fed too little to live on (`fed`). Each carcass counts as it would killed by itself
    /// ([`Self::carcass_kcal`]), as a family kills them through its week and not all on one day:
    /// counted by what is left of a heap of meat, it would kill twice as many to waste the half.
    fn kill_beasts(&mut self, ctx: &Ctx, id: PermanentId, fed: f64) {
        let (params, goods) = (ctx.params, &ctx.catalog.goods);
        let to_harvest = farm::Crops::of(ctx.catalog, params).map_or(365.0, |c| {
            farm::days_to_harvest(&c, self.fields_of(ctx.land, id), ctx.now.day_index())
        });
        let mut unfed = fed < beasts::LIVES_ON;
        let Some(x) = self.household(id) else {
            return;
        };
        let need = (x.members.len() as f64 * params.household.daily_kcal_per_person).max(1.0);
        let mut food = food_before_it_rots(x, goods, need) / need;
        loop {
            let Some(x) = self.household(id) else {
                return;
            };
            let hungry = food < to_harvest && food < beasts::KILL_BELOW_DAYS;
            if !(hungry || unfed) {
                return;
            }
            let smallest = herds(&x.stores, goods)
                .min_by(|a, b| a.1.meat.kg.total_cmp(&b.1.meat.kg).then(a.0.cmp(&b.0)));
            let Some((g, b, heads)) = smallest else {
                return;
            };
            let killed = beasts::killed_of(heads);
            food += killed * self.carcass_kcal(ctx.catalog, params, x, &b) / need;
            let mut n = self.kill(id, g, &b, killed);
            if hungry {
                n.killed_for_food = killed;
            } else {
                n.killed_unfed = killed;
            }
            self.beasts.add(&n);
            unfed = false;
        }
    }

    /// In autumn household `id` weighs whether the feed it holds, with the loads it can still bring
    /// home before December, will keep the beasts it has alive until the grass comes back; if not
    /// it kills one while they are fat, and looks again next week. Whether the feed is there is all
    /// it weighs: nobody tells it how many to keep.
    fn kill_for_winter(&mut self, ctx: &Ctx, id: PermanentId) {
        let (goods, date) = (&ctx.catalog.goods, ctx.now.date());
        let Some(x) = self.household(id) else {
            return;
        };
        let held: Vec<(usize, BeastDef, f64)> = herds(&x.stores, goods).collect();
        let Some(straw) = straw_good(ctx.catalog, ctx.params) else {
            return;
        };
        if held.is_empty() || !beasts::AUTUMN.contains(&date.month) {
            return;
        }
        let weeks = (MONTH_STARTS[11] - i64::from(date.day_of_year)).max(0) as f64 / 7.0;
        let kg = x.stores.get(straw).copied().unwrap_or(0.0)
            + weeks * beasts::LOADS_A_WEEK * ctx.params.household.carry_kg
            - beasts::ROOF_KEEP_KG;
        // What each kilogram a day they ask wants fed, to live and no more.
        let each = beasts::winter_feed(&beasts::winter_ahead(date.day_of_year), beasts::LIVES_ON);
        let over =
            asked_a_day(&x.stores, goods) - kg.max(0.0) * beasts::STRAW_WORTH / each.max(1e-9);
        if over <= 1e-9 {
            return;
        }
        let asks: Vec<f64> = held.iter().map(|(_, b, _)| b.feed_kg_day).collect();
        let Some((g, b, heads)) = beasts::too_many(&asks, over).map(|i| held[i]) else {
            return;
        };
        let killed = beasts::killed_of(heads);
        let mut n = self.kill(id, g, &b, killed);
        n.killed_for_winter = killed;
        self.beasts.add(&n);
    }

    /// Household `id` kills `killed` heads of its beast `g`: its meat and hides are the household's.
    /// Returns what they weigh.
    fn kill(&mut self, id: PermanentId, g: usize, b: &BeastDef, killed: f64) -> HerdCount {
        let (meat, hide) = (b.meat.kg * killed, b.hide.map_or(0.0, |y| y.kg * killed));
        if let Some(x) = self.household_mut(id) {
            book(x, Flow::Used, g, killed);
            if let Some(of) = b.meat.good {
                book(x, Flow::Got, of, meat);
            }
            if let Some(of) = b.hide.and_then(|y| y.good) {
                book(x, Flow::Got, of, hide);
            }
        }
        HerdCount {
            meat_kg: meat,
            hide_kg: hide,
            ..HerdCount::default()
        }
    }

    /// Whether household `x` has a finished home standing.
    fn home_stands(&self, ctx: &Ctx, x: &Household) -> bool {
        self.buildings_held(ctx.land, x.id)
            .any(|b| b.finished() && b.standing() && ctx.catalog.is_dwelling(&b.spec.program))
    }

    /// The feed household `x`, with `stores`, holds back or still wants for its beasts' winter: the
    /// good, how much of it fills them until the grass comes back with what its roof keeps, and
    /// what of that it lacks, kilograms. From [`beasts::HAY_FROM`] to the end of the winter; `None`
    /// in spring, without beasts, or without a home, as all it cuts then is for its roof.
    pub(super) fn hay_wanted(&self, ctx: &Ctx, x: &Household, stores: &[f64]) -> Option<Hay> {
        if ctx.params.band.beasts.is_empty() {
            return None;
        }
        let a_day = asked_a_day(stores, &ctx.catalog.goods);
        let date = ctx.now.date();
        if a_day <= 0.0
            || (date.month < beasts::HAY_FROM && beasts::open_share(date.month) >= 1.0)
            || !self.home_stands(ctx, x)
        {
            return None;
        }
        let good = straw_good(ctx.catalog, ctx.params)?;
        let feed_kg = a_day * beasts::winter_feed(&beasts::winter_ahead(date.day_of_year), 1.0);
        let keep_kg = feed_kg + beasts::ROOF_KEEP_KG;
        let short_kg = (keep_kg - stores.get(good).copied().unwrap_or(0.0)).max(0.0);
        Some(Hay {
            good,
            keep_kg,
            short_kg,
            short: (short_kg / feed_kg.max(1e-9)).min(1.0),
        })
    }

    /// The share of the care its beasts asked that household `x` gave them, 0 to 1, over the weeks
    /// of the season before the one just past, whose care is given in the week after it; all of it
    /// where no such week is counted yet.
    fn care_share(&self, ctx: &Ctx, x: &Household) -> f64 {
        let Some(def) = herd_activity(ctx.catalog) else {
            return 1.0;
        };
        let (days, hours) = x.tallies.this_season(ctx.now.day_index(), def);
        let asked = care_a_day(&x.stores, &ctx.catalog.goods) * (days - LOOK_DAYS) as f64;
        if asked <= 0.0 {
            return 1.0;
        }
        (hours / asked).clamp(0.0, 1.0)
    }

    /// The care household `hh`'s beasts are still owed: what they asked over the weeks counted in
    /// this season, less what its people gave, and never more than a week's. `None` where it has no
    /// beasts, or less is owed than the shortest turn at them. A season begins with nothing owed.
    pub(super) fn herd_facts(&self, ctx: &Ctx, hh: &Household) -> Option<HerdFacts> {
        if ctx.params.band.beasts.is_empty() {
            return None;
        }
        let a_day = care_a_day(&hh.stores, &ctx.catalog.goods);
        if a_day <= 0.0 {
            return None;
        }
        let def = herd_activity(ctx.catalog)?;
        let least = f64::from(ctx.catalog.activities[usize::from(def)].min_minutes) / 60.0;
        let (days, given) = hh.tallies.this_season(ctx.now.day_index(), def);
        let week = a_day * LOOK_DAYS as f64;
        let owed = (a_day * days as f64 - given).min(week);
        (owed >= least).then(|| HerdFacts {
            owed: owed / week,
            // Two days' care at a turn, for one of the household to give.
            turn_h: owed.min((2.0 * a_day).max(least)),
        })
    }

    /// What household `x`'s beasts among `stores` would feed it killed, kcal: each whole, one after
    /// another, its meat as far as its people eat it before it rots and dry one sitting's of the
    /// rest, if they know how. What a herd counts as wherever hunger, giving up or leaving is
    /// weighed.
    pub(super) fn herd_kcal(
        &self,
        catalog: &Catalog,
        params: &PeopleParams,
        x: &Household,
        stores: &[f64],
    ) -> f64 {
        if params.band.beasts.is_empty() {
            return 0.0;
        }
        herds(stores, &catalog.goods)
            .map(|(_, b, heads)| heads * self.carcass_kcal(catalog, params, x, &b))
            .sum()
    }

    /// What one beast of `b` feeds household `x` killed, kcal ([`Self::herd_kcal`]).
    pub(super) fn carcass_kcal(
        &self,
        catalog: &Catalog,
        params: &PeopleParams,
        x: &Household,
        b: &BeastDef,
    ) -> f64 {
        let goods = &catalog.goods;
        let Some((mi, meat)) = b.meat.good.and_then(|g| Some((g, goods.get(g)?))) else {
            return 0.0;
        };
        if meat.kcal_per_kg <= 0.0 {
            return 0.0;
        }
        let need = x.members.len() as f64 * params.household.daily_kcal_per_person;
        // The best way to keep it that one of them knows: how much of it a sitting takes, and what
        // a kilogram of it is worth kept.
        let kept = catalog
            .recipes
            .iter()
            .filter(|r| r.elapsed_days == 0.0 && r.max_units > 0.0)
            .filter_map(|r| {
                let &(_, per) = r.inputs.iter().find(|&&(g, a)| g == mi && a > 0.0)?;
                let out: f64 = r
                    .outputs
                    .iter()
                    .filter_map(|&(g, a)| Some((goods.get(g)?, a)))
                    .filter(|(d, _)| d.purpose == GoodUse::Food)
                    .map(|(d, a)| d.kcal_per_kg * a)
                    .sum();
                let knows = r
                    .technique
                    .is_none_or(|t| self.household_knows(&x.members, t));
                (out > 0.0 && r.inputs.len() == 1 && knows)
                    .then_some((r.max_units * per, out / per))
            })
            .max_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)));
        let (sitting, worth) = kept.unwrap_or((0.0, 0.0));
        let life = half_life(x, meat);
        let fresh = |kg: f64| {
            meat.kcal_per_kg * beasts::eaten_before_it_rots(kg, need / meat.kcal_per_kg, life)
        };
        let dried = sitting.min(b.meat.kg);
        // Kept, or eaten fresh, whichever feeds them more.
        (dried * worth + fresh(b.meat.kg - dried)).max(fresh(b.meat.kg))
    }

    /// Fills in what each beast household `hh` holds is worth to it, hours: what it would cost it
    /// to get the food the beast would give killed (slice B20d). What it gives alive is not
    /// counted, so a herd is worth no less than this.
    pub(super) fn price_beasts(
        &self,
        (catalog, params): (&Catalog, &PeopleParams),
        hh: &Household,
        costs: &mut [Option<f64>],
    ) {
        if params.band.beasts.is_empty() {
            return;
        }
        let Some(per_kcal) = value::hours_per_kcal(&catalog.goods, costs) else {
            return;
        };
        for (g, b, _) in herds(&hh.stores, &catalog.goods) {
            if let Some(c) = costs.get_mut(g) {
                *c = Some(per_kcal * self.carcass_kcal(catalog, params, hh, &b));
            }
        }
    }

    /// What household `x` has to live on with what its beasts would feed it killed, kcal: the food
    /// among `stores`, `food`, and its herd.
    pub(super) fn food_with_herd(
        &self,
        ctx: &Ctx,
        x: &Household,
        stores: &[f64],
        food: f64,
    ) -> f64 {
        food + self.herd_kcal(ctx.catalog, ctx.params, x, stores)
    }

    /// How many beasts of each kind households hold, by good, heads: the readings' count.
    pub fn beasts_held(&self, catalog: &Catalog) -> Vec<(usize, f64)> {
        let mut out: BTreeMap<usize, f64> = BTreeMap::new();
        for (_, x) in self.households.iter() {
            for (g, _, heads) in herds(&x.stores, &catalog.goods) {
                *out.entry(g).or_default() += heads;
            }
        }
        out.into_iter().collect()
    }

    /// The unfarmed ground settlement `id`'s herds graze, hectares, as last worked out for them;
    /// `None` where no herd has grazed since the world was opened.
    pub fn grazing_ha(&self, ctx: &Ctx, id: PermanentId) -> Option<f64> {
        self.pasture.open_ha(ctx).get(&id).copied()
    }

    /// The hours of care household `x` gave its beasts in the two seasons its tallies hold.
    pub fn herd_hours(&self, catalog: &Catalog, x: &Household, day: i64) -> f64 {
        herd_activity(catalog).map_or(0.0, |def| x.tallies.hours_at(day, def))
    }
}

impl HerdCount {
    /// Counts `more` with this.
    fn add(&mut self, more: &HerdCount) {
        self.weeks += more.weeks;
        self.short += more.short;
        self.wasting += more.wasting;
        self.crowded += more.crowded;
        for (v, m) in [
            (&mut self.asked_kg, more.asked_kg),
            (&mut self.grass_kg, more.grass_kg),
            (&mut self.straw_kg, more.straw_kg),
            (&mut self.born, more.born),
            (&mut self.died, more.died),
            (&mut self.killed_for_food, more.killed_for_food),
            (&mut self.killed_for_winter, more.killed_for_winter),
            (&mut self.killed_unfed, more.killed_unfed),
            (&mut self.milk_kg, more.milk_kg),
            (&mut self.wool_kg, more.wool_kg),
            (&mut self.meat_kg, more.meat_kg),
            (&mut self.hide_kg, more.hide_kg),
            (&mut self.dung_n_kg, more.dung_n_kg),
            (&mut self.care_asked_h, more.care_asked_h),
        ] {
            *v += m;
        }
    }
}

/// The activity that sees to beasts, if the content has one.
fn herd_activity(catalog: &Catalog) -> Option<u16> {
    let at = catalog
        .activities
        .iter()
        .position(|a| a.behavior == Behavior::Herd)?;
    u16::try_from(at).ok()
}

/// The good the grain's straw is kept as.
fn straw_good(catalog: &Catalog, params: &PeopleParams) -> Option<usize> {
    catalog.crops.get(params.farm.crop)?.straw.map(|(g, _)| g)
}

/// Books `amount` of good `g` into or out of the stores of `x`, as `flow` is.
fn book(x: &mut Household, flow: Flow, g: usize, amount: f64) {
    if amount <= 0.0 {
        return;
    }
    if let Some(s) = x.stores.get_mut(g) {
        *s += if flow.enters() { amount } else { -amount };
        x.flows.add(flow, g, amount);
    }
}

/// The food household `x` holds, kcal, of each what a household that eats `need` kcal a day would
/// get to eat before it is gone: fresh meat is not a month's food.
fn food_before_it_rots(x: &Household, goods: &[GoodDef], need: f64) -> f64 {
    x.stores
        .iter()
        .zip(goods)
        .filter(|(kg, d)| {
            **kg > 0.0 && d.purpose == GoodUse::Food && !d.kept_back() && d.kcal_per_kg > 0.0
        })
        .map(|(&kg, d)| {
            d.kcal_per_kg * beasts::eaten_before_it_rots(kg, need / d.kcal_per_kg, half_life(x, d))
        })
        .sum()
}
