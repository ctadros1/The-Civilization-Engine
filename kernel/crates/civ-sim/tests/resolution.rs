//! A resolution per settlement (M9a slice DF, ADR-0032 §1, §3): a settlement switched to
//! household resolution has its people parked at a midnight and lives its day then; the switch
//! changes nobody, no holding and no good the books do not account for; a save of such a world
//! lives on as if never saved once the setting is made again; and a settlement brought back takes
//! up its day.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::Receipt;
use civ_agents::person::{Flow, RECEIPTS_KEPT_DAYS};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::persist::{self, SECTION_META};
use civ_sim::{NewWorld, Sim};
use commons_persist::{SaveDir, SaveKind, SectionData};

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

/// Two founding groups on a river valley with a fixed identity, lived ten days to a midnight.
fn two_settlements() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Resolutions".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    sim.advance_to_midnight().expect("advances");
    sim
}

/// The second settlement's id.
fn second(sim: &Sim) -> PermanentId {
    sim.land().settlements[1].id
}

/// The people living in settlement `s`.
fn residents(sim: &Sim, s: PermanentId) -> Vec<PermanentId> {
    let people = sim.people();
    people
        .people
        .iter()
        .filter(|(_, p)| {
            people
                .household(p.household)
                .and_then(|x| x.settlement)
                .is_some_and(|x| x == s)
        })
        .map(|(_, p)| p.id)
        .collect()
}

fn save(sim: &mut Sim, dir: &Path, label: &str) -> PathBuf {
    let saves = SaveDir::create(dir, civ_schema::SAVE_EXTENSION).expect("save dir");
    persist::save(sim, &saves, SaveKind::Manual, label)
        .expect("saves")
        .path
}

fn load(path: &Path) -> Sim {
    persist::load(path, content()).expect("loads")
}

fn differing(a: &[SectionData], b: &[SectionData]) -> Vec<String> {
    if a.len() != b.len() {
        return vec![format!("{} sections against {}", a.len(), b.len())];
    }
    a.iter()
        .zip(b)
        .filter(|(x, y)| x.tag != SECTION_META && (x.tag != y.tag || x.bytes != y.bytes))
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

fn assert_same(what: &str, a: &Sim, b: &Sim) {
    let d = differing(&persist::encode_sections(a), &persist::encode_sections(b));
    assert!(d.is_empty(), "{what}: sections differ: {d:?}");
}

#[test]
fn a_switch_undone_before_it_takes_effect_changes_nothing() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let start = save(&mut sim, dir.path(), "start");
    let mut straight = load(&start);
    straight
        .advance_minutes(6 * MINUTES_PER_DAY)
        .expect("advances");
    // Set and undone at a midnight, then held and undone between midnights.
    let mut undone = load(&start);
    let s = second(&undone);
    undone.set_household_resolved([s]);
    undone.set_household_resolved([]);
    undone
        .advance_minutes(MINUTES_PER_DAY / 2)
        .expect("advances");
    undone.set_household_resolved([s]);
    undone.set_household_resolved([]);
    undone
        .advance_minutes(6 * MINUTES_PER_DAY - MINUTES_PER_DAY / 2)
        .expect("advances");
    assert!(undone.household_resolved().is_empty());
    assert_same("a switch undone", &straight, &undone);
}

#[test]
fn a_household_resolved_settlement_is_parked_and_lives_its_needs_at_midnight() {
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    // Held between midnights: nothing changes until the next one.
    sim.advance_minutes(MINUTES_PER_DAY / 3).expect("advances");
    sim.set_household_resolved([s]);
    assert!(sim.household_resolved().is_empty(), "held for midnight");
    sim.advance_to_midnight().expect("advances");
    assert_eq!(sim.household_resolved(), &BTreeSet::from([s]));
    let eaten = |sim: &Sim| {
        sim.people()
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(s))
            .map(|(_, x)| {
                (0..x.stores.len())
                    .map(|g| x.flows.get(Flow::Eaten, g).abs())
                    .sum::<f64>()
            })
            .sum::<f64>()
    };
    let before = eaten(&sim);
    sim.advance_minutes(3 * MINUTES_PER_DAY + 600)
        .expect("advances");
    assert!(sim.people().resolution_problems().is_empty());
    let parked = residents(&sim, s);
    assert!(!parked.is_empty());
    for id in &parked {
        let p = sim.people().person(*id).expect("lives");
        assert!(p.act.steps.is_empty(), "{} is parked", p.given);
        let home = sim.people().household(p.household).expect("household").home;
        assert_eq!(p.pos, home, "{} stands at home", p.given);
        assert!(p.trip.is_none());
    }
    assert!(
        eaten(&sim) > before,
        "they eat from their stores at midnight"
    );
    // The other settlement lives through the day as ever.
    assert!(residents(&sim, first).iter().all(|id| {
        !sim.people()
            .person(*id)
            .expect("lives")
            .act
            .steps
            .is_empty()
    }));
}

#[test]
fn parking_changes_nobody_no_holding_and_no_good_beyond_the_books() {
    let mut sim = two_settlements();
    // Mid-morning, when people are out with loads.
    sim.advance_minutes(10 * 60).expect("advances");
    let s = second(&sim);
    let before = (
        sim.people().switch_invariants(sim.land()),
        sim.people().goods_held(),
        sim.people().flows(),
    );
    sim.with_ctx_for_tests(|people, ctx| {
        people.set_household_resolved(BTreeSet::from([s]));
        people.park_resolved(ctx);
    });
    let after = (
        sim.people().switch_invariants(sim.land()),
        sim.people().goods_held(),
        sim.people().flows(),
    );
    assert_eq!(before.0, after.0, "nobody and no holding changed");
    let gaps = civ_agents::population::unaccounted(
        before.1.len().max(after.1.len()),
        (&before.1, &before.2),
        (&after.1, &after.2),
    );
    assert!(gaps.is_empty(), "the books balance: {gaps:?}");
    assert!(
        residents(&sim, s)
            .iter()
            .all(|id| sim.people().person(*id).expect("lives").carrying.kg == 0.0),
        "what they carried is banked"
    );
}

#[test]
fn a_save_of_a_household_resolved_world_lives_on_as_if_never_saved() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_minutes(3 * MINUTES_PER_DAY).expect("advances");
    let mid = save(&mut sim, dir.path(), "resolved");
    sim.advance_minutes(5 * MINUTES_PER_DAY).expect("advances");
    let mut resumed = load(&mid);
    assert!(resumed.household_resolved().is_empty(), "never saved");
    resumed.set_household_resolved([s]);
    resumed
        .advance_minutes(5 * MINUTES_PER_DAY)
        .expect("advances");
    assert_same("saved household-resolved and set again", &sim, &resumed);
}

#[test]
fn a_loaded_world_not_set_again_takes_up_its_day_at_once() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_minutes(2 * MINUTES_PER_DAY).expect("advances");
    let mid = save(&mut sim, dir.path(), "resolved");
    let mut loaded = load(&mid);
    loaded.advance_minutes(1).expect("advances");
    assert!(loaded.people().resolution_problems().is_empty());
    assert!(
        residents(&loaded, s).iter().all(|id| !loaded
            .people()
            .person(*id)
            .expect("lives")
            .act
            .steps
            .is_empty()),
        "everyone decided"
    );
}

