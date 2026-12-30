//! Machines that only make what people want to have (slice B07): one is wanted where a year of what
//! the household goes through would win back its cost, made by those who know how, and worked by
//! those who hold it, in either kind of day. And the comforts of the same slice, made and held by
//! those who know how. What a good for a want is worth at all is `wants.rs`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::person::Flow;
use civ_agents::population::stores_now;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::{NewWorld, Sim};

/// What spinning and weaving by hand take knowing.
const CRAFTS: [&str; 3] = ["cordage", "hand_spinning", "weaving"];

/// How much of a machine those hold who keep it in repair: one that stays where it was built is out
/// of use from the first hour's wear below a whole one, so they build a quarter more.
const IN_REPAIR: f64 = 1.25;

/// A machine, what making and working it takes knowing beside [`CRAFTS`], and the recipe worked
/// with it.
struct Machine {
    tool: &'static str,
    knowing: &'static [&'static str],
    work: &'static str,
}

const MACHINES: &[Machine] = &[
    Machine {
        tool: "spinning_wheel",
        knowing: &["spinning_wheel"],
        work: "spin_on_a_wheel",
    },
    Machine {
        tool: "spinning_jenny",
        knowing: &["spinning_jenny"],
        work: "spin_on_a_jenny",
    },
    Machine {
        tool: "frame_loom",
        knowing: &["frame_loom"],
        work: "weave_on_a_frame",
    },
    Machine {
        tool: "sewing_machine",
        knowing: &["tailoring", "metal_fitting", "sewing_machine"],
        work: "sew_on_a_machine",
    },
    Machine {
        tool: "printing_press",
        knowing: &[
            "papermaking",
            "bookmaking",
            "printing",
            "core:technique/reading",
            "core:technique/writing",
        ],
        work: "print_book",
    },
];

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the content loads")
    })
}

/// The content with every later recipe a fifth of the work, so that a scene is weeks and not a
/// season, and nobody making a little of what they have never had to see what it is good for.
fn quick() -> ContentRegistry {
    let mut c = content().clone();
    for r in &mut c.catalog.recipes {
        if r.id.starts_with("later:") {
            r.unit_h *= 0.2;
        }
    }
    c.people.params.knowledge.trying.curious_share = 0.0;
    c
}

/// Whatever later recipe asks for iron asks for timber, which any family can fetch and so put a
/// cost on.
fn of_timber(c: &mut ContentRegistry) {
    let (iron, timber) = (good("core:good/iron"), good("core:good/timber"));
    for r in &mut c.catalog.recipes {
        if r.id.starts_with("later:") {
            for i in r.inputs.iter_mut().filter(|i| i.0 == iron) {
                i.0 = timber;
            }
        }
    }
}

/// A band of thirty a day after it settled.
fn world(content: &ContentRegistry) -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Repaying".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [5; 16],
    )
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

fn later(name: &str) -> usize {
    good(&format!("later:good/{name}"))
}

fn recipe(name: &str) -> usize {
    let id = format!("later:recipe/{name}");
    let list = &content().catalog.recipes;
    list.iter().position(|r| r.id == id).expect("a recipe")
}

fn activity(name: &str) -> usize {
    let id = format!("later:activity/{name}");
    let list = &content().catalog.activities;
    list.iter().position(|a| a.id == id).expect("an activity")
}

/// The largest household and its grown members.
fn a_household(sim: &Sim) -> (PermanentId, Vec<PermanentId>) {
    let now = sim.now();
    let hh = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .max_by_key(|x| (x.members.len(), std::cmp::Reverse(x.id)))
        .expect("a household");
    let grown = |m: &PermanentId| {
        let p = sim.people().person(*m);
        p.is_some_and(|p| p.age_years(now) >= 20.0)
    };
    (hh.id, hh.members.iter().copied().filter(grown).collect())
}

/// Sets what household `h` holds of each good named, by index.
fn set(sim: &mut Sim, h: PermanentId, amounts: &[(usize, f64)]) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = stores_now(x, now, &params, &goods);
            x.stores.resize(goods.len(), 0.0);
            x.stores_at = now;
            for &(g, v) in amounts {
                x.stores[g] = v;
            }
        }
    }
}

