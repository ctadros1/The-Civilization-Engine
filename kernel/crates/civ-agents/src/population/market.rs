//! Markets (slice I, ADR-0006 §4): each household reviews, on its own day, what it can spare and
//! the terms it posts; a buyer looks for the offer in its settlement that costs it the fewest
//! hours of its own work, the walk included; and the trade settles through the ledger when the
//! buyer arrives.

use std::collections::{BTreeMap, BTreeSet};

use civ_core::time::{DAYS_PER_YEAR, SimTime};
use civ_core::{FastMap, Handle, PermanentId};
use civ_land::LandParams;
use civ_world::nav::TravelField;

use super::learning::Asking;
use super::terms_kept::Door;
use super::payment_weight::{
    MOST_LOADS, Taken, TermsWeighed, Trip, in_their_places, loads_of, one_load, wanted_as_pay,
};
use super::{Ctx, Population, cell_of, fuel_per_day, stores_now, worth};
use crate::condition;
use crate::decide::{self, TradeOption, TradeWorth};
use crate::firm::{BookKind, Entry};
use crate::ledger::{Channel, Leg, Trade};
use crate::make;
use crate::market::{Market, Offer};
use crate::params::{Catalog, GoodDef, GoodUse, MarketParams, PeopleParams, RecipeDef};
use crate::person::{Household, Person, stock_kcal};
use crate::reports::{Errand, Missed, PriceReport, ReportHow};
use crate::value;

/// Food a household keeps beyond what sees it to its next harvest before it offers any, a share
/// of that (a tuning value).
const FOOD_KEEP_MARGIN: f64 = 0.25;
/// Least of a tool worth offering, standard tools.
pub(super) const MIN_OFFER_TOOL: f64 = 0.5;
/// Least of any other good worth offering, kilograms.
pub(super) const MIN_OFFER_KG: f64 = 5.0;
/// Most goods a seller accepts in payment.
const MAX_PAYMENTS: usize = 4;

/// The farthest a landing may be from a seller's door for an errand by boat, metres (M8b slice
/// CO): its load is carried between them a hand load at a time, which the errand prices, so this
/// only bounds the search (about three quarters of an hour's walk).
pub(crate) const LANDING_WALK_M: f32 = 3_000.0;

/// A way by boat to a seller's door, as an errand prices it.
struct BoatWay {
    from: u32,
    to: u32,
    /// Hours to the boat and back, by water there and back, and from the landing to the door and
    /// back; and the walk one way between home and the boat, and between the landing and the door.
    travel_h: f64,
    home_walk_h: f64,
    far_walk_h: f64,
    payload_kg: f64,
    handling_kg_min: f64,
}
/// A way by cart to a seller's door and back, as an errand prices it: the hours there and back,
/// and the cart's load and handling.
struct CartWay {
    travel_h: f64,
    payload_kg: f64,
    handling_kg_min: f64,
    /// The fuel a motor cart burns on the trip, by good index and kilograms (M11b, second part).
    fuel: Option<(usize, f64)>,
}
/// Least a food stays good for to be offered, days: food that keeps (grain), not food made to
/// be eaten soon (bread).
const OFFER_FOOD_HALF_LIFE_DAYS: f64 = 365.0;

/// What a household keeps of each good, and how much more of each it wants, 0–1: 1 when it is
/// short of it, less as it holds more than it keeps, 0 for what it has no use for; and the food
/// it can spare beyond what it keeps, in years of its own need.
#[derive(Clone, Debug, Default)]
pub(crate) struct Holding {
    pub keep: Vec<f64>,
    pub want: Vec<f64>,
    /// What it holds of each good, as the holding was asked of it.
    pub held: Vec<f64>,
    /// The food it holds, kcal.
    pub food: f64,
    /// Of `keep`, what it keeps of each good for its workshops' fuel (§8 18, eighth): kilograms.
    pub works: Vec<f64>,
    pub spare_years: f64,
    /// The food it keeps to see it to its next harvest and its margin, kcal.
    pub food_keep: f64,
}

impl Holding {
    /// Whether `other` is the same to the bit (a kept holding against one worked out afresh).
    fn same_as(&self, other: &Holding) -> bool {
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
        bits(&self.keep) == bits(&other.keep)
            && bits(&self.want) == bits(&other.want)
            && bits(&self.held) == bits(&other.held)
            && self.food.to_bits() == other.food.to_bits()
            && bits(&self.works) == bits(&other.works)
            && self.spare_years.to_bits() == other.spare_years.to_bits()
            && self.food_keep.to_bits() == other.food_keep.to_bits()
    }
}

/// What a decision has already worked out for its household now that the market would ask
/// again: what each good costs it in its own hours (worked out when first wanted), the tools
/// it wants, capped by the power it could use, and what it keeps and wants of each good from
/// the decision's stores (worked out when first wanted). The same as asked afresh, only not
/// asked twice.
#[derive(Clone, Copy)]
pub(crate) struct Known<'a> {
    pub costs: &'a std::cell::OnceCell<Vec<Option<f64>>>,
    pub wants: &'a [f64],
    /// [`Population::holding_with`] of the decision's household and stores, with these costs and
    /// wants: one decision's sale, purchase and paid work ask it of the same stores.
    pub holding: &'a std::cell::OnceCell<Holding>,
    /// The way it would make each tool ([`make::way_to_tool`], weighed from the decision's
    /// stores), by good, worked out when first wanted: its holding and the decision's making
    /// weigh the same tools.
    pub ways: &'a [std::cell::OnceCell<Option<usize>>],
    /// The catalogue's servers and makers, read once for the decision ([`make::Lookup`]).
    pub lookup: &'a make::Lookup<'a>,
}

impl Known<'_> {
    /// The way to tool `t` ([`make::way_to_tool`] by `weigh`, which must be the decision's own),
    /// kept after the first ask (an exact cut, ADR-0028 §1).
    pub(crate) fn way_to_tool(
        &self,
        catalog: &Catalog,
        t: usize,
        weigh: &dyn make::Weigh,
    ) -> Option<usize> {
        let fresh = || make::way_to_tool(catalog, self.lookup, t, weigh);
        let way = match self.ways.get(t) {
            Some(cell) => *cell.get_or_init(fresh),
            None => fresh(),
        };
        debug_assert_eq!(way, fresh());
        way
    }
}

/// A vehicle a household could make that would keep it `gain_h` hours beyond the walk's on the
/// best errand it weighed (M8b slice CO, third part; slice CP, third part): its catalog index and
/// the cell it would be made at (a boat's bank, a cart's door).
struct VehicleWish {
    vehicle: usize,
    at: u32,
    gain_h: f64,
}

/// A seller a buyer could go to: its id, where it is, its offers, whether it is a workshop, how
/// far it is (none: by the buyer's walk), and how much the buyer believes its offers still stand
/// (1 for offers seen as they are; a report's weight for another settlement's, ADR-0019 §1).
struct Seller<'a> {
    id: PermanentId,
    at: (f32, f32),
    offers: std::borrow::Cow<'a, [Offer]>,
    firm: bool,
    walk_min: Option<f64>,
    weight: f64,
}

/// The households of each settlement that offer each good, as the settlement's index lists them
/// ([`Population::households_in`]), so a buyer weighs only the neighbours offering something it
/// may want ([`Population::find_deal`]; §8 35, thirteenth: an exact cut, ADR-0028 §1). Brought
/// up to date at each read: a household whose offers changed, or that came or went, is listed
/// again; made again from the settlements' index after that was ([`Population::forget_offers`]).
/// Derived, never saved.
#[derive(Debug, Default)]
pub(super) struct OfferIndex {
    built: bool,
    /// Households to list again before the next read.
    dirty: Vec<Handle<Household>>,
    /// Per settlement, per good, the households of it offering it.
    by_good: FastMap<PermanentId, BTreeMap<u16, BTreeSet<Handle<Household>>>>,
    /// Per household listed, its settlement and the goods it is listed under.
    listed: FastMap<Handle<Household>, (PermanentId, Vec<u16>)>,
}

impl OfferIndex {
    fn unlist(&mut self, h: Handle<Household>) {
        let Some((s, goods)) = self.listed.remove(&h) else {
            return;
        };
        let Some(by_good) = self.by_good.get_mut(&s) else {
            return;
        };
        for g in goods {
            if let Some(set) = by_good.get_mut(&g) {
                set.remove(&h);
                if set.is_empty() {
                    by_good.remove(&g);
                }
            }
        }
    }

    fn list(&mut self, h: Handle<Household>, s: PermanentId, x: &Household) {
        self.unlist(h);
        if x.offers.is_empty() {
            return;
        }
        let mut goods: Vec<u16> = x.offers.iter().map(|o| o.good).collect();
        goods.sort_unstable();
        goods.dedup();
        let by_good = self.by_good.entry(s).or_default();
        for &g in &goods {
            by_good.entry(g).or_default().insert(h);
        }
        self.listed.insert(h, (s, goods));
    }
}

/// Household `x` as a seller at its home, by its own offers.
fn household_seller(x: &Household) -> Seller<'_> {
    Seller {
        id: x.id,
        at: x.home,
        offers: std::borrow::Cow::Borrowed(x.offers.as_slice()),
        firm: false,
        walk_min: None,
        weight: 1.0,
    }
}

/// A purchase as it stands: from whom, what, how much, and what it is paid with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Deal {
    pub seller: PermanentId,
    /// The seller is a workshop.
    pub firm: bool,
    pub at: (f32, f32),
    pub walk_min: f64,
    pub good: usize,
    pub units: f64,
    pub payment: usize,
    pub paid: f64,
    /// Loads one person carries the payment in.
    pub loads: u32,
    /// What the seller's terms say a unit is worth to it, hours.
    pub ask_h: f64,
    /// Hours of its own work the buyer saves, the walk included.
    pub saving_h: f64,
    pub worth: TradeWorth,
}

/// The ask after a review (research 08-04 §1.2: a cost anchor with a restrained scarcity
/// response): half the way toward the anchor, nudged up by demand nobody met and down when
/// nothing sold, never more than `max_change` either way.
fn reviewed_ask(prev: f64, anchor: f64, unmet: bool, unsold: bool, max_change: f64) -> f64 {
    let mut step = 0.5 * (anchor / prev.max(1e-9)).ln();
    if unmet {
        step += max_change / 2.0;
    }
    if unsold {
        step -= max_change / 2.0;
    }
    prev * step.clamp(-max_change, max_change).exp()
}

/// A seller's anchor for a good, its cost and margin `anchor`, when it can spare `spare_years`
/// of its own need of it: lower the more it can spare, by `exp(-response × s)` with `s` at most
/// one year (research 08-04 §1.2: modest inventory feedback; 08-05 §1.5: a seasonal producer's
/// stock against its trajectory to the next harvest, here measured in years of need so that a
/// store drawn down as planned does not move it).
fn stock_anchor(anchor: f64, spare_years: f64, response: f64) -> f64 {
    anchor * (-response.max(0.0) * spare_years.clamp(0.0, 1.0)).exp()
}

/// Whether a household offers what it holds of good `d` beyond what it keeps: a tool that can be
/// carried away, food not kept back for sowing, materials and stores (pots), and fuel beyond its
/// hearth's days (§8 17, fifth; research 08-16 §1.4: fuel is a household necessity and an input,
/// bought as food is).
pub(crate) fn can_offer(d: &GoodDef) -> bool {
    match d.purpose {
        GoodUse::Tool => !d.tool.as_ref().is_some_and(|t| t.fixed),
        GoodUse::Food => !d.kept_back(),
        GoodUse::Material | GoodUse::Store | GoodUse::Fuel => true,
    }
}

impl Population {
    /// The market of `settlement`, once anything has been offered or wanted there.
    pub fn market(&self, settlement: PermanentId) -> Option<&Market> {
        self.markets.iter().find(|m| m.settlement == settlement)
    }

    /// The money of `settlement`: the good most of its payments settle in, if one does (ADR-0006
    /// §4).
    pub fn money_of(
        &self,
        settlement: Option<PermanentId>,
        params: &MarketParams,
    ) -> Option<usize> {
        self.market(settlement?)?
            .money(params.money_share, params.money_min_trades)
    }

    fn market_mut(
        &mut self,
        settlement: PermanentId,
        goods: usize,
        day: i64,
        memory_days: f64,
    ) -> &mut Market {
        let i = match self.markets.iter().position(|m| m.settlement == settlement) {
            Some(i) => i,
            None => {
                self.markets.push(Market::new(settlement, goods, day));
                self.markets.len() - 1
            }
        };
        let m = &mut self.markets[i];
        m.age_to(day, memory_days);
        m
    }

    /// Whether household `hh`, holding `stores`, can work recipe `r` as a way to a tool (M7d
    /// slice CE): someone in it knows its technique, and each input it is short of comes from a
    /// place it knows (a patch it has worked, a deposit its settlement knows) or one it could
    /// search out (a gathering it can do, as for bog ore or reeds), or is made, by a
    /// recipe it knows, of inputs it holds, knows where to find or may pick out of a heap or a tip
    /// (ADR-0044 §2), or makes so in turn, as many
    /// steps back as it keeps materials ([`MATERIAL_DEPTH`]: bar from bloom, bloom from ore and
    /// charcoal, charcoal from wood). A way it believes cheap but cannot get the makings of is no
    /// way. Salvage a neighbour of its settlement offers is to be had too (salvage picked to
    /// sell, ADR-0044 §2 as amended 2026-12-17).
    pub(crate) fn can_work_way(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        r: &crate::params::RecipeDef,
    ) -> bool {
        let offered = |g: usize| self.salvage_offered(hh, g);
        self.can_work_way_with(ctx, hh, stores, r, &offered)
    }

    /// Whether a neighbour of household `hh`'s settlement (a household or an open workshop, not
    /// its own) offers salvage good `g` now.
    pub(crate) fn salvage_offered(&self, hh: &Household, g: usize) -> bool {
        let Some(s) = hh.settlement else {
            return false;
        };
        let offers = |o: &crate::market::Offer| usize::from(o.good) == g && o.units > 0.0;
        self.households_in(s)
            .filter(|x| x.id != hh.id)
            .any(|x| x.offers.iter().any(offers))
            || self
                .open_firms()
                .filter(|f| f.settlement == Some(s) && f.owner != hh.id)
                .any(|f| f.offers.iter().any(offers))
    }

