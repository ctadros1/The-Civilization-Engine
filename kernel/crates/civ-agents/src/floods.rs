//! High-water, flood and storm episodes (M6b slice BF): hydraulic inundation, displacement,
//! goods spoilage, scour collapse of crossings, and storm uplift damage.

use std::collections::BTreeSet;

use civ_core::{PermanentId, SimTime};

/// Recorded hazard provenance. Old snapshots have an unknown source; observations never
/// reveal this kernel-only attribution to people.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    pub known: bool,
    /// Every observer input that changed the hazard, in id order.
    pub observers: Vec<u32>,
}
impl Origin {
    pub fn recorded(mut observers: Vec<u32>) -> Self {
        observers.sort_unstable();
        observers.dedup();
        Self {
            known: true,
            observers,
        }
    }
    pub fn join(&mut self, other: &Self) {
        self.known &= other.known;
        self.observers.extend_from_slice(&other.observers);
        self.observers.sort_unstable();
        self.observers.dedup();
    }
    pub fn natural(&self) -> bool {
        self.known && self.observers.is_empty()
    }
}

/// An incident of high water on a river reach (M6b slice BF).
#[derive(Clone, Debug, PartialEq)]
pub struct HighWater {
    pub origin: Origin,
    /// Its id, from 1.
    pub id: u32,
    /// Reach index on the river network.
    pub reach: u16,
    /// Settlement it affects, if any.
    pub settlement: Option<PermanentId>,
    /// Centroid or representative location of the reach, metres.
    pub at: (f32, f32),
    /// When flood stage began.
    pub began: SimTime,
    /// When floodwaters receded: set by [`Floods::recede`], which also lets it go from those open.
    pub ended: Option<SimTime>,
    /// Peak discharge during the event, m³/s.
    pub peak_discharge: f32,
    /// Peak stage above bed, metres.
    pub peak_stage: f32,
    /// Flood episode it belongs to, if part of a multi-reach or multi-day flood event.
    pub episode: Option<u32>,
    /// Number of buildings flooded.
    pub buildings_flooded: u32,
    /// Number of fields submerged.
    pub fields_flooded: u32,
    /// Kilograms of floor-stored goods spoiled.
    pub spoiled_kg: f32,
    /// Crossings scoured away by high water.
    pub scoured_crossings: u32,
}

/// A flood episode: high waters across reaches (M6b slice BF: an episode).
#[derive(Clone, Debug, PartialEq)]
pub struct FloodEpisode {
    pub origin: Origin,
    /// Its id, from 1.
    pub id: u32,
    /// Settlement where it began or primarily impacts.
    pub settlement: Option<PermanentId>,
    /// First reach where bankfull discharge was exceeded.
    pub first_reach: u16,
    /// When the flood episode began.
    pub began: SimTime,
    /// When all high water receded.
    pub ended: Option<SimTime>,
    /// Peak discharge observed, m³/s.
    pub peak_discharge: f32,
    /// High-water incident ids that are part of this episode.
    pub high_waters: Vec<u32>,
    /// Total kilograms of goods spoiled.
    pub total_spoiled_kg: f32,
    /// Total buildings inundated.
    pub total_buildings: u32,
    /// Fields whose sown crop it drowned (five days under water), counted as each lapsed.
    pub total_fields_lost: u32,
    /// The deepest water it put over a building or a field (at its centre's cell) on any of its
    /// days, metres; 0 when none was, or in a save from before it was kept (unknown). Kept for
    /// the record only: nothing decides on it.
    pub peak_depth_m: f32,
}

/// An incident of storm damage to a building (M6b slice BF).
#[derive(Clone, Debug, PartialEq)]
pub struct StormDamage {
    pub origin: Origin,
    /// Its id, from 1.
    pub id: u32,
    /// The building damaged.
    pub building: PermanentId,
    /// The household owning the building.
    pub household: PermanentId,
    /// Settlement where it stands.
    pub settlement: Option<PermanentId>,
    /// Location of the building, metres.
    pub at: (f32, f32),
    /// When the damage occurred.
    pub time: SimTime,
    /// Wind speed in m/s at the time.
    pub wind_speed_ms: f32,
    /// Dynamic wind uplift pressure, Pa: q = 0.5 * rho * V^2.
    pub uplift_pa: f32,
    /// Storm episode it belongs to.
    pub episode: Option<u32>,
}

