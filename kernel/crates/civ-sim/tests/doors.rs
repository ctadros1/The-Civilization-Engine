//! The doors to metal (slice B30; `docs/briefs/breadth-first-slices.md`): what a household must have
//! to try at something made of what is made, whose turn it is among all it could try at, and how
//! far its own work then brings it from pots toward iron.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::build::pots_wanted;
use civ_agents::history::Cause;
use civ_agents::knowledge::{Pace, find_ease, mean_find_h};
use civ_agents::params::{Answers, GoodUse, Hazard};
use civ_agents::person::{Household, KnowSource, KnownPatch};
use civ_agents::population::{cell_centre, cell_of, stores_now};
use civ_agents::tallies::{Look, Tallies};
use civ_content::ContentRegistry;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{PermanentId, Rng64, SimTime};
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
        // And holds a little charcoal: who can burn it and has none may burn a first lot to see what
        // it is good for (slice B05), and burning it is one of the old works.
        let charcoal = good(&sim, "charcoal");
        for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
            h.stores[charcoal] = 0.5;
        }
        // Each home has made a pot or two lately, as most do in a year: which season they would do
        // it in is not what is asked.
        let (day, pots) = (sim.now().day_index(), activity(variant, "make_pots"));
        for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
            h.tallies.worked(day, pots as u16, 2.0);
        }
        sim.advance_minutes(90 * MINUTES_PER_DAY).expect("advances");
        let (day, burn) = (sim.now().day_index(), activity(variant, "burn_charcoal"));
        for (_, h) in sim.people().households.iter() {
            let burned = h.tallies.hours_at(day, burn as u16);
            assert_eq!(burned, 0.0, "nobody has been at the old work");
        }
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

/// Minutes from home a pit of clay may lie and be dug (`max_walk_minutes` of the core's digging),
/// and how far the walk from the hearth is read before a founding's first day.
const DIG_MIN: f64 = 60.0;
const FAR_MIN: f64 = 180.0;

/// The homes with anyone in them.
fn homes(sim: &Sim) -> Vec<&Household> {
    let all = sim.people().households.iter().map(|(_, h)| h);
    all.filter(|h| !h.members.is_empty()).collect()
}

/// Whether anybody of home `h` knows technique `t`.
fn known_at(sim: &Sim, h: &Household, t: usize) -> bool {
    let people = sim.people();
    let knows = |&m: &PermanentId| people.person(m).is_some_and(|p| p.knows(t));
    h.members.iter().any(knows)
}

/// Whether home `h` has done, as day `day` counts it, any work that technique `t` is tried at.
fn has_done(sim: &Sim, h: &Household, t: usize, day: i64) -> bool {
    let at = &sim.rules().catalog.techniques[t].tried_in;
    at.iter().any(|&a| h.tallies.hours_at(day, a as u16) > 0.0)
}

/// The techniques home `h` could be curious about on day `day`: those it could come on that are
/// tried at work it has done, as `population/trying.rs` has it.
fn curious_about(sim: &Sim, h: &Household, day: i64) -> Vec<usize> {
    let (people, rules) = (sim.people(), sim.rules());
    let Some(who) = h.members.iter().find_map(|&m| people.person(m)) else {
        return Vec::new();
    };
    let stores = stores_now(h, sim.now(), &rules.people, &rules.catalog.goods);
    let could = |t: usize| {
        people.could_try(
            (sim.land(), &rules.land, sim.map()),
            &rules.catalog,
            who,
            t,
            &stores,
        )
    };
    (0..rules.catalog.techniques.len())
        .filter(|&t| has_done(sim, h, t, day) && could(t))
        .collect()
}

/// Minutes' walk from `from` to the nearest clay that shows at the surface, if a walk of `within`
/// minutes reaches any.
fn walk_to_clay(sim: &Sim, from: (f32, f32), within: f64) -> Option<f64> {
    let (map, land, clay) = (sim.map(), sim.land(), good(sim, "clay"));
    let cell_m = f64::from(map.cell_size_m);
    // Where each lies and how far it spreads, metres: one smaller than a cell takes up its cell.
    let showing: Vec<(f64, f64, f64)> = land
        .deposits
        .iter()
        .map(|d| (d, d.body))
        .filter(|(d, b)| usize::from(b.good) == clay && b.exposed && d.left_kg() > 0.0)
        .map(|(_, b)| {
            let (x, y) = (b.at_cm.0 as f64 / 100.0, b.at_cm.1 as f64 / 100.0);
            (x, y, (f64::from(b.radius_cm) / 100.0).max(cell_m))
        })
        .collect();
    let limit_s = (within * 60.0) as f32;
    let field = sim
        .nav()
        .travel_field(&map.elevation, cell_of(map, from), limit_s, &|c| {
            land.wear.factor(c)
        });
    let on_clay = |cell: usize| {
        let (x, y) = cell_centre(map, cell);
        let (x, y) = (f64::from(x), f64::from(y));
        showing.iter().any(|s| (x - s.0).hypot(y - s.1) <= s.2)
    };
    // The field gives its cells nearest first.
    let nearest = field.iter().find(|&(cell, _)| on_clay(cell));
    nearest.map(|(_, s)| f64::from(s) / 60.0)
}

