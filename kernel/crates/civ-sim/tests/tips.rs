//! Refuse carried to a tip (M11f, second part; ADR-0038 §3): passing the law opens one tip at
//! least its distance from every open well, spring, stream and home, or none where no place
//! qualifies, and then nobody carries; under it a household carries its heap there, and the heap's
//! decaying share, its ash and its load of a disease arrive whole; what lies at a tip washes and
//! seeps toward the water by the same links as a heap at the same place, and none of it reaches a
//! well above it or beyond reach; a heap grown large beside another's home raises `heaps_near`;
//! without the law nobody tips; and a world with a tip saves and loads exactly.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::contagion::{How, Node};
use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome as Decided, PolicyKind, Tip, TipDef};
use civ_agents::population::{WellWeighed, cell_of};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::wells::WellState;
use civ_sim::{NewWorld, Sim, persist};
use civ_world::{WATER_LAND, WATER_RIVER};

const PRESET: &str = "core:worldgen/river_valley";
const CHOLERA: &str = "core:disease/cholera";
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

/// A village of world `seed` with a fixed identity, as the contagion target's.
fn village(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Wellfield".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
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

/// The content's terms for a tip.
fn tip_def(sim: &Sim) -> TipDef {
    sim.rules()
        .catalog
        .policies
        .iter()
        .find_map(|d| d.tip)
        .expect("the core content carries refuse to a tip")
}

/// The index of cholera in the catalog.
fn cholera(sim: &Sim) -> u16 {
    let i = sim
        .rules()
        .catalog
        .disease_index(CHOLERA)
        .expect("cholera is content");
    u16::try_from(i).expect("few diseases")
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

/// The nearest open well, spring, stream cell and home of anyone to `at`, metres, each.
fn clearances(sim: &Sim, at: (f32, f32)) -> [f64; 4] {
    let (ax, ay) = (f64::from(at.0), f64::from(at.1));
    let dist = |p: (f32, f32)| (f64::from(p.0) - ax).hypot(f64::from(p.1) - ay);
    let map = sim.map();
    let size = f64::from(map.cell_size_m);
    let centre = |cell: usize| {
        let (x, y) = (cell % map.width as usize, cell / map.width as usize);
        (
            ((x as f64 + 0.5) * size) as f32,
            ((y as f64 + 0.5) * size) as f32,
        )
    };
    let wells = sim
        .land()
        .wells
        .list
        .iter()
        .filter(|w| w.is_open())
        .map(|w| dist(w.rect.centre_m()))
        .fold(f64::INFINITY, f64::min);
    let springs = sim
        .land()
        .water
        .aquifer
        .seep
        .iter()
        .flatten()
        .map(|&(c, _)| dist(centre(c as usize)))
        .fold(f64::INFINITY, f64::min);
    let streams = (0..map.water.len())
        .filter(|&c| map.water[c] == WATER_RIVER)
        .map(|c| dist(centre(c)))
        .fold(f64::INFINITY, f64::min);
    let homes = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| !x.members.is_empty())
        .map(|(_, x)| dist(x.home))
        .fold(f64::INFINITY, f64::min);
    [wells, springs, streams, homes]
}

#[test]
fn under_the_law_households_carry_their_heaps_to_a_tip_clear_of_the_water_and_the_homes() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let def = tip_def(&sim);
    // Where the content's terms find its place, asked before it opens: once open, its own
    // ground is taken (ADR-0038's amendment of 2026-11-18).
    let sited =
        sim.with_ctx_for_tests(|pop, ctx| pop.tip_site_for_tests(ctx, pop.polities[0].settlement));
    let (law, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley, or this test shows nothing");
    // The tip stands more than the law's distance from every source and every home, on land.
    let [wells, springs, streams, homes] = clearances(&sim, tip.place);
    let from = f64::from(def.from_m);
    eprintln!(
        "the tip lies {wells:.0} m from a well, {springs:.0} m from a spring, {streams:.0} m from \
         a stream and {homes:.0} m from a home"
    );
    for (what, d) in [
        ("well", wells),
        ("spring", springs),
        ("stream", streams),
        ("home", homes),
    ] {
        assert!(d >= from, "the tip lies {d:.1} m from a {what}");
    }
    assert_eq!(sim.map().water[cell_of(sim.map(), tip.place)], WATER_LAND);
    assert_eq!(
        (tip.kg, tip.ash_kg, tip.opened),
        (0.0, 0.0, sim.now().day_index())
    );
    assert_eq!(
        sited,
        Some(tip.place),
        "the place is chosen once, as the content's terms find it"
    );

    // One household's heap, carried there by hand: its decaying share, its ash and its load of a
    // disease arrive whole, and the heap is empty.
    let households = our_households(&sim);
    let h = households[0];
    let d = cholera(&sim);
    let (now, params) = (sim.now(), sim.rules().people.midden.clone());
    let carrier = {
        let pop = sim.people_mut_for_tests();
        pop.contagion.add(Node::Midden(h), d, 500.0);
        let (_, x) = pop
            .households
            .iter_mut()
            .find(|(_, x)| x.id == h)
            .expect("the household");
        x.midden.ash_kg += 3.25;
        x.members[0]
    };
    let x = sim.people().household(h).expect("there");
    let (kg, ash) = (
        x.midden.at_time(now, x.members.len(), &params),
        x.midden.ash_kg,
    );
    assert!(kg > 0.0 && ash > 0.0, "{kg} kg, {ash} kg of ash");
    sim.with_ctx_for_tests(|pop, ctx| pop.carry_midden_for_tests(ctx, carrier, tip.place));
    let x = sim.people().household(h).expect("there");
    assert_eq!((x.midden.kg, x.midden.ash_kg), (0.0, 0.0));
    assert_eq!(x.midden.tipped, now.day_index());
    let t = &sim.people().polities[0].tips[0];
    assert_eq!(
        (t.kg, t.ash_kg),
        (kg, ash),
        "what left the heap lies at the tip"
    );
    assert_eq!(t.households, vec![h]);
    let c = &sim.people().contagion;
    assert_eq!(c.load(Node::Midden(h), d), 0.0);
    assert_eq!(c.load(Node::Tip(t.id), d), 500.0);
    assert!(c.moves.iter().any(|m| m.how == How::Carried
        && m.from == Node::Midden(h)
        && m.to == Node::Tip(t.id)
        && m.amount == 500.0));
    // Carried from anywhere but the tip, nothing moves.
    let other = households[1];
    let (before, member) = {
        let x = sim.people().household(other).expect("there");
        (x.midden.clone(), x.members[0])
    };
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.carry_midden_for_tests(ctx, member, (tip.place.0 + 500.0, tip.place.1))
    });
    assert_eq!(sim.people().household(other).expect("there").midden, before);

    // Lived on, households carry their own: each that carried is on the tip's roll, and the tip
    // holds more than the one heap carried by hand. A law clearing middens in force beside it
    // asks nothing of them: the tip's supersedes it.
    let middens = a_law(&mut sim, PolicyKind::ClearMiddens);
    sim.advance_minutes(6 * DAY).expect("advances");
    let m = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == middens)
        .expect("the law");
    assert_eq!(m.compliance.broken, 0, "the tip's law asks instead");
    assert!(
        households.iter().all(|&x| sim
            .people()
            .household(x)
            .is_some_and(|x| x.midden.carried < 0)),
        "nobody carried a heap from the water instead of to the tip"
    );
    let tipped: Vec<PermanentId> = households
        .iter()
        .copied()
        .filter(|&x| {
            x != h
                && sim
                    .people()
                    .household(x)
                    .is_some_and(|x| x.midden.tipped >= 0)
        })
        .collect();
    let t = &sim.people().polities[0].tips[0];
    let l = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("the law");
    eprintln!(
        "{} of {} households carried their heaps; the tip holds {:.1} kg, {:.2} of it ash; {} \
         household-days broke it",
        tipped.len() + 1,
        households.len(),
        t.kg + t.ash_kg,
        t.ash_kg,
        l.compliance.broken
    );
    assert!(
        !tipped.is_empty(),
        "a household carried its heap to the tip"
    );
    for x in &tipped {
        assert!(
            t.households.binary_search(x).is_ok(),
            "{x} is on the tip's roll"
        );
    }
    assert!(t.kg > kg && t.ash_kg >= ash);
    // The services words say where the tip is and what lies in it.
    let polity = sim.people().polities[0].clone();
    let words = civ_sim::frames::government::services_words(&sim, &polity);
    eprintln!("{words:?}");
    assert!(
        words
            .iter()
            .any(|w| w.starts_with("The tip ") && w.contains(" of it ash, from ")),
        "{words:?}"
    );
    assert!(
        words
            .iter()
            .any(|w| w.starts_with("Refuse to the tip: broken "))
    );
    saves_and_goes_on_alike(&mut sim, DAY);
}

