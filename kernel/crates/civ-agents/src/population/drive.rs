//! What turns machines (M10a slices DR, DS and DT; M11a-c; breadth first, slice B17). A recipe's
//! tool that carries `[power]` is a drive's place, and whatever its holder can turn it with fills
//! it: falling water at a wheel, the sky, an engine on its fuel, or a motor on current from a
//! dynamo or a line. Everything that takes work from a drive asks [`Population::shaft`] what it
//! gives and tells [`Population::settle_turn`] what was taken: each drive's day is tallied, so that
//! nothing gives more than its rating over the day, or more than its fuel holds. Here too are the
//! hands a machine needs at it and how many powered tools a household has a place for.

use std::collections::{BTreeMap, BTreeSet};

use civ_core::PermanentId;
use civ_core::time::DAYS_PER_YEAR;
use civ_land::Land;
use civ_land::power::{Installation, fuel_kg};
use civ_land::wire::Line;

use super::{Ctx, Population, gas, market, wires};
use crate::ledger::Channel;
use crate::make;
use crate::params::{
    Behavior, Catalog, GoodDef, GoodPower, GoodUse, PeopleParams, PowerSource, RecipeDef,
};
use crate::person::{Household, stock_kcal};
use crate::{decide, value};

/// The hours of a day a drive can turn: its rating over all of them is the most it gives in a day.
pub const DRIVE_HOURS: f64 = 24.0;

/// The hours a day a drive bought for a way of making is reckoned to be worked, as a mill's are (a
/// design prior).
const WORKED_HOURS: f64 = 8.0;

/// The most years a drive's gain is counted over, whatever its life, as an engine's at a pit is (a
/// design prior).
pub(super) const MAX_DRIVE_YEARS: f64 = 20.0;

/// What a machine would save its household: hours of its own work a year, and the years that is
/// counted for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Saves {
    pub year_h: f64,
    pub years: f64,
}

impl Saves {
    /// The hours of all the years, each counted whole.
    pub(super) fn whole(self) -> f64 {
        self.year_h * self.years
    }
}

/// One drive: a wheel's installation or an engine at a pit, by its record's id, or the whole ones
/// of a good that its holder has, by the good.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DriveBy {
    Site(PermanentId),
    Good(u16),
}

/// What the drives of one holder, a household or a workshop, have given on a day. Made at the first
/// thing they turn, or at midnight; dropped at the next midnight, so there is at most one for each
/// holder of a drive.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriveDay {
    pub day: i64,
    /// Kilowatt-hours each has given: of work at its shaft, or of current for a dynamo.
    pub given: BTreeMap<DriveBy, f64>,
    /// The hours of the day each of its installations has turned, at the river's power when it did:
    /// what is left of its day is the rest of them, whatever the river does meanwhile.
    pub turned_h: BTreeMap<PermanentId, f64>,
    /// Kilograms of each fuel its engines have burned.
    pub burned: BTreeMap<u16, f64>,
    /// The buildings whose lifts were given their work for the day.
    pub lifts: BTreeSet<PermanentId>,
    /// Whether neighbours may grind for a toll today by its engine or motor: its toll is worth more
    /// to it than what turning the stones costs.
    pub mill: bool,
}

/// Whether falling water counts toward what is asked of a holder's drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Water {
    /// Its installations turn what stands beside them (a dynamo, a lift).
    Beside,
    /// They turn a machine through a wheel, which its holder must have.
    ByWheel,
    /// Only this installation of theirs turns it, through a wheel, and no other drive: a neighbour
    /// grinds by the water there, and burns none of the owner's fuel.
    At(PermanentId),
    /// Only its other drives are asked of.
    Not,
}

/// What one drive gives toward a turn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Give {
    pub holder: PermanentId,
    pub by: DriveBy,
    pub kwh: f64,
    /// Whose fuel it burns, which and how much.
    pub burn: Option<(PermanentId, usize, f64)>,
    /// The hours at its rating that wear it, by its good; none for a wheel, which its recipe wears,
    /// and for a station's machines, whose wear is not counted yet.
    pub wear_h: Option<f64>,
    /// Whether it gives current, or turns what does, and not the machine itself.
    pub station: bool,
}

/// What a holder's drives give for one piece of work.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Turn {
    /// Kilowatt-hours of work at the machine.
    pub kwh: f64,
    pub gives: Vec<Give>,
    /// Current that came by a line: who pays which station for how many kilowatt-hours.
    pub pays: Option<(PermanentId, PermanentId, f64)>,
}

impl Turn {
    /// Whether falling water gives any of it.
    fn by_water(&self) -> bool {
        self.gives
            .iter()
            .any(|g| !g.station && matches!(g.by, DriveBy::Site(_)))
    }

    fn give(&mut self, g: Give) {
        self.kwh += g.kwh;
        self.gives.push(g);
    }
}

/// A session of a recipe with what turns it.
#[derive(Clone, Debug)]
pub(crate) struct Session {
    /// The units its power allows of those asked for.
    pub units: f64,
    turn: Turn,
    hours: f64,
    water: Water,
}

impl Session {
    /// The kilograms of good `g` in household `of`'s stores that turning it burns: set aside, so
    /// that the recipe does not take them.
    pub fn aside(&self, of: PermanentId, g: usize) -> f64 {
        self.turn
            .gives
            .iter()
            .filter_map(|x| x.burn)
            .filter(|&(whose, fuel, _)| whose == of && fuel == g)
            .map(|(_, _, kg)| kg)
            .sum()
    }

    /// The tools of `recipe` worn by the session's hours: all of them, but a drive's place only
    /// where a wheel turned it. What else turned it wears by the work it gave.
    pub fn worn(&self, goods: &[GoodDef], recipe: &RecipeDef) -> Vec<usize> {
        let wheel = self.turn.gives.is_empty() || self.turn.by_water();
        recipe
            .tools
            .iter()
            .copied()
            .filter(|&t| wheel || !is_place(goods, recipe, t))
            .collect()
    }
}

/// Whether tool `t` of `recipe` is a drive's place: the recipe asks power, and the tool carries it.
pub(crate) fn is_place(goods: &[GoodDef], recipe: &RecipeDef, t: usize) -> bool {
    recipe.kwh_per_unit > 0.0 && goods.get(t).is_some_and(|d| d.power.is_some())
}

/// How much of an engine, a motor or a drive of the sky's may be worn, or yet to be built, and it
/// still turns (a design prior): mended below this, it need not be after every session, as a kiln
/// is.
const WORN_SHARE: f64 = 0.1;

