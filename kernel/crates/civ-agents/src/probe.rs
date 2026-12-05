//! SCRATCH, never merge: wall-time accumulators for profiling a household day (plan §8 35,
//! eighth item). One thread lives the day, so thread-local cells suffice.

use std::cell::RefCell;
use std::collections::HashSet;
use std::time::Instant;

/// Slots, by name.
pub const NAMES: [&str; 24] = [
    "household day",             // 0
    "planning (plan_day)",       // 1
    "  site_for",                // 2
    "    find_site (searched)",  // 3
    "  home_plan",               // 4
    "    home_ground search",    // 5
    "  walking_field_of",        // 6
    "    travel_field (new)",    // 7
    "    day's facts refreshed", // 8
    "  route misses (planning)", // 9
    "  candidates",              // 10
    "    pick_place",            // 11
    "  index_fields+hired",      // 12
    "enact",                     // 13
    "  route misses (applying)", // 14
    "route misses asked y'day",  // 15
    "landmarks built",           // 16
    "eat",                       // 17
    "after households",          // 18
    "find_site, midnight would stand", // 19
    "  home_plan: home_ground kept",   // 20
    "  site_today",                    // 21
    "  first_home_plan",               // 22
    "route misses asked any day before", // 23
];

#[derive(Default)]
struct State {
    secs: [f64; 24],
    count: [u64; 24],
    yesterday: HashSet<(u32, u32)>,
    today: HashSet<(u32, u32)>,
    before: HashSet<(u32, u32)>,
    on: bool,
    midnight_inputs: std::collections::HashMap<u64, u64>,
}

thread_local! {
    static S: RefCell<State> = RefCell::new(State::default());
}

/// Whether the household day is being lived (timers count only then).
pub fn set_on(on: bool) {
    S.with(|s| s.borrow_mut().on = on);
}

pub fn on() -> bool {
    S.with(|s| s.borrow().on)
}

/// A timer for slot `i`, counted when dropped, if the household day is being lived.
pub struct T(usize, Instant, bool);

impl Drop for T {
    fn drop(&mut self) {
        if self.2 {
            let e = self.1.elapsed().as_secs_f64();
            S.with(|s| {
                let mut s = s.borrow_mut();
                s.secs[self.0] += e;
                s.count[self.0] += 1;
            });
        }
    }
}

pub fn t(i: usize) -> T {
    // The travel field's new field and day's facts (7, 8) are counted whenever they are made:
    // the day's first use comes before the household day.
    T(i, Instant::now(), on() || i == 7 || i == 8)
}

/// Adds `secs` to slot `i` (when on).
pub fn add(i: usize, secs: f64) {
    S.with(|s| {
        let mut s = s.borrow_mut();
        if s.on {
            s.secs[i] += secs;
            s.count[i] += 1;
        }
    });
}

/// A new household day: today's route pairs become yesterday's.
pub fn new_day() {
    S.with(|s| {
        let mut s = s.borrow_mut();
        let today = std::mem::take(&mut s.today);
        s.before.extend(today.iter().copied());
        s.yesterday = today;
        s.midnight_inputs.clear();
    });
}

/// Notes a route pair asked for today; whether it was asked yesterday, and on any day before.
pub fn route_asked(key: (u32, u32)) -> (bool, bool) {
    S.with(|s| {
        let mut s = s.borrow_mut();
        if !s.on {
            return (false, false);
        }
        s.today.insert(key);
        (s.yesterday.contains(&key), s.before.contains(&key))
    })
}

pub fn set_midnight_input(hh: u64, inputs: u64) {
    S.with(|s| {
        s.borrow_mut().midnight_inputs.insert(hh, inputs);
    });
}

pub fn midnight_input(hh: u64) -> Option<u64> {
    S.with(|s| s.borrow().midnight_inputs.get(&hh).copied())
}

/// The slots since the last take, and clears them.
pub fn take() -> ([f64; 24], [u64; 24]) {
    S.with(|s| {
        let mut s = s.borrow_mut();
        let out = (s.secs, s.count);
        s.secs = [0.0; 24];
        s.count = [0; 24];
        out
    })
}
