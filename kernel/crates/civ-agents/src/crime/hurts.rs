//! Until when each person is kept from work by blows, read from what the encounters say without
//! reading them all again each time. Readers ask of every person every day, and no encounter is
//! ever let go, so a scan would cost more with every year lived.
//!
//! The encounters stay the truth: this is an index of them, never saved. It holds how far into
//! the two lists it has read. Whoever records an encounter lets it read on
//! ([`Order::catch_up_hurts`]), and so does loading; until then what it has not read is looked
//! through where it is asked, so an encounter added by hand counts as any other.

use civ_core::hash::FastMap;
use civ_core::time::MINUTES_PER_DAY;
use civ_core::{PermanentId, SimTime};

use super::{Encounter, Harm, Order};
use crate::war::Clash;

/// What tells one encounter from another: its number, when it was, how many blows were struck and
/// the last of them.
type Mark = (u32, i64, usize, Option<Harm>);

fn encounter_mark(e: &Encounter) -> Mark {
    (e.id, e.day, e.harms.len(), e.harms.last().copied())
}

fn clash_mark(c: &Clash) -> Mark {
    let last = c.blows.last().map(|s| s.harm);
    (c.id, c.at, c.blows.len(), last)
}

/// How far into a list the index has read: how many, and the last of them.
#[derive(Clone, Copy, Default, PartialEq)]
struct Read {
    count: usize,
    last: Option<Mark>,
}

impl Read {
    /// The first `count` of `list`.
    fn of<T>(list: &[T], count: usize, mark: fn(&T) -> Mark) -> Read {
        let last = count.checked_sub(1).and_then(|i| list.get(i)).map(mark);
        Read { count, last }
    }

    /// Whether `list` still holds, where it was, the last that was read: it does not once the
    /// list has been cut short or another put in its place.
    fn stands<T>(&self, list: &[T], mark: fn(&T) -> Mark) -> bool {
        *self == Read::of(list, self.count, mark)
    }
}

/// The last day each person is kept from work, by the encounters read so far. Derived from them:
/// neither saved, compared nor shown.
#[derive(Clone, Default)]
pub struct HurtIndex {
    until: FastMap<PermanentId, i64>,
    encounters: Read,
    clashes: Read,
}

impl PartialEq for HurtIndex {
    /// Always equal: how far it has read says nothing of what happened.
    fn eq(&self, _: &HurtIndex) -> bool {
        true
    }
}

impl std::fmt::Debug for HurtIndex {
    /// Its name alone, so that a world prints the same however far it has read.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HurtIndex")
    }
}

impl HurtIndex {
    /// Bytes it holds ([`civ_core::heap`]).
    pub(crate) fn heap_bytes(&self) -> usize {
        civ_core::heap::map(&self.until)
    }

    /// Whether what it read is still what `order` holds.
    fn stands(&self, order: &Order) -> bool {
        self.encounters.stands(&order.encounters, encounter_mark)
            && self.clashes.stands(&order.clashes, clash_mark)
    }

    /// How many encounters with the watch, and with bands, it has read.
    fn read(&self) -> (usize, usize) {
        (self.encounters.count, self.clashes.count)
    }
}

impl Order {
    /// The day through which `person` is kept from work by blows they took, if any.
    pub fn hurt_until(&self, person: PermanentId) -> Option<i64> {
        let (until, _) = self.hurt_looked(person);
        debug_assert_eq!(
            until,
            self.hurt_scanned(person),
            "{person:?}: the hurts read are not those the encounters hold"
        );
        until
    }

    /// Reads the encounters recorded since it last read, or all of them if they are no longer the
    /// ones it read. Call it when one has been recorded, and when a world is loaded. Returns how
    /// many it read.
    pub fn catch_up_hurts(&mut self) -> usize {
        let mut hurts = std::mem::take(&mut self.hurts);
        if !hurts.stands(self) {
            hurts = HurtIndex::default();
        }
        let from = hurts.read();
        let read = self.each_hurt(from, |who, day| {
            let until = hurts.until.entry(who).or_insert(day);
            *until = day.max(*until);
        });
        hurts.encounters = Read::of(&self.encounters, self.encounters.len(), encounter_mark);
        hurts.clashes = Read::of(&self.clashes, self.clashes.len(), clash_mark);
        self.hurts = hurts;
        read
    }

