//! The river for boats and the dugout as a thing (M8b slice CO, first part; ADR-0029 §2, §5, §7):
//! a dugout goes down the river valley's trunk faster than up it, only where today's stage is
//! above its draft, by the quickest way the oracle also finds; a boat is a record that belongs to
//! a household, stands at a bank, ages by the day, is gone once its life is spent, and saves and
//! goes on alike. A household that is no more passes its boats and carts to the household its
//! people join in the same settlement, and its loads in transit wherever that is (backlog D); and
//! there, too, the works it keeps on the land, finished, and its platforms wherever it goes. An
//! heir in another settlement takes its made boats and carts where they stand, and fetches them
//! home. One nobody is left to take, being made, weathers as a made one does, and a household that
//! would make one of its own takes it up instead, where it stands within its use and is worth it;
//! the chronicle tells it once, as it is taken up.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_land::boating::{Hull, RiverGraph, going, velocity};
use civ_land::boats::Boat;
use civ_sim::{NewWorld, Sim, persist};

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

/// A village of world `seed`, with a fixed identity so it lives the same life every run.
fn village(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Dugouts".to_owned(),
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
        [11; 16],
    )
    .expect("generates")
}

/// The core dugout's catalog index and hull.
fn dugout(sim: &Sim) -> (usize, Hull) {
    let i = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/dugout")
        .expect("the core has a dugout");
    let v = &sim.rules().catalog.vehicles[i];
    (i, v.hull())
}

#[test]
fn the_core_dugout_is_a_boat_made_with_an_axe_by_wood_shaping() {
    let sim = village(1);
    let (i, hull) = dugout(&sim);
    let catalog = &sim.rules().catalog;
    let v = &catalog.vehicles[i];
    assert_eq!(v.mode, civ_agents::params::VehicleMode::Boat);
    assert_eq!(v.payload_kg, 400.0);
    assert_eq!(hull.draft_m, 0.3);
    assert_eq!(
        v.technique.map(|t| catalog.techniques[t].id.as_str()),
        Some("core:technique/wood_shaping")
    );
    assert_eq!(
        v.tool.map(|g| catalog.goods[g].id.as_str()),
        Some("core:good/axe")
    );
    assert!((v.life_days() - 12.0 * 365.25).abs() < 1e-9);
}

#[test]
fn a_dugout_goes_down_the_trunk_faster_than_up_it_and_only_where_it_is_deep_enough() {
    let sim = village(1);
    let (_, hull) = dugout(&sim);
    let map = sim.map();
    let land = sim.land();
    let graph = RiverGraph::new(map);
    assert!(!graph.is_empty(), "the river valley has a river");
    let hyd = &land.floodplain.reaches;
    let q = &land.reach_discharges;
    // The trunk: the reach with the most water today.
    let trunk = (0..hyd.len())
        .max_by(|&a, &b| q[a].total_cmp(&q[b]))
        .expect("a reach");
    let cells: Vec<u32> = map.reaches[trunk]
        .cells
        .iter()
        .copied()
        .filter(|&c| graph.is_river(c))
        .collect();
    assert!(
        cells.len() > 10,
        "the trunk is long enough: {}",
        cells.len()
    );
    let g = going(&hyd[trunk], f64::from(q[trunk]), hull);
    assert!(
        g.stage_m > hull.draft_m,
        "the trunk floats a dugout today: stage {} m",
        g.stage_m
    );
    let v = velocity(&hyd[trunk], f64::from(q[trunk]));
    assert!(v > 0.0 && (g.down_m_s.expect("downstream") - (hull.paddle_m_s + v)).abs() < 1e-12);
    let (top, bottom) = (cells[0], *cells.last().expect("cells"));
    let down = graph
        .route(hyd, q, hull, &[top], &[bottom])
        .expect("down the trunk");
    assert_eq!(down.cells.first(), Some(&top));
    assert_eq!(down.cells.last(), Some(&bottom));
    let oracle = |from: u32, to: u32| graph.oracle_seconds(hyd, q, hull, &[from], &[to]);
    assert!((down.seconds - oracle(top, bottom).expect("oracle")).abs() < 1e-6);
    match graph.route(hyd, q, hull, &[bottom], &[top]) {
        Some(up) => {
            assert!(
                up.seconds > down.seconds,
                "against the current is slower: {} s up, {} s down",
                up.seconds,
                down.seconds
            );
            assert!((up.seconds - oracle(bottom, top).expect("oracle")).abs() < 1e-6);
            assert!((up.metres - down.metres).abs() < 1e-6);
        }
        None => assert!(g.up_m_s.is_none(), "upstream closed only by the current"),
    }
    // The quickest way between any two cells of reaches deep enough today is the oracle's.
    let all: Vec<u32> = map
        .reaches
        .iter()
        .filter(|r| {
            let i = r.id as usize;
            going(&hyd[i], f64::from(q[i]), hull).down_m_s.is_some()
        })
        .flat_map(|r| r.cells.iter().copied())
        .filter(|&c| graph.is_river(c))
        .collect();
    assert!(
        all.len() > cells.len(),
        "more than the trunk floats a dugout"
    );
    let mut checked = 0;
    for k in 0..40 {
        let (a, b) = (
            all[(k * 7919) % all.len()],
            all[(k * 104_729 + 13) % all.len()],
        );
        let route = graph.route(hyd, q, hull, &[a], &[b]).map(|r| r.seconds);
        let truth = oracle(a, b);
        match (route, truth) {
            (Some(r), Some(t)) => {
                assert!((r - t).abs() < 1e-6, "{a} to {b}: {r} s against {t} s");
                checked += 1;
            }
            (None, None) => {}
            other => panic!("{a} to {b}: route and oracle disagree: {other:?}"),
        }
    }
    assert!(checked >= 5, "enough pairs joined: {checked}");
    // Low water closes the river; a hull that needs more water than any reach has goes nowhere.
    let low: Vec<f32> = q.iter().map(|x| x * 1e-4).collect();
    assert!(graph.route(hyd, &low, hull, &[top], &[bottom]).is_none());
    let deep = Hull {
        draft_m: 50.0,
        ..hull
    };
    assert!(graph.route(hyd, q, deep, &[top], &[bottom]).is_none());
}

