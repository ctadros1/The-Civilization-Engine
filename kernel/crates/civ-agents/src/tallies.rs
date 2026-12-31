//! What a household's life went to, season by season (slice B06): the hours its members gave each
//! kind of work, and how often it was found short of a good, ill or hungry. It is kept so that
//! what troubles people can be weighed by the share of life it takes, and never by what an answer
//! nobody knows would give. Saved.
//!
//! Bound: two seasons, each holding a kind of work and a good once at most, so no more than twice
//! the catalogue's, however long a household lives.

use civ_core::time::DAYS_PER_YEAR;

use crate::params::{Behavior, Catalog};
use crate::person::Household;

/// Days between the looks taken at what a household lacks: each household on its own day of the
/// week, so that no midnight looks at them all.
pub const LOOK_DAYS: i64 = 7;

/// The quarter of the year day `day` lies in, counted from the calendar's start.
pub fn season_of(day: i64) -> i64 {
    (day * 4).div_euclid(DAYS_PER_YEAR)
}

/// Whether hours at `b` are work, which a trouble of work is a share of: not sleep, meals, rest or
/// company, nor trying itself.
pub fn is_work(b: Behavior) -> bool {
    !matches!(
        b,
        Behavior::Sleep
            | Behavior::Eat
            | Behavior::Rest
            | Behavior::Play
            | Behavior::Socialize
            | Behavior::Attend
            | Behavior::Petition
            | Behavior::Poll
            | Behavior::Visit
            | Behavior::Try
    )
}

/// One season of a household's life.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Season {
    /// Hours given to each activity that is work ([`is_work`]), by its index in the catalogue, in
    /// that order.
    pub hours: Vec<(u16, f32)>,
    /// Looks at which a good it needed was found wanting, by the good's index, in that order.
    pub lacked: Vec<(u16, u16)>,
    /// Looks taken at the household ([`LOOK_DAYS`] apart).
    pub looks: u16,
    /// Members found ill at those looks, and members found going hungry, as shares of the
    /// household, added up over the looks.
    pub ill: f32,
    pub hungry: f32,
}

fn add<T: Copy + std::ops::AddAssign>(list: &mut Vec<(u16, T)>, key: u16, more: T) {
    match list.binary_search_by_key(&key, |x| x.0) {
        Ok(i) => list[i].1 += more,
        Err(i) => list.insert(i, (key, more)),
    }
}

fn get<T: Copy>(list: &[(u16, T)], key: u16) -> Option<T> {
    list.binary_search_by_key(&key, |x| x.0)
        .ok()
        .map(|i| list[i].1)
}

/// What one look at a household found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// The goods it needed and had not, by index.
    pub lacked: Vec<u16>,
    /// The shares of its members ill, and going hungry.
    pub ill: f32,
    pub hungry: f32,
}

/// A household's last two seasons: the one it is in and the one before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tallies {
    /// Which season `now` is ([`season_of`]).
    pub season: i64,
    pub now: Season,
    pub last: Season,
}

impl Tallies {
    /// Turns to the season of day `day`: the one it was in becomes the last, or is forgotten where
    /// more than one has passed.
    fn turn(&mut self, day: i64) {
        let season = season_of(day);
        if season == self.season {
            return;
        }
        let ended = std::mem::take(&mut self.now);
        self.last = if season == self.season + 1 {
            ended
        } else {
            Season::default()
        };
        self.season = season;
    }

    /// `hours` more on day `day` at activity `def`.
    pub fn worked(&mut self, day: i64, def: u16, hours: f32) {
        self.turn(day);
        add(&mut self.now.hours, def, hours);
    }

    /// A look taken on day `day`.
    pub fn looked(&mut self, day: i64, look: &Look) {
        self.turn(day);
        let now = &mut self.now;
        now.looks = now.looks.saturating_add(1);
        for &g in &look.lacked {
            add(&mut now.lacked, g, 1);
        }
        now.ill += look.ill;
        now.hungry += look.hungry;
    }

    /// The seasons that count on day `day`: the last whole one and as much as there is of the one
    /// it is in, so a household is read alike whichever day of a season it is asked. Neither once
    /// both are past.
    fn read(&self, day: i64) -> impl Iterator<Item = &Season> {
        let gone = season_of(day) - self.season;
        (gone <= 1)
            .then_some(&self.now)
            .into_iter()
            .chain((gone <= 0).then_some(&self.last))
    }

    /// Hours of work at activity `def`, as day `day` counts them.
    pub fn hours_at(&self, day: i64, def: u16) -> f64 {
        self.read(day)
            .filter_map(|s| get(&s.hours, def))
            .map(f64::from)
            .sum()
    }

    /// The days looked at so far in the season day `day` lies in, and the hours of activity `def`
    /// given in it: nought of both before its first look and its first hour (slice B20d).
    pub fn this_season(&self, day: i64, def: u16) -> (i64, f64) {
        if season_of(day) != self.season {
            return (0, 0.0);
        }
        let hours = get(&self.now.hours, def).map_or(0.0, f64::from);
        (LOOK_DAYS * i64::from(self.now.looks), hours)
    }

    /// Hours of work of every kind.
    pub fn hours(&self, day: i64) -> f64 {
        self.read(day)
            .flat_map(|s| &s.hours)
            .map(|&(_, h)| f64::from(h))
            .sum()
    }

