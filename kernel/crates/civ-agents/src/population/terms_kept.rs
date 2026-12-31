//! Whether posted terms are kept: how often a buyer sets out for more than the seller has left, what
//! came of it at the door, where the goods had gone and how long the terms stood so (PROJECT_PLAN
//! §9, "Posted terms stay true"). A reading an observer turns on ([`Population::watch_terms`]): off,
//! nothing is counted; it writes nothing the world lives by and is never saved.

use std::collections::BTreeMap;

use civ_core::{PermanentId, SimTime};

use super::payment_weight::Trip;
use super::{Ctx, Population, stores_now};
use crate::decide;
use crate::ledger::Channel;
use crate::params::GoodDef;
use crate::person::Flow;

/// What came of a trip to a seller's door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Door {
    /// It bought.
    Bought,
    /// Nothing there it would or could take on the terms as they stand at the door.
    Nothing,
    /// The seller had less than its terms said.
    SellerShort,
    /// The ledger refused for another reason: the buyer had less to pay with, or false notes.
    Otherwise,
}

/// A seller's good as its terms were last posted, and what has left its store since.
#[derive(Clone, Debug, PartialEq)]
struct Posted {
    at: SimTime,
    flows: [f64; Flow::ALL.len()],
    /// Given away since, by what it was given for.
    given: BTreeMap<&'static str, f64>,
}

/// The count ([the module](self)), since it was turned on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TermsKept {
    /// By good: trips set out on, those of them for more than the seller held then, and those for
    /// more than it held beyond its keep.
    pub set_out: BTreeMap<u16, [u64; 3]>,
    /// Trips that bought, found nothing, were refused as the seller was short, and otherwise.
    pub door: [u64; 4],
    /// Hours walked there and back by each of them.
    pub hours: [f64; 4],
    /// Refusals of a buyer already refused by the same seller for the same good.
    pub again: u64,
    /// By good: refusals as the seller was short, and what it was short of.
    pub refused: BTreeMap<u16, (u64, f64)>,
    /// By what took most of the good since its terms were posted: refusals.
    pub gone: BTreeMap<&'static str, u64>,
    /// Days since the terms were posted, summed over the refusals.
    pub posted_days: f64,
    /// Days from a seller's first refusal of a good to the terms posted next, each.
    pub righted_days: Vec<f64>,
    /// Units sold, by good, and those of them the seller kept for itself.
    pub sold: BTreeMap<u16, (f64, f64)>,
    posted: BTreeMap<(PermanentId, u16), Posted>,
    open: BTreeMap<(PermanentId, u16), SimTime>,
    turned_away: BTreeMap<(PermanentId, PermanentId, u16), u64>,
}

fn days(from: SimTime, to: SimTime) -> f64 {
    (to.minutes() - from.minutes()).max(0) as f64 / civ_core::time::MINUTES_PER_DAY as f64
}

impl TermsKept {
    /// The terms refused and not posted again since.
    pub fn still_open(&self) -> usize {
        self.open.len()
    }

    /// `amount` of `good` left `from`'s store by `channel`; the first leg of a sale is what is sold.
    pub(super) fn gave(
        &mut self,
        from: PermanentId,
        good: usize,
        amount: f64,
        (channel, leg): (Channel, usize),
    ) {
        if let Some(p) = self.posted.get_mut(&(from, good as u16)) {
            let why = match channel {
                Channel::Barter | Channel::Sale if leg == 0 => "sold",
                Channel::Barter | Channel::Sale => "paid",
                Channel::Take => "stolen",
                Channel::Gift => "given",
                _ => "owed, shared or paid in wages",
            };
            *p.given.entry(why).or_default() += amount;
        }
    }

