//! The doors to metal (slice B30; `docs/briefs/breadth-first-slices.md`): what a household must have
//! to try at something made of what is made, whose turn it is among all it could try at, and how
//! far its own work then brings it from pots toward iron.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::knowledge::{Pace, mean_find_h};
use civ_agents::params::{Answers, GoodUse, Hazard};
use civ_agents::person::{KnowSource, KnownPatch};
use civ_agents::tallies::{Look, Tallies};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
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

fn world(content: &ContentRegistry, seed: u64, band_size: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Doors".to_owned(),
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

fn technique(sim: &Sim, name: &str) -> usize {
    let id = format!("core:technique/{name}");
    sim.rules().catalog.technique_index(&id).expect(name)
}

fn good(sim: &Sim, name: &str) -> usize {
    let id = format!("core:good/{name}");
    let goods = &sim.rules().catalog.goods;
    goods.iter().position(|g| g.id == id).expect(name)
}

/// The first household by id of the world, and one of its members.
fn someone(sim: &Sim) -> (PermanentId, PermanentId) {
    let homes = sim.people().households.iter().map(|(_, h)| h);
    let h = homes.min_by_key(|h| h.id).expect("a household");
    (h.id, h.members[0])
}

/// The crafts of fire that stand on one another, which no founder brings.
const FIRE: [&str; 5] = [
    "firing",
    "lime_burning",
    "charcoal_burning",
    "bloomery",
    "forging",
];

/// Of the crafts of fire, `who` knows `these` and nobody else of household `home` any.
fn know(sim: &mut Sim, home: PermanentId, who: PermanentId, these: &[&str]) {
    let fire = FIRE.map(|t| technique(sim, t));
    let these: Vec<usize> = these.iter().map(|t| technique(sim, t)).collect();
    let now = sim.now();
    let members = sim
        .people()
        .household(home)
        .expect("a home")
        .members
        .clone();
    let people = &mut sim.people_mut_for_tests().people;
    for (_, p) in people.iter_mut().filter(|(_, p)| members.contains(&p.id)) {
        p.knows
            .retain(|k| !fire.contains(&usize::from(k.technique)));
        if p.id == who {
            for &t in &these {
                assert!(p.come_to_know(t, KnowSource::Founder, now));
            }
        }
    }
}

/// Whether `who` could come on technique `name` by trying, with nothing at home but `held`.
fn could_try(sim: &Sim, who: PermanentId, name: &str, held: &[(&str, f64)]) -> bool {
    let (people, rules) = (sim.people(), sim.rules());
    let mut stores = vec![0.0; rules.catalog.goods.len()];
    for &(g, kg) in held {
        stores[good(sim, g)] = kg;
    }
    people.could_try(
        (sim.land(), &rules.land, sim.map()),
        &rules.catalog,
        people.person(who).expect("alive"),
        technique(sim, name),
        &stores,
    )
}

/// Gives household `home` a place where each of `goods`, raw things of the ground, was gathered.
fn have_gathered(sim: &mut Sim, home: PermanentId, goods: &[&str]) {
    let goods: Vec<usize> = goods.iter().map(|g| good(sim, g)).collect();
    let resources = &sim.rules().land.resources;
    let bears: Vec<usize> = goods
        .iter()
        .map(|&g| resources.iter().position(|r| r.good == g).expect("raw"))
        .collect();
    let today = sim.now().day_index();
    let homes = &mut sim.people_mut_for_tests().households;
    let (_, h) = homes.iter_mut().find(|(_, h)| h.id == home).expect("home");
    for r in bears {
        h.known.push(KnownPatch {
            resource: r as u16,
            patch: 0,
            rate: 5.0,
            hours: 10.0,
            seen_day: today,
        });
    }
}

#[test]
fn what_is_made_is_tried_with_by_those_who_know_how_it_is_made() {
    let mut sim = world(content(), 5, 40);
    let (home, who) = someone(&sim);
    have_gathered(&mut sim, home, &["firewood", "iron_ore"]);
    // Nobody has charcoal before there is iron: they who burn it could make a handful to try with,
    // and they who do not could not, unless some came to them.
    know(&mut sim, home, who, &["firing"]);
    assert!(could_try(&sim, who, "charcoal_burning", &[]));
    assert!(!could_try(&sim, who, "bloomery", &[]));
    assert!(could_try(&sim, who, "bloomery", &[("charcoal", 1.0)]));
    know(&mut sim, home, who, &["firing", "charcoal_burning"]);
    assert!(could_try(&sim, who, "bloomery", &[]));
    // Nor has anyone a bloom before it can be forged: it is made of ore and that charcoal.
    know(
        &mut sim,
        home,
        who,
        &["firing", "charcoal_burning", "bloomery"],
    );
    assert!(could_try(&sim, who, "forging", &[]));
    know(&mut sim, home, who, &["firing", "bloomery"]);
    assert!(!could_try(&sim, who, "forging", &[]));
    // Asked of any of them, not of who knows it alone.
    know(
        &mut sim,
        home,
        who,
        &["firing", "charcoal_burning", "bloomery"],
    );
    let members = &sim.people().household(home).expect("a home").members;
    assert!(members.iter().all(|&m| could_try(&sim, m, "forging", &[])));
}

#[test]
fn what_is_fired_in_a_kiln_is_tried_with_only_where_a_whole_one_stands() {
    let mut sim = world(content(), 5, 40);
    let (home, who) = someone(&sim);
    have_gathered(&mut sim, home, &["firewood"]);
    let with = |sim: &Sim, more: (&str, f64)| {
        // Clay lies in bodies its settlement may not have found, so they have some.
        could_try(sim, who, "settling", &[("clay", 50.0), more])
    };
    // Settling sewage is tried with bricks: clay, wood, a kiln and someone who fires them.
    know(&mut sim, home, who, &["firing"]);
    assert!(with(&sim, ("brick", 10.0)));
    assert!(!with(&sim, ("kiln", 0.0)));
    assert!(!with(&sim, ("kiln", 0.5)));
    assert!(with(&sim, ("kiln", 1.0)));
    know(&mut sim, home, who, &["lime_burning"]);
    assert!(with(&sim, ("brick", 10.0)));
    assert!(!with(&sim, ("kiln", 1.0)));
}

/// The core's content where only the techniques of `found` can be found, each with nothing at hand
/// and nothing known, at what work it is given and for what trouble; where nothing ever is, and
/// only sessions of trying count toward it.
fn found_only(found: Vec<(&str, Vec<&str>, Answers)>) -> ContentRegistry {
    let mut variant = content().clone();
    let work = |id: &str| {
        let id = format!("core:activity/{id}");
        let all = &content().catalog.activities;
        all.iter().position(|a| a.id == id).expect("a work")
    };
    for d in &mut variant.catalog.techniques {
        d.answers_spoilage = Vec::new();
        d.answers = Answers::default();
        d.tried_in = Vec::new();
        d.e50_h = 1e15;
    }
    for (name, at, answers) in found {
        let id = format!("core:technique/{name}");
        let t = variant.catalog.technique_index(&id).expect(name);
        let d = &mut variant.catalog.techniques[t];
        (d.tried_in, d.answers) = (at.into_iter().map(work).collect(), answers);
        (d.requires, d.needs, d.needs_known) = (Vec::new(), Vec::new(), Vec::new());
    }
    variant
}

/// A world of `variant` where whoever may try does, near enough every day, a share `curious` of
/// the times for its own sake; every household's tallies are as `lived` leaves them. The hours
/// given to each of `names` in 40 days, which lie in the season the tallies are of.
fn tried<const N: usize>(
    variant: &ContentRegistry,
    curious: f64,
    names: [&str; N],
    lived: &dyn Fn(&mut Tallies, i64),
) -> [f64; N] {
    let mut sim = world(variant, 5, 60);
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    (k.experiment_share, k.trying.curious_share) = (0.0, curious);
    k.trying.blind_share = 0.0;
    (k.try_gap_days, k.trying.hard_gap_days) = (1.0, 1.0);
    (k.w_try, k.trying.w_least) = (20.0, 20.0);
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
    sim.advance_to_midnight().expect("advances");
    let day = sim.now().day_index();
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        h.tallies = Tallies::default();
        lived(&mut h.tallies, day);
    }
    sim.advance_minutes(40 * MINUTES_PER_DAY).expect("advances");
    let hours: [f64; N] = names.map(|name| {
        let t = technique(&sim, name);
        let all = sim.people().trying.all();
        all.filter(|x| usize::from(x.0) == t).map(|x| x.1).sum()
    });
    println!("hours at {names:?}: {hours:.0?}");
    hours
}

