//! Water mills a household sets by its own choice (M10a slice DR, third part; ADR-0033 §5-6). A
//! household one of whose people knows a way of making by falling water weighs, on its day of the
//! year, what that way would save it: the goods it made in the last year that the way makes,
//! each kilogram at what it costs the household now less what it would cost by the wheel. A
//! technique's answer to a need is read from its recipes, not authored. It seeks a site along a
//! reach near home where a headrace dug at a ditch's least fall from an intake to a wheel further
//! down leaves the wheel a fall of its own, and sets one where the hours saved over the years
//! exceed the digging and the wheel. The headrace is dug as a ditch is, by the same work; the
//! installation turns once it is dug, and only then does the household want a wheel for it.
//! Limitation: the mill is minded from home, so only a site within a ditch's reach of home is
//! weighed.

use super::drive::{DRIVE_HOURS, Water};
use super::*;
use crate::decide::MillFacts;
use crate::ledger::{Channel, Leg};
use crate::params::{GoodPower, PowerSource};
use crate::person::MillSeen;
use civ_land::RectCm;
use civ_land::ditches::DitchSegment;
use civ_land::earth::{EARTH_VERSION, EarthKind, Earthwork};
use civ_land::power::Installation;
use civ_land::water::surface_m;

/// Purpose tag for the day of the year a household weighs a mill.
const PURPOSE_MILL_REVIEW: u64 = 0x6d69_6c6c_7276_7631; // "millrvv1"
/// The least fall a wheel is set at, metres (a design prior: below half a metre an undershot
/// wheel in a small race turns too slowly to drive stones).
const MIN_HEAD_M: f64 = 0.5;
/// Hours a day a mill grinds while its people are about it (a design prior).
const MILL_HOURS_A_DAY: f64 = 8.0;
/// The least distance between two wheels, metres (a design prior: one fall drives one mill;
/// a wheel below another takes the water the first has spent its fall on).
const MILL_SPACING_M: f64 = 50.0;
/// The share of what a neighbour's mill grinds that its owner keeps (M10a slice DR, fourth
/// part): a tuning value (research 08-03 names "customer-owned inputs processed for a fee or
/// toll" but gives no figure; a sixteenth is a design prior).
pub(crate) const TOLL_SHARE: f64 = 1.0 / 16.0;
/// Hours a year keeping a mill asks: dressing its stones and clearing its race (a design prior,
/// logged as a NUDGE in PROJECT_PLAN: reckoned in the choice, not yet worked).
const MILL_UPKEEP_H: f64 = 100.0;
/// The fewest days between two counts from which a year's making is read.
const MIN_SEEN_DAYS: i64 = 180;

/// A way of making by falling water: its recipe, the wheel it turns on, and that wheel's power.
#[derive(Clone, Copy)]
pub(super) struct PoweredWay {
    pub recipe: usize,
    wheel: usize,
    power: GoodPower,
}

/// A neighbour's mill: an installation, or since B17 the home of a household whose engine or motor
/// turns the stones, by that household's id.
#[derive(Clone, Copy)]
struct Mill {
    id: PermanentId,
    owner: PermanentId,
    at: (f32, f32),
}

/// What there is to turn a mill for its owner's neighbours: its kilowatts, whatever is left of its
/// day, and the kilowatt-hours its day still holds.
#[derive(Clone, Copy)]
struct MillPower {
    kw: f64,
    left_kwh: f64,
}

/// The span a mill's kilowatts are read over, hours (a minute): so short that what is left of its
/// day does not lessen them.
const POWER_SPAN_H: f64 = 1.0 / 60.0;

/// Trips with grain to neighbours' mills, for the record (slice B29; counters, not saved, read by
/// no decision).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MillTrips {
    /// Sessions sat at a neighbour's mill, and those of them that ground something.
    pub trips: u64,
    pub ground: u64,
    /// The grain ground, the flour it gave and the owner's toll out of that, kilograms.
    pub grain_kg: f64,
    pub flour_kg: f64,
    pub toll_kg: f64,
    /// Hours sat there, without the walk.
    pub sat_h: f64,
    /// Hours the flour brought home would have cost its household by its own best way, less what
    /// the grain cost it, the toll paid: what the sitting and the walk are to be set against.
    pub spared_h: f64,
}

impl MillTrips {
    /// These trips and `other`'s together.
    pub fn and(&self, other: &MillTrips) -> MillTrips {
        MillTrips {
            trips: self.trips + other.trips,
            ground: self.ground + other.ground,
            grain_kg: self.grain_kg + other.grain_kg,
            flour_kg: self.flour_kg + other.flour_kg,
            toll_kg: self.toll_kg + other.toll_kg,
            sat_h: self.sat_h + other.sat_h,
            spared_h: self.spared_h + other.spared_h,
        }
    }

    /// The trips since they stood at `before`.
    pub fn since(&self, before: &MillTrips) -> MillTrips {
        MillTrips {
            trips: self.trips - before.trips,
            ground: self.ground - before.ground,
            grain_kg: self.grain_kg - before.grain_kg,
            flour_kg: self.flour_kg - before.flour_kg,
            toll_kg: self.toll_kg - before.toll_kg,
            sat_h: self.sat_h - before.sat_h,
            spared_h: self.spared_h - before.spared_h,
        }
    }
}