    /// [`Self::can_work_way`], with the salvage it may count on beyond what it holds or may pick
    /// out of a heap or a tip given by `had`: what a neighbour offers, or, weighing what it would
    /// want were it to be had, every salvage good.
    pub(crate) fn can_work_way_with(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        r: &crate::params::RecipeDef,
        had: &dyn Fn(usize) -> bool,
    ) -> bool {
        let catalog = ctx.catalog;
        let knows = |t: usize| self.household_knows(&hh.members, t);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0);
        let found = |g: usize| {
            hh.known.iter().any(|k| {
                ctx.land_params
                    .resources
                    .get(usize::from(k.resource))
                    .is_some_and(|res| res.good == g)
            }) || hh.settlement.is_some_and(|s| {
                ctx.land
                    .deposits
                    .iter()
                    .any(|d| usize::from(d.body.good) == g && self.knows_deposit(s, d.id))
            })
        };
        // Or that someone of it could go and gather where such a thing grows or lies, as it
        // searches for any patch (bog ore, reeds), not only one it has worked.
        let gathered = |g: usize| {
            catalog.activities.iter().any(|a| {
                a.behavior == crate::params::Behavior::Gather
                    && a.technique.is_none_or(&knows)
                    && a.resource
                        .and_then(|r| ctx.land_params.resources.get(r))
                        .is_some_and(|res| res.good == g)
            })
        };
        // Or that lies to be picked out of its heap or its polity's open tip (ADR-0044 §2).
        let gets = |g: usize, amount: f64| {
            held(g) >= amount - 1e-9
                || found(g)
                || gathered(g)
                || self.lies_to_pick(ctx, hh, g, amount)
                || (make::is_salvage(&catalog.goods, g) && had(g))
        };
        r.technique.is_none_or(&knows)
            && r.inputs.iter().all(|&(g, amount)| {
                gets(g, amount) || makes(catalog, &knows, &gets, g, MATERIAL_DEPTH - 1)
            })
    }

    /// What a unit of good `p` is worth to household `hh`, holding `held` of it, as a payment,
    /// hours of its own work: its own cost (`own`); or, for a good paid by weight as money (M7d
    /// slice CD, ADR-0027 §5), the greater of that and what a unit bought in its purchases its
    /// markets remember, at its own costs (`costs`) of what it bought and faded by the markets'
    /// memory, less the hours of verifying it. Beyond its desired balance, `money_days` of its
    /// spending in it, what a unit buys is worth less to it, as stores beyond a target are
    /// (target ÷ held). The quantity of money reaches prices only by this belief.
    ///
    /// A money its polity's common store takes for its levy is worth to it at least the grain a
    /// unit pays for, as far as the levy could take it (M7d slice CE3b; research 08-06 §1.4: an
    /// authority makes a medium more useful by accepting it for obligations it enforces).
    pub(crate) fn pay_worth(
        &self,
        ctx: &Ctx,
        hh: &Household,
        p: usize,
        own: Option<f64>,
        held: f64,
        costs: &[Option<f64>],
    ) -> Option<f64> {
        let raw = self.pay_worth_raw(ctx, hh, p, own, held);
        let Some(money) = ctx.catalog.goods.get(p).and_then(|g| g.money.as_ref()) else {
            return raw;
        };
        // One who can assay a coin values it by the metal in the pieces it would pay with, at its
        // own cost of the metal, not by what it bought (M7d slice CE4a, ADR-0027 §6).
        let raw = if money.coin && self.assays(hh.id, money.assay) {
            self.assayed_worth(hh, money, costs)
                .map(|v| v - money.verify_h)
                .filter(|&v| v > 0.0)
        } else if money.note {
            // A note is worth the good it is redeemed in, by belief (M10d slice EH, second part).
            match (raw, self.note_worth(ctx, hh, costs)) {
                (Some(r), Some(n)) => Some(r.max(n)),
                (r, n) => r.or(n),
            }
        } else if money.coin {
            // One who cannot assay takes another polity's pieces, which it pays with first, by
            // weight at the coin's discount, less weighing them, unless what they bought says
            // more (M7d slice CE4c).
            match self.foreign_worth(ctx, hh, money, costs) {
                Some(f) => Some(raw.map_or(f, |r| r.max(f))),
                None => raw,
            }
        } else {
            raw
        };
        let floor = self
            .levy_floor(ctx, hh, p, held, costs)
            .map(|f| f - money.verify_h)
            .filter(|&f| f > 0.0);
        match (raw, floor) {
            (Some(r), Some(f)) => Some(r.max(f)),
            (r, f) => r.or(f),
        }
    }

    /// What a piece of another polity's issue is worth by weight to household `hh`, which cannot
    /// assay it, in hours, when it holds such pieces (M7d slice CE4c): the metal in the lightest it
    /// holds, at what the metal is worth to it (its own cost, or what metal bought it), less the
    /// coin's foreign discount and the hours of weighing it.
    pub(crate) fn foreign_worth(
        &self,
        ctx: &Ctx,
        hh: &Household,
        money: &crate::params::MoneyDef,
        costs: &[Option<f64>],
    ) -> Option<f64> {
        let coinage = &self.order.coinage;
        let home = self.home_issuer(hh.id);
        let kg = coinage
            .purse(hh.id)?
            .counts
            .iter()
            .filter_map(|&(i, _)| coinage.cohort(i))
            .filter(|c| Some(c.issuer) != home)
            .map(|c| c.metal_kg())
            .reduce(f64::min)?;
        let metal = money.metal?;
        let held = hh.stores.get(metal).copied().unwrap_or(0.0);
        let metal_h =
            self.pay_worth_raw(ctx, hh, metal, costs.get(metal).copied().flatten(), held)?;
        let w = kg * metal_h * (1.0 - money.foreign_discount) - money.foreign_assay_h;
        (w > 0.0).then_some(w)
    }

    /// What a piece of coin `money` is worth to household `hh`, which can assay it, in hours: the
    /// metal in the piece it would pay with (of the issues its purse holds, the one holding least;
    /// with none, the newest struck), at its own cost of the metal (M7d slice CE4a).
    pub(crate) fn assayed_worth(
        &self,
        hh: &Household,
        money: &crate::params::MoneyDef,
        costs: &[Option<f64>],
    ) -> Option<f64> {
        let metal_h = costs.get(money.metal?).copied().flatten()?;
        let coinage = &self.order.coinage;
        let kg = match coinage.purse(hh.id) {
            Some(p) => p
                .counts
                .iter()
                .filter_map(|&(i, _)| coinage.cohort(i).map(|c| c.metal_kg()))
                .reduce(f64::min)?,
            None => coinage.cohorts.last()?.metal_kg(),
        };
        Some(kg * metal_h)
    }

    /// What a unit of money `p` pays for, in hours, under a common store in force where `hh`
    /// lives whose levy its people know may be paid in it: the grain it pays for, at the
    /// household's own cost of grain, less as it holds more than the levy could take of it (its
    /// share of the grain the household holds) (M7d slice CE3b).
    pub(crate) fn levy_floor(
        &self,
        ctx: &Ctx,
        hh: &Household,
        p: usize,
        held: f64,
        costs: &[Option<f64>],
    ) -> Option<f64> {
        let pi = self.polity_of(hh.settlement?)?;
        let grain = ctx.catalog.crops.get(ctx.params.farm.crop)?.good;
        let grain_h = costs.get(grain).copied().flatten()?;
        let grain_held = hh.stores.get(grain).copied().unwrap_or(0.0).max(0.0);
        // The store's own notes, where its law of notes issued has it take them (M10d slice EJ,
        // second part), or the levy's money.
        let notes = self.notes_dues_medium(ctx, pi).filter(|m| m.good == p);
        self.polities[pi]
            .laws
            .iter()
            .filter(|l| {
                l.status == crate::polity::LawStatus::InForce
                    && l.kind == crate::polity::PolicyKind::CommonStore
            })
            .filter(|l| l.levy_share > 0.0 && hh.members.iter().any(|&m| l.knows(m)))
            .filter_map(|l| {
                let m = notes.or(ctx.catalog.policies.get(usize::from(l.policy))?.medium)?;
                if m.good != p || m.per_kg <= 0.0 {
                    return None;
                }
                let per_kg = f64::from(m.per_kg);
                let usable = f64::from(l.levy_share) * grain_held * per_kg;
                let scale = if held > usable {
                    usable / held.max(1e-9)
                } else {
                    1.0
                };
                Some(grain_h / per_kg * scale)
            })
            .reduce(f64::max)
    }

    /// [`Population::pay_worth`] without what a levy taking the money adds: what it bought, as
    /// the midnight's table holds it (M10d slice EF, first part), at the share of its payments in
    /// it others took.
    pub(crate) fn pay_worth_raw(
        &self,
        ctx: &Ctx,
        hh: &Household,
        p: usize,
        own: Option<f64>,
        held: f64,
    ) -> Option<f64> {
        let Some(money) = ctx.catalog.goods.get(p).and_then(|g| g.money.as_ref()) else {
            return own;
        };
        let mp = &ctx.params.market;
        let (bought_h, paid, accepted) = self
            .money_belief(hh.id, p)
            .map_or((0.0, 0.0, 1.0), |b| (b.bought_h, b.paid, b.acceptance()));
        // Units spent a day: the faded payments over the memory's mean age.
        let per_day = paid * std::f64::consts::LN_2 / mp.memory_days.max(1e-6);
        let desired = mp.money_days * per_day;
        let scale = if held > desired {
            desired / held.max(1e-9)
        } else {
            1.0
        };
        let bought = (paid > 1e-9).then_some(bought_h * accepted * scale);
        let worth = match (own, bought) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        worth.map(|v| v - money.verify_h).filter(|&v| v > 0.0)
    }

    /// What a unit of good `p` is worth as a payment to household `household` holding `held` of
    /// it ([`Population::pay_worth`]): for tests and probes.
    #[doc(hidden)]
    pub fn pay_worth_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        p: usize,
        held: f64,
    ) -> Option<f64> {
        let hh = self.household(household)?;
        let costs = self.own_costs_of(ctx, hh);
        self.pay_worth(ctx, hh, p, costs.get(p).copied().flatten(), held, &costs)
    }

    /// `costs` with every good paid by weight as money valued as a payment by household `hh`
    /// holding `stores` ([`Population::pay_worth`]); other goods as they are.
    pub(crate) fn pay_costs(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        costs: Vec<Option<f64>>,
    ) -> Vec<Option<f64>> {
        let goods = &ctx.catalog.goods;
        if goods.iter().all(|g| g.money.is_none()) {
            return costs;
        }
        (0..costs.len())
            .map(|p| {
                if goods.get(p).is_some_and(|g| g.money.is_some()) {
                    let held = stores.get(p).copied().unwrap_or(0.0).max(0.0);
                    self.pay_worth(ctx, hh, p, costs[p], held, &costs)
                } else {
                    costs[p]
                }
            })
            .collect()
    }

    /// The recipe household `household` would make tool `t` by, and its own costs of every good
    /// (M7d slice CE): for tests and probes.
    #[doc(hidden)]
    pub fn tool_way_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        t: usize,
    ) -> (Option<String>, Vec<Option<f64>>) {
        let Some(hh) = self.household(household) else {
            return (None, Vec::new());
        };
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let costs = self.own_costs_of(ctx, hh);
        let own = || costs.clone();
        let weigh = super::ways::Ways::new(self, ctx, hh, &stores, &own);
        let way = make::way_to_tool(ctx.catalog, &make::Lookup::of(ctx.catalog), t, &weigh)
            .and_then(|r| ctx.catalog.recipes.get(r))
            .map(|r| r.id.clone());
        (way, costs)
    }

    /// How many of each good household `household` wants as a tool, by good, as its keep reckons
    /// them ([`Self::household_wants`]): for tests.
    #[doc(hidden)]
    pub fn tools_wanted_for_tests(&self, ctx: &Ctx, household: PermanentId) -> Vec<f64> {
        let Some(hh) = self.household(household) else {
            return Vec::new();
        };
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let knows = |t: usize| self.household_knows(&hh.members, t);
        let costs = || self.own_costs_of(ctx, hh);
        self.household_wants(ctx, hh, &stores, &knows, &costs)
    }

    /// What a household's goods cost it, hours of its own work per unit, at its best member's
    /// skills and from what it knows of the land.
    pub(crate) fn own_costs_of(&self, ctx: &Ctx, hh: &Household) -> Vec<Option<f64>> {
        super::counted::own_costs();
        self.own_costs_with(
            ctx.catalog,
            ctx.params,
            ctx.land_params,
            ctx.land,
            hh,
            ctx.now,
        )
    }

    /// [`Population::own_costs_of`], from the rules alone (for measures read outside a step).
    pub(crate) fn own_costs_with(
        &self,
        catalog: &Catalog,
        params: &PeopleParams,
        land_params: &LandParams,
        land: &civ_land::Land,
        hh: &Household,
        now: SimTime,
    ) -> Vec<Option<f64>> {
        let members: Vec<&Person> = hh.members.iter().filter_map(|m| self.person(*m)).collect();
        // A way that needs power is no way for a household with nothing to turn it (M10a slice DR;
        // B17): it cannot grind by a wheel it has no headrace for.
        let turned = std::cell::OnceCell::new();
        let turned = || *turned.get_or_init(|| super::drive::turned_by(catalog, params, land, hh));
        // Each recipe at the skill of the best of the members who know it (ADR-0008: knowing is
        // the gate, skill is how well), or of them all if it needs no technique.
        // The techniques any of them knows, read once from their lists: a recipe of one nobody
        // knows has no level, and nobody is asked of it (an exact cut, ADR-0028 §1: most
        // recipes' techniques are unknown to a household, and each was asked of every member).
        let mut anyone = vec![false; catalog.techniques.len()];
        for p in &members {
            for k in p.knows.iter().filter(|k| k.known) {
                if let Some(slot) = anyone.get_mut(usize::from(k.technique)) {
                    *slot = true;
                }
            }
        }
        let level = |r: &RecipeDef| -> Option<f64> {
            if r.kwh_per_unit > 0.0 && turned().is_none() {
                return None;
            }
            let skill = |p: &&Person| r.skill.map_or(0.0, |k| p.skill(k));
            match r.technique {
                None => Some(members.iter().map(skill).fold(0.0, f64::max)),
                Some(t) if !anyone.get(t).copied().unwrap_or(true) => {
                    debug_assert!(!members.iter().any(|p| p.knows(t)));
                    None
                }
                Some(t) => members
                    .iter()
                    .filter(|p| p.knows(t))
                    .map(skill)
                    .reduce(f64::max),
            }
        };
        let n = catalog.goods.len();
        let mut gathered = value::gathered_costs(&land_params.resources, &hh.known, n);
        // Picking it out of its heap or its polity's open tip is another way to a good (ADR-0044
        // §2), weighed as gathering is.
        for (slot, p) in gathered
            .iter_mut()
            .zip(self.picked_costs_of(catalog, params, hh, now))
        {
            if let Some(p) = p {
                *slot = Some(slot.map_or(p, |x| x.min(p)));
            }
        }
        // What it grows is carried in its store from the harvest, under its roof if it has one.
        let half_life = |g: usize| {
            catalog.goods.get(g).map_or(0.0, |d| {
                if hh.sheltered && d.sheltered_half_life_days > 0.0 {
                    d.sheltered_half_life_days
                } else {
                    d.half_life_days
                }
            })
        };
        let grown = value::grown_costs(
            params.farm.grown().filter_map(|ci| catalog.crops.get(ci)),
            n,
            params.farm.plan_yield_share,
            now.day_index(),
            &half_life,
        );
        let by = || turned().flatten();
        let pace = |r: &RecipeDef| {
            let level = level(r)?;
            Some((level, self.pace_at(catalog, hh.settlement, r, level)))
        };
        let mut costs = value::own_costs_turned(catalog, &pace, &by, &gathered, &grown);
        self.price_food_by_energy((catalog, params, land_params), hh, &mut costs);
        costs
    }

    /// What each good costs household `household` in hours of its own work now
    /// ([`Self::own_costs_of`]), for tests; nothing for a household that is not there.
    #[doc(hidden)]
    pub fn own_costs_for_tests(&self, ctx: &Ctx, household: PermanentId) -> Vec<Option<f64>> {
        self.household(household)
            .map_or_else(Vec::new, |hh| self.own_costs_of(ctx, hh))
    }

    /// The fuel household `household` wants before it can eat ([`Population::fire_wanted_kg`]),
    /// from its stores now: for tests. Nothing for a household that is not there.
    #[doc(hidden)]
    pub fn fire_wanted_kg_for_tests(&self, ctx: &Ctx, household: PermanentId) -> f64 {
        self.household(household).map_or(0.0, |hh| {
            let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
            self.fire_wanted_kg(ctx, hh, &stores)
        })
    }

    /// The good and units of the best purchase household `household` could make from its
    /// neighbours now (or from `only`), and the hours it saves, as [`Self::find_deal`] weighs it
    /// with every walk taken as none: for tests.
    #[doc(hidden)]
    pub fn neighbours_deal_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        only: Option<PermanentId>,
    ) -> Option<(usize, f64, f64)> {
        let hh = self.household(household)?;
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        self.find_deal(ctx, hh, &stores, Trip::at_the_door(MOST_LOADS), only, None)
            .map(|d| (d.good, d.units, d.saving_h))
    }

    /// What household `household` keeps of each good from its stores now ([`Self::holding_of`]),
    /// for tests; nothing for a household that is not there.
    pub fn keep_for_tests(&self, ctx: &Ctx, household: PermanentId) -> Vec<f64> {
        self.household(household).map_or_else(Vec::new, |hh| {
            let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
            self.holding_of(ctx, hh, &stores).keep
        })
    }

    /// The food household `household` is short of and the food it keeps, kilocalories, from its
    /// stores now ([`food_short`], as a buyer weighs food): for tests. Nothing for a household
    /// that is not there.
    #[doc(hidden)]
    pub fn food_short_for_tests(&self, ctx: &Ctx, household: PermanentId) -> (f64, f64) {
        self.household(household).map_or((0.0, 0.0), |hh| {
            let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
            let holding = self.holding_of(ctx, hh, &stores);
            food_short(&ctx.catalog.goods, &holding, &stores)
        })
    }

    /// What a household keeps of each good and how much more of each it wants, from its
    /// `stores`: food to see it to its next harvest and its margin (pooled by energy), the tools
    /// its members' work needs and a spare, what the tools it lacks are made of, its firewood,
    /// and what it builds with while it has no finished home or builds anything.
    pub(crate) fn holding_of(&self, ctx: &Ctx, hh: &Household, stores: &[f64]) -> Holding {
        self.holding_with(ctx, hh, stores, None)
    }

    /// [`Self::holding_with`] with what the decision asking knew, worked out at the first of its
    /// sale, purchase and paid work to ask and kept for the others (an exact cut, ADR-0028 §1):
    /// all three ask it of the decision's own stores, and nothing changes between them.
    pub(crate) fn holding_known<'k>(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        known: Known<'k>,
    ) -> &'k Holding {
        let kept = known
            .holding
            .get_or_init(|| self.holding_with(ctx, hh, stores, Some(known)));
        debug_assert!(kept.same_as(&self.holding_with(ctx, hh, stores, Some(known))));
        kept
    }

    /// [`Self::holding_of`], with what the decision asking already knew of the household.
    pub(crate) fn holding_with(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        known: Option<Known<'_>>,
    ) -> Holding {
        let (params, catalog) = (ctx.params, ctx.catalog);
        let goods = &catalog.goods;
        let n = goods.len();
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let mut keep = vec![0.0; n];
        let mut want = vec![0.0; n];
        let members = hh.members.len().max(1);
        let kcal_day = members as f64 * params.household.daily_kcal_per_person;
        let outlook = self.food_outlook_days(&Asking::of(ctx), hh);
        let food_keep = outlook * kcal_day * (1.0 + FOOD_KEEP_MARGIN);
        let food = stock_kcal(stores, goods);
        let want_food = if food < food_keep || food <= 0.0 {
            1.0
        } else {
            food_keep / food
        };
        let mut spare_kcal = (food - food_keep).max(0.0);
        let spare_years = spare_kcal / (DAYS_PER_YEAR as f64 * kcal_day).max(1e-9);
        for (g, d) in goods.iter().enumerate() {
            if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 && !d.kept_back() {
                want[g] = want_food;
                // The food it can spare comes out of what keeps longest.
                let keeps =
                    d.half_life_days <= 0.0 || d.half_life_days >= OFFER_FOOD_HALF_LIFE_DAYS;
                let spare = if keeps {
                    (spare_kcal / d.kcal_per_kg).min(held(g))
                } else {
                    0.0
                };
                spare_kcal -= spare * d.kcal_per_kg;
                keep[g] = held(g) - spare;
            }
        }
        // The techniques anyone in it knows, read once where its wants are still to be worked out,
        // which ask of every recipe's and most work's (an exact cut, ADR-0028 §1: each was asked of
        // every member); a decision that brings its wants leaves only a fuel's or two to ask.
        let known_techniques = known.is_none().then(|| self.techniques_known(&hh.members));
        let knows = |t: usize| {
            let asked = || self.household_knows(&hh.members, t);
            let Some(all) = &known_techniques else {
                return asked();
            };
            let k = all.binary_search(&(t as u16)).is_ok();
            debug_assert_eq!(k, asked());
            k
        };
        let costs_here = std::cell::OnceCell::new();
        let costs_once = known.map_or(&costs_here, |k| k.costs);
        let costs = || {
            costs_once
                .get_or_init(|| self.own_costs_of(ctx, hh))
                .clone()
        };
        let wants = match known {
            Some(k) => k.wants.to_vec(),
            None => self.household_wants(ctx, hh, stores, &knows, &costs),
        };
        let weigh = super::ways::Ways::new(self, ctx, hh, stores, &costs);
        let lookup_here = make::Lookup::of(catalog);
        let lookup = known.map_or(&lookup_here, |k| k.lookup);
        for (t, &w) in wants.iter().enumerate() {
            if w <= 0.0 {
                continue;
            }
            keep[t] = w + make::SPARE_TOOL;
            // The tools that serve for it are kept as it is (M7d slice CE).
            // Through the decision's lookup when it has one (an exact cut, ADR-0028 §1).
            let others = lookup.others(t);
            for &s in others {
                keep[s] = keep[t];
            }
            let held_all: f64 = std::iter::once(t)
                .chain(others.iter().copied())
                .map(held)
                .sum();
            let way = |t: usize| match known {
                Some(k) => k.way_to_tool(catalog, t, &weigh),
                None => make::way_to_tool(catalog, lookup, t, &weigh),
            };
            if make::tool_need(w, held_all) > 0.0
                && let Some(r) = way(t).and_then(|r| catalog.recipes.get(r))
            {
                for &(g, amount) in &r.inputs {
                    keep_made_of(
                        catalog,
                        lookup,
                        &held,
                        &weigh,
                        &mut keep,
                        (g, amount),
                        MATERIAL_DEPTH,
                    );
                }
            }
        }
        // Until its home is finished, and while it builds or mends anything else it can work
        // on, what it builds with stays for that.
        let housed = self.housed(ctx, hh);
        // A money is kept to its balance and the dues it expects to pay in it (M10d slice EF).
        for (g, d) in goods.iter().enumerate() {
            if d.money.is_some() {
                keep[g] += self.money_keep(ctx, hh, g, stores);
            }
        }
        let fuel_day = fuel_per_day(params, members, ctx.now.day_index());
        let works = self.works_fuel_keep(ctx, hh, &knows);
        for (g, d) in goods.iter().enumerate() {
            // The household's need is in kilograms of the first fuel; another by its heat. A fuel
            // its hearth would burn only by a technique none of them knows is not kept for it
            // (M10a slice DS).
            if d.purpose == GoodUse::Fuel && d.fuel.and_then(|f| f.technique).is_none_or(knows) {
                keep[g] = hearth_keep(params, goods, g, fuel_day, &knows);
            }
            // What it builds with stays while it is not housed; a money is not built with.
            if d.purpose == GoodUse::Material && !housed && d.money.is_none() {
                keep[g] = keep[g].max(held(g));
            }
            // And what its workshops burn (§8 18, eighth).
            keep[g] += works[g];
            if d.purpose != GoodUse::Food || d.kept_back() {
                want[g] = if keep[g] <= 0.0 {
                    0.0
                } else if held(g) < keep[g] {
                    1.0
                } else {
                    keep[g] / held(g)
                };
            }
        }
        // The brick or tile its building is made of and short of is kept toward it, and bought of a
        // neighbour who offers some (slice B27).
        if !housed {
            for (g, short) in self.short_for_building(ctx, hh, stores) {
                keep[g] = keep[g].max(held(g) + short);
                want[g] = 1.0;
            }
        }
        // And the timber of a cart worth making for its harvests, until it is begun (B23a).
        if let Some((g, kg)) = self.harvest_cart_timber(ctx, hh, stores, &costs) {
            keep[g] = keep[g].max(kg);
            if held(g) < kg {
                want[g] = 1.0;
            }
        }
        // Notes are wanted as the goods they are redeemed in (M10d slice EH, second part).
        if let Some(note) = goods
            .iter()
            .position(|d| d.money.as_ref().is_some_and(|m| m.note))
            && !self.notes.issues.is_empty()
        {
            want[note] = want[note].max(self.note_want(ctx, hh, &want));
        }
        Holding {
            held: (0..n).map(held).collect(),
            food,
            keep,
            want,
            works,
            spare_years,
            food_keep,
        }
    }

    /// Whether household `hh` is housed as what it keeps reckons it: its home finished and
    /// standing, and nothing else of its that it can work on being built or mended. Until then
    /// what it builds with stays for that ([`Self::holding_with`]).
    pub(crate) fn housed(&self, ctx: &Ctx, hh: &Household) -> bool {
        let catalog = ctx.catalog;
        let mine = || self.buildings_held(ctx.land, hh.id);
        let mending = |b: &civ_land::Building| {
            catalog
                .building_index(&b.spec.program)
                .is_some_and(|i| condition::repair_of(b, &catalog.buildings[i].upkeep).is_some())
        };
        mine().any(|b| b.finished() && b.standing() && catalog.is_dwelling(&b.spec.program))
            && mine()
                .all(|b| (b.finished() && !mending(b)) || !self.can_build(catalog, &hh.members, b))
    }

    /// What household `hh` keeps of each good for the fuel its open workshops' work burns
    /// (§8 18, eighth; research 08-16 §1.4, 07-12: a works' fuel is an input as its ore is),
    /// kilograms: for each of its lines, the most any recipe making it that its members know asks
    /// of each good with a heat (charcoal, coal, coke) for a session at its most, for the days of
    /// fuel a hearth keeps. Nothing for a household with no workshop.
    fn works_fuel_keep(
        &self,
        ctx: &Ctx,
        hh: &Household,
        knows: &dyn Fn(usize) -> bool,
    ) -> Vec<f64> {
        let (catalog, params) = (ctx.catalog, ctx.params);
        let goods = &catalog.goods;
        let mut out = vec![0.0f64; goods.len()];
        for f in self.open_firms().filter(|f| f.owner == hh.id) {
            for &line in &f.lines {
                for r in catalog.recipes.iter().filter(|r| {
                    r.outputs.iter().any(|&(o, _)| o == usize::from(line))
                        && r.technique.is_none_or(knows)
                }) {
                    // Only of what the recipe takes: a good it takes twice is summed whole at each.
                    for &(g, _) in r.inputs.iter().chain(&r.session_inputs) {
                        if goods[g].fuel.is_none() {
                            continue;
                        }
                        let mut kg = 0.0;
                        for &(_, amount) in r.inputs.iter().filter(|i| i.0 == g) {
                            kg += amount * r.max_units.max(1.0);
                        }
                        for &(_, amount) in r.session_inputs.iter().filter(|i| i.0 == g) {
                            kg += amount;
                        }
                        if kg > 0.0 {
                            let kept = kg * params.household.fuel_target_days;
                            out[g] = out[g].max(kept);
                        }
                    }
                }
            }
        }
        out
    }

    /// Each household whose day it is reviews what it offers and on what terms (ADR-0006 §4):
    /// it offers what it holds beyond what it keeps, at its own cost and margin moved toward
    /// what the market shows, in each good it wants or its settlement's money; and the tools it
    /// needs and finds nobody offering are recorded as demand. Its workshops are reviewed the
    /// same day.
    pub(super) fn review_offers(&mut self, ctx: &Ctx, day: i64) {
        let mp = &ctx.params.market;
        let review_days = i64::from(mp.review_days.max(1));
        let mut ids: Vec<PermanentId> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| {
                x.settlement.is_some()
                    && !x.members.is_empty()
                    && (x.id.get() as i64 + day).rem_euclid(review_days) == 0
            })
            .map(|x| x.id)
            .collect();
        ids.sort_unstable();
        for id in ids {
            self.review_household_offers(ctx, id);
        }
        // Workshops are reviewed on their owners' day.
        let firms: Vec<PermanentId> = self
            .open_firms()
            .filter(|f| (f.owner.get() as i64 + day).rem_euclid(review_days) == 0)
            .map(|f| f.id)
            .collect();
        for id in firms {
            self.review_firm(ctx, id);
        }
    }

    /// Household `id` reviews what it offers and on what terms, and records the tools and salvage
    /// it wants and finds nobody offering ([`Self::review_offers`]).
    fn review_household_offers(&mut self, ctx: &Ctx, id: PermanentId) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let mp = &params.market;
        let review_days = i64::from(mp.review_days.max(1));
        let day = now.day_index();
        let Some(hh) = self.household(id) else {
            return;
        };
        let Some(settlement) = hh.settlement else {
            return;
        };
        let stores = stores_now(hh, now, params, goods);
        let own = self.own_costs_of(ctx, hh);
        // A money paid by weight is worth what it buys (M7d slice CD).
        let costs = self.pay_costs(ctx, hh, &stores, own);
        let holding = self.holding_of(ctx, hh, &stores);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        // What it can spare.
        let mut offered: Vec<(usize, f64)> = Vec::new();
        for (g, d) in goods.iter().enumerate() {
            let spare = held(g) - holding.keep.get(g).copied().unwrap_or(0.0);
            let least = if d.tool.is_some() {
                MIN_OFFER_TOOL
            } else {
                MIN_OFFER_KG
            };
            // A note is paid, never offered as a ware (M10d slice EH).
            let note = d.money.as_ref().is_some_and(|m| m.note);
            if can_offer(d) && spare >= least && !note {
                offered.push((g, spare));
            }
        }
        let old = hh.offers.clone();
        // Asks may anchor on what replacing a good from another settlement would cost
        // (M5b slice AQ, ADR-0019 §5).
        let anchors: Option<Vec<Option<f64>>> = (!self.reports.of(id).is_empty()).then(|| {
            costs
                .iter()
                .enumerate()
                .map(|(g, &own)| {
                    if !offered.iter().any(|&(o, _)| o == g) {
                        return own;
                    }
                    match (own, self.replacement_cost(ctx, hh, g, own, &costs)) {
                        (Some(own), Some(r)) => Some(own.min(r)),
                        (own, r) => own.or(r),
                    }
                })
                .collect()
        });
        let mut weighed = TermsWeighed::default();
        let rows = self.post_terms(
            ctx,
            (id, settlement),
            &costs,
            anchors.as_deref().unwrap_or(&costs),
            &holding,
            &offered,
            &old,
            &mut weighed,
        );
        // The tools it needs and nobody in its settlement offers: demand on record, as much
        // as it needs, weighted so that a want recorded at every review adds up, as the
        // market forgets, to the want itself (a level, not a count of reviews).
        let offered_here: Vec<usize> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.settlement == Some(settlement) && x.id != id)
            .flat_map(|x| x.offers.iter().map(|o| usize::from(o.good)))
            .chain(
                self.open_firms()
                    .filter(|f| f.settlement == Some(settlement) && f.owner != id)
                    .flat_map(|f| f.offers.iter().map(|o| usize::from(o.good))),
            )
            .collect();
        let mut wanted: Vec<(usize, f64, f64)> = Vec::new();
        for (t, d) in goods.iter().enumerate() {
            // Demand is for the work: recorded for a tool, not for those that serve for it,
            // and not while any of them is offered (M7d slice CE).
            if d.tool.as_ref().is_none_or(|x| x.serves.is_some())
                || make::serving(goods, t).any(|g| offered_here.contains(&g))
            {
                continue;
            }
            let wants = (holding.keep.get(t).copied().unwrap_or(0.0) - make::SPARE_TOOL).max(0.0);
            let need = make::tool_need(wants, make::serving(goods, t).map(held).sum());
            // One that meets a want is asked for at its worth by those who cannot make it too
            // (slice B05).
            let own = costs.get(t).copied().flatten();
            if need > 0.0
                && let Some(c) = self.most_for(ctx, hh, &stores, t, own)
            {
                wanted.push((t, need, c));
            }
        }
        // And the salvage it would take toward what it lacks that nobody of its settlement
        // offers (ADR-0044 §2 as amended 2026-12-17): wanted as tools are.
        wanted.extend(self.salvage_wanted(ctx, hh, &stores, &costs, &holding, &offered_here));
        // A money it holds beyond what it keeps is taken or refused at the doors of those
        // selling what it wants (M10d slice EF, first part).
        let (spare_money, money_wanted) = Self::money_offered(goods, &stores, &holding);
        // What it might fetch from elsewhere to sell at home (M5b slice AQ, ADR-0019 §6): on
        // foot only to a door its people can walk to today (§9, "An errand to sell is planned
        // only to a door a walk reaches"). The best is tested by the route test giving up
        // screens its plans by; one no walk can be known to reach is left out, counted and,
        // with no route, wanted across the water, and the errand planned again without it,
        // until the best goes to a door a walk reaches, or by boat, cart or ride, or none is
        // left.
        let mut unwalked: Vec<u32> = Vec::new();
        let (errand, wish) = loop {
            let Some(hh) = self.household(id) else {
                break (None, Vec::new());
            };
            let planned = self.plan_errand(ctx, hh, &stores, &costs, &holding, &offered, &unwalked);
            let Some(e) = planned
                .0
                .filter(|e| e.by_boat.is_none() && e.by_cart.is_none() && e.by_ride.is_none())
            else {
                break planned;
            };
            let Some(at) = self.seller_home(e.seller, e.firm, e.market) else {
                break planned;
            };
            match self.walk_today(ctx, id, at) {
                Ok(()) => break planned,
                Err(why) => {
                    unwalked.push(cell_of(ctx.map, at) as u32);
                    match why {
                        super::moving::NoWalk::Route => {
                            self.errands_unwalked.no_route += 1;
                            // Wanted across the water, if a river cuts the way (the ferry
                            // brief, stage 1).
                            self.want_errand(ctx, id, &e);
                        }
                        super::moving::NoWalk::Unknown => self.errands_unwalked.unknown += 1,
                    }
                }
            }
        };
        // A boat or cart it could make that would save it more over its life than making
        // it takes (M8b slice CO, third part; slice CP, third part): an errand a review, the
        // hours it would keep beyond the walk's on the best of them.
        for w in wish {
            let saves_h_year = w.gain_h * DAYS_PER_YEAR as f64 / review_days as f64;
            if ctx
                .catalog
                .vehicles
                .get(w.vehicle)
                .is_some_and(|v| saves_h_year * v.life_years > v.labour_h)
            {
                self.boat_wishes
                    .push((id, w.vehicle, w.at, saves_h_year as f32));
            }
        }
        // A privilege that binds it, kept, withdraws the offers it covers, and one who keeps
        // a staple fetches no such goods to sell (M7c slice BX).
        let (rows, staples) = self.keep_privileges(ctx, id, rows);
        let errand = errand.filter(|e| {
            goods
                .get(usize::from(e.good))
                .is_none_or(|d| !staples.contains(&d.purpose))
        });
        // Where it could ask by wire what is offered there first, and it is worth the fee
        // (M11c).
        let ask = errand.and_then(|e| {
            self.household(id)
                .and_then(|x| self.telegraph_ask(ctx, x, &e, &stores, &costs))
        });
        self.terms_weighed.add(&weighed);
        if let Some(x) = self.household_mut_by_id(id) {
            x.offers = rows;
        }
        if let Some(&h) = self.hh_index.get(&id) {
            self.offers_changed(h);
        }
        self.watch_posted(id, now);
        self.money_refusals(ctx, id, settlement, &spare_money, &money_wanted);
        if let Some(t) = ask {
            self.reports.telegrams.insert(id, t);
        }
        match errand {
            Some(e) => {
                self.reports.errands.insert(id, e);
            }
            None => {
                self.reports.errands.remove(&id);
            }
        }
        let weight = 1.0 - 0.5f64.powf(review_days as f64 / mp.memory_days.max(1e-6));
        let m = self.market_mut(settlement, goods.len(), day, mp.memory_days);
        for (t, need, worth_h) in wanted {
            m.record_unmet(t, need * weight, worth_h * need * weight);
        }
    }

    /// Household `household` reviews its offers now, as on its day of the week, and records what
    /// it wants and finds nobody offering: for tests.
    #[doc(hidden)]
    pub fn review_offers_for_tests(&mut self, ctx: &Ctx, household: PermanentId) {
        self.review_household_offers(ctx, household);
    }

    /// The salvage household `hh`, holding `stores`, would buy and nobody of its settlement
    /// offers (`offered_here`), as (good, kilograms, hours a kilogram is worth to it): demand on
    /// record, as a tool's is (salvage picked to sell; ADR-0044 §2 as amended 2026-12-17; brief
    /// `salvage-trades.md` §3 (a)). What it keeps beyond what it holds, worth its own cost of
    /// it where it may pick it itself; and, for a material it is short of (what it keeps of it
    /// beyond what it holds) that a way it can work would make of salvage it may not get, what
    /// that way would take, worth the hours a kilogram saves it against the way it makes the
    /// material by now, as [`way_to_material`] reckons a way: the price at which the two cost
    /// it alike. Nothing where that saves it nothing, or where it has no other way to the
    /// material to weigh it against. No price, recovery rate or salvage share is authored.
    pub(super) fn salvage_wanted(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        costs: &[Option<f64>],
        holding: &Holding,
        offered_here: &[usize],
    ) -> Vec<(usize, f64, f64)> {
        let catalog = ctx.catalog;
        let goods = &catalog.goods;
        let salvage = make::salvage_goods(goods);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let short = |g: usize| holding.keep.get(g).copied().unwrap_or(0.0) - held(g);
        let open =
            |g: usize| salvage.get(g).copied().unwrap_or(false) && !offered_here.contains(&g);
        let mut out = Vec::new();
        for g in (0..goods.len()).filter(|&g| open(g)) {
            if short(g) > 1e-9
                && let Some(c) = costs.get(g).copied().flatten()
            {
                out.push((g, short(g), c));
            }
        }
        // The ways that take salvage, of a technique someone of it knows: few, so the rest is
        // asked only of a household that could work one.
        let knows = |t: usize| self.household_knows(&hh.members, t);
        let ways: Vec<&RecipeDef> = catalog
            .recipes
            .iter()
            .filter(|r| {
                r.inputs.iter().any(|&(i, _)| open(i) && short(i) <= 1e-9)
                    && r.technique.is_none_or(knows)
            })
            .collect();
        if ways.is_empty() {
            return out;
        }
        let all_costs = || costs.to_vec();
        let weigh = super::ways::Ways::new(self, ctx, hh, stores, &all_costs);
        let lookup = make::Lookup::of(catalog);
        let had = |_: usize| true;
        for r in ways {
            let Some(&(m, per)) = r
                .outputs
                .iter()
                .find(|&&(o, a)| a > 0.0 && !salvage[o] && short(o) > 1e-9)
            else {
                continue;
            };
            if !self.can_work_way_with(ctx, hh, stores, r, &had) {
                continue;
            }
            let amount = short(m);
            let Some((first, _)) = way_to_material(catalog, &lookup, (m, amount), &weigh) else {
                continue;
            };
            let first_h = make::Weigh::hours(&weigh, first, m, amount);
            let first = &catalog.recipes[first];
            if std::ptr::eq(first, r) {
                continue;
            }
            // The salvage good it would have to get from someone (the first it does not keep: a
            // trace of it on its own heap, too little to work the way by, does not price it), and
            // its own hours of the way beside it.
            let wanted = r
                .inputs
                .iter()
                .copied()
                .find(|&(i, _)| open(i) && short(i) <= 1e-9);
            let Some((g, a)) = wanted.filter(|&(_, a)| a > 0.0) else {
                continue;
            };
            let (Some(first_h), Some(rest)) = (first_h, weigh.hours_beside(r, m, amount, g)) else {
                continue;
            };
            let worth = (first_h - rest) * per / a;
            if worth.is_finite() && worth > 0.0 {
                out.push((g, short(m) / per * a, worth));
            }
        }
        out
    }

    /// The terms a seller posts for what it offers (`offered`: (good, units)), at its own
    /// `costs` and margin moved toward what the market shows (its asks in `old`), in the goods
    /// it wants (`holding`) or its settlement's money: those it is shortest of first, then what
    /// its neighbours already pay in, what keeps longest and what is worth most for its weight
    /// (research 08-06 §1.3: acceptance follows familiarity, durability and portability). What it
    /// left out for its weight is counted in `weighed`, a reading.
    ///
    /// A price is the amount that is worth the ask to it, for the least lot: each unit of a payment
    /// is worth less than the one before once it has what it keeps ([`Taken`]); and it asks for no
    /// more of a good than it would still take.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn post_terms(
        &self,
        ctx: &Ctx,
        (seller, settlement): (PermanentId, PermanentId),
        costs: &[Option<f64>],
        anchors: &[Option<f64>],
        holding: &Holding,
        offered: &[(usize, f64)],
        old: &[Offer],
        weighed: &mut TermsWeighed,
    ) -> Vec<Offer> {
        let (params, goods) = (ctx.params, &ctx.catalog.goods);
        let mp = &params.market;
        let accepts = self.what_it_takes(ctx, (seller, settlement), costs, holding);
        let whole = |g: usize| goods[g].tool.is_some();
        let carry = params.household.carry_kg;
        let (unmet, sold): (Vec<f64>, Vec<f64>) = match self.market(settlement) {
            Some(m) => (m.unmet.clone(), m.sold.clone()),
            None => (Vec::new(), Vec::new()),
        };
        let mut rows = Vec::new();
        for &(g, units) in offered {
            // Food is asked for less the more of it the seller can spare (ADR-0006 §4's stock
            // term), so asks answer the harvest.
            let stock = if goods[g].purpose == GoodUse::Food {
                holding.spare_years
            } else {
                0.0
            };
            let anchor = anchors
                .get(g)
                .copied()
                .flatten()
                .map(|c| stock_anchor(c * (1.0 + mp.margin), stock, mp.stock_response));
            let prev = old
                .iter()
                .find(|o| usize::from(o.good) == g)
                .map(|o| f64::from(o.ask_h));
            let ask = match (prev, anchor) {
                (Some(prev), Some(anchor)) => reviewed_ask(
                    prev,
                    anchor,
                    unmet.get(g).copied().unwrap_or(0.0) > 0.5,
                    sold.get(g).copied().unwrap_or(0.0) < 0.1,
                    mp.max_change,
                ),
                (None, Some(anchor)) => anchor,
                (Some(prev), None) => prev,
                (None, None) => continue,
            };
            // Terms in the goods it takes. What the least lot costs is as much as one person could
            // carry; but a material is sold for one load of the payment whatever that buys of it,
            // as its buyers have it, and what does not divide (a tool, a garment) is paid for in as
            // many loads as a trip is counted for, each walked for. Their price only says which
            // terms come first (research 08-06 §1.3: carrying is deducted from what a payment is
            // worth).
            let by_the_load =
                goods[g].purpose == GoodUse::Material && goods[g].fuel.is_none() && !whole(g);
            let unit = if whole(g) { 1.0 } else { MIN_OFFER_KG };
            let mut one_go = Vec::new();
            let mut heavy = Vec::new();
            let mut too_heavy = Vec::new();
            for taken in &accepts {
                let p = taken.good;
                if p == g {
                    continue;
                }
                // With every place taken, only the terms the places leave out are still counted.
                let full = one_go.len() == MAX_PAYMENTS;
                let kg = self.unit_kg(ctx, p, None);
                // What the least lot costs: what is worth as much to the seller, each unit of it
                // in its turn; of a material, no more than one load of it, for what that buys.
                let mut price = taken.price(ask, unit);
                let mut paid = price * unit;
                if by_the_load && paid * kg > carry {
                    paid = carry / kg;
                    price = taken.price_paid(ask, paid);
                }
                // Nobody asks for more of a good than they would still take.
                if !taken.still_wanted_with(paid, mp.accept_want) {
                    continue;
                }
                // A tool is paid whole or worn, not in splinters: at least half a tool.
                if goods[p].tool.is_some() && price * unit < MIN_OFFER_TOOL {
                    continue;
                }
                let row = Offer {
                    good: g as u16,
                    payment: p as u16,
                    price: price as f32,
                    units: units as f32,
                    ask_h: ask as f32,
                };
                let weight = price * unit * kg;
                if weight <= carry {
                    if !full {
                        one_go.push(row);
                    }
                } else if by_the_load || (whole(g) && loads_of(weight, carry) <= MOST_LOADS) {
                    heavy.push((loads_of(weight, carry), row));
                } else if !full {
                    too_heavy.push(p);
                }
            }
            let light = one_go.len();
            let mut no_place: Vec<usize> = heavy
                .iter()
                .map(|(_, row)| usize::from(row.payment))
                .collect();
            let posted = in_their_places(one_go, heavy, MAX_PAYMENTS);
            no_place.retain(|&p| posted.iter().all(|row| usize::from(row.payment) != p));
            let counted = (posted.len(), posted.len() - light);
            weighed.note(g, counted, &too_heavy, &no_place);
            rows.extend(posted);
        }
        rows
    }

    /// What `taker`, a seller of `settlement`, takes in payment, and what it is worth to it, the one
    /// it would have first of all first ([`Self::post_terms`]).
    ///
    /// A payment is worth what it is wanted for, so less the more of it there is; but for what is
    /// taken to be passed on, which is a money alone: its settlement's, coin and notes, and a metal
    /// marked as money once it has bought its taker something ([`Self::pay_worth`] says what a unit
    /// is worth then, and how that falls past the balance its taker spends from).
    pub(super) fn what_it_takes(
        &self,
        ctx: &Ctx,
        (taker, settlement): (PermanentId, PermanentId),
        costs: &[Option<f64>],
        holding: &Holding,
    ) -> Vec<Taken> {
        let goods = &ctx.catalog.goods;
        let mp = &ctx.params.market;
        let money = self.money_of(Some(settlement), mp);
        let want_of = |p: usize| wanted_as_pay(holding, money, p);
        let passed_on = |p: usize| {
            money == Some(p)
                || goods[p].money.as_ref().is_some_and(|m| {
                    m.coin || m.note || self.money_belief(taker, p).is_some_and(|b| b.paid > 1e-9)
                })
        };
        // What it holds of a good and what it keeps, as its want reckons them: food by the energy of
        // all of it.
        let stock = |p: usize| {
            let d = &goods[p];
            if passed_on(p) {
                (holding.held[p], f64::INFINITY)
            } else if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 {
                (
                    holding.food / d.kcal_per_kg,
                    holding.food_keep / d.kcal_per_kg,
                )
            } else {
                (holding.held[p], holding.keep[p])
            }
        };
        // What it takes in payment: what it wants, or its settlement's money, each valued at
        // its own cost.
        let mut accepts: Vec<Taken> = goods
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.kept_back() && !d.tool.as_ref().is_some_and(|t| t.fixed))
            .filter_map(|(p, _)| {
                let want = want_of(p);
                let cost = costs.get(p).copied().flatten()?;
                (want >= mp.accept_want && cost > 0.0)
                    .then(|| Taken::new(p, (cost, want), stock(p)))
            })
            .collect();
        let accepted: Vec<f64> = self
            .market(settlement)
            .map(|m| m.acceptance())
            .unwrap_or_default();
        let keeps = |p: usize| match goods[p].half_life_days {
            h if h > 0.0 => h,
            _ => f64::INFINITY,
        };
        // A money wanted comes before other goods wanted as much: one who must pay in it, or
        // spends in it, seeks it (M10d slice EF, second part; ADR-0035 §8).
        let money_good = |p: usize| goods[p].money.is_some();
        accepts.sort_by(|x, y| {
            let (a, b) = ((x.good, x.value_h), (y.good, y.value_h));
            want_of(b.0)
                .total_cmp(&want_of(a.0))
                .then(money_good(b.0).cmp(&money_good(a.0)))
                .then(
                    accepted
                        .get(b.0)
                        .copied()
                        .unwrap_or(0.0)
                        .total_cmp(&accepted.get(a.0).copied().unwrap_or(0.0)),
                )
                .then(keeps(b.0).total_cmp(&keeps(a.0)))
                .then(b.1.total_cmp(&a.1))
                .then(a.0.cmp(&b.0))
        });
        accepts
    }

    /// Marks household `h`'s offers changed, or the household come or gone: it is listed again
    /// in the index of offers before its next read ([`OfferIndex`]).
    pub(super) fn offers_changed(&mut self, h: Handle<Household>) {
        let index = self
            .offer_index
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if index.built {
            index.dirty.push(h);
        }
    }

    /// Forgets the index of offers: it is made again from the households at its next read.
    pub(super) fn forget_offers(&mut self) {
        *self
            .offer_index
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = OfferIndex::default();
    }

    /// The index of offers, brought up to date ([`OfferIndex`]).
    fn offer_index_now(&self) -> std::sync::MutexGuard<'_, OfferIndex> {
        let mut index = self.offer_index.lock().unwrap_or_else(|poisoned| {
            // One left half brought up to date is made again.
            let mut index = poisoned.into_inner();
            index.built = false;
            index
        });
        if !index.built {
            *index = OfferIndex::default();
            for (&s, set) in &self.settled {
                for &h in set {
                    if let Some(x) = self.households.get(h) {
                        index.list(h, s, x);
                    }
                }
            }
            index.built = true;
        } else if !index.dirty.is_empty() {
            let dirty = std::mem::take(&mut index.dirty);
            for h in dirty {
                index.unlist(h);
                if let Some(x) = self.households.get(h)
                    && let Some(s) = x.settlement
                    && self.settled.get(&s).is_some_and(|set| set.contains(&h))
                {
                    index.list(h, s, x);
                }
            }
        }
        index
    }

    /// Panics unless the index of offers lists, for settlement `s`, exactly the goods each
    /// household of its index offers.
    #[cfg(debug_assertions)]
    fn check_offers(&self, index: &OfferIndex, s: PermanentId) {
        let mut fresh: BTreeMap<u16, BTreeSet<Handle<Household>>> = BTreeMap::new();
        for &h in self.settled.get(&s).into_iter().flatten() {
            if let Some(x) = self.households.get(h) {
                for o in &x.offers {
                    fresh.entry(o.good).or_default().insert(h);
                }
            }
        }
        let none = BTreeMap::new();
        assert_eq!(
            index.by_good.get(&s).unwrap_or(&none),
            &fresh,
            "a household's offers changed without the index of offers knowing"
        );
    }

    /// The least a neighbour of household `hh` asks for a unit of good `g`, hours of the seller's
    /// work, from the index of offers. A workshop's own offers are not looked through: what it
    /// sells has a price here once any is sold.
    pub(super) fn least_ask(&self, hh: &Household, g: usize) -> Option<f64> {
        let (settlement, good) = (hh.settlement?, u16::try_from(g).ok()?);
        let index = self.offer_index_now();
        let sellers = index.by_good.get(&settlement)?.get(&good)?;
        sellers
            .iter()
            .filter_map(|&h| self.households.get(h))
            .filter(|x| x.id != hh.id)
            .flat_map(|x| &x.offers)
            .filter(|o| o.good == good)
            .map(|o| f64::from(o.ask_h))
            .min_by(f64::total_cmp)
    }

    /// The best purchase household `hh` can make with its `stores` as they stand: the offer in
    /// its settlement that saves it the most hours of its own work over getting the good itself,
    /// the walk there and back with every load of the payment (`trip`) included, for a tool it
    /// needs or food it is short of. `only` limits the search to one seller (a buyer at the
    /// seller's door), in whichever settlement it lives (M5b slice AP: a buyer from elsewhere
    /// who came by a report).
    pub(crate) fn find_deal(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        trip: Trip<'_>,
        only: Option<PermanentId>,
        known: Option<Known<'_>>,
    ) -> Option<Deal> {
        let settlement = hh.settlement?;
        let here = move |s: Option<PermanentId>| only.is_some() || s == Some(settlement);
        // The workshops among them (at their owners' homes), not its own.
        let firms = self
            .open_firms()
            .filter(move |f| {
                f.owner != hh.id
                    && here(f.settlement)
                    && !f.offers.is_empty()
                    && only.is_none_or(|s| s == f.id)
            })
            .filter_map(|f| {
                let at = self.household(f.owner)?.home;
                Some(Seller {
                    id: f.id,
                    at,
                    offers: std::borrow::Cow::Borrowed(f.offers.as_slice()),
                    firm: true,
                    walk_min: None,
                    weight: 1.0,
                })
            });
        // The one seller's at its door.
        if only.is_some() {
            let one = only.and_then(|s| self.household(s));
            // Walked as the offers are weighed, not gathered into a list first (an exact cut,
            // ADR-0028 §1: the list's growing was a sixth of the purchase's time).
            let sellers = one
                .into_iter()
                .filter(|x| x.id != hh.id && !x.offers.is_empty())
                .map(household_seller)
                .chain(firms);
            return self.best_deal(ctx, hh, stores, sellers, trip, known);
        }
        // Else its neighbours' offers, not its own, in the order of the settlement's index: only
        // those of a neighbour offering a good it may want, from the index of offers (an exact
        // cut, ADR-0028 §1: a buyer walked every offer of the settlement, most of them of goods
        // it could take no offer of); the rest offer nothing it would weigh.
        let mut firms = firms.peekable();
        let anyone = {
            let index = self.offer_index_now();
            #[cfg(debug_assertions)]
            self.check_offers(&index, settlement);
            index.by_good.get(&settlement).is_some_and(|by_good| {
                by_good.values().any(|set| {
                    set.iter()
                        .any(|&h| self.households.get(h).is_some_and(|x| x.id != hh.id))
                })
            })
        };
        if !anyone && firms.peek().is_none() {
            return None;
        }
        let sellers = |open: &mut dyn FnMut(usize) -> bool| {
            let mut picked: Vec<Handle<Household>> = Vec::new();
            {
                let index = self.offer_index_now();
                for (&g, set) in index.by_good.get(&settlement).into_iter().flatten() {
                    if open(usize::from(g)) {
                        picked.extend(set.iter().copied());
                    }
                }
            }
            picked.sort_unstable();
            picked.dedup();
            // Every neighbour passed over offers only goods closed to it (each offer of which
            // the purchase would pass over at once).
            #[cfg(debug_assertions)]
            for (h, x) in self
                .settled
                .get(&settlement)
                .into_iter()
                .flatten()
                .filter_map(|&h| Some((h, self.households.get(h)?)))
            {
                if picked.binary_search(&h).is_err() {
                    assert!(
                        x.offers.iter().all(|o| !open(usize::from(o.good))),
                        "a neighbour offering a good open to a buyer was passed over"
                    );
                }
            }
            picked
                .into_iter()
                .filter_map(|h| self.households.get(h))
                .filter(|x| x.id != hh.id && !x.offers.is_empty())
                .map(household_seller)
                .chain(firms)
        };
        self.best_deal_among(ctx, hh, stores, sellers, trip, known)
    }

    /// The best of `sellers`' offers for household `hh` with its `stores`, as
    /// [`Population::find_deal`] weighs them: what a buyer saves, believed by each seller's
    /// weight, less the walk there and back.
    fn best_deal<'s>(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        sellers: impl IntoIterator<Item = Seller<'s>>,
        trip: Trip<'_>,
        known: Option<Known<'_>>,
    ) -> Option<Deal> {
        let mut sellers = sellers.into_iter().peekable();
        sellers.peek()?;
        self.best_deal_among(ctx, hh, stores, |_| sellers, trip, known)
    }

    /// The best offer for household `hh` with its `stores` of the sellers `sellers` gives, as
    /// [`Population::best_deal`] weighs them, when there is at least one seller: `sellers` is
    /// told which goods are open to the buyer (an offer of any other it passes over at once), so
    /// it may leave out a seller offering none of them.
    fn best_deal_among<'s, I: Iterator<Item = Seller<'s>>>(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        sellers: impl FnOnce(&mut dyn FnMut(usize) -> bool) -> I,
        trip: Trip<'_>,
        known: Option<Known<'_>>,
    ) -> Option<Deal> {
        let (params, goods) = (ctx.params, &ctx.catalog.goods);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        // Its own costs, worked out only once an offer is worth pricing (most are not).
        let own_costs_here = std::cell::OnceCell::new();
        let own_costs = known.map_or(&own_costs_here, |k| k.costs);
        let costs = || own_costs.get_or_init(|| self.own_costs_of(ctx, hh));
        let holding_here;
        let holding: &Holding = match known {
            Some(k) => self.holding_known(ctx, hh, stores, k),
            None => {
                holding_here = self.holding_with(ctx, hh, stores, None);
                &holding_here
            }
        };
        // Food it is short of: what it keeps less what it has, by energy.
        let (short_kcal, food_keep) = food_short(goods, holding, stores);
        let lean = if food_keep > 0.0 {
            short_kcal / food_keep
        } else {
            0.0
        };
        // Fuel it is short of for its hearth's days, in kilograms of the first fuel by heat (§8 17,
        // fifth): what it keeps less what it holds of every fuel.
        let fuel_short = (params.household.fuel_target_days
            * fuel_per_day(params, hh.members.len().max(1), ctx.now.day_index())
            - crate::person::fuel_kg(stores, goods))
        .max(0.0);
        let knows = |t: usize| self.household_knows(&hh.members, t);
        // A worked good: one a recipe makes and no land gives (§8 19, tenth).
        let worked = |g: usize| {
            let made = match known {
                Some(k) => k.lookup.first_maker(g).is_some(),
                None => ctx
                    .catalog
                    .recipes
                    .iter()
                    .any(|r| r.outputs.iter().any(|&(o, _)| o == g)),
            };
            made && !ctx.land_params.resources.iter().any(|r| r.good == g)
        };
        // Whether its food waits on a fire (it holds no fuel and nothing it eats as it is, but
        // food a fire makes a meal of), asked only of a fuel offer (§8 18, sixth).
        let waits_on_fire = std::cell::OnceCell::new();
        let waits = || *waits_on_fire.get_or_init(|| self.fire_wanted_kg(ctx, hh, stores) > 0.0);
        // Which goods are salvage, worked out once at the first offer that asks rather than over
        // the catalogue at every offer (an exact cut, ADR-0028 §1).
        let salvage_here = std::cell::OnceCell::new();
        let salvage = |g: usize| {
            let s = salvage_here.get_or_init(|| make::salvage_goods(goods))[g];
            debug_assert_eq!(s, make::is_salvage(goods, g));
            s
        };
        // How much of each tool it needs, reckoned at its first offer: many sellers offer the same.
        let mut tool_needs: Vec<Option<f64>> = vec![None; goods.len()];
        let reckon_need = |g: usize| {
            let wanted = (holding.keep[g] - make::SPARE_TOOL).max(0.0);
            let served = make::served(goods, g);
            let all = match known {
                Some(k) => k.lookup.serving(served).map(held).sum(),
                None => make::serving(goods, served).map(held).sum(),
            };
            make::tool_need(wanted, all)
        };
        // Whether no offer of each good can be worth weighing, by what the household holds, keeps
        // and is short of alone, the same at every seller: reckoned at the good's first offer, and
        // every offer of a good closed passed over at once (an exact cut, ADR-0028 §1: each of a
        // settlement's offers went through these tests). Each is the first test of its kind
        // below; under debug assertions a closed good's offers go the slow way, and none may pass.
        let mut shut: Vec<Option<bool>> = vec![None; goods.len()];
        // Whether good `g` is shut, reckoned at its first ask and kept in `shut`: a good not in
        // the catalogue is, as every offer of it is passed over.
        let shut_of =
            |g: usize, shut: &mut [Option<bool>], tool_needs: &mut [Option<f64>]| -> bool {
                let Some(d) = goods.get(g) else {
                    return true;
                };
                if let Some(x) = shut[g] {
                    return x;
                }
                let short_of =
                    |g: usize| (holding.keep.get(g).copied().unwrap_or(0.0) - held(g)).max(0.0);
                let x = if d.tool.is_some() {
                    *tool_needs[g].get_or_insert_with(|| reckon_need(g)) <= 0.0
                } else if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 {
                    short_kcal <= 0.0
                } else if salvage(g) {
                    short_of(g) <= 1e-6
                } else if d.purpose == GoodUse::Material
                    && d.fuel.is_none()
                    && worked(g)
                    && held(g) < holding.keep.get(g).copied().unwrap_or(0.0)
                {
                    false
                } else if (d.purpose == GoodUse::Fuel
                    && d.fuel.and_then(|f| f.technique).is_none_or(knows))
                    || holding.works.get(g).is_some_and(|&w| w > 0.0)
                {
                    let works_short = short_of(g).min(holding.works.get(g).copied().unwrap_or(0.0));
                    let hearth = d.purpose == GoodUse::Fuel
                        && d.fuel.and_then(|f| f.technique).is_none_or(knows);
                    (fuel_short <= 0.0 || !hearth) && works_short <= 0.0
                } else {
                    true
                };
                shut[g] = Some(x);
                x
            };
        let sellers = sellers(&mut |g| !shut_of(g, &mut shut, &mut tool_needs));
        let mut best: Option<Deal> = None;
        for s in sellers {
            let (seller, at, firm) = (s.id, s.at, s.firm);
            // The walk to the seller, asked only once one of its offers is worth it (most are not).
            let walk_once = std::cell::OnceCell::new();
            for o in s.offers.iter() {
                let (g, p) = (usize::from(o.good), usize::from(o.payment));
                // A good already shut is passed over before its definition is read.
                if !cfg!(debug_assertions) && shut.get(g).copied().flatten() == Some(true) {
                    continue;
                }
                let Some(d) = goods.get(g) else {
                    continue;
                };
                let closed = shut_of(g, &mut shut, &mut tool_needs);
                if closed && !cfg!(debug_assertions) {
                    continue;
                }
                // What it would buy: a tool it needs (up to one standard tool, worn or not), or
                // food it is short of (what one person carries, no more than it is short).
                let (units, worth, own_h) = if d.tool.is_some() {
                    let need = *tool_needs[g].get_or_insert_with(|| reckon_need(g));
                    let units = f64::from(o.units).min(1.0);
                    if need <= 0.0 || units < MIN_OFFER_TOOL - 1e-6 {
                        continue;
                    }
                    // One that meets a want is worth no more than it gives over its life, to one
                    // who cannot make it too (slice B05); its share is reckoned with the walk.
                    let own = self.most_for(ctx, hh, stores, g, costs()[g]);
                    let own = own.unwrap_or(f64::INFINITY) * units;
                    let worth = if worth::meets_want(ctx.catalog, g) {
                        TradeWorth::Served { share: 0.0 }
                    } else {
                        TradeWorth::Tool { need }
                    };
                    (units, worth, own)
                } else if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 {
                    if short_kcal <= 0.0 {
                        continue;
                    }
                    let units = (short_kcal / d.kcal_per_kg)
                        .min(params.household.carry_kg)
                        .min(f64::from(o.units));
                    if units < 1.0 {
                        continue;
                    }
                    // Short of food before the harvest, growing more is no help now: food is
                    // worth more the shorter the household is.
                    // One it has no price of, as nobody was ever known to make it, it still
                    // weighs by its energy once it is offered some.
                    let own = costs()[g]
                        .or_else(|| Some(value::hours_per_kcal(goods, costs())? * d.kcal_per_kg));
                    let own = own.unwrap_or(f64::INFINITY) * (1.0 + lean) * units;
                    let kcal = units * d.kcal_per_kg;
                    (units, TradeWorth::Food { kcal }, own)
                } else if salvage(g) {
                    // What a heap or a tip holds, that it is short of toward the tools it lacks
                    // (ADR-0044 §2): as much as it keeps beyond what it holds, and one person
                    // carries, worth the hours of its own it saves.
                    let short = (holding.keep.get(g).copied().unwrap_or(0.0) - held(g)).max(0.0);
                    let units = short.min(params.household.carry_kg).min(f64::from(o.units));
                    if units <= 1e-6 {
                        continue;
                    }
                    let own = costs()[g].unwrap_or(f64::INFINITY) * units;
                    (units, TradeWorth::Goods { hours: 0.0 }, own)
                } else if d.purpose == GoodUse::Material
                    && d.fuel.is_none()
                    && worked(g)
                    && held(g) < holding.keep.get(g).copied().unwrap_or(0.0)
                {
                    // A worked material (bar iron, copper, steel: made, not gathered or dug) that
                    // it keeps toward a tool it lacks and is short of (§8 19, tenth; M11d's
                    // fourteenth part's "Not yet": iron by trade; research 08-03: a smith works
                    // from bar stock bought as working capital): as much as it keeps beyond what it
                    // holds and one person carries, worth the hours of its own it saves, as
                    // salvage toward a tool is.
                    let short = (holding.keep.get(g).copied().unwrap_or(0.0) - held(g)).max(0.0);
                    let units = short.min(params.household.carry_kg).min(f64::from(o.units));
                    if units <= 1e-6 {
                        continue;
                    }
                    let own = costs()[g].unwrap_or(f64::INFINITY) * units;
                    (units, TradeWorth::Goods { hours: 0.0 }, own)
                } else if (d.purpose == GoodUse::Fuel
                    && d.fuel.and_then(|f| f.technique).is_none_or(knows))
                    || holding.works.get(g).is_some_and(|&w| w > 0.0)
                {
                    // Fuel its hearth burns, that it is short of (§8 17, fifth; research 08-16
                    // §1.4): what it lacks of its hearth's days in this fuel by heat, as much as
                    // one person carries, worth the hours of its own it saves (all a buyer would
                    // give, for one past gathering it). From its neighbours, or at a door
                    // elsewhere as any good is, the walk there and back weighed with it (§8 19,
                    // eighth).
                    // What its workshops burn of this fuel that it lacks (§8 18, eighth): their
                    // input, bought as their owners' household buys any.
                    let works_short = (holding.keep.get(g).copied().unwrap_or(0.0) - held(g))
                        .max(0.0)
                        .min(holding.works.get(g).copied().unwrap_or(0.0));
                    let hearth = d.purpose == GoodUse::Fuel
                        && d.fuel.and_then(|f| f.technique).is_none_or(knows);
                    if (fuel_short <= 0.0 || !hearth) && works_short <= 0.0 {
                        continue;
                    }
                    let ratio = crate::params::fuel_ratio(goods, g).max(1e-9);
                    let for_hearth = if hearth { fuel_short / ratio } else { 0.0 };
                    let units = for_hearth
                        .max(works_short)
                        .min(params.household.carry_kg)
                        .min(f64::from(o.units));
                    if units < 1.0 {
                        continue;
                    }
                    let mut own = costs()[g].unwrap_or(f64::INFINITY) * units;
                    // Short of both, it weighs fuel by the meals it makes possible (§8 18, sixth;
                    // research 08-23 §4, §6): a day of its hearth's burning cooks a day of its
                    // food, so the fuel is worth the food it lets it eat, at what getting food
                    // would cost it otherwise, more the shorter it is, as food bought is; no
                    // more than the food it holds that waits on the fire.
                    if waits() {
                        let fuel_day =
                            fuel_per_day(params, hh.members.len().max(1), ctx.now.day_index());
                        let kcal_day =
                            hh.members.len().max(1) as f64 * params.household.daily_kcal_per_person;
                        let kcal = (units * ratio / fuel_day.max(1e-9) * kcal_day)
                            .min(crate::person::stock_kcal(stores, goods));
                        let per_kcal = goods
                            .iter()
                            .enumerate()
                            .filter(|(_, f)| f.purpose == GoodUse::Food && f.kcal_per_kg > 0.0)
                            .filter_map(|(f, d)| costs()[f].map(|c| c / d.kcal_per_kg))
                            .fold(f64::INFINITY, f64::min);
                        if per_kcal.is_finite() {
                            own = own.max(kcal * per_kcal * (1.0 + lean));
                        }
                    }
                    (units, TradeWorth::Goods { hours: 0.0 }, own)
                } else {
                    continue;
                };
                debug_assert!(!closed, "an offer of good {g} passed a test closed to it");
                // What is bought by the kilogram is limited to a payment one person can carry.
                let units = if d.tool.is_none() && o.price > 0.0 {
                    let kg = self.unit_kg(ctx, p, Some(hh.id));
                    units.min(one_load(params.household.carry_kg, f64::from(o.price), kg))
                } else {
                    units
                };
                let paid = f64::from(o.price) * units;
                // It pays out of what it holds beyond what it keeps, valued at its own cost; a
                // tool whole or worn, not in splinters.
                let spare = held(p) - holding.keep.get(p).copied().unwrap_or(0.0);
                if !(paid > 0.0 && paid <= spare + 1e-9)
                    || (goods[p].tool.is_some() && paid < MIN_OFFER_TOOL - 1e-9)
                {
                    continue;
                }
                // What does not divide is paid for in as many loads as its payment weighs, each
                // walked for, where so many are had in this trip.
                let loads = if d.tool.is_some() {
                    let kg = self.unit_kg(ctx, p, Some(hh.id));
                    loads_of(paid * kg, params.household.carry_kg)
                } else {
                    1
                };
                if loads > trip.loads {
                    continue;
                }
                let own_pay = costs().get(p).copied().flatten();
                let Some(pay_cost) = self.pay_worth(ctx, hh, p, own_pay, held(p), costs()) else {
                    continue;
                };
                let pay_h = paid * pay_cost * holding.want.get(p).copied().unwrap_or(0.0);
                let Some(walk) =
                    *walk_once.get_or_init(|| s.walk_min.or_else(|| (trip.walk_min)(at)))
                else {
                    break;
                };
                let walks = 2.0 * walk * f64::from(loads);
                if loads > 1 && walks > trip.light_min {
                    continue;
                }
                // What it saves is believed as far as the seller's terms are (ADR-0019 §1); the
                // walk is certain.
                let saving = s.weight * (own_h - pay_h) - walks / 60.0;
                if saving.is_nan() || saving <= 0.0 {
                    continue;
                }
                let worth = match worth {
                    // What it cannot get itself counts as a long day's work saved, no more.
                    TradeWorth::Goods { .. } => TradeWorth::Goods {
                        hours: saving.min(24.0),
                    },
                    // The share of its worth left once it is paid for and fetched, as making one
                    // leaves a share.
                    TradeWorth::Served { .. } => {
                        let whole = self.next_worth(ctx, hh, stores, &knows, g).unwrap_or(0.0);
                        let spent = pay_h + walks / 60.0;
                        TradeWorth::Served {
                            share: worth::left_of(whole * units, Some(spent)),
                        }
                    }
                    w => w,
                };
                // What it cannot get itself saves all a buyer would give: rank those by price.
                let rank = if saving.is_finite() {
                    saving
                } else {
                    1e12 - pay_h
                };
                let better = best.is_none_or(|b| {
                    let b_rank = if b.saving_h.is_finite() {
                        b.saving_h
                    } else {
                        1e12 - b.paid
                    };
                    rank > b_rank + 1e-9
                        || ((rank - b_rank).abs() <= 1e-9
                            && (seller, g, p) < (b.seller, b.good, b.payment))
                });
                if better {
                    best = Some(Deal {
                        seller,
                        firm,
                        at,
                        walk_min: walk,
                        good: g,
                        units,
                        payment: p,
                        paid,
                        loads,
                        ask_h: f64::from(o.ask_h),
                        saving_h: saving,
                        worth,
                    });
                }
            }
        }
        best
    }

    /// The deal household `hh` would take at home now for good `good` with its `stores`, as it
    /// weighs a purchase from its neighbours ([`Population::find_deal`]: an offer it can pay for
    /// out of what it holds beyond its keep, saving it hours), the walk to a neighbour's door not
    /// counted: what a buyer at another settlement's door had open to it at home (the price
    /// convergence row, judged at the purchase). `None` when no neighbour offers it one.
    fn home_deal_for(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        good: usize,
    ) -> Option<Deal> {
        let settlement = hh.settlement?;
        let g = u16::try_from(good).ok()?;
        let of_good = |offers: &[Offer]| -> Vec<Offer> {
            offers.iter().filter(|o| o.good == g).copied().collect()
        };
        let mut sellers: Vec<Seller<'_>> = Vec::new();
        {
            let index = self.offer_index_now();
            let set = index.by_good.get(&settlement).and_then(|m| m.get(&g));
            for &h in set.into_iter().flatten() {
                if let Some(x) = self.households.get(h).filter(|x| x.id != hh.id) {
                    sellers.push(Seller {
                        id: x.id,
                        at: x.home,
                        offers: std::borrow::Cow::Owned(of_good(&x.offers)),
                        firm: false,
                        walk_min: None,
                        weight: 1.0,
                    });
                }
            }
        }
        for f in self
            .open_firms()
            .filter(|f| f.owner != hh.id && f.settlement == Some(settlement))
        {
            let offers = of_good(&f.offers);
            let Some(owner) = self.household(f.owner).filter(|_| !offers.is_empty()) else {
                continue;
            };
            sellers.push(Seller {
                id: f.id,
                at: owner.home,
                offers: std::borrow::Cow::Owned(offers),
                firm: true,
                walk_min: None,
                weight: 1.0,
            });
        }
        self.best_deal(
            ctx,
            hh,
            stores,
            sellers,
            Trip::at_the_door(MOST_LOADS),
            None,
        )
    }

    /// The ask of the deal household `household` would take at home now for good `good`
    /// ([`Self::home_deal_for`]), hours a unit: for tests.
    #[doc(hidden)]
    pub fn home_deal_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        good: usize,
    ) -> Option<f64> {
        let hh = self.household(household)?;
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        self.home_deal_for(ctx, hh, &stores, good).map(|d| d.ask_h)
    }

    /// The purchase a person of household `hh` could go and make, for the decision: see
    /// [`Population::find_deal`]. `reach` is the walking field from the household's home. One that
    /// takes several loads of the payment is walked for within `light_min` minutes.
    pub(crate) fn best_purchase(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        reach: Option<&TravelField>,
        known: Option<Known<'_>>,
        light_min: f64,
    ) -> Option<TradeOption> {
        let reach = reach?;
        let walk = |at: (f32, f32)| {
            reach
                .seconds_to(cell_of(ctx.map, at))
                .map(|s| f64::from(s) / 60.0)
        };
        let trip = Trip {
            walk_min: &walk,
            loads: MOST_LOADS,
            light_min,
        };
        let d = self.find_deal(ctx, hh, stores, trip, None, known)?;
        Some(TradeOption {
            seller: d.seller,
            firm: d.firm,
            walk_min: d.walk_min,
            at: d.at,
            good: d.good,
            worth: d.worth,
            loads: d.loads,
            by_boat: None,
            by_cart: None,
            by_ride: None,
        })
    }

    /// A buyer of household `buyer` at the door of `seller`: the best deal it can make there now
    /// settles through the ledger, as barter or, paid in the money of the seller's market, a
    /// sale; the seller's offer shrinks by what it sold, and the seller's market remembers the
    /// trade (ADR-0019 §4: tallied where it settles). A buyer from another settlement, who came by
    /// a report (M5b slice AP), sees the seller's offers as they stand, and a trip that buys
    /// nothing is counted with why.
    pub(super) fn settle_trade(
        &mut self,
        ctx: &mut Ctx,
        buyer: PermanentId,
        seller: PermanentId,
        who: PermanentId,
    ) {
        // A motor cart burned its fuel getting here and will going home (M11b, second part).
        if let Some(c) = self
            .reports
            .errands
            .get(&buyer)
            .filter(|e| e.seller == seller)
            .and_then(|e| e.by_cart)
        {
            self.burn_trip_fuel(ctx, buyer, c);
        }
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(hh) = self.household(buyer) else {
            return;
        };
        let Some(settlement) = hh.settlement else {
            return;
        };
        // The market the seller belongs to.
        let market = if let Some(f) = self.firm(seller) {
            f.settlement
        } else {
            self.household(seller).and_then(|x| x.settlement)
        };
        let Some(market) = market else {
            return;
        };
        let away = market != settlement;
        let stores = stores_now(hh, now, params, goods);
        // It pays with what `who` carried here: a load for each walk to the door on this trip, and
        // the one in hand from another settlement.
        let carried = if away {
            1
        } else {
            self.person(who)
                .map_or(1, |p| decide::loads_carried(&p.act.steps))
        };
        let door = Trip::at_the_door(carried);
        let mut deal = self.find_deal(ctx, hh, &stores, door, Some(seller), None);
        // Nothing for its own need: one on an errand buys to sell at home (M5b slice AQ,
        // ADR-0019 §6), or says why it could not.
        let mut missed = None;
        // An errand by boat or cart carries what it buys to sell in a consignment (M8b slices
        // CO and CP), in the boat or cart.
        let vehicle = self
            .reports
            .errands
            .get(&buyer)
            .filter(|e| e.seller == seller)
            .and_then(|e| e.by_boat.map(|b| b.boat).or(e.by_cart.map(|c| c.cart)));
        let mut for_resale = false;
        if away && deal.is_none() && !self.stop_trade_between {
            match self.resale_at(ctx, hh, &stores, seller) {
                Some(Ok(d)) => {
                    deal = Some(d);
                    for_resale = true;
                }
                Some(Err(why)) => missed = Some(why),
                None => {}
            }
        }
        // What one from elsewhere had open at home for the good it buys, as it stands now: the
        // purchase is judged against it (the price convergence row; the owner's decisions of
        // 2026-12-10, item 6). Read before anything changes hands.
        let home_h = match &deal {
            Some(d) if away && !self.stop_trade_between => self
                .home_deal_for(ctx, hh, &stores, d.good)
                .map(|h| h.ask_h as f32),
            _ => None,
        };
        let year = now.day_index().div_euclid(DAYS_PER_YEAR);
        // The walk there, by when the buyer set off; the walk home is as long (ADR-0019 §7).
        let month = crate::market::month_of(now);
        let walk_h = self.person(who).map_or(0.0, |p| {
            2.0 * (now.minutes() - p.act.started.minutes()).max(0) as f64 / 60.0
        });
        if away {
            self.convergence.trip(month, settlement, market, walk_h);
            // What they see of its new buildings from the seller's door (M5b slice AR).
            let door = match self.firm(seller) {
                Some(f) => self.household(f.owner).map(|x| x.home),
                None => self.household(seller).map(|x| x.home),
            };
            if let Some(at) = door {
                self.note_sights(ctx, who, market, at);
                // And the work its people are doing about it.
                self.watch_work(ctx, who, market, at);
            }
            // An errand to this door is run, whatever came of it.
            if self
                .reports
                .errands
                .get(&buyer)
                .is_some_and(|e| e.seller == seller)
            {
                self.reports.errands.remove(&buyer);
            }
            // The demo's twin: purchases between settlements are stopped (ADR-0019 §8), here
            // for one who set out before they were.
            if self.stop_trade_between {
                return;
            }
        }
        let Some(d) = deal else {
            self.watch_door(ctx, (buyer, seller), None, walk_h, Door::Nothing);
            if away {
                let why =
                    missed.unwrap_or_else(|| self.missed_why(ctx, buyer, market, seller, &stores));
                self.contacts.missed(year, settlement, market, why);
                self.note_seen(buyer, market, seller, now.day_index());
            }
            return;
        };
        // Bought to sell at home on an errand by boat or cart: into a load in transit, carried by
        // `who` in it (ADR-0029 §3); otherwise into the buyer's store at the door (ADR-0019 §3).
        let consigned = match vehicle.filter(|_| away && for_resale) {
            Some(vehicle) => {
                let id = ctx.ids.allocate();
                let c = crate::consignments::Consignment::new(
                    id,
                    (buyer, who, vehicle),
                    (market, settlement),
                    now,
                    goods.len(),
                );
                self.consignments.push(c);
                Some(id)
            }
            None => None,
        };
        let legs = [
            Leg {
                from: seller,
                to: consigned.unwrap_or(buyer),
                good: d.good,
                amount: d.units,
            },
            Leg {
                from: buyer,
                to: seller,
                good: d.payment,
                amount: d.paid,
            },
        ];
        let channel = if self.money_of(Some(market), &params.market) == Some(d.payment) {
            Channel::Sale
        } else {
            Channel::Barter
        };
        // What the payment weighs, from the purse it is still in: a reading.
        let paid_kg = d.paid * self.unit_kg(ctx, d.payment, Some(buyer));
        if !self.transfer(now, params, goods, &legs, channel) {
            if consigned.is_some() {
                self.consignments.pop();
            }
            let came = if self.holder_kg(seller, d.good) < d.units {
                Door::SellerShort
            } else {
                Door::Otherwise
            };
            self.watch_door(ctx, (buyer, seller), Some((d.good, d.units)), walk_h, came);
            // One who came from elsewhere bought nothing and says why (ADR-0019 §2): the seller
            // had less than its terms said, or the buyer less to pay with; and holds what it
            // saw, so that it does not come again for what is not there.
            if away {
                let stock = |id: PermanentId, g: usize| {
                    self.firm(id)
                        .map(|f| f.stores.get(g).copied().unwrap_or(0.0))
                        .or_else(|| {
                            self.household(id)
                                .map(|x| x.stores.get(g).copied().unwrap_or(0.0))
                        })
                        .unwrap_or(0.0)
                };
                let why = if stock(seller, d.good) < d.units {
                    Missed::SoldOut
                } else {
                    Missed::Payment
                };
                self.contacts.missed(year, settlement, market, why);
                self.note_seen(buyer, market, seller, now.day_index());
                if why == Missed::SoldOut {
                    let gone: Vec<(u16, u16)> = self
                        .reports
                        .of(buyer)
                        .iter()
                        .filter(|r| r.market == market && r.seller == seller)
                        .filter(|r| usize::from(r.good) == d.good)
                        .map(|r| (r.good, r.payment))
                        .collect();
                    for key in gone {
                        self.reports
                            .sold_out(buyer, market, seller, key, now.day_index());
                    }
                }
            }
            return;
        }
        self.terms_weighed
            .note_sale((d.good, d.units), (d.payment, d.paid), (paid_kg, d.loads));
        let bought = Some((d.good, d.units));
        self.watch_door(ctx, (buyer, seller), bought, walk_h, Door::Bought);
        // A payment in a money was taken (M10d slice EF, first part).
        if goods.get(d.payment).is_some_and(|g| g.money.is_some()) {
            self.note_money(ctx, buyer, d.payment, 1.0, 0.0);
        }
        // Buyer and seller each saw the other keep to the terms (ADR-0014 §2).
        let seller_household = if d.firm {
            self.firm(seller).map(|f| f.owner)
        } else {
            Some(seller)
        };
        let bought_of = seller_household.filter(|&sh| sh != buyer);
        if let Some(sh) = bought_of {
            let traded = crate::ties::Act::Traded;
            self.note_between(ctx, Some(who), buyer, sh, traded, traded, 0.0);
        }
        // What was bought may show a technique it was made with (M5b slice AR), at home as away
        // (slice B19).
        if away || bought_of.is_some() {
            self.see_made_with(ctx, who, market, d.good);
        }
        let shrink = |offers: &mut Vec<Offer>| {
            for o in offers.iter_mut().filter(|o| usize::from(o.good) == d.good) {
                o.units = (f64::from(o.units) - d.units).max(0.0) as f32;
            }
            offers.retain(|o| o.units > 1e-6);
        };
        if d.firm {
            // A workshop's books keep the sale and what it was paid, at what that is worth to
            // its owners.
            let owner = self.firm(seller).map(|f| f.owner);
            let worth = owner
                .and_then(|o| self.household(o).cloned())
                .map_or(0.0, |x| {
                    self.own_costs_of(ctx, &x)
                        .get(d.payment)
                        .copied()
                        .flatten()
                        .unwrap_or(0.0)
                        * d.paid
                });
            let keep = params.firm.book_entries;
            if let Some(f) = self.firm_mut(seller) {
                shrink(&mut f.offers);
                let entry = |kind, good: usize, amount: f64| Entry {
                    at: now,
                    kind,
                    good: good as u16,
                    amount: amount as f32,
                    other: Some(buyer),
                };
                f.books
                    .record(entry(BookKind::Sold, d.good, d.units), 0.0, keep);
                f.books
                    .record(entry(BookKind::Paid, d.payment, d.paid), worth, keep);
            }
            self.note_sale(seller, now);
        } else if let Some(x) = self.household_mut_by_id(seller) {
            shrink(&mut x.offers);
            if let Some(&h) = self.hh_index.get(&seller) {
                self.offers_changed(h);
            }
        }
        let trade = Trade {
            at: now,
            seller,
            buyer,
            good: d.good as u16,
            units: d.units as f32,
            payment: d.payment as u16,
            paid: d.paid as f32,
            channel,
            from: away.then_some(settlement),
        };
        let mp = &params.market;
        let m = self.market_mut(market, goods.len(), now.day_index(), mp.memory_days);
        m.record_trade(trade, d.ask_h * d.units, mp.recent_trades);
        if away {
            self.contacts.bought(year, settlement, market);
            let bought = crate::convergence::Bought {
                good: d.good as u16,
                units: d.units as f32,
                ask_h: d.ask_h as f32,
                home_h,
            };
            self.convergence.carry(month, settlement, market, bought);
            self.note_seen(buyer, market, seller, now.day_index());
            // An embargo on these doors, broken (M7c slice BV); and the duties owed on what was
            // bought.
            if let Some((pi, li, _)) = self.embargo_on(ctx, who, buyer, market) {
                let knew = self.polities[pi].laws[li].knows(who);
                let c = &mut self.polities[pi].laws[li].compliance;
                if knew {
                    c.broken += 1;
                } else {
                    c.broken_unaware += 1;
                }
            }
            self.pay_duties(
                ctx,
                who,
                buyer,
                market,
                d.good,
                d.units,
                (d.payment, d.paid),
            );
        }
    }

    /// What household `hh` believes replacing a unit of good `g` would cost it, hours of its own
    /// work, by the price reports it holds of other settlements' markets (M5b slice AQ, ADR-0019
    /// §5; research 08-05 §1.5: a reference price incorporates procurement and carrying): the
    /// reported price, valued at its own cost of the payment good (`costs`), and the walk there
    /// and back and the trading spread over a load, at its walking pace off the trails. Each
    /// report is believed by its weight, what it does not believe falling back on its own cost
    /// (`own`), and the best is taken. None without a way to fetch it (content with no `fetch`
    /// activity, or every seller beyond its walk) or a report of the good.
    fn replacement_cost(
        &self,
        ctx: &Ctx,
        hh: &Household,
        g: usize,
        own: Option<f64>,
        costs: &[Option<f64>],
    ) -> Option<f64> {
        let fetch = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == crate::params::Behavior::Fetch)?;
        let home = hh.settlement?;
        let (params, goods) = (ctx.params, &ctx.catalog.goods);
        let pace = params.nav.tobler_ms(0.0) * params.nav.offtrail_factor;
        if pace <= 0.0 {
            return None;
        }
        let trade_h = f64::from(fetch.min_minutes) / 60.0;
        let (day, half) = (ctx.now.day_index(), params.reports.half_life_days);
        let tool = goods.get(g).is_some_and(|d| d.tool.is_some());
        let mut best: Option<f64> = None;
        for r in self
            .reports
            .of(hh.id)
            .iter()
            .filter(|r| usize::from(r.good) == g && r.market != home && r.units > 0.0)
        {
            let Some(pay) = costs.get(usize::from(r.payment)).copied().flatten() else {
                continue;
            };
            let at = if r.firm {
                self.firm(r.seller)
                    .and_then(|f| self.household(f.owner))
                    .map(|x| x.home)
            } else {
                self.household(r.seller).map(|x| x.home)
            };
            let Some(at) = at else {
                continue;
            };
            let walk_h = f64::from((at.0 - hh.home.0).hypot(at.1 - hh.home.1)) / pace / 3600.0;
            if walk_h * 60.0 > f64::from(fetch.max_walk_minutes) {
                continue;
            }
            let units = f64::from(r.units);
            let carry = params.household.carry_kg;
            let load = if tool { units } else { units.min(carry) };
            // One load of the payment goes to another settlement. A tool that costs more is not
            // had there; of what is sold by the kilogram a trip brings what one load buys.
            let p = usize::from(r.payment);
            let (price, kg) = (f64::from(r.price), self.unit_kg(ctx, p, Some(hh.id)));
            if tool && loads_of(price * kg, carry) > 1 {
                continue;
            }
            let load = if !tool && price * MIN_OFFER_KG * kg > carry {
                load.min(one_load(carry, price, kg))
            } else {
                load
            };
            if load <= 0.0 {
                continue;
            }
            // A duty its polity lays on what it would bring home from there (M7c slice BV).
            let duty = self.duty_rate(ctx, hh, g, r.market);
            let cost = f64::from(r.price) * pay * (1.0 + duty) + (2.0 * walk_h + trade_h) / load;
            let w = r.weight(day, half);
            let believed = match own {
                Some(o) => o - w * (o - cost).max(0.0),
                None => cost,
            };
            best = Some(best.map_or(believed, |b: f64| b.min(believed)));
        }
        best
    }

    /// On a month's first day, what the month before left on record per pair of settlements
    /// lived in (M5b slice AQ, ADR-0019 §7): for each good offered in both, the median of its
    /// sellers' asks in each, hours a unit, and what a unit fetched there that month.
    pub(super) fn record_convergence(&mut self, ctx: &Ctx) {
        let now = ctx.now;
        if now.date().day != 1 {
            return;
        }
        let Some(month) = crate::market::month_of(now).checked_sub(1) else {
            return;
        };
        let lived: Vec<PermanentId> = ctx
            .land
            .settlements
            .iter()
            .filter(|s| self.residents(s.id) > 0)
            .map(|s| s.id)
            .collect();
        if lived.len() < 2 {
            return;
        }
        // Each seller's ask of each good it offers, by settlement and good.
        let mut asks: BTreeMap<(PermanentId, u16), Vec<f64>> = BTreeMap::new();
        let mut note = |s: PermanentId, offers: &[Offer]| {
            let mut seen: Vec<u16> = Vec::new();
            for o in offers {
                if !seen.contains(&o.good) {
                    seen.push(o.good);
                    asks.entry((s, o.good))
                        .or_default()
                        .push(f64::from(o.ask_h));
                }
            }
        };
        for (_, h) in self.households.iter() {
            if let Some(s) = h.settlement.filter(|_| !h.members.is_empty()) {
                note(s, &h.offers);
            }
        }
        for f in self.open_firms() {
            if let Some(s) = f.settlement {
                note(s, &f.offers);
            }
        }
        // The least of them too: where a buyer who sought the cheapest would go.
        let least: BTreeMap<(PermanentId, u16), f64> = asks
            .iter()
            .map(|(&k, v)| (k, v.iter().copied().fold(f64::INFINITY, f64::min)))
            .collect();
        let median: BTreeMap<(PermanentId, u16), f64> = asks
            .into_iter()
            .map(|(k, mut v)| (k, crate::convergence::median(&mut v)))
            .collect();
        let paid = |s: PermanentId, g: u16| -> f32 {
            self.market(s)
                .and_then(|m| {
                    m.history
                        .iter()
                        .find(|h| h.month == month && h.good == g && h.units > 0.0)
                })
                .map_or(-1.0, |h| h.paid_h / h.units)
        };
        let mut found = Vec::new();
        for (i, &a) in lived.iter().enumerate() {
            for &b in &lived[i + 1..] {
                let (a, b) = (a.min(b), a.max(b));
                let gaps: Vec<crate::convergence::GoodGap> = median
                    .iter()
                    .filter(|((s, _), _)| *s == a)
                    .filter_map(|(&(_, g), &ask_a)| {
                        let ask_b = *median.get(&(b, g))?;
                        Some(crate::convergence::GoodGap {
                            good: g,
                            ask_h: [ask_a as f32, ask_b as f32],
                            paid_h: [paid(a, g), paid(b, g)],
                            least_h: [least[&(a, g)] as f32, least[&(b, g)] as f32],
                        })
                    })
                    .filter(|g| g.ask_h.iter().all(|x| x.is_finite() && *x > 0.0))
                    .collect();
                if !gaps.is_empty() {
                    found.push(((month, a, b), gaps));
                }
            }
        }
        self.convergence.gaps.extend(found);
    }

    /// Household `household` saw at the door of `seller`, of `market`, on `day` what it offers
    /// now: a report of each offer, and that none is left of what it no longer offers (ADR-0019
    /// §1–§2).
    fn note_seen(
        &mut self,
        household: PermanentId,
        market: PermanentId,
        seller: PermanentId,
        day: i64,
    ) {
        let (offers, firm) = if let Some(f) = self.firm(seller) {
            (f.offers.clone(), true)
        } else if let Some(x) = self.household(seller) {
            (x.offers.clone(), false)
        } else {
            return;
        };
        let stale: Vec<(u16, u16)> = self
            .reports
            .of(household)
            .iter()
            .filter(|r| r.market == market && r.seller == seller)
            .map(|r| (r.good, r.payment))
            .filter(|&(g, p)| !offers.iter().any(|o| o.good == g && o.payment == p))
            .collect();
        for key in stale {
            self.reports.sold_out(household, market, seller, key, day);
        }
        for o in offers {
            self.reports.note(
                household,
                PriceReport {
                    market,
                    seller,
                    firm,
                    good: o.good,
                    payment: o.payment,
                    price: o.price,
                    ask_h: o.ask_h,
                    units: o.units,
                    day,
                    how: ReportHow::Seen,
                    from: None,
                },
            );
        }
    }

    /// Why a buyer of household `buyer` who came to `seller`, of `market`, by its reports could
    /// buy nothing, judged by the goods it holds reports of that the household still wants, as
    /// [`Population::find_deal`] wants them (a tool it needs, food it is short of): none of them
    /// now; none of them offered any more, or a tool by less than a whole one; offered only for
    /// what it has none of to spare; or on terms that no longer serve it.
    fn missed_why(
        &self,
        ctx: &Ctx,
        buyer: PermanentId,
        market: PermanentId,
        seller: PermanentId,
        stores: &[f64],
    ) -> Missed {
        let goods = &ctx.catalog.goods;
        let offers = if let Some(f) = self.firm(seller) {
            f.offers.as_slice()
        } else {
            self.household(seller)
                .map_or(&[][..], |x| x.offers.as_slice())
        };
        let Some(hh) = self.household(buyer) else {
            return Missed::NoLonger;
        };
        let holding = self.holding_of(ctx, hh, stores);
        let (short_kcal, _) = food_short(goods, &holding, stores);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let wanted = |g: usize| {
            goods.get(g).is_some_and(|d| {
                if d.tool.is_some() {
                    let keep = (holding.keep[g] - make::SPARE_TOOL).max(0.0);
                    make::tool_need(keep, held(g)) > 0.0
                } else {
                    d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 && short_kcal > 0.0
                }
            })
        };
        let reported: Vec<u16> = self
            .reports
            .of(buyer)
            .iter()
            .filter(|r| r.market == market && r.seller == seller && wanted(usize::from(r.good)))
            .map(|r| r.good)
            .collect();
        if reported.is_empty() {
            return Missed::NoLonger;
        }
        let still: Vec<&Offer> = offers
            .iter()
            .filter(|o| {
                let g = usize::from(o.good);
                let least = if goods[g].tool.is_some() {
                    MIN_OFFER_TOOL
                } else {
                    1.0
                };
                reported.contains(&o.good) && f64::from(o.units) + 1e-6 >= least
            })
            .collect();
        if still.is_empty() {
            return Missed::SoldOut;
        }
        let can_pay = still.iter().any(|o| {
            let p = usize::from(o.payment);
            let spare = held(p) - holding.keep.get(p).copied().unwrap_or(0.0);
            spare > 0.0 && spare + 1e-9 >= f64::from(o.price) * f64::from(o.units).min(1.0)
        });
        if can_pay {
            Missed::Terms
        } else {
            Missed::Payment
        }
    }

    /// The best purchase a person of household `hh` could go and make in another settlement it
    /// holds a report of (M5b slice AP, ADR-0019 §2): the reported offers weighed as
    /// [`Population::find_deal`] weighs those at home, each believed by its report's weight, the
    /// walk from the household's hearth (`reach`) there and back included. Sellers who no longer
    /// live where they were reported to are not sought.
    pub(crate) fn best_fetch(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        reach: Option<&TravelField>,
    ) -> Option<TradeOption> {
        let reach = reach?;
        let home = hh.settlement?;
        let reports = self.reports.of(hh.id);
        if reports.is_empty() {
            return None;
        }
        let (day, rp) = (ctx.now.day_index(), &ctx.params.reports);
        let mut sellers: Vec<Seller> = Vec::new();
        for r in reports.iter().filter(|r| r.market != home && r.units > 0.0) {
            let Some(at) = self.seller_home(r.seller, r.firm, r.market) else {
                continue;
            };
            let Some(secs) = reach.seconds_to(cell_of(ctx.map, at)) else {
                continue;
            };
            sellers.push(Seller {
                id: r.seller,
                at,
                offers: std::borrow::Cow::Owned(vec![Offer {
                    good: r.good,
                    payment: r.payment,
                    price: r.price,
                    units: r.units,
                    ask_h: r.ask_h,
                }]),
                firm: r.firm,
                walk_min: Some(f64::from(secs) / 60.0),
                weight: r.weight(day, rp.half_life_days),
            });
        }
        let d = self.best_deal(ctx, hh, stores, sellers, Trip::ONE_LOAD, None)?;
        Some(TradeOption {
            seller: d.seller,
            firm: d.firm,
            walk_min: d.walk_min,
            at: d.at,
            good: d.good,
            worth: d.worth,
            loads: d.loads,
            by_boat: None,
            by_cart: None,
            by_ride: None,
        })
    }

    /// The purchase in another settlement household `hh`, with its `stores`, would go and make
    /// ([`Self::best_fetch`]) were every reported seller's door a straight line's walk at an easy
    /// pace off the trails where its walking field `field_key` does not reach it (and within the
    /// fetch's walk): if that is at a door no walk reaches, it is wanted across the water at the
    /// near bank, worth the hours of its own work the purchase saves it, the walk included (the
    /// ferry brief, stage 1, §6.1). Reads, never chooses: [`Self::best_fetch`] goes on choosing
    /// among the doors a walk reaches.
    pub(super) fn want_fetch(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        field_key: PermanentId,
    ) {
        let Some(reach) = self.homes.get(&field_key).map(|f| &f.reach) else {
            return;
        };
        let Some(home) = hh.settlement else {
            return;
        };
        let reports = self.reports.of(hh.id);
        if reports.is_empty() {
            return;
        }
        let Some(fetch) = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == crate::params::Behavior::Fetch)
        else {
            return;
        };
        let pace = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor;
        if pace <= 0.0 {
            return;
        }
        let (day, rp) = (ctx.now.day_index(), &ctx.params.reports);
        let mut sellers: Vec<Seller> = Vec::new();
        let mut across = false;
        for r in reports.iter().filter(|r| r.market != home && r.units > 0.0) {
            let Some(at) = self.seller_home(r.seller, r.firm, r.market) else {
                continue;
            };
            let walk_min = match reach.seconds_to(cell_of(ctx.map, at)) {
                Some(secs) => f64::from(secs) / 60.0,
                None => {
                    let line = f64::from((at.0 - hh.home.0).hypot(at.1 - hh.home.1));
                    let min = line / pace / 60.0;
                    if min > f64::from(fetch.max_walk_minutes) {
                        continue;
                    }
                    across = true;
                    min
                }
            };
            sellers.push(Seller {
                id: r.seller,
                at,
                offers: std::borrow::Cow::Owned(vec![Offer {
                    good: r.good,
                    payment: r.payment,
                    price: r.price,
                    units: r.units,
                    ask_h: r.ask_h,
                }]),
                firm: r.firm,
                walk_min: Some(walk_min),
                weight: r.weight(day, rp.half_life_days),
            });
        }
        if !across {
            return;
        }
        let Some(d) = self.best_deal(ctx, hh, stores, sellers, Trip::ONE_LOAD, None) else {
            return;
        };
        self.want_across(
            ctx,
            hh.id,
            field_key,
            d.at,
            crate::wants::WantKind::Errand,
            d.saving_h,
            f64::INFINITY,
        );
    }

    /// The good, seller and walk of the best purchase household `household` could go and make in
    /// another settlement it holds a report of ([`Self::best_fetch`]), from its settlement's
    /// walking field as it stands: for tests.
    #[doc(hidden)]
    pub fn best_fetch_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<(usize, PermanentId, f64)> {
        let hh = self.household(household)?;
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let key = hh.settlement.unwrap_or(hh.id);
        let reach = self.homes.get(&key).map(|f| &f.reach);
        self.best_fetch(ctx, hh, &stores, reach)
            .map(|t| (t.good, t.seller, t.walk_min))
    }

    /// Where `seller`, a household or workshop (`firm`) reported in `market`'s, now sells: its
    /// home, or its owners'. None if it no longer lives there, or the workshop closed.
    pub(super) fn seller_home(
        &self,
        seller: PermanentId,
        firm: bool,
        market: PermanentId,
    ) -> Option<(f32, f32)> {
        if firm {
            self.firm(seller)
                .filter(|f| f.is_open() && f.settlement == Some(market))
                .and_then(|f| self.household(f.owner))
                .map(|x| x.home)
        } else {
            self.household(seller)
                .filter(|x| x.settlement == Some(market))
                .map(|x| x.home)
        }
    }

    /// The errand household `hh` would run, weighed at its review with its `stores`, own `costs`
    /// and `holding`, and what it now `offered` (M5b slice AQ, ADR-0019 §6; research 08-12 §1.6:
    /// a trader weighs depth as well as price): of the goods it holds reports of in other
    /// settlements' markets, and is not short of itself, those its own market wants (buyers found
    /// none, or one sold lately) for more than a unit would cost it, as making to sell is weighed
    /// ([`Population::for_sale`]). A unit's cost there is the reported price in what it pays
    /// with, valued at its own cost, with the walk there and back (from the distance at its pace
    /// off the trails, a belief) and the trading spread over the units, and its usual margin.
    /// The units are the least of a load, the units reported, those it can pay for out of what
    /// it can spare (and carry) and those it expects to sell at home over a review: its market's
    /// sales over one and the demand nobody met, less what is on offer there already, its own
    /// included. The best is the one it keeps the largest share of, the walk paid for; the trip
    /// is worth that share without the walk, which the decision weighs as on any trip. None
    /// without a `fetch` activity or a report. No errand goes on foot to a door in `unwalked`
    /// (cells no walk can be known to reach from its home today, as the review found them).
    #[allow(clippy::too_many_arguments)]
    fn plan_errand(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        costs: &[Option<f64>],
        holding: &Holding,
        offered: &[(usize, f64)],
        unwalked: &[u32],
    ) -> (Option<Errand>, Vec<VehicleWish>) {
        let reports = self.reports.of(hh.id);
        if reports.is_empty() {
            return (None, Vec::new());
        }
        let Some(fetch) = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == crate::params::Behavior::Fetch)
        else {
            return (None, Vec::new());
        };
        let Some((home, market)) = hh.settlement.and_then(|s| Some((s, self.market(s)?))) else {
            return (None, Vec::new());
        };
        let (params, goods, day) = (ctx.params, &ctx.catalog.goods, ctx.now.day_index());
        let mp = &params.market;
        let pace = params.nav.tobler_ms(0.0) * params.nav.offtrail_factor;
        if pace <= 0.0 {
            return (None, Vec::new());
        }
        let trade_h = f64::from(fetch.min_minutes) / 60.0;
        let memory = mp.memory_days.max(1e-6);
        let fade = 0.5f64.powf((day - market.day).max(0) as f64 / memory);
        let over_review = 1.0 - 0.5f64.powf(f64::from(mp.review_days.max(1)) / memory);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let keep = |g: usize| holding.keep.get(g).copied().unwrap_or(0.0);
        let carry = params.household.carry_kg;
        // What is on offer at home of each good, worked out once a report is worth it.
        let on_offer = std::cell::OnceCell::new();
        let on_offer = || {
            on_offer.get_or_init(|| {
                let mut units = vec![0.0; goods.len()];
                for &(g, u) in offered {
                    units[g] += u;
                }
                let mut add = |offers: &[Offer]| {
                    let mut seen: Vec<(u16, f32)> = Vec::new();
                    for o in offers {
                        match seen.iter_mut().find(|(g, _)| *g == o.good) {
                            Some(x) => x.1 = x.1.max(o.units),
                            None => seen.push((o.good, o.units)),
                        }
                    }
                    for (g, u) in seen {
                        if let Some(x) = units.get_mut(usize::from(g)) {
                            *x += f64::from(u);
                        }
                    }
                };
                for x in self.households_in(home) {
                    if x.id != hh.id {
                        add(&x.offers);
                    }
                }
                for f in self.open_firms() {
                    if f.settlement == Some(home) {
                        add(&f.offers);
                    }
                }
                units
            })
        };
        let (mut best, mut best_net): (Option<Errand>, Option<f64>) = (None, None);
        // A boat it has none of but could make (M8b slice CO, third part), and the most hours
        // one would keep it beyond the walk on any errand.
        let could = self.boat_it_could_make(ctx, hh, stores);
        let mut gain_h = 0.0f64;
        // And a cart it could make at its door (M8b slice CP, third part), likewise.
        let could_cart = self.cart_it_could_make(ctx, hh, stores);
        let mut cart_gain_h = 0.0f64;
        for r in reports.iter().filter(|r| r.market != home && r.units > 0.0) {
            let (g, p) = (usize::from(r.good), usize::from(r.payment));
            let (Some(d), Some(pd)) = (goods.get(g), goods.get(p)) else {
                continue;
            };
            // Something it can sell, and is not short of itself (that it buys for itself); fuel
            // too, fetched to sell again as any good is (§8 19, eighth).
            if !can_offer(d) || held(g) < keep(g) {
                continue;
            }
            let Some(home_h) = market.unmet_worth(g).or_else(|| market.price_h(g)) else {
                continue;
            };
            let Some(pay_cost) = costs.get(p).copied().flatten() else {
                continue;
            };
            let price = f64::from(r.price);
            if !(price > 0.0 && home_h > 0.0) {
                continue;
            }
            let Some(at) = self.seller_home(r.seller, r.firm, r.market) else {
                continue;
            };
            let walk_h = f64::from((at.0 - hh.home.0).hypot(at.1 - hh.home.1)) / pace / 3600.0;
            let sold = market.sold.get(g).copied().unwrap_or(0.0);
            let unmet = market.unmet.get(g).copied().unwrap_or(0.0);
            let depth = (sold * over_review + unmet) * fade - on_offer()[g];
            let tool = d.tool.is_some();
            let spare = held(p) - keep(p);
            let least = if tool { MIN_OFFER_TOOL } else { MIN_OFFER_KG };
            let pay_h = price * pay_cost * holding.want.get(p).copied().unwrap_or(0.0);
            // The units a load of `load` kilograms brings, what it keeps of each (the net) and
            // what the trip is worth (the share), with `travel_h` hours of travel and
            // `per_unit_h` hours handling each unit.
            let priced = |load: f64, travel_h: f64, per_unit_h: f64| {
                let mut units = f64::from(r.units).min(depth).min(spare / price);
                if !tool {
                    units = units.min(load);
                } else if loads_of(price * self.unit_kg(ctx, p, Some(hh.id)), load) > 1 {
                    // One is not cut to what a load of the payment buys.
                    return None;
                }
                units = units.min(one_load(load, price, self.unit_kg(ctx, p, Some(hh.id))));
                if units.is_nan()
                    || units < least
                    || (pd.tool.is_some() && units * price < MIN_OFFER_TOOL)
                {
                    return None;
                }
                // Worth the walk: what it keeps of a unit when the walk is paid for too.
                let cost = (pay_h + per_unit_h + (travel_h + trade_h) / units) * (1.0 + mp.margin);
                let net = 1.0 - cost / home_h;
                if net.is_nan() || net <= 0.0 {
                    return None;
                }
                // What the trip is worth, as making to sell is; the walk is weighed as on any
                // trip (as a purchase for itself is, ADR-0019 §2).
                let share = (1.0
                    - (pay_h + per_unit_h + trade_h / units) * (1.0 + mp.margin) / home_h)
                    * units.min(1.0);
                Some((units, net, share))
            };
            // On foot only to a door its people are not known to be unable to walk to today.
            let walkable = !unwalked.contains(&(cell_of(ctx.map, at) as u32));
            let on_foot = (walkable && walk_h * 60.0 <= f64::from(fetch.max_walk_minutes))
                .then(|| priced(carry, 2.0 * walk_h, 0.0))
                .flatten()
                .map(|o| (o, None, None, None));
            // By a road line's motor cart, out and back (M11b, third part): its walks, waits and
            // rides against the walk, its fare in the household's own hours of food, a hand load.
            let by_ride = self.road_legs(ctx, hh, r.market, at, pace).and_then(
                |(line, _, travel_h, fare_kcal)| {
                    let per_kcal = super::wires::hours_per_kcal(goods, costs)?;
                    (travel_h * 30.0 <= f64::from(fetch.max_walk_minutes))
                        .then(|| priced(carry, travel_h + fare_kcal * per_kcal, 0.0))
                        .flatten()
                        .map(|o| {
                            let ride = crate::reports::ByRide {
                                line,
                                travel_min: (travel_h * 60.0) as f32,
                            };
                            (o, None, None, Some(ride))
                        })
                },
            );
            // By the household's boat (M8b slice CO, ADR-0029 §3): hours against hours, the
            // whole chain (to the boat, the water both ways, from the landing to the door,
            // handling at each end) against the walk, a boat's load against a hand load.
            // Each kilogram is loaded and unloaded, and carried a hand load at a time between
            // the door and the boat at each end, there and back.
            let afloat = |w: &BoatWay| {
                let handle_h = 1.0 / (w.handling_kg_min * 60.0);
                let load_h = handle_h + 2.0 * w.far_walk_h / carry;
                let unload_h = handle_h + 2.0 * w.home_walk_h / carry;
                (w.travel_h * 30.0 <= f64::from(fetch.max_walk_minutes))
                    .then(|| priced(w.payload_kg, w.travel_h, load_h + unload_h))
                    .flatten()
                    .map(|o| (o, load_h, unload_h))
            };
            let by_boat = (!tool)
                .then(|| self.boat_way(ctx, hh, at, pace))
                .flatten()
                .and_then(|(boat, w)| {
                    afloat(&w).map(|((units, net, share), load_h, unload_h)| {
                        let way = crate::reports::ByBoat {
                            boat,
                            from: w.from,
                            to: w.to,
                            travel_min: (w.travel_h * 60.0) as f32,
                            load_min: (units * load_h * 60.0) as f32,
                            unload_min: (units * unload_h * 60.0) as f32,
                        };
                        ((units, net, share), Some(way), None, None)
                    })
                });
            // By the household's cart (M8b slice CP, ADR-0029 §3): the cart pulled empty to the
            // door and loaded back, pushed between each door and the ground it goes on, and
            // each kilogram loaded at the seller's door and unloaded at home.
            // A motor cart's fuel is paid for too, at the household's own cost of it (M11b, second
            // part); one it cannot put a figure on rules the motor cart out.
            let wheeled = |w: &CartWay| {
                let handle_h = 1.0 / (w.handling_kg_min * 60.0);
                let fuel_h = match w.fuel {
                    Some((f, kg)) => kg * super::gas::fuel_hours(goods, costs, f)?,
                    None => 0.0,
                };
                (w.travel_h * 30.0 <= f64::from(fetch.max_walk_minutes))
                    .then(|| priced(w.payload_kg, w.travel_h + fuel_h, 2.0 * handle_h))
                    .flatten()
                    .map(|o| (o, handle_h))
            };
            let by_cart = (!tool)
                .then(|| self.cart_way(ctx, hh, at))
                .flatten()
                .and_then(|(cart, w)| {
                    wheeled(&w).map(|((units, net, share), handle_h)| {
                        let way = crate::reports::ByCart {
                            cart,
                            travel_min: (w.travel_h * 60.0) as f32,
                            load_min: (units * handle_h * 60.0) as f32,
                            unload_min: (units * handle_h * 60.0) as f32,
                        };
                        ((units, net, share), None, Some(way), None)
                    })
                });
            // By a boat it could make: the hours it would keep beyond what the walk keeps.
            if let Some(c) = could.as_ref().filter(|_| !tool)
                && let Some(((units, net, _), _, _)) = ctx
                    .catalog
                    .vehicles
                    .get(c.vehicle)
                    .and_then(|v| self.way_by_water(ctx, hh, v, c.bank, at, pace))
                    .and_then(|w| afloat(&w))
            {
                let walked = on_foot.map_or(0.0, |((u, n, _), _, _, _)| u * n);
                gain_h = gain_h.max((units * net - walked) * home_h);
            }
            // By a cart it could make: likewise.
            if let Some(v) = could_cart.filter(|_| !tool)
                && let Some(((units, net, _), _)) = ctx
                    .catalog
                    .vehicles
                    .get(v)
                    .and_then(|v| self.way_by_wheels(ctx, hh, v, at))
                    .and_then(|w| wheeled(&w))
            {
                let walked = on_foot.map_or(0.0, |((u, n, _), _, _, _)| u * n);
                cart_gain_h = cart_gain_h.max((units * net - walked) * home_h);
            }
            // The way it keeps the largest share by; the walk, then the boat, the cart and the
            // ride, on a tie.
            let chosen = [on_foot, by_boat, by_cart, by_ride]
                .into_iter()
                .flatten()
                .reduce(|a, b| if b.0.1 > a.0.1 + 1e-9 { b } else { a });
            let Some(((units, net, share), way, cart_way, ride)) = chosen else {
                continue;
            };
            if best_net.is_none_or(|b| net > b + 1e-9) {
                best_net = Some(net);
                best = Some(Errand {
                    market: r.market,
                    seller: r.seller,
                    firm: r.firm,
                    good: r.good,
                    payment: r.payment,
                    units: units as f32,
                    home_h: home_h as f32,
                    share: share as f32,
                    day,
                    by_boat: way,
                    by_cart: cart_way,
                    by_ride: ride,
                });
            }
        }
        let door = cell_of(ctx.map, hh.home) as u32;
        let wishes = could
            .filter(|_| gain_h > 0.0)
            .map(|c| VehicleWish {
                vehicle: c.vehicle,
                at: c.bank,
                gain_h,
            })
            .into_iter()
            .chain(
                could_cart
                    .filter(|_| cart_gain_h > 0.0)
                    .map(|vehicle| VehicleWish {
                        vehicle,
                        at: door,
                        gain_h: cart_gain_h,
                    }),
            )
            .collect();
        (best, wishes)
    }

    /// Household `household` left out errand `e` on foot, as no walk reaches its seller's door
    /// today: it is wanted across the water at the near bank, if a river cuts the way, worth what
    /// it would keep of the sale, as the errand was priced with the walk a straight line at an
    /// easy pace off the trails (the ferry brief, stage 1, §6.1: the walk there and back at its
    /// margin taken off what the trip is worth).
    fn want_errand(&self, ctx: &Ctx, household: PermanentId, e: &Errand) {
        let Some(hh) = self.household(household) else {
            return;
        };
        let Some(at) = self.seller_home(e.seller, e.firm, e.market) else {
            return;
        };
        let pace = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor;
        if pace <= 0.0 {
            return;
        }
        let walk_h = f64::from((at.0 - hh.home.0).hypot(at.1 - hh.home.1)) / pace / 3600.0;
        let units = f64::from(e.units);
        let kept = units * f64::from(e.share) / units.clamp(1e-9, 1.0) * f64::from(e.home_h);
        let hours = (kept - 2.0 * walk_h * (1.0 + ctx.params.market.margin)).max(0.0);
        self.want_across_now(ctx, household, at, crate::wants::WantKind::Errand, hours);
    }

    /// The way by household `hh`'s boat to the bank nearest a seller's door at `at`, open both
    /// ways by water today (M8b slice CO): None without a boat, a bank within
    /// [`LANDING_WALK_M`] of the door, or a way there and back. Walks are at `pace`.
    fn boat_way(
        &self,
        ctx: &Ctx,
        hh: &Household,
        at: (f32, f32),
        pace: f64,
    ) -> Option<(PermanentId, BoatWay)> {
        let b = ctx.land.boats.made_of(hh.id).next()?;
        let v = ctx.catalog.vehicles.get(usize::from(b.vehicle))?;
        self.way_by_water(ctx, hh, v, b.at, at, pace)
            .map(|w| (b.id, w))
    }

    /// The way by household `hh`'s cart, standing at its door, to a seller's door at `at` and
    /// back (M8b slice CP): pulled empty there and with a full load back, by today's quickest
    /// ways for its wheels; None without a cart at the door, or a way either way.
    fn cart_way(
        &self,
        ctx: &Ctx,
        hh: &Household,
        at: (f32, f32),
    ) -> Option<(PermanentId, CartWay)> {
        let door = cell_of(ctx.map, hh.home) as u32;
        let c = ctx.land.carts.made_of(hh.id).find(|c| c.at == door)?;
        let v = ctx.catalog.vehicles.get(usize::from(c.vehicle))?;
        self.way_by_wheels(ctx, hh, v, at).map(|w| (c.id, w))
    }

    /// The way by household `hh`'s cart at its door to `at` and back, as its hours of travel and
    /// the fuel a motor cart burns on it: for tests.
    #[doc(hidden)]
    pub fn cart_way_for_tests(
        &self,
        ctx: &Ctx,
        hh: PermanentId,
        at: (f32, f32),
    ) -> Option<(f64, Option<(usize, f64)>)> {
        let x = self.household(hh)?;
        self.cart_way(ctx, x, at).map(|(_, w)| (w.travel_h, w.fuel))
    }

    /// Household `hh` burns the fuel its motor cart's trip `c` takes, as at a seller's door: for
    /// tests.
    #[doc(hidden)]
    pub fn burn_trip_fuel_for_tests(
        &mut self,
        ctx: &Ctx,
        hh: PermanentId,
        c: crate::reports::ByCart,
    ) {
        self.burn_trip_fuel(ctx, hh, c);
    }

    /// Household `hh` burns the fuel its motor cart's trip `c` takes (M11b, second part): what
    /// [`crate::params::VehicleDef::trip_fuel`] says for its travel as planned, as far as it holds
    /// it; nothing for a cart without an engine.
    fn burn_trip_fuel(&mut self, ctx: &Ctx, hh: PermanentId, c: crate::reports::ByCart) {
        let goods = &ctx.catalog.goods;
        let Some((f, kg)) = ctx
            .land
            .carts
            .list
            .iter()
            .find(|x| x.id == c.cart)
            .and_then(|x| ctx.catalog.vehicles.get(usize::from(x.vehicle)))
            .and_then(|v| v.trip_fuel(goods, f64::from(c.travel_min)))
        else {
            return;
        };
        // Its ash stays with the household (ADR-0038 §5).
        self.burn_engine_fuel(goods, hh, f, kg);
    }

    /// The way by a cart of vehicle `v` standing at household `hh`'s door, as
    /// [`Population::cart_way`] finds it; a motor cart (M11b, second part) only where `hh` holds
    /// the fuel the trip burns.
    fn way_by_wheels(
        &self,
        ctx: &Ctx,
        hh: &Household,
        v: &crate::params::VehicleDef,
        at: (f32, f32),
    ) -> Option<CartWay> {
        if v.mode != crate::params::VehicleMode::Cart {
            return None;
        }
        let walk = ctx.params.nav.tobler_ms(0.0);
        let (there, there_legs) = ctx
            .land
            .cart_way(ctx.map, &v.wheels(0.0, walk), hh.home, at)?;
        let (back, back_legs) =
            ctx.land
                .cart_way(ctx.map, &v.wheels(v.payload_kg, walk), at, hh.home)?;
        let travel_h = (there.seconds + there_legs + back.seconds + back_legs) / 3600.0;
        let fuel = v.trip_fuel(&ctx.catalog.goods, travel_h * 60.0);
        if let Some((f, kg)) = fuel
            && hh.stores.get(f).copied().unwrap_or(0.0) + 1e-9 < kg
        {
            return None;
        }
        Some(CartWay {
            travel_h,
            payload_kg: v.payload_kg,
            handling_kg_min: v.handling_kg_min,
            fuel,
        })
    }

    /// The way by a boat of vehicle `v` drawn up at bank `from` to the bank nearest a seller's
    /// door at `at`, as [`Population::boat_way`] finds it.
    fn way_by_water(
        &self,
        ctx: &Ctx,
        hh: &Household,
        v: &crate::params::VehicleDef,
        from: u32,
        at: (f32, f32),
        pace: f64,
    ) -> Option<BoatWay> {
        let hull = v.hull();
        let rivers = &ctx.land.rivers;
        let (hyd, q) = (&ctx.land.floodplain.reaches, &ctx.land.reach_discharges);
        // Where the water carries a boat today, nearest the door.
        let to = rivers.nearest_bank(at, LANDING_WALK_M, |c| {
            c != from && rivers.floats(ctx.map, c, hyd, q, hull)
        })?;
        let home_cells = rivers.boarding(ctx.map, from);
        let far_cells = rivers.boarding(ctx.map, to);
        let there = rivers.route(hyd, q, hull, &home_cells, &far_cells)?;
        let back = rivers.route(hyd, q, hull, &far_cells, &home_cells)?;
        let walk_h =
            |a: (f32, f32), z: (f32, f32)| f64::from((a.0 - z.0).hypot(a.1 - z.1)) / pace / 3600.0;
        let (home_walk_h, far_walk_h) = (
            walk_h(hh.home, rivers.centre(from)),
            walk_h(rivers.centre(to), at),
        );
        let travel_h = 2.0 * (home_walk_h + far_walk_h) + (there.seconds + back.seconds) / 3600.0;
        Some(BoatWay {
            from,
            to,
            travel_h,
            home_walk_h,
            far_walk_h,
            payload_kg: v.payload_kg,
            handling_kg_min: v.handling_kg_min,
        })
    }

    /// The trip on household `hh`'s errand, for the decision (M5b slice AQ, ADR-0019 §6): planned
    /// at its last review, and to a seller who still sells where it was reported to, the walk
    /// from the household's hearth (`reach`).
    pub(crate) fn errand_trip(
        &self,
        ctx: &Ctx,
        hh: &Household,
        reach: Option<&TravelField>,
        me: Option<PermanentId>,
    ) -> Option<TradeOption> {
        let e = self.reports.errands.get(&hh.id)?;
        let reach = reach?;
        let review_days = i64::from(ctx.params.market.review_days.max(1));
        if hh.settlement == Some(e.market) || ctx.now.day_index() - e.day >= review_days {
            return None;
        }
        // It waits on the answer to a telegram it asked by (M11c).
        if self.waits_on_telegram(ctx, hh.id, e.market) {
            return None;
        }
        let at = self.seller_home(e.seller, e.firm, e.market)?;
        // By boat (M8b slice CO): only while the boat is still drawn up where it was planned
        // from, and no other member holds it (the ferry brief §7.5); its travel as planned, half
        // of it each way.
        let (walk_min, by_boat) = match e.by_boat {
            Some(b) => {
                let boats = &ctx.land.boats;
                boats.list.iter().find(|x| {
                    x.owner == hh.id
                        && x.made()
                        && x.id == b.boat
                        && x.at == b.from
                        && !boats.held_by_another(x.id, me)
                })?;
                let rivers = &ctx.land.rivers;
                let legs = crate::decide::BoatLegs {
                    from: b.from,
                    to: b.to,
                    from_at: rivers.centre(b.from),
                    to_at: rivers.centre(b.to),
                    load_min: b.load_min.ceil().max(1.0) as u32,
                    unload_min: b.unload_min.ceil().max(1.0) as u32,
                };
                (f64::from(b.travel_min) / 2.0, Some(legs))
            }
            None => (
                f64::from(reach.seconds_to(cell_of(ctx.map, at))?) / 60.0,
                None,
            ),
        };
        // By cart (M8b slice CP): only while the cart still stands at the door; its travel as
        // planned, half of it each way.
        let (walk_min, by_cart) = match e.by_cart {
            Some(c) => {
                let door = cell_of(ctx.map, hh.home) as u32;
                ctx.land
                    .carts
                    .made_of(hh.id)
                    .find(|x| x.id == c.cart && x.at == door)?;
                let legs = crate::decide::CartLegs {
                    load_min: c.load_min.ceil().max(1.0) as u32,
                    unload_min: c.unload_min.ceil().max(1.0) as u32,
                };
                (f64::from(c.travel_min) / 2.0, Some(legs))
            }
            None => (walk_min, None),
        };
        // By a road line (M11b, third part): only while the line still runs; its travel as
        // planned, half of it each way.
        let (walk_min, by_ride) = match e.by_ride {
            Some(r) => {
                let pace = ctx.params.nav.tobler_ms(0.0);
                let (line, legs, _, _) = self.road_legs(ctx, hh, e.market, at, pace)?;
                if line != r.line {
                    return None;
                }
                (f64::from(r.travel_min) / 2.0, Some(legs))
            }
            None => (walk_min, None),
        };
        Some(TradeOption {
            seller: e.seller,
            firm: e.firm,
            walk_min,
            at,
            good: usize::from(e.good),
            worth: TradeWorth::Sale {
                share: f64::from(e.share),
            },
            loads: 1,
            by_boat,
            by_cart,
            by_ride,
        })
    }

    /// What a buyer of household `hh`, with its `stores`, on its errand to the door of `seller`,
    /// buys there to sell at home (M5b slice AQ, ADR-0019 §6): the good it came for on the terms
    /// that cost it least, as much as it meant to, the seller offers, it can pay out of what it
    /// can spare and one person carries, so long as a unit still costs it less, with its usual
    /// margin, than it expects one to fetch at home (the walk is behind it). Or why it bought
    /// nothing. None if it is on no errand to this seller.
    fn resale_at(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        seller: PermanentId,
    ) -> Option<Result<Deal, Missed>> {
        let e = *self
            .reports
            .errands
            .get(&hh.id)
            .filter(|e| e.seller == seller)?;
        let (params, goods) = (ctx.params, &ctx.catalog.goods);
        let g = usize::from(e.good);
        let d = goods.get(g)?;
        let (offers, at) = if e.firm {
            let f = self.firm(seller)?;
            (f.offers.as_slice(), self.household(f.owner)?.home)
        } else {
            let x = self.household(seller)?;
            (x.offers.as_slice(), x.home)
        };
        let tool = d.tool.is_some();
        let least = if tool { MIN_OFFER_TOOL } else { MIN_OFFER_KG };
        // A boat's or cart's load on an errand by boat or cart (M8b slices CO and CP), a hand
        // load otherwise.
        let vehicle = e
            .by_boat
            .and_then(|b| ctx.land.boats.list.iter().find(|x| x.id == b.boat))
            .or_else(|| {
                e.by_cart
                    .and_then(|c| ctx.land.carts.list.iter().find(|x| x.id == c.cart))
            });
        let carry = vehicle
            .and_then(|b| ctx.catalog.vehicles.get(usize::from(b.vehicle)))
            .map_or(params.household.carry_kg, |v| v.payload_kg);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
        let mut found = false;
        let mut payable = false;
        let mut best: Option<Deal> = None;
        let mut known: Option<(Vec<Option<f64>>, Holding)> = None;
        for o in offers
            .iter()
            .filter(|o| o.good == e.good && f64::from(o.units) + 1e-6 >= least)
        {
            found = true;
            let p = usize::from(o.payment);
            let (Some(pd), price) = (goods.get(p), f64::from(o.price)) else {
                continue;
            };
            if price.is_nan() || price <= 0.0 {
                continue;
            }
            let (costs, holding) = known.get_or_insert_with(|| {
                (self.own_costs_of(ctx, hh), self.holding_of(ctx, hh, stores))
            });
            let spare = held(p) - holding.keep.get(p).copied().unwrap_or(0.0);
            let mut units = f64::from(e.units)
                .min(f64::from(o.units))
                .min(spare / price);
            if !tool {
                units = units.min(carry);
            } else if loads_of(price * self.unit_kg(ctx, p, Some(hh.id)), carry) > 1 {
                continue;
            }
            units = units.min(one_load(carry, price, self.unit_kg(ctx, p, Some(hh.id))));
            if units.is_nan()
                || units < least
                || (pd.tool.is_some() && units * price < MIN_OFFER_TOOL)
            {
                continue;
            }
            payable = true;
            let Some(pay_cost) = costs.get(p).copied().flatten() else {
                continue;
            };
            let pay_h = price * pay_cost * holding.want.get(p).copied().unwrap_or(0.0);
            if pay_h * (1.0 + params.market.margin) >= f64::from(e.home_h) {
                continue;
            }
            let gain = units * (f64::from(e.home_h) - pay_h);
            if best.is_none_or(|b| gain > b.saving_h + 1e-9) {
                best = Some(Deal {
                    seller,
                    firm: e.firm,
                    at,
                    walk_min: 0.0,
                    good: g,
                    units,
                    payment: p,
                    paid: price * units,
                    loads: 1,
                    ask_h: f64::from(o.ask_h),
                    saving_h: gain,
                    worth: TradeWorth::Sale {
                        share: f64::from(e.share),
                    },
                });
            }
        }
        Some(match best {
            Some(d) => Ok(d),
            None if !found => Err(Missed::SoldOut),
            None if payable => Err(Missed::Terms),
            None => Err(Missed::Payment),
        })
    }

    /// For each tool household `hh` does not need itself: how much it is worth making to sell, 0–1
    /// (research 08-04 §1.2: produce for funded demand, not for sales already made). Others in
    /// its settlement want it: they found nobody offering it, or it sold lately and nobody offers
    /// any now; and what they would give for one (what those who found none would have given,
    /// or what one fetched lately) is more than the household's own cost and margin. It is
    /// worth the share of that the household keeps, times how much of it is wanted (up to one
    /// tool). Nothing while the household, or its workshop, still holds one to sell. `known` is
    /// what the decision asking already knew of the household (its own costs and capped tool
    /// wants), so neither is worked out again (an exact cut, ADR-0028 §1).
    pub(crate) fn for_sale(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        tool_need: &[f64],
        known: Known<'_>,
    ) -> Vec<f64> {
        let goods = &ctx.catalog.goods;
        let mut out = vec![0.0; goods.len()];
        let Some(settlement) = hh.settlement else {
            return out;
        };
        let Some(market) = self.market(settlement) else {
            return out;
        };
        // What is wanted of each tool: wants nobody met, and what sold lately when none is on
        // offer now.
        let on_offer = |t: usize| {
            self.households_in(settlement)
                .flat_map(|x| x.offers.iter())
                .chain(
                    self.open_firms()
                        .filter(|f| f.settlement == Some(settlement))
                        .flat_map(|f| f.offers.iter()),
                )
                .any(|o| usize::from(o.good) == t)
        };
        // A tool that serves for another answers the demand for that one (M7d slice CE).
        let wanted: Vec<(usize, f64, f64)> = goods
            .iter()
            .enumerate()
            .filter(|(t, d)| {
                d.tool.is_some()
                    && tool_need
                        .get(make::served(goods, *t))
                        .copied()
                        .unwrap_or(0.0)
                        <= 0.0
            })
            .filter_map(|(t, _)| {
                let u = make::served(goods, t);
                let unmet = market.unmet.get(u).copied().unwrap_or(0.0);
                let sold = market.sold.get(t).copied().unwrap_or(0.0);
                let (units, worth) = match market.unmet_worth(u) {
                    Some(worth) => (unmet, worth),
                    None if sold > 0.1 && !on_offer(t) => (sold, market.price_h(t)?),
                    None => return None,
                };
                Some((t, units, worth))
            })
            .collect();
        if wanted.is_empty() {
            return out;
        }
        let costs = known.costs.get_or_init(|| self.own_costs_of(ctx, hh));
        let holding = self.holding_known(ctx, hh, stores, known);
        debug_assert!(*costs == self.own_costs_of(ctx, hh));
        debug_assert!(holding.keep == self.holding_of(ctx, hh, stores).keep);
        let margin = ctx.params.market.margin;
        for (t, units, worth) in wanted {
            let Some(cost) = costs[t] else {
                continue;
            };
            // What it holds beyond its keep, its workshop's stock included.
            let spare = stores.get(t).copied().unwrap_or(0.0) - holding.keep[t]
                + self.workshop_stock(hh, t);
            if spare >= 1.0 {
                continue;
            }
            let share = 1.0 - cost * (1.0 + margin) / worth.max(1e-9);
            if share > 0.0 {
                out[t] = share * units.min(1.0);
            }
        }
        out
    }

    pub(super) fn household_mut_by_id(&mut self, id: PermanentId) -> Option<&mut Household> {
        let hd = *self.hh_index.get(&id)?;
        self.households.get_mut(hd)
    }
}

