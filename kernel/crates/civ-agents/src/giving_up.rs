//! Where a household that gives up goes, slice 1 (`docs/briefs/giving-up-plans.md` §3.1–§3.5, the
//! owner's choices of 2026-11-28; ADR-0018 §3, §5 and ADR-0032 §1, §4 as amended that day): the
//! parameters, what a household believes of the food at a place it knows, how far a plan would
//! carry it through, the move a chosen plan becomes, and the counts reported of it.
//!
//! A household whose hazard of giving up fires reconsiders at midnight among staying, going to each
//! settlement it knows and leaving by each exit it knows. Beliefs come only from what it holds: a
//! dated impression a member saw or was told, drawn toward an explicit prior as it ages (research
//! 05-06 §5.1: remembered or reported conditions, never world truth).

use civ_core::PermanentId;

use crate::places::KnownPlace;

/// How a household that gives up weighs its plans (the people profile's `[giving_up]` table;
/// content API 239). Every value is a design prior, logged as a NUDGE in plan §9: the research
/// gives the terms (05-06 §5.1) and none of the numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct GivingUpParams {
    /// The share fed a household believes of a place it holds no impression of: the prior's mean.
    pub prior_fed: f64,
    /// The prior's weight, in observations (deliberately weak).
    pub prior_weight: f64,
    /// Days over which an impression's weight halves, so an old one drifts back to the prior.
    pub fed_half_life_days: f64,
    /// What an impression told at the hearth counts for, against one a member saw.
    pub told_share: f64,
    /// A newcomer's access to what others at a place could spare it with no kin or ties there,
    /// 0–1; kin and ties raise it toward 1 (`s / (1 + s)` of their sum).
    pub stranger_access: f64,
    /// The pessimistic reading a plan is judged viable at: this quantile of the belief.
    pub viable_quantile: f64,
    /// The share of the horizon's need a plan must cover at that reading to be believed viable.
    pub viable_coverage: f64,
    /// A plan whose pessimistic coverage is more than this below the best plan's is dropped.
    pub survival_margin: f64,
    /// The fixed temperature of the draw among the eligible plans, in shares of the horizon's
    /// need (the scores' unit).
    pub plan_temperature: f64,
    /// Days within which a household that reconsidered and stayed is not told of again: one
    /// entry for a spell of hunger, not one for every night the hazard fires.
    pub stayed_told_days: f64,
    /// A household whose outlook (its food, its share of others' spare, against the wait to its
    /// next harvest) covers less than this share of its need over the wait reconsiders whatever
    /// its depletion (the hungry-outlook brief, option (a)).
    pub outlook_short: f64,
    /// Days between the nights a household may reconsider on its outlook: it may do so only on
    /// the nights of its own keyed phase of this period.
    pub outlook_review_days: f64,
    /// The longest walk a move is made in, hours from first light (and never longer than the
    /// day's light): a move beyond it is not made in slice 1 (held by the bound).
    pub walk_hours_day: f64,
    /// Members younger than this are carried, years.
    pub walking_age_years: f64,
    /// A walker who would have drawn this share of their body's reserve by the walk's end cannot
    /// make it; one who has drawn it already is carried.
    pub collapse_depletion: f64,
    /// The share fed a household believes of what lies beyond the map: the outside's mean.
    pub outside_fed: f64,
    /// The outside belief's weight, in observations: lower than a lived-in place's prior.
    pub outside_weight: f64,
    /// For the support a plan brings (kin and those known there, `s / (1 + s)`), against home's.
    pub w_support: f64,
    /// For the safety a plan brings (the raids believed, counted `n / (1 + n)`, against home's).
    pub w_safety: f64,
    /// Against what its fields here should bring, over a year's need (0–1).
    pub w_stake: f64,
    /// The physical activity ratio of a member carried on the move (the carriers' is the moving
    /// activity's own `par`).
    pub carried_par: f64,
    /// The food a home of a place is believed to spare with no impression of it, person-days
    /// (`s0`; the destination-crowding calculation §2.3; content API 246). A design prior.
    pub prior_spare_days: f64,
    /// The share of the households short at home not heard to be going that a household expects
    /// to go too, spread over the settlements it weighs (`φ`; the calculation §2.4). A design
    /// prior.
    pub unknown_share: f64,
    /// For the worth of the goods a move would leave, in shares of the horizon's need (the
    /// calculation §2.5). A design prior.
    pub w_left: f64,
}

