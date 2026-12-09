//! Counters for the NUDGE revisits no dashboard row could read (plan §8 36, twelfth): the hearth
//! under a day's burning, recipes with a heat short of fuel, the works' fuel kept, the stubble
//! bar's reach and hired threshing and sowing against the window. Kept only while switched on (a
//! run setting), never saved, and read by no decision.

use std::collections::{BTreeMap, BTreeSet};

use civ_core::PermanentId;

use crate::params::{Behavior, GoodDef, GoodUse};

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
    /// Probe logs (§8 36, thirtieth (a); scratch): every step `(day, who, behaviour, minutes)`,
    /// every field work `(day, who, household, field, task, hours asked, work_h before, after)`,
    /// and seed set aside from grain `(day, household, kg)`. Cleared by the probe.
    pub step_log: Vec<(i64, PermanentId, Behavior, f64)>,
    pub field_log: Vec<(
        i64,
        PermanentId,
        PermanentId,
        PermanentId,
        civ_land::FieldTask,
        f64,
        f64,
        f64,
    )>,
    pub seed_log: Vec<(i64, PermanentId, f64)>,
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

    /// Counts a session of a recipe with a heat weighed today by household `h`, the first of the
    /// day for that recipe: short of fuel as `short`, `sold` fuel lately, the hearth's keep
    /// `held` it back.
    pub fn heat(
        &mut self,
        h: PermanentId,
        recipe: usize,
        short: Option<HeatShort>,
        sold: bool,
        held: bool,
    ) {
        if !self.heat_seen.insert((h, recipe)) {
            return;
        }
        self.heat_weighed += 1;
        if let Some(s) = short {
            let i = usize::from(s == HeatShort::CutShort);
            self.heat_short[i][usize::from(sold)][usize::from(held)] += 1;
        }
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
        format!("{a}; {b}; {c}; {e}")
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
        n.heat(h, 2, Some(HeatShort::NotBegun), true, false);
        n.heat(h, 2, None, false, false);
        n.heat(h, 3, Some(HeatShort::CutShort), false, true);
        assert_eq!(n.heat_weighed, 2);
        assert_eq!(n.heat_short[0][1][0], 1);
        assert_eq!(n.heat_short[1][0][1], 1);
    }
}