/// Saves `sim`, loads it, and checks every section is the same and that the two go on alike for
/// `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "boats").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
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
fn a_boat_belongs_to_a_household_stands_at_a_bank_ages_and_is_gone_when_spent() {
    let mut sim = village(1);
    let (vehicle, _) = dugout(&sim);
    let graph = RiverGraph::new(sim.map());
    // The bank nearest the first household's home.
    let (owner, home) = sim
        .people()
        .households
        .iter()
        .next()
        .map(|(_, h)| (h.id, h.home))
        .expect("a household");
    let map = sim.map();
    let w = map.width as usize;
    let cell_m = map.cell_size_m;
    let d = |c: u32| {
        let x = ((c as usize % w) as f32 + 0.5) * cell_m;
        let y = ((c as usize / w) as f32 + 0.5) * cell_m;
        (x - home.0).hypot(y - home.1)
    };
    let bank = (0..(map.width * map.height))
        .filter(|&c| !graph.boarding(map, c).is_empty())
        .min_by(|&a, &b| d(a).total_cmp(&d(b)).then(a.cmp(&b)))
        .expect("a bank");
    let id = sim.allocate_id_for_tests();
    let made = sim.now().day_index();
    let land = sim.land_mut_for_tests();
    land.boats.list.push(Boat {
        id,
        vehicle: vehicle as u16,
        owner,
        at: bank,
        made,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    land.boats.changed();
    assert_eq!(sim.land().boats.of(owner).count(), 1);
    // A day spends a day of its twelve years.
    sim.advance_minutes(DAY).expect("lives");
    let wear = sim.land().boats.list[0].wear;
    let day = 1.0 / (12.0 * 365.25);
    assert!((f64::from(wear) - day).abs() < 1e-6, "worn {wear}");
    assert!(sim.land().boats.problems().is_empty());
    saves_and_goes_on_alike(&mut sim, DAY);
    // Near the end of its life, it is gone within two days.
    sim.land_mut_for_tests().boats.list[0].wear = 1.0 - day as f32;
    let revision = sim.land().boats.revision();
    sim.advance_minutes(2 * DAY).expect("lives");
    assert!(sim.land().boats.list.is_empty(), "past use, it is gone");
    assert_ne!(sim.land().boats.revision(), revision);
}

/// A made vehicle of catalog index `vehicle`, belonging to `owner` and standing at `at`.
fn vehicle(
    id: civ_core::PermanentId,
    vehicle: usize,
    owner: civ_core::PermanentId,
    at: u32,
) -> Boat {
    Boat {
        id,
        vehicle: vehicle as u16,
        owner,
        at,
        made: 0,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    }
}

#[test]
fn a_household_no_more_passes_its_boats_carts_and_loads_to_the_household_its_people_join() {
    // Two settlements, so that a household can join one in the other.
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Heirs".to_owned(),
            seed: 1,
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
        [11; 16],
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    let (boat_v, _) = dugout(&sim);
    let cart_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let map = sim.map().clone();
    let door = |home: (f32, f32)| civ_agents::population::cell_of(&map, home) as u32;
    // Three households: two of one settlement and one of the other.
    let households: Vec<(
        civ_core::PermanentId,
        Option<civ_core::PermanentId>,
        (f32, f32),
    )> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.settlement, x.home))
        .collect();
    let (a, settlement, a_home) = households[0];
    let (b, _, b_home) = *households
        .iter()
        .find(|h| h.0 != a && h.1 == settlement)
        .expect("a second household of the settlement");
    let (c, _, _) = *households
        .iter()
        .find(|h| h.1.is_some() && h.1 != settlement)
        .expect("a household of the other settlement");
    let graph = RiverGraph::new(&map);
    let bank = (0..(map.width * map.height))
        .find(|&c| !graph.boarding(&map, c).is_empty())
        .expect("a bank");
    let elsewhere = (door(a_home) + 1) % (map.width * map.height);
    let ids: Vec<civ_core::PermanentId> = (0..5).map(|_| sim.allocate_id_for_tests()).collect();
    let land = sim.land_mut_for_tests();
    // `a` has a made boat at a bank and one being made, a cart at its door and one out on the
    // ways; `b` has a cart of its own at its door.
    land.boats.list.push(vehicle(ids[0], boat_v, a, bank));
    land.boats.list.push(Boat {
        labour_h: 100.0,
        work_h: 40.0,
        ..vehicle(ids[1], boat_v, a, bank)
    });
    land.boats.changed();
    land.carts
        .list
        .push(vehicle(ids[2], cart_v, a, door(a_home)));
    land.carts.list.push(vehicle(ids[3], cart_v, a, elsewhere));
    land.carts
        .list
        .push(vehicle(ids[4], cart_v, b, door(b_home)));
    land.carts.changed();
    // A load `a` bought, in transit in its boat.
    let load = sim.allocate_id_for_tests();
    let goods = sim.rules().catalog.goods.len();
    let now = sim.now();
    let carrier = sim.people().household(a).expect("a").members[0];
    let other = sim.land().settlements[1].id;
    sim.people_mut_for_tests()
        .consignments
        .push(civ_agents::consignments::Consignment::new(
            load,
            (a, carrier, ids[0]),
            (other, settlement.expect("a settlement")),
            now,
            goods,
        ));
    let (boats_rev, carts_rev) = (sim.land().boats.revision(), sim.land().carts.revision());
    // `a`'s people join `b`, of the same settlement: everything passes to `b`.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, a, b));
    assert!(sim.people().household(a).is_none(), "`a` is no more");
    let land = sim.land();
    assert!(land.boats.list.iter().all(|x| x.owner == b));
    assert_eq!(land.boats.made_of(b).count(), 1);
    assert_eq!(land.boats.of(b).count(), 2, "and the one being made");
    let unmade = &land.boats.list[1];
    assert_eq!(
        (unmade.at, unmade.work_h, unmade.labour_h),
        (bank, 40.0, 100.0)
    );
    assert_eq!(
        land.boats.list[0].at, bank,
        "a boat stays drawn up where it is"
    );
    assert!(land.carts.list.iter().all(|x| x.owner == b));
    let at: Vec<u32> = land.carts.list.iter().map(|x| x.at).collect();
    assert_eq!(
        at,
        vec![door(b_home), elsewhere, door(b_home)],
        "the cart at `a`'s door is wheeled to `b`'s; the one out stays out"
    );
    assert_ne!(land.boats.revision(), boats_rev);
    assert_ne!(land.carts.revision(), carts_rev);
    assert!(land.boats.problems().is_empty() && land.carts.problems().is_empty());
    assert_eq!(
        sim.people().consignments[0].owner,
        b,
        "the load is `b`'s now"
    );
    // `b`'s people join `c`, of the other settlement: the load passes, as `b`'s store does, but
    // the boats and carts stand where they are, `b`'s still, which nobody now reaches.
    let (boats_rev, carts_rev) = (sim.land().boats.revision(), sim.land().carts.revision());
    let left: Vec<(civ_core::PermanentId, u32)> = sim
        .land()
        .boats
        .list
        .iter()
        .chain(&sim.land().carts.list)
        .map(|x| (x.owner, x.at))
        .collect();
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, b, c));
    let now_left: Vec<(civ_core::PermanentId, u32)> = sim
        .land()
        .boats
        .list
        .iter()
        .chain(&sim.land().carts.list)
        .map(|x| (x.owner, x.at))
        .collect();
    assert_eq!(now_left, left);
    assert!(now_left.iter().all(|&(o, _)| o == b));
    assert_eq!(
        sim.land().boats.of(c).count() + sim.land().carts.of(c).count(),
        0
    );
    assert_eq!(
        (sim.land().boats.revision(), sim.land().carts.revision()),
        (boats_rev, carts_rev)
    );
    assert_eq!(
        sim.people().consignments[0].owner,
        c,
        "the load is `c`'s now"
    );
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// An earthwork of `household` of kind `kind`, `done` of the way, its id `id`.
fn earthwork(
    id: civ_core::PermanentId,
    kind: civ_land::earth::EarthKind,
    household: civ_core::PermanentId,
    done: f32,
) -> civ_land::earth::Earthwork {
    civ_land::earth::Earthwork {
        id,
        kind,
        rect: civ_land::RectCm {
            x: 1_000,
            y: 1_000,
            w: 400,
            h: 400,
        },
        level_cm: 0,
        side_run_cm: 150,
        plot: None,
        deposit: None,
        heap: None,
        household,
        cut_m3: 1.0,
        done,
        version: 0,
        begun: civ_core::SimTime::from_minutes(0),
    }
}

