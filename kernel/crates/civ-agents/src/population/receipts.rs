//! Decision receipts where nobody decides any more (live-scale slice L14). A person keeps their
//! last [`RECEIPT_RING`](crate::person::RECEIPT_RING), and a new one pushes the oldest out; but a
//! place lived by household makes none, so what its people chose while it was last lived in
//! detail stayed with them for good. Here it goes, a few days after.
//!
//! No life reads what goes: the one rule that reads receipts, whom somebody stranded across the
//! water has asked already (`giver_across` in `ferry.rs`), looks back a day, and
//! [`RECEIPTS_KEPT_DAYS`] is longer. The rest of their readers show or save them.

use civ_core::time::MINUTES_PER_DAY;
use civ_core::{Handle, PermanentId, SimTime};

use super::Population;
use crate::person::{Person, RECEIPTS_KEPT_DAYS};

impl Population {
    /// At the midnight `now`, lets go the receipts older than [`RECEIPTS_KEPT_DAYS`] of the people
    /// of places lived by household, but not those of `followed`, whom the observer follows. A
    /// place held Detailed is lived in detail and keeps its people's, as is every place of a world
    /// lived so throughout.
    pub fn let_go_receipts(&mut self, now: SimTime, followed: Option<PermanentId>) {
        if self.household_resolved().is_empty() {
            return;
        }
        let before = now.plus_minutes(-RECEIPTS_KEPT_DAYS * MINUTES_PER_DAY);
        let old: Vec<Handle<Person>> = self
            .people
            .iter()
            .filter(|(_, p)| {
                p.receipts.front().is_some_and(|r| r.at < before) && Some(p.id) != followed
            })
            .map(|(h, _)| h)
            .filter(|&h| self.resolved_person(h))
            .collect();
        for h in old {
            if let Some(p) = self.people.get_mut(h) {
                p.forget_receipts(before);
            }
        }
    }
}
