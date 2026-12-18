//! Carrying the sheaves home, option (a) (the owner's choice of 2026-11-30, "go with your
//! recommendations on all four briefs"; `docs/briefs/carrying-sheaves.md`): a reaped field's
//! sheaves lie at the field until its people carry them home, `household.carry_kg` of sheaf a
//! load, walked there and back with `farm.carry_load_min` to load and set down each; only then
//! are they threshed. Scenes: a household carries a field about twenty minutes off in about the
//! hours its loads' walks take, and one beside its home in almost none; a world saved with the
//! sheaves half carried goes on alike; and a save from before carrying, without the field's
//! sheaves at home, loads with every reaped field's sheaves at home.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::{FieldStage, FieldTask};
use civ_schema::flatbuffers::{self, FlatBufferBuilder};
use civ_schema::save;
use civ_sim::persist::{self, agents};
use civ_sim::{NewWorld, Sim};
use civ_world::WATER_LAND;

const PRESET: &str = "core:worldgen/river_valley";
/// Grain on the reaped field, kilograms: 40 loads of 10 kg of emmer grain (20 kg of sheaf).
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

/// World 2's village. On world 3 the village's far bank, across the valley's river, was reached
/// only round where the river enters the map until that way was closed (§9, "A river entering
/// from beyond the map is not walked round"); with that land gone the sessions given to carrying
/// the field twenty minutes off came to 30.2 hours against the loads' 27.3, past the scene's
/// tenth. World 2's village reaches nearly all its map either way.
fn world() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Carrying".to_owned(),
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

fn dry(sim: &Sim, p: (f32, f32)) -> bool {
    let (w, h) = sim.map().extent_m();
    if !(p.0 > 0.0 && p.1 > 0.0 && f64::from(p.0) < w && f64::from(p.1) < h) {
        return false;
    }
    let cell = civ_agents::population::cell_of(sim.map(), p);
    sim.map().water[cell] == WATER_LAND && sim.nav().walkable(cell)
}

/// The walk from household `h`'s home to field `field`, minutes, as its people's decisions read
/// it.
fn walk(sim: &mut Sim, h: PermanentId, field: PermanentId) -> Option<f64> {
    sim.with_ctx_for_tests(|pop, ctx| pop.walk_to_field_for_tests(ctx, h, field))
}

/// The world with every field growing, sown today (so nobody else carries or threshes), and the
/// household with most people given a field of its own, reaped today with [`SHEAVES_KG`] of grain
/// in sheaves at the field: beside its home (`far` false), or about twenty minutes' walk off.
fn scene(far: bool) -> (Sim, PermanentId, PermanentId) {
    let mut sim = world();
    let day = sim.now().day_index();
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        f.stage = FieldStage::Sown;
        f.sown_day = day;
        f.work_h = 0.0;
        (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
    }
    let (h, home) = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| (x.members.len(), std::cmp::Reverse(x.id), x.home))
        .max_by_key(|&(n, id, _)| (n, id))
        .map(|(_, id, home)| (id.0, home))
        .expect("a household");
    let id = sim.allocate_id_for_tests();
    let now = sim.now();
    let crop = sim.rules().people.farm.crop as u16;
    // A field of the content's size (50 m square), placed below.
    let field = civ_land::Field {
        id,
        household: h,
        holder: civ_land::fields::Party::Household(h),
        lease: None,
        rect: civ_land::RectCm {
            x: 0,
            y: 0,
            w: 5000,
            h: 5000,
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
        sheaves_kg: SHEAVES_KG,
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
    };
    sim.land_mut_for_tests().fields.push(field);
    let place = |sim: &mut Sim, at: (f32, f32)| {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == id {
                f.rect.x = (at.0 * 100.0) as i32 - f.rect.w / 2;
                f.rect.y = (at.1 * 100.0) as i32 - f.rect.h / 2;
            }
        }
    };
    // The dry place whose walk is nearest the target: twenty minutes, or none at all.
    let target = if far { 20.0 } else { 0.0 };
    let mut best: Option<(f64, (f32, f32))> = None;
    let radii: Vec<f32> = if far {
        (6..=30).map(|k| 100.0 * k as f32).collect()
    } else {
        vec![30.0, 40.0, 50.0]
    };
    for r in radii {
        for k in 0..16 {
            let angle = k as f32 * std::f32::consts::TAU / 16.0;
            let at = (home.0 + r * angle.cos(), home.1 + r * angle.sin());
            if !dry(&sim, at) {
                continue;
            }
            place(&mut sim, at);
            if let Some(w) = walk(&mut sim, h, id)
                && best.is_none_or(|(b, _)| (w - target).abs() < (b - target).abs())
            {
                best = Some((w, at));
            }
        }
    }
    let (_, at) = best.expect("somewhere to put the field");
    place(&mut sim, at);
    sim.people_mut_for_tests().forget_views();
    (sim, h, id)
}

