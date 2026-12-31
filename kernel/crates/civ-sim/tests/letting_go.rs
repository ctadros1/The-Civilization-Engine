//! Once a year each polity is let go of the names no rule asks for any more (L10): who stood where
//! on laws long over, who knew them, who polled in elections long past, and the dead among those
//! who know a law. How many there were stays. Lives are the same with it as without it, a second
//! sweep the same day changes nothing, what a rule may still ask for is held back, and the pages
//! say that names were not kept.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::agreements::{Agreement, AgreementState, Due, DueState};
use civ_agents::crime::{Case, CaseStage, Obligation, Owed, Standing};
use civ_agents::polity::{
    CrossingSite, IssueKind, Law, LawStatus, Membership, Outcome, PlanLaid, Polity, RaiseSite,
    Stance, StanceRecord, WellSite,
};
use civ_agents::population::names_kept_days;
use civ_agents::seats::{Candidate, Election, ElectionStage, ElectionWhy, SeatMethod, Seats};
use civ_agents::uses::Place;
use civ_content::ContentRegistry;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{PermanentId, SimTime};
use civ_land::RectCm;
use civ_land::plans::{Axis, Grid, Layout, Parcel};
use civ_schema::SAVE_SCHEMA_VERSION;
use civ_sim::persist::agents::SECTION_POLITY;
use civ_sim::persist::{self, SECTION_META};
use civ_sim::{NewWorld, SPEED_MAX, Sim};
use commons_persist::{DEFAULT_ZSTD_LEVEL, Limits, SaveDir, SaveKind, SnapshotReader};

/// A day long before any rule looks back to, for a world a few days old.
const LONG_AGO: i64 = -1000;

/// The laws [`plant`] puts in a polity's records.
const PLANTED: usize = 6;

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the core content loads")
    })
}

fn world(size_cells: u32, band_size: u32, neighbours: Vec<u32>) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Letting go".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells,
            band_size,
            neighbours_known: !neighbours.is_empty(),
            neighbours,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// A founding band with some families sent to it, lived ten days to a midnight, and `n` ids given
/// before anything else had one, as the ids of laws older than everything there would be.
fn village(n: usize) -> (Sim, Vec<PermanentId>) {
    let mut sim = world(512, 0, Vec::new());
    let ids = (0..n).map(|_| sim.allocate_id_for_tests()).collect();
    sim.send_families_to_hearth(4);
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    (sim, ids)
}

fn at(day: i64) -> SimTime {
    SimTime::from_minutes(day * MINUTES_PER_DAY)
}

/// The adults of settlement `s` with their households, in id order.
fn adults_of(sim: &Sim, s: PermanentId) -> Vec<(PermanentId, PermanentId)> {
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people();
    let mut out: Vec<(PermanentId, PermanentId)> = pop
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) >= grown)
        .filter(|p| {
            pop.household(p.household)
                .is_some_and(|h| h.settlement == Some(s))
        })
        .map(|p| (p.id, p.household))
        .collect();
    out.sort_unstable();
    out
}

/// Law `id` of template `core:policy/against_taking`, `status`, decided on day `day` with every
/// one of `adults` there: every third stood against it, and all of them know it.
fn law(
    sim: &Sim,
    id: PermanentId,
    status: LawStatus,
    day: i64,
    adults: &[(PermanentId, PermanentId)],
) -> Law {
    let policies = &sim.rules().catalog.policies;
    let policy = policies
        .iter()
        .position(|d| d.id == "core:policy/against_taking")
        .expect("the core content has the template");
    Law {
        id,
        policy: policy as u16,
        kind: policies[policy].kind,
        levy_share: 0.0,
        holder: None,
        relief_days: 0.0,
        sanction: Default::default(),
        hours: (0, 0),
        status,
        sponsor: adults[0].0,
        proposed: at(day - 1),
        issue: IssueKind::CasesWaiting,
        meets_day: day - 1,
        decided: Some(at(day)),
        outcome: Some(if status == LawStatus::Rejected {
            Outcome::Failed
        } else {
            Outcome::Passed
        }),
        eligible: adults.len() as u32,
        stances: adults
            .iter()
            .enumerate()
            .map(|(k, &(person, household))| StanceRecord {
                person,
                household,
                stance: if k % 3 == 2 {
                    Stance::Oppose
                } else {
                    Stance::Support
                },
                gain: 0.5,
                regard: 0.0,
                opinion: 0.0,
                values: 0.0,
                view: 0.0,
                owed: 0.0,
            })
            .collect(),
        known: adults.iter().map(|&(p, _)| (p, day)).collect(),
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        agreement: None,
        target: None,
        let_go: Default::default(),
    }
}

