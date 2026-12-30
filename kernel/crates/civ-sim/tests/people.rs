//! People live (ADR-0003; plan §7 M1): a founding band arrives and settles, its people sleep,
//! eat, fetch water and gather, they walk only where people can walk, and splitting an advance
//! into pieces changes nothing.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::person::{Flow, Flows};
use civ_agents::{Behavior, ChronicleKind, Origin, Repro, Sex, population};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};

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

fn new_world(seed: u64, band_size: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "People".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 512,
            band_size,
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

/// One world run for three days, shared by the tests that only read it.
fn lived() -> &'static Sim {
    static LIVED: OnceLock<Sim> = OnceLock::new();
    LIVED.get_or_init(|| {
        let mut sim = new_world(3, 0);
        sim.advance_minutes(3 * 24 * 60).expect("advances");
        sim
    })
}

/// Minutes from now until the next `hour`:00.
fn until_hour(sim: &Sim, hour: i64) -> i64 {
    (hour * 60 - sim.now().minute_of_day()).rem_euclid(24 * 60)
}

#[test]
fn a_new_world_begins_with_a_founding_band() {
    let sim = new_world(3, 0);
    let band = &content().people.params.band;
    assert_eq!(sim.founding_problem(), None);
    assert_eq!(sim.people().living(), band.default_size as usize);
    assert_eq!(sim.people().records.len(), band.default_size as usize);
    assert!(sim.people().households.len() >= band.min_families as usize);
    assert_eq!(sim.land().settlements.len(), 1);
    let kinds: Vec<ChronicleKind> = sim.people().chronicle.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        vec![ChronicleKind::BandArrived, ChronicleKind::SettlementFounded]
    );
    // Everyone has decided what to do first.
    assert!(sim.pending_events() >= sim.people().living());
    for (_, p) in sim.people().people.iter() {
        assert_eq!(p.receipts.len(), 1, "{} decided once", p.given);
    }
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn the_band_arrives_as_couples_some_expecting_and_some_nursing() {
    // Research 05-01 §5.4: a mixture of unions and reproductive states, never a crowd of newly
    // paired adults who all conceive at once.
    let (mut pregnant, mut nursing, mut open) = (0, 0, 0);
    for seed in [3, 5, 8] {
        let sim = new_world(seed, 0);
        let pop = sim.people();
        assert_eq!(
            pop.unions.len(),
            pop.households.len(),
            "a couple heads each family"
        );
        for (_, h) in pop.households.iter() {
            let partnered: Vec<_> = h
                .members
                .iter()
                .filter_map(|m| pop.person(*m))
                .filter(|p| p.partner.is_some())
                .collect();
            assert_eq!(partnered.len(), 2, "household {}", h.id);
            assert_ne!(partnered[0].sex, partnered[1].sex);
            assert_eq!(partnered[0].partner, Some(partnered[1].id));
        }
        for (_, p) in pop.people.iter() {
            match p.repro {
                Repro::Pregnant { conceived, due, .. } => {
                    assert!(conceived <= sim.now() && due > sim.now());
                    assert_eq!(p.sex, Sex::Female);
                    pregnant += 1;
                }
                Repro::Recovering { until } => {
                    assert!(until > sim.now() && p.nursing.is_some());
                    nursing += 1;
                }
                Repro::Open => open += 1,
            }
            if p.sex == Sex::Female {
                assert!(p.fecundity > 0.0);
            }
        }
        let problems = pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
        assert!(problems.is_empty(), "{problems:?}");
    }
    assert!(pregnant > 0 && nursing > 0 && open > pregnant + nursing);
}

#[test]
fn a_band_of_any_allowed_size_can_be_asked_for() {
    let band = &content().people.params.band;
    let sim = new_world(3, band.min_size);
    assert_eq!(sim.people().living(), band.min_size as usize);
    let refused = Sim::create_for_tests(
        &NewWorld {
            name: "Too many".to_owned(),
            seed: 3,
            preset_id: PRESET.to_owned(),
            size_cells: 256,
            band_size: band.max_size + 1,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    );
    assert!(refused.is_err());
}

#[test]
fn people_sleep_eat_fetch_water_and_gather() {
    let sim = lived();
    let catalog = &sim.rules().catalog;
    let mut seen = std::collections::HashSet::new();
    for (_, p) in sim.people().people.iter() {
        for r in &p.receipts {
            if let Some(a) = catalog.activities.get(usize::from(r.chosen.def)) {
                seen.insert(a.behavior);
            }
        }
    }
    for behavior in [
        Behavior::Sleep,
        Behavior::Eat,
        Behavior::FetchWater,
        Behavior::Gather,
        Behavior::Socialize,
    ] {
        assert!(seen.contains(&behavior), "nobody chose {behavior:?}");
    }
    let start = civ_core::time::DEFAULT_WORLD_START;
    for (_, p) in sim.people().people.iter() {
        assert!(p.satiety_until > start, "{} has eaten", p.given);
        assert!(p.energy_kcal > -2000.0, "{} is not starving", p.given);
    }
    let per_person = content().people.params.household.water_l_per_person_day;
    for (_, h) in sim.people().households.iter() {
        let litres = h.water_at_time(sim.now(), h.members.len() as f64 * per_person);
        assert!(litres > 0.0, "household {} has water", h.id);
    }
}

#[test]
fn people_keep_a_daily_rhythm() {
    let mut sim = new_world(3, 0);
    let living = sim.people().living();
    // Asleep in the small hours of the second night, mostly awake at midday.
    let wait = 24 * 60 + until_hour(&sim, 2);
    sim.advance_minutes(wait).expect("advances");
    let asleep = sim.people().people.iter().filter(|(_, p)| p.asleep).count();
    assert!(
        asleep * 10 >= living * 9,
        "at 02:00 {asleep} of {living} are asleep"
    );
    let wait = until_hour(&sim, 12);
    sim.advance_minutes(wait).expect("advances");
    let asleep = sim.people().people.iter().filter(|(_, p)| p.asleep).count();
    assert!(
        asleep * 4 <= living,
        "at noon {asleep} of {living} are asleep"
    );
}

#[test]
fn people_stand_and_walk_only_where_people_can_walk() {
    let sim = lived();
    let map = sim.map();
    let t = sim.now().minutes() as f64;
    let (w, h) = (
        map.width as f32 * map.cell_size_m,
        map.height as f32 * map.cell_size_m,
    );
    for (_, p) in sim.people().people.iter() {
        let (x, y) = p.position_at(t);
        assert!(
            (0.0..w).contains(&x) && (0.0..h).contains(&y),
            "{} is on the map",
            p.given
        );
        let cell = population::cell_of(map, (x, y));
        assert!(
            sim.nav().walkable(cell),
            "{} stands on walkable ground",
            p.given
        );
        if let Some(trip) = &p.trip {
            assert_eq!(trip.points.len(), trip.minutes.len());
            assert!(trip.minutes.windows(2).all(|w| w[0] <= w[1]));
            for &q in &trip.points {
                let cell = population::cell_of(map, q);
                assert!(sim.nav().walkable(cell), "{}'s route is walkable", p.given);
            }
        }
        // Nobody's current step ended without its event being handled.
        assert!(p.act.step_ends >= sim.now(), "{} is not stuck", p.given);
    }
}

#[test]
fn splitting_an_advance_changes_nothing() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let mut sim = new_world(4, 0);
    sim.advance_minutes(6 * 60).expect("advances");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "split").expect("saves");
    let mut whole = persist::load(&saved.path, content()).expect("loads");
    let mut pieces = persist::load(&saved.path, content()).expect("loads");
    // Across midnight, so a day boundary falls inside the pieces.
    let minutes = 20 * 60 + 17;
    whole.advance_minutes(minutes).expect("advances");
    let mut left = minutes;
    let mut step = 1;
    while left > 0 {
        let n = step.min(left);
        pieces.advance_minutes(n).expect("advances");
        left -= n;
        step = step % 97 + 1;
    }
    assert_eq!(whole.now(), pieces.now());
    let a = persist::encode_sections(&whole);
    let b = persist::encode_sections(&pieces);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.tag, y.tag);
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

fn world_with(content: &ContentRegistry, seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Goods".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates")
}

#[test]
fn households_break_ground_keep_firewood_and_gather() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let days = 8;
    sim.advance_minutes(days * 24 * 60).expect("advances");

    // Arriving in March, they mark out fields and start breaking the ground.
    let fields = &sim.land().fields;
    assert!(!fields.is_empty(), "no field marked out");
    assert!(
        fields.iter().any(|f| f.work_h > 0.0 || f.broken),
        "no ground broken"
    );

    // Most households keep firewood at home.
    let with_wood = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| {
            civ_agents::person::fuel_kg(
                &population::stores_now(h, sim.now(), &rules.people, goods),
                goods,
            ) > 0.0
        })
        .count();
    assert!(
        with_wood * 4 >= sim.people().households.len() * 3,
        "{with_wood} of {} households have firewood",
        sim.people().households.len()
    );

    // People went for more than one wild resource.
    let mut resources = std::collections::BTreeSet::new();
    for (_, p) in sim.people().people.iter() {
        for r in &p.receipts {
            if let Some(res) = rules
                .catalog
                .activities
                .get(usize::from(r.chosen.def))
                .and_then(|a| a.resource)
            {
                resources.insert(res);
            }
        }
    }
    assert!(resources.len() >= 2, "gathered {resources:?}");

    // What households remember of places is shared within the settlement.
    let mut known = sim.people().households.iter().map(|(_, h)| h.known.len());
    let first = known.next().expect("households");
    assert!(first > 0, "places were worked");
    assert!(known.all(|n| n == first));
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), rules.catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
}

/// One world run through its first season, from 1 March to the end of September, shared by the
/// tests that only read it.
fn first_season() -> &'static Sim {
    static SEASON: OnceLock<Sim> = OnceLock::new();
    SEASON.get_or_init(|| {
        let mut sim = new_world(3, 0);
        sim.advance_minutes(212 * 24 * 60).expect("advances");
        sim
    })
}

#[test]
fn a_band_sows_reaps_and_threshes_its_first_harvest() {
    let sim = first_season();
    let rules = sim.rules().clone();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    let chronicle = &sim.people().chronicle;
    let sown = chronicle
        .iter()
        .position(|e| e.kind == ChronicleKind::FirstSowing);
    let harvest = chronicle
        .iter()
        .position(|e| e.kind == ChronicleKind::HarvestIn);
    assert!(sown.is_some(), "the first sowing is noted");
    assert!(harvest > sown, "and then the harvest");
    let kg = chronicle[harvest.expect("harvest")].number;
    let ha: f64 = sim.land().fields.iter().map(|f| f.area_ha()).sum();
    // Between a poor and a good year's yield on the ground they cropped.
    assert!(
        kg > 0.3 * crop.yield_kg_per_ha * ha && kg < 1.6 * crop.yield_kg_per_ha * ha,
        "{kg:.0} kg from {ha:.2} ha"
    );
    // The village keeps the seed to sow again the ground it cropped (research 08-02 §10: seed is
    // set aside before anything is eaten), and has grain. Seed moves with those who leave a
    // household for another, and ground broken after the harvest for next year is planned against
    // the seed a household means to crop with (it may rest some), so the claim is the village's,
    // not each household's.
    let now = sim.now();
    let seed: f64 = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| {
            population::stores_now(h, now, &rules.people, &rules.catalog.goods)[crop.seed_good]
        })
        .sum();
    let cropped: f64 = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.harvests > 0)
        .map(|f| f.area_ha())
        .sum();
    assert!(cropped > 0.0, "some ground was cropped");
    assert!(
        seed + 1e-6 >= cropped * crop.seed_kg_per_ha,
        "the village keeps {seed:.0} kg of seed for the {cropped:.2} ha it cropped"
    );
    let grain: f64 = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| {
            population::stores_now(h, now, &rules.people, &rules.catalog.goods)[crop.good]
        })
        .sum();
    assert!(grain > 0.0, "the threshed grain is in store");
}

#[test]
fn every_good_held_is_what_came_in_less_what_went_out() {
    // ADR-0006 §3: from the founding on, what households hold is what was brought, gathered,
    // harvested and made, less what was eaten, spoiled, burned, worn out, built, sown and used.
    let sim = first_season();
    let pop = sim.people();
    let goods = &sim.rules().catalog.goods;
    let flows = pop.flows();
    let gaps = population::unaccounted(
        goods.len(),
        (&[], &Flows::default()),
        (&pop.goods_held(), &flows),
    );
    let named: Vec<String> = gaps
        .iter()
        .map(|&(g, kg)| format!("{} {kg:+.6}", goods[g].name))
        .collect();
    assert!(named.is_empty(), "unaccounted for: {named:?}");
    // The season moved goods every way that matters.
    let good = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    for (flow, id) in [
        (Flow::Brought, "core:good/provisions"),
        (Flow::Eaten, "core:good/provisions"),
        (Flow::Got, "core:good/grain"),
        (Flow::Sown, "core:good/seed_grain"),
        (Flow::Burned, "core:good/firewood"),
        (Flow::Worn, "core:good/sickle"),
    ] {
        assert!(flows.get(flow, good(id)) > 0.0, "{flow:?} {id}");
    }
}

/// One world run from 1 March to 11 November, ten days past the day households want to be under
/// a roof by, and the households it began with.
fn until_winter() -> &'static (Sim, Vec<PermanentId>) {
    static WINTER: OnceLock<(Sim, Vec<PermanentId>)> = OnceLock::new();
    WINTER.get_or_init(|| {
        let mut sim = new_world(3, 0);
        let founding = sim.people().households.iter().map(|(_, h)| h.id).collect();
        sim.advance_minutes(255 * 24 * 60).expect("advances");
        (sim, founding)
    })
}

