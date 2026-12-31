//! Deposits in the ground (ADR-0010 §1-2; M3b slice Q): found by walking near them, laid down by
//! the observer, dug at a pit for clay that is made into pots, quarried for stone once loose stone
//! is gone, and kept across a save.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::build::plot_clear;
use civ_agents::history::ChronicleKind;
use civ_agents::person::{Flow, Step, Target};
use civ_content::ContentRegistry;
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};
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

fn world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Deposits".to_owned(),
            seed,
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
    .expect("generates")
}

/// Chronicle entries of `kind`, as (where, words).
fn entries(sim: &Sim, kind: ChronicleKind) -> Vec<(Option<(f32, f32)>, String)> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == kind)
        .map(|e| (e.place, e.name.clone()))
        .collect()
}

#[test]
fn clay_showing_by_the_hearth_is_found_and_clay_under_the_ground_is_not() {
    let mut sim = world(3);
    let (settlement, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.hearth_m)
    };
    let beside = (hearth.0 + 20.0, hearth.1);
    let below = (hearth.0 - 20.0, hearth.1);
    let shown = sim
        .place_deposit(beside, "core:good/clay", 5.0, true)
        .expect("laid down");
    let buried = sim
        .place_deposit(below, "core:good/clay", 5.0, false)
        .expect("laid down");
    // The observer's acts are in the chronicle.
    let placed = entries(&sim, ChronicleKind::DepositPlaced);
    assert_eq!(
        placed,
        vec![
            (Some(beside), "clay showing at the surface".to_owned()),
            (Some(below), "clay under the ground".to_owned()),
        ]
    );
    // Within a few days someone walking by the hearth sees the clay that shows, once.
    sim.advance_minutes(3 * 24 * 60).expect("advances");
    assert!(sim.people().knows_deposit(settlement, shown));
    assert!(!sim.people().knows_deposit(settlement, buried));
    let found = entries(&sim, ChronicleKind::DepositFound);
    let here: Vec<_> = found.iter().filter(|(at, _)| *at == Some(beside)).collect();
    assert_eq!(here.len(), 1, "{found:?}");
    assert_eq!(here[0].1, "clay showing at the surface");
    let k = sim
        .people()
        .deposits_known
        .iter()
        .find(|k| k.deposit == shown)
        .expect("known");
    let finder_home = sim
        .people()
        .households
        .iter()
        .find(|(_, h)| h.members.contains(&k.finder))
        .and_then(|(_, h)| h.settlement);
    assert_eq!(finder_home, Some(settlement), "a member found it");
    // What it knows and what lies in the ground survive a save and load.
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path().join("saves"), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "deposits").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().deposits_known, sim.people().deposits_known);
    assert_eq!(loaded.land().deposits, sim.land().deposits);
}

#[test]
fn the_observer_lays_down_deposits_only_where_they_can_lie() {
    let mut sim = world(3);
    let hearth = sim.land().settlements[0].hearth_m;
    assert!(
        sim.place_deposit(hearth, "core:good/nothing", 5.0, true)
            .is_err()
    );
    assert!(
        sim.place_deposit(hearth, "core:good/clay", 0.5, true)
            .is_err()
    );
    assert!(
        sim.place_deposit((-10.0, 5.0), "core:good/clay", 5.0, true)
            .is_err()
    );
    let map = sim.map();
    let wet = map
        .water
        .iter()
        .position(|&w| w != civ_world::WATER_LAND)
        .expect("the valley has water");
    let at = (
        ((wet % map.width as usize) as f32 + 0.5) * map.cell_size_m,
        ((wet / map.width as usize) as f32 + 0.5) * map.cell_size_m,
    );
    assert!(sim.place_deposit(at, "core:good/clay", 5.0, true).is_err());
    // A body's inventory is its volume times the density the land profile gives its good.
    let id = sim
        .place_deposit(hearth, "core:good/stone", 10.0, true)
        .expect("laid down");
    let d = sim
        .land()
        .deposits
        .iter()
        .find(|d| d.id == id)
        .expect("there");
    let t = f64::from(d.body.thickness_cm) / 100.0;
    let v = std::f64::consts::PI * 10.0 * 10.0 * t * 2_500.0;
    assert!((d.body.initial_kg - v).abs() < 0.01 * v, "{d:?}");
    assert_eq!(d.left_kg(), d.body.initial_kg);
}