/// A one-segment way along `cells` serving `modes`, kept by `keeper`, built `built_m` of a
/// 2 m corridor.
fn kept_way(
    id: civ_core::PermanentId,
    cells: Vec<u32>,
    modes: u8,
    keeper: civ_land::ways::Keeper,
    built_m: f32,
) -> civ_land::ways::Way {
    use civ_land::ways::{Rank, Segment, Surface, Way};
    Way {
        id,
        begun: 0,
        segments: vec![Segment {
            cells,
            corridor_m: 2.0,
            built_m,
            usable_m: built_m,
            surface: Surface::Cleared,
            keeper,
            kept: 0,
        }],
        modes,
        trips: 0.0,
        trips_day: 0,
        rank: Rank::Lane,
        track: None,
    }
}

#[test]
fn a_household_no_more_passes_the_works_it_keeps_to_the_household_its_people_join_nearby() {
    use civ_land::crossings::{Crossing, CrossingOwner, CrossingState};
    use civ_land::earth::EarthKind;
    use civ_land::ways::{CART, Keeper, RAIL, WALK};
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Heirs".to_owned(),
            seed: 1,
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
        [11; 16],
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    let households: Vec<(civ_core::PermanentId, Option<civ_core::PermanentId>)> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.settlement))
        .collect();
    let (a, settlement) = households[0];
    let (b, _) = *households
        .iter()
        .find(|h| h.0 != a && h.1 == settlement)
        .expect("a second household of the settlement");
    let (c, _) = *households
        .iter()
        .find(|h| h.1.is_some() && h.1 != settlement)
        .expect("a household of the other settlement");
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("a log footbridge") as u16;
    let ids: Vec<civ_core::PermanentId> = (0..16).map(|_| sim.allocate_id_for_tests()).collect();
    let now = sim.now();
    let crossing = |id, state| Crossing {
        id,
        system,
        banks: [10, 12],
        cells: vec![11],
        span_m: 4.0,
        members: 2,
        diameter_cm: 30.0,
        quality: 1.0,
        loss: 0.0,
        owner: CrossingOwner::Household(a),
        labour_h: 80.0,
        skill_h: 0.0,
        begun: now,
        state,
        shares: Vec::new(),
        crew: (0, 0),
    };
    let wheel = |id| civ_land::power::Installation {
        id,
        reach: 0,
        at: [10.0, 10.0],
        head_m: 2.0,
        race_m3s: 0.5,
        efficiency: 0.3,
        rated_kw: 3.0,
        owner: a,
        building: None,
    };
    let land = sim.land_mut_for_tests();
    // `a` keeps a footbridge that stands, one fallen and one being built (20 of 80 hours).
    land.crossings
        .list
        .push(crossing(ids[0], CrossingState::Open { since: 0 }));
    land.crossings.list.push(crossing(
        ids[1],
        CrossingState::Failed {
            day: 0,
            why: civ_land::crossings::Collapse::OwnWeight,
        },
    ));
    land.crossings
        .list
        .push(crossing(ids[2], CrossingState::Building { work_h: 20.0 }));
    // A way it laid as wide as it is to be, a passing place it is still widening, its line of
    // track, and a way `b` keeps.
    land.ways.add(kept_way(
        ids[3],
        vec![100, 101, 102],
        WALK | CART,
        Keeper::Household(a),
        2.0,
    ));
    land.ways.add(kept_way(
        ids[4],
        vec![200],
        WALK | CART,
        Keeper::Household(a),
        1.0,
    ));
    land.ways.add(kept_way(
        ids[5],
        vec![300, 301],
        RAIL,
        Keeper::Household(a),
        2.0,
    ));
    land.ways.add(kept_way(
        ids[6],
        vec![400],
        WALK | CART,
        Keeper::Household(b),
        2.0,
    ));
    // Its earthworks: a platform being levelled, a pit and its heap, a bank dug and one half
    // dug; an engine at the pit; a wheel without a headrace and one whose race is half dug.
    land.earthworks
        .push(earthwork(ids[7], EarthKind::Platform, a, 0.5));
    land.earthworks
        .push(earthwork(ids[8], EarthKind::Pit, a, 0.2));
    land.earthworks
        .push(earthwork(ids[9], EarthKind::Spoil, a, 0.2));
    land.earthworks
        .push(earthwork(ids[10], EarthKind::Bank, a, 1.0));
    land.earthworks
        .push(earthwork(ids[11], EarthKind::Bank, a, 0.4));
    land.engines.push(civ_land::power::Engine {
        id: ids[12],
        pit: ids[8],
        owner: a,
        rated_kw: 5.0,
        efficiency: 0.01,
    });
    land.installations.push(wheel(ids[13]));
    land.installations.push(wheel(ids[14]));
    land.earthworks
        .push(earthwork(ids[14], EarthKind::Ditch, a, 0.5));
    let ways_rev = sim.land().ways.revision();
    let crossings_rev = sim.land().crossings.revision();
    // `a`'s people join `b`, of the same settlement: what `a` finished passes to `b`.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, a, b));
    assert!(sim.people().household(a).is_none(), "`a` is no more");
    let land = sim.land();
    let owners: Vec<CrossingOwner> = land.crossings.list.iter().map(|x| x.owner).collect();
    assert_eq!(
        owners,
        vec![
            CrossingOwner::Household(b),
            CrossingOwner::Household(b),
            CrossingOwner::Household(a),
        ],
        "the footbridge being built is left for whoever takes it over"
    );
    assert_eq!(
        land.crossings.revision(),
        crossings_rev,
        "routes are not changed by whose a footbridge is"
    );
    let keepers: Vec<Keeper> = land
        .ways
        .list
        .iter()
        .map(|w| w.segments[0].keeper)
        .collect();
    assert_eq!(
        keepers,
        vec![
            Keeper::Household(b),
            Keeper::Household(a),
            Keeper::Household(a),
            Keeper::Household(b),
        ],
        "the way laid passes; the passing place being widened and the line do not"
    );
    assert_ne!(land.ways.revision(), ways_rev);
    let held: Vec<civ_core::PermanentId> = land.earthworks.iter().map(|e| e.household).collect();
    assert_eq!(
        held,
        vec![b, b, b, b, a, a],
        "all but what is still being dug"
    );
    assert_eq!(land.engines[0].owner, b);
    let wheels: Vec<civ_core::PermanentId> = land.installations.iter().map(|x| x.owner).collect();
    assert_eq!(wheels, vec![b, a], "the wheel whose race is half dug stays");
    // `b`'s people join `c`, of the other settlement: only the platform passes, with the plots
    // it levels; the rest stands as it was, `b`'s still, which nobody now reaches.
    let ways_rev = sim.land().ways.revision();
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, b, c));
    let land = sim.land();
    assert_eq!(land.crossings.list[0].owner, CrossingOwner::Household(b));
    assert_eq!(land.ways.list[0].segments[0].keeper, Keeper::Household(b));
    assert_eq!(land.ways.list[3].segments[0].keeper, Keeper::Household(b));
    assert_eq!(land.ways.revision(), ways_rev);
    let held: Vec<civ_core::PermanentId> = land.earthworks.iter().map(|e| e.household).collect();
    assert_eq!(held, vec![c, b, b, b, a, a]);
    assert_eq!(land.engines[0].owner, b);
    assert_eq!(land.installations[0].owner, b);
}

