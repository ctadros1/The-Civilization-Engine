//! Several settlements (ADR-0018; plan §7, M5a slice AK): founding groups placed together at
//! setup, each a band of its own; the residence histories and the accounts derived from them.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::{ChronicleKind, Origin, ResidenceWhy};
use civ_content::ContentRegistry;
use civ_core::SimTime;
use civ_land::Founding;
use civ_sim::{NewWorld, Sim, SimError};

const PRESET: &str = "core:worldgen/river_valley";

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

/// World `seed` with a fixed identity, so it lives the same life every run (its identity orders
/// the events of an instant).
fn world(seed: u64, band: u32, neighbours: &[u32]) -> Result<Sim, SimError> {
    world_knowing(seed, band, neighbours, false)
}

/// [`world`], its founding groups knowing where each other camped if `known`.
fn world_knowing(seed: u64, band: u32, neighbours: &[u32], known: bool) -> Result<Sim, SimError> {
    Sim::create_for_tests(
        &NewWorld {
            name: "Neighbours".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: neighbours.to_vec(),
            neighbours_known: known,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
}

/// A dry, walkable point at least `metres` from every hearth, if there is one.
fn dry_ground_apart(sim: &Sim, metres: f32) -> Option<(f32, f32)> {
    let (w, h) = sim.map().extent_m();
    (1..32)
        .flat_map(|i| (1..32).map(move |j| (i, j)))
        .find_map(|(i, j)| {
            let p = (w as f32 * i as f32 / 32.0, h as f32 * j as f32 / 32.0);
            let cell = civ_agents::population::cell_of(sim.map(), p);
            let dry = sim.map().water[cell] == civ_world::WATER_LAND && sim.nav().walkable(cell);
            let apart = sim
                .land()
                .settlements
                .iter()
                .all(|s| (s.hearth_m.0 - p.0).hypot(s.hearth_m.1 - p.1) >= metres);
            (dry && apart).then_some(p)
        })
}

/// Whether a walk joins `from` and `to` on the ground as it lies (no trails worn), as a scene asks
/// of a site before anyone is weighed going there: a residence review weighs only places its
/// people can walk to (§9, "A residence move weighs only places its people can walk to").
fn walk_joins(sim: &Sim, from: (f32, f32), to: (f32, f32)) -> bool {
    let cell = |p: (f32, f32)| civ_agents::population::cell_of(sim.map(), p);
    matches!(
        sim.nav().route(
            &sim.map().elevation,
            cell(from),
            cell(to),
            &|_| 0.0,
            20_000_000
        ),
        civ_world::nav::RouteResult::Found(_)
    )
}

/// How far a field may lie from its hearth, metres, by the content.
fn field_reach_m(sim: &Sim) -> f64 {
    let p = &sim.rules().people;
    p.nav.tobler_ms(0.0) * p.nav.offtrail_factor * p.farm.max_walk_minutes * 60.0
}

#[test]
fn founding_groups_settle_apart_each_a_band_of_its_own() {
    let sim = world(3, 50, &[30]).expect("generates");
    assert_eq!(sim.founding_problem(), None);
    let land = sim.land();
    assert_eq!(land.settlements.len(), 2, "two groups, two settlements");
    let (a, b) = (&land.settlements[0], &land.settlements[1]);
    let apart = f64::from((a.hearth_m.0 - b.hearth_m.0).hypot(a.hearth_m.1 - b.hearth_m.1));
    assert!(
        apart >= 2.0 * field_reach_m(&sim) - 1.0,
        "{apart:.0} m apart: their fields' reaches overlap"
    );
    for s in [a, b] {
        assert_eq!(s.founding, Founding::Setup);
        assert_eq!(s.parent, None);
        assert_eq!(s.abandoned, None);
    }
    let pop = sim.people();
    assert_eq!(pop.residents(a.id), 50);
    assert_eq!(pop.residents(b.id), 30);
    for r in pop.records.values() {
        assert_eq!(r.origin, Origin::Founder);
        assert_eq!(r.residence.len(), 1, "one stay each");
        assert_eq!(r.residence[0].why, ResidenceWhy::Founder);
    }
    // Each band builds as its own people do: the two traditions are drawn apart.
    let mean_pitch = |s| {
        let hs: Vec<f64> = pop
            .households
            .iter()
            .filter(|(_, h)| h.settlement == Some(s))
            .map(|(_, h)| f64::from(h.taste.pitch_centideg))
            .collect();
        hs.iter().sum::<f64>() / hs.len().max(1) as f64
    };
    assert!((mean_pitch(a.id) - mean_pitch(b.id)).abs() > 1e-3);
    assert!(pop.residence_problems().is_empty());
}

#[test]
fn the_order_founding_groups_are_listed_in_does_not_choose_their_land() {
    let one = world(3, 50, &[30]).expect("generates");
    let other = world(3, 30, &[50]).expect("generates");
    let hearth_of = |sim: &Sim, size: u32| {
        sim.land()
            .settlements
            .iter()
            .find(|s| sim.people().residents(s.id) == size)
            .map(|s| s.hearth_m)
            .expect("the group settled")
    };
    assert_eq!(hearth_of(&one, 50), hearth_of(&other, 50));
    assert_eq!(hearth_of(&one, 30), hearth_of(&other, 30));
}

#[test]
fn a_world_takes_at_most_thirty_founding_groups() {
    assert!(matches!(
        world(3, 0, &[0; 30]),
        Err(SimError::TooManyGroups(31))
    ));
}

#[test]
fn many_founding_groups_choose_in_turn_with_fields_apart_and_those_without_room_are_left_out() {
    // Twelve groups on a map about 6 km a side, each wanting fields within a half-hour walk of its
    // hearth (M9 slice DJ): those listed first settle, apart, and the rest are left out and told.
    let sim = world(3, 30, &[30; 11]).expect("generates");
    let hearths: Vec<(f32, f32)> = sim.land().settlements.iter().map(|s| s.hearth_m).collect();
    let n = hearths.len();
    assert!(n > 3, "more than three settled: {n}");
    for s in &sim.land().settlements {
        assert_eq!(sim.people().residents(s.id), 30, "{}", s.name);
    }
    let params = &sim.rules().people;
    let apart = 2.0
        * params.nav.tobler_ms(0.0)
        * params.nav.offtrail_factor
        * params.farm.max_walk_minutes
        * 60.0;
    for (i, a) in hearths.iter().enumerate() {
        for b in &hearths[i + 1..] {
            let d = f64::from((a.0 - b.0).hypot(a.1 - b.1));
            assert!(d >= apart - 1.0, "hearths {d:.0} m apart, under {apart:.0}");
        }
    }
    match sim.founding_problem() {
        None => assert_eq!(n, 12),
        Some(why) => {
            assert!(n < 12);
            assert_eq!(
                why,
                format!("only {n} of 12 founding groups found room for fields apart")
            );
        }
    }
    let again = world(3, 30, &[30; 11]).expect("generates");
    let hearths_again: Vec<(f32, f32)> = again
        .land()
        .settlements
        .iter()
        .map(|s| s.hearth_m)
        .collect();
    assert_eq!(
        hearths, hearths_again,
        "the same world settles the same way"
    );
}

#[test]
fn every_settlement_s_accounts_balance_and_agree_with_who_lives_there() {
    let mut sim = world(3, 50, &[30]).expect("generates");
    let start = sim.now();
    sim.advance_minutes(150 * 24 * 60).expect("lives");
    // A family the observer sends far from both camps founds a third settlement: arrivals from
    // off the map.
    let far = dry_ground_apart(&sim, 1200.0).expect("dry ground far from both camps");
    let sent = Some(sim.spawn_family(far).expect("a family arrives"));
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    let now = sim.now().plus_minutes(1);
    let pop = sim.people();
    assert!(
        pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len())
            .is_empty()
    );
    let mut born = 0;
    for s in &sim.land().settlements {
        let a = pop.accounts(s.id, start, now);
        assert!(a.balance(), "{}: {a:?}", s.name);
        assert_eq!(a.end, pop.residents(s.id), "{}: {a:?}", s.name);
        assert_eq!(
            a.departures.keys().filter(|d| d.is_some()).count(),
            0,
            "nobody moves between settlements yet"
        );
        assert!(
            a.arrivals.keys().all(Option::is_none),
            "everyone came from off the map"
        );
        born += a.births;
    }
    let records_born = pop
        .records
        .values()
        .filter(|r| r.origin == Origin::Born)
        .count() as u32;
    assert_eq!(born, records_born, "every birth counted once");
    if let Some(sent) = sent {
        assert!(sent.founded, "far from both camps it makes its own");
        let camp = sim
            .land()
            .settlements
            .iter()
            .find(|s| s.id == sent.settlement)
            .expect("its settlement");
        assert_eq!(camp.founding, Founding::Sent);
        let s = pop
            .accounts(sent.settlement, SimTime::ZERO, now)
            .arrivals
            .get(&None)
            .copied();
        assert!(s.unwrap_or(0) >= sent.people.len() as u32);
        assert!(
            sent.people
                .iter()
                .all(|p| pop.records[p].residence[0].why == ResidenceWhy::Arrived)
        );
    }
}

#[test]
fn nothing_passes_between_settlements_that_have_no_contact() {
    use civ_agents::person::KnowSource;
    use civ_core::PermanentId;
    let mut sim = world(3, 50, &[30]).expect("generates");
    sim.advance_minutes(2 * 365 * 24 * 60).expect("lives");
    let pop = sim.people();
    // Where each person lived: nobody moves between settlements yet, so their first stay.
    let home = |p: PermanentId| {
        pop.records
            .get(&p)
            .and_then(|r| r.residence.first())
            .and_then(|s| s.settlement)
    };
    let mut across = Vec::new();
    for h in pop.ties.holders() {
        for t in pop.ties.of(h) {
            if home(h) != home(t.to) {
                across.push(format!("{h} holds a tie to {} ({:?})", t.to, t.reason));
            }
        }
    }
    for u in &pop.unions {
        if home(u.woman) != home(u.man) {
            across.push(format!("{} and {} married", u.woman, u.man));
        }
    }
    for h in &pop.word.heard {
        if let Some(f) = h.from.filter(|&f| home(f) != home(h.holder)) {
            across.push(format!("{} heard claim {} from {f}", h.holder, h.claim));
        }
        if let Some(c) = pop.word.claims.iter().find(|c| c.id == h.claim)
            && Some(c.settlement) != home(h.holder)
        {
            across.push(format!(
                "{} heard of another settlement's claim {}",
                h.holder, c.id
            ));
        }
    }
    for x in &pop.ideologies.held {
        if let Some(f) = x.from.filter(|&f| home(f) != home(x.holder)) {
            across.push(format!("{} took up an ideology from {f}", x.holder));
        }
    }
    for (_, p) in pop.people.iter() {
        for k in &p.knows {
            if let KnowSource::Upbringing(q) | KnowSource::Taught(q) = k.source
                && home(q) != home(p.id)
            {
                across.push(format!("{} learnt a technique from {q}", p.id));
            }
        }
    }
    for i in &pop.order.incidents {
        if let Some(target) = pop.household(i.target).and_then(|x| x.settlement)
            && home(i.actor) != Some(target)
        {
            across.push(format!(
                "{} went to take from household {}",
                i.actor, i.target
            ));
        }
    }
    for m in &pop.factions.members {
        if let Some(f) = pop.factions.get(m.faction)
            && home(m.person) != Some(f.settlement)
        {
            across.push(format!(
                "{} joined a faction of another settlement",
                m.person
            ));
        }
    }
    let land = sim.land();
    for (_, h) in pop.households.iter() {
        let Some(b) = h
            .admired
            .and_then(|b| land.buildings.iter().find(|x| x.id == b))
        else {
            continue;
        };
        if pop.household(b.household).and_then(|x| x.settlement) != h.settlement {
            across.push(format!("household {} admired a building elsewhere", h.id));
        }
    }
    assert!(across.is_empty(), "{} crossings: {across:#?}", across.len());
    // Within each settlement people did meet and come to know one another, so the test can see a
    // crossing if one happens. (Word passes only when there is news to tell, a gathering called
    // or a grievance held, which two years may not bring.)
    for s in &land.settlements {
        let ties = pop
            .ties
            .holders()
            .into_iter()
            .filter(|&h| home(h) == Some(s.id))
            .count();
        assert!(ties > 0, "{}: nobody holds a tie", s.name);
    }
}

#[test]
fn founding_groups_that_know_each_other_know_where_each_camped_and_no_more() {
    use civ_agents::places::PlaceHow;
    let strangers = world(3, 50, &[30]).expect("generates");
    assert!(
        strangers
            .people()
            .known_places
            .known
            .values()
            .all(Vec::is_empty),
        "strangers know no place but their own"
    );
    let sim = world_knowing(3, 50, &[30], true).expect("generates");
    let pop = sim.people();
    let land = sim.land();
    for (_, h) in pop.households.iter() {
        let known = pop.known_places.of(h.id);
        assert_eq!(known.len(), 1, "household {} knows the other camp", h.id);
        assert_ne!(Some(known[0].settlement), h.settlement, "never its own");
        assert!(land.settlements.iter().any(|s| s.id == known[0].settlement));
        assert_eq!(known[0].how, PlaceHow::Founded);
    }
    assert!(
        pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len())
            .is_empty()
    );
}

#[test]
fn a_walk_in_sight_of_another_settlement_makes_it_known_and_word_of_it_goes_round() {
    use civ_agents::places::PlaceHow;
    // World 9: its two camps are on one bank of the trunk river, which nobody can wade.
    let mut sim = world(9, 50, &[30]).expect("generates");
    // Bring the second camp's hearth to 900 m east of the first's, so that the first's walks
    // pass within sight of it. Once someone has seen it, it is taken out of anyone's sight (test
    // scaffolding: where every household's walks pass it, as with hunting trips since slice BJ,
    // all would see it and nobody would need telling), so that word of it can only go round.
    // This scene is of the close sight (`sight_m`) and of word: the sight of hearth smoke from
    // further (`smoke_sight_m`, content API 241) is off here, as a hearth 900 m away on open
    // ground is seen by everyone who steps out (with it, 11 of 11 households saw it within the
    // hour, before it could be taken away). Its own scenes are further down.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .places
        .smoke_sight_m = 0.0;
    let first = sim.land().settlements[0].clone();
    let near = (first.hearth_m.0 + 900.0, first.hearth_m.1);
    sim.land_mut_for_tests().settlements[1].hearth_m = near;
    let other = sim.land().settlements[1].id;
    let mut moved = false;
    for _ in 0..(40 * 24) {
        sim.advance_minutes(60).expect("lives");
        let seen_yet = sim
            .people()
            .known_places
            .known
            .values()
            .flatten()
            .any(|k| k.settlement == other && k.how == PlaceHow::Seen);
        if seen_yet && !moved {
            let (w, h) = sim.map().extent_m();
            sim.land_mut_for_tests().settlements[1].hearth_m = (w as f32 * 2.0, h as f32 * 2.0);
            moved = true;
        }
    }
    let pop = sim.people();
    let ours: Vec<_> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(first.id))
        .map(|(_, h)| h.id)
        .collect();
    let how = |how: PlaceHow| {
        ours.iter()
            .filter(|&&h| {
                pop.known_places
                    .of(h)
                    .iter()
                    .any(|k| k.settlement == other && k.how == how)
            })
            .count()
    };
    let (seen, told) = (how(PlaceHow::Seen), how(PlaceHow::Told));
    assert!(seen > 0, "nobody walked within sight of it");
    assert!(
        told > 0,
        "nobody was told of it ({seen} of {} saw it)",
        ours.len()
    );
    for &h in &ours {
        for k in pop.known_places.of(h) {
            if k.how == PlaceHow::Told {
                let teller = k.from.expect("someone told them");
                assert!(pop.records.contains_key(&teller));
            }
        }
    }
}

/// The dashboard's world 5 (Willowfield and Sedgemere, seed 5: two groups of the content's band
/// size on a 1,024-cell river valley, not knowing where the others camped), whose hearths lie about
/// 6 km apart (the unseen-neighbours brief §1), with a fixed identity.
fn far_neighbours() -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Far neighbours".to_owned(),
            seed: 5,
            preset_id: PRESET.to_owned(),
            size_cells: 1024,
            band_size: 0,
            neighbours: vec![0],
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

/// Every cell of the map at the first hearth's ground: open ground, nothing rising between.
/// Returns the elevation it had, to put back.
fn level_ground(sim: &mut Sim) -> Vec<f32> {
    let at = civ_agents::population::cell_of(sim.map(), sim.land().settlements[0].hearth_m);
    let map = sim.map_mut_for_tests();
    let z = map.elevation[at];
    let n = map.elevation.len();
    std::mem::replace(&mut map.elevation, vec![z; n])
}

/// A walk by an adult of the first settlement toward the second's hearth, ending on dry, walkable
/// ground `metres` from it: the walker's household, the second settlement, and the walk's points.
fn walk_toward_the_other(
    sim: &mut Sim,
    metres: f32,
) -> (
    civ_core::PermanentId,
    civ_core::PermanentId,
    Vec<(f32, f32)>,
) {
    let (a, b) = (
        sim.land().settlements[0].clone(),
        sim.land().settlements[1].clone(),
    );
    let apart = (a.hearth_m.0 - b.hearth_m.0).hypot(a.hearth_m.1 - b.hearth_m.1);
    assert!(
        (5_500.0..=6_500.0).contains(&apart),
        "the hearths lie {apart:.0} m apart"
    );
    // The point on the way from the second hearth to the first `metres` out, or the nearest dry,
    // walkable cell to it.
    let k = metres / apart;
    let aim = (
        b.hearth_m.0 + k * (a.hearth_m.0 - b.hearth_m.0),
        b.hearth_m.1 + k * (a.hearth_m.1 - b.hearth_m.1),
    );
    let c = sim.map().cell_size_m;
    let to = (0..40)
        .flat_map(|r: i32| {
            (-r..=r)
                .flat_map(move |i| (-r..=r).map(move |j| (i, j)))
                .filter(move |&(i, j)| i.abs().max(j.abs()) == r)
        })
        .map(|(i, j)| (aim.0 + i as f32 * c, aim.1 + j as f32 * c))
        .find(|&p| {
            let cell = civ_agents::population::cell_of(sim.map(), p);
            let off = (p.0 - b.hearth_m.0).hypot(p.1 - b.hearth_m.1);
            sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && (off - metres).abs() <= 100.0
        })
        .expect("dry ground there");
    let walker = adults_of(sim, a.id)[0].0;
    let household = sim.people().person(walker).expect("lives").household;
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.walk_for_tests(ctx, walker, to)),
        "the walk sets off"
    );
    let points = sim
        .people()
        .person(walker)
        .and_then(|p| p.trip.as_ref())
        .expect("walking")
        .points
        .clone();
    (household, b.id, points)
}

/// A settlement 2.5 km from the end of a walk, over open ground, is seen by its hearth smoke and
/// known to the walker's household (the unseen-neighbours brief, option (a); ADR-0018 §4 as
/// amended 2026-11-30), though the walk never comes within `sight_m` of it.
#[test]
fn a_settlement_whose_smoke_a_walk_sees_over_open_ground_is_known() {
    use civ_agents::places::PlaceHow;
    let mut sim = far_neighbours();
    assert!(
        sim.people().known_places.known.values().all(Vec::is_empty),
        "strangers at first"
    );
    level_ground(&mut sim);
    let (household, other, points) = walk_toward_the_other(&mut sim, 2_500.0);
    let places = &sim.rules().people.places;
    let near = civ_agents::places::distance_to_walk(&points, sim.land().settlements[1].hearth_m);
    assert!(
        near > places.sight_m && near <= places.smoke_sight_m,
        "the walk comes {near:.0} m from its hearth"
    );
    let known = sim.people().known_places.of(household).to_vec();
    assert_eq!(known.len(), 1, "{known:?}");
    assert_eq!((known[0].settlement, known[0].how), (other, PlaceHow::Seen));
    assert_eq!(known[0].first, sim.now().day_index());
    // Nobody else saw it.
    for (_, h) in sim.people().households.iter() {
        if h.id != household {
            assert!(sim.people().known_places.of(h.id).is_empty(), "{}", h.id);
        }
    }
}

