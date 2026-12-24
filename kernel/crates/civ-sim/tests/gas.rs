//! Gas (M10b slice DY; ADR-0034 §8): a gasworks' retort makes gas from coal, with coke left over,
//! into its holder; gas made beyond the holder's room, or with no holder, is lost to the air.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::person::Flow;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};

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

fn world() -> Sim {
    world_of(3)
}

/// A world of seed `seed`, with a fixed identity so it lives the same life every run.
fn world_of(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Gasworks".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

fn index(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect(id)
}

/// An adult of some household, by household and person.
fn adult(sim: &Sim) -> (PermanentId, PermanentId) {
    let now = sim.now();
    sim.people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let p = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, p))
        })
        .expect("an adult")
}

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

fn set(sim: &mut Sim, household: PermanentId, g: usize, kg: f64) {
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores[g] = kg;
        }
    }
}

fn saves_alike(sim: &mut Sim) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "gas").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    let (a, b) = (
        persist::encode_sections(sim),
        persist::encode_sections(&loaded),
    );
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

#[test]
fn a_retort_makes_gas_into_its_holder_and_what_has_no_room_goes_to_the_air() {
    let mut sim = world();
    let (gas, coke, coal, retort, holder) = (
        index(&sim, "core:good/coal_gas"),
        index(&sim, "core:good/coke"),
        index(&sim, "core:good/coal"),
        index(&sim, "core:good/gas_retort"),
        index(&sim, "core:good/gas_holder"),
    );
    let make_gas = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/make_gas")
        .expect("making gas");
    let (hh, who) = adult(&sim);
    teach(&mut sim, hh, "core:technique/gas_making");
    set(&mut sim, hh, coal, 10_000.0);
    set(&mut sim, hh, coke, 0.0);
    set(&mut sim, hh, gas, 0.0);
    set(&mut sim, hh, holder, 0.0);
    let stores = |sim: &Sim| {
        sim.people()
            .household(hh)
            .expect("household")
            .stores
            .clone()
    };
    let spoiled = |sim: &Sim| {
        sim.people()
            .household(hh)
            .expect("household")
            .flows
            .get(Flow::Spoiled, gas)
    };
    let work = |sim: &mut Sim, minutes: u32| {
        set(sim, hh, retort, 1.0);
        sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, make_gas, minutes));
    };
    // With no holder, a session's gas goes to the air; its coke stays and its coal is spent.
    let before = stores(&sim);
    work(&mut sim, 240);
    let after = stores(&sim);
    let burned = before[coal] - after[coal];
    assert!(burned > 0.0, "coal charged into the retort");
    assert!(
        (after[coke] - 0.65 * burned).abs() < 1e-6,
        "{} coke",
        after[coke]
    );
    assert_eq!(after[gas], 0.0, "no holder keeps it");
    assert!(
        (spoiled(&sim) - 0.14 * burned).abs() < 1e-6,
        "all of it lost to the air"
    );
    // With a holder, a short session's gas (an hour of making past the retort's two of firing) is
    // kept, as much as its coal gives.
    set(&mut sim, hh, holder, 1.0);
    let before = stores(&sim);
    work(&mut sim, 180);
    let after = stores(&sim);
    let burned = before[coal] - after[coal];
    assert!(burned > 0.0);
    assert!(
        (after[gas] - 0.14 * burned).abs() < 1e-6,
        "{} gas",
        after[gas]
    );
    assert!(after[gas] < 150.0);
    // Long sessions fill it, and what has no room goes to the air.
    let lost_before = spoiled(&sim);
    for _ in 0..8 {
        work(&mut sim, 480);
    }
    let after = stores(&sim);
    assert!((after[gas] - 150.0).abs() < 1e-9, "{} gas", after[gas]);
    assert!(spoiled(&sim) > lost_before, "the rest is lost");
    // The holder's gas by its energy: 150 kg at 40 MJ a kilogram.
    let goods = &sim.rules().catalog.goods;
    let mj = civ_agents::make::holder_room(goods, &after, gas).expect("a holder keeps gas")
        * goods[gas].fuel.expect("a fuel").mj_per_kg;
    assert!((mj - 6000.0).abs() < 1e-6, "{mj} MJ");
    // Kept a day, the gas stays in its holder.
    sim.advance_minutes(1440).expect("advances");
    let x = sim.people().household(hh).expect("household");
    let now = sim.now();
    let settled = x.stores_at_time(now, &sim.rules().catalog.goods, &|_| 0.0);
    assert!((settled[gas] - 150.0).abs() < 1e-9, "{} gas", settled[gas]);
    saves_alike(&mut sim);
}

/// Minutes from now to `after` minutes past the next dusk.
fn to_dusk(sim: &Sim, after: i64) -> i64 {
    let now = sim.now();
    let doy = civ_land::day_of_year(now.day_index() + 1);
    let (_, set) = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    (now.day_index() + 1) * 1_440 + set + after - now.minutes()
}

