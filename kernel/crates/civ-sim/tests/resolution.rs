//! A resolution per settlement (M9a slice DF, ADR-0032 §1, §3): a settlement switched to
//! household resolution has its people parked at a midnight and lives its day then; the switch
//! changes nobody, no holding and no good the books do not account for; a save of such a world
//! lives on as if never saved once the setting is made again; and a settlement brought back takes
//! up its day.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::Behavior;
use civ_agents::person::Flow;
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

/// The blocks person `id`'s day was lived in, in order, as the observer is shown them; `sim`
/// stands at the midnight that lived it.
fn blocks_of(sim: &Sim, id: PermanentId) -> Vec<civ_agents::population::DayBlock> {
    let midnight = sim.now();
    let mut out: Vec<civ_agents::population::DayBlock> = Vec::new();
    for m in 0..MINUTES_PER_DAY {
        if let Some(b) = sim.people().day_block(id, midnight.plus_minutes(m))
            && out.last() != Some(b)
        {
            out.push(*b);
        }
    }
    out
}

/// Trips settlement `s`'s residents have set off on this year for any of `purposes`, and their
/// minutes.
fn trips_for(sim: &Sim, s: PermanentId, purposes: &[Behavior]) -> (u32, f64) {
    let year = sim.now().date().year;
    let Some(y) = sim.people().travel.years.get(&(year, s)) else {
        return (0, 0.0);
    };
    purposes
        .iter()
        .filter_map(|b| Behavior::ALL.iter().position(|x| x == b))
        .filter_map(|code| y.purposes.get(&(code as u8)))
        .fold((0, 0.0), |(n, m), t| (n + t.trips, m + t.minutes))
}

/// The minutes person `id`'s walk from `from` to `to` is planned to take in `sim` now, as a
/// step of their activity would set off on it.
fn walk_minutes(sim: &mut Sim, id: PermanentId, from: (f32, f32), to: (f32, f32)) -> f64 {
    if let Some((_, p)) = sim
        .people_mut_for_tests()
        .people
        .iter_mut()
        .find(|(_, p)| p.id == id)
    {
        p.pos = from;
    }
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.walk_for_tests(ctx, id, to)));
    let p = sim.people().person(id).expect("lives");
    (p.act.step_ends.minutes() - sim.now().minutes()) as f64
}

/// A stay away from home: who, from where (home), to where.
type Stay = (PermanentId, (f32, f32), (f32, f32));

