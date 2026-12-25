//! The doors to metal (slice B30; `docs/briefs/breadth-first-slices.md`): what a household must have
//! to try at something made of what is made, and whose turn it is among all it could try at.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::params::{Answers, Hazard};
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