#[test]
fn households_raise_their_huts_and_are_under_a_roof_before_winter() {
    let (sim, founding) = until_winter();
    let rules = sim.rules().clone();
    let land = sim.land();
    let hut = &rules.catalog.buildings[rules.people.build.programs[0]];
    // The households the band arrived in (couples who set up their own households later in the
    // year may still be building).
    for (_, h) in sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| founding.contains(&h.id))
    {
        // One plot and one hut each, claimed for its home.
        let plots: Vec<_> = land.plots.iter().filter(|p| p.household == h.id).collect();
        let huts: Vec<_> = land
            .buildings
            .iter()
            .filter(|b| b.household == h.id)
            .collect();
        assert_eq!((plots.len(), huts.len()), (1, 1), "household {}", h.id);
        let b = huts[0];
        assert_eq!(b.plot, plots[0].id);
        assert_eq!(plots[0].rect, civ_agents::build::plot_rect(&b.spec, hut));
        // They live in it, it sleeps all who lived there when it was designed (children born
        // since crowd in), and its roof is on by winter.
        assert_eq!(h.home, civ_agents::build::centre_m(&b.spec));
        let e = civ_grammar::expand(&b.spec, &hut.rules).expect("a valid design");
        let born = h
            .members
            .iter()
            .filter(|m| sim.people().records[m].origin == civ_agents::Origin::Born)
            .count();
        assert!(e.sleeping_places as usize + born >= h.members.len());
        assert!(b.roofed(), "household {}'s hut: stage {}", h.id, b.stage);
        assert!(h.sheltered, "a roofed household keeps its stores under it");
    }
    // Plots never overlap one another, or a field.
    for (i, p) in land.plots.iter().enumerate() {
        for q in &land.plots[i + 1..] {
            assert!(
                !p.rect.near(&q.rect, 0),
                "plots {} and {} overlap",
                p.id,
                q.id
            );
        }
        for f in &land.fields {
            assert!(
                !p.rect.near(&f.rect, 0),
                "plot {} overlaps field {}",
                p.id,
                f.id
            );
        }
    }
    // The first roof of the settlement is noted once.
    let roofs = sim
        .people()
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::FirstRoof)
        .count();
    assert_eq!(roofs, 1);
    let problems = land.problems(sim.map(), rules.land.habitats.len(), sim.ids().peek_next());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_household_with_goods_to_spare_builds_a_larger_hut_than_it_needs() {
    let mut sim = new_world(3, 0);
    sim.advance_minutes(2 * 24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let hut = &rules.catalog.buildings[rules.people.build.programs[0]];
    let grain = rules
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/grain")
        .expect("grain");
    // Two founding households of a size lose the huts they began, and are to plan them again:
    // one is given grain it does not need (in hours of its own work, some thousands), the other
    // nothing.
    let mut by_size: Vec<(usize, PermanentId)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.members.len(), h.id))
        .collect();
    by_size.sort_unstable();
    let (members, rich, plain) = by_size
        .windows(2)
        .find(|w| w[0].0 == w[1].0)
        .map(|w| (w[0].0, w[1].1, w[0].1))
        .expect("two households of a size");
    {
        let land = sim.land_mut_for_tests();
        let lost: Vec<PermanentId> = land
            .buildings
            .iter()
            .filter(|b| b.household == rich || b.household == plain)
            .map(|b| b.plot)
            .collect();
        assert_eq!(lost.len(), 2, "both have begun their huts");
        land.buildings
            .retain(|b| b.household != rich && b.household != plain);
        land.plots.retain(|p| !lost.contains(&p.id));
    }
    {
        let pop = sim.people_mut_for_tests();
        let h = pop
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == rich)
            .expect("household");
        h.stores[grain] += 4000.0;
    }
    let radius = |sim: &Sim, id: PermanentId| {
        sim.land()
            .buildings
            .iter()
            .find(|b| b.household == id)
            .and_then(|b| match b.spec.footprint {
                civ_grammar::Footprint::Round { radius, .. } => Some(radius),
                civ_grammar::Footprint::Rect { .. } => None,
            })
    };
    // Each begins again when it next chooses to build.
    for _ in 0..20 {
        if radius(&sim, rich).is_some() && radius(&sim, plain).is_some() {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let radius = |id: PermanentId| radius(&sim, id);
    let need = hut.hut().expect("a hut program").radius_for(members);
    let (rich_r, plain_r) = (
        radius(rich).expect("the household with grain has begun again"),
        radius(plain).expect("the other household has begun again"),
    );
    assert!(
        rich_r > need && rich_r > plain_r,
        "{members} people need {need} cm: {rich_r} cm with grain to spare, {plain_r} cm without"
    );
    assert!(plain_r >= need && rich_r <= hut.hut().expect("a hut program").radius_cm.1);
}

#[test]
fn a_household_grown_rich_builds_a_larger_home_beside_its_old_one_and_moves_in() {
    let mut sim = new_world(3, 0);
    // Nobody finds jointed framing for themselves, by trying or at their building (slice B06):
    // a household that did put its new wealth into a granary first, and the scene is of homes.
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    (k.w_try, k.trying.w_least, k.experiment_share) = (0.0, 0.0, 0.0);
    let rules = sim.rules().clone();
    let hut = &rules.catalog.buildings[rules.people.build.programs[0]];
    let good = |id: &str| {
        rules
            .catalog
            .goods
            .iter()
            .position(|g| g.id == id)
            .expect(id)
    };
    let radius_of = |b: &civ_land::Building| match b.spec.footprint {
        civ_grammar::Footprint::Round { radius, .. } => radius,
        civ_grammar::Footprint::Rect { .. } => panic!("households build huts"),
    };
    // Live until a household's first hut is finished.
    let finished = |sim: &Sim| {
        sim.land()
            .buildings
            .iter()
            .find(|b| b.finished())
            .map(|b| (b.household, b.id, b.plot, radius_of(b)))
    };
    let mut found = None;
    for _ in 0..40 {
        found = finished(&sim);
        if found.is_some() {
            break;
        }
        sim.advance_minutes(10 * 24 * 60).expect("advances");
    }
    let (rich, old, old_plot, old_r) = found.expect("a hut finished within the year");
    let old_home = sim
        .people()
        .households
        .iter()
        .find(|(_, h)| h.id == rich)
        .map(|(_, h)| h.home)
        .expect("household");
    // It grows rich: grain it does not need, worth thousands of hours of its work, and the
    // timber and thatch a larger hut is built of.
    {
        let pop = sim.people_mut_for_tests();
        let h = pop
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == rich)
            .expect("household");
        h.stores[good("core:good/grain")] += 10_000.0;
        h.stores[good("core:good/timber")] += 3_000.0;
        h.stores[good("core:good/thatch")] += 3_000.0;
    }
    let new_building = |sim: &Sim| {
        sim.land()
            .buildings
            .iter()
            .find(|b| b.household == rich && b.id != old)
            .map(|b| (b.id, radius_of(b), b.roofed()))
    };
    // A larger hut it could not roof before winter waits until the roof deadline moves on to
    // next year (`build::roof_deadline`), so it may begin a few months later.
    let mut begun = None;
    for _ in 0..240 {
        begun = new_building(&sim);
        if begun.is_some() {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let (new, new_r, _) = begun.expect("it begins a new home");
    // At least a quarter more floor, within the rules; built beside the old one, which it lives
    // in meanwhile.
    assert!(
        f64::from(new_r).powi(2) >= 1.25 * f64::from(old_r).powi(2) - 1.0
            && new_r <= hut.hut().expect("a hut program").radius_cm.1,
        "{old_r} cm to {new_r} cm"
    );
    let lives_at = |sim: &Sim| {
        sim.people()
            .households
            .iter()
            .find(|(_, h)| h.id == rich)
            .map(|(_, h)| h.home)
    };
    assert_eq!(lives_at(&sim), Some(old_home), "it lives in the old home");
    assert!(sim.land().buildings.iter().any(|b| b.id == old));
    // Once the new roof is on it moves in, and the old home is taken down.
    for _ in 0..300 {
        if new_building(&sim).is_some_and(|(_, _, roofed)| roofed) {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let b = sim
        .land()
        .buildings
        .iter()
        .find(|b| b.id == new)
        .expect("the new home stands");
    assert!(b.roofed(), "the new roof is on within the year");
    assert_eq!(lives_at(&sim), Some(civ_agents::build::centre_m(&b.spec)));
    assert!(!sim.land().buildings.iter().any(|b| b.id == old));
    assert!(!sim.land().plots.iter().any(|p| p.id == old_plot));
    assert_eq!(
        sim.land()
            .buildings
            .iter()
            .filter(|b| b.household == rich)
            .count(),
        1
    );
    let problems = sim
        .land()
        .problems(sim.map(), rules.land.habitats.len(), sim.ids().peek_next());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn walking_wears_trails_out_from_the_village() {
    let (sim, _) = until_winter();
    let land = sim.land();
    let wear = &land.wear;
    let hearth = land.settlements.first().expect("a settlement").hearth_m;
    let trails = wear.trails();
    let metres: f32 = trails.iter().map(|t| t.length_m()).sum();
    assert!(
        metres > 500.0,
        "{} trails, {metres:.0} m, worn in by the first winter",
        trails.len()
    );
    let from_village = trails.iter().any(|t| {
        t.points
            .iter()
            .any(|&(x, y)| ((x - hearth.0).powi(2) + (y - hearth.1).powi(2)).sqrt() < 60.0)
    });
    assert!(from_village, "trails start at the village");
    assert!(
        wear.max_factor() > 0.5,
        "the busiest ground is well worn: {}",
        wear.max_factor()
    );
    assert!(wear.problems().is_empty(), "{:?}", wear.problems());
    let noted: Vec<_> = sim
        .people()
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::FirstTrail)
        .collect();
    assert_eq!(noted.len(), 1, "the first trail is noted once");
    assert!(noted[0].number >= f64::from(population::FIRST_TRAIL_M));
    let text =
        civ_agents::history::plain(&civ_agents::history::render(noted[0], &|_| String::new()));
    assert!(text.starts_with("The first trail out of "), "{text}");
}

/// A dry, walkable point about `metres` from `from`, if there is one.
fn land_near(sim: &Sim, from: (f32, f32), metres: f32) -> Option<(f32, f32)> {
    (0..64).find_map(|k| {
        let a = k as f32 / 64.0 * std::f32::consts::TAU;
        let p = (from.0 + metres * a.cos(), from.1 + metres * a.sin());
        let (w, h) = sim.map().extent_m();
        if p.0 < 0.0 || p.1 < 0.0 || f64::from(p.0) >= w || f64::from(p.1) >= h {
            return None;
        }
        let cell = population::cell_of(sim.map(), p);
        (sim.map().water[cell] == civ_world::WATER_LAND && sim.nav().walkable(cell)).then_some(p)
    })
}

#[test]
fn families_sent_together_settle_side_by_side_in_one_place() {
    let mut sim = new_world(3, 0);
    sim.advance_minutes(24 * 60).expect("advances");
    let village = sim.land().settlements[0].clone();
    let (households, living) = (sim.people().households.len(), sim.people().living());
    let far = land_near(&sim, village.hearth_m, 1500.0).expect("dry ground far away");
    let group = sim.spawn_families(far, 10).expect("the families arrive");
    assert_eq!(group.len(), 10, "dry ground around the first for all ten");
    assert!(group[0].founded, "the first makes camp");
    assert!(group[1..].iter().all(|s| !s.founded));
    assert!(group.iter().all(|s| s.settlement == group[0].settlement));
    assert_eq!(sim.land().settlements.len(), 2, "one camp, not ten");
    let people: usize = group.iter().map(|s| s.people.len()).sum();
    assert_eq!(sim.people().households.len(), households + 10);
    assert_eq!(sim.people().living(), living + people);
    let homes: Vec<(f32, f32)> = group
        .iter()
        .map(|s| {
            let hh = sim
                .people()
                .households
                .iter()
                .find(|(_, h)| h.id == s.household)
                .map(|(_, h)| h)
                .expect("the household");
            assert_eq!(hh.settlement, Some(group[0].settlement));
            hh.home
        })
        .collect();
    for (i, a) in homes.iter().enumerate() {
        for b in &homes[i + 1..] {
            let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            assert!(
                d > 5.0,
                "homes side by side, not on top of each other: {d} m"
            );
        }
        let d = ((a.0 - far.0).powi(2) + (a.1 - far.1).powi(2)).sqrt();
        assert!(d < 150.0, "close to where they were sent: {d} m");
    }
    let arrived = sim
        .people()
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::FamilyArrived)
        .count();
    assert_eq!(arrived, 10, "each family noted as it arrives");
    // Each family is drawn on its own: not ten copies of the first.
    let shapes: std::collections::BTreeSet<Vec<(i64, bool)>> = group
        .iter()
        .map(|s| {
            s.people
                .iter()
                .map(|id| {
                    let p = &sim.people().records[id];
                    (p.born.minutes(), p.sex == Sex::Female)
                })
                .collect()
        })
        .collect();
    assert!(shapes.len() > 1, "families of their own");

    sim.advance_minutes(3 * 24 * 60).expect("the world goes on");
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn families_sent_to_the_hearth_come_in_groups_and_join_the_village() {
    let mut sim = new_world(3, 0);
    let (households, living) = (sim.people().households.len(), sim.people().living());
    // Twenty-five families: a group of twenty and a group of five, about their own points.
    let came = sim.send_families_to_hearth(25);
    assert_eq!(sim.land().settlements.len(), 1, "all join the village");
    assert_eq!(sim.people().living(), living + came);
    let arrived = sim.people().households.len() - households;
    assert!(
        (20..=25).contains(&arrived),
        "{arrived} of 25 families arrived"
    );
    assert_eq!(sim.send_families_to_hearth(0), 0);
}

#[test]
fn the_observer_sends_families_that_join_a_village_or_make_camp() {
    let mut sim = new_world(3, 0);
    sim.advance_minutes(2 * 24 * 60).expect("advances");
    let village = sim.land().settlements[0].clone();
    let households = sim.people().households.len();
    let living = sim.people().living();

    let near = land_near(&sim, village.hearth_m, 120.0).expect("dry ground by the village");
    let joined = sim.spawn_family(near).expect("a family arrives");
    assert!(!joined.founded, "close to the village it joins");
    assert_eq!(joined.settlement, village.id);
    assert!(joined.people.len() >= 2);
    assert_eq!(sim.people().households.len(), households + 1);
    assert_eq!(sim.people().living(), living + joined.people.len());
    for id in &joined.people {
        assert_eq!(sim.people().records[id].origin, Origin::Spawned);
    }
    let noted = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == ChronicleKind::FamilyArrived)
        .expect("noted in the chronicle");
    assert_eq!(noted.people, joined.people);
    assert_eq!(noted.settlement, Some(village.id));

    let far = land_near(&sim, village.hearth_m, 1500.0).expect("dry ground far away");
    let camped = sim.spawn_family(far).expect("a family arrives");
    assert!(camped.founded, "far from any village it makes camp");
    assert_eq!(sim.land().settlements.len(), 2);
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::SettlementFounded
                && e.settlement == Some(camped.settlement))
    );

    let water = (0..sim.map().cell_count())
        .find(|&c| sim.map().water[c] != civ_world::WATER_LAND)
        .map(|c| population::cell_centre(sim.map(), c));
    if let Some(wet) = water {
        assert!(sim.spawn_family(wet).is_err(), "not into water");
    }
    assert!(sim.spawn_family((-5.0, 10.0)).is_err(), "not off the map");

    sim.advance_minutes(3 * 24 * 60).expect("the world goes on");
    let problems = sim
        .people()
        .problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
    let alone = sim
        .people()
        .households
        .iter()
        .find(|(_, h)| h.id == camped.household)
        .map(|(_, h)| h.settlement);
    assert_eq!(
        alone,
        Some(Some(camped.settlement)),
        "the camp's household is its own"
    );
}

#[test]
fn children_are_born_to_couples_and_the_chronicle_notes_every_birth_and_death() {
    let (sim, _) = until_winter();
    let pop = sim.people();
    let year = 365.0 * 24.0 * 60.0;
    let born: Vec<_> = pop
        .records
        .values()
        .filter(|r| r.origin == Origin::Born)
        .collect();
    assert!(
        !born.is_empty(),
        "mothers expecting when the band arrived have given birth by winter"
    );
    for r in &born {
        let mother = &pop.records[&r.mother.expect("a mother")];
        assert_eq!(mother.sex, Sex::Female);
        let age = (r.born.minutes() - mother.born.minutes()) as f64 / year;
        assert!((15.0..50.0).contains(&age), "a mother of {age:.1}");
        let noted = pop
            .chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::Born && e.people.first() == Some(&r.id));
        assert!(noted, "{}'s birth is in the chronicle", r.given);
        // A child lives with its mother while she lives.
        if let (Some(child), Some(m)) = (pop.person(r.id), pop.person(mother.id)) {
            assert_eq!(child.household, m.household);
        }
    }
    for r in pop.records.values().filter(|r| r.died.is_some()) {
        assert!(pop.person(r.id).is_none());
        let noted = pop
            .chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::Died && e.people.first() == Some(&r.id));
        assert!(noted, "{}'s death is in the chronicle", r.given);
    }
    // Every chronicle entry names people the records know.
    for e in &pop.chronicle {
        for p in &e.people {
            assert!(pop.records.contains_key(p), "entry {} names {p}", e.seq);
        }
    }
    let problems = pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn households_out_of_food_and_worn_down_give_up_and_leave() {
    // Research 05-06 §5.2: a founding can fail, and its households withdraw. A band arriving with
    // half a day's food, quick to give up, is soon gone; nobody it leaves behind is stranded.
    // Its premise restored (2026-12-18): re-established for a while with ten days' food and
    // `w_left` = 0, as once seed was no longer food in hand a band worn down held no walk food
    // for any exit; now that the seed a move carries is walk food where its food in hand falls
    // short (§9, "The seed a move carries is walk food"), the band with half a day's food leaves.
    let mut hungry = content().clone();
    hungry.people.params.band.provisions_days = 0.5;
    hungry.people.params.household.leave_at_depletion = 0.02;
    hungry.people.params.household.leave_per_day = 1.0;
    let mut sim = world_with(&hungry, 3);
    sim.advance_minutes(20 * 24 * 60).expect("advances");
    let pop = sim.people();
    let left: Vec<_> = pop.records.values().filter(|r| r.left.is_some()).collect();
    assert!(!left.is_empty(), "hungry households left");
    let noted: Vec<_> = pop
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::Left)
        .collect();
    assert!(!noted.is_empty());
    for r in &left {
        assert!(pop.person(r.id).is_none() && r.died.is_none());
        assert!(
            noted.iter().any(|e| e.people.contains(&r.id)),
            "{} left in a noted household",
            r.given
        );
    }
    let problems = pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len());
    assert!(problems.is_empty(), "{problems:?}");
    // The land they leave stands abandoned, and the world saves and loads with it.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "gone").expect("saves");
    let loaded = persist::load(&saved.path, &hungry).expect("a world with abandoned land loads");
    assert_eq!(loaded.people().records, sim.people().records);
}

#[test]
fn a_settlement_running_short_of_food_is_noted_in_the_chronicle() {
    let mut scarce = content().clone();
    scarce.people.params.band.provisions_days = 0.5;
    let mut sim = world_with(&scarce, 3);
    sim.advance_minutes(2 * 24 * 60).expect("advances");
    let short: Vec<_> = sim
        .people()
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::FoodRanShort)
        .collect();
    assert_eq!(short.len(), 1, "noted once, not every day");
    let settlement = &sim.land().settlements[0];
    assert!(settlement.food_short);
    assert_eq!(short[0].settlement, Some(settlement.id));
    assert!(short[0].number < scarce.people.params.household.short_food_days);
}

#[test]
fn people_who_keep_company_at_the_hearth_come_to_know_one_another() {
    let sim = first_season();
    let people = sim.people();
    let rules = sim.rules();
    let tp = &rules.people.ties;
    let day = sim.now().day_index();
    let holders = people.ties.holders();
    assert!(
        holders.len() * 2 > people.living(),
        "most people hold ties: {} of {}",
        holders.len(),
        people.living()
    );
    let mut from_hearth = 0;
    for h in &holders {
        let ties = people.ties.of(*h);
        assert!(ties.len() <= tp.room, "no more than the room for ties");
        assert!(ties.windows(2).all(|w| w[0].to < w[1].to), "kept in order");
        for t in ties {
            assert_ne!(t.to, *h, "nobody holds a tie to themselves");
            let now = t.at(day, tp);
            assert!((0.0..=1.0).contains(&now.familiarity));
            assert!((0.0..=1.0).contains(&now.warmth));
            if t.reason.map(|r| r.act) == Some(civ_agents::ties::Act::Hearth) {
                from_hearth += 1;
                // Company alone is evidence of nothing.
                for d in civ_agents::ties::Domain::ALL {
                    assert!(now.esteem(d, tp).abs() < 1e-6);
                }
            }
        }
    }
    assert!(from_hearth > 0, "company at the hearth made ties");
}

#[test]
fn company_at_the_hearth_is_kept_only_with_those_of_ones_own_settlement() {
    let mut sim = new_world(3, 0);
    sim.advance_minutes(24 * 60).expect("advances");
    let village = sim.land().settlements[0].clone();
    let far = land_near(&sim, village.hearth_m, 1500.0).expect("dry ground far away");
    let camp = sim.spawn_families(far, 10).expect("the families arrive");
    assert_eq!(
        sim.land().settlements.len(),
        2,
        "a camp apart from the village"
    );
    sim.advance_minutes(20 * 24 * 60)
        .expect("the world goes on");

    let people = sim.people();
    let settlement_of = |id: PermanentId| {
        let household = people.person(id)?.household;
        people.household(household)?.settlement
    };
    let (mut at_home, mut across) = (0, Vec::new());
    for h in people.ties.holders() {
        let Some(mine) = settlement_of(h) else {
            continue;
        };
        for t in people.ties.of(h) {
            if t.reason.map(|r| r.act) != Some(civ_agents::ties::Act::Hearth) {
                continue;
            }
            match settlement_of(t.to) {
                Some(theirs) if theirs == mine => at_home += 1,
                Some(theirs) => across.push((h, t.to, mine, theirs)),
                None => {}
            }
        }
    }
    assert!(at_home > 0, "company at each hearth made ties");
    assert!(
        across.is_empty(),
        "nobody keeps company at another settlement's hearth: {across:?} (camp {})",
        camp[0].settlement
    );
}

/// The household of the founding band with the most members, its oldest grown member left alone
/// in it (the others die), `age` years old now, holding `grain` kg of grain and a quern and
/// nothing else, and knowing how to grind, pound and bake.
fn lone_elder(sim: &mut Sim, age: f64, grain: f64) -> (PermanentId, PermanentId) {
    let now = sim.now();
    let (hh, members) = sim
        .people()
        .households
        .iter()
        .max_by_key(|(_, h)| (h.members.len(), std::cmp::Reverse(h.id)))
        .map(|(_, h)| (h.id, h.members.clone()))
        .expect("a household");
    let elder = members
        .iter()
        .copied()
        .max_by(|&a, &b| {
            let age = |m| sim.people().person(m).map_or(0.0, |p| p.age_years(now));
            age(a).total_cmp(&age(b)).then(b.cmp(&a))
        })
        .expect("a member");
    for &m in members.iter().filter(|&&m| m != elder) {
        sim.die_for_tests(m);
    }
    for t in [
        "core:technique/quern_grinding",
        "core:technique/pounding",
        "core:technique/hearth_baking",
    ] {
        let i = sim.rules().catalog.technique_index(t).expect(t);
        if !sim.people().person(elder).is_some_and(|p| p.knows(i)) {
            sim.introduce_technique(elder, t, false)
                .expect("introduced");
        }
    }
    let goods = sim.rules().catalog.goods.clone();
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (g, q) = (index("core:good/grain"), index("core:good/quern"));
    let pop = sim.people_mut_for_tests();
    let p = pop
        .people
        .iter_mut()
        .find(|(_, p)| p.id == elder)
        .map(|(_, p)| p)
        .expect("the elder");
    p.born = civ_core::SimTime::from_minutes(now.minutes() - (age * 365.0 * 1440.0) as i64);
    let x = pop
        .households
        .iter_mut()
        .find(|(_, x)| x.id == hh)
        .map(|(_, x)| x)
        .expect("the household");
    x.stores.iter_mut().for_each(|kg| *kg = 0.0);
    x.stores[g] = grain;
    x.stores[q] = 1.0;
    x.stores_at = now;
    (hh, elder)
}

#[test]
fn a_lone_elder_with_grain_and_a_quern_but_no_firewood_asks_for_fuel_and_eats() {
    // An elder of 72, alone, holds 198 kg of grain and a quern and knows how to grind, pound and
    // bake, but has no firewood and nothing to eat as it is; the wild food around has been
    // gathered bare, and they are 40 % into their body's reserve. Grain is eaten only ground and
    // baked or pounded and boiled, both over a fire, and at 72 they are past gathering firewood
    // (the content's 70). Their food waits on a fire, so they are in need however much grain
    // they hold: they ask a neighbour who can spare fuel for some (research 08-11 §1.1:
    // need-based help), grind, bake and eat. Before, the grain counted as food in hand: they were
    // never short enough to ask, nothing fetched fuel for hunger, and in this scene they drew
    // their whole reserve by day 26 and died of hunger on day 35 beside 193 kg of grain (the lone
    // elders of the dying worlds, plan §9).
    let mut sim = new_world(3, 0);
    sim.advance_minutes(5 * 24 * 60).expect("advances");
    let (hh, elder) = lone_elder(&mut sim, 72.3, 198.0);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (grain, bread, wood) = (
        index("core:good/grain"),
        index("core:good/bread"),
        index("core:good/firewood"),
    );
    let wild: Vec<usize> = sim
        .rules()
        .land
        .resources
        .iter()
        .enumerate()
        .filter(|(_, r)| ["wild_plants", "game", "fish"].contains(&r.id.as_str()))
        .map(|(i, _)| i)
        .collect();
    let start = sim.now();
    let depleted_at = |sim: &Sim| {
        let p = sim.people().person(elder)?;
        let now = sim.now();
        Some(-population::energy_now(p, now, &params) / population::reserve_kcal(p, now, &params))
    };
    {
        let pop = sim.people_mut_for_tests();
        for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == elder) {
            let reserve = population::reserve_kcal(p, start, &params);
            p.energy_kcal = (-0.4 * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = start;
        }
    }
    let before = depleted_at(&sim).expect("alive");
    for _ in 0..30 {
        for &r in &wild {
            sim.land_mut_for_tests().stocks[r]
                .iter_mut()
                .for_each(|s| *s = 0.0);
        }
        sim.advance_minutes(24 * 60).expect("lives");
    }
    let record = &sim.people().records[&elder];
    assert_eq!(record.died, None, "they died beside their grain");
    let x = sim.people().household(hh).expect("their household");
    assert_eq!(x.members, vec![elder], "alone throughout");
    assert!(
        x.flows.get(Flow::Received, wood) > 0.0,
        "no firewood came to them"
    );
    assert!(x.flows.get(Flow::Made, bread) > 0.0, "they baked no bread");
    assert!(x.flows.get(Flow::Eaten, bread) > 0.0, "they ate no bread");
    let held = population::stores_now(x, sim.now(), &params, &goods);
    assert!(
        held[grain] < 198.0,
        "none of the grain was ground: {held:?}"
    );
    let after = depleted_at(&sim).expect("alive");
    assert!(
        after < before,
        "they ate less than they burned: {before:.2} of her reserve drawn, then {after:.2}"
    );
}

