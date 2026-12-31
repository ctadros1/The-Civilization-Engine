//! What a payment weighs, and readings of what the posting of terms left out for its weight.
//! The readings stand apart from the world: counters and questions, never saved, that no life
//! asks.

use std::collections::BTreeMap;

use civ_core::PermanentId;

use super::market::{Holding, MIN_OFFER_KG, MIN_OFFER_TOOL};
use super::{Ctx, Population, cell_of, stores_now};
use crate::market::Offer;
use crate::params::{Behavior, GoodDef};
use crate::person::{Household, Person, Step};
use crate::{decide, make};

/// What was sold of a good for one payment good.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sold {
    pub deals: u64,
    pub units: f64,
    /// Units of the payment good, and what they weighed, kilograms.
    pub paid: f64,
    pub paid_kg: f64,
    /// Loads it was carried to the seller's door in.
    pub loads: u64,
}

/// One good a seller takes in payment, and what it is worth to it: whole while it is short of it,
/// and as it holds more than it keeps, what it keeps over what it holds, as its wants have it
/// ([`Holding::want`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Taken {
    pub good: usize,
    /// What the next unit is worth to it, hours.
    pub value_h: f64,
    /// What a unit is worth while it is short of it, hours.
    whole_h: f64,
    /// What it holds and what it keeps; it keeps without end what it takes to pass on.
    held: f64,
    keep: f64,
}

impl Taken {
    /// Good `good` a unit of which costs its taker `whole_h` hours and is wanted by `want`, of
    /// which it holds `held` and keeps `keep`: without end what it takes to pass on.
    pub fn new(good: usize, (whole_h, want): (f64, f64), (held, keep): (f64, f64)) -> Self {
        Taken {
            good,
            value_h: whole_h * want,
            whole_h,
            held,
            keep,
        }
    }

    /// What it is short of.
    fn short(&self) -> f64 {
        (self.keep - self.held).max(0.0)
    }

    /// The amount of it worth `hours` to its taker, by what each unit of it is worth in turn.
    pub fn amount_worth(&self, hours: f64) -> f64 {
        let first = hours / self.value_h;
        if first <= self.short() {
            return first;
        }
        // Past the keep the next unit is worth `whole_h x keep / held`: summed, a logarithm.
        let past = hours / self.whole_h - self.short();
        self.short() + self.keep.max(self.held) * ((past / self.keep).exp() - 1.0)
    }

    /// What `amount` of it is worth to its taker, hours: [`Self::amount_worth`] the other way.
    pub fn worth_of(&self, amount: f64) -> f64 {
        let short = self.short();
        if amount <= short {
            return amount * self.value_h;
        }
        let past = (amount - short) / self.keep.max(self.held);
        self.whole_h * (short + self.keep * past.ln_1p())
    }

    /// The price in it of a good its taker asks `ask` hours a unit for, sold `lot` units at a time.
    pub fn price(&self, ask: f64, lot: f64) -> f64 {
        let first = ask / self.value_h;
        if first * lot <= self.short() {
            first
        } else {
            self.amount_worth(ask * lot) / lot
        }
    }

    /// The price in it of such a good where `paid` of it is what a lot goes for.
    pub fn price_paid(&self, ask: f64, paid: f64) -> f64 {
        if paid <= self.short() {
            ask / self.value_h
        } else {
            paid * ask / self.worth_of(paid)
        }
    }

    /// Whether its taker, once it has `amount` more, still wants it by `accept` or more.
    pub fn still_wanted_with(&self, amount: f64, accept: f64) -> bool {
        self.keep.is_infinite() || self.keep >= accept * (self.held + amount) - 1e-9
    }
}

/// The most loads of a payment one trip is weighed for. A person's place among the steps of what
/// they do is counted in a byte: so many walks there and back, each crossing a river, are
/// `(2 × 40 + 2) × 3 = 246` steps.
pub(super) const MOST_LOADS: u32 = 40;

