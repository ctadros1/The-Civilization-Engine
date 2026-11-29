//! Where a household that gives up goes, slice 1 (`docs/briefs/giving-up-plans.md`, the owner's
//! choices of 2026-11-28; ADR-0018 §3, §5 and ADR-0032 §1, §4 as amended): the saved state it
//! adds, and the scenes of brief §6's checklist.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::giving_up::{MoveTo, Mover, MoverState, PendingMove};
use civ_agents::places::{ExitHow, FoodHow, PlaceHow};
use civ_agents::population::{PlanView, cell_centre, cell_of};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};
use civ_world::nav::RouteResult;
use commons_persist::{DEFAULT_ZSTD_LEVEL, SaveDir, SaveKind};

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

/// World `seed` of `band` people and a neighbour of each of `neighbours`, its founding groups
/// knowing where each other camped if `known`.
fn world_knowing(seed: u64, band: u32, neighbours: &[u32], known: bool) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Giving up".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: neighbours.to_vec(),
            neighbours_known: known,
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// The households of settlement `s`, in id order, with their members.
fn households_in(sim: &Sim, s: PermanentId) -> Vec<(PermanentId, Vec<PermanentId>)> {
    let mut out: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(s) && !x.members.is_empty())
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    out.sort();
    out
}

fn temp_saves(name: &str) -> (tempfile::TempDir, SaveDir) {
    let dir = tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    (dir, saves)
}

/// A world of two settlements whose first household holds a dated impression of the second told
/// it, two exits and a move under way to the second.
fn world_with_a_move() -> (Sim, PermanentId) {
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (household, members) = households_in(&sim, a)[0].clone();
    let width = sim.map().width;
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    assert!(pop.known_places.knows(household, b));
    pop.known_places.hear_food(household, b, 0.7, day - 3);
    pop.known_places
        .learn_exit(household, 5, day - 9, ExitHow::Walked, None, width, 8);
    pop.known_places.learn_exit(
        household,
        width * 40,
        day,
        ExitHow::Told,
        Some(members[0]),
        width,
        8,
    );
    pop.moves.insert(
        household,
        PendingMove {
            to: MoveTo::Settlement(b),
            day,
            pace: 0.8,
            food_kcal: 12_345.5,
            water_kg: 4.5,
            movers: members
                .iter()
                .enumerate()
                .map(|(i, &person)| Mover {
                    person,
                    state: MoverState::ALL[i % 4],
                    carrier: i % 2 == 0,
                })
                .collect(),
        },
    );
    (sim, household)
}

#[test]
fn exits_known_moves_under_way_and_dated_impressions_save_and_load_exactly() {
    let (mut sim, household) = world_with_a_move();
    let (_dir, saves) = temp_saves("giving-up-save-");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "moving").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().known_places, sim.people().known_places);
    assert_eq!(loaded.people().moves, sim.people().moves);
    let b = sim.land().settlements[1].id;
    let k = loaded
        .people()
        .known_places
        .of(household)
        .iter()
        .find(|k| k.settlement == b)
        .copied()
        .expect("known");
    assert_eq!(
        (k.food, k.food_how),
        (Some(0.7), FoodHow::Told),
        "told, as it was"
    );
    assert_eq!(loaded.people().known_places.exits_of(household).len(), 2);
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    assert_eq!(x.len(), y.len());
    for (p, q) in x.iter().zip(&y) {
        assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
    }
}

