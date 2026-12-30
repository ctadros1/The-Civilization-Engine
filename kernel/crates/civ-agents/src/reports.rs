//! Price reports (M5b slice AP, ADR-0019 §1): what each household believes another settlement's
//! sellers offer, and since when. A household reads its own settlement's offers as they stand; it
//! knows another's only by what a member saw there or was told at a hearth, dated, and buys there
//! only by a report.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use civ_core::PermanentId;

/// How price reports are held and passed on (the people profile's `[reports]`, content API 56).
/// Design priors: the research gives no half-life for a price heard of, only that merchants know
/// dated observations (08-12 §1.6) and that routine news is passed at 0.05–0.25 an opportunity
/// (09-16 §2.2).
#[derive(Clone, Debug, PartialEq)]
pub struct ReportParams {
    /// Days over which how much a household believes a report still holds halves.
    pub half_life_days: f64,
    /// Days after which a report is let go.
    pub max_age_days: i64,
    /// The chance someone tells a companion at the hearth of an offer elsewhere their household
    /// holds a newer report of than the companion's does.
    pub share_told: f64,
}

impl ReportParams {
    /// The core content's values, for tests.
    pub fn core() -> Self {
        ReportParams {
            half_life_days: 30.0,
            max_age_days: 120,
            share_told: 0.15,
        }
    }
}

/// How a household came by a report. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReportHow {
    /// A member saw the offer at the seller's door.
    Seen,
    /// Someone told of it at a hearth: the seller's own people, or another who held the report.
    Told,
}

impl ReportHow {
    /// Its code in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The way with a code.
    pub fn from_code(code: u8) -> Option<ReportHow> {
        match code {
            0 => Some(ReportHow::Seen),
            1 => Some(ReportHow::Told),
            _ => None,
        }
    }
}

/// Why a trip to buy at a seller's door in another settlement bought nothing (ADR-0019 §2): the
/// report it went by no longer held, or the household no longer needed what it went for. Numeric
/// in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Missed {
    /// The seller no longer offered what it was reported to, or less than a whole tool of it.
    SoldOut,
    /// It offered it, on terms that no longer served the buyer.
    Terms,
    /// It offered it, for nothing the buyer held to spare.
    Payment,
    /// The household no longer needed what it was reported to offer.
    NoLonger,
}

impl Missed {
    /// How many reasons there are.
    pub const COUNT: usize = 4;

    /// Every reason, in code order.
    pub const ALL: [Missed; Missed::COUNT] = [
        Missed::SoldOut,
        Missed::Terms,
        Missed::Payment,
        Missed::NoLonger,
    ];

    /// In words: "the seller had sold out".
    pub fn words(self) -> &'static str {
        match self {
            Missed::SoldOut => "the seller had sold out",
            Missed::Terms => "the seller asked more than it was worth to them",
            Missed::Payment => "the seller took nothing they could spare",
            Missed::NoLonger => "they no longer needed what the seller had",
        }
    }
}

/// What a household believes one seller elsewhere offers of one good, as last seen or told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceReport {
    /// The settlement whose market it is.
    pub market: PermanentId,
    /// The selling household, or workshop.
    pub seller: PermanentId,
    pub firm: bool,
    /// The good offered and what it was asked in, by index in the catalog's goods.
    pub good: u16,
    pub payment: u16,
    /// Units of the payment asked for a unit of the good.
    pub price: f32,
    /// What a unit was worth to the seller behind its terms, hours of its own work.
    pub ask_h: f32,
    /// Units of the good offered: none once a member saw the seller had none left.
    pub units: f32,
    /// The day it was seen or told.
    pub day: i64,
    pub how: ReportHow,
    /// Who told of it, if it was told.
    pub from: Option<PermanentId>,
}

impl PriceReport {
    /// What it is held by: one report a market, good and payment.
    pub fn key(&self) -> (PermanentId, u16, u16) {
        (self.market, self.good, self.payment)
    }

    /// How much it is still to be believed on `day`: 1 when fresh, halving every `half_life_days`.
    pub fn weight(&self, day: i64, half_life_days: f64) -> f64 {
        let age = (day - self.day).max(0) as f64;
        0.5f64.powf(age / half_life_days.max(1e-9))
    }
}