#[test]
fn a_settlement_brought_back_takes_up_its_day() {
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_minutes(3 * MINUTES_PER_DAY).expect("advances");
    let at_home: Vec<_> = residents(&sim, s)
        .iter()
        .map(|id| sim.people().person(*id).expect("lives").pos)
        .collect();
    sim.set_household_resolved([]);
    sim.advance_minutes(MINUTES_PER_DAY + 13 * 60)
        .expect("advances");
    assert!(sim.household_resolved().is_empty());
    assert!(sim.people().resolution_problems().is_empty());
    let now: Vec<_> = residents(&sim, s)
        .iter()
        .map(|id| sim.people().person(*id).expect("lives").pos)
        .collect();
    assert_ne!(at_home, now, "they are about their day again");
}

#[test]
fn switching_back_and_forth_keeps_everyone_and_their_holdings() {
    // The kernel checks every switch itself with debug checks on (the suite's profile); here a
    // settlement is switched every few days and its people are all still there, each household
    // where it was.
    let mut sim = two_settlements();
    let s = second(&sim);
    let people_before = residents(&sim, s).len();
    for i in 0..6 {
        let set: Vec<_> = if i % 2 == 0 { vec![s] } else { Vec::new() };
        sim.set_household_resolved(set);
        sim.advance_minutes(2 * MINUTES_PER_DAY).expect("advances");
        assert!(sim.people().resolution_problems().is_empty(), "switch {i}");
    }
    let people_after = residents(&sim, s).len();
    assert!(
        people_after + 2 >= people_before,
        "nobody lost to a switch: {people_before} then {people_after}"
    );
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// Two founding groups of 120 on a river valley with a fixed identity, lived four days to a
/// midnight.
fn two_villages() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Receipts".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 120,
            neighbours: vec![120],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert_eq!(
        sim.land().settlements.len(),
        2,
        "{:?}",
        sim.founding_problem()
    );
    sim.advance_minutes(4 * MINUTES_PER_DAY).expect("advances");
    sim.advance_to_midnight().expect("advances");
    sim
}

/// The decision receipts person `id` keeps, oldest first.
fn receipts_of(sim: &Sim, id: PermanentId) -> Vec<Receipt> {
    let p = sim.people().person(id).expect("lives");
    p.receipts.iter().cloned().collect()
}

/// Those of `ids` who live, and in settlement `s`.
fn still_in(sim: &Sim, ids: &[PermanentId], s: PermanentId) -> Vec<PermanentId> {
    let there: BTreeSet<PermanentId> = residents(sim, s).into_iter().collect();
    ids.iter().copied().filter(|p| there.contains(p)).collect()
}