#[test]
fn a_household_short_of_good_room_digs_clay_it_knows_and_makes_pots() {
    let mut sim = world(3);
    let (settlement, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.hearth_m)
    };
    // Clay showing beside the hearth, which the village finds as its people pass.
    let clay = sim
        .place_deposit((hearth.0 + 30.0, hearth.1), "core:good/clay", 8.0, true)
        .expect("laid down");
    let goods = &content().catalog.goods;
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (grain, pot) = (index("core:good/grain"), index("core:good/pot"));
    // A household with more grain than its roofs keep well, which pots would keep.
    let household = sim
        .people()
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .map(|(_, h)| h.id)
        .expect("a household");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[grain] += 2_000.0;
        }
    }
    let pots = |sim: &Sim| {
        sim.people()
            .households
            .iter()
            .map(|(_, h)| h.stores.get(pot).copied().unwrap_or(0.0))
            .sum::<f64>()
    };
    // Hour by hour, until pots are made and someone has been seen at work in the pit.
    let mut digging = None;
    for _ in 0..120 * 24 {
        sim.advance_minutes(60).expect("advances");
        if digging.is_none() {
            digging = sim
                .people()
                .people
                .iter()
                .map(|(_, p)| p)
                .find(|p| {
                    matches!(p.act.target, Target::Deposit(d) if d == clay)
                        && matches!(
                            p.act.steps.get(usize::from(p.act.step)),
                            Some(Step::Work { .. })
                        )
                })
                .map(|p| civ_sim::frames::people::doing(&sim, p));
        }
        if pots(&sim) > 0.0 && digging.is_some() {
            break;
        }
    }
    // The inspector says where they dig: "digging clay at the clay pit east of home".
    let digging = digging.expect("someone was seen digging");
    assert!(
        digging.starts_with("digging clay at the clay pit ") && digging.ends_with(" of home"),
        "{digging}"
    );
    assert!(
        sim.people()
            .deposits_known
            .iter()
            .any(|k| k.settlement == settlement && k.deposit == clay),
        "the clay was found"
    );
    assert!(pots(&sim) > 0.0, "pots were made");
    // The pit on the clay and its heap: what was dug is what was heaped and carried home.
    let deposit = *sim
        .land()
        .deposits
        .iter()
        .find(|d| d.id == clay)
        .expect("the clay");
    assert!(deposit.taken_kg > 0.0);
    let earth = &sim.land().earthworks;
    let pit = earth
        .iter()
        .find(|w| w.kind == civ_land::earth::EarthKind::Pit && w.deposit == Some(clay))
        .expect("a pit on the clay");
    let heap = earth
        .iter()
        .find(|w| Some(w.id) == pit.heap)
        .expect("its heap");
    assert_eq!(heap.kind, civ_land::earth::EarthKind::Spoil);
    // Nobody claims a plot on the pit or its heap, ground that is otherwise clear.
    let mut bare = sim.land().clone();
    bare.earthworks.clear();
    for w in [pit, heap] {
        assert!(plot_clear(&bare, sim.map(), sim.nav(), &w.rect), "{w:?}");
        assert!(
            !plot_clear(sim.land(), sim.map(), sim.nav(), &w.rect),
            "{w:?}"
        );
    }
    let r = f64::from(deposit.body.radius_cm) / 100.0;
    let density = deposit.body.initial_kg
        / (std::f64::consts::PI * r * r * f64::from(deposit.body.thickness_cm) / 100.0);
    let carried_m3 = deposit.taken_kg * f64::from(deposit.body.quality) / density;
    let moved = f64::from(pit.cut_m3) - f64::from(heap.cut_m3);
    assert!(
        (moved - carried_m3).abs() < 1e-3 * (1.0 + carried_m3),
        "{moved} vs {carried_m3}"
    );
    // The records reproduce the ground, and a save keeps them, the ground and what was taken.
    let map = sim.map();
    let mut replayed = civ_land::earth::GroundDelta::new(map.width, map.height, map.cell_size_m);
    for w in &sim.land().earthworks {
        civ_land::earth::replay(w, map, &mut replayed);
    }
    for cell in 0..(map.width * map.height) as usize {
        assert!(
            (replayed.at(cell) - sim.land().ground.at(cell)).abs() < 1e-3,
            "cell {cell}"
        );
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path().join("saves"), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "pits").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.land().earthworks, sim.land().earthworks);
    assert_eq!(loaded.land().ground, sim.land().ground);
    assert_eq!(loaded.land().deposits, sim.land().deposits);
    // The observer hears of a pit deepening: the earthworks' revision changes with its earth.
    let rev = civ_sim::frames::earthworks::earthworks_rev(&sim);
    let at = sim
        .land()
        .earthworks
        .iter()
        .position(|w| w.kind == civ_land::earth::EarthKind::Pit)
        .expect("the pit");
    sim.land_mut_for_tests().earthworks[at].cut_m3 += 0.5;
    assert_ne!(civ_sim::frames::earthworks::earthworks_rev(&sim), rev);
}

