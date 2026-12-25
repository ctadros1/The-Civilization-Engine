//! The map's answer about its buildings (live-scale slice L09a): what each building is looked up in
//! is gathered once for the answer, and every byte is as it was when each building read the whole
//! of each list for itself.
use civ_agents::build::{self, Shape};
use civ_agents::fire::{Fire, Kindled};
use civ_agents::firm::{Exit, Firm};
use civ_agents::knowledge::Record;
use civ_agents::letting::Let;
use civ_content::ContentRegistry;
use civ_core::{PermanentId, SimTime};
use civ_grammar::{GroupKind, Stage};
use civ_land::{Building, GroupState, Plot};
use civ_schema::{flatbuffers, wire};
use civ_sim::frames::buildings;
use civ_sim::{NewWorld, Sim};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::{path::Path, sync::OnceLock};

const DAY: i64 = 1440;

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

fn village() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Oldbury".to_owned(),
            seed: 5,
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
    .expect("generates");
    sim.advance_minutes(DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

/// A building of `program` and `shape` for household `h` at `at`, through `stage`.
fn put(
    sim: &mut Sim,
    h: PermanentId,
    program: &str,
    shape: Shape,
    at: (f32, f32),
    stage: usize,
) -> PermanentId {
    let catalog = &content().catalog;
    let def = &catalog.buildings[catalog.building_index(program).expect(program)];
    let spec = build::design_shape(def, &catalog.goods, shape, at, None).expect("a design");
    sim.place_building_for_tests(h, spec, stage as u8)
        .expect("placed")
}

/// Changes building `id`.
fn alter(sim: &mut Sim, id: PermanentId, f: impl FnOnce(&mut Building)) {
    let land = sim.land_mut_for_tests();
    let b = land.buildings.iter_mut().find(|b| b.id == id);
    f(b.expect("the building"));
}

fn building(sim: &Sim, id: PermanentId) -> &Building {
    sim.land().building(id).expect("the building")
}

/// A fire of `building` from `from` minutes ago to `to` minutes ago, burning still for none, put
/// at the end of the fires.
fn burned(sim: &mut Sim, building: PermanentId, from: i64, to: Option<i64>) -> u32 {
    let ago = |m: i64| SimTime::from_minutes(sim.now().minutes() - m);
    let (began, ended) = (ago(from), to.map(ago));
    let household = sim.land().building(building).expect("it").household;
    let id = sim.people().fires.list.len() as u32 + 1;
    sim.people_mut_for_tests().fires.list.push(Fire {
        id,
        building,
        household,
        settlement: None,
        at: (0.0, 0.0),
        began,
        kindled: Kindled::Observer { influence: 1 },
        episode: None,
        ended,
        goods_kg: 0.0,
        deaths: Vec::new(),
    });
    id
}

/// The village this file looks at, and what stands in it.
struct Old {
    sim: Sim,
    /// Four huts a metre and a half apart: the first two burnt, the second twice, and the third
    /// burnt once and alight now.
    row: [PermanentId; 4],
    /// The second hut's last fire, and the third's.
    last: [u32; 2],
    /// A hut far from every other, begun as the row was under a law that keeps buildings apart.
    far: PermanentId,
    /// A hut begun and no more.
    begun: PermanentId,
    /// The workshops of an open firm and of a closed one, of one household.
    shops: [PermanentId; 2],
    /// A longhouse with floor let to two households.
    long: PermanentId,
}

/// A village with everything a building is looked up in: fires, one building's twice over with
/// another's between; a least-gap law; firms, one of them closed; lets; records; gas and current;
/// refuse rounds and a road line; and styles followed from one building to another.
fn old() -> Old {
    let mut sim = village();
    let now = sim.now();
    let mut owners: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    owners.sort_unstable();
    assert!(owners.len() >= 5, "{} households", owners.len());
    let first = sim.people().household(owners[0]).expect("a household");
    let (home, adult) = (first.home, first.members[0]);
    let settlement = first.settlement.expect("settled");
    // The law first: a building keeps only what was in force when it was begun.
    let polities = &sim.people().polities;
    let pi = polities.iter().position(|p| p.settlement == settlement);
    let pi = pi.expect("a polity");
    let mut policies = content().catalog.policies.iter();
    let gap = policies.position(|d| d.id == "core:policy/works_wrought_spacing");
    let gap = gap.expect("the gap law") as u16;
    sim.with_ctx_for_tests(|pop, ctx| pop.enact_rule_for_tests(ctx, pi, gap, adult));
    let hut = |sim: &mut Sim, h: PermanentId, at: (f32, f32), stage: usize| {
        let round = Shape::Round { radius: 310 };
        put(sim, h, "core:building/hut", round, at, stage)
    };
    let done = Stage::ALL.len();
    let probe = hut(&mut sim, owners[0], (home.0 + 20.0, home.1 + 60.0), done);
    let plot = building(&sim, probe).plot;
    let step = sim.land().plot(plot).expect("its plot").rect.w as f32 / 100.0 + 1.5;
    let row = [0_usize, 1, 2, 3].map(|k| match k {
        0 => probe,
        _ => {
            let at = (home.0 + 20.0 + k as f32 * step, home.1 + 60.0);
            hut(&mut sim, owners[k], at, done)
        }
    });
    let far = hut(&mut sim, owners[4], (home.0 + 20.0, home.1 + 260.0), done);
    let begun = hut(&mut sim, owners[1], (home.0 + 20.0, home.1 + 100.0), 0);
    let shop = Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts: 1,
    };
    let shops = [130.0, 155.0].map(|south| {
        let at = (home.0 + 20.0, home.1 + south);
        put(
            &mut sim,
            owners[0],
            "core:building/workshop",
            shop,
            at,
            done,
        )
    });
    let long = Shape::Bays {
        bays: 8,
        storeys: 2,
        lofts: 0,
    };
    let at = (home.0 + 20.0, home.1 + 200.0);
    let long = put(
        &mut sim,
        owners[3],
        "core:building/longhouse",
        long,
        at,
        done,
    );

    // Fires, one building's told apart from another's and both of the second hut's its own.
    burned(&mut sim, row[0], 700, Some(640));
    burned(&mut sim, row[1], 600, Some(540));
    burned(&mut sim, row[2], 500, Some(440));
    let twice = burned(&mut sim, row[1], 400, Some(340));
    let alight = burned(&mut sim, row[2], 5, None);
    alter(&mut sim, row[1], |b| {
        for c in &mut b.condition {
            c.repaired = SimTime::from_minutes(now.minutes() - 800);
            if GroupKind::of_group(c.group) == Some(GroupKind::Covering) {
                (c.loss, c.state) = (1.0, GroupState::Failed);
            }
        }
    });
    let loss = charred_by_both(&sim, row[1]);
    alter(&mut sim, row[1], |b| {
        for c in &mut b.condition {
            if GroupKind::of_group(c.group) == Some(GroupKind::Posts) {
                (c.loss, c.state) = (loss, GroupState::Symptom);
            }
        }
    });

    // Three firms of the first household: one at work in a workshop, one closed whose workshop
    // stands, one with none.
    let goods = content().catalog.goods.len();
    let lines = ["core:good/sickle", "core:good/pot", "core:good/sickle"];
    let ids = [(); 3].map(|()| sim.allocate_id_for_tests());
    for (k, (&id, line)) in ids.iter().zip(lines).enumerate() {
        let line = good(line) as u16;
        let mut firm = Firm::new(id, owners[0], adult, Some(settlement), line, goods, now);
        if k == 1 {
            firm.closed = Some((now, Exit::Idle));
        }
        sim.people_mut_for_tests().firms.push(firm);
    }
    for (shop, id) in shops.into_iter().zip(ids) {
        alter(&mut sim, shop, |b| b.firm = Some(id));
    }

    // Lets and records, a building's own mixed among others'.
    let lets = [(1_usize, long, 9.0), (4, row[0], 5.0), (2, long, 12.0)];
    for (lodger, building, floor_m2) in lets {
        let landlord = sim.land().building(building).expect("it").household;
        sim.people_mut_for_tests().letting.lets.push(Let {
            landlord,
            lodger: owners[lodger],
            building,
            floor_m2,
            good: 0,
            rent_kg: 1.0,
            begun: 0,
            due: 30,
            next_review: 60,
            unpaid: 0,
            own_home: home,
        });
    }
    for (technique, building) in [
        (0, Some(row[3])),
        (1, None),
        (1, Some(row[0])),
        (2, Some(row[3])),
    ] {
        let id = sim.allocate_id_for_tests();
        sim.people_mut_for_tests().writings.push(Record {
            id,
            technique,
            holder: owners[3],
            maker: adult,
            made: 0,
            building,
        });
    }

    // Gas and current, two households' lines and mains, and a gasworks.
    let holder = good("core:good/gas_holder");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == owners[2] {
            x.stores[holder] = 1.0;
        }
    }
    let ids = [(); 4].map(|()| sim.allocate_id_for_tests());
    let land = sim.land_mut_for_tests();
    for (id, works) in [(ids[0], owners[4]), (ids[1], owners[2])] {
        land.gas.mains.push(civ_land::gas::Main {
            id,
            works,
            cells: vec![1, 2, 3],
            capacity_kg_h: 1.0,
            broken: false,
            length_m: 60.0,
            laid_m: 60.0,
            worth_h: 0.0,
        });
    }
    for (id, station) in [(ids[2], owners[4]), (ids[3], owners[2])] {
        land.wires.lines.push(civ_land::wire::Line {
            id,
            station,
            parent: None,
            cells: vec![1, 2, 3],
            rating_kw: 5.0,
            length_m: 60.0,
            laid_m: 30.0,
            broken: false,
            worth_h: 0.0,
        });
    }
    for (k, h) in [(3_usize, owners[3]), (0, owners[0])] {
        let connection = civ_land::gas::Connection::new(row[k], h, ids[1], k as u8 + 1);
        land.gas.connections.push(connection);
        land.wires.hookups.push(civ_land::wire::Hookup {
            building: row[k],
            household: h,
            line: ids[3],
            ask_kw: 0.2,
            cut_off: false,
            lit_until: -1,
            cause: civ_land::wire::Cause::Served,
            asked: 0b111,
            served: 0b101,
        });
    }

    // Refuse rounds and a road line, told at their households' first buildings.
    let ids = [(); 6].map(|()| sim.allocate_id_for_tests());
    for (k, operator) in [owners[1], owners[0], owners[1]].into_iter().enumerate() {
        let rounds = &mut sim.people_mut_for_tests().polities[pi].rounds;
        rounds.push(civ_agents::polity::RefuseRound {
            id: ids[k],
            operator,
            cart: ids[4],
            tip: ids[5],
            law: None,
            homes: owners[..=k].to_vec(),
            every_days: 7,
            fee_kcal: 100.0,
            since: 0,
            last_run: -1,
            next: 0,
            runs: Vec::new(),
        });
    }
    let roads = &mut sim.land_mut_for_tests().runs.roads;
    roads.push(civ_land::trains::RoadLine {
        id: ids[3],
        operator: owners[4],
        cart: ids[4],
        market: settlement,
        cells: vec![1, 2, 3],
        minutes: vec![0.0, 1.0, 2.0],
        runs_a_day: 1,
        fare_kcal: 10.0,
        riders: 4,
        since: 0,
        last_run: -1,
    });

    // The far hut's style came from the second of the row, and that one's from the first, which
    // was begun in another place.
    let elsewhere = sim.allocate_id_for_tests();
    alter(&mut sim, row[0], |b| b.settlement = Some(elsewhere));
    alter(&mut sim, row[1], |b| b.style_from = Some(row[0]));
    alter(&mut sim, far, |b| b.style_from = Some(row[1]));
    Old {
        sim,
        row,
        last: [twice, alight],
        far,
        begun,
        shops,
        long,
    }
}

