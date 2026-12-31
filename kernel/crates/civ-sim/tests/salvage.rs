//! What is thrown away (backlog C's first slice; ADR-0044 §1): a worn iron tool leaves half the
//! bar it took as scrap iron on its holder's heap, in proportion to the share worn, and a tool
//! that names no scrap leaves nothing; the heap's discards never decay, are not dung and lie with
//! the heap; carried to a tip they arrive whole and are recorded there; the destructor draws only
//! a tip's decaying share; and a world with discards on heaps and a tip saves and loads exactly.
//!
//! Picking (backlog C's second slice; ADR-0044 §2-§3): a member sorting a tip or its heap takes
//! out exactly what it carries, at `sort_kg_h` times the good's share, and leaves the disease
//! where it lies; picking's cost a kilogram falls as the good's share of the tip rises; of two
//! households, the one whose hour brings less food picks where the other buys; a household fires
//! bricks with ash only where picking ash beats digging clay; and a posted round's fee falls below
//! zero when a buyer of what its keeper sorts out appears, the keeper then paying the homes on
//! `Refuse`, and the world saves and loads exactly.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::contagion::Node;
use civ_agents::ledger::Channel;
use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome as Decided, PolicyKind, Tip};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};
use civ_world::WATER_LAND;

const PRESET: &str = "core:worldgen/river_valley";
const DAY: i64 = 24 * 60;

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

/// A world of `seed` whose band has just settled, as the crime target's.
fn world_with(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Tips".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "tips").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let same = |a: &Sim, b: &Sim| {
        let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    same(sim, &loaded);
    sim.advance_minutes(minutes).expect("advances");
    loaded.advance_minutes(minutes).expect("advances");
    same(sim, &loaded);
}

/// A law of `kind` in force in the first polity, every adult of its settlement knowing it, as the
/// crime target's: its id.
fn a_law(sim: &mut Sim, kind: PolicyKind) -> PermanentId {
    let policies = &sim.rules().catalog.policies;
    let policy = policies
        .iter()
        .position(|d| d.kind == kind)
        .expect("the core content has the template");
    let id = sim.allocate_id_for_tests();
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people_mut_for_tests();
    let settlement = pop.polities[0].settlement;
    let mut adults: Vec<PermanentId> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(settlement))
        .flat_map(|(_, h)| h.members.clone())
        .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
        .collect();
    adults.sort_unstable();
    let mut law = Law {
        id,
        policy: policy as u16,
        kind,
        levy_share: 0.0,
        holder: None,
        relief_days: 0.0,
        sanction: Default::default(),
        hours: (0, 0),
        status: LawStatus::InForce,
        sponsor: adults[0],
        proposed: now,
        issue: IssueKind::HeapsNear,
        meets_day: now.day_index(),
        decided: Some(now),
        outcome: Some(Decided::Passed),
        eligible: adults.len() as u32,
        stances: Vec::new(),
        known: Vec::new(),
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        agreement: None,
        target: None,
        let_go: Default::default(),
    };
    for &a in &adults {
        law.learn(a, now.day_index());
    }
    pop.polities[0].laws.push(law);
    id
}

/// The refuse law passed in the first polity, its tip opened as passing it opens one: the law and
/// the tip, if one opened.
fn the_law_passed(sim: &mut Sim) -> (PermanentId, Option<Tip>) {
    let law = a_law(sim, PolicyKind::RefuseToTip);
    sim.with_ctx_for_tests(|pop, ctx| pop.open_tip_for_tests(ctx, 0, law));
    let tip = sim.people().polities[0]
        .tips
        .iter()
        .find(|t| t.law == law)
        .cloned();
    (law, tip)
}

/// Households of the first polity's settlement with people, by id.
fn our_households(sim: &Sim) -> Vec<PermanentId> {
    let settlement = sim.people().polities[0].settlement;
    let mut out: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .collect();
    out.sort_unstable();
    out
}

/// The catalog index of good `id`.
fn good(sim: &Sim, id: &str) -> usize {
    sim.rules().catalog.good_index(id).expect("a core good")
}

/// Household `h`'s midden discards.
fn discards(sim: &Sim, h: PermanentId) -> Vec<(u16, f64)> {
    sim.people()
        .household(h)
        .expect("there")
        .midden
        .discards
        .clone()
}

/// Gives household `h` `n` of good `g`.
fn give(sim: &mut Sim, h: PermanentId, g: usize, n: f64) {
    let pop = sim.people_mut_for_tests();
    let (_, x) = pop
        .households
        .iter_mut()
        .find(|(_, x)| x.id == h)
        .expect("the household");
    x.stores.resize(x.stores.len().max(g + 1), 0.0);
    x.stores[g] = n;
}

#[test]
fn a_worn_iron_tool_leaves_its_scrap_on_the_heap_in_proportion_to_its_wear() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (axe, stone_axe, scrap) = (
        good(&sim, "core:good/iron_axe"),
        good(&sim, "core:good/axe"),
        good(&sim, "core:good/scrap_iron"),
    );
    let life = sim.rules().catalog.goods[axe]
        .tool
        .as_ref()
        .expect("a tool")
        .life_h;
    let h = our_households(&sim)[0];
    assert!(discards(&sim, h).is_empty(), "nothing thrown on it yet");
    give(&mut sim, h, axe, 1.0);
    give(&mut sim, h, stone_axe, 0.0);
    // Half its life worn: half a tool gone, and half its scrap on the heap.
    sim.with_ctx_for_tests(|pop, ctx| pop.wear_tools_for_tests(ctx, h, &[axe], life / 2.0));
    let x = sim.people().household(h).expect("there");
    assert!((x.stores[axe] - 0.5).abs() < 1e-12, "{}", x.stores[axe]);
    let d = discards(&sim, h);
    assert_eq!(d.len(), 1);
    assert_eq!(usize::from(d[0].0), scrap);
    assert!((d[0].1 - 0.3).abs() < 1e-12, "{}", d[0].1);
    // Worn through: the tool is gone and 0.6 kg lies on the heap in all; more wear leaves no more.
    sim.with_ctx_for_tests(|pop, ctx| pop.wear_tools_for_tests(ctx, h, &[axe], life));
    let x = sim.people().household(h).expect("there");
    assert_eq!(x.stores[axe], 0.0);
    let d = discards(&sim, h);
    assert!((d[0].1 - 0.6).abs() < 1e-12, "{}", d[0].1);
    // A stone axe names no scrap: worn through, it leaves nothing.
    let other = our_households(&sim)[1];
    give(&mut sim, other, stone_axe, 1.0);
    give(&mut sim, other, axe, 0.0);
    let stone_life = sim.rules().catalog.goods[stone_axe]
        .tool
        .as_ref()
        .expect("a tool")
        .life_h;
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.wear_tools_for_tests(ctx, other, &[stone_axe], 2.0 * stone_life)
    });
    assert_eq!(
        sim.people().household(other).expect("there").stores[stone_axe],
        0.0
    );
    assert!(discards(&sim, other).is_empty());
    // The heap's discards are inert: a year of the heap decaying leaves them as they were.
    sim.advance_minutes(30 * DAY).expect("advances");
    let d = discards(&sim, h);
    assert!((d[0].1 - 0.6).abs() < 1e-12, "{}", d[0].1);
}