#[test]
fn with_no_loose_stone_left_a_household_needing_stone_quarries_it() {
    let mut sim = world(3);
    let hearth = sim
        .land()
        .settlements
        .first()
        .expect("a settlement")
        .hearth_m;
    // Stone showing beside the hearth, which the village finds as its people pass.
    let stone = sim
        .place_deposit((hearth.0 + 30.0, hearth.1), "core:good/stone", 8.0, true)
        .expect("laid down");
    // No loose stone anywhere, so a quarry is the only way to stone.
    let loose = sim
        .rules()
        .land
        .resources
        .iter()
        .position(|r| r.id == "stone")
        .expect("loose stone");
    for s in sim.land_mut_for_tests().stocks[loose].iter_mut() {
        *s = 0.0;
    }
    // A household with no quern and no stone: it wants a quern, and stone to shape one.
    let goods = &content().catalog.goods;
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (quern, stone_good) = (index("core:good/quern"), index("core:good/stone"));
    let household = sim
        .people()
        .households
        .iter()
        .min_by_key(|(_, h)| h.id)
        .map(|(_, h)| h.id)
        .expect("a household");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[quern] = 0.0;
            h.stores[stone_good] = 0.0;
        }
    }
    // Hour by hour, until someone has been seen at work in the quarry.
    let mut quarrying = None;
    for _ in 0..120 * 24 {
        sim.advance_minutes(60).expect("advances");
        quarrying = sim
            .people()
            .people
            .iter()
            .map(|(_, p)| p)
            .find(|p| {
                matches!(p.act.target, Target::Deposit(d) if d == stone)
                    && matches!(
                        p.act.steps.get(usize::from(p.act.step)),
                        Some(Step::Work { .. })
                    )
            })
            .map(|p| civ_sim::frames::people::doing(&sim, p));
        if quarrying.is_some() {
            break;
        }
    }
    let quarrying = quarrying.expect("someone quarries");
    assert!(
        quarrying.starts_with("quarrying stone at the stone quarry ")
            && quarrying.ends_with(" of home"),
        "{quarrying}"
    );
    // A quarry and its spoil heap, named so; the work goes on until stone has come out.
    for _ in 0..30 * 24 {
        if sim
            .land()
            .deposits
            .iter()
            .any(|d| d.id == stone && d.taken_kg > 0.0)
        {
            break;
        }
        sim.advance_minutes(60).expect("advances");
    }
    let deposit = *sim
        .land()
        .deposits
        .iter()
        .find(|d| d.id == stone)
        .expect("the stone");
    assert!(deposit.taken_kg > 0.0, "stone came out");
    let earth = &sim.land().earthworks;
    let pit = earth
        .iter()
        .find(|w| w.kind == civ_land::earth::EarthKind::Pit && w.deposit == Some(stone))
        .expect("a quarry");
    let heap = earth
        .iter()
        .find(|w| Some(w.id) == pit.heap)
        .expect("its spoil heap");
    let bytes = civ_sim::frames::earthworks::earthworks_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("decodes");
    let works = response
        .body_as_earthworks()
        .expect("earthworks")
        .works()
        .expect("works");
    let words = |id: civ_core::PermanentId| {
        works
            .iter()
            .find(|w| w.id() == id.get())
            .and_then(|w| w.words())
            .unwrap_or_default()
            .to_owned()
    };
    assert!(
        words(pit.id).contains("'s household's stone quarry, "),
        "{}",
        words(pit.id)
    );
    assert!(
        words(heap.id).starts_with("the spoil heap of a stone quarry, "),
        "{}",
        words(heap.id)
    );
    // What was broken out is what was heaped and carried home.
    let r = f64::from(deposit.body.radius_cm) / 100.0;
    let density = deposit.body.initial_kg
        / (std::f64::consts::PI * r * r * f64::from(deposit.body.thickness_cm) / 100.0);
    let carried_m3 = deposit.taken_kg * f64::from(deposit.body.quality) / density;
    let moved = f64::from(pit.cut_m3) - f64::from(heap.cut_m3);
    assert!(
        (moved - carried_m3).abs() < 1e-3 * (1.0 + carried_m3),
        "{moved} vs {carried_m3}"
    );
}