/// `laws` stand before those polity `pi` made itself, as older ones do.
fn older_laws(sim: &mut Sim, pi: usize, mut laws: Vec<Law>) {
    let polity = &mut sim.people_mut_for_tests().polities[pi];
    laws.append(&mut polity.laws);
    polity.laws = laws;
}

/// The first polity's records of long ago: laws lapsed, rejected and superseded then, one passed
/// then and still in force, one rejected lately, and one lapsed then that somebody learnt lately.
fn plant(sim: &mut Sim, ids: &[PermanentId]) {
    let adults = adults_of(sim, sim.people().polities[0].settlement);
    assert!(adults.len() > 6, "a village of {} adults", adults.len());
    let lately = sim.now().day_index() - 100;
    let mut laws: Vec<Law> = [
        (LawStatus::Lapsed, LONG_AGO),
        (LawStatus::Rejected, LONG_AGO + 1),
        (LawStatus::Superseded, LONG_AGO + 2),
        (LawStatus::InForce, LONG_AGO + 3),
        (LawStatus::Lapsed, LONG_AGO + 4),
        (LawStatus::Rejected, lately),
    ]
    .into_iter()
    .zip(ids)
    .map(|((status, day), &id)| law(sim, id, status, day, &adults))
    .collect();
    assert_eq!(laws.len(), PLANTED);
    laws[4].known[1].1 = lately;
    older_laws(sim, 0, laws);
}

/// Three elections of long ago to one make of council, the last of them the one whose ballots a
/// rule still counts.
fn plant_elections(sim: &mut Sim) {
    let adults = adults_of(sim, sim.people().polities[0].settlement);
    let stood = [adults[0].0, adults[3].0];
    let polity = &mut sim.people_mut_for_tests().polities[0];
    assert!(polity.elections.is_empty());
    polity.elections = (0..3u32)
        .map(|k| {
            let called = LONG_AGO + 60 * i64::from(k);
            Election {
                id: k + 1,
                why: ElectionWhy::TermEnding,
                seats: Seats {
                    n: 5,
                    electorate: Membership::Adults,
                    method: SeatMethod::Election,
                    term_days: 60,
                    by_settlement: false,
                },
                called,
                stand_until: called + 5,
                poll_day: called + 6,
                stage: ElectionStage::Installed,
                considered: adults.iter().map(|a| a.0).collect(),
                candidates: stood
                    .iter()
                    .map(|&person| Candidate {
                        person,
                        day: called + 1,
                        positions: vec![(0, 0.5)],
                        district: None,
                    })
                    .collect(),
                ballots: adults.iter().map(|a| (a.0, vec![stood[0]])).collect(),
                totals: vec![(stood[0], adults.len() as u32), (stood[1], 0)],
                winners: stood.to_vec(),
                by_lot: false,
                ended: Some(called + 7),
                until: called + 67,
                endorsements: Vec::new(),
                districts: Vec::new(),
                alliances: Vec::new(),
                let_go: Default::default(),
            }
        })
        .collect();
}

/// Every polity's yearly sweep, today.
fn sweep(sim: &mut Sim) {
    sim.with_ctx_for_tests(|people, ctx| people.let_go_of_names_for_tests(ctx));
}

/// Someone other than the first adult, who proposed every law planted, dies.
fn one_dies(sim: &mut Sim) -> PermanentId {
    let dead = adults_of(sim, sim.people().polities[0].settlement)[2].0;
    sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, dead));
    assert!(sim.people().person(dead).is_none());
    dead
}

fn ids_of(laws: &[Law]) -> Vec<PermanentId> {
    laws.iter().map(|l| l.id).collect()
}

