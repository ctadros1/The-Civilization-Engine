//! Councils and their elections (M7a slice BO, ADR-0024 §1, §3): a custom taken to a council of
//! seats calls its election at the next midnight; word of it goes round; those of the electorate
//! who hear of it choose whether to stand; a contested field is polled at the hearth and counted
//! by the block vote; those chosen sit, and only they are the body; the term's end calls the next
//! election; the label reads the selection chain; and all of it saves and loads exactly.
//!
//! M7a slice BP (ADR-0024 §3-5): each who stands says where they stand on the questions that
//! matter most to them, and word of it goes round as a claim; a faction backs those of its members
//! who stood, as a slate; and both save and load.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::ChronicleKind;
use civ_agents::crime::{Case, CaseStage, CaseStance};
use civ_agents::polity::{
    Body, CustomVersion, IssueKind, Law, LawStatus, Membership, Outcome, PassRule, PolicyKind,
    Stance, StanceRecord,
};
use civ_agents::seats::{ElectionStage, ElectionWhy, SeatMethod, Seats};
use civ_content::ContentRegistry;
use civ_core::{PermanentId, SimTime};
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

fn world_with(content: &ContentRegistry, seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Council".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates")
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, content: &ContentRegistry, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "council").expect("saves");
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
fn a_council_is_elected_sits_as_the_body_and_is_elected_again_as_its_term_ends() {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    // Standing costs nothing here, so about half of those who hear of it stand: the field is
    // contested and polled (a test's setting; the content's own cost is a design prior).
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.elections.sit_cost = 0.0;
        rules.people.elections.w_standing = 0.0;
    }
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 40,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let adult = sim.rules().people.family.independent_age;
    let settlement = sim.people().polities[0].settlement;
    let mut adults: Vec<civ_core::PermanentId> = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) >= adult)
        .filter(|p| {
            sim.people()
                .household(p.household)
                .is_some_and(|x| x.settlement == Some(settlement))
        })
        .map(|p| p.id)
        .collect();
    adults.sort_unstable();
    assert!(
        adults.len() > 10,
        "a village to elect from ({})",
        adults.len()
    );
    // Each adult holds a position on two questions, spread from against to for (set down as if
    // talked over: opinion is weighed elsewhere), so that those who stand have somewhere to say
    // they stand (M7a slice BP).
    let questions: Vec<u16> = sim
        .rules()
        .catalog
        .policies
        .iter()
        .enumerate()
        .filter(|(_, p)| p.question.is_some())
        .map(|(i, _)| u16::try_from(i).expect("few policies"))
        .take(2)
        .collect();
    assert_eq!(questions.len(), 2, "content asks questions");
    {
        let pop = sim.people_mut_for_tests();
        for (k, &a) in adults.iter().enumerate() {
            for (j, &q) in questions.iter().enumerate() {
                pop.opinion.insert(civ_agents::opinion::Position {
                    holder: a,
                    policy: q,
                    x: ((k + j) % 5) as f32 / 4.0,
                    anchor: 0.5,
                    salience: 0.5,
                    since: now.day_index(),
                    heard: 0,
                });
            }
        }
    }
    // A faction of every other adult, so that some of its members stand (set down as if founded:
    // founding is a choice weighed elsewhere).
    let faction = sim.allocate_id_for_tests();
    let faction_members: Vec<civ_core::PermanentId> = adults.iter().step_by(2).copied().collect();
    {
        let pop = sim.people_mut_for_tests();
        let against = civ_agents::word::Blamed::Body(pop.polities[0].id);
        pop.factions.list.push(civ_agents::faction::Faction::found(
            faction,
            settlement,
            against,
            faction_members[0],
            now,
        ));
        for &m in &faction_members {
            pop.factions.join(civ_agents::faction::Member {
                person: m,
                faction,
                since: now.day_index(),
                why: civ_agents::faction::Why::default(),
            });
        }
    }
    // The custom is taken to a council, by one who will tell of the election first (set down as
    // if taken: the taking is a choice weighed elsewhere).
    {
        let polity = &mut sim.people_mut_for_tests().polities[0];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: None,
            seized_by: Some(adults[0]),
        });
    }
    sim.advance_minutes(DAY).expect("advances");
    let called = {
        let polity = &sim.people().polities[0];
        let e = polity.elections.last().expect("an election is called");
        assert_eq!(e.why, ElectionWhy::Amendment);
        assert_eq!(e.stage, ElectionStage::Standing);
        assert_eq!(e.seats, seats);
        assert!(polity.seated.is_empty(), "nobody sits before the count");
        e.called
    };
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|x| x.kind == ChronicleKind::ElectionCalled)
    );
    // While nobody sits, the council has no members.
    let fields = sim.land().fields.clone();
    let params = sim.rules().people.clone();
    assert!(
        sim.people()
            .body_members(&fields, 0, sim.now(), &params)
            .is_empty()
    );
    // Mid-election, a save goes on alike.
    sim.advance_minutes(3 * DAY).expect("advances");
    saves_and_goes_on_alike(&mut sim, content(), DAY);
    // Names close, the polling day comes, the count is made.
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    let mut word_checked = false;
    while sim.now().day_index() <= called + stand_days + 2 {
        sim.advance_minutes(DAY).expect("advances");
        // While the polling is yet to come, word of each who stood, and where they stand, goes
        // round from them (M7a slice BP); it is no longer news once the polling day is past.
        let e = sim.people().polities[0]
            .elections
            .last()
            .expect("the election");
        if e.stage == ElectionStage::Polling && !word_checked {
            word_checked = true;
            let word = &sim.people().word;
            let mut heard_of_someone = 0;
            for c in &e.candidates {
                let claim = word
                    .candidacy(settlement, e.poll_day, c.person)
                    .expect("word of each who stood");
                assert!(word.has_heard(c.person, claim), "they know they stand");
                heard_of_someone += adults
                    .iter()
                    .filter(|&&a| a != c.person && word.has_heard(a, claim))
                    .count();
            }
            assert!(heard_of_someone > 0, "word of who stands goes round");
        }
    }
    assert!(word_checked, "the polling was awaited");
    let polity = &sim.people().polities[0];
    let e = polity.elections.last().expect("the election");
    assert_eq!(e.stage, ElectionStage::Installed, "{:?}", e.stage);
    let standing = e.standing();
    assert!(
        standing.len() > usize::from(seats.n),
        "with standing free, the field is contested ({} stood)",
        standing.len()
    );
    assert!(!e.ballots.is_empty(), "some came to poll");
    for (voter, named) in &e.ballots {
        assert!(
            adults.binary_search(voter).is_ok(),
            "only the electorate polls"
        );
        assert!(named.len() <= usize::from(seats.n));
        assert!(named.iter().all(|c| standing.binary_search(c).is_ok()));
    }
    let counted: u32 = e.totals.iter().map(|t| t.1).sum();
    let named: usize = e.ballots.iter().map(|b| b.1.len()).sum();
    assert_eq!(
        counted as usize, named,
        "the block vote counts every name once"
    );
    assert_eq!(e.winners.len(), usize::from(seats.n));
    // The winners are those named most.
    let votes_of = |c: civ_core::PermanentId| e.totals.iter().find(|t| t.0 == c).map_or(0, |t| t.1);
    let last_in = e.winners.iter().map(|&w| votes_of(w)).min().unwrap_or(0);
    assert!(
        e.totals
            .iter()
            .filter(|t| !e.winners.contains(&t.0))
            .all(|t| t.1 <= last_in)
    );
    let mut sitting: Vec<_> = polity.seated.iter().map(|s| s.holder).collect();
    sitting.sort_unstable();
    let mut winners = e.winners.clone();
    winners.sort_unstable();
    assert_eq!(sitting, winners);
    let until = e.until;
    assert!(polity.seated.iter().all(|s| s.until == until));
    // Each who stood told where they stand on up to three questions they hold a position on.
    let told = usize::from(sim.rules().people.elections.positions_told);
    for c in &e.candidates {
        assert!(c.positions.len() <= told);
        let mut qs: Vec<u16> = c.positions.iter().map(|x| x.0).collect();
        qs.dedup();
        assert_eq!(qs.len(), c.positions.len(), "one position a question");
        assert!(c.positions.iter().all(|x| (0.0..=1.0).contains(&x.1)));
    }
    assert!(
        e.candidates.iter().any(|c| !c.positions.is_empty()),
        "some who stood hold positions to tell"
    );
    // The faction backs those of its members who stood, as many as there are seats.
    for (f, slate) in &e.endorsements {
        assert_eq!(*f, faction, "the only faction here");
        assert!(slate.len() <= usize::from(seats.n));
        assert!(slate.iter().all(|p| standing.binary_search(p).is_ok()));
    }
    assert!(
        !e.endorsements.is_empty(),
        "with half the electorate in it, the faction has members who stood"
    );
    // The council's words name the slate.
    let words = civ_agents::seats::council_words(
        polity.body.seats,
        &polity.seated,
        &polity.elections,
        &|id| sim.people().name_of(id),
        &|_| "its faction".to_owned(),
        &|_| "here".to_owned(),
        &|d| d.to_string(),
    );
    assert!(
        words.iter().any(|w| w.starts_with("its faction backs ")),
        "{words:?}"
    );
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|x| x.kind == ChronicleKind::ElectionHeld)
    );
    // The council is the body now: those who sit, and nobody else.
    let members: Vec<_> = sim
        .people()
        .body_members(&fields, 0, sim.now(), &params)
        .into_iter()
        .map(|m| m.0)
        .collect();
    assert_eq!(members, sitting);
    // The label reads the chain from electorate to council.
    let label = civ_sim::labels::label_of(&sim, &sim.people().polities[0]);
    assert_eq!(label.name, "Republic", "{label:?}");
    // A change of franchise alone is forecast by counting the open ballots again with only the
    // new electorate's (M7a slice BQ, research 09-08 §1.8).
    let elders = Seats {
        electorate: Membership::Elders,
        ..seats
    };
    let (forecast, electorate) = sim
        .with_ctx_for_tests(|pop, ctx| pop.forecast_sitters_for_tests(ctx, 0, &elders, adults[0]));
    let e = sim.people().polities[0]
        .elections
        .last()
        .expect("the election");
    let theirs: Vec<Vec<civ_core::PermanentId>> = e
        .ballots
        .iter()
        .filter(|b| electorate.binary_search(&b.0).is_ok())
        .map(|b| b.1.clone())
        .collect();
    if !theirs.is_empty() {
        let mut named: Vec<_> = theirs.iter().flatten().copied().collect();
        named.sort_unstable();
        named.dedup();
        assert!(forecast.len() <= usize::from(seats.n));
        assert!(
            forecast.iter().all(|f| named.binary_search(f).is_ok()),
            "only those the elders named"
        );
    }
    saves_and_goes_on_alike(&mut sim, content(), DAY);
    // As the term ends, the next election is called, and is done by the time the seats end.
    while sim.now().day_index() < until + 2 {
        sim.advance_minutes(DAY).expect("advances");
    }
    let polity = &sim.people().polities[0];
    let next = polity.elections.last().expect("another election");
    assert_eq!(next.why, ElectionWhy::TermEnding);
    assert!(next.id > 1);
    // With its seats filled, word of it goes first to those who sit, and they carry it: its
    // electorate is told at first hand only while nobody sits (plan §8 36, fourteenth).
    let called = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|c| c.kind == ChronicleKind::ElectionCalled && c.at.day_index() == next.called)
        .expect("the election's calling is told");
    assert!(
        called
            .people
            .iter()
            .all(|p| sitting.binary_search(p).is_ok()),
        "told at first hand: {:?}, sitting {sitting:?}",
        called.people
    );
    assert!(
        !next.stage.open(),
        "called before the term ended, it is done by then ({:?})",
        next.stage
    );
}

