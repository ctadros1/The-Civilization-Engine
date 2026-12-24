//! The event-and-cadence scheduler.
//!
//! Agents are **event-scheduled** (plan §4.4): a tick only touches work due in that minute, and
//! most agents cost nothing in most ticks. Periodic systems (hourly dispatch, daily economy,
//! yearly demography) subscribe to **cadence** boundaries instead of polling the clock.
//!
//! Ordering at one instant, as documented in research 01-02 §1.3 and §4.2:
//!
//! 1. Cadence boundaries, finest first (minute, hour, day, week, month, season, year). A boundary
//!    at time `t` means "the period ending at `t` is complete", so a coarser summary sees the
//!    results of the finer periods that close with it.
//! 2. Events, by phase, then by a random tie-break drawn when the event was scheduled, then by
//!    scheduling order. The random tie-break exists so that equal claims are not won by whoever
//!    was scheduled first or has the lowest id; scheduling order only breaks exact ties of the
//!    64-bit draw.
//!
//! Handlers schedule follow-ups through [`Followups`]. A follow-up may land at the current
//! instant; a run of more than the configured number of events at one instant is reported as a
//! zero-time loop rather than spinning forever.
//!
//! An advance may be asked to stop part way ([`Scheduler::advance_to_or_stop`],
//! [`Scheduler::advance_before_events_or_stop`]): it does at least one piece of work, a cadence
//! boundary or an event, and asks after each. Going on later delivers what one uncut advance would
//! have, in the same order. The clock then stands in one of these places:
//!
//! - **between two cadences of one instant** ([`Scheduler::cadences_left_now`]): the clock reads
//!   that instant already, and coarser boundaries are still due at it. To come to rest, deliver
//!   them where the clock stands ([`Scheduler::settle_cadences`]); no time need pass. Living on to
//!   a later instant instead would live time nobody asked for.
//! - **among the events of one instant** ([`Scheduler::events_begun_now`]): some have been
//!   delivered, perhaps all of them. An instant begun is not undone; to come to rest, advance to a
//!   later one.
//! - **at rest**, neither of the two: after an instant's boundaries and before its events, where
//!   [`Scheduler::advance_before_events`] leaves it.
//!
//! What a caller may do in each place (answer, save, change the world) is the caller's to decide.
//! A scheduler is to be saved only at rest: subscriptions are not saved, and one made after
//! restoring starts strictly after the clock, so boundaries still due at it would be lost.
//!
//! The scheduler does not know about entities. Stale events (an actor that died, an activity that
//! was abandoned) are recognised by the handler from the generation and activity version the
//! event carries (research 01-02 §1.3).

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::fmt;

use crate::rng::Rng64;
use crate::time::{
    DAYS_PER_WEEK, MINUTES_PER_DAY, MINUTES_PER_HOUR, MINUTES_PER_YEAR, MONTH_STARTS, SimTime,
};

/// A periodic boundary a system can subscribe to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cadence {
    /// Every minute.
    Minute,
    /// On the hour.
    Hour,
    /// At midnight.
    Day,
    /// Every seventh midnight, counted from the calendar origin.
    Week,
    /// At the first midnight of each month.
    Month,
    /// At the first midnight of months 3, 6, 9 and 12.
    Season,
    /// At the first midnight of each year.
    Year,
}

impl Cadence {
    /// Every cadence, finest first: the order boundaries at one instant are delivered in.
    pub const ALL: [Cadence; 7] = [
        Cadence::Minute,
        Cadence::Hour,
        Cadence::Day,
        Cadence::Week,
        Cadence::Month,
        Cadence::Season,
        Cadence::Year,
    ];

    /// The first boundary strictly after `t`.
    pub fn next_boundary(self, t: SimTime) -> SimTime {
        let m = t.minutes();
        let next_multiple = |period: i64| (m.div_euclid(period) + 1) * period;
        let minutes = match self {
            Cadence::Minute => m + 1,
            Cadence::Hour => next_multiple(MINUTES_PER_HOUR),
            Cadence::Day => next_multiple(MINUTES_PER_DAY),
            Cadence::Week => next_multiple(MINUTES_PER_DAY * DAYS_PER_WEEK),
            Cadence::Year => next_multiple(MINUTES_PER_YEAR),
            Cadence::Month => next_month_start(m, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            Cadence::Season => next_month_start(m, &[2, 5, 8, 11]),
        };
        SimTime::from_minutes(minutes)
    }

    /// Whether `t` is a boundary of this cadence.
    pub fn is_boundary(self, t: SimTime) -> bool {
        self.next_boundary(t.plus_minutes(-1)) == t
    }
}

/// The first start of one of `months` (0-based) strictly after minute `m`.
fn next_month_start(m: i64, months: &[usize]) -> i64 {
    let year_start = m.div_euclid(MINUTES_PER_YEAR) * MINUTES_PER_YEAR;
    for &month in months {
        let start = year_start + MONTH_STARTS[month] * MINUTES_PER_DAY;
        if start > m {
            return start;
        }
    }
    year_start + MINUTES_PER_YEAR + MONTH_STARTS[months[0]] * MINUTES_PER_DAY
}

/// Something due at the current instant.
#[derive(Debug, PartialEq, Eq)]
pub enum Due<E> {
    /// A cadence boundary was reached.
    Cadence {
        /// Which cadence.
        cadence: Cadence,
        /// The boundary time.
        at: SimTime,
    },
    /// A scheduled event came due.
    Event {
        /// When it was due.
        at: SimTime,
        /// Its phase.
        phase: u8,
        /// The event.
        event: E,
    },
}

/// Why the scheduler refused or stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    /// An event was scheduled before the current time.
    InThePast {
        /// Requested time.
        at: SimTime,
        /// Current time.
        now: SimTime,
    },
    /// Too many events ran at one instant: almost certainly handlers rescheduling each other at
    /// the same time forever.
    ZeroTimeLoop {
        /// The instant.
        at: SimTime,
        /// The limit that was hit.
        limit: usize,
    },
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScheduleError::InThePast { at, now } => write!(
                f,
                "event scheduled at minute {} but the clock is at minute {}",
                at.minutes(),
                now.minutes()
            ),
            ScheduleError::ZeroTimeLoop { at, limit } => write!(
                f,
                "more than {limit} events at minute {}: handlers are rescheduling at the same instant",
                at.minutes()
            ),
        }
    }
}