#[test]
fn where_no_place_qualifies_no_tip_opens_and_nobody_carries() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    // A distance no ground in the valley clears.
    for d in &mut sim.rules_mut_for_tests().expect("rules").catalog.policies {
        if let Some(t) = d.tip.as_mut() {
            t.from_m = 1000.0;
        }
    }
    let (law, tip) = the_law_passed(&mut sim);
    assert!(tip.is_none(), "no tip opened: {tip:?}");
    assert!(sim.people().polities.iter().all(|p| p.tips.is_empty()));
    sim.advance_minutes(6 * DAY).expect("advances");
    assert!(
        sim.people()
            .households
            .iter()
            .all(|(_, x)| x.midden.tipped < 0),
        "nobody carried"
    );
    assert!(
        !sim.people()
            .contagion
            .moves
            .iter()
            .any(|m| m.how == How::Carried)
    );
    let l = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("the law");
    assert_eq!(l.compliance.broken, 0, "a law with no tip asks nothing");
}

#[test]
fn without_the_law_nobody_tips() {
    let mut sim = world_with(5);
    sim.advance_minutes(10 * DAY).expect("advances");
    let pop = sim.people();
    assert!(pop.polities.iter().all(|p| p.tips.is_empty()));
    assert!(pop.households.iter().all(|(_, x)| x.midden.tipped < 0));
    assert!(
        !pop.contagion
            .loads
            .keys()
            .any(|(n, _)| matches!(n, Node::Tip(_)))
    );
}

#[test]
fn a_heap_grown_large_beside_another_home_raises_heaps_near() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let def = tip_def(&sim);
    let households = our_households(&sim);
    // A household with another's home within reach of its own.
    let near = |sim: &Sim, h: PermanentId| {
        let home = sim.people().household(h).expect("there").home;
        sim.people().households.iter().any(|(_, o)| {
            o.id != h
                && !o.members.is_empty()
                && f64::from(o.home.0 - home.0).hypot(f64::from(o.home.1 - home.1))
                    <= f64::from(def.heap_near_m)
        })
    };
    let h = households
        .iter()
        .copied()
        .find(|&h| near(&sim, h))
        .expect("homes stand close, or this test shows nothing");
    let raised = |sim: &mut Sim| {
        let list = households.clone();
        sim.with_ctx_for_tests(|pop, ctx| pop.heaps_near_for_tests(ctx, &list))
    };
    assert!(
        !raised(&mut sim).contains(&h),
        "a young heap raises nothing"
    );
    // Its ash alone past the content's size counts.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.midden.ash_kg = f64::from(def.heap_kg) + 1.0;
        }
    }
    assert!(raised(&mut sim).contains(&h));
}

/// Lives on to `minute` past the next midnight.
fn to_morning(sim: &mut Sim, minute: i64) {
    let rest = DAY - sim.now().minutes().rem_euclid(DAY) + minute;
    sim.advance_minutes(rest).expect("advances");
}

/// A village of world 6 with one household's well dug and open, as the contagion target's: the
/// well, at about eight in the morning.
fn an_open_well() -> (Sim, PermanentId) {
    let mut sim = village(6);
    let well = 'found: {
        for _ in 0..12 {
            to_morning(&mut sim, 8 * 60);
            if let Some(w) = sim
                .land()
                .wells
                .list
                .iter()
                .find(|w| w.state == WellState::Digging)
            {
                break 'found w.id;
            }
            let all: Vec<PermanentId> = sim
                .people()
                .households
                .iter()
                .filter(|(_, x)| !x.members.is_empty())
                .map(|(_, x)| x.id)
                .collect();
            for h in all {
                let weighed = sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, h));
                if let WellWeighed::Begun { .. } = weighed {
                    break 'found sim.land().wells.list.last().expect("begun").id;
                }
            }
            sim.advance_minutes(10 * DAY).expect("lives");
        }
        panic!("no household began a well");
    };
    let w = *sim.land().wells.get(well).expect("the well");
    let p = sim.land().patches.of_cell(w.cell as usize, sim.map().width);
    let floor = f64::from(w.ground_m) - f64::from(w.target_m);
    sim.land_mut_for_tests().water.heads[p] = floor + 2.0;
    let def = &sim.rules().catalog.wells[w.system];
    let h_per_m = def.h_per_m(sim.rules().people.digging.h_per_m3);
    let hours = f64::from(w.target_m - w.depth_m) * h_per_m + 0.5;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_for_tests(ctx, well, hours));
    assert!(sim.land().wells.get(well).expect("the well").is_open());
    (sim, well)
}

/// A tip of the first polity at `place` holding `doses` of `disease`: its id.
fn a_tip_at(sim: &mut Sim, place: (f32, f32), disease: u16, doses: f64) -> PermanentId {
    let id = sim.allocate_id_for_tests();
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    pop.polities[0].tips.push(Tip {
        id,
        law: id,
        opened: day,
        place,
        kg: 100.0,
        ash_kg: 10.0,
        households: Vec::new(),
        discards: Vec::new(),
        covered_kg: 0.0,
    });
    pop.contagion.add(Node::Tip(id), disease, doses);
    id
}