/// Who is told at first hand of a council's elections (ADR-0024 §1; plan §8 36, fourteenth):
/// the election its amendment calls, while nobody sits, is told to its electorate and to the one
/// who took the custom to the council; the next, as the term ends, only to those who sit, who
/// carry it. Before, `call_election` told the custom's seizer at first hand of every election the
/// council held, so one who took it and was not elected still heard of each before anyone sitting
/// had carried it. The scene above passes in world 3 only because there the seizer is elected;
/// here, in world 2, the seizer is not (found by the map-edge port, `claude/edge-river-2`, where
/// that scene failed on worlds 2, 3, 4, 5, 7 and 8).
#[test]
fn a_council_tells_its_term_end_election_only_to_those_who_sit_not_its_seizer() {
    let mut sim = world_with(content(), 2);
    sim.advance_minutes(DAY).expect("advances");
    // Standing costs nothing here, so the field is contested and polled (a test's setting).
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.elections.sit_cost = 0.0;
        rules.people.elections.w_standing = 0.0;
    }
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 40,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let adults = adults_of(&sim);
    assert!(
        adults.len() > 10,
        "a village to elect from ({})",
        adults.len()
    );
    let seizer = adults[0].0;
    // The custom is taken to a council (set down as if taken: the taking is a choice weighed
    // elsewhere).
    {
        let polity = &mut sim.people_mut_for_tests().polities[0];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: None,
            seized_by: Some(seizer),
        });
    }
    sim.advance_minutes(DAY).expect("advances");
    let first = {
        let polity = &sim.people().polities[0];
        let e = polity.elections.last().expect("an election is called");
        assert_eq!(e.why, ElectionWhy::Amendment);
        e.called
    };
    // The election its amendment calls is told to the one who took the custom.
    let told = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|c| c.kind == ChronicleKind::ElectionCalled && c.at.day_index() == first)
        .expect("the election's calling is told");
    assert!(
        told.people.contains(&seizer),
        "the seizer is told of the election the custom's taking calls"
    );
    // The count is made and those chosen sit.
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    while sim.now().day_index() <= first + stand_days + 2 {
        sim.advance_minutes(DAY).expect("advances");
    }
    let (until, sitting) = {
        let polity = &sim.people().polities[0];
        let e = polity.elections.last().expect("the election");
        assert_eq!(e.stage, ElectionStage::Installed, "{:?}", e.stage);
        let mut sitting: Vec<_> = polity.seated.iter().map(|s| s.holder).collect();
        sitting.sort_unstable();
        (e.until, sitting)
    };
    assert!(!sitting.is_empty(), "some sit");
    // In this world the one who took the custom is not chosen to sit.
    assert!(
        sitting.binary_search(&seizer).is_err(),
        "the seizer sits here: {sitting:?}"
    );
    // As the term ends, the next election is called: word of it goes first to those who sit, and
    // they carry it; the one who took the custom long ago is not told it at first hand.
    while sim.now().day_index() < until + 2 {
        sim.advance_minutes(DAY).expect("advances");
    }
    let polity = &sim.people().polities[0];
    let next = polity.elections.last().expect("another election");
    assert_eq!(next.why, ElectionWhy::TermEnding);
    let called = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|c| c.kind == ChronicleKind::ElectionCalled && c.at.day_index() == next.called)
        .expect("the election's calling is told");
    assert!(
        called
            .people
            .iter()
            .all(|p| sitting.binary_search(p).is_ok()),
        "told at first hand: {:?}, sitting {sitting:?}, seizer {seizer:?}",
        called.people
    );
}

