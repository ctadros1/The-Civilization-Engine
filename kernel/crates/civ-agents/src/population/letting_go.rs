//! What a polity is let go of once a year (L10): the names in its records that no rule asks for
//! any more, so that a world can live on without its past growing on every midnight and save.
//!
//! Three things, all by one gate ([`Population::laws_asked_for`] and [`names_kept_days`]):
//! - the dead, and those gone from the world, leave the list of who knows a law, whatever its
//!   standing. Whoever lives on keeps what they know, an exile among them;
//! - a law that ended long ago gives up who stood where on it and who knew it, and moves to the
//!   polity's old laws ([`Polity::old_laws`]), where nothing that asks about the laws in force
//!   walks past it;
//! - an election long over gives up who weighed standing, who polled and for whom, where those who
//!   stood said they stand, the factions' slates and the alliances.
//!
//! How many there were is kept in their place, and who proposed a law, how it was decided, who
//! stood in an election and who was seated stay as they are. Lives are the same with the sweep as
//! without it: that is what the gate is for, and what `civ-sim/tests/letting_go.rs` tries.

use super::*;
use crate::crime::{CaseStage, Standing};
use crate::polity::{LOOKED_BACK_DAYS, Law, LawStatus, Polity};
use crate::seats::{ElectionStage, Seats};

/// Purpose tag for the day of the year a polity's sweep falls on.
const PURPOSE_LETTING_GO: u64 = 0x6c65_7474_696e_6767; // "lettingg"

/// How long names are kept after a law was decided or an election ended, days: the longest any
/// rule looks back at them, and two days more, since some rules count from the evening before the
/// midnight that decided it and the sweep runs at the end of a midnight, when that day's rules
/// have asked already. Taken from the rules' own windows, so that content which lengthens one
/// lengthens this.
pub fn names_kept_days(params: &PeopleParams) -> i64 {
    let pp = &params.polity;
    [
        // Who stood with whom, what support a proposal got, how each body would have decided.
        pp.vote_memory_days,
        // Whom a patron saw stand against them.
        pp.owed_memory_days,
        // Who came to a gathering or learnt a law since the last review.
        pp.review_days,
        // Who sat at gatherings of late; rulings that struck a law down.
        params.crime.remember_days,
    ]
    .into_iter()
    .map(i64::from)
    .fold(LOOKED_BACK_DAYS, i64::max)
        + 2
}

/// Whether law `l` ended with nobody asking for its names since day `before`: neither proposed
/// nor in force, decided before then, and learnt by nobody since (whoever learnt a law of late
/// weighs moves at the next review, though it may have ended meanwhile).
fn long_over(l: &Law, before: i64) -> bool {
    !matches!(l.status, LawStatus::Proposed | LawStatus::InForce)
        && l.decided.unwrap_or(l.proposed).day_index() < before
        && l.known.iter().all(|k| k.1 < before)
}

/// The laws of `p` that ended before `before`, but for those `held`, give up their names and move
/// to its old laws.
fn put_by_ended_laws(p: &mut Polity, before: i64, held: &BTreeSet<PermanentId>) {
    // Those who know first of a council's first election are those who came to the amendment's
    // gathering, however long ago it was.
    let customs = p.versions.last().and_then(|v| v.law);
    let over = |l: &Law| long_over(l, before) && !held.contains(&l.id) && customs != Some(l.id);
    if !p.laws.iter().any(over) {
        return;
    }
    for mut l in std::mem::take(&mut p.laws) {
        if over(&l) {
            l.let_names_go();
            p.old_laws.push(l);
        } else {
            p.laws.push(l);
        }
    }
    // One held back a year may end up after younger ones: they are looked up by id.
    p.old_laws.sort_unstable_by_key(|l| l.id);
}