/// The engines, motors or drives of the sky's of good `g` in `stores` that turn: those no more worn
/// than a tenth.
pub fn turning(stores: &[f64], g: usize) -> f64 {
    (stores.get(g).copied().unwrap_or(0.0) + WORN_SHARE)
        .floor()
        .max(0.0)
}

/// The whole dynamos of good `g` in `stores`: one partly built, or worn below whole, turns nothing.
pub(super) fn whole(stores: &[f64], g: usize) -> f64 {
    (stores.get(g).copied().unwrap_or(0.0) + 1e-9)
        .floor()
        .max(0.0)
}

/// The goods that turn machines without falling water: the sky's, engines that burn a named fuel
/// (one that burns any is set at a pit) and motors.
fn is_other_drive(p: &GoodPower) -> bool {
    match p.source {
        PowerSource::Water | PowerSource::Shaft => false,
        PowerSource::Fuel => p.fuel.is_some(),
        PowerSource::Sky | PowerSource::Current => true,
    }
}

/// Whether whoever `knows` knows a way of making that takes power.
fn knows_powered_way(catalog: &Catalog, knows: &dyn Fn(usize) -> bool) -> bool {
    catalog.recipes.iter().any(|r| {
        r.tools.iter().any(|&t| is_place(&catalog.goods, r, t)) && r.technique.is_none_or(knows)
    })
}

/// The kilowatts one of a drive of power `p` gives running: its rating, and for the sky's the share
/// of it a day's wind or sun gives.
pub(super) fn running_kw(p: &GoodPower) -> f64 {
    let share = if p.source == PowerSource::Sky {
        p.share.clamp(0.0, 1.0)
    } else {
        1.0
    };
    p.rated_kw * share
}

/// A holder's stores that its drives stand in: whose drives they are, whose household feeds and
/// pays for them, and the stores.
type Yard<'a> = (PermanentId, PermanentId, &'a [f64]);

