//! The sanity dashboard (plan §4.7, M3c slice T): five river-valley worlds lived fifty years and
//! graded against fixed thresholds, with no statistical inference.
//!
//! Each world lives its first month by the minute, as the smoke's does (its checks need it), then
//! a day at a time at Max (ADR-0011). Every year's end makes the checks every long run makes
//! ([`smoke::LongRun`]); any that fails fails the dashboard. At the end the rows of §4.7 that apply
//! at M3c are graded:
//!
//! - **Population:** at least [`KEEPING_WORLDS`] of the five keep [`KEEP`] people at the end, and
//!   no band ever grows past `max(3, 1.05^y)` times its founders by the end of year `y`.
//! - **Food prices:** in every world with harvests enough to judge, food stocks rose after a
//!   harvest at least once and grain was asked more for before the harvest than after
//!   ([`crate::economy`]).
//! - **Wealth Gini:** the median Gini of goods over years 26–50 of each settlement still lived in
//!   by [`KEEP`]: green within 0.3–0.75; amber from 0.1, as hoe farmers with land to spare may be
//!   (§9, 2026-10-05); red beyond.
//! - **Firm sizes:** in every world with workshops enough to judge, the mean of their lifetime
//!   hours above the median.
//! - **Structural failures:** failures of buildings lived in, per 1,000 years they stood lived
//!   in, at most [`MAX_FAILURES_PER_1000`]. Those of buildings nobody lives in are counted apart.
//! - **Regimes** (M4c slice AJ): whether two worlds' polities ended under labels that differ in
//!   who may decide or who leads, by the label's principal name, which its reasons name (the M4
//!   observer brief: "differ" only where the why names a structural difference). Fewer than two is
//!   amber, reported and never forced; the classifier does not read the property regime.
//! - **Crime and poverty** (M4b slice AD): over all the worlds' attempts to take, where each
//!   taker's household stood among its settlement's by food when they came, graded by direction
//!   only: more of their neighbours held more than held less, once there are [`MIN_ATTEMPTS`].
//!   Takings, those seen and those brought as cases (recorded crime, which is not crime: research
//!   12-04 §4.B) are shown beside the attempts and not graded.
//!
//! The rest of §4.7 is grey, each with its reason, and never counts as a pass. Five worlds and fifty
//! years are fixed, so the dashboard cannot grow into a campaign, and a failing run is not rerun
//! until it passes (research 16-03 §4.7). Nothing here steers a world.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_YEAR;
use civ_schema::SAVE_EXTENSION;
use civ_sim::{NewWorld, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};
use serde::{Deserialize, Serialize};

use crate::economy::Grade;
use crate::smoke::{self, LongRun};

/// The landscape the worlds are made from.
pub const PRESET: &str = "core:worldgen/river_valley";
/// Worlds: seeds 1 to 5.
pub const WORLDS: u64 = 5;
/// Years each world lives after its first month.
pub const YEARS: u32 = 50;
/// People a world must keep at the end to count as keeping its band.
pub const KEEP: usize = smoke::MIN_ALIVE;
/// Worlds of the five that must keep their bands.
pub const KEEPING_WORLDS: usize = 3;
/// Growth allowed by the end of year `y`, as a multiple of the founders: the larger of this and
/// [`GROWTH_RATE`] to the power `y` (tuning; research 05-06 §5.2, and 05-01's Hutterites, whose
/// 4.15 % a year was exceptional).
pub const GROWTH_FLOOR: f64 = 3.0;
/// See [`GROWTH_FLOOR`].
pub const GROWTH_RATE: f64 = 1.05;
/// The calendar years whose Gini of goods is judged, by their median (the world's first is 1).
pub const GINI_YEARS: (i64, i64) = (26, 50);
/// Least years of that window a settlement must be lived in by [`KEEP`] for its Gini to count
/// (tuning).
pub const GINI_MIN_YEARS: usize = 5;
/// The Gini of goods expected of farming communities (plan §4.7).
pub const GINI_BAND: (f64, f64) = (0.3, 0.75);
/// Below this the Gini is no longer what hoe farmers with land to spare may show, but more likely
/// a fault in sharing (§9, 2026-10-05; tuning: the research gives no floor).
pub const GINI_FLOOR: f64 = 0.1;
/// Most failures of buildings lived in, per 1,000 years they stood lived in (research 11-06
/// §2.4's top scenario, one, doubled to allow for chance: tuning).
pub const MAX_FAILURES_PER_1000: f64 = 2.0;
/// Least attempts to take, all worlds together, for the crime row to be graded (tuning: at 30,
/// a mean share of one half has a standard error of about 0.05).
pub const MIN_ATTEMPTS: u32 = 30;

/// Moves between settlements per 100 residents a year outside which the moves row is amber: the
/// sensitivity range 05-06 §5.4 proposes around its starting point of 2. A design choice of the
/// report's, an output benchmark and not a quota, so the row is never red.
pub const MOVES_BAND: (f64, f64) = (0.5, 10.0);

/// What to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DashboardOptions {
    /// Cells per side of each world.
    pub size: u32,
    /// Years each world lives after its first month: [`YEARS`] for the dashboard itself, fewer
    /// only for a quick look, which grades the rows over what it saw.
    pub years: u32,
    /// Founding groups each world is made with, each a band of the content's default size placed
    /// together with the others (ADR-0018 §6): [`GROUPS`] from M5a; 1 is the dashboard of M3c to
    /// M4.
    pub groups: u32,
    /// Live only the world of this seed, as the whole dashboard lives it, and grade nothing:
    /// [`combine`] grades the worlds' reports together. `None` lives all [`WORLDS`].
    pub only: Option<u64>,
    /// Make the worlds with this identity rather than a fresh one each. An identity orders the
    /// events of an instant, so only the same seed, build and identity live the same world again:
    /// with `only` and the identity a world's line printed, that world lives again exactly.
    pub identity: Option<[u8; 16]>,
    /// With kept saves, also keep one at the end of every year from this one, to read a world's
    /// last years closely. `None` keeps only every tenth year's.
    pub keep_from: Option<u32>,
}

/// How the worlds advance, as a report says it.
pub const MODE: &str = "the first month Detailed, then Accelerated at Max";

/// Founding groups a dashboard world is made with (M5a slice AK).
pub const GROUPS: u32 = 2;

/// A graded check and what was seen, in words.
pub type Seen = (Grade, String);

/// Reads an optional field of a world's report that must be there, `null` standing for none.
/// `serde` would otherwise read a missing one as none too, and a row whose figure is missing is not
/// graded, so a report written by a build without the field could pass where it had failed.
pub(crate) fn present<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(d)
}

/// One world's run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WorldRun {
    /// Seed.
    pub seed: u64,
    /// The identity it was made with, in hex (`--identity` makes it again); empty when it was
    /// never made.
    pub identity: String,
    /// The property regime it lived under.
    pub regime: String,
    /// Seconds to make and live it.
    pub seconds: f64,
    /// The founding band.
    pub founders: usize,
    /// People at the end of each year, from the first.
    pub people: Vec<usize>,
    /// Each calendar year's Gini of goods of its largest settlement, with that settlement's
    /// people (the year the world began is 1).
    pub gini: Vec<(i64, f64, u32)>,
    /// Months buildings lived in stood.
    pub lived_building_months: u64,
    /// Failures of buildings lived in.
    pub lived_failures: u32,
    /// What gave way in buildings lived in, in the chronicle's words, by calendar year.
    pub lived_failed: Vec<(i64, String)>,
    /// Failures of buildings nobody lived in.
    pub empty_failures: u32,
    /// Food stocks after the harvest, as graded.
    #[serde(deserialize_with = "present")]
    pub stocks: Option<Seen>,
    /// Grain asked before the harvest against after, as graded.
    #[serde(deserialize_with = "present")]
    pub asks: Option<Seen>,
    /// How the workshops' sizes spread, as graded.
    #[serde(deserialize_with = "present")]
    pub workshops: Option<Seen>,
    /// The checks it failed.
    pub failures: Vec<String>,
    /// How its band ended, if it fell below [`KEEP`].
    #[serde(deserialize_with = "present")]
    pub ended: Option<String>,
    /// The saves kept at each tenth year's end.
    pub saves: Vec<PathBuf>,
    /// What each settlement's polity would be called at the end, with what qualifies it
    /// (ADR-0013 §6).
    pub labels: Vec<String>,
    /// Each polity's regime at the end, by its label's principal name without the person it names
    /// ("Council community — led by its proposer"), with the reason its body is what it is.
    pub regimes: Vec<(String, String)>,
    /// The same at each tenth year's end: (year, each polity's principal name).
    pub regimes_by_decade: Vec<(u32, Vec<String>)>,
    /// Its attempts to take, by where the taker's household stood by food.
    pub crime: CrimeSeen,
    /// Its cases and challenges, how each closed and by whom (M7b slice BU).
    pub justice: JusticeSeen,
    /// Each settlement at the end: its name and its residents (ADR-0018).
    pub settlements: Vec<(String, u32)>,
    /// Where a settlement's accounts did not balance in some year (ADR-0018 §3's hard check).
    pub accounting: Vec<String>,
    /// Its settlements' accounts over the run, summed.
    pub moves: smoke::Moves,
    /// Visits between its settlements over the run, the hours visitors spent at the hearths they
    /// went to, and marriages between them (M5a slice AM).
    pub contacts: (u32, f64, u32),
    /// Its travel over the run, all settlements together (M8b slice CR, first part).
    pub travel: TravelSeen,
    /// Its land at the end: densities, what was paid for ground, plans' shares and reckoned
    /// values (M8c slice CX).
    pub land: LandSeen,
    /// People who came to live in another of its settlements over the run, by why (slice AN).
    pub between: Between,
    /// Each pair of its settlements, by name, as the price convergence row judges it (M5b slice
    /// AQ, ADR-0019 §7).
    pub trade: Vec<(String, String, crate::trade::PairSeen)>,
    /// Each pair of its settlements, by name, with what crossed each way and the contact that
    /// could carry it (M5b slice AR).
    pub neighbours: Vec<(String, String, crate::crossings::PairSeen)>,
    /// Where it drew its water over the run, its wells at the end and what its people used a day
    /// (M6a slice AY).
    pub water: WaterSeen,
    /// The fires it saw, against the households that kept fires (M6b slice BD).
    pub fires: FiresSeen,
    /// Its infections over the run, and how each outbreak's cases sat against its sources (M6a
    /// slice BB).
    pub epidemics: EpidemicsSeen,
    /// The floods and storms it saw (M6b slice BF).
    pub floods: FloodsSeen,
    /// The observer's shakings and what they did (M8d slice DA).
    pub shaking: ShakingSeen,
    /// The harvest's margins over the run: reaping hired, grain gleaned, fuel traded and the
    /// stubble laws (§8 18, first).
    pub margins: MarginsSeen,
    /// Meals eaten by a hearth lit only for them over the run (ADR-0033 §1, amended 2026-12-16):
    /// reported, never graded.
    pub hearths: HearthsSeen,
    /// Its ovens and the hearth's keep over the run (`docs/briefs/cooking-fuel.md` §3.6 (a)):
    /// reported, never graded.
    pub ovens: OvensSeen,
    /// Boats and carts left behind over the run (the vehicle-inheritance brief's A6 counter):
    /// reported, never graded.
    pub vehicles_left: VehiclesLeftSeen,
    /// The sewage-farm probe over the run (the sewage-farm brief's D6 probe): reported, never
    /// graded.
    pub handled: HandledSeen,
    /// What households that gave up did over the run (plan §8 29, fifth item): reported, never
    /// graded.
    pub giving_up: GivingUpSeen,
    /// Its births, deaths and the ages they came at over the run (plan §8 32, second item):
    /// reported, never graded.
    pub vitals: VitalsSeen,
    /// Crossings wanted at the end, across water no walk crosses (the ferry brief, stage 1):
    /// reported, never graded.
    pub wanted: WantedSeen,
    /// Ferrying one's own across over the run (the ferry brief §7.12): reported, never graded.
    pub ferry: FerrySeen,
}

/// What a world's households did with their own boats across the water over its run (the ferry
/// brief §7.12, stage 2): reported, never graded.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FerrySeen {
    /// Boats made and standing at the end.
    pub boats: u32,
    /// Crossings made, each way one; options left out for a boat another member held; crossings
    /// found impossible on arrival; crossings found closed on a holder across.
    pub crossings: u32,
    pub held_dropped: u32,
    pub no_boat: u32,
    pub closed_on_holder: u32,
    /// Person-days across of stays ended, and people across at the end.
    pub days_across: f64,
    pub across_now: u32,
}

impl FerrySeen {
    /// What world `sim` lived.
    pub fn of(sim: &Sim) -> FerrySeen {
        let pop = sim.people();
        let mut out = FerrySeen {
            boats: sim.land().boats.list.iter().filter(|b| b.made()).count() as u32,
            ..FerrySeen::default()
        };
        for y in pop.travel.years.values() {
            out.crossings += y.ferry.crossings;
            out.held_dropped += y.ferry.held_dropped;
            out.no_boat += y.ferry.no_boat;
            out.closed_on_holder += y.ferry.closed_on_holder;
            out.days_across += y.ferry.across_minutes / 1440.0;
        }
        out.across_now = pop
            .people
            .iter()
            .filter(|(_, p)| p.across.is_some())
            .count() as u32;
        out
    }

    /// In words, for the row.
    pub fn words(&self) -> String {
        format!(
            "{} boats, {} crossings, {} options left out for a boat another member held, {} \
             crossings found no boat, {} closed on a holder across, {:.1} person-days across \
             ended, {} across now",
            self.boats,
            self.crossings,
            self.held_dropped,
            self.no_boat,
            self.closed_on_holder,
            self.days_across,
            self.across_now
        )
    }
}

/// What a world's households held of crossings wanted at its end (the ferry brief, stage 1,
/// §6.2): options dropped for want of a walk across a river nobody wades, counted at the near
/// bank and fading. Reported, never graded (the owner's decision 6 keeps new acceptance rules
/// apart).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WantedSeen {
    /// Households and settlements holding any.
    pub households: u32,
    pub settlements: u32,
    /// Days wanted and the hours of their own work those options were worth, faded, all
    /// together.
    pub wants: f64,
    pub hours: f64,
    /// Days wanted by kind, in [`civ_agents::wants::WantKind::ALL`]'s order.
    pub by_kind: Vec<(String, f64)>,
    /// The busiest near banks, most wanted first (at most three): the settlement most of its
    /// wants came from, the bank's cell column and row, and the days wanted there.
    pub banks: Vec<(String, u32, u32, f64)>,
}

impl WantedSeen {
    /// What world `sim`'s households hold now.
    pub fn of(sim: &Sim) -> WantedSeen {
        let pop = sim.people();
        let half = sim.rules().people.places.use_half_life_days;
        let day = sim.now().day_index();
        let wants = pop.wants();
        let mut out = WantedSeen::default();
        let mut settlements = std::collections::BTreeSet::new();
        let mut kinds = vec![0.0f64; civ_agents::wants::WantKind::ALL.len()];
        // By bank: days wanted, and by settlement.
        let mut banks: BTreeMap<u32, BTreeMap<Option<PermanentId>, f64>> = BTreeMap::new();
        for &h in wants.households.keys() {
            out.households += 1;
            let settlement = pop.household(h).and_then(|x| x.settlement);
            if let Some(s) = settlement {
                settlements.insert(s);
            }
            for w in wants.held(h, day, half) {
                out.wants += f64::from(w.wants);
                out.hours += f64::from(w.hours);
                kinds[usize::from(w.kind.code())] += f64::from(w.wants);
                *banks
                    .entry(w.bank)
                    .or_default()
                    .entry(settlement)
                    .or_default() += f64::from(w.wants);
            }
        }
        out.settlements = settlements.len() as u32;
        out.by_kind = civ_agents::wants::WantKind::ALL
            .iter()
            .zip(kinds)
            .map(|(k, n)| (k.word().to_owned(), n))
            .collect();
        let name = |s: Option<PermanentId>| {
            s.and_then(|s| sim.land().settlements.iter().find(|x| x.id == s))
                .map_or_else(|| "no settlement".to_owned(), |x| x.name.clone())
        };
        let width = sim.map().width;
        let mut list: Vec<(String, u32, u32, f64)> = banks
            .into_iter()
            .map(|(bank, by)| {
                let total: f64 = by.values().sum();
                let most = by
                    .iter()
                    .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0)))
                    .and_then(|(s, _)| *s);
                (name(most), bank % width, bank / width, total)
            })
            .collect();
        list.sort_by(|a, b| b.3.total_cmp(&a.3).then((a.1, a.2).cmp(&(b.1, b.2))));
        list.truncate(3);
        out.banks = list;
        out
    }

    /// In words, for the row.
    pub fn words(&self) -> String {
        if self.households == 0 {
            return "none held".to_owned();
        }
        let kinds: Vec<String> = self
            .by_kind
            .iter()
            .filter(|(_, n)| *n > 0.0)
            .map(|(k, n)| format!("{k} {n:.1}"))
            .collect();
        let banks: Vec<String> = self
            .banks
            .iter()
            .map(|(s, x, y, n)| format!("{s} at ({x},{y}) {n:.1}"))
            .collect();
        format!(
            "{} households of {} settlements hold {:.1} days wanted ({}), {:.0} hours; busiest \
             banks {}",
            self.households,
            self.settlements,
            self.wants,
            kinds.join(", "),
            self.hours,
            banks.join(", ")
        )
    }
}

/// A world's giving-up counts over its run (the brief's §6 metrics, never targeted): households
/// that reconsidered, those on their outlook alone, plans held by the day's bound, moves made,
/// households that left the map, and vehicles set to be pulled or driven and those that came.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GivingUpSeen {
    pub reconsidered: u64,
    pub on_outlook: u64,
    pub held_by_bound: u64,
    pub moved: u64,
    pub left_map: u64,
    pub vehicles_pulled: u64,
    pub vehicles_came: u64,
}

impl GivingUpSeen {
    /// What world `sim` has counted since it was made.
    pub fn of(sim: &Sim) -> GivingUpSeen {
        let t = sim.people().giving_up_tally;
        GivingUpSeen {
            reconsidered: t.reconsidered,
            on_outlook: t.on_outlook,
            held_by_bound: t.held_by_bound,
            moved: t.moved,
            left_map: t.left_map,
            vehicles_pulled: t.vehicles_pulled,
            vehicles_came: t.vehicles_came,
        }
    }
}

/// A world's vital rates over its run, from its people's records (plan §8 32, second item):
/// reported, never graded. Exposure runs from when each person came into the world (born, founded
/// or arrived) or the run's start, to their death, their leaving the map or the run's end.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VitalsSeen {
    /// Years lived in the world over the run, everyone together.
    pub person_years: f64,
    /// Children born, and deaths, over the run.
    pub births: u32,
    pub deaths: u32,
    /// Children born at least a year before the run's end, and those of them who died before
    /// they were one.
    pub births_judged: u32,
    pub infant_deaths: u32,
    /// Life expectancy at birth from the run's deaths and exposure by age (a period life table),
    /// when the run saw deaths enough to read one.
    #[serde(deserialize_with = "present")]
    pub e0: Option<f64>,
    /// The run's year with the largest share of its people dying: (year, deaths over the people
    /// living as it began).
    #[serde(deserialize_with = "present")]
    pub worst_year: Option<(u32, f64)>,
    /// Births someone attended over the run, mothers who died in childbirth, and of those the
    /// mothers someone attended.
    pub births_attended: u32,
    pub maternal_deaths: u32,
    pub maternal_attended: u32,
}

/// Fewest deaths over a run for a life table to be read from them.
pub const LIFE_TABLE_DEATHS: u32 = 30;

/// Age groups of the life table, in years from birth: their lower bounds (the last is open).
const AGE_FROM: [f64; 19] = [
    0.0, 1.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0,
    75.0, 80.0, 85.0,
];

impl VitalsSeen {
    /// What world `sim` lived from minute `start` to now.
    pub fn of(sim: &Sim, start: i64) -> VitalsSeen {
        let pop = sim.people();
        let end = sim.now().minutes();
        let year = MINUTES_PER_YEAR as f64;
        let mut out = VitalsSeen::default();
        let mut exposure = [0.0f64; AGE_FROM.len()];
        let mut died_at = [0u32; AGE_FROM.len()];
        let years = usize::try_from((end - start).max(0) / MINUTES_PER_YEAR + 1).unwrap_or(1);
        let mut deaths_in = vec![0u32; years];
        let mut alive_at = vec![0u32; years];
        for r in pop.records.values() {
            let born = r.born.minutes();
            let came = r.residence.first().map_or(born, |s| s.since.minutes());
            let death = r.died.map(|(t, _)| t.minutes());
            let gone = [death, r.left.map(|t| t.minutes())]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(end);
            let (from, to) = (came.max(start), gone.min(end));
            if to <= from {
                continue;
            }
            out.person_years += (to - from) as f64 / year;
            for (y, alive) in alive_at.iter_mut().enumerate() {
                let t = start + y as i64 * MINUTES_PER_YEAR;
                *alive += u32::from(from <= t && t < to);
            }
            // Exposure by age group.
            let (a0, a1) = ((from - born) as f64 / year, (to - born) as f64 / year);
            for (g, lo) in AGE_FROM.iter().enumerate() {
                let hi = AGE_FROM.get(g + 1).copied().unwrap_or(f64::INFINITY);
                let span = a1.min(hi) - a0.max(*lo);
                if span > 0.0 {
                    exposure[g] += span;
                }
            }
            if born >= start {
                out.births += 1;
                if born + MINUTES_PER_YEAR <= end {
                    out.births_judged += 1;
                    if death.is_some_and(|d| d < born + MINUTES_PER_YEAR) {
                        out.infant_deaths += 1;
                    }
                }
            }
            if let Some((d, cause)) = r.died
                && (start..=end).contains(&d.minutes())
            {
                out.deaths += 1;
                let age = (d.minutes() - born) as f64 / year;
                let g = AGE_FROM.iter().rposition(|lo| age >= *lo).unwrap_or(0);
                died_at[g] += 1;
                let y = usize::try_from((d.minutes() - start) / MINUTES_PER_YEAR).unwrap_or(0);
                if let Some(n) = deaths_in.get_mut(y) {
                    *n += 1;
                }
                if cause == civ_agents::Cause::Childbirth {
                    out.maternal_deaths += 1;
                }
            }
        }
        let first_day = start.div_euclid(civ_core::time::MINUTES_PER_DAY);
        for a in pop.sickness.attended.iter().filter(|a| a.day >= first_day) {
            out.births_attended += 1;
            out.maternal_attended += u32::from(!a.lived);
        }
        // Only whole years judge a worst year.
        let whole = usize::try_from((end - start).max(0) / MINUTES_PER_YEAR).unwrap_or(0);
        out.worst_year = (0..whole)
            .filter_map(|y| {
                let alive = *alive_at.get(y)?;
                (alive > 0).then(|| (y as u32 + 1, f64::from(deaths_in[y]) / f64::from(alive)))
            })
            .fold(None, |best: Option<(u32, f64)>, x| {
                if best.is_none_or(|b| x.1 > b.1) {
                    Some(x)
                } else {
                    best
                }
            });
        if out.deaths >= LIFE_TABLE_DEATHS {
            out.e0 = Some(life_expectancy(&exposure, &died_at));
        }
        out
    }

    /// Deaths a person-year: the share of its people a world loses in a mean year.
    pub fn mean_deaths(&self) -> Option<f64> {
        (self.person_years > 0.0).then(|| f64::from(self.deaths) / self.person_years)
    }

    /// Deaths a thousand person-years, and births.
    pub fn crude(&self) -> Option<(f64, f64)> {
        (self.person_years > 0.0).then(|| {
            (
                1000.0 * f64::from(self.births) / self.person_years,
                1000.0 * f64::from(self.deaths) / self.person_years,
            )
        })
    }

    /// In words, for its world's part of the row.
    pub fn words(&self) -> String {
        let Some((cbr, cdr)) = self.crude() else {
            return "nobody lived in it".to_owned();
        };
        let mut parts = vec![format!(
            "{} born and {} died in {:.0} person-years ({cbr:.0} and {cdr:.0} a thousand)",
            self.births, self.deaths, self.person_years
        )];
        if self.births_judged > 0 {
            parts.push(format!(
                "{:.0} of a thousand born died before one ({} of {})",
                1000.0 * f64::from(self.infant_deaths) / f64::from(self.births_judged),
                self.infant_deaths,
                self.births_judged
            ));
        }
        parts.push(match self.e0 {
            Some(e) => format!("life expectancy at birth {e:.1} years"),
            None => format!("too few deaths for a life table (under {LIFE_TABLE_DEATHS})"),
        });
        if let Some((y, share)) = self.worst_year {
            parts.push(format!(
                "its worst year {y}, {:.1} % of its people dying",
                100.0 * share
            ));
        }
        let unattended = self.births.saturating_sub(self.births_attended);
        parts.push(format!(
            "{} mothers died in childbirth: {} of {} births attended, {} of {} not",
            self.maternal_deaths,
            self.maternal_attended,
            self.births_attended,
            self.maternal_deaths.saturating_sub(self.maternal_attended),
            unattended
        ));
        parts.join(", ")
    }
}

/// Life expectancy at birth from exposure in years and deaths by the age groups of [`AGE_FROM`]:
/// each group's death rate made a probability of dying within it, those dying living half of it
/// (a tenth of the first year, and a year and a half of the next four, as in high-mortality
/// tables), the open group living as long as its rate allows.
pub fn life_expectancy(exposure: &[f64; AGE_FROM.len()], deaths: &[u32; AGE_FROM.len()]) -> f64 {
    let last = AGE_FROM.len() - 1;
    let (mut alive, mut lived) = (1.0f64, 0.0f64);
    for g in 0..=last {
        let m = if exposure[g] > 0.0 {
            f64::from(deaths[g]) / exposure[g]
        } else {
            0.0
        };
        if g == last {
            // With no deaths seen in the open group, five more years each.
            lived += if m > 0.0 { alive / m } else { alive * 5.0 };
            break;
        }
        let n = AGE_FROM[g + 1] - AGE_FROM[g];
        let a = match g {
            0 => 0.1,
            1 => 1.5,
            _ => n / 2.0,
        };
        let q = (n * m / (1.0 + (n - a) * m)).min(1.0);
        let dying = alive * q;
        lived += n * (alive - dying) + a * dying;
        alive -= dying;
    }
    lived
}

/// A world's infections over a run, and each outbreak's cases against the source most of its
/// water cases took it at, judged in the month it ended while the moves it reads are still kept
/// (M6a slice BB, ADR-0021 §8).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EpidemicsSeen {
    /// Infections the observer brought; only the observer brings a disease until imports from
    /// off the map exist.
    pub introduced: u32,
    /// Infections, those who fell ill, those who died of it, and those who took it in water.
    pub cases: u32,
    pub ill: u32,
    pub died: u32,
    pub water_cases: u32,
    /// Each outbreak, as judged.
    pub outbreaks: Vec<OutbreakSeen>,
}

/// One outbreak's cases against the source most of its water cases took it at.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OutbreakSeen {
    /// Its number in its world.
    pub id: u32,
    /// "Cholera at Hazelford, from 3 May of year 2 to 9 July of year 2".
    pub name: String,
    pub cases: u32,
    pub water_cases: u32,
    /// The source, those of its cases who took it there, and its households that drew the
    /// disease there against the rest, each as (households, with a case, cases).
    #[serde(deserialize_with = "present")]
    pub source: Option<String>,
    pub took: u32,
    pub drew: (u32, u32, u32),
    pub rest: (u32, u32, u32),
}

/// Water cases an outbreak needs before the epidemics row judges it (tuning).
pub const EPIDEMIC_MIN_WATER_CASES: u32 = 5;
/// How many times the share of households with a case among those that drew the disease at the
/// source must be the rest's for the outbreak to count as clustered on it: a lenient line under
/// Snow's eight- to ninefold contrast by houses (research 12-02 §4; tuning).
pub const EPIDEMIC_CLUSTER_RATIO: f64 = 2.0;

impl OutbreakSeen {
    fn of(id: u32, c: civ_sim::frames::incidents::Clustering) -> OutbreakSeen {
        let side = |s: civ_sim::frames::incidents::Side| (s.households, s.with_case, s.cases);
        let mut out = OutbreakSeen {
            id,
            name: c.name,
            cases: c.cases,
            water_cases: c.water_cases,
            ..OutbreakSeen::default()
        };
        if let Some(s) = c.source {
            out.source = Some(s.name);
            out.took = s.took;
            out.drew = side(s.drew);
            out.rest = side(s.rest);
        }
        out
    }