/// Gleaning (research 08-22): reaping leaves a share of the crop on the field, laid down as the
/// gleanings of the field's patch; nothing grows it, and people gather it as they gather any
/// food, by what it brings for the stooping. The band's first harvest leaves grain on the
/// stubble, and someone gleans it in the weeks after.
#[test]
fn reaping_leaves_grain_on_the_stubble_and_people_glean_it() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    assert!(crop.left_share > 0.0, "reaping leaves some of the crop");
    let r = rules
        .land
        .resources
        .iter()
        .position(|x| x.id == "gleanings")
        .expect("the land has gleanings");
    assert!(rules.land.resources[r].reaped);
    assert_eq!(rules.land.resources[r].good, crop.good);
    let glean = rules
        .catalog
        .index_of("core:activity/glean")
        .expect("gleaning is an activity");
    let total = |sim: &Sim| {
        sim.land().stocks[r]
            .iter()
            .map(|&s| f64::from(s))
            .sum::<f64>()
    };
    assert_eq!(
        total(&sim),
        0.0,
        "nothing lies on the ground before a harvest"
    );
    // Live day by day until the first field is reaped.
    let mut reaped = None;
    for _ in 0..300 {
        sim.advance_minutes(24 * 60).expect("advances");
        if let Some(f) = sim.land().fields.iter().find(|f| f.harvests > 0) {
            reaped = Some(f.id);
            break;
        }
    }
    let field = reaped.expect("a field is reaped in the first season");
    let at = {
        let f = sim
            .land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .expect("kept");
        let c = f.rect.centre_m();
        sim.land().patches.of_point(c.0, c.1)
    };
    assert!(
        sim.land().stocks[r][at] > 0.0,
        "the reaped field's patch holds gleanings"
    );
    // A household whose harvest is lost and whose food is gone (as the poor of a place, research
    // 08-22 §1) gleans in the days after; one with its harvest in has little reason to.
    let holder = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .and_then(|f| f.holder.household())
        .expect("a household's field");
    let wild: Vec<usize> = rules
        .land
        .resources
        .iter()
        .enumerate()
        .filter(|(i, x)| *i != r && rules.catalog.goods[x.good].kcal_per_kg > 0.0)
        .map(|(i, _)| i)
        .collect();
    let food: Vec<usize> = rules
        .catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kcal_per_kg > 0.0)
        .map(|(i, _)| i)
        .collect();
    // Its harvest failed outright: nothing in store, nothing in sheaves, each day of the window
    // (gifts from neighbours and its other fields do not refill it).
    let empty = |sim: &mut Sim| {
        let pop = sim.people_mut_for_tests();
        let x = pop
            .households
            .iter_mut()
            .find(|(_, x)| x.id == holder)
            .expect("the household")
            .1;
        for &g in &food {
            if let Some(kg) = x.stores.get_mut(g) {
                *kg = 0.0;
            }
        }
        let members = x.members.clone();
        let land = sim.land_mut_for_tests();
        for f in land.fields.iter_mut() {
            if f.holder.household() == Some(holder) {
                f.sheaves_kg = 0.0;
            }
        }
        // And nothing wild is to be had: the stubble is what is left to gather.
        for &w in &wild {
            land.stocks[w].iter_mut().for_each(|s| *s = 0.0);
        }
        members
    };
    let poor = empty(&mut sim);
    let mut gleaned = false;
    for _ in 0..20 {
        sim.advance_minutes(24 * 60).expect("advances");
        empty(&mut sim);
        gleaned = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| poor.contains(&p.id))
            .any(|(_, p)| {
                p.receipts
                    .iter()
                    .any(|x| usize::from(x.chosen.def) == glean)
            });
        if gleaned {
            break;
        }
    }
    assert!(gleaned, "the household short of food gleaned the stubble");
    // The record keeps what was gleaned, and that the household short of food gleaned it
    // (research 08-22; the dashboard's crime and poverty row reads it), across a save and load.
    let g = sim.people().order.gleaned;
    assert!(g.kg > 0.0 && g.short_kg > 0.0, "{g:?}");
    assert!(g.short_kg <= g.kg + 1e-9, "{g:?}");
    // The dashboard's harvest margins count the same grain by whether its gleaner could earn the
    // harvest wage (§8 18, first): every kilogram once, in counters no decision reads.
    let m = sim.people().margins;
    assert!(
        (m.gleaned_able_kg + m.gleaned_other_kg - g.kg).abs() < 1e-6,
        "{m:?} {g:?}"
    );
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "glean").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().order.gleaned, g);
    // Gleaning is a use of a place like any gathering (research 08-22 §1, §4: the custom was the
    // place's own; outsiders were barred): the household's people worked the stubble's patch,
    // and the record of who uses which place, which outsiders' views and a polity's claims on
    // places read (M5c slices AT, AU: outsiders use a claimed place by leave), holds it.
    let side = 2 * rules.land.resources[r].range_patches + 1;
    let cols = sim.land().patches.cols;
    let rows = sim.land().patches.rows;
    let (px, py) = (at as u32 % cols, at as u32 / cols);
    let centre = ((py / side) * side + side / 2).min(rows - 1) * cols
        + ((px / side) * side + side / 2).min(cols - 1);
    let place = civ_agents::uses::Place::Patch(centre);
    assert!(place.claimable(), "a polity may claim the stubble's patch");
    let used = sim.people().uses.held(
        holder,
        place,
        sim.now().day_index(),
        rules.people.places.use_half_life_days,
    );
    assert!(
        used.as_ref().is_some_and(|u| u.kcal > 0.0),
        "the household's gleaning is a use of the patch: {used:?}"
    );
}

/// A crop left standing by a household that is no more, with no heir to take it with the field
/// (research 08-22 §1; 05-06 §1.4, §5.3: only surviving property rights bring a household back to
/// reap): once ripe, what it would give is left on the ground as gleanings for anyone in reach,
/// the settlement's households know it stands there, and the field lies between crops for the
/// next holder.
#[test]
fn a_crop_nobody_is_left_to_reap_is_left_to_be_gleaned() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let r = rules
        .land
        .resources
        .iter()
        .position(|x| x.id == "gleanings")
        .expect("the land has gleanings");
    // Live until a field is sown and not yet ripe.
    let mut sown = None;
    for _ in 0..300 {
        sim.advance_minutes(24 * 60).expect("advances");
        let day = sim.now().day_index();
        if let Some(f) = sim
            .land()
            .fields
            .iter()
            .find(|f| f.stage == civ_land::FieldStage::Sown && day + 5 < f.ripe_day(&crop))
        {
            sown = Some((f.id, f.household));
            break;
        }
    }
    let (field, household) = sown.expect("a field is sown in the first season");
    // Its household's people die, with no kin to take what it held.
    let members = sim
        .people()
        .household(household)
        .expect("the household")
        .members
        .clone();
    {
        let pop = sim.people_mut_for_tests();
        for rec in pop.records.values_mut() {
            if members.contains(&rec.id) {
                (rec.mother, rec.father) = (None, None);
            }
            if rec.mother.is_some_and(|m| members.contains(&m)) {
                rec.mother = None;
            }
            if rec.father.is_some_and(|f| members.contains(&f)) {
                rec.father = None;
            }
        }
    }
    // The youngest first, so no child is left to go to a neighbour's with the household's claim.
    let now = sim.now();
    let mut members = members;
    members.sort_by(|a, b| {
        let age = |p: &PermanentId| sim.people().person(*p).map_or(0.0, |q| q.age_years(now));
        age(a).total_cmp(&age(b))
    });
    for m in members {
        sim.with_ctx_for_tests(|pop, ctx| pop.die_for_tests(ctx, m));
    }
    assert!(sim.people().household(household).is_none(), "no more");
    let get = |sim: &Sim| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .cloned()
            .expect("the field")
    };
    let f = get(&sim);
    assert_eq!(f.stage, civ_land::FieldStage::Sown, "its crop still stands");
    let c = f.rect.centre_m();
    let at = sim.land().patches.of_point(c.0, c.1);
    let before = sim.land().stocks[r][at];
    // Past ripeness, the crop lies on the ground to be gleaned, and the field is between crops.
    let ripe = f.ripe_day(&crop);
    while sim.now().day_index() <= ripe + 1 {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let f = get(&sim);
    assert_eq!(f.stage, civ_land::FieldStage::Fallow, "{:?}", f.stage);
    let after = sim.land().stocks[r][at];
    assert!(
        f64::from(after - before) > 0.2 * crop.yield_kg_per_ha * f.area_ha(),
        "the standing crop lies there to glean: {before} to {after}"
    );
    assert!(
        sim.people()
            .households
            .iter()
            .any(|(_, x)| x.known.iter().any(|k| usize::from(k.resource) == r)),
        "the settlement knows it stands there"
    );
}

/// The hired reapers' scene (§8 17, fourth): a household whose ripe crop has stood all but a day
/// and a half of its grace, holding `pay_kg` of its grain to pay with, among neighbours whose
/// harvest is in and whose food is gone. Gives the world, the household, its neighbours, its
/// fields and the activity of working for hire.
fn short_of_hands_at_the_harvest(
    pay_kg: f64,
) -> (Sim, PermanentId, Vec<PermanentId>, Vec<PermanentId>, usize) {
    short_of_hands_at_the_harvest_in(3, pay_kg)
}

/// [`short_of_hands_at_the_harvest`] in world `seed`.
fn short_of_hands_at_the_harvest_in(
    seed: u64,
    pay_kg: f64,
) -> (Sim, PermanentId, Vec<PermanentId>, Vec<PermanentId>, usize) {
    let mut sim = new_world(seed, 0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let hire = rules
        .catalog
        .index_of("core:activity/hired_work")
        .expect("working for hire is an activity");
    let ripe = |sim: &Sim| {
        let day = sim.now().day_index();
        sim.land()
            .fields
            .iter()
            .find(|f| f.task(&crop, day) == Some(civ_land::FieldTask::Reap))
            .map(|f| f.household)
    };
    // Live day by day until a crop is ripe.
    let mut employer = None;
    for _ in 0..300 {
        sim.advance_minutes(24 * 60).expect("advances");
        employer = ripe(&sim);
        if employer.is_some() {
            break;
        }
    }
    let employer = employer.expect("a crop ripens in the first season");
    let settlement = sim
        .people()
        .household(employer)
        .and_then(|x| x.settlement)
        .expect("the household has a settlement");
    let day = sim.now().day_index();
    // Its crop has stood ripe all but a day and a half of the grace before a quarter is lost.
    let grace = 0.25 / crop.standing_loss_per_day;
    let sown = day - i64::from(crop.grow_days) - (grace - 1.5).floor() as i64;
    let food: Vec<usize> = rules
        .catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kcal_per_kg > 0.0)
        .map(|(i, _)| i)
        .collect();
    let mut neighbours = Vec::new();
    {
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut() {
            if x.id == employer {
                // The grain to pay with.
                if let Some(kg) = x.stores.get_mut(crop.good) {
                    *kg = pay_kg;
                }
            } else if x.settlement == Some(settlement) {
                // The neighbours' harvest is in and their food is gone.
                for &g in &food {
                    if let Some(kg) = x.stores.get_mut(g) {
                        *kg = 0.0;
                    }
                }
                neighbours.push(x.id);
            }
        }
        let land = sim.land_mut_for_tests();
        for f in land.fields.iter_mut() {
            if f.household == employer {
                if f.stage == civ_land::FieldStage::Sown {
                    f.sown_day = sown;
                    f.work_h = 0.0;
                }
            } else if neighbours.contains(&f.household) {
                f.stage = civ_land::FieldStage::Fallow;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            }
        }
    }
    assert!(!neighbours.is_empty(), "the household has neighbours");
    sim.people_mut_for_tests().forget_views();
    let fields: Vec<PermanentId> = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household == employer)
        .map(|f| f.id)
        .collect();
    (sim, employer, neighbours, fields, hire)
}

/// A household with no grain to pay reapers with hires none, however short of hands (the ninth
/// coverage pass, §8 18, third; slice 1: no more than the grain it holds pays for).
#[test]
fn a_household_with_no_grain_to_pay_hires_no_reapers() {
    let (mut sim, _, neighbours, fields, hire) = short_of_hands_at_the_harvest(0.0);
    for _ in 0..3 * 24 {
        sim.advance_minutes(60).expect("advances");
        let hired = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| neighbours.contains(&p.household))
            .any(|(_, p)| {
                p.receipts.iter().any(|r| {
                    usize::from(r.chosen.def) == hire
                        && matches!(r.chosen.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
            });
        assert!(
            !hired,
            "nobody sets out to reap for a household that cannot pay"
        );
    }
    assert_eq!(sim.people().margins.reapings, 0);
}

/// Hired field work at the harvest (§8 17, fourth; research 08-10 §1.3: a household allocates
/// its hands across its own land and wage work by season): a household whose ripe crop has stood
/// so long that its own hands cannot reap it before it loses a quarter of itself hires reapers, as
/// a workshop hires hands, and pays them in grain; a neighbour with its own harvest in and its food
/// gone, for whom the wage is worth more than what the time would do at home, reaps for it.
#[test]
fn a_household_short_of_hands_at_the_harvest_hires_reapers() {
    let (mut sim, employer, neighbours, fields, hire) = short_of_hands_at_the_harvest(400.0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let worked = |sim: &Sim| -> f64 {
        sim.land()
            .fields
            .iter()
            .filter(|f| f.household == employer)
            .map(|f| f64::from(f.work_h) + f64::from(f.harvests) * 1e6)
            .sum()
    };
    let grain = crop.good;
    let wages = sim.people().transfers.get(civ_agents::Channel::Wage, grain);
    let margins = sim.people().margins;
    let mut hired = false;
    let mut told: Option<String> = None;
    for _ in 0..3 * 24 {
        sim.advance_minutes(60).expect("advances");
        // What the observer says of a reaper out for hire (§8 18, fourth).
        if told.is_none() {
            told = sim
                .people()
                .people
                .iter()
                .find(|(_, p)| {
                    usize::from(p.act.def) == hire
                        && matches!(p.act.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
                .map(|(_, p)| civ_sim::frames::people::doing(&sim, p));
        }
        hired = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| neighbours.contains(&p.household))
            .any(|(_, p)| {
                p.receipts.iter().any(|r| {
                    usize::from(r.chosen.def) == hire
                        && matches!(r.chosen.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
            });
        if hired && sim.people().transfers.get(civ_agents::Channel::Wage, grain) > wages {
            break;
        }
    }
    assert!(hired, "a neighbour set out to reap the field for hire");
    // The observer says it is reaping, and whose field it is, not working for wages at their own.
    let told = told.expect("a reaper was seen out for hire");
    let whose = civ_sim::frames::people::household_name(&sim, employer);
    assert!(told.contains("reaping for wages"), "{told}");
    assert!(told.contains(&format!("the field of {whose}")), "{told}");
    assert!(worked(&sim) > 0.0, "the field was reaped");
    assert!(
        sim.people().transfers.get(civ_agents::Channel::Wage, grain) > wages,
        "the reapers were paid in grain"
    );
    // The dashboard's harvest margins count each session paid, its hours and its pay (§8 18,
    // first), a part of the wages paid in the crop's grain.
    let m = sim.people().margins;
    let paid = sim.people().transfers.get(civ_agents::Channel::Wage, grain) - wages;
    assert!(m.reapings > margins.reapings, "{m:?}");
    assert!(m.reaped_h > margins.reaped_h, "{m:?}");
    let reaped_paid = m.reaped_paid_kg - margins.reaped_paid_kg;
    assert!(
        reaped_paid > 0.0 && reaped_paid <= paid + 1e-6,
        "{m:?} {paid}"
    );
}

/// The eighteenth coverage pass (§8 24, seventh's exact cuts, 63baac5 and 8a3ac2b): those out
/// for hire on a field are read from a list made at a decision or midnight and added to as each
/// takes such work up. A hand put out for hire by hand, as a test does, is not among those added,
/// so the list is let go with what else is derived (`forget_derived`) and made again. After an
/// hour of decisions has made the list, a neighbour set to do employer's `task` for hire on the
/// field its offer is for is counted against the offer as a look at everyone counts them: set out
/// for an hour less than it is short, an hour is offered still; for more than it is short, none.
/// Were the list kept, the hand would go unseen (the debug check fails) and the hours they give
/// offered again; were the offer cut short of half an hour left, the last hour would not be
/// offered.
fn a_hand_set_out_by_hand_is_counted_against_the_offer(
    mut sim: Sim,
    employer: PermanentId,
    neighbours: &[PermanentId],
    hire: usize,
    task: civ_land::FieldTask,
) {
    use civ_agents::person::{Step, Target};
    sim.advance_minutes(60).expect("advances");
    let offer = |sim: &mut Sim| {
        // The observer's offers, the hands out for hire gathered once for them all (live-scale
        // slice L09a), are those each household gives asked alone.
        let mut asked: Vec<PermanentId> = sim.land().fields.iter().map(|f| f.household).collect();
        asked.sort_unstable();
        asked.dedup();
        let alone: Vec<_> = sim.with_ctx_for_tests(|pop, ctx| {
            let one = |&h: &PermanentId| Some((h, pop.field_hire(ctx, h)?));
            asked.iter().filter_map(one).collect()
        });
        assert_eq!(sim.field_hire_offers(), alone);
        sim.with_ctx_for_tests(|pop, ctx| pop.field_hire(ctx, employer))
            .filter(|o| o.task == task)
    };
    let first = offer(&mut sim).expect("it offers the work");
    let short = first.hours;
    assert!(short >= 2.0, "{short} hours offered");
    let now = sim.now();
    let hand = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| neighbours.contains(&p.household))
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(now)))
        .filter(|(_, p)| !matches!(p.act.target, Target::Field(_)))
        .map(|(h, _)| h)
        .next()
        .expect("a grown neighbour");
    let set_out = |sim: &mut Sim, minutes: u32| {
        let p = sim
            .people_mut_for_tests()
            .people
            .get_mut(hand)
            .expect("alive");
        p.act.def = hire as u16;
        p.act.target = Target::Field(first.field);
        p.act.steps = vec![Step::Work { minutes }];
        p.act.step = 0;
        p.act.started = now;
        p.act.step_started = now;
    };
    let minutes = ((short - 1.0) * 60.0).round() as u32;
    set_out(&mut sim, minutes);
    let left = offer(&mut sim)
        .expect("the last hour is offered still")
        .hours;
    assert!(
        (left - (short - f64::from(minutes) / 60.0)).abs() < 1e-6,
        "{left} hours offered of {short} short, the hand giving {minutes} minutes"
    );
    set_out(&mut sim, (short * 60.0) as u32 + 120);
    assert_eq!(
        offer(&mut sim),
        None,
        "the hand set out covers the {short} hours short"
    );
}

/// `a_hand_set_out_by_hand_is_counted_against_the_offer` at the harvest, with grain enough that
/// the offer is all the hours short, not what it can pay for.
#[test]
fn a_reaper_set_out_by_hand_after_the_list_was_made_is_counted_against_the_offer() {
    // World 2: in world 3, since a hungry household could buy food (§9, "A hungry buyer is short
    // of the food it keeps"), and in world 1, since a household wants an oven only where it pays
    // (§9, "The best way it can work"), the neighbours' season leaves every grown one of them out
    // reaping for hire within the hour, and none is left to set out by hand.
    let (sim, employer, neighbours, _, hire) = short_of_hands_at_the_harvest_in(2, 5000.0);
    a_hand_set_out_by_hand_is_counted_against_the_offer(
        sim,
        employer,
        &neighbours,
        hire,
        civ_land::FieldTask::Reap,
    );
}

/// `a_hand_set_out_by_hand_is_counted_against_the_offer` at the sowing, as at the harvest.
#[test]
fn a_hand_set_out_to_sow_by_hand_after_the_list_was_made_is_counted_against_the_offer() {
    let (sim, employer, neighbours, _, hire) = short_of_hands_at_the_sowing(|x, grain| {
        if let Some(kg) = x.stores.get_mut(grain) {
            *kg = 50_000.0;
        }
    });
    a_hand_set_out_by_hand_is_counted_against_the_offer(
        sim,
        employer,
        &neighbours,
        hire,
        civ_land::FieldTask::Sow,
    );
}

/// Hours household `employer` takes to carry home the sheaves of a kilogram of `field`'s grain,
/// by the walk its people's decisions read (the wages count it in the work a field still needs,
/// 2026-12-01); 0 where the field cannot be reached, as the wages read it.
fn carry_h_per_kg(sim: &mut Sim, employer: PermanentId, field: PermanentId) -> f64 {
    let rules = sim.rules().clone();
    let crop = &rules.catalog.crops[rules.people.farm.crop];
    sim.with_ctx_for_tests(|pop, ctx| pop.walk_to_field_for_tests(ctx, employer, field))
        .map_or(0.0, |walk| {
            crop.carry_h_per_kg(
                rules.people.household.carry_kg,
                walk,
                rules.people.farm.carry_load_min,
            )
        })
}

/// The harvest wage bid up while hours go untaken (§8 21, twelfth; research 08-10 §5.6: faster
/// wage review for urgent seasonal tasks): a household whose crop has stood ripe all but a day and
/// a half of its grace, short of hands, offers more than the custom's share of what an hour of
/// the harvest brings, by `HARVEST_BID_PER_DAY` a day stood ripe, never past all of it. Before, it
/// offered the custom's share however long its crop had stood.
#[test]
fn a_household_whose_crop_has_stood_ripe_bids_the_harvest_wage_up() {
    let (mut sim, employer, _, _, _) = short_of_hands_at_the_harvest(400.0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let day = sim.now().day_index();
    let (kg_per_hour, field) = {
        let (hours, kg) = sim
            .with_ctx_for_tests(|pop, ctx| pop.reap_offer_for_tests(ctx, employer))
            .expect("it offers reaping");
        assert!(hours >= 0.5, "{hours} hours offered");
        // The field ripe longest, as the offer is for.
        let f = sim
            .land()
            .fields
            .iter()
            .filter(|f| {
                f.household == employer && f.task(&crop, day) == Some(civ_land::FieldTask::Reap)
            })
            .min_by_key(|f| (f.ripe_day(&crop), f.id))
            .cloned()
            .expect("a ripe field");
        (kg, f)
    };
    let water = match field.stage {
        civ_land::FieldStage::Sown => sim.land().climatology.expected_crop_factor(
            rules.people.farm.crop,
            f64::from(field.need_mm),
            f64::from(field.got_mm),
        ),
        _ => 1.0,
    };
    let expected = field.expected_kg(&crop, day, water);
    let remaining = field.remaining_work_h(
        &crop,
        day,
        expected,
        carry_h_per_kg(&mut sim, employer, field.id),
    );
    let share = kg_per_hour * remaining / expected;
    let stood = (day - field.ripe_day(&crop)) as f64;
    let custom = rules.people.firm.wage_share;
    let bid = (custom * (1.0 + population::HARVEST_BID_PER_DAY * stood)).min(1.0);
    assert!(stood > 1.0, "its crop has stood ripe {stood} days");
    assert!(
        (share - bid).abs() < 1e-9 && share > custom,
        "a share of {share} offered, {bid} bid, the custom {custom}, {stood} days ripe"
    );
}

/// Hired threshing (§8 21, twelfth; research 08-10 §1.3; 08-02 §3.2): a field whose sheaves
/// wait cannot be prepared or sown until they are threshed, so in the window for preparing
/// ground, a household whose sheaves and sowing need more hours than its members give over the
/// window's workable days left (here its last week) hires threshers, paying them out of the grain they thresh; a
/// neighbour whose fields are sown and whose food is gone threshes for it, and the observer says
/// it is threshing for wages. Before, threshing was never hired, and the field stood unsown.
#[test]
fn a_household_whose_sheaves_wait_into_the_sowing_hires_threshers() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let hire = rules
        .catalog
        .index_of("core:activity/hired_work")
        .expect("working for hire is an activity");
    // Live day by day until the window for preparing ground is open, its last week.
    let left = |day: i64| {
        i64::from(crop.sow_until_day) - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + 1
    };
    for _ in 0..400 {
        sim.advance_minutes(24 * 60).expect("advances");
        let day = sim.now().day_index();
        if crop.can_prepare(day) && (3..=8).contains(&left(day)) {
            break;
        }
    }
    let day = sim.now().day_index();
    assert!(
        crop.can_prepare(day),
        "the window for preparing ground is open"
    );
    let employer = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == rules.people.farm.crop)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    let settlement = sim
        .people()
        .household(employer)
        .and_then(|x| x.settlement)
        .expect("settled");
    let food: Vec<usize> = rules
        .catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kcal_per_kg > 0.0)
        .map(|(i, _)| i)
        .collect();
    let mut neighbours = Vec::new();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id != employer && x.settlement == Some(settlement) {
            for &g in &food {
                if let Some(kg) = x.stores.get_mut(g) {
                    *kg = 0.0;
                }
            }
            neighbours.push(x.id);
        }
    }
    // Its fields hold 4,000 kg of sheaves carried home (400 hours' threshing; `home_kg` since
    // 2026-11-30, when `sheaves_kg` became what lies at the field); the neighbours' are sown.
    let fields: Vec<PermanentId> = {
        let land = sim.land_mut_for_tests();
        let own: Vec<usize> = (0..land.fields.len())
            .filter(|&i| land.fields[i].household == employer)
            .collect();
        for &i in &own {
            let f = &mut land.fields[i];
            f.stage = civ_land::FieldStage::Reaped;
            f.home_kg = 4000.0 / own.len() as f32;
            f.work_h = 0.0;
        }
        for f in land.fields.iter_mut() {
            if neighbours.contains(&f.household) {
                f.stage = civ_land::FieldStage::Sown;
                f.sown_day = day;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            }
        }
        own.iter().map(|&i| land.fields[i].id).collect()
    };
    assert!(!neighbours.is_empty(), "the household has neighbours");
    sim.people_mut_for_tests().forget_views();
    let offer = sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer));
    let (task, hours, kg_per_hour) = offer.expect("it offers threshing");
    assert_eq!(task, civ_land::FieldTask::Thresh);
    assert!(hours >= 0.5, "{hours} hours offered");
    let share = kg_per_hour * crop.thresh_h_per_kg;
    assert!(
        (share - rules.people.firm.wage_share).abs() < 1e-9,
        "the custom's share of what an hour threshes: {share}"
    );
    let sheaves = |sim: &Sim| -> f64 {
        sim.land()
            .fields
            .iter()
            .filter(|f| fields.contains(&f.id))
            .map(|f| f64::from(f.home_kg))
            .sum()
    };
    let grain = crop.good;
    let wages = sim.people().transfers.get(civ_agents::Channel::Wage, grain);
    let mut told: Option<String> = None;
    let mut hired = false;
    for _ in 0..3 * 24 {
        sim.advance_minutes(60).expect("advances");
        if told.is_none() {
            told = sim
                .people()
                .people
                .iter()
                .find(|(_, p)| {
                    usize::from(p.act.def) == hire
                        && matches!(p.act.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
                .map(|(_, p)| civ_sim::frames::people::doing(&sim, p));
        }
        hired = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| neighbours.contains(&p.household))
            .any(|(_, p)| {
                p.receipts.iter().any(|r| {
                    usize::from(r.chosen.def) == hire
                        && matches!(r.chosen.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
            });
        if hired && sim.people().transfers.get(civ_agents::Channel::Wage, grain) > wages {
            break;
        }
    }
    assert!(hired, "a neighbour set out to thresh for hire");
    assert!(sheaves(&sim) < 4000.0 - 1e-6, "sheaves were threshed");
    assert!(
        sim.people().transfers.get(civ_agents::Channel::Wage, grain) > wages,
        "the threshers were paid in grain"
    );
    let told = told.expect("a thresher was seen out for hire");
    assert!(told.contains("threshing for wages"), "{told}");
}

/// The hired sowing's scene (§8 21, twelfth, third slice): the window for preparing ground in its
/// last week, a household whose fields lie fallow and broken, its stores set by `stores` (given
/// the household and the grain's index), among neighbours whose fields are sown and whose food is
/// gone. Gives the world, the household, its neighbours, its fields and the activity of working
/// for hire.
fn short_of_hands_at_the_sowing(
    stores: impl Fn(&mut civ_agents::person::Household, usize),
) -> (Sim, PermanentId, Vec<PermanentId>, Vec<PermanentId>, usize) {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let hire = rules
        .catalog
        .index_of("core:activity/hired_work")
        .expect("working for hire is an activity");
    let left = |day: i64| {
        i64::from(crop.sow_until_day) - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + 1
    };
    for _ in 0..400 {
        sim.advance_minutes(24 * 60).expect("advances");
        let day = sim.now().day_index();
        if crop.can_prepare(day) && (3..=8).contains(&left(day)) {
            break;
        }
    }
    let day = sim.now().day_index();
    assert!(
        crop.can_prepare(day),
        "the window for preparing ground is open"
    );
    let employer = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == rules.people.farm.crop)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    let settlement = sim
        .people()
        .household(employer)
        .and_then(|x| x.settlement)
        .expect("settled");
    let food: Vec<usize> = rules
        .catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kcal_per_kg > 0.0)
        .map(|(i, _)| i)
        .collect();
    let mut neighbours = Vec::new();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            stores(x, crop.good);
        } else if x.settlement == Some(settlement) {
            for &g in &food {
                if let Some(kg) = x.stores.get_mut(g) {
                    *kg = 0.0;
                }
            }
            neighbours.push(x.id);
        }
    }
    // Its fields lie fallow, broken, to be prepared and sown; the neighbours' are sown.
    let fields: Vec<PermanentId> = {
        let land = sim.land_mut_for_tests();
        for f in land.fields.iter_mut() {
            if f.household == employer {
                f.stage = civ_land::FieldStage::Fallow;
                f.broken = true;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            } else if neighbours.contains(&f.household) {
                f.stage = civ_land::FieldStage::Sown;
                f.sown_day = day;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            }
        }
        land.fields
            .iter()
            .filter(|f| f.household == employer)
            .map(|f| f.id)
            .collect()
    };
    assert!(!neighbours.is_empty(), "the household has neighbours");
    // It holds the seed to sow them: short of hands, not of seed (ground prepared beyond the
    // seed held would lapse unsown, so it is neither prepared nor hired for).
    let area: f64 = sim
        .land()
        .fields
        .iter()
        .filter(|f| fields.contains(&f.id))
        .map(|f| f.area_ha())
        .sum();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer
            && let Some(kg) = x.stores.get_mut(crop.seed_good)
        {
            *kg = kg.max(area * crop.seed_kg_per_ha);
        }
    }
    sim.people_mut_for_tests().forget_views();
    (sim, employer, neighbours, fields, hire)
}