impl GivingUpParams {
    /// The core content's values (`content/core/people/early_farmers.toml`), for tests.
    pub fn core() -> Self {
        GivingUpParams {
            prior_fed: 0.5,
            prior_weight: 2.0,
            fed_half_life_days: 90.0,
            told_share: 0.5,
            stranger_access: 0.25,
            viable_quantile: 0.2,
            viable_coverage: 0.5,
            survival_margin: 0.25,
            plan_temperature: 0.1,
            stayed_told_days: 120.0,
            outlook_short: 0.5,
            outlook_review_days: 7.0,
            walk_hours_day: 8.0,
            walking_age_years: 4.0,
            collapse_depletion: 0.6,
            outside_fed: 0.5,
            outside_weight: 1.0,
            w_support: 0.2,
            w_safety: 0.2,
            w_stake: 0.3,
            carried_par: 1.2,
            prior_spare_days: 25.0,
            unknown_share: 0.5,
            w_left: 1.0,
        }
    }
}

/// What a household believes of the share fed at a place: a Beta of mean `mean` and weight
/// `weight` (in observations).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodBelief {
    /// The belief's mean, 0–1.
    pub mean: f64,
    /// Its weight, in observations: the prior's and the impression's.
    pub weight: f64,
}

impl FoodBelief {
    /// The belief's `q` quantile: the pessimistic reading a plan is judged viable at.
    pub fn quantile(&self, q: f64) -> f64 {
        let m = self.mean.clamp(1e-6, 1.0 - 1e-6);
        let n = self.weight.max(1e-6);
        beta_quantile(m * n, (1.0 - m) * n, q)
    }
}

/// The crop year `day` falls in, when crop years begin on day of year `start` (the
/// destination-crowding calculation §2.3: each year on `sow_from_day + grow_days`).
pub fn crop_year(day: i64, start: i64) -> i64 {
    (day - start).div_euclid(civ_core::time::DAYS_PER_YEAR)
}

/// The day of year a crop year begins for `crop`: its first harvest from the start of sowing.
pub fn crop_year_start(crop: &civ_land::CropParams) -> i64 {
    i64::from(crop.sow_from_day) + i64::from(crop.grow_days)
}

/// What an impression of `day` weighs on `today`: `0.5^(age / fed_half_life_days)`, times
/// `told_share` if it was told, and nothing once a crop year has turned since it was had (when
/// crop years begin on day of year `year_start`; the calculation §2.3).
pub fn impression_weight(
    day: i64,
    today: i64,
    told: bool,
    gp: &GivingUpParams,
    year_start: Option<i64>,
) -> f64 {
    if year_start.is_some_and(|s| crop_year(day, s) != crop_year(today, s)) {
        return 0.0;
    }
    let age = (today - day).max(0) as f64;
    let w = 0.5f64.powf(age / gp.fed_half_life_days.max(1e-6));
    if told { w * gp.told_share } else { w }
}

/// What household's record `k` gives it to believe of the share fed at the place on `day` (the
/// brief's `food_belief`, the destination-crowding calculation §2.2): the prior of mean
/// `prior_fed` and weight `prior_weight`, pooled with the seen slot and the told slot, each
/// weighted by [`impression_weight`] (crop years beginning on day of year `year_start`, if
/// given). A place known only by word is the prior; an old impression drifts back to it, and one
/// from before the last harvest is no longer counted; a fresh one dominates. It reads only what
/// the household holds.
pub fn food_belief(
    k: &KnownPlace,
    day: i64,
    gp: &GivingUpParams,
    year_start: Option<i64>,
) -> FoodBelief {
    let (w0, m0) = (gp.prior_weight.max(1e-6), gp.prior_fed.clamp(0.0, 1.0));
    let (mut num, mut den) = (w0 * m0, w0);
    for (slot, told) in [(k.seen_slot(), false), (k.told_slot(), true)] {
        if let Some(i) = slot {
            let w = impression_weight(i.day, day, told, gp, year_start);
            num += w * f64::from(i.fed).clamp(0.0, 1.0);
            den += w;
        }
    }
    FoodBelief {
        mean: num / den,
        weight: den,
    }
}

/// What a household believes the hosts of a place could spare beyond their own wait (the
/// calculation §2.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpareBelief {
    /// `Ŝ`, kcal.
    pub kcal: f64,
    /// `τ`: the day of the newest slot it drew on, if it drew on one.
    pub newest: Option<i64>,
}

