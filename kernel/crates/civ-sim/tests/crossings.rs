//! Crossings over water (M5c slice AW, step one): an open crossing's span is walked at its deck's
//! speed, so a river too big to wade is crossed; rot takes its members, and one that can no
//! longer carry its own weight, or someone stepping onto it, gives way, dropping whoever is on it
//! into the water; and no route crosses it once it has. Households build logs where their own
//! wades repay them (step two), and a village where all of them together would (step three).

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::bridge::{margin, size_members};
use civ_agents::fords::Wade;
use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome, PolicyKind};
use civ_agents::{Cause, ChronicleKind, CrossingStep};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::crossings::{Collapse, Crossing, CrossingOwner, CrossingState};
use civ_sim::{NewWorld, Sim, persist};
use civ_world::nav::RouteResult;
use civ_world::{WATER_LAND, WATER_RIVER};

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
            name: "Crossing".to_owned(),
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
        [7; 16],
    )
    .expect("generates")
}

/// A place a log could cross: a cell of a river too big to wade, with dry land on either side
/// of it east and west or north and south, nearest the hearth. Returns the two banks, the water
/// cell and the river's width.
fn site(sim: &Sim) -> ([u32; 2], u32, f32) {
    let map = sim.map();
    let ford = sim.nav().params().ford_max_discharge_m3s;
    let hearth = sim.land().settlements[0].hearth_m;
    let w = map.width;
    let mut best: Option<(f32, [u32; 2], u32, f32)> = None;
    for reach in map
        .reaches
        .iter()
        .filter(|r| f64::from(r.discharge_m3s) > ford)
    {
        for &c in &reach.cells {
            if map.water[c as usize] != WATER_RIVER || c % w == 0 || c % w == w - 1 || c < w {
                continue;
            }
            let land = |x: u32| map.water.get(x as usize) == Some(&WATER_LAND);
            for banks in [[c - 1, c + 1], [c - w, c + w]] {
                if banks.iter().all(|&b| land(b)) {
                    let (x, y) = cell_centre(sim, c);
                    let d = (x - hearth.0).hypot(y - hearth.1);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, banks, c, reach.width_m));
                    }
                }
            }
        }
    }
    let (_, banks, cell, width) = best.expect("a river too big to wade, with banks");
    (banks, cell, width)
}

/// Lays a log crossing at the site, open since today, owned by the first household, with its
/// logs' rot at `loss`.
fn lay(sim: &mut Sim, loss: f32) -> (PermanentId, [u32; 2], u32) {
    let (banks, cell, width) = site(sim);
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("the core content has a log footbridge");
    let def = sim.rules().catalog.bridges[system].clone();
    let timber = sim.rules().catalog.goods[def.good]
        .timber
        .expect("timber strengths");
    let span = width.clamp(def.span_m.0 as f32, def.span_m.1 as f32);
    let d = size_members(&def, &timber, f64::from(span)).expect("a log spans it");
    let id = sim.allocate_id_for_tests();
    let household = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h.id)
        .min()
        .expect("a household");
    let now = sim.now();
    sim.land_mut_for_tests().crossings.list.push(Crossing {
        id,
        system: system as u16,
        banks,
        cells: vec![cell],
        span_m: span,
        members: def.members as u8,
        diameter_cm: d as f32,
        quality: 1.0,
        loss,
        owner: CrossingOwner::Household(household),
        labour_h: 0.0,
        skill_h: 0.0,
        begun: now,
        state: CrossingState::Open {
            since: now.day_index(),
        },
        shares: Vec::new(),
        crew: (0, 0),
    });
    sim.land_mut_for_tests().crossings.changed();
    sim.lay_decks_for_tests();
    (id, banks, cell)
}

/// The route between two cells on the walking grid as it stands, with nobody's trails.
fn route(sim: &Sim, from: u32, to: u32) -> Option<(Vec<u32>, f32)> {
    match sim.nav().route(
        &sim.map().elevation,
        from as usize,
        to as usize,
        &|_| 0.0,
        2_000_000,
    ) {
        RouteResult::Found(r) => {
            let secs = r.seconds.last().copied().unwrap_or(0.0);
            Some((r.cells, secs))
        }
        _ => None,
    }
}

/// The chronicle's crossing entries.
fn crossing_entries(sim: &Sim) -> Vec<(f64, String)> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::Crossing)
        .map(|e| (e.number, e.name.clone()))
        .collect()
}

/// The first person by id, put on bank `from`.
fn walker_at(sim: &mut Sim, from: (f32, f32)) -> PermanentId {
    let walker = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p.id)
        .min()
        .expect("someone");
    let p = sim
        .people_mut_for_tests()
        .people
        .iter_mut()
        .map(|(_, p)| p)
        .find(|p| p.id == walker)
        .expect("alive");
    p.trip = None;
    p.pos = from;
    walker
}

#[test]
fn an_open_crossing_is_walked_over_and_once_it_gives_way_no_route_crosses_it() {
    let mut sim = village(3);
    sim.advance_minutes(DAY).expect("lives");
    let (banks, cell, _) = site(&sim);
    // A river too big to wade: nobody stands in it, and the way round is long or none.
    assert!(!sim.nav().walkable(cell as usize));
    let before = route(&sim, banks[0], banks[1]);
    let (id, banks, cell) = lay(&mut sim, 0.0);
    assert!(sim.nav().walkable(cell as usize));
    let (cells, secs) = route(&sim, banks[0], banks[1]).expect("across the crossing");
    assert!(cells.contains(&cell));
    if let Some((_, around)) = before {
        assert!(secs < around, "across {secs} s, around {around} s");
    }

    // Someone on one bank walks to the other over it: new logs carry them.
    let (from, to) = (cell_centre(&sim, banks[0]), cell_centre(&sim, banks[1]));
    let walker = walker_at(&mut sim, from);
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.walk_for_tests(ctx, walker, to)));
    assert!(sim.land().crossings.list[0].open());

    // Rot past what the logs can bear of their own weight, a minute before midnight, when
    // nobody is setting off over it: at midnight it gives way.
    let to_midnight = DAY - sim.now().minutes().rem_euclid(DAY);
    sim.advance_minutes(to_midnight - 1).expect("lives");
    sim.land_mut_for_tests().crossings.list[0].loss = 0.95;
    sim.advance_minutes(2).expect("lives");
    let c = &sim.land().crossings.list[0];
    assert_eq!(c.id, id);
    assert!(
        matches!(
            c.state,
            CrossingState::Failed {
                why: Collapse::OwnWeight,
                ..
            }
        ),
        "{:?}",
        c.state
    );
    assert!(!sim.nav().walkable(cell as usize), "the river as it was");
    if let Some((cells, _)) = route(&sim, banks[0], banks[1]) {
        assert!(!cells.contains(&cell));
    }
    let entries = crossing_entries(&sim);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].0, f64::from(CrossingStep::Failed as u8));
    assert!(
        entries[0]
            .1
            .contains("could no longer carry their own weight"),
        "{}",
        entries[0].1
    );
    assert!(
        entries[0]
            .1
            .contains("'s household's log footbridge gave way"),
        "{}",
        entries[0].1
    );
    assert!(sim.land().crossings.problems().is_empty());
    saves_and_goes_on_alike(&mut sim, DAY);
}

