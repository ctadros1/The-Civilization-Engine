//! Wells (M6a slice AY, step three; ADR-0021 §1, §3): a household weighs one beside its home by
//! the walking it would save over its lining's life against the hours to dig and line it to the
//! depth it expects water at; its people dig it; it meets water where the water table stands
//! above its floor, or is dug deeper, or given up, and its depth becomes what others expect; its
//! household and its kin draw from it, and anyone short of water; what is drawn comes out of the
//! water table at the day's end; its lining rots until it is relined or falls in.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::ChronicleKind;
use civ_agents::WellStep;
use civ_agents::population::WellWeighed;
use civ_agents::uses::Place;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::buildings::PlotUse;
use civ_land::wells::WellState;
use civ_sim::{NewWorld, Sim, persist};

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

/// A village of world `seed`, with a fixed identity so it lives the same life every run.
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

/// Lives on to `minute` past the next midnight.
fn to_morning(sim: &mut Sim, minute: i64) {
    let rest = DAY - sim.now().minutes().rem_euclid(DAY) + minute;
    sim.advance_minutes(rest).expect("advances");
}

/// Households with people, by id.
fn households(sim: &Sim) -> Vec<PermanentId> {
    let mut out: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    out.sort_unstable();
    out
}

/// The home of household `h`, metres.
fn home_of(sim: &Sim, h: PermanentId) -> (f32, f32) {
    sim.people()
        .households
        .iter()
        .find(|(_, x)| x.id == h)
        .expect("the household")
        .1
        .home
}

/// Lives on until homes stand, then has households weigh a well, by id, until one begins one:
/// that household and its well. At eight in the morning.
fn a_well_begun(sim: &mut Sim) -> (PermanentId, PermanentId) {
    for _ in 0..12 {
        to_morning(sim, 8 * 60);
        if let Some(w) = sim
            .land()
            .wells
            .list
            .iter()
            .find(|w| w.state == WellState::Digging)
        {
            return (w.household, w.id);
        }
        for h in households(sim) {
            let weighed = sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, h));
            if let WellWeighed::Begun { saved_h, labour_h } = weighed {
                assert!(saved_h > labour_h);
                let w = sim.land().wells.list.last().expect("begun");
                return (h, w.id);
            }
        }
        sim.advance_minutes(10 * DAY).expect("lives");
    }
    panic!("no household began a well");
}

/// The water table's head under well `well`, metres, and its patch.
fn head_under(sim: &Sim, well: PermanentId) -> (f64, usize) {
    let w = sim.land().wells.get(well).expect("the well");
    let p = sim.land().patches.of_cell(w.cell as usize, sim.map().width);
    (sim.land().water.heads[p], p)
}

/// Sets the water table under well `well` to stand `above` metres above its target floor.
fn set_water(sim: &mut Sim, well: PermanentId, above: f64) {
    let w = *sim.land().wells.get(well).expect("the well");
    let (_, p) = head_under(sim, well);
    let floor = f64::from(w.ground_m) - f64::from(w.target_m);
    sim.land_mut_for_tests().water.heads[p] = floor + above;
}

/// Hours to dig and line well `well` down to its target from where it is now.
fn hours_left(sim: &Sim, well: PermanentId) -> f64 {
    let w = sim.land().wells.get(well).expect("the well");
    let def = &sim.rules().catalog.wells[w.system];
    let h_per_m = def.h_per_m(sim.rules().people.digging.h_per_m3);
    f64::from(w.target_m - w.depth_m) * h_per_m
}

/// Digs and lines well `well` to its target now.
fn dig_out(sim: &mut Sim, well: PermanentId) {
    let hours = hours_left(sim, well) + 0.5;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_for_tests(ctx, well, hours));
}

/// Chronicle entries about wells: step and sentence.
fn well_entries(sim: &Sim) -> Vec<(f64, String)> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == ChronicleKind::Well)
        .map(|e| (e.number, e.name.clone()))
        .collect()
}

/// A village of world 6 with one household's well dug and open, its water table standing two
/// metres above its floor: the household and its well.
fn an_open_well() -> (Sim, PermanentId, PermanentId) {
    let mut sim = village(6);
    let (h, well) = a_well_begun(&mut sim);
    set_water(&mut sim, well, 2.0);
    dig_out(&mut sim, well);
    assert!(sim.land().wells.get(well).expect("the well").is_open());
    (sim, h, well)
}

#[test]
fn a_household_weighs_a_well_by_the_walk_it_would_save_and_digs_it_beside_its_home() {
    let mut sim = village(6);
    let (h, well) = a_well_begun(&mut sim);
    let w = *sim.land().wells.get(well).expect("the well");
    let def = sim.rules().catalog.wells[w.system].clone();
    assert_eq!(def.id, "core:well/timber_lined");
    // Beside its home: within eight metres of its home plot, on ground nobody else holds.
    let plot = sim
        .land()
        .plots
        .iter()
        .find(|p| p.household == h && p.use_ == PlotUse::Dwelling)
        .expect("a home plot")
        .rect;
    assert!(w.rect.near(&plot, 800 + 150), "{:?} {:?}", w.rect, plot);
    assert!(!w.rect.near(&plot, 0));
    assert!(sim.land().plots.iter().all(|p| !p.rect.near(&w.rect, 0)));
    assert!(sim.land().fields.iter().all(|f| !f.rect.near(&w.rect, 0)));
    // A metre below where its people expect the water, no deeper than its diggers go.
    assert!(
        w.target_m >= def.water_m as f32 && w.target_m <= def.max_depth_m as f32,
        "{}",
        w.target_m
    );
    assert_eq!(w.depth_m, 0.0);
    assert!(w.worth > 0.0, "{}", w.worth);
    // A second weighing begins nothing more while it is being dug.
    let again = sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, h));
    assert_eq!(again, WellWeighed::Busy);
    assert_eq!(
        sim.land()
            .wells
            .list
            .iter()
            .filter(|w| w.household == h)
            .count(),
        1
    );
    // Its people choose to dig it, a session at a time, no more of them a day than its shaft
    // has room for.
    for _ in 0..60 {
        sim.advance_minutes(DAY).expect("lives");
        let w = sim.land().wells.get(well).expect("the well");
        assert!(u32::from(w.crew.1) <= def.crew, "{:?}", w.crew);
        if w.work_h > 0.0 {
            break;
        }
    }
    let w = sim.land().wells.get(well).expect("the well");
    assert!(w.work_h > 0.0 && w.depth_m > 0.0, "{w:?}");
    assert!(w.skill_h > 0.0 || w.is_open());
}