/// Hired preparing and sowing (§8 21, twelfth, third slice; research 08-10 §1.3; 04-02 §1.3): in
/// the window's last week, a household whose fallow fields need more preparing and sowing than its
/// members give over the workable days left hires hands, paying the custom's share of what an hour
/// of the field's work brings out of the grain it holds; a neighbour whose own fields are sown and
/// whose food is gone prepares ground for it, and the observer says so. Before, only reaping and
/// threshing were hired.
#[test]
fn a_household_short_of_hands_at_the_sowing_hires_them() {
    let (mut sim, employer, neighbours, fields, hire) = short_of_hands_at_the_sowing(|x, grain| {
        // The grain to pay with.
        if let Some(kg) = x.stores.get_mut(grain) {
            *kg = 600.0;
        }
    });
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let offer = sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer));
    let (task, hours, _) = offer.expect("it offers preparing and sowing");
    assert_eq!(task, civ_land::FieldTask::Sow);
    assert!(hours >= 0.5, "{hours} hours offered");
    let worked = |sim: &Sim| -> f64 {
        sim.land()
            .fields
            .iter()
            .filter(|f| fields.contains(&f.id))
            .map(|f| {
                f64::from(f.work_h)
                    + match f.stage {
                        civ_land::FieldStage::Fallow => 0.0,
                        _ => 1e6,
                    }
            })
            .sum()
    };
    let before = worked(&sim);
    let grain = crop.good;
    let wages = sim.people().transfers.get(civ_agents::Channel::Wage, grain);
    let mut told: Option<String> = None;
    let mut hired = false;
    for _ in 0..3 * 24 {
        sim.advance_minutes(60).expect("advances");
        if told.is_none() {
            told = sim
                .people()
                .people
                .iter()
                .find(|(_, p)| {
                    usize::from(p.act.def) == hire
                        && matches!(p.act.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
                .map(|(_, p)| civ_sim::frames::people::doing(&sim, p));
        }
        hired = sim
            .people()
            .people
            .iter()
            .filter(|(_, p)| neighbours.contains(&p.household))
            .any(|(_, p)| {
                p.receipts.iter().any(|r| {
                    usize::from(r.chosen.def) == hire
                        && matches!(r.chosen.target, civ_agents::person::Target::Field(f)
                            if fields.contains(&f))
                })
            });
        if hired && sim.people().transfers.get(civ_agents::Channel::Wage, grain) > wages {
            break;
        }
    }
    assert!(hired, "a neighbour set out to work the ground for hire");
    assert!(worked(&sim) > before, "the ground was worked");
    assert!(
        sim.people().transfers.get(civ_agents::Channel::Wage, grain) > wages,
        "the hands were paid in grain"
    );
    let told = told.expect("a hand was seen out for hire");
    assert!(
        told.contains("preparing ground for wages") || told.contains("sowing for wages"),
        "{told}"
    );
}

/// Hired preparing is bounded by the seed held (§8 31, eleventh): a household short of hands
/// offers to have prepared only the ground its seed will sow, the ground under way first, as its
/// own members prepare; with no seed it hires none. Before, it paid hands to prepare ground that
/// lapsed unsown.
#[test]
fn a_household_hires_preparing_only_for_the_ground_its_seed_sows() {
    let (mut sim, employer, _, fields, _) = short_of_hands_at_the_sowing(|x, grain| {
        if let Some(kg) = x.stores.get_mut(grain) {
            *kg = 5000.0;
        }
    });
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let set_seed = |sim: &mut Sim, kg: f64| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                x.stores[crop.seed_good] = kg;
            }
        }
        sim.people_mut_for_tests().forget_views();
    };
    let offer = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
            .map(|(_, hours, _)| hours)
    };
    let all = offer(&mut sim).expect("short of hands with the seed for all its ground");
    assert!(fields.len() >= 2, "{} fields", fields.len());
    // Seed for one field: the hours offered are no more than one field's preparing and sowing.
    let one_ha = sim
        .land()
        .fields
        .iter()
        .find(|f| fields.contains(&f.id))
        .map(|f| f.area_ha())
        .expect("a field");
    set_seed(&mut sim, one_ha * crop.seed_kg_per_ha);
    let one = offer(&mut sim).unwrap_or(0.0);
    let one_field_h = one_ha * (crop.prepare_h_per_ha + crop.sow_h_per_ha);
    assert!(
        one <= one_field_h + 1e-6 && one < all,
        "{one} hours offered for one field's seed ({one_field_h} h a field), {all} for all"
    );
    set_seed(&mut sim, 0.0);
    assert_eq!(
        offer(&mut sim),
        None,
        "no seed, no ground prepared for hire"
    );
}

/// World 2 at the first midnight with `days_left` days of the sowing window to run (1: its last
/// day), its first household with a field of the crop left to one member, 30 years old (a full
/// day's work an hour), with the seed and grain it needs; its fields all sown. Returns the world,
/// the household, the member and the household's fields. Not world 3: its village stands 14
/// minutes from where the valley's river, too big to wade, enters the map, and reached its far
/// bank only round that entry, a way that does not exist beyond the map and is closed (§9, "A
/// river entering from beyond the map is not walked round"); its months to the sowing then go
/// otherwise, and on the window's last day the one member works at a building all day rather
/// than sowing. World 2's village reaches nearly all its map either way.
fn alone_at_the_sowing(days_left: i64) -> (Sim, PermanentId, PermanentId, Vec<PermanentId>) {
    let mut sim = new_world(2, 0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let left = |day: i64| {
        i64::from(crop.sow_until_day) - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + 1
    };
    for _ in 0..400 {
        let day = sim.now().day_index();
        let held = sim
            .land()
            .fields
            .iter()
            .any(|f| usize::from(f.crop) == rules.people.farm.crop);
        let midnight = until_hour(&sim, 0);
        if held && midnight == 0 && crop.can_sow(day) && left(day) == days_left {
            break;
        }
        sim.advance_minutes(if midnight == 0 { 24 * 60 } else { midnight })
            .expect("advances");
    }
    let day = sim.now().day_index();
    assert!(
        crop.can_sow(day) && left(day) == days_left,
        "{days_left} days of the sowing window left"
    );
    let hh = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == rules.people.farm.crop)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    let now = sim.now();
    let members = sim
        .people()
        .household(hh)
        .map(|x| x.members.clone())
        .expect("the household");
    let worker = members
        .iter()
        .copied()
        .max_by(|&a, &b| {
            let age = |m| sim.people().person(m).map_or(0.0, |p| p.age_years(now));
            age(a).total_cmp(&age(b)).then(b.cmp(&a))
        })
        .expect("a member");
    for &m in members.iter().filter(|&&m| m != worker) {
        sim.die_for_tests(m);
    }
    let fields: Vec<PermanentId> = {
        let land = sim.land_mut_for_tests();
        for f in land.fields.iter_mut().filter(|f| f.household == hh) {
            f.stage = civ_land::FieldStage::Sown;
            f.sown_day = day;
            f.work_h = 0.0;
            f.sheaves_kg = 0.0;
        }
        land.fields
            .iter()
            .filter(|f| f.household == hh)
            .map(|f| f.id)
            .collect()
    };
    let pop = sim.people_mut_for_tests();
    if let Some((_, p)) = pop.people.iter_mut().find(|(_, p)| p.id == worker) {
        p.born = civ_core::SimTime::from_minutes(now.minutes() - 30 * 365 * 1440);
    }
    if let Some((_, x)) = pop.households.iter_mut().find(|(_, x)| x.id == hh) {
        x.stores[crop.seed_good] = 200.0;
        x.stores[crop.good] = 2000.0;
        x.stores_at = now;
    }
    pop.forget_views();
    (sim, hh, worker, fields)
}

/// A field whose last sowing is a session's work is sown by it (plan §8 36, thirtieth (a)): on
/// the window's last day, a household's field wants 100.3 minutes of its one member's sowing to
/// be sown. Before, the session sized to finish it was rounded to 100 minutes, the field was left
/// 0.005 h short of sown, nobody came back for so little, and at midnight it lapsed, its seed
/// with it.
#[test]
fn a_field_whose_last_sowing_is_one_session_is_sown_by_it() {
    let (mut sim, _, worker, fields) = alone_at_the_sowing(1);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let field = fields[0];
    let needed = {
        let land = sim.land_mut_for_tests();
        let f = land
            .fields
            .iter_mut()
            .find(|f| f.id == field)
            .expect("the field");
        f.stage = civ_land::FieldStage::Prepared;
        let needed = f.stage_work_h(&crop);
        f.work_h = (needed - 100.3 / 60.0) as f32;
        needed
    };
    sim.people_mut_for_tests().forget_views();
    let pace = sim
        .people()
        .person(worker)
        .map(|p| {
            civ_agents::params::interpolate(&rules.people.capacity_by_age, p.age_years(sim.now()))
        })
        .expect("the worker");
    assert!(
        (pace - 1.0).abs() < 1e-9,
        "a full hour's work an hour: {pace}"
    );
    sim.advance_minutes(24 * 60 - 1).expect("advances");
    let f = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .expect("the field");
    assert!(
        f.stage == civ_land::FieldStage::Sown,
        "{:?}, {:.6} h of {needed} h sown",
        f.stage,
        f.work_h
    );
}

/// Hired sowing pays only from grain to spare (§8 21, twelfth, third slice; the coordinator's
/// review of d5dd5b1): at the sowing the next harvest is months off, so a household short of hands
/// pays its hands only from what it holds beyond the food that sees it to that harvest (the
/// market's keep). One whose grain is its only food and only just feeds it offers no sowing.
/// Before, it offered as much as all its grain would pay for.
#[test]
fn a_household_whose_grain_only_feeds_it_to_the_harvest_hires_no_sowing() {
    let (mut sim, employer, _, _, _) = short_of_hands_at_the_sowing(|x, grain| {
        if let Some(kg) = x.stores.get_mut(grain) {
            *kg = 5000.0;
        }
    });
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let goods = rules.catalog.goods.clone();
    // Grain its only food, as much of it as it keeps to see it to its harvest.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            for (g, d) in goods.iter().enumerate() {
                if d.purpose == civ_agents::params::GoodUse::Food
                    && g != crop.good
                    && !d.kept_back()
                {
                    x.stores[g] = 0.0;
                }
            }
        }
    }
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, employer))[crop.good];
    assert!(keep > 1.0, "it keeps grain for its harvest: {keep} kg");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            x.stores[crop.good] = keep;
        }
    }
    let offer = sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer));
    assert!(
        offer.is_none_or(|(task, _, _)| task != civ_land::FieldTask::Sow),
        "with {keep} kg, all it keeps to eat until its harvest, it offers no sowing: {offer:?}"
    );
}