#[test]
fn a_rotten_crossing_gives_way_under_the_one_who_steps_onto_it() {
    let mut sim = village(3);
    sim.advance_minutes(DAY).expect("lives");
    // Rot that leaves the logs able to carry themselves but not a walker as well.
    let (_, cell, width) = site(&sim);
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("a log footbridge");
    let def = sim.rules().catalog.bridges[system].clone();
    let timber = sim.rules().catalog.goods[def.good].timber.expect("timber");
    let span = f64::from(width.clamp(def.span_m.0 as f32, def.span_m.1 as f32));
    let d = size_members(&def, &timber, span).expect("a log spans it");
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if margin(&def, &timber, span, def.members, d, 1.0, mid, 1) < 1.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let loss = hi + 1e-6;
    assert!(margin(&def, &timber, span, def.members, d, 1.0, loss, 0) >= 1.0);
    let (_, banks, _) = lay(&mut sim, loss as f32);
    let (from, to) = (cell_centre(&sim, banks[0]), cell_centre(&sim, banks[1]));
    let walker = walker_at(&mut sim, from);
    let went = sim.with_ctx_for_tests(|pop, ctx| pop.walk_for_tests(ctx, walker, to));
    assert!(!went, "it gave way under them, and they did not cross");
    let c = &sim.land().crossings.list[0];
    assert!(
        matches!(
            c.state,
            CrossingState::Failed {
                why: Collapse::UnderWalker,
                ..
            }
        ),
        "{:?}",
        c.state
    );
    assert!(!sim.nav().walkable(cell as usize));
    let entries = crossing_entries(&sim);
    let name = sim.people().name_of(walker);
    assert!(
        entries[0]
            .1
            .contains(&format!("{name} fell into the water")),
        "{}",
        entries[0].1
    );
    // They died of the fall, or are where they stepped on.
    let died = sim
        .people()
        .records
        .get(&walker)
        .and_then(|r| r.died)
        .map(|(_, cause)| cause);
    match died {
        Some(cause) => {
            assert_eq!(cause, Cause::Fell);
            assert!(entries[0].1.contains("died"), "{}", entries[0].1);
        }
        None => {
            let p = sim.people().person(walker).expect("alive");
            assert_eq!(p.pos, from);
        }
    }
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// A stream a log could cross as a household would weigh it: a cell of a river narrow enough to
/// wade whose channel is within the log footbridge's spans, with dry land either side of it,
/// nearest the hearth.
fn ford(sim: &Sim) -> u32 {
    let map = sim.map();
    let ford = sim.nav().params().ford_max_discharge_m3s;
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("a log footbridge");
    let span = sim.rules().catalog.bridges[system].span_m;
    let hearth = sim.land().settlements[0].hearth_m;
    let w = map.width;
    let land = |x: u32| map.water.get(x as usize) == Some(&WATER_LAND);
    let mut best: Option<(f32, u32)> = None;
    for reach in map.reaches.iter().filter(|r| {
        f64::from(r.discharge_m3s) <= ford && (span.0..=span.1).contains(&f64::from(r.width_m))
    }) {
        for &c in &reach.cells {
            if map.water[c as usize] != WATER_RIVER || c % w == 0 || c % w == w - 1 || c < w {
                continue;
            }
            if [[c - 1, c + 1], [c - w, c + w]]
                .iter()
                .any(|b| b.iter().all(|&x| land(x)))
            {
                let (x, y) = cell_centre(sim, c);
                let d = (x - hearth.0).hypot(y - hearth.1);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, c));
                }
            }
        }
    }
    let (d, cell) = best.expect("a stream a log could cross");
    assert!(d < 1000.0, "the nearest is {d} m from the hearth");
    cell
}

/// Household `household` remembers its people wading `cell` `wades` times, as of today.
fn remember(sim: &mut Sim, household: PermanentId, cell: u32, wades: f32) {
    let day = sim.now().day_index();
    let list = sim
        .people_mut_for_tests()
        .fords
        .households
        .entry(household)
        .or_default();
    list.retain(|w| w.cell != cell);
    let at = list.partition_point(|w| w.cell < cell);
    list.insert(at, Wade { cell, wades, day });
}

