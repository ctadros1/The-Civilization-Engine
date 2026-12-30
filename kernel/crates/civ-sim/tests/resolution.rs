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
use civ_agents::population::counted;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::persist::{self, SECTION_META};
use civ_sim::{NewWorld, SPEED_MAX, Sim};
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

/// Two founding groups on a river valley with a fixed identity, as they are set down.
fn two_groups() -> Sim {
    let sim = Sim::create_for_tests(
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
    sim
}

/// The same, lived ten days to a midnight.
fn two_settlements() -> Sim {
    let mut sim = two_groups();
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

/// Whoever is brought back decides at the midnight before the other places live their days by
/// household, and at Max a household's view of its options is kept from one decision to the next. No
/// save holds one, so none may outlive that midnight's days: neither theirs nor the other places'.
#[test]
fn a_save_at_the_midnight_a_place_is_brought_back_at_max_lives_on_as_if_never_saved() {
    lives_on_from_the_midnight_a_place_is_brought_back(true);
}

/// And so where every place is brought back at once, with no household day after it.
#[test]
fn a_save_at_the_midnight_every_place_is_brought_back_at_max_lives_on_as_if_never_saved() {
    lives_on_from_the_midnight_a_place_is_brought_back(false);
}

/// At Max, both places of a world are lived by household, then the first is brought back, and the
/// second too unless it `stays`: a save made at that midnight, set again as it was, lives on alike.
fn lives_on_from_the_midnight_a_place_is_brought_back(stays: bool) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let (first, s) = (sim.land().settlements[0].id, second(&sim));
    sim.set_speed(SPEED_MAX).expect("Max");
    sim.set_household_resolved([first, s]);
    sim.advance_minutes(2 * MINUTES_PER_DAY + 600)
        .expect("advances");
    let left: BTreeSet<PermanentId> = stays.then_some(s).into_iter().collect();
    sim.set_household_resolved(left.clone());
    sim.advance_to_midnight().expect("advances");
    assert_eq!(sim.household_resolved(), &left);
    let mid = save(&mut sim, dir.path(), "brought back");
    let mut resumed = load(&mid);
    resumed.set_speed(SPEED_MAX).expect("Max");
    resumed.set_household_resolved(left);
    for day in 1..=4 {
        sim.advance_to_midnight().expect("advances");
        resumed.advance_to_midnight().expect("advances");
        assert_same(&format!("day {day}"), &sim, &resumed);
    }
}

/// The ways are surveyed as a month begins, and whoever lives by the minute walks its first day on
/// the ways so surveyed. A place that lives its days by household lives that day behind the survey
/// too: the survey finds the ground of the month that ended, whichever way the day is lived.
#[test]
fn a_months_first_household_day_is_lived_after_its_ways_are_surveyed() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    while sim.now().plus_minutes(MINUTES_PER_DAY).date().day != 1 {
        sim.advance_to_midnight().expect("advances");
    }
    sim.advance_minutes(MINUTES_PER_DAY / 2).expect("advances");
    let noon = save(&mut sim, dir.path(), "a month's last noon");
    let (mut detailed, mut resolved) = (load(&noon), load(&noon));
    let places: Vec<PermanentId> = resolved.land().settlements.iter().map(|s| s.id).collect();
    resolved.set_household_resolved(places.iter().copied());
    for world in [&mut detailed, &mut resolved] {
        world.advance_to_midnight().expect("advances");
        assert_eq!(world.now().date().day, 1);
        assert_eq!(world.land().wear.surveyed(), world.now().day_index());
    }
    assert_eq!(resolved.household_resolved().len(), places.len());
    let surveyed = |world: &Sim| -> Vec<(u32, Vec<u8>, Vec<u64>)> {
        world
            .land()
            .wear
            .surveyed_tiles()
            .map(|(tile, wear, trail)| (tile, wear.to_vec(), trail.to_vec()))
            .collect()
    };
    assert!(
        surveyed(&detailed) == surveyed(&resolved),
        "the survey found the new day's walking"
    );
    // The first day was lived at that midnight all the same, and its walking wore the ground.
    let worn = |world: &Sim| {
        world
            .land()
            .wear
            .current(world.now().day_index(), &world.rules().land.paths)
    };
    assert!(worn(&detailed) != worn(&resolved), "nobody walked");
}