/// The same walk with a ridge raised about the other settlement, higher than the line from the
/// walker's eye to the top of its smoke, does not see it.
#[test]
fn a_ridge_between_hides_a_settlement_s_smoke_from_the_same_walk() {
    let mut sim = far_neighbours();
    level_ground(&mut sim);
    let hearth = sim.land().settlements[1].hearth_m;
    let z = civ_agents::population::cell_of(sim.map(), hearth);
    let z = sim.map().elevation[z];
    // A ring of ground 40 m high, 1,000 to 1,200 m from its hearth, all the way round.
    let map = sim.map_mut_for_tests();
    let (w, c) = (map.width as usize, map.cell_size_m);
    for (i, e) in map.elevation.iter_mut().enumerate() {
        let p = (((i % w) as f32 + 0.5) * c, ((i / w) as f32 + 0.5) * c);
        let r = (p.0 - hearth.0).hypot(p.1 - hearth.1);
        if (1_000.0..=1_200.0).contains(&r) {
            *e = z + 40.0;
        }
    }
    let (household, other, _) = walk_toward_the_other(&mut sim, 2_500.0);
    assert!(
        !sim.people().known_places.knows(household, other),
        "{:?}",
        sim.people().known_places.of(household)
    );
}

/// A world saved after a household saw a settlement's smoke, loaded, goes on alike in every
/// section: the sighting is kept as any known place is, and the line of sight is a function of
/// the map and the hearth, so nothing new is saved (ADR-0011 §4).
#[test]
fn a_world_saved_after_a_sighting_goes_on_alike() {
    let mut sim = far_neighbours();
    let ground = level_ground(&mut sim);
    let (household, other, _) = walk_toward_the_other(&mut sim, 2_500.0);
    assert!(sim.people().known_places.knows(household, other));
    // The map put back as generated, so what was derived from it at creation holds again.
    sim.map_mut_for_tests().elevation = ground;
    saves_and_goes_on_alike(&mut sim, 6 * 60);
    assert!(sim.people().known_places.knows(household, other));
}

/// Raises the ground `rise` metres above the second settlement's hearth's ground at every cell
/// whose centre lies `from` to `to` metres from that hearth, all the way round.
fn ring_about_the_other(sim: &mut Sim, from: f32, to: f32, rise: f32) {
    let hearth = sim.land().settlements[1].hearth_m;
    let z = civ_agents::population::cell_of(sim.map(), hearth);
    let z = sim.map().elevation[z];
    let map = sim.map_mut_for_tests();
    let (w, c) = (map.width as usize, map.cell_size_m);
    for (i, e) in map.elevation.iter_mut().enumerate() {
        let p = (((i % w) as f32 + 0.5) * c, ((i / w) as f32 + 0.5) * c);
        let r = (p.0 - hearth.0).hypot(p.1 - hearth.1);
        if (from..=to).contains(&r) {
            *e = z + rise;
        }
    }
}

/// Coverage (the twenty-third pass): the line of sight runs from the walker's eye, low, to the
/// top of the hearth smoke, high. A rise of 6 m between 150 and 300 m from the other settlement's
/// hearth lies under that line from anywhere the walk sees from (2.5 to 3 km off, the line is
/// still 9 m up over it), though it would hide the hearth's own ground from an eye 10 m up: the
/// smoke is seen and the settlement known.
#[test]
fn a_low_rise_beside_a_settlement_s_hearth_does_not_hide_its_smoke_from_far_off() {
    let mut sim = far_neighbours();
    level_ground(&mut sim);
    ring_about_the_other(&mut sim, 150.0, 300.0, 6.0);
    let (household, other, _) = walk_toward_the_other(&mut sim, 2_500.0);
    assert!(
        sim.people().known_places.knows(household, other),
        "{:?}",
        sim.people().known_places.of(household)
    );
}

/// Coverage (the twenty-third pass): the smoke is looked for only from the points of a walk
/// within `smoke_sight_m` of the hearth. A ring 7.5 m high, 1,000 to 1,200 m from the other
/// settlement's hearth, rises above the line from every point within 3 km of it (there the line
/// is at most 7.2 m up over it), though from the walk's points beyond 4 km the line passes over
/// it: the settlement is not known.
#[test]
fn a_settlement_s_smoke_is_looked_for_only_from_points_within_the_far_sight() {
    let mut sim = far_neighbours();
    level_ground(&mut sim);
    ring_about_the_other(&mut sim, 1_000.0, 1_200.0, 7.5);
    let (household, other, points) = walk_toward_the_other(&mut sim, 2_500.0);
    let hearth = sim.land().settlements[1].hearth_m;
    let furthest = points
        .iter()
        .map(|p| (p.0 - hearth.0).hypot(p.1 - hearth.1))
        .fold(0.0_f32, f32::max);
    assert!(furthest > 4_500.0, "the walk starts {furthest:.0} m off");
    assert!(
        !sim.people().known_places.knows(household, other),
        "{:?}",
        sim.people().known_places.of(household)
    );
}

/// Coverage (the twenty-third pass): the far sight of a hearth's smoke is for a settlement the
/// household does not know yet. One its households were told of ten days ago is not seen again
/// by its smoke: what they hold of it stays as it was told, its last day the telling's.
#[test]
fn a_settlement_already_known_is_not_seen_again_by_its_smoke() {
    use civ_agents::places::PlaceHow;
    let mut sim = far_neighbours();
    level_ground(&mut sim);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let told = sim.now().day_index() - 10;
    let homes: Vec<civ_core::PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a))
        .map(|(_, x)| x.id)
        .collect();
    for h in homes {
        sim.people_mut_for_tests()
            .known_places
            .learn(h, b, told, PlaceHow::Told, None);
    }
    let (household, other, _) = walk_toward_the_other(&mut sim, 2_500.0);
    assert_eq!(other, b);
    let known = sim.people().known_places.of(household).to_vec();
    assert_eq!(known.len(), 1, "{known:?}");
    assert_eq!(
        (
            known[0].settlement,
            known[0].how,
            known[0].first,
            known[0].last
        ),
        (b, PlaceHow::Told, told, told),
        "{known:?}"
    );
}

/// The adults (16 and over) living in settlement `s`, in id order, with their sex.
fn adults_of(sim: &Sim, s: civ_core::PermanentId) -> Vec<(civ_core::PermanentId, civ_agents::Sex)> {
    let pop = sim.people();
    let mut out: Vec<_> = pop
        .people
        .iter()
        .filter(|(_, p)| p.age_years(sim.now()) >= 16.0)
        .filter(|(_, p)| pop.household(p.household).and_then(|h| h.settlement) == Some(s))
        .map(|(_, p)| (p.id, p.sex))
        .collect();
    out.sort_by_key(|&(id, _)| id);
    out
}

/// Visits people of `from` made to the hearth of `to`, all years.
fn visits(sim: &Sim, from: civ_core::PermanentId, to: civ_core::PermanentId) -> u32 {
    sim.people()
        .contacts
        .years
        .iter()
        .filter(|((_, f, t), _)| *f == from && *t == to)
        .map(|(_, c)| c.visits)
        .sum()
}

#[test]
fn kin_living_in_another_settlement_are_visited_and_each_visit_is_counted() {
    // Two settlements that know where each other camped. A woman of the first is made the mother
    // of an adult of the second, as if they had married away: the visit is worth her company to
    // him and his to her, against the walk there and back (M5a slice AM).
    // World 10: its two camps are on one bank of the trunk river, which nobody can wade.
    let mut sim = world_knowing(10, 30, &[30], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let mother = adults_of(&sim, a)
        .into_iter()
        .find(|&(_, sex)| sex == civ_agents::Sex::Female)
        .map(|(id, _)| id)
        .expect("a woman in the first settlement");
    let son = adults_of(&sim, b)[0].0;
    sim.people_mut_for_tests()
        .records
        .get_mut(&son)
        .expect("on record")
        .mother = Some(mother);
    sim.advance_minutes(60 * 24 * 60).expect("lives");

    let (there, back) = (visits(&sim, a, b), visits(&sim, b, a));
    assert!(there + back > 0, "kin visit: {there} there, {back} back");
    let pop = sim.people();
    // A visitor's household knows the place it went to, and what its member saw of its food.
    let visited: Vec<_> = pop
        .known_places
        .known
        .values()
        .flatten()
        .filter(|k| k.food.is_some())
        .collect();
    assert!(!visited.is_empty(), "a visitor saw how the place was fed");
    // A visit is presence, never residence: everyone still lives where they were founded.
    for r in pop.records.values() {
        assert_eq!(r.residence.len(), 1, "{:?}", r.residence);
    }
    // Laws are told only among those they bind: nobody knows a law of another polity.
    for polity in &pop.polities {
        for law in &polity.laws {
            for &(p, _) in &law.known {
                let home = pop
                    .person(p)
                    .and_then(|q| pop.household(q.household))
                    .and_then(|h| h.settlement);
                assert!(
                    home.is_none() || home == Some(polity.settlement),
                    "{p} knows a law of another polity"
                );
            }
        }
    }
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());

    // The visits are saved and shown.
    let words = civ_sim::frames::people::contacts_words(&sim, b);
    assert!(words.contains("visit"), "{words}");
}

#[test]
fn someone_who_found_no_partner_at_home_goes_to_look_elsewhere() {
    // Every unpartnered adult of the first settlement looked for a partner at home today and found
    // nobody: the hope of meeting someone is a reason to go to the other settlement's hearth.
    // World 10: its two camps are on one bank of the trunk river, which nobody can wade.
    let mut sim = world_knowing(10, 30, &[30], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let today = sim.now().day_index();
    let seekers: Vec<_> = adults_of(&sim, a)
        .into_iter()
        .filter(|&(id, _)| sim.people().person(id).is_some_and(|p| p.partner.is_none()))
        .map(|(id, _)| id)
        .collect();
    assert!(!seekers.is_empty());
    for &id in &seekers {
        sim.people_mut_for_tests().unmatched.insert(id, today);
    }
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    assert!(visits(&sim, a, b) > 0, "nobody went to look");
}

#[test]
fn a_tie_across_settlements_can_become_a_marriage_counted_and_known_as_kin() {
    // Two bands that know where each other camped. Every unpartnered adult of each holds warm ties
    // with those of the other sex in the other, as if they had met at visits, and all look for a
    // partner about daily. Those of the first are brothers and sisters, so none may marry another
    // at home: they find partners across (M5a slice AM; research 04-08 §1.1).
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let now = sim.now();
    let seeking = |sim: &Sim, s| -> Vec<(civ_core::PermanentId, civ_agents::Sex)> {
        let family = &sim.rules().people.family;
        adults_of(sim, s)
            .into_iter()
            .filter(|&(id, sex)| {
                sim.people()
                    .person(id)
                    .is_some_and(|p| p.partner.is_none() && family.seeks_at(sex, p.age_years(now)))
            })
            .collect()
    };
    let (here, there) = (seeking(&sim, a), seeking(&sim, b));
    assert!(!here.is_empty() && !there.is_empty());
    let ties = sim.rules().people.ties.clone();
    let mother = adults_of(&sim, a)
        .into_iter()
        .find(|&(id, sex)| sex == civ_agents::Sex::Female && here.iter().all(|h| h.0 != id))
        .map(|(id, _)| id)
        .expect("an older woman");
    {
        let day = now.day_index();
        let pop = sim.people_mut_for_tests();
        for &(x, _) in &here {
            pop.records.get_mut(&x).expect("on record").mother = Some(mother);
        }
        for &(x, sx) in &here {
            for &(y, sy) in &there {
                if sx == sy {
                    continue;
                }
                for _ in 0..10 {
                    pop.ties
                        .record(x, y, civ_agents::ties::Act::Hearth, 1.0, 0.0, day, &ties);
                    pop.ties
                        .record(y, x, civ_agents::ties::Act::Hearth, 1.0, 0.0, day, &ties);
                }
            }
        }
    }
    sim.rules_mut_for_tests()
        .expect("the rules are held once")
        .people
        .family
        .seek_per_month = [1.0, 1.0];
    sim.advance_minutes(30 * 24 * 60).expect("lives");

    let pop = sim.people();
    let marriages: u32 = pop.contacts.years.values().map(|c| c.marriages).sum();
    assert!(marriages > 0, "no marriage across");
    // Each who married into the other settlement lives there now, by marriage, and the couple's
    // household knows where they came from as where kin live.
    let mut moved = 0;
    for r in pop.records.values() {
        let [.., before, last] = r.residence.as_slice() else {
            continue;
        };
        if last.why != ResidenceWhy::Married || before.settlement == last.settlement {
            continue;
        }
        moved += 1;
        let Some(p) = pop.person(r.id) else {
            continue;
        };
        let kin = pop
            .known_places
            .of(p.household)
            .iter()
            .find(|k| Some(k.settlement) == before.settlement)
            .expect("the couple's household knows where the mover came from");
        assert!(matches!(
            kin.how,
            civ_agents::places::PlaceHow::Kin | civ_agents::places::PlaceHow::Founded
        ));
    }
    assert_eq!(moved, marriages, "every marriage across moved someone");
    // The chronicle says where they settled.
    let named = pop
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::Paired && !e.name.is_empty())
        .count();
    assert_eq!(named as u32, marriages);
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    let words = civ_sim::frames::people::contacts_words(&sim, a)
        + &civ_sim::frames::people::contacts_words(&sim, b);
    assert!(words.contains("marriage"), "{words}");
}

/// Makes `n` adults of settlement `s` children of `parent`, as if they had moved there.
fn kin_in(sim: &mut Sim, parent: civ_core::PermanentId, s: civ_core::PermanentId, n: usize) {
    let female = sim
        .people()
        .person(parent)
        .is_some_and(|p| p.sex == civ_agents::Sex::Female);
    let children: Vec<_> = adults_of(sim, s).into_iter().take(n).map(|x| x.0).collect();
    let pop = sim.people_mut_for_tests();
    for c in children {
        let r = pop.records.get_mut(&c).expect("on record");
        if female {
            r.mother = Some(parent);
        } else {
            r.father = Some(parent);
        }
    }
}

/// Half a day of its members' need in grain, and nothing else: what a household out of food that
/// gives up holds in these scenes, enough to walk on (the giving-up brief §3.2: a move needs the
/// walk's food).
/// The grain good, and the kilograms of it that are half a day of one person's need.
fn half_a_day_of_grain(sim: &Sim) -> (usize, f64) {
    let crop = &sim.rules().catalog.crops[0];
    let kcal = sim.rules().catalog.goods[crop.good].kcal_per_kg;
    let need = sim.rules().people.household.daily_kcal_per_person;
    (crop.good, 0.5 * need / kcal)
}

/// A household of settlement `s` with an adult and others, and that adult.
fn household_of(
    sim: &Sim,
    s: civ_core::PermanentId,
) -> (civ_core::PermanentId, civ_core::PermanentId) {
    let pop = sim.people();
    let mut found: Vec<_> = pop
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(s) && x.members.len() >= 3)
        .map(|(_, x)| (x.id, x.members[0]))
        .collect();
    found.sort();
    found[0]
}

#[test]
fn a_household_drawn_by_kin_elsewhere_moves_there_after_two_reviews() {
    // Five adults of the second settlement are children of a member of a household of the first:
    // once two of its reviews running find it worth more to live near them, it moves (M5a slice
    // AN, ADR-0018 §5). World 1: on world 3 the valley's river lies between the two villages and
    // no walk joins them, so a review weighs no move there (§9, "A residence move weighs only
    // places its people can walk to"; the next scene); here a walk joins them.
    let mut sim = world_knowing(1, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let cell = |sim: &Sim, p: (f32, f32)| civ_agents::population::cell_of(sim.map(), p);
    let walk = sim.nav().route(
        &sim.map().elevation,
        cell(&sim, sim.land().settlements[0].hearth_m),
        cell(&sim, sim.land().settlements[1].hearth_m),
        &|_| 0.0,
        20_000_000,
    );
    assert!(
        matches!(walk, civ_world::nav::RouteResult::Found(_)),
        "no walk from the first hearth to the second"
    );
    let (household, parent) = household_of(&sim, a);
    kin_in(&mut sim, parent, b, 5);
    let members = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .clone();
    sim.people_mut_for_tests().review_due.insert(household);
    sim.advance_minutes(24 * 60).expect("lives");
    assert!(
        sim.people().household(household).is_some(),
        "one review is not enough"
    );
    assert_eq!(
        sim.people()
            .leanings
            .get(&household)
            .map(|l| (l.settlement, l.reviews)),
        Some((b, 1))
    );
    sim.people_mut_for_tests().review_due.insert(household);
    sim.advance_minutes(24 * 60).expect("lives");

    let pop = sim.people();
    assert!(
        pop.household(household).is_none(),
        "the household it was is no more"
    );
    let moved: Vec<_> = members.iter().filter_map(|&m| pop.person(m)).collect();
    assert!(!moved.is_empty());
    let new = moved[0].household;
    for p in &moved {
        assert_eq!(p.household, new, "they moved together");
        let last = pop.records[&p.id].residence.last().expect("a stay");
        assert_eq!((last.settlement, last.why), (Some(b), ResidenceWhy::Moved));
    }
    assert_eq!(pop.household(new).and_then(|x| x.settlement), Some(b));
    let lived = pop.known_places.of(new).iter().find(|k| k.settlement == a);
    assert_eq!(
        lived.map(|k| k.how),
        Some(civ_agents::places::PlaceHow::Lived)
    );
    let people: u32 = pop.contacts.years.values().map(|c| c.moved).sum();
    assert_eq!(people as usize, members.len());
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::Moved && e.settlement == Some(b))
    );
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    let words = civ_sim::frames::people::contacts_words(&sim, b);
    assert!(words.contains("moved here from"), "{words}");
}

/// The thirty-fourth coverage pass (the destination-crowding calculation §3.2, §3.3): a household
/// that moves on its review holds word that it decided to go, every member at first hand, and saw
/// as it left how it was where it lived, as anyone living there sees: its share fed, what its
/// households could spare and its homes, its own among them.
#[test]
fn a_household_moving_on_its_review_holds_word_of_it_and_saw_how_it_was_where_it_lived() {
    use civ_agents::word::ClaimKind;
    let mut sim = world_knowing(1, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (household, parent) = household_of(&sim, a);
    kin_in(&mut sim, parent, b, 5);
    let members = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .clone();
    sim.people_mut_for_tests().review_due.insert(household);
    sim.advance_minutes(24 * 60).expect("lives");
    assert!(
        sim.people().household(household).is_some(),
        "one review is not enough"
    );
    let homes = |sim: &Sim| {
        sim.people()
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(a) && !x.members.is_empty())
            .count()
    };
    let (before, first) = (homes(&sim), sim.now().day_index());
    sim.people_mut_for_tests().review_due.insert(household);
    sim.advance_minutes(24 * 60).expect("lives");
    let pop = sim.people();
    assert!(pop.household(household).is_none(), "it moved");
    let new = pop.person(members[0]).expect("lives").household;
    let claim = pop
        .word
        .claims
        .iter()
        .find(|c| c.kind == ClaimKind::Going && c.settlement == b)
        .copied()
        .expect("word of its move");
    assert!(
        claim.subject.is_some_and(|s| members.contains(&s)),
        "{claim:?}"
    );
    assert!(
        (first..=sim.now().day_index()).contains(&claim.day),
        "{claim:?}"
    );
    assert!(
        members
            .iter()
            .filter(|&&m| pop.person(m).is_some())
            .all(|&m| pop.word.has_heard(m, claim.id))
    );
    let lived = pop
        .known_places
        .of(new)
        .iter()
        .find(|k| k.settlement == a)
        .and_then(|k| k.seen_slot())
        .expect("what it saw as it left");
    assert_eq!(lived.homes as usize, before, "{lived:?}");
    assert!(lived.spare.is_some_and(|s| s >= 0.0), "{lived:?}");
}