impl std::error::Error for ScheduleError {}

/// What one advance did, and whether it stopped part way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdvanceStats {
    /// Events delivered.
    pub events: u64,
    /// Cadence boundaries delivered.
    pub cadences: u64,
    /// Whether the stop check ended the advance with work still due by its target: the clock then
    /// stands at the last piece of work done, not at the target. Never set by an advance without
    /// a stop check.
    pub stopped: bool,
}

/// A pending event as stored, for saving and restoring the queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingEvent<E> {
    /// When it is due.
    pub at: SimTime,
    /// Its phase.
    pub phase: u8,
    /// The random tie-break drawn when it was scheduled.
    pub tiebreak: u64,
    /// Scheduling order.
    pub seq: u64,
    /// The event.
    pub event: E,
}

struct Entry<E>(PendingEvent<E>);

impl<E> Entry<E> {
    fn key(&self) -> (SimTime, u8, u64, u64) {
        (self.0.at, self.0.phase, self.0.tiebreak, self.0.seq)
    }
}

impl<E> PartialEq for Entry<E> {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl<E> Eq for Entry<E> {}

impl<E> PartialOrd for Entry<E> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<E> Ord for Entry<E> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

/// Follow-up events scheduled by a handler while it runs.
#[derive(Debug)]
pub struct Followups<E> {
    now: SimTime,
    items: Vec<(SimTime, u8, E)>,
}

impl<E> Followups<E> {
    /// The instant being processed.
    pub fn now(&self) -> SimTime {
        self.now
    }

    /// Schedules an event at `at` (not before the current instant) in `phase`.
    pub fn schedule(&mut self, at: SimTime, phase: u8, event: E) -> Result<(), ScheduleError> {
        if at < self.now {
            return Err(ScheduleError::InThePast { at, now: self.now });
        }
        self.items.push((at, phase, event));
        Ok(())
    }
}

/// Delivers cadence boundaries and scheduled events in time order.
pub struct Scheduler<E> {
    now: SimTime,
    queue: BinaryHeap<Reverse<Entry<E>>>,
    seq: u64,
    tiebreak: Rng64,
    cadences: Vec<(Cadence, SimTime)>,
    max_events_per_instant: usize,
    /// Events delivered so far at an instant not yet over, for the zero-time-loop limit: kept
    /// between calls, so that a loop is found however often the advance stops. 0 once no event is
    /// left at the instant. Not saved.
    events_this_instant: usize,
    /// When the last event was delivered. Not saved.
    last_event_at: Option<SimTime>,
}

impl<E> fmt::Debug for Scheduler<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scheduler")
            .field("now", &self.now)
            .field("pending", &self.queue.len())
            .field("cadences", &self.cadences)
            .finish_non_exhaustive()
    }
}

impl<E> Scheduler<E> {
    /// A scheduler whose clock reads `now`. `tiebreak_seed` seeds the tie-break stream.
    pub fn new(now: SimTime, tiebreak_seed: u64) -> Self {
        Scheduler {
            now,
            queue: BinaryHeap::new(),
            seq: 0,
            tiebreak: Rng64::seed_from_u64(tiebreak_seed),
            cadences: Vec::new(),
            max_events_per_instant: 1_000_000,
            events_this_instant: 0,
            last_event_at: None,
        }
    }

    /// The current time.
    pub fn now(&self) -> SimTime {
        self.now
    }

    /// Starts the tie-break stream again from `seed`: events scheduled from now on order among
    /// those of their instant by the new stream. For tests that need several lives of one world
    /// (ADR-0011 §5, Gate B); a world never does it.
    pub fn redraw_tiebreak(&mut self, seed: u64) {
        self.tiebreak = Rng64::seed_from_u64(seed);
    }

    /// Number of pending events.
    pub fn pending(&self) -> usize {
        self.queue.len()
    }

    /// Changes the zero-time-loop limit.
    pub fn set_max_events_per_instant(&mut self, limit: usize) {
        self.max_events_per_instant = limit.max(1);
    }

    /// Starts delivering boundaries of `cadence`. Subscribing twice has no extra effect.
    pub fn subscribe(&mut self, cadence: Cadence) {
        if !self.cadences.iter().any(|(c, _)| *c == cadence) {
            self.cadences
                .push((cadence, cadence.next_boundary(self.now)));
            self.cadences.sort_by_key(|(c, _)| *c);
        }
    }

    /// Schedules `event` at `at` in `phase`. Refuses times before the current time.
    pub fn schedule(&mut self, at: SimTime, phase: u8, event: E) -> Result<(), ScheduleError> {
        if at < self.now {
            return Err(ScheduleError::InThePast { at, now: self.now });
        }
        let pending = PendingEvent {
            at,
            phase,
            tiebreak: self.tiebreak.next_u64(),
            seq: self.seq,
            event,
        };
        self.seq += 1;
        self.queue.push(Reverse(Entry(pending)));
        Ok(())
    }

    /// The time of the next boundary or event, if any.
    pub fn next_due(&self) -> Option<SimTime> {
        let event = self.queue.peek().map(|Reverse(e)| e.0.at);
        let cadence = self.cadences.iter().map(|(_, at)| *at).min();
        match (event, cadence) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Delivers everything due up to and including `target`, in order, then sets the clock to
    /// `target` (if it is later than the current time).
    pub fn advance_to<F>(
        &mut self,
        target: SimTime,
        handle: F,
    ) -> Result<AdvanceStats, ScheduleError>
    where
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        self.advance(target, true, || false, handle)
    }

