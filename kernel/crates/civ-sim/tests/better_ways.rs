//! Ways that get better with a place's practice (slice B14a): what counts as practice, and where.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::make;
use civ_agents::params::RecipeDef;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim};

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

fn world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Brickfield".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [9; 16],
    )
    .expect("generates")
}

fn good(id: &str) -> usize {
    let id = format!("core:good/{id}");
    let goods = &content().catalog.goods;
    goods.iter().position(|g| g.id == id).expect("a good")
}

fn technique(id: &str) -> u16 {
    let id = format!("core:technique/{id}");
    let techniques = &content().catalog.techniques;
    techniques.iter().position(|t| t.id == id).expect("known") as u16
}

fn activity(id: &str) -> usize {
    let id = format!("core:activity/{id}");
    let activities = &content().catalog.activities;
    activities.iter().position(|a| a.id == id).expect("a work")
}

/// The recipe worked at make activity `act`.
fn recipe(act: usize) -> &'static RecipeDef {
    let catalog = &content().catalog;
    &catalog.recipes[catalog.activities[act].recipe.expect("a making")]
}

/// Grown people, with their households, oldest households first.
fn grown(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    let now = sim.now();
    let mut out: Vec<(PermanentId, PermanentId)> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.age_years(now) >= 20.0)
        .map(|(_, p)| (p.household, p.id))
        .collect();
    out.sort();
    out
}

/// Sets household `h`'s stores of the goods given.
fn set(sim: &mut Sim, h: PermanentId, kg: &[(&str, f64)]) {
    let pop = sim.people_mut_for_tests();
    let (_, x) = pop
        .households
        .iter_mut()
        .find(|(_, x)| x.id == h)
        .expect("a household");
    for &(id, v) in kg {
        x.stores[good(id)] = v;
    }
}

fn store(sim: &Sim, h: PermanentId, id: &str) -> f64 {
    sim.people().household(h).expect("a household").stores[good(id)]
}

fn home_of(sim: &Sim, h: PermanentId) -> PermanentId {
    let x = sim.people().household(h).expect("a household");
    x.settlement.expect("a settlement")
}

#[test]
fn practice_is_the_hours_in_what_was_really_made_and_belongs_to_the_place() {
    let mut sim = world(3);
    let (hh, who) = grown(&sim)[0];
    let home = home_of(&sim, hh);
    let (fire, burn) = (activity("fire_bricks"), activity("burn_charcoal"));
    let (firing, charring) = (technique("firing"), technique("charcoal_burning"));
    set(
        &mut sim,
        hh,
        &[("kiln", 1.0), ("clay", 4_000.0), ("firewood", 9_000.0)],
    );
    let practised = |sim: &Sim, t: u16| {
        let kept = sim.people().practice.get(&(home, t));
        kept.copied().unwrap_or(0)
    };
    assert!(sim.people().practice.is_empty(), "nothing made yet");
    let work = |sim: &mut Sim, act: usize| {
        sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 480));
    };
    // A session with clay to spare: all of its eight hours are in the bricks.
    work(&mut sim, fire);
    let r = recipe(fire);
    let units = store(&sim, hh, "brick") / r.outputs[0].1;
    assert!(units > 1.0 && units < r.max_units, "{units} bricks");
    assert_eq!(practised(&sim, firing), 480);
    // One that ran short of clay is practice for the hours its few bricks took, at the same pace.
    let speed = (r.session_h + units * r.unit_h) / 8.0;
    set(&mut sim, hh, &[("clay", 40.0)]);
    work(&mut sim, fire);
    let short = practised(&sim, firing) - 480;
    let took = make::minutes_for(r, 10.0, speed);
    assert!(
        (short as f64 - took).abs() < 0.03 * took && took < 470.0,
        "{short} minutes of practice for {took:.0} of work"
    );
    // One that made nothing is none, however long they sat there.
    set(&mut sim, hh, &[("clay", 0.0)]);
    let before = practised(&sim, firing);
    work(&mut sim, fire);
    assert_eq!(practised(&sim, firing), before);
    // A mound is practice as it is stacked; the days it burns, and a look at it, are none.
    work(&mut sim, burn);
    let stacked = practised(&sim, charring);
    assert!(stacked > 0 && stacked <= 480, "{stacked}");
    work(&mut sim, burn);
    assert_eq!(practised(&sim, charring), stacked);
    // Nothing else, and nobody else's place, has practised.
    let keys: Vec<_> = sim.people().practice.keys().copied().collect();
    let mut want = vec![(home, firing), (home, charring)];
    want.sort_unstable();
    assert_eq!(keys, want);
}

#[test]
fn work_for_a_workshop_is_practice_of_its_owners_place() {
    let mut sim = world(3);
    let people = grown(&sim);
    let (owner, keeper) = people[0];
    let hand = people.iter().find(|p| p.0 != owner).expect("a hand").1;
    let home = home_of(&sim, owner);
    set(
        &mut sim,
        owner,
        &[("kiln", 1.0), ("clay", 4_000.0), ("firewood", 9_000.0)],
    );
    let brick = good("brick");
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, owner, keeper, brick))
        .expect("a workshop");
    let fire = activity("fire_bricks");
    for who in [keeper, hand] {
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, fire, 480, firm));
    }
    assert_eq!(
        sim.people().practice.iter().collect::<Vec<_>>(),
        vec![(&(home, technique("firing")), &960)]
    );
}