#[test]
fn a_household_drawn_by_kin_to_a_village_no_walk_reaches_does_not_move_there() {
    // World 3: the valley's river, too big to wade, lies between the two villages and no walk
    // joins them. Five adults of the second are children of a member of a household of the
    // first, so its reviews find the second worth more than staying, and before the residence
    // review asked for a route it moved there after two, its people left standing in the first,
    // cut off from their new home and stores (§9, "Movers who could never walk to their new
    // hearth"). Now the review weighs only places its people can walk to: it stays, leans
    // nowhere, and counts the place left out and wants the move across the water.
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let cell = |sim: &Sim, p: (f32, f32)| civ_agents::population::cell_of(sim.map(), p);
    let walk = sim.nav().route(
        &sim.map().elevation,
        cell(&sim, sim.land().settlements[0].hearth_m),
        cell(&sim, sim.land().settlements[1].hearth_m),
        &|_| 0.0,
        20_000_000,
    );
    assert!(
        matches!(walk, civ_world::nav::RouteResult::Unreachable),
        "a walk joins the two hearths"
    );
    let (household, parent) = household_of(&sim, a);
    kin_in(&mut sim, parent, b, 5);
    let members = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .clone();
    sim.people_mut_for_tests()
        .set_wants(civ_agents::wants::Wants::default());
    let before = sim.people().unwalked;
    sim.people_mut_for_tests().review_due.insert(household);
    sim.advance_minutes(24 * 60).expect("lives");
    // Its review, with everyone's kin as it counts them, found the second village worth most.
    let worth = sim.with_ctx_for_tests(|pop, ctx| pop.move_worth_for_tests(ctx, household));
    let best = worth
        .iter()
        .copied()
        .filter(|&(_, v)| v > 0.0)
        .max_by(|x, y| x.1.total_cmp(&y.1).then(y.0.cmp(&x.0)));
    assert_eq!(
        best.map(|x| x.0),
        Some(b),
        "the second village is worth most: {worth:?}"
    );
    assert!(
        !sim.people().leanings.contains_key(&household),
        "it leans toward a village no walk reaches"
    );
    sim.people_mut_for_tests().review_due.insert(household);
    sim.advance_minutes(24 * 60).expect("lives");
    let pop = sim.people();
    assert_eq!(
        pop.household(household).and_then(|x| x.settlement),
        Some(a),
        "it stays where its people can walk home"
    );
    assert!(!pop.leanings.contains_key(&household), "it leans nowhere");
    for &m in &members {
        let Some(p) = pop.person(m) else {
            continue;
        };
        assert_eq!(p.household, household);
        let last = pop.records[&m].residence.last().expect("a stay");
        assert_ne!(last.why, ResidenceWhy::Moved);
    }
    assert!(
        !pop.chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::Moved && e.settlement == Some(b))
    );
    assert_eq!(
        pop.unwalked.moves_no_route - before.moves_no_route,
        2,
        "the second village is left out at each review"
    );
    let half = sim.rules().people.places.use_half_life_days;
    let wanted: Vec<_> = pop
        .wants()
        .held(household, sim.now().day_index(), half)
        .filter(|w| w.kind == civ_agents::wants::WantKind::Move)
        .collect();
    assert!(!wanted.is_empty(), "the move is wanted across the water");
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn sickness_a_household_believes_at_home_weighs_toward_every_place_it_knows() {
    // Its members hold word that three households of their settlement had sickness lately (M6a
    // slice BA, ADR-0021 §7): every other place it knows is worth `w_sickness` times that share
    // more, since it knows of none there.
    use civ_agents::word::{Claim, ClaimKind};
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let a = sim.land().settlements[0].id;
    let (household, _) = household_of(&sim, a);
    let worth =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.move_worth_for_tests(ctx, household));
    let before = worth(&mut sim);
    assert!(!before.is_empty(), "it knows another place");
    let here: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a))
        .map(|(_, x)| x.id)
        .collect();
    let member = sim.people().household(household).expect("lives").members[0];
    let today = sim.now().day_index();
    {
        let pop = sim.people_mut_for_tests();
        for &h in &here[..3] {
            let c = pop.word.make(Claim {
                fire: None,
                event: None,
                id: 0,
                kind: ClaimKind::Sickness,
                settlement: a,
                day: today,
                subject: Some(h),
                grievance: None,
                suspected: None,
            });
            pop.word.hear(member, c, today, None, None);
        }
    }
    let after = worth(&mut sim);
    let w = sim.rules().people.moving.w_sickness;
    let share = 3.0 / here.len() as f64;
    for ((s, x), (t, y)) in before.iter().zip(&after) {
        assert_eq!(s, t);
        assert!((y - x - w * share).abs() < 1e-9, "{x} then {y}");
    }
}

#[test]
fn the_travel_a_household_holds_weighs_toward_a_place_whose_people_travel_less() {
    // M8b slice CR, second part (the transport brief §1.7: "where to live weighs the walk"): its
    // members travelling two hours a day, as it holds them, against an hour and a half a day for
    // a resident of every place it knows, makes each worth `w_walk` times half an hour of a
    // 16-hour waking day more; holding too little of its days, nothing.
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let a = sim.land().settlements[0].id;
    let (household, _) = household_of(&sim, a);
    let worth =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.move_worth_for_tests(ctx, household));
    let others: Vec<_> = sim
        .land()
        .settlements
        .iter()
        .map(|s| s.id)
        .filter(|&s| s != a)
        .collect();
    let today = sim.now().day_index();
    {
        let travel = &mut sim.people_mut_for_tests().travel;
        *travel = Default::default();
        for &s in &others {
            let y = travel.years.entry((0, s)).or_default();
            y.days[civ_agents::travel::Occupation::Fields as usize][5] = 10;
            y.minutes[civ_agents::travel::Occupation::Fields as usize] = 900.0;
        }
        travel.households.insert(
            household,
            civ_agents::travel::HouseholdTravel {
                minutes: 3.0 * 120.0,
                days: 3.0,
                day: today,
            },
        );
    }
    let few = worth(&mut sim);
    assert!(!few.is_empty(), "it knows another place");
    sim.people_mut_for_tests()
        .travel
        .households
        .get_mut(&household)
        .map(|h| {
            h.minutes = 30.0 * 120.0;
            h.days = 30.0;
        })
        .expect("held");
    let after = worth(&mut sim);
    let w = sim.rules().people.moving.w_walk;
    assert!(w > 0.0);
    for ((s, x), (t, y)) in few.iter().zip(&after) {
        assert_eq!(s, t);
        assert!((y - x - w * 30.0 / 960.0).abs() < 1e-9, "{x} then {y}");
    }
}

#[test]
fn raids_heard_of_at_home_weigh_toward_elsewhere_and_raids_there_against_it() {
    // M6c slice BJ, step two (ADR-0023 §10): two raids its members heard of on their own
    // settlement make every other place it knows worth `w_raids` times 2/3 more; one heard of on
    // the place weighed takes back `w_raids` times 1/2 of that.
    use civ_agents::word::{Claim, ClaimKind};
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let a = sim.land().settlements[0].id;
    let (household, _) = household_of(&sim, a);
    let worth =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.move_worth_for_tests(ctx, household));
    let before = worth(&mut sim);
    assert!(!before.is_empty(), "it knows another place");
    let member = sim.people().household(household).expect("lives").members[0];
    let today = sim.now().day_index();
    let raid = |pop: &mut civ_agents::Population, at: civ_core::PermanentId, event: u32| {
        let c = pop.word.make(Claim {
            fire: None,
            event: Some(event),
            id: 0,
            kind: ClaimKind::Raid,
            settlement: at,
            day: today,
            subject: None,
            grievance: None,
            suspected: None,
        });
        pop.word.hear(member, c, today, None, None);
    };
    {
        let pop = sim.people_mut_for_tests();
        raid(pop, a, 1);
        raid(pop, a, 2);
    }
    let after = worth(&mut sim);
    let w = sim.rules().people.moving.w_raids;
    for ((s, x), (t, y)) in before.iter().zip(&after) {
        assert_eq!(s, t);
        assert!((y - x - w * 2.0 / 3.0).abs() < 1e-9, "{x} then {y}");
    }
    let (there, _) = after[0];
    raid(sim.people_mut_for_tests(), there, 3);
    let last = worth(&mut sim);
    assert!((last[0].1 - after[0].1 + w * 0.5).abs() < 1e-9);
    for ((_, y), (_, z)) in after.iter().zip(&last).skip(1) {
        assert!(
            (y - z).abs() < 1e-9,
            "a raid elsewhere changes nothing here"
        );
    }
}

#[test]
fn a_household_out_of_food_goes_where_its_kin_are_and_its_kin_follow() {
    // Just before midnight the whole first settlement is out of food and worn down, and gives up
    // at the first chance. The household with kin in the second goes there, and the households of
    // the band, kin of those who just went, follow them, one after another (research 05-06 §1.2:
    // chain migration); none is drawn beyond the map while kin are a walk away (M5a slice AN,
    // ADR-0018 §3, §5).
    // World 10: its two camps are on one bank of the trunk river, which nobody can wade. The
    // household with kin in the second saw yesterday that they are fed and have food to spare: by
    // the prior of what a home spares alone, going is worth 0.03 more than staying to it, so near
    // that it stays four times in ten, and the scene turned on one draw. The others, each with kin
    // in that household, weigh the place by that prior: those who went before draw them there.
    let mut sim = world_knowing(10, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (household, parent) = household_of(&sim, a);
    kin_in(&mut sim, parent, b, 5);
    let of_it = |x: &Sim, p| {
        x.people()
            .household(household)
            .expect("lives")
            .members
            .contains(&p)
    };
    let (other, sex) = adults_of(&sim, a)
        .into_iter()
        .find(|&(p, _)| p != parent && of_it(&sim, p))
        .expect("a second adult");
    let heads: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && x.id != household)
        .filter_map(|(_, x)| x.members.first().copied())
        .collect();
    for head in heads {
        let r = sim
            .people_mut_for_tests()
            .records
            .get_mut(&head)
            .expect("on record");
        if sex == civ_agents::Sex::Female {
            r.mother = Some(other);
        } else {
            r.father = Some(other);
        }
    }
    let to_midnight = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - 10;
    sim.advance_minutes(to_midnight).expect("lives");
    let now = sim.now();
    let members = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .clone();
    sim.rules_mut_for_tests()
        .expect("the rules are held once")
        .people
        .household
        .leave_per_day = 1.0;
    let (grain, per) = half_a_day_of_grain(&sim);
    let params = sim.rules().people.clone();
    {
        let pop = sim.people_mut_for_tests();
        let mut starving = Vec::new();
        for (_, x) in pop.households.iter_mut() {
            if x.settlement == Some(a) {
                x.stores.iter_mut().for_each(|kg| *kg = 0.0);
                x.stores[grain] = per * x.members.len() as f64;
                x.stores_at = now;
                starving.extend(x.members.iter().copied());
            }
        }
        for (_, p) in pop.people.iter_mut() {
            if starving.contains(&p.id) {
                p.energy_kcal =
                    (-0.35 * civ_agents::population::reserve_kcal(p, now, &params)) as f32;
                p.burn_kcal_min = 0.0;
                p.needs_at = now;
            }
        }
    }
    kin_s_food_seen(&mut sim, &[household], b);
    let before = worth_of_going(&mut sim, a, b, true);
    // They decide at midnight and walk the next day (the giving-up brief §3.4): a day on. Those
    // left hold going there worth more than they did, whatever they have seen or heard since of
    // the food there, for their kin live there now; the next night too they have food for the walk.
    sim.advance_minutes(24 * 60).expect("lives");
    let after = worth_of_going(&mut sim, a, b, true);
    assert!(!after.is_empty(), "some are left");
    for (h, worth) in &after {
        let was = before.iter().find(|x| x.0 == *h).expect("weighed before").1;
        assert!(
            *worth > was + 0.01,
            "household {h}: {was} before its kin went, {worth} after"
        );
    }
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.settlement == Some(a) {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[grain] = per * x.members.len() as f64;
            x.stores_at = now;
        }
    }
    sim.advance_minutes(23 * 60).expect("lives");

    let pop = sim.people();
    let p = pop.person(members[0]).expect("still in the world");
    assert_eq!(
        pop.household(p.household).and_then(|x| x.settlement),
        Some(b),
        "they went to their kin"
    );
    assert!(pop.records[&members[0]].left.is_none());
    let moved: Vec<_> = pop
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::Moved)
        .collect();
    assert!(moved.len() > 1, "kin followed");
    assert!(moved.iter().all(|e| e.settlement == Some(b)));
    let left = pop.records.values().filter(|r| r.left.is_some()).count();
    assert_eq!(left, 0, "nobody went beyond the map");
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
}

#[test]
fn a_household_giving_up_goes_where_those_it_knows_go_the_same_night_whoever_chose_first() {
    // Two households of the first settlement give up the same night. The second (by id) has kin
    // in the second settlement; the first has no kin anywhere and knows nobody but the second's
    // people. It goes where they go, though it made up its mind first: chain migration does not
    // turn on which household is counted first (research 05-06 §1.2; ADR-0018 §3). Before, it
    // was drawn nowhere at the moment it chose and went beyond the map, its acquaintances
    // following their kin a moment later.
    let mut sim = world_knowing(10, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let mut homes: Vec<(civ_core::PermanentId, Vec<civ_core::PermanentId>)> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && x.members.len() >= 3)
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    homes.sort();
    let (first, first_members) = homes[0].clone();
    let (second, second_members) = homes.last().expect("households").clone();
    assert!(first < second);
    kin_in(&mut sim, second_members[0], b, 5);
    let (grain, per) = half_a_day_of_grain(&sim);
    let params = sim.rules().people.clone();
    {
        let pop = sim.people_mut_for_tests();
        for m in &first_members {
            let r = pop.records.get(m).expect("on record");
            assert!(
                r.mother.is_none_or(|q| first_members.contains(&q))
                    && r.father.is_none_or(|q| first_members.contains(&q)),
                "no kin outside the household"
            );
        }
    }
    let to_midnight = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - 10;
    sim.advance_minutes(to_midnight).expect("lives");
    let now = sim.now();
    let day = now.day_index();
    sim.rules_mut_for_tests()
        .expect("the rules are held once")
        .people
        .household
        .leave_per_day = 1.0;
    let ties = sim.rules().people.ties.clone();
    {
        let pop = sim.people_mut_for_tests();
        // The first's people know the second's, and nobody else.
        for &m in &first_members {
            pop.ties.forget_holder(m);
            let known: Vec<civ_agents::ties::Tie> = second_members
                .iter()
                .map(|&q| civ_agents::ties::Tie {
                    familiarity: 0.3,
                    warmth: 0.03,
                    ..civ_agents::ties::Tie::new(q, day, &ties)
                })
                .collect();
            pop.ties.restore(m, known);
        }
        let mut starving = Vec::new();
        for (_, x) in pop.households.iter_mut() {
            if x.id == first || x.id == second {
                x.stores.iter_mut().for_each(|kg| *kg = 0.0);
                x.stores[grain] = per * x.members.len() as f64;
                x.stores_at = now;
                starving.extend(x.members.iter().copied());
            }
        }
        for (_, p) in pop.people.iter_mut() {
            if starving.contains(&p.id) {
                p.energy_kcal =
                    (-0.35 * civ_agents::population::reserve_kcal(p, now, &params)) as f32;
                p.burn_kcal_min = 0.0;
                p.needs_at = now;
            }
        }
    }
    // Re-read for the giving-up brief, slice 1 (§3.3: chain migration stays, residence changing
    // on arrival): the night's choices are drawn, so what is pinned is how the plans weigh, not
    // one draw's destination. The second, with kin there, weighs the second settlement above
    // staying. The first, knowing only the second's people, weighs it higher on its second look
    // once the second has chosen to go there than on its first, whichever was counted first.
    let views = |sim: &mut Sim, h: civ_core::PermanentId, pass: u64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, h, 0.0, 0.0, pass))
    };
    let to_b = |v: &[civ_agents::population::PlanView]| {
        v.iter()
            .find(|p| p.to == Some(civ_agents::giving_up::MoveTo::Settlement(b)))
            .copied()
    };
    let second_views = views(&mut sim, second, 0);
    let stay = second_views
        .iter()
        .find(|p| p.to.is_none())
        .map_or(0.0, |p| p.share);
    let kin_there = to_b(&second_views).expect("the second weighs its kin's settlement");
    assert!(kin_there.share > stay, "{second_views:?}");
    let alone = to_b(&views(&mut sim, first, 1)).expect("the first weighs it");
    sim.people_mut_for_tests().moves.insert(
        second,
        civ_agents::giving_up::PendingMove {
            to: civ_agents::giving_up::MoveTo::Settlement(b),
            day,
            pace: 1.0,
            food_kcal: 0.0,
            water_kg: 0.0,
            movers: Vec::new(),
            pulled: Vec::new(),
        },
    );
    let followed = to_b(&views(&mut sim, first, 1)).expect("the first weighs it");
    assert!(followed.value > alone.value, "{followed:?} {alone:?}");
    // On its first look it does not count them there: their residence has not changed.
    let first_look = to_b(&views(&mut sim, first, 0)).expect("weighed");
    assert!((first_look.value - alone.value).abs() < 1e-12);
    sim.people_mut_for_tests().moves.remove(&second);
    // And a night lived so keeps the accounts.
    sim.advance_minutes(23 * 60).expect("lives");
    assert!(sim.people().residence_problems().is_empty());
}

