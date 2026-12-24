//! A world loaded from a save goes on as the world never saved does (ADR-0011 §3), when rows of
//! its tables have been given to someone else before the save as when none has.
//!
//! People and households live in rows, and a row freed by a death or a household's end is the next
//! one filled. Households are lived in the order of their rows.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::persist::{self, SECTION_META};
use civ_sim::{NewWorld, SPEED_1X, SPEED_MAX, Sim};
use commons_persist::{SaveDir, SaveKind};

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

/// How a world is lived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Detailed,
    Accelerated,
    HouseholdResolved,
}

/// What happened before the save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Before {
    /// Nobody died and nobody came: every row holds who it was first given to.
    Nothing,
    /// A household died out and a family came, taking up its rows.
    HouseholdReplaced,
    /// Someone died and a child was born into their row.
    PersonReplaced,
    /// A household died out and nobody has come yet: its rows are free.
    HouseholdGone,
}

/// A founding band with some families sent to it, lived ten days to a midnight.
fn village() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Alike".to_owned(),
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
    sim.send_families_to_hearth(4);
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    sim
}

fn household_rows(sim: &Sim) -> Vec<PermanentId> {
    sim.people().households.iter().map(|(_, h)| h.id).collect()
}

fn person_rows(sim: &Sim) -> Vec<PermanentId> {
    sim.people().people.iter().map(|(_, p)| p.id).collect()
}

/// The first household of the second row or later that has people in it, dies out.
fn a_household_dies_out(sim: &mut Sim) {
    let (id, members) = sim
        .people()
        .households
        .iter()
        .skip(1)
        .map(|(_, h)| (h.id, h.members.clone()))
        .find(|(_, m)| !m.is_empty())
        .expect("a household with people");
    for m in members {
        sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, m));
    }
    assert!(sim.people().household(id).is_none(), "the household ended");
}

fn a_family_comes(sim: &mut Sim) {
    let hearth = sim.land().settlements[0].hearth_m;
    sim.spawn_family(hearth).expect("a family arrives");
}

fn someone_dies_and_a_child_is_born(sim: &mut Sim) {
    let people = sim.people();
    let lone = people
        .people
        .iter()
        .map(|(_, p)| p)
        .find(|p| {
            p.partner.is_none()
                && people
                    .household(p.household)
                    .is_some_and(|h| h.members.len() > 2)
        })
        .expect("someone unpartnered")
        .id;
    sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, lone));
    let mother = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .find(|p| p.sex == civ_agents::Sex::Female && p.partner.is_some())
        .expect("a wife")
        .id;
    sim.with_ctx_for_tests(|people, ctx| people.give_birth_for_tests(ctx, mother))
        .expect("a child is born");
}

fn live_a_day(sim: &mut Sim) {
    sim.advance_to_midnight().expect("advances");
}

/// The sections that differ, `meta` (which names the save a world came from) aside.
fn differing(a: &Sim, b: &Sim) -> Vec<String> {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    if a.len() != b.len() {
        return vec![format!("{} sections against {}", a.len(), b.len())];
    }
    a.iter()
        .zip(&b)
        .filter(|(x, y)| x.tag != SECTION_META && (x.tag != y.tag || x.bytes != y.bytes))
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

/// Makes the village, has `before` happen in it, saves it, and lives the world saved and loaded
/// beside the one that went on for `days` days; the first day they differ, and in what.
fn first_difference(way: Way, before: Before, days: u32) -> Option<(u32, Vec<String>)> {
    let mut sim = village();
    match way {
        Way::Detailed => sim.set_speed(SPEED_1X).expect("1x"),
        Way::Accelerated => sim.set_speed(SPEED_MAX).expect("Max"),
        Way::HouseholdResolved => {
            sim.set_speed(SPEED_MAX).expect("Max");
            let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
            sim.set_household_resolved(all);
        }
    }
    live_a_day(&mut sim);
    let in_order = |rows: &[PermanentId]| rows.windows(2).all(|w| w[0] < w[1]);
    eprintln!("{way:?} {before:?}: before: households {:?} people in order {}", household_rows(&sim).len(), in_order(&person_rows(&sim)) && in_order(&household_rows(&sim)));
    match before {
        Before::Nothing => {}
        Before::HouseholdReplaced => {
            a_household_dies_out(&mut sim);
            a_family_comes(&mut sim);
            assert!(!in_order(&household_rows(&sim)), "a row was reused");
        }
        Before::PersonReplaced => {
            someone_dies_and_a_child_is_born(&mut sim);
            assert!(!in_order(&person_rows(&sim)), "a row was reused");
        }
        Before::HouseholdGone => a_household_dies_out(&mut sim),
    }
    live_a_day(&mut sim);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "alike").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    if way == Way::HouseholdResolved {
        // Never saved: set again, as the host does.
        loaded.set_household_resolved(sim.household_resolved().clone());
    }
    assert_eq!(differing(&sim, &loaded), Vec::<String>::new(), "at the save");
    let mut first = None;
    for day in 1..=days {
        if before == Before::HouseholdGone && day == 3 {
            a_family_comes(&mut sim);
            a_family_comes(&mut loaded);
        }
        live_a_day(&mut sim);
        live_a_day(&mut loaded);
        let d = differing(&sim, &loaded);
        if !d.is_empty() {
            first = Some((day, d));
            break;
        }
    }
    eprintln!("{way:?} {before:?} {days}: {first:?}; pop {}", sim.people().people.len());
    first
}

#[test]
fn explore() {
    let days: u32 = std::env::var("ALIKE_DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(30);
    std::thread::scope(|s| {
        for way in [Way::Detailed, Way::Accelerated, Way::HouseholdResolved] {
            s.spawn(move || {
                for before in [Before::Nothing, Before::HouseholdReplaced, Before::PersonReplaced, Before::HouseholdGone] {
                    first_difference(way, before, days);
                }
            });
        }
    });
}