#[test]
fn discards_carried_to_a_tip_arrive_whole_and_the_world_saves_and_loads_exactly() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (_, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley, or this test shows nothing");
    let (axe, sickle, scrap) = (
        good(&sim, "core:good/iron_axe"),
        good(&sim, "core:good/iron_sickle"),
        good(&sim, "core:good/scrap_iron"),
    );
    let households = our_households(&sim);
    let (h, other) = (households[0], households[1]);
    // Two worn tools on one heap, one on another.
    give(&mut sim, h, axe, 1.0);
    give(&mut sim, h, sickle, 1.0);
    give(&mut sim, other, axe, 1.0);
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.wear_tools_for_tests(ctx, h, &[axe, sickle], 1.0e6);
        pop.wear_tools_for_tests(ctx, other, &[axe], 1.0e6);
    });
    let before = discards(&sim, h);
    assert_eq!(before, vec![(scrap as u16, 0.6 + 0.2)]);
    let carrier = sim.people().household(h).expect("there").members[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.carry_midden_for_tests(ctx, carrier, tip.place));
    // The heap is empty of them; the tip holds them whole.
    assert!(discards(&sim, h).is_empty());
    let t = &sim.people().polities[0].tips[0];
    assert_eq!(t.discards, before, "what left the heap lies at the tip");
    // The destructor's draw takes only a tip's decaying share, never its discards (ADR-0044 §1):
    // its draw reads `kg` alone, so a tip of discards and nothing else has nothing to burn.
    // Saved with discards on a heap and at a tip, the world loads exactly and goes on alike.
    assert_eq!(discards(&sim, other).len(), 1);
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// The index of cholera, a disease the core has.
fn cholera(sim: &Sim) -> u16 {
    let i = sim
        .rules()
        .catalog
        .disease_index("core:disease/cholera")
        .expect("cholera is content");
    u16::try_from(i).expect("few diseases")
}

/// Sets the first polity's first tip to hold `kg` of decaying share, `ash_kg` of ash and
/// `discards`.
fn set_tip(sim: &mut Sim, kg: f64, ash_kg: f64, discards: Vec<(u16, f64)>) {
    let t = &mut sim.people_mut_for_tests().polities[0].tips[0];
    t.kg = kg;
    t.ash_kg = ash_kg;
    t.discards = discards;
}

/// Sets household `h`'s heap to `kg` of decaying share, `ash_kg` of ash and `discards`, as of now.
fn set_heap(sim: &mut Sim, h: PermanentId, kg: f64, ash_kg: f64, discards: Vec<(u16, f64)>) {
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.midden.kg = kg;
            x.midden.ash_kg = ash_kg;
            x.midden.discards = discards.clone();
            x.midden.at = now;
        }
    }
}

/// The first grown member of household `h`, and what a capable adult's hour is to them: their
/// share of it at their age.
fn a_grown_member(sim: &Sim, h: PermanentId) -> (PermanentId, f64) {
    let now = sim.now();
    let people = &sim.rules().people;
    let pop = sim.people();
    pop.household(h)
        .expect("there")
        .members
        .iter()
        .filter_map(|&m| pop.person(m))
        .find(|p| p.age_years(now) >= 16.0)
        .map(|p| {
            (
                p.id,
                civ_agents::params::interpolate(&people.capacity_by_age, p.age_years(now)),
            )
        })
        .expect("a grown member")
}

/// A world of seed 5 two days on, its first polity's tip law passed and the tip open: the world
/// and the tip.
fn a_village_with_a_tip() -> (Sim, Tip) {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (_, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley, or this test shows nothing");
    (sim, tip)
}

#[test]
fn picking_takes_exactly_what_it_carries_from_a_tip_and_a_heap_and_leaves_disease_there() {
    let (mut sim, tip) = a_village_with_a_tip();
    let (scrap, ash) = (
        good(&sim, "core:good/scrap_iron"),
        good(&sim, "core:good/ash"),
    );
    let sort = sim.rules().people.midden.sort_kg_h;
    // A tonne at the tip: 900 kg of decaying refuse, 50 of ash and 50 of scrap iron, with cholera
    // in it.
    set_tip(&mut sim, 900.0, 50.0, vec![(scrap as u16, 50.0)]);
    let d = cholera(&sim);
    sim.people_mut_for_tests()
        .contagion
        .add(Node::Tip(tip.id), d, 500.0);
    let h = our_households(&sim)[0];
    let (who, eff) = a_grown_member(&sim, h);
    // An hour's sorting there brings out the scrap's share of what was sorted: a twentieth.
    let kg = sim.with_ctx_for_tests(|pop, ctx| pop.pick_for_tests(ctx, who, tip.place, scrap, 60));
    eprintln!("an hour at the tip: {kg} kg of scrap");
    assert!((kg - sort * eff * 0.05).abs() < 1e-9, "{kg}");
    let t = sim.people().polities[0].tips[0].clone();
    assert_eq!(
        t.discards,
        vec![(scrap as u16, 50.0 - kg)],
        "out of the tip exactly"
    );
    assert_eq!((t.kg, t.ash_kg), (900.0, 50.0), "the rest lies as it was");
    let p = sim.people().person(who).expect("there");
    assert_eq!(p.carrying.good, Some(scrap as u16));
    assert_eq!(p.carrying.kg, kg as f32, "carried home whole");
    assert_eq!(
        sim.people().contagion.load(Node::Tip(tip.id), d),
        500.0,
        "the disease stays where it lies"
    );
    // Half an hour sifting it for ash: the ash's share of what is left.
    let total = 900.0 + 50.0 + (50.0 - kg);
    let ash_kg =
        sim.with_ctx_for_tests(|pop, ctx| pop.pick_for_tests(ctx, who, tip.place, ash, 30));
    assert!((ash_kg - sort * eff * 0.5 * 50.0 / total).abs() < 1e-9);
    let t = sim.people().polities[0].tips[0].clone();
    assert_eq!(t.ash_kg, 50.0 - ash_kg);
    assert_eq!(t.kg, 900.0);
    // At its own heap at home: 95 kg of decaying share and 5 of ash.
    set_heap(&mut sim, h, 95.0, 5.0, Vec::new());
    sim.people_mut_for_tests()
        .contagion
        .add(Node::Midden(h), d, 200.0);
    let home = sim.people().household(h).expect("there").home;
    let from_heap = sim.with_ctx_for_tests(|pop, ctx| pop.pick_for_tests(ctx, who, home, ash, 60));
    assert!(
        (from_heap - (sort * eff * 0.05).min(5.0)).abs() < 1e-9,
        "{from_heap}"
    );
    let x = sim.people().household(h).expect("there");
    assert_eq!(x.midden.ash_kg, 5.0 - from_heap);
    assert!(
        (x.midden
            .at_time(sim.now(), x.members.len(), &sim.rules().people.midden)
            - 95.0)
            .abs()
            < 1e-9
    );
    assert_eq!(sim.people().contagion.load(Node::Midden(h), d), 200.0);
    // Nothing of a good the place does not hold, and nothing standing at no place to pick over.
    let none = sim.with_ctx_for_tests(|pop, ctx| pop.pick_for_tests(ctx, who, home, scrap, 60));
    assert_eq!(none, 0.0);
    let far = (tip.place.0 + 500.0, tip.place.1 + 500.0);
    let none = sim.with_ctx_for_tests(|pop, ctx| pop.pick_for_tests(ctx, who, far, scrap, 60));
    assert_eq!(none, 0.0);
}

#[test]
fn picking_costs_fewer_hours_a_kilogram_the_more_of_the_tip_is_that_good() {
    let (mut sim, tip) = a_village_with_a_tip();
    let scrap = good(&sim, "core:good/scrap_iron");
    let h = our_households(&sim)[0];
    set_heap(&mut sim, h, 50.0, 0.0, Vec::new());
    let cost =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h))[scrap];
    // With no scrap anywhere it may pick over, the household has no way to it.
    set_tip(&mut sim, 1000.0, 0.0, Vec::new());
    assert_eq!(cost(&mut sim), None);
    let people = &sim.rules().people;
    let (sort, carry, walk_ms) = (
        people.midden.sort_kg_h,
        people.household.carry_kg,
        people.nav.tobler_ms(0.0),
    );
    let home = sim.people().household(h).expect("there").home;
    let walk_h =
        f64::from(home.0 - tip.place.0).hypot(f64::from(home.1 - tip.place.1)) / walk_ms / 3600.0;
    let mut last = f64::INFINITY;
    for share in [0.01, 0.05, 0.2] {
        let kg = 1000.0 * share;
        set_tip(&mut sim, 1000.0 - kg, 0.0, vec![(scrap as u16, kg)]);
        let c = cost(&mut sim).expect("picking is a way to it");
        let expected = 1.0 / (sort * share) + 2.0 * walk_h / carry.min(kg);
        eprintln!("scrap at a share of {share}: {c:.4} h a kg");
        assert!((c - expected).abs() < 1e-9, "{c} against {expected}");
        assert!(c < last, "dearer as the share fell");
        last = c;
    }
}