/// The sections that differ, `meta` (which names the save a world came from) aside, and with
/// `but_polities` the polities' too.
fn differing(a: &Sim, b: &Sim, but_polities: bool) -> Vec<String> {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    if a.len() != b.len() {
        return vec![format!("{} sections against {}", a.len(), b.len())];
    }
    a.iter()
        .zip(&b)
        .filter(|(x, _)| x.tag != SECTION_META && !(but_polities && x.tag == SECTION_POLITY))
        .filter(|(x, y)| x.tag != y.tag || x.bytes != y.bytes)
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

/// `sim` saved, and the save loaded as one of schema `version`.
fn saved_and_loaded(sim: &mut Sim, version: u32) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "letting go").expect("saves");
    let mut info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    info.schema_version = version;
    let again = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let path = commons_persist::publish_file(
        again.path(),
        "g0000000001-manual.tcesave",
        &info,
        &persist::encode_sections(sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let mut loaded = persist::load(&path, content()).expect("loads");
    loaded.set_household_resolved(sim.household_resolved().clone());
    loaded
}

/// Whether every settlement's days are lived household by household.
fn household_by_household(sim: &mut Sim) {
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
}

/// The village with its records of long ago lived `days` days by two copies of it, one let go of
/// their names on the first and one keeping every name: the same lives, midnight after midnight.
fn lives_alike(by_household: bool, days: u32) {
    let copy = |keeps: bool| {
        let (mut sim, ids) = village(PLANTED);
        plant(&mut sim, &ids);
        plant_elections(&mut sim);
        sim.people_mut_for_tests().keep_every_name = keeps;
        sim.set_speed(SPEED_MAX).expect("Max");
        if by_household {
            household_by_household(&mut sim);
        }
        one_dies(&mut sim);
        sim
    };
    let none: Vec<String> = Vec::new();
    let (mut keeps, mut lets_go) = (copy(true), copy(false));
    assert_eq!(differing(&keeps, &lets_go, false), none, "two of one world");
    sweep(&mut lets_go);
    // As the sweep was run: a context made for it and nothing done.
    keeps.with_ctx_for_tests(|_, _| ());
    assert_eq!(lets_go.people().polities[0].old_laws.len(), 3);
    for day in 1..=days {
        keeps.advance_to_midnight().expect("advances");
        lets_go.advance_to_midnight().expect("advances");
        assert_eq!(
            differing(&keeps, &lets_go, true),
            none,
            "household by household {by_household}: sections differ on day {day}"
        );
    }
    let kept = &keeps.people().polities[0];
    assert!(kept.old_laws.is_empty(), "every name was kept");
    // What each polity came to is the same too, once the other is let go of its names as well.
    sweep(&mut keeps);
    sweep(&mut lets_go);
    assert_eq!(differing(&keeps, &lets_go, false), none, "both let go");
}

#[test]
fn a_household_resolved_month_is_lived_alike_with_old_names_and_without() {
    lives_alike(true, 30);
}

#[test]
fn accelerated_days_are_lived_alike_with_old_names_and_without() {
    lives_alike(false, 8);
}

/// Nothing is planted: the names let go of are those of laws the village itself made.
#[test]
#[ignore = "four years of two villages; run it when the sweep or what a rule looks back at changes"]
fn years_are_lived_alike_with_the_yearly_sweep_and_without() {
    let copy = |keeps: bool| {
        let (mut sim, _) = village(0);
        sim.people_mut_for_tests().keep_every_name = keeps;
        sim.set_speed(SPEED_MAX).expect("Max");
        household_by_household(&mut sim);
        sim
    };
    let none: Vec<String> = Vec::new();
    let (mut keeps, mut lets_go) = (copy(true), copy(false));
    for day in 1..=4 * DAYS_PER_YEAR {
        keeps.advance_to_midnight().expect("advances");
        lets_go.advance_to_midnight().expect("advances");
        if day % 30 == 0 {
            assert_eq!(
                differing(&keeps, &lets_go, true),
                none,
                "sections differ on day {day}"
            );
        }
    }
    let old = |sim: &Sim| -> usize { sim.people().polities.iter().map(|p| p.old_laws.len()).sum() };
    assert_eq!(old(&keeps), 0);
    assert!(old(&lets_go) > 0, "no law was old enough to let go of");
    sweep(&mut keeps);
    sweep(&mut lets_go);
    assert_eq!(differing(&keeps, &lets_go, false), none, "both let go");
}

#[test]
fn old_laws_give_up_their_names_the_dead_leave_the_rest_and_a_second_sweep_does_nothing() {
    let (mut sim, ids) = village(PLANTED);
    plant(&mut sim, &ids);
    plant_elections(&mut sim);
    let dead = one_dies(&mut sim);
    let was: Polity = sim.people().polities[0].clone();
    sweep(&mut sim);

    let p = &sim.people().polities[0];
    assert_eq!(ids_of(&p.old_laws), ids[..3]);
    assert_eq!(ids_of(&p.laws[..3]), ids[3..]);
    for l in &p.old_laws {
        assert!(l.stances.is_empty() && l.known.is_empty());
    }
    for (l, before) in p.all_laws().zip(&was.laws) {
        assert_eq!(l.id, before.id);
        assert_eq!(l.counts(), before.counts(), "how many came");
        assert_eq!(l.knowers(), before.knowers(), "how many knew it");
        assert_eq!((l.sponsor, l.status), (before.sponsor, before.status));
        assert_eq!((l.decided, l.outcome), (before.decided, before.outcome));
    }
    // Those not long over keep who stood where, and the living who know them.
    for (l, before) in p.laws.iter().zip(&was.laws[3..]) {
        assert_eq!(l.stances, before.stances);
        let mut living = before.known.clone();
        living.retain(|k| k.0 != dead);
        assert_eq!(l.known, living);
    }
    // The last election keeps its ballots; the two before it only how many polled.
    for e in &p.elections[..2] {
        assert!(e.ballots.is_empty() && e.names_let_go());
    }
    assert_eq!(p.elections[2], was.elections[2]);
    for (e, before) in p.elections.iter().zip(&was.elections) {
        assert_eq!(e.turnout(), before.turnout());
        assert_eq!((&e.totals, &e.winners), (&before.totals, &before.winners));
    }

    let once = persist::encode_sections(&sim);
    sweep(&mut sim);
    let twice = persist::encode_sections(&sim);
    assert_eq!(once.len(), twice.len());
    for (a, b) in once.iter().zip(&twice) {
        assert!(a.tag == b.tag && a.bytes == b.bytes, "{} changed", a.tag);
    }
}

#[test]
fn an_exile_who_lives_on_elsewhere_keeps_what_they_know() {
    let mut sim = world(768, 50, vec![50]);
    let id = sim.allocate_id_for_tests();
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == a)
        .expect("its polity");
    let adults = adults_of(&sim, a);
    let in_force = law(&sim, id, LawStatus::InForce, LONG_AGO, &adults);
    older_laws(&mut sim, pi, vec![in_force]);
    // Three of the other settlement are children of the one sent away, who goes to them.
    let (exile, dead) = (adults[0].0, adults[1].0);
    let female = sim
        .people()
        .person(exile)
        .is_some_and(|p| p.sex == civ_agents::Sex::Female);
    let theirs: Vec<PermanentId> = adults_of(&sim, b).iter().take(3).map(|x| x.0).collect();
    let pop = sim.people_mut_for_tests();
    for c in theirs {
        let r = pop.records.get_mut(&c).expect("on record");
        if female {
            r.mother = Some(exile);
        } else {
            r.father = Some(exile);
        }
    }
    sim.exile_for_tests(exile);
    sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, dead));
    let pop = sim.people();
    let home = pop.person(exile).and_then(|p| pop.household(p.household));
    assert_eq!(home.and_then(|h| h.settlement), Some(b), "they live on");
    sweep(&mut sim);
    let l = sim.people().polities[pi].law(id).expect("on record");
    assert!(l.knows(exile), "who lives on keeps what they know");
    assert!(!l.knows(dead));
    assert_eq!(l.known.len() + 1, adults.len());
    assert_eq!(l.knowers(), adults.len() as u32);
}