/// What household's record `k` gives it to believe the hosts there could spare on `day` (the
/// calculation §2.3): `k · (w0 · s0 · Ĥ + w_s · S_s + w_t · S_t) / (w0 + w_s + w_t)`, for `k`
/// the daily need a head `kcal_day`, `s0` the prior spare a home, `Ĥ` the homes of the newest
/// slot that counted any, else `own_homes` (its own settlement's: "a place like ours"), and each
/// slot's spare weighted as its share fed is (a slot with no spare figure weighing nothing here).
pub fn spare_belief(
    k: &KnownPlace,
    day: i64,
    gp: &GivingUpParams,
    year_start: Option<i64>,
    kcal_day: f64,
    own_homes: usize,
) -> SpareBelief {
    let slots = [(k.seen_slot(), false), (k.told_slot(), true)];
    let homes = slots
        .iter()
        .filter_map(|s| s.0)
        .filter(|i| i.homes > 0)
        .max_by_key(|i| i.day)
        .map_or(own_homes as f64, |i| f64::from(i.homes));
    let w0 = gp.prior_weight.max(1e-6);
    let (mut num, mut den) = (w0 * gp.prior_spare_days.max(0.0) * homes, w0);
    let mut newest: Option<i64> = None;
    for (slot, told) in slots {
        let Some(i) = slot else {
            continue;
        };
        let Some(spare) = i.spare else {
            continue;
        };
        let w = impression_weight(i.day, day, told, gp, year_start);
        if w <= 0.0 {
            continue;
        }
        num += w * f64::from(spare).max(0.0);
        den += w;
        newest = Some(newest.map_or(i.day, |d| d.max(i.day)));
    }
    SpareBelief {
        kcal: kcal_day * num / den,
        newest,
    }
}

/// The room a place is believed to have for a household short by `gap` kcal (the calculation
/// §2.2): `min(1, Ŝ / (claimants · gap))`, `claimants` being the household itself, the households
/// known to be going there and those expected to go unheard (`1 + Ĝ + Û`). With no gap, 1.
pub fn room(spare_kcal: f64, claimants: f64, gap: f64) -> f64 {
    if gap <= 0.0 {
        return 1.0;
    }
    (spare_kcal.max(0.0) / (claimants.max(1.0) * gap)).min(1.0)
}

/// The households a household expects to go from its settlement without having heard (`Û`, the
/// calculation §2.4): a share `unknown_share` of the `short` households there, less itself if it
/// is short and the `heard` it holds Going claims of, spread over the `places` it weighs.
pub fn unknown_going(
    gp: &GivingUpParams,
    short: usize,
    own_short: bool,
    heard: usize,
    places: usize,
) -> f64 {
    let rest = short
        .saturating_sub(usize::from(own_short))
        .saturating_sub(heard);
    gp.unknown_share.max(0.0) * rest as f64 / places.max(1) as f64
}

/// What a household believes of what lies beyond the map: the outside's prior alone.
pub fn outside_belief(gp: &GivingUpParams) -> FoodBelief {
    FoodBelief {
        mean: gp.outside_fed.clamp(0.0, 1.0),
        weight: gp.outside_weight.max(1e-6),
    }
}

/// A newcomer's access to what others at a place could spare it, 0–1: `stranger_access` with no
/// kin or ties there, rising toward 1 with them (`s / (1 + s)` of `kin + known`).
pub fn access(gp: &GivingUpParams, kin: usize, known: f64) -> f64 {
    let s = kin as f64 + known.max(0.0);
    let a = gp.stranger_access.clamp(0.0, 1.0);
    a + (1.0 - a) * s / (1.0 + s)
}

/// The share of its need over the horizon a household would have covered at a place: what it
/// carries there beyond the walk's food (`own`, a share of the horizon's need), and of the rest
/// the share fed it believes there times its access to what others could spare it.
pub fn coverage(own: f64, fed: f64, access: f64) -> f64 {
    let s = own.clamp(0.0, 1.0);
    (s + (1.0 - s) * fed.clamp(0.0, 1.0) * access.clamp(0.0, 1.0)).min(1.0)
}

/// Where a pending move goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveTo {
    /// A settlement, to live there.
    Settlement(PermanentId),
    /// The map's edge at a cell, to leave by it.
    Exit(u32),
}

/// Where a member of a moving household is in the move. Codes are part of saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoverState {
    /// Not yet set off: they take the move at their next decision.
    Waiting = 0,
    /// On the way.
    Going = 1,
    /// There, waiting for the others.
    Arrived = 2,
    /// No longer on the move: they decided again on the way, or never set off that day.
    Dropped = 3,
}

impl MoverState {
    /// Every state, in code order.
    pub const ALL: [MoverState; 4] = [
        MoverState::Waiting,
        MoverState::Going,
        MoverState::Arrived,
        MoverState::Dropped,
    ];

