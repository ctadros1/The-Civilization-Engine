//! How fast hands work: the one place a person's skill and what their place has become good at
//! are put together, and how a place becomes good at it (slice B14a,
//! `docs/briefs/wave-h-prep.md`).

use std::collections::{BTreeMap, BTreeSet};

use civ_core::PermanentId;
use civ_core::time::DAYS_PER_YEAR;

use crate::params::{Better, SkillDef, interpolate};

/// The fewest of a recipe's hours, as a share of what the best hands of its skill need, that
/// anything about the way of working may come to: the ceiling of [`pace`]. Whatever makes hands'
/// work quicker beside a person's own skill passes through that function and shares it: a
/// place's practice now, and what a design somebody made of a way of working brings later (slice
/// B16).
/// `NUDGE:` a fifth less than what practice alone leaves in the content (0.75), so that a design
/// has something left to bring; the reading that moves it is hours a unit of practised masters.
pub const LEAST_HOURS: f64 = 0.6;

/// The share of its first hours that a craft's work takes where the place has practised it for
/// `hours`: all of them at none, half of the way to `least_hours` at `half_h`, and never quite
/// there.
pub fn hours_share(better: &Better, hours: f64) -> f64 {
    let hours = hours.max(0.0);
    1.0 - (1.0 - better.least_hours) * hours / (hours + better.half_h)
}

/// Years in which the hours a place has practised a craft fade by half when nobody adds to them.
/// `NUDGE:` research 07-02 §5.4 finds that forgetting is possible and no rate that holds across
/// crafts. Shorter than a working life, so that the place does not keep what nobody practises;
/// longer than a lean year. The reading that moves it: how many years a craft goes unpractised at
/// a place and is taken up again (`civ-host arc`).
pub const FADE_HALF_YEARS: f64 = 10.0;

/// Fewer hours than this are none, and the place's row is let go.
/// `NUDGE:` six minutes' practice, so that a world that runs for ever keeps no row for ever; it
/// moves if rows of old crafts are ever a burden to a save.
pub const LEAST_KEPT_H: f64 = 0.1;

/// The most of a place's hours that those who leave it bring to another, however many of its
/// knowers they are: the rest stays with the kilns, the ground and the people it was done among.
pub const MOST_CARRIED: f64 = 0.5;

/// What is left of a place's hours of practice after a day.
pub fn fade_a_day() -> f64 {
    0.5f64.powf(1.0 / (FADE_HALF_YEARS * DAYS_PER_YEAR as f64))
}

/// The share of a place's hours that `moved` of its people who know the craft bring with them,
/// where `there` of them knew it before anybody went, the movers among them: their own share of
/// the knowers, and no more than [`MOST_CARRIED`].
pub fn carried(moved: u32, there: u32) -> f64 {
    (f64::from(moved) / f64::from(there.max(moved).max(1))).min(MOST_CARRIED)
}

/// What the places of the world have practised, by settlement and technique: only of techniques
/// that say their work gets better with it ([`crate::params::Better`]).
///
/// A row changes at one point of the midnight only ([`Self::midnight`]), so nobody's day depends
/// on whose came first. What happens between two such points waits, and is saved with the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Levels {
    /// Hours of practice, faded: what the place's people work by.
    pub rows: BTreeMap<(PermanentId, u16), f64>,
    /// Minutes of practice since the last midnight's point.
    pub today: BTreeMap<(PermanentId, u16), u64>,
    /// Crafts whose last knower at the place died or left since then.
    pub lost: BTreeSet<(PermanentId, u16)>,
    /// People who know a craft and moved since then: from, to, the technique, and how many.
    pub moved: BTreeMap<(PermanentId, PermanentId, u16), u32>,
}