impl std::fmt::Display for MillTrips {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.trips == 0 {
            return f.write_str("none taken");
        }
        write!(
            f,
            "{} trips, {} of them grinding; {:.1} kg of grain ground, {:.1} kg of flour left as \
             toll; {:.1} h sat there for {:.1} h of grinding at home spared",
            self.trips, self.ground, self.grain_kg, self.toll_kg, self.sat_h, self.spared_h
        )
    }
}

/// A mill a household would set: its intake and wheel on a reach, the headrace between them, and
/// what it would bring the household a year and over its years, hours of its work.
struct MillPlan {
    reach: u32,
    intake: [f64; 2],
    wheel: [f64; 2],
    drop_m: f64,
    head_m: f64,
    race_m3s: f64,
    dig_h: f64,
    gain_h: f64,
    net_h: f64,
}

impl Population {
    /// The households whose day of the year it is weigh a mill (M10a slice DR), where the content
    /// has a way of making by falling water at all and one of their people knows it.
    pub(super) fn mills_day(&mut self, ctx: &mut Ctx, day: i64) {
        let ways = powered_ways(ctx.catalog);
        if ways.is_empty() {
            return;
        }
        let due: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
            .filter(|(_, x)| {
                ways.iter().any(|w| {
                    ctx.catalog.recipes[w.recipe]
                        .technique
                        .is_some_and(|t| self.household_knows(&x.members, t))
                })
            })
            .map(|(_, x)| x.id)
            .filter(|h| {
                Rng64::from_key(&[ctx.seed, PURPOSE_MILL_REVIEW, h.get()]).next_u64()
                    % DAYS_PER_YEAR as u64
                    == day.rem_euclid(DAYS_PER_YEAR) as u64
            })
            .collect();
        for h in due {
            self.review_mill(ctx, h, &ways);
        }
    }

    /// Household `household` weighs a mill now, whatever its day of the year: for tests.
    #[doc(hidden)]
    pub fn review_mill_for_tests(&mut self, ctx: &mut Ctx, household: PermanentId) {
        let ways = powered_ways(ctx.catalog);
        self.review_mill(ctx, household, &ways);
    }

    /// Household `household` counts what it has made that its known water ways make, reads a
    /// year's making from its last count, and sets the mill whose hours saved over its years
    /// most exceed its digging and its wheel, if any does: one to a household, and none while it
    /// digs a ditch or a headrace.
    fn review_mill(&mut self, ctx: &mut Ctx, household: PermanentId, ways: &[PoweredWay]) {
        let Some(x) = self.household(household) else {
            return;
        };
        let known: Vec<PoweredWay> = ways
            .iter()
            .copied()
            .filter(|w| {
                ctx.catalog.recipes[w.recipe]
                    .technique
                    .is_none_or(|t| self.household_knows(&x.members, t))
            })
            .collect();
        if x.members.is_empty() || known.is_empty() {
            return;
        }
        let mut outputs: Vec<usize> = known
            .iter()
            .filter_map(|w| ctx.catalog.recipes[w.recipe].outputs.first().map(|o| o.0))
            .collect();
        outputs.sort_unstable();
        outputs.dedup();
        let made: f64 = outputs.iter().map(|&g| x.flows.get(Flow::Made, g)).sum();
        let day = ctx.now.day_index();
        let seen = x.mill_seen;
        if let Some(x) = self.household_mut(household) {
            x.mill_seen = Some(MillSeen { day, kg: made });
        }
        let Some(seen) = seen.filter(|s| day - s.day >= MIN_SEEN_DAYS) else {
            return;
        };
        let x = self.household(household).expect("the household is there");
        let owns = ctx.land.installations.iter().any(|i| i.owner == household);
        let digging = ctx
            .land
            .earthworks
            .iter()
            .any(|e| e.household == household && e.kind == EarthKind::Ditch && e.done < 1.0);
        if owns || digging {
            return;
        }
        let kg_year = (made - seen.kg).max(0.0) * DAYS_PER_YEAR as f64 / (day - seen.day) as f64;
        if kg_year <= 0.0 {
            return;
        }
        // Each known way's saving a kilogram: what the good costs the household now (it has no
        // wheel, so by its other ways) less what the wheel's way would cost it.
        let costs = self.own_costs_of(ctx, x);
        let Some((way, saved)) = known
            .iter()
            .filter_map(|w| {
                let r = &ctx.catalog.recipes[w.recipe];
                let &(out, per) = r.outputs.first()?;
                let now = costs.get(out).copied().flatten()?;
                let mut by_wheel = r.unit_h;
                for &(g, amount) in &r.inputs {
                    by_wheel += costs.get(g).copied().flatten()? * amount;
                }
                Some((*w, now - by_wheel / per.max(1e-9)))
            })
            .filter(|(_, s)| *s > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return;
        };
        // A mill of its own spares only what grinding at a neighbour's for its toll would not
        // (M10a slice DR, fourth part): the toll's flour and a round trip for each load, by the
        // way it would grind and only where neighbours grind that way for a toll.
        let key = x.settlement.unwrap_or(x.id);
        let by_toll = toll_ways(ctx.catalog)
            .iter()
            .any(|w| w.recipe == way.recipe)
            .then(|| self.nearest_mill(ctx, x, key, std::slice::from_ref(&way)))
            .flatten();
        let saved = match by_toll {
            None => saved,
            Some((_, w, _, walk_min)) => {
                let r = &ctx.catalog.recipes[w.recipe];
                let by_toll = r.inputs.first().zip(r.outputs.first()).and_then(
                    |(&(_, per_in), &(out, per))| {
                        let now = costs.get(out).copied().flatten()?;
                        let mut by_mill = r.unit_h;
                        for &(g, amount) in &r.inputs {
                            by_mill += costs.get(g).copied().flatten()? * amount;
                        }
                        let loads = per_in / ctx.params.household.carry_kg.max(1e-9);
                        let walk_h = 2.0 * walk_min / 60.0 * loads;
                        let kept = per * (1.0 - TOLL_SHARE);
                        Some(now - (by_mill + walk_h) / kept.max(1e-9))
                    },
                );
                saved - by_toll.unwrap_or(0.0).max(0.0)
            }
        };
        if saved <= 0.0 {
            return;
        }
        let Some(wheel_h) = costs.get(way.wheel).copied().flatten() else {
            return;
        };
        let home = [f64::from(x.home.0), f64::from(x.home.1)];
        let Some(p) = mill_site(ctx, household, home, &way, kg_year, saved, wheel_h) else {
            return;
        };
        let dp = &ctx.params.ditches;
        let work = ctx.ids.allocate();
        // The headrace is a ditch from the intake to the wheel that waters no field: its field is
        // its own work, so it never takes water as a ditch does (the wheel's water returns to the
        // river at its tail, `civ_land::power`).
        ctx.land
            .ditches
            .push(race(work, p.reach, p.intake, p.wheel, dp, p.drop_m));
        let rect = RectCm {
            x: ((p.intake[0] - 1.0) * 100.0).max(0.0) as i32,
            y: ((p.intake[1] - 1.0) * 100.0).max(0.0) as i32,
            w: 200,
            h: 200,
        };
        ctx.land.earthworks.push(Earthwork {
            id: work,
            kind: EarthKind::Ditch,
            rect,
            level_cm: 0,
            side_run_cm: (dp.side_run * 100.0).round() as u16,
            plot: None,
            deposit: None,
            heap: None,
            household,
            cut_m3: 0.0,
            done: 0.0,
            version: EARTH_VERSION,
            begun: ctx.now,
        });
        ctx.land.installations.push(Installation {
            id: work,
            reach: p.reach,
            at: p.wheel,
            head_m: p.head_m,
            race_m3s: p.race_m3s,
            efficiency: way.power.efficiency,
            rated_kw: way.power.rated_kw,
            owner: household,
            building: None,
        });
        let worth = (p.gain_h / p.dig_h.max(1e-6)) as f32;
        if let Some(x) = self.household_mut(household) {
            x.ditch_worth = worth;
        }
    }

