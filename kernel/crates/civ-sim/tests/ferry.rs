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
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    // Rules are never saved: what a scene set for its own ends is set again on the world loaded.
    let rules = loaded.rules_mut_for_tests().expect("rules of its own");
    rules.people = sim.rules().people.clone();
    rules.catalog = sim.rules().catalog.clone();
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

/// The scene's first member takes up a plan to work `work_min` minutes across the water (as in
/// L1) and lives on to the work: they stand across, the boat drawn up at the far bank, held.
fn working_across(sc: &mut Scene, work_min: u32) {
    let at = across(sc);
    let first = sc.first;
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, work_min))
        .expect("the plan crosses");
    for _ in 0..6 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        if p.act.step == 3 {
            break;
        }
    }
    let p = sc.sim.people().person(first).expect("the member");
    assert_eq!(p.act.step, 3, "working across");
    assert_eq!(boat_of(&sc.sim, sc.boat).at, sc.far);
    assert_eq!(
        sc.sim.land().boats.hold(sc.boat).map(|h| h.holder),
        Some(first)
    );
}

/// The dugout's draught set to `draft_m`: at 50 m it floats nowhere, as low water would leave it
/// aground (the crossing closed by the water).
fn set_draft(sim: &mut Sim, draft_m: f64) -> f64 {
    let v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/dugout")
        .expect("the dugout");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    std::mem::replace(&mut rules.catalog.vehicles[v].draft_m, draft_m)
}

/// Whether `who` stands where a walk takes them to the hearth of settlement `s`.
fn walks_home(sim: &Sim, who: PermanentId, s: PermanentId) -> bool {
    let p = sim.people().person(who).expect("the member");
    walk_route(sim, cell_of(sim, p.pos), cell_of(sim, hearth_of(sim, s))).is_some()
}

/// Scene R1's second half (the ferry brief §7.6.1, condition 3): a plan across that would not be
/// back across by dusk is not laid; one that would, is.
#[test]
fn a_plan_across_not_back_across_by_dusk_is_not_laid() {
    let mut sc = scene();
    let at = across(&sc);
    let first = sc.first;
    let late = sc
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, 20 * 60));
    assert_eq!(late, None, "twenty hours' work across is not back by dusk");
    assert!(sc.sim.land().boats.hold(sc.boat).is_none());
    let soon = sc
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.cross_plan_for_tests(ctx, first, at, 30));
    assert!(soon.is_some(), "half an hour's is");
}

/// Scene R2 (the ferry brief §7.2, "the way home first"; §7.6.2): a holder across who decides
/// again (an interruption, as tiring or falling ill has them do) plans with the way home through
/// the boat: they are never cut off by their own decision, never wait ten minutes on a walk that
/// fails, keep the boat while across, and bring it home, where it is drawn up free.
#[test]
fn a_holder_across_who_decides_again_goes_home_through_the_boat() {
    let mut sc = scene();
    let (first, boat, near) = (sc.first, sc.boat, sc.near);
    working_across(&mut sc, 240);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    let p = sc.sim.people().person(first).expect("the member");
    assert_eq!(p.across, None, "not stranded: the crossing is open");
    assert_ne!(p.act.steps, [Step::Wait { minutes: 10 }]);
    let mut home = false;
    for _ in 0..8 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert_ne!(
            p.act.steps,
            [Step::Wait { minutes: 10 }],
            "waiting on a walk home"
        );
        let b = boat_of(&sc.sim, boat);
        let held = sc.sim.land().boats.hold(boat).map(|h| h.holder);
        if b.at != near {
            assert_eq!(held, Some(first), "theirs while it lies across");
        } else if held.is_none() {
            home = true;
            break;
        }
    }
    assert!(home, "the boat is drawn up home, free");
    assert!(walks_home(&sc.sim, first, sc.a), "home's side");
}