#[test]
fn a_main_lights_its_connections_at_dusk_from_its_works_gas_and_names_why_not() {
    use civ_land::gas::{Cause, Connection, Main};
    let mut sim = world();
    let at = to_dusk(&sim, 30);
    sim.advance_minutes(at).expect("advances");
    let (gas, holder, tallow, lamp, clay, wood) = (
        index(&sim, "core:good/coal_gas"),
        index(&sim, "core:good/gas_holder"),
        index(&sim, "core:good/tallow"),
        index(&sim, "core:good/fat_lamp"),
        index(&sim, "core:good/clay"),
        index(&sim, "core:good/firewood"),
    );
    let (works, _) = adult(&sim);
    // A household of another building, and an adult of it.
    let (home, consumer) = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.household != works)
        .map(|b| (b.id, b.household))
        .expect("another household's building");
    let now = sim.now();
    let maker = sim
        .people()
        .household(consumer)
        .expect("household")
        .members
        .iter()
        .copied()
        .find(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 20.0)
        })
        .expect("an adult");
    set(&mut sim, works, holder, 1.0);
    set(&mut sim, works, gas, 100.0);
    // Coal enough to pay for its gas by the meter (the fourth part).
    let coal = index(&sim, "core:good/coal");
    set(&mut sim, consumer, coal, 1_000.0);
    let main = PermanentId::from_raw(990_001).expect("id");
    {
        let land = sim.land_mut_for_tests();
        land.gas.mains.push(Main {
            id: main,
            works,
            cells: Vec::new(),
            capacity_kg_h: 1.0,
            broken: false,
            length_m: 0.0,
            laid_m: 0.0,
            worth_h: 0.0,
        });
        land.gas
            .connections
            .push(Connection::new(home, consumer, main, 2));
    }
    let evening = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.gas_evening_for_tests(ctx));
        sim.land().gas.connections[0].clone()
    };
    let held = |sim: &Sim| sim.people().household(works).expect("works").stores[gas];
    // What stands there, as the observer tells it (breadth slice B04).
    let stands = |sim: &Sim, at: Option<PermanentId>, key: &str| {
        civ_sim::look::installed(sim, at)
            .into_iter()
            .find(|m| m.key == key)
            .map(|m| (m.standing, m.in_use))
    };
    // Lit from now for four hours, two burners' gas drawn from the works.
    let c = evening(&mut sim);
    for (key, n) in [
        ("gas_main", 1),
        ("gas_home", 1),
        ("core:good/gas_holder", 1),
    ] {
        assert_eq!(stands(&sim, None, key), Some((n, Some(n))), "{key}");
    }
    let t = sim.now().minutes();
    assert_eq!(
        (c.cause, c.lit_from, c.lit_until),
        (Cause::Served, t, t + 240)
    );
    assert!(
        (held(&sim) - (100.0 - 2.0 * 0.071 * 4.0)).abs() < 1e-9,
        "{}",
        held(&sim)
    );
    assert!(sim.land().gas.lit(consumer, t + 239) && !sim.land().gas.lit(works, t));
    // Work at home after dark by the burners burns none of the household's tallow, and is the
    // world's first light.
    set(&mut sim, consumer, lamp, 1.0);
    set(&mut sim, consumer, tallow, 1.0);
    set(&mut sim, consumer, clay, 100.0);
    set(&mut sim, consumer, wood, 100.0);
    let pots = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/make_pots")
        .expect("pots");
    // Half an hour into the lit evening, 25 minutes of making ending now.
    sim.advance_minutes(30).expect("advances");
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, maker, pots, 25));
    let x = sim.people().household(consumer).expect("household");
    assert_eq!(x.stores[tallow], 1.0, "no tallow burned under gas light");
    assert!(sim.people().order.lamp_first_lit.is_some());
    // Too little gas, too small a main, a broken main and a cut-off account each leave it dark,
    // by their cause.
    set(&mut sim, works, gas, 0.1);
    assert_eq!(evening(&mut sim).cause, Cause::NoGas);
    assert!(!sim.land().gas.lit(consumer, sim.now().minutes()));
    set(&mut sim, works, gas, 100.0);
    sim.land_mut_for_tests().gas.mains[0].capacity_kg_h = 0.1;
    assert_eq!(evening(&mut sim).cause, Cause::Overloaded);
    sim.land_mut_for_tests().gas.mains[0].capacity_kg_h = 1.0;
    sim.land_mut_for_tests().gas.mains[0].broken = true;
    assert_eq!(evening(&mut sim).cause, Cause::Broken);
    assert_eq!(stands(&sim, None, "gas_main"), Some((1, Some(0))));
    assert_eq!(stands(&sim, None, "gas_home"), Some((1, Some(0))));
    sim.land_mut_for_tests().gas.mains[0].broken = false;
    sim.land_mut_for_tests().gas.connections[0].cut_off = true;
    assert_eq!(evening(&mut sim).cause, Cause::CutOff);
    sim.land_mut_for_tests().gas.connections[0].cut_off = false;
    // Left to the clock, the next dusk lights it again.
    let at = to_dusk(&sim, 5);
    sim.advance_minutes(at).expect("advances");
    let c = sim.land().gas.connections[0].clone();
    assert_eq!((c.cause, c.evening), (Cause::Served, sim.now().day_index()));
    assert!(sim.land().gas.lit(consumer, sim.now().minutes()));
    // Saved and loaded, every section (the gas records among them) comes back alike.
    saves_alike(&mut sim);
}

/// Cells in order from cell `a` to cell `b` on a map `width` cells wide, each one step of the
/// eight toward `b`.
fn line(width: u32, a: u32, b: u32) -> Vec<u32> {
    let w = i64::from(width);
    let (mut x, mut y) = (i64::from(a) % w, i64::from(a) / w);
    let (bx, by) = (i64::from(b) % w, i64::from(b) / w);
    let mut cells = vec![a];
    while (x, y) != (bx, by) {
        x += (bx - x).signum();
        y += (by - y).signum();
        cells.push((y * w + x) as u32);
    }
    cells
}