#[test]
fn a_tip_washes_and_seeps_to_the_well_below_it_as_a_heap_would_and_nowhere_else() {
    let (mut sim, well) = an_open_well();
    let d = cholera(&sim);
    let params = sim.rules().land.contamination.clone();
    let reach = params.runoff_radius_m.min(params.link_radius_m);
    let farthest = params.runoff_radius_m.max(params.link_radius_m);
    let w = *sim.land().wells.get(well).expect("the well");
    let (wx, wy) = w.rect.centre_m();
    let ground = f64::from(w.ground_m);
    // A household whose heap, at home, lies within reach of the well and no lower.
    let above = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| !x.members.is_empty() && x.midden.carried < 0)
        .filter_map(|x| {
            let dist = f64::from(wx - x.home.0)
                .hypot(f64::from(wy - x.home.1))
                .max(1.0);
            let drop = f64::from(sim.map().elevation[cell_of(sim.map(), x.home)]) - ground;
            (dist <= reach && drop >= 0.0).then_some((x.id, x.home, dist))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .expect("a heap within reach above the well");
    let (h, home, _) = above;
    // Land cells within reach of the well but below its mouth, and beyond every link's reach.
    let map = sim.map();
    let size = f64::from(map.cell_size_m);
    let cells: Vec<((f32, f32), f64, f64)> = (0..map.water.len())
        .filter(|&c| map.water[c] == WATER_LAND)
        .map(|c| {
            let (x, y) = (c % map.width as usize, c / map.width as usize);
            let at = (
                ((x as f64 + 0.5) * size) as f32,
                ((y as f64 + 0.5) * size) as f32,
            );
            let dist = f64::from(wx - at.0).hypot(f64::from(wy - at.1));
            (at, dist, f64::from(map.elevation[c]) - ground)
        })
        .collect();
    let below = cells
        .iter()
        .filter(|c| c.1 <= reach && c.2 < -0.5)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|c| c.0);
    let beyond = cells
        .iter()
        .filter(|c| c.1 > farthest + size && c.1 < farthest + 4.0 * size && c.2 >= 0.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|c| c.0)
        .expect("land above the well beyond reach");
    // A load on the heap at home and as much on a tip at the same place, and on tips below the
    // well and beyond reach of it, on a wet day.
    sim.people_mut_for_tests()
        .contagion
        .add(Node::Midden(h), d, 1000.0);
    let beside = a_tip_at(&mut sim, home, d, 1000.0);
    let low = below.map(|at| a_tip_at(&mut sim, at, d, 1000.0));
    let far = a_tip_at(&mut sim, beyond, d, 1000.0);
    sim.land_mut_for_tests().water.last_surplus_mm = 20.0;
    let day = sim.now().day_index();
    sim.with_ctx_for_tests(|pop, ctx| pop.contagion_day_for_tests(ctx));
    let c = &sim.people().contagion;
    let today: Vec<_> = c.moves.iter().filter(|m| m.day == day).collect();
    // What leaves the tip goes where the heap's goes, in the same amounts.
    let from = |n: Node| {
        let mut v: Vec<(u8, Node, f64)> = today
            .iter()
            .filter(|m| m.from == n)
            .map(|m| (m.how.code(), m.to, m.amount))
            .collect();
        v.sort_by_key(|a| (a.0, a.1));
        v
    };
    let (heap, tip) = (from(Node::Midden(h)), from(Node::Tip(beside)));
    assert!(
        heap.iter()
            .any(|m| m.1 == Node::Well(well) && m.0 == How::Runoff.code()),
        "the heap washes into the well below it"
    );
    assert_eq!(heap.len(), tip.len(), "{heap:?} against {tip:?}");
    for (a, b) in heap.iter().zip(&tip) {
        assert_eq!((a.0, a.1), (b.0, b.1));
        assert!((a.2 - b.2).abs() < 1e-9, "{a:?} against {b:?}");
    }
    let held = |n: Node| c.load(n, d);
    assert!((held(Node::Midden(h)) - held(Node::Tip(beside))).abs() < 1e-9);
    let transit = |n: Node| {
        let mut v: Vec<(i64, Node, f64)> = c
            .transit
            .iter()
            .filter(|t| t.from == n)
            .map(|t| (t.arrives, t.to, t.amount))
            .collect();
        v.sort_by_key(|a| (a.0, a.1));
        v
    };
    assert_eq!(
        transit(Node::Midden(h)).len(),
        transit(Node::Tip(beside)).len()
    );
    // None reaches the well from below it or beyond reach.
    let into_well = |n: Node| {
        today
            .iter()
            .any(|m| m.from == n && m.to == Node::Well(well))
            || c.transit
                .iter()
                .any(|t| t.from == n && t.to == Node::Well(well))
    };
    if let Some(low) = low {
        assert!(!into_well(Node::Tip(low)), "nothing climbs to the well");
    } else {
        eprintln!("no land within reach lies below the well's mouth here");
    }
    assert!(
        !into_well(Node::Tip(far)),
        "nothing reaches the well from beyond reach"
    );
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// A tip all under earth (ADR-0038 §6's covering; research 12-10 §5.4: a covered stream stops being
/// reachable by runoff): on a wet day an open tip beside a well above it washes into the well,
/// and the same tip covered, at the same place and holding as much, washes nothing and keeps its
/// load but what seeps, which soaks toward the same wells as the open one's. Covered all but a
/// kilogram, it washes as an open one does.
#[test]
fn a_tip_under_earth_washes_off_in_no_rain_but_still_seeps() {
    let (mut sim, well) = an_open_well();
    let d = cholera(&sim);
    let params = sim.rules().land.contamination.clone();
    let reach = params.runoff_radius_m.min(params.link_radius_m);
    let w = *sim.land().wells.get(well).expect("the well");
    let (wx, wy) = w.rect.centre_m();
    let ground = f64::from(w.ground_m);
    // A home within reach of the well and no lower: the tips lie there.
    let home = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| !x.members.is_empty())
        .filter_map(|x| {
            let dist = f64::from(wx - x.home.0)
                .hypot(f64::from(wy - x.home.1))
                .max(1.0);
            let drop = f64::from(sim.map().elevation[cell_of(sim.map(), x.home)]) - ground;
            (dist <= reach && drop >= 0.0).then_some((x.home, dist))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a home within reach above the well")
        .0;
    let open = a_tip_at(&mut sim, home, d, 1000.0);
    let covered = a_tip_at(&mut sim, home, d, 1000.0);
    let almost = a_tip_at(&mut sim, home, d, 1000.0);
    for t in &mut sim.people_mut_for_tests().polities[0].tips {
        if t.id == covered {
            t.covered_kg = t.tipped_kg();
        } else if t.id == almost {
            t.covered_kg = t.tipped_kg() - 1.0;
        }
    }
    let tips = &sim.people().polities[0].tips;
    let of = |id: PermanentId| tips.iter().find(|t| t.id == id).expect("the tip");
    assert!(!of(open).covered() && of(covered).covered() && !of(almost).covered());
    assert_eq!(of(almost).open_kg(), 1.0);
    sim.land_mut_for_tests().water.last_surplus_mm = 20.0;
    let day = sim.now().day_index();
    sim.with_ctx_for_tests(|pop, ctx| pop.contagion_day_for_tests(ctx));
    let c = &sim.people().contagion;
    let washed = |n: Node| -> f64 {
        c.moves
            .iter()
            .filter(|m| m.day == day && m.from == n && m.how == How::Runoff)
            .map(|m| m.amount)
            .sum()
    };
    let into_well = |n: Node| {
        c.moves.iter().any(|m| {
            m.day == day && m.from == n && m.to == Node::Well(well) && m.how == How::Runoff
        })
    };
    assert!(
        into_well(Node::Tip(open)),
        "the open tip washes into the well"
    );
    assert!(washed(Node::Tip(open)) > 0.0);
    assert_eq!(
        washed(Node::Tip(covered)),
        0.0,
        "nothing washes from under earth"
    );
    assert!(
        (washed(Node::Tip(almost)) - washed(Node::Tip(open))).abs() < 1e-9,
        "a kilogram lying open leaves the tip open"
    );
    // The covered tip lost only what seeped: the open one, what washed off too.
    let wash = (params.wash_per_mm * 20.0).clamp(0.0, params.wash_max);
    let (kept, left) = (c.load(Node::Tip(covered), d), c.load(Node::Tip(open), d));
    assert!(wash > 0.0 && kept > left);
    assert!(
        (kept * (1.0 - wash) - left).abs() < 1e-6,
        "{kept} held under earth, {left} open"
    );
    // It still seeps: a decayed day's load less the day's seepage is what it keeps.
    let decay = sim.rules().catalog.diseases[usize::from(d)].decay_per_day;
    let decayed = 1000.0 * (1.0 - decay.clamp(0.0, 1.0));
    assert!(
        (kept - decayed * (1.0 - params.seep_per_day)).abs() < 1e-6,
        "{kept} of {decayed}"
    );
    let seeps = |n: Node| {
        let mut v: Vec<Node> = c
            .moves
            .iter()
            .filter(|m| m.day == day && m.from == n && m.how == How::Seep)
            .map(|m| m.to)
            .collect();
        v.sort();
        v
    };
    assert_eq!(seeps(Node::Tip(covered)), seeps(Node::Tip(open)));
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// A law covering the tip (ADR-0038 §6's covering): without it a heap tipped asks no covering and
/// lies open; passed, what lies open is asked covered at once, a cubic metre of loose refuse
/// (220 kg) taking 0.15 m³ of earth at the people's digging hours a cubic metre, and each heap
/// tipped after is asked as it comes; a household's people may work the covering at the tip, its
/// hours left what lies open; an hour's work covers its kilograms, given to the law, and once all
/// is covered the tip is covered and nothing is left to work, until the next heap comes. The
/// forecast charges each household its share of a year's covering at the rate refuse came. It
/// saves and loads exactly.
#[test]
fn under_a_law_covering_the_tip_what_comes_is_asked_covered_and_worked_under_earth() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (_, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley");
    let households = our_households(&sim);
    let carry = |sim: &mut Sim, h: PermanentId| -> f64 {
        let carrier = {
            let pop = sim.people_mut_for_tests();
            let (_, x) = pop
                .households
                .iter_mut()
                .find(|(_, x)| x.id == h)
                .expect("the household");
            x.midden.ash_kg += 5.0;
            x.members[0]
        };
        let before = sim.people().polities[0].tips[0].tipped_kg();
        sim.with_ctx_for_tests(|pop, ctx| pop.carry_midden_for_tests(ctx, carrier, tip.place));
        sim.people().polities[0].tips[0].tipped_kg() - before
    };
    // Without the law: what comes lies open, and nothing is asked.
    let first = carry(&mut sim, households[0]);
    assert!(first >= 5.0);
    let t = sim.people().polities[0].tips[0].clone();
    assert_eq!((t.covered_kg, t.open_kg()), (0.0, first));
    assert!(sim.people().polities[0].ways.is_empty());
    // Passed: what lies open is asked.
    let law = a_law(&mut sim, PolicyKind::CoverTip);
    sim.with_ctx_for_tests(|pop, ctx| pop.cover_passed_for_tests(ctx, 0, law));
    let def = sim
        .rules()
        .catalog
        .policies
        .iter()
        .find_map(|d| d.cover)
        .expect("the core covers tips");
    let per_kg = def.h_per_kg(sim.rules().people.digging.h_per_m3);
    assert!((per_kg - 0.15 / 220.0 * 8.0).abs() < 1e-8, "{per_kg}");
    let site = sim.people().polities[0]
        .way_site_of(law)
        .expect("its work's site");
    assert_eq!(site.work, Some(t.id));
    assert_eq!(site.cell, cell_of(sim.map(), tip.place) as u32);
    assert!((site.labour_h - first * per_kg).abs() < 1e-9);
    // A heap tipped after is asked as it comes.
    let second = carry(&mut sim, households[1]);
    let site = sim.people().polities[0].way_site_of(law).expect("site");
    assert!((site.labour_h - (first + second) * per_kg).abs() < 1e-9);
    // Someone who knows the law may work it at the tip: what lies open is left.
    let (h, person) = {
        let x = sim.people().household(households[2]).expect("there");
        (x.id, x.members[0])
    };
    let facts = sim
        .with_ctx_for_tests(|pop, ctx| pop.cover_facts_for_tests(ctx, h, person))
        .expect("the covering is open to them");
    assert_eq!((facts.way, facts.at), (t.id, tip.place));
    assert!((facts.left_h - (first + second) * per_kg).abs() < 1e-9);
    // Half the hours cover half of it; the rest covers it all.
    let all = (first + second) * per_kg;
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, h, t.id, all / 2.0));
    let t2 = sim.people().polities[0].tips[0].clone();
    assert!((t2.covered_kg - (first + second) / 2.0).abs() < 1e-6);
    assert!(!t2.covered());
    assert!((f64::from(sim.people().polities[0].way_given_by(law, h)) - all / 2.0).abs() < 1e-4);
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, h, t.id, all));
    let t3 = sim.people().polities[0].tips[0].clone();
    assert!(t3.covered(), "all of it under earth");
    assert!((f64::from(sim.people().polities[0].way_given_by(law, h)) - all).abs() < 1e-4);
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.cover_facts_for_tests(ctx, h, person))
            .is_none(),
        "nothing is left to cover"
    );
    // The forecast: a share of a year's covering at the rate refuse came, nothing of deaths
    // where nobody died.
    let days = (sim.now().day_index() - t.opened).max(30) as f64;
    let year_h = t3.tipped_kg() / days * 365.0 * per_kg;
    let fc = sim.with_ctx_for_tests(|pop, ctx| pop.cover_forecasts_for_tests(ctx, 0, &households));
    assert_eq!(fc.len(), households.len());
    for (hh, gain, cost) in fc {
        let kcal = sim.with_ctx_for_tests(|pop, ctx| pop.hour_kcal_for_tests(ctx, hh));
        assert_eq!(gain, 0.0);
        assert!(
            (cost - year_h / households.len() as f64 * kcal).abs() < 1e-6 * cost.max(1.0),
            "{cost}"
        );
    }
    saves_and_goes_on_alike(&mut sim, DAY);
    // The next heap leaves it open again.
    carry(&mut sim, households[0]);
    assert!(!sim.people().polities[0].tips[0].covered());
}

