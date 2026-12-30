//! A second crop beside the grain (slice B20c; `docs/briefs/wave-d-prep.md`): people whose start
//! names a pulse bring seed for it, and as the season opens a household turns to it whole fields
//! up to its share, of the ground it would crop with the grain, where the grain was reaped last;
//! never ground it would rest, new ground, or ground that gave it at its last harvest. Hungry people
//! do not eat the seed they mean to sow. A world without such a start holds, prices and grows none.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::farm;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::{Field, FieldSoil, FieldStage, HarvestRecord, Limit, Party, RectCm};
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};
use commons_persist::{SaveDir, SaveKind};

const START: &str = "core:start/pulses";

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

fn world(start: &str) -> Sim {
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Second crop".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: false,
            regime_id: String::new(),
            start_id: start.to_owned(),
            cultures: Vec::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert!(sim.founding_problem().is_none(), "both groups settle");
    sim
}

/// The content's lentil crop, by index, and the good its seed is kept as.
fn lentil() -> (usize, usize) {
    let crops = &content().catalog.crops;
    let ci = crops
        .iter()
        .position(|c| c.id == "core:crop/lentil")
        .expect("lentils");
    (ci, crops[ci].seed_good)
}

/// The hectares of whole fields a household of `members` may put under its second crop.
fn share_ha(sim: &Sim, members: usize) -> f64 {
    let (params, catalog) = (&sim.rules().people, &sim.rules().catalog);
    let second = params.farm.second[0];
    let crop = &catalog.crops[second.crop];
    let kcal = catalog.goods[crop.good].kcal_per_kg;
    let ha = farm::second_share_ha(members, params, crop, kcal, second.share);
    farm::whole_fields_ha(ha, params)
}

/// The largest household, and how many people it has.
fn largest(sim: &Sim) -> (PermanentId, usize) {
    sim.people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement.is_some())
        .map(|(_, x)| (x.id, x.members.len()))
        .max_by_key(|&(id, n)| (n, std::cmp::Reverse(id)))
        .expect("a household")
}

/// A field household `who` may crop, at its home, that gave `given` kilograms a hectare of the
/// grain last year; with none, new ground broken and never cropped.
fn field(sim: &mut Sim, who: PermanentId, given: Option<f32>) -> Field {
    let id = sim.allocate_id_for_tests();
    let home = sim.people().household(who).expect("the household").home;
    let side = (sim.rules().people.farm.field_m * 100.0) as i32;
    let year = civ_land::calendar_year(sim.now().day_index()) - 1;
    let mut soil = FieldSoil::native(&sim.rules().land.soil, 1.0);
    soil.record = given
        .map(|kg_per_ha| HarvestRecord {
            year,
            kg_per_ha,
            limit: Limit::Season,
            sown_share: 1.0,
            crop: sim.rules().people.farm.crop as u16,
        })
        .into_iter()
        .collect();
    Field {
        id,
        household: who,
        holder: Party::Household(who),
        lease: None,
        rect: RectCm {
            x: (home.0 * 100.0) as i32 - side / 2,
            y: (home.1 * 100.0) as i32 - side / 2,
            w: side,
            h: side,
        },
        crop: sim.rules().people.farm.crop as u16,
        stage: FieldStage::Fallow,
        stage_since: sim.now(),
        work_h: 0.0,
        tended_h: 0.0,
        ground: 1.0,
        clear_h_per_ha: 0.0,
        broken: true,
        sown_day: 0,
        sown_share: 1.0,
        sheaves_kg: 0.0,
        home_kg: 0.0,
        harvests: u16::from(given.is_some()),
        water_mm: 0.0,
        need_mm: 0.0,
        got_mm: 0.0,
        soil,
        last_flood_depth_cm: 0,
        submerged_days: 0,
        reserved: None,
        left_by: None,
    }
}

/// `n` fields for household `who`, each having given a little less than the one before it: their
/// ids, best first.
fn give_fields(sim: &mut Sim, who: PermanentId, n: usize) -> Vec<PermanentId> {
    let fields: Vec<Field> = (0..n)
        .map(|i| field(sim, who, Some(1100.0 - 10.0 * i as f32)))
        .collect();
    let ids = fields.iter().map(|f| f.id).collect();
    sim.land_mut_for_tests().fields.extend(fields);
    ids
}

fn turn(sim: &mut Sim) {
    sim.with_ctx_for_tests(|pop, ctx| pop.turn_fields_for_tests(ctx));
}

/// The fields under lentils now, by id.
fn under(sim: &Sim) -> Vec<PermanentId> {
    let ci = lentil().0;
    sim.land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| f.id)
        .collect()
}