/// Household `h` left with 30 kg of flour and nothing else to eat.
fn flour_only(sim: &mut Sim, h: civ_core::PermanentId) {
    let catalog = &content().catalog;
    let flour = catalog.good_index("core:good/flour").expect("flour");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            for (g, d) in catalog.goods.iter().enumerate() {
                if d.purpose == civ_agents::params::GoodUse::Food
                    && d.eaten != civ_agents::params::Eaten::Never
                {
                    x.stores[g] = 0.0;
                }
            }
            x.stores[flour] += 30.0;
        }
    }
}

#[test]
fn a_household_builds_an_oven_of_clay_it_digs_and_bakes_in_it() {
    let mut sim = world(3);
    let hearth = sim
        .land()
        .settlements
        .first()
        .expect("a settlement")
        .hearth_m;
    // Clay showing beside the hearth, which the village finds as its people pass.
    let clay = sim
        .place_deposit((hearth.0 + 30.0, hearth.1), "core:good/clay", 8.0, true)
        .expect("laid down");
    let catalog = &content().catalog;
    let oven = catalog.good_index("core:good/oven").expect("the oven");
    let baking = catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/bake_bread_oven")
        .expect("baking in the oven") as u16;
    // Households with a whole oven, and how much of one each holds.
    let ovens = |sim: &Sim| -> Vec<(civ_core::PermanentId, f64)> {
        sim.people()
            .households
            .iter()
            .map(|(_, h)| (h.id, h.stores.get(oven).copied().unwrap_or(0.0)))
            .filter(|&(_, n)| n >= 1.0 - 1e-9)
            .collect()
    };
    // How much of its ovens household `h` has worn away by baking in them.
    let worn = |sim: &Sim, h: civ_core::PermanentId| {
        sim.people()
            .household(h)
            .map_or(0.0, |h| h.flows.get(Flow::Worn, oven))
    };
    // Founders know ovens but bring none, as an oven stays where it is built. They want one: its
    // clay is dug and it is built, over days of work.
    let held = |sim: &Sim| -> f64 {
        sim.people()
            .households
            .iter()
            .map(|(_, h)| h.stores.get(oven).copied().unwrap_or(0.0))
            .sum()
    };
    assert_eq!(held(&sim), 0.0, "founders bring no oven");
    // The first household with an oven begun is left nothing to eat but flour: it bakes at the
    // hearth until its oven is whole, as one partly built bakes nothing (baking in it would wear
    // it).
    let mut hungry = None;
    for _ in 0..180 * 24 {
        sim.advance_minutes(60).expect("advances");
        for (_, h) in sim.people().households.iter() {
            assert_eq!(
                worn(&sim, h.id),
                0.0,
                "{} baked in an oven not yet whole",
                h.id
            );
        }
        if !ovens(&sim).is_empty() {
            break;
        }
        if hungry.is_none() {
            hungry = sim
                .people()
                .households
                .iter()
                .find(|(_, h)| h.stores.get(oven).copied().unwrap_or(0.0) > 0.0)
                .map(|(_, h)| h.id);
            if let Some(h) = hungry {
                flour_only(&mut sim, h);
            }
        }
    }
    assert!(hungry.is_some(), "an oven was begun");
    let built = ovens(&sim);
    assert!(!built.is_empty(), "an oven was built");
    assert!(
        sim.land()
            .deposits
            .iter()
            .any(|d| d.id == clay && d.taken_kg > 0.0),
        "of clay dug from the pit"
    );
    // With flour and nothing ready to eat, its household bakes in it, hour by hour until someone
    // is seen at it, and it wears with use. It is made to know no other way to bake: a small
    // household's batch costs less wood at the hearth.
    let (owner, _) = built[0];
    flour_only(&mut sim, owner);
    let hearth_baking = catalog
        .technique_index("core:technique/hearth_baking")
        .expect("baking at the hearth") as u16;
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.household == owner {
            p.knows.retain(|k| k.technique != hearth_baking);
        }
    }
    let mut seen = None;
    for _ in 0..10 * 24 {
        sim.advance_minutes(60).expect("advances");
        seen = sim
            .people()
            .people
            .iter()
            .map(|(_, p)| p)
            .find(|p| {
                p.act.def == baking
                    && matches!(
                        p.act.steps.get(usize::from(p.act.step)),
                        Some(Step::Work { .. })
                    )
            })
            .map(|p| civ_sim::frames::people::doing(&sim, p));
        if seen.is_some() {
            break;
        }
    }
    assert_eq!(seen.as_deref(), Some("baking bread in the oven"));
    sim.advance_minutes(24 * 60).expect("advances");
    assert!(
        worn(&sim, owner) > 0.0,
        "an oven wears as it is used: {:?} then {:?}",
        built,
        ovens(&sim)
    );
}

