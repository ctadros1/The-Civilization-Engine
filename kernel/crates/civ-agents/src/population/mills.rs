//! Water mills a household sets by its own choice (M10a slice DR, third part; ADR-0033 §5-6). A
//! household one of whose people knows a way of making by falling water weighs, on its day of the
//! year, what a wheel of its own would be worth to it (slice B29). A technique's answer to a need is
//! read from its recipes, not authored. It seeks a site along a reach near home where a headrace dug
//! at a ditch's least fall from an intake to a wheel further down leaves the wheel a fall of its
//! own, and sets one where the hours spared over the years exceed the digging and the wheel. At each
//! site it reckons the wheel's power at low water; the flour its people grind in a year, by the
//! hours they lately gave to grinding, each kilogram at what it costs them now less what it would
//! by that wheel; and the toll of the neighbours who would come, by the rule their own trip to a
//! mill is weighed by. The headrace is dug as a ditch is, by the same work; the installation turns
//! once it is dug, and only then does the household want a wheel for it. What came of the weighing
//! is kept for whoever asks why it set none ([`MillWeighed`]). A labelled scenario's bands are given
//! one on the first day (slice B10), at the site found by the same weighing and refused by it.
//! Limitation: the mill is minded from home, so only a site within a ditch's reach of home is
//! weighed.

use super::drive::{DRIVE_HOURS, Water};
use super::*;
use crate::decide::MillFacts;
use crate::ledger::{Channel, Leg};
use crate::params::{GoodPower, PowerSource};
use crate::person::MillSeen;
use crate::value;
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
/// The fewest days of a household's tallies a year's grinding is read from, a season's (NUDGE: what
/// it ground in a few weeks says little of its year).
const MIN_SEEN_DAYS: i64 = 90;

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

/// What a mill was reckoned at (slice B29): its wheel's power at low water, its fall and its race;
/// the kilograms a year it would grind for its owner; the neighbours who would come, and what they
/// would grind there; the hours a year all that spares its owner, the toll among them and the
/// mill's keeping not yet taken off; and the hours its race and its wheel cost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MillReckoning {
    pub kw: f64,
    pub head_m: f64,
    pub race_m: f64,
    pub own_kg: f64,
    pub homes: u32,
    pub custom_kg: f64,
    pub gain_h: f64,
    pub dig_h: f64,
    pub wheel_h: f64,
}

impl MillReckoning {
    /// The kilograms of its neighbours' flour its owner would keep in a year.
    pub fn toll_kg(&self) -> f64 {
        self.custom_kg * TOLL_SHARE
    }

    /// The hours it would leave its owner over `years` years, its race, its wheel and its keeping
    /// paid for.
    fn net_h(&self, years: f64) -> f64 {
        (self.gain_h - MILL_UPKEEP_H) * years - self.dig_h - self.wheel_h
    }
}

/// What came of a household's last weighing of a mill of its own (slice B29; not saved): what its
/// page and the long readings say of why it set none. Nothing is decided by it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MillWeighed {
    /// It has a mill, or a race or a ditch still to dig.
    Busy,
    /// Its tallies reach back too few days to read a year's grinding from.
    TooSoon { days: i64 },
    /// Its people make nothing a wheel would make.
    NothingGround,
    /// It can put no hours on what a wheel takes, makes or is made of.
    NoFigure,
    /// Near home no river falls far enough for a wheel, or only where there is a mill already.
    NoFall,
    /// Where one does, at low water a wheel would be no faster than hands; the strongest, kilowatts.
    LittleWater { kw: f64 },
    /// A field, a plot or a well lies in the way of every race that would do.
    NoLine,
    /// Its best mill would spare too little beside the neighbour's mill it can grind at.
    Neighbour(MillReckoning),
    /// Its best mill would not even pay for its keeping: too little flour of its own, too few
    /// neighbours who would come.
    LittleCustom(MillReckoning),
    /// Its best mill would not in its years pay for its race and its wheel.
    NotWorth(MillReckoning),
    /// It set one.
    Begun(MillReckoning),
}

impl MillWeighed {
    /// Its name in the readings.
    pub fn name(&self) -> &'static str {
        match self {
            MillWeighed::Busy => "busy",
            MillWeighed::TooSoon { .. } => "too soon",
            MillWeighed::NothingGround => "nothing ground",
            MillWeighed::NoFigure => "no figure",
            MillWeighed::NoFall => "no fall",
            MillWeighed::LittleWater { .. } => "little water",
            MillWeighed::NoLine => "no line",
            MillWeighed::Neighbour(_) => "a neighbour's mill",
            MillWeighed::LittleCustom(_) => "little custom",
            MillWeighed::NotWorth(_) => "digging",
            MillWeighed::Begun(_) => "begun",
        }
    }

    /// The mill it reckoned, if it got as far as one.
    pub fn reckoning(&self) -> Option<&MillReckoning> {
        match self {
            MillWeighed::Neighbour(r)
            | MillWeighed::LittleCustom(r)
            | MillWeighed::NotWorth(r)
            | MillWeighed::Begun(r) => Some(r),
            _ => None,
        }
    }

    /// How far it got: of two ways a wheel would be worked, the further is told.
    fn reached(&self) -> u8 {
        match self {
            MillWeighed::Busy | MillWeighed::TooSoon { .. } => 0,
            MillWeighed::NothingGround => 1,
            MillWeighed::NoFigure => 2,
            MillWeighed::NoFall => 3,
            MillWeighed::LittleWater { .. } => 4,
            MillWeighed::NoLine => 5,
            MillWeighed::Neighbour(_) | MillWeighed::LittleCustom(_) | MillWeighed::NotWorth(_) => {
                6
            }
            MillWeighed::Begun(_) => 7,
        }
    }
}