/// The elections of `p` that ended before `before` give up their names, but for the last one
/// counted for each make of council: its open ballots are counted again to weigh who should choose
/// that council (ADR-0024 §6), however old they are. Today's council is one of them, and a custom
/// taken back to a council it had before finds its last election whole.
fn let_go_of_votes(p: &mut Polity, before: i64) {
    let mut counted: Vec<Seats> = Vec::new();
    for e in p.elections.iter_mut().rev() {
        if e.stage == ElectionStage::Installed && !counted.contains(&e.seats) {
            counted.push(e.seats);
        } else if !e.stage.open() && e.ended.unwrap_or(e.poll_day) < before {
            e.let_names_go();
        }
    }
}

impl Population {
    /// Each polity whose day of the year it is is let go of what no rule asks for any more. The
    /// day is the polity's own, so that a world of many does not do them all at one midnight.
    pub(super) fn letting_go_day(&mut self, ctx: &Ctx) {
        if self.keep_every_name {
            return;
        }
        let day = ctx.now.day_index();
        let due: Vec<usize> = (0..self.polities.len())
            .filter(|&pi| {
                let key = [ctx.seed, PURPOSE_LETTING_GO, self.polities[pi].id.get()];
                Rng64::from_key(&key).next_u64() % DAYS_PER_YEAR as u64
                    == day.rem_euclid(DAYS_PER_YEAR) as u64
            })
            .collect();
        self.let_go_of_names(&due, day, ctx.params);
    }

    /// The sweep itself, for the polities `due` on day `day`. A second one that day finds nothing
    /// left to do.
    fn let_go_of_names(&mut self, due: &[usize], day: i64, params: &PeopleParams) {
        if due.is_empty() {
            return;
        }
        let before = day - names_kept_days(params);
        let held = self.laws_asked_for(before);
        let living = &self.index;
        for &pi in due {
            let p = &mut self.polities[pi];
            for l in &mut p.laws {
                l.let_go_of_gone(|q| living.contains_key(&q));
            }
            put_by_ended_laws(p, before, &held);
            let_go_of_votes(p, before);
        }
    }

    /// Every polity's yearly sweep, now, whatever day it is and whether or not every name is to be
    /// kept: for tests.
    #[doc(hidden)]
    pub fn let_go_of_names_for_tests(&mut self, ctx: &Ctx) {
        let all: Vec<usize> = (0..self.polities.len()).collect();
        self.let_go_of_names(&all, ctx.now.day_index(), ctx.params);
    }

