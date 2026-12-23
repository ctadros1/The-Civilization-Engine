//! Amending the custom (plan §7 M4c slice AF; ADR-0013 §2, ADR-0017 §1): those a gathering
//! overruled weigh changing who decides, one change at a time, judged by how the new rule would
//! have decided what they saw; the present custom decides it; a passed amendment changes who
//! belongs to the body, who comes and who counts, and is kept as a version of the custom with the
//! law that made it; all of it saves and loads exactly.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::ChronicleKind;
use civ_agents::polity::{
    Body, Gathering, IssueKind, Law, LawStatus, Membership, Outcome, PolicyKind, Stance,
    StanceRecord,
};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::{flatbuffers, wire};
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};

const PRESET: &str = "core:worldgen/river_valley";
const DAY: i64 = 24 * 60;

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

/// The core content with the deliberators' choice made all but certain (a low temperature), so
/// the test sees what they would most likely do.
fn sure() -> ContentRegistry {
    let mut c = content().clone();
    c.people.params.polity.temperature = 0.05;
    c
}

fn world_with(content: &ContentRegistry, seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Custom".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates")
}

/// Each household's elder (its first member of an age to keep one), with the household, in
/// household order.
fn elders(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    let (now, adult) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people();
    let mut homes: Vec<_> = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement.is_some())
        .collect();
    homes.sort_by_key(|h| h.id);
    homes
        .iter()
        .filter_map(|h| {
            h.members
                .iter()
                .copied()
                .find(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= adult))
                .map(|e| (e, h.id))
        })
        .collect()
}

fn policy_of(sim: &Sim, kind: PolicyKind) -> u16 {
    sim.rules()
        .catalog
        .policies
        .iter()
        .position(|p| p.kind == kind)
        .expect("in core") as u16
}

/// A blank law of template `policy`, by id `id`, sponsored by `sponsor` today.
fn law(sim: &Sim, id: u64, policy: u16, sponsor: PermanentId) -> Law {
    let now = sim.now();
    Law {
        id: PermanentId::from_raw(sim.ids().peek_next() + 1_000_000 + id).expect("non-zero"),
        policy,
        kind: sim.rules().catalog.policies[usize::from(policy)].kind,
        levy_share: 0.0,
        holder: None,
        relief_days: 0.0,
        sanction: Default::default(),
        hours: (0, 0),
        status: LawStatus::Proposed,
        sponsor,
        proposed: now,
        issue: IssueKind::FoodShort,
        meets_day: now.day_index() + 1,
        decided: None,
        outcome: None,
        eligible: 0,
        stances: Vec::new(),
        known: vec![(sponsor, now.day_index())],
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        agreement: None,
        target: None,
    }
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, content: &ContentRegistry, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "custom").expect("saves");
    let mut loaded = persist::load(&saved.path, content).expect("loads");
    let same = |a: &Sim, b: &Sim| {
        let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    same(sim, &loaded);
    sim.advance_minutes(minutes).expect("advances");
    loaded.advance_minutes(minutes).expect("advances");
    same(sim, &loaded);
}

