//! Homes made of what they are designed in (slice B27; breadth-first brief §2, item 13): what the
//! goods a design names would cost a household in hours, so that it designs in tile or brick only
//! where it can come by them and thinks them worth it; what it must make toward the building it
//! works on; and the fallback to what is at hand, so that nobody goes without a roof for want of
//! them.
//!
//! Buildings begun before the slice name their covering and are charged their program's own
//! materials all the same ([`build::names_its_materials`]): none of this touches them.

use super::ways::Ways;
use super::*;
use crate::build::{Beyond, FireDesign, Shape};
use crate::params::RecipeDef;
use civ_grammar::GroupKind;
use civ_land::GroupState;

/// The share of a covering lost from which a roof counts as gone (a design prior): a household does
/// not wait for its material under one, as it may under a leak.
const ROOF_GONE: f32 = 0.5;
/// Days a household waits for goods its building names that it cannot come by now, before it makes
/// do with what is at hand (a design prior): a neighbour who offers none tonight may tomorrow. And
/// the days it gives a roof that is gone to be laid again in them where it can come by them.
const GOODS_WAIT_DAYS: f64 = 30.0;
/// Days a roof may leak while its household could come by what it is laid in and has not laid it,
/// before it makes do with what is at hand (a design prior): half a year.
const LEAK_WAIT_DAYS: f64 = 182.0;

/// What a building's work asks to be made ([`Population::making_for`]).
#[derive(Debug, Default)]
pub(super) struct Making {
    /// The goods short for it that its household makes, by index.
    pub goods: Vec<usize>,
    /// Hours of making them.
    pub hours: f64,
}

/// A building under way made another way ([`recast`]): the stage it is then at, the hours done on
/// that stage, and what is taken back out of it, kilograms by good.
#[derive(Debug, PartialEq)]
struct Recast {
    stage: u8,
    work_h: f32,
    back: Vec<(usize, f64)>,
}

/// Building at stage `stage`, `work_h` hours into it, of stages `old` made of goods `old_of`,
/// built instead as `new` of goods `new_of`: it goes back to its first stage begun whose
/// materials differ, and what was built in from there, material and hours, is built in again as
/// far as it goes. What does not go in comes back: nothing is made or lost.
fn recast(
    (stage, work_h): (u8, f32),
    (old, old_of): (&[StageNeeds], &[usize]),
    (new, new_of): (&[StageNeeds], &[usize]),
) -> Recast {
    let at = usize::from(stage);
    let share_at = |i: usize| {
        if i < at {
            1.0
        } else {
            old.get(i).map_or(0.0, |s| {
                (f64::from(work_h) / s.labour_h.max(1e-9)).clamp(0.0, 1.0)
            })
        }
    };
    let by_good = |s: &StageNeeds, of: &[usize]| {
        let mut kg: BTreeMap<usize, f64> = BTreeMap::new();
        for (slot, &m) in s.materials_kg.iter().enumerate() {
            if let Some(&g) = of.get(slot).filter(|_| m > 0.0) {
                *kg.entry(g).or_default() += m;
            }
        }
        kg
    };
    let begun = |i: usize| i < at || work_h > 0.0;
    let first = (0..=at.min(old.len().saturating_sub(1))).find(|&i| {
        begun(i)
            && new
                .get(i)
                .is_some_and(|n| by_good(&old[i], old_of) != by_good(n, new_of))
    });
    let Some(first) = first.filter(|_| at < old.len()) else {
        return Recast {
            stage,
            work_h,
            back: Vec::new(),
        };
    };
    let (mut kg, mut hours): (BTreeMap<usize, f64>, f64) = (BTreeMap::new(), 0.0);
    for (i, s) in old.iter().enumerate().take(at + 1).skip(first) {
        let share = share_at(i);
        hours += s.labour_h * share;
        for (g, m) in by_good(s, old_of) {
            *kg.entry(g).or_default() += m * share;
        }
    }
    let (mut now_at, mut done_h) = (first, 0.0);
    while let Some(s) = new.get(now_at).filter(|_| now_at <= at) {
        let needs = by_good(s, new_of);
        let mut share = if s.labour_h > 0.0 {
            (hours / s.labour_h).min(1.0)
        } else {
            1.0
        };
        for (g, m) in &needs {
            share = share.min(kg.get(g).copied().unwrap_or(0.0) / m);
        }
        for (g, m) in &needs {
            if let Some(k) = kg.get_mut(g) {
                *k = (*k - m * share).max(0.0);
            }
        }
        hours -= s.labour_h * share;
        // Never past where it stood: a stage as good as whole is the next one's beginning.
        if share < 1.0 - 1e-9 || now_at == at {
            done_h = s.labour_h * share;
            break;
        }
        now_at += 1;
    }
    Recast {
        stage: now_at as u8,
        work_h: done_h as f32,
        back: kg.into_iter().filter(|&(_, k)| k > 1e-9).collect(),
    }
}

/// Days from `then` to `now`.
fn days_since(now: SimTime, then: SimTime) -> f64 {
    (now.minutes() - then.minutes()) as f64 / 1440.0
}

