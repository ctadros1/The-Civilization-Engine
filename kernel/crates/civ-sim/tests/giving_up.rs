//! Where a household that gives up goes, slice 1 (`docs/briefs/giving-up-plans.md`, the owner's
//! choices of 2026-11-28; ADR-0018 §3, §5 and ADR-0032 §1, §4 as amended): the saved state it
//! adds, and the scenes of brief §6's checklist.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::giving_up::{MoveTo, Mover, MoverState, PendingMove};
use civ_agents::places::{ExitHow, FoodHow, PlaceHow};
use civ_agents::population::{PlanView, cell_centre, cell_of};
use civ_content::ContentRegistry;
use civ_core::{PermanentId, SimTime};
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
///
/// The scenes written before the destination-crowding calculation weigh a place by the share fed
/// believed there and the household's access alone. Their premise is re-established here: the
/// prior spare a home (`giving_up.prior_spare_days`) is set so high that every place's room is 1
/// and a plan weighs as it did. The crowding scenes ([`crowding_world`]) keep the core's values.
fn world_knowing(seed: u64, band: u32, neighbours: &[u32], known: bool) -> Sim {
    let mut sim = crowding_world(seed, band, neighbours, known);
    people_rules(&mut sim).giving_up.prior_spare_days = ROOM_FOR_ALL;
    sim
}

/// A prior spare a home, person-days, under which any household's gap fits (a year's need of a
/// thousand people in one home).
const ROOM_FOR_ALL: f64 = 365_000.0;

/// [`world_knowing`] with the core's rules, crowding as built.
fn crowding_world(seed: u64, band: u32, neighbours: &[u32], known: bool) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Giving up".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: neighbours.to_vec(),
            neighbours_known: known,
            start_id: String::new(),
            cultures: Vec::new(),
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
            pulled: Vec::new(),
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
    // Word is held in the told slot since schema 230 (the destination-crowding calculation
    // §3.2), dated as told; the seen slot holds nothing.
    let day = sim.now().day_index();
    assert_eq!(
        (k.told_food, k.told_day, k.food),
        (Some(0.7), Some(day - 3), None),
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
    holding(sim, homes, days, depleted);
}

/// Households `homes` hold `days` of grain and nothing else, their people `depleted` into their
/// bodies' reserve; the rules unchanged.
fn holding(sim: &mut Sim, homes: &[PermanentId], days: f64, depleted: f64) {
    let grain = sim.rules().catalog.crops[0].good;
    holding_of(sim, homes, grain, days, depleted);
}

/// [`holding`], of good `good`.
fn holding_of(sim: &mut Sim, homes: &[PermanentId], good: usize, days: f64, depleted: f64) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let kcal_kg = sim.rules().catalog.goods[good].kcal_per_kg;
    let pop = sim.people_mut_for_tests();
    let mut members = Vec::new();
    for (_, x) in pop.households.iter_mut() {
        if homes.contains(&x.id) {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[good] =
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
    scene_of(world_knowing(seed, band, &[band], true))
}

/// [`scene`] in world `sim`.
fn scene_of(mut sim: Sim) -> (Sim, PermanentId, PermanentId, PermanentId) {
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
    // Old, but of this crop year: one from before the last harvest no longer counts at all (the
    // destination-crowding calculation §2.3), so the oldest of this year's is taken (it was 400
    // days, which a harvest now always parts from today).
    let crop = &sim.rules().catalog.crops[0];
    let start = civ_agents::giving_up::crop_year_start(crop);
    let old_day = day - (day - start).rem_euclid(365);
    assert!(
        day - old_day >= 30,
        "an old impression: {old_day} against {day}"
    );
    seen(&mut sim, household, b, 0.95, old_day);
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

/// The outlook's seed probe (plan §8 37, eighth item; read by no decision), now that the seed a
/// move carries is walk food (§9, 2026-12-18): a household out of food holding half a day's seed,
/// once refused the walk to its neighbour for want of walk food, now passes the provisions screen
/// on its seed; the probe counts no refusal for seed for it, records what it held in days a head,
/// weighs it again under each food set, and its walk-food variant draws what the rule draws.
#[test]
fn the_seed_probe_counts_no_walk_refused_for_seed_now_seed_is_walk_food() {
    let (mut sim, _, b, household) = scene();
    hungry(&mut sim, &[household], 0.0, 0.35);
    let seed = sim.rules().catalog.crops[0].seed_good;
    let (daily, kcal_kg) = (
        sim.rules().people.household.daily_kcal_per_person,
        sim.rules().catalog.goods[seed].kcal_per_kg,
    );
    {
        let pop = sim.people_mut_for_tests();
        let x = pop
            .households
            .iter_mut()
            .map(|(_, x)| x)
            .find(|x| x.id == household)
            .expect("the household");
        x.stores[seed] = 0.5 * x.members.len() as f64 * daily / kcal_kg;
        pop.forget_views();
    }
    // Under the rule the walk to the neighbour passes the provisions screen on its seed.
    let to_b = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b))
        .expect("the walk to the neighbour");
    assert!(to_b.walk_seed > 0.0, "{to_b:?}");
    let before = sim.people().giving_up_tally;
    sim.advance_minutes(20).expect("lives");
    let t = sim.people().giving_up_tally;
    assert!(t.reconsidered > before.reconsidered, "{t:?}");
    let p = &sim.people().seed_probe;
    assert_eq!(p.mismatched, 0);
    assert!(p.provisions_refused[0] >= p.provisions_seed_pass[0]);
    assert_eq!(
        p.provisions_refused[0] + p.provisions_refused[1],
        t.screened.provisions - before.screened.provisions,
        "every refusal at the provisions screen is seen"
    );
    let s = p
        .samples
        .iter()
        .find(|s| s.household == household)
        .expect("its reckoning is sampled");
    assert_eq!(s.why, civ_agents::population::SeedWhy::Hazard);
    assert!(s.food_days.abs() < 1e-9, "{s:?}");
    assert!((s.seed_days - 0.5).abs() < 1e-3, "{s:?}");
    assert_eq!(s.refused_for_seed, [0, 0], "{s:?}");
    assert!(!p.refused.iter().any(|r| r.0 == household));
    assert!(!s.real.leaves() || sim.people().moves.contains_key(&household));
    // Half a day of seed leaves it out of food under either food set: it weighs under both, and
    // the walk-food variant is the rule.
    assert_ne!(s.cf[0], civ_agents::population::SeedDecision::NotWeighed);
    assert_eq!(s.cf[2], s.real, "{s:?}");
}

/// The outlook's seed probe reads only: a settlement out of food whose households hold three
/// weeks' seed, so that the rule weighs some and the probe alone others (with their seed counted
/// as food in hand, on their outlook's nights), lives twenty days the same with the probe as
/// without it, every section of the world alike.
#[test]
fn the_seed_probe_changes_nothing_the_world_lives() {
    let (mut sim, a, _, _) = scene();
    let homes: Vec<PermanentId> = households_in(&sim, a).into_iter().map(|h| h.0).collect();
    holding(&mut sim, &homes, 0.0, 0.1);
    let seed = sim.rules().catalog.crops[0].seed_good;
    let (daily, kcal_kg) = (
        sim.rules().people.household.daily_kcal_per_person,
        sim.rules().catalog.goods[seed].kcal_per_kg,
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if homes.contains(&x.id) {
            x.stores[seed] = 21.0 * x.members.len() as f64 * daily / kcal_kg;
        }
    }
    sim.people_mut_for_tests().forget_views();
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "seed")
        .expect("saves")
        .path;
    let live = |off: bool| {
        let mut sim = persist::load(&saved, content()).expect("loads");
        sim.people_mut_for_tests().seed_probe.off = off;
        sim.advance_minutes(20 * 24 * 60).expect("lives");
        sim
    };
    let (on, off) = (live(false), live(true));
    assert_same("with the seed probe and without", &on, &off);
    let p = &on.people().seed_probe;
    assert_eq!(p.mismatched, 0);
    assert!(
        !p.samples.is_empty(),
        "the rule weighed households holding seed"
    );
    assert!(
        !p.variant_weighed.is_empty(),
        "the probe alone weighed households: {:?}",
        p.variant_only
    );
    assert!(off.people().seed_probe.samples.is_empty());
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

/// Households `homes` hold `days` of grain and nothing else: enough that their hazard does not
/// fire (more than a day's need) and none to spare (under twice the days they keep); and each a
/// crop of its own ripe within three weeks, so that neither its hazard nor its outlook brings it
/// to weigh giving up (`leave_unless_ripe_within_days`), in this world or one saved from it.
fn nothing_to_spare(sim: &mut Sim, homes: &[PermanentId], days: f64) {
    for (i, &h) in homes.iter().enumerate() {
        sow(sim, h, i as i32 + 1, 20);
    }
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

/// Household `household` holds `grain` days of grain and `seed` days of seed, nothing else.
fn grain_and_seed(sim: &mut Sim, household: PermanentId, grain: f64, seed: f64) {
    let (g, s) = (
        sim.rules().catalog.crops[0].good,
        sim.rules().catalog.crops[0].seed_good,
    );
    let daily = sim.rules().people.household.daily_kcal_per_person;
    let (g_kcal, s_kcal) = (
        sim.rules().catalog.goods[g].kcal_per_kg,
        sim.rules().catalog.goods[s].kcal_per_kg,
    );
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    let x = pop
        .households
        .iter_mut()
        .map(|(_, x)| x)
        .find(|x| x.id == household)
        .expect("the household");
    let need = x.members.len() as f64 * daily;
    x.stores.iter_mut().for_each(|kg| *kg = 0.0);
    x.stores[g] = grain * need / g_kcal;
    x.stores[s] = seed * need / s_kcal;
    x.stores_at = now;
    pop.forget_views();
}

/// A household that has decided to move counts the seed it carries as walk food where its food
/// in hand falls short of the walk, and eats it on the walk after that food (§9, "The seed a move
/// carries is walk food", 2026-12-18). Half a day of grain covers the walk to the neighbour: no
/// seed is walk food. Seed alone: the walk passes the provisions screen on it. A little grain: the
/// grain goes first, the seed only the rest. And at midnight the household holding only seed sets
/// out, the seed its walk eats eaten and booked, its people fed by it, nothing unaccounted.
#[test]
fn a_household_holding_only_seed_eats_it_on_the_walk_and_goes() {
    let (mut sim, _, b, household, members) = moving_scene();
    let seed = sim.rules().catalog.crops[0].seed_good;
    let seed_kcal = sim.rules().catalog.goods[seed].kcal_per_kg;
    let need = members.len() as f64 * sim.rules().people.household.daily_kcal_per_person;
    let to_b = |sim: &mut Sim| plan_to(&plans(sim, household, 0.0), MoveTo::Settlement(b));
    grain_and_seed(&mut sim, household, 0.5, 2.0);
    let fed = to_b(&mut sim).expect("the walk on half a day of grain");
    assert_eq!(fed.walk_seed, 0.0, "{fed:?}");
    grain_and_seed(&mut sim, household, 0.0, 2.0);
    let only = to_b(&mut sim).expect("the walk passes the provisions screen on seed alone");
    assert!(only.walk_seed > 0.0, "{only:?}");
    let little = 0.25 * only.walk_seed;
    grain_and_seed(&mut sim, household, little / need, 2.0);
    let both = to_b(&mut sim).expect("the walk on a little grain and seed");
    assert!(
        (only.walk_seed - both.walk_seed - little).abs() < 1e-6 * only.walk_seed,
        "the grain goes first: {only:?} {both:?} {little}"
    );
    grain_and_seed(&mut sim, household, 0.0, 2.0);
    let energy = |sim: &Sim| -> f64 {
        members
            .iter()
            .filter_map(|&p| sim.people().person(p))
            .map(|p| f64::from(p.energy_kcal))
            .sum()
    };
    let (held_before, flows_before) = (sim.people().goods_held(), sim.people().flows());
    let seed_before = sim.people().household(household).expect("lives").stores[seed];
    let energy_before = energy(&sim);
    let goods = sim.rules().catalog.goods.len();
    sim.advance_minutes(11).expect("lives");
    let pop = sim.people();
    let eaten = pop.flows().get(civ_agents::person::Flow::Eaten, seed)
        - flows_before.get(civ_agents::person::Flow::Eaten, seed);
    let seed_after = pop.household(household).expect("lives").stores[seed];
    assert_eq!(
        pop.moves.get(&household).map(|m| m.to),
        Some(MoveTo::Settlement(b))
    );
    // The seed its walk eats, eaten as it sets out and booked so; its people fed by it.
    assert!(
        (eaten * seed_kcal - only.walk_seed).abs() < 1e-3 * only.walk_seed,
        "{eaten} kg eaten for {only:?}"
    );
    // What else went of its seed over those minutes is what spoiled, booked (nothing unaccounted).
    let other = seed_before - seed_after - eaten;
    assert!(other > -1e-9 && other < 1e-3 * eaten, "{other} kg");
    let gained = energy(&sim) - energy_before;
    assert!(
        gained > 0.99 * only.walk_seed && gained < only.walk_seed + 1.0,
        "{gained} kcal gained for {only:?}"
    );
    let gaps = civ_agents::population::unaccounted(
        goods,
        (&held_before, &flows_before),
        (&pop.goods_held(), &pop.flows()),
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

/// What a household's fires have made is weighed with the rest when it gives up: it takes no more of
/// it than it can carry, and leaves the rest and what still burns, all booked.
#[test]
fn a_household_giving_up_takes_of_what_its_fires_made_what_it_can_carry() {
    use civ_agents::person::{Batch, Flow};
    let (mut sim, household, _, _) = leaving_scene();
    sim.advance_minutes(20).expect("lives");
    assert!(sim.people().moves.contains_key(&household));
    let catalog = &sim.rules().catalog;
    let bloom = catalog.good_index("core:good/iron_bloom").expect("bloom");
    let smelt = catalog
        .recipes
        .iter()
        .position(|r| r.outputs.iter().any(|o| o.0 == bloom) && r.elapsed_days > 0.0)
        .expect("a smelt");
    let today = sim.now().day_index();
    let fires = [(800.0, today), (3.0, today + 2)].map(|(units, ends_day)| Batch {
        recipe: smelt,
        units,
        quality: 1.0,
        ends_day,
    });
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.batches = fires.to_vec();
        }
    }
    let (held, was) = (sim.people().goods_held(), sim.people().flows());
    to_minute(&mut sim, 23 * 60);
    let pop = sim.people();
    assert!(pop.household(household).is_none());
    let more = |kind| pop.flows().get(kind, bloom) - was.get(kind, bloom);
    assert_eq!(more(Flow::Made), 803.0);
    let (left, taken) = (more(Flow::Abandoned), more(Flow::Departed));
    assert!(taken < 400.0, "{taken} kg of it carried off");
    assert!(
        (left + taken - 803.0 - held[bloom]).abs() < 1e-6,
        "{left} left"
    );
    let gaps = civ_agents::population::unaccounted(
        held.len(),
        (&held, &was),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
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

/// The giving-up counts since `before` (the run report's, brief §6).
fn tally_since(
    sim: &Sim,
    before: civ_agents::giving_up::GivingUpTally,
) -> civ_agents::giving_up::GivingUpTally {
    let t = sim.people().giving_up_tally;
    let (n, b) = (t.screened, before.screened);
    let s = civ_agents::giving_up::ScreenedOut {
        walkers: n.walkers - b.walkers,
        route: n.route - b.route,
        water: n.water - b.water,
        carry: n.carry - b.carry,
        provisions: n.provisions - b.provisions,
        collapse: n.collapse - b.collapse,
    };
    civ_agents::giving_up::GivingUpTally {
        reconsidered: t.reconsidered - before.reconsidered,
        on_outlook: t.on_outlook - before.on_outlook,
        stayed: t.stayed - before.stayed,
        trapped: t.trapped - before.trapped,
        chose_move: t.chose_move - before.chose_move,
        chose_exit: t.chose_exit - before.chose_exit,
        held_by_bound: t.held_by_bound - before.held_by_bound,
        held_across: t.held_across - before.held_across,
        plans: t.plans - before.plans,
        screened_out: t.screened_out - before.screened_out,
        screened: s,
        trapped_unaware: t.trapped_unaware - before.trapped_unaware,
        exits_held_back: t.exits_held_back - before.exits_held_back,
        survival_dropped: t.survival_dropped - before.survival_dropped,
        moved: t.moved - before.moved,
        left_map: t.left_map - before.left_map,
        turned_back: t.turned_back - before.turned_back,
        abandoned_kg: t.abandoned_kg - before.abandoned_kg,
        vehicles_pulled: t.vehicles_pulled - before.vehicles_pulled,
        vehicles_came: t.vehicles_came - before.vehicles_came,
    }
}

/// What its household weighed at the coming midnight, ten minutes away.
fn weighed_at_midnight(sim: &mut Sim) -> civ_agents::giving_up::GivingUpTally {
    let before = sim.people().giving_up_tally;
    sim.advance_minutes(20).expect("lives");
    tally_since(sim, before)
}

/// The counts follow what a household weighed (brief §6): in [`moving_scene`], knowing an exit
/// too, the place is the one plan weighed, the exit is held back because the place is believed
/// viable, staying is dropped as survival-dominated, and it is counted choosing a place.
#[test]
fn a_household_choosing_a_viable_place_counts_its_exit_held_back_and_staying_dropped() {
    let (mut sim, _, b, household, _) = moving_scene();
    let near = near_edge(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, near);
    let t = weighed_at_midnight(&mut sim);
    assert_eq!(
        sim.people().moves.get(&household).map(|m| m.to),
        Some(MoveTo::Settlement(b))
    );
    assert_eq!(t.reconsidered, 1, "{t:?}");
    assert_eq!(t.plans, 1, "the place alone is weighed: {t:?}");
    assert_eq!(t.exits_held_back, 1, "{t:?}");
    assert_eq!(t.survival_dropped, 1, "staying: {t:?}");
    assert_eq!((t.chose_move, t.chose_exit), (1, 0), "{t:?}");
}

/// In [`leaving_scene`] the exit is the one plan weighed and the one chosen, and staying is
/// dropped as survival-dominated (brief §6's counts).
#[test]
fn a_household_leaving_counts_the_exit_it_weighed_and_chose() {
    let (mut sim, household, _, near) = leaving_scene();
    let t = weighed_at_midnight(&mut sim);
    assert_eq!(
        sim.people().moves.get(&household).map(|m| m.to),
        Some(MoveTo::Exit(near))
    );
    assert_eq!((t.reconsidered, t.plans), (1, 1), "{t:?}");
    assert_eq!((t.exits_held_back, t.survival_dropped), (0, 1), "{t:?}");
    assert_eq!((t.chose_move, t.chose_exit), (0, 1), "{t:?}");
}

/// A household that knows a place but cannot go there is trapped, not trapped unaware: it
/// weighed one plan, ruled out for want of food for the walk.
#[test]
fn a_household_that_weighed_a_place_it_cannot_reach_is_not_counted_unaware() {
    let (mut sim, _, _, household) = scene();
    hungry(&mut sim, &[household], 0.0, 0.35);
    let t = weighed_at_midnight(&mut sim);
    assert_eq!((t.reconsidered, t.trapped, t.plans), (1, 1, 1), "{t:?}");
    assert_eq!(t.screened.provisions, 1, "{t:?}");
    assert_eq!(t.trapped_unaware, 0, "{t:?}");
}

/// A household none of whose members is fit to walk (all past the depletion a walker collapses
/// at, so all carried) has nobody to carry the rest: the place is screened out for want of walkers,
/// the first test (brief §3.2).
#[test]
fn a_household_with_nobody_fit_to_walk_is_screened_out_for_want_of_walkers() {
    let (mut sim, _, b, household) = scene();
    let collapse = sim.rules().people.giving_up.collapse_depletion;
    hungry(&mut sim, &[household], 0.5, collapse + 0.05);
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_none());
    let t = weighed_at_midnight(&mut sim);
    assert_eq!(t.reconsidered, 1, "{t:?}");
    assert_eq!(t.screened.walkers, 1, "{t:?}");
    assert_eq!(t.screened_out, 1, "{t:?}");
}

/// A walker who would pass the depletion they collapse at before the walk's end cannot make it
/// (brief §3.2): with that depletion set just beyond the most any member has drawn now, nobody is
/// carried for it, but the walk would take a walker past it, and the place is no plan.
#[test]
fn a_walk_that_would_take_a_walker_past_collapse_is_no_plan() {
    let (mut sim, _, b, household) = scene();
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_some());
    let (now, params) = (sim.now(), sim.rules().people.clone());
    let most = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .iter()
        .filter_map(|&m| sim.people().person(m))
        .map(|p| civ_agents::population::depleted(p, now, &params))
        .fold(0.0, f64::max);
    people_rules(&mut sim).giving_up.collapse_depletion = most + 1e-4;
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_none());
}

/// Water for the walk is carried unless the way passes a river or a lake (brief §3.2). With none
/// held, the walk to the second settlement, which passes water, is still a plan; the walk to the
/// nearest edge, which passes none, is not, and is counted under water.
#[test]
fn with_no_water_held_only_a_walk_that_passes_water_is_a_plan() {
    let (mut sim, _, b, household) = scene();
    let near = near_edge(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, near);
    let views = plans(&mut sim, household, 0.0);
    assert!(
        plan_to(&views, MoveTo::Settlement(b)).is_some(),
        "{views:?}"
    );
    assert!(plan_to(&views, MoveTo::Exit(near)).is_some(), "{views:?}");
    let now = sim.now();
    {
        let x = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, x)| x.id == household)
            .expect("lives")
            .1;
        x.water_l = 0.0;
        x.water_at = now;
    }
    let views = plans(&mut sim, household, 0.0);
    assert!(
        plan_to(&views, MoveTo::Settlement(b)).is_some(),
        "{views:?}"
    );
    assert!(plan_to(&views, MoveTo::Exit(near)).is_none(), "{views:?}");
    // Nothing believed viable, so the exit is weighed tonight too.
    people_rules(&mut sim).giving_up.viable_coverage = 1.01;
    let t = weighed_at_midnight(&mut sim);
    assert_eq!(t.screened.water, 1, "{t:?}");
}

/// A raid heard of at `at` by `member`, numbered `event`.
fn heard_of_a_raid(sim: &mut Sim, member: PermanentId, at: PermanentId, event: u32) {
    use civ_agents::word::{Claim, ClaimKind};
    let today = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let c = pop.word.make(Claim {
        fire: None,
        event: Some(event),
        id: 0,
        kind: ClaimKind::Raid,
        settlement: at,
        day: today,
        subject: None,
        grievance: None,
        suspected: None,
    });
    pop.word.hear(member, c, today, None, None);
}