    /// The share of households with a case among those that drew it at the source, and among
    /// the rest; `None` when it has too few water cases, or either side has no households.
    pub fn attack(&self) -> Option<(f64, f64)> {
        let rate = |(n, with, _): (u32, u32, u32)| (n > 0).then(|| f64::from(with) / f64::from(n));
        if self.water_cases < EPIDEMIC_MIN_WATER_CASES {
            return None;
        }
        Some((rate(self.drew)?, rate(self.rest)?))
    }

    /// Whether its cases clustered on the source, if it can be judged.
    pub fn clustered(&self) -> Option<bool> {
        self.attack()
            .map(|(a, b)| a > 0.0 && a >= EPIDEMIC_CLUSTER_RATIO * b)
    }
}

impl EpidemicsSeen {
    /// Judges each outbreak of `sim`'s that has ended and is not yet judged; called as each
    /// month begins.
    pub fn sample(&mut self, sim: &Sim) {
        let ended: Vec<u32> = sim
            .people()
            .sickness
            .outbreaks()
            .iter()
            .filter(|o| o.ended.is_some() && !self.outbreaks.iter().any(|x| x.id == o.id))
            .map(|o| o.id)
            .collect();
        for id in ended {
            if let Some(c) = civ_sim::frames::incidents::clustering(sim, id) {
                self.outbreaks.push(OutbreakSeen::of(id, c));
            }
        }
    }

    /// At the run's end: judges every outbreak not yet judged, as it stands, and counts the
    /// infections.
    pub fn finish(&mut self, sim: &Sim) {
        for o in sim.people().sickness.outbreaks() {
            if !self.outbreaks.iter().any(|x| x.id == o.id)
                && let Some(c) = civ_sim::frames::incidents::clustering(sim, o.id)
            {
                self.outbreaks.push(OutbreakSeen::of(o.id, c));
            }
        }
        self.outbreaks.sort_by_key(|o| o.id);
        let today = sim.now().day_index();
        for e in sim.people().sickness.episodes() {
            self.cases += 1;
            self.ill += u32::from(e.symptomatic() && e.course.ill_from <= today);
            self.died += u32::from(matches!(
                e.ended,
                Some((_, civ_agents::sickness::Outcome::Died))
            ));
            match e.acquired {
                civ_agents::sickness::Acquired::Observer { .. } => self.introduced += 1,
                civ_agents::sickness::Acquired::Water { .. } => self.water_cases += 1,
                civ_agents::sickness::Acquired::Household { .. }
                | civ_agents::sickness::Acquired::Company { .. }
                | civ_agents::sickness::Acquired::Inoculated { .. }
                | civ_agents::sickness::Acquired::Sickhouse { .. }
                | civ_agents::sickness::Acquired::Food { .. } => {}
            }
        }
    }

    fn join(&mut self, other: &EpidemicsSeen) {
        self.introduced += other.introduced;
        self.cases += other.cases;
        self.ill += other.ill;
        self.died += other.died;
        self.water_cases += other.water_cases;
        self.outbreaks.extend(other.outbreaks.iter().cloned());
    }
}

/// Where a world's people drew their water over a run, its wells at the end, and the litres each
/// person used a day at the end (M6a slice AY, ADR-0021 §1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WaterSeen {
    /// Loads drawn over the run, by the kind of place, and the litres they came to.
    pub draws: Draws,
    /// Its wells at the end: being dug, open, given up dry, fallen in.
    pub wells: [u32; 4],
    /// People living at the end, and the litres a day they used, summed over them; the least and
    /// most any household's people used.
    pub people: u32,
    pub use_l: f64,
    pub least_l: f64,
    pub most_l: f64,
}

/// Loads of water drawn, by the kind of place ([`civ_agents::WaterDraws`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Draws {
    pub wells: u64,
    pub short: u64,
    pub springs: u64,
    pub banks: u64,
    pub litres: f64,
}

/// The fires a world saw (M6b slice BD; research 12-03 §4.4, §5.7).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FiresSeen {
    /// Households counted at each year's end, summed.
    pub household_years: u64,
    /// Fires in use that escaped.
    pub escapes: u32,
    /// Of them, those somebody put out, at once or while they grew.
    pub put_out: u32,
    /// Buildings burned by fires without an observer-set fire in their episode.
    pub burned: u32,
    /// Of them, those a burning neighbour caught.
    pub spread: u32,
    /// Fires the observer set.
    pub set: u32,
    /// People who died in natural fires.
    pub deaths: u32,
    /// Buildings burned in observer-set episodes, including their spread.
    pub observer_burned: u32,
    pub observer_spread: u32,
    pub observer_deaths: u32,
}

impl FiresSeen {
    /// Counts `sim`'s fires since it was made, keeping the household-years already counted.
    pub fn count(&mut self, sim: &Sim) {
        self.count_fires(&sim.people().fires);
    }

    fn count_fires(&mut self, fires: &civ_agents::fire::Fires) {
        self.escapes = fires.ignitions.len() as u32;
        self.put_out = fires
            .ignitions
            .iter()
            .filter(|i| i.put_out_by.is_some())
            .count() as u32;
        let set = |f: &&civ_agents::fire::Fire| {
            matches!(f.kindled, civ_agents::fire::Kindled::Observer { .. })
        };
        self.set = fires.list.iter().filter(set).count() as u32;
        let observer_roots: std::collections::BTreeSet<_> = fires
            .list
            .iter()
            .filter(set)
            .map(|f| fires.root(f.id))
            .collect();
        self.burned = 0;
        self.spread = 0;
        self.deaths = 0;
        self.observer_burned = 0;
        self.observer_spread = 0;
        self.observer_deaths = 0;
        for f in &fires.list {
            let spread = u32::from(matches!(
                f.kindled,
                civ_agents::fire::Kindled::Neighbour { .. }
            ));
            if observer_roots.contains(&fires.root(f.id)) {
                self.observer_burned += 1;
                self.observer_spread += spread;
                self.observer_deaths += f.deaths.len() as u32;
            } else {
                self.burned += 1;
                self.spread += spread;
                self.deaths += f.deaths.len() as u32;
            }
        }
    }

    fn join(&mut self, o: &FiresSeen) {
        self.household_years += o.household_years;
        self.escapes += o.escapes;
        self.put_out += o.put_out;
        self.burned += o.burned;
        self.spread += o.spread;
        self.set += o.set;
        self.deaths += o.deaths;
        self.observer_burned += o.observer_burned;
        self.observer_spread += o.observer_spread;
        self.observer_deaths += o.observer_deaths;
    }
}

/// The shakings the observer sent and what they did (M8d slice DA, ADR-0031 §4): kept apart
/// from the structural failures row, which counts only what fell by itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShakingSeen {
    pub events: u32,
    pub reached: u32,
    pub fell: u32,
    pub cracked: u32,
    pub deaths: u32,
}

impl ShakingSeen {
    /// Counts `sim`'s shakings since it was made.
    pub fn count(&mut self, sim: &Sim) {
        use civ_agents::quake::Outcome;
        let list = &sim.people().quakes.list;
        self.events = list.len() as u32;
        let shaken = || list.iter().flat_map(|q| &q.shaken);
        self.reached = shaken().count() as u32;
        self.fell = shaken().filter(|s| s.outcome == Outcome::Fell).count() as u32;
        self.cracked = shaken().filter(|s| s.outcome == Outcome::Cracked).count() as u32;
        self.deaths = shaken().map(|s| u32::from(s.deaths)).sum();
    }

    fn join(&mut self, o: &ShakingSeen) {
        self.events += o.events;
        self.reached += o.reached;
        self.fell += o.fell;
        self.cracked += o.cracked;
        self.deaths += o.deaths;
    }
}

/// The floods and storms a world saw (M6b slice BF), the observer's left out (ADR-0022 §14:
/// statistics leave them out by origin) and counted apart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FloodsSeen {
    pub flood_episodes: u32,
    pub high_waters: u32,
    pub buildings_flooded: u32,
    pub fields_lost: u32,
    pub spoiled_kg: f32,
    pub storm_episodes: u32,
    pub storm_damages: u32,
    /// High waters and storm damages an observer's raised river or sent storm had a hand in,
    /// left out of the counts above.
    pub observer_high_waters: u32,
    pub observer_storm_damages: u32,
    /// Flood bank segments people raised (each begun, finished or not), those breached now, and
    /// irrigation ditches dug (plan §8 31, fourth item: are any built in lived worlds?).
    pub bank_segments: u32,
    pub banks_breached: u32,
    pub ditches: u32,
}

impl FloodsSeen {
    /// Counts `sim`'s floods and storms since it was made, but for those any observer input
    /// changed. A record from an old snapshot, whose source is unknown, is counted.
    pub fn count(&mut self, sim: &Sim) {
        let floods = &sim.people().floods;
        let own = |o: &civ_agents::floods::Origin| o.observers.is_empty();
        let episodes: Vec<_> = floods
            .flood_episodes
            .iter()
            .filter(|e| own(&e.origin))
            .collect();
        let high: Vec<_> = floods
            .high_waters
            .iter()
            .filter(|h| own(&h.origin))
            .collect();
        self.flood_episodes = episodes.len() as u32;
        self.high_waters = high.len() as u32;
        self.storm_episodes = floods
            .storm_episodes
            .iter()
            .filter(|e| own(&e.origin))
            .count() as u32;
        self.storm_damages = floods
            .storm_damages
            .iter()
            .filter(|d| own(&d.origin))
            .count() as u32;
        self.observer_high_waters = floods.high_waters.len() as u32 - self.high_waters;
        self.observer_storm_damages = floods.storm_damages.len() as u32 - self.storm_damages;
        let land = sim.land();
        self.bank_segments = land.banks.len() as u32;
        self.banks_breached = land.banks.iter().filter(|b| b.breached).count() as u32;
        self.ditches = land.ditches.len() as u32;

        // What the ground still shows cannot say whose flood it was, so it is read only when no
        // observer's flood came.
        let ground =
            self.observer_high_waters == 0 && floods.flood_episodes.iter().all(|e| own(&e.origin));
        let ep_bld: u32 = episodes.iter().map(|e| e.total_buildings).sum();
        let hw_bld: u32 = high.iter().map(|hw| hw.buildings_flooded).sum();
        let land_bld = if ground {
            sim.land()
                .buildings
                .iter()
                .filter(|b| b.last_flood_depth_cm > 0)
                .count() as u32
        } else {
            0
        };
        self.buildings_flooded = ep_bld.max(hw_bld).max(land_bld);

        let ep_fields: u32 = episodes.iter().map(|e| e.total_fields_lost).sum();
        let land_fields = if ground {
            sim.land()
                .fields
                .iter()
                .filter(|f| f.submerged_days >= 5)
                .count() as u32
        } else {
            0
        };
        self.fields_lost = ep_fields.max(land_fields);

        let ep_spoil: f32 = episodes.iter().map(|e| e.total_spoiled_kg).sum();
        let hw_spoil: f32 = high.iter().map(|hw| hw.spoiled_kg).sum();
        self.spoiled_kg = ep_spoil.max(hw_spoil);
    }

    fn join(&mut self, o: &FloodsSeen) {
        self.flood_episodes += o.flood_episodes;
        self.high_waters += o.high_waters;
        self.buildings_flooded += o.buildings_flooded;
        self.fields_lost += o.fields_lost;
        self.spoiled_kg += o.spoiled_kg;
        self.storm_episodes += o.storm_episodes;
        self.storm_damages += o.storm_damages;
        self.observer_high_waters += o.observer_high_waters;
        self.observer_storm_damages += o.observer_storm_damages;
        self.bank_segments += o.bank_segments;
        self.banks_breached += o.banks_breached;
        self.ditches += o.ditches;
    }
}

impl WaterSeen {
    /// What `sim` drew its water from since it was made, and its wells and use now.
    pub fn of(sim: &Sim) -> WaterSeen {
        let d = sim.people().water_draws;
        let mut out = WaterSeen {
            draws: Draws {
                wells: d.wells,
                short: d.short,
                springs: d.springs,
                banks: d.banks,
                litres: d.litres,
            },
            least_l: f64::INFINITY,
            ..WaterSeen::default()
        };
        for w in &sim.land().wells.list {
            out.wells[usize::from(w.state.code().0).min(3)] += 1;
        }
        let params = &sim.rules().people.household;
        for (_, x) in sim.people().households.iter() {
            if x.members.is_empty() {
                continue;
            }
            let each = x.water_use(params);
            out.people += x.members.len() as u32;
            out.use_l += each * x.members.len() as f64;
            out.least_l = out.least_l.min(each);
            out.most_l = out.most_l.max(each);
        }
        if out.people == 0 {
            out.least_l = 0.0;
        }
        out
    }

    fn join(&mut self, other: &WaterSeen) {
        let (a, b) = (&mut self.draws, &other.draws);
        a.wells += b.wells;
        a.short += b.short;
        a.springs += b.springs;
        a.banks += b.banks;
        a.litres += b.litres;
        for (x, y) in self.wells.iter_mut().zip(other.wells) {
            *x += y;
        }
        if other.people > 0 {
            self.least_l = if self.people > 0 {
                self.least_l.min(other.least_l)
            } else {
                other.least_l
            };
            self.most_l = self.most_l.max(other.most_l);
        }
        self.people += other.people;
        self.use_l += other.use_l;
    }

    /// In words: "1,000 loads, 52% from wells (3% of them short of a load), none at springs, 48%
    /// at the water's edge; wells at the end: 40 open, 3 being dug, none given up dry or fallen
    /// in; people used 19.6 L a day on average (households 10-20 L)".
    fn words(&self) -> String {
        let d = &self.draws;
        let loads = d.wells + d.springs + d.banks;
        let share = |n: u64| {
            if n == 0 {
                "none".to_owned()
            } else {
                format!("{:.0}%", n as f64 / loads.max(1) as f64 * 100.0)
            }
        };
        let short = if d.wells > 0 {
            format!(
                " ({:.0}% of them short of a load)",
                d.short as f64 / d.wells as f64 * 100.0
            )
        } else {
            String::new()
        };
        let [dug, open, dry, fell] = self.wells;
        let used = if self.people > 0 {
            format!(
                "people used {:.1} L a day on average (households {:.0}-{:.0} L)",
                self.use_l / f64::from(self.people),
                self.least_l,
                self.most_l
            )
        } else {
            "nobody left to use any".to_owned()
        };
        format!(
            "{loads} loads, {} from wells{short}, {} at springs, {} at the water's edge; wells at \
             the end: {open} open, {dug} being dug, {dry} given up dry, {fell} fallen in; {used}",
            share(d.wells),
            share(d.springs),
            share(d.banks)
        )
    }
}

/// People who came to live in one settlement from another, by why: the moves 05-06 §5.4 counts,
/// less forced displacement, and the exiles it leaves out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Between {
    /// With their household, by its choice or in an emergency.
    pub moved: u32,
    /// With their household and others, to found a settlement (M5a slice AO).
    pub founded: u32,
    /// On marrying someone there.
    pub married: u32,
    /// Taken in by kin there.
    pub taken_in: u32,
    /// Sent away by a finding: forced, so not counted with the others.
    pub exiled: u32,
    /// With their household, from raids on its home (M6c slice BJ): forced, so not counted.
    pub fled: u32,
}

impl Between {
    /// The residence histories' moves from one settlement to another.
    pub fn of(sim: &Sim) -> Between {
        use civ_agents::ResidenceWhy;
        let mut out = Between::default();
        for r in sim.people().records.values() {
            for pair in r.residence.windows(2) {
                let (Some(a), Some(b)) = (pair[0].settlement, pair[1].settlement) else {
                    continue;
                };
                if a == b {
                    continue;
                }
                match pair[1].why {
                    ResidenceWhy::Moved => out.moved += 1,
                    ResidenceWhy::Founded => out.founded += 1,
                    ResidenceWhy::Married => out.married += 1,
                    ResidenceWhy::TakenIn => out.taken_in += 1,
                    ResidenceWhy::Exiled => out.exiled += 1,
                    ResidenceWhy::Fled => out.fled += 1,
                    _ => {}
                }
            }
        }
        out
    }

    /// The moves not forced.
    pub fn peaceful(&self) -> u32 {
        self.moved + self.founded + self.married + self.taken_in
    }
}

impl WorldRun {
    /// People at the end of the run.
    pub fn living(&self) -> usize {
        self.people.last().copied().unwrap_or(0)
    }
}

/// Attempts to take of one kind, counted with where each taker's household stood among its
/// settlement's by food: the sum of the shares of its neighbours that held more
/// ([`civ_agents::crime::Incident::richer`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ranked {
    /// Attempts whose household could be compared with its neighbours.
    pub n: u32,
    /// The sum of the shares of their neighbours that held more.
    pub richer: f64,
}

impl Ranked {
    fn add(&mut self, richer: f32) {
        if richer.is_finite() {
            self.n += 1;
            self.richer += f64::from(richer);
        }
    }

    fn join(&mut self, other: Ranked) {
        self.n += other.n;
        self.richer += other.richer;
    }

    /// The mean share of their neighbours that held more: about one half if takers came from any
    /// household alike, more if from the poorer.
    pub fn mean(&self) -> Option<f64> {
        (self.n > 0).then(|| self.richer / f64::from(self.n))
    }
}

/// A world's attempts to take, the truth, with what came to be known of them beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CrimeSeen {
    /// Every attempt.
    pub attempts: Ranked,
    /// Those that carried food off.
    pub takings: Ranked,
    /// Those someone saw.
    pub seen: Ranked,
    /// Those brought before a gathering.
    pub cases: Ranked,
    /// Grain gleaned from what reaping left, kilograms, and what households short of food
    /// gleaned (research 08-22): what the poor got without taking.
    pub gleaned_kg: f64,
    pub gleaned_short_kg: f64,
    /// Breaches of a stubble law seen (§8 20, first; research 08-22 §1, §4: gleaning against the
    /// bylaws), and those brought as cases.
    pub stubble_breaches: u32,
    pub stubble_brought: u32,
}

/// A world's cases and challenges (M7b slice BU): by forum or gathering, how each closed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JusticeSeen {
    /// Cases of takings brought before the gathering.
    pub gathering: u32,
    /// Cases of takings brought before a forum.
    pub forum: u32,
    /// Found, not found, unheard, lapsed, settled and withdrawn, takings and challenges together.
    pub found: u32,
    pub not_found: u32,
    pub unheard: u32,
    pub lapsed: u32,
    pub settled: u32,
    pub withdrawn: u32,
    /// Challenges of laws under limits, and the laws they struck down.
    pub challenges: u32,
    pub struck: u32,
    /// Findings that departed from a remembered one of the same facts.
    pub departed: u32,
    /// Days from brought to closed, summed over the closed, and how many closed.
    pub days: i64,
    pub closed: u32,
    /// Findings written down and still kept (ADR-0025's "Writing arrives"), and the hearings at
    /// which one who sat recalled a finding they held only on the page.
    pub written: u32,
    pub read_hearings: u32,
    /// Of the cases, those brought for a breach of a stubble law, and those of them found (§8 21,
    /// first; research 08-22 §1, §4): counted apart from the other cases.
    pub breach_cases: u32,
    pub breach_found: u32,
}

impl JusticeSeen {
    /// The tally of `order`'s cases.
    pub fn of(order: &civ_agents::crime::Order) -> JusticeSeen {
        use civ_agents::crime::CaseStage;
        let mut j = JusticeSeen {
            written: order.written.len() as u32,
            read_hearings: order.read_hearings,
            ..JusticeSeen::default()
        };
        for c in &order.cases {
            if c.challenge.is_some() {
                j.challenges += 1;
                if c.stage == CaseStage::Found {
                    j.struck += 1;
                }
            } else if c.forum.is_some() {
                j.forum += 1;
            } else {
                j.gathering += 1;
            }
            match c.stage {
                CaseStage::Open => {}
                CaseStage::Found => j.found += 1,
                CaseStage::NotFound => j.not_found += 1,
                CaseStage::Unheard => j.unheard += 1,
                CaseStage::Lapsed => j.lapsed += 1,
                CaseStage::Settled => j.settled += 1,
                CaseStage::Withdrawn => j.withdrawn += 1,
            }
            j.departed += u32::from(c.departed.is_some());
            if let Some(d) = c.closure_days().filter(|_| c.stage != CaseStage::Open) {
                j.days += d;
                j.closed += 1;
            }
        }
        j
    }

    /// Counts the cases of `order` brought for `breaches` of a stubble law, and those found
    /// (§8 21, first). The polities keep every breach, with its case, so a run's end reads them
    /// all.
    pub fn count_breaches<'a>(
        &mut self,
        order: &civ_agents::crime::Order,
        breaches: impl IntoIterator<Item = &'a civ_agents::polity::StubbleBreach>,
    ) {
        for id in breaches.into_iter().filter_map(|b| b.case) {
            let Some(c) = order.cases.iter().find(|c| c.id == id) else {
                continue;
            };
            self.breach_cases += 1;
            self.breach_found += u32::from(c.stage == civ_agents::crime::CaseStage::Found);
        }
    }

    fn join(&mut self, o: &JusticeSeen) {
        self.gathering += o.gathering;
        self.forum += o.forum;
        self.found += o.found;
        self.not_found += o.not_found;
        self.unheard += o.unheard;
        self.lapsed += o.lapsed;
        self.settled += o.settled;
        self.withdrawn += o.withdrawn;
        self.challenges += o.challenges;
        self.struck += o.struck;
        self.departed += o.departed;
        self.days += o.days;
        self.closed += o.closed;
        self.written += o.written;
        self.read_hearings += o.read_hearings;
        self.breach_cases += o.breach_cases;
        self.breach_found += o.breach_found;
    }

    /// In words: "12 cases before the gathering, 4 before forums; 7 found, 5 not found, 1
    /// unheard, 0 lapsed, 2 settled, 1 withdrawn; 1 challenge, 1 law struck down; 1 departure;
    /// 2.3 days to closure on average; 3 findings written and kept, 1 hearing recalled one only
    /// from the page".
    pub fn words(&self) -> String {
        let days = if self.closed > 0 {
            format!(
                "{:.1} days to closure on average",
                self.days as f64 / f64::from(self.closed)
            )
        } else {
            "none closed".to_owned()
        };
        // Said only where a stubble law's breach was brought, as few worlds keep one.
        let breaches = match self.breach_cases {
            0 => String::new(),
            n => format!(
                " ({n} of them for a breach of a stubble law, {} found)",
                self.breach_found
            ),
        };
        format!(
            "{} cases before the gathering, {} before forums{breaches}; {} found, {} not found, \
             {} unheard, {} lapsed, {} settled, {} withdrawn; {} challenges, {} laws struck down; \
             {} departures; {days}; {} findings written and kept, {} hearings recalled one only \
             from the page",
            self.gathering,
            self.forum,
            self.found,
            self.not_found,
            self.unheard,
            self.lapsed,
            self.settled,
            self.withdrawn,
            self.challenges,
            self.struck,
            self.departed,
            self.written,
            self.read_hearings,
        )
    }
}

impl CrimeSeen {
    /// The tally of `order`'s incidents.
    pub fn of(order: &civ_agents::crime::Order) -> CrimeSeen {
        let mut c = CrimeSeen {
            gleaned_kg: order.gleaned.kg,
            gleaned_short_kg: order.gleaned.short_kg,
            ..CrimeSeen::default()
        };
        for i in &order.incidents {
            c.attempts.add(i.richer);
            if i.outcome == civ_agents::crime::Outcome::Taken {
                c.takings.add(i.richer);
            }
            if !i.seen_by.is_empty() {
                c.seen.add(i.richer);
            }
            if order.cases.iter().any(|k| k.incident == i.id) {
                c.cases.add(i.richer);
            }
        }
        c
    }

    /// Counts `breaches` of a stubble law: each kept is one seen, and those with a case were
    /// brought (§8 20, first). The polities keep every one, so a run's end reads them all.
    pub fn count_breaches<'a>(
        &mut self,
        breaches: impl IntoIterator<Item = &'a civ_agents::polity::StubbleBreach>,
    ) {
        for b in breaches {
            self.stubble_breaches += 1;
            self.stubble_brought += u32::from(b.case.is_some());
        }
    }

    fn join(&mut self, other: &CrimeSeen) {
        self.attempts.join(other.attempts);
        self.takings.join(other.takings);
        self.seen.join(other.seen);
        self.cases.join(other.cases);
        self.gleaned_kg += other.gleaned_kg;
        self.gleaned_short_kg += other.gleaned_short_kg;
        self.stubble_breaches += other.stubble_breaches;
        self.stubble_brought += other.stubble_brought;
    }

    /// In words: "34 attempts, 0.71 of their neighbours richer on average; 12 takings (0.68), 8
    /// seen (0.70), 3 brought as cases (0.80); 120 kg gleaned, 80 kg of it by households short of
    /// food".
    pub fn words(&self) -> String {
        let one = |r: &Ranked, one: &str, many: &str, none: &str| {
            let what = if r.n == 1 { one } else { many };
            match r.mean() {
                Some(m) => format!("{} {what} ({m:.2})", r.n),
                None => none.to_owned(),
            }
        };
        let attempts = match self.attempts.mean() {
            Some(m) => format!(
                "{} {}, {m:.2} of the takers' neighbours richer on average",
                self.attempts.n,
                if self.attempts.n == 1 {
                    "attempt"
                } else {
                    "attempts"
                }
            ),
            None => "no attempts".to_owned(),
        };
        let gleaned = if self.gleaned_kg > 0.0 {
            format!(
                "{:.0} kg gleaned, {:.0} kg of it by households short of food",
                self.gleaned_kg, self.gleaned_short_kg
            )
        } else {
            "nothing gleaned".to_owned()
        };
        // Said only where a stubble law was broken, as few worlds keep one.
        let breaches = match self.stubble_breaches {
            0 => String::new(),
            n => format!(
                "; {n} {} of a stubble law seen, {} brought as {}",
                if n == 1 { "breach" } else { "breaches" },
                self.stubble_brought,
                if self.stubble_brought == 1 {
                    "a case"
                } else {
                    "cases"
                }
            ),
        };
        format!(
            "{attempts}; {}, {}, {}; {gleaned}{breaches}",
            one(&self.takings, "taking", "takings", "no takings"),
            one(&self.seen, "seen", "seen", "none seen"),
            one(
                &self.cases,
                "brought as a case",
                "brought as cases",
                "none brought as cases"
            ),
        )
    }
}

/// A world's harvest margins over a run (§8 18, first): what a long run measures of the
/// newest livelihoods, which the notables' gate cannot (gleaning, research 08-22; reaping hired at
/// the harvest, research 08-10 §1.3; fuel at market, research 08-16 §1.4). Reported, never graded:
/// no tolerance until a run is seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MarginsSeen {
    /// Sessions of reaping hired, their hours and their pay, kilograms of grain.
    pub reapings: u32,
    pub reaped_h: f64,
    pub reaped_paid_kg: f64,
    /// Grain gleaned, kilograms, by those who could earn the harvest wage and by the others.
    pub gleaned_able_kg: f64,
    pub gleaned_other_kg: f64,
    /// Fuel that changed hands for money and in barter, kilograms.
    pub fuel_sold_kg: f64,
    pub fuel_bartered_kg: f64,
    /// Laws keeping the stubble for those who cannot earn: proposed, passed, and in force at the
    /// end, as the polities' records hold them.
    pub stubble_proposed: u32,
    pub stubble_passed: u32,
    pub stubble_in_force: u32,
    /// Sessions of field work for hire paid as agreed at the offer (the fixed-wage candidate),
    /// those whose rate read at the work had drifted from the agreed, their pay and what the
    /// rate read at the work would have paid, and what employers fell short of, kilograms of
    /// grain; and workshop sessions paid as agreed, and those drifted.
    pub agreed_field: u32,
    pub agreed_field_drifted: u32,
    pub agreed_field_paid_kg: f64,
    pub agreed_field_read_kg: f64,
    pub agreed_field_short_kg: f64,
    pub agreed_workshop: u32,
    pub agreed_workshop_drifted: u32,
    /// Grain reaped from its fields over the run, kilograms: each field's harvest of each year,
    /// read from its soil's record at each year's end (the dashboard's `live` sums it; the
    /// counters hold no total). The denominator of the gleaned share the row is graded on.
    pub harvest_kg: f64,
    /// Prepared fields kept part-sown at their sowing window's close, the hectares under those
    /// shares, and the seed lost in prepared ground that lapsed with sowing in it, kilograms
    /// (`docs/briefs/partial-sowing.md` §5.3).
    pub sowing_kept: u32,
    pub sowing_kept_ha: f64,
    pub sowing_lapsed_seed_kg: f64,
}