/// Food a household with `stores` is short of, kcal, and what it keeps of food, kcal: what it
/// keeps (`keep`, by good) less what it has, by energy.
/// Whether good `g` is made by a recipe whose technique the household `knows`, of inputs it
/// `gets` (holds or knows where to find) or makes so in turn, up to `depth` steps further back.
fn makes(
    catalog: &crate::params::Catalog,
    knows: &dyn Fn(usize) -> bool,
    gets: &dyn Fn(usize, f64) -> bool,
    g: usize,
    depth: u32,
) -> bool {
    catalog.recipes.iter().any(|m| {
        m.outputs.iter().any(|&(o, a)| o == g && a > 0.0)
            && m.technique.is_none_or(knows)
            && m.inputs.iter().all(|&(i, a)| {
                gets(i, a) || (depth > 0 && makes(catalog, knows, gets, i, depth - 1))
            })
    })
}

/// What a household short of a tool or a store must bring or make toward it, by good (M7d slice
/// CE): how much it is short of each material, whether the tool is one its work waits on, and
/// what each material it makes itself is for.
pub(super) struct MaterialWants<'a> {
    pub need: &'a mut Vec<f64>,
    pub blocked: &'a mut Vec<bool>,
    pub made_for: &'a mut Vec<Option<(usize, f64)>>,
    /// The most any one thing each good is wanted for counts for, 0–1: 1 for a tool or a store,
    /// and for a good that meets a want the share of its worth it leaves (slice B05).
    pub share: &'a mut Vec<f64>,
    /// What the one this is asked for counts for.
    pub counts: f64,
    /// Whether each good is wanted as what a material is made of (ore for a metal), not as one
    /// of a tool's own materials (M11d: what a household goes prospecting for).
    pub raw: &'a mut Vec<bool>,
    /// Kilograms of each fuel beyond its hearth's keep that a material it makes is made of (wood
    /// for charcoal), which gathering it is weighed toward (M11d, sixth part).
    pub fuel: &'a mut Vec<f64>,
    /// What it holds of a good beyond its hearth's keep.
    pub beyond_hearth: &'a dyn Fn(usize) -> f64,
    /// The catalogue's makers, and what its ways are weighed by ([`way_to_material`]).
    pub lookup: &'a make::Lookup<'a>,
    pub weigh: &'a dyn make::Weigh,
}