#[test]
fn a_shaft_meets_water_where_the_water_table_stands_above_its_floor() {
    let mut sim = village(6);
    let (_, well) = a_well_begun(&mut sim);
    set_water(&mut sim, well, 0.5);
    // Half way down, nothing yet.
    let half = hours_left(&sim, well) / 2.0;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_for_tests(ctx, well, half));
    let w = *sim.land().wells.get(well).expect("the well");
    assert_eq!(w.state, WellState::Digging);
    assert!((w.depth_m - w.target_m / 2.0).abs() < 0.01, "{w:?}");
    // At its target it meets the water and opens, its lining's quality drawn from its diggers'
    // skill, the water standing in it at the water table.
    dig_out(&mut sim, well);
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(matches!(w.state, WellState::Open { .. }), "{:?}", w.state);
    assert_eq!(w.depth_m, w.target_m);
    assert!(w.quality > 0.0 && w.quality <= 1.0);
    let (head, _) = head_under(&sim, well);
    assert!((w.level_m - head).abs() < 1e-9);
    assert!(w.floor_m() < head);
    let entries = well_entries(&sim);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].0, f64::from(WellStep::Opened as u8));
    assert!(entries[0].1.contains("met water"), "{}", entries[0].1);
    assert!(sim.land().wells.problems(1).is_empty());
}

#[test]
fn a_dry_shaft_is_dug_deeper_and_at_the_deepest_given_up_and_others_expect_water_below_it() {
    let mut sim = village(6);
    let (h, well) = a_well_begun(&mut sim);
    let max = sim.rules().catalog.wells[0].max_depth_m as f32;
    // The water table far below anything its diggers would reach.
    let (_, p) = head_under(&sim, well);
    let ground = sim.land().wells.get(well).expect("the well").ground_m;
    sim.land_mut_for_tests().water.heads[p] = f64::from(ground) - 40.0;
    // At its target it meets nothing and is dug a metre deeper, and so on to the deepest.
    let first = sim.land().wells.get(well).expect("the well").target_m;
    dig_out(&mut sim, well);
    let w = *sim.land().wells.get(well).expect("the well");
    if first + 1.0 <= max {
        assert_eq!(w.state, WellState::Digging);
        assert!((w.target_m - (first + 1.0)).abs() < 1e-4, "{w:?}");
    }
    for _ in 0..12 {
        if sim.land().wells.get(well).expect("the well").state != WellState::Digging {
            break;
        }
        dig_out(&mut sim, well);
    }
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(matches!(w.state, WellState::GivenUp { .. }), "{w:?}");
    assert!(w.depth_m <= max && w.depth_m > max - 1.0, "{}", w.depth_m);
    let entries = well_entries(&sim);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].0, f64::from(WellStep::GivenUp as u8));
    assert!(entries[0].1.contains("no water"), "{}", entries[0].1);
    // A given-up shaft is no source.
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, h, true))
            .is_none_or(|o| o.well != Some(well))
    );
    // Its depth is what the village now knows: anyone weighing a well expects water below its
    // floor, as deep again as the column its diggers wanted.
    let dry_floor = w.floor_m();
    let water_m = sim.rules().catalog.wells[0].water_m;
    let before = sim.land().wells.list.len();
    for other in households(&sim) {
        sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, other));
    }
    for w in &sim.land().wells.list[before..] {
        assert!(
            w.floor_m() <= dry_floor - 2.0 * water_m + 1e-3,
            "a well to {} below a dry floor at {dry_floor}",
            w.floor_m()
        );
    }
}

#[test]
fn people_draw_from_their_own_well_and_the_water_table_gives_what_they_drew() {
    let (mut sim, h, well) = an_open_well();
    let o = sim
        .with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, h, false))
        .expect("a source");
    assert_eq!(o.well, Some(well));
    // With no water at home, its people fetch from it through the morning.
    {
        let pop = sim.people_mut_for_tests();
        for (_, x) in pop.households.iter_mut() {
            if x.id == h {
                x.water_l = 0.0;
            }
        }
    }
    sim.advance_minutes(4 * 60).expect("lives");
    let cell = sim.land().wells.get(well).expect("the well").cell;
    let draws = sim
        .people()
        .uses
        .today
        .iter()
        .filter(|u| u.place == Place::Source(cell) && u.household == h)
        .count();
    assert!(draws > 0, "nobody drew at the well");
    let w = *sim.land().wells.get(well).expect("the well");
    let carry = sim.rules().people.household.carry_water_l;
    assert!(
        (w.drawn_l - draws as f64 * carry).abs() < 1e-6,
        "{} L for {draws} loads",
        w.drawn_l
    );
    // What it uses follows the walk to it: a few steps.
    let x = sim
        .people()
        .households
        .iter()
        .find(|(_, x)| x.id == h)
        .expect("the household")
        .1;
    assert_eq!(x.water_use_l, 20.0);
    // At the day's end what was drawn comes out of the water table under it: a twin in which
    // nothing was drawn has the water table that much higher there, and the same elsewhere.
    let mut twin = reloaded(&mut sim);
    if let Some(w) = twin.land_mut_for_tests().wells.get_mut(well) {
        w.drawn_l = 0.0;
    }
    to_morning(&mut sim, 1);
    to_morning(&mut twin, 1);
    let (head, p) = head_under(&sim, well);
    let (twin_head, _) = head_under(&twin, well);
    let aq = &sim.land().water.aquifer;
    let expect = if aq.stage[p].is_some() {
        0.0
    } else {
        w.drawn_l / 1000.0 / aq.storage_m2[p]
    };
    assert!(expect >= 0.0);
    assert!(
        ((twin_head - head) - expect).abs() < 1e-9,
        "{} against {expect}",
        twin_head - head
    );
    for (q, (a, b)) in sim
        .land()
        .water
        .heads
        .iter()
        .zip(&twin.land().water.heads)
        .enumerate()
    {
        if q != p {
            assert_eq!(a, b, "patch {q}");
        }
    }
    assert_eq!(sim.land().wells.get(well).expect("the well").drawn_l, 0.0);
}

