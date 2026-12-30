//! Ways that get better with a place's practice (slice B14a): what counts as practice, and where;
//! that a place which has practised a craft needs fewer hours for it, by the share its hours give
//! and no more, and only at a craft that says so; that it fades where nobody practises; that those
//! who move bring a part of it and never more than half; and that a save keeps all of it.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::better::{carried, fade_a_day, hours_share};
use civ_agents::knowledge::{KnowledgeEvent, KnowledgeEventKind};
use civ_agents::make;
use civ_agents::params::RecipeDef;
use civ_agents::person::KnowSource;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::persist::{self, SECTION_META};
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

/// One settlement of 30 people.
fn world(seed: u64) -> Sim {
    settled(seed, 512, Vec::new())
}

/// A settlement of 30 people, and one of each of `neighbours`.
fn settled(seed: u64, size_cells: u32, neighbours: Vec<u32>) -> Sim {
    let neighbours_known = !neighbours.is_empty();
    Sim::create_for_tests(
        &NewWorld {
            name: "Brickfield".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells,
            band_size: 30,
            neighbours,
            neighbours_known,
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
    let kept = &sim.people().practice;
    let hours: Vec<_> = kept.iter().map(|(&of, &minutes)| (of, minutes)).collect();
    assert_eq!(hours, [((home, technique("firing")), 960)]);
}

/// The world saved and loaded, no section of it changed by that.
fn reloaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "craft").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    alike(sim, &loaded, "as saved");
    loaded
}

/// Every section of the two is the same, but `meta`, which names the save a world came from.
fn alike(a: &Sim, b: &Sim, when: &str) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len(), "{when}");
    for (x, y) in a.iter().zip(&b).filter(|(x, _)| x.tag != SECTION_META) {
        assert!(x.bytes == y.bytes, "section `{}` differs {when}", x.tag);
    }
}

/// The units of brick `who` of household `h` fires in eight hours, with a kiln and all it asks.
fn fires(sim: &mut Sim, h: PermanentId, who: PermanentId) -> f64 {
    let act = activity("fire_bricks");
    set(
        sim,
        h,
        &[
            ("kiln", 1.0),
            ("clay", 4_000.0),
            ("firewood", 9_000.0),
            ("brick", 0.0),
        ],
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, act, 480));
    store(sim, h, "brick") / recipe(act).outputs[0].1
}

/// The hours a firing of `units` takes at the recipe's own rates.
fn hours_in(units: f64) -> f64 {
    let r = recipe(activity("fire_bricks"));
    assert!(units > 0.0 && units < r.max_units, "{units} units");
    r.session_h + units * r.unit_h
}

/// Hours of practice settlement `s` has at technique `t`.
fn level(sim: &Sim, s: PermanentId, t: u16) -> f64 {
    let rows = &sim.people().levels.rows;
    rows.get(&(s, t)).copied().unwrap_or(0.0)
}

fn practise(sim: &mut Sim, s: PermanentId, t: u16, hours: f64) {
    let rows = &mut sim.people_mut_for_tests().levels.rows;
    rows.insert((s, t), hours);
}

/// The households of settlement `s` with somebody grown, each with the first of them.
fn homes(sim: &Sim, s: PermanentId) -> Vec<(PermanentId, PermanentId)> {
    let mut out = grown(sim);
    out.retain(|&(h, _)| home_of(sim, h) == s);
    out.dedup_by_key(|x| x.0);
    out
}

/// Each of `who`, of settlement `s`, knows technique `t`, as the settlement's record says.
fn teach(sim: &mut Sim, s: PermanentId, who: &[PermanentId], t: u16) {
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut().filter(|(_, p)| who.contains(&p.id)) {
        p.come_to_know(usize::from(t), KnowSource::Found, now);
    }
    pop.knowledge.push(KnowledgeEvent {
        at: now,
        settlement: s,
        technique: t,
        person: who[0],
        kind: KnowledgeEventKind::Known(KnowSource::Found),
        elsewhere: None,
    });
}