/// The shortest walk, in minutes, from any home to clay that shows, if one could dig there.
fn clay_near_a_home(sim: &Sim) -> Option<f64> {
    let homes = homes(sim);
    let walks = homes
        .iter()
        .filter_map(|h| walk_to_clay(sim, h.home, DIG_MIN));
    walks.min_by(f64::total_cmp)
}

/// Prints where clay lies about a founding before a day is lived; whether any that shows is near
/// enough to a home to be dug.
fn clay_about(sim: &Sim, seed: u64) -> bool {
    let clay = good(sim, "clay");
    let bodies = sim.land().deposits.iter().map(|d| d.body);
    let shows: Vec<bool> = bodies
        .filter(|b| usize::from(b.good) == clay)
        .map(|b| b.exposed)
        .collect();
    let (all, showing) = (shows.len(), shows.iter().filter(|s| **s).count());
    let settlement = sim.land().settlements.first().expect("a settlement");
    let hearth = walk_to_clay(sim, settlement.hearth_m, FAR_MIN);
    let home = clay_near_a_home(sim);
    println!(
        "seed {seed}, before a day is lived: {all} bodies of clay on the map, {showing} showing; \
         minutes to the nearest that shows: {hearth:.0?} from the hearth (none within {FAR_MIN}: \
         None), {home:.0?} from the nearest home (none within {DIG_MIN}: None)"
    );
    home.is_some()
}

/// The first word of the key of a session's draws, as `population/trying.rs` has it. A day lived by
/// household keeps no receipt of why its people did what they did, so the reading below draws again
/// what each session was for. Were the kernel's draw to change, the sessions "off the list" would
/// be most of them.
const PURPOSE_TRY: u64 = 0x7472_7969_6e67;

/// What a home might be curious about on the day to come, and whether it has made pots lately and
/// nobody there knows firing.
struct Open {
    list: Vec<usize>,
    potters: bool,
}

/// Someone on the eve of a day: their hours toward each technique, and their home if whatever
/// session they hold that day is drawn for curiosity's sake.
struct Eve {
    who: PermanentId,
    hours: Vec<(u16, f64)>,
    curious: Option<PermanentId>,
}

/// Everyone, and each home somebody curious lives in, as the day to come finds them.
fn the_eve(sim: &Sim) -> (Vec<Eve>, BTreeMap<PermanentId, Open>) {
    let (people, rules) = (sim.people(), sim.rules());
    let share = rules.people.knowledge.trying.curious_share;
    let firing = technique(sim, "firing");
    let day = sim.now().day_index() + 1;
    let mut open = BTreeMap::new();
    let mut everyone = Vec::new();
    for (_, p) in people.people.iter() {
        let mut draw = Rng64::from_key(&[
            sim.meta().seed,
            PURPOSE_TRY,
            p.id.get(),
            p.tried.map_or(u64::MAX, |t| t.minutes() as u64),
            day.div_euclid(7) as u64,
        ]);
        let curious = draw.chance(share).then_some(p.household);
        if let Some(h) = curious.and_then(|h| people.household(h)) {
            open.entry(h.id).or_insert_with(|| Open {
                list: curious_about(sim, h, day),
                potters: has_done(sim, h, firing, day) && !known_at(sim, h, firing),
            });
        }
        everyone.push(Eve {
            who: p.id,
            hours: people.trying.of(p.id).collect(),
            curious,
        });
    }
    (everyone, open)
}