/// Kilograms taken from deposit `id` so far.
fn taken(sim: &Sim, id: civ_core::PermanentId) -> f64 {
    sim.land()
        .deposits
        .iter()
        .find(|d| d.id == id)
        .map_or(0.0, |d| d.taken_kg)
}

/// A save and a load of `sim`, in a temporary directory.
fn saved_and_loaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path().join("saves"), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "removed").expect("saves");
    persist::load(&saved.path, content()).expect("loads")
}

/// The observer's removal of a deposit (ADR-0010 §1, amended 2026-12-03; the remove-deposit
/// brief §5): a village digging clay it knows has what is left taken out of the ground mid-dig.
/// The body stays, its pit yields nothing more and nobody sets out to dig it again; the chronicle
/// tells it with the kilograms as one recorded influence; taken plus removed plus left is still
/// what it began with; and a save and load in between is exact. Removing it again, or removing
/// what is not a deposit, is refused.
#[test]
fn the_observer_takes_a_dug_clay_body_out_of_the_ground_and_its_pit_yields_no_more() {
    let mut sim = world(3);
    let (settlement, name, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.name.clone(), s.hearth_m)
    };
    let clay = sim
        .place_deposit((hearth.0 + 30.0, hearth.1), "core:good/clay", 8.0, true)
        .expect("laid down");
    let goods = &content().catalog.goods;
    let grain = goods
        .iter()
        .position(|g| g.id == "core:good/grain")
        .expect("grain");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        h.stores[grain] += 2_000.0;
    }
    let at_the_clay = |sim: &Sim| {
        sim.people()
            .people
            .iter()
            .filter(|(_, p)| matches!(p.act.target, Target::Deposit(d) if d == clay))
            .count()
    };
    // Hour by hour until the village knows the clay and has dug some of it.
    for _ in 0..120 * 24 {
        sim.advance_minutes(60).expect("advances");
        if taken(&sim, clay) > 0.0 {
            break;
        }
    }
    assert!(taken(&sim, clay) > 0.0, "the clay is being dug");
    assert!(
        sim.people()
            .deposits_known
            .iter()
            .any(|k| k.settlement == settlement && k.deposit == clay),
        "the village knows it"
    );
    assert!(
        sim.land()
            .earthworks
            .iter()
            .any(|w| w.kind == civ_land::earth::EarthKind::Pit && w.deposit == Some(clay)),
        "a pit is open on it"
    );
    let before = *sim
        .land()
        .deposits
        .iter()
        .find(|d| d.id == clay)
        .expect("the clay");
    let left = before.left_kg();
    assert!(left > 0.0);

    // The observer takes what is left out of the ground.
    let record = sim.remove_deposit(clay).expect("removed");
    let after = *sim
        .land()
        .deposits
        .iter()
        .find(|d| d.id == clay)
        .expect("the body stays");
    assert_eq!(after.left_kg(), 0.0, "nothing is left");
    assert_eq!(after.removed_kg, left, "what was left is what was removed");
    assert_eq!(after.taken_kg, before.taken_kg);
    let whole = after.taken_kg + after.removed_kg + after.left_kg();
    assert!(
        (whole - after.body.initial_kg).abs() < 1e-6 * after.body.initial_kg,
        "taken plus removed plus left is what it began with: {whole} vs {}",
        after.body.initial_kg
    );
    // What the village knows of it stays: only what is left in it changed.
    assert!(
        sim.people()
            .deposits_known
            .iter()
            .any(|k| k.settlement == settlement && k.deposit == clay)
    );
    // One recorded influence, and the chronicle tells it with the kilograms.
    let influence = sim
        .people()
        .influences
        .list
        .iter()
        .find(|i| i.id == record)
        .expect("the influence is recorded");
    assert_eq!(
        influence.kind,
        civ_agents::influence::InfluenceKind::DepositRemoved
    );
    assert_eq!(influence.target, clay);
    assert_eq!(f64::from(influence.subject), left.round());
    let entry = sim
        .people()
        .chronicle
        .iter()
        .find(|e| e.kind == ChronicleKind::DepositRemoved)
        .expect("the chronicle tells it");
    assert_eq!(entry.number, f64::from(record), "it carries the influence");
    assert_eq!(entry.settlement, Some(settlement));
    let words = civ_agents::history::plain(&civ_agents::history::render(entry, &|_| String::new()));
    assert_eq!(
        words,
        format!("The observer took the {left:.0} kg of clay left near {name} out of the ground.")
    );
    // Removing it again, or removing what is not a deposit, is refused and changes nothing.
    let chronicled = sim.people().chronicle.len();
    let err = sim.remove_deposit(clay).expect_err("already empty");
    assert!(err.contains("nothing left"), "{err}");
    let err = sim.remove_deposit(settlement).expect_err("not a deposit");
    assert!(err.contains("no deposit"), "{err}");
    assert_eq!(sim.people().chronicle.len(), chronicled);
    assert_eq!(
        sim.land().deposits.iter().find(|d| d.id == clay),
        Some(&after)
    );

    // A save and a load in between are exact: every section saves again to the same bytes.
    let mut loaded = saved_and_loaded(&mut sim);
    for (a, b) in persist::encode_sections(&sim)
        .iter()
        .zip(persist::encode_sections(&loaded))
    {
        assert_eq!(a.bytes, b.bytes, "section {}", a.tag);
    }
    assert_eq!(loaded.land().deposits, sim.land().deposits);

    // The pit's next days yield nothing more, in the world and in the one loaded, and after the
    // first day nobody sets out for the clay again.
    for day in 0..5 {
        sim.advance_minutes(24 * 60).expect("advances");
        loaded.advance_minutes(24 * 60).expect("advances");
        for s in [&sim, &loaded] {
            assert_eq!(
                taken(s, clay),
                before.taken_kg,
                "day {day}: nothing more is dug"
            );
            if day > 0 {
                assert_eq!(at_the_clay(s), 0, "day {day}: nobody goes to dig it");
            }
        }
    }
}