/// A plan's score is its expected coverage less staying's, with support, safety and stake weighed
/// in (brief §3.3), the place's and the exit's alike: staying's coverage comes off one for one and
/// the stake at its weight; two raids heard of at home add the safety weight times 2/3, and one
/// heard of at the place takes back half the weight there; and the kin and ties a household has
/// at home count against leaving.
#[test]
fn a_plan_s_score_weighs_staying_the_stake_raids_and_support_at_home() {
    let (mut sim, a, b, household) = scene();
    let near = near_edge(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, near);
    let gp = sim.rules().people.giving_up.clone();
    let score = |sim: &mut Sim, stay: f64, stake: f64| {
        let views = sim.with_ctx_for_tests(|pop, ctx| {
            pop.give_up_plans_for_tests(ctx, household, stay, stake, 0)
        });
        (
            plan_to(&views, MoveTo::Settlement(b))
                .expect("the place")
                .value,
            plan_to(&views, MoveTo::Exit(near)).expect("the exit").value,
        )
    };
    let close = |x: f64, y: f64| (x - y).abs() < 1e-9;
    let base = score(&mut sim, 0.0, 0.0);
    let stayed = score(&mut sim, 0.2, 0.0);
    assert!(
        close(stayed.0, base.0 - 0.2) && close(stayed.1, base.1 - 0.2),
        "{base:?} {stayed:?}"
    );
    let staked = score(&mut sim, 0.0, 1.0);
    assert!(
        close(staked.0, base.0 - gp.w_stake) && close(staked.1, base.1 - gp.w_stake),
        "{base:?} {staked:?}"
    );
    let member = sim.people().household(household).expect("lives").members[0];
    heard_of_a_raid(&mut sim, member, a, 1);
    heard_of_a_raid(&mut sim, member, a, 2);
    let raided = score(&mut sim, 0.0, 0.0);
    let more = gp.w_safety * 2.0 / 3.0;
    assert!(
        close(raided.0, base.0 + more) && close(raided.1, base.1 + more),
        "{base:?} {raided:?}"
    );
    heard_of_a_raid(&mut sim, member, b, 3);
    let there = score(&mut sim, 0.0, 0.0);
    assert!(
        close(there.0, raided.0 - gp.w_safety * 0.5) && close(there.1, raided.1),
        "{raided:?} {there:?}"
    );
    people_rules(&mut sim).giving_up.w_support = 0.0;
    let unsupported = score(&mut sim, 0.0, 0.0);
    assert!(
        unsupported.1 > there.1 + 1e-6,
        "kin and ties at home hold it back from the edge: {there:?} {unsupported:?}"
    );
    // Beyond the map it has no kin or ties: a stranger's access to what others could spare it.
    let exit =
        |sim: &mut Sim| plan_to(&plans(sim, household, 0.0), MoveTo::Exit(near)).expect("the exit");
    let strange = exit(&mut sim);
    people_rules(&mut sim).giving_up.stranger_access = 1.0;
    let welcome = exit(&mut sim);
    assert!(
        welcome.pessimistic > strange.pessimistic + 1e-6,
        "{strange:?} {welcome:?}"
    );
}

/// Chain migration (brief §3.3): kin who chose a move tonight count where they are going. With a
/// kin household's move to the second settlement pending, a household sees more support and
/// access there on a second look. One that drew the exit on the night's first look, the place not
/// believed viable, looks again once its kin chose the place, finds it viable and follows them.
#[test]
fn a_household_that_drew_an_exit_looks_again_and_follows_kin_who_chose_a_place() {
    let (mut sim, a, b, _) = scene();
    {
        let g = &mut people_rules(&mut sim).giving_up;
        g.stranger_access = 0.8;
        g.outside_fed = 0.99;
        g.outside_weight = 20.0;
    }
    let day = sim.now().day_index();
    let homes = households_in(&sim, a);
    for (h, _) in &homes {
        seen(&mut sim, *h, b, 1.0, day);
        sim.people_mut_for_tests().known_places.exits.remove(h);
    }
    let going = |sim: &mut Sim, h: PermanentId, on: bool| {
        let pop = sim.people_mut_for_tests();
        if on {
            pop.moves.insert(
                h,
                PendingMove {
                    to: MoveTo::Settlement(b),
                    day,
                    pace: 1.0,
                    food_kcal: 0.0,
                    water_kg: 0.0,
                    movers: Vec::new(),
                    pulled: Vec::new(),
                },
            );
        } else {
            pop.moves.remove(&h);
        }
    };
    let look = |sim: &mut Sim, h: PermanentId, pass: u64| {
        let views =
            sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, h, 0.0, 0.0, pass));
        plan_to(&views, MoveTo::Settlement(b))
    };
    // A household and a kin household whose move there raises its pessimistic reading of it.
    let mut pair = None;
    'find: for (kin, _) in &homes {
        for (h, m) in &homes {
            if h == kin || m.len() < 2 {
                continue;
            }
            let Some(first) = look(&mut sim, *h, 0) else {
                continue;
            };
            going(&mut sim, *kin, true);
            let second = look(&mut sim, *h, 1);
            going(&mut sim, *kin, false);
            if second.is_some_and(|v| v.pessimistic > first.pessimistic + 1e-6) {
                pair = Some((*h, *kin));
                break 'find;
            }
        }
    }
    let (household, kin) = pair.expect("kin whose move raises its access there");
    // Fed there as anyone is, it still counts them there for support.
    people_rules(&mut sim).giving_up.stranger_access = 1.0;
    let first = look(&mut sim, household, 0).expect("the place");
    going(&mut sim, kin, true);
    let second = look(&mut sim, household, 1).expect("the place");
    going(&mut sim, kin, false);
    assert!(second.value > first.value + 1e-6, "{first:?} {second:?}");
    people_rules(&mut sim).giving_up.stranger_access = 0.8;
    // Both hungry, with nothing their neighbours could spare them; it knows an exit, its kin
    // none; viable between its two readings of the place.
    let others: Vec<PermanentId> = homes
        .iter()
        .map(|h| h.0)
        .filter(|&h| h != household && h != kin)
        .collect();
    nothing_to_spare(&mut sim, &others, 2.0);
    hungry(&mut sim, &[household, kin], 0.5, 0.35);
    sim.people_mut_for_tests().known_places.exits.remove(&kin);
    let first = look(&mut sim, household, 0).expect("the place");
    going(&mut sim, kin, true);
    let second = look(&mut sim, household, 1).expect("the place");
    going(&mut sim, kin, false);
    let near = near_edge(&sim, home_of(&sim, household));
    knows_exit(&mut sim, household, near);
    people_rules(&mut sim).giving_up.viable_coverage =
        0.5 * (first.pessimistic + second.pessimistic);
    let views = plans(&mut sim, household, 0.0);
    assert_eq!(views.len(), 1, "{views:?}");
    assert_eq!(
        views[0].to,
        Some(MoveTo::Exit(near)),
        "on a first look, the edge"
    );
    let views = plans(&mut sim, kin, 0.0);
    assert_eq!(views.len(), 1, "{views:?}");
    assert_eq!(
        views[0].to,
        Some(MoveTo::Settlement(b)),
        "its kin, the place"
    );
    let t = weighed_at_midnight(&mut sim);
    assert_eq!(t.reconsidered, 2, "{t:?}");
    let pop = sim.people();
    assert_eq!(
        pop.moves.get(&kin).map(|m| m.to),
        Some(MoveTo::Settlement(b)),
        "{t:?}"
    );
    assert_eq!(
        pop.moves.get(&household).map(|m| m.to),
        Some(MoveTo::Settlement(b)),
        "it follows its kin"
    );
}

/// The day's walk is bounded by its light as well as by `walk_hours_day` (brief §3.3): at 89°N
/// on this day of early spring the sun has not risen over the pole, and the place within a morning's
/// walk is beyond the day's bound.
#[test]
fn a_walk_is_bounded_by_the_day_s_light() {
    let (mut sim, _, b, household) = scene();
    let there = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("a plan");
    assert!(there.within, "{there:?}");
    let doy = sim.now().day_index().rem_euclid(365);
    let (rise, set) = civ_agents::needs::daylight(89.0, doy);
    assert!(((set - rise) as f64) < there.walk_min, "a day too short");
    people_rules(&mut sim).latitude_deg = 89.0;
    let there = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).expect("a plan");
    assert!(!there.within, "{there:?}");
}

/// A settlement abandoned is no place to go: it is not weighed.
#[test]
fn an_abandoned_settlement_is_not_weighed() {
    let (mut sim, _, b, household) = scene();
    assert!(plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(b)).is_some());
    let now = sim.now();
    let i = sim
        .land()
        .settlements
        .iter()
        .position(|s| s.id == b)
        .expect("b");
    sim.land_mut_for_tests().settlements[i].abandoned = Some(now);
    let views = plans(&mut sim, household, 0.0);
    assert_eq!(views.len(), 1, "staying alone: {views:?}");
    let t = weighed_at_midnight(&mut sim);
    assert_eq!(t.plans, 0, "{t:?}");
}

/// The horizon is the days to the first harvest it could bring in at a new place (brief §3.3):
/// with sowing open from today, a growing season; with ground too slow to break before sowing
/// ends, a year. What it would carry beyond the walk's food covers the season's need as many
/// times more as the year is longer than the season.
#[test]
fn the_horizon_is_the_first_harvest_it_could_bring_in_there() {
    let (mut sim, _, b, household) = scene();
    let gp = sim.rules().people.giving_up.clone();
    let low = civ_agents::giving_up::FoodBelief {
        mean: gp.prior_fed,
        weight: gp.prior_weight,
    }
    .quantile(gp.viable_quantile);
    let g = gp.stranger_access;
    let own = |sim: &mut Sim| {
        let v = plan_to(&plans(sim, household, 0.0), MoveTo::Settlement(b)).expect("a plan");
        (v.pessimistic - low * g) / (1.0 - low * g)
    };
    let crop = sim.rules().people.farm.crop;
    let doy = sim.now().day_index().rem_euclid(365) as u16;
    let grow = {
        let c = &mut sim.rules_mut_for_tests().expect("held once").catalog.crops[crop];
        c.sow_from_day = doy;
        c.sow_until_day = (doy + 200).min(364);
        f64::from(c.grow_days)
    };
    let season = own(&mut sim);
    sim.rules_mut_for_tests().expect("held once").catalog.crops[crop].break_h_per_ha = 1e12;
    let year = own(&mut sim);
    assert!(year > 0.0, "{season} {year}");
    assert!(
        (season / year - 365.0 / grow).abs() < 1e-6,
        "{season} against {year}: {}",
        365.0 / grow
    );
}

/// Food is carried densest first (brief §3.2): with the load full of grain, fish beside it takes
/// no room from the grain, and the place is believed as well of with it as without.
#[test]
fn a_full_load_is_the_densest_food_held() {
    let (mut sim, _, b, household) = scene();
    let goods = sim.rules().catalog.goods.clone();
    let at = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (grain, fish) = (at("core:good/grain"), at("core:good/fish"));
    let hold = |sim: &mut Sim, fish_kg: f64| {
        let now = sim.now();
        let x = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, x)| x.id == household)
            .expect("lives")
            .1;
        x.stores.iter_mut().for_each(|kg| *kg = 0.0);
        x.stores[grain] = 1000.0;
        x.stores[fish] = fish_kg;
        x.stores_at = now;
        plan_to(&plans(sim, household, 0.0), MoveTo::Settlement(b)).expect("a plan")
    };
    let grain_only = hold(&mut sim, 0.0);
    let with_fish = hold(&mut sim, 1000.0);
    assert!(grain_only.pessimistic < 1.0, "{grain_only:?}");
    assert!(
        (grain_only.pessimistic - with_fish.pessimistic).abs() < 1e-12,
        "{grain_only:?} {with_fish:?}"
    );
}

/// Members laid up are carried (brief §3.2): one ill today and one kept from work by blows go on
/// the move carried, not as carriers.
#[test]
fn members_ill_or_hurt_are_carried_on_the_move() {
    let (mut sim, _, b, household, _) = moving_scene();
    people_rules(&mut sim).household.carry_kg = 200.0;
    let draw = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plan_for_tests(ctx, household, 0.0, 0.0, 0))
            .0
            .expect("a move")
    };
    let m = draw(&mut sim);
    assert_eq!(m.to, MoveTo::Settlement(b));
    let carriers: Vec<PermanentId> = m
        .movers
        .iter()
        .filter(|v| v.carrier)
        .map(|v| v.person)
        .collect();
    assert!(carriers.len() >= 3, "{m:?}");
    let (ill, hurt) = (carriers[0], carriers[1]);
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    pop.sickness.add(
        ill,
        Some(household),
        0,
        day,
        civ_agents::sickness::Acquired::Observer { influence: 0 },
        civ_agents::sickness::Course {
            shed_from: day,
            shed_until: day + 5,
            ill_from: day,
            ill_until: day + 5,
            severe: false,
            immune_until: day + 365,
        },
    );
    pop.order.encounters.push(civ_agents::crime::Encounter {
        id: 1,
        day,
        officer: carriers[2],
        household,
        obligation: 0,
        owed_kcal: 0.0,
        met: Vec::new(),
        forced: false,
        taken_kcal: 0.0,
        harms: vec![civ_agents::crime::Harm {
            by: carriers[2],
            to: hurt,
            days: 3,
            killed: false,
        }],
    });
    let m = draw(&mut sim);
    let carrier = |p: PermanentId| m.mover(p).expect("on the move").carrier;
    assert!(!carrier(ill), "the ill are carried: {m:?}");
    assert!(!carrier(hurt), "the hurt are carried: {m:?}");
    assert!(carrier(carriers[2]), "{m:?}");
}

/// The move a plan becomes carries what the plan was weighed with (brief §3.2, §3.4): everyone
/// walks at the slowest carrier's pace; the water is the walk's for every member, the way to the
/// edge passing none; and the food set aside first is the walk's and the horizon's, so working the
/// carriers, or the carried, harder adds just their extra burn over the walk.
#[test]
fn a_move_carries_the_slowest_pace_and_the_walk_s_water_and_food() {
    let (mut sim, household, members, near) = leaving_scene();
    let walk = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Exit(near))
        .expect("the exit")
        .walk_min;
    let draw = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plan_for_tests(ctx, household, 0.0, 0.0, 0))
            .0
            .expect("it leaves")
    };
    let m = draw(&mut sim);
    let (now, params) = (sim.now(), sim.rules().people.clone());
    let speeds: Vec<f64> = m
        .movers
        .iter()
        .filter(|v| v.carrier)
        .map(|v| {
            let age = sim.people().person(v.person).expect("lives").age_years(now);
            civ_agents::params::interpolate(&params.walk_speed_by_age, age).max(0.05)
        })
        .collect();
    let slowest = speeds.iter().copied().fold(f64::INFINITY, f64::min);
    let fastest = speeds.iter().copied().fold(0.0, f64::max);
    assert!(fastest > slowest, "carriers of different paces: {speeds:?}");
    assert!(
        (f64::from(m.pace) - slowest).abs() < 1e-6,
        "{m:?} {speeds:?}"
    );
    let water = members.len() as f64 * params.household.water_l_per_person_day * walk / 1440.0;
    assert!(
        (f64::from(m.water_kg) - water).abs() < 1e-4,
        "{m:?} {water}"
    );
    // The extra burn over the walk of those of `carrier`, at `par` against `was`.
    let extra = |sim: &Sim, carrier: bool, was: f64, par: f64| -> f64 {
        m.movers
            .iter()
            .filter(|v| v.carrier == carrier)
            .map(|v| {
                let p = sim.people().person(v.person).expect("lives");
                f64::from(civ_agents::population::burn_rate(p, now, &params, par))
                    - f64::from(civ_agents::population::burn_rate(p, now, &params, was))
            })
            .sum::<f64>()
            * walk
    };
    let def = usize::from(move_def(&sim));
    let par = sim.rules().catalog.activities[def].par;
    let harder = extra(&sim, true, par, 2.0 * par);
    sim.rules_mut_for_tests()
        .expect("held once")
        .catalog
        .activities[def]
        .par = 2.0 * par;
    let worked = draw(&mut sim);
    assert!(harder > 1.0, "{harder}");
    assert!(
        (worked.food_kcal - m.food_kcal - harder).abs() < 1e-2,
        "{} then {}: {harder}",
        m.food_kcal,
        worked.food_kcal
    );
    let cp = params.giving_up.carried_par;
    let heavier = extra(&sim, false, cp, 2.0 * cp);
    people_rules(&mut sim).giving_up.carried_par = 2.0 * cp;
    let carried = draw(&mut sim);
    assert!(heavier > 1.0, "{heavier}");
    assert!(
        (carried.food_kcal - worked.food_kcal - heavier).abs() < 1e-2,
        "{} then {}: {heavier}",
        worked.food_kcal,
        carried.food_kcal
    );
}

/// A move nobody set off on by the next midnight turns back (brief §9.2(a), §9.3(b)): its
/// members who never set off that day are no longer on it, one named on it who is no longer of the
/// household is let go, and the household stays where it lived, counted as turned back.
#[test]
fn a_move_nobody_set_off_on_turns_back_at_the_next_midnight() {
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let homes = households_in(&sim, a);
    let (household, members) = homes
        .iter()
        .find(|h| h.1.len() >= 2)
        .cloned()
        .expect("a household of two");
    let stranger = homes.iter().find(|h| h.0 != household).expect("another").1[0];
    to_before_midnight(&mut sim, 1);
    let day = sim.now().day_index();
    let mut movers: Vec<Mover> = members
        .iter()
        .map(|&person| Mover {
            person,
            state: MoverState::Waiting,
            carrier: true,
        })
        .collect();
    movers.push(Mover {
        person: stranger,
        state: MoverState::Going,
        carrier: true,
    });
    movers.sort_by_key(|v| v.person);
    sim.people_mut_for_tests().moves.insert(
        household,
        PendingMove {
            to: MoveTo::Settlement(b),
            day,
            pace: 1.0,
            food_kcal: 0.0,
            water_kg: 0.0,
            movers,
            pulled: Vec::new(),
        },
    );
    let before = sim.people().giving_up_tally;
    sim.advance_minutes(2).expect("lives");
    let t = tally_since(&sim, before);
    assert!(!sim.people().moves.contains_key(&household));
    assert_eq!((t.turned_back, t.moved), (1, 0), "{t:?}");
    assert!(members.iter().all(|&p| settlement_of(&sim, p) == Some(a)));
}

/// Members take up their household's move at their next decision (brief §3.4): one who decides
/// before first light waits for it at home, then walks to the place; one who decides again on the
/// way is no longer on the move; one with a load in hand takes it home first; and one who has
/// arrived waits there for the others.
#[test]
fn members_take_up_the_move_at_first_light_unladen_and_wait_once_there() {
    use civ_agents::person::{Step, Target};
    let (mut sim, _, b, household, _) = moving_scene();
    sim.advance_minutes(11).expect("lives");
    let m = sim
        .people()
        .moves
        .get(&household)
        .cloned()
        .expect("it chose to move");
    let carriers: Vec<PermanentId> = m
        .movers
        .iter()
        .filter(|v| v.carrier)
        .map(|v| v.person)
        .collect();
    assert!(carriers.len() >= 3, "{m:?}");
    let def = move_def(&sim);
    let state = |sim: &Sim, p: PermanentId| {
        sim.people().moves[&household]
            .mover(p)
            .expect("named on it")
            .state
    };
    let decide = |sim: &mut Sim, p: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, p))
    };
    let minute = sim.now().minute_of_day();
    let doy = sim.now().day_index().rem_euclid(365);
    let (rise, _) = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    assert!(minute < rise, "{minute} {rise}");
    decide(&mut sim, carriers[0]);
    {
        let p = sim.people().person(carriers[0]).expect("lives");
        assert_eq!(p.act.def, def);
        assert_eq!(p.act.target, Target::Hearth(b));
        assert_eq!(
            p.act.steps.first(),
            Some(&Step::Wait {
                minutes: (rise - minute) as u32
            }),
            "{:?}",
            p.act.steps
        );
        assert!(
            matches!(p.act.steps.get(1), Some(Step::Walk { .. })),
            "{:?}",
            p.act.steps
        );
    }
    assert_eq!(state(&sim, carriers[0]), MoverState::Going);
    decide(&mut sim, carriers[0]);
    assert_eq!(state(&sim, carriers[0]), MoverState::Dropped);
    if let Some((_, p)) = sim
        .people_mut_for_tests()
        .people
        .iter_mut()
        .find(|(_, q)| q.id == carriers[1])
    {
        p.carrying.water_l = 2.0;
    }
    decide(&mut sim, carriers[1]);
    assert_eq!(state(&sim, carriers[1]), MoverState::Waiting, "laden");
    if let Some(v) = sim
        .people_mut_for_tests()
        .moves
        .get_mut(&household)
        .and_then(|m| m.movers.iter_mut().find(|v| v.person == carriers[2]))
    {
        v.state = MoverState::Arrived;
    }
    decide(&mut sim, carriers[2]);
    let p = sim.people().person(carriers[2]).expect("lives");
    assert_eq!(p.act.def, def, "it waits for the others");
    assert!(
        matches!(p.act.steps.as_slice(), [Step::Wait { .. }]),
        "{:?}",
        p.act.steps
    );
}

/// Everyone on a move walks at its pace (brief §3.4): a move set to the least pace after it was
/// chosen has not reached the place by noon.
#[test]
fn everyone_on_a_move_walks_at_its_pace() {
    let (mut sim, a, _, household, members) = moving_scene();
    sim.advance_minutes(20).expect("lives");
    sim.people_mut_for_tests()
        .moves
        .get_mut(&household)
        .expect("it moves")
        .pace = 0.05;
    to_minute(&mut sim, 12 * 60);
    assert!(
        members.iter().all(|&p| settlement_of(&sim, p) == Some(a)),
        "nobody arrived"
    );
    assert_eq!(sim.people().giving_up_tally.moved, 0);
}

/// What a household keeps at the end of a move is what those of it who arrived could carry
/// (brief §3.4, §9.4(a)): the loads of the carriers who arrived, less the bodies of the carried and
/// the walk's water; food first, up to the move's own; then the rest by its worth a kilogram,
/// dearest first. A carrier who never set off carries nothing. What is left is counted as the
/// stores stood when it was left, the day's fire burned.
#[test]
fn what_is_kept_is_the_arrived_carriers_loads_food_first_then_the_dearest() {
    let (mut sim, _, b, household, _) = moving_scene();
    sim.advance_minutes(20).expect("lives");
    let goods = sim.rules().catalog.goods.clone();
    let at = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (grain, axe, stone, wood) = (
        at("core:good/grain"),
        at("core:good/axe"),
        at("core:good/stone"),
        at("core:good/firewood"),
    );
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, household));
    let worth = |g: usize| costs[g].unwrap_or(0.0);
    assert!(
        worth(axe) > worth(grain) && worth(grain) > worth(wood) && worth(wood) > worth(stone),
        "{costs:?}"
    );
    let food_kg = 10.0;
    let now = sim.now();
    let stayed = {
        let pop = sim.people_mut_for_tests();
        let m = pop.moves.get_mut(&household).expect("it moves");
        m.food_kcal = food_kg * goods[grain].kcal_per_kg;
        m.water_kg = 5.0;
        let v = m.movers.iter_mut().find(|v| v.carrier).expect("a carrier");
        v.state = MoverState::Dropped;
        let stayed = v.person;
        let x = pop
            .households
            .iter_mut()
            .find(|(_, x)| x.id == household)
            .expect("lives")
            .1;
        x.stores.iter_mut().for_each(|kg| *kg = 0.0);
        x.stores[grain] = 100.0;
        x.stores[axe] = 600.0;
        x.stores[stone] = 600.0;
        x.stores[wood] = 30.0;
        x.stores_at = now;
        stayed
    };
    let m = sim.people().moves[&household].clone();
    let before = sim.people().flows();
    let mut last = sim.people().household(household).cloned().expect("lives");
    while sim.people().moves.contains_key(&household) {
        last = sim.people().household(household).cloned().expect("lives");
        sim.advance_minutes(1).expect("lives");
    }
    let (now, params) = (sim.now(), sim.rules().people.clone());
    let pop = sim.people();
    let x = pop
        .person(stayed)
        .and_then(|p| pop.household(p.household))
        .expect("its new household");
    assert_eq!(x.settlement, Some(b));
    let carriers = m
        .movers
        .iter()
        .filter(|v| v.carrier && v.person != stayed)
        .count() as f64;
    let bodies: f64 = m
        .movers
        .iter()
        .filter(|v| !v.carrier)
        .filter_map(|v| pop.person(v.person))
        .map(|p| civ_agents::needs::mass_kg(&params.energy, p.sex, p.age_years(now)))
        .sum();
    let room = carriers * params.household.carry_kg - bodies - 5.0;
    assert!(room > food_kg + 1.0 && room < 600.0, "{room}");
    let flows = pop.flows();
    let left = |g: usize| {
        flows.get(civ_agents::person::Flow::Abandoned, g)
            - before.get(civ_agents::person::Flow::Abandoned, g)
    };
    assert!(
        (x.stores[grain] - food_kg).abs() < 1e-3,
        "{}",
        x.stores[grain]
    );
    assert!(
        (left(axe) - (600.0 - (room - food_kg))).abs() < 1e-3,
        "{} kg of axes left, room {room}",
        left(axe)
    );
    assert!((left(stone) - 600.0).abs() < 1e-6, "{}", left(stone));
    let wood_then = civ_agents::population::stores_now(&last, now, &params, &goods)[wood];
    assert!(
        last.stores[wood] - wood_then > 0.1,
        "{} {wood_then}",
        last.stores[wood]
    );
    assert!(
        (left(wood) - wood_then).abs() < 0.02,
        "{} kg of firewood left, {wood_then} kg held",
        left(wood)
    );
}