#[test]
fn a_schema_220_save_dates_its_impressions_by_the_last_visit_as_seen_and_knows_no_exit() {
    // Before schema 221 an impression had no day and was always a member's sight (the giving-up
    // brief §5): it loads dated by the last visit, else by the day the place was last known.
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let homes = households_in(&sim, a);
    let (visited, unvisited) = (homes[0].0, homes[1].0);
    {
        let pop = sim.people_mut_for_tests();
        pop.known_places.went(visited, b, 40, Some(0.25));
        pop.known_places
            .learn(unvisited, b, 50, PlaceHow::Seen, None);
        pop.known_places.saw_on_leaving(unvisited, b, 0.75, 55);
        for list in pop.known_places.known.values_mut() {
            for k in list.iter_mut() {
                // A schema-220 save held neither.
                k.food_day = None;
                k.food_how = FoodHow::Told;
            }
        }
        pop.known_places.exits.clear();
        pop.moves.clear();
    }
    let (_dir, saves) = temp_saves("giving-up-220-");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "old").expect("saves");
    let mut info =
        commons_persist::SnapshotReader::open_file(&saved.path, commons_persist::Limits::default())
            .expect("opens")
            .info()
            .clone();
    info.schema_version = persist::SCHEMA_V220;
    let (_old, old) = temp_saves("giving-up-220b-");
    let path = commons_persist::publish_file(
        old.path(),
        "g0000000001-manual.tcesave",
        &info,
        &persist::encode_sections(&sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let mut loaded = persist::load(&path, content()).expect("a schema-220 save loads");
    let known = |h: PermanentId| {
        loaded
            .people()
            .known_places
            .of(h)
            .iter()
            .find(|k| k.settlement == b)
            .copied()
            .expect("known")
    };
    let k = known(visited);
    assert_eq!((k.food_day, k.food_how), (Some(40), FoodHow::Seen));
    let k = known(unvisited);
    assert_eq!(
        k.food_day,
        Some(k.last),
        "dated by the day it was last known"
    );
    assert_eq!(k.food_how, FoodHow::Seen);
    assert!(loaded.people().known_places.exits.is_empty());
    assert!(loaded.people().moves.is_empty());
    loaded.advance_minutes(24 * 60).expect("goes on");
}

/// Advances `sim` to `before` minutes short of its next midnight.
fn to_before_midnight(sim: &mut Sim, before: i64) {
    let to = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - before;
    sim.advance_minutes(to).expect("lives");
}

/// Households `homes` out of food but `days` of grain, their people `depleted` into their bodies'
/// reserve, and the hazard of giving up at its fullest: they reconsider at the coming midnight.
fn hungry(sim: &mut Sim, homes: &[PermanentId], days: f64, depleted: f64) {
    sim.rules_mut_for_tests()
        .expect("the rules are held once")
        .people
        .household
        .leave_per_day = 1.0;
    let now = sim.now();
    let params = sim.rules().people.clone();
    let crop = sim.rules().catalog.crops[0].clone();
    let kcal_kg = sim.rules().catalog.goods[crop.good].kcal_per_kg;
    let pop = sim.people_mut_for_tests();
    let mut members = Vec::new();
    for (_, x) in pop.households.iter_mut() {
        if homes.contains(&x.id) {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[crop.good] =
                days * x.members.len() as f64 * params.household.daily_kcal_per_person / kcal_kg;
            x.stores_at = now;
            members.extend(x.members.iter().copied());
        }
    }
    for (_, p) in pop.people.iter_mut() {
        if members.contains(&p.id) {
            let reserve = civ_agents::population::reserve_kcal(p, now, &params);
            p.energy_kcal = (-depleted * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = now;
        }
    }
    sim.people_mut_for_tests().forget_views();
}

/// The core's people profile, as a scene changes it.
fn people_rules(sim: &mut Sim) -> &mut civ_agents::PeopleParams {
    &mut sim
        .rules_mut_for_tests()
        .expect("the rules are held once")
        .people
}

/// World 10's two settlements, a household of the first with two members or more, and its home:
/// it knows the second only by word, holds no impression of it, and knows no exit; it holds half
/// a day of grain and its people are a third into their bodies' reserve. Ten minutes before a
/// midnight, the hazard of giving up at its fullest.
fn scene() -> (Sim, PermanentId, PermanentId, PermanentId) {
    scene_in(10, 50)
}

/// [`scene`] in world `seed` of two bands of `band`.
fn scene_in(seed: u64, band: u32) -> (Sim, PermanentId, PermanentId, PermanentId) {
    let mut sim = world_knowing(seed, band, &[band], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (household, _) = households_in(&sim, a)
        .into_iter()
        .find(|h| h.1.len() >= 2)
        .expect("a household of two");
    to_before_midnight(&mut sim, 10);
    {
        let pop = sim.people_mut_for_tests();
        for k in pop.known_places.known.get_mut(&household).expect("knows") {
            k.how = PlaceHow::Told;
            k.food = None;
            k.food_day = None;
            k.visited = None;
        }
        pop.known_places.exits.remove(&household);
    }
    hungry(&mut sim, &[household], 0.5, 0.35);
    (sim, a, b, household)
}

/// The plans `household` may draw among now, staying covering `stay` of its need.
fn plans(sim: &mut Sim, household: PermanentId, stay: f64) -> Vec<PlanView> {
    sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, household, stay, 0.0, 0))
}

fn plan_to(plans: &[PlanView], to: MoveTo) -> Option<PlanView> {
    plans.iter().copied().find(|p| p.to == Some(to))
}

fn staying(plans: &[PlanView]) -> Option<PlanView> {
    plans.iter().copied().find(|p| p.to.is_none())
}

/// `household`'s record of `settlement`, set to an impression `fed` seen on `day`.
fn seen(sim: &mut Sim, household: PermanentId, settlement: PermanentId, fed: f32, day: i64) {
    let pop = sim.people_mut_for_tests();
    let k = pop
        .known_places
        .known
        .get_mut(&household)
        .and_then(|l| l.iter_mut().find(|k| k.settlement == settlement))
        .expect("known");
    k.food = Some(fed);
    k.food_day = Some(day);
    k.food_how = FoodHow::Seen;
}

/// Walkable edge cells of the map, nearest `from` first, with whether a walk from `from` reaches
/// each today.
fn edges(sim: &Sim, from: (f32, f32)) -> Vec<(u32, bool)> {
    let map = sim.map();
    let (w, h) = (map.width, map.height);
    let mut cells: Vec<u32> = (0..w)
        .step_by(24)
        .flat_map(|x| [x, (h - 1) * w + x])
        .chain((0..h).step_by(24).flat_map(|y| [y * w, y * w + w - 1]))
        .filter(|&c| sim.nav().walkable(c as usize))
        .collect();
    let at = |c: u32| cell_centre(map, c as usize);
    cells.sort_by(|&a, &b| {
        let d = |c: u32| {
            let p = at(c);
            (p.0 - from.0).hypot(p.1 - from.1)
        };
        d(a).total_cmp(&d(b)).then(a.cmp(&b))
    });
    let start = cell_of(map, from);
    cells
        .into_iter()
        .map(|c| {
            let routed = sim
                .nav()
                .route(&map.elevation, start, c as usize, &|_| 0.0, 2_000_000);
            (c, matches!(routed, RouteResult::Found(_)))
        })
        .collect()
}

/// `household` knows an exit at edge cell `cell`, walked.
fn knows_exit(sim: &mut Sim, household: PermanentId, cell: u32) {
    let (day, width) = (sim.now().day_index(), sim.map().width);
    sim.people_mut_for_tests().known_places.learn_exit(
        household,
        cell,
        day,
        ExitHow::Walked,
        None,
        width,
        1,
    );
}

fn home_of(sim: &Sim, household: PermanentId) -> (f32, f32) {
    sim.people().household(household).expect("lives").home
}

/// A place it knows of only by word is weighed at the prior (brief §3.3), not refused: in run
/// 124 every household that knew Sedgestead only so left the map, its pull exactly zero.
#[test]
fn a_village_known_only_by_word_is_weighed_at_the_prior_not_refused() {
    let (mut sim, _, b, household) = scene();
    let gp = sim.rules().people.giving_up.clone();
    let word = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b))
        .expect("weighed, not refused");
    assert!(word.share > 0.05, "drawn at times: {word:?}");
    // An impression of exactly the prior's mean, seen today, is the same belief on average
    // and a narrower one: the same score, a less pessimistic reading.
    let day = sim.now().day_index();
    seen(&mut sim, household, b, gp.prior_fed as f32, day);
    let at_prior =
        plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("weighed");
    assert!(
        (word.value - at_prior.value).abs() < 1e-6,
        "{word:?} {at_prior:?}"
    );
    assert!(word.pessimistic < at_prior.pessimistic);
    // And word is not zero food: a place seen to have none scores lower.
    seen(&mut sim, household, b, 0.0, day);
    let none = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("weighed");
    assert!(none.value < word.value);
}