/// The trip a purchase is weighed with: the walk to a seller's door, and how much of a payment
/// goes there.
#[derive(Clone, Copy)]
pub(crate) struct Trip<'a> {
    /// Minutes one way to where a seller lives; none where no walk leads there.
    pub walk_min: &'a dyn Fn((f32, f32)) -> Option<f64>,
    /// The loads the payment may be carried in.
    pub loads: u32,
    /// Minutes of light for the walks of a payment of more than one load.
    pub light_min: f64,
}

/// Every walk behind the buyer.
fn walked(_: (f32, f32)) -> Option<f64> {
    Some(0.0)
}

/// No walk but the one a seller's terms came with.
fn as_reported(_: (f32, f32)) -> Option<f64> {
    None
}

impl Trip<'static> {
    /// To another settlement, by the walk each seller's terms came with: one load, as no second
    /// goes there and back in a day.
    pub(super) const ONE_LOAD: Self = Trip {
        walk_min: &as_reported,
        loads: 1,
        light_min: 0.0,
    };

    /// None: at the seller's door, with `loads` carried there.
    pub(super) fn at_the_door(loads: u32) -> Self {
        Trip {
            walk_min: &walked,
            loads,
            light_min: f64::INFINITY,
        }
    }
}

/// What reviews of offers posted, what they left out because of what a payment weighs, and what
/// was sold, since the program began: a counter, never saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TermsWeighed {
    /// Goods put up for offer: one for each good at each review, a workshop's too.
    pub offered: u64,
    /// Rows posted, and those of them whose least lot costs more than one load.
    pub rows: u64,
    pub heavy: u64,
    /// Rows left out because the payment for the least lot is more than one person carries, by
    /// good and payment good. Only those that had a place among the seller's rows.
    pub refused: BTreeMap<(u16, u16), u64>,
    /// Rows of more than one load that found no place left among the seller's few, by good and
    /// payment good.
    pub no_place: BTreeMap<(u16, u16), u64>,
    /// Goods put up for offer and left with no row at all, by good.
    pub no_row: BTreeMap<u16, u64>,
    /// Of those, the ones that had a row left out for its weight.
    pub no_row_by_weight: BTreeMap<u16, u64>,
    /// Purchases settled at a seller's door, by good and payment good.
    pub sold: BTreeMap<(u16, u16), Sold>,
}

impl TermsWeighed {
    /// `good` was put up for offer: `rows` posted for it and the `heavy` of them, the rows of
    /// `refused` payment goods left out for their weight, and those of `no_place` that the others
    /// left no room for.
    pub(super) fn note(
        &mut self,
        good: usize,
        (rows, heavy): (usize, usize),
        refused: &[usize],
        no_place: &[usize],
    ) {
        let g = good as u16;
        self.offered += 1;
        self.rows += rows as u64;
        self.heavy += heavy as u64;
        for &p in refused {
            *self.refused.entry((g, p as u16)).or_default() += 1;
        }
        for &p in no_place {
            *self.no_place.entry((g, p as u16)).or_default() += 1;
        }
        if rows == 0 {
            *self.no_row.entry(g).or_default() += 1;
            if !refused.is_empty() {
                *self.no_row_by_weight.entry(g).or_default() += 1;
            }
        }
    }

    /// Adds what `other` counted.
    pub(super) fn add(&mut self, other: &TermsWeighed) {
        self.offered += other.offered;
        self.rows += other.rows;
        self.heavy += other.heavy;
        for (into, from) in [
            (&mut self.refused, &other.refused),
            (&mut self.no_place, &other.no_place),
        ] {
            for (&k, &n) in from {
                *into.entry(k).or_default() += n;
            }
        }
        for (into, from) in [
            (&mut self.no_row, &other.no_row),
            (&mut self.no_row_by_weight, &other.no_row_by_weight),
        ] {
            for (&k, &n) in from {
                *into.entry(k).or_default() += n;
            }
        }
    }