#[test]
fn the_household_whose_hour_brings_less_food_picks_where_the_other_buys() {
    let (mut sim, tip) = a_village_with_a_tip();
    let scrap = good(&sim, "core:good/scrap_iron");
    set_tip(&mut sim, 950.0, 0.0, vec![(scrap as u16, 50.0)]);
    let households = our_households(&sim);
    let (poor, rich, seller) = (households[0], households[1], households[2]);
    for &h in &[poor, rich, seller] {
        set_heap(&mut sim, h, 20.0, 0.0, Vec::new());
    }
    // The richer household knows a place where wild food comes ten times as fast as any the
    // land promises: an hour of its work brings it more food.
    let (resource, food) = {
        let land = &sim.rules().land;
        let goods = &sim.rules().catalog.goods;
        land.resources
            .iter()
            .enumerate()
            .find(|(_, r)| goods[r.good].kcal_per_kg > 0.0 && r.max_rate_per_hour > 0.0)
            .map(|(i, r)| (i, r.good))
            .expect("a wild food")
    };
    let rate = sim.rules().land.resources[resource].max_rate_per_hour * 10.0;
    let today = sim.now().day_index();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == rich {
            x.known.push(civ_agents::person::KnownPatch {
                resource: resource as u16,
                patch: 0,
                rate: rate as f32,
                hours: 1000.0,
                seen_day: today,
            });
        }
    }
    let costs = |sim: &mut Sim, h: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h))
    };
    let (c_poor, c_rich) = (
        costs(&mut sim, poor)[food].expect("the poorer can get food"),
        costs(&mut sim, rich)[food].expect("the richer can get food"),
    );
    let kcal_h = |sim: &mut Sim, h: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.hour_kcal_for_tests(ctx, h))
    };
    let (k_poor, k_rich) = (kcal_h(&mut sim, poor), kcal_h(&mut sim, rich));
    eprintln!(
        "food: {c_poor:.3} and {c_rich:.3} h a kg; an hour brings {k_poor:.0} and {k_rich:.0} kcal"
    );
    assert!(c_rich < c_poor && k_poor < k_rich);
    // Before anyone sells scrap, both would pick it at the tip, at the same hours a kilogram.
    let place = |sim: &mut Sim, h: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.pick_place_for_tests(ctx, h, scrap))
    };
    let (p_poor, walk, kg_h) = place(&mut sim, poor).expect("the poorer would pick");
    assert_eq!(p_poor.tip, Some(tip.id));
    assert!(place(&mut sim, rich).is_some(), "so would the richer");
    let carry = sim.rules().people.household.carry_kg;
    let picked_h = 1.0 / kg_h + 2.0 * walk / 60.0 / carry.min(50.0);
    // A neighbour offers scrap for that food at a price between what picking costs each in food.
    let price = picked_h / (c_poor * c_rich).sqrt();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == seller {
            x.offers = vec![civ_agents::market::Offer {
                good: scrap as u16,
                payment: food as u16,
                price: price as f32,
                units: 5.0,
                ask_h: 1.0,
            }];
        }
    }
    let bought = |sim: &mut Sim, h: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.bought_h_for_tests(ctx, h, scrap))
            .expect("offered")
    };
    let (b_poor, b_rich) = (bought(&mut sim, poor), bought(&mut sim, rich));
    eprintln!("picking {picked_h:.3} h a kg; buying {b_poor:.3} and {b_rich:.3}");
    assert!(b_rich < picked_h && picked_h < b_poor);
    // The household whose hour brings less food still picks; the other would rather buy.
    assert!(place(&mut sim, poor).is_some(), "the poorer picks");
    assert!(place(&mut sim, rich).is_none(), "the richer buys");
}

#[test]
fn a_brickmaker_takes_ash_only_where_picking_it_beats_digging_clay() {
    let (mut sim, tip) = a_village_with_a_tip();
    let (ash, clay, brick) = (
        good(&sim, "core:good/ash"),
        good(&sim, "core:good/clay"),
        good(&sim, "core:good/brick"),
    );
    let h = our_households(&sim)[0];
    set_heap(&mut sim, h, 20.0, 0.0, Vec::new());
    // Someone of the household fires bricks.
    let firing = sim
        .rules()
        .catalog
        .technique_index("core:technique/firing")
        .expect("firing");
    let (who, _) = a_grown_member(&sim, h);
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.come_to_know(firing, civ_agents::person::KnowSource::Observer, now);
        }
    }
    // Clay showing a long walk from home, which the settlement knows.
    let (settlement, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.hearth_m)
    };
    let deposit = [(1500.0, 0.0), (-1500.0, 0.0), (0.0, 1500.0), (0.0, -1500.0)]
        .iter()
        .find_map(|&(dx, dy)| {
            sim.place_deposit((hearth.0 + dx, hearth.1 + dy), "core:good/clay", 8.0, true)
                .ok()
        })
        .expect("dry land a long walk off");
    sim.people_mut_for_tests()
        .deposits_known
        .push(civ_agents::population::DepositKnown {
            settlement,
            deposit,
            finder: who,
            at: now,
        });
    let dug = sim
        .with_ctx_for_tests(|pop, ctx| pop.dug_h_for_tests(ctx, h, clay))
        .expect("it knows the clay");
    let way = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.material_way_for_tests(ctx, h, brick))
            .expect("a way to bricks")
    };
    let ash_h = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h))[ash]
            .expect("ash lies to pick")
    };
    let _ = tip;
    let mut seen = Vec::new();
    for share in [0.01, 0.95] {
        set_tip(&mut sim, 1000.0 * (1.0 - share), 1000.0 * share, Vec::new());
        let (w, a) = (way(&mut sim), ash_h(&mut sim));
        eprintln!("ash {share}: {a:.4} h a kg against clay dug at {dug:.4}: {w}");
        // The brick body takes ash in place of clay exactly where picking it costs less than
        // digging the clay it replaces.
        assert_eq!(w == "core:recipe/fire_bricks_with_ash", a < dug, "{w}");
        seen.push(w);
    }
    assert_eq!(
        seen,
        vec![
            "core:recipe/fire_bricks".to_owned(),
            "core:recipe/fire_bricks_with_ash".to_owned()
        ],
        "dear ash is left for clay; cheap ash goes in the bricks"
    );
}

