//! SCRATCH, never merged (§8 36, seventh): wall time spent in a few code paths, for ADR-0029's
//! and ADR-0030's cost conditions. Off unless `TCE_COST_SPLIT` is set; it reads nothing the
//! world holds and writes nothing to it, so no digest moves. A path entered again inside itself
//! is counted once (its outermost call).

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// The paths timed.
pub const N: usize = 9;
/// Their names, in order.
pub const NAMES: [&str; N] = [
    "bottleneck walkers (schedule_pass, reach_bottleneck, forget_traffic)",
    "bottleneck carts (wait_at_narrows)",
    "field site (site_for, incl. find_site)",
    "  find_site alone",
    "field candidates (breakable_in_reach)",
    "building site (new_building)",
    "  via site_today (homes begun)",
    "  via a plan's forecast (plans.rs)",
    "  the search for ground, not kept (home_ground)",
];
/// Bottlenecks for walkers.
pub const WALK: usize = 0;
/// Carts meeting at narrows.
pub const CART: usize = 1;
/// `site_for`.
pub const FIELD: usize = 2;
/// `farm::find_site`.
pub const FIND: usize = 3;
/// `farm::breakable_in_reach`.
pub const BREAK: usize = 4;
/// `new_building`.
pub const BUILD: usize = 5;
/// `site_today`.
pub const TODAY: usize = 6;
/// A plan's forecast.
pub const PLANS: usize = 7;
/// `home_ground`'s search.
pub const SEARCH: usize = 8;

static NS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static CALLS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];

thread_local! {
    static DEPTH: [Cell<u32>; N] = [const { Cell::new(0) }; N];
}

/// Whether the split is on.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TCE_COST_SPLIT").is_some())
}

/// Times path `k` until dropped.
#[derive(Debug)]
pub struct Guard {
    k: usize,
    t: Option<Instant>,
    live: bool,
}

/// Starts timing path `k`.
pub fn time(k: usize) -> Guard {
    if !on() {
        return Guard {
            k,
            t: None,
            live: false,
        };
    }
    let outer = DEPTH.with(|d| {
        let n = d[k].get();
        d[k].set(n + 1);
        n == 0
    });
    Guard {
        k,
        t: outer.then(Instant::now),
        live: true,
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if !self.live {
            return;
        }
        if let Some(t) = self.t {
            NS[self.k].fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
            CALLS[self.k].fetch_add(1, Ordering::Relaxed);
        }
        DEPTH.with(|d| d[self.k].set(d[self.k].get() - 1));
    }
}

/// Each path's nanoseconds and outermost calls since the last take, reset.
pub fn take() -> [(u64, u64); N] {
    std::array::from_fn(|k| {
        (
            NS[k].swap(0, Ordering::Relaxed),
            CALLS[k].swap(0, Ordering::Relaxed),
        )
    })
}