impl std::fmt::Display for MillWeighed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MillWeighed::Busy => f.write_str("it has a mill, or a race or a ditch to finish first"),
            MillWeighed::TooSoon { days } => write!(
                f,
                "only {days} days of its work are remembered, too few to say what it grinds in a \
                 year"
            ),
            MillWeighed::NothingGround => {
                f.write_str("its people have lately made nothing a wheel would make")
            }
            MillWeighed::NoFigure => {
                f.write_str("it cannot say what the wheel, or what the wheel would make, costs it")
            }
            MillWeighed::NoFall => f.write_str("no river near home falls far enough for a wheel"),
            MillWeighed::LittleWater { kw } => write!(
                f,
                "at low water the strongest wheel near home would give {kw:.2} kW, no faster than \
                 grinding by hand"
            ),
            MillWeighed::NoLine => {
                f.write_str("a field, a plot or a well lies in the way of every race that would do")
            }
            MillWeighed::Neighbour(r) => {
                write!(f, "a neighbour's mill serves it nearly as well: {r}")
            }
            MillWeighed::LittleCustom(r) => {
                write!(
                    f,
                    "too little would be ground there to pay for its keeping: {r}"
                )
            }
            MillWeighed::NotWorth(r) => {
                write!(f, "it would not pay for its digging and its wheel: {r}")
            }
            MillWeighed::Begun(r) => write!(f, "worth building: {r}"),
        }
    }
}

impl std::fmt::Display for MillReckoning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:.2} kW at low water with a fall of {:.1} m, a race of {:.0} m; {:.0} kg a year of its \
             own, and {:.0} kg brought by {} homes for {:.0} kg of toll; {:.0} hours spared a year, \
             of which {MILL_UPKEEP_H:.0} go to its keeping, against {:.0} hours of digging and {:.0} \
             for the wheel",
            self.kw,
            self.head_m,
            self.race_m,
            self.own_kg,
            self.custom_kg,
            self.homes,
            self.toll_kg(),
            self.gain_h,
            self.dig_h,
            self.wheel_h
        )
    }
}

/// A mill a household would set: its intake and wheel on a reach, the headrace between them, and
/// what it was reckoned at.
struct MillPlan {
    reach: u32,
    intake: [f64; 2],
    wheel: [f64; 2],
    drop_m: f64,
    race_m3s: f64,
    told: MillReckoning,
    net_h: f64,
}

/// What a year's grinding is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum YearBy {
    /// The hours a household's people lately gave to it.
    Tallies,
    /// All its people would eat: a founder's household has no day behind it (slice B10).
    Mouths,
}

/// A mill given to a settlement on the first day of a labelled scenario (slice B10): its
/// installation, whose it is, where its wheel stands, and what it was reckoned at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GivenMill {
    pub id: PermanentId,
    pub owner: PermanentId,
    pub at: (f32, f32),
    pub told: MillReckoning,
}

/// A household's answer at a review: what it wants a year of what the wheel would make, kilograms,
/// where it could read it; what came of the weighing; and the mill to set, if any.
struct Weighed {
    wanted_kg: f64,
    why: MillWeighed,
    plan: Option<(PoweredWay, MillPlan)>,
}

/// A load of a household's grain taken to a mill: the units ground there, the hours each keeps
/// whoever sits there, and the hours each spares the household beyond that sitting.
struct Load {
    units: f64,
    unit_h: f64,
    saved_h: f64,
}

/// A neighbour who might bring its grain: what its goods cost it, the units it would have ground in
/// a year, and those that would fill its days' store.
struct Caller {
    id: PermanentId,
    costs: Vec<Option<f64>>,
    units_a_year: f64,
    wanted: f64,
}

/// What a wheel of way `way` is weighed by, wherever it is set (slice B29): what its owner's goods
/// cost, the kilograms a year of what it makes that they want, what a kilogram costs them now, what
/// each already spares them at a neighbour's mill; the neighbours who might come; and the mills
/// about.
struct Wanted {
    way: PoweredWay,
    costs: Vec<Option<f64>>,
    kg_year: f64,
    now_h: f64,
    elsewhere_h: f64,
    callers: Vec<Caller>,
    mills: Vec<MillAbout>,
}

/// Another's mill as a builder weighs its own against it: its owner, its wheel's power at low water
/// or its engine's, kilowatts, and the walk there, minutes.
struct MillAbout {
    owner: PermanentId,
    kw: f64,
    walk_min: f64,
}

/// Hours each unit of `r` takes a household with a load of `units` to have ground at a mill of `kw`
/// kilowatts, `walk_min` minutes away: its share of the walk there and back, and the sitting. Of the
/// mills open to them its people go where that is least.
fn hours_there(r: &crate::params::RecipeDef, kw: f64, walk_min: f64, units: f64) -> f64 {
    2.0 * walk_min / 60.0 / units.max(1.0) + unit_hours(r, kw)
}

/// Hours a unit of `r` keeps whoever grinds it at a mill of `kw` kilowatts: the wheel's, where it is
/// slower than hands.
fn unit_hours(r: &crate::params::RecipeDef, kw: f64) -> f64 {
    r.unit_h.max(r.kwh_per_unit / kw.max(1e-9))
}