/// A loss on the posts of hut `id` that both its fires explain, and its last one alone does not:
/// posts show char where what a fire took is at least half of what they lost.
fn charred_by_both(sim: &Sim, id: PermanentId) -> f32 {
    let catalog = &content().catalog;
    let mut b = building(sim, id).clone();
    for c in &mut b.condition {
        c.loss = 1.0;
    }
    let program = catalog.building_index(&b.spec.program).expect("a hut");
    let def = &catalog.buildings[program];
    let e = civ_grammar::expand(&b.spec, &def.rules).expect("expands");
    let share = |fires: &[Fire]| {
        let p = &sim.rules().people.fire;
        civ_agents::fire::charred_groups(fires, &catalog.goods, def, &b, &e, p, sim.now())
            .into_iter()
            .find(|&(g, _)| GroupKind::of_group(g) == Some(GroupKind::Posts))
            .map(|(_, share)| share)
            .expect("charred posts")
    };
    let all: Vec<Fire> = sim.people().fires.list.clone();
    let own = all.iter().rfind(|f| f.building == id).expect("its last");
    let (one, both) = (share(std::slice::from_ref(own)), share(&all[..]));
    let loss = (2.0 * one + (2.0 * both).min(1.0)) / 2.0;
    assert!(
        2.0 * one < loss && loss < 2.0 * both,
        "{one} by one fire, {both} by both"
    );
    loss
}