#[test]
fn households_fleeing_hunger_do_not_flee_back_to_the_hungry_place_they_left() {
    // Both settlements are out of food and their people worn down, with no crop of theirs
    // coming. Households that give up go where their kin and acquaintances are, but once there,
    // as hungry, they do not go back to the place they left, whose hunger they saw as they went
    // (research 05-06 §1.4: famine migration follows expected access to food). Before, a place
    // left was remembered with no impression of its food, so kin and acquaintances there drew a
    // household back whatever it had seen: in this scene 227 moves in 30 days among 91 people
    // (373 in 60, one of them moving nine times), each leaving its fields and home behind, as
    // the dashboard's worlds that died out moved 23-42 people per 100 a year. Now each moves at
    // most once, and a household drawn nowhere goes beyond the map, as one always has. Every
    // household has kin in the other place and gives up at the first chance, so that some go by the
    // core's rules, whichever draw one of them makes. Once there they have no food for the walk
    // back, so that none goes, whatever it remembers; what the memory of the hunger does is read
    // from what they would weigh with that food in hand.
    let mut sim = world_knowing(10, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    kin_for_each_household(&mut sim, a, b);
    let to_midnight = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - 10;
    sim.advance_minutes(to_midnight).expect("lives");
    let start = sim.now();
    sim.rules_mut_for_tests()
        .expect("the rules are held once")
        .people
        .household
        .leave_per_day = 1.0;
    let params = sim.rules().people.clone();
    let (grain, per) = half_a_day_of_grain(&sim);
    {
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut() {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[grain] = per * x.members.len() as f64;
            x.stores_at = start;
        }
        for (_, p) in pop.people.iter_mut() {
            let reserve = civ_agents::population::reserve_kcal(p, start, &params);
            p.energy_kcal = (-0.45 * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = start;
        }
    }
    sim.advance_minutes(24 * 60).expect("lives");
    // Those who went remember that they left hunger, and hold going back worth less for it.
    let mut came = 0;
    for (here, left) in [(a, b), (b, a)] {
        let back = worth_of_going(&mut sim, here, left, false);
        let unseen = worth_of_going(&mut sim, here, left, true);
        for ((h, worth), (_, forgetting)) in back.iter().zip(&unseen) {
            let known = sim.people().known_places.of(*h);
            let k = known.iter().find(|k| k.settlement == left).expect("known");
            if k.how != civ_agents::places::PlaceHow::Lived {
                continue;
            }
            came += 1;
            assert_eq!(k.seen_food(), Some(0.0), "household {h} saw its hunger");
            assert!(
                worth + 1e-3 < *forgetting,
                "household {h}: going back is worth {worth}, and {forgetting} had it seen nothing"
            );
        }
    }
    assert!(came > 0, "some who went could weigh going back");
    sim.advance_minutes(29 * 24 * 60).expect("lives");

    let pop = sim.people();
    let mut moved = 0;
    for r in pop.records.values() {
        let stays: Vec<_> = r
            .residence
            .iter()
            .filter(|s| s.since > start && s.why == ResidenceWhy::Moved)
            .collect();
        moved += stays.len();
        let lived = r.residence_at(start);
        assert!(
            stays.iter().all(|s| s.settlement != lived),
            "{} went back to the hungry place they left: {:?}",
            r.given,
            r.residence
        );
        assert!(stays.len() <= 1, "{} moved {} times", r.given, stays.len());
    }
    assert!(moved > 0, "households gave up and went to those they know");
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
}

#[test]
fn hungry_families_go_to_the_kin_whose_food_they_have_seen_by_the_core_s_own_rules() {
    // Every household of one settlement is out of food and worn down, and each has kin in the
    // other, where its people saw yesterday that all are fed and a year's food for as many as live
    // there lies to spare (half of what there is). Nothing of the core's rules is changed but the
    // hazard, at its fullest: what a home is believed to spare unseen, and the crowding of those
    // who might go too, are as built. Each weighs going above staying, they go the next day, nobody
    // goes beyond the map, and their kin feed them (research 05-06 §1.4: famine migration follows
    // expected access to food, and households seek relatives). In world 1 the first settlement
    // hungers, in world 10 the second.
    for (seed, hungry, fed) in [(1, 0, 1), (10, 1, 0)] {
        let mut sim = world_knowing(seed, 50, &[50], true).expect("generates");
        let place = |sim: &Sim, i: usize| sim.land().settlements[i].clone();
        let (from, to) = (place(&sim, hungry), place(&sim, fed));
        assert!(walk_joins(&sim, from.hearth_m, to.hearth_m), "world {seed}");
        let (a, b) = (from.id, to.id);
        let homes = kin_for_each_household(&mut sim, a, b);
        let to_midnight = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - 10;
        sim.advance_minutes(to_midnight).expect("lives");
        let start = sim.now();
        sim.rules_mut_for_tests()
            .expect("the rules are held once")
            .people
            .household
            .leave_per_day = 1.0;
        let (grain, half_day) = half_a_day_of_grain(&sim);
        let params = sim.rules().people.clone();
        {
            let pop = sim.people_mut_for_tests();
            for (_, x) in pop.households.iter_mut() {
                let people = x.members.len() as f64;
                if x.settlement == Some(a) {
                    x.stores.iter_mut().for_each(|kg| *kg = 0.0);
                    x.stores[grain] = half_day * people;
                    x.stores_at = start;
                }
            }
            let members: Vec<_> = homes.iter().flat_map(|h| h.1.iter().copied()).collect();
            for (_, p) in pop
                .people
                .iter_mut()
                .filter(|(_, p)| members.contains(&p.id))
            {
                let reserve = civ_agents::population::reserve_kcal(p, start, &params);
                p.energy_kcal = (-0.35 * reserve) as f32;
                p.burn_kcal_min = 0.0;
                p.needs_at = start;
            }
        }
        let ids: Vec<_> = homes.iter().map(|h| h.0).collect();
        kin_s_food_seen(&mut sim, &ids, b);
        for (h, _) in &homes {
            let plans = sim
                .with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, *h, 0.0, 0.0, 0));
            let share = |to: Option<civ_agents::giving_up::MoveTo>| {
                plans.iter().find(|p| p.to == to).map_or(0.0, |p| p.share)
            };
            let there = share(Some(civ_agents::giving_up::MoveTo::Settlement(b)));
            assert!(
                there > share(None),
                "world {seed}, household {h}: {plans:?}"
            );
        }
        // They decide at midnight and walk the next day; then ten days with their kin.
        sim.advance_minutes(23 * 60).expect("lives");
        let gone: Vec<_> = homes
            .iter()
            .filter(|(_, m)| {
                let p = sim.people().person(m[0]).expect("still in the world");
                sim.people()
                    .household(p.household)
                    .and_then(|x| x.settlement)
                    == Some(b)
            })
            .collect();
        assert!(
            gone.len() * 4 >= homes.len() * 3,
            "world {seed}: {} of {} households went to their kin",
            gone.len(),
            homes.len()
        );
        sim.advance_minutes(10 * 24 * 60).expect("lives");
        let pop = sim.people();
        assert!(
            pop.records.values().all(|r| r.left.is_none()),
            "nobody left the map"
        );
        let (mut worn, mut people) = (0.0, 0.0);
        for m in gone.iter().flat_map(|h| &h.1) {
            assert!(pop.records[m].died.is_none(), "died with their kin");
            worn += civ_agents::population::depleted(
                pop.person(*m).expect("lives"),
                sim.now(),
                &params,
            );
            people += 1.0;
        }
        assert!(
            worn / people < 0.2,
            "world {seed}: their kin feed them: {}",
            worn / people
        );
        assert!(
            pop.residence_problems().is_empty(),
            "{:?}",
            pop.residence_problems()
        );
    }
}

type Homes = Vec<(civ_core::PermanentId, Vec<civ_core::PermanentId>)>;

/// Every household of settlement `a` given kin in `b`: each adult there is made a child of the
/// first member of one of them, in turn. The households, by id, and their members.
fn kin_for_each_household(
    sim: &mut Sim,
    a: civ_core::PermanentId,
    b: civ_core::PermanentId,
) -> Homes {
    let mut homes: Homes = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && !x.members.is_empty())
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    homes.sort();
    let kids: Vec<_> = adults_of(sim, b).into_iter().map(|x| x.0).collect();
    assert!(kids.len() >= homes.len(), "kin for every household");
    for (i, c) in kids.iter().enumerate() {
        let parent = homes[i % homes.len()].1[0];
        let female = sim
            .people()
            .person(parent)
            .is_some_and(|p| p.sex == civ_agents::Sex::Female);
        let pop = sim.people_mut_for_tests();
        let r = pop.records.get_mut(c).expect("on record");
        if female {
            r.mother = Some(parent);
        } else {
            r.father = Some(parent);
        }
    }
    homes
}

/// Two years' food held by every household of settlement `b`, and the households `by` having seen
/// yesterday that all there are fed and half of that lies to spare.
fn kin_s_food_seen(sim: &mut Sim, by: &[civ_core::PermanentId], b: civ_core::PermanentId) {
    let (grain, half_day) = half_a_day_of_grain(sim);
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    let (mut people, mut homes) = (0, 0);
    for (_, x) in pop.households.iter_mut() {
        if x.settlement == Some(b) && !x.members.is_empty() {
            x.stores[grain] = half_day * 2.0 * 730.0 * x.members.len() as f64;
            x.stores_at = now;
            people += x.members.len();
            homes += 1;
        }
    }
    for h in by {
        let known = pop.known_places.known.get_mut(h).expect("knows places");
        let k = known.iter_mut().find(|k| k.settlement == b).expect("known");
        k.food = Some(1.0);
        k.food_day = Some(now.day_index() - 1);
        k.food_how = civ_agents::places::FoodHow::Seen;
        k.spare = Some(people as f32 * 365.0);
        k.homes = homes;
    }
    pop.forget_views();
}

/// What each household of settlement `from` holds going to `to` to be worth above staying, by
/// household, were half a day's food in hand for the walk, and if `forgetting` had it neither seen
/// nor heard of the food there. Asked only: what it holds and knows is put back.
fn worth_of_going(
    sim: &mut Sim,
    from: civ_core::PermanentId,
    to: civ_core::PermanentId,
    forgetting: bool,
) -> Vec<(civ_core::PermanentId, f64)> {
    let (grain, half_day) = half_a_day_of_grain(sim);
    let now = sim.now();
    let mut homes: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(from) && !x.members.is_empty())
        .map(|(at, x)| (x.id, at))
        .collect();
    homes.sort_by_key(|h| h.0);
    let there = Some(civ_agents::giving_up::MoveTo::Settlement(to));
    let mut out = Vec::new();
    for (id, at) in homes {
        let pop = sim.people_mut_for_tests();
        let known = pop.known_places.known.get(&id).cloned();
        if let Some(k) = pop
            .known_places
            .known
            .get_mut(&id)
            .and_then(|l| l.iter_mut().find(|k| k.settlement == to))
            .filter(|_| forgetting)
        {
            (k.food, k.food_day, k.spare, k.homes) = (None, None, None, 0);
            (k.told_food, k.told_day, k.told_spare, k.told_homes) = (None, None, None, 0);
        }
        let x = pop.households.get_mut(at).expect("lives");
        let held = (x.stores.clone(), x.stores_at);
        x.stores.iter_mut().for_each(|kg| *kg = 0.0);
        x.stores[grain] = half_day * x.members.len() as f64;
        x.stores_at = now;
        let plans =
            sim.with_ctx_for_tests(|pop, ctx| pop.give_up_plans_for_tests(ctx, id, 0.0, 0.0, 0));
        out.extend(plans.iter().find(|p| p.to == there).map(|p| (id, p.value)));
        let pop = sim.people_mut_for_tests();
        let x = pop.households.get_mut(at).expect("lives");
        (x.stores, x.stores_at) = held;
        if let Some(known) = known {
            pop.known_places.known.insert(id, known);
        }
    }
    out
}

/// Sowing late costs `sim`'s crops nothing (for scenes whose crops are sown out of season).
fn crop_sown_in_time(sim: &mut Sim) {
    for c in &mut sim
        .rules_mut_for_tests()
        .expect("the rules are held once")
        .catalog
        .crops
    {
        c.late_sowing_loss_per_day = 0.0;
    }
}

/// The premise of the scenes written before the destination-crowding calculation that send
/// households to fed kin: the second settlement is believed to have room for every household
/// that goes there. With only the prior of what a home spares (`prior_spare_days`, 25) and the
/// whole first settlement short, each household now expects its share of the second's spare to
/// cover a small part of its need, and none went; that is the calculation working, so the
/// premise is re-established by the prior, as `giving_up.rs`'s `world_knowing` does.
fn room_for_all(sim: &mut Sim) {
    sim.rules_mut_for_tests()
        .expect("the rules are held once")
        .people
        .giving_up
        .prior_spare_days = 365_000.0;
}

/// World 10 just before a midnight: every household of the first settlement out of food, its
/// people a third into their bodies' reserve, each with a field sown whose crop, about a year and
/// a fifth of its food, ripens `ripe_in` days on, and every adult of the second, which keeps its
/// food, a child of the first member of one of them. The first settlement and its people.
/// The second is believed to have room for all (`room_for_all`).
fn hungry_before_a_harvest(
    ripe_in: i64,
) -> (Sim, civ_core::PermanentId, Vec<civ_core::PermanentId>) {
    use civ_land::{Field, FieldSoil, FieldStage, Party, RectCm};
    let mut sim = world_knowing(10, 50, &[50], true).expect("generates");
    room_for_all(&mut sim);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let mut homes: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a))
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    homes.sort();
    let kids: Vec<_> = adults_of(&sim, b).into_iter().map(|x| x.0).collect();
    {
        let pop = sim.people_mut_for_tests();
        for (i, c) in kids.iter().enumerate() {
            let parent = homes[i % homes.len()].1[0];
            let female = pop
                .person(parent)
                .is_some_and(|p| p.sex == civ_agents::Sex::Female);
            let r = pop.records.get_mut(c).expect("on record");
            if female {
                r.mother = Some(parent);
            } else {
                r.father = Some(parent);
            }
        }
    }
    let to_midnight = 24 * 60 - sim.now().minutes().rem_euclid(24 * 60) - 10;
    sim.advance_minutes(to_midnight).expect("lives");
    // The crop ripens `ripe_in` days after 1 March, so it was sown in the winter before, far past
    // the content's spring sowing window: lateness would take all of it. The scene is of a crop
    // that brings what it promises, so sowing late costs nothing here.
    crop_sown_in_time(&mut sim);
    let start = sim.now();
    let day = start.day_index();
    let params = sim.rules().people.clone();
    let crop = sim.rules().catalog.crops[0].clone();
    let kcal_kg = sim.rules().catalog.goods[crop.good].kcal_per_kg;
    let hearth = sim.land().settlements[0].hearth_m;
    let mut members = Vec::new();
    for (i, (h, m)) in homes.iter().enumerate() {
        let year = m.len() as f64 * params.household.daily_kcal_per_person * 365.0;
        let ha = 1.2 * year / ((crop.yield_kg_per_ha - crop.seed_kg_per_ha) * kcal_kg);
        let side = (ha * 1.0e4).sqrt();
        let at =
            |o: f32, k: usize| ((f64::from(o) + 40.0 + k as f64 * (side + 5.0)) * 100.0) as i32;
        let id = sim.allocate_id_for_tests();
        sim.land_mut_for_tests().fields.push(Field {
            id,
            household: *h,
            holder: Party::Household(*h),
            lease: None,
            rect: RectCm {
                x: at(hearth.0, i % 4),
                y: at(hearth.1, i / 4),
                w: (side * 100.0) as i32,
                h: (side * 100.0) as i32,
            },
            crop: 0,
            stage: FieldStage::Sown,
            stage_since: start,
            work_h: 0.0,
            tended_h: 1.0e6,
            ground: 1.0,
            clear_h_per_ha: 0.0,
            broken: true,
            sown_day: day + ripe_in - i64::from(crop.grow_days),
            sown_share: 1.0,
            sheaves_kg: 0.0,
            home_kg: 0.0,
            harvests: 0,
            water_mm: 100.0,
            need_mm: 0.0,
            got_mm: 0.0,
            soil: FieldSoil {
                fast_n: 50.0,
                slow_n: 1000.0,
                supply_n: 100.0,
                record: Vec::new(),
            },
            last_flood_depth_cm: 0,
            submerged_days: 0,
            reserved: None,
            left_by: None,
        });
        members.extend(m.iter().copied());
    }
    let (grain, per) = half_a_day_of_grain(&sim);
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut() {
        if x.settlement == Some(a) {
            x.stores.iter_mut().for_each(|kg| *kg = 0.0);
            x.stores[grain] = per * x.members.len() as f64;
            x.stores_at = start;
        }
    }
    for (_, p) in pop.people.iter_mut() {
        if members.contains(&p.id) {
            let reserve = civ_agents::population::reserve_kcal(p, start, &params);
            p.energy_kcal = (-0.35 * reserve) as f32;
            p.burn_kcal_min = 0.0;
            p.needs_at = start;
        }
    }
    (sim, a, members)
}

#[test]
fn a_household_that_cannot_reach_its_harvest_goes_to_fed_kin_and_one_whose_harvest_is_near_stays() {
    // Recurring red follow-up (plan §9, 2026-11-04): households gave up a full year's harvest
    // 38-43 days off. Here every household of the first settlement is out of food, a third into
    // its bodies' reserve (about 25 days of their need), with nothing its neighbours could spare
    // and no common store, and a crop of about a year and a fifth of its food standing. With the
    // crop 10 days off, within the month the content holds a household for, nobody gives up.
    // With it 40 days off (46 to the first grain in), households weigh leaving at 0.073 a day
    // for the 10 days before that month begins, as they would were it 90 or 180 days off: no
    // means they have bridges the wait. Research 05-06 §1.4 has famine migration follow expected
    // access to food and households seek relatives, and those that go to their fed kin in the
    // second settlement live and are soon fed. Decided on this scene: in 48 days, 7 of the 30
    // who stayed died of hunger and none of the 20 who went; had every household stayed, 16 of
    // the 50 would have died, 11 of them children.
    let (mut sim, a, members) = hungry_before_a_harvest(10);
    let start = sim.now();
    sim.advance_minutes(10 * 24 * 60).expect("lives");
    let gone = |sim: &Sim| {
        members
            .iter()
            .filter(|m| {
                let r = &sim.people().records[*m];
                r.left.is_some()
                    || r.residence
                        .iter()
                        .any(|s| s.since > start && s.why == ResidenceWhy::Moved)
            })
            .count()
    };
    assert_eq!(gone(&sim), 0, "nobody gives up a harvest ten days off");

    let (mut sim, _, members) = hungry_before_a_harvest(40);
    let start = sim.now();
    sim.advance_minutes(20 * 24 * 60).expect("lives");
    let pop = sim.people();
    let params = &sim.rules().people;
    let mut moved = 0;
    let mut worn = 0.0;
    for m in &members {
        let r = &pop.records[m];
        let went = r
            .residence
            .iter()
            .any(|s| s.since > start && s.why == ResidenceWhy::Moved);
        if !went {
            continue;
        }
        moved += 1;
        assert!(
            r.died.is_none(),
            "{} died after going to their kin",
            r.given
        );
        let p = pop.person(*m).expect("lives");
        assert_ne!(
            pop.household(p.household).and_then(|x| x.settlement),
            Some(a),
            "{} went to their kin",
            r.given
        );
        worn += civ_agents::population::depleted(p, sim.now(), params);
    }
    assert!(moved > 0, "households that cannot reach their harvest go");
    assert!(
        worn / f64::from(moved) < 0.1,
        "their kin feed them: {:.3} of their reserve drawn",
        worn / f64::from(moved)
    );
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
}

#[test]
fn an_exile_goes_where_kin_live_and_one_drawn_nowhere_leaves_the_map() {
    // Two settlements that know where each other camped. One adult of the first has kin in the
    // second; another has none there. Exiled, the first lives on near their kin; the second goes
    // beyond the map, as exiles did before (M5a slice AN; ADR-0015 §5, ADR-0018 §3).
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (_, parent) = household_of(&sim, a);
    kin_in(&mut sim, parent, b, 3);
    let kinless = {
        let pop = sim.people();
        let parents_kin = pop.records[&parent].mother;
        adults_of(&sim, a)
            .into_iter()
            .map(|x| x.0)
            .find(|&x| {
                x != parent
                    && pop.records[&x].mother != parents_kin
                    && pop.records[&x].mother != Some(parent)
                    && pop.records[&x].father != Some(parent)
            })
            .expect("someone with no kin there")
    };
    sim.exile_for_tests(parent);
    sim.exile_for_tests(kinless);
    sim.advance_minutes(60).expect("goes on");

    let pop = sim.people();
    let p = pop.person(parent).expect("still in the world");
    let home = pop
        .household(p.household)
        .expect("a household of their own");
    assert_eq!((home.settlement, home.members.len()), (Some(b), 1));
    let last = pop.records[&parent].residence.last().expect("a stay");
    assert_eq!((last.settlement, last.why), (Some(b), ResidenceWhy::Exiled));
    assert!(pop.records[&parent].left.is_none());
    assert!(
        pop.person(kinless).is_none(),
        "drawn nowhere, they left the map"
    );
    assert!(pop.records[&kinless].left.is_some());
    let moved: u32 = pop.contacts.years.values().map(|c| c.moved).sum();
    assert_eq!(moved, 1);
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    // The chronicle tells the one drawn nowhere as sent away, not as a household that gave up.
    let told = |kind: ChronicleKind| -> Vec<_> {
        pop.chronicle
            .iter()
            .filter(|e| e.kind == kind && e.people.contains(&kinless))
            .cloned()
            .collect()
    };
    assert!(
        told(ChronicleKind::Left).is_empty(),
        "{:?}",
        told(ChronicleKind::Left)
    );
    let sent = told(ChronicleKind::Exiled);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].settlement, Some(a));
    let name_of = |id| {
        pop.records
            .get(&id)
            .map_or_else(String::new, |r| r.given.clone())
    };
    let words = civ_agents::history::plain(&civ_agents::history::render(&sent[0], &name_of));
    assert!(
        words.ends_with(" by a finding and left the valley.") && words.contains(" was sent from "),
        "{words}"
    );
    // Its code saves and loads.
    saves_and_goes_on_alike(&mut sim, 60);
}

