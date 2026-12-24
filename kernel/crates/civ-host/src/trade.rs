//! Price convergence between settlements (M5b slice AQ, step three; ADR-0019 §7): what the
//! dashboard's row and the twin's report read from the convergence record. Per pair of
//! settlements, each good offered in both is judged by how far apart its median asks stand month
//! by month, against the band what carrying it costs would leave (research 08-05 §1.7: a gap
//! smaller than the cost of carrying a good persists without trade). The M5 trade brief's
//! proposal, every threshold a tuning value: the row applies to a pair with at least
//! [`MIN_TRADES`] purchases between them; it is green when each good traded between them stands
//! within its band over the last ten years, or narrower than in the year before their first
//! trade; amber when not, or when no traded good has [`MIN_MONTHS`] months of asks on both sides;
//! and red only for an inconsistency: a good bought across the pair dearer than the deal open to
//! its buyer at home, by more than the band.
//!
//! That is judged at each purchase (the owner's decisions of 2026-12-10, item 6): the record
//! keeps with every purchase the ask paid and the ask of the deal its buyer would have taken at
//! home then, by its own weighing of the offers it could pay for with what it held (none: the
//! purchase is neither way, as a buyer who fetches what home will not sell it is not buying
//! dearer than at home). Purchases are judged one by one and counted by month, never netted by
//! year; a record made before purchases were kept (saves before 222) is shown as not judged,
//! never guessed. The earlier measure, by which a year's net flow went the wrong way against
//! each settlement's cheapest ask on the month's first day whatever its seller took in payment,
//! is still worked out and shown beside, and graded by nothing. Monthly gaps overlap and repeat,
//! so they are summarised, never treated as independent observations (16-01 §4.1, §4.5), and a
//! correlation of the two settlements' prices is never graded (08-12 §4).

use std::collections::BTreeMap;

use civ_agents::convergence::Convergence;
use civ_agents::places::Contacts;
use civ_core::PermanentId;
use serde::{Deserialize, Serialize};

use crate::economy::Grade;

/// Purchases between a pair before the row judges it (the brief's 30).
pub const MIN_TRADES: u32 = 30;
/// Points added to every band for what the record cannot see (the brief's 5).
pub const BAND_MARGIN: f64 = 5.0;
/// Months judged, back from the last on record (ten years).
pub const WINDOW_MONTHS: u32 = 120;
/// Months of asks on both sides a traded good needs to be judged (two years).
pub const MIN_MONTHS: usize = 24;

/// One good offered in both settlements of a pair, as judged.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GoodSeen {
    /// By index in the catalog's goods.
    pub good: u16,
    /// Months of the window in which both offered it.
    pub months: usize,
    /// The median over those months of 100 × |ln(ask in the first ÷ ask in the second)|.
    pub gap: f64,
    /// The same over the twelve months before the pair's first trade in it, if both offered it
    /// then.
    #[serde(deserialize_with = "crate::dashboard::present")]
    pub before: Option<f64>,
    /// The median of 100 × |ln(what a unit fetched in the first ÷ in the second)| over the
    /// window's months in which it sold in both, if any: realised prices beside the asks.
    #[serde(deserialize_with = "crate::dashboard::present")]
    pub paid_gap: Option<f64>,
    /// Months of the window in which it sold in both.
    pub paid_months: usize,
    /// 100 × ln(1 + hours walked per unit carried between the pair ÷ its median ask), plus
    /// [`BAND_MARGIN`].
    pub band: f64,
    /// Units carried between the pair, both ways, all months on record.
    pub carried: f64,
    /// The earlier measure, shown and not graded: years in which it flowed on net from the
    /// dearer settlement to the cheaper while their mean gap exceeded the band, counting what was
    /// carried in the months both offered it, each settlement's price that of its cheapest seller
    /// on the month's first day (its median in a record without it).
    pub wrong_way: u32,
    /// Of `carried`, the units carried in months one of the pair did not offer it: shown, and no
    /// year's direction in the earlier measure is judged by them.
    pub carried_unasked: f64,
    /// Purchases of it between the pair, all months on record, whose buyer had a deal open at
    /// home then: judged.
    pub bought_judged: u32,
    /// Purchases whose buyer had no deal open at home for it: neither way.
    pub bought_no_home: u32,
    /// Of the judged, those dearer than the deal open at home by more than the band: what the row
    /// grades red.
    pub wrong_bought: u32,
    /// The months in which one was.
    pub wrong_months: u32,
    /// Of `carried`, the units with no purchase on record, carried before purchases were kept
    /// (saves before 222), and those bought where an ask of nothing stood on either side: not
    /// judged.
    pub carried_unjudged: f64,
}