/// M7a slice BQ (ADR-0024 §1): a polity of two settlements whose council's seats are shared
/// among them: each settlement's share follows the size of its electorate; each who stands
/// stands where they live; each voter names only those of their own district, as many as its
/// seats; each district is counted apart; and it saves and loads alike.
#[test]
fn seats_shared_among_settlements_are_elected_district_by_district() {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Districts".to_owned(),
            seed: 4,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [9; 16],
    )
    .expect("generates");
    sim.advance_minutes(DAY).expect("advances");
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.elections.sit_cost = 0.0;
        rules.people.elections.w_standing = 0.0;
    }
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == a)
        .expect("its polity");
    let qi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == b)
        .expect("its polity");
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.take_in_for_tests(ctx, pi, qi, civ_agents::polity::HeldHow::Annexed)
    });
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 40,
        by_settlement: true,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let first = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p.id)
        .min()
        .expect("people");
    {
        let polity = &mut sim.people_mut_for_tests().polities[pi];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: None,
            seized_by: Some(first),
        });
    }
    sim.advance_minutes(DAY).expect("advances");
    let (districts, called) = {
        let e = sim.people().polities[pi]
            .elections
            .last()
            .expect("an election is called");
        (e.districts.clone(), e.called)
    };
    // Each settlement a district, the seats shared out among them, the seat's first.
    assert_eq!(
        districts.iter().map(|d| d.0).collect::<Vec<_>>(),
        vec![a, b]
    );
    assert_eq!(districts.iter().map(|d| u32::from(d.1)).sum::<u32>(), 5);
    assert!(districts.iter().all(|d| d.1 > 0), "{districts:?}");
    sim.advance_minutes(3 * DAY).expect("advances");
    saves_and_goes_on_alike(&mut sim, content(), DAY);
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    while sim.now().day_index() <= called + stand_days + 2 {
        sim.advance_minutes(DAY).expect("advances");
    }
    let pop = sim.people();
    let e = pop.polities[pi].elections.last().expect("the election");
    assert_eq!(e.stage, ElectionStage::Installed, "{:?}", e.stage);
    let lives = |p: civ_core::PermanentId| {
        pop.person(p)
            .and_then(|x| pop.household(x.household))
            .and_then(|h| h.settlement)
    };
    // Each stood where they lived when they stood (none have moved in a few days).
    for c in &e.candidates {
        assert!(c.district == Some(a) || c.district == Some(b));
        assert_eq!(c.district, lives(c.person));
    }
    // Each voter named only those of their own district, at most its seats.
    for (voter, named) in &e.ballots {
        let d = lives(*voter);
        let k = e.seats_in(d);
        assert!(named.len() <= usize::from(k));
        assert!(named.iter().all(|c| {
            e.candidates
                .iter()
                .any(|x| x.person == *c && x.district == d)
        }));
    }
    // Each district seats no more than its share, and only those who stood there.
    for &(d, k) in &e.districts {
        let won = e
            .winners
            .iter()
            .filter(|w| {
                e.candidates
                    .iter()
                    .any(|c| c.person == **w && c.district == Some(d))
            })
            .count();
        assert!(won <= usize::from(k), "{won} won in a district of {k}");
    }
    assert!(!e.winners.is_empty());
    assert_eq!(pop.polities[pi].seated.len(), e.winners.len());
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

/// M7a slice BQ (ADR-0024 §5, research 09-08 §1.9): three factions with members standing for a
/// council of five, whose organizers know every member. The largest alone would take every seat
/// if each voted its own slate; the two smaller, together larger, meet before names close and
/// agree one common slate shared by following, which both back; the largest is left alone. The
/// chronicle tells the alliance, and it saves and loads alike.
#[test]
fn two_factions_that_lose_apart_agree_one_slate_before_names_close() {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.elections.sit_cost = 0.0;
        rules.people.elections.w_standing = 0.0;
    }
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 40,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let adult = sim.rules().people.family.independent_age;
    let settlement = sim.people().polities[0].settlement;
    let mut adults: Vec<civ_core::PermanentId> = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) >= adult)
        .filter(|p| {
            sim.people()
                .household(p.household)
                .is_some_and(|x| x.settlement == Some(settlement))
        })
        .map(|p| p.id)
        .collect();
    adults.sort_unstable();
    let n = adults.len();
    assert!(n >= 20, "a village to share ({n})");
    // Followings of about 30 %, 25 % and 40 %: the last the largest, the first two larger
    // together.
    let (ka, kb) = (n * 30 / 100, n * 25 / 100);
    let kc = n * 40 / 100;
    let groups = [
        adults[..ka].to_vec(),
        adults[ka..ka + kb].to_vec(),
        adults[ka + kb..ka + kb + kc].to_vec(),
    ];
    let ids: Vec<civ_core::PermanentId> = (0..3).map(|_| sim.allocate_id_for_tests()).collect();
    let tp = sim.rules().people.ties.clone();
    {
        let pop = sim.people_mut_for_tests();
        let against = civ_agents::word::Blamed::Body(pop.polities[0].id);
        for (g, &f) in groups.iter().zip(&ids) {
            pop.factions.list.push(civ_agents::faction::Faction::found(
                f, settlement, against, g[0], now,
            ));
            for &m in g {
                pop.factions.join(civ_agents::faction::Member {
                    person: m,
                    faction: f,
                    since: now.day_index(),
                    why: civ_agents::faction::Why::default(),
                });
            }
        }
        // The organizers know each other and every member (set down as if met at the hearth).
        for g in &groups {
            for h in &groups {
                for &m in h {
                    pop.ties.record(
                        g[0],
                        m,
                        civ_agents::ties::Act::Hearth,
                        1.0,
                        0.0,
                        now.day_index(),
                        &tp,
                    );
                }
            }
        }
        let polity = &mut pop.polities[0];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: None,
            seized_by: Some(adults[0]),
        });
    }
    sim.advance_minutes(DAY).expect("advances");
    let called = sim.people().polities[0]
        .elections
        .last()
        .expect("an election is called")
        .called;
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    while sim.now().day_index() <= called + stand_days + 1 {
        sim.advance_minutes(DAY).expect("advances");
    }
    let pop = sim.people();
    let e = pop.polities[0].elections.last().expect("the election");
    assert!(
        !e.stage.open() || e.stage == ElectionStage::Polling,
        "{:?}",
        e.stage
    );
    let slate_of = |f| {
        e.endorsements
            .iter()
            .find(|s| s.0 == f)
            .map(|s| s.1.clone())
    };
    let stood = |g: &[civ_core::PermanentId]| g.iter().filter(|p| e.stood(**p)).count();
    let (sa, sb, sc) = (stood(&groups[0]), stood(&groups[1]), stood(&groups[2]));
    eprintln!("stood: {sa}, {sb}, {sc}; alliances: {:?}", e.alliances);
    // The largest alone takes the seats when its slate fills them; then the two smaller gain
    // by joining.
    if sc >= 5 && sa > 0 && sb > 0 {
        assert_eq!(e.alliances.len(), 1, "{:?}", e.alliances);
        let a = &e.alliances[0];
        assert_eq!(a.factions, [ids[0], ids[1]]);
        assert_eq!(a.package, civ_agents::seats::Package::Common);
        let common = slate_of(ids[0]).expect("a slate");
        assert_eq!(
            slate_of(ids[1]),
            Some(common.clone()),
            "both back one slate"
        );
        assert!(common.len() <= 5);
        assert!(common.iter().any(|p| groups[0].contains(p)));
        assert!(common.iter().any(|p| groups[1].contains(p)));
        assert!(
            slate_of(ids[2]).is_some_and(|s| s.iter().all(|p| groups[2].contains(p))),
            "the largest keeps its own"
        );
        assert!(
            pop.chronicle
                .iter()
                .any(|x| x.kind == ChronicleKind::AllianceMade)
        );
    }
    assert!(e.alliances.iter().all(|a| a.factions[0] < a.factions[1]));
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