#[test]
fn a_household_passes_over_a_source_its_people_suspect_while_it_knows_another() {
    use civ_agents::uses::Place;
    use civ_agents::word::Counts;
    let (mut sim, h, well) = an_open_well();
    let source = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, h, false))
            .expect("a source")
    };
    assert_eq!(source(&mut sim).well, Some(well));
    // One of its people comes to suspect the well (M6a slice BA): it goes elsewhere.
    let cell = sim.land().wells.get(well).expect("the well").cell;
    let member = sim.people().household(h).expect("a household").members[0];
    let today = sim.now().day_index();
    sim.people_mut_for_tests()
        .word
        .suspect(member, Place::Source(cell), Counts::default(), today);
    let mut suspected = vec![cell];
    let mut next = source(&mut sim);
    assert_eq!(next.well, None);
    // Each source it goes to instead, once suspected too, is passed over for another it knows,
    // never for one suspected; suspecting every one it knows, it draws where it would have.
    while next.well.is_none() {
        assert!(
            !suspected.contains(&next.cell),
            "went back to a suspected source"
        );
        assert!(suspected.len() < 20, "no end to the sources it knows");
        suspected.push(next.cell);
        sim.people_mut_for_tests().word.suspect(
            member,
            Place::Source(next.cell),
            Counts::default(),
            today,
        );
        next = source(&mut sim);
    }
    assert_eq!(next.well, Some(well));
    assert!(suspected.len() >= 2);
    // Among them, more than one stretch of the water's edge (M6a slice BA, step four): passing
    // over the nearest, its people go further along the water.
    let map = sim.map();
    let w = map.width as i64;
    let edges = suspected
        .iter()
        .filter(|&&c| {
            let (x, y) = (i64::from(c) % w, i64::from(c) / w);
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0
                        && ny >= 0
                        && nx < w
                        && ny < map.height as i64
                        && map.water[(ny * w + nx) as usize] != civ_world::WATER_LAND
                })
            })
        })
        .count();
    assert!(edges >= 2, "{suspected:?}");
}

#[test]
fn a_household_that_suspects_its_own_well_makes_it_a_lid_and_curb() {
    use civ_agents::uses::Place;
    use civ_agents::word::Counts;
    let (mut sim, h, well) = an_open_well();
    let cell = sim.land().wells.get(well).expect("the well").cell;
    let member = sim.people().household(h).expect("a household").members[0];
    let today = sim.now().day_index();
    sim.people_mut_for_tests()
        .word
        .suspect(member, Place::Source(cell), Counts::default(), today);
    // At the day's turn the work is owed, as relining is.
    to_morning(&mut sim, 0);
    let w = *sim.land().wells.get(well).expect("the well");
    let cover_h = sim.rules().catalog.wells[w.system].cover_h as f32;
    assert!(w.covered || w.cover_h > 0.0, "{w:?}");
    assert!(w.cover_h <= cover_h);
    if !w.covered {
        assert!(w.is_worked());
        let words = civ_sim::frames::water::well_words(&sim, &w);
        assert!(words.contains("being made a lid and curb"), "{words}");
        sim.with_ctx_for_tests(|pop, ctx| {
            pop.well_work_for_tests(ctx, well, f64::from(cover_h) + 0.5)
        });
    }
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(w.covered && w.cover_h == 0.0 && !w.is_worked(), "{w:?}");
    let words = civ_sim::frames::water::well_words(&sim, &w);
    assert!(words.ends_with("it has a lid and curb"), "{words}");
    assert!(sim.people().chronicle.iter().any(|c| {
        c.kind == civ_agents::ChronicleKind::Well
            && c.name
                .ends_with("made their timber-lined well a lid and curb.")
    }));
    // It is not covered again.
    to_morning(&mut sim, 0);
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(w.covered && w.cover_h == 0.0);
}

#[test]
fn a_well_serves_its_household_its_kin_and_anyone_short_of_water() {
    let (mut sim, h, well) = an_open_well();
    let at = sim
        .land()
        .wells
        .get(well)
        .expect("the well")
        .rect
        .centre_m();
    let others: Vec<PermanentId> = households(&sim).into_iter().filter(|&o| o != h).collect();
    assert!(others.len() >= 2, "{others:?}");
    // A neighbour lives beside the well: the household nearest it, its home put halfway between
    // the well and the well's household's home. (Which household digs the first well, and where it
    // lives, move with the village's first weeks; in M11d's thirteenth part the well's household
    // had built its home 170 m from all the others.)
    {
        let own = home_of(&sim, h);
        let beside = ((at.0 + own.0) / 2.0, (at.1 + own.1) / 2.0);
        let nearest = others
            .iter()
            .copied()
            .min_by(|&a, &b| {
                let d = |o: PermanentId| {
                    let p = home_of(&sim, o);
                    (p.0 - at.0).hypot(p.1 - at.1)
                };
                d(a).total_cmp(&d(b))
            })
            .expect("a neighbour");
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == nearest {
                x.home = beside;
            }
        }
    }
    // Nobody else's people draw there unless short of water; short, they draw at the nearer of
    // it and their own water.
    for &o in &others {
        let not_short =
            sim.with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, o, false));
        assert!(not_short.is_none_or(|w| w.well != Some(well)), "{o}");
        let short = sim
            .with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, o, true))
            .expect("a source");
        if short.well != Some(well) {
            let home = home_of(&sim, o);
            let wear = &sim.land().wear;
            if let Some(s) = sim
                .nav()
                .segment_seconds(&sim.map().elevation, home, at, &|c| wear.factor(c))
            {
                assert!(short.walk_min * 60.0 <= f64::from(s) + 1e-6, "{o}");
            }
        }
    }
    // A household for whom the well is nearer than its own water, one of whose people is made a
    // child of the well's household's, is kin: its people draw there now, not short of water.
    let kin = others
        .iter()
        .copied()
        .find(|&o| {
            sim.with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, o, true))
                .is_some_and(|w| w.well == Some(well))
        })
        .expect("a neighbour nearer the well than its own water");
    let first_member = |sim: &Sim, of: PermanentId| {
        sim.people()
            .households
            .iter()
            .find(|(_, x)| x.id == of)
            .expect("the household")
            .1
            .members[0]
    };
    let (parent, child) = (first_member(&sim, h), first_member(&sim, kin));
    sim.people_mut_for_tests()
        .records
        .get_mut(&child)
        .expect("a record")
        .mother = Some(parent);
    let own = sim
        .with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, kin, false))
        .expect("a source");
    assert_eq!(own.well, Some(well), "kin draw at the well");
}

