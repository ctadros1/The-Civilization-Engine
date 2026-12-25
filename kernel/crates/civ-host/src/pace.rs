//! How much time the world is paid as the wall clock goes on, what it is still owed, and how fast
//! it really lives.
//!
//! A host that cannot live the world as fast as the chosen speed falls behind. [`Pace`] keeps
//! account of it: real time that passes is **owed** to the world until it is **paid** in simulated
//! seconds, and a hold (a long midnight, a save) is made up for afterwards rather than lost
//! unsaid. Its rules:
//!
//! - Never more than [`MAX_OWED`] is owed; what is over is dropped, and counted.
//! - Never more than [`MAX_REPAY`] times the chosen speed is paid. The right to be paid adds up
//!   while time passes, but only to one minute's worth, or a quarter of a second's at speeds where
//!   that is more: so a world that lives a minute slowly may begin the next at once, and a long
//!   hold is not followed by a leap.
//! - **Minutes take uneven time**, and a world whose every second or tenth minute is slow must not
//!   sit idle after each. So time spent living earns beyond that, up to [`EARNED_OVER`]'s worth,
//!   but it is paid only to complete one minute at a time: the quick minutes after a slow one are
//!   lived one after another, as fast as the world can, until what is owed is repaid. A slow
//!   minute among many quick ones is made up for if the quick ones leave room for it: roughly, if
//!   it takes no longer than [`EARNED_OVER`] and the world keeps the pace on average.
//! - Nothing is paid while a minute already paid for is unlived: a slow world owes, and does not
//!   gather minutes it has begun.
//! - A pause or a new speed clears what is owed.
//!
//! **Detailed speeds only** (1x to 10x). At the paced Accelerated speeds the kernel lives a whole
//! day once the day's time has come, and owes nothing beyond the one day; at Max the speed is
//! infinite, so neither a debt nor a share of it means anything. There, tell [`Pace`] that no
//! Detailed speed is chosen: it then keeps no account, pays nothing, and has no word.
//!
//! Pure: it reads no clock and does no work; whoever uses it says how much real time has passed.
//! The engine uses it (`docs/briefs/live-scale-slices.md`, L02) and tells observers what it says
//! with each snapshot.
//!
//! In use, each time round: [`Pace::pass`] the real time since the last call; [`Pace::pay`], and
//! live for a while; [`Pace::pass_living`] the time that took and [`Pace::lived`] with the whole
//! minutes lived. While minutes paid for are unlived, go round again at once: waiting out a tick
//! would slow a slow world further.

use std::collections::VecDeque;
use std::time::Duration;

/// The most real time ever owed.
pub const MAX_OWED: Duration = Duration::from_secs(30);
/// The most a world is paid, as a multiple of the chosen speed.
pub const MAX_REPAY: f64 = 1.25;
/// Owing more than this is no longer keeping pace: the target for an ordinary day at 1x
/// (`docs/briefs/live-scale-slices.md`, "Targets").
pub const KEEPING_PACE: Duration = Duration::from_secs(2);
/// A world that owed more keeps pace again once it owes no more than this. It is lower than
/// [`KEEPING_PACE`] by more than a minute's pay at 1x (0.625 s), by which what is owed goes up and
/// down all the time, so that the word does not flicker.
pub const PACE_AGAIN: Duration = Duration::from_secs(1);
/// The real time an achieved speed is measured over, where minutes come that often. Also how far
/// back a debt is looked at to tell whether it falls.
pub const ACHIEVED_OVER: Duration = Duration::from_secs(10);
/// A debt falls when the highest it was over the last [`ACHIEVED_OVER`] is longer ago than this.
pub const FALLING_FOR: Duration = Duration::from_secs(2);