#[test]
fn a_council_too_few_sat_for_is_called_again() {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    // Nobody stands at first (a test's setting).
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .elections
        .sit_cost = 100.0;
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 360,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let first = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p.id)
        .min()
        .expect("people");
    {
        let polity = &mut sim.people_mut_for_tests().polities[0];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: None,
            seized_by: Some(first),
        });
    }
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    sim.advance_minutes((stand_days + 4) * DAY)
        .expect("advances");
    {
        let polity = &sim.people().polities[0];
        let e = polity.elections.first().expect("an election");
        assert_ne!(e.stage, ElectionStage::Standing, "{:?}", e.stage);
        assert!(
            (polity.seated.len() as u32) < body.quorum(5),
            "too few sat: {:?}",
            polity.seated
        );
    }
    // Standing costs nothing now; the seats are called again within a stand's length of the last
    // election's close, and filled.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .elections
        .sit_cost = 0.0;
    sim.advance_minutes((3 * stand_days + 6) * DAY)
        .expect("advances");
    let polity = &sim.people().polities[0];
    assert!(
        polity
            .elections
            .iter()
            .any(|e| e.why == ElectionWhy::TooFewSat),
        "{:?}",
        polity
            .elections
            .iter()
            .map(|e| (e.why, e.stage))
            .collect::<Vec<_>>()
    );
    assert!(
        (polity.seated.len() as u32) >= body.quorum(5),
        "enough sit: {:?}",
        polity.seated
    );
}

/// The settlement's adults, with their households, in id order.
fn adults_of(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    adults_at(sim, sim.people().polities[0].settlement)
}

/// The adults living at `settlement`, with their households, in id order.
fn adults_at(sim: &Sim, settlement: PermanentId) -> Vec<(PermanentId, PermanentId)> {
    let (now, adult) = (sim.now(), sim.rules().people.family.independent_age);
    let mut adults: Vec<(PermanentId, PermanentId)> = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) >= adult)
        .filter(|p| {
            sim.people()
                .household(p.household)
                .is_some_and(|x| x.settlement == Some(settlement))
        })
        .map(|p| (p.id, p.household))
        .collect();
    adults.sort_unstable();
    adults
}

/// Plan §8 36, fourteenth (2026-12-05): a council the gathering amended the custom to, whose
/// first election everyone heard of and nobody stood for, is called again for too few sitting,
/// and word of that election reaches someone, as the first's did: with nobody seated, its
/// electorate is told at first hand. Before, it was told only to those seated and those who
/// stood last time (`call_election`, `ElectionWhy::TooFewSat`), here nobody, so nobody heard of
/// it, nobody stood, and the next was called to nobody again, every `stand_days` for good. In run
/// 47462630699 this is why all 95 stubble cases of world 5 and 65 of world 1's 66 went unheard:
/// the gathering's body was a council nobody sat in ("0 of 0 adults, where 1 were needed"),
/// Willowfield's from year 4 to the end, through 1,134 elections nobody considered.
#[test]
fn a_council_nobody_stood_for_is_called_again_to_someone() {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    // Nobody stands at first (a test's setting).
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .elections
        .sit_cost = 100.0;
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Election,
        term_days: 360,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let adults = adults_of(&sim);
    assert!(adults.len() > 10, "a village ({})", adults.len());
    // The gathering amends the custom to the council, every adult there and for it (set down as
    // if decided: the amendment is weighed elsewhere). Nobody seizes it.
    let council = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|p| p.id == "core:policy/seat_a_council")
        .expect("in core");
    let kind = sim.rules().catalog.policies[council].kind;
    let mut law = abstained(&sim, 0, &adults, now);
    law.id = sim.allocate_id_for_tests();
    law.policy = u16::try_from(council).expect("few policies");
    law.kind = kind;
    law.status = LawStatus::InForce;
    law.outcome = Some(Outcome::Passed);
    law.body = Some(body);
    for r in &mut law.stances {
        r.stance = Stance::Support;
    }
    {
        let polity = &mut sim.people_mut_for_tests().polities[0];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: Some(law.id),
            seized_by: None,
        });
        polity.laws.push(law);
    }
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    sim.advance_minutes((stand_days + 4) * DAY)
        .expect("advances");
    {
        let polity = &sim.people().polities[0];
        let e = polity.elections.first().expect("an election");
        assert_eq!(e.why, ElectionWhy::Amendment);
        assert_eq!(e.stage, ElectionStage::NoCandidates, "{:?}", e.stage);
        assert!(
            !e.considered.is_empty(),
            "those at the amendment heard of the first election"
        );
        assert!(polity.seated.is_empty());
    }
    // Standing costs nothing now; the seats are called again within a stand's length of the last
    // election's close, and those who hear of it may stand.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .elections
        .sit_cost = 0.0;
    sim.advance_minutes((3 * stand_days + 6) * DAY)
        .expect("advances");
    let polity = &sim.people().polities[0];
    let again: Vec<_> = polity
        .elections
        .iter()
        .filter(|e| e.why == ElectionWhy::TooFewSat)
        .map(|e| (e.id, e.stage, e.considered.len(), e.candidates.len()))
        .collect();
    assert!(!again.is_empty(), "the seats are called again");
    assert!(
        again.iter().any(|e| e.2 > 0),
        "someone hears of an election called again for too few sitting \
         ((id, stage, considered, stood): {again:?})"
    );
    assert!(
        (polity.seated.len() as u32) >= body.quorum(5),
        "enough sit: {:?}",
        polity.seated
    );
}

/// Plan §8 36, fourteenth (2026-12-05): a settlement founded from one under a council takes a
/// copy of its body, with nobody seated and no law behind it (`found_settlement`); its first
/// election, `ElectionWhy::Amendment`, reaches its electorate, told at first hand as nobody sits.
/// Before, it was told only to those at the gathering that amended the custom, here none, so
/// nobody heard of it, nor of any called after it. In run 47462630699 none of the nine daughter
/// polities of worlds 1, 3 and 5
/// ever seated anyone (9 to 1,054 elections each, every one considered by nobody), so nothing
/// put to their gatherings could be heard or decided.
#[test]
fn a_council_taken_as_a_copy_with_no_law_calls_its_election_to_someone() {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    // Standing costs nothing, so any who hear of it may stand (a test's setting).
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .elections
        .sit_cost = 0.0;
    let seats = Seats {
        n: 5,
        electorate: Membership::Adults,
        method: SeatMethod::Lot,
        term_days: 360,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    assert!(adults_of(&sim).len() > 10, "a village");
    // As a daughter settlement's polity is founded: the body copied, no law, nobody seizing it.
    {
        let polity = &mut sim.people_mut_for_tests().polities[0];
        polity.body = body;
        for v in &mut polity.versions {
            v.body = body;
        }
    }
    let stand_days = i64::from(sim.rules().people.elections.stand_days);
    sim.advance_minutes((stand_days + 4) * DAY)
        .expect("advances");
    let polity = &sim.people().polities[0];
    let e = polity.elections.first().expect("an election is called");
    assert_eq!(e.why, ElectionWhy::Amendment);
    assert!(
        !e.considered.is_empty(),
        "someone hears of the council's first election ({:?}, considered {}, stood {})",
        e.stage,
        e.considered.len(),
        e.candidates.len()
    );
}

/// Two settlements a day old, each its own polity: the world, the first settlement, the second and
/// the second's polity. Names may be put in for two days only, so that an election is soon done and
/// one called again soon called (a test's setting); with `keen` every one who hears of an election
/// stands in it, else nobody does.
fn two_places(keen: bool) -> (Sim, PermanentId, PermanentId, usize) {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Two places".to_owned(),
            seed: 4,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [9; 16],
    )
    .expect("generates");
    sim.advance_minutes(DAY).expect("advances");
    let e = &mut sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .elections;
    e.stand_days = 2;
    e.sit_cost = if keen { -100.0 } else { 100.0 };
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == b)
        .expect("its polity");
    (sim, a, b, pi)
}