#[test]
fn a_town_that_has_long_fired_brick_is_quicker_at_it_than_one_that_begins() {
    let mut sim = world(3);
    let firing = technique("firing");
    let home = home_of(&sim, grown(&sim)[0].0);
    let mut hours = 0.0;
    let mut before = 0;
    for day in 0..12 {
        for (h, who) in grown(&sim) {
            fires(&mut sim, h, who);
        }
        // The day's own practice changes nobody's day: it waits for midnight.
        assert_eq!(level(&sim, home, firing), hours, "on day {day}");
        sim.advance_to_midnight().expect("advances");
        // With whatever anybody fired of their own accord besides.
        let practice = sim.people().practice[&(home, firing)];
        let today = practice - std::mem::replace(&mut before, practice);
        assert!(today > 0);
        hours = hours * fade_a_day() + today as f64 / 60.0;
        assert!(
            (level(&sim, home, firing) - hours).abs() < 1e-6,
            "day {day}"
        );
        hours = level(&sim, home, firing);
    }
    // The same people with the same hands, kiln and clay in a place that has practised nothing.
    let mut begins = reloaded(&mut sim);
    begins.people_mut_for_tests().levels = Default::default();
    let better = content().catalog.techniques[usize::from(firing)].better;
    let share = hours_share(&better.expect("firing gets better"), hours);
    assert!(hours > 500.0 && share < 0.92, "{share} after {hours} hours");
    for (h, who) in homes(&sim, home) {
        let (practised, new) = (fires(&mut sim, h, who), fires(&mut begins, h, who));
        // By the share exactly: their own skill, their tools and their age count as they did.
        let took = hours_in(practised) * share;
        assert!(practised > new && (took - hours_in(new)).abs() < 1e-6 * took);
    }
}

#[test]
fn work_is_planned_in_the_hours_it_will_take() {
    let mut sim = world(3);
    let (h, who) = grown(&sim)[0];
    let home = home_of(&sim, h);
    let charring = technique("charcoal_burning");
    teach(&mut sim, home, &[who], charring);
    let charcoal = good("charcoal");
    let costs = |sim: &mut Sim| {
        let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h));
        (costs[charcoal].expect("they can burn it"), costs)
    };
    let (first, all) = costs(&mut sim);
    practise(&mut sim, home, charring, 1_000.0);
    let (then, others) = costs(&mut sim);
    // The hands' hours are fewer and the wood is as much as ever.
    let r = recipe(activity("burn_charcoal"));
    let wood = all[good("firewood")].expect("they gather wood") * r.inputs[0].1;
    let share = hours_share(
        &content().catalog.techniques[usize::from(charring)]
            .better
            .expect("it gets better"),
        1_000.0,
    );
    assert!(then < first && then > first * share, "{first} then {then}");
    let hands = (then - wood) / (first - wood);
    assert!((hands - share).abs() < 1e-6, "{hands} for {share}");
    assert_eq!(all[good("firewood")], others[good("firewood")]);
}

#[test]
fn only_a_craft_that_says_so_gets_better() {
    let mut sim = world(3);
    let (h, who) = grown(&sim)[0];
    let home = home_of(&sim, h);
    let pottery = technique("pottery");
    let pots = activity("make_pots");
    set(&mut sim, h, &[("clay", 4_000.0), ("firewood", 9_000.0)]);
    sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, pots, 480));
    assert!(sim.people().practice[&(home, pottery)] > 0, "it is counted");
    assert!(
        sim.people().levels.today.is_empty(),
        "and nothing comes of it"
    );
    sim.advance_to_midnight().expect("advances");
    let pop = sim.people();
    assert!(pop.levels.rows.is_empty());
    let share = pop.hours_share(&content().catalog, home, usize::from(pottery));
    assert_eq!(share, 1.0);
}

#[test]
fn a_craft_left_alone_fades_and_its_work_takes_longer_again() {
    let mut sim = world(3);
    let (h, who) = grown(&sim)[0];
    let home = home_of(&sim, h);
    let firing = technique("firing");
    practise(&mut sim, home, firing, 1_000.0);
    let catalog = &content().catalog;
    let share = |sim: &Sim| sim.people().hours_share(catalog, home, usize::from(firing));
    let mut then = 1_000.0;
    let mut before = share(&sim);
    for _ in 0..20 {
        sim.advance_to_midnight().expect("advances");
        then *= fade_a_day();
        assert!((level(&sim, home, firing) - then).abs() < 1e-6);
        assert!(share(&sim) > before, "the work takes longer each day");
        before = share(&sim);
    }
    // Taken up again, a day's work is more than a day's fading.
    fires(&mut sim, h, who);
    sim.advance_to_midnight().expect("advances");
    assert!(level(&sim, home, firing) > then);
}