#[test]
fn curiosity_gives_a_rare_work_its_turn_as_often_as_an_everyday_one() {
    let names = ["rotary_quern", "firing", "jointed_frame"];
    let variant = found_only(vec![
        (names[0], vec!["grind_grain"], Answers::default()),
        (names[1], vec!["make_pots"], Answers::default()),
        (names[2], vec!["strike_coin"], Answers::default()),
    ]);
    let index = |id: &str| {
        let all = &variant.catalog.activities;
        all.iter().position(|a| a.id == id).expect(id) as u16
    };
    let (grinding, pots) = (
        index("core:activity/grind_grain"),
        index("core:activity/make_pots"),
    );
    // Twenty-five hours of grinding to each of pots, as in a season of a farming household, and so
    // many that what they do meanwhile changes little; nobody strikes coin.
    let [quern, firing, coining] = tried(&variant, 1.0, names, &|tallies, day| {
        tallies.worked(day, grinding, 50_000.0);
        tallies.worked(day, pots, 2_000.0);
    });
    let both = quern + firing;
    assert!(both > 200.0, "{both} hours");
    assert!((0.4..0.6).contains(&(firing / both)), "{firing} of {both}");
    assert_eq!(coining, 0.0, "nobody does that work");
}

#[test]
fn every_trouble_is_tried_at_the_oftener_the_harder_it_presses() {
    let eases = |hazard| Answers {
        hazards: vec![hazard],
        ..Answers::default()
    };
    // Illness has two answers and hunger one.
    let names = ["settling", "variolation", "drying"];
    let variant = found_only(vec![
        (names[0], Vec::new(), eases(Hazard::Illness)),
        (names[1], Vec::new(), eases(Hazard::Illness)),
        (names[2], Vec::new(), eases(Hazard::Hunger)),
    ]);
    // Illness presses as hard as anything can, hunger a third as hard: three sessions in four and
    // one in four, however many ways out of each there are.
    let t = &variant.people.params.knowledge.trying;
    let hungry = (t.least_share + (t.hard_share - t.least_share) / 3.0) as f32;
    let look = Look {
        ill: 0.8,
        hungry,
        ..Look::default()
    };
    let [settling, variolation, drying] = tried(&variant, 0.0, names, &|tallies, day| {
        (0..1_000).for_each(|_| tallies.looked(day, &look));
    });
    let all = settling + variolation + drying;
    assert!(all > 300.0, "{all} hours");
    assert!((0.18..0.33).contains(&(drying / all)), "{drying} of {all}");
    for one in [settling, variolation] {
        assert!((0.28..0.47).contains(&(one / all)), "{one} of {all}");
    }
}