/// Whether group `c` is a roof's covering.
fn is_covering(c: &civ_land::GroupCondition) -> bool {
    GroupKind::of_group(c.group) == Some(GroupKind::Covering)
}

/// The share of covering `c` that is gone.
fn roof_lost(c: &civ_land::GroupCondition) -> f64 {
    if c.state == GroupState::Failed {
        1.0
    } else {
        f64::from(c.loss)
    }
}

impl Population {
    /// Whether good `g` is made and not gathered: a recipe makes it and no place on the land gives
    /// it.
    fn is_worked(ctx: &Ctx, g: usize) -> bool {
        ctx.catalog
            .recipes
            .iter()
            .any(|r| r.outputs.iter().any(|&(o, _)| o == g))
            && !ctx.land_params.resources.iter().any(|r| r.good == g)
    }

    /// Whether the roof of building `b` is of tile as it is charged ([`build::tiled`]): what a fire,
    /// those who saw it and a law on roofs find on it, whatever its design names.
    pub(super) fn roofed_in_tile(ctx: &Ctx, b: &Building) -> bool {
        ctx.catalog
            .building_index(&b.spec.program)
            .and_then(|d| ctx.catalog.buildings.get(d))
            .is_some_and(|d| build::tiled(&b.spec, d))
    }

    /// What of good `g` household `hh`'s neighbours of its settlement offer now (households and
    /// open workshops): kilograms, and the fewest hours of its own a kilogram would cost it.
    fn offered_here(
        &self,
        hh: &Household,
        g: usize,
        costs: &dyn Fn() -> Vec<Option<f64>>,
    ) -> Option<(f64, f64)> {
        let s = hh.settlement?;
        let rows: Vec<crate::market::Offer> = self
            .households_in(s)
            .filter(|x| x.id != hh.id)
            .flat_map(|x| x.offers.iter())
            .chain(
                self.firms
                    .iter()
                    .filter(|f| f.is_open() && f.settlement == Some(s) && f.owner != hh.id)
                    .flat_map(|f| f.offers.iter()),
            )
            .filter(|o| usize::from(o.good) == g && o.units > 0.0 && o.price > 0.0)
            .copied()
            .collect();
        if rows.is_empty() {
            return None;
        }
        let costs = costs();
        let least = rows
            .iter()
            .filter_map(|o| {
                let c = costs.get(usize::from(o.payment)).copied().flatten()?;
                Some(f64::from(o.price) * c)
            })
            .reduce(f64::min)?;
        Some((rows.iter().map(|o| f64::from(o.units)).sum(), least))
    }

    /// Hours of its own work household `hh`, holding `stores`, would give to come by `kg`
    /// kilograms of good `g` beyond what it holds, `depth` steps of making back at most: cutting,
    /// digging or gathering a raw good and bringing it home, as every home's materials are
    /// reckoned ([`build::HAUL_H_PER_LOAD`]) unless it knows where to dig it
    /// ([`Self::dug_load_h`]); a worked one bought of a neighbour who offers it, or
    /// made by a way it can work, with all that takes and the tool for it. `None` where it can do
    /// neither.
    fn come_by_h(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        (g, kg): (usize, f64),
        depth: u32,
    ) -> Option<f64> {
        let held = stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let short = kg - held;
        if short <= civ_land::MATERIAL_SLACK_KG {
            return Some(0.0);
        }
        let haul = |kg: f64| kg / ctx.params.household.carry_kg.max(1e-6) * build::HAUL_H_PER_LOAD;
        if !Self::is_worked(ctx, g) {
            let dug = self.dug_load_h(ctx, hh, g);
            return Some(haul(short) * dug.map_or(1.0, |h| h / build::HAUL_H_PER_LOAD));
        }
        let own = std::cell::OnceCell::new();
        let costs = || own.get_or_init(|| self.own_costs_of(ctx, hh)).clone();
        let made = self.make_h(ctx, hh, stores, (g, short), depth, &costs);
        let Some((offered, price_h)) = self.offered_here(hh, g, &costs) else {
            return made;
        };
        let bought = offered.min(short);
        let buying = bought * price_h + haul(bought);
        match made {
            Some(made) => Some(made.min(buying + made * (1.0 - bought / short))),
            None => (offered >= short).then_some(buying),
        }
    }