#[test]
fn a_main_is_laid_along_ways_with_leave_by_its_works_pipe_and_carries_gas_once_whole() {
    use civ_land::gas::{Cause, Connection};
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world();
    let at = to_dusk(&sim, 30);
    sim.advance_minutes(at).expect("advances");
    let (gas, holder, iron) = (
        index(&sim, "core:good/coal_gas"),
        index(&sim, "core:good/gas_holder"),
        index(&sim, "core:good/iron"),
    );
    let map = sim.map().clone();
    let cell = |at: (f32, f32)| civ_agents::population::cell_of(&map, at) as u32;
    let homes: Vec<(PermanentId, u32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.id, cell(h.home)))
        .collect();
    let (works, from) = homes[0];
    // A household whose home lies some cells off, with a building of its own.
    let (consumer, to, home) = homes
        .iter()
        .find_map(|&(h, c)| {
            let w = i64::from(map.width);
            let d = (i64::from(c) % w - i64::from(from) % w)
                .abs()
                .max((i64::from(c) / w - i64::from(from) / w).abs());
            let b = sim.land().buildings.iter().find(|b| b.household == h)?;
            (h != works && d >= 3).then_some((h, c, b.id))
        })
        .expect("a household some cells off");
    let other = homes
        .iter()
        .map(|&(h, _)| h)
        .find(|&h| h != works && h != consumer)
        .expect("a third household");
    // A way between them, kept by a third household.
    let cells = line(map.width, from, to);
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: cells[1..cells.len() - 1].to_vec(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Household(other),
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let begin =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.begin_main_for_tests(ctx, works, to));
    // Its keeper gives no leave: no main.
    assert_eq!(begin(&mut sim), None);
    // Kept by nobody, the main runs along it from the works to the building.
    sim.land_mut_for_tests()
        .ways
        .list
        .last_mut()
        .expect("the way")
        .segments[0]
        .keeper = Keeper::Nobody;
    let main = begin(&mut sim).expect("a main");
    let m = sim.land().gas.mains[0].clone();
    assert_eq!(m.id, main);
    assert_eq!((m.cells.first(), m.cells.last()), (Some(&from), Some(&to)));
    assert!(m.length_m > 0.0 && m.laid_m == 0.0 && !m.whole());
    assert_eq!(m.capacity_kg_h, 6.0, "the core's bore");
    let need = f64::from(m.length_m) * 25.0;
    sim.land_mut_for_tests()
        .gas
        .connections
        .push(Connection::new(home, consumer, main, 2));
    set(&mut sim, works, holder, 1.0);
    set(&mut sim, works, gas, 100.0);
    let work = |sim: &mut Sim, who: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.main_work_for_tests(ctx, who, main, 10_000.0));
        sim.land().gas.mains[0].laid_m
    };
    // Half the pipe lays half the main, and a main laid in part carries nothing.
    set(&mut sim, works, iron, need / 2.0);
    let laid = work(&mut sim, works);
    assert!(
        (f64::from(laid) - f64::from(m.length_m) / 2.0).abs() < 1e-2,
        "{laid}"
    );
    assert!(sim.people().household(works).expect("works").stores[iron] < 1e-6);
    sim.with_ctx_for_tests(|pop, ctx| pop.gas_evening_for_tests(ctx));
    assert_eq!(sim.land().gas.connections[0].evening, -1, "not yet checked");
    // Another household's work lays none of it.
    set(&mut sim, consumer, iron, need);
    assert_eq!(work(&mut sim, consumer), laid);
    // The rest of the pipe lays the rest; whole, it lights the building at dusk.
    set(&mut sim, works, iron, need);
    let laid = work(&mut sim, works);
    assert_eq!(laid, m.length_m);
    let left = sim.people().household(works).expect("works").stores[iron];
    assert!((left - need / 2.0).abs() < 1e-2, "{left}");
    sim.with_ctx_for_tests(|pop, ctx| pop.gas_evening_for_tests(ctx));
    assert_eq!(sim.land().gas.connections[0].cause, Cause::Served);
    assert!(sim.land().gas.lit(consumer, sim.now().minutes()));
    saves_alike(&mut sim);
}

/// The chronicle's entries telling a conveyance laid whole, oldest first.
fn laid_entries(sim: &Sim) -> Vec<civ_agents::ChronicleEvent> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::ConveyanceLaid)
        .cloned()
        .collect()
}

#[test]
fn a_main_laid_whole_by_its_works_is_told_once_in_the_chronicle() {
    use civ_agents::Conveyance;
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world();
    let iron = index(&sim, "core:good/iron");
    let map = sim.map().clone();
    let cell = |at: (f32, f32)| civ_agents::population::cell_of(&map, at) as u32;
    let homes: Vec<(PermanentId, u32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.id, cell(h.home)))
        .collect();
    let (works, from) = homes[0];
    let to = homes
        .iter()
        .find_map(|&(h, c)| {
            let w = i64::from(map.width);
            let d = (i64::from(c) % w - i64::from(from) % w)
                .abs()
                .max((i64::from(c) / w - i64::from(from) / w).abs());
            (h != works && d >= 3).then_some(c)
        })
        .expect("a home some cells off");
    let cells = line(map.width, from, to);
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: cells[1..cells.len() - 1].to_vec(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let main = sim
        .with_ctx_for_tests(|pop, ctx| pop.begin_main_for_tests(ctx, works, to))
        .expect("a main");
    let m = sim.land().gas.mains[0].clone();
    let need = f64::from(m.length_m) * 25.0;
    let work = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.main_work_for_tests(ctx, works, main, 10_000.0));
    };
    // Marked out, and half laid, it is told nowhere.
    assert!(laid_entries(&sim).is_empty());
    set(&mut sim, works, iron, need / 2.0);
    work(&mut sim);
    assert!(!sim.land().gas.mains[0].whole());
    assert!(laid_entries(&sim).is_empty());
    // The rest laid, it is told once: the works' elder, its length from the works, and that
    // homes along it can take gas, at its far end.
    set(&mut sim, works, iron, need);
    work(&mut sim);
    assert!(sim.land().gas.mains[0].whole());
    let told = laid_entries(&sim);
    assert_eq!(told.len(), 1, "{told:?}");
    let e = &told[0];
    assert_eq!(e.number, f64::from(Conveyance::GasMain as u8));
    let x = sim.people().household(works).expect("the works");
    assert_eq!(e.settlement, x.settlement);
    assert_eq!(e.people.len(), 1);
    assert!(x.members.contains(&e.people[0]));
    assert_eq!(
        e.place,
        Some(civ_agents::population::cell_centre(&map, to as usize))
    );
    let elder = sim.people().name_of(e.people[0]);
    let words = sim.chronicle_words(e);
    eprintln!("{words}");
    assert_eq!(
        words,
        format!(
            "{elder}'s household finished laying its gas main: it runs {:.0} m from its works, \
             and homes along it can take gas.",
            f64::from(m.length_m)
        )
    );
    // More work on it, whole, tells nothing more; it saves and loads exactly, the entry with it.
    work(&mut sim);
    assert_eq!(laid_entries(&sim).len(), 1);
    saves_alike(&mut sim);
}