/// Household `h` holds food for `days` days, all of it grain, and wood to burn.
fn feed(sim: &mut Sim, h: PermanentId, days: f64) {
    let goods = &content().catalog.goods;
    let a_day = sim.rules().people.household.daily_kcal_per_person;
    let people = sim.people().household(h).expect("them").members.len() as f64;
    let grain = good("core:good/grain");
    let mut held: Vec<(usize, f64)> = (0..goods.len())
        .filter(|&g| goods[g].kcal_per_kg > 0.0)
        .map(|g| (g, 0.0))
        .collect();
    held.push((grain, days * people * a_day / goods[grain].kcal_per_kg));
    held.push((good("core:good/firewood"), 3_000.0));
    set(sim, h, &held);
}

/// Each of `who` comes to know every technique named: a later one, unless its whole id is given.
fn teach(sim: &mut Sim, who: &[PermanentId], names: &[&str]) {
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if who.contains(&p.id) {
            for &t in names {
                let later = format!("later:technique/{t}");
                let id = if t.contains(':') { t } else { later.as_str() };
                let t = content().catalog.technique_index(id).expect("known of");
                p.learn(t, 1_000.0, p.id, 1.0, now);
            }
        }
    }
}

/// Every settlement lives by household from the next midnight on.
fn by_household(sim: &mut Sim) {
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
}

/// Lives up to `days` days, stopping at the first midnight `done` says to; whether it did.
fn live(sim: &mut Sim, days: u32, mut done: impl FnMut(&mut Sim) -> bool) -> bool {
    (0..days).any(|_| {
        sim.advance_to_midnight().expect("advances");
        done(sim)
    })
}

/// The works those of household `h` last chose.
fn worked(sim: &Sim, h: PermanentId) -> BTreeSet<usize> {
    let hh = sim.people().household(h).expect("them");
    let people = hh.members.iter().filter_map(|m| sim.people().person(*m));
    people
        .flat_map(|p| &p.receipts)
        .map(|r| usize::from(r.chosen.def))
        .collect()
}

/// Whether the largest household wants a `tool`, knowing how to make one and `knowing` beside, if
/// one took `hours` to make of timber alone, with food for `days`.
fn wanted(tool: &str, knowing: &[&str], hours: f64, days: f64) -> bool {
    let mut c = content().clone();
    let (g, timber) = (later(tool), good("core:good/timber"));
    for r in &mut c.catalog.recipes {
        if r.outputs.first().is_some_and(|o| o.0 == g) {
            r.unit_h = hours;
            r.inputs.retain(|i| i.0 == timber);
        }
    }
    of_timber(&mut c);
    let mut sim = world(&c);
    let (h, grown) = a_household(&sim);
    for m in MACHINES.iter().filter(|m| m.tool == tool) {
        teach(&mut sim, &grown, m.knowing);
    }
    teach(&mut sim, &grown, knowing);
    feed(&mut sim, h, days);
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h));
    assert!(costs[g].is_some_and(|c| c >= hours / 2.0), "no cost");
    sim.with_ctx_for_tests(|pop, ctx| pop.tools_wanted_for_tests(ctx, h))[g] > 0.0
}

#[test]
fn a_machine_is_wanted_for_what_a_year_of_what_it_makes_would_save() {
    let (spin, weave) = (&CRAFTS[..2], &CRAFTS[..]);
    // Those who spin and weave want a wheel: it spins in a third of the hours.
    assert!(wanted("spinning_wheel", weave, 40.0, 800.0));
    // Those who spin and can make nothing of yarn want none, nor those short of food, who will make
    // nothing to wear.
    assert!(!wanted("spinning_wheel", spin, 40.0, 800.0));
    assert!(!wanted("spinning_wheel", weave, 40.0, 30.0));
    // One that took more work than it would save a family in all its years is not wanted at all,
    // though each kilogram would still be spun on it in fewer hours, its wear counted.
    assert!(!wanted("spinning_wheel", weave, 6_000.0, 800.0));
    assert!(wanted("spinning_jenny", weave, 40.0, 800.0));
    assert!(!wanted("spinning_jenny", weave, 20_000.0, 800.0));
    assert!(wanted("frame_loom", weave, 40.0, 800.0));
    assert!(!wanted("frame_loom", weave, 4_000.0, 800.0));
    assert!(wanted("sewing_machine", weave, 40.0, 800.0));
    assert!(!wanted("sewing_machine", weave, 2_000.0, 800.0));
    // One home goes through four books in twenty years: it wants no press at what a press takes.
    // They twist cord, as whoever makes paper does, so that they know what a book costs them.
    let cord = &CRAFTS[..1];
    assert!(wanted("printing_press", cord, 40.0, 800.0));
    assert!(!wanted("printing_press", cord, 7_500.0, 800.0));
}