/// The steps from pots to iron, copper beside them.
const STEPS: [&str; 5] = [
    "firing",
    "charcoal_burning",
    "copper_smelting",
    "bloomery",
    "forging",
];

/// The works each of them but firing was tried at before slice B30.
const TRIED_BEFORE: [(&str, &[&str]); 4] = [
    (
        "charcoal_burning",
        &["burn_lime", "fire_bricks", "smelt_copper"],
    ),
    ("copper_smelting", &["burn_lime", "fire_bricks"]),
    ("bloomery", &["burn_charcoal", "smelt_copper"]),
    ("forging", &["smelt_iron"]),
];

fn activity(content: &ContentRegistry, name: &str) -> usize {
    let id = format!("core:activity/{name}");
    let all = &content.catalog.activities;
    all.iter().position(|a| a.id == id).expect(name)
}

/// `content` with each technique of `names` tried only where it was before slice B30; the bloomery
/// answered no want then.
fn as_before(content: &ContentRegistry, names: &[&str]) -> ContentRegistry {
    let mut variant = content.clone();
    for (name, works) in TRIED_BEFORE.iter().filter(|x| names.contains(&x.0)) {
        let id = format!("core:technique/{name}");
        let t = variant.catalog.technique_index(&id).expect(name);
        let works = works.iter().map(|w| activity(content, w)).collect();
        let d = &mut variant.catalog.techniques[t];
        d.tried_in = works;
        if *name == "bloomery" {
            d.answers.goods = Vec::new();
        }
    }
    variant
}

/// Everyone's hours that could have found technique `name`.
fn toward(sim: &Sim, name: &str) -> f64 {
    let t = technique(sim, name);
    let all = sim.people().trying.all();
    // Added to nought, as the sum of no hours at all prints as "-0".
    all.filter(|x| usize::from(x.0) == t)
        .fold(0.0, |hours, x| hours + x.1)
}