/// Scene R3 (the ferry brief §7.6.3): with the holder across, the crossing closed by low water
/// (the hull aground) and a walk round open (a log laid over the river), they walk home; the
/// boat stays drawn up across, free, counted closed on its holder; once the water floats it, the
/// household crosses in it from where it lies, which a walk reaches.
#[test]
fn closed_by_low_water_with_a_walk_round_the_holder_walks_home_and_the_boat_waits_across_free() {
    let mut sc = scene();
    let (first, boat, near, far) = (sc.first, sc.boat, sc.near, sc.far);
    working_across(&mut sc, 240);
    lay_log(&mut sc.sim, near, far, sc.household);
    assert!(
        walk_route(&sc.sim, far, near).is_some(),
        "a walk round over the log"
    );
    let draft = set_draft(&mut sc.sim, 50.0);
    let before = ferry_year(&sc.sim, sc.a);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    assert!(sc.sim.land().boats.hold(boat).is_none(), "released");
    assert_eq!(boat_of(&sc.sim, boat).at, far, "drawn up across");
    let after = ferry_year(&sc.sim, sc.a);
    assert_eq!(after.closed_on_holder, before.closed_on_holder + 1);
    assert_eq!(sc.sim.people().person(first).expect("them").across, None);
    for _ in 0..4 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert!(!p.trip.as_ref().is_some_and(|t| t.afloat), "never afloat");
        assert!(
            !p.act.steps.iter().any(|s| matches!(s, Step::Cross { .. })),
            "no crossing while it is closed"
        );
        assert_eq!(boat_of(&sc.sim, boat).at, far, "it waits across");
    }
    // The water floats it again: a walk reaches it, so it is the household's to cross from
    // where it lies, as any of its boats at a bank its field reaches.
    set_draft(&mut sc.sim, draft);
    let second = sc.second;
    let (from, ..) = field_for(&mut sc.sim, second, &[]).expect("its field with the boat");
    assert_eq!(from, far, "from the bank it waits at");
}

/// A log footbridge over the run of river between banks `a` and `b`, owned by `household`.
fn lay_log(sim: &mut Sim, a: u32, b: u32, household: PermanentId) {
    use civ_land::crossings::{Crossing, CrossingOwner, CrossingState};
    let w = sim.map().width as i64;
    let (ax, ay) = (i64::from(a) % w, i64::from(a) / w);
    let (bx, by) = (i64::from(b) % w, i64::from(b) / w);
    let k = (bx - ax).abs().max((by - ay).abs());
    let (sx, sy) = ((bx - ax) / k, (by - ay) / k);
    let cells: Vec<u32> = (1..k)
        .map(|i| ((ay + i * sy) * w + ax + i * sx) as u32)
        .collect();
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("a log footbridge");
    let def = sim.rules().catalog.bridges[system].clone();
    let span = (k as f32 * sim.map().cell_size_m).clamp(def.span_m.0 as f32, def.span_m.1 as f32);
    let id = sim.allocate_id_for_tests();
    let now = sim.now();
    sim.land_mut_for_tests().crossings.list.push(Crossing {
        id,
        system: system as u16,
        banks: [a, b],
        cells,
        span_m: span,
        members: def.members as u8,
        diameter_cm: 40.0,
        quality: 1.0,
        loss: 0.0,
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
}

/// Scenes T1, S2 and S3 (the ferry brief §7.7, §7.8): the water closes the crossing with the
/// holder across and no walk round: they are stranded from that decision, the water its cause,
/// counted closed on them; they keep the boat, never go afloat or wait ten minutes on a walk home,
/// and sleep where they stand. Saved stranded, with every derived part forgotten, and loaded, the
/// two live the night and its midnight alike. When the water floats the boat again they cross
/// home on a light day, the stay ends, its minutes are counted and it is told as a wait at the
/// bank.
#[test]
fn a_holder_the_water_strands_across_sleeps_there_lives_alike_after_a_load_and_crosses_when_it_opens()
 {
    let mut sc = scene();
    let (first, boat, near, a) = (sc.first, sc.boat, sc.near, sc.a);
    working_across(&mut sc, 240);
    let draft = set_draft(&mut sc.sim, 50.0);
    let before = ferry_year(&sc.sim, a);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    let since = sc.sim.now();
    let p = sc.sim.people().person(first).expect("the member");
    assert_eq!(
        p.across,
        Some((since, civ_agents::AcrossCause::Water)),
        "stranded by the water"
    );
    assert_eq!(
        ferry_year(&sc.sim, a).closed_on_holder,
        before.closed_on_holder + 1
    );
    assert!(civ_sim::frames::people::doing(&sc.sim, p).starts_with("across the river"));
    // Nothing derived kept (S3): forgotten on both before they part.
    sc.sim.people_mut_for_tests();
    let mut loaded = twin(&mut sc.sim);
    loaded.people_mut_for_tests();
    let day = sc.sim.now().day_index();
    let mut asleep = 0;
    for minute in 0..20 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        loaded.advance_minutes(1).expect("advances");
        if minute % 60 == 59 {
            same(&sc.sim, &loaded);
        }
        let p = sc.sim.people().person(first).expect("the member");
        assert!(!p.trip.as_ref().is_some_and(|t| t.afloat), "never afloat");
        assert_ne!(
            p.act.steps,
            [Step::Wait { minutes: 10 }],
            "waiting on a walk home"
        );
        assert!(p.across.is_some(), "still across");
        assert!(!walks_home(&sc.sim, first, a), "no walk home");
        assert_eq!(
            sc.sim.land().boats.hold(boat).map(|h| h.holder),
            Some(first),
            "the boat is still theirs"
        );
        asleep += i32::from(p.asleep);
    }
    assert!(sc.sim.now().day_index() > day, "lived past a midnight");
    assert!(asleep >= 4 * 60, "slept {asleep} minutes across");
    // The water falls: home on a light day.
    set_draft(&mut sc.sim, draft);
    let mut home = false;
    for _ in 0..24 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        if p.across.is_none() && boat_of(&sc.sim, boat).at == near {
            home = sc.sim.land().boats.hold(boat).is_none();
            if home {
                break;
            }
        }
    }
    assert!(home, "home with the boat, drawn up free");
    let minutes = ferry_year(&sc.sim, a).across_minutes - before.across_minutes;
    assert!(minutes >= 20.0 * 60.0, "{minutes} minutes across counted");
    let told = sc.sim.people().traffic.long_waits.iter().any(|w| {
        w.person == first
            && w.time == since
            && matches!(w.facility, civ_agents::traffic::Facility::Bank(_))
    });
    assert!(told, "told as a wait at the bank");
}

