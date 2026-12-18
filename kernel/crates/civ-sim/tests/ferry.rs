//! Ferrying one's own across (the ferry brief `docs/briefs/ferry.md` §7, stage 2): the crossing a
//! household's own boat makes, the field it plans from with it, the hold while one member's plan
//! uses it, and the plan laid as legs across and back. In world 4 the first camp's hearth stands
//! a minute's walk from a river a dugout floats on and nobody wades: its far bank is reached by
//! the boat or not at all. (World 2's trunk, the crossings scenes' river, is too shallow for a
//! dugout.)

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Step;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};
use civ_world::nav::RouteResult;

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

/// The scene: world 4's two camps, lived to the morning of its second day; a household of two or more adults of the first camp, two of its adults, and its dugout,
/// given whole, drawn up at the bank nearest the hearth whose crossing is open.
struct Scene {
    sim: Sim,
    a: PermanentId,
    b: PermanentId,
    household: PermanentId,
    first: PermanentId,
    second: PermanentId,
    boat: PermanentId,
    /// The crossing: its banks and seconds.
    near: u32,
    far: u32,
    seconds: f64,
}

/// The walking route's seconds from `from` to `to` as the grid stands, worn trails and all.
fn walk_route(sim: &Sim, from: u32, to: u32) -> Option<f32> {
    let wear = &sim.land().wear;
    match sim.nav().route(
        &sim.map().elevation,
        from as usize,
        to as usize,
        &|c| wear.factor(c),
        4_000_000,
    ) {
        RouteResult::Found(r) => Some(r.seconds.last().copied().unwrap_or(0.0)),
        _ => None,
    }
}

fn cell_of(sim: &Sim, p: (f32, f32)) -> u32 {
    civ_agents::population::cell_of(sim.map(), p) as u32
}

fn hearth_of(sim: &Sim, s: PermanentId) -> (f32, f32) {
    sim.land()
        .settlements
        .iter()
        .find(|x| x.id == s)
        .expect("a settlement")
        .hearth_m
}

