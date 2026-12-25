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
    /// A stretch inside a step begins ([`within`]).
    pub begins: fn(),
    /// The stretch begun last has ended, and this was it.
    pub ends: fn(&'static str),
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

/// A stretch inside a step, from [`within`] until it is dropped.
#[derive(Debug)]
#[must_use]
pub struct Within {
    name: &'static str,
    ends: Option<fn(&'static str)>,
}

/// The stretch `name` begins, inside whatever step it falls in, and ends where what is given back
/// is dropped: for work that many steps ask for, such as finding a way.
#[inline]
pub fn within(name: &'static str) -> Within {
    let ends = LISTENER.get().map(|l| {
        (l.begins)();
        l.ends
    });
    Within { name, ends }
}

impl Drop for Within {
    #[inline]
    fn drop(&mut self) {
        if let Some(ends) = self.ends {
            ends(self.name);
        }
    }
}
