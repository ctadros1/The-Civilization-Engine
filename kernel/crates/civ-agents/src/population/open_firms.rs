//! Workshops found without walking every one there has been (live-scale slice L14). A closed
//! workshop stays on record for good, so [`Population::firms`] only grows, while a village keeps
//! a handful open: every purchase, transfer and search for work walked the closed ones too.
//!
//! The index is worked out from the list and never saved. An empty one is always right: what it
//! does not know is walked as before, so firms put in by hand, as tests do, are found, and one
//! closed by hand is passed over. A firm on record is never taken out of the list, moved within it
//! or opened again; where a test does, [`Population::forget_derived`] has emptied the index.

use civ_core::{FastMap, PermanentId};

use super::Population;
use crate::firm::Firm;

/// Where each firm stands in the list, and which are open, for the first `upto` of them.
#[derive(Debug, Default)]
pub(crate) struct FirmIndex {
    at: FastMap<PermanentId, u32>,
    /// The open ones' places, in the order they were founded.
    open: Vec<u32>,
    upto: usize,
}

impl FirmIndex {
    /// Takes in the firms at the end of the list it does not know yet.
    fn catch_up(&mut self, firms: &[Firm]) {
        for (i, f) in firms.iter().enumerate().skip(self.upto) {
            self.at.entry(f.id).or_insert(i as u32);
            if f.is_open() {
                self.open.push(i as u32);
            }
            self.upto = i + 1;
        }
    }

    /// The firm at `i` has closed.
    fn closed(&mut self, i: usize) {
        if let Ok(k) = self.open.binary_search(&(i as u32)) {
            self.open.remove(k);
        }
    }

    /// The firms at the end of the list it does not know yet.
    fn rest<'a>(&self, firms: &'a [Firm]) -> &'a [Firm] {
        firms.get(self.upto..).unwrap_or_default()
    }

    /// Where the firm `id` stands in the list.
    fn position(&self, firms: &[Firm], id: PermanentId) -> Option<usize> {
        self.at.get(&id).map(|&i| i as usize).or_else(|| {
            let i = self.rest(firms).iter().position(|f| f.id == id)?;
            Some(self.upto + i)
        })
    }

    /// The open firms, in the order they were founded.
    fn open<'a>(&'a self, firms: &'a [Firm]) -> impl Iterator<Item = &'a Firm> {
        self.open
            .iter()
            .filter_map(move |&i| firms.get(i as usize))
            .chain(self.rest(firms))
            .filter(|f| f.is_open())
    }

    /// Bytes it holds.
    pub(super) fn heap_bytes(&self) -> usize {
        civ_core::heap::map(&self.at) + civ_core::heap::list(&self.open)
    }
}

impl Population {
    /// Has the index of workshops know every firm on record: the world calls it before each
    /// advance and wherever a firm is founded or closes.
    pub(super) fn index_firms(&mut self) {
        self.firm_index.catch_up(&self.firms);
    }

    /// Works the index of workshops out again, after loading.
    pub(super) fn index_firms_afresh(&mut self) {
        self.firm_index = FirmIndex::default();
        self.index_firms();
    }

    /// Firm `id` has just closed: the index passes it over from now on.
    pub(super) fn index_closed(&mut self, id: PermanentId) {
        self.index_firms();
        if let Some(i) = self.firm_at(id) {
            self.firm_index.closed(i);
        }
    }

    /// Where firm `id`, open or closed, stands in [`Population::firms`]. Checked against a walk of
    /// them all whenever debug checks are on.
    pub(super) fn firm_at(&self, id: PermanentId) -> Option<usize> {
        let at = self.firm_index.position(&self.firms, id);
        debug_assert_eq!(
            at,
            self.firms.iter().position(|f| f.id == id),
            "the index of workshops is out of step at {id}"
        );
        at
    }