impl MarginsSeen {
    /// The margins of `sim` since its counters began.
    pub fn of(sim: &Sim) -> MarginsSeen {
        use civ_agents::ledger::Channel;
        use civ_agents::params::GoodUse;
        use civ_agents::polity::{LawStatus, Outcome, PolicyKind};
        let people = sim.people();
        let m = people.margins;
        let mut seen = MarginsSeen {
            reapings: m.reapings,
            reaped_h: m.reaped_h,
            reaped_paid_kg: m.reaped_paid_kg,
            gleaned_able_kg: m.gleaned_able_kg,
            gleaned_other_kg: m.gleaned_other_kg,
            sowing_kept: m.sowing_kept,
            sowing_kept_ha: m.sowing_kept_ha,
            sowing_lapsed_seed_kg: m.sowing_lapsed_seed_kg,
            ..MarginsSeen::default()
        };
        for kind in civ_agents::ledger::WageKind::ALL {
            let a = m.agreed[kind as usize];
            if kind == civ_agents::ledger::WageKind::Workshop {
                seen.agreed_workshop += a.paid_sessions;
                seen.agreed_workshop_drifted += a.drifted;
            } else {
                seen.agreed_field += a.paid_sessions;
                seen.agreed_field_drifted += a.drifted;
                seen.agreed_field_paid_kg += a.paid;
                seen.agreed_field_read_kg += a.read_at_work;
                seen.agreed_field_short_kg += a.short;
            }
        }
        for (g, d) in sim.rules().catalog.goods.iter().enumerate() {
            if d.purpose == GoodUse::Fuel {
                seen.fuel_sold_kg += people.transfers.get(Channel::Sale, g);
                seen.fuel_bartered_kg += people.transfers.get(Channel::Barter, g);
            }
        }
        for law in people.polities.iter().flat_map(|p| p.all_laws()) {
            if law.kind != PolicyKind::KeepStubble {
                continue;
            }
            seen.stubble_proposed += 1;
            seen.stubble_passed += u32::from(law.outcome == Some(Outcome::Passed));
            seen.stubble_in_force += u32::from(law.status == LawStatus::InForce);
        }
        seen
    }

    /// In words: "12 sessions of reaping hired, 30 h, paid 45 kg of grain; 120 kg gleaned, 20 kg
    /// of it by those who could earn the harvest wage; 60 kg of fuel sold, 15 kg bartered; 2 laws
    /// keeping the stubble proposed, 1 passed, 1 in force".
    pub fn words(&self) -> String {
        let reaping = if self.reapings == 0 {
            "no reaping hired".to_owned()
        } else {
            format!(
                "{} {} of reaping hired, {:.0} h, paid {:.0} kg of grain",
                self.reapings,
                if self.reapings == 1 {
                    "session"
                } else {
                    "sessions"
                },
                self.reaped_h,
                self.reaped_paid_kg
            )
        };
        let gleaned = self.gleaned_able_kg + self.gleaned_other_kg;
        let gleaning = if gleaned > 0.0 {
            format!(
                "{gleaned:.0} kg gleaned, {:.0} kg of it by those who could earn the harvest wage",
                self.gleaned_able_kg
            )
        } else {
            "nothing gleaned".to_owned()
        };
        let fuel = if self.fuel_sold_kg + self.fuel_bartered_kg > 0.0 {
            format!(
                "{:.0} kg of fuel sold, {:.0} kg bartered",
                self.fuel_sold_kg, self.fuel_bartered_kg
            )
        } else {
            "no fuel traded".to_owned()
        };
        let stubble = if self.stubble_proposed == 0 {
            "no law keeping the stubble proposed".to_owned()
        } else {
            format!(
                "{} {} keeping the stubble proposed, {} passed, {} in force",
                self.stubble_proposed,
                if self.stubble_proposed == 1 {
                    "law"
                } else {
                    "laws"
                },
                self.stubble_passed,
                self.stubble_in_force
            )
        };
        let agreed = if self.agreed_field + self.agreed_workshop == 0 {
            "no session paid as agreed".to_owned()
        } else {
            format!(
                "{} field {} paid as agreed ({} drifted), {:.0} kg of grain against {:.0} kg at \
                 the rate read at the work, {:.0} kg short; {} workshop {} ({} drifted)",
                self.agreed_field,
                if self.agreed_field == 1 {
                    "session"
                } else {
                    "sessions"
                },
                self.agreed_field_drifted,
                self.agreed_field_paid_kg,
                self.agreed_field_read_kg,
                self.agreed_field_short_kg,
                self.agreed_workshop,
                if self.agreed_workshop == 1 {
                    "session"
                } else {
                    "sessions"
                },
                self.agreed_workshop_drifted
            )
        };
        let harvest = if self.harvest_kg > 0.0 {
            format!(
                "{:.0} kg reaped, {:.1} % of it gleaned",
                self.harvest_kg,
                100.0 * self.gleaned_share().unwrap_or(0.0)
            )
        } else {
            "nothing reaped".to_owned()
        };
        let sowing = if self.sowing_kept == 0 && self.sowing_lapsed_seed_kg <= 0.0 {
            "no field kept part-sown at a close, no seed lost".to_owned()
        } else {
            format!(
                "{} {} kept part-sown at a close, {:.2} ha under the shares; {:.1} kg of seed \
                 lost in ground that lapsed",
                self.sowing_kept,
                if self.sowing_kept == 1 {
                    "field"
                } else {
                    "fields"
                },
                self.sowing_kept_ha,
                self.sowing_lapsed_seed_kg
            )
        };
        format!("{harvest}; {reaping}; {gleaning}; {fuel}; {stubble}; {agreed}; {sowing}")
    }

    /// Grain gleaned as a share of the harvest, when anything was reaped.
    pub fn gleaned_share(&self) -> Option<f64> {
        (self.harvest_kg > 0.0)
            .then(|| (self.gleaned_able_kg + self.gleaned_other_kg) / self.harvest_kg)
    }
}

/// A world's meals by a fire lit only for them over a run (ADR-0033 §1, amended 2026-12-16;
/// `docs/briefs/cooking-fuel.md` §7): the meals, the wood their dishes took and the kcal eaten
/// at them. Reported, never graded, read by no decision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HearthsSeen {
    pub meals: u64,
    pub dish_wood_kg: f64,
    pub kcal: f64,
}

impl HearthsSeen {
    /// The meals of `sim` by a fire lit for them since its counters began.
    pub fn of(sim: &Sim) -> HearthsSeen {
        let lit = sim.people().hearths_lit;
        HearthsSeen {
            meals: lit.meals,
            dish_wood_kg: lit.dish_wood_kg,
            kcal: lit.kcal,
        }
    }

    /// In words: "1204 meals by a fire lit for them, 310 kg of wood for their dishes, 0.6 Mcal
    /// eaten", or "no fire lit for a meal".
    pub fn words(&self) -> String {
        if self.meals == 0 {
            return "no fire lit for a meal".to_owned();
        }
        format!(
            "{} {} by a fire lit for {}, {:.0} kg of wood for their dishes, {:.1} Mcal eaten",
            self.meals,
            if self.meals == 1 { "meal" } else { "meals" },
            if self.meals == 1 { "it" } else { "them" },
            self.dish_wood_kg,
            self.kcal / 1e6
        )
    }
}

/// A world's ovens and the hearth's keep over a run (`docs/briefs/cooking-fuel.md` §3.6 (a)'s
/// count, §7): households that know how to build one and ovens standing at the end; each
/// household's days from its first weighing of building one to its oven standing, those still
/// waiting and those whose household went first; and the weighings at which the keep held back
/// its wood. Reported, never graded, read by no decision; counted afresh after a load.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OvensSeen {
    pub knowing: u32,
    pub standing: u32,
    /// Days each ended wait took, in the order the ovens stood.
    pub waits: Vec<i64>,
    /// Days each wait still open at the end has run, longest first.
    pub open: Vec<i64>,
    pub gone: u32,
    /// Weighings the keep held back: none could be begun, or less built than the wood held
    /// allowed.
    pub not_begun: u64,
    pub cut_short: u64,
    /// Households so held back at least once, and the most weighings held back at one.
    pub held_households: u32,
    pub most_held: u64,
}

impl OvensSeen {
    /// The ovens of `sim` as they stand, and its count since its counters began.
    pub fn of(sim: &Sim) -> OvensSeen {
        let pop = sim.people();
        let (knowing, standing) = pop.ovens_now(&sim.rules().catalog);
        let c = &pop.ovens;
        let today = sim.now().day_index();
        let mut open: Vec<i64> = c.waiting.values().map(|&d| today - d).collect();
        open.sort_unstable_by(|a, b| b.cmp(a));
        OvensSeen {
            knowing,
            standing,
            waits: c.waits.clone(),
            open,
            gone: c.gone,
            not_begun: c.not_begun,
            cut_short: c.cut_short,
            held_households: c.held.len() as u32,
            most_held: c.held.values().copied().max().unwrap_or(0),
        }
    }

    /// In words: "12 households know how to build an oven, 5 ovens standing; 5 waits ended with
    /// an oven standing (median 40 days, longest 300), 7 open (longest 1100 days), 1 ended with its
    /// household gone; the keep held back an oven's wood at 3400 weighings (1200 not begun, 2200
    /// cut short) by 9 households, at most 800 at one".
    pub fn words(&self) -> String {
        let plural =
            |n: u64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let mut parts = vec![format!(
            "{} how to build an oven, {} standing",
            plural(
                u64::from(self.knowing),
                "household knows",
                "households know"
            ),
            plural(u64::from(self.standing), "oven", "ovens"),
        )];
        let mut waits = Vec::new();
        if !self.waits.is_empty() {
            let mut sorted = self.waits.clone();
            sorted.sort_unstable();
            waits.push(format!(
                "{} with an oven standing (median {} days, longest {})",
                plural(sorted.len() as u64, "wait ended", "waits ended"),
                sorted[(sorted.len() - 1) / 2],
                sorted[sorted.len() - 1]
            ));
        }
        if let Some(&longest) = self.open.first() {
            waits.push(format!(
                "{} (longest {longest} days)",
                plural(self.open.len() as u64, "wait open", "waits open"),
            ));
        }
        if self.gone > 0 {
            waits.push(format!(
                "{} with its household gone",
                plural(u64::from(self.gone), "wait ended", "waits ended"),
            ));
        }
        if waits.is_empty() {
            waits.push("no household weighed building one".to_owned());
        }
        parts.push(waits.join(", "));
        let held = self.not_begun + self.cut_short;
        parts.push(if held == 0 {
            "the keep held back no oven's wood".to_owned()
        } else {
            format!(
                "the keep held back an oven's wood at {} ({} not begun, {} cut short) by {}, at \
                 most {} at one",
                plural(held, "weighing", "weighings"),
                self.not_begun,
                self.cut_short,
                plural(u64::from(self.held_households), "household", "households"),
                self.most_held
            )
        });
        parts.join("; ")
    }
}

/// Boats and carts left behind by people who live on elsewhere over a run (the vehicle-inheritance
/// brief's A6 counter, "measure first"): those that went whole and those left, by why, at a passing
/// to an heir far off and at a move; and of those nobody held that were taken up, how many a right
/// under the revised rule would have stood against. Reported, never graded, read by no decision;
/// counted afresh after a load.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VehiclesLeftSeen {
    pub passed_far: u32,
    /// Left at a passing far off and at a move, in [`civ_agents::population::LeftKind::ALL`]'s
    /// order.
    pub at_passing: Vec<u32>,
    pub moved_along: u32,
    pub at_move: Vec<u32>,
    pub taken_up: u32,
    pub taken_up_left: u32,
    pub against_right: u32,
    pub against_right_tied: u32,
    pub by_right: u32,
    pub line_ended: u32,
    /// Would-be rights standing at the end: the vehicle stands and its household lives.
    pub standing: u32,
}

impl VehiclesLeftSeen {
    /// The count of `sim` since its counters began.
    pub fn of(sim: &Sim) -> VehiclesLeftSeen {
        let c = &sim.people().vehicles_left;
        let land = sim.land();
        let stands = |v: &civ_core::PermanentId| {
            land.boats.list.iter().any(|b| b.id == *v) || land.carts.list.iter().any(|b| b.id == *v)
        };
        VehiclesLeftSeen {
            passed_far: c.passed_far,
            at_passing: c.at_passing.to_vec(),
            moved_along: c.moved_along,
            at_move: c.at_move.to_vec(),
            taken_up: c.taken_up,
            taken_up_left: c.taken_up_left,
            against_right: c.against_right,
            against_right_tied: c.against_right_tied,
            by_right: c.by_right,
            line_ended: c.line_ended,
            standing: c
                .owed
                .iter()
                .filter(|(v, h)| stands(v) && sim.people().household(**h).is_some())
                .count() as u32,
        }
    }

    /// In words: "at passings far off 1 went whole, 2 were left (being made 1, beyond a fetch's
    /// walk 1); at moves 3 went along, 1 was left (no way 1); 2 nobody held were taken up, 1 of
    /// them left so: 1 while the household it would be owed to lived (1 by a household tied to
    /// it), 0 by that household itself; 0 would-be rights ended with their household, 1
    /// standing".
    pub fn words(&self) -> String {
        let kinds = |row: &[u32]| {
            let named: Vec<String> = civ_agents::population::LeftKind::ALL
                .iter()
                .zip(row)
                .filter(|&(_, &n)| n > 0)
                .map(|(k, n)| format!("{} {n}", left_kind_words(*k)))
                .collect();
            if named.is_empty() {
                String::new()
            } else {
                format!(" ({})", named.join(", "))
            }
        };
        let left = |row: &[u32]| row.iter().sum::<u32>();
        format!(
            "at passings far off {} went whole, {} left{}; at moves {} went along, {} left{}; {} \
             nobody held taken up, {} of them left so: {} while the household it would be owed \
             to lived ({} by a household tied to it), {} by that household itself; {} would-be \
             rights ended with their household, {} standing",
            self.passed_far,
            left(&self.at_passing),
            kinds(&self.at_passing),
            self.moved_along,
            left(&self.at_move),
            kinds(&self.at_move),
            self.taken_up,
            self.taken_up_left,
            self.against_right,
            self.against_right_tied,
            self.by_right,
            self.line_ended,
            self.standing,
        )
    }
}

/// Words for why a vehicle was left.
fn left_kind_words(kind: civ_agents::population::LeftKind) -> &'static str {
    use civ_agents::population::LeftKind;
    match kind {
        LeftKind::BeingMade => "being made",
        LeftKind::NotPulled => "not pulled on a giving-up move",
        LeftKind::Beyond => "beyond a fetch's walk",
        LeftKind::NoFuel => "within it but no fuel",
        LeftKind::NoWay => "within it but no way that day",
    }
}

/// The sewage-farm probe over a run (the sewage-farm brief's D6 probe, report only): field work
/// steps, those ended on a field holding a load, by whether a sewer is led onto it and whether the
/// worker was hired, and the would-be doses at each value of
/// [`civ_agents::population::HANDLED_SWEEP_M2_PER_H`]. Nothing is dosed. Reported, never graded;
/// counted afresh after a load.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HandledSeen {
    pub steps: u64,
    /// Indexed `[sewer led onto it][hired]`.
    pub loaded_steps: [[u64; 2]; 2],
    pub loaded_h: [[f64; 2]; 2],
    /// Indexed `[sewer][hired]`, then by the sweep.
    pub dose: [[Vec<f64>; 2]; 2],
    /// Workers who ended such a step, by whether a sewer is led onto the field.
    pub workers: [usize; 2],
    pub most: Vec<f64>,
}

impl HandledSeen {
    /// The probe of `sim` since its counters began.
    pub fn of(sim: &Sim) -> HandledSeen {
        let p = &sim.people().handled_probe;
        HandledSeen {
            steps: p.steps,
            loaded_steps: p.loaded_steps,
            loaded_h: p.loaded_h,
            dose: p.dose.map(|s| s.map(|h| h.to_vec())),
            workers: [p.workers[0].len(), p.workers[1].len()],
            most: p.most.to_vec(),
        }
    }

    /// In words: "1200 field work steps; on a farm (a sewer led onto it) 30 steps by its
    /// household's own (12.0 h) and 10 hired (4.0 h), 3 workers, would-be doses at 0.1, 1, 10,
    /// 100, 1000 m²/h: own 0.012, 0.12, 1.2, 12, 50, hired …; on other loaded fields none; most
    /// in one step 0.004, …; nothing dosed".
    pub fn words(&self) -> String {
        let sweep: Vec<String> = civ_agents::population::HANDLED_SWEEP_M2_PER_H
            .iter()
            .map(|v| format!("{v}"))
            .collect();
        let doses = |d: &[f64]| d.iter().map(|x| sig(*x)).collect::<Vec<_>>().join(", ");
        let side = |s: usize, name: &str| {
            let n = self.loaded_steps[s];
            if n[0] + n[1] == 0 {
                return format!("{name}: none");
            }
            format!(
                "{name}: {} steps by its household's own ({:.1} h) and {} hired ({:.1} h), {} \
                 workers; own {}; hired {}",
                n[0],
                self.loaded_h[s][0],
                n[1],
                self.loaded_h[s][1],
                self.workers[s],
                doses(&self.dose[s][0]),
                doses(&self.dose[s][1]),
            )
        };
        format!(
            "{} field work steps; would-be doses at {} m²/h; {}; {}; most in one step {}; nothing \
             dosed",
            self.steps,
            sweep.join(", "),
            side(1, "on a farm (a sewer led onto it)"),
            side(0, "on other fields holding a load"),
            doses(&self.most),
        )
    }
}

/// `x` to three significant figures, plainly: "0", "0.0123", "1.23", "123", "12300".
fn sig(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let digits = 2 - x.abs().log10().floor() as i32;
    if digits <= 0 {
        format!("{x:.0}")
    } else {
        format!("{x:.*}", digits as usize)
    }
}

/// A world's land at the end of a run (M8c slice CX, ADR-0030 §7), by research 10-08 §1.1's
/// quantities with their denominators: each settlement's residents against its footprint (the
/// least rectangle about every plot of its households, streets and open ground within) and
/// against its home plots; what was paid for ground over the run; each plan in force, its ground
/// reserved, its parcels and those given, the buildings begun on its ground, those no case names
/// and the cases waiting to be heard; and what households reckoned their plots worth, the hours
/// a year the chosen saved over the next best, by walk to the hearth.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LandSeen {
    /// Each settlement: its name, residents, footprint and home plots, hectares.
    pub settlements: Vec<(String, u32, f64, f64)>,
    /// Ground fees and ground rents paid over the run, kcal.
    pub fees_kcal: f64,
    pub rents_kcal: f64,
    /// Each plan in force: its ground reserved, hectares; parcels; given; encroachments; those
    /// no case names; cases open.
    pub plans: Vec<(f64, u32, u32, u32, u32, u32)>,
    /// Plots chosen with a receipt, by walk to their settlement's hearth (under 100 m, 100 to
    /// 300, beyond), and the hours a year they saved over the next best, summed.
    pub reckoned: [(u32, f64); 3],
}

/// The walks to the hearth a plot's reckoned worth is told by, metres.
pub const RECKONED_BANDS_M: [f32; 2] = [100.0, 300.0];

impl LandSeen {
    /// What world `sim` holds now.
    pub fn of(sim: &Sim) -> LandSeen {
        use civ_agents::crime::CaseStage;
        let (land, people) = (sim.land(), sim.people());
        let catalog = &sim.rules().catalog;
        let mut seen = LandSeen::default();
        let settlement_of =
            |p: &civ_land::Plot| people.household(p.household).and_then(|x| x.settlement);
        for s in &land.settlements {
            let plots: Vec<&civ_land::Plot> = land
                .plots
                .iter()
                .filter(|p| settlement_of(p) == Some(s.id))
                .collect();
            let (footprint, homes) = civ_sim::frames::land::ground_ha(sim, s.id);
            seen.settlements
                .push((s.name.clone(), people.residents(s.id), footprint, homes));
            for p in &plots {
                let Some(r) = p.receipt else {
                    continue;
                };
                let (x, y) = p.rect.centre_m();
                let m = (x - s.hearth_m.0).hypot(y - s.hearth_m.1);
                let band = RECKONED_BANDS_M.iter().filter(|&&b| m >= b).count();
                seen.reckoned[band].0 += 1;
                seen.reckoned[band].1 += f64::from((r.next_hours - r.hours).max(0.0));
            }
        }
        let kcal = |channel| {
            catalog
                .goods
                .iter()
                .enumerate()
                .map(|(g, d)| people.transfers.get(channel, g) * d.kcal_per_kg)
                .sum::<f64>()
        };
        seen.fees_kcal = kcal(civ_agents::ledger::Channel::GroundFee);
        seen.rents_kcal = kcal(civ_agents::ledger::Channel::GroundRent);
        for polity in &people.polities {
            for (law, laid) in polity.plans_in_force() {
                let given = land
                    .plots
                    .iter()
                    .filter(|p| p.allotted.is_some_and(|a| a.law == law))
                    .count() as u32;
                let begun: Vec<_> = polity
                    .encroachments
                    .iter()
                    .filter(|e| e.law == law)
                    .collect();
                let unnamed = begun
                    .iter()
                    .filter(|e| {
                        !people
                            .order
                            .cases
                            .iter()
                            .any(|c| c.building == Some(e.building))
                    })
                    .count() as u32;
                let open = people
                    .order
                    .cases
                    .iter()
                    .filter(|c| c.law == law && c.building.is_some())
                    .filter(|c| c.stage == CaseStage::Open)
                    .count() as u32;
                seen.plans.push((
                    laid.layout.reserved_m2() / 1e4,
                    laid.layout.parcels.len() as u32,
                    given,
                    begun.len() as u32,
                    unnamed,
                    open,
                ));
            }
        }
        seen
    }

    /// In words: each settlement's densities, what ground was paid for, each plan's shares and
    /// what plots were reckoned worth by walk; "" when no settlement stands.
    pub fn words(&self) -> String {
        let mut parts: Vec<String> = self
            .settlements
            .iter()
            .filter(|s| s.1 > 0)
            .map(|(name, residents, footprint, homes)| {
                let per = |ha: f64| {
                    if ha > 0.0 {
                        format!("{:.0}", f64::from(*residents) / ha)
                    } else {
                        "-".to_owned()
                    }
                };
                format!(
                    "{name} {residents} residents, {} a hectare of its {footprint:.1} ha \
                     footprint and {} of its {homes:.2} ha of home plots",
                    per(*footprint),
                    per(*homes)
                )
            })
            .collect();
        if parts.is_empty() {
            return String::new();
        }
        parts.push(format!(
            "ground paid for: {:.0} kcal in fees, {:.0} in rents",
            self.fees_kcal, self.rents_kcal
        ));
        for (reserved, parcels, given, begun, unnamed, open) in &self.plans {
            parts.push(format!(
                "a plan reserving {reserved:.2} ha, {given} of {parcels} parcels given, {begun} \
                 buildings begun on its ground ({unnamed} no case names, {open} cases waiting)"
            ));
        }
        let bands = ["under 100 m", "100-300 m", "beyond 300 m"];
        let reckoned: Vec<String> = self
            .reckoned
            .iter()
            .zip(bands)
            .filter(|((n, _), _)| *n > 0)
            .map(|((n, h), band)| {
                format!(
                    "{band} from the hearth {:.1} h a year over {n}",
                    h / f64::from(*n)
                )
            })
            .collect();
        if !reckoned.is_empty() {
            parts.push(format!(
                "plots reckoned worth, saved over the next best: {}",
                reckoned.join(", ")
            ));
        }
        parts.join("; ")
    }
}

/// A world's travel over a run, all its settlements and years together (M8b slice CR, first
/// part; see [`civ_agents::travel`]).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TravelSeen {
    /// Residents' days by occupation (in [`civ_agents::travel::Occupation::ALL`] order) and band
    /// of the day's travel.
    pub days: Vec<Vec<u32>>,
    /// Residents' minutes of travel by occupation.
    pub minutes: Vec<f64>,
    /// Trips and their minutes by purpose, in words, most minutes first.
    pub purposes: Vec<(String, u32, f64)>,
    /// Trips and their minutes by mode (in [`civ_agents::travel::Mode::ALL`] order).
    pub modes: Vec<(u32, f64)>,
    /// Waits at bottlenecks and their minutes.
    pub waits: (u32, f64),
}

impl TravelSeen {
    /// What `travel` held, all settlements and years together.
    pub fn of(travel: &civ_agents::travel::Travel) -> TravelSeen {
        use civ_agents::travel::{BANDS, Mode, Occupation};
        let mut seen = TravelSeen {
            days: vec![vec![0; BANDS]; Occupation::ALL.len()],
            minutes: vec![0.0; Occupation::ALL.len()],
            modes: vec![(0, 0.0); Mode::ALL.len()],
            ..TravelSeen::default()
        };
        let mut purposes: BTreeMap<u8, (u32, f64)> = BTreeMap::new();
        for y in travel.years.values() {
            for (o, row) in y.days.iter().enumerate() {
                for (b, n) in row.iter().enumerate() {
                    seen.days[o][b] += n;
                }
                seen.minutes[o] += y.minutes[o];
            }
            for (&code, t) in &y.purposes {
                let e = purposes.entry(code).or_default();
                e.0 += t.trips;
                e.1 += t.minutes;
            }
            for (m, t) in y.modes.iter().enumerate() {
                seen.modes[m].0 += t.trips;
                seen.modes[m].1 += t.minutes;
            }
            seen.waits.0 += y.waits.trips;
            seen.waits.1 += y.waits.minutes;
        }
        seen.purposes = purposes
            .into_iter()
            .map(|(code, (trips, minutes))| {
                let name = civ_agents::params::Behavior::ALL
                    .get(usize::from(code))
                    .map_or("other", |b| b.name());
                (name.to_owned(), trips, minutes)
            })
            .collect();
        seen.purposes
            .sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        seen
    }

    fn join(&mut self, o: &TravelSeen) {
        if self.days.is_empty() {
            *self = o.clone();
            return;
        }
        for (a, b) in self.days.iter_mut().zip(&o.days) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
        for (a, b) in self.minutes.iter_mut().zip(&o.minutes) {
            *a += b;
        }
        for (a, b) in self.modes.iter_mut().zip(&o.modes) {
            a.0 += b.0;
            a.1 += b.1;
        }
        for (name, trips, minutes) in &o.purposes {
            match self.purposes.iter_mut().find(|p| &p.0 == name) {
                Some(p) => {
                    p.1 += trips;
                    p.2 += minutes;
                }
                None => self.purposes.push((name.clone(), *trips, *minutes)),
            }
        }
        self.purposes
            .sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        self.waits.0 += o.waits.0;
        self.waits.1 += o.waits.1;
    }

    /// In words: each occupation's median and mean day of travel, the purposes most minutes went
    /// to, the modes' shares of trips, and the waits.
    pub fn words(&self) -> String {
        use civ_agents::travel::{Mode, Occupation, band_words as band};
        let mut parts = Vec::new();
        for (o, occ) in Occupation::ALL.iter().enumerate() {
            let row = &self.days[o];
            let all: u32 = row.iter().sum();
            if all == 0 {
                continue;
            }
            let mut acc = 0;
            let median = row
                .iter()
                .position(|&n| {
                    acc += n;
                    2 * acc >= all
                })
                .unwrap_or(0);
            parts.push(format!(
                "{}: a median day {}, {:.0} min on average",
                occ.name(),
                band(median),
                self.minutes[o] / f64::from(all)
            ));
        }
        let all_minutes: f64 = self.purposes.iter().map(|p| p.2).sum();
        if all_minutes > 0.0 {
            let top: Vec<String> = self
                .purposes
                .iter()
                .take(4)
                .map(|(n, _, m)| format!("{n} {:.0}%", 100.0 * m / all_minutes))
                .collect();
            parts.push(format!("travel time by purpose {}", top.join(", ")));
        }
        let trips: u32 = self.modes.iter().map(|m| m.0).sum();
        if trips > 0 {
            let shares: Vec<String> = Mode::ALL
                .iter()
                .zip(&self.modes)
                .filter(|(_, m)| m.0 > 0)
                .map(|(mode, m)| {
                    format!(
                        "{} {:.1}%",
                        mode.name(),
                        100.0 * f64::from(m.0) / f64::from(trips)
                    )
                })
                .collect();
            parts.push(format!("trips {}", shares.join(", ")));
        }
        parts.push(format!(
            "{} waits at bottlenecks, {:.0} min in all",
            self.waits.0, self.waits.1
        ));
        parts.join("; ")
    }
}

