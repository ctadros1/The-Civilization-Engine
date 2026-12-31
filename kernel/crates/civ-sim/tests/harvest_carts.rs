//! The harvest brought home by the household's cart (slice B23a; `docs/briefs/carrying-sheaves.md`;
//! research 10-07 §1.2, §2.4). Founders do not know the wheel, so these worlds are given a cart, or
//! taught one. Scenes: a family with a far field on a gentle way brings its harvest by cart, in
//! detail and by household alike, in the hours the cart's trips take; a cart goes nowhere a loaded
//! cart cannot; a steep way is eased only where it pays; a wage counts the cart's hours; a cart is
//! wished for, and its timber kept, only where it is worth it; a save in mid-carrying goes on
//! alike; and nothing is changed where nobody holds a cart or knows one.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::population::{cell_centre, cell_of};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::carting::Terrain;
use civ_land::crossings::{Collapse, Crossing, CrossingOwner, CrossingState};
use civ_land::haul::LOADS;
use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, Way};
use civ_land::{FieldStage, RectCm};
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};
use civ_world::{WATER_LAND, WATER_RIVER, WorldMap};

const PRESET: &str = "core:worldgen/river_valley";
const HANDCART: &str = "core:vehicle/handcart";
/// Grain in sheaves on the reaped field, kilograms: less than a cart brings home in a day.
const SHEAVES_KG: f32 = 400.0;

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

fn world() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Harvest carts".to_owned(),
            seed: 2,
            preset_id: PRESET.to_owned(),
            size_cells: 512,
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

/// A family, its one field, and the cells of the hearth, its door and its field's middle.
struct Farm {
    sim: Sim,
    settlement: PermanentId,
    household: PermanentId,
    field: PermanentId,
    hearth: u32,
    door: u32,
    middle: u32,
}

/// The world with every other field growing, sown today (so nobody else carries or threshes), and
/// the household with most people given one field, `side_m` metres square and reaped today with
/// `sheaves_kg` of grain in sheaves: at the hearth until it is placed ([`place`]).
fn farm(side_m: i32, sheaves_kg: f32) -> Farm {
    let mut sim = world();
    let day = sim.now().day_index();
    let (household, home, settlement) = sim
        .people()
        .households
        .iter()
        .filter_map(|(_, x)| Some((x.members.len(), x.id, x.home, x.settlement?)))
        .max_by_key(|&(n, id, _, _)| (n, std::cmp::Reverse(id)))
        .map(|(_, id, home, s)| (id, home, s))
        .expect("a household of a settlement");
    let at = sim
        .land()
        .settlements
        .iter()
        .find(|t| t.id == settlement)
        .expect("its settlement")
        .hearth_m;
    let (hearth, door) = (
        cell_of(sim.map(), at) as u32,
        cell_of(sim.map(), home) as u32,
    );
    let field = sim.allocate_id_for_tests();
    let now = sim.now();
    let crop = sim.rules().people.farm.crop as u16;
    let fields = &mut sim.land_mut_for_tests().fields;
    fields.retain(|f| f.household != household);
    for f in fields.iter_mut() {
        f.stage = FieldStage::Sown;
        f.sown_day = day;
        f.work_h = 0.0;
        (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
    }
    fields.push(civ_land::Field {
        id: field,
        household,
        holder: civ_land::fields::Party::Household(household),
        lease: None,
        rect: RectCm {
            x: 0,
            y: 0,
            w: side_m * 100,
            h: side_m * 100,
        },
        crop,
        stage: FieldStage::Reaped,
        stage_since: now,
        work_h: 0.0,
        tended_h: 0.0,
        ground: 1.0,
        clear_h_per_ha: 0.0,
        broken: true,
        sown_day: day - 200,
        sown_share: 1.0,
        sheaves_kg,
        home_kg: 0.0,
        harvests: 1,
        water_mm: 0.0,
        need_mm: 0.0,
        got_mm: 0.0,
        soil: civ_land::FieldSoil::default(),
        last_flood_depth_cm: 0,
        submerged_days: 0,
        reserved: None,
        left_by: None,
    });
    let mut farm = Farm {
        sim,
        settlement,
        household,
        field,
        hearth,
        door,
        middle: hearth,
    };
    place(&mut farm, hearth);
    farm
}

/// Lays the farm's field about cell `cell`.
fn place(farm: &mut Farm, cell: u32) {
    let at = cell_centre(farm.sim.map(), cell as usize);
    let id = farm.field;
    for f in farm.sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == id {
            f.rect.x = (at.0 * 100.0) as i32 - f.rect.w / 2;
            f.rect.y = (at.1 * 100.0) as i32 - f.rect.h / 2;
        }
    }
    farm.middle = cell;
    farm.sim.people_mut_for_tests().forget_views();
}

/// Minutes from the farm's home to its field as its people's decisions read them.
fn walk(farm: &mut Farm) -> Option<f64> {
    let (h, f) = (farm.household, farm.field);
    farm.sim
        .with_ctx_for_tests(|pop, ctx| pop.walk_to_field_for_tests(ctx, h, f))
}