    /// The working mill of another household of household `x`'s settlement nearest it by its
    /// people's walk, if any (M10a slice DR, fourth part): the mill, the way it grinds by, the
    /// power there is for it now, and the walk there, minutes. A mill works whose headrace is
    /// dug, whose owner holds a wheel for one of the ways and whose river turns it today; or, since
    /// B17, whose owner's engine or motor turns, where it took to grinding for a toll at midnight;
    /// and whose day still holds a unit's grinding.
    fn nearest_mill(
        &self,
        ctx: &Ctx,
        x: &Household,
        field_key: PermanentId,
        ways: &[PoweredWay],
    ) -> Option<(Mill, PoweredWay, MillPower, f64)> {
        let reach = &self.homes.get(&field_key)?.reach;
        let mut best: Option<(Mill, PoweredWay, MillPower, f64)> = None;
        let day = ctx.now.day_index();
        let wheels = ctx.land.installations.iter().enumerate();
        let wheels = wheels
            .filter(|&(i, _)| ctx.land.installation_ready(i))
            .map(|(_, m)| Mill {
                id: m.id,
                owner: m.owner,
                at: (m.at[0] as f32, m.at[1] as f32),
            });
        let engines = self
            .drive_days
            .iter()
            .filter(|(_, d)| d.mill && d.day == day)
            .filter_map(|(&h, _)| self.household(h))
            .map(|o| Mill {
                id: o.id,
                owner: o.id,
                at: o.home,
            });
        for m in wheels.chain(engines) {
            if m.owner == x.id {
                continue;
            }
            let Some(owner) = self.household(m.owner) else {
                continue;
            };
            if !Self::grinds_for(owner, x) {
                continue;
            }
            let Some(way) = Self::miller_way(ways, owner, m.id == m.owner) else {
                continue;
            };
            let water = Self::miller_water((m.id != m.owner).then_some(m.id));
            let gives = |hours| self.shaft(ctx, m.owner, f64::INFINITY, hours, water).kwh;
            let power = MillPower {
                kw: gives(POWER_SPAN_H) / POWER_SPAN_H,
                left_kwh: gives(DRIVE_HOURS),
            };
            if power.kw <= 0.0 || power.left_kwh < ctx.catalog.recipes[way.recipe].kwh_per_unit {
                continue;
            }
            let Some(secs) = reach.seconds_to(cell_of(ctx.map, m.at)) else {
                continue;
            };
            let walk = f64::from(secs) / 60.0;
            if best.as_ref().is_none_or(|b| walk < b.3) {
                best = Some((m, way, power, walk));
            }
        }
        best
    }

