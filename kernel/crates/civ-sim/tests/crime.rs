//! Taking (ADR-0015; plan §7 M4b slice AA): a well-fed village takes nothing; where some
//! households are out of food and nobody can spare any, those whose objection lets them weigh it
//! may take, and nobody above the moral filter does; goods stay accounted for; what people
//! believe traces to those who saw; and all of it saves and loads exactly.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Channel;
use civ_agents::crime::{Obligation, Outcome, Owed, Source, Standing};
use civ_agents::params::GoodUse;
use civ_agents::population;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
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
            name: "Order".to_owned(),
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
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "order").expect("saves");
    let mut loaded = persist::load(&saved.path, content).expect("loads");
    let same = |a: &Sim, b: &Sim| {
        let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    // Who is kept from work is not saved, but read again from the blows that are.
    let (kept, read) = (&sim.people().order, &loaded.people().order);
    for h in kept.encounters.iter().flat_map(|e| &e.harms) {
        assert_eq!(kept.hurt_until(h.to), read.hurt_until(h.to), "{h:?}");
    }
    same(sim, &loaded);
    sim.advance_minutes(minutes).expect("advances");
    loaded.advance_minutes(minutes).expect("advances");
    same(sim, &loaded);
}

#[test]
fn a_well_fed_village_takes_nothing() {
    // A band carries food for eighteen months: in its first two months nobody is short.
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(60 * DAY).expect("advances");
    let order = &sim.people().order;
    assert!(
        order.incidents.is_empty(),
        "nobody short of food, nobody takes: {:?}",
        order.incidents
    );
}

/// A lean spell some households live through with nothing: half of them lose all their food, the
/// rest keep six days' worth, too little to spare (a test's shared shortage). In the households
/// with nothing, every other grown member can weigh taking (an objection of 0.3) and the others
/// cannot (0.95, above the filter). Returns those who could and those who could not.
fn lean_spell(sim: &mut Sim) -> (BTreeSet<PermanentId>, BTreeSet<PermanentId>) {
    let goods = sim.rules().catalog.goods.clone();
    let params = sim.rules().people.clone();
    let provisions = goods
        .iter()
        .position(|g| g.id == "core:good/provisions")
        .expect("provisions");
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    let mut ids: Vec<PermanentId> = pop.households.iter().map(|(_, h)| h.id).collect();
    ids.sort_unstable();
    let hungry: BTreeSet<PermanentId> = ids.iter().copied().step_by(2).collect();
    let (mut may, mut may_not) = (BTreeSet::new(), BTreeSet::new());
    for (_, h) in pop.households.iter_mut() {
        for (kg, g) in h.stores.iter_mut().zip(&goods) {
            if g.purpose == GoodUse::Food {
                *kg = 0.0;
            }
        }
        if !hungry.contains(&h.id) {
            let need = h.members.len() as f64 * params.household.daily_kcal_per_person;
            h.stores[provisions] = 6.0 * need / goods[provisions].kcal_per_kg;
        }
    }
    let mut hungry_members: Vec<PermanentId> = pop
        .households
        .iter()
        .filter(|(_, h)| hungry.contains(&h.id))
        .flat_map(|(_, h)| h.members.clone())
        .collect();
    hungry_members.sort_unstable();
    for (k, m) in hungry_members.into_iter().enumerate() {
        let Some(p) = pop.people.iter_mut().map(|(_, p)| p).find(|p| p.id == m) else {
            continue;
        };
        if p.age_years(now) < params.family.independent_age {
            continue;
        }
        if k % 2 == 0 {
            p.objection = 0.3;
            may.insert(m);
        } else {
            p.objection = 0.95;
            may_not.insert(m);
        }
    }
    (may, may_not)
}