/// Hours a kilogram of the field's grain takes home, as carriers, choices and wages read it.
fn rate(farm: &mut Farm) -> f64 {
    let (h, f) = (farm.household, farm.field);
    farm.sim
        .with_ctx_for_tests(|pop, ctx| pop.carry_h_per_kg_for_tests(ctx, h, f))
        .expect("the field is in reach")
}

/// Hours a kilogram takes home on foot from `walk_min` minutes off, by the loads' walks.
fn on_foot(sim: &Sim, walk_min: f64) -> f64 {
    let rules = sim.rules();
    rules.catalog.crops[rules.people.farm.crop].carry_h_per_kg(
        rules.people.household.carry_kg,
        walk_min,
        rules.people.farm.carry_load_min,
    )
}

/// Kilograms of sheaf to a kilogram of grain.
fn sheaf(sim: &Sim) -> f64 {
    let rules = sim.rules();
    1.0 + rules.catalog.crops[rules.people.farm.crop]
        .straw
        .map_or(0.0, |(_, kg)| kg)
}

fn handcart(sim: &Sim) -> usize {
    sim.rules()
        .catalog
        .vehicle_index(HANDCART)
        .expect("a handcart")
}

/// Stands a made handcart of the farm's at its door.
fn give_cart(farm: &mut Farm) {
    let vehicle = handcart(&farm.sim) as u16;
    let id = farm.sim.allocate_id_for_tests();
    let today = farm.sim.now().day_index();
    let (owner, at) = (farm.household, farm.door);
    let carts = &mut farm.sim.land_mut_for_tests().carts;
    carts.list.push(civ_land::boats::Boat {
        id,
        vehicle,
        owner,
        at,
        made: today,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    carts.changed();
}

/// Lays a cleared way for carts `width_m` wide over `cells`, nobody's to keep.
fn lay(sim: &mut Sim, cells: &[u32], width_m: f32) {
    let id = sim.allocate_id_for_tests();
    let day = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id,
        begun: day,
        segments: vec![Segment {
            cells: cells.to_vec(),
            corridor_m: width_m,
            built_m: width_m,
            usable_m: width_m,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: day,
        }],
        modes: CART,
        trips: 0.0,
        trips_day: day,
        rank: Rank::Lane,
        track: None,
    });
}

fn terrain(map: &WorldMap) -> Terrain<'_> {
    Terrain {
        elevation: &map.elevation,
        water: &map.water,
        decks: &[],
        eased: &[],
        width: map.width,
        height: map.height,
        cell_m: f64::from(map.cell_size_m),
    }
}

/// The cells a full handcart could take from `from` to `to` over open ground, and their metres.
fn over_open_ground(sim: &Sim, from: u32, to: u32) -> Option<(Vec<u32>, f64)> {
    if from == to {
        return Some((vec![from], 0.0));
    }
    let map = sim.map();
    let v = &sim.rules().catalog.vehicles[handcart(sim)];
    let loaded = v.wheels(v.payload_kg, sim.rules().people.nav.tobler_ms(0.0));
    let open = |c: u32| (map.water.get(c as usize) == Some(&WATER_LAND)).then_some(loaded.trail_c);
    terrain(map)
        .route(&loaded, &open, &[from], &[to])
        .map(|r| (r.cells, r.metres))
}

/// Hours a kilogram of grain takes by the cart's trips over `way`, worked out by the route search,
/// not the travel field: out empty, home loaded, loaded and unloaded by hand, at the load that
/// does best.
fn by_cart(farm: &Farm, way: &[u32]) -> f64 {
    let sim = &farm.sim;
    let laid: BTreeSet<u32> = way.iter().copied().collect();
    let v = &sim.rules().catalog.vehicles[handcart(sim)];
    let pace = sim.rules().people.nav.tobler_ms(0.0);
    let ground = terrain(sim.map());
    let res = |c: u32| laid.contains(&c).then_some(v.way_resistance);
    let out = ground
        .route(&v.wheels(0.0, pace), &res, &[farm.hearth], &[farm.middle])
        .expect("the empty cart gets there")
        .seconds;
    LOADS
        .iter()
        .filter_map(|share| {
            let kg = v.payload_kg * share;
            let home = ground.route(&v.wheels(kg, pace), &res, &[farm.middle], &[farm.hearth])?;
            let trip_h = (out + home.seconds) / 3600.0;
            Some(sheaf(sim) * (trip_h / kg + 2.0 / (v.handling_kg_min * 60.0)))
        })
        .reduce(f64::min)
        .expect("some load comes home")
}

