//! A world started from a labelled scenario (slice B10; the owner's yes of 2026-12-23): its bands
//! find a mill in place on the first day where their river would turn one, or are told why not;
//! what they are given is in the accounts from the first minute; they grind their grain at it; and
//! the world says for good that it is no evidence. Any other world is as it was.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::history::{ChronicleKind, Reason};
use civ_agents::person::{Flow, Flows};
use civ_agents::population::unaccounted;
use civ_content::{Bands, ContentRegistry};
use civ_core::PermanentId;
use civ_sim::{DEFAULT_MAP_SIZE, NewWorld, SCENARIO_MARK, Sim, SimError, persist};
use commons_persist::{SaveDir, SaveKind};

const DAY: i64 = 1440;
const START: &str = "later:start/mill_town";

fn content() -> &'static ContentRegistry {
    static C: OnceLock<ContentRegistry> = OnceLock::new();
    C.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")));
        civ_content::load(&root.expect("content/ is above the crate"))
            .registry
            .expect("the content loads")
    })
}

fn create(content: &ContentRegistry, seed: u64, start: &str) -> Result<Sim, SimError> {
    Sim::create_for_tests(
        &NewWorld {
            name: "Mill town".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 1024,
            band_size: 30,
            neighbours: vec![30, 30],
            neighbours_known: true,
            start_id: start.to_owned(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
}

fn town(seed: u64) -> Sim {
    create(content(), seed, START).expect("generates")
}

/// The first world, by seed, where some band's river turns a mill at low water. About one
/// settlement in four has a site worth building at (run 51681640118), so eight worlds of three
/// bands without one would be a fault in the setting.
fn with_a_mill() -> Sim {
    for seed in 1..=8 {
        let sim = town(seed);
        if !sim.land().installations.is_empty() {
            return sim;
        }
        println!("seed {seed}: {:?}", sim.told_in_place());
    }
    panic!("no band of eight worlds was given a mill");
}

fn good(sim: &Sim, id: &str) -> usize {
    let id = format!("core:good/{id}");
    let mut goods = sim.rules().catalog.goods.iter();
    goods.position(|g| g.id == id).expect("a good")
}

/// The goods that are in the world and did not come into it, or came and are not there, counted
/// from nothing at all.
fn out_of_balance(sim: &Sim) -> Vec<(usize, f64)> {
    let (held, flows) = (sim.people().goods_held(), sim.people().flows());
    unaccounted(
        sim.rules().catalog.goods.len(),
        (&[], &Flows::default()),
        (&held, &flows),
    )
}

/// Whether everyone has decided what to do first, and once only.
fn begun(sim: &Sim) -> bool {
    let mut people = sim.people().people.iter();
    people.all(|(_, p)| p.receipts.len() == 1)
}

fn balances(sim: &Sim) {
    let out = out_of_balance(sim);
    assert!(out.is_empty(), "good and amount: {out:?}");
}

/// What is wrong with the world's own books.
fn problems(sim: &Sim) -> Vec<String> {
    let mut out = sim.people().problems(u64::MAX, usize::MAX);
    let habitats = sim.rules().land.habitats.len();
    out.extend(sim.land().problems(sim.map(), habitats, u64::MAX));
    out
}

/// The Create page offers world seed 1 as one where all three bands have a mill, by the words of the
/// start's description, for in many worlds no band has one. Made as that page makes it: the river
/// valley, the default size, bands of the default size, and nobody told where the others camped.
#[test]
fn the_seed_the_start_offers_has_a_mill_for_every_band() {
    let start = content().start(START).expect("the mill town");
    assert!(
        start
            .description
            .contains("World seed 1 is one where all three groups have one"),
        "{}",
        start.description
    );
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Mill town".to_owned(),
            seed: 1,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: DEFAULT_MAP_SIZE,
            band_size: 0,
            neighbours: vec![0, 0],
            neighbours_known: false,
            start_id: START.to_owned(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    let ready = (0..sim.land().installations.len())
        .filter(|&i| sim.land().installation_ready(i))
        .count();
    let settlements = sim.land().settlements.len();
    assert_eq!((settlements, ready), (3, 3), "{:?}", sim.told_in_place());
}

/// On the first minute each band has a mill whose wheel stands and turns at low water, its race
/// dug and its owner one of them who knows its way, or the chronicle says why it has none.
#[test]
fn at_the_first_minute_each_band_has_a_mill_or_is_told_why_not() {
    let (mut stood, mut unpaid) = (0, 0);
    for seed in [1, 3] {
        let sim = town(seed);
        let wheel = good(&sim, "water_wheel");
        let way = sim
            .rules()
            .catalog
            .technique_index("core:technique/water_wheel");
        let way = way.expect("the way");
        let low = sim.land().low_flow_share(&sim.rules().land);
        for s in &sim.land().settlements {
            let of_theirs = |owner: PermanentId| {
                sim.people().household(owner).and_then(|x| x.settlement) == Some(s.id)
            };
            let mills: Vec<usize> = (0..sim.land().installations.len())
                .filter(|&i| of_theirs(sim.land().installations[i].owner))
                .collect();
            let told: Vec<_> = (sim.people().chronicle.iter())
                .filter(|e| e.kind == ChronicleKind::Equipped && e.settlement == Some(s.id))
                .filter(|e| e.name.contains("mill stood ready"))
                .collect();
            assert_eq!(told.len(), 1, "seed {seed}, {}: {told:?}", s.name);
            assert!(told[0].name.contains(&s.name), "{}", told[0].name);
            let [i] = mills[..] else {
                assert!(mills.is_empty(), "one mill to a band");
                assert_eq!(told[0].number, 0.0);
                assert!(told[0].name.starts_with("No mill"), "{}", told[0].name);
                unpaid += usize::from(told[0].name.contains("to pay for its keeping"));
                continue;
            };
            stood += 1;
            assert_eq!(told[0].number, 1.0);
            let mill = &sim.land().installations[i];
            assert!(sim.land().installation_ready(i), "its race is dug");
            // By the mean year's lowest water it still gives its wheel something to turn with.
            let reach = &sim.map().reaches[mill.reach as usize];
            let low_m3s = (f64::from(reach.discharge_m3s) * low).min(mill.race_m3s);
            assert!(low_m3s > 0.0 && mill.head_m >= 0.5, "{mill:?}");
            let owner = sim.people().household(mill.owner).expect("its owner");
            assert!(owner.stores[wheel] >= 1.0, "the wheel is in its keeping");
            let mut members = owner.members.iter().filter_map(|&m| sim.people().person(m));
            assert!(members.any(|p| p.knows(way)), "it knows its way");
        }
        assert_eq!(problems(&sim), Vec::<String>::new(), "seed {seed}");
        assert!(
            begun(&sim),
            "seed {seed}: each decides once all is in place"
        );
        println!("seed {seed}: {:?}", sim.told_in_place());
    }
    println!("{stood} mills stood, {unpaid} would not have paid");
    // Both are among the six bands: without one of each, half of this would show nothing.
    assert!(stood > 0, "no band was given a mill");
    assert!(
        unpaid > 0,
        "a wheel that spares less than its keeping is not given"
    );
}

/// Founders have no day of grinding behind them, so what a mill would be worth is read from what all
/// of them would eat: the neighbours who would bring it their grain, as well as its owner's people.
#[test]
fn a_band_s_mill_is_weighed_by_the_flour_all_its_people_would_eat() {
    let mut bare = content().clone();
    let start = bare.starts.iter_mut().find(|s| s.id == START);
    let equipped = start.and_then(|s| s.equipped.as_mut()).expect("a scenario");
    equipped.machines.clear();
    let (mut given, mut called) = (0, 0);
    for seed in 1..=8 {
        let mut sim = create(&bare, seed, START).expect("generates");
        assert!(sim.land().installations.is_empty(), "none is given yet");
        let wheel = good(&sim, "water_wheel");
        let bands: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        for band in bands {
            let Ok(mill) = sim.with_ctx_for_tests(|pop, ctx| pop.give_mill(ctx, band, wheel))
            else {
                continue;
            };
            given += 1;
            let told = mill.told;
            println!("seed {seed}: {told:?}");
            assert!(told.own_kg > 0.0, "its own people eat: {told:?}");
            called += usize::from(told.homes > 0 && told.custom_kg > 0.0);
        }
        if called > 0 {
            return;
        }
    }
    panic!("of {given} mills none was reckoned to grind for a neighbour");
}

/// Everything they start with came in by the accounts: from the first minute what is held is what
/// was brought, a mill's wheel among it, and it still is after some days. They bring grain in place
/// of ready food, and no more food than any founders do.
#[test]
fn what_a_scenario_gives_is_in_the_accounts_from_the_first_minute() {
    let mut sim = with_a_mill();
    balances(&sim);
    let wheel = good(&sim, "water_wheel");
    let flows = sim.people().flows();
    let mills = sim.land().installations.len();
    assert_eq!(flows.get(Flow::Brought, wheel), mills as f64);

    let (grain, ready) = (good(&sim, "grain"), sim.rules().people.band.provisions_good);
    let kcal = |g: usize| sim.rules().catalog.goods[g].kcal_per_kg;
    let equipped = content().start(START).and_then(|s| s.equipped.as_ref());
    let equipped = equipped.expect("a scenario");
    let days = equipped.provisions_days.expect("less ready food");
    let stored = equipped.stores[0].1;
    for (_, x) in sim.people().households.iter() {
        let day = x.members.len() as f64 * sim.rules().people.household.daily_kcal_per_person;
        let close = |kg: f64, d: f64, g: usize| (kg * kcal(g) / (day * d) - 1.0).abs() < 1e-9;
        assert!(close(x.stores[ready], days, ready), "{:?}", x.stores[ready]);
        assert!(
            close(x.stores[grain], stored, grain),
            "{:?}",
            x.stores[grain]
        );
    }
    let any = sim.rules().people.band.provisions_days;
    assert_eq!(days + stored, any, "another start, and no richer one");

    sim.advance_minutes(3 * DAY).expect("lives");
    balances(&sim);
    assert_eq!(problems(&sim), Vec::<String>::new());
}

/// The mill is used: days lived by the clock turn grain into flour by the wheel, its owner's at home
/// or a neighbour's for a toll, who may come while they still hold ready food. A wheel that stands
/// and is never turned would say nothing of a mill.
#[test]
fn people_who_were_given_a_mill_grind_at_it() {
    let mut sim = with_a_mill();
    let mut recipes = sim.rules().catalog.recipes.iter();
    let powered = recipes.position(|r| r.id == "core:recipe/grind_grain_water");
    let powered = powered.expect("the wheel's way");
    let by_wheel = |sim: &Sim| -> (f64, f64) {
        let own = sim.people().turned_out.iter();
        let own = own
            .filter(|((_, r), _)| *r == powered)
            .map(|(_, kg)| kg)
            .sum();
        (own, sim.people().mill_trips[0].flour_kg)
    };
    assert_eq!(by_wheel(&sim), (0.0, 0.0), "nothing yet");
    let mut turned = None;
    for day in 1..=30 {
        sim.advance_minutes(DAY).expect("lives");
        let (own, brought) = by_wheel(&sim);
        if own + brought > 0.0 {
            println!("day {day}: {own:.1} kg by its owner, {brought:.1} kg for neighbours");
            turned = Some(day);
            break;
        }
    }
    assert!(
        turned.is_some(),
        "nobody ground at the wheel in thirty days"
    );
    balances(&sim);
}

/// The mark is the world's for good: it goes through a save and a load, the list of saves shows it
/// without the world being loaded, and so does what is told of the first day.
#[test]
fn the_mark_goes_through_a_save_and_a_load() {
    let mut sim = town(3);
    assert_eq!(sim.scenario_mark(), Some(SCENARIO_MARK));
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "first").expect("saves");
    let listed = persist::describe(&saved.path, content());
    assert!(listed.compatible, "{}", listed.note);
    assert_eq!(listed.scenario_mark, Some(SCENARIO_MARK));
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.scenario_mark(), Some(SCENARIO_MARK));
    assert_eq!(loaded.meta(), sim.meta());
    assert_eq!(loaded.told_in_place(), sim.told_in_place());
    assert_eq!(loaded.land().installations, sim.land().installations);
    assert_eq!(told(&loaded), Some(SCENARIO_MARK.to_owned()));
    assert_eq!(on_progress(&loaded), Some(SCENARIO_MARK.to_owned()));
}

/// The mark the observer is told of the world (wire 1.128).
fn told(sim: &Sim) -> Option<String> {
    use civ_schema::flatbuffers::{self, FlatBufferBuilder};
    let mut fbb = FlatBufferBuilder::new();
    let world = civ_sim::frames::world_info(&mut fbb, sim);
    fbb.finish(world, None);
    let w = flatbuffers::root::<civ_schema::wire::WorldInfo>(fbb.finished_data()).expect("decodes");
    w.scenario_mark().map(str::to_owned)
}

/// The mark the Progress page is told of the world.
fn on_progress(sim: &Sim) -> Option<String> {
    let told = civ_sim::frames::progress::progress_response(sim);
    let r = civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&told).expect("decodes");
    let p = r.body_as_progress().expect("the progress");
    p.scenario().map(str::to_owned)
}

/// A world made with no start, or with one that is knowledge alone, is as it was: nothing is in
/// place, its founders bring the ready food they always did, and it carries no mark.
#[test]
fn any_other_world_is_as_it_was() {
    for start in ["", "core:start/kilns_and_copper"] {
        let mut sim = create(content(), 3, start).expect("generates");
        assert_eq!(sim.scenario_mark(), None);
        assert_eq!(told(&sim), None);
        assert_eq!(on_progress(&sim), None);
        assert!(sim.told_in_place().is_empty());
        assert!(sim.land().installations.is_empty() && sim.land().buildings.is_empty());
        assert!(begun(&sim), "each has decided what to do first");
        let band = &sim.rules().people.band;
        let (ready, days) = (band.provisions_good, band.provisions_days);
        let kcal = sim.rules().catalog.goods[ready].kcal_per_kg;
        for (_, x) in sim.people().households.iter() {
            let day = x.members.len() as f64 * sim.rules().people.household.daily_kcal_per_person;
            let as_ever = x.stores[ready] * kcal / (day * days);
            assert!((as_ever - 1.0).abs() < 1e-9, "{as_ever}");
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "plain").expect("saves");
        assert_eq!(
            persist::describe(&saved.path, content()).scenario_mark,
            None
        );
        let loaded = persist::load(&saved.path, content()).expect("loads");
        assert_eq!(loaded.scenario_mark(), None);
    }
}

/// A scenario may also stand homes: each household finds the one it would lay out standing and
/// lives in it, what it is made of came in by the accounts and is built in, and the kernel's own
/// weighing keeps it up; or the chronicle says why it has none. Only the bands named have them.
#[test]
fn a_scenario_that_names_homes_stands_the_ones_its_people_would_lay_out() {
    let mut other = content().clone();
    let homes: Vec<usize> = (0..other.catalog.buildings.len())
        .filter(|&i| {
            other.catalog.buildings[i].use_ == civ_land::PlotUse::Dwelling
                && !other.catalog.buildings[i].when.to_let
        })
        .collect();
    let start = other.starts.iter_mut().find(|s| s.id == START);
    let equipped = start.and_then(|s| s.equipped.as_mut()).expect("a scenario");
    equipped.buildings = homes.iter().map(|&i| (i, Bands(vec![1]))).collect();
    let mut sim = create(&other, 3, START).expect("generates");
    let first = sim.land().settlements[0].id;
    let mut standing = 0;
    for (_, x) in sim.people().households.iter() {
        let mut its = sim.land().buildings.iter().filter(|b| b.household == x.id);
        let Some(b) = its.next() else {
            continue;
        };
        assert_eq!(x.settlement, Some(first), "the first band alone has them");
        assert!(b.finished() && b.standing(), "{b:?}");
        assert_eq!(x.home, civ_agents::build::centre_m(&b.spec));
        assert!(x.sheltered, "its stores are under its roof");
        for m in &x.members {
            assert_eq!(sim.people().person(*m).expect("lives").pos, x.home);
        }
        standing += 1;
    }
    println!("{standing} homes stood: {:?}", sim.told_in_place());
    assert!(standing > 0, "no household found a home standing");
    assert!(
        sim.told_in_place()
            .iter()
            .any(|t| t.starts_with("Homes stood ready"))
    );
    balances(&sim);
    assert_eq!(problems(&sim), Vec::<String>::new());
    // They live on from there.
    sim.advance_minutes(2 * DAY).expect("lives");
    assert_eq!(problems(&sim), Vec::<String>::new());
}

/// Points a harvest adds to breaking ground, summed over the weighings people keep in which they
/// chose it or had it next, and how many those are.
fn worth_of_ground(sim: &Sim) -> (f64, f64) {
    let mut activities = sim.rules().catalog.activities.iter();
    let ground = activities.position(|a| a.id == "core:activity/prepare_field");
    let ground = ground.expect("breaking ground");
    let weighed = (sim.people().people.iter())
        .flat_map(|(_, p)| &p.receipts)
        .flat_map(|r| std::iter::once(&r.chosen).chain(&r.runner_up))
        .filter(|s| usize::from(s.def) == ground)
        .filter_map(|s| s.terms.iter().find(|t| t.reason == Reason::Harvest))
        .map(|t| f64::from(t.points));
    weighed.fold((0.0, 0.0), |(sum, n), points| (sum + points, n + 1.0))
}

/// What a band brings to live on carries it to dependable harvests, whatever good it is: grain
/// brought makes the first fields worth no less than provisions do, and pays for no bigger home.
/// It did both, and towns that lived on it sowed a fifth of the ground in their first spring and
/// starved from their second autumn (PROJECT_PLAN §9, 2026-12-31). Grain beyond it is a harvest in
/// hand, and weighs as in any world.
#[test]
fn grain_brought_to_live_on_is_no_harvest_already_in() {
    let equipped = |grain: bool| {
        let mut other = content().clone();
        let start = other.starts.iter_mut().find(|s| s.id == START);
        let e = start.and_then(|s| s.equipped.as_mut()).expect("a scenario");
        e.machines.clear();
        if !grain {
            e.stores.clear();
            e.provisions_days = None;
        }
        create(&other, 3, START).expect("generates")
    };
    let homes = |sim: &mut Sim| -> Vec<(String, f64)> {
        let households = sim.people().households.iter();
        let households: Vec<PermanentId> = households.map(|(_, x)| x.id).take(3).collect();
        let home = |of: PermanentId| {
            let id = sim.with_ctx_for_tests(|pop, ctx| pop.begin_home_for_tests(ctx, of));
            let b = sim.land().building(id.expect("a home")).expect("begun");
            (b.spec.program.clone(), civ_agents::build::floor_m2(&b.spec))
        };
        households.into_iter().map(home).collect()
    };
    // At each of the first three mornings, of the day before.
    let field = |mut sim: Sim| {
        (0..3).fold((0.0, 0.0), |(sum, n), _| {
            sim.advance_minutes(DAY).expect("lives");
            let (points, times) = worth_of_ground(&sim);
            (sum + points, n + times)
        })
    };
    let (mut by_grain, mut by_provisions) = (equipped(true), equipped(false));
    let mut richer = equipped(true);
    let grain = good(&richer, "grain");
    for (_, x) in richer.people_mut_for_tests().households.iter_mut() {
        x.stores[grain] *= 2.0;
    }
    let (theirs, usual) = (homes(&mut by_grain), homes(&mut by_provisions));
    println!("homes: {theirs:?} with grain, {usual:?} with provisions");
    let (grain_f, ready_f, more_f) = (field(by_grain), field(by_provisions), field(richer));
    println!(
        "fields, points and times: {grain_f:?} with grain, {ready_f:?} with provisions, {more_f:?} with twice the grain"
    );
    let mean = |(points, times): (f64, f64)| points / times.max(1.0);
    assert!(ready_f.1 >= 10.0, "few weigh a field in the first days");
    let share = mean(grain_f) / mean(ready_f);
    assert!((share - 1.0).abs() < 0.1, "a field is worth {share}");
    // Of twice the grain, the half beyond what they brought is their own.
    assert!(more_f.0 < 0.5 * ready_f.0, "{more_f:?} against {ready_f:?}");
    assert_eq!(theirs, usual, "what they would build");
}

/// What is left of the food a scenario's founders brought is theirs alone, and no more in all than
/// the days they have still to live on it: a family sent to them later brought ready food, so
/// whatever grain it has is a harvest in hand; and of two stores the first named is eaten first.
#[test]
fn what_is_left_of_the_food_brought_is_the_founders_and_no_more_than_the_days_left() {
    let mut other = content().clone();
    let goods = &other.catalog.goods;
    let at = |id: &str| goods.iter().position(|g| g.id == id).expect("a good");
    let (grain, groats) = (at("core:good/grain"), at("core:good/groats"));
    let start = other.starts.iter_mut().find(|s| s.id == START);
    let e = start.and_then(|s| s.equipped.as_mut()).expect("a scenario");
    e.machines.clear();
    e.stores = vec![
        (grain, 300.0, Bands::default()),
        (groats, 200.0, Bands::default()),
    ];
    e.provisions_days = Some(14.0);
    let mut sim = create(&other, 3, START).expect("generates");
    let founders = sim.people().households.iter().map(|(_, x)| x).next();
    let (founders, people) = founders.map(|x| (x.id, x.members.len())).expect("one");
    let hearth = sim.land().settlements[0].hearth_m;
    let sent = sim.spawn_family(hearth).expect("a family comes").household;
    let a_day = sim.rules().people.household.daily_kcal_per_person;
    // Days of each store left to `household`, so many days after the bands came.
    let mut left = |household: PermanentId, day: i64| {
        sim.with_ctx_for_tests(|pop, ctx| {
            ctx.now = ctx.now.plus_minutes(day * DAY);
            [grain, groats]
                .map(|g| pop.brought_left_for_tests(ctx, household, g) / (people as f64 * a_day))
        })
    };
    for (day, grain, groats) in [
        (0, 300.0, 200.0),
        (14, 300.0, 200.0),
        (114, 200.0, 200.0),
        (314, 0.0, 200.0),
        (414, 0.0, 100.0),
        (600, 0.0, 0.0),
    ] {
        let [a, b] = left(founders, day);
        assert!(
            (a - grain).abs() < 1e-6 && (b - groats).abs() < 1e-6,
            "day {day}: {a} days of grain and {b} of groats"
        );
        assert_eq!(left(sent, day), [0.0, 0.0], "a family sent, day {day}");
    }
}