    /// Delivers everything due before `target` and the cadence boundaries at `target`, in order,
    /// then sets the clock to `target`. The events due at `target` stay queued, delivered first by
    /// the next advance, in the order they would have been: cut so, an advance gives the same as
    /// one uncut, and a clock stopped at a boundary stands after its cadences and before its
    /// events.
    pub fn advance_before_events<F>(
        &mut self,
        target: SimTime,
        handle: F,
    ) -> Result<AdvanceStats, ScheduleError>
    where
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        self.advance(target, false, || false, handle)
    }

    /// As [`Scheduler::advance_to`], asking `stop` after each cadence boundary and each event, so
    /// at least one is delivered a call if any is due. If it says to stop and work is still due by
    /// `target`, the advance ends there with [`AdvanceStats::stopped`] set and the clock at the
    /// work just done; if nothing is left it has not stopped, and the clock reads `target`. The
    /// next advance goes on from there: cut anywhere, the whole is as one uncut advance.
    pub fn advance_to_or_stop<S, F>(
        &mut self,
        target: SimTime,
        stop: S,
        handle: F,
    ) -> Result<AdvanceStats, ScheduleError>
    where
        S: FnMut() -> bool,
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        self.advance(target, true, stop, handle)
    }

    /// As [`Scheduler::advance_before_events`], asking `stop` as
    /// [`Scheduler::advance_to_or_stop`] does. With `target` the current time it delivers only
    /// cadence boundaries still due there; events of an instant already begun stay queued, and
    /// only a later target delivers them.
    pub fn advance_before_events_or_stop<S, F>(
        &mut self,
        target: SimTime,
        stop: S,
        handle: F,
    ) -> Result<AdvanceStats, ScheduleError>
    where
        S: FnMut() -> bool,
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        self.advance(target, false, stop, handle)
    }

    /// Whether cadence boundaries are still due at the current time: the last advance stopped
    /// between two cadences of one instant. [`Scheduler::settle_cadences`] delivers them.
    pub fn cadences_left_now(&self) -> bool {
        self.cadences.iter().any(|(_, due)| *due == self.now)
    }

    /// Whether an event of the current instant has been delivered, whether or not more are queued
    /// there: only a later instant is a rest before events again.
    pub fn events_begun_now(&self) -> bool {
        self.last_event_at == Some(self.now)
    }

    /// Delivers the cadence boundaries still due at the current time, finest first, and stops
    /// before the events of that instant; the clock does not move. After a stop between two
    /// cadences this leaves the scheduler at rest where it stands. Does nothing otherwise.
    pub fn settle_cadences<F>(&mut self, handle: F) -> Result<AdvanceStats, ScheduleError>
    where
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        self.advance(self.now, false, || false, handle)
    }

    /// Whether anything is due that an advance to `target` would still deliver.
    fn work_left(&self, target: SimTime, events_at_target: bool) -> bool {
        self.cadences.iter().any(|(_, due)| *due <= target)
            || self
                .queue
                .peek()
                .is_some_and(|Reverse(e)| e.0.at < target || (events_at_target && e.0.at == target))
    }

    fn advance<S, F>(
        &mut self,
        target: SimTime,
        events_at_target: bool,
        mut stop: S,
        mut handle: F,
    ) -> Result<AdvanceStats, ScheduleError>
    where
        S: FnMut() -> bool,
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        let mut stats = AdvanceStats::default();
        while let Some(at) = self.next_due() {
            if at > target {
                break;
            }
            self.now = at;
            let mut followups = Followups {
                now: at,
                items: Vec::new(),
            };

            for i in 0..self.cadences.len() {
                let (cadence, due) = self.cadences[i];
                if due == at {
                    handle(Due::Cadence { cadence, at }, &mut followups);
                    self.cadences[i].1 = cadence.next_boundary(at);
                    stats.cadences += 1;
                    self.enqueue(&mut followups);
                    if stop() && self.work_left(target, events_at_target) {
                        stats.stopped = true;
                        return Ok(stats);
                    }
                }
            }
            if at == target && !events_at_target {
                break;
            }

            while self.queue.peek().is_some_and(|Reverse(e)| e.0.at == at) {
                let Some(Reverse(Entry(pending))) = self.queue.pop() else {
                    break;
                };
                self.events_this_instant += 1;
                if self.events_this_instant > self.max_events_per_instant {
                    // Reported once: the next advance counts afresh, so a world whose clock was
                    // stopped by this can still be brought to rest and saved.
                    self.events_this_instant = 0;
                    return Err(ScheduleError::ZeroTimeLoop {
                        at,
                        limit: self.max_events_per_instant,
                    });
                }
                self.last_event_at = Some(at);
                handle(
                    Due::Event {
                        at,
                        phase: pending.phase,
                        event: pending.event,
                    },
                    &mut followups,
                );
                stats.events += 1;
                self.enqueue(&mut followups);
                if self.queue.peek().is_none_or(|Reverse(e)| e.0.at != at) {
                    self.events_this_instant = 0;
                }
                if stop() && self.work_left(target, events_at_target) {
                    stats.stopped = true;
                    return Ok(stats);
                }
            }
        }
        if target > self.now {
            self.now = target;
        }
        Ok(stats)
    }

    fn enqueue(&mut self, followups: &mut Followups<E>) {
        for (at, phase, event) in followups.items.drain(..) {
            // Followups::schedule already refused times in the past.
            let _ = self.schedule(at, phase, event);
        }
    }

    /// The pending events in delivery order, for saving.
    pub fn pending_events(&self) -> Vec<&PendingEvent<E>> {
        let mut events: Vec<&PendingEvent<E>> = self.queue.iter().map(|Reverse(e)| &e.0).collect();
        events.sort_by_key(|e| (e.at, e.phase, e.tiebreak, e.seq));
        events
    }

    /// Everything needed to restore this scheduler, apart from the events and subscriptions:
    /// the clock, the scheduling counter and the tie-break stream state.
    pub fn state(&self) -> (SimTime, u64, [u64; 4]) {
        (self.now, self.seq, self.tiebreak.state())
    }

    /// Rebuilds a scheduler from saved state. Subscriptions are code, not state: subscribe again
    /// after restoring.
    pub fn restore(
        now: SimTime,
        seq: u64,
        tiebreak_state: [u64; 4],
        events: Vec<PendingEvent<E>>,
    ) -> Option<Self> {
        let tiebreak = Rng64::from_state(tiebreak_state)?;
        let max_seq = events.iter().map(|e| e.seq + 1).max().unwrap_or(0);
        if events.iter().any(|e| e.at < now) {
            return None;
        }
        Some(Scheduler {
            now,
            queue: events.into_iter().map(|e| Reverse(Entry(e))).collect(),
            seq: seq.max(max_seq),
            tiebreak,
            cadences: Vec::new(),
            max_events_per_instant: 1_000_000,
            events_this_instant: 0,
            last_event_at: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{DAYS_PER_YEAR, MINUTES_PER_YEAR};

    fn collect(s: &mut Scheduler<u32>, target: SimTime) -> Vec<(i64, String)> {
        let mut seen = Vec::new();
        s.advance_to(target, |due, _| match due {
            Due::Cadence { cadence, at } => seen.push((at.minutes(), format!("{cadence:?}"))),
            Due::Event { at, phase, event } => {
                seen.push((at.minutes(), format!("e{event}p{phase}")));
            }
        })
        .expect("no loop");
        seen
    }

    #[test]
    fn events_come_in_time_then_phase_order() {
        let mut s = Scheduler::new(SimTime::ZERO, 1);
        s.schedule(SimTime::from_minutes(10), 2, 1).expect("ok");
        s.schedule(SimTime::from_minutes(5), 0, 2).expect("ok");
        s.schedule(SimTime::from_minutes(10), 0, 3).expect("ok");
        let seen = collect(&mut s, SimTime::from_minutes(20));
        assert_eq!(
            seen,
            vec![
                (5, "e2p0".to_owned()),
                (10, "e3p0".to_owned()),
                (10, "e1p2".to_owned())
            ]
        );
        assert_eq!(s.now(), SimTime::from_minutes(20));
    }

    #[test]
    fn scheduling_in_the_past_is_refused() {
        let mut s: Scheduler<u32> = Scheduler::new(SimTime::from_minutes(100), 1);
        assert!(matches!(
            s.schedule(SimTime::from_minutes(99), 0, 1),
            Err(ScheduleError::InThePast { .. })
        ));
    }

    #[test]
    fn a_year_of_boundaries_has_the_right_counts() {
        let mut s: Scheduler<u32> = Scheduler::new(SimTime::ZERO, 1);
        for c in [
            Cadence::Day,
            Cadence::Week,
            Cadence::Month,
            Cadence::Season,
            Cadence::Year,
        ] {
            s.subscribe(c);
        }
        let seen = collect(&mut s, SimTime::from_minutes(MINUTES_PER_YEAR));
        let count = |name: &str| seen.iter().filter(|(_, n)| n == name).count();
        assert_eq!(count("Day"), DAYS_PER_YEAR as usize);
        assert_eq!(count("Week"), 52);
        assert_eq!(count("Month"), 12);
        assert_eq!(count("Season"), 4);
        assert_eq!(count("Year"), 1);
    }

    #[test]
    fn coincident_boundaries_arrive_finest_first() {
        let mut s: Scheduler<u32> = Scheduler::new(SimTime::from_minutes(MINUTES_PER_YEAR - 1), 1);
        for c in [Cadence::Year, Cadence::Day, Cadence::Month, Cadence::Hour] {
            s.subscribe(c);
        }
        let seen = collect(&mut s, SimTime::from_minutes(MINUTES_PER_YEAR));
        let names: Vec<&str> = seen.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(names, vec!["Hour", "Day", "Month", "Year"]);
    }

    #[test]
    fn month_and_season_boundaries_land_on_month_starts() {
        let feb1 = SimTime::from_date(1, 2, 1, 0, 0).expect("valid");
        assert_eq!(Cadence::Month.next_boundary(SimTime::ZERO), feb1);
        let mar1 = SimTime::from_date(1, 3, 1, 0, 0).expect("valid");
        assert_eq!(Cadence::Season.next_boundary(SimTime::ZERO), mar1);
        let dec1 = SimTime::from_date(1, 12, 1, 0, 0).expect("valid");
        let next_mar1 = SimTime::from_date(2, 3, 1, 0, 0).expect("valid");
        assert_eq!(Cadence::Season.next_boundary(dec1), next_mar1);
        assert!(Cadence::Month.is_boundary(feb1));
        assert!(!Cadence::Month.is_boundary(feb1.plus_minutes(1)));
    }

    #[test]
    fn advancing_in_two_steps_equals_one_step() {
        // Metamorphic check (research 01-11 §1.4): 0→100 equals 0→40→100.
        let build = || {
            let mut s = Scheduler::new(SimTime::ZERO, 7);
            s.subscribe(Cadence::Hour);
            for (i, t) in [3, 40, 40, 41, 77, 99].into_iter().enumerate() {
                s.schedule(SimTime::from_minutes(t), (i % 2) as u8, i as u32)
                    .expect("ok");
            }
            s
        };
        let mut one = build();
        let all = collect(&mut one, SimTime::from_minutes(100));
        let mut two = build();
        let mut split = collect(&mut two, SimTime::from_minutes(40));
        split.extend(collect(&mut two, SimTime::from_minutes(100)));
        assert_eq!(all, split);
    }

    #[test]
    fn stopping_before_a_boundarys_events_delivers_them_next_in_the_same_order() {
        // A stop at 60 delivers the hour's boundary and leaves the two events of minute 60 for
        // the next advance, which delivers them first: the whole is as one uncut advance.
        let build = || {
            let mut s = Scheduler::new(SimTime::ZERO, 7);
            s.subscribe(Cadence::Hour);
            for (i, t) in [30, 60, 60, 61, 90].into_iter().enumerate() {
                s.schedule(SimTime::from_minutes(t), (i % 2) as u8, i as u32)
                    .expect("ok");
            }
            s
        };
        let mut one = build();
        let all = collect(&mut one, SimTime::from_minutes(120));
        let mut two = build();
        let mut split = Vec::new();
        two.advance_before_events(SimTime::from_minutes(60), |due, _| match due {
            Due::Cadence { cadence, at } => split.push((at.minutes(), format!("{cadence:?}"))),
            Due::Event { at, phase, event } => {
                split.push((at.minutes(), format!("e{event}p{phase}")));
            }
        })
        .expect("no loop");
        assert_eq!(two.now(), SimTime::from_minutes(60));
        assert_eq!(
            split.last().map(|(t, n)| (*t, n.as_str())),
            Some((60, "Hour")),
            "the boundary, not its events: {split:?}"
        );
        assert_eq!(two.next_due(), Some(SimTime::from_minutes(60)));
        split.extend(collect(&mut two, SimTime::from_minutes(120)));
        assert_eq!(all, split);
    }

    #[test]
    fn followups_at_the_same_instant_run_in_the_same_pass() {
        let mut s = Scheduler::new(SimTime::ZERO, 1);
        s.schedule(SimTime::from_minutes(5), 0, 0u32).expect("ok");
        let mut seen = Vec::new();
        s.advance_to(SimTime::from_minutes(5), |due, f| {
            if let Due::Event { event, .. } = due {
                seen.push(event);
                if event < 3 {
                    f.schedule(f.now(), 1, event + 1).expect("ok");
                }
            }
        })
        .expect("no loop");
        assert_eq!(seen, vec![0, 1, 2, 3]);
    }

    #[test]
    fn zero_time_loops_are_reported() {
        let mut s = Scheduler::new(SimTime::ZERO, 1);
        s.set_max_events_per_instant(50);
        s.schedule(SimTime::from_minutes(1), 0, 0u32).expect("ok");
        let result = s.advance_to(SimTime::from_minutes(2), |_, f| {
            f.schedule(f.now(), 0, 0).expect("ok");
        });
        assert!(matches!(result, Err(ScheduleError::ZeroTimeLoop { .. })));
    }

    #[test]
    fn equal_events_are_not_ordered_by_scheduling_order() {
        // Across many seeds, the first-scheduled of two identical-time events must sometimes
        // lose: the tie-break is random, not first-come.
        let mut first_wins = 0;
        for seed in 0..64 {
            let mut s = Scheduler::new(SimTime::ZERO, seed);
            s.schedule(SimTime::from_minutes(1), 0, 1u32).expect("ok");
            s.schedule(SimTime::from_minutes(1), 0, 2u32).expect("ok");
            let seen = collect(&mut s, SimTime::from_minutes(1));
            if seen[0].1 == "e1p0" {
                first_wins += 1;
            }
        }
        assert!((10..=54).contains(&first_wins), "first won {first_wins}/64");
    }

    #[test]
    fn state_round_trips_through_restore() {
        let mut s = Scheduler::new(SimTime::ZERO, 3);
        for t in [5, 9, 9, 30] {
            s.schedule(SimTime::from_minutes(t), 0, t as u32)
                .expect("ok");
        }
        s.advance_to(SimTime::from_minutes(6), |_, _| {})
            .expect("ok");
        let (now, seq, rng) = s.state();
        let events: Vec<PendingEvent<u32>> = s.pending_events().into_iter().cloned().collect();
        let mut restored = Scheduler::restore(now, seq, rng, events).expect("valid");
        assert_eq!(
            collect(&mut s, SimTime::from_minutes(50)),
            collect(&mut restored, SimTime::from_minutes(50))
        );
    }
}

/// Cut advances against uncut ones, and both against the loop as it was before it could stop.
#[cfg(test)]
mod stopping {
    use proptest::prelude::*;

    use super::*;

    /// The advance as it stood before it could stop, kept word for word as the measure of "as
    /// today". It touches only what that loop touched.
    fn advance_as_before<E, F>(
        s: &mut Scheduler<E>,
        target: SimTime,
        events_at_target: bool,
        mut handle: F,
    ) -> Result<AdvanceStats, ScheduleError>
    where
        F: FnMut(Due<E>, &mut Followups<E>),
    {
        let mut stats = AdvanceStats::default();
        while let Some(at) = s.next_due() {
            if at > target {
                break;
            }
            s.now = at;
            let mut followups = Followups {
                now: at,
                items: Vec::new(),
            };

            for i in 0..s.cadences.len() {
                let (cadence, due) = s.cadences[i];
                if due == at {
                    handle(Due::Cadence { cadence, at }, &mut followups);
                    s.cadences[i].1 = cadence.next_boundary(at);
                    stats.cadences += 1;
                }
            }
            s.enqueue(&mut followups);
            if at == target && !events_at_target {
                break;
            }

            let mut at_this_instant = 0usize;
            while s.queue.peek().is_some_and(|Reverse(e)| e.0.at == at) {
                let Some(Reverse(Entry(pending))) = s.queue.pop() else {
                    break;
                };
                at_this_instant += 1;
                if at_this_instant > s.max_events_per_instant {
                    return Err(ScheduleError::ZeroTimeLoop {
                        at,
                        limit: s.max_events_per_instant,
                    });
                }
                handle(
                    Due::Event {
                        at,
                        phase: pending.phase,
                        event: pending.event,
                    },
                    &mut followups,
                );
                stats.events += 1;
                s.enqueue(&mut followups);
            }
        }
        if target > s.now {
            s.now = target;
        }
        Ok(stats)
    }

    /// One thing a handler was called with, and the state of its world as it then saw it.
    type Seen = (Due<u32>, SimTime, u64);

    /// A small world whose handler reads and changes state, and schedules follow-ups at the same
    /// instant and later, from cadences as well as events: any change of order shows at once.
    #[derive(Debug, PartialEq)]
    struct World {
        state: u64,
        seen: Vec<Seen>,
    }

    impl World {
        fn new() -> Self {
            World {
                state: 0x9e37_79b9_7f4a_7c15,
                seen: Vec::new(),
            }
        }

        fn handle(&mut self, due: Due<u32>, f: &mut Followups<u32>) {
            let word = match &due {
                Due::Cadence { cadence, at } => (*cadence as u64) << 40 ^ at.minutes() as u64,
                Due::Event { at, phase, event } => {
                    1 << 50 ^ u64::from(*event) << 8 ^ u64::from(*phase) ^ at.minutes() as u64
                }
            };
            self.state = (self.state ^ word)
                .wrapping_mul(0xff51_afd7_ed55_8ccd)
                .rotate_left(23);
            let draw = self.state;
            let phase = (draw >> 3) as u8 % 3;
            match &due {
                // A minute's work is common: it seldom leads to anything.
                Due::Cadence { cadence, .. }
                    if *cadence != Cadence::Minute || draw.is_multiple_of(64) =>
                {
                    let id = draw as u32 % 1000;
                    f.schedule(f.now(), phase, id).expect("now");
                    f.schedule(f.now().plus_minutes((draw >> 9) as i64 % 90), phase, id + 1)
                        .expect("later");
                }
                // Each event leads to fewer than one other on average, so the world settles.
                Due::Event { event, .. } if draw % 5 < 3 && *event > 0 => {
                    let after = if draw.is_multiple_of(2) {
                        0
                    } else {
                        (draw >> 9) as i64 % 400
                    };
                    f.schedule(f.now().plus_minutes(after), phase, event / 2)
                        .expect("now or later");
                }
                _ => {}
            }
            self.seen.push((due, f.now(), draw));
        }
    }

    fn build(
        start: SimTime,
        seed: u64,
        cadences: &[Cadence],
        events: &[(i64, u8)],
    ) -> Scheduler<u32> {
        let mut s = Scheduler::new(start, seed);
        for c in cadences {
            s.subscribe(*c);
        }
        for (i, (after, phase)) in events.iter().enumerate() {
            s.schedule(start.plus_minutes(*after), *phase, i as u32 * 37)
                .expect("not in the past");
        }
        s
    }

    /// Everything a scheduler holds that a later advance or a save would show.
    type Whole = (
        (SimTime, u64, [u64; 4]),
        Vec<PendingEvent<u32>>,
        Vec<(Cadence, SimTime)>,
    );

    fn whole(s: &Scheduler<u32>) -> Whole {
        (
            s.state(),
            s.pending_events().into_iter().cloned().collect(),
            s.cadences.clone(),
        )
    }

    /// Lives to `target` stopping after each next number of pieces in `cuts` (in turn, over and
    /// over), checking at every stop that the plain queries say where the clock stands.
    fn live_cut(
        s: &mut Scheduler<u32>,
        world: &mut World,
        target: SimTime,
        events_at_target: bool,
        cuts: &[u32],
        settle: bool,
    ) -> AdvanceStats {
        let mut total = AdvanceStats::default();
        let mut turn = 0usize;
        loop {
            let mut left = cuts[turn % cuts.len()].max(1);
            turn += 1;
            let before = world.seen.len();
            let stop = || {
                left -= 1;
                left == 0
            };
            let handle = |due, f: &mut Followups<u32>| world.handle(due, f);
            let stats = if events_at_target {
                s.advance_to_or_stop(target, stop, handle)
            } else {
                s.advance_before_events_or_stop(target, stop, handle)
            }
            .expect("no loop");
            total.events += stats.events;
            total.cadences += stats.cadences;
            assert_eq!(
                (world.seen.len() - before) as u64,
                stats.events + stats.cadences
            );
            if !stats.stopped {
                assert_eq!(s.now(), target);
                return total;
            }
            // It did some work, and stands where it did the last of it.
            let (last, at, _) = world.seen.last().expect("at least one piece");
            assert!(world.seen.len() > before);
            assert_eq!(s.now(), *at);
            assert!(s.next_due().is_some_and(|due| due <= target));
            match last {
                Due::Event { .. } => {
                    assert!(s.events_begun_now());
                    assert!(!s.cadences_left_now());
                }
                Due::Cadence { cadence, at } => {
                    assert!(!s.events_begun_now());
                    let coarser = s
                        .cadences
                        .iter()
                        .any(|(c, _)| c > cadence && c.is_boundary(*at));
                    assert_eq!(s.cadences_left_now(), coarser);
                    if settle && coarser {
                        let now = s.now();
                        let stats = s
                            .settle_cadences(|due, f| world.handle(due, f))
                            .expect("no loop");
                        assert!(stats.cadences > 0 && stats.events == 0 && !stats.stopped);
                        assert_eq!(s.now(), now);
                        assert!(!s.cadences_left_now() && !s.events_begun_now());
                        total.cadences += stats.cadences;
                    }
                }
            }
        }
    }

    /// Lives `minutes` from `start` as before, uncut and cut, to a rest before the target's events
    /// and to past them, and compares all three. Gives the world lived past them.
    fn cut_equals_uncut(
        start: SimTime,
        minutes: i64,
        seed: u64,
        cadences: &[Cadence],
        events: &[(i64, u8)],
        cuts: &[u32],
        settle: bool,
    ) -> World {
        let target = start.plus_minutes(minutes);
        let mut lived = World::new();
        for events_at_target in [false, true] {
            let mut old = build(start, seed, cadences, events);
            let mut old_world = World::new();
            let old_stats = advance_as_before(&mut old, target, events_at_target, |due, f| {
                old_world.handle(due, f);
            })
            .expect("no loop");

            let mut one = build(start, seed, cadences, events);
            let mut one_world = World::new();
            let handle = |due, f: &mut Followups<u32>| one_world.handle(due, f);
            let one_stats = if events_at_target {
                one.advance_to(target, handle)
            } else {
                one.advance_before_events(target, handle)
            }
            .expect("no loop");

            let mut cut = build(start, seed, cadences, events);
            let mut cut_world = World::new();
            let cut_stats = live_cut(
                &mut cut,
                &mut cut_world,
                target,
                events_at_target,
                cuts,
                settle,
            );

            assert_eq!(old_stats, one_stats);
            assert_eq!(old_world, one_world);
            assert_eq!(whole(&old), whole(&one));
            assert_eq!(one_stats, cut_stats);
            assert_eq!(one_world, cut_world);
            assert_eq!(whole(&one), whole(&cut));
            lived = cut_world;
        }
        lived
    }

    /// The last midnight of the seventh year ends a day, a week (2,555 days are 365 weeks), a
    /// month and a year at once, and an hour and a minute with them.
    const YEARS_END: SimTime = SimTime::from_minutes(7 * MINUTES_PER_YEAR);

    fn first_of(year: i64, month: u8) -> SimTime {
        SimTime::from_date(year, month, 1, 0, 0).expect("valid")
    }

    const EVENTS: [(i64, u8); 9] = [
        (0, 1),
        (5, 0),
        (5, 0),
        (5, 2),
        (700, 0),
        (1440, 0),
        (1440, 1),
        (1440, 1),
        (3000, 0),
    ];

    #[test]
    fn stopping_after_every_piece_equals_one_uncut_advance() {
        // Three days about a month's end, a season's and a year's, all seven cadences.
        for (midnight, together) in [
            (first_of(1, 2), vec![Cadence::Day, Cadence::Month]),
            (
                first_of(1, 3),
                vec![Cadence::Day, Cadence::Month, Cadence::Season],
            ),
            (
                YEARS_END,
                vec![Cadence::Day, Cadence::Week, Cadence::Month, Cadence::Year],
            ),
        ] {
            let start = midnight.plus_minutes(-MINUTES_PER_DAY);
            for settle in [false, true] {
                let world = cut_equals_uncut(
                    start,
                    3 * MINUTES_PER_DAY,
                    11,
                    &Cadence::ALL,
                    &EVENTS,
                    &[1],
                    settle,
                );
                // Follow-ups came, and some instants held several events.
                let events: Vec<SimTime> = world
                    .seen
                    .iter()
                    .filter(|(due, ..)| matches!(due, Due::Event { .. }))
                    .map(|(_, at, _)| *at)
                    .collect();
                assert!(events.len() > 100, "{} events", events.len());
                assert!(events.windows(2).filter(|w| w[0] == w[1]).count() > 20);
                let mut expected = vec![Cadence::Minute, Cadence::Hour];
                expected.extend(&together);
                let there: Vec<Cadence> = world
                    .seen
                    .iter()
                    .filter_map(|(due, ..)| match due {
                        Due::Cadence { cadence, at } if *at == midnight => Some(*cadence),
                        _ => None,
                    })
                    .collect();
                assert_eq!(there, expected, "the instant the test is about is in it");
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(96))]

        #[test]
        fn random_cuts_equal_one_uncut_advance(
            seed in any::<u64>(),
            // About a month's end, a season's, a year's, and an ordinary day.
            place in 0usize..4,
            before in 0i64..2000,
            minutes in 1i64..5000,
            subscribed in prop::collection::vec(any::<bool>(), 7),
            events in prop::collection::vec((0i64..4000, 0u8..3), 0..30),
            cuts in prop::collection::vec(1u32..40, 1..12),
            settle in any::<bool>(),
        ) {
            let midnight = [first_of(1, 2), first_of(2, 12), YEARS_END, first_of(1, 5).plus_minutes(MINUTES_PER_DAY)][place];
            let cadences: Vec<Cadence> = Cadence::ALL
                .into_iter()
                .zip(subscribed)
                .filter_map(|(c, on)| on.then_some(c))
                .collect();
            cut_equals_uncut(
                midnight.plus_minutes(-before),
                minutes,
                seed,
                &cadences,
                &events,
                &cuts,
                settle,
            );
        }
    }

    #[test]
    fn a_stop_between_day_and_month_is_settled_at_the_same_midnight() {
        for midnight in [first_of(1, 2), YEARS_END] {
            let start = midnight.plus_minutes(-90);
            let mut s: Scheduler<u32> = Scheduler::new(start, 5);
            for c in [Cadence::Day, Cadence::Month, Cadence::Year] {
                s.subscribe(c);
            }
            s.schedule(midnight, 0, 1).expect("ok");
            s.schedule(midnight.plus_minutes(1), 0, 2).expect("ok");
            let stats = s
                .advance_before_events_or_stop(
                    midnight.plus_minutes(MINUTES_PER_DAY),
                    || true,
                    |due, _| {
                        assert_eq!(
                            due,
                            Due::Cadence {
                                cadence: Cadence::Day,
                                at: midnight
                            }
                        );
                    },
                )
                .expect("no loop");
            assert!(stats.stopped);
            assert_eq!((stats.cadences, stats.events), (1, 0));
            // The clock reads the midnight already, with the month's work undone.
            assert_eq!(s.now(), midnight);
            assert!(s.cadences_left_now());
            assert!(!s.events_begun_now());

            let mut seen = Vec::new();
            let stats = s.settle_cadences(|due, _| seen.push(due)).expect("no loop");
            let mut expected = vec![Due::Cadence {
                cadence: Cadence::Month,
                at: midnight,
            }];
            if midnight == YEARS_END {
                expected.push(Due::Cadence {
                    cadence: Cadence::Year,
                    at: midnight,
                });
            }
            assert_eq!(seen, expected);
            assert!(!stats.stopped);
            assert_eq!(s.now(), midnight, "no minute more");
            assert!(!s.cadences_left_now() && !s.events_begun_now(), "at rest");
            assert_eq!(s.pending(), 2, "its events wait");
            // Settling again finds nothing to do.
            assert_eq!(
                s.settle_cadences(|_, _| panic!("nothing is due"))
                    .expect("no loop"),
                AdvanceStats::default()
            );
        }
    }

    #[test]
    fn a_stop_among_events_is_told_apart_and_ends_at_a_later_instant() {
        let at = SimTime::from_minutes(MINUTES_PER_DAY);
        let next = at.plus_minutes(1);
        let mut s = Scheduler::new(SimTime::ZERO, 5);
        s.subscribe(Cadence::Day);
        s.schedule(at, 0, 1u32).expect("ok");
        s.schedule(at, 1, 2).expect("ok");
        s.schedule(next.plus_minutes(9), 0, 3).expect("ok");
        // The boundary first: that is where an advance before events rests.
        let one = |s: &mut Scheduler<u32>, seen: &mut Vec<u32>| {
            s.advance_to_or_stop(
                next.plus_minutes(20),
                || true,
                |due, _| {
                    if let Due::Event { event, .. } = due {
                        seen.push(event);
                    }
                },
            )
            .expect("no loop")
        };
        let mut seen = Vec::new();
        assert!(one(&mut s, &mut seen).stopped);
        assert!(!s.cadences_left_now() && !s.events_begun_now());

        assert!(one(&mut s, &mut seen).stopped);
        assert_eq!(s.now(), at);
        assert!(s.events_begun_now() && !s.cadences_left_now());
        // Neither settling nor an advance to the same instant undoes or finishes it.
        assert_eq!(
            s.settle_cadences(|_, _| panic!("no cadence is due"))
                .expect("no loop"),
            AdvanceStats::default()
        );
        assert!(s.events_begun_now());
        assert_eq!(s.pending(), 2);

        // Its last event done, the instant is still one whose events have begun.
        assert!(one(&mut s, &mut seen).stopped);
        assert_eq!(s.now(), at);
        assert!(s.events_begun_now());

        // The next minute is a rest.
        let stats = s
            .advance_before_events(next, |_, _| panic!("nothing is due"))
            .expect("no loop");
        assert_eq!(stats, AdvanceStats::default());
        assert_eq!(s.now(), next);
        assert!(!s.events_begun_now() && !s.cadences_left_now());

        // Asked to stop after the last thing due, it has not stopped: the clock reads the target.
        assert!(!one(&mut s, &mut seen).stopped);
        assert_eq!(s.now(), next.plus_minutes(20));
        assert_eq!(seen, vec![1, 2, 3]);
    }

    /// Lives until the endless-loop error, giving the events lived and calls made before it.
    fn events_before_error(
        s: &mut Scheduler<u32>,
        stopping: bool,
    ) -> (usize, usize, ScheduleError) {
        let target = SimTime::from_minutes(100);
        let (mut events, mut calls) = (0, 0);
        loop {
            calls += 1;
            assert!(calls < 1000, "the loop is never found");
            let result = s.advance_to_or_stop(
                target,
                || stopping,
                |due, f| {
                    if let Due::Event { event, .. } = due {
                        events += 1;
                        assert!(events < 1000, "the loop is never found");
                        // Event 1 repeats itself at its instant for ever.
                        if event == 1 {
                            f.schedule(f.now(), 0, 1).expect("ok");
                        }
                    }
                },
            );
            match result {
                Ok(stats) => assert!(stats.stopped, "it can only end in the error"),
                Err(e) => return (events, calls, e),
            }
        }
    }

    #[test]
    fn an_endless_loop_is_found_at_the_same_count_however_often_it_stops() {
        let build = || {
            let mut s = Scheduler::new(SimTime::ZERO, 1);
            s.set_max_events_per_instant(50);
            s.subscribe(Cadence::Minute);
            // Two instants just within the limit first: neither they nor their sum count.
            for minute in [3, 4] {
                for _ in 0..50 {
                    s.schedule(SimTime::from_minutes(minute), 0, 0).expect("ok");
                }
            }
            s.schedule(SimTime::from_minutes(5), 0, 1).expect("ok");
            // What the loop keeps waiting, at the same instant.
            for _ in 0..5 {
                s.schedule(SimTime::from_minutes(5), 1, 0).expect("ok");
            }
            s
        };
        let expected = ScheduleError::ZeroTimeLoop {
            at: SimTime::from_minutes(5),
            limit: 50,
        };
        let mut uncut = build();
        assert_eq!(
            events_before_error(&mut uncut, false),
            (150, 1, expected.clone())
        );
        let mut cut = build();
        // One call for each event and each of the five minutes' boundaries, and the last.
        assert_eq!(events_before_error(&mut cut, true), (150, 156, expected));
        assert_eq!(whole(&uncut), whole(&cut));

        let mut old = build();
        let mut events = 0;
        let result = advance_as_before(&mut old, SimTime::from_minutes(100), true, |due, f| {
            if let Due::Event { event, .. } = due {
                events += 1;
                if event == 1 {
                    f.schedule(f.now(), 0, 1).expect("ok");
                }
            }
        });
        assert!(result.is_err());
        assert_eq!(events, 150);
        assert_eq!(whole(&old), whole(&cut));

        // Told once, the clock can go on, as it always could: whoever stopped it can still bring
        // the world to rest and save it.
        let target = SimTime::from_minutes(100);
        let stats = cut.advance_to(target, |_, _| {}).expect("counted afresh");
        assert_eq!(stats.events, 5, "what waited behind the loop");
        advance_as_before(&mut old, target, true, |_, _| {}).expect("counted afresh");
        assert_eq!(whole(&old), whole(&cut));
    }
}
