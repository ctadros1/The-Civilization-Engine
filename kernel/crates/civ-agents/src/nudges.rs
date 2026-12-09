//! Counters for the NUDGE revisits no dashboard row could read (plan §8 36, twelfth): the hearth
//! under a day's burning, recipes with a heat short of fuel, the works' fuel kept, the stubble
//! bar's reach and hired threshing and sowing against the window; and, for its thirtieth (b) and
//! (d), whom the hearth's keep holds back from a heated recipe and for how long, and the sheaves
//! and pay behind threshers hired early. Kept only while switched on (a run setting), never
//! saved, and read by no decision.

use std::collections::{BTreeMap, BTreeSet};

use civ_core::PermanentId;
use civ_core::time::DAYS_PER_YEAR;

use crate::params::{Behavior, GoodDef, GoodUse, RecipeDef};

/// What a heated recipe's first output is, for the counters (§8 36, thirtieth (b)): fired clay
/// (pots, bricks, tiles), metal (smelted, fined, forged, rolled or struck), lime (quicklime and
/// clinker), or other (charcoal, coke, food, lamps, ...).
pub const KINDS: [&str; 4] = ["pottery", "metal", "lime", "other"];

/// The first outputs counted as each of [`KINDS`] but the last, by content id.
const KIND_IDS: [&[&str]; 3] = [
    &["core:good/pot", "core:good/brick", "core:good/roof_tile"],
    &[
        "core:good/copper",
        "core:good/iron",
        "core:good/iron_bloom",
        "core:good/pig_iron",
        "core:good/reinforcing_bar",
        "core:good/steel_section",
        "core:good/coin",
    ],
    &["core:good/quicklime", "core:good/cement_clinker"],
];

/// The index in [`KINDS`] of recipe `r`'s first output.
pub fn kind_of(goods: &[GoodDef], r: &RecipeDef) -> usize {
    let Some(id) = r
        .outputs
        .first()
        .and_then(|&(g, _)| goods.get(g))
        .map(|d| d.id.as_str())
    else {
        return 3;
    };
    KIND_IDS
        .iter()
        .position(|ids| ids.contains(&id))
        .unwrap_or(3)
}

/// The bands of a household's sheaves, in hours of threshing, against its workable hours left in
/// the window at a peak's hours (§8 36, thirtieth (d)).
pub const SHEAF_BANDS: [&str; 3] = ["under 1/10", "1/10-1/2", "1/2 and over"];

/// The band in [`SHEAF_BANDS`] of `thresh_h` hours of threshing against `own_h` hours left.
pub fn sheaf_band(thresh_h: f64, own_h: f64) -> usize {
    let r = if own_h > 0.0 {
        thresh_h / own_h
    } else {
        f64::INFINITY
    };
    if r < 0.1 {
        0
    } else if r < 0.5 {
        1
    } else {
        2
    }
}

/// How a hired threshing session was paid: in full at the custom's share, less (the employer's
/// grain short), or not at all.
pub const PAID: [&str; 3] = ["at the custom's share", "below it", "unpaid"];

/// A session of a recipe with a heat weighed by a household (§8 36, twelfth (b), thirtieth (b)).
#[derive(Clone, Copy, Debug)]
pub struct Weighed {
    /// The recipe, by index in the catalog's recipes.
    pub recipe: usize,
    /// How it stood with its fuel.
    pub short: Option<HeatShort>,
    /// The household sold or bartered fuel in the [`FUEL_OUT_DAYS`] before.
    pub sold: bool,
    /// The hearth's keep held the fuel back.
    pub held: bool,
    /// The household owns an open firm with a line the recipe makes (its trade).
    pub trade: bool,
    /// Its first output's kind, an index into [`KINDS`].
    pub kind: usize,
}

/// Runs of consecutive days a household and recipe stayed held back by the hearth's keep: how
/// many, the days in them, the longest, and those of 7 and of 30 days or more.
#[derive(Clone, Copy, Debug, Default)]
pub struct Runs {
    pub n: u64,
    pub days: u64,
    pub longest: u32,
    pub of_7: u64,
    pub of_30: u64,
}

impl Runs {
    fn add(&mut self, len: u32) {
        self.n += 1;
        self.days += u64::from(len);
        self.longest = self.longest.max(len);
        self.of_7 += u64::from(len >= 7);
        self.of_30 += u64::from(len >= 30);
    }
}

