//! Inventions past the core's vocabulary, each written as one file of the later pack (slice B02):
//! a household whose people know how plaits sacks of reeds and keeps grain in them, one that does
//! not never starts; and a world saved before there was a later pack loads beside it with
//! everything it held.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::build;
use civ_agents::params::Answers;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::SAVE_EXTENSION;
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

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

/// The core pack alone, as every world saved before slice B02 had it.
fn core_alone() -> ContentRegistry {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).expect("mkdir");
        for e in std::fs::read_dir(from).expect("the core") {
            let e = e.expect("entry");
            let to = to.join(e.file_name());
            if e.path().is_dir() {
                copy(&e.path(), &to);
            } else {
                std::fs::copy(e.path(), to).expect("copies");
            }
        }
    }
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let dir = tempfile::tempdir().expect("tempdir");
    copy(&root.join("core"), &dir.path().join("core"));
    civ_content::load(dir.path())
        .registry
        .expect("the core loads alone")
}

fn world(seed: u64, content: &ContentRegistry) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Inventions".to_owned(),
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
        content,
        [8; 16],
    )
    .expect("generates")
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.good_index(id).expect(id)
}

/// Every household's id, lowest first.
fn households(sim: &Sim) -> Vec<PermanentId> {
    let mut ids: Vec<PermanentId> = sim.people().households.iter().map(|(_, h)| h.id).collect();
    ids.sort_unstable();
    ids
}

fn held(sim: &Sim, household: PermanentId, good: usize) -> f64 {
    sim.people()
        .household(household)
        .map_or(0.0, |h| h.stores.get(good).copied().unwrap_or(0.0))
}

#[test]
fn a_household_that_knows_plaiting_plaits_a_sack_and_keeps_grain_in_it() {
    let mut sim = world(3, content());
    let (grain, sack) = (
        good(&sim, "core:good/grain"),
        good(&sim, "later:good/plaited_sack"),
    );
    let plaiting = sim
        .rules()
        .catalog
        .technique_index("later:technique/plaiting")
        .expect("plaiting");
    // Two households with more grain than their roofs keep well; one of them knows plaiting.
    let ids = households(&sim);
    let (knows, does_not) = (ids[0], ids[1]);
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    for (_, h) in pop.households.iter_mut() {
        if h.id == knows || h.id == does_not {
            h.stores[grain] += 2_000.0;
        }
    }
    for (_, p) in pop.people.iter_mut() {
        if p.household == knows {
            let own = p.id;
            p.learn(plaiting, 20.0, own, 20.0, now);
        }
        assert!(
            p.household == knows || !p.knows(plaiting),
            "no founder brings it"
        );
    }
    let skill = sim
        .rules()
        .catalog
        .skill_index("later:skill/textiles")
        .expect("textiles");
    let mut seen = false;
    for _ in 0..60 * 24 {
        sim.advance_minutes(60).expect("advances");
        seen |= sim
            .people()
            .people
            .iter()
            .any(|(_, p)| civ_sim::frames::people::doing(&sim, p) == "plaiting a sack");
        if seen && held(&sim, knows, sack) >= 1.0 {
            break;
        }
    }
    let sacks = held(&sim, knows, sack);
    assert!(sacks >= 1.0, "a sack was plaited: {sacks}");
    assert!(seen, "someone was seen plaiting");
    assert_eq!(held(&sim, does_not, sack), 0.0, "nobody there knows how");
    assert!(
        sim.people()
            .people
            .iter()
            .any(|(_, p)| p.household == knows && p.skill(skill) > 0.0),
        "plaiting is practice"
    );
    // Its grain lies in them: what is on a raised floor or in a store is as much more as they
    // hold, and that much keeps as it would there.
    let goods = &sim.rules().catalog.goods;
    let h = sim.people().household(knows).expect("the household");
    assert!(h.sheltered && h.stores[grain] > 30.0 * sacks);
    let without = {
        let mut stores = h.stores.clone();
        stores[sack] = 0.0;
        h.keeping.with_stores(&stores, goods)
    };
    let with = h.keeping.with_stores(&h.stores, goods);
    let more = with.raised_kg - without.raised_kg;
    assert!(
        (more - 30.0 * sacks).abs() < 1e-6,
        "{more} kg kept by {sacks} sacks"
    );
}