/// Sessions of trying held so far in a life.
#[derive(Clone, Copy, Debug, Default)]
struct Sessions {
    all: u32,
    at_firing: u32,
    /// Those for curiosity's sake, and of them those at firing and those at nothing their home was
    /// curious about the evening before, by which the reading is checked.
    curious: u32,
    curious_at_firing: u32,
    off_the_list: u32,
    /// Those for curiosity's sake in homes that made pots lately and do not know firing, of them
    /// those whose home could come on firing at all (it has or can fetch clay and wood) and those
    /// at firing, and the sum of the share one thing has of each one's list.
    potters: u32,
    potters_could: u32,
    potters_at_firing: u32,
    potters_shares: f64,
}

impl Sessions {
    /// Counts the sessions held since `then`, when everyone was as `eve` has them.
    fn count(&mut self, sim: &Sim, then: SimTime, eve: &(Vec<Eve>, BTreeMap<PermanentId, Open>)) {
        let people = sim.people();
        let firing = technique(sim, "firing");
        for e in &eve.0 {
            if people.person(e.who).is_none_or(|p| p.tried <= Some(then)) {
                continue;
            }
            let had = |t: u16| e.hours.iter().find(|x| x.0 == t).map_or(0.0, |x| x.1);
            // A session is an hour at one thing. A whole day's other work counts for a few minutes
            // toward each it could find; a session at what cannot come off is counted toward none.
            let at = people
                .trying
                .of(e.who)
                .find(|&(t, h)| h - had(t) > 0.5)
                .map(|x| usize::from(x.0));
            let at_firing = u32::from(at == Some(firing));
            self.all += 1;
            self.at_firing += at_firing;
            // Whoever has nothing to be curious about turns to a trouble instead.
            let open = e.curious.and_then(|h| eve.1.get(&h));
            let Some(open) = open.filter(|o| !o.list.is_empty()) else {
                continue;
            };
            self.curious += 1;
            self.curious_at_firing += at_firing;
            self.off_the_list += u32::from(at.is_none_or(|t| !open.list.contains(&t)));
            if open.potters {
                self.potters += 1;
                self.potters_could += u32::from(open.list.contains(&firing));
                self.potters_at_firing += at_firing;
                self.potters_shares += 1.0 / open.list.len() as f64;
            }
        }
    }
}

/// What a founding had to do with clay, over its yearly looks.
#[derive(Clone, Copy, Debug, Default)]
struct Clay {
    /// Some that shows lay near enough to a home to be dug, at a look or before the first day.
    near: bool,
    /// The day the first body was found.
    first: Option<i64>,
    /// Looks at which a body was known, and at which some home wanted a pot or an oven.
    known: u32,
    wanted: u32,
}

/// What came of one founding.
struct Life {
    seed: u64,
    /// The day it is read from, by the world's calendar as every day here.
    start: i64,
    /// The day one of them first held a tool forged of iron, and the days lived.
    forged: Option<i64>,
    days: i64,
    /// By step of [`STEPS`]: the day somebody first knew it, and everyone's hours at it by then, or
    /// in all where nobody came to.
    found: [Option<i64>; STEPS.len()],
    hours: [f64; STEPS.len()],
    clay: Clay,
    sessions: Sessions,
    /// Homes where somebody knew firing a year after the first did, and all the homes there were.
    a_year_after_firing: Option<(usize, usize)>,
}