/// Real time the right to be paid adds up over at least, whatever the speed.
const BURST: Duration = Duration::from_millis(250);
/// Real time spent living whose right to be paid is kept beyond [`BURST`]: a choice, the debt a
/// world may have and still keep pace ([`KEEPING_PACE`]), so that one slow minute that is no fault
/// of the world's pace is always made up for, and a long hold still is not followed by a leap.
pub const EARNED_OVER: Duration = Duration::from_secs(2);
/// The least a debt must have fallen by to be called falling: a debt that stays level goes up and
/// down by nothing but rounding from one minute's pay to the next.
const FALLEN: Duration = Duration::from_millis(50);
/// Simulated seconds in a minute, the least a world lives.
const MINUTE: f64 = 60.0;

/// Whether the world keeps up with the speed chosen for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// It owes no more than [`KEEPING_PACE`], or than [`PACE_AGAIN`] once it has owed more.
    Pace,
    /// It owes more, but less than it lately did: what it owes has been falling for
    /// [`FALLING_FOR`]. So the word comes that long after a hold is over.
    CatchingUp,
    /// It owes more, and that has not been falling for [`FALLING_FOR`]; or time was dropped within
    /// [`ACHIEVED_OVER`], even if what is still owed is being repaid.
    Behind,
}

impl Keeping {
    /// The plain word for it.
    pub const fn word(self) -> &'static str {
        match self {
            Keeping::Pace => "keeping pace",
            Keeping::CatchingUp => "catching up",
            Keeping::Behind => "behind",
        }
    }
}

/// Minutes that were reported lived together.
#[derive(Clone, Copy, Debug)]
struct Mark {
    /// When, in real time since the account began.
    at: Duration,
    /// How many minutes.
    minutes: f64,
}

/// What was owed at a moment.
#[derive(Clone, Copy, Debug)]
struct Debt {
    /// When, in real time since the account began.
    at: Duration,
    /// Simulated seconds.
    owed: f64,
}

/// The account of one world's time. See the module.
#[derive(Clone, Debug, Default)]
pub struct Pace {
    /// The Detailed speed chosen, simulated seconds per real second; none at other speeds.
    speed: Option<f64>,
    paused: bool,
    /// Real time passed since the account began: at the last pause or change of speed.
    passed: Duration,
    /// Simulated seconds owed, less what is paid.
    owed: f64,
    /// Whether more than [`KEEPING_PACE`] was owed, and [`PACE_AGAIN`] not reached since.
    late: bool,
    /// What was owed over the last [`ACHIEVED_OVER`], but only where no more was owed later: so the
    /// first is the highest, and each is the highest from then on.
    highest: VecDeque<Debt>,
    /// Simulated seconds that may be paid now without going over [`MAX_REPAY`].
    allowed: f64,
    /// Simulated seconds earned beyond that by time spent living ([`EARNED_OVER`]), paid only to
    /// complete a minute.
    earned: f64,
    /// Real time dropped since this account was made.
    dropped: Duration,
    /// When time was last dropped, in `passed`.
    dropped_at: Option<Duration>,
    /// Minutes lived lately, the first a starting line at least [`ACHIEVED_OVER`] ago if any is.
    marks: VecDeque<Mark>,
}

impl Pace {
    /// An account with nothing owed, of a clock that runs at `speed` ([`Pace::set_speed`]).
    pub fn new(speed: Option<f32>) -> Self {
        let mut pace = Pace::default();
        pace.set_speed(speed);
        pace
    }

    /// Chooses the Detailed speed, in simulated seconds per real second, or none when an
    /// Accelerated speed is chosen. A new one clears what is owed; the same one changes nothing.
    pub fn set_speed(&mut self, speed: Option<f32>) {
        let speed = speed.filter(|s| s.is_finite() && *s > 0.0).map(f64::from);
        if speed != self.speed {
            self.speed = speed;
            self.clear();
        }
    }

    /// Stops or starts the clock. A pause clears what is owed, and no time passes in it.
    pub fn set_paused(&mut self, paused: bool) {
        if paused != self.paused {
            self.paused = paused;
            self.clear();
        }
    }

    /// Begins the account again, but for the time dropped.
    fn clear(&mut self) {
        *self = Pace {
            speed: self.speed,
            paused: self.paused,
            dropped: self.dropped,
            ..Pace::default()
        };
    }