/// Polity `pi`'s custom is taken to a council of five seats, chosen by `electorate`, as a
/// settlement founded as a copy takes it: no law behind it, and nobody seizing it.
fn takes_a_council(sim: &mut Sim, pi: usize, electorate: Membership) -> Seats {
    let seats = Seats {
        n: 5,
        electorate,
        method: SeatMethod::Election,
        term_days: 360,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let since = sim.now();
    let polity = &mut sim.people_mut_for_tests().polities[pi];
    polity.body = body;
    polity.versions.push(CustomVersion {
        body,
        since,
        law: None,
        seized_by: None,
    });
    seats
}

/// Everyone living at `from` moves to `to`, household by household.
fn all_move(sim: &mut Sim, from: PermanentId, to: PermanentId) {
    let going: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(from) && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .collect();
    assert!(!going.is_empty(), "someone lives there to move");
    for h in going {
        sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, h, to));
    }
    assert!(adults_at(sim, from).is_empty(), "nobody is left");
}

/// How often the chronicle says `kind` of settlement `s`.
fn told_of(sim: &Sim, s: PermanentId, kind: ChronicleKind) -> usize {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == kind && e.settlement == Some(s))
        .count()
}

/// Lives `days` days with nobody at `s`, the seat of polity `pi`, whose elections are all over:
/// not one is called in them, and none is told of.
fn calls_none_for(sim: &mut Sim, s: PermanentId, pi: usize, days: i64) {
    let kept = sim.people().polities[pi].elections.clone();
    assert!(kept.iter().all(|e| !e.stage.open()), "{kept:?}");
    let called = told_of(sim, s, ChronicleKind::ElectionCalled);
    let held = told_of(sim, s, ChronicleKind::ElectionHeld);
    for day in 1..=days {
        sim.advance_minutes(DAY).expect("advances");
        assert!(
            adults_at(sim, s).is_empty(),
            "someone came to live there on day {day}: the scene needs them to stay away"
        );
        assert_eq!(
            sim.people().polities[pi].elections,
            kept,
            "an election was called on day {day} with nobody to vote in it"
        );
    }
    assert_eq!(told_of(sim, s, ChronicleKind::ElectionCalled), called);
    assert_eq!(told_of(sim, s, ChronicleKind::ElectionHeld), held);
    assert!(sim.people().polities[pi].seated.is_empty());
}

/// No election is called where nobody is left to vote (`docs/briefs/breadth-first-slices.md`,
/// B24), whether the place's days are lived in detail or by household. The last voters leave with
/// an election open for names: it closes with nobody standing, and no other is called while they
/// are away; the first midnight some are back, the seats are called again and those back hear of
/// it. Before, the council of an empty place was called again `stand_days` after each election
/// failed, to nobody, each kept on record for good: here every five days.
#[test]
fn a_council_whose_last_voter_has_left_calls_no_election_until_people_come_back() {
    for by_household in [false, true] {
        let (mut sim, a, b, pi) = two_places(false);
        if by_household {
            sim.set_household_resolved([b]);
        }
        assert!(!adults_at(&sim, b).is_empty(), "a village");
        takes_a_council(&mut sim, pi, Membership::Adults);
        sim.advance_minutes(DAY).expect("advances");
        {
            let polity = &sim.people().polities[pi];
            assert_eq!(polity.elections.len(), 1, "one is called");
            assert_eq!(polity.elections[0].stage, ElectionStage::Standing);
        }
        all_move(&mut sim, b, a);
        // The one under way is closed when its names do, and is the only one.
        sim.advance_minutes(4 * DAY).expect("advances");
        {
            let polity = &sim.people().polities[pi];
            assert_eq!(polity.elections.len(), 1, "{:?}", polity.elections);
            assert_eq!(polity.elections[0].stage, ElectionStage::NoCandidates);
            assert!(polity.elections[0].ended.is_some());
        }
        calls_none_for(&mut sim, b, pi, 20);
        // A household comes back to live there.
        let back = adults_at(&sim, a)[0].1;
        sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, back, b));
        let voters: Vec<PermanentId> = adults_at(&sim, b).into_iter().map(|x| x.0).collect();
        assert!(!voters.is_empty(), "someone is back");
        sim.advance_minutes(DAY).expect("advances");
        let polity = &sim.people().polities[pi];
        assert_eq!(polity.elections.len(), 2, "called again at once");
        let e = &polity.elections[1];
        assert_eq!((e.id, e.why), (2, ElectionWhy::TooFewSat));
        assert_eq!(e.called, sim.now().day_index());
        assert!(e.stage.open(), "{:?}", e.stage);
        assert_eq!(e.considered, voters, "those back hear of it");
    }
}

/// One voter is enough for an election. A council taken to while nobody lives there calls none,
/// not even its first; when one household comes back, whose elder is the only one who may vote,
/// its first is called, and the elder, standing alone, is seated.
#[test]
fn a_council_with_one_voter_still_holds_its_election() {
    let (mut sim, a, b, pi) = two_places(true);
    all_move(&mut sim, b, a);
    let seats = takes_a_council(&mut sim, pi, Membership::Elders);
    calls_none_for(&mut sim, b, pi, 6);
    assert!(sim.people().polities[pi].elections.is_empty());
    let back = adults_at(&sim, a)[0].1;
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, back, b));
    let voters = sim.people().electorate_count(
        &sim.land().fields,
        pi,
        &seats,
        sim.now(),
        &sim.rules().people,
    );
    assert_eq!(voters, 1, "one elder");
    sim.advance_minutes(DAY).expect("advances");
    {
        let polity = &sim.people().polities[pi];
        assert_eq!(polity.elections.len(), 1);
        assert_eq!(polity.elections[0].why, ElectionWhy::Amendment);
        assert_eq!(polity.elections[0].considered.len(), 1);
        assert_eq!(polity.elections[0].candidates.len(), 1);
    }
    // Names close three midnights on, and the elder sits unopposed.
    sim.advance_minutes(3 * DAY).expect("advances");
    let polity = &sim.people().polities[pi];
    let e = &polity.elections[0];
    assert_eq!(e.stage, ElectionStage::Installed);
    assert_eq!(e.winners.len(), 1);
    assert_eq!(
        polity.seated.iter().map(|s| s.holder).collect::<Vec<_>>(),
        e.winners
    );
}

/// A save made with an election under way in a place its voters have all left (as any made before
/// none was called there may hold) loads, and the election runs to its end as it would have: open
/// for names with nobody standing, or to be polled with nobody left to poll. Then no other is
/// called.
#[test]
fn a_loaded_election_nobody_is_left_to_vote_in_ends_and_is_the_last() {
    for polling in [false, true] {
        let (mut sim, a, b, pi) = two_places(polling);
        takes_a_council(&mut sim, pi, Membership::Adults);
        sim.advance_minutes(DAY).expect("advances");
        if polling {
            // Everyone stood; names close three midnights on, the morning of the polling day.
            sim.advance_minutes(3 * DAY).expect("advances");
        }
        let (stage, end) = if polling {
            (ElectionStage::Polling, ElectionStage::NoVoters)
        } else {
            (ElectionStage::Standing, ElectionStage::NoCandidates)
        };
        assert_eq!(sim.people().polities[pi].elections[0].stage, stage);
        all_move(&mut sim, b, a);
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
        let saves =
            commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
        let saved = persist::save(
            &mut sim,
            &saves,
            commons_persist::SaveKind::Manual,
            "left behind",
        )
        .expect("saves");
        let mut loaded = persist::load(&saved.path, content()).expect("loads");
        assert_eq!(
            loaded.people().polities[pi].elections,
            sim.people().polities[pi].elections
        );
        loaded.advance_minutes(4 * DAY).expect("advances");
        {
            let polity = &loaded.people().polities[pi];
            assert_eq!(polity.elections.len(), 1, "{:?}", polity.elections);
            let e = &polity.elections[0];
            assert_eq!(e.stage, end);
            assert!(e.ended.is_some() && e.ballots.is_empty() && e.winners.is_empty());
        }
        // Past the core content's days between one election's end and the next call.
        let again = i64::from(loaded.rules().people.elections.stand_days) + 5;
        calls_none_for(&mut loaded, b, pi, again);
    }
}