#[test]
fn decision_receipts_go_two_days_after_a_place_is_no_longer_lived_in_detail() {
    // L14: nobody lived by household makes a new receipt, so the old ones are let go; a place
    // lived in detail keeps its people's as it always did.
    let mut sim = two_villages();
    let (first, s) = (sim.land().settlements[0].id, second(&sim));
    let (near, away) = (residents(&sim, first), residents(&sim, s));
    assert!(near.len() + away.len() >= 200, "a few hundred people");
    let before: Vec<Vec<Receipt>> = near.iter().map(|&id| receipts_of(&sim, id)).collect();
    let left: Vec<Vec<Receipt>> = away.iter().map(|&id| receipts_of(&sim, id)).collect();
    let kept_from = sim
        .now()
        .plus_minutes(-(RECEIPTS_KEPT_DAYS - 1) * MINUTES_PER_DAY);
    assert!(
        left.iter().flatten().any(|r| r.at < kept_from),
        "some are old enough to go"
    );
    assert!(left.iter().flatten().any(|r| r.at >= kept_from));
    sim.set_household_resolved([s]);

    // The first midnight after: what is within the days kept is there still, the rest gone.
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert!(sim.people().held_detailed().is_empty(), "nothing holds it");
    for id in still_in(&sim, &away, s) {
        let had = &left[away.iter().position(|&x| x == id).expect("listed")];
        let recent: Vec<Receipt> = had.iter().filter(|r| r.at >= kept_from).cloned().collect();
        assert_eq!(receipts_of(&sim, id), recent, "person {}", id.get());
    }

    // Once those days are past, none; and none is made.
    sim.advance_minutes(RECEIPTS_KEPT_DAYS * MINUTES_PER_DAY)
        .expect("advances");
    assert!(sim.people().held_detailed().is_empty(), "nothing holds it");
    let there = still_in(&sim, &away, s);
    assert!(there.len() * 2 > away.len(), "most still live there");
    for id in there {
        assert!(
            receipts_of(&sim, id).is_empty(),
            "person {} keeps old ones",
            id.get()
        );
        let p = sim.people().person(id).expect("lives");
        assert_eq!(p.receipts.capacity(), 0, "and the room they took is let go");
    }
    for id in still_in(&sim, &near, first) {
        let had = before[near.iter().position(|&x| x == id).expect("listed")].len();
        assert!(
            receipts_of(&sim, id).len() >= had,
            "person {} lives in detail and lost some",
            id.get()
        );
    }
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn the_receipts_let_go_change_nobodys_life() {
    // L14: the same world beside one whose people of the place left had none of the receipts that
    // are to go; both live the same days.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_villages();
    let start = save(&mut sim, dir.path(), "receipts");
    let (mut with, mut without) = (load(&start), load(&start));
    let s = second(&with);
    let day_ago = without.now().plus_minutes(-MINUTES_PER_DAY);
    // Both begin with what is worked out forgotten, so that they differ in the receipts alone.
    let _ = with.people_mut_for_tests();
    let ids = residents(&without, s);
    let mut dropped = 0;
    let pop = without.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut() {
        if ids.contains(&p.id) {
            let had = p.receipts.len();
            p.forget_receipts(day_ago);
            dropped += had - p.receipts.len();
        }
    }
    assert!(dropped > 0, "nothing to tell the two apart by");
    for sim in [&mut with, &mut without] {
        sim.set_household_resolved([s]);
        sim.advance_minutes(4 * MINUTES_PER_DAY).expect("advances");
    }
    // But for the receipts themselves, which one who moved to the place lived in detail keeps.
    let mut d = differing(
        &persist::encode_sections(&with),
        &persist::encode_sections(&without),
    );
    d.retain(|section| !section.starts_with("receipts "));
    assert!(d.is_empty(), "a life read them: {d:?}");
}

#[test]
fn a_person_followed_keeps_their_receipts_through_a_skip() {
    // L14: whoever the observer follows is looked at, so nothing of theirs is let go, though the
    // skip lives their place by household like every other. Resolutions do not go by the focus
    // here, as in every world until the observer turns that on.
    let mut sim = two_villages();
    let s = second(&sim);
    let who = residents(&sim, s)
        .into_iter()
        .find(|&id| receipts_of(&sim, id).len() > 1)
        .expect("somebody who has chosen");
    sim.set_follow(Some(who));
    let restore = sim.begin_skip();
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert_eq!(sim.household_resolved().len(), 2, "both by household");
    let had = receipts_of(&sim, who);
    assert!(!had.is_empty());
    sim.advance_minutes((RECEIPTS_KEPT_DAYS + 1) * MINUTES_PER_DAY)
        .expect("advances");
    assert!(sim.people().held_detailed().is_empty(), "nothing holds one");
    assert_eq!(receipts_of(&sim, who), had);
    for (_, p) in sim.people().people.iter() {
        assert!(
            p.id == who || p.receipts.is_empty(),
            "person {} keeps old ones",
            p.id.get()
        );
    }
    // Followed no longer, theirs go at the next midnight as everyone's did.
    sim.set_follow(None);
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert!(receipts_of(&sim, who).is_empty());
    sim.end_skip(restore);
    assert!(sim.focus_policy().is_none());
}

/// Hours of work done on the fields of settlement `s`'s households, and how many they hold.
fn field_work(sim: &Sim, s: PermanentId) -> (f64, usize) {
    let people = sim.people();
    let ours = |h: PermanentId| {
        people
            .household(h)
            .and_then(|x| x.settlement)
            .is_some_and(|x| x == s)
    };
    let fields: Vec<_> = sim
        .land()
        .fields
        .iter()
        .filter(|f| ours(f.household))
        .collect();
    (
        fields
            .iter()
            .map(|f| f64::from(f.work_h) + f64::from(f.tended_h))
            .sum(),
        fields.len(),
    )
}

/// Ties held by residents of settlement `s`.
fn ties_of(sim: &Sim, s: PermanentId) -> usize {
    residents(sim, s)
        .iter()
        .map(|id| sim.people().ties.of(*id).len())
        .sum()
}

#[test]
fn a_household_resolved_settlement_works_and_keeps_company_through_its_days() {
    // Slice DG (ADR-0032 §2): each household's day is scored once at midnight and its members'
    // hours shared among what they would choose, each lived through its own effects.
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let (work_before, fields_before) = field_work(&sim, s);
    let ties_before = ties_of(&sim, s);
    let held_before = (sim.people().goods_held(), sim.people().flows());
    sim.advance_minutes(20 * MINUTES_PER_DAY).expect("advances");
    let (work_after, fields_after) = field_work(&sim, s);
    assert!(
        work_after > work_before || fields_after > fields_before,
        "their fields are worked: {work_before:.1} h on {fields_before} fields, then \
         {work_after:.1} h on {fields_after}"
    );
    assert!(
        ties_of(&sim, s) > ties_before,
        "they keep company at the hearth and come to know one another"
    );
    assert!(sim.people().resolution_problems().is_empty());
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    let gaps = civ_agents::population::unaccounted(
        held_before.0.len().max(sim.people().goods_held().len()),
        (&held_before.0, &held_before.1),
        (&sim.people().goods_held(), &sim.people().flows()),
    );
    assert!(gaps.is_empty(), "the books balance: {gaps:?}");
    // Everyone is fed: nobody of the settlement died of hunger in three weeks.
    assert!(residents(&sim, s).len() * 10 >= 9 * residents(&two_settlements(), s).len());
}

#[test]
fn household_resolved_days_are_the_same_however_the_time_is_cut() {
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = save(&mut sim, dir.path(), "start");
    let mut whole = load(&start);
    whole.set_household_resolved([s]);
    whole
        .advance_minutes(8 * MINUTES_PER_DAY)
        .expect("advances");
    let mut cut = load(&start);
    cut.set_household_resolved([s]);
    let (total, mut done) = (8 * MINUTES_PER_DAY, 0);
    while done < total {
        let step = 433.min(total - done);
        cut.advance_minutes(step).expect("advances");
        done += step;
    }
    assert_same("eight days cut every 433 minutes", &whole, &cut);
}

#[test]
fn a_burning_settlement_is_held_detailed_until_its_fire_is_out() {
    // ADR-0032 §1: nobody fights a fire in a household-resolved settlement, so one where a fire
    // burns lives Detailed until it is out.
    let mut sim = two_settlements();
    // Lived on until a home is roofed; the settlement it stands in is the one resolved.
    let mut found = None;
    for _ in 0..60 {
        found = sim.land().buildings.iter().find(|b| b.roofed()).map(|b| {
            let s = sim
                .people()
                .household(b.household)
                .and_then(|x| x.settlement)
                .expect("a settlement");
            (b.id, s)
        });
        if found.is_some() {
            break;
        }
        sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    }
    let (building, s) = found.expect("a home is roofed within two months");
    sim.set_household_resolved([s]);
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    // Set alight ten minutes before midnight: it still burns when the day turns.
    sim.advance_minutes(MINUTES_PER_DAY - 10).expect("advances");
    sim.set_fire(building).expect("set alight");
    sim.advance_to_midnight().expect("advances");
    assert!(
        sim.people().fires.list.iter().any(|f| f.burning()),
        "it still burns"
    );
    assert!(
        sim.people().held_detailed().contains(&s),
        "held while it burns"
    );
    assert!(
        residents(&sim, s).iter().all(|id| !sim
            .people()
            .person(*id)
            .expect("lives")
            .act
            .steps
            .is_empty()),
        "its people are about their day, and may fight it"
    );
    // Fires burn out within hours; by the midnight after, it is household-resolved again.
    sim.advance_minutes(2 * MINUTES_PER_DAY).expect("advances");
    assert!(!sim.people().fires.list.iter().any(|f| f.burning()));
    assert!(sim.people().held_detailed().is_empty());
    assert!(sim.people().resolution_problems().is_empty());
}

#[test]
fn nothing_not_taken_is_ever_lived_while_household_resolved() {
    // ADR-0032 §2: visits, fetches, carrying dues, bands and fighting fires are never taken while
    // household-resolved; work, care and the rest are.
    let mut sim = two_settlements();
    let both: Vec<_> = sim.land().settlements.iter().map(|x| x.id).collect();
    sim.set_household_resolved(both);
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let before = sim.people().time_use.work;
    sim.advance_minutes(15 * MINUTES_PER_DAY).expect("advances");
    let after = sim.people().time_use.work;
    let minutes = |b: civ_agents::params::Behavior| {
        let i = civ_agents::params::Behavior::ALL
            .iter()
            .position(|&x| x == b)
            .expect("listed");
        after[i] - before[i]
    };
    for b in civ_agents::population::NOT_TAKEN {
        assert_eq!(minutes(b), 0.0, "{b:?} was lived");
    }
    assert!(
        minutes(civ_agents::params::Behavior::Farm) > 0.0
            || minutes(civ_agents::params::Behavior::Gather) > 0.0
    );
    assert!(sim.people().resolution_problems().is_empty());
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// Five founding groups of 30 on a river valley with a fixed identity, at a midnight.
fn five_settlements() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Focus".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30; 4],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert_eq!(
        sim.land().settlements.len(),
        5,
        "{:?}",
        sim.founding_problem()
    );
    sim.advance_to_midnight().expect("advances");
    sim
}