impl MaterialWants<'_> {
    /// `amount` of good `g` toward tool or store `t`, needed `need` (its work waiting on it if
    /// `blocked`): what it is short of beyond what it holds (`held`), and, where it makes that
    /// itself by the way it would ([`way_to_material`]), what that is made of in turn, `depth`
    /// steps on.
    pub(super) fn toward(
        &mut self,
        catalog: &crate::params::Catalog,
        held: &dyn Fn(usize) -> f64,
        (t, need, blocked): (usize, f64, bool),
        (g, amount): (usize, f64),
        depth: u32,
    ) {
        let short = (amount - held(g)).max(0.0);
        if let Some(m) = self.need.get_mut(g) {
            *m += short;
        }
        if blocked && let Some(b) = self.blocked.get_mut(g) {
            *b = true;
        }
        if short > 0.0 {
            self.counted(g);
        }
        if depth == 0 {
            return;
        }
        // A material it makes itself, and what that is made of.
        let Some((made, per_unit)) = (short > 0.0)
            .then(|| way_to_material(catalog, self.lookup, (g, short), self.weigh))
            .flatten()
        else {
            return;
        };
        if per_unit <= 0.0 {
            return;
        }
        // Of two things it would go into, the one needed more (the later where as much).
        if let Some(f) = self.made_for.get_mut(g)
            && f.is_none_or(|(_, n)| need >= n)
        {
            *f = Some((t, need));
        }
        let units = short / per_unit;
        for (i, a) in made_of(&catalog.recipes[made], units) {
            if let Some(r) = self.raw.get_mut(i) {
                *r = true;
            }
            if catalog
                .goods
                .get(i)
                .is_some_and(|d| d.purpose == GoodUse::Fuel)
                && let Some(f) = self.fuel.get_mut(i)
            {
                let more = (a - (self.beyond_hearth)(i)).max(0.0);
                *f += more;
                if more > 0.0 {
                    self.counted(i);
                }
            }
            self.toward(catalog, held, (t, need, blocked), (i, a), depth - 1);
        }
    }

    /// Good `g` is wanted for this: it counts for the most of all it is wanted for.
    fn counted(&mut self, g: usize) {
        if let Some(s) = self.share.get_mut(g) {
            *s = s.max(self.counts);
        }
    }
}