    /// The speed the account runs at, if it does.
    fn running(&self) -> Option<f64> {
        self.speed.filter(|_| !self.paused)
    }

    /// Real time went by since the last call: it is owed to the world, up to [`MAX_OWED`].
    pub fn pass(&mut self, real: Duration) {
        self.went_by(real, false);
    }

    /// As [`Pace::pass`], of time spent living the world: it earns the right to more minutes
    /// ([`EARNED_OVER`]).
    pub fn pass_living(&mut self, real: Duration) {
        self.went_by(real, true);
    }

    fn went_by(&mut self, real: Duration, living: bool) {
        let Some(speed) = self.running() else {
            return;
        };
        self.passed += real;
        let seconds = real.as_secs_f64();
        let most_allowed = (BURST.as_secs_f64() * MAX_REPAY * speed).max(MINUTE);
        let allowed = self.allowed + seconds * MAX_REPAY * speed;
        self.allowed = allowed.min(most_allowed);
        if living {
            let most_earned = EARNED_OVER.as_secs_f64() * MAX_REPAY * speed;
            self.earned = (self.earned + allowed - self.allowed).min(most_earned);
        }
        self.owed += seconds * speed;
        let most_owed = MAX_OWED.as_secs_f64() * speed;
        if self.owed > most_owed {
            self.dropped += Duration::from_secs_f64((self.owed - most_owed) / speed);
            self.dropped_at = Some(self.passed);
            self.owed = most_owed;
        }
        self.late |= self.owed() > KEEPING_PACE;
        while self.highest.back().is_some_and(|d| d.owed <= self.owed) {
            self.highest.pop_back();
        }
        self.highest.push_back(Debt {
            at: self.passed,
            owed: self.owed,
        });
        while self
            .highest
            .front()
            .is_some_and(|d| self.passed - d.at > ACHIEVED_OVER)
        {
            self.highest.pop_front();
        }
    }

    /// The simulated seconds to give the world now: what it is owed, as fast as [`MAX_REPAY`]
    /// lets it be repaid. Nothing while it has minutes `unlived` that were paid for before.
    pub fn pay(&mut self, unlived: bool) -> f64 {
        if unlived || self.running().is_none() {
            return 0.0;
        }
        // What was earned while living completes one minute and no more.
        let to_a_minute = (MINUTE - self.allowed).max(0.0).min(self.earned);
        let paid = self.owed.min(self.allowed + to_a_minute);
        let from_earned = (paid - self.allowed).max(0.0);
        self.owed -= paid;
        self.earned -= from_earned;
        self.allowed = (self.allowed - paid + from_earned).max(0.0);
        self.late &= self.owed() > PACE_AGAIN;
        paid
    }

    /// The world lived `minutes` whole minutes, the last of them now.
    pub fn lived(&mut self, minutes: i64) {
        if minutes <= 0 || self.running().is_none() {
            return;
        }
        self.marks.push_back(Mark {
            at: self.passed,
            minutes: minutes as f64,
        });
        while self
            .marks
            .get(1)
            .is_some_and(|second| self.passed - second.at >= ACHIEVED_OVER)
        {
            self.marks.pop_front();
        }
    }

    /// Real time owed to the world and not yet paid.
    pub fn owed(&self) -> Duration {
        self.speed.map_or(Duration::ZERO, |speed| {
            Duration::from_secs_f64(self.owed / speed).min(MAX_OWED)
        })
    }

    /// Real time dropped since this account was made, for being owed beyond [`MAX_OWED`]. Neither
    /// a pause nor a new speed clears it.
    pub fn dropped(&self) -> Duration {
        self.dropped
    }