#[test]
fn the_hungry_take_from_those_with_food_and_word_follows_what_was_seen() {
    let mut sim = world_with(content(), 4);
    sim.advance_minutes(3 * DAY).expect("advances");
    // The situation under test: a taker notices nobody about, so those about see them rather than
    // turn them back (with the content's attentive neighbours about 1 lean spell in 24 sees no
    // taking in 60 days). A member at home still turns them back.
    let content_crime = sim.rules().people.crime.clone();
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime
        .notice_chance = 0.0;
    let (may, may_not) = lean_spell(&mut sim);
    assert!(!may.is_empty() && !may_not.is_empty());
    let spell = sim.now().minutes();
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    // Most who go to take turn back: someone is home or about (guardianship, settled on
    // arrival). Live on until someone has taken, and a few days more for word to go round.
    let taken = |sim: &Sim| {
        sim.people()
            .order
            .incidents
            .iter()
            .any(|i| i.outcome == Outcome::Taken)
    };
    for _ in 0..12 {
        if taken(&sim) {
            break;
        }
        sim.advance_minutes(5 * DAY).expect("advances");
    }
    assert!(
        taken(&sim),
        "someone with nothing and an objection that lets them weigh it took food in 60 days: {:?}",
        sim.people().order.incidents
    );
    sim.advance_minutes(3 * DAY).expect("advances");
    let pop = sim.people();
    let order = &pop.order;
    assert!(
        order
            .incidents
            .iter()
            .filter(|i| i.outcome == Outcome::TurnedBack)
            .all(|i| i.seen_by.is_empty() && i.kcal == 0.0),
        "nobody sees a taker who turned back, and they carry nothing"
    );
    // The moral filter: nobody above it took, or went to take (research 04-09 §5.3).
    for i in &order.incidents {
        assert!(
            !may_not.contains(&i.actor),
            "{} is above the filter and went to take",
            i.actor
        );
        assert!(i.goods.is_empty() == (i.outcome != Outcome::Taken));
        // Where the taker's household stood by food among its neighbours (the dashboard's crime
        // row): a measure, never an input.
        assert!(
            i.food_days >= 0.0 && (0.0..=1.0).contains(&i.richer),
            "{} days of food, {} of the neighbours richer",
            i.food_days,
            i.richer
        );
    }
    // While the other half still had food, those who went to take came from the half with none.
    let early: Vec<f32> = order
        .incidents
        .iter()
        .filter(|i| i.at.minutes() < spell + 5 * DAY)
        .map(|i| i.richer)
        .collect();
    if !early.is_empty() {
        let mean = early.iter().map(|&r| f64::from(r)).sum::<f64>() / early.len() as f64;
        assert!(mean > 0.5, "takers' neighbours richer: {early:?}");
    }
    // Takings move goods and never make them (ADR-0015 §2).
    let goods = &sim.rules().catalog.goods;
    let gaps = population::unaccounted(
        goods.len(),
        (&held_before, &flows_before),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    // Every belief that names a taker traces to someone who saw it or to the taker themself
    // (ADR-0015 §1), and names the one who did it; a loss found without a witness names nobody.
    for b in &order.beliefs {
        let i = order.incident(b.incident).expect("its incident");
        match b.taker {
            Some(t) => {
                assert_eq!(t, i.actor, "a belief names someone who did not do it");
                let origin = b.origin.expect("an account has an origin");
                assert!(
                    origin == i.actor || i.seen_by.contains(&origin),
                    "{b:?} traces to nobody who saw it"
                );
                if matches!(b.source, Source::Saw | Source::Did) {
                    assert_eq!(origin, b.holder);
                }
                if b.source == Source::Did {
                    assert_eq!(b.holder, i.actor, "only the taker knows by doing");
                }
            }
            None => assert_eq!(b.source, Source::Noticed),
        }
    }
    // Every taking was found by the household taken from by the next midnight.
    let today = sim.now().day_index();
    for i in order
        .incidents
        .iter()
        .filter(|i| i.outcome == Outcome::Taken)
    {
        assert!(
            i.noticed || i.at.day_index() == today,
            "{} was never found",
            i.id
        );
    }
    a_debt_meant_to_be_paid_is_paid_from_what_can_be_spared(&mut sim);
    // A loaded world runs by the content's rules: so must this one, to go on alike.
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime = content_crime;
    saves_and_goes_on_alike(&mut sim, content(), 2 * DAY);
}

/// The paying of a demand (ADR-0015 §5), which the lean spell rarely reaches (a household that took
/// has nothing to spare): the household of the first taker still here owes the food back and has
/// said it will pay. Given a month's food just before a midnight (given earlier, it would go to
/// hungry neighbours who ask), it gives back what it owes from what it can spare at that midnight,
/// on its own channel, and every good stays accounted for.
fn a_debt_meant_to_be_paid_is_paid_from_what_can_be_spared(sim: &mut Sim) {
    let goods = sim.rules().catalog.goods.clone();
    let params = sim.rules().people.clone();
    let provisions = goods
        .iter()
        .position(|g| g.id == "core:good/provisions")
        .expect("provisions");
    let to_midnight = DAY - sim.now().minutes().rem_euclid(DAY);
    sim.advance_minutes(to_midnight - 10).expect("advances");
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let Some((incident, debtor, beneficiary, kcal)) = pop
        .order
        .incidents
        .iter()
        .filter(|i| i.outcome == Outcome::Taken)
        .filter_map(|i| {
            let debtor = pop.person(i.actor)?.household;
            (pop.household(debtor).is_some() && pop.household(i.target).is_some())
                .then_some((i.id, debtor, i.target, i.kcal))
        })
        .next()
    else {
        panic!("a taker and the household they took from are still here");
    };
    let id = pop.order.obligations.last().map_or(1, |o| o.id + 1);
    pop.order.obligations.push(Obligation {
        id,
        incident,
        kind: Owed::Demanded,
        case: None,
        debtor,
        beneficiary,
        kcal,
        paid_kcal: 0.0,
        made: day,
        due: day + 30,
        standing: Standing::Open,
        answer: Some((true, 0.0)),
    });
    for (_, h) in pop.households.iter_mut() {
        if h.id == debtor {
            let need = h.members.len() as f64 * params.household.daily_kcal_per_person;
            h.stores[provisions] += 30.0 * need / goods[provisions].kcal_per_kg;
        }
    }
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    let moved_before = sim.people().transfers.get(Channel::Restitution, provisions);
    sim.advance_minutes(20).expect("advances");
    let pop = sim.people();
    let o = pop
        .order
        .obligations
        .iter()
        .find(|o| o.id == id)
        .expect("the obligation");
    assert_eq!(o.standing, Standing::Met, "{o:?}");
    assert!((o.paid_kcal - o.kcal).abs() <= 1.0 + 1e-3 * o.kcal, "{o:?}");
    assert!(pop.transfers.get(Channel::Restitution, provisions) > moved_before);
    let gaps = population::unaccounted(
        goods.len(),
        (&held_before, &flows_before),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::Restitution
                && e.name.contains("gave back")),
        "the chronicle tells it"
    );
}

/// Puts a law of kind `kind` in force at the first polity, as a gathering would have passed it,
/// known to every adult there: for a law against taking, with the template's harshest bundle (it
/// exiles); for an office, naming the first adult by id; for a curfew, the template's first hours. Returns the polity's id and the law's.
fn a_law(sim: &mut Sim, kind: civ_agents::polity::PolicyKind) -> (PermanentId, PermanentId) {
    use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome as Decided};
    let policies = &sim.rules().catalog.policies;
    let policy = policies
        .iter()
        .position(|d| d.kind == kind)
        .expect("the core content has the template");
    let sanction = policies[policy].bundles.last().copied().unwrap_or_default();
    let hours = policies[policy].hours.first().copied().unwrap_or((0, 0));
    let id = sim.allocate_id_for_tests();
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people_mut_for_tests();
    let settlement = pop.polities[0].settlement;
    let mut adults: Vec<PermanentId> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(settlement))
        .flat_map(|(_, h)| h.members.clone())
        .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
        .collect();
    adults.sort_unstable();
    let office = matches!(
        kind,
        civ_agents::polity::PolicyKind::KeepStore | civ_agents::polity::PolicyKind::KeepWatch
    );
    let mut law = Law {
        id,
        policy: policy as u16,
        kind,
        levy_share: 0.0,
        holder: office.then_some(adults[0]),
        relief_days: 0.0,
        sanction,
        hours,
        status: LawStatus::InForce,
        sponsor: adults[0],
        proposed: now,
        issue: IssueKind::Takings,
        meets_day: now.day_index(),
        decided: Some(now),
        outcome: Some(Decided::Passed),
        eligible: adults.len() as u32,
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
    for &a in &adults {
        law.learn(a, now.day_index());
    }
    pop.polities[0].laws.push(law);
    (pop.polities[0].id, id)
}