/// A storm episode: windstorm crossing the world (M6b slice BF).
#[derive(Clone, Debug, PartialEq)]
pub struct StormEpisode {
    pub origin: Origin,
    /// Its id, from 1.
    pub id: u32,
    /// Settlement it affects, if any.
    pub settlement: Option<PermanentId>,
    /// When the storm began.
    pub began: SimTime,
    /// When the storm passed.
    pub ended: Option<SimTime>,
    /// Peak wind speed, m/s.
    pub peak_wind_speed_ms: f32,
    /// Damage incident ids.
    pub damages: Vec<u32>,
}

/// The high waters still open, by reach, so that finding one does not look through every high
/// water there ever was. Derived: never saved, and read again from the list after a load or
/// after the list was changed by hand.
#[derive(Clone, Debug, Default)]
struct OpenWaters {
    /// The reach of each and its place in the list.
    at: BTreeSet<(u16, usize)>,
    /// How many of the list have been read into it. The list only grows, at its end.
    read: usize,
    /// High waters looked at, ever: what the search costs, for the tests.
    looked: u64,
}

impl PartialEq for OpenWaters {
    /// Always equal: it says nothing the list does not, and a loaded world's is not yet read.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Container for all flood and storm incidents and episodes (M6b slice BF).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Floods {
    pub high_waters: Vec<HighWater>,
    pub flood_episodes: Vec<FloodEpisode>,
    pub storm_damages: Vec<StormDamage>,
    pub storm_episodes: Vec<StormEpisode>,
    open: OpenWaters,
}

impl Floods {
    /// Reads the high waters recorded since it last did into those open: all of them once after a
    /// load, else only the new.
    fn read_new(&mut self) {
        if self.high_waters.len() < self.open.read {
            self.forget_open();
        }
        for (i, hw) in self.high_waters.iter().enumerate().skip(self.open.read) {
            self.open.looked += 1;
            if hw.ended.is_none() {
                self.open.at.insert((hw.reach, i));
            }
        }
        self.open.read = self.high_waters.len();
    }

    /// Forgets which high waters are open, to be read again when next asked: after the list was
    /// changed by hand.
    pub fn forget_open(&mut self) {
        self.open.at.clear();
        self.open.read = 0;
    }

    /// The place in the list of the high water open on `reach`. There is at most one: another is
    /// recorded only where none is open.
    pub fn open_on(&mut self, reach: u16) -> Option<usize> {
        self.read_new();
        let found = self
            .open
            .at
            .range((reach, 0)..=(reach, usize::MAX))
            .next()
            .map(|&(_, i)| i);
        self.open.looked += u64::from(found.is_some());
        found
    }

    /// The places in the list of every open high water, in the list's order.
    pub fn open_waters(&mut self) -> Vec<usize> {
        self.read_new();
        let mut open: Vec<usize> = self.open.at.iter().map(|&(_, i)| i).collect();
        open.sort_unstable();
        self.open.looked += open.len() as u64;
        open
    }

    /// Whether any high water of flood episode `episode` is open.
    pub fn open_in_episode(&mut self, episode: u32) -> bool {
        self.read_new();
        for &(_, i) in &self.open.at {
            self.open.looked += 1;
            if self.high_waters[i].episode == Some(episode) {
                return true;
            }
        }
        false
    }

    /// The high water at place `i` in the list has gone down.
    pub fn recede(&mut self, i: usize, now: SimTime) {
        let hw = &mut self.high_waters[i];
        hw.ended = Some(now);
        self.open.at.remove(&(hw.reach, i));
    }

    /// Whether those kept as open are those a look through the whole list finds, of what has been
    /// read of it.
    pub fn open_is_right(&self) -> bool {
        let read = self.high_waters.iter().enumerate().take(self.open.read);
        read.filter(|(_, hw)| hw.ended.is_none())
            .map(|(i, hw)| (hw.reach, i))
            .collect::<BTreeSet<_>>()
            == self.open.at
    }