    /// The state numbered `code`.
    pub fn from_code(code: u8) -> Option<MoverState> {
        MoverState::ALL.get(usize::from(code)).copied()
    }
}

/// A member of a moving household.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    /// Who.
    pub person: PermanentId,
    /// Where they are in the move.
    pub state: MoverState,
    /// Whether they walk and carry (else they are carried, on their carriers' timings).
    pub carrier: bool,
}

/// A boat or cart a member of a moving household pulls (brief §3.2, §9.4; plan §8 28, fifth
/// item): it carries its payload in place of that member's load, and goes with the household on
/// arrival only if they arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pulled {
    /// The vehicle, a boat's or a cart's id.
    pub vehicle: PermanentId,
    /// The member who pulls (or paddles) it.
    pub by: PermanentId,
}

/// Which of `carriers` (able members, in the order they are to take one) pull which of
/// `vehicles` (each a vehicle a way would bring and its payload, kilograms), when each carrier
/// carries `carry_kg` on their back (brief §3.2, §9.4): the largest payload first (of equal
/// payloads the lower id), one carrier each, and only a vehicle that carries more than the one
/// pulling it would. With each its payload.
pub fn assign_pullers(
    vehicles: &[(PermanentId, f64)],
    carriers: &[PermanentId],
    carry_kg: f64,
) -> Vec<(Pulled, f64)> {
    let mut order: Vec<(PermanentId, f64)> = vehicles
        .iter()
        .copied()
        .filter(|v| v.1 > carry_kg)
        .collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    order
        .into_iter()
        .zip(carriers.iter().copied())
        .map(|((vehicle, kg), by)| (Pulled { vehicle, by }, kg))
        .collect()
}

/// What a moving party can carry, kilograms (brief §9.4): `carry_kg` for each of its `carriers`
/// not pulling a vehicle, and the `payloads` of those pulled.
pub fn carrying_kg(carriers: usize, payloads: &[f64], carry_kg: f64) -> f64 {
    carriers.saturating_sub(payloads.len()) as f64 * carry_kg + payloads.iter().sum::<f64>()
}

/// A household's move, decided at a midnight and carried out on the day after it (brief §9.3(b)):
/// its record, residence, land and carried goods change when the last member still on the move
/// arrives, and a move every member abandoned on the way turns back. Saved (places section,
/// schema 221): the seed of slice 2's journey record.
#[derive(Clone, Debug, PartialEq)]
pub struct PendingMove {
    /// Where it goes.
    pub to: MoveTo,
    /// The day it was decided (at that day's first midnight).
    pub day: i64,
    /// The slowest carrier's walking-speed factor: everyone on the move walks at it.
    pub pace: f32,
    /// Food it carries before other goods, kcal: the walk's and the horizon's.
    pub food_kcal: f64,
    /// Water it carries for the walk, kilograms.
    pub water_kg: f32,
    /// Its members as the move was decided, in id order.
    pub movers: Vec<Mover>,
    /// The boats and carts its members pull, largest payload first (brief §9.4; saved within
    /// schema 221, none in a save from before).
    pub pulled: Vec<Pulled>,
}

impl PendingMove {
    /// The mover `person`, if they are one.
    pub fn mover(&self, person: PermanentId) -> Option<&Mover> {
        self.movers.iter().find(|m| m.person == person)
    }

    /// Whether anyone is still to set off or on the way.
    pub fn under_way(&self) -> bool {
        self.movers
            .iter()
            .any(|m| matches!(m.state, MoverState::Waiting | MoverState::Going))
    }

    /// Whether anyone has arrived.
    pub fn arrived(&self) -> bool {
        self.movers.iter().any(|m| m.state == MoverState::Arrived)
    }
}