impl Population {
    /// What `holder`, a household or a workshop, may turn its machines with: its own drives, and
    /// for a workshop its owners' too, as their tools are.
    fn yards(&self, holder: PermanentId) -> Vec<Yard<'_>> {
        if let Some(x) = self.household(holder) {
            return vec![(x.id, x.id, x.stores.as_slice())];
        }
        let Some(f) = self.firm(holder) else {
            return Vec::new();
        };
        let mut out = vec![(f.id, f.owner, f.stores.as_slice())];
        if let Some(x) = self.household(f.owner) {
            out.push((x.id, x.id, x.stores.as_slice()));
        }
        out
    }

    /// What `holder`'s drives have given today, if anything.
    pub fn drive_day(&self, holder: PermanentId, day: i64) -> Option<&DriveDay> {
        self.drive_days.get(&holder).filter(|d| d.day == day)
    }

    /// Kilowatt-hours drive `by` of `holder` may still give today, running at `kw`.
    fn room(&self, ctx: &Ctx, holder: PermanentId, by: DriveBy, kw: f64) -> f64 {
        let row = self.drive_day(holder, ctx.now.day_index());
        let gone = match by {
            DriveBy::Site(id) => row.and_then(|d| d.turned_h.get(&id)).map(|h| h * kw),
            DriveBy::Good(_) => row.and_then(|d| d.given.get(&by)).copied(),
        };
        let left = kw * DRIVE_HOURS - gone.unwrap_or(0.0);
        // A day spent but for its rounding is spent.
        if left > kw * 1e-9 { left } else { 0.0 }
    }

    /// Counts `kwh` that drive `by` of `holder` gives against its day.
    fn count(&mut self, ctx: &Ctx, holder: PermanentId, by: DriveBy, kwh: f64) {
        let site = match by {
            DriveBy::Site(id) => {
                let i = ctx.land.installations.iter().position(|x| x.id == id);
                let kw = i.map_or(0.0, |i| ctx.land.installation_kw(ctx.land_params, i));
                (kw > 0.0).then(|| (id, kwh / kw))
            }
            DriveBy::Good(_) => None,
        };
        let row = self.drive_row(holder, ctx.now.day_index());
        *row.given.entry(by).or_default() += kwh;
        if let Some((id, hours)) = site {
            *row.turned_h.entry(id).or_default() += hours;
        }
    }

    /// The day's row of `holder`, begun if there is none.
    pub(super) fn drive_row(&mut self, holder: PermanentId, day: i64) -> &mut DriveDay {
        let row = self.drive_days.entry(holder).or_default();
        if row.day != day {
            *row = DriveDay {
                day,
                ..DriveDay::default()
            };
        }
        row
    }

    /// Settles the stores that feed `holder`'s drives, and those of the station it is hooked up to,
    /// before a session of `recipe` where that asks for power: an engine burns what is there now.
    pub(super) fn settle_yards(&mut self, ctx: &Ctx, holder: PermanentId, recipe: &RecipeDef) {
        if recipe.kwh_per_unit > 0.0 {
            self.settle_feeds(ctx, holder);
        }
    }

    /// Settles the stores that feed `holder`'s drives, and those of the station it is hooked up to.
    pub(super) fn settle_feeds(&mut self, ctx: &Ctx, holder: PermanentId) {
        let mut feeds: Vec<PermanentId> = self.yards(holder).iter().map(|y| y.1).collect();
        let stations = feeds
            .iter()
            .filter_map(|&f| Some(line_to(ctx.land, f)?[0].station));
        feeds.extend(stations.collect::<Vec<_>>());
        feeds.sort_unstable();
        feeds.dedup();
        for f in feeds {
            if let Some(x) = self.household_mut(f) {
                let hearth = super::home_hearth(ctx.params, x.members.len().max(1));
                x.settle_stores(ctx.now, &ctx.catalog.goods, &hearth);
            }
        }
    }

    /// The work `holder`'s drives can give now toward `want_kwh` over `hours` (slice B17): each no
    /// more than it gives running those hours, nor than is left of its day, nor than its fuel
    /// holds beyond what the hearth keeps of it. What costs nothing goes first: falling water (as `water` says), then the sky, then
    /// engines on their fuel, then motors on current.
    pub(crate) fn shaft(
        &self,
        ctx: &Ctx,
        holder: PermanentId,
        want_kwh: f64,
        hours: f64,
        water: Water,
    ) -> Turn {
        let yards = self.yards(holder);
        let mut t = self.turned_by_yards(ctx, &yards, want_kwh, hours, water);
        if t.kwh >= want_kwh || matches!(water, Water::At(_)) {
            return t;
        }
        // One kind of motor, as each draws on the same current.
        let goods = &ctx.catalog.goods;
        let motor = yards.iter().find_map(|&(of, feeds, stores)| {
            goods.iter().enumerate().find_map(|(g, d)| {
                let p = d.power.filter(|p| p.source == PowerSource::Current)?;
                let n = turning(stores, g);
                (n > 0.0).then_some((of, feeds, g, p, n))
            })
        });
        let Some((of, feeds, g, p, n)) = motor else {
            return t;
        };
        let by = DriveBy::Good(g as u16);
        let most = (n * p.rated_kw * hours)
            .min(self.room(ctx, of, by, n * p.rated_kw))
            .min(want_kwh - t.kwh);
        // Its own drives have already given what they can: a dynamo of its own adds nothing to them.
        let fed = self.current_for(ctx, feeds, most / p.efficiency, hours, t.gives.is_empty());
        let kwh = (fed.kwh * p.efficiency).min(most);
        if kwh > 0.0 {
            t.give(Give {
                holder: of,
                by,
                kwh,
                burn: None,
                wear_h: Some(kwh / p.rated_kw),
                station: false,
            });
            t.gives.extend(fed.gives);
            t.pays = fed.pays;
        }
        t
    }

    /// [`Self::shaft`] without motors: what turns a dynamo.
    fn turned_by_yards(
        &self,
        ctx: &Ctx,
        yards: &[Yard<'_>],
        want_kwh: f64,
        hours: f64,
        water: Water,
    ) -> Turn {
        let goods = &ctx.catalog.goods;
        let hours = hours.max(1e-9);
        let mut t = Turn::default();
        let wheel = || {
            goods.iter().enumerate().any(|(g, d)| {
                d.power.is_some_and(|p| p.source == PowerSource::Water)
                    && yards
                        .iter()
                        .any(|y| y.2.get(g).copied().unwrap_or(0.0) >= decide::MIN_TOOL)
            })
        };
        let only = match water {
            Water::At(id) => Some(id),
            _ => None,
        };
        if water == Water::Beside || (water != Water::Not && wheel()) {
            for (i, x) in ctx.land.installations.iter().enumerate() {
                if !yards.iter().any(|y| y.0 == x.owner) || only.is_some_and(|id| id != x.id) {
                    continue;
                }
                let kw = ctx.land.installation_kw(ctx.land_params, i);
                let by = DriveBy::Site(x.id);
                let kwh = (kw * hours)
                    .min(self.room(ctx, x.owner, by, kw))
                    .min(want_kwh - t.kwh);
                if kwh > 0.0 {
                    t.give(Give {
                        holder: x.owner,
                        by,
                        kwh,
                        burn: None,
                        wear_h: None,
                        station: false,
                    });
                }
            }
        }
        if only.is_some() {
            return t;
        }
        // The sky's before the engines', which burn something.
        for source in [PowerSource::Sky, PowerSource::Fuel] {
            for &(of, feeds, stores) in yards {
                for (g, d) in goods.iter().enumerate() {
                    let Some(p) = d.power.filter(|p| p.source == source && is_other_drive(p))
                    else {
                        continue;
                    };
                    let n = turning(stores, g);
                    if n <= 0.0 || t.kwh >= want_kwh {
                        continue;
                    }
                    let (by, kw) = (DriveBy::Good(g as u16), n * running_kw(&p));
                    let mut kwh = (kw * hours)
                        .min(self.room(ctx, of, by, kw))
                        .min(want_kwh - t.kwh);
                    let mut burn = None;
                    if let Some(f) = p.fuel {
                        let mj = goods
                            .get(f)
                            .and_then(|x| x.fuel)
                            .map_or(0.0, |x| x.mj_per_kg);
                        let used: f64 = t
                            .gives
                            .iter()
                            .filter_map(|x| x.burn)
                            .filter(|b| b.0 == feeds && b.1 == f)
                            .map(|b| b.2)
                            .sum();
                        let held = self.engine_fuel(ctx, feeds, f);
                        kwh = kwh.min((held - used).max(0.0) * mj * p.efficiency / 3.6);
                        burn = Some((feeds, f, fuel_kg(kwh, mj, p.efficiency)));
                    }
                    if kwh > 0.0 {
                        t.give(Give {
                            holder: of,
                            by,
                            kwh,
                            burn,
                            wear_h: Some(kwh / p.rated_kw),
                            station: false,
                        });
                    }
                }
            }
        }
        t
    }

    /// Kilograms of fuel `f` household `feeds` has for its engines: what it holds beyond what its
    /// hearth keeps of it, as a kiln or a forge takes it. A fuel no hearth of its burns (gas, refuse,
    /// a coal nobody of it knows how to burn) is all the engines'.
    fn engine_fuel(&self, ctx: &Ctx, feeds: PermanentId, f: usize) -> f64 {
        let Some(x) = self.household(feeds) else {
            return 0.0;
        };
        let held = x.stores.get(f).copied().unwrap_or(0.0);
        let day_kg = super::fuel_per_day(ctx.params, x.members.len(), ctx.now.day_index());
        let knows = |t: usize| self.household_knows(&x.members, t);
        let keep = market::hearth_keep(ctx.params, &ctx.catalog.goods, f, day_kg, &knows);
        (held - keep).max(0.0)
    }

    /// Whether a drive of the sky's or an engine of `holder`'s can turn a dynamo now.
    pub(super) fn engines_turn(&self, ctx: &Ctx, holder: PermanentId) -> bool {
        self.turned_by_yards(ctx, &self.yards(holder), 1.0, 1.0, Water::Not)
            .kwh
            > 0.0
    }

    /// The current household `station`'s whole dynamos give toward `want_kwh` over `hours`, turned
    /// by its installations, its sky's drives and its engines: each kind of dynamo, in the
    /// catalogue's order, takes as much of the shaft as its rating allows and turns its
    /// `efficiency` of it into current (M11a, second part; ADR-0036 §2).
    pub(crate) fn current(
        &self,
        ctx: &Ctx,
        station: PermanentId,
        want_kwh: f64,
        hours: f64,
    ) -> Turn {
        let goods = &ctx.catalog.goods;
        let yards = self.yards(station);
        let dynamos: Vec<(usize, GoodPower, f64)> = match yards.first() {
            Some(&(_, _, stores)) => goods
                .iter()
                .enumerate()
                .filter_map(|(g, d)| {
                    let p = d.power.filter(|p| p.source == PowerSource::Shaft)?;
                    let n = whole(stores, g);
                    (n > 0.0 && p.efficiency > 0.0).then_some((g, p, n))
                })
                .collect(),
            None => Vec::new(),
        };
        if dynamos.is_empty() {
            return Turn::default();
        }
        let shaft = |want| self.turned_by_yards(ctx, &yards, want, hours, Water::Beside);
        let mut left = shaft(f64::INFINITY).kwh;
        let (mut kwh, mut taken) = (0.0, 0.0);
        let mut gives = Vec::new();
        for (g, p, n) in dynamos {
            let by = DriveBy::Good(g as u16);
            let most = (n * p.rated_kw * hours)
                .min(self.room(ctx, station, by, n * p.rated_kw))
                .min(want_kwh - kwh);
            let take = left.min(most / p.efficiency);
            if take <= 0.0 {
                continue;
            }
            left -= take;
            taken += take;
            kwh += take * p.efficiency;
            gives.push(Give {
                holder: station,
                by,
                kwh: take * p.efficiency,
                burn: None,
                wear_h: None,
                station: true,
            });
        }
        gives.extend(shaft(taken).gives.into_iter().map(|g| Give {
            wear_h: None,
            station: true,
            ..g
        }));
        Turn {
            kwh,
            gives,
            pays: None,
        }
    }

    /// Current for household `hh` toward `want_kwh` over `hours`: its own dynamos' (where `own`),
    /// or, hooked up to a whole line and not cut off, its station's, no more than the lines on the
    /// way pass or than it can pay for by the meter. The station sends the lines' losses besides.
    pub(super) fn current_for(
        &self,
        ctx: &Ctx,
        hh: PermanentId,
        want_kwh: f64,
        hours: f64,
        own: bool,
    ) -> Turn {
        if own {
            let t = self.current(ctx, hh, want_kwh, hours);
            if t.kwh > 0.0 {
                return t;
            }
        }
        let none = Turn::default();
        let (Some(params), Some(x)) = (ctx.land_params.wire, self.household(hh)) else {
            return none;
        };
        let Some(way) = line_to(ctx.land, hh) else {
            return none;
        };
        let station = way[0].station;
        if station == hh {
            return none;
        }
        let rating = way
            .iter()
            .map(|l| l.rating_kw)
            .fold(f64::INFINITY, f64::min);
        let price = wires::meter_kcal_kwh(ctx);
        let purse = stock_kcal(
            &super::stores_now(x, ctx.now, ctx.params, &ctx.catalog.goods),
            &ctx.catalog.goods,
        );
        let kwh = want_kwh.min(rating * hours).min(purse / price.max(1e-9));
        if kwh.is_nan() || kwh <= 0.0 {
            return none;
        }
        let lost: f64 = way
            .iter()
            .map(|l| l.loss_kw(kwh / hours, &params) * hours)
            .sum();
        let mut t = self.current(ctx, station, kwh + lost, hours);
        // Short of it all, what it gives is shared as the whole would have been: a lower flow loses
        // a smaller share, so this counts too little and never too much.
        t.kwh *= kwh / (kwh + lost);
        t.pays = (t.kwh > 0.0).then_some((hh, station, t.kwh));
        t
    }

    /// Takes `turn` from the drives that give it: tallied against each one's day, its fuel burned
    /// and its current paid for. The drives that wear by it do.
    pub(crate) fn settle_turn(&mut self, ctx: &mut Ctx, turn: &Turn) {
        let day = ctx.now.day_index();
        for g in &turn.gives {
            let burned = g.burn.map(|(of, fuel, kg)| {
                (
                    fuel,
                    self.burn_engine_fuel(&ctx.catalog.goods, of, fuel, kg),
                )
            });
            self.count(ctx, g.holder, g.by, g.kwh);
            if let Some((fuel, kg)) = burned {
                let row = self.drive_row(g.holder, day);
                *row.burned.entry(fuel as u16).or_default() += kg;
            }
            if let (DriveBy::Good(good), Some(hours)) = (g.by, g.wear_h) {
                let good = [usize::from(good)];
                if self.firm(g.holder).is_some() {
                    self.wear_stations(ctx, g.holder, &good, hours);
                } else {
                    self.wear_tools(ctx, g.holder, &good, hours);
                }
            }
        }
        if let Some((payer, station, kwh)) = turn.pays {
            let owed = kwh * wires::meter_kcal_kwh(ctx);
            self.pay_food_by(ctx, payer, station, owed, Channel::Wire);
        }
    }

    /// Household `from`'s drives are `to`'s from now: what they have given today is counted with what
    /// `to`'s have, so that neither gives its day over again.
    pub(super) fn drive_day_passes(&mut self, ctx: &Ctx, from: PermanentId, to: PermanentId) {
        let day = ctx.now.day_index();
        let Some(gone) = self.drive_days.remove(&from).filter(|d| d.day == day) else {
            return;
        };
        let row = self.drive_row(to, day);
        for (by, kwh) in gone.given {
            *row.given.entry(by).or_default() += kwh;
        }
        for (site, hours) in gone.turned_h {
            *row.turned_h.entry(site).or_default() += hours;
        }
        for (fuel, kg) in gone.burned {
            *row.burned.entry(fuel).or_default() += kg;
        }
        row.lifts.extend(gone.lifts);
    }

    /// `share` of the drives of good `good` that holder `from` had are `to`'s from now: that share of
    /// what they have given on `day` goes with them, so that no drive gives its day over again.
    pub(super) fn drive_changes_hands(
        &mut self,
        day: i64,
        (from, to): (PermanentId, PermanentId),
        good: usize,
        share: f64,
    ) {
        let by = DriveBy::Good(good as u16);
        let gave = self
            .drive_days
            .get_mut(&from)
            .filter(|d| d.day == day)
            .and_then(|d| d.given.get_mut(&by));
        let Some(gave) = gave.filter(|kwh| **kwh > 0.0) else {
            return;
        };
        let kwh = *gave * share.clamp(0.0, 1.0);
        *gave -= kwh;
        *self.drive_row(to, day).given.entry(by).or_default() += kwh;
    }

    /// Counts `kwh` given and `burned` kilograms of fuel by a drive that no turn was asked of: a
    /// wheel or an engine pumping a pit.
    pub(super) fn tally_drive(
        &mut self,
        ctx: &Ctx,
        holder: PermanentId,
        by: DriveBy,
        kwh: f64,
        burned: &[(usize, f64)],
    ) {
        self.count(ctx, holder, by, kwh);
        let row = self.drive_row(holder, ctx.now.day_index());
        for &(fuel, kg) in burned {
            *row.burned.entry(fuel as u16).or_default() += kg;
        }
    }

    /// Kilowatt-hours drive `by` of `holder`, running at `kw`, may still give today, of `want`.
    pub(super) fn drive_left(
        &self,
        ctx: &Ctx,
        holder: PermanentId,
        by: DriveBy,
        kw: f64,
        want: f64,
    ) -> f64 {
        want.min(self.room(ctx, holder, by, kw))
    }

    /// The units of `recipe`, of `units` a session of `hours` at `holder` would make, that its
    /// drives can turn, and what turns them (M10a slice DR; ADR-0033 §5; slice B17). Work done by
    /// hand asks nothing.
    pub(crate) fn session_at(
        &self,
        ctx: &Ctx,
        holder: PermanentId,
        recipe: &RecipeDef,
        hours: f64,
        units: f64,
    ) -> Session {
        self.session_by(ctx, holder, recipe, (hours, units), Water::ByWheel)
    }

    /// [`Self::session_at`], turned by what `water` says.
    pub(crate) fn session_by(
        &self,
        ctx: &Ctx,
        holder: PermanentId,
        recipe: &RecipeDef,
        (hours, units): (f64, f64),
        water: Water,
    ) -> Session {
        if recipe.kwh_per_unit <= 0.0 {
            return Session {
                units,
                turn: Turn::default(),
                hours,
                water,
            };
        }
        let want = units.max(0.0) * recipe.kwh_per_unit;
        let turn = self.shaft(ctx, holder, want, hours, water);
        let units = if turn.kwh >= want {
            units
        } else {
            turn.kwh / recipe.kwh_per_unit
        };
        Session {
            units,
            turn,
            hours,
            water,
        }
    }

    /// Settles session `s` of `recipe` at `holder`, which made `made` units: what turned them is
    /// taken from the drives.
    pub(crate) fn settle_session(
        &mut self,
        ctx: &mut Ctx,
        holder: PermanentId,
        recipe: &RecipeDef,
        s: &Session,
        made: f64,
    ) -> Turn {
        if recipe.kwh_per_unit <= 0.0 || made.is_nan() || made <= 0.0 {
            return Turn::default();
        }
        let turn = if made >= s.units {
            s.turn.clone()
        } else {
            let want = made * recipe.kwh_per_unit;
            self.shaft(ctx, holder, want, s.hours, s.water)
        };
        self.settle_turn(ctx, &turn);
        turn
    }

    /// Whether what `recipe` asks of a drive can turn at `holder` now; so for work done by hand.
    pub(crate) fn turns(&self, ctx: &Ctx, holder: PermanentId, recipe: &RecipeDef) -> bool {
        recipe.kwh_per_unit <= 0.0
            || self
                .shaft(ctx, holder, f64::INFINITY, 1.0, Water::ByWheel)
                .kwh
                > 0.0
    }

    /// Whether tool `t` of `recipe` is a drive's place that some drive of `holder`'s other than a
    /// wheel can fill now.
    pub(crate) fn place_filled(
        &self,
        ctx: &Ctx,
        holder: PermanentId,
        recipe: &RecipeDef,
        t: usize,
    ) -> bool {
        is_place(&ctx.catalog.goods, recipe, t)
            && self.shaft(ctx, holder, f64::INFINITY, 1.0, Water::Not).kwh > 0.0
    }

    /// The kilowatts of current `holder`'s whole dynamos can still give of an evening today (M11a,
    /// second part; ADR-0036 §2), a household's or a firm's, from the shafts of its installations,
    /// its sky's drives and its engines on the fuel it holds (M11b, first part; ADR-0036 §7).
    pub fn electric_kw(&self, ctx: &Ctx, holder: PermanentId) -> f64 {
        let hours = gas::GAS_EVENING_H;
        self.current(ctx, holder, f64::INFINITY, hours).kwh / hours
    }

    /// Midnight's work on the drives (slice B17): yesterday's tallies are let go, the holders of an
    /// engine or a motor weigh grinding for their neighbours, and lifts are given their day's work.
    pub(super) fn drives_day(&mut self, ctx: &mut Ctx) {
        let day = ctx.now.day_index();
        self.drive_days.retain(|_, d| d.day == day);
        for h in self.open_mills(ctx) {
            self.drive_row(h, day).mill = true;
        }
        self.lifts_day(ctx);
    }

    /// Midnight's work on the drives now: for tests.
    #[doc(hidden)]
    pub fn drives_day_for_tests(&mut self, ctx: &mut Ctx) {
        self.drives_day(ctx);
    }

    /// The hours of household `hh`'s work a kilowatt-hour of `turn` costs it: the fuel burned, at
    /// `price` or by its heat; the wear of what gave it, but a wheel's, which its recipe counts; and
    /// what is paid for current. `None` where it can put no figure on a fuel.
    fn turn_h_per_kwh(
        &self,
        ctx: &Ctx,
        turn: &Turn,
        price: &dyn Fn(usize) -> Option<f64>,
    ) -> Option<f64> {
        if turn.kwh <= 0.0 {
            return Some(0.0);
        }
        let goods = &ctx.catalog.goods;
        let mut hours = 0.0;
        for g in turn
            .gives
            .iter()
            .filter(|g| turn.pays.is_none() || !g.station)
        {
            if let Some((_, fuel, kg)) = g.burn {
                hours += kg * fuel_h(goods, fuel, price)?;
            }
            if let (DriveBy::Good(good), Some(h)) = (g.by, g.wear_h) {
                let good = usize::from(good);
                let life = make::life_of(goods, good);
                if life > 0.0 {
                    hours += h / life * price(good).unwrap_or(0.0);
                }
            }
        }
        if let Some((_, _, kwh)) = turn.pays {
            let per_kcal = food_h_per_kcal(goods, price)?;
            hours += kwh * wires::meter_kcal_kwh(ctx) * per_kcal;
        }
        Some(hours / turn.kwh)
    }

    /// What turns `units` of `recipe` at `holder` over `hours` of its hands, for the rule that
    /// weighs ways of making ([`value::way_h`]): the kilowatts there are for it, and what a
    /// kilowatt-hour costs in hours at `price`. `None` where no figure can be put on it.
    pub(crate) fn power_at(
        &self,
        ctx: &Ctx,
        holder: PermanentId,
        recipe: &RecipeDef,
        (units, hours): (f64, f64),
        price: &dyn Fn(usize) -> Option<f64>,
    ) -> Option<value::Power> {
        if recipe.kwh_per_unit <= 0.0 {
            return Some(value::Power::default());
        }
        // A day's work of it at the most, at the pace its hands work.
        let span = hours.clamp(0.0, WORKED_HOURS).max(1e-3);
        let want = if hours > 0.0 {
            units * recipe.kwh_per_unit * (span / hours).min(1.0)
        } else {
            f64::INFINITY
        };
        let turn = self.shaft(ctx, holder, want, span, Water::ByWheel);
        Some(value::Power {
            // With enough, it waits on its hands alone.
            kw: if turn.kwh >= want {
                f64::INFINITY
            } else {
                turn.kwh / span
            },
            kwh_h: self.turn_h_per_kwh(ctx, &turn, price)?,
            wheel: turn.gives.is_empty() || turn.by_water(),
        })
    }

    /// The households whose engine or motor their neighbours may grind at today for a toll: those
    /// that know the way, hold a drive that turns and no installation of their own, and to whom the
    /// toll is worth more than what turning the stones costs.
    fn open_mills(&mut self, ctx: &Ctx) -> Vec<PermanentId> {
        let goods = &ctx.catalog.goods;
        let drives: Vec<usize> = (0..goods.len())
            .filter(|&g| goods[g].power.is_some_and(|p| is_other_drive(&p)))
            .collect();
        let ways = super::mills::toll_ways(ctx.catalog);
        if drives.is_empty() || ways.is_empty() {
            return Vec::new();
        }
        let holders: Vec<PermanentId> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| {
                !x.members.is_empty() && drives.iter().any(|&g| turning(&x.stores, g) > 0.0)
            })
            .map(|x| x.id)
            .collect();
        // Their fuel is what is left of it now: gas without a holder is soon gone.
        for &h in &holders {
            self.settle_feeds(ctx, h);
        }
        holders
            .iter()
            .filter_map(|&h| self.household(h))
            .filter(|x| {
                let known = ways.iter().find_map(|w| {
                    let r = &ctx.catalog.recipes[w.recipe];
                    r.technique
                        .is_none_or(|t| self.household_knows(&x.members, t))
                        .then_some(r)
                });
                let ready = ctx
                    .land
                    .installations
                    .iter()
                    .enumerate()
                    .any(|(i, s)| s.owner == x.id && ctx.land.installation_ready(i));
                let Some((r, &(flour, per))) =
                    known.and_then(|r| r.outputs.first().map(|o| (r, o)))
                else {
                    return false;
                };
                if ready {
                    return false;
                }
                let costs = self.own_costs_of(ctx, x);
                let price = |g: usize| costs.get(g).copied().flatten();
                let turn = self.shaft(ctx, x.id, r.kwh_per_unit, 1.0, Water::Not);
                turn.kwh > 0.0
                    && price(flour)
                        .zip(self.turn_h_per_kwh(ctx, &turn, &price))
                        .is_some_and(|(f, h)| {
                            f * per * super::mills::TOLL_SHARE > h * r.kwh_per_unit
                        })
            })
            .map(|x| x.id)
            .collect()
    }

    /// Whether household `hh` could keep a drive of power `p` turning, `costs` being what its goods
    /// cost it (slice B17): the sky asks nothing; an engine's fuel is held, lies at its polity's tip,
    /// is offered by a neighbour, or is one the household has a way to get, though it may put no
    /// figure on it; a motor has a line, or a dynamo of its household's own.
    fn could_feed(
        &self,
        ctx: &Ctx,
        hh: &Household,
        p: &GoodPower,
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn(usize) -> Option<f64>,
    ) -> bool {
        let catalog = ctx.catalog;
        let held = |g: usize| hh.stores.get(g).copied().unwrap_or(0.0);
        match (p.source, p.fuel) {
            (PowerSource::Sky, _) => true,
            (PowerSource::Fuel, Some(f)) => {
                held(f) > 0.0
                    || self.refuse_at_hand(ctx, hh, f)
                    || self.salvage_offered(hh, f)
                    || costs(f).is_some()
                    || catalog.recipes.iter().any(|r| {
                        r.outputs.iter().any(|&(o, _)| o == f)
                            && r.technique.is_none_or(knows)
                            && r.inputs
                                .iter()
                                .all(|&(x, _)| held(x) > 0.0 || costs(x).is_some())
                    })
            }
            (PowerSource::Current, _) => {
                line_to(ctx.land, hh.id).is_some()
                    || catalog.goods.iter().enumerate().any(|(g, d)| {
                        d.power.is_some_and(|x| x.source == PowerSource::Shaft)
                            && whole(&hh.stores, g) > 0.0
                    })
            }
            _ => false,
        }
    }

    /// The engines household `hh`, holding `stores`, would have fuel by it for, each with the fuel
    /// it burns and the kilograms of it a day's work takes, no more than there is room to keep: a
    /// whole engine that burns a named fuel stands idle without some, as a lamp is dark without
    /// oil. Only one with something to turn, a dynamo beside it or a powered way the household
    /// `knows`, and a fuel it could get; not one its polity's tip feeds, which draws its own
    /// ([`Self::refuse_draws`]).
    ///
    /// NUDGE: a day's work of fuel (2026-12-30; a design prior; a lamp's fuel is a week of
    /// evenings). Enough to run on the morrow, and few enough hours that no one lays in a store in
    /// place of the field. Revisit if engines stand idle for want of fuel between two trips.
    pub(super) fn engines_to_feed(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
    ) -> Vec<(usize, usize, f64)> {
        let goods = &ctx.catalog.goods;
        let costs_once = std::cell::OnceCell::new();
        let price = |x: usize| costs_once.get_or_init(costs).get(x).copied().flatten();
        let mut fed = Vec::new();
        for (g, d) in goods.iter().enumerate() {
            let Some(p) = d.power.as_ref().filter(|p| p.source == PowerSource::Fuel) else {
                continue;
            };
            let (Some(f), whole_ones) = (p.fuel, turning(stores, g)) else {
                continue;
            };
            if whole_ones <= 0.0 {
                continue;
            }
            let dynamo = goods.iter().enumerate().any(|(x, d)| {
                d.power.is_some_and(|p| p.source == PowerSource::Shaft) && whole(stores, x) > 0.0
            });
            if !(dynamo || knows_powered_way(ctx.catalog, knows))
                || self.refuse_at_hand(ctx, hh, f)
                || !self.could_feed(ctx, hh, p, knows, &price)
            {
                continue;
            }
            let mj = goods
                .get(f)
                .and_then(|d| d.fuel)
                .map_or(0.0, |x| x.mj_per_kg);
            let kwh = whole_ones * running_kw(p) * WORKED_HOURS;
            let room = make::holder_room(goods, stores, f).unwrap_or(f64::INFINITY);
            let kg = fuel_kg(kwh, mj, p.efficiency).min(room);
            if kg > 0.0 {
                fed.push((g, f, kg));
            }
        }
        fed
    }

    /// [`Self::engines_to_feed`] of household `household` by what it holds now, for tests.
    #[doc(hidden)]
    pub fn engines_to_feed_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Vec<(usize, usize, f64)> {
        self.household(household).map_or_else(Vec::new, |hh| {
            let knows = |t: usize| self.household_knows(&hh.members, t);
            let costs = || self.own_costs_of(ctx, hh);
            self.engines_to_feed(ctx, hh, &hh.stores, &knows, &costs)
        })
    }

    /// Whether household `hh` would gain by drive good `g` of power `p`, which it could feed
    /// ([`Self::could_feed`]; slice B17): over the years
    /// its life lasts at the work, the hours it would save on what the household makes and needs, by
    /// a powered way it knows and has the other tools for, are more than it costs. What it needs is
    /// the food its people eat in a year, and what its settlement asks for of its workshop's lines.
    fn drive_pays(
        &self,
        ctx: &Ctx,
        hh: &Household,
        (g, p): (usize, &GoodPower),
        knows: &dyn Fn(usize) -> bool,
        costs: &[Option<f64>],
    ) -> bool {
        let price = |x: usize| costs.get(x).copied().flatten();
        price(g)
            .zip(self.drive_kwh_h(ctx, hh, p, &price))
            .is_some_and(|(drive_h, kwh_h)| {
                self.drive_saves(ctx, hh, (g, p), kwh_h, knows, &price)
                    .is_some_and(|s| s.whole() > drive_h)
            })
    }

    /// The hours a kilowatt-hour of the work of a drive of power `p` would cost household `hh` at
    /// `price`, beside its own wear: nothing of the sky's, an engine's fuel, or what is paid for a
    /// motor's current. `None` where it can put no figure on it.
    pub(super) fn drive_kwh_h(
        &self,
        ctx: &Ctx,
        hh: &Household,
        p: &GoodPower,
        price: &dyn Fn(usize) -> Option<f64>,
    ) -> Option<f64> {
        let goods = &ctx.catalog.goods;
        match (p.source, p.fuel) {
            (PowerSource::Sky, _) => Some(0.0),
            (PowerSource::Fuel, Some(f)) => {
                let mj = goods
                    .get(f)
                    .and_then(|d| d.fuel)
                    .map_or(0.0, |x| x.mj_per_kg);
                fuel_h(goods, f, price).map(|h| h * fuel_kg(1.0, mj, p.efficiency))
            }
            (PowerSource::Current, _) if line_to(ctx.land, hh.id).is_some() => {
                food_h_per_kcal(goods, price).map(|h| h * wires::meter_kcal_kwh(ctx) / p.efficiency)
            }
            _ => None,
        }
    }

    /// What drive good `g` of power `p`, a kilowatt-hour of its work costing `kwh_h`, would save
    /// household `hh`: by the powered way it knows and has the other tools for that saves it most
    /// over the years. `None` where it has no such way it can put a figure on.
    pub(super) fn drive_saves(
        &self,
        ctx: &Ctx,
        hh: &Household,
        (g, p): (usize, &GoodPower),
        kwh_h: f64,
        knows: &dyn Fn(usize) -> bool,
        price: &dyn Fn(usize) -> Option<f64>,
    ) -> Option<Saves> {
        let catalog = ctx.catalog;
        let goods = &catalog.goods;
        let life_h = make::life_of(goods, g);
        let held = |t: usize| hh.stores.get(t).copied().unwrap_or(0.0);
        let shops: Vec<_> = self
            .firms
            .iter()
            .filter(|f| f.is_open() && f.owner == hh.id)
            .collect();
        let by = |r: &RecipeDef| {
            let &(out, per) = r.outputs.first()?;
            let shop = shops
                .iter()
                .find(|f| f.lines.iter().any(|&l| usize::from(l) == out));
            let tooled = |t: usize| {
                is_place(goods, r, t)
                    || make::tools_for(goods, t, &held) >= decide::MIN_TOOL
                    || shop.is_some_and(|f| self.station_for(goods, f.id, t) >= decide::MIN_TOOL)
            };
            if !r.tools.iter().any(|&t| is_place(goods, r, t))
                || !r.technique.is_none_or(knows)
                || (crew_of(goods, r) > 1 && shop.is_none())
                || !r.tools.iter().all(|&t| tooled(t))
            {
                return None;
            }
            let mut unit_h = r.unit_h * f64::from(crew_of(goods, r)) + r.kwh_per_unit * kwh_h;
            for &(x, a) in &r.inputs {
                unit_h += a * price(x)?;
            }
            let saves = price(out)? - unit_h / per.max(1e-9);
            let kwh_kg = r.kwh_per_unit / per.max(1e-9);
            let most = running_kw(p) * WORKED_HOURS * DAYS_PER_YEAR as f64;
            let kwh_year = (self.needs_a_year(ctx, hh, out, shop.is_some()) * kwh_kg).min(most);
            let years = (life_h / (kwh_year / p.rated_kw).max(1e-9)).min(MAX_DRIVE_YEARS);
            Some(Saves {
                year_h: saves * kwh_year / kwh_kg,
                years,
            })
        };
        catalog
            .recipes
            .iter()
            .filter_map(by)
            .filter(|s| !s.whole().is_nan())
            .max_by(|a, b| a.whole().total_cmp(&b.whole()))
    }

    /// The units of good `g` a year household `hh` has a use for: what its people would eat of it,
    /// for food; and, with a `shop` that makes it, what its settlement's market sold and was asked
    /// for in vain.
    fn needs_a_year(&self, ctx: &Ctx, hh: &Household, g: usize, shop: bool) -> f64 {
        let year = DAYS_PER_YEAR as f64;
        let eaten = match ctx.catalog.goods.get(g) {
            Some(d) if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 => {
                hh.members.len() as f64 * ctx.params.household.daily_kcal_per_person / d.kcal_per_kg
                    * year
            }
            _ => 0.0,
        };
        let market = hh.settlement.filter(|_| shop).and_then(|s| self.market(s));
        let asked = market.map_or(0.0, |m| {
            let of = |v: &[f64]| v.get(g).copied().unwrap_or(0.0);
            // A tally kept by half-life holds what comes in a day over ln 2 of it.
            let days = ctx.params.market.memory_days.max(1e-6) / std::f64::consts::LN_2;
            (of(&m.sold) + of(&m.unmet)) / days * year
        });
        eaten + asked
    }
}