    /// Hours a load of good `g` takes household `hh` from the deposit of it its settlement knows
    /// that gives it cheapest: a session of digging it, at least the shortest one digs for, and
    /// the walk there and back ([`Population::dug_h`]). `None` where it knows no deposit of it.
    fn dug_load_h(&self, ctx: &Ctx, hh: &Household, g: usize) -> Option<f64> {
        let load = ctx.params.household.carry_kg.max(1e-6);
        let least_h = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Dig && a.digs == Some(g))
            .map(|a| f64::from(a.min_minutes) / 60.0)?;
        self.dug_h(ctx, hh, g, least_h / load).map(|h| h * load)
    }

    /// Hours household `hh`, holding `stores`, would take to make `kg` kilograms of worked good `g`
    /// itself ([`Self::come_by_h`]), a session's setting up each time.
    fn make_h(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        (g, kg): (usize, f64),
        depth: u32,
        costs: &dyn Fn() -> Vec<Option<f64>>,
    ) -> Option<f64> {
        let catalog = ctx.catalog;
        let back = depth.checked_sub(1)?;
        let lookup = make::Lookup::of(catalog);
        let weigh = Ways::new(self, ctx, hh, stores, costs);
        let (r, per) = market::way_to_material(catalog, &lookup, (g, kg), &weigh)?;
        let r = &catalog.recipes[r];
        let units = kg / per.max(1e-9);
        let (sessions, mut hours) = Self::sessions_for(catalog, r, units, &weigh)?;
        for &(i, a) in &r.inputs {
            hours += self.come_by_h(ctx, hh, stores, (i, a * units), back)?;
        }
        for &(i, a) in &r.session_inputs {
            hours += self.come_by_h(ctx, hh, stores, (i, a * sessions), back)?;
        }
        for &t in &r.tools {
            let whole = make::serving(&catalog.goods, t)
                .map(|s| stores.get(s).copied().unwrap_or(0.0))
                .fold(0.0, f64::max);
            if whole < decide::MIN_TOOL {
                hours += self.make_h(ctx, hh, stores, (t, 1.0), back, costs)?;
            }
        }
        Some(hours)
    }

    /// The sessions `units` of recipe `r` are made in, the longest its activity allows, and the
    /// hours they take, by the best of the household who know its technique at their own pace
    /// ([`Ways::speed`], as every way of making is weighed); `None` for a recipe nobody works or
    /// none of them knows, or of which they would make none in a session.
    fn sessions_for(
        catalog: &crate::params::Catalog,
        r: &RecipeDef,
        units: f64,
        weigh: &Ways<'_, '_>,
    ) -> Option<(f64, f64)> {
        let speed = weigh.speed(r)?;
        let longest = catalog
            .activities
            .iter()
            .filter(|a| {
                a.recipe
                    .and_then(|i| catalog.recipes.get(i))
                    .is_some_and(|x| std::ptr::eq(x, r))
            })
            .map(|a| f64::from(a.max_minutes))
            .fold(0.0, f64::max);
        let most = make::units_in(r, longest, speed);
        // A thing longer to make than a session is made over several, and set up once.
        (longest > 0.0 && (most > 0.0 || r.session_h <= 0.0)).then(|| {
            let sessions = if most > 0.0 {
                (units / most).ceil()
            } else {
                1.0
            };
            (
                sessions,
                (units * r.unit_h + sessions * r.session_h) / speed,
            )
        })
    }

    /// Hours household `hh`, holding `stores`, would give to building `spec` of program `def`
    /// until its roof is on: laying it, and coming by all it is made of ([`Self::come_by_h`]). `None` where some of
    /// that is beyond it.
    pub(super) fn design_h(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        spec: &BuildingSpec,
        def: &crate::params::BuildingDef,
    ) -> Option<f64> {
        let stages = build::stage_needs(spec, def)?;
        self.left_h(ctx, hh, stores, (spec, def), &HomeWork::begin(stages))
    }

    /// Hours household `hh`, holding `stores`, would still give to `work` on a building of design
    /// `spec` of program `def` until its roof is on.
    fn left_h(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        (spec, def): (&BuildingSpec, &crate::params::BuildingDef),
        work: &HomeWork,
    ) -> Option<f64> {
        let of = build::materials_of(spec, def, &ctx.catalog.goods);
        let mut kg: BTreeMap<usize, f64> = BTreeMap::new();
        for (slot, m) in work.materials_left(Stage::Roof).into_iter().enumerate() {
            if let Some(&g) = of.get(slot).filter(|_| m > 0.0) {
                *kg.entry(g).or_default() += m;
            }
        }
        let mut hours = work.hours_left(Stage::Roof);
        for need in kg {
            hours += self.come_by_h(ctx, hh, stores, need, market::MATERIAL_DEPTH)?;
        }
        Some(hours)
    }

    /// What of a design of `shape` of program `def` as wary of fire as `fire` is beyond household
    /// `hh`, holding `stores` (slice B27, "the choice must know its price"): a tile roof or a mass
    /// wall it knows how to make and cannot come by; one its building would no longer be roofed in
    /// `time_h` hours with; or one that asks more hours over the plain home than its fear is worth
    /// to it. A builder made `caution` times as wary gives up to that many times the plain home's
    /// hours to one that does not burn (a design prior, as caution itself is). The best kind of
    /// wall within its means is the one it builds.
    pub(super) fn beyond_means(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        (def, shape): (&crate::params::BuildingDef, Shape),
        fire: FireDesign,
        time_h: f64,
    ) -> Beyond {
        let mut beyond = Beyond::default();
        let tile = fire.caution_thatch > 1.0 && fire.knows_firing;
        let walls = fire.caution_wattle > 1.0 && (1..=3).any(|k| fire.knows_wall(k));
        if !(tile || walls) {
            return beyond;
        }
        let priced = |fire: FireDesign, beyond: Beyond| {
            let goods = &ctx.catalog.goods;
            let spec = build::design_within(
                def,
                goods,
                shape,
                (0.0, 0.0),
                None,
                1.0,
                None,
                Some(fire),
                beyond,
            )?;
            self.design_h(ctx, hh, stores, &spec, def)
        };
        let unafraid = FireDesign {
            caution_thatch: 1.0,
            caution_wattle: 1.0,
            ..fire
        };
        let none = Beyond {
            tile: true,
            walls: [true; 3],
        };
        let Some(plain_h) = priced(unafraid, none) else {
            return none;
        };
        let worth = |hours: Option<f64>, over: f64, caution: f64| {
            hours.filter(|&h| h <= time_h && h - over <= (caution - 1.0) * plain_h)
        };
        let mut so_far = plain_h;
        if tile {
            let roofed = FireDesign {
                caution_wattle: 1.0,
                ..fire
            };
            match worth(
                priced(roofed, Beyond::default()),
                so_far,
                fire.caution_thatch,
            ) {
                Some(h) => so_far = h,
                None => beyond.tile = true,
            }
        }
        if walls {
            for kind in [3u8, 2, 1] {
                if !fire.knows_wall(kind) {
                    continue;
                }
                // Stone lies where it lies: walls of it wait for someone to have found some.
                if kind == 1 && !self.has_or_knows_stone(ctx, hh, stores) {
                    beyond.walls[0] = true;
                    continue;
                }
                let mut only = beyond;
                only.walls = [1, 2, 3].map(|k| k != kind);
                if worth(priced(fire, only), so_far, fire.caution_wattle).is_some() {
                    break;
                }
                beyond.walls[usize::from(kind) - 1] = true;
            }
        }
        beyond
    }

    /// Whether household `hh`, holding `stores`, has stone or knows where some lies: a patch it has
    /// worked, or a deposit its settlement knows.
    fn has_or_knows_stone(&self, ctx: &Ctx, hh: &Household, stores: &[f64]) -> bool {
        let Some(g) = ctx.catalog.good_index(build::WALL_GOODS[0]) else {
            return false;
        };
        stores.get(g).is_some_and(|&kg| kg > 0.0)
            || hh.known.iter().any(|k| {
                ctx.land_params
                    .resources
                    .get(usize::from(k.resource))
                    .is_some_and(|r| r.good == g)
            })
            || hh.settlement.is_some_and(|s| {
                ctx.land
                    .deposits
                    .iter()
                    .any(|d| usize::from(d.body.good) == g && self.knows_deposit(s, d.id))
            })
    }

    /// Hours more building `spec` of program `def` takes household `hh`, holding `stores`, for the
    /// goods it names than it would made in its program's own; 0 for one that names none.
    pub(super) fn named_extra_h(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        spec: &BuildingSpec,
        def: &crate::params::BuildingDef,
    ) -> f64 {
        let Some(plain) = build::at_hand(spec, def, &ctx.catalog.goods, true, true) else {
            return 0.0;
        };
        match (
            self.design_h(ctx, hh, stores, spec, def),
            self.design_h(ctx, hh, stores, &plain, def),
        ) {
            (Some(named), Some(plain)) => (named - plain).max(0.0),
            _ => 0.0,
        }
    }

    /// What of the goods `need` says its building is short of (kilograms by good) household `hh`,
    /// holding `stores`, makes itself, by the way it would: what those are made of is added to
    /// `need`, and their fuel beyond its hearth's keep to `fuel`, as many steps back as it keeps
    /// materials. Nothing for a building of raw goods alone.
    pub(super) fn making_for(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        need: &mut [f64],
        fuel: &mut [f64],
        beyond_hearth: &dyn Fn(usize) -> f64,
    ) -> Making {
        let catalog = ctx.catalog;
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let mut out = Making::default();
        let mut short: Vec<(usize, f64)> = need
            .iter()
            .enumerate()
            .filter(|&(g, &kg)| kg > 0.0 && Self::is_worked(ctx, g))
            .map(|(g, &kg)| (g, kg))
            .collect();
        if short.is_empty() {
            return out;
        }
        let own = std::cell::OnceCell::new();
        let costs = || own.get_or_init(|| self.own_costs_of(ctx, hh)).clone();
        let lookup = make::Lookup::of(catalog);
        let weigh = Ways::new(self, ctx, hh, stores, &costs);
        for _ in 0..market::MATERIAL_DEPTH {
            let mut next = Vec::new();
            for (g, kg) in short {
                let Some((r, per)) = market::way_to_material(catalog, &lookup, (g, kg), &weigh)
                else {
                    continue;
                };
                let r = &catalog.recipes[r];
                let units = kg / per.max(1e-9);
                let Some((sessions, hours)) = Self::sessions_for(catalog, r, units, &weigh) else {
                    continue;
                };
                if !out.goods.contains(&g) {
                    out.goods.push(g);
                }
                out.hours += hours;
                let inputs = r
                    .inputs
                    .iter()
                    .map(|&(i, a)| (i, a * units))
                    .chain(r.session_inputs.iter().map(|&(i, a)| (i, a * sessions)));
                for (i, a) in inputs {
                    if catalog
                        .goods
                        .get(i)
                        .is_some_and(|d| d.purpose == GoodUse::Fuel)
                    {
                        if let Some(f) = fuel.get_mut(i) {
                            *f += (a - beyond_hearth(i)).max(0.0);
                        }
                        continue;
                    }
                    let lacks = (a - held(i)).max(0.0);
                    if lacks > 0.0
                        && let Some(n) = need.get_mut(i)
                    {
                        *n += lacks;
                        if Self::is_worked(ctx, i) {
                            next.push((i, lacks));
                        }
                    }
                }
            }
            short = next;
            if short.is_empty() {
                break;
            }
        }
        out
    }

    /// The worked goods household `hh`, holding `stores`, is short of for a building of its that
    /// names its materials, under way or to be mended, kilograms by good: kept and bought toward it
    /// as what a tool is made of is.
    pub(super) fn short_for_building(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
    ) -> Vec<(usize, f64)> {
        let catalog = ctx.catalog;
        let mut out = Vec::new();
        for b in ctx.land.buildings.iter().filter(|b| b.household == hh.id) {
            let Some(def) = catalog
                .building_index(&b.spec.program)
                .and_then(|i| catalog.buildings.get(i))
                .filter(|d| build::names_its_materials(&b.spec, d))
            else {
                continue;
            };
            let work = if b.finished() {
                condition::repair_of(b, &def.upkeep).and_then(|r| {
                    let e = civ_grammar::expand(&b.spec, &def.rules).ok()?;
                    let needs = condition::mend_needs(&e, r.group, f64::from(r.share))?;
                    Some(HomeWork::mend(needs, f64::from(r.work_h)))
                })
            } else {
                build::stage_needs(&b.spec, def).map(|stages| HomeWork::of(b, stages))
            };
            let Some(work) = work else {
                continue;
            };
            let of = build::materials_of(&b.spec, def, &catalog.goods);
            let need = work.need_by_good(&of, Stage::Finish, stores, catalog.goods.len());
            out.extend(
                need.into_iter()
                    .enumerate()
                    .filter(|&(g, kg)| kg > 0.0 && Self::is_worked(ctx, g)),
            );
        }
        out
    }

    /// The home household `hh`, holding `stores`, would build in place of `chosen`, a first home of
    /// a program that has no form that does not burn (a hut), if its settlement has lost homes to
    /// fire under thatch and it knows how to answer it (slice B27): the framed house that takes
    /// fewest hours under a roof of tile, of those with room for what `need` asks as `chosen` has.
    /// Weighed as a tile roof itself is ([`Self::beyond_means`]): it can come by the tile, would be
    /// under it within `time_h` hours, and gives no more hours over `chosen` than its caution less
    /// one times those of `chosen`. `None` where any of that fails: it builds as before.
    pub(super) fn unburnt_home(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &dyn Fn() -> Vec<f64>,
        (chosen, programs, need): ((usize, Shape), &[usize], &build::HomeNeed),
        time_h: f64,
    ) -> Option<(usize, Shape)> {
        let catalog = ctx.catalog;
        if !matches!(chosen.1, Shape::Round { .. }) {
            return None;
        }
        let caution = self.fire_caution_thatch(hh.settlement, ctx.now, &ctx.params.build.caution);
        if caution <= 1.0
            || !catalog
                .technique_index("core:technique/firing")
                .is_some_and(|t| self.household_knows(&hh.members, t))
        {
            return None;
        }
        let framed = build::framed_alternatives(
            &catalog.buildings,
            programs,
            need,
            chosen,
            ctx.params.household.carry_kg,
        );
        if framed.is_empty() {
            return None;
        }
        let stores = stores();
        let fire = FireDesign {
            caution_thatch: caution,
            caution_wattle: 1.0,
            knows_firing: true,
            ..FireDesign::default()
        };
        let hours = |(p, shape): (usize, Shape)| {
            let def = &catalog.buildings[p];
            let spec = build::design_cautious(
                def,
                &catalog.goods,
                shape,
                (0.0, 0.0),
                None,
                1.0,
                None,
                Some(fire),
            )?;
            self.design_h(ctx, hh, &stores, &spec, def)
        };
        let plain_h = hours(chosen)?;
        framed
            .into_iter()
            .filter(|&(p, shape)| {
                let def = &catalog.buildings[p];
                !self
                    .beyond_means(ctx, hh, &stores, (def, shape), fire, time_h)
                    .tile
            })
            .filter_map(|c| Some((hours(c)?, c)))
            .filter(|&(h, _)| h - plain_h <= (caution - 1.0) * plain_h)
            .reduce(|a, b| if b.0 < a.0 { b } else { a })
            .map(|(_, c)| c)
    }

    /// Each midnight, the buildings made of goods their design names (slice B27) that cannot be
    /// had in time are made in what is at hand instead, so that nobody goes without a roof for
    /// want of brick or tile: one under way whose household has waited for them in vain, or could
    /// not be under its roof by the day it wants it with what is left to do; and a standing roof
    /// that leaks or is gone, whose material does not come. What was laid of them comes back to
    /// the household.
    pub(super) fn homes_at_hand(&mut self, ctx: &mut Ctx) {
        for i in 0..ctx.land.buildings.len() {
            let b = &ctx.land.buildings[i];
            // Most buildings name nothing: a glance at each.
            if b.spec.params[civ_grammar::frame_params::NAMED] != 1 || b.polity.is_some() {
                continue;
            }
            if b.finished() {
                self.roof_at_hand(ctx, i);
            } else {
                self.home_at_hand(ctx, i);
            }
        }
    }

    /// The building under way at index `i` made in what is at hand, if it must be
    /// ([`Self::homes_at_hand`]): its roof alone, else its walls alone, else both, the first of
    /// these that can be done in time, or the one that takes least where none can. Goods it cannot
    /// come by tonight it waits for [`GOODS_WAIT_DAYS`] of the stage under way, while the plainer
    /// house would still be roofed in half the time left, as any home's size is judged
    /// ([`build::HOUSE_TIME_SHARE`]).
    fn home_at_hand(&mut self, ctx: &mut Ctx, i: usize) {
        let (catalog, now) = (ctx.catalog, ctx.now);
        let b = ctx.land.buildings[i].clone();
        let Some(def) = catalog
            .building_index(&b.spec.program)
            .and_then(|d| catalog.buildings.get(d))
            .filter(|d| build::names_its_materials(&b.spec, d))
        else {
            return;
        };
        let at = usize::from(b.stage);
        if at > Stage::Roof.index() {
            return;
        }
        let Some(hh) = self.household(b.household).cloned() else {
            return;
        };
        let Some(old) = build::stage_needs(&b.spec, def) else {
            return;
        };
        let stores = stores_now(&hh, now, ctx.params, &catalog.goods);
        let deadline = build::roof_deadline(b.started.day_index(), def.roof_by_day);
        let days = (deadline - now.day_index()).max(1) as f64;
        let can_h =
            self.labour_per_day(&hh.members, now, ctx.params) * build::BUILD_LABOUR_SHARE * days;
        let work = HomeWork::of(&b, old.clone());
        let left = self.left_h(ctx, &hh, &stores, (&b.spec, def), &work);
        if left.is_some_and(|h| h <= can_h) {
            return;
        }
        let waited = days_since(now, b.stage_since);
        let old_of = build::materials_of(&b.spec, def, &catalog.goods).into_owned();
        let mut best: Option<(f64, BuildingSpec, Recast)> = None;
        for (roof, walls) in [(true, false), (false, true), (true, true)] {
            if walls && at > Stage::Walls.index() {
                continue;
            }
            let Some(spec) = build::at_hand(&b.spec, def, &catalog.goods, roof, walls) else {
                continue;
            };
            let Some(new) = build::stage_needs(&spec, def) else {
                continue;
            };
            let of = build::materials_of(&spec, def, &catalog.goods).into_owned();
            let cast = recast((b.stage, b.work_h), (&old, &old_of), (&new, &of));
            let mut with = stores.clone();
            for &(g, kg) in &cast.back {
                if let Some(s) = with.get_mut(g) {
                    *s += kg;
                }
            }
            let work = HomeWork {
                stages: new,
                stage: usize::from(cast.stage),
                done_h: f64::from(cast.work_h),
            };
            let Some(h) = self.left_h(ctx, &hh, &with, (&spec, def), &work) else {
                continue;
            };
            // Goods it has long been able to come by and has not are not coming.
            if waited < GOODS_WAIT_DAYS && left.is_some_and(|l| h >= l) {
                continue;
            }
            let in_time = h <= can_h;
            if best.as_ref().is_none_or(|(b, _, _)| h < *b) {
                best = Some((h, spec, cast));
            }
            if in_time {
                break;
            }
        }
        let Some((h, spec, cast)) = best else {
            return;
        };
        if left.is_none() && waited < GOODS_WAIT_DAYS && h <= can_h * build::HOUSE_TIME_SHARE {
            return;
        }
        let Ok(e) = civ_grammar::expand(&spec, &def.rules) else {
            return;
        };
        let spread = ctx.params.build.quality_spread;
        let b = &mut ctx.land.buildings[i];
        b.spec = spec;
        if b.stage != cast.stage {
            b.stage = cast.stage;
            b.stage_since = now;
            b.skill_h = cast.work_h * condition::MIDDLING_SKILL as f32;
        }
        b.work_h = cast.work_h;
        condition::reconcile(b, &e, ctx.seed, spread, now);
        let (id, owner) = (b.id, b.household);
        self.stage_needs.remove(&id);
        self.expansions.remove(&id);
        self.taken_out(ctx, owner, &cast.back);
    }

    /// Days the roof of building `b` has leaked, by its wear since its covering first showed it or
    /// since the last storm that tore it, whichever is less: nothing else is kept of when. `None`
    /// while it does not leak.
    fn roof_leaks_days(
        &self,
        b: &Building,
        upkeep: &crate::params::Upkeep,
        now: SimTime,
    ) -> Option<f64> {
        let wear = upkeep.covering;
        let worst = b
            .condition
            .iter()
            .filter(|c| is_covering(c) && condition::wear_state(c, upkeep) != GroupState::Sound)
            .map(roof_lost)
            .reduce(f64::max)?;
        let by_wear = (worst - wear.shows_at).max(0.0) / wear.per_year.max(1e-9) * 365.0;
        let torn = self
            .floods
            .storm_damages
            .iter()
            .rev()
            .find(|d| d.building == b.id)
            .map(|d| days_since(now, d.time));
        Some(torn.map_or(by_wear, |t| t.min(by_wear)))
    }

    /// The standing building at index `i`, its named covering leaking or gone and not to be laid
    /// again in time in what it names, stripped of what is left of it to be laid in its program's
    /// own ([`Self::homes_at_hand`]). Where its household cannot come by the goods, a roof that is
    /// gone ([`ROOF_GONE`]) does not wait and a leak waits [`GOODS_WAIT_DAYS`]; where it could,
    /// and still has not, they wait that and [`LEAK_WAIT_DAYS`].
    fn roof_at_hand(&mut self, ctx: &mut Ctx, i: usize) {
        let catalog = ctx.catalog;
        let b = &ctx.land.buildings[i];
        if !b.standing() || !b.condition.iter().any(|c| is_covering(c) && c.loss > 0.0) {
            return;
        }
        let Some(def) = catalog
            .building_index(&b.spec.program)
            .and_then(|d| catalog.buildings.get(d))
            .filter(|d| build::tiled(&b.spec, d))
        else {
            return;
        };
        let Some(leaks) = self.roof_leaks_days(b, &def.upkeep, ctx.now) else {
            return;
        };
        if self.fires.burning_in(b.id).is_some() {
            return;
        }
        let gone = b
            .condition
            .iter()
            .any(|c| is_covering(c) && roof_lost(c) >= f64::from(ROOF_GONE));
        if !gone && leaks < GOODS_WAIT_DAYS {
            return;
        }
        let b = b.clone();
        let (Some(hh), Some(e)) = (
            self.household(b.household).cloned(),
            self.expansion_of(&b, def),
        ) else {
            return;
        };
        let slot = usize::from(civ_grammar::frame_materials::COVERING);
        let Some(&good) = build::materials_of(&b.spec, def, &catalog.goods).get(slot) else {
            return;
        };
        let laid = |group: u32, share: f64| {
            condition::mend_needs(&e, group, share).map_or((0.0, 0.0), |n| {
                (n.materials_kg.get(slot).copied().unwrap_or(0.0), n.labour_h)
            })
        };
        let (mut lost, mut left) = (0.0, 0.0);
        for c in b.condition.iter().filter(|c| is_covering(c)) {
            lost += laid(c.group, roof_lost(c)).0;
            left += laid(c.group, 1.0 - roof_lost(c)).0;
        }
        // What a mending under way has laid already is on the roof, and in no loss yet.
        let mending = b
            .repair
            .filter(|r| GroupKind::of_group(r.group) == Some(GroupKind::Covering));
        if let Some(r) = mending {
            let (kg, hours) = laid(r.group, f64::from(r.share));
            let done = kg * (f64::from(r.work_h) / hours.max(1e-9)).clamp(0.0, 1.0);
            lost = (lost - done).max(0.0);
            left += done;
        }
        let stores = stores_now(&hh, ctx.now, ctx.params, &catalog.goods);
        let waits = if gone {
            GOODS_WAIT_DAYS
        } else {
            LEAK_WAIT_DAYS
        };
        // All it lacks is at hand, or it can come by it and has not waited too long.
        if self
            .come_by_h(ctx, &hh, &stores, (good, lost), market::MATERIAL_DEPTH)
            .is_some_and(|h| h <= 0.0 || leaks < waits)
        {
            return;
        }
        let Some(spec) = build::at_hand(&b.spec, def, &catalog.goods, true, false) else {
            return;
        };
        let b = &mut ctx.land.buildings[i];
        b.spec = spec;
        if mending.is_some() {
            b.repair = None;
        }
        for c in b.condition.iter_mut().filter(|c| is_covering(c)) {
            c.loss = 1.0;
            c.state = GroupState::Failed;
        }
        condition::settle_state(b);
        let (id, owner) = (b.id, b.household);
        self.stage_needs.remove(&id);
        self.expansions.remove(&id);
        self.taken_out(ctx, owner, &[(good, left)]);
        self.buildings_changed(ctx.now, ctx.land, catalog, ctx.params, owner);
    }

    /// Puts `back`, kilograms by good taken out of a building of household `owner`, into its
    /// store: so much less is built in.
    fn taken_out(&mut self, ctx: &Ctx, owner: PermanentId, back: &[(usize, f64)]) {
        let goods = &ctx.catalog.goods;
        let Some(x) = self
            .hh_index
            .get(&owner)
            .and_then(|&hd| self.households.get_mut(hd))
        else {
            return;
        };
        let members = x.members.len().max(1);
        x.settle_stores(ctx.now, goods, &home_hearth(ctx.params, members));
        x.stores.resize(goods.len(), 0.0);
        for &(g, kg) in back {
            x.stores[g] += kg;
            x.flows.add(Flow::Built, g, -kg);
        }
    }

    /// Looks over the buildings made of goods they name as at midnight
    /// ([`Population::homes_at_hand`]): for tests.
    #[doc(hidden)]
    pub fn homes_at_hand_for_tests(&mut self, ctx: &mut Ctx) {
        self.homes_at_hand(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(stage: Stage, labour_h: f64, kg: [f64; 3]) -> StageNeeds {
        StageNeeds {
            stage,
            labour_h,
            materials_kg: kg.to_vec(),
        }
    }

    /// Timber 0, thatch 1, brick 2, tile 3. A house whose brick walls carry it, and the same with
    /// posts and wattle.
    fn houses() -> (Vec<StageNeeds>, Vec<StageNeeds>) {
        let brick = vec![
            stage(Stage::Foundation, 40.0, [0.0; 3]),
            stage(Stage::Frame, 100.0, [500.0, 0.0, 0.0]),
            stage(Stage::Walls, 200.0, [0.0, 10_000.0, 0.0]),
            stage(Stage::Roof, 100.0, [0.0, 0.0, 4_000.0]),
            stage(Stage::Finish, 50.0, [0.0; 3]),
        ];
        let wattle = vec![
            stage(Stage::Foundation, 30.0, [0.0; 3]),
            stage(Stage::Frame, 160.0, [1_000.0, 0.0, 0.0]),
            stage(Stage::Walls, 80.0, [0.0, 300.0, 0.0]),
            stage(Stage::Roof, 120.0, [0.0, 0.0, 2_000.0]),
            stage(Stage::Finish, 50.0, [0.0; 3]),
        ];
        (brick, wattle)
    }

    #[test]
    fn a_house_made_another_way_keeps_what_goes_in_again_and_gives_back_the_rest() {
        let (brick, wattle) = houses();
        let (of_brick, of_wattle) = ([0, 2, 3], [0, 0, 1]);
        let go = |stage: u8, work_h: f32| {
            recast((stage, work_h), (&brick, &of_brick), (&wattle, &of_wattle))
        };
        // Not begun, or only its footing dug: nothing to undo.
        assert_eq!(
            go(0, 10.0),
            Recast {
                stage: 0,
                work_h: 10.0,
                back: Vec::new()
            }
        );
        // Half its brick laid: back to a frame half timbered, every brick returned.
        let r = go(2, 100.0);
        assert_eq!((r.stage, r.work_h), (1, 80.0));
        assert_eq!(r.back, vec![(2, 5_000.0)]);
        // A quarter of a tile roof laid on walls that stay: the tile alone comes back.
        let mut thatched = brick.clone();
        thatched[3] = wattle[3].clone();
        let r = recast((3, 25.0), (&brick, &of_brick), (&thatched, &[0, 2, 1]));
        assert_eq!((r.stage, r.work_h), (3, 0.0));
        assert_eq!(r.back, vec![(3, 1_000.0)]);
    }

    #[test]
    fn a_house_made_another_way_neither_makes_nor_loses_material() {
        let (brick, wattle) = houses();
        let (of_brick, of_wattle) = ([0usize, 2, 3], [0usize, 0, 1]);
        let within = |needs: &[StageNeeds], of: &[usize], stage: u8, work_h: f32| {
            let mut kg = [0.0f64; 4];
            for (i, s) in needs.iter().enumerate().take(usize::from(stage) + 1) {
                let share = if i < usize::from(stage) {
                    1.0
                } else {
                    f64::from(work_h) / s.labour_h
                };
                for (slot, m) in s.materials_kg.iter().enumerate() {
                    kg[of[slot]] += m * share;
                }
            }
            kg
        };
        for (at, work_h) in [
            (1, 30.0),
            (1, 99.0),
            (2, 1.0),
            (2, 199.0),
            (3, 0.0),
            (3, 60.0),
        ] {
            let r = recast((at, work_h), (&brick, &of_brick), (&wattle, &of_wattle));
            let before = within(&brick, &of_brick, at, work_h);
            let mut after = within(&wattle, &of_wattle, r.stage, r.work_h);
            for &(g, kg) in &r.back {
                after[g] += kg;
            }
            for g in 0..4 {
                assert!(
                    (before[g] - after[g]).abs() < 1e-3,
                    "good {g} at stage {at}, {work_h} h: {before:?} then {after:?}"
                );
            }
        }
    }
}