/// The seventeenth coverage pass (96d79ef's `members_changed`): a household that loses someone
/// to a death sees its options afresh and looks again for the site of a home it found that day,
/// sized to its members' work (ADR-0011 §4), so a world saved after the deaths goes on as the
/// unsaved one does. The exile scene shows the same for an exile.
#[test]
fn a_world_saved_after_deaths_goes_on_as_the_unsaved_one_does() {
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let a = sim.land().settlements[0].id;
    // An adult of each household of `a` of three or more dies.
    let dying: Vec<civ_core::PermanentId> = {
        let pop = sim.people();
        let mut out: Vec<_> = pop
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.settlement == Some(a) && x.members.len() >= 3)
            .filter_map(|x| {
                x.members.iter().copied().find(|m| {
                    pop.person(*m)
                        .is_some_and(|p| p.age_years(sim.now()) >= 16.0)
                })
            })
            .collect();
        out.sort();
        out
    };
    assert!(dying.len() >= 2, "{dying:?}");
    for &p in &dying {
        sim.die_for_tests(p);
    }
    sim.advance_minutes(60).expect("goes on");
    let pop = sim.people();
    assert!(dying.iter().all(|p| pop.person(*p).is_none()));
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

/// The households of settlement `s` that planned today the building they would begin, oldest
/// id first, each with its members.
fn planning_households(
    sim: &Sim,
    s: civ_core::PermanentId,
) -> Vec<(civ_core::PermanentId, Vec<civ_core::PermanentId>)> {
    let pop = sim.people();
    let mut out: Vec<_> = pop
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| x.settlement == Some(s) && pop.planned_home(x.id).is_some())
        .map(|x| (x.id, x.members.clone()))
        .collect();
    out.sort();
    out
}

/// Members of `members` who are unpartnered adults of `sex`.
fn unpartnered(
    sim: &Sim,
    members: &[civ_core::PermanentId],
    sex: civ_agents::Sex,
) -> Vec<civ_core::PermanentId> {
    let pop = sim.people();
    members
        .iter()
        .copied()
        .filter(|m| {
            pop.person(*m).is_some_and(|p| {
                p.sex == sex && p.partner.is_none() && p.age_years(sim.now()) >= 16.0
            })
        })
        .collect()
}

/// §8 25 (the seventeenth coverage pass, 96d79ef's `members_changed`): a household a child is
/// born into mid-day, which had found the site of a home that day sized to its members (ADR-0011
/// §4), looks for it again, so a world saved after the birth goes on as the unsaved one does.
/// The household is the smallest of those planning one: a large household's first home is
/// already as large as its means allow, and one more member leaves it the same.
#[test]
fn a_world_saved_after_a_birth_goes_on_as_the_unsaved_one_does() {
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let a = sim.land().settlements[0].id;
    sim.advance_minutes(60).expect("goes on");
    // A woman of the smallest household that planned a home today gives birth.
    let (household, mother) = planning_households(&sim, a)
        .into_iter()
        .filter_map(|(h, members)| {
            let n = members.len();
            members
                .into_iter()
                .find(|m| {
                    sim.people().person(*m).is_some_and(|p| {
                        p.sex == civ_agents::Sex::Female
                            && (16.0..40.0).contains(&p.age_years(sim.now()))
                    })
                })
                .map(|m| (n, h, m))
        })
        .min()
        .map(|(_, h, m)| (h, m))
        .expect("a household planning a home, with a woman of an age to bear");
    let members = sim
        .people()
        .household(household)
        .expect("lives")
        .members
        .len();
    assert!(members <= 5, "{members} members");
    let child = sim.give_birth_for_tests(mother).expect("a child is born");
    let pop = sim.people();
    assert!(pop.person(mother).is_some(), "she lives through it");
    let born = pop.person(child).expect("the child lives");
    assert_eq!(born.household, household);
    assert_eq!(pop.records[&child].mother, Some(mother));
    assert_eq!(
        pop.household(household).expect("lives").members.len(),
        members + 1
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

/// §8 25 (the seventeenth coverage pass): a marriage mid-day moves someone between two
/// households that had each found the site of a home that day sized to its members (ADR-0011
/// §4); both look for it again, so a world saved after the marriage goes on as the unsaved one
/// does. A widow who keeps her household alone marries a man of another household, and he comes
/// to live in hers: one person moving between two households, neither a merge nor a household
/// of their own.
#[test]
fn a_world_saved_after_a_marriage_goes_on_as_the_unsaved_one_does() {
    use civ_agents::Sex;
    use civ_core::PermanentId;
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let a = sim.land().settlements[0].id;
    sim.advance_minutes(60).expect("goes on");
    let grown = |sim: &Sim, m: PermanentId| {
        let grown = sim.rules().people.family.independent_age;
        sim.people()
            .person(m)
            .is_some_and(|p| p.age_years(sim.now()) >= grown)
    };
    // The smallest household of `a` planning a home whose only grown members are a couple: the
    // husband dies, and the widow keeps it alone.
    let (hw, woman, husband) = planning_households(&sim, a)
        .into_iter()
        .filter_map(|(h, ms)| {
            let adults: Vec<_> = ms.iter().copied().filter(|&m| grown(&sim, m)).collect();
            let [x, y] = adults[..] else {
                return None;
            };
            let px = sim.people().person(x)?;
            (px.partner == Some(y)).then_some(())?;
            let (w, m) = if px.sex == Sex::Female {
                (x, y)
            } else {
                (y, x)
            };
            Some((ms.len(), h, w, m))
        })
        .min()
        .map(|(_, h, w, m)| (h, w, m))
        .expect("a household planning a home, of a couple and their children");
    sim.die_for_tests(husband);
    sim.advance_minutes(60).expect("goes on");
    assert!(
        sim.people().planned_home(hw).is_some(),
        "it plans its home again, for those left"
    );
    // An unpartnered man of the smallest other household planning a home, with another grown
    // member besides him, of no parent in common with her.
    let parents = |x: PermanentId| {
        let r = &sim.people().records[&x];
        [r.mother, r.father]
    };
    let kin = |x: PermanentId, y: PermanentId| {
        let (px, py) = (parents(x), parents(y));
        px.iter()
            .flatten()
            .any(|p| py.contains(&Some(*p)) || *p == y)
            || py.iter().flatten().any(|p| *p == x)
    };
    let (hm, man) = planning_households(&sim, a)
        .into_iter()
        .filter(|(h, ms)| *h != hw && ms.iter().filter(|&&m| grown(&sim, m)).count() >= 2)
        .filter_map(|(h, ms)| {
            unpartnered(&sim, &ms, Sex::Male)
                .into_iter()
                .find(|&m| !kin(woman, m))
                .map(|m| (ms.len(), h, m))
        })
        .min()
        .map(|(_, h, m)| (h, m))
        .expect("an unpartnered man of another household planning a home");
    let size = |sim: &Sim, h| sim.people().household(h).map(|x| x.members.len());
    let (wn, mn) = (size(&sim, hw), size(&sim, hm));
    sim.marry_for_tests(woman, man);
    let pop = sim.people();
    let (w, m) = (
        pop.person(woman).expect("lives"),
        pop.person(man).expect("lives"),
    );
    assert_eq!((w.partner, m.partner), (Some(man), Some(woman)));
    assert_eq!((w.household, m.household), (hw, hw), "he lives in hers");
    assert_eq!(size(&sim, hw), wn.map(|n| n + 1));
    assert_eq!(size(&sim, hm), mn.map(|n| n - 1));
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::Paired && e.people == [woman, man]),
        "the chronicle tells it"
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    // Two hours: either household's site, kept as found before, shows within an hour and a half.
    saves_and_goes_on_alike(&mut sim, 120);
}

/// §8 25, fifth: a world saved at seven in the morning, nothing staged, goes on as the unsaved one
/// does for eight hours. A home site a household found earlier that day is kept only while what
/// it was found from stands (ADR-0011 §4): here household 68 takes plot 158 at 06:55 beside the
/// hut site household 63 had found, and a kept site that ignored it failed at 10:36 where a world
/// loaded after 06:55 found the site afresh and began hut 171.
#[test]
fn a_world_saved_at_seven_goes_on_as_the_unsaved_one_does() {
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    let to_seven = (7 * 60 - sim.now().minute_of_day()).rem_euclid(24 * 60);
    sim.advance_minutes(to_seven).expect("goes on");
    assert_eq!(
        (sim.now().day_index(), sim.now().minute_of_day()),
        (59, 7 * 60)
    );
    saves_and_goes_on_alike(&mut sim, 480);
}

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    use civ_sim::persist;
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "wave").expect("saves");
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

/// A world saved at ordinary hours, with nothing done to it by hand, goes on alike for four hours
/// after each save (ADR-0011 §4: what is kept for the day is a function of saved state). The
/// round-trip fixture saves at 00:07 and compares the reload only; this runs on beside the
/// unsaved world, so a cache that a load finds afresh differently shows here.
#[test]
fn a_world_saved_at_ordinary_hours_goes_on_alike_for_four_hours_after_each() {
    const DAY: i64 = 24 * 60;
    let mut sim = world_knowing(3, 50, &[50], true).expect("generates");
    // Days from the world's first day (day 59 of the calendar, 1 March) and minutes of the day.
    let first = sim.now().day_index();
    // 07:30 of the first day lies in the hours a kept home site went stale (§8 25, fifth).
    let hours = [
        (0, 7 * 60 + 30),
        (0, 12 * 60),
        (0, 19 * 60),
        (1, 3 * 60),
        (60, 7 * 60),
    ];
    for (day, minute) in hours {
        let (at, now) = ((first + day) * DAY + minute, sim.now().minutes());
        assert!(at > now, "the sweep's instants run forward");
        sim.advance_minutes(at - now).expect("lives");
        assert_eq!(sim.now().day_index() - first, day);
        saves_and_goes_on_alike(&mut sim, 4 * 60);
    }
}

#[test]
fn a_migration_wave_comes_over_its_days_as_kin_of_one_band_knowing_what_lies_near() {
    use civ_agents::influence::InfluenceKind;
    let mut sim = world(3, 30, &[30]).expect("generates");
    sim.advance_minutes(10 * 24 * 60).expect("lives");
    let start = sim.now();
    let far = dry_ground_apart(&sim, 1200.0).expect("dry ground far from both camps");
    assert!(
        sim.send_wave(far, 4, 3, 6).is_err(),
        "fewer than five households"
    );
    assert!(sim.send_wave(far, 10, 8, 6).is_err(), "more than a week");
    assert!(
        sim.send_wave(far, 10, 3, 13).is_err(),
        "more than a year's food"
    );
    let (record, came) = sim.send_wave(far, 10, 3, 6).expect("a wave comes");
    // Ten households over three days: four at once, the rest at the next two midnights.
    assert_eq!(came.len(), 4);
    assert!(came[0].founded, "far from both camps it makes its own");
    assert!(
        came[1..]
            .iter()
            .all(|s| !s.founded && s.settlement == came[0].settlement)
    );
    let camp = came[0].settlement;
    assert_eq!(
        sim.land()
            .settlements
            .iter()
            .find(|s| s.id == camp)
            .map(|s| s.founding),
        Some(Founding::Wave)
    );
    let pop = sim.people();
    let i = pop
        .influences
        .list
        .iter()
        .find(|i| i.id == record)
        .expect("one record");
    assert_eq!((i.kind, i.subject), (InfluenceKind::Wave, 10));
    assert_eq!(i.target, came[0].people[0]);
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.name.contains("the first of a wave of 10 households")),
        "the chronicle tells it once"
    );
    let wave = pop.influences.wave(record).expect("its wave").clone();
    assert_eq!((wave.arrived, wave.came), (4, 4));
    assert!(!wave.done());
    // Each household carries six months' food for its people, and seed besides.
    let people = &sim.rules().people;
    let good = people.band.provisions_good;
    let kcal = sim.rules().catalog.goods[good].kcal_per_kg;
    for s in &came {
        let h = pop.household(s.household).expect("its household");
        let n = h.members.len() as f64;
        let food = n * people.household.daily_kcal_per_person * 182.0 / kcal;
        let held = h.stores[good];
        assert!(
            held >= food - 1e-6 && held <= food + n * people.band.seed_kg_per_person + 1e-6,
            "{held} kg against {food} kg of food"
        );
    }
    // In each run of three households one of each couple is a child of the same parents, who
    // stayed behind: brothers and sisters.
    let child_of = |s: &civ_agents::Spawned,
                    (m, f): (civ_core::PermanentId, civ_core::PermanentId)| {
        s.people.iter().any(|q| {
            let r = &pop.records[q];
            r.mother == Some(m) && r.father == Some(f)
        })
    };
    assert!(came[..3].iter().all(|s| child_of(s, wave.parents[0])));
    assert!(child_of(&came[3], wave.parents[1]));
    assert!(!child_of(&came[3], wave.parents[0]));
    // They know the settlements near where they were sent, and those they passed in sight of.
    let mut told = 0;
    for s in &sim.land().settlements {
        if s.id == camp {
            continue;
        }
        let near = (s.hearth_m.0 - far.0).hypot(s.hearth_m.1 - far.1) <= civ_agents::WAVE_KNOWN_M;
        let seen = civ_agents::places::distance_to_walk(&[wave.edge, far], s.hearth_m)
            <= people.places.sight_m;
        for h in &came {
            let known = pop
                .known_places
                .of(h.household)
                .iter()
                .any(|k| k.settlement == s.id);
            assert_eq!(known, near || seen, "{}", s.name);
        }
        told += usize::from(near && !seen);
    }
    assert!(
        told > 0,
        "this world has settlements near enough to be told of"
    );
    // Saved with households still to come, a world goes on alike: they come all the same.
    sim.advance_minutes(24 * 60).expect("lives");
    let w = sim.people().influences.wave(record).expect("its wave");
    assert_eq!(w.arrived, 7, "three more at the first midnight");
    saves_and_goes_on_alike(&mut sim, 2 * 24 * 60);
    let pop = sim.people();
    let w = pop.influences.wave(record).expect("its wave");
    assert!(w.done());
    assert_eq!(w.came, 10, "all found room");
    // Everyone it brought came from off the map to the camp; the accounts balance.
    let now = sim.now().plus_minutes(1);
    let a = pop.accounts(camp, start, now);
    assert!(a.balance(), "{a:?}");
    assert_eq!(a.arrivals.get(&None).copied(), Some(w.people.len() as u32));
    assert!(
        w.people
            .iter()
            .all(|p| pop.records[p].residence[0].why == ResidenceWhy::Arrived)
    );
    assert!(
        pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len())
            .is_empty()
    );
}

#[test]
fn a_household_gathers_its_kin_and_founds_a_settlement_when_they_hold_enough_to_go() {
    // One village. A household's member has adult children in four other households of it, and
    // its people have walked land two field walks out. With founding made worth something to it
    // alone (moving's cost far below nothing, enough to outweigh the kin and neighbours it would
    // leave, which founding weighs as moving does; founding's cost nothing, the walk free), it
    // gathers; its kin's households join only once they would hold food and seed enough to go
    // with it, and when its plan has won two reviews they go if they hold enough, and else wait
    // (M5a slice AO; research 05-06 §1.3, 10-01 §2.3).
    use civ_agents::places::{CoalitionFate, Lacking};
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    let content_rules = {
        let p = &sim.rules().people;
        (p.moving.cost, p.founding.cost, p.decision.w_walk_hour)
    };
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.moving.cost = -40.0;
        rules.people.founding.cost = 0.0;
        rules.people.decision.w_walk_hour = 0.0;
    }
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, parent) = household_of(&sim, a);
    let female = sim
        .people()
        .person(parent)
        .is_some_and(|p| p.sex == civ_agents::Sex::Female);
    let children: Vec<_> = adults_of(&sim, a)
        .into_iter()
        .map(|x| x.0)
        .filter(|&q| sim.people().person(q).map(|p| p.household) != Some(organizer))
        .take(4)
        .collect();
    // Land walked two field walks out: the centre of a patch on dry, gentle ground.
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .find(|&p| {
            let c = patches.centre_m(p);
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d > 2.0 * reach + 100.0
                && d < 2.0 * reach + 1500.0
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
                && walk_joins(&sim, hearth, c)
        })
        .expect("dry, gentle land two field walks out");
    let day = sim.now().day_index();
    {
        let pop = sim.people_mut_for_tests();
        for &c in &children {
            let r = pop.records.get_mut(&c).expect("on record");
            if female {
                r.mother = Some(parent);
            } else {
                r.father = Some(parent);
            }
        }
        pop.forget_derived();
        for (_, x) in pop.households.iter_mut() {
            if x.id == organizer {
                x.known.push(civ_agents::person::KnownPatch {
                    resource: 0,
                    patch: site as u32,
                    rate: 1.0,
                    hours: 1.0,
                    seen_day: day,
                });
            }
        }
        pop.review_due.insert(organizer);
    }
    sim.advance_minutes(24 * 60).expect("lives");
    let c = sim
        .people()
        .coalitions
        .last()
        .cloned()
        .expect("it began to gather");
    assert_eq!((c.organizer, c.from, c.reviews), (organizer, a, 1));
    assert_eq!(c.fate, CoalitionFate::Gathering);
    let kin_households: Vec<_> = children
        .iter()
        .filter_map(|&q| sim.people().person(q).map(|p| p.household))
        .collect();
    // With what a band brought sown or eaten, they would hold too little to go: nobody who would
    // leave it short is asked, and it gathers alone.
    assert_eq!(c.members, vec![organizer], "{c:?}");
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::Coalition && e.number == 0.0)
    );
    let words = civ_sim::frames::people::coalition_words(&sim, a);
    assert!(
        words.len() == 1 && words[0].contains("to found a settlement") && words[0].contains("km"),
        "{words:?}"
    );
    // Its second winning review: in the growing season, with what a band brought sown or eaten,
    // they hold too little seed or food to go yet.
    sim.people_mut_for_tests().review_due.insert(organizer);
    sim.advance_minutes(24 * 60).expect("lives");
    let c = sim
        .people()
        .coalitions
        .last()
        .cloned()
        .expect("still on record");
    assert_eq!(c.fate, CoalitionFate::Gathering);
    assert!(matches!(c.lacking, Lacking::Food | Lacking::Seed), "{c:?}");
    assert!(sim.people().chronicle.iter().any(|e| {
        e.kind == civ_agents::ChronicleKind::Coalition && (e.number == 1.0 || e.number == 2.0)
    }));
    // With grain enough laid by in its own and its kin's households, to eat and to sow, the
    // next review takes its kin on and sends them.
    let ours = sim
        .people()
        .household(organizer)
        .expect("lives")
        .members
        .clone();
    {
        let rules = sim.rules().clone();
        let crop = &rules.catalog.crops[rules.people.farm.crop];
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut() {
            if x.id == organizer || kin_households.contains(&x.id) {
                for (good, kg) in [(crop.good, 2_000.0), (crop.seed_good, 200.0)] {
                    x.stores[good] += kg;
                    x.flows.add(civ_agents::person::Flow::Brought, good, kg);
                }
            }
        }
        pop.review_due.insert(organizer);
    }
    let kin_people: Vec<_> = kin_households
        .iter()
        .flat_map(|&h| sim.people().household(h).expect("lives").members.clone())
        .collect();
    sim.advance_minutes(24 * 60).expect("lives");
    let pop = sim.people();
    let c = pop.coalitions.last().cloned().expect("on record");
    assert_eq!(c.fate, CoalitionFate::Founded, "{c:?}");
    assert!(c.members.len() > 1, "kin's households join: {c:?}");
    let new = c.settlement.expect("its settlement");
    let s = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == new)
        .expect("written");
    assert_eq!(
        (s.parent, s.founding),
        (Some(a), civ_land::Founding::Coalition)
    );
    let went = |q: &civ_core::PermanentId| {
        pop.records[q]
            .residence
            .last()
            .is_some_and(|x| (x.settlement, x.why) == (Some(new), ResidenceWhy::Founded))
    };
    let going = pop.records.keys().filter(|q| went(q)).count();
    assert_eq!(c.people as usize, going);
    assert!(ours.iter().all(went));
    assert!(kin_people.iter().any(went));
    // Its polity lives under the body its founders knew, with no law of the parent's.
    let parent_body = pop
        .polities
        .iter()
        .find(|p| p.settlement == a)
        .expect("the parent's polity")
        .body;
    let daughter = pop
        .polities
        .iter()
        .find(|p| p.settlement == new)
        .expect("its own polity");
    assert_eq!(daughter.body, parent_body);
    assert!(daughter.laws.is_empty());
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::Coalition
                && e.number == 4.0
                && e.settlement == Some(new))
    );
    let now = sim.now().plus_minutes(1);
    for s in &sim.land().settlements {
        let acc = pop.accounts(s.id, SimTime::ZERO, now);
        assert!(acc.balance(), "{}: {acc:?}", s.name);
    }
    assert!(
        pop.problems(sim.ids().peek_next(), sim.rules().catalog.activities.len())
            .is_empty()
    );
    let words = civ_sim::frames::people::coalition_words(&sim, a);
    assert!(
        words
            .iter()
            .any(|w| w.contains(&format!("founded {}", s.name))),
        "{words:?}"
    );
    // Saved and loaded with a settlement founded, a world goes on alike (under the content's
    // rules, which a save keeps).
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let p = &mut rules.people;
        (p.moving.cost, p.founding.cost, p.decision.w_walk_hour) = content_rules;
    }
    saves_and_goes_on_alike(&mut sim, 24 * 60);
}