/// A walk of a household-resolved day ends as it is begun: its end and the bridges and gates on it
/// are nobody's events, as whoever walked it is parked again before any could come due.
#[test]
fn whoever_lives_by_household_schedules_no_step_and_no_pass() {
    use civ_agents::AgentEvent;
    let mut sim = two_settlements();
    let places: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(places);
    sim.advance_to_midnight().expect("advances");
    let day = sim.now().day_index();
    let paths = sim.rules().land.paths;
    let (worn, scheduled, worn_after) = sim.with_ctx_for_tests(|pop, ctx| {
        assert_eq!(pop.resolution_problems(), Vec::<String>::new());
        let worn = ctx.land.wear.current(day, &paths);
        pop.live_household_days(ctx);
        let scheduled: Vec<AgentEvent> = ctx.schedule.iter().map(|&(_, e)| e).collect();
        (worn, scheduled, ctx.land.wear.current(day, &paths))
    });
    assert!(worn != worn_after, "people walked");
    assert!(
        !scheduled
            .iter()
            .any(|e| matches!(e, AgentEvent::Step { .. } | AgentEvent::Pass { .. })),
        "{scheduled:?}"
    );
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

#[test]
fn nobody_lays_a_second_field_on_the_ground_they_claimed_that_morning() {
    // ADR-0032 §2, amended 2026-12-30: a member's morning, afternoon and evening are weighed
    // before any of the day is lived, so an afternoon weighed onto the ground the morning went on
    // to claim marked out a second field on the same rectangle: two crops from one piece of
    // ground. The parts left are now weighed again once a claim is laid. Two founding groups live
    // their first spring by household, from the first midnight until the sowing window closes.
    use civ_agents::params::Behavior;
    let mut sim = two_groups();
    let both: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(both);
    sim.advance_to_midnight().expect("advances");
    let rules = sim.rules().clone();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    let farming = |def: u16| {
        let a = rules.catalog.activities.get(usize::from(def));
        a.is_some_and(|a| a.behavior == Behavior::Farm)
    };
    let mut known: BTreeSet<PermanentId> = sim.land().fields.iter().map(|f| f.id).collect();
    let (mut laid, mut went_on) = (0, 0);
    while crop.can_prepare(sim.now().day_index()) {
        sim.advance_to_midnight().expect("advances");
        let fields = &sim.land().fields;
        for (i, f) in fields.iter().enumerate() {
            for other in &fields[..i] {
                assert!(
                    !f.rect.near(&other.rect, 0),
                    "day {}: field {} of household {} lies on field {} of household {}",
                    sim.now().day_index(),
                    f.id,
                    f.household,
                    other.id,
                    other.household
                );
            }
            // Nor on ground a home was begun on: a part's home is laid before its new field, and
            // the field was weighed before the home was there.
            for plot in &sim.land().plots {
                assert!(
                    !f.rect.near(&plot.rect, 0),
                    "day {}: field {} of household {} lies on a plot of household {}",
                    sim.now().day_index(),
                    f.id,
                    f.household,
                    plot.household
                );
            }
        }
        // Who marked one out this morning, and what they are shown doing after midday.
        for f in fields.iter().filter(|f| !known.contains(&f.id)) {
            laid += 1;
            let (x, y) = f.rect.centre_m();
            let there = |b: &civ_agents::population::DayBlock| {
                farming(b.def) && (b.at.0 - x).hypot(b.at.1 - y) < 1.0
            };
            let members = sim.people().household(f.household).map(|h| &h.members);
            for &m in members.into_iter().flatten() {
                let blocks = blocks_of(&sim, m);
                let midday = (MINUTES_PER_DAY / 2) as u16;
                let morning = blocks.iter().any(|b| b.from < midday && there(b));
                let after = |b: &&civ_agents::population::DayBlock| b.from >= midday;
                if morning && blocks.iter().filter(after).any(|b| farming(b.def)) {
                    went_on += 1;
                }
            }
        }
        known.extend(fields.iter().map(|f| f.id));
    }
    println!("{laid} fields laid, {went_on} times by someone who farmed on after midday");
    assert!(
        laid > 0,
        "the premise: ground is claimed in the first spring"
    );
    assert!(
        went_on > 0,
        "the premise: someone who claimed ground in the morning works a field that afternoon"
    );
}

/// What a day of `sim`, both its settlements household-resolved, looks at: buildings for each
/// time a household's own were asked for, and households for each place found, to tell them of it.
fn looked_at(sim: &mut Sim) -> (f64, f64) {
    let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
    let before = counted::so_far();
    sim.advance_minutes(2 * MINUTES_PER_DAY).expect("advances");
    let now = counted::so_far();
    let each = |n: u64, times: u64| n as f64 / times.max(1) as f64;
    assert!(now.homes_asked > before.homes_asked, "homes were asked for");
    assert!(now.tellings > before.tellings, "places found were told of");
    (
        each(
            now.buildings - before.buildings,
            now.homes_asked - before.homes_asked,
        ),
        each(now.told - before.told, now.tellings - before.tellings),
    )
}

#[test]
fn a_household_day_looks_at_no_more_when_the_world_has_more_in_it() {
    if !cfg!(debug_assertions) {
        return; // Nothing is counted.
    }
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let start = save(&mut sim, dir.path(), "start");
    let (buildings, told) = looked_at(&mut load(&start));
    // The same world with four times its buildings, the rest of them of a household far off,
    // where nobody of these goes.
    let mut more = load(&start);
    let standing = more.land().buildings.clone();
    assert!(!standing.is_empty(), "something is built");
    let other = more.allocate_id_for_tests();
    for _ in 0..3 {
        for b in &standing {
            let mut b = b.clone();
            b.id = more.allocate_id_for_tests();
            b.household = other;
            more.land_mut_for_tests().buildings.push(b);
        }
    }
    // And with four times its households, the rest of them of a settlement far off, empty.
    let living: Vec<_> = more
        .people()
        .households
        .iter()
        .map(|(_, x)| x.clone())
        .collect();
    let (households, far) = (living.len(), more.allocate_id_for_tests());
    for _ in 0..3 {
        for x in &living {
            let mut x = x.clone();
            x.id = more.allocate_id_for_tests();
            x.settlement = Some(far);
            x.members.clear();
            more.people_mut_for_tests().insert_household(x);
        }
    }
    let (buildings_more, told_more) = looked_at(&mut more);
    let still = more
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(far))
        .count();
    assert_eq!(still, 3 * households, "the far ones are there all along");
    let households = households as f64;
    let largest = standing.len() as f64;
    // A few of its own, and any put up that day: never the world's.
    assert!(
        buildings <= 3.0 && buildings_more <= 3.0,
        "{buildings} buildings looked at for a household's own among {largest}, \
         {buildings_more} among four times as many"
    );
    assert!(
        told < households && told_more < households,
        "{told} households looked at to tell of a place found, of {households}, and {told_more} \
         among four times as many"
    );
}

