//! The outlook's seed probe (plan §8 37, eighth item; report only, never saved): at each night's
//! giving-up reckoning, what a household holds of food in hand and of seed kept back, and what
//! it drew; and, as a side reckoning that changes nothing, what it would have drawn had its food
//! set counted the seed it holds as food in hand (walk food included), or the crop that seed would
//! sow (not walk food), on both sides alike: the doors, staying's coverage and every plan's
//! screen and coverage. The same keyed draws as the rule's. Read by no decision; counted afresh
//! after a load.

use super::life::leave_chance;
use super::*;
use crate::giving_up::ScreenFail;

/// The other food sets the probe reckons beside the rule built (food in hand without seed):
/// the seed held counted as food in hand, the crop the seed held would sow, and the rule's with
/// the seed a move carries eaten on the walk where food in hand falls short of it (walk food
/// only: the rule's doors and coverage). The last has been the rule since 2026-12-18 (§9, "The
/// seed a move carries is walk food"): it now draws what the rule draws, and the first two are
/// reckoned against food in hand without seed, as the probe found them.
pub const SEED_VARIANTS: usize = 3;

/// Why a household reconsidered: its hazard fired, or its outlook alone was short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedWhy {
    Hazard,
    Outlook,
}

/// What a reckoning came to: not reconsidering at all, or what it drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedDecision {
    /// It did not reconsider: it stays without weighing.
    NotWeighed,
    /// It drew staying with another plan open, or with none.
    Stayed,
    Trapped,
    /// It drew a settlement, or an exit, within the day's bound.
    Place,
    Exit,
    /// It drew a plan beyond the bound and stayed.
    Held,
}

impl SeedDecision {
    pub const ALL: [SeedDecision; 6] = [
        SeedDecision::NotWeighed,
        SeedDecision::Stayed,
        SeedDecision::Trapped,
        SeedDecision::Place,
        SeedDecision::Exit,
        SeedDecision::Held,
    ];

    /// Its place in [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// Whether it leaves: a settlement or an exit drawn within the bound.
    pub fn leaves(self) -> bool {
        matches!(self, SeedDecision::Place | SeedDecision::Exit)
    }
}

/// One reconsidering under the rule, as the probe saw it.
#[derive(Clone, Debug)]
pub struct SeedSample {
    pub household: PermanentId,
    pub day: i64,
    pub why: SeedWhy,
    /// Food in hand, seed held (goods kept back) and of it the seed protected for sowing
    /// (`protected_seed_of`), each in days of the household's need a head.
    pub food_days: f64,
    pub seed_days: f64,
    pub protected_days: f64,
    /// What it drew under the rule, and under each variant ([`SeedDecision::NotWeighed`] where
    /// the variant's doors stay shut or its hazard does not fire).
    pub real: SeedDecision,
    pub cf: [SeedDecision; SEED_VARIANTS],
    /// Plans refused at the provisions screen under the rule that pass the whole screen with
    /// seed counted as walk food, tonight: to settlements, to exits.
    pub refused_for_seed: [u32; 2],
}

/// A household's reckoning at tonight's doors (set in `departures`, read as it reconsiders).
#[derive(Clone, Copy, Debug)]
pub(super) struct SeedNight {
    pub household: PermanentId,
    /// Why it reconsiders under the rule, if it does.
    pub why: Option<SeedWhy>,
    /// Why each variant would have it reconsider, if it would, and staying's coverage under each.
    pub cf: [Option<SeedWhy>; SEED_VARIANTS],
    pub stay: [f64; SEED_VARIANTS],
    pub food_days: f64,
    pub seed_days: f64,
    pub protected_days: f64,
    /// Kcal of food the crop one kilogram of seed would sow brings, net of its own seed.
    pub crop_kcal_per_kg: f64,
    /// What its fields should bring, in shares of a year's need (`stake`, as `departures` has it).
    pub stake: f64,
    /// Doors the seed changed (the seed variant): the hazard's shut, the outlook's opened.
    pub hazard_shut: bool,
    pub outlook_opened: bool,
}