/// What the household's carrying came to: its walk to the field as its decisions read it, the
/// walks its carriers were seen to take there, the hours the sessions of carrying gave and the
/// grain carried; once the sheaves are all home or `days` have passed.
struct Carried {
    walk_min: f64,
    trips_min: Vec<f64>,
    given_h: f64,
    took_h: f64,
    carried_kg: f64,
    left_kg: f32,
    home_kg: f32,
}

fn carry(sim: &mut Sim, h: PermanentId, field: PermanentId, days: i64) -> Carried {
    let walk_min = walk(sim, h, field).expect("the field is in reach");
    let def = sim
        .rules()
        .catalog
        .index_of("core:activity/carry_sheaves")
        .expect("carrying sheaves is an activity");
    let carry_i = FieldTask::ALL
        .iter()
        .position(|&t| t == FieldTask::Carry)
        .expect("carrying is a task");
    let before = sim.people().margins;
    let mut trips: std::collections::BTreeMap<u64, f64> = Default::default();
    let at_field = |sim: &Sim| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .map(|f| (f.sheaves_kg, f.home_kg))
            .expect("the field")
    };
    for _ in 0..days * 24 * 6 {
        sim.advance_minutes(10).expect("advances");
        for (_, p) in sim.people().people.iter() {
            if p.household != h
                || usize::from(p.act.def) != def
                || p.act.target != civ_agents::person::Target::Field(field)
            {
                continue;
            }
            // Out to the field: the first walk of the session.
            if p.act.step == 0
                && let Some(t) = p.trip.as_ref()
            {
                trips.insert(t.id, f64::from(t.duration_minutes()));
            }
        }
        if at_field(sim).0 <= 0.0 {
            break;
        }
    }
    let after = sim.people().margins;
    let (left_kg, home_kg) = at_field(sim);
    Carried {
        walk_min,
        trips_min: trips.into_values().collect(),
        given_h: after.field_h[carry_i] - before.field_h[carry_i],
        took_h: after.carried_h - before.carried_h,
        carried_kg: after.carried_kg - before.carried_kg,
        left_kg,
        home_kg,
    }
}

/// Loads in `kg` of grain, and the minutes a load's walk there and back and its loading take at
/// a walk of `walk_min`.
fn loads_and_trip(sim: &Sim, kg: f64, walk_min: f64) -> (f64, f64) {
    let rules = sim.rules();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    let straw = crop.straw.map_or(0.0, |(_, k)| k);
    let grain_a_load = rules.people.household.carry_kg / (1.0 + straw);
    (
        kg / grain_a_load,
        2.0 * walk_min + rules.people.farm.carry_load_min,
    )
}