/// A handcart made and kept by household `owner`, as the rounds target's: its id.
fn a_handcart(sim: &mut Sim, owner: PermanentId) -> PermanentId {
    let vehicle = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let (id, today) = (sim.allocate_id_for_tests(), sim.now().day_index());
    let at = sim
        .people()
        .household(owner)
        .map(|x| civ_agents::population::cell_of(sim.map(), x.home) as u32)
        .expect("the keeper");
    let land = sim.land_mut_for_tests();
    land.carts.list.push(civ_land::boats::Boat {
        id,
        vehicle: vehicle as u16,
        owner,
        at,
        made: today,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    land.carts.changed();
    id
}

/// A cart way over every dry cell about the settlement's homes and `also`, a few cells beyond, as
/// the rounds target's.
fn cart_ground(sim: &mut Sim, also: (f32, f32)) {
    use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, WALK, Way};
    let map = sim.map().clone();
    let size = map.cell_size_m;
    let places: Vec<(f32, f32)> = our_households(sim)
        .iter()
        .filter_map(|&h| sim.people().household(h).map(|x| x.home))
        .chain([also])
        .collect();
    let (x0, x1, y0, y1) = places.iter().fold(
        (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
        |(a, b, c, d), &(x, y)| (a.min(x), b.max(x), c.min(y), d.max(y)),
    );
    let cell = |v: f32, n: u32| ((v / size).floor() as i64).clamp(0, i64::from(n) - 1);
    let pad = 3.0 * size;
    let (cx0, cx1) = (cell(x0 - pad, map.width), cell(x1 + pad, map.width));
    let (cy0, cy1) = (cell(y0 - pad, map.height), cell(y1 + pad, map.height));
    let width = i64::from(map.width);
    let cells: Vec<u32> = (cy0..=cy1)
        .flat_map(|y| (cx0..=cx1).map(move |x| (y * width + x) as u32))
        .filter(|&c| map.water[c as usize] == WATER_LAND)
        .collect();
    let (way, today) = (sim.allocate_id_for_tests(), sim.now().day_index());
    let land = sim.land_mut_for_tests();
    land.ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells,
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK | CART,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    land.ways.changed();
}

/// Food moved by `channel` since the counters began, kcal.
fn food_kcal(sim: &Sim, channel: Channel) -> f64 {
    let goods = &sim.rules().catalog.goods;
    (0..goods.len())
        .map(|g| sim.people().transfers.get(channel, g) * goods[g].kcal_per_kg)
        .sum()
}

#[test]
fn a_posted_rounds_fee_falls_below_zero_when_a_buyer_of_what_it_sorts_out_appears() {
    let (mut sim, tip) = a_village_with_a_tip();
    let households = our_households(&sim);
    let (keeper, buyer) = (households[0], households[1]);
    a_handcart(&mut sim, keeper);
    cart_ground(&mut sim, tip.place);
    let (ash, brick) = (good(&sim, "core:good/ash"), good(&sim, "core:good/brick"));
    // The tip is two parts in five ash; each home's heap half ash, as a coal town's refuse was
    // mostly ash (research 12-10 §2.1).
    set_tip(&mut sim, 600.0, 400.0, Vec::new());
    for &h in &households {
        set_heap(&mut sim, h, 50.0, 50.0, Vec::new());
    }
    let review = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_refuse_round_for_tests(ctx, keeper));
        sim.people().polities[0]
            .rounds
            .iter()
            .find(|r| r.operator == keeper)
            .cloned()
    };
    // Nobody wants the ash: the homes the tip law asks to carry pay the keeper's hours.
    let round = review(&mut sim).expect("homes that carry under the law join a round");
    eprintln!(
        "no buyer: {:.0} kcal a call, {} homes",
        round.fee_kcal,
        round.homes.len()
    );
    assert!(round.fee_kcal > 0.0);
    // A household that would build a refuse destructor to drive a dynamo appears, refuse to
    // burn in it, its bar and timber at hand, a long way from any clay it knows, and its hour
    // bringing much food: it wants the bricks' ash.
    let now = sim.now();
    let catalog = &sim.rules().catalog;
    let techniques: Vec<usize> = [
        "core:technique/refuse_destructor",
        "core:technique/firing",
        "core:technique/dynamo",
    ]
    .iter()
    .map(|t| catalog.technique_index(t).expect(t))
    .collect();
    let (iron, timber) = (good(&sim, "core:good/iron"), good(&sim, "core:good/timber"));
    let members = sim
        .people()
        .household(buyer)
        .expect("there")
        .members
        .clone();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            for &t in &techniques {
                p.come_to_know(t, civ_agents::person::KnowSource::Observer, now);
            }
        }
    }
    give(&mut sim, buyer, iron, 1200.0);
    give(&mut sim, buyer, timber, 200.0);
    let refuse = good(&sim, "core:good/refuse");
    give(&mut sim, buyer, refuse, 100.0);
    let (settlement, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.hearth_m)
    };
    let deposit = [(1500.0, 0.0), (-1500.0, 0.0), (0.0, 1500.0), (0.0, -1500.0)]
        .iter()
        .find_map(|&(dx, dy)| {
            sim.place_deposit((hearth.0 + dx, hearth.1 + dy), "core:good/clay", 8.0, true)
                .ok()
        })
        .expect("dry land a long walk off");
    sim.people_mut_for_tests()
        .deposits_known
        .push(civ_agents::population::DepositKnown {
            settlement,
            deposit,
            finder: members[0],
            at: now,
        });
    let (resource, rate) = {
        let land = &sim.rules().land;
        let goods = &sim.rules().catalog.goods;
        land.resources
            .iter()
            .enumerate()
            .find(|(_, r)| goods[r.good].kcal_per_kg > 0.0 && r.max_rate_per_hour > 0.0)
            .map(|(i, r)| (i, r.max_rate_per_hour * 10.0))
            .expect("a wild food")
    };
    let today = sim.now().day_index();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == buyer {
            x.known.push(civ_agents::person::KnownPatch {
                resource: resource as u16,
                patch: 0,
                rate: rate as f32,
                hours: 1000.0,
                seen_day: today,
            });
        }
    }
    let way = sim
        .with_ctx_for_tests(|pop, ctx| pop.material_way_for_tests(ctx, buyer, brick))
        .expect("a way to bricks");
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, buyer));
    eprintln!(
        "the buyer makes bricks by {way} and keeps {:.0} kg of ash",
        keep[ash]
    );
    assert_eq!(way, "core:recipe/fire_bricks_with_ash");
    assert!(keep[ash] > 1000.0, "short of ash");
    // Weighed again, the round's fee falls below zero: what the keeper would sort out of a load
    // is worth more than its hours.
    let round = review(&mut sim).expect("still posted");
    eprintln!(
        "a buyer: {:.0} kcal a call, {} homes",
        round.fee_kcal,
        round.homes.len()
    );
    assert!(round.fee_kcal < 0.0, "{}", round.fee_kcal);
    // On its run the keeper sorts the load before tipping, keeps the ash and pays each home on
    // `Refuse`: what it keeps comes out of what went to the tip, kilogram for kilogram.
    let tip_before = sim.people().polities[0].tips[0].clone();
    let keeper_ash = sim.people().household(keeper).expect("there").stores[ash];
    let paid_before = food_kcal(&sim, Channel::Refuse);
    let held_before = sim.people().goods_held();
    let flows_before = sim.people().flows();
    // Food each home has received from others, kcal.
    let received = |sim: &Sim, h: PermanentId| {
        let goods = &sim.rules().catalog.goods;
        let x = sim.people().household(h).expect("there");
        (0..goods.len())
            .map(|g| x.flows.get(civ_agents::person::Flow::Received, g) * goods[g].kcal_per_kg)
            .sum::<f64>()
    };
    let homes_food: Vec<f64> = round.homes.iter().map(|&h| received(&sim, h)).collect();
    let ran = sim.with_ctx_for_tests(|pop, ctx| pop.refuse_run_for_tests(ctx, round.id));
    assert!(ran, "the round ran");
    let run = sim.people().polities[0]
        .rounds
        .iter()
        .find(|r| r.operator == keeper)
        .and_then(|r| r.runs.last().cloned())
        .expect("its run recorded");
    eprintln!(
        "kept {:?} of {} calls in {:.2} h",
        run.kept,
        run.calls.len(),
        run.hours
    );
    let kept = run
        .kept
        .iter()
        .find(|k| usize::from(k.0) == ash)
        .map_or(0.0, |k| k.1);
    let loaded: f64 = run.calls.iter().map(|c| c.ash_kg).sum();
    assert!(kept > 0.0 && kept <= loaded + 1e-9, "{kept} of {loaded}");
    let t = &sim.people().polities[0].tips[0];
    assert!((t.ash_kg - (tip_before.ash_kg + loaded - kept)).abs() < 1e-9);
    let x = sim.people().household(keeper).expect("there");
    assert!((x.stores[ash] - keeper_ash - kept).abs() < 1e-9);
    let paid = food_kcal(&sim, Channel::Refuse) - paid_before;
    let owed = -f64::from(round.fee_kcal) * run.calls.len() as f64;
    eprintln!("the keeper paid {paid:.0} kcal of {owed:.0} owed");
    assert!(paid > 0.0 && paid <= owed + 1e-3 * owed);
    // Each home called at received food: it was paid, not paying.
    for c in &run.calls {
        let i = round
            .homes
            .iter()
            .position(|&h| h == c.household)
            .expect("on it");
        assert!(
            received(&sim, c.household) > homes_food[i],
            "{} was paid",
            c.household
        );
    }
    let gaps = civ_agents::population::unaccounted(
        sim.rules().catalog.goods.len(),
        (&held_before, &flows_before),
        (&sim.people().goods_held(), &sim.people().flows()),
    );
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    // A world whose round's fee is below zero and whose run kept a load saves and loads exactly.
    saves_and_goes_on_alike(&mut sim, DAY);
}