#[test]
fn a_home_along_a_main_connects_where_gas_light_costs_it_less_and_pays_by_the_meter() {
    use civ_agents::ledger::Channel;
    use civ_land::gas::Cause;
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world();
    let at = to_dusk(&sim, 30);
    sim.advance_minutes(at).expect("advances");
    let (gas, holder, burner, coal, lamp) = (
        index(&sim, "core:good/coal_gas"),
        index(&sim, "core:good/gas_holder"),
        index(&sim, "core:good/gas_burner"),
        index(&sim, "core:good/coal"),
        index(&sim, "core:good/fat_lamp"),
    );
    let map = sim.map().clone();
    let cell = |at: (f32, f32)| civ_agents::population::cell_of(&map, at) as u32;
    let homes: Vec<(PermanentId, u32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.id, cell(h.home)))
        .collect();
    let (works, from) = homes[0];
    // A household whose home lies some cells off, and a way kept by nobody between them.
    let (consumer, to) = homes
        .iter()
        .copied()
        .find(|&(h, c)| {
            let w = i64::from(map.width);
            let d = (i64::from(c) % w - i64::from(from) % w)
                .abs()
                .max((i64::from(c) / w - i64::from(from) / w).abs());
            h != works && d >= 3 && sim.land().buildings.iter().any(|b| b.household == h)
        })
        .expect("a household some cells off");
    let cells = line(map.width, from, to);
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: cells[1..cells.len() - 1].to_vec(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let main = sim
        .with_ctx_for_tests(|pop, ctx| pop.begin_main_for_tests(ctx, works, to))
        .expect("a main");
    {
        let m = &mut sim.land_mut_for_tests().gas.mains[0];
        m.laid_m = m.length_m;
    }
    // Only the consumer holds coal, and no lamp.
    let all: Vec<PermanentId> = homes.iter().map(|&(h, _)| h).collect();
    for &h in &all {
        set(&mut sim, h, coal, 0.0);
    }
    set(&mut sim, consumer, coal, 1_000.0);
    set(&mut sim, consumer, lamp, 0.0);
    set(&mut sim, works, holder, 1.0);
    set(&mut sim, works, gas, 100.0);
    set(&mut sim, works, burner, 0.0);
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, consumer));
    // It puts a figure on coal by its heat in firewood, and gas light at the meter costs it less
    // than an hour of its work.
    let wood = index(&sim, "core:good/firewood");
    let ratio = civ_agents::params::fuel_ratio(&sim.rules().catalog.goods, coal);
    let coal_h = costs[coal].unwrap_or(costs[wood].expect("firewood's cost") * ratio);
    assert!(0.071 / 0.14 * coal_h < 1.0, "{coal_h}");
    let evening = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.gas_evening_for_tests(ctx));
        sim.land()
            .gas
            .connections
            .iter()
            .find(|c| c.household == consumer)
            .cloned()
    };
    let held = |sim: &Sim, h: PermanentId, g: usize| {
        sim.people().household(h).expect("household").stores[g]
    };
    // With no burner at the works to fit, nobody connects.
    assert!(evening(&mut sim).is_none());
    // A burner held whole, it is fitted at the consumer's home, lit, and paid for by the meter
    // in coal: four hours of a burner's gas at the coal a retort charges for it.
    set(&mut sim, works, burner, 1.0);
    // A lamp held whole whose hour costs it less than gas light's, it keeps to its lamp (backlog
    // E, coverage): knowing how to render tallow it puts a figure on its lamp's fuel, and an
    // hour of the lamp's tallow costs it less than an hour of a burner's gas at the meter.
    teach(&mut sim, consumer, "core:technique/lamps");
    set(&mut sim, consumer, lamp, 1.0);
    let tallow = index(&sim, "core:good/tallow");
    let priced = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, consumer));
    let lamp_def = &sim.rules().catalog.goods[lamp];
    let lamp_h = lamp_def.light.expect("a lamp").kg_per_hour
        * priced[tallow].expect("it prices tallow, knowing how to render it");
    let gas_h = 0.071 / 0.14 * coal_h;
    assert!(
        lamp_h < gas_h,
        "a lamp's hour {lamp_h} against gas light's {gas_h}"
    );
    assert!(evening(&mut sim).is_none(), "it keeps to its lamp");
    // Without the lamp it weighs gas against an hour of its work, as below.
    set(&mut sim, consumer, lamp, 0.0);
    let works_coal = held(&sim, works, coal);
    let c = evening(&mut sim).expect("connected");
    assert_eq!(
        (c.main, c.burners, c.cause, c.cut_off),
        (main, 1, Cause::Served, false)
    );
    assert!(held(&sim, works, burner) < 1e-9, "its burner fitted");
    let owed = 0.071 * 4.0 / 0.14;
    assert!(held(&sim, consumer, coal) <= 1_000.0 - owed + 1e-6);
    assert!((held(&sim, works, coal) - works_coal - owed).abs() < 1e-6);
    let metered = sim.people().transfers.get(Channel::Gas, coal);
    assert!((metered - owed).abs() < 1e-6, "{metered}");
    assert_eq!(
        sim.land()
            .gas
            .connections
            .iter()
            .filter(|c| c.household == consumer)
            .count(),
        1,
        "one connection"
    );
    // Short of coal, it is lit tonight, pays what it holds and is cut off; the next evening it
    // stays dark by that cause.
    set(&mut sim, consumer, coal, 1.0);
    let c = evening(&mut sim).expect("connected");
    assert!(c.cause == Cause::Served && c.cut_off);
    assert!(held(&sim, consumer, coal) < 1e-9);
    assert_eq!(evening(&mut sim).expect("connected").cause, Cause::CutOff);
    // Holding an evening's price again, it is restored.
    set(&mut sim, consumer, coal, 1_000.0);
    let c = evening(&mut sim).expect("connected");
    assert!(c.cause == Cause::Served && !c.cut_off);
    // The works of a main laid whole, its burner fitted, makes another to fit the next home (its
    // people smiths enough that a session's burner is a whole one).
    teach(&mut sim, works, "core:technique/gas_making");
    let smithing = sim
        .rules()
        .catalog
        .skills
        .iter()
        .position(|k| k.id == "core:skill/smithing")
        .expect("smithing");
    let members = sim
        .people()
        .household(works)
        .expect("works")
        .members
        .clone();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            p.set_skill(smithing, 0.5);
        }
    }
    let (iron, charcoal) = (
        index(&sim, "core:good/iron"),
        index(&sim, "core:good/charcoal"),
    );
    set(&mut sim, works, iron, 10.0);
    set(&mut sim, works, charcoal, 10.0);
    let mut made = false;
    for _ in 0..4 {
        sim.advance_minutes(1_440).expect("advances");
        made |= held(&sim, works, burner) >= 1.0;
    }
    assert!(made, "the works made a burner");
    saves_alike(&mut sim);
}

