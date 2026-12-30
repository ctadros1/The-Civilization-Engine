//! Rows of the content nobody knows, holds or wants change nothing: a small world lived with a
//! copy of every way of making added after the content's own, each of a technique and to a good
//! nobody has come upon, is the world without them in every section of its save but the one that
//! names the world and the one that lists the content.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Catalog;
use civ_agents::knowledge::{KnowledgeEvent, KnowledgeEventKind};
use civ_agents::params::{Answers, Behavior, GoodUse};
use civ_agents::person::KnowSource;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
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

/// The content with a copy of each of its ways of making after its own rows, but coins and notes:
/// the good, what makes it, the work and its technique, as `examples/sleeping_rows.rs` adds them.
/// Nobody can come upon the first technique, and all the others ask for it.
fn with_rows() -> &'static ContentRegistry {
    static ROWS: OnceLock<ContentRegistry> = OnceLock::new();
    ROWS.get_or_init(|| {
        let old = &content().catalog;
        let mut content = content().clone();
        let c = &mut content.catalog;
        let first = old.techniques.len();
        for a in old
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Make)
        {
            let Some(r) = a.recipe.and_then(|r| old.recipes.get(r)) else {
                continue;
            };
            let Some(&(out, _)) = r.outputs.first() else {
                continue;
            };
            if old.goods[out].money.is_some() {
                continue;
            }
            let n = c.techniques.len() - first;
            let mut t = old.techniques[r.technique.or(a.technique).unwrap_or(0)].clone();
            t.id = format!("sleeping:technique/row_{n:04}");
            t.upbringing = false;
            t.requires = if n == 0 {
                Vec::new()
            } else {
                vec![vec![first]]
            };
            // Nor is any tried toward: what someone tries at is drawn from all that might ease
            // their trouble (slice B06), so one more answer is another draw, and rightly so.
            t.tried_in = Vec::new();
            t.answers_spoilage = Vec::new();
            t.answers = Answers::default();
            c.techniques.push(t);
            let technique = c.techniques.len() - 1;
            let mut g = old.goods[out].clone();
            g.id = format!("sleeping:good/row_{n:04}");
            c.goods.push(g);
            let good = c.goods.len() - 1;
            let mut way = r.clone();
            way.id = format!("sleeping:recipe/row_{n:04}");
            way.technique = Some(technique);
            way.outputs[0].0 = good;
            c.recipes.push(way);
            let mut work = a.clone();
            work.id = format!("sleeping:activity/row_{n:04}");
            work.recipe = Some(c.recipes.len() - 1);
            work.technique = a.technique.map(|_| technique);
            // A tool people could make has work that takes it, as every tool in the content does.
            if c.goods[good].tool.is_some() {
                work.tools.push(good);
            }
            c.activities.push(work);
        }
        content
    })
}

fn world(content: &ContentRegistry, bands: &[u32]) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Sleeping rows".to_owned(),
            seed: 10,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: bands.to_vec(),
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .expect("generates")
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

/// The largest household.
fn a_household(sim: &Sim) -> PermanentId {
    sim.people()
        .households
        .iter()
        .map(|(_, x)| x)
        .max_by_key(|x| (x.members.len(), std::cmp::Reverse(x.id)))
        .expect("a household")
        .id
}

/// Sets what household `h` holds of each good, by index.
fn set(sim: &mut Sim, h: PermanentId, kg: &[(usize, f64)]) {
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            for &(g, v) in kg {
                x.stores[g] = v;
            }
        }
    }
}

/// By section, its parts in order. Each lists every good, work, recipe and technique of the
/// content, so a world is written with the content's own lists in the place of those with rows,
/// which are put back.
type Sections = BTreeMap<String, Vec<(u32, Vec<u8>)>>;

fn written(sim: &mut Sim) -> Sections {
    let plain: Catalog = content().catalog.clone();
    let rules = sim.rules_mut_for_tests().expect("rules");
    let rows = std::mem::replace(&mut rules.catalog, plain);
    let mut out = Sections::new();
    for s in persist::encode_sections(sim) {
        if s.tag != persist::SECTION_META && s.tag != persist::SECTION_CONTENT {
            out.entry(s.tag.to_string())
                .or_default()
                .push((s.index, s.bytes));
        }
    }
    sim.rules_mut_for_tests().expect("rules").catalog = rows;
    out
}

/// The sections in which two worlds are not the same.
fn differing(a: &mut Sim, b: &mut Sim) -> Vec<String> {
    let (a, b) = (written(a), written(b));
    let tags: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    tags.into_iter()
        .filter(|t| a.get(*t) != b.get(*t))
        .cloned()
        .collect()
}

/// How many offers anyone posts that are paid in food.
fn paid_in_food(sim: &Sim) -> usize {
    let goods = &sim.rules().catalog.goods;
    sim.people()
        .households
        .iter()
        .flat_map(|(_, x)| &x.offers)
        .filter(|o| goods[usize::from(o.payment)].purpose == GoodUse::Food)
        .count()
}