/// The world's one settlement lives by household from the next midnight on.
fn by_household(sim: &mut Sim) {
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
    sim.advance_to_midnight().expect("advances");
}

#[test]
fn people_who_fire_kilns_and_burn_charcoal_try_at_iron_within_a_season_without_copper() {
    // Nothing leads to copper, as where none lies.
    let mut open = content().clone();
    let copper = "core:technique/copper_smelting";
    let t = open.catalog.technique_index(copper).expect(copper);
    let copper = &mut open.catalog.techniques[t];
    (copper.tried_in, copper.answers) = (Vec::new(), Answers::default());
    let shut = as_before(&open, &["bloomery"]);
    let a_season = |variant: &ContentRegistry| {
        let mut sim = world(variant, 5, 60);
        // Sessions alone are counted: everyday work finds iron only where there is charcoal.
        let rules = sim.rules_mut_for_tests().expect("rules");
        rules.people.knowledge.experiment_share = 0.0;
        by_household(&mut sim);
        let homes: Vec<(PermanentId, PermanentId)> = sim
            .people()
            .households
            .iter()
            .filter_map(|(_, h)| Some((h.id, *h.members.first()?)))
            .collect();
        for &(home, who) in &homes {
            know(&mut sim, home, who, &["firing", "charcoal_burning"]);
            have_gathered(&mut sim, home, &["firewood", "iron_ore"]);
        }
        // Each home has made a pot or two lately, as most do in a year: which season they would do
        // it in is not what is asked.
        let (day, pots) = (sim.now().day_index(), activity(variant, "make_pots"));
        for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
            h.tallies.worked(day, pots as u16, 2.0);
        }
        sim.advance_minutes(90 * MINUTES_PER_DAY).expect("advances");
        let hours = STEPS.map(|name| (name, toward(&sim, name)));
        let homes = homes.len();
        println!("{homes} homes, a season's hours at each: {hours:.1?}");
        assert_eq!(toward(&sim, "copper_smelting"), 0.0);
        toward(&sim, "bloomery")
    };
    let (with, without) = (a_season(&open), a_season(&shut));
    assert!(with > 0.0, "nobody tried at iron");
    assert_eq!(without, 0.0, "at the old works alone nobody does");
}

/// One step of the way to metal on its own: `name`, found where somebody of each home knows
/// `known`, `raw` has been gathered and `work` done lately.
struct Step {
    name: &'static str,
    known: &'static [&'static str],
    raw: &'static [&'static str],
    work: &'static str,
}

/// The worlds a step is taken in, and whether each is lived by household or in full.
const STEP_LIVES: [(u64, bool); 3] = [(5, true), (6, true), (7, false)];

/// Days a founding of 60 is given to find a step on its own. A tuning value (NUDGE) by this sum.
/// At the greatest pace a find takes 120 hours of trying on average for charcoal and 48 for
/// forging, by their `e50_h` and the content's `find_scale`. Where whoever may try does every day,
/// for curiosity alone, 60 people gave it 1,760 hours in 40 days
/// (`curiosity_gives_a_rare_work_its_turn_as_often_as_an_everyday_one`, 25 December), 44 a day.
/// A fifth of that leaves 520 hours in 60 days, of which charcoal is missed by exp(-520 / 120),
/// 1.3 % of the time, and so by one of three foundings under 4 % of it, and forging hardly ever. A
/// day lived in full was not measured, and is given the same.
const STEP_DAYS: i64 = 60;

/// `content` where nothing but technique `name` is tried at, so that all trying is at it: what a
/// scene of one step asks is whether its door opens, not whose turn it is.
fn alone(content: &ContentRegistry, name: &str) -> ContentRegistry {
    let mut variant = content.clone();
    let id = format!("core:technique/{name}");
    let t = variant.catalog.technique_index(&id).expect(name);
    for (i, d) in variant.catalog.techniques.iter_mut().enumerate() {
        if i != t {
            d.answers_spoilage = Vec::new();
            d.answers = Answers::default();
            d.tried_in = Vec::new();
        }
    }
    variant
}

