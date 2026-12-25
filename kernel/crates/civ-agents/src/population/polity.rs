//! The polity at work (ADR-0013): each settlement's polity founded under the custom every world
//! shares, the weekly review in which those who may propose weigh their moves, the gathering at
//! the hearth that decides, the levy at threshing and relief from the store, and word of a law
//! going round. Every choice here is a person's, scored by what they forecast for their household
//! and those who regard them; no issue weighs toward any policy.

use super::*;
use crate::decide::GatheringFacts;
use crate::polity::{
    Belief, Body, CustomVersion, Gathering, IssueKind, Law, LawStatus, Membership, MoveOption,
    Outcome, Outlook, PolicyKind, Polity, RuleDeliberator, Stance, StanceRecord,
};
use crate::word::Blamed;

/// A decision someone saw made at a gathering (M4c slice AF): each stance taken, by person and
/// household, with what the household stood to gain in points, and whether it passed.
pub(super) struct Seen {
    pub(super) stances: Vec<(PermanentId, PermanentId, Stance, f64)>,
    pub(super) passed: bool,
    /// Whether it was decided at a sitting of the custom's body (every law, and each case it
    /// heard), not by a forum: the evenings a change of body would spare or ask (ADR-0024 §6).
    pub(super) gathered: bool,
    /// The evening it was decided on: the one before the midnight that decided it. One evening at
    /// the hearth serves every decision made at it (ADR-0025 §1, as a forum's are counted).
    pub(super) night: i64,
}

/// What a change of the custom's body would do to people's evenings at its sittings (ADR-0024
/// §6: a household weighs the evenings a council would save it, a gathering's hours priced as
/// attending is), reckoned against the custom in force: at each decision seen at a sitting, the
/// evenings its people gave there (those who came) less those the proposed body would ask of
/// them (research 02-constitutional-primitives §3.1: participation consumes time; 05-lawmaking
/// §5.2: a council member "must find time to attend"). A council asks each of those its sponsor
/// expects would sit for every sitting (by lot, the seats' share of its pool, for each of the
/// pool), whether or not they came; a body of all its members asks it of those who came and
/// it admits. Only where a council is in force or proposed: a gathering put in place of another
/// asks nothing new of anyone (as before).
pub(super) struct Evenings<'a> {
    /// Those each kind of body admits now, by membership code, in id order.
    pub(super) admitted_by: &'a [Vec<PermanentId>],
    /// The custom in force.
    pub(super) current: Body,
    /// The adults the bodies are drawn from, with their households, in id order.
    pub(super) adults: &'a [(PermanentId, PermanentId)],
    /// What an evening at a sitting is worth, in the forecast's units (`w_evening` over
    /// `w_gain`).
    pub(super) evening: f64,
}

impl Evenings<'_> {
    /// The evenings households `of` would be spared at decisions `seen` (fewer than none: asked)
    /// were body `b`, sat by `sitters` if it is a council, deciding in place of the custom in
    /// force, in the forecast's units: evening by evening, not decision by decision, since one
    /// evening at the hearth serves every decision made at it (ADR-0025 §1; as a forum's are
    /// counted, plan §9 of 2026-11-18). On each evening a decision of the custom's body was made,
    /// each of the households' people who came is spared it once, and each the proposed body
    /// would ask is asked it once.
    pub(super) fn spared_nights(
        &self,
        seen: &[&Seen],
        b: &Body,
        sitters: Option<&[PermanentId]>,
        of: &dyn Fn(PermanentId) -> bool,
    ) -> f64 {
        if b.seats.is_none() && self.current.seats.is_none() {
            return 0.0;
        }
        let mut nights: Vec<i64> = seen
            .iter()
            .filter(|s| s.gathered)
            .map(|s| s.night)
            .collect();
        nights.sort_unstable();
        nights.dedup();
        let mut total = 0.0;
        for night in nights {
            let tonight = || seen.iter().filter(|s| s.gathered && s.night == night);
            let mut came: Vec<PermanentId> = tonight()
                .flat_map(|s| s.stances.iter().filter(|r| of(r.1)).map(|r| r.0))
                .collect();
            came.sort_unstable();
            came.dedup();
            let gave = came.len() as f64;
            let asked = match (b.seats, sitters) {
                (Some(seats), Some(sit)) => {
                    let share = evenings_share(&seats, sit.len());
                    let theirs = sit
                        .iter()
                        .filter(|&&p| {
                            self.adults
                                .binary_search_by_key(&p, |a| a.0)
                                .is_ok_and(|i| of(self.adults[i].1))
                        })
                        .count();
                    theirs as f64 * share
                }
                _ => {
                    let admitted = &self.admitted_by[usize::from(b.members.code())];
                    came.iter()
                        .filter(|p| admitted.binary_search(p).is_ok())
                        .count() as f64
                }
            };
            total += (gave - asked) * self.evening;
        }
        total
    }

    /// [`Evenings::spared_nights`] of every household at once, by household id; one not among
    /// them is spared nothing and asked nothing. With `own_evenings` each is reckoned only by the
    /// decisions its own people were at, as if `seen` held no others.
    ///
    /// Counted for one household at a time, each reads everyone who came, and a town's thousands
    /// of members were each reckoned so for every body a sponsor weighed.
    fn spared_each(
        &self,
        seen: &[&Seen],
        b: &Body,
        sitters: Option<&[PermanentId]>,
        own_evenings: bool,
    ) -> Vec<(PermanentId, f64)> {
        if b.seats.is_none() && self.current.seats.is_none() {
            return Vec::new();
        }
        let mut nights: Vec<i64> = seen
            .iter()
            .filter(|s| s.gathered)
            .map(|s| s.night)
            .collect();
        nights.sort_unstable();
        nights.dedup();
        // How many of each household a council would ask, every evening alike, and the share of
        // the evenings it would ask of each.
        let asked: Option<(BTreeMap<PermanentId, usize>, f64)> = match (b.seats, sitters) {
            (Some(seats), Some(sit)) => {
                let mut theirs: BTreeMap<PermanentId, usize> = BTreeMap::new();
                for p in sit {
                    if let Ok(i) = self.adults.binary_search_by_key(p, |a| a.0) {
                        *theirs.entry(self.adults[i].1).or_default() += 1;
                    }
                }
                Some((theirs, evenings_share(&seats, sit.len())))
            }
            _ => None,
        };
        let admitted = asked
            .is_none()
            .then(|| &self.admitted_by[usize::from(b.members.code())]);
        let mut out: BTreeMap<PermanentId, f64> = BTreeMap::new();
        for night in nights {
            let mut came: Vec<(PermanentId, PermanentId)> = seen
                .iter()
                .filter(|s| s.gathered && s.night == night)
                .flat_map(|s| s.stances.iter().map(|r| (r.1, r.0)))
                .collect();
            came.sort_unstable();
            came.dedup();
            // By household: how many of its people came, and how many of those `b` admits.
            let mut homes: BTreeMap<PermanentId, (usize, usize)> = BTreeMap::new();
            for (h, p) in came {
                let home = homes.entry(h).or_default();
                home.0 += 1;
                home.1 += usize::from(admitted.is_some_and(|a| a.binary_search(&p).is_ok()));
            }
            if let Some((theirs, _)) = &asked
                && !own_evenings
            {
                for &h in theirs.keys() {
                    homes.entry(h).or_default();
                }
            }
            for (h, (gave, admits)) in homes {
                let asks = match &asked {
                    Some((theirs, share)) => theirs.get(&h).copied().unwrap_or(0) as f64 * *share,
                    None => admits as f64,
                };
                *out.entry(h).or_insert(0.0) += (gave as f64 - asks) * self.evening;
            }
        }
        out.into_iter().collect()
    }
}

/// The share of its evenings a council of `seats` asks of each of the `sit` its sponsor expects
/// would sit: by lot, the seats' share of its pool; else all of them.
fn evenings_share(seats: &crate::seats::Seats, sit: usize) -> f64 {
    if seats.method == crate::seats::SeatMethod::Lot {
        (f64::from(seats.n) / sit.max(1) as f64).min(1.0)
    } else {
        1.0
    }
}

/// One decision seen ([`Seen`]), to be looked up by who was at it.
struct SeenBy {
    /// Each stance taken, by person.
    stances: Vec<(PermanentId, Stance)>,
    /// What each household there had at stake, by household: the first of its people's.
    stakes: Vec<(PermanentId, f64)>,
}

impl SeenBy {
    fn of(s: &Seen) -> SeenBy {
        let mut stances: Vec<(PermanentId, Stance)> =
            s.stances.iter().map(|r| (r.0, r.2)).collect();
        stances.sort_by_key(|r| r.0);
        // A stable sort, so the one kept is the first in the order the stances were taken down.
        let mut stakes: Vec<(PermanentId, f64)> = s.stances.iter().map(|r| (r.1, r.3)).collect();
        stakes.sort_by_key(|r| r.0);
        stakes.dedup_by_key(|r| r.0);
        SeenBy { stances, stakes }
    }

    /// The stances `person` took at it: none if they were not there.
    fn stances_of(&self, person: PermanentId) -> &[(PermanentId, Stance)] {
        let from = self.stances.partition_point(|r| r.0 < person);
        let to = self.stances.partition_point(|r| r.0 <= person);
        &self.stances[from..to]
    }

    /// What household `h` had at stake in it, if any of its people were there.
    fn stake(&self, h: PermanentId) -> Option<f64> {
        let i = self.stakes.binary_search_by_key(&h, |r| r.0).ok()?;
        Some(self.stakes[i].1)
    }
}

/// What another body would have made of the decisions seen, worked out once for the body and then
/// read for each household. Every household's reading once judged every decision afresh: one
/// sponsor weighing one body cost a town's members times all who had come to its gathering, and
/// the review after a town-wide gathering held the clock for seconds.
struct Rejudged {
    /// By decision: 1 where it would have passed and did not, -1 the other way about, 0 where it
    /// would have gone as it went, or was not asked of.
    turned: Vec<f64>,
    /// The evenings each household would be spared ([`Evenings::spared_each`]).
    spared: Vec<(PermanentId, f64)>,
}

impl Rejudged {
    /// What the body would bring household `h` by decisions `which` of `seen`, in the forecast's
    /// units.
    fn gain(
        &self,
        h: PermanentId,
        which: impl Iterator<Item = usize>,
        seen: &[SeenBy],
        w_gain: f64,
    ) -> f64 {
        let saved = self
            .spared
            .binary_search_by_key(&h, |x| x.0)
            .map_or(0.0, |i| self.spared[i].1);
        saved
            + which
                .map(|i| {
                    let sign = self.turned[i];
                    if sign == 0.0 {
                        return 0.0;
                    }
                    let stake = seen[i].stake(h).unwrap_or(0.0);
                    sign * stake / w_gain.max(1e-9)
                })
                .sum::<f64>()
    }
}

/// What a settlement's households expect (ADR-0013 §5), for forecasting what a move would bring
/// each: built once per review or month.
pub(super) struct Forecasts {
    /// Each household's outlook, by household id.
    pub(super) outlooks: Vec<(PermanentId, Outlook)>,
    /// What the settlement's people believe of their years.
    belief: Belief,
    /// What a roof over the store would keep each household a year, kcal.
    kept: f64,
    /// What each household knows of takings in the last year, by household id.
    takings: Vec<(PermanentId, crate::crime::TakingsKnown)>,
    /// Grown members of each household, whom a curfew keeps at home.
    grown: BTreeMap<PermanentId, u32>,
    /// Those who keep the watch now, with their laws (M4c slice AI: a watch of several).
    watchers: Vec<(PermanentId, PermanentId)>,
    /// What each household believes a claim on the places outsiders were seen at would keep it
    /// a year, kcal (M5c slice AT), by household id.
    claim: Vec<(PermanentId, f64)>,
    /// Where the settlement's people could build a crossing together, in cell order (M5c slice
    /// AW, step three).
    pub(super) sites: Vec<super::crossings::PublicSite>,
    /// What an hour of each household's work brings it in food, kcal, by household id: its
    /// cheapest food at its own cost in hours (M3a). The walking a crossing saves and the work
    /// it asks are worth that (research 11-07 §2.3: communal labour is priced at the production
    /// it forgoes). Kept only while there is a site.
    hour_kcal: Vec<(PermanentId, f64)>,
    /// What closing each source of water someone of the settlement suspects would bring each
    /// household (M6a slice BA, step four), by the source's cell, then by household id: the food
    /// its sickness believed avoided is worth, and the food its longer walks would cost, kcal.
    closures: Vec<(u32, Vec<ClosureForecast>)>,
    /// Where the settlement's people could dig a well together, if anywhere (M6a slice BA, step
    /// four).
    pub(super) well: Option<super::wells::PublicWell>,
    /// Where the settlement's people could build a flood bank together, if anywhere (M6b slice
    /// BG).
    pub(super) bank: Option<super::levees::PublicBank>,
    /// A bank the polity built that wants mending and that no law keeps, if any (M6b slice BG).
    pub(super) worn: Option<super::levees::WornBank>,
    /// Where the settlement's people could clear a passing place together, if anywhere (M8b
    /// slice CQ, third part).
    pub(super) way: Option<super::way_works::PublicWay>,
    /// Where the settlement's people could lay a line of track together from a pit many of them
    /// dig, if anywhere (M10b slice DX, third part): its pit cell, work, a wagon's life and what
    /// it would spare each household a year.
    pub(super) line: Option<super::way_works::PublicWay>,
    /// Where the settlement's people could string a line of current together from a station, if
    /// anywhere (M11a, eighth part): the home cell it runs to, its stringing, a line's life and
    /// what light by wire would spare each household along it a year, with the station it leaves.
    pub(super) current: Option<(PermanentId, super::way_works::PublicWay)>,
    /// Where the settlement's people could lay a sewer together, if anywhere (ADR-0041 §3): its
    /// head cell, its laying, its life and what it would spare each household beside it a year.
    pub(super) sewer: Option<super::way_works::PublicWay>,
    /// What raising each building its templates name would bring, where its loss is measured
    /// (M8d slice DC).
    pub(super) raises: Vec<super::raising::PublicRaise>,
    /// The plans a sponsor could put forward, if it weighs one (M8c slice CT, second part).
    pub(super) plans: Vec<super::plans::PublicPlan>,
    /// The palisade the settlement's people could raise round their hearth together, if any
    /// (M6c slice BK).
    pub(super) enclosure: Option<super::enclosures::PublicEnclosure>,
    /// What each rule for building would bring each household (M6b slice BH), by template index
    /// and then household id: the food a year the fire loss it believes averted could bring, and
    /// the food a year what its next building would cost more could, kcal.
    rules: super::rules::RuleForecasts,
    /// A load of food someone hopes to carry home from a band, kcal (M6c slice BJ): a load
    /// of the densest food at `bands.food_prior` of it.
    band_load: f64,
    /// Each household's share of the store of the polity a band of its law holds, kcal, as its
    /// people know it there (M6c slice BM): what taking it in would bring each once.
    annex_share: f64,
    /// The cases the gathering or a forum heard within memory (M7b slices BR, BS): what one
    /// weighing a forum judges it by.
    forum_cases: Vec<ForumCase>,
    /// Those a forum would draw its sitters from (ADR-0025 §1).
    sit_pools: SitPools,
    /// The days the cases within memory span (`remember_days`), and each forum law in force
    /// held for a term with the days left in it, by law id (ADR-0025 §1, M7a slice BN): what a
    /// forum's forecast reckons its service by.
    forum_terms: (f64, Vec<(PermanentId, f64)>),
    /// What a duty or an embargo would bring each household (M7c slice BV).
    trade: TradeForecast,
    /// What each household is owed on loans refused or left unpaid and not yet heard, and what
    /// it owes on such loans, kcal (M7d slice CB), by household id.
    debts: Vec<(PermanentId, f64, f64)>,
    /// The same for notes refused at their keepers' doors and booked as debts (M10d slice EI).
    bearers: Vec<(PermanentId, f64, f64)>,
    /// The food the common store holds, kcal, and the households it serves (M7d slice CC):
    /// what lending from it could lend each.
    store_food: (f64, usize),
    /// Kilograms of metal paid by weight each household paid or was paid a year (M7d slice
    /// CE2b), by household id: the weighing a mint would save it.
    weighed: Vec<(PermanentId, f64)>,
    /// For each mint template, by index: the hours of weighing a kilogram paid in its coin saves,
    /// the hours striking a kilogram takes its keeper, and the pieces a household gets back for a
    /// kilogram it brings (M7d slice CE4b).
    mints: Vec<(u16, f64, f64, f64)>,
    /// What a piece is worth to each household that counts pieces rather than assaying them,
    /// hours, by household id (M7d slice CE4b): what it bought; 0 for one that assays.
    count_piece_h: Vec<(PermanentId, f64)>,
    /// The settlement's adults and their households, by person id: whose household a keeper
    /// named would work for the office.
    adults: Vec<(PermanentId, PermanentId)>,
    /// What each household would be paid a year under a law of pay for common work, kcal, by
    /// template index and then household id (M7d slice CE3a): its share of the money the store
    /// holds, at what a unit is worth to it in hours, at what its hours bring in food.
    pay: Vec<(u16, Vec<(PermanentId, f64)>)>,
    /// What each household would be paid in the store's notes under a law of notes issued, kcal,
    /// by template index and then household id (M10d slice EJ): its share of the template's
    /// ceiling, at what a piece would pay it, at what its hours bring in food.
    store_notes: Vec<(u16, Vec<(PermanentId, f64)>)>,
    /// What suspending its store's redemption would bring each household and cost it, kcal, by
    /// household id (M10d slice EJ, third part).
    suspend: Vec<(PermanentId, f64, f64)>,
    /// What legal tender would bring each household as a debtor and cost it as a creditor,
    /// kcal, by household id (M10d slice EJ, third part).
    tender: Vec<(PermanentId, f64, f64)>,
    /// The false notes each household found and passed within the memory of takings, by
    /// household id (M10d slice EK, third part).
    counterfeits: Vec<(PermanentId, u32, u32)>,
    /// What a school would spare each household that could not send a child to learn within the
    /// year, kcal, by household id (M10c slice EB, third part).
    schooling: Vec<(PermanentId, f64)>,
    /// What each licence template would bring each household that lost someone to a paid
    /// carer who knew no treatment within the year, kcal, by template index and then household
    /// id (M10c slice EC, third part).
    licences: Vec<(u16, Vec<(PermanentId, f64)>)>,
    /// What keeping the sick apart would bring each household that lost someone to a sickness
    /// passing at home or in company within the year, or had someone ill, and cost it, kcal a
    /// year, by household id (M10c slice EE, first part).
    keep_apart: Vec<(PermanentId, f64, f64)>,
    /// What a register of the sick would spare each household that lost someone to disease
    /// within the year, kcal a year, by household id (M10c slice EE, second part).
    registers: Vec<(PermanentId, f64)>,
    /// What clearing middens from the water would bring each household and cost it, kcal a
    /// year, by household id (M10c slice EE, third part).
    middens: Vec<(PermanentId, f64, f64)>,
    /// What carrying refuse to a tip would bring each household and cost it, kcal a year, by
    /// household id (M11f, second part; ADR-0038 §3).
    tips: Vec<(PermanentId, f64, f64)>,
    /// What a refuse round run by law would bring each household and cost it, kcal a year, by
    /// household id (M11f, third part; ADR-0038 §4).
    rounds: Vec<(PermanentId, f64, f64)>,
    /// What covering the polity's open tip would bring each household and cost it, kcal a year,
    /// by household id (ADR-0038 §6's covering).
    covers: Vec<(PermanentId, f64, f64)>,
    /// What keeping the stubble for those who cannot earn the harvest wage would bring each
    /// household and cost it, kcal a year, by household id (§8 17, fourth, slice 2).
    stubble: Vec<(PermanentId, f64, f64)>,
    /// Findings a year a household whose able glean on against a law keeping the stubble
    /// expects to owe its fine for: the polity's own record, or the prior where it has none
    /// (§8 36, thirteenth; `Population::stubble_findings_a_year`).
    stubble_findings: f64,
}

/// What a household weighs a trade law by (M7c slice BV, ADR-0026 §1): its settlement's
/// purchases at other settlements' doors within a year (the other markets' records), what a unit
/// of each good bought is worth to each household, kcal, and which households offer goods of each
/// purpose at home.
#[derive(Default)]
pub(super) struct TradeForecast {
    pub(super) away: Vec<super::duties::BoughtAway>,
    /// (household, good, kcal a unit), in household then good order.
    pub(super) unit: Vec<(PermanentId, usize, f64)>,
    /// (household, purpose) for each purpose a household offers goods of at home.
    pub(super) sellers: Vec<(PermanentId, GoodUse)>,
    /// Each good's purpose, by index in the catalog's goods.
    purpose: Vec<GoodUse>,
    pub(super) households: usize,
    /// The polity's duties in force (M7c slice BW): each one's purpose, rate, and whether it
    /// spares those who offer such goods at home.
    duties: Vec<(GoodUse, f64, bool)>,
    /// The organizations by stake with members among the polity's households (M7c slice BW):
    /// each one's id, purpose, those households in order, and whether a law in force of the
    /// polity recognizes it.
    pub(super) orgs: Vec<StakeOrg>,
    /// Sales at the settlement's own doors within a year (M7c slice BX): (the selling household,
    /// a workshop's owner for a workshop's, the buying household, good, units).
    home: Vec<(PermanentId, PermanentId, usize, f64)>,
}

/// What an hour's work brings in food at `costs`, hours of it a unit of each of `goods`, kcal
/// ([`Population::hour_kcal`]).
fn hour_kcal_at(goods: &[crate::params::GoodDef], costs: &[Option<f64>]) -> f64 {
    costs
        .iter()
        .zip(goods)
        .filter_map(|(c, g)| {
            let hours = (*c)?;
            (g.kcal_per_kg > 0.0 && hours > 0.0).then(|| g.kcal_per_kg / hours)
        })
        .fold(0.0, f64::max)
}

/// An organization by stake as a [`TradeForecast`] holds it.
pub(super) type StakeOrg = (PermanentId, GoodUse, Vec<PermanentId>, bool);

impl TradeForecast {
    /// One of the purchases `away`, of the catalog's `goods`, with nothing else in it yet.
    pub(super) fn of_goods(
        goods: &[crate::params::GoodDef],
        away: Vec<super::duties::BoughtAway>,
    ) -> TradeForecast {
        TradeForecast {
            away,
            purpose: goods.iter().map(|g| g.purpose).collect(),
            ..TradeForecast::default()
        }
    }

    fn unit(&self, h: PermanentId, good: usize) -> f64 {
        self.unit
            .binary_search_by_key(&(h, good), |u| (u.0, u.1))
            .map_or(0.0, |i| self.unit[i].2)
    }

    fn sells(&self, h: PermanentId, purpose: GoodUse) -> bool {
        self.sellers.contains(&(h, purpose))
    }

    fn sellers_of(&self, purpose: GoodUse) -> usize {
        self.sellers.iter().filter(|s| s.1 == purpose).count()
    }

    /// Whether household `h` owes no duty on goods of `purpose`: one that spares sellers and it
    /// offers them at home, or an organization of that purpose its people belong to is recognized
    /// (M7c slice BW).
    fn spared(&self, h: PermanentId, purpose: GoodUse, exempt: bool) -> bool {
        (exempt && self.sells(h, purpose))
            || self
                .orgs
                .iter()
                .any(|o| o.3 && o.1 == purpose && o.2.binary_search(&h).is_ok())
    }

    /// What a duty of `rate` on goods of `purpose` would bring household `h` a year, kcal: what
    /// its own purchases would owe (none when it is spared as one that offers such goods at
    /// home), and, as one that offers them, its share of the buyers it expects back (others'
    /// purchases at the rate, a design prior: the dearer by the duty, the more come home) at
    /// its margin, and its share of what the store would take.
    pub(super) fn duty(
        &self,
        h: PermanentId,
        rate: f64,
        purpose: GoodUse,
        exempt: bool,
        margin: f64,
    ) -> (f64, f64) {
        let of = |b: &&super::duties::BoughtAway| self.purpose.get(b.good) == Some(&purpose);
        let sells = self.sells(h, purpose);
        let owes: f64 = if self.spared(h, purpose, exempt) {
            0.0
        } else {
            self.away
                .iter()
                .filter(of)
                .filter(|b| b.household == h)
                .map(|b| b.units * rate * self.unit(h, b.good))
                .sum()
        };
        let back: f64 = if sells {
            self.away
                .iter()
                .filter(of)
                .filter(|b| b.household != h)
                .map(|b| b.units * rate * self.unit(h, b.good) * margin)
                .sum::<f64>()
                / self.sellers_of(purpose).max(1) as f64
        } else {
            0.0
        };
        let taken: f64 = self
            .away
            .iter()
            .filter(of)
            .filter(|b| !self.spared(b.household, purpose, exempt))
            .map(|b| b.units * rate * self.unit(h, b.good))
            .sum::<f64>()
            / self.households.max(1) as f64;
        (back + taken, owes)
    }

    /// What an embargo on `market`'s doors would bring household `h` a year, kcal: the saving its
    /// own purchases there made (at the market's margin, a design prior: what a buyer saves going
    /// elsewhere is what a seller at home would take over its cost), and, as one that offers goods
    /// of a purpose bought there, its share of the buyers who would come home.
    fn embargo(&self, h: PermanentId, market: PermanentId, margin: f64) -> (f64, f64) {
        let there = || self.away.iter().filter(move |b| b.market == market);
        let lost: f64 = there()
            .filter(|b| b.household == h)
            .map(|b| b.units * self.unit(h, b.good) * margin)
            .sum();
        let back: f64 = there()
            .filter(|b| b.household != h)
            .filter_map(|b| {
                let p = *self.purpose.get(b.good)?;
                self.sells(h, p).then(|| {
                    b.units * self.unit(h, b.good) * margin / self.sellers_of(p).max(1) as f64
                })
            })
            .sum();
        (back, lost)
    }

    /// What a privilege `def` for organization `org` would bring household `h` a year, kcal
    /// (M7c slice BX), and what it would cost it, at the market's margin (a design prior, as for
    /// an embargo). A licence: an organization's member that offers such goods gets its share of
    /// the sales at home others made; another that sells them loses its own sales, and a buyer
    /// pays the margin on what it bought from others (fewer sellers, dearer). A staple: a member
    /// that offers them gets its share of what others who offer them fetched from elsewhere;
    /// those others lose the margin on it.
    fn privilege(
        &self,
        h: PermanentId,
        org: PermanentId,
        def: crate::polity::PrivilegeDef,
        margin: f64,
    ) -> (f64, f64) {
        let Some((_, _, members, _)) = self.orgs.iter().find(|o| o.0 == org) else {
            return (0.0, 0.0);
        };
        let member = |x: PermanentId| members.binary_search(&x).is_ok();
        let of = |g: usize| self.purpose.get(g) == Some(&def.purpose);
        let member_sellers = members
            .iter()
            .filter(|&&m| self.sells(m, def.purpose))
            .count()
            .max(1) as f64;
        let shares = member(h) && self.sells(h, def.purpose);
        let (mut gain, mut cost) = (0.0, 0.0);
        match def.grant {
            crate::polity::Grant::Licence => {
                for &(seller, buyer, g, units) in
                    self.home.iter().filter(|s| of(s.2) && !member(s.0))
                {
                    let v = units * self.unit(h, g) * margin;
                    if shares {
                        gain += v / member_sellers;
                    }
                    if seller == h || buyer == h {
                        cost += v;
                    }
                }
            }
            crate::polity::Grant::Staple => {
                for b in self.away.iter().filter(|b| {
                    of(b.good) && !member(b.household) && self.sells(b.household, def.purpose)
                }) {
                    let v = b.units * self.unit(h, b.good) * margin;
                    if shares {
                        gain += v / member_sellers;
                    }
                    if b.household == h {
                        cost += v;
                    }
                }
            }
        }
        (gain, cost)
    }

    /// What recognizing organization `org` would bring household `h` a year, kcal (M7c slice
    /// BW): the duties in force its own purchases of the organization's goods would no longer
    /// owe, as a member's household; and what it costs, its share of what the store would no
    /// longer take from members' households.
    fn recognize(&self, h: PermanentId, org: PermanentId) -> (f64, f64) {
        let Some((_, purpose, members, _)) = self.orgs.iter().find(|o| o.0 == org) else {
            return (0.0, 0.0);
        };
        let (mut saved, mut lost) = (0.0, 0.0);
        for &(_, rate, exempt) in self.duties.iter().filter(|d| d.0 == *purpose) {
            for b in self.away.iter().filter(|b| {
                self.purpose.get(b.good) == Some(purpose)
                    && members.binary_search(&b.household).is_ok()
                    && !self.spared(b.household, *purpose, exempt)
            }) {
                let v = b.units * rate * self.unit(h, b.good);
                if b.household == h {
                    saved += v;
                }
                lost += v / self.households.max(1) as f64;
            }
        }
        (saved, lost)
    }
}

/// Adults a forum may draw to sit, each with their household, in id order (ADR-0025 §1).
pub type Sitters = Vec<(PermanentId, PermanentId)>;

/// Those a polity's forum would draw its sitters from (ADR-0025 §1), from every settlement it
/// holds: the body's members, from whom a panel is drawn; the elders; and every adult, from whom
/// a holder is named or drawn.
#[derive(Clone, Debug, Default)]
pub struct SitPools {
    pub members: Sitters,
    pub elders: Sitters,
    pub adults: Sitters,
    /// Who came to a gathering that decided a law within memory, and on which evening (its
    /// stances are those who came), in order: there that evening anyway, whatever hears cases.
    pub at_gatherings: Vec<(PermanentId, i64)>,
}

impl SitPools {
    /// Whether `person` came to a gathering that decided a law on evening `night`.
    fn at_gathering(&self, person: PermanentId, night: i64) -> bool {
        self.at_gatherings.binary_search(&(person, night)).is_ok()
    }
}

/// A case the gathering heard within memory, as one weighing a forum sees it (M7b slice BR,
/// ADR-0025 §1): the household that brought it and the accused's, what it said it lost, kcal,
/// whether it was found, and each stance taken (person, household, stance).
struct ForumCase {
    /// Heard at the gathering (else by a forum).
    gathered: bool,
    /// The forum law that heard it, if one did.
    by: Option<PermanentId>,
    /// Heard by one hearer alone, whose stance is no sample of how a panel or the elders would
    /// stand.
    alone: bool,
    accuser: PermanentId,
    accused: PermanentId,
    kcal: f64,
    found: bool,
    stances: Vec<(PermanentId, PermanentId, Stance)>,
    /// The kind of law it was brought under, if that law is still known.
    kind: Option<PolicyKind>,
    /// The evening a forum would sit on it: the one after it was brought (ADR-0025 §1).
    night: i64,
    /// The evening it was heard: a gathering's, or a forum's sitting.
    heard_night: i64,
}

impl ForumCase {
    /// Which side of it household `h` stood on: 1 if it brought it, -1 if it was accused.
    fn side(&self, h: PermanentId) -> Option<f64> {
        if self.accuser == h {
            Some(1.0)
        } else if self.accused == h {
            Some(-1.0)
        } else {
            None
        }
    }

    /// The chance forum `def` would find it (backlog D): a holder `nominee` as they stood when
    /// it was heard, or at even odds if they did not sit or a lot is yet to draw them; a panel
    /// or the elders as those who sat stood, or at even odds where one hearer heard it alone or
    /// nobody took a side.
    fn chance(&self, def: &crate::forum::ForumDef, nominee: Option<PermanentId>) -> f64 {
        let n = |s: Stance| self.stances.iter().filter(|r| r.2 == s).count() as f64;
        let (support, oppose) = (n(Stance::Support), n(Stance::Oppose));
        match def.seat {
            crate::forum::ForumSeat::Holder => {
                match nominee.and_then(|p| self.stances.iter().find(|r| r.0 == p)) {
                    Some((_, _, Stance::Support)) => 1.0,
                    Some((_, _, Stance::Oppose)) => 0.0,
                    _ => 0.5,
                }
            }
            _ if self.alone => 0.5,
            _ if support + oppose > 0.0 => support / (support + oppose),
            _ => 0.5,
        }
    }
}

/// What closing a source would bring a household (M6a slice BA, step four): the household, the
/// food the sickness it believes avoided is worth and the food its longer walks would cost, kcal.
type ClosureForecast = (PermanentId, f64, f64);