#[test]
fn an_old_good_impression_counts_less_than_a_fresh_one() {
    let (mut sim, _, b, household) = scene();
    let day = sim.now().day_index();
    let word = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("weighed");
    seen(&mut sim, household, b, 0.95, day - 400);
    let old = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("weighed");
    seen(&mut sim, household, b, 0.95, day - 2);
    let fresh = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("weighed");
    assert!(
        fresh.value > old.value && old.value > word.value,
        "{fresh:?} {old:?} {word:?}"
    );
    assert!(fresh.pessimistic > old.pessimistic);
}

#[test]
fn a_household_whose_staying_looks_better_mostly_stays() {
    // Staying covers 30 % of the need to its harvest; the place, known by word, less. The chance
    // of staying is high, not certain, and the draws keyed on the household follow it.
    let (mut sim, _, b, household) = scene();
    let views = plans(&mut sim, household, 0.3);
    let stay = staying(&views).expect("staying is a plan");
    let go = plan_to(&views, MoveTo::Settlement(b)).expect("the place is a plan");
    assert!(stay.share > 0.5 && go.share > 0.0, "{views:?}");
    let draws = 2_000u64;
    let stayed = sim.with_ctx_for_tests(|pop, ctx| {
        (0..draws)
            .filter(|&pass| {
                pop.give_up_plan_for_tests(ctx, household, 0.3, 0.0, pass) == (None, false)
            })
            .count()
    });
    let share = stayed as f64 / draws as f64;
    assert!(
        (share - stay.share).abs() < 0.03,
        "{share} stayed against {}",
        stay.share
    );
}

#[test]
fn staying_not_believed_viable_is_still_drawn_while_it_passes_the_survival_screen() {
    let (mut sim, _, b, household) = scene();
    // Staying covers a tenth: not viable, but within the margin of the best.
    let views = plans(&mut sim, household, 0.1);
    let stay = staying(&views).expect("staying passes");
    assert!(!stay.viable && stay.share > 0.0, "{views:?}");
    // A place where it would be fed as a resident, seen so today: staying with nothing is
    // survival-dominated and dropped.
    people_rules(&mut sim).giving_up.stranger_access = 1.0;
    let day = sim.now().day_index();
    seen(&mut sim, household, b, 1.0, day);
    let views = plans(&mut sim, household, 0.0);
    assert!(staying(&views).is_none(), "{views:?}");
    assert_eq!(views.len(), 1);
}

#[test]
fn a_household_that_cannot_carry_its_young_stays_and_goes_hungry() {
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let now = sim.now();
    let young = sim.rules().people.giving_up.walking_age_years;
    let (household, members) = households_in(&sim, a)
        .into_iter()
        .find(|(_, m)| {
            m.iter().any(|&p| {
                sim.people()
                    .person(p)
                    .is_some_and(|q| q.age_years(now) < young)
            })
        })
        .expect("a household with a child too young to walk");
    to_before_midnight(&mut sim, 10);
    hungry(&mut sim, &[household], 0.5, 0.35);
    // Loads of 1 kg a carrier: no child can be carried.
    people_rules(&mut sim).household.carry_kg = 1.0;
    let views = plans(&mut sim, household, 0.0);
    assert!(
        plan_to(&views, MoveTo::Settlement(b)).is_none(),
        "{views:?}"
    );
    assert_eq!(views.len(), 1, "only staying");
    sim.advance_minutes(20).expect("lives");
    assert!(!sim.people().moves.contains_key(&household));
    let t = sim.people().giving_up_tally;
    assert!(t.trapped >= 1);
    // Counted under carrying, and the reasons sum to the screened out.
    assert!(t.screened.carry >= 1, "{t:?}");
    assert_eq!(t.screened_out, t.screened.total(), "{t:?}");
    sim.advance_minutes(24 * 60).expect("lives");
    for m in &members {
        let p = sim.people().person(*m).expect("alive");
        assert_eq!(
            sim.people()
                .household(p.household)
                .and_then(|x| x.settlement),
            Some(a)
        );
    }
    assert!(sim.people().residence_problems().is_empty());
}

/// A walkable cell on the map's edge a walk from `from` cannot reach today, and one it can,
/// nearest first.
fn across_and_near(sim: &Sim, from: (f32, f32)) -> (u32, u32) {
    let e = edges(sim, from);
    let across = e.iter().find(|x| !x.1).expect("an edge beyond the river").0;
    (across, near_edge(sim, from))
}

/// The walkable cell on the map's edge nearest `from` that a walk from it reaches today.
fn near_edge(sim: &Sim, from: (f32, f32)) -> u32 {
    edges(sim, from)
        .iter()
        .find(|x| x.1)
        .expect("a reachable edge")
        .0
}

#[test]
fn a_village_beyond_an_unfordable_river_is_not_a_plan() {
    // World 2's two camps stand on either bank of the trunk river, which nobody can wade: the
    // second is no plan, whatever is believed of it, though it lies a short walk away in a straight
    // line. Set on this bank (its hearth moved beside the first's), it is one.
    let (mut sim, a, b, household) = scene_in(2, 30);
    let day = sim.now().day_index();
    seen(&mut sim, household, b, 1.0, day);
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_none());
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == a)
        .expect("a")
        .hearth_m;
    let at = sim
        .land()
        .settlements
        .iter()
        .position(|s| s.id == b)
        .expect("b");
    let there = sim.land().settlements[at].hearth_m;
    sim.land_mut_for_tests().settlements[at].hearth_m = (hearth.0 + 200.0, hearth.1);
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_some());
    sim.land_mut_for_tests().settlements[at].hearth_m = there;
}