/// What came of the plans households that gave up weighed (brief §6's metrics: reported, never
/// targeted). Counters, never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GivingUpTally {
    /// Households who reconsidered: their hazard fired, or their outlook was short on a night
    /// they could weigh it.
    pub reconsidered: u64,
    /// Of them, those whose outlook alone brought them to it (their hazard did not fire).
    pub on_outlook: u64,
    /// Of them, those that drew staying.
    pub stayed: u64,
    /// Those whose only feasible plan was staying.
    pub trapped: u64,
    /// Those that drew a settlement within a day's walk, and an exit within it.
    pub chose_move: u64,
    pub chose_exit: u64,
    /// Those that drew a plan beyond the bound (a settlement, an exit or one whose reachability
    /// is unknown) and stayed (brief §3.3 step 5).
    pub held_by_bound: u64,
    /// Those that drew a move while a member stood across the water from home, with the
    /// household's boat or stranded there, and stayed for now (the ferry brief §7.6.4).
    pub held_across: u64,
    /// Plans weighed, and dropped by the physical screen, by the off-map rule (exits held back
    /// because an internal plan was believed viable) and by the survival screen.
    pub plans: u64,
    pub screened_out: u64,
    /// The screened out by the first test each failed (they sum to `screened_out`).
    pub screened: ScreenedOut,
    /// Of the trapped, those that knew no settlement to go to and no exit: no plan was weighed.
    pub trapped_unaware: u64,
    pub exits_held_back: u64,
    pub survival_dropped: u64,
    /// Moves that arrived at a settlement, households that reached an exit and left, and moves
    /// every member abandoned (turned back).
    pub moved: u64,
    pub left_map: u64,
    pub turned_back: u64,
    /// Goods left behind, kilograms.
    pub abandoned_kg: f64,
    /// Boats and carts set to be pulled or driven on the moves decided, and of those the ones
    /// that came with their household on arrival (plan §8 29, fifth item).
    pub vehicles_pulled: u64,
    pub vehicles_came: u64,
}

/// Why the physical screen dropped a plan: the first of its tests the plan failed (brief §3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenFail {
    /// No one in the household could walk it (or no activity moves house).
    Walkers,
    /// No route today.
    Route,
    /// Not water enough for a walk that passes none.
    Water,
    /// Its carriers cannot carry the carried and the walk's water.
    Carry,
    /// Not food enough carried for the walk.
    Provisions,
    /// A walker would collapse before its end.
    Collapse,
}

/// Plans dropped by the physical screen, by [`ScreenFail`]. Counters, never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenedOut {
    pub walkers: u64,
    pub route: u64,
    pub water: u64,
    pub carry: u64,
    pub provisions: u64,
    pub collapse: u64,
}

impl ScreenedOut {
    /// Counts one plan dropped for `why`.
    pub fn count(&mut self, why: ScreenFail) {
        *match why {
            ScreenFail::Walkers => &mut self.walkers,
            ScreenFail::Route => &mut self.route,
            ScreenFail::Water => &mut self.water,
            ScreenFail::Carry => &mut self.carry,
            ScreenFail::Provisions => &mut self.provisions,
            ScreenFail::Collapse => &mut self.collapse,
        } += 1;
    }

    /// Adds `other`'s counts.
    pub fn add(&mut self, other: &ScreenedOut) {
        self.walkers += other.walkers;
        self.route += other.route;
        self.water += other.water;
        self.carry += other.carry;
        self.provisions += other.provisions;
        self.collapse += other.collapse;
    }

    /// Every plan counted.
    pub fn total(&self) -> u64 {
        self.walkers + self.route + self.water + self.carry + self.provisions + self.collapse
    }
}

/// What the eligibility rules read of a plan: its pessimistic coverage, whether it is believed
/// viable, and whether it leaves the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanFacts {
    pub pessimistic: f64,
    pub viable: bool,
    pub exit: bool,
}

/// The plans of `plans` a household may draw among (brief §3.3, steps 2–3), by index: exits only
/// if no other plan is believed viable, then none whose pessimistic coverage is more than `margin`
/// below the best remaining one's. The best always remains, so the set is never empty while
/// `plans` is not. Applied before the draw, so no draw can pick a plan it drops.
pub fn eligible(plans: &[PlanFacts], margin: f64) -> Vec<usize> {
    let internal_viable = plans.iter().any(|p| !p.exit && p.viable);
    let open: Vec<usize> = (0..plans.len())
        .filter(|&i| !(plans[i].exit && internal_viable))
        .collect();
    let best = open
        .iter()
        .map(|&i| plans[i].pessimistic)
        .fold(f64::NEG_INFINITY, f64::max);
    open.into_iter()
        .filter(|&i| plans[i].pessimistic >= best - margin)
        .collect()
}