// Salvage picked to sell (the owner's decisions of 2026-12-10, item 10; ADR-0044 §2 as amended
// 2026-12-17; brief `salvage-trades.md` §3 (a)): a household with no use for the ash on its own
// heap picks it when a neighbour wants it and what the neighbour would give beats its hours of
// picking, walk and carrying included; it offers what it picked at its next review and the
// neighbour buys it. Nobody picks where nobody wants it, nobody picks another's heap or a tip no
// law keeps open, the hours and the walk are counted, every kilogram of ash is accounted for from
// the heap to the buyer, and a world mid-way saves and loads exactly.

/// A finished hut for household `h` at its home: housed, so what it builds with does not keep
/// what it picked from being offered.
fn house(sim: &mut Sim, h: PermanentId) {
    let home = sim.people().household(h).expect("there").home;
    let catalog = &sim.rules().catalog;
    let hut = &catalog.buildings[catalog.building_index("core:building/hut").expect("a hut")];
    let spec = civ_agents::build::design_shape(
        hut,
        &catalog.goods,
        civ_agents::build::Shape::Round { radius: 310 },
        home,
        None,
    )
    .expect("a hut");
    sim.place_building_for_tests(h, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
}

/// A world of seed 5 two days on, its first and third households housed before they began homes
/// of their own, the first with a heap of 100 kg of decaying refuse and 100 kg of ash and food and firewood to spare; no
/// tip anywhere. The world, the seller (that household), and two neighbours.
fn a_heap_of_ash() -> (Sim, PermanentId, PermanentId, PermanentId) {
    let mut sim = world_with(5);
    // The band's households, by id: no polity is formed yet.
    let mut households: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| !x.members.is_empty())
        .map(|(_, x)| x.id)
        .collect();
    households.sort_unstable();
    let (seller, buyer, other) = (households[0], households[1], households[2]);
    house(&mut sim, seller);
    house(&mut sim, other);
    sim.advance_minutes(2 * DAY).expect("advances");
    assert!(sim.people().polities[0].tips.is_empty(), "no tip");
    set_heap(&mut sim, seller, 100.0, 100.0, Vec::new());
    let (provisions, firewood) = (
        good(&sim, "core:good/provisions"),
        good(&sim, "core:good/firewood"),
    );
    give(&mut sim, seller, provisions, 400.0);
    give(&mut sim, seller, firewood, 300.0);
    (sim, seller, buyer, other)
}

/// Household `buyer` would build a refuse destructor to drive a dynamo, as the round's buyer
/// does: its bar, timber and refuse at hand, clay it knows a long walk off, and its hour bringing
/// much food. It fires bricks, and wants ash in them only where it can get some.
fn a_brickmaker(sim: &mut Sim, buyer: PermanentId) {
    a_brickmaker_with_clay(sim, buyer, 1500.0);
}

/// [`a_brickmaker`], the clay it knows `clay_m` metres from the settlement's hearth: the farther,
/// the more a kilogram of ash in its bricks saves it.
fn a_brickmaker_with_clay(sim: &mut Sim, buyer: PermanentId, clay_m: f32) {
    let now = sim.now();
    let catalog = &sim.rules().catalog;
    let techniques: Vec<usize> = [
        "core:technique/refuse_destructor",
        "core:technique/firing",
        "core:technique/dynamo",
    ]
    .iter()
    .map(|t| catalog.technique_index(t).expect(t))
    .collect();
    let (iron, timber, refuse) = (
        good(sim, "core:good/iron"),
        good(sim, "core:good/timber"),
        good(sim, "core:good/refuse"),
    );
    let members = sim
        .people()
        .household(buyer)
        .expect("there")
        .members
        .clone();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            for &t in &techniques {
                p.come_to_know(t, civ_agents::person::KnowSource::Observer, now);
            }
        }
    }
    give(sim, buyer, iron, 1200.0);
    give(sim, buyer, timber, 200.0);
    give(sim, buyer, refuse, 100.0);
    let (settlement, hearth) = {
        let s = sim.land().settlements.first().expect("a settlement");
        (s.id, s.hearth_m)
    };
    // The first dry ground found that far off in one of eight directions, or a little nearer.
    let places: Vec<(f32, f32)> = (0..8)
        .flat_map(|step| {
            let d = clay_m * (1.0 - 0.05 * step as f32);
            (0..8).map(move |k| {
                let a = std::f32::consts::FRAC_PI_4 * k as f32;
                (d * a.cos(), d * a.sin())
            })
        })
        .collect();
    let deposit = places
        .iter()
        .find_map(|&(dx, dy)| {
            sim.place_deposit((hearth.0 + dx, hearth.1 + dy), "core:good/clay", 8.0, true)
                .ok()
        })
        .expect("dry land a long walk off");
    sim.people_mut_for_tests()
        .deposits_known
        .push(civ_agents::population::DepositKnown {
            settlement,
            deposit,
            finder: members[0],
            at: now,
        });
    let (resource, rate) = {
        let land = &sim.rules().land;
        let goods = &sim.rules().catalog.goods;
        land.resources
            .iter()
            .enumerate()
            .find(|(_, r)| goods[r.good].kcal_per_kg > 0.0 && r.max_rate_per_hour > 0.0)
            .map(|(i, r)| (i, r.max_rate_per_hour * 10.0))
            .expect("a wild food")
    };
    let today = sim.now().day_index();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == buyer {
            x.known.push(civ_agents::person::KnownPatch {
                resource: resource as u16,
                patch: 0,
                rate: rate as f32,
                hours: 1000.0,
                seen_day: today,
            });
        }
    }
}

/// Every household of the first settlement reviews its offers and records what it wants and
/// finds nobody offering, as on its day of the week.
fn everyone_reviews(sim: &mut Sim) {
    for h in our_households(sim) {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, h));
    }
}

/// The first settlement's market's unmet demand for good `g`, units, and what a unit is worth.
fn unmet(sim: &Sim, g: usize) -> (f64, Option<f64>) {
    let s = sim.people().polities[0].settlement;
    sim.people().market(s).map_or((0.0, None), |m| {
        (m.unmet.get(g).copied().unwrap_or(0.0), m.unmet_worth(g))
    })
}

/// Ash held in household `h`'s store.
fn ash_held(sim: &Sim, h: PermanentId) -> f64 {
    let ash = good(sim, "core:good/ash");
    sim.people()
        .household(h)
        .and_then(|x| x.stores.get(ash).copied())
        .unwrap_or(0.0)
}