/// One row of §4.7.
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    /// What is checked.
    pub name: &'static str,
    /// How it is measured.
    pub measure: &'static str,
    /// What passes.
    pub threshold: &'static str,
    /// Where the threshold comes from.
    pub source: &'static str,
    /// How it came out.
    pub grade: Grade,
    /// What was seen, or why the row does not apply yet.
    pub text: String,
}

impl Row {
    fn new(name: &'static str, measure: &'static str, threshold: &'static str) -> Row {
        Row {
            name,
            measure,
            threshold,
            source: "",
            grade: Grade::Gray,
            text: String::new(),
        }
    }

    fn source(mut self, source: &'static str) -> Row {
        self.source = source;
        self
    }

    fn graded(mut self, grade: Grade, text: String) -> Row {
        self.grade = grade;
        self.text = text;
        self
    }
}

/// The whole dashboard.
#[derive(Clone, Debug, Serialize)]
pub struct Dashboard {
    /// The engine's version.
    pub version: &'static str,
    /// The content's fingerprint.
    pub content: String,
    /// How the worlds advanced.
    pub mode: &'static str,
    /// The landscape.
    pub preset: &'static str,
    /// Cells per side.
    pub size: u32,
    /// Years each world lived.
    pub years: u32,
    /// Founding groups each world was made with.
    pub groups: u32,
    /// Seconds the whole took.
    pub seconds: f64,
    /// The worlds, by seed.
    pub worlds: Vec<WorldRun>,
    /// The rows of §4.7.
    pub rows: Vec<Row>,
}

impl Dashboard {
    /// Whether it passed: no red row, and no world failed a check.
    pub fn passed(&self) -> bool {
        !self.rows.iter().any(|r| r.grade == Grade::Red)
            && self.worlds.iter().all(|w| w.failures.is_empty())
    }

    /// The rows counted by grade, a grey row never as a pass: "3 passed, 1 amber, 4 not yet
    /// applicable, 1 failed".
    pub fn summary(&self) -> String {
        let count = |g: Grade| self.rows.iter().filter(|r| r.grade == g).count();
        let mut parts = vec![format!("{} passed", count(Grade::Green))];
        if count(Grade::Amber) > 0 {
            parts.push(format!("{} amber", count(Grade::Amber)));
        }
        parts.push(format!("{} not yet applicable", count(Grade::Gray)));
        if count(Grade::Red) > 0 {
            parts.push(format!("{} failed", count(Grade::Red)));
        }
        let failed = self
            .worlds
            .iter()
            .filter(|w| !w.failures.is_empty())
            .count();
        if failed > 0 {
            parts.push(format!(
                "{failed} of {} worlds failed a check",
                self.worlds.len()
            ));
        }
        parts.join(", ")
    }
}

/// Runs the five worlds (or only `options.only`), as many at a time as there are cores, reporting
/// each as it finishes; keeps each one's saves at every tenth year's end under `saves` if given;
/// and grades them (all five only: one world alone is graded with the others by [`combine`]).
pub fn run(
    content: &ContentRegistry,
    options: DashboardOptions,
    saves: Option<&Path>,
    report: &(dyn Fn(&WorldRun) + Sync),
) -> Dashboard {
    let started = Instant::now();
    let seeds: Vec<u64> = options
        .only
        .map_or_else(|| (1..=WORLDS).collect(), |s| vec![s]);
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(seeds.len())
        .max(1);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(&seed) = seeds.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let world = run_one(content, options, seed, saves);
                    report(&world);
                    results
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push(world);
                }
            });
        }
    });
    let mut worlds = results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    worlds.sort_by_key(|w| w.seed);
    let rows = if options.only.is_none() {
        grade(&worlds, options.years)
    } else {
        Vec::new()
    };
    Dashboard {
        version: env!("CARGO_PKG_VERSION"),
        content: content.fingerprint_hex(),
        mode: MODE,
        preset: PRESET,
        size: options.size,
        years: options.years,
        groups: options.groups,
        seconds: started.elapsed().as_secs_f64(),
        worlds,
        rows,
    }
}

/// A dashboard's report read back from its JSON: one world's, as `dashboard --only` writes it,
/// to be combined with the others' ([`combine`]). Its rows are not read: they are graded again.
///
/// Every number comes back exactly (`serde_json`'s `float_roundtrip`). JSON has no NaN and no
/// infinity: `serde_json` writes either as `null`. None is expected in a world's report; a number
/// that must be there refuses to be read from `null`, so such a report is refused, not graded. Only
/// an optional one would come back as none, and none of those grades a row better for being `null`
/// where it was a number. A field missing altogether is refused, an optional one too ([`present`]).
#[derive(Clone, Debug, Deserialize)]
pub struct Part {
    /// The engine's version.
    pub version: String,
    /// The content's fingerprint.
    pub content: String,
    /// How the worlds advanced.
    pub mode: String,
    /// The landscape.
    pub preset: String,
    /// Cells per side.
    pub size: u32,
    /// Years each world lived.
    pub years: u32,
    /// Founding groups each world was made with.
    pub groups: u32,
    /// Seconds it took.
    pub seconds: f64,
    /// Its worlds.
    pub worlds: Vec<WorldRun>,
}

/// The dashboard of the worlds the reports `parts` hold, each lived alone (`dashboard --only`),
/// graded together by [`grade`] as [`run`] grades the five lived at once: the reports must be of
/// this version, the same content, size, years and founding groups, and hold each of the
/// [`WORLDS`] seeds once. Of the worlds' identities it asks nothing: five lived at once draw a
/// fresh one each, or all take the one given, and either is a dashboard; each world's report
/// carries its own, so that any of them can be made again. Its seconds are the longest part's, the
/// parts having lived side by side.
///
/// **The version does not tell two builds apart:** it is the package's, which stays the same from
/// commit to commit. A report that lacks a field this build reads is refused, but any other from
/// another build of the same content is not noticed: combine only reports of one build, as the
/// weekly workflow's are.
pub fn combine(parts: Vec<Part>) -> Result<Dashboard, String> {
    let first = parts.first().ok_or("no reports to combine")?;
    let (content, size, years) = (first.content.clone(), first.size, first.years);
    let groups = first.groups;
    let version = env!("CARGO_PKG_VERSION");
    for p in &parts {
        if p.version != version || p.mode != MODE || p.preset != PRESET {
            return Err(format!(
                "a report of version {} ({}, {}) cannot be combined by version {version} ({MODE}, \
                 {PRESET})",
                p.version, p.mode, p.preset
            ));
        }
        if (p.content.as_str(), p.size, p.years) != (content.as_str(), size, years) {
            return Err(format!(
                "reports of different content, sizes or years: {} at {}² cells for {} years \
                 against {content} at {size}² cells for {years} years",
                p.content, p.size, p.years
            ));
        }
        if p.groups != groups {
            return Err(format!(
                "reports of worlds founded by different numbers of groups: {} against {groups}",
                p.groups
            ));
        }
    }
    let seconds = parts.iter().map(|p| p.seconds).fold(0.0, f64::max);
    let mut worlds: Vec<WorldRun> = parts.into_iter().flat_map(|p| p.worlds).collect();
    worlds.sort_by_key(|w| w.seed);
    let seeds: Vec<u64> = worlds.iter().map(|w| w.seed).collect();
    if seeds != (1..=WORLDS).collect::<Vec<u64>>() {
        return Err(format!(
            "the dashboard needs each of the worlds 1 to {WORLDS} once; the reports hold {seeds:?}"
        ));
    }
    let rows = grade(&worlds, years);
    Ok(Dashboard {
        version,
        content,
        mode: MODE,
        preset: PRESET,
        size,
        years,
        groups,
        seconds,
        worlds,
        rows,
    })
}

fn run_one(
    content: &ContentRegistry,
    options: DashboardOptions,
    seed: u64,
    saves: Option<&Path>,
) -> WorldRun {
    let started = Instant::now();
    // The content's regimes in turn, by seed, as the smoke takes them.
    let regimes = &content.catalog.regimes;
    let regime = regimes
        .get((seed.max(1) - 1) as usize % regimes.len().max(1))
        .map_or_else(
            || (String::new(), String::new()),
            |r| (r.id.clone(), r.name.clone()),
        );
    let mut world = WorldRun {
        seed,
        regime: regime.1,
        ..WorldRun::default()
    };
    let request = NewWorld {
        name: format!("Dashboard {seed}"),
        seed,
        preset_id: PRESET.to_owned(),
        size_cells: options.size,
        band_size: 0,
        neighbours: vec![0; options.groups.saturating_sub(1) as usize],
        neighbours_known: false,
        start_id: String::new(),
        cultures: Vec::new(),
        regime_id: regime.0,
    };
    let created = match options.identity {
        Some(id) => Sim::create_for_tests(&request, content, id),
        None => Sim::create(&request, content, &mut |_| {}, &AtomicBool::new(false)),
    };
    match created {
        Err(e) => world.failures.push(format!("generation failed: {e}")),
        Ok(mut sim) => {
            // Each world draws a fresh identity, which orders the events of an instant: kept, so
            // that a world seen to fail can be lived again exactly.
            world.identity = sim.meta().world_id_hex();
            world
                .failures
                .extend(smoke::check_people(&mut sim, content));
            if world.failures.is_empty() {
                live(&mut sim, options, saves, &mut world);
            }
        }
    }
    world.seconds = started.elapsed().as_secs_f64();
    world
}

/// Counts the structural failures for the failures row. What the observer's shaking brought down
/// is its row's, not this one's (ADR-0031 §4): its entries are told at the minute it shook.
pub(crate) fn count_failures(sim: &Sim, world: &mut WorldRun) {
    let shaken_at: Vec<civ_core::SimTime> = sim
        .people()
        .quakes
        .list
        .iter()
        .filter(|q| !q.origin.natural())
        .map(|q| q.at)
        .collect();
    for e in &sim.people().chronicle {
        if e.kind == civ_agents::ChronicleKind::BuildingFailed && !shaken_at.contains(&e.at) {
            // An entry names its household's first member, when it had anyone living.
            if e.people.is_empty() {
                world.empty_failures += 1;
            } else {
                world.lived_failures += 1;
                world
                    .lived_failed
                    .push((e.at.date().year, format!("{}, {} killed", e.name, e.number)));
            }
        }
    }
}

/// Lives the world its years a day at a time at Max, from the first midnight after its first
/// month, checking each year's end.
fn live(sim: &mut Sim, options: DashboardOptions, saves: Option<&Path>, world: &mut WorldRun) {
    let years = options.years;
    let to_max = sim
        .set_speed(SPEED_MAX)
        .map_err(|e| e.to_string())
        .and_then(|()| sim.advance_to_midnight().map_err(|e| e.to_string()));
    if let Err(e) = to_max {
        world.failures.push(format!("the clock stopped: {e}"));
        return;
    }
    let mut run = LongRun::begin(sim);
    world.founders = run.founders;
    let start = sim.now().minutes();
    let mut most = run.founders;
    let dir = saves.map(|d| d.join(format!("dashboard-{}", world.seed)));
    // Each field's harvest of each calendar year, counted once (a soil keeps its last few).
    let mut reaped: std::collections::BTreeSet<(PermanentId, i32)> =
        std::collections::BTreeSet::new();
    let mut harvest_kg = 0.0;
    for y in 1..=years {
        if let Err(e) = run.live_to(sim, start + i64::from(y) * MINUTES_PER_YEAR) {
            world
                .failures
                .push(format!("the clock stopped in year {y}: {e}"));
            break;
        }
        world.failures.extend(run.year_end(sim, y));
        for f in &sim.land().fields {
            for r in &f.soil.record {
                if reaped.insert((f.id, r.year)) {
                    harvest_kg += f64::from(r.kg_per_ha) * f.area_ha();
                }
            }
        }
        let living = sim.people().living();
        world.people.push(living);
        world.fires.household_years += sim.people().households.len() as u64;
        most = most.max(living);
        if living < KEEP && world.ended.is_none() {
            world.ended = Some(format!("fell to {living} in year {y}, from {most} at most"));
        }
        if y % 10 == 0 {
            world.regimes_by_decade.push((
                y,
                regimes_of(sim).into_iter().map(|(name, _)| name).collect(),
            ));
        }
        if (y % 10 == 0 || options.keep_from.is_some_and(|from| y >= from))
            && let Some(dir) = &dir
        {
            let kept = SaveDir::create(dir, SAVE_EXTENSION)
                .map_err(|e| e.to_string())
                .and_then(|saves| {
                    persist::save(sim, &saves, SaveKind::Manual, &format!("year {y}"))
                        .map_err(|e| e.to_string())
                });
            match kept {
                Ok(saved) => world.saves.push(saved.path),
                Err(e) => world.failures.push(format!("the save of year {y}: {e}")),
            }
        }
    }
    world.lived_building_months = run.lived_building_months;
    count_failures(sim, world);
    // The largest settlement's Gini of goods at each year's end.
    let mut by_year: BTreeMap<i64, (f64, u32)> = BTreeMap::new();
    for w in &sim.people().wealth_years {
        let s = &w.spread;
        let e = by_year.entry(w.year).or_insert((s.gini_goods, s.people));
        if s.people > e.1 {
            *e = (s.gini_goods, s.people);
        }
    }
    world.gini = by_year.into_iter().map(|(y, (g, p))| (y, g, p)).collect();
    world.crime = CrimeSeen::of(&sim.people().order);
    world.crime.count_breaches(
        sim.people()
            .polities
            .iter()
            .flat_map(|p| &p.stubble_breaches),
    );
    world.justice = JusticeSeen::of(&sim.people().order);
    world.justice.count_breaches(
        &sim.people().order,
        sim.people()
            .polities
            .iter()
            .flat_map(|p| &p.stubble_breaches),
    );
    world.water = WaterSeen::of(sim);
    world.fires.count(sim);
    world.floods.count(sim);
    world.shaking.count(sim);
    world.epidemics = std::mem::take(&mut run.epidemics);
    world.epidemics.finish(sim);
    world.settlements = sim
        .land()
        .settlements
        .iter()
        .map(|s| (s.name.clone(), sim.people().residents(s.id)))
        .collect();
    world.accounting = run.accounting.clone();
    world.moves = run.moves;
    world.giving_up = GivingUpSeen::of(sim);
    world.wanted = WantedSeen::of(sim);
    world.ferry = FerrySeen::of(sim);
    world.vitals = VitalsSeen::of(sim, start);
    world.contacts = sim
        .people()
        .contacts
        .years
        .values()
        .fold((0, 0.0, 0), |(v, h, m), c| {
            (v + c.visits, h + c.minutes as f64 / 60.0, m + c.marriages)
        });
    world.between = Between::of(sim);
    world.travel = TravelSeen::of(&sim.people().travel);
    world.land = LandSeen::of(sim);
    world.margins = MarginsSeen::of(sim);
    world.margins.harvest_kg = harvest_kg;
    world.hearths = HearthsSeen::of(sim);
    world.ovens = OvensSeen::of(sim);
    world.vehicles_left = VehiclesLeftSeen::of(sim);
    world.handled = HandledSeen::of(sim);
    let name = |id| {
        sim.land()
            .settlements
            .iter()
            .find(|x| x.id == id)
            .map_or_else(|| format!("settlement {id}"), |x| x.name.clone())
    };
    world.trade = crate::trade::pairs(&sim.people().convergence, &sim.people().contacts)
        .into_iter()
        .map(|p| (name(p.a), name(p.b), p))
        .collect();
    world.neighbours = crate::crossings::pairs(sim)
        .into_iter()
        .map(|p| (name(p.a), name(p.b), p))
        .collect();
    world.labels = sim
        .people()
        .polities
        .iter()
        .map(|p| {
            let l = civ_sim::labels::label_of(sim, p);
            if l.modifiers.is_empty() {
                l.in_prose()
            } else {
                format!("{} ({})", l.in_prose(), l.modifiers.join("; "))
            }
        })
        .collect();
    world.regimes = regimes_of(sim);
    for c in run.economy.grade(sim) {
        let seen = Some((c.grade, c.text.clone()));
        match c.name {
            "stocks" => world.stocks = seen,
            "asks" => world.asks = seen,
            "workshops" => world.workshops = seen,
            _ => {}
        }
    }
}

/// Grades the worlds' runs of `years` years against §4.7.
pub fn grade(worlds: &[WorldRun], years: u32) -> Vec<Row> {
    vec![
        population(worlds, years),
        vitals(worlds),
        food_prices(worlds),
        gini(worlds),
        firm_sizes(worlds),
        failures(worlds),
        settlement_sizes(worlds),
        contacts(worlds, years),
        moves(worlds),
        convergence(worlds),
        neighbours(worlds),
        accounting(worlds),
        crime(worlds),
        justice(worlds),
        water(worlds),
        epidemics(worlds),
        fires(worlds),
        floods(worlds),
        shaking(worlds),
        regimes(worlds),
        travel(worlds),
        land(worlds),
        margins(worlds),
        cut_off(worlds),
        ferrying(worlds),
        hearths(worlds),
        ovens(worlds),
        vehicles_left(worlds),
        handled(worlds),
    ]
}

/// Crossings wanted, each world (the ferry brief, stage 1, §6.2): households and settlements
/// holding options dropped for want of a walk across a river nobody wades, the days wanted and
/// hours held, by kind, and the busiest near banks. Reported, never graded; beside it, the map-edge
/// fix's own report of the settlements no walk joins.
fn cut_off(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Cut off by water",
        "households holding crossings wanted (errands, visits, moves, hired work, ground to dig \
         across a river nobody wades), days wanted and hours, the busiest near banks",
        "reported",
    )
    .source("docs/briefs/ferry.md §6; ADR-0029 §5");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.wanted.words()))
        .collect();
    let text = if parts.is_empty() {
        "no world was lived".to_owned()
    } else {
        format!("reported, not graded: {}", parts.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// Ferrying one's own across, each world (the ferry brief §7.12, stage 2): households' own boats,
/// their crossings, the options a held boat left out, the crossings found impossible or closed on
/// a holder, and the stays across. Reported, never graded.
fn ferrying(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Ferrying",
        "households' own boats across the water: crossings, options left out for a held boat, \
         crossings found no boat or closed on a holder, person-days across",
        "reported",
    )
    .source("docs/briefs/ferry.md §7.12; ADR-0029 §5");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.ferry.words()))
        .collect();
    let text = if parts.is_empty() {
        "no world was lived".to_owned()
    } else {
        format!("reported, not graded: {}", parts.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// Births, deaths and the ages they came at, each world (plan §8 32, second item): reported,
/// never graded. What the Population row cannot show: a world can keep its band while a fifth of
/// it dies in a year.
fn vitals(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Vital rates",
        "births and deaths a thousand person-years, deaths before one, life expectancy at birth, \
         the worst year's deaths, mothers dying in childbirth attended and not",
        "every world's worst year within its mean yearly deaths plus a severe famine's excess \
         (4.6 points); the rest reported",
    )
    .source("research 05-01 §2.1, 05-02 §4.4 (a severe famine near 4.6 % excess deaths), 05-05 §1.5; ADR-0035; docs/briefs/dashboard-grades.md §6");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.vitals.words()))
        .collect();
    if parts.is_empty() {
        return row.graded(Grade::Gray, "no world was lived".to_owned());
    }
    let judged: Vec<(u64, u32, f64, f64)> = worlds
        .iter()
        .filter_map(|w| {
            let (year, share) = w.vitals.worst_year?;
            let mean = w.vitals.mean_deaths()?;
            Some((w.seed, year, share, mean))
        })
        .collect();
    let beyond: Vec<String> = judged
        .iter()
        .filter(|(_, _, share, mean)| *share > mean + WORST_YEAR_EXCESS)
        .map(|(seed, year, share, mean)| {
            format!(
                "world {seed}'s year {year}, {:.1} % dying against a mean of {:.1} %",
                100.0 * share,
                100.0 * mean
            )
        })
        .collect();
    let (grade, verdict) = if judged.is_empty() {
        (Grade::Gray, "no world lived a whole year".to_owned())
    } else if beyond.is_empty() {
        (
            Grade::Green,
            "no world's worst year beyond a severe famine's excess".to_owned(),
        )
    } else {
        (
            Grade::Amber,
            format!("worse than a severe famine: {}", beyond.join("; ")),
        )
    };
    row.graded(grade, format!("{verdict}; {}", parts.join("; ")))
}

/// A severe famine's excess deaths, a share of the people (research 05-02 §4.4, Somalia
/// 2010–12): how far a world's worst year may stand above its mean before Vital rates is amber
/// (`docs/briefs/dashboard-grades.md` §6).
pub const WORST_YEAR_EXCESS: f64 = 0.046;

/// Reaping hired, grain gleaned by who could earn and who could not, fuel traded and the laws
/// keeping the stubble (§8 18, first), each world: reported, never graded, with no tolerance
/// until a long run is seen. What the notables' gate cannot measure of the newest livelihoods.
fn margins(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Harvest margins",
        "the harvest and the share of it gleaned; reaping hired, gleaning by who could earn, \
         fuel sold and bartered, stubble laws",
        "every world that reaped gleaned 0.5 % to 5 % of its harvest; the rest reported",
    )
    .source(
        "research 08-10 §1.3, 08-16 §1.4, 08-22 §1, §3, §4; docs/briefs/dashboard-grades.md §2",
    );
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.margins.words()))
        .collect();
    if parts.is_empty() {
        return row.graded(Grade::Gray, "no world was lived".to_owned());
    }
    let shares: Vec<(u64, f64)> = worlds
        .iter()
        .filter_map(|w| Some((w.seed, w.margins.gleaned_share()?)))
        .collect();
    let outside: Vec<String> = shares
        .iter()
        .filter(|(_, share)| !GLEANED_SHARE.contains(share))
        .map(|(seed, share)| format!("world {seed} gleaned {:.2} %", 100.0 * share))
        .collect();
    let (grade, verdict) = if shares.is_empty() {
        (Grade::Gray, "no world reaped".to_owned())
    } else if outside.is_empty() {
        (
            Grade::Green,
            "every world gleaned 0.5 % to 5 % of its harvest".to_owned(),
        )
    } else {
        (
            Grade::Amber,
            format!(
                "outside 0.5 % to 5 % of the harvest: {}",
                outside.join(", ")
            ),
        )
    };
    row.graded(grade, format!("{verdict}; {}", parts.join("; ")))
}

/// The share of a harvest gleaned that Harvest margins holds green: research 08-22 §3's 2–3 %
/// (design prior 2 %), widened for a small sample and for gleaning that stops when nobody needs
/// it (`docs/briefs/dashboard-grades.md` §2). Nothing gleaned of a harvest is outside it.
pub const GLEANED_SHARE: std::ops::RangeInclusive<f64> = 0.005..=0.05;

/// Meals by a fire lit only for them, below the wood of a household's next day of meals
/// (ADR-0033 §1, amended 2026-12-16), each world: reported, never graded.
fn hearths(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Hearths lit for meals",
        "meals by a fire lit only for them, the wood of their dishes and the kcal eaten",
        "reported",
    )
    .source("ADR-0033 §1 (amended 2026-12-16); research 08-23 §4, 08-24 §1, §5");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.hearths.words()))
        .collect();
    let text = if parts.is_empty() {
        "no world was lived".to_owned()
    } else {
        format!("reported, not graded: {}", parts.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// Ovens and the hearth's keep, each world (`docs/briefs/cooking-fuel.md` §3.6 (a)'s count): who
/// knows how to build one, ovens standing, the days from a household's first weighing to its oven
/// standing, and how often the keep held back its wood. Reported, never graded.
fn ovens(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Ovens and the keep",
        "households knowing how to build an oven, ovens standing, the days from a household's \
         first weighing of building one to its oven standing, and the weighings at which the \
         hearth's keep held back its wood",
        "reported",
    )
    .source("docs/briefs/cooking-fuel.md §3.6 (a), §7; research 08-23 §6, 11-13 §1.2");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.ovens.words()))
        .collect();
    let text = if parts.is_empty() {
        "no world was lived".to_owned()
    } else {
        format!("reported, not graded: {}", parts.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// Boats and carts left behind, each world (the vehicle-inheritance brief's A6 counter, "measure
/// first"). Reported, never graded.
fn vehicles_left(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Vehicles left behind",
        "boats and carts that did not go whole with people who live on elsewhere, at a passing \
         to an heir far off and at a move, by why; and those nobody held taken up while the \
         household a right would be owed to lived",
        "reported",
    )
    .source("docs/briefs/deferred-mechanisms.md A6; research 04-13 §5.2, 05-06 §1.1");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.vehicles_left.words()))
        .collect();
    let text = if parts.is_empty() {
        "no world was lived".to_owned()
    } else {
        format!("reported, not graded: {}", parts.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// The sewage-farm probe, each world (the sewage-farm brief's D6 probe): how often a load and a
/// worker meet on a field, and the doses a sweep of the ground an hour's work brings to hand would
/// give. Nothing is dosed. Reported, never graded.
fn handled(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Field work on loaded ground",
        "field work steps ended on a field holding a load, on a sewage farm and elsewhere, by \
         the field's own household and hired hands, and the would-be doses at a sweep of the \
         ground an hour's work handles",
        "reported",
    )
    .source("docs/briefs/deferred-mechanisms.md D3, D6; research 12-12 §3, §6");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| format!("world {}: {}", w.seed, w.handled.words()))
        .collect();
    let text = if parts.is_empty() {
        "no world was lived".to_owned()
    } else {
        format!("reported, not graded: {}", parts.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// Densities, what was paid for ground, plans' shares and reckoned values (M8c slice CX,
/// ADR-0030 §7: "measured, never set"), every world: reported, never graded, with no tolerance
/// until a run is seen.
fn land(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Land",
        "densities, ground paid for, plans' shares, plots' reckoned worth by walk to the hearth",
        "every settlement standing at the end 1 to 1,000 people a hectare of its footprint; \
         ground paid for and plans' shares reported",
    )
    .source("ADR-0030 §7; research 10-08 §1.1; docs/briefs/dashboard-grades.md §2");
    let parts: Vec<String> = worlds
        .iter()
        .map(|w| w.land.words())
        .filter(|t| !t.is_empty())
        .collect();
    if parts.is_empty() {
        return row.graded(Grade::Gray, "no settlement stood at the end".to_owned());
    }
    let mut judged = 0;
    let mut outside = Vec::new();
    for w in worlds {
        for (name, residents, footprint, _) in &w.land.settlements {
            if *residents == 0 || *footprint <= 0.0 {
                continue;
            }
            judged += 1;
            let density = f64::from(*residents) / footprint;
            if !FOOTPRINT_DENSITY.contains(&density) {
                outside.push(format!(
                    "world {}'s {name}, {residents} people on {footprint:.1} ha ({density:.1} a \
                     hectare)",
                    w.seed
                ));
            }
        }
    }
    let (grade, verdict) = if judged == 0 {
        (Grade::Gray, "no settlement had a footprint".to_owned())
    } else if outside.is_empty() {
        (
            Grade::Green,
            "every settlement 1 to 1,000 people a hectare".to_owned(),
        )
    } else {
        (
            Grade::Amber,
            format!(
                "outside 1 to 1,000 people a hectare: {}",
                outside.join("; ")
            ),
        )
    };
    row.graded(grade, format!("{verdict}; {}", parts.join("; ")))
}

/// People a hectare of a settlement's footprint that Land holds green: research 10-08 §1.1's
/// "a few residents per hectare" for dispersed farming to "hundreds" for compact districts, at
/// its widest (`docs/briefs/dashboard-grades.md` §2).
pub const FOOTPRINT_DENSITY: std::ops::RangeInclusive<f64> = 1.0..=1000.0;

/// Daily travel by occupation and purpose, mode shares and waits (M8b slice CR, first part; the
/// transport brief §1.7: "measured, never capped"), all worlds together: reported, never graded,
/// 12-05 §2.3's 45–90 minutes a day a check to read it against.
fn travel(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Travel",
        "daily travel time by occupation and purpose, mode shares, waits",
        "reported",
    )
    .source("ADR-0029 §9; research 12-05 §2.3, §4.1");
    let mut all = TravelSeen::default();
    for w in worlds {
        all.join(&w.travel);
    }
    let days: u32 = all.days.iter().flatten().sum();
    let text = if days == 0 {
        "no day of travel was counted".to_owned()
    } else {
        format!("reported, not graded: {}", all.words())
    };
    row.graded(Grade::Gray, text)
}

/// Settlements' sizes at the end, reported and not graded: 10-01 §4 and 10-02 §5 warn against
/// fitting a distribution to a few settlements, so the row stays grey until there are many (M9).
fn settlement_sizes(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Settlement sizes",
        "the spread of settlements' sizes",
        "right-skewed",
    )
    .source("10-01 §4; 10-02 §5");
    let seen: Vec<String> = worlds
        .iter()
        .filter(|w| !w.settlements.is_empty())
        .map(|w| {
            let sizes: Vec<String> = w
                .settlements
                .iter()
                .map(|(name, n)| format!("{name} {n}"))
                .collect();
            format!("world {}: {}", w.seed, sizes.join(", "))
        })
        .collect();
    let text = if seen.is_empty() {
        "no world lived".to_owned()
    } else {
        format!(
            "reported, not graded until there are many (M9): {}",
            seen.join("; ")
        )
    };
    row.graded(Grade::Gray, text)
}