    /// Whether `owner` grinds at its mill for household `x`: another of its settlement with someone
    /// living in it.
    fn grinds_for(owner: &Household, x: &Household) -> bool {
        owner.id != x.id && !owner.members.is_empty() && owner.settlement == x.settlement
    }

    /// Units of `r`, grinding for a toll, whose flour kept brings that in `stores`, household
    /// `x`'s, up to its days' store.
    fn units_wanted(
        ctx: &Ctx,
        x: &Household,
        stores: &[f64],
        r: &crate::params::RecipeDef,
    ) -> Option<f64> {
        let &(flour, per) = r.outputs.first()?;
        let flour_kcal = ctx.catalog.goods.get(flour)?.kcal_per_kg;
        if flour_kcal <= 0.0 || per <= 0.0 {
            return None;
        }
        let day_kcal = x.members.len() as f64 * ctx.params.household.daily_kcal_per_person;
        let target = ctx.params.household.processed_food_days * day_kcal / flour_kcal;
        let short = target - stores.get(flour).copied().unwrap_or(0.0);
        Some((short / (per * (1.0 - TOLL_SHARE))).max(0.0))
    }

    /// Hours of grinding at neighbours' mills that members of `x` other than `who` have set out for
    /// and not yet done.
    fn grinding_ahead_h(&self, x: &Household, who: Option<PermanentId>) -> f64 {
        x.members
            .iter()
            .filter(|&&m| Some(m) != who)
            .filter_map(|&m| self.person(m))
            .filter(|p| matches!(p.act.target, Target::Mill(_)))
            .flat_map(|p| p.act.steps.iter().skip(usize::from(p.act.step)))
            .map(|s| match *s {
                Step::Work { minutes } => f64::from(minutes) / 60.0,
                _ => 0.0,
            })
            .sum()
    }

    /// Hours each unit of `r` ground at a neighbour's mill spares a household its goods cost
    /// `costs`, `sat_h` of them spent there: what the flour it keeps of it costs it now, less the
    /// grain and that sitting.
    fn spared_h(costs: &[Option<f64>], r: &crate::params::RecipeDef, sat_h: f64) -> Option<f64> {
        let &(flour, per) = r.outputs.first()?;
        let now_h = costs.get(flour).copied().flatten()?;
        let mut by_mill = sat_h;
        for &(g, amount) in &r.inputs {
            by_mill += costs.get(g).copied().flatten()? * amount;
        }
        // A unit gives its flour less the toll: what each kilogram brought home spares.
        Some(now_h * (per * (1.0 - TOLL_SHARE)) - by_mill)
    }

    /// What turns a mill for the owner's neighbours: at a wheel, the water at `site` alone, whatever
    /// else its owner has, as water costs nothing and its fuel does; otherwise the engine or motor
    /// its owner weighed and opened for the day.
    fn miller_water(site: Option<PermanentId>) -> Water {
        site.map_or(Water::Not, Water::At)
    }

    /// The way of `ways` that `owner`'s mill grinds by: one it holds a wheel for, or, at an `engine`
    /// or a motor, the first.
    fn miller_way(ways: &[PoweredWay], owner: &Household, engine: bool) -> Option<PoweredWay> {
        ways.iter().copied().find(|w| {
            engine || owner.stores.get(w.wheel).copied().unwrap_or(0.0) >= decide::MIN_TOOL
        })
    }

    /// The neighbour's mill household `x`'s people could grind its grain at, as their decision
    /// sees it (M10a slice DR, fourth part): none in the dark, for a household with a working
    /// mill of its own, or one with no grain to grind or no want of flour; otherwise the nearest
    /// working mill of its settlement, the grain one of them would carry there (no more than a
    /// load, the grain held, what the mill's day still holds, or what brings its flour up to its
    /// days' store beyond what others of them than `who` have set out to grind), the hours that
    /// takes at the mill's power, and the hours of its own grinding each of them spares beyond
    /// itself, the mill's toll counted at what flour costs the household: none where the sitting
    /// costs more than it spares.
    pub(super) fn mill_facts(
        &self,
        ctx: &Ctx,
        (x, who): (&Household, Option<PermanentId>),
        field_key: PermanentId,
        dark: bool,
    ) -> Option<MillFacts> {
        if dark || (ctx.land.installations.is_empty() && !self.drive_days.values().any(|d| d.mill))
        {
            return None;
        }
        let owns = ctx
            .land
            .installations
            .iter()
            .enumerate()
            .any(|(i, m)| m.owner == x.id && ctx.land.installation_ready(i));
        if owns {
            return None;
        }
        let ways = toll_ways(ctx.catalog);
        let (mill, way, power, walk_min) = self.nearest_mill(ctx, x, field_key, &ways)?;
        let r = &ctx.catalog.recipes[way.recipe];
        let &(grain, per_in) = r.inputs.first()?;
        if per_in <= 0.0 {
            return None;
        }
        // The hours a unit keeps whoever brought it there: the wheel's, if it is slower than hands.
        let unit_hours = r.unit_h.max(r.kwh_per_unit / power.kw.max(1e-9));
        let stores = stores_now(x, ctx.now, ctx.params, &ctx.catalog.goods);
        let wanted = Self::units_wanted(ctx, x, &stores, r)?;
        let units = (ctx.params.household.carry_kg / per_in)
            .min(stores.get(grain).copied().unwrap_or(0.0) / per_in)
            .min(power.left_kwh / r.kwh_per_unit.max(1e-9))
            .min(wanted - self.grinding_ahead_h(x, who) / unit_hours);
        if units < 1.0 {
            return None;
        }
        let saved = Self::spared_h(&self.own_costs_of(ctx, x), r, unit_hours)?;
        if saved <= 0.0 {
            return None;
        }
        Some(MillFacts {
            mill: mill.id,
            at: mill.at,
            walk_min,
            left_h: units * unit_hours,
            saves_per_hour: saved / unit_hours,
        })
    }

