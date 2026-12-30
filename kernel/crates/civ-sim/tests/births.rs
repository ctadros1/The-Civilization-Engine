//! Sparing births (slice B13a; `docs/briefs/breadth-first-slices.md`): a craft no founder knows, by
//! which a couple who are minded to can put off another child; how it is come to; whom it changes
//! anything for and whom not; the same in either kind of day and in a world loaded; and what the
//! page says of it.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::demography::ChildPlans;
use civ_agents::params::{BirthPlans, GoodUse};
use civ_agents::person::KnowSource;
use civ_agents::tallies::{Look, Tallies};
use civ_agents::{Person, Repro, Sex};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_sim::frames::people::family_notes;
use civ_sim::{NewWorld, Sim, persist};

const SPACING: &str = "later:technique/sparing_births";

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

fn world(content: &ContentRegistry, seed: u64, band_size: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Births".to_owned(),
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

fn spacing(sim: &Sim) -> usize {
    let catalog = &sim.rules().catalog;
    catalog.technique_index(SPACING).expect(SPACING)
}

/// The world's one settlement lives by household from the next midnight on.
fn by_household(sim: &mut Sim) {
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_resolved(all);
    sim.advance_to_midnight().expect("advances");
}

/// The couples who live together, she first, of whom she is between `from` and `until` years old.
fn couples(sim: &Sim, from: f64, until: f64) -> Vec<(PermanentId, PermanentId)> {
    let (now, pop) = (sim.now(), sim.people());
    let mut all: Vec<(PermanentId, PermanentId)> = pop
        .people
        .iter()
        .map(|(_, p)| p)
        .filter(|p| p.sex == Sex::Female && (from..until).contains(&p.age_years(now)))
        .filter_map(|p| Some((p.id, pop.person(p.partner?)?)))
        .filter(|(w, m)| pop.person(*w).is_some_and(|w| w.household == m.household))
        .map(|(w, m)| (w, m.id))
        .collect();
    all.sort_unstable();
    all
}

fn children_living(sim: &Sim, (w, m): (PermanentId, PermanentId)) -> usize {
    let pop = sim.people();
    let theirs = |q: Option<PermanentId>| q == Some(w) || q == Some(m);
    let records = pop.records.values();
    records
        .filter(|r| theirs(r.mother) || theirs(r.father))
        .filter(|r| pop.person(r.id).is_some())
        .count()
}

/// Every woman can conceive, as well as any other.
fn all_open(sim: &mut Sim) {
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.sex == Sex::Female {
            (p.repro, p.nursing, p.fecundity) = (Repro::Open, None, 1.0);
        }
    }
}

/// The couple have no children: whoever they had are nobody's now.
fn childless(sim: &mut Sim, (w, m): (PermanentId, PermanentId)) {
    let theirs = |q: Option<PermanentId>| q == Some(w) || q == Some(m);
    let pop = sim.people_mut_for_tests();
    for r in pop.records.values_mut() {
        if theirs(r.mother) || theirs(r.father) {
            (r.mother, r.father) = (None, None);
        }
    }
    for (_, p) in pop.people.iter_mut() {
        if theirs(p.mother) || theirs(p.father) {
            (p.mother, p.father) = (None, None);
        }
    }
    pop.forget_kin();
}

/// `who` come to know how to put off a child.
fn teach(sim: &mut Sim, who: &[PermanentId]) {
    let (t, now) = (spacing(sim), sim.now());
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if who.contains(&p.id) {
            p.come_to_know(t, KnowSource::Found, now);
        }
    }
}

/// Every home holds `days` days of food, in grain.
fn food_for(sim: &mut Sim, days: f64) {
    let goods = &sim.rules().catalog.goods;
    let grain = goods.iter().position(|g| g.id == "core:good/grain");
    let grain = grain.expect("grain");
    let kcal_per_kg = goods[grain].kcal_per_kg;
    let food: Vec<usize> = (0..goods.len())
        .filter(|&g| goods[g].purpose == GoodUse::Food)
        .collect();
    let eaten = sim.rules().people.household.daily_kcal_per_person;
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        for &g in &food {
            h.stores[g] = 0.0;
        }
        h.stores[grain] = days * eaten * h.members.len() as f64 / kcal_per_kg;
    }
}

fn plans(sim: &Sim, woman: PermanentId) -> Option<ChildPlans> {
    let (pop, rules) = (sim.people(), sim.rules());
    pop.child_plans(sim.land(), &rules.catalog, &rules.people, sim.now(), woman)
}