/// End to end (ADR-0038 §6's covering): in a village whose polity keeps an open tip under the
/// law carrying refuse there, cholera brought in kills one of its people and its people suspect
/// the water at a source; a review puts a covered tip before the gathering on that suspicion
/// (once clearing middens, which the same review would put first, is taken as in force), and the
/// gathering, sitting as people come to it, passes it; passing names the open tip as the
/// covering's site and asks its work. It saves and loads exactly.
#[test]
fn a_review_puts_a_covered_tip_before_the_gathering_where_an_open_tip_is_kept() {
    let mut sim = village(1);
    to_morning(&mut sim, 8 * 60);
    let (_, tip) = the_law_passed(&mut sim);
    assert!(tip.is_some(), "a tip opens in this valley");
    let d = cholera(&sim);
    let someone = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h)
        .find(|h| h.members.len() >= 3)
        .map(|h| h.members[0])
        .expect("a family");
    sim.plague(someone, CHOLERA).expect("brought");
    let died = |sim: &Sim| {
        sim.people()
            .sickness
            .episodes()
            .iter()
            .filter(|e| {
                e.disease == d && matches!(e.ended, Some((_, civ_agents::sickness::Outcome::Died)))
            })
            .count()
    };
    for _ in 0..90 {
        sim.advance_minutes(DAY).expect("lives");
        if died(&sim) > 0 && !sim.people().word.suspicions.is_empty() {
            break;
        }
    }
    eprintln!(
        "died of cholera: {}; suspicions held: {}",
        died(&sim),
        sim.people().word.suspicions.len()
    );
    let settlement = sim.people().polities[0].settlement;
    // Its people suspect the water at a source, as tallying the sick would have them do.
    let river = (0..sim.map().water.len())
        .find(|&c| sim.map().water[c] == WATER_RIVER)
        .expect("a river") as u32;
    let today = sim.now().day_index();
    let adults: Vec<PermanentId> = our_households(&sim)
        .into_iter()
        .filter_map(|h| sim.people().household(h).map(|x| x.members.clone()))
        .flatten()
        .collect();
    for &a in &adults {
        sim.people_mut_for_tests().word.suspect(
            a,
            civ_agents::uses::Place::Source(river),
            Default::default(),
            today,
        );
    }
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..48 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[0].gathering = None;
            // Another law proposed is taken as in force, so that the review weighs what is
            // left beside it rather than proposing it again.
            for l in &mut pop.polities[0].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::InForce;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[0].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::CoverTip => {
                proposed = Some(l);
                break;
            }
            Some(l) => eprintln!("proposed first: {:?} on {:?}", l.kind, l.issue),
            None => eprintln!("nothing proposed"),
        }
    }
    let law = proposed.expect("a covered tip proposed");
    assert_eq!(law.issue, IssueKind::SourceSuspected);
    // The gathering sits as people come to it, and passes it; passing names the open tip as the
    // covering's site and asks what lies open there covered.
    sim.people_mut_for_tests().every_adult_deliberates = false;
    let mut decided = None;
    for _ in 0..30 {
        sim.advance_minutes(DAY).expect("lives");
        let l = sim.people().polities[0]
            .laws
            .iter()
            .find(|l| l.id == law.id)
            .cloned()
            .expect("the law");
        if l.outcome.is_some() {
            decided = Some(l);
            break;
        }
    }
    let l = decided.expect("the gathering decided it");
    eprintln!(
        "decided {:?}: eligible {}, (present, for, against) {:?}",
        l.outcome,
        l.eligible,
        l.counts()
    );
    assert_eq!(l.outcome, Some(Decided::Passed));
    assert_eq!(l.status, LawStatus::InForce);
    let p = &sim.people().polities[0];
    let site = p.way_site_of(law.id).expect("the covering's site");
    let t = p
        .tips
        .iter()
        .find(|t| Some(t.id) == site.work)
        .expect("the open tip");
    let def = sim
        .rules()
        .catalog
        .policies
        .iter()
        .find_map(|d| d.cover)
        .expect("the core covers tips");
    let per_kg = def.h_per_kg(sim.rules().people.digging.h_per_m3);
    // Asked: what lay open when it passed and every load since, which is all ever tipped there.
    assert!(t.tipped_kg() > 0.0, "refuse was carried there");
    assert!(
        (site.labour_h - t.tipped_kg() * per_kg).abs() < 1e-6,
        "asked {} h for {} kg tipped",
        site.labour_h,
        t.tipped_kg()
    );
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// A tip takes ground (ADR-0038's amendment of 2026-11-18): passing the law opens a tip whose
/// footprint, two square metres for each of its settlement's people (12-10 §2.5's hectare for a
/// town of 5,000), is the land's, a square about its place; nothing may be built or laid out
/// on it, though the same ground without the tip is clear; and the world saves and loads with it
/// exactly.
#[test]
fn a_tip_opened_takes_its_ground_and_nothing_may_be_built_on_it() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let settlement = sim.people().polities[0].settlement;
    let people: usize = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(settlement))
        .map(|h| h.members.len())
        .sum();
    let (_, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley");
    let ground = sim.land().tips.list.clone();
    assert_eq!(ground.len(), 1);
    let g = ground[0];
    assert_eq!(g.id, tip.id);
    let side_cm = civ_agents::population::Population::tip_side_m(people) * 100.0;
    assert!(
        (f64::from(g.rect.w) - side_cm).abs() <= 1.0,
        "{g:?} for {people}"
    );
    assert_eq!(g.rect.w, g.rect.h, "a square");
    let centre = (
        (g.rect.x + g.rect.w / 2) as f32 / 100.0,
        (g.rect.y + g.rect.h / 2) as f32 / 100.0,
    );
    assert!((centre.0 - tip.place.0).abs() < 0.02 && (centre.1 - tip.place.1).abs() < 0.02);
    assert!(
        (f64::from(g.rect.w) * f64::from(g.rect.h) / 1e4
            - civ_agents::population::TIP_M2_PER_PERSON * people as f64)
            .abs()
            < 1.0,
        "two square metres a person"
    );
    // A plot on it is refused; on the same ground with no tip it would be clear.
    let plot = civ_land::RectCm {
        x: g.rect.x + 10,
        y: g.rect.y + 10,
        w: 200,
        h: 200,
    };
    assert!(!civ_agents::build::plot_clear(
        sim.land(),
        sim.map(),
        sim.nav(),
        &plot
    ));
    let mut bare = sim.land().clone();
    bare.tips.list.clear();
    assert!(civ_agents::build::plot_clear(
        &bare,
        sim.map(),
        sim.nav(),
        &plot
    ));
    saves_and_goes_on_alike(&mut sim, DAY);
    assert_eq!(sim.land().tips.list, ground);
}