/// A plan as a variant screens it: where it goes, whether within the bound, its pessimistic
/// coverage, score and viability.
#[derive(Clone, Copy, Debug)]
pub(super) struct CfPlan {
    pub staying: bool,
    pub exit: bool,
    pub within: bool,
    pub pess: f64,
    pub value: f64,
    pub viable: bool,
}

/// The outlook's seed probe: counters and samples, never saved.
#[derive(Debug, Default)]
pub struct SeedProbe {
    /// Switched off: nothing is reckoned (for the scene that shows the probe changes nothing).
    pub off: bool,
    /// Every reconsidering under the rule.
    pub samples: Vec<SeedSample>,
    /// Households that reconsidered under a variant and not under the rule, each variant (not
    /// weighed further: their plans would need routes the rule's night never asked for).
    pub variant_only: [u64; SEED_VARIANTS],
    /// Of them, by why under the variant: the hazard, the outlook.
    pub variant_only_why: [[u64; 2]; SEED_VARIANTS],
    /// Of them, food in hand and seed held, days a head, each variant.
    pub variant_only_days: [Vec<(f64, f64)>; SEED_VARIANTS],
    /// Of them, each weighed as it would under its variant (read only: routes not kept): the
    /// variant, why, food in hand and seed held a head, and what it would draw.
    pub variant_weighed: Vec<(usize, PermanentId, SeedWhy, f64, f64, SeedDecision)>,
    /// Doors the seed changed on households that reckoned tonight: the hazard's shut (out of food
    /// without seed, not with it), the outlook's opened (a day's food only with seed).
    pub hazard_shut: u64,
    pub outlook_opened: u64,
    /// Plans refused at the provisions screen under the rule: to settlements, to exits; and of
    /// them those that pass the whole screen with seed counted as walk food.
    pub provisions_refused: [u64; 2],
    pub provisions_seed_pass: [u64; 2],
    /// Households refused so, at their first such refusal: who, the day, and its members then.
    pub refused: Vec<(PermanentId, i64, Vec<PermanentId>)>,
    /// Reckonings where a variant would weigh exits the rule held back unscreened (should be 0:
    /// a variant's food set is never smaller than the rule's).
    pub exits_unscreened: u64,
    /// Households whose own reckoning of the doors disagreed with the rule's (should be 0).
    pub mismatched: u64,
    /// Tonight's reckonings, the household being weighed, what the screen last found under each
    /// variant, and each weighed household's decisions and refusals.
    pub(super) tonight: Vec<SeedNight>,
    pub(super) current: Option<SeedNight>,
    pub(super) last: Option<[Result<CfPlan, ScreenFail>; SEED_VARIANTS]>,
    pub(super) eligible: Option<[(Vec<CfPlan>, bool); SEED_VARIANTS]>,
    pub(super) refused_now: [u32; 2],
    /// Whether the household weighed is weighed by the probe alone (routes read, not kept).
    pub(super) dry: bool,
    pub(super) decided: Vec<(
        PermanentId,
        SeedDecision,
        [SeedDecision; SEED_VARIANTS],
        [u32; 2],
    )>,
}

impl SeedProbe {
    /// The night's reckoning of household `household`, if it reckoned at the doors tonight.
    pub(super) fn night_of(&self, household: PermanentId) -> Option<SeedNight> {
        self.tonight
            .iter()
            .find(|n| n.household == household)
            .copied()
    }

    /// Tonight's decision of household `household` (the later pass's replaces the first's).
    pub(super) fn decide(
        &mut self,
        household: PermanentId,
        real: SeedDecision,
        cf: [SeedDecision; SEED_VARIANTS],
        refused: [u32; 2],
    ) {
        self.decided.retain(|d| d.0 != household);
        self.decided.push((household, real, cf, refused));
    }