/// A farm on the world's own ground, its field six to twenty minutes off where a full handcart
/// could come home over open ground were it cleared: the farm, and the cells of the way from field
/// to hearth and from hearth to door.
fn gentle(sheaves_kg: f32) -> (Farm, Vec<u32>, Vec<u32>) {
    let mut farm = farm(50, sheaves_kg);
    let (home_way, _) =
        over_open_ground(&farm.sim, farm.hearth, farm.door).expect("a way to the door");
    let at = cell_centre(farm.sim.map(), farm.hearth as usize);
    for k in 0..15 * 16 {
        let r = 400.0 + 70.0 * (k / 16) as f32;
        let angle = (k % 16) as f32 * std::f32::consts::TAU / 16.0;
        let to = (at.0 + r * angle.cos(), at.1 + r * angle.sin());
        let map = farm.sim.map();
        let (w, h) = map.extent_m();
        if to.0 < 50.0 || to.1 < 50.0 || f64::from(to.0) + 50.0 > w || f64::from(to.1) + 50.0 > h {
            continue;
        }
        let cell = cell_of(map, to);
        if map.water[cell] != WATER_LAND || !farm.sim.nav().walkable(cell) {
            continue;
        }
        place(&mut farm, cell as u32);
        if !walk(&mut farm).is_some_and(|m| (6.0..=20.0).contains(&m)) {
            continue;
        }
        if let Some((cells, metres)) = over_open_ground(&farm.sim, farm.middle, farm.hearth)
            && metres < 1.4 * f64::from(r)
        {
            return (farm, cells, home_way);
        }
    }
    panic!("no field a handcart could come home from");
}

fn sheaves(farm: &Farm) -> (f32, f32) {
    farm.sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == farm.field)
        .map(|f| (f.sheaves_kg, f.home_kg))
        .expect("the field")
}

/// With a cart and a gentle way the harvest comes home in the hours the cart's trips take, far
/// fewer than on foot, whether the family's day is lived in detail or by household.
#[test]
fn a_far_harvest_on_a_gentle_way_comes_home_by_cart_in_the_hours_its_trips_take() {
    for by_household in [false, true] {
        let (mut farm, way, home_way) = gentle(SHEAVES_KG);
        let walk_min = walk(&mut farm).expect("in reach");
        let foot = rate(&mut farm);
        assert_eq!(foot, on_foot(&farm.sim, walk_min), "no cart: on foot");
        lay(&mut farm.sim, &way, 2.0);
        lay(&mut farm.sim, &home_way, 2.0);
        assert_eq!(rate(&mut farm), foot, "a way and no cart: on foot");
        give_cart(&mut farm);
        let expected = by_cart(&farm, &way);
        let cart = rate(&mut farm);
        eprintln!(
            "by household {by_household}: walk {walk_min:.1} min, {:.1} h on foot, {:.1} h by \
             cart ({:.1} h by its route)",
            foot * f64::from(SHEAVES_KG),
            cart * f64::from(SHEAVES_KG),
            expected * f64::from(SHEAVES_KG)
        );
        assert!(
            (cart - expected).abs() <= 0.15 * expected,
            "{cart} h a kilogram against {expected}"
        );
        assert!(cart < 0.7 * foot, "{cart} by cart, {foot} on foot");
        if by_household {
            farm.sim.set_household_resolved([farm.settlement]);
        }
        let before = farm.sim.people().margins;
        for _ in 0..12 * 24 {
            farm.sim.advance_minutes(60).expect("advances");
            if sheaves(&farm).0 <= 0.0 {
                break;
            }
        }
        let after = farm.sim.people().margins;
        assert_eq!(sheaves(&farm).0, 0.0, "all brought home");
        let kg = after.carried_kg - before.carried_kg;
        let hours = after.carried_h - before.carried_h;
        let carted = after.carted_kg - before.carted_kg;
        eprintln!("  {kg:.0} kg in {hours:.2} h, {carted:.0} kg of it by cart");
        assert!((kg - f64::from(SHEAVES_KG)).abs() < 1e-2, "{kg} kg");
        assert!(carted > 0.9 * kg, "{carted} of {kg} kg by cart");
        assert!(
            (hours - cart * kg).abs() <= 0.15 * cart * kg,
            "{hours} h against {} h",
            cart * kg
        );
    }
}