#[test]
fn a_ford_flooded_today_closes_the_plan_and_opens_when_the_water_falls() {
    // A strip of ground between the two settlements, from edge to edge, under 2 m of water today
    // (deeper than the 0.5 m a walk can cross): no way to the second; when it falls, one again.
    let (mut sim, a, b, household) = scene();
    let (pa, pb) = (
        sim.land()
            .settlements
            .iter()
            .find(|s| s.id == a)
            .expect("a")
            .hearth_m,
        sim.land()
            .settlements
            .iter()
            .find(|s| s.id == b)
            .expect("b")
            .hearth_m,
    );
    let before = sim.land().flood_depths.clone();
    let (mid, dir) = (
        ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0),
        (pb.0 - pa.0, pb.1 - pa.1),
    );
    let len = dir.0.hypot(dir.1);
    let cell = sim.map().cell_size_m;
    let (w, h) = (sim.map().width as usize, sim.map().height as usize);
    {
        let land = sim.land_mut_for_tests();
        if land.flood_depths.len() != w * h {
            land.flood_depths = vec![0.0; w * h];
        }
        for c in 0..w * h {
            let p = (((c % w) as f32 + 0.5) * cell, ((c / w) as f32 + 0.5) * cell);
            let along = ((p.0 - mid.0) * dir.0 + (p.1 - mid.1) * dir.1) / len;
            if along.abs() < 2.0 * cell {
                land.flood_depths[c] = 2.0;
            }
        }
        land.flood_revision = land.flood_revision.wrapping_add(1);
    }
    sim.lay_decks_for_tests();
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_none());
    {
        let land = sim.land_mut_for_tests();
        land.flood_depths = before;
        land.flood_revision = land.flood_revision.wrapping_add(1);
    }
    sim.lay_decks_for_tests();
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_some());
}

#[test]
fn off_the_map_only_when_no_known_place_is_believed_viable() {
    let (mut sim, _, b, household) = scene();
    let near = near_edge(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, near);
    // Known by word only, the place is not believed viable: the exit is weighed beside it.
    let views = plans(&mut sim, household, 0.0);
    assert!(plan_to(&views, MoveTo::Exit(near)).is_some(), "{views:?}");
    // Seen fed today, with a resident's access, it is: the exit is not weighed at all, though
    // what lies beyond the map is believed better still (so no survival screen keeps it out).
    {
        let g = &mut people_rules(&mut sim).giving_up;
        g.stranger_access = 1.0;
        g.viable_coverage = 0.4;
        g.outside_fed = 0.95;
        g.outside_weight = 20.0;
    }
    let day = sim.now().day_index();
    seen(&mut sim, household, b, 1.0, day);
    let views = plans(&mut sim, household, 0.0);
    assert!(plan_to(&views, MoveTo::Settlement(b)).is_some_and(|p| p.viable));
    assert!(plan_to(&views, MoveTo::Exit(near)).is_none(), "{views:?}");
    // Nor when staying is believed viable.
    seen(&mut sim, household, b, 0.0, day);
    let views = plans(&mut sim, household, 0.8);
    assert!(plan_to(&views, MoveTo::Exit(near)).is_none(), "{views:?}");
}

#[test]
fn a_viable_village_beyond_a_day_keeps_the_household_from_the_edge_and_it_stays() {
    let (mut sim, a, b, household) = scene();
    let near = near_edge(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, near);
    {
        let g = &mut people_rules(&mut sim).giving_up;
        g.stranger_access = 1.0;
        g.viable_coverage = 0.4;
        // A day's walk of three minutes: the place lies beyond it.
        g.walk_hours_day = 0.05;
        // Beyond the map believed better still: only the place's viability keeps the household
        // from the edge.
        g.outside_fed = 0.95;
        g.outside_weight = 20.0;
    }
    let day = sim.now().day_index();
    seen(&mut sim, household, b, 1.0, day);
    // The whole first settlement is out of food: none of it could spare this household any.
    let homes: Vec<PermanentId> = households_in(&sim, a).iter().map(|h| h.0).collect();
    hungry(&mut sim, &homes, 0.5, 0.35);
    let views = plans(&mut sim, household, 0.0);
    let there = plan_to(&views, MoveTo::Settlement(b)).expect("still a plan");
    assert!(!there.within && there.viable, "{there:?}");
    assert!(
        plan_to(&views, MoveTo::Exit(near)).is_none(),
        "it keeps them from the edge"
    );
    sim.advance_minutes(20).expect("lives");
    assert!(
        sim.people().giving_up_tally.held_by_bound >= 1,
        "{:?}",
        sim.people().giving_up_tally
    );
    assert!(!sim.people().moves.contains_key(&household));
    sim.advance_minutes(12 * 60).expect("lives");
    assert_eq!(
        sim.people().household(household).and_then(|x| x.settlement),
        Some(a)
    );
    assert!(
        sim.people().records.values().all(|r| r.left.is_none()),
        "nobody left the map while a place was believed viable"
    );
}

#[test]
fn with_no_known_exit_and_no_viable_place_a_household_stays() {
    // World 2: the only place it knows lies across the river.
    let (mut sim, _, b, household) = scene_in(2, 30);
    let views = plans(&mut sim, household, 0.0);
    assert!(plan_to(&views, MoveTo::Settlement(b)).is_none());
    assert_eq!(views.len(), 1, "staying alone: {views:?}");
    let stayed = sim.with_ctx_for_tests(|pop, ctx| {
        (0..50)
            .all(|pass| pop.give_up_plan_for_tests(ctx, household, 0.0, 0.0, pass) == (None, false))
    });
    assert!(stayed);
}