    /// The count in words, a line each.
    pub fn lines(&self, goods: &[GoodDef]) -> Vec<String> {
        let name = |g: u16| goods.get(usize::from(g)).map_or("?", |d| d.id.as_str());
        let sum = |i: usize| self.set_out.values().map(|n| n[i]).sum::<u64>();
        let refused: u64 = self.refused.values().map(|r| r.0).sum();
        let mean = |x: f64, n: usize| x / n.max(1) as f64;
        let mut out = vec![
            format!(
                "set out {}, for more than the seller held {}, for more than it could spare {}",
                sum(0),
                sum(1),
                sum(2)
            ),
            format!(
                "at the door: bought {} ({:.1} h), nothing to take {} ({:.1} h), seller short {} \
                 ({:.1} h), refused otherwise {} ({:.1} h); refused again by the same {}",
                self.door[0],
                self.hours[0],
                self.door[1],
                self.hours[1],
                self.door[2],
                self.hours[2],
                self.door[3],
                self.hours[3],
                self.again
            ),
            format!(
                "refused {:.2} days after the terms were posted, put right {:.2} days after the \
                 first refusal ({} of them, {} still open)",
                mean(self.posted_days, refused as usize),
                mean(self.righted_days.iter().sum(), self.righted_days.len()),
                self.righted_days.len(),
                self.open.len()
            ),
        ];
        for (&g, n) in &self.set_out {
            out.push(format!(
                "set out {}: {}, {} not held, {} not to spare",
                n[0],
                name(g),
                n[1],
                n[2]
            ));
        }
        for (&g, (n, short)) in &self.refused {
            out.push(format!("short {n}: {}, by {short:.2} in all", name(g)));
        }
        for (why, n) in &self.gone {
            out.push(format!("gone {n}: {why}"));
        }
        for (&g, (n, kept)) in &self.sold {
            out.push(format!("sold {n:.2}: {}, {kept:.2} of its keep", name(g)));
        }
        out
    }
}

impl Population {
    /// Counts from now on whether posted terms are kept ([`TermsKept`]).
    pub fn watch_terms(&mut self) {
        self.terms_kept = Some(Box::default());
    }

    fn flows_of(&self, seller: PermanentId, good: usize) -> [f64; Flow::ALL.len()] {
        let flows = match self.firm(seller) {
            Some(f) => Some(&f.flows),
            None => self.household(seller).map(|x| &x.flows),
        };
        Flow::ALL.map(|f| flows.map_or(0.0, |x| x.get(f, good)))
    }

    /// `seller` posted its terms afresh.
    pub(super) fn watch_posted(&mut self, seller: PermanentId, now: SimTime) {
        if self.terms_kept.is_none() {
            return;
        }
        let offers = match self.firm(seller) {
            Some(f) => f.offers.clone(),
            None => self
                .household(seller)
                .map_or(Vec::new(), |x| x.offers.clone()),
        };
        let mut rows: BTreeMap<u16, Posted> = BTreeMap::new();
        for o in offers {
            rows.entry(o.good).or_insert_with(|| Posted {
                at: now,
                flows: self.flows_of(seller, usize::from(o.good)),
                given: BTreeMap::new(),
            });
        }
        let Some(w) = self.terms_kept.as_mut() else {
            return;
        };
        let all = (seller, 0)..=(seller, u16::MAX);
        let old: Vec<_> = w.posted.range(all.clone()).map(|(&k, _)| k).collect();
        for k in old {
            w.posted.remove(&k);
        }
        let open: Vec<_> = w.open.range(all).map(|(&k, &t)| (k, t)).collect();
        for (k, since) in open {
            w.open.remove(&k);
            w.righted_days.push(days(since, now));
        }
        w.posted
            .extend(rows.into_iter().map(|(g, p)| ((seller, g), p)));
    }

