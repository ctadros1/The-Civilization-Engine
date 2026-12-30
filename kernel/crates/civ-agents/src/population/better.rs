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
        place: Option<PermanentId>,
        r: &RecipeDef,
        level: f64,
    ) -> f64 {
        let skill = r.skill.and_then(|k| catalog.skills.get(k));
        better::pace(skill, level, self.hours_share_at(catalog, place, r))
    }

    /// The share of its first hours that recipe `r` takes at settlement `place`: all of them where
    /// nobody has practised it, at no place, and for a technique that says nothing of getting
    /// better.
    pub(super) fn hours_share_at(
        &self,
        catalog: &Catalog,
        place: Option<PermanentId>,
        r: &RecipeDef,
    ) -> f64 {
        place
            .zip(r.technique)
            .map_or(1.0, |(s, t)| self.hours_share(catalog, s, t))
    }

    /// The share of their first hours that the recipes of technique `t` take in settlement `s`.
    pub fn hours_share(&self, catalog: &Catalog, s: PermanentId, t: usize) -> f64 {
        let Some(b) = catalog.techniques.get(t).and_then(|d| d.better) else {
            return 1.0;
        };
        let hours = self.levels.rows.get(&(s, t as u16));
        better::hours_share(&b, hours.copied().unwrap_or(0.0))
    }

    /// `minutes` of hands' work of household `h`, or of a workshop of its, went into what a
    /// session of `recipe` made: practice, at its settlement, of the technique the recipe is
    /// worked by, and of no other. Every craft's is counted for the reading; one whose work gets
    /// better with it is kept for the midnight.
    pub(super) fn practised(
        &mut self,
        catalog: &Catalog,
        h: PermanentId,
        recipe: &RecipeDef,
        minutes: u32,
    ) {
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
        if gets_better(catalog, technique) {
            let kept = self.levels.today.entry((place, technique as u16));
            *kept.or_default() += u64::from(minutes);
        }
    }

    /// `people` have come to live in settlement `to` from settlement `left`: those of them who
    /// know a craft the old place has practised are counted, to bring a part of it at midnight.
    pub(super) fn practice_moved(
        &mut self,
        catalog: &Catalog,
        people: &[PermanentId],
        left: PermanentId,
        to: PermanentId,
    ) {
        for t in (0..catalog.techniques.len()).filter(|&t| gets_better(catalog, t)) {
            if !self.levels.rows.contains_key(&(left, t as u16)) {
                continue;
            }
            let known = people.iter().filter_map(|&id| self.person(id));
            let n = known.filter(|p| p.knows(t)).count() as u32;
            if n > 0 {
                *self.levels.moved.entry((left, to, t as u16)).or_default() += n;
            }
        }
    }

    /// Nobody in settlement `s` knows technique `t` any more: what it practised goes at midnight.
    pub(super) fn practice_lost(&mut self, catalog: &Catalog, s: PermanentId, t: usize) {
        if gets_better(catalog, t) {
            self.levels.lost.insert((s, t as u16));
        }
    }

    /// The day's practice, losses and moves join what each place has practised
    /// ([`better::Levels::midnight`]): once a midnight, when every day lived by household is over
    /// and before anybody weighs anything of the new one.
    pub(super) fn levels_day(&mut self) {
        let mut levels = std::mem::take(&mut self.levels);
        levels.midnight(&|s, t| self.knowers_in(s, usize::from(t)));
        self.levels = levels;
    }

    /// How many people who live in settlement `s` know technique `t`.
    fn knowers_in(&self, s: PermanentId, t: usize) -> u32 {
        self.households_in(s)
            .flat_map(|x| &x.members)
            .filter(|&&m| self.person(m).is_some_and(|p| p.knows(t)))
            .count() as u32
    }
}

/// Whether technique `t` says its recipes' work gets better with a place's practice.
fn gets_better(catalog: &Catalog, t: usize) -> bool {
    catalog
        .techniques
        .get(t)
        .is_some_and(|d| d.better.is_some())
}
