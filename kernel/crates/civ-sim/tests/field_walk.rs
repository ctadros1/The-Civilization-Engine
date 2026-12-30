//! A field's walk (plan §8 37, seventh; §9 "Elmbank's newcomers sowed half"): the content
//! authors the farthest walk to a field (`farm.max_walk_minutes`). The land review gives ground
//! only within it of the taker's home, and new fields are marked out only within it. Ground a
//! household already holds beyond it stays workable, at its walk's cost and after the ground near
//! home, until near ground replaces it: until the ground it holds within the walk is as much as
//! it needs, as the land review reckons need (the owner's decision of 2026-12-17). A household
//! whose ground lies beyond the walk weighs new ground against its near ground alone, so breaks
//! ground near home; a crop already standing beyond the walk is still reaped.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::population;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::{FieldStage, Party, RectCm};
use civ_sim::{NewWorld, Sim};
use civ_world::nav::TravelField;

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

fn new_world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Walk".to_owned(),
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

/// A world of seed 3 lived until its households hold fields and the window for preparing ground
/// is open.
fn in_the_window() -> Sim {
    let mut sim = new_world(3);
    let rules = sim.rules().clone();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    for _ in 0..400 {
        let day = sim.now().day_index();
        if crop.can_prepare(day) && !sim.land().fields.is_empty() {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    assert!(
        crop.can_prepare(sim.now().day_index()),
        "the window is open"
    );
    sim
}

/// The longest walk to a field, seconds.
fn field_walk_s(sim: &Sim) -> f32 {
    (sim.rules().people.farm.max_walk_minutes * 60.0) as f32
}

/// The walks from the settlement's hearth, on the trails as they lie, as far as four fields'
/// walks.
fn hearth_walks(sim: &Sim) -> TravelField {
    let (map, nav, land) = (sim.map(), sim.nav(), sim.land());
    let hearth = land.settlements.first().expect("a settlement").hearth_m;
    let trail = |c: usize| land.wear.factor(c);
    nav.travel_field(
        &map.elevation,
        population::cell_of(map, hearth),
        4.0 * field_walk_s(sim),
        &trail,
    )
}

/// A square of `ha` hectares of breakable ground two to three and a half fields' walks from the
/// hearth: beyond a field's walk, within the walks a decision reads.
fn far_ground(sim: &Sim, ha: f64) -> RectCm {
    ground_between(sim, ha, 2.0, 3.5)
}

/// A square of `ha` hectares centred on breakable ground a fifth to three fifths of a field's
/// walk from the hearth: well within it.
fn near_ground(sim: &Sim, ha: f64) -> RectCm {
    ground_between(sim, ha, 0.2, 0.6)
}

/// A square of `ha` hectares centred on the breakable cell of lowest index between `lo` and `hi`
/// fields' walks from the hearth.
fn ground_between(sim: &Sim, ha: f64, lo: f32, hi: f32) -> RectCm {
    let (map, nav, land, rules) = (sim.map(), sim.nav(), sim.land(), sim.rules());
    let max_s = field_walk_s(sim);
    let breakable = |c: usize| {
        let p = land.patches.of_cell(c, map.width);
        map.water[c] == civ_world::WATER_LAND
            && nav.walkable(c)
            && land
                .patches
                .class
                .get(p)
                .and_then(|&k| rules.land.habitats.get(usize::from(k)))
                .is_some_and(|h| h.arable)
    };
    let reach = hearth_walks(sim);
    let cell = reach
        .iter()
        .filter(|&(c, t)| t >= lo * max_s && t <= hi * max_s && breakable(c))
        .map(|(c, _)| c)
        .min()
        .expect("breakable ground at that walk");
    let (x, y) = population::cell_centre(map, cell);
    let side_cm = ((ha * 10_000.0).sqrt() * 100.0).round() as i32;
    RectCm {
        x: (x * 100.0) as i32 - side_cm / 2,
        y: (y * 100.0) as i32 - side_cm / 2,
        w: side_cm,
        h: side_cm,
    }
}

/// The walk to `rect` from the hearth, seconds (`None` beyond four fields' walks).
fn walk_to(sim: &Sim, rect: &RectCm) -> Option<f32> {
    hearth_walks(sim).seconds_to(population::cell_of(sim.map(), rect.centre_m()))
}

/// The area a household of `members` plans to crop, hectares, at the yield its world's fields
/// are expected to give.
fn need_ha(sim: &Sim, members: usize) -> f64 {
    let rules = sim.rules();
    let ci = rules.people.farm.crop;
    let crop = &rules.catalog.crops[ci];
    let kcal = rules.catalog.goods[crop.good].kcal_per_kg;
    let day = sim.now().day_index();
    let expected = civ_agents::farm::expected_yield_kg_ha(sim.land().fields.iter(), crop, ci, day);
    civ_agents::farm::need_area_ha(members, &rules.people, crop, kcal, expected)
}

/// The household holding a field with the lowest id, its member count, another household, and
/// its field with the lowest id.
fn a_household_and_another(sim: &Sim) -> (PermanentId, usize, PermanentId, PermanentId) {
    let pop = sim.people();
    let (field, hh) = sim
        .land()
        .fields
        .iter()
        .filter(|f| pop.household(f.household).is_some())
        .map(|f| (f.id, f.household))
        .min()
        .expect("a household holds a field");
    let members = pop.household(hh).expect("household").members.len();
    let other = pop
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.id != hh && !h.members.is_empty())
        .map(|h| h.id)
        .min()
        .expect("another household");
    (hh, members, other, field)
}

/// Gives `field` to household `hh` alone, lying on `rect`, and every other field it holds or
/// works to `other`.
fn only_ground(
    sim: &mut Sim,
    hh: PermanentId,
    other: PermanentId,
    field: PermanentId,
    rect: RectCm,
) {
    for f in &mut sim.land_mut_for_tests().fields {
        if f.id == field {
            f.rect = rect;
            f.household = hh;
            f.holder = Party::Household(hh);
            f.lease = None;
        } else if f.household == hh || f.holder == Party::Household(hh) {
            f.household = other;
            f.holder = Party::Household(other);
            f.lease = None;
        }
    }
}

/// Gives household `hh` the fields `ground` alone, each lying on its square as broken fallow,
/// with seed for three times `need` hectares, and every other field it holds or works to `other`.
fn holding(
    sim: &mut Sim,
    (hh, other): (PermanentId, PermanentId),
    ground: &[(PermanentId, RectCm)],
    need: f64,
) {
    for f in &mut sim.land_mut_for_tests().fields {
        if let Some(&(_, rect)) = ground.iter().find(|g| g.0 == f.id) {
            f.rect = rect;
            f.household = hh;
            f.holder = Party::Household(hh);
            f.lease = None;
            f.stage = FieldStage::Fallow;
            f.broken = true;
            f.work_h = 0.0;
        } else if f.household == hh || f.holder == Party::Household(hh) {
            f.household = other;
            f.holder = Party::Household(other);
            f.lease = None;
        }
    }
    let rules = sim.rules().clone();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[crop.seed_good] = 3.0 * need * crop.seed_kg_per_ha;
        }
    }
}