/// Contacts between settlements, reported and not graded (M5a slice AM): the research gives no
/// rate of visiting between neighbouring villages to hold them to (05-06 §5.4 grades moves; see
/// [`moves`]).
fn contacts(worlds: &[WorldRun], years: u32) -> Row {
    let row = Row::new(
        "Contacts",
        "visits and marriages between settlements a year",
        "reported",
    )
    .source("ADR-0018 §4");
    let years = f64::from(years.max(1));
    let seen: Vec<String> = worlds
        .iter()
        .filter(|w| w.settlements.len() > 1)
        .map(|w| {
            let (visits, hours, marriages) = w.contacts;
            format!(
                "world {}: {:.1} visits a year ({:.0} hours at others' hearths), {:.1} marriages",
                w.seed,
                f64::from(visits) / years,
                hours / years,
                f64::from(marriages) / years
            )
        })
        .collect();
    let text = if seen.is_empty() {
        "no world of several settlements lived".to_owned()
    } else {
        format!("reported, not graded: {}", seen.join("; "))
    };
    row.graded(Grade::Gray, text)
}

/// Moves between settlements per 100 residents a year (M5a slice AN), against 05-06 §5.4's
/// sensitivity range: amber outside it and never red, since the report offers it as a benchmark to
/// look at and not a target. Exiles are left out, as forced displacement; moves in an emergency
/// cannot yet be told from chosen ones and are counted. Turnover — everyone who came or went,
/// off the map too — is shown beside the net change, since a steady size can hide much of it
/// (05-06 §4). Grey for a world of one settlement.
fn moves(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Moves",
        "moves between settlements per 100 residents a year",
        "0.5–10",
    )
    .source("05-06 §4, §5.4");
    let judged: Vec<(&WorldRun, f64)> = worlds
        .iter()
        .filter(|w| w.settlements.len() > 1)
        .filter_map(|w| {
            // Residents' years: each year's end counted for that year.
            let lived: f64 = w.people.iter().map(|&n| n as f64).sum();
            (lived > 0.0).then(|| (w, 100.0 * f64::from(w.between.peaceful()) / lived))
        })
        .collect();
    if judged.is_empty() {
        return row.graded(
            Grade::Gray,
            "no world of several settlements lived".to_owned(),
        );
    }
    let seen: Vec<String> = judged
        .iter()
        .map(|&(w, rate)| {
            let lived: f64 = w.people.iter().map(|&n| n as f64).sum();
            let turnover = 100.0 * f64::from(w.moves.arrivals + w.moves.departures) / lived;
            let net = 100.0 * (w.living() as f64 - w.founders as f64) / lived;
            let b = &w.between;
            format!(
                "world {}: {rate:.1} ({} with their households, {} founding, {} on marrying, {} \
                 taken in; {} fled and {} exiled not counted); turnover {turnover:.1}, net \
                 {net:+.1}",
                w.seed, b.moved, b.founded, b.married, b.taken_in, b.fled, b.exiled
            )
        })
        .collect();
    let outside = judged
        .iter()
        .any(|&(_, rate)| rate < MOVES_BAND.0 || rate > MOVES_BAND.1);
    row.graded(
        if outside { Grade::Amber } else { Grade::Green },
        seen.join("; "),
    )
}

/// Price convergence between settlements (M5b slice AQ, ADR-0019 §7; the M5 trade brief's
/// proposal, see [`crate::trade`]): per pair, the goods traded between them, each against the band
/// what carrying it costs would leave; red only for a good bought across the pair dearer than the
/// deal open to its buyer at home, beyond the band, judged at each purchase (the owner's decisions
/// of 2026-12-10, item 6). Grey for a pair with fewer than 30 purchases between them, and for a
/// world of one settlement. What was carried, the trips and their hours are shown, not graded, and
/// so is the earlier measure (years of net flow against the month's first cheapest asks).
fn convergence(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Price convergence",
        "the gap between settlements' asks of each good traded between them",
        "within its band, or closer than before trade",
    )
    .source("08-05 §1.7; 08-12 §4; ADR-0019 §7");
    // The worst grade of the pairs the row applies to.
    let mut grade: Option<Grade> = None;
    let mut seen = Vec::new();
    for w in worlds {
        for (a, b, p) in &w.trade {
            let (g, why) = p.grade();
            if g != Grade::Gray {
                grade = Some(grade.map_or(g, |x| x.max(g)));
            }
            let judged: Vec<String> = p
                .judged()
                .map(|x| {
                    format!(
                        "gap {:.0} against a band of {:.0}{}{}; at the purchase, {} of {} \
                         judged dearer than the deal open at home beyond the band ({} months), \
                         {} with none open at home{}; by the earlier measure {} years the wrong \
                         way",
                        x.gap,
                        x.band,
                        x.paid_gap
                            .map_or_else(String::new, |p| format!(" (realised {p:.0})")),
                        if x.carried_unasked > 0.0 {
                            format!(
                                ", {:.1} of {:.1} units carried while one offered none",
                                x.carried_unasked, x.carried
                            )
                        } else {
                            String::new()
                        },
                        x.wrong_bought,
                        x.bought_judged,
                        x.wrong_months,
                        x.bought_no_home,
                        if x.carried_unjudged > 0.0 {
                            format!(
                                ", {:.1} units not judged (carried before purchases were \
                                 kept, or at an ask of nothing)",
                                x.carried_unjudged
                            )
                        } else {
                            String::new()
                        },
                        x.wrong_way
                    )
                })
                .collect();
            seen.push(format!(
                "world {} {a}–{b}: {} ({why}; {} trades, {} trips, {:.0} hours walked{})",
                w.seed,
                g.word(),
                p.trades,
                p.trips,
                p.walk_h,
                if judged.is_empty() {
                    String::new()
                } else {
                    format!("; {}", judged.join(", "))
                }
            ));
        }
    }
    let text = if seen.is_empty() {
        "no world of several settlements lived".to_owned()
    } else {
        seen.join("; ")
    };
    row.graded(grade.unwrap_or(Grade::Gray), text)
}

/// Neighbours (M5b slice AR; see [`crate::crossings`]): per pair of settlements, a way of
/// building or a technique crossing a way no contact could carry it is red; contact with nothing
/// crossing is amber; a pair with no contact is grey. Graded by direction, never by rate.
fn neighbours(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Neighbours",
        "what crossed between settlements each way, against the contact that could carry it",
        "nothing without contact; something with it",
    )
    .source("the M5 diffusion brief §3.1; 07-02 §1.2; 11-02 §1.1");
    let mut grade: Option<Grade> = None;
    let mut seen = Vec::new();
    for w in worlds {
        for (a, b, p) in &w.neighbours {
            let (g, why) = p.grade();
            if g != Grade::Gray {
                grade = Some(grade.map_or(g, |x| x.max(g)));
            }
            let way = |x: &crate::crossings::Way| {
                let c = x.crossed;
                format!(
                    "{} contacts ({} settlements it could come through), {} buildings after one \
                     there, {} households admiring one there, {} techniques brought, {} people \
                     knowing of one seen there",
                    x.contact, x.through, c.buildings, c.admired, c.brought, c.seen
                )
            };
            seen.push(format!(
                "world {} {a}–{b}: {} ({why}); to {b}: {}; to {a}: {}",
                w.seed,
                g.word(),
                way(&p.to_b),
                way(&p.to_a)
            ));
        }
    }
    let text = if seen.is_empty() {
        "no world of several settlements lived".to_owned()
    } else {
        seen.join("; ")
    };
    row.graded(grade.unwrap_or(Grade::Gray), text)
}

/// Every settlement's accounts balance every year (ADR-0018 §3): a hard check. Shown with the
/// moves the runs saw.
fn accounting(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Population accounting",
        "each settlement's births − deaths + arrivals − departures against its change in residents, \
         every year",
        "every one balances",
    )
    .source("05-06 §1.1; ADR-0018 §3");
    let lived: Vec<&WorldRun> = worlds.iter().filter(|w| !w.people.is_empty()).collect();
    if lived.is_empty() {
        return row.graded(Grade::Gray, "no world lived".to_owned());
    }
    let mut sum = smoke::Moves::default();
    for w in &lived {
        sum.births += w.moves.births;
        sum.deaths += w.moves.deaths;
        sum.arrivals += w.moves.arrivals;
        sum.from_off_map += w.moves.from_off_map;
        sum.departures += w.moves.departures;
        sum.off_map += w.moves.off_map;
    }
    let between = sum.departures - sum.off_map;
    let moves = format!(
        "{} born, {} died, {} came from off the map, {} left it, {between} moved between \
         settlements",
        sum.births, sum.deaths, sum.from_off_map, sum.off_map
    );
    match lived
        .iter()
        .find_map(|w| w.accounting.first().map(|f| (w.seed, f)))
    {
        None => row.graded(
            Grade::Green,
            format!(
                "every settlement of {} worlds, every year; {moves}",
                lived.len()
            ),
        ),
        Some((seed, first)) => row.graded(Grade::Red, format!("world {seed}: {first}; {moves}")),
    }
}

/// Each polity of `sim`'s regime now: its label's principal name without the person it names
/// ("Council community — big-man leadership"), and the first of its reasons, which says who may
/// decide (ADR-0013 §6; the classifier is frozen for M4's demo, research 16-03 §2.2).
fn regimes_of(sim: &Sim) -> Vec<(String, String)> {
    sim.people()
        .polities
        .iter()
        .map(|p| {
            let l = civ_sim::labels::label_of(sim, p);
            let name = l.name.split(" (").next().unwrap_or(&l.name).to_owned();
            (name, l.why.first().cloned().unwrap_or_default())
        })
        .collect()
}

/// The regimes the worlds' polities ended under (M4c slice AJ; plan §4.7: "two seeds differ").
/// Two worlds differ only where their labels' principal names do, and those name who may decide
/// and who leads, as their reasons say. Fewer than two regimes is amber: reported, never forced
/// (research 16-03 §2.2: no reference rate of divergence is known, and none is tuned toward).
fn regimes(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Regimes",
        "each world's polity at the end, by its label's principal name",
        "two worlds differ in who may decide or who leads",
    )
    .source("the M4 observer brief; ADR-0013 §6");
    let labelled: Vec<&WorldRun> = worlds.iter().filter(|w| !w.regimes.is_empty()).collect();
    let seen: Vec<String> = labelled
        .iter()
        .map(|w| {
            let mut s = format!(
                "world {}: {}",
                w.seed,
                w.regimes
                    .iter()
                    .map(|(name, why)| format!("{} ({})", name.to_lowercase(), why))
                    .collect::<Vec<_>>()
                    .join("; ")
            );
            let changes: Vec<String> = w
                .regimes_by_decade
                .windows(2)
                .filter(|p| p[0].1 != p[1].1)
                .map(|p| format!("by year {}: {}", p[1].0, p[1].1.join(", ").to_lowercase()))
                .collect();
            if !changes.is_empty() {
                s.push_str(&format!(" [{}]", changes.join("; ")));
            }
            s
        })
        .collect();
    if labelled.len() < 2 {
        return row.graded(
            Grade::Gray,
            format!(
                "fewer than two worlds with a polity to label{}",
                if seen.is_empty() {
                    String::new()
                } else {
                    format!(": {}", seen.join(" / "))
                }
            ),
        );
    }
    let mut kinds: Vec<&str> = labelled
        .iter()
        .flat_map(|w| w.regimes.iter().map(|(name, _)| name.as_str()))
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    let note = "the classifier does not read the property regime";
    if kinds.len() >= 2 {
        row.graded(
            Grade::Green,
            format!("{} regimes: {} / {note}", kinds.len(), seen.join(" / ")),
        )
    } else {
        row.graded(
            Grade::Amber,
            format!(
                "every world ended as a {}: fewer than two regimes arose, reported and not forced: \
                 {} / {note}",
                kinds.first().map_or("polity", |k| k).to_lowercase(),
                seen.join(" / ")
            ),
        )
    }
}

/// Crime against poverty (plan §4.7; M4b slice AD): every attempt to take, all worlds together,
/// by the share of the taker's settlement's other households that held more food when they came,
/// graded by its direction only. What was recorded is shown beside it, ungraded: better detection
/// raises recorded crime (research 12-04 §4.B).
fn crime(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Crime and poverty",
        "every attempt to take, by the share of the taker's neighbours holding more food, \
         all worlds together; takings, those seen and cases beside",
        "with 30 attempts or more, more than half of the neighbours richer on average",
    )
    .source("plan §4.7; research 04-09 §5.10 (attempts as well as completions); 30 is tuning");
    let mut all = CrimeSeen::default();
    for w in worlds {
        all.join(&w.crime);
    }
    let words = all.words();
    match all.attempts.mean() {
        Some(m) if all.attempts.n >= MIN_ATTEMPTS => {
            row.graded(if m > 0.5 { Grade::Green } else { Grade::Red }, words)
        }
        _ => row.graded(
            Grade::Gray,
            format!("too few attempts to take to judge, {MIN_ATTEMPTS} needed: {words}"),
        ),
    }
}

/// Justice (M7b slice BU, ADR-0025 §5), reported and not graded: cases before the gathering and
/// before forums, how each closed, challenges and laws struck down, findings that departed from a
/// remembered one, and the days from brought to closed. Nothing says how often villages should
/// go to law; the row shows what they did.
fn justice(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Justice",
        "cases before the gathering and before forums, how each closed, challenges and laws \
         struck down, departures from remembered findings, days to closure, all worlds together",
        "reported",
    )
    .source("ADR-0025; research 09-07 §1.1, §2.2 (disputes outnumber adjudications)");
    let mut all = JusticeSeen::default();
    for w in worlds {
        all.join(&w.justice);
    }
    row.graded(Grade::Gray, all.words())
}

/// Where people drew their water, their wells and what they used a day, reported and not graded
/// (M6a slice AY): what each uses follows the walk on a tuning curve set within research 12-01
/// §2.1's prior of 10-30 L a day for carried water, so the prior cannot judge it.
fn water(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Water",
        "loads of water drawn over the runs by where, wells at the end, and the litres people \
         used a day, all worlds together",
        "reported: 10-30 L a person a day where water is carried",
    )
    .source("ADR-0021 §1; research 12-01 §2.1");
    let mut all = WaterSeen {
        least_l: f64::INFINITY,
        ..WaterSeen::default()
    };
    for w in worlds {
        all.join(&w.water);
    }
    row.graded(Grade::Gray, all.words())
}

/// Whether waterborne outbreaks cluster on the source their water cases took it at (plan §4.7):
/// for each outbreak with enough water cases, the share of its households with a case among those
/// that drew the disease at that source against the rest, by households as Snow's comparison was
/// (research 12-02 §4, 05-04 §3.2). Grey unless the observer brought a disease, since nothing
/// else brings one until imports from off the map exist (ADR-0021 §8).
/// Fires in use that escaped, per 1,000 household-years: research 12-03 §4.4 puts unintended
/// household fires at 1 to 100 (a modern survey's 10 as the order of magnitude); how many become
/// building losses, and spread, is reported and left to emerge.
fn fires(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Fires",
        "fires in use that escaped, per 1,000 household-years, with how many were put out, \
         burned a building, spread and killed",
        "1 to 100 per 1,000 household-years",
    )
    .source("research 12-03 §4.4, §5.7; ADR-0022");
    let mut all = FiresSeen::default();
    for w in worlds {
        all.join(&w.fires);
    }
    if all.household_years == 0 {
        return row.graded(Grade::Gray, "no household lived a year".to_owned());
    }
    let rate = f64::from(all.escapes) * 1000.0 / all.household_years as f64;
    let text = format!(
        "{rate:.1} per 1,000 household-years ({} escapes in {} household-years); {} put out, \
         {} buildings burned, {} of them caught from a neighbour, {} died; observer: {} set, \
         {} buildings burned, {} spread, {} died",
        all.escapes,
        all.household_years,
        all.put_out,
        all.burned,
        all.spread,
        all.deaths,
        all.set,
        all.observer_burned,
        all.observer_spread,
        all.observer_deaths,
    );
    let inside = (1.0..=100.0).contains(&rate);
    row.graded(if inside { Grade::Green } else { Grade::Amber }, text)
}

/// Floods and storms (M6b slice BF): high waters, flood episodes, buildings inundated,
/// fields lost to submersion, floor stores spoiled, and storm damages. Reported and not graded.
fn floods(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Floods and storms",
        "flood and storm episodes, high waters, buildings inundated, fields lost and stores spoiled",
        "floods, and a field lost or stores spoiled in some world; amber at 50 floods or more \
         with neither",
    )
    .source("research 03-07 §2, §4; ADR-0022 §13; docs/briefs/dashboard-grades.md §2");
    let mut all = FloodsSeen::default();
    for w in worlds {
        all.join(&w.floods);
    }
    let text = format!(
        "{} flood episodes ({} high waters); {} buildings inundated, {} fields lost, {:.0} kg spoiled; {} storm episodes ({} damages)",
        all.flood_episodes,
        all.high_waters,
        all.buildings_flooded,
        all.fields_lost,
        all.spoiled_kg,
        all.storm_episodes,
        all.storm_damages,
    );
    let text = if all.bank_segments + all.ditches == 0 {
        text
    } else {
        format!(
            "{text}; {} flood bank segments raised ({} breached), {} irrigation ditches dug",
            all.bank_segments, all.banks_breached, all.ditches,
        )
    };
    let text = if all.observer_high_waters + all.observer_storm_damages == 0 {
        text
    } else {
        format!(
            "{text}; left out, the observer's: {} high waters, {} storm damages",
            all.observer_high_waters, all.observer_storm_damages,
        )
    };
    let lost = all.fields_lost > 0 || all.spoiled_kg > 0.0;
    let (grade, text) = if all.flood_episodes == 0 {
        (Grade::Gray, text)
    } else if lost {
        let note = if all.fields_lost == 0 {
            "; no field lost in any world"
        } else {
            ""
        };
        (Grade::Green, format!("{text}{note}"))
    } else if all.flood_episodes >= FLOODS_WITHOUT_LOSS {
        (
            Grade::Amber,
            format!(
                "{text}; floods without the loss to fields or stores research 03-07 §4 expects"
            ),
        )
    } else {
        (Grade::Gray, format!("{text}; too few floods to judge"))
    };
    row.graded(grade, text)
}

/// Flood episodes across the worlds with no field lost and nothing spoiled at which Floods and
/// storms is amber: floods without the agricultural loss research 03-07 §4 expects
/// (`docs/briefs/dashboard-grades.md` §2).
pub const FLOODS_WITHOUT_LOSS: u32 = 50;

/// The observer's shakings (M8d slice DA, ADR-0031 §4): buildings reached, fell, cracked and
/// the dead, counted apart from what fell by itself. Reported and not graded.
fn shaking(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Shaking",
        "the observer's shakings: buildings reached, fell and cracked, and the dead",
        "reported",
    )
    .source("research 11-06 §2.2; ADR-0031 §4");
    let mut all = ShakingSeen::default();
    for w in worlds {
        all.join(&w.shaking);
    }
    if all.events == 0 {
        return row.graded(Grade::Gray, "the ground was never shaken".to_owned());
    }
    let text = format!(
        "{} shakings reached {} buildings: {} fell, {} cracked, {} died",
        all.events, all.reached, all.fell, all.cracked, all.deaths,
    );
    row.graded(Grade::Gray, text)
}

fn epidemics(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Epidemics",
        "for each outbreak with 5 cases by water or more, the share of households with a case \
         among those that drew the disease at the source most of them took it at, against the \
         rest",
        "every outbreak judged: at least twice the rest's share",
    )
    .source("tuning; research 12-02 §4, 05-04 §3.2; ADR-0021 §8");
    let mut all = EpidemicsSeen::default();
    for w in worlds {
        all.join(&w.epidemics);
    }
    if all.introduced == 0 {
        return row.graded(
            Grade::Gray,
            "no disease was brought into any world: only the observer brings one until imports \
             from off the map exist (ADR-0021 §8)"
                .to_owned(),
        );
    }
    let counts = format!(
        "{} brought by the observer; {} took it, {} by water, {} fell ill, {} died; {}",
        all.introduced,
        all.cases,
        all.water_cases,
        all.ill,
        all.died,
        match all.outbreaks.len() {
            0 => "no outbreak".to_owned(),
            1 => "1 outbreak".to_owned(),
            n => format!("{n} outbreaks"),
        },
    );
    let judged: Vec<&OutbreakSeen> = all
        .outbreaks
        .iter()
        .filter(|o| o.clustered().is_some())
        .collect();
    if judged.is_empty() {
        return row.graded(
            Grade::Gray,
            format!(
                "{counts}; none had {EPIDEMIC_MIN_WATER_CASES} cases by water with households on \
                 both sides to judge"
            ),
        );
    }
    let clustered = judged
        .iter()
        .filter(|o| o.clustered() == Some(true))
        .count();
    let each: Vec<String> = judged
        .iter()
        .map(|o| {
            let (a, b) = o.attack().unwrap_or_default();
            format!(
                "{}: {} of {} households that drew it at {} had a case ({:.0}%), {} of {} of \
                 the rest ({:.0}%)",
                o.name,
                o.drew.1,
                o.drew.0,
                o.source.as_deref().unwrap_or("its source"),
                a * 100.0,
                o.rest.1,
                o.rest.0,
                b * 100.0
            )
        })
        .collect();
    let grade = if clustered == judged.len() {
        Grade::Green
    } else if clustered > 0 {
        Grade::Amber
    } else {
        Grade::Red
    };
    row.graded(
        grade,
        format!(
            "{counts}; {clustered} of {} judged clustered on their source. {}",
            judged.len(),
            each.join("; ")
        ),
    )
}

/// The most a band may have grown by the end of year `y`, as a multiple of its founders.
pub fn growth_allowed(y: u32) -> f64 {
    GROWTH_FLOOR.max(GROWTH_RATE.powi(y as i32))
}

fn population(worlds: &[WorldRun], years: u32) -> Row {
    let row = Row::new(
        "Population",
        "people at each year's end against the founders",
        "3 of 5 worlds keep 10 at the end; none above max(3, 1.05^y) times its founders",
    )
    .source("tuning; research 05-06 §5.2, 05-01");
    if worlds.is_empty() {
        return row.graded(Grade::Gray, "no worlds".to_owned());
    }
    let keeping = worlds.iter().filter(|w| w.living() >= KEEP).count();
    let mut grown: Option<(f64, u64, u32)> = None;
    let mut too_fast = Vec::new();
    for w in worlds {
        for (i, &n) in w.people.iter().enumerate() {
            let y = i as u32 + 1;
            let times = n as f64 / w.founders.max(1) as f64;
            if grown.is_none_or(|(t, ..)| times > t) {
                grown = Some((times, w.seed, y));
            }
            if times > growth_allowed(y) {
                too_fast.push(format!("world {} at {times:.1} times in year {y}", w.seed));
            }
        }
    }
    let mut text = format!(
        "{keeping} of {} worlds keep {KEEP} or more after {years} years",
        worlds.len()
    );
    if let Some((times, seed, y)) = grown {
        text.push_str(&format!(
            "; the most growth {times:.1} times the founders (world {seed}, year {y})"
        ));
    }
    for w in worlds {
        if let Some(e) = &w.ended {
            text.push_str(&format!("; world {} {e}", w.seed));
        }
    }
    if !too_fast.is_empty() {
        text.push_str(&format!("; grew too fast: {}", too_fast.join(", ")));
    }
    let grade = if keeping >= KEEPING_WORLDS.min(worlds.len()) && too_fast.is_empty() {
        Grade::Green
    } else {
        Grade::Red
    };
    row.graded(grade, text)
}

fn food_prices(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Food prices",
        "grain asked before the harvest against after, and food stocks after it",
        "in every world with two harvests or more to judge, asks over 2 log points higher before, \
         and stocks rising after one at least",
    )
    .source("tuning; research 16-01 §2.2 reports 17-61 log points");
    let judged: Vec<&WorldRun> = worlds
        .iter()
        .filter(|w| w.asks.as_ref().is_some_and(|(g, _)| *g != Grade::Gray))
        .collect();
    if judged.is_empty() {
        return row.graded(
            Grade::Gray,
            "no world had harvests enough to judge".to_owned(),
        );
    }
    let mut missed = Vec::new();
    let mut seen = Vec::new();
    for w in &judged {
        let asks_ok = w.asks.as_ref().is_some_and(|(g, _)| *g == Grade::Green);
        let stocks_ok = w
            .stocks
            .as_ref()
            .is_some_and(|(g, _)| matches!(g, Grade::Green | Grade::Amber));
        let words = [&w.asks, &w.stocks]
            .iter()
            .filter_map(|c| c.as_ref().map(|(_, t)| t.as_str()))
            .collect::<Vec<_>>()
            .join("; ");
        if asks_ok && stocks_ok {
            seen.push(format!("world {}: {words}", w.seed));
        } else {
            missed.push(format!("world {}: {words}", w.seed));
        }
    }
    if missed.is_empty() {
        row.graded(Grade::Green, seen.join(" / "))
    } else {
        row.graded(Grade::Red, format!("missed in {}", missed.join(" / ")))
    }
}

/// The median of a world's Gini of goods over [`GINI_YEARS`], counting the years its largest
/// settlement had [`KEEP`] people or more, with how many years that was; `None` when fewer than
/// [`GINI_MIN_YEARS`].
pub fn gini_median(world: &WorldRun) -> Option<(f64, usize)> {
    let mut v: Vec<f64> = world
        .gini
        .iter()
        .filter(|&&(y, _, people)| {
            (GINI_YEARS.0..=GINI_YEARS.1).contains(&y) && people as usize >= KEEP
        })
        .map(|&(_, g, _)| g)
        .filter(|g| g.is_finite())
        .collect();
    if v.len() < GINI_MIN_YEARS {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let median = if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    };
    Some((median, n))
}

fn gini(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Wealth Gini",
        "the median Gini of goods over years 26-50 of each settlement still lived in by 10",
        "0.3-0.75; amber from 0.1, as hoe farmers with land to spare may be",
    )
    .source("plan §4.7; research 08-14 §3.1-3.2, 16-01 §2.1; the floor of 0.1 is tuning");
    let judged: Vec<(u64, f64, usize)> = worlds
        .iter()
        .filter_map(|w| gini_median(w).map(|(g, n)| (w.seed, g, n)))
        .collect();
    if judged.is_empty() {
        return row.graded(
            Grade::Gray,
            format!(
                "no settlement was lived in by {KEEP} for {GINI_MIN_YEARS} of years {}-{}",
                GINI_YEARS.0, GINI_YEARS.1
            ),
        );
    }
    let grade_of = |g: f64| {
        if (GINI_BAND.0..=GINI_BAND.1).contains(&g) {
            Grade::Green
        } else if (GINI_FLOOR..GINI_BAND.0).contains(&g) {
            Grade::Amber
        } else {
            Grade::Red
        }
    };
    let grade = judged
        .iter()
        .map(|&(_, g, _)| grade_of(g))
        .max()
        .unwrap_or(Grade::Gray);
    let mut text = judged
        .iter()
        .map(|(seed, g, n)| format!("world {seed}: {g:.2} over {n} years"))
        .collect::<Vec<_>>()
        .join("; ");
    if grade == Grade::Amber {
        text.push_str(
            " (hoe farmers with land to spare may be this equal: research 08-14 §3.1 gives \
             horticultural populations 0.27 ± 0.03)",
        );
    }
    row.graded(grade, text)
}