#[test]
fn those_a_thin_gathering_overruled_propose_to_amend_the_custom_one_change_at_a_time() {
    let sure = sure();
    let mut sim = world_with(&sure, 3);
    sim.advance_minutes(40 * DAY).expect("advances");
    let elders = elders(&sim);
    assert!(
        elders.len() >= 6,
        "a village of households: {}",
        elders.len()
    );
    // A common store three elders came to back, turned down because too few came: under the
    // founding custom a quarter of the adults must come, and only they did. By hand, as if it had
    // happened today; what they make of it is their own.
    let store = policy_of(&sim, PolicyKind::CommonStore);
    let backers: Vec<(PermanentId, PermanentId)> = elders.iter().copied().take(3).collect();
    let mut thin = law(&sim, 0, store, backers[0].0);
    let now = sim.now();
    thin.levy_share = 0.1;
    thin.relief_days = 5.0;
    thin.status = LawStatus::Rejected;
    thin.decided = Some(now);
    thin.outcome = Some(Outcome::NoQuorum);
    thin.stances = backers
        .iter()
        .map(|&(person, household)| StanceRecord {
            person,
            household,
            stance: Stance::Support,
            gain: 5.0,
            regard: 0.0,
            opinion: 0.0,
            values: 0.0,
            view: 0.0,
            owed: 0.0,
        })
        .collect();
    let pop = sim.people_mut_for_tests();
    let p = &mut pop.polities[0];
    // A plan the village put forward meanwhile (M8c slice CT) is set aside: this stages a law
    // of its own before an empty gathering.
    p.laws.retain(|l| l.kind != PolicyKind::Plan);
    let kept: Vec<PermanentId> = p.laws.iter().map(|l| l.id).collect();
    p.plans.retain(|(law, _)| kept.contains(law));
    if p.gathering
        .as_ref()
        .is_some_and(|g| g.law.is_some_and(|l| !kept.contains(&l)))
    {
        p.gathering = None;
    }
    assert!(
        p.laws.is_empty() && p.gathering.is_none(),
        "nothing before it yet: {:?}",
        p.laws.iter().map(|l| (l.kind, l.issue)).collect::<Vec<_>>()
    );
    thin.eligible = 40;
    p.laws.push(thin);
    p.reviewed = now.day_index() - 30;
    // Within the next review, one of them puts an amendment.
    let mut proposed = None;
    for _ in 0..8 {
        sim.advance_minutes(DAY).expect("advances");
        proposed = sim.people().polities[0]
            .laws
            .iter()
            .find(|l| l.kind == PolicyKind::AmendBody)
            .cloned();
        if proposed.is_some() {
            break;
        }
    }
    let amend = proposed.expect("someone the gathering overruled proposed an amendment");
    assert!(backers.iter().any(|b| b.0 == amend.sponsor), "{amend:?}");
    assert_eq!(amend.issue, IssueKind::Overruled);
    let founding = Body::gathering(&sure.people.params.polity);
    let body = amend.body.expect("the body it would make");
    assert_eq!(
        body.changes_from(&founding),
        1,
        "one change at a time: {body:?}"
    );
    // Under the elders the thin gathering would have passed it, and under a council, whose
    // sitters the sponsor expects to stand as those who came stood (M7a slices BO, BQ: taking
    // seats is one change, and saves the evenings of those who would not sit); under any other
    // single change it would not: those are the ones worth their proposing.
    assert!(
        matches!(body.members, Membership::Elders | Membership::Seats),
        "{body:?}"
    );
    let pop = sim.people();
    assert!(
        pop.chronicle.iter().any(
            |e| e.kind == ChronicleKind::LawProposed && e.name.contains("change of the custom")
        )
    );
    // The present custom decides it, whichever way.
    sim.advance_minutes(3 * DAY).expect("advances");
    let pop = sim.people();
    let decided = pop.polities[0]
        .laws
        .iter()
        .find(|l| l.id == amend.id)
        .expect("kept");
    assert!(decided.outcome.is_some(), "the gathering sat: {decided:?}");
    let versions = &pop.polities[0].versions;
    if decided.outcome == Some(Outcome::Passed) {
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[1].law, Some(amend.id));
        assert_eq!(pop.polities[0].body, body);
    } else {
        assert_eq!(versions.len(), 1, "a failed amendment changes nothing");
        assert_eq!(pop.polities[0].body, founding);
    }
    saves_and_goes_on_alike(&mut sim, &sure, DAY);
}

