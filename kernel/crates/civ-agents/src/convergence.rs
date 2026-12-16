//! The convergence record (M5b slice AQ, ADR-0019 §7): monthly, per pair of settlements lived in,
//! the asks and realised prices of each good offered in both, and what people of each carried
//! home from the other's market, each purchase with the deal its buyer had open at home then.
//! Saved, because markets' tallies fade and offers change; the dashboard's price convergence row
//! and the demo read it.

use std::collections::BTreeMap;

use civ_core::PermanentId;

/// One good offered in both settlements of a pair at a month's end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodGap {
    /// By index in the catalog's goods.
    pub good: u16,
    /// The median of its sellers' asks in each settlement (the pair's first, then second),
    /// hours of the seller's own work a unit.
    pub ask_h: [f32; 2],
    /// What a unit fetched in each that month, hours of its sellers' work, or -1 where none sold.
    pub paid_h: [f32; 2],
    /// The least of its sellers' asks in each, hours of the seller's own work a unit: what a
    /// buyer who went to the cheapest of them would be asked (0 in a record made before it was
    /// kept).
    pub least_h: [f32; 2],
}

/// One purchase at another settlement's door, with the deal its buyer had open at home at the
/// time (schema 222; the owner's decisions of 2026-12-10, item 6: price convergence measured at
/// the actual purchase).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bought {
    /// By index in the catalog's goods.
    pub good: u16,
    pub units: f32,
    /// What the seller's terms said a unit was worth to it, hours of its own work.
    pub ask_h: f32,
    /// The same of the deal the buyer would have taken at home then for the good, by its own
    /// weighing of its neighbours' offers it could pay for with what it held: `None` when no
    /// neighbour offered it one.
    pub home_h: Option<f32>,
}

impl Bought {
    /// How much dearer the purchase was than the deal open to its buyer at home, points
    /// (100 × ln(ask paid ÷ ask at home)): below 0 when it was the cheaper. `None` when no deal
    /// was open at home, so the purchase is neither way, and when either ask is nothing, which
    /// no gap in points can be taken of (the month's gaps leave such asks out too).
    pub fn dearer_than_home(&self) -> Option<f64> {
        let home = f64::from(self.home_h?);
        let paid = f64::from(self.ask_h);
        (home > 0.0 && paid > 0.0).then(|| 100.0 * (paid / home).ln())
    }
}

/// What people of one settlement carried home from another's market in a month.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carried {
    /// Trips to its sellers' doors, those that bought nothing too.
    pub trips: u32,
    /// Hours walked there and back on them.
    pub walk_h: f32,
    /// Units bought, by good (in good order).
    pub goods: Vec<(u16, f32)>,
    /// Each purchase, in the order made (schema 222). A record made before them has none, and
    /// what it carried is not judged against a deal at home.
    pub bought: Vec<Bought>,
}

/// The record, by month (see [`crate::market::month_of`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Convergence {
    /// By `(month, a, b)`, `a` before `b`: each good offered in both at the month's end, in good
    /// order.
    pub gaps: BTreeMap<(u32, PermanentId, PermanentId), Vec<GoodGap>>,
    /// By `(month, from, to)`: what people of `from` carried home from `to`'s market.
    pub carried: BTreeMap<(u32, PermanentId, PermanentId), Carried>,
}

impl Convergence {
    /// People of `from` walked to a seller's door in `to` and home, `walk_h` hours, in `month`.
    pub fn trip(&mut self, month: u32, from: PermanentId, to: PermanentId, walk_h: f64) {
        let c = self.carried.entry((month, from, to)).or_default();
        c.trips += 1;
        c.walk_h += walk_h.max(0.0) as f32;
    }

    /// People of `from` made purchase `bought` in `to`'s market in `month`.
    pub fn carry(&mut self, month: u32, from: PermanentId, to: PermanentId, bought: Bought) {
        let c = self.carried.entry((month, from, to)).or_default();
        let good = bought.good;
        match c.goods.binary_search_by_key(&good, |&(g, _)| g) {
            Ok(i) => c.goods[i].1 += bought.units,
            Err(i) => c.goods.insert(i, (good, bought.units)),
        }
        c.bought.push(bought);
    }