#[test]
fn a_law_a_rule_may_still_ask_for_keeps_its_names_until_none_does() {
    let (mut sim, ids) = village(14);
    let adults = adults_of(&sim, sim.people().polities[0].settlement);
    let laws: Vec<Law> = ids[..9]
        .iter()
        .map(|&id| law(&sim, id, LawStatus::Lapsed, LONG_AGO, &adults))
        .collect();
    older_laws(&mut sim, 0, laws);
    let today = sim.now().day_index();
    let window = names_kept_days(&sim.rules().people);
    let (us, them) = (sim.people().polities[0].id, ids[9]);
    let settlement = sim.people().polities[0].settlement;
    let agreement = |id: PermanentId, law: PermanentId, state: AgreementState| Agreement {
        id,
        polities: [us, them],
        negotiators: [adults[0].0, adults[1].0],
        clauses: Vec::new(),
        term_days: 365,
        made: LONG_AGO,
        laws: [Some(law), None],
        passed: [Some(LONG_AGO); 2],
        heard: [Some(LONG_AGO); 2],
        state,
    };
    let over = AgreementState::Ended {
        day: LONG_AGO + 365,
        by: None,
    };
    let case = |id: u32, law: PermanentId, stage: CaseStage, heard: Option<i64>| Case {
        id,
        incident: 0,
        settlement,
        law,
        accuser: adults[0].1,
        by: adults[0].0,
        accused: adults[1].0,
        accused_household: adults[1].1,
        kcal: 8_000.0,
        leads: Vec::new(),
        opened: LONG_AGO,
        stage,
        heard: heard.map(at),
        eligible: 0,
        stances: Vec::new(),
        exiled: false,
        forum: None,
        challenge: None,
        tags: 0,
        departed: None,
        loan: None,
        building: None,
    };
    {
        let pop = sim.people_mut_for_tests();
        // An agreement in force; one over with a payment still open; one over and paid.
        pop.agreements.list = vec![
            agreement(ids[10], ids[0], AgreementState::InForce { since: LONG_AGO }),
            agreement(ids[11], ids[1], over),
            agreement(ids[12], ids[2], over),
        ];
        pop.agreements.dues = vec![Due {
            id: ids[13],
            agreement: ids[11],
            clause: 0,
            from: us,
            to: them,
            good: 0,
            owed_kg: 10.0,
            made: LONG_AGO,
            due: LONG_AGO + 30,
            set_aside_kg: 0.0,
            arrived_kg: 0.0,
            carrier: None,
            state: DueState::Open,
            stores: Vec::new(),
            stores_at: at(LONG_AGO),
            flows: Default::default(),
        }];
        // A case still to be heard; one found with its finding still owed; one found and paid; a
        // law a ruling struck down lately, and one struck down long ago.
        let mut struck = case(4, ids[6], CaseStage::Found, Some(today - 100));
        struck.challenge = Some(ids[0]);
        let mut struck_then = case(5, ids[7], CaseStage::Found, Some(LONG_AGO));
        struck_then.challenge = Some(ids[0]);
        pop.order.cases = vec![
            case(1, ids[3], CaseStage::Open, None),
            case(2, ids[4], CaseStage::Found, Some(LONG_AGO)),
            case(3, ids[5], CaseStage::Found, Some(LONG_AGO)),
            struck,
            struck_then,
        ];
        let owed = |id: u32, case: u32, standing: Standing| Obligation {
            id,
            incident: 0,
            kind: Owed::Restitution,
            case: Some(case),
            debtor: adults[1].1,
            beneficiary: adults[0].1,
            kcal: 8_000.0,
            paid_kcal: 0.0,
            made: LONG_AGO,
            due: LONG_AGO + 30,
            standing,
            answer: None,
        };
        pop.order.obligations = vec![owed(1, 2, Standing::Open), owed(2, 3, Standing::Met)];
    }
    sweep(&mut sim);
    let p = &sim.people().polities[0];
    assert_eq!(
        ids_of(&p.old_laws),
        [ids[2], ids[5], ids[7], ids[8]],
        "those nothing asks for"
    );
    for held in [ids[0], ids[1], ids[3], ids[4], ids[6]] {
        let l = p.laws.iter().find(|l| l.id == held).expect("held back");
        assert_eq!(l.stances.len(), adults.len());
        assert_eq!(l.known.len(), adults.len());
    }
    // Each of them over: they go too, to their places among the others.
    let pop = sim.people_mut_for_tests();
    pop.agreements.list[0].state = over;
    pop.agreements.dues[0].state = DueState::Met { day: today };
    pop.order.cases[0].stage = CaseStage::NotFound;
    pop.order.obligations[0].standing = Standing::Met;
    pop.order.cases[3].heard = Some(at(today - window - 1));
    sweep(&mut sim);
    assert_eq!(ids_of(&sim.people().polities[0].old_laws), ids[..9]);
}

