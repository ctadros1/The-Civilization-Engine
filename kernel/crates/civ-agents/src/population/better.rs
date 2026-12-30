//! Ways that get better with a place's practice (slice B14a): the hours of hands' work a
//! settlement puts into what it makes by each technique.

use civ_core::PermanentId;

use super::Population;
use crate::params::RecipeDef;

impl Population {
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