/// What turns household `hh`'s machines, from the rules alone (B17): `None` for nothing; a wheel at
/// an installation of its own that is ready (`Some(None)`); or, without one, what stands in a
/// wheel's place, the sky's before an engine and an engine before a motor on a line whose current it
/// has food to pay for.
pub(super) fn turned_by(
    catalog: &Catalog,
    params: &PeopleParams,
    land: &Land,
    hh: &Household,
) -> Option<Option<value::Turned>> {
    let ready = |(i, x): (usize, &Installation)| x.owner == hh.id && land.installation_ready(i);
    if land.installations.iter().enumerate().any(ready) {
        return Some(None);
    }
    let goods = &catalog.goods;
    let held = |source| {
        goods.iter().enumerate().find_map(|(g, d)| {
            let p = d
                .power
                .filter(|p| p.source == source && is_other_drive(p))?;
            (turning(&hh.stores, g) > 0.0).then_some((g, p))
        })
    };
    let turned = |(drive, p): (usize, GoodPower), takes| value::Turned {
        drive,
        rated_kw: p.rated_kw,
        takes,
    };
    if let Some(sky) = held(PowerSource::Sky) {
        return Some(Some(turned(sky, None)));
    }
    if let Some((g, p)) = held(PowerSource::Fuel) {
        let fuel = p.fuel?;
        let mj = goods.get(fuel)?.fuel?.mj_per_kg;
        let takes = Some((fuel, fuel_kg(1.0, mj, p.efficiency)));
        return Some(Some(turned((g, p), takes)));
    }
    let (g, p) = held(PowerSource::Current)?;
    line_to(land, hh.id)?;
    let kcal = |f: usize| hh.stores.get(f).copied().unwrap_or(0.0).max(0.0) * goods[f].kcal_per_kg;
    let food = (0..goods.len())
        .filter(|&f| goods[f].purpose == GoodUse::Food && !goods[f].kept_back() && kcal(f) > 0.0)
        .max_by(|&a, &b| kcal(a).total_cmp(&kcal(b)).then(b.cmp(&a)))?;
    let kg = wires::METER_FOOD_DAYS_KWH * params.household.daily_kcal_per_person
        / goods[food].kcal_per_kg
        / p.efficiency;
    Some(Some(turned((g, p), Some((food, kg)))))
}

