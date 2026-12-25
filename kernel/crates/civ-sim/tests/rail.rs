//! Track laid by work (M10b slice DV, second part; ADR-0034 §2; the rail brief §1.1): a line is
//! begun as a way serving wagons alone, its bed graded to its ruling grade; its keeper's people lay
//! it hour by hour, each hour taking its share of the timber from their store, and it carries
//! wagons only once it is whole. It is saved and loaded with its way, and walkers' wear never
//! holds it.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::ways::{RAIL, Surface};
use civ_sim::{NewWorld, Sim, persist};
use civ_world::WATER_LAND;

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

/// A village of world `seed`, with a fixed identity so it lives the same life every run.
fn village(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Rails".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [9; 16],
    )
    .expect("generates")
}

/// The hearth's cell and a dry cell `n` cells from it, east or west (whichever runs dry longer).
fn ends_from_hearth(sim: &Sim, n: i64) -> (u32, u32) {
    let map = sim.map();
    let (x, y) = sim.land().settlements[0].hearth_m;
    let (cx, cy) = ((x / map.cell_size_m) as i64, (y / map.cell_size_m) as i64);
    let dry = |step: i64| {
        (0..=n)
            .map(|k| cx + step * k)
            .take_while(|&c| c >= 0 && c < i64::from(map.width))
            .map(|c| (cy * i64::from(map.width) + c) as u32)
            .take_while(|&cell| map.water[cell as usize] == WATER_LAND)
            .count()
    };
    let step = if dry(1) >= dry(-1) { 1 } else { -1 };
    let reach = (dry(step) as i64 - 1).min(n);
    assert!(reach >= 8, "a run of dry land from the hearth");
    let from = (cy * i64::from(map.width) + cx) as u32;
    (from, (cy * i64::from(map.width) + cx + step * reach) as u32)
}

fn first_household(sim: &Sim) -> PermanentId {
    sim.people()
        .households
        .iter()
        .map(|(_, h)| h.id)
        .min()
        .expect("a household")
}

fn set_timber(sim: &mut Sim, household: PermanentId, kg: f64) {
    let timber = sim
        .rules()
        .catalog
        .good_index("core:good/timber")
        .expect("timber");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores[timber] = kg;
        }
    }
}

fn timber_held(sim: &Sim, household: PermanentId) -> f64 {
    let timber = sim
        .rules()
        .catalog
        .good_index("core:good/timber")
        .expect("timber");
    sim.people().household(household).expect("household").stores[timber]
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same.
fn saves_alike(sim: &mut Sim) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "rails").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    let (a, b) = (
        persist::encode_sections(sim),
        persist::encode_sections(&loaded),
    );
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
    assert_eq!(sim.land().ways, loaded.land().ways);
}

#[test]
fn a_line_is_laid_by_its_keepers_work_and_timber_and_carries_wagons_once_whole() {
    let mut sim = village(3);
    let household = first_household(&sim);
    let (from, to) = ends_from_hearth(&sim, 16);
    let ruling = 0.003;
    let id = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(
                ctx, household, from, to, 1.0, ruling,
            )
        })
        .expect("a line begun");
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == id)
        .cloned()
        .expect("the line");
    // A way serving wagons alone, of timber track on a bed two metres wide, marked out only.
    assert_eq!(way.modes, RAIL);
    let s = &way.segments[0];
    assert_eq!(s.surface, Surface::Track);
    assert_eq!((s.cells[0], *s.cells.last().expect("cells")), (from, to));
    assert!((s.corridor_m - 2.0).abs() < 1e-6, "{s:?}");
    assert!(s.usable_m < 0.1 && s.built_m < 0.1);
    let track = way.track.clone().expect("its track");
    assert_eq!(track.bed.len(), s.cells.len());
    let map = sim.map();
    let runs = civ_land::rail::runs(&s.cells, map.width, f64::from(map.cell_size_m));
    for (pair, run) in track.bed.windows(2).zip(&runs[1..]) {
        assert!(
            f64::from((pair[1] - pair[0]).abs()) <= ruling * run + 1e-4,
            "the bed keeps its ruling grade: {:?}",
            track.bed
        );
    }
    let length: f64 = runs.iter().sum();
    assert!((f64::from(track.good_kg) - 50.0 * length).abs() < 1.0);
    assert!(f64::from(track.labour_h) >= 1.5 * length - 1e-3);
    // Walkers' wear never holds it.
    let day = sim.now().day_index();
    let params = sim.rules().land.paths;
    let held = sim.land().ways.holds(day, &params);
    assert!(
        s.cells
            .iter()
            .all(|c| held.binary_search_by_key(c, |h| h.0).is_err())
    );
    // With no timber, no hours lay any of it.
    set_timber(&mut sim, household, 0.0);
    let work = |sim: &mut Sim, hours: f64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, household, id, hours));
    };
    work(&mut sim, 10.0);
    let built = |sim: &Sim| {
        let w = sim
            .land()
            .ways
            .list
            .iter()
            .find(|w| w.id == id)
            .expect("line");
        (w.segments[0].built_m, w.segments[0].usable_m)
    };
    assert!(built(&sim).0 < 0.1, "nothing laid without timber");
    // Half its timber lays half of it, and is used up.
    let half = f64::from(track.good_kg) / 2.0;
    set_timber(&mut sim, household, half);
    work(&mut sim, f64::from(track.labour_h));
    let (b, u) = built(&sim);
    assert!((b - (0.05 + 1.95 / 2.0)).abs() < 0.01, "half laid: {b}");
    assert!(u < 0.1, "not yet usable while part laid: {u}");
    assert!(
        timber_held(&sim, household) < 1e-3,
        "{}",
        timber_held(&sim, household)
    );
    // Saved and loaded part laid, it is the same line.
    saves_alike(&mut sim);
    // The observer is shown it as a wagonway of its gauge and grade, half laid.
    let (gauge, grade, laid, words) = line_seen(&sim, id);
    assert!(
        (gauge - 1.0).abs() < 1e-6 && f64::from(grade) <= ruling + 1e-4,
        "{grade}"
    );
    assert!((laid - 0.5).abs() < 0.01, "{laid}");
    assert!(
        words.starts_with("Wagonway of ")
            && words.contains("gauge 1.0 m")
            && words.contains("% laid"),
        "{words}"
    );
    let laid_entries = |sim: &Sim| {
        sim.people()
            .chronicle
            .iter()
            .filter(|e| e.kind == civ_agents::ChronicleKind::LineLaid)
            .count()
    };
    assert_eq!(laid_entries(&sim), 0);
    let told = |sim: &Sim| {
        civ_sim::look::installed(sim, None)
            .into_iter()
            .find(|m| m.key == "track_line")
            .map(|m| (m.standing, m.in_use))
    };
    assert_eq!(told(&sim), None, "half a line is no line");
    // The rest of its timber and hours finish it, and then it carries wagons.
    set_timber(&mut sim, household, half + 100.0);
    work(&mut sim, f64::from(track.labour_h));
    let (b, u) = built(&sim);
    assert!((b - 2.0).abs() < 1e-3 && (u - 2.0).abs() < 1e-3, "{b} {u}");
    assert!((timber_held(&sim, household) - 100.0).abs() < 1.0);
    // Finished, it is chronicled once and shown laid.
    assert_eq!(laid_entries(&sim), 1);
    assert_eq!(told(&sim), Some((1, Some(0))), "laid, with nothing on it");
    work(&mut sim, 5.0);
    assert_eq!(laid_entries(&sim), 1);
    let (_, _, laid, words) = line_seen(&sim, id);
    assert!(
        (laid - 1.0).abs() < 1e-6 && words.contains(", laid;"),
        "{words}"
    );
    saves_alike(&mut sim);
}

/// Line `id` as the observer's ways layer shows it: its gauge, grade, share laid and words.
fn line_seen(sim: &Sim, id: PermanentId) -> (f32, f32, f32, String) {
    let bytes = civ_sim::frames::ways::ways_response(sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let way = response
        .body_as_ways()
        .expect("ways")
        .ways()
        .expect("a list")
        .iter()
        .find(|w| w.id() == id.get())
        .expect("the line");
    assert_eq!(way.modes(), RAIL);
    (
        way.gauge_m(),
        way.ruling(),
        way.laid(),
        way.words().unwrap_or_default().to_owned(),
    )
}

/// Line `id`'s terms as the observer's ways layer shows them (M10b slice DX): whether its ends are
/// stations, its runs a day, fare, kg, rides and goods brought a day, and its words.
fn line_terms_seen(sim: &Sim, id: PermanentId) -> (bool, u8, f32, u32, f32, String) {
    let bytes = civ_sim::frames::ways::ways_response(sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let way = response
        .body_as_ways()
        .expect("ways")
        .ways()
        .expect("a list")
        .iter()
        .find(|w| w.id() == id.get())
        .expect("the line");
    (
        way.stations(),
        way.runs_a_day(),
        way.fare_kg(),
        way.riders(),
        way.freight_kg_day(),
        way.words().unwrap_or_default().to_owned(),
    )
}

/// The locomotive content's index.
fn engine_vehicle(sim: &Sim) -> usize {
    sim.rules()
        .catalog
        .vehicles
        .iter()
        .position(|v| v.id == "core:vehicle/locomotive")
        .expect("the locomotive")
}

#[test]
fn runs_on_a_laid_line_are_timed_by_its_bed_meet_at_its_loop_and_are_saved_where_they_are() {
    use civ_land::trains::{self, Run, RunState, Train};
    let mut sim = village(3);
    let household = first_household(&sim);
    let (from, to) = ends_from_hearth(&sim, 16);
    let id = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(
                ctx, household, from, to, 1.0, 0.003,
            )
        })
        .expect("a line begun");
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == id)
        .cloned()
        .expect("the line");
    let track = way.track.clone().expect("its track");
    let cells = &way.segments[0].cells;
    let map = sim.map();
    let runs = civ_land::rail::runs(cells, map.width, f64::from(map.cell_size_m));
    // The core's locomotive with 10 t behind it.
    let def = sim.rules().catalog.vehicles[engine_vehicle(&sim)].clone();
    let engine = def.engine.expect("an engine");
    let train = Train {
        power_w: def.power_w,
        pull_n: def.pull_n,
        top_m_s: engine.top_speed_m_s,
        mass_kg: def.tare_kg + 10_000.0,
        c: def.rail_resistance,
    };
    // A loop halfway: two block sections.
    let half = (cells.len() / 2) as u32;
    sim.land_mut_for_tests().runs.add_loop(id, half);
    let sections = trains::sections(sim.land().runs.loops_of(id), cells.len());
    assert_eq!(sections.len(), 2);
    let out = trains::step_seconds(&track.bed, &runs, &train, false).expect("it runs out");
    let home = trains::step_seconds(&track.bed, &runs, &train, true).expect("and back");
    // On a bed within 0.3 %, the train runs the whole way at its top speed.
    let length: f64 = runs.iter().sum();
    assert!((out.iter().sum::<f64>() - length / 2.2).abs() < 1e-6);
    let start = sim.now().minutes();
    let make = |sim: &mut Sim, back: bool, secs: &[f64]| {
        let run_id = sim.allocate_id_for_tests();
        let run = Run {
            id: run_id,
            way: id,
            back,
            engine: sim.allocate_id_for_tests(),
            owner: household,
            cars: Vec::new(),
            legs: trains::legs(secs, &sections, back),
            leg: 0,
            state: RunState::Arrived { at: 0 },
            load_kg: 5_000.0,
        };
        sim.land_mut_for_tests().runs.depart(run, start);
        run_id
    };
    let a = make(&mut sim, false, &out);
    let b = make(&mut sim, true, &home);
    // Each half of so short a line takes them a minute: setting off, each holds the section at
    // its end; a minute on, they have met at the loop and each holds the other's.
    let legs: Vec<_> = sim
        .land()
        .runs
        .list
        .iter()
        .map(|r| r.legs.clone())
        .collect();
    assert_eq!(legs, vec![vec![(0, 1), (1, 1)], vec![(1, 1), (0, 1)]]);
    sim.land_mut_for_tests().runs.advance(start);
    assert_eq!(sim.land().runs.held_by(id, 0), Some(a));
    assert_eq!(sim.land().runs.held_by(id, 1), Some(b));
    sim.advance_minutes(1).expect("advances");
    let land = sim.land();
    assert_eq!(land.runs.held_by(id, 0), Some(b));
    assert_eq!(land.runs.held_by(id, 1), Some(a));
    // Saved and loaded while both are out, both are where they were.
    saves_alike(&mut sim);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "runs").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.land().runs, sim.land().runs);
    // An hour on, they have met at the loop, passed one at a time, and arrived; neither is gone.
    sim.advance_minutes(60).expect("advances");
    let runs = &sim.land().runs;
    assert_eq!(runs.list.len(), 2);
    assert!(
        runs.list
            .iter()
            .all(|r| matches!(r.state, RunState::Arrived { .. })),
        "{:?}",
        runs.list
    );
}

