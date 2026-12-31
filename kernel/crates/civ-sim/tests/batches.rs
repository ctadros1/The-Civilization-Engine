//! Batches that run unattended: a charcoal burn (M10a slice DP; ADR-0033 §2).
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};
use std::{path::Path, sync::OnceLock};

const DAY: i64 = 1440;

fn content() -> &'static ContentRegistry {
    static C: OnceLock<ContentRegistry> = OnceLock::new();
    C.get_or_init(|| {
        civ_content::load(
            &civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("root"),
        )
        .registry
        .expect("content")
    })
}

fn village(seed: u64) -> Sim {
    villages(seed, &[])
}

fn villages(seed: u64, neighbours: &[u32]) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Charwood".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: neighbours.to_vec(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

fn same(a: &Sim, b: &Sim) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

fn reloaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "burn").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    same(sim, &loaded);
    loaded
}

/// The household's stores as they stand now, and its batches.
fn stores(sim: &Sim, hh: PermanentId) -> (Vec<f64>, Vec<civ_agents::person::Batch>) {
    let x = sim.people().household(hh).expect("a household");
    let rules = sim.rules();
    (
        civ_agents::population::stores_now(x, sim.now(), &rules.people, &rules.catalog.goods),
        x.batches.clone(),
    )
}

#[test]
fn a_burn_takes_its_wood_when_stacked_and_gives_its_charcoal_when_opened_after_its_days() {
    let mut sim = village(3);
    let catalog = &sim.rules().catalog;
    let index = |list: Vec<&str>, id: &str| list.iter().position(|&x| x == id).expect(id);
    let act = index(
        catalog.activities.iter().map(|a| a.id.as_str()).collect(),
        "core:activity/burn_charcoal",
    );
    let goods: Vec<&str> = catalog.goods.iter().map(|g| g.id.as_str()).collect();
    let (wood, charcoal) = (
        index(goods.clone(), "core:good/firewood"),
        index(goods, "core:good/charcoal"),
    );
    let days = catalog.recipes[catalog.activities[act].recipe.expect("a recipe")].elapsed_days;
    // An adult of some household, with wood at home.
    let now = sim.now();
    let (hh, who) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let adult = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, adult))
        })
        .expect("a household with an adult");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[wood] += 400.0;
        }
    }
    let (before, none) = stores(&sim, hh);
    assert!(none.is_empty());
    // Stacking a mound takes its wood, five kilograms a kilogram of charcoal, and gives nothing yet.
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 240));
    let (after, batches) = stores(&sim, hh);
    assert_eq!(batches.len(), 1, "one burn under way");
    let burn = batches[0].clone();
    assert!(burn.units > 0.0);
    assert_eq!(burn.ends_day, now.day_index() + days.ceil() as i64);
    assert!(
        (before[wood] - after[wood] - 5.0 * burn.units).abs() < 1e-6,
        "{} - {} for {} units",
        before[wood],
        after[wood],
        burn.units
    );
    assert_eq!(
        after[charcoal], before[charcoal],
        "nothing until it is opened"
    );
    // While it burns another session does nothing: no second mound, no wood taken.
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 240));
    let (again, still) = stores(&sim, hh);
    assert_eq!(still, batches);
    assert_eq!(again[wood], after[wood]);
    // It is saved as it is and the world goes on the same.
    let mut sim = reloaded(&mut sim);
    assert_eq!(stores(&sim, hh).1, batches);
    // Once its days are past, a session opens it: its charcoal, exactly, and a new mound.
    sim.advance_minutes(days.ceil() as i64 * DAY)
        .expect("advances");
    let (waiting, _) = stores(&sim, hh);
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 240));
    let (opened, next) = stores(&sim, hh);
    assert!(
        (opened[charcoal] - waiting[charcoal] - burn.units).abs() < 1e-9,
        "{} then {}, a burn of {}",
        waiting[charcoal],
        opened[charcoal],
        burn.units
    );
    assert!(next.iter().all(|b| b.ends_day > burn.ends_day));
}