/// A home is not sited on a tip's ground (ADR-0038's amendment of 2026-11-18): where a
/// household would build, the ground taken by a tip there, its home is sited off it.
#[test]
fn a_home_is_sited_off_a_tip_s_ground() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let h = our_households(&sim)[0];
    let site = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.home_site_for_tests(ctx, h))
            .expect("clear ground")
            .0
    };
    let first = site(&mut sim);
    // A tip's ground, thirty metres square, over where it would build.
    let rect = civ_land::RectCm {
        x: (first.0 * 100.0) as i32 - 1500,
        y: (first.1 * 100.0) as i32 - 1500,
        w: 3000,
        h: 3000,
    };
    let id = sim.allocate_id_for_tests();
    sim.land_mut_for_tests()
        .tips
        .list
        .push(civ_land::tips::TipGround { id, rect });
    let then = site(&mut sim);
    let (x, y) = ((then.0 * 100.0) as i32, (then.1 * 100.0) as i32);
    assert!(
        !(x >= rect.x && x <= rect.x + rect.w && y >= rect.y && y <= rect.y + rect.h),
        "sited at {then:?}, on the tip's ground about {first:?}"
    );
}

/// The observer sees a tip's ground (wire 1.113): the water frame lists each tip that took
/// ground, its rectangle in metres, what was tipped and lies open, whether it is all under earth,
/// and its words; the frame's revision moves when a heap is tipped there.
#[test]
fn the_observer_sees_a_tip_s_ground_what_lies_on_it_and_whether_it_is_covered() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (_, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley");
    let g = sim.land().tips.list[0];
    let seen = |sim: &Sim| {
        let bytes = civ_sim::frames::water::water_response(sim);
        let response =
            civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
        let water = response.body_as_water().expect("water");
        let tips = water.tips().expect("tips");
        assert_eq!(tips.len(), 1);
        let t = tips.get(0);
        (
            water.rev(),
            t.id(),
            (t.x(), t.y(), t.w_m(), t.h_m()),
            (t.covered(), t.tipped_kg(), t.open_kg()),
            t.words().unwrap_or_default().to_owned(),
        )
    };
    let (rev, id, rect, state, words) = seen(&sim);
    assert_ne!(rev, 0);
    assert_eq!(id, tip.id.get());
    let (w, h) = (g.rect.w as f32 / 100.0, g.rect.h as f32 / 100.0);
    assert!((rect.0 - tip.place.0).abs() < 0.02 && (rect.1 - tip.place.1).abs() < 0.02);
    assert!((rect.2 - w).abs() < 1e-3 && (rect.3 - h).abs() < 1e-3);
    assert_eq!(state, (false, 0.0, 0.0));
    assert!(
        words.starts_with("The tip ") && words.ends_with(&format!("; on {:.0} m²", w * h)),
        "{words}"
    );
    // A heap tipped there: the revision moves, and what lies open is shown.
    let h0 = our_households(&sim)[0];
    let carrier = {
        let pop = sim.people_mut_for_tests();
        let (_, x) = pop
            .households
            .iter_mut()
            .find(|(_, x)| x.id == h0)
            .expect("the household");
        x.midden.ash_kg += 5.0;
        x.members[0]
    };
    sim.with_ctx_for_tests(|pop, ctx| pop.carry_midden_for_tests(ctx, carrier, tip.place));
    let (rev2, _, _, state2, _) = seen(&sim);
    assert_ne!(rev2, rev, "tipped on, the frame changed");
    assert!(
        state2.1 >= 5.0 && (state2.2 - state2.1).abs() < 1e-3,
        "{state2:?}"
    );
    // All of it under earth: shown covered.
    for t in &mut sim.people_mut_for_tests().polities[0].tips {
        t.covered_kg = t.tipped_kg();
    }
    let (_, _, _, state3, words3) = seen(&sim);
    assert!(state3.0 && state3.2 == 0.0, "{state3:?}");
    assert!(words3.contains("all of it covered with earth"), "{words3}");
}