/// A law of the common store's template, decided today and turned down, at which `came` (person,
/// household) each took no side: under any body nothing would have gone otherwise, so only the
/// evenings weigh.
fn abstained(sim: &Sim, n: u64, came: &[(PermanentId, PermanentId)], when: SimTime) -> Law {
    let policy = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|p| p.kind == PolicyKind::CommonStore)
        .expect("in core") as u16;
    Law {
        id: PermanentId::from_raw(sim.ids().peek_next() + 1_000_000 + n).expect("non-zero"),
        policy,
        kind: PolicyKind::CommonStore,
        levy_share: 0.1,
        holder: None,
        relief_days: 5.0,
        sanction: Default::default(),
        hours: (0, 0),
        status: LawStatus::Rejected,
        sponsor: came[0].0,
        proposed: when,
        issue: IssueKind::FoodShort,
        meets_day: when.day_index(),
        decided: Some(when),
        outcome: Some(Outcome::Tied),
        eligible: 40,
        stances: came
            .iter()
            .map(|&(person, household)| StanceRecord {
                person,
                household,
                stance: Stance::Abstain,
                gain: 0.0,
                regard: 0.0,
                opinion: 0.0,
                values: 0.0,
                view: 0.0,
                owed: 0.0,
            })
            .collect(),
        known: vec![(came[0].0, when.day_index())],
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        agreement: None,
        target: None,
        let_go: Default::default(),
    }
}

/// ADR-0024 §6 (a household weighs the evenings a council would save it, a gathering's hours
/// priced as attending is) and research 05-lawmaking §5.2 (a council member "must find time to
/// attend"): a council is forecast against the custom in force evening by evening, at each
/// decision seen at its sittings: the evenings a household's people gave there less those the
/// council would ask of them. A household is spared each evening one of its people came to and
/// would not sit for, and charged each one one of its people would sit for and did not come to;
/// under a council in force, a seating in place of it charges those who would sit in it as it
/// spares those who would sit no longer. A case a forum heard spares no evening of the custom's,
/// and decisions made before the custom in force are not weighed.
#[test]
fn a_council_is_forecast_to_cost_its_sitters_their_evenings_against_the_custom_in_force() {
    let mut sim = world_with(content(), 3);
    let start = sim.now();
    sim.advance_minutes(40 * DAY).expect("advances");
    let (now, adult) = (sim.now(), sim.rules().people.family.independent_age);
    let settlement = sim.people().polities[0].settlement;
    let mut adults: Vec<(PermanentId, PermanentId)> = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) >= adult)
        .filter(|p| {
            sim.people()
                .household(p.household)
                .is_some_and(|x| x.settlement == Some(settlement))
        })
        .map(|p| (p.id, p.household))
        .collect();
    adults.sort_unstable();
    assert!(adults.len() > 14, "a village ({})", adults.len());
    let household_of = |p: PermanentId| {
        adults
            .iter()
            .find(|a| a.0 == p)
            .map(|a| a.1)
            .expect("an adult")
    };
    let council = |n: u8| {
        let seats = Seats {
            n,
            electorate: Membership::Adults,
            method: SeatMethod::Election,
            term_days: 360,
            by_settlement: false,
        };
        (
            seats,
            Body {
                members: Membership::Seats,
                quorum_share: 0.5,
                pass: PassRule::MoreForThanAgainst,
                seats: Some(seats),
            },
        )
    };
    let w_evening = sim.rules().people.elections.w_evening;
    // Nothing decided within memory but what this sets down (what people made of the village's
    // first weeks is their own, and not what this weighs).
    {
        let pop = sim.people_mut_for_tests();
        for l in &mut pop.polities[0].laws {
            l.stances.clear();
        }
        for c in &mut pop.order.cases {
            c.stances.clear();
        }
    }
    // Under the gathering in force: who the sponsor expects would sit in a council of five, and
    // three decisions at which the sponsor, one of those sitters and every other adult who would
    // not sit came, alike.
    let (seats5, body5) = council(5);
    let sponsor = adults[0].0;
    let (sit5, _) =
        sim.with_ctx_for_tests(|pop, ctx| pop.forecast_sitters_for_tests(ctx, 0, &seats5, sponsor));
    assert!(sit5.len() >= 2, "the sponsor knows some to sit: {sit5:?}");
    let sits = |sit: &[PermanentId], p: PermanentId| sit.binary_search(&p).is_ok();
    let came: Vec<(PermanentId, PermanentId)> = adults
        .iter()
        .copied()
        .enumerate()
        .filter(|&(k, (p, _))| p == sponsor || p == sit5[0] || (k % 2 == 0 && !sits(&sit5, p)))
        .map(|x| x.1)
        .collect();
    let stay_away: Vec<PermanentId> = sit5
        .iter()
        .copied()
        .filter(|&p| p != sponsor && !came.iter().any(|c| c.0 == p))
        .collect();
    assert!(!stay_away.is_empty(), "some who would sit did not come");
    // On three evenings: each is given once (one evening at the hearth serves every decision made
    // at it, as a forum's are counted).
    let gathered = 3u64;
    let evening = |at: SimTime, k: u64| SimTime::from_minutes(at.minutes() - k as i64 * DAY);
    for k in 0..gathered {
        let l = abstained(&sim, k, &came, evening(now, k));
        sim.people_mut_for_tests().polities[0].laws.push(l);
    }
    // And a case a forum heard, by one of those who came who would not sit: an evening the
    // forum's, which no council would spare.
    let (hearer, hearer_home) = came
        .iter()
        .copied()
        .find(|&(p, _)| p != sponsor && !sits(&sit5, p))
        .expect("one who came would not sit");
    {
        let pop = sim.people_mut_for_tests();
        let forum = pop.polities[0].laws[pop.polities[0].laws.len() - 1].id;
        let id = pop.order.cases.last().map_or(1, |c| c.id + 1);
        pop.order.cases.push(Case {
            id,
            incident: 0,
            settlement,
            law: forum,
            accuser: hearer_home,
            by: hearer,
            accused: sponsor,
            accused_household: adults[0].1,
            kcal: 8_000.0,
            leads: Vec::new(),
            opened: now.day_index(),
            stage: CaseStage::NotFound,
            heard: Some(now),
            eligible: 0,
            stances: vec![CaseStance {
                person: hearer,
                household: hearer_home,
                stance: Stance::Abstain,
                stake: 0.0,
                belief: 0.0,
                regard: 0.0,
                precedent: 0.0,
            }],
            exiled: false,
            forum: Some(forum),
            challenge: None,
            tags: 0,
            departed: None,
            loan: None,
            building: None,
        });
    }
    // Each household's evenings, those of its people who came less those of its people who would
    // sit, at each decision: as the sponsor reckons it, and as each household reckons it from what
    // its own people saw.
    let expect = |h: PermanentId, sit: &[PermanentId], spent: &dyn Fn(PermanentId) -> f64| {
        let theirs: Vec<PermanentId> = adults.iter().filter(|a| a.1 == h).map(|a| a.0).collect();
        theirs
            .iter()
            .map(|&p| spent(p) - f64::from(u8::from(sits(sit, p))))
            .sum::<f64>()
    };
    let came_to = |p: PermanentId| f64::from(u8::from(came.iter().any(|c| c.0 == p)));
    let stakes = sim.with_ctx_for_tests(|pop, ctx| {
        pop.amendment_stakes_for_tests(ctx, settlement, sponsor, &body5)
    });
    let mut charged = 0;
    for &(h, own, as_sponsor) in &stakes {
        let evenings = expect(h, &sit5, &came_to) * gathered as f64 * w_evening;
        assert!(
            (as_sponsor - evenings).abs() < 1e-6,
            "household {h:?}: {as_sponsor} against {evenings}"
        );
        let saw = came.iter().any(|c| c.1 == h);
        let own_evenings = if saw { evenings } else { 0.0 };
        assert!(
            (own - own_evenings).abs() < 1e-6,
            "household {h:?}: {own} against {own_evenings}"
        );
        if stay_away.iter().any(|&p| household_of(p) == h) {
            charged += 1;
        }
    }
    assert!(charged > 0);
    for &p in &stay_away {
        let h = household_of(p);
        let (_, _, as_sponsor) = stakes.iter().find(|s| s.0 == h).copied().expect("theirs");
        let came_of_theirs = adults
            .iter()
            .filter(|a| a.1 == h && came_to(a.0) > 0.0 && !sits(&sit5, a.0))
            .count();
        if came_of_theirs == 0 {
            assert!(
                as_sponsor < 0.0,
                "one who would sit and did not come costs their household its evenings"
            );
        }
    }
    // A council of five sits now, chosen apart from those the sponsor expects would sit in one of
    // nine, but for the sponsor; the gathering's decisions were made before it.
    let (seats9, body9) = council(9);
    let (sit9, _) =
        sim.with_ctx_for_tests(|pop, ctx| pop.forecast_sitters_for_tests(ctx, 0, &seats9, sponsor));
    let mut seated: Vec<PermanentId> = vec![sponsor];
    seated.extend(
        adults
            .iter()
            .map(|a| a.0)
            .filter(|&p| p != sponsor && !sits(&sit9, p))
            .take(4),
    );
    seated.sort_unstable();
    assert_eq!(seated.len(), 5);
    let since = sim.now();
    {
        let pop = sim.people_mut_for_tests();
        for l in &mut pop.polities[0].laws {
            if l.decided
                .is_some_and(|t| t <= now && t >= evening(now, gathered - 1))
            {
                l.decided = Some(start);
            }
        }
        for c in &mut pop.order.cases {
            if c.heard == Some(now) {
                c.heard = Some(start);
            }
        }
        let polity = &mut pop.polities[0];
        polity.body = body5;
        polity.versions.push(CustomVersion {
            body: body5,
            since: evening(since, 2),
            law: None,
            seized_by: Some(sponsor),
        });
        polity.seated = seated
            .iter()
            .enumerate()
            .map(|(k, &holder)| civ_agents::seats::Seat {
                seat: k as u8,
                holder,
                since: since.day_index(),
                until: since.day_index() + 360,
                election: 1,
            })
            .collect();
    }
    // Two decisions of the council, at which the sponsor and two others who sit came; one who
    // sits stayed away.
    let came: Vec<(PermanentId, PermanentId)> = std::iter::once(sponsor)
        .chain(seated.iter().copied().filter(|&p| p != sponsor).take(2))
        .map(|p| (p, household_of(p)))
        .collect();
    // On two evenings since the council sat, and a third decision on the first of them, which
    // asks nobody another evening.
    let sat = 2u64;
    for k in 0..sat {
        let l = abstained(&sim, 10 + k, &came, evening(since, k));
        sim.people_mut_for_tests().polities[0].laws.push(l);
    }
    let l = abstained(&sim, 10 + sat, &came, since);
    sim.people_mut_for_tests().polities[0].laws.push(l);
    // Seating nine in place of the five is weighed evening by evening against the council's
    // sittings: those who came and would sit no longer are spared theirs, and those who would
    // sit and did not come are charged theirs; the gathering's evenings, before the council,
    // weigh nothing.
    let in_council = |p: PermanentId| f64::from(u8::from(came.iter().any(|c| c.0 == p)));
    let stakes = sim.with_ctx_for_tests(|pop, ctx| {
        pop.amendment_stakes_for_tests(ctx, settlement, sponsor, &body9)
    });
    let (mut spared, mut charged) = (0, 0);
    for &(h, own, as_sponsor) in &stakes {
        let evenings = expect(h, &sit9, &in_council) * sat as f64 * w_evening;
        assert!(
            (as_sponsor - evenings).abs() < 1e-6,
            "household {h:?}: {as_sponsor} against {evenings}"
        );
        let saw = came.iter().any(|c| c.1 == h);
        let own_evenings = if saw { evenings } else { 0.0 };
        assert!(
            (own - own_evenings).abs() < 1e-6,
            "household {h:?}: {own} against {own_evenings}"
        );
        spared += usize::from(evenings > 0.0);
        charged += usize::from(evenings < 0.0);
    }
    assert!(
        spared > 0 && charged > 0,
        "{spared} spared, {charged} charged"
    );
}