/// The field with the lowest id but `not`.
fn another_field(sim: &Sim, not: PermanentId) -> PermanentId {
    sim.land()
        .fields
        .iter()
        .map(|f| f.id)
        .filter(|&id| id != not)
        .min()
        .expect("another field")
}

/// Field `id`'s stage and hours of work.
fn worked(sim: &Sim, id: PermanentId) -> (FieldStage, f32) {
    let f = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == id)
        .expect("the field");
    (f.stage, f.work_h)
}

/// Whether field `id` has been worked: begun, prepared or sown.
fn begun(sim: &Sim, id: PermanentId) -> bool {
    let (stage, work_h) = worked(sim, id);
    stage != FieldStage::Fallow || work_h > 0.0
}

/// Elmbank's newcomers (§9, 2026-12-10): a household whose only ground lies beyond a field's
/// walk, more than it needs, with the seed to sow it, in the sowing season. Under the bar first
/// built it left that ground unworked and broke ground near home. Under the owner's decision of
/// 2026-12-17 the far ground, not yet replaced, is worked at its walk's cost, and in the season
/// it is sown before any ground near home is broken to replace it: breaking new ground instead
/// would forfeit the season's crop on ground already broken (the Elmbank replay of 2026-12-16).
#[test]
fn ground_held_beyond_a_field_s_walk_is_worked_before_ground_near_home_is_broken() {
    let mut sim = in_the_window();
    let (hh, members, other, far) = a_household_and_another(&sim);
    let need = need_ha(&sim, members);
    let rect = far_ground(&sim, 1.5 * need);
    holding(&mut sim, (hh, other), &[(far, rect)], need);
    let max_s = field_walk_s(&sim);
    let far_walk = walk_to(&sim, &rect).expect("the far ground is in a decision's reach");
    assert!(
        far_walk > max_s,
        "the far ground lies beyond a field's walk"
    );
    let before: Vec<PermanentId> = sim.land().fields.iter().map(|f| f.id).collect();
    sim.advance_minutes(20 * 24 * 60).expect("advances");
    let (stage, work_h) = worked(&sim, far);
    assert!(
        work_h > 0.0 || stage != FieldStage::Fallow,
        "ground held {:.0} minutes' walk away, not yet replaced, was left unworked",
        far_walk / 60.0
    );
    assert_ne!(stage, FieldStage::Sown, "the far ground is still to sow");
    let new: Vec<(PermanentId, Option<f32>)> = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household == hh && !before.contains(&f.id))
        .map(|f| (f.id, walk_to(&sim, &f.rect)))
        .collect();
    assert!(
        new.is_empty(),
        "new ground broken while ground held beyond a field's walk was unsown: {new:?}"
    );
}