#[test]
fn a_field_twenty_minutes_off_is_carried_in_its_loads_walks_and_one_beside_home_in_almost_none() {
    let (mut sim, h, field) = scene(true);
    let far = carry(&mut sim, h, field, 12);
    // The same field beside the home.
    let (mut near_sim, h, field) = scene(false);
    let near = carry(&mut near_sim, h, field, 12);
    // The walk the carriers were seen to take (the decisions' when nobody was seen).
    let seen = if far.trips_min.is_empty() {
        far.walk_min
    } else {
        far.trips_min.iter().sum::<f64>() / far.trips_min.len() as f64
    };
    // The loads of the field's sheaves, each a walk there and back and its loading.
    let (loads, trip_min) = loads_and_trip(&sim, f64::from(SHEAVES_KG), seen);
    let expected = loads * trip_min / 60.0;
    eprintln!(
        "far: walk {:.1} min (seen {seen:.1} over {} trips), {loads:.0} loads, expected \
         {expected:.1} h, sessions gave {:.1} h, the loads took {:.1} h, {:.0} kg carried",
        far.walk_min,
        far.trips_min.len(),
        far.given_h,
        far.took_h,
        far.carried_kg
    );
    eprintln!(
        "near: walk {:.1} min, sessions gave {:.1} h, the loads took {:.1} h, {:.0} kg carried",
        near.walk_min, near.given_h, near.took_h, near.carried_kg
    );
    assert!(
        (17.0..=23.0).contains(&far.walk_min),
        "the field is about twenty minutes off: {}",
        far.walk_min
    );
    // The hours: the loads times a walk there and back and the loading, within 10 %, by the walk
    // they were seen to take; the sessions given to it and what the loads took alike.
    assert!(
        (far.given_h - expected).abs() <= 0.10 * expected,
        "the sessions gave {:.1} h against {expected:.1} h (beside home {:.1} h)",
        far.given_h,
        near.given_h
    );
    assert!(
        (far.took_h - expected).abs() <= 0.10 * expected,
        "carrying took {:.1} h against {expected:.1} h",
        far.took_h
    );
    assert_eq!(
        far.left_kg, 0.0,
        "all carried home: {} kg left",
        far.left_kg
    );
    assert!(
        (far.carried_kg - f64::from(SHEAVES_KG)).abs() < 1e-2,
        "{} kg carried",
        far.carried_kg
    );
    assert!(far.home_kg > 0.0, "and threshing waits on them at home");
    // The walks the carriers took match the walk their decisions read.
    assert!(!far.trips_min.is_empty(), "nobody was seen to walk there");
    assert!(
        (seen - far.walk_min).abs() <= 0.15 * far.walk_min,
        "walked {seen:.1} min against {:.1}",
        far.walk_min
    );

    // The same field beside the home costs almost nothing: its loading, and a few steps.
    assert!(near.walk_min < 2.0, "beside the home: {}", near.walk_min);
    assert_eq!(near.left_kg, 0.0, "all carried home");
    let (loads, trip_min) = loads_and_trip(&near_sim, f64::from(SHEAVES_KG), near.walk_min);
    let beside = loads * trip_min / 60.0;
    assert!(
        (near.took_h - beside).abs() <= 0.10 * beside,
        "{:.2} h against {beside:.2} h",
        near.took_h
    );
    assert!(
        near.given_h < 0.15 * far.given_h && near.took_h < 0.15 * far.took_h,
        "beside home {:.1} h against {:.1} h twenty minutes off",
        near.given_h,
        far.given_h
    );
}

/// The reaping wage a household short of hands offers for [`scene`]'s field made 2 ha of emmer
/// ripe and tended (sown late at no loss), its crop stood ripe all but a day and a half of its grace, and the grain to
/// pay held: the walk to it, the wage for an hour, and the custom's share (bid up by the days
/// stood) that wage is of what an hour of the work still needed brings, read with and without
/// the harvest's carrying home.
struct ReapWage {
    walk_min: f64,
    kg_per_hour: f64,
    share_carried: f64,
    share_uncarried: f64,
    bid: f64,
}