#[test]
fn a_coking_heap_takes_its_coal_and_gives_its_coke_after_its_days() {
    // M10a slice DT, fourth part: coal is baked to coke in a batch as wood is charred.
    let mut sim = village(3);
    let catalog = &sim.rules().catalog;
    let index = |list: Vec<&str>, id: &str| list.iter().position(|&x| x == id).expect(id);
    let act = index(
        catalog.activities.iter().map(|a| a.id.as_str()).collect(),
        "core:activity/coke_coal",
    );
    let goods: Vec<&str> = catalog.goods.iter().map(|g| g.id.as_str()).collect();
    let (coal, coke) = (
        index(goods.clone(), "core:good/coal"),
        index(goods, "core:good/coke"),
    );
    let days = catalog.recipes[catalog.activities[act].recipe.expect("a recipe")].elapsed_days;
    let now = sim.now();
    let (hh, who) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let adult = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, adult))
        })
        .expect("a household with an adult");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == hh {
            x.stores[coal] += 400.0;
        }
    }
    let (before, _) = stores(&sim, hh);
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 240));
    let (after, batches) = stores(&sim, hh);
    assert_eq!(batches.len(), 1, "one heap under way");
    let heap = batches[0].clone();
    assert!(heap.units > 0.0);
    assert!(
        (before[coal] - after[coal] - 1.6 * heap.units).abs() < 1e-6,
        "1.6 kg of coal a kilogram of coke"
    );
    assert_eq!(after[coke], before[coke], "nothing until it is drawn");
    sim.advance_minutes(days.ceil() as i64 * DAY)
        .expect("advances");
    let (waiting, _) = stores(&sim, hh);
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 240));
    let (drawn, _) = stores(&sim, hh);
    assert!(
        (drawn[coke] - waiting[coke] - heap.units).abs() < 1e-9,
        "its coke: {} then {}, a heap of {}",
        waiting[coke],
        drawn[coke],
        heap.units
    );
}

/// A good by its last name.
fn good(id: &str) -> usize {
    let id = format!("core:good/{id}");
    content().catalog.good_index(&id).expect("a good")
}

/// Two smelts, eight units of bloom one and three the other: the first burnt out today, the second
/// still burning.
fn smelts(sim: &Sim) -> Vec<civ_agents::person::Batch> {
    let bloom = good("iron_bloom");
    let recipes = &content().catalog.recipes;
    let smelt = recipes
        .iter()
        .position(|r| r.outputs.iter().any(|o| o.0 == bloom) && r.elapsed_days > 0.0)
        .expect("a smelt");
    let today = sim.now().day_index();
    [(8.0, today), (3.0, today + 1)]
        .map(|(units, ends_day)| civ_agents::person::Batch {
            recipe: smelt,
            units,
            quality: 1.0,
            ends_day,
        })
        .to_vec()
}

/// Puts [`smelts`] and .418 of a dynamo in household `hh`'s name.
fn two_smelts(sim: &mut Sim, hh: PermanentId) {
    let fires = smelts(sim);
    let x = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, x)| x)
        .find(|x| x.id == hh)
        .expect("a household");
    x.batches = fires;
    x.stores[good("dynamo")] = 0.418;
}

fn homes(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    let all = sim.people().households.iter();
    all.filter(|(_, h)| !h.members.is_empty())
        .filter_map(|(_, h)| Some((h.id, h.settlement?)))
        .collect()
}

/// What of `g` all hold, and what is booked of it as made and as left behind.
fn booked(sim: &Sim, g: usize) -> [f64; 3] {
    use civ_agents::person::Flow;
    let flows = sim.people().flows();
    [
        sim.people().goods_held().get(g).copied().unwrap_or(0.0),
        flows.get(Flow::Made, g),
        flows.get(Flow::Abandoned, g),
    ]
}

fn rose(was: [f64; 3], is: [f64; 3], by: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (is[i] - was[i] - by[i]).abs() < 1e-9,
            "held, made, left behind: {was:?} then {is:?}, not {by:?} more"
        );
    }
}

/// The trial of slice B08: a household with a part-built dynamo and iron in the fire moved, and
/// what it had begun was nowhere. The dynamo goes with it; so does what its fires have made, and
/// what one still burning would have made is left behind, booked.
#[test]
fn what_a_household_has_begun_goes_with_it_when_it_moves() {
    let mut sim = villages(3, &[30]);
    let list = homes(&sim);
    let (from, at) = list[0];
    let to = list.iter().find(|h| h.1 != at).expect("another place").1;
    let one = sim.people().household(from).expect("it").members[0];
    two_smelts(&mut sim, from);
    let (bloom, dynamo) = (good("iron_bloom"), good("dynamo"));
    let was = (booked(&sim, bloom), booked(&sim, dynamo));
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, from, to));
    let new = sim.people().person(one).expect("them").household;
    assert_ne!(new, from);
    let (held, fires) = stores(&sim, new);
    assert!(fires.is_empty(), "no fire goes along");
    assert_eq!((held[bloom], held[dynamo]), (8.0, 0.418));
    rose(was.0, booked(&sim, bloom), [8.0, 11.0, 3.0]);
    rose(was.1, booked(&sim, dynamo), [0.0, 0.0, 0.0]);
}