/// The days from the start of `step` until somebody finds it, if any does in [`STEP_DAYS`], in a
/// world of `variant` where whoever may try does, near enough every day, and the hours given to it.
fn take(
    variant: &ContentRegistry,
    (seed, by_home): (u64, bool),
    step: &Step,
) -> (Option<i64>, f64) {
    let mut sim = world(variant, seed, 60);
    sim.begin_at_pace(Pace::MOST);
    // Sessions alone are counted, for curiosity's sake alone: going without a tool, a door to
    // forging older than the works it is tried at, is not felt.
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    (k.experiment_share, k.trying.curious_share) = (0.0, 1.0);
    (k.trying.blind_share, k.trying.lack_share) = (0.0, 0.0);
    (k.try_gap_days, k.trying.hard_gap_days) = (1.0, 1.0);
    (k.w_try, k.trying.w_least) = (20.0, 20.0);
    if by_home {
        by_household(&mut sim);
    } else {
        sim.advance_to_midnight().expect("advances");
    }
    let homes: Vec<(PermanentId, PermanentId)> = sim
        .people()
        .households
        .iter()
        .filter_map(|(_, h)| Some((h.id, *h.members.first()?)))
        .collect();
    for &(home, who) in &homes {
        know(&mut sim, home, who, step.known);
        have_gathered(&mut sim, home, step.raw);
    }
    let (from, work) = (sim.now().day_index(), activity(variant, step.work));
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        h.tallies.worked(from, work as u16, 2.0);
    }
    let t = technique(&sim, step.name);
    let mut found = None;
    for day in 1..=STEP_DAYS {
        sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
        if sim.people().people.iter().any(|(_, p)| p.knows(t)) {
            found = Some(day);
            break;
        }
    }
    let hours = toward(&sim, step.name);
    let ease = sim.people().find_ease(&sim.rules().people.knowledge);
    let mean = mean_find_h(sim.rules().catalog.techniques[t].e50_h, ease);
    println!(
        "seed {seed}, by household {by_home}, {} homes: {} found after {found:?} days and \
         {hours:.0} hours, where a find takes {mean:.0} on average",
        homes.len(),
        step.name
    );
    (found, hours)
}

/// That `step` is found in each of [`STEP_LIVES`], and with only the works it was tried at before
/// slice B30 is never even tried at.
fn opens(step: &Step) {
    let open = alone(content(), step.name);
    let shut = as_before(&open, &[step.name]);
    for life in STEP_LIVES {
        let (found, hours) = take(&open, life, step);
        assert!(found.is_some(), "{} not found in {hours} hours", step.name);
        let without = take(&shut, life, step);
        assert_eq!(without, (None, 0.0), "at the old works nobody does");
    }
}

/// Firing leaves a home with somebody who knows it, the wood it was fired with and the pots they
/// were at, and neither a kiln nor any work that wants one.
#[test]
fn who_finds_firing_at_their_pots_comes_on_charcoal_there_or_at_bringing_wood_home() {
    opens(&Step {
        name: "charcoal_burning",
        known: &["firing"],
        raw: &["firewood"],
        work: "make_pots",
    });
}

/// The bloomery leaves a home with somebody who knows it and what it stands on, and wood and ore to
/// be had, but no bloom, since one is good for nothing yet. They have made a hoe of stone and wood
/// lately, as farming homes do when theirs wears out: how many do in a year is not asked here.
#[test]
fn who_finds_the_bloomery_comes_on_forging_at_making_their_tools_with_no_bloom_at_home() {
    opens(&Step {
        name: "forging",
        known: &["firing", "charcoal_burning", "bloomery"],
        raw: &["firewood", "iron_ore"],
        work: "make_hoe",
    });
}

/// Years a founding is given to come from its pots to a forged tool. A tuning value of these
/// scenes, set by a sum that was wrong. The four finds, firing, charcoal, the bloomery and forging,
/// take some 650 hours of trying on average at the greatest pace (240, 120, 240 and 48), one after
/// another. The sum gave a tenth of all the trying of 120 people, some 280 hours a year, to the
/// step they are at. What was measured on 25 December, in the one world of the three that tried at
/// one step throughout, is 41 hours a year at firing: only curiosity leads there, shared with all
/// else a home is curious about, and the villages shrank to 87, 46 and 64 people. At 41 hours a
/// year ten years bring some 28 % of foundings through all four, and all three of [`SEEDS`] about
/// 2 % of the time. So the scene that asks it of all three is red, and is so for want of hours with
/// every rule working as it is written; it is left red, neither eased nor given more years, until
/// the hours are there. That the doors to charcoal, the bloomery and forging stand open is proved a
/// step at a time above.
const YEARS: i64 = 10;