/// One pair of settlements, `a` before `b`, as judged.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PairSeen {
    #[serde(serialize_with = "raw_id", deserialize_with = "from_raw_id")]
    pub a: PermanentId,
    #[serde(serialize_with = "raw_id", deserialize_with = "from_raw_id")]
    pub b: PermanentId,
    /// Purchases by people of either at the other's sellers' doors, all years.
    pub trades: u32,
    /// Trips between them, those that bought nothing too, and the hours walked on them.
    pub trips: u32,
    pub walk_h: f64,
    /// Each good offered in both in the window, in good order.
    pub goods: Vec<GoodSeen>,
}

impl PairSeen {
    /// The goods traded between the pair that the row judges.
    pub fn judged(&self) -> impl Iterator<Item = &GoodSeen> {
        self.goods
            .iter()
            .filter(|g| g.carried > 0.0 && g.months >= MIN_MONTHS)
    }

    /// How the pair comes out, and why.
    pub fn grade(&self) -> (Grade, String) {
        if self.trades < MIN_TRADES {
            return (
                Grade::Gray,
                format!("{} trades, fewer than {MIN_TRADES}", self.trades),
            );
        }
        let judged: Vec<&GoodSeen> = self.judged().collect();
        if judged.is_empty() {
            return (
                Grade::Amber,
                format!("no traded good with {MIN_MONTHS} months of asks on both sides"),
            );
        }
        if judged.iter().any(|g| g.wrong_bought > 0) {
            return (
                Grade::Red,
                "a good bought across the pair dearer than the deal open to its buyer at home, \
                 beyond the band"
                    .to_owned(),
            );
        }
        let closed = |g: &&GoodSeen| g.gap <= g.band || g.before.is_some_and(|b| g.gap < b);
        if judged.iter().all(closed) {
            (
                Grade::Green,
                "every traded good within its band or closer than before".to_owned(),
            )
        } else {
            (
                Grade::Amber,
                "a traded good wider than its band and no closer than before".to_owned(),
            )
        }
    }
}

fn raw_id<S: serde::Serializer>(id: &PermanentId, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u64(id.get())
}

/// Reads back an id [`raw_id`] wrote, for a report read back to be combined
/// ([`crate::dashboard::combine`]).
pub(crate) fn from_raw_id<'de, D: serde::Deserializer<'de>>(d: D) -> Result<PermanentId, D::Error> {
    let raw = u64::deserialize(d)?;
    PermanentId::from_raw(raw).ok_or_else(|| serde::de::Error::custom("an id of 0"))
}