    /// Minutes of grinding left for person `h` on trip `cand` to a neighbour's mill, as a member who
    /// weighed it now would find: none once their household wants no more flour or the wheel's day
    /// is spent (slice B29; ADR-0032 §2). `None` if `cand` is no trip to a mill.
    pub(super) fn mill_minutes(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        cand: &decide::Candidate,
    ) -> Option<u32> {
        let Target::Mill(mill) = cand.scored.target else {
            return None;
        };
        let p = self.people.get(h)?;
        let who = p.id;
        let x = self.household(p.household)?.clone();
        let (field_key, _) = self.walking_field_of(ctx, (x.id, x.settlement, x.home));
        let left = self
            .mill_facts(ctx, (&x, Some(who)), field_key, false)
            .filter(|f| f.mill == mill)
            .map_or(0.0, |f| (f.left_h * 60.0).round().max(1.0));
        Some(left as u32)
    }

    /// The mill person `who`'s household would grind at, as their decision sees it: for tests.
    #[doc(hidden)]
    pub fn mill_facts_for_tests(&self, ctx: &Ctx, who: PermanentId) -> Option<MillFacts> {
        let x = self.household(self.person(who)?.household)?;
        let key = x.settlement.unwrap_or(x.id);
        self.mill_facts(ctx, (x, Some(who)), key, false)
    }

    /// `minutes` of person `who` grinding their household's grain at mill `mill`: for tests.
    #[doc(hidden)]
    pub fn mill_grind_for_tests(
        &mut self,
        ctx: &mut Ctx,
        who: PermanentId,
        mill: PermanentId,
        minutes: u32,
    ) {
        if let Some(&h) = self.index.get(&who) {
            self.mill_grind(ctx, h, mill, minutes);
        }
    }

    /// `minutes` of person `h` grinding their household's grain at mill `mill` (M10a slice DR,
    /// fourth part): as much as the session, the mill's power today, a load of the grain held and
    /// the flour they still want allow, the flour theirs but the toll, which goes to the mill's
    /// owner; the owner's wheel
    /// wears by the hours it turned, or its engine burns its fuel and wears (B17).
    pub(super) fn mill_grind(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        mill: PermanentId,
        minutes: u32,
    ) {
        let site = ctx.land.installations.iter().position(|m| m.id == mill);
        // Without a wheel there, an engine's or a motor's owner grinds for others that day.
        let owner = match site {
            Some(i) => ctx.land.installations[i].owner,
            None => mill,
        };
        let day = ctx.now.day_index();
        let open = match site {
            Some(i) => ctx.land.installation_ready(i),
            None => self.drive_day(mill, day).is_some_and(|d| d.mill),
        };
        let Some(p) = self.people.get(h) else {
            return;
        };
        let household = p.household;
        let hours = f64::from(minutes) / 60.0;
        let lived = usize::from(self.resolving);
        self.mill_trips[lived].trips += 1;
        self.mill_trips[lived].sat_h += hours;
        // It may have changed hands, been sold its wheel or lost its people since they set off.
        let ways = toll_ways(ctx.catalog);
        let way = self
            .household(owner)
            .zip(self.household(household))
            .filter(|(o, x)| open && Self::grinds_for(o, x))
            .and_then(|(o, _)| Self::miller_way(&ways, o, site.is_none()));
        let Some(way) = way else {
            return;
        };
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let r = &ctx.catalog.recipes[way.recipe];
        let (Some(&(grain, per_in)), Some(&(flour, per))) = (r.inputs.first(), r.outputs.first())
        else {
            return;
        };
        // The flour may have come in another way since they set off.
        let short = self.household(household).and_then(|x| {
            let stores = stores_now(x, now, params, goods);
            Self::units_wanted(ctx, x, &stores, r)
        });
        let wanted = make::units_in(r, f64::from(minutes), 1.0)
            .min(params.household.carry_kg / per_in.max(1e-9))
            .min(short.unwrap_or(0.0));
        self.settle_yards(ctx, owner, r);
        let water = Self::miller_water(site.map(|_| mill));
        let session = self.session_by(ctx, owner, r, (hours, wanted), water);
        let costs = self.household(household).map(|x| self.own_costs_of(ctx, x));
        let mut units = session.units;
        let mut toll = 0.0;
        if let Some(x) = self
            .hh_index
            .get(&household)
            .and_then(|&hd| self.households.get_mut(hd))
        {
            let members = x.members.len().max(1);
            x.settle_stores(now, goods, &home_hearth(params, members));
            x.stores.resize(goods.len(), 0.0);
            units = units.min(x.stores[grain] / per_in.max(1e-9));
            if units <= 0.0 {
                return;
            }
            let before = x.stores.clone();
            x.stores[grain] -= units * per_in;
            x.stores[flour] += units * per;
            toll = units * per * TOLL_SHARE;
            x.flows
                .add_changes(&before, &x.stores, Flow::Made, Flow::Used);
        }
        if units <= 0.0 {
            return;
        }
        // The toll is the owner's, by the ledger (a transfer the customer's store covers).
        let legs = [Leg {
            from: household,
            to: owner,
            good: flour,
            amount: toll,
        }];
        self.transfer(now, params, goods, &legs, Channel::Toll);
        let told = &mut self.mill_trips[lived];
        told.ground += 1;
        told.grain_kg += units * per_in;
        told.flour_kg += units * per;
        told.toll_kg += toll;
        let spared = costs.and_then(|c| Self::spared_h(&c, r, 0.0));
        told.spared_h += units * spared.unwrap_or(0.0);
        // The wheel turned for the hours the grinding took at its power, and what else turned the
        // stones wears by what it gave.
        self.settle_session(ctx, owner, r, &session, units);
        let kw = site.map_or(0.0, |i| ctx.land.installation_kw(ctx.land_params, i));
        let turned = units * r.kwh_per_unit / kw.max(1e-9);
        if let Some(o) = self
            .hh_index
            .get(&owner)
            .and_then(|&hd| self.households.get_mut(hd))
        {
            let members = o.members.len().max(1);
            o.settle_stores(now, goods, &home_hearth(params, members));
            o.stores.resize(goods.len(), 0.0);
            let before = o.stores.clone();
            for (g, kg) in make::wear(
                &mut o.stores,
                goods,
                &session.worn(goods, r),
                turned.min(hours),
            ) {
                o.midden.discard(g, kg);
            }
            o.flows
                .add_changes(&before, &o.stores, Flow::Made, Flow::Worn);
        }
    }
}