/// The owner's decision of 2026-12-17: ground a household holds beyond a field's walk stays
/// workable until near ground replaces it. Holding no ground near home, it sows the far ground
/// when the sowing comes; given ground near home short of its need, it works that first and the
/// far ground after.
#[test]
fn far_ground_is_sown_while_no_near_ground_is_held_and_near_ground_is_worked_first() {
    // Holding no ground near home, with the far ground dug and the sowing come.
    let mut sim = in_the_window();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let (hh, members, other, far) = a_household_and_another(&sim);
    let need = need_ha(&sim, members);
    let rect = far_ground(&sim, need);
    holding(&mut sim, (hh, other), &[(far, rect)], need);
    for f in &mut sim.land_mut_for_tests().fields {
        if f.id == far {
            f.stage = FieldStage::Prepared;
        }
    }
    while !crop.can_sow(sim.now().day_index()) {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let max_s = field_walk_s(&sim);
    let far_walk = walk_to(&sim, &rect).expect("in reach");
    assert!(far_walk > max_s, "beyond a field's walk");
    let near_held = |sim: &Sim| -> f64 {
        sim.land()
            .fields
            .iter()
            .filter(|f| f.household == hh && walk_to(sim, &f.rect).is_some_and(|s| s <= max_s))
            .map(|f| f.rect.area_ha())
            .sum()
    };
    let mut sown_day = None;
    for _ in 0..20 {
        if worked(&sim, far).0 == FieldStage::Sown {
            sown_day = Some(sim.now().day_index());
            break;
        }
        assert!(
            near_held(&sim) < need,
            "near ground as much as it needs came first"
        );
        sim.advance_minutes(24 * 60).expect("advances");
    }
    assert!(
        sown_day.is_some(),
        "dug ground {:.0} minutes' walk away, with no near ground to replace it, went unsown: {:?}",
        far_walk / 60.0,
        worked(&sim, far)
    );

    // Given a field near home, short of its need, beside the far ground: the near field first.
    let mut sim = in_the_window();
    let (hh, members, other, far) = a_household_and_another(&sim);
    let need = need_ha(&sim, members);
    let near = another_field(&sim, far);
    let near_rect = near_ground(&sim, 0.25);
    let far_rect = far_ground(&sim, 1.5 * need);
    assert!(0.25 < need, "the near field is short of its need");
    holding(
        &mut sim,
        (hh, other),
        &[(far, far_rect), (near, near_rect)],
        need,
    );
    let max_s = field_walk_s(&sim);
    assert!(walk_to(&sim, &near_rect).is_some_and(|s| s <= max_s));
    assert!(walk_to(&sim, &far_rect).is_some_and(|s| s > max_s));
    let mut first: (Option<i64>, Option<i64>) = (None, None);
    let mut near_dug = None;
    for _ in 0..30 * 24 {
        let hour = sim.now().minutes() / 60;
        if first.0.is_none() && begun(&sim, near) {
            first.0 = Some(hour);
        }
        if near_dug.is_none() && worked(&sim, near).0 != FieldStage::Fallow {
            near_dug = Some(hour);
        }
        if first.1.is_none() && begun(&sim, far) {
            first.1 = Some(hour);
        }
        if first.1.is_some() {
            break;
        }
        sim.advance_minutes(60).expect("advances");
    }
    let (Some(near_from), Some(far_from)) = first else {
        panic!("the near and far ground were not both worked in 30 days: {first:?}");
    };
    assert!(
        near_from <= far_from && near_dug.is_some_and(|h| h <= far_from),
        "the far ground was worked from hour {far_from} before the near field was dug \
         (worked from hour {near_from}, dug at {near_dug:?})"
    );
}

/// Once the ground a household holds within a field's walk is as much as it needs, as the land
/// review reckons need, near ground has replaced the ground beyond the walk: that ground is
/// neither prepared nor sown, and the near ground is worked.
#[test]
fn ground_beyond_a_field_s_walk_rests_once_near_ground_replaces_it() {
    let mut sim = in_the_window();
    let (hh, members, other, far) = a_household_and_another(&sim);
    let need = need_ha(&sim, members);
    let near = another_field(&sim, far);
    let near_rect = near_ground(&sim, 1.5 * need);
    let far_rect = far_ground(&sim, need);
    holding(
        &mut sim,
        (hh, other),
        &[(far, far_rect), (near, near_rect)],
        need,
    );
    let max_s = field_walk_s(&sim);
    assert!(walk_to(&sim, &near_rect).is_some_and(|s| s <= max_s));
    let far_walk = walk_to(&sim, &far_rect).expect("in reach");
    assert!(far_walk > max_s, "beyond a field's walk");
    sim.advance_minutes(20 * 24 * 60).expect("advances");
    let (stage, work_h) = worked(&sim, far);
    assert!(
        stage == FieldStage::Fallow && work_h <= 0.0,
        "ground {:.0} minutes' walk away, replaced by near ground, was worked: {stage:?}, \
         {work_h:.1} h",
        far_walk / 60.0
    );
    assert!(begun(&sim, near), "the near ground was not worked");
}

/// Reaping is excepted: a crop already standing beyond a field's walk is still brought in.
#[test]
fn a_crop_standing_beyond_a_field_s_walk_is_still_reaped() {
    let mut sim = in_the_window();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let (hh, _, other, far) = a_household_and_another(&sim);
    let rect = far_ground(&sim, 0.25);
    only_ground(&mut sim, hh, other, far, rect);
    let day = sim.now().day_index();
    for f in &mut sim.land_mut_for_tests().fields {
        if f.id == far {
            f.stage = FieldStage::Sown;
            f.broken = true;
            f.work_h = 0.0;
            f.sown_day = day - i64::from(crop.grow_days);
            f.tended_h = (crop.tend_h_per_ha * f.rect.area_ha()) as f32;
            (f.need_mm, f.got_mm) = (300.0, 300.0);
        }
    }
    let far_walk = walk_to(&sim, &rect).expect("the far ground is in a decision's reach");
    assert!(far_walk > field_walk_s(&sim), "beyond a field's walk");
    sim.advance_minutes(10 * 24 * 60).expect("advances");
    let f = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == far)
        .expect("the far field");
    assert!(
        f.stage != FieldStage::Sown || f.work_h > 0.0,
        "a ripe crop {:.0} minutes' walk away was left standing",
        far_walk / 60.0
    );
    assert_eq!(f.household, hh, "still its household's");
}