    /// [`Order::hurt_until`], and how many encounters had to be looked through for it: those not
    /// read yet, or every one if they are no longer the ones read.
    fn hurt_looked(&self, person: PermanentId) -> (Option<i64>, usize) {
        let (mut until, from) = if self.hurts.stands(self) {
            (self.hurts.until.get(&person).copied(), self.hurts.read())
        } else {
            (None, (0, 0))
        };
        let looked = self.each_hurt(from, |who, day| {
            if who == person {
                until = until.max(Some(day));
            }
        });
        (until, looked)
    }

    /// Tells `tell` of each blow that hurt and did not kill, whom it hurt and the last day it
    /// keeps them from work, in the encounters after the first `from` of each list. Returns how
    /// many encounters it looked through.
    fn each_hurt(&self, from: (usize, usize), mut tell: impl FnMut(PermanentId, i64)) -> usize {
        let (watch, bands) = (&self.encounters[from.0..], &self.clashes[from.1..]);
        let mut blow = |day: i64, h: &Harm| {
            if !h.killed {
                tell(h.to, day + i64::from(h.days));
            }
        };
        for e in watch {
            for h in &e.harms {
                blow(e.day, h);
            }
        }
        for c in bands {
            let day = SimTime::from_minutes(c.at).day_index();
            for s in &c.blows {
                blow(day, &s.harm);
            }
        }
        watch.len() + bands.len()
    }

    /// [`Order::hurt_until`] by reading every encounter: what the index must agree with.
    fn hurt_scanned(&self, person: PermanentId) -> Option<i64> {
        let watch = self
            .encounters
            .iter()
            .flat_map(|e| e.harms.iter().map(move |h| (e.day, h)));
        let bands = self.clashes.iter().flat_map(|c| {
            c.blows
                .iter()
                .map(move |s| (c.at.div_euclid(MINUTES_PER_DAY), &s.harm))
        });
        watch
            .chain(bands)
            .filter(|(_, h)| h.to == person && !h.killed)
            .map(|(day, h)| day + i64::from(h.days))
            .max()
    }
}

#[cfg(test)]
mod tests {
    use civ_core::rng::Rng64;

    use super::*;
    use crate::war::{Ended, Struck};

