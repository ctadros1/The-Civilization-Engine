//! Observation must expose the actual world and leave its authoritative bytes unchanged.
use civ_sim::{
    NewWorld, Sim,
    observation::{self, Observation},
    persist,
};
use std::path::Path;

fn world() -> Sim {
    let root =
        civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("content");
    let content = civ_content::load(&root).registry.expect("loads");
    Sim::create_for_tests(
        &NewWorld {
            name: "Observation proof".into(),
            seed: 2,
            preset_id: "core:worldgen/river_valley".into(),
            size_cells: 256,
            band_size: 40,
            neighbours: vec![],
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        &content,
        [3; 16],
    )
    .expect("world")
}

#[test]
fn actual_positions_terrain_and_atomic_frames_do_not_change_state() {
    let mut sim = world();
    sim.advance_minutes(2 * 1440).expect("lives");
    let before = persist::encode_sections(&sim);
    let dir = tempfile::tempdir().expect("directory");
    let mut publisher = Observation::in_directory(dir.path(), &sim);
    publisher.poll(&sim);
    let files: Vec<_> = std::fs::read_dir(dir.path())
        .expect("frames")
        .map(|p| p.expect("entry").path())
        .collect();
    assert_eq!(files.len(), 1);
    let bytes = std::fs::read(&files[0]).expect("frame");
    assert!(bytes.len() < 2_000_000);
    let frame: serde_json::Value = serde_json::from_slice(&bytes).expect("JSON");
    assert_eq!(frame["world_id"], sim.meta().world_id_hex());
    assert_eq!(frame["minute"], sim.now().minutes());
    assert_eq!(frame["totals"]["people"], sim.people().living());
    assert_eq!(frame["terrain"]["water"][0], sim.map().water[257]);
    let p = sim.people().people.iter().next().expect("person").1;
    let pos = p.position_at(sim.now().minutes() as f64);
    assert_eq!(frame["people"][0]["id"], p.id.get().to_string());
    assert!((frame["people"][0]["x"].as_f64().expect("x") - f64::from(pos.0)).abs() < 0.001);
    publisher.poll(&sim);
    assert_eq!(publisher.cost().0, 1, "rate limited");
    let after = persist::encode_sections(&sim);
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a.bytes, b.bytes, "section {}", a.index);
    }
    drop(publisher);
    assert!(
        !files[0].exists(),
        "completed publisher no longer looks live"
    );
}

/// The account of what a world holds in memory (live-scale slice L14) counts what a lived world
/// has, each row once, and changes nothing by counting.
#[test]
fn the_memory_account_counts_a_lived_world_and_leaves_it_as_it_was() {
    let mut sim = world();
    sim.advance_minutes(2 * 1440).expect("lives");
    let before = persist::encode_sections(&sim);
    let rows = sim.heap_bytes();
    let row = |name: &str| {
        let of: Vec<usize> = rows.iter().filter(|r| r.0 == name).map(|r| r.1).collect();
        assert_eq!(of.len(), 1, "one row called `{name}`");
        of[0]
    };
    for (name, _) in &rows {
        row(name);
    }
    // Every consideration of every option kept, beside the receipts themselves.
    let (mut receipts, mut terms) = (0, 0);
    for (_, p) in sim.people().people.iter() {
        receipts += p.receipts.len() * size_of::<civ_agents::Receipt>();
        for r in &p.receipts {
            let options = std::iter::once(&r.chosen).chain(&r.runner_up);
            terms += options.map(|s| s.terms.len()).sum::<usize>() * size_of::<civ_agents::Term>();
        }
    }
    assert!(terms > 0, "nobody weighed anything");
    assert!(row("decision receipts") >= receipts + terms);
    // 76 bytes a cell, once this thread has searched for a way.
    assert!(row("route search tables of this thread") >= 76 * sim.map().cell_count());
    for name in [
        "flow counters",
        "yields expected by patch, and shores",
        "chronicle",
    ] {
        assert!(row(name) > 0, "{name}");
    }
    assert!(!Sim::heap_not_counted().is_empty());
    for (a, b) in before.iter().zip(&persist::encode_sections(&sim)) {
        assert_eq!(a.bytes, b.bytes, "section {}", a.index);
    }
}

#[test]
fn observation_does_not_change_future_events_or_advance_chunking() {
    let mut a = world();
    let root =
        civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("content");
    let content = civ_content::load(&root).registry.expect("loads");
    let dir = tempfile::tempdir().expect("directory");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("saves");
    let saved = persist::save(
        &mut a,
        &saves,
        commons_persist::SaveKind::Manual,
        "same start",
    )
    .expect("save");
    let mut b = persist::load(&saved.path, &content).expect("load");
    a.set_speed(civ_sim::SPEED_MAX).expect("speed");
    b.set_speed(civ_sim::SPEED_MAX).expect("speed");
    a.advance_to_midnight().expect("midnight");
    b.advance_to_midnight().expect("midnight");
    a.advance_minutes(30 * 1440).expect("lives");
    for _ in 0..30 {
        let _ = observation::snapshot(&b);
        b.advance_minutes(1440).expect("lives");
    }
    for (a, b) in persist::encode_sections(&a)
        .iter()
        .zip(persist::encode_sections(&b))
    {
        assert_eq!(
            a.bytes, b.bytes,
            "observed world diverged in section {}",
            a.index
        );
    }
}

#[test]
fn parallel_instances_of_the_same_saved_world_have_separate_streams() {
    let sim = world();
    let dir = tempfile::tempdir().expect("directory");
    let mut a = Observation::in_directory(dir.path(), &sim);
    let mut b = Observation::in_directory(dir.path(), &sim);
    a.poll(&sim);
    b.poll(&sim);
    let frames: Vec<serde_json::Value> = std::fs::read_dir(dir.path())
        .expect("frames")
        .map(|p| {
            serde_json::from_slice(&std::fs::read(p.expect("entry").path()).expect("bytes"))
                .expect("JSON")
        })
        .collect();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0]["world_id"], frames[1]["world_id"]);
    assert_ne!(frames[0]["stream_id"], frames[1]["stream_id"]);
    drop(a);
    assert_eq!(std::fs::read_dir(dir.path()).expect("frames").count(), 1);
}

#[test]
fn disabled_and_failed_publishers_do_not_stop_the_world() {
    let sim = world();
    let mut disabled = Observation::default();
    disabled.poll(&sim);
    assert_eq!(disabled.cost().0, 0);
    let file = tempfile::NamedTempFile::new().expect("file");
    let mut broken = Observation::in_directory(file.path(), &sim);
    broken.poll(&sim);
    assert!(!broken.enabled());
    assert_eq!(broken.cost().0, 0);
}
