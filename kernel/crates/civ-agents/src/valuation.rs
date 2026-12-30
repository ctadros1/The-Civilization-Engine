//! A durable valued over its discounted life (`docs/briefs/deferred-mechanisms.md` part C;
//! ADR-0048).
//!
//! A saving of so many hours a year, for as many years as the work lasts, is worth
//! [`ValuationParams::durable_years`] of that life: the present weight of one hour a year saved
//! over it, a continuous stream starting now, with present bias applied once to the whole of it
//! (research 04-07 §1.6). The labour is spent now and is not discounted. With a rate of 0 and no
//! present bias the years are the life itself, exactly.
//!
//! The owner's decisions of 2026-12-16 (item 4) keep lifetime discounting an experiment: the
//! reviews that weigh a work against its labour (wells, mills, engines, lines) count their years
//! whole, as they did.

/// How a people weighs future years of a durable's savings against work now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValuationParams {
    /// The long-run discount rate `r`, a year, continuously compounded (research 04-07 §2.2: a
    /// design prior of 0.05, range 0 to 0.20). 0 is no discounting.
    pub discount_rate_per_year: f64,
    /// Present bias `β`, applied once to every future year (research 04-07 §2.2: 0.9 for effort
    /// and immediate consumption, range 0.8 to 1.0; Augenblick et al. 2015: 0.888 for effort).
    /// 1 is none.
    pub present_bias: f64,
}

impl ValuationParams {
    /// Every year counted whole, as the reviews of works count them.
    pub const OFF: ValuationParams = ValuationParams {
        discount_rate_per_year: 0.0,
        present_bias: 1.0,
    };

    /// The research's starting values (04-07 §2.2).
    pub const PRIORS: ValuationParams = ValuationParams {
        discount_rate_per_year: 0.05,
        present_bias: 0.9,
    };

    /// Whether future years weigh less than now.
    pub fn discounts(&self) -> bool {
        self.discount_rate_per_year != 0.0 || self.present_bias != 1.0
    }

    /// The present weight, in years, of one hour a year saved over `life` years:
    /// `β (1 − e^{−r L}) / r`, and `β L` when `r` is 0. With neither it is `life`, exactly.
    /// With discounting, a life of 0 or less (or not a number) weighs nothing.
    pub fn durable_years(&self, life: f64) -> f64 {
        if !self.discounts() {
            return life;
        }
        if life.is_nan() || life <= 0.0 {
            return 0.0;
        }
        let r = self.discount_rate_per_year;
        if r == 0.0 {
            self.present_bias * life
        } else {
            self.present_bias * -(-r * life).exp_m1() / r
        }
    }

    /// Why these values are refused, if they are: the content's ranges (a rate at least 0 and
    /// below 1, a present bias above 0 and at most 1).
    pub fn problem(&self) -> Option<String> {
        let (r, b) = (self.discount_rate_per_year, self.present_bias);
        if !(r.is_finite() && (0.0..1.0).contains(&r)) {
            return Some(format!(
                "the discount rate must be at least 0 and below 1 (got {r})"
            ));
        }
        if !(b.is_finite() && b > 0.0 && b <= 1.0) {
            return Some(format!(
                "the present bias must be above 0 and at most 1 (got {b})"
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Brief C5, scene 2: the function.
    #[test]
    fn durable_years_is_the_discounted_weight_of_a_life() {
        let v = ValuationParams::PRIORS;
        assert_eq!(v.durable_years(0.0), 0.0);
        let expected = 0.9 * (1.0 - (-0.5f64).exp()) / 0.05;
        assert!(
            (v.durable_years(10.0) - expected).abs() < 1e-6,
            "{expected}"
        );
        assert!((v.durable_years(10.0) - 7.082).abs() < 1e-3);
        let mut last = 0.0;
        for l in 1..=200 {
            let l = f64::from(l) * 0.5;
            let y = v.durable_years(l);
            assert!(y > last, "increasing at {l}");
            assert!(y <= v.present_bias * l, "never above β·L at {l}");
            last = y;
        }
        let no_rate = ValuationParams {
            discount_rate_per_year: 0.0,
            present_bias: 0.9,
        };
        assert_eq!(no_rate.durable_years(12.0), 0.9 * 12.0);
        // The brief's table, durable_years(L) / L at r 0.05 and β 0.9.
        for (l, ratio) in [
            (8.0, 0.74),
            (10.0, 0.71),
            (15.0, 0.63),
            (50.0, 0.33),
            (100.0, 0.18),
        ] {
            assert!((v.durable_years(l) / l - ratio).abs() < 0.005, "{l}");
        }
    }

    #[test]
    fn values_out_of_range_are_refused() {
        assert_eq!(ValuationParams::PRIORS.problem(), None);
        assert_eq!(ValuationParams::OFF.problem(), None);
        for (r, b) in [
            (1.0, 0.9),
            (-0.1, 0.9),
            (0.05, 0.0),
            (0.05, 1.1),
            (f64::NAN, 1.0),
        ] {
            let v = ValuationParams {
                discount_rate_per_year: r,
                present_bias: b,
            };
            assert!(v.problem().is_some(), "{r}, {b}");
        }
    }

    // Brief C5, scene 1: undiscounted is the life, bit for bit.
    #[test]
    fn without_discounting_the_years_are_the_life_itself() {
        let off = ValuationParams::OFF;
        assert!(!off.discounts());
        for l in [0.0, 1e-9, 0.3, 7.0, 12.5, 50.0, 100.0, f64::MAX] {
            assert_eq!(off.durable_years(l).to_bits(), l.to_bits(), "{l}");
        }
    }
}