/// The wagon content's index.
fn wagon_vehicle(sim: &Sim) -> usize {
    sim.rules()
        .catalog
        .vehicles
        .iter()
        .position(|v| v.id == "core:vehicle/wagon")
        .expect("the wagon")
}

#[test]
fn a_wagon_on_a_line_from_the_pit_brings_home_what_the_work_digs() {
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let carry = sim.rules().people.household.carry_kg;
    let seam = contour_seam(&mut sim, home);
    // A session without a wagon opens the pit and brings what one person carries.
    let dig = |sim: &mut Sim, minutes: f64| {
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.dig_and_bring_for_tests(ctx, household, seam, minutes)
        })
    };
    let mut by_hand = 0.0;
    for _ in 0..20 {
        by_hand = dig(&mut sim, 180.0);
        if by_hand > 0.0 {
            break;
        }
    }
    assert!(by_hand > 0.0 && by_hand <= carry + 1e-9, "{by_hand}");
    let pit = sim
        .land()
        .earthworks
        .iter()
        .find(|e| e.kind == civ_land::earth::EarthKind::Pit && e.deposit == Some(seam))
        .map(|e| e.rect.centre_m())
        .expect("a pit");
    // A whole line from beside the pit to beside home, and a wagon at its pit end.
    let cell_of = |at: (f32, f32)| civ_agents::population::cell_of(sim.map(), at) as u32;
    let (pit_cell, home_cell) = (cell_of(pit), cell_of(home));
    let id = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(
                ctx, household, pit_cell, home_cell, 1.0, 0.003,
            )
        })
        .expect("a line from the pit home");
    let need = sim
        .land()
        .ways
        .list
        .iter()
        .find(|x| x.id == id)
        .and_then(|x| x.track.clone())
        .expect("its track");
    set_timber(&mut sim, household, f64::from(need.good_kg) + 1.0);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.way_work_for_tests(ctx, household, id, f64::from(need.labour_h) + 1.0)
    });
    let vehicle = wagon_vehicle(&sim);
    let wagon = sim.with_ctx_for_tests(|_, ctx| {
        civ_agents::population::Population::add_wagon_for_tests(ctx, household, vehicle, pit_cell)
    });
    // The observer is shown the wagon, of its own mode, standing at the pit end.
    let bytes = civ_sim::frames::vehicles::vehicles_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let list = response.body_as_vehicles().expect("vehicles");
    assert_eq!(list.rev(), civ_sim::frames::vehicles::vehicles_rev(&sim));
    let seen = list
        .vehicles()
        .expect("a list")
        .iter()
        .find(|v| v.id() == wagon.get())
        .expect("the wagon");
    assert_eq!((seen.mode(), seen.out_with()), (2, 0));
    let centre = civ_agents::population::cell_centre(sim.map(), pit_cell as usize);
    assert_eq!((seen.x(), seen.y()), centre);
    assert!(
        seen.words().unwrap_or_default().contains("'s wagon"),
        "{:?}",
        seen.words()
    );
    let before = civ_sim::frames::vehicles::vehicles_rev(&sim);
    // Now a session brings what its work digs, far more than a person carries, and the wagon
    // is left at the home end.
    let by_wagon = dig(&mut sim, 180.0);
    assert!(by_wagon > 2.0 * carry, "{by_wagon} against {carry} by hand");
    let at = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|x| x.id == wagon)
        .expect("the wagon")
        .at;
    assert_eq!(at, home_cell);
    assert_ne!(civ_sim::frames::vehicles::vehicles_rev(&sim), before);
    // The line is told among what stands where its keeper lives (breadth slice B04), in use while
    // the wagon stands on it.
    let place = sim.people().household(household).and_then(|h| h.settlement);
    assert!(place.is_some());
    let track = |sim: &Sim, at: Option<PermanentId>| {
        civ_sim::look::installed(sim, at)
            .into_iter()
            .find(|m| m.key == "track_line")
            .map(|m| (m.standing, m.in_use))
    };
    assert_eq!(track(&sim, place), Some((1, Some(1))));
    let words = civ_sim::look::describe_all(&sim).join(" ");
    assert!(words.contains("1 line of track"), "{words}");
    let wagons = std::mem::take(&mut sim.land_mut_for_tests().wagons.list);
    assert_eq!(track(&sim, place), Some((1, Some(0))));
    sim.land_mut_for_tests().wagons.list = wagons;
    // From the home end it goes out empty with the next digger and comes back loaded.
    assert!(dig(&mut sim, 180.0) > 2.0 * carry);
    // Saved and loaded, the wagon stands where it was left.
    saves_alike(&mut sim);
    // A wagon of another gauge carries nothing on this line: one person's load again.
    for x in &mut sim.land_mut_for_tests().ways.list {
        if let Some(t) = x.track.as_mut() {
            t.gauge_m = 1.5;
        }
    }
    let again = dig(&mut sim, 180.0);
    assert!(again <= carry + 1e-9, "{again}");
}

fn stores_of(sim: &Sim, household: PermanentId, id: &str) -> f64 {
    let g = sim.rules().catalog.good_index(id).expect("a good");
    sim.people().household(household).expect("household").stores[g]
}

fn set_store(sim: &mut Sim, household: PermanentId, id: &str, kg: f64) {
    let g = sim.rules().catalog.good_index(id).expect("a good");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores[g] = kg;
        }
    }
}

#[test]
fn an_engine_brings_a_pit_s_digging_home_by_train_burning_coal_by_its_work() {
    use civ_land::trains::RunState;
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let carry = sim.rules().people.household.carry_kg;
    let seam = contour_seam(&mut sim, home);
    let dig = |sim: &mut Sim, minutes: f64| {
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.dig_and_bring_for_tests(ctx, household, seam, minutes)
        })
    };
    for _ in 0..20 {
        if dig(&mut sim, 180.0) > 0.0 {
            break;
        }
    }
    let pit = sim
        .land()
        .earthworks
        .iter()
        .find(|e| e.kind == civ_land::earth::EarthKind::Pit && e.deposit == Some(seam))
        .map(|e| e.rect.centre_m())
        .expect("a pit");
    // A whole line from beside the pit to beside home, with an engine and a wagon at the pit.
    let cell_of = |at: (f32, f32)| civ_agents::population::cell_of(sim.map(), at) as u32;
    let (pit_cell, home_cell) = (cell_of(pit), cell_of(home));
    let id = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(
                ctx, household, pit_cell, home_cell, 1.0, 0.003,
            )
        })
        .expect("a line from the pit home");
    let need = sim
        .land()
        .ways
        .list
        .iter()
        .find(|x| x.id == id)
        .and_then(|x| x.track.clone())
        .expect("its track");
    set_timber(&mut sim, household, f64::from(need.good_kg) + 1.0);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.way_work_for_tests(ctx, household, id, f64::from(need.labour_h) + 1.0)
    });
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, household, v, pit_cell)
        })
    };
    let wagon = add(&mut sim, wagon_v);
    let engine = add(&mut sim, engine_v);
    // A session's digging goes onto the wagon, more than a person carries, and nobody carries
    // it home.
    assert_eq!(dig(&mut sim, 180.0), 0.0, "nothing carried");
    let aboard = |sim: &Sim| {
        sim.people()
            .consignments
            .iter()
            .filter(|c| c.boat == wagon)
            .map(|c| c.stores.iter().sum::<f64>())
            .sum::<f64>()
    };
    let loaded = aboard(&sim);
    assert!(
        loaded > 2.0 * carry,
        "{loaded} aboard against {carry} by hand"
    );
    // With no coal the engine stays.
    set_store(&mut sim, household, "core:good/coal", 0.0);
    let day = sim.now().day_index();
    let account = |sim: &mut Sim, day: i64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, household, day));
    };
    account(&mut sim, day);
    assert!(sim.land().runs.list.is_empty(), "no coal, no run");
    // With coal it sets off home at six, burning what its work takes: the train's weight up
    // each rise of the bed homeward and its rolling resistance, at 3 % of coal's 25.8 MJ/kg.
    set_store(&mut sim, household, "core:good/coal", 50.0);
    account(&mut sim, day);
    let run = sim.land().runs.list.first().cloned().expect("a run home");
    assert_eq!((run.engine, run.cars.clone()), (engine, vec![wagon]));
    assert!((f64::from(run.load_kg) - loaded).abs() < 1e-3);
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == id)
        .cloned()
        .expect("line");
    let cells: Vec<u32> = way.segments.iter().flat_map(|s| s.cells.clone()).collect();
    let map = sim.map();
    let runs = civ_land::rail::runs(&cells, map.width, f64::from(map.cell_size_m));
    let defs = &sim.rules().catalog.vehicles;
    let mass = defs[engine_v].tare_kg + defs[wagon_v].tare_kg + loaded;
    let mut steps: Vec<f64> = runs[1..].to_vec();
    if run.back {
        steps.reverse();
    }
    let work: f64 = civ_land::rail::step_grades(&need.bed, &runs, run.back)
        .iter()
        .zip(&steps)
        .map(|(g, r)| (mass * 9.81 * (0.005 + g)).max(0.0) * r)
        .sum();
    let burned = 50.0 - stores_of(&sim, household, "core:good/coal");
    assert!(
        (burned - work / 0.03 / 25.8e6).abs() < 1e-9,
        "{burned} burned against {work} J of work"
    );
    // Saved and loaded with the run waiting to go, it is the same run.
    saves_alike(&mut sim);
    // By an hour after six it has arrived home; the next accounting unloads the wagon into the
    // store and sends the engine back out light.
    let now = sim.now().minutes();
    let after = (day * 1_440 + 7 * 60 - now).max(1);
    sim.advance_minutes(after).expect("advances");
    assert!(matches!(
        sim.land().runs.list.first().map(|r| r.state),
        Some(RunState::Arrived { .. })
    ));
    let coal_before = stores_of(&sim, household, "core:good/coal");
    account(&mut sim, day);
    let at = |sim: &Sim, id| {
        sim.land()
            .wagons
            .list
            .iter()
            .find(|w| w.id == id)
            .expect("there")
            .at
    };
    assert_eq!((at(&sim, engine), at(&sim, wagon)), (home_cell, home_cell));
    assert!(aboard(&sim) < 1e-9, "unloaded");
    let coal_after = stores_of(&sim, household, "core:good/coal");
    assert!(
        coal_after > coal_before + loaded - 5.0,
        "the load came into the store: {coal_before} -> {coal_after}"
    );
    let out = sim
        .land()
        .runs
        .list
        .first()
        .cloned()
        .expect("a run back out");
    assert!(out.back != run.back && out.load_kg == 0.0);
    // Out at the pit end again, it waits there for the next digging.
    sim.advance_minutes(60).expect("advances");
    account(&mut sim, day);
    assert_eq!((at(&sim, engine), at(&sim, wagon)), (pit_cell, pit_cell));
    assert!(sim.land().runs.list.is_empty(), "nothing to bring");
}