/// Sets the review to the coming midnight and lives until just past it, with `setup` done just
/// before, when nobody is in the fields.
fn review_after(sim: &mut Sim, setup: impl FnOnce(&mut Sim)) {
    let day = sim.now().day_index();
    sim.regime_mut_for_tests().review_day = ((day + 1).rem_euclid(365)) as u16;
    let to_midnight = 24 * 60 - sim.now().minute_of_day();
    sim.advance_minutes(to_midnight - 1).expect("advances");
    setup(sim);
    sim.advance_minutes(2).expect("the review comes");
}

/// The land review gives households short of land the vacant ground nearest home, but none
/// beyond a field's walk: Elmbank's newcomers were given the fields of settlements the exodus
/// left, 5 to 15 km away.
#[test]
fn the_land_review_gives_no_vacant_ground_beyond_a_field_s_walk() {
    let mut sim = new_world(3);
    for _ in 0..40 {
        if sim.land().fields.len() >= 4 {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    assert!(sim.land().fields.len() >= 4, "fields to review");
    let far = sim.land().fields[0].id;
    let rect = far_ground(&sim, 0.25);
    // A household that is no more.
    let gone = PermanentId::from_raw(u64::MAX / 2).expect("an id");
    assert!(sim.people().household(gone).is_none());
    review_after(&mut sim, |sim| {
        for f in &mut sim.land_mut_for_tests().fields {
            f.stage = FieldStage::Fallow;
            f.work_h = 0.0;
            f.tended_h = 0.0;
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
            f.household = gone;
            f.holder = Party::Household(gone);
            f.lease = None;
            f.reserved = None;
            if f.id == far {
                f.rect = rect;
            }
        }
    });
    let max_s = field_walk_s(&sim);
    let far_walk = walk_to(&sim, &rect).expect("in reach");
    assert!(far_walk > max_s, "beyond a field's walk");
    let pop = sim.people();
    let taken = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.id != far && pop.household(f.household).is_some())
        .count();
    assert!(taken > 0, "the vacant ground near home was given");
    let f = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == far)
        .expect("the far field");
    assert_eq!(
        (f.household, f.holder),
        (gone, Party::Household(gone)),
        "vacant ground {:.0} minutes' walk away was given",
        far_walk / 60.0
    );
}