/// Hired field work keeps the weather (ADR-0012 §5; plan §9, "Hired field work keeps the
/// weather"): rain, snow lying or frost keep work that turns the soil off the ground, a hand hired
/// for it as the household's own. A household short of hands at the sowing offers its preparing
/// and sowing on a dry day; on a day wet from first to last it offers none, no neighbour sets out
/// to work its ground for hire, nobody works it and no wage is paid. Before, a hand hired to sow
/// worked through a wet day while the household's own sowing was held back by the wet ground.
#[test]
fn a_hired_hand_does_no_field_work_on_a_wet_day() {
    let (mut sim, employer, neighbours, fields, hire) = short_of_hands_at_the_sowing(|x, grain| {
        // The grain to pay with.
        if let Some(kg) = x.stores.get_mut(grain) {
            *kg = 600.0;
        }
    });
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let weather = rules.land.weather.clone();
    // Today's rain, `precip_mm`, with no snow lying and the day well above freezing, so only the
    // rain can keep anyone off the ground.
    let set = |sim: &mut Sim, precip_mm: f64| {
        let w = &mut sim.land_mut_for_tests().weather;
        w.today.precip_mm = precip_mm as f32;
        w.today.wet = precip_mm > 0.0;
        w.snow_mm.iter_mut().for_each(|s| *s = 0.0);
        let warm = (weather.frozen_below_c + 20.0) as f32;
        w.today.mean_c = w.today.mean_c.max(warm);
        w.today.max_c = w.today.max_c.max(w.today.mean_c);
        sim.people_mut_for_tests().forget_views();
    };
    let at = sim
        .land()
        .fields
        .iter()
        .find(|f| fields.contains(&f.id))
        .map(|f| f.rect.centre_m())
        .expect("a field");
    let unworkable = |sim: &Sim| sim.land().unworkable_at(&sim.rules().land, sim.map(), at);
    let offer = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
            .map(|(task, _, _)| task)
    };
    // The premise: dry, it offers preparing and sowing.
    set(&mut sim, 0.0);
    assert_eq!(unworkable(&sim), None, "the ground can be worked");
    assert_eq!(
        offer(&mut sim),
        Some(civ_land::FieldTask::Sow),
        "on a dry day it offers preparing and sowing"
    );
    // Wet: the same household, the same fields, the same day.
    set(&mut sim, 2.0 * weather.wet_ground_mm);
    assert_eq!(
        unworkable(&sim),
        Some(civ_land::Unworkable::Wet),
        "the ground is too wet to work"
    );
    let wet = offer(&mut sim);
    assert!(
        wet.is_none_or(|task| !task.turns_soil()),
        "on a wet day it offers no work that turns the soil: {wet:?}"
    );
    // Whoever was out on its ground since before the hour the scene makes wet puts the work down,
    // as nobody would have taken it up on a day wet from its first minute.
    let out: Vec<PermanentId> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| {
            matches!(p.act.target, civ_agents::person::Target::Field(f) if fields.contains(&f))
        })
        .map(|(_, p)| p.id)
        .collect();
    for id in out {
        sim.people_mut_for_tests().restart(id);
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, id));
    }
    // Through the rest of the day, wet throughout, nobody works its ground for hire.
    let worked = |sim: &Sim| -> f64 {
        sim.land()
            .fields
            .iter()
            .filter(|f| fields.contains(&f.id))
            .map(|f| {
                f64::from(f.work_h)
                    + match f.stage {
                        civ_land::FieldStage::Fallow => 0.0,
                        _ => 1e6,
                    }
            })
            .sum()
    };
    let (start, day) = (sim.now(), sim.now().day_index());
    let before = worked(&sim);
    let wages = sim
        .people()
        .transfers
        .get(civ_agents::Channel::Wage, crop.good);
    loop {
        let left = civ_core::time::MINUTES_PER_DAY - sim.now().minute_of_day() - 1;
        if left <= 0 {
            break;
        }
        sim.advance_minutes(left.min(60)).expect("advances");
        assert_eq!(sim.now().day_index(), day, "the same day");
        set(&mut sim, 2.0 * weather.wet_ground_mm);
    }
    let hired: Vec<PermanentId> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| neighbours.contains(&p.household))
        .filter(|(_, p)| {
            p.receipts.iter().any(|r| {
                r.at >= start
                    && usize::from(r.chosen.def) == hire
                    && matches!(r.chosen.target, civ_agents::person::Target::Field(f)
                        if fields.contains(&f))
            })
        })
        .map(|(_, p)| p.id)
        .collect();
    assert!(
        hired.is_empty(),
        "nobody sets out to work the ground for hire on a wet day: {hired:?}"
    );
    assert_eq!(worked(&sim), before, "the ground is not worked");
    assert_eq!(
        sim.people()
            .transfers
            .get(civ_agents::Channel::Wage, crop.good),
        wages,
        "no wage is paid for it"
    );
}

/// Fuel weighed with hunger (§8 18, sixth; research 08-23 §4, §6): a household short of both
/// fuel and food it can eat as it is, whose grain waits on a fire, weighs firewood by the meals it
/// makes possible, not only by the hours of gathering it saves. A grown woman alone, able to
/// gather her own wood and so saving little by buying it, holds grain beyond her year but no fuel
/// and nothing ready to eat; her neighbours hold firewood to spare. Before, the firewood was worth
/// only the gathering it saved, too little for what they ask; now it is worth the bread it bakes,
/// and she buys it.
#[test]
fn one_whose_grain_waits_on_a_fire_weighs_firewood_by_the_meals_it_makes() {
    let (mut sim, hh, wood) = grain_waits_on_a_fire(0.0);
    let deal = sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, hh, None));
    assert!(
        deal.is_some_and(|(g, units, _)| g == wood && units >= 1.0),
        "she would buy firewood for the bread it bakes: {deal:?}"
    );
}

/// The edge of fuel weighed with hunger (§8 19, second; §8 21, seventh): her food waits on a fire
/// while she holds less than a day's burning (`LEAN_FUEL_DAYS`), and no longer only while she
/// holds none. With half a kilogram of firewood, too little to keep her hearth to tomorrow's
/// meals, she weighs firewood by the bread it bakes and buys it, as with none. Before, any fuel
/// held at all ended the waiting, and the half kilogram was weighed only by the gathering it saved.
#[test]
fn one_holding_less_than_a_day_s_firewood_weighs_it_by_the_meals_it_makes() {
    let (mut sim, hh, wood) = grain_waits_on_a_fire(0.5);
    let deal = sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, hh, None));
    assert!(
        deal.is_some_and(|(g, units, _)| g == wood && units >= 1.0),
        "with less than a day's firewood, she would buy it for the bread it bakes: {deal:?}"
    );
}

/// The other side of that edge (§8 19, second; §8 21, seventh): holding more than a day's burning,
/// her grain does not wait on a fire, the firewood is weighed by the gathering it saves, as
/// before, and is not her best purchase.
#[test]
fn with_firewood_for_more_than_a_day_it_is_weighed_by_the_gathering_it_saves() {
    let (mut sim, hh, wood) = grain_waits_on_a_fire(0.5);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores = population::stores_now(x, now, &params, &goods);
            x.stores_at = now;
            x.stores[wood] = 1.5
                * population::LEAN_FUEL_DAYS
                * population::fuel_per_day(&params, x.members.len(), now.day_index());
        }
    }
    let deal = sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, hh, None));
    assert!(
        deal.is_none_or(|(g, _, _)| g != wood),
        "with more than a day's firewood held, her grain does not wait on a fire: {deal:?}"
    );
}

/// The claim of the scene above, pinned beside its assertion (§8 22, first): its "not her best
/// purchase" rests on what else her neighbours offer, so this asks the claim itself. Holding a day
/// and a half's burning, her grain does not wait on a fire, and firewood carries no hunger term:
/// the fuel she wants before she can eat is nothing. Under a day's, as in the scene of half a
/// kilogram, it is her hearth's days less what she holds.
#[test]
fn with_firewood_for_more_than_a_day_her_grain_does_not_wait_on_a_fire() {
    let (mut sim, hh, wood) = grain_waits_on_a_fire(0.5);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let now = sim.now();
    let day = |sim: &Sim| {
        let n = sim.people().household(hh).expect("household").members.len();
        population::fuel_per_day(&params, n, sim.now().day_index())
    };
    let burn = day(&sim);
    let wanted =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.fire_wanted_kg_for_tests(ctx, hh));
    let keep = params.household.fuel_target_days * burn;
    let under = wanted(&mut sim);
    assert!(
        (under - (keep - 0.5)).abs() < 1e-6,
        "under a day's burning she wants her hearth's days less what she holds: {under} of {keep}"
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores = population::stores_now(x, now, &params, &goods);
            x.stores_at = now;
            x.stores[wood] = 1.5 * population::LEAN_FUEL_DAYS * burn;
        }
    }
    assert_eq!(
        wanted(&mut sim),
        0.0,
        "with a day and a half's burning her grain does not wait on a fire"
    );
}

/// The scene of fuel weighed with hunger: a grown woman alone, able to gather, holding grain beyond
/// her year and nothing else to eat, with `held_wood` kilograms of firewood, among neighbours who
/// offer firewood. Gives the world, her household and the firewood's index.
fn grain_waits_on_a_fire(held_wood: f64) -> (Sim, PermanentId, usize) {
    let mut sim = new_world(3, 0);
    sim.advance_minutes(200 * 24 * 60).expect("advances");
    let (hh, woman) = lone_elder(&mut sim, 38.0, 450.0);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let wood = goods
        .iter()
        .position(|g| g.id == "core:good/firewood")
        .expect("firewood");
    let now = sim.now();
    {
        let pop = sim.people_mut_for_tests();
        for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == woman) {
            let reserve = population::reserve_kcal(p, now, &params);
            p.energy_kcal = (-0.4 * reserve) as f32;
            p.needs_at = now;
        }
        for (_, x) in pop.households.iter_mut() {
            let held = population::stores_now(x, now, &params, &goods);
            x.stores = held;
            x.stores_at = now;
            for (g, d) in goods.iter().enumerate() {
                if d.purpose == civ_agents::params::GoodUse::Fuel {
                    x.stores[g] = 0.0;
                }
                // Nothing she can eat as it is: only the grain, which waits on a fire.
                if x.id == hh
                    && d.purpose == civ_agents::params::GoodUse::Food
                    && d.id != "core:good/grain"
                {
                    x.stores[g] = 0.0;
                }
            }
            if x.id != hh {
                let keep = params.household.fuel_target_days
                    * population::fuel_per_day(&params, x.members.len(), now.day_index());
                x.stores[wood] = 1.5 * keep;
            }
        }
    }
    // Her neighbours review their offers, and post the firewood they hold to spare.
    sim.advance_minutes(24 * 60).expect("lives");
    {
        let now = sim.now();
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut() {
            let held = population::stores_now(x, now, &params, &goods);
            x.stores = held;
            x.stores_at = now;
            for (g, d) in goods.iter().enumerate() {
                if x.id == hh
                    && (d.purpose == civ_agents::params::GoodUse::Fuel
                        || (d.purpose == civ_agents::params::GoodUse::Food
                            && d.id != "core:good/grain"))
                {
                    x.stores[g] = 0.0;
                }
            }
            // And of firewood, what the scene gives her.
            if x.id == hh {
                x.stores[wood] = held_wood;
            }
        }
    }
    let offered = sim
        .people()
        .households
        .iter()
        .any(|(_, x)| x.id != hh && x.offers.iter().any(|o| usize::from(o.good) == wood));
    assert!(offered, "a neighbour offers firewood");
    (sim, hh, wood)
}

/// Fuel offered at market (§8 17, fifth; research 08-16 §1.4: fuel is a household necessity and an
/// input; the lone-elders entry's "Not yet"): an elder of 72, alone, past gathering firewood, holds
/// more grain than their year needs and a quern, but no fuel; the neighbours hold firewood
/// beyond their hearths' days but not so much that they can give it (twice those days). A
/// household with wood to spare offers it as it offers food, and the elder buys firewood at a
/// neighbour's door, paying from what they hold beyond what they keep. Before, firewood was never offered, and with nobody able to
/// give it, none came to them.
#[test]
fn a_lone_elder_with_no_firewood_buys_it_from_a_neighbour_with_wood_to_spare() {
    let mut sim = new_world(3, 0);
    // Past the band's first harvest and its homes.
    sim.advance_minutes(200 * 24 * 60).expect("advances");
    let (hh, elder) = lone_elder(&mut sim, 72.3, 450.0);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let wood = index("core:good/firewood");
    let start = sim.now();
    {
        let pop = sim.people_mut_for_tests();
        for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == elder) {
            let reserve = population::reserve_kcal(p, start, &params);
            p.energy_kcal = (-0.4 * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = start;
        }
    }
    // Each neighbour holds half as much firewood again as its hearth's days: some to spare, none
    // to give.
    let stock = |sim: &mut Sim| {
        let now = sim.now();
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id != hh) {
            let keep = params.household.fuel_target_days
                * population::fuel_per_day(&params, x.members.len(), now.day_index());
            let held = population::stores_now(x, now, &params, &goods);
            x.stores = held;
            x.stores_at = now;
            for (g, d) in goods.iter().enumerate() {
                if d.purpose == civ_agents::params::GoodUse::Fuel {
                    x.stores[g] = 0.0;
                }
            }
            x.stores[wood] = 1.5 * keep;
        }
    };
    let settlement = sim
        .people()
        .household(hh)
        .and_then(|x| x.settlement)
        .expect("their settlement");
    // The elder bought firewood at a neighbour's door: a trade at the market with firewood the
    // good sold and their household the buyer (before, firewood only ever passed as payment).
    let mut bought = 0.0;
    for _ in 0..30 {
        stock(&mut sim);
        let gives = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| x.id != hh)
            .any(|(_, x)| population::spare_fuel_kg(x, sim.now(), &params, &goods) > 0.0);
        assert!(!gives, "no neighbour can give firewood");
        let since = sim.now();
        sim.advance_minutes(24 * 60).expect("lives");
        bought += sim.people().market(settlement).map_or(0.0, |m| {
            m.recent
                .iter()
                .filter(|t| t.at >= since && usize::from(t.good) == wood && t.buyer == hh)
                .map(|t| f64::from(t.units))
                .sum::<f64>()
        });
        if bought > 0.0 {
            break;
        }
    }
    assert!(
        bought > 0.0,
        "the elder bought firewood at a neighbour's door"
    );
    let x = sim.people().household(hh).expect("their household");
    assert!(
        x.flows.get(Flow::Received, wood) >= bought - 1e-6,
        "the firewood bought came to them"
    );
    // The dashboard's harvest margins read fuel traded from what moved by sale and barter (§8 18,
    // first): the firewood bought is among it.
    let t = &sim.people().transfers;
    let traded = t.get(civ_agents::Channel::Sale, wood) + t.get(civ_agents::Channel::Barter, wood);
    assert!(traded >= bought - 1e-6, "{traded} traded, {bought} bought");
}

/// The hearth's fuel kept from the kiln (§9, "Households short of fuel at night: the pottery
/// fire took the hearth's wood"; research 08-23 §6): a recipe that makes no food may burn only the
/// fuel beyond the hearth's days (`fuel_target_days`), as only that is offered for sale; cooking
/// takes it as before. Before, a pot firing (12 kg of wood a pot) took every stick, and the
/// household sat the night with a cold hearth: about one household-night in twelve, lived.
#[test]
fn the_hearth_s_days_of_firewood_are_kept_from_the_pottery_fire() {
    let mut sim = new_world(1, 30);
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (wood, clay) = (index("core:good/firewood"), index("core:good/clay"));
    let pots = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/make_pots")
        .expect("pots");
    let now = sim.now();
    let (hh, who, members) = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| !x.members.is_empty())
        .min_by_key(|(_, x)| x.id)
        .map(|(_, x)| {
            let who = x
                .members
                .iter()
                .copied()
                .find(|&m| {
                    sim.people()
                        .person(m)
                        .is_some_and(|p| p.age_years(now) >= 20.0)
                })
                .expect("an adult");
            (x.id, who, x.members.len())
        })
        .expect("a household");
    let keep = params.household.fuel_target_days
        * population::fuel_per_day(&params, members, now.day_index());
    // Firewood for the hearth's days and 2 kg more, clay for many: six hours of making, a pot's
    // work and 12 kg of its wood, burn only the 2 kg, and the hearth's days are left.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.settle_stores(now, &goods, &|d| {
                population::fuel_per_day(&params, members, d)
            });
            for (g, d) in goods.iter().enumerate() {
                if d.purpose == civ_agents::params::GoodUse::Fuel {
                    x.stores[g] = 0.0;
                }
            }
            x.stores[wood] = keep + 2.0;
            x.stores[clay] = 200.0;
        }
    }
    let used_before = sim
        .people()
        .household(hh)
        .expect("household")
        .flows
        .get(Flow::Used, wood);
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, pots, 360));
    let x = sim.people().household(hh).expect("household");
    let used = x.flows.get(Flow::Used, wood) - used_before;
    assert!(
        used > 0.0 && used <= 2.0 + 1e-9,
        "a share of a pot fired: {used} kg"
    );
    assert!(
        x.stores[wood] >= keep - 1e-9,
        "the hearth's days are kept: {} of {keep}",
        x.stores[wood]
    );
    // Lived: the hearth holds fuel at every midnight but a rare few, where the kiln's firings
    // emptied it on 61 of 732 household-nights before.
    let mut sim = new_world(1, 30);
    let (mut nights, mut cold) = (0, 0);
    for _ in 0..120 {
        sim.advance_minutes(24 * 60).expect("lives");
        let now = sim.now();
        for (_, x) in sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
        {
            let held = population::stores_now(x, now, &params, &goods);
            nights += 1;
            if civ_agents::person::fuel_kg(&held, &goods) <= 0.0 {
                cold += 1;
            }
        }
    }
    assert!(
        cold * 100 <= nights,
        "{cold} cold hearths in {nights} household-nights"
    );
}

/// A meal tied to its fuel (§8 20, eleventh; research 08-23 §4, 08-24): the hearth's daily burn
/// holds the day's dishes. A household holding under a day's burning eats what needs no fire
/// first and its boiled dishes last; the groats it would have boiled are kept, and its hearth burns
/// less by their wood (1.4 kg a kilogram of groats). With fuel for days it eats the groats, the
/// most perishable, as before, and burns its full rate.
#[test]
fn a_household_short_of_fuel_skips_its_porridge_and_burns_less_by_its_wood() {
    let meal = |fuel_days: f64| {
        let mut sim = new_world(3, 0);
        let params = sim.rules().people.clone();
        let goods = sim.rules().catalog.goods.clone();
        let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
        let (wood, groats, provisions) = (
            index("core:good/firewood"),
            index("core:good/groats"),
            index("core:good/provisions"),
        );
        let now = sim.now();
        let (hh, who, members) = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
            .min_by_key(|(_, x)| x.id)
            .map(|(_, x)| (x.id, x.members[0], x.members.len()))
            .expect("a household");
        let burn = population::fuel_per_day(&params, members, now.day_index());
        {
            let pop = sim.people_mut_for_tests();
            for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id == hh) {
                x.stores = population::stores_now(x, now, &params, &goods);
                x.stores_at = now;
                for (g, d) in goods.iter().enumerate() {
                    if matches!(
                        d.purpose,
                        civ_agents::params::GoodUse::Food | civ_agents::params::GoodUse::Fuel
                    ) {
                        x.stores[g] = 0.0;
                    }
                }
                x.stores[groats] = 5.0;
                x.stores[provisions] = 5.0;
                x.stores[wood] = fuel_days * burn;
            }
            for (_, p) in pop.people.iter_mut().filter(|(_, p)| p.id == who) {
                p.energy_kcal = -1500.0;
                p.needs_at = now;
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.eat_for_tests(ctx, who));
        let x = sim.people().household(hh).expect("household").clone();
        // Six hours on, the hearth has burned what it burns, less any dishes skipped.
        let later = civ_core::SimTime::from_minutes(now.minutes() + 6 * 60);
        let left = population::stores_now(&x, later, &params, &goods);
        (
            5.0 - x.stores[groats],
            5.0 - x.stores[provisions],
            fuel_days * burn - left[wood],
            burn * 0.25,
        )
    };
    // With fuel for days: the groats boiled, the full rate burned.
    let (groats, provisions, burned, quarter) = meal(5.0);
    assert!(groats > 0.1, "{groats} kg of groats eaten");
    assert_eq!(provisions, 0.0);
    assert!((burned - quarter).abs() < 1e-9, "{burned} of {quarter}");
    // Short, half a day's: the provisions eaten instead, and the hearth burns less by the groats'
    // wood, the same kilograms as were boiled above.
    let (kept, eaten, short_burned, _) = meal(0.5);
    assert_eq!(kept, 0.0, "the porridge skipped");
    assert!(eaten > 0.1, "{eaten} kg of provisions eaten");
    assert!(
        (short_burned - (quarter - 1.4 * groats)).abs() < 1e-9,
        "{short_burned} burned: a quarter day's {quarter} less 1.4 × {groats}"
    );
}

/// A household merged into another hands it its buildings, and the index of buildings by
/// household knows at once (§9, "Three exact serial cuts in the household day": the index is
/// checked against a scan of every building under debug assertions, so the plan of the household
/// that took them, weighed straight after, must find them as the scan does).
#[test]
fn buildings_handed_over_in_a_merge_are_the_plans_of_the_household_that_took_them() {
    let mut sim = new_world(3, 0);
    let with_buildings = |sim: &Sim| -> Vec<PermanentId> {
        let mut ids: Vec<PermanentId> = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
            .filter(|(_, x)| sim.land().buildings.iter().any(|b| b.household == x.id))
            .map(|(_, x)| x.id)
            .collect();
        ids.sort_unstable();
        ids
    };
    let mut days = 0;
    while with_buildings(&sim).len() < 2 {
        assert!(days < 120, "two households with a building within 120 days");
        sim.advance_minutes(24 * 60).expect("advances");
        days += 1;
    }
    let ids = with_buildings(&sim);
    let (from, to) = (ids[0], ids[1]);
    let member =
        |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").members[0];
    // Both weigh their plans first, so the index stands before the merge.
    for h in [from, to] {
        let m = member(&sim, h);
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, m));
    }
    let theirs: Vec<PermanentId> = sim
        .land()
        .buildings
        .iter()
        .filter(|b| b.household == from)
        .map(|b| b.id)
        .collect();
    assert!(!theirs.is_empty());
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, from, to));
    assert!(
        theirs.iter().all(|&id| sim
            .land()
            .buildings
            .iter()
            .any(|b| b.id == id && b.household == to)),
        "the buildings went to the household joined"
    );
    // Its plan weighed at once reads them from the index as a scan finds them.
    let m = member(&sim, to);
    sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, m));
    sim.advance_minutes(60).expect("lives on");
}