/// Prints how a founding stands at the end of year `year`, and what stands between it and firing.
fn a_year(sim: &Sim, year: i64, life: &mut Life) {
    let (people, land, rules, now) = (sim.people(), sim.land(), sim.rules(), sim.now());
    let (goods, day) = (&rules.catalog.goods, now.day_index());
    let [clay, pot, firing] = [
        good(sim, "clay"),
        good(sim, "pot"),
        technique(sim, "firing"),
    ];
    let homes = homes(sim);
    let count = |is: &dyn Fn(&Household) -> bool| homes.iter().filter(|h| is(h)).count();
    let seed = life.seed;

    let ages = people.people.iter().map(|(_, p)| p.age_years(now));
    let may_try = ages.filter(|a| (12.0..=75.0).contains(a)).count();
    let died = |cause: Cause| {
        let of = people.records.values().filter_map(|r| r.died);
        of.filter(|&(at, c)| c == cause && at.day_index() > day - DAYS_PER_YEAR)
            .count()
    };
    let deaths = Cause::ALL.map(|c| (c.label(), died(c)));
    println!(
        "seed {seed}, year {year}: {} people, {may_try} of an age to try; {} homes; died this \
         year: {deaths:?}",
        people.people.len(),
        homes.len()
    );

    // Food on the floor is what makes a pot worth having ([`pots_wanted`]); an oven is wanted from
    // the day somebody weighs building one until one stands.
    let store = goods[pot].store.as_ref().expect("a pot keeps food");
    let horizon = rules.people.build.store_horizon_days;
    let food_on_floor = |h: &Household| {
        let keeps_kg = store.keeps_kg;
        let stores = stores_now(h, now, &rules.people, goods);
        let keeping = h.keeping.with_stores(&stores, goods);
        pots_wanted(&stores, goods, &keeping, h.sheltered, keeps_kg, horizon).0 > 0.0
    };
    let (roofs, pots) = (count(&|h| h.sheltered), count(&food_on_floor));
    let ovens = people.ovens.waiting.len();
    let (_, standing) = people.ovens_now(&rules.catalog);
    let kg = |stores: &[f64], g: usize| stores.get(g).copied().unwrap_or(0.0);
    let held = |g: usize| homes.iter().fold(0.0_f64, |all, h| all + kg(&h.stores, g));
    println!(
        "  {roofs} homes under a roof, {pots} with food on the floor a pot would keep, {ovens} \
         wanting an oven; held: {:.0} kg of clay, {:.1} pots, {standing} ovens",
        held(clay),
        held(pot)
    );

    let of_clay = land.deposits.iter().filter(|d| {
        let mut places = land.settlements.iter();
        let mut known = || places.any(|s| people.knows_deposit(s.id, d.id));
        usize::from(d.body.good) == clay && d.left_kg() > 0.0 && known()
    });
    let known: Vec<PermanentId> = of_clay.map(|d| d.id).collect();
    let finds = people.deposits_known.iter();
    let first = finds
        .filter(|k| known.contains(&k.deposit))
        .map(|k| k.at.day_index())
        .min();
    let near = clay_near_a_home(sim);
    let c = &mut life.clay;
    c.near |= near.is_some();
    c.first = c.first.or(first);
    c.known += u32::from(!known.is_empty());
    c.wanted += u32::from(pots > 0 || ovens > 0);
    println!(
        "  {} bodies of clay known, the first since day {:?}; minutes from a home to the nearest \
         that shows: {near:.0?}",
        known.len(),
        life.clay.first
    );

    let steps = STEPS.map(|name| (name, technique(sim, name)));
    let works = steps.map(|(name, t)| (name, count(&|h| has_done(sim, h, t, day))));
    let knowing = steps.map(|(name, t)| (name, count(&|h| known_at(sim, h, t))));
    println!("  homes that did a work each step is tried at (firing's is making pots): {works:?}");
    println!("  homes where somebody knows each step: {knowing:?}");

    let lists = homes.iter().map(|h| curious_about(sim, h, day));
    let shares: Vec<f64> = lists
        .filter(|l| l.contains(&firing))
        .map(|l| 1.0 / l.len() as f64)
        .collect();
    let share = shares.iter().fold(0.0_f64, |all, s| all + s) / shares.len().max(1) as f64;
    println!(
        "  {} homes curious about firing among other things, {share:.3} of their curiosity each; \
         sessions of trying so far: {:?}",
        shares.len(),
        life.sessions
    );
}

/// A founding of 120 at the greatest pace, nobody shown or given anything, until one of them first
/// holds a tool forged of iron or [`YEARS`] are out. Printed are where clay lies before a day is
/// lived, the day of each find, how things stand each year ([`a_year`]) and the hours tried at each
/// step. Reading changes nothing they do.
fn to_a_forged_tool(variant: &ContentRegistry, seed: u64) -> Life {
    let mut sim = world(variant, seed, 120);
    let steps = STEPS.map(|name| technique(&sim, name));
    let tools = ["iron_axe", "iron_hoe", "iron_sickle"].map(|name| good(&sim, name));
    let mut life = Life {
        seed,
        start: 0,
        forged: None,
        days: 0,
        found: [None; STEPS.len()],
        hours: [0.0; STEPS.len()],
        clay: Clay::default(),
        sessions: Sessions::default(),
        a_year_after_firing: None,
    };
    life.clay.near = clay_about(&sim, seed);
    sim.begin_at_pace(Pace::MOST);
    by_household(&mut sim);
    life.start = sim.now().day_index();
    while life.days < YEARS * DAYS_PER_YEAR && life.forged.is_none() {
        let (then, eve) = (sim.now(), the_eve(&sim));
        sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
        life.days += 1;
        life.sessions.count(&sim, then, &eve);
        let day = sim.now().day_index();
        for (k, &t) in steps.iter().enumerate() {
            if life.found[k].is_some() {
                continue;
            }
            life.hours[k] = toward(&sim, STEPS[k]);
            if sim.people().people.iter().any(|(_, p)| p.knows(t)) {
                life.found[k] = Some(day);
                println!("seed {seed}, day {day}: {}", STEPS[k]);
            }
        }
        if life.found[0] == Some(day - DAYS_PER_YEAR) {
            let homes = homes(&sim);
            let know = homes.iter().filter(|h| known_at(&sim, h, steps[0])).count();
            life.a_year_after_firing = Some((know, homes.len()));
        }
        let held = |stores: &[f64], g: usize| stores.get(g).is_some_and(|&n| n > 0.0);
        let mut homes = sim.people().households.iter();
        if homes.any(|(_, h)| tools.iter().any(|&g| held(&h.stores, g))) {
            life.forged = Some(day);
        }
        if life.days % DAYS_PER_YEAR == 0 {
            a_year(&sim, life.days / DAYS_PER_YEAR, &mut life);
        }
    }
    let hours = STEPS.map(|name| (name, toward(&sim, name)));
    let (people, forged) = (sim.people().people.len(), life.forged);
    println!("seed {seed}: a tool on day {forged:?}, {people} people; hours at each: {hours:.0?}");
    life
}

