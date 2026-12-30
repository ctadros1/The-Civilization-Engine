//! Periodic participation under the notables' tier (the owner's decisions of 2026-12-10, item 7):
//! beside the notables and those an issue reaches, each member of a polity's body weighs moves at
//! one weekly review in every `participation_every`, at a phase keyed on the world's seed and the
//! person. So an ordinary adult with a grievance nothing else brought to the review weighs it
//! within the cadence and can propose; nobody has more than their turn; and the turns are a
//! function of the seed, the person and the day, the same in a world saved and loaded.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use civ_agents::crime::{Case, CaseStage, Incident, Outcome as Ended};
use civ_agents::deliberation::{
    DeliberationMode, DeliberationRequest, ModelAnswer, ModelProvider, ProviderFingerprint,
};
use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome as Decided};
use civ_agents::population::periodic_turn;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};

const DAY: i64 = 24 * 60;
/// The cadence the candidate proposes: one review in four, a turn within 28 days (PROJECT_PLAN
/// §9, "Periodic participation").
const EVERY: u32 = 4;

type Household = (PermanentId, Vec<PermanentId>);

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

/// The forum scenes' village of seed 3 (`forum.rs`), two days on, where nobody accused offers to
/// settle a case.
fn world() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Participation".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    sim.advance_minutes(2 * DAY).expect("advances");
    no_settling(&mut sim);
    sim
}

/// The cases under test, not the tuning: no accused offers to settle.
fn no_settling(sim: &mut Sim) {
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime
        .comply_base = -100.0;
}

/// The settlement's households with grown members, each with its grown members, in id order.
fn households(sim: &Sim) -> Vec<Household> {
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people();
    let settlement = pop.polities[0].settlement;
    let mut out: Vec<Household> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(settlement))
        .map(|(_, h)| {
            let mut adults: Vec<PermanentId> = h
                .members
                .iter()
                .copied()
                .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
                .collect();
            adults.sort_unstable();
            (h.id, adults)
        })
        .filter(|(_, a)| !a.is_empty())
        .collect();
    out.sort_unstable();
    out
}