/// The hours digging a headrace along `line`, from its intake to its wheel, really asks (slice
/// B29): its bed falls `drop_m` over its length from a ditch's depth under the river, and each
/// stretch of it is dug, or banked up, as a ditch so much deeper as the ground there stands over or
/// under its brim (a lake's bed where it crosses one, for that is what a bank is raised from);
/// and across the river at its intake, `river_m` wide, goes a low weir as high as the race is deep,
/// which holds back its pond.
pub(super) fn race_hours(
    map: &WorldMap,
    dp: &crate::irrigation::DitchPlanParams,
    line: ([f64; 2], [f64; 2]),
    drop_m: f64,
    river_m: f64,
) -> f64 {
    let (a, b) = line;
    let length = (a[0] - b[0]).hypot(a[1] - b[1]);
    let steps = (length * 4.0 / f64::from(map.cell_size_m)).ceil().max(1.0) as u32;
    let each = length / f64::from(steps);
    let brim = surface_m(map, cell_of(map, (a[0] as f32, a[1] as f32)));
    let race: f64 = (0..steps)
        .map(|i| {
            let t = (f64::from(i) + 0.5) / f64::from(steps);
            let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            let over = civ_land::height_at(map, x as f32, y as f32) - (brim - drop_m * t);
            let deep = crate::irrigation::DitchPlanParams {
                depth_m: dp.depth_m + over.abs(),
                ..dp.clone()
            };
            deep.dig_hours(each)
        })
        .sum();
    race + dp.dig_hours(river_m)
}

/// The hours digging ditch `d` takes: a headrace's, whose work an installation shares, by the
/// ground it runs through ([`race_hours`]); any other's by its length.
pub(super) fn digging_h(ctx: &Ctx, d: &DitchSegment) -> f64 {
    let dp = &ctx.params.ditches;
    if !ctx.land.installations.iter().any(|x| x.id == d.work) {
        return dp.dig_hours(d.length_m());
    }
    let reach = ctx.map.reaches.get(d.reach as usize);
    let river_m = reach.map_or(0.0, |r| f64::from(r.width_m));
    race_hours(ctx.map, dp, (d.a, d.b), d.drop_m, river_m)
}