/// An edge a member's walk comes within sight of is an exit their household knows (brief §3.5):
/// walked, on the edge the walk came to.
#[test]
fn a_walk_that_comes_within_sight_of_the_edge_makes_it_a_known_exit() {
    let (mut sim, _, _, household) = scene();
    assert!(sim.people().known_places.exits_of(household).is_empty());
    let near = near_edge(&sim, home_of(&sim, household));
    let member = sim.people().household(household).expect("lives").members[0];
    let to = cell_centre(sim.map(), near as usize);
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.walk_for_tests(ctx, member, to)));
    let exits = sim.people().known_places.exits_of(household).to_vec();
    assert_eq!(exits.len(), 1, "{exits:?}");
    assert_eq!(exits[0].how, ExitHow::Walked);
    let (w, h) = (sim.map().width, sim.map().height);
    let edge = |c: u32| {
        let (x, y) = (c % w, c / w);
        [x == 0, x == w - 1, y == 0, y == h - 1]
    };
    assert_eq!(edge(exits[0].cell), edge(near), "{} {near}", exits[0].cell);
    let radius = (sim.rules().people.places.sight_m / sim.map().cell_size_m).ceil() as u32;
    assert!(
        civ_agents::places::cells_within(exits[0].cell, near, w, 4 * radius),
        "{} {near}",
        exits[0].cell
    );
}

/// A family sent into the valley knows the edge it came in by (brief §3.5): the one nearest where
/// it was set down.
#[test]
fn a_family_sent_in_knows_the_edge_it_came_in_by() {
    let mut sim = world_knowing(10, 50, &[50], true);
    let hearth = sim.land().settlements[1].hearth_m;
    let came = sim.spawn_family(hearth).expect("a family comes").household;
    let home = home_of(&sim, came);
    let map = sim.map();
    let (w, h) = (map.width, map.height);
    let c = cell_of(map, home) as u32;
    let (x, y) = (c % w, c / w);
    let near = [
        (x, (0, y)),
        (w - 1 - x, (w - 1, y)),
        (y, (x, 0)),
        (h - 1 - y, (x, h - 1)),
    ]
    .into_iter()
    .min_by_key(|e| e.0)
    .map(|e| e.1.1 * w + e.1.0)
    .expect("an edge");
    let exits = sim.people().known_places.exits_of(came).to_vec();
    assert_eq!(exits.len(), 1, "{exits:?}");
    assert_eq!(exits[0].how, ExitHow::CameBy);
    assert!(
        civ_agents::places::cells_within(exits[0].cell, near, w, 2),
        "{} against {near}",
        exits[0].cell
    );
}

/// `household` knows an exit at `cell` as of `day`, walked.
fn knew_exit(sim: &mut Sim, household: PermanentId, cell: u32, day: i64) {
    let width = sim.map().width;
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

/// Word of an exit goes only to a household that knows none within sight of it (brief §3.5,
/// §9.6(a)): one that knows an exit a few cells along the same edge is not told of it.
#[test]
fn an_exit_is_not_told_to_a_household_that_knows_one_near_it() {
    let mut sim = world_knowing(10, 50, &[50], true);
    let a = sim.land().settlements[0].id;
    let homes = households_in(&sim, a);
    let teller = homes[0].0;
    let near = near_edge(&sim, home_of(&sim, teller));
    let (w, h) = (sim.map().width, sim.map().height);
    let along = if near / w == 0 || near / w == h - 1 {
        near + 3
    } else {
        near + 3 * w
    };
    let day = sim.now().day_index();
    {
        let pop = sim.people_mut_for_tests();
        for (x, _) in &homes {
            pop.known_places.exits.remove(x);
        }
    }
    knows_exit(&mut sim, teller, near);
    for (x, _) in &homes[1..] {
        knew_exit(&mut sim, *x, along, day - 9);
    }
    people_rules(&mut sim).places.share_told = 1.0;
    sim.advance_minutes(2 * 24 * 60).expect("lives");
    let pop = sim.people();
    for (x, _) in &homes[1..] {
        let known = pop.known_places.exits_of(*x);
        assert!(
            known.iter().all(|e| e.how != ExitHow::Told),
            "{x}: {known:?}"
        );
    }
}

/// What a household holds of a place's food and of the exits it knows keeps to its rules (brief
/// §3.3, §3.5): word never replaces what a member saw, nor newer word; a told impression is no
/// sighting; exits are held in cell order, one known again is known as of the later day, people
/// who come to live in another household bring the exits they knew, and a household forgotten
/// forgets its exits.
#[test]
fn impressions_and_exits_held_keep_to_their_rules() {
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let homes = households_in(&sim, a);
    let (h, g) = (homes[0].0, homes[1].0);
    let w = sim.map().width;
    let places = &mut sim.people_mut_for_tests().known_places;
    let k = |places: &civ_agents::places::Places| {
        places
            .of(h)
            .iter()
            .find(|k| k.settlement == b)
            .copied()
            .expect("known")
    };
    places.saw_on_leaving(h, b, 0.25, 10);
    places.hear_food(h, b, 0.9, 20);
    let seen = k(places);
    assert_eq!(
        (seen.food, seen.food_day, seen.food_how),
        (Some(0.25), Some(10), FoodHow::Seen)
    );
    assert_eq!(seen.seen_food(), Some(0.25));
    if let Some(r) = places
        .known
        .get_mut(&h)
        .and_then(|l| l.iter_mut().find(|k| k.settlement == b))
    {
        // Since schema 230 word is held in its own slot (the destination-crowding calculation
        // §3.2): an empty record is one with neither slot.
        r.food = None;
        r.food_day = None;
        r.told_food = None;
        r.told_day = None;
    }
    places.hear_food(h, b, 0.5, 20);
    let told = k(places);
    assert_eq!(
        (told.told_food, told.told_day, told.food),
        (Some(0.5), Some(20), None)
    );
    assert_eq!(told.seen_food(), None, "word is no sighting");
    places.hear_food(h, b, 0.7, 15);
    assert_eq!(
        k(places).told_food,
        Some(0.5),
        "older word does not replace newer"
    );
    places.hear_food(h, b, 0.9, 25);
    assert_eq!(
        (k(places).told_food, k(places).told_day),
        (Some(0.9), Some(25))
    );
    places.exits.remove(&h);
    places.exits.remove(&g);
    places.learn_exit(h, 50 * w, 5, ExitHow::Walked, None, w, 2);
    places.learn_exit(h, 10 * w, 6, ExitHow::Told, None, w, 2);
    let cells: Vec<u32> = places.exits_of(h).iter().map(|e| e.cell).collect();
    assert_eq!(cells, vec![10 * w, 50 * w], "in cell order");
    assert!(!places.learn_exit(h, 51 * w, 9, ExitHow::Walked, None, w, 2));
    let again = places.exits_of(h)[1];
    assert_eq!((again.cell, again.first, again.last), (50 * w, 5, 9));
    places.bring(h, g, Some(a));
    assert_eq!(places.exits_of(g), places.exits_of(h));
    places.forget(h);
    assert!(places.exits_of(h).is_empty());
}

/// The chronicle's entries telling that `household`'s people reconsidered and stayed, with what
/// each said (1 stayed by choice, 2 could go nowhere).
fn stayed_told(sim: &Sim, household: PermanentId) -> Vec<i64> {
    let members = sim
        .people()
        .household(household)
        .map(|x| x.members.clone())
        .unwrap_or_default();
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::history::ChronicleKind::Stayed)
        .filter(|e| e.people.first().is_some_and(|p| members.contains(p)))
        .map(|e| e.number.round() as i64)
        .collect()
}

/// [`scene`]'s household knowing nowhere to go, hungry again before each next midnight until it
/// reconsiders and stays once more (the hazard is a daily draw, at most a fortnight of nights).
fn stays_again(sim: &mut Sim, household: PermanentId) {
    let before = sim.people().giving_up_tally.stayed;
    for _ in 0..14 {
        to_before_midnight(sim, 10);
        hungry(sim, &[household], 0.5, 0.35);
        sim.advance_minutes(20).expect("lives");
        if sim.people().giving_up_tally.stayed > before {
            return;
        }
    }
    panic!(
        "it never reconsidered again: {:?}",
        sim.people().giving_up_tally
    );
}

#[test]
fn a_household_that_could_go_nowhere_and_stayed_is_told_and_told_again_past_the_window() {
    let (mut sim, a, _, household) = scene();
    sim.people_mut_for_tests().known_places.forget(household);
    sim.advance_minutes(20).expect("lives");
    assert!(sim.people().giving_up_tally.trapped >= 1);
    assert_eq!(
        stayed_told(&sim, household),
        vec![2],
        "told it could go nowhere"
    );
    let e = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == civ_agents::history::ChronicleKind::Stayed)
        .expect("told");
    assert_eq!(e.settlement, Some(a));
    assert_eq!(e.place, None);
    // With a window of a day, a stay a night or more after the last told is a new spell, and
    // told (within the content's season it is not: the next scene).
    people_rules(&mut sim).giving_up.stayed_told_days = 1.0;
    stays_again(&mut sim, household);
    assert_eq!(stayed_told(&sim, household).len(), 2);
}

#[test]
fn a_world_loaded_mid_spell_does_not_tell_the_stay_again() {
    let (mut sim, _, _, household) = scene();
    sim.people_mut_for_tests().known_places.forget(household);
    sim.advance_minutes(20).expect("lives");
    assert_eq!(stayed_told(&sim, household), vec![2]);
    let (_dir, saves) = temp_saves("giving-up-stayed-");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "stayed").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    for s in [&mut sim, &mut loaded] {
        stays_again(s, household);
        assert_eq!(stayed_told(s, household), vec![2]);
    }
    assert_eq!(loaded.people().chronicle, sim.people().chronicle);
}

#[test]
fn a_household_that_moves_is_not_told_as_staying() {
    let (mut sim, _, _, household, _) = moving_scene();
    sim.advance_minutes(20).expect("lives");
    assert!(
        sim.people().moves.contains_key(&household),
        "chose the move: {:?}",
        sim.people().giving_up_tally
    );
    assert!(stayed_told(&sim, household).is_empty());
}

/// The entries of the stayed kind, as (number, name): every household's.
fn stayed_entries(sim: &Sim) -> Vec<(i64, String)> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::history::ChronicleKind::Stayed)
        .map(|e| (e.number.round() as i64, e.name.clone()))
        .collect()
}

/// Tells, as the chronicle would, that household `household`'s elder stayed on day `day`.
fn told_stayed_on(sim: &mut Sim, household: PermanentId, day: i64) {
    let elder = sim.people().household(household).expect("lives").members[0];
    let settlement = sim.people().household(household).and_then(|x| x.settlement);
    sim.people_mut_for_tests().chronicle_push(
        SimTime::from_minutes(day * 24 * 60),
        civ_agents::history::ChronicleKind::Stayed,
        vec![elder],
        settlement,
        None,
        2.0,
        String::new(),
    );
}

#[test]
fn a_stay_told_exactly_the_window_ago_is_a_new_spell_and_one_a_day_inside_it_is_not() {
    // The window is `stayed_told_days` (120): a stay told on the day 120 days before tonight's
    // midnight lies outside it, one told a day later inside it.
    let window = 120;
    for (ago, told_again) in [(window, true), (window - 1, false)] {
        let (mut sim, a, _, household) = scene();
        sim.people_mut_for_tests().known_places.forget(household);
        people_rules(&mut sim).giving_up.stayed_told_days = window as f64;
        // Tonight's midnight is the next day.
        let tonight = sim.now().day_index() + 1;
        told_stayed_on(&mut sim, household, tonight - ago);
        sim.advance_minutes(20).expect("lives");
        assert!(sim.people().giving_up_tally.stayed >= 1);
        let n = stayed_told(&sim, household).len();
        assert_eq!(n, if told_again { 2 } else { 1 }, "told {ago} days ago");
        // Told by its settlement's name.
        if told_again {
            let name = sim
                .land()
                .settlements
                .iter()
                .find(|s| s.id == a)
                .map(|s| s.name.clone())
                .expect("named");
            assert_eq!(stayed_entries(&sim).last().map(|e| e.1.clone()), Some(name));
        }
    }
}

#[test]
fn another_households_stay_told_yesterday_does_not_hold_back_this_ones() {
    let (mut sim, a, _, household) = scene();
    sim.people_mut_for_tests().known_places.forget(household);
    let (other, _) = households_in(&sim, a)
        .into_iter()
        .find(|h| h.0 != household)
        .expect("another household");
    let tonight = sim.now().day_index() + 1;
    told_stayed_on(&mut sim, other, tonight - 1);
    sim.advance_minutes(20).expect("lives");
    assert_eq!(stayed_told(&sim, household), vec![2], "its own told");
}

#[test]
fn a_household_that_stayed_with_a_plan_it_could_carry_out_is_told_as_choosing_to() {
    // The scene's household knows the other settlement by word, so staying is not all it could
    // do: when it stays, it is told as choosing to (1), and the tally counts it not trapped.
    let (mut sim, _, _, household) = scene();
    stays_again(&mut sim, household);
    let t = sim.people().giving_up_tally;
    assert_eq!(t.trapped, 0, "{t:?}");
    assert_eq!(stayed_told(&sim, household), vec![1], "{t:?}");
}

/// The hungry-outlook brief, option (a) (the owner's choice of 2026-11-30): a household whose
/// outlook is short reconsiders among the same screened plans whatever its depletion, on the
/// nights of its own phase of `outlook_review_days`.
mod outlook {
    use super::*;
    use civ_agents::population::{depleted, outlook_night};

    /// World 10 ten minutes before a midnight: a household of the first settlement with two
    /// members or more holding `days` of dried meat (not sown, and kept for months), its people a
    /// tenth into their bodies' reserve (under `leave_at_depletion`, so its hazard cannot open).
    /// Its neighbours hold nine days of grain each (none to spare: under twice the days they keep),
    /// rested, and a crop of their own ripe within three weeks, so neither door opens for them: it
    /// is the only household that may reconsider. The rules are the content's.
    pub(super) fn outlook_scene(days: f64) -> (Sim, PermanentId, PermanentId) {
        let mut sim = world_knowing(10, 50, &[50], true);
        let a = sim.land().settlements[0].id;
        let homes = households_in(&sim, a);
        let household = homes
            .iter()
            .find(|h| h.1.len() >= 2)
            .expect("a household of two")
            .0;
        to_before_midnight(&mut sim, 10);
        let others: Vec<PermanentId> = homes
            .iter()
            .map(|h| h.0)
            .filter(|&h| h != household)
            .collect();
        nothing_to_spare(&mut sim, &others, 9.0);
        // Rested, so none of them is in want of what it holds.
        holding(&mut sim, &others, 9.0, 0.0);
        let meat = goods_at(&sim, "core:good/dried_meat");
        holding_of(&mut sim, &[household], meat, days, 0.1);
        settled_a_week_ago(&mut sim, &[household]);
        (sim, a, household)
    }

    /// Households `homes`' people came to live where they live a week (`outlook_review_days`)
    /// before today, not today: a household weighs its outlook only once it has lived where it
    /// is for that long.
    fn settled_a_week_ago(sim: &mut Sim, homes: &[PermanentId]) {
        let week = sim.rules().people.giving_up.outlook_review_days as i64;
        let since = SimTime::from_minutes((sim.now().day_index() - week) * 24 * 60);
        let pop = sim.people_mut_for_tests();
        let members: Vec<PermanentId> = homes
            .iter()
            .filter_map(|&h| pop.household(h))
            .flat_map(|x| x.members.clone())
            .collect();
        for m in members {
            if let Some(stay) = pop.records.get_mut(&m).and_then(|r| r.residence.last_mut()) {
                stay.since = stay.since.min(since);
            }
        }
    }

    fn goods_at(sim: &Sim, id: &str) -> usize {
        sim.rules()
            .catalog
            .goods
            .iter()
            .position(|g| g.id == id)
            .expect(id)
    }

    /// The world's seed, for the phase of the nights a household may weigh its outlook.
    fn seed(sim: &mut Sim) -> u64 {
        sim.with_ctx_for_tests(|_, ctx| ctx.seed)
    }

    /// The days to `household`'s next harvest, as the hazard and the outlook reckon the wait.
    fn wait(sim: &Sim, household: PermanentId) -> f64 {
        let crop = sim.rules().catalog.crops[0].clone();
        let day = sim.now().day_index();
        let fields = sim
            .land()
            .fields
            .iter()
            .filter(|f| f.household == household);
        civ_agents::farm::days_to_harvest(&crop, fields, day)
    }

    /// The mean share of their bodies' reserve `household`'s members have drawn.
    fn worn(sim: &Sim, household: PermanentId) -> f64 {
        let (now, params) = (sim.now(), &sim.rules().people);
        let pop = sim.people();
        let m = &pop.household(household).expect("lives").members;
        m.iter()
            .filter_map(|&p| pop.person(p))
            .map(|p| depleted(p, now, params))
            .sum::<f64>()
            / m.len() as f64
    }

    /// `household`'s food, in days of its need.
    fn food_days(sim: &Sim, household: PermanentId) -> f64 {
        let x = sim.people().household(household).expect("lives");
        let need = sim.rules().people.household.daily_kcal_per_person * x.members.len() as f64;
        let goods = &sim.rules().catalog.goods;
        let kcal: f64 = x
            .stores
            .iter()
            .enumerate()
            .map(|(g, kg)| kg * goods[g].kcal_per_kg)
            .sum();
        kcal / need
    }

    /// What the next `nights` midnights of [`outlook_scene`] brought.
    #[derive(Debug, Default)]
    struct Nights {
        /// The days a household reconsidered (only the scene's may), on its outlook alone.
        reconsidered: Vec<i64>,
        on_outlook: Vec<i64>,
        /// The days the scene's household's phase opened the outlook's door.
        open: Vec<i64>,
        /// The most its members had drawn of their reserve, and the least food it held, in days
        /// of its need, on a night it reconsidered.
        worst: f64,
        least_food: f64,
    }

    fn nights(sim: &mut Sim, household: PermanentId, nights: usize) -> Nights {
        let (seed, period) = (seed(sim), sim.rules().people.giving_up.outlook_review_days);
        let mut out = Nights {
            least_food: f64::INFINITY,
            ..Nights::default()
        };
        for _ in 0..nights {
            let before = sim.people().giving_up_tally;
            sim.advance_minutes(20).expect("lives");
            let day = sim.now().day_index();
            let t = tally_since(sim, before);
            if t.reconsidered > 0 {
                out.reconsidered.push(day);
                out.worst = out.worst.max(worn(sim, household));
                out.least_food = out.least_food.min(food_days(sim, household));
            }
            if t.on_outlook > 0 {
                out.on_outlook.push(day);
            }
            if outlook_night(seed, household, day, period) {
                out.open.push(day);
            }
            to_before_midnight(sim, 10);
        }
        out
    }