#[test]
fn a_household_that_wades_a_stream_often_builds_a_log_over_it_and_walks_it_once_open() {
    // World 4's hearth has a stream a log could cross within a walk (in eight of the first
    // sixteen river valleys there is none at all).
    let mut sim = village(4);
    sim.advance_minutes(DAY).expect("lives");
    // What households remember wading is river.
    for list in sim.people().fords.households.values() {
        assert!(
            list.iter()
                .all(|w| sim.map().water[w.cell as usize] == WATER_RIVER)
        );
    }
    let cell = ford(&sim);
    assert!(sim.nav().walkable(cell as usize), "waded");
    let household = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .min()
        .expect("a household");
    // Waded a few times: no log is worth its work.
    remember(&mut sim, household, cell, 5.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_crossing_for_tests(ctx, household));
    assert!(sim.land().crossings.list.is_empty());
    // Waded by its people every day, both ways: the walking a log saves over its life is more
    // than the work it takes, so the household begins one.
    remember(&mut sim, household, cell, 1500.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_crossing_for_tests(ctx, household));
    let c = sim.land().crossings.list.first().expect("begun").clone();
    assert_eq!(c.owner, CrossingOwner::Household(household));
    assert_eq!(c.cells, vec![cell]);
    assert!(matches!(c.state, CrossingState::Building { work_h } if work_h == 0.0));
    assert!((40.0..200.0).contains(&c.labour_h), "{}", c.labour_h);
    // A second review begins nothing more while it is being built.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_crossing_for_tests(ctx, household));
    assert_eq!(sim.land().crossings.list.len(), 1);
    // Its people work on it until it opens.
    for _ in 0..120 {
        sim.advance_minutes(DAY).expect("lives");
        if sim.land().crossings.list[0].open() {
            break;
        }
    }
    let c = &sim.land().crossings.list[0];
    assert!(c.open(), "{:?}", c.state);
    assert!(c.quality > 0.0 && c.quality <= 1.0);
    assert!(c.skill_h > 0.0);
    assert_eq!(sim.nav().revision(), sim.land().crossings.revision());
    let entries = crossing_entries(&sim);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].0, f64::from(CrossingStep::Opened as u8));
    assert!(entries[0].1.contains("log footbridge"), "{}", entries[0].1);
    // Walked on its deck now: nobody wades it.
    let (banks, _) = (c.banks, c.cells.clone());
    let route_cells = route(&sim, banks[0], banks[1]).expect("across").0;
    assert!(route_cells.contains(&cell));
    assert!(sim.land().crossings.problems().is_empty());
    saves_and_goes_on_alike(&mut sim, DAY);
}

#[test]
fn a_crossing_the_gathering_asks_for_is_built_by_the_households_shares_of_its_work() {
    // World 4's stream, waded by every household of the village but one some 400 times a year:
    // about two hours of walking a year each, too little for any one household to repay a log's
    // work alone, but more than enough for all of them together.
    let mut sim = village(4);
    sim.advance_minutes(DAY).expect("lives");
    let cell = ford(&sim);
    let settlement = sim.land().settlements[0].id;
    let mut households: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    households.sort_unstable();
    assert!(households.len() >= 3, "{} households", households.len());
    let (dry, wading) = households.split_last().expect("households");
    for &h in wading {
        remember(&mut sim, h, cell, 300.0);
    }
    // No household begins one of its own.
    for &h in &households {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_crossing_for_tests(ctx, h));
    }
    assert!(sim.land().crossings.list.is_empty());
    // The settlement's people could build one there together: a log footbridge.
    let site = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_sites_for_tests(ctx, settlement))
        .into_iter()
        .find(|s| s.cell == cell)
        .expect("a site at the ford");
    assert!((40.0..200.0).contains(&site.labour_h), "{}", site.labour_h);
    // A law to build it would bring each household that wades it more than the one that does
    // not, which would only give its share of the work. In food, what an hour of their work
    // brings, the walking is little either way.
    let gains =
        sim.with_ctx_for_tests(|pop, ctx| pop.crossing_gains_for_tests(ctx, settlement, cell));
    let gain = |h: PermanentId| gains.iter().find(|g| g.0 == h).expect("weighed").1;
    assert!(gain(*dry) < 0.0, "{gains:?}");
    assert!(wading.iter().all(|&h| gain(h) > gain(*dry)), "{gains:?}");
    // The gathering passed it: a law in force, known to every adult, its site recorded; the
    // polity begins the crossing.
    let polity = sim.people().polities[0].id;
    let adults: Vec<PermanentId> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.age_years(sim.now()) >= 16.0)
        .map(|(_, p)| p.id)
        .collect();
    let policy = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|d| d.kind == PolicyKind::BuildCrossing)
        .expect("the template") as u16;
    let id = sim.allocate_id_for_tests();
    let (now, today) = (sim.now(), sim.now().day_index());
    {
        let pop = sim.people_mut_for_tests();
        let p = &mut pop.polities[0];
        p.laws.push(Law {
            id,
            policy,
            kind: PolicyKind::BuildCrossing,
            levy_share: 0.0,
            holder: None,
            relief_days: 0.0,
            sanction: Default::default(),
            hours: (0, 0),
            status: LawStatus::InForce,
            sponsor: adults[0],
            proposed: now,
            issue: IssueKind::Fords,
            meets_day: today,
            decided: Some(now),
            outcome: Some(Outcome::Passed),
            eligible: 0,
            stances: Vec::new(),
            known: adults.iter().map(|&a| (a, today)).collect(),
            compliance: Default::default(),
            watch: Default::default(),
            body: None,
            ends: None,
            agreement: None,
            target: None,
            let_go: Default::default(),
        });
        p.sites.push((id, site));
    }
    let words = sim.people().polities[0].words_of(
        &sim.people().polities[0]
            .laws
            .last()
            .expect("the law")
            .clone(),
        &sim.rules().catalog.policies,
        &|_| String::new(),
    );
    assert!(words.contains("each household doing its share"), "{words}");
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_crossing_for_tests(ctx, polity, site));
    let c = sim.land().crossings.list.first().expect("begun").clone();
    assert_eq!(c.owner, CrossingOwner::Polity(polity));
    assert_eq!(c.cells, vec![cell]);
    // No more start on it in a day than its system's crew: days whose crew is full from their
    // first hour pass with nothing done.
    let done = |sim: &Sim| match sim.land().crossings.list[0].state {
        CrossingState::Building { work_h } => work_h,
        other => panic!("{other:?}"),
    };
    let to_midnight = DAY - sim.now().minutes().rem_euclid(DAY);
    sim.advance_minutes(to_midnight).expect("lives");
    let before = done(&sim);
    for _ in 0..4 {
        let day = sim.now().day_index();
        sim.land_mut_for_tests().crossings.list[0].crew = (day, 5);
        sim.advance_minutes(DAY).expect("lives");
    }
    assert_eq!(done(&sim), before);
    // Its people give their households' shares as they choose, until it opens; the household
    // that never wades it gives too, for the gathering's word; never more in a day than its
    // crew.
    for _ in 0..120 {
        sim.advance_minutes(DAY).expect("lives");
        let c = &sim.land().crossings.list[0];
        assert!(c.crew.1 <= 5, "{:?}", c.crew);
        if c.open() {
            break;
        }
    }
    let c = sim.land().crossings.list[0].clone();
    assert!(c.open(), "{:?}, shares {:?}", c.state, c.shares);
    assert!(c.shares.len() >= 2, "{:?}", c.shares);
    let given: f32 = c.shares.iter().map(|s| s.1).sum();
    assert!(
        (given - c.labour_h).abs() < 1e-2,
        "{given} of {}",
        c.labour_h
    );
    // No more of them work on it in a day than its system's crew (5 for a log footbridge),
    // each spell at most four hours (work_on_crossing's max_minutes), so it took at least as
    // many days as that allows.
    let CrossingState::Open { since } = c.state else {
        unreachable!()
    };
    let days = since - c.begun.day_index() + 1;
    let fewest = (c.labour_h / (5.0 * 4.0)).ceil() as i64;
    assert!(days >= fewest, "{days} days for {} h", c.labour_h);
    let entries = crossing_entries(&sim);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert!(
        entries[0].1.contains("their gathering agreed to build"),
        "{}",
        entries[0].1
    );
    // Its deck is walked; no household begins one of its own there, nor beside it, where
    // walkers would take its deck: not even one that waded the next cell of the stream daily.
    assert!(
        route(&sim, c.banks[0], c.banks[1])
            .expect("across")
            .0
            .contains(&cell)
    );
    let w = sim.map().width;
    let beside = [cell - w, cell + w, cell - 1, cell + 1]
        .into_iter()
        .find(|&b| sim.map().water[b as usize] == WATER_RIVER && !c.banks.contains(&b));
    if let Some(b) = beside {
        remember(&mut sim, households[0], b, 1500.0);
    }
    for &h in &households {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_crossing_for_tests(ctx, h));
    }
    assert_eq!(sim.land().crossings.list.len(), 1);
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_sites_for_tests(ctx, settlement))
            .iter()
            .all(|s| s.cell != cell && Some(s.cell) != beside)
    );
    assert!(sim.land().crossings.problems().is_empty());
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// The centre of a terrain cell, metres.
fn cell_centre(sim: &Sim, cell: u32) -> (f32, f32) {
    civ_agents::population::cell_centre(sim.map(), cell as usize)
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "cross").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let same = |a: &Sim, b: &Sim| {
        let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    same(sim, &loaded);
    assert_eq!(sim.nav().revision(), loaded.nav().revision());
    sim.advance_minutes(minutes).expect("advances");
    loaded.advance_minutes(minutes).expect("advances");
    same(sim, &loaded);
}