fn scene() -> Scene {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Ferry".to_owned(),
            seed: 4,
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
    // The morning of the second day: light for hours.
    let to_morning = (DAY + 9 * 60 - sim.now().minutes().rem_euclid(DAY)).rem_euclid(DAY);
    sim.advance_minutes(to_morning + DAY).expect("lives");
    let now = sim.now();
    let adults = |sim: &Sim, members: &[PermanentId]| -> Vec<PermanentId> {
        let mut out: Vec<PermanentId> = members
            .iter()
            .copied()
            .filter(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 18.0)
            })
            .collect();
        out.sort();
        out
    };
    let mut homes: Vec<(PermanentId, Vec<PermanentId>)> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a))
        .map(|(_, x)| (x.id, adults(&sim, &x.members)))
        .filter(|(_, m)| m.len() >= 2)
        .collect();
    homes.sort();
    let (household, members) = homes.into_iter().next().expect("a household of two adults");
    let (first, second) = (members[0], members[1]);
    let dugout = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/dugout")
        .expect("the dugout");
    let boat = sim.allocate_id_for_tests();
    let hearth = hearth_of(&sim, a);
    let mut banks: Vec<u32> = sim
        .land()
        .rivers
        .banks()
        .iter()
        .copied()
        .filter(|&c| {
            let p = sim.land().rivers.centre(c);
            (p.0 - hearth.0).hypot(p.1 - hearth.1) < 2_000.0
        })
        .collect();
    let dist = |sim: &Sim, c: u32| {
        let p = sim.land().rivers.centre(c);
        (p.0 - hearth.0).hypot(p.1 - hearth.1)
    };
    banks.sort_by(|&x, &y| dist(&sim, x).total_cmp(&dist(&sim, y)).then(x.cmp(&y)));
    let made = sim.now().day_index();
    for bank in banks {
        let land = sim.land_mut_for_tests();
        land.boats.list.retain(|x| x.id != boat);
        land.boats.list.push(civ_land::boats::Boat {
            id: boat,
            vehicle: dugout as u16,
            owner: household,
            at: bank,
            made,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        land.boats.changed();
        if let Some((near, far, seconds, held, _)) =
            sim.with_ctx_for_tests(|pop, ctx| pop.boat_field_for_tests(ctx, first, &[]))
        {
            assert!(!held);
            assert_eq!(near, bank);
            return Scene {
                sim,
                a,
                b,
                household,
                first,
                second,
                boat,
                near,
                far,
                seconds,
            };
        }
    }
    panic!("no bank near the hearth with an open crossing");
}

/// Land cells across the water that no walk from `from` reaches, within `within_m` of the far
/// bank, every `step` cells.
fn far_cells(sim: &Sim, far: u32, from: (f32, f32), within_m: f32, step: usize) -> Vec<u32> {
    let map = sim.map();
    let w = map.width as usize;
    let (fx, fy) = ((far as usize % w) as i64, (far as usize / w) as i64);
    let r = (within_m / map.cell_size_m) as i64;
    let wear = &sim.land().wear;
    let walked = sim.nav().travel_field(
        &map.elevation,
        cell_of(sim, from) as usize,
        f32::MAX,
        &|c| wear.factor(c),
    );
    let mut out = Vec::new();
    for dy in (-r..=r).step_by(step) {
        for dx in (-r..=r).step_by(step) {
            let (x, y) = (fx + dx, fy + dy);
            if x < 0 || y < 0 || x >= i64::from(map.width) || y >= i64::from(map.height) {
                continue;
            }
            let c = (y as usize * w + x as usize) as u32;
            if sim.nav().walkable(c as usize) && walked.seconds_to(c as usize).is_none() {
                out.push(c);
            }
        }
    }
    out
}

fn ferry_year(sim: &Sim, settlement: PermanentId) -> civ_agents::travel::FerryYear {
    let year = sim.now().date().year;
    sim.people()
        .travel
        .years
        .get(&(year, settlement))
        .map(|y| y.ferry)
        .unwrap_or_default()
}

/// Saves `sim` and loads it: the world loaded, every section the same as the one saved.
fn twin(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "ferry").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    same(sim, &loaded);
    loaded
}

/// Every section of `a` and `b` alike.
fn same(a: &Sim, b: &Sim) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

fn boat_of(sim: &Sim, id: PermanentId) -> civ_land::boats::Boat {
    sim.land()
        .boats
        .list
        .iter()
        .find(|b| b.id == id)
        .cloned()
        .expect("the boat")
}

/// The crossing's near and far banks, its seconds, whether another holds the boat, and the
/// composed seconds to each cell asked.
type BoatField = (u32, u32, f64, bool, Vec<Option<f32>>);

/// The field with the household's boat as `who`'s decision would read it now.
fn field_for(sim: &mut Sim, who: PermanentId, cells: &[u32]) -> Option<BoatField> {
    sim.with_ctx_for_tests(|pop, ctx| pop.boat_field_for_tests(ctx, who, cells))
}

/// A place across the water, near the far bank, that no walk from the hearth reaches.
fn across(sc: &Scene) -> (f32, f32) {
    let hearth = hearth_of(&sc.sim, sc.a);
    let c = far_cells(&sc.sim, sc.far, hearth, 400.0, 5)
        .into_iter()
        .next()
        .expect("a place across");
    sc.sim.land().rivers.centre(c)
}