#[test]
fn a_watch_walks_its_rounds_at_night_within_the_nights_limit() {
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 7);
    sim.advance_minutes(3 * DAY).expect("advances");
    let (_, law) = a_law(&mut sim, PolicyKind::KeepWatch);
    let nights = 6;
    sim.advance_minutes(nights * DAY).expect("advances");
    let p = &sim.people().polities[0];
    let l = p.laws.iter().find(|l| l.id == law).expect("the law");
    let w = &l.watch;
    let rounds_per_night = sim.rules().people.crime.rounds_per_night;
    assert!(
        w.rounds > 0,
        "the watch walked no round in {nights} nights: {w:?}"
    );
    assert!(
        w.rounds <= rounds_per_night * (nights as u32 + 1),
        "more rounds than nights allow: {w:?}"
    );
    assert!(u32::from(w.tonight) <= rounds_per_night);
    // A round's stands take the activity's minutes each, and the watch counts them.
    let stand = sim
        .rules()
        .catalog
        .activities
        .iter()
        .find(|a| a.behavior == civ_agents::Behavior::Watch)
        .expect("the activity")
        .min_minutes;
    assert!(w.minutes >= f64::from(stand), "{w:?}");
    assert_eq!(p.watcher().map(|(h, _)| h), l.holder);
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