/// Every stream that can be waded on `open`'s day runs past wading where `swell`, and each reach
/// runs as `open` has it otherwise; the walking grid is laid again only when a figure changes,
/// so a midnight's new water is put back to the scene's.
fn swell_fords(sim: &mut Sim, open: &[f32], swell: bool) {
    let ford_max = sim.nav().params().ford_max_discharge_m3s as f32;
    let want: Vec<f32> = open
        .iter()
        .map(|&o| {
            if swell && o <= ford_max {
                ford_max * 10.0 + 1.0
            } else {
                o
            }
        })
        .collect();
    if sim.land().reach_discharges == want {
        return;
    }
    sim.with_ctx_for_tests(|_, ctx| {
        ctx.land.reach_discharges = want;
        ctx.land.flood_revision += 1;
    });
}

/// An adult a ford's closing leaves across: who, their household's settlement, their home's cell,
/// where they stand, and the reaches' water on the scene's day.
struct Across {
    walker: PermanentId,
    settlement: PermanentId,
    home_cell: u32,
    across: (f32, f32),
    open: Vec<f32>,
}

/// World 4's hearth has dry ground that only a ford reaches from home (the way round runs into
/// water no one wades). At dusk of the second day the first household's eldest-by-id adult stands
/// there, every stream swollen past wading, and decides what to do.
fn across_a_risen_ford() -> (Sim, Across) {
    let mut sim = village(4);
    sim.advance_minutes(DAY).expect("lives");
    let household = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .min()
        .expect("a household");
    let x = sim.people().household(household).expect("household");
    let (home, settlement) = (x.home, x.settlement.expect("a settlement"));
    let now = sim.now();
    let walker = x
        .members
        .iter()
        .copied()
        .filter(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 18.0)
        })
        .min()
        .expect("an adult");
    // Dry ground the walk from home reaches while the fords are open and not once they swell:
    // the nearest the walking grid confirms.
    let open = sim.land().reach_discharges.clone();
    let home_cell = cell_of(&sim, home);
    let reached = walked_from(&sim, home_cell);
    swell_fords(&mut sim, &open, true);
    let still = walked_from(&sim, home_cell);
    let map = sim.map();
    let mut cut: Vec<u32> = (0..reached.len() as u32)
        .filter(|&c| {
            reached[c as usize] && !still[c as usize] && map.water[c as usize] == WATER_LAND
        })
        .collect();
    let d = |c: &u32| {
        let p = cell_centre(&sim, *c);
        (p.0 - home.0).hypot(p.1 - home.1)
    };
    cut.sort_by(|a, b| d(a).total_cmp(&d(b)));
    let across = cut
        .iter()
        .take(50)
        .copied()
        .find(|&c| route(&sim, c, home_cell).is_none())
        .map(|c| cell_centre(&sim, c))
        .expect("dry ground a ford's closing cuts off");
    swell_fords(&mut sim, &open, false);
    assert!(
        route(&sim, cell_of(&sim, across), home_cell).is_some(),
        "waded while the fords are open"
    );
    // Dusk: the walker stands across, the fords swollen, and decides what to do.
    let dusk = sim.now().plus_minutes(18 * 60);
    sim.advance_minutes(dusk.minutes() - sim.now().minutes())
        .expect("lives");
    swell_fords(&mut sim, &open, true);
    {
        let p = sim
            .people_mut_for_tests()
            .people
            .iter_mut()
            .map(|(_, p)| p)
            .find(|p| p.id == walker)
            .expect("alive");
        p.trip = None;
        p.pos = across;
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, walker));
    let a = Across {
        walker,
        settlement,
        home_cell,
        across,
        open,
    };
    (sim, a)
}