#[test]
fn rot_takes_a_lining_until_its_household_relines_it_or_it_falls_in() {
    let (mut sim, h, well) = an_open_well();
    // Sound while rot has taken less than half of what its lining had.
    {
        let w = sim
            .land_mut_for_tests()
            .wells
            .get_mut(well)
            .expect("the well");
        w.quality = 0.6;
        w.loss = 0.29;
    }
    let weighed = sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, h));
    assert_eq!(weighed, WellWeighed::Sound);
    // Past half, its household weighs relining it, and does: the lining's hours, metre by metre.
    sim.land_mut_for_tests()
        .wells
        .get_mut(well)
        .expect("the well")
        .loss = 0.31;
    let weighed = sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, h));
    assert!(matches!(weighed, WellWeighed::Reline { .. }), "{weighed:?}");
    let w = *sim.land().wells.get(well).expect("the well");
    let lining = sim.rules().catalog.wells[w.system].lining_h_per_m;
    assert!((f64::from(w.mend_h) - f64::from(w.depth_m) * lining).abs() < 1e-3);
    assert!(w.is_open(), "drawn from while it is relined");
    let mend = f64::from(w.mend_h);
    let relined = |sim: &Sim| {
        well_entries(sim)
            .iter()
            .filter(|e| e.0 == f64::from(WellStep::Relined as u8))
            .count()
    };
    // Half the work tells nothing; finished, the relining is told once (backlog D, second
    // item's "Not yet").
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_for_tests(ctx, well, mend / 2.0));
    assert_eq!(relined(&sim), 0);
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_for_tests(ctx, well, mend));
    let w = *sim.land().wells.get(well).expect("the well");
    assert_eq!((w.mend_h, w.loss), (0.0, 0.0));
    assert!(w.quality > 0.0 && w.quality <= 1.0);
    assert_eq!(relined(&sim), 1);
    let told = well_entries(&sim).last().cloned().expect("an entry");
    assert_eq!(told.0, f64::from(WellStep::Relined as u8));
    assert!(
        told.1.contains("'s household relined their ") && told.1.ends_with(": it is sound again."),
        "{}",
        told.1
    );
    // Left to rot through, it falls in on the first of a month.
    sim.land_mut_for_tests()
        .wells
        .get_mut(well)
        .expect("the well")
        .loss = w.quality - 1e-4;
    for _ in 0..32 {
        sim.advance_minutes(DAY).expect("lives");
        if sim.now().date().day == 1 {
            break;
        }
    }
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(matches!(w.state, WellState::FellIn { .. }), "{:?}", w.state);
    let entries = well_entries(&sim);
    assert_eq!(
        entries.last().map(|e| e.0),
        Some(f64::from(WellStep::FellIn as u8))
    );
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, h, true))
            .is_none_or(|o| o.well != Some(well))
    );
}

/// A save of `sim` loaded again, checked to be the same section for section.
fn reloaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "well").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    same(sim, &loaded);
    loaded
}

fn same(a: &Sim, b: &Sim) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

#[test]
fn wells_dug_and_drawn_from_save_load_and_go_on_alike() {
    let (mut sim, h, _) = an_open_well();
    // Another household's well being dug, and the open one drawn from.
    for o in households(&sim) {
        if o != h
            && matches!(
                sim.with_ctx_for_tests(|pop, ctx| pop.review_well_for_tests(ctx, o)),
                WellWeighed::Begun { .. }
            )
        {
            break;
        }
    }
    sim.advance_minutes(3 * 60).expect("lives");
    assert!(
        sim.land()
            .wells
            .list
            .iter()
            .any(|w| w.drawn_l > 0.0 || w.work_h > 0.0)
    );
    let mut loaded = reloaded(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    loaded.advance_minutes(DAY).expect("advances");
    same(&sim, &loaded);
}

#[test]
fn a_well_someone_suspects_is_put_to_the_gathering_to_close_and_kept_by_those_who_know_it() {
    use civ_agents::polity::{LawStatus, PolicyKind, Stance, StanceRecord};
    use civ_agents::word::Counts;
    let (mut sim, h, well) = an_open_well();
    let cell = sim.land().wells.get(well).expect("the well").cell;
    let settlement = sim
        .people()
        .household(h)
        .and_then(|x| x.settlement)
        .expect("settled");
    let now = sim.now();
    let today = now.day_index();
    let grown = sim.rules().people.family.independent_age;
    let adult = |sim: &Sim, of: PermanentId| {
        sim.people()
            .household(of)
            .expect("a household")
            .members
            .iter()
            .copied()
            .find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= grown)
            })
            .expect("an adult")
    };
    let a = adult(&sim, h);
    // Someone of another household, who will not know of the law.
    let other = households(&sim)
        .into_iter()
        .find(|&o| o != h)
        .expect("another household");
    let b = adult(&sim, other);
    // Nothing else is before the gathering.
    {
        let pop = sim.people_mut_for_tests();
        for p in &mut pop.polities {
            p.gathering = None;
            for l in &mut p.laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
    }
    // Someone of another household holds, from their tally, that the well sickens: three of four
    // households they know to draw there had sickness lately, against none of ten elsewhere. Its
    // closing would cost the household that draws there its walk to other water, and it
    // believes nothing avoided; the suspecting household draws elsewhere and neither gains nor
    // loses.
    let counts = Counts {
        sick_at: 3,
        at: 4,
        sick_elsewhere: 0,
        elsewhere: 10,
    };
    sim.people_mut_for_tests()
        .word
        .suspect(b, Place::Source(cell), counts, today);
    let gains =
        sim.with_ctx_for_tests(|pop, ctx| pop.closure_gains_for_tests(ctx, settlement, cell));
    let gain_of = |gains: &[(PermanentId, f64)], x: PermanentId| {
        gains.iter().find(|g| g.0 == x).map_or(0.0, |g| g.1)
    };
    assert!(gain_of(&gains, h) < 0.0, "{gains:?}");
    assert_eq!(gain_of(&gains, other), 0.0);
    sim.people_mut_for_tests()
        .word
        .unsuspect(b, Place::Source(cell));
    // Now one of the well's own household holds it instead.
    sim.people_mut_for_tests()
        .word
        .suspect(a, Place::Source(cell), counts, today);
    // Their household gains by its closing: it believes the sickness it would avoid worth more
    // than the walk to its other water. Nobody who suspects nothing gains, and a household that
    // would draw there believing nothing would lose.
    let gains =
        sim.with_ctx_for_tests(|pop, ctx| pop.closure_gains_for_tests(ctx, settlement, cell));
    assert!(gain_of(&gains, h) > 0.0, "{gains:?}");
    for &(x, g) in &gains {
        if x == h {
            continue;
        }
        assert!(g <= 0.0, "{x}: {g}");
        let draws_there = sim
            .with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, x, false))
            .is_some_and(|o| o.well == Some(well));
        if draws_there {
            assert!(g < 0.0, "{x} draws there and suspects nothing: {g}");
        }
    }
    // At the polity's review, they propose closing it (the issue is theirs alone).
    sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
    let (pi, law) = {
        let pop = sim.people();
        let pi = pop
            .polities
            .iter()
            .position(|p| p.settlement == settlement)
            .expect("a polity");
        let law = pop.polities[pi].agenda().expect("a proposal").clone();
        (pi, law)
    };
    assert_eq!(law.kind, PolicyKind::CloseSource);
    assert_eq!(law.sponsor, a);
    assert_eq!(law.issue, civ_agents::polity::IssueKind::SourceSuspected);
    assert_eq!(
        sim.people().polities[pi].closure_of(law.id),
        Some(Place::Source(cell))
    );
    let what = civ_sim::frames::word::law_text(&sim, &sim.people().polities[pi], &law);
    assert!(
        what.starts_with("the closing of ")
            && what.ends_with("'s household's well: nobody may draw there"),
        "{what}"
    );
    let told = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|c| c.kind == ChronicleKind::LawProposed)
        .expect("told");
    assert_eq!(
        told.name,
        format!("{what}, because they hold that the water there sickens")
    );
    // It saves and loads exactly.
    reloaded(&mut sim);
    // Passed, as its gathering would pass it, and the suspicion let go: the sponsor keeps it,
    // passing the well over for their household's other water; someone who has not heard of it
    // draws where they would.
    {
        let pop = sim.people_mut_for_tests();
        pop.word.unsuspect(a, Place::Source(cell));
        let l = pop.polities[pi].law_mut(law.id).expect("the law");
        l.status = LawStatus::InForce;
        l.stances.push(StanceRecord {
            person: a,
            household: h,
            stance: Stance::Support,
            gain: 0.0,
            regard: 0.0,
            opinion: 0.0,
            values: 0.0,
            view: 0.0,
            owed: 0.0,
        });
    }
    let by = |sim: &mut Sim, who: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.water_source_by_for_tests(ctx, who, false))
            .expect("a source")
    };
    assert_ne!(
        by(&mut sim, a).cell,
        cell,
        "the sponsor drew at the closed well"
    );
    assert_eq!(
        sim.people().polities[pi].closed_now(),
        vec![(Place::Source(cell), law.id)]
    );
    // Someone in their household who has not heard of it draws there still, while it is theirs.
    if let Some(&c) = sim
        .people()
        .household(h)
        .expect("a household")
        .members
        .iter()
        .find(|&&m| m != a)
    {
        assert_eq!(by(&mut sim, c).well, Some(well));
    }
    // Drawing there breaks it, knowing of it or not.
    sim.people_mut_for_tests().drew_at_for_tests(a, h, cell);
    sim.people_mut_for_tests().drew_at_for_tests(b, other, cell);
    let c = sim.people().polities[pi]
        .laws
        .iter()
        .find(|l| l.id == law.id)
        .expect("the law")
        .compliance;
    assert_eq!((c.broken, c.broken_unaware), (1, 1));
    reloaded(&mut sim);
}

