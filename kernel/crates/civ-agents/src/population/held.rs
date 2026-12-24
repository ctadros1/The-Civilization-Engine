//! What a household holds on the land, from the index of buildings by household (live-scale slice
//! L06.1): whether one is housed was asked at each weighing of a purchase, of every building in
//! the world, twice.

use civ_land::{Building, Land};

use super::*;

impl Population {
    /// Whether the index of buildings by household still stands for the buildings it was made of:
    /// they are only added at the end or taken out in place, so the last it holds stands where it
    /// stood only if none was taken out since.
    pub(super) fn building_index_stands(&self, land: &Land) -> bool {
        let n = self.buildings_indexed;
        n <= land.buildings.len()
            && n.checked_sub(1).map(|i| land.buildings[i].id) == self.buildings_last
    }

    /// The buildings of household `id`, in the land's order: from the index
    /// ([`Self::index_buildings`]) as far as it goes, and those put up since from the land's own
    /// list; from that list alone once one the index holds was taken out. What a reading of every
    /// building finds, checked against it under debug assertions.
    pub(super) fn buildings_held<'a>(
        &'a self,
        land: &'a Land,
        id: PermanentId,
    ) -> impl Iterator<Item = &'a Building> {
        let (held, since): (&[u32], usize) = if self.building_index_stands(land) {
            let held = self.building_index.get(&id).map_or(&[][..], Vec::as_slice);
            (held, self.buildings_indexed)
        } else {
            (&[], 0)
        };
        counted::buildings(held.len() + land.buildings.len() - since);
        let found = move || {
            held.iter().map(|&i| &land.buildings[i as usize]).chain(
                land.buildings[since..]
                    .iter()
                    .filter(move |b| b.household == id),
            )
        };
        debug_assert!(
            found().map(|b| b.id).eq(land
                .buildings
                .iter()
                .filter(|b| b.household == id)
                .map(|b| b.id)),
            "a building changed hands without the index knowing"
        );
        found()
    }
}