#[test]
fn an_heir_in_another_settlement_fetches_the_boat_and_cart_it_took_by_paddling_and_pulling_them_home()
 {
    // Two settlements on the water, so that a household can join one in the other.
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Heirs".to_owned(),
            seed: 34,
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
        [11; 16],
    )
    .expect("generates");
    let (boat_v, hull) = dugout(&sim);
    let cart_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let map = sim.map().clone();
    let door = |home: (f32, f32)| civ_agents::population::cell_of(&map, home) as u32;
    let households: Vec<(
        civ_core::PermanentId,
        Option<civ_core::PermanentId>,
        (f32, f32),
    )> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.settlement, x.home))
        .collect();
    // Two homes, one of each settlement, each near water that carries a dugout, and a way a
    // cart could take between them over dry land.
    let wheels = sim.rules().catalog.vehicles[cart_v].wheels(0.0, 1.4);
    let cell = |at: (f32, f32)| civ_agents::population::cell_of(&map, at) as u32;
    let lane = |x: (f32, f32), y: (f32, f32)| {
        let land = sim.land();
        let decks = land.cart_decks(&map);
        let dry =
            |c: u32| (map.water[c as usize] == civ_world::WATER_LAND).then_some(wheels.trail_c);
        land.cart_terrain(&map, &decks)
            .route(&wheels, &dry, &[cell(x)], &[cell(y)])
            .map(|r| r.cells)
    };
    let on_water = |at: (f32, f32)| {
        let land = sim.land();
        let (rivers, hyd, q) = (
            &land.rivers,
            &land.floodplain.reaches,
            &land.reach_discharges,
        );
        rivers
            .nearest_bank(at, 1_500.0, |c| rivers.floats(&map, c, hyd, q, hull))
            .is_some()
    };
    let settlement = households[0].1;
    let (a, a_home, c, c_home, lane) = households
        .iter()
        .filter(|h| h.1 == settlement && on_water(h.2))
        .flat_map(|x| {
            households
                .iter()
                .filter(|h| h.1.is_some() && h.1 != settlement && on_water(h.2))
                .map(move |y| (x.0, x.2, y.0, y.2))
        })
        .find_map(|(a, x, c, y)| lane(x, y).map(|l| (a, x, c, y, l)))
        .expect("two homes on the water that a cart could go between");
    // `a`'s boat is drawn up at the bank nearest its home where the water carries a dugout today;
    // one more is being made there; its cart stands at its door.
    let land = sim.land();
    let (rivers, hyd, q) = (
        &land.rivers,
        &land.floodplain.reaches,
        &land.reach_discharges,
    );
    let floats = |c: u32| rivers.floats(&map, c, hyd, q, hull);
    let bank = rivers
        .nearest_bank(a_home, 1_500.0, floats)
        .expect("a bank near `a`'s home");
    let near_c = rivers
        .nearest_bank(c_home, 1_500.0, floats)
        .expect("a bank near `c`'s home");
    let apart = |x: (f32, f32), y: (f32, f32)| (x.0 - y.0).hypot(x.1 - y.1);
    assert!(
        rivers
            .route(
                hyd,
                q,
                hull,
                &rivers.boarding(&map, bank),
                &rivers.boarding(&map, near_c)
            )
            .is_some(),
        "the water links them today"
    );
    let ids: Vec<civ_core::PermanentId> = (0..4).map(|_| sim.allocate_id_for_tests()).collect();
    let (boat, unmade, cart) = (ids[0], ids[1], ids[2]);
    let land = sim.land_mut_for_tests();
    // A lane laid there that nobody keeps, as wide as a cart needs.
    land.ways.add(kept_way(
        ids[3],
        lane,
        civ_land::ways::WALK | civ_land::ways::CART,
        civ_land::ways::Keeper::Nobody,
        2.0,
    ));
    land.boats.list.push(Boat {
        saves_h_year: 30.0,
        ..vehicle(boat, boat_v, a, bank)
    });
    land.boats.list.push(Boat {
        labour_h: 100.0,
        work_h: 40.0,
        ..vehicle(unmade, boat_v, a, bank)
    });
    land.boats.changed();
    land.carts.list.push(vehicle(cart, cart_v, a, door(a_home)));
    land.carts.changed();
    let (boats_rev, carts_rev) = (sim.land().boats.revision(), sim.land().carts.revision());
    // `a`'s people join `c`, of the other settlement: its made boat and cart are `c`'s now,
    // standing where they were; the one being made stays `a`'s, where it is.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, a, c));
    let land = sim.land();
    let find = |list: &[Boat], id| list.iter().find(|x| x.id == id).cloned().expect("there");
    let (b, u, k) = (
        find(&land.boats.list, boat),
        find(&land.boats.list, unmade),
        find(&land.carts.list, cart),
    );
    assert_eq!(
        (b.owner, b.at),
        (c, bank),
        "the boat is `c`'s, where it was"
    );
    assert_eq!(
        (k.owner, k.at),
        (c, door(a_home)),
        "the cart is `c`'s, at the old door"
    );
    assert_eq!(
        (u.owner, u.at, u.work_h),
        (a, bank, 40.0),
        "the one being made stays"
    );
    assert_ne!(land.boats.revision(), boats_rev);
    assert_ne!(land.carts.revision(), carts_rev);
    assert!(land.boats.problems().is_empty() && land.carts.problems().is_empty());
    // The A6 counter (report only): two passed whole to the heir far off, one was left being
    // made, and the revised rule would owe it to `c`.
    let left = &sim.people().vehicles_left;
    assert_eq!(left.passed_far, 2);
    assert_eq!(left.at_passing, [1, 0, 0, 0, 0]);
    assert_eq!(left.owed.get(&unmade), Some(&c));
    // Someone of `c` walks to each and brings it home: the boat paddled to a bank near home, the
    // cart pulled to the door, each a trip of its own.
    let fetch = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|x| x.behavior == civ_agents::params::Behavior::Fetch)
        .expect("fetching") as u16;
    let (mut paddled, mut pulled, mut saved) = (false, false, false);
    for _ in 0..4 * 24 * 6 {
        sim.advance_minutes(10).expect("advances");
        for (_, p) in sim.people().people.iter() {
            if p.household != c || p.act.def != fetch {
                continue;
            }
            let step = p.act.steps.get(usize::from(p.act.step));
            match (p.act.target, step) {
                (
                    civ_agents::person::Target::Boat(x),
                    Some(civ_agents::person::Step::Paddle { .. }),
                ) if x == boat => {
                    paddled |= p.trip.as_ref().is_some_and(|t| t.afloat);
                }
                (
                    civ_agents::person::Target::Boat(x),
                    Some(civ_agents::person::Step::Haul { .. }),
                ) if x == cart => {
                    pulled |= p.trip.as_ref().is_some_and(|t| !t.afloat);
                }
                _ => {}
            }
        }
        // Saved and loaded with someone on the way, the world goes on alike.
        if !saved && (paddled || pulled) {
            saves_and_goes_on_alike(&mut sim, 60);
            saved = true;
        }
        let land = sim.land();
        let (b, k) = (find(&land.boats.list, boat), find(&land.carts.list, cart));
        if b.at != bank && k.at != door(a_home) {
            break;
        }
    }
    let land = sim.land();
    let (b, k) = (find(&land.boats.list, boat), find(&land.carts.list, cart));
    assert!(paddled, "someone of `c` paddled the boat");
    assert!(pulled, "someone of `c` pulled the cart");
    assert_eq!(b.owner, c);
    assert!(
        apart(rivers_centre(&sim, b.at), c_home) <= 1_500.0,
        "the boat is drawn up near `c`'s home"
    );
    assert_eq!(
        (k.owner, k.at),
        (c, door(c_home)),
        "the cart stands at `c`'s door"
    );
    assert!(sim.land().boats.problems().is_empty() && sim.land().carts.problems().is_empty());
    // The one being made stands where it was, `a`'s still.
    let u = find(&sim.land().boats.list, unmade);
    assert_eq!((u.owner, u.at), (a, bank));
    saves_and_goes_on_alike(&mut sim, DAY);
}