/// The lines from household `hh`'s hookup up to its station, the hookup's own first, where it is
/// not cut off and each of them is whole and unbroken.
fn line_to(land: &Land, hh: PermanentId) -> Option<Vec<&Line>> {
    let wires = &land.wires;
    let by = wires
        .hookups
        .iter()
        .find(|h| h.household == hh && !h.cut_off)?;
    let mut out: Vec<&Line> = Vec::new();
    let mut at = Some(by.line);
    while let Some(id) = at {
        let l = wires.lines.iter().find(|l| l.id == id)?;
        if l.broken || !l.whole() || out.iter().any(|x| x.id == id) {
            return None;
        }
        out.push(l);
        at = l.parent;
    }
    Some(out)
}

/// The hours a kilogram of fuel good `f` costs at `price`; where that puts none on it (a gas, a
/// coal from a pit), the hours its heat costs in the first fuel anyone burns.
fn fuel_h(goods: &[GoodDef], f: usize, price: &dyn Fn(usize) -> Option<f64>) -> Option<f64> {
    price(f).or_else(|| {
        let costs: Vec<Option<f64>> = (0..goods.len())
            .map(|g| {
                (goods[g].purpose == GoodUse::Fuel)
                    .then(|| price(g))
                    .flatten()
            })
            .collect();
        gas::fuel_hours(goods, &costs, f)
    })
}