#[test]
fn an_amendment_passed_changes_who_decides_and_is_kept_as_a_version() {
    let mut sim = world_with(content(), 4);
    sim.advance_minutes(40 * DAY).expect("advances");
    let elders = elders(&sim);
    let amend_policy = policy_of(&sim, PolicyKind::AmendBody);
    let mut amend = law(&sim, 1, amend_policy, elders[0].0);
    let founding = sim.people().polities[0].body;
    let body = Body {
        members: Membership::Elders,
        ..founding
    };
    amend.issue = IssueKind::Overruled;
    amend.body = Some(body);
    // Every household stands to gain by it: they back it at the gathering tomorrow, and every
    // adult has heard it is called.
    let mut stakes: Vec<(PermanentId, f32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.id, 5.0))
        .collect();
    stakes.sort_by_key(|s| s.0);
    let (id, meets, now) = (amend.id, amend.meets_day, sim.now());
    let params = sim.rules().people.clone();
    let pop = sim.people_mut_for_tests();
    let p = &mut pop.polities[0];
    // A plan the village put forward meanwhile (M8c slice CT) is set aside: this stages a law
    // of its own before an empty gathering.
    p.laws.retain(|l| l.kind != PolicyKind::Plan);
    let kept: Vec<PermanentId> = p.laws.iter().map(|l| l.id).collect();
    p.plans.retain(|(law, _)| kept.contains(law));
    if p.gathering
        .as_ref()
        .is_some_and(|g| g.law.is_some_and(|l| !kept.contains(&l)))
    {
        p.gathering = None;
    }
    assert!(
        p.laws.is_empty() && p.gathering.is_none(),
        "nothing before it yet: {:?}",
        p.laws.iter().map(|l| (l.kind, l.issue)).collect::<Vec<_>>()
    );
    p.laws.push(amend);
    p.gathering = Some(Gathering {
        law: Some(id),
        day: meets,
        stakes,
        present: Vec::new(),
        cases: Vec::new(),
    });
    pop.hear_of_gatherings_called(now, &params);
    sim.advance_minutes(2 * DAY).expect("advances");
    let pop = sim.people();
    let polity = &pop.polities[0];
    let passed = polity.laws.iter().find(|l| l.id == id).expect("kept");
    assert_eq!(passed.outcome, Some(Outcome::Passed), "{passed:?}");
    assert_eq!(passed.status, LawStatus::InForce);
    // The custom changed by its own procedure, and both versions are kept.
    assert_eq!(polity.body, body);
    assert_eq!(polity.versions.len(), 2);
    assert_eq!(polity.versions[0].body, founding);
    assert_eq!(polity.versions[0].law, None);
    assert_eq!(polity.versions[1].law, Some(id));
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::CustomAmended && e.name.contains("the elders"))
    );
    // Now only the elders belong: one to a household.
    let now = sim.now();
    let members = pop.body_members(&sim.land().fields, 0, now, &sim.rules().people);
    let elders_now = self::elders(&sim);
    assert_eq!(members.len(), elders_now.len());
    assert!(
        members.iter().all(|m| elders_now.contains(m)),
        "{members:?}"
    );
    // The Government panel says so, and the label reads the share the body admits.
    let payload = civ_sim::frames::government::government_response(&sim);
    let info = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_government()
        .expect("the government");
    let line = info.polities().expect("polities").get(0);
    assert_eq!(line.body_members() as usize, members.len());
    assert!(
        line.members() as usize > members.len(),
        "fewer decide than live there"
    );
    let history: Vec<&str> = line.custom_history().expect("versions").iter().collect();
    assert_eq!(history.len(), 2);
    assert!(history[1].contains("by the amendment"), "{history:?}");
    assert!(line.custom().is_some_and(|c| c.starts_with("The elders")));
    saves_and_goes_on_alike(&mut sim, content(), 2 * DAY);
}

#[test]
fn attending_a_case_hearing_reaches_an_ordinary_resident_for_the_next_review() {
    for (age, forum, attended, expected) in [
        (0, false, true, true),
        (5, false, true, true),
        (6, false, true, false), // The next review's exclusive lower day boundary.
        (0, true, true, false),  // A separate forum is not the gathering.
        (0, false, false, false),
    ] {
        assert_eq!(
            hearing_review(age, forum, attended),
            expected,
            "age={age}, forum={forum}, attended={attended}"
        );
    }
}

