//! Linear banks retain explicit borrow earth and their sub-grid crest through snapshots.
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::{
    RectCm,
    banks::{self, BankSegment},
    earth::{self, EarthKind, Earthwork},
};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};
use std::{path::Path, sync::OnceLock};
fn content() -> &'static ContentRegistry {
    static C: OnceLock<ContentRegistry> = OnceLock::new();
    C.get_or_init(|| {
        civ_content::load(
            &civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("root"),
        )
        .registry
        .expect("content")
    })
}
fn fixture() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Bank".into(),
            seed: 2,
            preset_id: "core:worldgen/river_valley".into(),
            size_cells: 512,
            band_size: 30,
            neighbours: vec![],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("world");
    let household = sim
        .people()
        .households
        .iter()
        .next()
        .expect("household")
        .1
        .id;
    let work = sim.allocate_id_for_tests();
    let borrow = sim.allocate_id_for_tests();
    let segment = BankSegment {
        work,
        borrow,
        a: [200.0, 200.0],
        b: [200.0, 224.0],
        height_m: 1.5,
        crest_width_m: 1.0,
        side_run: 2.0,
        compacted_per_bank: 0.9,
        settlement_m: 0.1,
        erosion_m: 0.0,
        breached: false,
        sediment_m3: 0.0,
        piping: 0.0,
        refill_m3: 0.0,
    };
    let make = |id, kind, rect| Earthwork {
        id,
        kind,
        rect,
        level_cm: 0,
        side_run_cm: 200,
        plot: None,
        deposit: None,
        heap: None,
        household,
        cut_m3: 0.0,
        done: 0.0,
        version: earth::EARTH_VERSION,
        begun: sim.now(),
    };
    let records = [
        make(
            work,
            EarthKind::Bank,
            RectCm {
                x: 19300,
                y: 20000,
                w: 1400,
                h: 2400,
            },
        ),
        make(
            borrow,
            EarthKind::Pit,
            RectCm {
                x: 18000,
                y: 20000,
                w: 1000,
                h: 2400,
            },
        ),
    ];
    let map = sim.map().clone();
    let land = sim.land_mut_for_tests();
    land.earthworks.extend(records);
    banks::place_from_borrow(&segment, &mut land.earthworks, &map, &mut land.ground, 80.0)
        .expect("move soil");
    land.banks.push(segment);
    sim
}
#[test]
fn bank_geometry_borrow_earth_and_boundary_round_trip_exactly() {
    let mut sim = fixture();
    let map = sim.map().clone();
    let land = sim.land_mut_for_tests();
    let depths: Vec<_> = (0..map.cell_count())
        .map(|c| (2.0 - land.floodplain.cell_hand[c] - land.ground.at(c)).max(0.0))
        .collect();
    banks::overtop_day(
        &mut land.banks[0],
        &land.earthworks[0],
        &map,
        &land.floodplain,
        &depths,
        banks::BankParams::default(),
        &mut land.ground,
    );
    // Engineered fixture may be high above its drainage datum; force a local overflowing surface.
    if land.banks[0].sediment_m3 == 0.0 {
        let depths = vec![1000.0; map.cell_count()];
        banks::overtop_day(
            &mut land.banks[0],
            &land.earthworks[0],
            &map,
            &land.floodplain,
            &depths,
            banks::BankParams {
                erosion_per_head_day: 0.0000001,
                ..banks::BankParams::default()
            },
            &mut land.ground,
        );
    }
    assert!(land.banks[0].sediment_m3 > 0.0);
    land.banks[0].piping = 0.375;
    let d = tempfile::tempdir().expect("dir");
    let saves = SaveDir::create(d.path(), civ_schema::SAVE_EXTENSION).expect("saves");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "bank").expect("save");
    let loaded = persist::load(&saved.path, content()).expect("load");
    assert_eq!(sim.land().banks, loaded.land().banks);
    for (a, b) in persist::encode_sections(&sim)
        .iter()
        .zip(persist::encode_sections(&loaded))
    {
        assert_eq!(a.bytes, b.bytes, "{}", a.tag);
    }
    let bytes = civ_sim::frames::earthworks::earthworks_response(&loaded);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let bank = response
        .body_as_earthworks()
        .expect("earthworks")
        .works()
        .expect("works")
        .iter()
        .find(|w| w.kind() == 3)
        .expect("bank");
    assert_eq!(bank.bank_a().expect("a").x(), 200.0);
    assert_eq!(bank.bank_b().expect("b").y(), 224.0);
    assert!(bank.bank_height_m() > 0.65);
    assert!(bank.words().expect("words").contains("borrow pit"));
    let mut replayed =
        earth::GroundDelta::new(sim.map().width, sim.map().height, sim.map().cell_size_m);
    for w in &sim.land().earthworks {
        earth::replay(w, sim.map(), &mut replayed);
    }
    for b in &sim.land().banks {
        banks::replay(
            b,
            sim.land()
                .earthworks
                .iter()
                .find(|w| w.id == b.work)
                .expect("work"),
            sim.map(),
            &mut replayed,
        );
    }
    for c in 0..sim.map().cell_count() {
        assert!(
            (replayed.at(c) - sim.land().ground.at(c)).abs() < 1e-4,
            "cell {c}"
        );
    }
}
#[test]
fn malformed_geometry_duplicate_borrow_and_missing_sources_are_refused() {
    for variant in 0..11 {
        let mut sim = fixture();
        let land = sim.land_mut_for_tests();
        match variant {
            0 => land.banks[0].height_m = f64::NAN,
            1 => land.banks[0].compacted_per_bank = 0.0,
            2 => land.banks[0].borrow = land.banks[0].work,
            3 => {
                land.banks.push(land.banks[0]);
            }
            4 => land.earthworks[0].cut_m3 += 1.0,
            5 => land.earthworks[0].rect.x = -1,
            6 => land.earthworks[0].rect.w = 1,
            7 => land.banks[0].sediment_m3 = f64::NAN,
            8 => land.banks[0].piping = f64::NAN,
            9 => land.banks[0].piping = 1.5,
            _ => land.banks[0].sediment_m3 = 10000.0,
        }
        let d = tempfile::tempdir().expect("dir");
        let saves = SaveDir::create(d.path(), civ_schema::SAVE_EXTENSION).expect("saves");
        let saved =
            persist::save(&mut sim, &saves, SaveKind::Manual, "invalid").expect("container");
        assert!(
            persist::load(&saved.path, content()).is_err(),
            "variant {variant}"
        );
    }
}