/// A trip a household means to make to buy a good elsewhere to sell at home (M5b slice AQ,
/// ADR-0019 §6), planned at its weekly review from a report: making to sell, by fetching.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Errand {
    /// The settlement whose market it is.
    pub market: PermanentId,
    /// The selling household, or workshop.
    pub seller: PermanentId,
    pub firm: bool,
    /// The good to fetch and what it was reported to be asked in, by index in the catalog's goods.
    pub good: u16,
    pub payment: u16,
    /// Units it means to buy: the least of a load, the units reported, those it can pay for and
    /// those it expects to sell at home over a review.
    pub units: f32,
    /// What it expects a unit to fetch at home, hours (what buyers who found none would have
    /// given, or what one fetched lately).
    pub home_h: f32,
    /// The share of that it keeps over what a unit costs it there, the trading spread over the
    /// units, and its usual margin, times how much of a unit it is (up to one): what the trip is
    /// worth, as making to sell is (0–1). The walk is weighed as on any trip (it was paid for
    /// when the errand was planned).
    pub share: f32,
    /// The day it was planned.
    pub day: i64,
    /// Its way by boat, when the household means to take its boat (M8b slice CO).
    pub by_boat: Option<ByBoat>,
    /// Its way by cart, when the household means to take its cart (M8b slice CP).
    pub by_cart: Option<ByCart>,
    /// Its way by a road line's motor cart, when the household means to ride (M11b, third part).
    pub by_ride: Option<ByRide>,
}

/// Errands to sell at home that reviews left out because their people could not be known to walk
/// to the seller's door today, by the route test a household giving up screens its plans by
/// (`Population::route_today`), each better than the errand the review then planned: no walk
/// joins the household's home and the door, or the search for one ran out of its budget first.
/// Counters, never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ErrandsUnwalked {
    pub no_route: u64,
    pub unknown: u64,
}

impl ErrandsUnwalked {
    /// Every errand left out.
    pub fn total(&self) -> u64 {
        self.no_route + self.unknown
    }
}

/// An errand's ride on a road line (M11b, third part): the line, and the minutes there and back as
/// planned (walks, waits and rides).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ByRide {
    pub line: PermanentId,
    pub travel_min: f32,
}

/// An errand's way by cart (M8b slice CP; ADR-0029 §3): the household's cart, which stands at
/// its door; the minutes of travel there and back as planned (the cart pulled empty there and
/// loaded back, and pushed between each door and the ground it goes on), and the minutes its load
/// takes to load at the seller's door and to unload at home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ByCart {
    pub cart: PermanentId,
    pub travel_min: f32,
    pub load_min: f32,
    pub unload_min: f32,
}

/// An errand's way by boat (M8b slice CO; ADR-0029 §3): the household's boat, the bank it is
/// drawn up at and the bank by the seller it is paddled to; the minutes of travel there and back
/// (walks to and from the boat at each end and the water both ways) as planned, and the minutes
/// its load takes to carry from the door to the boat and load, and to unload and carry up home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ByBoat {
    pub boat: PermanentId,
    pub from: u32,
    pub to: u32,
    pub travel_min: f32,
    pub load_min: f32,
    pub unload_min: f32,
}

/// Every household's price reports, each household's by market, good and payment: at most one
/// each, the latest seen or told. A seller may take several goods for one; a buyer goes by the
/// terms in what it holds to pay with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PriceReports {
    /// By household.
    pub held: BTreeMap<PermanentId, Vec<PriceReport>>,
    /// The errand each household means to run, if any (M5b slice AQ).
    pub errands: BTreeMap<PermanentId, Errand>,
    /// The telegram each household has asked by and waits on the answer to, if any (M11c).
    pub telegrams: BTreeMap<PermanentId, Telegram>,
    /// Most reports a household holds, those of the latest days kept, or 0 for no bound: set by
    /// whoever lets word go between places lived by household (slice B12), never saved.
    pub most: usize,
}

/// Most reports of offers elsewhere one passes on in one meeting, those of the latest days, while
/// households hold a bounded number of them ([`PriceReports::most`]). `NUDGE:` a guess: what an
/// evening's talk of prices holds.
pub const REPORTS_TOLD: usize = 16;