/// Coal showing about 100 m from `home` along ground a pushed wagonway can keep to: the first
/// direction round from east in which a line at a 0.3 % ruling grade joins the two.
fn contour_seam(sim: &mut Sim, home: (f32, f32)) -> PermanentId {
    let params = sim.rules().land.track.expect("the core lays track");
    let along = {
        let map = sim.map();
        let decks = sim.land().cart_decks(map);
        let t = sim.land().cart_terrain(map, &decks);
        let home_cell = civ_agents::population::cell_of(map, home) as u32;
        (0..16)
            .map(|k| f32::from(k as u8) * std::f32::consts::PI / 8.0)
            .map(|a| (home.0 + 100.0 * a.cos(), home.1 + 100.0 * a.sin()))
            .find(|&at| {
                let cell = civ_agents::population::cell_of(map, at) as u32;
                t.plan_track(home_cell, cell, 1.0, 0.003, &params, 200_000)
                    .is_some()
            })
            .expect("a direction a line can keep to")
    };
    sim.place_deposit(
        (
            home.0 + (along.0 - home.0) * 1.12,
            home.1 + (along.1 - home.1) * 1.12,
        ),
        "core:good/coal",
        12.0,
        true,
    )
    .expect("laid down")
}

#[test]
fn a_household_that_digs_often_weighs_a_line_home_and_begins_it_and_its_wagon() {
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let seam = contour_seam(&mut sim, home);
    // A session opens the pit.
    for _ in 0..20 {
        let kg = sim.with_ctx_for_tests(|pop, ctx| {
            pop.dig_and_bring_for_tests(ctx, household, seam, 180.0)
        });
        if kg > 0.0 {
            break;
        }
    }
    let reckon = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.line_reckoning_for_tests(ctx, household))
    };
    // Digging there no day yet: nothing to weigh.
    assert_eq!(reckon(&mut sim), None);
    // It has dug there about a day a week, as it holds its dig days (fading).
    let half = sim.rules().people.places.use_half_life_days;
    let held = |per_year: f64| (per_year * half / (365.0 * std::f64::consts::LN_2)) as f32;
    let set_days = |sim: &mut Sim, per_year: f64| {
        let day = sim.now().day_index();
        let place = civ_agents::uses::Place::Deposit(seam);
        let list = sim
            .people_mut_for_tests()
            .uses
            .households
            .entry(household)
            .or_default();
        list.retain(|u| u.place != place);
        list.push(civ_agents::uses::PlaceUse {
            place,
            days: held(per_year),
            kcal: 0.0,
            outsiders: Vec::new(),
            seen: Vec::new(),
            day,
            recent: 0,
        });
        list.sort_by_key(|a| a.place);
    };
    set_days(&mut sim, 52.0);
    let r = reckon(&mut sim).expect("a line weighed");
    assert_eq!(r.deposit, seam);
    // Each dig day spares most of its session and walks: one person carries 20 kg, a wagon what
    // the work digs.
    assert!(r.saves_h_year > 52.0, "{r:?}");
    assert!(r.cost_h > f64::from(r.track.labour_h), "{r:?}");
    // Not knowing how to make a wagon, it begins nothing.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert!(sim.land().ways.list.is_empty());
    assert!(sim.land().wagons.list.is_empty());
    // Knowing wooden railways and holding the wagon's timber, it marks out the line and begins
    // the wagon at its home end, when the line repays itself over the wagon's life.
    let railway = sim
        .rules()
        .catalog
        .techniques
        .iter()
        .position(|t| t.id == "core:technique/wooden_railway")
        .expect("wooden railways");
    let learn_h = sim.rules().catalog.techniques[railway].learn_h;
    let members = sim
        .people()
        .household(household)
        .expect("household")
        .members
        .clone();
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            p.learn(railway, learn_h, members[0], learn_h, now);
        }
    }
    set_timber(&mut sim, household, 1_000.0);
    let life = sim.rules().catalog.vehicles[wagon_vehicle(&sim)].life_years;
    // A day a week does not repay a line's 1,900 hours and a wagon's 120 over its 15 years.
    assert!(r.saves_h_year * life < r.cost_h, "{r:?}");
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert!(sim.land().ways.list.is_empty());
    // Two days a week does.
    set_days(&mut sim, 104.0);
    let r = reckon(&mut sim).expect("a line weighed");
    assert!(r.saves_h_year * life > r.cost_h, "{r:?}");
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    let line = sim.land().ways.list.first().cloned().expect("a line begun");
    assert_eq!(line.modes, RAIL);
    let (_, home_end) = line.ends().expect("ends");
    assert_eq!(home_end, *r.cells.last().expect("cells"));
    let wagon = sim
        .land()
        .wagons
        .list
        .first()
        .cloned()
        .expect("a wagon begun");
    assert_eq!((wagon.owner, wagon.at), (household, home_end));
    assert!(!wagon.made() && wagon.labour_h > 0.0);
    // Its timber came out of the store.
    let took = sim.rules().catalog.vehicles[wagon_vehicle(&sim)].material_kg;
    assert!((timber_held(&sim, household) - (1_000.0 - took)).abs() < 1e-6);
    // Weighed again, nothing more is begun.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(
        (sim.land().ways.list.len(), sim.land().wagons.list.len()),
        (1, 1)
    );
    saves_alike(&mut sim);
}

/// A whole line laid from beside a pit at `seam`, opened by a session's digging, to beside
/// household `household`'s home at `home`: its id and its pit and home cells.
fn laid_line(
    sim: &mut Sim,
    household: PermanentId,
    home: (f32, f32),
    seam: PermanentId,
) -> (PermanentId, u32, u32) {
    part_laid_line(sim, household, home, seam, None)
}

/// As [`laid_line`], laid whole where `share` is `None`, else that share of its track's labour
/// laid.
fn part_laid_line(
    sim: &mut Sim,
    household: PermanentId,
    home: (f32, f32),
    seam: PermanentId,
    share: Option<f64>,
) -> (PermanentId, u32, u32) {
    for _ in 0..20 {
        let kg = sim.with_ctx_for_tests(|pop, ctx| {
            pop.dig_and_bring_for_tests(ctx, household, seam, 180.0)
        });
        if kg > 0.0 {
            break;
        }
    }
    let pit = sim
        .land()
        .earthworks
        .iter()
        .find(|e| e.kind == civ_land::earth::EarthKind::Pit && e.deposit == Some(seam))
        .map(|e| e.rect.centre_m())
        .expect("a pit");
    let cell_of = |at: (f32, f32)| civ_agents::population::cell_of(sim.map(), at) as u32;
    let (pit_cell, home_cell) = (cell_of(pit), cell_of(home));
    let id = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(
                ctx, household, pit_cell, home_cell, 1.0, 0.003,
            )
        })
        .expect("a line from the pit home");
    let need = sim
        .land()
        .ways
        .list
        .iter()
        .find(|x| x.id == id)
        .and_then(|x| x.track.clone())
        .expect("its track");
    set_timber(sim, household, f64::from(need.good_kg) + 1.0);
    let hours = share.map_or(f64::from(need.labour_h) + 1.0, |s| {
        s * f64::from(need.labour_h)
    });
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, household, id, hours));
    (id, pit_cell, home_cell)
}

/// Household `household`'s dig days at deposit `seam` set as if it dug there `per_year` days a
/// year (they fade, so it holds fewer).
fn set_dig_days(sim: &mut Sim, household: PermanentId, seam: PermanentId, per_year: f64) {
    let half = sim.rules().people.places.use_half_life_days;
    let held = (per_year * half / (365.0 * std::f64::consts::LN_2)) as f32;
    let day = sim.now().day_index();
    let place = civ_agents::uses::Place::Deposit(seam);
    let list = sim
        .people_mut_for_tests()
        .uses
        .households
        .entry(household)
        .or_default();
    list.retain(|u| u.place != place);
    list.push(civ_agents::uses::PlaceUse {
        place,
        days: held,
        kcal: 0.0,
        outsiders: Vec::new(),
        seen: Vec::new(),
        day,
        recent: 0,
    });
    list.sort_by_key(|a| a.place);
}

/// Every member of household `household` learns technique `id`.
fn teach(sim: &mut Sim, household: PermanentId, id: &str) {
    let t = sim
        .rules()
        .catalog
        .techniques
        .iter()
        .position(|t| t.id == id)
        .expect("a technique");
    let learn_h = sim.rules().catalog.techniques[t].learn_h;
    let members = sim
        .people()
        .household(household)
        .expect("household")
        .members
        .clone();
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            p.learn(t, learn_h, members[0], learn_h, now);
        }
    }
}

#[test]
fn a_household_whose_pushed_loads_fall_short_of_its_digging_weighs_an_engine_and_begins_one() {
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let seam = contour_seam(&mut sim, home);
    let (_, pit_cell, _) = laid_line(&mut sim, household, home, seam);
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(
                ctx, household, wagon_v, pit_cell,
            )
        })
    };
    for _ in 0..4 {
        add(&mut sim);
    }
    // The iron an engine takes, and 200 kg over.
    let iron_kg = sim.rules().catalog.vehicles[engine_v].material_kg + 200.0;
    set_store(&mut sim, household, "core:good/iron", iron_kg);
    set_dig_days(&mut sim, household, seam, 200.0);
    let reckon = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.engine_reckoning_for_tests(ctx, household))
    };
    // The core's wagon holds a ton or two, more than a session digs, so one person pushes home
    // all the work digs and an engine would spare nothing.
    assert_eq!(reckon(&mut sim), None);
    // With tubs of 100 kg, a session digs more than one is pushed home with: a train of four
    // brings it all, sparing the share of each dig day's hours the push leaves undug.
    sim.rules_mut_for_tests().expect("rules").catalog.vehicles[wagon_v].payload_kg = 100.0;
    let r = reckon(&mut sim).expect("an engine weighed");
    assert!(r.saves_h_year > 0.0 && r.coal_h_year > 0.0, "{r:?}");
    // Its coal is dug at the pit it serves, so costs a trifle; it holds the iron and cannot
    // make it, so the engine costs its labour.
    assert!(r.coal_h_year < 0.01 * r.saves_h_year, "{r:?}");
    let def = sim.rules().catalog.vehicles[engine_v].clone();
    assert!((r.cost_h - def.labour_h).abs() < 1e-9, "{r:?}");
    assert_eq!(r.pit_end, pit_cell);
    // The hours it spares go with the dig days.
    set_dig_days(&mut sim, household, seam, 100.0);
    let half = reckon(&mut sim).expect("weighed");
    assert!(
        (half.saves_h_year - r.saves_h_year / 2.0).abs() < 0.01 * r.saves_h_year,
        "{half:?} against {r:?}"
    );
    // Knowing wooden railways but not the locomotive, its line review begins nothing.
    teach(&mut sim, household, "core:technique/wooden_railway");
    let review = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    };
    let engines = |sim: &Sim| {
        sim.land()
            .wagons
            .list
            .iter()
            .filter(|w| usize::from(w.vehicle) == engine_v)
            .cloned()
            .collect::<Vec<_>>()
    };
    set_dig_days(&mut sim, household, seam, 200.0);
    review(&mut sim);
    assert!(engines(&sim).is_empty());
    // Knowing it, a day a week does not repay its 3,000 hours over its 20 years.
    teach(&mut sim, household, "core:technique/locomotive");
    set_dig_days(&mut sim, household, seam, 52.0);
    let few = reckon(&mut sim).expect("weighed");
    assert!(
        (few.saves_h_year - few.coal_h_year) * def.life_years < few.cost_h,
        "{few:?}"
    );
    review(&mut sim);
    assert!(engines(&sim).is_empty());
    // Two hundred do: it begins an engine at the pit end of its line, its iron from the store.
    set_dig_days(&mut sim, household, seam, 200.0);
    let r = reckon(&mut sim).expect("weighed");
    assert!((r.saves_h_year - r.coal_h_year) * def.life_years > r.cost_h);
    review(&mut sim);
    let begun = engines(&sim);
    assert_eq!(begun.len(), 1, "an engine begun");
    let e = &begun[0];
    assert_eq!((e.owner, e.at), (household, pit_cell));
    assert!(!e.made() && (f64::from(e.labour_h) - def.labour_h).abs() < 1e-3);
    assert!((f64::from(e.saves_h_year) - r.saves_h_year).abs() < 1e-3);
    assert!((stores_of(&sim, household, "core:good/iron") - 200.0).abs() < 1e-6);
    // Weighed again, nothing more is begun.
    review(&mut sim);
    assert_eq!(engines(&sim).len(), 1);
    // Saved and loaded while it is being made, it stands as it was.
    saves_alike(&mut sim);
    // Its people work on it as on a wagon; once its labour is done it is made where it stands,
    // and the chronicle says so.
    let id = e.id;
    let work = |sim: &mut Sim, hours: f64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.vehicle_work_for_tests(ctx, household, id, hours));
    };
    work(&mut sim, def.labour_h / 2.0);
    assert!(!engines(&sim)[0].made());
    work(&mut sim, def.labour_h);
    let made = engines(&sim)[0].clone();
    assert!(made.made() && made.at == pit_cell, "{made:?}");
    assert!(
        sim.people().chronicle.iter().any(|c| {
            c.kind == civ_agents::ChronicleKind::CartMade && c.name.contains("pit end of its line")
        }),
        "the chronicle tells it"
    );
}