fn hearing_review(age: i64, forum: bool, attended: bool) -> bool {
    use civ_agents::crime::{Case, CaseStage, CaseStance};

    let sure = sure();
    let mut sim = world_with(&sure, 3);
    sim.advance_minutes(40 * DAY).expect("advances");
    let elders = elders(&sim);
    let backers: Vec<_> = elders.iter().copied().take(3).collect();
    assert_eq!(backers.len(), 3);
    let now = sim.now();
    let heard = civ_core::SimTime::from_minutes(now.minutes() - age * DAY);
    let enacted = civ_core::SimTime::from_minutes(heard.minutes() - DAY);
    let mut earlier = law(
        &sim,
        0,
        policy_of(&sim, PolicyKind::AgainstTaking),
        elders[3].0,
    );
    earlier.status = LawStatus::InForce;
    earlier.proposed = enacted;
    earlier.meets_day = enacted.day_index();
    earlier.decided = Some(enacted);
    earlier.outcome = Some(Outcome::Passed);
    // The hearing is the new event. Nobody just learnt the older law or attended its vote.
    earlier.known.clear();
    let law_id = earlier.id;
    let food = sim.rules().catalog.crops[sim.rules().people.farm.crop].good;
    let pop = sim.people_mut_for_tests();
    for (_, home) in pop.households.iter_mut() {
        home.stores[food] = 100_000.0;
    }
    for row in &mut pop.standing.rows {
        row.notable = false;
    }
    pop.ideologies.held.clear();
    assert!(
        pop.order.cases.is_empty(),
        "no earlier hearing in this fixture"
    );
    let p = &mut pop.polities[0];
    p.laws.clear();
    p.plans.clear();
    p.gathering = None;
    p.laws.push(earlier);
    p.reviewed = now.day_index() - 30;
    // The same thin gathering as the law-vote test above, now hearing a case. Its supporters
    // lost because too few came; deciding whether to amend the custom is still their choice.
    pop.order.cases.push(Case {
        id: 1,
        incident: 0,
        settlement: p.settlement,
        law: law_id,
        accuser: backers[0].1,
        by: backers[0].0,
        accused: elders[3].0,
        accused_household: elders[3].1,
        kcal: 8_000.0,
        leads: vec![backers[0].0],
        opened: heard.day_index(),
        stage: CaseStage::Unheard,
        heard: Some(heard),
        eligible: 40,
        stances: backers
            .iter()
            .filter(|_| attended)
            .map(|&(person, household)| CaseStance {
                person,
                household,
                stance: Stance::Support,
                stake: 5.0,
                belief: 0.0,
                regard: 0.0,
                precedent: 0.0,
            })
            .collect(),
        exiled: false,
        forum: forum.then_some(law_id),
        challenge: None,
        tags: 0,
        departed: None,
        loan: None,
        building: None,
    });
    sim.advance_minutes(DAY).expect("next review");
    let amendment = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.kind == PolicyKind::AmendBody);
    if let Some(amendment) = amendment {
        assert!(backers.iter().any(|b| b.0 == amendment.sponsor));
        assert_eq!(amendment.issue, IssueKind::Overruled);
    }
    amendment.is_some()
}

#[test]
fn changing_the_seat_definition_ends_the_previous_council_before_another_vote() {
    use civ_agents::polity::{CustomVersion, PassRule};
    use civ_agents::seats::{Seat, SeatMethod, Seats};
    let mut sim = world_with(content(), 4);
    sim.advance_minutes(2 * DAY).expect("settles");
    let now = sim.now();
    let adults = sim
        .people()
        .body_members(&sim.land().fields, 0, now, &sim.rules().people);
    assert!(adults.len() >= 9);
    let seats = Seats {
        n: 9,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 360,
        by_settlement: false,
    };
    let old = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let new = Body {
        seats: Some(Seats { n: 5, ..seats }),
        ..old
    };
    let mut amend = law(&sim, 1, policy_of(&sim, PolicyKind::AmendBody), adults[0].0);
    amend.body = Some(new);
    let id = amend.id;
    let mut stakes: Vec<_> = adults.iter().map(|p| (p.1, 5.0)).collect();
    stakes.sort_by_key(|s| s.0);
    stakes.dedup_by_key(|s| s.0);
    {
        let polity = &mut sim.people_mut_for_tests().polities[0];
        polity.body = old;
        polity.versions.push(CustomVersion {
            body: old,
            since: now,
            law: None,
            seized_by: Some(adults[0].0),
        });
        polity.seated = adults
            .iter()
            .take(9)
            .enumerate()
            .map(|(i, p)| Seat {
                seat: i as u8,
                holder: p.0,
                since: now.day_index(),
                until: now.day_index() + 360,
                election: 1,
            })
            .collect();
        polity.laws.push(amend);
        polity.gathering = Some(Gathering {
            law: Some(id),
            day: now.day_index(),
            stakes,
            present: adults.iter().take(9).map(|p| p.0).collect(),
            cases: Vec::new(),
        });
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.decide_gathering_for_tests(ctx, 0));
    let polity = &sim.people().polities[0];
    let amendment = polity.laws.iter().find(|l| l.id == id).expect("history");
    assert_eq!(amendment.outcome, Some(Outcome::Passed));
    assert_eq!(
        amendment.eligible, 9,
        "the old council decides its replacement"
    );
    assert_eq!(amendment.counts().0, 9, "its votes stay in history");
    assert_eq!(polity.body, new);
    assert!(
        polity.seated.is_empty(),
        "old holders cannot fill the replacement's seats"
    );
    assert!(
        sim.people()
            .body_members(&sim.land().fields, 0, now, &sim.rules().people)
            .is_empty()
    );
    saves_and_goes_on_alike(&mut sim, content(), 1);
    sim.advance_minutes(DAY).expect("calls election");
    let election = sim.people().polities[0]
        .elections
        .last()
        .expect("new election");
    assert_eq!(election.seats.n, 5);
    assert!(election.stage.open());
}