#[test]
fn a_press_is_not_wanted_for_want_of_a_price_on_its_iron() {
    // As the content has it, by those who have nowhere to get iron: what the press would cost in
    // all they cannot say, but the work of it alone is more than their books would save.
    let press = later("printing_press");
    let mut sim = world(content());
    let (h, grown) = a_household(&sim);
    teach(&mut sim, &grown, &CRAFTS);
    for m in MACHINES.iter().filter(|m| m.tool == "printing_press") {
        teach(&mut sim, &grown, m.knowing);
    }
    feed(&mut sim, h, 800.0);
    let (costs, wants) = sim.with_ctx_for_tests(|pop, ctx| {
        let costs = pop.own_costs_for_tests(ctx, h);
        (costs, pop.tools_wanted_for_tests(ctx, h))
    });
    assert_eq!(costs[press], None, "they can say what it costs");
    assert!(wants[later("book")] > 0.0, "they want no book");
    assert_eq!(wants[press], 0.0);
}

/// What it takes to make parts on a lathe, and to have a machine to make of them.
const TURNING: [&str; 4] = [
    "tailoring",
    "metal_fitting",
    "metal_turning",
    "sewing_machine",
];

#[test]
fn a_lathe_is_wanted_for_no_more_than_the_parts_it_would_turn() {
    // A home has parts to make for one sewing machine in twenty years, a few hours' saving a year.
    let sew = [&CRAFTS[..], &TURNING[..]].concat();
    assert!(!wanted("metal_lathe", &sew, 400.0, 800.0));
    // Those who have nothing to make of parts want none, however cheap.
    assert!(!wanted("metal_lathe", &TURNING[1..3], 10.0, 800.0));
}

#[test]
fn the_parts_of_a_machine_are_turned_by_those_who_hold_a_lathe() {
    let mut c = quick();
    of_timber(&mut c);
    // A sewing machine cheap enough that one home wants it: what is made for it is asked here.
    let machine = &mut c.catalog.recipes[recipe("make_sewing_machine")];
    machine.unit_h *= 0.1;
    machine.inputs = vec![(later("machine_parts"), 3.0)];
    c.people.params.knowledge.w_try = 0.0;
    c.people.params.knowledge.trying.w_least = 0.0;
    for resolved in [false, true] {
        let mut sim = world(&c);
        let (h, grown) = a_household(&sim);
        teach(&mut sim, &grown, &CRAFTS);
        teach(&mut sim, &grown, &TURNING);
        feed(&mut sim, h, 800.0);
        let (timber, lathe) = (good("core:good/timber"), later("metal_lathe"));
        set(&mut sim, h, &[(timber, 200.0), (lathe, IN_REPAIR)]);
        // They have cloth to sew: a home with none would spin and weave first.
        set(&mut sim, h, &[(later("cloth"), 20.0), (later("yarn"), 5.0)]);
        if resolved {
            by_household(&mut sim);
        }
        let at = activity("turn_parts");
        let used = live(&mut sim, 60, |sim| worked(sim, h).contains(&at));
        assert!(used, "no parts turned, by household: {resolved}");
    }
}

#[test]
fn a_family_goes_through_as_much_thread_as_it_wears_out() {
    let mut sim = world(content());
    let (h, grown) = a_household(&sim);
    let people = sim.people().household(h).expect("them").members.len() as f64;
    let a_year = |sim: &mut Sim, days: f64| {
        feed(sim, h, days);
        sim.with_ctx_for_tests(|pop, ctx| pop.uses_a_year_for_tests(ctx, h, later("yarn")))
    };
    assert_eq!(a_year(&mut sim, 800.0), 0.0, "they can make nothing of it");
    teach(&mut sim, &grown, &CRAFTS);
    // Between half and one kilogram of cloth each, a garment and a share of a blanket (research
    // 07-07 §3: half to two garments a year).
    let safe = a_year(&mut sim, 800.0);
    assert!((0.2 * people..=people).contains(&safe), "{safe} kg");
    assert_eq!(a_year(&mut sim, 30.0), 0.0, "they are short of food");
}