/// The best site for a mill of way `way` for household `holder` at `home` that makes
/// `kg_year` of its good a year and would save `saved` hours on each kilogram, its wheel
/// costing it `wheel_h` (M10a slice DR): an intake on any reach and a wheel further down it,
/// both within a ditch's longest of home, the wheel on the bank beside the river cell its
/// water falls back to and no nearer another wheel than `MILL_SPACING_M`, joined by a
/// headrace falling at a ditch's least gradient that leaves the wheel at least `MIN_HEAD_M`
/// of fall and crosses no field, plot or well. The fall is from water to water, a lake's surface or
/// the sea's where the river ends in one. The wheel's power is reckoned at its reach's flow in the
/// leanest month of a middling year (`civ_land::Water::low_flow_share`); a mill that cannot grind all the household makes saves on what it can, less
/// `MILL_UPKEEP_H` a year. Of those, the one whose gain over a ditch's years most exceeds its
/// wheel and the digging its ground really asks ([`race_hours`]).
fn mill_site(
    ctx: &Ctx,
    holder: PermanentId,
    home: [f64; 2],
    way: &PoweredWay,
    kg_year: f64,
    saved: f64,
    wheel_h: f64,
) -> Option<MillPlan> {
    let dp = &ctx.params.ditches;
    let lp = &ctx.land_params.ditches;
    let map = ctx.map;
    let r = &ctx.catalog.recipes[way.recipe];
    let per = r.outputs.first().map_or(0.0, |o| o.1);
    if r.kwh_per_unit <= 0.0 || per <= 0.0 {
        return None;
    }
    let cell = f64::from(map.cell_size_m);
    let centre = |c: u32| {
        [
            (f64::from(c % map.width) + 0.5) * cell,
            (f64::from(c / map.width) + 0.5) * cell,
        ]
    };
    let near = |p: [f64; 2]| (p[0] - home[0]).hypot(p[1] - home[1]) <= dp.max_length_m;
    let low = ctx.land.low_flow_share(ctx.land_params);
    let taken = |p: [f64; 2]| {
        ctx.land
            .installations
            .iter()
            .any(|x| (x.at[0] - p[0]).hypot(x.at[1] - p[1]) < MILL_SPACING_M)
    };
    let mut best: Option<MillPlan> = None;
    for (ri, reach) in map.reaches.iter().enumerate() {
        let flow = f64::from(reach.discharge_m3s) * low;
        let river_m = f64::from(reach.width_m);
        for (i, &a) in reach.cells.iter().enumerate() {
            let intake = centre(a);
            if !near(intake) {
                continue;
            }
            for &b in &reach.cells[i + 1..] {
                let tail = centre(b);
                if (intake[0] - tail[0]).hypot(intake[1] - tail[1]) > dp.max_length_m {
                    break;
                }
                // The wheel stands on the bank beside the river where its water falls back.
                let Some(wheel) = bank(map, b, home).map(centre) else {
                    continue;
                };
                let length = (intake[0] - wheel[0]).hypot(intake[1] - wheel[1]);
                if length <= 0.0 || length > dp.max_length_m || !near(wheel) || taken(wheel) {
                    continue;
                }
                let drop = lp.min_gradient * length;
                let head = surface_m(map, a as usize) - surface_m(map, b as usize) - drop;
                if head < MIN_HEAD_M {
                    continue;
                }
                let probe = race(holder, ri as u32, intake, wheel, dp, drop);
                let race_m3s = probe.capacity_m3s(lp);
                let kw = Installation {
                    id: holder,
                    reach: ri as u32,
                    at: wheel,
                    head_m: head,
                    race_m3s,
                    efficiency: way.power.efficiency,
                    rated_kw: way.power.rated_kw,
                    owner: holder,
                    building: None,
                }
                .power_kw(flow, lp.max_share);
                let can_kg = kw * MILL_HOURS_A_DAY * DAYS_PER_YEAR as f64 / r.kwh_per_unit * per;
                let gain_h = saved * kg_year.min(can_kg);
                let left_h =
                    |dig_h: f64| (gain_h - MILL_UPKEEP_H) * dp.life_years - dig_h - wheel_h;
                let beaten =
                    |net_h: f64| net_h <= 0.0 || best.as_ref().is_some_and(|p| p.net_h >= net_h);
                // Through level ground a race asks least, so a site that would not do even there is
                // measured no further.
                if beaten(left_h(dp.dig_hours(length + river_m))) {
                    continue;
                }
                let dig_h = race_hours(map, dp, (intake, wheel), drop, river_m);
                let net_h = left_h(dig_h);
                if beaten(net_h) {
                    continue;
                }
                if !super::ditches::line_clear(ctx, holder, intake, wheel) {
                    continue;
                }
                best = Some(MillPlan {
                    reach: ri as u32,
                    intake,
                    wheel,
                    drop_m: drop,
                    head_m: head,
                    race_m3s,
                    dig_h,
                    gain_h,
                    net_h,
                });
            }
        }
    }
    best
}

/// The land cell beside river cell `c` nearest `home`, if any: where a wheel taking its fall
/// there stands.
fn bank(map: &civ_world::WorldMap, c: u32, home: [f64; 2]) -> Option<u32> {
    let (w, h) = (i64::from(map.width), i64::from(map.height));
    let (x, y) = (i64::from(c) % w, i64::from(c) / w);
    let cell = f64::from(map.cell_size_m);
    let mut best: Option<(f64, u32)> = None;
    for (dx, dy) in [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ] {
        let (nx, ny) = (x + dx, y + dy);
        if nx < 0 || ny < 0 || nx >= w || ny >= h {
            continue;
        }
        let n = (ny * w + nx) as u32;
        if map.water.get(n as usize) != Some(&civ_world::WATER_LAND) {
            continue;
        }
        let far = ((nx as f64 + 0.5) * cell - home[0]).hypot((ny as f64 + 0.5) * cell - home[1]);
        if best.is_none_or(|(d, _)| far < d) {
            best = Some((far, n));
        }
    }
    best.map(|(_, n)| n)
}