/// Scene O1 (the ferry brief §7.2, §7.11; research 01-08 §8): on one snapshot, the time the
/// household's field with its boat gives to each far-bank cell no walk reaches equals the
/// quickest way on the walking graph with one more edge, the near bank to the far, at the
/// crossing's seconds: the walk from the hearth to the near bank, the crossing, and the walk on.
#[test]
fn the_field_with_a_boat_reaches_the_far_bank_as_walking_with_one_more_edge() {
    let mut sc = scene();
    let hearth = hearth_of(&sc.sim, sc.a);
    let cells = far_cells(&sc.sim, sc.far, hearth, 1_200.0, 7);
    assert!(cells.len() >= 20, "far cells to try: {}", cells.len());
    let (near, far, seconds, held, times) =
        field_for(&mut sc.sim, sc.first, &cells).expect("the field with the boat");
    assert_eq!(
        (near, far, seconds, held),
        (sc.near, sc.far, sc.seconds, false)
    );
    assert!(
        seconds > 0.0 && seconds < 3_600.0,
        "a crossing of {seconds} s"
    );
    let to_near = walk_route(&sc.sim, cell_of(&sc.sim, hearth), near).expect("a walk to the boat");
    let mut checked = 0;
    for (&c, t) in cells.iter().zip(&times) {
        let oracle = walk_route(&sc.sim, far, c).map(|s| to_near + seconds as f32 + s);
        match (t, oracle) {
            (Some(t), Some(o)) => {
                assert!(
                    (t - o).abs() <= 1.0 + 1e-3 * o,
                    "cell {c}: the field gives {t} s, the graph with the crossing {o} s"
                );
                checked += 1;
            }
            (Some(t), None) => panic!("cell {c} is reached in {t} s with no way there"),
            // Beyond the field's time.
            (None, _) => {}
        }
    }
    assert!(checked >= 10, "cells reached across: {checked}");
    // The crossing is the far bank of the bank the boat lies at.
    assert_eq!(
        sc.sim
            .land()
            .rivers
            .far_bank(sc.sim.map(), near)
            .map(|f| f.0),
        Some(far)
    );
}

/// Scene L1 (the ferry brief §7.3, §7.5, §7.11) with the crossing's legs (§7.2) and saves
/// (§7.8, S1 and S2): a member takes up a plan to work across the water, laid as walk to the
/// boat, cross, walk on, work, walk back to the far bank, cross, walk home. At every minute the
/// boat's state matches their step: held at the near bank while they walk to it; afloat,
/// reading the bank pushed off from; drawn up on the far bank while they work; afloat back;
/// drawn up where it began and free while they walk home. Both crossings are counted. Saved and loaded afloat and while
/// working across, the world loaded lives the same minutes alike.
#[test]
fn a_member_crosses_in_the_household_boat_and_back_and_it_is_held_throughout() {
    let mut sc = scene();
    let at = across(&sc);
    let (first, boat, near, far) = (sc.first, sc.boat, sc.near, sc.far);
    let before = ferry_year(&sc.sim, sc.a);
    let steps = sc
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, 30))
        .expect("the plan crosses");
    let centre = |sim: &Sim, c: u32| sim.land().rivers.centre(c);
    let home = sc.sim.people().household(sc.household).expect("home").home;
    assert_eq!(
        steps,
        vec![
            Step::Walk {
                to: centre(&sc.sim, near)
            },
            Step::Cross { to: far },
            Step::Walk { to: at },
            Step::Work { minutes: 30 },
            Step::Walk {
                to: centre(&sc.sim, far)
            },
            Step::Cross { to: near },
            Step::Walk { to: home },
        ]
    );
    let hold = sc
        .sim
        .land()
        .boats
        .hold(boat)
        .copied()
        .expect("held from the choice");
    assert_eq!((hold.holder, hold.back), (first, near));
    let mut seen = [false; 7];
    let (mut saved_afloat, mut saved_across) = (false, false);
    let mut loaded: Option<Sim> = None;
    let mut done = false;
    for minute in 0..12 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        if let Some(l) = loaded.as_mut() {
            l.advance_minutes(1).expect("advances");
            if minute % 10 == 0 {
                same(&sc.sim, l);
            }
        }
        let p = sc.sim.people().person(first).expect("the member");
        let b = boat_of(&sc.sim, boat);
        let held = sc.sim.land().boats.hold(boat).map(|h| h.holder);
        let afloat = p.trip.as_ref().is_some_and(|t| t.afloat);
        if p.act.steps != steps {
            // The plan is done: the boat is drawn up free where it began.
            assert_eq!((b.at, held), (near, None), "free at the near bank");
            done = true;
            break;
        }
        let i = usize::from(p.act.step);
        seen[i] = true;
        // Held until drawn up where it began, with no boat step after: the walk home is free.
        let holder = if i == 6 { None } else { Some(first) };
        assert_eq!(held, holder, "the hold at step {i}");
        match i {
            0 | 6 => assert_eq!((b.at, afloat), (near, false), "at step {i}"),
            1 | 5 => {
                assert!(afloat, "afloat on the crossing");
                assert_eq!(
                    b.at,
                    if i == 1 { near } else { far },
                    "reads the bank pushed off"
                );
            }
            _ => assert_eq!((b.at, afloat), (far, false), "drawn up across at step {i}"),
        }
        if afloat && !saved_afloat {
            saved_afloat = true;
            loaded = Some(twin(&mut sc.sim));
        }
        if i == 3 && !saved_across {
            saved_across = true;
            loaded = Some(twin(&mut sc.sim));
        }
    }
    assert!(done, "back within the day");
    assert_eq!(seen, [true; 7], "every step lived");
    if let Some(l) = loaded.as_ref() {
        same(&sc.sim, l);
    }
    assert!(sc.sim.land().boats.hold(boat).is_none());
    let after = ferry_year(&sc.sim, sc.a);
    assert_eq!(
        after.crossings,
        before.crossings + 2,
        "both crossings counted"
    );
    assert_eq!(after.no_boat, before.no_boat);
    assert!(sc.sim.land().boats.problems().is_empty());
}