/// Where a telegram stands (M11c; ADR-0036 §8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TelegramStage {
    /// Handed in at the near office at a review, not yet in its operator's queue.
    Handed = 0,
    /// In the near office's queue, sent at `due`.
    Asked = 1,
    /// Come to the far office, in its operator's queue, answered at `due`.
    Answering = 2,
    /// Its answer come back to the near office, walked to the household that asked, there at
    /// `due`.
    Walking = 3,
}

impl TelegramStage {
    /// Its save code.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The stage with this save code.
    pub fn from_code(code: u8) -> Option<TelegramStage> {
        [
            TelegramStage::Handed,
            TelegramStage::Asked,
            TelegramStage::Answering,
            TelegramStage::Walking,
        ]
        .into_iter()
        .find(|s| s.code() == code)
    }
}

/// A telegram (M11c; ADR-0036 §8): a household about to run an errand to another settlement's
/// market asks by wire what is offered there before it walks. It is handed in at an office of its
/// own settlement, sent on to an office of the market's, answered there with what the market's
/// sellers offer as they stand, told by its operator, and the answer walked from the near office
/// to the household that asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Telegram {
    /// The office households it is handed in at and sent to.
    pub near: PermanentId,
    pub far: PermanentId,
    /// The settlement whose market it asks after.
    pub market: PermanentId,
    /// The minute it was handed in, and the minute its next step is due (-1 not yet queued).
    pub handed: i64,
    pub due: i64,
    pub stage: TelegramStage,
    /// The answer, once given: what the market's sellers offered then, told by the far operator.
    pub answer: Vec<PriceReport>,
    /// And the word the far operator had heard of the market's settlement that was still news
    /// then (ADR-0036 §8: what carriers carry), by claim, and who told it.
    pub claims: Vec<u32>,
    pub teller: Option<PermanentId>,
}

impl PriceReports {
    /// The reports `household` holds, by market, good and payment.
    pub fn of(&self, household: PermanentId) -> &[PriceReport] {
        self.held.get(&household).map_or(&[], Vec::as_slice)
    }

    /// `household` comes by `report`: it replaces the one held of its market, good and payment if
    /// it is newer, or as new and seen where the held one was told, or as new, come by alike and
    /// cheaper. Whether it was kept.
    pub fn note(&mut self, household: PermanentId, report: PriceReport) -> bool {
        let list = self.held.entry(household).or_default();
        match list.binary_search_by_key(&report.key(), PriceReport::key) {
            Ok(i) => {
                let held = &list[i];
                let first_hand = (report.how, report.price) < (held.how, held.price);
                if report.day > held.day || (report.day == held.day && first_hand) {
                    list[i] = report;
                    true
                } else {
                    false
                }
            }
            Err(i) => {
                list.insert(i, report);
                // One over the bound: the oldest goes, and of as old the last by market and good.
                // More than one only just after a bound is set.
                let mut kept = true;
                while self.most > 0 && list.len() > self.most {
                    let Some(oldest) = (0..list.len()).min_by_key(|&k| (list[k].day, Reverse(k)))
                    else {
                        break;
                    };
                    kept &= list.remove(oldest).key() != report.key();
                }
                kept
            }
        }
    }

    /// What `household` tells of in one meeting: all it holds, or under a bound
    /// ([`Self::most`]) the [`REPORTS_TOLD`] of the latest days. By market, good and payment.
    pub fn told(&self, household: PermanentId) -> impl Iterator<Item = &PriceReport> {
        let list = self.of(household);
        let latest = (self.most > 0 && list.len() > REPORTS_TOLD).then(|| {
            let mut by_day: Vec<usize> = (0..list.len()).collect();
            by_day.sort_unstable_by_key(|&k| (Reverse(list[k].day), k));
            by_day.truncate(REPORTS_TOLD);
            by_day.sort_unstable();
            by_day
        });
        list.iter()
            .enumerate()
            .filter(move |(k, _)| latest.as_ref().is_none_or(|l| l.binary_search(k).is_ok()))
            .map(|(_, r)| r)
    }