/// The ways of making by falling water in the catalog that a household works at its own mill:
/// recipes that ask power and name a fixed tool that turns on water, with that tool and its
/// power, leaving out those whose machine wants a crew, which only a works works (M10a slice DT).
fn powered_ways(catalog: &crate::params::Catalog) -> Vec<PoweredWay> {
    catalog
        .recipes
        .iter()
        .enumerate()
        .filter(|(_, r)| r.kwh_per_unit > 0.0 && crate::make::crew_of(&catalog.goods, r) <= 1)
        .filter_map(|(i, r)| {
            r.tools.iter().find_map(|&t| {
                let power = catalog.goods.get(t)?.power?;
                (power.source == PowerSource::Water).then_some(PoweredWay {
                    recipe: i,
                    wheel: t,
                    power,
                })
            })
        })
        .collect()
}

/// The water ways a neighbour grinds at another's mill for a toll: those that make a food, as
/// grinding grain to flour does (M10a slice DR, fourth part). Grinding clinker to cement turns
/// on water too (M11e, first part), but nobody carries their grain to it.
pub(super) fn toll_ways(catalog: &crate::params::Catalog) -> Vec<PoweredWay> {
    powered_ways(catalog)
        .into_iter()
        .filter(|w| {
            catalog.recipes[w.recipe]
                .outputs
                .first()
                .and_then(|&(g, _)| catalog.goods.get(g))
                .is_some_and(|g| g.kcal_per_kg > 0.0)
        })
        .collect()
}

/// A headrace from `intake` to `wheel` on reach `reach`, of a ditch's section, its bed falling
/// `drop_m`: a ditch whose field is its own work.
fn race(
    work: PermanentId,
    reach: u32,
    intake: [f64; 2],
    wheel: [f64; 2],
    dp: &crate::irrigation::DitchPlanParams,
    drop_m: f64,
) -> DitchSegment {
    DitchSegment {
        work,
        reach,
        field: work,
        a: intake,
        b: wheel,
        bottom_m: dp.bottom_m,
        depth_m: dp.depth_m,
        side_run: dp.side_run,
        drop_m,
        weeds: 0.0,
        silt_m: 0.0,
        open: false,
        taken_m3: 0.0,
        kept_m3: 0.0,
        seeped_m3: 0.0,
        returned_m3: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::irrigation::DitchPlanParams;
    use civ_world::Lake;

    /// Slice B29: a race through level ground asks a ditch's digging and its weir's; one through a
    /// rise, or over a hollow, what the ground there asks besides; and at a lake it is dug from the
    /// water, not from the bed.
    #[test]
    fn a_race_is_dug_by_the_ground_it_runs_through_and_from_the_water_it_takes() {
        let (mut map, _) = a_brook_joining_a_river();
        let dp = DitchPlanParams::default();
        // From one cell's middle to another's, ten cells of eight metres on.
        let (a, b) = ([12.0, 20.0], [92.0, 20.0]);
        let hours = |map: &WorldMap, drop_m, river_m| race_hours(map, &dp, (a, b), drop_m, river_m);
        assert!((hours(&map, 0.0, 0.0) - dp.dig_hours(80.0)).abs() < 1e-6);
        let weir = hours(&map, 0.0, 6.0) - hours(&map, 0.0, 0.0);
        assert!((weir - dp.dig_hours(6.0)).abs() < 1e-6);
        // A cell of its way two metres over the rest, or under it: eight metres of a ditch 2.4 m
        // deep in place of one 0.4 m deep.
        let deep = DitchPlanParams {
            depth_m: 2.4,
            ..dp.clone()
        };
        let more = deep.dig_hours(8.0) - dp.dig_hours(8.0);
        let level = map.elevation.clone();
        for by in [2.0, -2.0] {
            map.elevation[2 * 32 + 6] = 100.0 + by;
            let asked = hours(&map, 0.0, 0.0) - dp.dig_hours(80.0);
            assert!(
                (asked - more).abs() < 1e-3,
                "{asked} h of {more} for {by} m"
            );
        }
        map.elevation = level;
        // Its intake in a lake whose water stands level with the land over a bed ten metres down:
        // the cell it leaves by is banked up from that bed, and the rest runs level.
        let inlet = 2 * 32 + 1;
        map.water[inlet] = WATER_LAKE;
        map.lake_id[inlet] = 1;
        map.elevation[inlet] = 90.0;
        map.lakes.push(Lake {
            id: 1,
            level_m: 100.0,
            spill_m: 100.0,
            closed: false,
            cell_count: 1,
            area_m2: 64.0,
            volume_m3: 640.0,
            catchment_m2: 64.0,
            outlet_cell: None,
            centroid_m: (12.0, 20.0),
        });
        let sunk = DitchPlanParams {
            depth_m: 10.4,
            ..dp.clone()
        };
        let asked = hours(&map, 0.0, 0.0) - dp.dig_hours(80.0);
        // Half a cell of it lies over the lake.
        let bank = sunk.dig_hours(4.0) - dp.dig_hours(4.0);
        assert!((asked - bank).abs() < 1e-3, "{asked} h of {bank}");
    }
}
