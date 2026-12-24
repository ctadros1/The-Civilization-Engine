//! Where a bench hears what the kernel has just done (live-scale slice L01).
//!
//! The kernel reads no clock and keeps no timings: it only names its steps as it ends them, to a
//! listener if one has been given. A bench gives one that reads its own clock; every other
//! program gives none, and a step's end then costs one look at an empty cell. A listener is told
//! names and nothing else, and what it returns is nothing, so the world lives the same with one
//! and without.

use std::fmt::Debug;
use std::sync::OnceLock;

/// What hears the kernel's steps end, on the thread that lives them.
#[derive(Clone, Copy, Debug)]
pub struct Listener {
    /// A step has ended: everything since the last call of either kind was it.
    pub lap: fn(&'static str),
    /// One event has been lived: everything since the last call of either kind was it.
    pub event: fn(&dyn Debug),
}

static LISTENER: OnceLock<Listener> = OnceLock::new();

/// Gives the one listener this process will have. Returns whether it was taken: a second is not.
pub fn listen(listener: Listener) -> bool {
    LISTENER.set(listener).is_ok()
}

/// The step `name` has ended.
#[inline]
pub fn lap(name: &'static str) {
    if let Some(l) = LISTENER.get() {
        (l.lap)(name);
    }
}

/// The event `what` has been lived.
#[inline]
pub fn event(what: &dyn Debug) {
    if let Some(l) = LISTENER.get() {
        (l.event)(what);
    }
}