impl Levels {
    /// The one point of the midnight at which a place's hours change. What movers bring is read
    /// from the hours as they stood; every row fades by the day and takes its practice; what the
    /// last knower took away goes; and the place they came to has the larger of its own hours and
    /// those brought, never the sum. `knowers(settlement, technique)` counts who knows it there
    /// now, and is asked only of places somebody left.
    pub fn midnight(&mut self, knowers: &dyn Fn(PermanentId, u16) -> u32) {
        let moved = std::mem::take(&mut self.moved);
        let mut left: BTreeMap<(PermanentId, u16), u32> = BTreeMap::new();
        for (&(from, _, t), &n) in &moved {
            *left.entry((from, t)).or_default() += n;
        }
        let mut brought: BTreeMap<(PermanentId, u16), f64> = BTreeMap::new();
        for (&(from, to, t), &n) in &moved {
            let Some(&hours) = self.rows.get(&(from, t)) else {
                continue;
            };
            let there = left[&(from, t)] + knowers(from, t);
            let row = brought.entry((to, t)).or_default();
            *row = row.max(hours * carried(n, there));
        }
        let fade = fade_a_day();
        for hours in self.rows.values_mut() {
            *hours *= fade;
        }
        for (key, minutes) in std::mem::take(&mut self.today) {
            *self.rows.entry(key).or_default() += minutes as f64 / 60.0;
        }
        for (s, t) in std::mem::take(&mut self.lost) {
            // Somebody may have come back to it, or brought it again, the same day.
            if knowers(s, t) == 0 {
                self.rows.remove(&(s, t));
            }
        }
        for (key, hours) in brought {
            let row = self.rows.entry(key).or_default();
            *row = row.max(hours);
        }
        self.rows.retain(|_, hours| *hours >= LEAST_KEPT_H);
    }
}