#[test]
fn a_well_dug_together_by_law_is_worked_in_shares_and_its_people_draw_at_it() {
    use civ_agents::polity::{LawStatus, PolicyKind};
    let mut sim = village(6);
    // Homes stand, and nobody has a well yet.
    for _ in 0..3 {
        to_morning(&mut sim, 8 * 60);
    }
    let all = households(&sim);
    let settlement = sim
        .people()
        .household(all[0])
        .and_then(|x| x.settlement)
        .expect("settled");
    // Its people walk under a minute to the water: no walk is far, whatever a well would save.
    assert!(all.iter().all(|&h| {
        sim.people()
            .household(h)
            .expect("a household")
            .water_walk_min
            < 1.0
    }));
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_well_for_tests(ctx, settlement))
            .is_none()
    );
    // Its people walked far for water: a quarter of an hour each way, as far as the people
    // profile's use of water begins to fall with the walk.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.water_walk_min = 15.0;
    }
    let (site, saves, life) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_well_for_tests(ctx, settlement))
        .expect("a well worth digging together");
    let (hearth, name) = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .map(|s| (s.hearth_m, s.name.clone()))
        .expect("the settlement");
    let at = site.rect.centre_m();
    assert!(
        (at.0 - hearth.0).hypot(at.1 - hearth.1) < 15.0,
        "{at:?} {hearth:?}"
    );
    let saved: f64 = saves.iter().map(|s| s.1).sum::<f64>() * life;
    assert!(
        saved > f64::from(site.labour_h),
        "{saved} {}",
        site.labour_h
    );
    assert!(saves.iter().all(|s| s.1 > 0.0), "{saves:?}");
    // Each household gains by it.
    let gains = sim.with_ctx_for_tests(|pop, ctx| {
        pop.site_gains_for_tests(ctx, settlement, PolicyKind::DigWell, site.cell)
    });
    assert!(gains.iter().all(|g| g.1 > 0.0), "{gains:?}");
    // At the polity's review, someone proposes it, the issue being the walk.
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = true;
    }
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == settlement)
        .expect("a polity");
    let mut proposed = None;
    for _ in 0..12 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[pi].gathering = None;
            for l in &mut pop.polities[pi].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        let law = sim.people().polities[pi].agenda().cloned();
        match law {
            Some(l) if l.kind == PolicyKind::DigWell => {
                proposed = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("a well proposed");
    assert_eq!(law.issue, civ_agents::polity::IssueKind::WaterFar);
    assert_eq!(sim.people().polities[pi].well_site_of(law.id), Some(site));
    let what = civ_sim::frames::word::law_text(&sim, &sim.people().polities[pi], &law);
    assert_eq!(
        what,
        format!(
            "a well {:.1} m deep beside the hearth, each household doing its share of {:.0} \
             hours of work",
            site.target_m, site.labour_h
        )
    );
    // Passed, as its gathering would pass it: the polity begins it.
    let polity = sim.people().polities[pi].id;
    sim.people_mut_for_tests().polities[pi]
        .law_mut(law.id)
        .expect("the law")
        .status = LawStatus::InForce;
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_well_for_tests(ctx, polity, site));
    let well = sim
        .land()
        .wells
        .list
        .iter()
        .find(|w| w.polity == Some(polity))
        .expect("the polity's well")
        .id;
    let w = *sim.land().wells.get(well).expect("the well");
    assert_eq!((w.cell, w.state), (site.cell, WellState::Digging));
    let words = civ_sim::frames::water::well_words(&sim, &w);
    assert!(
        words.starts_with(&format!("{name}'s timber-lined well, being dug")),
        "{words}"
    );
    // Someone of one household works on it: their household's share is kept.
    let first = all[0];
    let worker = sim.people().household(first).expect("a household").members[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_by_for_tests(ctx, worker, well, 3.0));
    assert!((sim.land().wells.given(well, first) - 3.0).abs() < 1e-4);
    assert!(sim.land().wells.get(well).expect("the well").depth_m > 0.0);
    reloaded(&mut sim);
    // Another household's people finish it where water stands above its floor.
    set_water(&mut sim, well, 2.0);
    let second = all[1];
    let worker = sim.people().household(second).expect("a household").members[0];
    let hours = hours_left(&sim, well) + 0.5;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_by_for_tests(ctx, worker, well, hours));
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(w.is_open(), "{w:?}");
    assert!(sim.land().wells.given(well, second) > 0.0);
    let told = well_entries(&sim);
    assert!(
        told.iter().any(|(_, s)| s.starts_with(&format!(
            "{name}'s people finished the timber-lined well their gathering agreed to dig beside \
             the hearth"
        ))),
        "{told:?}"
    );
    // Its people draw at it by right.
    let drawn = all.iter().any(|&h| {
        sim.with_ctx_for_tests(|pop, ctx| pop.water_source_for_tests(ctx, h, false))
            .is_some_and(|o| o.well == Some(well))
    });
    assert!(drawn, "nobody of the settlement would draw at its well");
    reloaded(&mut sim);
}

