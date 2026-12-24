//! Trying at any trouble, and the pace of finding (slice B06; `docs/briefs/breadth-first-slices.md`):
//! what a session counts for, however the day is lived; what turns a household to trying; what it
//! must have to try with; and how far each step on the way to the first machine leaves people
//! able to take the next.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::knowledge::Pace;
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

/// At any pace: at ten times it, ten times the hours for an even chance give the same finds.
#[test]
fn a_day_lived_by_household_gives_every_work_of_it_its_own_draw_at_any_pace() {
    for (pace, e50_h) in [(1_000, 24.0), (10_000, 240.0)] {
        let mut variant = content().clone();
        let drying = variant
            .catalog
            .technique_index("core:technique/drying")
            .expect("drying");
        // Every work people do might find it, each hour whole: half of those trying in a day's
        // hours, at a pace of one and as the hours are authored.
        let works = variant.catalog.activities.len();
        let d = &mut variant.catalog.techniques[drying];
        d.tried_in = (0..works).collect();
        d.needs = Vec::new();
        d.answers_spoilage = Vec::new();
        d.answers = Default::default();
        d.e50_h = e50_h;
        let (mut hours, mut found) = (0.0, 0.0);
        for seed in 5..8 {
            let mut sim = world(&variant, seed, 120);
            let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
            (k.experiment_share, k.find_scale) = (1.0, 1.0);
            // By their work alone.
            (k.trying.curious_share, k.w_try, k.trying.w_least) = (0.0, 0.0, 0.0);
            sim.begin_at_pace(Pace::new(pace).expect("a pace"));
            by_household(&mut sim);
            let (before, knew) = (toward(&sim, drying), finders(&sim, drying));
            sim.advance_minutes(4 * MINUTES_PER_DAY).expect("advances");
            hours += toward(&sim, drying) - before;
            found += (finders(&sim, drying) - knew) as f64;
        }
        // Each hour's chance added up over the hours until each found it is how many find it,
        // whatever the lengths of the works.
        let expected = std::f64::consts::LN_2 * hours / 24.0;
        println!("pace {pace}: {found} found it in {hours:.0} hours, for {expected:.1}");
        assert!(expected > 40.0, "{hours} hours");
        assert!(
            (found / expected - 1.0).abs() < 0.3,
            "{found} found it in {hours} hours, for {expected}"
        );
    }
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
    (k.trying.hard_gap_days, k.trying.w_least) = (0.0, 20.0);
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
        sim.advance_minutes(20 * MINUTES_PER_DAY).expect("advances");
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
        // Which settlements live by household is the host's to say, and no save holds it.
        loaded.set_household_resolved(sim.household_resolved().clone());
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

/// The hours given to trying toward technique `t`, everyone's.
fn toward(sim: &Sim, t: usize) -> f64 {
    let all = sim.people().trying.all();
    all.filter(|x| usize::from(x.0) == t).map(|x| x.1).sum()
}

/// Every household's food is grain, to be ground before it is eaten: founders bring provisions for
/// their first year and a half, and grind little until those are gone.
fn eat_grain(sim: &mut Sim) {
    let (provisions, grain) = (
        good(sim, "core:good/provisions"),
        good(sim, "core:good/grain"),
    );
    let kcal = |g: usize| sim.rules().catalog.goods[g].kcal_per_kg;
    let each = kcal(provisions) / kcal(grain);
    let homes = &mut sim.people_mut_for_tests().households;
    for (_, h) in homes.iter_mut() {
        let kg = std::mem::take(&mut h.stores[provisions]);
        h.stores[grain] += kg * each;
    }
}

fn household_of(sim: &Sim, who: PermanentId) -> PermanentId {
    sim.people().person(who).expect("alive").household
}

/// What `who` could come upon by trying, with nothing at home.
fn could_try(sim: &Sim, who: PermanentId, t: usize) -> bool {
    let (people, rules) = (sim.people(), sim.rules());
    let stores = vec![0.0; rules.catalog.goods.len()];
    people.could_try(
        (sim.land(), &rules.land, sim.map()),
        &rules.catalog,
        people.person(who).expect("alive"),
        t,
        &stores,
    )
}

#[test]
fn grinding_every_day_is_trouble_enough_to_try_at_and_nothing_is_no_trouble() {
    // Only grinding is a trouble with an answer: the hours it takes, a small share of a
    // household's work, turn people to trying where nobody tried at it before.
    let mut variant = content().clone();
    let quern = variant
        .catalog
        .technique_index("core:technique/rotary_quern")
        .expect("a quern");
    for (t, d) in variant.catalog.techniques.iter_mut().enumerate() {
        d.answers_spoilage = Vec::new();
        d.tried_in = Vec::new();
        d.e50_h = 1e12;
        if t != quern {
            d.answers = Default::default();
        }
    }
    let grinding = variant.catalog.techniques[quern].answers.clone();
    assert!(!grinding.activities.is_empty());
    let mut held = Vec::new();
    for troubled in [true, false] {
        variant.catalog.techniques[quern].answers = if troubled {
            grinding.clone()
        } else {
            Default::default()
        };
        let mut sim = world(&variant, 5, 40);
        eat_grain(&mut sim);
        by_household(&mut sim);
        sim.advance_minutes(60 * MINUTES_PER_DAY).expect("advances");
        let day = sim.now().day_index();
        let homes = &sim.people().households;
        let shares: Vec<f64> = homes
            .iter()
            .map(|(_, h)| {
                let at = |a: &usize| h.tallies.hours_at(day, *a as u16);
                grinding.activities.iter().map(at).sum::<f64>() / h.tallies.hours(day)
            })
            .collect();
        println!("grinding's share of each household's work: {shares:.3?}");
        let grown = sim.people().people.len() as f64;
        println!(
            "tried {:.1} h of {grown} people, {:.1} h at the quern",
            sim.people().trying.hours(),
            toward(&sim, quern)
        );
        held.push(toward(&sim, quern));
        assert_eq!(sim.people().trying.hours(), toward(&sim, quern));
    }
    assert!(held[0] > 20.0, "{held:?}");
    assert_eq!(held[1], 0.0);
}

#[test]
fn some_sessions_are_for_curiosity_at_the_work_people_do_and_never_at_work_they_do_not() {
    let mut variant = content().clone();
    let index = |id: &str| variant.catalog.technique_index(id).expect(id);
    let (drying, frame) = (
        index("core:technique/drying"),
        index("core:technique/jointed_frame"),
    );
    let activity = |id: &str| {
        let all = &variant.catalog.activities;
        all.iter().position(|a| a.id == id).expect(id)
    };
    let (gathered, never) = (
        activity("core:activity/gather_wood"),
        activity("core:activity/strike_coin"),
    );
    for (t, d) in variant.catalog.techniques.iter_mut().enumerate() {
        d.answers_spoilage = Vec::new();
        d.answers = Default::default();
        d.e50_h = 1e12;
        d.needs = Vec::new();
        d.tried_in = Vec::new();
        if t == drying {
            d.tried_in = vec![gathered];
        } else if t == frame {
            d.tried_in = vec![never];
        }
    }
    let mut sim = world(&variant, 5, 40);
    // Every session what curiosity would have it.
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    k.trying.curious_share = 1.0;
    k.experiment_share = 0.0;
    by_household(&mut sim);
    sim.advance_minutes(40 * MINUTES_PER_DAY).expect("advances");
    let (work, none) = (toward(&sim, drying), toward(&sim, frame));
    println!("curious: {work} h at work done, {none} h at work never done");
    assert!(work > 10.0);
    assert_eq!(none, 0.0);
}

#[test]
fn what_a_try_needs_may_be_fetched_and_what_it_stands_on_known_between_a_household() {
    let mut sim = world(content(), 5, 60);
    by_household(&mut sim);
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    let quern = technique(&sim, "core:technique/rotary_quern");
    let forging = technique(&sim, "core:technique/forging");
    let (stone, wood) = (
        technique(&sim, "core:technique/stone_shaping"),
        technique(&sim, "core:technique/wood_shaping"),
    );
    let now = sim.now();
    let grown: Vec<PermanentId> = {
        let people = &sim.people().people;
        let grown = people.iter().filter(|(_, p)| p.age_years(now) >= 18.0);
        grown.map(|(_, p)| p.id).collect()
    };
    // Two of one household, and nobody else of it: one who shapes stone, one who shapes wood.
    let (a, b) = grown
        .iter()
        .flat_map(|&a| grown.iter().map(move |&b| (a, b)))
        .find(|&(a, b)| a < b && household_of(&sim, a) == household_of(&sim, b))
        .expect("a couple");
    // Stone and timber are nowhere in their stores, but they have walked over ground with both.
    assert!(could_try(&sim, a, quern));
    // Blooms are made, not fetched.
    assert!(!could_try(&sim, a, forging));
    let members = {
        let h = household_of(&sim, a);
        sim.people().household(h).expect("a home").members.clone()
    };
    let keep = |sim: &mut Sim, who: PermanentId, only: Option<usize>| {
        let people = &mut sim.people_mut_for_tests().people;
        for (_, p) in people.iter_mut().filter(|(_, p)| p.id == who) {
            p.knows.retain(|k| {
                ![stone, wood].contains(&(k.technique as usize))
                    || Some(k.technique as usize) == only
            });
        }
    };
    for &m in &members {
        keep(&mut sim, m, None);
    }
    assert!(!could_try(&sim, a, quern));
    {
        let people = sim.people_mut_for_tests();
        for (who, t) in [(a, stone), (b, wood)] {
            let mut of = people.people.iter_mut().filter(|(_, p)| p.id == who);
            let (_, p) = of.next().expect("alive");
            p.come_to_know(t, civ_agents::person::KnowSource::Founder, now);
        }
    }
    // Between them they know it all, and either could come on it; one alone could not.
    assert!(could_try(&sim, a, quern) && could_try(&sim, b, quern));
    keep(&mut sim, b, None);
    assert!(!could_try(&sim, a, quern));
}

#[test]
fn the_pace_is_told_in_the_chronicle_kept_by_a_save_and_changes_only_finding() {
    let pace = |thousandths| Pace::new(thousandths).expect("a pace");
    let mut sim = world(content(), 5, 40);
    assert_eq!(sim.finding_pace(), Pace::ONE);
    // Set where it is already, it is refused and nothing is told.
    assert!(sim.set_finding_pace(Pace::ONE).is_err());
    let told = |sim: &Sim| {
        let people = sim.people();
        let kind = civ_agents::influence::InfluenceKind::Pace;
        (
            people
                .chronicle
                .iter()
                .filter(|e| {
                    e.kind == civ_agents::ChronicleKind::Influence
                        && e.number == f64::from(kind.code())
                })
                .count(),
            people
                .influences
                .list
                .iter()
                .filter(|i| i.kind == kind)
                .count(),
        )
    };
    assert_eq!(told(&sim), (0, 0));
    for t in [10_000, 100, 2_500] {
        sim.set_finding_pace(pace(t)).expect("set");
    }
    // Each change is told, and one record holds them all.
    assert_eq!(told(&sim), (3, 1));
    let mut loaded = saved_and_loaded(&mut sim, content());
    assert_eq!(loaded.finding_pace(), pace(2_500));
    assert_eq!(told(&loaded), (3, 1));
    loaded.set_finding_pace(Pace::ONE).expect("set");
    assert_eq!(told(&loaded), (4, 1));

    // Two worlds alike but for the pace live alike until somebody finds something.
    let mut variant = content().clone();
    for d in &mut variant.catalog.techniques {
        d.e50_h = 1e15;
    }
    let lived = |quick: bool| {
        let mut sim = world(&variant, 5, 40);
        if quick {
            sim.begin_at_pace(Pace::MOST);
        }
        by_household(&mut sim);
        sim.advance_minutes(20 * MINUTES_PER_DAY).expect("advances");
        let homes = &sim.people().households;
        let stores: Vec<Vec<f64>> = homes.iter().map(|(_, h)| h.stores.clone()).collect();
        (stores, sim.people().trying.hours())
    };
    assert_eq!(lived(false), lived(true));
}

/// The way this slice opens, from a default founding and what each find leaves people with: from
/// grinding by hand to a quern that turns, and from the framed house and that quern to the water
/// wheel. Nobody is shown anything and nothing is given; only the chance is raised, by the pace and
/// ten times more by the content's scale, so that each step is a matter of weeks.
#[test]
fn from_grinding_by_hand_people_come_to_the_quern_the_frame_and_the_wheel() {
    let mut sim = world(content(), 5, 120);
    let steps = [
        "core:technique/rotary_quern",
        "core:technique/jointed_frame",
        "core:technique/water_wheel",
    ]
    .map(|id| technique(&sim, id));
    for t in steps {
        assert_eq!(finders(&sim, t), 0, "founders do not know it");
    }
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    k.find_scale *= 10.0;
    sim.begin_at_pace(Pace::MOST);
    by_household(&mut sim);
    let mut first: [Option<i64>; 3] = [None; 3];
    for _ in 0..(3 * 365 / 10) {
        sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
        for (k, &t) in steps.iter().enumerate() {
            if first[k].is_none() && finders(&sim, t) > 0 {
                first[k] = Some(sim.now().day_index());
                println!(
                    "day {}: {} ({:.0} h tried at it, {} people)",
                    sim.now().day_index(),
                    sim.rules().catalog.techniques[t].name,
                    toward(&sim, t),
                    sim.people().people.len()
                );
            }
        }
        if first.iter().all(Option::is_some) {
            break;
        }
    }
    let mut hours: Vec<(f64, &str)> = (0..sim.rules().catalog.techniques.len())
        .map(|t| {
            (
                toward(&sim, t),
                sim.rules().catalog.techniques[t].name.as_str(),
            )
        })
        .filter(|x| x.0 > 0.0)
        .collect();
    hours.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("tried at, hours: {hours:.0?}");
    let [quern, frame, wheel] = first.map(|d| d.unwrap_or(i64::MAX));
    assert!(quern < i64::MAX, "nobody came to the quern");
    assert!(frame < i64::MAX, "nobody came to the frame");
    // The wheel stands on both.
    assert!(wheel < i64::MAX, "nobody came to the wheel");
    assert!(wheel >= quern.max(frame));
    // Each by their own trying or work, not from outside.
    for t in steps {
        let people = &sim.people().people;
        let found = people.iter().any(|(_, p)| {
            p.know(t)
                .is_some_and(|k| k.known && k.source == civ_agents::person::KnowSource::Found)
        });
        let died = sim.people().records.len() > people.len();
        assert!(found || died, "found by someone here");
    }
}