/// The steps of [`STEPS`] that stand on one another from pots to a forged tool.
const CHAIN: [usize; 4] = [0, 1, 3, 4];

/// The chance that finds which take `means` hours of trying on average, one after another, have all
/// come in `hours` hours: each hour a draw, as the kernel's is, reckoned by tenths.
fn all_found(means: &[f64], hours: f64) -> f64 {
    let mut at: Vec<f64> = vec![0.0; means.len() + 1];
    at[0] = 1.0;
    for _ in 0..(hours * 10.0) as u64 {
        for k in (0..means.len()).rev() {
            let found = at[k] * (1.0 - (-0.1 / means[k]).exp());
            at[k] -= found;
            at[k + 1] += found;
        }
    }
    at[means.len()]
}

/// The hours a year a founding gave the step it was at, from pots to forging or its end.
fn hours_in_hand(life: &Life) -> f64 {
    let mut hours = 0.0;
    for k in CHAIN {
        hours += life.hours[k];
        if life.found[k].is_none() {
            break;
        }
    }
    let days = life.found[CHAIN[3]].map_or(life.days, |day| day - life.start);
    hours * DAYS_PER_YEAR as f64 / days.max(1) as f64
}

/// Prints how `lives` are judged, by rules written down before any of this was read (30 December).
/// B judges a rule that would send people to look for clay, which is not built.
fn judge(lives: &[Life]) {
    println!("A. Is it the clay? (Written for seed 7.)");
    for life in lives {
        let (seed, c) = (life.seed, &life.clay);
        let known_long = c
            .first
            .is_some_and(|d| life.start + life.days - d >= DAYS_PER_YEAR);
        let verdict = if !c.near {
            "the ground is the reason: no clay shows within an hour's walk of a home; no rule \
             changes for it"
        } else if known_long && life.hours[0] <= 0.0 {
            "not the clay: a body was known for a year or more and no hour went to firing; look at \
             roofs, stored food and the walk to the pit"
        } else if c.known == 0 && c.wanted >= 3 {
            "that nobody may look for clay is a candidate: none was ever known, some shows within \
             an hour's walk, and pots or ovens were wanted"
        } else if life.hours[0] > 0.0 {
            "nothing to ask: firing was tried at"
        } else {
            "none of the three"
        };
        println!(
            "  seed {seed}: {verdict} ({c:?}, {:.0} hours at firing in {} days)",
            life.hours[0], life.days
        );
    }

    println!("C. Does a home that makes pots give firing its turn?");
    let sum =
        |of: &dyn Fn(&Sessions) -> f64| lives.iter().fold(0.0_f64, |n, l| n + of(&l.sessions));
    let held = sum(&|s| f64::from(s.potters));
    let share = sum(&|s| f64::from(s.potters_at_firing)) / held.max(1.0);
    let turn = sum(&|s| s.potters_shares) / held.max(1.0);
    let verdict = if held < 50.0 {
        "too few to say"
    } else if share < 0.5 * turn {
        "under half its turn: look for a fault in `curious_about` or `could`"
    } else if share > 1.5 * turn {
        "over one and a half times its turn, which the rule did not foresee"
    } else {
        "yes, as it is written"
    };
    println!(
        "  {verdict} ({held} sessions for curiosity in homes that made pots and did not know \
         firing; {share:.3} of them at firing, whose turn is {turn:.3}; {} were in homes that could \
         come on it; of all {} for curiosity, {} were off the list)",
        sum(&|s| f64::from(s.potters_could)),
        sum(&|s| f64::from(s.curious)),
        sum(&|s| f64::from(s.off_the_list))
    );

    println!("D. Is it that a craft stays in the family, once firing is found?");
    for life in lives {
        let seed = life.seed;
        match (life.found[0], life.a_year_after_firing) {
            (None, _) => println!("  seed {seed}: not read, as nobody found firing"),
            (Some(day), None) => {
                println!("  seed {seed}: not read, as its days ended within a year of day {day}");
            }
            (Some(_), Some((know, all))) => {
                let verdict = if 4 * know < all { "yes" } else { "no" };
                println!(
                    "  seed {seed}: {verdict}: a year on, {know} of {all} homes knew firing and so \
                     could try at charcoal"
                );
            }
        }
    }

    println!("E. Is what came of it what its hours would bring?");
    let known = content();
    let ease = find_ease(known.people.params.knowledge.find_scale, Pace::MOST);
    let means = CHAIN.map(|k| {
        let id = format!("core:technique/{}", STEPS[k]);
        let t = known.catalog.technique_index(&id).expect("a step");
        mean_find_h(known.catalog.techniques[t].e50_h, ease)
    });
    // The chance of each number of them coming through, each founding by its own hours.
    let mut ways: Vec<f64> = vec![1.0];
    for life in lives {
        let h = hours_in_hand(life);
        let p = all_found(&means, h * YEARS as f64);
        println!(
            "  seed {}: {h:.0} hours a year at the step in hand, so {:.0} % to come through in \
             {YEARS} years; a tool on day {:?}",
            life.seed,
            100.0 * p,
            life.forged
        );
        let mut next: Vec<f64> = vec![0.0; ways.len() + 1];
        for (n, w) in ways.iter().enumerate() {
            next[n] += w * (1.0 - p);
            next[n + 1] += w * p;
        }
        ways = next;
    }
    let came = lives.iter().filter(|l| l.forged.is_some()).count();
    let so_few: f64 = ways[..=came].iter().sum();
    let so_many: f64 = ways[came..].iter().sum();
    let verdict = if so_few.min(so_many) < 0.05 {
        "suspect a fault"
    } else {
        "ordinary: neither a fault nor a proof"
    };
    println!(
        "  {verdict} ({came} of {} came through: {:.0} % that so few would, {:.0} % that so many)",
        lives.len(),
        100.0 * so_few,
        100.0 * so_many
    );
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
    let came = SEEDS.map(|seed| to_a_forged_tool(content(), seed).forged);
    assert!(came.iter().all(Option::is_some), "{came:?} of {SEEDS:?}");
}