/// How full tip `ti` of the first polity is, as the observer and the people reckon it.
fn fill_of(sim: &Sim, ti: usize) -> Option<civ_agents::population::TipFill> {
    let p = &sim.people().polities[0];
    civ_agents::population::tip_fill(&sim.rules().catalog, sim.land(), p, &p.tips[ti])
}

/// Tip `ti` of the first polity filled to `share` of what it holds: its decaying kilograms set so,
/// at the content's loose kilograms a cubic metre, with nothing covered.
fn fill_tip(sim: &mut Sim, ti: usize, share: f64) {
    let loose = f64::from(
        sim.rules()
            .catalog
            .policies
            .iter()
            .find_map(|d| d.cover)
            .expect("the core covers tips")
            .loose_kg_m3,
    );
    let capacity = fill_of(sim, ti).expect("a tip with ground").capacity_m3;
    let t = &mut sim.people_mut_for_tests().polities[0].tips[ti];
    let rest = t.tipped_kg() - t.kg;
    t.kg = (share * capacity * loose - rest).max(0.0);
    t.covered_kg = 0.0;
}

/// Whether tip `ti` of the first polity is full, as the people reckon it.
fn is_full(sim: &mut Sim, ti: usize) -> bool {
    sim.with_ctx_for_tests(|pop, ctx| pop.tip_is_full_for_tests(ctx, 0, ti))
}

/// Each household's heap, decaying share and ash, kilograms, by id.
fn heaps(sim: &Sim, households: &[PermanentId]) -> Vec<f64> {
    let (now, params) = (sim.now(), sim.rules().people.midden.clone());
    households
        .iter()
        .map(|&h| {
            sim.people().household(h).map_or(0.0, |x| {
                x.midden.at_time(now, x.members.len(), &params) + x.midden.inert_kg()
            })
        })
        .collect()
}