#[test]
fn under_a_law_against_taking_cases_are_brought_heard_and_their_findings_owed() {
    use civ_agents::crime::{CaseStage, Choice};
    use civ_agents::polity::Stance;
    let mut sim = world_with(content(), 6);
    sim.advance_minutes(3 * DAY).expect("advances");
    // The situation under test, not the tuning's balance: nobody is a capable guardian and a
    // taker notices nobody, so a taking succeeds and whoever is about sees it; and a household
    // that learns who took from it brings a case rather than letting it go or demanding the food
    // back.
    let content_crime = sim.rules().people.crime.clone();
    {
        let crime = &mut sim
            .rules_mut_for_tests()
            .expect("rules not yet shared")
            .people
            .crime;
        crime.guardian_age = 200.0;
        crime.notice_chance = 0.0;
        crime.report_cost = -20.0;
        crime.demand_base = -20.0;
    }
    let (polity, _) = a_law(&mut sim, civ_agents::polity::PolicyKind::AgainstTaking);
    let (may, _) = lean_spell(&mut sim);
    assert!(!may.is_empty());
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    let heard = |sim: &Sim| {
        sim.people()
            .order
            .cases
            .iter()
            .any(|c| c.stage != CaseStage::Open)
    };
    for _ in 0..12 {
        if heard(&sim) {
            break;
        }
        sim.advance_minutes(5 * DAY).expect("advances");
    }
    // A few days more for what a finding imposes to be answered and paid.
    sim.advance_minutes(3 * DAY).expect("advances");
    let pop = sim.people();
    let order = &pop.order;
    assert!(
        heard(&sim),
        "a case was heard within 60 days: {:?}",
        order.cases
    );
    assert!(
        order
            .responses
            .iter()
            .any(|r| r.choice == Choice::Report && r.report_points.is_some())
    );
    for c in &order.cases {
        // What the gathering was told traces to what happened: the household taken from
        // accuses the one who took, on the word of those who saw (ADR-0015 §1, §4).
        let i = order.incident(c.incident).expect("its incident");
        assert_eq!(c.accuser, i.target, "{c:?}");
        assert_eq!(c.accused, i.actor, "{c:?}");
        assert!(!c.leads.is_empty(), "a case with no account: {c:?}");
        assert!(c.leads.iter().all(|w| i.seen_by.contains(w)), "{c:?}");
        if c.stage == CaseStage::Open {
            continue;
        }
        assert!(c.heard.is_some());
        assert!(c.stances.windows(2).all(|w| w[0].person < w[1].person));
        for r in &c.stances {
            if r.person == c.by {
                assert_eq!(r.stance, Stance::Support);
            }
            if r.person == c.accused {
                assert_eq!(r.stance, Stance::Oppose);
            }
        }
        let owed: Vec<_> = order
            .obligations
            .iter()
            .filter(|o| o.case == Some(c.id))
            .collect();
        if c.stage == CaseStage::Found {
            // The harshest bundle exiles: the one found to have taken has left the valley, a
            // migration on their record, not a disappearance (ADR-0015 §5).
            assert!(c.exiled, "{c:?}");
            assert!(
                pop.person(c.accused).is_none(),
                "{} is still here",
                c.accused
            );
            let record = pop.records.get(&c.accused).expect("a record");
            assert!(record.left.is_some() && record.died.is_none(), "{record:?}");
            // The bundle: restitution if anything is still owed, compensation, and a fine to the
            // polity's store; all owed by the accused's household.
            assert!(
                owed.iter().any(|o| o.kind == Owed::Compensation),
                "{owed:?}"
            );
            assert!(
                owed.iter()
                    .any(|o| o.kind == Owed::Fine && o.beneficiary == polity),
                "{owed:?}"
            );
            assert!(
                owed.iter()
                    .all(|o| o.kind == Owed::Fine || o.beneficiary == c.accuser)
            );
            // What a finding imposes is answered once, whole.
            let answers: BTreeSet<_> = owed.iter().filter_map(|o| o.answer.map(|a| a.0)).collect();
            assert!(answers.len() <= 1, "{owed:?}");
        } else {
            assert!(
                owed.is_empty(),
                "nothing is owed without a finding: {owed:?}"
            );
        }
    }
    // Cases move goods only as obligations are paid, and never make them (ADR-0015 §5).
    let goods = &sim.rules().catalog.goods;
    let gaps = population::unaccounted(
        goods.len(),
        (&held_before, &flows_before),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    let told = |k: civ_agents::ChronicleKind| pop.chronicle.iter().any(|e| e.kind == k);
    assert!(told(civ_agents::ChronicleKind::CaseBrought));
    assert!(told(civ_agents::ChronicleKind::CaseHeard));
    // The incidents list every taking, and a heard case's page tells its steps through the
    // gathering's decision (wire 1.64, M6a slice BB).
    {
        use civ_schema::{flatbuffers, wire};
        use civ_sim::frames::incidents::{self, TAKING};
        let bytes = incidents::incidents_response(&sim, None, TAKING, None, 200);
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let list = response.body_as_incidents().expect("incidents");
        let total = list
            .totals()
            .expect("totals")
            .iter()
            .find(|t| t.kind() == TAKING)
            .expect("takings counted");
        assert_eq!(total.all() as usize, order.incidents.len());
        assert!(total.polity() as usize >= 1 && total.polity() as usize <= order.cases.len());
        assert_eq!(
            list.rows().map(|r| r.len()),
            Some(order.incidents.len().min(200))
        );
        let c = order
            .cases
            .iter()
            .find(|c| c.stage != CaseStage::Open)
            .expect("a heard case");
        let bytes = incidents::incident_response(&sim, TAKING, c.incident).expect("a page");
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let info = response.body_as_incident_info().expect("a page");
        let steps: Vec<(&str, u8)> = info
            .steps()
            .expect("steps")
            .iter()
            .map(|s| (s.label().unwrap_or_default(), s.state()))
            .collect();
        assert_eq!(steps[0], ("Went to take", 0));
        assert_eq!(steps[1], ("Seen", 0));
        assert_eq!(steps[5], ("Before the gathering", 0));
        assert_eq!(steps[6], ("Decided", 0));
        let row = info.row().expect("its row");
        assert!(
            row.polity()
                .is_some_and(|p| p.contains(" brought it before the gathering on the word of ")),
            "{:?}",
            row.polity()
        );
        assert!(
            row.happened().is_some_and(|h| h.contains("; seen by ")),
            "{:?}",
            row.happened()
        );
        // Each taking the chronicle tells links to its incident, where it happened (wire 1.65).
        let bytes = civ_sim::frames::people::chronicle_response(&sim, 0, 256);
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let entries = response
            .body_as_chronicle()
            .and_then(|c| c.entries())
            .expect("entries");
        let told: Vec<_> = pop
            .chronicle
            .iter()
            .take(256)
            .filter(|e| e.kind == civ_agents::ChronicleKind::Taking)
            .collect();
        assert!(!told.is_empty());
        for e in told {
            let entry = entries
                .iter()
                .find(|x| x.seq() == e.seq)
                .expect("the entry");
            assert_eq!(entry.incident_kind(), TAKING, "{}", e.name);
            let i = order.incident(entry.incident()).expect("its incident");
            assert_eq!((i.actor, i.at), (e.people[0], e.at));
            assert!(entry.at().is_some());
        }
    }
    // A loaded world runs by the content's rules: so must this one, to go on alike.
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime = content_crime;
    saves_and_goes_on_alike(&mut sim, content(), 2 * DAY);
}

#[test]
fn a_watcher_chooses_once_what_to_do_with_a_taking_they_saw() {
    use civ_agents::crime::Kept;
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 8);
    sim.advance_minutes(3 * DAY).expect("advances");
    // The situation under test: takings succeed and whoever is about sees them, and the watcher's
    // rounds pass every home, so the watcher sees some.
    let content_crime = sim.rules().people.crime.clone();
    {
        let crime = &mut sim
            .rules_mut_for_tests()
            .expect("rules not yet shared")
            .people
            .crime;
        crime.guardian_age = 200.0;
        crime.notice_chance = 0.0;
        crime.round_stops = 1000;
    }
    let (_, watch) = a_law(&mut sim, PolicyKind::KeepWatch);
    let (_, _) = a_law(&mut sim, PolicyKind::AgainstTaking);
    let officer = sim.people().polities[0]
        .watcher()
        .map(|(h, _)| h)
        .expect("the watcher");
    lean_spell(&mut sim);
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    for _ in 0..12 {
        if !sim.people().order.sightings.is_empty() {
            break;
        }
        sim.advance_minutes(5 * DAY).expect("advances");
    }
    sim.advance_minutes(2 * DAY).expect("advances");
    let pop = sim.people();
    let order = &pop.order;
    assert!(
        !order.sightings.is_empty(),
        "the watcher saw no taking in 60 days"
    );
    let watchers: Vec<PermanentId> = pop.polities[0]
        .laws
        .iter()
        .filter(|l| {
            l.kind == PolicyKind::KeepWatch
                && l.outcome == Some(civ_agents::polity::Outcome::Passed)
        })
        .filter_map(|l| l.holder)
        .collect();
    let mut seen = BTreeSet::new();
    for s in &order.sightings {
        // Once each, by one who keeps the watch (the first, or a further watcher the village
        // named while takings went on: M4c slice AI), of a taking they did see.
        assert!(seen.insert((s.officer, s.incident)), "{s:?} chosen twice");
        assert!(
            s.officer == officer || watchers.contains(&s.officer),
            "{s:?} by one who never kept the watch"
        );
        let i = order.incident(s.incident).expect("its incident");
        assert!(i.seen_by.contains(&s.officer));
        match s.kept {
            // Kept quiet: nobody learnt it from them.
            Kept::LookedAway | Kept::Paid => assert!(
                !order
                    .beliefs
                    .iter()
                    .any(|b| b.incident == s.incident && b.from == Some(s.officer)),
                "{s:?} was told"
            ),
            Kept::Reported | Kept::Refused => assert!(
                order.cases.iter().any(|c| c.incident == s.incident),
                "{s:?} brought no case"
            ),
            Kept::Told => panic!("a law against taking was in force: {s:?}"),
        }
        assert_eq!(s.kept == Kept::Paid, s.kcal > 0.0, "{s:?}");
    }
    // The watch counts the cases it brought: each the officer brought of a taking they saw, on
    // whichever watch law they held then, except one their own household had brought already as
    // the household taken from (which world this is depends on the run's identity).
    let officer_household = pop
        .people
        .iter()
        .find(|(_, p)| p.id == officer)
        .map(|(_, p)| p.household);
    let mut brought = 0u32;
    let mut own = 0u32;
    for s in order
        .sightings
        .iter()
        .filter(|s| s.officer == officer && matches!(s.kept, Kept::Reported | Kept::Refused))
    {
        if let Some(c) = order
            .cases
            .iter()
            .find(|c| c.incident == s.incident && c.by == officer)
        {
            brought += 1;
            if Some(c.accuser) == officer_household {
                own += 1;
            }
        }
    }
    assert!(
        pop.polities[0].laws.iter().any(|l| l.id == watch),
        "the watch"
    );
    let counted: u32 = pop.polities[0]
        .laws
        .iter()
        .filter(|l| l.kind == PolicyKind::KeepWatch && l.holder == Some(officer))
        .map(|l| l.watch.cases)
        .sum();
    assert!(
        brought - own <= counted && counted <= brought,
        "the watch counted {counted} of {brought} cases its officer brought ({own} for their own \
         household)"
    );
    let goods = &sim.rules().catalog.goods;
    let gaps = population::unaccounted(
        goods.len(),
        (&held_before, &flows_before),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime = content_crime;
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

#[test]
fn one_named_to_the_watch_after_telling_of_a_taking_makes_no_watcher_s_choice_about_it() {
    // A witness who told those taken from as anyone would, and whom the village named to the
    // watch afterwards, chooses nothing more about that taking (a further watcher named while
    // takings went on was found looking away from one they had already told of).
    use civ_agents::crime::{Belief, Incident, Outcome as Taken, Source};
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 3);
    sim.advance_minutes(DAY).expect("advances");
    let now = sim.now();
    let homes: Vec<(PermanentId, Vec<PermanentId>, (f32, f32))> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| (h.id, h.members.clone(), h.home))
        .collect();
    assert!(homes.len() >= 3, "three households");
    let (taker_hh, taker) = (homes[0].0, homes[0].1[0]);
    let (target, told, place) = (homes[1].0, homes[1].1[0], homes[1].2);
    let witness = homes[2].1[0];
    let id = {
        let order = &mut sim.people_mut_for_tests().order;
        let id = order.incidents.last().map_or(1, |i| i.id + 1);
        order.incidents.push(Incident {
            id,
            at: now,
            actor: taker,
            actor_household: taker_hh,
            target,
            place,
            outcome: Taken::Taken,
            goods: Vec::new(),
            kcal: 0.0,
            seen_by: vec![witness],
            noticed: false,
            food_days: f32::NAN,
            richer: f32::NAN,
            across: None,
        });
        let day = now.day_index();
        order.learn(Belief {
            holder: witness,
            incident: id,
            taker: Some(taker),
            source: Source::Saw,
            from: None,
            origin: Some(witness),
            day,
        });
        order.learn(Belief {
            holder: told,
            incident: id,
            taker: Some(taker),
            source: Source::Told,
            from: Some(witness),
            origin: Some(witness),
            day,
        });
        id
    };
    // Then the village names them to the watch.
    a_law(&mut sim, PolicyKind::KeepWatch);
    sim.people_mut_for_tests().polities[0]
        .laws
        .iter_mut()
        .find(|l| l.kind == PolicyKind::KeepWatch)
        .expect("the law")
        .holder = Some(witness);
    sim.advance_minutes(2 * DAY).expect("advances");
    let order = &sim.people().order;
    assert!(
        order.sighting(witness, id).is_none(),
        "{:?}",
        order.sighting(witness, id)
    );
}