/// The wood of dishes skipped while short of fuel (§8 20, eleventh) is owed back to the burn of
/// the wood it was saved from (§8 21, third): a household merged into another passes its credit
/// with its stores, and a credit saved mid-day loads as it was.
#[test]
fn the_wood_of_skipped_dishes_passes_in_a_merge_and_saves_mid_day() {
    let mut sim = new_world(3, 0);
    sim.advance_minutes(6 * 60 + 17).expect("advances");
    let (from, to) = {
        let mut ids: Vec<_> = sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        ids.sort_unstable();
        (ids[0], ids[1])
    };
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == from || x.id == to {
            x.stores = population::stores_now(x, now, &params, &goods);
            x.stores_at = now;
            x.fuel_credit_kg = if x.id == from { 1.5 } else { 0.25 };
        }
    }
    // Saved and loaded mid-day, the credit is as it was.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "credit",
    )
    .expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    for id in [from, to] {
        assert_eq!(
            loaded
                .people()
                .household(id)
                .expect("loaded")
                .fuel_credit_kg,
            sim.people()
                .household(id)
                .expect("household")
                .fuel_credit_kg,
        );
    }
    // Merged, the household its people join is owed both.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, from, to));
    let x = sim.people().household(to).expect("household");
    assert!(
        (x.fuel_credit_kg - 1.75).abs() < 1e-12,
        "{} kg owed back",
        x.fuel_credit_kg
    );
}

/// The thirteenth coverage pass (§8 21, twelfth's slices; the coordinator's list). What the
/// harvest wage's share comes to for household `employer`'s offer now, with the days its field
/// ripe longest has stood ripe; `None` without a reaping offer.
fn reaping_share(sim: &mut Sim, employer: PermanentId) -> Option<(f64, f64)> {
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let day = sim.now().day_index();
    let (task, _, kg) =
        sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))?;
    if task != civ_land::FieldTask::Reap {
        return None;
    }
    let f = sim
        .land()
        .fields
        .iter()
        .filter(|f| {
            f.household == employer && f.task(&crop, day) == Some(civ_land::FieldTask::Reap)
        })
        .min_by_key(|f| (f.ripe_day(&crop), f.id))
        .cloned()?;
    let water = match f.stage {
        civ_land::FieldStage::Sown => sim.land().climatology.expected_crop_factor(
            rules.people.farm.crop,
            f64::from(f.need_mm),
            f64::from(f.got_mm),
        ),
        _ => 1.0,
    };
    let expected = f.expected_kg(&crop, day, water);
    let remaining = f.remaining_work_h(&crop, day, expected, carry_h_per_kg(sim, employer, f.id));
    Some((kg * remaining / expected, (day - f.ripe_day(&crop)) as f64))
}

/// Coverage: the harvest wage's bid never passes all of what an hour brings; at the grace's edge
/// (a quarter of the crop lost between the twelfth and thirteenth days ripe) the bid is as the
/// days stood ripe make it; and the bid is read from the crop ripe now, so a field reaped and its
/// next crop ripe again starts from that crop's days, not the last's.
#[test]
fn the_harvest_wage_bid_caps_at_an_hours_yield_and_follows_the_crop_ripe_now() {
    let (mut sim, employer, _, _, _) = short_of_hands_at_the_harvest(400.0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let custom = rules.people.firm.wage_share;
    let bid = |stood: f64| (custom * (1.0 + population::HARVEST_BID_PER_DAY * stood)).min(1.0);
    let ripe_for = |sim: &mut Sim, stood: i64| {
        let day = sim.now().day_index();
        let sown = day - i64::from(crop.grow_days) - stood;
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.household == employer {
                f.stage = civ_land::FieldStage::Sown;
                f.sown_day = sown;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            }
        }
        sim.people_mut_for_tests().forget_views();
    };
    for stood in [12, 13, 25] {
        ripe_for(&mut sim, stood);
        let (share, seen) = reaping_share(&mut sim, employer).expect("it offers reaping");
        assert_eq!(seen, stood as f64);
        assert!(
            (share - bid(stood as f64)).abs() < 1e-9 && share <= 1.0 + 1e-12,
            "{stood} days ripe: {share} offered, {} bid",
            bid(stood as f64)
        );
    }
    // Past twenty days the share is all an hour brings, no more.
    ripe_for(&mut sim, 25);
    let (share, _) = reaping_share(&mut sim, employer).expect("it offers reaping");
    assert!((share - 1.0).abs() < 1e-9, "{share}");
    // Reaped, there is no reaping to bid for.
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == employer {
            f.stage = civ_land::FieldStage::Reaped;
            f.sheaves_kg = 0.0;
        }
    }
    sim.people_mut_for_tests().forget_views();
    assert!(reaping_share(&mut sim, employer).is_none());
    // Its next crop ripe twelve days: the bid starts again from those days, not the last crop's.
    ripe_for(&mut sim, 12);
    let (share, seen) = reaping_share(&mut sim, employer).expect("it offers reaping");
    assert_eq!(seen, 12.0);
    assert!(
        (share - bid(12.0)).abs() < 1e-9,
        "{share} offered, {} bid",
        bid(12.0)
    );
}

/// The threshing scene's household and day: the window for preparing ground in its last week,
/// the household with the most fields of the crop, among neighbours whose fields are sown and
/// whose food is gone. Gives the world, the household and its fields.
fn sheaves_in_the_window() -> (Sim, PermanentId, Vec<PermanentId>) {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let left = |day: i64| {
        i64::from(crop.sow_until_day) - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + 1
    };
    for _ in 0..400 {
        sim.advance_minutes(24 * 60).expect("advances");
        let day = sim.now().day_index();
        if crop.can_prepare(day) && (3..=8).contains(&left(day)) {
            break;
        }
    }
    let mut count: std::collections::BTreeMap<PermanentId, usize> = Default::default();
    for f in sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == rules.people.farm.crop)
    {
        *count.entry(f.household).or_default() += 1;
    }
    let employer = count
        .iter()
        .max_by_key(|(h, n)| (**n, std::cmp::Reverse(**h)))
        .map(|(h, _)| *h)
        .expect("a household with fields");
    let fields: Vec<PermanentId> = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household == employer)
        .map(|f| f.id)
        .collect();
    (sim, employer, fields)
}

/// Coverage: the threshing offer is for the sheaves' hours at most, whatever sowing waits behind
/// them; reaping a crop standing ripe is offered before threshing when both are due; and outside
/// the window for preparing ground nothing presses, so no threshing is offered.
#[test]
fn hired_threshing_caps_at_its_sheaves_gives_way_to_reaping_and_waits_for_the_window() {
    let (mut sim, employer, fields) = sheaves_in_the_window();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    assert!(
        fields.len() >= 2,
        "the household has fields enough: {fields:?}"
    );
    let day = sim.now().day_index();
    // Ten kilograms of sheaves carried home (`home_kg` since 2026-11-30), an hour's threshing,
    // and the rest fallow to sow (or, `ripe`, standing ripe thirteen days).
    let stage = |sim: &mut Sim, ripe: bool| {
        let day = sim.now().day_index();
        for (k, f) in sim
            .land_mut_for_tests()
            .fields
            .iter_mut()
            .filter(|f| f.household == employer)
            .enumerate()
        {
            f.work_h = 0.0;
            if k == 0 {
                f.stage = civ_land::FieldStage::Reaped;
                f.home_kg = 10.0;
            } else if ripe {
                f.stage = civ_land::FieldStage::Sown;
                f.sown_day = day - i64::from(crop.grow_days) - 13;
                f.sheaves_kg = 0.0;
            } else {
                f.stage = civ_land::FieldStage::Fallow;
                f.broken = true;
                f.sheaves_kg = 0.0;
            }
        }
        // The grain to pay with.
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                x.stores[crop.good] = 400.0;
            }
        }
        sim.people_mut_for_tests().forget_views();
    };
    let hire =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer));
    stage(&mut sim, false);
    let (task, hours, _) = hire(&mut sim).expect("it offers threshing");
    assert_eq!(task, civ_land::FieldTask::Thresh);
    assert!(
        (hours - 10.0 * crop.thresh_h_per_kg).abs() < 1e-6,
        "the sheaves' hour and no more: {hours}"
    );
    // A crop standing ripe as well: reaping is offered first. No crop the world grows stands
    // ripe in this window, so the staged one, sown out of the sowing season, is given the yield
    // a timely sowing would have, or it would be worth nothing to reap.
    let c = rules.people.farm.crop;
    drop(rules);
    sim.rules_mut_for_tests().expect("rules").catalog.crops[c].late_sowing_loss_per_day = 0.0;
    stage(&mut sim, true);
    let (task, _, _) = hire(&mut sim).expect("it offers reaping");
    assert_eq!(task, civ_land::FieldTask::Reap);
    // Past the window, the same sheaves press on nothing.
    while crop.can_prepare(sim.now().day_index()) {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    assert!(sim.now().day_index() > day);
    stage(&mut sim, false);
    assert!(
        hire(&mut sim).is_none_or(|(task, _, _)| task != civ_land::FieldTask::Thresh),
        "no threshing offered outside the window"
    );
}

/// Coverage: the sowing offer pays no more than the grain to spare with several fields to sow;
/// a hand whose sowing the seed cuts short is paid for the work the field took, not the session;
/// and an employer whose grain to spare is gone by the time the hand works pays nothing and has
/// nothing done.
#[test]
fn hired_sowing_pays_from_the_spare_for_the_work_the_seed_allows_and_nothing_once_it_is_gone() {
    let (mut sim, employer, neighbours, mut fields, _) =
        short_of_hands_at_the_sowing(|x, grain| {
            if let Some(kg) = x.stores.get_mut(grain) {
                *kg = 5000.0;
            }
        });
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let goods = rules.catalog.goods.clone();
    // Several fields: a neighbour's field becomes the household's too.
    if fields.len() < 2 {
        let extra = sim
            .land()
            .fields
            .iter()
            .find(|f| neighbours.contains(&f.household))
            .map(|f| f.id)
            .expect("a neighbour's field");
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == extra {
                f.household = employer;
                f.holder = civ_land::Party::Household(employer);
                f.stage = civ_land::FieldStage::Fallow;
                f.broken = true;
                f.work_h = 0.0;
            }
        }
        fields.push(extra);
    }
    // Grain its only food: its keep, and 40 kg to spare.
    let only_grain = |sim: &mut Sim, kg: f64| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                for (g, d) in goods.iter().enumerate() {
                    if d.purpose == civ_agents::params::GoodUse::Food
                        && g != crop.good
                        && !d.kept_back()
                    {
                        x.stores[g] = 0.0;
                    }
                }
                x.stores[crop.good] = kg;
            }
        }
    };
    only_grain(&mut sim, 5000.0);
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, employer))[crop.good];
    only_grain(&mut sim, keep + 40.0);
    sim.people_mut_for_tests().forget_views();
    let (task, hours, kg) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers sowing");
    assert_eq!(task, civ_land::FieldTask::Sow);
    assert!(
        hours * kg <= 40.0 + 1e-6,
        "{hours} hours at {kg} kg pay no more than the 40 kg to spare"
    );
    // The field to sow, prepared, with seed for a little of it.
    let field = fields[0];
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == field {
            f.stage = civ_land::FieldStage::Prepared;
            f.work_h = 0.0;
        }
    }
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            x.stores[crop.seed_good] = 2.0;
        }
    }
    // Short of hands for the ground it has prepared: how much ground and how many hands the
    // household has is the world's, so the premise is set rather than found. Its other fields are
    // prepared too, and neighbours' ground is made its own and prepared until its hands fall
    // short of sowing it.
    let mut spare_ground: Vec<PermanentId> = sim
        .land()
        .fields
        .iter()
        .filter(|f| {
            neighbours.contains(&f.household) && usize::from(f.crop) == rules.people.farm.crop
        })
        .map(|f| f.id)
        .collect();
    spare_ground.reverse();
    loop {
        sim.people_mut_for_tests().forget_views();
        if sim
            .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
            .is_some()
        {
            break;
        }
        let more = spare_ground
            .pop()
            .expect("ground enough to be short of hands for");
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == more || (fields.contains(&f.id) && f.id != field) {
                f.household = employer;
                f.holder = civ_land::Party::Household(employer);
                f.stage = civ_land::FieldStage::Prepared;
                f.broken = true;
                f.work_h = 0.0;
            }
        }
        fields.push(more);
    }
    // The offer is for the first of its fields to sow, all prepared alike: the work is done there.
    let field = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire(ctx, employer))
        .map(|h| h.field)
        .expect("it offers sowing");
    let hand = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| neighbours.contains(&p.household))
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(sim.now())))
        .map(|(_, p)| p.id)
        .min()
        .expect("a grown neighbour");
    let work = |sim: &Sim| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .map_or(0.0, |f| f64::from(f.work_h))
    };
    let grain = crop.good;
    let wages = |sim: &Sim| sim.people().transfers.get(civ_agents::Channel::Wage, grain);
    // The rate for an hour of the field as it stands now, prepared: the offer read again.
    sim.people_mut_for_tests().forget_views();
    let (task, _, kg) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers sowing");
    assert_eq!(task, civ_land::FieldTask::Sow);
    let (w0, p0) = (work(&sim), wages(&sim));
    sim.with_ctx_for_tests(|pop, ctx| pop.hired_field_work_for_tests(ctx, hand, field, 240));
    let (done, paid) = (work(&sim) - w0, wages(&sim) - p0);
    let per_hour = crop.seed_kg_per_ha / crop.sow_h_per_ha;
    assert!(
        (done - 2.0 / per_hour).abs() < 1e-3,
        "the seed allows {} hours: {done} done",
        2.0 / per_hour
    );
    assert!(
        (paid - kg * done).abs() < 1e-6,
        "paid {paid} for {done} hours at {kg} kg"
    );
    // The grain to spare gone before the next session: nothing paid, nothing done.
    only_grain(&mut sim, keep);
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            x.stores[crop.seed_good] = 100.0;
        }
    }
    let (w1, p1) = (work(&sim), wages(&sim));
    sim.with_ctx_for_tests(|pop, ctx| pop.hired_field_work_for_tests(ctx, hand, field, 240));
    assert_eq!((work(&sim) - w1, wages(&sim) - p1), (0.0, 0.0));
}

/// The observer's hired task (wire 1.114, backlog E's observer states): someone at work for hire
/// on another household's field is told as reaping, threshing, preparing or sowing by what the
/// field needs now, the same work `doing` names; anyone else's is none.
#[test]
fn the_person_frame_names_the_field_work_done_for_hire() {
    use civ_schema::{flatbuffers, wire};
    let (mut sim, employer, fields) = sheaves_in_the_window();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let hire = rules
        .catalog
        .index_of("core:activity/hired_work")
        .expect("working for hire is an activity");
    let field = fields[0];
    let hand = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.household != employer)
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(sim.now())))
        .map(|(_, p)| p.id)
        .min()
        .expect("a grown neighbour");
    let read = |sim: &Sim| {
        let payload = civ_sim::frames::people::person_response(sim, hand.get(), 0).expect("alive");
        let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
        let info = response.body_as_person_info().expect("a person");
        (
            info.hired_task(),
            info.doing().unwrap_or_default().to_owned(),
        )
    };
    // At the work itself, not on a walk left from what they were doing before (§8 36,
    // twenty-sixth: with rain on the open hearth this world's hand is walking home when the
    // scene sets them to work).
    let set_act = |sim: &mut Sim, def: usize| {
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if p.id == hand {
                p.act.def = def as u16;
                p.act.target = civ_agents::person::Target::Field(field);
                p.act.steps = vec![civ_agents::person::Step::Work { minutes: 60 }];
                p.act.step = 0;
            }
        }
    };
    let stage = |sim: &mut Sim, stage: civ_land::FieldStage, sheaves: f32| {
        let day = sim.now().day_index();
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == field {
                f.stage = stage;
                f.broken = true;
                f.work_h = 0.0;
                // Carried home (`home_kg` since 2026-11-30).
                f.home_kg = sheaves;
                f.sown_day = day - i64::from(crop.grow_days) - 3;
            }
        }
    };
    set_act(&mut sim, hire);
    for (s, sheaves, task, words) in [
        (
            civ_land::FieldStage::Sown,
            0.0,
            wire::HiredTask::Reap,
            "reaping for wages",
        ),
        (
            civ_land::FieldStage::Reaped,
            10.0,
            wire::HiredTask::Thresh,
            "threshing for wages",
        ),
        (
            civ_land::FieldStage::Fallow,
            0.0,
            wire::HiredTask::Prepare,
            "preparing ground for wages",
        ),
        (
            civ_land::FieldStage::Prepared,
            0.0,
            wire::HiredTask::Sow,
            "sowing for wages",
        ),
    ] {
        stage(&mut sim, s, sheaves);
        let (got, doing) = read(&sim);
        assert_eq!(got, task, "{s:?}");
        assert!(doing.contains(words), "{s:?}: {doing}");
    }
    // Sheaves still at the field are carried home for hire (2026-11-30), and the wire says so
    // (wire 1.116, code 5, appended).
    stage(&mut sim, civ_land::FieldStage::Reaped, 0.0);
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == field {
            f.sheaves_kg = 10.0;
        }
    }
    let (got, doing) = read(&sim);
    assert_eq!(got, wire::HiredTask::Carry);
    assert!(doing.contains("carrying sheaves home for wages"), "{doing}");
    // Some carried home and some still at the field: still carrying, before threshing.
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == field {
            f.home_kg = 5.0;
        }
    }
    assert_eq!(read(&sim).0, wire::HiredTask::Carry);
    // The codes are the wire's, appended and never renumbered.
    assert_eq!(
        [
            wire::HiredTask::None,
            wire::HiredTask::Reap,
            wire::HiredTask::Thresh,
            wire::HiredTask::Prepare,
            wire::HiredTask::Sow,
            wire::HiredTask::Carry,
        ]
        .map(|t| t.0),
        [0, 1, 2, 3, 4, 5]
    );
    // At other work aimed at the same field, there is no hired task.
    let farm = rules
        .catalog
        .activities
        .iter()
        .position(|a| a.behavior == Behavior::Farm)
        .expect("farming is an activity");
    set_act(&mut sim, farm);
    assert_eq!(read(&sim).0, wire::HiredTask::None);
}

/// The observer's field-hire offers (wire 1.115, backlog E's observer states): the fields frame
/// carries, on the field it is for, the field work its household would hire now, as someone
/// weighing work for hire would find it offered (`ReapOffer`, read through its test hook): its
/// task, hours and pay for an hour in the crop's grain; every other field carries none. Reading
/// it changes nothing.
#[test]
fn the_fields_frame_carries_the_field_work_offered_for_hire() {
    use civ_schema::{flatbuffers, wire};
    let (mut sim, employer, _, fields, _) = short_of_hands_at_the_harvest(400.0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let (task, hours, kg_per_hour) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers reaping");
    assert_eq!(task, civ_land::FieldTask::Reap);
    let offers = sim.field_hire_offers();
    let (_, offer) = offers
        .iter()
        .find(|(h, _)| *h == employer)
        .copied()
        .expect("the household's offer is read");
    assert_eq!(
        (offer.task, offer.hours, offer.kg_per_hour, offer.good),
        (task, hours, kg_per_hour, crop.good)
    );
    assert!(fields.contains(&offer.field), "for one of its own fields");
    let payload = civ_sim::frames::fields::fields_response(&mut sim);
    let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
    let list = response
        .body_as_fields()
        .expect("fields")
        .fields()
        .expect("a list");
    let mut seen = 0;
    for f in list.iter() {
        let offered = offers
            .iter()
            .find(|(h, o)| h.get() == f.household() && o.field.get() == f.id());
        match offered {
            Some((_, o)) => {
                seen += 1;
                let want = match o.task {
                    civ_land::FieldTask::Reap => wire::HiredTask::Reap,
                    civ_land::FieldTask::Thresh => wire::HiredTask::Thresh,
                    civ_land::FieldTask::Prepare => wire::HiredTask::Prepare,
                    civ_land::FieldTask::Sow => wire::HiredTask::Sow,
                    civ_land::FieldTask::Carry => wire::HiredTask::Carry,
                    other => panic!("{other:?} is not offered for hire"),
                };
                assert_eq!(f.hire_task(), want);
                assert_eq!(f.hire_hours(), o.hours as f32);
                assert_eq!(f.hire_kg_per_hour(), o.kg_per_hour as f32);
                assert_eq!(f.hire_good(), o.good as i32);
            }
            None => {
                assert_eq!(f.hire_task(), wire::HiredTask::None, "field {}", f.id());
                assert_eq!((f.hire_hours(), f.hire_kg_per_hour()), (0.0, 0.0));
                assert_eq!(f.hire_good(), -1);
            }
        }
    }
    assert_eq!(seen, offers.len(), "each offer on its field, once");
    assert!(
        list.iter().any(|f| f.id() == offer.field.get()
            && f.hire_task() == wire::HiredTask::Reap
            && f.hire_hours() == hours as f32
            && f.hire_kg_per_hour() == kg_per_hour as f32),
        "the reaping offered, on the field it is for"
    );
    // Read only: the offer and the frame read again as they were.
    assert_eq!(
        sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer)),
        Some((task, hours, kg_per_hour))
    );
    assert_eq!(civ_sim::frames::fields::fields_response(&mut sim), payload);
}