    /// What is wrong with the record.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (&(month, a, b), gaps) in &self.gaps {
            if a >= b {
                out.push(format!("month {month}: a pair recorded as {a} and {b}"));
            }
            if gaps.windows(2).any(|w| w[0].good >= w[1].good) {
                out.push(format!("month {month}: {a} and {b}'s goods out of order"));
            }
            if gaps
                .iter()
                .any(|g| g.ask_h.iter().any(|x| !(x.is_finite() && *x > 0.0)))
            {
                out.push(format!("month {month}: {a} and {b} with an ask of nothing"));
            }
            if gaps.iter().any(|g| {
                g.least_h
                    .iter()
                    .zip(g.ask_h)
                    .any(|(&l, a)| !(l.is_finite() && l >= 0.0 && l <= a))
            }) {
                out.push(format!(
                    "month {month}: {a} and {b} with a least ask beyond its median"
                ));
            }
        }
        for (&(month, from, to), c) in &self.carried {
            if from == to {
                out.push(format!("month {month}: {from} carried from itself"));
            }
            if c.goods.windows(2).any(|w| w[0].0 >= w[1].0) {
                out.push(format!(
                    "month {month}: goods carried from {to} out of order"
                ));
            }
            if c.bought.iter().any(|b| {
                !(b.units.is_finite() && b.units > 0.0 && b.ask_h.is_finite() && b.ask_h >= 0.0)
                    || b.home_h.is_some_and(|h| !(h.is_finite() && h >= 0.0))
                    || c.goods.binary_search_by_key(&b.good, |&(g, _)| g).is_err()
            }) {
                out.push(format!(
                    "month {month}: a purchase from {to} of nothing, for nothing or not carried"
                ));
            }
        }
        out
    }
}

/// The median of `xs` (not empty).
pub fn median(xs: &mut [f64]) -> f64 {
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    if n % 2 == 1 {
        xs[n / 2]
    } else {
        (xs[n / 2 - 1] + xs[n / 2]) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("non-zero")
    }

    #[test]
    fn trips_and_what_they_carried_add_up_by_month_and_direction() {
        let mut c = Convergence::default();
        let bought = |good, units, home_h| Bought {
            good,
            units,
            ask_h: 2.0,
            home_h,
        };
        c.trip(5, id(1), id(2), 3.5);
        c.carry(5, id(1), id(2), bought(8, 20.0, None));
        c.trip(5, id(1), id(2), 3.0);
        c.carry(5, id(1), id(2), bought(3, 1.0, Some(1.0)));
        c.carry(5, id(1), id(2), bought(8, 10.0, Some(4.0)));
        c.trip(5, id(2), id(1), 3.0);
        let there = &c.carried[&(5, id(1), id(2))];
        assert_eq!(there.trips, 2);
        assert!((there.walk_h - 6.5).abs() < 1e-6);
        assert_eq!(there.goods, vec![(3, 1.0), (8, 30.0)]);
        // Each purchase in the order made, with the deal open at home then.
        let dearer: Vec<Option<f64>> = there.bought.iter().map(Bought::dearer_than_home).collect();
        assert_eq!(dearer[0], None, "no deal open at home: neither way");
        assert!((dearer[1].expect("open") - 100.0 * 2.0f64.ln()).abs() < 1e-9);
        assert!((dearer[2].expect("open") + 100.0 * 2.0f64.ln()).abs() < 1e-9);
        // An ask of nothing on either side is put in no points.
        assert_eq!(bought(3, 1.0, Some(0.0)).dearer_than_home(), None);
        assert_eq!(c.carried[&(5, id(2), id(1))].goods, vec![]);
        assert!(c.problems().is_empty());
        // A purchase of a good it did not carry is a fault of the record.
        c.carried
            .get_mut(&(5, id(1), id(2)))
            .expect("there")
            .bought
            .push(bought(9, 1.0, None));
        assert_eq!(c.problems().len(), 1, "{:?}", c.problems());
    }

    #[test]
    fn the_median_of_an_odd_and_an_even_count() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), 2.5);
    }
}