fn reap_wage(far: bool) -> ReapWage {
    let (mut sim, h, field) = scene(far);
    // The world begins on 1 March, so a crop ripe now was sown in the autumn, out of its window:
    // here late sowing costs nothing, so it stands as a timely crop would.
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let crop = rules.people.farm.crop;
        rules.catalog.crops[crop].late_sowing_loss_per_day = 0.0;
    }
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let day = sim.now().day_index();
    let stood = (0.25 / crop.standing_loss_per_day - 1.5).floor() as i64;
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == field {
            // 2 ha about the same centre, so the walk to it is the same.
            let (cx, cy) = (f.rect.x + f.rect.w / 2, f.rect.y + f.rect.h / 2);
            f.rect.w = 14_142;
            f.rect.h = 14_142;
            f.rect.x = cx - f.rect.w / 2;
            f.rect.y = cy - f.rect.h / 2;
            f.stage = FieldStage::Sown;
            f.sown_day = day - i64::from(crop.grow_days) - stood;
            f.work_h = 0.0;
            f.tended_h = (crop.tend_h_per_ha * f.area_ha()) as f32;
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
        }
    }
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h
            && let Some(kg) = x.stores.get_mut(crop.good)
        {
            *kg = 5000.0;
        }
    }
    sim.people_mut_for_tests().forget_views();
    let walk_min = walk(&mut sim, h, field).expect("the field is in reach");
    let (hours, kg_per_hour) = sim
        .with_ctx_for_tests(|pop, ctx| pop.reap_offer_for_tests(ctx, h))
        .expect("it offers reaping");
    assert!(hours >= 0.5, "{hours} hours offered");
    let f = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .cloned()
        .expect("the field");
    assert_eq!(f.task(&crop, day), Some(FieldTask::Reap), "it is ripe");
    let water = sim.land().climatology.expected_crop_factor(
        rules.people.farm.crop,
        f64::from(f.need_mm),
        f64::from(f.got_mm),
    );
    let expected = f.expected_kg(&crop, day, water);
    let carry = crop.carry_h_per_kg(
        rules.people.household.carry_kg,
        walk_min,
        rules.people.farm.carry_load_min,
    );
    let share =
        |carry: f64| kg_per_hour * f.remaining_work_h(&crop, day, expected, carry) / expected;
    let custom = rules.people.firm.wage_share;
    ReapWage {
        walk_min,
        kg_per_hour,
        share_carried: share(carry),
        share_uncarried: share(0.0),
        bid: (custom * (1.0 + civ_agents::population::HARVEST_BID_PER_DAY * stood as f64)).min(1.0),
    }
}

/// The reaping wage counts the harvest's carrying home (2026-12-01): the same ripe crop, short of
/// hands as long, is offered for at the custom's share bid up of what an hour of the work still
/// needed brings, its loads' walks counted, so a field twenty minutes off pays less an hour than
/// one beside the home. Before, both paid alike: the walk was priced only by each session's
/// discount.
#[test]
fn a_field_twenty_minutes_off_offers_less_an_hour_to_reap_than_one_beside_home() {
    let far = reap_wage(true);
    let near = reap_wage(false);
    eprintln!(
        "far: walk {:.1} min, {:.4} kg an hour, share {:.4} carried ({:.4} not), bid {:.4}; \
         near: walk {:.1} min, {:.4} kg an hour, share {:.4} carried ({:.4} not)",
        far.walk_min,
        far.kg_per_hour,
        far.share_carried,
        far.share_uncarried,
        far.bid,
        near.walk_min,
        near.kg_per_hour,
        near.share_carried,
        near.share_uncarried
    );
    assert!((17.0..=23.0).contains(&far.walk_min), "{}", far.walk_min);
    assert!(near.walk_min < 2.0, "{}", near.walk_min);
    // Each is the bid share of what an hour brings, its carrying counted.
    for w in [&far, &near] {
        assert!(
            (w.share_carried - w.bid).abs() < 1e-9,
            "a share of {} offered at {:.1} min, {} bid",
            w.share_carried,
            w.walk_min,
            w.bid
        );
    }
    // The far field pays less an hour: its loads' walks are hours the harvest still needs.
    assert!(
        far.kg_per_hour < 0.9 * near.kg_per_hour,
        "{:.4} kg an hour twenty minutes off against {:.4} beside home",
        far.kg_per_hour,
        near.kg_per_hour
    );
}