// ---------------------------------------------------------------------------------------------
// What meets at the hearth of a household-resolved settlement (LAWS1, `docs/briefs/wave-g-prep.md`;
// ADR-0032, amendments of 2026-10-20 and 2026-12-24): a gathering, a poll, a petition and a
// forum's sitting. The evening of such a day was weighed at the minute a gathering ends, so nobody
// could come to any of them.

/// Two founding groups, the second lived by household since the midnight before last, with no
/// gathering called there; its id and its polity's place in the list.
fn one_by_household() -> (Sim, PermanentId, usize) {
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_to_midnight().expect("advances");
    let pi = polity_of(&sim, s);
    for _ in 0..14 {
        if sim.people().polities[pi].gathering.is_none() {
            break;
        }
        sim.advance_to_midnight().expect("advances");
    }
    assert!(sim.people().polities[pi].gathering.is_none());
    assert_eq!(sim.household_resolved(), &BTreeSet::from([s]));
    (sim, s, pi)
}

/// The custom's own pull to a gathering, and what one has at stake in a law it decides if their
/// household has anything, in these scenes: with it they come, without it they do not. At the
/// content's own pull everyone who heard comes in a village this small, and nobody would be seen
/// to weigh it (a test's settings).
const WEAK_CUSTOM: f64 = -2.0;
const AT_STAKE: f32 = 4.0;

fn polity_of(sim: &Sim, s: PermanentId) -> usize {
    sim.people()
        .polities
        .iter()
        .position(|p| p.settlement == s)
        .expect("a polity of its own")
}

/// The households of settlement `s` with grown members, each with those, in id order.
fn grown_households(sim: &Sim, s: PermanentId) -> Vec<(PermanentId, Vec<PermanentId>)> {
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people();
    let mut out: Vec<(PermanentId, Vec<PermanentId>)> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(s))
        .map(|(_, h)| {
            let mut m = h.members.clone();
            m.retain(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown));
            m.sort_unstable();
            (h.id, m)
        })
        .filter(|(_, m)| !m.is_empty())
        .collect();
    out.sort_unstable();
    out
}

/// Every fourth household of settlement `s` but `but`'s, whole: those word is kept from.
fn out_of_hearing(sim: &Sim, s: PermanentId, but: PermanentId) -> BTreeSet<PermanentId> {
    let out: BTreeSet<PermanentId> = grown_households(sim, s)
        .into_iter()
        .filter(|(_, m)| !m.contains(&but))
        .step_by(4)
        .flat_map(|(h, _)| sim.people().household(h).expect("lives").members.clone())
        .collect();
    assert!(!out.is_empty());
    out
}

/// Those of polity `pi`'s body who heard claim `claim` before its evening, and the size of the
/// body: those of `away`, kept from it, may have heard at the hearth since.
fn heard_of(
    sim: &Sim,
    pi: usize,
    claim: u32,
    away: &BTreeSet<PermanentId>,
) -> (BTreeSet<PermanentId>, usize) {
    let body = sim
        .people()
        .body_members(&sim.land().fields, pi, sim.now(), &sim.rules().people);
    let heard = body
        .iter()
        .map(|m| m.0)
        .filter(|m| sim.people().word.has_heard(*m, claim) && !away.contains(m))
        .collect();
    (heard, body.len())
}

/// A common store put before the gathering of settlement `s` for tomorrow, and word of it told
/// to every adult there but a few whole households: the law, its sponsor and those kept from it.
/// One household in four of those told has nothing at stake in it.
fn call_a_gathering(
    sim: &mut Sim,
    s: PermanentId,
) -> (PermanentId, PermanentId, BTreeSet<PermanentId>) {
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .polity
        .attend_base = WEAK_CUSTOM;
    let homes = grown_households(sim, s);
    let sponsor = homes[0].1[0];
    let store = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|p| p.kind == civ_agents::polity::PolicyKind::CommonStore)
        .expect("content has a common store") as u16;
    let law = sim
        .with_ctx_for_tests(|pop, ctx| {
            pop.propose_for_tests(
                ctx,
                s,
                sponsor,
                store,
                civ_agents::polity::IssueKind::FoodShort,
            )
        })
        .expect("put forward");
    let (now, params) = (sim.now(), sim.rules().people.clone());
    let away = out_of_hearing(sim, s, sponsor);
    let pi = polity_of(sim, s);
    let pop = sim.people_mut_for_tests();
    pop.polities[pi]
        .gathering
        .as_mut()
        .expect("called for tomorrow")
        .stakes = homes
        .iter()
        .enumerate()
        .map(|(i, h)| (h.0, if i % 4 == 2 { 0.0 } else { AT_STAKE }))
        .collect();
    pop.hear_of_gatherings_called(now, &params);
    pop.word.let_go_of_gone(|p| !away.contains(&p));
    (law, sponsor, away)
}