/// A cart goes over no open ground, along no way narrower than it is, and through no gap in one;
/// and it brings home no more a trip than it holds.
#[test]
fn a_cart_goes_nowhere_a_loaded_cart_cannot_and_holds_no_more_than_it_holds() {
    let (mut farm, way, home_way) = gentle(SHEAVES_KG);
    let foot = rate(&mut farm);
    give_cart(&mut farm);
    assert_eq!(rate(&mut farm), foot, "open ground takes no wheels");
    lay(&mut farm.sim, &home_way, 2.0);
    // A path too narrow for its wheels, then one with a gap in its middle.
    lay(&mut farm.sim, &way, 0.8);
    assert_eq!(rate(&mut farm), foot, "0.8 m is too narrow");
    farm.sim.land_mut_for_tests().ways.list.pop();
    farm.sim.land_mut_for_tests().ways.changed();
    let mid = way.len() / 2;
    lay(&mut farm.sim, &way[..mid - 2], 2.0);
    lay(&mut farm.sim, &way[mid + 2..], 2.0);
    assert_eq!(rate(&mut farm), foot, "a gap in the way");
    lay(&mut farm.sim, &way[mid - 2..mid + 2], 2.0);
    let cart = rate(&mut farm);
    assert!(cart < foot, "whole, it takes the cart: {cart} and {foot}");
    // Never faster than a full cart at a walk straight there and back, less its last push at
    // either end.
    let sim = &farm.sim;
    let v = &sim.rules().catalog.vehicles[handcart(sim)];
    let (a, b) = (
        cell_centre(sim.map(), farm.hearth as usize),
        cell_centre(sim.map(), farm.middle as usize),
    );
    let metres = f64::from((a.0 - b.0).hypot(a.1 - b.1)) - 2.0 * civ_land::carting::DOOR_LEG_M;
    let trip_h = 2.0 * metres / sim.rules().people.nav.tobler_ms(0.0) / 3600.0;
    let least = sheaf(sim) * (trip_h / v.payload_kg + 2.0 / (v.handling_kg_min * 60.0));
    assert!(cart >= least, "{cart} against {least} with a full cart");
}

/// The cells of the ramp in a [`row`].
const RAMP: usize = 6;

/// A farm on ground made level, its field `side_m` metres square and about 600 m off along a row
/// of dry cells, with a way for carts from door to hearth to field; and between, `RAMP` cells of
/// it risen at `grade` to level ground about the field. Only weighed, never lived: the rest of the
/// world keeps the ground it was made with.
fn row(side_m: i32, grade: f64) -> Farm {
    let mut farm = farm(side_m, 0.0);
    let map = farm.sim.map().clone();
    let cell_m = f64::from(map.cell_size_m);
    let n = (600.0 / cell_m).ceil() as i64;
    let (w, h) = (i64::from(map.width), i64::from(map.height));
    let (x0, y0) = (i64::from(farm.hearth) % w, i64::from(farm.hearth) / w);
    let mut found = None;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let cells: Vec<u32> = (0..=n)
            .map(|k| (x0 + k * dx, y0 + k * dy))
            .take_while(|&(x, y)| x >= 0 && y >= 0 && x < w && y < h)
            .map(|(x, y)| (y * w + x) as u32)
            .collect();
        // The hearth's own ground aside, a row of dry land its people can walk to the end of.
        let dry = cells.iter().all(|&c| map.water[c as usize] == WATER_LAND);
        if cells.len() as i64 != n + 1 || !dry {
            continue;
        }
        place(&mut farm, cells[n as usize]);
        if walk(&mut farm).is_some() {
            found = Some((cells, dx, dy));
            break;
        }
    }
    let (cells, dx, dy) = found.expect("a dry row from the hearth");
    // The ramp ends 60 m short of the field's middle, farther than a cart is pushed off its way.
    let foot_at = n - (60.0 / cell_m).ceil() as i64 - RAMP as i64;
    let ground = farm.sim.map_mut_for_tests();
    for (c, z) in ground.elevation.iter_mut().enumerate() {
        let (x, y) = (c as i64 % w, c as i64 / w);
        let along = (x - x0) * dx + (y - y0) * dy;
        *z = 100.0 + ((along - foot_at).clamp(0, RAMP as i64) as f64 * grade * cell_m) as f32;
    }
    let (home_way, _) =
        over_open_ground(&farm.sim, farm.hearth, farm.door).expect("a way to the door");
    lay(&mut farm.sim, &home_way, 2.0);
    lay(&mut farm.sim, &cells, 2.0);
    farm
}

/// What a cart is worth to the farm for its harvests: hours a year as the ground lies, and the
/// hours of laying the way worth laying with the hours a year it spares.
fn worth(farm: &mut Farm) -> (f64, Option<(f64, f64)>) {
    let h = farm.household;
    farm.sim
        .with_ctx_for_tests(|pop, ctx| pop.harvest_cart_worth_for_tests(ctx, h))
        .expect("it has a harvest to bring home")
}

fn review(farm: &mut Farm) {
    let h = farm.household;
    farm.sim
        .with_ctx_for_tests(|pop, ctx| pop.review_harvest_cart_for_tests(ctx, h));
}

/// The ways of shaped earth the farm keeps.
fn eased(farm: &Farm) -> Vec<PermanentId> {
    let keeper = Keeper::Household(farm.household);
    let ours = |s: &Segment| s.surface == Surface::Shaped && s.keeper == keeper;
    let ways = &farm.sim.land().ways.list;
    let ours = ways.iter().filter(|w| w.segments.iter().any(ours));
    ours.map(|w| w.id).collect()
}

