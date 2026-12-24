//! What turns a household's or a works' machines: the power of its installations and of the
//! engines that burn a named fuel, the hands a machine needs at it, and how many powered tools a
//! household has a place for (M10a slices DR, DS and DT; M11a-c).

use civ_core::PermanentId;

use super::{Ctx, Population, gas};
use crate::make;
use crate::params::{Behavior, GoodDef, RecipeDef};
use crate::person::Household;

/// The kilowatts the installations `holder` owns deliver today (M10a slice DR; ADR-0033 §5):
/// the sum of their powers from the day's river. Nothing for a holder that owns none.
pub(crate) fn power_kw_of(ctx: &Ctx, holder: PermanentId) -> f64 {
    ctx.land
        .installations
        .iter()
        .enumerate()
        .filter(|(_, x)| x.owner == holder)
        .map(|(i, _)| ctx.land.installation_kw(ctx.land_params, i))
        .sum()
}

impl Population {
    /// The kilowatts of current `holder`'s whole dynamos give today from the shafts of the
    /// installations it owns (M11a, second part; ADR-0036 §2), a household's or a firm's, and of
    /// the engines that burn a named fuel it holds, for an evening's hours on the fuel it holds
    /// (M11b, first part; ADR-0036 §7).
    pub fn electric_kw(&self, ctx: &Ctx, holder: PermanentId) -> f64 {
        let stores = match self.household(holder) {
            Some(h) => h.stores.as_slice(),
            None => match self.firm(holder) {
                Some(f) => f.stores.as_slice(),
                None => return 0.0,
            },
        };
        let shaft =
            power_kw_of(ctx, holder) + engine_kw(&ctx.catalog.goods, stores, gas::GAS_EVENING_H).0;
        make::dynamo_kw(&ctx.catalog.goods, stores, shaft)
    }
}

/// The shaft kilowatts the engines that burn a named fuel in `stores` give for `hours` (M11b,
/// first part; ADR-0036 §7: an engine set where power is used is a drive as a wheel is), and the
/// kilograms of each fuel that takes: each whole engine, in the catalogue's order, gives its
/// rating for as long as the fuel left lasts at its efficiency (research 07-06 §2.3: 3.6 /
/// (MJ η) kg a kWh). An engine that burns any fuel by its heat is set at a pit, not here.
pub(crate) fn engine_kw(goods: &[GoodDef], stores: &[f64], hours: f64) -> (f64, Vec<(usize, f64)>) {
    engine_work(goods, stores, f64::INFINITY, hours)
}

/// As [`engine_kw`], giving no more than `want_kwh` of shaft work over the `hours`.
pub(crate) fn engine_work(
    goods: &[GoodDef],
    stores: &[f64],
    want_kwh: f64,
    hours: f64,
) -> (f64, Vec<(usize, f64)>) {
    let hours = hours.max(1e-9);
    let mut want = want_kwh.max(0.0);
    let mut burned: Vec<(usize, f64)> = Vec::new();
    let mut kwh = 0.0;
    for d in goods.iter().enumerate() {
        let (g, d) = d;
        let Some(p) = d
            .power
            .filter(|p| p.source == crate::params::PowerSource::Fuel)
        else {
            continue;
        };
        let Some(f) = p.fuel else {
            continue;
        };
        let whole = (stores.get(g).copied().unwrap_or(0.0) + 1e-9)
            .floor()
            .max(0.0);
        let mj = goods
            .get(f)
            .and_then(|x| x.fuel)
            .map_or(0.0, |x| x.mj_per_kg);
        if whole <= 0.0 || mj <= 0.0 || want <= 0.0 {
            continue;
        }
        let used: f64 = burned.iter().filter(|b| b.0 == f).map(|b| b.1).sum();
        let held = (stores.get(f).copied().unwrap_or(0.0) - used).max(0.0);
        let give = (whole * p.rated_kw * hours)
            .min(held * mj * p.efficiency / 3.6)
            .min(want);
        if give <= 0.0 {
            continue;
        }
        burned.push((f, civ_land::power::fuel_kg(give, mj, p.efficiency)));
        kwh += give;
        want -= give;
    }
    (kwh / hours, burned)
}

/// The units of `recipe`, of `units` a session of `hours` would make, that the power of
/// `holder`'s installations covers: a powered recipe makes no more than they deliver over the
/// session (M10a slice DR; ADR-0033 §5).
pub(crate) fn units_by_power(
    ctx: &Ctx,
    holder: PermanentId,
    recipe: &RecipeDef,
    hours: f64,
    units: f64,
) -> f64 {
    if recipe.kwh_per_unit > 0.0 {
        units.min(power_kw_of(ctx, holder) * hours / recipe.kwh_per_unit)
    } else {
        units
    }
}

/// The crew recipe `recipe`'s tools need: the most hands any of them wants at it together (M10a
/// slice DT; ADR-0033 §8), 1 for a recipe of hand tools.
pub(crate) fn crew_of(goods: &[GoodDef], recipe: &RecipeDef) -> u8 {
    recipe
        .tools
        .iter()
        .filter_map(|&t| goods.get(t)?.tool.as_ref().map(|x| x.crew))
        .max()
        .unwrap_or(1)
        .max(1)
}