#[test]
fn a_boat_or_cart_nobody_is_left_to_take_weathers_and_is_taken_up_by_a_household_that_would_make_one()
 {
    let mut sim = village(1);
    let (boat_v, hull) = dugout(&sim);
    let cart_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let timber = sim.rules().catalog.vehicles[cart_v].good;
    let map = sim.map().clone();
    let door = |home: (f32, f32)| civ_agents::population::cell_of(&map, home) as u32;
    let apart = |x: (f32, f32), y: (f32, f32)| (x.0 - y.0).hypot(x.1 - y.1);
    let households: Vec<(civ_core::PermanentId, (f32, f32))> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.home))
        .collect();
    assert!(households.len() >= 4, "four households");
    // `a`, the household nearest water that carries a dugout today, and the bank nearest its home
    // where it does; and the bank farthest from it.
    let land = sim.land();
    let (rivers, hyd, q) = (
        &land.rivers,
        &land.floodplain.reaches,
        &land.reach_discharges,
    );
    let floats = |c: u32| rivers.floats(&map, c, hyd, q, hull);
    let (a, a_home, bank) = households
        .iter()
        .filter_map(|&(id, home)| {
            let bank = rivers.nearest_bank(home, 1_500.0, floats)?;
            Some((id, home, bank, apart(home, rivers.centre(bank))))
        })
        .min_by(|x, y| x.3.total_cmp(&y.3))
        .map(|(id, home, bank, _)| (id, home, bank))
        .expect("a household near the water");
    assert!(apart(a_home, rivers.centre(bank)) < 1_000.0);
    let far = (0..map.width * map.height)
        .filter(|&c| !rivers.boarding(&map, c).is_empty() && floats(c))
        .max_by(|&x, &y| {
            apart(a_home, rivers.centre(x)).total_cmp(&apart(a_home, rivers.centre(y)))
        })
        .expect("another bank");
    assert!(
        apart(a_home, rivers.centre(far)) > 3_000.0,
        "a bank beyond where `a` would draw a boat up"
    );
    let others: Vec<(civ_core::PermanentId, (f32, f32))> =
        households.iter().copied().filter(|h| h.0 != a).collect();
    let (b, (d, d_home), (e, e_home)) = (others[0].0, others[1], others[2]);
    // A household that is no more, nobody left to take what it had: its dugout being made at the
    // bank near `a`'s home (40 of 100 hours) and another far off (90 of 100); a handcart worn
    // nearly through standing at `d`'s door, and a sound one at `e`'s. `b` is making a dugout of
    // its own at the same bank.
    let gone = sim.allocate_id_for_tests();
    let ids: Vec<civ_core::PermanentId> = (0..5).map(|_| sim.allocate_id_for_tests()).collect();
    let (near, distant, worn, sound, b_own) = (ids[0], ids[1], ids[2], ids[3], ids[4]);
    let land = sim.land_mut_for_tests();
    let unmade = |id, owner, at, work_h| Boat {
        labour_h: 100.0,
        work_h,
        ..vehicle(id, boat_v, owner, at)
    };
    land.boats.list.push(unmade(near, gone, bank, 40.0));
    land.boats.list.push(unmade(distant, gone, far, 90.0));
    land.boats.list.push(unmade(b_own, b, bank, 40.0));
    land.boats.changed();
    land.carts.list.push(Boat {
        wear: 0.9,
        ..vehicle(worn, cart_v, gone, door(d_home))
    });
    land.carts
        .list
        .push(vehicle(sound, cart_v, gone, door(e_home)));
    land.carts.changed();
    // For the A6 counter (report only): the revised rule would owe the hull near `a`'s home to
    // `b`, and the sound cart to `e`, as if each were left at a passing far off.
    let left = &mut sim.people_mut_for_tests().vehicles_left;
    left.owed.insert(near, b);
    left.owed.insert(sound, e);
    let find = |sim: &Sim, id| {
        sim.land()
            .boats
            .list
            .iter()
            .chain(&sim.land().carts.list)
            .find(|x| x.id == id)
            .cloned()
            .expect("there")
    };
    // A day on, the hulls nobody is left to finish have weathered a day of a dugout's twelve
    // years, as a made one does; `b`'s, still being made, has not.
    sim.advance_minutes(DAY).expect("lives");
    let day = 1.0 / (12.0 * 365.25);
    for id in [near, distant] {
        let x = find(&sim, id);
        assert_eq!(x.owner, gone, "nobody took it in a day");
        assert!(
            (f64::from(x.wear) - day).abs() < 1e-6,
            "worn {} a day",
            x.wear
        );
    }
    assert_eq!(
        find(&sim, b_own).wear,
        0.0,
        "a hull being made by its own people keeps"
    );
    assert!(sim.land().boats.problems().is_empty());
    // `a` finds a dugout would save it 30 hours of walking a year, more than one takes to make
    // over its life: it takes up the hull near home with the work done on it, not the one far
    // off, and begins none of its own.
    let (boats_rev, carts_rev) = (sim.land().boats.revision(), sim.land().carts.revision());
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_vehicle_for_tests(ctx, a, boat_v, bank, 30.0));
    let taken = find(&sim, near);
    assert_eq!(
        (taken.owner, taken.at, taken.work_h, taken.saves_h_year),
        (a, bank, 40.0, 30.0),
        "`a` took up the hull near home, its work kept"
    );
    assert_eq!(find(&sim, distant).owner, gone, "the one far off stays");
    assert_eq!(
        sim.land().boats.of(a).count(),
        1,
        "and began none of its own"
    );
    assert_ne!(sim.land().boats.revision(), boats_rev);
    // Its people finish it: 60 hours more make it.
    sim.with_ctx_for_tests(|pop, ctx| pop.vehicle_work_for_tests(ctx, a, near, 60.0));
    assert!(find(&sim, near).made(), "finished by `a`");
    // `d` and `e`, each with timber enough for a handcart, find one would save them 30 hours a
    // year: `e` takes up the sound one at its door, and keeps its timber; then `d` begins its
    // own, the cart at its door nearly worn through being worth less than a new one.
    let enough = sim.rules().catalog.vehicles[cart_v].material_kg * 2.0;
    for x in [d, e] {
        sim.people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == x)
            .expect("household")
            .stores[timber] = enough;
    }
    let held = |sim: &Sim, x| sim.people().household(x).expect("household").stores[timber];
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.begin_vehicle_for_tests(ctx, e, cart_v, door(e_home), 30.0);
        pop.begin_vehicle_for_tests(ctx, d, cart_v, door(d_home), 30.0);
    });
    assert_eq!(find(&sim, worn).owner, gone, "the worn cart stays");
    let own: Vec<Boat> = sim.land().carts.of(d).cloned().collect();
    assert_eq!(own.len(), 1);
    assert!(!own[0].made() && own[0].id != worn, "`d` began its own");
    assert!(
        (held(&sim, d) - enough / 2.0).abs() < 1e-6,
        "with its timber"
    );
    let taken = find(&sim, sound);
    assert_eq!(
        (taken.owner, taken.at),
        (e, door(e_home)),
        "`e` took up the sound one"
    );
    assert_eq!(sim.land().carts.of(e).count(), 1);
    assert!((held(&sim, e) - enough).abs() < 1e-6, "and kept its timber");
    assert_ne!(sim.land().carts.revision(), carts_rev);
    assert!(sim.land().boats.problems().is_empty() && sim.land().carts.problems().is_empty());
    // The A6 counter: the hull was taken while `b`, whose it would be by right, lived, counted as
    // tied where someone of `a` holds a tie to someone of `b`; the cart by `e` itself.
    let (pop, now) = (sim.people(), sim.now().day_index());
    let tied = pop.household(a).expect("a").members.iter().any(|&m| {
        pop.household(b)
            .expect("b")
            .members
            .iter()
            .any(|&o| pop.ties.of(m).iter().any(|t| t.to == o))
    });
    let left = &pop.vehicles_left;
    assert!(left.taken_up >= 2, "{left:?} on day {now}");
    assert_eq!(
        (
            left.taken_up_left,
            left.against_right,
            left.against_right_tied,
            left.by_right
        ),
        (2, 1, u32::from(tied), 1),
        "{left:?}"
    );
    assert!(left.owed.is_empty(), "both forgotten once taken up");
    // The far hull nobody takes is gone once a dugout's life is spent.
    let i = sim
        .land()
        .boats
        .list
        .iter()
        .position(|x| x.id == distant)
        .expect("there");
    sim.land_mut_for_tests().boats.list[i].wear = 1.0 - day as f32;
    saves_and_goes_on_alike(&mut sim, 2 * DAY);
    assert!(
        sim.land().boats.list.iter().all(|x| x.id != distant),
        "past use, it is gone"
    );
    assert!(sim.land().boats.problems().is_empty() && sim.land().carts.problems().is_empty());
}