/// Scene T2 (the ferry brief §7.6.5, §7.7.3): the boat of a holder stranded across ages away at
/// a midnight: the hold ends with it and they are left across; when the water falls nothing
/// brings them home, since no walk does.
#[test]
fn a_holder_whose_boat_is_gone_while_across_is_left_there() {
    let mut sc = scene();
    let (first, boat, a) = (sc.first, sc.boat, sc.a);
    working_across(&mut sc, 240);
    let draft = set_draft(&mut sc.sim, 50.0);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    assert!(
        sc.sim
            .people()
            .person(first)
            .expect("them")
            .across
            .is_some()
    );
    let land = sc.sim.land_mut_for_tests();
    land.boats
        .list
        .iter_mut()
        .find(|b| b.id == boat)
        .expect("the boat")
        .wear = 0.9999;
    land.boats.changed();
    let day = sc.sim.now().day_index();
    while sc.sim.now().day_index() == day {
        sc.sim.advance_minutes(10).expect("advances");
    }
    assert!(
        sc.sim.land().boats.list.iter().all(|b| b.id != boat),
        "worn out"
    );
    assert!(sc.sim.land().boats.hold(boat).is_none());
    set_draft(&mut sc.sim, draft);
    for _ in 0..24 * 6 {
        sc.sim.advance_minutes(10).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert!(p.across.is_some(), "left across");
        assert!(!p.trip.as_ref().is_some_and(|t| t.afloat), "never afloat");
        assert!(!walks_home(&sc.sim, first, a), "no walk home");
    }
}

/// Scene R5 (the ferry brief §7.11): where no walk goes round, the far bank is reached only by
/// the boat, and with the boat gone, not at all.
#[test]
fn the_far_bank_is_reached_only_by_the_boat_and_without_it_not_at_all() {
    let mut sc = scene();
    let hearth = hearth_of(&sc.sim, sc.a);
    let cells = far_cells(&sc.sim, sc.far, hearth, 400.0, 5);
    assert!(!cells.is_empty());
    let home = cell_of(&sc.sim, hearth);
    assert!(
        cells
            .iter()
            .all(|&c| walk_route(&sc.sim, home, c).is_none())
    );
    let (.., times) = field_for(&mut sc.sim, sc.first, &cells).expect("the field with it");
    assert!(times.iter().any(Option::is_some), "reached by the boat");
    let boat = sc.boat;
    let land = sc.sim.land_mut_for_tests();
    land.boats.list.retain(|b| b.id != boat);
    land.boats.changed();
    assert_eq!(field_for(&mut sc.sim, sc.first, &cells), None);
}

/// Scene S5's stay (the ferry brief §7.8): a save whose person has been across the water since
/// after it was made is refused; one with a stay begun before it loads with the stay.
#[test]
fn a_save_with_a_stay_across_begun_after_it_was_made_is_refused() {
    let mut sc = scene();
    let first = sc.first;
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let stay = |sim: &mut Sim, since: civ_core::SimTime| {
        sim.people_mut_for_tests()
            .people
            .iter_mut()
            .map(|(_, p)| p)
            .find(|p| p.id == first)
            .expect("alive")
            .across = Some((since, civ_agents::AcrossCause::Night));
        let saved =
            persist::save(sim, &saves, commons_persist::SaveKind::Manual, "stay").expect("saves");
        persist::load(&saved.path, content())
    };
    let now = sc.sim.now();
    let loaded = stay(&mut sc.sim, now.plus_minutes(-60)).expect("a stay begun before loads");
    assert_eq!(
        loaded.people().person(first).expect("them").across,
        Some((now.plus_minutes(-60), civ_agents::AcrossCause::Night))
    );
    let refused = stay(&mut sc.sim, now.plus_minutes(60));
    assert!(refused.is_err(), "a stay begun after the save is refused");
}