    /// `units` of `good` were sold for `paid` of `payment`, which weighed `paid_kg` and was
    /// carried in `loads`.
    pub(super) fn note_sale(
        &mut self,
        (good, units): (usize, f64),
        (payment, paid): (usize, f64),
        (paid_kg, loads): (f64, u32),
    ) {
        let key = (good as u16, payment as u16);
        let sold = self.sold.entry(key).or_default();
        sold.deals += 1;
        sold.units += units;
        sold.paid += paid;
        sold.paid_kg += paid_kg;
        sold.loads += u64::from(loads);
    }

    /// What was sold of `good`, for whatever was paid.
    pub fn sold_of(&self, good: usize) -> Sold {
        let mut all = Sold::default();
        for (_, s) in self
            .sold
            .iter()
            .filter(|((g, _), _)| usize::from(*g) == good)
        {
            all.deals += s.deals;
            all.units += s.units;
            all.paid += s.paid;
            all.paid_kg += s.paid_kg;
            all.loads += s.loads;
        }
        all
    }

    /// Every row left out for its weight.
    pub fn refused_rows(&self) -> u64 {
        self.refused.values().sum()
    }

    /// The count in words, a line each: the whole, the rows left out by good and payment good, the
    /// goods left with no row, and what was sold.
    pub fn lines(&self, goods: &[GoodDef]) -> Vec<String> {
        let name = |g: u16| goods.get(usize::from(g)).map_or("?", |d| d.id.as_str());
        let mut out = vec![format!(
            "goods put up {}, rows posted {}, {} of them over one load, rows refused for weight {}",
            self.offered,
            self.rows,
            self.heavy,
            self.refused_rows()
        )];
        for (&(g, p), n) in &self.refused {
            out.push(format!("refused {n}: {} for {}", name(g), name(p)));
        }
        for (&(g, p), n) in &self.no_place {
            out.push(format!("no place {n}: {} for {}", name(g), name(p)));
        }
        for (g, n) in &self.no_row {
            let heavy = self.no_row_by_weight.get(g).copied().unwrap_or(0);
            out.push(format!(
                "no row {n}: {}, {heavy} of them with a row refused for weight",
                name(*g)
            ));
        }
        for (&(g, p), s) in &self.sold {
            out.push(format!(
                "sold {}: {:.2} of {} for {:.2} of {}, {:.1} kg",
                s.deals,
                s.units,
                name(g),
                s.paid,
                name(p),
                s.paid_kg
            ));
        }
        out
    }
}

/// What a family could pay with, and what it would take: a reading.
#[derive(Clone, Debug, PartialEq)]
pub struct FamilyMeans {
    pub household: PermanentId,
    /// What it holds of the payment good beyond what it keeps, its own unit.
    pub spare: f64,
    /// How much more of it the family wants, 0 to 1; a seller takes a good it wants by
    /// `market.accept_want` or more.
    pub want: f64,
    /// Somebody in it knows the technique asked about.
    pub knows: bool,
}

/// The families of a settlement, by how far each comes toward buying a good from a neighbour: each
/// count is of those of the count before. A reading, worked out alike whether or not any terms are
/// posted, from what each holds, keeps and wants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chances {
    /// Lacks one, and it is worth something to them.
    pub wanting: u32,
    /// A neighbour, or a neighbour's workshop, has one beyond its keep.
    pub offered: u32,
    /// They have enough to spare of something that seller takes, at what one costs it and its
    /// margin.
    pub payable: u32,
    /// It is worth more to them than the payment and every walk its weight asks: a chance.
    pub worth_it: u32,
}

impl Chances {
    /// Adds what `other` counted.
    pub fn add(&mut self, other: Chances) {
        self.wanting += other.wanting;
        self.offered += other.offered;
        self.payable += other.payable;
        self.worth_it += other.worth_it;
    }
}

/// One who could sell: its id, whose home it is at, how much it has to sell and what it takes, by
/// payment good and hours a unit.
struct CouldSell {
    owner: PermanentId,
    at: (f32, f32),
    units: f64,
    ask_h: f64,
    takes: Vec<Taken>,
}