/// Ash a member of household `h` is carrying, kilograms.
fn ash_carried_by(sim: &Sim, h: PermanentId) -> f64 {
    let ash = good(sim, "core:good/ash") as u16;
    sim.people()
        .people
        .iter()
        .filter(|(_, p)| p.household == h && p.carrying.good == Some(ash))
        .map(|(_, p)| f64::from(p.carrying.kg))
        .sum()
}

/// The ash outside every store: on heaps, at tips and carried, kilograms; and what has entered the
/// world as ash since the counters began (the ash share of every fuel burned) less what came into
/// a store as got (picked), kilograms. Their difference holds while nothing else moves ash.
fn ash_ledger(sim: &Sim) -> (f64, f64) {
    let goods = &sim.rules().catalog.goods;
    let ash = good(sim, "core:good/ash");
    let pop = sim.people();
    let lying: f64 = pop
        .households
        .iter()
        .map(|(_, x)| x.midden.ash_kg)
        .chain(
            pop.polities
                .iter()
                .flat_map(|p| p.tips.iter().map(|t| t.ash_kg)),
        )
        .sum::<f64>()
        + pop
            .people
            .iter()
            .filter(|(_, p)| p.carrying.good == Some(ash as u16))
            .map(|(_, p)| f64::from(p.carrying.kg))
            .sum::<f64>();
    let flows = pop.flows();
    let burned: f64 = goods
        .iter()
        .enumerate()
        .filter_map(|(g, d)| {
            d.fuel
                .map(|f| flows.get(civ_agents::person::Flow::Burned, g) * f.ash_share.max(0.0))
        })
        .sum();
    (
        lying,
        burned - flows.get(civ_agents::person::Flow::Got, ash),
    )
}

#[test]
fn salvage_is_picked_to_sell_when_a_buyer_wants_it_and_not_when_nobody_does() {
    let (mut sim, seller, buyer, _) = a_heap_of_ash();
    let ash = good(&sim, "core:good/ash");
    // Nobody wants ash: nothing is on record, and the seller, with no use for it, leaves its heap
    // as it lies for three days.
    everyone_reviews(&mut sim);
    assert_eq!(unmet(&sim, ash).0, 0.0, "nobody wants ash");
    let (sale, housed) =
        sim.with_ctx_for_tests(|pop, ctx| pop.salvage_for_sale_for_tests(ctx, seller));
    assert!(housed, "the seller is housed");
    assert_eq!(sale[ash], (0.0, 0.0), "nothing to pick to sell");
    let heap_before = sim.people().household(seller).expect("there").midden.ash_kg;
    for _ in 0..3 * 24 {
        sim.advance_minutes(60).expect("advances");
        assert_eq!(ash_carried_by(&sim, seller), 0.0, "nobody carries ash");
    }
    assert_eq!(ash_held(&sim, seller), 0.0, "none picked");
    assert!(
        sim.people().household(seller).expect("there").midden.ash_kg >= heap_before,
        "the heap only grows by what burns"
    );
    // A neighbour that fires bricks, and has no ash of its own to put in them, wants it: demand
    // on record at its review, worth what a kilogram saves it against digging clay.
    a_brickmaker(&mut sim, buyer);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, buyer));
    let (units, worth) = unmet(&sim, ash);
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, buyer));
    eprintln!(
        "ash wanted: {units:.1} kg at {worth:?} h a kg; the brickmaker keeps {:.0} bricks and {:.0} kg of ash",
        keep[good(&sim, "core:good/brick")],
        keep[ash]
    );
    assert!(units > 5.0, "the brickmaker's want of ash is on record");
    let worth = worth.expect("worth something");
    let picking = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, seller))[ash]
        .expect("the seller may pick its own heap");
    eprintln!("the seller picks it at {picking:.4} h a kg");
    assert!(
        picking < worth,
        "picking costs the seller less than the buyer would give"
    );
    let (sale, housed) =
        sim.with_ctx_for_tests(|pop, ctx| pop.salvage_for_sale_for_tests(ctx, seller));
    eprintln!(
        "the seller would pick to sell: {:?} (housed {housed})",
        sale[ash]
    );
    assert!(
        housed && sale[ash].0 > 0.0 && sale[ash].1 >= 5.0,
        "worth picking to sell"
    );
    // Lived on, the seller picks ash out of its own heap, offers it at its review and the
    // brickmaker buys it.
    let mut picked = false;
    let mut sold = None;
    for _ in 0..10 * 24 {
        sim.advance_minutes(60).expect("advances");
        picked |= ash_carried_by(&sim, seller) > 0.0 || ash_held(&sim, seller) > 0.0;
        let s = sim.people().polities[0].settlement;
        sold = sim.people().market(s).and_then(|m| {
            m.recent
                .iter()
                .find(|t| usize::from(t.good) == ash && t.seller == seller && t.buyer == buyer)
                .copied()
        });
        if sold.is_some() {
            break;
        }
    }
    assert!(picked, "the seller picked ash to sell");
    let sold = sold.expect("the brickmaker bought the seller's ash");
    eprintln!("sold {sold:?}");
    assert!(sold.units > 0.0);
    assert!(
        ash_held(&sim, buyer) > 0.0,
        "the buyer holds what it bought"
    );
}

/// The seller's ash picked to sell, lived hour by hour until the brickmaker has bought some or
/// `days` pass, calling `each` after every hour: whether it was bought.
fn live_until_sold(
    sim: &mut Sim,
    (seller, buyer): (PermanentId, PermanentId),
    days: u32,
    each: &mut dyn FnMut(&mut Sim),
) -> bool {
    let ash = good(sim, "core:good/ash");
    let goods = sim.rules().catalog.goods.clone();
    let name = |g: usize| goods[g].id.rsplit('/').next().unwrap_or_default();
    let mut said = String::new();
    for _ in 0..days * 24 {
        sim.advance_minutes(60).expect("advances");
        each(sim);
        // What is offered of it, and what the buyer would go for first, said when it changes.
        let best = sim.with_ctx_for_tests(|pop, ctx| pop.purchase_for_tests(ctx, buyer, 5.0, 0.0));
        let row = |o: &civ_agents::market::Offer| {
            format!("{:.3} {}", o.price, name(usize::from(o.payment)))
        };
        let offers = &sim.people().household(seller).expect("there").offers;
        let of_it = offers.iter().filter(|o| usize::from(o.good) == ash);
        let now = format!(
            "{:.1} kg of ash held, for {:?}; the buyer would first buy {:?}",
            ash_held(sim, seller),
            of_it.map(row).collect::<Vec<_>>(),
            best.map(|b| name(b.0)),
        );
        if now != said {
            eprintln!("day {}: {now}", sim.now().day_index());
            said = now;
        }
        let s = sim.people().polities[0].settlement;
        if sim.people().market(s).is_some_and(|m| {
            m.recent
                .iter()
                .any(|t| usize::from(t.good) == ash && t.seller == seller && t.buyer == buyer)
        }) {
            return true;
        }
    }
    false
}