/// The recipe, by index, a household makes `amount` of good `g` by toward a tool, and what a unit
/// of it gives: of the recipes that make it which it can work, the one that costs it the fewest of
/// its own hours, among those whose tools it has at hand if any are ([`make::cheapest`]).
pub(super) fn way_to_material(
    catalog: &Catalog,
    lookup: &make::Lookup<'_>,
    (g, amount): (usize, f64),
    weigh: &dyn make::Weigh,
) -> Option<(usize, f64)> {
    let ways: Vec<usize> = lookup
        .makers(g)
        .iter()
        .copied()
        .filter(|&r| weigh.can_work(r))
        .collect();
    let r = make::cheapest(&ways, &|r| weigh.at_hand(r), &|r| weigh.hours(r, g, amount))?;
    let per = catalog.recipes[r].outputs.iter().find(|&&(o, _)| o == g)?.1;
    Some((r, per))
}

/// What `units` of recipe `r` are made of, by good: its inputs for each unit, and its session
/// inputs (the firing's wood) for as many sessions as its most a session takes to make them
/// (M11d, sixth part).
fn made_of(r: &RecipeDef, units: f64) -> impl Iterator<Item = (usize, f64)> + '_ {
    let sessions = if r.max_units > 0.0 {
        (units / r.max_units).ceil().max(1.0)
    } else {
        1.0
    };
    r.inputs.iter().map(move |&(i, a)| (i, a * units)).chain(
        r.session_inputs
            .iter()
            .map(move |&(i, a)| (i, a * sessions)),
    )
}