/// Founders of the start hold what the same seed's founders without it hold, and seed lentils for
/// the whole fields of their share, a further year in store allowed for; no lentils to eat.
#[test]
fn founders_bring_seed_for_their_second_crop_and_nothing_else() {
    let (plain, sim) = (world(""), world(START));
    let (ci, seed) = lentil();
    assert!(plain.rules().people.farm.second.is_empty());
    let second = &sim.rules().people.farm.second;
    assert_eq!(second.iter().map(|s| s.crop).collect::<Vec<_>>(), [ci]);
    let rate = sim.rules().catalog.crops[ci].seed_kg_per_ha;
    let mut bring = 0;
    for (_, x) in sim.people().households.iter() {
        let y = plain.people().household(x.id).expect("the same household");
        assert_eq!((&x.members, x.home), (&y.members, y.home));
        for (g, (a, b)) in x.stores.iter().zip(&y.stores).enumerate() {
            if g != seed {
                assert_eq!(a, b, "good {g} of {} people", x.members.len());
            }
        }
        assert_eq!(y.stores[seed], 0.0);
        let sows = share_ha(&sim, x.members.len()) * rate;
        let held = x.stores[seed];
        assert!(
            held >= sows && held <= 1.6 * sows,
            "{} people bring {held} kg for ground that asks {sows}",
            x.members.len()
        );
        bring += usize::from(held > 0.0);
    }
    assert!(bring > 0, "some household's share is a field or more");
    assert!(sim.land().fields.is_empty(), "no ground comes with it");
}

/// With ground enough that has borne the grain, a household turns its share in whole fields: the
/// last of those it would crop with the grain, not the poorer ones it would rest, nor ground no
/// crop was reaped from. The year after, with lentils reaped there, that ground is the grain's
/// again and other ground is turned.
#[test]
fn a_household_turns_its_share_of_the_ground_it_would_crop_and_other_ground_the_year_after() {
    let mut sim = world(START);
    let (ci, _) = lentil();
    let (who, members) = largest(&sim);
    let field_ha = sim.rules().people.farm.field_ha();
    let want = (share_ha(&sim, members) / field_ha).round() as usize;
    assert!(want >= 1, "{members} people grow a field of it");
    let ids = give_fields(&mut sim, who, 4 * members);
    // New ground, better than any, broken and never cropped.
    let mut new = field(&mut sim, who, None);
    new.ground = 2.0;
    let new_id = new.id;
    sim.land_mut_for_tests().fields.push(new);

    // Its plan of the grain, best first until it grows what they need.
    let (params, catalog) = (&sim.rules().people, &sim.rules().catalog);
    let emmer = &catalog.crops[params.farm.crop];
    let need = farm::need_grain_kg(members, params, catalog.goods[emmer.good].kcal_per_kg);
    let year = civ_land::calendar_year(sim.now().day_index());
    let mut by_yield: Vec<(f64, PermanentId)> = sim
        .land()
        .fields
        .iter()
        .map(|f| (f.expected_kg_per_ha(emmer, year), f.id))
        .collect();
    by_yield.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut grown = 0.0;
    let plan: Vec<PermanentId> = by_yield
        .iter()
        .take_while(|(kg, _)| {
            let more = grown + 1e-9 < need;
            let net = kg * params.farm.plan_yield_share - emmer.seed_kg_per_ha;
            grown += net * field_ha;
            more
        })
        .map(|&(_, id)| id)
        .collect();
    assert!(
        plan.len() > want && plan.len() < ids.len(),
        "it crops {} of {} fields",
        plan.len(),
        ids.len()
    );

    let seed_kg = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.protected_seed_for_tests(ctx, who))
            .map_or(0.0, |(_, kg)| kg)
    };
    let grain_seed = seed_kg(&mut sim);
    turn(&mut sim);
    let mut last = plan[plan.len() - want..].to_vec();
    last.sort_unstable();
    let first_year = under(&sim);
    assert_eq!(first_year, last, "the last of its plan");
    assert!(!first_year.contains(&new_id));
    assert!(
        seed_kg(&mut sim) <= grain_seed + 1e-9,
        "it plans no more of the grain"
    );
    // Settled again the same season, nothing moves.
    turn(&mut sim);
    assert_eq!(under(&sim), first_year);

    // Lentils reaped there: the ground goes back, and other ground that bore the grain is turned.
    for f in &mut sim.land_mut_for_tests().fields {
        if usize::from(f.crop) == ci {
            f.harvests += 1;
            f.soil.record.push(HarvestRecord {
                year,
                kg_per_ha: 500.0,
                limit: Limit::Season,
                sown_share: 1.0,
                crop: ci as u16,
            });
        }
    }
    turn(&mut sim);
    let second_year = under(&sim);
    assert_eq!(second_year.len(), want);
    for id in &second_year {
        assert!(!first_year.contains(id), "never two years running");
        assert!(ids.contains(id), "nor new ground");
        assert!(plan.contains(id), "nor ground it would rest");
    }
}