/// The hours a kcal of food costs at `price`, in the cheapest food it puts a figure on.
fn food_h_per_kcal(goods: &[GoodDef], price: &dyn Fn(usize) -> Option<f64>) -> Option<f64> {
    let costs: Vec<Option<f64>> = (0..goods.len())
        .map(|g| {
            (goods[g].purpose == GoodUse::Food)
                .then(|| price(g))
                .flatten()
        })
        .collect();
    wires::hours_per_kcal(goods, &costs)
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
    /// one that holds such an engine whole. Such an engine, a drive of the sky's or a motor is also
    /// wanted, one, by a household that knows a way of making it and could feed it, for the ways of
    /// making it knows that take power, where the hours saved over its life are more than it costs
    /// (slice B17). A
    /// destructor's refuse is at hand where its polity's
    /// open tip holds some (ADR-0038 §5). A telegraph instrument (M11c) is wanted, one, by a
    /// household that knows a way of making it, where someone of it can write and someone of
    /// another settlement knows the technique of a recipe making it, a far office to be.
    pub(crate) fn cap_power_wants(
        &self,
        ctx: &Ctx,
        hh: &Household,
        knows: &dyn Fn(usize) -> bool,
        costs: &dyn Fn() -> Vec<Option<f64>>,
        wants: &mut [f64],
    ) {
        let holder = hh.id;
        let goods = &ctx.catalog.goods;
        let costs_once = std::cell::OnceCell::new();
        let recipe_known = |g: usize| {
            ctx.catalog
                .recipes
                .iter()
                .any(|r| r.outputs.iter().any(|&(o, _)| o == g) && r.technique.is_some_and(knows))
        };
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
        // An engine that burns a named fuel, held, to turn a dynamo.
        let named_engine = || {
            goods.iter().enumerate().any(|(g, d)| {
                d.power
                    .is_some_and(|p| p.source == PowerSource::Fuel && p.fuel.is_some())
                    && turning(&hh.stores, g) > 0.0
            })
        };
        let dynamo_known = || {
            goods.iter().enumerate().any(|(g, d)| {
                d.power.is_some_and(|p| p.source == PowerSource::Shaft) && recipe_known(g)
            })
        };
        let powered_known = || knows_powered_way(ctx.catalog, knows);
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
            // One it has is kept and mended while it knows a way that takes it and could feed it: what
            // its goods cost it already counts it.
            let pays = || {
                if !recipe_known(g) || sites() > 0 {
                    return false;
                }
                let costs = costs_once.get_or_init(costs);
                let price = |x: usize| costs.get(x).copied().flatten();
                self.could_feed(ctx, hh, p, knows, &price)
                    && (hh.stores.get(g).copied().unwrap_or(0.0) >= decide::MIN_TOOL
                        && powered_known()
                        || self.drive_pays(ctx, hh, (g, p), knows, costs))
            };
            let n = match (p.source, p.fuel) {
                (PowerSource::Water, _) => sites(),
                (PowerSource::Fuel, None) => pits(),
                (PowerSource::Fuel, Some(fuel)) => usize::from(
                    (sites() == 0
                        && recipe_known(g)
                        && dynamo_known()
                        && (hh.stores.get(fuel).copied().unwrap_or(0.0) > 0.0
                            || self.refuse_at_hand(ctx, hh, fuel)))
                        || pays(),
                ),
                (PowerSource::Sky | PowerSource::Current, _) => usize::from(pays()),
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