    /// Days what is read on day `day` covers, by the looks taken in them, a week apart: nought for
    /// a household not looked at yet.
    pub fn days(&self, day: i64) -> i64 {
        LOOK_DAYS * self.read(day).map(|s| i64::from(s.looks)).sum::<i64>()
    }

    /// `found` as a share of the looks taken; nought where none was.
    fn share(&self, day: i64, found: impl Fn(&Season) -> f64) -> f64 {
        let looks: f64 = self.read(day).map(|s| f64::from(s.looks)).sum();
        if looks > 0.0 {
            self.read(day).map(found).sum::<f64>() / looks
        } else {
            0.0
        }
    }

    /// The share of the looks that found it short of good `g`.
    pub fn lacked(&self, day: i64, g: u16) -> f64 {
        self.share(day, |s| f64::from(get(&s.lacked, g).unwrap_or(0)))
    }

    /// The share of its members' time spent ill.
    pub fn ill(&self, day: i64) -> f64 {
        self.share(day, |s| f64::from(s.ill))
    }

    /// The share of its members' time spent going hungry.
    pub fn hungry(&self, day: i64) -> f64 {
        self.share(day, |s| f64::from(s.hungry))
    }

    /// The tallies with each activity and good put where `activity` and `good` say it now is, those
    /// the content no longer has left out: for a world loaded under other content.
    pub fn carried_over(
        mut self,
        activity: &dyn Fn(u16) -> Option<u16>,
        good: &dyn Fn(u16) -> Option<u16>,
    ) -> Tallies {
        for s in [&mut self.now, &mut self.last] {
            for (a, h) in std::mem::take(&mut s.hours) {
                if let Some(a) = activity(a) {
                    add(&mut s.hours, a, h);
                }
            }
            for (g, n) in std::mem::take(&mut s.lacked) {
                if let Some(g) = good(g) {
                    add(&mut s.lacked, g, n);
                }
            }
        }
        self
    }

    /// Why these could not be a household's tallies, for one read from a save.
    pub fn problem(&self) -> Option<&'static str> {
        for s in [&self.now, &self.last] {
            let share = |x: f32| x.is_finite() && x >= 0.0 && x <= f32::from(s.looks) + 0.01;
            if !s.hours.iter().all(|&(_, h)| h.is_finite() && h >= 0.0) {
                return Some("hours of no amount");
            }
            if !s.lacked.iter().all(|&(_, n)| n <= s.looks) || !share(s.ill) || !share(s.hungry) {
                return Some("more found than it was looked at");
            }
        }
        None
    }
}

impl Household {
    /// `minutes` of a member's at activity `def` on day `day`, tallied if they are work.
    pub fn tally_work(&mut self, catalog: &Catalog, day: i64, def: u16, minutes: u32) {
        let work = catalog.activities.get(usize::from(def));
        if minutes > 0 && work.is_some_and(|a| is_work(a.behavior)) {
            self.tallies.worked(day, def, minutes as f32 / 60.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_is_followed_by_the_next_and_kept_as_the_last() {
        let mut t = Tallies::default();
        t.worked(3, 7, 2.0);
        t.worked(5, 2, 1.0);
        t.worked(5, 7, 0.5);
        assert_eq!(t.now.hours, [(2, 1.0), (7, 2.5)]);
        assert_eq!((t.hours_at(5, 7), t.hours(5)), (2.5, 3.5));
        // Into the next season: what was is the last one, and both are read.
        let next = (0..).find(|&d| season_of(d) == 1).expect("a season");
        assert_eq!(next, 92);
        t.worked(next, 7, 1.0);
        assert_eq!((t.hours_at(next, 7), t.hours(next)), (3.5, 4.5));
        // Unwritten, it is read as the day asked about would have it.
        let third = next + 95;
        assert_eq!(season_of(third), 2);
        assert_eq!(t.hours(third), 1.0);
        assert_eq!(t.hours(third + 95), 0.0);
        // Two seasons on, neither is left.
        t.worked(third + 95, 2, 4.0);
        assert_eq!(t.last, Season::default());
        assert_eq!(t.hours(third + 95), 4.0);
    }

    #[test]
    fn what_was_lacking_is_a_share_of_the_looks() {
        let mut t = Tallies::default();
        assert_eq!(t.lacked(0, 4), 0.0);
        let short = Look {
            lacked: vec![4, 1],
            ill: 0.5,
            hungry: 0.0,
        };
        t.looked(1, &short);
        assert_eq!(t.days(1), LOOK_DAYS);
        t.looked(8, &Look::default());
        assert_eq!((t.lacked(8, 4), t.lacked(8, 3)), (0.5, 0.0));
        assert_eq!((t.ill(8), t.hungry(8)), (0.25, 0.0));
        assert_eq!(t.problem(), None);
        t.now.lacked[0].1 = 3;
        assert!(t.problem().is_some());
    }

    #[test]
    fn tallies_follow_their_goods_and_work_into_other_content() {
        let mut t = Tallies::default();
        t.worked(0, 1, 1.0);
        t.worked(0, 2, 2.0);
        t.worked(0, 3, 4.0);
        let moved = t.carried_over(&|a| (a != 2).then(|| 10 - a), &|g| Some(g));
        assert_eq!(moved.now.hours, [(7, 4.0), (9, 1.0)]);
    }
}