    /// `household` saw on `day` that `seller` of `market` no longer offers `good` for `payment`:
    /// the report that said it did now says none is left, as seen then, so that word of it told
    /// later from before is not believed.
    pub fn sold_out(
        &mut self,
        household: PermanentId,
        market: PermanentId,
        seller: PermanentId,
        (good, payment): (u16, u16),
        day: i64,
    ) {
        if let Some(r) = self.held.get_mut(&household).and_then(|list| {
            list.iter_mut()
                .find(|r| r.key() == (market, good, payment) && r.seller == seller)
        }) {
            r.units = 0.0;
            r.day = r.day.max(day);
            r.how = ReportHow::Seen;
            r.from = None;
        }
    }

    /// People of `from` came to live in `to`, in settlement `home`: `to` holds what they held of
    /// other markets than its own, the newer of the two where both held one.
    pub fn bring(&mut self, from: PermanentId, to: PermanentId, home: Option<PermanentId>) {
        let brought: Vec<PriceReport> = self
            .of(from)
            .iter()
            .filter(|r| Some(r.market) != home)
            .copied()
            .collect();
        for r in brought {
            self.note(to, r);
        }
    }

    /// `household` is no more.
    pub fn forget(&mut self, household: PermanentId) {
        self.held.remove(&household);
        self.errands.remove(&household);
        self.telegrams.remove(&household);
    }

    /// Reports older than `max_age_days` on `day` are let go, and so are those of markets that
    /// are now a household's own (`home`; none for a household that is no more, whose reports
    /// all go). Errands go with the household, or once their market is its own.
    pub fn prune(
        &mut self,
        day: i64,
        max_age_days: i64,
        home: impl Fn(PermanentId) -> Option<Option<PermanentId>>,
    ) {
        self.held.retain(|&h, list| {
            let Some(home) = home(h) else {
                return false;
            };
            list.retain(|r| day - r.day <= max_age_days && Some(r.market) != home);
            !list.is_empty()
        });
        self.errands
            .retain(|&h, e| home(h).is_some_and(|home| home != Some(e.market)));
        self.telegrams.retain(|&h, _| home(h).is_some());
    }