/// A walker a ford's closing leaves across (the ferry brief §7, found item 3): no walk takes them
/// home while the water stays up, a day and a half from dusk, so nothing that begins with one is
/// begun: they do not decide again every ten minutes, waiting on a walk that fails, and they
/// sleep the night where they stand. Once the water falls they walk home.
#[test]
fn a_walker_a_ford_leaves_across_sleeps_where_they_stand_and_does_not_retry_every_ten_minutes() {
    let (mut sim, a) = across_a_risen_ford();
    let Across {
        walker,
        across,
        home_cell,
        open,
        ..
    } = a;
    let since = sim.now();
    let (mut decisions, mut asleep_min, mut waiting_min, mut last) = (0u32, 0i64, 0i64, since);
    let mut minutes = 0;
    while minutes < 36 * 60 {
        sim.advance_minutes(10).expect("lives");
        minutes += 10;
        swell_fords(&mut sim, &open, true);
        let p = sim.people().person(walker).expect("alive");
        let seen = last;
        for r in p.receipts.iter().filter(|r| r.at > seen) {
            decisions += 1;
            last = r.at;
        }
        if p.act.steps == [civ_agents::Step::Wait { minutes: 10 }] {
            waiting_min += 10;
        }
        if p.asleep {
            asleep_min += 10;
        }
        assert_eq!(p.pos, across, "they stay where they stand");
        assert!(
            route(&sim, cell_of(&sim, p.pos), home_cell).is_none(),
            "still across"
        );
    }
    assert_eq!(waiting_min, 0, "they wait on a walk home that fails");
    assert!(
        decisions < 36 * 2,
        "they decide again {decisions} times in a day and a half"
    );
    assert!(
        asleep_min >= 6 * 60,
        "they slept {asleep_min} minutes of a night and a day"
    );
    // The water falls: a walk home opens, and they take it.
    let mut home_again = false;
    for _ in 0..24 * 6 {
        swell_fords(&mut sim, &open, false);
        sim.advance_minutes(10).expect("lives");
        let p = sim.people().person(walker).expect("alive");
        home_again |= cell_of(&sim, p.pos) == home_cell;
    }
    assert!(home_again, "home once the water falls");
}

/// The cells a walk from `from` reaches on the walking grid as it stands, by its steps: to the
/// eight cells about each, a diagonal one where either cell at its corner can be walked.
fn walked_from(sim: &Sim, from: u32) -> Vec<bool> {
    let (map, nav) = (sim.map(), sim.nav());
    let (w, h) = (map.width as i64, map.height as i64);
    let ok =
        |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && nav.walkable((y * w + x) as usize);
    let mut seen = vec![false; (w * h) as usize];
    let mut stack = vec![from as i64];
    seen[from as usize] = true;
    while let Some(c) = stack.pop() {
        let (x, y) = (c % w, c / w);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if (dx == 0 && dy == 0) || !ok(nx, ny) {
                    continue;
                }
                if dx != 0 && dy != 0 && !ok(x + dx, y) && !ok(x, y + dy) {
                    continue;
                }
                let n = (ny * w + nx) as usize;
                if !seen[n] {
                    seen[n] = true;
                    stack.push(n as i64);
                }
            }
        }
    }
    seen
}

fn cell_of(sim: &Sim, p: (f32, f32)) -> u32 {
    civ_agents::population::cell_of(sim.map(), p) as u32
}

/// A walker across a risen ford at the midnight their settlement turns household-resolved (the
/// ferry brief §7, found item 4; ADR-0032 §1, §3): the settlement is held Detailed while they
/// stand where no walk takes them home, so they are not set down at home without crossing; once
/// the water falls, the next midnight parks them at home as everyone else.
#[test]
fn a_switch_to_household_resolution_does_not_set_down_at_home_one_across_a_risen_ford() {
    let (mut sim, a) = across_a_risen_ford();
    let Across {
        walker,
        settlement,
        home_cell,
        across,
        open,
    } = a;
    sim.set_household_resolved([settlement]);
    // Past the midnight the switch takes effect at, the water still up.
    while sim.now().minute_of_day() != 0 {
        sim.advance_minutes(10).expect("lives");
        swell_fords(&mut sim, &open, true);
    }
    sim.advance_minutes(1).expect("lives");
    let p = sim.people().person(walker).expect("alive");
    assert!(
        route(&sim, cell_of(&sim, p.pos), home_cell).is_none(),
        "still across, not set down at home: {:?} against {across:?}",
        p.pos
    );
    assert!(
        sim.people().held_detailed().contains(&settlement),
        "held Detailed with a member across"
    );
    // The water falls: by the next midnight but one they are home, and it is household-resolved.
    swell_fords(&mut sim, &open, false);
    for _ in 0..2 {
        sim.advance_minutes(DAY).expect("lives");
        swell_fords(&mut sim, &open, false);
    }
    let home = sim.people().person(walker).expect("alive").pos;
    assert_eq!(cell_of(&sim, home), home_cell, "parked at home");
    assert!(!sim.people().held_detailed().contains(&settlement));
    assert!(sim.household_resolved().contains(&settlement));
}

// ---- crossings wanted (the ferry brief, stage 1) -------------------------------------------------

/// World 2's two camps, of thirty each and knowing each other, stand on either bank of the trunk
/// river, which nobody can wade (as the giving-up scenes found): the first camp's settlement, the
/// second's, a household of two or more of the first and its eldest-by-id adult, lived to its
/// first noon.
fn two_banks() -> (Sim, PermanentId, PermanentId, PermanentId, PermanentId) {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Two banks".to_owned(),
            seed: 2,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let to_noon = (12 * 60 - sim.now().minutes().rem_euclid(DAY)).rem_euclid(DAY);
    sim.advance_minutes(to_noon.max(1)).expect("lives");
    let mut homes: Vec<(PermanentId, Vec<PermanentId>)> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && x.members.len() >= 2)
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    homes.sort();
    let (household, members) = homes.into_iter().next().expect("a household of two");
    let now = sim.now();
    let person = members
        .into_iter()
        .filter(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 18.0)
        })
        .min()
        .expect("an adult");
    (sim, a, b, household, person)
}