/// The gathering called of `pi`, whose day has just been lived: who came, having checked that a
/// quorum of the body did and more than the sponsor, that nobody came who had not heard or is no
/// member, and that those who heard weighed it: whoever has something at stake came, and some with
/// nothing stayed at home.
fn those_who_came(sim: &Sim, pi: usize, away: &BTreeSet<PermanentId>) -> Vec<PermanentId> {
    let polity = &sim.people().polities[pi];
    let g = polity.gathering.as_ref().expect("it sat tonight");
    assert_eq!(g.day, sim.now().day_index());
    let claim = sim
        .people()
        .word
        .gathering(polity.settlement, g.day)
        .expect("word of it");
    let (heard, body) = heard_of(sim, pi, claim, away);
    let quorum = polity.body.quorum(body as u32) as usize;
    println!(
        "{} of {} who had heard came, of a body of {body} with a quorum of {quorum}: {:.0} %",
        g.present.len(),
        heard.len(),
        100.0 * g.present.len() as f64 / heard.len().max(1) as f64
    );
    assert!(
        g.present.len() > 1,
        "only the sponsor came: {:?}",
        g.present
    );
    assert!(g.present.len() >= quorum, "{} of {quorum}", g.present.len());
    assert!(
        g.present.iter().all(|p| heard.contains(p)),
        "someone came who had not heard or is no member"
    );
    let staked = |p: &PermanentId| {
        let home = sim.people().person(*p).expect("lives").household;
        g.stake(home) > 0.0
    };
    let stayed: Vec<&PermanentId> = heard
        .iter()
        .filter(|p| g.present.binary_search(p).is_err())
        .collect();
    assert!(!stayed.is_empty(), "nobody stayed at home");
    assert!(
        !stayed.into_iter().any(staked),
        "one with a stake stayed at home"
    );
    g.present.clone()
}

#[test]
fn those_who_heard_of_a_gathering_come_to_it_in_a_household_resolved_day() {
    let (mut sim, s, pi) = one_by_household();
    let (law, sponsor, away) = call_a_gathering(&mut sim, s);
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away);
    assert!(
        came.iter().any(|&p| p != sponsor),
        "someone other than the sponsor came"
    );
    // The next midnight it decides by those who came: no longer for want of a quorum.
    sim.advance_to_midnight().expect("advances");
    let l = sim.people().polities[pi]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("kept");
    let mut stood: Vec<PermanentId> = l.stances.iter().map(|r| r.person).collect();
    stood.sort_unstable();
    assert_eq!(stood, came);
    assert_ne!(
        l.outcome.expect("decided"),
        civ_agents::polity::Outcome::NoQuorum
    );
}

/// A session of trying had in the morning takes none of the evening: nobody can hold a second one,
/// so it is not weighed against the gathering, though here it is worth five times as much (a
/// test's setting).
#[test]
fn who_has_tried_at_something_by_day_still_comes_to_a_gathering_in_a_household_resolved_day() {
    let (mut sim, s, pi) = one_by_household();
    let catalog = &sim.rules().catalog;
    let drying = catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    let meat = catalog.goods.iter().position(|g| g.id == "core:good/meat");
    let meat = meat.expect("meat");
    let (_, _, away) = call_a_gathering(&mut sim, s);
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    let known = &mut rules.catalog.techniques[drying];
    (known.tried_in, known.needs) = (Vec::new(), Vec::new());
    let k = &mut rules.people.knowledge;
    (k.try_gap_days, k.w_try) = (0.0, 20.0);
    (k.trying.hard_gap_days, k.trying.w_least) = (0.0, 20.0);
    // By sessions alone: what everyday work finds is told in the same hours.
    k.experiment_share = 0.0;
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        h.stores[meat] += 500.0;
    }
    let before = sim.people().trying.clone();
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away);
    // A day lived by household is lived, and dated, at the midnight that begins it.
    let midnight = sim.now();
    let tried = |p: &&PermanentId| {
        let p = sim.people().person(**p).expect("lives");
        p.tried == Some(midnight)
    };
    let both = came.iter().filter(tried).count();
    println!("{both} of the {} who came had tried", came.len());
    assert!(2 * both > came.len(), "{both} of {}", came.len());
    // And none of them held a second session in the evening beside it: what is had once leaves the
    // rest of an evening to the others, so they would have come all the same.
    let held = |&p: &PermanentId| sim.people().trying.hours_of(p) - before.hours_of(p);
    let most = came.iter().map(held).fold(0.0, f64::max);
    assert!(most <= 1.0 + 1e-9, "one session: {most} hours");
}