impl Population {
    /// Kilograms a unit of good `p` weighs as a payment from the hands of `payer`, or from anybody's
    /// where none is named. A good is counted in kilograms; a tool or a vessel by the piece, which
    /// weighs what goes into one ([`crate::params::Catalog::piece_kg`]); a note is a slip of paper (0); and a coin in pieces, by what
    /// its mint struck: the heaviest `payer` holds, else the newest issue's, else what a law to
    /// strike it says.
    pub(super) fn unit_kg(&self, ctx: &Ctx, p: usize, payer: Option<PermanentId>) -> f64 {
        let Some(d) = ctx.catalog.goods.get(p) else {
            return 1.0;
        };
        if d.tool.is_some() || d.store.is_some() {
            return ctx.catalog.piece_kg.get(p).copied().unwrap_or(0.0);
        }
        match &d.money {
            Some(m) if m.note => 0.0,
            Some(m) if m.coin => self.piece_kg(ctx, p, payer),
            _ => 1.0,
        }
    }

    /// Kilograms a piece of coin `p` weighs ([`Self::unit_kg`]).
    fn piece_kg(&self, ctx: &Ctx, p: usize, payer: Option<PermanentId>) -> f64 {
        let coinage = &self.order.coinage;
        let held = payer.and_then(|h| coinage.purse(h)).and_then(|purse| {
            purse
                .counts
                .iter()
                .filter_map(|&(i, _)| coinage.cohort(i))
                .map(|c| f64::from(c.mass_g))
                .reduce(f64::max)
        });
        let struck = || coinage.cohorts.last().map(|c| f64::from(c.mass_g));
        let by_law = || {
            let catalog = ctx.catalog;
            catalog
                .policies
                .iter()
                .filter_map(|x| x.mint.as_ref())
                .filter(|m| {
                    let recipe = catalog.recipes.get(m.recipe);
                    recipe.is_some_and(|r| r.outputs.iter().any(|&(g, _)| g == p))
                })
                .map(|m| f64::from(m.mass_g))
                .reduce(f64::max)
        };
        // Coin nobody struck and no law speaks of is taken as any good is, by the kilogram.
        held.or_else(struck)
            .or_else(by_law)
            .map_or(1.0, |g| g / 1000.0)
    }

    /// Whether `q` is on the way with a payment of several loads, or trading with it: the trade
    /// is still to come among the steps of what they do.
    pub(super) fn carries_loads(&self, ctx: &Ctx, q: &Person) -> bool {
        let trading = ctx
            .catalog
            .activities
            .get(usize::from(q.act.def))
            .is_some_and(|a| a.behavior == Behavior::Trade);
        let mut to_come = q.act.steps.iter().skip(usize::from(q.act.step));
        trading
            && to_come.any(|s| matches!(s, Step::Work { .. }))
            && decide::loads_carried(&q.act.steps) > 1
    }

    /// What each household of the world has of good `p` beyond its keep and how much more of it it
    /// wants, and whether anybody in it knows technique `technique`: a reading.
    pub fn means_of_families(
        &self,
        ctx: &Ctx,
        p: usize,
        technique: Option<usize>,
    ) -> Vec<FamilyMeans> {
        let of = |hh: &Household| {
            let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
            let holding = self.holding_of(ctx, hh, &stores);
            let at = |of: &[f64]| of.get(p).copied().unwrap_or(0.0);
            FamilyMeans {
                household: hh.id,
                spare: (at(&stores) - at(&holding.keep)).max(0.0),
                want: at(&holding.want),
                knows: technique.is_some_and(|t| self.household_knows(&hh.members, t)),
            }
        };
        self.households
            .iter()
            .map(|(_, hh)| hh)
            .filter(|hh| hh.settlement.is_some() && !hh.members.is_empty())
            .map(of)
            .collect()
    }

