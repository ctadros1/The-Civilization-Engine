//! Which rows of the content can matter to anyone at all. Content lists goods and crafts nobody of
//! a world has come upon yet, and may never: such a row must change nothing for anyone, whatever
//! the content says of it.

use std::cell::OnceCell;
use std::sync::{MutexGuard, PoisonError};

use civ_land::LandParams;

use super::Population;
use crate::params::{Catalog, PeopleParams};
use crate::person::Household;
use crate::value;

/// The techniques the world's record of knowledge ([`Population::knowledge`]) says someone,
/// somewhere, ever came to know. The record only grows, so it is read on from where it was left;
/// one that is shorter than that is another record, and is read from its beginning. Derived, never
/// saved: after a load it is empty, and the first to ask reads the record that was loaded.
#[derive(Debug, Default)]
pub(super) struct EverKnown {
    /// Entries of the record read.
    read: usize,
    /// By technique; one past the end is unknown.
    known: Vec<bool>,
}

impl EverKnown {
    fn has(&self, t: usize) -> bool {
        self.known.get(t).copied().unwrap_or(false)
    }
}

impl Population {
    /// The techniques anyone ever knew, brought up to date ([`EverKnown`]).
    fn ever_known_now(&self) -> MutexGuard<'_, EverKnown> {
        let mut ever = self
            .ever_known
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if ever.read > self.knowledge.len() {
            *ever = EverKnown::default();
        }
        let from = ever.read;
        for e in &self.knowledge[from..] {
            let t = usize::from(e.technique);
            if ever.known.len() <= t {
                ever.known.resize(t + 1, false);
            }
            ever.known[t] = true;
        }
        ever.read = self.knowledge.len();
        ever
    }

    /// Forgets the techniques anyone ever knew: they are read again from the record.
    pub(super) fn forget_ever_known(&mut self) {
        *self
            .ever_known
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner) = EverKnown::default();
    }

    /// Fills in what the foods household `hh` cannot get itself cost it, by the energy in them
    /// ([`value::food_by_energy`]), but of a food only that it holds, that founders carry in, that
    /// the land or a field gives, or that is made by a way someone, somewhere, ever knew. Of any
    /// other nobody has ever had any, so it has no price: one that had was taken in payment, and
    /// put real goods off a seller's terms, before anyone could make it.
    pub(super) fn price_food_by_energy(
        &self,
        (catalog, params, land): (&Catalog, &PeopleParams, &LandParams),
        hh: &Household,
        costs: &mut [Option<f64>],
    ) {
        // Asked once for them all, and only for a food nothing else brings.
        let ever = OnceCell::new();
        let known = |t: usize| {
            let has = ever.get_or_init(|| self.ever_known_now()).has(t);
            debug_assert_eq!(
                has,
                self.knowledge.iter().any(|e| usize::from(e.technique) == t),
                "the techniques ever known are not the record's"
            );
            has
        };
        let to_be_had = |g: usize| {
            hh.stores.get(g).is_some_and(|&kg| kg > 0.0)
                || g == params.band.provisions_good
                || land.resources.iter().any(|r| r.good == g)
                || catalog
                    .crops
                    .iter()
                    .any(|c| c.good == g || c.seed_good == g)
                || catalog
                    .recipes
                    .iter()
                    .filter(|r| r.outputs.iter().any(|&(o, _)| o == g))
                    .any(|r| r.technique.is_none_or(known))
        };
        value::food_by_energy(&catalog.goods, costs, &to_be_had);
    }
}