/// Every household and person of `old`, whose content has fewer packs, is in `new` as they were:
/// what they hold, know, are practised at and are doing, by content id, and nothing of the packs
/// `old` has not.
fn assert_same_lives(old: &Sim, new: &Sim) {
    let (a, b) = (&old.rules().catalog, &new.rules().catalog);
    assert!(b.goods.len() > a.goods.len() && b.techniques.len() > a.techniques.len());
    assert_eq!(households(old), households(new));
    for id in households(old) {
        let (x, y) = (
            old.people().household(id).expect("old"),
            new.people().household(id).expect("new"),
        );
        assert_eq!(x.members, y.members);
        for (g, d) in b.goods.iter().enumerate() {
            let before = a.good_index(&d.id).map_or(0.0, |i| x.stores[i]);
            assert_eq!(y.stores[g], before, "{} of {id}", d.id);
        }
    }
    assert!(old.people().people.iter().count() >= 30);
    assert_eq!(
        old.people().people.iter().count(),
        new.people().people.iter().count()
    );
    for (_, x) in old.people().people.iter() {
        let y = new.people().person(x.id).expect("still there");
        for (t, d) in b.techniques.iter().enumerate() {
            let before = a.technique_index(&d.id).is_some_and(|i| x.knows(i));
            assert_eq!(y.knows(t), before, "{} knows {}", x.id, d.id);
        }
        for (k, d) in b.skills.iter().enumerate() {
            let before = a.skill_index(&d.id).map_or(0.0, |i| x.skill(i));
            assert_eq!(y.skill(k), before, "{} at {}", x.id, d.id);
        }
        assert_eq!(
            a.activities[usize::from(x.act.def)].id,
            b.activities[usize::from(y.act.def)].id,
            "{}",
            x.id
        );
        assert_eq!(x.act.step, y.act.step, "{}", x.id);
        assert_eq!(x.act.step_ends, y.act.step_ends, "{}", x.id);
    }
}

/// An invention nobody knows moves nobody who does not try at it: the same world lived with the
/// later pack and without it is the same people doing the same things. That holds too with grain on
/// every floor, which a sack would keep better: a household that cannot plait one gathers no reeds
/// for it.
#[test]
fn what_nobody_knows_changes_no_life() {
    let mut without = world(5, &core_alone());
    let mut with = world(5, content());
    // Nobody tries at anything: with one more thing to come upon, what someone tries at is drawn
    // from one more (slice B06), which is a life changed by trying, not by the pack lying there. Nor
    // does the later pack answer any trouble: a session worth nothing is still one choice more.
    for sim in [&mut without, &mut with] {
        let rules = sim.rules_mut_for_tests().expect("rules");
        let k = &mut rules.people.knowledge;
        (k.w_try, k.trying.w_least) = (0.0, 0.0);
        let techniques = &mut rules.catalog.techniques;
        for d in techniques.iter_mut().filter(|d| d.id.starts_with("later:")) {
            d.answers_spoilage = Vec::new();
            d.answers = Answers::default();
            d.tried_in = Vec::new();
        }
    }
    let day = |without: &mut Sim, with: &mut Sim| {
        without.advance_minutes(24 * 60).expect("advances");
        with.advance_minutes(24 * 60).expect("advances");
    };
    for _ in 0..30 {
        day(&mut without, &mut with);
    }
    assert_same_lives(&without, &with);

    // A sack is of use only under a roof: until some home stands.
    let housed = |sim: &Sim| sim.people().households.iter().any(|(_, h)| h.sheltered);
    for _ in 0..60 {
        if housed(&with) {
            break;
        }
        day(&mut without, &mut with);
    }
    for sim in [&mut without, &mut with] {
        let (grain, thatch) = (good(sim, "core:good/grain"), good(sim, "core:good/thatch"));
        for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
            if h.sheltered {
                h.stores[grain] += 2_000.0;
                h.stores[thatch] = 0.0;
            }
        }
    }
    let sack = good(&with, "later:good/plaited_sack");
    let goods = &with.rules().catalog.goods;
    let keeps_kg = goods[sack].store.as_ref().expect("a store").keeps_kg;
    let would_gain = with
        .people()
        .households
        .iter()
        .filter(|(_, h)| {
            let keeping = h.keeping.with_stores(&h.stores, goods);
            let horizon = with.rules().people.build.store_horizon_days;
            build::pots_wanted(&h.stores, goods, &keeping, h.sheltered, keeps_kg, horizon).0 > 0.0
        })
        .count();
    assert!(would_gain > 0, "someone's grain would keep better in sacks");
    for _ in 0..10 {
        day(&mut without, &mut with);
    }
    assert_same_lives(&without, &with);
}

/// A save holds its content's ids, so its bytes and digests cannot match with a pack more: what
/// it holds is compared by content id.
#[test]
fn a_world_saved_before_the_later_pack_loads_beside_it_with_all_it_held() {
    let core = core_alone();
    assert_eq!(core.packs.len(), 1);
    let mut old = world(5, &core);
    for _ in 0..20 {
        old.advance_minutes(24 * 60).expect("advances");
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let saves = SaveDir::create(dir.path().join("saves"), SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut old, &saves, SaveKind::Manual, "before").expect("saves");
    let mut new = persist::load(&saved.path, content()).expect("loads");
    assert_same_lives(&old, &new);
    // And lives on, and saves again with the later pack's ids in it.
    for _ in 0..5 {
        new.advance_minutes(24 * 60).expect("lives on");
    }
    let again = persist::save(&mut new, &saves, SaveKind::Manual, "after").expect("saves");
    persist::load(&again.path, content()).expect("loads again");
}