#[test]
fn a_world_let_go_of_old_names_goes_on_alike_from_its_save() {
    let (mut sim, ids) = village(PLANTED);
    plant(&mut sim, &ids);
    sim.set_speed(SPEED_MAX).expect("Max");
    household_by_household(&mut sim);
    one_dies(&mut sim);
    sweep(&mut sim);
    sim.advance_to_midnight().expect("advances");
    let mut loaded = saved_and_loaded(&mut sim, SAVE_SCHEMA_VERSION);
    let none: Vec<String> = Vec::new();
    assert_eq!(differing(&sim, &loaded, false), none, "as saved");
    let p = &loaded.people().polities[0];
    assert_eq!(ids_of(&p.old_laws), ids[..3]);
    assert_eq!(p.old_laws, sim.people().polities[0].old_laws);
    for day in 1..=10 {
        sim.advance_to_midnight().expect("advances");
        loaded.advance_to_midnight().expect("advances");
        assert_eq!(differing(&sim, &loaded, false), none, "on day {day}");
    }
}

/// A law's plan, the places it claimed, closed or would build on, and what was raised in common by
/// it, outlive the law in the polity's records; one by a law found nowhere is still refused.
/// Batch 1231b's five fifty-year worlds each held a plan by a law put by since, and four a
/// building, and none of their saves would load.
#[test]
fn what_laws_put_by_long_ago_laid_down_loads_and_lives_on() {
    let (mut sim, ids) = village(PLANTED);
    plant(&mut sim, &ids);
    let plan = PlanLaid {
        version: 1,
        grid: Grid {
            block_m: (60.0, 40.0),
            parcel_m: (20.0, 20.0),
            street_m: 6.0,
            blocks: (1, 1),
            square: false,
        },
        layout: Layout {
            origin: (100.0, 100.0),
            axis: Some(Axis::EastWest),
            streets: Vec::new(),
            sites: Vec::new(),
            parcels: vec![Parcel {
                rect: RectCm {
                    x: 10_000,
                    y: 10_000,
                    w: 2_000,
                    h: 2_000,
                },
                block: 0,
            }],
            refused: Default::default(),
        },
        staked_h: 0.0,
        refused_fields: Vec::new(),
    };
    let site = RaiseSite {
        labour_h: 120.0,
        ..RaiseSite::default()
    };
    // One of the laws was to raise a building.
    let policies = &sim.rules().catalog.policies;
    let raises = policies.iter().position(|d| d.raise.is_some());
    let raises = raises.expect("the core content has one that raises a building");
    let kind = policies[raises].kind;
    let program = policies[raises].raise.expect("as found").program as u16;
    let bridge = sim.rules().catalog.bridge_index("core:bridge/log_beam");
    let crossing = CrossingSite {
        cell: 7,
        system: bridge.expect("a log footbridge") as u16,
        span_m: 4.0,
        labour_h: 60.0,
    };
    let well = WellSite {
        cell: 9,
        rect: plan.layout.parcels[0].rect,
        system: 0,
        target_m: 6.0,
        labour_h: 200.0,
    };
    let polity = &mut sim.people_mut_for_tests().polities[0];
    let law = polity.laws.iter_mut().find(|l| l.id == ids[1]);
    let law = law.expect("a planted law");
    (law.policy, law.kind) = (raises as u16, kind);
    polity.plans = vec![(ids[0], plan)];
    polity.raises = vec![(ids[1], RaiseSite { program, ..site })];
    polity.claimed = vec![(ids[0], Place::Patch(5))];
    polity.closed = vec![(ids[0], Place::Source(6))];
    polity.sites = vec![(ids[0], crossing)];
    polity.wells = vec![(ids[0], well)];
    sweep(&mut sim);
    let p = &sim.people().polities[0];
    assert_eq!(ids_of(&p.old_laws), ids[..3], "its law is put by");
    assert_eq!((p.plans.len(), p.raises.len()), (1, 1), "and what it did");
    let p = p.clone();
    let mut loaded = saved_and_loaded(&mut sim, SAVE_SCHEMA_VERSION);
    let none: Vec<String> = Vec::new();
    assert_eq!(differing(&sim, &loaded, false), none, "as saved");
    let polity = &loaded.people().polities[0];
    assert_eq!((&polity.plans, &polity.raises), (&p.plans, &p.raises));
    assert_eq!((&polity.claimed, &polity.closed), (&p.claimed, &p.closed));
    assert_eq!((&polity.sites, &polity.wells), (&p.sites, &p.wells));
    sim.set_speed(SPEED_MAX).expect("Max");
    loaded.set_speed(SPEED_MAX).expect("Max");
    for day in 1..=3 {
        sim.advance_to_midnight().expect("advances");
        loaded.advance_to_midnight().expect("advances");
        assert_eq!(differing(&sim, &loaded, false), none, "on day {day}");
    }

    // By a law found nowhere, it is refused.
    let nowhere = sim.allocate_id_for_tests();
    sim.people_mut_for_tests().polities[0].plans[0].0 = nowhere;
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let refused = match persist::save(&mut sim, &saves, SaveKind::Manual, "no such law") {
        Err(e) => format!("{e:?}"),
        Ok(saved) => match persist::load(&saved.path, content()) {
            Err(e) => format!("{e:?}"),
            Ok(_) => "loaded".to_owned(),
        },
    };
    assert!(refused.contains("missing law"), "{refused}");
}