fn rivers_centre(sim: &Sim, c: u32) -> (f32, f32) {
    sim.land().rivers.centre(c)
}

/// The chronicle's entries telling a boat or cart taken up, oldest first.
fn taken_up_entries(sim: &Sim) -> Vec<civ_agents::ChronicleEvent> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::VehicleTakenUp)
        .cloned()
        .collect()
}

#[test]
fn a_boat_or_cart_nobody_was_left_to_take_is_told_once_when_a_household_takes_it_up() {
    use civ_agents::TakenUp;
    let mut sim = village(1);
    let (boat_v, hull) = dugout(&sim);
    let cart_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let map = sim.map().clone();
    let door = |home: (f32, f32)| civ_agents::population::cell_of(&map, home) as u32;
    let apart = |x: (f32, f32), y: (f32, f32)| (x.0 - y.0).hypot(x.1 - y.1);
    let households: Vec<(
        civ_core::PermanentId,
        (f32, f32),
        Option<civ_core::PermanentId>,
    )> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.home, x.settlement))
        .collect();
    // `a`, the household nearest water that carries a dugout today, and the bank nearest it.
    let land = sim.land();
    let (rivers, hyd, q) = (
        &land.rivers,
        &land.floodplain.reaches,
        &land.reach_discharges,
    );
    let floats = |c: u32| rivers.floats(&map, c, hyd, q, hull);
    let (a, a_home, a_at, bank) = households
        .iter()
        .filter_map(|&(id, home, at)| {
            let bank = rivers.nearest_bank(home, 1_500.0, floats)?;
            Some((id, home, at, bank, apart(home, rivers.centre(bank))))
        })
        .min_by(|x, y| x.4.total_cmp(&y.4))
        .map(|(id, home, at, bank, _)| (id, home, at, bank))
        .expect("a household near the water");
    let (e, e_home, e_at) = households
        .iter()
        .copied()
        .find(|h| h.0 != a)
        .expect("another household");
    // A household that is no more left a dugout half made at that bank (40 of 100 hours) and a
    // handcart, made, at `e`'s door.
    let gone = sim.allocate_id_for_tests();
    let (hull_id, cart_id) = (sim.allocate_id_for_tests(), sim.allocate_id_for_tests());
    let land = sim.land_mut_for_tests();
    land.boats.list.push(Boat {
        labour_h: 100.0,
        work_h: 40.0,
        ..vehicle(hull_id, boat_v, gone, bank)
    });
    land.boats.changed();
    land.carts
        .list
        .push(vehicle(cart_id, cart_v, gone, door(e_home)));
    land.carts.changed();
    assert!(taken_up_entries(&sim).is_empty());
    // `a` takes up the hull: told once, naming its elder, the dugout half made with the work done
    // on it, and the bank it stands on, metres from home, placed there.
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_vehicle_for_tests(ctx, a, boat_v, bank, 30.0));
    let told = taken_up_entries(&sim);
    assert_eq!(told.len(), 1, "{told:?}");
    let t = &told[0];
    assert_eq!(t.number, f64::from(TakenUp::BoatHalfMade as u8));
    assert_eq!(t.settlement, a_at);
    let at = sim.land().rivers.centre(bank);
    assert_eq!(t.place, Some(at));
    assert_eq!(t.people.len(), 1);
    assert!(
        sim.people()
            .household(a)
            .expect("`a`")
            .members
            .contains(&t.people[0])
    );
    let elder = sim.people().name_of(t.people[0]);
    assert_eq!(
        sim.chronicle_words(t),
        format!(
            "{elder}'s household took up a dugout nobody was left to take, half made on the bank \
             {:.0} m from its home: 40 of its 100 hours' work were done.",
            apart(a_home, at)
        )
    );
    // Asked again, holding it, it takes up nothing more and nothing more is told; finishing it
    // is told as its making, not as another taking up.
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_vehicle_for_tests(ctx, a, boat_v, bank, 30.0));
    sim.with_ctx_for_tests(|pop, ctx| pop.vehicle_work_for_tests(ctx, a, hull_id, 60.0));
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|x| x.kind == civ_agents::ChronicleKind::BoatMade)
    );
    assert_eq!(taken_up_entries(&sim).len(), 1);
    // `e`, with timber enough, takes up the made cart at its door: told so.
    let timber = sim.rules().catalog.vehicles[cart_v].good;
    let enough = sim.rules().catalog.vehicles[cart_v].material_kg * 2.0;
    sim.people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == e)
        .expect("household")
        .stores[timber] = enough;
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.begin_vehicle_for_tests(ctx, e, cart_v, door(e_home), 30.0);
        pop.begin_vehicle_for_tests(ctx, e, cart_v, door(e_home), 30.0);
    });
    let told = taken_up_entries(&sim);
    assert_eq!(told.len(), 2, "{told:?}");
    let c = &told[1];
    assert_eq!(c.number, f64::from(TakenUp::Cart as u8));
    assert_eq!(c.settlement, e_at);
    assert_eq!(
        c.place,
        Some(civ_agents::population::cell_centre(
            &map,
            door(e_home) as usize
        ))
    );
    let elder = sim.people().name_of(c.people[0]);
    assert_eq!(
        sim.chronicle_words(c),
        format!(
            "{elder}'s household took up a handcart nobody was left to take, made and standing at \
             its door."
        )
    );
    // It saves and loads exactly, the entries with it.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "boats").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(taken_up_entries(&loaded), told);
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    assert_eq!(x.len(), y.len());
    for (p, q) in x.iter().zip(&y) {
        assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
    }
}