#[test]
fn schema_99_migrates_to_no_banks_and_refuses_new_records_in_old_headers() {
    for with_bank in [false, true] {
        let mut sim = fixture();
        if !with_bank {
            sim.land_mut_for_tests().banks.clear();
            sim.land_mut_for_tests().earthworks.clear();
            let map = sim.map();
            let ground = earth::GroundDelta::new(map.width, map.height, map.cell_size_m);
            sim.land_mut_for_tests().ground = ground;
        }
        let dir = tempfile::tempdir().expect("dir");
        let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("saves");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old").expect("save");
        let reader = commons_persist::SnapshotReader::open_file(
            &saved.path,
            commons_persist::Limits::default(),
        )
        .expect("reader");
        let mut info = reader.info().clone();
        info.schema_version = persist::SCHEMA_V99;
        let legacy = commons_persist::publish_file(
            dir.path(),
            "legacy.tcesave",
            &info,
            &persist::encode_sections(&sim),
            commons_persist::DEFAULT_ZSTD_LEVEL,
        )
        .expect("publish");
        let loaded = persist::load(&legacy.path, content());
        if with_bank {
            assert!(loaded.is_err());
        } else {
            assert!(loaded.expect("99 loads").land().banks.is_empty());
        }
    }
}

#[test]
fn schema_100_keeps_banks_without_inventing_sediment_and_refuses_new_stocks() {
    for with_sediment in [false, true] {
        let mut sim = fixture();
        if with_sediment {
            sim.land_mut_for_tests().banks[0].sediment_m3 = 1.0;
        }
        let dir = tempfile::tempdir().expect("dir");
        let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("saves");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old bank").expect("save");
        let reader = commons_persist::SnapshotReader::open_file(
            &saved.path,
            commons_persist::Limits::default(),
        )
        .expect("reader");
        let mut info = reader.info().clone();
        info.schema_version = persist::SCHEMA_V100;
        let legacy = commons_persist::publish_file(
            dir.path(),
            "legacy.tcesave",
            &info,
            &persist::encode_sections(&sim),
            commons_persist::DEFAULT_ZSTD_LEVEL,
        )
        .expect("publish");
        let loaded = persist::load(&legacy.path, content());
        if with_sediment {
            assert!(loaded.is_err());
        } else {
            let loaded = loaded.expect("100 loads");
            assert_eq!(loaded.land().banks, sim.land().banks);
            assert_eq!(loaded.land().ground, sim.land().ground);
        }
    }
}