/// The vehicles layer's entry for vehicle `id`: its mode, run, place and words.
fn seen_vehicle(sim: &Sim, id: PermanentId) -> (u8, u8, (f32, f32), String) {
    let bytes = civ_sim::frames::vehicles::vehicles_response(sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let list = response.body_as_vehicles().expect("vehicles");
    let v = list
        .vehicles()
        .expect("a list")
        .iter()
        .find(|v| v.id() == id.get())
        .expect("the vehicle");
    (
        v.mode(),
        v.run(),
        (v.x(), v.y()),
        v.words().unwrap_or_default().to_owned(),
    )
}

#[test]
fn the_observer_shows_an_engine_as_its_own_mode_and_its_train_moving_along_the_line() {
    use civ_land::trains::{Run, RunState};
    let mut sim = village(3);
    let household = first_household(&sim);
    let (from, to) = ends_from_hearth(&sim, 16);
    let id = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(
                ctx, household, from, to, 1.0, 0.003,
            )
        })
        .expect("a line begun");
    let cells: Vec<u32> = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == id)
        .expect("the line")
        .segments
        .iter()
        .flat_map(|s| s.cells.clone())
        .collect();
    let (first, last) = (cells[0], *cells.last().expect("cells"));
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, household, v, first)
        })
    };
    let wagon = add(&mut sim, wagon_v);
    let engine = add(&mut sim, engine_v);
    let centre = |cell: u32| civ_agents::population::cell_centre(sim.map(), cell as usize);
    let (start, end) = (centre(first), centre(last));
    // Standing at the line's end, an engine is shown as an engine, a wagon as a wagon, neither on
    // a run.
    let (mode, run, at, words) = seen_vehicle(&sim, engine);
    assert_eq!((mode, run, at), (3, 0, start), "{words}");
    assert!(words.contains("'s locomotive"), "{words}");
    assert_eq!(seen_vehicle(&sim, wagon).0, 2);
    let before = civ_sim::frames::vehicles::vehicles_rev(&sim);
    // A run of ten minutes along the whole line, with the wagon behind.
    let now = sim.now().minutes();
    let run_id = sim.allocate_id_for_tests();
    sim.land_mut_for_tests().runs.depart(
        Run {
            id: run_id,
            way: id,
            back: false,
            engine,
            owner: household,
            cars: vec![wagon],
            legs: vec![(0, 10)],
            leg: 0,
            state: RunState::Arrived { at: 0 },
            load_kg: 380.0,
        },
        now,
    );
    sim.land_mut_for_tests().runs.advance(now);
    let (_, run, at, words) = seen_vehicle(&sim, engine);
    assert_eq!((run, at), (2, start), "{words}");
    assert!(
        words.ends_with("; running home with a wagon, 380 kg aboard"),
        "{words}"
    );
    assert_ne!(civ_sim::frames::vehicles::vehicles_rev(&sim), before);
    // Halfway through its leg it is about halfway along, the wagon a wagon's length behind.
    let moving = civ_sim::frames::vehicles::vehicles_rev(&sim);
    sim.advance_minutes(5).expect("advances");
    let (_, run, (x, y), _) = seen_vehicle(&sim, engine);
    assert_eq!(run, 2);
    let from_start = f64::from((x - start.0).hypot(y - start.1));
    let from_end = f64::from((x - end.0).hypot(y - end.1));
    assert!(
        (from_start - from_end).abs() < 0.2 * (from_start + from_end),
        "{from_start} m from the start and {from_end} from the end"
    );
    let (_, car_run, (cx, cy), car_words) = seen_vehicle(&sim, wagon);
    assert_eq!(car_run, 2);
    assert!(
        car_words.contains("; in a train running home"),
        "{car_words}"
    );
    let gap = f64::from((cx - x).hypot(cy - y));
    assert!(gap > 2.0 && gap <= 4.0 + 1e-3, "{gap}");
    assert!(f64::from((cx - start.0).hypot(cy - start.1)) < from_start);
    assert_ne!(civ_sim::frames::vehicles::vehicles_rev(&sim), moving);
    // Its leg run, it has arrived at the line's far end.
    sim.advance_minutes(6).expect("advances");
    let (_, run, at, words) = seen_vehicle(&sim, engine);
    assert_eq!((run, at), (3, end), "{words}");
    assert!(words.ends_with("; arrived home"), "{words}");
}

#[test]
fn a_neighbour_s_digging_goes_home_on_another_household_s_train_for_a_tenth_in_freight() {
    use civ_land::trains::RunState;
    let mut sim = village(3);
    let keeper = first_household(&sim);
    let (home, settlement) = {
        let x = sim.people().household(keeper).expect("household");
        (x.home, x.settlement)
    };
    // A neighbour of the same settlement, living at the keeper's door.
    let neighbour = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != keeper && x.settlement == settlement && !x.members.is_empty())
        .map(|x| x.id)
        .expect("a neighbour");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == neighbour {
            x.home = home;
        }
    }
    let carry = sim.rules().people.household.carry_kg;
    let seam = contour_seam(&mut sim, home);
    let (_, pit_cell, home_cell) = laid_line(&mut sim, keeper, home, seam);
    let dig = |sim: &mut Sim, who: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, who, seam, 180.0))
    };
    // With no engine on the line, the neighbour carries what one person carries.
    let by_hand = dig(&mut sim, neighbour);
    assert!(by_hand > 0.0 && by_hand <= carry + 1e-9, "{by_hand}");
    // With the keeper's engine and wagon at the pit end, the neighbour's digging goes onto the
    // wagon as its own goods, far more than a carry, and nothing is carried home.
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, keeper, v, pit_cell)
        })
    };
    let wagon = add(&mut sim, wagon_v);
    let engine = add(&mut sim, engine_v);
    assert_eq!(dig(&mut sim, neighbour), 0.0, "nothing carried");
    let theirs = |sim: &Sim| {
        sim.people()
            .consignments
            .iter()
            .filter(|c| c.boat == wagon && c.owner == neighbour)
            .map(|c| c.stores.iter().sum::<f64>())
            .sum::<f64>()
    };
    let loaded = theirs(&sim);
    assert!(
        loaded * 0.9 > 2.0 * carry,
        "{loaded} aboard against {carry} by hand"
    );
    // The keeper's train takes it home with its own coal; at home the neighbour's goods go into
    // its store less a tenth, which the keeper keeps as freight.
    set_store(&mut sim, keeper, "core:good/coal", 50.0);
    set_store(&mut sim, neighbour, "core:good/coal", 0.0);
    let day = sim.now().day_index();
    let account = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, keeper, day));
    };
    account(&mut sim);
    let run = sim.land().runs.list.first().cloned().expect("a run home");
    assert_eq!((run.engine, run.cars.clone()), (engine, vec![wagon]));
    assert!((f64::from(run.load_kg) - loaded).abs() < 1e-3);
    let now = sim.now().minutes();
    sim.advance_minutes((day * 1_440 + 7 * 60 - now).max(1))
        .expect("advances");
    assert!(matches!(
        sim.land().runs.list.first().map(|r| r.state),
        Some(RunState::Arrived { .. })
    ));
    let keeper_before = stores_of(&sim, keeper, "core:good/coal");
    let neighbour_before = stores_of(&sim, neighbour, "core:good/coal");
    account(&mut sim);
    assert!(theirs(&sim) < 1e-9, "unloaded");
    let got = stores_of(&sim, neighbour, "core:good/coal") - neighbour_before;
    let kept = stores_of(&sim, keeper, "core:good/coal") - keeper_before;
    assert!((got - 0.9 * loaded).abs() < 1.0, "{got} of {loaded}");
    // The keeper's store gains the freight, less what it burns sending the engine back out.
    assert!(
        kept > 0.1 * loaded - 1.0 && kept < 0.1 * loaded + 1e-6,
        "{kept}"
    );
    // It is counted as freight, apart from the goods carried home.
    let coal = sim
        .rules()
        .catalog
        .good_index("core:good/coal")
        .expect("coal");
    let moved = |c| sim.people().transfers.get(c, coal);
    let freight = moved(civ_agents::ledger::Channel::Freight);
    assert!((freight - 0.1 * loaded).abs() < 1e-6, "{freight}");
    assert!(moved(civ_agents::ledger::Channel::Carried) >= 0.9 * loaded - 1e-6);
    let at = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == wagon)
        .expect("the wagon")
        .at;
    assert_eq!(at, home_cell);
}

#[test]
fn a_household_s_engine_on_its_polity_s_line_carries_a_neighbour_s_digging_to_the_hearth() {
    use civ_land::trains::RunState;
    let mut sim = village(3);
    // The settlement's polity is founded at its first midnight.
    sim.advance_minutes(24 * 60).expect("advances");
    let operator = first_household(&sim);
    let settlement = sim
        .people()
        .household(operator)
        .and_then(|x| x.settlement)
        .expect("a settlement");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("the settlement")
        .hearth_m;
    let polity = sim
        .people()
        .polities
        .iter()
        .find(|p| p.holds(Some(settlement)))
        .map(|p| p.id)
        .expect("its polity");
    let neighbour = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != operator && x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|x| x.id)
        .expect("a neighbour");
    // A line from a pit to the hearth, the polity's: laid, then kept by it.
    let carry = sim.rules().people.household.carry_kg;
    let seam = contour_seam(&mut sim, hearth);
    let (way, pit_cell, hearth_cell) = laid_line(&mut sim, operator, hearth, seam);
    for w in sim.land_mut_for_tests().ways.list.iter_mut() {
        if w.id == way {
            for s in &mut w.segments {
                s.keeper = civ_land::ways::Keeper::Polity(polity);
            }
        }
    }
    let dig = |sim: &mut Sim, who: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, who, seam, 180.0))
    };
    // With no engine on the line and no wagon of its own, the neighbour carries what one person
    // carries.
    let by_hand = dig(&mut sim, neighbour);
    assert!(by_hand > 0.0 && by_hand <= carry + 1e-9, "{by_hand}");
    // With the operator's engine and wagon at the pit end, the neighbour's digging goes onto the
    // wagon, far more than a carry.
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, operator, v, pit_cell)
        })
    };
    let wagon = add(&mut sim, wagon_v);
    let engine = add(&mut sim, engine_v);
    assert_eq!(dig(&mut sim, neighbour), 0.0, "nothing carried");
    let theirs = |sim: &Sim| {
        sim.people()
            .consignments
            .iter()
            .filter(|c| c.boat == wagon && c.owner == neighbour)
            .map(|c| c.stores.iter().sum::<f64>())
            .sum::<f64>()
    };
    let loaded = theirs(&sim);
    assert!(
        loaded * 0.9 > 2.0 * carry,
        "{loaded} aboard against {carry}"
    );
    // The operator's train takes it to the hearth with the operator's coal, and there the
    // neighbour's goods go into its store less a tenth, which the operator keeps as freight.
    set_store(&mut sim, operator, "core:good/coal", 50.0);
    set_store(&mut sim, neighbour, "core:good/coal", 0.0);
    let day = sim.now().day_index();
    let account = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, operator, day));
    };
    account(&mut sim);
    let run = sim
        .land()
        .runs
        .list
        .first()
        .cloned()
        .expect("a run to the hearth");
    assert_eq!(
        (run.engine, run.cars.clone(), run.way),
        (engine, vec![wagon], way)
    );
    let now = sim.now().minutes();
    sim.advance_minutes((day * 1_440 + 7 * 60 - now).max(1))
        .expect("advances");
    assert!(matches!(
        sim.land().runs.list.first().map(|r| r.state),
        Some(RunState::Arrived { .. })
    ));
    let before = stores_of(&sim, neighbour, "core:good/coal");
    account(&mut sim);
    assert!(theirs(&sim) < 1e-9, "unloaded");
    let got = stores_of(&sim, neighbour, "core:good/coal") - before;
    assert!((got - 0.9 * loaded).abs() < 1.0, "{got} of {loaded}");
    let at = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == wagon)
        .expect("the wagon")
        .at;
    assert_eq!(at, hearth_cell);
    // Its first run opened the line's stations.
    assert!(sim.land().runs.line(way).is_some_and(|l| l.stations));
    saves_alike(&mut sim);
}