impl Wanted {
    /// What a wheel of `kw` kilowatts would do for its owner in a year, `walk_min` minutes from the
    /// neighbours' homes if they can walk to it: the owner's own first, in the hours a mill is
    /// minded a day, each kilogram sparing what it costs them now less what it would by the wheel
    /// and what a neighbour's mill spares them already; and in what is left of those hours its
    /// neighbours' whose trip there would leave them something, who own no mill and have none that
    /// takes them as little time. Their toll is worth what as much flour would cost the owner by the
    /// wheel. Whether a wheel so strong is faster than the owner's hands at all is said beside it.
    fn at(&self, ctx: &Ctx, kw: f64, walk_min: Option<f64>) -> (MillReckoning, bool) {
        let mut told = MillReckoning {
            kw,
            ..MillReckoning::default()
        };
        let r = &ctx.catalog.recipes[self.way.recipe];
        let per = r.outputs.first().map_or(0.0, |o| o.1);
        if kw <= 0.0 || per <= 0.0 || r.kwh_per_unit <= 0.0 {
            return (told, false);
        }
        // The wheel is paid for whole, once: it is not charged again by the hour it turns.
        let price = |g: usize| {
            let own = self.costs.get(g).copied().flatten();
            if g == self.way.wheel { Some(0.0) } else { own }
        };
        let by = value::WayAt {
            units: (self.kg_year / per / DAYS_PER_YEAR as f64).max(1.0),
            per,
            speed: 1.0,
            crew: 1.0,
            power: value::Power {
                kw,
                kwh_h: 0.0,
                wheel: true,
            },
        };
        let Some(by_wheel) = value::way_h(&ctx.catalog.goods, r, by, &price) else {
            return (told, false);
        };
        let can_kg = kw * MILL_HOURS_A_DAY * DAYS_PER_YEAR as f64 / r.kwh_per_unit * per;
        let faster = by_wheel < self.now_h;
        let saved = (self.now_h - by_wheel - self.elsewhere_h).max(0.0);
        if faster {
            told.own_kg = self.kg_year.min(can_kg);
        }
        let mut left = can_kg - told.own_kg;
        let there = walk_min.unwrap_or(f64::INFINITY);
        let carry = r.inputs.first().map_or(0.0, |i| i.1).max(1e-9);
        let carry = ctx.params.household.carry_kg / carry;
        let farthest = farthest_min(ctx.catalog);
        for c in &self.callers {
            if left <= 0.0 {
                break;
            }
            let load = c.wanted.min(carry);
            let here = hours_there(r, kw, there, load);
            let quicker = |m: &MillAbout| {
                m.walk_min <= farthest && hours_there(r, m.kw, m.walk_min, load) <= here
            };
            let served = |m: &MillAbout| m.owner == c.id || quicker(m);
            if self.mills.iter().any(served)
                || Population::trip_h(ctx, r, (kw, there), &c.costs, c.wanted).is_none()
            {
                continue;
            }
            let brought = (c.units_a_year * per).min(left);
            left -= brought;
            told.custom_kg += brought;
            told.homes += 1;
        }
        told.gain_h = told.own_kg * saved + told.toll_kg() * by_wheel;
        (told, faster)
    }
}

impl Population {
    /// The households whose day of the year it is weigh a mill (M10a slice DR), where the content
    /// has a way of making by falling water at all and one of their people knows it.
    pub(super) fn mills_day(&mut self, ctx: &mut Ctx, day: i64) {
        let ways = powered_ways(ctx.catalog);
        if ways.is_empty() {
            return;
        }
        // From the first night somebody could weigh one, not from the first review, which may be a
        // year on: a save made between says how low the rivers fall, and its world does not stand
        // still for it once loaded.
        if ctx.land.water.low_flow_asked().is_none() && self.may_weigh_a_mill(ctx.catalog, day) {
            ctx.land.low_flow_share(ctx.land_params);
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
        let there = &self.hh_index;
        self.mill_weighed.retain(|h, _| there.contains_key(h));
    }

    /// Whether any household could weigh a mill on day `day`: one of its people knows a way of making
    /// by falling water, and its tallies reach back far enough to say what it wants.
    pub fn may_weigh_a_mill(&self, catalog: &crate::params::Catalog, day: i64) -> bool {
        let ways = powered_ways(catalog);
        let mut known = ways
            .iter()
            .filter_map(|w| catalog.recipes[w.recipe].technique)
            .peekable();
        let ready = |x: &Household| !x.members.is_empty() && x.tallies.days(day) >= MIN_SEEN_DAYS;
        known.peek().is_some()
            && self.households.iter().any(|(_, x)| {
                ready(x) && known.clone().any(|t| self.household_knows(&x.members, t))
            })
    }

    /// Household `household` weighs a mill now, whatever its day of the year: for tests.
    #[doc(hidden)]
    pub fn review_mill_for_tests(&mut self, ctx: &mut Ctx, household: PermanentId) {
        let ways = powered_ways(ctx.catalog);
        self.review_mill(ctx, household, &ways);
    }

    /// What household `household` would come to if it weighed a mill now, whatever its day of the
    /// year, without setting one: for tests and readings. `None` for one that knows no water way.
    #[doc(hidden)]
    pub fn weigh_mill_for_tests(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<MillWeighed> {
        let ways = powered_ways(ctx.catalog);
        self.weigh_mill(ctx, household, &ways).map(|w| w.why)
    }

    /// Household `household` weighs a mill of its own ([`Self::weigh_mill`]), keeps what came of it,
    /// and sets the one it found worth setting.
    fn review_mill(&mut self, ctx: &mut Ctx, household: PermanentId, ways: &[PoweredWay]) {
        let Some(weighed) = self.weigh_mill(ctx, household, ways) else {
            return;
        };
        let day = ctx.now.day_index();
        if let Some(x) = self.household_mut(household) {
            x.mill_seen = Some(MillSeen {
                day,
                kg: weighed.wanted_kg,
            });
        }
        self.mill_weighed.insert(household, weighed.why);
        let Some((way, p)) = weighed.plan else {
            return;
        };
        self.set_mill(ctx, household, &way, &p);
        // What each hour of its digging spares over the mill's years, the wheel's hours sharing it:
        // what its people dig by is what it was chosen by.
        let gain_h = (p.told.gain_h - MILL_UPKEEP_H) * ctx.params.ditches.life_years;
        let worth = (gain_h / (p.told.dig_h + p.told.wheel_h).max(1e-6)) as f32;
        if let Some(x) = self.household_mut(household) {
            x.ditch_worth = worth;
        }
    }

    /// Household `household` marks out mill `p`, its wheel to work by `way`: its headrace, not a
    /// spit of it dug, and its site, by the one id.
    fn set_mill(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        way: &PoweredWay,
        p: &MillPlan,
    ) -> PermanentId {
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
            head_m: p.told.head_m,
            race_m3s: p.race_m3s,
            efficiency: way.power.efficiency,
            rated_kw: way.power.rated_kw,
            owner: household,
            building: None,
        });
        work
    }