#[test]
fn movers_bring_their_share_of_a_craft_and_never_more_than_half() {
    let mut sim = settled(3, 768, vec![30]);
    sim.advance_to_midnight().expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    // Forging: with no iron there, knowing it is all anybody does with it.
    let forging = technique("forging");
    let all = homes(&sim, a);
    assert!(all.len() >= 4, "{} households", all.len());
    practise(&mut sim, a, forging, 1_000.0);
    let kept = 1_000.0 * fade_a_day();
    let near = |x: f64, y: f64| (x - y).abs() < 1e-6;

    // Somebody who never learnt it brings nothing of it.
    let mut other = reloaded(&mut sim);
    other.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, all[0].0, b));
    other.advance_to_midnight().expect("advances");
    assert_eq!(level(&other, b, forging), 0.0);
    assert!(near(level(&other, a, forging), kept));

    // One in each of four households knows it, and one more besides, in the last if it can be: five.
    let mut who: Vec<PermanentId> = all[..4].iter().map(|x| x.1).collect();
    let mut rest = grown(&sim);
    rest.retain(|x| home_of(&sim, x.0) == a && !who.contains(&x.1));
    rest.sort_by_key(|x| x.0 != all[3].0);
    let mate = *rest.first().expect("one more");
    who.push(mate.1);
    teach(&mut sim, a, &who, forging);
    let mut brought = Vec::new();
    for moving in [1, 2, 4] {
        let mut sim = reloaded(&mut sim);
        for &(h, _) in &all[..moving] {
            sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, h, b));
        }
        let went = sim.people().levels.moved[&(a, b, forging)];
        sim.advance_to_midnight().expect("advances");
        assert!(near(level(&sim, b, forging), 1_000.0 * carried(went, 5)));
        assert!(sim.people().levels.moved.is_empty());
        if went < 5 {
            assert!(near(level(&sim, a, forging), kept), "who stay keep theirs");
        } else {
            assert_eq!(level(&sim, a, forging), 0.0, "nobody there knows it");
        }
        brought.push((went, level(&sim, b, forging)));
    }
    // Twice the movers bring twice as much, and all of them half of it.
    assert!(brought[0].0 < brought[1].0, "{brought:?}");
    assert!(brought[0].1 < brought[1].1 && brought[1].1 <= brought[2].1);
    assert!(brought.iter().all(|x| x.1 <= 500.0), "{brought:?}");
}

#[test]
fn a_world_saved_with_practice_waiting_goes_on_as_the_one_never_saved() {
    let mut sim = settled(3, 768, vec![30]);
    sim.advance_to_midnight().expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (firing, forging) = (technique("firing"), technique("forging"));
    let all = homes(&sim, a);
    let (mover, stays) = (all[0], all[1]);
    // One of them alone can forge, and goes to live at the other place this midnight.
    teach(&mut sim, a, &[mover.1], forging);
    practise(&mut sim, a, forging, 800.0);
    practise(&mut sim, b, firing, 300.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, mover.0, b));
    // And by noon another has fired brick.
    sim.advance_minutes(12 * 60).expect("to noon");
    fires(&mut sim, stays.0, stays.1);
    let levels = &sim.people().levels;
    assert_eq!(levels.today.get(&(a, firing)), Some(&480));
    assert_eq!(
        levels.lost.iter().copied().collect::<Vec<_>>(),
        [(a, forging)]
    );
    assert_eq!(levels.moved.get(&(a, b, forging)), Some(&1));
    let mut loaded = reloaded(&mut sim);
    assert_eq!(loaded.people().levels, sim.people().levels);
    for day in 1..=5 {
        sim.advance_to_midnight().expect("advances");
        loaded.advance_to_midnight().expect("advances");
        alike(&sim, &loaded, &format!("on day {day}"));
        if day == 1 {
            assert_eq!(level(&loaded, a, firing), 8.0);
            assert_eq!(level(&loaded, a, forging), 0.0, "it went with them");
            assert_eq!(level(&loaded, b, forging), 400.0, "and half of it came");
            assert!((level(&loaded, b, firing) - 300.0 * fade_a_day()).abs() < 1e-9);
        }
    }
}

#[test]
fn the_settlements_page_says_what_it_has_become_good_at() {
    use civ_sim::frames::facts::rows;
    let mut sim = world(3);
    let home = home_of(&sim, grown(&sim)[0].0);
    let told = |sim: &Sim| {
        let mut rows = rows(sim, civ_schema::wire::FactSubject::Settlement, home.get())
            .expect("the settlement's rows");
        rows.retain(|r| r.key.starts_with("craft."));
        rows
    };
    // An hour or two of practice is nothing to speak of.
    practise(&mut sim, home, technique("firing"), 2.0);
    assert!(told(&sim).is_empty());
    practise(&mut sim, home, technique("firing"), 3_000.0);
    let rows = told(&sim);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key, "craft.core:technique/firing");
    assert_eq!(rows[0].label, "Become good at: firing brick and tile");
    // Three quarters of the way to a quarter fewer.
    assert_eq!(rows[0].value, "19 % fewer hours");
    assert!(rows[0].why.contains("3000 hours"), "{}", rows[0].why);
}