impl Population {
    /// Caps household `hh`'s want of each powered tool at the places it has to set one: a wheel
    /// at the installations it owns whose headraces are dug (M10a slice DR), an engine at the pits
    /// it has chosen to set one at (M10a slice DS, fourth part), and a dynamo at those
    /// installations where its household `knows` a way of making one (M11a). A wheel, an engine or
    /// a dynamo is wanted only where one can be set. Where it has no installation ready, an
    /// engine that burns a named fuel turns a dynamo instead (M11b, first part): it is wanted by
    /// a household that knows a way of making it and a dynamo and holds its fuel, and a dynamo by
    /// one that holds such an engine whole. A destructor's refuse is at hand where its polity's
    /// open tip holds some (ADR-0038 §5). A telegraph instrument (M11c) is wanted, one, by a
    /// household that knows a way of making it, where someone of it can write and someone of
    /// another settlement knows the technique of a recipe making it, a far office to be.
    pub(crate) fn cap_power_wants(
        &self,
        ctx: &Ctx,
        hh: &Household,
        knows: &dyn Fn(usize) -> bool,
        wants: &mut [f64],
    ) {
        use crate::params::PowerSource;
        let holder = hh.id;
        let goods = &ctx.catalog.goods;
        let recipe_known = |g: usize| {
            ctx.catalog
                .recipes
                .iter()
                .any(|r| r.outputs.iter().any(|&(o, _)| o == g) && r.technique.is_some_and(knows))
        };
        let whole = |g: usize| hh.stores.get(g).copied().unwrap_or(0.0) >= 1.0 - 1e-9;
        let sites = std::cell::OnceCell::new();
        let sites = || {
            *sites.get_or_init(|| {
                ctx.land
                    .installations
                    .iter()
                    .enumerate()
                    .filter(|&(i, x)| x.owner == holder && ctx.land.installation_ready(i))
                    .count()
            })
        };
        let pits = || {
            ctx.land
                .engines
                .iter()
                .filter(|e| e.owner == holder)
                .count()
        };
        // An engine that burns a named fuel, held whole, to turn a dynamo.
        let named_engine = || {
            goods.iter().enumerate().any(|(g, d)| {
                d.power
                    .is_some_and(|p| p.source == PowerSource::Fuel && p.fuel.is_some())
                    && whole(g)
            })
        };
        let dynamo_known = || {
            goods.iter().enumerate().any(|(g, d)| {
                d.power.is_some_and(|p| p.source == PowerSource::Shaft) && recipe_known(g)
            })
        };
        for (g, want) in wants.iter_mut().enumerate() {
            // Capping takes nothing from a good not wanted: it is not weighed.
            if *want <= 0.0 {
                continue;
            }
            let Some(d) = goods.get(g) else {
                continue;
            };
            if d.telegraph.is_some() && d.power.is_none() {
                *want = want.min(f64::from(u8::from(
                    self.wants_instrument(ctx, hh, g, knows),
                )));
                continue;
            }
            let Some(p) = d.power.as_ref() else {
                continue;
            };
            let n = match (p.source, p.fuel) {
                (PowerSource::Water, _) => sites(),
                (PowerSource::Fuel, None) => pits(),
                (PowerSource::Fuel, Some(fuel)) => usize::from(
                    sites() == 0
                        && recipe_known(g)
                        && dynamo_known()
                        && (hh.stores.get(fuel).copied().unwrap_or(0.0) > 0.0
                            || self.refuse_at_hand(ctx, hh, fuel)),
                ),
                (PowerSource::Shaft, _) if recipe_known(g) => {
                    sites().max(usize::from(named_engine()))
                }
                (PowerSource::Shaft, _) => 0,
            };
            *want = want.min(n as f64);
        }
    }

    /// Whether household `hh` wants telegraph instrument `g` (M11c): it knows a way of making it,
    /// someone of it can write, and someone of another settlement knows the technique of a
    /// recipe making it.
    fn wants_instrument(
        &self,
        ctx: &Ctx,
        hh: &Household,
        g: usize,
        knows: &dyn Fn(usize) -> bool,
    ) -> bool {
        let Some(home) = hh.settlement else {
            return false;
        };
        let Some(writing) = Self::letter_technique(ctx.catalog, Behavior::Write) else {
            return false;
        };
        let techniques: Vec<usize> = ctx
            .catalog
            .recipes
            .iter()
            .filter(|r| r.outputs.iter().any(|&(o, _)| o == g))
            .filter_map(|r| r.technique)
            .collect();
        if techniques.is_empty() || !techniques.iter().any(|&t| knows(t)) || !knows(writing) {
            return false;
        }
        self.households
            .iter()
            .map(|(_, y)| y)
            .filter(|y| y.settlement.is_some_and(|s| s != home))
            .flat_map(|y| y.members.iter())
            .any(|&m| {
                self.person(m)
                    .is_some_and(|q| techniques.iter().any(|&t| q.knows(t)))
            })
    }
}