/// `who` carries `kg` of the wild plant food gathered (eaten as it is, no fire needed), and is
/// hungry (`energy_kcal` below normal) and no longer full. Returns the good's index.
fn carrying_plants(sim: &mut Sim, who: PermanentId, kg: f32, energy_kcal: f32) -> u16 {
    let good = sim
        .rules()
        .catalog
        .good_index("core:good/wild_plant_food")
        .expect("wild plant food") as u16;
    let now = sim.now();
    let p = sim
        .people_mut_for_tests()
        .people
        .iter_mut()
        .map(|(_, p)| p)
        .find(|p| p.id == who)
        .expect("alive");
    p.carrying.good = (kg > 0.0).then_some(good);
    p.carrying.kg = kg;
    p.energy_kcal = energy_kcal;
    p.satiety_until = now.plus_minutes(-60);
    good
}

/// Scene T1's food (the ferry brief §7.7.2, §7.7.4): stranded by the water with food that needs
/// no fire in hand and hungry, they eat it where they stand: their load goes down, they never
/// wait ten minutes on a walk home to set it down, never go afloat, and stay across.
#[test]
fn a_stranded_holder_eats_what_they_carry_where_they_stand() {
    let mut sc = scene();
    let first = sc.first;
    working_across(&mut sc, 240);
    set_draft(&mut sc.sim, 50.0);
    carrying_plants(&mut sc.sim, first, 3.0, -2_000.0);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    assert!(
        sc.sim
            .people()
            .person(first)
            .expect("them")
            .across
            .is_some(),
        "stranded"
    );
    let mut eaten = false;
    for _ in 0..6 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert!(!p.trip.as_ref().is_some_and(|t| t.afloat), "never afloat");
        assert_ne!(
            p.act.steps,
            [Step::Wait { minutes: 10 }],
            "waiting on a walk home"
        );
        assert!(p.across.is_some(), "still across");
        if p.carrying.kg < 3.0 {
            eaten = true;
            assert!(p.energy_kcal > -2_000.0, "fed by it");
            break;
        }
    }
    assert!(eaten, "ate what they carried");
}

/// Scene T1's gathering (the ferry brief §7.7.2): stranded by the water with nothing in hand and
/// hungry, in daylight, they gather food that needs no fire in their field across and keep it
/// with them, never going afloat or waiting on a walk home; then they eat of it there.
#[test]
fn a_stranded_holder_with_nothing_gathers_food_that_needs_no_fire_across_and_eats_it() {
    let mut sc = scene();
    let first = sc.first;
    working_across(&mut sc, 240);
    set_draft(&mut sc.sim, 50.0);
    let plants = carrying_plants(&mut sc.sim, first, 0.0, -2_000.0);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    assert!(
        sc.sim
            .people()
            .person(first)
            .expect("them")
            .across
            .is_some(),
        "stranded"
    );
    let (mut gathered, mut ate) = (0.0f32, false);
    for _ in 0..12 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert!(!p.trip.as_ref().is_some_and(|t| t.afloat), "never afloat");
        assert_ne!(
            p.act.steps,
            [Step::Wait { minutes: 10 }],
            "waiting on a walk home"
        );
        assert!(p.across.is_some(), "still across");
        assert!(!walks_home(&sc.sim, first, sc.a), "no walk home");
        if p.carrying.good == Some(plants) {
            gathered = gathered.max(p.carrying.kg);
            if p.carrying.kg < gathered {
                ate = true;
                break;
            }
        }
    }
    assert!(gathered > 0.0, "gathered food that needs no fire across");
    assert!(ate, "and ate of it there");
}

/// The ferry brief §7.6.2 with a load: a holder across whose crossing is open, interrupted with
/// a load in hand, takes it home through the boat and sets it down, never waiting ten minutes on
/// a walk home that no walk makes.
#[test]
fn a_holder_across_with_a_load_takes_it_home_through_the_boat() {
    let mut sc = scene();
    let (first, boat, near) = (sc.first, sc.boat, sc.near);
    working_across(&mut sc, 240);
    carrying_plants(&mut sc.sim, first, 3.0, 0.0);
    sc.sim
        .with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, first));
    let mut home = false;
    for _ in 0..4 * 60 {
        sc.sim.advance_minutes(1).expect("advances");
        let p = sc.sim.people().person(first).expect("the member");
        assert_ne!(
            p.act.steps,
            [Step::Wait { minutes: 10 }],
            "waiting on a walk home"
        );
        if p.carrying.kg <= 0.0 && boat_of(&sc.sim, boat).at == near {
            home = true;
            break;
        }
    }
    assert!(home, "the load set down at home, the boat back");
    assert!(walks_home(&sc.sim, first, sc.a), "home's side");
    assert_eq!(sc.sim.people().person(first).expect("them").across, None);
}