/// A village of world 6 whose polity dug a well beside the hearth by a `dig_well` law in force,
/// open with the water table two metres above its floor, as its people walked a quarter of an
/// hour each way for water when they agreed to it: the sim, the polity's index, the law, the
/// well and the settlement's households.
fn a_polity_well() -> (Sim, usize, PermanentId, PermanentId, Vec<PermanentId>) {
    use civ_agents::polity::{IssueKind, LawStatus, PolicyKind};
    let mut sim = village(6);
    for _ in 0..3 {
        to_morning(&mut sim, 8 * 60);
    }
    let all = households(&sim);
    let settlement = sim
        .people()
        .household(all[0])
        .and_then(|x| x.settlement)
        .expect("settled");
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.water_walk_min = 15.0;
    }
    let (site, _, _) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_well_for_tests(ctx, settlement))
        .expect("a well worth digging together");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == settlement)
        .expect("a polity");
    let policy = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|d| d.kind == PolicyKind::DigWell)
        .expect("in core") as u16;
    let sponsor = sim.people().household(all[0]).expect("a household").members[0];
    let law = sim
        .with_ctx_for_tests(|pop, ctx| {
            pop.propose_for_tests(ctx, settlement, sponsor, policy, IssueKind::WaterFar)
        })
        .expect("proposed");
    {
        let p = &mut sim.people_mut_for_tests().polities[pi];
        p.gathering = None;
        p.wells.push((law, site));
        p.law_mut(law).expect("the law").status = LawStatus::InForce;
    }
    let polity = sim.people().polities[pi].id;
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_well_for_tests(ctx, polity, site));
    let well = sim
        .land()
        .wells
        .list
        .iter()
        .find(|w| w.polity == Some(polity))
        .expect("the polity's well")
        .id;
    set_water(&mut sim, well, 2.0);
    let worker = sim.people().household(all[1]).expect("a household").members[0];
    let hours = hours_left(&sim, well) + 0.5;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_by_for_tests(ctx, worker, well, hours));
    assert!(sim.land().wells.get(well).expect("the well").is_open());
    (sim, pi, law, well, all)
}

#[test]
fn a_polity_relines_and_covers_its_well_while_its_law_is_in_force_and_not_after() {
    use civ_agents::polity::LawStatus;
    use civ_agents::word::Counts;
    let (mut sim, pi, law, well, all) = a_polity_well();
    let review = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.public_well_reviews_for_tests(ctx, pi))
    };
    // Sound while rot has taken less than half of what its lining had, as a household's.
    {
        let w = sim
            .land_mut_for_tests()
            .wells
            .get_mut(well)
            .expect("the well");
        w.quality = 0.6;
        w.loss = 0.29;
    }
    assert_eq!(review(&mut sim), vec![(well, WellWeighed::Sound)]);
    assert!(!sim.land().wells.get(well).expect("the well").is_worked());
    // Past half, the polity weighs relining it by the walking it saves its households over a new
    // lining's life, and asks the lining's hours, metre by metre.
    sim.land_mut_for_tests()
        .wells
        .get_mut(well)
        .expect("the well")
        .loss = 0.31;
    let weighed = review(&mut sim);
    let [(id, WellWeighed::Reline { saved_h, labour_h })] = weighed[..] else {
        panic!("{weighed:?}");
    };
    assert_eq!(id, well);
    assert!(saved_h > labour_h, "{saved_h} {labour_h}");
    let w = *sim.land().wells.get(well).expect("the well");
    let def = &sim.rules().catalog.wells[w.system];
    let (lining, cover) = (def.lining_h_per_m, def.cover_h);
    assert!((f64::from(w.mend_h) - f64::from(w.depth_m) * lining).abs() < 1e-3);
    assert!((f64::from(w.mend_h) - labour_h).abs() < 1e-3);
    assert!(
        w.is_open() && w.is_worked(),
        "drawn from while it is relined"
    );
    assert!(w.worth > 0.0);
    // It is not asked twice.
    assert!(review(&mut sim).is_empty());
    reloaded(&mut sim);
    // Someone of a third household relines it: their household's hours are kept as given.
    let third = all[2];
    let worker = sim.people().household(third).expect("a household").members[0];
    let before = sim.land().wells.given(well, third);
    let mend = f64::from(w.mend_h);
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_by_for_tests(ctx, worker, well, mend + 0.1));
    let w = *sim.land().wells.get(well).expect("the well");
    assert_eq!((w.mend_h, w.loss), (0.0, 0.0));
    assert!(w.quality > 0.0 && w.quality <= 1.0);
    // The relining finished is told in the chronicle, naming who finished it (backlog D, second
    // item's "Not yet").
    let village = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == sim.people().polities[pi].settlement)
        .map(|s| s.name.clone())
        .expect("the settlement");
    let worker_name = sim.people().name_of(worker);
    assert!(
        well_entries(&sim).iter().any(|(step, s)| {
            *step == f64::from(WellStep::Relined as u8)
                && s == &format!(
                    "{village}'s people relined the timber-lined well beside the hearth, \
                     {worker_name} finishing it: it is sound again."
                )
        }),
        "{:?}",
        well_entries(&sim)
    );
    assert!((f64::from(sim.land().wells.given(well, third) - before) - mend).abs() < 1e-3);
    // Someone of the settlement holds that its water sickens: the polity asks a lid and curb, as
    // a household covers a well it suspects, and its people make it.
    let member = sim.people().household(all[3]).expect("a household").members[0];
    let today = sim.now().day_index();
    sim.people_mut_for_tests().word.suspect(
        member,
        Place::Source(w.cell),
        Counts::default(),
        today,
    );
    assert_eq!(review(&mut sim), vec![(well, WellWeighed::Sound)]);
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(
        (f64::from(w.cover_h) - cover).abs() < 1e-3 && w.is_worked(),
        "{w:?}"
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_by_for_tests(ctx, member, well, cover + 0.5));
    let w = *sim.land().wells.get(well).expect("the well");
    assert!(w.covered && w.cover_h == 0.0 && !w.is_worked(), "{w:?}");
    let name = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == sim.people().polities[pi].settlement)
        .map(|s| s.name.clone())
        .expect("the settlement");
    assert!(
        well_entries(&sim).iter().any(|(step, s)| {
            *step == f64::from(WellStep::Covered as u8)
                && s.starts_with(&format!(
                    "{name}'s people made the timber-lined well beside the hearth a lid and curb"
                ))
        }),
        "{:?}",
        well_entries(&sim)
    );
    // Not covered again.
    review(&mut sim);
    assert_eq!(sim.land().wells.get(well).expect("the well").cover_h, 0.0);
    // Worn again and the relining asked, then the law ended: the work asked mends nothing.
    sim.land_mut_for_tests()
        .wells
        .get_mut(well)
        .expect("the well")
        .loss = 0.9 * w.quality;
    assert!(matches!(
        review(&mut sim)[..],
        [(_, WellWeighed::Reline { .. })]
    ));
    let asked = sim.land().wells.get(well).expect("the well").mend_h;
    assert!(asked > 0.0);
    sim.people_mut_for_tests().polities[pi]
        .law_mut(law)
        .expect("the law")
        .status = LawStatus::Superseded;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_by_for_tests(ctx, worker, well, 100.0));
    let w = *sim.land().wells.get(well).expect("the well");
    assert_eq!(w.mend_h, asked);
    assert!(w.loss > 0.0);
    // And with the law ended nobody weighs relining it.
    sim.land_mut_for_tests()
        .wells
        .get_mut(well)
        .expect("the well")
        .mend_h = 0.0;
    assert!(review(&mut sim).is_empty());
    assert_eq!(sim.land().wells.get(well).expect("the well").mend_h, 0.0);
    reloaded(&mut sim);
}