/// Kilograms of fuel `g` a household's hearth keeps, burning `fuel_day` kilograms of the first
/// fuel a day: its days of that by the fuel's heat, if the hearth would burn it (no technique, or
/// one it `knows`); 0 for anything else (M10a slice DS).
pub(super) fn hearth_keep(
    params: &PeopleParams,
    goods: &[GoodDef],
    g: usize,
    fuel_day: f64,
    knows: &dyn Fn(usize) -> bool,
) -> f64 {
    match goods.get(g) {
        Some(d)
            if d.purpose == GoodUse::Fuel && d.fuel.and_then(|f| f.technique).is_none_or(knows) =>
        {
            params.household.fuel_target_days * fuel_day / crate::params::fuel_ratio(goods, g)
        }
        _ => 0.0,
    }
}

/// How many steps back from a tool a household that lacks it keeps what it is made of: the tool's
/// materials, what those are made of, and so on (bar from bloom, bloom from ore and charcoal,
/// charcoal from wood), as far as it is short at each step and knows a way to make it.
pub(super) const MATERIAL_DEPTH: u32 = 3;

/// Keeps `amount` of good `g` toward a tool household lacks, and, `depth` steps on, what it makes
/// that of as far as it is short of it (`held`), by the way it would ([`way_to_material`]).
fn keep_made_of(
    catalog: &crate::params::Catalog,
    lookup: &make::Lookup<'_>,
    held: &dyn Fn(usize) -> f64,
    weigh: &dyn make::Weigh,
    keep: &mut [f64],
    (g, amount): (usize, f64),
    depth: u32,
) {
    if let Some(k) = keep.get_mut(g) {
        *k += amount;
    }
    if depth == 0 {
        return;
    }
    let short = (amount - held(g)).max(0.0);
    let made = (short > 0.0)
        .then(|| way_to_material(catalog, lookup, (g, short), weigh))
        .flatten();
    if let Some((m, per_unit)) = made {
        for (i, a) in made_of(&catalog.recipes[m], short / per_unit) {
            keep_made_of(catalog, lookup, held, weigh, keep, (i, a), depth - 1);
        }
    }
}