fn median(xs: &mut [f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    Some(civ_agents::convergence::median(xs))
}

/// Each pair of settlements with any month on record, judged from the convergence record and the
/// purchases between them.
pub fn pairs(conv: &Convergence, contacts: &Contacts) -> Vec<PairSeen> {
    let Some(last) = conv
        .gaps
        .keys()
        .map(|k| k.0)
        .chain(conv.carried.keys().map(|k| k.0))
        .max()
    else {
        return Vec::new();
    };
    let first = last.saturating_sub(WINDOW_MONTHS - 1);
    let mut keys: Vec<(PermanentId, PermanentId)> = conv
        .gaps
        .keys()
        .map(|&(_, a, b)| (a, b))
        .chain(conv.carried.keys().map(|&(_, f, t)| (f.min(t), f.max(t))))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let mut out = Vec::new();
    for (a, b) in keys {
        let trades = contacts
            .years
            .iter()
            .filter(|((_, f, t), _)| (*f, *t) == (a, b) || (*f, *t) == (b, a))
            .map(|(_, c)| c.bought)
            .sum();
        // What was carried: by month and good, the flow from `a`'s market to `b` (people of `b`
        // buying there) less the flow the other way.
        let (mut trips, mut walk_h, mut units) = (0u32, 0.0f64, 0.0f64);
        let mut flow: BTreeMap<(u32, u16), f64> = BTreeMap::new();
        // And the units carried by month and good, both ways.
        let mut units_in: BTreeMap<(u32, u16), f64> = BTreeMap::new();
        let mut carried: BTreeMap<u16, f64> = BTreeMap::new();
        // Each purchase, by good: its month and how much dearer than the deal open at home it
        // was, points (none: no deal open at home); and the units carried with no purchase on
        // record, by good.
        let mut bought: BTreeMap<u16, Vec<(u32, Option<f64>)>> = BTreeMap::new();
        let mut unjudged: BTreeMap<u16, f64> = BTreeMap::new();
        for (&(month, from, to), c) in &conv.carried {
            let sign = if (from, to) == (b, a) {
                1.0
            } else if (from, to) == (a, b) {
                -1.0
            } else {
                continue;
            };
            trips += c.trips;
            walk_h += f64::from(c.walk_h);
            for &(g, u) in &c.goods {
                let u = f64::from(u);
                units += u;
                *flow.entry((month, g)).or_default() += sign * u;
                *units_in.entry((month, g)).or_default() += u;
                *carried.entry(g).or_default() += u;
                let kept: f64 = c
                    .bought
                    .iter()
                    .filter(|b| b.good == g)
                    .map(|b| f64::from(b.units))
                    .sum();
                // What the purchases kept do not account for, beyond rounding.
                if u - kept > 1e-3 * u.max(1.0) {
                    *unjudged.entry(g).or_default() += u - kept;
                }
            }
            for b in &c.bought {
                match (b.home_h, b.dearer_than_home()) {
                    (None, _) => bought.entry(b.good).or_default().push((month, None)),
                    (Some(_), Some(d)) => bought.entry(b.good).or_default().push((month, Some(d))),
                    // An ask of nothing on either side cannot be put in points: not judged.
                    (Some(_), None) => {
                        *unjudged.entry(b.good).or_default() += f64::from(b.units);
                    }
                }
            }
        }
        let carry_h = if units > 0.0 { walk_h / units } else { 0.0 };
        // Each good's asks, by month: (month, ask in `a`, ask in `b`), and what it fetched in each
        // in the months it sold in both.
        let mut asks: BTreeMap<u16, Vec<(u32, f64, f64)>> = BTreeMap::new();
        // And what the cheapest of its sellers asked in each, where the record keeps it: the
        // price a buyer seeking the cheapest is asked, by which a flow's direction is judged.
        let mut least: BTreeMap<(u16, u32), (f64, f64)> = BTreeMap::new();
        let mut paid: BTreeMap<u16, Vec<(u32, f64, f64)>> = BTreeMap::new();
        for (&(month, x, y), list) in &conv.gaps {
            if (x, y) != (a, b) {
                continue;
            }
            for g in list {
                asks.entry(g.good).or_default().push((
                    month,
                    f64::from(g.ask_h[0]),
                    f64::from(g.ask_h[1]),
                ));
                if g.least_h.iter().all(|&l| l > 0.0) {
                    least.insert(
                        (g.good, month),
                        (f64::from(g.least_h[0]), f64::from(g.least_h[1])),
                    );
                }
                if g.paid_h.iter().all(|&p| p > 0.0) {
                    paid.entry(g.good).or_default().push((
                        month,
                        f64::from(g.paid_h[0]),
                        f64::from(g.paid_h[1]),
                    ));
                }
            }
        }
        let gap = |x: f64, y: f64| 100.0 * (x / y).ln().abs();
        let mut goods = Vec::new();
        for (good, months) in asks {
            let window: Vec<&(u32, f64, f64)> = months
                .iter()
                .filter(|m| m.0 >= first && m.0 <= last)
                .collect();
            if window.is_empty() {
                continue;
            }
            let mut gaps: Vec<f64> = window.iter().map(|m| gap(m.1, m.2)).collect();
            let mut prices: Vec<f64> = window.iter().map(|m| (m.1 + m.2) / 2.0).collect();
            let price = median(&mut prices).unwrap_or(0.0);
            let band = if price > 0.0 {
                100.0 * (1.0 + carry_h / price).ln() + BAND_MARGIN
            } else {
                BAND_MARGIN
            };
            let first_trade = flow
                .iter()
                .filter(|((_, g), u)| *g == good && u.abs() > 0.0)
                .map(|((m, _), _)| *m)
                .min();
            let before = first_trade.and_then(|t| {
                let mut xs: Vec<f64> = months
                    .iter()
                    .filter(|m| m.0 < t && m.0 + 12 >= t)
                    .map(|m| gap(m.1, m.2))
                    .collect();
                median(&mut xs)
            });
            // Years in which it flowed on net from the dearer to the cheaper, the gap wider than
            // the band: by year, (sum of asks in `a`, in `b`, net flow from `a` to `b`, months).
            // Only what was carried in a month both offered it is flow between their prices, and
            // its direction is judged by what the cheapest seller in each asked: a buyer goes to
            // the cheapest it can pay, never to a median (08-05 §1.7: the prices a shipment is
            // bought and sold at). A record without the least asks falls back on the medians.
            let mut years: BTreeMap<u32, (f64, f64, f64, u32)> = BTreeMap::new();
            for m in &months {
                let (ask_a, ask_b) = least.get(&(good, m.0)).copied().unwrap_or((m.1, m.2));
                let y = years.entry(m.0 / 12).or_default();
                y.0 += ask_a;
                y.1 += ask_b;
                y.3 += 1;
            }
            let asked: std::collections::BTreeSet<u32> = months.iter().map(|m| m.0).collect();
            let mut carried_unasked = 0.0;
            for ((month, g), u) in &flow {
                if *g != good {
                    continue;
                }
                if !asked.contains(month) {
                    carried_unasked += units_in.get(&(*month, good)).copied().unwrap_or(0.0);
                } else if let Some(y) = years.get_mut(&(month / 12)) {
                    y.2 += u;
                }
            }
            let wrong_way = years
                .values()
                .filter(|&&(sum_a, sum_b, net, n)| {
                    let (ask_a, ask_b) = (sum_a / f64::from(n), sum_b / f64::from(n));
                    let dearer_to_cheaper =
                        (ask_a > ask_b && net > 0.0) || (ask_b > ask_a && net < 0.0);
                    dearer_to_cheaper && gap(ask_a, ask_b) > band
                })
                .count() as u32;
            // Each purchase against the deal open to its buyer at home then, by month, never netted:
            // wrong when dearer by more than the band.
            let mut judged_n = 0u32;
            let mut no_home = 0u32;
            let mut wrong: Vec<u32> = Vec::new();
            for &(month, dearer) in bought.get(&good).into_iter().flatten() {
                match dearer {
                    None => no_home += 1,
                    Some(d) => {
                        judged_n += 1;
                        if d > band {
                            wrong.push(month);
                        }
                    }
                }
            }
            let wrong_bought = wrong.len() as u32;
            wrong.sort_unstable();
            wrong.dedup();
            let mut paid_gaps: Vec<f64> = paid
                .get(&good)
                .into_iter()
                .flatten()
                .filter(|m| m.0 >= first && m.0 <= last)
                .map(|m| gap(m.1, m.2))
                .collect();
            goods.push(GoodSeen {
                good,
                months: window.len(),
                gap: median(&mut gaps).unwrap_or(0.0),
                before,
                paid_months: paid_gaps.len(),
                paid_gap: median(&mut paid_gaps),
                band,
                carried: carried.get(&good).copied().unwrap_or(0.0),
                wrong_way,
                carried_unasked,
                bought_judged: judged_n,
                bought_no_home: no_home,
                wrong_bought,
                wrong_months: wrong.len() as u32,
                carried_unjudged: unjudged.get(&good).copied().unwrap_or(0.0),
            });
        }
        out.push(PairSeen {
            a,
            b,
            trades,
            trips,
            walk_h,
            goods,
        });
    }
    out
}

/// The row over every pair: the worst grade of the pairs it applies to, or grey if it applies to
/// none.
pub fn grade(pairs: &[PairSeen]) -> Grade {
    pairs
        .iter()
        .map(|p| p.grade().0)
        .filter(|g| *g != Grade::Gray)
        .max()
        .unwrap_or(Grade::Gray)
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_agents::convergence::{Bought, Carried, GoodGap};

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("non-zero")
    }

    /// A purchase of `units` of good 3 at `ask_h` hours a unit, its buyer's deal at home asking
    /// `home_h` (none: no deal open at home).
    fn buy(units: f32, ask_h: f32, home_h: Option<f32>) -> Bought {
        Bought {
            good: 3,
            units,
            ask_h,
            home_h,
        }
    }

    /// What people of `from` carried home from `to` in a month: one trip walking `walk_h` hours,
    /// one purchase.
    fn carried(walk_h: f32, b: Bought) -> Carried {
        Carried {
            trips: 1,
            walk_h,
            goods: vec![(b.good, b.units)],
            bought: vec![b],
        }
    }

    /// A pair whose good 3 is asked `ask_a(month)` hours in the first and 1 hour in the second
    /// over `months` months, people of the second buying `units` of it in the first's market
    /// each month from `from` on at the first's ask, their deal at home asking the second's,
    /// walking `walk_h` hours a month for it; `trades` purchases.
    fn record(
        months: u32,
        ask_a: impl Fn(u32) -> f32,
        from: u32,
        units: f32,
        walk_h: f32,
        trades: u32,
    ) -> (Convergence, Contacts) {
        let mut conv = Convergence::default();
        for m in 0..months {
            conv.gaps.insert(
                (m, id(1), id(2)),
                vec![GoodGap {
                    good: 3,
                    ask_h: [ask_a(m), 1.0],
                    paid_h: [-1.0, -1.0],
                    least_h: [ask_a(m), 1.0],
                }],
            );
            if m >= from && units > 0.0 {
                conv.carried.insert(
                    (m, id(2), id(1)),
                    carried(walk_h, buy(units, ask_a(m), Some(1.0))),
                );
            }
        }
        let mut contacts = Contacts::default();
        contacts.years.entry((0, id(2), id(1))).or_default().bought = trades;
        (conv, contacts)
    }

    /// Every purchase on record asks `ask_h` of its buyer, its deal at home `home_h`.
    fn bought_at(conv: &mut Convergence, ask_h: f32, home_h: Option<f32>) {
        for c in conv.carried.values_mut() {
            for b in &mut c.bought {
                (b.ask_h, b.home_h) = (ask_h, home_h);
            }
        }
    }

    #[test]
    fn a_pair_too_few_trades_apart_is_not_judged() {
        let (conv, contacts) = record(36, |_| 2.0, 0, 1.0, 1.0, 5);
        let pairs = pairs(&conv, &contacts);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].grade().0, Grade::Gray);
        assert_eq!(grade(&pairs), Grade::Gray);
    }

    #[test]
    fn a_gap_within_what_carrying_costs_is_green() {
        // Asked 1.1 hours against 1: a gap of about 9.5 points. Carrying a unit costs half an
        // hour's walking: a band of 100 ln(1 + 0.5 ÷ 1.05) + 5, about 44 points. People of the
        // second buy in the first, the dearer, but within the band: no inconsistency.
        let (conv, contacts) = record(36, |_| 1.1, 0, 2.0, 1.0, 40);
        let p = &pairs(&conv, &contacts)[0];
        let g = &p.goods[0];
        assert!((g.gap - 100.0 * 1.1f64.ln()).abs() < 1e-3, "{g:?}");
        assert!(
            (g.band - (100.0 * (1.0 + 0.5 / 1.05f64).ln() + 5.0)).abs() < 1e-3,
            "{g:?}"
        );
        assert_eq!((g.months, g.carried, g.wrong_way), (36, 72.0, 0));
        assert_eq!((g.bought_judged, g.wrong_bought), (36, 0));
        assert_eq!((p.trades, p.trips), (40, 36));
        assert_eq!(p.grade().0, Grade::Green);
        // Nothing sold in either: no realised gap. Sold in both in ten months, fetching 1.2
        // hours in the first and 1 in the second, and in only the first in another.
        assert_eq!((g.paid_gap, g.paid_months), (None, 0));
        let (mut conv, contacts) = (conv, contacts);
        for (&(m, _, _), list) in conv.gaps.iter_mut() {
            if m < 10 {
                list[0].paid_h = [1.2, 1.0];
            } else if m == 10 {
                list[0].paid_h = [1.2, -1.0];
            }
        }
        let g = pairs(&conv, &contacts).remove(0).goods.remove(0);
        assert_eq!(g.paid_months, 10);
        assert!((g.paid_gap.expect("sold in both") - 100.0 * 1.2f64.ln()).abs() < 1e-3);
        assert!(
            (g.gap - 100.0 * 1.1f64.ln()).abs() < 1e-3,
            "the asks' gap is the asks'"
        );
    }

    #[test]
    fn a_gap_wider_than_its_band_and_no_closer_than_before_is_amber_and_narrowing_is_green() {
        // People of the first buy in the second, the cheaper: the right way. Carrying is nearly
        // free, a band of about 5 points, and the gap stays at 69 points.
        let right_way = |ask_a: &dyn Fn(u32) -> f32| {
            let (mut conv, contacts) = record(48, ask_a, 0, 0.0, 0.0, 40);
            for m in 12..48 {
                conv.carried.insert(
                    (m, id(1), id(2)),
                    carried(0.1, buy(10.0, 1.0, Some(ask_a(m)))),
                );
            }
            pairs(&conv, &contacts).remove(0)
        };
        let p = right_way(&|_| 2.0);
        assert_eq!(p.goods[0].before.map(f64::round), Some(69.0));
        assert_eq!(p.goods[0].wrong_way, 0);
        assert_eq!((p.goods[0].bought_judged, p.goods[0].wrong_bought), (36, 0));
        assert_eq!(p.grade().0, Grade::Amber, "{p:?}");
        // The same gap falling once trade begins, from 2 hours to 1.5: closer than before.
        let p = right_way(&|m| if m < 12 { 2.0 } else { 1.5 });
        assert_eq!(p.grade().0, Grade::Green, "{p:?}");
    }

    #[test]
    fn a_good_bought_dearer_than_the_deal_open_at_home_beyond_the_band_is_red() {
        // The first asks 2 hours, the second 1, and people of the second buy in the first at 2
        // while their deal at home asked 1: 69 points dearer, far beyond a band of about 5.
        let (conv, contacts) = record(36, |_| 2.0, 0, 10.0, 0.1, 40);
        let p = &pairs(&conv, &contacts)[0];
        let g = &p.goods[0];
        assert_eq!(
            (g.bought_judged, g.wrong_bought, g.wrong_months),
            (36, 36, 36)
        );
        assert_eq!((g.bought_no_home, g.carried_unjudged), (0, 0.0));
        assert_eq!(p.grade().0, Grade::Red);
        assert_eq!(grade(std::slice::from_ref(p)), Grade::Red);
        // The earlier measure, beside it, says the same: three years the wrong way.
        assert_eq!(g.wrong_way, 3);
        assert_eq!(g.carried_unasked, 0.0);
    }

    #[test]
    fn a_buyer_whose_home_sellers_wanted_payment_it_lacked_is_neither_way() {
        // The grain of world 1 (§9, "Grain bought dearer by the sellers' asks is bought cheaper by
        // what the buyer pays with"): the first's sellers ask 2 hours, the second's 1, and hungry
        // people of the second buy in the first, paying in what only the first's sellers take;
        // the second's cheaper sellers want what they cannot spare. By the cheapest asks on each
        // month's first day, from the dearer to the cheaper; by the deal open to each buyer at
        // home, none was: not one purchase is judged, and the pair is not red.
        let (mut conv, contacts) = record(36, |_| 2.0, 0, 10.0, 0.1, 40);
        bought_at(&mut conv, 2.0, None);
        let p = pairs(&conv, &contacts).remove(0);
        let g = &p.goods[0];
        assert_eq!(
            g.wrong_way, 3,
            "the earlier measure, shown, reads it the wrong way"
        );
        assert_eq!(
            (g.bought_judged, g.bought_no_home, g.wrong_bought),
            (0, 36, 0)
        );
        assert_ne!(p.grade().0, Grade::Red, "{p:?}");
        // One buyer of them could have bought at home, at 1.9: dearer than at home by 5.1
        // points, inside the band of about 5.7 (100 ln(1 + 0.01 ÷ 1.5) + 5). Not red.
        let first = conv.carried.values_mut().next().expect("a month");
        first.bought[0].home_h = Some(1.9);
        let p = pairs(&conv, &contacts).remove(0);
        assert_eq!((p.goods[0].bought_judged, p.goods[0].wrong_bought), (1, 0));
        assert_ne!(p.grade().0, Grade::Red, "{p:?}");
        // At 1.5 at home, 29 points cheaper than it paid: red, for that one purchase.
        let first = conv.carried.values_mut().next().expect("a month");
        first.bought[0].home_h = Some(1.5);
        let p = pairs(&conv, &contacts).remove(0);
        assert_eq!((p.goods[0].wrong_bought, p.goods[0].wrong_months), (1, 1));
        assert_eq!(p.grade().0, Grade::Red);
    }

    #[test]
    fn purchases_are_judged_one_by_one_by_month_never_netted_by_year() {
        // In one month people of the second buy in the first at 1.5 against 1 at home (40 points,
        // beyond the band); in every other month of that year people of the first buy more in
        // the second, the cheaper. Netted by year, the flow went the right way; judged at each
        // purchase, one went the wrong way.
        let (mut conv, contacts) = record(36, |_| 1.5, 0, 0.0, 0.0, 40);
        for m in 0..12 {
            if m == 5 {
                conv.carried
                    .insert((m, id(2), id(1)), carried(0.1, buy(1.0, 1.5, Some(1.0))));
            } else {
                conv.carried
                    .insert((m, id(1), id(2)), carried(0.1, buy(5.0, 1.0, Some(1.5))));
            }
        }
        let p = pairs(&conv, &contacts).remove(0);
        let g = &p.goods[0];
        assert_eq!(g.wrong_way, 0, "netted by year, the right way");
        assert_eq!(
            (g.bought_judged, g.wrong_bought, g.wrong_months),
            (12, 1, 1)
        );
        assert_eq!(p.grade().0, Grade::Red);
    }

    #[test]
    fn what_was_carried_before_purchases_were_kept_is_not_judged() {
        // A record from before schema 222 keeps what was carried but no purchase: shown as not
        // judged, its earlier measure beside it, and never red by a guess.
        let (mut conv, contacts) = record(36, |_| 2.0, 0, 10.0, 0.1, 40);
        for c in conv.carried.values_mut() {
            c.bought.clear();
        }
        let p = pairs(&conv, &contacts).remove(0);
        let g = &p.goods[0];
        assert!((g.carried_unjudged - 360.0).abs() < 1e-6, "{g:?}");
        assert_eq!(
            (g.bought_judged, g.bought_no_home, g.wrong_bought),
            (0, 0, 0)
        );
        assert_eq!(g.wrong_way, 3);
        assert_ne!(p.grade().0, Grade::Red, "{p:?}");
        // A record kept on after the load judges the purchases made since: the twelve months
        // with them, the wrong way, are red; the 240 units before, not judged.
        for (&(m, _, _), c) in conv.carried.iter_mut() {
            if m >= 24 {
                c.bought = vec![buy(10.0, 2.0, Some(1.0))];
            }
        }
        let p = pairs(&conv, &contacts).remove(0);
        let g = &p.goods[0];
        assert!((g.carried_unjudged - 240.0).abs() < 1e-6, "{g:?}");
        assert_eq!((g.bought_judged, g.wrong_bought), (12, 12));
        assert_eq!(p.grade().0, Grade::Red);
    }

    #[test]
    fn which_way_is_dearer_is_judged_by_the_cheapest_seller_in_each() {
        // The earlier measure, still shown: the first's sellers ask 2 hours at the median, the
        // second's 1, and people of the second buy in the first: by the medians, from the dearer
        // to the cheaper. But the first's cheapest seller asks 0.8 against the second's 1, and
        // the buyers paid 0.8: bought where it was cheapest.
        let (mut conv, contacts) = record(36, |_| 2.0, 0, 10.0, 0.1, 40);
        for list in conv.gaps.values_mut() {
            list[0].least_h = [0.8, 1.0];
        }
        bought_at(&mut conv, 0.8, Some(1.0));
        let p = pairs(&conv, &contacts).remove(0);
        assert_eq!(p.goods[0].wrong_way, 0, "{p:?}");
        assert_eq!(p.goods[0].wrong_bought, 0, "{p:?}");
        assert_ne!(p.grade().0, Grade::Red, "{p:?}");
        // Its gap is still the medians': 69 points.
        assert!((p.goods[0].gap - 100.0 * 2.0f64.ln()).abs() < 1e-6);
        // The first's cheapest asking 1.6, dearer than the second's beyond the band, and paid:
        // red by both measures.
        for list in conv.gaps.values_mut() {
            list[0].least_h = [1.6, 1.0];
        }
        bought_at(&mut conv, 1.6, Some(1.0));
        let p = pairs(&conv, &contacts).remove(0);
        assert_eq!(p.goods[0].wrong_way, 3, "{p:?}");
        assert_eq!(p.goods[0].wrong_bought, 36, "{p:?}");
        assert_eq!(p.grade().0, Grade::Red);
        // A record made before the least asks were kept is judged, by the earlier measure, by
        // its medians.
        for list in conv.gaps.values_mut() {
            list[0].least_h = [0.0, 0.0];
        }
        assert_eq!(pairs(&conv, &contacts)[0].goods[0].wrong_way, 3);
    }

    #[test]
    fn what_is_carried_in_a_month_one_of_the_pair_offers_none_flows_neither_way() {
        // The first asks 2 hours and the second 1, but the second offers it only every other
        // month, and its people fetch it from the first only in the months it offers none: no
        // gap stands in those months and no deal was open at home, so nothing flowed from the
        // dearer to the cheaper.
        let (mut conv, contacts) = record(48, |_| 2.0, 0, 10.0, 0.1, 40);
        for m in (1..48).step_by(2) {
            conv.gaps.remove(&(m, id(1), id(2)));
        }
        for m in (0..48).step_by(2) {
            conv.carried.remove(&(m, id(2), id(1)));
        }
        bought_at(&mut conv, 2.0, None);
        let p = pairs(&conv, &contacts).remove(0);
        let g = &p.goods[0];
        assert_eq!((g.months, g.wrong_way), (24, 0), "{g:?}");
        assert_eq!((g.bought_no_home, g.wrong_bought), (24, 0), "{g:?}");
        assert!((g.carried - 240.0).abs() < 1e-6 && (g.carried_unasked - 240.0).abs() < 1e-6);
        assert_ne!(p.grade().0, Grade::Red, "{p:?}");
        // Fetched once in a month the second offered it too, from the dearer while its deal at
        // home asked 1: red.
        conv.carried
            .insert((10, id(2), id(1)), carried(0.1, buy(1.0, 2.0, Some(1.0))));
        let p = pairs(&conv, &contacts).remove(0);
        assert_eq!(p.goods[0].wrong_way, 1, "{p:?}");
        assert_eq!(p.goods[0].wrong_bought, 1, "{p:?}");
        assert!((p.goods[0].carried_unasked - 240.0).abs() < 1e-6);
        assert_eq!(p.grade().0, Grade::Red);
    }
}
