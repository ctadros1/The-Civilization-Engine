//! The household-resolved day spread over the clock (live-scale slice L06.4, ADR-0032 as amended
//! 2026-12-30). Lived all at its midnight, a large world's day stops the clock for as long as it
//! takes to live. Spread, its places are queued at that midnight and their households live it one
//! after another, in the order they would have lived it then, each at a minute of its own between
//! 00:01 and [`LAST_DUE_MIN`]. Each lives the whole of the day at once, as at midnight: the clock
//! says only when that is worked out, and all that is lived is dated from the midnight.
//!
//! Whether days are spread is a run setting, off unless set and never saved. The day queued is
//! the world's own, and a save keeps it: a world loaded in the middle of one goes on with it, its
//! places parked until the next midnight.

use std::collections::VecDeque;

use super::firm::HeldSession;
use super::resolution::{DayLived, PlaceDay};
use super::*;

/// The minute of the day by which the last household has lived it, 22:00: the hours after are left
/// for a clock that has fallen behind, before the midnight whose work reads the day.
pub const LAST_DUE_MIN: i64 = 22 * 60;

/// A place's households still to live the day, in the order they are to, each with the minute of
/// the day it is due.
#[derive(Debug)]
struct PlaceLeft {
    settlement: PermanentId,
    households: VecDeque<(PermanentId, u16)>,
}

/// A day lived by household as it stands between two of its households. It is kept until the next
/// midnight, after its last household too: until then its places are parked, and a save says so.
#[derive(Debug)]
pub(crate) struct DayQueue {
    /// The midnight that begins the day, which all that is lived in it is dated from.
    midnight: SimTime,
    /// The approximations made as it began: a change of mode held for that midnight comes after
    /// the day has begun, and is the next day's.
    approx: Approximations,
    /// The settlements household-resolved for it, and those of them held Detailed.
    resolved: BTreeSet<PermanentId>,
    held: BTreeSet<PermanentId>,
    /// The places left, in id order. Only the first may be half lived.
    places: VecDeque<PlaceLeft>,
    /// What the first place's households that have lived the day leave for its close, with
    /// [`Population::crew_held`] and [`Population::alongside`].
    half: PlaceDay,
    /// Whether it came with a loaded world whose resolutions nobody has set since.
    loaded: bool,
}

impl DayQueue {
    fn begun(ctx: &Ctx, resolved: &BTreeSet<PermanentId>, held: &BTreeSet<PermanentId>) -> Self {
        DayQueue {
            midnight: ctx.now,
            approx: ctx.approx,
            resolved: resolved.clone(),
            held: held.clone(),
            places: VecDeque::new(),
            half: PlaceDay::default(),
            loaded: false,
        }
    }

    /// Minutes of its day gone at `at`.
    fn minutes_gone(&self, at: SimTime) -> i64 {
        at.minutes() - self.midnight.minutes()
    }

    /// Whether a household is due by minute `into` of the day. They are due in their order, so
    /// the first left tells.
    fn due(&self, into: i64) -> bool {
        self.places
            .front()
            .and_then(|p| p.households.front())
            .is_some_and(|&(_, due)| i64::from(due) <= into)
    }
}

/// A day under way as a save keeps it ([`Population::saved_day`]): what the queue holds and what
/// the place half lived has left for its close, with people and settlements by their ids.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedDay {
    /// The midnight that begins the day.
    pub midnight: SimTime,
    /// The approximations made as it began.
    pub approx: Approximations,
    /// The settlements household-resolved for it.
    pub resolved: BTreeSet<PermanentId>,
    /// Those of them held Detailed.
    pub held: BTreeSet<PermanentId>,
    /// The places left, in id order, each with its households still to live the day and the minute
    /// of the day each is due.
    pub places: Vec<(PermanentId, Vec<(PermanentId, u16)>)>,
    /// Who kept company at the first place's hearth: the minutes, and for how many sessions.
    pub company: Vec<(PermanentId, u32, u32)>,
    /// Its members' minutes from waking to the next midnight away from company and at the hearth,
    /// and that span.
    pub relating: Vec<(PermanentId, f64, f64, f64)>,
    /// The sessions at its works' machines that want a crew.
    pub crews: Vec<SavedCrew>,
    /// The hours given each technique at each household, by one learning it or, where nobody is
    /// named, by those knowing it together.
    pub alongside: Vec<(PermanentId, u16, Option<PermanentId>, f64)>,
    /// Its journeys to other places (slice B12), if the day has them.
    pub journeys: Option<SavedJourneys>,
}