#[test]
fn rows_nobody_knows_change_no_life() {
    assert!(with_rows().catalog.goods.len() >= content().catalog.goods.len() + 40);
    // By the minute for the weeks after the founding, and by household for a season and a half.
    for (resolved, days) in [(false, 40), (true, 140)] {
        let [mut plain, mut rows] = [content(), with_rows()].map(|c| {
            let mut sim = world(c, &[30]);
            sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
            // Someone with sickles to spare and food to its harvest, no more, so that it sells
            // them and takes food for them.
            let h = a_household(&sim);
            set(
                &mut sim,
                h,
                &[
                    (good("core:good/sickle"), 14.0),
                    (good("core:good/grain"), 0.0),
                ],
            );
            let (_, keep) = sim.with_ctx_for_tests(|pop, ctx| pop.food_short_for_tests(ctx, h));
            let provisions = good("core:good/provisions");
            let kcal = content().catalog.goods[provisions].kcal_per_kg;
            set(&mut sim, h, &[(provisions, keep / kcal)]);
            if resolved {
                let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
                sim.set_household_resolved(all);
            }
            sim
        });
        let mut offered = 0;
        for day in 0..days {
            plain.advance_to_midnight().expect("advances");
            rows.advance_to_midnight().expect("advances");
            offered = offered.max(paid_in_food(&plain));
            if day % 7 == 6 || day + 1 == days {
                let none: Vec<String> = Vec::new();
                assert_eq!(
                    differing(&mut plain, &mut rows),
                    none,
                    "day {day}, by household: {resolved}"
                );
            }
        }
        // The premise: goods that rows copy foods of are asked for in payment here.
        assert!(offered > 0, "nobody took food for anything: {resolved}");
    }
}

#[test]
fn nobody_asks_to_be_paid_in_a_food_nobody_ever_made() {
    let (grain, dried) = (
        good("core:good/grain"),
        ["dried_fish", "dried_meat"].map(|g| good(&format!("core:good/{g}"))),
    );
    let drying = content()
        .catalog
        .technique_index("core:technique/drying")
        .expect("drying");
    for (c, what) in [(content(), "the content's own"), (with_rows(), "with rows")] {
        let mut sim = world(c, &[]);
        let h = a_household(&sim);
        // It wants food and nothing else: no food at home, and more of every tool and fuel than
        // it could keep.
        let stores: Vec<(usize, f64)> = c.catalog.goods[..content().catalog.goods.len()]
            .iter()
            .enumerate()
            .map(|(g, d)| {
                let plenty = d.purpose == GoodUse::Fuel || (d.tool.is_some() && d.power.is_none());
                (g, if plenty { 10_000.0 } else { 0.0 })
            })
            .collect();
        set(&mut sim, h, &stores);
        // What it would be paid in for grain, by index.
        let paid = |sim: &mut Sim| -> BTreeSet<usize> {
            sim.with_ctx_for_tests(|pop, ctx| pop.terms_for_tests(ctx, h, &[(grain, 100.0)]))
                .iter()
                .map(|o| usize::from(o.payment))
                .collect()
        };
        let before = paid(&mut sim);
        assert!(!before.is_empty(), "{what}: it takes nothing for its grain");
        assert!(
            before.iter().all(|g| !dried.contains(g)),
            "{what}: nobody ever dried any: {before:?}"
        );
        let own = content().catalog.goods.len();
        assert!(before.iter().all(|&g| g < own), "{what}: {before:?}");
        // Once someone, somewhere, is on record as knowing how, it is a food like any other, and
        // keeps the longest but for grain and what they carried in.
        let settlement = sim.land().settlements[0].id;
        let (person, at) = (
            sim.people().household(h).expect("them").members[0],
            sim.now(),
        );
        sim.people_mut_for_tests().knowledge.push(KnowledgeEvent {
            at,
            settlement,
            technique: drying as u16,
            person,
            kind: KnowledgeEventKind::Known(KnowSource::Found),
            elsewhere: None,
        });
        let after = paid(&mut sim);
        assert!(
            dried.iter().all(|g| after.contains(g)),
            "{what}: a food people know how to make is taken: {after:?}"
        );
        assert!(after.iter().all(|&g| g < own), "{what}: {after:?}");
        // The record is saved and what is read off it is not: a loaded world asks the same.
        let dir = tempfile::tempdir().expect("tempdir");
        let saves = SaveDir::create(dir.path().join("w"), civ_schema::SAVE_EXTENSION).expect("dir");
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "known").expect("saves");
        let mut loaded = persist::load(&saved.path, c).expect("loads");
        assert_eq!(paid(&mut loaded), after, "{what}: loaded");
    }
}