#[test]
fn a_works_begins_a_main_where_the_homes_along_it_repay_it_and_its_people_lay_it() {
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world();
    let at = to_dusk(&sim, 30);
    sim.advance_minutes(at).expect("advances");
    let (retort, holder, iron, coal, lamp) = (
        index(&sim, "core:good/gas_retort"),
        index(&sim, "core:good/gas_holder"),
        index(&sim, "core:good/iron"),
        index(&sim, "core:good/coal"),
        index(&sim, "core:good/fat_lamp"),
    );
    let map = sim.map().clone();
    let cell = |at: (f32, f32)| civ_agents::population::cell_of(&map, at) as u32;
    let homes: Vec<(PermanentId, u32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.id, cell(h.home)))
        .collect();
    // Two households of one settlement whose homes lie some cells apart, the first the works,
    // with a way kept by nobody between them.
    let settled = |h: PermanentId| sim.people().household(h).expect("household").settlement;
    let built = |h: PermanentId| sim.land().buildings.iter().any(|b| b.household == h);
    let w = i64::from(map.width);
    let apart = |a: u32, b: u32| {
        (i64::from(a) % w - i64::from(b) % w)
            .abs()
            .max((i64::from(a) / w - i64::from(b) / w).abs())
    };
    let ((works, from), (consumer, to)) = homes
        .iter()
        .flat_map(|&a| homes.iter().map(move |&b| (a, b)))
        .find(|&((a, ca), (b, cb))| {
            a != b && settled(a) == settled(b) && apart(ca, cb) >= 3 && built(b)
        })
        .expect("two homes of one settlement some cells apart");
    let cells = line(map.width, from, to);
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: cells[1..cells.len() - 1].to_vec(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    // The works holds a retort and a holder, and iron enough for a main; the consumer coal and
    // no lamp.
    set(&mut sim, works, retort, 1.0);
    set(&mut sim, works, holder, 1.0);
    set(&mut sim, works, iron, 5_000.0);
    set(&mut sim, consumer, coal, 1_000.0);
    set(&mut sim, consumer, lamp, 0.0);
    let reckon = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.main_reckonings_for_tests(ctx, works))
    };
    // Not knowing gas making, it weighs no main, and none is begun.
    assert!(reckon(&mut sim).is_empty());
    sim.with_ctx_for_tests(|pop, ctx| pop.review_main_for_tests(ctx, works));
    assert!(sim.land().gas.mains.is_empty());
    // Knowing it, the main to the consumer's home is reckoned: its home along it would repay
    // its evenings' gain, against its laying.
    teach(&mut sim, works, "core:technique/gas_making");
    let r = reckon(&mut sim)
        .into_iter()
        .find(|r| r.to == to)
        .expect("a main to the consumer reckoned");
    assert!(r.homes >= 1 && r.worth_h_year > 0.0, "{r:?}");
    assert!(
        (r.cost_h - r.length_m * 3.0).abs() < 1e-6,
        "its pipe in hand, the cost is its laying: {r:?}"
    );
    assert!(r.worth_h_year * 50.0 > r.cost_h, "{r:?}");
    // At its review it begins the best, marked out with what it reckoned.
    let best = reckon(&mut sim).into_iter().next().expect("a best");
    sim.with_ctx_for_tests(|pop, ctx| pop.review_main_for_tests(ctx, works));
    let m = sim.land().gas.mains[0].clone();
    assert_eq!(m.works, works);
    assert_eq!(m.cells.last(), Some(&best.to));
    assert!((f64::from(m.worth_h) - best.worth_h_year).abs() < 1e-3);
    assert!(m.laid_m == 0.0 && !m.whole());
    // A second review begins nothing while it is being laid.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_main_for_tests(ctx, works));
    assert_eq!(sim.land().gas.mains.len(), 1);
    // Left to the clock, its people lay it as way work, a metre of pipe at a time.
    for _ in 0..6 {
        sim.advance_minutes(1_440).expect("advances");
    }
    let laid = sim.land().gas.mains[0].laid_m;
    assert!(laid > 0.0, "{laid}");
    let left = sim.people().household(works).expect("works").stores[iron];
    assert!(
        (5_000.0 - left - f64::from(laid) * 25.0).abs() < 1e-2,
        "{left} {laid}"
    );
    saves_alike(&mut sim);
}

/// The world of the street lamps' scenes: one whose first proposal at its review, with a taking
/// unseen in the dark and lamps known, is streets lit (on generator 2's seed 3 it is a watch, an
/// answer to the same taking, at every review of the day).
const LAMPS_SEED: u64 = 8;