    /// Gives settlement `settlement` a mill on wheel `wheel`, by good, as a labelled scenario begins
    /// with one (slice B10): the best of those that the households there who know its way would
    /// choose, by low water, the digging its ground asks and the flour all of them eat; its race dug
    /// and its wheel in its owner's keeping. None is given where the wheel would be no faster than
    /// hands or not pay for its keeping: `Err` says why, or nothing where nobody knows its way.
    pub fn give_mill(
        &mut self,
        ctx: &mut Ctx,
        settlement: PermanentId,
        wheel: usize,
    ) -> Result<GivenMill, Option<MillWeighed>> {
        let ways: Vec<PoweredWay> = toll_ways(ctx.catalog)
            .into_iter()
            .filter(|w| w.wheel == wheel)
            .collect();
        let homes: Vec<PermanentId> = self.homes_in(settlement).map(|x| x.id).collect();
        let mut best: Option<(PermanentId, PoweredWay, MillPlan)> = None;
        let mut why: Option<MillWeighed> = None;
        for &h in &homes {
            for way in &ways {
                let refused = match self.founders_mill(ctx, h, way) {
                    None => continue,
                    Some(Ok(p)) if p.told.gain_h > MILL_UPKEEP_H => {
                        if best.as_ref().is_none_or(|b| p.net_h > b.2.net_h) {
                            best = Some((h, *way, p));
                        }
                        continue;
                    }
                    Some(Ok(p)) => MillWeighed::LittleCustom(p.told),
                    Some(Err(e)) => e,
                };
                if why.is_none_or(|w| refused.reached() > w.reached()) {
                    why = Some(refused);
                }
            }
        }
        let (owner, way, p) = best.ok_or(why)?;
        let id = self.set_mill(ctx, owner, &way, &p);
        let cut = ctx.land.ditches.iter().find(|d| d.work == id);
        let cut = cut.map_or(0.0, |d| d.cut_m3());
        if let Some(e) = ctx.land.earthworks.iter_mut().find(|e| e.id == id) {
            e.cut_m3 = cut as f32;
            e.done = 1.0;
        }
        self.bring(owner, way.wheel, 1.0);
        Ok(GivenMill {
            id,
            owner,
            at: (p.wheel[0] as f32, p.wheel[1] as f32),
            told: p.told,
        })
    }

    /// The mill of way `way` that founders' household `household` would choose, had it ground all
    /// its people eat and its neighbours theirs; `None` for one that does not know the way.
    fn founders_mill(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        way: &PoweredWay,
    ) -> Option<Result<MillPlan, MillWeighed>> {
        let x = self.household(household)?;
        let knows = ctx.catalog.recipes[way.recipe]
            .technique
            .is_none_or(|t| self.household_knows(&x.members, t));
        if x.members.is_empty() || !knows {
            return None;
        }
        let from = (household, x.settlement, x.home);
        let (key, _) = self.walking_field_of(ctx, from);
        let x = self.household(household)?;
        let common = x.settlement.filter(|s| self.homes.contains_key(s));
        let common = common.unwrap_or(key);
        let costs = self.own_costs_of(ctx, x);
        // The wheel is given; what it would have cost is told where they can say.
        let wheel_h = costs.get(way.wheel).copied().flatten().unwrap_or(0.0);
        let by = (Self::most_a_year(ctx, x, way), YearBy::Mouths);
        let found = self.mill_for(ctx, (x, key, common), *way, by, costs, wheel_h);
        Some(found.map(|(p, _)| p))
    }

    /// The mill of way `way` that would leave household `x` most, whose people walk by field `key`
    /// and its settlement's by `common`, wanting so many kilograms a year read as said, its goods
    /// costing it `costs` and the wheel `wheel_h`; and whether a neighbour's mill spares it anything
    /// already.
    fn mill_for(
        &self,
        ctx: &Ctx,
        (x, key, common): (&Household, PermanentId, PermanentId),
        way: PoweredWay,
        (kg_year, by): (f64, YearBy),
        costs: Vec<Option<f64>>,
        wheel_h: f64,
    ) -> Result<(MillPlan, bool), MillWeighed> {
        let figure = |g: usize| costs.get(g).copied().flatten();
        let r = &ctx.catalog.recipes[way.recipe];
        let found = r.outputs.first().and_then(|o| figure(o.0));
        let (Some(now_h), true) = (found, r.inputs.iter().all(|i| figure(i.0).is_some())) else {
            return Err(MillWeighed::NoFigure);
        };
        let wanted = self.mill_wanted(ctx, (x, key, common), way, (kg_year, now_h), costs, by);
        let walk_min = |at: [f64; 2]| {
            let reach = &self.homes.get(&common)?.reach;
            let secs = reach.seconds_to(cell_of(ctx.map, (at[0] as f32, at[1] as f32)))?;
            Some(f64::from(secs) / 60.0)
        };
        let home = [f64::from(x.home.0), f64::from(x.home.1)];
        let p = mill_site(ctx, x.id, home, &wanted, &walk_min, wheel_h)?;
        Ok((p, wanted.elsewhere_h > 0.0))
    }