    /// The laws whose names a rule may still ask for however long ago they were decided, `before`
    /// being the day names are kept from:
    /// - both sides' laws of an agreement offered or in force, or with a payment still open: who
    ///   knows of it holds a payment met or missed for or against the other polity;
    /// - the law of a case still to be heard, or whose finding left something still owed: who
    ///   knows the law holds the outcome, or a refusal to pay, against someone;
    /// - a law a ruling since `before` struck down: those who knew it and have not heard keep it.
    fn laws_asked_for(&self, before: i64) -> BTreeSet<PermanentId> {
        let mut held: BTreeSet<PermanentId> = BTreeSet::new();
        let owed: BTreeSet<PermanentId> = self
            .agreements
            .dues
            .iter()
            .filter(|d| d.open())
            .map(|d| d.agreement)
            .collect();
        for a in &self.agreements.list {
            if a.open() || a.in_force() || owed.contains(&a.id) {
                held.extend(a.laws.iter().flatten().copied());
            }
        }
        let owing: BTreeSet<u32> = self
            .order
            .obligations
            .iter()
            .filter(|o| o.standing == Standing::Open)
            .filter_map(|o| o.case)
            .collect();
        for c in &self.order.cases {
            let struck = c.challenge.is_some()
                && c.stage == CaseStage::Found
                && c.heard.is_some_and(|t| t.day_index() >= before);
            if c.stage == CaseStage::Open || struck || owing.contains(&c.id) {
                held.insert(c.law);
            }
        }
        held
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polity::{
        CustomVersion, IssueKind, Outcome, PolicyKind, PolityParams, Stance, StanceRecord,
    };
    use crate::seats::{
        Alliance, Candidate, Election, ElectionWhy, Package, SeatMethod, VoteLetGo,
    };

    fn pid(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("not zero")
    }

    fn at(day: i64) -> SimTime {
        SimTime::from_minutes(day * MINUTES_PER_DAY)
    }

    /// Law `id`, `status`, decided on day `day`: persons 1 to 3 came, two for and one against,
    /// and persons 1 to 4 know it.
    fn law(id: u64, status: LawStatus, day: i64) -> Law {
        let stand = |n: u64, stance: Stance| StanceRecord {
            person: pid(n),
            household: pid(100 + n),
            stance,
            gain: 0.0,
            regard: 0.0,
            owed: 0.0,
            opinion: 0.0,
            values: 0.0,
            view: 0.0,
        };
        Law {
            id: pid(id),
            policy: 0,
            kind: PolicyKind::CommonStore,
            levy_share: 0.1,
            holder: None,
            relief_days: 0.0,
            sanction: Default::default(),
            hours: (0, 0),
            status,
            sponsor: pid(1),
            proposed: at(day - 3),
            issue: IssueKind::Burned,
            meets_day: day - 1,
            decided: Some(at(day)),
            outcome: Some(Outcome::Passed),
            eligible: 4,
            stances: vec![
                stand(1, Stance::Support),
                stand(2, Stance::Support),
                stand(3, Stance::Oppose),
            ],
            known: (1..=4).map(|n| (pid(n), day)).collect(),
            compliance: Default::default(),
            watch: Default::default(),
            body: None,
            ends: None,
            agreement: None,
            target: None,
            let_go: Default::default(),
        }
    }

    fn polity(laws: Vec<Law>) -> Polity {
        let mut p = Polity::found(pid(9), pid(10), at(0), &PolityParams::core());
        p.laws = laws;
        p
    }

    fn ids(laws: &[Law]) -> Vec<u64> {
        laws.iter().map(|l| l.id.get()).collect()
    }

    #[test]
    fn names_are_kept_as_long_as_the_longest_memory_any_rule_has() {
        let mut params = crate::found::tests::params();
        assert!(names_kept_days(&params) > LOOKED_BACK_DAYS);
        let longer: [fn(&mut PeopleParams); 3] = [
            |p| p.polity.vote_memory_days = 3000,
            |p| p.polity.owed_memory_days = 3100,
            |p| p.crime.remember_days = 3200,
        ];
        for set in longer {
            let was = names_kept_days(&params);
            set(&mut params);
            assert!(names_kept_days(&params) > was);
        }
        assert_eq!(names_kept_days(&params), 3202);
    }

    #[test]
    fn laws_long_over_stand_apart_with_their_counts_and_the_rest_are_untouched() {
        let laws = vec![
            law(20, LawStatus::Lapsed, 10),
            law(21, LawStatus::InForce, 10),
            law(22, LawStatus::Rejected, 10),
            law(23, LawStatus::Superseded, 10),
            law(24, LawStatus::Rejected, 100),
            law(25, LawStatus::Proposed, 10),
            law(26, LawStatus::Lapsed, 10),
        ];
        let mut p = polity(laws);
        // Somebody learnt the last of them of late, before it lapsed.
        p.laws[6].learn(pid(5), 100);
        let whole = p.clone();
        let held = BTreeSet::from([pid(23)]);
        put_by_ended_laws(&mut p, 100, &held);
        assert_eq!(ids(&p.old_laws), [20, 22]);
        assert_eq!(ids(&p.laws), [21, 23, 24, 25, 26]);
        for (l, was) in p.all_laws().zip(&whole.laws) {
            assert_eq!(l.id, was.id, "all of them, oldest first");
            assert_eq!(l.counts(), was.counts());
            assert_eq!(l.knowers(), was.knowers());
            assert_eq!(p.law(was.id).map(|x| x.id), Some(was.id));
        }
        for l in &p.old_laws {
            assert!(l.stances.is_empty() && l.known.is_empty() && l.names_let_go());
            assert_eq!(l.counts(), (3, 2, 1));
            assert_eq!(l.knowers(), 4);
        }
        // Again the same day: nothing changes. Held no longer: it goes to its place by id.
        let once = p.clone();
        put_by_ended_laws(&mut p, 100, &held);
        assert_eq!(p, once);
        p.laws.retain(|l| l.id != pid(26));
        put_by_ended_laws(&mut p, 101, &BTreeSet::new());
        assert_eq!(ids(&p.old_laws), [20, 22, 23, 24]);
    }

    #[test]
    fn the_law_that_made_todays_custom_keeps_who_came_to_it() {
        let mut p = polity(vec![law(20, LawStatus::Lapsed, 10)]);
        p.versions.push(CustomVersion {
            body: p.body,
            since: at(10),
            law: Some(pid(20)),
            seized_by: None,
        });
        put_by_ended_laws(&mut p, 1000, &BTreeSet::new());
        assert_eq!(ids(&p.laws), [20]);
        assert_eq!(p.laws[0].stances.len(), 3);
    }

    fn election(id: u32, n: u8, stage: ElectionStage, ended: Option<i64>) -> Election {
        Election {
            id,
            why: ElectionWhy::TermEnding,
            seats: Seats {
                n,
                electorate: crate::polity::Membership::Adults,
                method: SeatMethod::Election,
                term_days: 365,
                by_settlement: false,
            },
            called: 1,
            stand_until: 5,
            poll_day: 6,
            stage,
            considered: vec![pid(1), pid(2), pid(3)],
            candidates: vec![Candidate {
                person: pid(1),
                day: 2,
                positions: vec![(0, 0.5), (1, 0.25)],
                district: None,
            }],
            ballots: vec![(pid(2), vec![pid(1)]), (pid(3), vec![pid(1)])],
            totals: vec![(pid(1), 2)],
            winners: vec![pid(1)],
            by_lot: false,
            ended,
            until: 400,
            endorsements: vec![(pid(31), vec![pid(1)]), (pid(30), vec![pid(1)])],
            districts: Vec::new(),
            alliances: vec![Alliance {
                factions: [pid(30), pid(31)],
                package: Package::Common,
            }],
            let_go: VoteLetGo::default(),
        }
    }

    #[test]
    fn the_last_election_of_each_make_of_council_keeps_its_ballots() {
        use ElectionStage::{Installed, NoVoters, Polling};
        let mut p = polity(Vec::new());
        p.elections = vec![
            election(1, 3, Installed, Some(7)),
            election(2, 5, Installed, Some(7)),
            election(3, 3, Installed, Some(7)),
            election(4, 3, NoVoters, Some(7)),
            election(5, 3, NoVoters, Some(100)),
            election(6, 3, Polling, None),
        ];
        let whole = p.elections.clone();
        let_go_of_votes(&mut p, 100);
        for (e, was) in p.elections.iter().zip(&whole) {
            if [1, 4].contains(&e.id) {
                assert!(e.names_let_go() && e.ballots.is_empty() && e.considered.is_empty());
                assert!(e.endorsements.is_empty() && e.alliances.is_empty());
                assert!(e.candidates[0].positions.is_empty());
                let g = &e.let_go;
                assert_eq!(
                    (g.considered, g.polled, g.positions, g.alliances),
                    (3, 2, 2, 1)
                );
                assert_eq!(e.let_go.backers, [pid(30), pid(31)]);
                // What the record says of it still stands.
                assert_eq!(e.turnout(), was.turnout());
                assert!(e.stood(pid(1)) && e.backed_by(pid(31)) && !e.backed_by(pid(32)));
                assert_eq!((&e.totals, &e.winners), (&was.totals, &was.winners));
            } else {
                assert_eq!(e, was, "election {} is whole", e.id);
            }
        }
        let once = p.clone();
        let_go_of_votes(&mut p, 100);
        assert_eq!(p, once);
    }
}