#[test]
fn only_the_bodys_members_come_to_a_gathering_in_a_household_resolved_day() {
    let (mut sim, s, pi) = one_by_household();
    // Only the elders of its households decide here.
    sim.people_mut_for_tests().polities[pi].body.members = civ_agents::polity::Membership::Elders;
    let (_, _, away) = call_a_gathering(&mut sim, s);
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away);
    // Others heard of it and are grown, and none of them is there.
    let today = sim.now().day_index();
    let word = &sim.people().word;
    let claim = word.gathering(s, today).expect("word of it");
    let elders = heard_of(&sim, pi, claim, &away).0;
    let others = grown_households(&sim, s)
        .into_iter()
        .flat_map(|h| h.1)
        .filter(|p| word.has_heard(*p, claim) && !away.contains(p) && !elders.contains(p))
        .count();
    assert!(others > 0, "everyone grown is an elder");
    assert!(came.iter().all(|p| elders.contains(p)));
}

/// Those who come to a gathering keep company there, as in a Detailed day. Nobody sits at the
/// hearth for its own sake here (a test's setting), so the gathering is all the company there is:
/// each who came met someone there, and the hearth's company counts in how they feel after it.
#[test]
fn those_who_come_to_a_gathering_keep_company_in_a_household_resolved_day() {
    let (mut sim, s, pi) = one_by_household();
    let (_, _, away) = call_a_gathering(&mut sim, s);
    for a in &mut sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .activities
    {
        if a.behavior == civ_agents::Behavior::Socialize {
            a.min_age_years = 1_000.0;
        }
    }
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away);
    let today = sim.now().day_index();
    let pop = sim.people();
    let homes = grown_households(&sim, s);
    let met = |p: PermanentId| pop.ties.of(p).iter().any(|t| t.day == today);
    let home_only = sim.rules().people.social.household_quality as f32;
    let (mut there, mut elsewhere) = (Vec::new(), Vec::new());
    for p in homes.into_iter().flat_map(|h| h.1) {
        let company = pop.person(p).expect("lives").company;
        if came.binary_search(&p).is_ok() {
            there.push((met(p), company));
        } else {
            elsewhere.push((met(p), company));
        }
    }
    let met_of = |v: &[(bool, f32)]| v.iter().filter(|x| x.0).count();
    let mean = |v: &[(bool, f32)]| v.iter().map(|x| x.1).sum::<f32>() / v.len() as f32;
    println!(
        "{} of the {} who came met someone, {} of the {} who did not; company {:.3} and {:.3}, a \
         household's {home_only:.3}",
        met_of(&there),
        there.len(),
        met_of(&elsewhere),
        elsewhere.len(),
        mean(&there),
        mean(&elsewhere),
    );
    assert_eq!(met_of(&there), came.len(), "some came and met nobody");
    assert_eq!(met_of(&elsewhere), 0, "the hearth had other company");
    assert!(
        mean(&there) > mean(&elsewhere),
        "an evening among the village counts for less than one at home"
    );
}

/// Whoever comes to a gathering and sits by the hearth besides, that day, keeps one company for all
/// of it: each session's few companions are others than those before them, while there are others.
/// Kept as two companies they would be drawn alike, and the second would meet the first's again.
#[test]
fn one_who_comes_to_a_gathering_and_sits_by_the_hearth_meets_different_people_at_each() {
    let (mut sim, s, pi) = one_by_household();
    let (_, _, away) = call_a_gathering(&mut sim, s);
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away);
    let (midnight, today) = (sim.now(), sim.now().day_index());
    let (pop, activities) = (sim.people(), &sim.rules().catalog.activities);
    // Each one's sessions of company this day, by block.
    let company_of = |p: PermanentId| {
        let mut sessions: Vec<usize> = Vec::new();
        let mut from = None;
        for m in 0..24 * 60 {
            let Some(b) = pop.day_block(p, midnight.plus_minutes(m)) else {
                continue;
            };
            let a = &activities[usize::from(b.def)];
            let company = matches!(
                a.behavior,
                civ_agents::Behavior::Socialize | civ_agents::Behavior::Attend
            );
            if company && !b.asleep && from != Some(b.from) {
                from = Some(b.from);
                sessions.push(usize::from((b.until - b.from) / a.min_minutes.max(1) as u16).max(1));
            }
        }
        sessions
    };
    let there: Vec<PermanentId> = grown_households(&sim, s)
        .into_iter()
        .flat_map(|h| h.1)
        .filter(|&p| !company_of(p).is_empty())
        .collect();
    let companions = sim.rules().people.ties.companions;
    let mut twice = 0;
    for &p in &came {
        let sessions = company_of(p);
        let home = pop.person(p).expect("lives").household;
        let others = there
            .iter()
            .filter(|&&q| pop.person(q).expect("lives").household != home)
            .count();
        let met = pop.ties.of(p).iter().filter(|t| t.day == today).count();
        let want = (companions * sessions.iter().sum::<usize>()).min(others);
        println!("{p}: sessions {sessions:?}, met {met} of {others} others, {want} wanted");
        assert!(met >= want, "{p} met some of them twice over");
        twice += usize::from(sessions.len() > 1);
    }
    assert!(twice > 0, "nobody sat by the hearth besides");
}