/// A tip holds what its ground raised to the terms' fill takes (ADR-0038's amendment of
/// 2026-11-30; research 12-10 §2.5): filled to it, it takes no more. Lived on, nobody carries
/// there, so each heap stays at home and grows; nobody breaks the law, which asks what cannot be
/// done (ADR-0025); and the observer reads it full.
#[test]
fn a_full_tip_takes_no_more_and_the_heap_stays_at_home() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let def = tip_def(&sim);
    let (law, tip) = the_law_passed(&mut sim);
    tip.expect("a place qualifies in this valley");
    // Its capacity: its ground's area raised `fill_m`.
    let g = sim.land().tips.list[0];
    let f = fill_of(&sim, 0).expect("a tip opened now keeps ground");
    let area = f64::from(g.rect.w) * f64::from(g.rect.h) / 1e4;
    assert!((f.capacity_m3 - area * f64::from(def.fill_m)).abs() < 1e-9);
    assert_eq!(f.filled_m3, 0.0);
    assert!(!is_full(&mut sim, 0));
    // Just short of full it still takes refuse; filled to it, it is full.
    fill_tip(&mut sim, 0, 0.999);
    assert!(!is_full(&mut sim, 0));
    fill_tip(&mut sim, 0, 1.0);
    assert!(is_full(&mut sim, 0), "{:?}", fill_of(&sim, 0));
    // Filled over two months, so that its law's days have run and a heap not carried would count
    // as broken were the tip not full.
    sim.people_mut_for_tests().polities[0].tips[0].opened -= 60;
    let before = sim.people().polities[0].tips[0].tipped_kg();
    let households = our_households(&sim);
    let heaps_before = heaps(&sim, &households);
    eprintln!(
        "the tip holds {:.1} m³ on {area:.0} m²; heaps {heaps_before:.1?}",
        f.capacity_m3
    );
    assert!(heaps_before.iter().any(|&kg| kg > 0.0), "heaps to carry");
    sim.advance_minutes(6 * DAY).expect("advances");
    let t = &sim.people().polities[0].tips[0];
    assert_eq!(
        t.tipped_kg(),
        before,
        "nothing more was tipped on the full tip"
    );
    for &h in &households {
        let x = sim.people().household(h).expect("there");
        assert!(x.midden.tipped < 0, "{h} carried its heap to a full tip");
    }
    let heaps_after = heaps(&sim, &households);
    eprintln!("heaps after six days: {heaps_after:.1?}");
    for (i, (a, b)) in heaps_before.iter().zip(&heaps_after).enumerate() {
        assert!(
            *b > 0.0,
            "household {i}'s heap went from {a:.1} kg to {b:.1} kg"
        );
    }
    assert!(
        heaps_after.iter().sum::<f64>() > heaps_before.iter().sum::<f64>(),
        "the heaps stayed at home and grew"
    );
    let l = sim.people().polities[0]
        .laws
        .iter()
        .find(|l| l.id == law)
        .expect("the law");
    assert_eq!(
        l.compliance.broken, 0,
        "a law asking the impossible is not broken"
    );
    // The observer reads it full.
    let bytes = civ_sim::frames::water::water_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let water = response.body_as_water().expect("water");
    let words = water
        .tips()
        .expect("tips")
        .get(0)
        .words()
        .unwrap_or_default()
        .to_owned();
    eprintln!("{words}");
    assert!(words.contains("; full, "), "{words}");
    assert!(words.ends_with(&format!("; on {area:.0} m²")), "{words}");
}

/// The observer reads how full a tip is in numbers (wire 1.116, backlog E's observer states):
/// the water frame's `filled_m3` and `capacity_m3` are the tip's fill as the people reckon it
/// (`tip_fill`), and its words keep saying the same.
#[test]
fn the_observer_reads_a_tip_s_fill_and_capacity_in_cubic_metres() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let def = tip_def(&sim);
    let (_, tip) = the_law_passed(&mut sim);
    tip.expect("a place qualifies in this valley");
    let g = sim.land().tips.list[0];
    let seen = |sim: &Sim| {
        let bytes = civ_sim::frames::water::water_response(sim);
        let response =
            civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
        let water = response.body_as_water().expect("water");
        let t = water.tips().expect("tips").get(0);
        (
            t.filled_m3(),
            t.capacity_m3(),
            t.words().unwrap_or_default().to_owned(),
        )
    };
    // Opened: empty, holding its ground's area raised `fill_m`.
    let area = f64::from(g.rect.w) * f64::from(g.rect.h) / 1e4;
    let (filled, capacity, _) = seen(&sim);
    assert_eq!(filled, 0.0);
    assert_eq!(capacity, (area * f64::from(def.fill_m)) as f32);
    assert!(capacity > 0.0);
    // Half full, then full: the numbers are the people's, and the words agree.
    for share in [0.5, 1.0] {
        fill_tip(&mut sim, 0, share);
        let f = fill_of(&sim, 0).expect("a tip with ground");
        let (filled, capacity, words) = seen(&sim);
        assert_eq!(
            (filled, capacity),
            (f.filled_m3 as f32, f.capacity_m3 as f32)
        );
        assert!(
            (f64::from(filled) - share * f.capacity_m3).abs() < 1e-3 * f.capacity_m3,
            "{share}: {filled} of {capacity}"
        );
        let said = if f.full() {
            format!("; full, {:.0} of its {:.0} m³", f.filled_m3, f.capacity_m3)
        } else {
            format!("; {:.0} of its {:.0} m³ filled", f.filled_m3, f.capacity_m3)
        };
        assert!(words.contains(&said), "{words}");
    }
}

/// A full tip raises `tip_full` for the households that would carry there (ADR-0038's amendment of
/// 2026-11-30), and a review puts another tip before the gathering on it; passed, its tip is
/// sited clear of the full one's ground, households carry there and the issue is answered.
#[test]
fn a_full_tip_raises_tip_full_and_the_next_law_sites_a_second_tip_clear_of_its_ground() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let settlement = sim.people().polities[0].settlement;
    let (first, tip) = the_law_passed(&mut sim);
    tip.expect("a place qualifies in this valley");
    let households = our_households(&sim);
    let issue = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.tip_full_for_tests(ctx, 0, &households))
    };
    assert!(
        issue(&mut sim).is_empty(),
        "an open tip with room raises nothing"
    );
    fill_tip(&mut sim, 0, 1.0);
    let full = issue(&mut sim);
    eprintln!(
        "{} of {} households see the tip full",
        full.len(),
        households.len()
    );
    assert!(!full.is_empty(), "households with a heap would carry there");
    // A review puts another tip before the gathering, on `tip_full`.
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..48 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[0].gathering = None;
            // Another law proposed is taken as in force, so that the review weighs what is
            // left beside it rather than proposing it again.
            for l in &mut pop.polities[0].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::InForce;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[0].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::RefuseToTip => {
                proposed = Some(l);
                break;
            }
            Some(l) => eprintln!("proposed first: {:?} on {:?}", l.kind, l.issue),
            None => eprintln!("nothing proposed"),
        }
    }
    let law = proposed.expect("another tip proposed");
    assert_eq!(law.issue, IssueKind::TipFull);
    assert_ne!(law.id, first);
    // Passed, its tip opens as passing opens one: clear of the full tip's ground.
    {
        let pop = sim.people_mut_for_tests();
        let l = pop.polities[0]
            .laws
            .iter_mut()
            .find(|l| l.id == law.id)
            .expect("the law");
        l.status = LawStatus::InForce;
        l.outcome = Some(Decided::Passed);
    }
    sim.people_mut_for_tests().every_adult_deliberates = false;
    sim.with_ctx_for_tests(|pop, ctx| pop.open_tip_for_tests(ctx, 0, law.id));
    let ground = sim.land().tips.list.clone();
    assert_eq!(ground.len(), 2, "a second tip opened");
    let second = &sim.people().polities[0].tips[1];
    assert_eq!(second.law, law.id);
    assert!(
        !ground[1].rect.near(&ground[0].rect, 0),
        "{:?} lies on the full tip's ground {:?}",
        ground[1].rect,
        ground[0].rect
    );
    eprintln!(
        "the full tip at {:?}, the second at {:?}",
        ground[0].rect, ground[1].rect
    );
    assert!(issue(&mut sim).is_empty(), "the issue is answered");
    // Lived on, households carry to the second; the full one takes nothing more.
    let before = sim.people().polities[0].tips[0].tipped_kg();
    // Every adult knows it, as one passed at a gathering they came to (and as `a_law` has it).
    let (today, grown, now) = (
        sim.now().day_index(),
        sim.rules().people.family.independent_age,
        sim.now(),
    );
    {
        let pop = sim.people_mut_for_tests();
        let adults: Vec<PermanentId> = households
            .iter()
            .filter_map(|&h| pop.household(h).map(|x| x.members.clone()))
            .flatten()
            .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
            .collect();
        let l = pop.polities[0]
            .laws
            .iter_mut()
            .find(|l| l.id == law.id)
            .expect("the law");
        for a in adults {
            l.learn(a, today);
        }
    }
    sim.advance_minutes(6 * DAY).expect("advances");
    let p = &sim.people().polities[0];
    assert_eq!(p.tips[0].tipped_kg(), before);
    assert!(
        p.tips[1].tipped_kg() > 0.0,
        "households carried to the second tip"
    );
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// A tip opened before 2026-11-18 keeps no ground, and so no capacity: however much lies on it,
/// it never fills, households go on carrying there, and nobody sees it full (ADR-0038's amendment
/// of 2026-11-30, the owner's choice (a)).
#[test]
fn a_tip_with_no_ground_never_fills() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    the_law_passed(&mut sim)
        .1
        .expect("a place qualifies in this valley");
    // As a tip opened before tips took ground.
    sim.land_mut_for_tests().tips.list.clear();
    sim.people_mut_for_tests().polities[0].tips[0].kg = 1.0e9;
    assert_eq!(fill_of(&sim, 0), None, "no ground, no capacity");
    assert!(!is_full(&mut sim, 0));
    let households = our_households(&sim);
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.tip_full_for_tests(ctx, 0, &households))
            .is_empty()
    );
    let before = sim.people().polities[0].tips[0].tipped_kg();
    sim.advance_minutes(6 * DAY).expect("advances");
    assert!(
        sim.people().polities[0].tips[0].tipped_kg() > before,
        "households carried there still"
    );
    // The observer lists only tips with ground, as before.
    saves_and_goes_on_alike(&mut sim, DAY);
}