/// `sim` as an older build of schema `version` saved it, without the bodies `lacks` names and with
/// `laid` the deposit rules it had counted (none before saves 235), loaded by this build.
pub(crate) fn as_saved_before(
    sim: &mut Sim,
    (version, laid): (u32, u32),
    lacks: &dyn Fn(&civ_land::deposits::Deposit) -> bool,
) -> Sim {
    let land = sim.land_mut_for_tests();
    land.deposits.retain(|d| !lacks(d));
    land.deposit_rules = laid;
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path().join("saves"), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "older").expect("saves");
    let mut info = commons_persist::SnapshotReader::open_file(&saved.path, Default::default())
        .expect("opens")
        .info()
        .clone();
    info.schema_version = version;
    let old = commons_persist::publish_file(
        dir.path(),
        "g0000000002-manual.tcesave",
        &info,
        &persist::encode_sections(sim),
        commons_persist::DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    persist::load(&old, content()).expect("an older save loads")
}

/// Iron ore came to lie in bodies with B18 (saves 235): a new world has them, last, with ids of
/// their own; a world saved before gains the same bodies once, on loading, told in its record, its
/// other bodies as they were with their ids and what was taken from them, and ground its people had
/// looked over is worth looking over again; saved and loaded again it gains nothing. One saved
/// before coal lay in the ground gains that too, and one saved by B18's build, which had counted
/// six rules laid, gains the copper beds of the seventh alone (B28), as every older one gains them.
#[test]
fn a_world_saved_before_a_deposit_rule_was_added_gains_its_bodies_once() {
    let goods = &content().catalog.goods;
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (iron, coal) = (index("core:good/iron_ore"), index("core:good/coal"));
    let of = |sim: &Sim, g: usize| {
        sim.land()
            .deposits
            .iter()
            .filter(|d| usize::from(d.body.good) == g)
            .count()
    };
    // The bodies of a rule with ids of its own: coal's, iron ore's and the copper beds'.
    let of_rule = |d: &civ_land::deposits::Deposit, rule| civ_land::deposits::keyed_by(d.id, rule);
    let (seams, ores, beds) = (4, 5, 6);
    // The first seed with all three in its ground.
    let seed = (1..=24)
        .find(|&s| {
            let w = world(s);
            of(&w, iron) > 0
                && of(&w, coal) > 0
                && w.land().deposits.iter().any(|d| of_rule(d, beds))
        })
        .expect("a seed with iron ore, coal and copper beds");
    let mut new = world(seed);
    let rules = new.land().deposit_rules;
    assert_eq!(rules as usize, content().land.params.deposits.len());
    assert!(
        new.land()
            .deposits
            .iter()
            .filter(|d| usize::from(d.body.good) == iron)
            .all(|d| d.id.get() >= civ_land::deposits::KEYED_ID_BASE)
    );
    // A new world saved and loaded gains nothing.
    let laid = new.land().deposits.clone();
    let loaded = saved_and_loaded(&mut new);
    assert_eq!(loaded.land().deposits, laid);
    assert!(entries(&loaded, ChronicleKind::DepositsGained).is_empty());
    assert!(!loaded.is_dirty());

    for (version, lacks) in [
        ((civ_schema::SAVE_SCHEMA_VERSION, 6), vec![beds]),
        ((persist::SCHEMA_V243, 6), vec![beds]),
        ((persist::SCHEMA_V242, 6), vec![beds]),
        ((persist::SCHEMA_V241, 6), vec![beds]),
        ((persist::SCHEMA_V240, 6), vec![beds]),
        ((persist::SCHEMA_V237, 6), vec![beds]),
        ((persist::SCHEMA_V236, 6), vec![beds]),
        ((persist::SCHEMA_V235, 6), vec![beds]),
        ((persist::SCHEMA_V234, 0), vec![ores, beds]),
        ((persist::SCHEMA_V232, 0), vec![ores, beds]),
        ((persist::SCHEMA_V219, 0), vec![ores, beds]),
        ((persist::SCHEMA_V174, 0), vec![seams, ores, beds]),
    ] {
        let mut old = world(seed);
        let settlement = old.land().settlements[0].id;
        old.land_mut_for_tests().deposits[0].taken_kg = 5.0;
        let mut whole = laid.clone();
        whole[0].taken_kg = 5.0;
        old.people_mut_for_tests()
            .ground_looked
            .mark(settlement, 3, 0);
        let mut loaded = as_saved_before(&mut old, version, &|d| {
            lacks.iter().any(|&rule| of_rule(d, rule))
        });
        // Ids, places and what was taken: the older bodies first, as they were, then the new ones
        // as a new world has them. (Coal, iron ore and the copper beds are the last three rules, in
        // that order.)
        assert_eq!(loaded.land().deposits, whole, "saved as {version:?}");
        assert_eq!(loaded.land().deposit_rules, rules);
        assert_eq!(loaded.ids().peek_next(), old.ids().peek_next());
        assert!(!loaded.people().ground_looked.looked(settlement, 3));
        let told = entries(&loaded, ChronicleKind::DepositsGained);
        let mut names: Vec<&str> = told.iter().map(|(_, n)| n.as_str()).collect();
        names.sort_unstable();
        let mut gained: Vec<&str> = lacks
            .iter()
            .map(|&rule| ["coal", "iron ore", "copper ore"][rule - seams])
            .collect();
        gained.sort_unstable();
        assert_eq!(names, gained);
        assert!(loaded.is_dirty(), "worth saving");
        // Lived on a day, saved at this schema and loaded, it gains no more.
        loaded.advance_minutes(24 * 60).expect("advances");
        let kept = loaded.land().deposits.clone();
        let again = saved_and_loaded(&mut loaded);
        assert_eq!(again.land().deposits, kept);
        assert_eq!(entries(&again, ChronicleKind::DepositsGained), told);
        assert!(!again.is_dirty());
    }
}