#[test]
fn nobody_picks_another_households_heap_or_a_tip_no_law_keeps_open() {
    let (mut sim, seller, buyer, other) = a_heap_of_ash();
    let ash = good(&sim, "core:good/ash");
    // The third household is housed and fed as the seller is, with no ash of its own; a tip lies
    // beside them with 500 kg of ash, opened by a law since ended.
    set_heap(&mut sim, other, 20.0, 0.0, Vec::new());
    let (provisions, firewood) = (
        good(&sim, "core:good/provisions"),
        good(&sim, "core:good/firewood"),
    );
    give(&mut sim, other, provisions, 400.0);
    give(&mut sim, other, firewood, 300.0);
    let (law, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley, or this test shows nothing");
    set_tip(&mut sim, 500.0, 500.0, Vec::new());
    for l in sim.people_mut_for_tests().polities[0].laws.iter_mut() {
        if l.id == law {
            l.status = LawStatus::Superseded;
        }
    }
    a_brickmaker(&mut sim, buyer);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, buyer));
    assert!(
        unmet(&sim, ash).0 > 5.0,
        "the brickmaker's want is on record"
    );
    // Neither the third household nor the brickmaker has any ash it may pick: not the seller's
    // heap, and not the tip, whose law has ended. (The trace of ash their hearths leave on their
    // own heaps is set aside first, so what shows is only what they may pick elsewhere.)
    set_heap(&mut sim, other, 20.0, 0.0, Vec::new());
    set_heap(&mut sim, buyer, 20.0, 0.0, Vec::new());
    for h in [other, buyer] {
        let cost = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, h))[ash];
        assert_eq!(cost, None, "no ash {h} may pick");
        let place = sim.with_ctx_for_tests(|pop, ctx| pop.pick_place_for_tests(ctx, h, ash));
        assert!(place.is_none(), "{h} has no place to pick ash");
    }
    let heap = |sim: &Sim| sim.people().household(seller).expect("there").midden.ash_kg;
    let mut low = heap(&sim);
    let sold = live_until_sold(&mut sim, (seller, buyer), 16, &mut |sim| {
        // Only the seller's own people take ash out of its heap; nobody touches the tip.
        for h in [other, buyer] {
            assert_eq!(ash_carried_by(sim, h), 0.0, "{h} carries no ash");
        }
        assert_eq!(
            ash_held(sim, other),
            0.0,
            "the third household holds no ash"
        );
        let t = sim.people().polities[0]
            .tips
            .iter()
            .find(|t| t.id == tip.id)
            .expect("the tip");
        assert_eq!(t.ash_kg, 500.0, "the tip's ash lies as it was");
        let now = heap(sim);
        if now < low {
            assert!(
                ash_carried_by(sim, seller) > 0.0 || ash_held(sim, seller) > 0.0,
                "what left the seller's heap went to the seller"
            );
        }
        low = low.min(now);
    });
    // The owner picks its own heap and sells; the others buy or leave it.
    assert!(sold, "the seller sold its ash");
    assert!(ash_held(&sim, buyer) > 0.0);
}

/// Household `h`'s heap carried today to `at`, as a law clearing middens has it carried (it
/// counts as lying there for the law's days): kept there as long as a test calls this.
fn heap_carried_to(sim: &mut Sim, h: PermanentId, at: (f32, f32)) {
    let today = sim.now().day_index();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.midden.carried = today;
            x.midden.site = at;
        }
    }
}

#[test]
fn picking_to_sell_counts_its_hours_and_walk_and_a_heap_too_far_off_is_left() {
    let (mut sim, seller, buyer, _) = a_heap_of_ash();
    let ash = good(&sim, "core:good/ash");
    let people = sim.rules().people.clone();
    let (sort, carry, walk_ms, margin) = (
        people.midden.sort_kg_h,
        people.household.carry_kg,
        people.nav.tobler_ms(0.0),
        people.market.margin,
    );
    let pick_def = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.behavior == civ_agents::params::Behavior::Pick && a.picks == Some(ash))
        .expect("picking ash");
    let max_walk = f64::from(sim.rules().catalog.activities[pick_def].max_walk_minutes);
    a_brickmaker_with_clay(&mut sim, buyer, 3000.0);
    // It has food to spare, beyond the year's it keeps, to pay with: the seller has firewood for
    // weeks, keeps three days of it and takes no more.
    let can_pay = |sim: &mut Sim, buyer: PermanentId| {
        let provisions = good(sim, "core:good/provisions");
        give(sim, buyer, provisions, 4000.0);
        let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, buyer));
        assert!(keep[provisions] < 3000.0, "it has food to pay with");
    };
    can_pay(&mut sim, buyer);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, buyer));
    let worth = unmet(&sim, ash).1.expect("the brickmaker's want");
    // The seller's heap was carried off under a law clearing middens, `metres` east of home.
    let home = sim.people().household(seller).expect("there").home;
    // Of the eight ways from home, the first where dry ground `metres` off lies within the
    // settlement's walking field, so someone could walk out to the heap there.
    let carried_to = |sim: &mut Sim, metres: f32| -> (f32, f32) {
        let map = sim.map().clone();
        let at = (0..8)
            .map(|k| {
                let a = std::f32::consts::FRAC_PI_4 * k as f32;
                (home.0 + metres * a.cos(), home.1 + metres * a.sin())
            })
            .find(|&at| {
                let cell = civ_agents::population::cell_of(&map, at);
                if map.water[cell] != WATER_LAND {
                    return false;
                }
                heap_carried_to(sim, seller, at);
                sim.with_ctx_for_tests(|pop, ctx| pop.pick_place_for_tests(ctx, seller, ash))
                    .is_some()
            })
            .unwrap_or_else(|| panic!("no ground {metres} m off within the walking field"));
        heap_carried_to(sim, seller, at);
        at
    };
    let at = carried_to(&mut sim, 200.0);
    // Its own cost of a kilogram: the sorting at ash's half share of the heap, and the walk there
    // and back over a load.
    let walk_h = |at: (f32, f32)| {
        f64::from(at.0 - home.0).hypot(f64::from(at.1 - home.1)) / walk_ms / 3600.0
    };
    let lying = |sim: &Sim| {
        let x = sim.people().household(seller).expect("there");
        (x.midden.ash_kg, x.midden.kg + x.midden.inert_kg())
    };
    let cost = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, seller))[ash]
            .expect("its own heap")
    };
    let (kg, total) = lying(&sim);
    let expected = 1.0 / (sort * kg / total) + 2.0 * walk_h(at) / carry.min(kg);
    let c = cost(&mut sim);
    eprintln!("200 m off: {c:.4} h a kg against the buyer's {worth:.4}");
    assert!((c - expected).abs() < 1e-9, "{c} against {expected}");
    assert!(
        c * (1.0 + margin) < worth,
        "worth picking to sell this near"
    );
    // Lived on, a member of the seller walks out to the heap, sorts it and walks home: the
    // minutes of each are counted as picking's, and what it carries is what its sorting brings.
    let before = sim.people().time_use.clone();
    let pick_i = civ_agents::params::Behavior::ALL
        .iter()
        .position(|&b| b == civ_agents::params::Behavior::Pick)
        .expect("a behaviour");
    let mut trip: Option<(PermanentId, Vec<civ_agents::person::Step>)> = None;
    for _ in 0..16 * 24 * 12 {
        heap_carried_to(&mut sim, seller, at);
        sim.advance_minutes(5).expect("advances");
        trip = sim
            .people()
            .people
            .iter()
            .find(|(_, p)| p.household == seller && usize::from(p.act.def) == pick_def)
            .map(|(_, p)| (p.id, p.act.steps.clone()));
        if trip.is_some() {
            break;
        }
    }
    let (who, steps) = trip.expect("someone of the seller went out to pick ash");
    let sold = live_until_sold(&mut sim, (seller, buyer), 16, &mut |sim| {
        heap_carried_to(sim, seller, at)
    });
    eprintln!("{who}'s trip: {steps:?}");
    let work: u32 = steps
        .iter()
        .filter_map(|s| match s {
            civ_agents::person::Step::Work { minutes } => Some(*minutes),
            _ => None,
        })
        .sum();
    assert!(
        matches!(steps.first(), Some(civ_agents::person::Step::Walk { to }) if f64::from(to.0 - at.0).hypot(f64::from(to.1 - at.1)) < 1.0),
        "out to the heap: {steps:?}"
    );
    assert!(work > 0, "it sorts there");
    let after = &sim.people().time_use;
    let worked = after.work[pick_i] - before.work[pick_i];
    let walked = after.walking_for[pick_i] - before.walking_for[pick_i];
    eprintln!("picking: {worked:.0} min sorting, {walked:.0} min walking");
    assert!(worked >= f64::from(work), "its sorting is counted");
    // Out 200 m and home again: at least that at the fastest pace on any slope (Tobler's, a
    // little downhill), and a level walk's 200 m out once more.
    let least = 2.0 * 200.0 / people.nav.tobler_ms(-0.05) / 60.0;
    assert!(
        walked >= least,
        "its walk is counted: {walked:.1} of {least:.1} min"
    );
    assert!(sold, "and the ash was sold");
    // With the heap carried so far off that the walk takes what the buyer would give, it is
    // left where it lies: by a seller whose buyer could pay as before, so only the walk differs.
    let (mut sim, seller, buyer, _) = a_heap_of_ash();
    a_brickmaker_with_clay(&mut sim, buyer, 3000.0);
    can_pay(&mut sim, buyer);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, buyer));
    let worth = unmet(&sim, ash).1.expect("the brickmaker's want");
    let (kg, total) = lying(&sim);
    let sorting = 1.0 / (sort * kg / total);
    let far_h = (worth / (1.0 + margin) - sorting) * carry.min(kg) / 2.0 * 1.25;
    let metres = (far_h * 3600.0 * walk_ms) as f32;
    eprintln!(
        "too far: {metres:.0} m, {:.0} min against {max_walk} min",
        far_h * 60.0
    );
    assert!(
        far_h * 60.0 < max_walk,
        "within the walk picking goes, so its cost decides"
    );
    let at = carried_to(&mut sim, metres);
    let c = cost(&mut sim);
    assert!(
        c * (1.0 + margin) > worth,
        "{c} a kg is more than the buyer gives"
    );
    for _ in 0..3 * 24 {
        heap_carried_to(&mut sim, seller, at);
        sim.advance_minutes(60).expect("advances");
        assert_eq!(ash_carried_by(&sim, seller), 0.0, "nobody walks out for it");
    }
    assert_eq!(ash_held(&sim, seller), 0.0);
}

