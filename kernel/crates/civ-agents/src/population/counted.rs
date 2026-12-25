//! Work counted, for the tests that hold a cost to what it should grow with (live-scale slices L05b
//! and L06.1): how often a household's costs are worked out, and how many buildings and
//! households are looked at for one household. Counted on each thread where debug checks are on, as
//! the kernel's tests run; elsewhere nothing is counted and nothing is spent.

/// What this thread has counted so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// Times what a household's goods cost it was worked out.
    pub own_costs: u64,
    /// Times a household's buildings were asked for, and buildings looked at for it.
    pub homes_asked: u64,
    pub buildings: u64,
    /// Places found that were told of, and households looked at to find who hears.
    pub tellings: u64,
    pub told: u64,
}

#[cfg(debug_assertions)]
thread_local! {
    static COUNTED: std::cell::Cell<Counted> = const {
        std::cell::Cell::new(Counted {
            own_costs: 0,
            homes_asked: 0,
            buildings: 0,
            tellings: 0,
            told: 0,
        })
    };
}

#[inline]
#[cfg_attr(not(debug_assertions), allow(unused_variables))]
fn count(add: impl FnOnce(&mut Counted)) {
    #[cfg(debug_assertions)]
    COUNTED.with(|c| {
        let mut now = c.get();
        add(&mut now);
        c.set(now);
    });
}

/// A household's costs are worked out.
#[inline]
pub(super) fn own_costs() {
    count(|c| c.own_costs += 1);
}

/// `n` buildings are looked at for a household's own.
#[inline]
pub(super) fn buildings(n: usize) {
    count(|c| {
        c.homes_asked += 1;
        c.buildings += n as u64;
    });
}

/// A place found is told of.
#[inline]
pub(super) fn telling() {
    count(|c| c.tellings += 1);
}

/// `n` households are looked at for those to be told of a place found.
#[inline]
pub(super) fn told(n: usize) {
    count(|c| c.told += n as u64);
}

/// What this thread has counted so far: nought of each where debug checks are off.
pub fn so_far() -> Counted {
    #[cfg(debug_assertions)]
    return COUNTED.with(std::cell::Cell::get);
    #[cfg(not(debug_assertions))]
    Counted::default()
}

/// Puts the count back to `then`: a debug check's own work is not counted.
#[cfg(debug_assertions)]
pub(super) fn put_back(then: Counted) {
    COUNTED.with(|c| c.set(then));
}
