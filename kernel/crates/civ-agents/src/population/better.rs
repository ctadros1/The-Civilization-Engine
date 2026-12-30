//! Ways that get better with a place's practice (slice B14a): the hours of hands' work a
//! settlement puts into what it makes by each technique, and how fast its people work for it
//! ([`crate::better`]).

use civ_core::PermanentId;

use super::Population;
use crate::better;
use crate::params::{Catalog, RecipeDef};

impl Population {
    /// Work done an hour against recipe `r`'s rates at settlement `place` by one whose level in
    /// its skill is `level` ([`better::pace`]): what every weighing, plan and session of making by
    /// hand reads, so that work is planned as it is done. Their age, the activity's own rate and
    /// what the goods at hand spare stand beside it.
    pub(super) fn pace_at(
        &self,
        catalog: &Catalog,
        _place: Option<PermanentId>,
        r: &RecipeDef,
        level: f64,
    ) -> f64 {
        let skill = r.skill.and_then(|k| catalog.skills.get(k));
        better::pace(skill, level, 1.0)
    }

    /// `minutes` of hands' work of household `h`, or of a workshop of its, went into what a
    /// session of `recipe` made: practice, at its settlement, of the technique the recipe is
    /// worked by, and of no other.
    pub(super) fn practised(&mut self, h: PermanentId, recipe: &RecipeDef, minutes: u32) {
        if minutes == 0 {
            return;
        }
        let Some(technique) = recipe.technique else {
            return;
        };
        let Some(place) = self.household(h).and_then(|x| x.settlement) else {
            return;
        };
        let kept = self.practice.entry((place, technique as u16)).or_default();
        *kept += u64::from(minutes);
    }
}