#[test]
fn every_kilogram_of_ash_picked_to_sell_is_accounted_for_and_the_world_saves_and_loads_exactly() {
    let (mut sim, seller, buyer, _) = a_heap_of_ash();
    let ash = good(&sim, "core:good/ash");
    // Until most of the settlement's payments settle in one good its people, short of food till the
    // harvest, ask for food alone, which nobody has to spare: a brickmaker buys then of nobody.
    let settlement = sim.people().polities[0].settlement;
    let money = |sim: &Sim| {
        let rules = &sim.rules().people.market;
        sim.people().money_of(Some(settlement), rules)
    };
    for _ in 0..30 {
        if money(&sim).is_some() {
            break;
        }
        sim.advance_minutes(DAY).expect("advances");
    }
    let pays_in = money(&sim).expect("a good most payments settle in");
    a_brickmaker(&mut sim, buyer);
    give(&mut sim, buyer, pays_in, 1500.0);
    let keeps = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, buyer))[pays_in];
    assert!(keeps < 1400.0, "it can spare some: it keeps {keeps} kg");
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, buyer));
    let n = sim.rules().catalog.goods.len();
    let (lying0, entered0) = ash_ledger(&sim);
    let (held0, flows0) = (sim.people().goods_held(), sim.people().flows());
    // What the seller has brought into its store by picking, kilograms.
    let got = |sim: &Sim| {
        sim.people()
            .household(seller)
            .expect("there")
            .flows
            .get(civ_agents::person::Flow::Got, ash)
    };
    let mut carried = None;
    let mut worst = 0.0f64;
    let sold = live_until_sold(&mut sim, (seller, buyer), 16, &mut |sim| {
        // What lies outside the stores changes only by what burning adds and picking takes into
        // a store, to the precision a carried load is kept in.
        let (lying, entered) = ash_ledger(sim);
        let gap = (lying - lying0) - (entered - entered0);
        worst = worst.max(gap.abs());
        assert!(gap.abs() < 1e-4, "ash outside the stores off by {gap} kg");
        // And every store's ash by its flows: picked as got, sold as given and received.
        let gaps = civ_agents::population::unaccounted(
            n,
            (&held0, &flows0),
            (&sim.people().goods_held(), &sim.people().flows()),
        );
        assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
        if carried.is_none() && got(sim) > 0.0 {
            carried = Some(sim.now());
        }
    });
    eprintln!("ash ledger: worst gap {worst:e} kg; first picked by {carried:?}");
    assert!(
        carried.is_some(),
        "the seller picked ash and carried it home"
    );
    assert!(sold, "and sold it");
    // The trade moved ash from the seller's store to the buyer's, kilogram for kilogram.
    let transfers = sim.people().transfers.clone();
    let moved = transfers.get(Channel::Barter, ash) + transfers.get(Channel::Sale, ash);
    let buyer_got = sim
        .people()
        .household(buyer)
        .expect("there")
        .flows
        .get(civ_agents::person::Flow::Received, ash);
    let seller_gave = sim
        .people()
        .household(seller)
        .expect("there")
        .flows
        .get(civ_agents::person::Flow::Given, ash);
    eprintln!("moved {moved} kg; the buyer received {buyer_got}, the seller gave {seller_gave}");
    assert!(buyer_got > 0.0 && (buyer_got - seller_gave).abs() < 1e-9);
    assert!((moved - buyer_got).abs() < 1e-9);
}

#[test]
fn a_world_with_salvage_picked_to_sell_on_the_way_saves_and_loads_exactly() {
    let (mut sim, seller, buyer, _) = a_heap_of_ash();
    a_brickmaker_with_clay(&mut sim, buyer, 3000.0);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_offers_for_tests(ctx, buyer));
    let ash = good(&sim, "core:good/ash");
    let pick_def = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.behavior == civ_agents::params::Behavior::Pick && a.picks == Some(ash))
        .expect("picking ash");
    // The heap lies 200 m off, where a law clearing middens had it carried, so the load is
    // walked home.
    let home = sim.people().household(seller).expect("there").home;
    let map = sim.map().clone();
    let at = (0..8)
        .map(|k| {
            let a = std::f32::consts::FRAC_PI_4 * k as f32;
            (home.0 + 200.0 * a.cos(), home.1 + 200.0 * a.sin())
        })
        .find(|&at| {
            if map.water[civ_agents::population::cell_of(&map, at)] != WATER_LAND {
                return false;
            }
            heap_carried_to(&mut sim, seller, at);
            sim.with_ctx_for_tests(|pop, ctx| pop.pick_place_for_tests(ctx, seller, ash))
                .is_some()
        })
        .expect("ground 200 m off within the walking field");
    // Lived on to the minute someone of the seller is out picking ash to sell, then on to the
    // minute they carry it home, and saved at each: the loaded world is the same in every
    // section and goes on alike for a day.
    let picking = |sim: &Sim| {
        sim.people()
            .people
            .iter()
            .any(|(_, p)| p.household == seller && usize::from(p.act.def) == pick_def)
    };
    let mut found = false;
    for _ in 0..16 * 24 * 12 {
        heap_carried_to(&mut sim, seller, at);
        sim.advance_minutes(5).expect("advances");
        if picking(&sim) {
            found = true;
            break;
        }
    }
    assert!(found, "someone of the seller goes out to pick ash to sell");
    saves_and_goes_on_alike(&mut sim, 1);
    let mut carrying = false;
    for _ in 0..120 {
        sim.advance_minutes(1).expect("advances");
        if ash_carried_by(&sim, seller) > 0.0 {
            carrying = true;
            break;
        }
    }
    assert!(carrying, "and carries it home");
    saves_and_goes_on_alike(&mut sim, DAY);
}