    #[test]
    fn a_household_with_a_month_s_food_and_no_harvest_near_reconsiders_while_it_can_walk() {
        let (mut sim, _, household) = outlook_scene(30.0);
        let at = sim.rules().people.household.leave_at_depletion;
        let short = sim.rules().people.giving_up.outlook_short;
        let w = wait(&sim, household);
        assert!(30.0 < short * w, "no harvest within the wait: {w} days");
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "one night of its phase in a week: {n:?}");
        assert_eq!(
            n.reconsidered, n.open,
            "it reconsidered on its phase's night"
        );
        assert_eq!(n.on_outlook, n.open, "on its outlook alone");
        assert!(
            n.worst < at,
            "its people under the hazard's depletion: {n:?}"
        );
        assert!(n.least_food > 1.0, "with food in hand: {n:?}");
    }

    #[test]
    fn a_household_whose_harvest_comes_within_the_wait_does_not_reconsider_on_its_outlook() {
        let (mut sim, _, household) = outlook_scene(35.0);
        // A crop of its own ripe in five weeks: past the hazard's `leave_unless_ripe_within_days`
        // (30), so only the outlook's reckoning keeps it from weighing.
        sow(&mut sim, household, 0, 35);
        let short = sim.rules().people.giving_up.outlook_short;
        let w = wait(&sim, household);
        assert!(
            w < 45.0 && 35.0 >= short * w,
            "its harvest within the wait: {w} days"
        );
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "{n:?}");
        assert!(n.reconsidered.is_empty(), "{n:?}");
    }

    #[test]
    fn a_household_with_food_for_the_wait_does_not_reconsider_on_its_outlook() {
        let (sim, _, household) = outlook_scene(1.0);
        let w = wait(&sim, household);
        let (mut sim, _, household) = outlook_scene(w + 7.0);
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "{n:?}");
        assert!(n.reconsidered.is_empty(), "{n:?}");
    }

    #[test]
    fn a_household_reconsiders_on_its_outlook_at_most_once_a_week() {
        // Two months' food (still under half the wait), so it holds food in hand all the while.
        let (mut sim, _, household) = outlook_scene(60.0);
        // It knows nowhere to go and is told of nowhere, so it stays, short still, rather than
        // walk to where others could spare it more; and every stay is told.
        sim.people_mut_for_tests().known_places.forget(household);
        people_rules(&mut sim).places.share_told = 0.0;
        people_rules(&mut sim).giving_up.stayed_told_days = 1.0;
        let n = nights(&mut sim, household, 16);
        assert!(n.reconsidered.len() >= 2, "{n:?}");
        assert_eq!(n.reconsidered, n.open, "only on the nights of its phase");
        assert!(n.reconsidered.windows(2).all(|w| w[1] - w[0] == 7), "{n:?}");
        assert_eq!(
            stayed_told(&sim, household).len(),
            n.reconsidered.len(),
            "{n:?}"
        );
    }

    #[test]
    fn the_nights_a_household_may_weigh_its_outlook_are_a_period_apart_and_keyed() {
        // A function of the world's seed, the household and the day alone (ADR-0011 §4).
        let mut phases = std::collections::BTreeSet::new();
        for raw in 1..200u64 {
            let h = PermanentId::from_raw(raw).expect("non-zero");
            let days: Vec<i64> = (-30..60)
                .filter(|&d| outlook_night(10, h, d, 7.0))
                .collect();
            assert!(days.windows(2).all(|w| w[1] - w[0] == 7), "{h}: {days:?}");
            assert!(days.len() >= 12);
            phases.insert(days[0].rem_euclid(7));
            let again: Vec<i64> = (-30..60)
                .filter(|&d| outlook_night(10, h, d, 7.0))
                .collect();
            assert_eq!(days, again);
        }
        assert_eq!(phases.len(), 7, "households' phases spread over the week");
        // A period of one day is every night.
        let h = PermanentId::from_raw(5).expect("non-zero");
        assert!((0..10).all(|d| outlook_night(3, h, d, 1.0)));
    }

    #[test]
    fn staying_remains_drawn_by_most_households_with_food_in_hand() {
        // Every household of the first settlement holds just under ten days of dried meat (none
        // to spare, and none of it sown), its people a tenth into their reserve, knowing the
        // second settlement by word: each weighs its outlook at most once in the week, most of
        // them with food in hand still, and most of those stay.
        let mut sim = world_knowing(10, 50, &[50], true);
        let a = sim.land().settlements[0].id;
        to_before_midnight(&mut sim, 10);
        let homes: Vec<PermanentId> = households_in(&sim, a).iter().map(|h| h.0).collect();
        let meat = goods_at(&sim, "core:good/dried_meat");
        holding_of(&mut sim, &homes, meat, 9.9, 0.1);
        settled_a_week_ago(&mut sim, &homes);
        let before = sim.people().giving_up_tally;
        for _ in 0..7 {
            sim.advance_minutes(20).expect("lives");
            to_before_midnight(&mut sim, 10);
        }
        let t = tally_since(&sim, before);
        // Each at most once in the week; most of them on their outlook (one whose food ran under
        // a day's need before its night is the hazard's, or one it gave or shared away).
        let n = homes.len() as u64;
        assert!(
            t.reconsidered <= n && 2 * t.reconsidered > n,
            "each at most once, most of them: {t:?}"
        );
        assert_eq!(t.on_outlook, t.reconsidered, "{t:?}");
        assert!(2 * t.stayed > t.reconsidered, "most stay: {t:?}");
    }

    #[test]
    fn a_household_that_came_within_the_week_does_not_weigh_its_outlook_until_a_week_is_out() {
        // A move makes a new household and a new phase: the week counts from when its people
        // came to live where they live (their saved residences), so it never weighs its outlook
        // again within a week of the move that brought it (the owner's cool-down).
        let (mut sim, _, household) = outlook_scene(60.0);
        let came = sim.now().day_index();
        let members = sim
            .people()
            .household(household)
            .expect("lives")
            .members
            .clone();
        for m in &members {
            let r = sim
                .people_mut_for_tests()
                .records
                .get_mut(m)
                .expect("on record");
            r.residence.last_mut().expect("lives somewhere").since =
                SimTime::from_minutes(came * 24 * 60);
        }
        let n = nights(&mut sim, household, 14);
        let week = sim.rules().people.giving_up.outlook_review_days as i64;
        let due: Vec<i64> = n
            .open
            .iter()
            .copied()
            .filter(|&d| d - came >= week)
            .collect();
        assert!(
            n.open.iter().any(|&d| d - came < week),
            "a night of its phase falls within the week: {n:?}"
        );
        assert_eq!(n.reconsidered, due, "only once the week is out: {n:?}");
        assert!(!due.is_empty(), "{n:?}");
    }

    /// Sets the day `household`'s member `member` came to live where they live (its latest
    /// residence) to day `day`.
    fn came_on(sim: &mut Sim, member: PermanentId, day: i64) {
        let r = sim
            .people_mut_for_tests()
            .records
            .get_mut(&member)
            .expect("on record");
        r.residence.last_mut().expect("lives somewhere").since =
            SimTime::from_minutes(day * 24 * 60);
    }

    #[test]
    fn a_household_weighs_its_outlook_on_the_night_a_week_is_out_since_it_came() {
        // Coverage (the twenty-third pass): the week from the move that brought it is counted
        // whole. Its people came exactly `outlook_review_days` before the first night of its
        // phase: it weighs its outlook that night, not a week later.
        let (mut sim, _, household) = outlook_scene(30.0);
        let (seed, period) = (
            seed(&mut sim),
            sim.rules().people.giving_up.outlook_review_days,
        );
        let today = sim.now().day_index();
        let first = (today + 1..=today + 7)
            .find(|&d| outlook_night(seed, household, d, period))
            .expect("a night of its phase within the week");
        let came = first - period as i64;
        let members = sim
            .people()
            .household(household)
            .expect("lives")
            .members
            .clone();
        for m in members {
            came_on(&mut sim, m, came);
        }
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open, vec![first], "{n:?}");
        assert_eq!(n.reconsidered, vec![first], "{n:?}");
    }

    #[test]
    fn a_member_who_came_since_does_not_restart_the_households_week() {
        // Coverage (the twenty-third pass): its people came to live where they live when the
        // first of them did. One member come today (married or born in since) does not hold back
        // a household that has lived there a week: it weighs its outlook on its phase's night.
        let (mut sim, _, household) = outlook_scene(30.0);
        let today = sim.now().day_index();
        let member = sim.people().household(household).expect("lives").members[0];
        came_on(&mut sim, member, today);
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "{n:?}");
        assert_eq!(n.reconsidered, n.open, "{n:?}");
    }

    #[test]
    fn a_household_counts_its_own_spare_once_as_its_food() {
        // Coverage (the twenty-third pass): what a household with food in hand could spare is
        // its own food, counted once; the others' spare it may share in is theirs alone. Holding
        // under half its need over the wait (`outlook_short`) each evening, its neighbours nine
        // days each (what it holds above twice the days it keeps it otherwise gives within days),
        // its outlook is short, though its food above twice its days, counted again as spare,
        // would cover it.
        let (sim, _, household) = outlook_scene(1.0);
        let w = wait(&sim, household);
        let short = sim.rules().people.giving_up.outlook_short;
        let keep = 2.0 * sim.rules().people.household.food_target_days;
        // Its night falls within the week, the wait a week shorter at most by then.
        let days = 0.9 * short * (w - 7.0);
        assert!(
            2.0 * days - keep >= short * w,
            "{days} days held over a wait of {w}"
        );
        let (mut sim, a, household) = outlook_scene(days);
        let meat = goods_at(&sim, "core:good/dried_meat");
        let others: Vec<PermanentId> = households_in(&sim, a)
            .iter()
            .map(|h| h.0)
            .filter(|&h| h != household)
            .collect();
        let (seed, period) = (
            seed(&mut sim),
            sim.rules().people.giving_up.outlook_review_days,
        );
        let (mut open, mut reconsidered) = (Vec::new(), Vec::new());
        for _ in 0..7 {
            // Its neighbours as the scene leaves them, nine days each and none to spare, and it
            // as it was: what it gave them in the day is not theirs to spare at its night.
            holding(&mut sim, &others, 9.0, 0.0);
            holding_of(&mut sim, &[household], meat, days, 0.1);
            let before = sim.people().giving_up_tally;
            sim.advance_minutes(20).expect("lives");
            let day = sim.now().day_index();
            if tally_since(&sim, before).reconsidered > 0 {
                reconsidered.push(day);
            }
            if outlook_night(seed, household, day, period) {
                open.push(day);
            }
            to_before_midnight(&mut sim, 10);
        }
        eprintln!("a wait of {w:.1} days, {days:.1} held: {reconsidered:?} of {open:?}");
        assert_eq!(open.len(), 1, "{open:?}");
        assert_eq!(reconsidered, open);
    }

    #[test]
    fn a_household_with_food_in_hand_reconsiders_on_its_outlook_whatever_the_hazard() {
        // Coverage (the twenty-third pass): the hazard's draw is for a household out of food and
        // worn. One that weighs its outlook with food in hand reconsiders on its outlook alone,
        // however sure the hazard's draw would be: with the hazard drawing every night it may,
        // its night is still counted on its outlook.
        let (mut sim, _, household) = outlook_scene(30.0);
        people_rules(&mut sim).household.leave_per_day = 1.0;
        people_rules(&mut sim).household.leave_stay = -100.0;
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "{n:?}");
        assert_eq!(n.reconsidered, n.open, "{n:?}");
        assert_eq!(n.on_outlook, n.open, "{n:?}");
    }

    #[test]
    fn a_household_out_of_food_is_left_to_the_hazard() {
        // Under a day's food, its people under the hazard's depletion and the hazard never
        // drawing: the outlook's door is for a household with food in hand, so it does not
        // reconsider on the nights of its phase.
        let (mut sim, _, household) = outlook_scene(0.5);
        people_rules(&mut sim).household.leave_per_day = 0.0;
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "{n:?}");
        assert!(n.reconsidered.is_empty(), "{n:?}");
    }

    #[test]
    fn a_world_saved_the_night_a_household_reconsidered_on_its_outlook_goes_on_alike() {
        let (mut sim, _, household) = outlook_scene(30.0);
        let mut found = false;
        for _ in 0..7 {
            let before = sim.people().giving_up_tally;
            sim.advance_minutes(20).expect("lives");
            if tally_since(&sim, before).on_outlook > 0 {
                found = true;
                break;
            }
            to_before_midnight(&mut sim, 10);
        }
        assert!(found, "it reconsidered on its outlook within the week");
        assert!(worn(&sim, household) < sim.rules().people.household.leave_at_depletion);
        saves_and_goes_on_alike(&mut sim, 48 * 60);
    }

    /// The thirty-fourth coverage pass (principle (f), read by the outlook): neighbours holding
    /// forty days each, beyond twice the days they keep but short of their wait to their crop
    /// and the harvest's margin, have nothing to spare it, so its outlook is as short as with
    /// nothing at all.
    #[test]
    fn neighbours_food_short_of_their_own_wait_is_nothing_to_spare_on_the_outlook() {
        let (mut sim, a, household) = outlook_scene(30.0);
        let others: Vec<PermanentId> = households_in(&sim, a)
            .iter()
            .map(|h| h.0)
            .filter(|&h| h != household)
            .collect();
        holding(&mut sim, &others, 40.0, 0.0);
        let hh = sim.rules().people.household.clone();
        assert!(40.0 > 2.0 * hh.food_target_days + 7.0);
        assert!(wait(&sim, others[0]) + hh.harvest_margin_days > 40.0);
        let n = nights(&mut sim, household, 7);
        assert_eq!(n.open.len(), 1, "{n:?}");
        assert_eq!(n.reconsidered, n.open, "{n:?}");
    }

    /// The thirty-fourth coverage pass (principle (f), read by the outlook): what others could
    /// spare a household counts its own spare once, and it has none while its food is short of
    /// its wait to its harvest and the margin, however much more than twice its days of food it
    /// holds. Its neighbours' spare is set, on the evening before its phase's night, so that what
    /// it holds and is spared covers its need over the wait a little over `outlook_short`: it does
    /// not reconsider on its outlook.
    #[test]
    fn a_household_with_food_short_of_its_wait_counts_none_of_it_spare_against_its_outlook() {
        let (mut sim, a, household) = outlook_scene(50.0);
        let (seed, period) = (
            seed(&mut sim),
            sim.rules().people.giving_up.outlook_review_days,
        );
        let mut evenings = 0;
        while !outlook_night(seed, household, sim.now().day_index() + 1, period) {
            sim.advance_minutes(20).expect("lives");
            to_before_midnight(&mut sim, 10);
            evenings += 1;
            assert!(evenings < 8, "its phase's night within a week");
        }
        let others: Vec<(PermanentId, usize)> = households_in(&sim, a)
            .iter()
            .filter(|h| h.0 != household)
            .map(|h| (h.0, h.1.len()))
            .collect();
        let hh = sim.rules().people.household.clone();
        let short = sim.rules().people.giving_up.outlook_short;
        // The waits as midnight reckons them, a day on.
        let w = wait(&sim, household) - 1.0;
        let held = 50.0;
        assert!(
            held < w + hh.harvest_margin_days,
            "none of its own to spare"
        );
        // Half of what it would spare beyond twice its days of food, were that its keep.
        let over = (held - 2.0 * hh.food_target_days) / 2.0;
        assert!(short * w > held + over, "{short} of {w} days");
        let members = sim
            .people()
            .household(household)
            .expect("lives")
            .members
            .len() as f64;
        // Others' spare, in days of its need, putting its cover `over` days above the outlook's.
        let spare_days = short * w + over - held;
        let heads: usize = others.iter().map(|o| o.1).sum();
        let each = spare_days * members / heads as f64;
        for &(h, _) in &others {
            let keep =
                (2.0 * hh.food_target_days).max(wait(&sim, h) - 1.0 + hh.harvest_margin_days);
            holding(&mut sim, &[h], keep + each, 0.0);
        }
        let meat = goods_at(&sim, "core:good/dried_meat");
        holding_of(&mut sim, &[household], meat, held, 0.1);
        let before = sim.people().giving_up_tally;
        sim.advance_minutes(20).expect("lives");
        assert!(outlook_night(
            seed,
            household,
            sim.now().day_index(),
            period
        ));
        let t = tally_since(&sim, before);
        assert_eq!(t.reconsidered, 0, "{t:?}");
    }
}

/// Sows a field of half a hectare for `household`, the `slot`th east of its settlement's hearth,
/// whose crop is ripe in `ripe_in` days.
fn sow(sim: &mut Sim, household: PermanentId, slot: i32, ripe_in: i64) {
    use civ_land::{Field, FieldSoil, FieldStage, Party, RectCm};
    let now = sim.now();
    let day = now.day_index();
    let crop = sim.rules().catalog.crops[0].clone();
    let hearth = sim.land().settlements[0].hearth_m;
    let id = sim.allocate_id_for_tests();
    let at = |o: f32| ((f64::from(o) + 60.0) * 100.0) as i32;
    let east = slot * 7_500;
    sim.land_mut_for_tests().fields.push(Field {
        id,
        household,
        holder: Party::Household(household),
        lease: None,
        rect: RectCm {
            x: at(hearth.0) + east,
            y: at(hearth.1),
            w: 7_000,
            h: 7_000,
        },
        crop: 0,
        stage: FieldStage::Sown,
        stage_since: now,
        work_h: 0.0,
        tended_h: 1.0e6,
        ground: 1.0,
        clear_h_per_ha: 0.0,
        broken: true,
        sown_day: day + ripe_in - i64::from(crop.grow_days),
        sown_share: 1.0,
        sheaves_kg: 0.0,
        home_kg: 0.0,
        harvests: 0,
        water_mm: 100.0,
        need_mm: 0.0,
        got_mm: 0.0,
        soil: FieldSoil {
            fast_n: 50.0,
            slow_n: 1000.0,
            supply_n: 100.0,
            record: Vec::new(),
        },
        last_flood_depth_cm: 0,
        submerged_days: 0,
        reserved: None,
        left_by: None,
    });
}

// Vehicles as carrying capacity when giving up (plan §8 28, fifth item; brief §3.2, §9.4: the
// owner's call of 2026-11-28).

/// A lane for carts along today's walk from `from` to `to` (metres), as a way-builder would lay
/// one: the cells a walk between them goes over, with a cart's deck over each river it fords
/// (six members of 25 cm, as `carts.rs` lays one).
fn cart_lane(sim: &mut Sim, from: (f32, f32), to: (f32, f32)) {
    use civ_land::crossings::{Crossing, CrossingOwner, CrossingState};
    use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, WALK, Way};
    let map = sim.map().clone();
    let RouteResult::Found(route) = sim.nav().route(
        &map.elevation,
        cell_of(&map, from),
        cell_of(&map, to),
        &|_| 0.0,
        2_000_000,
    ) else {
        panic!("a walk between them");
    };
    let now = sim.now();
    let today = now.day_index();
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("the core has a log footbridge") as u16;
    let owner = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h.id)
        .min()
        .expect("a household");
    // Each run of river cells on the walk, between the land cells either side of it.
    let cells = &route.cells;
    let mut fords: Vec<([u32; 2], Vec<u32>)> = Vec::new();
    let mut i = 0;
    while i < cells.len() {
        let w = map.water[cells[i] as usize];
        if w == civ_world::WATER_LAND {
            i += 1;
            continue;
        }
        assert_eq!(w, civ_world::WATER_RIVER, "a walk fords rivers only");
        let start = i;
        while i < cells.len() && map.water[cells[i] as usize] == civ_world::WATER_RIVER {
            i += 1;
        }
        assert!(start > 0 && i < cells.len(), "a ford between two banks");
        fords.push(([cells[start - 1], cells[i]], cells[start..i].to_vec()));
    }
    for (banks, wet) in fords {
        let id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.crossings.list.push(Crossing {
            id,
            system,
            banks,
            span_m: wet.len() as f32 * map.cell_size_m,
            cells: wet,
            members: 6,
            diameter_cm: 25.0,
            quality: 1.0,
            loss: 0.0,
            owner: CrossingOwner::Household(owner),
            labour_h: 0.0,
            skill_h: 0.0,
            begun: now,
            state: CrossingState::Open { since: today },
            shares: Vec::new(),
            crew: (0, 0),
        });
        land.crossings.changed();
    }
    let way = sim.allocate_id_for_tests();
    let land = sim.land_mut_for_tests();
    land.ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: route.cells,
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK | CART,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    land.ways.changed();
}

/// A made handcart of household `owner`, standing at its door: its id.
fn handcart_at_door(sim: &mut Sim, owner: PermanentId) -> PermanentId {
    let v = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let door = cell_of(sim.map(), home_of(sim, owner)) as u32;
    let today = sim.now().day_index();
    let id = sim.allocate_id_for_tests();
    let land = sim.land_mut_for_tests();
    land.carts.list.push(civ_land::boats::Boat {
        id,
        vehicle: v as u16,
        owner,
        at: door,
        made: today,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    land.carts.changed();
    id
}

/// The handcart's payload, kilograms, and a back's load.
fn payload_and_back(sim: &Sim) -> (f64, f64) {
    let catalog = &sim.rules().catalog;
    let v = catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    (
        catalog.vehicles[v].payload_kg,
        sim.rules().people.household.carry_kg,
    )
}

/// Where cart `id` stands and whose it is.
fn cart_at(sim: &Sim, id: PermanentId) -> (PermanentId, u32) {
    sim.land()
        .carts
        .list
        .iter()
        .find(|c| c.id == id)
        .map(|c| (c.owner, c.at))
        .expect("the cart")
}

/// [`scene`], its household of three or more brought to two able walkers: the rest are past
/// `collapse_depletion` and carried, heavier together than the two can carry on their backs
/// (`carry_kg` each), and it holds a day of grain and 100 kg of stone, beyond what two backs
/// carry. A lane for carts runs from its door to the second settlement's hearth if `lane`. The
/// world, the second settlement, the household and its two walkers.
fn two_walkers_scene(lane: bool) -> (Sim, PermanentId, PermanentId, [PermanentId; 2]) {
    let mut sim = world_knowing(10, 50, &[50], true);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let now = sim.now();
    let params = sim.rules().people.clone();
    let gp = &params.giving_up;
    let mass = |sim: &Sim, p: PermanentId| {
        let q = sim.people().person(p).expect("lives");
        civ_agents::needs::mass_kg(&params.energy, q.sex, q.age_years(now))
    };
    let back = params.household.carry_kg;
    // A household whose two oldest walk, the rest weighing more than two backs carry.
    let (household, members) = households_in(&sim, a)
        .into_iter()
        .find(|(_, m)| {
            let mut m = m.clone();
            m.sort_by(|&x, &y| {
                let age = |p| sim.people().person(p).expect("lives").age_years(now);
                age(y).total_cmp(&age(x)).then(x.cmp(&y))
            });
            m.len() >= 3
                && m[..2].iter().all(|&p| {
                    sim.people()
                        .person(p)
                        .is_some_and(|q| q.age_years(now) >= gp.walking_age_years)
                })
                && m[2..].iter().map(|&p| mass(&sim, p)).sum::<f64>() > 2.0 * back
        })
        .expect("a household of two walkers and others heavier than two loads");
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
    hungry(&mut sim, &[household], 1.0, 0.35);
    let mut by_age = members.clone();
    by_age.sort_by(|&x, &y| {
        let age = |p| sim.people().person(p).expect("lives").age_years(now);
        age(y).total_cmp(&age(x)).then(x.cmp(&y))
    });
    let walkers = [by_age[0], by_age[1]];
    let stone = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/stone")
        .expect("stone");
    {
        let pop = sim.people_mut_for_tests();
        for (_, p) in pop.people.iter_mut() {
            if by_age[2..].contains(&p.id) {
                let reserve = civ_agents::population::reserve_kcal(p, now, &params);
                p.energy_kcal = (-(gp.collapse_depletion + 0.05) * reserve) as f32;
            }
        }
        for (_, x) in pop.households.iter_mut() {
            if x.id == household {
                x.stores[stone] = 100.0;
            }
        }
        pop.forget_views();
    }
    if lane {
        let (door, hearth) = (home_of(&sim, household), sim.land().settlements[1].hearth_m);
        cart_lane(&mut sim, door, hearth);
    }
    (sim, b, household, walkers)
}

/// Brief §9.4: a handcart a way would bring, pulled by one of two walkers, carries what their
/// backs cannot. Without it the plan fails the carrying test; with it, it passes.
#[test]
fn a_pulled_handcart_carries_what_two_backs_cannot_and_the_plan_passes() {
    let (mut sim, b, household, _) = two_walkers_scene(true);
    let (payload, back) = payload_and_back(&sim);
    assert!(payload > back, "a handcart carries more than a back");
    let without = plans(&mut sim, household, 0.0);
    assert!(
        plan_to(&without, MoveTo::Settlement(b)).is_none(),
        "{without:?}"
    );
    handcart_at_door(&mut sim, household);
    let with = plans(&mut sim, household, 0.0);
    assert!(plan_to(&with, MoveTo::Settlement(b)).is_some(), "{with:?}");
}

/// The same household without the cart is screened out under carrying at its midnight, and
/// with it is not: of two worlds alike but for the cart, one more plan is counted so without it.
#[test]
fn without_the_cart_the_plan_is_counted_under_carrying() {
    let (mut sim, _, household, _) = two_walkers_scene(true);
    let without = weighed_at_midnight(&mut sim).screened.carry;
    let (mut sim, _, again, _) = two_walkers_scene(true);
    assert_eq!(household, again);
    handcart_at_door(&mut sim, household);
    let with = weighed_at_midnight(&mut sim).screened.carry;
    assert_eq!(without, with + 1, "{without} without the cart, {with} with");
}

/// Brief §9.4: a cart no way would bring to the destination (here no lane for its wheels) is not
/// counted: the plan fails as if there were none.
#[test]
fn a_cart_with_no_way_to_the_destination_is_not_counted() {
    let (mut sim, b, household, _) = two_walkers_scene(false);
    handcart_at_door(&mut sim, household);
    let views = plans(&mut sim, household, 0.0);
    assert!(
        plan_to(&views, MoveTo::Settlement(b)).is_none(),
        "{views:?}"
    );
}

/// [`moving_scene`] with 2000 kg of stone (more than its walkers carry, carts and all), a lane for carts from its door to the second
/// settlement's hearth and `carts` handcarts at its door, at most as many as it has members
/// (`usize::MAX`: as many, more than its walkers can pull). The world, the second settlement,
/// the household, its members and the carts.
fn moving_with_carts(
    carts: usize,
) -> (
    Sim,
    PermanentId,
    PermanentId,
    Vec<PermanentId>,
    Vec<PermanentId>,
) {
    carts_scene(carts, true)
}

/// [`moving_with_carts`], with the lanes out from the second settlement's hearth if `out`.
fn carts_scene(
    carts: usize,
    out: bool,
) -> (
    Sim,
    PermanentId,
    PermanentId,
    Vec<PermanentId>,
    Vec<PermanentId>,
) {
    let (mut sim, _, b, household, members) = moving_scene();
    let stone = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/stone")
        .expect("stone");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores[stone] = 2000.0;
        }
    }
    let (door, hearth) = (home_of(&sim, household), sim.land().settlements[1].hearth_m);
    cart_lane(&mut sim, door, hearth);
    // And lanes 60 m out from the second's hearth, so that the door of the home the household is
    // given there joins a way wherever it is sited: a cart is counted on arrival only where its
    // way comes to that door (§8 29, second item), and the scene is of the carts, not of where
    // the home falls (the home site, 20 m from the hearth, is one no lane to the hearth reaches:
    // `carts_scene(_, false)`).
    for k in (0..8).filter(|_| out) {
        let angle = k as f32 * std::f32::consts::TAU / 8.0;
        let at = (hearth.0 + 60.0 * angle.cos(), hearth.1 + 60.0 * angle.sin());
        let cell = cell_of(sim.map(), at);
        if sim.map().water[cell] == civ_world::WATER_LAND && sim.nav().walkable(cell) {
            cart_lane(&mut sim, hearth, at);
        }
    }
    let ids = (0..carts.min(members.len()))
        .map(|_| handcart_at_door(&mut sim, household))
        .collect();
    (sim, b, household, members, ids)
}