/// Asking across the water (the ferry brief §7.7.2, scene T4): the scene's first member stranded
/// by the water, hungry and with nothing in hand, and the only home their field across reaches:
/// a household of the second camp, which their household knows, its home put a walk of minutes
/// from them. It holds dried meat (eaten as it is), which nobody here makes, besides what it had.
struct Door {
    sc: Scene,
    giver: PermanentId,
    meat: usize,
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.good_index(id).expect("a good")
}

fn household_mut(sim: &mut Sim, id: PermanentId) -> &mut civ_agents::Household {
    sim.people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, x)| x)
        .find(|x| x.id == id)
        .expect("the household")
}

fn stock(sim: &Sim, id: PermanentId, good: usize) -> f64 {
    let x = sim.people().household(id).expect("the household");
    x.stores.get(good).copied().unwrap_or(0.0)
}

fn flow(sim: &Sim, id: PermanentId, flow: civ_agents::person::Flow, good: usize) -> f64 {
    let x = sim.people().household(id).expect("the household");
    x.flows.get(flow, good)
}

fn door() -> Door {
    let mut sc = scene();
    working_across(&mut sc, 240);
    set_draft(&mut sc.sim, 50.0);
    let at = sc.sim.people().person(sc.first).expect("them").pos;
    let stand = cell_of(&sc.sim, at);
    let hearth = hearth_of(&sc.sim, sc.a);
    // The nearest place a walk of one to ten minutes from them.
    let (_, home) = far_cells(&sc.sim, sc.far, hearth, 400.0, 3)
        .into_iter()
        .filter_map(|c| Some((walk_route(&sc.sim, stand, c)?, c)))
        .filter(|(s, _)| (60.0..600.0).contains(s))
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .expect("a place for a home across");
    let home = sc.sim.land().rivers.centre(home);
    let giver = sc
        .sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(sc.b) && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .min()
        .expect("a household of the second camp");
    // Every other home of the second camp stands on the first camp's side, out of reach.
    let others: Vec<PermanentId> = sc
        .sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(sc.b) && x.id != giver)
        .map(|(_, x)| x.id)
        .collect();
    for id in others {
        household_mut(&mut sc.sim, id).home = hearth;
    }
    let meat = good(&sc.sim, "core:good/dried_meat");
    household_mut(&mut sc.sim, giver).home = home;
    stocked(&mut sc.sim, giver, &[("core:good/dried_meat", 4_000.0)]);
    let household = sc.household;
    assert!(
        sc.sim.people().known_places.knows(household, sc.b),
        "the camps know each other"
    );
    assert_eq!(stock(&sc.sim, household, meat), 0.0);
    carrying_plants(&mut sc.sim, sc.first, 0.0, -3_000.0);
    Door { sc, giver, meat }
}

/// Household `id` holds `goods`, brought into its books, and no other food or seed.
fn stocked(sim: &mut Sim, id: PermanentId, goods: &[(&str, f64)]) {
    use civ_agents::person::Flow;
    let food: Vec<usize> = (0..sim.rules().catalog.goods.len())
        .filter(|&g| sim.rules().catalog.goods[g].purpose == civ_agents::params::GoodUse::Food)
        .collect();
    let goods: Vec<(usize, f64)> = goods.iter().map(|&(g, kg)| (good(sim, g), kg)).collect();
    let n = sim.rules().catalog.goods.len();
    let x = household_mut(sim, id);
    x.stores.resize(n, 0.0);
    for g in food {
        let had = std::mem::replace(&mut x.stores[g], 0.0);
        x.flows.add(Flow::Departed, g, had);
    }
    for (g, kg) in goods {
        x.stores[g] = kg;
        x.flows.add(Flow::Brought, g, kg);
    }
}

/// Whom `who` is asking, if they are asking.
fn asking(sim: &Sim, who: PermanentId) -> Option<PermanentId> {
    let p = sim.people().person(who).expect("alive");
    let asks = sim.rules().catalog.activities[usize::from(p.act.def)].behavior
        == civ_agents::Behavior::Ask;
    match p.act.target {
        civ_agents::Target::Household(h) if asks => Some(h),
        _ => None,
    }
}

/// Has `who` decide, again and again where they stand, until they ask; whether they did in forty
/// decisions.
fn asks(sim: &mut Sim, who: PermanentId) -> bool {
    (0..40).any(|_| {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, who));
        asking(sim, who).is_some()
    })
}

/// Lives on, a minute at a time, until `who`'s ask is over.
fn until_answered(sim: &mut Sim, who: PermanentId) {
    for _ in 0..120 {
        if asking(sim, who).is_none() {
            return;
        }
        sim.advance_minutes(1).expect("advances");
    }
    panic!("an ask never answered");
}