#[test]
fn a_taking_unseen_in_the_dark_puts_streets_lit_by_a_lamplighter_before_the_gathering() {
    use civ_agents::crime::{Incident, KnownAmount, Outcome};
    use civ_agents::polity::{IssueKind, LawStatus, PolicyKind};
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world_of(LAMPS_SEED);
    // The settlement's polity is founded at its first midnight.
    sim.advance_minutes(24 * 60).expect("advances");
    let (victim, _) = adult(&sim);
    let settlement = sim
        .people()
        .household(victim)
        .and_then(|x| x.settlement)
        .expect("a settlement");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.holds(Some(settlement)))
        .expect("its polity");
    // A way kept by nobody passing beside each home of the settlement, a cell east of it.
    let map = sim.map().clone();
    let mut beside: Vec<u32> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|(_, x)| civ_agents::population::cell_of(&map, x.home) as u32 + 1)
        .collect();
    beside.sort_unstable();
    beside.dedup();
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: beside.clone(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let issue =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.dark_takings_for_tests(ctx, pi));
    // Nothing taken: no issue.
    assert!(!issue(&mut sim));
    // Grain taken from the victim's store at one in the morning, nobody seeing who took it, and
    // the loss found.
    let (taker, _) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, x)| (x.id != victim).then(|| (x.members[0], x.id)))
        .expect("another household");
    let night = civ_core::SimTime::from_minutes(today * 1440 + 60);
    let home = sim.people().household(victim).expect("victim").home;
    let taker_household = sim.people().person(taker).expect("taker").household;
    {
        let order = &mut sim.people_mut_for_tests().order;
        let id = order.incidents.len() as u32 + 1;
        order.incidents.push(Incident {
            id,
            at: night,
            actor: taker,
            actor_household: taker_household,
            target: victim,
            place: home,
            outcome: Outcome::Taken,
            goods: Vec::new(),
            kcal: 2_000.0,
            seen_by: Vec::new(),
            noticed: true,
            food_days: f32::NAN,
            richer: f32::NAN,
            across: None,
        });
        order.amounts.push(KnownAmount {
            household: victim,
            incident: id,
            kcal: 2_000.0,
            lost: true,
            day: today,
        });
    }
    // Nobody of the settlement knows how to make a light: still no issue. Taught lamps, there is.
    let knows = sim.people().households.iter().any(|(_, x)| {
        x.settlement == Some(settlement) && {
            let t = sim
                .rules()
                .catalog
                .techniques
                .iter()
                .position(|t| t.id == "core:technique/lamps")
                .expect("lamps");
            x.members
                .iter()
                .any(|&m| sim.people().person(m).is_some_and(|p| p.knows(t)))
        }
    });
    if !knows {
        assert!(!issue(&mut sim), "nobody knows how to make a light");
    }
    teach(&mut sim, victim, "core:technique/lamps");
    assert!(issue(&mut sim));
    // Its lamps would stand beside its homes, on the way.
    let sites = sim.with_ctx_for_tests(|pop, ctx| pop.street_lamp_sites_for_tests(ctx, pi));
    assert!(
        !sites.is_empty() && sites.iter().all(|c| beside.contains(c)),
        "{sites:?}"
    );
    // Someone proposes that a lamplighter light the streets, against takings in the dark.
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..24 {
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
            Some(l) if l.kind == PolicyKind::LightStreets => {
                proposed = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("streets lit proposed");
    assert_eq!(law.issue, IssueKind::DarkTakings);
    let lamplighter = law.holder.expect("a lamplighter named");
    // Passed, the polity sets its lamps beside the homes at once, unlit, and the one named holds
    // the office.
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p.laws.iter_mut().find(|l| l.id == law.id).expect("the law");
        l.status = LawStatus::InForce;
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_street_lamps_for_tests(ctx, pi, law.id));
    let lamps = sim.land().gas.lamps.clone();
    assert_eq!(lamps.iter().map(|l| l.cell).collect::<Vec<_>>(), sites);
    let polity = sim.people().polities[pi].id;
    assert!(
        lamps
            .iter()
            .all(|l| l.polity == polity && l.law == law.id && l.lit_until == -1)
    );
    assert_eq!(
        sim.people().polities[pi].lamplighter().map(|(h, _)| h),
        Some(lamplighter)
    );
    // Its lamps stand where it would set them, so no more are wanted.
    let again = sim.with_ctx_for_tests(|pop, ctx| pop.street_lamp_sites_for_tests(ctx, pi));
    assert!(again.is_empty(), "{again:?}");
    saves_alike(&mut sim);
}

/// A world whose polity has passed a law to light the streets: a way kept by nobody passing a
/// cell east of each home, a taking unseen in the dark, lamps known, the law proposed, passed and
/// its lamps set. Its polity's index, the law, the lamplighter and their household.
fn streets_lit_by_law(sim: &mut Sim) -> (usize, PermanentId, PermanentId, PermanentId) {
    use civ_agents::crime::{Incident, KnownAmount, Outcome};
    use civ_agents::polity::{LawStatus, PolicyKind};
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    sim.advance_minutes(24 * 60).expect("advances");
    let (victim, _) = adult(sim);
    let settlement = sim
        .people()
        .household(victim)
        .and_then(|x| x.settlement)
        .expect("a settlement");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.holds(Some(settlement)))
        .expect("its polity");
    let map = sim.map().clone();
    let mut beside: Vec<u32> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|(_, x)| civ_agents::population::cell_of(&map, x.home) as u32 + 1)
        .collect();
    beside.sort_unstable();
    beside.dedup();
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: beside,
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let taker = sim
        .people()
        .households
        .iter()
        .find_map(|(_, x)| (x.id != victim).then(|| x.members[0]))
        .expect("another household");
    let taker_household = sim.people().person(taker).expect("taker").household;
    let home = sim.people().household(victim).expect("victim").home;
    {
        let order = &mut sim.people_mut_for_tests().order;
        let id = order.incidents.len() as u32 + 1;
        order.incidents.push(Incident {
            id,
            at: civ_core::SimTime::from_minutes(today * 1440 + 60),
            actor: taker,
            actor_household: taker_household,
            target: victim,
            place: home,
            outcome: Outcome::Taken,
            goods: Vec::new(),
            kcal: 2_000.0,
            seen_by: Vec::new(),
            noticed: true,
            food_days: f32::NAN,
            richer: f32::NAN,
            across: None,
        });
        order.amounts.push(KnownAmount {
            household: victim,
            incident: id,
            kcal: 2_000.0,
            lost: true,
            day: today,
        });
    }
    teach(sim, victim, "core:technique/lamps");
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..24 {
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
            Some(l) if l.kind == PolicyKind::LightStreets => {
                proposed = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("streets lit proposed");
    let lamplighter = law.holder.expect("a lamplighter named");
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p.laws.iter_mut().find(|l| l.id == law.id).expect("the law");
        l.status = LawStatus::InForce;
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_street_lamps_for_tests(ctx, pi, law.id));
    let household = sim
        .people()
        .person(lamplighter)
        .expect("lamplighter")
        .household;
    (pi, law.id, lamplighter, household)
}