fn firm_sizes(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Firm sizes",
        "each workshop's lifetime hours, owners' and hired",
        "in every world with 10 workshops or more, the mean above the median",
    )
    .source("research 16-01 §2.1; the least count is tuning");
    let judged: Vec<(u64, &Seen)> = worlds
        .iter()
        .filter_map(|w| w.workshops.as_ref().map(|c| (w.seed, c)))
        .filter(|(_, (g, _))| *g != Grade::Gray)
        .collect();
    if judged.is_empty() {
        return row.graded(
            Grade::Gray,
            "no world had workshops enough to judge".to_owned(),
        );
    }
    let text = judged
        .iter()
        .map(|(seed, (_, t))| format!("world {seed}: {t}"))
        .collect::<Vec<_>>()
        .join("; ");
    let grade = if judged.iter().all(|(_, (g, _))| *g == Grade::Green) {
        Grade::Green
    } else {
        Grade::Red
    };
    row.graded(grade, text)
}

/// Failures of buildings lived in per 1,000 years they stood lived in, over all the worlds, with
/// the failures and the building-years; `None` when no building stood lived in.
pub fn failure_rate(worlds: &[WorldRun]) -> Option<(f64, u32, f64)> {
    let failures: u32 = worlds.iter().map(|w| w.lived_failures).sum();
    let years: f64 = worlds
        .iter()
        .map(|w| w.lived_building_months as f64 / 12.0)
        .sum();
    (years > 0.0).then(|| (f64::from(failures) * 1000.0 / years, failures, years))
}

fn failures(worlds: &[WorldRun]) -> Row {
    let row = Row::new(
        "Structural failures",
        "failures of buildings lived in, per 1,000 years they stood lived in, all worlds together",
        "at most 2",
    )
    .source("tuning; research 11-06 §2.4's top scenario, 1, doubled for chance");
    let empty: u32 = worlds.iter().map(|w| w.empty_failures).sum();
    match failure_rate(worlds) {
        None => row.graded(Grade::Gray, "no building stood lived in".to_owned()),
        Some((rate, n, years)) => row.graded(
            if rate <= MAX_FAILURES_PER_1000 {
                Grade::Green
            } else {
                Grade::Red
            },
            format!(
                "{n} in {years:.0} building-years, {rate:.2} per 1,000; buildings nobody lived in \
                 gave way {empty} times besides"
            ),
        ),
    }
}

/// The header of the worlds' table.
pub fn header() -> String {
    format!(
        "{:<6} {:<15} {:>8} {:>8} {:>26}  how it went",
        "world", "regime", "seconds", "founders", "people at 10/20/30/40/50"
    )
}

/// One world's line in the table.
pub fn format_world(w: &WorldRun) -> String {
    let at = |y: usize| {
        w.people
            .get(y - 1)
            .map_or_else(|| "-".to_owned(), ToString::to_string)
    };
    let people = format!("{}/{}/{}/{}/{}", at(10), at(20), at(30), at(40), at(50));
    let mut how = Vec::new();
    if let Some(e) = &w.ended {
        how.push(e.clone());
    }
    if w.failures.is_empty() {
        how.push("checks passed".to_owned());
    } else {
        how.push(format!("FAILED: {}", w.failures.join("; ")));
    }
    if !w.identity.is_empty() {
        how.push(format!("identity {}", w.identity));
    }
    format!(
        "{:<6} {:<15} {:>8.0} {:>8} {:>26}  {}",
        w.seed,
        w.regime,
        w.seconds,
        w.founders,
        people,
        how.join("; ")
    )
}