#[test]
fn a_rider_waits_at_the_station_pays_the_fare_in_coal_and_rides_out_to_the_pit() {
    let mut sim = village(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let operator = first_household(&sim);
    let settlement = sim
        .people()
        .household(operator)
        .and_then(|x| x.settlement)
        .expect("a settlement");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("the settlement")
        .hearth_m;
    let polity = sim
        .people()
        .polities
        .iter()
        .find(|p| p.holds(Some(settlement)))
        .map(|p| p.id)
        .expect("its polity");
    let rider = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != operator && x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|x| x.id)
        .expect("a neighbour");
    // The polity's line from a pit to the hearth, its stations open, the operator's engine
    // standing at the hearth end.
    let seam = contour_seam(&mut sim, hearth);
    let (way, pit_cell, hearth_cell) = laid_line(&mut sim, operator, hearth, seam);
    let pit = sim
        .land()
        .earthworks
        .iter()
        .find(|e| e.kind == civ_land::earth::EarthKind::Pit && e.deposit == Some(seam))
        .map(|e| e.rect.centre_m())
        .expect("a pit");
    {
        let land = sim.land_mut_for_tests();
        for w in land.ways.list.iter_mut() {
            if w.id == way {
                for s in &mut w.segments {
                    s.keeper = civ_land::ways::Keeper::Polity(polity);
                }
            }
        }
    }
    let legs =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.ride_legs_for_tests(ctx, rider, pit));
    // No train, no ride.
    assert_eq!(legs(&mut sim), None);
    let engine_v = engine_vehicle(&sim);
    let engine = sim.with_ctx_for_tests(|_, ctx| {
        civ_agents::population::Population::add_wagon_for_tests(
            ctx,
            operator,
            engine_v,
            hearth_cell,
        )
    });
    assert_eq!(legs(&mut sim), None, "stations not yet open");
    sim.land_mut_for_tests().runs.open_stations(way);
    let (to, minutes, fare) = legs(&mut sim).expect("a ride out to the pit");
    assert_eq!(to, pit_cell);
    assert!(minutes > 0.0 && fare == 0.0, "{minutes} {fare}");
    // A fare posted, the rider at the station half an hour before the next morning's train.
    sim.land_mut_for_tests().runs.line_mut(way).fare_kg = 2.0;
    let now = sim.now().minutes();
    let day = sim.now().day_index() + 1;
    sim.advance_minutes(day * 1_440 + 5 * 60 + 30 - now)
        .expect("advances");
    let who = sim.people().household(rider).expect("rider").members[0];
    let station = {
        let map = sim.map();
        let w = map.width as usize;
        let c = hearth_cell as usize;
        (
            ((c % w) as f32 + 0.5) * map.cell_size_m,
            ((c / w) as f32 + 0.5) * map.cell_size_m,
        )
    };
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.pos = station;
        }
    }
    let ride =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.ride_for_tests(ctx, who, pit_cell));
    // Without the fare's coal, no ride.
    set_store(&mut sim, rider, "core:good/coal", 1.0);
    assert!(!ride(&mut sim), "the fare not held");
    set_store(&mut sim, rider, "core:good/coal", 10.0);
    set_store(&mut sim, operator, "core:good/coal", 0.0);
    assert!(ride(&mut sim));
    // The rider's store gave the fare (and what its hearth burned since it was last reckoned).
    assert!(stores_of(&sim, rider, "core:good/coal") <= 8.0 + 1e-6);
    assert!((stores_of(&sim, operator, "core:good/coal") - 2.0).abs() < 1e-6);
    let coal = sim
        .rules()
        .catalog
        .good_index("core:good/coal")
        .expect("coal");
    let fares = sim
        .people()
        .transfers
        .get(civ_agents::ledger::Channel::Fare, coal);
    assert!((fares - 2.0).abs() < 1e-6, "{fares}");
    assert_eq!(sim.land().runs.line(way).map(|l| l.riders), Some(1));
    // Waiting until six, then along the line to the pit end.
    let trip = sim
        .people()
        .person(who)
        .and_then(|p| p.trip.clone())
        .expect("the ride");
    assert!((trip.minutes[1] - 30.0).abs() < 1e-3, "{:?}", trip.minutes);
    assert!(trip.afloat, "aboard, wearing no ground");
    let end = *trip.points.last().expect("points");
    let pit_end = {
        let map = sim.map();
        let w = map.width as usize;
        let c = pit_cell as usize;
        (
            ((c % w) as f32 + 0.5) * map.cell_size_m,
            ((c / w) as f32 + 0.5) * map.cell_size_m,
        )
    };
    assert!((end.0 - pit_end.0).abs() < 1e-3 && (end.1 - pit_end.1).abs() < 1e-3);
    saves_alike(&mut sim);
    // At the operator's review the fare is posted from the light run's coal and the riders.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_timetable_for_tests(ctx, operator));
    let line = sim.land().runs.line(way).cloned().expect("the line");
    assert_eq!(line.riders, 0, "the tally begun again");
    assert!(line.fare_kg > 0.0, "{line:?}");
    // At midnight, when a household-resolved day is lived, the next train is hours off: a ride
    // set off now would not wait for it, but the day's ride takes its seat on the morning's run,
    // pays the fare and ends at the pit end.
    let now = sim.now().minutes();
    sim.advance_minutes((now / 1_440 + 1) * 1_440 - now)
        .expect("advances");
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.pos = station;
        }
    }
    set_store(&mut sim, rider, "core:good/coal", 10.0);
    set_store(&mut sim, operator, "core:good/coal", 0.0);
    // The engine stands at the hearth end again, its runs over.
    {
        let land = sim.land_mut_for_tests();
        land.runs.list.clear();
        for w in land.wagons.list.iter_mut() {
            if w.id == engine {
                w.at = hearth_cell;
            }
        }
    }
    assert!(!ride(&mut sim), "too long a wait");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.ride_in_block_for_tests(ctx, who, pit_cell)));
    let paid = stores_of(&sim, operator, "core:good/coal");
    assert!((paid - f64::from(line.fare_kg)).abs() < 1e-4, "{paid}");
    let at = sim.people().person(who).map(|p| p.pos).expect("the rider");
    assert!((at.0 - pit_end.0).abs() < 1e-3 && (at.1 - pit_end.1).abs() < 1e-3);
    assert_eq!(sim.land().runs.line(way).map(|l| l.riders), Some(1));
    let _ = engine;
}

#[test]
fn a_line_opens_stations_with_its_first_run_keeps_goods_waiting_and_runs_by_its_timetable() {
    use civ_land::trains::RunState;
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let carry = sim.rules().people.household.carry_kg;
    let seam = contour_seam(&mut sim, home);
    let (way, pit_cell, home_cell) = laid_line(&mut sim, household, home, seam);
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, household, v, pit_cell)
        })
    };
    let wagon = add(&mut sim, wagon_v);
    let engine = add(&mut sim, engine_v);
    let dig = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, household, seam, 180.0))
    };
    let goods_on = |sim: &Sim, boat: PermanentId| {
        sim.people()
            .consignments
            .iter()
            .filter(|c| c.boat == boat)
            .map(|c| c.stores.iter().sum::<f64>())
            .sum::<f64>()
    };
    // No station before the first run: digging goes onto the wagon at the pit.
    assert_eq!(dig(&mut sim), 0.0);
    let first_load = goods_on(&sim, wagon);
    assert!(first_load > 2.0 * carry);
    assert!(sim.land().runs.line(way).is_none_or(|l| !l.stations));
    let (open, _, _, _, _, words) = line_terms_seen(&sim, way);
    assert!(!open && !words.contains("Stations"), "{words}");
    let rev_before = civ_sim::frames::ways::ways_rev(&sim);
    set_store(&mut sim, household, "core:good/coal", 50.0);
    let day = sim.now().day_index();
    sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, household, day));
    // The first run opens the line's ends as stations, and the chronicle says so.
    let line = sim.land().runs.line(way).cloned().expect("a line record");
    assert!(line.stations && line.runs_a_day == 1, "{line:?}");
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|c| c.kind == civ_agents::ChronicleKind::StationsOpened),
        "the chronicle tells it"
    );
    // The observer shows the stations open, the timetable and no fare yet.
    let (open, runs, fare, riders, _, words) = line_terms_seen(&sim, way);
    assert!(open && runs == 1 && fare == 0.0 && riders == 0, "{words}");
    assert!(
        words.contains("Stations at both ends; 1 train a day; no fare posted yet; 0 rides"),
        "{words}"
    );
    assert_ne!(civ_sim::frames::ways::ways_rev(&sim), rev_before);
    // A posted fare and a tally of rides and goods are shown, the goods by the day.
    let rev_open = civ_sim::frames::ways::ways_rev(&sim);
    let today = sim.now().day_index();
    let saved = sim.land().runs.line(way).cloned().expect("line");
    {
        let l = sim.land_mut_for_tests().runs.line_mut(way);
        l.fare_kg = 0.6;
        l.riders = 14;
        l.freight_kg = 760.0;
        l.freight_since = today - 2;
    }
    let (_, _, fare, riders, per_day, words) = line_terms_seen(&sim, way);
    assert!((fare - 0.6).abs() < 1e-6 && riders == 14, "{words}");
    assert!((per_day - 380.0).abs() < 1e-3, "{per_day}");
    assert!(
        words.contains("a ride costs 0.6 kg of coal; 14 rides and 380 kg brought a day"),
        "{words}"
    );
    assert_ne!(civ_sim::frames::ways::ways_rev(&sim), rev_open);
    *sim.land_mut_for_tests().runs.line_mut(way) = saved;
    // With the train away, a session's digging waits at the pit station, nothing carried.
    assert_eq!(dig(&mut sim), 0.0);
    let waiting = goods_on(&sim, way);
    assert!(waiting > 2.0 * carry, "{waiting}");
    // Home, the train is unloaded and what it brought is tallied on the line; it goes back out
    // light, and at the pit end what waited at the station goes aboard for the next run home.
    let now = sim.now().minutes();
    sim.advance_minutes((day * 1_440 + 7 * 60 - now).max(1))
        .expect("advances");
    sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, household, day));
    let tallied = sim.land().runs.line(way).expect("line").freight_kg;
    assert!((f64::from(tallied) - first_load).abs() < 1e-2, "{tallied}");
    sim.advance_minutes(60).expect("advances");
    sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, household, day));
    let run = sim
        .land()
        .runs
        .list
        .iter()
        .find(|r| r.engine == engine)
        .cloned()
        .expect("a run home");
    assert!((f64::from(run.load_kg) - waiting).abs() < 1e-3, "{run:?}");
    assert!(goods_on(&sim, way) < 1e-9, "nothing left waiting");
    // At its review the timetable is set from the freight brought: one run a day for a little,
    // the most for a great deal.
    let review = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_timetable_for_tests(ctx, household));
    };
    review(&mut sim);
    let line = sim.land().runs.line(way).cloned().expect("line");
    assert_eq!((line.runs_a_day, line.freight_kg), (1, 0.0));
    sim.land_mut_for_tests().runs.line_mut(way).freight_kg = 1.0e7;
    review(&mut sim);
    assert_eq!(sim.land().runs.line(way).expect("line").runs_a_day, 4);
    // Saved and loaded, the line's stations and timetable are as they were.
    saves_alike(&mut sim);
    // Left to the clock, its trains run by their timetable: by the next evening the run home
    // has been brought to account and the waiting goods are in the store.
    let coal_before = stores_of(&sim, household, "core:good/coal");
    let next = (day + 1) * 1_440 + 20 * 60;
    let now = sim.now().minutes();
    sim.advance_minutes(next - now).expect("advances");
    let coal_after = stores_of(&sim, household, "core:good/coal");
    assert!(
        coal_after > coal_before + waiting - 10.0,
        "{coal_before} -> {coal_after} of {waiting}"
    );
    let at = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == engine)
        .expect("the engine")
        .at;
    assert!(at == pit_cell || at == home_cell);
    assert!(
        sim.land().runs.list.iter().all(|r| r.engine != engine
            || !matches!(r.state, RunState::Arrived { .. })
            || r.load_kg == 0.0),
        "no loaded run left standing"
    );
}

