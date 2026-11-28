//! Where a household that gives up goes, slice 1 (`docs/briefs/giving-up-plans.md`, the owner's
//! choices of 2026-11-28; ADR-0018 §3, §5 and ADR-0032 §1, §4 as amended): the saved state it
//! adds, and the scenes of brief §6's checklist.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::giving_up::{MoveTo, Mover, MoverState, PendingMove};
use civ_agents::places::{ExitHow, FoodHow, PlaceHow};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{DEFAULT_ZSTD_LEVEL, SaveDir, SaveKind};

const PRESET: &str = "core:worldgen/river_valley";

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

/// World `seed` of `band` people and a neighbour of each of `neighbours`, its founding groups
/// knowing where each other camped if `known`.
fn world_knowing(seed: u64, band: u32, neighbours: &[u32], known: bool) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Giving up".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: neighbours.to_vec(),
            neighbours_known: known,
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// The households of settlement `s`, in id order, with their members.
fn households_in(sim: &Sim, s: PermanentId) -> Vec<(PermanentId, Vec<PermanentId>)> {
    let mut out: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(s) && !x.members.is_empty())
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    out.sort();
    out
}

fn temp_saves(name: &str) -> (tempfile::TempDir, SaveDir) {
    let dir = tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    (dir, saves)
}

/// A world of two settlements whose first household holds a dated impression of the second told
/// it, two exits and a move under way to the second.
fn world_with_a_move() -> (Sim, PermanentId) {
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (household, members) = households_in(&sim, a)[0].clone();
    let width = sim.map().width;
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    assert!(pop.known_places.knows(household, b));
    pop.known_places.hear_food(household, b, 0.7, day - 3);
    pop.known_places
        .learn_exit(household, 5, day - 9, ExitHow::Walked, None, width, 8);
    pop.known_places.learn_exit(
        household,
        width * 40,
        day,
        ExitHow::Told,
        Some(members[0]),
        width,
        8,
    );
    pop.moves.insert(
        household,
        PendingMove {
            to: MoveTo::Settlement(b),
            day,
            pace: 0.8,
            food_kcal: 12_345.5,
            water_kg: 4.5,
            movers: members
                .iter()
                .enumerate()
                .map(|(i, &person)| Mover {
                    person,
                    state: MoverState::ALL[i % 4],
                    carrier: i % 2 == 0,
                })
                .collect(),
        },
    );
    (sim, household)
}

#[test]
fn exits_known_moves_under_way_and_dated_impressions_save_and_load_exactly() {
    let (mut sim, household) = world_with_a_move();
    let (_dir, saves) = temp_saves("giving-up-save-");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "moving").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().known_places, sim.people().known_places);
    assert_eq!(loaded.people().moves, sim.people().moves);
    let b = sim.land().settlements[1].id;
    let k = loaded
        .people()
        .known_places
        .of(household)
        .iter()
        .find(|k| k.settlement == b)
        .copied()
        .expect("known");
    assert_eq!(
        (k.food, k.food_how),
        (Some(0.7), FoodHow::Told),
        "told, as it was"
    );
    assert_eq!(loaded.people().known_places.exits_of(household).len(), 2);
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    assert_eq!(x.len(), y.len());
    for (p, q) in x.iter().zip(&y) {
        assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
    }
}

#[test]
fn a_schema_220_save_dates_its_impressions_by_the_last_visit_as_seen_and_knows_no_exit() {
    // Before schema 221 an impression had no day and was always a member's sight (the giving-up
    // brief §5): it loads dated by the last visit, else by the day the place was last known.
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let homes = households_in(&sim, a);
    let (visited, unvisited) = (homes[0].0, homes[1].0);
    {
        let pop = sim.people_mut_for_tests();
        pop.known_places.went(visited, b, 40, Some(0.25));
        pop.known_places
            .learn(unvisited, b, 50, PlaceHow::Seen, None);
        pop.known_places.saw_on_leaving(unvisited, b, 0.75, 55);
        for list in pop.known_places.known.values_mut() {
            for k in list.iter_mut() {
                // A schema-220 save held neither.
                k.food_day = None;
                k.food_how = FoodHow::Told;
            }
        }
        pop.known_places.exits.clear();
        pop.moves.clear();
    }
    let (_dir, saves) = temp_saves("giving-up-220-");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old").expect("saves");
    let mut info =
        commons_persist::SnapshotReader::open_file(&saved.path, commons_persist::Limits::default())
            .expect("opens")
            .info()
            .clone();
    info.schema_version = persist::SCHEMA_V220;
    let (_old, old) = temp_saves("giving-up-220b-");
    let path = commons_persist::publish_file(
        old.path(),
        "g0000000001-manual.tcesave",
        &info,
        &persist::encode_sections(&sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let mut loaded = persist::load(&path, content()).expect("a schema-220 save loads");
    let known = |h: PermanentId| {
        loaded
            .people()
            .known_places
            .of(h)
            .iter()
            .find(|k| k.settlement == b)
            .copied()
            .expect("known")
    };
    let k = known(visited);
    assert_eq!((k.food_day, k.food_how), (Some(40), FoodHow::Seen));
    let k = known(unvisited);
    assert_eq!(
        k.food_day,
        Some(k.last),
        "dated by the day it was last known"
    );
    assert_eq!(k.food_how, FoodHow::Seen);
    assert!(loaded.people().known_places.exits.is_empty());
    assert!(loaded.people().moves.is_empty());
    loaded.advance_minutes(24 * 60).expect("goes on");
}