    /// The speed the world really lives at, in simulated seconds per real second: from one minute
    /// lived to another over about [`ACHIEVED_OVER`], falling while the next is long in coming.
    /// None until two have been lived since the clock last started or changed speed.
    pub fn achieved_speed(&self) -> Option<f64> {
        self.running()?;
        let (first, last) = (self.marks.front()?, self.marks.back()?);
        let span = (last.at - first.at).as_secs_f64();
        if span <= 0.0 {
            return None;
        }
        // What was lived up to the starting line was lived before it.
        let minutes: f64 = self.marks.iter().skip(1).map(|m| m.minutes).sum();
        // Were as many minutes as last time to be done this moment, it would be this fast.
        let waited = (self.passed - first.at).as_secs_f64();
        let at_best = (minutes + last.minutes) / waited;
        Some((minutes / span).min(at_best) * MINUTE)
    }

    /// Whether what is owed has been falling for [`FALLING_FOR`].
    fn falling(&self, speed: f64) -> bool {
        let lately = self
            .highest
            .iter()
            .find(|d| self.passed - d.at <= FALLING_FOR);
        let (Some(highest), Some(lately)) = (self.highest.front(), lately) else {
            return false;
        };
        highest.owed - lately.owed > FALLEN.as_secs_f64() * speed
    }