fn hearth_of(sim: &Sim, s: PermanentId) -> (f32, f32) {
    sim.land()
        .settlements
        .iter()
        .find(|x| x.id == s)
        .expect("a settlement")
        .hearth_m
}

/// What `household` holds of crossings wanted, faded to today.
fn wanted(sim: &Sim, household: PermanentId) -> Vec<civ_agents::wants::Want> {
    let half = sim.rules().people.places.use_half_life_days;
    sim.people()
        .wants()
        .held(household, sim.now().day_index(), half)
        .collect()
}

/// The giving-up plans `household` weighs now.
fn move_plans(sim: &mut Sim, household: PermanentId) -> Vec<civ_agents::population::PlanView> {
    sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, household, 0.0, 0.0, 0))
}

/// Whether `bank` is a near bank as the brief has it: land, a walk from hearth `from` reaches it,
/// beside a river cell nobody can wade, and within 500 m of the straight line to `to`.
fn is_near_bank(sim: &Sim, bank: u32, from: (f32, f32), to: (f32, f32)) -> bool {
    let map = sim.map();
    let w = map.width as i64;
    let (bx, by) = (i64::from(bank) % w, i64::from(bank) / w);
    let beside = civ_world::grid::D8.iter().any(|&(dx, dy)| {
        let n = ((by + i64::from(dy)) * w + bx + i64::from(dx)) as usize;
        map.water[n] == WATER_RIVER && !sim.nav().walkable(n)
    });
    let p = cell_centre(sim, bank);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let t = (((p.0 - from.0) * dx + (p.1 - from.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let off = (p.0 - from.0 - t * dx).hypot(p.1 - from.1 - t * dy);
    map.water[bank as usize] == WATER_LAND
        && beside
        && off <= 500.0
        && route(sim, cell_of(sim, from), bank).is_some()
}

#[test]
fn a_village_across_a_river_nobody_wades_is_wanted_at_the_near_bank() {
    // The second camp is no plan and no visit (no walk reaches it), so the household holds one
    // move and one visit wanted, at a near bank on the line between the hearths; weighed again
    // the same day, still one of each.
    let (mut sim, a, b, household, person) = two_banks();
    let (here, there) = (hearth_of(&sim, a), hearth_of(&sim, b));
    assert!(
        route(&sim, cell_of(&sim, here), cell_of(&sim, there)).is_none(),
        "no walk joins the camps"
    );
    // The morning lived already recorded what its people weighed across the water; the scene
    // starts from none.
    sim.people_mut_for_tests()
        .set_wants(civ_agents::wants::Wants::default());
    let plans = move_plans(&mut sim, household);
    assert!(
        plans
            .iter()
            .all(|p| p.to != Some(civ_agents::giving_up::MoveTo::Settlement(b))),
        "{plans:?}"
    );
    let held = wanted(&sim, household);
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0].kind, civ_agents::wants::WantKind::Move);
    assert_eq!((held[0].wants, held[0].hours), (1.0, 0.0));
    assert!(is_near_bank(&sim, held[0].bank, here, there), "{held:?}");
    let visits = sim.with_ctx_for_tests(|pop, ctx| pop.visit_options_for_tests(ctx, person));
    assert!(!visits.contains(&b), "{visits:?}");
    let held = wanted(&sim, household);
    let visit = held
        .iter()
        .find(|w| w.kind == civ_agents::wants::WantKind::Visit)
        .expect("a visit wanted");
    assert_eq!(visit.wants, 1.0);
    assert!(is_near_bank(&sim, visit.bank, here, there), "{held:?}");
    // Weighed again today: counted once a day.
    move_plans(&mut sim, household);
    sim.with_ctx_for_tests(|pop, ctx| pop.visit_options_for_tests(ctx, person));
    assert_eq!(wanted(&sim, household), held);
    assert!(sim.people().wants().problems().is_empty());
}

#[test]
fn nothing_is_wanted_where_a_ford_serves() {
    // The same world with every river at 2 m³/s, under the 3 a ford is waded at: the walk joins
    // the camps, and neither the move nor the visit is wanted across.
    let (mut sim, a, b, household, person) = two_banks();
    let reaches = sim.map().reaches.len();
    for r in 0..reaches {
        sim.map_mut_for_tests().reaches[r].discharge_m3s = 2.0;
    }
    sim.with_ctx_for_tests(|_, ctx| {
        ctx.land.reach_discharges = vec![2.0; reaches];
        ctx.land.flood_revision += 1;
    });
    sim.lay_decks_for_tests();
    let (here, there) = (hearth_of(&sim, a), hearth_of(&sim, b));
    assert!(
        route(&sim, cell_of(&sim, here), cell_of(&sim, there)).is_some(),
        "the ford joins the camps"
    );
    // What the morning lived recorded before the water fell is let go of.
    sim.people_mut_for_tests()
        .set_wants(civ_agents::wants::Wants::default());
    move_plans(&mut sim, household);
    sim.with_ctx_for_tests(|pop, ctx| pop.visit_options_for_tests(ctx, person));
    assert!(
        wanted(&sim, household).is_empty(),
        "{:?}",
        wanted(&sim, household)
    );
    assert!(sim.people().wants().is_empty());
}

#[test]
fn crossings_wanted_save_load_and_go_on_exactly_and_a_want_off_the_land_is_refused() {
    let (mut sim, _, _, household, person) = two_banks();
    move_plans(&mut sim, household);
    sim.with_ctx_for_tests(|pop, ctx| pop.visit_options_for_tests(ctx, person));
    let held = sim.people().wants();
    assert!(!held.is_empty());
    // Saved, loaded: the record as it was, every section alike, and alike a day on.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "wanted",
    )
    .expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().wants(), held);
    saves_and_goes_on_alike(&mut sim, DAY);
    // A crossing wanted at a bank in the river is refused, never repaired.
    let mut bad = sim.people().wants();
    let river = (0..sim.map().water.len())
        .find(|&c| sim.map().water[c] == WATER_RIVER)
        .expect("a river") as u32;
    bad.wanted(
        household,
        river,
        civ_agents::wants::WantKind::Visit,
        0,
        0.0,
        180.0,
    );
    bad.households
        .get_mut(&household)
        .expect("held")
        .sort_by_key(|w| (w.bank, w.kind));
    bad.households
        .get_mut(&household)
        .expect("held")
        .dedup_by_key(|w| (w.bank, w.kind));
    sim.people_mut_for_tests().set_wants(bad);
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "bad").expect("saves");
    let refused = persist::load(&saved.path, content());
    assert!(
        matches!(refused, Err(persist::LoadError::Malformed(_))),
        "{:?}",
        refused.err()
    );
}