impl Forecasts {
    /// What move `m` would bring household `h`, gain units: a store at a levy share, a store
    /// kept, a law against taking with its bundle, a watch, or a curfew (an amendment is
    /// forecast from what was seen, apart).
    pub(super) fn gain(
        &self,
        m: &MoveOption,
        h: PermanentId,
        policies: &[crate::polity::PolicyDef],
        params: &PeopleParams,
    ) -> f64 {
        let pp = &params.polity;
        let Ok(i) = self.outlooks.binary_search_by_key(&h, |o| o.0) else {
            return 0.0;
        };
        let o = &self.outlooks[i].1;
        let known = || {
            self.takings
                .binary_search_by_key(&h, |t| t.0)
                .map_or_else(|_| Default::default(), |k| self.takings[k].1)
        };
        match policies.get(usize::from(m.policy)).map(|d| d.kind) {
            Some(PolicyKind::KeepStore) => crate::polity::kept_gain(o, self.kept, pp),
            Some(PolicyKind::AgainstTaking) => {
                let (recover, owe) =
                    known().under(&m.sanction, o.year_need / 365.0, params.crime.exile_days);
                crate::polity::against_gain(o, recover, owe, pp)
            }
            // Against counterfeiting (M10d slice EK, third part): the bundle's compensation for
            // each find of its own, against the whole bundle for each it passed, in days of its
            // own food, as a law against taking's.
            Some(PolicyKind::AgainstCounterfeiting) => {
                let (found, passed) = self
                    .counterfeits
                    .binary_search_by_key(&h, |c| c.0)
                    .map_or((0, 0), |i| (self.counterfeits[i].1, self.counterfeits[i].2));
                let need_day = o.year_need / 365.0;
                let s = &m.sanction;
                let comp = f64::from(s.compensation_days) * need_day;
                let exile = if s.exile {
                    params.crime.exile_days * need_day
                } else {
                    0.0
                };
                let fine = f64::from(s.fine_days) * need_day + exile;
                crate::polity::against_gain(
                    o,
                    f64::from(found) * comp,
                    f64::from(passed) * (comp + fine),
                    pp,
                )
            }
            // A watcher guards what the others leave unguarded (M4c slice AI): one more beside
            // `n` others adds `g(1 - g)^n` of the guard `g` one alone gives. The others are those
            // who keep it now but the one it names and the one whose law it would end.
            // Lit streets (M10b slice DY, fourth part) as a watch: a taker seen by those about
            // where lamps burn, at the share `lit_guard` of what was taken.
            Some(PolicyKind::LightStreets) => {
                let (recover, owe) = known().watched(params.crime.lit_guard);
                crate::polity::against_gain(o, recover, owe, pp)
            }
            // A licence (M10c slice EC, third part): the deaths in unknowing paid care it believes
            // avoided, as food kept for it.
            Some(PolicyKind::Licence) => {
                let saved = self
                    .licences
                    .iter()
                    .find(|l| l.0 == m.policy)
                    .and_then(|l| l.1.iter().find(|s| s.0 == h))
                    .map_or(0.0, |s| s.1);
                crate::polity::kept_gain(o, saved, pp)
            }
            // Clearing middens (M10c slice EE, third part): the share of its deaths of disease it
            // believes cleaner water would have spared, less its carrying where its home lies
            // near the water.
            Some(PolicyKind::ClearMiddens) => {
                let (gain, cost) = self
                    .middens
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or((0.0, 0.0), |s| (s.1, s.2));
                crate::polity::against_gain(o, gain, cost, pp)
            }
            // Refuse carried to a tip (M11f, second part; ADR-0038 §3), as clearing middens: the
            // share of its deaths of disease it believes a cleaner place would have spared, less
            // its carrying.
            // Refuse collected by law (M11f, third part; ADR-0038 §4): the carrying a law asks of it
            // that the round spares, less its share of the round's hours paid from the store.
            Some(PolicyKind::CollectRefuse) => {
                let (gain, cost) = self
                    .rounds
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or((0.0, 0.0), |s| (s.1, s.2));
                crate::polity::against_gain(o, gain, cost, pp)
            }
            // A covered tip (ADR-0038 §6's covering), as carrying refuse there: the share of its
            // deaths of disease it believes covering would have spared, less its share of the
            // covering.
            Some(PolicyKind::CoverTip) => {
                let (gain, cost) = self
                    .covers
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or((0.0, 0.0), |s| (s.1, s.2));
                crate::polity::against_gain(o, gain, cost, pp)
            }
            Some(PolicyKind::RefuseToTip) => {
                let (gain, cost) = self
                    .tips
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or((0.0, 0.0), |s| (s.1, s.2));
                crate::polity::against_gain(o, gain, cost, pp)
            }
            // A register of the sick (M10c slice EE, second part): the share of its deaths of
            // disease it believes the register would have avoided, as food kept for it.
            Some(PolicyKind::KeepRegister) => {
                let saved = self
                    .registers
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or(0.0, |s| s.1);
                crate::polity::kept_gain(o, saved, pp)
            }
            // Keeping the sick apart (M10c slice EE, first part): the deaths it believes avoided,
            // as food kept for it, less the work its people lose while their home is kept apart.
            Some(PolicyKind::KeepApart) => {
                let (gain, cost) = self
                    .keep_apart
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or((0.0, 0.0), |s| (s.1, s.2));
                crate::polity::against_gain(o, gain, cost, pp)
            }
            // A school (M10c slice EB, third part) spares the fees a household could not hold,
            // as food kept for it.
            Some(PolicyKind::KeepSchool) => {
                let saved = self
                    .schooling
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or(0.0, |s| s.1);
                crate::polity::kept_gain(o, saved, pp)
            }
            Some(PolicyKind::KeepWatch) => {
                let g = params.crime.watch_guard.clamp(0.0, 1.0);
                let others = self
                    .watchers
                    .iter()
                    .filter(|w| Some(w.0) != m.nominee && Some(w.1) != m.ends)
                    .count();
                let (recover, owe) = known().watched(g * (1.0 - g).powi(others as i32));
                crate::polity::against_gain(o, recover, owe, pp)
            }
            // A curfew (M4b slice AD): as a watch, at its own share, less what keeping its grown
            // members at home in its hours costs it.
            Some(PolicyKind::Curfew) => {
                let (recover, owe) = known().watched(params.crime.curfew_guard);
                let home = params.crime.curfew_cost_days
                    * f64::from(crate::polity::hours_long(m.hours))
                    * f64::from(self.grown.get(&h).copied().unwrap_or(0))
                    * o.year_need
                    / 365.0;
                crate::polity::against_gain(o, recover, owe + home, pp)
            }
            // The stubble kept for those who cannot earn (§8 17, fourth, slice 2): what those who
            // could earn the harvest wage gleaned that its own who cannot would glean in their
            // place, less what its own who could earn gleaned. Where a finding fines (§8 20,
            // seventh), its able may glean on and owe it instead: the fine of the findings a year
            // its polity's record shows (§8 36, thirteenth; `STUBBLE_FINDINGS_A_YEAR` where it
            // has none) in days of its own food, if that is the less.
            Some(PolicyKind::KeepStubble) => {
                let (gain, gave_up) = self
                    .stubble
                    .iter()
                    .find(|s| s.0 == h)
                    .map_or((0.0, 0.0), |s| (s.1, s.2));
                let fine =
                    f64::from(m.sanction.fine_days) * o.year_need / 365.0 * self.stubble_findings;
                let cost = if m.sanction.fine_days > 0.0 {
                    gave_up.min(fine)
                } else {
                    gave_up
                };
                crate::polity::against_gain(o, gain, cost, pp)
            }
            // A claim (M5c slice AT): what the household believes outsiders take at the places
            // it names that the claim would keep for it; it costs nothing to make.
            Some(PolicyKind::ClaimPlace) => {
                let keep = self
                    .claim
                    .binary_search_by_key(&h, |c| c.0)
                    .map_or(0.0, |k| self.claim[k].1);
                crate::polity::against_gain(o, keep, 0.0, pp)
            }
            // A crossing built together (M5c slice AW, step three): the food a year the hours of
            // walking it would save the household could bring, less what its share of the work,
            // spread over the crossing's life, could (research 11-07 §2.3: foregone production).
            Some(PolicyKind::BuildCrossing) => {
                let Some(p) = m.site.and_then(|cell| {
                    self.sites
                        .binary_search_by_key(&cell, |p| p.site.cell)
                        .ok()
                        .map(|i| &self.sites[i])
                }) else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let saved = p.wades_of(h) * p.hours_a_wade * kcal;
                let owed = p.share_h() / p.life.max(1e-9) * kcal;
                crate::polity::kept_gain(o, saved, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A well dug together (M6a slice BA, step four), as a crossing: the food a year the
            // hours of walking it would save the household could bring, less what its share of
            // the work, spread over the lining's life, could.
            Some(PolicyKind::DigWell) => {
                let Some(p) = self.well.as_ref().filter(|p| m.site == Some(p.site.cell)) else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let saved = p.saves_of(h) * kcal;
                let owed = p.share_h() / p.life.max(1e-9) * kcal;
                crate::polity::kept_gain(o, saved, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A flood bank built together (M6b slice BG), as a crossing: the food a year the
            // losses it remembers at the places the bank would keep dry could bring, less what
            // its share of the work, spread over the bank's life, could. A household that
            // remembers no such loss gains nothing and pays its share (research 12-08 §1.2).
            Some(PolicyKind::BuildBank) => {
                let Some(p) = self.bank.as_ref() else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let saved = p.saves_of(h) * kcal;
                let owed = p.share_h() / p.life.max(1e-9) * kcal;
                crate::polity::kept_gain(o, saved, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A passing place cleared together (M8b slice CQ, third part), as a bank: the food a
            // year the waiting it would spare the household could bring, less what its share of
            // the work, spread over the place's life, could.
            Some(
                kind @ (PolicyKind::BuildWay
                | PolicyKind::BuildLine
                | PolicyKind::LayCurrent
                | PolicyKind::LaySewer),
            ) => {
                // A line laid together (M10b slice DX, third part) as a passing place: what it
                // would spare the household a year against its share of the work over a wagon's
                // life; a line of current strung together (M11a, eighth part), over a line's.
                let p = match kind {
                    PolicyKind::BuildLine => self.line.as_ref(),
                    PolicyKind::LayCurrent => self.current.as_ref().map(|c| &c.1),
                    // A sewer laid together (ADR-0041 §3), over a sewer's life.
                    PolicyKind::LaySewer => self.sewer.as_ref(),
                    _ => self.way.as_ref(),
                };
                let Some(p) = p else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let saved = p.saves_of(h) * kcal;
                let owed = p.share_h() / p.life.max(1e-9) * kcal;
                crate::polity::kept_gain(o, saved, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A building raised together (M8d slice DC), as a passing place: the food a year the
            // household believes its share of the loss averted, less what its share of the work,
            // spread over the years it weighs, could bring.
            Some(PolicyKind::RaiseBuilding) => {
                let Some(p) = self.raises.iter().find(|r| r.policy == m.policy) else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let owed = p.share_h() / p.life.max(1e-9) * kcal;
                crate::polity::kept_gain(o, p.averted_kcal, pp)
                    - crate::polity::levy_cost(o, owed, pp)
            }
            // A plan (M8c slice CT, second part): the food a year the walking its best parcel
            // would save the household could bring, against the ground it would take now if it
            // means to build, less what its share of staking the parcels out, over a home's
            // years, could. Named by its code; a household that means to build nothing gains
            // nothing and still owes its share.
            Some(PolicyKind::Plan) => {
                let Some(p) = self
                    .plans
                    .iter()
                    .find(|p| p.policy == m.policy && Some(p.code) == m.site)
                else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let (saved, owed) = p.gain_of(h);
                crate::polity::kept_gain(o, saved.max(0.0) * kcal, pp)
                    - crate::polity::levy_cost(o, (owed + (-saved).max(0.0)) * kcal, pp)
            }
            // A bank kept (M6b slice BG), as a bank built: the food a year the losses the
            // household reckoned the bank keeps out could bring, less what its share of mending
            // it now, spread over a bank's life, could (design prior: a mended bank is reckoned
            // as good as new). A household that reckoned it saved nothing pays its share.
            Some(PolicyKind::KeepBank) => {
                let Some(p) = self.worn.as_ref().filter(|p| m.site == Some(p.cell_at)) else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let saved = p.saves_of(h) * kcal;
                let owed = p.share_h() / p.life.max(1e-9) * kcal;
                crate::polity::kept_gain(o, saved, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A source closed (M6a slice BA, step four): what the sickness the household believes
            // it brings would cost, less what walking further would (ADR-0021 §7: today's
            // units), both over the days its people's tallies speak of.
            Some(PolicyKind::CloseSource) => {
                let Some((avoided, walked)) = m.site.and_then(|cell| {
                    let i = self.closures.binary_search_by_key(&cell, |c| c.0).ok()?;
                    let of = &self.closures[i].1;
                    let k = of.binary_search_by_key(&h, |x| x.0).ok()?;
                    Some((of[k].1, of[k].2))
                }) else {
                    return 0.0;
                };
                crate::polity::kept_gain(o, avoided, pp) - crate::polity::levy_cost(o, walked, pp)
            }
            // A rule for building (M6b slice BH): the fire loss the household believes it
            // averts, less what its next building would cost more under it.
            Some(PolicyKind::BuildingRule) => {
                let Some((averted, owed)) = self
                    .rules
                    .iter()
                    .find(|r| r.0 == m.policy)
                    .and_then(|r| r.1.iter().find(|x| x.0 == h))
                    .map(|x| (x.1, x.2))
                else {
                    return 0.0;
                };
                crate::polity::kept_gain(o, averted, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A band sent by law (M6c slice BJ): what the household lost to outsiders, to take
            // back, and a load if it has someone grown to send, less the days of its food the
            // one it sends is away and at risk (`bands.service_days`).
            Some(PolicyKind::SendBand) => {
                let k = known();
                let sends = self.grown.get(&h).copied().unwrap_or(0) > 0;
                let load = if sends { self.band_load } else { 0.0 };
                let away = if sends {
                    params.bands.service_days * o.year_need / 365.0
                } else {
                    0.0
                };
                crate::polity::against_gain(o, k.outside_kcal + load, away, pp)
            }
            // A law against raiding (M6c slice BJ): the raids on it the household believes its
            // own people's raids bring (`bands.retaliation_share` of what outsiders took from
            // it), less what its own members took from other settlements, which it would answer
            // for.
            Some(PolicyKind::AgainstRaiding) => {
                let k = known();
                crate::polity::against_gain(
                    o,
                    params.bands.retaliation_share * k.outside_kcal,
                    k.took_outside_kcal,
                    pp,
                )
            }
            // A palisade raised together (M6c slice BK): the food a year the household believes
            // the line keeps from people of other settlements while its home is inside, less what
            // its share of the work, spread over the posts' life, and its people's walk round to
            // a gate could bring. A home outside the line pays its share without its cover.
            // Taking a held settlement in (M6c slice BM): each household's share of the held
            // polity's store, once, as a gift to the store is weighed.
            Some(PolicyKind::Annex) => crate::polity::kept_gain(o, self.annex_share, pp),
            Some(PolicyKind::Enclose) => {
                let Some(p) = self.enclosure.as_ref() else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let (kept, detour) = p.keeps_of(h);
                let owed = (p.share_h() / p.life.max(1e-9) + detour) * kcal;
                crate::polity::kept_gain(o, kept, pp) - crate::polity::levy_cost(o, owed, pp)
            }
            // A forum (M7b slice BR): the household's own cases the gathering heard within
            // memory, heard again as the forum would hear them (a holder as they stood there, or
            // at even odds if they did not come or a lot is yet to draw them, backlog D; a panel
            // or the elders as those who came stood),
            // the difference in what it got back or paid, a year; and the evenings its people
            // spent hearing cases, which they would keep, less those they would give sitting in
            // the forum on the cases within memory (ADR-0025 §1).
            // Held for a term, only over its share of the days the cases span: the gathering hears
            // the rest once it lapses (ADR-0025 §1; research 09-02 §3.6).
            Some(PolicyKind::HearCases) => {
                let Some(def) = policies
                    .get(usize::from(m.policy))
                    .and_then(|d| d.forum.as_ref())
                else {
                    return 0.0;
                };
                self.serves(m, policies) * self.forum_gain(m, def, h, o, params)
            }
            // A duty or an embargo (M7c slice BV): what it brings back less what it costs, a year.
            Some(PolicyKind::Duty) => {
                let Some(d) = policies.get(usize::from(m.policy)).and_then(|d| d.duty) else {
                    return 0.0;
                };
                let (gain, cost) = self.trade.duty(
                    h,
                    m.levy_share,
                    d.purpose,
                    d.exempt_sellers,
                    params.market.margin,
                );
                crate::polity::kept_gain(o, gain, pp) - crate::polity::levy_cost(o, cost, pp)
            }
            Some(PolicyKind::Embargo) => {
                let Some(at) = m.target else {
                    return 0.0;
                };
                let (gain, cost) = self.trade.embargo(h, at, params.market.margin);
                crate::polity::kept_gain(o, gain, pp) - crate::polity::levy_cost(o, cost, pp)
            }
            Some(PolicyKind::Recognize) => {
                let Some(org) = m.target else {
                    return 0.0;
                };
                let (gain, cost) = self.trade.recognize(h, org);
                crate::polity::kept_gain(o, gain, pp) - crate::polity::levy_cost(o, cost, pp)
            }
            // Debts heard (M7d slice CB): what it is owed and owes on failed loans, at the share
            // a finding is expected to move.
            Some(k @ (PolicyKind::DebtsHeard | PolicyKind::BearerHeard)) => {
                let Some(def) = policies.get(usize::from(m.policy)).and_then(|d| d.debts) else {
                    return 0.0;
                };
                let share = f64::from(def.share);
                // Notes refused weigh as loans unpaid (M10d slice EI, third part).
                let stakes = if k == PolicyKind::BearerHeard {
                    &self.bearers
                } else {
                    &self.debts
                };
                let (to, from) = stakes
                    .binary_search_by_key(&h, |d| d.0)
                    .map_or((0.0, 0.0), |i| (stakes[i].1, stakes[i].2));
                crate::polity::against_gain(o, to * share, from * share, pp)
            }
            // A mint (M7d slice CE2b): the hours of weighing its coin would save the household on
            // the metal it pays and is paid a year, worth what its hours bring in food; less, for
            // the household of the keeper it names, the hours of striking as much metal as
            // changes hands in the settlement a year.
            Some(PolicyKind::Mint) => {
                let Some(&(_, saved_h, strike_h, pieces)) =
                    self.mints.iter().find(|x| x.0 == m.policy)
                else {
                    return 0.0;
                };
                let kcal = self
                    .hour_kcal
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.hour_kcal[i].1);
                let kg = self
                    .weighed
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.weighed[i].1);
                let keeper = m
                    .nominee
                    .and_then(|n| self.adults.binary_search_by_key(&n, |a| a.0).ok())
                    .map(|i| self.adults[i].1);
                let work = if keeper == Some(h) {
                    self.weighed.iter().map(|w| w.1).sum::<f64>() / 2.0 * strike_h * kcal
                } else {
                    0.0
                };
                // One that counts pieces expects what the pieces it would get back for its metal
                // have bought it (M7d slice CE4b): a lighter coin gives it more of them.
                let piece_h = self
                    .count_piece_h
                    .binary_search_by_key(&h, |k| k.0)
                    .map_or(0.0, |i| self.count_piece_h[i].1);
                let counted = kg / 2.0 * pieces * piece_h;
                crate::polity::kept_gain(o, (kg * saved_h + counted) * kcal, pp)
                    - crate::polity::levy_cost(o, work, pp)
            }
            // Redemption suspended and legal tender (M10d slice EJ, third part): what it keeps
            // or saves against what it loses.
            Some(k @ (PolicyKind::SuspendRedemption | PolicyKind::LegalTender)) => {
                let stakes = if k == PolicyKind::SuspendRedemption {
                    &self.suspend
                } else {
                    &self.tender
                };
                let (to, from) = stakes
                    .binary_search_by_key(&h, |d| d.0)
                    .map_or((0.0, 0.0), |i| (stakes[i].1, stakes[i].2));
                crate::polity::against_gain(o, to, from, pp)
            }
            // Notes issued (M10d slice EJ): the household's share of the pieces the store may
            // write, as it would value them.
            Some(PolicyKind::IssueNotes) => {
                let kcal = self
                    .store_notes
                    .iter()
                    .find(|p| p.0 == m.policy)
                    .and_then(|p| p.1.iter().find(|x| x.0 == h))
                    .map_or(0.0, |x| x.1);
                crate::polity::kept_gain(o, kcal, pp)
            }
            // Pay for common work (M7d slice CE3a): the household's share of the money the store
            // holds, as it values it.
            Some(PolicyKind::PayWork) => {
                let kcal = self
                    .pay
                    .iter()
                    .find(|p| p.0 == m.policy)
                    .and_then(|p| p.1.iter().find(|x| x.0 == h))
                    .map_or(0.0, |x| x.1);
                crate::polity::kept_gain(o, kcal, pp)
            }
            // Lending from the store (M7d slice CC): what its short year would borrow, up to its
            // share of what the store lends, less the increment it would owe.
            Some(PolicyKind::LendFromStore) => {
                let Some(def) = policies.get(usize::from(m.policy)).and_then(|d| d.lending) else {
                    return 0.0;
                };
                let (food, n) = self.store_food;
                let each = food * f64::from(def.share) / n.max(1) as f64;
                let short = (o.year_need - o.held - o.harvest).max(0.0);
                let borrow = short.min(each);
                crate::polity::against_gain(o, borrow, borrow * f64::from(def.increment), pp)
            }
            Some(PolicyKind::Privilege) => {
                let (Some(org), Some(def)) = (
                    m.target,
                    policies
                        .get(usize::from(m.policy))
                        .and_then(|d| d.privilege),
                ) else {
                    return 0.0;
                };
                let (gain, cost) = self.trade.privilege(h, org, def, params.market.margin);
                crate::polity::kept_gain(o, gain, pp) - crate::polity::levy_cost(o, cost, pp)
            }
            // An amendment's gain is judged from decisions seen, and an end to a law from that
            // law, kept (M4c slices AF, AI): neither forecasts anything of its own.
            Some(PolicyKind::AmendBody | PolicyKind::Repeal) => 0.0,
            _ => crate::polity::store_gain(o, &self.belief, m.levy_share, pp),
        }
    }

    /// The evenings household `h`'s people gave at the gathering hearing the cases within memory
    /// that a forum would spare them (ADR-0025 §1): each evening one of them came to hear one,
    /// once however many it heard, unless they came to decide a law there too.
    fn gathered_evenings(&self, h: PermanentId) -> f64 {
        let mut came: Vec<(PermanentId, i64)> = self
            .forum_cases
            .iter()
            .filter(|c| c.gathered)
            .flat_map(|c| {
                c.stances
                    .iter()
                    .filter(|r| r.1 == h)
                    .map(move |r| (r.0, c.heard_night))
            })
            .filter(|&(p, n)| !self.sit_pools.at_gathering(p, n))
            .collect();
        came.sort_unstable();
        came.dedup();
        came.len() as f64
    }

    /// The evenings household `h`'s people would give sitting in forum `def`, its holder
    /// `nominee`, on the cases within memory (ADR-0025 §1: it sits the evening after a case is
    /// brought, at the seat's hearth, and its sitters come): each evening one of them would sit,
    /// once however many cases it sits on, and none they came to the gathering to decide a law,
    /// which one evening at the hearth serves.
    fn sitting_evenings(
        &self,
        def: &crate::forum::ForumDef,
        nominee: Option<PermanentId>,
        h: PermanentId,
    ) -> f64 {
        let mut sits: Vec<((PermanentId, i64), f64)> = self
            .forum_cases
            .iter()
            .flat_map(|c| {
                self.sitters_of(c, def, nominee, h)
                    .into_iter()
                    .map(move |(p, w)| ((p, c.night), w))
            })
            .collect();
        sits.sort_unstable_by_key(|a| a.0);
        let mut total = 0.0;
        for group in sits.chunk_by(|a, b| a.0 == b.0) {
            let (p, night) = group[0].0;
            if self.sit_pools.at_gathering(p, night) {
                continue;
            }
            // A panel is drawn for each case; a holder or an elder sits on every one.
            total += if def.seat == crate::forum::ForumSeat::Panel {
                1.0 - group.iter().map(|x| 1.0 - x.1).product::<f64>()
            } else {
                group.iter().map(|x| x.1).fold(0.0, f64::max)
            };
        }
        total
    }

    /// Household `h`'s people who would sit in forum `def`, its holder `nominee`, to hear case
    /// `c`, each with the chance they would (ADR-0025 §1): none where the household is party to
    /// it, whose people never sit on it, or where the forum does not hear its kind; else its
    /// holder (by lot, each adult at their share of the polity's); a panel's members, each at its
    /// seats' share of those not of the two households; the elders.
    fn sitters_of(
        &self,
        c: &ForumCase,
        def: &crate::forum::ForumDef,
        nominee: Option<PermanentId>,
        h: PermanentId,
    ) -> Vec<(PermanentId, f64)> {
        if c.side(h).is_some() || !c.kind.is_some_and(|k| def.hears(k)) {
            return Vec::new();
        }
        // Of every settlement the polity holds, whatever the settlement weighing it (ADR-0023 §9:
        // their residents are its members).
        let pools = &self.sit_pools;
        let of = |list: &[(PermanentId, PermanentId)], w: f64| -> Vec<(PermanentId, f64)> {
            list.iter().filter(|a| a.1 == h).map(|a| (a.0, w)).collect()
        };
        match def.seat {
            crate::forum::ForumSeat::Holder => match nominee {
                Some(n) => pools
                    .adults
                    .binary_search_by_key(&n, |a| a.0)
                    .ok()
                    .filter(|&i| pools.adults[i].1 == h)
                    .map_or_else(Vec::new, |_| vec![(n, 1.0)]),
                None => of(&pools.adults, 1.0 / pools.adults.len().max(1) as f64),
            },
            crate::forum::ForumSeat::Panel => {
                let pool = pools
                    .members
                    .iter()
                    .filter(|a| a.1 != c.accuser && a.1 != c.accused)
                    .count();
                of(
                    &pools.members,
                    (f64::from(def.panel) / pool.max(1) as f64).min(1.0),
                )
            }
            crate::forum::ForumSeat::Elders => of(&pools.elders, 1.0),
        }
    }

    /// What forum `def` of move `m` would bring household `h`, outlook `o`, against the gathering,
    /// gain units, were it to hear every case within memory: its own cases heard again as the
    /// forum would hear them, the difference in what it got back or paid, a year; and the
    /// evenings its people spent hearing cases, which they would keep, less those they would give
    /// sitting in the forum (ADR-0025 §1).
    fn forum_gain(
        &self,
        m: &MoveOption,
        def: &crate::forum::ForumDef,
        h: PermanentId,
        o: &Outlook,
        params: &PeopleParams,
    ) -> f64 {
        let mut net = 0.0;
        for c in &self.forum_cases {
            let Some(side) = c.side(h) else {
                continue;
            };
            let chance = c.chance(def, m.nominee);
            net += side * (chance - f64::from(u8::from(c.found))) * c.kcal;
        }
        let evenings = self.gathered_evenings(h) - self.sitting_evenings(def, m.nominee, h);
        let kept = evenings * params.elections.w_evening / params.polity.w_gain.max(1e-9);
        kept + Self::forum_net(o, net, params)
    }

    /// The share of the days the cases within memory span that a forum of move `m` would serve
    /// (ADR-0025 §1, M7a slice BN; research 09-02 §3.6: a term's end is its own procedure): all of
    /// them without a term, else its term's share, after which its law lapses and the gathering
    /// hears cases again.
    fn serves(&self, m: &MoveOption, policies: &[crate::polity::PolicyDef]) -> f64 {
        policies
            .get(usize::from(m.policy))
            .and_then(|d| d.tenure)
            .map_or(1.0, |t| {
                (f64::from(t.term_days) / self.forum_terms.0).min(1.0)
            })
    }

    /// The share of the days the cases within memory span that forum law `law` in force still
    /// serves: all of them without a term, else what is left of its term.
    fn serving(&self, law: PermanentId) -> f64 {
        self.forum_terms
            .1
            .binary_search_by_key(&law, |x| x.0)
            .map_or(1.0, |i| {
                (self.forum_terms.1[i].1 / self.forum_terms.0).min(1.0)
            })
    }

    /// What a forum's difference in what a household got back (or paid) over the cases of its
    /// within memory, kcal, is worth a year, gain units.
    fn forum_net(o: &Outlook, net: f64, params: &PeopleParams) -> f64 {
        let pp = &params.polity;
        let net = net * 365.0 / f64::from(params.crime.remember_days.max(1));
        if net >= 0.0 {
            crate::polity::kept_gain(o, net, pp)
        } else {
            -crate::polity::levy_cost(o, -net, pp)
        }
    }

    /// What putting move `m` in place of law `old` in force, of the same kind and another
    /// template, or of the same template and another holder (a petition's), would bring
    /// household `h`, gain units (research 09-05 §1.5: an alternative is
    /// weighed against the policy that inaction leaves; 09-02 §3.7: institutional change for an
    /// expected benefit): what `m` would bring less what `old` brings, `old` forecast as the move
    /// `kept` it would be were it proposed now (as a petition weighs another holder, M4c slice
    /// AH). A forum is weighed case by case: each of the household's cases within memory heard as
    /// `m` would hear it, against what `old` did with it if it heard it (found it, or did not,
    /// or left it unheard) or would have; and the household is spared the evenings its people
    /// give sitting in `old` less those they would give sitting in `m` (ADR-0025 §1). Each is
    /// weighed over the share of the days the cases span that it would serve, a term's or what is
    /// left of one: the gathering hears cases once it lapses.
    pub(super) fn replacing(
        &self,
        m: &MoveOption,
        kept: &MoveOption,
        old: PermanentId,
        h: PermanentId,
        policies: &[crate::polity::PolicyDef],
        params: &PeopleParams,
    ) -> f64 {
        let forum = |x: &MoveOption| {
            policies
                .get(usize::from(x.policy))
                .filter(|d| d.kind == PolicyKind::HearCases)
                .and_then(|d| d.forum.as_ref())
        };
        let (Some(new), Some(was)) = (forum(m), forum(kept)) else {
            return self.gain(m, h, policies, params) - self.gain(kept, h, policies, params);
        };
        let Ok(i) = self.outlooks.binary_search_by_key(&h, |o| o.0) else {
            return 0.0;
        };
        // The evenings the one in force asks of the household's people to sit, less those the
        // new one would (ADR-0025 §1).
        let spared =
            self.sitting_evenings(was, kept.nominee, h) - self.sitting_evenings(new, m.nominee, h);
        let mut net = 0.0;
        for c in &self.forum_cases {
            let Some(side) = c.side(h) else {
                continue;
            };
            let before = if c.by == Some(old) {
                f64::from(u8::from(c.found))
            } else {
                c.chance(was, kept.nominee)
            };
            net += side * (c.chance(new, m.nominee) - before) * c.kcal;
        }
        let w = params.elections.w_evening / params.polity.w_gain.max(1e-9);
        let both = spared * w + Self::forum_net(&self.outlooks[i].1, net, params);
        // Over the days the cases span: while both would serve, the one against the other; then
        // whichever serves the longer, against the gathering that hears cases once it lapses
        // (ADR-0025 §1; research 09-02 §3.6).
        let (s_new, s_old) = (self.serves(m, policies), self.serving(old));
        let o = &self.outlooks[i].1;
        let lo = s_new.min(s_old);
        lo * both + (s_new - lo) * self.forum_gain(m, new, h, o, params)
            - (s_old - lo) * self.forum_gain(kept, was, h, o, params)
    }
}

/// Purpose tag for a deliberator's draw among moves.
pub const PURPOSE_DELIBERATE: u64 = 0x6465_6c69_6265_7231; // "deliber1"
/// Purpose tag for the draw of whether someone pays a levy.
pub const PURPOSE_LEVY: u64 = 0x6c65_7679_7061_7931; // "levypay1"
/// Purpose tag for an adult's phase of the reviews at which they take their periodic turn.
pub const PURPOSE_TURN: u64 = 0x7475_726e_7330_3031; // "turns001"

/// Whether `person` takes their periodic turn to weigh moves at a polity's review on day `day`
/// (the owner's decisions of 2026-12-10, item 7): one review in every `every`, at a phase keyed on
/// the world's seed and the person, so the turns of a settlement's adults are spread over the
/// reviews. Reviews fall `review_days` apart, so each falls in its own block of `review_days`
/// days, and the person's turn is the review in every `every`th block, counted from their phase.
/// A function of the seed, the person and the day alone: nothing is kept, a world loaded on any
/// day gives the same turns, and nobody has more than one turn in `every` reviews. `every` 0 (or
/// 1) is no cadence: 0 gives nobody a turn, 1 gives everybody one at every review.
pub fn periodic_turn(
    seed: u64,
    person: PermanentId,
    day: i64,
    review_days: u32,
    every: u32,
) -> bool {
    if every == 0 {
        return false;
    }
    let every = i64::from(every);
    let phase =
        (Rng64::from_key(&[seed, PURPOSE_TURN, person.get()]).next_u64() % every as u64) as i64;
    (day.div_euclid(i64::from(review_days.max(1))) + phase).rem_euclid(every) == 0
}

/// The shortest sitting worth walking to: a gathering about to rise is not.
const LEAST_SITTING_MIN: i64 = 15;
/// Days within which people of another settlement seen at a place one's household works make an
/// issue for one's polity (M5c slice AT): a year, as for takings.
const OUTSIDERS_DAYS: i64 = 365;
/// The sites one weighing a crossing built together weighs: those their household wades most
/// (M5c slice AW, step three; research 09-05 §3.3: a few packages per decision, an engineering
/// choice).
const PUBLIC_SITES_WEIGHED: usize = 3;

impl Population {
    /// The index of the polity, still deciding, that holds settlement `settlement`: its seat, or
    /// one it took in (M6c slice BM).
    pub(crate) fn polity_of(&self, settlement: PermanentId) -> Option<usize> {
        self.polities.iter().position(|p| p.holds(Some(settlement)))
    }

    /// The polities' midnight (ADR-0013): every settlement without a polity gets one under the
    /// founding custom; yesterday's gathering decides; those at home hear of the laws their
    /// households know; and a polity due its review weighs its issues.
    pub(super) fn polity_day(&mut self, ctx: &mut Ctx) {
        for i in 0..ctx.land.settlements.len() {
            let s = &ctx.land.settlements[i];
            if self.polity_of(s.id).is_none() {
                let (settlement, founded) = (s.id, s.founded);
                let id = ctx.ids.allocate();
                self.polities
                    .push(Polity::found(id, settlement, founded, &ctx.params.polity));
            }
        }
        let day = ctx.now.day_index();
        // What people worked the day before, and who else worked it (M5c slice AT): folded in
        // before anyone weighs it; households no more and places long unworked let go.
        let half = ctx.params.places.use_half_life_days;
        let meetings = self.uses.fold(half);
        let index = &self.hh_index;
        self.uses
            .prune(day, half, OUTSIDERS_DAYS, |h| index.contains_key(&h));
        // Those who met outsiders at a place their polity claims hold it against them, and views
        // of polities long unfed, or of those gone, are let go (M5c slice AT, step two).
        self.trespass(ctx, &meetings);
        laps::lap("polity_day: trespass");
        let mut views = std::mem::take(&mut self.polity_views);
        views.prune(day, &ctx.params.relations, |p| self.person(p).is_some());
        self.polity_views = views;
        // Claims heard of that no law in force makes now are let go (M5c slice AU).
        if !self.claims_heard.households.is_empty() {
            self.forget_ended_claims();
            laps::lap("polity_day: forget_ended_claims");
        }
        self.lapse_keepers(ctx);
        laps::lap("polity_day: lapse_keepers");
        // Councils' elections, called, stood for, polled, counted and seated (M7a slice BO).
        self.elections_day(ctx);
        laps::lap("polity_day: elections_day");
        for pi in 0..self.polities.len() {
            if self.polities[pi]
                .gathering
                .as_ref()
                .is_some_and(|g| g.day < day)
            {
                self.decide_gathering(ctx, pi);
                laps::lap("polity_day: decide_gathering");
            }
        }
        // Forums hear the cases brought to them before today, those not settled or withdrawn
        // first (M7b slice BR).
        if self
            .order
            .cases
            .iter()
            .any(|c| c.forum.is_some() && c.stage == crate::crime::CaseStage::Open)
        {
            self.settle_cases(ctx);
            laps::lap("polity_day: settle_cases");
            self.forums_day(ctx);
            laps::lap("polity_day: forums_day");
        }
        // Agreements between polities: a gathering's decision on one, a side not yet put to its
        // gathering, and one coming into force, failing or ending (M5c slice AU).
        self.agreements_day(ctx);
        laps::lap("polity_day: agreements_day");
        // And the payments they owe, set aside and carried (M5c slice AV).
        if !self.agreements.list.is_empty() {
            self.dues_day(ctx);
            laps::lap("polity_day: dues_day");
        }
        // Cases still waiting go before the next gathering (M4b slice AB).
        if self
            .order
            .cases
            .iter()
            .any(|c| c.stage == crate::crime::CaseStage::Open)
        {
            for pi in 0..self.polities.len() {
                self.put_cases(
                    &ctx.catalog.policies,
                    pi,
                    day,
                    ctx.params.polity.notice_days,
                );
            }
        }
        self.tell_households(day);
        laps::lap("polity_day: tell_households");
        // Anyone new takes what they hold of each value and norm, and of the ideologies a founder
        // brings or a parent holds (M4c slice AG).
        self.take_new_holdings(ctx);
        laps::lap("polity_day: take_new_holdings");
        self.take_ideology_starts(ctx);
        laps::lap("polity_day: take_ideology_starts");
        // Founders under a culture prior have drawn (brief `culture-priors.md`): it is let go, and
        // nothing after founding asks which one a group came with.
        self.founding_priors.clear();
        // Households tell their members of gatherings ahead, and those short of food who find
        // the common store empty hold it against it (M4c slice AE).
        self.word_day(ctx);
        laps::lap("polity_day: word_day");
        // A crop no one is left to reap is left to be gleaned once it is ripe (research 08-22).
        self.crops_left_standing(ctx);
        laps::lap("polity_day: crops_left_standing");
        // Those who hold news of sickness tally the sources they know (M6a slice BA).
        self.suspicion_day(ctx);
        laps::lap("polity_day: suspicion_day");
        self.grieve_empty_stores(ctx);
        laps::lap("polity_day: grieve_empty_stores");
        // Petitions that have sat go before the gathering, and those decided are answered; then
        // those whose day it is review where they belong (M4c slice AH).
        self.petitions_day(ctx);
        laps::lap("polity_day: petitions_day");
        self.revolts_day(ctx);
        laps::lap("polity_day: revolts_day");
        self.coups_day(ctx);
        laps::lap("polity_day: coups_day");
        self.factions_day(ctx);
        laps::lap("polity_day: factions_day");
        for pi in 0..self.polities.len() {
            let p = &self.polities[pi];
            // One taken in decides no more (M6c slice BM).
            if p.ended.is_none()
                && day - p.reviewed >= i64::from(ctx.params.polity.review_days.max(1))
            {
                self.polities[pi].reviewed = day;
                self.review(ctx, pi);
                laps::lap("polity_day: review");
                // Whether a fault of its sewers it has learned of is worth mending under the law
                // that laid it (ADR-0044 §5).
                self.sewer_reviews(ctx, pi);
                laps::lap("polity_day: sewer_reviews");
                // And whether its wells want relining or a lid and curb, under the law that dug
                // them (backlog D; ADR-0021 §7).
                self.public_well_reviews(ctx, pi);
                laps::lap("polity_day: public_well_reviews");
                // And whether a passing place has grown over, under the law that cleared it
                // (backlog D, fourteenth item; ADR-0029 §6).
                self.way_keeping_reviews(ctx, pi);
                laps::lap("polity_day: way_keeping_reviews");
                // Whether anyone bound by a law a limit forbids challenges it (M7b slice BT).
                self.weigh_challenges(ctx, pi);
                laps::lap("polity_day: weigh_challenges");
                // Whether a member of an organization brings a breach of its privilege (M7c
                // slice BX).
                self.weigh_breaches(ctx, pi);
                laps::lap("polity_day: weigh_breaches");
                self.weigh_plan_cases(ctx, pi);
                laps::lap("polity_day: weigh_plan_cases");
                // Whether someone who saw the stubble gleaned against its law brings it (§8 19,
                // seventh, slice 2).
                self.weigh_stubble_cases(ctx, pi);
                laps::lap("polity_day: weigh_stubble_cases");
                // Whether a creditor brings a loan refused or left unpaid (M7d slice CB).
                self.weigh_debts(ctx, pi);
                laps::lap("polity_day: weigh_debts");
                // Whether a household that found false notes brings their passer (M10d slice
                // EK, third part).
                self.weigh_counterfeits(ctx, pi);
                laps::lap("polity_day: weigh_counterfeits");
                // Whether the store's keeper draws from it for their own household (M7c slice
                // BY).
                self.keeper_weighs_drawing(ctx, pi);
                laps::lap("polity_day: keeper_weighs_drawing");
                self.forget_patron_gifts(ctx, pi);
                laps::lap("polity_day: forget_patron_gifts");
                // Terms with another polity are sought when nothing was put to the gathering
                // (M5c slice AU).
                self.seek_terms(ctx, pi);
                laps::lap("polity_day: seek_terms");
            }
        }
        // Forums sit this evening on the cases now before them (ADR-0025 §1).
        self.sit_forums(ctx);
        laps::lap("polity_day: sit_forums");
    }

    /// Who may not be named or drawn for office template `policy` of polity `pi` on `day` (M7a
    /// slice BN, ADR-0024 §2): the holder of its last term, once that term has ended, where the
    /// template does not let them serve again.
    /// The law in force that a new law of template `policy` (of kind `kind`) takes the place of
    /// when passed: for a mint, the mint in force of other terms (M7d slice CE4b: pieces already
    /// struck keep their weight); for every other kind, none. The same template is never proposed
    /// while it is in force.
    fn replaced_by(&self, pi: usize, kind: PolicyKind, policy: u16) -> Option<PermanentId> {
        if kind != PolicyKind::Mint {
            return None;
        }
        self.polities[pi]
            .laws
            .iter()
            .find(|l| {
                l.kind == PolicyKind::Mint && l.status == LawStatus::InForce && l.policy != policy
            })
            .map(|l| l.id)
    }

    /// [`Population::replaced_by`]: for tests.
    #[doc(hidden)]
    pub fn replaced_by_for_tests(
        &self,
        pi: usize,
        kind: PolicyKind,
        policy: u16,
    ) -> Option<PermanentId> {
        self.replaced_by(pi, kind, policy)
    }

    /// Who may not hold office under template `policy` of polity `pi` next, where `def` does not
    /// renew (M7a slice BN): the holder of its latest law held for a term, while that term runs
    /// as well as once it has ended, so that a second law under the same template (a petition's
    /// for another holder, say) cannot draw or name the one holding it again and run their
    /// tenure on past a term.
    fn term_barred(
        &self,
        pi: usize,
        policy: u16,
        def: &crate::polity::PolicyDef,
    ) -> Option<PermanentId> {
        if def.tenure.is_none_or(|t| t.renewable) {
            return None;
        }
        let p = &self.polities[pi];
        p.laws
            .iter()
            .rev()
            .filter(|l| l.policy == policy)
            .find_map(|l| {
                p.term_of(l.id)?;
                l.holder
            })
    }

    /// Office law `law_id` of polity `pi` passed, and its template holds it for a term (M7a slice
    /// BN, ADR-0024 §2): its term runs from today. Filled by lot, those who stood for it at the
    /// gathering are those who put their names in (a design prior: wanting the office kept is
    /// taken as willingness to keep it), less any its last term bars, the one the last law under
    /// its template named if they were removed (recalled, or put out by another holder's law),
    /// and any keeping the watch already; a lot keyed by the law draws one. With nobody to draw, the law lapses and the
    /// chronicle says so.
    fn fill_term(&mut self, ctx: &mut Ctx, pi: usize, law_id: PermanentId) {
        let day = ctx.now.day_index();
        let Some(law) = self.polities[pi].laws.iter().find(|l| l.id == law_id) else {
            return;
        };
        let def = &ctx.catalog.policies[usize::from(law.policy)];
        let Some(tenure) = def.tenure else {
            return;
        };
        let mut pool = 0;
        if tenure.by_lot {
            let barred = self.term_barred(pi, law.policy, def);
            // And the one the last law under this template named, if it was removed rather than
            // served out (§8 21, tenth; research 09-02 §8.6: removal before the term): ended by a
            // recall, or put out by another holder's law. Barred from this lot only.
            let removed = self.polities[pi]
                .laws
                .iter()
                .rev()
                .filter(|l| l.policy == law.policy && l.id != law_id)
                .find(|l| {
                    !matches!(l.status, LawStatus::Proposed | LawStatus::Rejected)
                        && l.decided.is_some()
                })
                .filter(|l| l.status == LawStatus::Superseded)
                .and_then(|l| l.holder);
            let watching: Vec<PermanentId> = self.polities[pi].watchers().map(|w| w.0).collect();
            let names: Vec<PermanentId> = law
                .stances
                .iter()
                .filter(|r| r.stance == crate::polity::Stance::Support)
                .map(|r| r.person)
                .filter(|&p| Some(p) != barred && Some(p) != removed && !watching.contains(&p))
                .filter(|&p| self.person(p).is_some())
                // Who may hold it must know what it asks (M10c slice EE, second part).
                .filter(|&p| {
                    def.holder_needs
                        .is_none_or(|t| self.person(p).is_some_and(|q| q.knows(t)))
                })
                .collect();
            pool = names.len() as u32;
            let key = Rng64::from_key(&[ctx.seed, law_id.get()]).next_u64();
            let drawn = crate::count::draw(&names, 1, key);
            let settlement = self.polities[pi].settlement;
            let (place, name) = ctx
                .land
                .settlements
                .iter()
                .find(|s| s.id == settlement)
                .map_or((None, String::new()), |s| {
                    (Some(s.hearth_m), s.name.clone())
                });
            let office = def.name.to_lowercase();
            match drawn.first() {
                Some(&h) => {
                    if let Some(l) = self.polities[pi].law_mut(law_id) {
                        l.holder = Some(h);
                    }
                    let words = format!(
                        "The lot fell to {}, of {pool} who put their names in, for the office of \
                         {office} at {name}.",
                        self.name_of(h)
                    );
                    self.chronicle_push(
                        ctx.now,
                        ChronicleKind::LotDrawn,
                        vec![h],
                        Some(settlement),
                        place,
                        f64::from(pool),
                        words,
                    );
                }
                None => {
                    if let Some(l) = self.polities[pi].law_mut(law_id) {
                        l.status = LawStatus::Lapsed;
                    }
                    let words = format!(
                        "Nobody put their name in for the office of {office} at {name}: the lot \
                         drew no one."
                    );
                    self.chronicle_push(
                        ctx.now,
                        ChronicleKind::LawLapsed,
                        Vec::new(),
                        Some(settlement),
                        place,
                        0.0,
                        words,
                    );
                    return;
                }
            }
        }
        let until = day + i64::from(tenure.term_days);
        self.polities[pi].set_term(law_id, crate::polity::Term { until, pool });
    }

    /// For tests: office law `law_id` of polity `pi`, passed, has its term filled.
    pub fn fill_term_for_tests(&mut self, ctx: &mut Ctx, pi: usize, law_id: PermanentId) {
        self.fill_term(ctx, pi, law_id);
    }

    /// Whom `deliberator` would name to hear the cases under forum template `policy` of polity
    /// `pi` (M7b slice BR), its adults `adults`: `Some(Some(holder))` for a forum of one holder,
    /// the adult they regard most, themselves at full regard; `Some(None)` where nobody is named
    /// (a panel, the elders, or a holder a lot draws once the law passes, backlog D); `None` where
    /// nobody may be. A holder held for a term the template does not renew is not named again
    /// at once (backlog D, as a keeper of the store, M7a slice BN).
    fn hearer_nominee(
        &self,
        ctx: &Ctx,
        pi: usize,
        policy: u16,
        deliberator: PermanentId,
        adults: &[(PermanentId, PermanentId)],
    ) -> Option<Option<PermanentId>> {
        let def = ctx.catalog.policies.get(usize::from(policy))?;
        let holder = def
            .forum
            .as_ref()
            .is_some_and(|f| f.seat == crate::forum::ForumSeat::Holder);
        if !holder || def.tenure.is_some_and(|t| t.by_lot) {
            return Some(None);
        }
        let (day, tp) = (ctx.now.day_index(), &ctx.params.ties);
        let barred = self.term_barred(pi, policy, def);
        adults
            .iter()
            .map(|&(c, _)| c)
            .filter(|&c| Some(c) != barred)
            .map(|c| {
                let r = if c == deliberator {
                    1.0
                } else {
                    self.ties.regard(deliberator, c, day, tp).clamp(0.0, 1.0)
                };
                (r, c)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|(_, c)| Some(c))
    }

    /// For tests: whom `deliberator` of settlement `settlement` would name to hear cases under
    /// forum template `policy`, as [`Population::hearer_nominee`] says.
    #[doc(hidden)]
    pub fn hearer_nominee_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        policy: u16,
        deliberator: PermanentId,
    ) -> Option<Option<PermanentId>> {
        let pi = self.polity_of(settlement)?;
        let adults = self.members_of(settlement, ctx.now, ctx.params);
        self.hearer_nominee(ctx, pi, policy, deliberator, &adults)
    }

    /// A law that names someone lapses when they die or leave the settlement: the store they
    /// kept lies unkept again, or the watch they kept is unkept, which is a vacancy the next
    /// review may answer (succession, ADR-0013 §2). Nothing fills it by itself.
    fn lapse_keepers(&mut self, ctx: &mut Ctx) {
        for pi in 0..self.polities.len() {
            let settlement = self.polities[pi].settlement;
            let offices: Vec<(PermanentId, PermanentId, PolicyKind)> = self.polities[pi]
                .laws
                .iter()
                .filter(|l| l.status == LawStatus::InForce)
                .filter_map(|l| Some((l.holder?, l.id, l.kind)))
                .collect();
            for (holder, law, kind) in offices {
                self.lapse_office(ctx, pi, settlement, holder, law, kind);
            }
        }
    }

    /// Law `law` of polity `pi` names `holder` to an office of kind `kind`: it lapses if they no
    /// longer live in the settlement.
    fn lapse_office(
        &mut self,
        ctx: &mut Ctx,
        pi: usize,
        settlement: PermanentId,
        holder: PermanentId,
        law: PermanentId,
        kind: PolicyKind,
    ) {
        {
            let here = self
                .person(holder)
                .and_then(|p| self.household(p.household))
                .is_some_and(|x| self.polities[pi].holds(x.settlement));
            // An office held for a term lapses at its end (M7a slice BN).
            let term_ended = self.polities[pi]
                .term_of(law)
                .is_some_and(|t| ctx.now.day_index() >= t.until);
            if here && !term_ended {
                return;
            }
            // A plan whose keeper is gone stays in force with nobody to give its parcels (M8c
            // slice CU): the office lies vacant until a later version names another.
            if kind == PolicyKind::Plan {
                if let Some(l) = self.polities[pi].law_mut(law) {
                    l.holder = None;
                }
                return;
            }
            if kind == PolicyKind::KeepStore {
                let sheltered = self.polity_sheltered(pi);
                self.polities[pi].settle_stores(ctx.now, &ctx.catalog.goods, sheltered);
            }
            if let Some(l) = self.polities[pi].law_mut(law) {
                l.status = LawStatus::Lapsed;
            }
            let why = match self.records.get(&holder) {
                _ if here && term_ended => "their term ended",
                Some(r) if r.died.is_some() => "they died",
                Some(r) if r.left.is_some() => "they left the valley",
                _ => "they no longer live there",
            };
            let (place, name) = ctx
                .land
                .settlements
                .iter()
                .find(|s| s.id == settlement)
                .map_or((None, String::new()), |s| {
                    (Some(s.hearth_m), s.name.clone())
                });
            let office = match kind {
                PolicyKind::KeepWatch => "keeps watch",
                PolicyKind::LightStreets => "lights the streets",
                PolicyKind::KeepSchool => "keeps the school",
                PolicyKind::KeepRegister => "keeps the register of the sick",
                PolicyKind::HearCases => "hears cases",
                PolicyKind::Mint => "strikes coin",
                _ => "keeps the common store",
            };
            let words = format!(
                "{} no longer {office} at {name}: {why}.",
                self.name_of(holder)
            );
            self.chronicle_push(
                ctx.now,
                ChronicleKind::LawLapsed,
                vec![holder],
                Some(settlement),
                place,
                0.0,
                words,
            );
        }
    }

    /// The adults living in any settlement polity `pi` holds, with their households, in id order:
    /// its members (ADR-0023 §9: membership is residence in any of them).
    pub(super) fn members_of_polity(
        &self,
        pi: usize,
        now: SimTime,
        params: &PeopleParams,
    ) -> Vec<(PermanentId, PermanentId)> {
        let polity = &self.polities[pi];
        let mut out: Vec<(PermanentId, PermanentId)> = self
            .people
            .iter()
            .filter(|(_, p)| p.age_years(now) >= params.family.independent_age)
            .filter(|(_, p)| {
                self.household(p.household)
                    .is_some_and(|x| polity.holds(x.settlement))
            })
            .map(|(_, p)| (p.id, p.household))
            .collect();
        out.sort_unstable();
        out
    }

    /// The adults living in settlement `settlement`, with their households, in id order: the
    /// gathering's members where a polity holds one settlement (ADR-0013 §1: membership is
    /// residence).
    pub(super) fn members_of(
        &self,
        settlement: PermanentId,
        now: SimTime,
        params: &PeopleParams,
    ) -> Vec<(PermanentId, PermanentId)> {
        let mut out: Vec<(PermanentId, PermanentId)> = self
            .people
            .iter()
            .filter(|(_, p)| p.age_years(now) >= params.family.independent_age)
            .filter(|(_, p)| {
                self.household(p.household)
                    .is_some_and(|x| x.settlement == Some(settlement))
            })
            .map(|(_, p)| (p.id, p.household))
            .collect();
        out.sort_unstable();
        out
    }

    /// Of `adults` (adults and their households, in id order), those a body of membership `m`
    /// admits (M4c slice AF): all of them; each household's elder; or the adults of households
    /// holding a field among `fields`.
    pub(super) fn admitted(
        &self,
        m: Membership,
        adults: &[(PermanentId, PermanentId)],
        fields: &[civ_land::fields::Field],
        now: SimTime,
        params: &PeopleParams,
    ) -> Vec<(PermanentId, PermanentId)> {
        match m {
            Membership::Adults => adults.to_vec(),
            Membership::Elders => adults
                .iter()
                .copied()
                .filter(|&(p, h)| self.elder_of(h, now, params) == Some(p))
                .collect(),
            Membership::Landholders => {
                let mut holding: Vec<PermanentId> =
                    fields.iter().filter_map(|f| f.holder.household()).collect();
                holding.sort_unstable();
                holding.dedup();
                adults
                    .iter()
                    .copied()
                    .filter(|(_, h)| holding.binary_search(h).is_ok())
                    .collect()
            }
            // Those of them who keep a watch (M4c slice AI): a watcher keeps it where they live.
            Membership::Watch => adults
                .iter()
                .copied()
                .filter(|&(p, _)| self.keeps_a_watch(p))
                .collect(),
            // Those of them who hold a council seat (M7a slice BO): one sits where they live.
            Membership::Seats => self.sitting(adults),
            // Members of organizations it recognizes, or grants a privilege (M7c slice BZ).
            Membership::Organized | Membership::Privileged => adults
                .iter()
                .copied()
                .filter(|&(_, h)| self.closed_member(m, h))
                .collect(),
        }
    }

    /// The members of polity `pi`'s body now, with their households, in id order (ADR-0013 §2;
    /// M4c slice AF): the adults it admits under its custom.
    pub fn body_members(
        &self,
        fields: &[civ_land::fields::Field],
        pi: usize,
        now: SimTime,
        params: &PeopleParams,
    ) -> Vec<(PermanentId, PermanentId)> {
        let adults = self.members_of_polity(pi, now, params);
        self.admitted(self.polities[pi].body.members, &adults, fields, now, params)
    }

    /// Whether adult `person` of household `hh` belongs to polity `pi`'s body (M4c slice AF).
    fn admits(
        &self,
        fields: &[civ_land::fields::Field],
        pi: usize,
        person: PermanentId,
        hh: PermanentId,
        now: SimTime,
        params: &PeopleParams,
    ) -> bool {
        match self.polities[pi].body.members {
            Membership::Adults => true,
            Membership::Elders => self.elder_of(hh, now, params) == Some(person),
            Membership::Landholders => fields.iter().any(|f| f.holder.household() == Some(hh)),
            Membership::Watch => self.keeps_a_watch(person),
            Membership::Seats => self.sits(person),
            m @ (Membership::Organized | Membership::Privileged) => self.closed_member(m, hh),
        }
    }

    /// Whether `person` keeps a watch by a law in force (M4c slice AI).
    pub(super) fn keeps_a_watch(&self, person: PermanentId) -> bool {
        self.polities
            .iter()
            .any(|p| p.watchers().any(|(h, _)| h == person))
    }

    /// What household `household` expects of its coming year: the food it holds, an ordinary
    /// harvest of its fields as their records say (less the seed), and a year's need.
    pub(super) fn outlook(&self, ctx: &Ctx, household: PermanentId) -> Option<Outlook> {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let x = self.household(household)?;
        let need_day = x.members.len() as f64 * params.household.daily_kcal_per_person;
        // Its food, with what it left with keepers (M10d slice EG): that is its own too; where the
        // receipt was written as notes, the food the notes it holds are redeemed in (slice EH).
        let kept: f64 = self
            .kept
            .iter()
            .filter(|k| k.depositor == household && !k.noted)
            .map(|k| stock_kcal(&k.stores, goods))
            .sum::<f64>()
            + self.notes.purse(household).map_or(0.0, |p| {
                p.counts
                    .iter()
                    .filter_map(|&(i, n)| {
                        let c = self.notes.seen(i)?;
                        let g = goods.get(usize::from(c.good))?;
                        Some(n * f64::from(c.kg) * g.kcal_per_kg)
                    })
                    .sum()
            });
        let held = stock_kcal(&stores_now(x, now, params, goods), goods) + kept;
        let harvest = ctx.catalog.crops.get(params.farm.crop).map_or(0.0, |crop| {
            let fields = || self.fields_of(ctx.land, household);
            let area: f64 = fields().map(Field::area_ha).sum();
            if area <= 0.0 {
                return 0.0;
            }
            let per_ha = farm::expected_yield_kg_ha(fields(), crop, now.day_index());
            let kcal = goods.get(crop.good).map_or(0.0, |g| g.kcal_per_kg);
            (per_ha - crop.seed_kg_per_ha).max(0.0) * area * kcal
        });
        Some(Outlook {
            held,
            harvest,
            year_need: need_day * 365.0,
        })
    }

    /// What settlement `settlement`'s people believe of their years: lean years are those its
    /// food ran short in (the chronicle's), over the years since it was founded, with the prior;
    /// its households' ordinary harvest is the mean of `outlooks`.
    fn belief(&self, ctx: &Ctx, settlement: PermanentId, outlooks: &[Outlook]) -> Belief {
        let mut lean: Vec<i32> = self
            .chronicle
            .iter()
            .filter(|e| e.kind == ChronicleKind::FoodRanShort && e.settlement == Some(settlement))
            .map(|e| civ_land::calendar_year(e.at.day_index()))
            .collect();
        lean.dedup();
        let founded = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == settlement)
            .map_or(ctx.now, |s| s.founded);
        let years = (ctx.now.day_index() - founded.day_index()).max(0) as f64 / 365.0;
        let mean_harvest = if outlooks.is_empty() {
            0.0
        } else {
            outlooks.iter().map(|o| o.harvest).sum::<f64>() / outlooks.len() as f64
        };
        Belief {
            p_lean: crate::polity::p_lean(lean.len() as f64, years, &ctx.params.polity),
            mean_harvest,
        }
    }

    /// Whether household `household`'s food will not see it through to its next harvest: the
    /// shortfall against the outlook that reaches its people (ADR-0013 §5).
    fn pressed(&self, ctx: &Ctx, household: PermanentId) -> bool {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(x) = self.household(household) else {
            return false;
        };
        let need = x.members.len() as f64 * params.household.daily_kcal_per_person;
        let days = stock_kcal(&stores_now(x, now, params, goods), goods) / need.max(1.0);
        let to_harvest = ctx.catalog.crops.get(params.farm.crop).map_or(0.0, |crop| {
            farm::days_to_harvest(crop, self.fields_of(ctx.land, household), now.day_index())
        });
        days < to_harvest || days < params.household.short_food_days
    }

    /// Whether settlement `settlement`'s food is short now or ran short within the last year: a
    /// lean year, as its people have seen it (the chronicle's, ADR-0013 §5).
    pub(super) fn lean_lately(&self, ctx: &Ctx, settlement: PermanentId) -> bool {
        let short_now = ctx
            .land
            .settlements
            .iter()
            .any(|s| s.id == settlement && s.food_short);
        let since = ctx.now.day_index() - 365;
        short_now
            || self.chronicle.iter().rev().any(|e| {
                e.kind == ChronicleKind::FoodRanShort
                    && e.settlement == Some(settlement)
                    && e.at.day_index() >= since
            })
    }

    /// The issues settlement `settlement` faces now (research 09-05 §1.1): its food ran short
    /// within the last year, or a household's food will not last until its next harvest
    /// (`pressed`); its common store holds food nobody keeps under a roof (`unkept`); a household
    /// found food taken from its store within the last year (`takings`); and its people saw
    /// people of another settlement working places theirs work, unclaimed (`outsiders`, M5c
    /// slice AT); a household's people saw their own sick lately (`sickness`), and someone holds
    /// that a source it does not close sickens (`suspected`), and its households walk far enough
    /// for water that a well dug together would repay its work (`water_far`, M6a slice BA, step
    /// four).
    #[allow(clippy::too_many_arguments)]
    fn issues(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        pressed: bool,
        unkept: bool,
        takings: bool,
        founding: bool,
        outsiders: bool,
        fords: bool,
        sickness: bool,
        suspected: bool,
        water_far: bool,
        flooded: bool,
        bank_worn: bool,
        burned: bool,
        gave_way: bool,
        raided: bool,
    ) -> Vec<IssueKind> {
        let mut out = Vec::new();
        if self.lean_lately(ctx, settlement) || pressed {
            out.push(IssueKind::FoodShort);
        }
        if unkept {
            out.push(IssueKind::StoreUnkept);
        }
        if takings {
            out.push(IssueKind::Takings);
        }
        if founding {
            out.push(IssueKind::Founding);
        }
        if outsiders {
            out.push(IssueKind::Outsiders);
        }
        if fords {
            out.push(IssueKind::Fords);
        }
        if sickness {
            out.push(IssueKind::Sickness);
        }
        if suspected {
            out.push(IssueKind::SourceSuspected);
        }
        if water_far {
            out.push(IssueKind::WaterFar);
        }
        if flooded {
            out.push(IssueKind::Flooded);
        }
        if bank_worn {
            out.push(IssueKind::BankWorn);
        }
        if burned {
            out.push(IssueKind::Burned);
        }
        if gave_way {
            out.push(IssueKind::GaveWay);
        }
        if raided {
            out.push(IssueKind::Raided);
        }
        out
    }

    /// Whether household `household`'s people saw one of their own lie sick lately (M6a slice
    /// BA): a member holds the news of its own sickness.
    fn sick_at_home(&self, household: PermanentId) -> bool {
        let Some(x) = self.household(household) else {
            return false;
        };
        x.members.iter().any(|&m| {
            self.word.heard_by(m).iter().any(|h| {
                self.word.claim(h.claim).is_some_and(|c| {
                    c.kind == crate::word::ClaimKind::Sickness && c.subject == Some(household)
                })
            })
        })
    }

    /// The adults among `adults` who hold that a source of water sickens which polity `pi` does
    /// not close now, and the cells of those sources, each in order (M6a slice BA, step four).
    fn suspecting(
        &self,
        pi: usize,
        adults: &[(PermanentId, PermanentId)],
    ) -> (Vec<PermanentId>, Vec<u32>) {
        if self.word.suspicions.is_empty() {
            return (Vec::new(), Vec::new());
        }
        let closed = self.polities[pi].closed_now();
        let (mut who, mut cells) = (Vec::new(), Vec::new());
        for &(a, _) in adults {
            for s in self.word.suspicions_of(a) {
                if let crate::uses::Place::Source(cell) = s.source
                    && closed.binary_search_by_key(&s.source, |c| c.0).is_err()
                {
                    who.push(a);
                    cells.push(cell);
                }
            }
        }
        who.sort_unstable();
        who.dedup();
        cells.sort_unstable();
        cells.dedup();
        (who, cells)
    }

    /// The closings of sources of water polity `pi` has in force whose source nobody of its
    /// households holds sickens any longer, from their own tally (backlog D; ADR-0021 §7): each
    /// closing law with its source's cell, in cell order.
    fn unsuspected_closings(&self, pi: usize) -> Vec<(PermanentId, u32)> {
        let polity = &self.polities[pi];
        if polity.closed.is_empty() {
            return Vec::new();
        }
        let suspected: Vec<crate::uses::Place> = self
            .word
            .suspicions
            .iter()
            .filter(|s| {
                self.person(s.holder)
                    .and_then(|p| self.household(p.household))
                    .is_some_and(|x| polity.holds(x.settlement))
            })
            .map(|s| s.source)
            .collect();
        polity
            .closed_now()
            .into_iter()
            .filter_map(|(place, law)| match place {
                crate::uses::Place::Source(cell) if !suspected.contains(&place) => {
                    Some((law, cell))
                }
                _ => None,
            })
            .collect()
    }

    /// The closings polity `pi` has in force whose source nobody of it suspects any longer, each
    /// law with its source's cell: for tests.
    #[doc(hidden)]
    pub fn unsuspected_closings_for_tests(&self, pi: usize) -> Vec<(PermanentId, u32)> {
        self.unsuspected_closings(pi)
    }

    /// When polity `pi`'s custom was taken from the gathering, while its new body is founding
    /// (M4c slice AI, step two): within `founding_days` of a version seized rather than amended.
    pub(super) fn founding_since(&self, ctx: &Ctx, pi: usize) -> Option<SimTime> {
        let v = self.polities[pi].versions.last()?;
        v.seized_by?;
        let days = ctx.now.day_index() - v.since.day_index();
        (days < i64::from(ctx.params.polity.founding_days)).then_some(v.since)
    }

    /// The laws of polity `pi` the custom that was taken on `since` made and its new body has not
    /// yet weighed (M4c slice AI, step two): in force, decided before then, and neither an
    /// amendment nor a store that levies nothing already; none put to the new body to end it.
    fn inherited(&self, pi: usize, since: SimTime) -> Vec<&Law> {
        let laws = &self.polities[pi].laws;
        laws.iter()
            .filter(|l| l.status == LawStatus::InForce && l.decided.is_none_or(|t| t < since))
            .filter(|l| !matches!(l.kind, PolicyKind::AmendBody | PolicyKind::Repeal))
            .filter(|l| l.kind != PolicyKind::CommonStore || l.levy_share > 0.0)
            .filter(|l| {
                !laws
                    .iter()
                    .any(|x| x.ends == Some(l.id) && x.issue == IssueKind::Founding)
            })
            .collect()
    }

    /// Food polity `pi`'s store would keep over a year under a roof rather than in the open, kcal.
    fn roof_saves(&self, ctx: &Ctx, pi: usize) -> f64 {
        let goods = &ctx.catalog.goods;
        let left = |half: f64| {
            if half > 0.0 {
                0.5f64.powf(365.0 / half)
            } else {
                1.0
            }
        };
        self.polities[pi]
            .stores
            .iter()
            .zip(goods)
            .filter(|(_, g)| g.purpose == GoodUse::Food && !g.kept_back())
            .map(|(kg, g)| {
                let roofed = if g.sheltered_half_life_days > 0.0 {
                    g.sheltered_half_life_days
                } else {
                    g.half_life_days
                };
                kg.max(0.0) * g.kcal_per_kg * (left(roofed) - left(g.half_life_days)).max(0.0)
            })
            .sum()
    }

    /// Whether polity `pi`'s store is kept under a roof now: its keeper's household is under one.
    pub(crate) fn polity_sheltered(&self, pi: usize) -> bool {
        // Under the roof of a storehouse it raised (M8d slice DC).
        self.polities[pi].storehouse.is_some()
            || self.polities[pi]
                .keeper()
                .and_then(|(k, _)| self.person(k))
                .and_then(|p| self.household(p.household))
                .is_some_and(|x| x.sheltered)
    }

    /// What the households `households` of polity `pi`'s settlement expect, to forecast what a
    /// move would bring each (ADR-0013 §5): their outlooks, the settlement's belief about its
    /// years, what a roof over the store would keep each, what each knows of takings in the last
    /// year (M4b slice AB), and how many grown members each has among `adults`.
    pub(super) fn forecasts(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
        adults: &[(PermanentId, PermanentId)],
    ) -> Forecasts {
        let settlement = self.polities[pi].settlement;
        let sites = self.public_sites(ctx, settlement, households);
        let well = self.public_well(ctx, settlement, households);
        let bank = self.public_bank(ctx, settlement, households);
        let mut fc = self.forecasts_with(ctx, pi, households, adults, sites, well, bank);
        self.with_enclosure(ctx, &mut fc, settlement, households);
        let way = self.public_way(ctx, settlement, households);
        self.with_way(ctx, &mut fc, way, households);
        let line = self.public_line(ctx, settlement, households);
        self.with_line(ctx, &mut fc, line, households);
        let current = self.public_current(ctx, settlement, households);
        self.with_current(ctx, &mut fc, current, households);
        let sewer = self.public_sewer(ctx, settlement, households);
        self.with_sewer(ctx, &mut fc, sewer, households);
        let raises = self.public_raises(ctx, pi, households);
        self.with_raises(ctx, &mut fc, raises, households);
        fc
    }

    /// Adds to forecasts `fc` the line `line` the settlement's people could lay together from a
    /// pit (M10b slice DX, third part), with what an hour of each household's work brings it if
    /// it was not reckoned already.
    fn with_line(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        line: Option<super::way_works::PublicWay>,
        households: &[PermanentId],
    ) {
        if line.is_some() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
        fc.line = line;
    }

    /// Adds to forecasts `fc` the line of current `current` the settlement's people could string
    /// together (M11a, eighth part), with what an hour of each household's work brings it if it
    /// was not reckoned already.
    fn with_current(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        current: Option<(PermanentId, super::way_works::PublicWay)>,
        households: &[PermanentId],
    ) {
        if current.is_some() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
        fc.current = current;
    }

    /// Adds to forecasts `fc` the sewer `sewer` the settlement's people could lay together
    /// (ADR-0041 §3), with what an hour of each household's work brings it if it was not reckoned
    /// already.
    fn with_sewer(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        sewer: Option<super::way_works::PublicWay>,
        households: &[PermanentId],
    ) {
        if sewer.is_some() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
        fc.sewer = sewer;
    }

    /// Adds to forecasts `fc` the passing place `way` the settlement's people could clear
    /// together (M8b slice CQ, third part), with what an hour of each household's work brings it
    /// if it was not reckoned already.
    fn with_way(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        way: Option<super::way_works::PublicWay>,
        households: &[PermanentId],
    ) {
        fc.way = way;
        if fc.way.is_some() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
    }

    /// Adds to forecasts `fc` the buildings `raises` the settlement's people could raise together
    /// (M8d slice DC), with what an hour of each household's work brings it if it was not
    /// reckoned already.
    fn with_raises(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        raises: Vec<super::raising::PublicRaise>,
        households: &[PermanentId],
    ) {
        fc.raises = raises;
        if !fc.raises.is_empty() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
    }

    /// Adds to forecasts `fc` the plans `plans` a sponsor could put forward (M8c slice CT, second
    /// part), with what an hour of each household's work brings it if it was not reckoned
    /// already.
    fn with_plans(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        plans: Vec<super::plans::PublicPlan>,
        households: &[PermanentId],
    ) {
        fc.plans = plans;
        if !fc.plans.is_empty() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
    }

    /// Adds to forecasts `fc` the palisade settlement `settlement`'s people could raise round
    /// their hearth (M6c slice BK), with what an hour of each household's work brings it if it
    /// was not reckoned already.
    fn with_enclosure(
        &self,
        ctx: &Ctx,
        fc: &mut Forecasts,
        settlement: PermanentId,
        households: &[PermanentId],
    ) {
        fc.enclosure = self.public_enclosure(ctx, settlement, households);
        if fc.enclosure.is_some() && fc.hour_kcal.is_empty() {
            fc.hour_kcal = households
                .iter()
                .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                .collect();
        }
    }

    /// [`Population::forecasts`], with the crossing sites already found.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn forecasts_with(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
        adults: &[(PermanentId, PermanentId)],
        sites: Vec<super::crossings::PublicSite>,
        well: Option<super::wells::PublicWell>,
        bank: Option<super::levees::PublicBank>,
    ) -> Forecasts {
        let outlooks: Vec<(PermanentId, Outlook)> = households
            .iter()
            .filter_map(|&h| Some((h, self.outlook(ctx, h)?)))
            .collect();
        let just: Vec<Outlook> = outlooks.iter().map(|o| o.1).collect();
        let belief = self.belief(ctx, self.polities[pi].settlement, &just);
        let kept = self.roof_saves(ctx, pi) / outlooks.len().max(1) as f64;
        let takings = households
            .iter()
            .map(|&h| (h, self.takings_known(h, ctx.now, ctx.params)))
            .collect();
        let mut grown: BTreeMap<PermanentId, u32> = BTreeMap::new();
        for &(_, h) in adults {
            *grown.entry(h).or_default() += 1;
        }
        let watchers = self.polities[pi]
            .watchers()
            .map(|(h, l)| (h, l.id))
            .collect();
        let places = self.unclaimed_outsider_places(ctx, pi, households);
        let claim = households
            .iter()
            .map(|&h| {
                let take = self.outsiders_take(ctx, h, &places);
                (h, take * ctx.params.polity.claim_keeps)
            })
            .collect();
        let closures = self.closure_forecasts(ctx, pi, households, adults);
        // A mint's forecast (M7d slice CE2b): what each template would save weighing, and what
        // striking would ask of its keeper.
        let mints: Vec<(u16, f64, f64, f64)> = ctx
            .catalog
            .policies
            .iter()
            .enumerate()
            .filter_map(|(k, d)| {
                let m = d.mint?;
                let r = ctx.catalog.recipes.get(m.recipe)?;
                let per = r.inputs.first()?.1;
                let strike_h = if per > 0.0 { r.unit_h / per } else { 0.0 };
                let pieces = if m.metal_kg() > 0.0 {
                    (1.0 - f64::from(m.fee)) / m.metal_kg()
                } else {
                    0.0
                };
                Some((k as u16, Self::weighing_saved_h(ctx, &m), strike_h, pieces))
            })
            .collect();
        let weighed = if mints.is_empty() {
            Vec::new()
        } else {
            self.weighed_kg_year(ctx, households)
        };
        let weighing = weighed.iter().any(|w| w.1 > 0.0);
        let count_piece_h = if weighing {
            self.count_piece_worths(ctx, households, &mints)
        } else {
            Vec::new()
        };
        let worn = self.worn_bank(ctx, pi, households.len());
        let rules = self.rule_forecasts(ctx, pi, households);
        let stubble = self.stubble_forecasts(ctx, households);
        // The record is read only where the stubble law weighs at all.
        let stubble_findings = if stubble.is_empty() {
            super::stubble::STUBBLE_FINDINGS_A_YEAR
        } else {
            self.stubble_findings_a_year(pi)
        };
        Forecasts {
            outlooks,
            belief,
            kept,
            takings,
            grown,
            watchers,
            claim,
            closures,
            hour_kcal: if sites.is_empty()
                && well.is_none()
                && bank.is_none()
                && worn.is_none()
                && !weighing
            {
                Vec::new()
            } else {
                households
                    .iter()
                    .filter_map(|&h| Some((h, self.hour_kcal(ctx, self.household(h)?))))
                    .collect()
            },
            sites,
            well,
            bank,
            worn,
            way: None,
            line: None,
            current: None,
            sewer: None,
            raises: Vec::new(),
            plans: Vec::new(),
            enclosure: None,
            rules,
            band_load: {
                let density = ctx
                    .catalog
                    .goods
                    .iter()
                    .filter(|g| g.purpose == GoodUse::Food && !g.kept_back())
                    .map(|g| g.kcal_per_kg)
                    .fold(0.0, f64::max);
                ctx.params.household.carry_kg * density * ctx.params.bands.food_prior
            },
            annex_share: self.held_by(pi).and_then(|(_, qi)| qi).map_or(0.0, |qi| {
                let kcal: f64 = self.polities[qi]
                    .stores
                    .iter()
                    .zip(&ctx.catalog.goods)
                    .map(|(kg, g)| kg * g.kcal_per_kg)
                    .sum();
                let theirs = self
                    .households
                    .iter()
                    .filter(|(_, x)| self.polities[qi].holds(x.settlement) && !x.members.is_empty())
                    .count();
                kcal / (households.len() + theirs).max(1) as f64
            }),
            forum_cases: self.forum_cases(ctx, pi),
            forum_terms: {
                let polity = &self.polities[pi];
                let day = ctx.now.day_index();
                let mut left: Vec<(PermanentId, f64)> = polity
                    .laws
                    .iter()
                    .filter(|l| l.kind == PolicyKind::HearCases && l.status == LawStatus::InForce)
                    .filter_map(|l| Some((l.id, (polity.term_of(l.id)?.until - day).max(0) as f64)))
                    .collect();
                left.sort_unstable_by_key(|x| x.0);
                (f64::from(ctx.params.crime.remember_days.max(1)), left)
            },
            sit_pools: if ctx
                .catalog
                .policies
                .iter()
                .any(|d| d.kind == PolicyKind::HearCases)
            {
                let members = self.body_members(&ctx.land.fields, pi, ctx.now, ctx.params);
                let adults = self.members_of_polity(pi, ctx.now, ctx.params);
                let elders = self.admitted(
                    crate::polity::Membership::Elders,
                    &adults,
                    &ctx.land.fields,
                    ctx.now,
                    ctx.params,
                );
                // Decided at the midnight after the evening it met.
                let since = ctx.now.day_index() - i64::from(ctx.params.crime.remember_days) - 1;
                let mut at_gatherings: Vec<(PermanentId, i64)> = self.polities[pi]
                    .laws
                    .iter()
                    .filter_map(|l| Some((l, l.decided?.day_index() - 1)))
                    .filter(|&(_, n)| n >= since)
                    .flat_map(|(l, n)| l.stances.iter().map(move |r| (r.person, n)))
                    .collect();
                at_gatherings.sort_unstable();
                at_gatherings.dedup();
                SitPools {
                    members,
                    elders,
                    adults,
                    at_gatherings,
                }
            } else {
                SitPools::default()
            },
            trade: self.trade_forecast(ctx, pi, households),
            debts: self.debt_stakes(ctx, households, false),
            bearers: self.debt_stakes(ctx, households, true),
            store_food: (
                stock_kcal(&self.polities[pi].stores, &ctx.catalog.goods),
                households.len(),
            ),
            weighed,
            mints,
            count_piece_h,
            pay: self.pay_forecasts(ctx, pi, households),
            store_notes: self.store_notes_forecasts(ctx, pi, households),
            suspend: self.suspend_stakes(ctx, pi, households),
            tender: self.tender_stakes(ctx, pi, households),
            counterfeits: self.counterfeit_stakes(ctx, pi, households),
            schooling: self.schooling(ctx, households, adults),
            licences: self.licence_forecasts(ctx, households),
            keep_apart: self.keep_apart_forecasts(ctx, households, adults),
            registers: self.register_forecasts(ctx, households),
            middens: self.middens_forecasts(ctx, households),
            tips: self.tips_forecasts(ctx, households),
            rounds: self.rounds_forecasts(ctx, households),
            covers: self.cover_forecasts(ctx, pi, households),
            stubble,
            stubble_findings,
            adults: {
                let mut a = adults.to_vec();
                a.sort_unstable();
                a
            },
        }
    }

    /// The cases polity `pi`'s gathering or forum heard within memory (M7b slices BR, BS), when
    /// its content offers a forum.
    fn forum_cases(&self, ctx: &Ctx, pi: usize) -> Vec<ForumCase> {
        if !ctx
            .catalog
            .policies
            .iter()
            .any(|d| d.kind == PolicyKind::HearCases)
        {
            return Vec::new();
        }
        let since = ctx.now.day_index() - i64::from(ctx.params.crime.remember_days);
        let polity = &self.polities[pi];
        self.order
            .cases
            .iter()
            .filter(|c| polity.holds(Some(c.settlement)))
            .filter(|c| c.heard.is_some_and(|t| t.day_index() >= since))
            .filter(|c| {
                matches!(
                    c.stage,
                    crate::crime::CaseStage::Found
                        | crate::crime::CaseStage::NotFound
                        | crate::crime::CaseStage::Unheard
                )
            })
            .map(|c| ForumCase {
                gathered: c.forum.is_none(),
                by: c.forum,
                alone: c.forum.is_some_and(|f| {
                    polity
                        .laws
                        .iter()
                        .find(|l| l.id == f)
                        .and_then(|l| ctx.catalog.policies.get(usize::from(l.policy)))
                        .and_then(|d| d.forum.as_ref())
                        .is_some_and(|d| d.seat == crate::forum::ForumSeat::Holder)
                }),
                accuser: c.accuser,
                accused: c.accused_household,
                kcal: f64::from(c.kcal),
                found: c.stage == crate::crime::CaseStage::Found,
                stances: c
                    .stances
                    .iter()
                    .map(|r| (r.person, r.household, r.stance))
                    .collect(),
                kind: polity.laws.iter().find(|l| l.id == c.law).map(|l| l.kind),
                night: c.opened + 1,
                // Heard at the midnight after the evening it sat.
                heard_night: c.heard.map_or(c.opened, |t| t.day_index() - 1),
            })
            .collect()
    }

    /// What closing each source of water an adult among `adults` holds sickens, and polity `pi`
    /// does not close now, would bring each of households `households` (M6a slice BA, step four;
    /// ADR-0021 §7), by source cell and then household, over the days a tally speaks of (the
    /// days sickness stays news). Only a household whose people would draw there, their
    /// suspicions aside, and that knows somewhere else to draw, is touched: its people walk to
    /// that other source for every load, each hour worth the food an hour of its work brings
    /// (research 11-07 §2.3, as for a crossing); against that, its people's own tally of the
    /// source (how much likelier a household drawing there was to have sickness lately than one
    /// drawing elsewhere) times what a case costs it, `case_days` and its believed share of a
    /// death at `w_death` days of work, each day of work its hours at that worth. Who suspects
    /// nothing believes nothing avoided.
    fn closure_forecasts(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
        adults: &[(PermanentId, PermanentId)],
    ) -> Vec<(u32, Vec<ClosureForecast>)> {
        // And the sources of closings nobody suspects any longer, whose end is weighed as their
        // closing was, turned about (backlog D).
        let (_, mut cells) = self.suspecting(pi, adults);
        cells.extend(self.unsuspected_closings(pi).into_iter().map(|c| c.1));
        cells.sort_unstable();
        cells.dedup();
        if cells.is_empty() {
            return Vec::new();
        }
        let params = ctx.params;
        let sp = &params.suspicion;
        let window = f64::from(params.word.sickness_days.max(1));
        let carry = params.household.carry_water_l.max(1e-9);
        let case_days = sp.case_days + sp.case_death_share * sp.w_death;
        let trip = |o: &WaterOption| 2.0 * o.walk_min + o.lift_min;
        // Where each household would draw, its people's suspicions aside.
        let draws: Vec<(PermanentId, &Household, Option<&HomeField>, WaterOption)> = households
            .iter()
            .filter_map(|&h| {
                let x = self.household(h)?;
                let key = x
                    .settlement
                    .filter(|s| self.homes.contains_key(s))
                    .unwrap_or(x.id);
                let home = self.homes.get(&key);
                let o = self.water_source_among(ctx, home, Some((x, false)), None, &|_| false)?;
                Some((h, x, home, o))
            })
            .collect();
        cells
            .into_iter()
            .map(|cell| {
                let source = crate::uses::Place::Source(cell);
                let of = draws
                    .iter()
                    .filter(|d| d.3.cell == cell)
                    .filter_map(|&(h, x, home, o)| {
                        let other =
                            self.water_source_among(ctx, home, Some((x, false)), None, &|c| {
                                c == cell
                            })?;
                        let kcal = self.hour_kcal(ctx, x);
                        let loads = x.members.len() as f64 * x.water_use(&params.household) / carry;
                        let walked = (trip(&other) - trip(&o)).max(0.0) / 60.0 * loads * window;
                        let believed = x
                            .members
                            .iter()
                            .flat_map(|&m| self.word.suspicions_of(m))
                            .filter(|s| s.source == source)
                            .map(|s| {
                                let c = s.counts;
                                let at = f64::from(c.sick_at) / f64::from(c.at.max(1));
                                let rest =
                                    f64::from(c.sick_elsewhere) / f64::from(c.elsewhere.max(1));
                                (at - rest).max(0.0)
                            })
                            .fold(0.0, f64::max);
                        let avoided = believed * case_days * params.farm.work_hours_per_day * kcal;
                        Some((h, avoided, walked * kcal))
                    })
                    .collect();
                (cell, of)
            })
            .collect()
    }

    /// A closing of a source of water (M6a slice BA, step four), in words that name the source
    /// as its people know it: "the closing of Wren's household's well: nobody may draw there",
    /// and an end to one likewise (backlog D). None for any other law, or one whose source is
    /// not recorded.
    pub(super) fn closing_words(&self, ctx: &Ctx, pi: usize, law: &Law) -> Option<String> {
        // An end to a closing names its source too (backlog D): "an end to the closing of Wren's
        // household's well: people may draw there again".
        if law.kind == PolicyKind::Repeal {
            let ended = self.polities[pi]
                .laws
                .iter()
                .find(|l| Some(l.id) == law.ends)?;
            if ended.kind != PolicyKind::CloseSource {
                return None;
            }
            let source = self.polities[pi].closure_of(ended.id)?;
            return Some(format!(
                "an end to the closing of {}: people may draw there again",
                self.source_words(ctx, source)
            ));
        }
        if law.kind != PolicyKind::CloseSource {
            return None;
        }
        let source = self.polities[pi].closure_of(law.id)?;
        Some(format!(
            "the closing of {}: nobody may draw there",
            self.source_words(ctx, source)
        ))
    }

    /// The sources of water closings in force where household `hh` lives name that `person`
    /// keeps (M6a slice BA, step four): those they know of, as a curfew's keeping is weighed
    /// (research 09-06 §1.5: the norms they hold that the gathering binds, where they stood on it
    /// and their regard for its sponsor), when that weighs above nothing. In place order.
    pub(crate) fn closures_kept(
        &self,
        ctx: &Ctx,
        person: PermanentId,
        hh: &Household,
    ) -> Vec<crate::uses::Place> {
        let Some(pi) = hh.settlement.and_then(|s| self.polity_of(s)) else {
            return Vec::new();
        };
        let polity = &self.polities[pi];
        if polity.closed.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (place, law) in polity.closed_now() {
            let Some(l) = polity.laws.iter().find(|l| l.id == law) else {
                continue;
            };
            if !l.knows(person) {
                continue;
            }
            let stance = l
                .stances
                .iter()
                .find(|r| r.person == person)
                .map_or(0.0, |r| r.stance.sign());
            let regard = self
                .ties
                .regard(person, l.sponsor, ctx.now.day_index(), &ctx.params.ties);
            let norm = self.norm_points(ctx, person);
            if crate::polity::comply_points(norm, stance, regard, 0.0, &ctx.params.polity) > 0.0 {
                out.push(place);
            }
        }
        out
    }

    /// `person` of household `household` drew water at `cell`: if a closing in force where they
    /// live names it, they broke it, knowing of it or not (M6a slice BA, step four).
    pub(super) fn drew_at(&mut self, person: PermanentId, household: PermanentId, cell: u32) {
        let Some(pi) = self
            .household(household)
            .and_then(|x| x.settlement)
            .and_then(|s| self.polity_of(s))
        else {
            return;
        };
        if self.polities[pi].closed.is_empty() {
            return;
        }
        let source = crate::uses::Place::Source(cell);
        let Some(law) = self.polities[pi]
            .closed_now()
            .into_iter()
            .find(|c| c.0 == source)
            .map(|c| c.1)
        else {
            return;
        };
        if let Some(l) = self.polities[pi].law_mut(law) {
            if l.knows(person) {
                l.compliance.broken += 1;
            } else {
                l.compliance.broken_unaware += 1;
            }
        }
    }

    /// Whether polity `pi` faces cases waiting (M7b slice BR, ADR-0025 §1): what a forum answers.
    /// A case one of its households brought went unheard, or was not found, within memory; or a
    /// grievance against the forum in force is unresolved. While a forum is in force, only a case
    /// decided since it came into force counts: one the gathering left before it was answered by
    /// enacting it, and no forum in its place would hear it again. Before, such a case kept the
    /// issue open for all its memory, and every other forum a template offers was put forward in
    /// place of the one in force week after week (homelab run 64, notables' gate: 38 laws passed in
    /// two years, one case left unheard by a thin gathering).
    fn cases_waiting(&self, ctx: &Ctx, pi: usize) -> bool {
        let day = ctx.now.day_index();
        let settlement = self.polities[pi].settlement;
        let remember = day - i64::from(ctx.params.crime.remember_days);
        let forum = self.polities[pi].forum(&ctx.catalog.policies).map(|f| f.0);
        let since = forum.and_then(|f| f.decided).map(SimTime::day_index);
        self.order.cases.iter().any(|c| {
            c.settlement == settlement
                && c.opened >= remember
                && matches!(
                    c.stage,
                    crate::crime::CaseStage::Unheard | crate::crime::CaseStage::NotFound
                )
                && since.is_none_or(|s| c.heard.map_or(c.opened, SimTime::day_index) >= s)
        }) || forum.is_some_and(|f| {
            self.word
                .grievances
                .iter()
                .any(|g| g.blamed == Blamed::Forum(f.id) && g.unresolved_days > 0.0)
        })
    }

    /// [`Population::cases_waiting`] for the polity of settlement `settlement`: for tests.
    #[doc(hidden)]
    pub fn cases_waiting_for_tests(&self, ctx: &Ctx, settlement: PermanentId) -> bool {
        self.polity_of(settlement)
            .is_some_and(|pi| self.cases_waiting(ctx, pi))
    }

    /// Settlement `settlement`'s polity reviews its issues now, as on its review day: for tests.
    #[doc(hidden)]
    pub fn review_for_tests(&mut self, ctx: &mut Ctx, settlement: PermanentId) {
        if let Some(pi) = self.polity_of(settlement) {
            self.polities[pi].reviewed = ctx.now.day_index();
            self.review(ctx, pi);
        }
    }

    /// Polity `pi`'s gathering, if one is called, sits now and decides: for tests.
    #[doc(hidden)]
    pub fn decide_gathering_for_tests(&mut self, ctx: &mut Ctx, pi: usize) {
        self.decide_gathering(ctx, pi);
    }

    /// `sponsor` puts forward template `policy` before the gathering of settlement `settlement`,
    /// answering `issue`, with no levy, sanction or hours: the law's id; for tests.
    #[doc(hidden)]
    pub fn propose_for_tests(
        &mut self,
        ctx: &mut Ctx,
        settlement: PermanentId,
        sponsor: PermanentId,
        policy: u16,
        issue: IssueKind,
    ) -> Option<PermanentId> {
        let pi = self.polity_of(settlement)?;
        let m = MoveOption {
            policy,
            levy_share: 0.0,
            issue,
            nominee: Some(sponsor),
            sanction: Default::default(),
            hours: (0, 0),
            body: None,
            ends: None,
            site: None,
            target: None,
            own_gain: 0.0,
            followers_gain: 0.0,
            support: 0.5,
        };
        self.propose(ctx, pi, sponsor, m, Vec::new(), None);
        self.polities[pi].laws.last().map(|l| l.id)
    }

    /// The points coming to the gathering its polity has called is worth to `person`, whether or
    /// not they heard of it: for tests.
    #[doc(hidden)]
    pub fn gathering_points_for_tests(&self, ctx: &Ctx, person: PermanentId) -> Option<f64> {
        let hh = self.household(self.person(person)?.household)?;
        let pi = self.polity_of(hh.settlement?)?;
        self.polities[pi].gathering.as_ref()?;
        Some(self.attend_points(ctx, pi, person, hh))
    }

    /// What a law closing the source at `cell` would bring each household of settlement
    /// `settlement`, points, as its members would weigh it at the gathering: for tests.
    #[doc(hidden)]
    pub fn closure_gains_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        cell: u32,
    ) -> Vec<(PermanentId, f64)> {
        self.site_gains_for_tests(ctx, settlement, PolicyKind::CloseSource, cell)
    }

    /// What a law of kind `kind` naming the site at `cell` (a source to close, a well to dig)
    /// would bring each household of settlement `settlement`, points, as its members would weigh
    /// it at the gathering: for tests.
    #[doc(hidden)]
    pub fn site_gains_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        kind: PolicyKind,
        cell: u32,
    ) -> Vec<(PermanentId, f64)> {
        let Some(pi) = self.polity_of(settlement) else {
            return Vec::new();
        };
        let Some(k) = ctx.catalog.policies.iter().position(|d| d.kind == kind) else {
            return Vec::new();
        };
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        let adults = self.members_of(settlement, ctx.now, ctx.params);
        let fc = self.forecasts(ctx, pi, &households, &adults);
        let m = MoveOption {
            policy: k as u16,
            levy_share: 0.0,
            issue: IssueKind::SourceSuspected,
            nominee: None,
            sanction: Default::default(),
            hours: (0, 0),
            body: None,
            ends: None,
            site: Some(cell),
            target: None,
            own_gain: 0.0,
            followers_gain: 0.0,
            support: 0.5,
        };
        let pp = &ctx.params.polity;
        households
            .iter()
            .map(|&h| {
                (
                    h,
                    pp.w_gain * fc.gain(&m, h, &ctx.catalog.policies, ctx.params),
                )
            })
            .collect()
    }

    /// Those a forum of settlement `settlement` would draw its sitters from, as its forecast reckons
    /// them (ADR-0025 §1): for tests.
    #[doc(hidden)]
    pub fn sit_pools_for_tests(&self, ctx: &Ctx, settlement: PermanentId) -> SitPools {
        let Some(pi) = self.polity_of(settlement) else {
            return Default::default();
        };
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        let adults = self.members_of_polity(pi, ctx.now, ctx.params);
        self.forecasts(ctx, pi, &households, &adults).sit_pools
    }

    /// What a forum of catalog index `policy`, its holder `nominee`, would bring each household of
    /// the polity of settlement `settlement`, gain units, as its review would forecast it (M7b
    /// slice BR): for tests.
    #[doc(hidden)]
    pub fn forum_gains_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        policy: u16,
        nominee: Option<PermanentId>,
    ) -> Vec<(PermanentId, f64)> {
        let Some(pi) = self.polity_of(settlement) else {
            return Vec::new();
        };
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        // The settlement's adults, as the review passes them.
        let adults = self.members_of(settlement, ctx.now, ctx.params);
        let fc = self.forecasts(ctx, pi, &households, &adults);
        let m = MoveOption {
            policy,
            levy_share: 0.0,
            issue: IssueKind::CasesWaiting,
            nominee,
            sanction: Default::default(),
            hours: (0, 0),
            body: None,
            ends: None,
            site: None,
            target: None,
            own_gain: 0.0,
            followers_gain: 0.0,
            support: 0.5,
        };
        let policies = &ctx.catalog.policies;
        households
            .iter()
            .map(|&h| (h, fc.gain(&m, h, policies, ctx.params)))
            .collect()
    }

    /// What the rule for building of catalog index `policy` would bring each household of
    /// settlement `settlement`, points, as its members would weigh it at the gathering (M8d slice
    /// DB): for tests.
    #[doc(hidden)]
    pub fn rule_gains_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        policy: u16,
    ) -> Vec<(PermanentId, f64)> {
        let Some(pi) = self.polity_of(settlement) else {
            return Vec::new();
        };
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        let adults = self.members_of(settlement, ctx.now, ctx.params);
        let fc = self.forecasts(ctx, pi, &households, &adults);
        let m = MoveOption {
            policy,
            levy_share: 0.0,
            issue: IssueKind::GaveWay,
            nominee: None,
            sanction: Default::default(),
            hours: (0, 0),
            body: None,
            ends: None,
            site: None,
            target: None,
            own_gain: 0.0,
            followers_gain: 0.0,
            support: 0.5,
        };
        let pp = &ctx.params.polity;
        households
            .iter()
            .map(|&h| {
                (
                    h,
                    pp.w_gain * fc.gain(&m, h, &ctx.catalog.policies, ctx.params),
                )
            })
            .collect()
    }

    /// What an amendment of the custom to body `b`, put by `sponsor`, would bring each household
    /// of settlement `settlement`, points: as the review sets down each one's stake, from the
    /// decisions its own members saw (M4c slice AF), and as `sponsor` reckons it, from those they
    /// saw: for tests.
    #[doc(hidden)]
    pub fn amendment_stakes_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        sponsor: PermanentId,
        b: &Body,
    ) -> Vec<(PermanentId, f64, f64)> {
        let Some(pi) = self.polity_of(settlement) else {
            return Vec::new();
        };
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        let decisions = self.decisions_seen(ctx, pi);
        let pp = &ctx.params.polity;
        let seen_by = |seen: &dyn Fn(PermanentId, PermanentId) -> bool| -> Vec<Seen> {
            decisions
                .iter()
                .filter(|s| s.stances.iter().any(|r| seen(r.0, r.1)))
                .map(|s| Seen {
                    stances: s.stances.clone(),
                    passed: s.passed,
                    gathered: s.gathered,
                    night: s.night,
                })
                .collect()
        };
        let by_sponsor = seen_by(&|p, _| p == sponsor);
        households
            .iter()
            .map(|&h| {
                let own = seen_by(&|_, hh| hh == h);
                (
                    h,
                    pp.w_gain * self.body_gain(ctx, pi, b, sponsor, &[h], &own),
                    pp.w_gain * self.body_gain(ctx, pi, b, sponsor, &[h], &by_sponsor),
                )
            })
            .collect()
    }

    /// `person` of household `household` drew water at `cell` (see [`Population::drew_at`]): for
    /// tests.
    #[doc(hidden)]
    pub fn drew_at_for_tests(&mut self, person: PermanentId, household: PermanentId, cell: u32) {
        self.drew_at(person, household, cell);
    }

    /// What households `households` of polity `pi` weigh a trade law by (M7c slice BV): built
    /// only when the content has one and its people bought elsewhere within a year.
    pub(super) fn trade_forecast(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
    ) -> TradeForecast {
        let has = ctx.catalog.policies.iter().any(|d| {
            matches!(
                d.kind,
                PolicyKind::Duty
                    | PolicyKind::Embargo
                    | PolicyKind::Recognize
                    | PolicyKind::Privilege
            )
        });
        if !has {
            return TradeForecast::default();
        }
        let away = self.bought_away(
            self.polities[pi].settlement,
            ctx.now.day_index() - DAYS_PER_YEAR,
        );
        let home: Vec<(PermanentId, PermanentId, usize, f64)> = self
            .licensed_sales(ctx, self.polities[pi].settlement)
            .map(|t| {
                let seller = self.firm(t.seller).map_or(t.seller, |f| f.owner);
                (seller, t.buyer, usize::from(t.good), f64::from(t.units))
            })
            .collect();
        if away.is_empty() && home.is_empty() {
            return TradeForecast::default();
        }
        let mut goods: Vec<usize> = away
            .iter()
            .map(|b| b.good)
            .chain(home.iter().map(|s| s.2))
            .collect();
        goods.sort_unstable();
        goods.dedup();
        let mut unit = Vec::new();
        let mut sellers = Vec::new();
        let mut hs = households.to_vec();
        hs.sort_unstable();
        for &h in &hs {
            let Some(x) = self.household(h) else {
                continue;
            };
            self.worth_of_units(ctx, x, &goods, &away, &mut unit);
            for p in GoodUse::ALL {
                if self.offers_at_home(ctx, h, p) {
                    sellers.push((h, p));
                }
            }
        }
        let duties = self.polities[pi]
            .laws
            .iter()
            .filter(|l| l.kind == PolicyKind::Duty && l.status == LawStatus::InForce)
            .filter_map(|l| {
                let d = ctx.catalog.policies.get(usize::from(l.policy))?.duty?;
                Some((d.purpose, f64::from(l.levy_share), d.exempt_sellers))
            })
            .collect();
        TradeForecast {
            away,
            unit,
            sellers,
            purpose: ctx.catalog.goods.iter().map(|g| g.purpose).collect(),
            households: hs.len(),
            duties,
            orgs: self.stake_organizations_among(pi, &hs),
            home,
        }
    }

    /// The trades within a year at settlement `s`'s own doors, of goods some privilege in the
    /// content is over (M7c slice BX), in the order its market remembers them.
    pub(super) fn licensed_sales<'a>(
        &'a self,
        ctx: &'a Ctx,
        s: PermanentId,
    ) -> impl Iterator<Item = &'a crate::ledger::Trade> {
        let since = ctx.now.day_index() - DAYS_PER_YEAR;
        let licensed = move |t: &&crate::ledger::Trade| {
            let of = ctx.catalog.goods.get(usize::from(t.good));
            of.is_some_and(|g| {
                ctx.catalog
                    .policies
                    .iter()
                    .any(|d| d.privilege.is_some_and(|p| p.purpose == g.purpose))
            })
        };
        self.market(s)
            .into_iter()
            .flat_map(|m| &m.recent)
            .filter(move |t| t.at.day_index() >= since)
            .filter(licensed)
    }

    /// What a unit of each of `goods` is worth to household `x`, kcal, added to `unit`: what
    /// making one would cost it, or, for a good it cannot make, its own ask for one if it offers
    /// it, or else what was paid for one at the other doors, by the purchases `away`, at its own
    /// cost of the payment (M7c slice BW). Its costs are worked out once.
    pub(super) fn worth_of_units(
        &self,
        ctx: &Ctx,
        x: &Household,
        goods: &[usize],
        away: &[super::duties::BoughtAway],
        unit: &mut Vec<(PermanentId, usize, f64)>,
    ) {
        let costs = self.own_costs_of(ctx, x);
        let hour = hour_kcal_at(&ctx.catalog.goods, &costs);
        for &g in goods {
            let own = costs.get(g).copied().flatten().or_else(|| {
                x.offers
                    .iter()
                    .filter(|o| usize::from(o.good) == g && o.ask_h > 0.0)
                    .map(|o| f64::from(o.ask_h))
                    .reduce(f64::min)
            });
            let paid = || {
                let (mut cost, mut units) = (0.0, 0.0);
                for b in away.iter().filter(|b| b.good == g) {
                    let pay = costs.get(b.payment).copied().flatten()?;
                    cost += b.paid * pay;
                    units += b.units;
                }
                (units > 0.0).then(|| cost / units)
            };
            if let Some(c) = own.or_else(paid) {
                unit.push((x.id, g, c * hour));
            }
        }
    }

    /// The organizations by stake with members among `households`, given in id order (M7c slice
    /// BW), as a [`TradeForecast`] of polity `pi` holds them: in id order, each with those of
    /// `households` its members belong to.
    pub(super) fn stake_organizations_among(
        &self,
        pi: usize,
        households: &[PermanentId],
    ) -> Vec<StakeOrg> {
        let mut orgs: Vec<StakeOrg> = Vec::new();
        for &h in households {
            let Some(x) = self.household(h) else {
                continue;
            };
            for &p in &x.members {
                let Some(f) = self
                    .factions
                    .membership(p)
                    .and_then(|m| self.factions.get(m.faction))
                    .filter(|f| f.ended.is_none())
                else {
                    continue;
                };
                let Some(stake) = f.stake else {
                    continue;
                };
                match orgs.iter_mut().find(|o| o.0 == f.id) {
                    Some(o) => {
                        if o.2.last() != Some(&h) {
                            o.2.push(h);
                        }
                    }
                    None => orgs.push((f.id, stake.purpose, vec![h], self.recognizes(pi, f.id))),
                }
            }
        }
        orgs.sort_unstable_by_key(|o| o.0);
        orgs
    }

    /// What an hour of household `hh`'s work brings it in food, kcal: of the foods it can get,
    /// the most energy for an hour at its own cost (M3a, ADR-0006).
    pub(super) fn hour_kcal(&self, ctx: &Ctx, hh: &Household) -> f64 {
        hour_kcal_at(&ctx.catalog.goods, &self.own_costs_of(ctx, hh))
    }

    /// The places households `households` of polity `pi`'s settlement saw people of another
    /// settlement working within the last year, and that the polity does not claim (M5c slice
    /// AT), in place order: what a claim proposed now would name.
    pub(super) fn unclaimed_outsider_places(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
    ) -> Vec<crate::uses::Place> {
        let since = ctx.now.day_index() - OUTSIDERS_DAYS;
        let claimed = self.polities[pi].claims_now();
        let mut out: Vec<crate::uses::Place> = households
            .iter()
            .flat_map(|&h| self.uses.outsiders_seen(h, since))
            .map(|(u, _)| u.place)
            .filter(|p| p.claimable() && claimed.binary_search(p).is_err())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// What household `household` believes people of other settlements take a year at `places`,
    /// kcal (M5c slice AT): of the food it got at each, as much again as their share of the days
    /// at it, outsiders' days over its own and theirs. A household that works none of them
    /// believes they take nothing of its own.
    pub(super) fn outsiders_take(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        places: &[crate::uses::Place],
    ) -> f64 {
        let half = ctx.params.places.use_half_life_days;
        let day = ctx.now.day_index();
        places
            .iter()
            .filter_map(|&p| self.uses.held(household, p, day, half))
            .map(|u| {
                let theirs: f64 = u.outsiders.iter().map(|o| f64::from(o.days)).sum();
                let share = theirs / (f64::from(u.days) + theirs).max(1e-9);
                crate::uses::per_year(f64::from(u.kcal), half) * share
            })
            .sum()
    }

    /// What polity `pi`'s gatherings decided within memory under its present custom (M4c slice
    /// AF): each law and case, with the stances taken there (open acclamation: those who came saw
    /// them). Only decisions the present custom made count: a change of custom is judged by how
    /// the custom it would replace has decided, so a newly amended custom is not undone on the
    /// strength of what an older one did (that let two camps toggle the custom week by week).
    /// The decisions polity `pi`'s gatherings and forums made that are seen (`decisions_seen`):
    /// each as whether it passed and who took which stance, by person and household: for tests.
    #[doc(hidden)]
    pub fn decisions_seen_for_tests(
        &self,
        ctx: &Ctx,
        pi: usize,
    ) -> Vec<(bool, Vec<(PermanentId, PermanentId)>)> {
        self.decisions_seen(ctx, pi)
            .into_iter()
            .map(|s| (s.passed, s.stances.iter().map(|r| (r.0, r.1)).collect()))
            .collect()
    }

    pub(super) fn decisions_seen(&self, ctx: &Ctx, pi: usize) -> Vec<Seen> {
        let pp = &ctx.params.polity;
        let day = ctx.now.day_index();
        let memory = i64::from(pp.vote_memory_days);
        let polity = &self.polities[pi];
        let custom_since = polity.versions.last().map_or(polity.founded, |v| v.since);
        let recent = |t: Option<SimTime>| {
            t.is_some_and(|t| day - t.day_index() <= memory && t >= custom_since)
        };
        // Amendments themselves are not among them: a rule is judged by the laws and cases it
        // decides, not by other changes of rule (which would let the custom feed on itself).
        let mut decisions: Vec<Seen> = polity
            .laws
            .iter()
            .filter(|l| recent(l.decided) && !l.stances.is_empty())
            .filter(|l| l.kind != PolicyKind::AmendBody)
            .map(|l| Seen {
                stances: l
                    .stances
                    .iter()
                    .map(|r| (r.person, r.household, r.stance, f64::from(r.gain)))
                    .collect(),
                passed: l.outcome == Some(Outcome::Passed),
                gathered: true,
                night: l.decided.map_or(0, |t| t.day_index() - 1),
            })
            .collect();
        // A case decided under the present custom but past memory stays seen by a household that
        // keeps its finding written and has a reader in it (ADR-0025's "Writing arrives"; plan §9
        // of 2026-11-19): for it alone, by the stances its own people took.
        let reading = Self::letter_technique(ctx.catalog, crate::params::Behavior::Read);
        let keepers = |case: u32| -> Vec<PermanentId> {
            let Some(t) = reading else {
                return Vec::new();
            };
            let mut out: Vec<PermanentId> = self
                .order
                .written
                .iter()
                .filter(|w| w.case == case)
                .filter(|w| {
                    self.household(w.holder).is_some_and(|x| {
                        x.members
                            .iter()
                            .any(|&m| self.person(m).is_some_and(|p| p.knows(t)))
                    })
                })
                .map(|w| w.holder)
                .collect();
            out.sort_unstable();
            out.dedup();
            out
        };
        decisions.extend(
            self.order
                .cases
                .iter()
                .filter(|c| !c.stances.is_empty())
                .filter(|c| c.heard.is_some_and(|t| t >= custom_since))
                .filter(|c| polity.laws.iter().any(|l| l.id == c.law))
                .filter_map(|c| {
                    let kept = if recent(c.heard) {
                        None
                    } else {
                        let k = keepers(c.id);
                        if k.is_empty() {
                            return None;
                        }
                        Some(k)
                    };
                    let stances: Vec<(PermanentId, PermanentId, Stance, f64)> = c
                        .stances
                        .iter()
                        .filter(|r| {
                            kept.as_ref()
                                .is_none_or(|k| k.binary_search(&r.household).is_ok())
                        })
                        .map(|r| (r.person, r.household, r.stance, f64::from(r.stake)))
                        .collect();
                    (!stances.is_empty()).then(|| Seen {
                        stances,
                        passed: c.stage == crate::crime::CaseStage::Found,
                        gathered: c.forum.is_none(),
                        night: c.heard.map_or(0, |t| t.day_index() - 1),
                    })
                }),
        );
        decisions
    }

    /// What body `b` would have brought households `households` from `decisions`, summed (research
    /// 09-02 §3.7, 09-05 §1.2: a rule is judged by how it would have decided what was seen): each
    /// decision one of them was at that `b`, admitting those it admits now, would have turned the
    /// other way, at that household's stake in it, and the evenings it would spare them or ask
    /// of them against the custom in force ([`Evenings`]) (M4c slice AI: a faction's program).
    pub(super) fn body_gain(
        &self,
        ctx: &Ctx,
        pi: usize,
        b: &Body,
        sponsor: PermanentId,
        households: &[PermanentId],
        decisions: &[Seen],
    ) -> f64 {
        let (now, params) = (ctx.now, ctx.params);
        let pp = &params.polity;
        let settlement = self.polities[pi].settlement;
        let adults = self.members_of(settlement, now, params);
        let admitted_by: Vec<Vec<PermanentId>> = Membership::ALL
            .iter()
            .map(|&m| {
                self.admitted(m, &adults, &ctx.land.fields, now, params)
                    .into_iter()
                    .map(|a| a.0)
                    .collect()
            })
            .collect();
        let admitted = &admitted_by[usize::from(b.members.code())];
        // A council is judged by those its sponsor expects would sit (M7a slice BO).
        let sitters = b.seats.map(|seats| {
            let electorate = &admitted_by[usize::from(seats.electorate.code())];
            (
                seats,
                self.forecast_sitters(ctx, pi, &seats, electorate, sponsor),
            )
        });
        // The evenings it would spare them or ask of them, against the custom in force (ADR-0024
        // §6, M7a slice BQ).
        let evenings = Evenings {
            admitted_by: &admitted_by,
            current: self.polities[pi].body,
            adults: &adults,
            evening: params.elections.w_evening / pp.w_gain.max(1e-9),
        };
        let theirs = |h: PermanentId| households.contains(&h);
        let saved = evenings.spared_nights(
            &decisions.iter().collect::<Vec<_>>(),
            b,
            sitters.as_ref().map(|x| x.1.as_slice()),
            &theirs,
        );
        saved
            + decisions
                .iter()
                .map(|s| {
                    let now_passes = if let Some((seats, sit)) = &sitters {
                        let stances: Vec<(PermanentId, Stance)> =
                            s.stances.iter().map(|r| (r.0, r.2)).collect();
                        super::elections::council_would_pass(b, seats, sit, &stances)
                    } else {
                        let (mut present, mut support, mut oppose) = (0, 0, 0);
                        for &(p, _, stance, _) in &s.stances {
                            if admitted.binary_search(&p).is_err() {
                                continue;
                            }
                            present += 1;
                            match stance {
                                Stance::Support => support += 1,
                                Stance::Oppose => oppose += 1,
                                Stance::Abstain => {}
                            }
                        }
                        b.decide(admitted.len() as u32, present, support, oppose) == Outcome::Passed
                    };
                    if now_passes == s.passed {
                        return 0.0;
                    }
                    let sign = if now_passes { 1.0 } else { -1.0 };
                    households
                        .iter()
                        .filter_map(|&h| s.stances.iter().find(|r| r.1 == h))
                        .map(|r| sign * r.3 / pp.w_gain.max(1e-9))
                        .sum::<f64>()
                })
                .sum::<f64>()
    }

    /// Who of `members` (in id order) regards each of `weighing` (in id order) on `day`: the one
    /// regarded, the place in `members` of the one who regards them, and by how much, in that
    /// order.
    fn regards_for(
        &self,
        members: &[(PermanentId, PermanentId)],
        weighing: &[PermanentId],
        day: i64,
        tp: &crate::ties::TieParams,
    ) -> Vec<(PermanentId, usize, f64)> {
        let mut out: Vec<(PermanentId, usize, f64)> = Vec::new();
        for (i, m) in members.iter().enumerate() {
            for t in self.ties.of(m.0) {
                if weighing.binary_search(&t.to).is_err() {
                    continue;
                }
                let regard = t.regard_at(day, tp).clamp(0.0, 1.0);
                if regard > 0.0 {
                    out.push((t.to, i, regard));
                }
            }
        }
        out.sort_unstable_by_key(|r| (r.0, r.1));
        out
    }

    /// Those of `members` whose lot counts when `d` weighs a move, in id order, each with their
    /// household: who regards `d`, by how much (`regards`, from [`Population::regards_for`]), and
    /// whether `d` knows them. The rest of a town are strangers both ways, and add nothing.
    fn counted_on(
        &self,
        members: &[(PermanentId, PermanentId)],
        regards: &[(PermanentId, usize, f64)],
        d: PermanentId,
        day: i64,
        tp: &crate::ties::TieParams,
    ) -> Vec<(PermanentId, PermanentId, f64, bool)> {
        let from = regards.partition_point(|r| r.0 < d);
        let to = regards.partition_point(|r| r.0 <= d);
        let mut near: BTreeMap<usize, (f64, bool)> = regards[from..to]
            .iter()
            .map(|r| (r.1, (r.2, false)))
            .collect();
        for t in self.ties.of(d) {
            if t.known_at(day, tp) > 0.0
                && let Ok(i) = members.binary_search_by_key(&t.to, |m| m.0)
            {
                near.entry(i).or_insert((0.0, false)).1 = true;
            }
        }
        near.into_iter()
            .map(|(i, (regard, known))| (members[i].0, members[i].1, regard, known))
            .filter(|n| n.0 != d)
            .collect()
    }

    /// A polity's routine review (ADR-0013 §5): with nothing before the gathering and an issue
    /// present, its notables and the elders of households whose food will not last to their
    /// next harvest each weigh proposing what answers it, at each level the template allows,
    /// against proposing nothing. The first to propose puts it to a gathering called for a few
    /// days on.
    fn review(&mut self, ctx: &mut Ctx, pi: usize) {
        let (now, params) = (ctx.now, ctx.params);
        let pp = &params.polity;
        let polity = &self.polities[pi];
        if polity.agenda().is_some() || polity.gathering.is_some() {
            return;
        }
        let settlement = polity.settlement;
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        let pressed: Vec<PermanentId> = households
            .iter()
            .copied()
            .filter(|&h| self.pressed(ctx, h))
            .collect();
        let polity = &self.polities[pi];
        let unkept = polity
            .in_force(&ctx.catalog.policies, PolicyKind::CommonStore)
            .next()
            .is_some()
            && polity.keeper().is_none()
            && stock_kcal(&polity.stores, &ctx.catalog.goods) > 0.0;
        // Households of the settlement that found food taken from their stores in the last year,
        // and since the last review (what they know: M4b slice AB).
        let day = now.day_index();
        let review_since = day - i64::from(pp.review_days.max(1));
        let robbed = |since: i64| -> Vec<PermanentId> {
            households
                .iter()
                .copied()
                .filter(|&h| self.order.lost_since(h, since))
                .collect()
        };
        let robbed_lately = robbed(review_since);
        // A body that took the deciding weighs the laws the old custom made (M4c slice AI).
        let founding = self
            .founding_since(ctx, pi)
            .filter(|&since| !self.inherited(pi, since).is_empty());
        // Households that saw outsiders at places they work, unclaimed (M5c slice AT).
        let outsider_places = self.unclaimed_outsider_places(ctx, pi, &households);
        let saw_outsiders: Vec<PermanentId> = if outsider_places.is_empty() {
            Vec::new()
        } else {
            let since = day - OUTSIDERS_DAYS;
            households
                .iter()
                .copied()
                .filter(|&h| {
                    self.uses
                        .outsiders_seen(h, since)
                        .any(|(u, _)| outsider_places.binary_search(&u.place).is_ok())
                })
                .collect()
        };
        // Where its people could build a crossing together (M5c slice AW, step three).
        let sites = self.public_sites(ctx, settlement, &households);
        // The settlement's adults; households whose people saw their own sick lately, and those
        // who hold that a source sickens (M6a slice BA, step four).
        let adults = self.members_of(settlement, now, params);
        let sick_homes: Vec<PermanentId> = households
            .iter()
            .copied()
            .filter(|&h| self.sick_at_home(h))
            .collect();
        let (suspecting, _) = self.suspecting(pi, &adults);
        // Closings in force whose source nobody of it suspects any longer (backlog D).
        let unsuspected = self.unsuspected_closings(pi);
        // Where its people could dig a well together.
        let well = self.public_well(ctx, settlement, &households);
        // Where they could build a flood bank together, and the households a flood cost within
        // memory (M6b slice BG).
        let bank = self.public_bank(ctx, settlement, &households);
        let flooded_homes: Vec<PermanentId> = households
            .iter()
            .copied()
            .filter(|&h| {
                self.household(h)
                    .is_some_and(|x| !x.flood_losses.is_empty())
            })
            .collect();
        // And households that lost a building to fire or saw one burn within memory (M6b slice
        // BH).
        let burned_homes = self.burned_homes(&households);
        let gave_way_homes = self.gave_way_homes(&households);
        // Where they could clear a passing place together, and the households whose carts
        // waited at a stretch one cart wide within memory (M8b slice CQ, third part).
        let way = self.public_way(ctx, settlement, &households);
        let carts_waited: Vec<PermanentId> = if way.is_some() {
            let half = params.places.use_half_life_days;
            households
                .iter()
                .copied()
                .filter(|&h| {
                    self.traffic
                        .losses_held(h, day, half)
                        .any(|l| l.cause == crate::traffic::Cause::Width)
                })
                .collect()
        } else {
            Vec::new()
        };
        let mut issues = self.issues(
            ctx,
            settlement,
            !pressed.is_empty(),
            unkept,
            !robbed(day - 365).is_empty(),
            founding.is_some(),
            !saw_outsiders.is_empty(),
            !sites.is_empty(),
            !sick_homes.is_empty(),
            !suspecting.is_empty(),
            well.is_some(),
            bank.is_some(),
            self.worn_bank(ctx, pi, households.len()).is_some(),
            !burned_homes.is_empty(),
            !gave_way_homes.is_empty(),
            households
                .iter()
                .any(|&h| self.raided_within(h, day - i64::from(params.crime.remember_days))),
        );
        // A band its law sent holds another settlement (M6c slice BM).
        if self.held_by(pi).is_some() {
            issues.push(IssueKind::Holding);
        }
        if !unsuspected.is_empty() {
            issues.push(IssueKind::ClosingUnsuspected);
        }
        // Its carts wait where a passing place cleared together would repay its work (M8b slice
        // CQ, third part).
        if way.is_some() {
            issues.push(IssueKind::CartsWait);
        }
        // Several of its households carry home what they dig at a pit where a line laid together
        // would repay its laying (M10b slice DX, third part).
        let line = self.public_line(ctx, settlement, &households);
        let line_diggers: Vec<PermanentId> = line
            .as_ref()
            .map(|p| p.saves.iter().map(|s| s.0).collect())
            .unwrap_or_default();
        if line.is_some() {
            issues.push(IssueKind::LoadsCarried);
        }
        // Homes that would be lit by the wire lie beyond a station's lines, where a line strung
        // together would repay its stringing (M11a, eighth part).
        let current = self.public_current(ctx, settlement, &households);
        let current_homes: Vec<PermanentId> = current
            .as_ref()
            .map(|c| c.1.saves.iter().map(|s| s.0).collect())
            .unwrap_or_default();
        if current.is_some() {
            issues.push(IssueKind::HomesUnlit);
        }
        // A household's heap grew large beside another's home (M11f, second part; ADR-0038 §3).
        let heaps_near = self.heaps_near(ctx, &households);
        if !heaps_near.is_empty() {
            issues.push(IssueKind::HeapsNear);
        }
        // A household would carry its heap to the tip and every tip a law in force names is full
        // (ADR-0038's amendment of 2026-11-30).
        let tip_full = self.tip_full(ctx, pi, &households);
        if !tip_full.is_empty() {
            issues.push(IssueKind::TipFull);
        }
        // Something taken from its households after dark that nobody saw, where someone knows how
        // to make a light and lamps could stand on its ways (M10b slice DY, fourth part).
        if self.dark_takings(ctx, pi, &households) {
            issues.push(IssueKind::DarkTakings);
        }
        // A household of it could not hold the fee to send a child to learn what someone grown of
        // it knows (M10c slice EB, third part).
        if self.school_technique(ctx, &households, &adults).is_some() {
            issues.push(IssueKind::Untaught);
        }
        // One of its households lost someone to a paid carer who knew no treatment, and someone
        // grown of it knows one (M10c slice EC, third part).
        if !self.unknowing_cures(ctx, &households, &adults).is_empty() {
            issues.push(IssueKind::UnknowingCare);
        }
        // One of its households lost someone to a sickness passing at home or in company within
        // the year (M10c slice EE, first part).
        if !self.contagion_deaths(ctx, &households).is_empty() {
            issues.push(IssueKind::Contagion);
        }
        // What it saw of its ground within memory (M8c slice CT, second part): a household that
        // found no ground for its home, a trail built over, a home beyond the built edge.
        let (ground, ground_homes) = self.ground_issues(ctx, pi, settlement);
        issues.extend(ground);
        // A case one of its households brought went unheard, or was not found, within memory,
        // and since the forum in force, if one is (M7b slice BR, ADR-0025 §1).
        if self.cases_waiting(ctx, pi) {
            issues.push(IssueKind::CasesWaiting);
        }
        // Its households offer at home what its people fetched elsewhere lately (M7c slice BV).
        if self.fetched_elsewhere(ctx, pi, &households) {
            issues.push(IssueKind::FetchedElsewhere);
        }
        // Its store holds money while a law of its asks for common work (M7d slice CE3a).
        let money_held = self.polities[pi].stores.iter().enumerate().any(|(g, &kg)| {
            kg > 1e-9 && ctx.catalog.goods.get(g).is_some_and(|d| d.money.is_some())
        });
        let common_work = self.polities[pi].laws.iter().any(|l| {
            l.status == LawStatus::InForce
                && matches!(
                    l.kind,
                    PolicyKind::BuildCrossing
                        | PolicyKind::DigWell
                        | PolicyKind::BuildBank
                        | PolicyKind::KeepBank
                        | PolicyKind::Enclose
                        | PolicyKind::BuildWay
                        | PolicyKind::BuildLine
                        | PolicyKind::LayCurrent
                        | PolicyKind::LaySewer
                        | PolicyKind::RaiseBuilding
                )
        });
        if money_held && common_work {
            issues.push(IssueKind::CoinIdle);
        }
        // Its store could not pay an hour of that work under any law of pay for common work in
        // force, for want of what it pays in (M10d slice EJ).
        if common_work && self.work_unpaid(ctx, pi) {
            issues.push(IssueKind::WorkUnpaid);
        }
        // Its common store spoiled, measured, and no storehouse of its stands or is being
        // raised (M8d slice DC).
        if self.store_spoils(ctx, pi) {
            issues.push(IssueKind::StoreSpoils);
        }
        // A gathering in the open rained off, measured, and no hall of its stands or is being
        // raised (M8d slice DC).
        if self.rained_off(ctx, pi) {
            issues.push(IssueKind::RainedOff);
        }
        // A fire seen late, measured, a watch keeping watch, and no tower of its stands or is
        // being raised (M8d slice DC).
        if self.fires_unseen(ctx, pi) {
            issues.push(IssueKind::FiresUnseen);
        }
        // Severe cases untended, measured, and no sickhouse of its stands or is being raised
        // (M10c slice EE, fourth part).
        if self.untended(ctx, pi) {
            issues.push(IssueKind::Untended);
        }
        // A household of it paid or was paid in weighed metal lately (M7d slice CE2b).
        if self.weighed_lately(ctx, &households) {
            issues.push(IssueKind::Weighed);
        }
        // A loan one of its households made was refused or left unpaid, and nothing was taken
        // for it nor a case brought (M7d slice CB).
        if households
            .iter()
            .any(|&h| !self.unheard_debts(h, false).is_empty())
        {
            issues.push(IssueKind::DebtsUnpaid);
        }
        // Notes one of its households held were refused and stand as a debt unheard (M10d slice
        // EI, third part).
        if households
            .iter()
            .any(|&h| !self.unheard_debts(h, true).is_empty())
        {
            issues.push(IssueKind::NotesRefused);
        }
        // Its store refused its own notes within the month (M10d slice EJ, third part).
        let id = self.polities[pi].id;
        let day = ctx.now.day_index();
        if self.notes.issues.iter().any(|c| {
            c.issuer == id && c.refused_day >= 0 && day - c.refused_day <= super::custody::FEE_DAYS
        }) {
            issues.push(IssueKind::StoreNotesRefused);
        }
        // False notes its households passed or found, or its store kept, within the memory of
        // takings (M10d slice EK, third part).
        if self.false_found_in(ctx, pi).next().is_some() {
            issues.push(IssueKind::FalseNotesFound);
        }
        let polity = &self.polities[pi];
        // A watch may have one more while takings continue (M4c slice AI: a watch of several):
        // food taken from a household here since the newest watcher was named.
        let newest_watch = polity
            .watchers()
            .filter_map(|(_, l)| l.decided)
            .map(|t| t.day_index())
            .max();
        let taken_since = newest_watch.is_some_and(|since| {
            households
                .iter()
                .any(|&h| self.order.lost_since(h, since + 1))
        });
        // A polity builds one crossing at a time, as a household does (M5c slice AW).
        let building_crossing = ctx.land.crossings.list.iter().any(|c| {
            c.owner == civ_land::crossings::CrossingOwner::Polity(polity.id)
                && matches!(c.state, civ_land::crossings::CrossingState::Building { .. })
        });
        // Templates that answer a present issue and are not already in force here.
        let open: Vec<(u16, IssueKind)> = ctx
            .catalog
            .policies
            .iter()
            .enumerate()
            .filter(|(k, d)| {
                // Another crossing, at a site no crossing stands at, once none is being built
                // (M5c slice AW).
                if d.kind == PolicyKind::BuildCrossing {
                    return !building_crossing;
                }
                // Another closing, of a source none in force closes, and another well once none
                // is being dug (M6a slice BA).
                if matches!(d.kind, PolicyKind::CloseSource | PolicyKind::DigWell) {
                    return true;
                }
                // Another recognition, of an organization none in force recognizes (M7c slice
                // BW), and another privilege, for one none in force of its template names (M7c
                // slice BX).
                if matches!(d.kind, PolicyKind::Recognize | PolicyKind::Privilege) {
                    return true;
                }
                // Another bank once none is being built (M6b slice BG: `public_bank` holds to
                // one at a time).
                if d.kind == PolicyKind::BuildBank {
                    return true;
                }
                // Another passing place once none is being cleared (M8b slice CQ, third part:
                // `public_way` holds to one at a time).
                if d.kind == PolicyKind::BuildWay
                    || d.kind == PolicyKind::BuildLine
                    || d.kind == PolicyKind::LayCurrent
                    || d.kind == PolicyKind::LaySewer
                {
                    return true;
                }
                // Another building raised together, of a program none is raised of
                // (`public_raises` holds to one of each).
                if d.kind == PolicyKind::RaiseBuilding {
                    return true;
                }
                // Another tip, while every tip the laws in force name is full and a household
                // would carry to one (ADR-0038's amendment of 2026-11-30: `tip_full`).
                if d.kind == PolicyKind::RefuseToTip && issues.contains(&IssueKind::TipFull) {
                    return true;
                }
                // A keeping, of a bank no law in force keeps (M6b slice BG: `worn_bank`).
                if d.kind == PolicyKind::KeepBank {
                    return true;
                }
                // A palisade, while the settlement has none (M6c slice BK: `public_enclosure`).
                if d.kind == PolicyKind::Enclose {
                    return true;
                }
                // A plan, or a new version of the one in force, at most every so often (M8c slice
                // CT, second part; ADR-0030 §2).
                if d.kind == PolicyKind::Plan {
                    return !self.plan_lately(pi, day);
                }
                // One forum at a time (M7b slice BR): another may replace the one in force (M7b
                // slice BS: its seat or its authority changed by a law).
                if d.kind == PolicyKind::HearCases {
                    return !polity.laws.iter().any(|l| {
                        l.kind == PolicyKind::HearCases
                            && l.status == LawStatus::InForce
                            && usize::from(l.policy) == *k
                    });
                }
                (d.kind == PolicyKind::KeepWatch && taken_since)
                    // Another claim, for places the claims in force do not name (M5c slice AT).
                    || (d.kind == PolicyKind::ClaimPlace && !saw_outsiders.is_empty())
                    || !polity
                        .laws
                        .iter()
                        .any(|l| usize::from(l.policy) == *k && l.status == LawStatus::InForce)
            })
            .filter_map(|(k, d)| {
                let issue = d.answers.iter().copied().find(|a| issues.contains(a))?;
                Some((k as u16, issue))
            })
            .collect();
        // An amendment of the custom answers no settlement's issue: it is open to those a
        // gathering overruled (M4c slice AF), so a content that has one always reviews.
        let amendable = ctx
            .catalog
            .policies
            .iter()
            .any(|d| d.kind == PolicyKind::AmendBody && !d.bodies.is_empty());
        // Holders of an ideology weigh its program when the problem it explains is before the
        // village (M4c slice AG).
        let programs = ctx
            .catalog
            .ideologies
            .iter()
            .any(|d| !d.program.is_empty() && issues.contains(&d.explains))
            && !self.ideologies.held.is_empty();
        if open.is_empty() && !amendable && !programs {
            return;
        }
        // Those of the settlement's adults its body admits (M4c slice AF): only members propose
        // and stand at its gatherings; anyone may hold an office it creates.
        let members = self.admitted(
            self.polities[pi].body.members,
            &adults,
            &ctx.land.fields,
            now,
            params,
        );
        // What each household expects, to forecast what a move would bring it.
        let mut fc = self.forecasts_with(ctx, pi, &households, &adults, sites, well, bank);
        self.with_enclosure(ctx, &mut fc, settlement, &households);
        self.with_way(ctx, &mut fc, way, &households);
        self.with_line(ctx, &mut fc, line, &households);
        self.with_current(ctx, &mut fc, current, &households);
        let raises = self.public_raises(ctx, pi, &households);
        self.with_raises(ctx, &mut fc, raises, &households);
        // The plans a sponsor could lay, for each plan template open (M8c slice CT, second part).
        let plans: Vec<super::plans::PublicPlan> = open
            .iter()
            .filter(|(k, _)| ctx.catalog.policies[usize::from(*k)].kind == PolicyKind::Plan)
            .flat_map(|&(k, _)| self.public_plans(ctx, pi, settlement, &households, k))
            .collect();
        self.with_plans(ctx, &mut fc, plans, &households);
        let outlooks = &fc.outlooks;
        // Households that walk further for a closing nobody suspects any longer (backlog D).
        let walk_for_closings: Vec<PermanentId> = fc
            .closures
            .iter()
            .filter(|c| unsuspected.iter().any(|u| u.1 == c.0))
            .flat_map(|c| c.1.iter().filter(|f| f.2 > 0.0).map(|f| f.0))
            .collect();
        // Who could keep the store: adults whose household is under a roof.
        let roofed: Vec<PermanentId> = adults
            .iter()
            .filter(|(_, h)| self.household(*h).is_some_and(|x| x.sheltered))
            .map(|(p, _)| *p)
            .collect();
        // Who weighs moves (ADR-0014 §4): the notables, a compute tier; and those something
        // reached since the last review: the elders of households whose food will not last, and
        // whoever came to a gathering or learnt a law. With the tier off, every adult; and every
        // member of a body that took the deciding while it is founding (M4c slice AI; research
        // 09-11 §1.6: representation through the body that exists).
        let mut deliberators: Vec<PermanentId> =
            if self.every_adult_deliberates || founding.is_some() {
                members.iter().map(|m| m.0).collect()
            } else {
                let since = now.day_index() - i64::from(pp.review_days.max(1));
                let reached = self.polities[pi].laws.iter().flat_map(|l| {
                    let came = l
                        .decided
                        .filter(|t| t.day_index() > since)
                        .map(|_| l.stances.iter().map(|r| r.person))
                        .into_iter()
                        .flatten();
                    let learnt = l.known.iter().filter(move |k| k.1 > since).map(|k| k.0);
                    came.chain(learnt)
                });
                self.standing
                    .in_settlement(settlement)
                    .filter(|r| r.notable)
                    .map(|r| r.person)
                    .chain(
                        pressed
                            .iter()
                            .chain(&robbed_lately)
                            .chain(&saw_outsiders)
                            .chain(&sick_homes)
                            // And households a flood cost within memory (M6b slice BG), and
                            // those that knew a fire (M6b slice BH).
                            .chain(&flooded_homes)
                            .chain(&burned_homes)
                            .chain(&gave_way_homes)
                            // And households whose carts waited where a passing place would
                            // repay its work (M8b slice CQ, third part).
                            .chain(&carts_waited)
                            // And those who dig where a line would repay its laying (M10b
                            // slice DX, third part).
                            .chain(&line_diggers)
                            // And those whose homes lie dark beyond a station's lines where a
                            // line strung together would repay its stringing (M11a, eighth part).
                            .chain(&current_homes)
                            // And those whose heap grew large beside another's home (M11f,
                            // second part).
                            .chain(&heaps_near)
                            // And those who would carry theirs to a full tip (ADR-0038's
                            // amendment of 2026-11-30), as those whose heap grew large.
                            .chain(&tip_full)
                            // And those who walk further for a closing nobody suspects any
                            // longer (backlog D).
                            .chain(&walk_for_closings)
                            .filter_map(|&h| self.elder_of(h, now, params)),
                    )
                    // And whoever holds that a source sickens (M6a slice BA).
                    .chain(suspecting.iter().copied())
                    .chain(reached)
                    // And whoever holds an ideology whose program answers a problem before the
                    // village (M4c slice AG).
                    .chain(
                        self.ideologies
                            .held
                            .iter()
                            .filter(|h| {
                                ctx.catalog
                                    .ideologies
                                    .get(usize::from(h.ideology))
                                    .is_some_and(|d| {
                                        !d.program.is_empty() && issues.contains(&d.explains)
                                    })
                            })
                            .map(|h| h.holder),
                    )
                    // And, with periodic participation, each member whose turn this review is
                    // (the owner's decisions of 2026-12-10, item 7): one review in every
                    // `participation_every`, whatever reached them. One already weighing for
                    // another reason weighs once.
                    .chain(members.iter().map(|m| m.0).filter(|&p| {
                        periodic_turn(ctx.seed, p, day, pp.review_days, self.participation_every)
                    }))
                    .collect()
            };
        deliberators.sort_unstable();
        deliberators.dedup();
        deliberators.retain(|d| members.binary_search_by_key(d, |m| m.0).is_ok());
        // And the elders of households whose building raised a plan's issue (M8c slice CT,
        // second part), who weigh a plan alone unless something else reached them.
        let plan_only: Vec<PermanentId> = if self.every_adult_deliberates || founding.is_some() {
            Vec::new()
        } else {
            let mut v: Vec<PermanentId> = ground_homes
                .iter()
                .filter_map(|&h| self.elder_of(h, now, params))
                .filter(|e| deliberators.binary_search(e).is_err())
                .filter(|e| members.binary_search_by_key(e, |m| m.0).is_ok())
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        deliberators.extend(&plan_only);
        deliberators.sort_unstable();
        let tp = &params.ties;
        // What its gatherings decided within memory (M4c slice AF): each law and case, with the
        // stances taken there (open acclamation: those who came saw them), and who each kind of
        // body would admit now.
        // Only decisions the present custom made count: a change of custom is judged by how the
        // custom it would replace has decided, so a newly amended custom is not undone on the
        // strength of what an older one did (that let two camps toggle the custom week by week).
        let decisions = self.decisions_seen(ctx, pi);
        let polity = &self.polities[pi];
        let (current, polity_id) = (polity.body, polity.id);
        let admitted_by: Vec<Vec<PermanentId>> = Membership::ALL
            .iter()
            .map(|&m| {
                self.admitted(m, &adults, &ctx.land.fields, now, params)
                    .into_iter()
                    .map(|a| a.0)
                    .collect()
            })
            .collect();
        // Whether body `b` would have passed decision `s`: those of the stances it admits now,
        // by its rule (research 09-05 §1.4); a council by the stances of `sitters`, those its
        // sponsor expects would sit (M7a slice BO, ADR-0024 §6).
        let would_pass = |s: &Seen, b: &Body, sitters: Option<&[PermanentId]>| {
            if let (Some(seats), Some(sit)) = (b.seats, sitters) {
                let stances: Vec<(PermanentId, Stance)> =
                    s.stances.iter().map(|r| (r.0, r.2)).collect();
                return super::elections::council_would_pass(b, &seats, sit, &stances);
            }
            let admitted = &admitted_by[usize::from(b.members.code())];
            let (mut present, mut support, mut oppose) = (0, 0, 0);
            for &(p, _, stance, _) in &s.stances {
                if admitted.binary_search(&p).is_err() {
                    continue;
                }
                present += 1;
                match stance {
                    Stance::Support => support += 1,
                    Stance::Oppose => oppose += 1,
                    Stance::Abstain => {}
                }
            }
            b.decide(admitted.len() as u32, present, support, oppose) == Outcome::Passed
        };
        // The evenings a change of body would spare or ask, against the custom in force.
        let evenings = Evenings {
            admitted_by: &admitted_by,
            current,
            adults: &adults,
            evening: params.elections.w_evening / pp.w_gain.max(1e-9),
        };
        // What body `b` would bring household `h`, from decisions `seen` (research 09-02 §3.7,
        // 09-05 §1.2: a rule is judged by how it would have decided what was seen): each one it
        // would have turned the other way, at the household's stake in it. Judged afresh for the
        // one household, which only the debug checks of `rejudge` below still ask for.
        let amend_gain =
            |b: &Body, sitters: Option<&[PermanentId]>, h: PermanentId, seen: &[usize]| -> f64 {
                // The evenings it would spare the household or ask of it (ADR-0024 §6, M7a slice
                // BQ): those its people gave under the custom in force, less those a council would
                // ask of its people who would sit, an evening at a time.
                let those: Vec<&Seen> = seen.iter().map(|&i| &decisions[i]).collect();
                let saved = evenings.spared_nights(&those, b, sitters, &|hh| hh == h);
                saved
                    + seen
                        .iter()
                        .map(|&i| {
                            let s = &decisions[i];
                            let now_passes = would_pass(s, b, sitters);
                            if now_passes == s.passed {
                                return 0.0;
                            }
                            let stake = s.stances.iter().find(|r| r.1 == h).map_or(0.0, |r| r.3);
                            let sign = if now_passes { 1.0 } else { -1.0 };
                            sign * stake / pp.w_gain.max(1e-9)
                        })
                        .sum::<f64>()
            };
        // The same, for every household at once: how body `b` would have decided each of
        // decisions `which`, worked out once.
        let rejudge = |b: &Body,
                       sitters: Option<&[PermanentId]>,
                       which: &[usize],
                       own_evenings: bool|
         -> Rejudged {
            let mut turned = vec![0.0; decisions.len()];
            for &i in which {
                let now_passes = would_pass(&decisions[i], b, sitters);
                if now_passes != decisions[i].passed {
                    turned[i] = if now_passes { 1.0 } else { -1.0 };
                }
            }
            let those: Vec<&Seen> = which.iter().map(|&i| &decisions[i]).collect();
            Rejudged {
                turned,
                spared: evenings.spared_each(&those, b, sitters, own_evenings),
            }
        };
        let by_decision: Vec<SeenBy> = decisions.iter().map(SeenBy::of).collect();
        // The decisions those `seen` saw, by reading every stance: for the debug checks.
        let seen_by = |seen: &dyn Fn(PermanentId, PermanentId) -> bool| -> Vec<usize> {
            decisions
                .iter()
                .enumerate()
                .filter(|(_, s)| s.stances.iter().any(|r| seen(r.0, r.1)))
                .map(|(i, _)| i)
                .collect()
        };
        let deliberator = RuleDeliberator { params: pp };
        let policies = &ctx.catalog.policies;
        let gain_of = |m: &MoveOption, h: PermanentId| fc.gain(m, h, policies, params);
        // While it is founding, the laws the old custom made, each as the move it would be were
        // it proposed now (M4c slice AI): what ending one brings a household is what keeping it
        // would bring, lost.
        let kept: Vec<(PermanentId, MoveOption)> = founding.map_or_else(Vec::new, |since| {
            self.inherited(pi, since)
                .into_iter()
                .map(|l| {
                    let m = MoveOption {
                        policy: l.policy,
                        levy_share: f64::from(l.levy_share),
                        issue: l.issue,
                        nominee: l.holder,
                        sanction: l.sanction,
                        hours: l.hours,
                        body: None,
                        ends: None,
                        target: l.target,
                        // A closing names its source, and a well its site (M6a slice BA).
                        site: match self.polities[pi].closure_of(l.id) {
                            Some(crate::uses::Place::Source(cell)) => Some(cell),
                            _ => self.polities[pi]
                                .well_site_of(l.id)
                                .map(|s| s.cell)
                                .or_else(|| {
                                    self.polities[pi]
                                        .bank_site_of(l.id)
                                        .or_else(|| {
                                            self.polities[pi].kept_bank_of(l.id).map(|k| k.1)
                                        })
                                        .map(|s| super::levees::bank_cell(ctx.map, &s))
                                }),
                        },
                        own_gain: 0.0,
                        followers_gain: 0.0,
                        support: 0.5,
                    };
                    (l.id, m)
                })
                .collect()
        });
        // And each closing nobody of it suspects any longer, as the move it was (backlog D):
        // ending it brings a household what keeping it would, lost.
        let mut kept = kept;
        for &(law, cell) in &unsuspected {
            if kept.iter().any(|k| k.0 == law) {
                continue;
            }
            let Some(l) = self.polities[pi].laws.iter().find(|l| l.id == law) else {
                continue;
            };
            kept.push((
                law,
                MoveOption {
                    policy: l.policy,
                    levy_share: 0.0,
                    issue: l.issue,
                    nominee: None,
                    sanction: l.sanction,
                    hours: l.hours,
                    body: None,
                    ends: None,
                    target: None,
                    site: Some(cell),
                    own_gain: 0.0,
                    followers_gain: 0.0,
                    support: 0.5,
                },
            ));
        }
        let ended = |m: &MoveOption| m.ends.and_then(|e| kept.iter().find(|k| k.0 == e));
        // Those who keep the watch now (M4c slice AI).
        let watching: Vec<PermanentId> = self.polities[pi].watchers().map(|w| w.0).collect();
        let held = |m: &MoveOption, h: PermanentId| ended(m).map_or(0.0, |k| gain_of(&k.1, h));
        // The laws in force, each as the move it would be were it proposed now: what a law of the
        // same kind and another template put in its place is weighed against (another forum,
        // debts heard, a mint; before, such a replacement was forecast at nothing, and chosen by
        // the draw alone where its issue was open).
        let standing: Vec<(PermanentId, PolicyKind, MoveOption)> = self.polities[pi]
            .laws
            .iter()
            .filter(|l| l.status == LawStatus::InForce)
            .map(|l| {
                (
                    l.id,
                    l.kind,
                    MoveOption {
                        policy: l.policy,
                        levy_share: f64::from(l.levy_share),
                        issue: l.issue,
                        nominee: l.holder,
                        sanction: l.sanction,
                        hours: l.hours,
                        body: None,
                        ends: None,
                        site: None,
                        target: l.target,
                        own_gain: 0.0,
                        followers_gain: 0.0,
                        support: 0.5,
                    },
                )
            })
            .collect();
        let replaced = |m: &MoveOption| {
            let e = m.ends?;
            let kind = policies.get(usize::from(m.policy))?.kind;
            standing
                .iter()
                .find(|s| s.0 == e && s.1 == kind && s.2.policy != m.policy)
                .map(|s| (s.0, &s.2))
        };
        let replacing = |m: &MoveOption, h: PermanentId| {
            replaced(m).map(|(old, kept)| fc.replacing(m, kept, old, h, policies, params))
        };
        // What each limit a template offers, not in force, would bring each household (M7b slice
        // BT, ADR-0025 §3): half what ending the laws in force it forbids would, for the chance a
        // challenge of each would be found (nothing for a law it is better off under).
        let latitude = params.latitude_deg;
        let limit_gains: Vec<(u16, Vec<(PermanentId, f64)>)> = policies
            .iter()
            .enumerate()
            .filter_map(|(k, def)| {
                let lim = def
                    .limit
                    .as_ref()
                    .filter(|_| def.kind == PolicyKind::Limit)?;
                let in_force = self.polities[pi]
                    .laws
                    .iter()
                    .any(|l| usize::from(l.policy) == k && l.status == LawStatus::InForce);
                if in_force {
                    return None;
                }
                let breached: Vec<MoveOption> = self.polities[pi]
                    .laws
                    .iter()
                    .filter(|l| l.status == LawStatus::InForce)
                    .filter(|l| {
                        lim.reading(l.kind, l.hours, f64::from(l.levy_share), latitude)
                            .is_some_and(|r| r > 0.0)
                    })
                    .map(|l| MoveOption {
                        policy: l.policy,
                        levy_share: f64::from(l.levy_share),
                        issue: l.issue,
                        nominee: l.holder,
                        sanction: l.sanction,
                        hours: l.hours,
                        body: None,
                        ends: None,
                        target: l.target,
                        site: None,
                        own_gain: 0.0,
                        followers_gain: 0.0,
                        support: 0.5,
                    })
                    .collect();
                if breached.is_empty() {
                    return None;
                }
                let gains = outlooks
                    .iter()
                    .map(|(h, _)| {
                        let g: f64 = breached.iter().map(|m| (-gain_of(m, *h)).max(0.0)).sum();
                        (*h, 0.5 * g)
                    })
                    .collect();
                Some((k as u16, gains))
            })
            .collect();
        let limit_gain = |m: &MoveOption, h: PermanentId| {
            limit_gains
                .iter()
                .find(|l| l.0 == m.policy)
                .and_then(|l| l.1.iter().find(|g| g.0 == h))
                .map(|g| g.1)
        };
        // Who regards those who weigh, read once the first of them has a move to weigh.
        let mut regards: Option<Vec<(PermanentId, usize, f64)>> = None;
        for &d in &deliberators {
            let Some(own) = members
                .binary_search_by_key(&d, |m| m.0)
                .ok()
                .map(|i| members[i].1)
            else {
                continue;
            };
            // The moves open to them: each level of a store, and a keeper of their choosing:
            // themselves if their roof would do, or whoever under a roof they regard most.
            let mut moves = Vec::new();
            // With the laws the ideologies they hold propose for a problem before the village, at
            // the issue each explains (M4c slice AG).
            let mut wants = open.clone();
            for (k, issue) in self.programs_of(ctx, d, &issues) {
                let in_force = self.polities[pi]
                    .laws
                    .iter()
                    .any(|l| l.policy == k && l.status == LawStatus::InForce);
                if !in_force && !wants.iter().any(|w| w.0 == k) {
                    wants.push((k, issue));
                }
            }
            for &(k, issue) in &wants {
                let def = &ctx.catalog.policies[usize::from(k)];
                let blank = MoveOption {
                    policy: k,
                    levy_share: 0.0,
                    issue,
                    nominee: None,
                    sanction: Default::default(),
                    hours: (0, 0),
                    body: None,
                    ends: None,
                    site: None,
                    target: None,
                    own_gain: 0.0,
                    followers_gain: 0.0,
                    support: 0.5,
                };
                match def.kind {
                    PolicyKind::CommonStore => {
                        for &share in &def.levy_shares {
                            moves.push(MoveOption {
                                levy_share: share,
                                ..blank
                            });
                        }
                    }
                    PolicyKind::AgainstTaking | PolicyKind::AgainstRaiding => {
                        for &sanction in &def.bundles {
                            moves.push(MoveOption { sanction, ..blank });
                        }
                    }
                    // Against counterfeiting (M10d slice EK, third part): its bundles, only where
                    // false notes were found.
                    PolicyKind::AgainstCounterfeiting => {
                        if self.false_found_in(ctx, pi).next().is_some() {
                            for &sanction in &def.bundles {
                                moves.push(MoveOption { sanction, ..blank });
                            }
                        }
                    }
                    // A band against the settlement whose people raided their household lately,
                    // as its members know it, led by the one who proposes it (M6c slice BJ).
                    // Not while their polity's word against raiding that settlement is in force,
                    // as they know it (M6c slice BL), nor against a settlement their own polity
                    // holds: once taken in, its people are members (M6c slice BM). Only one of
                    // an age to go with a band proposes leading one: a law naming a leader who
                    // cannot go would lapse the midnight it passed (the M6c demo's probe: every
                    // such law of its world, 17, named a proposer of 67 to 69).
                    PolicyKind::SendBand => {
                        let since = day - i64::from(params.crime.remember_days);
                        let bp = &params.bands;
                        let can_lead = self
                            .person(d)
                            .map(|p| p.age_years(ctx.now))
                            .is_some_and(|a| bp.can_go(a));
                        if let Some(at) = self
                            .raiders_known(own, since)
                            .filter(|_| can_lead)
                            .filter(|&at| !self.polities[pi].holds(Some(at)))
                            .filter(|&at| self.word_against_raiding(d, at).is_none())
                        {
                            moves.push(MoveOption {
                                nominee: Some(d),
                                target: Some(at),
                                ..blank
                            });
                        }
                    }
                    // The settlement a band its law sent holds (M6c slice BM).
                    PolicyKind::Annex => {
                        if let Some((at, _)) = self.held_by(pi) {
                            moves.push(MoveOption {
                                target: Some(at),
                                ..blank
                            });
                        }
                    }
                    PolicyKind::Curfew => {
                        for &hours in &def.hours {
                            moves.push(MoveOption { hours, ..blank });
                        }
                    }
                    // Lending from the store (M7d slice CC): one law, its terms the template's.
                    PolicyKind::LendFromStore => moves.push(blank),
                    // Pay for common work (M7d slice CE3a): one law, its rate the template's.
                    PolicyKind::PayWork => moves.push(blank),
                    // Legal tender and redemption suspended (M10d slice EJ, third part): one law;
                    // legal tender only where the store takes its own notes for dues.
                    PolicyKind::LegalTender => {
                        if self.notes_dues_medium(ctx, pi).is_some() {
                            moves.push(blank);
                        }
                    }
                    PolicyKind::SuspendRedemption => moves.push(blank),
                    // Debts heard (M7d slice CB): one law, its remedy the template's; it
                    // replaces a law of debts heard of another template in force.
                    // Bearer heard likewise (M10d slice EI, third part), and notes issued (slice
                    // EJ).
                    k @ (PolicyKind::DebtsHeard
                    | PolicyKind::BearerHeard
                    | PolicyKind::IssueNotes) => {
                        let ends = self.polities[pi]
                            .laws
                            .iter()
                            .find(|l| l.kind == k && l.status == LawStatus::InForce)
                            .map(|l| l.id);
                        moves.push(MoveOption { ends, ..blank });
                    }
                    // A duty at each rate the template offers (M7c slice BV), naming as its
                    // collector, where the template has one, the adult the deliberator regards
                    // most, themselves included (M7c slice BY: favour in naming, as built).
                    PolicyKind::Duty => {
                        let collector = def.duty.is_some_and(|u| u.collector).then(|| {
                            adults
                                .iter()
                                .map(|a| a.0)
                                .map(|c| {
                                    let r = if c == d {
                                        1.0
                                    } else {
                                        self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                    };
                                    (r, c)
                                })
                                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
                                .map(|x| x.1)
                        });
                        for &share in &def.levy_shares {
                            moves.push(MoveOption {
                                levy_share: share,
                                nominee: collector.flatten(),
                                ..blank
                            });
                        }
                    }
                    // An embargo on the settlement its people bought most from within a year, of
                    // those whose markets the deliberator's household holds a report of, and not
                    // one the polity holds (M7c slice BV).
                    PolicyKind::Embargo => {
                        let settlement = self.polities[pi].settlement;
                        let reports = self.reports.of(own);
                        let mut by_market: Vec<(PermanentId, f64)> = Vec::new();
                        for b in self.bought_away(settlement, day - DAYS_PER_YEAR) {
                            if self.polities[pi].holds(Some(b.market))
                                || !reports.iter().any(|r| r.market == b.market)
                            {
                                continue;
                            }
                            match by_market.iter_mut().find(|m| m.0 == b.market) {
                                Some(m) => m.1 += b.units,
                                None => by_market.push((b.market, b.units)),
                            }
                        }
                        if let Some((at, _)) = by_market
                            .into_iter()
                            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                        {
                            moves.push(MoveOption {
                                target: Some(at),
                                ..blank
                            });
                        }
                    }
                    // Recognition of each organization by stake someone of the deliberator's
                    // household belongs to that no law in force of the polity recognizes (M7c
                    // slice BW).
                    PolicyKind::Recognize => {
                        for org in self.stake_organizations_of(own) {
                            if !self.recognizes(pi, org) {
                                moves.push(MoveOption {
                                    target: Some(org),
                                    ..blank
                                });
                            }
                        }
                    }
                    // A privilege, with each bundle a finding of a breach may impose, for each
                    // organization by stake of the template's purpose someone of the
                    // deliberator's household belongs to, that the polity recognizes and that no
                    // law in force of the template names (M7c slice BX).
                    PolicyKind::Privilege => {
                        let Some(g) = def.privilege else {
                            continue;
                        };
                        for org in self.stake_organizations_of(own) {
                            let fits = self
                                .factions
                                .get(org)
                                .and_then(|f| f.stake)
                                .is_some_and(|s| s.purpose == g.purpose);
                            let held = self.polities[pi].laws.iter().any(|l| {
                                l.policy == k
                                    && l.status == LawStatus::InForce
                                    && l.target == Some(org)
                            });
                            if fits && !held && self.recognizes(pi, org) {
                                for &sanction in &def.bundles {
                                    moves.push(MoveOption {
                                        target: Some(org),
                                        sanction,
                                        ..blank
                                    });
                                }
                            }
                        }
                    }
                    // An office filled by lot names nobody: the lot draws among those who put
                    // their names in once it passes (M7a slice BN).
                    PolicyKind::KeepStore
                    | PolicyKind::KeepWatch
                    | PolicyKind::Mint
                    | PolicyKind::LightStreets
                    | PolicyKind::KeepSchool
                    | PolicyKind::KeepRegister
                        if def.tenure.is_some_and(|t| t.by_lot) =>
                    {
                        moves.push(MoveOption {
                            ends: self.replaced_by(pi, def.kind, k),
                            ..blank
                        });
                    }
                    // A mint, its keeper whoever of the settlement who can work its recipe they
                    // regard most, themselves first (M7d slice CE2b).
                    PolicyKind::Mint => {
                        let technique = def
                            .mint
                            .and_then(|m| ctx.catalog.recipes.get(m.recipe))
                            .and_then(|r| r.technique);
                        let barred = self.term_barred(pi, k, def);
                        let pick = adults
                            .iter()
                            .map(|&(c, _)| c)
                            .filter(|&c| Some(c) != barred)
                            .filter(|&c| {
                                self.person(c)
                                    .is_some_and(|p| technique.is_none_or(|t| p.knows(t)))
                            })
                            .map(|c| {
                                let r = if c == d {
                                    1.0
                                } else {
                                    self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                };
                                (r, c)
                            })
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, c)) = pick {
                            moves.push(MoveOption {
                                nominee: Some(c),
                                ends: self.replaced_by(pi, def.kind, k),
                                ..blank
                            });
                        }
                    }
                    PolicyKind::KeepStore => {
                        let barred = self.term_barred(pi, k, def);
                        let pick = roofed
                            .iter()
                            .filter(|&&c| Some(c) != barred)
                            .map(|&c| {
                                let r = if c == d {
                                    1.0
                                } else {
                                    self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                };
                                (r, c)
                            })
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, c)) = pick {
                            moves.push(MoveOption {
                                nominee: Some(c),
                                ..blank
                            });
                        }
                    }
                    // An amendment answers no settlement's issue: it is weighed below.
                    PolicyKind::AmendBody => {}
                    // A claim names the places where the settlement's people saw outsiders at
                    // work (M5c slice AT): one move, its places fixed when it is proposed.
                    PolicyKind::ClaimPlace => moves.push(blank),
                    // The stubble kept for those who cannot earn, where any of the settlement's
                    // people who could earn the harvest wage gleaned (§8 17, fourth, slice 2).
                    // A finding of a breach imposes the template's bundle, if it names one (§8 19,
                    // seventh, slice 2), as a plan's does.
                    PolicyKind::KeepStubble => {
                        if !fc.stubble.is_empty() {
                            moves.push(MoveOption {
                                sanction: def.bundles.first().copied().unwrap_or_default(),
                                ..blank
                            });
                        }
                    }
                    // A crossing at one of the sites their own household wades, the three it
                    // wades most (M5c slice AW, step three).
                    PolicyKind::BuildCrossing => {
                        let mut mine: Vec<(f64, u32)> = fc
                            .sites
                            .iter()
                            .map(|p| (p.wades_of(own), p.site.cell))
                            .filter(|w| w.0 > 0.0)
                            .collect();
                        mine.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                        for &(_, cell) in mine.iter().take(PUBLIC_SITES_WEIGHED) {
                            moves.push(MoveOption {
                                site: Some(cell),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // The closing of each source they hold sickens that none in force closes
                    // (M6a slice BA, step four).
                    PolicyKind::CloseSource => {
                        let closed = self.polities[pi].closed_now();
                        for s in self.word.suspicions_of(d) {
                            if let crate::uses::Place::Source(cell) = s.source
                                && closed.binary_search_by_key(&s.source, |c| c.0).is_err()
                            {
                                moves.push(MoveOption {
                                    site: Some(cell),
                                    target: None,
                                    ..blank
                                });
                            }
                        }
                    }
                    // A well beside the hearth, where the settlement's people could dig one
                    // together (M6a slice BA, step four).
                    PolicyKind::DigWell => {
                        if let Some(p) = &fc.well {
                            moves.push(MoveOption {
                                site: Some(p.site.cell),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // A flood bank, where the settlement's people could build one together (M6b
                    // slice BG), named by the cell at its middle.
                    PolicyKind::BuildBank => {
                        if let Some(p) = &fc.bank {
                            moves.push(MoveOption {
                                site: Some(p.cell(ctx.map)),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // A passing place, where the settlement's people could clear one together
                    // (M8b slice CQ, third part), named by its cell.
                    PolicyKind::BuildWay => {
                        if let Some(p) = &fc.way {
                            moves.push(MoveOption {
                                site: Some(p.cell),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // A line laid together from a pit (M10b slice DX, third part), named by the
                    // pit's cell.
                    PolicyKind::BuildLine => {
                        if let Some(p) = &fc.line {
                            moves.push(MoveOption {
                                site: Some(p.cell),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // A line of current strung together from a station (M11a, eighth part),
                    // named by the home cell it runs to, the station its target.
                    PolicyKind::LayCurrent => {
                        if let Some((station, p)) = &fc.current {
                            moves.push(MoveOption {
                                site: Some(p.cell),
                                target: Some(*station),
                                ..blank
                            });
                        }
                    }
                    // A building raised together, put forward only by someone who knows how to
                    // build its program, where its loss is measured (M8d slice DC).
                    PolicyKind::RaiseBuilding => {
                        let knows = def
                            .raise
                            .and_then(|r| ctx.catalog.buildings.get(r.program))
                            .is_some_and(|b| {
                                b.technique
                                    .is_none_or(|t| self.person(d).is_some_and(|p| p.knows(t)))
                            });
                        if knows && fc.raises.iter().any(|r| r.policy == k) {
                            moves.push(MoveOption {
                                site: None,
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // A plan, put forward only by someone who knows how to lay ground out (M8c
                    // slice CT, second part; ADR-0030 §2): each layout laid, named by its code.
                    // Proposed, it replaces the plan in force, if one is, as its next version.
                    PolicyKind::Plan => {
                        let knows = def.plan.as_ref().is_some_and(|g| {
                            g.needs
                                .is_none_or(|t| self.person(d).is_some_and(|p| p.knows(t)))
                        });
                        // Its sponsor would keep it: stake its parcels and give them (M8c slice CU);
                        // a finding of building on its reserved ground imposes the template's
                        // bundle, if it names one (M8c slice CV).
                        let sanction = def.bundles.first().copied().unwrap_or_default();
                        for p in fc.plans.iter().filter(|p| p.policy == k && knows) {
                            moves.push(MoveOption {
                                site: Some(p.code),
                                target: None,
                                nominee: Some(d),
                                sanction,
                                ..blank
                            });
                        }
                    }
                    // A palisade round the hearth (M6c slice BK), named by the hearth's cell.
                    PolicyKind::Enclose => {
                        if let Some(p) = &fc.enclosure {
                            moves.push(MoveOption {
                                site: Some(cell_of(ctx.map, p.site.centre) as u32),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // Keeping a bank the polity built that wants mending (M6b slice BG), named
                    // by the cell at its middle.
                    PolicyKind::KeepBank => {
                        if let Some(p) = &fc.worn {
                            moves.push(MoveOption {
                                site: Some(p.cell_at),
                                target: None,
                                ..blank
                            });
                        }
                    }
                    // A rule for building, put forward only by someone who knows the technique
                    // it needs (M6b slice BH; research 11-09 §1.4: remedies come from known
                    // techniques).
                    PolicyKind::BuildingRule => {
                        let knows = def.rule.as_ref().is_some_and(|r| {
                            r.needs
                                .is_none_or(|t| self.person(d).is_some_and(|p| p.knows(t)))
                        });
                        if knows {
                            moves.push(blank);
                        }
                    }
                    // Seeking terms with another polity is weighed apart, after these (M5c
                    // slice AU): it is a meeting before it is a law.
                    PolicyKind::Agreement => {}
                    // A limit is weighed only as an amendment is (M7b slice BT).
                    PolicyKind::Limit => {}
                    // A forum (M7b slice BR): one holder the sponsor regards most, themselves at
                    // full regard, or nobody where a lot draws them; a panel or the elders name
                    // nobody.
                    PolicyKind::HearCases => {
                        // In place of the forum in force, if one is (M7b slice BS).
                        let blank = MoveOption {
                            ends: self.polities[pi]
                                .laws
                                .iter()
                                .find(|l| {
                                    l.kind == PolicyKind::HearCases
                                        && l.status == LawStatus::InForce
                                })
                                .map(|l| l.id),
                            ..blank
                        };
                        if let Some(nominee) = self.hearer_nominee(ctx, pi, k, d, &adults) {
                            moves.push(MoveOption { nominee, ..blank });
                        }
                    }
                    // While founding, an end to each law the old custom made (M4c slice AI): a
                    // store's levy ends as a petition would end it, the store giving what it
                    // holds; any other law is repealed. And an end to each closing whose source
                    // nobody suspects any longer, for that (backlog D).
                    PolicyKind::Repeal => {
                        for (e, k) in &kept {
                            let store = policies
                                .get(usize::from(k.policy))
                                .is_some_and(|d| d.kind == PolicyKind::CommonStore);
                            let issue = if unsuspected.iter().any(|u| u.0 == *e)
                                && issues.contains(&IssueKind::ClosingUnsuspected)
                            {
                                IssueKind::ClosingUnsuspected
                            } else if founding.is_some() {
                                blank.issue
                            } else {
                                continue;
                            };
                            moves.push(if store {
                                MoveOption {
                                    policy: k.policy,
                                    ends: Some(*e),
                                    issue,
                                    ..blank
                                }
                            } else {
                                MoveOption {
                                    ends: Some(*e),
                                    issue,
                                    ..blank
                                }
                            });
                        }
                    }
                    // A watch: the adult they regard most, themselves at full regard (M4b slice
                    // AC), of those who do not keep it already (M4c slice AI).
                    PolicyKind::KeepWatch => {
                        let barred = self.term_barred(pi, k, def);
                        let pick = adults
                            .iter()
                            .filter(|&&(c, _)| !watching.contains(&c) && Some(c) != barred)
                            .map(|&(c, _)| {
                                let r = if c == d {
                                    1.0
                                } else {
                                    self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                };
                                (r, c)
                            })
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, c)) = pick {
                            moves.push(MoveOption {
                                nominee: Some(c),
                                ..blank
                            });
                        }
                    }
                    // A lamplighter (M10b slice DY, fourth part, third step), named as a watch
                    // is: the adult they regard most, themselves at full regard.
                    PolicyKind::LightStreets => {
                        let barred = self.term_barred(pi, k, def);
                        let pick = adults
                            .iter()
                            .filter(|&&(c, _)| Some(c) != barred)
                            .map(|&(c, _)| {
                                let r = if c == d {
                                    1.0
                                } else {
                                    self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                };
                                (r, c)
                            })
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, c)) = pick {
                            moves.push(MoveOption {
                                nominee: Some(c),
                                ..blank
                            });
                        }
                    }
                    // A licence asking a treatment someone of them knows of a disease one of theirs
                    // died of in unknowing paid care (M10c slice EC, third part).
                    // Clearing middens (M10c slice EE, third part): where they suspect a source of
                    // water.
                    PolicyKind::ClearMiddens => {
                        if !self.word.suspicions_of(d).is_empty() {
                            moves.push(blank);
                        }
                    }
                    // A sewer laid together (ADR-0041 §3), named by its head cell: where they
                    // suspect a source of water, or a heap grew large beside another's home, and
                    // a sewer falling to the river would spare those beside it more than its work.
                    PolicyKind::LaySewer => {
                        if let Some(p) = &fc.sewer {
                            let issue = if !self.word.suspicions_of(d).is_empty() {
                                Some(IssueKind::SourceSuspected)
                            } else if issues.contains(&IssueKind::HeapsNear) {
                                Some(IssueKind::HeapsNear)
                            } else {
                                None
                            };
                            if let Some(issue) = issue {
                                moves.push(MoveOption {
                                    issue,
                                    site: Some(p.cell),
                                    target: None,
                                    ..blank
                                });
                            }
                        }
                    }
                    // Refuse carried to a tip (M11f, second part; ADR-0038 §3): where they
                    // suspect a source of water, or a heap grew large beside another's home; and
                    // another tip, sited clear of the full one's ground, where every tip the laws
                    // in force name is full (ADR-0038's amendment of 2026-11-30).
                    PolicyKind::RefuseToTip => {
                        if issues.contains(&IssueKind::TipFull) {
                            moves.push(MoveOption {
                                issue: IssueKind::TipFull,
                                ..blank
                            });
                        } else if !self.word.suspicions_of(d).is_empty() {
                            moves.push(MoveOption {
                                issue: IssueKind::SourceSuspected,
                                ..blank
                            });
                        } else if issues.contains(&IssueKind::HeapsNear) {
                            moves.push(MoveOption {
                                issue: IssueKind::HeapsNear,
                                ..blank
                            });
                        }
                    }
                    // Refuse collected by law (M11f, third part; ADR-0038 §4): as carrying refuse
                    // to a tip, and only where the polity keeps an open tip.
                    PolicyKind::CollectRefuse => {
                        let open = self.round_tip(ctx, pi).is_some();
                        if open && !self.word.suspicions_of(d).is_empty() {
                            moves.push(MoveOption {
                                issue: IssueKind::SourceSuspected,
                                ..blank
                            });
                        } else if open && issues.contains(&IssueKind::HeapsNear) {
                            moves.push(MoveOption {
                                issue: IssueKind::HeapsNear,
                                ..blank
                            });
                        }
                    }
                    // A covered tip (ADR-0038 §6's covering): where the polity keeps an open tip
                    // and they suspect a source of water.
                    PolicyKind::CoverTip => {
                        if self.kept_tip(pi).is_some() && !self.word.suspicions_of(d).is_empty() {
                            moves.push(MoveOption {
                                issue: IssueKind::SourceSuspected,
                                ..blank
                            });
                        }
                    }
                    // Keeping the sick apart (M10c slice EE, first part): where one of theirs died
                    // of a sickness passing at home or in company within the year.
                    PolicyKind::KeepApart => {
                        if !self.contagion_deaths(ctx, &households).is_empty() {
                            moves.push(blank);
                        }
                    }
                    PolicyKind::Licence => {
                        let asks = def.licence.as_ref().map(|l| l.technique);
                        if asks.is_some_and(|t| {
                            self.unknowing_cures(ctx, &households, &adults).contains(&t)
                        }) {
                            moves.push(blank);
                        }
                    }
                    // A registrar (M10c slice EE, second part): of the adults who know what the
                    // office asks, the one they regard most, themselves at full regard.
                    PolicyKind::KeepRegister => {
                        let barred = self.term_barred(pi, k, def);
                        let pick = adults
                            .iter()
                            .filter(|&&(c, _)| Some(c) != barred)
                            .filter(|&&(c, _)| {
                                def.holder_needs
                                    .is_none_or(|t| self.person(c).is_some_and(|p| p.knows(t)))
                            })
                            .map(|&(c, _)| {
                                let r = if c == d {
                                    1.0
                                } else {
                                    self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                };
                                (r, c)
                            })
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, c)) = pick {
                            moves.push(MoveOption {
                                nominee: Some(c),
                                ..blank
                            });
                        }
                    }
                    // A schoolteacher (M10c slice EB, third part): of the adults who know the
                    // technique most wanted, the one they regard most, themselves at full regard.
                    PolicyKind::KeepSchool => {
                        let barred = self.term_barred(pi, k, def);
                        let wanted = self.school_technique(ctx, &households, &adults);
                        let pick = adults
                            .iter()
                            .filter(|&&(c, _)| Some(c) != barred)
                            .filter(|&&(c, _)| {
                                wanted.is_some_and(|t| self.person(c).is_some_and(|p| p.knows(t)))
                            })
                            .map(|&(c, _)| {
                                let r = if c == d {
                                    1.0
                                } else {
                                    self.ties.regard(d, c, day, tp).clamp(0.0, 1.0)
                                };
                                (r, c)
                            })
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, c)) = pick {
                            moves.push(MoveOption {
                                nominee: Some(c),
                                ..blank
                            });
                        }
                    }
                }
            }
            // An amendment of the custom (M4c slice AF): open to one whom a gathering they came
            // to within memory overruled, or who holds a grievance against the gathering; each
            // body a template offers that differs from the custom and would keep them in it.
            let seen_d: Vec<usize> = (0..by_decision.len())
                .filter(|&i| !by_decision[i].stances_of(d).is_empty())
                .collect();
            debug_assert_eq!(seen_d, seen_by(&|p, _| p == d), "what {d} was at");
            // Those the sponsor expects would sit in each council they weigh (M7a slice BO).
            let mut sat: Vec<(Body, Vec<PermanentId>)> = Vec::new();
            let overruled = seen_d.iter().any(|&i| {
                let passed = decisions[i].passed;
                by_decision[i].stances_of(d).iter().any(|r| match r.1 {
                    Stance::Support => !passed,
                    Stance::Oppose => passed,
                    Stance::Abstain => false,
                })
            }) || self
                .word
                .grievances_of(d)
                .any(|g| g.blamed == Blamed::Body(polity_id) && g.unresolved_days > 0.0);
            if overruled {
                // A limit, as an amendment is (M7b slice BT, ADR-0025 §3): one forbidding a law in
                // force.
                for (k, _) in &limit_gains {
                    moves.push(MoveOption {
                        policy: *k,
                        levy_share: 0.0,
                        issue: IssueKind::Overruled,
                        nominee: None,
                        sanction: Default::default(),
                        hours: (0, 0),
                        body: None,
                        ends: None,
                        site: None,
                        target: None,
                        own_gain: 0.0,
                        followers_gain: 0.0,
                        support: 0.5,
                    });
                }
                for (k, def) in ctx.catalog.policies.iter().enumerate() {
                    if def.kind != PolicyKind::AmendBody {
                        continue;
                    }
                    for &b in &def.bodies {
                        // Seats shared among settlements only where the polity holds several
                        // (M7a slice BQ).
                        if b.seats.is_some_and(|s| s.by_settlement)
                            && self.polities[pi].held.is_empty()
                        {
                            continue;
                        }
                        // A council keeps them in it if they may stand for it (M7a slice
                        // BO): its electorate.
                        let gate = b.seats.map_or(b.members, |s| s.electorate);
                        let keeps = admitted_by[usize::from(gate.code())]
                            .binary_search(&d)
                            .is_ok();
                        // One change at a time (research 09-05 §2.3: a sponsor weighs a few
                        // alternatives; §3.9: reform changes a gate within the procedure).
                        if b.changes_from(&current) == 1 && keeps {
                            if let Some(seats) = b.seats {
                                let electorate = &admitted_by[usize::from(seats.electorate.code())];
                                sat.push((
                                    b,
                                    self.forecast_sitters(ctx, pi, &seats, electorate, d),
                                ));
                            }
                            moves.push(MoveOption {
                                policy: k as u16,
                                levy_share: 0.0,
                                issue: IssueKind::Overruled,
                                nominee: None,
                                sanction: Default::default(),
                                hours: (0, 0),
                                body: Some(b),
                                ends: None,
                                site: None,
                                target: None,
                                own_gain: 0.0,
                                followers_gain: 0.0,
                                support: 0.5,
                            });
                        }
                    }
                }
            }
            let sitters_of = |b: &Body| sat.iter().find(|x| x.0 == *b).map(|x| x.1.as_slice());
            if plan_only.binary_search(&d).is_ok() {
                moves.retain(|m| {
                    policies
                        .get(usize::from(m.policy))
                        .is_some_and(|x| x.kind == PolicyKind::Plan)
                });
            }
            // Those who regard them and those they know: nobody else's lot counts below.
            let near = if moves.is_empty() {
                Vec::new()
            } else {
                let regards = regards
                    .get_or_insert_with(|| self.regards_for(&members, &deliberators, day, tp));
                self.counted_on(&members, regards, d, day, tp)
            };
            debug_assert!(
                moves.is_empty()
                    || near
                        .iter()
                        .copied()
                        .eq(members.iter().filter(|x| x.0 != d).filter_map(|&(a, h)| {
                            let regard = self.ties.regard(a, d, day, tp).clamp(0.0, 1.0);
                            let known = self.ties.known(d, a, day, tp) > 0.0;
                            (regard > 0.0 || known).then_some((a, h, regard, known))
                        })),
                "who {d} counts on, against a scan of every member"
            );
            for m in &mut moves {
                // A body is judged once, then read for each household.
                let judged = m.body.map(|b| rejudge(&b, sitters_of(&b), &seen_d, false));
                let gain_for = |m: &MoveOption, h: PermanentId| match (&judged, m.ends) {
                    (Some(j), _) => {
                        let gain = j.gain(h, seen_d.iter().copied(), &by_decision, pp.w_gain);
                        debug_assert!(
                            m.body.is_some_and(
                                |b| gain == amend_gain(&b, sitters_of(&b), h, &seen_d)
                            ),
                            "what a change of the custom brings {h}, against judging it afresh"
                        );
                        gain
                    }
                    (None, Some(_)) => replacing(m, h).unwrap_or_else(|| -held(m, h)),
                    (None, None) => limit_gain(m, h).unwrap_or_else(|| gain_of(m, h)),
                };
                // Those who regard them, by how much; and those they know, by where they would
                // stand with them as its sponsor (or with the one it names).
                let face = m.nominee.unwrap_or(d);
                let (mut weighed, mut weight, mut support, mut oppose) = (0.0, 0.0, 0, 0);
                for &(a, h, regard, known) in &near {
                    let gain = gain_for(m, h);
                    if regard > 0.0 {
                        weighed += regard * gain;
                        weight += regard;
                    }
                    if known {
                        let to_face = if face == a {
                            1.0
                        } else {
                            self.ties.regard(a, face, day, tp)
                        };
                        match crate::polity::stance(pp.w_gain * gain, to_face, pp).0 {
                            Stance::Support => support += 1,
                            Stance::Oppose => oppose += 1,
                            Stance::Abstain => {}
                        }
                    }
                }
                // What it does to what they hold dear weighs beside their household's lot (M4c
                // slice AG); nobody sees another's, so those they count on are judged by their
                // households' lots alone.
                // And the ideology they hold that proposes it, if one does (M4c slice AG). An
                // end to a law weighs what that law does to them, turned about (M4c slice AI).
                // A law put in place of another of its kind weighs what it does to them over what
                // that one does.
                let dear = |policy: u16| {
                    self.value_points(ctx, d, policy)
                        + self.creed_for(ctx, d, policy).map_or(0.0, |c| c.1)
                };
                let points = match (replaced(m), ended(m)) {
                    (Some((_, kept)), _) => dear(m.policy) - dear(kept.policy),
                    (None, Some(k)) => -dear(k.1.policy),
                    (None, None) => dear(m.policy),
                };
                m.own_gain = gain_for(m, own) + points / pp.w_gain.max(1e-9);
                m.followers_gain = if weight > 0.0 { weighed / weight } else { 0.0 };
                m.support = if support + oppose > 0 {
                    f64::from(support) / f64::from(support + oppose)
                } else {
                    0.5
                };
                // What they saw (research 09-05 §1.2: a sponsor weighs expected success): one who
                // came to a gathering that decided the same proposal, within memory, expects no
                // more support for it than it got there, and none from one that could not decide.
                let seen = self.polities[pi]
                    .laws
                    .iter()
                    .rev()
                    .filter(|l| {
                        l.policy == m.policy
                            && l.holder == m.nominee
                            && l.sanction == m.sanction
                            && l.hours == m.hours
                            && l.body == m.body
                    })
                    .filter(|l| (f64::from(l.levy_share) - m.levy_share).abs() < 1e-4)
                    .filter(|l| m.ends.is_none() || l.ends == m.ends)
                    .filter(|l| {
                        m.site.is_none()
                            || self.polities[pi].site_of(l.id).map(|s| s.cell) == m.site
                            || self.polities[pi].closure_of(l.id)
                                == m.site.map(crate::uses::Place::Source)
                            || self.polities[pi].well_site_of(l.id).map(|s| s.cell) == m.site
                            || self.polities[pi]
                                .bank_site_of(l.id)
                                .or_else(|| self.polities[pi].kept_bank_of(l.id).map(|k| k.1))
                                .map(|s| super::levees::bank_cell(ctx.map, &s))
                                == m.site
                            || self.polities[pi].way_site_of(l.id).map(|s| s.cell) == m.site
                            || self.polities[pi].plan_of(l.id).and_then(|p| {
                                p.layout
                                    .axis
                                    .map(|a| super::plans::plan_code(ctx.map, p.layout.origin, a))
                            }) == m.site
                    })
                    .filter(|l| {
                        l.decided
                            .is_some_and(|t| day - t.day_index() <= i64::from(pp.vote_memory_days))
                    })
                    .find(|l| l.stances.iter().any(|r| r.person == d));
                if let Some(cap) = seen.and_then(Law::support_seen) {
                    m.support = m.support.min(cap);
                }
            }
            // An amendment is weighed only by one it would have served (research 09-02 §3.7:
            // institutional change is proposed for an expected benefit): with nothing to gain,
            // changing the custom is no move of theirs. So is a further watcher (M4c slice AI).
            let further = |m: &MoveOption| {
                policies
                    .get(usize::from(m.policy))
                    .is_some_and(|d| d.kind == PolicyKind::KeepWatch)
                    && !watching.is_empty()
            };
            // So is a limit (M7b slice BT).
            let limit = |m: &MoveOption| limit_gains.iter().any(|l| l.0 == m.policy);
            // So is a plan (M8c slice CT, second part): proposed for what its sponsor expects it
            // to bring them.
            let plan = |m: &MoveOption| {
                policies
                    .get(usize::from(m.policy))
                    .is_some_and(|x| x.kind == PolicyKind::Plan)
            };
            // So is the stubble kept for those who cannot earn (§8 17, fourth, slice 2): proposed
            // by those who would glean in the place of those it bars.
            let stubble = |m: &MoveOption| {
                policies
                    .get(usize::from(m.policy))
                    .is_some_and(|x| x.kind == PolicyKind::KeepStubble)
            };
            moves.retain(|m| {
                (m.body.is_none() && !further(m) && !limit(m) && !plan(m) && !stubble(m))
                    || m.own_gain > 0.0
            });
            // Of the plans they laid, they put forward the one they reckon best for their
            // household and those who regard them, the first among equals (ADR-0030 §2), as one
            // move.
            let reckoned =
                |m: &MoveOption| m.support * (m.own_gain + pp.w_followers * m.followers_gain);
            if let Some(best) = moves
                .iter()
                .enumerate()
                .filter(|(_, m)| plan(m))
                .min_by(|a, b| reckoned(b.1).total_cmp(&reckoned(a.1)).then(a.0.cmp(&b.0)))
                .map(|(i, _)| i)
            {
                let mut i = 0;
                moves.retain(|m| {
                    let keep = !plan(m) || i == best;
                    i += 1;
                    keep
                });
            }
            // Twins count once (ADR-0046, option D): a law that several templates differing only
            // in their words would make, or one move listed twice, is one alternative in the
            // draw, not one for each way of reaching it.
            crate::polity::merge_twins(&mut moves, policies, |m| deliberator.score(m));
            let u =
                Rng64::from_key(&[ctx.seed, PURPOSE_DELIBERATE, d.get(), day as u64]).next_f64();
            // A model may choose in the rule's place (ADR-0039 §2); rules decide on the same
            // draw whatever it does not answer.
            let request = (self.deliberation.consults() && !moves.is_empty()).then(|| {
                crate::deliberation::request(d, self.name_of(d), day, &moves, policies, &|p| {
                    self.name_of(p)
                })
            });
            let choice = self
                .deliberation
                .decide(&deliberator, &moves, u, request.as_ref());
            if let Some(m) = choice.chosen.map(|i| moves[i]) {
                let every: Vec<usize> = (0..by_decision.len()).collect();
                let judged = m.body.map(|b| rejudge(&b, sitters_of(&b), &every, true));
                let stakes: Vec<(PermanentId, f32)> = outlooks
                    .iter()
                    .map(|(h, _)| {
                        // Each household judges an amendment by the decisions its own members
                        // saw (M4c slice AF).
                        let gain = match (&judged, m.ends) {
                            (Some(j), _) => {
                                let own = every
                                    .iter()
                                    .copied()
                                    .filter(|&i| by_decision[i].stake(*h).is_some());
                                let gain = j.gain(*h, own, &by_decision, pp.w_gain);
                                debug_assert!(
                                    m.body.is_some_and(|b| {
                                        let saw = seen_by(&|_, hh| hh == *h);
                                        gain == amend_gain(&b, sitters_of(&b), *h, &saw)
                                    }),
                                    "the stake set down for {h}, against judging it afresh"
                                );
                                gain
                            }
                            (None, Some(_)) => replacing(&m, *h).unwrap_or_else(|| -held(&m, *h)),
                            (None, None) => limit_gain(&m, *h).unwrap_or_else(|| gain_of(&m, *h)),
                        };
                        (*h, (pp.w_gain * gain) as f32)
                    })
                    .collect();
                let creed = self.creed_for(ctx, d, m.policy).map(|c| c.0);
                self.propose(ctx, pi, d, m, stakes, creed);
                return;
            }
        }
    }

    /// `sponsor` puts move `m` to the gathering (ADR-0013 §3, stage 1): the law is proposed, the
    /// sponsor knows it, and a gathering is called for `notice_days` on.
    pub(super) fn propose(
        &mut self,
        ctx: &mut Ctx,
        pi: usize,
        sponsor: PermanentId,
        m: MoveOption,
        stakes: Vec<(PermanentId, f32)>,
        creed: Option<u16>,
    ) {
        let (now, pp) = (ctx.now, &ctx.params.polity);
        let day = now.day_index();
        let def = &ctx.catalog.policies[usize::from(m.policy)];
        let id = ctx.ids.allocate();
        let meets = day + i64::from(pp.notice_days.max(1));
        // A plan replaces the plan in force, if one is (M8c slice CT, second part: a new version).
        let ends = m.ends.or_else(|| {
            (def.kind == PolicyKind::Plan)
                .then(|| {
                    self.polities[pi]
                        .laws
                        .iter()
                        .find(|l| l.kind == PolicyKind::Plan && l.status == LawStatus::InForce)
                        .map(|l| l.id)
                })
                .flatten()
        });
        let law = Law {
            id,
            policy: m.policy,
            kind: def.kind,
            levy_share: m.levy_share as f32,
            holder: m.nominee,
            relief_days: def.relief_days as f32,
            sanction: m.sanction,
            hours: m.hours,
            status: LawStatus::Proposed,
            sponsor,
            proposed: now,
            issue: m.issue,
            meets_day: meets,
            decided: None,
            outcome: None,
            eligible: 0,
            stances: Vec::new(),
            known: vec![(sponsor, day)],
            compliance: Default::default(),
            watch: Default::default(),
            body: m.body,
            ends,
            agreement: None,
            target: m.target,
        };
        // A crossing names its site, as the settlement's people would build it now (M5c slice
        // AW, step three).
        if def.kind == PolicyKind::BuildCrossing
            && let Some(cell) = m.site
        {
            let settlement = self.polities[pi].settlement;
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            if let Some(p) = self
                .public_sites(ctx, settlement, &households)
                .into_iter()
                .find(|p| p.site.cell == cell)
            {
                self.polities[pi].sites.push((id, p.site));
            }
        }
        // A well names its site, as the settlement's people would dig it now (M6a slice BA, step
        // four).
        if def.kind == PolicyKind::DigWell
            && let Some(cell) = m.site
        {
            let settlement = self.polities[pi].settlement;
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            if let Some(p) = self
                .public_well(ctx, settlement, &households)
                .filter(|p| p.site.cell == cell)
            {
                self.polities[pi].wells.push((id, p.site));
            }
        }
        // A bank names its site, as the settlement's people would build it now, and keeps what
        // each household reckoned it would save it (M6b slice BG).
        if def.kind == PolicyKind::BuildBank
            && let Some(cell) = m.site
        {
            let settlement = self.polities[pi].settlement;
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            if let Some(p) = self
                .public_bank(ctx, settlement, &households)
                .filter(|p| p.cell(ctx.map) == cell)
            {
                let polity = &mut self.polities[pi];
                polity.banks.push((id, p.site));
                for &(h, saves) in &p.saves {
                    polity.bank_saves.push((id, h, saves as f32));
                }
                polity.bank_saves.sort_unstable_by_key(|s| (s.0, s.1));
            }
        }
        // A plan keeps its layout as the sponsor laid it now, its version one more than the
        // polity's plans passed before (M8c slice CT, second part).
        if def.kind == PolicyKind::Plan
            && let Some(code) = m.site
        {
            let settlement = self.polities[pi].settlement;
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            if let Some(p) = self
                .plan_layouts(ctx, pi, settlement, &households, m.policy)
                .into_iter()
                .find(|p| p.code == code)
            {
                let polity = &mut self.polities[pi];
                let passed = polity
                    .plans
                    .iter()
                    .filter(|(law, _)| {
                        polity
                            .laws
                            .iter()
                            .any(|l| l.id == *law && l.outcome == Some(Outcome::Passed))
                    })
                    .count();
                polity.plans.push((
                    id,
                    crate::polity::PlanLaid {
                        version: passed as u16 + 1,
                        grid: p.grid,
                        layout: p.layout,
                        staked_h: 0.0,
                        refused_fields: Vec::new(),
                    },
                ));
            }
        }
        // A building raised together keeps its program and the work it asks (M8d slice DC).
        if def.kind == PolicyKind::RaiseBuilding
            && let Some(r) = def.raise
            && let Some(labour_h) = ctx
                .catalog
                .buildings
                .get(r.program)
                .and_then(|b| b.shapes.first())
                .map(|c| c.hours(ctx.params.household.carry_kg))
        {
            self.polities[pi].raises.push((
                id,
                crate::polity::RaiseSite {
                    program: r.program as u16,
                    labour_h,
                    ..Default::default()
                },
            ));
        }
        // A passing place names its cell, as the settlement's people would clear it now, and
        // keeps what each household reckoned it would spare it (M8b slice CQ, third part).
        if (def.kind == PolicyKind::BuildWay
            || def.kind == PolicyKind::BuildLine
            || def.kind == PolicyKind::LayCurrent
            || def.kind == PolicyKind::LaySewer)
            && let Some(cell) = m.site
        {
            let settlement = self.polities[pi].settlement;
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            // A line names its pit's cell as a passing place names its own (M10b slice DX, third
            // part).
            let found = match def.kind {
                PolicyKind::BuildLine => self.public_line(ctx, settlement, &households),
                // A line of current names the home cell it runs to and its station (M11a,
                // eighth part).
                PolicyKind::LayCurrent => self
                    .public_current(ctx, settlement, &households)
                    .filter(|c| Some(c.0) == m.target)
                    .map(|c| c.1),
                // A sewer names its head cell (ADR-0041 §3).
                PolicyKind::LaySewer => self.public_sewer(ctx, settlement, &households),
                _ => self.public_way(ctx, settlement, &households),
            };
            if let Some(p) = found.filter(|p| p.cell == cell) {
                let polity = &mut self.polities[pi];
                polity.ways.push((
                    id,
                    crate::polity::WaySite {
                        cell,
                        labour_h: p.labour_h,
                        work: None,
                    },
                ));
                for &(h, saves) in &p.saves {
                    polity.way_saves.push((id, h, saves as f32));
                }
                polity.way_saves.sort_unstable_by_key(|s| (s.0, s.1));
            }
        }
        // A palisade names its line, as the settlement's people would raise it now, and keeps
        // the hours a year each household reckoned it would keep it: the food it believes kept,
        // at what an hour of its work brings it, less its walk round to a gate (M6c slice BK).
        if def.kind == PolicyKind::Enclose && m.site.is_some() {
            let settlement = self.polities[pi].settlement;
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            if let Some(p) = self.public_enclosure(ctx, settlement, &households) {
                let saves: Vec<(PermanentId, f32)> = p
                    .keeps
                    .iter()
                    .map(|&(h, kept, detour)| {
                        let kcal = self
                            .household(h)
                            .map_or(0.0, |x| self.hour_kcal(ctx, x))
                            .max(1e-9);
                        (h, (kept / kcal - detour).max(0.0) as f32)
                    })
                    .collect();
                let polity = &mut self.polities[pi];
                polity.enclosures.push((id, p.site));
                for (h, s) in saves {
                    polity.enclosure_saves.push((id, h, s));
                }
                polity.enclosure_saves.sort_unstable_by_key(|s| (s.0, s.1));
            }
        }
        // A keeping names the bank it keeps, one that wants mending and no law keeps (M6b slice
        // BG).
        if def.kind == PolicyKind::KeepBank
            && let Some(cell) = m.site
        {
            let households = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .count();
            if let Some(p) = self
                .worn_bank(ctx, pi, households)
                .filter(|p| p.cell_at == cell)
            {
                self.polities[pi].bank_keeps.push((id, p.built));
            }
        }
        // A closing names the source its sponsor suspects (M6a slice BA, step four).
        if def.kind == PolicyKind::CloseSource
            && let Some(cell) = m.site
        {
            self.polities[pi]
                .closed
                .push((id, crate::uses::Place::Source(cell)));
        }
        // A claim names the places the settlement's people saw outsiders at, unclaimed (M5c
        // slice AT): named before it is told, so its words count them.
        if def.kind == PolicyKind::ClaimPlace {
            let mut households: Vec<PermanentId> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            households.sort_unstable();
            let places = self.unclaimed_outsider_places(ctx, pi, &households);
            self.polities[pi]
                .claimed
                .extend(places.into_iter().map(|p| (id, p)));
        }
        // "Mira proposed themselves as keeper of the common store", not "Mira as keeper"; and
        // the creed they proposed it under, if any (M4c slice AG).
        let held = creed
            .and_then(|k| ctx.catalog.ideologies.get(usize::from(k)))
            .map(|d| format!(", as one who holds to {}", d.name))
            .unwrap_or_default();
        let what = self.closing_words(ctx, pi, &law).unwrap_or_else(|| {
            self.polities[pi].words_of(&law, &ctx.catalog.policies, &|id| {
                if id == sponsor {
                    "themselves".to_owned()
                } else {
                    self.name_of(id)
                }
            })
        });
        let words = format!("{what}, because {}{held}", m.issue.words());
        if let Some(k) = creed {
            self.ideologies.note_creed(id, k);
        }
        let polity = &mut self.polities[pi];
        polity.laws.push(law);
        polity.gathering = Some(Gathering {
            law: Some(id),
            day: meets,
            stakes,
            present: Vec::new(),
            cases: Vec::new(),
        });
        let settlement = polity.settlement;
        // The sponsor knows it is called; everyone else hears by word (M4c slice AE).
        self.call_word(settlement, meets, Some(id), &[sponsor], day);
        // Its sponsor may give before it meets (M7c slice BY).
        self.patron_gives(ctx, pi, id);
        let place = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == settlement)
            .map(|s| s.hearth_m);
        self.chronicle_push(
            now,
            ChronicleKind::LawProposed,
            vec![sponsor],
            Some(settlement),
            place,
            m.levy_share,
            words,
        );
    }

    /// The gathering called at polity `pi` has sat: it decides the law before it, if any, and
    /// then hears its cases in the order they were brought (M4b slice AB).
    fn decide_gathering(&mut self, ctx: &mut Ctx, pi: usize) {
        let Some(g) = self.polities[pi].gathering.take() else {
            return;
        };
        // Held at the hearth in the open, unless a hall of the polity's stands: measured against
        // what a hall would answer (M8d slice DC).
        let wet = ctx.land.weather.today.wet;
        let open = self.polities[pi].hall.is_none();
        let year = ctx.now.date().year;
        // A hall's first gathering is its first use (M8d slice DC).
        if let Some(hall) = self.polities[pi].hall {
            self.first_use_of(pi, hall, ctx.now);
        }
        if open {
            let m = self.polities[pi].measured_mut(year);
            m.gatherings += 1;
            m.wet_gatherings += u32::from(wet);
        }
        // The body that sits, and its members, as it opens: its cases are heard by them, though
        // the law it decides first amend the custom (§8 36, twenty-fifth: only they could come,
        // and a custom passed there takes effect after the cases before it).
        let sat = (!g.cases.is_empty()).then(|| {
            (
                self.polities[pi].body,
                self.body_members(&ctx.land.fields, pi, ctx.now, ctx.params),
            )
        });
        if let Some(law) = g.law {
            self.decide_law(ctx, pi, &g, law);
            // Those who came on a wet day to a gathering in the open gave their hours for nothing
            // where it lacked a quorum: what a hall would have spared them.
            let rained_off = open
                && wet
                && self.polities[pi]
                    .laws
                    .iter()
                    .find(|l| l.id == law)
                    .is_some_and(|l| l.outcome == Some(Outcome::NoQuorum));
            if rained_off {
                let hours =
                    g.present.len() as f64 * f64::from(ctx.params.polity.gathering_minutes) / 60.0;
                self.polities[pi].measured_mut(year).wet_lost_h += hours;
            }
        }
        let sat = sat
            .as_ref()
            .map(|(body, members)| (*body, members.as_slice()));
        for &case in &g.cases {
            self.hear_case(ctx, pi, &g.present, None, sat, case);
        }
    }

    /// The gathering called at polity `pi` has sat on law `law_id` (ADR-0013 §3, stages 2-4):
    /// each member who came takes a stance from what their household made of the law and their
    /// regard for its sponsor, the body decides by its rule, and if it passed, those who came know
    /// it. A thin gathering or a tie is recorded as what it was.
    fn decide_law(&mut self, ctx: &mut Ctx, pi: usize, g: &Gathering, law_id: PermanentId) {
        let (now, params) = (ctx.now, ctx.params);
        let pp = &params.polity;
        let settlement = self.polities[pi].settlement;
        // Its body's members now (M4c slice AF: the custom says who they are).
        let members = self.body_members(&ctx.land.fields, pi, now, params);
        let Some(law) = self.polities[pi].laws.iter().find(|l| l.id == law_id) else {
            return;
        };
        let (sponsor, policy, kind) = (law.sponsor, law.policy, law.kind);
        // A law put in place of one in force of its own template (a faction's petition: another
        // holder, or the store at another share above none) does nothing to what they hold dear
        // that the law in force does not, and settles nothing of its template's question: neither
        // weighs, as its stake is already what it would bring over that law (M4c slice AH).
        let in_its_own_place = law
            .ends
            .and_then(|e| self.polities[pi].laws.iter().find(|l| l.id == e))
            .is_some_and(|l| {
                l.status == LawStatus::InForce
                    && l.kind == kind
                    && l.policy == policy
                    && !(kind == PolicyKind::CommonStore && law.levy_share <= 0.0)
            });
        // An end to a law, a repeal or a store's levy at none (M4c slices AH-AI), weighs what
        // that law does to people, turned about.
        let (policy, sign) = law
            .ends
            .filter(|_| {
                kind == PolicyKind::Repeal
                    || (kind == PolicyKind::CommonStore && law.levy_share <= 0.0)
            })
            .and_then(|e| self.polities[pi].laws.iter().find(|l| l.id == e))
            .map_or((policy, 1.0), |l| (l.policy, -1.0));
        // A law put in place of one in force of its kind and another template weighs what it does
        // to what they hold dear over what that one does.
        let replaces = law
            .ends
            .and_then(|e| self.polities[pi].laws.iter().find(|l| l.id == e))
            .filter(|l| l.status == LawStatus::InForce && l.kind == kind && l.policy != policy)
            .map(|l| l.policy);
        let w_position = params.opinion.w_position;
        // Those who came weigh their regard for the one the law names, or else for its sponsor;
        // for one named in place of an office's holder, less their regard for that holder, which
        // a grievance against the office lowers (M4c slice AH; research 04-10 §1.1: blame).
        let face = law.holder.unwrap_or(sponsor);
        // A grievance against a forum of one holder blames the forum (M7b slice BU), and weighs
        // against its hearer as one against an office does against its holder (backlog D).
        let replaced = law
            .ends
            .and_then(|e| self.polities[pi].laws.iter().find(|l| l.id == e))
            .filter(|l| l.status == LawStatus::InForce)
            .and_then(|l| {
                let blamed = if l.kind == PolicyKind::HearCases {
                    Blamed::Forum(l.id)
                } else {
                    Blamed::Office(l.id)
                };
                Some((l.holder?, blamed))
            });
        let day = now.day_index();
        // An agreement is weighed with what each believes of the other polity, as regard for its
        // sponsor is (M5c slice AU, ADR-0020 §3).
        let other = law
            .agreement
            .and_then(|a| self.agreements.of_law(law_id).filter(|x| x.0.id == a))
            .map(|(a, s)| a.polities[1 - usize::from(s)]);
        // The store spoils under the roof it had until a new keeper takes it.
        let sheltered = self.polity_sheltered(pi);
        self.polities[pi].settle_stores(now, &ctx.catalog.goods, sheltered);
        let stances: Vec<StanceRecord> = g
            .present
            .iter()
            .filter_map(|&p| {
                let i = members.binary_search_by_key(&p, |m| m.0).ok()?;
                let household = members[i].1;
                let gain = g.stake(household);
                let regard = if p == face {
                    1.0
                } else {
                    self.ties.regard(p, face, day, &params.ties)
                };
                // How far talk at the hearth has moved them from their household's lot (M4c
                // slice AG).
                let talk = if in_its_own_place {
                    0.0
                } else {
                    sign * self.opinion_points(p, policy, w_position)
                };
                // And what it does to what they hold dear (M4c slice AG).
                let values = if in_its_own_place {
                    0.0
                } else {
                    sign * self.value_points(ctx, p, policy)
                        - replaces.map_or(0.0, |o| self.value_points(ctx, p, o))
                };
                let view = other.map_or(0.0, |o| {
                    let rp = &params.relations;
                    let warmth = self
                        .polity_views
                        .of(p, o, day, rp)
                        .map_or(0.0, |v| v.warmth());
                    pp.w_regard * warmth
                });
                let held = replaced.map_or(0.0, |(o, blamed)| {
                    if p == o {
                        1.0
                    } else {
                        self.ties.regard(p, o, day, &params.ties).clamp(0.0, 1.0)
                            - self.keenness(ctx, p, blamed)
                    }
                });
                // And what their household owes the sponsor for gifts (M7c slice BY).
                let owed = self.owed_points(ctx, pi, household, [sponsor, face]);
                let (stance, regard_points) = if p == sponsor {
                    (Stance::Support, 0.0)
                } else {
                    crate::polity::stance_between(
                        gain + values + talk + view + owed,
                        regard,
                        held,
                        pp,
                    )
                };
                Some(StanceRecord {
                    person: p,
                    household,
                    stance,
                    gain: gain as f32,
                    regard: regard_points as f32,
                    opinion: talk as f32,
                    values: values as f32,
                    view: view as f32,
                    owed: owed as f32,
                })
            })
            .collect();
        let polity = &mut self.polities[pi];
        // A change of a limit is decided by the limit's own rule (M7b slice BT, ADR-0025 §3:
        // entrenchment).
        let entrenched = polity
            .laws
            .iter()
            .find(|l| l.id == law_id)
            .and_then(|l| l.ends)
            .and_then(|e| polity.laws.iter().find(|l| l.id == e))
            .and_then(|l| ctx.catalog.policies.get(usize::from(l.policy))?.limit)
            .map(|lim| lim.change);
        let body = Body {
            pass: entrenched.unwrap_or(polity.body.pass),
            ..polity.body
        };
        // A further watcher's rounds start past those of the watchers before them (M4c slice AI).
        let watching = polity.watchers().count() as u32;
        let Some(law) = polity.law_mut(law_id) else {
            return;
        };
        law.stances = stances;
        let (present, support, oppose) = law.counts();
        // A council counts those seated, not its empty seats (research 09-05 §1.4, §2.1).
        let eligible = body.eligible(members.len());
        let outcome = body.decide(eligible, present, support, oppose);
        law.eligible = eligible;
        law.decided = Some(now);
        law.outcome = Some(outcome);
        law.status = if outcome == Outcome::Passed {
            for p in &g.present {
                law.learn(*p, day);
            }
            if kind == PolicyKind::KeepWatch {
                law.watch.next = watching.wrapping_mul(ctx.params.crime.round_stops.max(1));
            }
            // A repeal asks and gives nothing: it ends the law it names (M4c slice AI).
            if kind == PolicyKind::Repeal {
                LawStatus::Carried
            } else {
                LawStatus::InForce
            }
        } else {
            LawStatus::Rejected
        };
        // An office held for a term is filled, by lot where its template says (M7a slice BN).
        if outcome == Outcome::Passed
            && matches!(
                kind,
                PolicyKind::KeepStore
                    | PolicyKind::KeepWatch
                    | PolicyKind::Mint
                    | PolicyKind::LightStreets
                    | PolicyKind::KeepSchool
                    | PolicyKind::KeepRegister
                    | PolicyKind::HearCases
            )
        {
            self.fill_term(ctx, pi, law_id);
        }
        // A crossing passed is begun at once, the polity's (M5c slice AW, step three).
        if outcome == Outcome::Passed
            && kind == PolicyKind::BuildCrossing
            && let Some(site) = self.polities[pi].site_of(law_id)
        {
            let polity = self.polities[pi].id;
            self.begin_public_crossing(ctx, polity, site);
        }
        // A well passed is begun at once, the polity's (M6a slice BA, step four).
        if outcome == Outcome::Passed
            && kind == PolicyKind::DigWell
            && let Some(site) = self.polities[pi].well_site_of(law_id)
        {
            let polity = self.polities[pi].id;
            self.begin_public_well(ctx, polity, site);
        }
        // A bank passed is begun at once, the polity's (M6b slice BG).
        if outcome == Outcome::Passed && kind == PolicyKind::BuildBank {
            self.begin_public_bank(ctx, pi, law_id);
        }
        // A passing place passed is laid out at once, the polity's (M8b slice CQ, third part).
        if outcome == Outcome::Passed && kind == PolicyKind::BuildWay {
            self.begin_public_way(ctx, pi, law_id);
        }
        // A line passed is marked out at once from its pit to the hearth, the polity's (M10b
        // slice DX, third part).
        if outcome == Outcome::Passed && kind == PolicyKind::BuildLine {
            self.begin_public_line(ctx, pi, law_id);
        }
        // A line of current passed is marked out at once from its station (M11a, eighth part).
        if outcome == Outcome::Passed && kind == PolicyKind::LayCurrent {
            self.begin_public_current(ctx, pi, law_id);
        }
        // A sewer passed is marked out at once from its head (ADR-0041 §3).
        if outcome == Outcome::Passed && kind == PolicyKind::LaySewer {
            self.begin_public_sewer(ctx, pi, law_id);
        }
        // A tip passed is opened at once where a place qualifies, the polity's (M11f, second part;
        // ADR-0038 §3).
        if outcome == Outcome::Passed && kind == PolicyKind::RefuseToTip {
            self.open_tip(ctx, pi, law_id);
        }
        // A covered tip passed asks what lies open on the tip covered at once (ADR-0038 §6's
        // covering).
        if outcome == Outcome::Passed && kind == PolicyKind::CoverTip {
            self.cover_passed(ctx, pi, law_id);
        }
        // A refuse round passed is posted at once where a tip is open and someone keeps a cart
        // (M11f, third part; ADR-0038 §4).
        if outcome == Outcome::Passed && kind == PolicyKind::CollectRefuse {
            let day = ctx.now.day_index();
            self.law_rounds(ctx, day);
        }
        // Streets lit by law have their lamps set at once, unlit until the lamplighter's round
        // (M10b slice DY, fourth part).
        if outcome == Outcome::Passed && kind == PolicyKind::LightStreets {
            self.begin_street_lamps(ctx, pi, law_id);
        }
        // A building raised together is laid out at once, the polity's (M8d slice DC).
        if outcome == Outcome::Passed && kind == PolicyKind::RaiseBuilding {
            self.begin_public_raise(ctx, pi, law_id);
        }
        // A palisade passed is laid out at once, the polity's (M6c slice BK).
        if outcome == Outcome::Passed && kind == PolicyKind::Enclose {
            self.begin_public_enclosure(ctx, pi, law_id);
        }
        // A settlement held is taken in at once (M6c slice BM).
        if outcome == Outcome::Passed
            && kind == PolicyKind::Annex
            && let Some(at) = self.polities[pi]
                .laws
                .iter()
                .find(|l| l.id == law_id)
                .and_then(|l| l.target)
        {
            self.annex_passed(ctx, pi, law_id, at);
        }
        // A keeping passed looks its bank over at once, and asks its mending (M6b slice BG).
        if outcome == Outcome::Passed
            && kind == PolicyKind::KeepBank
            && let Some((built, _)) = self.polities[pi].kept_bank_of(law_id)
        {
            self.ask_bank_mending(ctx, pi, built);
        }
        // A law that replaces one in force supersedes it (M4c slice AH).
        if outcome == Outcome::Passed
            && let Some(old) = self.polities[pi]
                .laws
                .iter()
                .find(|l| l.id == law_id)
                .and_then(|l| l.ends)
            && let Some(o) = self.polities[pi].law_mut(old)
            && o.status == LawStatus::InForce
        {
            o.status = LawStatus::Superseded;
        }
        let law = &self.polities[pi].laws[self.polities[pi]
            .laws
            .iter()
            .position(|l| l.id == law_id)
            .unwrap_or(0)];
        let what = self.closing_words(ctx, pi, law).unwrap_or_else(|| {
            self.polities[pi].words_of(law, &ctx.catalog.policies, &|id| self.name_of(id))
        });
        let (place, name) = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == settlement)
            .map_or((None, String::new()), |s| {
                (Some(s.hearth_m), s.name.clone())
            });
        let who = body.members.noun();
        let tally = format!("{support} for, {oppose} against; {present} of {eligible} {who} came");
        let words = match outcome {
            Outcome::Passed => format!("The gathering at {name} agreed to {what}: {tally}."),
            Outcome::Failed => format!("The gathering at {name} turned down {what}: {tally}."),
            Outcome::Tied => format!(
                "The gathering at {name} was evenly split on {what}, so it failed: {tally}."
            ),
            Outcome::NoQuorum => format!(
                "Too few came to the gathering at {name} to decide on {what}: {present} of \
                 {eligible} {who}, where {} were needed.",
                body.quorum(eligible)
            ),
        };
        self.chronicle_push(
            now,
            ChronicleKind::LawDecided,
            vec![sponsor],
            Some(settlement),
            place,
            f64::from(outcome as u8),
            words,
        );
        // An amendment passed changes the custom by its own procedure (M4c slice AF, ADR-0017
        // §1): a new version, the one it replaces superseded, told as an amendment.
        let amended = self.polities[pi]
            .laws
            .iter()
            .find(|l| l.id == law_id)
            .filter(|l| l.outcome == Some(Outcome::Passed) && l.kind == PolicyKind::AmendBody)
            .and_then(|l| l.body);
        if let Some(new) = amended {
            let polity = &mut self.polities[pi];
            for l in &mut polity.laws {
                if l.kind == PolicyKind::AmendBody
                    && l.status == LawStatus::InForce
                    && l.id != law_id
                {
                    l.status = LawStatus::Superseded;
                }
            }
            polity.body = new;
            polity.lapse_seats_beyond_custom();
            polity.versions.push(CustomVersion {
                body: new,
                since: now,
                law: Some(law_id),
                seized_by: None,
            });
            let words = format!(
                "The custom at {name} changed by its own procedure, on {}'s proposal: from now \
                 on, {}.",
                self.name_of(sponsor),
                new.clause()
            );
            self.chronicle_push(
                now,
                ChronicleKind::CustomAmended,
                vec![sponsor],
                Some(settlement),
                place,
                f64::from(self.polities[pi].versions.len() as u32),
                words,
            );
        }
    }

    /// Those at home hear of the laws in force their households know (ADR-0013 §3, stage 4):
    /// nobody keeps a law from their own household.
    fn tell_households(&mut self, day: i64) {
        for pi in 0..self.polities.len() {
            if !self.polities[pi]
                .laws
                .iter()
                .any(|l| l.status == LawStatus::InForce)
            {
                continue;
            }
            let mut homes: Vec<(PermanentId, Vec<PermanentId>)> = self
                .households
                .iter()
                .filter(|(_, x)| self.polities[pi].holds(x.settlement) && x.members.len() > 1)
                .map(|(_, x)| (x.id, x.members.clone()))
                .collect();
            homes.sort_unstable_by_key(|h| h.0);
            for law in &mut self.polities[pi].laws {
                if law.status != LawStatus::InForce {
                    continue;
                }
                for (_, members) in &homes {
                    if members.iter().any(|&m| law.knows(m)) {
                        for &m in members {
                            law.learn(m, day);
                        }
                    }
                }
            }
        }
    }

    /// `a` and `b` kept company at the hearth: each tells the other the laws in force there they
    /// know (ADR-0013 §3, stage 4).
    pub(crate) fn share_laws(&mut self, a: PermanentId, b: PermanentId, day: i64) {
        let Some(settlement) = self
            .person(a)
            .and_then(|p| self.household(p.household))
            .and_then(|x| x.settlement)
        else {
            return;
        };
        let Some(pi) = self.polity_of(settlement) else {
            return;
        };
        for law in &mut self.polities[pi].laws {
            if law.status != LawStatus::InForce {
                continue;
            }
            match (law.knows(a), law.knows(b)) {
                (true, false) => {
                    law.learn(b, day);
                }
                (false, true) => {
                    law.learn(a, day);
                }
                _ => {}
            }
        }
    }

    /// What attending the gathering sitting now in the settlement of household `hh` is worth to
    /// `person`, aged `age`, at `minute` of the day, with the evening from `evening_start`: what
    /// their household made of the law and their regard for its sponsor, over the custom's own
    /// pull. `None` when no gathering of theirs sits, they are not a member, or they are there.
    pub(crate) fn gathering_facts(
        &self,
        ctx: &Ctx,
        person: PermanentId,
        age: f64,
        hh: &Household,
        minute: i64,
        evening_start: i64,
    ) -> Option<GatheringFacts> {
        let params = ctx.params;
        let pp = &params.polity;
        if age < params.family.independent_age {
            return None;
        }
        let pi = self.polity_of(hh.settlement?)?;
        let polity = &self.polities[pi];
        let g = polity.gathering.as_ref()?;
        let end = evening_start + i64::from(pp.gathering_minutes);
        if g.day != ctx.now.day_index()
            || minute < evening_start
            || minute + LEAST_SITTING_MIN > end
            || g.present.binary_search(&person).is_ok()
            // Only those who heard it is called come (M4c slice AE, ADR-0016 §3).
            || !self.heard_of_gathering(person, polity.settlement, g.day)
            // And only the body's members (M4c slice AF).
            || !self.admits(&ctx.land.fields, pi, person, hh.id, ctx.now, params)
        {
            return None;
        }
        Some(GatheringFacts {
            points: self.attend_points(ctx, pi, person, hh),
            minutes: (end - minute) as f64,
        })
    }

    /// What sitting in the forum of the settlement of household `hh` this evening is worth to
    /// `person` (ADR-0025 §1: it sits the evening after a case is brought, at the seat's
    /// hearth, and its hearers are unpaid), at `minute` of the day, with the evening from
    /// `evening_start`: as coming to a gathering that hears those cases is to a member, the
    /// custom's own pull and their regard for whichever party to a case they sit on they regard
    /// more, less what rain takes from a sitting in the open. `None` when it does not sit tonight,
    /// they do not sit in it, or they are there.
    pub(crate) fn sitting_facts(
        &self,
        ctx: &Ctx,
        person: PermanentId,
        hh: &Household,
        minute: i64,
        evening_start: i64,
    ) -> Option<GatheringFacts> {
        let params = ctx.params;
        let pp = &params.polity;
        let pi = self.polity_of(hh.settlement?)?;
        let polity = &self.polities[pi];
        let t = polity.sitting.as_ref()?;
        let day = ctx.now.day_index();
        let end = evening_start + i64::from(pp.gathering_minutes);
        if t.day != day
            || minute < evening_start
            || minute + LEAST_SITTING_MIN > end
            || t.present.binary_search(&person).is_ok()
            || !t.sits(person)
        {
            return None;
        }
        let regard_for = |q: PermanentId| {
            self.ties
                .regard(person, q, day, &params.ties)
                .clamp(0.0, 1.0)
        };
        let stake = t
            .cases
            .iter()
            .filter(|c| c.1.binary_search(&person).is_ok())
            .filter_map(|c| self.order.case(c.0))
            .map(|c| pp.w_regard * regard_for(c.by).max(regard_for(c.accused)))
            .fold(0.0, f64::max);
        let rained = self.rain_under(ctx, Some(pi));
        Some(GatheringFacts {
            points: pp.attend_base + pp.w_attend * stake - rained,
            minutes: (end - minute) as f64,
        })
    }

    /// The points attending polity `pi`'s gathering is worth to `person` of household `hh`: what
    /// their household made of the law and their regard for its sponsor, over the custom's own
    /// pull, less what rain takes from a gathering in the open (M8d slice DC). 0 when none is
    /// called.
    fn attend_points(&self, ctx: &Ctx, pi: usize, person: PermanentId, hh: &Household) -> f64 {
        let params = ctx.params;
        let pp = &params.polity;
        let polity = &self.polities[pi];
        let Some(g) = polity.gathering.as_ref() else {
            return 0.0;
        };
        let day = ctx.now.day_index();
        let regard_for = |q: PermanentId| {
            if q == person {
                1.0
            } else {
                self.ties
                    .regard(person, q, day, &params.ties)
                    .clamp(0.0, 1.0)
            }
        };
        // What the law means to their household, and their regard for its sponsor; and for each
        // case, their regard for whichever party they regard more (their own household's case
        // counts as full regard).
        let law_stake = g
            .law
            .and_then(|id| polity.laws.iter().find(|l| l.id == id))
            .map_or(0.0, |l| {
                g.stake(hh.id).abs() + pp.w_regard * regard_for(l.sponsor)
            });
        let case_stake = g
            .cases
            .iter()
            .filter_map(|&c| self.order.case(c))
            .map(|c| {
                let party = hh.id == c.accuser || hh.id == c.accused_household;
                let r = if party {
                    1.0
                } else {
                    regard_for(c.by).max(regard_for(c.accused))
                };
                pp.w_regard * r
            })
            .fold(0.0, f64::max);
        let stake = law_stake.max(case_stake);
        // Rain keeps people from a gathering held in the open, no hall of the polity's standing
        // (M8d slice DC).
        pp.attend_base + pp.w_attend * stake - self.rain_under(ctx, Some(pi))
    }

    /// What rain takes today from company at the hearth of `settlement`, points: sitting, a
    /// petition, a poll or a visit there, as from a gathering held there (§8 36, twenty-sixth:
    /// the hearth is one place under one sky). See [`Self::rain_under`].
    pub(crate) fn hearth_rain(&self, ctx: &Ctx, settlement: PermanentId) -> f64 {
        self.rain_under(ctx, self.polity_of(settlement))
    }

    /// What rain takes today from company at the hearth of polity `pi`, points (M8d slice DC's
    /// `wet_attend`): nothing on a dry day, or where a hall of the polity's stands; the whole
    /// of it at a hearth in the open, and at one no polity holds.
    fn rain_under(&self, ctx: &Ctx, pi: Option<usize>) -> f64 {
        let sheltered = pi.is_some_and(|pi| self.polities[pi].hall.is_some());
        if ctx.land.weather.today.wet && !sheltered {
            ctx.params.polity.wet_attend
        } else {
            0.0
        }
    }

    /// A curfew in force where household `hh` lives and running at minute `minute` of the day
    /// (M4b slice AD): its polity and law, by index, and, if `person` knows of it, the points
    /// keeping it weighs with them (research 09-06 §1.5: the norms they hold that the gathering
    /// binds, where they stood on it and their regard for its sponsor, as a levy's; never below
    /// 0).
    pub(crate) fn curfew_now(
        &self,
        ctx: &Ctx,
        person: PermanentId,
        hh: &Household,
        minute: i64,
    ) -> Option<(usize, usize, Option<f64>)> {
        let pi = self.polity_of(hh.settlement?)?;
        let laws = &self.polities[pi].laws;
        let li = laws.iter().position(|l| {
            (l.status == LawStatus::InForce || self.keeps_struck(ctx, person, l))
                && l.kind == PolicyKind::Curfew
                && crate::polity::within_hours(l.hours, minute)
        })?;
        let law = &laws[li];
        let points = law.knows(person).then(|| {
            let stance = law
                .stances
                .iter()
                .find(|r| r.person == person)
                .map_or(0.0, |r| r.stance.sign());
            let regard =
                self.ties
                    .regard(person, law.sponsor, ctx.now.day_index(), &ctx.params.ties);
            let norm = self.norm_points(ctx, person);
            crate::polity::comply_points(norm, stance, regard, 0.0, &ctx.params.polity).max(0.0)
        });
        Some((pi, li, points))
    }

    /// Whether `person` still keeps law `l`, struck down, as if it bound them (M7b slice BU,
    /// ADR-0025 §5: a ruling is known person by person): they knew the law, have not heard the
    /// finding that struck it, and it was struck within memory.
    pub(super) fn keeps_struck(
        &self,
        ctx: &Ctx,
        person: PermanentId,
        l: &crate::polity::Law,
    ) -> bool {
        self.still_keeps(
            person,
            l,
            ctx.now.day_index(),
            ctx.params.crime.remember_days,
        )
    }

    /// As [`Population::keeps_struck`], on day `today`, a ruling remembered `remember_days`.
    pub fn still_keeps(
        &self,
        person: PermanentId,
        l: &crate::polity::Law,
        today: i64,
        remember_days: u32,
    ) -> bool {
        if l.status != LawStatus::StruckDown || !l.knows(person) {
            return false;
        }
        let since = today - i64::from(remember_days);
        let Some(ruling) = self.order.cases.iter().rev().find(|c| {
            c.law == l.id && c.challenge.is_some() && c.stage == crate::crime::CaseStage::Found
        }) else {
            return false;
        };
        if ruling.heard.is_none_or(|t| t.day_index() < since) {
            return false;
        }
        !self.word.heard_by(person).iter().any(|h| {
            self.word.claim(h.claim).is_some_and(|c| {
                c.kind == crate::word::ClaimKind::Finding && c.event == Some(ruling.id)
            })
        })
    }

    /// `person` sits down at the gathering of their settlement.
    pub(crate) fn attend(&mut self, ctx: &Ctx, person: PermanentId) {
        let Some(settlement) = self
            .person(person)
            .and_then(|p| self.household(p.household))
            .and_then(|x| x.settlement)
        else {
            return;
        };
        let Some(pi) = self.polity_of(settlement) else {
            return;
        };
        let day = ctx.now.day_index();
        // One come to sit in the forum takes their place there (ADR-0025 §1); and at the
        // gathering, if one sits tonight, only as a member who heard it was called.
        let sitter = self.polities[pi]
            .sitting
            .as_ref()
            .is_some_and(|t| t.day == day && t.sits(person));
        if sitter {
            if let Some(t) = self.polities[pi].sitting.as_mut()
                && let Err(at) = t.present.binary_search(&person)
            {
                t.present.insert(at, person);
            }
            let hh = self.person(person).map(|p| p.household);
            let member = hh.is_some_and(|hh| {
                self.heard_of_gathering(person, settlement, day)
                    && self.admits(&ctx.land.fields, pi, person, hh, ctx.now, ctx.params)
            });
            if !member {
                return;
            }
        }
        if let Some(g) = self.polities[pi]
            .gathering
            .as_mut()
            .filter(|g| g.day == day)
            && let Err(at) = g.present.binary_search(&person)
        {
            g.present.insert(at, person);
        }
    }

    /// `who` of household `household` threshed `grain_kg` of grain (good `grain`): under each
    /// common store in force where they live, they pay its share into the store, or cannot, or
    /// keep it back, or do not know they owe it (ADR-0013 §3, stages 6-7). Paying is their
    /// choice: the custom that the gathering binds, where they stood on it and their regard for
    /// its sponsor, against what it costs their household.
    pub(crate) fn levy(
        &mut self,
        ctx: &Ctx,
        who: PermanentId,
        household: PermanentId,
        grain_kg: f64,
        grain: usize,
    ) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let pp = &params.polity;
        let Some(pi) = self
            .household(household)
            .and_then(|x| x.settlement)
            .and_then(|s| self.polity_of(s))
        else {
            return;
        };
        let laws: Vec<usize> = (0..self.polities[pi].laws.len())
            .filter(|&li| {
                let l = &self.polities[pi].laws[li];
                (l.status == LawStatus::InForce || self.keeps_struck(ctx, who, l))
                    && ctx
                        .catalog
                        .policies
                        .get(usize::from(l.policy))
                        .is_some_and(|d| d.kind == PolicyKind::CommonStore)
            })
            .collect();
        let kcal_per_kg = goods.get(grain).map_or(0.0, |g| g.kcal_per_kg);
        let day = now.day_index();
        for li in laws {
            let law = &self.polities[pi].laws[li];
            let owed = grain_kg * f64::from(law.levy_share);
            if owed <= 1e-9 {
                continue;
            }
            let (store, sponsor) = (self.polities[pi].id, law.sponsor);
            if !law.knows(who) {
                self.polities[pi].laws[li].compliance.unaware += 1;
                continue;
            }
            let stance = law
                .stances
                .iter()
                .find(|r| r.person == who)
                .map_or(0.0, |r| r.stance.sign());
            let Some(outlook) = self.outlook(ctx, household) else {
                continue;
            };
            let kcal = owed * kcal_per_kg;
            if crate::polity::cannot_pay(outlook.held, kcal, outlook.year_need, pp) {
                let c = &mut self.polities[pi].laws[li].compliance;
                c.could_not += 1;
                c.withheld_kg += owed;
                continue;
            }
            let regard = self.ties.regard(who, sponsor, day, &params.ties);
            let cost = pp.w_gain * crate::polity::levy_cost(&outlook, kcal, pp);
            // What the norms they hold add (M4c slice AG): someone new holds theirs now.
            self.ensure_norm_state(ctx, who);
            let norm = self.norm_points(ctx, who);
            // A faction's refusal of this levy they heard of weighs toward keeping it back,
            // openly (M4c slice AH, step three).
            let (law, settlement) = (self.polities[pi].laws[li].id, self.polities[pi].settlement);
            let refusal = self.refusal_points(ctx, who, settlement, law);
            let points = crate::polity::comply_points(norm, stance, regard, cost, pp)
                - refusal.map_or(0.0, |r| r.1);
            let chance = crate::polity::comply_chance(points);
            let key = [ctx.seed, PURPOSE_LEVY, who.get(), now.minutes() as u64];
            if Rng64::from_key(&key).next_f64() >= chance {
                let c = &mut self.polities[pi].laws[li].compliance;
                match refusal {
                    Some(_) => {
                        c.refused += 1;
                        c.refused_kg += owed;
                    }
                    None => c.evaded += 1,
                }
                c.withheld_kg += owed;
                if let Some((ri, _)) = refusal {
                    self.keep_back_in_refusal(ri, who, owed);
                }
                // What the household did is theirs to tell (M4c slice AG).
                self.norms.note_levy(household, day, false);
                continue;
            }
            // Part or all of it in the money the law takes, when the household holds some and
            // its other uses are worth less to it than the grain (M7d slice CE3b).
            let in_money = self.levy_in_money(ctx, pi, li, household, grain, owed);
            let owed = owed - in_money;
            if in_money > 0.0 && owed <= 1e-9 {
                self.polities[pi].laws[li].compliance.complied += 1;
                self.norms.note_levy(household, day, true);
                continue;
            }
            let held = self
                .household(household)
                .and_then(|x| x.stores.get(grain))
                .copied()
                .unwrap_or(0.0)
                .max(0.0);
            let paid = owed.min(held);
            let leg = Leg {
                from: household,
                to: store,
                good: grain,
                amount: paid,
            };
            if in_money > 0.0 && paid <= 1e-9 {
                self.polities[pi].laws[li].compliance.complied += 1;
                self.norms.note_levy(household, day, true);
            }
            if paid > 1e-9 && self.transfer(now, params, goods, &[leg], Channel::Levy) {
                let c = &mut self.polities[pi].laws[li].compliance;
                c.complied += 1;
                c.levied_kg += paid;
                self.norms.note_levy(household, day, true);
                // A levy taken in a lean year that leaves the household short of a year's food is
                // held against the gathering (M4c slice AE); in an ordinary year it is the
                // custom, however it weighs (research 04-10 §1.1).
                let paid_kcal = paid * kcal_per_kg;
                let short = (outlook.year_need - (outlook.held - paid_kcal)).min(paid_kcal);
                let settlement = self.polities[pi].settlement;
                if short > 0.0 && self.lean_lately(ctx, settlement) {
                    let law = self.polities[pi].laws[li].id;
                    self.grieve_levy(ctx, pi, law, household, short);
                }
            }
        }
    }

    /// Household `household` pays what it can of `owed` kilograms of grain levied under law `li`
    /// of polity `pi` in the money the law's template takes (M7d slice CE3b), at its rate, when
    /// it holds some and what a unit would otherwise bring it ([`Population::pay_worth_raw`]) is
    /// worth less than the grain it pays for: the payer gives what is worth least to it. Returns
    /// the kilograms of grain paid for so.
    /// Under a law of notes issued that has its store take them, it pays in the store's own notes
    /// first (M10d slice EJ, second part).
    fn levy_in_money(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        li: usize,
        household: PermanentId,
        grain: usize,
        owed: f64,
    ) -> f64 {
        let media = [
            self.notes_dues_medium(ctx, pi),
            ctx.catalog
                .policies
                .get(usize::from(self.polities[pi].laws[li].policy))
                .and_then(|d| d.medium),
        ];
        let mut paid = 0.0;
        for m in media.into_iter().flatten() {
            paid += self.levy_in_medium(ctx, (pi, li), household, (grain, owed - paid), m);
        }
        paid
    }

    /// [`Self::levy_in_money`] in one medium `m`, `owed` kilograms of grain left to pay.
    fn levy_in_medium(
        &mut self,
        ctx: &Ctx,
        (pi, li): (usize, usize),
        household: PermanentId,
        (grain, owed): (usize, f64),
        m: crate::polity::MediumDef,
    ) -> f64 {
        let per_kg = f64::from(m.per_kg);
        let Some(hh) = self.household(household) else {
            return 0.0;
        };
        let held = self.dues_held(ctx, hh, m.good, self.polities[pi].id);
        if held <= 1e-9 || per_kg <= 0.0 || owed <= 1e-9 {
            return 0.0;
        }
        let costs = self.own_costs_of(ctx, hh);
        let grain_h = costs.get(grain).copied().flatten().unwrap_or(0.0);
        let unit_h = self
            .pay_worth_raw(ctx, hh, m.good, costs.get(m.good).copied().flatten(), held)
            .unwrap_or(0.0);
        if unit_h * per_kg >= grain_h {
            return 0.0;
        }
        let units = (owed * per_kg).min(held);
        let leg = Leg {
            from: household,
            to: self.polities[pi].id,
            good: m.good,
            amount: units,
        };
        if !self.transfer(
            ctx.now,
            ctx.params,
            &ctx.catalog.goods,
            &[leg],
            Channel::Levy,
        ) {
            return 0.0;
        }
        let kg = units / per_kg;
        self.polities[pi].laws[li].compliance.levied_kg += kg;
        kg
    }

    /// For tests: household `household` pays `owed` kilograms of grain levied under polity
    /// `polity`'s common store `law` in its money, as far as it would (M7d slice CE3b).
    #[doc(hidden)]
    pub fn levy_in_money_for_tests(
        &mut self,
        ctx: &Ctx,
        polity: PermanentId,
        law: PermanentId,
        household: PermanentId,
        owed: f64,
    ) -> f64 {
        let Some(pi) = self.polities.iter().position(|p| p.id == polity) else {
            return 0.0;
        };
        let Some(li) = self.polities[pi].laws.iter().position(|l| l.id == law) else {
            return 0.0;
        };
        let Some(grain) = ctx.catalog.crops.get(ctx.params.farm.crop).map(|c| c.good) else {
            return 0.0;
        };
        self.levy_in_money(ctx, pi, li, household, grain, owed)
    }

    /// The common store of `hh`'s settlement as somewhere to ask for food (ADR-0013 §4), when a
    /// common store is in force there that one of its members knows, and it holds food: as much
    /// as the law allows an ask, up to `want` kcal, at its keeper's home or else at the hearth
    /// `hearth`, walked to as `reach` says.
    pub(crate) fn relief_option(
        &self,
        ctx: &Ctx,
        hh: &Household,
        kcal_day: f64,
        want: f64,
        reach: &TravelField,
        hearth: (f32, f32),
    ) -> Option<GiverOption> {
        let polity = &self.polities[self.polity_of(hh.settlement?)?];
        let at = polity
            .keeper()
            .and_then(|(k, _)| self.person(k))
            .and_then(|p| self.household(p.household))
            .map_or(hearth, |x| x.home);
        let walk_min = f64::from(reach.seconds_to(cell_of(ctx.map, at))?) / 60.0;
        let law = polity
            .in_force(&ctx.catalog.policies, PolicyKind::CommonStore)
            .find(|l| hh.members.iter().any(|&m| l.knows(m)))?;
        let held = stock_kcal(&polity.stores, &ctx.catalog.goods);
        let kcal = held.min(want).min(f64::from(law.relief_days) * kcal_day);
        (kcal > 0.0).then_some(GiverOption {
            household: polity.id,
            walk_min,
            at,
            kcal,
            fuel_kg: 0.0,
        })
    }

    /// `asker` of household `to` asked polity `pi`'s store for food (ADR-0013 §4): it gives what
    /// the law allows an ask, up to what brings the household to the days of food it tries to
    /// keep and what one person carries, the most perishable first. An ask the store cannot
    /// answer is recorded.
    pub(crate) fn give_relief(&mut self, ctx: &Ctx, pi: usize, to: PermanentId) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(li) = self.polities[pi].laws.iter().position(|l| {
            l.status == LawStatus::InForce
                && ctx
                    .catalog
                    .policies
                    .get(usize::from(l.policy))
                    .is_some_and(|d| d.kind == PolicyKind::CommonStore)
        }) else {
            return;
        };
        let Some(t) = self.household(to) else {
            return;
        };
        let need = t.members.len() as f64 * params.household.daily_kcal_per_person;
        let held = stock_kcal(&stores_now(t, now, params, goods), goods);
        // Relief by favour (M7c slice BY): a low store's keeper passes over one they regard too
        // little, who holds it against them.
        match self.keeper_favours(ctx, pi, to) {
            Some(true) => {
                self.polities[pi].laws[li].compliance.passed_over += 1;
                self.grieve_passed_over(ctx, pi, li, to);
                return;
            }
            Some(false) => self.polities[pi].laws[li].compliance.favoured += 1,
            None => {}
        }
        let law = &self.polities[pi].laws[li];
        let mut want = (f64::from(law.relief_days) * need)
            .min(params.household.food_target_days * need - held)
            .max(0.0);
        if want <= 0.0 {
            return;
        }
        let sheltered = self.polity_sheltered(pi);
        self.polities[pi].settle_stores(now, goods, sheltered);
        let store = self.polities[pi].id;
        let stores = self.polities[pi].stores.clone();
        let mut order: Vec<usize> = (0..goods.len())
            .filter(|&i| {
                goods[i].purpose == GoodUse::Food
                    && goods[i].kcal_per_kg > 0.0
                    && !goods[i].kept_back()
            })
            .collect();
        let keeps = |i: usize| match goods[i].half_life_days {
            h if h > 0.0 => h,
            _ => f64::INFINITY,
        };
        order.sort_by(|&a, &b| keeps(a).total_cmp(&keeps(b)).then(a.cmp(&b)));
        let mut carry = params.household.carry_kg;
        let mut legs = Vec::new();
        for i in order {
            if want <= 0.0 || carry <= 0.0 {
                break;
            }
            let kg = (want / goods[i].kcal_per_kg)
                .min(stores.get(i).copied().unwrap_or(0.0).max(0.0))
                .min(carry);
            if kg <= 1e-9 {
                continue;
            }
            legs.push(Leg {
                from: store,
                to,
                good: i,
                amount: kg,
            });
            carry -= kg;
            want -= kg * goods[i].kcal_per_kg;
        }
        let kg: f64 = legs.iter().map(|l| l.amount).sum();
        let kcal: f64 = legs
            .iter()
            .map(|l| l.amount * goods[l.good].kcal_per_kg)
            .sum();
        let given = !legs.is_empty() && self.transfer(now, params, goods, &legs, Channel::Relief);
        let store_law = self.polities[pi].laws[li].id;
        let c = &mut self.polities[pi].laws[li].compliance;
        if given {
            c.relieved += 1;
            c.relief_kg += kg;
            // What it gave redresses what was held against the store (M4c slice AE).
            self.redress_store(to, store_law, kcal / need.max(1.0));
        } else {
            c.unanswered += 1;
        }
    }
}

/// How near home a place is still on the household's own plot, metres: what a curfew allows (a
/// tuning value, about the reach of a home's own buildings).
pub(crate) const HOME_PLOT_M: f32 = 20.0;

/// Whether doing what `steps` say, from `pos`, takes someone off the plot of their home `home`:
/// a walk anywhere farther, or work where they stand while they are already farther. A walk home
/// is never away.
pub(crate) fn away_from_home(steps: &[Step], pos: (f32, f32), home: (f32, f32)) -> bool {
    let off = |at: (f32, f32)| (at.0 - home.0).hypot(at.1 - home.1) > HOME_PLOT_M;
    let mut walked = false;
    for s in steps {
        if let Step::Walk { to } = s {
            walked = true;
            if off(*to) {
                return true;
            }
        }
    }
    !walked && off(pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Periodic participation (the owner's decisions of 2026-12-10, item 7): over any `every`
    /// reviews a week apart, wherever they start, each person has exactly one turn; turns are
    /// spread over the phases; and 0 gives none, 1 gives every review.
    #[test]
    fn each_has_one_periodic_turn_in_every_cycle_of_reviews_and_turns_are_spread() {
        let people: Vec<PermanentId> = (1..=400).filter_map(PermanentId::from_raw).collect();
        for seed in [1u64, 7, 0xdead_beef] {
            // Reviews on day `first` and every seven days on, for several first days of a week.
            for first in [0i64, 3, 6, 400, -13] {
                for p in &people {
                    for start in 0..8 {
                        let turns = (start..start + 4)
                            .filter(|k| periodic_turn(seed, *p, first + 7 * k, 7, 4))
                            .count();
                        assert_eq!(turns, 1, "{p:?} from review {start} after day {first}");
                    }
                }
            }
            let mut by_phase = [0usize; 4];
            for p in &people {
                let k = (0..4)
                    .position(|k| periodic_turn(seed, *p, 7 * k, 7, 4))
                    .expect("a turn in four reviews");
                by_phase[k] += 1;
            }
            assert!(
                by_phase.iter().all(|&n| (70..=130).contains(&n)),
                "spread: {by_phase:?}"
            );
            for p in &people {
                assert!((0..20).all(|d| !periodic_turn(seed, *p, d * 7, 7, 0)));
                assert!((0..20).all(|d| periodic_turn(seed, *p, d * 7, 7, 1)));
            }
        }
    }

    fn pid(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("nonzero")
    }

    /// Forty people in fourteen households, and six decisions they saw over four evenings, one of
    /// them made by a forum: who came, and how each stood, by a rule of their numbers.
    fn seen_by_forty() -> (Vec<(PermanentId, PermanentId)>, Vec<Seen>) {
        let adults: Vec<(PermanentId, PermanentId)> =
            (1..=40).map(|p| (pid(p), pid(100 + p % 14))).collect();
        let decisions = [
            (10i64, true, true),
            (10, true, false),
            (11, true, true),
            (13, false, true),
            (17, true, false),
            (17, true, false),
        ]
        .iter()
        .zip(1u64..)
        .map(|(&(night, gathered, passed), k)| Seen {
            stances: adults
                .iter()
                .filter(|a| !(a.0.get() * 7 + k * 5).is_multiple_of(3))
                .map(|&(p, h)| {
                    let stance = match (p.get() + k) % 4 {
                        0 | 1 => Stance::Support,
                        2 => Stance::Oppose,
                        _ => Stance::Abstain,
                    };
                    (p, h, stance, p.get() as f64 / 7.0 - k as f64)
                })
                .collect(),
            passed,
            gathered,
            night,
        })
        .collect();
        (adults, decisions)
    }

    /// The evenings a change of body would spare each household, counted for all of them at once,
    /// are to the last bit those counted for one at a time: for a council by election or by lot in
    /// place of a gathering, for a gathering in place of a council, and for no council at all; from
    /// what one sponsor saw, and from what each household saw itself.
    #[test]
    fn evenings_spared_are_the_same_counted_for_every_household_at_once() {
        use crate::seats::{SeatMethod, Seats};
        let (adults, decisions) = seen_by_forty();
        let everyone: Vec<PermanentId> = adults.iter().map(|a| a.0).collect();
        // Those each membership admits: here everyone, or for the elders every third.
        let admitted_by: Vec<Vec<PermanentId>> = Membership::ALL
            .iter()
            .map(|m| match m {
                Membership::Elders => everyone.iter().copied().step_by(3).collect(),
                _ => everyone.clone(),
            })
            .collect();
        let gathering = |members: Membership| Body {
            members,
            quorum_share: 0.25,
            pass: crate::polity::PassRule::MoreForThanAgainst,
            seats: None,
        };
        let council = |method: SeatMethod| Body {
            seats: Some(Seats {
                n: 5,
                electorate: Membership::Adults,
                method,
                term_days: 360,
                by_settlement: false,
            }),
            ..gathering(Membership::Seats)
        };
        let five: Vec<PermanentId> = [2, 9, 16, 23, 40].map(pid).to_vec();
        let cases: Vec<(Body, Body, Option<&[PermanentId]>)> = vec![
            (
                gathering(Membership::Adults),
                council(SeatMethod::Election),
                Some(five.as_slice()),
            ),
            (
                gathering(Membership::Adults),
                council(SeatMethod::Lot),
                Some(everyone.as_slice()),
            ),
            (
                council(SeatMethod::Election),
                gathering(Membership::Elders),
                None,
            ),
            (
                gathering(Membership::Adults),
                gathering(Membership::Elders),
                None,
            ),
        ];
        let mut households: Vec<PermanentId> = adults.iter().map(|a| a.1).collect();
        households.push(pid(999));
        households.sort_unstable();
        households.dedup();
        let mut spared_some = 0;
        for (n, (current, b, sitters)) in cases.iter().enumerate() {
            let evenings = Evenings {
                admitted_by: &admitted_by,
                current: *current,
                adults: &adults,
                evening: 0.03,
            };
            for which in [vec![0usize, 1, 2, 3, 4, 5], vec![1, 3, 4], vec![3], vec![]] {
                let those: Vec<&Seen> = which.iter().map(|&i| &decisions[i]).collect();
                for own in [false, true] {
                    let each = evenings.spared_each(&those, b, *sitters, own);
                    for &h in &households {
                        let theirs: Vec<&Seen> = those
                            .iter()
                            .copied()
                            .filter(|s| !own || s.stances.iter().any(|r| r.1 == h))
                            .collect();
                        let alone = evenings.spared_nights(&theirs, b, *sitters, &|hh| hh == h);
                        let at_once = each
                            .binary_search_by_key(&h, |x| x.0)
                            .map_or(0.0, |i| each[i].1);
                        assert_eq!(
                            at_once.to_bits(),
                            alone.to_bits(),
                            "case {n}, decisions {which:?}, own {own}, household {h}"
                        );
                        spared_some += u32::from(alone != 0.0);
                    }
                }
            }
        }
        assert!(spared_some > 100, "the cases spare evenings: {spared_some}");
    }

    /// A decision looked up by who was at it answers as reading every stance does: the stances of
    /// each, and for a household the stake of the first of its people taken down.
    #[test]
    fn a_decision_is_looked_up_by_person_and_by_household() {
        let (adults, decisions) = seen_by_forty();
        for s in &decisions {
            let index = SeenBy::of(s);
            for &(p, h) in &adults {
                let read: Vec<(PermanentId, Stance)> = s
                    .stances
                    .iter()
                    .filter(|r| r.0 == p)
                    .map(|r| (r.0, r.2))
                    .collect();
                assert_eq!(index.stances_of(p), read.as_slice());
                assert_eq!(
                    index.stake(h),
                    s.stances.iter().find(|r| r.1 == h).map(|r| r.3)
                );
            }
            assert!(index.stances_of(pid(999)).is_empty());
            assert_eq!(index.stake(pid(999)), None);
        }
        // What a body that would have turned decisions 0 and 4 brings a household: its stake in
        // each it is asked of, one gained and one lost, and the evenings it is spared.
        let seen: Vec<SeenBy> = decisions.iter().map(SeenBy::of).collect();
        let judged = Rejudged {
            turned: vec![-1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            spared: vec![(pid(103), 0.25)],
        };
        let h = pid(103);
        let stake = |i: usize| seen[i].stake(h).unwrap_or(0.0);
        assert!(stake(0) != 0.0 && stake(4) != 0.0, "it was at both");
        assert_eq!(
            judged.gain(h, 0..6, &seen, 10.0),
            0.25 + (-stake(0) / 10.0 + stake(4) / 10.0)
        );
        assert_eq!(
            judged.gain(h, [1, 4].into_iter(), &seen, 10.0),
            0.25 + stake(4) / 10.0
        );
        assert_eq!(judged.gain(pid(999), 0..6, &seen, 10.0), 0.0);
    }

    /// Those whose lot counts when someone weighs a move are found from the ties kept, the same
    /// and in the same order as by asking every member; a stranger is not among them, nor someone
    /// tied to them who is no member.
    #[test]
    fn those_a_sponsor_counts_on_are_found_from_ties_as_by_asking_every_member() {
        use crate::ties::{Act, TieParams};
        let tp = TieParams::core();
        let members: Vec<(PermanentId, PermanentId)> =
            (1..=60).map(|p| (pid(p), pid(100 + p / 3))).collect();
        let mut pop = Population::new();
        // Each knows a few others, some of them no members (61 to 70), kindly or not.
        for p in 1..=60u64 {
            for k in 1..=5u64 {
                let to = (p * 11 + k * k * 7) % 70 + 1;
                let act = if (p + k).is_multiple_of(4) {
                    Act::TookFromUs
                } else {
                    Act::GiftReceived
                };
                let day = (p % 9) as i64;
                pop.ties.record(pid(p), pid(to), act, 1.0, 0.0, day, &tp);
            }
        }
        let weighing: Vec<PermanentId> = (1..=60).step_by(4).map(pid).collect();
        let day = 30;
        let regards = pop.regards_for(&members, &weighing, day, &tp);
        let (mut strangers, mut liked, mut known) = (0, 0, 0);
        for &d in &weighing {
            let near = pop.counted_on(&members, &regards, d, day, &tp);
            let asked: Vec<(PermanentId, PermanentId, f64, bool)> = members
                .iter()
                .filter(|m| m.0 != d)
                .filter_map(|&(a, h)| {
                    let regard = pop.ties.regard(a, d, day, &tp).clamp(0.0, 1.0);
                    let known = pop.ties.known(d, a, day, &tp) > 0.0;
                    (regard > 0.0 || known).then_some((a, h, regard, known))
                })
                .collect();
            assert_eq!(near, asked, "{d}");
            liked += near.iter().filter(|n| n.2 > 0.0).count();
            known += near.iter().filter(|n| n.3).count();
            strangers += members.len() - 1 - near.len();
        }
        assert!(
            strangers > 0 && liked > 0 && known > 0,
            "strangers both ways {strangers}, regard {liked}, known {known}"
        );
    }

    #[test]
    fn going_out_is_away_and_walking_home_is_not() {
        let home = (100.0, 100.0);
        let walk = |to| Step::Walk { to };
        let work = Step::Work { minutes: 30 };
        // From home to the hearth 40 m off, and back: away.
        assert!(away_from_home(
            &[walk((140.0, 100.0)), work, walk(home)],
            home,
            home
        ));
        // Home from the hearth, to sleep: never away.
        assert!(!away_from_home(&[walk(home), work], (140.0, 100.0), home));
        // Work where they stand: away only if they stand off the plot.
        assert!(away_from_home(&[work], (140.0, 100.0), home));
        assert!(!away_from_home(&[work], (110.0, 100.0), home));
        // A store beside the home is on its plot.
        assert!(!away_from_home(&[walk((115.0, 105.0)), work], home, home));
    }

    #[test]
    fn a_trade_law_brings_sellers_back_buyers_and_costs_the_buyers_their_purchases() {
        use super::super::duties::BoughtAway;
        let id = |n: u64| PermanentId::from_raw(n).expect("nonzero");
        let (buyer, seller, other, there) = (id(1), id(2), id(3), id(9));
        // Two sickles (good 0, a tool) bought by the buyer's household at `there`, one by
        // another's; a unit is worth 1,000 kcal to each; the seller offers tools at home.
        let t = TradeForecast {
            away: vec![
                BoughtAway {
                    household: buyer,
                    market: there,
                    good: 0,
                    units: 2.0,
                    payment: 1,
                    paid: 0.0,
                },
                BoughtAway {
                    household: other,
                    market: there,
                    good: 0,
                    units: 1.0,
                    payment: 1,
                    paid: 0.0,
                },
            ],
            unit: vec![(buyer, 0, 1000.0), (seller, 0, 1000.0), (other, 0, 1000.0)],
            sellers: vec![(seller, GoodUse::Tool)],
            purpose: vec![GoodUse::Tool],
            households: 3,
            duties: Vec::new(),
            orgs: Vec::new(),
            home: Vec::new(),
        };
        // A duty of a quarter: the buyer owes 500 kcal and gets its share of what the store takes
        // (750 / 3); the seller gets back a quarter of the three bought, at its margin of a fifth
        // (150), and its share of the store.
        let (gain, cost) = t.duty(buyer, 0.25, GoodUse::Tool, false, 0.2);
        assert!((cost - 500.0).abs() < 1e-9 && (gain - 250.0).abs() < 1e-9);
        let (gain, cost) = t.duty(seller, 0.25, GoodUse::Tool, false, 0.2);
        assert!(cost == 0.0 && (gain - 400.0).abs() < 1e-9, "{gain}");
        // Spared as one that offers tools, the seller would owe nothing on its own purchases.
        assert_eq!(t.duty(seller, 0.25, GoodUse::Tool, true, 0.2).1, 0.0);
        // On food, nothing.
        assert_eq!(t.duty(buyer, 0.25, GoodUse::Food, false, 0.2), (0.0, 0.0));
        // An embargo on `there` costs the buyer the saving on its two (at the margin); the seller
        // gets the margin on all three back.
        let (gain, cost) = t.embargo(buyer, there, 0.2);
        assert!((cost - 400.0).abs() < 1e-9 && gain == 0.0);
        let (gain, cost) = t.embargo(seller, there, 0.2);
        assert!(cost == 0.0 && (gain - 600.0).abs() < 1e-9);
        // Elsewhere, nothing.
        assert_eq!(t.embargo(buyer, id(8), 0.2), (0.0, 0.0));
        // With a duty of a quarter in force on tools, recognizing an organization the buyer's
        // household belongs to saves it the 500 kcal it owes, and costs each household its share
        // of what the store no longer takes (500 / 3).
        let org = id(20);
        let mut t = t;
        t.duties = vec![(GoodUse::Tool, 0.25, false)];
        t.orgs = vec![(org, GoodUse::Tool, vec![buyer], false)];
        let (gain, cost) = t.recognize(buyer, org);
        assert!((gain - 500.0).abs() < 1e-9 && (cost - 500.0 / 3.0).abs() < 1e-9);
        let (gain, cost) = t.recognize(seller, org);
        assert!(gain == 0.0 && (cost - 500.0 / 3.0).abs() < 1e-9);
        // Once recognized, the buyer's household owes the duty nothing.
        t.orgs[0].3 = true;
        assert_eq!(t.duty(buyer, 0.25, GoodUse::Tool, false, 0.2).1, 0.0);
        // A licence for an organization the seller belongs to: at home the other household sold
        // 4 sickles to the buyer, which the seller gets the margin on (800), and which costs the
        // other household its sales and the buyer what it bought (800 each). A staple: the
        // seller gets the margin on what the other, which also offers tools, fetched (one
        // sickle: 200), which costs that other as much.
        use crate::polity::{Grant, PrivilegeDef};
        t.orgs = vec![(org, GoodUse::Tool, vec![seller], true)];
        t.home = vec![(other, buyer, 0, 4.0)];
        let licence = PrivilegeDef {
            grant: Grant::Licence,
            purpose: GoodUse::Tool,
        };
        assert_eq!(t.privilege(seller, org, licence, 0.2), (800.0, 0.0));
        assert_eq!(t.privilege(other, org, licence, 0.2), (0.0, 800.0));
        assert_eq!(t.privilege(buyer, org, licence, 0.2), (0.0, 800.0));
        t.sellers.push((other, GoodUse::Tool));
        let staple = PrivilegeDef {
            grant: Grant::Staple,
            ..licence
        };
        assert_eq!(t.privilege(seller, org, staple, 0.2), (200.0, 0.0));
        assert_eq!(t.privilege(other, org, staple, 0.2), (0.0, 200.0));
        assert_eq!(t.privilege(buyer, org, staple, 0.2), (0.0, 0.0));
    }
}