/// Runs `sim` from before its midnight to the minute `household`'s move ends: the move as
/// decided.
fn move_to_the_end(sim: &mut Sim, household: PermanentId) -> PendingMove {
    sim.advance_minutes(20).expect("lives");
    let m = sim
        .people()
        .moves
        .get(&household)
        .cloned()
        .expect("it chose to move");
    while sim.people().moves.contains_key(&household) {
        sim.advance_minutes(1).expect("lives");
    }
    m
}

/// Brief §9.3(b), §9.4: on arrival the household keeps what its backs and its pulled carts
/// carried: less is left than without them, by each cart's payload less the back its puller did
/// not carry with. The carts pulled are at its new door; one nobody could pull stays at the old
/// door in the old household's name.
#[test]
fn pulled_carts_go_to_the_new_home_and_less_is_left_by_their_payload_less_a_back() {
    let (payload, back) = payload_and_back(&moving_with_carts(0).0);
    // Kilograms left with `carts` handcarts at the door, and the move as decided.
    let left = |carts: usize| {
        let (mut sim, _, household, _, _) = moving_with_carts(carts);
        let before = sim.people().giving_up_tally.abandoned_kg;
        let m = move_to_the_end(&mut sim, household);
        (sim.people().giving_up_tally.abandoned_kg - before, m)
    };
    let (left_without, m) = left(0);
    assert!(m.pulled.is_empty());
    // One cart: less is left by its payload less the back its puller does not carry with.
    let (left_one, m) = left(1);
    assert_eq!(m.pulled.len(), 1, "{m:?}");
    assert!(
        (left_without - left_one - (payload - back)).abs() < 1e-6,
        "left {left_without} kg without a cart, {left_one} with one"
    );
    // A cart for every member: each walker pulls one, and the rest nobody can pull.
    let (mut sim, b, household, members, carts) = moving_with_carts(usize::MAX);
    let old_door = cell_of(sim.map(), home_of(&sim, household)) as u32;
    let before = sim.people().giving_up_tally.abandoned_kg;
    let m = move_to_the_end(&mut sim, household);
    let left_with = sim.people().giving_up_tally.abandoned_kg - before;
    let walkers = m.movers.iter().filter(|v| v.carrier).count();
    assert!(
        walkers < carts.len(),
        "more carts ({}) than walkers ({walkers})",
        carts.len()
    );
    assert_eq!(m.pulled.len(), walkers, "each walker pulls one: {m:?}");
    assert!(
        members.iter().all(|&p| settlement_of(&sim, p) == Some(b)),
        "all arrived"
    );
    let gain = walkers as f64 * (payload - back);
    assert!(
        (left_without - left_with - gain).abs() < 1e-6,
        "left {left_without} kg without carts, {left_with} with; {gain} expected less"
    );
    let pulled: Vec<PermanentId> = m.pulled.iter().map(|p| p.vehicle).collect();
    let pop = sim.people();
    let p = pop.person(members[0]).expect("lives");
    let x = pop.household(p.household).expect("its new household");
    assert_eq!(x.settlement, Some(b));
    let new_door = cell_of(sim.map(), x.home) as u32;
    for c in &carts {
        let (owner, at) = cart_at(&sim, *c);
        if pulled.contains(c) {
            assert_eq!((owner, at), (x.id, new_door), "cart {c} pulled there");
        } else {
            assert_eq!((owner, at), (household, old_door), "cart {c} left");
        }
    }
    assert!(pop.move_problems().is_empty());
}

/// §8 29, second item; brief §9.4 ("each vehicle that a way would bring"): a cart whose lane
/// reaches the destination's hearth but not the home the household is given there is pulled (the
/// move is weighed by the way to the hearth, before the home is sited), but on arrival it is not
/// counted, for it does not come: as much is left as without it, and it stays at the old door in
/// the old household's name. Payload and cart agree: no goods arrive that nothing carried.
#[test]
fn a_cart_whose_way_reaches_the_hearth_but_not_the_new_home_carries_nothing_and_stays() {
    let left = |carts: usize| {
        let (mut sim, _, household, _, ids) = carts_scene(carts, false);
        let old_door = cell_of(sim.map(), home_of(&sim, household)) as u32;
        let before = sim.people().giving_up_tally.abandoned_kg;
        let m = move_to_the_end(&mut sim, household);
        let left = sim.people().giving_up_tally.abandoned_kg - before;
        (sim, household, ids, old_door, m, left)
    };
    let (.., m, left_without) = left(0);
    assert!(m.pulled.is_empty());
    let (sim, household, carts, old_door, m, left_one) = left(1);
    assert_eq!(m.pulled.len(), 1, "pulled, by its way to the hearth: {m:?}");
    // The premise: its lane reaches the hearth, not the new door.
    let pop = sim.people();
    let x = pop
        .household(pop.person(m.movers[0].person).expect("lives").household)
        .expect("its new household");
    assert_eq!(x.settlement, Some(sim.land().settlements[1].id), "it moved");
    let catalog = &sim.rules().catalog;
    let def = &catalog.vehicles[catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart")];
    let wheels = def.wheels(0.0, sim.rules().people.nav.tobler_ms(0.0));
    let map = sim.map().clone();
    let from = cell_centre(&map, old_door as usize);
    let hearth = sim.land().settlements[1].hearth_m;
    assert!(sim.land().cart_way(&map, &wheels, from, hearth).is_some());
    assert!(sim.land().cart_way(&map, &wheels, from, x.home).is_none());
    // Not counted: as much is left as without it, and it stays.
    assert!(
        (left_one - left_without).abs() < 1e-6,
        "left {left_without} kg without a cart, {left_one} with one that stayed"
    );
    assert_eq!(
        cart_at(&sim, carts[0]),
        (household, old_door),
        "the cart stayed"
    );
    assert!(pop.move_problems().is_empty());
}

/// A world saved while a household walks to its refuge pulling carts loads and goes on alike,
/// every section.
#[test]
fn a_world_saved_while_a_household_pulls_its_carts_to_its_refuge_goes_on_alike() {
    let (mut sim, _, household, _, _) = moving_with_carts(usize::MAX);
    sim.advance_minutes(20).expect("lives");
    assert!(
        sim.people()
            .moves
            .get(&household)
            .is_some_and(|m| !m.pulled.is_empty()),
        "it pulls carts"
    );
    let def = move_def(&sim);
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

/// A move that pulls nothing (as one under way in a save from before the vehicles pulled loads,
/// `has_pulled` false) keeps only what its backs carry, and every cart stays at the old door in
/// the old household's name: none goes as ordinary moving would take it.
#[test]
fn a_move_pulling_nothing_leaves_every_cart_where_it_stands() {
    let (mut sim, b, household, members, carts) = moving_with_carts(usize::MAX);
    let old_door = cell_of(sim.map(), home_of(&sim, household)) as u32;
    sim.advance_minutes(20).expect("lives");
    sim.people_mut_for_tests()
        .moves
        .get_mut(&household)
        .expect("it chose to move")
        .pulled
        .clear();
    while sim.people().moves.contains_key(&household) {
        sim.advance_minutes(1).expect("lives");
    }
    assert!(members.iter().all(|&p| settlement_of(&sim, p) == Some(b)));
    for c in &carts {
        assert_eq!(cart_at(&sim, *c), (household, old_door), "cart {c} left");
    }
}

/// Coverage (the twenty-third pass): a cart comes with the household only if the one pulling it
/// arrived (brief §9.3(b), §9.4). Its puller dropped out of the move before setting off: the cart
/// stays at the old door in the old household's name.
#[test]
fn a_cart_whose_puller_did_not_arrive_stays_where_it_stands() {
    let (mut sim, _, household, _, carts) = moving_with_carts(1);
    let old_door = cell_of(sim.map(), home_of(&sim, household)) as u32;
    sim.advance_minutes(20).expect("lives");
    {
        let m = sim
            .people_mut_for_tests()
            .moves
            .get_mut(&household)
            .expect("it chose to move");
        assert_eq!(m.pulled.len(), 1, "{m:?}");
        let by = m.pulled[0].by;
        m.movers
            .iter_mut()
            .find(|v| v.person == by)
            .expect("its puller moves")
            .state = MoverState::Dropped;
    }
    while sim.people().moves.contains_key(&household) {
        sim.advance_minutes(1).expect("lives");
    }
    assert_eq!(
        cart_at(&sim, carts[0]),
        (household, old_door),
        "the cart stayed"
    );
}

/// Coverage (the twenty-third pass): a cart that is no longer the household's when the move ends
/// (here given to another household on the way) neither comes with it nor carries anything for
/// it: as much is left as had it no cart, and the cart stays where it stood in the other's name.
#[test]
fn a_cart_no_longer_the_households_at_the_end_carries_nothing_for_it() {
    let left = |carts: usize| {
        let (mut sim, _, household, _, ids) = moving_with_carts(carts);
        let before = sim.people().giving_up_tally.abandoned_kg;
        sim.advance_minutes(20).expect("lives");
        let given = ids.first().map(|&c| {
            let other = sim
                .people()
                .households
                .iter()
                .map(|(_, x)| x.id)
                .find(|&h| h != household)
                .expect("another household");
            let stood = cart_at(&sim, c).1;
            let land = sim.land_mut_for_tests();
            land.carts
                .list
                .iter_mut()
                .find(|v| v.id == c)
                .expect("the cart")
                .owner = other;
            land.carts.changed();
            (c, other, stood)
        });
        assert_eq!(
            sim.people().moves.get(&household).map(|m| m.pulled.len()),
            Some(carts),
            "the move as decided pulls its carts"
        );
        while sim.people().moves.contains_key(&household) {
            sim.advance_minutes(1).expect("lives");
        }
        if let Some((c, other, stood)) = given {
            assert_eq!(cart_at(&sim, c), (other, stood), "the cart stayed");
        }
        sim.people().giving_up_tally.abandoned_kg - before
    };
    let (without, given) = (left(0), left(1));
    assert!(
        (without - given).abs() < 1e-6,
        "left {without} kg with no cart, {given} with one given away"
    );
}

// Motor carts driven with the trip's fuel when giving up (brief §9.3(b), §9.4; plan §8 28, fifth
// item's "Not yet"): as moving whole took one before (backlog D, twenty-fifth item).

/// The index of good `id`.
fn good(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect("the good")
}

/// The road engine's payload, kilograms, and a back's load.
fn motor_payload_and_back(sim: &Sim) -> (f64, f64) {
    let catalog = &sim.rules().catalog;
    let v = catalog
        .vehicle_index("core:vehicle/road_engine")
        .expect("a road engine");
    (
        catalog.vehicles[v].payload_kg,
        sim.rules().people.household.carry_kg,
    )
}

/// [`moving_with_carts`] with no handcart, 6000 kg of stone (more than its walkers carry, a motor
/// cart and all) and `coal_kg` of coal, and a road engine of its if `motor`. World 10's walk to
/// the second settlement climbs and drops more steeply than a road engine pulls or brakes on (it
/// goes as a cart goes, on its engine's pull, never down a grade beyond its brakes; the last such
/// grade is some ten cells above the hearth), so the engine stands on the lane where it was last
/// left: the cell of it farthest from the second settlement's hearth that it could be driven
/// there from today. The world, the second
/// settlement, the household, its members and the motor cart.
fn moving_with_a_motor_cart(
    motor: bool,
    coal_kg: f64,
) -> (
    Sim,
    PermanentId,
    PermanentId,
    Vec<PermanentId>,
    Option<PermanentId>,
) {
    let (mut sim, b, household, members, _) = moving_with_carts(0);
    let (stone, coal) = (good(&sim, "core:good/stone"), good(&sim, "core:good/coal"));
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores[stone] = 6000.0;
            x.stores[coal] = coal_kg;
        }
    }
    let cart = motor.then(|| {
        let v = sim
            .rules()
            .catalog
            .vehicle_index("core:vehicle/road_engine")
            .expect("a road engine");
        let def = &sim.rules().catalog.vehicles[v];
        let wheels = def.wheels(0.0, sim.rules().people.nav.tobler_ms(0.0));
        let hearth = sim.land().settlements[1].hearth_m;
        let lane = sim.land().ways.list.last().expect("the lane").segments[0]
            .cells
            .clone();
        let map = sim.map().clone();
        let at = lane
            .iter()
            .copied()
            .find(|&c| {
                sim.land()
                    .cart_way(&map, &wheels, cell_centre(&map, c as usize), hearth)
                    .is_some_and(|r| r.0.seconds > 0.0)
            })
            .expect("a cell of the lane a road engine drives to the hearth from");
        let today = sim.now().day_index();
        let id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.carts.list.push(civ_land::boats::Boat {
            id,
            vehicle: v as u16,
            owner: household,
            at,
            made: today,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        land.carts.changed();
        id
    });
    (sim, b, household, members, cart)
}

/// Brief §9.4: a motor cart whose household holds the coal its drive to the destination burns is
/// driven by one of its walkers, counts as carrying in place of that walker's back, goes to the
/// new door in the new household's name, and burns its coal there. Less is left than without it
/// by exactly its payload less a back: the coal it burns rides in it, kept and never left, and is
/// not counted again among the goods carried.
#[test]
fn a_motor_cart_with_the_trips_coal_is_driven_to_the_new_home_and_burns_it() {
    let (payload, back) = motor_payload_and_back(&moving_with_a_motor_cart(false, 0.0).0);
    let left = |motor: bool| {
        let (mut sim, b, household, members, cart) = moving_with_a_motor_cart(motor, 500.0);
        let before = sim.people().giving_up_tally.abandoned_kg;
        let m = move_to_the_end(&mut sim, household);
        assert!(members.iter().all(|&p| settlement_of(&sim, p) == Some(b)));
        (
            sim.people().giving_up_tally.abandoned_kg - before,
            m,
            sim,
            members,
            cart,
            household,
        )
    };
    let (left_without, m, ..) = left(false);
    assert!(m.pulled.is_empty());
    let (left_with, m, sim, members, cart, household) = left(true);
    let cart = cart.expect("a motor cart");
    assert_eq!(m.pulled.len(), 1, "{m:?}");
    assert_eq!(m.pulled[0].vehicle, cart);
    assert!(
        m.mover(m.pulled[0].by).is_some_and(|v| v.carrier),
        "a walker drives it"
    );
    assert!(
        (left_without - left_with - (payload - back)).abs() < 1e-6,
        "left {left_without} kg without the motor cart, {left_with} with it"
    );
    let pop = sim.people();
    let x = pop
        .household(pop.person(members[0]).expect("lives").household)
        .expect("its new household");
    assert_ne!(x.id, household);
    let new_door = cell_of(sim.map(), x.home) as u32;
    assert_eq!(cart_at(&sim, cart), (x.id, new_door), "driven there");
    let coal = good(&sim, "core:good/coal");
    assert!(
        x.flows.get(civ_agents::person::Flow::Used, coal) > 0.0,
        "its drive burned coal"
    );
    assert!(pop.move_problems().is_empty());
}

/// M11b, second part: a household without its trip's coal cannot take its motor cart. It is not
/// counted (as much is left as without it) and stays where it stands in the old household's name.
#[test]
fn without_the_trips_coal_a_motor_cart_is_not_counted_and_stays() {
    let left = |motor: bool| {
        let (mut sim, _, household, _, cart) = moving_with_a_motor_cart(motor, 0.0);
        let stood = cart.map(|c| cart_at(&sim, c));
        let before = sim.people().giving_up_tally.abandoned_kg;
        let m = move_to_the_end(&mut sim, household);
        assert!(m.pulled.is_empty(), "{m:?}");
        if let (Some(cart), Some(stood)) = (cart, stood) {
            assert_eq!(stood.0, household);
            assert_eq!(
                cart_at(&sim, cart),
                stood,
                "it stays where it stood, the old household's"
            );
        }
        sim.people().giving_up_tally.abandoned_kg - before
    };
    let (without, with) = (left(false), left(true));
    assert!(
        (without - with).abs() < 1e-6,
        "{without} kg left without it, {with} with it"
    );
}

/// A world saved while a household drives its motor cart to its refuge loads and goes on alike,
/// every section, and the cart reaches the new door in both.
#[test]
fn a_world_saved_while_a_household_drives_its_motor_cart_to_its_refuge_goes_on_alike() {
    let (mut sim, _, household, _, cart) = moving_with_a_motor_cart(true, 500.0);
    let cart = cart.expect("a motor cart");
    sim.advance_minutes(20).expect("lives");
    assert!(
        sim.people()
            .moves
            .get(&household)
            .is_some_and(|m| m.pulled.iter().any(|p| p.vehicle == cart)),
        "it drives its motor cart"
    );
    let def = move_def(&sim);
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
    assert_ne!(cart_at(&sim, cart).0, household, "the motor cart went");
}

/// The coal, kilograms, motor cart `cart` burns on a drive from where it stands to the second
/// settlement's hearth, as moving reckons a drive (`drive_home`): its quickest way for its wheels
/// and the trip's fuel at the minutes it takes.
fn drive_coal(sim: &Sim, cart: PermanentId) -> f64 {
    let v = sim
        .land()
        .carts
        .list
        .iter()
        .find(|v| v.id == cart)
        .expect("it stands")
        .clone();
    let catalog = &sim.rules().catalog;
    let def = &catalog.vehicles[usize::from(v.vehicle)];
    let wheels = def.wheels(0.0, sim.rules().people.nav.tobler_ms(0.0));
    let map = sim.map().clone();
    let hearth = sim.land().settlements[1].hearth_m;
    let (route, legs_s) = sim
        .land()
        .cart_way(&map, &wheels, cell_centre(&map, v.at as usize), hearth)
        .expect("a way to the hearth");
    let (fuel, kg) = def
        .trip_fuel(&catalog.goods, (route.seconds + legs_s) / 60.0)
        .expect("it burns fuel");
    assert_eq!(fuel, good(sim, "core:good/coal"));
    kg
}

/// Coverage (the twenty-third pass): two motor carts draw on the same coal (brief §9.4; M11b,
/// second part: a household without a trip's fuel cannot take it). Beside the first road engine
/// a second stands; with coal for one drive and a half, only one is driven, the second counted
/// against what the first's drive leaves; with coal for three drives, both are.
#[test]
fn two_motor_carts_with_coal_for_one_drive_drive_one() {
    for (drives, driven) in [(1.5, 1), (3.0, 2)] {
        let (mut sim, _, household, _, cart) = moving_with_a_motor_cart(true, 0.0);
        let first = cart.expect("a motor cart");
        let mut second = sim
            .land()
            .carts
            .list
            .iter()
            .find(|v| v.id == first)
            .cloned()
            .expect("it stands");
        second.id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.carts.list.push(second);
        land.carts.changed();
        let coal = drives * drive_coal(&sim, first);
        let at = good(&sim, "core:good/coal");
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == household {
                x.stores[at] = coal;
            }
        }
        sim.advance_minutes(20).expect("lives");
        let m = sim
            .people()
            .moves
            .get(&household)
            .cloned()
            .expect("it chose to move");
        assert!(
            m.movers.iter().filter(|v| v.carrier).count() >= 2,
            "two to drive: {m:?}"
        );
        assert_eq!(m.pulled.len(), driven, "{coal} kg of coal: {m:?}");
    }
}

/// What each member of `household`'s move said they were doing, minute by minute from before its
/// midnight to the move's end (the observer's `doing`): the move as decided, and each member's
/// words in the order first said.
fn words_on_the_move(
    sim: &mut Sim,
    household: PermanentId,
) -> (
    PendingMove,
    std::collections::BTreeMap<PermanentId, Vec<String>>,
) {
    sim.advance_minutes(20).expect("lives");
    let m = sim
        .people()
        .moves
        .get(&household)
        .cloned()
        .expect("it chose to move");
    let mut said: std::collections::BTreeMap<PermanentId, Vec<String>> = Default::default();
    while sim.people().moves.contains_key(&household) {
        for v in &m.movers {
            if let Some(p) = sim.people().person(v.person) {
                let w = civ_sim::frames::people::doing(sim, p);
                let seen = said.entry(v.person).or_default();
                if !seen.contains(&w) {
                    seen.push(w);
                }
            }
        }
        sim.advance_minutes(1).expect("lives");
    }
    (m, said)
}

fn given(sim: &Sim, person: PermanentId) -> String {
    sim.people().records[&person].given.clone()
}

/// Plan §8 29, seventh item: a member walking on a move house says where it goes and whom they
/// carry; one carried says so, and by whom; nobody on the way is only "walking to the hearth".
#[test]
fn a_moving_household_says_where_it_goes_and_whom_it_carries() {
    let (mut sim, _, b, household, _) = moving_scene();
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    let (m, said) = words_on_the_move(&mut sim, household);
    let carried: Vec<PermanentId> = m
        .movers
        .iter()
        .filter(|v| !v.carrier)
        .map(|v| v.person)
        .collect();
    assert!(!carried.is_empty(), "{m:?}");
    let going = format!("moving house to {to}");
    let carriers_said: Vec<&String> = m
        .movers
        .iter()
        .filter(|v| v.carrier)
        .flat_map(|v| said[&v.person].iter())
        .collect();
    for &c in &carried {
        let name = given(&sim, c);
        assert!(
            carriers_said.iter().any(|w| w.starts_with(&going)
                && (w.contains(&format!("carrying {name}"))
                    || w.contains(&format!("carry {name}"))
                    || w.contains(&format!(" and {name}"))
                    || w.contains(&format!("{name},")))),
            "a carrier names {name}: {carriers_said:?}"
        );
        assert!(
            said[&c]
                .iter()
                .any(|w| w.starts_with("carried by ") && w.ends_with(&format!("({going})"))),
            "{name} says they are carried: {:?}",
            said[&c]
        );
    }
    assert!(
        said.values()
            .flatten()
            .all(|w| !w.contains("(moving house)") || w.contains(&to)),
        "every word of the move names where it goes: {said:?}"
    );
}

/// Plan §8 29, seventh item: a household leaving the map says by which edge.
#[test]
fn a_household_leaving_says_by_which_edge() {
    let (mut sim, household, _, _) = leaving_scene();
    let (_, said) = words_on_the_move(&mut sim, household);
    assert!(
        said.values()
            .flatten()
            .any(|w| w.starts_with("leaving by the map's edge ") && w.contains(" of home")),
        "{said:?}"
    );
}

/// Plan §8 29, seventh item: a member pulling the household's handcart on a move says so.
#[test]
fn a_member_pulling_a_cart_on_a_move_says_so() {
    let (mut sim, b, household, _, _) = moving_with_carts(1);
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    let (m, said) = words_on_the_move(&mut sim, household);
    let by = m.pulled.first().expect("a cart pulled").by;
    assert!(
        said[&by]
            .iter()
            .any(|w| w == &format!("moving house to {to}, pulling the household's handcart")),
        "{:?}",
        said[&by]
    );
}

/// Plan §8 29, fifth item: the run report counts the vehicles a move set to be pulled and those
/// that came with the household; one whose way does not reach the new door is pulled, not come.
#[test]
fn the_tally_counts_vehicles_pulled_and_those_that_came() {
    for (out, came) in [(true, 1), (false, 0)] {
        let (mut sim, _, household, _, _) = carts_scene(1, out);
        let before = sim.people().giving_up_tally;
        let m = move_to_the_end(&mut sim, household);
        assert_eq!(m.pulled.len(), 1, "{m:?}");
        let t = tally_since(&sim, before);
        assert_eq!(t.vehicles_pulled, 1, "lanes out {out}: {t:?}");
        assert_eq!(t.vehicles_came, came, "lanes out {out}: {t:?}");
    }
}

/// The twenty-fourth coverage pass: before dawn a member waiting to set off says so and where to.
#[test]
fn a_member_waiting_for_daylight_says_where_the_move_goes() {
    let (mut sim, _, b, household, _) = moving_scene();
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    let (_, said) = words_on_the_move(&mut sim, household);
    let want = format!("waiting for daylight (moving house to {to})");
    assert!(said.values().flatten().any(|w| w == &want), "{said:?}");
}

/// The twenty-fourth coverage pass: one carried says by whom, naming every carrier on their back
/// in the move's order and leaving out the one pulling the cart; each of those says they help
/// carry.
#[test]
fn the_carried_name_their_carriers_but_not_the_puller() {
    let (mut sim, b, household, _, _) = moving_with_carts(1);
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    let (m, said) = words_on_the_move(&mut sim, household);
    let puller = m.pulled.first().expect("a cart pulled").by;
    let bearers: Vec<String> = m
        .movers
        .iter()
        .filter(|v| v.carrier && v.person != puller)
        .map(|v| given(&sim, v.person))
        .collect();
    assert!(bearers.len() >= 2, "{m:?}");
    let listed = format!(
        "{} and {}",
        bearers[..bearers.len() - 1].join(", "),
        bearers[bearers.len() - 1]
    );
    for v in m.movers.iter().filter(|v| !v.carrier) {
        let want = format!("carried by {listed} (moving house to {to})");
        assert!(
            said[&v.person].contains(&want),
            "{want}: {:?}",
            said[&v.person]
        );
        let name = given(&sim, v.person);
        for c in m.movers.iter().filter(|c| c.carrier && c.person != puller) {
            let want = format!("moving house to {to}, helping carry {name}");
            assert!(
                said[&c.person].contains(&want),
                "{want}: {:?}",
                said[&c.person]
            );
        }
    }
}

/// The twenty-fourth coverage pass: the member driving the household's road engine on a move
/// says they drive it.
#[test]
fn a_member_driving_a_motor_cart_on_a_move_says_so() {
    let (mut sim, b, household, _, cart) = moving_with_a_motor_cart(true, 500.0);
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    let (m, said) = words_on_the_move(&mut sim, household);
    let p = m
        .pulled
        .iter()
        .find(|p| Some(p.vehicle) == cart)
        .expect("the road engine driven");
    let want = format!("moving house to {to}, driving the household's road engine");
    assert!(said[&p.by].contains(&want), "{want}: {:?}", said[&p.by]);
}

/// §8 30, sixth item: the places a household knows list the map's edges it knows it could leave
/// by, after the settlements: how it knows each, and who told it of one it was told of.
#[test]
fn a_household_s_places_name_the_edges_it_knows() {
    let (mut sim, household, members, near) = leaving_scene();
    let words = civ_sim::frames::people::places_words(&sim, household);
    let edge: Vec<&String> = words
        .iter()
        .filter(|w| w.starts_with("the map's edge "))
        .collect();
    assert_eq!(edge.len(), 1, "{words:?}");
    assert!(
        edge[0].contains(" of home: walked within sight of in "),
        "{words:?}"
    );
    // A second edge, told of by a member of another household.
    let teller = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .find(|p| p.household != household)
        .map(|p| p.id)
        .expect("someone else");
    let far = near_edge(&sim, (0.0, 0.0));
    assert_ne!(far, near);
    let (day, width) = (sim.now().day_index(), sim.map().width);
    sim.people_mut_for_tests().known_places.learn_exit(
        household,
        far,
        day,
        ExitHow::Told,
        Some(teller),
        width,
        1,
    );
    let name = sim.people().name_of(teller);
    let words = civ_sim::frames::people::places_words(&sim, household);
    assert!(
        words
            .iter()
            .any(|w| w.starts_with("the map's edge ")
                && w.contains(&format!(": told of by {name} in "))),
        "{words:?}"
    );
    let _ = members;
}

/// §8 30, fifth item: a household that leaves goods behind on a move is told of in the chronicle,
/// with the kilograms booked as abandoned and where it went; one leaving by the map's edge, as
/// leaving the valley.
#[test]
fn what_a_move_left_behind_is_told() {
    let (mut sim, _, b, household, _) = moving_scene();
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
    let before = sim.people().giving_up_tally.abandoned_kg;
    let _ = move_to_the_end(&mut sim, household);
    let pop = sim.people();
    let left = pop.giving_up_tally.abandoned_kg - before;
    assert!(left > 0.0);
    let e = pop
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == civ_agents::history::ChronicleKind::LeftBehind)
        .expect("told");
    assert_eq!(e.settlement, Some(b));
    assert!(
        (e.number - left).abs() < 1e-6,
        "{} against {left}",
        e.number
    );
    let name_of = |id: PermanentId| pop.name_of(id);
    let words = civ_agents::history::plain(&civ_agents::history::render(e, &name_of));
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    assert!(
        words.starts_with("The household of ")
            && words.contains(&format!(
                " left {} kg of goods behind on moving to ",
                left.round() as i64
            ))
            && words.ends_with(&format!("{to}.")),
        "{words}"
    );
    // Leaving by the map's edge.
    let (mut sim, household, _, _) = leaving_scene();
    sim.people_mut_for_tests()
        .households
        .iter_mut()
        .find(|(_, x)| x.id == household)
        .expect("lives")
        .1
        .stores[stone] = 600.0;
    to_minute(&mut sim, 23 * 60);
    let pop = sim.people();
    let e = pop
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == civ_agents::history::ChronicleKind::LeftBehind)
        .expect("told on leaving");
    assert_eq!(e.settlement, None);
    let words = civ_agents::history::plain(&civ_agents::history::render(e, &|_| String::new()));
    assert!(
        words.ends_with(" kg of goods behind on leaving the valley."),
        "{words}"
    );
}