/// Live-scale slice L05a: the landmarks that bound route searches are laid on the fastest ground
/// there can be, so fords that swell and fall between two surveys lay none again, while a deck
/// that opens or falls does; and a world saved after its deck fell lays, once loaded, the very
/// landmarks the world that lived on holds.
#[test]
fn floods_lay_no_landmarks_again_and_a_deck_that_opens_or_falls_does() {
    let mut sim = village(4);
    sim.advance_minutes(DAY).expect("lives");
    // The paths surveyed, as on a month's first day: until then nobody's walks are known and no
    // landmarks are laid.
    sim.with_ctx_for_tests(|_, ctx| {
        let day = ctx.now.day_index();
        ctx.land.wear.survey(day, &ctx.land_params.paths);
    });
    let hearth = cell_of(&sim, sim.land().settlements[0].hearth_m);
    let open = sim.land().reach_discharges.clone();
    let reached = walked_from(&sim, hearth);
    // From dry ground a while off, which the day's water does not cut off.
    swell_fords(&mut sim, &open, true);
    let still = walked_from(&sim, hearth);
    let w = sim.map().width;
    let from = (0..reached.len() as u32)
        .filter(|&c| reached[c as usize] && still[c as usize])
        .find(|&c| (c % w).abs_diff(hearth % w) > 40 && (c / w).abs_diff(hearth / w) > 40)
        .expect("ground a while from the hearth");
    let ask = |sim: &mut Sim, from: u32| {
        let before = civ_world::nav::route_work();
        let told = sim.with_ctx_for_tests(|pop, ctx| pop.walk_today_for_tests(ctx, from, hearth));
        // Asked again, from the route kept or known to be none, it is told the same.
        let again = sim.with_ctx_for_tests(|pop, ctx| pop.walk_today_for_tests(ctx, from, hearth));
        assert_eq!(told, again, "the same walk asked twice");
        let work = civ_world::nav::route_work().since(before);
        assert!(work.searches >= 1, "the way was looked for again");
        (told, work.landmark_builds)
    };
    let (mut laid, mut times) = (0, Vec::new());
    for day in 0..6 {
        swell_fords(&mut sim, &open, day % 2 == 0);
        let (told, builds) = ask(&mut sim, from);
        times.push(told.expect("a walk joins them on every day"));
        laid += builds;
    }
    assert_eq!(laid, 1, "laid once, over six changes of the water");
    assert_eq!(times[0], times[2], "the same water, the same walk");
    assert_eq!(times[1], times[3]);

    // A deck over a river nobody wades, and then its fall: each lays them again.
    let (banks, cell, width) = site(&sim);
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("the core content has a log footbridge");
    let (id, now) = (sim.allocate_id_for_tests(), sim.now());
    let owner = sim.people().households.iter().map(|(_, h)| h.id).min();
    let owner = CrossingOwner::Household(owner.expect("a household"));
    sim.with_ctx_for_tests(|_, ctx| {
        ctx.land.crossings.list.push(Crossing {
            id,
            system: system as u16,
            banks,
            cells: vec![cell],
            span_m: width,
            members: 2,
            diameter_cm: 40.0,
            quality: 1.0,
            loss: 0.0,
            owner,
            labour_h: 0.0,
            skill_h: 0.0,
            begun: now,
            state: CrossingState::Open {
                since: now.day_index(),
            },
            shares: Vec::new(),
            crew: (0, 0),
        });
        ctx.land.crossings.changed();
    });
    assert_eq!(ask(&mut sim, from).1, 1, "laid again for the deck");
    let decked = sim.people().landmarks_for_tests().expect("laid");
    sim.with_ctx_for_tests(|_, ctx| {
        let c = ctx.land.crossings.list.iter_mut().find(|c| c.id == id);
        c.expect("the deck").state = CrossingState::Failed {
            day: now.day_index(),
            why: Collapse::Scour,
        };
        ctx.land.crossings.changed();
    });
    assert_eq!(ask(&mut sim, from).1, 1, "laid again for its fall");
    let fallen = sim.people().landmarks_for_tests().expect("laid");
    assert_ne!(decked.0, fallen.0, "another fastest ground");

    // Saved with the water up and loaded: the same landmarks, and the same days after.
    swell_fords(&mut sim, &open, true);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "fell").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert!(loaded.people().landmarks_for_tests().is_none());
    let told = ask(&mut sim, from).0;
    assert_eq!(ask(&mut loaded, from).0, told);
    let (on, back) = (
        sim.people().landmarks_for_tests().expect("laid"),
        loaded.people().landmarks_for_tests().expect("laid"),
    );
    assert_eq!(on.0.1, back.0.1, "the same fastest ground");
    assert!(on.1 == back.1, "the same landmarks, bit for bit");
}