/// A ramp no loaded handcart climbs nor holds back on, in a way that is gentle but for it: a family
/// with two hectares beyond it lays a way over it, for its hours are repaid; its cart passes
/// only once that is done. One with a strip of ground beyond it does not, and nobody eases one too
/// steep to go across.
#[test]
fn a_steep_way_is_eased_only_where_it_pays_and_passed_only_once_it_is() {
    let years = 10.0;
    let mut farm = row(141, 0.17);
    let params = farm.sim.rules().land.way_works;
    assert_eq!(params.passing_life_years, years, "as the scene reckons");
    let foot = rate(&mut farm);
    give_cart(&mut farm);
    assert_eq!(rate(&mut farm), foot, "the ramp stops it");
    let (lies, way) = worth(&mut farm);
    let (work_h, spared) = way.expect("easing it pays");
    let cell_m = f64::from(farm.sim.map().cell_size_m);
    let along = cell_m * (1.0 + RAMP as f64 * 0.17 / civ_land::carting::EASED_GRADE);
    let laying = along * params.clear_h_m2 * civ_land::carting::TRAIL_TREAD_M;
    eprintln!("ramp: {lies:.1} h a year as it lies, {work_h:.1} h of laying spare {spared:.1}");
    assert_eq!(lies, 0.0, "nothing as it lies");
    assert!(
        work_h > 0.0 && work_h <= 1.3 * laying,
        "{work_h} h of laying against {laying}"
    );
    assert!(spared * years > work_h, "{spared} h a year for {work_h} h");
    // It lays it out at its review, once.
    review(&mut farm);
    let ways = eased(&farm);
    assert!(!ways.is_empty(), "a way laid out");
    review(&mut farm);
    assert_eq!(eased(&farm), ways, "and no other while it is laid");
    assert_eq!(rate(&mut farm), foot, "laid out is not laid");
    let h = farm.household;
    let who = farm.sim.people().household(h).expect("the family").members[0];
    let facts = farm
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.way_facts_for_tests(ctx, h, who))
        .expect("work on it");
    assert!(ways.contains(&facts.way));
    assert!(
        (facts.saves_per_hour - spared * years / work_h).abs() <= 0.05 * facts.saves_per_hour,
        "each hour spares {} h, {spared} h a year over {years} for {work_h} h",
        facts.saves_per_hour
    );
    // Its people work on it until it is done, in the hours it was reckoned to take.
    let mut done = 0;
    while done < 400 && rate(&mut farm) >= foot {
        farm.sim.with_ctx_for_tests(|pop, ctx| {
            if let Some(f) = pop.way_facts_for_tests(ctx, h, who) {
                pop.way_work_for_tests(ctx, h, f.way, 1.0);
            }
        });
        done += 1;
    }
    let cart = rate(&mut farm);
    eprintln!("laid in {done} h: {cart} h a kilogram, {foot} on foot");
    assert!(cart < foot, "the cart passes: {cart} against {foot}");
    // Worked an hour at a time, so at most an hour goes over on each way.
    let over = ways.len() as f64;
    assert!(
        f64::from(done) >= work_h * 0.5 && f64::from(done) <= work_h + over,
        "{done} h against {work_h} over {over} ways"
    );

    // Ten metres square beyond the same ramp: the laying is never repaid.
    let mut strip = row(10, 0.17);
    give_cart(&mut strip);
    let (lies, way) = worth(&mut strip);
    assert_eq!((lies, way), (0.0, None), "a strip repays no way");
    review(&mut strip);
    assert!(eased(&strip).is_empty());

    // Two hectares beyond one too steep to go across.
    let mut cliff = row(141, 0.4);
    let foot = rate(&mut cliff);
    give_cart(&mut cliff);
    let (lies, way) = worth(&mut cliff);
    assert_eq!((lies, way), (0.0, None), "no way is laid up it");
    review(&mut cliff);
    assert!(eased(&cliff).is_empty());
    assert_eq!(rate(&mut cliff), foot, "all of it on foot");
}

/// The numbers of the carts' travel fields and of the ways worth easing, none of which, nor the
/// trips to the family's fields, nor what a cart is worth to anyone, is other than worked out
/// afresh.
fn hauls(farm: &mut Farm, when: &str) -> Vec<(u64, u64)> {
    let (numbers, _, wrong) = farm
        .sim
        .with_ctx_for_tests(|pop, ctx| pop.hauls_against_fresh_for_tests(ctx));
    assert_eq!(wrong, Vec::<String>::new(), "{when}");
    assert!(!numbers.is_empty());
    numbers
}