/// The twenty-fifth coverage pass: an edge a household came into the valley by, and one it was
/// told of by nobody it can name, are each said so.
#[test]
fn edges_come_by_and_told_unnamed_are_said_so() {
    let (mut sim, household, _, near) = leaving_scene();
    let (w, h) = sim.map().extent_m();
    let corner = (w as f32, h as f32);
    let cells: Vec<u32> = edges(&sim, corner)
        .into_iter()
        .map(|e| e.0)
        .filter(|&c| c != near)
        .take(2)
        .collect();
    assert_eq!(cells.len(), 2);
    let (day, width) = (sim.now().day_index(), sim.map().width);
    let known = &mut sim.people_mut_for_tests().known_places;
    known.learn_exit(household, cells[0], day, ExitHow::CameBy, None, width, 1);
    known.learn_exit(household, cells[1], day, ExitHow::Told, None, width, 1);
    let words = civ_sim::frames::people::places_words(&sim, household);
    assert!(
        words.iter().any(
            |w| w.starts_with("the map's edge ") && w.contains(": came into the valley by in ")
        ),
        "{words:?}"
    );
    assert!(
        words
            .iter()
            .any(|w| w.starts_with("the map's edge ") && w.contains(": told of in ")),
        "{words:?}"
    );
}

/// The twenty-sixth coverage pass: with every other adult pulling a cart, the one bearer left
/// says they carry the young (not that they help), and the carried name that bearer alone.
#[test]
fn a_lone_bearer_says_they_carry_and_the_carried_name_them() {
    let (mut sim, b, household, _, _) = carts_scene(4, true);
    let to = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| x.name.clone())
        .expect("the second settlement");
    let (m, said) = words_on_the_move(&mut sim, household);
    let bearers: Vec<PermanentId> = m
        .movers
        .iter()
        .filter(|v| v.carrier && !m.pulled.iter().any(|x| x.by == v.person))
        .map(|v| v.person)
        .collect();
    let [bearer] = bearers[..] else {
        panic!("one bearer: {m:?}");
    };
    let bearer_name = given(&sim, bearer);
    for v in m.movers.iter().filter(|v| !v.carrier) {
        let name = given(&sim, v.person);
        let want = format!("moving house to {to}, carrying {name}");
        assert!(said[&bearer].contains(&want), "{want}: {:?}", said[&bearer]);
        let want = format!("carried by {bearer_name} (moving house to {to})");
        assert!(
            said[&v.person].contains(&want),
            "{want}: {:?}",
            said[&v.person]
        );
    }
    assert!(
        said[&bearer].iter().all(|w| !w.contains("helping carry")),
        "{:?}",
        said[&bearer]
    );
}

/// The twenty-sixth coverage pass: members who reach the new home before one of their household
/// still on the way say they wait there for the rest; the one still walking never says so.
#[test]
fn members_there_first_say_they_wait_for_the_rest() {
    let (mut sim, _, b, household, members) = moving_scene();
    let home = sim.people().household(household).expect("home").home;
    let (to, hearth) = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .map(|x| (x.name.clone(), x.hearth_m))
        .expect("the second settlement");
    // One adult sleeps 1.5 km beyond home, away from where the move goes, so sets off behind.
    let (dx, dy) = (home.0 - hearth.0, home.1 - hearth.1);
    let d = (dx * dx + dy * dy).sqrt();
    let late = members[1];
    sim.people_mut_for_tests()
        .people
        .iter_mut()
        .map(|(_, p)| p)
        .find(|p| p.id == late)
        .expect("the late one")
        .pos = (home.0 + dx / d * 1500.0, home.1 + dy / d * 1500.0);
    let (m, said) = words_on_the_move(&mut sim, household);
    assert!(
        m.movers.iter().any(|v| v.person == late && v.carrier),
        "{m:?}"
    );
    let want = format!("at {to}, waiting for the rest of the household (moving house)");
    let first: Vec<PermanentId> = m
        .movers
        .iter()
        .map(|v| v.person)
        .filter(|p| said[p].contains(&want))
        .collect();
    assert!(!first.is_empty(), "{said:?}");
    assert!(!first.contains(&late), "{:?}", said[&late]);
}

// ---- the destination-crowding calculation (docs/briefs/destination-crowding-calculation.md) ----

/// [`scene`] with the core's rules (crowding as built), in world `seed` with a neighbour of each
/// of `neighbours`.
fn crowd_scene(neighbours: &[u32]) -> (Sim, PermanentId, PermanentId, PermanentId) {
    scene_of(crowding_world(10, 50, neighbours, true))
}

/// `household`'s seen slot of `settlement` set to a share `fed`, a spare of `spare`
/// person-days among `homes` homes, seen on `day`.
fn saw(
    sim: &mut Sim,
    household: PermanentId,
    settlement: PermanentId,
    (fed, spare, homes): (f32, Option<f32>, u32),
    day: i64,
) {
    seen(sim, household, settlement, fed, day);
    let pop = sim.people_mut_for_tests();
    let k = pop
        .known_places
        .known
        .get_mut(&household)
        .and_then(|l| l.iter_mut().find(|k| k.settlement == settlement))
        .expect("known");
    k.spare = spare;
    k.homes = homes;
}

/// Word that `subject`'s household decided on `day` to move to `to`, heard by `hearers` from them.
fn going(
    sim: &mut Sim,
    subject: PermanentId,
    to: PermanentId,
    day: i64,
    hearers: &[PermanentId],
) -> u32 {
    use civ_agents::word::{Claim, ClaimKind};
    let pop = sim.people_mut_for_tests();
    let c = pop.word.make(Claim {
        id: 0,
        kind: ClaimKind::Going,
        settlement: to,
        day,
        subject: Some(subject),
        grievance: None,
        suspected: None,
        fire: None,
        event: None,
    });
    for &h in hearers {
        let from = (h != subject).then_some(subject);
        pop.word.hear(h, c, day, from, Some(subject));
    }
    c
}

fn members_of(sim: &Sim, household: PermanentId) -> Vec<PermanentId> {
    sim.people()
        .household(household)
        .expect("lives")
        .members
        .clone()
}

/// The households of `s` but `not`, their members, and whether each is out of food.
fn others_in(sim: &Sim, s: PermanentId, not: PermanentId) -> Vec<(PermanentId, Vec<PermanentId>)> {
    households_in(sim, s)
        .into_iter()
        .filter(|h| h.0 != not)
        .collect()
}

/// The good of `household`'s that is not food, that it can get by its own work at the most hours
/// a kilogram, and those hours.
fn dearest_made(sim: &mut Sim, household: PermanentId) -> (usize, f64) {
    let goods = sim.rules().catalog.goods.clone();
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.tool_way_for_tests(ctx, household, 0).1);
    costs
        .iter()
        .enumerate()
        .filter(|(g, _)| goods[*g].purpose != civ_agents::params::GoodUse::Food)
        .filter_map(|(g, c)| c.filter(|&h| h > 0.0).map(|h| (g, h)))
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .expect("a good it makes itself")
}

/// Sets `household`'s stores of good `g` to `kg`, as of now.
fn hold(sim: &mut Sim, household: PermanentId, g: usize, kg: f64) {
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut() {
        if x.id == household {
            x.stores[g] = kg;
            x.stores_at = now;
        }
    }
    pop.forget_views();
}

/// Scene 1 of the calculation's §8: households heard to be going to a fed neighbour since its
/// newest impression divide its believed spare with the household, and those short at home not
/// heard of are expected to go too. The neighbour's room is the calculation's, and it is drawn
/// less. Fail-before: today's code weighs it alike whatever is heard.
#[test]
fn a_neighbour_others_are_heard_going_to_has_less_room_and_is_drawn_less() {
    let (mut sim, a, n, household) = crowd_scene(&[50, 50]);
    let v = sim.land().settlements[2].id;
    let day = sim.now().day_index();
    let homes = others_in(&sim, a, household);
    assert!(homes.len() >= 3, "{}", homes.len());
    // The household weighs the neighbour alone: the third settlement, whose households are
    // heard going, is one it does not know.
    sim.people_mut_for_tests()
        .known_places
        .known
        .get_mut(&household)
        .expect("knows")
        .retain(|k| k.settlement != v);
    // Seen ten days ago: all fed, 300 person-days to spare among 20 homes.
    saw(&mut sim, household, n, (1.0, Some(300.0), 20), day - 10);
    let before = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("a plan");
    assert!(before.room < 1.0 && before.room > 0.0, "{before:?}");
    // Six households of the third settlement heard to have decided in the last three days, and
    // one decided before the impression (counted in it already). None is of the household's own
    // settlement, so none is taken from those it expects to go unheard.
    let hearers = members_of(&sim, household);
    let people: Vec<PermanentId> = households_in(&sim, v).iter().map(|h| h.1[0]).collect();
    assert!(people.len() >= 7, "{}", people.len());
    for (i, &p) in people.iter().take(6).enumerate() {
        going(&mut sim, p, n, day - 1 - (i as i64 % 3), &hearers);
    }
    going(&mut sim, people[6], n, day - 12, &hearers);
    let after = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("a plan");
    assert!(
        (after.room * 7.0 - before.room).abs() < 1e-9,
        "seven claimants: {after:?} {before:?}"
    );
    assert!(after.share < before.share, "{after:?} {before:?}");
    assert!(after.value < before.value);
    // Those short at home not heard of: two of the other households out of food (besides the
    // household itself, which does not expect itself), one of them heard going; `unknown_share`
    // of the one unheard, spread over the one place weighed.
    let (g1, g2) = (homes[homes.len() - 1].0, homes[homes.len() - 2].0);
    holding(&mut sim, &[g1, g2], 0.2, 0.0);
    let heard = members_of(&sim, g1)[0];
    going(&mut sim, heard, n, day, &hearers);
    let phi = sim.rules().people.giving_up.unknown_share;
    let unheard = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("a plan");
    assert!(
        (unheard.room * (8.0 + phi) - before.room).abs() < 1e-9,
        "eight heard and {phi} unheard: {unheard:?} {before:?}"
    );
}

/// Scene 2: households of a third settlement going to the neighbour, and the hosts' food given
/// away, change nothing a household weighs until a member sees it; a visit then sees less to
/// spare, and the neighbour's room falls. Fail-before: a visit holds no spare.
#[test]
fn crowding_unknown_to_a_household_is_invisible_until_a_member_sees_it() {
    let (mut sim, _, n, household) = crowd_scene(&[50, 50]);
    let v = sim.land().settlements[2].id;
    let day = sim.now().day_index();
    let before = plans(&mut sim, household, 0.0);
    // V's households decide to go to N, and hold word of it among themselves.
    for (_, members) in households_in(&sim, v) {
        going(&mut sim, members[0], n, day, &members);
    }
    // N's hosts give away all their food but a day's grain more than they keep (their wait to
    // the harvest and the margin, or twice their days of food if more).
    let hosts = households_in(&sim, n);
    let set_hosts = |sim: &mut Sim, extra: f64| {
        let hh = sim.rules().people.household.clone();
        for (h, _) in &hosts {
            let wait = sim.with_ctx_for_tests(|pop, ctx| {
                let x = pop.household(*h).expect("lives").clone();
                let fields = ctx.land.fields.iter().filter(|f| f.household == x.id);
                civ_agents::farm::days_to_harvest(
                    &ctx.catalog.crops[0],
                    fields,
                    ctx.now.day_index(),
                )
            });
            let keep = (2.0 * hh.food_target_days).max(wait + hh.harvest_margin_days);
            holding(sim, &[*h], keep + extra, 0.0);
        }
    };
    set_hosts(&mut sim, 1.0);
    let unseen = plans(&mut sim, household, 0.0);
    assert_eq!(unseen, before, "nothing it holds changed");
    // A member visits N's hearth with its hosts there, before and after they spared more.
    let me = members_of(&sim, household)[0];
    let present: Vec<PermanentId> = hosts.iter().flat_map(|h| h.1.iter().copied()).collect();
    let visit = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.visited_for_tests(ctx, me, n, &present, 60));
        let k = sim
            .people()
            .known_places
            .of(household)
            .iter()
            .find(|k| k.settlement == n)
            .copied()
            .expect("known");
        (k.spare.expect("a spare seen"), k.homes)
    };
    set_hosts(&mut sim, 10.0);
    let (rich, homes) = visit(&mut sim);
    assert_eq!(homes as usize, hosts.len());
    let rich_plan = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    set_hosts(&mut sim, 1.0);
    let (poor, _) = visit(&mut sim);
    let poor_plan = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    assert!(poor < rich, "{poor} against {rich}");
    assert!(
        (f64::from(rich) - 10.0 * present.len() as f64 / hosts.len() as f64 * f64::from(homes))
            .abs()
            < 1e-2 * f64::from(rich),
        "ten days a head of those met, a home on average, times the homes: {rich}"
    );
    assert!(
        poor_plan.room < rich_plan.room,
        "{poor_plan:?} {rich_plan:?}"
    );
}

/// Scene 3: an impression from before the last harvest is the prior; an arrival's account of the
/// place it left hungry, and a resident's account of their own, reach a household that already
/// knows the place and pool with its sighting; word no newer than what it holds is dropped; and
/// word of a move is let go `going_days` after it was decided. Fail-before: the old sighting still
/// weighs, and word never reaches a known place.
#[test]
fn stale_impressions_turn_with_the_crop_year_and_accounts_reach_known_places() {
    let (mut sim, a, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    let start = civ_agents::giving_up::crop_year_start(&sim.rules().catalog.crops[0]);
    let own_homes = households_in(&sim, a).len() as u32;
    let prior = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    // A sighting of plenty from the crop year before: the prior, exactly.
    let last_year = day - (day - start).rem_euclid(365) - 100;
    saw(
        &mut sim,
        household,
        n,
        (1.0, Some(2_000.0), own_homes),
        last_year,
    );
    let old = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    assert_eq!(
        old, prior,
        "an impression from before the harvest counts for nothing"
    );
    // A sighting of plenty sixty days old, this crop year.
    let this_year = day - 60;
    assert_eq!(
        civ_agents::giving_up::crop_year(this_year, start),
        civ_agents::giving_up::crop_year(day, start)
    );
    saw(
        &mut sim,
        household,
        n,
        (1.0, Some(2_000.0), own_homes),
        this_year,
    );
    let sighting = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    // A household of N gives up and comes to live in A: it left N hungry.
    let (leaver, leavers) = households_in(&sim, n)[0].clone();
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, leaver, a));
    let newcomer = sim.people().person(leavers[0]).expect("lives").household;
    assert_eq!(settlement_of(&sim, leavers[0]), Some(a), "arrived");
    let lived = sim
        .people()
        .known_places
        .of(newcomer)
        .iter()
        .find(|k| k.settlement == n)
        .and_then(|k| k.seen_slot())
        .expect("what it saw as it left");
    assert_eq!((lived.fed, lived.spare, lived.day), (0.0, Some(0.0), day));
    // Told at the hearth, at the urgent chance (here every time).
    people_rules(&mut sim).word.share_urgent = 1.0;
    let teller = members_of(&sim, newcomer)[0];
    let listener = members_of(&sim, household)[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.share_places_for_tests(ctx, teller, listener));
    let k = |sim: &Sim| {
        sim.people()
            .known_places
            .of(household)
            .iter()
            .find(|k| k.settlement == n)
            .copied()
            .expect("known")
    };
    assert_eq!(k(&sim).told_slot(), Some(lived), "the arrival's account");
    assert_eq!(k(&sim).food_day, Some(this_year), "the sighting stays");
    let told = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    assert!(told.value < sighting.value, "{told:?} {sighting:?}");
    // Word no newer than what it holds is dropped: a household that saw N today takes nothing.
    let other = others_in(&sim, a, household)
        .into_iter()
        .find(|h| h.0 != newcomer)
        .expect("another household");
    saw(&mut sim, other.0, n, (1.0, None, 0), day);
    sim.with_ctx_for_tests(|pop, ctx| pop.share_places_for_tests(ctx, teller, other.1[0]));
    let held = sim
        .people()
        .known_places
        .of(other.0)
        .iter()
        .find(|k| k.settlement == n)
        .copied()
        .expect("known");
    assert_eq!(held.told_slot(), None, "{held:?}");
    // A resident of N says how it is there, dated today, to a household holding only last
    // year's sighting.
    let resident = households_in(&sim, n)[0].1[0];
    saw(
        &mut sim,
        household,
        n,
        (1.0, Some(2_000.0), own_homes),
        last_year,
    );
    {
        let pop = sim.people_mut_for_tests();
        let r = pop
            .known_places
            .known
            .get_mut(&household)
            .and_then(|l| l.iter_mut().find(|k| k.settlement == n))
            .expect("known");
        r.told_food = None;
        r.told_day = None;
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.share_places_for_tests(ctx, resident, listener));
    let account = k(&sim).told_slot().expect("a resident's account");
    assert_eq!(account.day, day);
    assert_eq!(account.homes as usize, households_in(&sim, n).len());
    assert!(account.spare.is_some());
    // Word of a move is held `going_days` after it was decided, and let go the day after.
    let days = i64::from(sim.rules().people.word.going_days);
    let hearers = members_of(&sim, household);
    let kept = going(&mut sim, resident, n, day - days, &hearers);
    let gone = going(&mut sim, resident, n, day - days - 1, &hearers);
    sim.with_ctx_for_tests(|pop, ctx| pop.household_word_for_tests(ctx));
    let w = &sim.people().word;
    assert!(w.has_heard(hearers[0], kept) && !w.has_heard(hearers[0], gone));
}