#[test]
fn a_family_that_weaves_makes_itself_a_wheel() {
    let wheel = later("spinning_wheel");
    for resolved in [false, true] {
        let quick = quick();
        let mut sim = world(&quick);
        let (h, grown) = a_household(&sim);
        teach(&mut sim, &grown, &CRAFTS);
        teach(&mut sim, &grown, &["spinning_wheel"]);
        feed(&mut sim, h, 800.0);
        // Its makings are at home: who fetches timber is another scene's.
        set(&mut sim, h, &[(good("core:good/timber"), 500.0)]);
        if resolved {
            by_household(&mut sim);
        }
        let has = live(&mut sim, 90, |sim| {
            let hh = sim.people().household(h).expect("them");
            hh.flows.get(Flow::Made, wheel) >= 0.9
        });
        assert!(has, "no wheel made, by household: {resolved}");
    }
}

#[test]
fn each_machine_is_worked_by_those_who_hold_it() {
    let mut quick = quick();
    // They try at nothing, so that they work by what they are taught here.
    quick.people.params.knowledge.w_try = 0.0;
    quick.people.params.knowledge.trying.w_least = 0.0;
    for m in MACHINES {
        let work = &content().catalog.recipes[recipe(m.work)];
        for resolved in [false, true] {
            let mut sim = world(&quick);
            let (h, grown) = a_household(&sim);
            teach(&mut sim, &grown, &CRAFTS);
            teach(&mut sim, &grown, m.knowing);
            feed(&mut sim, h, 800.0);
            // What it is worked on is at home, enough for many of what it makes.
            let mut held: Vec<(usize, f64)> =
                work.inputs.iter().map(|&(g, a)| (g, a * 20.0)).collect();
            held.push((later(m.tool), IN_REPAIR));
            set(&mut sim, h, &held);
            if resolved {
                by_household(&mut sim);
            }
            let at = activity(m.work);
            let used = live(&mut sim, 60, |sim| worked(sim, h).contains(&at));
            assert!(used, "{} never worked, by household: {resolved}", m.tool);
        }
    }
}

/// A comfort, what making it takes knowing, and what its makers have at home: of what it is made
/// of, and of what that is made of.
struct Comfort {
    good: &'static str,
    knowing: &'static [&'static str],
    from: &'static [(&'static str, f64)],
}

const COMFORTS: &[Comfort] = &[
    Comfort {
        good: "spectacles",
        knowing: &["glassmaking", "spectacles"],
        from: &[
            ("core:good/toolstone", 10.0),
            ("core:good/ash", 10.0),
            ("core:good/timber", 10.0),
        ],
    },
    Comfort {
        good: "book",
        knowing: &[
            "cordage",
            "papermaking",
            "bookmaking",
            "core:technique/reading",
            "core:technique/writing",
        ],
        from: &[("later:good/bast", 10.0), ("later:good/cordage", 1.0)],
    },
];

#[test]
fn a_family_that_knows_how_makes_itself_each_comfort_and_none_when_short_of_food() {
    let quick = quick();
    for c in COMFORTS {
        let g = later(c.good);
        for resolved in [false, true] {
            let made = |fed: f64, days: u32| {
                let mut sim = world(&quick);
                let (h, grown) = a_household(&sim);
                teach(&mut sim, &grown, c.knowing);
                let from: Vec<(usize, f64)> = c.from.iter().map(|&(x, n)| (good(x), n)).collect();
                set(&mut sim, h, &from);
                feed(&mut sim, h, fed);
                // There is ash in its heap too, so that it knows what ash costs.
                for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
                    if x.id == h {
                        x.midden.ash_kg = 20.0;
                    }
                }
                if resolved {
                    by_household(&mut sim);
                }
                live(&mut sim, days, |sim| {
                    if fed < 100.0 {
                        feed(sim, h, fed);
                    }
                    let hh = sim.people().household(h).expect("them");
                    hh.flows.get(Flow::Made, g) >= 0.9
                })
            };
            assert!(made(800.0, 120), "no {}, by household: {resolved}", c.good);
            assert!(!made(30.0, 40), "{}, by household: {resolved}", c.good);
        }
    }
}