/// Taken in by neighbours, a household's fires burn on in theirs; by people of another place, it
/// brings what they have made.
#[test]
fn a_household_taken_in_brings_what_it_has_begun() {
    for far in [false, true] {
        let mut sim = villages(3, &[30]);
        let list = homes(&sim);
        let (from, at) = list[0];
        let mut others = list.iter().filter(|h| h.0 != from);
        let to = others.find(|h| (h.1 != at) == far).expect("others").0;
        two_smelts(&mut sim, from);
        let (bloom, dynamo) = (good("iron_bloom"), good("dynamo"));
        let was = booked(&sim, bloom);
        let had = stores(&sim, to).0[dynamo];
        sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, from, to));
        let (held, fires) = stores(&sim, to);
        assert!((held[dynamo] - had - 0.418).abs() < 1e-9);
        let (left, more) = if far {
            (0, [8.0, 11.0, 3.0])
        } else {
            (2, [0.0; 3])
        };
        assert_eq!(fires.len(), left, "far {far}");
        rose(was, booked(&sim, bloom), more);
    }
}

/// With nobody of its own left to take it in, a household's fires are booked as the rest it held
/// is: what they have made is gone with it, and what one still burning would have made is left.
#[test]
fn the_fires_of_a_household_that_dies_out_are_booked() {
    use civ_agents::person::Flow;
    let mut sim = village(3);
    let bloom = good("iron_bloom");
    let last = homes(&sim).last().expect("a household").0;
    let members = |sim: &Sim, h| sim.people().household(h).map(|x| x.members.clone());
    for (h, _) in homes(&sim) {
        if h != last {
            for p in members(&sim, h).unwrap_or_default() {
                sim.die_for_tests(p);
            }
        }
    }
    two_smelts(&mut sim, last);
    let was = booked(&sim, bloom);
    let gone = sim.people().flows().get(Flow::Departed, bloom);
    let (held, flows) = (sim.people().goods_held(), sim.people().flows());
    for p in members(&sim, last).expect("the last") {
        sim.die_for_tests(p);
    }
    let pop = sim.people();
    assert!(pop.household(last).is_none());
    rose(was, booked(&sim, bloom), [-was[0], 11.0, 3.0]);
    let gone = pop.flows().get(Flow::Departed, bloom) - gone;
    assert!((gone - 8.0 - was[0]).abs() < 1e-9, "{gone}");
    let gaps = civ_agents::population::unaccounted(
        held.len(),
        (&held, &flows),
        (&pop.goods_held(), &pop.flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
}

/// A workshop that closes: its fires burn on for its owners who live by it, owners who live
/// elsewhere are brought what they have made, and with no owner left that is left behind.
#[test]
fn the_fires_of_a_workshop_that_closes_are_its_owners() {
    use civ_agents::firm::{BookKind, Exit};
    use civ_agents::person::Flow;
    let bloom = good("iron_bloom");
    for case in ["by it", "elsewhere", "gone"] {
        let mut sim = villages(3, &[30]);
        let list = homes(&sim);
        let (maker, at) = list[0];
        let who = sim.people().household(maker).expect("it").members[0];
        let firm = sim
            .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, maker, who, bloom))
            .expect("a works");
        let owner = match case {
            "by it" => maker,
            "elsewhere" => list.iter().find(|h| h.1 != at).expect("others").0,
            _ => PermanentId::from_raw(u64::MAX >> 1).expect("nobody"),
        };
        let fires = smelts(&sim);
        let pop = sim.people_mut_for_tests();
        let f = pop.firms.iter_mut().find(|f| f.id == firm).expect("firm");
        f.owner = owner;
        f.batches = fires;
        let was = booked(&sim, bloom);
        let gone = sim.people().flows().get(Flow::Departed, bloom);
        sim.with_ctx_for_tests(|pop, ctx| pop.close_firm_for_tests(ctx, firm, Exit::Idle));
        let f = sim.people().firm(firm).expect("its record");
        assert!(f.batches.is_empty(), "{case}");
        let entered = f.books.entries.iter();
        let made: f32 = entered
            .filter(|e| e.kind == BookKind::Made && usize::from(e.good) == bloom)
            .map(|e| e.amount)
            .sum();
        let gone = sim.people().flows().get(Flow::Departed, bloom) - gone;
        let (left, more, lost) = match case {
            "by it" => (2, [0.0; 3], 0.0),
            "elsewhere" => (0, [8.0, 11.0, 3.0], 0.0),
            _ => (0, [0.0, 11.0, 3.0], 8.0),
        };
        if case != "gone" {
            let (held, fires) = stores(&sim, owner);
            assert_eq!(fires.len(), left, "{case}");
            assert!(
                (held[bloom] - more[0]).abs() < 1e-9,
                "{case}: {}",
                held[bloom]
            );
        }
        rose(was, booked(&sim, bloom), more);
        assert!((gone - lost).abs() < 1e-9, "{case}: {gone} gone");
        assert_eq!(f64::from(made), more[0] + lost, "{case}: its books");
    }
}