    /// What is wrong with these records, given the settlement a household lives in (none for a
    /// missing household).
    pub fn problems(
        &self,
        household: impl Fn(PermanentId) -> Option<Option<PermanentId>>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        for (&h, list) in &self.held {
            if household(h).is_none() {
                out.push(format!("household {h} holds price reports but is no more"));
            }
            if list.is_empty() {
                out.push(format!(
                    "household {h} holds an empty list of price reports"
                ));
            }
            if list.windows(2).any(|w| w[0].key() >= w[1].key()) {
                out.push(format!("household {h}'s price reports are out of order"));
            }
            if list
                .iter()
                .any(|r| !(r.price.is_finite() && r.price > 0.0 && r.units >= 0.0))
            {
                out.push(format!("household {h} holds a price report without terms"));
            }
        }
        for (&h, e) in &self.errands {
            if household(h).is_none() {
                out.push(format!(
                    "household {h} means to run an errand but is no more"
                ));
            }
            if !(e.units > 0.0 && e.home_h.is_finite() && e.home_h > 0.0)
                || !(e.share > 0.0 && e.share <= 1.0)
            {
                out.push(format!("household {h} means to run an errand for nothing"));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("non-zero")
    }

    fn report(market: u64, good: u16, day: i64, price: f32) -> PriceReport {
        PriceReport {
            market: id(market),
            seller: id(9),
            firm: false,
            good,
            payment: 0,
            price,
            ask_h: 1.0,
            units: 5.0,
            day,
            how: ReportHow::Seen,
            from: None,
        }
    }

    /// Under a bound a household never holds more than it, keeps those of the latest days, and
    /// tells of the latest of them; without one it holds and tells of all.
    #[test]
    fn a_bound_on_reports_holds_and_keeps_the_latest() {
        let (mut bound, mut free) = (PriceReports::default(), PriceReports::default());
        bound.most = 20;
        for day in 0..60i64 {
            // Of three markets, each day another good.
            let r = report(3 + day as u64 % 3, day as u16, day, 1.0);
            assert!(bound.note(id(1), r), "newer than any held");
            free.note(id(1), r);
            assert!(bound.of(id(1)).len() <= 20);
        }
        assert!(
            !bound.note(id(1), report(3, 99, 5, 1.0)),
            "older than any held"
        );
        assert!(
            bound.of(id(1)).iter().all(|r| r.day >= 40),
            "the latest twenty days'"
        );
        assert!(bound.of(id(1)).windows(2).all(|w| w[0].key() < w[1].key()));
        let told: Vec<i64> = bound.told(id(1)).map(|r| r.day).collect();
        assert_eq!(told.len(), REPORTS_TOLD);
        assert!(told.iter().all(|&day| day >= 60 - REPORTS_TOLD as i64));
        assert_eq!(free.of(id(1)).len(), 60);
        assert_eq!(free.told(id(1)).count(), 60);
        // A bound set on more than it allows brings them down at the next heard of.
        free.most = 10;
        assert!(free.note(id(1), report(3, 100, 60, 1.0)));
        assert_eq!(free.of(id(1)).len(), 10);
    }

    #[test]
    fn a_newer_report_replaces_an_older_one_and_an_older_one_is_not_kept() {
        let mut r = PriceReports::default();
        assert!(r.note(id(1), report(5, 3, 10, 2.0)));
        assert!(!r.note(id(1), report(5, 3, 9, 1.0)), "older");
        assert!(r.note(id(1), report(5, 3, 10, 1.5)), "as new and cheaper");
        assert!(!r.note(id(1), report(5, 3, 10, 1.8)), "as new and dearer");
        let told = PriceReport {
            how: ReportHow::Told,
            ..report(5, 3, 10, 1.0)
        };
        assert!(!r.note(id(1), told), "told, as new as one seen");
        assert!(r.note(id(3), told));
        assert!(
            r.note(id(3), report(5, 3, 10, 9.0)),
            "seen, as new as one told"
        );
        assert!(r.note(id(3), report(5, 3, 10, 1.5)));
        r.forget(id(3));
        assert!(r.note(id(1), report(5, 1, 4, 1.0)));
        assert!(r.note(id(1), report(4, 7, 4, 1.0)));
        // The same good for another payment is another report.
        assert!(r.note(
            id(1),
            PriceReport {
                payment: 2,
                ..report(5, 3, 1, 9.0)
            }
        ));
        let held: Vec<_> = r
            .of(id(1))
            .iter()
            .map(|x| (x.market.get(), x.good, x.payment))
            .collect();
        assert_eq!(held, vec![(4, 7, 0), (5, 1, 0), (5, 3, 0), (5, 3, 2)]);
        assert!((r.of(id(1))[2].price - 1.5).abs() < 1e-6);
        assert!(r.problems(|_| Some(Some(id(4)))).is_empty());
    }

    #[test]
    fn reports_fade_by_age_and_go_when_old_or_home() {
        let mut r = PriceReports::default();
        r.note(id(1), report(5, 3, 0, 2.0));
        r.note(id(1), report(6, 3, 90, 2.0));
        let w = r.of(id(1))[0].weight(30, 30.0);
        assert!((w - 0.5).abs() < 1e-12);
        r.prune(100, 60, |_| Some(Some(id(6))));
        assert!(r.of(id(1)).is_empty(), "one too old, the other now home");
        r.note(id(2), report(5, 3, 0, 2.0));
        r.prune(10, 60, |_| None);
        assert!(
            r.held.is_empty(),
            "a household that is no more holds nothing"
        );
    }

    #[test]
    fn people_who_move_bring_what_they_knew_of_other_markets() {
        let mut r = PriceReports::default();
        r.note(id(1), report(5, 3, 10, 2.0));
        r.note(id(1), report(6, 3, 10, 2.0));
        r.bring(id(1), id(2), Some(id(6)));
        let held: Vec<_> = r.of(id(2)).iter().map(|x| x.market.get()).collect();
        assert_eq!(held, vec![5]);
        r.sold_out(id(2), id(5), id(9), (3, 1), 20);
        assert_eq!(r.of(id(2))[0].units, 5.0, "for another payment");
        r.sold_out(id(2), id(5), id(9), (3, 0), 20);
        let gone = r.of(id(2))[0];
        assert_eq!((gone.units, gone.day, gone.how), (0.0, 20, ReportHow::Seen));
        assert!(
            !r.note(id(2), report(5, 3, 15, 1.0)),
            "told later of before"
        );
        assert!(r.note(id(2), report(5, 3, 21, 1.0)), "of after");
    }
}