/// Scenes K1 and K2 (the ferry brief §7.5): while one member holds the boat, another's field
/// with it reads it held, and no plan of theirs is laid by it; once it is drawn up home free,
/// theirs is.
#[test]
fn while_one_member_holds_the_boat_another_lays_no_plan_by_it_until_it_is_home() {
    let mut sc = scene();
    let at = across(&sc);
    let (first, second, boat) = (sc.first, sc.second, sc.boat);
    let (.., held, _) = field_for(&mut sc.sim, second, &[]).expect("the field");
    assert!(!held, "free before anyone chooses it");
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, 30))
        .expect("the first's plan crosses");
    let (.., held, _) = field_for(&mut sc.sim, second, &[]).expect("the field");
    assert!(held, "held by the first");
    // The holder's own field reads it theirs.
    let (.., mine, _) = field_for(&mut sc.sim, first, &[]).expect("the field");
    assert!(!mine);
    let none = sc
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, second, at, 30));
    assert_eq!(none, None, "no plan laid by a boat another holds");
    for _ in 0..12 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        if sc.sim.land().boats.hold(boat).is_none() {
            break;
        }
        // Held until drawn up home; drawn up across, no walk of theirs reaches it at all.
        let field = field_for(&mut sc.sim, second, &[]);
        assert!(
            field.as_ref().is_none_or(|f| f.3),
            "free to the second while the first has it"
        );
    }
    assert!(sc.sim.land().boats.hold(boat).is_none(), "home and free");
    let (.., held, _) = field_for(&mut sc.sim, second, &[]).expect("the field");
    assert!(!held);
    // The second's plan, laid by the boat now free, is held by them.
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, second, at, 30))
        .expect("the second's plan crosses");
    assert_eq!(
        sc.sim.land().boats.hold(boat).map(|h| h.holder),
        Some(second)
    );
}

/// Scene L2 (the ferry brief §7.2's hard failure, §7.11): the boat is gone when its holder
/// reaches the bank; the crossing is not begun, counted as no boat, the rest of the plan is
/// dropped and they decide again where they stand.
#[test]
fn a_member_who_finds_the_boat_gone_counts_it_and_decides_again() {
    let mut sc = scene();
    let at = across(&sc);
    let (first, boat, near) = (sc.first, sc.boat, sc.near);
    let before = ferry_year(&sc.sim, sc.a);
    let steps = sc
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, 30))
        .expect("the plan crosses");
    // Lost: it is no longer anyone's to paddle.
    let land = sc.sim.land_mut_for_tests();
    land.boats.release(boat);
    land.boats.list.retain(|b| b.id != boat);
    land.boats.changed();
    let near_at = sc.sim.land().rivers.centre(near);
    let mut decided = false;
    for _ in 0..6 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert!(!p.trip.as_ref().is_some_and(|t| t.afloat), "never afloat");
        if p.act.steps != steps {
            decided = true;
            assert!(
                !p.act.steps.iter().any(|s| matches!(s, Step::Cross { .. })),
                "no crossing in what they took up instead"
            );
            break;
        }
    }
    assert!(decided, "they decided again");
    let after = ferry_year(&sc.sim, sc.a);
    assert_eq!(after.no_boat, before.no_boat + 1, "counted once");
    assert_eq!(after.crossings, before.crossings);
    let p = sc.sim.people().person(first).expect("the member");
    let d = (p.pos.0 - near_at.0).hypot(p.pos.1 - near_at.1);
    assert!(d < 200.0, "decided again at the bank, {d} m off");
}