#[test]
fn a_line_the_gathering_asks_for_is_laid_by_the_households_shares_from_a_pit_to_the_hearth() {
    use civ_agents::polity::{IssueKind, LawStatus, Outcome, PolicyKind};
    let mut sim = village(3);
    // The settlement's polity is founded at its first midnight.
    sim.advance_minutes(24 * 60).expect("advances");
    let first = first_household(&sim);
    let settlement = sim
        .people()
        .household(first)
        .and_then(|x| x.settlement)
        .expect("a settlement");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("the settlement")
        .hearth_m;
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.holds(Some(settlement)))
        .expect("its polity");
    // Coal shows where a line from the hearth can keep its grade, and two households dig it
    // most days.
    let seam = contour_seam(&mut sim, hearth);
    let second = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != first && x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|x| x.id)
        .expect("a second household");
    for _ in 0..20 {
        let kg =
            sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, first, seam, 180.0));
        if kg > 0.0 {
            break;
        }
    }
    for h in [first, second] {
        set_dig_days(&mut sim, h, seam, 200.0);
        set_timber(&mut sim, h, 5_000.0);
    }
    let public = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.public_line_for_tests(ctx, settlement))
    };
    // Nobody knows how to make a wagon: no line is weighed.
    assert_eq!(public(&mut sim), None);
    teach(&mut sim, first, "core:technique/wooden_railway");
    // Now the settlement's people could lay one from the pit to the hearth, sparing both.
    let (cell, labour_h, saves) = public(&mut sim).expect("a line to lay together");
    let pit = sim
        .land()
        .earthworks
        .iter()
        .find(|e| e.kind == civ_land::earth::EarthKind::Pit && e.deposit == Some(seam))
        .map(|e| e.rect.centre_m())
        .expect("a pit");
    assert_eq!(cell, civ_agents::population::cell_of(sim.map(), pit) as u32);
    assert!(labour_h > 100.0, "{labour_h}");
    let mut diggers: Vec<PermanentId> = saves.iter().map(|s| s.0).collect();
    diggers.sort_unstable();
    let mut both = vec![first, second];
    both.sort_unstable();
    assert_eq!(diggers, both, "{saves:?}");
    // A law to lay it would bring the diggers more than a household that does not dig there.
    let gains = sim.with_ctx_for_tests(|pop, ctx| {
        pop.site_gains_for_tests(ctx, settlement, PolicyKind::BuildLine, cell)
    });
    let gain = |h: PermanentId| gains.iter().find(|g| g.0 == h).map_or(0.0, |g| g.1);
    assert!(
        gains
            .iter()
            .filter(|g| g.0 != first && g.0 != second)
            .all(|g| g.1 < gain(first)),
        "{gains:?}"
    );
    // Someone proposes that the polity lay it, for they carry home what they dig there.
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..12 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[pi].gathering = None;
            for l in &mut pop.polities[pi].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[pi].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::BuildLine => {
                proposed = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("a line proposed");
    assert_eq!(law.issue, IssueKind::LoadsCarried);
    let id = law.id;
    let site = sim.people().polities[pi]
        .way_site_of(id)
        .expect("its site recorded");
    assert_eq!((site.cell, site.work), (cell, None));
    assert!(sim.people().polities[pi].way_saves_of(id, second) > 0.0);
    // Passed and known, the polity marks the line out from the pit to the hearth.
    let today = sim.now().day_index();
    let adults: Vec<PermanentId> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| {
            p.age_years(sim.now()) >= 16.0
                && sim
                    .people()
                    .household(p.household)
                    .is_some_and(|x| x.settlement == Some(settlement))
        })
        .map(|(_, p)| p.id)
        .collect();
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p.laws.iter_mut().find(|l| l.id == id).expect("the law");
        l.status = LawStatus::InForce;
        l.outcome = Some(Outcome::Passed);
        l.known = adults.iter().map(|&a| (a, today)).collect();
    }
    let words = sim.people().polities[pi].words_of(
        &sim.people().polities[pi]
            .laws
            .iter()
            .find(|l| l.id == id)
            .expect("the law")
            .clone(),
        &sim.rules().catalog.policies,
        &|_| String::new(),
    );
    assert!(words.contains("line of track laid together"), "{words}");
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_line_for_tests(ctx, pi, id));
    let polity = sim.people().polities[pi].id;
    let line = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| {
            w.modes & RAIL != 0
                && w.segments
                    .iter()
                    .all(|s| s.keeper == civ_land::ways::Keeper::Polity(polity))
        })
        .cloned()
        .expect("the polity's line marked out");
    let hearth_cell = civ_agents::population::cell_of(sim.map(), hearth) as u32;
    assert_eq!(line.ends(), Some((cell, hearth_cell)));
    assert_eq!(
        sim.people().polities[pi]
            .way_site_of(id)
            .and_then(|s| s.work),
        Some(line.id)
    );
    // Saved and loaded while it is marked out, the world goes on alike.
    saves_alike(&mut sim);
    // The households' shares lay it, each from its own timber, and the last length is
    // chronicled; what each gave is counted toward its share.
    let track = line.track.clone().expect("its track");
    for h in [first, second] {
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.way_work_for_tests(ctx, h, line.id, f64::from(track.labour_h) / 2.0 + 1.0)
        });
    }
    let laid = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == line.id)
        .cloned()
        .expect("the line");
    assert!(
        laid.segments
            .iter()
            .all(|s| s.built_m + 1e-3 >= s.corridor_m),
        "{laid:?}"
    );
    let given = |h| sim.people().polities[pi].way_given_by(id, h);
    assert!(given(first) > 0.0 && given(second) > 0.0);
    assert!(
        sim.people().chronicle.iter().any(|c| {
            c.kind == civ_agents::ChronicleKind::LineLaid && c.name.contains("laid together")
        }),
        "the chronicle tells it"
    );
    // With it laid, no other line is weighed there.
    assert_eq!(public(&mut sim), None);
    // A digger with no line of its own weighs a wagon of its own on the polity's line rather than
    // a line beside it, and begins the wagon at the line's end by the hearth.
    set_timber(&mut sim, first, 1_000.0);
    let ways = sim.land().ways.list.len();
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, first));
    assert_eq!(sim.land().ways.list.len(), ways, "no line of its own");
    let begun = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.owner == first)
        .cloned()
        .expect("a wagon begun");
    assert_eq!(begun.at, hearth_cell);
    assert!(!begun.made());
    // A household with a made wagon on the line brings home from the pit what the wagon carries,
    // more than a carry, and the wagon stands at the hearth end.
    let carry = sim.rules().people.household.carry_kg;
    let v = wagon_vehicle(&sim);
    let wagon = sim.with_ctx_for_tests(|_, ctx| {
        civ_agents::population::Population::add_wagon_for_tests(ctx, second, v, cell)
    });
    let kg =
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, second, seam, 180.0));
    assert!(kg > 2.0 * carry, "{kg}");
    let at = |sim: &Sim| {
        sim.land()
            .wagons
            .list
            .iter()
            .find(|w| w.id == wagon)
            .map(|w| w.at)
    };
    assert_eq!(at(&sim), Some(hearth_cell));
    saves_alike(&mut sim);
}

/// Rail vehicle `id`'s household.
fn rail_owner(sim: &Sim, id: PermanentId) -> PermanentId {
    sim.land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == id)
        .expect("the vehicle")
        .owner
}

/// Way `id`'s keepers, a stretch each.
fn keepers(sim: &Sim, id: PermanentId) -> Vec<civ_land::ways::Keeper> {
    sim.land()
        .ways
        .list
        .iter()
        .find(|w| w.id == id)
        .expect("the way")
        .segments
        .iter()
        .map(|s| s.keeper)
        .collect()
}

/// Whether cell `cell`'s centre lies within `m` metres of `at`.
fn within(sim: &Sim, cell: u32, at: (f32, f32), m: f32) -> bool {
    let c = civ_agents::population::cell_centre(sim.map(), cell as usize);
    (c.0 - at.0).hypot(c.1 - at.1) <= m
}

#[test]
fn a_household_no_more_passes_its_lines_wagons_and_trains_to_the_household_its_people_join() {
    use civ_land::ways::Keeper;
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Rails".to_owned(),
            seed: 3,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![0],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [9; 16],
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    let a = first_household(&sim);
    let (home, settlement) = {
        let x = sim.people().household(a).expect("household");
        (x.home, x.settlement)
    };
    let seam = contour_seam(&mut sim, home);
    let (line, pit_cell, home_cell) = laid_line(&mut sim, a, home, seam);
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let add = |sim: &mut Sim, who: PermanentId, v: usize, at: u32| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, who, v, at)
        })
    };
    // On `a`'s whole line: a wagon and an engine at the pit end, and a wagon being made (40 of
    // 120 hours) at the home end.
    let wagon = add(&mut sim, a, wagon_v, pit_cell);
    let engine = add(&mut sim, a, engine_v, pit_cell);
    let begun = add(&mut sim, a, wagon_v, home_cell);
    for w in &mut sim.land_mut_for_tests().wagons.list {
        if w.id == begun {
            (w.labour_h, w.work_h) = (120.0, 40.0);
        }
    }
    // A second line of `a`'s, marked out and not yet laid, with a made wagon at its end.
    let (from, to) = ends_from_hearth(&sim, 16);
    assert!(![pit_cell, home_cell].contains(&from) && ![pit_cell, home_cell].contains(&to));
    let marked = sim
        .with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::begin_track_for_tests(ctx, a, from, to, 1.0, 0.003)
        })
        .expect("a line marked out");
    let stranded = add(&mut sim, a, wagon_v, to);
    // A session's digging goes aboard, and the train sets off home with it.
    let dug = sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, a, seam, 180.0));
    assert_eq!(dug, 0.0, "it went aboard");
    set_store(&mut sim, a, "core:good/coal", 50.0);
    let day = sim.now().day_index();
    sim.with_ctx_for_tests(|pop, ctx| pop.engine_runs_for_tests(ctx, a, day));
    let run = sim.land().runs.list.first().cloned().expect("a run home");
    assert_eq!((run.owner, run.engine), (a, engine));
    assert!(
        sim.people()
            .consignments
            .iter()
            .any(|c| c.boat == wagon && c.owner == a)
    );
    // `b`, of the same settlement, has its home well away from either end of the line.
    let b = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != a && x.settlement == settlement && !x.members.is_empty())
        .map(|x| x.id)
        .expect("a second household of the settlement");
    let far = civ_agents::population::cell_centre(sim.map(), ends_from_hearth(&sim, 40).1 as usize);
    assert!(!within(&sim, pit_cell, far, 45.0) && !within(&sim, home_cell, far, 45.0));
    assert!(!within(&sim, to, far, 45.0));
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == b {
            x.home = far;
        }
    }
    let c = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.settlement.is_some() && x.settlement != settlement && !x.members.is_empty())
        .map(|x| x.id)
        .expect("a household of the other settlement");
    let (ways_rev, wagons_rev, runs_rev) = (
        sim.land().ways.revision(),
        sim.land().wagons.revision(),
        sim.land().runs.revision(),
    );
    // `a`'s people join `b`: the whole line passes with what stands on it and the train under
    // way; the line being laid stays `a`'s with its wagon.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, a, b));
    assert!(sim.people().household(a).is_none(), "`a` is no more");
    assert!(
        keepers(&sim, line)
            .iter()
            .all(|&k| k == Keeper::Household(b))
    );
    assert!(
        keepers(&sim, marked)
            .iter()
            .all(|&k| k == Keeper::Household(a))
    );
    assert_eq!(
        [wagon, engine, begun, stranded].map(|w| rail_owner(&sim, w)),
        [b, b, b, a]
    );
    let begun_now = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == begun)
        .cloned()
        .expect("the wagon being made");
    assert_eq!((begun_now.work_h, begun_now.at), (40.0, home_cell));
    assert_eq!(sim.land().runs.list.first().map(|r| r.owner), Some(b));
    assert!(
        sim.people()
            .consignments
            .iter()
            .any(|x| x.boat == wagon && x.owner == b)
    );
    assert_ne!(sim.land().ways.revision(), ways_rev);
    assert_ne!(sim.land().wagons.revision(), wagons_rev);
    assert_ne!(sim.land().runs.revision(), runs_rev);
    saves_alike(&mut sim);
    // The line it took runs to `a`'s home, not its own: it weighs a line home of its own as if
    // it had none, and lays it where it repays.
    let home_b = sim.people().household(b).expect("b").home;
    let seam_b = contour_seam(&mut sim, home_b);
    for _ in 0..20 {
        let kg =
            sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, b, seam_b, 180.0));
        if kg > 0.0 {
            break;
        }
    }
    set_dig_days(&mut sim, b, seam_b, 300.0);
    teach(&mut sim, b, "core:technique/wooden_railway");
    set_timber(&mut sim, b, 1_000.0);
    let lines = sim.land().ways.list.len();
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, b));
    assert_eq!(sim.land().ways.list.len(), lines + 1, "a line of its own");
    let own = sim.land().ways.list.last().cloned().expect("its line");
    assert!(
        own.segments
            .iter()
            .all(|s| s.keeper == Keeper::Household(b))
    );
    let (_, own_home) = own.ends().expect("ends");
    assert!(within(&sim, own_home, home_b, 40.0));
    assert!(
        sim.land()
            .wagons
            .list
            .iter()
            .any(|w| w.owner == b && w.at == own_home && !w.made()),
        "its wagon begun at its home end"
    );
    // A line `c` keeps in the other settlement, from a pit to its home, and a made wagon of
    // `b`'s standing at its pit end.
    let home_c = sim.people().household(c).expect("c").home;
    let seam_c = contour_seam(&mut sim, home_c);
    let (_, pit_c, _) = laid_line(&mut sim, c, home_c, seam_c);
    let there = add(&mut sim, b, wagon_v, pit_c);
    let ways_rev = sim.land().ways.revision();
    // `b`'s people join `c`: only the wagon on `c`'s line passes; `b`'s lines and all else on
    // them stand as they were, `b`'s still, which nobody now reaches.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, b, c));
    assert_eq!(rail_owner(&sim, there), c);
    assert!(
        keepers(&sim, line)
            .iter()
            .all(|&k| k == Keeper::Household(b))
    );
    assert_eq!(
        [wagon, engine, begun, stranded].map(|w| rail_owner(&sim, w)),
        [b, b, b, a]
    );
    assert_eq!(sim.land().ways.revision(), ways_rev);
    saves_alike(&mut sim);
}