    /// The night is over: each household that reckoned is counted, and tonight's state cleared.
    /// `actual`: the households that reconsidered under the rule.
    pub(super) fn end_night(&mut self, day: i64, actual: &[PermanentId]) {
        let tonight = std::mem::take(&mut self.tonight);
        let decided = std::mem::take(&mut self.decided);
        for n in tonight {
            self.hazard_shut += u64::from(n.hazard_shut);
            self.outlook_opened += u64::from(n.outlook_opened);
            let reconsidered = actual.contains(&n.household);
            if reconsidered != n.why.is_some() {
                self.mismatched += 1;
            }
            match n.why {
                Some(why) => {
                    let Some(&(_, real, mut cf, refused)) =
                        decided.iter().find(|d| d.0 == n.household)
                    else {
                        self.mismatched += 1;
                        continue;
                    };
                    for (v, c) in cf.iter_mut().enumerate() {
                        if n.cf[v].is_none() {
                            *c = SeedDecision::NotWeighed;
                        }
                    }
                    self.samples.push(SeedSample {
                        household: n.household,
                        day,
                        why,
                        food_days: n.food_days,
                        seed_days: n.seed_days,
                        protected_days: n.protected_days,
                        real,
                        cf,
                        refused_for_seed: refused,
                    });
                }
                None => {
                    for (v, why) in n.cf.iter().enumerate() {
                        if let Some(why) = why {
                            self.variant_only[v] += 1;
                            self.variant_only_why[v][usize::from(*why == SeedWhy::Outlook)] += 1;
                            self.variant_only_days[v].push((n.food_days, n.seed_days));
                        }
                    }
                }
            }
        }
        self.current = None;
        self.last = None;
        self.eligible = None;
        self.refused_now = [0; 2];
    }
}

/// Days of need a head that `kcal` makes for a household of `members` at `daily` kcal a head.
pub(super) fn days_a_head(kcal: f64, members: usize, daily: f64) -> f64 {
    kcal / (members.max(1) as f64 * daily).max(1.0)
}