    /// How far the families of every settlement come toward buying good `g`, a tool or a good that
    /// meets a want, from a neighbour today ([`Chances`]): a reading, asked at a day's end. Asks of
    /// goods on offer are their sellers' own costs and margin, and not the terms posted, so a world
    /// that posts none is read as one that does.
    pub fn chances_of(&self, ctx: &Ctx, g: usize) -> Chances {
        let mut homes: BTreeMap<PermanentId, Vec<&Household>> = BTreeMap::new();
        for (_, hh) in self.households.iter() {
            if let Some(s) = hh.settlement.filter(|_| !hh.members.is_empty()) {
                homes.entry(s).or_default().push(hh);
            }
        }
        let mut sum = Chances::default();
        for (s, homes) in homes {
            let sellers = self.could_sell(ctx, s, &homes, g);
            for hh in homes {
                sum.add(self.chance_for(ctx, hh, &sellers, g));
            }
        }
        sum
    }

    /// Who of settlement `s`, whose households are `homes`, has one of `g` beyond its keep.
    fn could_sell(
        &self,
        ctx: &Ctx,
        s: PermanentId,
        homes: &[&Household],
        g: usize,
    ) -> Vec<CouldSell> {
        let goods = &ctx.catalog.goods;
        let margin = 1.0 + ctx.params.market.margin;
        let least = match goods.get(g) {
            Some(d) if d.tool.is_some() => MIN_OFFER_TOOL,
            Some(_) => MIN_OFFER_KG,
            None => return Vec::new(),
        };
        let mut out = Vec::new();
        for &hh in homes {
            let stores = stores_now(hh, ctx.now, ctx.params, goods);
            let holding = self.holding_of(ctx, hh, &stores);
            let at = |of: &[f64]| of.get(g).copied().unwrap_or(0.0);
            let spare = at(&stores) - at(&holding.keep);
            // What stands in its workshops for sale, less what its owners lack of it themselves.
            let shops: f64 = self
                .open_firms()
                .filter(|f| f.owner == hh.id && f.lines.iter().any(|&l| usize::from(l) == g))
                .map(|f| at(&f.stores))
                .sum();
            let units = if shops > 0.0 {
                shops + spare.min(0.0)
            } else {
                spare
            };
            if units < least {
                continue;
            }
            let own = self.own_costs_of(ctx, hh);
            let costs = self.pay_costs(ctx, hh, &stores, own);
            let Some(cost) = costs.get(g).copied().flatten() else {
                continue;
            };
            out.push(CouldSell {
                owner: hh.id,
                at: hh.home,
                units,
                ask_h: cost * margin,
                takes: self.what_it_takes(ctx, (hh.id, s), &costs, &holding),
            });
        }
        out
    }

    /// How far household `hh` comes toward buying one of `g` of `sellers`.
    fn chance_for(&self, ctx: &Ctx, hh: &Household, sellers: &[CouldSell], g: usize) -> Chances {
        let goods = &ctx.catalog.goods;
        let mut out = Chances::default();
        let stores = stores_now(hh, ctx.now, ctx.params, goods);
        let held = |x: usize| stores.get(x).copied().unwrap_or(0.0).max(0.0);
        let holding = self.holding_of(ctx, hh, &stores);
        let keep = |x: usize| holding.keep.get(x).copied().unwrap_or(0.0);
        // What it lacks of it, as a buyer reckons it (`best_deal_among`).
        let have: f64 = make::serving(goods, make::served(goods, g)).map(held).sum();
        let need = make::tool_need((keep(g) - make::SPARE_TOOL).max(0.0), have);
        if need <= 0.0 {
            return out;
        }
        let costs = self.own_costs_of(ctx, hh);
        let own = costs.get(g).copied().flatten();
        // One it could neither make nor say the worth of is worth a day's work, as a buyer has it.
        let worth = self.most_for(ctx, hh, &stores, g, own).unwrap_or(24.0);
        if worth <= 0.0 {
            return out;
        }
        out.wanting = 1;
        let carry = ctx.params.household.carry_kg.max(1e-9);
        let reach = self.homes.get(&hh.id).map(|f| &f.reach);
        for s in sellers.iter().filter(|s| s.owner != hh.id) {
            out.offered = 1;
            let units = s.units.min(1.0);
            let walk_h = reach
                .and_then(|r| r.seconds_to(cell_of(ctx.map, s.at)))
                .map(|x| f64::from(x) / 3600.0);
            for t in &s.takes {
                let p = t.good;
                let paid = t.amount_worth(s.ask_h * units);
                let whole = goods.get(p).is_none_or(|d| d.tool.is_none()) || paid >= MIN_OFFER_TOOL;
                let wanted = t.still_wanted_with(paid, ctx.params.market.accept_want);
                if p == g || !whole || !wanted || paid > held(p) - keep(p) {
                    continue;
                }
                out.payable = 1;
                let own_pay = costs.get(p).copied().flatten();
                let Some(pay) = self.pay_worth(ctx, hh, p, own_pay, held(p), &costs) else {
                    continue;
                };
                let want = holding.want.get(p).copied().unwrap_or(0.0);
                let loads = f64::from(loads_of(paid * self.unit_kg(ctx, p, Some(hh.id)), carry));
                let spent = |walk: f64| paid * pay * want + 2.0 * loads * walk;
                if walk_h.is_some_and(|w| worth * units > spent(w)) {
                    out.worth_it = 1;
                    return out;
                }
            }
        }
        out
    }

