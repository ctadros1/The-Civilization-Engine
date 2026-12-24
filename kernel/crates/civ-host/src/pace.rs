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
//! - Nothing is paid while a minute already paid for is unlived: a slow world owes, and does not
//!   gather minutes it has begun.
//! - A pause or a new speed clears what is owed.
//!
//! **Detailed speeds only** (1x to 10x). At the paced Accelerated speeds the kernel lives a day in
//! chunks, one a tick, once the day's time has come, and throws away what is paid meanwhile, so at
//! 600x even an empty world would be called behind and always owe the most there is; at Max the
//! speed is infinite, so neither a debt nor a share of it means anything. There, tell [`Pace`]
//! that no Detailed speed is chosen: it then keeps no account, pays nothing, and has no word.
//!
//! Pure: it reads no clock and does no work; whoever uses it says how much real time has passed.
//! **Nothing uses it yet**: the engine still credits at most 250 ms a tick and drops the rest
//! unsaid (`docs/briefs/live-scale-slices.md`, L02).
//!
//! In use, each time round: [`Pace::pass`] the real time since the last call; [`Pace::pay`], and
//! live for a while; [`Pace::pass`] again and [`Pace::lived`] with the whole minutes lived. While
//! minutes paid for are unlived, go round again at once: waiting out a tick would slow a slow
//! world further.

use std::collections::VecDeque;
use std::time::Duration;

/// The most real time ever owed.
pub const MAX_OWED: Duration = Duration::from_secs(30);
/// The most a world is paid, as a multiple of the chosen speed.
pub const MAX_REPAY: f64 = 1.25;
/// Owing no more than this is keeping pace: the target for an ordinary day at 1x
/// (`docs/briefs/live-scale-slices.md`, "Targets").
pub const KEEPING_PACE: Duration = Duration::from_secs(2);
/// The real time an achieved speed is measured over, where minutes come that often.
pub const ACHIEVED_OVER: Duration = Duration::from_secs(10);

/// Real time the right to be paid adds up over at least, whatever the speed.
const BURST: Duration = Duration::from_millis(250);
/// Simulated seconds in a minute, the least a world lives.
const MINUTE: f64 = 60.0;

/// Whether the world keeps up with the speed chosen for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// It owes no more than [`KEEPING_PACE`].
    Pace,
    /// It owes more, and lives faster than the chosen speed to repay it.
    CatchingUp,
    /// It owes more and does not repay it, or time was dropped within [`ACHIEVED_OVER`].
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
    /// Simulated seconds that may be paid now without going over [`MAX_REPAY`].
    allowed: f64,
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
        let Some(speed) = self.running() else {
            return;
        };
        self.passed += real;
        let seconds = real.as_secs_f64();
        let most_allowed = (BURST.as_secs_f64() * MAX_REPAY * speed).max(MINUTE);
        self.allowed = (self.allowed + seconds * MAX_REPAY * speed).min(most_allowed);
        self.owed += seconds * speed;
        let most_owed = MAX_OWED.as_secs_f64() * speed;
        if self.owed > most_owed {
            self.dropped += Duration::from_secs_f64((self.owed - most_owed) / speed);
            self.dropped_at = Some(self.passed);
            self.owed = most_owed;
        }
    }

    /// The simulated seconds to give the world now: what it is owed, as fast as [`MAX_REPAY`]
    /// lets it be repaid. Nothing while it has minutes `unlived` that were paid for before.
    pub fn pay(&mut self, unlived: bool) -> f64 {
        if unlived || self.running().is_none() {
            return 0.0;
        }
        let paid = self.owed.min(self.allowed);
        self.owed -= paid;
        self.allowed -= paid;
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

    /// Whether the world keeps up. None while paused or when no Detailed speed is chosen.
    pub fn keeping(&self) -> Option<Keeping> {
        let speed = self.running()?;
        let dropped_lately = self
            .dropped_at
            .is_some_and(|at| self.passed - at < ACHIEVED_OVER);
        Some(if dropped_lately {
            Keeping::Behind
        } else if self.owed() <= KEEPING_PACE {
            Keeping::Pace
        } else if self.achieved_speed().is_some_and(|a| a > speed) {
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

    /// A made-up host and world in virtual time: each minute takes `cost` to live, in slices of at
    /// most [`SLICE`], and the host waits for the next tick only when it has no minute to live.
    struct Host {
        pace: Pace,
        speed: f64,
        cost: Duration,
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
            let cost = seconds(MINUTE / f64::from(speed) / share);
            Host {
                pace: Pace::new(Some(speed)),
                speed: f64::from(speed),
                cost,
                now: Duration::ZERO,
                carry: 0.0,
                unlived: 0,
                left: cost,
                paid: 0.0,
                lived: 0,
                ahead: 0.0,
                lowest: 0.0,
                most_owed: Duration::ZERO,
            }
        }

        fn pass(&mut self, real: Duration) {
            self.now += real;
            self.pace.pass(real);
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
                self.pass(step);
                if self.left.is_zero() {
                    self.left = self.cost;
                    self.unlived -= 1;
                    self.lived += 1;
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
            let mut words = vec![Keeping::Behind];
            while host.pace.owed() > KEEPING_PACE {
                host.round();
                let real = (host.now - since).as_secs_f64();
                let most = MAX_REPAY * host.speed * real + host.burst() + 1e-6;
                assert!(host.paid - paid <= most);
                assert!((host.lived - lived) as f64 * MINUTE <= most + MINUTE);
                let word = host.pace.keeping().expect("running");
                if words.last() != Some(&word) {
                    words.push(word);
                }
                assert!(host.now - since < seconds(100.0), "it is repaid");
            }
            // 18 s at a quarter of a second each: 72 s, less the minute it may begin with.
            let took = host.now - since;
            assert!(took > seconds(68.0) && took < seconds(74.0), "{took:?}");
            assert_eq!(words, [Keeping::Behind, Keeping::CatchingUp, Keeping::Pace]);
            assert_eq!(host.pace.dropped(), Duration::ZERO);
            assert!(host.ahead <= host.burst() + 1e-6);
            // Every second of the hold was lived in the end.
            host.run(seconds(30.0));
            let accounted = host.paid / host.speed + host.pace.owed().as_secs_f64();
            assert!((accounted - host.now.as_secs_f64()).abs() < 1e-6);
        }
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