/// The natural logarithm of the gamma function (Lanczos, g = 7, nine terms), for `x > 0`.
fn ln_gamma(x: f64) -> f64 {
    const G: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        // Reflection.
        let pi = std::f64::consts::PI;
        return (pi / (pi * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = G[0];
    let t = x + 7.5;
    for (i, g) in G.iter().enumerate().skip(1) {
        a += g / (x + i as f64);
    }
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

/// The continued fraction of the regularized incomplete beta (modified Lentz).
fn beta_fraction(a: f64, b: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..300 {
        let m = f64::from(m);
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-12 {
            break;
        }
    }
    h
}

/// The regularized incomplete beta `I_x(a, b)`: the Beta(a, b) distribution's value at `x`.
pub fn beta_cdf(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let front =
        (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        front * beta_fraction(a, b, x) / a
    } else {
        1.0 - front * beta_fraction(b, a, 1.0 - x) / b
    }
}

/// The `q` quantile of Beta(a, b), by bisection on [`beta_cdf`].
pub fn beta_quantile(a: f64, b: f64, q: f64) -> f64 {
    let q = q.clamp(0.0, 1.0);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if beta_cdf(a, b, mid) < q {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::{FoodHow, PlaceHow};

    fn pid(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("non-zero")
    }

    /// A place known by word holding an impression `food` of `day`: in the seen slot if `how` is
    /// seen, else in the told slot (schema 230).
    fn place(food: Option<f32>, day: Option<i64>, how: FoodHow) -> KnownPlace {
        let told = how == FoodHow::Told;
        KnownPlace {
            settlement: pid(9),
            how: PlaceHow::Told,
            from: None,
            first: 0,
            last: 0,
            food: food.filter(|_| !told),
            visited: None,
            food_day: day.filter(|_| !told),
            food_how: FoodHow::Seen,
            spare: None,
            homes: 0,
            told_food: food.filter(|_| told),
            told_day: day.filter(|_| told),
            told_spare: None,
            told_homes: 0,
        }
    }

    #[test]
    fn the_beta_quantile_matches_known_values() {
        // Beta(1, 1) is uniform; Beta(2, 2)'s median is a half; Beta(2, 1)'s cdf is x².
        assert!((beta_quantile(1.0, 1.0, 0.2) - 0.2).abs() < 1e-9);
        assert!((beta_quantile(2.0, 2.0, 0.5) - 0.5).abs() < 1e-9);
        assert!((beta_quantile(2.0, 1.0, 0.25) - 0.5).abs() < 1e-9);
        assert!((beta_cdf(0.5, 0.5, 0.5) - 0.5).abs() < 1e-9);
        // A heavier belief of the same mean is read less pessimistically.
        let light = FoodBelief {
            mean: 0.6,
            weight: 2.0,
        };
        let heavy = FoodBelief {
            mean: 0.6,
            weight: 20.0,
        };
        assert!(light.quantile(0.2) < heavy.quantile(0.2));
        assert!(heavy.quantile(0.2) < 0.6);
    }

    #[test]
    fn a_place_known_only_by_word_is_the_prior_and_impressions_fade_to_it() {
        let gp = GivingUpParams::core();
        let word = food_belief(&place(None, None, FoodHow::Seen), 100, &gp, None);
        assert_eq!((word.mean, word.weight), (gp.prior_fed, gp.prior_weight));
        let fresh = food_belief(&place(Some(0.9), Some(100), FoodHow::Seen), 100, &gp, None);
        let old = food_belief(&place(Some(0.9), Some(0), FoodHow::Seen), 400, &gp, None);
        let told = food_belief(&place(Some(0.9), Some(100), FoodHow::Told), 100, &gp, None);
        assert!(fresh.mean > told.mean && told.mean > old.mean && old.mean > gp.prior_fed);
        assert!(fresh.weight > told.weight && told.weight > old.weight);
        // A fresh sighting of 0.9 with the prior of two observations of 0.5.
        assert!((fresh.mean - (2.0 * 0.5 + 0.9) / 3.0).abs() < 1e-6);
    }

    #[test]
    fn both_slots_pool_with_the_prior_and_a_turned_crop_year_counts_for_nothing() {
        // The destination-crowding calculation §2.3, §3.2: crop years beginning on day 190.
        let gp = GivingUpParams::core();
        let start = Some(190);
        let mut k = place(Some(1.0), Some(140), FoodHow::Seen);
        // A sighting 45 days old in the same crop year weighs 0.5^(45/90).
        let b = food_belief(&k, 185, &gp, start);
        let w = 0.5f64.powf(45.0 / 90.0);
        assert!((b.weight - (2.0 + w)).abs() < 1e-12, "{b:?}");
        assert!((b.mean - (2.0 * 0.5 + w) / (2.0 + w)).abs() < 1e-12);
        // Once a harvest has begun since (day 190), it counts for nothing: the prior exactly.
        let b = food_belief(&k, 191, &gp, start);
        assert_eq!((b.mean, b.weight), (gp.prior_fed, gp.prior_weight));
        assert_eq!(impression_weight(140, 191, false, &gp, start), 0.0);
        // Without the crop calendar the rule is today's.
        assert!(impression_weight(140, 191, false, &gp, None) > 0.0);
        // A told impression from an arrival (fed 0, three days old) pools with a 60-day sighting
        // of fed 1.0 and lowers the mean below the sighting's alone.
        let mut seen = place(Some(1.0), Some(100), FoodHow::Seen);
        let alone = food_belief(&seen, 160, &gp, start);
        seen.told_food = Some(0.0);
        seen.told_day = Some(157);
        let both = food_belief(&seen, 160, &gp, start);
        assert!(both.mean < alone.mean, "{both:?} {alone:?}");
        let wt = gp.told_share * 0.5f64.powf(3.0 / 90.0);
        assert!((both.weight - alone.weight - wt).abs() < 1e-12);
        // The spare: with no figure held, the prior's homes times `s0`, a day's need a head each.
        k.homes = 12;
        let s = spare_belief(&k, 185, &gp, start, 2000.0, 30);
        assert!((s.kcal - 2000.0 * 25.0 * 12.0).abs() < 1e-6, "{s:?}");
        assert_eq!(s.newest, None);
        // With no homes counted, those of its own settlement.
        k.homes = 0;
        let s = spare_belief(&k, 185, &gp, start, 2000.0, 30);
        assert!((s.kcal - 2000.0 * 25.0 * 30.0).abs() < 1e-6);
        // A sighting of 300 person-days spare among 20 homes, today.
        k.spare = Some(300.0);
        k.homes = 20;
        k.food_day = Some(185);
        let s = spare_belief(&k, 185, &gp, start, 2000.0, 30);
        let want = 2000.0 * (2.0 * 25.0 * 20.0 + 300.0) / 3.0;
        assert!((s.kcal - want).abs() < 1e-6, "{s:?}");
        assert_eq!(s.newest, Some(185));
        // From before the harvest it is the prior again.
        let s = spare_belief(&k, 191, &gp, start, 2000.0, 30);
        assert!((s.kcal - 2000.0 * 25.0 * 20.0).abs() < 1e-6);
        assert_eq!(s.newest, None);
    }

    #[test]
    fn room_divides_the_spare_among_the_claimants_and_the_unheard_are_spread_over_places() {
        assert_eq!(room(100.0, 1.0, 0.0), 1.0);
        assert_eq!(room(100.0, 1.0, 50.0), 1.0);
        assert!((room(100.0, 4.0, 50.0) - 0.5).abs() < 1e-12);
        assert_eq!(room(0.0, 1.0, 50.0), 0.0);
        let gp = GivingUpParams::core();
        // Ten short at home, itself among them, three heard going, two places weighed.
        assert!((unknown_going(&gp, 10, true, 3, 2) - 0.5 * 6.0 / 2.0).abs() < 1e-12);
        assert_eq!(unknown_going(&gp, 1, true, 0, 3), 0.0);
        assert_eq!(unknown_going(&gp, 2, false, 5, 1), 0.0);
        assert_eq!(crop_year(189, 190), -1);
        assert_eq!(crop_year(190, 190), 0);
        assert_eq!(crop_year(190 + 365, 190), 1);
    }

    #[test]
    fn the_spare_pools_both_slots_each_at_its_weight_with_the_homes_of_the_newer() {
        // The thirty-fourth coverage pass (the calculation §2.3): a sighting of 300 person-days
        // among 12 homes 60 days old, and word of 60 among 30 homes 10 days old.
        let gp = GivingUpParams::core();
        let mut k = place(Some(1.0), Some(100), FoodHow::Seen);
        (k.spare, k.homes) = (Some(300.0), 12);
        (k.told_food, k.told_day, k.told_spare, k.told_homes) =
            (Some(0.5), Some(150), Some(60.0), 30);
        let (w0, s0, half) = (gp.prior_weight, gp.prior_spare_days, gp.fed_half_life_days);
        let weighed = |homes: f64, seen_age: f64, told_age: f64| {
            let ws = 0.5f64.powf(seen_age / half);
            let wt = gp.told_share * 0.5f64.powf(told_age / half);
            2000.0 * (w0 * s0 * homes + ws * 300.0 + wt * 60.0) / (w0 + ws + wt)
        };
        let s = spare_belief(&k, 160, &gp, None, 2000.0, 7);
        assert!((s.kcal - weighed(30.0, 60.0, 10.0)).abs() < 1e-6, "{s:?}");
        assert_eq!(s.newest, Some(150));
        // Seen since the word: its homes, and its day the newest.
        k.food_day = Some(155);
        let s = spare_belief(&k, 160, &gp, None, 2000.0, 7);
        assert!((s.kcal - weighed(12.0, 5.0, 10.0)).abs() < 1e-6, "{s:?}");
        assert_eq!(s.newest, Some(155));
    }

    #[test]
    fn exits_wait_on_every_internal_plan_and_the_dominated_are_never_drawn() {
        let plan = |pessimistic: f64, viable: bool, exit: bool| PlanFacts {
            pessimistic,
            viable,
            exit,
        };
        // Staying (not viable), a viable place beyond the bound, an exit better than both, and
        // a place far below the best.
        let plans = [
            plan(0.35, false, false),
            plan(0.55, true, false),
            plan(0.90, true, true),
            plan(0.05, false, false),
        ];
        assert_eq!(
            eligible(&plans, 0.25),
            vec![0, 1],
            "no exit while a place is viable"
        );
        // With no internal plan viable the exit joins, and staying, survival-dominated, drops.
        let plans = [
            plan(0.30, false, false),
            plan(0.45, false, false),
            plan(0.90, false, true),
        ];
        assert_eq!(eligible(&plans, 0.25), vec![2]);
        assert_eq!(eligible(&plans, 0.7), vec![0, 1, 2]);
        // Over 10,000 draws the eligible are drawn at their softmax shares and the rest never.
        let plans = [
            plan(0.20, false, false),
            plan(0.35, false, false),
            plan(0.02, false, false),
            plan(0.30, false, true),
        ];
        let values = [0.0, 0.1, 0.5, 0.05];
        let open = eligible(&plans, 0.25);
        assert_eq!(open, vec![0, 1, 3], "the third is survival-dominated");
        let vals: Vec<f64> = open.iter().map(|&i| values[i]).collect();
        let shares = crate::decide::eligible_shares(&vals, 0.1);
        let mut drawn = [0u32; 3];
        let mut rng = civ_core::rng::Rng64::from_key(&[7, 7]);
        for _ in 0..10_000 {
            let (k, _) = crate::decide::choose_eligible(&vals, 0.1, rng.next_f64());
            drawn[k] += 1;
        }
        for (k, &n) in drawn.iter().enumerate() {
            let got = f64::from(n) / 10_000.0;
            assert!(
                (got - shares[k]).abs() < 0.02,
                "{k}: {got} against {}",
                shares[k]
            );
        }
        // A fixed temperature: the same gap means the same odds however the values spread.
        let a = crate::decide::eligible_shares(&[0.0, 0.1], 0.1);
        let b = crate::decide::eligible_shares(&[0.0, 0.1, -5.0], 0.1);
        assert!((a[1] / a[0] - b[1] / b[0]).abs() < 1e-9);
        // Staying, scored zero, is drawn though a move scores above it.
        assert!(crate::decide::eligible_shares(&[0.0, 0.05], 0.1)[0] > 0.3);
    }

    #[test]
    fn coverage_is_what_is_carried_and_a_share_of_the_rest_by_belief_and_access() {
        let gp = GivingUpParams::core();
        assert_eq!(coverage(0.0, 0.5, 1.0), 0.5);
        assert_eq!(coverage(0.5, 0.5, 1.0), 0.75);
        assert_eq!(coverage(2.0, 0.0, 0.0), 1.0);
        assert_eq!(access(&gp, 0, 0.0), gp.stranger_access);
        assert!(access(&gp, 1, 0.0) > access(&gp, 0, 0.5));
        assert!(access(&gp, 10, 0.0) < 1.0);
    }

    #[test]
    fn pullers_take_the_largest_payloads_first_and_only_those_worth_more_than_a_back() {
        let carts = [
            (pid(5), 150.0),
            (pid(3), 400.0),
            (pid(4), 15.0),
            (pid(2), 150.0),
        ];
        let able = [pid(10), pid(11)];
        let got = assign_pullers(&carts, &able, 20.0);
        assert_eq!(
            got,
            vec![
                (
                    Pulled {
                        vehicle: pid(3),
                        by: pid(10)
                    },
                    400.0
                ),
                (
                    Pulled {
                        vehicle: pid(2),
                        by: pid(11)
                    },
                    150.0
                ),
            ]
        );
        // A vehicle carrying no more than a back is not pulled, and nobody pulls with no one able.
        assert!(assign_pullers(&[(pid(4), 20.0)], &able, 20.0).is_empty());
        assert!(assign_pullers(&carts, &[], 20.0).is_empty());
        // Two carriers, one pulling a 150 kg cart: one back and the cart.
        assert!((carrying_kg(2, &[150.0], 20.0) - 170.0).abs() < 1e-12);
        assert!((carrying_kg(2, &[], 20.0) - 40.0).abs() < 1e-12);
    }
}