/// A world saved with the sheaves half carried, loaded, goes on alike in every section, and the
/// carrying goes on from where it was.
#[test]
fn a_world_saved_with_the_sheaves_half_carried_goes_on_alike() {
    let (mut sim, h, field) = scene(true);
    let half = |sim: &Sim| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .is_some_and(|f| f.home_kg > 0.0 && f.sheaves_kg > 0.0)
    };
    for _ in 0..12 * 24 {
        sim.advance_minutes(60).expect("advances");
        let f = sim
            .land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .expect("the field");
        if f.home_kg >= 0.3 * SHEAVES_KG {
            break;
        }
    }
    assert!(half(&sim), "half carried");
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "half").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let same = |a: &Sim, b: &Sim| {
        let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    same(&sim, &loaded);
    let f = |s: &Sim| {
        s.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .map(|f| (f.sheaves_kg, f.home_kg))
            .expect("the field")
    };
    assert_eq!(f(&loaded), f(&sim), "the sheaves at the field and at home");
    for _ in 0..4 {
        sim.advance_minutes(12 * 60).expect("advances");
        loaded.advance_minutes(12 * 60).expect("advances");
        same(&sim, &loaded);
    }
    // And the carrying went on in both.
    let (at, home) = f(&loaded);
    assert!(
        home > 0.3 * SHEAVES_KG || at <= 0.0,
        "carried on: {at} kg at the field, {home} at home"
    );
    let _ = h;
}

/// The observer reads where a reaped field's sheaves lie (wire 1.116, backlog E's observer
/// states): half carried, the fields frame gives all its unthreshed grain in `sheaves_kg`, as
/// before, and the half carried home in `home_kg`; the field's words say the same. Carried
/// whole, all of it is home; threshed, neither.
#[test]
fn the_fields_frame_says_how_much_of_a_half_carried_field_is_home() {
    let (mut sim, _, field) = scene(false);
    let read = |sim: &mut Sim| {
        let payload = civ_sim::frames::fields::fields_response(sim);
        let response =
            flatbuffers::root::<civ_schema::wire::Response>(&payload).expect("a response");
        let f = response
            .body_as_fields()
            .expect("fields")
            .fields()
            .expect("a list")
            .iter()
            .find(|f| f.id() == field.get())
            .expect("the field");
        (
            f.sheaves_kg(),
            f.home_kg(),
            f.status().unwrap_or_default().to_owned(),
        )
    };
    let set = |sim: &mut Sim, at: f32, home: f32| {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == field {
                (f.sheaves_kg, f.home_kg) = (at, home);
            }
        }
    };
    // Reaped, none carried yet.
    assert_eq!(read(&mut sim).0, SHEAVES_KG);
    assert_eq!(read(&mut sim).1, 0.0);
    // Half carried: 200 kg at the field, 200 kg home.
    set(&mut sim, SHEAVES_KG / 2.0, SHEAVES_KG / 2.0);
    let (unthreshed, home, words) = read(&mut sim);
    assert_eq!((unthreshed, home), (SHEAVES_KG, SHEAVES_KG / 2.0));
    assert_eq!(unthreshed - home, SHEAVES_KG / 2.0, "at the field");
    assert!(
        words.contains("200 kg of sheaves to carry home, 200 kg home to thresh"),
        "{words}"
    );
    // All carried.
    set(&mut sim, 0.0, SHEAVES_KG);
    assert_eq!(read(&mut sim).0, SHEAVES_KG);
    assert_eq!(read(&mut sim).1, SHEAVES_KG);
    // Threshed.
    set(&mut sim, 0.0, 0.0);
    assert_eq!(read(&mut sim).0, 0.0);
    assert_eq!(read(&mut sim).1, 0.0);
}