#[test]
fn an_edge_nobody_walked_or_heard_of_is_not_an_exit() {
    // The grid routes to every edge; with none known and no viable place, no exit is weighed.
    let (mut sim, _, _, household) = scene();
    let views = plans(&mut sim, household, 0.0);
    assert!(
        views.iter().all(|p| !matches!(p.to, Some(MoveTo::Exit(_)))),
        "{views:?}"
    );
    assert!(views.iter().all(|p| !p.viable));
}

#[test]
fn an_edge_across_water_is_not_an_exit() {
    // World 2: the trunk river cuts the valley; an edge beyond it is no way out, the nearest that
    // can be walked to is.
    let (mut sim, _, _, household) = scene_in(2, 30);
    let (across, near) = across_and_near(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, across);
    knows_exit(&mut sim, household, near);
    let views = plans(&mut sim, household, 0.0);
    assert!(plan_to(&views, MoveTo::Exit(across)).is_none(), "{views:?}");
    assert!(plan_to(&views, MoveTo::Exit(near)).is_some(), "{views:?}");
}

#[test]
fn an_exit_told_at_the_hearth_becomes_known() {
    let mut sim = world_knowing(10, 50, &[50], true);
    let a = sim.land().settlements[0].id;
    let homes = households_in(&sim, a);
    let teller = homes[0].0;
    let near = near_edge(&sim, home_of(&sim, teller));
    {
        let pop = sim.people_mut_for_tests();
        for (h, _) in &homes {
            pop.known_places.exits.remove(h);
        }
    }
    knows_exit(&mut sim, teller, near);
    people_rules(&mut sim).places.share_told = 1.0;
    sim.advance_minutes(2 * 24 * 60).expect("lives");
    let pop = sim.people();
    let told: Vec<_> = homes[1..]
        .iter()
        .flat_map(|(h, _)| pop.known_places.exits_of(*h).iter().copied())
        .filter(|e| e.how == ExitHow::Told)
        .collect();
    assert!(!told.is_empty(), "word of it went round the hearth");
    assert!(told.iter().all(|e| e.from.is_some()));
}

#[test]
fn too_little_food_for_the_walk_rules_the_plan_out() {
    let (mut sim, _, b, household) = scene();
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_some());
    hungry(&mut sim, &[household], 0.0, 0.35);
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_none());
}

/// The run report says why households stay (the giving-up follow-up of 2026-11-29: in slice 1's
/// run 225 of 227 households that stayed had no other feasible plan, and the screen's count
/// alone could not say which test held them).
#[test]
fn a_plan_ruled_out_for_the_walk_s_food_is_counted_under_provisions() {
    let (mut sim, _, _, household) = scene();
    hungry(&mut sim, &[household], 0.0, 0.35);
    let before = sim.people().giving_up_tally.screened.provisions;
    sim.advance_minutes(20).expect("lives");
    let t = sim.people().giving_up_tally;
    assert!(t.screened.provisions > before, "{t:?}");
    assert_eq!(t.screened_out, t.screened.total(), "{t:?}");
}

#[test]
fn a_household_knowing_no_place_and_no_exit_is_counted_trapped_unaware() {
    let (mut sim, _, _, household) = scene();
    sim.people_mut_for_tests().known_places.forget(household);
    let before = sim.people().giving_up_tally;
    sim.advance_minutes(20).expect("lives");
    let t = sim.people().giving_up_tally;
    assert!(t.reconsidered > before.reconsidered, "{t:?}");
    assert!(t.trapped_unaware > before.trapped_unaware, "{t:?}");
    assert!(t.trapped_unaware <= t.trapped, "{t:?}");
}

#[test]
fn a_plan_s_score_falls_with_the_walk_s_food_only_through_coverage() {
    // Carriers working twice as hard burn twice the walk's food: the plan scores lower, and by
    // exactly what its coverage loses (the walk's food is charged once, brief §3.3).
    let (mut sim, _, b, household) = scene();
    let gp = sim.rules().people.giving_up.clone();
    let belief = civ_agents::giving_up::FoodBelief {
        mean: gp.prior_fed,
        weight: gp.prior_weight,
    };
    let (mean, low) = (belief.mean, belief.quantile(gp.viable_quantile));
    let other = |v: &PlanView| {
        // Recover what it carries from the pessimistic coverage, then the part of the score that
        // is not coverage.
        let g = gp.stranger_access;
        let own = (v.pessimistic - low * g) / (1.0 - low * g);
        v.value - civ_agents::giving_up::coverage(own, mean, g)
    };
    let light = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("plan");
    let def = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.behavior == civ_agents::Behavior::Move)
        .expect("moving house");
    sim.rules_mut_for_tests()
        .expect("held once")
        .catalog
        .activities[def]
        .par *= 2.0;
    let heavy = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("plan");
    assert!(heavy.value < light.value, "{heavy:?} {light:?}");
    assert!(
        (other(&heavy) - other(&light)).abs() < 1e-9,
        "{heavy:?} {light:?}"
    );
}

/// Households `homes` hold `days` of grain and nothing else: enough that they do not weigh
/// giving up (more than a day's need) and none to spare (under twice the days they keep).
fn nothing_to_spare(sim: &mut Sim, homes: &[PermanentId], days: f64) {
    let now = sim.now();
    let need = sim.rules().people.household.daily_kcal_per_person;
    let crop = sim.rules().catalog.crops[0].clone();
    let kcal_kg = sim.rules().catalog.goods[crop.good].kcal_per_kg;
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if homes.contains(&x.id) {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[crop.good] = days * x.members.len() as f64 * need / kcal_kg;
            x.stores_at = now;
        }
    }
}