/// Scene 4: a household weighs what a move would leave of the goods it makes itself, at its own
/// hours, against the plan; grain it cannot carry is no possession; and a move the survival
/// screen makes is made whatever is left. Fail-before: both weigh alike.
#[test]
fn a_household_weighs_the_goods_a_move_would_leave() {
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    saw(&mut sim, household, n, (1.0, Some(1.0e6), 20), day);
    let without = plans(&mut sim, household, 0.3);
    let y = plan_to(&without, MoveTo::Settlement(n)).expect("plan");
    assert_eq!((y.left, y.room), (0.0, 1.0), "{y:?}");
    let (made, _) = dearest_made(&mut sim, household);
    hold(&mut sim, household, made, 300.0);
    let with = plans(&mut sim, household, 0.3);
    let x = plan_to(&with, MoveTo::Settlement(n)).expect("plan");
    let w_left = sim.rules().people.giving_up.w_left;
    assert!(x.left > 0.0, "{x:?}");
    assert!(
        (y.value - x.value - w_left * x.left).abs() < 1e-9,
        "{x:?} {y:?}"
    );
    assert!(staying(&with).expect("stays a plan").share > staying(&without).expect("a plan").share);
    // 600 kg of grain in place of the goods: food in hand, never a possession.
    hold(&mut sim, household, made, 0.0);
    let grain = sim.rules().catalog.crops[0].good;
    let held = sim.people().household(household).expect("lives").stores[grain];
    hold(&mut sim, household, grain, held + 600.0);
    let surplus = plan_to(&plans(&mut sim, household, 0.3), MoveTo::Settlement(n)).expect("plan");
    assert_eq!(surplus.left, 0.0);
    // Where the place is so much better that staying is dropped, it goes, whatever it leaves.
    hold(&mut sim, household, grain, held);
    hold(&mut sim, household, made, 800.0);
    people_rules(&mut sim).giving_up.stranger_access = 1.0;
    let forced = plans(&mut sim, household, 0.0);
    assert!(staying(&forced).is_none(), "{forced:?}");
    assert!(plan_to(&forced, MoveTo::Settlement(n)).expect("plan").left > x.left);
    let moved = sim.with_ctx_for_tests(|pop, ctx| {
        (0..200)
            .filter(|&pass| {
                pop.give_up_plan_for_tests(ctx, household, 0.0, 0.0, pass)
                    .0
                    .is_some()
            })
            .count()
    });
    assert_eq!(moved, 200);
}

/// Scene 6: migration still happens. A household decided to move holds word of it at first
/// hand, which a companion is told at the hearth; with every place so crowded that none stands
/// the survival margin above staying, staying stays eligible.
#[test]
fn a_move_decided_is_word_told_and_crowding_never_forbids_staying_or_going() {
    use civ_agents::word::ClaimKind;
    let (mut sim, a, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    people_rules(&mut sim).giving_up.stranger_access = 1.0;
    // Its neighbours hold two days each and have nothing to spare it ([`moving_scene`]'s
    // premise), so staying at home feeds it nothing and the lived midnight goes.
    let others: Vec<PermanentId> = others_in(&sim, a, household).iter().map(|h| h.0).collect();
    nothing_to_spare(&mut sim, &others, 2.0);
    saw(&mut sim, household, n, (1.0, Some(6_000.0), 20), day - 5);
    let (made, _) = dearest_made(&mut sim, household);
    hold(&mut sim, household, made, 800.0);
    let views = plans(&mut sim, household, 0.0);
    assert!(staying(&views).is_none(), "{views:?}");
    // So crowded (two hundred heard going) that no plan stands the margin above staying.
    let hearers = members_of(&sim, household);
    let people: Vec<PermanentId> = others_in(&sim, a, household)
        .iter()
        .flat_map(|h| h.1.iter().copied())
        .collect();
    let mut crowded = sim.people().word.clone();
    for i in 0..200u64 {
        let p = people[(i as usize) % people.len()];
        let c = crowded.make(civ_agents::word::Claim {
            id: 0,
            kind: ClaimKind::Going,
            settlement: n,
            day,
            subject: PermanentId::from_raw(p.get() * 1_000 + i),
            grievance: None,
            suspected: None,
            fire: None,
            event: None,
        });
        for &h in &hearers {
            crowded.hear(h, c, day, Some(p), Some(p));
        }
    }
    let plain = sim.people().word.clone();
    sim.people_mut_for_tests().word = crowded;
    let views = plans(&mut sim, household, 0.0);
    assert!(staying(&views).is_some(), "{views:?}");
    assert!(
        plan_to(&views, MoveTo::Settlement(n)).is_some(),
        "{views:?}"
    );
    sim.people_mut_for_tests().word = plain;
    // Lived: at midnight it goes, and its members hold word of it.
    sim.advance_minutes(20).expect("lives");
    let m = sim
        .people()
        .moves
        .get(&household)
        .cloned()
        .expect("it moves");
    assert_eq!(m.to, MoveTo::Settlement(n));
    let w = &sim.people().word;
    let claim = w
        .claims
        .iter()
        .find(|c| c.kind == ClaimKind::Going && c.settlement == n && c.day == day + 1)
        .copied()
        .expect("word of it");
    assert!(claim.subject.is_some_and(|s| hearers.contains(&s)));
    assert!(hearers.iter().all(|&h| w.has_heard(h, claim.id)));
    // Told at the hearth.
    people_rules(&mut sim).word.share_going = 1.0;
    let other = people[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.share_word_for_tests(ctx, hearers[0], other));
    assert!(sim.people().word.has_heard(other, claim.id));
}

/// Scene 7: food is counted once. The load a plan is weighed by is what arrival keeps; seed is
/// no food in hand but a possession; the worth of what is left grows with the goods left alone,
/// never with grain. Fail-before: the screen loaded seed as food, so a household holding only
/// seed had a plan. Since 2026-12-18 the seed a move carries is walk food where its food in hand
/// falls short of the walk (§9, "The seed a move carries is walk food"), and nowhere else: a
/// household holding only seed has a plan whose walk eats seed, its coverage that of no food.
#[test]
fn food_is_counted_once_and_the_load_weighed_is_the_load_kept() {
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    people_rules(&mut sim).giving_up.stranger_access = 1.0;
    saw(&mut sim, household, n, (1.0, Some(1.0e6), 20), day);
    let (grain, seed) = (
        sim.rules().catalog.crops[0].good,
        good(&sim, "core:good/seed_grain"),
    );
    let (made, _) = dearest_made(&mut sim, household);
    let set = |sim: &mut Sim, g: f64, s: f64, m: f64| {
        hold(sim, household, grain, g);
        hold(sim, household, seed, s);
        hold(sim, household, made, m);
    };
    set(&mut sim, 400.0, 100.0, 300.0);
    let load = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.give_up_loads_for_tests(ctx, household))
            .into_iter()
            .find(|l| l.0 == MoveTo::Settlement(n))
            .expect("a load")
            .1
    };
    let weighed = load(&mut sim);
    assert_eq!(
        weighed[seed], 0.0,
        "seed is no food in hand: {}",
        weighed[seed]
    );
    assert!(weighed[grain] > 0.0);
    let left = |sim: &mut Sim| {
        plan_to(&plans(sim, household, 0.0), MoveTo::Settlement(n))
            .expect("a plan")
            .left
    };
    let l300 = left(&mut sim);
    // The load arrival keeps, all arriving at once with nothing changed.
    let m = sim
        .with_ctx_for_tests(|pop, ctx| pop.give_up_plan_for_tests(ctx, household, 0.0, 0.0, 0))
        .0
        .expect("it goes");
    sim.people_mut_for_tests().moves.insert(household, m);
    // (What arrival leaves is booked against the household here; the scene resets its stores
    // below.)
    let mut kept_sim =
        sim.with_ctx_for_tests(|pop, ctx| pop.kept_on_arrival_for_tests(ctx, household));
    kept_sim.iter_mut().for_each(|kg| *kg = kg.max(0.0));
    for (g, (&w, &k)) in weighed.iter().zip(&kept_sim).enumerate() {
        assert!(
            (w - k).abs() < 1e-9 * (1.0 + w),
            "good {g}: weighed {w}, kept {k}"
        );
    }
    sim.people_mut_for_tests().moves.remove(&household);
    // The worth left grows with the goods left, linearly, and not with grain held.
    set(&mut sim, 400.0, 100.0, 0.0);
    let l0 = left(&mut sim);
    set(&mut sim, 400.0, 100.0, 600.0);
    let l600 = left(&mut sim);
    assert!(l300 > l0 && l0 >= 0.0, "{l0} {l300}");
    assert!(
        ((l600 - l300) - (l300 - l0)).abs() < 1e-9,
        "{l0} {l300} {l600}"
    );
    set(&mut sim, 800.0, 100.0, 300.0);
    assert!((left(&mut sim) - l300).abs() < 1e-12, "grain doubled");
    // Seed alone feeds the walk and nothing beyond it: twice the seed, the same walk eaten and
    // the same coverage.
    set(&mut sim, 0.0, 100.0, 0.0);
    let p100 = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n))
        .expect("seed is walk food");
    assert!(p100.walk_seed > 0.0, "{p100:?}");
    set(&mut sim, 0.0, 200.0, 0.0);
    let p200 = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n))
        .expect("seed is walk food");
    assert!(
        (p200.walk_seed - p100.walk_seed).abs() < 1e-9 * p100.walk_seed
            && (p200.pessimistic - p100.pessimistic).abs() < 1e-12,
        "seed counts as walk food only: {p100:?} {p200:?}"
    );
}

/// Scene 8 (principle (f), world 1's chain): a host gives only food beyond its own wait to its
/// next harvest and the margin, however often it is asked. Fail-before: it gave down to twice
/// its days of food.
#[test]
fn a_host_keeps_its_wait_to_the_harvest_however_often_asked() {
    let (mut sim, a, _, asker_home) = crowd_scene(&[50]);
    let (host, host_members) = others_in(&sim, a, asker_home)
        .into_iter()
        .find(|h| h.1.len() >= 2)
        .expect("a host");
    let grain = sim.rules().catalog.crops[0].good;
    let rules = sim.rules().people.clone();
    let (k, kcal_kg) = (
        rules.household.daily_kcal_per_person,
        sim.rules().catalog.goods[grain].kcal_per_kg,
    );
    let need = host_members.len() as f64 * k;
    let wait = sim.with_ctx_for_tests(|_, ctx| {
        let fields = ctx.land.fields.iter().filter(|f| f.household == host);
        civ_agents::farm::days_to_harvest(&ctx.catalog.crops[0], fields, ctx.now.day_index())
    });
    let keep_days =
        (2.0 * rules.household.food_target_days).max(wait + rules.household.harvest_margin_days);
    assert!(wait >= 100.0 && keep_days < 300.0, "{wait}");
    // The host holds three hundred days of grain and no other food; the asker holds nothing.
    holding(&mut sim, &[host], 300.0, 0.0);
    holding(&mut sim, &[asker_home], 0.0, 0.0);
    let spare = sim.with_ctx_for_tests(|pop, ctx| pop.spare_food_for_tests(ctx, host));
    assert!(
        (spare - (300.0 - keep_days) * need).abs() < 1e-6 * spare,
        "{spare}"
    );
    let asker = members_of(&sim, asker_home)[0];
    for _ in 0..5_000 {
        hold(&mut sim, asker_home, grain, 0.0);
        let before = sim.people().household(host).expect("lives").stores[grain];
        sim.with_ctx_for_tests(|pop, ctx| pop.give_food_for_tests(ctx, host, asker_home, asker));
        if sim.people().household(host).expect("lives").stores[grain] >= before {
            break;
        }
    }
    let held = sim.people().household(host).expect("lives").stores[grain] * kcal_kg;
    assert!(
        held >= keep_days * need - 1e-6,
        "kept {} days of {keep_days}",
        held / need
    );
    assert!(
        held <= keep_days * need + 1e-6 * held,
        "it gave what it could spare"
    );
    let spare = sim.with_ctx_for_tests(|pop, ctx| pop.spare_food_for_tests(ctx, host));
    assert!(spare < 1e-6 * held, "{spare}");
}

/// Scene 9: Going claims, told slots and impressions of spare save and load exactly and a world
/// goes on alike for sixty days; a save of schema 226 or 229 holding a told impression in its one
/// slot loads it into the told slot, and the same in a save of this schema is refused.
#[test]
fn crowding_records_save_and_load_exactly_and_an_older_save_migrates_its_word() {
    let mut sim = crowding_world(10, 50, &[50], true);
    let (a, n) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let homes = households_in(&sim, a);
    let day = sim.now().day_index();
    let (h, g) = (homes[0].0, homes[1].0);
    saw(&mut sim, h, n, (0.8, Some(250.0), 12), day - 4);
    {
        let pop = sim.people_mut_for_tests();
        let told = civ_agents::places::Impression {
            fed: 0.25,
            spare: Some(0.0),
            homes: 11,
            day: day - 1,
        };
        assert!(pop.known_places.hear(h, n, told));
        assert!(pop.known_places.hear_food(g, n, 0.5, day - 2));
    }
    let hearers = homes[2].1.clone();
    going(&mut sim, homes[3].1[0], n, day, &hearers);
    // The records a load brings back are the ones saved: both slots, spare and homes.
    {
        let (_dir, saves) = temp_saves("crowding-");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "crowding").expect("saves");
        let loaded = persist::load(&saved.path, content()).expect("loads");
        for x in [h, g] {
            assert_eq!(
                loaded.people().known_places.of(x),
                sim.people().known_places.of(x)
            );
        }
        let k = loaded
            .people()
            .known_places
            .of(h)
            .iter()
            .find(|k| k.settlement == n)
            .copied()
            .expect("known");
        assert_eq!((k.spare, k.homes), (Some(250.0), 12));
        assert_eq!(
            (k.told_food, k.told_spare, k.told_homes),
            (Some(0.25), Some(0.0), 11)
        );
    }
    saves_and_goes_on_alike(&mut sim, 60 * 24 * 60);
    // A save from before schema 230: word was held in the one slot, marked told.
    let mut old = crowding_world(10, 50, &[50], true);
    {
        let pop = old.people_mut_for_tests();
        let r = pop
            .known_places
            .known
            .get_mut(&g)
            .and_then(|l| l.iter_mut().find(|k| k.settlement == n))
            .expect("known");
        r.food = Some(0.5);
        r.food_day = Some(day - 2);
        r.food_how = FoodHow::Told;
    }
    let republished = |sim: &mut Sim, version: u32| {
        let (dir, saves) = temp_saves("crowding-old-");
        let saved = persist::save(sim, &saves, SaveKind::Manual, "old").expect("saves");
        let mut info = commons_persist::SnapshotReader::open_file(
            &saved.path,
            commons_persist::Limits::default(),
        )
        .expect("opens")
        .info()
        .clone();
        info.schema_version = version;
        let (_old, out) = temp_saves("crowding-old-b-");
        let path = commons_persist::publish_file(
            out.path(),
            "g0000000001-manual.tcesave",
            &info,
            &persist::encode_sections(sim),
            DEFAULT_ZSTD_LEVEL,
        )
        .expect("publishes")
        .path;
        let bytes = std::fs::read(&path).expect("reads");
        let kept = dir.path().join("republished.tcesave");
        std::fs::write(&kept, bytes).expect("writes");
        (dir, kept)
    };
    // 226, and 229 (partial sowing's, the newest before 230): each migrates alike.
    for version in [persist::SCHEMA_V226, persist::SCHEMA_V229] {
        let (_d, path) = republished(&mut old, version);
        let loaded = persist::load(&path, content())
            .unwrap_or_else(|e| panic!("a schema-{version} save loads: {e}"));
        let k = loaded
            .people()
            .known_places
            .of(g)
            .iter()
            .find(|k| k.settlement == n)
            .copied()
            .expect("known");
        assert_eq!(
            (k.food, k.food_day, k.told_food, k.told_day),
            (None, None, Some(0.5), Some(day - 2)),
            "{version}"
        );
        assert_eq!(
            (k.spare, k.homes, k.told_spare, k.told_homes),
            (None, 0, None, 0),
            "{version}"
        );
    }
    // 230, which brought the two slots, and 231 (ferry stage 2's holds, the schema this build
    // writes) keep word in the told slot only.
    for version in [persist::SCHEMA_V230, civ_schema::SAVE_SCHEMA_VERSION] {
        let (_d, path) = republished(&mut old, version);
        assert!(
            persist::load(&path, content()).is_err(),
            "word in the seen slot of a schema-{version} save is refused"
        );
    }
}

// ---- the thirty-fourth coverage pass: the crowding calculation's lines, each pinned ----

/// The room `household` believes `n` has on pass `pass` (0 the first look, 1 the second).
fn room_on(sim: &mut Sim, household: PermanentId, n: PermanentId, pass: u64) -> f64 {
    let views = sim
        .with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, household, 0.0, 0.0, pass));
    plan_to(&views, MoveTo::Settlement(n)).expect("a plan").room
}

/// The thirty-fourth coverage pass: a crop year begins on the day of the first harvest from the
/// start of sowing, read here from the crop itself (`sow_from_day + grow_days`): a sighting the
/// day before the last such day counts for nothing, one made on it counts.
#[test]
fn a_crop_year_turns_on_the_first_harvest_from_the_start_of_sowing() {
    let (mut sim, a, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    let crop = sim.rules().catalog.crops[0].clone();
    let start = i64::from(crop.sow_from_day) + i64::from(crop.grow_days);
    let turned = day - (day - start).rem_euclid(365);
    // Its homes those of the household's own settlement, the prior's.
    let own = households_in(&sim, a).len() as u32;
    let prior = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    saw(
        &mut sim,
        household,
        n,
        (1.0, Some(2_000.0), own),
        turned - 1,
    );
    let before = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    assert_eq!(before, prior, "seen the day before the crop year began");
    saw(&mut sim, household, n, (1.0, Some(2_000.0), own), turned);
    let after = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n)).expect("plan");
    assert_ne!(after, prior, "seen on its first day");
}

/// The thirty-fourth coverage pass: the households a household knows are going (the
/// calculation §2.4). Its own word of a move it decided before is no competitor; a household
/// tied to one of its members that chose a move there tonight is unknown on the first look and
/// counted on the second; one that chose it on an earlier night is not counted there (its word
/// is how it is known); and its own move tonight is never its own competitor.
#[test]
fn kin_who_chose_a_move_tonight_crowd_it_on_the_second_look_and_its_own_word_never_does() {
    let (mut sim, a, n, household) = crowd_scene(&[50]);
    people_rules(&mut sim).giving_up.unknown_share = 0.0;
    let day = sim.now().day_index();
    saw(&mut sim, household, n, (1.0, Some(300.0), 20), day - 10);
    let alone = room_on(&mut sim, household, n, 0);
    assert!(alone > 0.0 && alone < 1.0, "{alone}");
    assert_eq!(
        room_on(&mut sim, household, n, 1),
        alone,
        "nobody chose tonight"
    );
    // Word of its own move decided yesterday, held by its members.
    let mine = members_of(&sim, household);
    going(&mut sim, mine[0], n, day - 1, &mine);
    assert_eq!(room_on(&mut sim, household, n, 0), alone, "its own word");
    // A household of the settlement tied to one of its members.
    let tied = {
        let pop = sim.people();
        let mut found: Vec<PermanentId> = mine
            .iter()
            .flat_map(|&m| pop.ties.of(m).iter().map(|t| t.to))
            .filter_map(|q| pop.person(q).map(|p| p.household))
            .filter(|&h| {
                h != household && pop.household(h).is_some_and(|x| x.settlement == Some(a))
            })
            .collect();
        found.sort_unstable();
        found
            .first()
            .copied()
            .expect("a household tied to one of its members")
    };
    let move_to = |on: i64| PendingMove {
        to: MoveTo::Settlement(n),
        day: on,
        pace: 1.0,
        food_kcal: 0.0,
        water_kg: 0.0,
        movers: Vec::new(),
        pulled: Vec::new(),
    };
    sim.people_mut_for_tests().moves.insert(tied, move_to(day));
    assert_eq!(room_on(&mut sim, household, n, 0), alone, "the first look");
    let second = room_on(&mut sim, household, n, 1);
    assert!(
        (second * 2.0 - alone).abs() < 1e-9,
        "two claimants: {second} {alone}"
    );
    sim.people_mut_for_tests()
        .moves
        .insert(tied, move_to(day - 1));
    assert_eq!(
        room_on(&mut sim, household, n, 1),
        alone,
        "chosen on an earlier night"
    );
    sim.people_mut_for_tests().moves.remove(&tied);
    // Its own move, chosen tonight.
    sim.people_mut_for_tests()
        .moves
        .insert(household, move_to(day));
    assert_eq!(room_on(&mut sim, household, n, 1), alone, "its own move");
}

/// The thirty-fourth coverage pass (the calculation §2.4): a move decided the day before the
/// newest impression of the spare is counted (it was walked after it), one decided earlier is
/// in that impression already; with no impression of the spare, every move heard counts.
#[test]
fn a_move_decided_the_day_before_the_newest_impression_counts_and_without_one_every_move_does() {
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    people_rules(&mut sim).giving_up.unknown_share = 0.0;
    let day = sim.now().day_index();
    let hearers = members_of(&sim, household);
    let theirs: Vec<PermanentId> = households_in(&sim, n).iter().map(|h| h.1[0]).collect();
    // Seen ten days ago, its share fed alone among two homes: the prior's spare.
    saw(&mut sim, household, n, (1.0, None, 2), day - 10);
    let unseen = room_on(&mut sim, household, n, 0);
    assert!(unseen > 0.0 && unseen < 1.0, "{unseen}");
    // Seen ten days ago with 300 person-days to spare among 20 homes.
    saw(&mut sim, household, n, (1.0, Some(300.0), 20), day - 10);
    let alone = room_on(&mut sim, household, n, 0);
    assert!(alone > 0.0 && alone < 1.0, "{alone}");
    going(&mut sim, theirs[0], n, day - 12, &hearers);
    assert_eq!(
        room_on(&mut sim, household, n, 0),
        alone,
        "in the impression already"
    );
    going(&mut sim, theirs[1], n, day - 11, &hearers);
    let r = room_on(&mut sim, household, n, 0);
    assert!(
        (r * 2.0 - alone).abs() < 1e-9,
        "decided the day before: {r} {alone}"
    );
    saw(&mut sim, household, n, (1.0, None, 2), day - 10);
    let r = room_on(&mut sim, household, n, 0);
    assert!(
        (r * 3.0 - unseen).abs() < 1e-9,
        "both counted: {r} {unseen}"
    );
}