/// The rows, each with its threshold and source when it was graded.
pub fn format_rows(rows: &[Row]) -> String {
    rows.iter()
        .map(|r| {
            let mut s = format!("{:<20} {:<6} {}", r.name, r.grade.word(), r.text);
            if r.grade != Grade::Gray {
                s.push_str(&format!("\n{:<27} passes: {}", "", r.threshold));
                if !r.source.is_empty() {
                    s.push_str(&format!(" ({})", r.source));
                }
            }
            s
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(seed: u64, people: &[usize]) -> WorldRun {
        WorldRun {
            seed,
            founders: 40,
            people: people.to_vec(),
            ..WorldRun::default()
        }
    }

    #[test]
    fn three_worlds_keeping_their_bands_pass_and_too_fast_a_growth_fails() {
        let mut worlds = vec![
            world(1, &[40, 45, 12]),
            world(2, &[40, 50, 10]),
            world(3, &[40, 52, 30]),
            world(4, &[40, 20, 2]),
            world(5, &[40, 30, 0]),
        ];
        assert_eq!(population(&worlds, 3).grade, Grade::Green);
        worlds[2].people = vec![40, 40, 9];
        assert_eq!(population(&worlds, 3).grade, Grade::Red, "two keep theirs");
        worlds[2].people = vec![40, 40, 30];
        // Three times the founders is allowed early on, 1.05^y later.
        assert!((growth_allowed(1) - 3.0).abs() < 1e-12);
        assert!((growth_allowed(50) - 1.05f64.powi(50)).abs() < 1e-9);
        worlds[0].people = vec![40, 121, 120];
        assert_eq!(population(&worlds, 3).grade, Grade::Red, "121 > 3 × 40");
    }

    #[test]
    fn the_price_convergence_row_is_grey_without_enough_trade_and_takes_the_worst_pair() {
        use crate::trade::{GoodSeen, PairSeen};
        let id = |n| civ_core::PermanentId::from_raw(n).expect("non-zero");
        let pair = |trades, gap, band, wrong_bought| PairSeen {
            a: id(1),
            b: id(2),
            trades,
            trips: trades,
            walk_h: 10.0,
            goods: vec![GoodSeen {
                good: 3,
                months: 36,
                gap,
                before: None,
                paid_gap: None,
                paid_months: 0,
                band,
                carried: 12.0,
                wrong_way: 0,
                carried_unasked: 0.0,
                bought_judged: 12,
                bought_no_home: 0,
                wrong_bought,
                wrong_months: wrong_bought,
                carried_unjudged: 0.0,
            }],
        };
        let named = |p| ("Oakholt".to_owned(), "Elmhollow".to_owned(), p);
        let mut w = world(1, &[40]);
        assert_eq!(
            convergence(&[w.clone()]).grade,
            Grade::Gray,
            "one settlement"
        );
        w.trade = vec![named(pair(5, 40.0, 10.0, 0))];
        assert_eq!(
            convergence(&[w.clone()]).grade,
            Grade::Gray,
            "too few trades"
        );
        w.trade = vec![named(pair(40, 8.0, 10.0, 0))];
        assert_eq!(convergence(&[w.clone()]).grade, Grade::Green);
        let mut v = world(2, &[40]);
        v.trade = vec![named(pair(40, 40.0, 10.0, 0))];
        assert_eq!(convergence(&[w.clone(), v.clone()]).grade, Grade::Amber);
        // The earlier measure's wrong years are shown, and grade nothing (the owner's decisions
        // of 2026-12-10, item 6: measured at the purchase).
        let mut earlier = pair(40, 40.0, 10.0, 0);
        earlier.goods[0].wrong_way = 2;
        v.trade = vec![named(earlier)];
        let row = convergence(&[w.clone(), v.clone()]);
        assert_eq!(row.grade, Grade::Amber);
        assert!(
            row.text
                .contains("by the earlier measure 2 years the wrong way"),
            "{}",
            row.text
        );
        v.trade = vec![named(pair(40, 40.0, 10.0, 1))];
        let row = convergence(&[w, v]);
        assert_eq!(row.grade, Grade::Red);
        assert!(
            row.text.contains("world 2 Oakholt–Elmhollow: RED"),
            "{}",
            row.text
        );
        assert!(
            row.text.contains(
                "at the purchase, 1 of 12 judged dearer than the deal open at home beyond the \
                 band (1 months)"
            ),
            "{}",
            row.text
        );
    }

    #[test]
    fn the_gini_is_judged_over_years_lived_in_and_banded() {
        let mut w = world(1, &[40]);
        // Years 26-50 at 0.25, but only four with ten people or more: too few to judge.
        w.gini = (20..=50)
            .map(|y| (y, 0.25, if y <= 29 { 30 } else { 4 }))
            .collect();
        assert_eq!(gini_median(&w), None);
        assert_eq!(gini(&[w.clone()]).grade, Grade::Gray);
        w.gini = (20..=50).map(|y| (y, 0.25, 30)).collect();
        assert_eq!(gini_median(&w), Some((0.25, 25)));
        assert_eq!(gini(&[w.clone()]).grade, Grade::Amber, "hoe farmers");
        w.gini = (20..=50).map(|y| (y, 0.4, 30)).collect();
        assert_eq!(gini(&[w.clone()]).grade, Grade::Green);
        w.gini = (20..=50).map(|y| (y, 0.05, 30)).collect();
        assert_eq!(gini(&[w.clone()]).grade, Grade::Red, "no difference at all");
        w.gini = (20..=50).map(|y| (y, 0.8, 30)).collect();
        assert_eq!(gini(&[w]).grade, Grade::Red);
    }

    #[test]
    fn failures_are_counted_against_the_years_buildings_stood_lived_in() {
        let mut a = world(1, &[40]);
        a.lived_building_months = 12 * 600;
        a.lived_failures = 1;
        a.empty_failures = 20;
        let mut b = world(2, &[40]);
        b.lived_building_months = 12 * 400;
        // One in 1,000 building-years: within two; the empty huts' twenty do not count.
        let (rate, n, years) = failure_rate(&[a.clone(), b.clone()]).expect("stood");
        assert_eq!(n, 1);
        assert!((years - 1000.0).abs() < 1e-9 && (rate - 1.0).abs() < 1e-9);
        assert_eq!(failures(&[a.clone(), b.clone()]).grade, Grade::Green);
        a.lived_failures = 3;
        assert_eq!(failures(&[a, b]).grade, Grade::Red);
        assert_eq!(failures(&[world(3, &[0])]).grade, Grade::Gray);
    }

    #[test]
    fn regimes_differ_only_by_who_decides_or_leads_and_one_regime_is_reported_not_failed() {
        let mut a = world(1, &[40]);
        let mut b = world(2, &[40]);
        let council = (
            "Council community".to_owned(),
            "All its adults may come and decide.".to_owned(),
        );
        a.regimes = vec![council.clone()];
        b.regimes = vec![council.clone()];
        let one = regimes(&[a.clone(), b.clone()]);
        assert_eq!(one.grade, Grade::Amber, "{}", one.text);
        assert!(one.text.contains("fewer than two regimes arose"));
        b.regimes = vec![(
            "Oligarchy".to_owned(),
            "Only 20 % of its adults may decide.".to_owned(),
        )];
        b.regimes_by_decade = vec![
            (10, vec!["Council community".to_owned()]),
            (20, vec!["Oligarchy".to_owned()]),
        ];
        let two = regimes(&[a.clone(), b]);
        assert_eq!(two.grade, Grade::Green, "{}", two.text);
        assert!(two.text.contains("by year 20: oligarchy"), "{}", two.text);
        assert_eq!(regimes(&[a]).grade, Grade::Gray, "one world cannot differ");
    }

    #[test]
    fn observer_fire_spread_and_deaths_stay_out_of_natural_losses() {
        use civ_agents::fire::{Conflagration, Fire, Fires, Kindled};
        use civ_core::{PermanentId, SimTime};
        let id = |n| PermanentId::from_raw(n).expect("id");
        let at = SimTime::from_minutes;
        let mut history = Fires::default();
        let fire = |number, episode, kindled, death| Fire {
            id: number,
            building: id(u64::from(number) + 10),
            household: id(1),
            settlement: None,
            at: (0.0, 0.0),
            began: at(i64::from(number)),
            kindled,
            episode: Some(episode),
            ended: Some(at(20)),
            goods_kg: 0.0,
            deaths: if death {
                vec![id(u64::from(number) + 20)]
            } else {
                Vec::new()
            },
        };
        let neighbour = |from| Kindled::Neighbour {
            fire: from,
            gap_m: 1.0,
            wind_ms: 1.0,
            toward: 1.0,
            moisture: 0.1,
        };
        history.list = vec![
            fire(1, 1, Kindled::Observer { influence: 1 }, false),
            fire(2, 1, neighbour(1), true),
            fire(3, 2, Kindled::Ignition { ignition: 1 }, false),
            fire(4, 2, neighbour(3), true),
        ];
        history.episodes = vec![
            Conflagration {
                id: 1,
                settlement: None,
                first: 1,
                began: at(1),
                ended: Some(at(20)),
            },
            Conflagration {
                id: 2,
                settlement: None,
                first: 3,
                began: at(3),
                ended: Some(at(20)),
            },
        ];
        history.ignitions.push(civ_agents::fire::Ignition {
            id: 1,
            at: at(2),
            building: id(13),
            household: id(1),
            settlement: None,
            hearth: civ_agents::fire::Hearth::Banked,
            moisture: 0.1,
            grows_min: 1.0,
            ended: Some(at(3)),
            put_out_by: None,
            fire: Some(3),
        });
        assert!(history.problems().is_empty(), "{:?}", history.problems());
        let mut counted = FiresSeen::default();
        counted.count_fires(&history);
        assert_eq!((counted.escapes, counted.put_out), (1, 0));
        assert_eq!((counted.burned, counted.spread, counted.deaths), (2, 1, 1));
        assert_eq!(
            (
                counted.set,
                counted.observer_burned,
                counted.observer_spread,
                counted.observer_deaths
            ),
            (1, 2, 1, 1)
        );
        let mut joined = FiresSeen::default();
        joined.join(&counted);
        joined.join(&counted);
        assert_eq!((joined.burned, joined.deaths), (4, 2));
        assert_eq!(
            (
                joined.observer_burned,
                joined.observer_spread,
                joined.observer_deaths
            ),
            (4, 2, 2)
        );
        // Recounting replaces every loss counter, rather than adding the history twice.
        counted.count_fires(&Fires::default());
        assert_eq!(counted, FiresSeen::default());
    }

    #[test]
    fn the_fire_row_judges_escapes_per_thousand_household_years() {
        let with = |household_years, escapes| {
            let mut w = world(1, &[40]);
            w.fires = FiresSeen {
                household_years,
                escapes,
                put_out: escapes / 2,
                ..FiresSeen::default()
            };
            w
        };
        assert_eq!(fires(&[world(1, &[40])]).grade, Grade::Gray);
        // Two worlds' household-years are summed: 10 escapes in 1,000 is the survey's order.
        let row = fires(&[with(600, 6), with(400, 4)]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(row.text.starts_with("10.0 per 1,000"), "{}", row.text);
        assert_eq!(fires(&[with(1000, 0)]).grade, Grade::Amber);
        assert_eq!(fires(&[with(1000, 500)]).grade, Grade::Amber);
    }

    #[test]
    fn the_epidemics_row_is_grey_until_a_disease_is_brought_and_judges_each_outbreak_s_source() {
        let outbreak =
            |id: u32, water: u32, drew: (u32, u32, u32), rest: (u32, u32, u32)| OutbreakSeen {
                id,
                name: format!("Cholera at Ashford, number {id}"),
                cases: water + 1,
                water_cases: water,
                source: Some("Bo's household's well".to_owned()),
                took: water,
                drew,
                rest,
            };
        let with = |outbreaks: Vec<OutbreakSeen>| {
            let mut w = world(1, &[40]);
            w.epidemics = EpidemicsSeen {
                introduced: 2,
                cases: 20,
                ill: 9,
                died: 1,
                water_cases: 12,
                outbreaks,
            };
            w
        };
        // Nothing brought: grey, and says why.
        let row = epidemics(&[world(1, &[40])]);
        assert_eq!(row.grade, Grade::Gray);
        assert!(
            row.text.starts_with("no disease was brought"),
            "{}",
            row.text
        );
        // Brought, but no outbreak with enough cases by water: grey, with the counts.
        let row = epidemics(&[with(vec![outbreak(1, 4, (2, 2, 4), (10, 0, 0))])]);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "2 brought by the observer; 20 took it, 12 by water, 9 fell ill, 1 died; 1 outbreak; \
             none had 5 cases by water with households on both sides to judge"
        );
        // Every household drew there: nothing to compare against, so not judged.
        let row = epidemics(&[with(vec![outbreak(1, 8, (12, 6, 8), (0, 0, 0))])]);
        assert_eq!(row.grade, Grade::Gray);
        // Clustered: 6 of 8 that drew there against 1 of 20 of the rest.
        let clustered = outbreak(1, 8, (8, 6, 8), (20, 1, 1));
        let row = epidemics(&[with(vec![clustered.clone()])]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(
            row.text.ends_with(
                "1 of 1 judged clustered on their source. Cholera at Ashford, number 1: 6 of 8 \
                 households that drew it at Bo's household's well had a case (75%), 1 of 20 of \
                 the rest (5%)"
            ),
            "{}",
            row.text
        );
        // Not clustered: 2 of 8 against 5 of 20, the same share.
        let even = outbreak(2, 6, (8, 2, 6), (20, 5, 5));
        assert_eq!(even.clustered(), Some(false));
        let row = epidemics(&[with(vec![clustered]), with(vec![even.clone()])]);
        assert_eq!(row.grade, Grade::Amber, "{}", row.text);
        assert!(row.text.contains("1 of 2 judged clustered"), "{}", row.text);
        let row = epidemics(&[with(vec![even])]);
        assert_eq!(row.grade, Grade::Red, "{}", row.text);
        // A rest with no case at all: any share among those that drew is clustered.
        assert_eq!(
            outbreak(3, 5, (10, 1, 5), (10, 0, 0)).clustered(),
            Some(true)
        );
    }

    #[test]
    fn every_month_lived_counts_its_buildings_once_the_last_of_a_call_too() {
        // The failures row's years (research 11-06 §2.4): a year lived from a month's first day
        // stands twelve months, and a call ending on a month's first day counts the month that
        // began there, as the next call does not.
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Building-years".into(),
                seed: 2,
                preset_id: PRESET.to_owned(),
                size_cells: 512,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: false,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &content,
            [5; 16],
        )
        .expect("world");
        sim.set_speed(SPEED_MAX).expect("Max");
        sim.advance_to_midnight().expect("midnight");
        let mut run = LongRun::begin(&sim);
        let first_of = |sim: &Sim, months: i64| {
            let d = sim.now().date();
            let m = i64::from(d.month) - 1 + months;
            civ_core::SimTime::from_date(
                d.year + m.div_euclid(12),
                (m.rem_euclid(12) + 1) as u8,
                1,
                0,
                0,
            )
            .expect("a date")
            .minutes()
        };
        // Lived until huts stand, to a month's first day.
        let mut months = 0;
        while smoke::lived_buildings(&sim) == 0 && months < 14 {
            let to = first_of(&sim, 1);
            run.live_to(&mut sim, to).expect("lives");
            months += 1;
        }
        assert!(
            smoke::lived_buildings(&sim) > 0,
            "huts stand within {months} months"
        );
        // One month, ending on the next month's first day: its buildings are counted.
        let before = run.lived_building_months;
        let to = first_of(&sim, 1);
        run.live_to(&mut sim, to).expect("lives");
        assert_eq!(
            run.lived_building_months - before,
            smoke::lived_buildings(&sim),
            "the month that began as the call ended is counted"
        );
    }

    #[test]
    fn a_lived_run_counts_what_the_observer_brought_and_judges_its_outbreak() {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Epidemics".into(),
                seed: 2,
                preset_id: PRESET.to_owned(),
                size_cells: 512,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: false,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &content,
            [3; 16],
        )
        .expect("world");
        sim.set_speed(SPEED_MAX).expect("Max");
        sim.advance_to_midnight().expect("midnight");
        let mut run = LongRun::begin(&sim);
        let someone = sim
            .people()
            .households
            .iter()
            .find_map(|(_, x)| x.members.first().copied())
            .expect("someone");
        sim.plague(someone, "core:disease/cholera")
            .expect("brought");
        let start = sim.now().minutes();
        run.live_to(&mut sim, start + 75 * 1_440).expect("lives");
        let mut seen = std::mem::take(&mut run.epidemics);
        seen.finish(&sim);
        assert_eq!(seen.introduced, 1);
        assert!(seen.cases >= 1 && seen.cases >= seen.ill && seen.ill >= seen.died);
        let outbreaks = sim.people().sickness.outbreaks().len();
        assert_eq!(seen.outbreaks.len(), outbreaks);
        assert!(
            seen.outbreaks
                .iter()
                .all(|o| o.name.starts_with("Cholera "))
        );
        let mut w = world(2, &[30]);
        w.epidemics = seen;
        let row = epidemics(&[w]);
        assert!(
            row.text.starts_with("1 brought by the observer; "),
            "{}",
            row.text
        );
    }

    /// What the harvest margins row reads from a world (the ninth coverage pass, §8 18, third):
    /// the counters as they stand, fuel by sale and barter and no other good, and the laws
    /// keeping the stubble on record, passed and in force each counted by its own mark.
    #[test]
    fn the_harvest_margins_are_read_from_the_counters_the_fuel_traded_and_the_laws_on_record() {
        use civ_agents::ledger::Channel;
        use civ_agents::params::GoodUse;
        use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome, PolicyKind};
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Margins".into(),
                seed: 1,
                preset_id: PRESET.to_owned(),
                size_cells: 512,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: true,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &content,
            [9; 16],
        )
        .expect("world");
        // A month on, the settlement has its polity; what it has done so far is the base.
        sim.advance_minutes(30 * 24 * 60).expect("advances");
        let base = MarginsSeen::of(&sim);
        let rules = sim.rules().clone();
        let goods = &rules.catalog.goods;
        let fuel = goods
            .iter()
            .position(|g| g.purpose == GoodUse::Fuel)
            .expect("a fuel");
        let food = goods
            .iter()
            .position(|g| g.purpose == GoodUse::Food)
            .expect("a food");
        let policy = rules
            .catalog
            .policies
            .iter()
            .position(|p| p.kind == PolicyKind::KeepStubble)
            .expect("the core keeps the stubble") as u16;
        let now = sim.now();
        let ids: Vec<civ_core::PermanentId> = (1..=3)
            .map(|n| civ_core::PermanentId::from_raw(u64::MAX - n).expect("non-zero"))
            .collect();
        let pop = sim.people_mut_for_tests();
        let sponsor = pop
            .people
            .iter()
            .next()
            .map(|(_, p)| p.id)
            .expect("someone");
        let law = |id, status, outcome| Law {
            id,
            policy,
            kind: PolicyKind::KeepStubble,
            levy_share: 0.0,
            holder: None,
            relief_days: 0.0,
            sanction: Default::default(),
            hours: (0, 0),
            status,
            sponsor,
            proposed: now,
            issue: IssueKind::FoodShort,
            meets_day: now.day_index(),
            decided: Some(now),
            outcome,
            eligible: 0,
            stances: Vec::new(),
            known: Vec::new(),
            compliance: Default::default(),
            watch: Default::default(),
            body: None,
            ends: None,
            agreement: None,
            target: None,
            let_go: Default::default(),
        };
        let polity = pop.polities.first_mut().expect("a polity");
        polity
            .laws
            .push(law(ids[0], LawStatus::InForce, Some(Outcome::Passed)));
        polity
            .laws
            .push(law(ids[1], LawStatus::Superseded, Some(Outcome::Passed)));
        polity
            .laws
            .push(law(ids[2], LawStatus::Rejected, Some(Outcome::Failed)));
        pop.transfers.add(Channel::Sale, fuel, 10.0);
        pop.transfers.add(Channel::Barter, fuel, 5.0);
        pop.transfers.add(Channel::Gift, fuel, 7.0);
        pop.transfers.add(Channel::Sale, food, 100.0);
        pop.margins = civ_agents::ledger::Margins::default();
        pop.margins.reapings = 2;
        pop.margins.reaped_h = 3.5;
        pop.margins.reaped_paid_kg = 4.0;
        pop.margins.gleaned_able_kg = 1.0;
        pop.margins.gleaned_other_kg = 6.0;
        pop.margins.sowing_kept = 2;
        pop.margins.sowing_kept_ha = 0.3;
        pop.margins.sowing_lapsed_seed_kg = 0.004;
        let seen = MarginsSeen::of(&sim);
        assert_eq!(
            seen,
            MarginsSeen {
                reapings: 2,
                reaped_h: 3.5,
                reaped_paid_kg: 4.0,
                gleaned_able_kg: 1.0,
                gleaned_other_kg: 6.0,
                fuel_sold_kg: base.fuel_sold_kg + 10.0,
                fuel_bartered_kg: base.fuel_bartered_kg + 5.0,
                stubble_proposed: base.stubble_proposed + 3,
                stubble_passed: base.stubble_passed + 2,
                stubble_in_force: base.stubble_in_force + 1,
                sowing_kept: 2,
                sowing_kept_ha: 0.3,
                sowing_lapsed_seed_kg: 0.004,
                ..MarginsSeen::default()
            }
        );
    }

    #[test]
    fn the_harvest_margins_row_reports_each_world() {
        let mut worlds = vec![world(1, &[40]), world(2, &[40])];
        worlds[0].margins = MarginsSeen {
            reapings: 12,
            reaped_h: 30.4,
            reaped_paid_kg: 45.0,
            gleaned_able_kg: 20.0,
            gleaned_other_kg: 100.0,
            fuel_sold_kg: 60.0,
            fuel_bartered_kg: 15.0,
            stubble_proposed: 2,
            stubble_passed: 1,
            stubble_in_force: 1,
            agreed_field: 9,
            agreed_field_drifted: 4,
            agreed_field_paid_kg: 12.0,
            agreed_field_read_kg: 12.6,
            agreed_field_short_kg: 0.4,
            agreed_workshop: 1,
            agreed_workshop_drifted: 0,
            harvest_kg: 6000.0,
            sowing_kept: 3,
            sowing_kept_ha: 0.4625,
            sowing_lapsed_seed_kg: 0.01,
        };
        let row = margins(&worlds);
        assert_eq!(row.grade, Grade::Green);
        assert_eq!(
            row.text,
            "every world gleaned 0.5 % to 5 % of its harvest; world 1: 6000 kg reaped, 2.0 % of \
             it gleaned; 12 sessions of reaping hired, 30 h, paid 45 kg of \
             grain; 120 kg gleaned, 20 kg of it by those who could earn the harvest wage; 60 kg \
             of fuel sold, 15 kg bartered; 2 laws keeping the stubble proposed, 1 passed, 1 in \
             force; 9 field sessions paid as agreed (4 drifted), 12 kg of grain against 13 kg at \
             the rate read at the work, 0 kg short; 1 workshop session (0 drifted); 3 fields \
             kept part-sown at a close, 0.46 ha under the shares; 0.0 kg of seed lost in ground \
             that lapsed; world 2: nothing reaped; no reaping hired; nothing gleaned; no fuel \
             traded; no law keeping the stubble proposed; no session paid as agreed; no field \
             kept part-sown at a close, no seed lost"
        );
        assert_eq!(margins(&[]).text, "no world was lived");
    }

    #[test]
    fn the_hearths_row_reports_meals_by_a_fire_lit_for_them_and_is_never_graded() {
        let mut worlds = vec![world(1, &[40]), world(2, &[40]), world(3, &[40])];
        worlds[0].hearths = HearthsSeen {
            meals: 1204,
            dish_wood_kg: 310.4,
            kcal: 612_000.0,
        };
        worlds[2].hearths = HearthsSeen {
            meals: 1,
            dish_wood_kg: 0.2,
            kcal: 500.0,
        };
        let row = hearths(&worlds);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "reported, not graded: world 1: 1204 meals by a fire lit for them, 310 kg of wood for \
             their dishes, 0.6 Mcal eaten; world 2: no fire lit for a meal; world 3: 1 meal by a \
             fire lit for it, 0 kg of wood for their dishes, 0.0 Mcal eaten"
        );
        assert_eq!(hearths(&[]).text, "no world was lived");
    }

    #[test]
    fn the_ovens_row_reports_waits_and_the_keep_and_is_never_graded() {
        let mut worlds = vec![world(1, &[40]), world(2, &[40])];
        worlds[0].ovens = OvensSeen {
            knowing: 12,
            standing: 5,
            waits: vec![300, 12, 40, 9, 55],
            open: vec![1100, 20],
            gone: 1,
            not_begun: 1200,
            cut_short: 2200,
            held_households: 9,
            most_held: 800,
        };
        worlds[1].ovens = OvensSeen {
            knowing: 1,
            ..OvensSeen::default()
        };
        let row = ovens(&worlds);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "reported, not graded: world 1: 12 households know how to build an oven, 5 ovens \
             standing; 5 waits ended with an oven standing (median 40 days, longest 300), 2 waits \
             open (longest 1100 days), 1 wait ended with its household gone; the keep held back \
             an oven's wood at 3400 weighings (1200 not begun, 2200 cut short) by 9 households, \
             at most 800 at one; world 2: 1 household knows how to build an oven, 0 ovens \
             standing; no household weighed building one; the keep held back no oven's wood"
        );
        assert_eq!(ovens(&[]).text, "no world was lived");
    }

    #[test]
    fn the_vehicles_left_row_reports_each_kind_and_the_would_be_rights() {
        // The A6 counter: reported, never graded; only the kinds that came are named.
        let mut worlds = vec![world(1, &[40]), world(2, &[40])];
        worlds[0].vehicles_left = VehiclesLeftSeen {
            passed_far: 1,
            at_passing: vec![1, 0, 1, 0, 0],
            moved_along: 3,
            at_move: vec![0, 0, 0, 0, 1],
            taken_up: 2,
            taken_up_left: 1,
            against_right: 1,
            against_right_tied: 1,
            by_right: 0,
            line_ended: 0,
            standing: 1,
        };
        let row = vehicles_left(&worlds);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "reported, not graded: world 1: at passings far off 1 went whole, 2 left (being made \
             1, beyond a fetch's walk 1); at moves 3 went along, 1 left (within it but no way \
             that day 1); 2 nobody held taken up, 1 of them left so: 1 while the household it \
             would be owed to lived (1 by a household tied to it), 0 by that household itself; 0 \
             would-be rights ended with their household, 1 standing; world 2: at passings far \
             off 0 went whole, 0 left; at moves 0 went along, 0 left; 0 nobody held taken up, 0 \
             of them left so: 0 while the household it would be owed to lived (0 by a household \
             tied to it), 0 by that household itself; 0 would-be rights ended with their \
             household, 0 standing"
        );
        assert_eq!(vehicles_left(&[]).text, "no world was lived");
    }

    #[test]
    fn the_loaded_ground_row_reports_the_sweep_by_farm_and_footing() {
        // The D6 probe: reported, never graded; three significant figures.
        let mut worlds = vec![world(1, &[40])];
        let five = |x: f64| (0..5).map(|i| x * 10f64.powi(i)).collect::<Vec<_>>();
        worlds[0].handled = HandledSeen {
            steps: 1200,
            loaded_steps: [[0, 0], [30, 10]],
            loaded_h: [[0.0, 0.0], [12.0, 4.0]],
            dose: [[vec![0.0; 5], vec![0.0; 5]], [five(0.0123), five(0.00456)]],
            workers: [0, 3],
            most: five(0.001),
        };
        let row = handled(&worlds);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "reported, not graded: world 1: 1200 field work steps; would-be doses at 0.1, 1, 10, \
             100, 1000 m²/h; on a farm (a sewer led onto it): 30 steps by its household's own \
             (12.0 h) and 10 hired (4.0 h), 3 workers; own 0.0123, 0.123, 1.23, 12.3, 123; hired \
             0.00456, 0.0456, 0.456, 4.56, 45.6; on other fields holding a load: none; most in \
             one step 0.00100, 0.0100, 0.100, 1.00, 10.0; nothing dosed"
        );
        assert_eq!(handled(&[]).text, "no world was lived");
    }

    #[test]
    fn the_land_row_reports_densities_ground_paid_for_plans_and_reckoned_worth() {
        // M8c slice CX (ADR-0030 §7): reported; grey with nothing to say, graded on the
        // footprint's density alone (`docs/briefs/dashboard-grades.md` §2).
        assert_eq!(land(&[world(1, &[30])]).grade, Grade::Gray);
        assert!(
            land(&[world(1, &[30])])
                .text
                .contains("no settlement stood")
        );
        let mut w = world(1, &[30]);
        w.land = LandSeen {
            settlements: vec![("Oakholt".to_owned(), 40, 2.0, 0.25)],
            fees_kcal: 5000.0,
            rents_kcal: 0.0,
            plans: vec![(0.5, 24, 6, 2, 1, 1)],
            reckoned: [(4, 20.0), (2, 2.0), (0, 0.0)],
        };
        let row = land(&[w]);
        assert_eq!(row.grade, Grade::Green);
        for words in [
            "Oakholt 40 residents, 20 a hectare of its 2.0 ha footprint and 160 of its 0.25 ha",
            "5000 kcal in fees",
            "a plan reserving 0.50 ha, 6 of 24 parcels given, 2 buildings begun on its ground \
             (1 no case names, 1 cases waiting)",
            "under 100 m from the hearth 5.0 h a year over 4, 100-300 m from the hearth 1.0 h",
        ] {
            assert!(row.text.contains(words), "{words:?} in {}", row.text);
        }
        // A world as lived: its settlement, residents and footprint once homes stand.
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Land".into(),
                seed: 2,
                preset_id: PRESET.to_owned(),
                size_cells: 512,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: false,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &content,
            [3; 16],
        )
        .expect("world");
        sim.set_speed(SPEED_MAX).expect("Max");
        sim.advance_minutes(20 * 1_440).expect("lives");
        let seen = LandSeen::of(&sim);
        assert_eq!(seen.settlements.len(), 1);
        let (_, residents, footprint, homes) = seen.settlements[0].clone();
        assert!(residents > 0 && footprint > 0.0 && homes > 0.0, "{seen:?}");
        assert!(footprint >= homes, "{seen:?}");
        assert!(
            seen.reckoned.iter().map(|r| r.0).sum::<u32>() > 0,
            "{seen:?}"
        );
    }

    #[test]
    fn the_water_row_reports_where_water_was_drawn_wells_and_use_over_all_worlds() {
        let mut a = world(1, &[40]);
        a.water = WaterSeen {
            draws: Draws {
                wells: 50,
                short: 5,
                springs: 0,
                banks: 50,
                litres: 1_450.0,
            },
            wells: [1, 4, 0, 0],
            people: 10,
            use_l: 200.0,
            least_l: 20.0,
            most_l: 20.0,
        };
        let mut b = world(2, &[40]);
        b.water = WaterSeen {
            draws: Draws {
                banks: 100,
                litres: 1_500.0,
                ..Draws::default()
            },
            wells: [0, 0, 1, 1],
            people: 10,
            use_l: 100.0,
            least_l: 10.0,
            most_l: 10.0,
        };
        // A world with nobody left adds its loads and wells, not its use.
        let mut c = world(3, &[40, 0]);
        c.water.draws.springs = 0;
        let row = water(&[a, b, c]);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "200 loads, 25% from wells (10% of them short of a load), none at springs, 75% at the \
             water's edge; wells at the end: 4 open, 1 being dug, 1 given up dry, 1 fallen in; \
             people used 15.0 L a day on average (households 10-20 L)"
        );
        assert_eq!(
            water(&[]).text.split("; ").last(),
            Some("nobody left to use any")
        );
    }

    #[test]
    fn a_life_table_of_a_constant_rate_lives_about_its_inverse() {
        // A death rate of 0.03 a year at every age lives about 33 years on average.
        let exposure = [1000.0; AGE_FROM.len()];
        let deaths = [30; AGE_FROM.len()];
        let e0 = life_expectancy(&exposure, &deaths);
        assert!((30.0..36.0).contains(&e0), "{e0}");
        // Deaths among infants only take years off.
        let mut infants = deaths;
        infants[0] = 300;
        assert!(life_expectancy(&exposure, &infants) < e0 - 5.0);
    }

    /// The twenty-eighth coverage pass: the life table's arithmetic, worked by hand. Everyone
    /// lives each age group whole until a group with deaths; the open group lives its inverse
    /// rate, or five years with no deaths seen; nobody dies twice.
    #[test]
    fn a_life_table_is_worked_group_by_group() {
        let last = AGE_FROM.len() - 1;
        // No deaths: 85 years to the open group, and five more.
        let none = life_expectancy(&[1.0; AGE_FROM.len()], &[0; AGE_FROM.len()]);
        assert!((none - 90.0).abs() < 1e-9, "{none}");
        // Deaths at a rate of 0.5 in the first year (those dying living a tenth of it), 0.25 in
        // the next four (a year and a half), 0.1 from 40 to 45 (half of it) and 0.5 in the open
        // group.
        let mut exposure = [1.0; AGE_FROM.len()];
        let mut deaths = [0; AGE_FROM.len()];
        (exposure[0], deaths[0]) = (2.0, 1);
        (exposure[1], deaths[1]) = (4.0, 1);
        (exposure[9], deaths[9]) = (10.0, 1);
        (exposure[last], deaths[last]) = (6.0, 3);
        let q = |n: f64, a: f64, m: f64| n * m / (1.0 + (n - a) * m);
        let mut alive = 1.0;
        let mut lived = 0.0;
        for (n, a, m) in [(1.0, 0.1, 0.5), (4.0, 1.5, 0.25)] {
            let dying = alive * q(n, a, m);
            lived += n * (alive - dying) + a * dying;
            alive -= dying;
        }
        // 5 to 40 untouched.
        lived += 35.0 * alive;
        let dying = alive * q(5.0, 2.5, 0.1);
        lived += 5.0 * (alive - dying) + 2.5 * dying;
        alive -= dying;
        // 45 to 85 untouched, then the open group at a rate of 0.5.
        lived += 40.0 * alive + alive / 0.5;
        let e0 = life_expectancy(&exposure, &deaths);
        assert!((e0 - lived).abs() < 1e-9, "{e0} against {lived}");
        // A rate so high everyone dies in the first year: they live a tenth of it, no less.
        let mut infants = [0; AGE_FROM.len()];
        infants[0] = 100;
        let e0 = life_expectancy(&[1.0; AGE_FROM.len()], &infants);
        assert!((e0 - 0.1).abs() < 1e-9, "{e0}");
    }

    /// The twenty-eighth coverage pass: a world's vital rates read from its people's records,
    /// each person exposed from their coming or the run's start to their death, leaving or the
    /// run's end.
    #[test]
    fn the_vital_rates_are_read_from_the_records_over_the_run() {
        use civ_agents::{Cause, Origin, PersonRecord, ResidenceWhy, Sex, Stay};
        use civ_core::SimTime;
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Vitals".into(),
                seed: 1,
                preset_id: PRESET.to_owned(),
                size_cells: 512,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: true,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &content,
            [9; 16],
        )
        .expect("world");
        // A run of three and a half years to now: three whole years judge a worst year.
        let y = MINUTES_PER_YEAR;
        let end = sim.now().minutes();
        let start = end - 7 * y / 2;
        let at = |years: f64| SimTime::from_minutes(start + (years * y as f64) as i64);
        let record =
            |n: u64, born: f64, came: f64, died: Option<(f64, Cause)>, left: Option<f64>| {
                PersonRecord {
                    id: civ_core::PermanentId::from_raw(u64::MAX - n).expect("non-zero"),
                    given: format!("P{n}"),
                    sex: Sex::Female,
                    born: at(born),
                    died: died.map(|(t, c)| (at(t), c)),
                    left: left.map(at),
                    mother: None,
                    father: None,
                    origin: Origin::Founder,
                    residence: vec![Stay {
                        settlement: None,
                        since: at(came),
                        why: ResidenceWhy::Born,
                    }],
                }
            };
        let records = [
            // Here before the run, through it: 3.5 years.
            record(1, -30.0, -1.0, None, None),
            // Dies in its second year: 1.5.
            record(2, -20.0, -20.0, Some((1.5, Cause::Starvation)), None),
            // Born the minute it began, dead within the year: 0.75, a birth judged and an
            // infant death.
            record(3, 0.0, 0.0, Some((0.75, Cause::Unspecified)), None),
            // Born a year before its end: 1, a birth judged.
            record(4, 2.5, 2.5, None, None),
            // A mother dying in childbirth the minute the third year began: 2.
            record(5, -25.0, -25.0, Some((2.0, Cause::Childbirth)), None),
            // Leaves the world half way through the first year: 0.5.
            record(6, -10.0, -10.0, None, Some(0.5)),
            // Arrives as the third year begins: 1.5.
            record(7, -40.0, 2.0, None, None),
            // Died before the run: nothing.
            record(8, -50.0, -50.0, Some((-0.5, Cause::Unspecified)), None),
            // Two dying in the half year at the end, not a whole year: 3.25 and 3.375.
            record(9, -60.0, -60.0, Some((3.25, Cause::Unspecified)), None),
            record(10, -61.0, -61.0, Some((3.375, Cause::Unspecified)), None),
            // Born in the third year and dying on its first birthday, not before it: a birth
            // judged, no infant death.
            record(11, 2.25, 2.25, Some((3.25, Cause::Unspecified)), None),
            // Dying the minute the run ends: a death of the run.
            record(12, -70.0, -70.0, Some((3.5, Cause::Unspecified)), None),
        ];
        let first_day = start.div_euclid(civ_core::time::MINUTES_PER_DAY);
        let attended = |day: i64, lived: bool| civ_agents::sickness::BirthAttended {
            attendant: civ_core::PermanentId::from_raw(1).expect("non-zero"),
            household: civ_core::PermanentId::from_raw(1).expect("non-zero"),
            day,
            lived,
        };
        let pop = sim.people_mut_for_tests();
        pop.records = records.iter().map(|r| (r.id, r.clone())).collect();
        pop.sickness.attended = vec![
            attended(first_day - 1, false),
            attended(first_day, true),
            attended(first_day + 400, false),
            attended(first_day + 500, true),
        ];
        let seen = VitalsSeen::of(&sim, start);
        assert_eq!(
            seen,
            VitalsSeen {
                person_years: 21.875,
                births: 3,
                deaths: 7,
                births_judged: 3,
                infant_deaths: 1,
                e0: None,
                // Alive as each year began: 8, 6 and 5 (and 7 as the half year began); dying in
                // it: 1, 1 and 1 (and 4).
                worst_year: Some((3, 0.2)),
                births_attended: 3,
                maternal_deaths: 1,
                maternal_attended: 1,
            }
        );
        // Thirty deaths read a life table: thirty people aged 74.5 as the run began, two dying
        // 0.4 years into it, in their age group, and 28 dying 0.9 years into it, half a year in
        // it and 0.4 in the next; and a child of ten living on through the run.
        let old: Vec<PersonRecord> = (0..30)
            .map(|n| {
                let died = if n < 2 { 0.4 } else { 0.9 };
                record(
                    100 + n,
                    -74.5,
                    -74.5,
                    Some((died, Cause::Unspecified)),
                    None,
                )
            })
            .chain([record(200, -10.0, -10.0, None, None)])
            .collect();
        sim.people_mut_for_tests().records = old.iter().map(|r| (r.id, r.clone())).collect();
        let seen = VitalsSeen::of(&sim, start);
        assert_eq!(seen.deaths, LIFE_TABLE_DEATHS);
        let mut exposure = [0.0; AGE_FROM.len()];
        let mut deaths = [0; AGE_FROM.len()];
        (exposure[3], exposure[15], exposure[16]) = (3.5, 14.8, 11.2);
        (deaths[15], deaths[16]) = (2, 28);
        let e0 = seen.e0.expect("a life table");
        assert!(e0 > 70.0, "nobody died before seventy: {e0}");
        assert!(
            (e0 - life_expectancy(&exposure, &deaths)).abs() < 1e-6,
            "{e0}"
        );
        assert_eq!(
            seen.worst_year,
            Some((1, 30.0 / 31.0)),
            "thirty of 31 in the first year"
        );
    }

    #[test]
    fn the_vital_rates_row_reports_each_world_and_grades_the_worst_year() {
        let mut w = world(3, &[40]);
        w.vitals = VitalsSeen {
            person_years: 400.0,
            births: 16,
            deaths: 12,
            births_judged: 10,
            infant_deaths: 2,
            e0: None,
            worst_year: Some((7, 0.125)),
            births_attended: 6,
            maternal_deaths: 2,
            maternal_attended: 1,
        };
        let row = vitals(&[w.clone()]);
        // 12.5 % in its worst year against a mean of 12 in 400 person-years (3.0 %): beyond
        // 3.0 + 4.6 points, worse than a severe famine.
        assert_eq!(row.grade, Grade::Amber);
        assert_eq!(
            row.text,
            "worse than a severe famine: world 3's year 7, 12.5 % dying against a mean of 3.0 %; \
             world 3: 16 born and 12 died in 400 person-years (40 and 30 a \
             thousand), 200 of a thousand born died before one (2 of 10), too few deaths for a \
             life table (under 30), its worst year 7, 12.5 % of its people dying, 2 mothers died \
             in childbirth: 1 of 6 births attended, 1 of 10 not"
        );
        assert_eq!(vitals(&[]).text, "no world was lived");
        // 7.5 % is within 3.0 + 4.6 points; another world with no whole year is not judged.
        w.vitals.worst_year = Some((7, 0.075));
        let mut young = world(4, &[40]);
        young.vitals.person_years = 0.5;
        let row = vitals(&[w.clone(), young.clone()]);
        assert_eq!(row.grade, Grade::Green);
        assert!(
            row.text
                .starts_with("no world's worst year beyond a severe famine's excess; world 3:"),
            "{}",
            row.text
        );
        assert_eq!(vitals(&[young]).grade, Grade::Gray);
    }

    #[test]
    fn the_harvest_margins_row_grades_the_share_of_each_harvest_gleaned() {
        let seen = |harvest_kg: f64, gleaned: f64| MarginsSeen {
            harvest_kg,
            gleaned_able_kg: gleaned / 2.0,
            gleaned_other_kg: gleaned / 2.0,
            ..MarginsSeen::default()
        };
        let mut a = world(1, &[40]);
        a.margins = seen(10_000.0, 200.0);
        let mut b = world(2, &[40]);
        b.margins = seen(0.0, 0.0);
        let row = margins(&[a.clone(), b.clone()]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(
            row.text.starts_with(
                "every world gleaned 0.5 % to 5 % of its harvest; world 1: 10000 kg reaped, 2.0 % \
                 of it gleaned;"
            ),
            "{}",
            row.text
        );
        assert!(
            row.text.contains("world 2: nothing reaped;"),
            "{}",
            row.text
        );
        // A harvest nobody gleaned, and one gleaned past 5 %, are both outside.
        b.margins = seen(5_000.0, 0.0);
        let mut c = world(3, &[40]);
        c.margins = seen(1_000.0, 80.0);
        let row = margins(&[a, b.clone(), c]);
        assert_eq!(row.grade, Grade::Amber);
        assert!(
            row.text.starts_with(
                "outside 0.5 % to 5 % of the harvest: world 2 gleaned 0.00 %, world 3 gleaned \
                 8.00 %;"
            ),
            "{}",
            row.text
        );
        b.margins = seen(0.0, 0.0);
        assert_eq!(
            margins(&[b]).text.split(';').next(),
            Some("no world reaped")
        );
    }

    #[test]
    fn the_land_row_grades_each_standing_settlements_footprint_density() {
        let mut a = world(1, &[40]);
        a.land.settlements = vec![
            ("Ashford".to_owned(), 40, 1.6, 0.4),
            ("Gone".to_owned(), 0, 3.0, 0.0),
        ];
        let row = land(&[a.clone()]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(
            row.text
                .starts_with("every settlement 1 to 1,000 people a hectare; Ashford 40 residents"),
            "{}",
            row.text
        );
        a.land.settlements.push(("Wide".to_owned(), 6, 20.2, 0.1));
        let row = land(&[a]);
        assert_eq!(row.grade, Grade::Amber);
        assert!(
            row.text.starts_with(
                "outside 1 to 1,000 people a hectare: world 1's Wide, 6 people on 20.2 ha (0.3 a \
                 hectare);"
            ),
            "{}",
            row.text
        );
    }

    #[test]
    fn rows_without_enough_to_judge_are_grey_say_why_and_never_pass() {
        let worlds = vec![world(1, &[40]), world(2, &[40])];
        let rows = grade(&worlds, 1);
        let grey: Vec<&str> = rows
            .iter()
            .filter(|r| r.grade == Grade::Gray)
            .map(|r| r.name)
            .collect();
        for name in [
            "Food prices",
            "Wealth Gini",
            "Firm sizes",
            "Structural failures",
            "Settlement sizes",
            "Contacts",
            "Moves",
            "Price convergence",
            "Neighbours",
            "Crime and poverty",
            "Justice",
            "Water",
            "Epidemics",
            "Floods and storms",
            "Regimes",
            "Land",
            "Harvest margins",
            "Vital rates",
            "Cut off by water",
            "Ferrying",
            "Hearths lit for meals",
            "Ovens and the keep",
            "Vehicles left behind",
            "Field work on loaded ground",
        ] {
            assert!(grey.contains(&name), "{name} grey: {grey:?}");
        }
        assert!(
            rows.iter()
                .filter(|r| r.grade == Grade::Gray)
                .all(|r| !r.text.is_empty())
        );
        let dashboard = Dashboard {
            version: "",
            content: String::new(),
            mode: "",
            preset: PRESET,
            size: 0,
            years: 1,
            groups: GROUPS,
            seconds: 0.0,
            worlds,
            rows,
        };
        // Only population and the accounts are graded, both worlds keep their bands and no
        // settlement's accounts failed: a pass, but no grey row counts as one (the Cut off by
        // water, Ferrying, Hearths lit for meals, Ovens and the keep, Vehicles left behind and
        // Field work on loaded ground rows, reported and never graded, the twenty-second to the
        // twenty-seventh).
        assert!(dashboard.passed());
        assert_eq!(dashboard.summary(), "2 passed, 27 not yet applicable");
    }

    #[test]
    fn the_cut_off_row_reports_crossings_wanted_and_grades_nothing() {
        let mut a = world(1, &[40]);
        a.wanted = WantedSeen {
            households: 3,
            settlements: 1,
            wants: 12.5,
            hours: 40.0,
            by_kind: vec![("errands".to_owned(), 2.5), ("visits".to_owned(), 10.0)],
            banks: vec![("Ashford".to_owned(), 990, 222, 9.0)],
        };
        let b = world(2, &[40]);
        let row = cut_off(&[a, b]);
        assert_eq!(row.grade, Grade::Gray);
        assert!(
            row.text.contains(
                "world 1: 3 households of 1 settlements hold 12.5 days wanted (errands 2.5, \
                 visits 10.0), 40 hours; busiest banks Ashford at (990,222) 9.0"
            ),
            "{}",
            row.text
        );
        assert!(row.text.contains("world 2: none held"), "{}", row.text);
    }

    #[test]
    fn the_ferrying_row_reports_crossings_and_stays_across_and_grades_nothing() {
        let mut a = world(1, &[40]);
        a.ferry = FerrySeen {
            boats: 2,
            crossings: 14,
            held_dropped: 3,
            no_boat: 1,
            closed_on_holder: 2,
            days_across: 1.5,
            across_now: 1,
        };
        let b = world(2, &[40]);
        let row = ferrying(&[a, b]);
        assert_eq!(row.grade, Grade::Gray);
        assert!(
            row.text.contains(
                "world 1: 2 boats, 14 crossings, 3 options left out for a boat another member \
                 held, 1 crossings found no boat, 2 closed on a holder across, 1.5 person-days \
                 across ended, 1 across now"
            ),
            "{}",
            row.text
        );
        assert!(
            row.text.contains("world 2: 0 boats, 0 crossings"),
            "{}",
            row.text
        );
    }

    #[test]
    fn the_justice_row_tallies_cases_by_who_heard_them_and_how_they_closed() {
        use civ_agents::crime::{Case, CaseStage, Order};
        let id = |n: u64| civ_core::PermanentId::from_raw(n).expect("non-zero");
        let case = |n: u32, stage, forum: bool, challenge: bool, departed| Case {
            id: n,
            incident: n,
            settlement: id(1),
            law: id(2),
            accuser: id(3),
            by: id(4),
            accused: id(5),
            accused_household: id(6),
            kcal: 1000.0,
            leads: Vec::new(),
            opened: 10,
            stage,
            heard: (stage != CaseStage::Open)
                .then(|| civ_core::SimTime::from_minutes(13 * 24 * 60)),
            eligible: 0,
            stances: Vec::new(),
            exiled: false,
            forum: forum.then(|| id(7)),
            challenge: challenge.then(|| id(8)),
            tags: 0,
            departed,
            loan: None,
            building: None,
        };
        let order = Order {
            cases: vec![
                case(1, CaseStage::Found, false, false, None),
                case(2, CaseStage::Settled, true, false, None),
                case(3, CaseStage::NotFound, true, false, Some(1)),
                case(4, CaseStage::Found, true, true, None),
                case(5, CaseStage::Open, true, false, None),
            ],
            ..Order::default()
        };
        let j = JusticeSeen::of(&order);
        assert_eq!((j.gathering, j.forum, j.challenges, j.struck), (1, 3, 1, 1));
        assert_eq!((j.found, j.not_found, j.settled, j.departed), (2, 1, 1, 1));
        assert_eq!((j.closed, j.days), (4, 12));
        let mut all = JusticeSeen::default();
        all.join(&j);
        all.join(&j);
        assert_eq!(all.closed, 8);
        assert!(
            all.words().contains("3.0 days to closure"),
            "{}",
            all.words()
        );
        // Findings written and still kept, and hearings that recalled one only from the page
        // (ADR-0025's "Writing arrives").
        let written = civ_agents::crime::WrittenFinding {
            case: 1,
            holder: id(9),
            writer: id(10),
            made: 13,
        };
        let order = Order {
            written: vec![written, written],
            read_hearings: 1,
            ..order
        };
        let j = JusticeSeen::of(&order);
        assert_eq!((j.written, j.read_hearings), (2, 1));
        let mut all = JusticeSeen::default();
        all.join(&j);
        all.join(&j);
        assert!(
            all.words().ends_with(
                "4 findings written and kept, 2 hearings recalled one only from the page"
            ),
            "{}",
            all.words()
        );
        assert!(
            !all.words().contains("stubble"),
            "said only where a breach was brought: {}",
            all.words()
        );
        // Cases brought for breaches of a stubble law, counted apart, with those found, read
        // from the breaches the polities keep and summed over the worlds (§8 21, first); a breach
        // never brought, or whose case is not in the order, is not counted.
        let breach = |case: Option<u32>| civ_agents::polity::StubbleBreach {
            day: 10,
            law: id(7),
            person: id(8),
            household: id(9),
            seen_by: Vec::new(),
            case,
        };
        let mut j = JusticeSeen::of(&order);
        j.count_breaches(
            &order,
            &[
                breach(Some(1)),
                breach(Some(3)),
                breach(None),
                breach(Some(99)),
            ],
        );
        assert_eq!((j.breach_cases, j.breach_found), (2, 1));
        let mut all = JusticeSeen::default();
        all.join(&j);
        all.join(&j);
        assert!(
            all.words().starts_with(
                "2 cases before the gathering, 6 before forums (4 of them for a breach of a \
                 stubble law, 2 found); 4 found"
            ),
            "{}",
            all.words()
        );
    }

    #[test]
    fn the_floods_row_reports_episodes_high_waters_damages_and_losses() {
        let mut a = world(1, &[40]);
        a.floods = FloodsSeen {
            flood_episodes: 2,
            high_waters: 5,
            buildings_flooded: 4,
            fields_lost: 1,
            spoiled_kg: 85.5,
            storm_episodes: 1,
            storm_damages: 3,
            ..FloodsSeen::default()
        };
        let mut b = world(2, &[40]);
        b.floods = FloodsSeen {
            flood_episodes: 1,
            high_waters: 2,
            buildings_flooded: 2,
            fields_lost: 0,
            spoiled_kg: 14.5,
            storm_episodes: 2,
            storm_damages: 4,
            ..FloodsSeen::default()
        };
        let row = floods(&[a.clone(), b.clone()]);
        assert_eq!(row.grade, Grade::Green);
        assert_eq!(
            row.text,
            "3 flood episodes (7 high waters); 6 buildings inundated, 1 fields lost, 100 kg spoiled; 3 storm episodes (7 damages)"
        );
        // Stores spoiled with no field lost is green, and says no field was lost.
        let row = floods(std::slice::from_ref(&b));
        assert_eq!(row.grade, Grade::Green);
        assert!(
            row.text.ends_with("; no field lost in any world"),
            "{}",
            row.text
        );
        // Floods without loss: too few to judge below 50 episodes, amber from 50.
        b.floods.spoiled_kg = 0.0;
        assert_eq!(floods(std::slice::from_ref(&b)).grade, Grade::Gray);
        b.floods.flood_episodes = FLOODS_WITHOUT_LOSS;
        let row = floods(&[b]);
        assert_eq!(row.grade, Grade::Amber);
        assert!(
            row.text.ends_with(
                "; floods without the loss to fields or stores research 03-07 §4 expects"
            ),
            "{}",
            row.text
        );
    }

    #[test]
    fn the_floods_row_says_what_of_the_observers_it_left_out() {
        let mut a = world(1, &[40]);
        a.floods = FloodsSeen {
            high_waters: 1,
            observer_high_waters: 2,
            observer_storm_damages: 1,
            ..FloodsSeen::default()
        };
        assert_eq!(
            floods(&[a]).text,
            "0 flood episodes (1 high waters); 0 buildings inundated, 0 fields lost, 0 kg spoiled; \
             0 storm episodes (0 damages); left out, the observer's: 2 high waters, 1 storm damages"
        );
    }

    #[test]
    fn floods_and_storms_the_observer_had_a_hand_in_are_left_out() {
        // ADR-0022 §14: statistics leave the observer's hazards out by origin.
        use civ_agents::floods::{HighWater, Origin, StormDamage};
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Floods counted".into(),
                seed: 2,
                preset_id: PRESET.to_owned(),
                size_cells: 512,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: false,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &content,
            [5; 16],
        )
        .expect("world");
        let now = sim.now();
        let high = |id: u32, origin: Origin, buildings: u32| HighWater {
            origin,
            id,
            reach: 0,
            settlement: None,
            at: (0.0, 0.0),
            began: now,
            ended: Some(now),
            peak_discharge: 100.0,
            peak_stage: 1.0,
            episode: None,
            buildings_flooded: buildings,
            fields_flooded: 0,
            spoiled_kg: 10.0 * buildings as f32,
            scoured_crossings: 0,
        };
        let storm = |id: u32, origin: Origin| StormDamage {
            origin,
            id,
            building: civ_core::PermanentId::from_raw(1).expect("id"),
            household: civ_core::PermanentId::from_raw(1).expect("id"),
            settlement: None,
            at: (0.0, 0.0),
            time: now,
            wind_speed_ms: 30.0,
            uplift_pa: 550.0,
            episode: None,
        };
        {
            let floods = &mut sim.people_mut_for_tests().floods;
            floods
                .high_waters
                .push(high(1, Origin::recorded(Vec::new()), 2));
            floods
                .high_waters
                .push(high(2, Origin::recorded(vec![7]), 9));
            floods
                .storm_damages
                .push(storm(1, Origin::recorded(vec![8])));
            floods.storm_damages.push(storm(2, Origin::default()));
        }
        let mut seen = FloodsSeen::default();
        seen.count(&sim);
        assert_eq!(seen.high_waters, 1);
        assert_eq!(seen.buildings_flooded, 2);
        assert_eq!(seen.spoiled_kg, 20.0);
        assert_eq!(seen.observer_high_waters, 1);
        // An old snapshot's damage, whose source is unknown, is counted.
        assert_eq!(seen.storm_damages, 1);
        assert_eq!(seen.observer_storm_damages, 1);
        assert_eq!(
            (seen.bank_segments, seen.banks_breached, seen.ditches),
            (
                sim.land().banks.len() as u32,
                0,
                sim.land().ditches.len() as u32
            )
        );
    }

    #[test]
    fn the_floods_row_says_what_banks_and_ditches_were_made() {
        let mut a = world(1, &[40]);
        a.floods = FloodsSeen {
            bank_segments: 3,
            banks_breached: 1,
            ditches: 2,
            ..FloodsSeen::default()
        };
        assert_eq!(
            floods(&[a]).text,
            "0 flood episodes (0 high waters); 0 buildings inundated, 0 fields lost, 0 kg spoiled; \
             0 storm episodes (0 damages); 3 flood bank segments raised (1 breached), 2 irrigation \
             ditches dug"
        );
    }

    #[test]
    fn the_shaking_row_reports_what_the_observers_shakings_did() {
        let mut a = world(1, &[40]);
        assert_eq!(shaking(&[a.clone()]).text, "the ground was never shaken");
        a.shaking = ShakingSeen {
            events: 1,
            reached: 30,
            fell: 4,
            cracked: 6,
            deaths: 2,
        };
        let mut b = world(2, &[40]);
        b.shaking = ShakingSeen {
            events: 2,
            reached: 50,
            fell: 1,
            cracked: 3,
            deaths: 0,
        };
        let row = shaking(&[a, b]);
        assert_eq!(row.grade, Grade::Gray);
        assert_eq!(
            row.text,
            "3 shakings reached 80 buildings: 5 fell, 9 cracked, 2 died"
        );
    }

    #[test]
    fn crime_is_graded_by_its_direction_over_attempts_and_needs_enough() {
        let ranked = |n: u32, mean: f64| Ranked {
            n,
            richer: f64::from(n) * mean,
        };
        let mut a = world(1, &[40]);
        a.crime.attempts = ranked(20, 0.7);
        a.crime.takings = ranked(5, 0.8);
        // Twenty attempts: too few, and the row says why.
        let row = crime(&[a.clone()]);
        assert_eq!(row.grade, Grade::Gray);
        assert!(row.text.starts_with("too few"), "{}", row.text);
        // Two worlds' together are enough; the takers came from the poorer.
        let mut b = a.clone();
        b.seed = 2;
        b.crime.attempts = ranked(10, 0.6);
        let row = crime(&[a.clone(), b.clone()]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(
            row.text
                .starts_with("30 attempts, 0.67 of the takers' neighbours richer"),
            "{}",
            row.text
        );
        assert!(row.text.contains("10 takings (0.80)"), "{}", row.text);
        assert!(
            row.text.contains("none seen, none brought as cases"),
            "{}",
            row.text
        );
        assert!(row.text.ends_with("nothing gleaned"), "{}", row.text);
        // What the poor got without taking (research 08-22): gleaning, all told and by those
        // short of food, summed over the worlds; the grade is the attempts' alone.
        a.crime.gleaned_kg = 30.0;
        a.crime.gleaned_short_kg = 20.0;
        b.crime.gleaned_kg = 10.0;
        let row = crime(&[a.clone(), b.clone()]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(
            row.text
                .ends_with("40 kg gleaned, 20 kg of it by households short of food"),
            "{}",
            row.text
        );
        // Breaches of a stubble law, seen and brought, read from what the polities keep and
        // summed over the worlds (§8 20, first); said only where there were any.
        let breach = |case: Option<u32>| civ_agents::polity::StubbleBreach {
            day: 10,
            law: civ_core::PermanentId::from_raw(7).expect("an id"),
            person: civ_core::PermanentId::from_raw(8).expect("an id"),
            household: civ_core::PermanentId::from_raw(9).expect("an id"),
            seen_by: Vec::new(),
            case,
        };
        a.crime.count_breaches(&[breach(Some(3)), breach(None)]);
        b.crime.count_breaches(&[breach(None)]);
        assert_eq!((a.crime.stubble_breaches, a.crime.stubble_brought), (2, 1));
        let row = crime(&[a.clone(), b.clone()]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(
            row.text.ends_with(
                "20 kg of it by households short of food; 3 breaches of a stubble law seen, 1 \
                 brought as a case"
            ),
            "{}",
            row.text
        );
        // From the richer, or from any household alike: the wrong direction.
        b.crime.attempts = ranked(40, 0.2);
        assert_eq!(crime(&[a.clone(), b.clone()]).grade, Grade::Red);
        a.crime.attempts = ranked(30, 0.5);
        assert_eq!(crime(&[a]).grade, Grade::Red, "one half is no direction");
    }

    #[test]
    fn prices_and_workshops_fail_when_a_judged_world_misses() {
        let mut a = world(1, &[40]);
        a.asks = Some((Grade::Green, "grain asked +4 log points more".to_owned()));
        a.stocks = Some((Grade::Green, "rose".to_owned()));
        let mut b = a.clone();
        b.seed = 2;
        assert_eq!(food_prices(&[a.clone(), b.clone()]).grade, Grade::Green);
        b.asks = Some((Grade::Amber, "grain asked +1 log points more".to_owned()));
        assert_eq!(food_prices(&[a.clone(), b]).grade, Grade::Red);
        a.workshops = Some((Grade::Amber, "mean = median".to_owned()));
        assert_eq!(firm_sizes(&[a]).grade, Grade::Red);
    }

    #[test]
    fn moves_are_graded_per_100_residents_a_year_leaving_exiles_out_and_never_red() {
        // Ten years of 100 residents: 1,000 residents' years.
        let mut w = world(1, &[100; 10]);
        w.founders = 100;
        w.between = Between {
            moved: 8,
            founded: 4,
            married: 6,
            taken_in: 2,
            exiled: 40,
            fled: 0,
        };
        assert_eq!(moves(&[w.clone()]).grade, Grade::Gray, "one settlement");
        w.settlements = vec![("A".to_owned(), 50), ("B".to_owned(), 50)];
        let row = moves(&[w.clone()]);
        assert_eq!(row.grade, Grade::Green, "{}", row.text);
        assert!(row.text.contains("world 1: 2.0 "), "{}", row.text);
        assert!(row.text.contains("40 exiled not counted"), "{}", row.text);
        w.between = Between {
            moved: 3,
            exiled: 40,
            ..Between::default()
        };
        assert_eq!(moves(&[w.clone()]).grade, Grade::Amber, "0.3 is too few");
        w.between.moved = 150;
        assert_eq!(moves(&[w]).grade, Grade::Amber, "15 is too many, never red");
    }

    #[test]
    fn only_lives_the_one_world_asked_and_keeps_its_years_from_keep_from() {
        // To read a collapse again (plan §9): one seed lives alone, and a save is kept at the end
        // of every year from `keep_from`, not only every tenth.
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let content = civ_content::load(&root).registry.expect("content loads");
        let saves = tempfile::tempdir().expect("temp dir");
        let report = run(
            &content,
            DashboardOptions {
                size: 256,
                years: 1,
                groups: 1,
                only: Some(3),
                keep_from: Some(1),
                identity: Some([0x5a; 16]),
            },
            Some(saves.path()),
            &|_| {},
        );
        let seeds: Vec<u64> = report.worlds.iter().map(|w| w.seed).collect();
        assert_eq!(seeds, vec![3], "only world 3 lived");
        assert!(report.rows.is_empty(), "one world alone grades no row");
        // Made with the identity asked, and the identity kept and printed, so that a world seen
        // to fail can be made again exactly.
        assert_eq!(report.worlds[0].identity, "5a".repeat(16));
        assert!(
            format_world(&report.worlds[0]).ends_with(&format!("identity {}", "5a".repeat(16))),
            "{}",
            format_world(&report.worlds[0])
        );
        assert_eq!(
            report.worlds[0].saves.len(),
            1,
            "year 1's save kept, though not a tenth year: {:?}",
            report.worlds[0].failures
        );
    }

    /// A made-up world with every field filled and none left at its default, each number unlike
    /// the others'. Every struct is written out in full, so that a field added later does not
    /// compile until it is given a value here.
    fn filled(seed: u64) -> WorldRun {
        use crate::crossings;
        use crate::trade::{GoodSeen, PairSeen};
        let id = |n| civ_core::PermanentId::from_raw(n).expect("non-zero");
        let n = |k: u32| 10 * k + seed as u32;
        // Sevenths and thirteenths: no short decimal writes them.
        let f = |k: u32| f64::from(n(k)) / 7.0 + 1.0 / 13.0;
        let ranked = |k: u32| Ranked {
            n: n(k),
            richer: f(k),
        };
        let way = |k: u32| crossings::Way {
            contact: n(k),
            through: n(k + 1),
            crossed: crossings::Crossed {
                buildings: n(k + 2),
                admired: n(k + 3),
                brought: n(k + 4),
                seen: n(k + 5),
            },
        };
        WorldRun {
            seed,
            identity: format!("{:032x}", 0xabc0 + seed),
            regime: "Village fields".to_owned(),
            seconds: f(1),
            founders: 40,
            people: vec![40, 45 + seed as usize, 50],
            gini: vec![(1, 1.0 / 3.0, 40), (2, 0.41, 44)],
            lived_building_months: u64::from(n(400)),
            lived_failures: n(1),
            lived_failed: vec![(2, "Ash's house, 1 killed".to_owned())],
            empty_failures: n(2),
            stocks: Some((Grade::Green, "rose".to_owned())),
            asks: Some((Grade::Amber, "1.5 points higher".to_owned())),
            workshops: Some((Grade::Red, "the mean below the median".to_owned())),
            failures: vec!["the clock stopped in year 3".to_owned()],
            ended: Some("fell to 9 in year 3, from 50 at most".to_owned()),
            saves: vec![PathBuf::from("saves/dashboard/year 10.tce")],
            labels: vec!["council community (seasonal)".to_owned()],
            regimes: vec![("Council community".to_owned(), "its body sits".to_owned())],
            regimes_by_decade: vec![(10, vec!["Band".to_owned()])],
            crime: CrimeSeen {
                attempts: ranked(3),
                takings: ranked(4),
                seen: ranked(5),
                cases: ranked(6),
                gleaned_kg: f(7),
                gleaned_short_kg: f(8),
                stubble_breaches: n(9),
                stubble_brought: n(10),
            },
            justice: JusticeSeen {
                gathering: n(11),
                forum: n(12),
                found: n(13),
                not_found: n(14),
                unheard: n(15),
                lapsed: n(16),
                settled: n(17),
                withdrawn: n(18),
                challenges: n(19),
                struck: n(20),
                departed: n(21),
                days: i64::from(n(22)),
                closed: n(23),
                written: n(24),
                read_hearings: n(25),
                breach_cases: n(26),
                breach_found: n(27),
            },
            settlements: vec![("A".to_owned(), 30), ("B".to_owned(), 20)],
            accounting: vec!["A: 1 person unaccounted for in year 2".to_owned()],
            moves: smoke::Moves {
                births: n(28),
                deaths: n(29),
                arrivals: n(30),
                from_off_map: n(31),
                departures: n(32),
                off_map: n(6),
            },
            contacts: (n(34), f(35), n(36)),
            travel: TravelSeen {
                days: (0..civ_agents::travel::Occupation::ALL.len() as u32)
                    .map(|o| vec![n(37 + o); civ_agents::travel::BANDS])
                    .collect(),
                minutes: (0..civ_agents::travel::Occupation::ALL.len() as u32)
                    .map(|o| f(41 + o))
                    .collect(),
                purposes: vec![("farm".to_owned(), n(45), f(46))],
                modes: (0..civ_agents::travel::Mode::ALL.len() as u32)
                    .map(|m| (n(47 + m), f(50 + m)))
                    .collect(),
                waits: (n(53), f(54)),
            },
            land: LandSeen {
                settlements: vec![("A".to_owned(), 30, f(55), f(56))],
                fees_kcal: f(57),
                rents_kcal: f(58),
                plans: vec![(f(59), n(60), n(61), n(62), n(63), n(64))],
                reckoned: [(n(65), f(66)), (n(67), f(68)), (n(69), f(70))],
            },
            between: Between {
                moved: n(244),
                founded: n(245),
                married: n(246),
                taken_in: n(247),
                exiled: n(248),
                fled: n(249),
            },
            trade: vec![(
                "A".to_owned(),
                "B".to_owned(),
                PairSeen {
                    a: id(seed),
                    b: id(seed + 10),
                    trades: 40,
                    trips: 41,
                    walk_h: std::f64::consts::PI,
                    goods: vec![GoodSeen {
                        good: 3,
                        months: 36,
                        gap: f(71),
                        before: Some(f(72)),
                        paid_gap: Some(f(73)),
                        paid_months: 12,
                        band: f(74),
                        carried: f(75),
                        wrong_way: n(76),
                        carried_unasked: f(77),
                        bought_judged: n(78),
                        bought_no_home: n(79),
                        wrong_bought: n(80),
                        wrong_months: n(81),
                        carried_unjudged: f(82),
                    }],
                },
            )],
            neighbours: vec![(
                "A".to_owned(),
                "B".to_owned(),
                crossings::PairSeen {
                    a: id(seed),
                    b: id(seed + 10),
                    to_b: way(250),
                    to_a: way(256),
                },
            )],
            water: WaterSeen {
                draws: Draws {
                    wells: u64::from(n(83)),
                    short: u64::from(n(84)),
                    springs: u64::from(n(85)),
                    banks: u64::from(n(86)),
                    litres: f(87),
                },
                wells: [n(88), n(89), n(90), n(91)],
                people: n(92),
                use_l: f(93),
                least_l: f(94),
                most_l: f(95),
            },
            fires: FiresSeen {
                household_years: u64::from(n(96)),
                escapes: n(97),
                put_out: n(98),
                burned: n(99),
                spread: n(100),
                set: n(101),
                deaths: n(102),
                observer_burned: n(103),
                observer_spread: n(104),
                observer_deaths: n(105),
            },
            epidemics: EpidemicsSeen {
                introduced: n(106),
                cases: n(107),
                ill: n(108),
                died: n(109),
                water_cases: n(110),
                outbreaks: vec![OutbreakSeen {
                    id: n(111),
                    name: "Cholera at A".to_owned(),
                    cases: n(112),
                    water_cases: n(113),
                    source: Some("a well of A".to_owned()),
                    took: n(114),
                    drew: (n(115), n(116), n(117)),
                    rest: (n(118), n(119), n(120)),
                }],
            },
            floods: FloodsSeen {
                flood_episodes: n(121),
                high_waters: n(122),
                buildings_flooded: n(123),
                fields_lost: n(124),
                spoiled_kg: 0.1 + seed as f32 / 7.0,
                storm_episodes: n(125),
                storm_damages: n(126),
                observer_high_waters: n(127),
                observer_storm_damages: n(128),
                bank_segments: n(129),
                banks_breached: n(130),
                ditches: n(131),
            },
            shaking: ShakingSeen {
                events: n(132),
                reached: n(133),
                fell: n(134),
                cracked: n(135),
                deaths: n(136),
            },
            margins: MarginsSeen {
                reapings: n(137),
                reaped_h: f(138),
                reaped_paid_kg: f(139),
                gleaned_able_kg: f(140),
                gleaned_other_kg: f(141),
                fuel_sold_kg: f(142),
                fuel_bartered_kg: f(143),
                stubble_proposed: n(144),
                stubble_passed: n(145),
                stubble_in_force: n(146),
                agreed_field: n(147),
                agreed_field_drifted: n(148),
                agreed_field_paid_kg: f(149),
                agreed_field_read_kg: f(150),
                agreed_field_short_kg: f(151),
                agreed_workshop: n(152),
                agreed_workshop_drifted: n(153),
                harvest_kg: 40.0 * f(154),
                sowing_kept: n(155),
                sowing_kept_ha: f(156),
                sowing_lapsed_seed_kg: f(157),
            },
            hearths: HearthsSeen {
                // Beyond what a float holds exactly.
                meals: u64::MAX - seed,
                dish_wood_kg: f(158),
                kcal: f(159) * 1e9,
            },
            ovens: OvensSeen {
                knowing: n(160),
                standing: n(161),
                waits: vec![i64::from(n(162)), 3],
                open: vec![i64::from(n(163)), 5],
                gone: n(164),
                not_begun: u64::from(n(165)),
                cut_short: u64::from(n(166)),
                held_households: n(167),
                most_held: u64::from(n(168)),
            },
            vehicles_left: VehiclesLeftSeen {
                passed_far: n(169),
                at_passing: (170..175).map(n).collect(),
                moved_along: n(175),
                at_move: (176..181).map(n).collect(),
                taken_up: n(181),
                taken_up_left: n(182),
                against_right: n(183),
                against_right_tied: n(184),
                by_right: n(185),
                line_ended: n(186),
                standing: n(187),
            },
            handled: HandledSeen {
                steps: u64::from(n(188)),
                loaded_steps: [[1, 2], [3, 4]].map(|s| s.map(|k| u64::from(n(188 + k)))),
                loaded_h: [[1, 2], [3, 4]].map(|s| s.map(|k| f(192 + k))),
                // The least doses a sweep gives are far below one.
                dose: [[1, 2], [3, 4]]
                    .map(|s| s.map(|k| vec![f(196 + k) * 1e-12, f(200 + k), f(204 + k)])),
                workers: [n(209) as usize, n(210) as usize],
                most: vec![f(211) * 1e-300, f(212)],
            },
            giving_up: GivingUpSeen {
                reconsidered: u64::from(n(213)),
                on_outlook: u64::from(n(214)),
                held_by_bound: u64::from(n(215)),
                moved: u64::from(n(216)),
                left_map: u64::from(n(217)),
                vehicles_pulled: u64::from(n(218)),
                vehicles_came: u64::from(n(219)),
            },
            vitals: VitalsSeen {
                person_years: 40.0 * f(220),
                births: n(221),
                deaths: n(222),
                births_judged: n(223),
                infant_deaths: n(224),
                e0: Some(f(25)),
                worst_year: Some((2, 0.1 + seed as f64 / 70.0)),
                births_attended: n(225),
                maternal_deaths: n(226),
                maternal_attended: n(227),
            },
            wanted: WantedSeen {
                households: n(228),
                settlements: n(229),
                wants: f(230),
                hours: f(231),
                by_kind: vec![("visit".to_owned(), f(232)), ("move".to_owned(), f(233))],
                banks: vec![("A".to_owned(), n(234), n(235), f(236))],
            },
            ferry: FerrySeen {
                boats: n(237),
                crossings: n(238),
                held_dropped: n(239),
                no_boat: n(240),
                closed_on_holder: n(241),
                days_across: f(242),
                across_now: n(243),
            },
        }
    }

    /// The paths in `v` that hold a default: nothing, 0, false, "" or an empty list.
    fn at_default(v: &serde_json::Value, path: &str, out: &mut Vec<String>) {
        use serde_json::Value;
        let default = match v {
            Value::Null | Value::Bool(false) => true,
            Value::Bool(true) => false,
            Value::Number(x) => x.as_f64() == Some(0.0),
            Value::String(s) => s.is_empty(),
            Value::Array(list) => {
                for (i, x) in list.iter().enumerate() {
                    at_default(x, &format!("{path}[{i}]"), out);
                }
                list.is_empty()
            }
            Value::Object(map) => {
                for (k, x) in map {
                    at_default(x, &format!("{path}.{k}"), out);
                }
                map.is_empty()
            }
        };
        if default {
            out.push(path.to_owned());
        }
    }

    #[test]
    fn five_worlds_lived_alone_and_combined_report_as_the_five_lived_at_once() {
        let report = |worlds: Vec<WorldRun>, rows: Vec<Row>, seconds: f64| Dashboard {
            version: env!("CARGO_PKG_VERSION"),
            content: "c0ffee".to_owned(),
            mode: MODE,
            preset: PRESET,
            size: 1024,
            years: 3,
            groups: GROUPS,
            seconds,
            worlds,
            rows,
        };
        let worlds: Vec<WorldRun> = (1..=WORLDS)
            .map(|seed| {
                let mut w = filled(seed);
                let mut empty = Vec::new();
                at_default(
                    &serde_json::to_value(&w).expect("a value"),
                    "world",
                    &mut empty,
                );
                assert!(empty.is_empty(), "left at their defaults: {empty:?}");
                // One world alone failed a check.
                if seed != 2 {
                    w.failures.clear();
                }
                w
            })
            .collect();
        let at_once = report(worlds.clone(), grade(&worlds, 3), 7.5);
        // Each world's report as `dashboard --only` writes it, in any order.
        let parts: Vec<Part> = worlds
            .iter()
            .rev()
            .map(|w| {
                let alone = report(vec![w.clone()], Vec::new(), 8.5 - w.seed as f64);
                let json = serde_json::to_string_pretty(&alone).expect("written");
                serde_json::from_str(&json).expect("read back")
            })
            .collect();
        let combined = combine(parts.clone()).expect("combined");
        assert_eq!(
            serde_json::to_string_pretty(&combined).expect("written"),
            serde_json::to_string_pretty(&at_once).expect("written"),
            "the same report, seconds included (the longest part's)"
        );
        // Nothing lost that JSON would not show: the worlds as they were, to the last bit.
        for (w, back) in worlds.iter().zip(&combined.worlds) {
            assert_eq!(format!("{w:?}"), format!("{back:?}"));
        }
        // Their identities are their own affair: five fresh ones above, one given to all here.
        let mut alike = parts.clone();
        for p in &mut alike {
            p.worlds[0].identity = "3c".repeat(16);
        }
        assert!(combine(alike).is_ok(), "one identity given to all five");
        // Every world, each once, of one content, size and length.
        let err = combine(parts[1..].to_vec()).expect_err("world 5 missing");
        assert!(err.contains("[1, 2, 3, 4]"), "{err}");
        let mut twice = parts.clone();
        twice.push(parts[0].clone());
        assert!(combine(twice).is_err(), "world 5 twice");
        let mut shorter = parts.clone();
        shorter[2].years = 2;
        assert!(combine(shorter).is_err(), "a world of two years");
        let mut smaller = parts.clone();
        smaller[2].size = 512;
        assert!(combine(smaller).is_err(), "a world of another size");
        let mut changed = parts.clone();
        changed[2].content = "decade".to_owned();
        assert!(combine(changed).is_err(), "a world of other content");
        let mut lonely = parts.clone();
        lonely[1].groups = 1;
        assert!(combine(lonely).is_err(), "a world of one founding group");
        let mut other = parts;
        other[0].version = "0.0.0".to_owned();
        assert!(combine(other).is_err(), "another version");
        assert!(combine(Vec::new()).is_err());
    }

    /// The JSON pointers of every key of every object in `v`.
    fn keys(v: &serde_json::Value, path: &str, out: &mut Vec<(String, String)>) {
        match v {
            serde_json::Value::Array(list) => {
                for (i, x) in list.iter().enumerate() {
                    keys(x, &format!("{path}/{i}"), out);
                }
            }
            serde_json::Value::Object(map) => {
                for (k, x) in map {
                    out.push((path.to_owned(), k.clone()));
                    keys(x, &format!("{path}/{k}"), out);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn a_report_that_lacks_any_field_is_refused_not_graded() {
        let whole = serde_json::to_value(filled(1)).expect("a value");
        assert!(serde_json::from_value::<WorldRun>(whole.clone()).is_ok());
        let mut all = Vec::new();
        keys(&whole, "", &mut all);
        assert!(all.iter().any(|(_, k)| k == "workshops"));
        let read_without: Vec<String> = all
            .iter()
            .filter(|(path, key)| {
                let mut less = whole.clone();
                less.pointer_mut(path)
                    .and_then(serde_json::Value::as_object_mut)
                    .and_then(|map| map.remove(key))
                    .expect("the key was there");
                serde_json::from_value::<WorldRun>(less).is_ok()
            })
            .map(|(path, key)| format!("{path}/{key}"))
            .collect();
        assert!(
            read_without.is_empty(),
            "read although missing (an optional field needs `present`): {read_without:?}"
        );
        // None is still written as null and read back as none.
        let mut none = whole;
        none["workshops"] = serde_json::Value::Null;
        let back: WorldRun = serde_json::from_value(none).expect("read");
        assert!(back.workshops.is_none());
    }

    #[test]
    fn a_report_with_a_number_that_is_not_finite_is_refused_not_graded() {
        // JSON has neither: `serde_json` writes both as null, and a number is not read from it.
        for bad in [f64::NAN, f64::INFINITY] {
            let mut w = filled(1);
            w.margins.harvest_kg = bad;
            let json = serde_json::to_string(&w).expect("written");
            assert!(json.contains("\"harvest_kg\":null"));
            assert!(serde_json::from_str::<WorldRun>(&json).is_err(), "{bad}");
        }
    }
}
