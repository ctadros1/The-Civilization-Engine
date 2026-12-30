//! How fast hands work: the one place a person's skill and what their place has become good at
//! are put together (slice B14a, `docs/briefs/wave-h-prep.md`).

use crate::params::{SkillDef, interpolate};

/// The fewest of a recipe's hours, as a share of what the best hands of its skill need, that
/// anything about the way of working may come to: the ceiling of [`pace`]. Whatever makes hands'
/// work quicker beside a person's own skill passes through that function and shares it: a
/// place's practice now, and what a design somebody made of a way of working brings later (slice
/// B16).
/// `NUDGE:` a third less than what practice alone leaves in the content (0.75), so that a design
/// has something left to bring; the reading that moves it is hours a unit of practised masters.
pub const LEAST_HOURS: f64 = 0.6;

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