#[test]
fn under_the_focus_settlements_away_from_it_are_household_resolved_and_the_focus_held_its_days() {
    // M9b slice DK (ADR-0032 §6): off, as every world begins, nothing is household-resolved.
    let mut sim = five_settlements();
    let ids: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert!(sim.household_resolved().is_empty());
    // On, with the first in focus and the third pinned: the rest from the next midnight.
    sim.set_resolution_by_focus(true);
    sim.set_focus(Some(ids[0]));
    sim.pin_detailed(ids[2], true);
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let away: std::collections::BTreeSet<_> = [ids[1], ids[3], ids[4]].into();
    assert_eq!(sim.household_resolved(), &away);
    // The observer turns to the second: Detailed from the next midnight, the first held.
    sim.set_focus(Some(ids[1]));
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert_eq!(sim.household_resolved(), &[ids[3], ids[4]].into());
    sim.advance_minutes(29 * MINUTES_PER_DAY).expect("advances");
    assert!(
        sim.household_resolved().contains(&ids[0]),
        "let go after its days"
    );
    assert!(!sim.household_resolved().contains(&ids[1]));
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
    // Off: every settlement Detailed from the next midnight.
    sim.set_resolution_by_focus(false);
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert!(sim.household_resolved().is_empty());
}

#[test]
fn a_household_resolved_persons_day_is_shown_block_by_block_by_the_clock() {
    // M9b slice DK (ADR-0032 §6): someone of a household-resolved settlement is shown in the
    // block of their day the clock is in, drawn where it is done; someone Detailed is in none.
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    sim.set_household_resolved([s]);
    sim.advance_to_midnight().expect("advances");
    assert_eq!(sim.household_resolved(), &BTreeSet::from([s]));
    let parked = residents(&sim, s);
    let detailed = residents(&sim, first);
    assert!(!parked.is_empty() && !detailed.is_empty());
    let home = |sim: &Sim, id: PermanentId| {
        let people = sim.people();
        let p = people.person(id).expect("lives");
        people.household(p.household).expect("household").home
    };
    let (mut shown, mut away, mut asleep_at_three) = (0usize, 0usize, 0usize);
    for step in 0..48 {
        if step > 0 {
            sim.advance_minutes(30).expect("advances");
        }
        let now = sim.now();
        let minute = now.minutes() - now.day_index() * MINUTES_PER_DAY;
        for &id in &detailed {
            assert!(
                sim.people().day_block(id, now).is_none(),
                "{id:?} is Detailed"
            );
        }
        for &id in &parked {
            let Some(b) = sim.people().day_block(id, now) else {
                continue;
            };
            shown += 1;
            assert!(i64::from(b.from) <= minute && minute < i64::from(b.until));
            if minute == 180 && b.asleep {
                asleep_at_three += 1;
            }
            if b.asleep {
                assert_eq!(b.at, home(&sim, id), "the night is slept at home");
            } else if b.at != home(&sim, id) {
                away += 1;
            }
        }
    }
    assert!(shown > 0, "blocks are shown");
    assert!(away > 0, "some blocks are done away from home");
    assert!(asleep_at_three > 0, "the night is shown asleep");
    // The next day is a new day's blocks; the day before's are gone.
    let before = sim.now();
    sim.advance_to_midnight().expect("advances");
    assert!(
        parked
            .iter()
            .all(|&id| sim.people().day_block(id, before).is_none())
    );
    // Brought back, they are Detailed and in no block.
    sim.set_household_resolved([]);
    sim.advance_to_midnight().expect("advances");
    sim.advance_minutes(600).expect("advances");
    assert!(
        parked
            .iter()
            .all(|&id| sim.people().day_block(id, sim.now()).is_none())
    );
}

#[test]
fn under_the_focus_the_settlement_of_the_person_followed_is_held_detailed() {
    // M9b slice DK (ADR-0032 §6): following someone holds their settlement as the focus is.
    let mut sim = five_settlements();
    let ids: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    let someone = residents(&sim, ids[3])[0];
    sim.set_resolution_by_focus(true);
    sim.set_focus(Some(ids[0]));
    sim.set_follow(Some(someone));
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert_eq!(sim.household_resolved(), &[ids[1], ids[2], ids[4]].into());
}