/// §8 23, seventh (backlog D, eleventh item's "Not yet"): a household that could not make a cart
/// itself, holding no timber for one, weighs its errands by a sound cart nobody is left to take
/// standing at its door, and takes it up; one nobody is left to finish it does not take, since it
/// could not finish it, and it begins none of its own.
#[test]
fn a_household_that_could_not_make_a_cart_takes_up_a_made_one_nobody_holds_but_not_a_half_made_one()
{
    let mut sim = village(1);
    let cart_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let timber = sim.rules().catalog.vehicles[cart_v].good;
    let map = sim.map().clone();
    let door = |home: (f32, f32)| civ_agents::population::cell_of(&map, home) as u32;
    let households: Vec<(civ_core::PermanentId, (f32, f32))> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.home))
        .collect();
    let ((f, f_home), (g, g_home)) = (households[0], households[1]);
    for x in [f, g] {
        sim.people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == x)
            .expect("household")
            .stores[timber] = 0.0;
    }
    // A household that is no more: a sound handcart at `f`'s door, a half-made one at `g`'s.
    let gone = sim.allocate_id_for_tests();
    let (sound, half) = (sim.allocate_id_for_tests(), sim.allocate_id_for_tests());
    {
        let land = sim.land_mut_for_tests();
        land.carts
            .list
            .push(vehicle(sound, cart_v, gone, door(f_home)));
        land.carts.list.push(Boat {
            labour_h: 40.0,
            work_h: 10.0,
            ..vehicle(half, cart_v, gone, door(g_home))
        });
        land.carts.changed();
    }
    let could = |sim: &mut Sim, x| {
        sim.with_ctx_for_tests(|pop, ctx| pop.vehicles_it_could_have_for_tests(ctx, x))
            .0
    };
    // `f`, with no timber to make one, weighs its errands by the cart at its door.
    assert_eq!(
        could(&mut sim, f),
        Some(cart_v),
        "the cart nobody holds at its door"
    );
    // `g` does not: the one at its door is half made, and it could not finish it.
    assert_eq!(
        could(&mut sim, g),
        None,
        "a half-made cart it could not finish"
    );
    // Finding one would save them 30 hours a year: `f` takes up the sound one; `g` takes nothing
    // and begins nothing.
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.begin_vehicle_for_tests(ctx, f, cart_v, door(f_home), 30.0);
        pop.begin_vehicle_for_tests(ctx, g, cart_v, door(g_home), 30.0);
    });
    let owner = |sim: &Sim, id| {
        sim.land()
            .carts
            .list
            .iter()
            .find(|x| x.id == id)
            .map(|x| x.owner)
            .expect("there")
    };
    assert_eq!(owner(&sim, sound), f, "`f` took up the sound cart");
    assert_eq!(owner(&sim, half), gone, "the half-made one stays nobody's");
    assert_eq!(
        sim.land().carts.of(g).count(),
        0,
        "`g` began none of its own"
    );
    assert!(sim.land().carts.problems().is_empty());
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// The fifteenth coverage pass (§8 21; taking up by a household that could not make one,
/// 9254e51): a household that knows the work and holds the timber but no axe cannot make a cart,
/// so it weighs its errands by a sound one nobody holds at its door, takes it up, and keeps its
/// timber; and a motor cart nobody holds is weighed by no household that could not make one, and
/// taken up by none.
#[test]
fn a_household_lacking_only_the_tool_takes_up_a_made_cart_and_none_takes_an_unheld_motor_cart() {
    let mut sim = village(1);
    let cart_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let motor_v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/road_engine")
        .expect("a road engine");
    let catalog = sim.rules().catalog.clone();
    let def = &catalog.vehicles[cart_v];
    let (timber, axe) = (def.good, def.tool.expect("a tool"));
    let map = sim.map().clone();
    let door = |home: (f32, f32)| civ_agents::population::cell_of(&map, home) as u32;
    let households: Vec<(civ_core::PermanentId, (f32, f32))> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.id, x.home))
        .collect();
    let ((f, f_home), (g, g_home)) = (households[0], households[1]);
    // `f` knows the wheel and axle and holds timber enough, but no axe.
    let enough = def.material_kg * 2.0;
    let member = sim.people().household(f).expect("household").members[0];
    // Already known, or told now by the observer's tool.
    let _ = sim.introduce_technique(member, "core:technique/wheel_and_axle", false);
    {
        let pop = sim.people_mut_for_tests();
        let x = pop
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == f)
            .expect("household");
        x.stores[timber] = enough;
        x.stores[axe] = 0.0;
        for (t, d) in catalog.goods.iter().enumerate() {
            if d.tool.as_ref().is_some_and(|x| x.serves == Some(axe)) {
                x.stores[t] = 0.0;
            }
        }
    }
    let gone = sim.allocate_id_for_tests();
    let (sound, motor) = (sim.allocate_id_for_tests(), sim.allocate_id_for_tests());
    {
        let land = sim.land_mut_for_tests();
        land.carts
            .list
            .push(vehicle(sound, cart_v, gone, door(f_home)));
        land.carts
            .list
            .push(vehicle(motor, motor_v, gone, door(g_home)));
        land.carts.changed();
    }
    let could = |sim: &mut Sim, x| {
        sim.with_ctx_for_tests(|pop, ctx| pop.vehicles_it_could_have_for_tests(ctx, x))
            .0
    };
    assert_eq!(
        could(&mut sim, f),
        Some(cart_v),
        "the cart nobody holds, lacking the axe"
    );
    // `g`, at whose door the motor cart stands, weighs by none.
    sim.people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == g)
        .expect("household")
        .stores[timber] = 0.0;
    assert_eq!(could(&mut sim, g), None, "not the motor cart");
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.begin_vehicle_for_tests(ctx, f, cart_v, door(f_home), 30.0);
        // Worth making, so the bar is passed: still not taken.
        pop.begin_vehicle_for_tests(ctx, g, motor_v, door(g_home), 300.0);
    });
    let owner = |sim: &Sim, id| {
        sim.land()
            .carts
            .list
            .iter()
            .find(|x| x.id == id)
            .map(|x| x.owner)
            .expect("there")
    };
    assert_eq!(owner(&sim, sound), f, "`f` took up the sound cart");
    let held = sim.people().household(f).expect("household").stores[timber];
    assert!((held - enough).abs() < 1e-6, "and kept its timber: {held}");
    assert_eq!(owner(&sim, motor), gone, "the motor cart stays nobody's");
    assert!(sim.land().carts.problems().is_empty());
}