    /// What household `household` takes in payment now, and what the next unit of each is worth to
    /// it, the one it would have first of all first ([`Self::what_it_takes`]): for tests.
    #[doc(hidden)]
    pub fn takes_for_tests(&self, ctx: &Ctx, household: PermanentId) -> Vec<(usize, f64)> {
        let Some(hh) = self.household(household) else {
            return Vec::new();
        };
        let Some(settlement) = hh.settlement else {
            return Vec::new();
        };
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let own = self.own_costs_of(ctx, hh);
        let costs = self.pay_costs(ctx, hh, &stores, own);
        let holding = self.holding_of(ctx, hh, &stores);
        self.what_it_takes(ctx, (household, settlement), &costs, &holding)
            .iter()
            .map(|t| (t.good, t.value_h))
            .collect()
    }

    /// The purchase household `household` would make in its settlement were every seller
    /// `walk_min` minutes off and `light_min` minutes of light left for the walks of more than one
    /// load: the good, its seller and the loads of its payment. For tests.
    #[doc(hidden)]
    pub fn purchase_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        walk_min: f64,
        light_min: f64,
    ) -> Option<(usize, PermanentId, u32)> {
        let hh = self.household(household)?;
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let trip = Trip {
            walk_min: &|_| Some(walk_min),
            loads: MOST_LOADS,
            light_min,
        };
        self.find_deal(ctx, hh, &stores, trip, None, None)
            .map(|d| (d.good, d.seller, d.loads))
    }

    /// Person `who` of household `buyer` trades at the door of `seller` now, with as many loads as
    /// the walks there among their steps ([`Self::settle_trade`]): for tests.
    #[doc(hidden)]
    pub fn settle_for_tests(
        &mut self,
        ctx: &mut Ctx,
        buyer: PermanentId,
        seller: PermanentId,
        who: PermanentId,
    ) {
        self.settle_trade(ctx, buyer, seller, who);
    }

    /// Whether household `household` offers good `g` for payment good `p`: for tests.
    #[doc(hidden)]
    pub fn offers_for_tests(&self, household: PermanentId, g: usize, p: usize) -> Option<Offer> {
        self.household(household)?
            .offers
            .iter()
            .find(|o| usize::from(o.good) == g && usize::from(o.payment) == p)
            .copied()
    }
}

/// How much a load of `load` kilograms of a payment good buys of one that costs `price` of it a
/// unit, a unit of the payment good weighing `kg`: any amount for a payment that weighs nothing.
pub(super) fn one_load(load: f64, price: f64, kg: f64) -> f64 {
    if kg > 0.0 {
        load / (price * kg)
    } else {
        f64::INFINITY
    }
}

/// Loads of `carry` kilograms a payment of `weight` kilograms goes in, one at the least. The terms
/// keep prices to a few places, so a load that comes out a hair over is a load.
pub(super) fn loads_of(weight: f64, carry: f64) -> u32 {
    (weight / carry.max(1e-9) * (1.0 - 1e-6)).ceil().max(1.0) as u32
}