    /// The open workshops, in the order they were founded: what a walk of every firm there has
    /// been finds, and checked against it whenever debug checks are on.
    pub fn open_firms(&self) -> impl Iterator<Item = &Firm> {
        #[cfg(debug_assertions)]
        {
            let walked = self.firms.iter().filter(|f| f.is_open());
            let known = self.firm_index.open(&self.firms);
            assert!(
                walked.map(|f| f.id).eq(known.map(|f| f.id)),
                "the index of open workshops is out of step"
            );
        }
        self.firm_index.open(&self.firms)
    }
}

#[cfg(test)]
mod tests {
    use civ_core::SimTime;

    use super::*;
    use crate::firm::Exit;

    fn pid(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("non-zero")
    }

    fn firm(n: u64, owner: u64) -> Firm {
        Firm::new(
            pid(n),
            pid(owner),
            pid(owner + 1),
            None,
            0,
            3,
            SimTime::ZERO,
        )
    }

    /// What the index finds is what a walk of every firm finds.
    fn agrees(pop: &Population, known: usize) {
        assert_eq!(pop.firm_index.upto, known, "firms the index knows");
        let open: Vec<PermanentId> = pop.open_firms().map(|f| f.id).collect();
        let walked: Vec<PermanentId> = pop
            .firms
            .iter()
            .filter(|f| f.is_open())
            .map(|f| f.id)
            .collect();
        assert_eq!(open, walked);
        for n in 1..60 {
            let walked = pop.firms.iter().position(|f| f.id == pid(n));
            assert_eq!(pop.firm_at(pid(n)), walked, "firm {n}");
            assert_eq!(pop.firm(pid(n)).map(|f| f.id), walked.map(|_| pid(n)));
        }
    }

    #[test]
    fn an_index_that_knows_none_some_or_all_firms_finds_what_a_walk_finds() {
        let mut pop = Population::new();
        agrees(&pop, 0);
        pop.index_firms();
        agrees(&pop, 0);
        // Put in by hand: walked until the index catches up.
        for n in [10, 30, 20] {
            pop.firms.push(firm(n, 40));
        }
        agrees(&pop, 0);
        pop.index_firms();
        agrees(&pop, 3);
        pop.firms.push(firm(5, 40));
        agrees(&pop, 3);
        // Closed by hand, one the index knows and one it does not: passed over.
        for i in [1, 3] {
            pop.firms[i].closed = Some((SimTime::ZERO, Exit::Idle));
        }
        agrees(&pop, 3);
        pop.index_firms();
        agrees(&pop, 4);
        assert_eq!(
            pop.firm_index.open,
            [0, 1, 2],
            "the one closed since is new"
        );
        pop.index_closed(pid(30));
        agrees(&pop, 4);
        assert_eq!(pop.firm_index.open, [0, 2]);
        // Closed twice, or a firm nobody knows: nothing to do.
        pop.index_closed(pid(30));
        pop.index_closed(pid(50));
        agrees(&pop, 4);
        assert_eq!(pop.firm_index.open, [0, 2]);
    }

    #[test]
    fn a_thousand_closed_firms_are_not_in_the_list_of_open_ones() {
        let mut pop = Population::new();
        for n in 100..1100 {
            pop.firms.push(firm(n, 40));
            pop.firms[n as usize - 100].closed = Some((SimTime::ZERO, Exit::Idle));
            pop.index_closed(pid(n));
        }
        pop.firms.push(firm(7, 40));
        pop.index_firms();
        agrees(&pop, 1001);
        assert_eq!(pop.firm_index.open, [1000]);
        // The same worked out again, as after loading.
        pop.index_firms_afresh();
        agrees(&pop, 1001);
        assert_eq!(pop.firm_index.open, [1000]);
    }

    #[test]
    fn a_list_put_in_place_of_another_by_hand_is_walked() {
        let mut pop = Population::new();
        pop.firms = vec![firm(10, 40), firm(11, 40), firm(12, 40)];
        pop.index_firms();
        pop.forget_derived();
        pop.firms = vec![firm(12, 40)];
        agrees(&pop, 0);
        pop.index_firms();
        agrees(&pop, 1);
    }
}