#[test]
fn a_watcher_without_objection_asks_to_be_paid_and_the_payment_moves_on_its_channel() {
    use civ_agents::crime::Kept;
    use civ_agents::polity::PolicyKind;
    // A world where the watcher comes on takings on its rounds (on generator 2's seed 9 every
    // taking of the sixty days was seen by others, none by the watcher).
    let mut sim = world_with(content(), 1);
    sim.advance_minutes(3 * DAY).expect("advances");
    // The situation under test: takings succeed and are seen, the watcher passes every home, the
    // watcher is one who would ask (no objection to taking, no sense of being found out, no pull
    // to report), and a taker's household can pay (test values).
    let content_crime = sim.rules().people.crime.clone();
    {
        let crime = &mut sim
            .rules_mut_for_tests()
            .expect("rules not yet shared")
            .people
            .crime;
        crime.guardian_age = 200.0;
        crime.notice_chance = 0.0;
        crime.round_stops = 1000;
        crime.w_watch_report = -20.0;
        // A household that took can pay from whatever it holds (a taker's household rarely has
        // food to spare beyond three days' need).
        crime.keep_days = 0.0;
        // Hearing of takings raises anyone's sense that takers are seen; here being found out
        // costs the watcher nothing. And they walk most of the night.
        crime.w_seen = 0.0;
        crime.w_watch = 30.0;
        crime.rounds_per_night = 12;
    }
    let (_, _) = a_law(&mut sim, PolicyKind::KeepWatch);
    let (_, against) = a_law(&mut sim, PolicyKind::AgainstTaking);
    if let Some(l) = sim.people_mut_for_tests().polities[0]
        .laws
        .iter_mut()
        .find(|l| l.id == against)
    {
        l.sanction.exile = false;
    }
    let officer = sim.people().polities[0]
        .watcher()
        .map(|(h, _)| h)
        .expect("the watcher");
    lean_spell(&mut sim);
    // The watcher's household has food. With no objection the watcher may still take once it is
    // given away to neighbours who ask; the law here does not exile, so a finding leaves them on
    // watch.
    let goods = sim.rules().catalog.goods.clone();
    let need = sim.rules().people.household.daily_kcal_per_person;
    let provisions = goods
        .iter()
        .position(|g| g.id == "core:good/provisions")
        .expect("provisions");
    let pop = sim.people_mut_for_tests();
    let home = pop.person(officer).map(|p| p.household).expect("a home");
    for (_, h) in pop.households.iter_mut() {
        let days = if h.id == home {
            60.0
        } else if h.stores[provisions] <= 0.0 {
            // Short, and so may take, but with something a watcher could be paid from.
            4.0
        } else {
            0.0
        };
        h.stores[provisions] +=
            days * need * h.members.len() as f64 / goods[provisions].kcal_per_kg;
    }
    for (_, p) in pop.people.iter_mut() {
        if p.id == officer {
            p.objection = 0.0;
            p.risk_seen = 0.0;
        }
    }
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    let bribes = |sim: &Sim| {
        (0..goods.len())
            .map(|g| sim.people().transfers.get(civ_agents::Channel::Bribe, g))
            .sum::<f64>()
    };
    let asked = |sim: &Sim| {
        sim.people()
            .order
            .sightings
            .iter()
            .any(|s| matches!(s.kept, Kept::Paid | Kept::Refused))
    };
    // Short households are kept at two days' food (the core keeps five): short enough to take,
    // and with something to pay a watcher from. The food given in is counted as given.
    let mut given = vec![0.0; goods.len()];
    for _ in 0..30 {
        if asked(&sim) {
            break;
        }
        let pop = sim.people_mut_for_tests();
        for (_, h) in pop.households.iter_mut() {
            let want = 2.0 * need * h.members.len() as f64 / goods[provisions].kcal_per_kg;
            if h.id != home && h.stores[provisions] < want {
                given[provisions] += want - h.stores[provisions];
                h.stores[provisions] = want;
            }
        }
        sim.advance_minutes(2 * DAY).expect("advances");
    }
    let pop = sim.people();
    let order = &pop.order;
    assert!(
        asked(&sim),
        "the watcher never asked: {:?}",
        order.sightings
    );
    let paid: f64 = order
        .sightings
        .iter()
        .filter(|s| s.kept == Kept::Paid)
        .map(|s| f64::from(s.kcal))
        .sum();
    // What was paid moved on the `bribe` channel, from the takers' households to the watcher's,
    // and nothing was made.
    let moved: f64 = (0..goods.len())
        .map(|g| pop.transfers.get(civ_agents::Channel::Bribe, g) * goods[g].kcal_per_kg)
        .sum();
    assert!(
        (moved - paid).abs() <= 1.0 + 1e-3 * paid,
        "{moved} moved, {paid} paid"
    );
    assert_eq!(bribes(&sim) > 0.0, paid > 0.0);
    for s in order.sightings.iter().filter(|s| s.kept == Kept::Refused) {
        assert!(
            order
                .cases
                .iter()
                .any(|c| c.incident == s.incident && c.by == officer)
        );
    }
    // Goods are conserved: what the test gave in is all that was made.
    let held: Vec<f64> = held_before.iter().zip(&given).map(|(h, g)| h + g).collect();
    let gaps = population::unaccounted(
        goods.len(),
        (&held, &flows_before),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime = content_crime;
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

/// People away from their homes' plots (20 m) at each third of an hour of `nights` days' curfew
/// hours, `hours`, counted together, as `sim` lives them.
fn away_in_hours(sim: &mut Sim, days: i64, hours: (u8, u8)) -> u32 {
    let mut away = 0;
    for _ in 0..days {
        // The next time the hours begin, and when they end.
        let mut from = sim.now().day_index() * DAY + i64::from(hours.0) * 60;
        if from < sim.now().minutes() {
            from += DAY;
        }
        let long = (i64::from(hours.1) - i64::from(hours.0)).rem_euclid(24) * 60;
        let to = from + long;
        sim.advance_minutes(from - sim.now().minutes())
            .expect("advances");
        while sim.now().minutes() < to {
            let t = sim.now().minutes() as f64;
            let pop = sim.people();
            away += pop
                .people
                .iter()
                .filter(|(_, p)| {
                    pop.household(p.household).is_some_and(|h| {
                        let at = p.position_at(t);
                        (at.0 - h.home.0).hypot(at.1 - h.home.1) > 20.0
                    })
                })
                .count() as u32;
            sim.advance_minutes(20).expect("advances");
        }
    }
    away
}

/// A curfew (M4b slice AD): in its hours, a village whose people know of it has fewer of them away
/// from home than the same village without it; those who go out anyway break it, and the law
/// keeps count; and it saves and loads exactly. In the template's night hours nearly everyone is
/// asleep at home already, so to see whether keeping it weighs with people, this curfew runs
/// through the working day, when most of what they do takes them away.
#[test]
fn under_a_curfew_fewer_are_away_in_its_hours_and_breaches_are_counted() {
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 5);
    sim.advance_minutes(2 * DAY).expect("advances");
    // The same village twice: one under a curfew, one not.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "free").expect("saves");
    let mut free = persist::load(&saved.path, content()).expect("loads");
    let (_, law) = a_law(&mut sim, PolicyKind::Curfew);
    let hours = (9, 17);
    let l = sim.people_mut_for_tests().polities[0]
        .laws
        .iter_mut()
        .find(|l| l.id == law)
        .expect("the law");
    assert_ne!(l.hours, (0, 0), "the template sets hours");
    l.hours = hours;
    let nights = 3;
    let without = away_in_hours(&mut free, nights, hours);
    let with = away_in_hours(&mut sim, nights, hours);
    assert!(
        without > 0,
        "somebody is out in those hours without a curfew, or this test shows nothing"
    );
    assert!(
        with < without,
        "a curfew everyone knows keeps some in: {with} away under it, {without} without"
    );
    let l = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("the law");
    // Everyone grown knows it: only children, who do not, break it unknowing.
    eprintln!(
        "curfew {hours:?}: {with} away under it, {without} without; broken {} knowing, {} not",
        l.compliance.broken, l.compliance.broken_unaware
    );
    assert!(
        with == 0 || l.compliance.broken + l.compliance.broken_unaware > 0,
        "those who went out are counted: {:?}",
        l.compliance
    );
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

#[test]
fn a_watch_of_several_each_walk_their_own_rounds() {
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 7);
    sim.advance_minutes(3 * DAY).expect("advances");
    let (_, first) = a_law(&mut sim, PolicyKind::KeepWatch);
    let (_, second) = a_law(&mut sim, PolicyKind::KeepWatch);
    // The second names another adult (M4c slice AI: a watch of several), its rounds starting past
    // the first's.
    let stops = sim.rules().people.crime.round_stops;
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people_mut_for_tests();
    let holder = pop.polities[0]
        .laws
        .iter()
        .find(|l| l.id == first)
        .and_then(|l| l.holder)
        .expect("a watcher");
    let other = pop
        .people
        .iter()
        .map(|(_, p)| p.id)
        .filter(|&p| p != holder)
        .find(|&p| pop.person(p).is_some_and(|q| q.age_years(now) >= grown))
        .expect("another adult");
    let l = pop.polities[0].law_mut(second).expect("the law");
    l.holder = Some(other);
    l.watch.next = stops;
    sim.advance_minutes(6 * DAY).expect("advances");
    let p = &sim.people().polities[0];
    let watchers: Vec<_> = p.watchers().map(|(h, l)| (h, l.watch.rounds)).collect();
    assert_eq!(watchers.len(), 2, "{watchers:?}");
    assert_ne!(watchers[0].0, watchers[1].0);
    for (h, rounds) in &watchers {
        assert!(*rounds > 0, "{h} walked no round: {watchers:?}");
    }
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

/// A village with a watch and a law against taking, in which the gathering found that one of a
/// household took from another and the household refused what the finding owed: the watcher's
/// norms held fully, the refusing household's not at all. Returns the watcher, the household owing
/// and the obligation's number.
fn a_refused_finding(sim: &mut Sim) -> (PermanentId, PermanentId, u32) {
    use civ_agents::crime::{Case, CaseStage, Incident, Obligation, Outcome as Ended};
    use civ_agents::polity::PolicyKind;
    let (_, _) = a_law(sim, PolicyKind::KeepWatch);
    let (_, against) = a_law(sim, PolicyKind::AgainstTaking);
    let grain = sim
        .rules()
        .catalog
        .good_index("core:good/grain")
        .expect("in core");
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people_mut_for_tests();
    let settlement = pop.polities[0].settlement;
    let watcher = pop.polities[0].watcher().map(|w| w.0).expect("a watcher");
    let own = pop.person(watcher).expect("here").household;
    let mut homes: Vec<(PermanentId, Vec<PermanentId>)> = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(settlement) && h.id != own)
        .map(|h| {
            let grown: Vec<PermanentId> = h
                .members
                .iter()
                .copied()
                .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
                .collect();
            (h.id, grown)
        })
        .filter(|(_, g)| !g.is_empty())
        .collect();
    homes.sort_by_key(|h| h.0);
    let (debtor, takers) = homes[0].clone();
    let (owed, accusers) = homes[1].clone();
    let day = now.day_index();
    let order = &mut pop.order;
    let incident = order.incidents.len() as u32 + 1;
    order.incidents.push(Incident {
        id: incident,
        at: now,
        actor: takers[0],
        actor_household: debtor,
        target: owed,
        place: (0.0, 0.0),
        outcome: Ended::Taken,
        goods: vec![(grain as u16, 8.0)],
        kcal: 26_000.0,
        seen_by: Vec::new(),
        noticed: true,
        food_days: f32::NAN,
        richer: f32::NAN,
        across: None,
    });
    let case = order.cases.len() as u32 + 1;
    order.cases.push(Case {
        id: case,
        incident,
        settlement,
        law: against,
        accuser: owed,
        by: accusers[0],
        accused: takers[0],
        accused_household: debtor,
        kcal: 26_000.0,
        leads: Vec::new(),
        opened: day,
        stage: CaseStage::Found,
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
    let id = order.obligations.iter().map(|o| o.id).max().unwrap_or(0) + 1;
    order.obligations.push(Obligation {
        id,
        incident,
        kind: civ_agents::crime::Owed::Restitution,
        case: Some(case),
        debtor,
        beneficiary: owed,
        kcal: 26_000.0,
        paid_kcal: 0.0,
        made: day,
        due: day + 30,
        standing: civ_agents::crime::Standing::Refused,
        answer: Some((false, -3.0)),
    });
    // The household owing holds plenty, so there is something to take.
    for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id == debtor) {
        x.stores.resize(grain + 1, 0.0);
        x.stores[grain] += 200.0;
    }
    for s in &mut pop.norms.states {
        let full = s.holder == watcher;
        s.endorse = if full { 1.0 } else { 0.0 };
        s.expect = if full { 1.0 } else { 0.0 };
    }
    (watcher, debtor, id)
}

#[test]
fn a_watcher_takes_what_a_refused_finding_owed_and_every_blow_is_recorded() {
    use civ_agents::crime::Met;
    let mut sim = world_with(content(), 7);
    sim.advance_minutes(3 * DAY).expect("advances");
    // The situation under test: whoever resists strikes, and the watcher takes it by force.
    let content_crime = sim.rules().people.crime.clone();
    {
        let crime = &mut sim
            .rules_mut_for_tests()
            .expect("rules not yet shared")
            .people
            .crime;
        crime.strike_threshold = [0.0, 0.0];
        crime.w_harm = 0.0;
        crime.kill_share = 0.0;
    }
    let (watcher, debtor, obligation) = a_refused_finding(&mut sim);
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    // At the watcher's monthly review, they go.
    for _ in 0..31 {
        sim.advance_minutes(DAY).expect("advances");
        if !sim.people().order.encounters.is_empty() {
            break;
        }
    }
    let pop = sim.people();
    let e = pop.order.encounters.first().expect("the watcher went");
    assert_eq!(
        (e.officer, e.household, e.obligation),
        (watcher, debtor, obligation)
    );
    // Each adult of the household met them, by their own choice.
    assert!(
        !e.met.is_empty() && e.met.windows(2).all(|w| w[0].0 < w[1].0),
        "{e:?}"
    );
    let struck: Vec<PermanentId> = e
        .met
        .iter()
        .filter(|m| m.1 == Met::Struck)
        .map(|m| m.0)
        .collect();
    assert!(e.resisted() && e.forced, "{e:?}");
    assert!(e.taken_kcal > 0.0, "{e:?}");
    // Each who struck struck the watcher, and the watcher struck back: every blow a record.
    assert_eq!(e.harms.len(), 2 * struck.len(), "{e:?}");
    for &s in &struck {
        assert!(e.harms.iter().any(|h| h.by == s && h.to == watcher));
        assert!(e.harms.iter().any(|h| h.by == watcher && h.to == s));
    }
    // A blow keeps the one struck from work.
    let day = sim.now().day_index();
    for h in &e.harms {
        assert!(!h.killed);
        assert!(pop.order.hurt_until(h.to).is_some_and(|d| d >= e.day));
    }
    // The finding's food moved where it said; nothing was made or lost.
    let ob = pop
        .order
        .obligations
        .iter()
        .find(|o| o.id == obligation)
        .expect("kept");
    assert!((ob.paid_kcal - e.taken_kcal).abs() < 1.0, "{ob:?} {e:?}");
    let goods = &sim.rules().catalog.goods;
    let gaps = population::unaccounted(
        goods.len(),
        (&held_before, &flows_before),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    // The household holds it against the watch (one grievance against the office, raised again
    // by each wrong); the chronicle names who did what to whom.
    let elder = e.met[0].0;
    assert!(
        pop.word.grievances_of(elder).any(|g| {
            matches!(g.blamed, civ_agents::word::Blamed::Office(_))
                && matches!(
                    g.wrong,
                    civ_agents::word::Wrong::Forced | civ_agents::word::Wrong::Struck
                )
        }),
        "{:?}",
        pop.word.grievances_of(elder).collect::<Vec<_>>()
    );
    let told = pop
        .chronicle
        .iter()
        .find(|c| c.kind == civ_agents::ChronicleKind::Encounter)
        .expect("the chronicle tells it");
    assert!(
        told.name.contains("who keeps the watch, came to"),
        "{}",
        told.name
    );
    if let Some(&s) = struck.first() {
        let blow = format!("{} struck {}", pop.name_of(s), pop.name_of(watcher));
        assert!(told.name.contains(&blow), "{}", told.name);
    }
    let _ = day;
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime = content_crime;
    saves_and_goes_on_alike(&mut sim, content(), 2 * DAY);
}

#[test]
fn a_blow_that_kills_is_a_death_by_violence_with_its_record() {
    let mut sim = world_with(content(), 7);
    sim.advance_minutes(3 * DAY).expect("advances");
    let content_crime = sim.rules().people.crime.clone();
    {
        let crime = &mut sim
            .rules_mut_for_tests()
            .expect("rules not yet shared")
            .people
            .crime;
        crime.strike_threshold = [0.0, 0.0];
        crime.w_harm = 0.0;
        crime.kill_share = 1.0;
    }
    let (_, _, _) = a_refused_finding(&mut sim);
    for _ in 0..31 {
        sim.advance_minutes(DAY).expect("advances");
        if !sim.people().order.encounters.is_empty() {
            break;
        }
    }
    let pop = sim.people();
    let e = pop.order.encounters.first().expect("the watcher went");
    assert!(!e.harms.is_empty(), "someone struck: {e:?}");
    for h in &e.harms {
        assert!(h.killed);
        let r = pop.records.get(&h.to).expect("a record");
        assert_eq!(
            r.died.map(|d| d.1),
            Some(civ_agents::Cause::Violence),
            "{r:?}"
        );
        assert!(pop.person(h.to).is_none(), "the dead are gone");
    }
    assert!(
        pop.chronicle
            .iter()
            .any(|c| c.kind == civ_agents::ChronicleKind::Encounter
                && c.name.contains("who died of it")),
        "the chronicle tells it"
    );
    sim.rules_mut_for_tests()
        .expect("rules not yet shared")
        .people
        .crime = content_crime;
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

/// Minutes of the well members of household `home` away from home, counted every 20 minutes in
/// `hours` over `days` days.
fn well_away(sim: &mut Sim, home: PermanentId, days: i64, hours: (u8, u8)) -> u32 {
    let mut away = 0;
    for _ in 0..days {
        let mut from = sim.now().day_index() * DAY + i64::from(hours.0) * 60;
        if from < sim.now().minutes() {
            from += DAY;
        }
        let to = from + (i64::from(hours.1) - i64::from(hours.0)) * 60;
        sim.advance_minutes(from - sim.now().minutes())
            .expect("advances");
        while sim.now().minutes() < to {
            let (t, day) = (sim.now().minutes() as f64, sim.now().day_index());
            let pop = sim.people();
            if let Some(x) = pop.household(home) {
                away += x
                    .members
                    .iter()
                    .filter(|&&m| !pop.sickness.ill(m, day))
                    .filter_map(|&m| pop.person(m))
                    .filter(|p| {
                        let at = p.position_at(t);
                        (at.0 - x.home.0).hypot(at.1 - x.home.1) > 20.0
                    })
                    .count() as u32;
            }
            sim.advance_minutes(20).expect("advances");
        }
    }
    away
}

/// Keeping the sick apart (M10c slice EE, first part): under the law, the well of a household
/// with someone ill of smallpox are away from home less in the working day than in the same
/// village without it; those who go out anyway break it, and the law keeps count; and it saves
/// and loads exactly.
#[test]
fn under_a_law_keeping_the_sick_apart_the_well_of_a_sick_home_stay_in() {
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 5);
    sim.advance_minutes(2 * DAY).expect("advances");
    // Someone of the largest household of the polity's settlement falls ill of smallpox.
    let pop = sim.people();
    let settlement = pop.polities[0].settlement;
    let x = pop
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| x.settlement == Some(settlement))
        .max_by_key(|x| (x.members.len(), std::cmp::Reverse(x.id)))
        .expect("a household");
    assert!(x.members.len() >= 2, "a household of two or more");
    let (home, sick) = (x.id, x.members[0]);
    sim.plague(sick, "core:disease/smallpox").expect("brought");
    for _ in 0..20 {
        if sim.people().sickness.ill(sick, sim.now().day_index()) {
            break;
        }
        sim.advance_minutes(DAY).expect("advances");
    }
    assert!(
        sim.people().sickness.ill(sick, sim.now().day_index()),
        "they fell ill"
    );
    // The same village twice: one under the law, one not.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "free").expect("saves");
    let mut free = persist::load(&saved.path, content()).expect("loads");
    let (_, law) = a_law(&mut sim, PolicyKind::KeepApart);
    let apart = sim.with_ctx_for_tests(|pop, ctx| pop.kept_apart_for_tests(ctx, home));
    assert!(apart, "their household is kept apart");
    let hours = (8, 18);
    let without = well_away(&mut free, home, 2, hours);
    let with = well_away(&mut sim, home, 2, hours);
    assert!(
        without > 0,
        "the well of the sick home go out without the law, or this test shows nothing"
    );
    assert!(
        with < without,
        "the law keeps some in: {with} away under it, {without} without"
    );
    let l = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("the law");
    eprintln!(
        "kept apart: {with} away under it, {without} without; broken {} knowing, {} not",
        l.compliance.broken, l.compliance.broken_unaware
    );
    assert!(
        with == 0 || l.compliance.broken + l.compliance.broken_unaware > 0,
        "those who went out are counted: {:?}",
        l.compliance
    );
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}

/// Clearing middens from the water (M10c slice EE, third part): under the law, which everyone
/// grown knows, a household whose home lies near an open well or a stream carries its heap to a
/// place at least the law's distance from every source within days, and the heap lies there,
/// washing toward the water from there; it saves and goes on alike.
#[test]
fn under_a_law_clearing_middens_households_near_the_water_carry_their_heaps_away() {
    use civ_agents::polity::PolicyKind;
    let mut sim = world_with(content(), 5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (_, law) = a_law(&mut sim, PolicyKind::ClearMiddens);
    let settlement = sim.people().polities[0].settlement;
    // The households near the water: those with a place to carry their heap to.
    let homes: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .collect();
    let near: Vec<(PermanentId, (f32, f32))> = homes
        .iter()
        .filter_map(|&h| {
            let (site, _) = sim.with_ctx_for_tests(|pop, ctx| pop.midden_for_tests(ctx, h));
            site.map(|s| (h, s))
        })
        .collect();
    assert!(
        !near.is_empty(),
        "some home lies near the water, or this test shows nothing"
    );
    sim.advance_minutes(4 * DAY).expect("advances");
    let carried: Vec<PermanentId> = near
        .iter()
        .filter(|&&(h, _)| {
            sim.people()
                .household(h)
                .is_some_and(|x| x.midden.carried >= 0)
        })
        .map(|&(h, _)| h)
        .collect();
    let l = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("the law");
    eprintln!(
        "{} of {} homes near the water carried their heaps; {} household-days broke it",
        carried.len(),
        near.len(),
        l.compliance.broken
    );
    assert!(
        !carried.is_empty(),
        "a household near the water carried its heap away"
    );
    for h in carried {
        let x = sim.people().household(h).expect("there");
        let (carried, site, home) = (x.midden.carried, x.midden.site, x.home);
        let (_, place) = sim.with_ctx_for_tests(|pop, ctx| pop.midden_for_tests(ctx, h));
        if sim.now().day_index() - carried <= 2 {
            assert_eq!(place, site, "a heap carried lately lies where it went");
            assert_ne!(place, home);
        }
    }
    saves_and_goes_on_alike(&mut sim, content(), DAY);
}