#[test]
fn an_older_save_loads_with_every_name_and_the_sweep_lets_go_of_them_later() {
    let (mut sim, ids) = village(PLANTED);
    plant(&mut sim, &ids);
    let mut loaded = saved_and_loaded(&mut sim, persist::SCHEMA_V237);
    let p = &loaded.people().polities[0];
    assert!(p.old_laws.is_empty(), "loading lets go of nothing");
    assert_eq!(p.laws, sim.people().polities[0].laws);
    sweep(&mut sim);
    sweep(&mut loaded);
    let (a, b) = (&sim.people().polities[0], &loaded.people().polities[0]);
    assert_eq!(ids_of(&b.old_laws), ids[..3]);
    assert_eq!((&a.laws, &a.old_laws), (&b.laws, &b.old_laws));
}

#[test]
fn the_pages_say_names_were_not_kept_and_never_that_nobody_came() {
    let (mut sim, ids) = village(PLANTED);
    plant(&mut sim, &ids);
    plant_elections(&mut sim);
    let came = sim.people().polities[0].laws[0].stances.len();
    sweep(&mut sim);
    let payload = civ_sim::frames::government::government_response(&sim);
    let info = civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&payload)
        .expect("a response")
        .body_as_government()
        .expect("the government");
    let laws = info.polities().expect("polities").get(0).laws();
    let laws = laws.expect("laws");
    for (k, &id) in ids.iter().enumerate() {
        let line = laws.iter().find(|l| l.id() == id.get()).expect("told of");
        let decision = line.decision().unwrap_or_default();
        let named = line.stances().map_or(0, |s| s.len());
        if k < 3 {
            assert!(decision.ends_with("were not kept"), "{decision}");
            assert!(decision.contains(&came.to_string()), "{decision}");
            assert_eq!((named, line.known()), (0, 0));
        } else {
            assert!(!decision.contains("not kept"), "{decision}");
            assert_eq!(named, came);
        }
    }
    let elections = civ_sim::frames::government::election_words(&sim, 0);
    assert_eq!(elections.len(), 3);
    for e in &elections {
        assert!(!e.turnout.contains("nobody polled"), "{}", e.turnout);
        assert!(e.turnout.contains("came to poll"), "{}", e.turnout);
        assert_eq!(e.turnout.contains("not kept"), e.id < 3, "{}", e.turnout);
    }
}