/// The observer's field-hire offers carry carrying too (wire 1.116, backlog E's observer
/// states): once a household short of hands has nothing left to reap and its sheaves lie at the
/// field, the carrying it offers is on the field it is for, as carrying (code 5), not as reaping
/// or none.
#[test]
fn the_fields_frame_carries_the_carrying_offered_for_hire() {
    use civ_schema::{flatbuffers, wire};
    let (mut sim, employer, _, fields, _) = short_of_hands_at_the_harvest(400.0);
    let now = sim.now();
    // Every field of its reaped today, more sheaves lying at each than its people could carry
    // before they spoil.
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if fields.contains(&f.id) {
            f.stage = civ_land::FieldStage::Reaped;
            f.stage_since = now;
            f.work_h = 0.0;
            (f.sheaves_kg, f.home_kg) = (50_000.0, 0.0);
        }
    }
    let (task, hours, kg_per_hour) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers carrying");
    assert_eq!(task, civ_land::FieldTask::Carry);
    let offers = sim.field_hire_offers();
    let (_, offer) = offers
        .iter()
        .find(|(h, _)| *h == employer)
        .copied()
        .expect("the household's offer is read");
    assert!(fields.contains(&offer.field), "for one of its own fields");
    let payload = civ_sim::frames::fields::fields_response(&mut sim);
    let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
    let list = response
        .body_as_fields()
        .expect("fields")
        .fields()
        .expect("a list");
    let f = list
        .iter()
        .find(|f| f.id() == offer.field.get())
        .expect("the field offered");
    assert_eq!(f.hire_task(), wire::HiredTask::Carry);
    assert_eq!(f.hire_task().0, 5);
    assert_eq!(f.hire_hours(), hours as f32);
    assert_eq!(f.hire_kg_per_hour(), kg_per_hour as f32);
    // Its sheaves all at the field: none home yet.
    assert_eq!((f.sheaves_kg(), f.home_kg()), (50_000.0, 0.0));
}

/// §8 23, fifth (run 100's probe: of 1,110 sessions of field work by hands of another settlement,
/// 27 found the field needing nothing and 1 found it to be tended): a hand who comes for hire to a
/// field whose work has gone, reaped and threshed by others, or sown since and needing only
/// tending, which nobody offers for hire, is paid nothing and does nothing there, wears no tool,
/// and the field is as it was. An offer is read when the hand weighs the day; the field may change
/// before they arrive.
#[test]
fn a_hand_come_for_hire_to_a_field_whose_work_has_gone_is_paid_nothing_and_does_nothing() {
    let (mut sim, employer, neighbours, fields, _) = short_of_hands_at_the_harvest(400.0);
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let grain = crop.good;
    let field = fields[0];
    let hand = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| neighbours.contains(&p.household))
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(sim.now())))
        .map(|(_, p)| p.id)
        .min()
        .expect("a grown neighbour");
    let hand_household = sim.people().person(hand).expect("the hand").household;
    let day = sim.now().day_index();
    let seen = |sim: &Sim| {
        let f = sim
            .land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .cloned()
            .expect("the field");
        let tools: Vec<f64> = sim
            .people()
            .household(hand_household)
            .expect("the hand's household")
            .stores
            .clone();
        (
            f.stage,
            f.work_h,
            f.sheaves_kg,
            f.tended_h,
            sim.people().transfers.get(civ_agents::Channel::Wage, grain),
            tools,
        )
    };
    for (stage, sown_day, sheaves, task) in [
        // Reaped and threshed by others: nothing to do.
        (civ_land::FieldStage::Reaped, 0, 0.0, None),
        // Sown since, and growing: tending only, which nobody offers for hire.
        (
            civ_land::FieldStage::Sown,
            day - 10,
            0.0,
            Some(civ_land::FieldTask::Tend),
        ),
    ] {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == field {
                f.stage = stage;
                f.sown_day = if sown_day == 0 { f.sown_day } else { sown_day };
                f.sheaves_kg = sheaves;
                f.work_h = 0.0;
                f.tended_h = 0.0;
            }
        }
        let task_now = sim
            .land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .and_then(|f| f.task(&crop, day));
        assert_eq!(task_now, task, "{stage:?}");
        let before = seen(&sim);
        sim.with_ctx_for_tests(|pop, ctx| pop.hired_field_work_for_tests(ctx, hand, field, 240));
        assert_eq!(seen(&sim), before, "{stage:?}: nothing paid, done or worn");
    }
    assert!(sim.land().fields.iter().any(|f| f.household == employer));
}

/// Coverage (the twenty-third pass): a hand out for hire on a field whose sheaves lie at it
/// carries them home for the field's household (the owner's choice of 2026-11-30: hired reapers
/// carry for their employer as they reap for it). A session's hours carry the grain they walk
/// home at the walk from the employer's home, and are paid `wage_share` of what an hour of
/// carrying and threshing brings in, out of the employer's grain; with only a little left at the
/// field, the hand carries it and is paid for the hours it took, not the session's.
#[test]
fn a_hand_out_for_hire_carries_the_sheaves_home_and_is_paid_for_the_hours_they_took() {
    let (mut sim, employer, fields) = sheaves_in_the_window();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let grain = crop.good;
    let field = fields[0];
    let stage = |sim: &mut Sim, kg: f32| {
        let now = sim.now();
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == field {
                f.stage = civ_land::FieldStage::Reaped;
                f.stage_since = now;
                f.work_h = 0.0;
                (f.sheaves_kg, f.home_kg) = (kg, 0.0);
            }
        }
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                x.stores[grain] = 400.0;
            }
        }
        sim.people_mut_for_tests().forget_views();
    };
    let hand = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.household != employer)
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(sim.now())))
        .map(|(_, p)| p.id)
        .min()
        .expect("a grown neighbour");
    let at = |sim: &Sim| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .map(|f| (f.sheaves_kg, f.home_kg))
            .expect("the field")
    };
    let wages = |sim: &Sim| sim.people().transfers.get(civ_agents::Channel::Wage, grain);
    stage(&mut sim, 2_000.0);
    let walk = sim
        .with_ctx_for_tests(|pop, ctx| pop.walk_to_field_for_tests(ctx, employer, field))
        .expect("the field is in reach");
    let h_per_kg = crop.carry_h_per_kg(
        rules.people.household.carry_kg,
        walk,
        rules.people.farm.carry_load_min,
    );
    let pay = rules.people.firm.wage_share / (h_per_kg + crop.thresh_h_per_kg);
    // A session's carrying: four hours at most.
    let p0 = wages(&sim);
    sim.with_ctx_for_tests(|pop, ctx| pop.hired_field_work_for_tests(ctx, hand, field, 240));
    let (left, home) = at(&sim);
    let (hours, paid) = (f64::from(home) * h_per_kg, wages(&sim) - p0);
    eprintln!("walk {walk:.1} min: {home} kg carried in {hours:.2} h, paid {paid:.3} kg");
    assert!(home > 0.0, "carried home");
    assert!(
        (f64::from(left + home) - 2_000.0).abs() < 1e-2,
        "{left} + {home}"
    );
    assert!(hours > 1.0 && hours <= 4.0 + 1e-6, "{hours} hours");
    assert!(
        (paid - pay * hours).abs() < 1e-3 * paid.max(1e-3),
        "paid {paid} for {hours} hours at {pay}"
    );
    // Three kilograms left at the field: carried, and paid for their hours only.
    stage(&mut sim, 3.0);
    let p1 = wages(&sim);
    sim.with_ctx_for_tests(|pop, ctx| pop.hired_field_work_for_tests(ctx, hand, field, 240));
    let (left, home) = at(&sim);
    assert_eq!((left, home), (0.0, 3.0));
    let paid = wages(&sim) - p1;
    assert!(
        (paid - pay * 3.0 * h_per_kg).abs() < 1e-3 * paid.max(1e-3),
        "paid {paid} for three kilograms' carrying"
    );
}

/// A second crop threshed keeps back seed for its own ground, and no more (slice B20a): a quarter
/// or so of a hectare under a made-up pulse is not taken for the household's whole food, which
/// would have kept its harvest back whole as seed.
#[test]
fn a_second_crop_threshed_keeps_back_the_seed_its_own_ground_asks() {
    let (mut sim, employer, fields) = sheaves_in_the_window();
    let field = fields[0];
    let (food, seed, pulse) = {
        let rules = sim
            .rules_mut_for_tests()
            .expect("the world's rules are its own");
        let good = |id: &str| {
            let at = rules.catalog.goods.iter().position(|g| g.id == id);
            at.expect("a core good")
        };
        // Its food is as wild plant food, and its seed keeps: a good that loses nothing in store.
        let (food, seed) = (
            good("core:good/wild_plant_food"),
            good("core:good/toolstone"),
        );
        let mut crop = rules.catalog.crops[rules.people.farm.crop].clone();
        crop.id = "test:crop/pulse".into();
        crop.good = food;
        crop.seed_good = seed;
        crop.seed_kg_per_ha = 40.0;
        crop.thresh_h_per_kg = 0.01;
        crop.straw = None;
        rules.catalog.crops.push(crop);
        (food, seed, rules.catalog.crops.len() - 1)
    };
    let now = sim.now();
    let mut area = 0.0;
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == field {
            area = f.area_ha();
            f.crop = pulse as u16;
            f.stage = civ_land::FieldStage::Reaped;
            f.stage_since = now;
            f.work_h = 0.0;
            f.lease = None;
            f.reserved = None;
            (f.sheaves_kg, f.home_kg) = (0.0, 60.0);
        }
    }
    let wanted = area * 40.0;
    assert!(
        wanted > 0.0 && wanted < 30.0,
        "{area} ha asks {wanted} kg of its 60 kg"
    );
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            (x.stores[food], x.stores[seed]) = (0.0, 0.0);
        }
    }
    sim.people_mut_for_tests().forget_views();
    let hand = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.household != employer)
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(sim.now())))
        .map(|(_, p)| p.id)
        .min()
        .expect("a grown neighbour");
    sim.with_ctx_for_tests(|pop, ctx| pop.hired_field_work_for_tests(ctx, hand, field, 240));
    let left = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .map(|f| f.home_kg);
    assert_eq!(left, Some(0.0), "all threshed");
    let x = sim.people().household(employer).expect("the household");
    let (kept, eaten) = (x.stores[seed], x.stores[food]);
    assert!(
        (kept - wanted).abs() < 1e-6,
        "kept {kept} kg of seed for ground that asks {wanted}"
    );
    assert!(
        eaten > 0.0 && eaten <= 60.0 - kept + 1e-6,
        "the rest is food, less the thresher's pay: {eaten}"
    );
}

/// Coverage (the twenty-third pass): the sowing wage counts the harvest's carrying home as the
/// reaping wage does (2026-12-01): the custom's share of the grain the field to sow is expected to
/// give over the hours still needed to bring it in, its loads' walks from the employer's home
/// among them, and so less than it would be without them.
#[test]
fn the_sowing_wage_counts_the_harvests_carrying_home() {
    let (mut sim, employer, _, _, _) = short_of_hands_at_the_sowing(|x, grain| {
        if let Some(kg) = x.stores.get_mut(grain) {
            *kg = 600.0;
        }
    });
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let (task, _, kg_per_hour) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers preparing and sowing");
    assert_eq!(task, civ_land::FieldTask::Sow);
    let (_, offer) = sim
        .field_hire_offers()
        .into_iter()
        .find(|(h, _)| *h == employer)
        .expect("the household's offer is read");
    let f = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == offer.field)
        .cloned()
        .expect("the field");
    let day = sim.now().day_index();
    let expected = f.expected_kg(&crop, day, 1.0);
    let walk = sim
        .with_ctx_for_tests(|pop, ctx| pop.walk_to_field_for_tests(ctx, employer, f.id))
        .expect("the field is in reach");
    let carry = crop.carry_h_per_kg(
        rules.people.household.carry_kg,
        walk,
        rules.people.farm.carry_load_min,
    );
    let wage = |carry: f64| {
        rules.people.firm.wage_share * expected / f.remaining_work_h(&crop, day, expected, carry)
    };
    assert!(wage(carry) < wage(0.0));
    assert!(
        (kg_per_hour - wage(carry)).abs() < 1e-9 * kg_per_hour,
        "{kg_per_hour} kg an hour offered: {} with the carrying, {} without (walk {walk:.1} min)",
        wage(carry),
        wage(0.0)
    );
}

/// Coverage (the twenty-third pass): of a household's reaped fields, the one reaped longest is
/// carried first, for hire as by its own (the owner's choice of 2026-11-30): its sheaves are the
/// nearest to spoiling. Every field of the household with the most fields reaped today but one
/// reaped five days ago, more sheaves at each than its people could carry before they spoil, and
/// grain to pay with: the carrying it offers is on the one reaped five days ago.
#[test]
fn the_carrying_offered_for_hire_is_of_the_field_reaped_longest() {
    let (mut sim, employer, fields) = sheaves_in_the_window();
    assert!(fields.len() >= 2, "fields enough: {fields:?}");
    let grain = {
        let rules = sim.rules();
        rules.catalog.crops[rules.people.farm.crop].good
    };
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            x.stores[grain] = 400.0;
        }
    }
    let now = sim.now();
    let earlier = civ_core::SimTime::from_minutes(now.minutes() - 5 * 24 * 60);
    // The highest id reaped earliest, so that the lowest id would not do in its place.
    let oldest = *fields.iter().max().expect("a field");
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if fields.contains(&f.id) {
            f.stage = civ_land::FieldStage::Reaped;
            f.stage_since = if f.id == oldest { earlier } else { now };
            f.work_h = 0.0;
            (f.sheaves_kg, f.home_kg) = (50_000.0, 0.0);
        }
    }
    sim.people_mut_for_tests().forget_views();
    let (task, _, _) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers carrying");
    assert_eq!(task, civ_land::FieldTask::Carry);
    let (_, offer) = sim
        .field_hire_offers()
        .into_iter()
        .find(|(h, _)| *h == employer)
        .expect("the household's offer is read");
    assert_eq!(offer.field, oldest);
}

/// Coverage (the twenty-third pass): threshing is offered for hire only for sheaves carried home
/// (the owner's choice of 2026-11-30). In the window for preparing ground, the household's
/// lowest-numbered field holds ten kilograms of sheaves still at the field and another ten
/// carried home: the threshing it offers is the other's, not the first's, whose sheaves are to
/// be carried first.
#[test]
fn threshing_is_offered_for_hire_only_for_sheaves_carried_home() {
    let (mut sim, employer, fields) = sheaves_in_the_window();
    let rules = sim.rules().clone();
    let crop = rules.catalog.crops[rules.people.farm.crop].clone();
    let mut ids = fields.clone();
    ids.sort_unstable();
    assert!(ids.len() >= 2, "the household has fields enough: {ids:?}");
    let (at_field, at_home) = (ids[0], ids[1]);
    let now = sim.now();
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household != employer {
            continue;
        }
        f.work_h = 0.0;
        if f.id == at_field || f.id == at_home {
            f.stage = civ_land::FieldStage::Reaped;
            f.stage_since = now;
            (f.sheaves_kg, f.home_kg) = if f.id == at_field {
                (10.0, 0.0)
            } else {
                (0.0, 10.0)
            };
        } else {
            f.stage = civ_land::FieldStage::Fallow;
            f.broken = true;
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
        }
    }
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            x.stores[crop.good] = 400.0;
        }
    }
    sim.people_mut_for_tests().forget_views();
    let (task, _, _) = sim
        .with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
        .expect("it offers threshing");
    assert_eq!(task, civ_land::FieldTask::Thresh);
    let (_, offer) = sim
        .field_hire_offers()
        .into_iter()
        .find(|(h, _)| *h == employer)
        .expect("the household's offer is read");
    assert_eq!(
        offer.field, at_home,
        "the sheaves carried home are threshed"
    );
}

/// The threshing offer weighs the ground a household means to sow, not all it holds (§8 36,
/// thirtieth (d); research 08-02 §6: the land held is not the land sown; 08-10 §1.3: hands are
/// hired for the work the household's own calendar cannot cover). In the window's last week a
/// household has sown all the ground its plan holds, its seed in the ground, and has ten
/// kilograms of sheaves at home, an hour's threshing, with ground besides that it holds and
/// rests: no threshing is offered, as it is not when it holds only the ground it sowed. Sheaves
/// beyond its hands still bring the offer. Before, the ground it rests was counted as sowing
/// waiting behind the sheaves, and the hour's threshing was offered for hire.
#[test]
fn ground_held_and_rested_does_not_make_a_household_hire_threshers() {
    let (mut sim, employer, fields) = sheaves_in_the_window();
    let rules = sim.rules().clone();
    let ci = rules.people.farm.crop;
    let crop = rules.catalog.crops[ci].clone();
    let day = sim.now().day_index();
    assert!(crop.can_sow(day), "the sowing window is open");
    let mut ids = fields.clone();
    ids.sort_unstable();
    let sheaves_field = ids[0];
    let protected = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|p, c| p.protected_seed_for_tests(c, employer))
            .map_or(0.0, |(_, kg)| kg)
    };
    let threshing = |sim: &mut Sim| {
        sim.people_mut_for_tests().forget_views();
        sim.with_ctx_for_tests(|pop, ctx| pop.field_hire_for_tests(ctx, employer))
            .filter(|(task, _, _)| *task == civ_land::FieldTask::Thresh)
    };
    let set_sheaves = |sim: &mut Sim, kg: f32| {
        let now = sim.now();
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == sheaves_field {
                f.stage = civ_land::FieldStage::Reaped;
                f.stage_since = now;
                f.work_h = 0.0;
                (f.sheaves_kg, f.home_kg) = (0.0, kg);
            }
        }
    };
    // Its other fields sown, and more of the crop's fields made its own and sown until its plan
    // holds no ground still to sow (the seed it keeps for its plan is none).
    let mut others: Vec<PermanentId> = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household != employer && usize::from(f.crop) == ci)
        .map(|f| f.id)
        .collect();
    others.sort_unstable();
    let mut others = others.into_iter();
    let sow = |sim: &mut Sim, id: PermanentId| {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.id == id {
                f.household = employer;
                f.holder = civ_land::Party::Household(employer);
                f.stage = civ_land::FieldStage::Sown;
                f.sown_day = day;
                f.work_h = 0.0;
                (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
            }
        }
    };
    for &id in &ids[1..] {
        sow(&mut sim, id);
    }
    set_sheaves(&mut sim, 10.0);
    while protected(&mut sim) > 1e-6 {
        let id = others.next().expect("fields enough to sow its plan");
        sow(&mut sim, id);
    }
    // Its seed is in the ground.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == employer {
            x.stores[crop.seed_good] = 0.0;
        }
    }
    // Holding only the ground it sowed, its hands thresh the hour's sheaves themselves.
    assert!(
        threshing(&mut sim).is_none(),
        "no threshing offered with only the ground it sowed"
    );
    // Three fields more that it holds and rests, ground cropped before and lying fallow.
    let rested: Vec<PermanentId> = others.by_ref().take(3).collect();
    assert_eq!(rested.len(), 3, "fields enough to rest");
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if rested.contains(&f.id) {
            f.household = employer;
            f.holder = civ_land::Party::Household(employer);
            f.stage = civ_land::FieldStage::Fallow;
            f.broken = true;
            f.work_h = 0.0;
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
        }
    }
    assert!(
        protected(&mut sim) <= 1e-6,
        "the ground it rests is not in its plan"
    );
    assert!(
        threshing(&mut sim).is_none(),
        "the ground it rests makes it no shorter of hands for an hour's threshing"
    );
    // Sheaves beyond its hands over the window's days left are still offered, all of them.
    set_sheaves(&mut sim, 40_000.0);
    let (_, hours, _) = threshing(&mut sim).expect("it offers threshing it cannot do in time");
    assert!(
        hours > 0.5 && hours <= 40_000.0 * crop.thresh_h_per_kg + 1e-6,
        "{hours} hours offered"
    );
}