/// Nobody has come to a gathering before the evening it sits: a household-resolved day, lived whole
/// at its midnight, holds already who will, and the government page is not told until it opens.
#[test]
fn a_gathering_of_a_household_resolved_day_shows_who_came_only_once_it_opens() {
    let (mut sim, s, pi) = one_by_household();
    let (_, _, away) = call_a_gathering(&mut sim, s);
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away).len() as u32;
    let shown = |sim: &Sim| {
        let payload = civ_sim::frames::government::government_response(sim);
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&payload)
            .expect("a response")
            .body_as_government()
            .expect("the government")
            .polities()
            .expect("polities")
            .get(pi)
            .gathering_present()
    };
    assert_eq!(shown(&sim), 0, "they had come at midnight");
    let doy = civ_land::day_of_year(sim.now().day_index());
    let sunset = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy).1;
    let opens = sunset - civ_agents::needs::EVENING_BEFORE_SUNSET_MIN;
    sim.advance_minutes(opens - 1).expect("advances");
    assert_eq!(shown(&sim), 0, "they had come before it opened");
    sim.advance_minutes(1).expect("advances");
    assert_eq!(shown(&sim), came);
}

/// The two clocks: the evening of a household-resolved day is weighed an hour after sunset
/// (ADR-0032, the amendment of 2026-10-21), when a gathering that opened an hour before it is
/// ending, and what sits at the hearth is asked of at sunset. Asked through the day's own planning
/// at the minute it lives by, so a change of either the hour or `gathering_minutes` is seen here.
#[test]
fn the_evening_a_household_resolved_day_weighs_finds_the_gathering_sitting() {
    let (mut sim, s, pi) = one_by_household();
    let (_, _, away) = call_a_gathering(&mut sim, s);
    sim.advance_to_midnight().expect("advances");
    let came = those_who_came(&sim, pi, &away);
    let claim = sim
        .people()
        .word
        .gathering(s, sim.now().day_index())
        .expect("word of it");
    let at_home = heard_of(&sim, pi, claim, &away)
        .0
        .into_iter()
        .find(|p| !came.contains(p))
        .expect("someone stayed at home");
    let latitude = sim.rules().people.latitude_deg;
    let sunset =
        civ_agents::needs::daylight(latitude, civ_land::day_of_year(sim.now().day_index())).1;
    let attend = |sim: &mut Sim, who: PermanentId| {
        let (at, options) = sim
            .with_ctx_for_tests(|pop, ctx| pop.evening_options_for_tests(ctx, who))
            .expect("lives here");
        let minutes = options
            .iter()
            .find(|o| o.0 == civ_agents::Behavior::Attend)
            .map(|o| o.1);
        (at, minutes)
    };
    let sits = i64::from(sim.rules().people.polity.gathering_minutes);
    let (at, minutes) = attend(&mut sim, at_home);
    assert_eq!(at, sunset + 60, "the evening is weighed at another hour");
    assert_eq!(sits, 120, "a gathering sits for another time");
    assert_eq!(
        minutes.map(i64::from),
        Some(sits - 60),
        "from sunset to its end"
    );
    // One who never heard of it (what was told them at the hearth since let go) is offered nothing.
    sim.people_mut_for_tests()
        .word
        .let_go_of_gone(|p| !away.contains(&p));
    let never = grown_households(&sim, s)
        .into_iter()
        .flat_map(|h| h.1)
        .find(|p| away.contains(p))
        .expect("a grown one kept from word");
    assert_eq!(attend(&mut sim, never).1, None);
}