/// A session at a works' machine that wants a crew, as a save keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SavedCrew {
    /// The works.
    pub works: PermanentId,
    /// Who came.
    pub who: PermanentId,
    /// The activity worked, by its place in the content.
    pub activity: u16,
    /// How many minutes.
    pub minutes: u32,
}

/// The minute of the day a household is due whose day comes after that of `before` of the `all`
/// members queued: the work is spread by how many live it, from 00:01 on.
fn due_minute(before: usize, all: usize) -> u16 {
    let share = before as i64 * LAST_DUE_MIN / (all as i64).max(1);
    (1 + share).min(LAST_DUE_MIN) as u16
}

impl Population {
    /// Whether household-resolved days are spread over the clock from the next midnight.
    pub fn days_spread(&self) -> bool {
        self.days_spread
    }

    /// Has the household-resolved days that begin from now on spread over the clock, or lived all
    /// at their midnight. A day begun is finished as it was begun. Whoever turns it on calls
    /// [`Self::live_due_households`] every minute.
    pub fn set_days_spread(&mut self, on: bool) {
        self.days_spread = on;
    }

    /// Whether a day spread over the clock is under way: begun at the last midnight, whether or
    /// not all of its households have lived it.
    pub fn day_under_way(&self) -> bool {
        self.day_queue.is_some()
    }

    /// Whether the day under way came with a loaded world and nobody has set a resolution since:
    /// its places are Detailed from the next midnight, as every loaded world is until it is set.
    pub fn day_only_loaded(&self) -> bool {
        self.day_queue.as_ref().is_some_and(|q| q.loaded)
    }