/// The food a household holding `holding` is short of, and the food it keeps, kilocalories:
/// what it keeps to see it to its next harvest and its margin ([`Holding::food_keep`]) less what
/// it holds, by energy. (Read until 2026-12-05 against what it keeps back of each food it holds,
/// never more than it holds, so no household was ever short: a hungry buyer leaned nothing on
/// what it would give for food, and every offer of food was closed to it.)
pub(super) fn food_short(goods: &[GoodDef], holding: &Holding, stores: &[f64]) -> (f64, f64) {
    let food = stock_kcal(stores, goods);
    let food_keep = holding.food_keep;
    ((food_keep - food).max(0.0), food_keep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ask_moves_toward_its_anchor_by_at_most_the_largest_change() {
        // Far below the anchor: up by the cap.
        let up = reviewed_ask(1.0, 2.0, false, false, 0.05);
        assert!((up - 0.05f64.exp()).abs() < 1e-12);
        // Close to it: half the way, in logs.
        let near = reviewed_ask(1.0, 1.04, false, false, 0.05);
        assert!((near - 1.04f64.sqrt()).abs() < 1e-12);
        // At the anchor, demand nobody met raises it and an unsold offer lowers it.
        assert!(reviewed_ask(1.0, 1.0, true, false, 0.05) > 1.0);
        assert!(reviewed_ask(1.0, 1.0, false, true, 0.05) < 1.0);
        assert_eq!(reviewed_ask(1.0, 1.0, true, true, 0.05), 1.0);
    }

    #[test]
    fn a_seller_asks_less_for_food_the_more_of_it_it_can_spare() {
        // Nothing to spare beyond its needs: its cost and margin.
        assert_eq!(stock_anchor(2.0, 0.0, 0.5), 2.0);
        // Half a year's need to spare, and a whole year's: lower, and lower still...
        let half = stock_anchor(2.0, 0.5, 0.5);
        let year = stock_anchor(2.0, 1.0, 0.5);
        assert!((half - 2.0 * (-0.25f64).exp()).abs() < 1e-12);
        assert!((year - 2.0 * (-0.5f64).exp()).abs() < 1e-12);
        // ...but no lower for more than a year's.
        assert_eq!(stock_anchor(2.0, 3.0, 0.5), year);
        assert_eq!(stock_anchor(2.0, -1.0, 0.5), 2.0);
        // With no response, the stock does not move it.
        assert_eq!(stock_anchor(2.0, 1.0, 0.0), 2.0);
    }
}