/// The seed a household never eats is its plan's, not the seed for all the ground it holds
/// (brief `protected-seed`; research 08-02, planning behaviour: a *minimum viable* reserve, and
/// §6: the land held is not the land sown): ground it holds and rests raises it not at all, and
/// ground it has begun this season is always within it.
#[test]
fn the_seed_protected_from_hunger_is_the_plans_not_all_the_ground_held() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let ci = rules.people.farm.crop;
    let crop = rules.catalog.crops[ci].clone();
    // Lived until households hold more than one field of the crop between them.
    for _ in 0..400 {
        if sim
            .land()
            .fields
            .iter()
            .filter(|f| usize::from(f.crop) == ci)
            .count()
            > 1
        {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let hh = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    let rest = |sim: &mut Sim| {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.household == hh {
                f.stage = civ_land::FieldStage::Fallow;
                f.work_h = 0.0;
            }
        }
    };
    let protected = |sim: &mut Sim| {
        let (g, kg) = sim
            .with_ctx_for_tests(|p, c| p.protected_seed_for_tests(c, hh))
            .expect("it plans ground");
        assert_eq!(g, crop.seed_good, "the crop's seed");
        kg
    };
    let held_ha = |sim: &Sim| -> f64 {
        sim.land()
            .fields
            .iter()
            .filter(|f| f.household == hh && usize::from(f.crop) == ci)
            .map(|f| f.area_ha())
            .sum()
    };
    rest(&mut sim);
    let own = protected(&mut sim);
    assert!(own > 0.0);
    // Every other household's ground made its own, each field 5 ha, all resting: far more than
    // it needs.
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if usize::from(f.crop) == ci {
            f.household = hh;
            f.holder = civ_land::Party::Household(hh);
            f.rect.w = 22_361;
            f.rect.h = 22_361;
        }
    }
    rest(&mut sim);
    let ha = held_ha(&sim);
    let wide = protected(&mut sim);
    assert!(
        wide < 0.5 * ha * crop.seed_kg_per_ha,
        "{wide} kg protected for {ha} ha held: the plan's, not the ground's"
    );
    // Ground begun this season is within it, however much: all of it prepared.
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == hh {
            f.stage = civ_land::FieldStage::Prepared;
        }
    }
    let begun = protected(&mut sim);
    assert!(
        begun + 1e-6 >= ha * crop.seed_kg_per_ha,
        "{begun} kg protected for {ha} ha prepared"
    );
}

/// Seed for ground already sown is eaten in a famine (brief `protected-seed` §5, the addendum of
/// 2026-12-05; research 08-02 §2.3, 05-02 §1.5, 08-20: households eat seed in a crisis, at the
/// cost of the next sowing). Past the sowing window, a household whose ground is all sown, its
/// harvest some 60 days off, holds no food but the seed for that ground, a quern and firewood,
/// and its members know how to grind and bake and have drawn half their bodies' reserve; the wild
/// food about is gathered bare. Its next sowing's seed comes from the harvest it waits on, so it
/// grinds the seed, bakes and eats. Before, the seed for ground sown stayed protected: the seed
/// stayed whole while they starved (world 3's fall on `896a952f`, plan §9).
#[test]
fn a_starving_household_eats_the_seed_for_ground_already_sown_past_the_window() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let params = rules.people.clone();
    let ci = params.farm.crop;
    let crop = rules.catalog.crops[ci].clone();
    let goods = rules.catalog.goods.clone();
    let index = |id: &str| goods.iter().position(|g| g.id == id).expect(id);
    let (seed, flour, bread, wood, quern) = (
        crop.seed_good,
        index("core:good/flour"),
        index("core:good/bread"),
        index("core:good/firewood"),
        index("core:good/quern"),
    );
    // Lived until the sowing window has closed and a household holds ground of the crop.
    let year = civ_core::time::DAYS_PER_YEAR;
    let past = |day: i64| {
        let doy = day.rem_euclid(year);
        doy > i64::from(crop.sow_until_day) && doy <= i64::from(crop.sow_until_day) + 30
    };
    for _ in 0..800 {
        if past(sim.now().day_index())
            && sim.land().fields.iter().any(|f| usize::from(f.crop) == ci)
        {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let today = sim.now().day_index();
    assert!(past(today), "past the sowing window");
    let hh = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    // All its ground of the crop sown, ripe 60 days from now, tended.
    let mut sown_ha = 0.0;
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == hh && usize::from(f.crop) == ci {
            f.stage = civ_land::FieldStage::Sown;
            f.sown_day = today + 60 - i64::from(crop.grow_days);
            f.work_h = 0.0;
            f.sheaves_kg = 0.0;
            f.tended_h = 1.0e4;
            sown_ha += f.area_ha();
        }
    }
    let seed_kg = sown_ha * crop.seed_kg_per_ha;
    assert!(seed_kg > 1.0, "seed for {sown_ha} ha sown");
    let members = sim
        .people()
        .household(hh)
        .expect("the household")
        .members
        .clone();
    let now = sim.now();
    for &m in &members {
        let grown = sim
            .people()
            .person(m)
            .is_some_and(|p| p.age_years(now) >= 12.0);
        if grown {
            for t in [
                "core:technique/quern_grinding",
                "core:technique/pounding",
                "core:technique/hearth_baking",
            ] {
                let i = rules.catalog.technique_index(t).expect(t);
                if !sim.people().person(m).is_some_and(|p| p.knows(i)) {
                    sim.introduce_technique(m, t, false).expect("introduced");
                }
            }
        }
    }
    {
        let pop = sim.people_mut_for_tests();
        for (_, p) in pop
            .people
            .iter_mut()
            .filter(|(_, p)| members.contains(&p.id))
        {
            let reserve = population::reserve_kcal(p, now, &params);
            p.energy_kcal = (-0.5 * reserve) as f32;
            p.needs_at = now;
        }
        let x = pop
            .households
            .iter_mut()
            .find(|(_, x)| x.id == hh)
            .map(|(_, x)| x)
            .expect("the household");
        x.stores.iter_mut().for_each(|kg| *kg = 0.0);
        x.stores[seed] = seed_kg;
        x.stores[quern] = 1.0;
        x.stores[wood] = 200.0;
        x.stores_at = now;
        pop.forget_views();
    }
    let gate = members.iter().all(|&m| {
        sim.people()
            .person(m)
            .is_some_and(|p| population::may_eat_reserve(p, now, &params))
    });
    assert!(gate, "every member is hungry enough to eat seed");
    let wild: Vec<usize> = rules
        .land
        .resources
        .iter()
        .enumerate()
        .filter(|(_, r)| ["wild_plants", "game", "fish"].contains(&r.id.as_str()))
        .map(|(i, _)| i)
        .collect();
    for _ in 0..10 {
        for &r in &wild {
            sim.land_mut_for_tests().stocks[r]
                .iter_mut()
                .for_each(|s| *s = 0.0);
        }
        sim.advance_minutes(24 * 60).expect("lives");
    }
    let x = sim.people().household(hh).expect("their household");
    let held = population::stores_now(x, sim.now(), &params, &goods);
    let sown_still = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household == hh && usize::from(f.crop) == ci)
        .all(|f| f.stage == civ_land::FieldStage::Sown);
    assert!(sown_still, "its ground stays sown, the harvest to come");
    assert!(
        held[seed] < 0.9 * seed_kg,
        "the seed for ground already sown stayed whole while they starved: {:.1} of {seed_kg:.1} kg",
        held[seed]
    );
    assert!(x.flows.get(Flow::Made, flour) > 0.0, "no seed was ground");
    assert!(
        x.flows.get(Flow::Eaten, bread) + x.flows.get(Flow::Eaten, flour) > 0.0,
        "nothing ground was eaten"
    );
}

/// A household with grain and no seed sets aside from its grain the seed its plan sows, in the
/// window for preparing ground and not outside it, at least what its ground takes, nothing once
/// its seed is enough, and none of the grain it will eat before its harvest (brief
/// `seed-for-sowing` §3 A).
#[test]
fn a_household_with_grain_and_no_seed_sets_its_seed_aside_at_the_window() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let ci = rules.people.farm.crop;
    let crop = rules.catalog.crops[ci].clone();
    let (grain, seed) = (crop.good, crop.seed_good);
    assert_ne!(grain, seed, "the crop's seed is its own good");
    while crop.can_prepare(sim.now().day_index()) {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let hh = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    let set = |sim: &mut Sim, grain_kg: f64, seed_kg: f64| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == hh {
                x.stores[grain] = grain_kg;
                x.stores[seed] = seed_kg;
            }
        }
    };
    let held = |sim: &Sim, g: usize| {
        sim.people()
            .household(hh)
            .and_then(|x| x.stores.get(g).copied())
            .unwrap_or(0.0)
    };
    let run = |sim: &mut Sim| sim.with_ctx_for_tests(|p, c| p.seed_from_grain_for_tests(c));

    // Outside the window: nothing is set aside.
    set(&mut sim, 10_000.0, 0.0);
    run(&mut sim);
    assert_eq!(
        held(&sim, seed),
        0.0,
        "no seed is set aside outside the window"
    );
    assert_eq!(held(&sim, grain), 10_000.0);

    // In the window: the plan's seed, out of its grain, no more than its ground takes.
    for _ in 0..400 {
        if crop.can_prepare(sim.now().day_index()) {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    assert!(
        crop.can_prepare(sim.now().day_index()),
        "the window is open"
    );
    let ground: f64 = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household == hh && usize::from(f.crop) == ci)
        .map(|f| f.area_ha())
        .sum();
    set(&mut sim, 10_000.0, 0.0);
    run(&mut sim);
    let (s, g) = (held(&sim, seed), held(&sim, grain));
    assert!(s > 1.0, "seed is set aside from grain in the window: {s}");
    // Its plan (`farm::plan_area_ha`) is its need as far as its hands allow, which here covers
    // the ground it holds: far short of all its grain.
    assert!(
        s + 1e-6 >= ground * crop.seed_kg_per_ha,
        "at least what its ground takes: {s} kg for {ground} ha"
    );
    assert!(
        s < 0.5 * 10_000.0,
        "its plan's seed, not all its grain: {s} kg"
    );
    // Settling the stores first takes what they lost since they were last settled (a little).
    assert!(
        s + g <= 10_000.0 + 1e-6 && s + g > 9_990.0,
        "grain becomes seed, no more and no less: {s} + {g}"
    );

    // Its seed enough: nothing more is set aside.
    set(&mut sim, 10_000.0, s);
    run(&mut sim);
    assert!(
        held(&sim, seed) <= s,
        "nothing more once its seed is enough"
    );
    assert!(held(&sim, grain) > 9_990.0, "its grain is left as it was");

    // Grain it will eat before its harvest is not put into seed (research 08-02 §2.3: in a
    // crisis seed is eaten): with no other food, fifty kilograms stay grain. Sheaves of its last
    // harvest still to be threshed would be food within days, so none are left.
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == hh && f.stage == civ_land::FieldStage::Reaped {
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
            f.stage = civ_land::FieldStage::Fallow;
        }
    }
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            for (kg, g) in x.stores.iter_mut().zip(&rules.catalog.goods) {
                if g.edible() {
                    *kg = 0.0;
                }
            }
        }
    }
    set(&mut sim, 50.0, 0.0);
    run(&mut sim);
    assert_eq!(held(&sim, seed), 0.0, "grain to eat is not sown");
    assert!(held(&sim, grain) > 49.0);
}

/// The seed review sets aside seed for the ground still to sow (brief `seed-for-sowing` §3 A,
/// "what its plan still sows", "less the area already sown"): a field whose sowing is under way
/// holds the seed already sown into it (`Field::work` puts it in with the work, in proportion),
/// so that part of it is sown and its seed is not set aside again.
#[test]
fn the_seed_review_counts_part_sown_ground_as_sown() {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let ci = rules.people.farm.crop;
    let crop = rules.catalog.crops[ci].clone();
    let (grain, seed) = (crop.good, crop.seed_good);
    assert_ne!(grain, seed, "the crop's seed is its own good");
    // Past the first window (its people break their first ground in it), then into the next.
    while crop.can_prepare(sim.now().day_index()) {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let hh = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .map(|f| f.household)
        .min()
        .expect("a household with a field");
    for _ in 0..400 {
        if crop.can_prepare(sim.now().day_index()) {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    assert!(
        crop.can_prepare(sim.now().day_index()),
        "the window is open"
    );
    let field = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.household == hh && usize::from(f.crop) == ci)
        .map(|f| f.id)
        .min()
        .expect("its field");
    // Its field prepared, and `sown` of its sowing done (the seed for that share in its ground).
    let review = |sim: &mut Sim, sown: f64| {
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.household == hh && usize::from(f.crop) == ci {
                f.stage = civ_land::FieldStage::Fallow;
                f.work_h = 0.0;
            }
            if f.id == field {
                f.broken = true;
                f.stage = civ_land::FieldStage::Prepared;
                f.work_h = (sown * crop.sow_h_per_ha * f.area_ha()) as f32;
            }
        }
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == hh {
                x.stores[grain] = 10_000.0;
                x.stores[seed] = 0.0;
            }
        }
        sim.with_ctx_for_tests(|p, c| p.seed_from_grain_for_tests(c));
        sim.people()
            .household(hh)
            .and_then(|x| x.stores.get(seed).copied())
            .unwrap_or(0.0)
    };
    let ha = sim
        .land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .map(|f| f.area_ha())
        .expect("its field");
    let unsown = review(&mut sim, 0.0);
    assert!(
        unsown + 1e-6 >= ha * crop.seed_kg_per_ha,
        "its plan sows at least the field begun: {unsown:.2} kg for {ha} ha"
    );
    // Half the field sown: the seed in its ground is not set aside again; its plan (the ground
    // begun) is the same, so the seed set aside is the other half's less.
    let half = review(&mut sim, 0.5);
    let in_ground = 0.5 * ha * crop.seed_kg_per_ha;
    assert!(
        (unsown - half - in_ground).abs() < 1e-6,
        "seed set aside again for the half already sown: {half:.2} kg with half sown, \
         {unsown:.2} kg with none ({in_ground:.2} kg in its ground)"
    );
}

/// World 3 lived into its first sowing window until a household holds a field of the crop:
/// the world, the crop, the household, its first field and the field's area.
fn a_field_in_the_sowing_window() -> (Sim, civ_land::CropParams, PermanentId, PermanentId, f64) {
    let mut sim = new_world(3, 0);
    let rules = sim.rules().clone();
    let ci = rules.people.farm.crop;
    let crop = rules.catalog.crops[ci].clone();
    for _ in 0..400 {
        let day = sim.now().day_index();
        if crop.can_sow(day) && sim.land().fields.iter().any(|f| usize::from(f.crop) == ci) {
            break;
        }
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let day = sim.now().day_index();
    assert!(
        crop.can_sow(day) && crop.can_prepare(day),
        "the window is open"
    );
    let (hh, field, ha) = sim
        .land()
        .fields
        .iter()
        .filter(|f| usize::from(f.crop) == ci)
        .min_by_key(|f| (f.household, f.id))
        .map(|f| (f.household, f.id, f.area_ha()))
        .expect("a household with a field");
    (sim, crop, hh, field, ha)
}

/// Household `hh`'s ground of the crop resting, but `field` prepared with `sown` of its sowing
/// done (the seed for that share in its ground), and the household holding no grain or seed.
fn part_sown(
    sim: &mut Sim,
    crop: &civ_land::CropParams,
    hh: PermanentId,
    field: PermanentId,
    sown: f64,
) {
    let ci = sim.rules().people.farm.crop;
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == hh && usize::from(f.crop) == ci {
            f.stage = civ_land::FieldStage::Fallow;
            f.work_h = 0.0;
        }
        if f.id == field {
            f.broken = true;
            f.stage = civ_land::FieldStage::Prepared;
            f.work_h = (sown * crop.sow_h_per_ha * f.area_ha()) as f32;
        }
    }
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[crop.good] = 0.0;
            x.stores[crop.seed_good] = 0.0;
        }
    }
}

/// Seed asked of neighbours is for the ground the plan still sows of the ground held unsown
/// (brief `seed-for-sowing` §3 B): the part of a field already sown has its seed in the ground,
/// so it is not asked for again (as the review, §3 A, does not set it aside again).
#[test]
fn seed_asked_of_neighbours_counts_part_sown_ground_as_sown() {
    let (mut sim, crop, hh, field, ha) = a_field_in_the_sowing_window();
    let short = |sim: &mut Sim, sown: f64| {
        part_sown(sim, &crop, hh, field, sown);
        sim.with_ctx_for_tests(|p, c| p.seed_short_kg_for_tests(c, hh))
    };
    let none = short(&mut sim, 0.0);
    assert!(
        none + 1e-6 >= ha * crop.seed_kg_per_ha,
        "with no seed or grain it asks at least the field begun: {none:.2} kg for {ha} ha"
    );
    let half = short(&mut sim, 0.5);
    let in_ground = 0.5 * ha * crop.seed_kg_per_ha;
    assert!(
        (none - half - in_ground).abs() < 1e-6,
        "seed asked again for the half already sown: {half:.2} kg with half sown, \
         {none:.2} kg with none ({in_ground:.2} kg in its ground)"
    );
    // Ground reaped is not ground held unsown: with every field of the crop it holds reaped, it
    // holds none to sow and asks none (its new ground is sown from its own grain).
    part_sown(&mut sim, &crop, hh, field, 0.0);
    let ci = sim.rules().people.farm.crop;
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == hh && usize::from(f.crop) == ci {
            f.stage = civ_land::FieldStage::Reaped;
        }
    }
    let reaped = sim.with_ctx_for_tests(|p, c| p.seed_short_kg_for_tests(c, hh));
    assert_eq!(reaped, 0.0, "seed asked for ground reaped: {reaped:.2} kg");
}

/// The seed kept from the hungry in the window is for the ground the plan still sows (brief
/// `protected-seed` §3 and §5: its plan less the ground sown): the part of a field already sown
/// has its seed in the ground, so it is not kept again.
#[test]
fn the_seed_protected_in_the_window_counts_part_sown_ground_as_sown() {
    let (mut sim, crop, hh, field, ha) = a_field_in_the_sowing_window();
    let kept = |sim: &mut Sim, sown: f64| {
        part_sown(sim, &crop, hh, field, sown);
        let (g, kg) = sim
            .with_ctx_for_tests(|p, c| p.protected_seed_for_tests(c, hh))
            .expect("it plans ground");
        assert_eq!(g, crop.seed_good, "the crop's seed");
        kg
    };
    let none = kept(&mut sim, 0.0);
    assert!(
        none + 1e-6 >= ha * crop.seed_kg_per_ha,
        "the plan's seed, at least the field begun: {none:.2} kg for {ha} ha"
    );
    let half = kept(&mut sim, 0.5);
    let in_ground = 0.5 * ha * crop.seed_kg_per_ha;
    assert!(
        (none - half - in_ground).abs() < 1e-6,
        "seed kept again for the half already sown: {half:.2} kg with half sown, \
         {none:.2} kg with none ({in_ground:.2} kg in its ground)"
    );
}

/// The ground a household seeks new fields on (`farm::breakable_in_reach`, read row by row over
/// the box a field's walk lies in since plan §8 36, `c8b90857`): every cell its walking reaches
/// within a field's walk that is dry, walkable and arable, in cell order, with its walking time to
/// the bit. None beyond a field's walk, none on water or ground that cannot be broken, none left
/// out; the walks read here reach both kinds of ground it must leave out.
#[test]
fn new_fields_are_sought_on_every_breakable_cell_within_a_field_s_walk_and_no_other() {
    let sim = lived();
    let (map, nav, land, rules) = (sim.map(), sim.nav(), sim.land(), sim.rules());
    let params = &rules.people;
    let max_s = (params.farm.max_walk_minutes * 60.0) as f32;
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
    let bits = |v: &[(u32, f32)]| -> Vec<(u32, u32)> {
        v.iter().map(|&(c, s)| (c, s.to_bits())).collect()
    };
    let (mut left_out, mut beyond) = (0, 0);
    assert!(!land.settlements.is_empty(), "a settlement");
    for s in &land.settlements {
        let from = population::cell_of(map, s.hearth_m);
        // A walk twice a field's, on the trails as they lie.
        let trail = |c: usize| land.wear.factor(c);
        let reach = nav.travel_field(&map.elevation, from, 2.0 * max_s, &trail);
        let got = civ_agents::farm::breakable_in_reach(map, nav, land, &rules.land, &reach, params);
        let mut want: Vec<(u32, f32)> = reach
            .iter()
            .filter(|&(c, t)| t <= max_s && breakable(c))
            .map(|(c, t)| (c as u32, t))
            .collect();
        want.sort_unstable_by_key(|x| x.0);
        assert_eq!(bits(&got), bits(&want), "from {}", s.name);
        left_out += reach
            .iter()
            .filter(|&(c, t)| t <= max_s && !breakable(c))
            .count();
        beyond += reach
            .iter()
            .filter(|&(c, t)| t > max_s && t.is_finite() && breakable(c))
            .count();
    }
    assert!(
        left_out > 0 && beyond > 0,
        "the walks reach ground within a field's walk that cannot be broken ({left_out} cells) \
         and ground that could beyond it ({beyond})"
    );
}