/// A council's contested poll (ADR-0024 §3) in a household-resolved settlement: some who heard of
/// it come and name their choices, someone stays at home, and nobody comes who had not heard.
#[test]
fn those_who_heard_of_a_poll_come_to_it_in_a_household_resolved_day() {
    use civ_agents::polity::{Body, CustomVersion, Membership, PassRule};
    use civ_agents::seats::{ElectionStage, SeatMethod, Seats};
    let (mut sim, s, pi) = one_by_household();
    // Standing costs nothing here, so about half stand: the field is contested; and the custom's
    // own pull to a poll is weak, so not everyone comes (a test's settings).
    {
        let e = &mut sim
            .rules_mut_for_tests()
            .expect("rules of its own")
            .people
            .elections;
        e.poll_base = -0.5;
        e.sit_cost = 0.0;
        e.w_standing = 0.0;
    }
    let body = Body {
        members: Membership::Seats,
        quorum_share: 0.5,
        pass: PassRule::MoreForThanAgainst,
        seats: Some(Seats {
            n: 2,
            electorate: Membership::Adults,
            method: SeatMethod::Election,
            term_days: 40,
            by_settlement: false,
        }),
    };
    let now = sim.now();
    let first = grown_households(&sim, s)[0].1[0];
    let polity = &mut sim.people_mut_for_tests().polities[pi];
    polity.body = body;
    polity.versions.push(CustomVersion {
        body,
        since: now,
        law: None,
        seized_by: Some(first),
    });
    // To the midnight before the polling day.
    let polls = loop {
        sim.advance_to_midnight().expect("advances");
        let e = sim.people().polities[pi]
            .elections
            .last()
            .expect("an election is called");
        if e.poll_day == sim.now().day_index() + 1 {
            assert_eq!(e.stage, ElectionStage::Standing);
            break e.poll_day;
        }
        assert!(e.poll_day > sim.now().day_index(), "{e:?}");
    };
    let away = out_of_hearing(&sim, s, first);
    sim.people_mut_for_tests()
        .word
        .let_go_of_gone(|p| !away.contains(&p));
    sim.advance_to_midnight().expect("advances");
    let e = sim.people().polities[pi].elections.last().expect("kept");
    assert_eq!((e.stage, e.poll_day), (ElectionStage::Polling, polls));
    let word = &sim.people().word;
    let claim = word.election(s, polls).expect("word of it");
    let heard: BTreeSet<PermanentId> = grown_households(&sim, s)
        .into_iter()
        .flat_map(|h| h.1)
        .filter(|p| word.has_heard(*p, claim) && !away.contains(p))
        .collect();
    println!(
        "{} of {} who had heard polled, {} standing for {} seats: {:.0} %",
        e.ballots.len(),
        heard.len(),
        e.candidates.len(),
        e.seats.n,
        100.0 * e.ballots.len() as f64 / heard.len().max(1) as f64
    );
    assert!(e.ballots.len() > 1, "{:?}", e.ballots);
    assert!(e.ballots.iter().all(|b| heard.contains(&b.0)));
    assert!(e.ballots.len() < heard.len(), "nobody stayed at home");
    // Counted the midnight after, by those ballots.
    sim.advance_to_midnight().expect("advances");
    let polity = &sim.people().polities[pi];
    let e = polity.elections.last().expect("kept");
    assert!(!e.stage.open(), "{:?}", e.stage);
    assert_eq!(polity.seated.len(), 2, "both seats are filled");
}

/// A petition of a faction every adult of settlement `s` belongs to, called for tomorrow, and word
/// of it told to those not `away`: its id and the adults.
fn call_a_petition(
    sim: &mut Sim,
    s: PermanentId,
    pi: usize,
    away: &BTreeSet<PermanentId>,
) -> (PermanentId, Vec<PermanentId>) {
    use civ_agents::word::{Blamed, Claim, ClaimKind};
    let grown: Vec<PermanentId> = grown_households(sim, s)
        .into_iter()
        .flat_map(|h| h.1)
        .collect();
    let organizer = grown[0];
    let (faction, petition, ends) = (
        sim.allocate_id_for_tests(),
        sim.allocate_id_for_tests(),
        sim.allocate_id_for_tests(),
    );
    let now = sim.now();
    let day = now.day_index() + 1;
    let pop = sim.people_mut_for_tests();
    let against = Blamed::Body(pop.polities[pi].id);
    pop.factions.list.push(civ_agents::faction::Faction::found(
        faction, s, against, organizer, now,
    ));
    for &m in &grown {
        pop.factions.join(civ_agents::faction::Member {
            person: m,
            faction,
            since: now.day_index(),
            why: civ_agents::faction::Why::default(),
        });
    }
    pop.factions.petitions.push(civ_agents::faction::Petition {
        id: petition,
        faction,
        settlement: s,
        organizer,
        called: now,
        day,
        policy: 0,
        levy_share: 0.0,
        nominee: None,
        ends,
        came: Vec::new(),
        law: None,
        answered: false,
    });
    let claim = pop.word.make(Claim {
        fire: None,
        event: None,
        id: 0,
        kind: ClaimKind::Petition,
        settlement: s,
        day,
        subject: Some(petition),
        grievance: None,
        suspected: None,
    });
    for &m in grown.iter().filter(|m| !away.contains(m)) {
        pop.word
            .hear(m, claim, now.day_index(), None, Some(organizer));
    }
    (petition, grown)
}

/// A faction's petition (ADR-0017 §3) in a household-resolved settlement: some who heard of it
/// come, and nobody who had not.
#[test]
fn those_who_heard_of_a_petition_come_to_it_in_a_household_resolved_day() {
    let (mut sim, s, pi) = one_by_household();
    let organizer = grown_households(&sim, s)[0].1[0];
    let away = out_of_hearing(&sim, s, organizer);
    let (petition, grown) = call_a_petition(&mut sim, s, pi, &away);
    sim.advance_to_midnight().expect("advances");
    let pop = sim.people();
    let p = pop
        .factions
        .petitions
        .iter()
        .find(|p| p.id == petition)
        .expect("kept");
    let heard = grown.iter().filter(|m| !away.contains(m)).count();
    println!(
        "{} of {heard} who had heard came to the petition: {:.0} %",
        p.came.len(),
        100.0 * p.came.len() as f64 / heard.max(1) as f64
    );
    assert!(p.came.len() > 1, "{:?}", p.came);
    assert!(
        p.came
            .iter()
            .all(|m| grown.contains(m) && !away.contains(m))
    );
}

