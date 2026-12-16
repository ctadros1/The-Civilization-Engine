//! A durable valued over its discounted life (`docs/briefs/deferred-mechanisms.md` part C), an
//! experiment behind a switch (the owner's decisions on the designs of 2026-12-16, item 4).
//!
//! Every decision that weighs a durable work against its labour counts the yearly saving times
//! the years it is weighed over. Those years are [`ValuationParams::durable_years`] of the
//! work's life: the present weight of one hour a year saved over the life, a continuous stream
//! starting now, with present bias applied once to the whole future stream (research 04-07
//! §1.6). The labour is spent now and is not discounted. With a rate of 0 and no present bias
//! (the switch off, the default) the years are the life itself, exactly, and nothing changes.

/// How a people weighs future years of a durable's savings against work now (the people
/// profile's optional `[valuation]`; an experiment, with no content API number until adopted).
/// Absent, the switch is off: a rate of 0 and a present bias of 1, today's undiscounted weighing.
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
    /// The switch off: today's undiscounted weighing.
    pub const OFF: ValuationParams = ValuationParams {
        discount_rate_per_year: 0.0,
        present_bias: 1.0,
    };

    /// The research's starting values (04-07 §2.2), the switch on.
    pub const PRIORS: ValuationParams = ValuationParams {
        discount_rate_per_year: 0.05,
        present_bias: 0.9,
    };

    /// Whether future years weigh less than now: false with the switch off.
    pub fn discounts(&self) -> bool {
        self.discount_rate_per_year != 0.0 || self.present_bias != 1.0
    }

    /// The present weight, in years, of one hour a year saved over `life` years:
    /// `β (1 − e^{−r L}) / r`, and `β L` when `r` is 0. With the switch off it is `life`, exactly.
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
}

impl ValuationParams {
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

    /// The switch as a command line gives it: `on` (the research's priors, 0.05 and 0.9), `off`,
    /// or `RATE,BIAS` (e.g. `0.02,1`).
    pub fn parse(text: &str) -> Result<ValuationParams, String> {
        let v = match text.trim() {
            "on" => ValuationParams::PRIORS,
            "off" => ValuationParams::OFF,
            pair => {
                let (r, b) = pair
                    .split_once(',')
                    .ok_or_else(|| format!("`on`, `off` or RATE,BIAS, not `{pair}`"))?;
                let num = |x: &str| {
                    x.trim()
                        .parse::<f64>()
                        .map_err(|_| format!("`{x}` is not a number"))
                };
                ValuationParams {
                    discount_rate_per_year: num(r)?,
                    present_bias: num(b)?,
                }
            }
        };
        match v.problem() {
            Some(p) => Err(p),
            None => Ok(v),
        }
    }
}

impl Default for ValuationParams {
    fn default() -> ValuationParams {
        ValuationParams::OFF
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
    fn the_switch_parses_as_a_command_line_gives_it() {
        assert_eq!(ValuationParams::parse("on"), Ok(ValuationParams::PRIORS));
        assert_eq!(ValuationParams::parse("off"), Ok(ValuationParams::OFF));
        assert_eq!(
            ValuationParams::parse("0.02, 1"),
            Ok(ValuationParams {
                discount_rate_per_year: 0.02,
                present_bias: 1.0,
            })
        );
        for bad in [
            "", "0.05", "1.0,0.9", "-0.1,0.9", "0.05,0", "0.05,1.1", "x,0.9", "NaN,1",
        ] {
            assert!(ValuationParams::parse(bad).is_err(), "{bad}");
        }
    }

    /// Reads of a life in the people's decisions that are not weighed through
    /// [`ValuationParams::durable_years`] on their own line, each with why: `(file, text)`.
    const NOT_WEIGHED_HERE: [(&str, &str); 13] = [
        // The public works hold the years already discounted where they are made, so their
        // pooled worth and a vote's share spread over them read them as they are.
        ("polity.rs", "p.life.max(1e-9)"),
        ("wells.rs", "* self.life -"),
        ("way_works.rs", "* self.life -"),
        ("levees.rs", "* self.life -"),
        ("crossings.rs", "* self.life -"),
        ("wells.rs", "(p.site, p.saves, p.life)"),
        // A sewer's cells wearing out a month at a time: its life as the ground wears it.
        ("sewers.rs", ".map(|d| f64::from(d.life_years))"),
        // The years left of a sewer's life, the argument of the call on the line above.
        ("sewers.rs", "f64::from(def.life_years)"),
        // The lives a way work's hours are spread over, inside the call that weighs them.
        ("way_works.rs", "passing_life_years"),
        // A rule for building weighed over a horizon, not a durable's life (left out).
        ("rules.rs", "rp.horizon_years.max(1e-9)"),
        ("crossings.rs", "use crate::bridge::"),
        // A worn vehicle's worth with the switch off, as before.
        ("boating.rs", "def.life_years).max(def.labour_h) * left"),
        ("trust.rs", "half_life_years"),
    ];

    // Brief C5, scene 3's check: every read of a life in the people's decisions is weighed
    // through `durable_years`, or is listed above with why, so none is missed.
    #[test]
    fn every_life_a_decision_reads_is_weighed_or_listed() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/population");
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .expect("the population's sources")
            .map(|e| e.expect("an entry").path())
            .collect();
        files.push(concat!(env!("CARGO_MANIFEST_DIR"), "/src/population.rs").into());
        files.sort();
        let mut unlisted = Vec::new();
        let mut used = [false; NOT_WEIGHED_HERE.len()];
        for path in &files {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let text = std::fs::read_to_string(path).expect("a source");
            for (i, line) in text.lines().enumerate() {
                let code = line.trim_start();
                if code.starts_with("//") || code.contains("durable_years") {
                    continue;
                }
                let reads = code.contains("life_years")
                    || code.contains("horizon_years")
                    || code.match_indices(".life").any(|(k, _)| {
                        !code[k + 5..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
                    });
                if !reads {
                    continue;
                }
                match NOT_WEIGHED_HERE
                    .iter()
                    .position(|(f, t)| *f == name && code.contains(t))
                {
                    Some(k) => used[k] = true,
                    None => unlisted.push(format!("{name}:{}: {code}", i + 1)),
                }
            }
        }
        assert!(unlisted.is_empty(), "lives read unweighed: {unlisted:#?}");
        for (k, u) in used.iter().enumerate() {
            assert!(u, "listed but not found: {:?}", NOT_WEIGHED_HERE[k]);
        }
    }

    // Brief C5, scene 1: the switch off is today's numbers, bit for bit.
    #[test]
    fn the_switch_off_is_the_life_itself() {
        let off = ValuationParams::default();
        assert!(!off.discounts());
        for l in [0.0, 1e-9, 0.3, 7.0, 12.5, 50.0, 100.0, f64::MAX] {
            assert_eq!(off.durable_years(l).to_bits(), l.to_bits(), "{l}");
        }
    }
}