#[test]
fn a_refused_petition_has_its_organizer_weigh_leaving_together_with_its_faction() {
    // When the gathering turns down a faction's petition, its organizer's household weighs
    // leaving that midnight, and founds with its members (M5a slice AO, "leave together"; 10-01
    // §1.5): a household tied to it only by belonging to its faction is among those who would go,
    // while one tied to it by nothing is not. Founding is made worth something to every household
    // here (moving's cost set below nothing, the walk free), and the organizing household and the
    // one in its faction are made to forget whom they regard just before midnight (recruiting goes
    // on through those who join), so only kin and the faction decide who is asked.
    use civ_agents::faction::{Faction, Member, Petition};
    use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome, PolicyKind};
    use civ_agents::word::Blamed;
    use civ_core::PermanentId;
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(24 * 60).expect("lives");
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.moving.cost = -1.0;
        rules.people.founding.cost = 0.0;
        rules.people.decision.w_walk_hour = 0.0;
    }
    // To a minute before midnight, when the reviews are made.
    let to_midnight = 24 * 60 - sim.now().minute_of_day();
    sim.advance_minutes(to_midnight - 1).expect("lives");
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, leader) = household_of(&sim, a);
    let day = sim.now().day_index();
    // Households with no close kin among the organizer's (parent, child or sibling).
    let pop = sim.people();
    let ours = pop.household(organizer).expect("lives").members.clone();
    let parents = |q: PermanentId| {
        pop.records
            .get(&q)
            .map_or([None, None], |r| [r.mother, r.father])
    };
    let kin = |p: PermanentId, q: PermanentId| {
        let (pp, pq) = (parents(p), parents(q));
        pp.contains(&Some(q))
            || pq.contains(&Some(p))
            || pp.iter().flatten().any(|x| pq.contains(&Some(*x)))
    };
    let unrelated = |them: &[PermanentId], to: &[PermanentId]| {
        them.iter().all(|&g| to.iter().all(|&m| !kin(g, m)))
    };
    let mut apart: Vec<_> = pop
        .households
        .iter()
        .filter(|(_, x)| x.id != organizer && x.settlement == Some(a) && !x.members.is_empty())
        .filter(|(_, x)| unrelated(&ours, &x.members))
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    apart.sort();
    let (joined, joined_members) = apart.first().cloned().expect("a household apart");
    let (other, _) = apart
        .iter()
        .skip(1)
        .find(|(_, m)| unrelated(&joined_members, m))
        .cloned()
        .expect("another household apart from both");
    let polity = pop.polities[0].id;
    // Dry, gentle land two field walks out, which the organizing household knows of.
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .find(|&p| {
            let c = patches.centre_m(p);
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d > 2.0 * reach + 100.0
                && d < 2.0 * reach + 1500.0
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
                && walk_joins(&sim, hearth, c)
        })
        .expect("dry, gentle land two field walks out");
    // The organizer's member leads a faction against the gathering; one of `joined` belongs.
    let (grain, seed) = {
        let rules = sim.rules();
        let crop = &rules.catalog.crops[rules.people.farm.crop];
        (crop.good, crop.seed_good)
    };
    let store = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|p| p.kind == PolicyKind::CommonStore)
        .expect("in core") as u16;
    let now = sim.now();
    let (fid, law, asked) = (
        sim.allocate_id_for_tests(),
        sim.allocate_id_for_tests(),
        sim.allocate_id_for_tests(),
    );
    let pop = sim.people_mut_for_tests();
    pop.factions
        .list
        .push(Faction::found(fid, a, Blamed::Body(polity), leader, now));
    for p in [leader, joined_members[0]] {
        pop.factions.join(Member {
            person: p,
            faction: fid,
            since: day,
            why: Default::default(),
        });
    }
    for m in ours.iter().chain(&joined_members) {
        pop.ties.forget_holder(*m);
    }
    for (_, x) in pop.households.iter_mut() {
        if x.id == organizer {
            x.known.push(civ_agents::person::KnownPatch {
                resource: 0,
                patch: site as u32,
                rate: 1.0,
                hours: 1.0,
                seen_day: day,
            });
        }
        // Each holds grain enough to eat and to sow, so none would leave a coalition short.
        for (good, kg) in [(grain, 2_000.0), (seed, 200.0)] {
            x.stores[good] += kg;
            x.flows.add(civ_agents::person::Flow::Brought, good, kg);
        }
    }
    // Yesterday the faction petitioned the gathering, which has since turned it down.
    pop.polities[0].laws.push(Law {
        id: law,
        policy: store,
        kind: PolicyKind::CommonStore,
        levy_share: 0.0,
        holder: None,
        relief_days: 5.0,
        sanction: Default::default(),
        hours: (0, 0),
        status: LawStatus::Rejected,
        sponsor: leader,
        proposed: now,
        issue: IssueKind::Petition,
        meets_day: day,
        decided: Some(now),
        outcome: Some(Outcome::Failed),
        eligible: 0,
        stances: Vec::new(),
        known: Vec::new(),
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        agreement: None,
        target: None,
        let_go: Default::default(),
    });
    pop.factions.petitions.push(Petition {
        id: asked,
        faction: fid,
        settlement: a,
        organizer: leader,
        called: now,
        day: day - 1,
        policy: store,
        levy_share: 0.0,
        nominee: None,
        ends: law,
        came: vec![leader, joined_members[0]],
        law: Some(law),
        answered: false,
    });
    assert!(!pop.review_due.contains(&organizer));
    sim.advance_minutes(2).expect("lives");
    assert!(sim.people().factions.petitions[0].answered);
    let c = sim
        .people()
        .coalitions
        .iter()
        .find(|c| c.organizer == organizer)
        .cloned()
        .expect("it began to gather");
    assert!(c.members.contains(&joined), "{c:?}");
    assert!(!c.members.contains(&other), "{c:?}");
}

#[test]
fn a_household_going_with_anothers_coalition_gathers_none_of_its_own() {
    // Households counted among those going with a coalition go with it (M5a slice AO): at their
    // own reviews they weigh no plan of their own to found, so no second coalition of the same
    // households gathers beside the first. Founding is made worth something to every household
    // here, and every household knows the same site.
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(24 * 60).expect("lives");
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.moving.cost = -1.0;
        rules.people.founding.cost = 0.0;
        rules.people.decision.w_walk_hour = 0.0;
    }
    let to_midnight = 24 * 60 - sim.now().minute_of_day();
    sim.advance_minutes(to_midnight - 1).expect("lives");
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, _) = household_of(&sim, a);
    let day = sim.now().day_index();
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .find(|&p| {
            let c = patches.centre_m(p);
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d > 2.0 * reach + 100.0
                && d < 2.0 * reach + 1500.0
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
                && walk_joins(&sim, hearth, c)
        })
        .expect("dry, gentle land two field walks out");
    let (grain, seed) = {
        let rules = sim.rules();
        let crop = &rules.catalog.crops[rules.people.farm.crop];
        (crop.good, crop.seed_good)
    };
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut() {
        x.known.push(civ_agents::person::KnownPatch {
            resource: 0,
            patch: site as u32,
            rate: 1.0,
            hours: 1.0,
            seen_day: day,
        });
        // Each holds grain enough to eat and to sow, so none would leave a coalition short.
        for (good, kg) in [(grain, 2_000.0), (seed, 200.0)] {
            x.stores[good] += kg;
            x.flows.add(civ_agents::person::Flow::Brought, good, kg);
        }
    }
    pop.review_due.insert(organizer);
    sim.advance_minutes(2).expect("lives");
    let first = sim
        .people()
        .coalitions
        .iter()
        .find(|c| c.organizer == organizer)
        .cloned()
        .expect("it began to gather");
    assert!(first.members.len() > 2, "{first:?}");
    // The next midnight, every other household going with it reviews.
    sim.advance_minutes(24 * 60 - 2).expect("lives");
    let pop = sim.people_mut_for_tests();
    for &h in first.members.iter().skip(1) {
        pop.review_due.insert(h);
    }
    sim.advance_minutes(2).expect("lives");
    let coalitions = &sim.people().coalitions;
    assert_eq!(coalitions.len(), 1, "{coalitions:?}");
}

#[test]
fn households_that_come_to_a_hearth_together_spread_about_it_and_build_beyond_a_crowded_one() {
    // Found by the M5b demo: households that came to a hearth together (a coalition, a wave of
    // movers) were set a degree an id apart, a few metres from each other, and looked for ground
    // only within 30 m of where they were set; some never built in nine years.
    let day = 24 * 60;
    // World 2: on world 3 the second village's hearth lies three minutes from where the valley's
    // river, too big to wade, enters the map, and the ground about it across the river was
    // reached round that entry, a way closed as not existing (§9, "A river entering from beyond
    // the map is not walked round"); the movers set there never began a home. World 9: world 2's
    // second village lies across that river from the first, and no walk joins them at any flow
    // (none in two years lived), so the movers stood in the first, cut off from their new homes.
    // A decision once still laid out a home from there that nobody could walk to, which this
    // scene read as begun; since one cut off takes up nothing that sets off (§9, "Four faults the
    // ferry review read", item 3), they rested where they stood and starved beside their stores
    // (§9, "Movers who could never walk to their new hearth").
    let mut sim = world(9, 30, &[30]).expect("generates");
    for _ in 0..180 {
        sim.advance_minutes(day).expect("lives");
        let land = sim.land();
        if sim.people().households.iter().all(|(_, h)| {
            h.members.is_empty()
                || land
                    .buildings
                    .iter()
                    .any(|b| b.household == h.id && b.finished())
        }) {
            break;
        }
    }
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let hearth = sim.land().settlements[1].hearth_m;
    // The movers walk there: a walk joins the two hearths today.
    let cell = |p: (f32, f32)| civ_agents::population::cell_of(sim.map(), p);
    let walk = sim.nav().route(
        &sim.map().elevation,
        cell(sim.land().settlements[0].hearth_m),
        cell(hearth),
        &|_| 0.0,
        20_000_000,
    );
    assert!(
        matches!(walk, civ_world::nav::RouteResult::Found(_)),
        "no walk from the first hearth to the second"
    );
    let mut movers: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(a) && !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    movers.sort();
    movers.truncate(5);
    let first = sim.ids().peek_next();
    for &h in &movers {
        sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, h, b));
    }
    let arrived: Vec<(civ_core::PermanentId, (f32, f32))> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(b) && h.id.get() >= first)
        .map(|(_, h)| (h.id, h.home))
        .collect();
    assert_eq!(arrived.len(), movers.len());
    // Set about the hearth, each well apart from the rest.
    for (i, (_, p)) in arrived.iter().enumerate() {
        for (_, q) in &arrived[i + 1..] {
            let d = (p.0 - q.0).hypot(p.1 - q.1);
            assert!(d > 8.0, "two set {d:.1} m apart");
        }
    }
    // Every bit of clear ground within 50 m of the hearth taken: each still begins a home, beyond
    // the 30 m about where it was set.
    let owner = sim
        .people()
        .households
        .iter()
        .find(|(_, h)| h.settlement == Some(b) && h.id.get() < first)
        .map(|(_, h)| h.id)
        .expect("a household of the second settlement");
    let now = sim.now();
    sim.with_ctx_for_tests(|_, ctx| {
        let step = 400; // centimetres: 3 m plots, a metre apart
        let (hx, hy) = ((hearth.0 * 100.0) as i32, (hearth.1 * 100.0) as i32);
        for gy in (-5_000..=5_000).step_by(step) {
            for gx in (-5_000..=5_000).step_by(step) {
                if f64::from(gx).hypot(f64::from(gy)) > 5_000.0 {
                    continue;
                }
                let rect = civ_land::RectCm {
                    x: hx + gx,
                    y: hy + gy,
                    w: 300,
                    h: 300,
                };
                if civ_agents::build::plot_clear(ctx.land, ctx.map, ctx.nav, &rect) {
                    let id = ctx.ids.allocate();
                    ctx.land.plots.push(civ_land::Plot {
                        id,
                        household: owner,
                        rect,
                        use_: civ_land::PlotUse::Store,
                        since: now,
                        receipt: None,
                        allotted: None,
                    });
                }
            }
        }
    });
    let begun = |sim: &Sim, h: civ_core::PermanentId| {
        sim.land()
            .buildings
            .iter()
            .find(|x| x.household == h)
            .map(|x| civ_agents::build::centre_m(&x.spec))
    };
    for _ in 0..200 {
        if arrived.iter().all(|&(h, _)| begun(&sim, h).is_some()) {
            break;
        }
        sim.advance_minutes(day).expect("lives");
    }
    for &(h, set) in &arrived {
        let at = begun(&sim, h).expect("a home begun");
        let (from_set, from_hearth) = (
            (at.0 - set.0).hypot(at.1 - set.1),
            (at.0 - hearth.0).hypot(at.1 - hearth.1),
        );
        assert!(
            from_set > 30.0 && from_set <= 125.0 && from_hearth > 50.0,
            "begun {from_set:.0} m from where it was set, {from_hearth:.0} m from the hearth"
        );
    }
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn a_household_gone_to_fed_kin_walks_back_to_reap_the_crop_it_sowed() {
    // Recurring red follow-up (plan §9, 2026-11-04, second part): households that gave up a crop
    // 40 days off and went to their fed kin left it standing with the household that was no
    // more, and nobody reaped it. Research 05-06 §1.4 and §5.3 have migrants return, with
    // surviving property rights, and §5.1 lists sending a worker: now the crop is still theirs.
    // Their fields go with them for that crop alone; once it is ripe their people walk the hour
    // back from their kin's settlement, reap it and thresh it, as any field work is weighed (the
    // walk counted), the grain reaches them, and the fields are left as they would have been.
    // Before, in this scene, the four households that went brought in nothing and their crops
    // were lost standing.
    let (mut sim, a, members) = hungry_before_a_harvest(40);
    let start = sim.now();
    let crop = sim.rules().catalog.crops[0].clone();
    let sown: Vec<civ_land::Field> = sim
        .land()
        .fields
        .iter()
        .filter(|f| f.stage == civ_land::FieldStage::Sown && f.stage_since == start)
        .cloned()
        .collect();
    let went = |sim: &Sim, m: civ_core::PermanentId| {
        sim.people().records[&m]
            .residence
            .iter()
            .any(|s| s.since > start && s.why == ResidenceWhy::Moved)
    };
    let field = |sim: &Sim, id: civ_core::PermanentId| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == id)
            .cloned()
            .expect("the field stands")
    };
    let problems = |sim: &Sim| {
        let mut p = sim
            .people()
            .claims_problems(sim.land(), sim.regime(), sim.ids().peek_next());
        p.extend(sim.land().problems(
            sim.map(),
            sim.rules().land.habitats.len(),
            sim.ids().peek_next(),
        ));
        p
    };
    sim.advance_minutes(20 * 24 * 60).expect("lives");

    // The households that went: the fields they sowed are worked by the household their people
    // formed with their kin's settlement, for their crop, and left by the one they were.
    let mut theirs = Vec::new();
    for f in &sown {
        let now = field(&sim, f.id);
        let pop = sim.people();
        let Some(left) = now.left_by else {
            assert_eq!(now.household, f.household, "a field nobody went from stays");
            continue;
        };
        assert_eq!(left, f.household, "left by the household that sowed it");
        assert!(pop.household(left).is_none(), "which is no more");
        let x = pop.household(now.household).expect("worked by a household");
        assert_ne!(x.settlement, Some(a), "of the settlement they went to");
        assert!(
            x.members.iter().all(|&m| went(&sim, m)),
            "whose people went from the first"
        );
        assert_eq!(now.holder, f.holder, "who holds the ground does not change");
        assert_eq!(now.stage, civ_land::FieldStage::Sown);
        theirs.push((f.id, now.household));
    }
    assert!(
        !theirs.is_empty(),
        "the crops of households that went go with them"
    );
    assert!(problems(&sim).is_empty(), "{:?}", problems(&sim));

    // Once the crop is ripe they come back to reap it.
    sim.advance_minutes(25 * 24 * 60).expect("lives");
    for &(id, _) in &theirs {
        let f = field(&sim, id);
        assert!(
            f.work_h > 0.0 || f.stage != civ_land::FieldStage::Sown,
            "field {id} is being reaped"
        );
    }
    // It saves and loads exactly, a field half reaped for a household gone with it, and goes on
    // alike.
    {
        use civ_sim::persist;
        assert!(
            theirs
                .iter()
                .any(|&(id, _)| field(&sim, id).left_by.is_some()),
            "a field is still worked for a crop come back for"
        );
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
        let saves =
            commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
        let saved = persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "reap")
            .expect("saves");
        let mut loaded = persist::load(&saved.path, content()).expect("loads");
        crop_sown_in_time(&mut loaded);
        room_for_all(&mut loaded);
        let same = |x: &Sim, y: &Sim| {
            let (x, y) = (persist::encode_sections(x), persist::encode_sections(y));
            assert_eq!(x.len(), y.len());
            for (p, q) in x.iter().zip(&y) {
                assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
            }
        };
        same(&sim, &loaded);
        sim.advance_minutes(2 * 24 * 60).expect("lives");
        loaded.advance_minutes(2 * 24 * 60).expect("lives");
        same(&sim, &loaded);
    }

    // By 80 days the crops are in: carried home, threshed, the grain in their stores, and the
    // fields left as the households' that were. (Until 2026-11-30 this read 70 days: the sheaves
    // were threshed where they lay. Carrying them home is now walked, an hour each way from the
    // kin's settlement, 10 kg of grain a load: this world's field, reaped on day 65 as before,
    // is carried by day 74 and threshed by day 78, where before it was threshed by day 67.)
    // The fields are read after the crop is in and before the land is next reviewed, when who
    // works them is the regime's (ADR-0007 §2). Until 2026-12-05 this read 85 days; once hungry
    // households weighed a wage in grain as food (§9, "A wage in grain is food to a household
    // short of it"), the first settlement's hungry hired out at the harvest for 1.4 t of grain
    // where before they took 17 kg, and a household of the kin's settlement, with more kin living
    // in the first and more ties there and a second raid heard of at home, moves to it on day 82.
    // The move reviews both settlements' land, and the field, vacant ground under this regime,
    // is taken up by a household short of land: the people who sowed it.
    // Since 2026-12-09 they are read on the day the crop is in, at 78 days at the latest: with a
    // session sized to finish a task doing all of it (§9, "The sliver and late preparing at the
    // sowing window's close"), this world's field is reaped on day 62 and threshed by day 76,
    // and on day 77 the land review gives the vacant ground to the people who sowed it.
    for _ in 0..33 {
        sim.advance_minutes(24 * 60).expect("lives");
        if theirs
            .iter()
            .all(|&(id, _)| field(&sim, id).left_by.is_none())
        {
            break;
        }
    }
    let pop = sim.people();
    let mut grain = 0.0;
    let mut households: Vec<civ_core::PermanentId> = Vec::new();
    for &(id, worked_by) in &theirs {
        let f = field(&sim, id);
        assert_eq!(f.left_by, None, "field {id}'s crop is in");
        assert!(pop.household(f.household).is_none(), "left as before");
        assert_eq!(f.harvests, 1, "field {id} was reaped");
        if !households.contains(&worked_by) {
            households.push(worked_by);
            grain += pop
                .household(worked_by)
                .map_or(0.0, |x| x.stores[crop.good] + x.stores[crop.seed_good]);
        }
    }
    let ripe: f64 = sown
        .iter()
        .filter(|f| theirs.iter().any(|t| t.0 == f.id))
        .map(|f| f.yield_kg(&crop, f.ripe_day(&crop), 1.0))
        .sum();
    eprintln!(
        "{} fields of {} households that went; {grain:.0} kg of grain and seed with them, of \
         {ripe:.0} kg the crops would give reaped ripe",
        theirs.len(),
        households.len()
    );
    assert!(
        grain > 0.5 * ripe,
        "the harvest reaches them: {grain:.0} kg of {ripe:.0}"
    );
    let pop = sim.people();
    for m in &members {
        if went(&sim, *m) {
            assert!(pop.records[m].died.is_none(), "nobody who went died");
        }
    }
    assert!(problems(&sim).is_empty(), "{:?}", problems(&sim));
    assert!(
        pop.residence_problems().is_empty(),
        "{:?}",
        pop.residence_problems()
    );
}