/// A gathering and a petition of one evening both sit to its end, so in a household-resolved day
/// nobody comes to both, as in a Detailed day nobody can stay through both; each still has its own.
#[test]
fn nobody_comes_to_both_a_gathering_and_a_petition_of_one_evening() {
    let (mut sim, s, pi) = one_by_household();
    // At the content's own pull of custom, so that some weigh the two about alike.
    let custom = sim.rules().people.polity.attend_base;
    call_a_gathering(&mut sim, s);
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .polity
        .attend_base = custom;
    let (petition, _) = call_a_petition(&mut sim, s, pi, &BTreeSet::new());
    sim.advance_to_midnight().expect("advances");
    let pop = sim.people();
    let sat = &pop.polities[pi].gathering.as_ref().expect("sat").present;
    let came = &pop
        .factions
        .petitions
        .iter()
        .find(|p| p.id == petition)
        .expect("kept")
        .came;
    let both: Vec<_> = sat.iter().filter(|p| came.contains(p)).collect();
    println!(
        "{} came to the gathering, {} to the petition, {} to both",
        sat.len(),
        came.len(),
        both.len()
    );
    assert!(sat.len() > 1 && came.len() > 1);
    assert!(both.is_empty(), "{both:?} sat through both");
}

/// A forum's sitting (ADR-0025 §1) in a household-resolved settlement: the elders drawn to a case
/// come and hear it, and nobody else does.
#[test]
fn those_who_hear_a_case_come_to_the_forum_in_a_household_resolved_day() {
    use civ_agents::crime::{Case, CaseStage, Incident, Outcome as Ended};
    use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome};
    let (mut sim, s, pi) = one_by_household();
    // The hearing under test, not the settling: no accused offers.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .crime
        .comply_base = -100.0;
    let hh = grown_households(&sim, s);
    let grown: Vec<PermanentId> = hh.iter().flat_map(|h| h.1.clone()).collect();
    let now = sim.now();
    let day = now.day_index();
    let mut in_force = Vec::new();
    for template in ["core:policy/hear_by_elders", "core:policy/against_taking"] {
        let id = sim.allocate_id_for_tests();
        let policies = &sim.rules().catalog.policies;
        let policy = policies
            .iter()
            .position(|d| d.id == template)
            .expect("core content has it");
        let def = &policies[policy];
        let mut law = Law {
            id,
            policy: policy as u16,
            kind: def.kind,
            levy_share: 0.0,
            holder: None,
            relief_days: 0.0,
            sanction: def.bundles.first().copied().unwrap_or_default(),
            hours: (0, 0),
            status: LawStatus::InForce,
            sponsor: grown[0],
            proposed: now,
            issue: IssueKind::CasesWaiting,
            meets_day: day,
            decided: Some(now),
            outcome: Some(Outcome::Passed),
            eligible: grown.len() as u32,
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
        for &a in &grown {
            law.learn(a, day);
        }
        sim.people_mut_for_tests().polities[pi].laws.push(law);
        in_force.push(id);
    }
    let grain = sim
        .rules()
        .catalog
        .good_index("core:good/grain")
        .expect("in core") as u16;
    let (accuser, accused) = (&hh[0], &hh[1]);
    let pop = sim.people_mut_for_tests();
    let incident = pop.order.incidents.len() as u32 + 1;
    pop.order.incidents.push(Incident {
        id: incident,
        at: now,
        actor: accused.1[0],
        actor_household: accused.0,
        target: accuser.0,
        place: (0.0, 0.0),
        outcome: Ended::Taken,
        goods: vec![(grain, 3.0)],
        kcal: 8_000.0,
        seen_by: vec![accuser.1[0]],
        noticed: true,
        food_days: f32::NAN,
        richer: f32::NAN,
        across: None,
    });
    let case = pop.order.cases.last().map_or(1, |c| c.id + 1);
    pop.order.cases.push(Case {
        id: case,
        incident,
        settlement: s,
        law: in_force[1],
        accuser: accuser.0,
        by: accuser.1[0],
        accused: accused.1[0],
        accused_household: accused.0,
        kcal: 8_000.0,
        leads: vec![accuser.1[0]],
        opened: day,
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
    sim.advance_to_midnight().expect("advances");
    let t = sim.people().polities[pi]
        .sitting
        .clone()
        .expect("the forum sits tonight");
    assert_eq!((t.law, t.day), (in_force[0], day + 1));
    let drawn = &t.cases[0].1;
    println!(
        "{} of the {} drawn came to the forum: {:.0} %",
        t.present.len(),
        drawn.len(),
        100.0 * t.present.len() as f64 / drawn.len().max(1) as f64
    );
    assert!(!t.present.is_empty(), "nobody came of {drawn:?}");
    assert!(t.present.iter().all(|p| drawn.contains(p)));
    let came = t.present.clone();
    // The next midnight those who came hear it.
    sim.advance_to_midnight().expect("advances");
    let c = sim
        .people()
        .order
        .cases
        .iter()
        .find(|c| c.id == case)
        .expect("kept");
    let mut heard_by: Vec<PermanentId> = c.stances.iter().map(|r| r.person).collect();
    heard_by.sort_unstable();
    assert_eq!(heard_by, came);
    assert_ne!(c.stage, CaseStage::Unheard, "{c:?}");
}