/// The nights of `nights` on which each of `women` would conceive, each night lived from the state
/// the world is in now and undone.
fn conceives(sim: &mut Sim, women: &[PermanentId], nights: i64) -> Vec<Vec<i64>> {
    sim.with_ctx_for_tests(|people, ctx| {
        let mut on = vec![Vec::new(); women.len()];
        for night in 0..nights {
            people.conceptions_for_tests(ctx, night);
            for (_, p) in people.people.iter_mut() {
                if !matches!(p.repro, Repro::Pregnant { .. }) {
                    continue;
                }
                p.repro = Repro::Open;
                if let Some(k) = women.iter().position(|&w| w == p.id) {
                    on[k].push(night);
                }
            }
        }
        on
    })
}

#[test]
fn no_founder_knows_how_to_put_off_a_child() {
    let sim = world(content(), 5, 60);
    let t = spacing(&sim);
    let people = &sim.people().people;
    assert!(people.iter().all(|(_, p)| !p.knows(t)));
    // So nobody weighs it and no page speaks of it.
    for (w, _) in couples(&sim, 15.0, 50.0) {
        assert_eq!(plans(&sim, w), None);
        let notes = family_notes(&sim, sim.people().person(w).expect("alive"));
        assert!(notes.iter().all(|n| !n.contains("wait")), "{notes:?}");
    }
}

#[test]
fn those_with_children_and_little_food_conceive_less_for_knowing_how_and_the_childless_do_not() {
    const NIGHTS: i64 = 20_000;
    let mut sim = world(content(), 5, 80);
    all_open(&mut sim);
    let all = couples(&sim, 20.0, 40.0);
    let none = all[0];
    childless(&mut sim, none);
    food_for(&mut sim, 10.0);
    let women: Vec<PermanentId> = all.iter().map(|c| c.0).collect();
    // The same couples in the same state, before they know how and after; either's knowing will do.
    let before = conceives(&mut sim, &women, NIGHTS);
    let men: Vec<PermanentId> = all.iter().map(|c| c.1).collect();
    teach(&mut sim, &men);
    let thin = conceives(&mut sim, &women, NIGHTS);
    let left: Vec<ChildPlans> = women
        .iter()
        .map(|&w| plans(&sim, w).expect("they know how"))
        .collect();
    food_for(&mut sim, 2.0 * 365.0);
    let full = conceives(&mut sim, &women, NIGHTS);

    // Without a child living nothing is put off: the very nights it was before.
    assert_eq!((left[0].living, left[0].left), (0, 1.0));
    assert!(!before[0].is_empty());
    assert_eq!((&thin[0], &full[0]), (&before[0], &before[0]));
    let (mut were, mut are, mut fed, mut expected) = (0.0, 0.0, 0.0, 0.0);
    for k in (1..women.len()).filter(|&k| left[k].living >= 2) {
        let p = left[k];
        assert_eq!(p.living, children_living(&sim, all[k]));
        assert!(p.left < 0.9 && p.food_days < p.wait_days, "{p:?}");
        // On the same draws, so knowing how can only take a night away, and food gives some back.
        assert!(thin[k].iter().all(|n| full[k].contains(n)), "{p:?}");
        assert!(full[k].iter().all(|n| before[k].contains(n)), "{p:?}");
        println!(
            "{} children, {:.0} years: {} nights, {} with little food, {} with much ({:.2} left)",
            p.living,
            p.age,
            before[k].len(),
            thin[k].len(),
            full[k].len(),
            p.left
        );
        were += before[k].len() as f64;
        are += thin[k].len() as f64;
        fed += full[k].len() as f64;
        expected += before[k].len() as f64 * p.left;
    }
    assert!(were > 200.0, "{were} conceptions to go by");
    assert!((are / expected - 1.0).abs() < 0.15, "{are} for {expected}");
    assert!(are < 0.9 * were && are < fed && fed < were);
}