/// A council of nine with three seats filled (homelab diagnosis of the notables' fixture 1: nine
/// seats for nine elders, one to three ever standing, and every sitting short of a quorum of
/// nine): its quorum is counted against those seated (research 09-05 §1.4, §2.1), so the three
/// who sit decide; with no seat filled, nobody is there to decide, and it fails for want of
/// a quorum, recorded.
#[test]
fn a_council_with_seats_left_empty_sits_on_a_quorum_of_those_seated() {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    let seats = Seats {
        n: 9,
        electorate: Membership::Elders,
        method: SeatMethod::Election,
        term_days: 360,
        by_settlement: false,
    };
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(seats),
    };
    let now = sim.now();
    let (pi, settlement) = (0, sim.people().polities[0].settlement);
    let mut adults: Vec<PermanentId> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.age_years(now) >= 18.0)
        .map(|(_, p)| p.id)
        .collect();
    adults.sort_unstable();
    let three: Vec<PermanentId> = adults.iter().copied().take(3).collect();
    assert_eq!(three.len(), 3);
    let seat = |pop: &mut civ_agents::Population, holders: &[PermanentId]| {
        pop.polities[pi].seated = holders
            .iter()
            .enumerate()
            .map(|(k, &holder)| civ_agents::seats::Seat {
                seat: k as u8,
                holder,
                since: now.day_index(),
                until: now.day_index() + 360,
                election: 1,
            })
            .collect();
    };
    {
        let pop = sim.people_mut_for_tests();
        let polity = &mut pop.polities[pi];
        polity.body = body;
        polity.versions.push(CustomVersion {
            body,
            since: now,
            law: None,
            seized_by: Some(three[0]),
        });
        seat(pop, &three);
    }
    let policies = sim.rules().catalog.policies.clone();
    let store = policies
        .iter()
        .position(|d| d.id == "core:policy/common_store")
        .expect("in core") as u16;
    let sit = |sim: &mut Sim, present: Vec<PermanentId>| {
        let id = sim
            .with_ctx_for_tests(|pop, ctx| {
                pop.propose_for_tests(ctx, settlement, three[0], store, IssueKind::FoodShort)
            })
            .expect("proposed");
        let today = sim.now().day_index();
        let g = sim.people_mut_for_tests().polities[pi]
            .gathering
            .as_mut()
            .expect("called");
        g.day = today;
        g.present = present;
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_gathering_for_tests(ctx, pi));
        sim.people().polities[pi]
            .laws
            .iter()
            .find(|l| l.id == id)
            .expect("the law")
            .clone()
    };
    // The three seated come: they are all its members, and decide.
    let decided = sit(&mut sim, three.clone());
    assert_eq!(decided.eligible, 3, "{decided:?}");
    assert_ne!(decided.outcome, Some(Outcome::NoQuorum), "{decided:?}");
    // With every seat empty, nobody sits to decide.
    seat(sim.people_mut_for_tests(), &[]);
    let decided = sit(&mut sim, Vec::new());
    assert_eq!(decided.outcome, Some(Outcome::NoQuorum), "{decided:?}");
}

