//! What a population holds in memory, by structure, for a bench's account of it (live-scale slice
//! L01). Items' own lists are counted for the largest structures only; what is left out shows as
//! the difference from what the process holds. Nothing that lives the world reads it.

use civ_core::heap::{list, lists, map, tree};
use civ_world::nav::TravelField;

use super::{HomeField, Population};

impl HomeField {
    fn heap_bytes(&self) -> usize {
        self.reach.heap_bytes()
            + list(&self.banks)
            + list(&self.springs)
            + lists(&self.places)
            + self.candidates.get().map_or(0, |c| list(&c.0))
    }
}

impl Population {
    /// Travel fields kept, and the bytes they hold.
    pub fn travel_fields(&self) -> (usize, usize) {
        let homes = self.homes.values().map(HomeField::heap_bytes);
        let boats = self.boat_fields.values();
        let boats = boats.map(|b| b.far.heap_bytes() + b.home.heap_bytes());
        let across = self.across_fields.values();
        let across = across.map(|a| TravelField::heap_bytes(&a.field));
        let count = self.homes.len() + 2 * self.boat_fields.len() + self.across_fields.len();
        (count, homes.chain(boats).chain(across).sum())
    }

    /// Bytes it holds, by structure ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> Vec<(&'static str, usize)> {
        let receipts: usize = self
            .people
            .iter()
            .map(|(_, p)| {
                p.receipts.capacity() * size_of::<crate::Receipt>()
                    + p.receipts
                        .iter()
                        .map(|r| list(&r.others) + list(&r.excluded))
                        .sum::<usize>()
            })
            .sum();
        let own: usize = self
            .people
            .iter()
            .map(|(_, p)| list(&p.knows) + list(&p.skills) + list(&p.act.steps))
            .sum();
        let households: usize = self
            .households
            .iter()
            .map(|(_, h)| list(&h.stores) + list(&h.known) + list(&h.offers) + list(&h.members))
            .sum();
        let residences: usize = self.records.values().map(|r| list(&r.residence)).sum();
        let ties: usize = self
            .ties
            .holders()
            .iter()
            .map(|&p| std::mem::size_of_val(self.ties.of(p)))
            .sum();
        let route =
            |r: &Option<super::CachedRoute>| r.as_ref().map_or(0, |r| list(&r.0) + list(&r.1));
        let routes: usize = [&self.routes, &self.routes_old]
            .into_iter()
            .map(|m| map(m) + m.values().map(route).sum::<usize>())
            .sum::<usize>()
            + map(&self.traces)
            + self
                .traces
                .values()
                .map(|t| list(&t.points) + size_of_val(&*t.plain) + size_of_val(&*t.along))
                .sum::<usize>();
        let landmarks = self.landmarks.as_ref().map_or(0, |l| {
            let built = l.built.iter().flatten().map(|b| b.0.heap_bytes());
            let spare = l.spare.iter().map(|s| s.landmarks.heap_bytes());
            built.chain(spare).sum()
        });
        let blocks = map(&self.day_blocks) + self.day_blocks.values().map(list).sum::<usize>();
        vec![
            ("travel fields", self.travel_fields().1),
            ("route landmarks", landmarks),
            ("route steps", self.steps.heap_bytes()),
            ("routes and walks remembered", routes),
            (
                "places by block",
                self.places.iter().map(|p| list(&p.blocks)).sum(),
            ),
            ("people", self.people.heap_bytes() + own),
            ("decision receipts", receipts),
            ("households", self.households.heap_bytes() + households),
            ("ties", ties),
            ("workshops by id", self.firm_index.heap_bytes()),
            ("records of everyone", tree(&self.records) + residences),
            ("chronicle", list(&self.chronicle)),
            ("days shown of people by household", blocks),
        ]
    }
}