/// A founding of 120 at the greatest pace, nobody shown or given anything: the day one of them first
/// holds a tool forged of iron, or `None` if none does in [`YEARS`]. The day of each find, and the
/// hours tried at each step, are printed.
fn to_a_forged_tool(variant: &ContentRegistry, seed: u64) -> Option<i64> {
    let mut sim = world(variant, seed, 120);
    let steps = STEPS.map(|name| technique(&sim, name));
    let tools = ["iron_axe", "iron_hoe", "iron_sickle"].map(|name| good(&sim, name));
    sim.begin_at_pace(Pace::MOST);
    by_household(&mut sim);
    let mut first: [Option<i64>; STEPS.len()] = [None; STEPS.len()];
    let mut forged = None;
    for _ in 0..(YEARS * 365 / 10) {
        sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
        let day = sim.now().day_index();
        for (k, &t) in steps.iter().enumerate() {
            let known = || sim.people().people.iter().any(|(_, p)| p.knows(t));
            if first[k].is_none() && known() {
                first[k] = Some(day);
                println!("seed {seed}, day {day}: {}", STEPS[k]);
            }
        }
        let mut homes = sim.people().households.iter();
        let held = |stores: &[f64], g: usize| stores.get(g).is_some_and(|&n| n > 0.0);
        if homes.any(|(_, h)| tools.iter().any(|&g| held(&h.stores, g))) {
            forged = Some(day);
            break;
        }
    }
    let hours = STEPS.map(|name| (name, toward(&sim, name)));
    let people = sim.people().people.len();
    println!("seed {seed}: a tool on day {forged:?}, {people} people; hours at each: {hours:.0?}");
    forged
}

/// The worlds the scenes below are lived in.
const SEEDS: [u64; 3] = [5, 6, 7];

/// The three parts of slice B30 together. That it takes the third, whose turn it is, no scene can
/// show, as it is a rule of the kernel and has no switch: put the two files as they were before it,
/// run this scene, which should then fail, and put them back.
///
/// ```text
/// git checkout 007c9db4 -- kernel/crates/civ-agents/src/population/trying.rs \
///     kernel/crates/civ-agents/src/knowledge.rs
/// git checkout HEAD -- kernel/crates/civ-agents/src
/// ```
///
/// It is red, for want of hours and not of a rule ([`YEARS`]). While it is, the two scenes below
/// with a part taken out prove nothing: no tool is forged with the parts in either.
#[test]
#[ignore = "three lives of up to ten years: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored doors::at_the_greatest_pace --nocapture"]
fn at_the_greatest_pace_a_settlement_comes_from_pots_to_a_forged_tool() {
    let came = SEEDS.map(|seed| to_a_forged_tool(content(), seed));
    assert!(came.iter().all(Option::is_some), "{came:?} of {SEEDS:?}");
}

/// Without the first part: charcoal and blooms are made things like a pot, of which nobody thinks
/// they could make a handful to try with, so only who has some already could try.
#[test]
#[ignore = "three lives of ten years: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored doors::at_the_greatest_pace --nocapture"]
fn at_the_greatest_pace_no_tool_is_forged_where_a_handful_will_not_do() {
    let mut variant = content().clone();
    for id in ["core:good/charcoal", "core:good/iron_bloom"] {
        let goods = &mut variant.catalog.goods;
        let g = goods.iter_mut().find(|g| g.id == id).expect(id);
        g.purpose = GoodUse::Store;
    }
    let came = SEEDS.map(|seed| to_a_forged_tool(&variant, seed));
    assert!(came.iter().all(Option::is_none), "{came:?} of {SEEDS:?}");
}

/// Without the second: each craft of fire is tried only at the works it was before.
#[test]
#[ignore = "three lives of ten years: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored doors::at_the_greatest_pace --nocapture"]
fn at_the_greatest_pace_no_tool_is_forged_by_trying_at_the_old_works() {
    let variant = as_before(content(), &TRIED_BEFORE.map(|x| x.0));
    let came = SEEDS.map(|seed| to_a_forged_tool(&variant, seed));
    assert!(came.iter().all(Option::is_none), "{came:?} of {SEEDS:?}");
}