/// What the counters call a third of the window for preparing and sowing: its first, middle and
/// last third by the days left of it, and days outside it.
pub const THIRDS: [&str; 4] = ["first", "middle", "last", "outside"];

/// Days before a session in which a household's sale or barter of fuel counts.
pub const FUEL_OUT_DAYS: i64 = 30;

/// What a person does that is not work, for the hours left unworked on the window's last day.
pub const LEISURE: [Behavior; 6] = [
    Behavior::Sleep,
    Behavior::Eat,
    Behavior::Socialize,
    Behavior::Rest,
    Behavior::Play,
    Behavior::Visit,
];

/// Whether good `d` is burned for heat: a fuel by its use, or one with a heat.
pub fn is_fuel(d: &GoodDef) -> bool {
    d.purpose == GoodUse::Fuel || d.fuel.is_some()
}

/// Which third of a window of `window` days a day with `left` days of it left falls in (an index
/// into [`THIRDS`]; 3 outside it).
pub fn third(left: f64, window: f64) -> usize {
    if left <= 0.0 || window <= 0.0 || left > window {
        3
    } else if left > window * 2.0 / 3.0 {
        0
    } else if left > window / 3.0 {
        1
    } else {
        2
    }
}

/// How a weighed session of a recipe with a heat stood with its fuel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatShort {
    /// The fuel held allowed none of it.
    NotBegun,
    /// The fuel held allowed less of it than was wanted and the time allowed.
    CutShort,
}

/// The counters (§8 36, twelfth (a) to (c) and (e)).
#[derive(Clone, Debug, Default)]
pub struct NudgeCounters {
    /// Whether they count: a run setting, off unless set.
    pub on: bool,
    /// (a) Household-days at midnight, those under a day's burning (none held among them), and
    /// those with none.
    pub hearth_days: u64,
    pub under_a_day: u64,
    pub no_fuel: u64,
    /// Per household, the days it has now been under a day's burning at midnight, and its
    /// longest such stretch ended.
    pub stretch: BTreeMap<PermanentId, (u32, u32)>,
    /// (b) Household-days a recipe with a heat was weighed with its output wanted, each household
    /// and recipe counted once a day, at its first weighing.
    pub heat_weighed: u64,
    /// Of those, by [not begun, cut short], by whether the household sold or bartered fuel in
    /// the [`FUEL_OUT_DAYS`] before, by whether the hearth's keep held it back.
    pub heat_short: [[[u64; 2]; 2]; 2],
    /// The households and recipes weighed today.
    pub heat_seen: BTreeSet<(PermanentId, usize)>,
    /// (thirtieth (b)) Of those weighed, by whether the recipe is the household's trade and by
    /// its kind ([`KINDS`]); and of those the hearth's keep held back, by [not begun, cut short]
    /// too.
    pub heat_by: [[u64; 4]; 2],
    pub held_by: [[[u64; 4]; 2]; 2],
    /// Per household and recipe held back, the last day it was, the days running to it, and
    /// whether it was the household's trade on any of them.
    pub held_run: BTreeMap<(PermanentId, usize), (i64, u32, bool)>,
    /// Runs ended, by whether the recipe was the household's trade.
    pub runs: [Runs; 2],
    /// Per year, the households held back at least once, and those held back in their trade.
    pub held_years: BTreeMap<i64, (BTreeSet<PermanentId>, BTreeSet<PermanentId>)>,
    /// Per heated recipe (by index in the catalog's recipes): [weighed, held back and not
    /// begun, held back and cut short], household-recipe-days.
    pub by_recipe: BTreeMap<usize, [u64; 3]>,
    /// The recipes' names as printed (their content ids without `core:recipe/`), set as each is
    /// first weighed.
    pub recipe_names: BTreeMap<usize, String>,
    /// Per household (or other holder), the last day it sold or bartered fuel.
    pub fuel_out: BTreeMap<PermanentId, i64>,
    /// (b) Household-quarters with fuel kept for open works: what the keep asked, what was held
    /// toward it at the quarter's start beyond the hearth's keep, and what the works burned in
    /// the quarter, kilograms; the quarters it held more than they burned, and those they burned
    /// none.
    pub works_quarters: u64,
    pub works_target_kg: f64,
    pub works_kept_kg: f64,
    pub works_burned_kg: f64,
    pub works_over: u64,
    pub works_idle: u64,
    /// The quarter now running: per household, what it held for its works at its start and what
    /// they have burned since.
    pub works_open: BTreeMap<PermanentId, (f64, f64)>,
    /// (c) Gleaning options the stubble bar weighed, by the share of the block's field area held
    /// by the gleaner's polity's households, in quarters (under a quarter first), and of those
    /// the ones chosen.
    pub glean_weighed: [u64; 4],
    pub glean_chosen: [u64; 4],
    /// (e) Sessions of hired threshing and of hired preparing or sowing, and their hours, by the
    /// third of the window at the session ([`THIRDS`]).
    pub thresh_hired: [u64; 4],
    pub thresh_h: [f64; 4],
    pub sow_hired: [u64; 4],
    pub sow_h: [f64; 4],
    /// (thirtieth (d)) Hired threshing sessions and their hours by the third of the window, by
    /// the employer's sheaves against its workable hours left ([`SHEAF_BANDS`]), by how they
    /// were paid ([`PAID`]).
    pub thresh_by: [[[u64; 3]; 3]; 4],
    pub thresh_by_h: [[[f64; 3]; 3]; 4],
    /// (e) At the window's close, each settlement with fields of the crop: how many, those with
    /// sheaves unthreshed and their kilograms, those with prepared ground unsown and its
    /// hectares (ground under preparation apart), the able (of an age to work for hire) on the
    /// last day and the hours of a peak day they left unworked, in all and in the settlements
    /// with something left.
    pub windows: u64,
    pub windows_sheaves: u64,
    pub sheaves_kg: f64,
    pub windows_unsown: u64,
    pub unsown_ha: f64,
    pub part_ha: f64,
    pub able_days: u64,
    pub unworked_h: f64,
    pub able_days_left: u64,
    pub unworked_h_left: f64,
    /// The window's last day while it is lived, and the minutes each person worked on it.
    pub last_day: Option<i64>,
    pub day_work: BTreeMap<PermanentId, f64>,
}