/// The fields section re-encoded as a save from before carrying wrote it: no sheaves at home
/// and no word that they are known.
fn fields_before_carrying(bytes: &[u8]) -> Vec<u8> {
    let root = flatbuffers::root::<save::Fields>(bytes).expect("fields root");
    let mut fbb = FlatBufferBuilder::new();
    let crops: Vec<_> = root
        .crops()
        .map(|c| c.iter().map(|s| fbb.create_string(s)).collect())
        .unwrap_or_default();
    let crops = fbb.create_vector(&crops);
    let mut list = Vec::new();
    for f in root.fields().expect("fields") {
        let record: Vec<save::HarvestRecord> = f
            .record()
            .map(|r| r.iter().copied().collect())
            .unwrap_or_default();
        let record = fbb.create_vector(&record);
        list.push(save::Field::create(
            &mut fbb,
            &save::FieldArgs {
                id: f.id(),
                household: f.household(),
                x_cm: f.x_cm(),
                y_cm: f.y_cm(),
                w_cm: f.w_cm(),
                h_cm: f.h_cm(),
                crop: f.crop(),
                stage: f.stage(),
                stage_since: f.stage_since(),
                work_h: f.work_h(),
                tended_h: f.tended_h(),
                ground: f.ground(),
                sown_day: f.sown_day(),
                sheaves_kg: f.sheaves_kg(),
                harvests: f.harvests(),
                clear_h_per_ha: f.clear_h_per_ha(),
                broken: f.broken(),
                holder: f.holder(),
                holder_settlement: f.holder_settlement(),
                leased: f.leased(),
                lease_since: f.lease_since(),
                lease_until: f.lease_until(),
                lease_share: f.lease_share(),
                water_mm: f.water_mm(),
                need_mm: f.need_mm(),
                got_mm: f.got_mm(),
                fast_n: f.fast_n(),
                slow_n: f.slow_n(),
                supply_n: f.supply_n(),
                record: Some(record),
                last_flood_depth_cm: f.last_flood_depth_cm(),
                submerged_days: f.submerged_days(),
                reserved: f.reserved(),
                left_by: f.left_by(),
                home_known: false,
                home_kg: 0.0,
                // Nor anything written since (schema 229's sown shares): whole.
                ..Default::default()
            },
        ));
    }
    let list = fbb.create_vector(&list);
    let out = save::Fields::create(
        &mut fbb,
        &save::FieldsArgs {
            crops: Some(crops),
            fields: Some(list),
        },
    );
    fbb.finish(out, None);
    fbb.finished_data().to_vec()
}

/// A save from before carrying, hand-built without the field's sheaves at home: every reaped
/// field's sheaves load as at home (they were threshed there), so nothing reaped is carried
/// again, and they are threshed.
#[test]
fn a_save_from_before_carrying_loads_every_reaped_fields_sheaves_at_home() {
    let (mut sim, h, field) = scene(true);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "now").expect("saves");
    let info =
        commons_persist::SnapshotReader::open_file(&saved.path, commons_persist::Limits::default())
            .expect("opens")
            .info()
            .clone();
    let mut sections = persist::encode_sections(&sim);
    let fields = sections
        .iter_mut()
        .find(|s| s.tag == agents::SECTION_FIELDS)
        .expect("the fields section");
    let old = fields_before_carrying(&fields.bytes);
    let root = flatbuffers::root::<save::Fields>(&old).expect("fields root");
    assert!(
        root.fields()
            .expect("fields")
            .iter()
            .all(|f| !f.home_known() && f.home_kg() == 0.0),
        "written as before carrying"
    );
    fields.bytes = old;
    let old_dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let path = commons_persist::publish_file(
        old_dir.path(),
        "g0000000001-manual.tcesave",
        &info,
        &sections,
        commons_persist::DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    let mut loaded = persist::load(&path, content()).expect("the older save loads");
    let f = loaded
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .cloned()
        .expect("the field");
    assert_eq!((f.sheaves_kg, f.home_kg), (0.0, SHEAVES_KG), "at home");
    let crop = loaded.rules().catalog.crops[usize::from(f.crop)].clone();
    let day = loaded.now().day_index();
    assert_eq!(f.task(&crop, day), Some(FieldTask::Thresh));
    // Every other field as it was.
    for (a, b) in sim.land().fields.iter().zip(&loaded.land().fields) {
        if a.id != field {
            assert_eq!(a, b);
        }
    }
    // Saved again, it keeps them at home; and its people thresh them, carrying nothing.
    let again = persist::save(
        &mut loaded,
        &saves,
        commons_persist::SaveKind::Manual,
        "again",
    )
    .expect("resaves");
    let reloaded = persist::load(&again.path, content()).expect("loads");
    assert_eq!(reloaded.land().fields, loaded.land().fields);
    let before = loaded.people().margins;
    for _ in 0..6 {
        loaded.advance_minutes(24 * 60).expect("advances");
    }
    let after = loaded.people().margins;
    assert_eq!(after.carried_kg, before.carried_kg, "nothing carried again");
    let f = loaded
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .expect("the field");
    assert!(
        f.home_kg < SHEAVES_KG || f.stage == FieldStage::Fallow,
        "threshed: {} kg left",
        f.home_kg
    );
    let _ = h;
}