#[test]
fn a_line_nobody_holds_is_taken_up_by_a_household_that_digs_at_its_pit_and_lives_by_its_end() {
    use civ_land::ways::Keeper;
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let seam = contour_seam(&mut sim, home);
    let (line, pit_cell, home_cell) = laid_line(&mut sim, household, home, seam);
    // The line was a household's that is no more, and its made wagon and its engine stand at
    // the pit end.
    let gone = sim.allocate_id_for_tests();
    for w in &mut sim.land_mut_for_tests().ways.list {
        for s in &mut w.segments {
            s.keeper = Keeper::Household(gone);
        }
    }
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, gone, v, pit_cell)
        })
    };
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let wagon = add(&mut sim, wagon_v);
    let engine = add(&mut sim, engine_v);
    teach(&mut sim, household, "core:technique/wooden_railway");
    set_timber(&mut sim, household, 1_000.0);
    // Not digging there, it takes up nothing.
    set_dig_days(&mut sim, household, seam, 0.0);
    let rev = sim.land().ways.revision();
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(gone)]);
    assert_eq!(sim.land().ways.revision(), rev);
    // Digging there a day a week, which would not repay laying a line of its own, it takes up
    // the line nobody holds with the wagon and engine standing on it, begins no other wagon and
    // lays no other line.
    set_dig_days(&mut sim, household, seam, 52.0);
    let r = sim
        .with_ctx_for_tests(|pop, ctx| pop.line_reckoning_for_tests(ctx, household))
        .expect("a line weighed");
    let life = sim.rules().catalog.vehicles[wagon_vehicle(&sim)].life_years;
    assert!(r.saves_h_year * life < r.cost_h, "{r:?}");
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(household)]);
    assert_ne!(sim.land().ways.revision(), rev);
    assert_eq!(
        [wagon, engine].map(|w| rail_owner(&sim, w)),
        [household, household]
    );
    assert_eq!(
        (sim.land().ways.list.len(), sim.land().wagons.list.len()),
        (1, 2)
    );
    assert!((timber_held(&sim, household) - 1_000.0).abs() < 1e-6);
    // Its own now, with its engine at the pit end, a session's digging goes aboard its wagon
    // for its train, more than a person carries.
    let carry = sim.rules().people.household.carry_kg;
    let kg =
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, household, seam, 180.0));
    assert_eq!(kg, 0.0, "nothing carried");
    let aboard: f64 = sim
        .people()
        .consignments
        .iter()
        .filter(|c| c.boat == wagon && c.owner == household)
        .map(|c| c.stores.iter().sum::<f64>())
        .sum();
    assert!(aboard > 2.0 * carry, "{aboard}");
    assert!(
        within(&sim, home_cell, home, 40.0),
        "the line ends by its home"
    );
    saves_alike(&mut sim);
    // Weighed again, nothing more is taken or begun.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(
        (sim.land().ways.list.len(), sim.land().wagons.list.len()),
        (1, 2)
    );
}

/// The chronicle's entries telling a line taken up, oldest first.
fn line_taken_up_entries(sim: &Sim) -> Vec<civ_agents::ChronicleEvent> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::LineTakenUp)
        .cloned()
        .collect()
}

/// A line nobody holds, taken up, is told once (backlog D, nineteenth item; the eighteenth item's
/// "Not yet"): nothing while the household weighs it and takes nothing; once it takes the line
/// up, with a wagon half made and an engine standing at its pit end, one entry naming its elder,
/// in its settlement, placed at the line's end beside its home, counting the two rail vehicles,
/// in words giving the line's length and what stood on it; weighed again, nothing more is told;
/// and it saves and loads with the entry.
#[test]
fn a_line_nobody_holds_taken_up_is_told_once_with_what_stood_on_it() {
    use civ_land::ways::Keeper;
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let seam = contour_seam(&mut sim, home);
    let (line, pit_cell, _) = laid_line(&mut sim, household, home, seam);
    let gone = sim.allocate_id_for_tests();
    for w in &mut sim.land_mut_for_tests().ways.list {
        for s in &mut w.segments {
            s.keeper = Keeper::Household(gone);
        }
    }
    let add = |sim: &mut Sim, v: usize| {
        sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, gone, v, pit_cell)
        })
    };
    let (wagon_v, engine_v) = (wagon_vehicle(&sim), engine_vehicle(&sim));
    let wagon = add(&mut sim, wagon_v);
    add(&mut sim, engine_v);
    // The wagon is half made: 40 of its 120 hours' work done.
    for v in &mut sim.land_mut_for_tests().wagons.list {
        if v.id == wagon {
            (v.labour_h, v.work_h) = (120.0, 40.0);
        }
    }
    teach(&mut sim, household, "core:technique/wooden_railway");
    set_timber(&mut sim, household, 1_000.0);
    set_dig_days(&mut sim, household, seam, 0.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(gone)]);
    assert!(
        line_taken_up_entries(&sim).is_empty(),
        "nothing taken, nothing told"
    );
    set_dig_days(&mut sim, household, seam, 52.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(household)]);
    let told = line_taken_up_entries(&sim);
    assert_eq!(told.len(), 1, "{told:?}");
    let t = &told[0];
    assert_eq!(t.people.len(), 1);
    assert!(
        sim.people()
            .household(household)
            .expect("there")
            .members
            .contains(&t.people[0])
    );
    let settlement = sim.people().household(household).and_then(|x| x.settlement);
    assert_eq!(t.settlement, settlement);
    assert_eq!(t.number, 2.0, "a wagon and an engine");
    let w = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == line)
        .expect("the line");
    let (first, last) = w.ends().expect("ends");
    let cells: usize = w.segments.iter().map(|s| s.cells.len()).sum();
    let length_m = f64::from(sim.map().cell_size_m) * cells as f64;
    let centre = |c: u32| civ_agents::population::cell_centre(sim.map(), c as usize);
    let d = |c: u32| {
        let at = centre(c);
        (at.0 - home.0).hypot(at.1 - home.1)
    };
    let home_end = if d(first) <= d(last) { first } else { last };
    assert_eq!(t.place, Some(centre(home_end)));
    let elder = sim.people().name_of(t.people[0]);
    assert_eq!(
        t.name,
        format!(
            "{elder}'s household took up a line of track nobody was left to keep, {length_m:.0} m \
             from a pit to its home, with a wagon and an engine, one half made, standing at its \
             ends."
        )
    );
    // Weighed again, nothing more is taken or told.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(line_taken_up_entries(&sim).len(), 1);
    saves_alike(&mut sim);
    assert_eq!(line_taken_up_entries(&sim).len(), 1);
}

/// A line taken up says whose it had been where the history keeps it (backlog D, twenty-third
/// item): the household no more that kept it kept as someone's, the words name them.
#[test]
fn a_line_taken_up_says_whose_it_had_been() {
    use civ_land::ways::Keeper;
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let seam = contour_seam(&mut sim, home);
    let (line, pit_cell, _) = laid_line(&mut sim, household, home, seam);
    let gone = sim.allocate_id_for_tests();
    for w in &mut sim.land_mut_for_tests().ways.list {
        for s in &mut w.segments {
            s.keeper = Keeper::Household(gone);
        }
    }
    let engine_v = engine_vehicle(&sim);
    sim.with_ctx_for_tests(|_, ctx| {
        civ_agents::population::Population::add_wagon_for_tests(ctx, gone, engine_v, pit_cell)
    });
    // Whose it had been: someone of another household.
    let whose = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h)
        .find(|h| h.id != household && !h.members.is_empty())
        .map(|h| h.members[0])
        .expect("someone");
    sim.with_ctx_for_tests(|pop, ctx| pop.note_gone_for_tests(ctx, gone, whose));
    assert_eq!(sim.people().gone_households, vec![(gone, whose)]);
    teach(&mut sim, household, "core:technique/wooden_railway");
    set_timber(&mut sim, household, 1_000.0);
    set_dig_days(&mut sim, household, seam, 52.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(household)]);
    let told = line_taken_up_entries(&sim);
    assert_eq!(told.len(), 1);
    let was = sim.people().name_of(whose);
    assert!(
        told[0].name.contains(&format!(
            "took up a line of track that had been {was}'s household's, which nobody was left to \
             keep, "
        )),
        "{}",
        told[0].name
    );
    assert!(
        told[0]
            .name
            .ends_with("with an engine, standing at its ends.")
    );
    // Nothing left in its name: a month forgets it.
    sim.with_ctx_for_tests(|pop, ctx| pop.gone_households_month_for_tests(ctx));
    assert!(sim.people().gone_households.is_empty());
}