/// What carts can go on, and the ways worth easing for them, are kept while the ground they were
/// worked out on stands, and are the same as worked out afresh whatever befalls it: water over the
/// fords and a survey that finds nothing new leave them; a way laid, a new trail, and a deck that
/// opens or falls change them. The world is changed only within the simulation's own context: a
/// test's hand on the land or the people lets go of all that is kept, and numbers it anew.
#[test]
fn what_is_kept_of_a_carts_ground_is_what_it_would_be_afresh() {
    let mut farm = row(141, 0.17);
    give_cart(&mut farm);
    let first = hauls(&mut farm, "at first");
    let survey = |farm: &mut Farm| {
        farm.sim.with_ctx_for_tests(|_, ctx| {
            let day = ctx.now.day_index();
            ctx.land.wear.survey(day, &ctx.land_params.paths);
        });
    };

    // The field half way there, and then the home with its cart half a kilometre off any way: other
    // trips over the same travel field.
    let trips = |farm: &mut Farm| {
        let kept = farm
            .sim
            .with_ctx_for_tests(|pop, ctx| pop.hauls_against_fresh_for_tests(ctx));
        assert_eq!(kept.2, Vec::<String>::new());
        (kept.0.iter().map(|n| n.0).collect::<Vec<_>>(), kept.1)
    };
    let fields: Vec<u64> = first.iter().map(|n| n.0).collect();
    assert_eq!(trips(&mut farm), (fields.clone(), 0), "too steep a way");
    let (w, far, door) = (farm.sim.map().width, farm.middle, farm.door);
    let mean = |a: u32, b: u32| (a / w).midpoint(b / w) * w + (a % w).midpoint(b % w);
    let half = mean(farm.hearth, far);
    let field_to = |farm: &mut Farm, cell: u32| {
        let at = cell_centre(farm.sim.map(), cell as usize);
        let id = farm.field;
        farm.sim.with_ctx_for_tests(|_, ctx| {
            for f in ctx.land.fields.iter_mut().filter(|f| f.id == id) {
                f.rect.x = (at.0 * 100.0) as i32 - f.rect.w / 2;
                f.rect.y = (at.1 * 100.0) as i32 - f.rect.h / 2;
            }
        });
    };
    field_to(&mut farm, half);
    assert_eq!(trips(&mut farm), (fields.clone(), 1), "a nearer field");
    let (n, across) = (
        (500.0 / farm.sim.map().cell_size_m) as u32,
        far.abs_diff(farm.hearth) < w,
    );
    let aside = match across {
        true if farm.hearth / w > n => farm.hearth - n * w,
        true => farm.hearth + n * w,
        false if farm.hearth % w > n => farm.hearth - n,
        false => farm.hearth + n,
    };
    for (at, brings) in [(aside, 0), (door, 1)] {
        let home = cell_centre(farm.sim.map(), at as usize);
        let h = farm.household;
        farm.sim.with_ctx_for_tests(|pop, ctx| {
            let ours = pop.households.iter_mut().filter(|(_, x)| x.id == h);
            ours.for_each(|(_, x)| x.home = home);
            let ours = ctx.land.carts.list.iter_mut().filter(|c| c.owner == h);
            ours.for_each(|c| c.at = at);
        });
        assert_eq!(trips(&mut farm), (fields.clone(), brings), "a home moved");
    }
    field_to(&mut farm, far);
    let first = hauls(&mut farm, "as at first");

    // Two metres of water over every river, today: nobody wades, and carts never did.
    let dry = farm.sim.nav().travel_revision();
    let rivers: Vec<bool> = farm
        .sim
        .map()
        .water
        .iter()
        .map(|&w| w == WATER_RIVER)
        .collect();
    let deep = |river: &bool| if *river { 2.0 } else { 0.0 };
    farm.sim.with_ctx_for_tests(|_, ctx| {
        ctx.land.flood_depths = rivers.iter().map(deep).collect();
        ctx.land.flood_revision = ctx.land.flood_revision.wrapping_add(1);
    });
    farm.sim.lay_decks_for_tests();
    assert_ne!(farm.sim.nav().travel_revision(), dry, "walkers mind it");
    assert_eq!(hauls(&mut farm, "in flood"), first, "carts do not");
    survey(&mut farm);
    let same = hauls(&mut farm, "surveyed");
    assert_eq!(same, first, "a survey that finds nothing new");

    // A way eased, worked at until it is done.
    review(&mut farm);
    let ways = eased(&farm);
    assert!(!ways.is_empty(), "a way laid out");
    let begun = hauls(&mut farm, "a way only begun");
    assert_eq!(begun, same, "which takes no wheels yet");
    let h = farm.household;
    let who = farm.sim.people().household(h).expect("the family").members[0];
    let mut laid = same.clone();
    for hour in 0..400 {
        let left = farm.sim.with_ctx_for_tests(|pop, ctx| {
            let f = pop.way_facts_for_tests(ctx, h, who);
            f.map(|f| pop.way_work_for_tests(ctx, h, f.way, 1.0))
                .is_some()
        });
        if hour % 20 == 0 || !left {
            laid = hauls(&mut farm, "as a way is laid");
        }
        if !left {
            break;
        }
    }
    assert_ne!(laid, same, "the ground eased");

    // A trail trodden away from the ways, seen at the next survey.
    let (x, y) = (farm.hearth % w, farm.hearth / w);
    let trodden: Vec<u32> = (0..12).map(|k| (y + 3 + k) * w + x + 3 + k).collect();
    farm.sim.with_ctx_for_tests(|_, ctx| {
        let day = ctx.now.day_index();
        for _ in 0..200 {
            ctx.land.wear.walk(&trodden, day, &ctx.land_params.paths);
        }
    });
    assert_eq!(hauls(&mut farm, "trodden"), laid, "not yet surveyed");
    survey(&mut farm);
    let worn = hauls(&mut farm, "worn");
    let trail = |&c: &u32| farm.sim.land().wear.surveyed_trail(c as usize);
    assert!(trodden.iter().any(trail), "a trail is found");
    assert_ne!(worn, laid, "carts go on it");

    // A deck of logs over a river cell near by, and its fall.
    let near = |&c: &usize| {
        let c = c as u32;
        (c % w).abs_diff(x) < 100 && (c / w).abs_diff(y) < 100
    };
    let cell = (0..rivers.len()).filter(near).find(|&c| rivers[c]);
    let cell = cell.expect("a river near by") as u32;
    let system = farm
        .sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam");
    let system = system.expect("the core content has a log footbridge") as u16;
    let (id, now) = (farm.sim.allocate_id_for_tests(), farm.sim.now());
    farm.sim.with_ctx_for_tests(|_, ctx| {
        ctx.land.crossings.list.push(Crossing {
            id,
            system,
            banks: [cell - 1, cell + 1],
            cells: vec![cell],
            span_m: 4.0,
            members: 3,
            diameter_cm: 40.0,
            quality: 1.0,
            loss: 0.0,
            owner: CrossingOwner::Household(h),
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
    let decked = hauls(&mut farm, "a deck");
    assert_ne!(decked, worn, "a deck wide enough");
    farm.sim.with_ctx_for_tests(|_, ctx| {
        let c = ctx.land.crossings.list.iter_mut().find(|c| c.id == id);
        c.expect("the deck").state = CrossingState::Failed {
            day: now.day_index(),
            why: Collapse::Scour,
        };
        ctx.land.crossings.changed();
    });
    assert_ne!(hauls(&mut farm, "fallen"), decked, "and its fall");
}

/// The wage for reaping counts the harvest's carrying in the hours the work takes: with a cart at
/// the door an hour's reaping pays by as much more as the harvest takes fewer hours.
#[test]
fn a_reaper_is_paid_by_the_hours_the_cart_leaves_to_do() {
    let mut farm = row(141, 0.0);
    // A ripe crop near the end of its grace, short of hands, late sowing at no loss (as the
    // scenes of carrying have it), and the grain to pay.
    let rules = farm.sim.rules_mut_for_tests().expect("rules of its own");
    let crop = rules.people.farm.crop;
    rules.catalog.crops[crop].late_sowing_loss_per_day = 0.0;
    let rules = farm.sim.rules().clone();
    let crop = rules.catalog.crops[crop].clone();
    let day = farm.sim.now().day_index();
    let stood = (0.25 / crop.standing_loss_per_day - 1.5).floor() as i64;
    let (h, id) = (farm.household, farm.field);
    for f in farm.sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == id {
            f.stage = FieldStage::Sown;
            f.sown_day = day - i64::from(crop.grow_days) - stood;
            f.tended_h = (crop.tend_h_per_ha * f.area_ha()) as f32;
        }
    }
    for (_, x) in farm.sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores[crop.good] = 5000.0;
        }
    }
    let offer = |farm: &mut Farm| {
        farm.sim.people_mut_for_tests().forget_views();
        farm.sim
            .with_ctx_for_tests(|pop, ctx| pop.reap_offer_for_tests(ctx, h))
            .expect("it offers reaping")
            .1
    };
    let (foot_h, on_foot) = (rate(&mut farm), offer(&mut farm));
    give_cart(&mut farm);
    let (cart_h, by_cart) = (rate(&mut farm), offer(&mut farm));
    let f = farm.sim.land().field(id).cloned().expect("the field");
    let water = farm.sim.land().climatology.expected_crop_factor(
        rules.people.farm.crop,
        f64::from(f.need_mm),
        f64::from(f.got_mm),
    );
    let expected = f.expected_kg(&crop, day, water);
    let left = |carry: f64| f.remaining_work_h(&crop, day, expected, carry);
    eprintln!("an hour pays {on_foot:.4} kg on foot, {by_cart:.4} by cart");
    assert!(cart_h < foot_h, "{cart_h} against {foot_h}");
    assert!(
        (by_cart / on_foot - left(foot_h) / left(cart_h)).abs() < 1e-9,
        "{by_cart} against {on_foot}: {} h left, {} by cart",
        left(foot_h),
        left(cart_h)
    );
}

/// A family that knows no wheel wishes for no cart. Taught it, with an axe, it wants and keeps a
/// cart's timber while its harvests are worth one, and with the timber begins one at its door; a
/// strip's harvest, or one from beyond ground no cart passes, is worth none.
#[test]
fn a_cart_is_wished_for_only_by_those_who_know_it_and_whose_harvests_repay_it() {
    let good = |sim: &Sim, id: &str| {
        let goods = &sim.rules().catalog.goods;
        goods.iter().position(|d| d.id == id).expect("a good")
    };
    let set = |farm: &mut Farm, id: &str, kg: f64| {
        let g = good(&farm.sim, id);
        let h = farm.household;
        for (_, x) in farm.sim.people_mut_for_tests().households.iter_mut() {
            if x.id == h {
                x.stores[g] = kg;
            }
        }
    };
    let teach = |farm: &mut Farm| {
        let h = farm.household;
        let who = farm.sim.people().household(h).expect("the family").members[0];
        farm.sim
            .introduce_technique(who, "core:technique/wheel_and_axle", false)
            .expect("taught");
    };
    let mut farm = row(141, 0.0);
    let h = farm.household;
    let timber = good(&farm.sim, "core:good/timber");
    let def = farm.sim.rules().catalog.vehicles[handcart(&farm.sim)].clone();
    set(&mut farm, "core:good/axe", 2.0);
    set(&mut farm, "core:good/timber", 1000.0);
    review(&mut farm);
    assert!(farm.sim.land().carts.list.is_empty(), "nobody knows wheels");

    teach(&mut farm);
    set(&mut farm, "core:good/timber", 0.0);
    let (keep, cost) = farm.sim.with_ctx_for_tests(|pop, ctx| {
        (
            pop.keep_for_tests(ctx, h)[timber],
            pop.own_costs_for_tests(ctx, h)[timber],
        )
    });
    assert!(cost.is_some(), "timber can be had");
    assert!(keep >= def.material_kg, "{keep} kg of timber kept for it");
    review(&mut farm);
    assert!(farm.sim.land().carts.list.is_empty(), "none without timber");

    set(&mut farm, "core:good/timber", def.material_kg + 100.0);
    let (saves, _) = worth(&mut farm);
    review(&mut farm);
    let carts = &farm.sim.land().carts.list;
    assert_eq!(carts.len(), 1, "one begun");
    let c = &carts[0];
    assert_eq!((c.owner, c.at), (h, farm.door), "at its door");
    assert!(!c.made());
    eprintln!("a cart begun: {} h a year of {saves:.1}", c.saves_h_year);
    assert!(
        f64::from(c.saves_h_year) * def.life_years > def.labour_h,
        "worth its making: {c:?}"
    );
    assert!(
        f64::from(c.saves_h_year) <= saves + 1e-3,
        "and nothing but the hours it spares: {c:?} against {saves}"
    );

    for mut other in [row(10, 0.0), row(141, 0.4)] {
        teach(&mut other);
        set(&mut other, "core:good/axe", 2.0);
        set(&mut other, "core:good/timber", 1000.0);
        review(&mut other);
        assert!(other.sim.land().carts.list.is_empty(), "worth none");
    }
}

fn alike(a: &Sim, b: &Sim) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

/// A world saved with the harvest half brought home by cart, more of it than a cart brings in a
/// day, goes on alike.
#[test]
fn a_world_saved_in_the_midst_of_carting_goes_on_alike() {
    let (mut farm, way, home_way) = gentle(4.0 * SHEAVES_KG);
    lay(&mut farm.sim, &way, 2.0);
    lay(&mut farm.sim, &home_way, 2.0);
    give_cart(&mut farm);
    for _ in 0..12 * 24 {
        farm.sim.advance_minutes(60).expect("advances");
        if sheaves(&farm).1 > 0.0 {
            break;
        }
    }
    let (at, home) = sheaves(&farm);
    assert!(at > 0.0 && home > 0.0, "half carried: {at} and {home}");
    assert!(farm.sim.people().margins.carted_kg > 0.0, "by cart");
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut farm.sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "half",
    )
    .expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    alike(&farm.sim, &loaded);
    // Past a week, so the household's review comes round.
    for _ in 0..16 {
        farm.sim.advance_minutes(12 * 60).expect("advances");
        loaded.advance_minutes(12 * 60).expect("advances");
        alike(&farm.sim, &loaded);
    }
    assert!(sheaves(&farm).0 < at, "and the carrying went on");
}

/// Founders hold no cart and know no wheel: every household's weighing leaves the world to the
/// byte as it was.
#[test]
fn nothing_is_changed_where_nobody_holds_a_cart_or_knows_one() {
    let mut sim = world();
    sim.advance_minutes(3 * 24 * 60).expect("lives");
    let before = persist::encode_sections(&sim);
    let ids: Vec<PermanentId> = sim.people().households.iter().map(|(_, x)| x.id).collect();
    for id in ids {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_harvest_cart_for_tests(ctx, id));
    }
    let after = persist::encode_sections(&sim);
    assert_eq!(before.len(), after.len());
    for (x, y) in before.iter().zip(&after) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
    assert!(sim.land().carts.list.is_empty() && sim.land().ways.list.is_empty());
    let m = sim.people().margins;
    assert_eq!((m.carted_kg, m.carted_spared_h), (0.0, 0.0));
}