impl Population {
    /// Household `household`'s reckoning at tonight's doors as `departures` makes it, and again
    /// with its seed counted (as food in hand, and as the crop it would sow): none where no door
    /// opens under any of them, or a crop ripening keeps it from weighing. Reads only;
    /// `villages` caches each settlement's spare and short as `departures` does.
    pub(super) fn seed_night(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        day: i64,
        villages: &mut Vec<(PermanentId, f64, usize)>,
    ) -> Option<SeedNight> {
        use crate::demography::{Draw, life_rng};
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let h = &params.household;
        let gp = &params.giving_up;
        let crops = farm::Crops::of(ctx.catalog, params);
        let x = self.household(household)?;
        if x.members.is_empty() || self.moves.contains_key(&household) {
            return None;
        }
        let need = x.members.len() as f64 * h.daily_kcal_per_person;
        let stores = stores_now(x, now, params, goods);
        let food = self.food_with_herd(ctx, x, &stores, stock_kcal(&stores, goods));
        let seed = reserve_food_kcal(&stores, goods);
        let worn = || {
            x.members
                .iter()
                .filter_map(|m| self.person(*m))
                .map(|p| depleted(p, now, params))
                .sum::<f64>()
                / x.members.len() as f64
        };
        let night = || {
            outlook_night(ctx.seed, household, day, gp.outlook_review_days)
                && self
                    .lived_here_since(household)
                    .is_some_and(|since| (day - since) as f64 >= gp.outlook_review_days)
        };
        // The rule's doors, and the seed variant's (food in hand with seed); the crop variant's
        // doors are the rule's (a crop to come is not food in hand).
        let hungry = food < need && worn() >= h.leave_at_depletion;
        let review = food >= need && night();
        let food_s = food + seed;
        let hungry_s = food_s < need && worn() >= h.leave_at_depletion;
        let review_s = food_s >= need && night();
        if !hungry && !review && !hungry_s && !review_s {
            return None;
        }
        let fields = || self.fields_of(ctx.land, household);
        let coming = crops.is_some_and(|c| {
            fields().any(|f| {
                c.feeding(f).is_some_and(|own| match f.stage {
                    FieldStage::Sown => {
                        (f.ripe_day(own) - day) as f64 <= h.leave_unless_ripe_within_days
                    }
                    FieldStage::Reaped => true,
                    _ => false,
                })
            })
        });
        if coming {
            return None;
        }
        let settlement = x.settlement;
        let (spare, short) = match settlement {
            Some(s) => match villages.iter().find(|v| v.0 == s) {
                Some(v) => (v.1, v.2),
                None => {
                    let (spare, short) = self.village_food(ctx, s);
                    villages.push((s, spare, short));
                    (spare, short)
                }
            },
            None => (0.0, 1),
        };
        let spare = (spare - self.spare_food_of(ctx, x)).max(0.0);
        let short = short.max(1) as f64;
        let relief = settlement
            .and_then(|s| self.polity_of(s))
            .map_or(0.0, |pi| {
                let p = &self.polities[pi];
                let knows = p
                    .in_force(
                        &ctx.catalog.policies,
                        crate::polity::PolicyKind::CommonStore,
                    )
                    .any(|l| x.members.iter().any(|&m| l.knows(m)));
                if knows {
                    stock_kcal(&p.stores, goods)
                } else {
                    0.0
                }
            });
        let wait = crops.map_or(365.0, |c| farm::days_to_harvest(&c, fields(), day));
        // The crop a kilogram of seed would sow brings, net of its own seed, kcal.
        let crop_kcal_per_kg = crops.map(|c| c.grain()).map_or(0.0, |c| {
            let kcal = goods.get(c.good).map_or(0.0, |g| g.kcal_per_kg);
            if c.seed_kg_per_ha > 0.0 {
                (c.yield_kg_per_ha / c.seed_kg_per_ha - 1.0).max(0.0) * kcal
            } else {
                0.0
            }
        });
        let seed_kg: f64 = stores
            .iter()
            .zip(goods)
            .filter(|(_, g)| g.purpose == crate::params::GoodUse::Food && g.kept_back())
            .map(|(kg, _)| kg.max(0.0))
            .sum();
        let crop_kcal = seed_kg * crop_kcal_per_kg;
        let covers_of =
            |food: f64| (food + (spare + relief) / short) / need.max(1.0) / wait.max(1.0);
        let covers = covers_of(food);
        let covers_s = covers_of(food_s);
        let covers_c = covers_of(food + crop_kcal);
        let stake = self
            .outlook(ctx, household)
            .map_or(0.0, |o| o.harvest / o.year_need.max(1.0));
        let u = || life_rng(ctx.seed, household, day, Draw::Leave).next_f64();
        let why = |hungry: bool, review: bool, covers: f64| {
            let outlook = review && covers < gp.outlook_short;
            let fires = hungry && u() < leave_chance(1.0 - covers, stake, h);
            if fires {
                Some(SeedWhy::Hazard)
            } else if outlook {
                Some(SeedWhy::Outlook)
            } else {
                None
            }
        };
        let rule = why(hungry, review, covers);
        let cf = [
            why(hungry_s, review_s, covers_s),
            why(hungry, review, covers_c),
            rule,
        ];
        if rule.is_none() && cf.iter().all(Option::is_none) {
            return None;
        }
        let members = x.members.len();
        let daily = h.daily_kcal_per_person;
        let protected = self
            .protected_seed_of(ctx, household)
            .into_iter()
            .filter_map(|(g, kg)| Some(kg.min(stores.get(g)?.max(0.0)) * goods.get(g)?.kcal_per_kg))
            .fold(0.0, |all, kcal| all + kcal);
        Some(SeedNight {
            household,
            why: rule,
            cf,
            stay: [covers_s.min(1.0), covers_c.min(1.0), covers.min(1.0)],
            food_days: days_a_head(food, members, daily),
            seed_days: days_a_head(seed, members, daily),
            protected_days: days_a_head(protected, members, daily),
            crop_kcal_per_kg,
            stake,
            hazard_shut: hungry && !hungry_s,
            outlook_opened: review_s && !review,
        })
    }
}