/// The answer decoded, each building's row given to `f`.
fn each(bytes: &[u8], mut f: impl FnMut(PermanentId, wire::BuildingInfo<'_>)) {
    let response = flatbuffers::root::<wire::Response>(bytes).expect("a response");
    let list = response.body_as_buildings().expect("buildings").buildings();
    for i in list.expect("a list").iter() {
        f(PermanentId::from_raw(i.id()).expect("an id"), i);
    }
}

#[test]
fn an_old_villages_answer_says_what_each_building_is_looked_up_in() {
    let old = old();
    let sim = &old.sim;
    let bytes = buildings::buildings_response(sim);
    // To set beside the same line from a build of before the gather.
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    println!(
        "the answer: {} bytes, {:016x}",
        bytes.len(),
        hasher.finish()
    );
    let mut rows = 0;
    each(&bytes, |id, i| {
        rows += 1;
        let b = building(sim, id);
        // As the building alone is asked, its lets and records looked for among all.
        assert_eq!(i.status(), Some(buildings::status(sim, b).as_str()));
        let records = buildings::records_words(sim, b);
        assert_eq!(i.records().unwrap_or_default(), records);
        let (fire, words) = (i.fire(), i.fire_words().unwrap_or_default());
        let symptoms = i.symptoms().unwrap_or_default();
        let style = i.style().unwrap_or_default();
        let apart = style.contains("it stands apart, keeping");
        if id == old.row[0] {
            assert!(!apart, "{style}");
            assert!(records.starts_with("Records: ") && !records.contains(';'));
            assert!(i.gas().unwrap_or_default().contains("Gas: 1 burner on "));
        } else if id == old.row[1] {
            // Its last fire is told, and the char on its posts is both fires'.
            assert_eq!((fire, i.fire_id()), (3, old.last[0]), "{words}");
            assert!(words.starts_with("burnt out at "), "{words}");
            assert!(symptoms.contains("char on the posts"), "{symptoms}");
        } else if id == old.row[2] {
            assert_eq!((fire, i.fire_id()), (2, old.last[1]), "{words}");
            assert!(words.starts_with("fully involved since "), "{words}");
        } else if id == old.row[3] {
            assert!(!apart, "{style}");
            assert!(records.contains("; "), "{records}");
            assert!(i.gas().unwrap_or_default().contains("Gas: 4 burners on "));
            let current = i.wire().unwrap_or_default();
            assert!(current.contains("served 2 of 3 evenings"), "{current}");
        } else if id == old.far {
            assert!(apart, "{style}");
            assert!(style.contains(", which goes back to "), "{style}");
        } else if id == old.begun {
            let status = i.status().unwrap_or_default();
            assert!(status.starts_with("ground marked out"), "{status}");
        } else if id == old.shops[0] {
            let name = i.firm_name().unwrap_or_default();
            assert!(name.ends_with("'s sickle workshop"), "{name}");
        } else if id == old.shops[1] {
            let name = i.firm_name().unwrap_or_default();
            assert!(name.ends_with("'s pot workshop"), "{name}");
        } else if id == old.long {
            let status = i.status().unwrap_or_default();
            assert!(status.starts_with("finished; lets 9 m² to "), "{status}");
            assert!(status.contains("; lets 12 m² to "), "{status}");
        }
    });
    assert_eq!(rows, sim.land().buildings.len());
    let (mut rounds, mut roads, mut works) = (0, 0, 0);
    each(&bytes, |_, i| {
        let road = i.road().unwrap_or_default();
        rounds += road.matches("refuse round calls at").count();
        roads += road.matches("Motor cart runs to ").count();
        works += usize::from(i.gas().unwrap_or_default().contains("Gasworks: "));
    });
    assert_eq!((rounds, roads, works), (3, 1, 1), "each told once");
}

// The finds as they were (what follows needs the gather; what stands above does not).

#[test]
fn every_byte_of_the_answer_is_as_when_each_building_read_the_whole_of_each_list() {
    let old = old();
    let bytes = buildings::buildings_response(&old.sim);
    let read = buildings::buildings_response_by_reading_for_tests(&old.sim);
    assert!(bytes == read, "{} and {} bytes", bytes.len(), read.len());
}

/// Four thousand huts of households of their own, half as many firms and twice as many fires as
/// there are huts: an old town. Run with `cargo test --release -p civ-sim --test scenes --
/// --ignored buildings_answer::an_old_towns_answer --nocapture`.
#[test]
#[ignore = "a measurement, for a release build"]
fn an_old_towns_answer_timed_both_ways() {
    let mut old = old();
    let model = building(&old.sim, old.row[3]).clone();
    let plot = old.sim.land().plot(model.plot).expect("its plot").clone();
    let adult = old.sim.people().people.iter().map(|(_, p)| p.id).min();
    let adult = adult.expect("someone");
    let goods = content().catalog.goods.len();
    for size in [1_000, 4_000] {
        while old.sim.land().buildings.len() < size {
            let n = old.sim.land().buildings.len();
            let [household, plot_id, id, firm] = [(); 4].map(|()| old.sim.allocate_id_for_tests());
            let land = old.sim.land_mut_for_tests();
            land.plots.push(Plot {
                id: plot_id,
                household,
                ..plot.clone()
            });
            land.buildings.push(Building {
                id,
                household,
                plot: plot_id,
                firm: n.is_multiple_of(2).then_some(firm),
                ..model.clone()
            });
            if n.is_multiple_of(2) {
                let now = old.sim.now();
                let firm = Firm::new(firm, household, adult, None, 0, goods, now);
                old.sim.people_mut_for_tests().firms.push(firm);
            }
            for from in [700, 600] {
                burned(&mut old.sim, id, from, Some(from - 60));
            }
        }
        let start = std::time::Instant::now();
        let bytes = buildings::buildings_response(&old.sim);
        let gathered = start.elapsed();
        let start = std::time::Instant::now();
        let read = buildings::buildings_response_by_reading_for_tests(&old.sim);
        println!(
            "{size} buildings: {gathered:?} gathered, {:?} read whole, {} bytes",
            start.elapsed(),
            bytes.len()
        );
        assert!(bytes == read, "{} and {} bytes", bytes.len(), read.len());
    }
}