/// Work done an hour against a recipe's rates by one whose level in its `skill` is `level`, where
/// it takes `hours_share` of the hours it first took: their own speed by that skill, over that
/// share, which counts for no less than [`LEAST_HOURS`]. A recipe of no skill is worked at 1. So
/// nobody is ever quicker than their skill's own top over [`LEAST_HOURS`], and a share of 1 is
/// their own speed to the last bit.
pub fn pace(skill: Option<&SkillDef>, level: f64, hours_share: f64) -> f64 {
    let own = skill.map_or(1.0, |s| interpolate(&s.speed, level));
    own / hours_share.clamp(LEAST_HOURS, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pottery() -> SkillDef {
        SkillDef {
            id: "test:skill/pottery".to_owned(),
            name: "Pottery".to_owned(),
            t80_h: 1_500.0,
            speed: vec![(0.0, 0.5), (0.5, 1.0), (1.0, 1.4)],
            quality: vec![(0.0, 1.0)],
            founder_level: [0.0, 0.0],
        }
    }

    #[test]
    fn practice_takes_hours_off_ever_more_slowly_and_never_past_its_end() {
        let b = Better {
            half_h: 1_000.0,
            least_hours: 0.75,
        };
        assert_eq!(hours_share(&b, 0.0), 1.0);
        assert_eq!(hours_share(&b, 1_000.0), 0.875);
        assert_eq!(hours_share(&b, 3_000.0), 0.8125);
        let mut before = 1.0;
        let mut taken = f64::INFINITY;
        for k in 1..=100 {
            let share = hours_share(&b, f64::from(k) * 500.0);
            assert!(share < before && share > 0.75, "at {k}");
            assert!(before - share < taken, "each step takes less than the last");
            (taken, before) = (before - share, share);
        }
        // Never more than a tenth off for twice the practice, the most research finds.
        for h in 1..=20_000 {
            let h = f64::from(h);
            assert!(hours_share(&b, 2.0 * h) / hours_share(&b, h) > 0.95);
        }
    }

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("not 0")
    }

    #[test]
    fn a_craft_left_alone_fades_to_half_in_ten_years_and_at_last_is_gone() {
        let key = (id(1), 7);
        let mut levels = Levels::default();
        levels.today.insert(key, 60_000);
        levels.midnight(&|_, _| 1);
        assert_eq!(levels.rows[&key], 1_000.0, "a day's practice counts whole");
        assert!(levels.today.is_empty());
        for _ in 0..10 * DAYS_PER_YEAR {
            levels.midnight(&|_, _| 1);
        }
        assert!((levels.rows[&key] - 500.0).abs() < 1e-6);
        // A thousand hours are under a tenth of one in thirteen halvings and a bit, not before.
        for _ in 0..120 * DAYS_PER_YEAR {
            levels.midnight(&|_, _| 1);
        }
        assert!(levels.rows.contains_key(&key));
        for _ in 0..10 * DAYS_PER_YEAR {
            levels.midnight(&|_, _| 1);
        }
        assert_eq!(levels, Levels::default(), "nothing is kept for ever");
    }

    #[test]
    fn movers_carry_their_share_of_the_knowers_and_half_at_most() {
        assert_eq!(carried(1, 10), 0.1);
        assert_eq!(carried(2, 10), 0.2);
        assert_eq!(carried(5, 10), 0.5);
        assert_eq!(carried(10, 10), 0.5);
        assert_eq!(carried(0, 0), 0.0);

        let (old, new, third) = (id(1), id(2), id(3));
        let fade = fade_a_day();
        let after = |moved: &[(PermanentId, u32)], had: f64, stay: u32| {
            let mut levels = Levels::default();
            levels.rows.insert((old, 7), 1_000.0);
            levels.rows.insert((new, 7), had);
            for &(to, n) in moved {
                levels.moved.insert((old, to, 7), n);
            }
            levels.midnight(&|s, _| if s == old { stay } else { 0 });
            assert!(levels.moved.is_empty());
            levels.rows
        };
        // Two of ten bring a fifth; four of ten twice as much; the old place keeps all of its own.
        let two = after(&[(new, 2)], 1.0, 8);
        assert_eq!(two[&(new, 7)], 200.0);
        assert_eq!(two[&(old, 7)], 1_000.0 * fade);
        assert_eq!(after(&[(new, 4)], 1.0, 6)[&(new, 7)], 400.0);
        // The whole place going brings half.
        assert_eq!(after(&[(new, 10)], 1.0, 0)[&(new, 7)], 500.0);
        // Where they went two ways the same day, each has its own share of all who knew it.
        let ways = after(&[(new, 2), (third, 3)], 1.0, 5);
        assert_eq!((ways[&(new, 7)], ways[&(third, 7)]), (200.0, 300.0));
        // A place that has more of its own keeps that, and gets no sum.
        assert_eq!(after(&[(new, 2)], 600.0, 8)[&(new, 7)], 600.0 * fade);
    }

    #[test]
    fn what_the_last_knower_took_away_goes_and_a_part_of_it_comes_with_them() {
        let (old, new) = (id(1), id(2));
        let mut levels = Levels::default();
        levels.rows.insert((old, 7), 1_000.0);
        levels.lost.insert((old, 7));
        levels.moved.insert((old, new, 7), 1);
        let mut kept = levels.clone();
        levels.midnight(&|s, _| u32::from(s == new));
        assert_eq!(levels.rows, BTreeMap::from([((new, 7), 500.0)]));
        // Somebody there again before midnight: the place has not forgotten.
        kept.moved.clear();
        kept.midnight(&|_, _| 1);
        assert_eq!(
            kept.rows,
            BTreeMap::from([((old, 7), 1_000.0 * fade_a_day())])
        );
    }

    #[test]
    fn a_place_that_knows_no_better_leaves_everyone_their_own_speed_exactly() {
        let s = pottery();
        for i in 0..=1_000 {
            let level = f64::from(i) / 1_000.0;
            assert_eq!(
                pace(Some(&s), level, 1.0).to_bits(),
                interpolate(&s.speed, level).to_bits()
            );
        }
        assert_eq!(pace(None, 0.3, 1.0), 1.0);
    }

    #[test]
    fn skill_and_place_each_count_once_and_never_pass_the_one_ceiling() {
        let s = pottery();
        // Whoever they are, the same share of the hours it took them.
        for level in [0.0, 0.37, 1.0] {
            let own = pace(Some(&s), level, 1.0);
            assert!((pace(Some(&s), level, 0.75) * 0.75 - own).abs() < 1e-12);
        }
        // Whatever the content or a design says, a master is no quicker than their top over it.
        let top = 1.4 / LEAST_HOURS;
        for share in [0.6, 0.5, 0.1, 0.0, -1.0] {
            assert_eq!(pace(Some(&s), 1.0, share), top);
        }
        // Nor does a place ever make anybody slower.
        assert_eq!(pace(Some(&s), 0.5, 3.0), 1.0);
    }
}