/// The ferry brief's scene K3 (§7, found item 1; question 11, its own slice): two members of a
/// household standing at the bank where its one boat is drawn up never paddle it at once. The
/// boat's `at` reads the bank it left until it lands, so before the fix the second pushed off in a
/// boat already on the water. The second may take it once it is drawn up again; a world saved and
/// loaded with the first afloat refuses the second alike.
#[test]
fn two_members_of_a_household_never_paddle_its_one_boat_at_once() {
    let mut sim = village(1);
    let (vehicle_v, hull) = dugout(&sim);
    let map = sim.map().clone();
    let land = sim.land();
    let (rivers, hyd, q) = (
        &land.rivers,
        &land.floodplain.reaches,
        &land.reach_discharges,
    );
    let floats = |c: u32| rivers.floats(&map, c, hyd, q, hull);
    // A household of two or more near water that carries a dugout today, and a bank its boat
    // could be paddled to from there.
    let apart = |x: (f32, f32), y: (f32, f32)| (x.0 - y.0).hypot(x.1 - y.1);
    let (owner, members, bank, to) = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.members.len() >= 2)
        .find_map(|(_, x)| {
            let bank = rivers.nearest_bank(x.home, 1_500.0, floats)?;
            let from = rivers.centre(bank);
            let to = (0..map.width * map.height)
                .filter(|&c| c != bank && floats(c))
                .filter(|&c| (300.0..2_000.0).contains(&apart(rivers.centre(c), from)))
                .take(40)
                .find(|&c| {
                    rivers
                        .route(
                            hyd,
                            q,
                            hull,
                            &rivers.boarding(&map, bank),
                            &rivers.boarding(&map, c),
                        )
                        .is_some()
                })?;
            Some((x.id, x.members.clone(), bank, to))
        })
        .expect("a household of two by water a dugout can be paddled on");
    let (first, second) = (members[0], members[1]);
    let from = rivers.centre(bank);
    let id = sim.allocate_id_for_tests();
    let land = sim.land_mut_for_tests();
    land.boats.list.push(vehicle(id, vehicle_v, owner, bank));
    land.boats.changed();
    // Both stand at the bank.
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == first || p.id == second {
            p.trip = None;
            p.pos = from;
        }
    }
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.paddle_for_tests(ctx, first, to)),
        "the first sets off in the boat"
    );
    let afloat = |sim: &Sim, who| {
        sim.people()
            .person(who)
            .and_then(|p| p.trip.as_ref())
            .is_some_and(|t| t.afloat)
    };
    assert!(afloat(&sim, first));
    assert_eq!(
        sim.land().boats.list[0].at,
        bank,
        "it reads the bank it left"
    );
    // Saved and loaded with the first afloat, the second is refused alike.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "afloat",
    )
    .expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    for s in [&mut sim, &mut loaded] {
        assert!(
            !s.with_ctx_for_tests(|pop, ctx| pop.paddle_for_tests(ctx, second, to)),
            "the second finds no boat drawn up for them while the first is afloat"
        );
        assert!(!afloat(s, second));
    }
    // Once the first has drawn it up across, it stands there, and nobody else paddled it.
    for _ in 0..6 * 24 {
        sim.advance_minutes(10).expect("advances");
        assert!(
            !(afloat(&sim, first) && afloat(&sim, second)),
            "never two in one boat"
        );
        if sim.land().boats.list[0].at == to {
            break;
        }
    }
    assert_eq!(
        sim.land().boats.list[0].at,
        to,
        "drawn up where the first landed"
    );
    assert!(sim.land().boats.problems().is_empty());
}