/// A household with a few fields, short of its need, turns none: its share of what it works is
/// less than a field. Nor does one with ground enough and no seed, whose field already turned
/// goes back; with lentils in plenty it puts some into seed and turns its share again.
#[test]
fn no_field_is_turned_for_a_part_of_one_or_without_seed() {
    let mut sim = world(START);
    let (ci, seed) = lentil();
    let good = sim.rules().catalog.crops[ci].good;
    let (who, members) = largest(&sim);
    let want = (share_ha(&sim, members) / sim.rules().people.farm.field_ha()).round() as usize;
    let few = give_fields(&mut sim, who, 2);
    turn(&mut sim);
    assert!(under(&sim).is_empty(), "two fields of the many it needs");
    sim.land_mut_for_tests()
        .fields
        .retain(|f| !few.contains(&f.id));
    give_fields(&mut sim, who, 4 * members);
    turn(&mut sim);
    assert_eq!(under(&sim).len(), want);
    let hold = |sim: &mut Sim, food: f64, sown: f64| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == who {
                (x.stores[good], x.stores[seed]) = (food, sown);
            }
        }
    };
    hold(&mut sim, 0.0, 0.0);
    turn(&mut sim);
    assert!(under(&sim).is_empty(), "no seed for the ground");
    // Food for well over a year, all of it lentils.
    hold(&mut sim, 500.0 * members as f64, 0.0);
    turn(&mut sim);
    assert_eq!(under(&sim).len(), want);
    let held = sim.people().household(who).expect("the household").stores[seed];
    assert!(held >= share_ha(&sim, members) * 80.0, "{held} kg of seed");
}

/// The settling comes by itself: every household is due in the week after the season opens.
#[test]
fn fields_are_turned_at_a_review_day_as_the_season_opens() {
    let mut sim = world(START);
    let day = sim.now().day_index();
    let emmer = &sim.rules().catalog.crops[sim.rules().people.farm.crop];
    assert!(emmer.can_prepare(day) && !emmer.can_sow(day + 8));
    let (who, members) = largest(&sim);
    let want = (share_ha(&sim, members) / sim.rules().people.farm.field_ha()).round() as usize;
    let ids = give_fields(&mut sim, who, 4 * members);
    sim.advance_minutes(8 * 24 * 60).expect("lives a week");
    let turned = under(&sim);
    assert_eq!(turned.len(), want);
    assert!(turned.iter().all(|id| ids.contains(id)));
}

/// Hungry people eat seed lentils beyond what their share sows, and none of the rest.
#[test]
fn the_hungry_keep_the_seed_their_share_of_ground_asks() {
    let mut sim = world(START);
    let (ci, seed) = lentil();
    let (who, members) = largest(&sim);
    let asks = share_ha(&sim, members) * sim.rules().catalog.crops[ci].seed_kg_per_ha;
    let wood = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/firewood")
        .expect("firewood");
    let (now, params) = (sim.now(), sim.rules().people.clone());
    let eater = sim.people().household(who).expect("the household").members[0];
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut() {
        if x.id == who {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[seed] = asks + 5.0;
            x.stores[wood] = 200.0;
            x.stores_at = now;
        }
    }
    for (_, p) in pop.people.iter_mut() {
        if p.id == eater {
            let reserve = civ_agents::population::reserve_kcal(p, now, &params);
            p.energy_kcal = (-0.8 * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = now;
        }
    }
    for _ in 0..100 {
        sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, eater));
    }
    let left = sim.people().household(who).expect("the household").stores[seed];
    assert!(left < asks + 5.0, "it ate of the seed beyond its share");
    assert!(left >= asks - 1e-9, "{left} kg left of the {asks} it sows");
}

/// Where nobody grows a second crop nothing is turned, and its goods have no cost, so nothing is
/// weighed by them; where people do, they cost their work.
#[test]
fn a_world_without_the_start_neither_turns_a_field_nor_prices_a_lentil() {
    let (ci, seed) = lentil();
    let good = content().catalog.crops[ci].good;
    for (start, grown) in [("", false), (START, true)] {
        let mut sim = world(start);
        let (who, members) = largest(&sim);
        give_fields(&mut sim, who, 4 * members);
        turn(&mut sim);
        assert_eq!(!under(&sim).is_empty(), grown, "{start}");
        let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, who));
        for g in [good, seed] {
            assert_eq!(costs[g].is_some_and(|h| h > 0.0), grown, "{start} {g}");
            assert_eq!(costs[g].is_some(), grown, "{start} {g}");
        }
    }
}

/// A world saved with fields turned loads with them, with its people's second crop, and settles
/// them as the world never saved does.
#[test]
fn a_loaded_world_keeps_its_second_crop() {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let mut sim = world(START);
    let (who, members) = largest(&sim);
    give_fields(&mut sim, who, 4 * members);
    turn(&mut sim);
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "pulse").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.rules().people, sim.rules().people);
    assert_eq!(loaded.land().fields, sim.land().fields);
    let (ci, _) = lentil();
    for s in [&mut sim, &mut loaded] {
        for f in &mut s.land_mut_for_tests().fields {
            if usize::from(f.crop) == ci {
                let mut r = f.soil.record[0];
                (r.year, r.crop) = (r.year + 1, ci as u16);
                f.soil.record.push(r);
                f.harvests += 1;
            }
        }
        turn(s);
    }
    assert!(!under(&sim).is_empty());
    assert_eq!(loaded.land().fields, sim.land().fields);
}