#[test]
fn the_lamplighter_lights_the_street_lamps_after_dark_and_where_they_burn_takers_are_seen() {
    let mut sim = world_of(LAMPS_SEED);
    let (pi, law, lamplighter, household) = streets_lit_by_law(&mut sim);
    let tallow = index(&sim, "core:good/tallow");
    let map = sim.map().clone();
    let lamps = sim.land().gas.lamps.clone();
    assert!(!lamps.is_empty());
    let facts = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.light_facts_for_tests(ctx, lamplighter, household))
    };
    // By day there is no round to walk.
    let minute = sim.now().minutes().rem_euclid(1440);
    sim.advance_minutes((12 * 60 - minute).rem_euclid(1440))
        .expect("advances");
    assert!(facts(&mut sim).is_none(), "no round by day");
    // After dark, with no tallow in the polity's store or the lamplighter's household, none
    // either: no lamp could burn the night.
    let at = to_dusk(&sim, 30);
    sim.advance_minutes(at).expect("advances");
    set(&mut sim, household, tallow, 0.0);
    sim.people_mut_for_tests().polities[pi]
        .stores
        .resize(tallow + 1, 0.0);
    sim.people_mut_for_tests().polities[pi].stores[tallow] = 0.0;
    assert!(facts(&mut sim).is_none(), "no fuel, no round");
    // With tallow at home, the round passes every unlit lamp of the law.
    set(&mut sim, household, tallow, 5.0);
    let round = facts(&mut sim).expect("a round");
    assert_eq!(round.stops.len(), lamps.len());
    // Standing at the first lamp, the lamplighter lights it until dawn from the household's
    // tallow, a fat lamp's 0.008 kg an hour.
    let first = civ_agents::population::cell_centre(&map, lamps[0].cell as usize);
    sim.with_ctx_for_tests(|pop, ctx| pop.light_lamp_for_tests(ctx, lamplighter, first));
    let lit = sim.land().gas.lamps[0].clone();
    let now = sim.now().minutes();
    let doy = civ_land::day_of_year(sim.now().day_index() + 1);
    let (rise, _) = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    assert_eq!(lit.lit_until, (sim.now().day_index() + 1) * 1440 + rise);
    let hours = (lit.lit_until - now) as f64 / 60.0;
    let left = sim.people().household(household).expect("household").stores[tallow];
    assert!((5.0 - left - 0.008 * hours).abs() < 1e-6, "{left}");
    assert!(sim.people().order.lamp_first_lit.is_some());
    // The polity's store pays first where it holds tallow.
    if lamps.len() > 1 {
        sim.people_mut_for_tests().polities[pi].stores[tallow] = 1.0;
        let second = civ_agents::population::cell_centre(&map, lamps[1].cell as usize);
        sim.with_ctx_for_tests(|pop, ctx| pop.light_lamp_for_tests(ctx, lamplighter, second));
        assert!(sim.land().gas.lamps[1].lit_until > now);
        assert!(sim.people().polities[pi].stores[tallow] < 1.0);
        assert!(
            (sim.people().household(household).expect("household").stores[tallow] - left).abs()
                < 1e-9
        );
    }
    // Where a lamp burns, those about see a taker as by day; far from any light, only at dark
    // sight.
    let crime = sim.rules().people.crime.clone();
    let sight = |sim: &mut Sim, at: (f32, f32)| {
        sim.with_ctx_for_tests(|pop, ctx| pop.sight_at_for_tests(ctx, at))
    };
    assert_eq!(f64::from(sight(&mut sim, first)), crime.sight_m);
    let far = (first.0 + 2_000.0, first.1 + 2_000.0);
    assert_eq!(
        f64::from(sight(&mut sim, far)),
        crime.dark_sight_m.min(crime.sight_m)
    );
    // Left to the clock with every lamp out, the lamplighter walks the round at the next dusk
    // and lights them.
    for l in &mut sim.land_mut_for_tests().gas.lamps {
        l.lit_until = -1;
    }
    set(&mut sim, household, tallow, 50.0);
    let at = to_dusk(&sim, 180);
    sim.advance_minutes(at).expect("advances");
    let now = sim.now().minutes();
    let burning = sim
        .land()
        .gas
        .lamps
        .iter()
        .filter(|l| l.law == law && l.lit_until > now)
        .count();
    assert!(burning > 0, "the lamplighter lit them by choice");
    saves_alike(&mut sim);
}

/// A main as seen: buildings connected, lit now, share laid and words.
type MainSeen = (u32, u32, f32, String);