/// The wood of dishes skipped while short of fuel (§8 20, eleventh) is owed back to the burn of
/// the wood it was saved from, so a household that moves to another settlement takes its credit
/// with the wood it carries (§8 21, third).
#[test]
fn a_household_that_moves_takes_the_wood_its_skipped_dishes_saved() {
    let mut sim = world(3, 30, &[30]).expect("generates");
    sim.advance_minutes(24 * 60).expect("lives");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let h = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .min()
        .expect("a household");
    let members = sim
        .people()
        .household(h)
        .expect("household")
        .members
        .clone();
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    let now = sim.now();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = civ_agents::population::stores_now(x, now, &params, &goods);
            x.stores_at = now;
            x.fuel_credit_kg = 1.5;
        }
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, h, b));
    let moved = sim
        .people()
        .households
        .iter()
        .find(|(_, x)| x.settlement == Some(b) && x.members.contains(&members[0]))
        .map(|(_, x)| x.fuel_credit_kg)
        .expect("moved");
    assert!((moved - 1.5).abs() < 1e-12, "{moved} kg owed back");
}

/// A village crowded onto worn-out ground, for the coalition scenes: one settlement whose fields
/// cover all its cropland within a field walk, each household working its share (the organizing
/// household `small_share` of one household's need where asked), every field's last harvest
/// giving no more than its seed back, so no household's fields will bring it anything and none is
/// left vacant. Everyone regards everyone, every household holds food and seed enough to go, and
/// the organizing household knows open ground two field walks out. Founding is weighed with
/// moving's and founding's costs and the walk at nothing, so what decides who goes is the share of
/// need the new ground would bring against the share staying would, and kin. Returns the world,
/// the organizing household and the village's households.
fn crowded_village(
    small_share: Option<f64>,
) -> (Sim, civ_core::PermanentId, Vec<civ_core::PermanentId>) {
    use civ_land::soil::{HarvestRecord, Limit};
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.moving.cost = 0.0;
        rules.people.founding.cost = 0.0;
        rules.people.decision.w_walk_hour = 0.0;
    }
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, _) = household_of(&sim, a);
    let mut homes: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && !x.members.is_empty())
        .map(|(_, x)| x.id)
        .collect();
    homes.sort();
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .find(|&p| {
            let c = patches.centre_m(p);
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d > 2.0 * reach + 100.0
                && d < 2.0 * reach + 1500.0
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
                && walk_joins(&sim, hearth, c)
        })
        .expect("dry, gentle land two field walks out");
    let (cropland, _, need) = sim
        .with_ctx_for_tests(|pop, ctx| pop.founding_land_for_tests(ctx, organizer))
        .expect("at home");
    let (grain, seed, seed_kg, year) = {
        let rules = sim.rules();
        let crop = &rules.catalog.crops[rules.people.farm.crop];
        let year = civ_land::fields::calendar_year(sim.now().day_index()) - 1;
        (crop.good, crop.seed_good, crop.seed_kg_per_ha as f32, year)
    };
    // The fields now: last year's harvest gave back its seed and no more.
    let worn = vec![HarvestRecord {
        year,
        kg_per_ha: seed_kg,
        limit: Limit::Soil,
        sown_share: 1.0,
        crop: 0,
    }];
    let template = sim.land().fields[0].clone();
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        f.soil.record = worn.clone();
    }
    // The rest of the cropland, in a field for each household on a ring about the hearth, so
    // that nothing within a field walk is vacant.
    let n = homes.len();
    let organizer_ha = small_share.map(|s| s * need);
    let rest_ha = cropland - organizer_ha.unwrap_or(0.0);
    let others = if organizer_ha.is_some() { n - 1 } else { n };
    for (i, &h) in homes.iter().enumerate() {
        let ha = if h == organizer
            && let Some(o) = organizer_ha
        {
            o
        } else {
            rest_ha / others as f64
        };
        let side = (ha * 1.0e4).sqrt();
        let angle = std::f64::consts::TAU * i as f64 / n as f64;
        let ring = 0.5 * f64::from(reach);
        let (cx, cy) = (
            f64::from(hearth.0) + ring * angle.cos(),
            f64::from(hearth.1) + ring * angle.sin(),
        );
        let id = sim.allocate_id_for_tests();
        let mut f = template.clone();
        f.id = id;
        f.household = h;
        f.holder = civ_land::Party::Household(h);
        f.lease = None;
        f.rect = civ_land::RectCm {
            x: ((cx - side / 2.0) * 100.0) as i32,
            y: ((cy - side / 2.0) * 100.0) as i32,
            w: (side * 100.0) as i32,
            h: (side * 100.0) as i32,
        };
        f.soil.record = worn.clone();
        sim.land_mut_for_tests().fields.push(f);
    }
    let day = sim.now().day_index();
    let tp = sim.rules().people.ties.clone();
    let pop = sim.people_mut_for_tests();
    pop.forget_derived();
    let people: Vec<_> = homes
        .iter()
        .flat_map(|&h| pop.household(h).expect("lives").members.clone())
        .collect();
    for &x in &people {
        for &y in &people {
            pop.ties
                .record(x, y, civ_agents::ties::Act::Hearth, 2.0, 0.0, day, &tp);
        }
    }
    for (_, x) in pop.households.iter_mut() {
        if x.id == organizer {
            x.known.push(civ_agents::person::KnownPatch {
                resource: 0,
                patch: site as u32,
                rate: 1.0,
                hours: 1.0,
                seen_day: day,
            });
        }
        for (good, kg) in [(grain, 2_000.0), (seed, 400.0)] {
            x.stores[good] += kg;
            x.flows.add(civ_agents::person::Flow::Brought, good, kg);
        }
    }
    (sim, organizer, homes)
}

#[test]
fn a_crowded_village_tied_by_regard_splinters_and_the_rest_stay_on_the_land_it_frees() {
    // Found by the dashboard's world 2 (river_valley seed 2): a coalition took every household of
    // its village, each weighing staying against the crowding as it was, without the land the
    // coalition's going would free (ADR-0018 §1, §5). A household asked to join weighs staying
    // with the fields of those already going counted as vacant: here the organizing household's
    // share alone would give each household asked its need, so only those its kin's going draws
    // go, and the parent keeps its people.
    let (mut sim, organizer, homes) = crowded_village(None);
    let ours = sim
        .people()
        .household(organizer)
        .expect("lives")
        .members
        .clone();
    // One household's member a child of the organizing household's eldest.
    let child = homes
        .iter()
        .filter(|&&h| h != organizer)
        .find_map(|&h| {
            sim.people()
                .household(h)
                .expect("lives")
                .members
                .iter()
                .copied()
                .find(|&q| {
                    sim.people()
                        .person(q)
                        .is_some_and(|p| p.age_years(sim.now()) >= 16.0)
                })
                .map(|q| (h, q))
        })
        .expect("an adult in another household");
    {
        let parent = ours[0];
        let female = sim
            .people()
            .person(parent)
            .is_some_and(|p| p.sex == civ_agents::Sex::Female);
        let pop = sim.people_mut_for_tests();
        let r = pop.records.get_mut(&child.1).expect("on record");
        if female {
            r.mother = Some(parent);
        } else {
            r.father = Some(parent);
        }
        pop.forget_derived();
    }
    let (members, _, worth) = sim
        .with_ctx_for_tests(|pop, ctx| pop.founding_plan_for_tests(ctx, organizer, 0.0))
        .expect("it would found");
    assert!(worth > 0.0, "{worth}");
    assert_eq!(members[0], organizer);
    assert!(members.contains(&child.0), "its kin go: {members:?}");
    assert!(
        members.len() < homes.len() / 2,
        "{} of {} households would go: {members:?}",
        members.len(),
        homes.len()
    );
    // Its plan wins two reviews and the coalition goes.
    for _ in 0..2 {
        sim.people_mut_for_tests().review_due.insert(organizer);
        sim.advance_minutes(24 * 60).expect("lives");
    }
    let c = sim.people().coalitions.last().cloned().expect("on record");
    assert_eq!(c.fate, civ_agents::places::CoalitionFate::Founded, "{c:?}");
    assert!(c.members.len() < homes.len() / 2, "{c:?}");
    // The village kept does not send the rest after them: a household staying that knows open
    // ground of its own, weighing founding at its next review, would take a few households at
    // most, since the fields of those going would be free for the rest.
    let a = sim.land().settlements[0].id;
    let lived: Vec<(f32, f32)> = sim
        .land()
        .settlements
        .iter()
        .filter(|s| s.abandoned.is_none())
        .map(|s| s.hearth_m)
        .collect();
    let hearth = sim.land().settlements[0].hearth_m;
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .find(|&p| {
            let c = patches.centre_m(p);
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d < 2.0 * reach + 1500.0
                && lived
                    .iter()
                    .all(|h| (h.0 - c.0).hypot(h.1 - c.1) > 2.0 * reach + 100.0)
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
        })
        .expect("more open ground two field walks out");
    let day = sim.now().day_index();
    let staying: Vec<_> = homes
        .iter()
        .copied()
        .filter(|&h| {
            sim.people()
                .household(h)
                .is_some_and(|x| x.settlement == Some(a) && !x.members.is_empty())
        })
        .collect();
    assert!(staying.len() > homes.len() / 2, "{staying:?}");
    let next = staying[0];
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == next {
            x.known.push(civ_agents::person::KnownPatch {
                resource: 0,
                patch: site as u32,
                rate: 1.0,
                hours: 1.0,
                seen_day: day,
            });
        }
    }
    let again = sim
        .with_ctx_for_tests(|pop, ctx| pop.founding_plan_for_tests(ctx, next, 0.0))
        .map_or(0, |(m, _, _)| m.len());
    assert!(
        again < staying.len() / 2,
        "{again} of the {} households staying would go next",
        staying.len()
    );
}

#[test]
fn a_crowded_village_still_splinters_while_what_the_goers_free_leaves_staying_short() {
    // The same crowded village, the organizing household working only a fifth of one household's
    // need: what its going frees leaves a household asked short, so households tied to it only by
    // regard still go with it, until what those going free would give the rest their need. A
    // small coalition goes; the village keeps most of its households.
    let (mut sim, organizer, homes) = crowded_village(Some(0.2));
    let (members, _, _) = sim
        .with_ctx_for_tests(|pop, ctx| pop.founding_plan_for_tests(ctx, organizer, 0.0))
        .expect("it would found");
    assert_eq!(members[0], organizer);
    assert!(members.len() >= 2, "a coalition goes: {members:?}");
    assert!(
        members.len() < homes.len() / 2,
        "{} of {} households would go: {members:?}",
        members.len(),
        homes.len()
    );
}

#[test]
fn where_both_lands_suffice_founding_is_weighed_by_kin_ties_and_grievance() {
    // Recruit diagnostic run 106 (world 2 alone): households joined whole-village coalitions with
    // staying's share of need at its cap (stake 1.00, 248 ha vacant against a rest-need of 38)
    // and the site's at its cap too (240 ha). Both shares are capped at 1, so the land weighs
    // nothing either way; what carries a household asked is kin and those known, as moving weighs
    // them (close kin going less close kin staying; how well it knows those going against those
    // staying), and its grievance, against moving's and founding's costs and the walk. Under the
    // content's rules: a household with no kin going and no grievance stays; each close kin
    // going adds `w_kin`.
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, parent) = household_of(&sim, a);
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .map(|p| patches.centre_m(p))
        .find(|&c| {
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d > 2.0 * reach + 100.0
                && d < 2.0 * reach + 1500.0
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
        })
        .expect("dry, gentle land two field walks out");
    let going = vec![organizer];
    let parts = |sim: &mut Sim, h| {
        sim.with_ctx_for_tests(|pop, ctx| pop.found_parts_for_tests(ctx, h, site, &going, 0.0))
            .expect("weighed")
    };
    let mut homes: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && !x.members.is_empty() && x.id != organizer)
        .map(|(_, x)| x.id)
        .collect();
    homes.sort();
    let apart = homes
        .iter()
        .copied()
        .find(|&h| {
            let p = parts(&mut sim, h);
            p.kin == 0 && p.grievance == 0.0
        })
        .expect("a household with no kin among those going and no grievance");
    let (mp, fp, walk_w) = {
        let p = &sim.rules().people;
        (p.moving.clone(), p.founding.clone(), p.decision.w_walk_hour)
    };
    let p = parts(&mut sim, apart);
    // Both shares at their cap: the land weighs nothing.
    assert_eq!((p.there, p.here), (1.0, 1.0), "{p:?}");
    let formula = |p: &civ_agents::population::FoundParts| {
        let sat = |s: f64| s / (1.0 + s);
        mp.w_stake * (p.there - p.here)
            + mp.w_grievance * p.grievance
            + mp.w_kin * (p.kin as f64 - p.kin_home as f64)
            + mp.w_ties * (sat(p.known) - sat(p.known_home))
            - mp.cost
            - fp.cost
            - walk_w * p.walk_h
    };
    assert!((p.worth - formula(&p)).abs() < 1e-9, "{p:?}");
    assert!(
        p.worth < 0.0,
        "with neither kin going nor grievance it stays: {p:?}"
    );
    // Its member a child of the organizing household's eldest: kin among those going.
    let child = sim.people().household(apart).expect("lives").members[0];
    {
        let female = sim
            .people()
            .person(parent)
            .is_some_and(|q| q.sex == civ_agents::Sex::Female);
        let pop = sim.people_mut_for_tests();
        let r = pop.records.get_mut(&child).expect("on record");
        if female {
            r.mother = Some(parent);
        } else {
            r.father = Some(parent);
        }
        pop.forget_derived();
    }
    let q = parts(&mut sim, apart);
    assert!(q.kin >= 1 && q.kin_home == p.kin_home, "{q:?}");
    assert_eq!((q.there, q.here), (1.0, 1.0), "{q:?}");
    assert!((q.worth - formula(&q)).abs() < 1e-9, "{q:?}");
    assert!(
        (q.worth - p.worth - mp.w_kin * q.kin as f64).abs() < 1e-9,
        "{p:?} {q:?}"
    );
}

/// A village of world 3's band 30 days on, under the content's rules: its land and an open site
/// two field walks out each cover any coalition's need, so the land weighs nothing either way, as
/// in the dashboard's world 2 (recruit diagnostic run 106). Every household holds food and seed
/// enough to go, and the organizing household knows the site. Returns the world, the organizing
/// household, its eldest and the village's other households.
fn village_with_a_site() -> (
    Sim,
    civ_core::PermanentId,
    civ_core::PermanentId,
    Vec<civ_core::PermanentId>,
) {
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, eldest) = household_of(&sim, a);
    let reach = field_reach_m(&sim) as f32;
    let patches = &sim.land().patches;
    let site = (0..patches.class.len())
        .find(|&p| {
            let c = patches.centre_m(p);
            let d = (c.0 - hearth.0).hypot(c.1 - hearth.1);
            let cell = civ_agents::population::cell_of(sim.map(), c);
            d > 2.0 * reach + 100.0
                && d < 2.0 * reach + 1500.0
                && sim.map().water[cell] == civ_world::WATER_LAND
                && sim.nav().walkable(cell)
                && f64::from(civ_world::terrain::slope_at(sim.map(), cell))
                    <= sim.rules().people.band.site_max_slope
        })
        .expect("dry, gentle land two field walks out");
    let mut homes: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(a) && !x.members.is_empty() && x.id != organizer)
        .map(|(_, x)| x.id)
        .collect();
    homes.sort();
    let (grain, seed) = {
        let rules = sim.rules();
        let crop = &rules.catalog.crops[rules.people.farm.crop];
        (crop.good, crop.seed_good)
    };
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    for (_, x) in pop.households.iter_mut() {
        if x.id == organizer {
            x.known.push(civ_agents::person::KnownPatch {
                resource: 0,
                patch: site as u32,
                rate: 1.0,
                hours: 1.0,
                seen_day: day,
            });
        }
        for (good, kg) in [(grain, 2_000.0), (seed, 400.0)] {
            x.stores[good] += kg;
            x.flows.add(civ_agents::person::Flow::Brought, good, kg);
        }
    }
    (sim, organizer, eldest, homes)
}

/// Makes `children` children of `parent` on record.
fn children_of(sim: &mut Sim, parent: civ_core::PermanentId, children: &[civ_core::PermanentId]) {
    let female = sim
        .people()
        .person(parent)
        .is_some_and(|q| q.sex == civ_agents::Sex::Female);
    let pop = sim.people_mut_for_tests();
    for c in children {
        let r = pop.records.get_mut(c).expect("on record");
        if female {
            r.mother = Some(parent);
        } else {
            r.father = Some(parent);
        }
    }
    pop.forget_derived();
}

#[test]
fn a_village_of_kin_does_not_follow_one_household_away_whole() {
    // Found by the recruit diagnostic (run 106, world 2 alone): whole villages went with a
    // coalition, nearly every household with two or more close kin among those going, while
    // their land at home sufficed. Founding counted the kin going and not the kin left behind,
    // and no ties at all, where moving weighs kin and those known there against here (ADR-0018
    // §5). Here one member of every household is a child of the organizing household's eldest,
    // so each has a parent among those going and brothers and sisters in every other household.
    let (mut sim, organizer, eldest, homes) = village_with_a_site();
    let firsts: Vec<_> = homes
        .iter()
        .map(|&h| sim.people().household(h).expect("lives").members[0])
        .collect();
    children_of(&mut sim, eldest, &firsts);
    let (members, _, _) = sim
        .with_ctx_for_tests(|pop, ctx| {
            pop.founding_plan_for_tests(ctx, organizer, f64::NEG_INFINITY)
        })
        .expect("weighed");
    assert_eq!(members[0], organizer);
    assert!(
        members.len() <= homes.len().div_ceil(2),
        "{} of {} households would go: {members:?}",
        members.len(),
        homes.len() + 1
    );
}

#[test]
fn a_household_with_more_kin_going_than_staying_still_goes() {
    // Founding weighs kin as moving does (ADR-0018 §5): a household whose member's parent and
    // brothers and sisters all go, and none of whose kin stay, goes with them.
    let (mut sim, organizer, eldest, homes) = village_with_a_site();
    let ours: Vec<_> = sim
        .people()
        .household(organizer)
        .expect("lives")
        .members
        .iter()
        .copied()
        .filter(|&m| m != eldest)
        .collect();
    let kin_home = homes[0];
    let child = sim.people().household(kin_home).expect("lives").members[0];
    let mut children = ours.clone();
    children.push(child);
    children_of(&mut sim, eldest, &children);
    let (members, _, _) = sim
        .with_ctx_for_tests(|pop, ctx| {
            pop.founding_plan_for_tests(ctx, organizer, f64::NEG_INFINITY)
        })
        .expect("weighed");
    assert!(members.contains(&kin_home), "{members:?}");
}