    const PEOPLE: u64 = 12;

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("id")
    }

    fn harm(to: u64, days: u16, killed: bool) -> Harm {
        Harm {
            by: id(100),
            to: id(to),
            days,
            killed,
        }
    }

    /// The watch come to a household, and the blows struck there.
    fn met(n: u32, day: i64, harms: Vec<Harm>) -> Encounter {
        Encounter {
            id: n,
            day,
            officer: id(100),
            household: id(200),
            obligation: 0,
            owed_kcal: 0.0,
            met: Vec::new(),
            forced: true,
            taken_kcal: 0.0,
            harms,
        }
    }

    /// A band met at noon, and the blows struck.
    fn fought(n: u32, day: i64, harms: Vec<Harm>) -> Clash {
        Clash {
            id: n,
            at: day * MINUTES_PER_DAY + 720,
            place: (0.0, 0.0),
            band: n,
            fighters: Vec::new(),
            kits: Vec::new(),
            blows: harms
                .into_iter()
                .map(|harm| Struck { minute: 0, harm })
                .collect(),
            frontage: 1,
            minutes: 1,
            ended: Ended::Parted,
        }
    }

    /// Up to three blows among a dozen people, some of them deadly.
    fn drawn(rng: &mut Rng64) -> Vec<Harm> {
        (0..rng.below(4))
            .map(|_| {
                let to = 1 + rng.below(PEOPLE);
                let days = rng.below(30) as u16;
                harm(to, days, rng.chance(0.2))
            })
            .collect()
    }

    /// What the index says of everyone is what the encounters say. One person no blow ever
    /// touched is asked of too.
    fn agrees(o: &Order) {
        for n in 1..=PEOPLE + 1 {
            assert_eq!(o.hurt_looked(id(n)).0, o.hurt_scanned(id(n)), "person {n}");
        }
    }

    #[test]
    fn the_index_says_what_the_encounters_do_however_far_it_has_read() {
        let mut rng = Rng64::from_key(&[22, 1]);
        for _ in 0..20 {
            let mut o = Order::default();
            agrees(&o);
            for n in 1..=60 {
                // Days need not come in order: the latest day hurt is kept, not the last told.
                let day = rng.below(400) as i64;
                let harms = drawn(&mut rng);
                if rng.chance(0.5) {
                    o.encounters.push(met(n, day, harms));
                } else {
                    o.clashes.push(fought(n, day, harms));
                }
                agrees(&o);
                if rng.chance(0.4) {
                    o.catch_up_hurts();
                    agrees(&o);
                }
            }
        }
    }

    #[test]
    fn someone_hurt_twice_is_kept_until_the_later_day() {
        let mut o = Order::default();
        assert_eq!(o.hurt_until(id(1)), None);
        o.encounters.push(met(1, 10, vec![harm(1, 20, false)]));
        o.catch_up_hurts();
        assert_eq!(o.hurt_until(id(1)), Some(30));
        // A lighter blow later, read or not, does not send them back to work sooner.
        o.clashes.push(fought(1, 15, vec![harm(1, 3, false)]));
        assert_eq!(o.hurt_until(id(1)), Some(30));
        o.catch_up_hurts();
        assert_eq!(o.hurt_until(id(1)), Some(30));
        o.clashes.push(fought(2, 25, vec![harm(1, 9, false)]));
        assert_eq!(o.hurt_until(id(1)), Some(34));
        o.catch_up_hurts();
        assert_eq!(o.hurt_until(id(1)), Some(34));
        // A blow that kills keeps nobody from work.
        o.encounters.push(met(2, 90, vec![harm(1, 5, true)]));
        o.catch_up_hurts();
        assert_eq!(o.hurt_until(id(1)), Some(34));
    }

    #[test]
    fn only_encounters_not_read_yet_are_looked_through() {
        let mut o = Order::default();
        for n in 1..=1_000_u32 {
            let harms = vec![harm(1 + u64::from(n) % PEOPLE, 5, false)];
            o.encounters.push(met(n, i64::from(n), harms.clone()));
            o.clashes.push(fought(n, i64::from(n), harms));
        }
        // Before any is read, all are looked through; once read, none.
        assert_eq!(o.hurt_looked(id(1)).1, 2_000);
        assert_eq!(o.catch_up_hurts(), 2_000);
        assert_eq!(o.hurt_looked(id(1)).1, 0);
        assert_eq!(o.catch_up_hurts(), 0);
        // One more is one more to look at, and to read.
        o.clashes
            .push(fought(1_001, 1_001, vec![harm(1, 7, false)]));
        assert_eq!(o.hurt_looked(id(1)), (Some(1_008), 1));
        assert_eq!(o.catch_up_hurts(), 1);
        assert_eq!(o.hurt_looked(id(1)), (Some(1_008), 0));
    }

    #[test]
    fn lists_cut_short_or_replaced_are_read_afresh() {
        let mut o = Order::default();
        for n in 1..=5_u32 {
            let to = u64::from(n);
            o.encounters.push(met(n, 100, vec![harm(to, 10, false)]));
            o.clashes
                .push(fought(n, 200, vec![harm(5 + to, 10, false)]));
        }
        o.catch_up_hurts();
        let read = o.clone();
        assert_eq!(read.hurt_looked(id(1)), (Some(110), 0), "a copy has read");

        // Cut short.
        o.encounters.truncate(2);
        agrees(&o);
        assert_eq!(o.hurt_until(id(5)), None);
        assert_eq!(o.catch_up_hurts(), 7, "all that is left is read again");
        agrees(&o);

        // Another list in its place, as long and longer, numbered as the first was.
        for len in [5_u32, 9] {
            let mut o = read.clone();
            o.clashes = (1..=len)
                .map(|n| fought(n, 300, vec![harm(1, 4, false)]))
                .collect();
            agrees(&o);
            assert_eq!(o.hurt_until(id(1)), Some(304));
            assert_eq!(o.hurt_until(id(6)), None);
            o.catch_up_hurts();
            agrees(&o);
            assert_eq!(o.hurt_looked(id(1)), (Some(304), 0));
        }

        // The whole of it replaced, as loading a save does: what was read goes with it.
        o = Order {
            encounters: vec![met(1, 7, vec![harm(3, 2, false)])],
            ..Order::default()
        };
        assert_eq!(o.hurt_until(id(3)), Some(9));
        assert_eq!(o.hurt_until(id(1)), None);
        o.catch_up_hurts();
        agrees(&o);

        // How far it has read is no part of what happened.
        let unread = Order {
            hurts: HurtIndex::default(),
            ..o.clone()
        };
        assert_eq!(unread, o);
        assert_eq!(format!("{unread:?}"), format!("{o:?}"));
    }
}
