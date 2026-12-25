//! A field, building or plot by its own id (live-scale slices L06.1 and L09a). Each list is added
//! to at its end with ids that only ever go up, and what is taken out leaves the rest in place, so
//! an id is found by halves instead of by reading the whole world's. Nothing is kept to go stale,
//! and nothing leans on that order: what stands where the halving ends is asked for its id, and
//! where it has another (the one asked for is gone, or a list was put together out of order) the
//! whole list is read, as it always was.

use civ_core::PermanentId;

use crate::{Building, Field, Land, Plot};

/// Where in `list` the one of id `id` stands.
fn at<T>(list: &[T], id: PermanentId, id_of: impl Fn(&T) -> PermanentId) -> Option<usize> {
    let halved = list.partition_point(|x| id_of(x) < id);
    if list.get(halved).is_some_and(|x| id_of(x) == id) {
        debug_assert_eq!(
            Some(halved),
            list.iter().position(|x| id_of(x) == id),
            "two of one id"
        );
        return Some(halved);
    }
    list.iter().position(|x| id_of(x) == id)
}

impl Land {
    /// Where among the land's fields the field of id `id` stands: what a reading of them all
    /// finds.
    pub fn field_at(&self, id: PermanentId) -> Option<usize> {
        at(&self.fields, id, |f| f.id)
    }

    /// The field of id `id`, if it is still there.
    pub fn field(&self, id: PermanentId) -> Option<&Field> {
        self.field_at(id).map(|i| &self.fields[i])
    }

    /// Where among the land's buildings the building of id `id` stands: what a reading of them
    /// all finds.
    pub fn building_at(&self, id: PermanentId) -> Option<usize> {
        at(&self.buildings, id, |b| b.id)
    }

    /// The building of id `id`, if it is still there.
    pub fn building(&self, id: PermanentId) -> Option<&Building> {
        self.building_at(id).map(|i| &self.buildings[i])
    }

    /// The plot of id `id`, if it is still there: what a reading of them all finds.
    pub fn plot(&self, id: PermanentId) -> Option<&Plot> {
        at(&self.plots, id, |p| p.id).map(|i| &self.plots[i])
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("not nought")
    }

    /// Where `asked` is found among `ids`, and how many were asked their id (debug checks read
    /// them all once more, which is not counted).
    fn found(ids: &[u64], asked: u64) -> (Option<usize>, usize) {
        let list: Vec<PermanentId> = ids.iter().map(|&n| id(n)).collect();
        let looks = Cell::new(0);
        let place = at(&list, id(asked), |x| {
            looks.set(looks.get() + 1);
            *x
        });
        let checked = if place.is_some() && cfg!(debug_assertions) {
            place.map_or(0, |i| i + 1)
        } else {
            0
        };
        (place, looks.get() - checked)
    }

    #[test]
    fn one_is_found_by_its_id_by_a_few_looks_however_many_there_are() {
        let few: Vec<u64> = (1..=100).map(|n| n * 3).collect();
        let many: Vec<u64> = (1..=10_000).map(|n| n * 3).collect();
        let (place, looks) = found(&few, 150);
        assert_eq!(place, Some(49));
        assert!(looks <= 10, "{looks} looks among 100");
        let (place, looks) = found(&many, 29_997);
        assert_eq!(place, Some(9_998));
        assert!(looks <= 17, "{looks} looks among 10,000");
    }

    #[test]
    fn one_gone_is_not_found_and_one_out_of_order_still_is() {
        assert_eq!(found(&[2, 4, 8], 6).0, None);
        assert_eq!(found(&[], 6).0, None);
        for (i, n) in [9, 2, 7, 1].into_iter().enumerate() {
            assert_eq!(found(&[9, 2, 7, 1], n).0, Some(i), "{n}");
        }
    }

    #[test]
    fn a_plot_is_found_by_its_id_and_one_given_up_is_not() {
        let mut land = crate::tests::create(&crate::tests::params(), 1, 0);
        for n in [2, 5, 9, 14, 20] {
            land.plots.push(Plot {
                id: id(n),
                household: id(1),
                rect: crate::RectCm {
                    x: n as i32 * 1_000,
                    y: 0,
                    w: 900,
                    h: 900,
                },
                use_: crate::PlotUse::Dwelling,
                since: civ_core::SimTime::ZERO,
                receipt: None,
                allotted: None,
            });
        }
        land.plots.retain(|p| p.id != id(9));
        for n in 1..=21 {
            let read = land.plots.iter().find(|p| p.id == id(n));
            assert_eq!(land.plot(id(n)), read, "plot {n}");
        }
        assert_eq!(land.plot(id(14)).map(|p| p.rect.x), Some(14_000));
        assert_eq!(land.plot(id(9)), None);
    }
}