/// The ways layer's mains and street lamps as the observer reads them (wire 1.103): each main's
/// buildings connected, those lit now and its words; each lamp's burning and words.
fn gas_seen(sim: &Sim) -> (u64, Vec<MainSeen>, Vec<(bool, String)>) {
    let bytes = civ_sim::frames::ways::ways_response(sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let ways = response.body_as_ways().expect("ways");
    let mains = ways
        .mains()
        .expect("mains")
        .iter()
        .map(|m| {
            (
                m.homes(),
                m.lit(),
                m.laid(),
                m.words().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    let lamps = ways
        .lamps()
        .expect("lamps")
        .iter()
        .map(|l| (l.lit(), l.words().unwrap_or_default().to_owned()))
        .collect();
    (ways.rev(), mains, lamps)
}

/// Building `id`'s gas in words as the observer reads them (wire 1.103).
fn gas_words_seen(sim: &Sim, id: PermanentId) -> String {
    let bytes = civ_sim::frames::buildings::buildings_response(sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    response
        .body_as_buildings()
        .expect("buildings")
        .buildings()
        .expect("a list")
        .iter()
        .find(|b| b.id() == id.get())
        .expect("the building")
        .gas()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn the_observer_sees_mains_street_lamps_and_each_buildings_gas_in_words() {
    use civ_land::gas::{Connection, Main, StreetLamp};
    let mut sim = world();
    let at = to_dusk(&sim, 30);
    sim.advance_minutes(at).expect("advances");
    // The works and a home: the first buildings of two households.
    let mut firsts: Vec<(PermanentId, PermanentId)> = Vec::new();
    for b in &sim.land().buildings {
        if !firsts.iter().any(|&(_, h)| h == b.household) {
            firsts.push((b.id, b.household));
        }
    }
    let [(works_at, works), (home, consumer), ..] = firsts[..] else {
        panic!("two households with buildings");
    };
    let (gas, holder, retort, coal) = (
        index(&sim, "core:good/coal_gas"),
        index(&sim, "core:good/gas_holder"),
        index(&sim, "core:good/gas_retort"),
        index(&sim, "core:good/coal"),
    );
    // Nothing of gas yet: no words, and the ways layer lists none.
    assert_eq!(gas_words_seen(&sim, home), "");
    assert_eq!(gas_words_seen(&sim, works_at), "");
    set(&mut sim, works, holder, 1.0);
    set(&mut sim, works, retort, 1.0);
    set(&mut sim, works, gas, 100.0);
    set(&mut sim, consumer, coal, 1_000.0);
    let words = gas_words_seen(&sim, works_at);
    assert!(
        words.starts_with("Gasworks: a gas retort and a gas holder with 100 kg of coal gas of"),
        "{words}"
    );
    let main = PermanentId::from_raw(990_101).expect("id");
    let width = sim.map().width;
    {
        let land = sim.land_mut_for_tests();
        land.gas.mains.push(Main {
            id: main,
            works,
            cells: vec![width * 10 + 10, width * 10 + 11, width * 10 + 12],
            capacity_kg_h: 1.0,
            broken: false,
            length_m: 60.0,
            laid_m: 30.0,
            worth_h: 0.0,
        });
        land.gas
            .connections
            .push(Connection::new(home, consumer, main, 2));
    }
    // Half laid: the main in words by its share, the home waiting for it.
    let (rev_half, mains, lamps) = gas_seen(&sim);
    assert!(rev_half != 0);
    assert!(lamps.is_empty());
    let (homes, lit, laid, words) = &mains[0];
    assert_eq!((*homes, *lit), (1, 0));
    assert!((laid - 0.5).abs() < 1e-6);
    assert!(words.starts_with("Gas main of 60 m from ") && words.ends_with(", 50% laid."));
    let words = gas_words_seen(&sim, home);
    assert!(
        words.starts_with("Gas: 2 burners on ")
            && words.ends_with("'s main; waiting for the main to be laid"),
        "{words}"
    );
    // Laid whole and its evening come: lit until four hours on, the main showing it.
    sim.land_mut_for_tests().gas.mains[0].laid_m = 60.0;
    let rev_whole = gas_seen(&sim).0;
    assert_ne!(rev_whole, rev_half);
    assert!(gas_words_seen(&sim, home).ends_with("; not yet lit"));
    sim.with_ctx_for_tests(|pop, ctx| pop.gas_evening_for_tests(ctx));
    let (rev_lit, mains, _) = gas_seen(&sim);
    assert_ne!(rev_lit, rev_whole);
    let (homes, lit, laid, words) = &mains[0];
    assert_eq!((*homes, *lit, *laid), (1, 1, 1.0));
    assert!(
        words.ends_with(
            ", laid, carrying up to 1.0 kg of coal gas an hour; 1 home connected, 1 lit now."
        ),
        "{words}"
    );
    let until = sim.land().gas.connections[0].lit_until;
    let clock = format!("{:02}:{:02}", until % 1_440 / 60, until % 1_440 % 60);
    assert!(
        gas_words_seen(&sim, home).ends_with(&format!("; lit until {clock}")),
        "{}",
        gas_words_seen(&sim, home)
    );
    assert!(
        gas_words_seen(&sim, works_at).ends_with("; feeds 1 main, 1 home connected"),
        "{}",
        gas_words_seen(&sim, works_at)
    );
    // Someone of the home, awake or asleep, has their light in words by the gas.
    let member = sim.people().household(consumer).expect("home").members[0];
    let light = civ_sim::frames::people::light_words(&sim, member);
    assert!(
        light == "Working by gaslight at home"
            || light == format!("Their home is lit by gas until {clock}"),
        "{light}"
    );
    // Each way it is left dark reads by its cause.
    sim.land_mut_for_tests().gas.mains[0].capacity_kg_h = 0.1;
    sim.with_ctx_for_tests(|pop, ctx| pop.gas_evening_for_tests(ctx));
    assert!(
        gas_words_seen(&sim, home)
            .ends_with("; not lit on its last evening: the main could not carry its burners")
    );
    assert_eq!(gas_seen(&sim).1[0].1, 0, "none lit now");
    sim.land_mut_for_tests().gas.connections[0].cut_off = true;
    assert!(gas_words_seen(&sim, home).ends_with("; cut off: its account went unpaid"));
    // A street lamp of a polity's, burning and then out.
    let polity = PermanentId::from_raw(990_102).expect("id");
    let now = sim.now().minutes();
    sim.land_mut_for_tests().gas.lamps.push(StreetLamp {
        cell: width * 10 + 11,
        polity,
        law: polity,
        lit_until: now + 60,
    });
    let (rev_lamp, _, lamps) = gas_seen(&sim);
    assert!(lamps[0].0);
    assert!(
        lamps[0].1.starts_with("Street lamp of ") && lamps[0].1.contains("; burning until "),
        "{}",
        lamps[0].1
    );
    sim.land_mut_for_tests().gas.lamps[0].lit_until = now;
    let (rev_dark, _, lamps) = gas_seen(&sim);
    assert_ne!(rev_dark, rev_lamp);
    assert!(!lamps[0].0 && lamps[0].1.ends_with("; dark now."));
}