#[test]
fn schema_102_keeps_banks_undamaged_and_refuses_piping_in_old_headers() {
    for with_piping in [false, true] {
        let mut sim = fixture();
        if with_piping {
            sim.land_mut_for_tests().banks[0].piping = 0.25;
        }
        let dir = tempfile::tempdir().expect("dir");
        let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("saves");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old bank").expect("save");
        let reader = commons_persist::SnapshotReader::open_file(
            &saved.path,
            commons_persist::Limits::default(),
        )
        .expect("reader");
        let mut info = reader.info().clone();
        info.schema_version = persist::SCHEMA_V102;
        let legacy = commons_persist::publish_file(
            dir.path(),
            "legacy.tcesave",
            &info,
            &persist::encode_sections(&sim),
            commons_persist::DEFAULT_ZSTD_LEVEL,
        )
        .expect("publish");
        let loaded = persist::load(&legacy.path, content());
        if with_piping {
            assert!(loaded.is_err());
        } else {
            let loaded = loaded.expect("102 loads");
            assert_eq!(loaded.land().banks, sim.land().banks);
            assert!(loaded.land().banks.iter().all(|b| b.piping == 0.0));
        }
    }
}

#[test]
fn a_mended_bank_round_trips_and_schema_103_refuses_its_refill() {
    let mut sim = fixture();
    let map = sim.map().clone();
    let land = sim.land_mut_for_tests();
    let segment = land.banks[0];
    banks::place_from_borrow(&segment, &mut land.earthworks, &map, &mut land.ground, 1e9)
        .expect("finishes");
    land.banks[0].erosion_m = 0.2;
    land.banks[0].piping = 0.3;
    let (fill, rework) = land.banks[0].mend_need(&land.earthworks[0]);
    assert!(fill > 0.0 && rework > 0.0);
    banks::mend(
        &mut land.banks[0],
        &mut land.earthworks,
        &map,
        &mut land.ground,
        fill / 2.0,
        rework,
    )
    .expect("mends");
    assert!(land.banks[0].refill_m3 > 0.0 && land.banks[0].piping == 0.0);
    assert!(
        sim.land()
            .problems(sim.map(), sim.rules().land.habitats.len(), u64::MAX)
            .is_empty()
    );
    let dir = tempfile::tempdir().expect("dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("saves");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "mended").expect("save");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(sim.land().banks, loaded.land().banks);
    assert_eq!(sim.land().ground, loaded.land().ground);
    let reader =
        commons_persist::SnapshotReader::open_file(&saved.path, commons_persist::Limits::default())
            .expect("reader");
    let mut info = reader.info().clone();
    info.schema_version = persist::SCHEMA_V103;
    let legacy = commons_persist::publish_file(
        dir.path(),
        "legacy.tcesave",
        &info,
        &persist::encode_sections(&sim),
        commons_persist::DEFAULT_ZSTD_LEVEL,
    )
    .expect("publish");
    assert!(persist::load(&legacy.path, content()).is_err());
}

#[test]
fn lived_day_erodes_once_and_repeated_depth_queries_do_not() {
    let sim = fixture();
    let map = sim.map().clone();
    let mut land = sim.land().clone();
    let mut params = sim.rules().land.clone();
    params.banks.erosion_per_head_day = 0.00000001;
    // The saved construction fixture is not beside a river. Give this calendar-only check
    // an explicit flat compartment connected to reach 0; it is not a generated flood example.
    let mut reach = land.floodplain.reaches[0].clone();
    reach.cells = (0..map.cell_count() as u32).collect();
    reach.hands = vec![0.0; map.cell_count()];
    reach.cumulative_v_m3 = vec![0.0; map.cell_count()];
    reach.transit_time_s = 60.0;
    land.floodplain = civ_world::hydraulics::WorldFloodplain {
        reaches: vec![reach],
        cell_reach: vec![0; map.cell_count()],
        cell_hand: vec![0.0; map.cell_count()],
    };
    // Engineering flood: every reach is loaded, avoiding any scripted household response.
    let until_day = land.weather.today.day + 4;
    land.river_forcings = map
        .reaches
        .iter()
        .map(|reach| civ_land::RiverForcing {
            reach: reach.id,
            discharge_m3s: 1_000_000.0,
            until_day,
            influence: 0,
        })
        .collect();
    let flows = land.river_flows(&map, &params, land.weather.today.day);
    land.update_floods(&map, flows);
    let day = land.stock_day + 1;
    land.advance_to_day(&params, &map, day);
    assert!(
        land.banks[0].sediment_m3 > 0.0,
        "the controlled river flood must reach the crest"
    );
    assert!(
        !land.banks[0].breached,
        "the two-day fixture must leave a residual crest"
    );
    let bank = land.banks[0];
    let ground = land.ground.clone();
    land.update_floods(&map, land.reach_discharges.clone());
    land.update_floods(&map, land.reach_discharges.clone());
    land.advance_to_day(&params, &map, day);
    assert_eq!(land.banks[0], bank);
    assert_eq!(land.ground, ground);
    land.advance_to_day(&params, &map, day + 1);
    assert!(land.banks[0].sediment_m3 > bank.sediment_m3);
}

#[test]
fn a_one_day_flood_charges_its_elapsed_erosion_before_the_forcing_expires() {
    let sim = fixture();
    let map = sim.map().clone();
    let mut land = sim.land().clone();
    let mut params = sim.rules().land.clone();
    params.banks.erosion_per_head_day = 0.00000001;
    // The saved construction fixture is not beside a river. Give this calendar-only check
    // an explicit flat compartment connected to reach 0; it is not a generated flood example.
    let mut reach = land.floodplain.reaches[0].clone();
    reach.cells = (0..map.cell_count() as u32).collect();
    reach.hands = vec![0.0; map.cell_count()];
    reach.cumulative_v_m3 = vec![0.0; map.cell_count()];
    reach.transit_time_s = 60.0;
    land.floodplain = civ_world::hydraulics::WorldFloodplain {
        reaches: vec![reach],
        cell_reach: vec![0; map.cell_count()],
        cell_hand: vec![0.0; map.cell_count()],
    };

    let until_day = land.weather.today.day + 1;
    land.river_forcings = map
        .reaches
        .iter()
        .map(|reach| civ_land::RiverForcing {
            reach: reach.id,
            discharge_m3s: 1_000_000.0,
            until_day,
            influence: 0,
        })
        .collect();
    let flows = land.river_flows(&map, &params, land.weather.today.day);
    land.update_floods(&map, flows);
    let day = land.stock_day + 1;
    land.advance_to_day(&params, &map, day);
    assert!(
        land.banks[0].sediment_m3 > 0.0,
        "the elapsed loaded day must count"
    );
    let bank = land.banks[0];
    land.advance_to_day(&params, &map, day + 1);
    assert_eq!(
        land.banks[0], bank,
        "the expired override must not charge a further day"
    );
}

/// The ground a bank reserved before 2026-12-31: rounded out to whole centimetres with no thought
/// for a foot that lies on one.
fn ground_as_it_was(bank: &BankSegment) -> RectCm {
    let length = bank.length_m();
    let reach = bank.crest_width_m / 2.0 + bank.side_run * bank.height_m;
    let normal = [
        (bank.b[1] - bank.a[1]) / length,
        (bank.a[0] - bank.b[0]) / length,
    ];
    let ends = |axis: usize| {
        let feet = [bank.a, bank.b]
            .iter()
            .flat_map(|p| [-1.0, 1.0].map(|sign| p[axis] + sign * normal[axis] * reach))
            .collect::<Vec<_>>();
        let lo = feet.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = feet.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        ((lo * 100.0).floor() as i32, (hi * 100.0).ceil() as i32)
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    RectCm {
        x: x0,
        y: y0,
        w: (x1 - x0).max(1),
        h: (y1 - y0).max(1),
    }
}

/// `bank` laid out where the fixture's stood, on `ground`, with a borrow pit 19 m square and no
/// earth moved yet.
fn lay_out(sim: &mut Sim, bank: BankSegment, ground: RectCm) {
    let map = sim.map().clone();
    let land = sim.land_mut_for_tests();
    land.ground = earth::GroundDelta::new(map.width, map.height, map.cell_size_m);
    land.banks[0] = bank;
    let pit = RectCm {
        x: 23_000,
        y: 20_000,
        w: 1_900,
        h: 1_900,
    };
    for (work, rect) in land.earthworks.iter_mut().zip([ground, pit]) {
        (work.rect, work.cut_m3, work.done) = (rect, 0.0, 0.0);
    }
}

/// The banks of 0.3 m along the grid whose foot the ground reserved before 2026-12-31 left out.
fn banks_left_out(like: BankSegment) -> impl Iterator<Item = BankSegment> {
    (2_000..2_200)
        .map(move |k| {
            let x = f64::from(k) / 10.0;
            BankSegment {
                a: [x, 200.0],
                b: [x, 224.0],
                height_m: 0.3,
                settlement_m: 0.0,
                ..like
            }
        })
        .filter(|b| !b.inside_envelope(ground_as_it_was(b)))
}

/// A bank of 320 m³ laid 0.11 m³ dug at a time, its pit's earth reckoned as before 2026-12-31:
/// each visit's rounded into the pit's 32 bits. Litres lie in it that no pit gave.
fn lay_by_visits_as_it_was(sim: &mut Sim) {
    let bank = BankSegment {
        a: [200.0, 200.0],
        b: [200.0, 232.0],
        height_m: 2.0,
        settlement_m: 0.0,
        ..sim.land().banks[0]
    };
    lay_out(sim, bank, bank.envelope());
    let map = sim.map().clone();
    let land = sim.land_mut_for_tests();
    let mut dug_as_it_was = 0.0_f32;
    while land.earthworks[0].done < 1.0 {
        let works = &mut land.earthworks;
        let dug =
            banks::place_from_borrow(&bank, works, &map, &mut land.ground, 0.11).expect("lays it");
        dug_as_it_was += dug as f32;
    }
    land.earthworks[1].cut_m3 = dug_as_it_was;
}

fn saved(sim: &mut Sim) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("saves");
    let file = persist::save(sim, &saves, SaveKind::Manual, "bank").expect("written");
    (dir, file.path)
}

/// The sections in which two worlds' saves differ.
fn differing(a: &Sim, b: &Sim) -> Vec<String> {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(&b)
        .filter(|(x, y)| x.bytes != y.bytes)
        .map(|(x, _)| x.tag.to_string())
        .collect()
}

/// A world set right as it was loaded is sound, wants saving, and lives on; saved again it loads
/// with nothing left to set right and not a bit changed.
fn sound_and_lives_on(mut sim: Sim) {
    assert_eq!(sim.problems(), Vec::<String>::new());
    assert!(sim.is_dirty(), "what was set right is not in its save");
    for _ in 0..2 {
        let (_dir, path) = saved(&mut sim);
        let again = persist::load(&path, content()).expect("loads again");
        assert_eq!(again.banks_mended(), 0);
        assert!(!again.is_dirty());
        assert_eq!(differing(&sim, &again), Vec::<String>::new());
        sim.advance_minutes(1_440).expect("lives on");
        assert_eq!(sim.problems(), Vec::<String>::new());
    }
}

/// A law in force of polity `pi`'s, to build a bank at `site`.
fn law_for(sim: &mut Sim, pi: usize, site: civ_agents::polity::BankSite) -> PermanentId {
    use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome, PolicyKind};
    let policy = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|d| d.kind == PolicyKind::BuildBank)
        .expect("a policy to build banks");
    let id = sim.allocate_id_for_tests();
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    let sponsor = pop.people.iter().next().expect("somebody").1.id;
    pop.polities[pi].laws.push(Law {
        id,
        policy: policy as u16,
        kind: PolicyKind::BuildBank,
        levy_share: 0.0,
        holder: None,
        relief_days: 0.0,
        sanction: Default::default(),
        hours: (0, 0),
        status: LawStatus::InForce,
        sponsor,
        proposed: now,
        issue: IssueKind::Flooded,
        meets_day: now.day_index(),
        decided: Some(now),
        outcome: Some(Outcome::Passed),
        eligible: 1,
        stances: Vec::new(),
        known: Vec::new(),
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        let_go: Default::default(),
        agreement: None,
        target: None,
    });
    pop.polities[pi].banks.push((id, site));
    id
}