/// Lives the second settlement's days household-resolved, `lead` days and then `days` more, and
/// checks that each stay for `purposes` away from home walks out once and home once, however many
/// repetitions its block holds: two trips a stay, of the minutes the walk there and back takes
/// within a fifth. (A walk is timed by the route cached when it was first found, on the ground as
/// it was then; the probe, a copy of the day's end, finds it afresh on ground worn since. A walk
/// home left out or walked each repetition would be half or twice.) The stays are the day's trips
/// from home to where blocks of `purposes` were shown, which also counts a block a full part
/// leaves unshown. Returns the stays checked, the blocks shown on the days checked, and how many
/// blocks lasted `at_least` minutes.
fn one_stay_a_block(
    purposes: &[Behavior],
    lead: i64,
    days: usize,
    at_least: u16,
) -> (usize, usize, usize) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let mut sim = two_settlements();
    let s = second(&sim);
    sim.set_household_resolved([s]);
    sim.advance_to_midnight().expect("advances");
    if lead > 0 {
        sim.advance_minutes(lead * MINUTES_PER_DAY)
            .expect("advances");
        sim.advance_to_midnight().expect("advances");
    }
    let catalog = sim.rules().catalog.clone();
    let (mut blocks, mut shown_all, mut long) = (0usize, 0usize, 0usize);
    for day in 0..days {
        let before = trips_for(&sim, s, purposes);
        sim.advance_to_midnight().expect("advances");
        let after = trips_for(&sim, s, purposes);
        let (trips, minutes) = (after.0 - before.0, after.1 - before.1);
        let map = sim.map().clone();
        let place = |at: (f32, f32)| {
            civ_agents::travel::going_place(
                civ_agents::population::cell_of(&map, at) as u32,
                map.width,
            )
        };
        // A household whose door stands in a flood is taken home to the hearth, as a weighing
        // has it: its stays end there, and the day is not this check's.
        let flooded = residents(&sim, s).iter().any(|&id| {
            let people = sim.people();
            let p = people.person(id).expect("lives");
            let home = people.household(p.household).expect("household").home;
            let cell = civ_agents::population::cell_of(&map, home);
            sim.land().flood_depths.get(cell).is_some_and(|&d| d > 0.0)
        });
        // Where the blocks of these purposes shown were lived away from home, by place.
        let mut places: std::collections::BTreeMap<u32, (f32, f32)> = Default::default();
        let mut shown = 0usize;
        for id in residents(&sim, s) {
            let home = {
                let people = sim.people();
                let p = people.person(id).expect("lives");
                people.household(p.household).expect("household").home
            };
            for b in blocks_of(&sim, id) {
                let of = catalog
                    .activities
                    .get(usize::from(b.def))
                    .map(|a| a.behavior);
                if !b.asleep && of.is_some_and(|x| purposes.contains(&x)) && b.at != home {
                    places.insert(place(b.at), b.at);
                    shown += 1;
                    if b.until - b.from >= at_least {
                        long += 1;
                    }
                }
            }
        }
        if flooded {
            eprintln!("day {day}: a door stands in a flood");
            continue;
        }
        // Each stay lived there sets off from home once (the day's trips from home, which count
        // the blocks a full part leaves unshown as well): who, from where, to where.
        let stays: Vec<Stay> = sim
            .people()
            .travel
            .going_today
            .iter()
            .filter_map(|&(id, to)| {
                let at = *places.get(&to)?;
                let people = sim.people();
                let p = people.person(id)?;
                Some((id, people.household(p.household)?.home, at))
            })
            .collect();
        assert!(
            stays.len() >= shown,
            "{shown} blocks of {purposes:?} shown away from home, {} set off for",
            stays.len()
        );
        let mut probe = load(&save(&mut sim, dir.path(), &format!("probe-{day}")));
        let due: f64 = stays
            .iter()
            .map(|&(id, home, at)| {
                walk_minutes(&mut probe, id, home, at) + walk_minutes(&mut probe, id, at, home)
            })
            .sum();
        eprintln!(
            "day {day}: {shown} blocks of {purposes:?} shown away, {} stays, {trips} trips of \
             {minutes:.0} minutes; there and back {due:.0}",
            stays.len()
        );
        assert_eq!(
            trips as usize,
            2 * stays.len(),
            "{} stays for {purposes:?} away from home walk out once and home once each, not in \
             {trips} trips",
            stays.len()
        );
        assert!(
            (minutes - due).abs() <= 0.2 * due,
            "{} blocks of {purposes:?} walked {minutes:.0} minutes; there and back is {due:.0}",
            stays.len()
        );
        blocks += stays.len();
        shown_all += shown;
    }
    (blocks, shown_all, long)
}

#[test]
fn a_household_resolved_block_at_the_hearth_walks_out_once_and_home_once() {
    // Plan §9, "The household day keeps no company" (the walk home from the hearth): a block at
    // the hearth was lived as a trip from home a repetition and never walked back, as parking puts
    // its taker home; a Detailed day chains its hearth sessions and walks home once. Its
    // repetitions are lived in one stay: out once, its sessions back to back, home once.
    let hearth = [
        Behavior::Socialize,
        Behavior::Attend,
        Behavior::Poll,
        Behavior::Petition,
    ];
    // Two sessions of an hour or more: a block of several repetitions. (A block at the hearth may
    // be cut from view by a part its shares fill, so stays may outnumber the blocks shown.)
    let (stays, _, long) = one_stay_a_block(&hearth, 0, 3, 120);
    assert!(stays > 0, "they keep company at the hearth");
    assert!(long > 0, "some block at the hearth holds several sessions");
}

#[test]
fn a_household_resolved_block_at_a_field_away_walks_out_once_and_home_once() {
    // As at the hearth, a field away from home is worked in one stay a block: out once, the
    // block's sessions back to back, home once, not a trip there and back each session. Each
    // block of hours a field away is shown here, so there is one stay to each block shown.
    let (stays, shown, _) = one_stay_a_block(&[Behavior::Farm], 30, 20, u16::MAX);
    assert!(stays > 0, "they work fields away from home");
    assert_eq!(
        stays, shown,
        "one walk out from home to each block a field away"
    );
}