#[test]
fn a_skip_lives_every_settlement_by_household_at_max_and_puts_everything_back() {
    // M9c slice DL (ADR-0032 §7): even two settlements, fewer than the focus would resolve.
    let mut sim = two_settlements();
    let all: BTreeSet<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    let speed = sim.speed();
    let restore = sim.begin_skip();
    assert_eq!(sim.mode(), civ_sim::Mode::Accelerated, "at a midnight: now");
    sim.advance_minutes(3 * MINUTES_PER_DAY).expect("advances");
    assert_eq!(sim.household_resolved(), &all);
    sim.end_skip(restore);
    assert_eq!(sim.speed(), speed);
    assert!(sim.focus_policy().is_none());
    sim.advance_to_midnight().expect("advances");
    assert!(sim.household_resolved().is_empty(), "Detailed again");
    assert_eq!(sim.mode(), civ_sim::Mode::Detailed);
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_skip_puts_back_the_observers_focus_as_it_was() {
    let mut sim = five_settlements();
    let ids: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_resolution_by_focus(true);
    sim.set_focus(Some(ids[0]));
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let restore = sim.begin_skip();
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert_eq!(sim.household_resolved().len(), ids.len(), "every one");
    sim.end_skip(restore);
    assert_eq!(sim.focus_policy().and_then(|p| p.focus), Some(ids[0]));
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    assert!(
        !sim.household_resolved().contains(&ids[0]),
        "the focus is Detailed again"
    );
}

#[test]
fn a_skip_stops_at_the_first_entry_of_a_kind_marked() {
    use civ_sim::skip::{mark_of, stop};
    let sim = two_settlements();
    // The settlements' foundings are in the chronicle from the start.
    let first = sim
        .skip_stop(0, stop::SETTLEMENTS)
        .expect("a settlement founded");
    assert_eq!(mark_of(first.kind), stop::SETTLEMENTS);
    let earliest = sim
        .people()
        .chronicle
        .iter()
        .find(|e| mark_of(e.kind) & stop::SETTLEMENTS != 0)
        .expect("one");
    assert_eq!(first.seq, earliest.seq, "the first after the head given");
    assert!(!sim.chronicle_words(first).is_empty());
    assert!(sim.skip_stop(sim.chronicle_head(), stop::ALL).is_none());
    assert!(
        sim.skip_stop(0, 0).is_none(),
        "nothing marked stops nothing"
    );
}

/// In a household-resolved settlement, an adult who does not know a craft a member of their
/// household knows works beside them at it and learns it, as in a Detailed day (M10c slice EB,
/// first part; ADR-0035 §5): learning beside a household member was closed there, every other
/// member being parked while one was planned. A variant of the core content in which knapping is
/// learnt only beside a knapper, quickly enough for a test; a household of two grown knappers, one
/// of whom forgets it, with no sickles and flint and wood to make them.
#[test]
fn a_household_resolved_day_lets_someone_learn_beside_a_knower_of_their_household() {
    for resolved in [false, true] {
        let mut variant = content().clone();
        let knapping = variant
            .catalog
            .technique_index("core:technique/knapping")
            .expect("knapping");
        variant.catalog.techniques[knapping].upbringing = false;
        variant.catalog.techniques[knapping].learn_h = 2.0;
        let mut sim = Sim::create_for_tests(
            &NewWorld {
                name: "Resolutions".to_owned(),
                seed: 3,
                preset_id: "core:worldgen/river_valley".to_owned(),
                size_cells: 768,
                band_size: 30,
                neighbours: Vec::new(),
                neighbours_known: true,
                start_id: String::new(),
                cultures: Vec::new(),
                regime_id: String::new(),
            },
            &variant,
            [7; 16],
        )
        .expect("generates");
        let now = sim.now();
        let pop = sim.people();
        let (household, learner) = pop
            .households
            .iter()
            .map(|(_, h)| h)
            .filter_map(|h| {
                let grown: Vec<_> = h
                    .members
                    .iter()
                    .filter_map(|m| pop.person(*m))
                    .filter(|p| p.age_years(now) >= 16.0 && p.knows(knapping))
                    .collect();
                (grown.len() >= 2).then(|| (h.id, grown[1].id))
            })
            .min_by_key(|(h, _)| *h)
            .expect("a household with two grown knappers");
        let goods = sim.rules().catalog.goods.clone();
        let good = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
        let (sickle, toolstone, timber) = (
            good("core:good/sickle"),
            good("core:good/toolstone"),
            good("core:good/timber"),
        );
        if resolved {
            sim.advance_to_midnight().expect("advances");
            let settlements: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(settlements);
            sim.advance_minutes(1).expect("advances");
            sim.advance_to_midnight().expect("advances");
            assert!(!sim.household_resolved().is_empty(), "household-resolved");
        }
        let pop = sim.people_mut_for_tests();
        for (_, p) in pop.people.iter_mut() {
            if p.id == learner {
                p.knows.retain(|k| usize::from(k.technique) != knapping);
            }
        }
        for (_, h) in pop.households.iter_mut() {
            if h.id == household {
                h.stores[sickle] = 0.0;
                h.stores[toolstone] += 20.0;
                h.stores[timber] += 20.0;
            }
        }
        let mut learnt = false;
        for _ in 0..60 {
            sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
            if sim
                .people()
                .person(learner)
                .is_some_and(|p| p.knows(knapping))
            {
                learnt = true;
                break;
            }
        }
        assert!(
            learnt,
            "resolved {resolved}: the learner learnt knapping beside a knapper"
        );
    }
}

/// The mean relatedness of settlement `s`'s residents, settled to now at the company they keep
/// (a household-resolved person's needs stand at their waking, after now, and are left so).
fn mean_relatedness(sim: &Sim, s: PermanentId) -> f64 {
    let tau = sim.rules().people.social.tau_h;
    let now = sim.now().minutes();
    let ids = residents(sim, s);
    let sum: f64 = ids
        .iter()
        .filter_map(|id| sim.people().person(*id))
        .map(|p| {
            civ_agents::needs::relatedness(
                f64::from(p.relatedness),
                f64::from(p.company),
                (now - p.needs_at.minutes()) as f64,
                tau,
            )
        })
        .sum();
    sum / ids.len().max(1) as f64
}

#[test]
fn a_household_resolved_day_keeps_its_people_s_relatedness_as_a_detailed_day_does() {
    // Plan §9, "The household day keeps no company": a day lived at midnight finds nobody at
    // the hearth and each step left its company standing, so relatedness sank to about 0.06
    // where Detailed people's stays near 0.5. Lived either way for three weeks (relatedness
    // eases with a time constant of a day and a half), the settlement's mean must agree within
    // 0.1: a fifth of the Detailed level, wide enough for what the household day approximates
    // (the day's whole pool as company at the hearth, hours shared by expectation) and far
    // narrower than the fault.
    let s = second(&two_settlements());
    let mut detailed = two_settlements();
    detailed
        .advance_minutes(21 * MINUTES_PER_DAY)
        .expect("advances");
    let mut resolved = two_settlements();
    resolved.set_household_resolved([s]);
    resolved
        .advance_minutes(21 * MINUTES_PER_DAY)
        .expect("advances");
    assert_eq!(resolved.household_resolved(), &BTreeSet::from([s]));
    let (d, r) = (
        mean_relatedness(&detailed, s),
        mean_relatedness(&resolved, s),
    );
    assert!(
        (r - d).abs() <= 0.1,
        "relatedness after three weeks: household-resolved {r:.3}, Detailed {d:.3}"
    );
}

#[test]
fn a_household_resolved_night_is_slept_among_the_household() {
    // The night from midnight to waking is settled at the company a night's sleep keeps (the
    // household's), as a Detailed sleep step sets it, not at whatever the day before left.
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_minutes(2 * MINUTES_PER_DAY + MINUTES_PER_DAY / 2)
        .expect("advances");
    let (tau, household) = {
        let social = &sim.rules().people.social;
        (social.tau_h, social.household_quality)
    };
    let before: Vec<_> = residents(&sim, s)
        .into_iter()
        .filter_map(|id| sim.people().person(id))
        .map(|p| (p.id, p.relatedness, p.company, p.needs_at.minutes()))
        .collect();
    assert!(!before.is_empty());
    // To the next noon: the midnight between lives the day, and nothing settles them after.
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let now = sim.now().minutes();
    let midnight = now - now.rem_euclid(MINUTES_PER_DAY);
    let mut checked = 0;
    for (id, r0, c0, at0) in before {
        let Some(p) = sim.people().person(id) else {
            continue;
        };
        let wake = p.needs_at.minutes();
        assert!(
            wake > midnight && wake < now,
            "{} woke this morning",
            p.given
        );
        let day = civ_agents::needs::relatedness(
            f64::from(r0),
            f64::from(c0),
            (midnight - at0) as f64,
            tau,
        );
        let night = civ_agents::needs::relatedness(day, household, (wake - midnight) as f64, tau);
        assert!(
            (f64::from(p.relatedness) - night).abs() < 1e-4,
            "{}: relatedness {} at waking, {night} had the night been among the household",
            p.given,
            p.relatedness
        );
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn a_household_resolved_person_wakes_with_the_sleep_pressure_the_night_leaves() {
    // Plan §9, "The household day dug ditches by a morning of no effort": a household-resolved
    // member was woken with no sleep pressure at all, which no night of the two-process model
    // leaves (asleep it falls by a time constant, never to nought), so the sunrise weighing priced
    // hard work at no effort and shared hours to it that a Detailed day never gives. Their
    // pressure at waking must be the day before settled to midnight and the night asleep, as a
    // night's sleep leaves it.
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_minutes(2 * MINUTES_PER_DAY + MINUTES_PER_DAY / 2)
        .expect("advances");
    let sleep = sim.rules().people.sleep.clone();
    let before: Vec<_> = residents(&sim, s)
        .into_iter()
        .filter_map(|id| sim.people().person(id))
        .map(|p| (p.id, p.sleep_pressure, p.needs_at.minutes()))
        .collect();
    assert!(!before.is_empty());
    // To the next noon: the midnight between lives the day, and nothing settles them after.
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let now = sim.now().minutes();
    let midnight = now - now.rem_euclid(MINUTES_PER_DAY);
    let mut checked = 0;
    for (id, p0, at0) in before {
        let Some(p) = sim.people().person(id) else {
            continue;
        };
        let wake = p.needs_at.minutes();
        assert!(
            wake > midnight && wake < now,
            "{} woke this morning",
            p.given
        );
        let day = civ_agents::needs::sleep_pressure(
            &sleep,
            f64::from(p0),
            (midnight - at0) as f64,
            false,
        );
        let night = civ_agents::needs::sleep_pressure(&sleep, day, (wake - midnight) as f64, true);
        assert!(night > 0.0, "{}: no night leaves no pressure", p.given);
        assert!(
            (f64::from(p.sleep_pressure) - night).abs() < 1e-4,
            "{}: sleep pressure {} at waking, {night} as the night leaves it",
            p.given,
            p.sleep_pressure
        );
        checked += 1;
    }
    assert!(checked > 0);
}

/// The minute of the day sleep becomes an option for someone who woke at minute `wake` with
/// pressure `waking` and stayed up: the first after sunset at which their pressure, weighted by
/// the content's circadian gate, reaches the pressure a sleeper wakes at (a Detailed day's rule,
/// `decide.rs`'s Sleep); midnight if none.
fn sleep_gate_opens(
    sleep: &civ_agents::params::SleepParams,
    waking: f64,
    wake: i64,
    sun: (i64, i64),
) -> i64 {
    (sun.1..MINUTES_PER_DAY)
        .find(|&m| {
            civ_agents::needs::sleep_pressure(sleep, waking, (m - wake) as f64, false)
                * civ_agents::needs::circadian(sleep, m, sun)
                >= sleep.wake_pressure
        })
        .unwrap_or(MINUTES_PER_DAY)
}

#[test]
fn a_household_resolved_person_turns_in_when_the_content_s_sleep_gate_opens_for_them() {
    // Plan §8 35, fourth item (a NUDGE's revisit, §9 "Gate C's first evaluation and the household
    // day's priors"): a household-resolved member turned in a fixed two hours after sunset,
    // whatever the content's bedtime and however tired they were. A Detailed person may sleep
    // once their sleep pressure, weighted by the circadian gate that opens over the hour before
    // the content's bedtime, reaches the pressure a sleeper wakes at; the household day's night
    // begins at that minute, reckoned from the pressure they woke with. Twice: at the content's
    // bedtime, and at a bedtime moved two hours later, which the fixed offset never followed.
    for later_h in [0.0, 2.0] {
        let mut sim = two_settlements();
        let s = second(&sim);
        if later_h > 0.0 {
            let rules = sim.rules_mut_for_tests().expect("rules of its own");
            rules.people.sleep.bedtime_after_sunset_hours += later_h;
        }
        sim.set_household_resolved([s]);
        // To a noon two days on: the midnight before lived the day, and nothing settles a
        // member after waking, so their pressure is still the one they woke with.
        sim.advance_minutes(2 * MINUTES_PER_DAY + MINUTES_PER_DAY / 2)
            .expect("advances");
        let rules = sim.rules().clone();
        let sleep = &rules.people.sleep;
        let now = sim.now();
        let midnight = now.minutes() - now.minutes().rem_euclid(MINUTES_PER_DAY);
        let doy = civ_land::day_of_year(now.day_index());
        let sun = civ_agents::needs::daylight(rules.people.latitude_deg, doy);
        let late = now.plus_minutes(MINUTES_PER_DAY - 1 - (now.minutes() - midnight));
        let mut checked = 0;
        for id in residents(&sim, s) {
            let people = sim.people();
            let Some(p) = people.person(id) else {
                continue;
            };
            let Some(night) = people.day_block(id, late).filter(|b| b.asleep) else {
                continue;
            };
            let wake = p.needs_at.minutes() - midnight;
            let due = sleep_gate_opens(sleep, f64::from(p.sleep_pressure), wake, sun);
            assert_eq!(
                i64::from(night.from),
                due,
                "{} (bedtime {} h after sunset at {}): turned in at {}, the gate opens at {due}",
                p.given,
                sleep.bedtime_after_sunset_hours,
                sun.1,
                night.from
            );
            checked += 1;
        }
        assert!(checked > 0, "a night is shown (bedtime +{later_h} h)");
    }
}

#[test]
fn a_household_resolved_block_whose_field_task_is_done_gives_its_minutes_to_the_next_block() {
    // Plan §8 36, twenty-first (ADR-0032 §2): a block whose precondition no longer holds yields
    // nothing and its minutes go to the household's next block. A field with a quarter of an
    // hour of weeding left is done by the first repetition of a weeding block (an hour's work at
    // the least); as built, the member lived the block's other repetitions idle at the weeded
    // field, and members lived after them their own. With the field the only one in the world
    // with work to do, the household day offers it at most one repetition's hours and shows one
    // member at it.
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    let rules = sim.rules().clone();
    let crop_i = rules.people.farm.crop;
    sim.set_household_resolved([first, s]);
    sim.advance_to_midnight().expect("advances");
    assert_eq!(sim.household_resolved(), &BTreeSet::from([first, s]));
    // A household of the settlement with a field of the crop and two grown members.
    let now = sim.now();
    let pop = sim.people();
    let (household, field) = pop
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| x.settlement == Some(s))
        .filter(|x| {
            x.members
                .iter()
                .filter_map(|m| pop.person(*m))
                .filter(|p| p.age_years(now) >= 16.0)
                .count()
                >= 2
        })
        .find_map(|x| {
            sim.land()
                .fields
                .iter()
                .find(|f| f.household == x.id && usize::from(f.crop) == crop_i)
                .map(|f| (x.id, f.id))
        })
        .expect("a household with a field and two grown members");
    let members = pop.household(household).expect("lives").members.clone();
    // Every field sown today, so none is ripe in the day, and weeded, but the household's, with
    // a quarter of an hour of weeding left.
    let left_h = 0.25;
    let day = sim.now().day_index() + 1;
    let crops = rules.catalog.crops.clone();
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        let Some(c) = crops.get(usize::from(f.crop)) else {
            continue;
        };
        let weeding = c.tend_h_per_ha * f.area_ha();
        f.stage = civ_land::FieldStage::Sown;
        f.broken = true;
        f.sown_day = day;
        f.work_h = 0.0;
        f.tended_h = if f.id == field {
            weeding - left_h
        } else {
            weeding
        } as f32;
    }
    let with_work: Vec<PermanentId> = sim
        .land()
        .fields
        .iter()
        .filter(|f| {
            crops
                .get(usize::from(f.crop))
                .is_some_and(|c| f.task(c, day).is_some())
        })
        .map(|f| f.id)
        .collect();
    assert_eq!(with_work, vec![field], "the only field with work to do");
    let tend = civ_land::FieldTask::ALL
        .iter()
        .position(|&t| t == civ_land::FieldTask::Tend)
        .expect("weeding");
    let offered = |sim: &Sim| sim.people().margins.field_h[tend];
    let before = offered(&sim);
    // The next midnight lives the day.
    sim.advance_to_midnight().expect("advances");
    let left = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .and_then(|f| f.task(&crops[usize::from(f.crop)], day));
    assert_eq!(left, None, "the field is weeded");
    // One repetition: the shortest weeding session at the pace of the most capable.
    let most_capable = rules
        .people
        .capacity_by_age
        .iter()
        .map(|&(_, c)| c)
        .fold(0.0, f64::max);
    let one = rules
        .catalog
        .activities
        .iter()
        .filter(|a| a.task == Some(civ_land::FieldTask::Tend))
        .map(|a| f64::from(a.min_minutes) / 60.0 * a.rate * most_capable)
        .fold(left_h, f64::max);
    let given = offered(&sim) - before;
    assert!(
        given <= one + 1e-9,
        "{given:.3} h of weeding offered to a field with {left_h} h left: more than one \
         repetition ({one:.3} h)"
    );
    // Only the member who weeded it is shown at it.
    let tend_defs: Vec<u16> = rules
        .catalog
        .activities
        .iter()
        .enumerate()
        .filter(|(_, a)| a.task == Some(civ_land::FieldTask::Tend))
        .map(|(i, _)| i as u16)
        .collect();
    let at_field = members
        .iter()
        .filter(|&&m| {
            (0..MINUTES_PER_DAY).step_by(10).any(|minute| {
                sim.people()
                    .day_block(m, sim.now().plus_minutes(minute))
                    .is_some_and(|b| tend_defs.contains(&b.def))
            })
        })
        .count();
    assert_eq!(at_field, 1, "one member is shown weeding it");
}

/// Person `id`'s household-resolved day as shown, block by block, in order.
fn blocks_of(sim: &Sim, id: PermanentId) -> Vec<civ_agents::population::DayBlock> {
    let mut out: Vec<civ_agents::population::DayBlock> = Vec::new();
    for minute in 0..MINUTES_PER_DAY {
        if let Some(b) = sim.people().day_block(id, sim.now().plus_minutes(minute))
            && out
                .last()
                .is_none_or(|l| (l.from, l.until) != (b.from, b.until))
        {
            out.push(*b);
        }
    }
    out
}

#[test]
fn a_household_resolved_morning_lives_the_fraction_of_a_building_session_it_holds() {
    // Plan §9, "The household day lives the fraction of a repetition" (the owner's item 4 of
    // 2026-12-10; ADR-0032 §2): a part's shares were whole repetitions, so a building session
    // wanted 1.3 times in a morning was lived once and the rest of the morning spent at home. A
    // Detailed builder fits a last, shorter session to the light left (`decide.rs`, `room`); the
    // household day now lives the fraction as a last repetition shortened to it, if it holds the
    // shortest session. On day 11 of this world the second settlement's households build their
    // homes at home: as built, 23 of its 25 grown builders were left at home a shortest session
    // or more of the morning (most of them one session of 240 minutes and 106 at home).
    use civ_agents::params::Behavior;
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    sim.set_household_resolved([first, s]);
    sim.advance_to_midnight().expect("advances");
    // A session of at most 200 minutes, so that what a morning of building holds beyond one is
    // well past the shortest: at the 240 authored, a builder whose whole morning goes to it holds
    // some 1.25 sessions, 60 minutes beyond the first, and the few in a hundred of the morning
    // that anything else on offer takes (reeds, poles, an oven half built) leaves less than the
    // hour a session lasts at least, which is rightly not lived.
    for a in &mut sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .activities
    {
        if a.behavior == Behavior::Build {
            a.max_minutes = a.max_minutes.min(200);
        }
    }
    let rules = sim.rules().clone();
    let behavior = |def: u16| rules.catalog.activities[usize::from(def)].behavior;
    let shortest = rules
        .catalog
        .activities
        .iter()
        .filter(|a| a.behavior == Behavior::Build)
        .map(|a| a.min_minutes)
        .min()
        .expect("building");
    sim.advance_to_midnight().expect("advances");
    let now = sim.now();
    // The morning is shared from sunrise to noon (ADR-0032's slice DI amendment).
    let sun = civ_agents::needs::daylight(
        rules.people.latitude_deg,
        civ_land::day_of_year(now.day_index()),
    );
    let noon = (sun.0 + sun.1) / 2;
    let (mut builders, mut fitted) = (0usize, 0usize);
    let mut left_home = Vec::new();
    for id in residents(&sim, s) {
        let grown = sim
            .people()
            .person(id)
            .is_some_and(|p| p.age_years(now) >= 16.0);
        if !grown {
            continue;
        }
        let people = sim.people();
        let home = people
            .household(people.person(id).expect("lives").household)
            .expect("household")
            .home;
        let morning: Vec<_> = blocks_of(&sim, id)
            .into_iter()
            .filter(|b| !b.asleep && i64::from(b.from) < noon)
            .collect();
        if !morning
            .iter()
            .any(|b| behavior(b.def) == Behavior::Build && b.at == home)
        {
            continue;
        }
        builders += 1;
        // What the morning's shares left: the block at home, of no repetition, ending at noon.
        let at_home: i64 = morning
            .iter()
            .filter(|b| behavior(b.def) == Behavior::Eat && b.at == home)
            .filter(|b| i64::from(b.until) == noon)
            .map(|b| i64::from(b.until) - i64::from(b.from))
            .sum();
        if at_home < i64::from(shortest) {
            fitted += 1;
        } else {
            left_home.push((id.get(), at_home));
        }
    }
    assert!(
        builders >= 10,
        "the premise: {builders} grown builders at home"
    );
    assert!(
        4 * fitted >= 3 * builders,
        "{fitted} of {builders} builders' mornings lived the fraction of a session they held; \
         left at home a shortest session ({shortest} minutes) or more: {left_home:?}"
    );
}

#[test]
fn a_household_resolved_member_walks_home_from_the_hearth_for_the_night() {
    // Plan §9, "The household day lives the fraction of a repetition" (short walks; §9 "A
    // household block's repetitions lived in one stay", where the gap lies): a Detailed day's
    // walk home from the hearth, or from wherever its last activity left them, is the next
    // activity's first step, counted under the night's sleep or a meal; the household day set
    // each member down at home without it, and walked out from home again for each repetition.
    // Now a part's repetitions set off from where the last left them, and each part ends with
    // the walk home: those who sat at the hearth in the evening walk home to sleep.
    use civ_agents::params::Behavior;
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    sim.set_household_resolved([first, s]);
    sim.advance_to_midnight().expect("advances");
    let code = |b: Behavior| {
        Behavior::ALL
            .iter()
            .position(|&x| x == b)
            .expect("a behaviour") as u8
    };
    let trips = |sim: &Sim, b: Behavior| {
        sim.people()
            .travel
            .years
            .iter()
            .filter(|((_, at), _)| *at == s)
            .filter_map(|(_, y)| y.purposes.get(&code(b)))
            .fold((0u32, 0.0f64), |(n, m), t| (n + t.trips, m + t.minutes))
    };
    let before = trips(&sim, Behavior::Sleep);
    let walking = sim.people().time_use.walking;
    sim.advance_to_midnight().expect("advances");
    let after = trips(&sim, Behavior::Sleep);
    let rules = sim.rules().clone();
    // Those whose evening at the hearth runs to its end.
    let at_hearth = residents(&sim, s)
        .into_iter()
        .filter(|&id| {
            let blocks = blocks_of(&sim, id);
            let evening = blocks.iter().rev().find(|b| !b.asleep);
            evening.is_some_and(|b| {
                rules.catalog.activities[usize::from(b.def)].behavior == Behavior::Socialize
            })
        })
        .count();
    assert!(
        at_hearth > 0,
        "the premise: someone ends the evening at the hearth"
    );
    let walked = after.0 - before.0;
    assert!(
        walked as usize >= at_hearth,
        "{walked} walked home to sleep, of {at_hearth} at the hearth at the evening's end"
    );
    assert!(
        walked as usize <= residents(&sim, s).len(),
        "at most one walk home for the night each: {walked}"
    );
    assert!(
        after.1 - before.1 >= f64::from(walked),
        "each walk counts its minutes"
    );
    assert!(
        sim.people().time_use.walking - walking >= after.1 - before.1,
        "the walks home are walking"
    );
}

#[test]
fn a_household_resolved_water_fetcher_burns_at_their_day_s_level_not_at_rest_after_a_step() {
    // ADR-0032 §2: the day's energy is each block at its activity's level, set for the day from
    // waking once a member's day is lived. The household's water is fetched after, by one member's
    // trips, lived through their steps; a step's end sets the idle level, as a Detailed step's end
    // does, and so the fetcher's whole day was burned at it (the probe of Gate C's food row,
    // plan §9: the household side ate 7 to 9 % less than Detailed). The trips leave the day's
    // level as it was set.
    use civ_agents::params::Behavior;
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    sim.set_household_resolved([first, s]);
    sim.advance_to_midnight().expect("advances");
    let fetch = Behavior::ALL
        .iter()
        .position(|&b| b == Behavior::FetchWater)
        .expect("fetching water");
    let fetched = |sim: &Sim| sim.people().time_use.work[fetch];
    let before = fetched(&sim);
    sim.advance_to_midnight().expect("advances");
    assert!(
        fetched(&sim) > before,
        "the premise: the household day fetched water"
    );
    let now = sim.now();
    let params = sim.rules().people.clone();
    let idle = params.energy.idle_par;
    let mut at_idle = Vec::new();
    let mut seen = 0;
    for settlement in [first, s] {
        for id in residents(&sim, settlement) {
            let p = sim.people().person(id).expect("lives");
            let rate = f64::from(p.burn_kcal_min);
            let idle_rate = f64::from(civ_agents::population::burn_rate(p, now, &params, idle));
            seen += 1;
            if (rate - idle_rate).abs() <= 1e-4 * idle_rate {
                at_idle.push(id.get());
            }
        }
    }
    assert!(seen > 0, "the premise: household-resolved people");
    assert!(
        at_idle.is_empty(),
        "{} of {seen} household-resolved people burn their day at the idle level: {at_idle:?}",
        at_idle.len()
    );
}

#[test]
fn a_household_resolved_block_whose_field_is_weeded_goes_on_to_the_households_next_field() {
    // ADR-0032 §2, amended 2026-12-23 (plan §9, "The household day's field block goes on to the
    // next field"; before it, §2 handed the minutes of a block whose field's task is done to
    // the part's next block, else to rest at home). A Detailed member who finishes a field
    // decides again and goes on to the household's next field. The household has two sown fields
    // to weed: one with a quarter of an hour left, the more worth an hour, which its members'
    // weeding blocks are weighed onto at the day's start, and one beside it with all its weeding
    // left. In this world one member weeds the first field in the morning, and their afternoon's
    // weeding block, weighed at midday onto the first field too, finds it weeded: as built, its
    // hours went to rest at home, and the second field was weeded only by those weighed after the
    // first was done; now the block goes on to the second field.
    let mut sim = two_settlements();
    let s = second(&sim);
    let first = sim.land().settlements[0].id;
    let rules = sim.rules().clone();
    let crop_i = rules.people.farm.crop;
    sim.set_household_resolved([first, s]);
    sim.advance_to_midnight().expect("advances");
    let now = sim.now();
    let pop = sim.people();
    let (household, near) = pop
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| x.settlement == Some(s))
        .filter(|x| {
            x.members
                .iter()
                .filter_map(|m| pop.person(*m))
                .any(|p| p.age_years(now) >= 16.0)
        })
        .find_map(|x| {
            sim.land()
                .fields
                .iter()
                .find(|f| f.household == x.id && usize::from(f.crop) == crop_i)
                .map(|f| (x.id, f.id))
        })
        .expect("a household with a field and a grown member");
    let members = pop.household(household).expect("lives").members.clone();
    // The second field: the first's ground again, beside it to the east.
    let far = sim.allocate_id_for_tests();
    let mut second_field = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == near)
        .expect("the field")
        .clone();
    second_field.id = far;
    second_field.rect.x += second_field.rect.w;
    sim.land_mut_for_tests().fields.push(second_field);
    // Every field sown today, so none is ripe in the day, and weeded, but the household's two:
    // the first with a quarter of an hour of weeding left, the second with all of it.
    let left_h = 0.25;
    let day = sim.now().day_index() + 1;
    let crops = rules.catalog.crops.clone();
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        let Some(c) = crops.get(usize::from(f.crop)) else {
            continue;
        };
        let weeding = c.tend_h_per_ha * f.area_ha();
        f.stage = civ_land::FieldStage::Sown;
        f.broken = true;
        f.sown_day = day;
        f.work_h = 0.0;
        f.tended_h = if f.id == near {
            weeding - left_h
        } else if f.id == far {
            0.0
        } else {
            weeding
        } as f32;
    }
    let place = |id: PermanentId| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == id)
            .expect("the field")
            .rect
            .centre_m()
    };
    let (near_at, far_at) = (place(near), place(far));
    // The next midnight lives the day.
    sim.advance_to_midnight().expect("advances");
    let weeded = |id: PermanentId| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == id)
            .and_then(|f| f.task(&crops[usize::from(f.crop)], day))
            .is_none()
    };
    assert!(weeded(near), "the premise: the first field is weeded");
    let tend_defs: Vec<u16> = rules
        .catalog
        .activities
        .iter()
        .enumerate()
        .filter(|(_, a)| a.task == Some(civ_land::FieldTask::Tend))
        .map(|(i, _)| i as u16)
        .collect();
    let weeding = |b: &civ_agents::population::DayBlock, at: (f32, f32)| {
        tend_defs.contains(&b.def) && b.at == at
    };
    let days: Vec<(PermanentId, Vec<civ_agents::population::DayBlock>)> =
        members.iter().map(|&m| (m, blocks_of(&sim, m))).collect();
    assert!(
        days.iter()
            .any(|(_, blocks)| blocks.iter().any(|b| weeding(b, near_at))),
        "the premise: a member is shown weeding the first field"
    );
    // Whoever weeded the first field goes on to the second later in the day.
    let went_on = days.iter().any(|(_, blocks)| {
        blocks
            .iter()
            .position(|b| weeding(b, near_at))
            .is_some_and(|i| blocks[i + 1..].iter().any(|b| weeding(b, far_at)))
    });
    assert!(
        went_on,
        "the block that weeded the first field went on to the second: {:?}",
        days.iter()
            .map(|(m, blocks)| (
                m.get(),
                blocks
                    .iter()
                    .filter(|b| !b.asleep)
                    .map(|b| (b.from, b.until, b.def, b.at))
                    .collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>()
    );
}