/// The thirty-fourth coverage pass (the calculation §2.4): those expected to go unheard are
/// spread over the settlements a household weighs, which a place abandoned is not.
#[test]
fn the_unheard_are_spread_over_the_places_lived_in_and_not_over_one_abandoned() {
    let (mut sim, a, n, household) = crowd_scene(&[50, 50]);
    let v = sim.land().settlements[2].id;
    let day = sim.now().day_index();
    let homes = others_in(&sim, a, household);
    let (g1, g2) = (homes[homes.len() - 1].0, homes[homes.len() - 2].0);
    holding(&mut sim, &[g1, g2], 0.2, 0.0);
    saw(&mut sim, household, n, (1.0, Some(300.0), 20), day - 10);
    let both = room_on(&mut sim, household, n, 0);
    let now = sim.now();
    sim.land_mut_for_tests().settlements[2].abandoned = Some(now);
    let abandoned = room_on(&mut sim, household, n, 0);
    sim.people_mut_for_tests()
        .known_places
        .known
        .get_mut(&household)
        .expect("knows")
        .retain(|k| k.settlement != v);
    let one = room_on(&mut sim, household, n, 0);
    assert_eq!(abandoned, one, "a place abandoned is not weighed");
    assert!(one < both, "spread over one place, not two: {one} {both}");
}

/// The thirty-fourth coverage pass (the calculation §2.5): what a move would leave is its goods'
/// hours of the household's own work at its own food per hour, over the horizon's need, which
/// lies between a day's need and a year's.
#[test]
fn what_a_move_leaves_is_worth_its_hours_of_food_over_the_horizon_s_need() {
    use civ_agents::params::GoodUse;
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    saw(&mut sim, household, n, (1.0, Some(1.0e6), 20), day);
    let (made, _) = dearest_made(&mut sim, household);
    hold(&mut sim, household, made, 300.0);
    let goods = sim.rules().catalog.goods.clone();
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.tool_way_for_tests(ctx, household, 0).1);
    let r = goods
        .iter()
        .enumerate()
        .filter(|(_, d)| d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0)
        .filter_map(|(g, d)| costs[g].filter(|&h| h > 0.0).map(|h| d.kcal_per_kg / h))
        .fold(0.0, f64::max);
    assert!(r > 1.0, "its own food per hour: {r}");
    let load = sim
        .with_ctx_for_tests(|pop, ctx| pop.give_up_loads_for_tests(ctx, household))
        .into_iter()
        .find(|l| l.0 == MoveTo::Settlement(n))
        .expect("a load")
        .1;
    let x = sim.people().household(household).expect("lives").clone();
    let worth: f64 = (0..goods.len())
        .filter(|&g| !(goods[g].purpose == GoodUse::Food && !goods[g].kept_back()))
        .map(|g| (x.stores[g].max(0.0) - load[g]).max(0.0) * costs[g].unwrap_or(0.0))
        .sum::<f64>()
        * r;
    assert!(worth > 0.0);
    let day_need = x.members.len() as f64 * sim.rules().people.household.daily_kcal_per_person;
    let left = plan_to(&plans(&mut sim, household, 0.0), MoveTo::Settlement(n))
        .expect("a plan")
        .left;
    assert!(
        left <= worth / day_need * (1.0 + 1e-9)
            && left >= worth / (365.0 * day_need) * (1.0 - 1e-9),
        "{left} against {worth} kcal over {day_need} kcal a day"
    );
}

/// The thirty-fourth coverage pass (the calculation §4.1): where the room binds, food in hand
/// beyond the walk's and the horizon's need gives way to goods by worth a kilogram, dearest
/// first, and seed is loaded among those goods, not as food: the load a plan is weighed by is
/// what arrival keeps.
#[test]
fn where_the_room_binds_the_load_weighed_is_still_the_load_kept() {
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    {
        let rules = people_rules(&mut sim);
        rules.giving_up.stranger_access = 1.0;
        rules.household.carry_kg = 400.0;
    }
    saw(&mut sim, household, n, (1.0, Some(1.0e6), 20), day);
    let (grain, seed) = (
        sim.rules().catalog.crops[0].good,
        good(&sim, "core:good/seed_grain"),
    );
    let (made, _) = dearest_made(&mut sim, household);
    let check = |sim: &mut Sim, g: f64, s: f64, m: f64| {
        hold(sim, household, grain, g);
        hold(sim, household, seed, s);
        hold(sim, household, made, m);
        let weighed = sim
            .with_ctx_for_tests(|pop, ctx| pop.give_up_loads_for_tests(ctx, household))
            .into_iter()
            .find(|l| l.0 == MoveTo::Settlement(n))
            .expect("a load")
            .1;
        let held: f64 = sim
            .people()
            .household(household)
            .expect("lives")
            .stores
            .iter()
            .map(|kg| kg.max(0.0))
            .sum();
        let carried: f64 = weighed.iter().sum();
        assert!(
            carried + 1.0 < held,
            "the room binds: {carried} of {held} kg"
        );
        let m = sim
            .with_ctx_for_tests(|pop, ctx| pop.give_up_plan_for_tests(ctx, household, 0.0, 0.0, 0))
            .0
            .expect("it goes");
        assert_eq!(m.to, MoveTo::Settlement(n));
        let stores = sim
            .people()
            .household(household)
            .expect("lives")
            .stores
            .clone();
        sim.people_mut_for_tests().moves.insert(household, m);
        let mut kept =
            sim.with_ctx_for_tests(|pop, ctx| pop.kept_on_arrival_for_tests(ctx, household));
        kept.iter_mut().for_each(|kg| *kg = kg.max(0.0));
        sim.people_mut_for_tests().moves.remove(&household);
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == household {
                x.stores = stores.clone();
            }
        }
        for (g, (&w, &k)) in weighed.iter().zip(&kept).enumerate() {
            assert!(
                (w - k).abs() < 1e-9 * (1.0 + w),
                "good {g}: weighed {w}, kept {k}"
            );
        }
        weighed
    };
    // Grain beyond any horizon's need, and more seed and goods than the room holds.
    let loaded = check(&mut sim, 3_000.0, 400.0, 3_000.0);
    assert!(
        loaded[grain] < 3_000.0 && loaded[made] > 0.0,
        "{} {}",
        loaded[grain],
        loaded[made]
    );
    // Grain for a few days, and seed: the seed is a possession, loaded by its worth.
    let loaded = check(&mut sim, 50.0, 400.0, 3_000.0);
    assert!((loaded[grain] - 50.0).abs() < 1e-9, "{}", loaded[grain]);
}

/// The thirty-fourth coverage pass (the calculation §4.1): a driven motor cart's fuel for the trip
/// is in the load a plan is weighed by, set apart before any goods, however much dearer goods
/// would fill the room.
#[test]
fn a_motor_cart_s_trip_fuel_is_in_the_load_a_plan_is_weighed_by() {
    let (mut sim, b, household, _, cart) = moving_with_a_motor_cart(true, 500.0);
    assert!(cart.is_some());
    let coal = good(&sim, "core:good/coal");
    let goods = sim.rules().catalog.goods.clone();
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.tool_way_for_tests(ctx, household, 0).1);
    let worth = |g: usize| costs[g].unwrap_or(0.0);
    let dearer = (0..goods.len())
        .filter(|&g| g != coal && goods[g].purpose != civ_agents::params::GoodUse::Food)
        .filter(|&g| worth(g) > worth(coal))
        .max_by(|&x, &y| worth(x).total_cmp(&worth(y)).then(y.cmp(&x)))
        .expect("a good dearer than coal");
    hold(&mut sim, household, dearer, 20_000.0);
    let load = sim
        .with_ctx_for_tests(|pop, ctx| pop.give_up_loads_for_tests(ctx, household))
        .into_iter()
        .find(|l| l.0 == MoveTo::Settlement(b))
        .expect("a load")
        .1;
    assert!(load[dearer] < 20_000.0, "the room binds");
    assert!(load[coal] > 0.0, "the trip's coal: {}", load[coal]);
}

/// The thirty-fourth coverage pass (principle (f), read by asking): a hungry household asks no
/// neighbour whose food, beyond twice the days it keeps, is short of its own wait to its harvest
/// and the margin.
#[test]
fn a_hungry_household_asks_no_neighbour_whose_food_is_short_of_its_own_wait() {
    use civ_agents::history::Reason;
    let mut sim = crowding_world(10, 50, &[50], true);
    let a = sim.land().settlements[0].id;
    let (household, members) = households_in(&sim, a)
        .into_iter()
        .find(|h| h.1.len() >= 2)
        .expect("a household of two");
    let others: Vec<PermanentId> = others_in(&sim, a, household).iter().map(|h| h.0).collect();
    // Into the morning.
    let doy = sim.now().day_index().rem_euclid(365);
    let (rise, _) = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    let minute = sim.now().minute_of_day();
    let to = (rise + 120 - minute).rem_euclid(24 * 60);
    sim.advance_minutes(to).expect("lives");
    // Twenty days of grain each and a crop ripe in twenty: over twice the days they keep (ten),
    // under their wait and the margin (fifty).
    nothing_to_spare(&mut sim, &others, 20.0);
    holding(&mut sim, &[household], 0.5, 0.35);
    let hh = sim.rules().people.household.clone();
    assert!(20.0 > 2.0 * hh.food_target_days && 20.0 < 20.0 + hh.harvest_margin_days);
    let spare: f64 = others
        .iter()
        .map(|&h| sim.with_ctx_for_tests(|pop, ctx| pop.spare_food_for_tests(ctx, h)))
        .sum();
    assert_eq!(spare, 0.0);
    let ask = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|d| d.behavior == civ_agents::params::Behavior::Ask)
        .expect("asking") as u16;
    let mut asked = 0;
    for m in members {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, m));
        let r = sim
            .people()
            .person(m)
            .and_then(|p| p.receipts.back().cloned())
            .expect("a receipt");
        // A child does not ask.
        if r.excluded.contains(&(ask, Reason::TooYoung)) {
            continue;
        }
        asked += 1;
        assert!(
            r.excluded.contains(&(ask, Reason::NoOneToAsk)),
            "{:?} {:?}",
            r.chosen,
            r.excluded
        );
    }
    assert!(asked > 0, "an adult weighed asking");
}

/// The thirty-fourth coverage pass (the calculation §3.2): an arrival's account. It counts the
/// homes it left, its own not among them; it tells what it saw as it left, at the urgent chance,
/// to the last of `news_days`, whatever word of the place it has had since; and telling a place
/// the listener holds as fresh news of changes nothing it holds, not even the day it last knew it.
#[test]
fn an_arrival_tells_what_it_saw_as_it_left_and_word_no_newer_changes_nothing() {
    let (mut sim, a, n, household) = crowd_scene(&[50, 50]);
    let v = sim.land().settlements[2].id;
    let day = sim.now().day_index();
    let (leaver, leavers) = households_in(&sim, n)[0].clone();
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, leaver, a));
    let newcomer = sim.people().person(leavers[0]).expect("lives").household;
    let record = |sim: &Sim, h: PermanentId, s: PermanentId| {
        sim.people()
            .known_places
            .of(h)
            .iter()
            .find(|k| k.settlement == s)
            .copied()
            .expect("known")
    };
    let lived = record(&sim, newcomer, n);
    assert_eq!(lived.how, PlaceHow::Lived);
    assert_eq!(
        lived.homes as usize,
        households_in(&sim, n).len(),
        "the homes it left"
    );
    // Its sighting as it left a day old, word of the place had since, and the place known as
    // lived in for exactly `news_days`; the urgent chance always tells, the routine never.
    let news = i64::from(sim.rules().people.word.news_days);
    {
        let rules = people_rules(&mut sim);
        rules.word.share_urgent = 1.0;
        rules.places.share_told = 0.0;
    }
    let left_seen = civ_agents::places::Impression {
        day: day - 1,
        ..lived.seen_slot().expect("seen")
    };
    {
        let pop = sim.people_mut_for_tests();
        let k = pop
            .known_places
            .known
            .get_mut(&newcomer)
            .and_then(|l| l.iter_mut().find(|k| k.settlement == n))
            .expect("known");
        k.food_day = Some(day - 1);
        k.first = day - news;
        let since = civ_agents::places::Impression {
            fed: 0.9,
            spare: Some(50.0),
            homes: 7,
            day,
        };
        assert!(pop.known_places.hear(newcomer, n, since));
    }
    // And a sighting of the third place two days ago, a place it did not live in.
    saw(&mut sim, newcomer, v, (0.7, Some(10.0), 5), day - 2);
    sim.people_mut_for_tests()
        .known_places
        .known
        .get_mut(&newcomer)
        .and_then(|l| l.iter_mut().find(|k| k.settlement == v))
        .expect("known")
        .first = day - 1;
    let teller = members_of(&sim, newcomer)[0];
    let listener = members_of(&sim, household)[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.share_places_for_tests(ctx, teller, listener));
    assert_eq!(
        record(&sim, household, n).told_slot(),
        Some(left_seen),
        "the arrival's account"
    );
    assert_eq!(
        record(&sim, household, v).told_slot(),
        None,
        "routine word, never told here"
    );
    // Told again, every chance certain, with nothing newer than either holds of the places they
    // both know: neither record changes.
    for (h, s) in [(household, n), (newcomer, v), (household, v)] {
        let pop = sim.people_mut_for_tests();
        let k = pop
            .known_places
            .known
            .get_mut(&h)
            .and_then(|l| l.iter_mut().find(|k| k.settlement == s))
            .expect("known");
        k.last = day - 5;
    }
    // The listener's record of the third place takes the sighting first, by routine word.
    people_rules(&mut sim).places.share_told = 1.0;
    let (mine, theirs) = (record(&sim, household, n), record(&sim, newcomer, v));
    sim.with_ctx_for_tests(|pop, ctx| pop.share_places_for_tests(ctx, teller, listener));
    assert_eq!(
        record(&sim, household, n),
        mine,
        "as fresh as the account it holds"
    );
    assert_eq!(
        record(&sim, newcomer, v),
        theirs,
        "the listener's household holds nothing of it"
    );
}

/// The thirty-fourth coverage pass (the calculation §3.2): a resident's account is its own
/// settlement's share of people not going hungry, and what its households could spare beyond
/// their own wait, in person-days.
#[test]
fn a_resident_s_account_is_its_settlement_s_share_fed_and_spare_in_person_days() {
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    people_rules(&mut sim).word.share_urgent = 1.0;
    let hosts = households_in(&sim, n);
    holding(&mut sim, &[hosts[0].0], 0.5, 0.35);
    holding(&mut sim, &[hosts[2].0], 1_000.0, 0.0);
    let (now, params) = (sim.now(), sim.rules().people.clone());
    let (mut all, mut fed) = (0, 0);
    for (_, members) in &hosts {
        for &m in members {
            all += 1;
            fed += usize::from(!civ_agents::population::may_eat_reserve(
                sim.people().person(m).expect("lives"),
                now,
                &params,
            ));
        }
    }
    assert!(fed < all, "some go hungry");
    let spare: f64 = hosts
        .iter()
        .map(|h| sim.with_ctx_for_tests(|pop, ctx| pop.spare_food_for_tests(ctx, h.0)))
        .sum::<f64>()
        / params.household.daily_kcal_per_person;
    assert!(spare > 0.0);
    let resident = hosts[1].1[0];
    let listener = members_of(&sim, household)[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.share_places_for_tests(ctx, resident, listener));
    let account = sim
        .people()
        .known_places
        .of(household)
        .iter()
        .find(|k| k.settlement == n)
        .and_then(|k| k.told_slot())
        .expect("a resident's account");
    assert!(
        (f64::from(account.fed) - fed as f64 / all as f64).abs() < 1e-6,
        "{account:?}"
    );
    let told = f64::from(account.spare.expect("a spare"));
    assert!(
        (told - spare).abs() < 1e-3 * spare,
        "{told} against {spare} person-days"
    );
}

/// The thirty-fourth coverage pass (the calculation §3.2): a visit that meets one household of a
/// place counts every home seen from the hearth, and reckons the spare as those met could spare,
/// a home on average, times those homes.
#[test]
fn a_visit_meeting_one_household_counts_every_home_there() {
    let (mut sim, _, n, household) = crowd_scene(&[50]);
    let hosts = households_in(&sim, n);
    holding(&mut sim, &[hosts[0].0], 400.0, 0.0);
    let k_day = sim.rules().people.household.daily_kcal_per_person;
    let one = sim.with_ctx_for_tests(|pop, ctx| pop.spare_food_for_tests(ctx, hosts[0].0)) / k_day;
    assert!(one > 0.0);
    let me = members_of(&sim, household)[0];
    let present = hosts[0].1.clone();
    sim.with_ctx_for_tests(|pop, ctx| pop.visited_for_tests(ctx, me, n, &present, 60));
    let k = sim
        .people()
        .known_places
        .of(household)
        .iter()
        .find(|k| k.settlement == n)
        .copied()
        .expect("known");
    assert_eq!(k.homes as usize, hosts.len());
    let seen = f64::from(k.spare.expect("a spare seen"));
    assert!(
        (seen - one * hosts.len() as f64).abs() < 1e-3 * seen,
        "{seen} {one}"
    );
}

/// The thirty-fourth coverage pass (the calculation §3.3): word of a move is told at the hearth
/// at `share_going`, each household's on its own keyed draw, and is told in words naming where
/// the move goes.
#[test]
fn word_of_a_move_is_told_at_its_own_chance_each_on_its_own_draw_and_named_by_its_place() {
    use civ_agents::word::{Claim, ClaimKind};
    let (mut sim, a, n, household) = crowd_scene(&[50]);
    let day = sim.now().day_index();
    let hearers = members_of(&sim, household);
    let other = others_in(&sim, a, household)[0].1[0];
    let claims: Vec<u32> = (0..40u64)
        .map(|i| {
            let pop = sim.people_mut_for_tests();
            let c = pop.word.make(Claim {
                id: 0,
                kind: ClaimKind::Going,
                settlement: n,
                day,
                subject: PermanentId::from_raw(9_000_000 + i),
                grievance: None,
                suspected: None,
                fire: None,
                event: None,
            });
            for &h in &hearers {
                pop.word.hear(h, c, day, None, None);
            }
            c
        })
        .collect();
    let told = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.share_word_for_tests(ctx, hearers[0], other));
        claims
            .iter()
            .filter(|&&c| sim.people().word.has_heard(other, c))
            .count()
    };
    {
        let w = &mut people_rules(&mut sim).word;
        w.share_going = 0.0;
        w.share_sickness = 1.0;
        w.share_routine = 1.0;
    }
    assert_eq!(told(&mut sim), 0, "at its own chance");
    people_rules(&mut sim).word.share_going = 0.5;
    let some = told(&mut sim);
    assert!(
        some > 0 && some < claims.len(),
        "{some} of {}",
        claims.len()
    );
    // In words: whose household, and where it goes.
    let elder = hearers[0];
    let c = going(&mut sim, elder, n, day, &hearers);
    let claim = *sim.people().word.claim(c).expect("held");
    let words = civ_sim::frames::word::claim_words(&sim, &claim);
    let place = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == n)
        .map(|s| s.name.clone())
        .expect("named");
    assert!(words.contains(&format!("to move to {place}")), "{words}");
}

/// The thirty-fourth coverage pass (the calculation §5; ADR-0002): a save of this schema whose
/// told slot holds a share fed with no day, or a day with no share fed, is refused.
#[test]
fn a_told_impression_saved_without_its_day_or_a_day_without_one_is_refused() {
    let mut sim = crowding_world(10, 50, &[50], true);
    let (a, n) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let h = households_in(&sim, a)[0].0;
    let day = sim.now().day_index();
    for (food, on) in [(Some(0.5), None), (None, Some(day))] {
        {
            let pop = sim.people_mut_for_tests();
            let k = pop
                .known_places
                .known
                .get_mut(&h)
                .and_then(|l| l.iter_mut().find(|k| k.settlement == n))
                .expect("known");
            (k.told_food, k.told_day) = (food, on);
        }
        let (_dir, saves) = temp_saves("crowding-told-");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "told").expect("saves");
        assert!(
            persist::load(&saved.path, content()).is_err(),
            "{food:?} told on {on:?} is refused"
        );
    }
}

/// A tied household that chose a move tonight is one claimant on the second look, whatever word of
/// an earlier choice of the same move the household holds: word older than its sighting of the
/// place is in that sighting already and does not hide tonight's choice, and newer word and
/// tonight's choice are one claimant, not two (the crowding calculation's §2.4, "kin and ties'
/// households that chose d tonight"; §9 choice 5, distinct subjects).
#[test]
fn kin_who_choose_a_move_tonight_crowd_it_once_whatever_word_of_it_is_held() {
    let (mut sim, a, n, household) = crowd_scene(&[50]);
    people_rules(&mut sim).giving_up.unknown_share = 0.0;
    let day = sim.now().day_index();
    saw(&mut sim, household, n, (1.0, Some(300.0), 20), day - 10);
    let alone = room_on(&mut sim, household, n, 0);
    assert!(alone > 0.0 && alone < 1.0, "{alone}");
    let mine = members_of(&sim, household);
    let tied = {
        let pop = sim.people();
        let mut found: Vec<PermanentId> = mine
            .iter()
            .flat_map(|&m| pop.ties.of(m).iter().map(|t| t.to))
            .filter_map(|q| pop.person(q).map(|p| p.household))
            .filter(|&h| {
                h != household && pop.household(h).is_some_and(|x| x.settlement == Some(a))
            })
            .collect();
        found.sort_unstable();
        found
            .first()
            .copied()
            .expect("a household tied to one of its members")
    };
    let elder = {
        let (now, age) = (sim.now(), sim.rules().people.family.independent_age);
        let pop = sim.people();
        pop.household(tied)
            .expect("lives")
            .members
            .iter()
            .copied()
            .find(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= age))
            .expect("a grown member")
    };
    // Word of its move decided before the sighting: in the sighting already.
    going(&mut sim, elder, n, day - 20, &mine);
    assert_eq!(
        room_on(&mut sim, household, n, 1),
        alone,
        "older than the sighting"
    );
    sim.people_mut_for_tests().moves.insert(
        tied,
        PendingMove {
            to: MoveTo::Settlement(n),
            day,
            pace: 1.0,
            food_kcal: 0.0,
            water_kg: 0.0,
            movers: Vec::new(),
            pulled: Vec::new(),
        },
    );
    let tonight = room_on(&mut sim, household, n, 1);
    assert!(
        (tonight * 2.0 - alone).abs() < 1e-9,
        "chosen tonight, two claimants: {tonight} {alone}"
    );
    // Word of it newer than the sighting as well: still two claimants.
    going(&mut sim, elder, n, day - 5, &mine);
    assert_eq!(room_on(&mut sim, household, n, 1), tonight, "counted once");
}