/// The same three lives read and judged, with nothing asked of metal: how far each founding comes
/// and what stands in its way.
#[test]
#[ignore = "a reading, three lives of up to ten years: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored doors::the_way_to_metal_year --nocapture"]
fn the_way_to_metal_year_by_year() {
    judge(&SEEDS.map(|seed| to_a_forged_tool(content(), seed)));
}

/// Where clay lies about the same three foundings, without living a day: enough to say of any
/// whether the ground is what keeps it from pots.
#[test]
#[ignore = "a reading of three new worlds: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored doors::where_clay_lies --nocapture"]
fn where_clay_lies_about_the_foundings() {
    for seed in SEEDS {
        clay_about(&world(content(), seed, 120), seed);
    }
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
    let came = SEEDS.map(|seed| to_a_forged_tool(&variant, seed).forged);
    assert!(came.iter().all(Option::is_none), "{came:?} of {SEEDS:?}");
}

/// Without the second: each craft of fire is tried only at the works it was before.
#[test]
#[ignore = "three lives of ten years: cargo test --profile simcheck -p civ-sim --test scenes -- --ignored doors::at_the_greatest_pace --nocapture"]
fn at_the_greatest_pace_no_tool_is_forged_by_trying_at_the_old_works() {
    let variant = as_before(content(), &TRIED_BEFORE.map(|x| x.0));
    let came = SEEDS.map(|seed| to_a_forged_tool(&variant, seed).forged);
    assert!(came.iter().all(Option::is_none), "{came:?} of {SEEDS:?}");
}