impl NudgeCounters {
    /// Counts household `h` at midnight: `under` a day's burning, `none` held.
    pub fn hearth(&mut self, h: PermanentId, under: bool, none: bool) {
        self.hearth_days += 1;
        self.under_a_day += u64::from(under);
        self.no_fuel += u64::from(none);
        let s = self.stretch.entry(h).or_default();
        if under {
            s.0 += 1;
            s.1 = s.1.max(s.0);
        } else {
            s.0 = 0;
        }
    }

    /// Each household's longest stretch under a day's burning, days.
    pub fn longest(&self) -> impl Iterator<Item = u32> + '_ {
        self.stretch.values().map(|s| s.1)
    }

    /// Whether `h` sold or bartered fuel in the [`FUEL_OUT_DAYS`] before `day`.
    pub fn fuel_out_lately(&self, h: PermanentId, day: i64) -> bool {
        self.fuel_out
            .get(&h)
            .is_some_and(|&d| d <= day && day - d <= FUEL_OUT_DAYS)
    }

    /// Counts a session of a recipe with a heat weighed today, `day`, by household `h`, the first
    /// of the day for that recipe.
    pub fn heat(&mut self, h: PermanentId, day: i64, w: Weighed) {
        if !self.heat_seen.insert((h, w.recipe)) {
            return;
        }
        self.heat_weighed += 1;
        let (t, k) = (usize::from(w.trade), w.kind.min(3));
        self.heat_by[t][k] += 1;
        let per = self.by_recipe.entry(w.recipe).or_default();
        per[0] += 1;
        if let Some(s) = w.short {
            let i = usize::from(s == HeatShort::CutShort);
            self.heat_short[i][usize::from(w.sold)][usize::from(w.held)] += 1;
            if w.held {
                self.held_by[i][t][k] += 1;
                per[1 + i] += 1;
            }
        }
        if !w.held {
            return;
        }
        // A run of days held back goes on only from the day before; a day the recipe was not
        // held back at its first weighing, or not weighed, ends it.
        let e = self
            .held_run
            .entry((h, w.recipe))
            .or_insert((day, 0, false));
        if e.1 > 0 && e.0 == day - 1 {
            e.1 += 1;
            e.2 |= w.trade;
        } else {
            if e.1 > 0 {
                self.runs[usize::from(e.2)].add(e.1);
            }
            *e = (day, 1, w.trade);
        }
        e.0 = day;
        let y = self
            .held_years
            .entry(day.div_euclid(DAYS_PER_YEAR))
            .or_default();
        y.0.insert(h);
        if w.trade {
            y.1.insert(h);
        }
    }

    /// The runs held back, those ended and those still running, by trade.
    pub fn runs_now(&self) -> [Runs; 2] {
        let mut r = self.runs;
        for &(_, len, trade) in self.held_run.values() {
            if len > 0 {
                r[usize::from(trade)].add(len);
            }
        }
        r
    }

    /// (thirtieth (d)) A hired threshing session of `hours` in third `third` ([`THIRDS`]), band
    /// `band` ([`SHEAF_BANDS`]), paid as `paid` ([`PAID`]).
    pub fn thresh_paid(&mut self, third: usize, band: usize, paid: usize, hours: f64) {
        let (i, b, p) = (third.min(3), band.min(2), paid.min(2));
        self.thresh_by[i][b][p] += 1;
        self.thresh_by_h[i][b][p] += hours;
    }

    /// Closes the quarter of works' fuel now running.
    pub fn close_works_quarter(&mut self) {
        for (_, (kept, burned)) in std::mem::take(&mut self.works_open) {
            self.works_quarters += 1;
            self.works_kept_kg += kept;
            self.works_burned_kg += burned;
            self.works_over += u64::from(kept > burned + 1e-6);
            self.works_idle += u64::from(burned <= 1e-9);
        }
    }

    /// The quarter of the share `share` of a block's field area: 0 under a quarter, 3 from three
    /// quarters.
    pub fn share_quarter(share: f64) -> usize {
        ((share * 4.0).floor().max(0.0) as usize).min(3)
    }

    /// The counters in words, (a) to (c) and (e) in turn.
    pub fn words(&self) -> String {
        let pct = |a: u64, b: u64| {
            if b == 0 {
                0.0
            } else {
                100.0 * a as f64 / b as f64
            }
        };
        let longest: Vec<u32> = self.longest().collect();
        let at_least = |d: u32| longest.iter().filter(|&&l| l >= d).count();
        let a = format!(
            "(a) {} household-days at midnight, {} under a day's burning ({:.1} %), {} with none \
             ({:.1} %); longest stretch under a day of {} households: most {} days, {} of 7 days \
             or more, {} of 30 or more",
            self.hearth_days,
            self.under_a_day,
            pct(self.under_a_day, self.hearth_days),
            self.no_fuel,
            pct(self.no_fuel, self.hearth_days),
            longest.len(),
            longest.iter().max().copied().unwrap_or(0),
            at_least(7),
            at_least(30)
        );
        let short = |i: usize| {
            let s = &self.heat_short[i];
            let all = s[0][0] + s[0][1] + s[1][0] + s[1][1];
            format!(
                "{all} (fuel sold or bartered in the {FUEL_OUT_DAYS} days before {}, the \
                 hearth's keep held it back {}, both {})",
                s[1][0] + s[1][1],
                s[0][1] + s[1][1],
                s[1][1]
            )
        };
        let b = format!(
            "(b) {} household-recipe-days a recipe with a heat was weighed with its output \
             wanted and nothing but fuel to stop it: not begun for want of fuel {}, cut short by \
             it {}; works' fuel at {} household-quarters' starts {:.0} kg kept (of {:.0} kg \
             asked) against {:.0} kg their works burned in the quarter, more kept than burned \
             in {}, none burned in {}",
            self.heat_weighed,
            short(0),
            short(1),
            self.works_quarters,
            self.works_kept_kg,
            self.works_target_kg,
            self.works_burned_kg,
            self.works_over,
            self.works_idle
        );
        let w = &self.glean_weighed;
        let ch = &self.glean_chosen;
        let c = format!(
            "(c) {} gleaning options the stubble bar weighed, by the polity's share of the \
             block's field area under 1/4, 1/4-1/2, 1/2-3/4, 3/4 and over: {}, {}, {}, {} \
             (mostly another settlement's, under a half, {}); chosen against it {}, {}, {}, {}",
            w.iter().sum::<u64>(),
            w[0],
            w[1],
            w[2],
            w[3],
            w[0] + w[1],
            ch[0],
            ch[1],
            ch[2],
            ch[3]
        );
        let by_third = |n: &[u64; 4], h: &[f64; 4]| {
            THIRDS
                .iter()
                .enumerate()
                .map(|(i, t)| format!("{t} {} ({:.0} h)", n[i], h[i]))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let each = |h: f64, n: u64| if n == 0 { 0.0 } else { h / n as f64 };
        let e = format!(
            "(e) hired sessions by the third of the window's days left: threshing {}; preparing \
             or sowing {}; at {} settlements' window closes, sheaves unthreshed in {} ({:.0} kg), \
             prepared ground unsown in {} ({:.2} ha; {:.2} ha under preparation); the able left \
             {:.0} h of a peak day unworked on the last day over {} able-days ({:.1} h each), \
             {:.0} h over {} ({:.1} h each) where sheaves or prepared ground were left",
            by_third(&self.thresh_hired, &self.thresh_h),
            by_third(&self.sow_hired, &self.sow_h),
            self.windows,
            self.windows_sheaves,
            self.sheaves_kg,
            self.windows_unsown,
            self.unsown_ha,
            self.part_ha,
            self.unworked_h,
            self.able_days,
            each(self.unworked_h, self.able_days),
            self.unworked_h_left,
            self.able_days_left,
            each(self.unworked_h_left, self.able_days_left)
        );
        format!(
            "{a}; {b}; {c}; {e}; {}; {}",
            self.words_held(),
            self.words_thresh()
        )
    }

    /// The thirtieth's (b) in words: heated recipes the hearth's keep held back, by trade and
    /// kind, for how long and over how many households.
    pub fn words_held(&self) -> String {
        let by = |c: &[u64; 4]| {
            KINDS
                .iter()
                .zip(c)
                .map(|(k, n)| format!("{k} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let side = |t: usize, name: &str| {
            format!(
                "{name}: weighed {}; held back, not begun {}; held back, cut short {}",
                by(&self.heat_by[t]),
                by(&self.held_by[0][t]),
                by(&self.held_by[1][t])
            )
        };
        let runs = self.runs_now();
        let run = |r: &Runs, name: &str| {
            format!(
                "{name} {} runs ({} days), longest {} days, {} of 7 days or more, {} of 30 or more",
                r.n, r.days, r.longest, r.of_7, r.of_30
            )
        };
        let years: Vec<(usize, usize)> = self
            .held_years
            .values()
            .map(|(a, t)| (a.len(), t.len()))
            .collect();
        let ever = |trade: bool| {
            self.held_years
                .values()
                .flat_map(|(a, t)| if trade { t.iter() } else { a.iter() })
                .collect::<BTreeSet<_>>()
                .len()
        };
        let stat = |trade: bool| {
            let v: Vec<usize> = years
                .iter()
                .map(|&(a, t)| if trade { t } else { a })
                .collect();
            let mean = if v.is_empty() {
                0.0
            } else {
                v.iter().sum::<usize>() as f64 / v.len() as f64
            };
            format!(
                "a year mean {mean:.1}, fewest {}, most {}",
                v.iter().min().copied().unwrap_or(0),
                v.iter().max().copied().unwrap_or(0)
            )
        };
        format!(
            "(30b) household-recipe-days a heated recipe was weighed with only fuel to stop it, \
             and those the hearth's keep held back, by kind; {}; {}; runs of consecutive days a \
             household and recipe stayed held back: {}; {}; households held back at least once \
             in a year, over {} years with any: {} (ever {}), in their trade {} (ever {}); by \
             year (all/in trade) {}; {}",
            side(
                1,
                "the household's trade (an open firm of its own makes the output)"
            ),
            side(0, "not its trade"),
            run(&runs[1], "in its trade"),
            run(&runs[0], "not"),
            years.len(),
            stat(false),
            ever(false),
            stat(true),
            ever(true),
            self.held_years
                .iter()
                .map(|(y, (a, t))| format!("{y}:{}/{}", a.len(), t.len()))
                .collect::<Vec<_>>()
                .join(" "),
            self.words_by_recipe()
        )
    }

    /// Most recipes [`Self::words_by_recipe`] names one by one.
    pub const TOP_RECIPES: usize = 8;

    /// The thirtieth's (b) by recipe: the [`Self::TOP_RECIPES`] most held back (held back and
    /// not begun or cut short; ties by most weighed, then by index), each with its weighings and
    /// the two held back, and the rest summed.
    pub fn words_by_recipe(&self) -> String {
        let mut rows: Vec<(usize, [u64; 3])> =
            self.by_recipe.iter().map(|(&r, &c)| (r, c)).collect();
        rows.sort_by(|a, b| {
            (b.1[1] + b.1[2])
                .cmp(&(a.1[1] + a.1[2]))
                .then(b.1[0].cmp(&a.1[0]))
                .then(a.0.cmp(&b.0))
        });
        let n = |c: &[u64; 3]| {
            format!(
                "weighed {}, held back not begun {}, cut short {}",
                c[0], c[1], c[2]
            )
        };
        let mut parts: Vec<String> = rows
            .iter()
            .take(Self::TOP_RECIPES)
            .map(|(r, c)| {
                let name = self
                    .recipe_names
                    .get(r)
                    .cloned()
                    .unwrap_or_else(|| format!("recipe {r}"));
                format!("{name} ({})", n(c))
            })
            .collect();
        let rest = &rows[rows.len().min(Self::TOP_RECIPES)..];
        if !rest.is_empty() {
            let mut sum = [0u64; 3];
            for (_, c) in rest {
                for (s, v) in sum.iter_mut().zip(c) {
                    *s += v;
                }
            }
            parts.push(format!("the other {} recipes ({})", rest.len(), n(&sum)));
        }
        format!(
            "by recipe, most held back first: {}",
            if parts.is_empty() {
                "none".to_owned()
            } else {
                parts.join("; ")
            }
        )
    }

    /// The thirtieth's (d) in words: hired threshing sessions by the window's third, the
    /// employer's sheaves against its workable hours left, and the pay.
    pub fn words_thresh(&self) -> String {
        let third = |i: usize| {
            let n = &self.thresh_by[i];
            let h = &self.thresh_by_h[i];
            SHEAF_BANDS
                .iter()
                .enumerate()
                .map(|(b, name)| {
                    let paid = PAID
                        .iter()
                        .enumerate()
                        .map(|(p, pn)| format!("{pn} {} ({:.0} h)", n[b][p], h[b][p]))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(
                        "sheaves {name} of the hours left {}: {paid}",
                        n[b].iter().sum::<u64>()
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        };
        format!(
            "(30d) hired threshing sessions by the employer's sheaves in hours of threshing \
             against its own workable hours left in the window at a peak's hours, and by pay \
             (the wage is the custom's share by construction, paid less only where the \
             employer's grain falls short): first third [{}]; middle [{}]; last [{}]; outside \
             [{}]",
            third(0),
            third(1),
            third(2),
            third(3)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirds_of_the_window_by_the_days_left() {
        assert_eq!(third(30.0, 30.0), 0);
        assert_eq!(third(20.0, 30.0), 1);
        assert_eq!(third(10.0, 30.0), 2);
        assert_eq!(third(1.0, 30.0), 2);
        assert_eq!(third(0.0, 30.0), 3);
        assert_eq!(third(40.0, 30.0), 3);
    }

    #[test]
    fn stretches_under_a_day_keep_their_longest() {
        let mut n = NudgeCounters::default();
        let h = PermanentId::from_raw(1).expect("an id");
        for under in [true, true, false, true, true, true, false] {
            n.hearth(h, under, false);
        }
        assert_eq!(n.longest().collect::<Vec<_>>(), vec![3]);
        assert_eq!((n.hearth_days, n.under_a_day), (7, 5));
    }

    #[test]
    fn a_recipe_is_counted_once_a_day_for_a_household() {
        let mut n = NudgeCounters::default();
        let h = PermanentId::from_raw(1).expect("an id");
        let w = |recipe, short, sold, held| Weighed {
            recipe,
            short,
            sold,
            held,
            trade: false,
            kind: 3,
        };
        n.heat(h, 0, w(2, Some(HeatShort::NotBegun), true, false));
        n.heat(h, 0, w(2, None, false, false));
        n.heat(h, 0, w(3, Some(HeatShort::CutShort), false, true));
        assert_eq!(n.heat_weighed, 2);
        assert_eq!(n.heat_short[0][1][0], 1);
        assert_eq!(n.heat_short[1][0][1], 1);
        assert_eq!(n.held_by[1][0][3], 1);
    }

    #[test]
    fn runs_held_back_are_consecutive_days_and_years_count_households() {
        let mut n = NudgeCounters::default();
        let h = PermanentId::from_raw(1).expect("an id");
        let g = PermanentId::from_raw(2).expect("an id");
        let held = |trade| Weighed {
            recipe: 4,
            short: Some(HeatShort::NotBegun),
            sold: false,
            held: true,
            trade,
            kind: 0,
        };
        // Days 0 to 7 held back (a run of 8), day 8 not weighed, days 9 and 10 held (a run of 2).
        for day in 0..=10 {
            n.heat_seen.clear();
            if day != 8 {
                n.heat(h, day, held(true));
            }
        }
        n.heat_seen.clear();
        n.heat(g, DAYS_PER_YEAR, held(false));
        let r = n.runs_now();
        assert_eq!((r[1].n, r[1].longest, r[1].of_7, r[1].of_30), (2, 8, 1, 0));
        assert_eq!((r[0].n, r[0].longest, r[0].days), (1, 1, 1));
        assert_eq!(n.held_years.len(), 2);
        assert_eq!(n.held_years[&0].1.len(), 1);
        assert_eq!(n.held_by[0][1][0], 10);
        let words = n.words();
        assert!(
            words.contains("(30b)") && words.contains("(30d)"),
            "{words}"
        );
        assert!(
            words.contains("longest 8 days, 1 of 7 days or more"),
            "{words}"
        );
    }

    #[test]
    fn recipes_print_the_most_held_back_first_and_the_rest_summed() {
        let mut n = NudgeCounters::default();
        assert!(n.words().contains("by recipe, most held back first: none"));
        // Recipe r is weighed by r + 1 households a day, held back (not begun) by r of them; the
        // last also once cut short.
        for r in 0..10usize {
            n.recipe_names.insert(r, format!("r{r}"));
            for x in 0..=r {
                let h = PermanentId::from_raw(x as u64 + 1).expect("an id");
                let held = x < r;
                n.heat(
                    h,
                    0,
                    Weighed {
                        recipe: r,
                        short: held.then_some(HeatShort::NotBegun),
                        sold: false,
                        held,
                        trade: false,
                        kind: 3,
                    },
                );
            }
        }
        n.heat_seen.clear();
        let h = PermanentId::from_raw(99).expect("an id");
        let cut = Weighed {
            recipe: 9,
            short: Some(HeatShort::CutShort),
            sold: false,
            held: true,
            trade: true,
            kind: 3,
        };
        n.heat(h, 1, cut);
        let words = n.words_by_recipe();
        assert!(
            words.starts_with(
                "by recipe, most held back first: r9 (weighed 11, held back not begun 9, cut \
                 short 1); r8 (weighed 9, held back not begun 8, cut short 0); r7"
            ),
            "{words}"
        );
        // Eight named (r9 to r2); r1 and r0 summed.
        assert!(
            words.contains("; r2 (weighed 3, held back not begun 2"),
            "{words}"
        );
        assert!(
            words
                .ends_with("; the other 2 recipes (weighed 3, held back not begun 1, cut short 0)"),
            "{words}"
        );
        assert!(!words.contains("r1 ("), "{words}");
        assert!(n.words().contains(&words), "{words}");
    }

    #[test]
    fn kinds_and_sheaf_bands() {
        assert_eq!(sheaf_band(5.0, 100.0), 0);
        assert_eq!(sheaf_band(10.0, 100.0), 1);
        assert_eq!(sheaf_band(50.0, 100.0), 2);
        assert_eq!(sheaf_band(1.0, 0.0), 2);
        let mut n = NudgeCounters::default();
        n.thresh_paid(0, 2, 0, 3.0);
        assert_eq!(n.thresh_by[0][2][0], 1);
        assert!(
            n.words_thresh()
                .contains("sheaves 1/2 and over of the hours left 1")
        );
    }
}