    /// Whether the world keeps up. None while paused or when no Detailed speed is chosen.
    pub fn keeping(&self) -> Option<Keeping> {
        let speed = self.running()?;
        let dropped_lately = self
            .dropped_at
            .is_some_and(|at| self.passed - at < ACHIEVED_OVER);
        Some(if dropped_lately {
            Keeping::Behind
        } else if !self.late {
            Keeping::Pace
        } else if self.falling(speed) {
            Keeping::CatchingUp
        } else {
            Keeping::Behind
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1x, 3x and 10x, as `civ_sim::SPEED_1X` and its Detailed multiples have them.
    const SPEEDS: [f32; 3] = [96.0, 288.0, 960.0];
    const TICK: Duration = Duration::from_millis(50);
    /// The work done between two answers to the observer.
    const SLICE: Duration = Duration::from_millis(40);

    fn seconds(s: f64) -> Duration {
        Duration::from_secs_f64(s)
    }

    /// A made-up host and world in virtual time: each minute takes the next of `costs` to live,
    /// round and round, in slices of at most [`SLICE`], and the host waits for the next tick only
    /// when it has no minute to live.
    struct Host {
        pace: Pace,
        speed: f64,
        costs: Vec<Duration>,
        /// Real time since the start.
        now: Duration,
        /// Simulated seconds paid and not yet a whole minute.
        carry: f64,
        unlived: i64,
        /// Work still to do in the present minute.
        left: Duration,
        paid: f64,
        lived: i64,
        /// How far payments ever ran ahead of [`MAX_REPAY`] over any stretch, simulated seconds:
        /// the most that `paid - 1.25 x speed x time` rose above an earlier value of its own.
        ahead: f64,
        lowest: f64,
        most_owed: Duration,
    }

    impl Host {
        /// A world that can live `share` of the pace of `speed`.
        fn new(speed: f32, share: f64) -> Self {
            Host::uneven(speed, vec![seconds(MINUTE / f64::from(speed) / share)])
        }

        fn uneven(speed: f32, costs: Vec<Duration>) -> Self {
            let left = costs[0];
            Host {
                pace: Pace::new(Some(speed)),
                speed: f64::from(speed),
                costs,
                now: Duration::ZERO,
                carry: 0.0,
                unlived: 0,
                left,
                paid: 0.0,
                lived: 0,
                ahead: 0.0,
                lowest: 0.0,
                most_owed: Duration::ZERO,
            }
        }

        fn pass(&mut self, real: Duration) {
            self.pace.pass(real);
            self.passed(real);
        }

        fn passed(&mut self, real: Duration) {
            self.now += real;
            self.most_owed = self.most_owed.max(self.pace.owed());
            assert!(self.pace.owed() <= MAX_OWED);
        }

        /// Once round the loop.
        fn round(&mut self) {
            let level = |h: &Host| h.paid - MAX_REPAY * h.speed * h.now.as_secs_f64();
            self.lowest = self.lowest.min(level(self));
            let paid = self.pace.pay(self.unlived > 0);
            assert!(self.unlived == 0 || paid == 0.0);
            self.paid += paid;
            self.ahead = self.ahead.max(level(self) - self.lowest);
            self.carry += paid;
            let minutes = (self.carry / MINUTE).floor();
            self.carry -= minutes * MINUTE;
            self.unlived += minutes as i64;
            if self.unlived == 0 {
                self.pass(TICK);
                return;
            }
            let mut slice = SLICE;
            while self.unlived > 0 && !slice.is_zero() {
                let step = slice.min(self.left);
                slice -= step;
                self.left -= step;
                self.pace.pass_living(step);
                self.passed(step);
                if self.left.is_zero() {
                    self.unlived -= 1;
                    self.lived += 1;
                    self.left = self.costs[self.lived as usize % self.costs.len()];
                    self.pace.lived(1);
                }
            }
        }

        fn run(&mut self, real: Duration) {
            let until = self.now + real;
            while self.now < until {
                self.round();
            }
        }

        /// Runs for `real`, and gives each word there was and how long it stood.
        fn words(&mut self, real: Duration) -> Vec<(Keeping, Duration)> {
            let until = self.now + real;
            let mut words: Vec<(Keeping, Duration)> = Vec::new();
            while self.now < until {
                let word = self.pace.keeping().expect("running");
                let from = self.now;
                self.round();
                let stood = self.now - from;
                match words.last_mut() {
                    Some((last, so_far)) if *last == word => *so_far += stood,
                    _ => words.push((word, stood)),
                }
            }
            words
        }

        /// The most that may be paid at once: a minute, or a quarter second at 1.25.
        fn burst(&self) -> f64 {
            (0.25 * MAX_REPAY * self.speed).max(MINUTE)
        }
    }

    #[test]
    fn a_slow_world_shows_its_achieved_speed_within_a_twentieth() {
        for speed in SPEEDS {
            for share in [0.2, 0.5, 0.9] {
                let mut host = Host::new(speed, share);
                host.run(seconds(15.0));
                let truth = share * host.speed;
                let (since, before) = (host.now, host.lived);
                // At every moment of two minutes, not only at the last.
                while host.now < seconds(135.0) {
                    host.round();
                    let shown = host.pace.achieved_speed().expect("minutes were lived");
                    assert!(
                        (shown / truth - 1.0).abs() <= 0.05,
                        "{shown} against {truth} at {:?}, speed {speed}, share {share}",
                        host.now
                    );
                }
                // And it is the truth: what the world lived over that time by its own count.
                let lived = (host.lived - before) as f64 * MINUTE;
                let measured = lived / (host.now - since).as_secs_f64();
                assert!(
                    (measured / truth - 1.0).abs() <= 0.05,
                    "{measured} against {truth}"
                );
                assert_eq!(host.pace.keeping(), Some(Keeping::Behind));
                assert!(host.most_owed <= MAX_OWED);
                assert!(host.ahead <= host.burst() + 1e-6);
            }
        }
    }

    #[test]
    fn a_world_that_can_keeps_pace() {
        for speed in SPEEDS {
            let mut host = Host::new(speed, 20.0);
            while host.now < seconds(120.0) {
                host.round();
                assert_eq!(host.pace.keeping(), Some(Keeping::Pace));
                assert!(host.pace.owed() < seconds(0.2));
            }
            let shown = host.pace.achieved_speed().expect("minutes were lived");
            assert!((shown / host.speed - 1.0).abs() <= 0.05, "{shown}");
            // All time is paid but what is owed: none is lost.
            let accounted = host.paid / host.speed + host.pace.owed().as_secs_f64();
            assert!((accounted - host.now.as_secs_f64()).abs() < 1e-6);
            assert_eq!(host.pace.dropped(), Duration::ZERO);
        }
    }

    #[test]
    fn a_hold_is_repaid_at_no_more_than_a_quarter_over() {
        for speed in SPEEDS {
            let mut host = Host::new(speed, 20.0);
            host.run(seconds(30.0));
            host.pass(seconds(20.0));
            assert!(host.pace.owed() >= seconds(20.0) && host.pace.owed() < seconds(20.3));
            assert_eq!(host.pace.keeping(), Some(Keeping::Behind));
            let (since, paid, lived) = (host.now, host.paid, host.lived);
            while host.pace.keeping() != Some(Keeping::Pace) {
                host.round();
                let real = (host.now - since).as_secs_f64();
                let most = MAX_REPAY * host.speed * real + host.burst() + 1e-6;
                assert!(host.paid - paid <= most);
                assert!((host.lived - lived) as f64 * MINUTE <= most + MINUTE);
                assert!(host.now - since < seconds(100.0), "it is repaid");
            }
            // 19 s at a quarter of a second each: 76 s, less the minute it may begin with.
            // The word turned as it was paid, and a tick or a slice has passed since.
            assert!(host.pace.owed() <= PACE_AGAIN + TICK);
            let took = host.now - since;
            assert!(took > seconds(72.0) && took < seconds(78.0), "{took:?}");
            assert_eq!(host.pace.dropped(), Duration::ZERO);
            assert!(host.ahead <= host.burst() + 1e-6);
            // Every second of the hold was lived in the end.
            host.run(seconds(30.0));
            let accounted = host.paid / host.speed + host.pace.owed().as_secs_f64();
            assert!((accounted - host.now.as_secs_f64()).abs() < 1e-6);
        }
    }

    #[test]
    fn a_hold_being_repaid_is_soon_called_catching_up() {
        for speed in SPEEDS {
            for hold in [3.0, 5.0, 10.0, 20.0] {
                let mut host = Host::new(speed, 20.0);
                host.run(seconds(30.0));
                host.pass(seconds(hold));
                let words = host.words(seconds(100.0));
                let [
                    (Keeping::Behind, behind),
                    (Keeping::CatchingUp, catching),
                    (Keeping::Pace, _),
                ] = words[..]
                else {
                    panic!("{words:?} after {hold} s at {speed}");
                };
                assert!(behind >= FALLING_FOR && behind < seconds(2.2), "{behind:?}");
                // To owe a second again takes four seconds for each one owed over it.
                let took = (behind + catching).as_secs_f64();
                let expected = 4.0 * (hold - 1.0);
                assert!((took - expected).abs() < 3.0, "{took} against {expected}");
            }
        }
    }

    #[test]
    fn the_word_does_not_flicker() {
        for speed in SPEEDS {
            // Just short of the pace, at it, and just over it.
            for (share, keeps) in [(0.9, false), (0.98, false), (1.0, true), (1.02, true)] {
                let words = Host::new(speed, share).words(seconds(600.0));
                let words: Vec<Keeping> = words.iter().map(|(word, _)| *word).collect();
                if keeps {
                    assert_eq!(words, [Keeping::Pace], "share {share} of {speed}");
                } else {
                    assert_eq!(
                        words,
                        [Keeping::Pace, Keeping::Behind],
                        "{share} of {speed}"
                    );
                }
            }
            // A debt that stays level is not one being repaid.
            let mut host = Host::new(speed, 1.0);
            host.run(seconds(30.0));
            host.pass(seconds(10.0));
            let words = host.words(seconds(600.0));
            assert!(matches!(words[..], [(Keeping::Behind, _)]), "{words:?}");
        }
    }

    #[test]
    fn a_day_with_slow_minutes_in_it_is_lived_whole() {
        // At 1x, ten minutes of waking at 3 s each and a midnight of 15 s, the rest quick.
        let mut day = vec![seconds(0.03); 1440];
        day[360..370].fill(seconds(3.0));
        day[1439] = seconds(15.0);
        let mut host = Host::uneven(SPEEDS[0], day);
        let words = host.words(seconds(2700.0));
        assert_eq!(host.pace.dropped(), Duration::ZERO);
        // Three days and each slow stretch of them made up for by the end.
        assert!(host.lived >= 3 * 1440 - 3, "{}", host.lived);
        let words: Vec<Keeping> = words.iter().map(|(word, _)| *word).collect();
        let each = [Keeping::Pace, Keeping::Behind, Keeping::CatchingUp];
        // The last midnight may be under way when the time is up.
        assert!((16..=20).contains(&words.len()), "{words:?}");
        for (word, expected) in words.iter().zip(each.iter().cycle()) {
            assert_eq!(word, expected, "{words:?}");
        }
    }

    #[test]
    fn uneven_minutes_that_fit_the_pace_together_keep_it() {
        // Every second or every tenth minute is slower than the pace, by as much as eight times;
        // together they take from a fifth of the time there is to nearly all of it.
        let every = |n: usize, slow: f64, quick: f64| {
            let mut costs = vec![seconds(quick); n];
            costs[0] = seconds(slow);
            costs
        };
        for (speed, costs) in [
            (96.0, every(2, 0.9, 0.05)),
            (96.0, every(10, 1.5, 0.1)),
            (288.0, every(2, 0.31, 0.02)),
            (288.0, every(10, 1.2, 0.02)),
            (960.0, every(2, 0.09, 0.006)),
            (960.0, every(10, 0.5, 0.01)),
        ] {
            let what = format!("{speed}: {costs:?}");
            let mut host = Host::uneven(speed, costs);
            let words = host.words(seconds(1200.0));
            assert!(
                matches!(words[..], [(Keeping::Pace, _)]),
                "{what} {words:?}"
            );
            assert!(host.most_owed <= KEEPING_PACE, "{what}");
            assert_eq!(host.pace.dropped(), Duration::ZERO, "{what}");
            let share = host.lived as f64 * MINUTE / host.now.as_secs_f64() / host.speed;
            assert!((share - 1.0).abs() < 0.005, "{what}: {share}");
            // Never further ahead than one burst and what living may earn.
            let earned = EARNED_OVER.as_secs_f64() * MAX_REPAY * host.speed;
            assert!(host.ahead <= host.burst() + earned + 1e-6, "{what}");
        }
    }

    #[test]
    fn time_spent_living_earns_minutes_one_at_a_time() {
        let mut pace = Pace::new(Some(96.0));
        pace.pass_living(seconds(5.0));
        // A minute allowed, and two seconds' worth at 1.25 earned: four minutes.
        for _ in 0..5 {
            assert_eq!(pace.pay(false), MINUTE);
        }
        assert_eq!(pace.pay(false), 0.0);
        // Waiting earns nothing beyond a minute, and a pause forgets what was earned.
        pace.pass(seconds(5.0));
        assert_eq!((pace.pay(false), pace.pay(false)), (MINUTE, 0.0));
        pace.pass_living(seconds(5.0));
        pace.set_paused(true);
        pace.set_paused(false);
        pace.pass(seconds(5.0));
        assert_eq!((pace.pay(false), pace.pay(false)), (MINUTE, 0.0));
    }

    #[test]
    fn what_is_owed_over_half_a_minute_is_dropped_and_counted() {
        let mut pace = Pace::new(Some(96.0));
        pace.pass(seconds(60.0));
        assert_eq!(pace.owed(), MAX_OWED);
        assert_eq!(pace.dropped(), seconds(30.0));
        assert_eq!(pace.keeping(), Some(Keeping::Behind));
        pace.pass(seconds(1.0));
        assert_eq!(pace.owed(), MAX_OWED);
        assert_eq!(pace.dropped(), seconds(31.0));
        // Neither a pause nor another speed forgets that it was.
        pace.set_paused(true);
        pace.set_speed(Some(288.0));
        pace.set_paused(false);
        assert_eq!(pace.owed(), Duration::ZERO);
        assert_eq!(pace.dropped(), seconds(31.0));
        assert_eq!(pace.keeping(), Some(Keeping::Pace));
    }

    #[test]
    fn a_world_far_too_slow_owes_the_most_and_no_more() {
        let mut host = Host::new(96.0, 0.2);
        host.run(seconds(600.0));
        assert!(host.most_owed <= MAX_OWED);
        assert!(host.pace.owed() > seconds(28.0));
        // What passed was paid, is owed, or was dropped.
        let accounted =
            host.paid / host.speed + (host.pace.owed() + host.pace.dropped()).as_secs_f64();
        assert!((accounted - host.now.as_secs_f64()).abs() < 1e-3);
    }

    #[test]
    fn a_minute_paid_for_and_unlived_stops_the_pay() {
        let mut pace = Pace::new(Some(96.0));
        pace.pass(seconds(5.0));
        assert_eq!(pace.pay(false), MINUTE);
        pace.pass(seconds(5.0));
        assert_eq!(pace.pay(true), 0.0);
        assert!(pace.owed() > seconds(9.0));
        assert_eq!(pace.pay(false), MINUTE);
        // A minute's worth at once and no more, however long it had waited.
        assert_eq!(pace.pay(false), 0.0);
    }

    #[test]
    fn a_pause_or_a_new_speed_clears_what_is_owed() {
        let running = || {
            let mut host = Host::new(96.0, 20.0);
            host.run(seconds(20.0));
            host.pass(seconds(10.0));
            assert!(host.pace.owed() >= seconds(10.0));
            assert!(host.pace.achieved_speed().is_some());
            host.pace
        };
        let mut pace = running();
        pace.set_speed(Some(96.0));
        assert!(
            pace.owed() >= seconds(10.0),
            "the same speed is not a new one"
        );
        pace.set_paused(false);
        assert!(
            pace.owed() >= seconds(10.0),
            "nor is a clock that runs started"
        );

        pace.set_paused(true);
        assert_eq!(pace.owed(), Duration::ZERO);
        assert_eq!((pace.achieved_speed(), pace.keeping()), (None, None));
        pace.pass(seconds(100.0));
        pace.lived(3);
        assert_eq!(pace.pay(false), 0.0);
        pace.set_paused(false);
        assert_eq!(pace.owed(), Duration::ZERO, "no time passes in a pause");
        assert_eq!(pace.pay(false), 0.0);
        assert_eq!(pace.achieved_speed(), None);
        assert_eq!(pace.keeping(), Some(Keeping::Pace));

        let mut pace = running();
        pace.set_speed(Some(288.0));
        assert_eq!(pace.owed(), Duration::ZERO);
        assert_eq!(pace.pay(false), 0.0);
        assert_eq!(pace.achieved_speed(), None);
        assert_eq!(pace.dropped(), Duration::ZERO);
    }

    #[test]
    fn other_than_detailed_speeds_have_no_account() {
        for speed in [
            None,
            Some(f32::INFINITY),
            Some(f32::NAN),
            Some(0.0),
            Some(-1.0),
        ] {
            let mut pace = Pace::new(speed);
            pace.pass(seconds(100.0));
            pace.lived(1440);
            pace.pass(seconds(100.0));
            pace.lived(1440);
            assert_eq!(pace.pay(false), 0.0);
            assert_eq!(pace.owed(), Duration::ZERO);
            assert_eq!(pace.dropped(), Duration::ZERO);
            assert_eq!((pace.achieved_speed(), pace.keeping()), (None, None));
        }
    }

    #[test]
    fn the_achieved_speed_falls_while_nothing_is_lived() {
        let mut host = Host::new(96.0, 20.0);
        host.run(seconds(20.0));
        let before = host.pace.achieved_speed().expect("minutes were lived");
        host.pass(seconds(10.0));
        let after = host.pace.achieved_speed().expect("minutes were lived");
        assert!(after < 0.6 * before, "{after} against {before}");
    }

    #[test]
    fn the_words_are_plain() {
        assert_eq!(Keeping::Pace.word(), "keeping pace");
        assert_eq!(Keeping::CatchingUp.word(), "catching up");
        assert_eq!(Keeping::Behind.word(), "behind");
    }
}