#[test]
fn a_closing_nobody_suspects_any_longer_is_put_to_an_end_and_one_still_suspected_is_not() {
    use civ_agents::polity::{IssueKind, LawStatus, Outcome, PolicyKind, Stance};
    use civ_agents::word::Counts;
    let (mut sim, h, well) = an_open_well();
    let cell = sim.land().wells.get(well).expect("the well").cell;
    let settlement = sim
        .people()
        .household(h)
        .and_then(|x| x.settlement)
        .expect("settled");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == settlement)
        .expect("a polity");
    let now = sim.now();
    let grown = sim.rules().people.family.independent_age;
    let adults_of = |sim: &Sim, of: PermanentId| -> Vec<PermanentId> {
        sim.people()
            .household(of)
            .expect("a household")
            .members
            .iter()
            .copied()
            .filter(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= grown)
            })
            .collect()
    };
    let a = adults_of(&sim, h)[0];
    let other = households(&sim)
        .into_iter()
        .find(|&o| o != h)
        .expect("another household");
    let b = adults_of(&sim, other)[0];
    // The well is closed by a law in force, and nothing else is before the gathering.
    let close = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|d| d.kind == PolicyKind::CloseSource)
        .expect("in core") as u16;
    let closing = sim
        .with_ctx_for_tests(|pop, ctx| {
            pop.propose_for_tests(ctx, settlement, a, close, IssueKind::SourceSuspected)
        })
        .expect("proposed");
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = true;
        let p = &mut pop.polities[pi];
        p.closed.push((closing, Place::Source(cell)));
        p.law_mut(closing).expect("the law").status = LawStatus::InForce;
    }
    let clear = |sim: &mut Sim| {
        let p = &mut sim.people_mut_for_tests().polities[pi];
        p.gathering = None;
        for l in &mut p.laws {
            if l.status == LawStatus::Proposed {
                l.status = LawStatus::Rejected;
            }
        }
    };
    // Reviews until one proposes an end to the closing, or nothing: what was proposed.
    let reviews = |sim: &mut Sim| {
        for _ in 0..12 {
            clear(sim);
            sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
            match sim.people().polities[pi].agenda().cloned() {
                Some(l) if l.ends == Some(closing) => return Some(l),
                Some(_) => continue,
                None => return None,
            }
        }
        None
    };
    // Someone of another household still holds that the water there sickens: nobody proposes
    // ending it.
    let counts = Counts {
        sick_at: 3,
        at: 4,
        sick_elsewhere: 0,
        elsewhere: 10,
    };
    let today = now.day_index();
    sim.people_mut_for_tests()
        .word
        .suspect(b, Place::Source(cell), counts, today);
    let unsuspected =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, _| pop.unsuspected_closings_for_tests(pi));
    assert!(unsuspected(&mut sim).is_empty());
    assert!(reviews(&mut sim).is_none());
    assert_eq!(
        sim.people().polities[pi].closed_now(),
        vec![(Place::Source(cell), closing)]
    );
    // What an end would save the well's household, 0.014 points of walking, is far within the
    // quarter point either way within which a member abstains. One of it stood for the end only
    // where they were the one to put it forward, which chance decides. Here the household's lot
    // weighs twenty times as much, so the walk is enough to move its people.
    sim.rules_mut_for_tests()
        .expect("rules")
        .people
        .polity
        .w_gain *= 20.0;
    // Nobody holds it any longer: the household that would draw there but for the closing gains
    // by its end (the walking it would save, against a sickness it believes nothing of), and
    // nobody who suspects nothing loses by it.
    sim.people_mut_for_tests()
        .word
        .unsuspect(b, Place::Source(cell));
    assert_eq!(unsuspected(&mut sim), vec![(closing, cell)]);
    let gains = sim.with_ctx_for_tests(|pop, ctx| {
        pop.site_gains_for_tests(ctx, settlement, PolicyKind::CloseSource, cell)
    });
    let kept_by_h = gains.iter().find(|g| g.0 == h).map_or(0.0, |g| g.1);
    assert!(kept_by_h < 0.0, "{gains:?}");
    assert!(gains.iter().all(|g| g.1 <= 0.0), "{gains:?}");
    // At the polity's review, someone proposes ending it, the issue being that nobody suspects
    // its source.
    let end = reviews(&mut sim).expect("an end to the closing proposed");
    assert_eq!(end.kind, PolicyKind::Repeal);
    assert_eq!(end.issue, IssueKind::ClosingUnsuspected);
    let what = civ_sim::frames::word::law_text(&sim, &sim.people().polities[pi], &end);
    assert!(
        what.starts_with("an end to the closing of ")
            && what.ends_with("'s household's well: people may draw there again"),
        "{what}"
    );
    let told = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|c| c.kind == ChronicleKind::LawProposed)
        .expect("told");
    assert_eq!(
        told.name,
        format!("{what}, because nobody holds any longer that the water there sickens")
    );
    let mut again = reloaded(&mut sim);
    // Its gathering sits, every adult of the settlement there, and decides as they stand: those
    // who hold security dear above what they would walk may keep it. Failed, the closing stands.
    let present: Vec<PermanentId> = households(&sim)
        .into_iter()
        .flat_map(|x| adults_of(&sim, x))
        .collect();
    let sit = |sim: &mut Sim, present: Vec<PermanentId>| {
        let g = sim.people_mut_for_tests().polities[pi]
            .gathering
            .as_mut()
            .expect("called");
        g.day = today;
        g.present = present;
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_gathering_for_tests(ctx, pi));
        sim.people().polities[pi]
            .laws
            .iter()
            .find(|l| l.id == end.id)
            .expect("the end")
            .clone()
    };
    let decided = sit(&mut sim, present.clone());
    let opposed: Vec<PermanentId> = decided
        .stances
        .iter()
        .filter(|r| r.stance == Stance::Oppose)
        .map(|r| r.person)
        .collect();
    // The well's household, which would draw there again, stands for it.
    assert!(
        decided
            .stances
            .iter()
            .any(|r| r.household == h && r.stance == Stance::Support),
        "{decided:?}"
    );
    let ended = |sim: &Sim| {
        sim.people().polities[pi]
            .laws
            .iter()
            .find(|l| l.id == closing)
            .map(|l| l.status)
            .expect("the closing")
    };
    if decided.outcome != Some(Outcome::Passed) {
        assert_eq!(decided.status, LawStatus::Rejected);
        assert_eq!(ended(&sim), LawStatus::InForce);
        assert_eq!(unsuspected(&mut sim), vec![(closing, cell)]);
        // The same gathering without those who stood against it, in the world as it was
        // before it sat: it passes.
        let present: Vec<PermanentId> = present
            .into_iter()
            .filter(|p| !opposed.contains(p))
            .collect();
        let decided = sit(&mut again, present);
        assert_eq!(decided.outcome, Some(Outcome::Passed), "{decided:?}");
        sim = again;
    }
    // Passed, the end is carried, the closing is superseded and the well's household draws there
    // again.
    let decided = sim.people().polities[pi]
        .laws
        .iter()
        .find(|l| l.id == end.id)
        .expect("the end")
        .clone();
    assert_eq!(decided.status, LawStatus::Carried);
    assert_eq!(ended(&sim), LawStatus::Superseded);
    assert!(sim.people().polities[pi].closed_now().is_empty());
    assert!(unsuspected(&mut sim).is_empty());
    let source = sim
        .with_ctx_for_tests(|pop, ctx| pop.water_source_by_for_tests(ctx, a, false))
        .expect("a source");
    assert_eq!(source.well, Some(well));
    reloaded(&mut sim);
}