/// Scene T4 (the ferry brief §7.7.2, §7.11): stranded, hungry and with nothing in hand, they ask
/// a household their household knows whose home is in their field across, and eat at its door.
/// The meal is what they were short of and the hours it keeps them full; the giver's books say
/// given and their household's received and eaten, as much, with none of it in its stores; every
/// good is accounted for; the tie is written both ways; no walk home is planned; and their
/// settlement, set to household resolution meanwhile, is held Detailed.
#[test]
fn a_stranded_person_asks_a_known_household_across_and_eats_at_its_door() {
    use civ_agents::person::Flow;
    let Door {
        mut sc,
        giver,
        meat,
    } = door();
    let (first, household, a) = (sc.first, sc.household, sc.a);
    assert!(asks(&mut sc.sim, first), "they ask");
    let p = sc.sim.people().person(first).expect("them");
    assert!(p.across.is_some(), "stranded");
    assert_eq!(asking(&sc.sim, first), Some(giver));
    let door = sc.sim.people().household(giver).expect("it").home;
    assert!(
        matches!(p.act.steps[..], [Step::Walk { to }, Step::Work { .. }] if to == door),
        "to the door and no walk home: {:?}",
        p.act.steps
    );
    sc.sim.set_household_resolved([a]);
    let before = (sc.sim.people().goods_held(), sc.sim.people().flows());
    let given = flow(&sc.sim, giver, Flow::Given, meat);
    let gifts = sc
        .sim
        .people()
        .transfers
        .get(civ_agents::ledger::Channel::Gift, meat);
    until_answered(&mut sc.sim, first);
    let p = sc.sim.people().person(first).expect("them");
    assert_eq!(p.pos, door, "eaten where they stand");
    assert_eq!(p.carrying.kg, 0.0, "nothing in hand");
    let kg = flow(&sc.sim, giver, Flow::Given, meat) - given;
    let kcal = kg * sc.sim.rules().catalog.goods[meat].kcal_per_kg;
    assert!(
        (3_000.0..6_000.0).contains(&kcal),
        "a meal, the deficit made up: {kcal} kcal"
    );
    assert!(p.energy_kcal >= 0.0, "fed: {}", p.energy_kcal);
    assert!(p.satiety_until > sc.sim.now(), "and full");
    assert!((flow(&sc.sim, household, Flow::Received, meat) - kg).abs() < 1e-9);
    assert!((flow(&sc.sim, household, Flow::Eaten, meat) - kg).abs() < 1e-9);
    assert_eq!(stock(&sc.sim, household, meat), 0.0, "none at home");
    let gifts = sc
        .sim
        .people()
        .transfers
        .get(civ_agents::ledger::Channel::Gift, meat)
        - gifts;
    assert!((gifts - kg).abs() < 1e-9, "one gift: {gifts} kg");
    let gaps = civ_agents::population::unaccounted(
        sc.sim.rules().catalog.goods.len(),
        (&before.0, &before.1),
        (&sc.sim.people().goods_held(), &sc.sim.people().flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    let day = sc.sim.now().day_index();
    let ties = &sc.sim.people().ties;
    let params = &sc.sim.rules().people.ties;
    let host = sc
        .sim
        .people()
        .household(giver)
        .expect("it")
        .members
        .iter()
        .copied()
        .find(|&m| ties.known(first, m, day, params) > 0.0)
        .expect("they know who fed them");
    assert!(ties.known(host, first, day, params) > 0.0, "and are known");
    // Past the midnight the switch would take effect at.
    while sc.sim.now().day_index() == day {
        sc.sim.advance_minutes(10).expect("advances");
        assert_eq!(stock(&sc.sim, household, meat), 0.0, "none reaches home");
    }
    sc.sim.advance_minutes(1).expect("advances");
    assert!(
        sc.sim
            .people()
            .person(first)
            .expect("them")
            .across
            .is_some()
    );
    assert!(
        sc.sim.people().held_detailed().contains(&a),
        "held Detailed with a member across"
    );
}

/// Lives twenty hours from now, a minute at a time, `who` hungry throughout: how often they set
/// out to ask.
fn asks_in_twenty_hours(sim: &mut Sim, who: PermanentId) -> usize {
    let (mut times, mut last) = (0, None);
    for minute in 0..20 * 60 {
        if minute % 60 == 0 {
            let now = sim.now();
            let p = sim
                .people_mut_for_tests()
                .people
                .iter_mut()
                .map(|(_, p)| p)
                .find(|p| p.id == who)
                .expect("alive");
            p.energy_kcal = -3_000.0;
            p.satiety_until = now.plus_minutes(-60);
        }
        sim.advance_minutes(1).expect("advances");
        let p = sim.people().person(who).expect("alive");
        if asking(sim, who).is_some() && last != Some(p.act.started) {
            last = Some(p.act.started);
            times += 1;
        }
    }
    times
}

/// A refusal (the ferry brief §7.7.2; ADR-0015 §3): a household one of whose people believes the
/// asker took from it gives them nothing, counted as any ask refused so; and though they stay
/// hungry they do not ask it again that day, nor every few minutes.
#[test]
fn a_household_that_believes_the_stranded_asker_took_from_it_refuses_and_is_not_asked_again_that_day()
 {
    use civ_agents::crime::{Belief, Incident, Outcome, Source};
    use civ_agents::person::Flow;
    let Door {
        mut sc,
        giver,
        meat,
    } = door();
    let (first, household, now) = (sc.first, sc.household, sc.sim.now());
    let x = sc.sim.people().household(giver).expect("it");
    let (place, theirs) = (x.home, x.members[0]);
    let order = &mut sc.sim.people_mut_for_tests().order;
    let id = order.incidents.last().map_or(1, |i| i.id + 1);
    order.incidents.push(Incident {
        id,
        at: now,
        actor: first,
        actor_household: household,
        target: giver,
        place,
        outcome: Outcome::Taken,
        goods: Vec::new(),
        kcal: 0.0,
        seen_by: vec![theirs],
        noticed: true,
        food_days: f32::NAN,
        richer: f32::NAN,
        across: None,
    });
    order.learn(Belief {
        holder: theirs,
        incident: id,
        taker: Some(first),
        source: Source::Saw,
        from: None,
        origin: Some(theirs),
        day: now.day_index(),
    });
    let refusals = sc.sim.people().order.refusals;
    assert!(asks(&mut sc.sim, first), "they ask: they were told nothing");
    until_answered(&mut sc.sim, first);
    assert_eq!(sc.sim.people().order.refusals, refusals + 1, "refused");
    assert_eq!(flow(&sc.sim, giver, Flow::Given, meat), 0.0);
    assert!(sc.sim.people().person(first).expect("them").energy_kcal < -2_900.0);
    assert_eq!(asks_in_twenty_hours(&mut sc.sim, first), 0, "not again");
    assert_eq!(sc.sim.people().order.refusals, refusals + 1);
}

/// The giver's reserve and seed (the ferry brief §7.7.2): a household with no more food than it
/// keeps for itself, and seed besides, gives nothing; one with a little more, less than the meal
/// asked, gives that little; and neither gives seed.
#[test]
fn a_household_asked_across_keeps_its_own_reserve_and_its_seed() {
    use civ_agents::person::Flow;
    let spare = |sim: &mut Sim, giver| {
        sim.with_ctx_for_tests(|pop, ctx| pop.spare_food_for_tests(ctx, giver))
    };
    for over_kg in [0.0, 0.5] {
        let Door {
            mut sc,
            giver,
            meat,
        } = door();
        let first = sc.first;
        let seed = good(&sc.sim, "core:good/seed_grain");
        let kcal = sc.sim.rules().catalog.goods[meat].kcal_per_kg;
        assert!(over_kg * kcal < 3_000.0, "less than the meal asked");
        // The most it can hold and have no more than `over_kg` to spare, found by halving.
        let (mut low, mut high) = (0.0, 4_000.0);
        for _ in 0..40 {
            let mid = 0.5 * (low + high);
            stocked(
                &mut sc.sim,
                giver,
                &[
                    ("core:good/dried_meat", mid),
                    ("core:good/seed_grain", 500.0),
                ],
            );
            if spare(&mut sc.sim, giver) > over_kg * kcal {
                high = mid;
            } else {
                low = mid;
            }
        }
        stocked(
            &mut sc.sim,
            giver,
            &[
                ("core:good/dried_meat", low),
                ("core:good/seed_grain", 500.0),
            ],
        );
        assert!(low > 1.0, "it keeps {low} kg for itself");
        assert!((spare(&mut sc.sim, giver) - over_kg * kcal).abs() < 1.0);
        // Its own people have eaten, so none of what is over goes to them meanwhile.
        let full = sc.sim.now().plus_minutes(8 * 60);
        for (_, p) in sc.sim.people_mut_for_tests().people.iter_mut() {
            if p.household == giver {
                p.energy_kcal = 0.0;
                p.satiety_until = full;
            }
        }
        assert!(
            asks(&mut sc.sim, first),
            "what it can spare is its own to know"
        );
        until_answered(&mut sc.sim, first);
        let given = flow(&sc.sim, giver, Flow::Given, meat);
        assert!(given <= over_kg + 1e-3, "gave {given} kg of {over_kg}");
        assert!(given >= 0.5 * over_kg, "gave {given} kg of {over_kg}");
        assert_eq!(flow(&sc.sim, giver, Flow::Given, seed), 0.0, "no seed");
        assert!(stock(&sc.sim, giver, seed) > 499.0, "the seed kept");
    }
}

/// Whom a stranded person may ask (the ferry brief §7.7.2, question 6): not a household theirs
/// does not know, however near its door; the same one once its settlement is known, or once it is
/// close kin's though its settlement is not.
#[test]
fn a_stranded_person_does_not_ask_a_household_theirs_does_not_know() {
    let Door { mut sc, giver, .. } = door();
    let (first, household, b) = (sc.first, sc.household, sc.b);
    let day = sc.sim.now().day_index();
    let forget = |sim: &mut Sim| {
        let pop = sim.people_mut_for_tests();
        pop.known_places.known.remove(&household);
    };
    forget(&mut sc.sim);
    assert!(!asks(&mut sc.sim, first), "a stranger's door");
    sc.sim.people_mut_for_tests().known_places.learn(
        household,
        b,
        day,
        civ_agents::places::PlaceHow::Told,
        None,
    );
    assert!(asks(&mut sc.sim, first), "a settlement they were told of");
    // Kin, and the settlement unknown again; the ask above is over and out of mind.
    forget(&mut sc.sim);
    let theirs = sc.sim.people().household(giver).expect("it").members[0];
    let pop = sc.sim.people_mut_for_tests();
    pop.people
        .iter_mut()
        .map(|(_, p)| p)
        .find(|p| p.id == first)
        .expect("alive")
        .receipts
        .clear();
    assert!(!asks(&mut sc.sim, first), "a stranger's door again");
    let pop = sc.sim.people_mut_for_tests();
    pop.records.get_mut(&theirs).expect("a record").mother = Some(first);
    pop.forget_kin();
    assert!(asks(&mut sc.sim, first), "kin's door");
}

/// Save and load in the middle of an ask across the water (the ferry brief §7.8): saved on the
/// walk to the door, and again as they ask there, with every derived part forgotten, the world
/// loaded lives the answer and the hours after it alike.
#[test]
fn an_ask_across_saved_half_way_and_loaded_is_answered_alike() {
    use civ_agents::person::Flow;
    let Door {
        mut sc,
        giver,
        meat,
    } = door();
    let first = sc.first;
    assert!(asks(&mut sc.sim, first), "they ask");
    let step = |sim: &Sim| sim.people().person(first).expect("them").act.step;
    assert_eq!(step(&sc.sim), 0, "walking to the door");
    sc.sim.people_mut_for_tests();
    let mut walking = twin(&mut sc.sim);
    walking.people_mut_for_tests();
    while step(&sc.sim) == 0 {
        sc.sim.advance_minutes(1).expect("advances");
        walking.advance_minutes(1).expect("advances");
    }
    assert_eq!(asking(&sc.sim, first), Some(giver), "at the door");
    same(&sc.sim, &walking);
    sc.sim.people_mut_for_tests();
    walking.people_mut_for_tests();
    let mut at_door = twin(&mut sc.sim);
    at_door.people_mut_for_tests();
    for minute in 0..6 * 60 {
        for sim in [&mut sc.sim, &mut walking, &mut at_door] {
            sim.advance_minutes(1).expect("advances");
        }
        if minute % 30 == 29 {
            same(&sc.sim, &walking);
            same(&sc.sim, &at_door);
        }
    }
    assert!(flow(&at_door, giver, Flow::Given, meat) > 0.0, "given");
}

/// Food carries what its maker shed to a guest who eats it at the giver's door (the ferry brief
/// §7.7.2; ADR-0045): what a household made doses none of its own, but does someone of another,
/// by the share of the stock they ate, as if it had been given them to take away.
#[test]
fn a_meal_at_a_door_across_doses_its_guest_from_food_the_giver_made() {
    use civ_agents::contagion::Node;
    use civ_agents::person::Flow;
    let Door {
        mut sc,
        giver,
        meat,
    } = door();
    let first = sc.first;
    let made = Node::MadeFood {
        holder: giver,
        good: meat as u16,
    };
    let kg = stock(&sc.sim, giver, meat);
    sc.sim
        .people_mut_for_tests()
        .contagion
        .food_add(made, 0, 1.0, kg);
    assert!(asks(&mut sc.sim, first), "they ask");
    until_answered(&mut sc.sim, first);
    let given = flow(&sc.sim, giver, Flow::Given, meat);
    assert!(given > 0.0, "fed");
    let doses: Vec<_> = sc
        .sim
        .people()
        .contagion
        .eaten
        .iter()
        .filter(|e| e.0 == first)
        .collect();
    assert_eq!(doses.len(), 1, "one dose: {doses:?}");
    let &(_, disease, dose, source) = doses[0];
    assert_eq!((disease, source), (0, made));
    // The share eaten of the load, less what died and what the giver's people ate since.
    let share = given / kg;
    assert!(
        dose <= share * 1.001 && dose >= share * 0.9,
        "{dose} of {share}"
    );
}