/// Pushed to where a couple who know how and have a child never have another, and anyone else soon
/// does, however the days are lived.
#[test]
fn the_craft_works_alike_in_either_kind_of_day() {
    for household in [false, true] {
        let mut sim = world(content(), 5, 40);
        let t = spacing(&sim);
        let rules = sim.rules_mut_for_tests().expect("rules");
        rules.catalog.techniques[t].spares_births = 1.0;
        let f = &mut rules.people.fertility;
        f.conception_per_month = 0.999_999;
        f.age_factor = vec![(15.0, 1.0), (45.0, 0.0)];
        f.hunger_halving = 1e9;
        f.plans = BirthPlans {
            children_half: 0.01,
            w_always: 1.0,
            ..BirthPlans::default()
        };
        // Nobody else comes to it meanwhile.
        let k = &mut rules.people.knowledge;
        (k.experiment_share, k.w_try, k.trying.w_least) = (0.0, 0.0, 0.0);
        if household {
            by_household(&mut sim);
        } else {
            sim.advance_to_midnight().expect("advances");
        }
        let all = couples(&sim, 18.0, 40.0);
        assert!(all.len() >= 4, "{} couples", all.len());
        // Every other couple know how; the first of them have no child.
        let (know, not): (Vec<_>, Vec<_>) = all.iter().enumerate().partition(|(k, _)| k % 2 == 0);
        let know: Vec<_> = know.into_iter().map(|x| *x.1).collect();
        let not: Vec<_> = not.into_iter().map(|x| *x.1).collect();
        childless(&mut sim, know[0]);
        let learn: Vec<PermanentId> = know.iter().map(|c| c.0).collect();
        teach(&mut sim, &learn);
        all_open(&mut sim);
        sim.advance_minutes(25 * MINUTES_PER_DAY).expect("advances");
        // Of those still together: whether she is expecting, and their children now.
        let now = |c: &(PermanentId, PermanentId)| {
            let together = couples(&sim, 15.0, 45.0).contains(c);
            let w = sim.people().person(c.0).filter(|_| together)?;
            let expecting = matches!(w.repro, Repro::Pregnant { .. });
            Some((expecting, children_living(&sim, *c)))
        };
        let (knowing, unknowing): (Vec<_>, Vec<_>) = (
            know.iter().filter_map(now).collect(),
            not.iter().filter_map(now).collect(),
        );
        println!("by household {household}: {knowing:?} knowing how, {unknowing:?} not");
        assert!(unknowing.iter().all(|x| x.0) && !unknowing.is_empty());
        for &(expecting, children) in &knowing {
            assert_eq!(expecting, children == 0, "{children} children living");
        }
        assert!(knowing.iter().any(|x| x.1 > 0));
        assert!(knowing.iter().any(|x| x.1 == 0));
    }
}

#[test]
fn a_world_loaded_puts_off_births_as_the_one_that_went_on() {
    let mut variant = content().clone();
    variant.people.params.fertility.conception_per_month = 0.9;
    let mut sim = world(&variant, 5, 60);
    all_open(&mut sim);
    let grown: Vec<PermanentId> = {
        let (now, people) = (sim.now(), &sim.people().people);
        let grown = people.iter().filter(|(_, p)| p.age_years(now) >= 18.0);
        grown.map(|(_, p)| p.id).collect()
    };
    teach(&mut sim, &grown);
    by_household(&mut sim);
    sim.advance_minutes(5 * MINUTES_PER_DAY).expect("advances");
    let weighing = |sim: &Sim| -> Vec<(PermanentId, Option<ChildPlans>)> {
        let all = couples(sim, 15.0, 50.0);
        all.iter().map(|c| (c.0, plans(sim, c.0))).collect()
    };
    let minded = weighing(&sim);
    let holds = |x: &(PermanentId, Option<ChildPlans>)| x.1.is_some_and(|p| p.left < 0.9);
    assert!(minded.iter().any(holds), "nobody holds off: {minded:?}");
    let expecting = |sim: &Sim| -> Vec<PermanentId> {
        let people = sim.people().people.iter().map(|(_, p)| p);
        let them = people.filter(|p| matches!(p.repro, Repro::Pregnant { .. }));
        them.map(|p| p.id).collect()
    };
    let already = expecting(&sim);

    let dir = tempfile::tempdir().expect("tempdir");
    let saves = commons_persist::SaveDir::create(dir.path().join("w"), civ_schema::SAVE_EXTENSION)
        .expect("dir");
    let kind = commons_persist::SaveKind::Manual;
    let saved = persist::save(&mut sim, &saves, kind, "mid").expect("saves");
    let mut loaded = persist::load(&saved.path, &variant).expect("loads");
    loaded.set_household_resolved(sim.household_resolved().clone());
    // What they weigh is not in the save: it is read off the same people and stores.
    assert_eq!(weighing(&loaded), minded);
    let mut since: usize = 0;
    for day in 1..=30 {
        sim.advance_to_midnight().expect("advances");
        loaded.advance_to_midnight().expect("advances");
        let repro = |sim: &Sim| -> Vec<(PermanentId, Repro)> {
            let people = sim.people().people.iter();
            people.map(|(_, p)| (p.id, p.repro)).collect()
        };
        assert_eq!(repro(&sim), repro(&loaded), "day {day}");
        assert_eq!(weighing(&sim), weighing(&loaded), "day {day}");
        let now = expecting(&sim);
        since = since.max(now.iter().filter(|w| !already.contains(w)).count());
    }
    // Those expecting before the save say nothing of the nights after it.
    assert!(since > 0, "nobody conceived after the save in either");
}