/// Lives `sim` on minute by minute to the end of `minutes` and `after` minutes more, saving it at
/// each minute of `minutes`, and checks that each world loaded from those saves is, `after`
/// minutes on, the same in every section as the world it was saved from.
fn saved_each_minute_goes_on_alike(
    sim: &mut Sim,
    minutes: std::ops::RangeInclusive<i64>,
    after: i64,
) {
    use std::hash::{Hash, Hasher};
    let digest = |sim: &Sim| -> Vec<(String, u64)> {
        persist::encode_sections(sim)
            .iter()
            .map(|x| {
                let mut h = std::collections::hash_map::DefaultHasher::new();
                x.bytes.hash(&mut h);
                (format!("{}#{}", x.tag, x.index), h.finish())
            })
            .collect()
    };
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let (first, last) = (*minutes.start(), *minutes.end());
    assert!(
        sim.now().minutes() <= first,
        "{} {first}",
        sim.now().minutes()
    );
    sim.advance_minutes(first - sim.now().minutes())
        .expect("advances");
    let mut saved = Vec::new();
    let mut lived = std::collections::BTreeMap::new();
    while sim.now().minutes() <= last + after {
        let m = sim.now().minutes();
        if minutes.contains(&m) {
            let save = persist::save(sim, &saves, commons_persist::SaveKind::Manual, "well")
                .expect("saves");
            saved.push((m, save.path));
        }
        if minutes.contains(&(m - after)) {
            lived.insert(m, digest(sim));
        }
        sim.advance_minutes(1).expect("advances");
    }
    for (m, path) in saved {
        let mut loaded = persist::load(&path, content()).expect("loads");
        for _ in 0..after {
            loaded.advance_minutes(1).expect("advances");
        }
        let differ: Vec<String> = digest(&loaded)
            .into_iter()
            .zip(&lived[&(m + after)])
            .filter(|(a, b)| a.1 != b.1)
            .map(|(a, _)| a.0)
            .collect();
        assert!(
            differ.is_empty(),
            "saved at minute {m}, {after} minutes on: {differ:?} differ"
        );
    }
}

/// A village of world 6 whose household's well, its water table two metres above its floor, is
/// dug and lined to within two hours of its target: the household and its well.
fn a_well_nearly_dug() -> (Sim, PermanentId, PermanentId) {
    let mut sim = village(6);
    let (h, well) = a_well_begun(&mut sim);
    set_water(&mut sim, well, 2.0);
    let hours = hours_left(&sim, well) - 2.0;
    sim.with_ctx_for_tests(|pop, ctx| pop.well_work_for_tests(ctx, well, hours));
    assert!(!sim.land().wells.get(well).expect("the well").is_open());
    (sim, h, well)
}

/// A world saved in any minute as a household's people finish digging its well goes on alike
/// (backlog D's fourteenth item found one saved as a passing place was finished that did not).
#[test]
fn a_world_saved_in_any_minute_as_a_households_people_finish_its_well_goes_on_alike() {
    let (mut sim, _h, well) = a_well_nearly_dug();
    let opened = |sim: &Sim| sim.land().wells.get(well).expect("the well").is_open();
    // What the well saves is worth ten times the work, so that its people come to it before their
    // fields: whose well it is, and how far they walk without it, follows where homes come to
    // stand.
    sim.land_mut_for_tests()
        .wells
        .get_mut(well)
        .expect("the well")
        .worth *= 10.0;
    // The minute they finish it, found by living a copy of the world: the minutes saved are those
    // about it.
    let mut ahead = reloaded(&mut sim);
    for _ in 0..3 * DAY {
        if opened(&ahead) {
            break;
        }
        ahead.advance_minutes(1).expect("lives");
    }
    assert!(opened(&ahead), "finished within three days");
    let (start, done) = (sim.now().minutes(), ahead.now().minutes());
    sim.advance_minutes(done - 10 - start).expect("lives");
    assert!(!opened(&sim));
    saved_each_minute_goes_on_alike(&mut sim, done - 10..=done + 6, 30);
    assert!(opened(&sim));
}