    /// How many high waters have been looked at to find the open ones since this was made or
    /// loaded.
    pub fn waters_looked_at(&self) -> u64 {
        self.open.looked
    }

    /// Returns true if any high water incident is currently active.
    pub fn active_flood(&self) -> bool {
        self.high_waters.iter().any(|hw| hw.ended.is_none())
    }

    /// Returns true if any storm episode is currently active.
    pub fn active_storm(&self) -> bool {
        self.storm_episodes.iter().any(|st| st.ended.is_none())
    }

    /// The latest active flood episode, if any.
    pub fn current_flood_episode(&self) -> Option<&FloodEpisode> {
        self.flood_episodes.iter().find(|e| e.ended.is_none())
    }

    /// The latest active flood episode mutably, if any.
    pub fn current_flood_episode_mut(&mut self) -> Option<&mut FloodEpisode> {
        self.flood_episodes.iter_mut().find(|e| e.ended.is_none())
    }

    /// The latest active storm episode, if any.
    pub fn current_storm_episode(&self) -> Option<&StormEpisode> {
        self.storm_episodes.iter().find(|e| e.ended.is_none())
    }

    /// The latest active storm episode mutably, if any.
    pub fn current_storm_episode_mut(&mut self) -> Option<&mut StormEpisode> {
        self.storm_episodes.iter_mut().find(|e| e.ended.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn high(id: u32, reach: u16, began: SimTime, ended: Option<SimTime>) -> HighWater {
        HighWater {
            origin: Origin::default(),
            id,
            reach,
            settlement: None,
            at: (0.0, 0.0),
            began,
            ended,
            peak_discharge: 1.0,
            peak_stage: 0.0,
            episode: Some(1),
            buildings_flooded: 0,
            fields_flooded: 0,
            spoiled_kg: 0.0,
            scoured_crossings: 0,
        }
    }

    #[test]
    fn the_open_high_waters_kept_follow_the_list() {
        let now = SimTime::from_minutes(1440);
        let mut f = Floods::default();
        assert_eq!((f.open_on(3), f.open_waters()), (None, Vec::new()));
        f.high_waters.push(high(1, 9, now, None));
        f.high_waters.push(high(2, 3, now, None));
        f.high_waters.push(high(3, 5, now, Some(now)));
        // In the list's order, whatever their reaches; one recorded ended is not among them.
        assert_eq!(f.open_waters(), [0, 1]);
        assert_eq!(
            (f.open_on(9), f.open_on(3), f.open_on(5)),
            (Some(0), Some(1), None)
        );
        assert!(f.open_in_episode(1) && !f.open_in_episode(2));
        // One gone down on the day it rose, and the reach up again the same day.
        f.recede(1, now);
        assert_eq!(f.high_waters[1].ended, Some(now));
        assert_eq!((f.open_on(3), f.open_waters()), (None, vec![0]));
        f.high_waters.push(high(4, 3, now, None));
        assert_eq!((f.open_on(3), f.open_waters()), (Some(3), vec![0, 3]));
        assert!(f.open_is_right());
        // Read again from the list, or from a shorter one, it is the same as if kept.
        f.forget_open();
        assert!(f.open_is_right());
        assert_eq!(f.open_waters(), [0, 3]);
        f.high_waters.truncate(2);
        assert_eq!(f.open_waters(), [0]);
        f.recede(0, now);
        assert!(!f.open_in_episode(1) && f.open_waters().is_empty() && f.open_is_right());
    }

    #[test]
    fn floods_long_past_are_not_looked_at_again() {
        let now = SimTime::from_minutes(1440);
        let a_day = |old: u32| {
            let mut f = Floods::default();
            for id in 1..=old {
                f.high_waters
                    .push(high(id, (id % 8) as u16, now, Some(now)));
            }
            f.high_waters.push(high(old + 1, 2, now, None));
            f.high_waters.push(high(old + 2, 6, now, None));
            // Read once, as after a load.
            assert_eq!(f.open_waters().len(), 2);
            let before = f.waters_looked_at();
            for reach in 0..8 {
                f.open_on(reach);
            }
            f.open_waters();
            f.waters_looked_at() - before
        };
        assert_eq!(a_day(0), 4);
        assert_eq!(a_day(5_000), 4);
    }
}