#[test]
fn a_save_whose_bank_was_reserved_a_hair_too_little_ground_loads_set_right() {
    let mut sim = fixture();
    // A polity is founded at the first midnight.
    sim.advance_minutes(1_440).expect("lives");
    let mut left_out = banks_left_out(sim.land().banks[0]);
    let begun = left_out.next().expect("one the old rounding left out");
    let planned = left_out.next().expect("another");
    lay_out(&mut sim, begun, ground_as_it_was(&begun));
    let site = |bank: &BankSegment, work| civ_agents::polity::BankSite {
        reach: 0,
        a: bank.a,
        b: bank.b,
        height_m: bank.height_m,
        crest_width_m: bank.crest_width_m,
        side_run: bank.side_run,
        compacted_per_bank: bank.compacted_per_bank,
        envelope: ground_as_it_was(bank),
        pit: RectCm {
            x: 23_000,
            y: 20_000,
            w: 1_900,
            h: 1_900,
        },
        labour_h: 100.0,
        upkeep_h: 0.0,
        mending: false,
        work,
    };
    let laws = [
        law_for(&mut sim, 0, site(&begun, Some(begun.work))),
        law_for(&mut sim, 0, site(&planned, None)),
    ];
    let problems = sim.problems();
    assert!(
        problems.len() == 1 && problems[0].contains("its foot leaves its earthwork's ground"),
        "{problems:?}"
    );

    let (_dir, path) = saved(&mut sim);
    let mut loaded = persist::load(&path, content()).expect("loads set right");
    assert_eq!(loaded.banks_mended(), 2, "one begun and one yet to be");
    assert_eq!(loaded.land().earthworks[0].rect, begun.envelope());
    for (law, bank) in laws.iter().zip([begun, planned]) {
        let site = loaded.people().polities[0].bank_site_of(*law);
        let ground = site.expect("its site").envelope;
        assert_eq!(ground, bank.envelope());
        assert!(bank.inside_envelope(ground));
    }
    // Nothing else is touched.
    assert_eq!(differing(&sim, &loaded), ["earth", "polity"]);
    assert_eq!(loaded.land().ground, sim.land().ground);
    // It takes earth now, as it never could.
    let map = loaded.map().clone();
    let land = loaded.land_mut_for_tests();
    let dug = banks::place_from_borrow(&begun, &mut land.earthworks, &map, &mut land.ground, 0.11)
        .expect("takes earth");
    assert!(dug > 0.0);
    sound_and_lives_on(loaded);
}