/// Hours people put toward it in a month when nobody knows it, for those who are curious about what
/// they do every day and for those who go hungry (slices B06 and B30).
#[test]
fn it_is_tried_at_out_of_hunger_and_out_of_curiosity_at_everyday_work() {
    for hungry in [false, true] {
        let mut sim = world(content(), 5, 60);
        let t = spacing(&sim);
        let gathering = {
            let id = "core:activity/gather_plants";
            let all = &sim.rules().catalog.activities;
            all.iter().position(|a| a.id == id).expect(id) as u16
        };
        // Anyone at all could, with nothing at home.
        {
            let (pop, rules) = (sim.people(), sim.rules());
            let bare = vec![0.0; rules.catalog.goods.len()];
            let could = |p: &Person| {
                let ground = (sim.land(), &rules.land, &**sim.map());
                pop.could_try(ground, &rules.catalog, p, t, &bare)
            };
            assert!(pop.people.iter().all(|(_, p)| could(p)));
        }
        let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
        // Sessions alone are counted, every one for the one reason.
        (k.experiment_share, k.trying.blind_share) = (0.0, 0.0);
        k.trying.curious_share = if hungry { 0.0 } else { 1.0 };
        by_household(&mut sim);
        let day = sim.now().day_index();
        let look = Look {
            hungry: if hungry { 0.6 } else { 0.0 },
            ..Look::default()
        };
        for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
            h.tallies = Tallies::default();
            h.tallies.worked(day, gathering, 20.0);
            (0..1_000).for_each(|_| h.tallies.looked(day, &look));
        }
        sim.advance_minutes(40 * MINUTES_PER_DAY).expect("advances");
        let toward: f64 = {
            let all = sim.people().trying.all();
            all.filter(|x| usize::from(x.0) == t).map(|x| x.1).sum()
        };
        let every = sim.people().trying.hours();
        println!("hungry {hungry}: {toward:.0} h toward it of {every:.0} h of trying");
        assert!(toward > 0.0, "hungry {hungry}");
    }
}

#[test]
fn the_page_says_why_a_couple_hold_off_and_nothing_of_one_who_do_not() {
    let mut sim = world(content(), 5, 80);
    all_open(&mut sim);
    let all = couples(&sim, 20.0, 40.0);
    let none = all[0];
    childless(&mut sim, none);
    food_for(&mut sim, 10.0);
    let two = |c: &&(PermanentId, PermanentId)| children_living(&sim, **c) >= 2;
    let mut many = all[1..].iter().filter(two).copied();
    let knowing = many.next().expect("a couple");
    let unknowing = many.next().expect("another");
    teach(&mut sim, &[none.0, knowing.0]);
    let note = |sim: &Sim, who: PermanentId| -> Option<String> {
        let notes = family_notes(sim, sim.people().person(who).expect("alive"));
        notes.into_iter().find(|n| n.contains("wait"))
    };
    // Both of them say it, with what they weighed.
    let said = note(&sim, knowing.0).expect("they hold off");
    println!("{said}");
    assert_eq!(note(&sim, knowing.1).as_ref(), Some(&said));
    let children = children_living(&sim, knowing);
    let begins = format!("Would sooner wait before another child: {children} children living");
    assert!(said.starts_with(&begins), "{said}");
    assert!(said.contains("food for 10 of the "), "{said}");
    for who in [unknowing.0, unknowing.1, none.0, none.1] {
        assert_eq!(note(&sim, who), None);
    }
    // Nor once she is seen to be expecting.
    let (now, day) = (sim.now(), MINUTES_PER_DAY);
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == knowing.0 {
            p.repro = Repro::Pregnant {
                conceived: now.plus_minutes(-100 * day),
                due: now.plus_minutes(166 * day),
                father: Some(knowing.1),
                loss: false,
            };
        }
    }
    assert_eq!(note(&sim, knowing.0), None);
    assert_eq!(note(&sim, knowing.1), None);
}