/// World 10 ten minutes before a midnight: a household of the first settlement with a child
/// too young to walk, out of food but half a day's grain, its people a third into their reserve,
/// with nothing its neighbours could spare it (they hold two days each), and a fresh sight of the
/// second settlement well fed, where it would be fed as a resident is: the second is the only plan
/// that passes the survival screen, so it goes there.
fn moving_scene() -> (Sim, PermanentId, PermanentId, PermanentId, Vec<PermanentId>) {
    let (mut sim, a, b, _) = scene();
    let now = sim.now();
    let young = sim.rules().people.giving_up.walking_age_years;
    let homes = households_in(&sim, a);
    let (household, members) = homes
        .iter()
        .find(|(_, m)| {
            m.len() >= 3
                && m.iter().any(|&p| {
                    sim.people()
                        .person(p)
                        .is_some_and(|q| q.age_years(now) < young)
                })
        })
        .cloned()
        .expect("a household with a child too young to walk");
    let others: Vec<PermanentId> = homes
        .iter()
        .map(|h| h.0)
        .filter(|&h| h != household)
        .collect();
    nothing_to_spare(&mut sim, &others, 2.0);
    hungry(&mut sim, &[household], 0.5, 0.35);
    {
        let g = &mut people_rules(&mut sim).giving_up;
        g.stranger_access = 1.0;
        g.viable_coverage = 0.4;
    }
    let day = sim.now().day_index();
    seen(&mut sim, household, b, 1.0, day);
    (sim, a, b, household, members)
}

/// The activity index of moving house.
fn move_def(sim: &Sim) -> u16 {
    sim.rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.behavior == civ_agents::Behavior::Move)
        .expect("moving house") as u16
}

fn settlement_of(sim: &Sim, person: PermanentId) -> Option<PermanentId> {
    let pop = sim.people();
    pop.person(person)
        .and_then(|p| pop.household(p.household))
        .and_then(|x| x.settlement)
}

/// Advances `sim` to `minute` of its day.
fn to_minute(sim: &mut Sim, minute: i64) {
    let to = (minute - sim.now().minute_of_day()).rem_euclid(24 * 60);
    sim.advance_minutes(to).expect("lives");
}

#[test]
fn a_moving_household_walks_the_day_carrying_its_young_and_arrives_depleted() {
    let (mut sim, a, b, household, members) = moving_scene();
    sim.advance_minutes(20).expect("lives");
    let m = sim
        .people()
        .moves
        .get(&household)
        .cloned()
        .expect("it chose to move");
    assert_eq!(m.to, MoveTo::Settlement(b));
    assert!(
        m.movers.iter().any(|v| !v.carrier),
        "its youngest are carried"
    );
    assert!(m.movers.iter().any(|v| v.carrier));
    // Nothing changes at midnight: they still live at home, with all they had.
    assert!(members.iter().all(|&p| settlement_of(&sim, p) == Some(a)));
    let params = sim.rules().people.clone();
    let reserve_drawn = |sim: &Sim, p: PermanentId| {
        let q = sim.people().person(p).expect("lives");
        civ_agents::population::depleted(q, sim.now(), &params)
    };
    let start: Vec<f64> = members.iter().map(|&p| reserve_drawn(&sim, p)).collect();
    // Under way, every member walks with the move, at its pace; carriers at its effort.
    let def = move_def(&sim);
    let par = sim.rules().catalog.activities[usize::from(def)].par;
    let mut seen_walking = false;
    for _ in 0..(16 * 6) {
        sim.advance_minutes(10).expect("lives");
        let pop = sim.people();
        if !pop.moves.contains_key(&household) {
            break;
        }
        for v in &pop.moves[&household].movers {
            let p = pop.person(v.person).expect("lives");
            if v.state == MoverState::Going && p.trip.is_some() && p.act.def == def {
                seen_walking = true;
                let rate = civ_agents::population::burn_rate(
                    p,
                    sim.now(),
                    &params,
                    if v.carrier {
                        par
                    } else {
                        params.giving_up.carried_par
                    },
                );
                assert!(
                    (p.burn_kcal_min - rate).abs() < 1e-3,
                    "{} burns {}",
                    v.person,
                    p.burn_kcal_min
                );
            }
        }
    }
    assert!(seen_walking, "they walked");
    assert!(
        !sim.people().moves.contains_key(&household),
        "the move ended within the day"
    );
    assert!(sim.now().minute_of_day() < 22 * 60, "and before dark");
    for (i, &p) in members.iter().enumerate() {
        assert_eq!(settlement_of(&sim, p), Some(b), "{p} arrived");
        assert!(
            reserve_drawn(&sim, p) >= start[i] - 1e-9,
            "{p} spent on the walk"
        );
    }
    let pop = sim.people();
    assert_eq!(pop.giving_up_tally.moved, 1);
    assert!(
        pop.records[&members[0]]
            .residence
            .last()
            .is_some_and(|s| s.why == civ_agents::ResidenceWhy::Moved)
    );
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
    assert!(pop.move_problems().is_empty());
}

