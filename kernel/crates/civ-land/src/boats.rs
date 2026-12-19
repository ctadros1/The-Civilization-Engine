//! Boats (M8b slice CO; ADR-0029 §2, §5): a boat is a record of its own, not a good in a store.
//! It is of a vehicle the content authors (the dugout first), belongs to a household, and stands
//! drawn up at the bank cell where it was last left. One being made is worked on there until its
//! labour is done; once made it ages by the day and is past use when its life is spent, and so
//! does one being made that nobody is left to finish. When its household is no more and its
//! people join another of the same settlement, it passes to that household; made, it passes to
//! one of another settlement too, standing where it is until someone of that household fetches it
//! home. One nobody is left to take is taken up by a household that would otherwise make one of
//! its own. Every boat begun, made, moved, passed on, taken up or gone bumps
//! [`Boats::revision`].
//!
//! A made boat may be **held** (the ferry brief §7.5): spoken for by the member of its household
//! who chose a plan that uses it, from that choice until they draw it up at the bank the plan
//! leaves it at (`back`), or give the plan up. Nobody else plans with a held boat. Every hold
//! taken or released bumps the revision too.

use std::collections::BTreeMap;

use civ_core::PermanentId;

/// One boat.
#[derive(Clone, Debug, PartialEq)]
pub struct Boat {
    pub id: PermanentId,
    /// Its vehicle, by catalog index.
    pub vehicle: u16,
    /// The household it belongs to.
    pub owner: PermanentId,
    /// The land cell beside the river where it is drawn up.
    pub at: u32,
    /// The day it was made.
    pub made: i64,
    /// The share of its life spent, 0 to 1.
    pub wear: f32,
    /// Hours of work making it takes, and those done (M8b slice CO, third part): it is made, and
    /// can be used, once they are equal. A boat given whole has both at 0.
    pub labour_h: f32,
    pub work_h: f32,
    /// The hours a year its household expected it to save when it began it.
    pub saves_h_year: f32,
    /// The day the last session of work on it began, and how many began one that day.
    pub crew: (i64, u8),
}

impl Boat {
    /// Whether its making is done.
    pub fn made(&self) -> bool {
        self.work_h + 1e-3 >= self.labour_h
    }
}

/// Who has spoken for a boat, and where their plan leaves it (the ferry brief §7.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    /// The member of the boat's household who holds it.
    pub holder: PermanentId,
    /// The minute they took it.
    pub held_at: i64,
    /// The bank cell their plan draws it up at last.
    pub back: u32,
}

/// Every boat in the world, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boats {
    pub list: Vec<Boat>,
    revision: u32,
    /// The holds on boats, by the boat's id.
    holds: BTreeMap<PermanentId, Hold>,
}

impl Boats {
    /// Boats as saved, with their holds by boat id.
    pub fn from_saved(list: Vec<Boat>, revision: u32, holds: BTreeMap<PermanentId, Hold>) -> Boats {
        Boats {
            list,
            revision,
            holds,
        }
    }

    /// The hold on boat `boat`, if it is held.
    pub fn hold(&self, boat: PermanentId) -> Option<&Hold> {
        self.holds.get(&boat)
    }

    /// Every hold, by boat id.
    pub fn holds(&self) -> impl Iterator<Item = (PermanentId, &Hold)> {
        self.holds.iter().map(|(&b, h)| (b, h))
    }

    /// The boat `who` holds, by its index in the list.
    pub fn held_by(&self, who: PermanentId) -> Option<usize> {
        let (&boat, _) = self.holds.iter().find(|(_, h)| h.holder == who)?;
        self.list.iter().position(|b| b.id == boat)
    }

    /// Whether boat `boat` is held by someone other than `who`.
    pub fn held_by_another(&self, boat: PermanentId, who: Option<PermanentId>) -> bool {
        self.holds.get(&boat).is_some_and(|h| Some(h.holder) != who)
    }

    /// Boat `boat` is held by `hold` now, in place of any hold it had.
    pub fn take_hold(&mut self, boat: PermanentId, hold: Hold) {
        if self.holds.get(&boat) != Some(&hold) {
            self.holds.insert(boat, hold);
            self.changed();
        }
    }

    /// Boat `boat` was held by `hold` all along, as a save from before holds were kept implies
    /// (the ferry brief §7.8): nothing changed, so the revision stands.
    pub fn restore_hold(&mut self, boat: PermanentId, hold: Hold) {
        self.holds.insert(boat, hold);
    }

    /// Boat `boat` is free now.
    pub fn release(&mut self, boat: PermanentId) {
        if self.holds.remove(&boat).is_some() {
            self.changed();
        }
    }

    /// Changes whenever a boat is made, moved, passed on or gone; 0 while there has never been one.
    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// Notes that a boat was made, moved, passed on or gone.
    pub fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1).max(1);
    }

    /// The boats household `owner` has, made or being made, oldest first.
    pub fn of(&self, owner: PermanentId) -> impl Iterator<Item = &Boat> {
        self.list.iter().filter(move |b| b.owner == owner)
    }

    /// The boats household `owner` has that are made, oldest first.
    pub fn made_of(&self, owner: PermanentId) -> impl Iterator<Item = &Boat> {
        self.of(owner).filter(|b| b.made())
    }

    /// A day's ageing: each boat spends a day of its vehicle's life (`life_days(vehicle)`), and
    /// those past use are taken from the list and returned. One being made ages too once its
    /// household is no more (`nobodys(owner)`, backlog D, eleventh item): a hull or a cart left
    /// half made in the open weathers as a made one does, and is gone when that life is spent.
    pub fn age(
        &mut self,
        life_days: impl Fn(u16) -> f64,
        nobodys: impl Fn(PermanentId) -> bool,
    ) -> Vec<Boat> {
        for b in self
            .list
            .iter_mut()
            .filter(|b| b.made() || nobodys(b.owner))
        {
            let life = life_days(b.vehicle).max(1.0);
            b.wear = (f64::from(b.wear) + 1.0 / life).min(1.0) as f32;
        }
        let (gone, kept): (Vec<Boat>, Vec<Boat>) = std::mem::take(&mut self.list)
            .into_iter()
            .partition(|b| b.wear >= 1.0);
        self.list = kept;
        if !gone.is_empty() {
            // A hold ends with its boat (the ferry brief §7.6.5).
            for b in &gone {
                self.holds.remove(&b.id);
            }
            self.changed();
        }
        gone
    }

    /// What is wrong with the record, for the invariant checks.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        for w in self.list.windows(2) {
            if w[0].id >= w[1].id {
                p.push(format!("boats {} and {} out of order", w[0].id, w[1].id));
            }
        }
        for (boat, h) in &self.holds {
            match self.list.iter().find(|b| b.id == *boat) {
                None => p.push(format!("a hold on boat {boat}, which is not in the list")),
                Some(b) if !b.made() => p.push(format!("boat {boat} is held before it is made")),
                Some(_) => {}
            }
            if self
                .holds
                .iter()
                .any(|(other, x)| other != boat && x.holder == h.holder)
            {
                p.push(format!("{} holds two boats", h.holder));
            }
        }
        for b in &self.list {
            if !(0.0..1.0).contains(&b.wear) {
                p.push(format!("boat {} worn {} yet kept", b.id, b.wear));
            }
            if !(b.labour_h >= 0.0 && (0.0..=b.labour_h + 1e-3).contains(&b.work_h)) {
                p.push(format!(
                    "boat {} has {} of {} hours of work",
                    b.id, b.work_h, b.labour_h
                ));
            }
        }
        p
    }
}
