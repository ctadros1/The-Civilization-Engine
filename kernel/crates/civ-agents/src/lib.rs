//! People (plan §4.1; ADR-0003).
//!
//! - [`params`]: what is authored about people and their activities (filled by `civ-content`).
//! - [`needs`]: closed-form need and body arithmetic (lazy needs).
//! - [`person`]: people, households, activities, trips.
//! - [`decide`]: scoring candidate activities and sampling one.
//! - [`farm`]: what a household plans to grow, and what its field work is worth.
//! - [`build`]: the hut a household designs, the ground it claims, and the work left on it.
//! - [`caution`]: what a settlement has seen of a technique's buildings, and how cautiously it builds.
//! - [`make`]: recipes and tools as arithmetic on a household's stores (ADR-0006).
//! - [`ledger`]: the channels goods move between households by, and trades (ADR-0006 §3).
//! - [`value`]: what goods cost a household in hours of its own work.
//! - [`market`]: a settlement's offers, trades, money and recorded demand (ADR-0006 §4).
//! - [`population`]: the tables and the event-driven activity engine.
//! - [`found`]: a founding band arriving and choosing its camp.
//! - [`history`]: person records, unions, decision receipts and the chronicle.
//! - [`demography`]: births, deaths and couples as pure rules, applied by the population daily.
//! - [`wealth`]: what households have, measured several ways, and how it spreads (ADR-0007 §4).
//! - [`ties`]: what people remember of one another, written by the acts they see (ADR-0014).
//! - [`standing`]: what a settlement's adults think of one another, summed monthly, and notables.
//! - [`crime`]: takings as the kernel's truth, what people believe of them, and what is owed.
//! - [`deliberation`]: a model choosing among a notable's moves, and its saved answers (ADR-0039).
//!
//! The engine authors the vocabulary, never the plot (plan §1): activities, needs and their
//! weights are content; what people do, and where, follows from their circumstances.

#![forbid(unsafe_code)]

pub mod agreements;
/// Diagnostic (scratch, never merged): ditch counters.
pub mod diag_scratch {
    use std::sync::atomic::{AtomicU64, Ordering};
    /// 0 begun, 1 finished, 2 work minutes that moved a ditch on (Detailed), 3 that did not
    /// (Detailed), 4 moved (household), 5 not moved (household), 6 dig hours x1000 of ditches
    /// begun, 7 household ditch reps morning, 8 afternoon, 9 evening, 10 reps whose plan saw
    /// left_h below one session's work, 11 member-parts choosing ditch, 12 Detailed ditch
    /// sessions begun, 13 household minutes of reps after the ditch was done, 14 reviews.
    pub static C: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];
    pub fn add(i: usize, n: u64) {
        C[i].fetch_add(n, Ordering::Relaxed);
    }
    pub fn reset() {
        for c in &C {
            c.store(0, Ordering::Relaxed);
        }
    }
    pub fn get(i: usize) -> u64 {
        C[i].load(Ordering::Relaxed)
    }
    /// Float accumulators: [k*4 + 0] count, +1 sum p (full set), +2 sum p (shared set), +3 sum
    /// sleep pressure; k = 0 Detailed decisions offering a ditch, 1 household morning, 2
    /// afternoon. Then 12.. sums of the ditch option's total and effort term by k (12+2k, 13+2k).
    pub static F: std::sync::Mutex<[f64; 24]> = std::sync::Mutex::new([0.0; 24]);
    pub fn addf(i: usize, x: f64) {
        if let Ok(mut f) = F.lock() {
            f[i] += x;
        }
    }
    pub fn getf(i: usize) -> f64 {
        F.lock().map_or(0.0, |f| f[i])
    }
    pub fn resetf() {
        if let Ok(mut f) = F.lock() {
            *f = [0.0; 24];
        }
    }
}
pub mod bridge;
pub mod build;
pub mod caution;
pub mod climb;
pub mod coin;
pub mod condition;
pub mod consignments;
pub mod contagion;
pub mod convergence;
pub mod count;
pub mod credit;
pub mod crime;
pub mod custody;
pub mod decide;
pub mod deliberation;
pub mod demography;
pub mod enclose;
pub mod faction;
pub mod farm;
pub mod fire;
pub mod firm;
pub mod floods;
pub mod fords;
pub mod forum;
pub mod found;
pub mod giving_up;
pub mod history;
pub mod ideology;
pub mod influence;
pub mod irrigation;
pub mod knowledge;
pub mod ledger;
pub mod letting;
pub mod levees;
pub mod make;
pub mod market;
pub mod needs;
pub mod norm;
pub mod notes;
pub mod opinion;
pub mod params;
pub mod person;
pub mod places;
pub mod polity;
pub mod population;
pub mod quake;
pub mod reports;
pub mod rules;
pub mod seats;
pub mod sickness;
pub mod standing;
pub mod structure;
pub mod style;
pub mod suspicion;
pub mod ties;
pub mod traffic;
pub mod travel;
pub mod uses;
pub mod value;
pub mod values;
pub mod views;
pub mod war;
pub mod wealth;
pub mod word;

pub use floods::{FloodEpisode, Floods, HighWater, StormDamage, StormEpisode};
pub use found::{
    Founded, MAX_FOUNDING_GROUPS, MAX_SPAWN_FAMILIES, Spawned, WAVE_KNOWN_M, found_band,
    found_bands, send_agitator, send_wave, spawn_families, spawn_family,
};
pub use history::{
    AgreementStep, Cause, ChronicleEvent, ChronicleKind, CoalitionStep, Conveyance, CrossingStep,
    FloodStep, Moved, Origin, OutbreakStep, PersonRecord, Reason, Receipt, ResidenceWhy, RoadStep,
    Scored, SewerStep, Span, Stay, StormStep, TakenUp, Term, Union, WayStep, WellStep,
};
pub use ledger::Channel;
pub use needs::Sex;
pub use params::{ActivityDef, Behavior, Catalog, PeopleParams, RecipeDef, SkillDef};
pub use person::{
    Activity, FloodLoss, FloodMemory, Household, KnownPatch, Load, Person, Repro, Step, Target,
    Traits, Trip,
};
pub use population::{
    AgentEvent, Approximations, Ctx, DayBlock, FieldHire, HireOutcome, HireTally, Population,
    TimeUse, WaterDraws,
};