/// Scene L3 (the ferry brief §7.11): another household's boat gives a household nothing: no
/// field with it, no plan laid by it.
#[test]
fn another_households_boat_carries_nobody_of_this_one() {
    let mut sc = scene();
    let at = across(&sc);
    let (first, boat, household) = (sc.first, sc.boat, sc.household);
    let other = sc
        .sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h.id)
        .filter(|&h| h != household)
        .min()
        .expect("another household");
    let land = sc.sim.land_mut_for_tests();
    land.boats
        .list
        .iter_mut()
        .find(|b| b.id == boat)
        .expect("the boat")
        .owner = other;
    land.boats.changed();
    assert_eq!(field_for(&mut sc.sim, first, &[]), None);
    let none = sc
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, 30));
    assert_eq!(none, None);
    assert!(sc.sim.land().boats.hold(boat).is_none());
}

/// Scenes C2 and C3 (the ferry brief §7.4.1): the paddler is aboard every crossing, so a boat
/// whose payload is less than an adult and a hand load carries none of them, and a child below
/// the age of the work on a boat never takes it across.
#[test]
fn a_boat_too_small_for_its_paddler_or_a_child_crosses_nobody() {
    let mut sc = scene();
    let (first, boat) = (sc.first, sc.boat);
    let dugout = usize::from(boat_of(&sc.sim, boat).vehicle);
    let rules = sc.sim.rules_mut_for_tests().expect("rules of its own");
    let payload = rules.catalog.vehicles[dugout].payload_kg;
    rules.catalog.vehicles[dugout].payload_kg = 60.0;
    assert_eq!(
        field_for(&mut sc.sim, first, &[]),
        None,
        "60 kg carries no adult"
    );
    let rules = sc.sim.rules_mut_for_tests().expect("rules of its own");
    rules.catalog.vehicles[dugout].payload_kg = payload;
    assert!(field_for(&mut sc.sim, first, &[]).is_some());
    // A child of the camp, given the boat's household.
    let now = sc.sim.now();
    let child = sc
        .sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.age_years(now) < 8.0)
        .filter(|p| {
            sc.sim
                .people()
                .household(p.household)
                .is_some_and(|h| h.settlement == Some(sc.a))
        })
        .map(|p| (p.id, p.household))
        .min();
    let (child, theirs) = child.expect("a child of the camp");
    let land = sc.sim.land_mut_for_tests();
    land.boats
        .list
        .iter_mut()
        .find(|b| b.id == boat)
        .expect("the boat")
        .owner = theirs;
    land.boats.changed();
    assert_eq!(
        field_for(&mut sc.sim, child, &[]),
        None,
        "a child takes no boat across"
    );
}

/// Scene R1 (the ferry brief §7.1, question 5): no crossing is begun between dusk and dawn, so
/// after dark the household plans from its home field alone.
#[test]
fn after_dusk_the_boat_takes_nobody_across() {
    let mut sc = scene();
    let first = sc.first;
    assert!(field_for(&mut sc.sim, first, &[]).is_some());
    // Late evening of the same day.
    let to_night = 23 * 60 - sc.sim.now().minutes().rem_euclid(DAY);
    sc.sim.advance_minutes(to_night).expect("lives");
    assert_eq!(field_for(&mut sc.sim, first, &[]), None);
    let _ = sc.b;
}