/// Home's vacant cropland counts a field whose household is no more as ground to be had: the
/// regime gives it out at the settlement's next review, so it is no more cropped than open ground
/// (ADR-0018 §5; ADR-0007 §2). The same field worked by a household of the living is cropped.
#[test]
fn a_field_whose_household_is_no_more_counts_as_vacant_at_home() {
    let mut sim = world(3, 50, &[]).expect("generates");
    sim.advance_minutes(30 * 24 * 60).expect("lives");
    let a = sim.land().settlements[0].id;
    let hearth = sim.land().settlements[0].hearth_m;
    let (organizer, _) = household_of(&sim, a);
    let vacant = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.founding_land_for_tests(ctx, organizer))
            .expect("at home")
            .1
    };
    let before = vacant(&mut sim);
    let side_m = 50.0f32;
    let area = f64::from(side_m * side_m) / 1.0e4;
    assert!(
        before > 2.0 * area,
        "{before} ha vacant: too little for the scene"
    );
    // A field beside the hearth, worked and held by a household that is no more.
    let gone = sim.allocate_id_for_tests();
    assert!(sim.people().household(gone).is_none());
    let id = sim.allocate_id_for_tests();
    let mut f = sim.land().fields[0].clone();
    f.id = id;
    f.household = gone;
    f.holder = civ_land::Party::Household(gone);
    f.lease = None;
    f.left_by = None;
    f.rect = civ_land::RectCm {
        x: ((hearth.0 + 20.0) * 100.0) as i32,
        y: ((hearth.1 + 20.0) * 100.0) as i32,
        w: (side_m * 100.0) as i32,
        h: (side_m * 100.0) as i32,
    };
    sim.land_mut_for_tests().fields.push(f);
    let with_gone = vacant(&mut sim);
    assert!(
        (with_gone - before).abs() < 1e-9,
        "{before} ha vacant before, {with_gone} with the field of a household no more"
    );
    // Given to the organizing household, the same field is cropped.
    let f = sim.land_mut_for_tests().fields.last_mut().expect("pushed");
    f.household = organizer;
    f.holder = civ_land::Party::Household(organizer);
    let with_living = vacant(&mut sim);
    assert!(
        (before - with_living - area).abs() < 1e-6,
        "{before} ha vacant before, {with_living} with the organizer's {area} ha field"
    );
}

/// Under each regime, home's vacant cropland counts as vacant what the land review would give
/// out (ADR-0007 §2): under holders, a field whose user is no more stays cropped while its holder
/// lives (it goes back to the holder, not to whoever needs it), and is vacant once its holder is
/// no more too; under allocation by need, a field whose user is no more is vacant whoever holds it.
#[test]
fn vacant_cropland_follows_the_regime_s_own_vacancy() {
    use civ_agents::params::LandUse;
    for land_use in [LandUse::Holder, LandUse::Need] {
        let mut sim = world(3, 50, &[]).expect("generates");
        sim.advance_minutes(30 * 24 * 60).expect("lives");
        sim.regime_mut_for_tests().land_use = land_use;
        let a = sim.land().settlements[0].id;
        let hearth = sim.land().settlements[0].hearth_m;
        let (organizer, _) = household_of(&sim, a);
        let vacant = |sim: &mut Sim| {
            sim.with_ctx_for_tests(|pop, ctx| pop.founding_land_for_tests(ctx, organizer))
                .expect("at home")
                .1
        };
        let before = vacant(&mut sim);
        let side_m = 50.0f32;
        let area = f64::from(side_m * side_m) / 1.0e4;
        assert!(
            before > 2.0 * area,
            "{before} ha vacant: too little for the scene"
        );
        // A field beside the hearth held by the organizing household, worked by one no more.
        let gone = sim.allocate_id_for_tests();
        let id = sim.allocate_id_for_tests();
        let mut f = sim.land().fields[0].clone();
        f.id = id;
        f.household = gone;
        f.holder = civ_land::Party::Household(organizer);
        f.lease = None;
        f.left_by = None;
        f.rect = civ_land::RectCm {
            x: ((hearth.0 + 20.0) * 100.0) as i32,
            y: ((hearth.1 + 20.0) * 100.0) as i32,
            w: (side_m * 100.0) as i32,
            h: (side_m * 100.0) as i32,
        };
        sim.land_mut_for_tests().fields.push(f);
        let held = vacant(&mut sim);
        let expected = match land_use {
            LandUse::Holder => before - area,
            LandUse::Need => before,
        };
        assert!(
            (held - expected).abs() < 1e-6,
            "{land_use:?}: {before} ha vacant before, {held} with a living holder's field"
        );
        // Its holder no more as well: vacant under either regime.
        sim.land_mut_for_tests()
            .fields
            .last_mut()
            .expect("pushed")
            .holder = civ_land::Party::Household(gone);
        let orphan = vacant(&mut sim);
        assert!(
            (orphan - before).abs() < 1e-6,
            "{land_use:?}: {before} ha vacant before, {orphan} with nobody's field"
        );
    }
}

/// A field site kept for the day is keyed on the wells and tips on its ground, as the search
/// keeps a new field clear of them (`farm::find_site`). Before, the key held fields, plots,
/// earthworks and outcrops only, so a site kept from before a well was dug or a tip laid that
/// day there was used still, where a world loaded after would search afresh (ADR-0011 §5). One
/// made far off, which the search cannot meet, leaves the key as it was.
#[test]
fn a_kept_field_site_is_keyed_on_the_wells_and_tips_on_its_ground() {
    use civ_agents::population::site_inputs_for_tests as key;
    use civ_core::PermanentId;
    use civ_land::RectCm;
    let sim = world(3, 50, &[30]).expect("generates");
    let ground = RectCm {
        x: 100_000,
        y: 100_000,
        w: 20_000,
        h: 20_000,
    };
    let on = RectCm {
        x: 105_000,
        y: 105_000,
        w: 400,
        h: 400,
    };
    let far = RectCm {
        x: 10_000_000,
        y: 10_000_000,
        w: 400,
        h: 400,
    };
    let homes = [(1_100.0_f32, 1_100.0_f32)];
    let before = key(sim.land(), Some(ground), &homes);
    let id = PermanentId::from_raw(999_999).expect("an id");
    let with_tip = |rect: RectCm| {
        let mut land = sim.land().clone();
        land.tips.list.push(civ_land::tips::TipGround { id, rect });
        key(&land, Some(ground), &homes)
    };
    assert_ne!(with_tip(on), before, "a tip laid on the ground");
    assert_eq!(with_tip(far), before, "a tip laid far off");
    let with_well = |rect: RectCm| {
        let mut land = sim.land().clone();
        let at = SimTime::from_minutes(0);
        land.wells.list.push(civ_land::wells::Well {
            id,
            system: 0,
            cell: 0,
            rect,
            household: id,
            polity: None,
            ground_m: 0.0,
            depth_m: 0.0,
            target_m: 0.0,
            work_h: 0.0,
            skill_h: 0.0,
            quality: 0.0,
            loss: 0.0,
            mend_h: 0.0,
            cover_h: 0.0,
            covered: false,
            worth: 0.0,
            level_m: 0.0,
            level_at: at,
            drawn_l: 0.0,
            begun: at,
            state: civ_land::wells::WellState::Digging,
            crew: (0, 0),
        });
        key(&land, Some(ground), &homes)
    };
    assert_ne!(with_well(on), before, "a well begun on the ground");
    assert_eq!(with_well(far), before, "a well begun far off");
}

/// The nineteenth coverage pass (§8 26, fifth): a field site kept for the day stands only while
/// its stamp does (`SiteStamp`), the cheap check before its key is read again. A tip laid
/// anywhere moves it, as a well or a field does. A plot is let go when a plan's finding takes its
/// building down, so a plot let go and another claimed the same day leaves the count of plots as
/// it was: before, the stamp held the count alone, so a site found beside the plot let go, or
/// where the new one lies, was used still (a build with debug assertions panics on the key's
/// check), where a world loaded after would search afresh (ADR-0011 §5).
#[test]
fn a_kept_field_site_is_read_again_after_a_tip_or_a_plot_let_go_and_another_claimed() {
    use civ_agents::population::site_stamp_stands_for_tests as stands;
    use civ_core::PermanentId;
    use civ_land::RectCm;
    let sim = world(3, 50, &[30]).expect("generates");
    let ground = Some(RectCm {
        x: 100_000,
        y: 100_000,
        w: 20_000,
        h: 20_000,
    });
    let rect = RectCm {
        x: 105_000,
        y: 105_000,
        w: 400,
        h: 400,
    };
    let id = |n: u64| PermanentId::from_raw(999_000 + n).expect("an id");
    let plot = |n: u64| civ_land::Plot {
        id: id(n),
        household: id(0),
        rect,
        use_: civ_land::PlotUse::Dwelling,
        since: SimTime::from_minutes(0),
        receipt: None,
        allotted: None,
    };
    let mut before = sim.land().clone();
    before.plots.push(plot(1));
    before.plots.push(plot(2));
    assert!(stands(&before, &before.clone(), ground), "nothing changed");
    let mut tipped = before.clone();
    tipped
        .tips
        .list
        .push(civ_land::tips::TipGround { id: id(9), rect });
    assert!(!stands(&before, &tipped, ground), "a tip laid");
    let mut claimed = before.clone();
    claimed.plots.push(plot(3));
    assert!(!stands(&before, &claimed, ground), "a plot claimed");
    let mut let_go = before.clone();
    let_go.plots.retain(|p| p.id != id(1));
    assert!(!stands(&before, &let_go, ground), "a plot let go");
    // One let go and another claimed: as many plots as before, but not the same.
    let_go.plots.push(plot(3));
    assert_eq!(let_go.plots.len(), before.plots.len());
    assert!(
        !stands(&before, &let_go, ground),
        "a plot let go and another claimed the same day"
    );
}

/// The eighteenth coverage pass (§8 24, seventh's exact cut, 3407e5a): a field site kept for the
/// day is keyed only on the homes near enough to its ground to keep a field off, nearer than the
/// 15 m gap `farm::find_site` keeps a field from a home, measured on whole centimetres from the
/// ground's box. A home inside the ground or nearer than the gap, square on or at a corner,
/// changes the key; one at the gap exactly, or far off, cannot change what the search finds and
/// leaves it as it was. Were the gap measured short of the search's, a home that bears on the
/// search would leave a kept site standing that a world loaded after would not find.
#[test]
fn a_kept_field_site_is_keyed_on_the_homes_nearer_its_ground_than_a_field_keeps_from_one() {
    use civ_agents::population::site_inputs_for_tests as key;
    use civ_land::RectCm;
    let sim = world(3, 50, &[30]).expect("generates");
    // The ground from 1,000 m to 1,200 m each way.
    let ground = RectCm {
        x: 100_000,
        y: 100_000,
        w: 20_000,
        h: 20_000,
    };
    let none = key(sim.land(), Some(ground), &[]);
    let with = |home: (f32, f32)| key(sim.land(), Some(ground), &[home]);
    // Bearing on the search: within the ground, 14.5 m short of its west edge, and 14.5 m from
    // its south-west corner (9 m and 11.5 m off).
    for home in [(1_100.0, 1_100.0), (985.5, 1_100.0), (991.0, 988.5)] {
        assert_ne!(with(home), none, "a home at {home:?} bears on the search");
    }
    // Not bearing on it: 15 m from its west edge, 15 m from its south-west corner (9 m and
    // 12 m off), and far off.
    for home in [(985.0, 1_100.0), (991.0, 988.0), (5_000.0, 5_000.0)] {
        assert_eq!(
            with(home),
            none,
            "a home at {home:?} cannot bear on the search"
        );
    }
    // With no ground to look over, no home bears on it.
    assert_eq!(
        key(sim.land(), None, &[(1_100.0, 1_100.0)]),
        key(sim.land(), None, &[])
    );
}

/// A settlement's people a year (plan §8 34, wire 1.118): for each year ended since its founding,
/// its people at the start, born, died, came and went sum to its people at the end, the next
/// year's start, and agree with the accounts read over each year on their own.
#[test]
fn a_settlement_s_people_a_year_sum_from_one_year_to_the_next() {
    use civ_schema::{flatbuffers, wire};
    let mut sim = world(3, 50, &[30]).expect("generates");
    sim.advance_minutes(150 * 24 * 60).expect("lives");
    // A family sent far from both camps founds a settlement in the middle of year 1.
    let far = dry_ground_apart(&sim, 1200.0).expect("dry ground far from both camps");
    let sent = sim.spawn_family(far).expect("a family arrives");
    assert!(sent.founded, "far from both camps it makes its own");
    // To February of year 3: years 1 and 2 have ended.
    let to = SimTime::from_date(3, 2, 1, 0, 0).expect("a date");
    sim.advance_minutes(to.minutes() - sim.now().minutes())
        .expect("lives");
    assert_eq!(sim.date().year, 3);
    let bytes = civ_sim::frames::wealth::wealth_response(&sim);
    let wealth = flatbuffers::root::<wire::Response>(&bytes)
        .expect("decodes")
        .body_as_wealth()
        .expect("wealth");
    let pop = sim.people();
    let year_start = |y: i64| SimTime::from_date(y, 1, 1, 0, 0).expect("a date");
    let mut firsts = Vec::new();
    for w in wealth.settlements().iter().flatten() {
        let s = sim
            .land()
            .settlements
            .iter()
            .find(|s| s.id.get() == w.settlement())
            .expect("a settlement");
        let years: Vec<_> = w.people_years().iter().flatten().collect();
        assert_eq!(years.len(), 2, "{}: years 1 and 2", s.name);
        assert_eq!(years[0].year(), 1);
        assert_eq!(years[0].from_minute(), s.founded.minutes() + 1);
        assert_eq!(years[1].year(), 2);
        assert_eq!(years[1].from_minute(), year_start(2).minutes());
        for (k, y) in years.iter().enumerate() {
            let sum = i64::from(y.people_start()) + i64::from(y.born()) - i64::from(y.died())
                + i64::from(y.came())
                - i64::from(y.went());
            assert_eq!(
                sum,
                i64::from(y.people_end()),
                "{} year {}",
                s.name,
                y.year()
            );
            if let Some(next) = years.get(k + 1) {
                assert_eq!(y.people_end(), next.people_start(), "{}", s.name);
            }
            // The same as the accounts over that span read on their own.
            let a = pop.accounts(
                s.id,
                SimTime::from_minutes(y.from_minute()),
                year_start(y.year() + 1),
            );
            assert_eq!(
                (
                    a.start,
                    a.births,
                    a.deaths,
                    a.arrived(),
                    a.departed(),
                    a.end
                ),
                (
                    y.people_start(),
                    y.born(),
                    y.died(),
                    y.came(),
                    y.went(),
                    y.people_end()
                ),
                "{} year {}",
                s.name,
                y.year()
            );
        }
        // The last year's end is who lived there as this year began.
        let last = years[1];
        assert_eq!(
            last.people_end(),
            pop.accounts(s.id, year_start(3), sim.now()).start,
            "{}",
            s.name
        );
        firsts.push((s.founding, years[0].people_start()));
    }
    // Its founders are its people at the start of the year it was founded.
    firsts.sort_by_key(|f| std::cmp::Reverse(f.1));
    assert_eq!(firsts.len(), 3, "both camps and the family's settlement");
    assert_eq!(firsts[0], (Founding::Setup, 50));
    assert_eq!(firsts[1], (Founding::Setup, 30));
    assert_eq!(
        firsts[2],
        (Founding::Sent, sent.people.len() as u32),
        "the family"
    );
}

/// A settlement's travel on the wire (plan §8 34, eighth item; M8b slice CR; wire 1.121): the
/// tally's year before this one and this year so far, its days and minutes by group, purpose and
/// mode as the tally holds them, an older year not sent.
#[test]
fn a_settlement_s_travel_is_the_tally_s_on_the_wire() {
    use civ_agents::travel::{Mode, Occupation, band_words};
    use civ_schema::{flatbuffers, wire};
    let mut sim = world(3, 30, &[30]).expect("generates");
    sim.advance_minutes(6 * 24 * 60).expect("lives");
    let year = sim.date().year;
    let ids: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), 2);
    // The first camp's tally as if it had lived the year before and the one before that.
    {
        let travel = &mut sim.people_mut_for_tests().travel;
        let mut before = travel.years[&(year, ids[0])].clone();
        before.days[Occupation::Fields as usize][3] += 10;
        before.minutes[Occupation::Fields as usize] += 400.0;
        travel.years.insert((year - 1, ids[0]), before.clone());
        travel.years.insert((year - 2, ids[0]), before);
    }
    let bytes = civ_sim::frames::wealth::wealth_response(&sim);
    let wealth = flatbuffers::root::<wire::Response>(&bytes)
        .expect("decodes")
        .body_as_wealth()
        .expect("wealth");
    let pop = sim.people();
    let mut seen = 0;
    for w in wealth.settlements().iter().flatten() {
        let id = ids
            .iter()
            .copied()
            .find(|s| s.get() == w.settlement())
            .expect("a settlement");
        let years: Vec<_> = w.travel().iter().flatten().collect();
        let expected: Vec<i64> = if id == ids[0] {
            vec![year - 1, year]
        } else {
            vec![year]
        };
        assert_eq!(years.iter().map(|y| y.year()).collect::<Vec<_>>(), expected);
        for y in years {
            let t = &pop.travel.years[&(y.year(), id)];
            let days: u32 = t.days.iter().flatten().sum();
            assert!(days > 0);
            assert_eq!(y.days(), days);
            let minutes: f64 = t.minutes.iter().sum();
            assert!(minutes > 0.0, "its people went somewhere in six days");
            let close = |a: f32, b: f64| (f64::from(a) - b).abs() <= 1e-3 * b.abs().max(1.0);
            assert!(close(y.minutes_a_day(), minutes / f64::from(days)));
            // Each group with a day, in the tally's order, with its mean and median day.
            let groups: Vec<_> = y.groups().iter().flatten().collect();
            let had: Vec<_> = Occupation::ALL
                .iter()
                .filter(|o| t.days[**o as usize].iter().sum::<u32>() > 0)
                .collect();
            assert_eq!(groups.len(), had.len());
            for (g, o) in groups.iter().zip(had) {
                let n: u32 = t.days[*o as usize].iter().sum();
                assert_eq!(g.name(), Some(o.name()));
                assert_eq!(g.days(), n);
                assert!(close(
                    g.minutes_a_day(),
                    t.minutes[*o as usize] / f64::from(n)
                ));
                let median = t.median_band(*o).map(band_words).unwrap_or_default();
                assert_eq!(g.median(), Some(median.as_str()));
            }
            assert_eq!(groups.iter().map(|g| g.days()).sum::<u32>(), days);
            // Every purpose, the most minutes first, in words, a share of the day's minutes.
            let purposes: Vec<_> = y.purposes().iter().flatten().collect();
            assert_eq!(purposes.len(), t.purposes.len());
            assert!(!purposes.is_empty());
            for p in &purposes {
                assert!(!p.name().unwrap_or("_").contains('_'), "{:?}", p.name());
                assert!(close(
                    p.minutes_a_day(),
                    f64::from(p.minutes()) / f64::from(days)
                ));
            }
            assert!(
                purposes
                    .windows(2)
                    .all(|w| w[0].minutes() >= w[1].minutes())
            );
            let trips: u32 = t.purposes.values().map(|x| x.trips).sum();
            assert_eq!(purposes.iter().map(|p| p.trips()).sum::<u32>(), trips);
            // The modes with a trip, and the waits.
            let modes: Vec<_> = y.modes().iter().flatten().collect();
            let used: Vec<_> = Mode::ALL
                .iter()
                .zip(&t.modes)
                .filter(|(_, x)| x.trips > 0)
                .collect();
            assert_eq!(modes.len(), used.len());
            for (m, (mode, x)) in modes.iter().zip(used) {
                assert_eq!(m.name(), Some(mode.name()));
                assert_eq!(m.trips(), x.trips);
            }
            assert_eq!(y.waits(), t.waits.trips);
            seen += 1;
        }
    }
    assert_eq!(
        seen, 3,
        "two years of the first camp and this year of the second"
    );
}