/// The terms a seller posts for one good, `places` at most: those whose least lot goes in one load
/// (`one_go`, as it would have them), then the heavier ones, with their loads, the fewest loads
/// first and as it would have them where the loads are as many. A heavy payment takes no place
/// from a light one.
pub(super) fn in_their_places(
    one_go: Vec<Offer>,
    mut heavy: Vec<(u32, Offer)>,
    places: usize,
) -> Vec<Offer> {
    heavy.sort_by_key(|&(loads, _)| loads);
    let mut rows = one_go;
    rows.extend(heavy.into_iter().map(|(_, row)| row));
    rows.truncate(places);
    rows
}

/// What a seller wants of payment good `p`, its settlement's `money` wholly.
pub(super) fn wanted_as_pay(holding: &Holding, money: Option<usize>, p: usize) -> f64 {
    if money == Some(p) {
        1.0
    } else {
        holding.want.get(p).copied().unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(payment: u16) -> Offer {
        Offer {
            good: 1,
            payment,
            price: 1.0,
            units: 1.0,
            ask_h: 1.0,
        }
    }

    #[test]
    fn a_heavy_payment_takes_no_place_from_a_light_one() {
        let paid_in = |light: &[u16], heavy: &[(u32, u16)]| -> Vec<u16> {
            let light = light.iter().map(|&p| row(p)).collect();
            let heavy = heavy.iter().map(|&(n, p)| (n, row(p))).collect();
            let rows = in_their_places(light, heavy, 4);
            rows.iter().map(|o| o.payment).collect()
        };
        // Four that go in one load leave no place.
        assert_eq!(paid_in(&[5, 2, 9, 7], &[(2, 1)]), [5, 2, 9, 7]);
        // What is left goes to the fewest loads, and the seller's own order where they are as many.
        let heavy = [(3, 8), (2, 6), (3, 1), (2, 4)];
        assert_eq!(paid_in(&[5], &heavy), [5, 6, 4, 8]);
        assert_eq!(paid_in(&[], &heavy), [6, 4, 8, 1]);
    }

    #[test]
    fn a_payment_is_worth_less_the_more_of_it_there_is() {
        // Two hours a unit, four kept, and one held: three are worth it whole.
        let t = Taken::new(3, (2.0, 1.0), (1.0, 4.0));
        for hours in [0.1, 0.7, 3.0, 6.0] {
            assert_eq!(
                t.amount_worth(hours),
                hours / 2.0,
                "short of it: as it ever was"
            );
        }
        // The fourth adds the worth of the fifth held: less than two hours and more than 4 / 5 of
        // them.
        let fourth = t.worth_of(4.0) - 6.0;
        assert!(fourth < 2.0 && fourth > 2.0 * 4.0 / 5.0, "{fourth}");
        // By a sum of many small parts, and the two ways of asking agree.
        let parts = 100_000;
        let step = 9.0 / f64::from(parts);
        let summed: f64 = (0..parts)
            .map(|i| {
                let held = 1.0 + (f64::from(i) + 0.5) * step;
                2.0 * (4.0 / held).min(1.0) * step
            })
            .sum();
        assert!((t.worth_of(9.0) - summed).abs() < 1e-6, "{summed}");
        for amount in [0.5, 3.0, 4.0, 9.0, 40.0] {
            let back = t.amount_worth(t.worth_of(amount));
            assert!((back - amount).abs() < 1e-9 * amount, "{back} for {amount}");
        }
        // A price by the lot, and by what is paid for one: within what it is short of, to the bit
        // what it was; past it, the same lot by both.
        assert_eq!((t.price(0.7, 5.0), t.price_paid(0.7, 2.9)), (0.35, 0.35));
        let dear = t.price(3.0, 5.0);
        assert!(dear > 1.5 && (t.price_paid(3.0, dear * 5.0) - dear).abs() < 1e-9);
        // One held past its keep already: the next is worth what its wants say.
        let full = Taken::new(3, (2.0, 0.8), (5.0, 4.0));
        assert_eq!(full.value_h, 1.6);
        assert!((full.worth_of(1e-6) / 1e-6 - 1.6).abs() < 1e-5);
        // It takes up to twice what it keeps where half its want is enough, and not past it.
        assert!(t.still_wanted_with(7.0, 0.5) && !t.still_wanted_with(7.1, 0.5));
        // What it takes to pass on is worth as much each time, however much of it there is.
        let money = Taken::new(9, (0.5, 1.0), (300.0, f64::INFINITY));
        assert_eq!(money.amount_worth(1000.0), 2000.0);
        assert_eq!(money.worth_of(2000.0), 1000.0);
        assert!(money.still_wanted_with(1e6, 0.5));
    }

    #[test]
    fn a_payment_goes_in_as_many_loads_as_it_weighs() {
        for (weight, loads) in [
            (0.0, 1),
            (0.4, 1),
            (20.0, 1),
            (20.1, 2),
            (46.0, 3),
            (60.0, 3),
        ] {
            assert_eq!(loads_of(weight, 20.0), loads, "{weight} kg");
        }
        // Three loads to the kilogram, as a price kept in few places gives them back.
        assert_eq!(loads_of(f64::from(60.0_f32 / 0.7) * 0.7, 20.0), 3);
    }

    #[test]
    fn one_load_buys_by_what_the_payment_weighs() {
        // Grain, a kilogram a kilogram: to the bit what it was before weights were asked.
        for price in [0.1, 0.7, 3.0, 46.3] {
            assert_eq!(one_load(20.0, price, 1.0), 20.0 / price);
        }
        // Coins of eight grams: 2,500 to a load, and 50 kg of a good at 50 coins a kilogram.
        assert!((one_load(20.0, 50.0, 0.008) - 50.0).abs() < 1e-9);
        // Sickles of eight hundred grams: twenty-five to a load. A note is never too heavy.
        assert!((one_load(20.0, 1.0, 0.8) - 25.0).abs() < 1e-9);
        assert_eq!(one_load(20.0, 50.0, 0.0), f64::INFINITY);
    }

    #[test]
    fn what_a_review_left_out_is_counted_by_good_and_payment_good() {
        let mut one = TermsWeighed::default();
        // Three rows, and one too heavy; then none but too heavy ones; then nothing it takes.
        one.note(4, (3, 1), &[7], &[]);
        one.note(4, (0, 0), &[7, 9], &[]);
        one.note(5, (0, 0), &[], &[]);
        assert_eq!((one.offered, one.rows, one.refused_rows()), (3, 3, 3));
        assert_eq!(one.heavy, 1);
        assert_eq!(one.refused[&(4, 7)], 2);
        assert_eq!((one.no_row[&4], one.no_row[&5]), (1, 1));
        assert_eq!(one.no_row_by_weight.get(&4), Some(&1));
        assert_eq!(one.no_row_by_weight.get(&5), None);
        let mut two = one.clone();
        two.add(&one);
        assert_eq!(
            (two.offered, two.refused[&(4, 9)], two.no_row[&5]),
            (6, 2, 2)
        );
        // A line for the whole, two for the rows left out, two for the goods with none.
        assert_eq!(two.lines(&[]).len(), 1 + 2 + 2);
        // One of more than a load that found the four places taken, a line of its own.
        two.note(6, (4, 0), &[], &[7]);
        assert_eq!(two.no_place, BTreeMap::from([((6, 7), 1)]));
        assert_eq!(two.lines(&[]).len(), 1 + 2 + 1 + 2);
        // What was sold, a line for each payment good.
        two.note_sale((4, 1.0), (7, 46.0), (46.0, 3));
        two.note_sale((4, 0.5), (7, 23.0), (23.0, 2));
        two.note_sale((4, 1.0), (9, 12.0), (0.1, 1));
        let all = two.sold_of(4);
        assert_eq!((all.deals, all.units, all.loads), (3, 2.5, 6));
        assert!((all.paid_kg - 69.1).abs() < 1e-9);
        assert_eq!(two.sold_of(5), Sold::default());
        assert_eq!(two.lines(&[]).len(), 1 + 2 + 1 + 2 + 2);
    }
}