/// A grievance only a forum answers: a taking that household `accuser`'s first adult brought
/// against household `accused`'s, under a law against taking, heard by the gathering and not
/// found, so it waits for a forum (as `forum.rs` sets one up), under a law all have long known.
/// No food was lost: the accuser's household is not among those a taking brings to the review.
fn case_waiting(sim: &mut Sim, accuser: &Household, accused: &Household) {
    let policies = &sim.rules().catalog.policies;
    let policy = policies
        .iter()
        .position(|d| d.id == "core:policy/against_taking")
        .expect("in core");
    let (kind, sanction) = (
        policies[policy].kind,
        policies[policy]
            .bundles
            .first()
            .copied()
            .unwrap_or_default(),
    );
    let grain = sim
        .rules()
        .catalog
        .good_index("core:good/grain")
        .expect("in core");
    let against = sim.allocate_id_for_tests();
    let everyone: Vec<PermanentId> = households(sim).into_iter().flat_map(|h| h.1).collect();
    let now = sim.now();
    let day = now.day_index();
    let pop = sim.people_mut_for_tests();
    let mut law = Law {
        id: against,
        policy: policy as u16,
        kind,
        levy_share: 0.0,
        holder: None,
        relief_days: 0.0,
        sanction,
        hours: (0, 0),
        status: LawStatus::InForce,
        sponsor: everyone[0],
        proposed: now,
        issue: IssueKind::CasesWaiting,
        meets_day: day,
        decided: Some(now),
        outcome: Some(Decided::Passed),
        eligible: everyone.len() as u32,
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
    // Known since well before the review looks back: learning it brings nobody to the review.
    for &a in &everyone {
        law.learn(a, day - 60);
    }
    pop.polities[0].laws.push(law);
    let settlement = pop.polities[0].settlement;
    let incident = pop.order.incidents.len() as u32 + 1;
    pop.order.incidents.push(Incident {
        id: incident,
        at: now,
        actor: accused.1[0],
        actor_household: accused.0,
        target: accuser.0,
        place: (0.0, 0.0),
        outcome: Ended::Taken,
        goods: vec![(grain as u16, 3.0)],
        kcal: 8_000.0,
        seen_by: vec![accuser.1[0]],
        noticed: true,
        food_days: f32::NAN,
        richer: f32::NAN,
        across: None,
    });
    let id = pop.order.cases.last().map_or(1, |c| c.id + 1);
    pop.order.cases.push(Case {
        id,
        incident,
        settlement,
        law: against,
        accuser: accuser.0,
        by: accuser.1[0],
        accused: accused.1[0],
        accused_household: accused.0,
        kcal: 8_000.0,
        leads: vec![accuser.1[0]],
        opened: day,
        stage: CaseStage::NotFound,
        heard: Some(now),
        eligible: 0,
        stances: Vec::new(),
        exiled: false,
        forum: None,
        challenge: None,
        tags: 0,
        departed: None,
        loan: None,
        building: None,
    });
}

/// A model that keeps every request it is shown (who weighed, on which day, among which moves)
/// and proposes nothing, except that `chooser` names a hearer whenever they are offered one.
struct Recorder {
    heard: Arc<Mutex<Vec<DeliberationRequest>>>,
    chooser: Option<PermanentId>,
}

impl ModelProvider for Recorder {
    fn fingerprint(&self) -> ProviderFingerprint {
        ProviderFingerprint {
            kind: "stub".into(),
            model: "recorder".into(),
        }
    }
    fn answer(&mut self, request: &DeliberationRequest) -> ModelAnswer {
        if let Ok(mut heard) = self.heard.lock() {
            heard.push(request.clone());
        }
        let hearer = request
            .moves
            .iter()
            .position(|m| m.policy == "core:policy/name_a_hearer");
        match (self.chooser == Some(request.notable), hearer) {
            (true, Some(i)) => ModelAnswer::Move(i),
            _ => ModelAnswer::None,
        }
    }
}

/// Sets `sim`'s deliberation to a fresh [`Recorder`], returning what it hears.
fn record(sim: &mut Sim, chooser: Option<PermanentId>) -> Arc<Mutex<Vec<DeliberationRequest>>> {
    let heard = Arc::new(Mutex::new(Vec::new()));
    sim.set_deliberation(DeliberationMode::Model(Box::new(Recorder {
        heard: Arc::clone(&heard),
        chooser,
    })));
    heard
}

/// One review: its day, and who weighed moves at it.
type Review = (i64, BTreeSet<PermanentId>);

/// Lives `sim` day by day until its polity has held `reviews` more reviews: each review's day
/// and who weighed at it, from what `heard` was shown.
fn live_reviews(
    sim: &mut Sim,
    heard: &Arc<Mutex<Vec<DeliberationRequest>>>,
    reviews: usize,
) -> Vec<Review> {
    let mut out = Vec::new();
    let mut last = sim.people().polities[0].reviewed;
    for _ in 0..(reviews as i64 * 7 + 7) {
        sim.advance_minutes(DAY).expect("advances");
        let reviewed = sim.people().polities[0].reviewed;
        if reviewed != last {
            last = reviewed;
            let who = heard
                .lock()
                .map(|h| {
                    h.iter()
                        .filter(|r| r.day == reviewed)
                        .map(|r| r.notable)
                        .collect()
                })
                .unwrap_or_default();
            out.push((reviewed, who));
            if out.len() == reviews {
                break;
            }
        }
    }
    assert_eq!(out.len(), reviews, "the polity reviews weekly: {out:?}");
    out
}

/// The laws `sponsor` proposed, as (day, template's id), leaving out the law against taking the
/// scene made in their name.
fn proposed_by(sim: &Sim, sponsor: PermanentId) -> Vec<(i64, String)> {
    let policies = &sim.rules().catalog.policies;
    sim.people().polities[0]
        .laws
        .iter()
        .filter(|l| l.sponsor == sponsor)
        .map(|l| {
            (
                l.proposed.day_index(),
                policies[usize::from(l.policy)].id.clone(),
            )
        })
        .filter(|(_, id)| id != "core:policy/against_taking")
        .collect()
}

/// An ordinary adult whose case waits for a forum nobody has named is brought to the review by
/// nothing under the tier: not a notable, their household neither short of food nor robbed. With
/// periodic participation they weigh the forum at the one review of the next four that is their
/// turn, and a hearer they choose is put to the gathering; without it they never weigh it.
#[test]
fn an_ordinary_adult_whose_case_waits_weighs_it_at_their_turn_and_can_propose() {
    let hh_of = |sim: &Sim| households(sim);
    let mut without = world();
    let hh = hh_of(&without);
    assert!(hh.len() >= 2, "two households: {hh:?}");
    let a = hh[0].1[0];
    case_waiting(&mut without, &hh[0], &hh[1]);
    assert!(without.notable_tier(), "the tier is on");
    assert_eq!(
        without.participation_every(),
        civ_agents::DEFAULT_PARTICIPATION_EVERY,
        "periodic turns on by default (the owner's decision of 2026-12-17)"
    );
    // The arm without turns is the tier alone, its turns switched off.
    without.set_participation_every(0);
    assert_eq!(
        without.participation_every(),
        0,
        "no periodic turn once set to 0"
    );
    let heard = record(&mut without, Some(a));
    let plain = live_reviews(&mut without, &heard, EVERY as usize);
    // Something is weighed at these reviews: the case waits, and the review looks at it.
    let weighed = heard.lock().map(|h| h.len()).unwrap_or_default();
    // The premise: under the tier alone, nothing brings them to these reviews.
    assert!(
        plain.iter().all(|(_, who)| !who.contains(&a)),
        "{a:?} is an ordinary adult, weighing at none of {plain:?} ({weighed} requests in all)"
    );
    assert!(
        proposed_by(&without, a).is_empty(),
        "without a turn they propose nothing"
    );

    let mut with = world();
    assert_eq!(hh_of(&with), hh, "the same village");
    case_waiting(&mut with, &hh[0], &hh[1]);
    with.set_participation_every(EVERY);
    let heard = record(&mut with, Some(a));
    let seed = with.meta().seed;
    let lived = live_reviews(&mut with, &heard, EVERY as usize);
    // Their turn falls at exactly one of the four reviews, the one the cadence names.
    let turns: Vec<i64> = lived
        .iter()
        .map(|r| r.0)
        .filter(|&d| periodic_turn(seed, a, d, 7, EVERY))
        .collect();
    assert_eq!(turns.len(), 1, "one turn in {EVERY} reviews: {lived:?}");
    let turn = turns[0];
    // They weigh at that review and at no review before it; the hearer is among the moves.
    let first = lived.iter().find(|(_, who)| who.contains(&a)).map(|r| r.0);
    assert_eq!(first, Some(turn), "they weigh at their turn: {lived:?}");
    let shown = heard
        .lock()
        .map(|h| h.iter().find(|r| r.notable == a).cloned())
        .ok()
        .flatten()
        .expect("their request");
    assert!(
        shown
            .moves
            .iter()
            .any(|m| m.policy == "core:policy/name_a_hearer"),
        "a hearer is among what they weigh: {:?}",
        shown.moves.iter().map(|m| &m.policy).collect::<Vec<_>>()
    );
    // And what they choose is proposed, that day, in their name.
    let theirs = proposed_by(&with, a);
    assert_eq!(theirs.len(), 1, "one proposal of theirs: {theirs:?}");
    assert_eq!(theirs[0].0, turn);
    assert_eq!(theirs[0].1, "core:policy/name_a_hearer");
}

/// Nobody has more than their turn: with nothing proposed, a world with periodic participation
/// weighs at each review exactly as the tier alone does, and beside them each adult whose turn
/// it is (one review in four), nobody else. Over eight reviews, every adult takes a turn in each
/// four, and their turns fall four reviews apart. The turns are the seed's, the person's and the
/// day's: a world saved and loaded halfway, its setting given again, weighs as the unbroken one.
#[test]
fn each_adult_has_one_periodic_turn_in_four_reviews_and_none_more_saved_or_not() {
    let reviews = 2 * EVERY as usize;
    let mut tier = world();
    let hh = households(&tier);
    case_waiting(&mut tier, &hh[0], &hh[1]);
    let heard = record(&mut tier, None);
    let alone = live_reviews(&mut tier, &heard, reviews);

    let mut with = world();
    case_waiting(&mut with, &hh[0], &hh[1]);
    with.set_participation_every(EVERY);
    let heard = record(&mut with, None);
    let seed = with.meta().seed;
    let lived = live_reviews(&mut with, &heard, reviews);

    let adults: Vec<PermanentId> = hh.iter().flat_map(|h| h.1.iter().copied()).collect();
    assert!(adults.len() >= 4, "adults enough to spread: {adults:?}");
    let mut extra: Vec<Vec<i64>> = vec![Vec::new(); adults.len()];
    for ((day, by_tier), (day_with, by_with)) in alone.iter().zip(&lived) {
        assert_eq!(day, day_with, "the same reviews");
        let turn: BTreeSet<PermanentId> = adults
            .iter()
            .copied()
            .filter(|&p| periodic_turn(seed, p, *day, 7, EVERY))
            .collect();
        let expected: BTreeSet<PermanentId> = by_tier.union(&turn).copied().collect();
        assert_eq!(
            by_with, &expected,
            "day {day}: the tier's {by_tier:?} and those whose turn it is {turn:?}, nobody else"
        );
        for (i, p) in adults.iter().enumerate() {
            if by_with.contains(p) && !by_tier.contains(p) {
                extra[i].push(*day);
            }
        }
    }
    // Every adult's turns: one in each four reviews, four reviews (28 days) apart.
    for (i, p) in adults.iter().enumerate() {
        let turns: Vec<i64> = lived
            .iter()
            .map(|r| r.0)
            .filter(|&d| periodic_turn(seed, *p, d, 7, EVERY))
            .collect();
        assert_eq!(turns.len(), 2, "{p:?}: two turns in eight reviews");
        assert_eq!(turns[1] - turns[0], 28, "{p:?}: four reviews apart");
        assert!(
            extra[i].iter().all(|d| turns.contains(d)),
            "{p:?} weighed beyond the tier only at their turns: {:?} against {turns:?}",
            extra[i]
        );
    }
    // The phases spread the turns over the reviews: no review has every adult's.
    assert!(
        lived[..EVERY as usize].iter().all(|r| adults
            .iter()
            .any(|&p| !periodic_turn(seed, p, r.0, 7, EVERY))),
        "turns are spread"
    );

    // Saved and loaded halfway: nothing of the turns is kept, and the same turns follow.
    let mut broken = world();
    case_waiting(&mut broken, &hh[0], &hh[1]);
    broken.set_participation_every(EVERY);
    let heard = record(&mut broken, None);
    let first = live_reviews(&mut broken, &heard, EVERY as usize);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut broken,
        &saves,
        commons_persist::SaveKind::Manual,
        "turns",
    )
    .expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(
        loaded.participation_every(),
        civ_agents::DEFAULT_PARTICIPATION_EVERY,
        "a setting, never saved: a loaded world has the default"
    );
    // Never saved: a world whose turns were switched off loads with the default again.
    {
        let mut off = world();
        off.set_participation_every(0);
        let saved_off = persist::save(
            &mut off,
            &saves,
            commons_persist::SaveKind::Manual,
            "turns off",
        )
        .expect("saves");
        let reloaded = persist::load(&saved_off.path, content()).expect("loads");
        assert_eq!(
            reloaded.participation_every(),
            civ_agents::DEFAULT_PARTICIPATION_EVERY,
            "the setting 0 is not saved"
        );
    }
    no_settling(&mut loaded);
    loaded.set_participation_every(EVERY);
    let heard = record(&mut loaded, None);
    let second = live_reviews(&mut loaded, &heard, EVERY as usize);
    let rejoined: Vec<Review> = first.into_iter().chain(second).collect();
    assert_eq!(rejoined, lived, "saved and loaded, the same turns");
}