    /// What `seller` holds of `good` now, and what of it is beyond its keep.
    fn held_and_spare(&self, ctx: &Ctx, seller: PermanentId, good: usize) -> (f64, f64) {
        if let Some(f) = self.firm(seller) {
            let held = f.stores.get(good).copied().unwrap_or(0.0);
            return (held, held);
        }
        let Some(x) = self.household(seller) else {
            return (0.0, 0.0);
        };
        let stores = stores_now(x, ctx.now, ctx.params, &ctx.catalog.goods);
        let held = stores.get(good).copied().unwrap_or(0.0);
        let keep = self.holding_of(ctx, x, &stores).keep;
        (held, held - keep.get(good).copied().unwrap_or(0.0))
    }

    /// Someone of household `buyer` sets out for the door of `seller`, with `steps` before them.
    pub(super) fn watch_set_out(
        &mut self,
        ctx: &Ctx,
        buyer: PermanentId,
        seller: PermanentId,
        steps: &[crate::person::Step],
    ) {
        if self.terms_kept.is_none() {
            return;
        }
        let Some(hh) = self.household(buyer) else {
            return;
        };
        let stores = stores_now(hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let trip = Trip::at_the_door(decide::loads_carried(steps));
        let Some(d) = self.find_deal(ctx, hh, &stores, trip, Some(seller), None) else {
            return;
        };
        let (held, spare) = self.held_and_spare(ctx, seller, d.good);
        let over = |has: f64| u64::from(d.units > has * (1.0 + 1e-6) + 1e-6);
        if let Some(w) = self.terms_kept.as_mut() {
            let n = w.set_out.entry(d.good as u16).or_default();
            for (n, more) in n.iter_mut().zip([1, over(held), over(spare)]) {
                *n += more;
            }
        }
    }

    /// Someone of household `buyer` was at the door of `seller`, `walk_h` there and back, for
    /// `asked` (good, units): `came` of it.
    pub(super) fn watch_door(
        &mut self,
        ctx: &Ctx,
        (buyer, seller): (PermanentId, PermanentId),
        asked: Option<(usize, f64)>,
        walk_h: f64,
        came: Door,
    ) {
        if self.terms_kept.is_none() {
            return;
        }
        let (good, units) = asked.unwrap_or((usize::MAX, 0.0));
        let flows = self.flows_of(seller, good);
        // A sale is behind it: what it held and could spare before it.
        let (held, spare) = self.held_and_spare(ctx, seller, good);
        let now = ctx.now;
        let Some(w) = self.terms_kept.as_mut() else {
            return;
        };
        w.door[came as usize] += 1;
        w.hours[came as usize] += walk_h;
        let g = good as u16;
        match came {
            Door::Bought => {
                let n = w.sold.entry(g).or_default();
                n.0 += units;
                n.1 += (-spare).clamp(0.0, units);
            }
            Door::SellerShort => {
                let n = w.refused.entry(g).or_default();
                n.0 += 1;
                n.1 += units - held;
                w.open.entry((seller, g)).or_insert(now);
                let times = w.turned_away.entry((buyer, seller, g)).or_default();
                *times += 1;
                w.again += u64::from(*times > 1);
                let mut why = ("not known", 0.0);
                if let Some(p) = w.posted.get(&(seller, g)) {
                    w.posted_days += days(p.at, now);
                    for (i, f) in Flow::ALL.into_iter().enumerate() {
                        let name = match f {
                            Flow::Used => "used",
                            Flow::Eaten => "eaten",
                            Flow::Spoiled => "spoiled",
                            Flow::Burned => "burned",
                            Flow::Worn => "worn",
                            Flow::Built => "built",
                            Flow::Sown => "sown",
                            Flow::Lost => "lost",
                            _ => continue,
                        };
                        let went = flows[i] - p.flows[i];
                        if went > why.1 {
                            why = (name, went);
                        }
                    }
                    for (&name, &went) in &p.given {
                        if went > why.1 {
                            why = (name, went);
                        }
                    }
                }
                *w.gone.entry(why.0).or_default() += 1;
            }
            Door::Nothing | Door::Otherwise => {}
        }
    }
}
