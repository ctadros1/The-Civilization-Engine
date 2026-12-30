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

    /// By good, whether a recipe gives it that needs no technique, or one someone ever knew.
    fn goods_ever_made(&self, catalog: &Catalog) -> Vec<bool> {
        let ever = self.ever_known_now();
        let mut made = vec![false; catalog.goods.len()];
        let ways = catalog.recipes.iter();
        for r in ways.filter(|r| r.technique.is_none_or(|t| ever.has(t))) {
            for &(o, _) in &r.outputs {
                if let Some(slot) = made.get_mut(o) {
                    *slot = true;
                }
            }
        }
        made
    }

    /// Fills in what the foods household `hh` cannot get itself cost it, by the energy in them
    /// ([`value::food_by_energy`]), but of a food only that it holds, that founders carry in, that
    /// the land gives, that a crop these people grow gives ([`crate::params::FarmParams::grown`]:
    /// of one nobody here grows nobody could tell what it takes, slice B20c), or that is made by a
    /// way someone, somewhere, ever knew. Of any other nobody has ever had any, so it has no price:
    /// one that had was taken in payment, and put real goods off a seller's terms, before anyone
    /// could make it.
    pub(super) fn price_food_by_energy(
        &self,
        (catalog, params, land): (&Catalog, &PeopleParams, &LandParams),
        hh: &Household,
        costs: &mut [Option<f64>],
    ) {
        // Read off the recipes in one pass for them all, and only for a food nothing else brings.
        let once = OnceCell::new();
        let ever_made = |g: usize| {
            let by_good: &Vec<bool> = once.get_or_init(|| self.goods_ever_made(catalog));
            let made = by_good.get(g).copied().unwrap_or(false);
            debug_assert_eq!(
                made,
                catalog.recipes.iter().any(|r| {
                    let known = |t: usize| {
                        let mut record = self.knowledge.iter();
                        record.any(|e| usize::from(e.technique) == t)
                    };
                    r.outputs.iter().any(|&(o, _)| o == g) && r.technique.is_none_or(known)
                }),
                "the techniques ever known are not the record's"
            );
            made
        };
        let to_be_had = |g: usize| {
            hh.stores.get(g).is_some_and(|&kg| kg > 0.0)
                || g == params.band.provisions_good
                || land.resources.iter().any(|r| r.good == g)
                || params
                    .farm
                    .grown()
                    .filter_map(|ci| catalog.crops.get(ci))
                    .any(|c| c.good == g || c.seed_good == g)
                || ever_made(g)
        };
        value::food_by_energy(&catalog.goods, costs, &to_be_had);
    }
}