    /// The households still to live the day under way, in their order, each with the minute of the
    /// day it is due.
    pub fn households_left(&self) -> impl Iterator<Item = (PermanentId, u16)> + '_ {
        self.day_queue
            .iter()
            .flat_map(|q| &q.places)
            .flat_map(|p| p.households.iter().copied())
    }

    /// The day under way, for a save. A session at a machine of someone who has died since is left
    /// out: it is let go at the place's close.
    pub fn saved_day(&self, catalog: &Catalog) -> Option<SavedDay> {
        let q = self.day_queue.as_ref()?;
        let learning = self.alongside.groups().into_iter().flat_map(|(h, t, l)| {
            l.into_iter()
                .map(move |(who, hours)| (h, t as u16, Some(who), hours))
        });
        let knowing = self
            .alongside
            .held
            .iter()
            .map(|(&(h, t), &hours)| (h, t as u16, None, hours));
        Some(SavedDay {
            midnight: q.midnight,
            approx: q.approx,
            resolved: q.resolved.clone(),
            held: q.held.clone(),
            places: q
                .places
                .iter()
                .map(|p| (p.settlement, p.households.iter().copied().collect()))
                .collect(),
            company: q.half.company.clone(),
            relating: q.half.relating.clone(),
            crews: self
                .crew_held
                .iter()
                .filter_map(|s| {
                    Some(SavedCrew {
                        works: s.works,
                        who: self.people.get(s.who)?.id,
                        activity: catalog.index_of(&s.def.id)? as u16,
                        minutes: s.minutes,
                    })
                })
                .collect(),
            alongside: learning.chain(knowing).collect(),
            journeys: self.journeys.saved(),
        })
    }

    /// Takes up the day a save kept, into a population just loaded: its places are household-
    /// resolved, their people parked as they were saved, until the next midnight.
    pub fn restore_day(&mut self, day: SavedDay, catalog: &Catalog) {
        self.resolved.clone_from(&day.resolved);
        self.held.clone_from(&day.held);
        self.crew_held = day
            .crews
            .iter()
            .filter_map(|c| {
                Some(HeldSession {
                    works: c.works,
                    def: catalog.activities.get(usize::from(c.activity))?.clone(),
                    who: *self.index.get(&c.who)?,
                    minutes: c.minutes,
                })
            })
            .collect();
        for (household, technique, learner, hours) in day.alongside {
            let t = usize::from(technique);
            match learner {
                Some(who) => self.alongside.attend(household, t, who, hours),
                None => self.alongside.give(household, t, hours),
            }
        }
        self.restore_journeys(day.journeys);
        self.day_queue = Some(Box::new(DayQueue {
            midnight: day.midnight,
            approx: day.approx,
            resolved: day.resolved,
            held: day.held,
            places: day
                .places
                .into_iter()
                .map(|(settlement, households)| PlaceLeft {
                    settlement,
                    households: households.into(),
                })
                .collect(),
            half: PlaceDay {
                company: day.company,
                relating: day.relating,
            },
            loaded: true,
        }));
    }

    /// The resolutions were set by hand, which a day come with a loaded world waits for.
    pub(super) fn resolutions_set(&mut self) {
        if let Some(q) = &mut self.day_queue {
            q.loaded = false;
        }
    }

    /// The day under way takes the resolutions now in force, which may have been changed at its
    /// midnight after it had begun; places parked then, with days spread, have one to be parked
    /// in, though they live nothing in it.
    pub(super) fn keep_resolutions_in_day(&mut self, ctx: &Ctx) {
        match &mut self.day_queue {
            Some(q) => {
                q.resolved.clone_from(&self.resolved);
                q.held.clone_from(&self.held);
            }
            None if self.days_spread && !self.resolved.is_empty() => {
                let day = DayQueue::begun(ctx, &self.resolved, &self.held);
                self.day_queue = Some(Box::new(day));
            }
            None => {}
        }
    }

    /// Queues the day beginning now for `places`, household-resolved and not held, in id order.
    pub(super) fn queue_day(&mut self, ctx: &Ctx, places: &[PermanentId]) {
        let homes: Vec<(PermanentId, Vec<(PermanentId, usize)>)> = places
            .iter()
            .map(|&s| {
                let homes = self.households_in(s);
                (s, homes.map(|x| (x.id, x.members.len())).collect())
            })
            .collect();
        let all: usize = homes.iter().flat_map(|(_, h)| h).map(|&(_, n)| n).sum();
        let mut before = 0;
        let mut day = DayQueue::begun(ctx, &self.resolved, &self.held);
        for (settlement, homes) in homes {
            let mut households = VecDeque::with_capacity(homes.len());
            for (id, members) in homes {
                households.push_back((id, due_minute(before, all)));
                before += members;
            }
            if !households.is_empty() {
                day.places.push_back(PlaceLeft {
                    settlement,
                    households,
                });
            }
        }
        self.day_queue = Some(Box::new(day));
    }

    /// Whether a household is due to live its day by `at`, or, once all have, the far end of a
    /// journey one of them drew.
    pub fn households_due(&self, at: SimTime) -> bool {
        self.day_queue.as_ref().is_some_and(|q| {
            let into = q.minutes_gone(at);
            q.due(into) || (q.places.is_empty() && self.journeys.due(into))
        })
    }

    /// The households due by now live their day, each place closed behind its last
    /// ([`Self::live_household_days`]); after the last place, the journeys due by now are lived at
    /// their far ends ([`Self::live_journeys`]). The clock of `ctx` stands at the day's midnight while they
    /// do, so what they schedule may lie before now.
    pub fn live_due_households(&mut self, ctx: &mut Ctx) {
        if !self.households_due(ctx.now) {
            return;
        }
        let Some(mut queue) = self.day_queue.take() else {
            return;
        };
        let (at, approx) = (ctx.now, ctx.approx);
        let into = queue.minutes_gone(at);
        (ctx.now, ctx.approx) = (queue.midnight, queue.approx);
        self.living_at = Some(at);
        let day = DayLived::begun(ctx);
        // What was built since the last household lived is found.
        self.index_buildings(ctx.land);
        let DayQueue { places, half, .. } = &mut *queue;
        while let Some(place) = places.front_mut() {
            while let Some(&(id, due)) = place.households.front()
                && i64::from(due) <= into
            {
                place.households.pop_front();
                self.live_household(ctx, &day, id, half);
            }
            if !place.households.is_empty() {
                break;
            }
            places.pop_front();
            // Whoever has died since they lived their day is met by nobody and works no machine.
            half.company.retain(|c| self.index.contains_key(&c.0));
            self.crew_held.retain(|s| self.people.get(s.who).is_some());
            self.close_place(ctx, std::mem::take(half));
        }
        // Everyone's day is lived and paid for before anything of one place reaches another.
        if places.is_empty() {
            self.live_journeys(ctx, Some(into));
        }
        self.living_at = None;
        (ctx.now, ctx.approx) = (at, approx);
        self.day_queue = Some(queue);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever's day comes first is due a minute after midnight, nobody is due after 22:00, and
    /// nobody before one whose day comes earlier.
    #[test]
    fn a_day_is_spread_from_a_minute_past_midnight_to_ten_at_night() {
        for all in [1, 7, 150, 1_320, 100_000] {
            let due: Vec<u16> = (0..=all).map(|before| due_minute(before, all)).collect();
            assert_eq!(due[0], 1);
            assert!(due.windows(2).all(|w| w[0] <= w[1]), "{all} members");
            assert!(due.iter().all(|&m| i64::from(m) <= LAST_DUE_MIN));
        }
        // Half the members lived, half the time is gone.
        assert_eq!(due_minute(500, 1_000), 661);
        // Nobody at all, in households all empty.
        assert_eq!(due_minute(0, 0), 1);
    }
}
