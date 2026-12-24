//! Trying at any trouble, and the pace of finding (slice B06; `docs/briefs/breadth-first-slices.md`):
//! what a session counts for, however the day is lived; what turns a household to trying; what it
//! must have to try with; and how far each step on the way to the first machine leaves people
//! able to take the next.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, Sim, persist};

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

fn world(content: &ContentRegistry, seed: u64, band_size: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Trying".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size,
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

fn technique(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.technique_index(id).expect(id)
}

fn good(sim: &Sim, id: &str) -> usize {
    let goods = &sim.rules().catalog.goods;
    goods.iter().position(|g| g.id == id).expect(id)
}

/// The world's one settlement lives by household from the next midnight on.
fn by_household(sim: &mut Sim) {
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
    sim.advance_to_midnight().expect("advances");
}

#[test]
fn a_day_lived_by_household_gives_every_work_of_it_its_own_draw() {
    let mut variant = content().clone();
    let drying = variant
        .catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    // Every work people do might find it, each hour whole: half of those trying in a day's hours.
    variant.catalog.techniques[drying].tried_in = (0..variant.catalog.activities.len()).collect();
    variant.catalog.techniques[drying].needs = Vec::new();
    variant.catalog.techniques[drying].answers_spoilage = Vec::new();
    variant.catalog.techniques[drying].e50_h = 24.0;
    let mut sim = world(&variant, 5, 120);
    sim.rules_mut_for_tests()
        .expect("rules")
        .people
        .knowledge
        .experiment_share = 1.0;
    by_household(&mut sim);
    let before = sim.people().trying.hours();
    let knew = finders(&sim, drying);
    sim.advance_minutes(4 * MINUTES_PER_DAY).expect("advances");
    let hours = sim.people().trying.hours() - before;
    let found = (finders(&sim, drying) - knew) as f64;
    // Each hour's chance added up over the hours until each found it is how many find it, whatever
    // the lengths of the works.
    let expected = std::f64::consts::LN_2 * hours / 24.0;
    assert!(expected > 40.0, "{hours} hours");
    assert!(
        (found / expected - 1.0).abs() < 0.3,
        "{found} found it in {hours} hours, for {expected}"
    );
}

fn finders(sim: &Sim, t: usize) -> usize {
    let people = &sim.people().people;
    people.iter().filter(|(_, p)| p.knows(t)).count()
}

#[test]
fn a_day_lived_by_household_holds_one_session_of_trying_at_most() {
    let mut variant = content().clone();
    let drying = variant
        .catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    variant.catalog.techniques[drying].tried_in = Vec::new();
    variant.catalog.techniques[drying].needs = Vec::new();
    let mut sim = world(&variant, 5, 40);
    let meat = good(&sim, "core:good/meat");
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    (k.try_gap_days, k.w_try) = (0.0, 20.0);
    by_household(&mut sim);
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        h.stores[meat] += 500.0;
    }
    let before = sim.people().trying.clone();
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    let people = sim.people();
    let of = |p: PermanentId| people.trying.hours_of(p) - before.hours_of(p);
    let hours: Vec<f64> = people.people.iter().map(|(_, p)| of(p.id)).collect();
    let most = hours.iter().copied().fold(0.0, f64::max);
    assert!(hours.iter().filter(|&&h| h > 0.0).count() > 5, "{hours:?}");
    assert!(most <= 1.0 + 1e-9, "one session: {most} hours");
}

/// `sim` as a save of it loads.
fn saved_and_loaded(sim: &mut Sim, content: &ContentRegistry) -> Sim {
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = commons_persist::SaveDir::create(dir.path().join("w"), civ_schema::SAVE_EXTENSION)
        .expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "mid").expect("saves");
    persist::load(&saved.path, content).expect("loads")
}

#[test]
fn a_household_s_season_is_tallied_in_either_kind_of_day_and_kept_by_a_save() {
    let mut worked = Vec::new();
    for household in [false, true] {
        let mut sim = world(content(), 5, 40);
        if household {
            by_household(&mut sim);
        } else {
            sim.advance_to_midnight().expect("advances");
        }
        // The start of the year is mid-winter: into the middle of its first season.
        sim.advance_minutes(20 * MINUTES_PER_DAY + 9 * 60)
            .expect("advances");
        let day = sim.now().day_index();
        let of = |sim: &Sim| -> Vec<(PermanentId, civ_agents::tallies::Tallies)> {
            let homes = &sim.people().households;
            homes
                .iter()
                .map(|(_, h)| (h.id, h.tallies.clone()))
                .collect()
        };
        let tallies = of(&sim);
        let hours: f64 = tallies.iter().map(|(_, t)| t.hours(day)).sum();
        let people = sim.people().people.len() as f64;
        worked.push(hours / people / day as f64);
        for (h, t) in &tallies {
            assert!((2..=3).contains(&t.now.looks), "{h}: {} looks", t.now.looks);
            assert_eq!(t.problem(), None);
        }
        let mut loaded = saved_and_loaded(&mut sim, content());
        assert_eq!(of(&loaded), tallies);
        // And it goes on as if it had not been saved.
        for s in [&mut sim, &mut loaded] {
            s.advance_minutes(6 * MINUTES_PER_DAY).expect("advances");
        }
        assert_eq!(of(&loaded), of(&sim));
        assert_ne!(of(&sim), tallies);
    }
    // Two pictures of the same life: hours of work a person a day.
    println!("work, hours a person a day: {worked:?}");
    assert!(worked.iter().all(|h| (0.5..12.0).contains(h)), "{worked:?}");
}