/// A world saved with its tip filling, a little short of full, loads exactly and goes on alike in
/// every section while households carry it full (fill is a function of what is saved: no field).
#[test]
fn a_tip_saved_mid_fill_loads_and_goes_on_alike() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    the_law_passed(&mut sim)
        .1
        .expect("a place qualifies in this valley");
    fill_tip(&mut sim, 0, 0.9995);
    assert!(!is_full(&mut sim, 0));
    saves_and_goes_on_alike(&mut sim, 6 * DAY);
    let f = fill_of(&sim, 0).expect("ground");
    eprintln!(
        "after six days: {:.2} of {:.2} m³",
        f.filled_m3, f.capacity_m3
    );
    assert!(f.full(), "households carried it full: {f:?}");
}

/// Coverage (the twenty-third pass): the earth covering a tip's refuse takes room on it (research
/// 12-10 §2.5, ADR-0038's amendment of 2026-11-30). Nine-tenths full of open refuse, the tip
/// takes more; that refuse all covered over, its earth (the content's share of a cubic metre for
/// each cubic metre of refuse) fills it past what it holds.
#[test]
fn earth_covering_a_tip_s_refuse_takes_room_on_it() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    the_law_passed(&mut sim)
        .1
        .expect("a place qualifies in this valley");
    let cover = sim
        .rules()
        .catalog
        .policies
        .iter()
        .find_map(|d| d.cover)
        .expect("the core covers tips");
    assert!(0.9 * (1.0 + f64::from(cover.cover_share)) > 1.0);
    fill_tip(&mut sim, 0, 0.9);
    let open = fill_of(&sim, 0).expect("ground");
    assert!(!is_full(&mut sim, 0), "{open:?}");
    let t = &mut sim.people_mut_for_tests().polities[0].tips[0];
    t.covered_kg = t.tipped_kg();
    let covered = fill_of(&sim, 0).expect("ground");
    assert!(
        (covered.filled_m3 - open.filled_m3 * (1.0 + f64::from(cover.cover_share))).abs()
            < 1e-6 * covered.capacity_m3,
        "{open:?} open, {covered:?} covered"
    );
    assert!(is_full(&mut sim, 0), "{covered:?}");
}

/// Coverage (the twenty-third pass): `tip_full` names only the households that would carry
/// something to the full tip. One whose heap is empty, carried off this minute, has nothing to
/// carry there and is not among them; the others are.
#[test]
fn a_household_with_an_empty_heap_does_not_see_the_full_tip() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    the_law_passed(&mut sim)
        .1
        .expect("a place qualifies in this valley");
    fill_tip(&mut sim, 0, 1.0);
    let households = our_households(&sim);
    let issue = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.tip_full_for_tests(ctx, 0, &households))
    };
    let full = issue(&mut sim);
    assert!(full.len() >= 2, "{full:?}");
    let empty = full[0];
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == empty {
            x.midden = civ_agents::person::Midden::begun(now);
        }
    }
    assert_eq!(heaps(&sim, &[empty]), vec![0.0]);
    let full_now = issue(&mut sim);
    assert!(!full_now.contains(&empty), "{full_now:?}");
    assert_eq!(full_now, full[1..].to_vec());
}

/// Coverage (the twenty-third pass): a full tip is still kept, and so still covered (ADR-0038
/// §6's covering; its amendment of 2026-11-30 closes only the carrying to it). Its covering is
/// weighed for every household, and a law covering it passed when it is full asks what lies open
/// on it covered.
#[test]
fn a_full_tip_is_still_weighed_for_covering_and_asked_covered() {
    let mut sim = world_with(5);
    sim.advance_minutes(2 * DAY).expect("advances");
    let (_, tip) = the_law_passed(&mut sim);
    let tip = tip.expect("a place qualifies in this valley");
    fill_tip(&mut sim, 0, 1.0);
    assert!(is_full(&mut sim, 0));
    let households = our_households(&sim);
    let fc = sim.with_ctx_for_tests(|pop, ctx| pop.cover_forecasts_for_tests(ctx, 0, &households));
    assert_eq!(fc.len(), households.len(), "its covering is weighed");
    let law = a_law(&mut sim, PolicyKind::CoverTip);
    sim.with_ctx_for_tests(|pop, ctx| pop.cover_passed_for_tests(ctx, 0, law));
    let per_kg = sim
        .rules()
        .catalog
        .policies
        .iter()
        .find_map(|d| d.cover)
        .expect("the core covers tips")
        .h_per_kg(sim.rules().people.digging.h_per_m3);
    let t = sim.people().polities[0].tips[0].clone();
    let site = sim.people().polities[0]
        .way_site_of(law)
        .expect("its covering's site");
    assert_eq!(site.work, Some(t.id));
    assert_eq!(site.cell, cell_of(sim.map(), tip.place) as u32);
    assert!(
        (site.labour_h - t.open_kg() * per_kg).abs() < 1e-6 * site.labour_h.max(1.0),
        "{} hours asked for {} kg open",
        site.labour_h,
        t.open_kg()
    );
    assert!(site.labour_h > 0.0);
}