    /// What household `household` finds when it weighs a mill of its own (slice B29): for each water
    /// way its people know, what it would be worth at each site near home ([`mill_site`]), and of
    /// them the mill that most exceeds its race, its wheel and its keeping over its years, if any
    /// does: one to a household, and none while it digs a ditch or a headrace. `None` for a
    /// household that knows no such way. It sets nothing and keeps nothing.
    fn weigh_mill(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        ways: &[PoweredWay],
    ) -> Option<Weighed> {
        let x = self.household(household)?;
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
            return None;
        }
        let day = ctx.now.day_index();
        let refused = |why| Weighed {
            wanted_kg: 0.0,
            why,
            plan: None,
        };
        let owns = ctx.land.installations.iter().any(|i| i.owner == household);
        let digging = ctx
            .land
            .earthworks
            .iter()
            .any(|e| e.household == household && e.kind == EarthKind::Ditch && e.done < 1.0);
        if owns || digging {
            return Some(refused(MillWeighed::Busy));
        }
        let days = x.tallies.days(day);
        if days < MIN_SEEN_DAYS {
            return Some(refused(MillWeighed::TooSoon { days }));
        }
        let from = (household, x.settlement, x.home);
        let (key, _) = self.walking_field_of(ctx, from);
        let x = self.household(household)?;
        // Its neighbours walk by their settlement's field, though it be cut off from them itself.
        let common = x.settlement.filter(|s| self.homes.contains_key(s));
        let common = common.unwrap_or(key);
        let costs = self.own_costs_of(ctx, x);
        let weigh = |way: &PoweredWay| -> Weighed {
            let kg_year = self.wanted_a_year(ctx, x, key, way).unwrap_or(0.0);
            if kg_year <= 0.0 {
                return refused(MillWeighed::NothingGround);
            }
            let Some(wheel_h) = costs.get(way.wheel).copied().flatten() else {
                return Weighed {
                    wanted_kg: kg_year,
                    ..refused(MillWeighed::NoFigure)
                };
            };
            let by = (kg_year, YearBy::Tallies);
            let found = self.mill_for(ctx, (x, key, common), *way, by, costs.clone(), wheel_h);
            let (why, plan) = match found {
                Ok((p, _)) if p.net_h > 0.0 => (MillWeighed::Begun(p.told), Some((*way, p))),
                Ok((p, true)) => (MillWeighed::Neighbour(p.told), None),
                Ok((p, _)) if p.told.gain_h <= MILL_UPKEEP_H => {
                    (MillWeighed::LittleCustom(p.told), None)
                }
                Ok((p, _)) => (MillWeighed::NotWorth(p.told), None),
                Err(why) => (why, None),
            };
            Weighed {
                wanted_kg: kg_year,
                why,
                plan,
            }
        };
        let years = ctx.params.ditches.life_years;
        let net_h = |w: &Weighed| w.why.reckoning().map_or(0.0, |r| r.net_h(years));
        known.iter().map(weigh).max_by(|a, b| {
            let reached = a.why.reached().cmp(&b.why.reached());
            reached.then(net_h(a).total_cmp(&net_h(b)))
        })
    }

    /// The kilograms a year household `x` would have of what `way` makes, from the hours its people
    /// gave it over the days its tallies hold (slice B29): what they made of the same good by any
    /// hand, and what they had ground at a neighbour's mill. Of a food, no more than their share of
    /// all they could eat: what they make of the same grain another way, as groats of pounded grain,
    /// they go on making and eating beside a mill, and bring none of it there.
    /// `None` while the tallies reach back too few days to say.
    fn wanted_a_year(
        &self,
        ctx: &Ctx,
        x: &Household,
        field_key: PermanentId,
        way: &PoweredWay,
    ) -> Option<f64> {
        let (day, catalog) = (ctx.now.day_index(), ctx.catalog);
        let days = x.tallies.days(day);
        if days < MIN_SEEN_DAYS {
            return None;
        }
        let r = &catalog.recipes[way.recipe];
        let (&(out, per), &(from, per_in)) = r.outputs.first().zip(r.inputs.first())?;
        let kcal = |g: usize| catalog.goods.get(g).map_or(0.0, |d| d.kcal_per_kg);
        let costs = || -> Vec<Option<f64>> { Vec::new() };
        let ways = super::ways::Ways::new(self, ctx, x, &[], &costs);
        let (mut kg, mut otherwise) = (0.0, 0.0);
        for (a, def) in catalog.activities.iter().enumerate() {
            let hours = x.tallies.hours_at(day, a as u16);
            if hours <= 0.0 {
                continue;
            }
            if def.behavior == Behavior::Mill && kcal(out) > 0.0 {
                let near = self.quickest_mill(ctx, x, field_key, std::slice::from_ref(way), &[]);
                let kw = near.map_or(way.power.rated_kw, |m| m.2.kw);
                kg += hours / unit_hours(r, kw) * per * (1.0 - TOLL_SHARE);
                continue;
            }
            let by = def.recipe.filter(|_| def.behavior == Behavior::Make);
            let Some(by) = by.and_then(|i| catalog.recipes.get(i)) else {
                continue;
            };
            let (Some(&(made, much)), true) = (by.outputs.first(), by.unit_h > 0.0) else {
                continue;
            };
            let units = hours * ways.speed(by).unwrap_or(1.0) / by.unit_h;
            if made == out {
                kg += units * much;
            } else if let Some(&(g, taken)) = by.inputs.first()
                && g == from
                && kcal(out) > 0.0
                && kcal(made) > 0.0
            {
                otherwise += units * taken / per_in.max(1e-9) * per;
            }
        }
        let a_year = |kg: f64| kg * DAYS_PER_YEAR as f64 / days as f64;
        let most = Self::most_a_year(ctx, x, way) * kg / (kg + otherwise).max(1e-9);
        Some(a_year(kg).min(most))
    }

    /// The most kilograms a year of what `way` makes that household `x`'s people have a use for: of
    /// a food, all they could eat; of anything else, no most is known.
    fn most_a_year(ctx: &Ctx, x: &Household, way: &PoweredWay) -> f64 {
        let out = ctx.catalog.recipes[way.recipe].outputs.first();
        let kcal = out.and_then(|o| ctx.catalog.goods.get(o.0));
        let kcal = kcal.map_or(0.0, |g| g.kcal_per_kg);
        if kcal <= 0.0 {
            return f64::INFINITY;
        }
        let mouths = x.members.len() as f64;
        mouths * ctx.params.household.daily_kcal_per_person * DAYS_PER_YEAR as f64 / kcal
    }

    /// What household `x`, whose people walk by field `field_key` and its settlement's by `common`,
    /// and that wants `kg_year` kilograms a year that cost it `now_h` hours each, weighs a wheel of
    /// `way` by, `costs` being what its goods cost it; its neighbours' years are read by `by`.
    fn mill_wanted(
        &self,
        ctx: &Ctx,
        (x, field_key, common): (&Household, PermanentId, PermanentId),
        way: PoweredWay,
        (kg_year, now_h): (f64, f64),
        costs: Vec<Option<f64>>,
        by: YearBy,
    ) -> Wanted {
        let r = &ctx.catalog.recipes[way.recipe];
        let by_toll = toll_ways(ctx.catalog)
            .iter()
            .any(|w| w.recipe == way.recipe);
        // A mill of its own spares only what grinding at a neighbour's for its toll would not (M10a
        // slice DR, fourth part), by the rule its people go there by.
        let near = by_toll
            .then(|| self.quickest_mill(ctx, x, field_key, std::slice::from_ref(&way), &[]))
            .flatten();
        let elsewhere = near.and_then(|(_, _, power, walk)| {
            let wanted = Self::units_wanted(ctx, x, &[], r)?;
            let left = Self::trip_h(ctx, r, (power.kw, walk), &costs, wanted)?;
            let kept = r.outputs.first()?.1 * (1.0 - TOLL_SHARE);
            Some(left / kept.max(1e-9))
        });
        let callers = if by_toll {
            self.callers(ctx, x, common, &way, by)
        } else {
            Vec::new()
        };
        Wanted {
            way,
            kg_year,
            now_h,
            elsewhere_h: elsewhere.unwrap_or(0.0),
            mills: if callers.is_empty() {
                Vec::new()
            } else {
                self.mills_about(ctx, x, common)
            },
            callers,
            costs,
        }
    }

    /// The households of `x`'s settlement that might bring their grain to a mill of its own, in the
    /// order they are kept: those with someone living in them of an age to go, with no mill of
    /// their own, that ground or pounded any lately, or by [`YearBy::Mouths`] that eat. The one
    /// question a household's weighing asks of its whole settlement (slice B29).
    fn callers(
        &self,
        ctx: &Ctx,
        x: &Household,
        field_key: PermanentId,
        way: &PoweredWay,
        by: YearBy,
    ) -> Vec<Caller> {
        let r = &ctx.catalog.recipes[way.recipe];
        let per = r.outputs.first().map_or(0.0, |o| o.1);
        let (Some(def), Some(settlement)) = (mill_trip(ctx.catalog), x.settlement) else {
            return Vec::new();
        };
        let ages = def.min_age_years..=def.max_age_years;
        let goes = |o: &Household| {
            o.members
                .iter()
                .filter_map(|&m| self.person(m))
                .any(|p| ages.contains(&p.age_years(ctx.now)))
        };
        self.homes_in(settlement)
            .filter(|o| Self::grinds_for(x, o) && goes(o))
            .filter(|o| !ctx.land.installations.iter().any(|m| m.owner == o.id))
            .filter_map(|o| {
                let kg = match by {
                    YearBy::Tallies => self.wanted_a_year(ctx, o, field_key, way)?,
                    YearBy::Mouths => Self::most_a_year(ctx, o, way),
                };
                let wanted = Self::units_wanted(ctx, o, &[], r)?;
                (kg > 0.0 && per > 0.0).then(|| Caller {
                    id: o.id,
                    costs: self.own_costs_of(ctx, o),
                    // The toll is out of what they bring, so they bring that much more.
                    units_a_year: kg / (per * (1.0 - TOLL_SHARE)),
                    wanted,
                })
            })
            .collect()
    }

    /// The mills of household `x`'s settlement, with the walk there by field `field_key`: those that
    /// turn and those whose races are still being dug, and the engines and motors that grind for a
    /// toll today.
    fn mills_about(&self, ctx: &Ctx, x: &Household, field_key: PermanentId) -> Vec<MillAbout> {
        let Some(field) = self.homes.get(&field_key) else {
            return Vec::new();
        };
        let day = ctx.now.day_index();
        let share = ctx.land_params.ditches.max_share;
        let low = ctx.land.low_flow_share(ctx.land_params);
        let wheels = ctx.land.installations.iter().map(|m| {
            let reach = ctx.map.reaches.get(m.reach as usize);
            let flow = reach.map_or(0.0, |r| f64::from(r.discharge_m3s)) * low;
            let at = (m.at[0] as f32, m.at[1] as f32);
            (m.owner, m.power_kw(flow, share), at)
        });
        let engines = self
            .drive_days
            .iter()
            .filter(|(_, d)| d.mill && d.day == day)
            .filter_map(|(&h, _)| {
                let shaft = self.shaft(ctx, h, f64::INFINITY, POWER_SPAN_H, Water::Not);
                Some((h, shaft.kwh / POWER_SPAN_H, self.household(h)?.home))
            });
        wheels
            .chain(engines)
            .filter(|&(o, ..)| self.household(o).is_some_and(|o| Self::grinds_for(o, x)))
            .filter_map(|(owner, kw, at)| {
                let secs = field.reach.seconds_to(cell_of(ctx.map, at))?;
                let walk_min = f64::from(secs) / 60.0;
                Some(MillAbout {
                    owner,
                    kw,
                    walk_min,
                })
            })
            .collect()
    }

    /// What a load of grain taken to a mill of `power` to be ground by `r` comes to: what one person
    /// carries, no more than the mill's day still holds nor than `most` units, given the hours a
    /// unit keeps them there; and what `spared` says a unit spares, given the same. `None` for less
    /// than a unit, or where the sitting costs more than it spares.
    fn load(
        ctx: &Ctx,
        r: &crate::params::RecipeDef,
        power: MillPower,
        most: impl FnOnce(f64) -> f64,
        spared: impl FnOnce(f64) -> Option<f64>,
    ) -> Option<Load> {
        let &(_, per_in) = r.inputs.first()?;
        if per_in <= 0.0 {
            return None;
        }
        let unit_h = unit_hours(r, power.kw);
        let units = (ctx.params.household.carry_kg / per_in)
            .min(power.left_kwh / r.kwh_per_unit.max(1e-9))
            .min(most(unit_h));
        if units < 1.0 {
            return None;
        }
        let saved_h = spared(unit_h)?;
        (saved_h > 0.0).then_some(Load {
            units,
            unit_h,
            saved_h,
        })
    }

    /// Hours each unit ground on a trip to a mill of `kw` kilowatts `walk_min` minutes away leaves a
    /// household whose goods cost it `costs` and that wants `wanted` units, the walk, the sitting,
    /// the effort and the toll taken off: as one of its people, rested, would weigh it
    /// ([`decide::mill_trip_h`]). `None` where they would not go.
    fn trip_h(
        ctx: &Ctx,
        r: &crate::params::RecipeDef,
        (kw, walk_min): (f64, f64),
        costs: &[Option<f64>],
        wanted: f64,
    ) -> Option<f64> {
        let def = mill_trip(ctx.catalog)?;
        let power = MillPower {
            kw,
            left_kwh: kw * DRIVE_HOURS,
        };
        let spared = |sat_h| Self::spared_h(costs, r, sat_h);
        let load = Self::load(ctx, r, power, |_| wanted, spared)?;
        let grinding = (load.units * load.unit_h, load.saved_h / load.unit_h);
        let rested = ctx.params.sleep.wake_pressure;
        let (left_h, sat_h) =
            decide::mill_trip_h(def, &ctx.params.decision, walk_min, grinding, rested)?;
        let ground = (sat_h / load.unit_h).min(load.units);
        (left_h > 0.0).then(|| left_h / ground.max(1e-9))
    }

    /// The working mill of another household of household `x`'s settlement where its people have
    /// grain ground in the fewest hours a unit, `wanted` units of it, the walk counted
    /// ([`hours_there`]), if any (M10a slice DR, fourth part): the mill, the way it grinds by, the
    /// power there is for it now, and the walk there, minutes: none farther than they would walk,
    /// however strong its wheel, and none weighed by more grain than `stores` hold. A mill works whose headrace is
    /// dug, whose owner holds a wheel for one of the ways and whose river turns it today; or, since
    /// B17, whose owner's engine or motor turns, where it took to grinding for a toll at midnight;
    /// and whose day still holds a unit's grinding.
    fn quickest_mill(
        &self,
        ctx: &Ctx,
        x: &Household,
        field_key: PermanentId,
        ways: &[PoweredWay],
        stores: &[f64],
    ) -> Option<(Mill, PoweredWay, MillPower, f64)> {
        let reach = &self.homes.get(&field_key)?.reach;
        let mut best: Option<(Mill, PoweredWay, MillPower, f64)> = None;
        let mut best_h = f64::INFINITY;
        let farthest = farthest_min(ctx.catalog);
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
            let r = &ctx.catalog.recipes[way.recipe];
            if power.kw <= 0.0 || power.left_kwh < r.kwh_per_unit {
                continue;
            }
            let Some(secs) = reach.seconds_to(cell_of(ctx.map, m.at)) else {
                continue;
            };
            let walk = f64::from(secs) / 60.0;
            if walk > farthest {
                continue;
            }
            let (grain, per_in) = r.inputs.first().copied().unwrap_or_default();
            let per_in = per_in.max(1e-9);
            let held = stores.get(grain).map_or(f64::INFINITY, |kg| kg / per_in);
            let load = Self::units_wanted(ctx, x, stores, r).unwrap_or(1.0);
            let load = load.min(held);
            let load = load.min(ctx.params.household.carry_kg / per_in);
            let load = load.min(power.left_kwh / r.kwh_per_unit.max(1e-9));
            let hours = hours_there(r, power.kw, walk, load);
            if hours < best_h {
                (best, best_h) = (Some((m, way, power, walk)), hours);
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
    /// mill of its own, or one with no grain to grind or no want of flour; otherwise the working
    /// mill of its settlement that grinds it in the fewest hours, the grain one of them would carry
    /// there (no more than a load, the grain held, what the mill's day still holds, or what brings
    /// its flour up to its days' store beyond what others of them than `who` have set out to grind),
    /// the hours that takes at the mill's power, and the hours of its own grinding each of them
    /// spares beyond itself, the mill's toll counted at what flour costs the household: none where
    /// the sitting costs more than it spares.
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
        let stores = stores_now(x, ctx.now, ctx.params, &ctx.catalog.goods);
        let (mill, way, power, walk_min) = self.quickest_mill(ctx, x, field_key, &ways, &stores)?;
        let r = &ctx.catalog.recipes[way.recipe];
        let &(grain, per_in) = r.inputs.first()?;
        let held = stores.get(grain).copied().unwrap_or(0.0) / per_in;
        let wanted = Self::units_wanted(ctx, x, &stores, r)?;
        let load = Self::load(
            ctx,
            r,
            power,
            |unit_h| held.min(wanted - self.grinding_ahead_h(x, who) / unit_h),
            |unit_h| Self::spared_h(&self.own_costs_of(ctx, x), r, unit_h),
        )?;
        Some(MillFacts {
            mill: mill.id,
            at: mill.at,
            walk_min,
            left_h: load.units * load.unit_h,
            saves_per_hour: load.saved_h / load.unit_h,
            flour: Self::flour_wanted(ctx, x, &stores, r, load.units),
        })
    }

    /// The flour `units` of `r` ground at a neighbour's mill bring household `x`, holding `stores`,
    /// weighed as its people weigh grinding as much at home: its energy, kcal, the toll taken off,
    /// how short of food a step from ready they are, how much room there is for more, and whether
    /// they have none at all. `None` where they would not grind for want of a need.
    fn flour_wanted(
        ctx: &Ctx,
        x: &Household,
        stores: &[f64],
        r: &crate::params::RecipeDef,
        units: f64,
    ) -> Option<(f64, f64, f64, bool)> {
        let (goods, hp) = (&ctx.catalog.goods, &ctx.params.household);
        let &(flour, per) = r.outputs.first()?;
        let kcal_per_kg = goods.get(flour)?.kcal_per_kg;
        let kcal_day = (x.members.len().max(1) as f64 * hp.daily_kcal_per_person).max(1.0);
        let held = stores.get(flour).copied().unwrap_or(0.0).max(0.0) * kcal_per_kg;
        let (ready, _) = food_kcal(stores, goods);
        let target = hp.processed_food_days.max(hp.ready_food_days).max(1e-6);
        let (short, room) = food_wanted((ready + held) / kcal_day, target)?;
        let kcal = units * per * (1.0 - TOLL_SHARE) * kcal_per_kg;
        Some((kcal, short, room, held < 1.0))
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

/// The best site for a mill of the way `wanted` is reckoned by for household `holder` at `home`, its
/// wheel costing it `wheel_h` (M10a slice DR): an intake on any reach and a wheel further down it,
/// both within a ditch's longest of home, the wheel on the bank beside the river cell its water falls
/// back to and no nearer another wheel than `MILL_SPACING_M`, joined by a headrace falling at a
/// ditch's least gradient that leaves the wheel at least `MIN_HEAD_M` of fall and crosses no field,
/// plot or well. The fall is from water to water, a lake's surface or the sea's where the river ends
/// in one. The wheel's power is reckoned at its reach's flow in the leanest month of a middling year
/// (`civ_land::Water::low_flow_share`), and what it would do for the household, `walk_min` minutes
/// from its neighbours, by [`Wanted::at`]. Of those, the one that leaves most over a ditch's years,
/// `MILL_UPKEEP_H` a year, the wheel and the digging its ground really asks ([`race_hours`]) taken
/// off, though that be less than nothing; or why there is none at all.
fn mill_site(
    ctx: &Ctx,
    holder: PermanentId,
    home: [f64; 2],
    wanted: &Wanted,
    walk_min: &dyn Fn([f64; 2]) -> Option<f64>,
    wheel_h: f64,
) -> Result<MillPlan, MillWeighed> {
    let dp = &ctx.params.ditches;
    let lp = &ctx.land_params.ditches;
    let map = ctx.map;
    let way = &wanted.way;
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
    // Why there is none: the strongest wheel no faster than hands, one that a neighbour's mill does
    // as well as, and a line that something lay in the way of.
    let mut slow: Option<f64> = None;
    let mut served: Option<MillReckoning> = None;
    let mut crossed = false;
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
                let (told, faster) = wanted.at(ctx, kw, walk_min(wheel));
                // Through level ground a race asks least, so a site that would not do even there is
                // measured no further.
                let mut told = MillReckoning {
                    head_m: head,
                    race_m: length,
                    dig_h: dp.dig_hours(length + river_m),
                    wheel_h,
                    ..told
                };
                if told.gain_h <= 0.0 {
                    if faster {
                        served = served.or(Some(told));
                    } else {
                        slow = Some(slow.map_or(kw, |k| k.max(kw)));
                    }
                    continue;
                }
                let beaten = |t: &MillReckoning| {
                    let net_h = t.net_h(dp.life_years);
                    best.as_ref().is_some_and(|p| p.net_h >= net_h)
                };
                if beaten(&told) {
                    continue;
                }
                told.dig_h = race_hours(map, dp, (intake, wheel), drop, river_m);
                if beaten(&told) {
                    continue;
                }
                if !super::ditches::line_clear(ctx, holder, intake, wheel) {
                    crossed = true;
                    continue;
                }
                best = Some(MillPlan {
                    reach: ri as u32,
                    intake,
                    wheel,
                    drop_m: drop,
                    race_m3s,
                    net_h: told.net_h(dp.life_years),
                    told,
                });
            }
        }
    }
    best.ok_or(match (served, slow) {
        _ if crossed => MillWeighed::NoLine,
        (Some(told), _) => MillWeighed::Neighbour(told),
        (None, Some(kw)) => MillWeighed::LittleWater { kw },
        (None, None) => MillWeighed::NoFall,
    })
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

/// The activity of taking grain to a neighbour's mill, if the content has it.
fn mill_trip(catalog: &crate::params::Catalog) -> Option<&crate::params::ActivityDef> {
    catalog
        .activities
        .iter()
        .find(|a| a.behavior == Behavior::Mill)
}

/// The farthest anyone walks to a neighbour's mill, minutes: nowhere, where the content has no such
/// trip.
fn farthest_min(catalog: &crate::params::Catalog) -> f64 {
    mill_trip(catalog).map_or(0.0, |def| f64::from(def.max_walk_minutes))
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

/// Whether anything in the catalog is made by falling water at a household's own mill, so that
/// somebody may come to weigh one.
pub fn makes_by_water(catalog: &crate::params::Catalog) -> bool {
    !powered_ways(catalog).is_empty()
}

/// The mills a household keeps and its neighbours may grind at, each the recipe it works and the
/// wheel it turns on, by index: what a labelled scenario may set (slice B10).
pub fn household_mills(catalog: &crate::params::Catalog) -> Vec<(usize, usize)> {
    toll_ways(catalog)
        .into_iter()
        .map(|w| (w.recipe, w.wheel))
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