#[test]
fn a_save_whose_pit_fell_short_by_its_visits_roundings_loads_set_right() {
    let mut sim = fixture();
    lay_by_visits_as_it_was(&mut sim);
    let problems = sim.problems();
    assert!(
        problems.len() == 1 && problems[0].contains("its pit gave"),
        "{problems:?}"
    );
    let (_dir, path) = saved(&mut sim);
    let loaded = persist::load(&path, content()).expect("loads set right");
    assert_eq!(loaded.banks_mended(), 1);
    assert_eq!(differing(&sim, &loaded), ["earth"]);
    let (was, is) = (sim.land(), loaded.land());
    assert_eq!((&was.ground, &was.banks), (&is.ground, &is.banks));
    assert_eq!(was.earthworks[0], is.earthworks[0], "the bank's own record");
    let took = f64::from(is.earthworks[0].cut_m3) / is.banks[0].compacted_per_bank;
    assert_eq!(is.earthworks[1].cut_m3, took as f32);
    let short = took - f64::from(was.earthworks[1].cut_m3);
    assert!((1e-3..0.05).contains(&short), "{short} m³");
    sound_and_lives_on(loaded);
}

#[test]
fn a_bank_out_by_more_than_roundings_is_still_refused() {
    let mut like = fixture();
    lay_by_visits_as_it_was(&mut like);
    let whole = like.land().earthworks[0].rect;
    let took =
        f64::from(like.land().earthworks[0].cut_m3) / like.land().banks[0].compacted_per_bank;
    type Spoil = fn(&mut civ_land::Land, RectCm, f64);
    let spoils: [(&str, Spoil); 7] = [
        ("two centimetres short on one side", |land, whole, _| {
            land.earthworks[0].rect.w = whole.w - 2;
        }),
        ("laid two centimetres aside", |land, whole, _| {
            land.earthworks[0].rect.x = whole.x + 2;
        }),
        // No rounding made it wider on one side while it left the foot out on the other.
        ("laid one centimetre aside", |land, whole, _| {
            land.earthworks[0].rect.x = whole.x + 1;
        }),
        // Roundings can add up to 0.1 m³ of this bank's 355.
        ("short by a fifth of a cubic metre", |land, _, took| {
            land.earthworks[1].cut_m3 = (took - 0.2) as f32;
        }),
        ("no earth from its pit", |land, _, _| {
            land.earthworks[1].cut_m3 = 0.0;
        }),
        ("a pit that is a spoil heap", |land, _, _| {
            land.earthworks[1].kind = EarthKind::Spoil;
        }),
        // Roundings, and a true fault beside them.
        ("more washed off than was laid", |land, _, _| {
            land.banks[0].sediment_m3 = 10_000.0;
        }),
    ];
    let (_dir, path) = saved(&mut like);
    for (what, spoil) in spoils {
        let mut sim = persist::load(&path, content()).expect("loads set right");
        spoil(sim.land_mut_for_tests(), whole, took);
        let (_dir, path) = saved(&mut sim);
        match persist::load(&path, content()) {
            Err(persist::LoadError::Invalid(problems)) => {
                assert!(problems[0].contains("invalid geometry, links"), "{what}");
            }
            Err(e) => panic!("{what}: refused for something else: {e}"),
            Ok(_) => panic!("{what}: loaded"),
        }
    }
}

#[test]
fn a_sound_bank_is_not_changed_by_loading() {
    // As the fixture's; and with its pit's record half a litre short, which the check always
    // forgave: it was sound, so it is as it was to the bit.
    for short in [0.0_f32, 5e-4] {
        let mut sim = fixture();
        sim.land_mut_for_tests().earthworks[1].cut_m3 -= short;
        assert_eq!(sim.problems(), Vec::<String>::new());
        let (_dir, path) = saved(&mut sim);
        let loaded = persist::load(&path, content()).expect("loads");
        assert_eq!(loaded.banks_mended(), 0);
        assert!(!loaded.is_dirty());
        assert_eq!(differing(&sim, &loaded), Vec::<String>::new());
    }
}