/// A council that sits on an amendment of its own custom and on a case at the one gathering
/// (plan §8 36, "Cases unheard with members eligible": world 3's Alderstead, homelab 47542014067,
/// case 75 in year 24, where all four councillors came, passed a gathering of the elders, and the
/// stubble case before them was then counted against the 17 elders, 4 of 17 where 9 were needed;
/// cases 333, 410 and 411 there and 14 to 16 at world 5's Willowfield alike). Only the council's
/// members could come to that gathering (`gathering_facts` admits the body's members alone), so
/// the case is heard by the body that sat: its quorum is counted against those seated, not
/// against the members of a custom that was not in force while they were called and came.
#[test]
fn a_council_that_amends_its_custom_hears_the_cases_before_it_as_the_body_that_sat() {
    let (sim, pi, amend_id, case_id, gathering) = a_council_amends_its_custom_with_a_case(0.5, 3);
    let pop = sim.people();
    let passed = pop.polities[pi]
        .laws
        .iter()
        .find(|l| l.id == amend_id)
        .expect("kept");
    assert_eq!(passed.outcome, Some(Outcome::Passed), "{passed:?}");
    assert_eq!(passed.eligible, 3, "the council decided it: {passed:?}");
    assert_eq!(pop.polities[pi].body, gathering, "the custom changed");
    let members_now = pop.body_members(&sim.land().fields, pi, sim.now(), &sim.rules().people);
    assert!(
        members_now.len() > 6,
        "the new body is the adults: {}",
        members_now.len()
    );
    let case = pop.order.case(case_id).expect("kept");
    // All three who sat came: the case before them is heard, counted against those seated.
    assert_ne!(
        case.stage,
        CaseStage::Unheard,
        "the case before the council that sat went unheard: {} came of {} counted, the adults of \
         the custom it passed that evening, whom the council's custom kept from coming",
        case.counts().0,
        case.eligible
    );
    assert_eq!(case.eligible, 3, "{case:?}");
}

/// The body that sat hears the cases before it by its own rule, not only against its own members
/// (plan §8 36, twenty-fifth; thirty-first coverage pass): a council whose quorum is one of its
/// three seats, one councillor come, passes a gathering of the adults half of whom must come; the
/// case before it is heard at the council's quorum, one of three, not the new custom's two.
#[test]
fn a_council_that_amends_its_custom_hears_the_cases_before_it_at_its_own_quorum() {
    let (sim, pi, amend_id, case_id, gathering) = a_council_amends_its_custom_with_a_case(0.3, 1);
    let pop = sim.people();
    let passed = pop.polities[pi]
        .laws
        .iter()
        .find(|l| l.id == amend_id)
        .expect("kept");
    assert_eq!(passed.outcome, Some(Outcome::Passed), "{passed:?}");
    assert_eq!(pop.polities[pi].body, gathering, "the custom changed");
    assert_eq!(
        gathering.quorum(3),
        2,
        "the new custom would want two of three"
    );
    let case = pop.order.case(case_id).expect("kept");
    assert_eq!((case.counts().0, case.eligible), (1, 3), "{case:?}");
    assert_ne!(
        case.stage,
        CaseStage::Unheard,
        "the one councillor who came is the council's quorum: {case:?}"
    );
}

/// The council scene of plan §8 36, twenty-fifth: three councillors seated by lot with
/// `council_quorum` of them to come, an amendment before them to a gathering of the adults (half
/// to come) and a case of the stubble law, the first `came` of the three come; the gathering
/// decided. The world, the polity, the amendment, the case and the gathering's body.
fn a_council_amends_its_custom_with_a_case(
    council_quorum: f32,
    came: usize,
) -> (Sim, usize, PermanentId, u32, Body) {
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    let (now, adult) = (sim.now(), sim.rules().people.family.independent_age);
    let (pi, settlement) = (0, sim.people().polities[0].settlement);
    // One adult of each household, in household order.
    let pop = sim.people();
    let mut homes: Vec<_> = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(settlement))
        .collect();
    homes.sort_by_key(|h| h.id);
    let adults: Vec<(PermanentId, PermanentId)> = homes
        .iter()
        .filter_map(|h| {
            h.members
                .iter()
                .copied()
                .find(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= adult))
                .map(|m| (m, h.id))
        })
        .collect();
    assert!(adults.len() >= 6, "{adults:?}");
    let council = Body {
        members: Membership::Seats,
        quorum_share: council_quorum,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(Seats {
            n: 3,
            electorate: Membership::Adults,
            method: SeatMethod::Lot,
            term_days: 360,
            by_settlement: false,
        }),
    };
    // The amendment before it: a gathering of the adults, half of them to come.
    let gathering = Body {
        members: Membership::Adults,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: None,
    };
    let three: Vec<(PermanentId, PermanentId)> = adults.iter().copied().take(3).collect();
    let policy_of = |kind: PolicyKind| {
        sim.rules()
            .catalog
            .policies
            .iter()
            .position(|p| p.kind == kind)
            .expect("in core") as u16
    };
    let (amend_policy, stubble_policy) = (
        policy_of(PolicyKind::AmendBody),
        policy_of(PolicyKind::KeepStubble),
    );
    let blank = |n: u64, policy: u16, sponsor: PermanentId| Law {
        id: PermanentId::from_raw(sim.ids().peek_next() + 1_000_000 + n).expect("non-zero"),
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
        issue: IssueKind::Overruled,
        meets_day: now.day_index(),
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
        let_go: Default::default(),
    };
    let mut amend = blank(1, amend_policy, three[0].0);
    amend.body = Some(gathering);
    let mut stubble = blank(2, stubble_policy, three[1].0);
    stubble.status = LawStatus::InForce;
    stubble.issue = IssueKind::FoodShort;
    stubble.decided = Some(now);
    stubble.outcome = Some(Outcome::Passed);
    let (amend_id, stubble_id) = (amend.id, stubble.id);
    // Every household stands to gain by the amendment, so the councillors who come back it.
    let mut stakes: Vec<(PermanentId, f32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.id, 5.0))
        .collect();
    stakes.sort_by_key(|s| s.0);
    let (by, accused) = (adults[3], adults[4]);
    let pop = sim.people_mut_for_tests();
    let case_id = pop.order.cases.last().map_or(1, |c| c.id + 1);
    pop.order.cases.push(Case {
        id: case_id,
        incident: 0,
        settlement,
        law: stubble_id,
        accuser: by.1,
        by: by.0,
        accused: accused.0,
        accused_household: accused.1,
        kcal: 0.0,
        leads: vec![by.0],
        opened: now.day_index(),
        stage: CaseStage::Open,
        heard: None,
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
    let p = &mut pop.polities[pi];
    p.body = council;
    p.versions.push(CustomVersion {
        body: council,
        since: now,
        law: None,
        seized_by: Some(three[0].0),
    });
    p.seated = three
        .iter()
        .enumerate()
        .map(|(k, &(holder, _))| civ_agents::seats::Seat {
            seat: k as u8,
            holder,
            since: now.day_index(),
            until: now.day_index() + 360,
            election: 1,
        })
        .collect();
    p.laws.retain(|l| l.kind != PolicyKind::Plan);
    p.laws.push(amend);
    p.laws.push(stubble);
    // The council's gathering tonight: those of its three members who came, and they alone could.
    p.gathering = Some(civ_agents::polity::Gathering {
        law: Some(amend_id),
        day: now.day_index(),
        stakes,
        present: three.iter().take(came).map(|m| m.0).collect(),
        cases: vec![case_id],
    });
    sim.with_ctx_for_tests(|pop, ctx| pop.decide_gathering_for_tests(ctx, pi));
    (sim, pi, amend_id, case_id, gathering)
}