/// Live-scale slice L05a: over a year's kinds of water, with a log bridge and a palisade standing,
/// every route found under the landmarks costs to the last bit what a plain search with none
/// finds, on the map people live on and the trails they have worn.
#[test]
fn landmarks_kept_over_every_days_water_change_no_route_s_cost() {
    let mut sim = village(4);
    sim.advance_minutes(DAY).expect("lives");
    let (_, banks, deck) = lay(&mut sim, 0.0);
    let hearth_m = sim.land().settlements[0].hearth_m;
    let hearth = cell_of(&sim, hearth_m);
    let (w, h, cell_m) = (sim.map().width, sim.map().height, sim.map().cell_size_m);
    let sectors = civ_land::enclosures::ring(hearth_m, 60.0, 20.0, 1, 0.0, 2.0, cell_m, w, h);
    let id = sim.allocate_id_for_tests();
    let settlement = sim.land().settlements[0].id;
    let mut palisade = civ_land::enclosures::Enclosure {
        id,
        owner: settlement,
        law: settlement,
        settlement,
        centre: hearth_m,
        radius_m: 60.0,
        sectors,
        work_h: 0.0,
        shares: Vec::new(),
        crew: (0, 0),
        begun: sim.now(),
        finished: None,
        upkeep_h: 0.0,
    };
    palisade.work_h = palisade.labour_h() + 1.0;
    let open = sim.land().reach_discharges.clone();
    let near_water: Vec<usize> = (0..(w * h) as usize)
        .filter(|&c| sim.map().water[c] == WATER_RIVER)
        .flat_map(|c| {
            [
                c.wrapping_sub(1),
                c + 1,
                c.wrapping_sub(w as usize),
                c + w as usize,
            ]
        })
        .filter(|&c| c < (w * h) as usize)
        .collect();
    sim.with_ctx_for_tests(|_, ctx| {
        let day = ctx.now.day_index();
        ctx.land.wear.survey(day, &ctx.land_params.paths);
        ctx.land.enclosures.list = vec![palisade];
        ctx.land.enclosures.changed();
    });
    let ((x0, y0), (x1, y1)) = sim.land().wear.walked_area().expect("walked ground");
    let area = (
        (x0.saturating_sub(32), y0.saturating_sub(32)),
        ((x1 + 32).min(w as usize - 1), (y1 + 32).min(h as usize - 1)),
    );
    // Pairs drawn once and asked on each day: anywhere in the walked ground and its margin.
    let mut draw = 0x9e37_79b9_7f4a_7c15u64;
    let mut any = |lo: usize, hi: usize| {
        draw = draw
            .wrapping_mul(0x5851_f42d_4c95_7f2d)
            .wrapping_add(0x1405_7b7e_f767_814f);
        lo + (draw >> 33) as usize % (hi - lo + 1)
    };
    let mut pairs: Vec<(usize, usize)> = (0..80)
        .map(|_| {
            let mut cell = || any(area.0.1, area.1.1) * w as usize + any(area.0.0, area.1.0);
            (cell(), cell())
        })
        .collect();
    // Over the bridge, and out through the palisade.
    pairs.push((banks[0] as usize, banks[1] as usize));
    pairs.push((hearth as usize, banks[1] as usize));

    let (mut found, mut none, mut tied, mut decked) = (0, 0, 0, 0);
    // The landmarks are laid on the wettest day, and must still be low enough on the dry one after
    // it: laid on that day's own ground they would not be.
    let days = [(true, 0.8f32), (false, 0.0), (true, 0.0), (false, 0.3)];
    let dry_day = 1;
    // Each pair's seconds on each day, without end where nothing joins it.
    let mut seconds: Vec<Vec<f32>> = Vec::new();
    let mut first = None;
    for (swell, depth) in days {
        let ford_max = sim.nav().params().ford_max_discharge_m3s as f32;
        sim.with_ctx_for_tests(|_, ctx| {
            ctx.land.reach_discharges = open
                .iter()
                .map(|&o| {
                    if swell && o <= ford_max {
                        ford_max * 10.0
                    } else {
                        o
                    }
                })
                .collect();
            let mut depths = vec![0.0; (w * h) as usize];
            for &c in &near_water {
                depths[c] = depth;
            }
            ctx.land.flood_depths = depths;
            ctx.land.flood_revision += 1;
        });
        let before = civ_world::nav::route_work();
        sim.with_ctx_for_tests(|pop, ctx| {
            let _ = pop.walk_today_for_tests(ctx, banks[0], hearth);
        });
        let laid = civ_world::nav::route_work().since(before).landmark_builds;
        assert_eq!(
            laid,
            u64::from(first.is_none()),
            "laid on the first day alone"
        );
        let kept = sim.people().landmarks_for_tests().expect("laid").1;
        let kept = kept[0].clone().expect("for the walked ground");
        assert!(std::sync::Arc::ptr_eq(
            first.get_or_insert(kept.clone()),
            &kept
        ));

        let (map, wear) = (sim.map(), &sim.land().wear);
        let trail = |c: usize| wear.factor(c);
        let days_own = sim.nav().landmarks(&map.elevation, &trail, area);
        let mut today = Vec::new();
        for &(a, b) in &pairs {
            let go = |lm| {
                let most = wear.max_factor();
                sim.nav()
                    .route_with(&map.elevation, (a, b), &trail, most, 2_000_000, lm)
            };
            match (go(None), go(Some(&*kept)), go(Some(&days_own))) {
                (RouteResult::Found(p), RouteResult::Found(q), RouteResult::Found(r)) => {
                    let plain = p.total_seconds();
                    assert_eq!(q.total_seconds().to_bits(), plain.to_bits(), "{a} to {b}");
                    assert_eq!(r.total_seconds().to_bits(), plain.to_bits(), "{a} to {b}");
                    found += 1;
                    tied += usize::from(q.cells != r.cells);
                    decked += usize::from(q.cells.contains(&deck));
                    today.push(plain);
                }
                (RouteResult::Unreachable, q, r) => {
                    assert_eq!((q, r), (RouteResult::Unreachable, RouteResult::Unreachable));
                    none += 1;
                    today.push(f32::INFINITY);
                }
                other => panic!("{a} to {b}: {other:?}"),
            }
        }
        seconds.push(today);
    }
    let wetter = seconds
        .iter()
        .flat_map(|day| day.iter().zip(&seconds[dry_day]))
        .filter(|&(&s, &dry)| s.is_finite() && s > dry)
        .count();
    println!(
        "{found} found, {none} with none, {tied} by another way as quick, {decked} over the deck, \
         {wetter} slower than on the dry day"
    );
    // The deck's banks are under water on the day of deep floods.
    assert!(found > 100 && none > 10 && decked >= 3 && wetter > 10);
}