/// A line still being laid that nobody is left to finish (backlog D; research 08-09 §1.2: what
/// nobody holds is taken up by first use, and §1.3: an investment is weighed by what is still to
/// be spent): a household that digs at its pit and lives by its end weighs taking it up as a line
/// of its own is weighed, on what is left: the hours a wagon would spare over its life against
/// the labour and timber of the track not yet laid (the made wagon nobody holds standing at its
/// pit end costs nothing). Where that does not repay it, it is left; where it does, though a line
/// laid afresh would not, it is taken up with the wagon, told as nobody left to finish it and
/// how much was laid, the wagon reckoned at what it spares its new keeper; its laying is then the
/// household's own way work, and once its track is whole its wagon brings the digging home.
#[test]
fn a_line_nobody_is_left_to_finish_is_taken_up_where_its_rest_repays_and_then_runs() {
    use civ_land::ways::Keeper;
    let mut sim = village(3);
    let household = first_household(&sim);
    let home = sim.people().household(household).expect("household").home;
    let seam = contour_seam(&mut sim, home);
    let (line, pit_cell, home_cell) = part_laid_line(&mut sim, household, home, seam, Some(0.6));
    let gone = sim.allocate_id_for_tests();
    for w in &mut sim.land_mut_for_tests().ways.list {
        for s in &mut w.segments {
            s.keeper = Keeper::Household(gone);
        }
    }
    let way = |sim: &Sim| {
        sim.land()
            .ways
            .list
            .iter()
            .find(|w| w.id == line)
            .cloned()
            .expect("the line")
    };
    let track = way(&sim).track.expect("its track");
    let from = civ_agents::population::LAID_FROM_M;
    let laid_share = |sim: &Sim| {
        let w = way(sim);
        let (done, whole) = w.segments.iter().fold((0.0, 0.0), |(d, a), s| {
            let n = s.cells.len() as f64;
            (
                d + n * f64::from(s.built_m - from),
                a + n * f64::from(s.corridor_m - from),
            )
        });
        done / whole
    };
    let laid = laid_share(&sim);
    assert!((laid - 0.6).abs() < 1e-3, "{laid}");
    let wagon_v = wagon_vehicle(&sim);
    let wagon = sim.with_ctx_for_tests(|_, ctx| {
        civ_agents::population::Population::add_wagon_for_tests(ctx, gone, wagon_v, pit_cell)
    });
    teach(&mut sim, household, "core:technique/wooden_railway");
    set_timber(&mut sim, household, 1_000.0);
    // The household's reckoning of a line laid afresh, at a day a week: what a dig day spares,
    // and its cost of timber.
    let def = sim.rules().catalog.vehicles[wagon_v].clone();
    let reckon = |sim: &mut Sim, days: f64| {
        set_dig_days(sim, household, seam, days);
        sim.with_ctx_for_tests(|pop, ctx| pop.line_reckoning_for_tests(ctx, household))
            .expect("a line weighed")
    };
    let r = reckon(&mut sim, 52.0);
    // The same cells; its bed graded for a pushed wagon, a little apart from the one laid.
    assert_eq!(r.cells, way(&sim).segments[0].cells, "the same line");
    let timber_h = (r.cost_h - f64::from(r.track.labour_h) - def.labour_h)
        / (f64::from(r.track.good_kg) + def.material_kg);
    assert!(timber_h > 0.0);
    let left = 1.0 - laid;
    let rest_h = left * (f64::from(track.labour_h) + f64::from(track.good_kg) * timber_h);
    let afresh_h = r.cost_h;
    let per_day = r.saves_h_year * def.life_years / 52.0;
    assert!(rest_h < afresh_h);
    // Too few dig days to repay the rest of its track: it is left.
    let few = 0.5 * rest_h / per_day;
    let r = reckon(&mut sim, few);
    assert!(r.saves_h_year * def.life_years < rest_h, "{r:?}");
    let rev = sim.land().ways.revision();
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(gone)]);
    assert_eq!(rail_owner(&sim, wagon), gone);
    assert_eq!(sim.land().ways.revision(), rev);
    assert_eq!(
        (sim.land().ways.list.len(), sim.land().wagons.list.len()),
        (1, 1)
    );
    assert!(line_taken_up_entries(&sim).is_empty());
    // Enough to repay the rest, though not a line laid afresh: it is taken up with its wagon.
    let enough = 0.5 * (rest_h + afresh_h) / per_day;
    let r = reckon(&mut sim, enough);
    assert!(
        r.saves_h_year * def.life_years > rest_h && r.saves_h_year * def.life_years < r.cost_h,
        "{r:?}, rest {rest_h} h"
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, household));
    assert_eq!(keepers(&sim, line), vec![Keeper::Household(household)]);
    assert_eq!(rail_owner(&sim, wagon), household);
    assert_eq!(
        (sim.land().ways.list.len(), sim.land().wagons.list.len()),
        (1, 1),
        "no other line or wagon"
    );
    assert!((timber_held(&sim, household) - 1_000.0).abs() < 1e-6);
    assert!(
        (laid_share(&sim) - laid).abs() < 1e-9,
        "nothing laid by taking it"
    );
    let saves = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == wagon)
        .map(|w| w.saves_h_year)
        .expect("the wagon");
    assert!(
        (f64::from(saves) - r.saves_h_year).abs() < 1e-3 * r.saves_h_year,
        "the wagon reckoned at what it spares its new keeper: {saves} against {}",
        r.saves_h_year
    );
    let told = line_taken_up_entries(&sim);
    assert_eq!(told.len(), 1);
    assert!(
        told[0].name.contains("nobody was left to finish")
            && told[0]
                .name
                .contains("from a pit to its home, 60% laid, with a wagon"),
        "{}",
        told[0].name
    );
    // Its laying is now its own way work: what is left of the track, each hour sparing what its
    // wagon is reckoned to spare over its life, spread over the track's labour.
    let person = sim
        .people()
        .household(household)
        .expect("household")
        .members[0];
    let facts = sim
        .with_ctx_for_tests(|pop, ctx| pop.way_facts_for_tests(ctx, household, person))
        .expect("way work");
    assert_eq!(facts.way, line);
    assert!(
        (facts.left_h - left * f64::from(track.labour_h)).abs() < 1e-2,
        "{facts:?}"
    );
    let per_hour = f64::from(saves) * def.life_years / f64::from(track.labour_h);
    assert!(
        (facts.saves_per_hour - per_hour).abs() < 1e-6 * per_hour,
        "{facts:?}"
    );
    saves_alike(&mut sim);
    // Before its track is whole, a session's digging comes home as one person carries it.
    let carry = sim.rules().people.household.carry_kg;
    let carried =
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, household, seam, 180.0));
    assert!(
        carried > 0.0 && carried <= carry + 1e-9,
        "carried home: {carried}"
    );
    // It lays the rest with its own timber and hours, and then its wagon brings the digging home.
    let rest_kg = left * f64::from(track.good_kg);
    set_timber(&mut sim, household, rest_kg + 100.0);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.way_work_for_tests(ctx, household, line, facts.left_h + 1.0)
    });
    assert!(laid_share(&sim) > 1.0 - 1e-6, "{}", laid_share(&sim));
    assert!(
        (timber_held(&sim, household) - 100.0).abs() < 1.0,
        "its timber for the rest: {} kg left",
        timber_held(&sim, household)
    );
    let by_wagon =
        sim.with_ctx_for_tests(|pop, ctx| pop.dig_and_bring_for_tests(ctx, household, seam, 180.0));
    assert!(by_wagon > 2.0 * carry, "{by_wagon} against {carry} by hand");
    let at = sim
        .land()
        .wagons
        .list
        .iter()
        .find(|w| w.id == wagon)
        .expect("the wagon")
        .at;
    assert_eq!(at, home_cell, "left at the home end");
    assert!(within(&sim, home_cell, home, 40.0));
    saves_alike(&mut sim);
}

/// A line still being laid passes to the household its keeper's people join where that household
/// would take it up as it stands (backlog D, twenty-eighth item; research 08-09's succession row:
/// what is held passes to heirs, and §1.3: an investment is weighed by what is still to be spent):
/// the heir digs most at the pit by one end and lives by the other, and the rest of its track
/// repays it; the made wagon at its pit end passes with it, reckoned at what it spares the heir,
/// and nothing is told as taken up. Where the rest would not repay it, the line stays the gone
/// household's, and its wagon with it, for whoever takes it up by first use.
#[test]
fn a_line_still_being_laid_passes_to_an_heir_it_would_serve() {
    use civ_land::ways::Keeper;
    for pays in [false, true] {
        let mut sim = village(3);
        let heir = first_household(&sim);
        let home = sim.people().household(heir).expect("household").home;
        let settlement = sim.people().household(heir).expect("household").settlement;
        let keeper = sim
            .people()
            .households
            .iter()
            .map(|(_, h)| h)
            .filter(|h| h.id != heir && h.settlement == settlement && !h.members.is_empty())
            .map(|h| h.id)
            .min()
            .expect("a second household of the settlement");
        let seam = contour_seam(&mut sim, home);
        // A line from the heir's pit to beside its home, 60% laid, kept by the other household.
        let (line, pit_cell, _) = part_laid_line(&mut sim, heir, home, seam, Some(0.6));
        for w in &mut sim.land_mut_for_tests().ways.list {
            for s in &mut w.segments {
                s.keeper = Keeper::Household(keeper);
            }
        }
        let wagon_v = wagon_vehicle(&sim);
        let wagon = sim.with_ctx_for_tests(|_, ctx| {
            civ_agents::population::Population::add_wagon_for_tests(ctx, keeper, wagon_v, pit_cell)
        });
        teach(&mut sim, heir, "core:technique/wooden_railway");
        set_timber(&mut sim, heir, 1_000.0);
        // The heir's reckoning, as in the line taken up by first use: what the rest of the track
        // takes, and what a dig day spares.
        let def = sim.rules().catalog.vehicles[wagon_v].clone();
        let reckon = |sim: &mut Sim, days: f64| {
            set_dig_days(sim, heir, seam, days);
            sim.with_ctx_for_tests(|pop, ctx| pop.line_reckoning_for_tests(ctx, heir))
                .expect("a line weighed")
        };
        let r = reckon(&mut sim, 52.0);
        let track = sim
            .land()
            .ways
            .list
            .iter()
            .find(|w| w.id == line)
            .and_then(|w| w.track.clone())
            .expect("its track");
        let timber_h = (r.cost_h - f64::from(r.track.labour_h) - def.labour_h)
            / (f64::from(r.track.good_kg) + def.material_kg);
        let rest_h = 0.4 * (f64::from(track.labour_h) + f64::from(track.good_kg) * timber_h);
        let per_day = r.saves_h_year * def.life_years / 52.0;
        let days = if pays {
            0.5 * (rest_h + r.cost_h) / per_day
        } else {
            0.5 * rest_h / per_day
        };
        let r = reckon(&mut sim, days);
        let spares = r.saves_h_year * def.life_years;
        assert_eq!(spares > rest_h, pays, "{r:?}, rest {rest_h} h");
        assert!(spares < r.cost_h, "a line laid afresh would not repay it");
        // The other household's people join the heir.
        sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, keeper, heir));
        assert!(sim.people().household(keeper).is_none());
        if pays {
            assert_eq!(keepers(&sim, line), vec![Keeper::Household(heir)]);
            assert_eq!(rail_owner(&sim, wagon), heir);
            let saves = sim
                .land()
                .wagons
                .list
                .iter()
                .find(|w| w.id == wagon)
                .map(|w| f64::from(w.saves_h_year))
                .expect("the wagon");
            assert!(
                (saves - r.saves_h_year).abs() < 1e-3 * r.saves_h_year,
                "{saves} against {}",
                r.saves_h_year
            );
            assert!(
                line_taken_up_entries(&sim).is_empty(),
                "passed, not taken up"
            );
            // Its laying is the heir's own way work.
            let person = sim.people().household(heir).expect("household").members[0];
            let facts = sim
                .with_ctx_for_tests(|pop, ctx| pop.way_facts_for_tests(ctx, heir, person))
                .expect("way work");
            assert_eq!(facts.way, line);
            assert!(
                (facts.left_h - 0.4 * f64::from(track.labour_h)).abs() < 1e-2,
                "{facts:?}"
            );
        } else {
            assert_eq!(keepers(&sim, line), vec![Keeper::Household(keeper)]);
            assert_eq!(rail_owner(&sim, wagon), keeper);
            // Nobody's, it is the heir's to take up by first use once its rest repays it.
            let r = reckon(&mut sim, 0.5 * (rest_h + r.cost_h) / per_day);
            assert!(r.saves_h_year * def.life_years > rest_h);
            sim.with_ctx_for_tests(|pop, ctx| pop.review_line_for_tests(ctx, heir));
            assert_eq!(keepers(&sim, line), vec![Keeper::Household(heir)]);
            assert_eq!(line_taken_up_entries(&sim).len(), 1);
        }
        saves_alike(&mut sim);
    }
}