#[test]
fn what_it_cannot_carry_is_left_and_booked() {
    let (mut sim, _, b, household, members) = moving_scene();
    let stone = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/stone")
        .expect("stone");
    sim.people_mut_for_tests()
        .households
        .iter_mut()
        .find(|(_, x)| x.id == household)
        .expect("lives")
        .1
        .stores[stone] = 600.0;
    let goods = sim.rules().catalog.goods.len();
    let (held_before, flows_before) = (sim.people().goods_held(), sim.people().flows());
    sim.advance_minutes(20).expect("lives");
    assert!(sim.people().moves.contains_key(&household));
    // To the minute it arrives.
    while sim.people().moves.contains_key(&household) {
        sim.advance_minutes(1).expect("lives");
    }
    let pop = sim.people();
    let p = pop.person(members[0]).expect("lives");
    let x = pop.household(p.household).expect("its new household");
    assert_eq!(x.settlement, Some(b));
    let carried: f64 = x.stores.iter().sum();
    let capacity = members.len() as f64 * sim.rules().people.household.carry_kg;
    assert!(
        carried <= capacity,
        "{carried} kg carried by {} people",
        members.len()
    );
    assert!(x.stores[stone] < 600.0);
    let flows = pop.flows();
    let left = flows.get(civ_agents::person::Flow::Abandoned, stone);
    assert!(
        left > 0.0 && (left + x.stores[stone] - 600.0).abs() < 1e-6,
        "{left} kg of stone left"
    );
    assert!(pop.giving_up_tally.abandoned_kg >= left);
    let gaps = civ_agents::population::unaccounted(
        goods,
        (&held_before, &flows_before),
        (&pop.goods_held(), &flows),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
}

/// World 10, a household of the first settlement that knows no other place and an edge a walk
/// from its home reaches, hungry as in [`moving_scene`], believing well of what lies beyond the
/// map: it leaves by that edge.
fn leaving_scene() -> (Sim, PermanentId, Vec<PermanentId>, u32) {
    let (mut sim, a, _, household, members) = moving_scene();
    let near = near_edge(&sim, home_of(&sim, household));
    {
        let pop = sim.people_mut_for_tests();
        pop.known_places.known.remove(&household);
    }
    knows_exit(&mut sim, household, near);
    {
        let g = &mut people_rules(&mut sim).giving_up;
        g.outside_fed = 0.99;
        g.outside_weight = 20.0;
    }
    let _ = a;
    (sim, household, members, near)
}

#[test]
fn a_household_leaving_walks_to_the_exit_and_is_booked_there() {
    let (mut sim, household, members, near) = leaving_scene();
    sim.advance_minutes(20).expect("lives");
    let midnight = sim.now();
    assert_eq!(
        sim.people().moves.get(&household).map(|m| m.to),
        Some(MoveTo::Exit(near))
    );
    // Nobody is gone at midnight: they walk there first.
    assert!(members.iter().all(|&p| sim.people().person(p).is_some()));
    to_minute(&mut sim, 23 * 60);
    let pop = sim.people();
    for &p in &members {
        let r = &pop.records[&p];
        let left = r.left.expect("left the map");
        assert!(
            left.minutes() > midnight.minutes() + 4 * 60,
            "{p} walked there first"
        );
        assert_eq!(
            r.residence.last().map(|s| s.why),
            Some(civ_agents::ResidenceWhy::LeftMap)
        );
    }
    assert!(pop.household(household).is_none());
    assert_eq!(pop.giving_up_tally.left_map, 1);
    let flows = pop.flows();
    let departed: f64 = (0..sim.rules().catalog.goods.len())
        .map(|g| flows.get(civ_agents::person::Flow::Departed, g))
        .sum();
    assert!(departed > 0.0, "it took what it carried");
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    let (_dir, saves) = temp_saves("giving-up-alike-");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "alike").expect("saves");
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
fn a_world_saved_while_a_household_walks_to_its_refuge_goes_on_alike() {
    let (mut sim, _, _, household, _) = moving_scene();
    sim.advance_minutes(20).expect("lives");
    let def = move_def(&sim);
    // To the first hour someone of it is on the way.
    let mut walking = false;
    for _ in 0..(16 * 6) {
        sim.advance_minutes(10).expect("lives");
        let pop = sim.people();
        walking = pop.moves.get(&household).is_some_and(|m| {
            m.movers.iter().any(|v| {
                v.state == MoverState::Going
                    && pop
                        .person(v.person)
                        .is_some_and(|p| p.act.def == def && p.trip.is_some())
            })
        });
        if walking {
            break;
        }
    }
    assert!(walking);
    saves_and_goes_on_alike(&mut sim, 8 * 60);
    assert!(
        !sim.people().moves.contains_key(&household),
        "it arrived in both"
    );
}

#[test]
fn a_world_saved_while_a_household_walks_to_an_exit_goes_on_alike() {
    let (mut sim, household, members, _) = leaving_scene();
    sim.advance_minutes(20).expect("lives");
    let def = move_def(&sim);
    let mut walking = false;
    for _ in 0..(16 * 6) {
        sim.advance_minutes(10).expect("lives");
        let pop = sim.people();
        walking = members
            .iter()
            .filter_map(|&p| pop.person(p))
            .any(|p| p.act.def == def && p.trip.is_some());
        if walking {
            break;
        }
    }
    assert!(walking && sim.people().moves.contains_key(&household));
    saves_and_goes_on_alike(&mut sim, 8 * 60);
}

#[test]
fn a_world_saved_at_the_midnight_a_household_reconsidered_goes_on_alike() {
    let (mut sim, _, _, household, _) = moving_scene();
    sim.advance_minutes(11).expect("lives");
    assert_eq!(sim.now().minute_of_day(), 1);
    assert!(sim.people().moves.contains_key(&household));
    saves_and_goes_on_alike(&mut sim, 20 * 60);
}

/// [`moving_scene`] just past the midnight its household chose to move, saved there.
fn saved_at_the_move(dir: &Path) -> std::path::PathBuf {
    let (mut sim, _, _, household, _) = moving_scene();
    sim.advance_minutes(10).expect("lives");
    assert_eq!(sim.now().minute_of_day(), 0);
    assert!(sim.people().moves.contains_key(&household));
    let saves = SaveDir::create(dir, civ_schema::SAVE_EXTENSION).expect("dir");
    persist::save(&mut sim, &saves, SaveKind::Manual, "the move")
        .expect("saves")
        .path
}

fn assert_same(what: &str, a: &Sim, b: &Sim) {
    let (x, y) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(x.len(), y.len());
    let differ: Vec<String> = x
        .iter()
        .zip(&y)
        .filter(|(p, q)| p.tag != persist::SECTION_META && p.bytes != q.bytes)
        .map(|(p, _)| p.tag.to_string())
        .collect();
    assert!(differ.is_empty(), "{what}: sections differ: {differ:?}");
}

#[test]
fn a_move_lives_the_same_by_the_day_at_once_or_through_an_accelerated_day() {
    // Gate A over the move (ADR-0011 §2, ADR-0032 §3): thirty one-day advances end where one
    // thirty-day advance does, and a day at Max without approximations, then Detailed, where
    // Detailed throughout does.
    use civ_sim::{Approximations, Mode};
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = saved_at_the_move(dir.path());
    let load = || persist::load(&start, content()).expect("loads");
    let mut once = load();
    once.advance_minutes(30 * 24 * 60).expect("lives");
    let mut daily = load();
    for _ in 0..30 {
        daily.advance_minutes(24 * 60).expect("lives");
    }
    assert_same("thirty days one at a time", &once, &daily);
    let live_at = |sim: &mut Sim, speed: f32, days: i64| {
        sim.set_speed(speed).expect("a speed");
        let until = sim.now().minutes() + days * 24 * 60;
        while sim.now().minutes() < until {
            sim.advance_real(1.0).expect("advances");
        }
    };
    let mut mixed = load();
    mixed.set_approximations(Approximations::NONE);
    mixed.set_paused(false);
    live_at(&mut mixed, civ_sim::SPEED_MAX, 1);
    assert_eq!(mixed.mode(), Mode::Accelerated);
    live_at(&mut mixed, 10.0 * civ_sim::SPEED_1X, 1);
    assert_eq!(mixed.mode(), Mode::Detailed);
    let mut detailed = load();
    detailed.set_paused(false);
    live_at(&mut detailed, 10.0 * civ_sim::SPEED_1X, 2);
    assert_same("a day at Max, then Detailed", &mixed, &detailed);
    assert!(mixed.people().moves.is_empty() && mixed.people().giving_up_tally.moved == 1);
}

#[test]
fn a_move_under_way_holds_both_settlements_detailed_through_a_switch_at_its_midnight() {
    // Both settlements set household-resolved at the midnight of the move: both are held
    // Detailed while it is under way (ADR-0032 §1 as amended), and it arrives.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let start = saved_at_the_move(dir.path());
    let mut sim = persist::load(&start, content()).expect("loads");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let household = *sim.people().moves.keys().next().expect("a move");
    let members = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .clone();
    // Held for the next midnight; the move was decided at this one, so live a day to it first.
    sim.set_household_resolved([a, b]);
    sim.advance_minutes(1).expect("lives");
    let pop = sim.people();
    assert!(
        pop.held_detailed().contains(&a) && pop.held_detailed().contains(&b),
        "{:?}",
        pop.held_detailed()
    );
    to_minute(&mut sim, 23 * 60);
    assert!(
        members.iter().all(|&p| settlement_of(&sim, p) == Some(b)),
        "it arrived"
    );
    assert!(sim.people().residence_problems().is_empty());
}

/// Floods (2 m deep, today only) the cells of `sim` that `wet` picks, and lays the walking grid
/// again.
fn flood(sim: &mut Sim, wet: impl Fn((f32, f32)) -> bool) {
    let cell = sim.map().cell_size_m;
    let (w, h) = (sim.map().width as usize, sim.map().height as usize);
    let land = sim.land_mut_for_tests();
    if land.flood_depths.len() != w * h {
        land.flood_depths = vec![0.0; w * h];
    }
    for c in 0..w * h {
        let p = (((c % w) as f32 + 0.5) * cell, ((c / w) as f32 + 0.5) * cell);
        if wet(p) {
            land.flood_depths[c] = 2.0;
        }
    }
    land.flood_revision = land.flood_revision.wrapping_add(1);
    sim.lay_decks_for_tests();
}

#[test]
fn a_detour_makes_the_nearer_village_the_longer_walk() {
    // World 10 of three settlements. The nearer of the other two in a straight line is ringed by
    // water today, open only on its far side: the walk round to it is longer than the walk to the
    // farther one, which the straight line (moving's `walk_hours`) cannot see.
    let mut sim = world_knowing(10, 40, &[40, 40], true);
    let s: Vec<(PermanentId, (f32, f32))> = sim
        .land()
        .settlements
        .iter()
        .map(|x| (x.id, x.hearth_m))
        .collect();
    assert_eq!(s.len(), 3);
    let (household, _) = households_in(&sim, s[0].0)
        .into_iter()
        .find(|h| h.1.len() >= 2)
        .expect("a household of two");
    to_before_midnight(&mut sim, 10);
    hungry(&mut sim, &[household], 1.5, 0.35);
    let home = home_of(&sim, household);
    let dist = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1);
    let (near, far) = if dist(home, s[1].1) < dist(home, s[2].1) {
        (s[1], s[2])
    } else {
        (s[2], s[1])
    };
    let walk = |sim: &mut Sim, to: PermanentId| {
        plan_to(&plans(sim, household, 0.0), MoveTo::Settlement(to))
            .expect("a plan")
            .walk_min
    };
    let open = (walk(&mut sim, near.0), walk(&mut sim, far.0));
    assert!(
        open.0 < open.1,
        "the nearer is the shorter walk on open ground: {open:?}"
    );
    let r = 0.45 * dist(home, near.1).min(dist(far.1, near.1));
    let away = (
        (near.1.0 - home.0) / dist(home, near.1),
        (near.1.1 - home.1) / dist(home, near.1),
    );
    flood(&mut sim, |p| {
        let d = dist(p, near.1);
        let toward = ((p.0 - near.1.0) * away.0 + (p.1 - near.1.1) * away.1) / d.max(1e-3);
        (r..r + 24.0).contains(&d) && toward < 0.7
    });
    let ringed = (walk(&mut sim, near.0), walk(&mut sim, far.0));
    assert!(
        ringed.0 > open.0,
        "a detour is a longer walk: {open:?} {ringed:?}"
    );
    assert!(
        ringed.0 > ringed.1,
        "the nearer village is the longer walk: {ringed:?} ({:.0} m against {:.0} m)",
        dist(home, near.1),
        dist(home, far.1)
    );
}
