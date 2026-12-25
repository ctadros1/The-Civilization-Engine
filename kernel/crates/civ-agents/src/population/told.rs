//! What a trip found, told at the hearth (live-scale slice L06.1): each household of the settlement
//! remembers it, and only they are looked at.

use super::*;

impl Population {
    /// Records what a trip found at a place: `(resource, place, units, hours, day)`, and for a
    /// stock that only falls, `left`, what as many hours more there would have given as they left
    /// it, which replaces what was seen before (ADR-0043 §1). Households of a settlement share
    /// what they learn (they talk at the hearth), so every one of them remembers it; what has
    /// faded to almost nothing is dropped.
    pub(super) fn remember_patch(
        &mut self,
        household: PermanentId,
        (resource, patch, units, hours, day): (u16, u32, f64, f64, i64),
        left: Option<f64>,
        renewal_days: f64,
    ) {
        // Where the household before kept the place: those who hear the same things keep them in
        // the same order, so the next most often keeps it there too.
        let mut there = 0usize;
        for h in self.told_with(household) {
            let Some(hh) = self.households.get_mut(h) else {
                continue;
            };
            // What has faded is let go, once a day: a place seen since was seen that day, and
            // has not faded (M5a slice AL).
            if self.known_pruned.insert((hh.id, resource), day) != Some(day) {
                hh.known.retain(|k| {
                    k.resource != resource
                        || k.weight(day, renewal_days) >= 0.05 * f64::from(k.hours)
                });
            }
            match kept_at(&hh.known, (resource, patch), there) {
                Some(i) => {
                    there = i;
                    let k = &mut hh.known[i];
                    match left {
                        Some(l) => k.saw_left(units, l, hours, day),
                        None => k.observe(units, hours, day, renewal_days),
                    }
                }
                None => {
                    let mut k = KnownPatch {
                        resource,
                        patch,
                        rate: 0.0,
                        hours: 0.0,
                        seen_day: day,
                    };
                    match left {
                        Some(l) => k.saw_left(units, l, hours, day),
                        None => k.observe(units, hours, day, renewal_days),
                    }
                    there = hh.known.len();
                    hh.known.push(k);
                }
            }
        }
    }

    /// The households that hear what one of `household` found, itself among them: those of its
    /// settlement, in the order a reading of every household finds them, from the index of
    /// households by settlement (an exact cut, ADR-0028 §1: each trip read every household of the
    /// world); of none, itself alone. Checked against that reading under debug assertions.
    fn told_with(&self, household: PermanentId) -> Vec<Handle<Household>> {
        let hears = |x: &Household, settlement: Option<PermanentId>| {
            x.id == household || (settlement.is_some() && x.settlement == settlement)
        };
        let scan = |settlement| -> Vec<Handle<Household>> {
            counted::told(self.households.len());
            self.households
                .iter()
                .filter(|(_, x)| hears(x, settlement))
                .map(|(h, _)| h)
                .collect()
        };
        counted::telling();
        let settlement = self.household(household).and_then(|x| x.settlement);
        if self.settled_stale {
            return scan(settlement);
        }
        let told: Vec<Handle<Household>> = match settlement {
            Some(s) => self
                .settled
                .get(&s)
                .into_iter()
                .flatten()
                .copied()
                .collect(),
            None => self.hh_index.get(&household).copied().into_iter().collect(),
        };
        counted::told(told.len());
        #[cfg(debug_assertions)]
        {
            let counted = counted::so_far();
            assert_eq!(
                told,
                scan(settlement),
                "the households of settlement {settlement:?} are out of step"
            );
            counted::put_back(counted);
        }
        told
    }
}

/// Where in `known` a place of a resource is kept: `there` if it is that, or else what a reading
/// from the start finds. No place of a resource is kept twice, so the two are one.
fn kept_at(known: &[KnownPatch], (resource, patch): (u16, u32), there: usize) -> Option<usize> {
    let is = |k: &KnownPatch| k.resource == resource && k.patch == patch;
    if known.get(there).is_some_and(is) {
        debug_assert_eq!(known.iter().position(is), Some(there), "a place kept twice");
        return Some(there);
    }
    known.iter().position(is)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_found_where_it_is_kept_whatever_is_guessed() {
        let known: Vec<KnownPatch> = [(1, 7), (2, 7), (1, 9)]
            .map(|(resource, patch)| KnownPatch {
                resource,
                patch,
                rate: 0.0,
                hours: 0.0,
                seen_day: 0,
            })
            .to_vec();
        for there in 0..5 {
            assert_eq!(kept_at(&known, (2, 7), there), Some(1));
            assert_eq!(kept_at(&known, (1, 9), there), Some(2));
            assert_eq!(kept_at(&known, (3, 7), there), None);
        }
    }
}
