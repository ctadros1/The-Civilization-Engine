//! The people in view (live-scale slice L08): a snapshot's list of people is what it was when each
//! was read from the world by itself, byte for byte, in a world lived in detail, by household and
//! by both; the people of a rectangle are that list cut to it, with those on the road across its
//! edge; and a world looked at every quarter of an hour lives as one nobody looks at.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Person;
use civ_content::ContentRegistry;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::flatbuffers::{self, FlatBufferBuilder, ForwardsUOffset, Vector, WIPOffset};
use civ_schema::wire;
use civ_sim::frames::kept::Kept;
use civ_sim::frames::view::{self, PeopleQuery, PeopleRows, Rect};
use civ_sim::{Mode, NewWorld, SPEED_MAX, Sim, persist};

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

/// Two groups who know of each other.
fn world() -> Sim {
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "In view".to_owned(),
            seed: 1,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: true,
            regime_id: String::new(),
            start_id: String::new(),
            cultures: Vec::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert!(sim.founding_problem().is_none(), "every group settles");
    sim
}

type Briefs<'a> = WIPOffset<Vector<'a, ForwardsUOffset<wire::PersonBrief<'a>>>>;

/// The people's briefs as they were made before this slice, each read from the world by itself.
fn walked<'a>(fbb: &mut FlatBufferBuilder<'a>, sim: &Sim) -> Briefs<'a> {
    let now = sim.now();
    let mut people: Vec<&Person> = sim.people().people.iter().map(|(_, p)| p).collect();
    people.sort_by_key(|p| p.id);
    let briefs: Vec<_> = people
        .into_iter()
        .map(|p| {
            let (trip, trip_rev) = p
                .trip
                .as_ref()
                .filter(|_| sim.mode() == Mode::Detailed)
                .map_or((0, 0), |t| (t.id, t.rev));
            let block = sim.people().day_block(p.id, now);
            let midnight = now.day_index() * MINUTES_PER_DAY;
            let (x, y) = block.map_or_else(|| p.position_at(now.minutes() as f64), |b| b.at);
            wire::PersonBrief::create(
                fbb,
                &wire::PersonBriefArgs {
                    id: p.id.get(),
                    pos: Some(&wire::Vec2::new(x, y)),
                    activity: block.map_or(p.act.def, |b| b.def),
                    trip,
                    trip_rev,
                    sex: match p.sex {
                        civ_agents::Sex::Female => wire::Sex::Female,
                        civ_agents::Sex::Male => wire::Sex::Male,
                    },
                    age_years: p.age_years(now) as f32,
                    household: p.household.get(),
                    asleep: block.map_or(p.asleep, |b| b.asleep),
                    block_until_minute: block.map_or(0, |b| midnight + i64::from(b.until)),
                },
            )
        })
        .collect();
    fbb.create_vector(&briefs)
}

/// A snapshot of nothing but people, as bytes.
fn snapshot<'a>(mut fbb: FlatBufferBuilder<'a>, people: Briefs<'a>) -> Vec<u8> {
    let root = wire::Snapshot::create(
        &mut fbb,
        &wire::SnapshotArgs {
            people: Some(people),
            ..Default::default()
        },
    );
    fbb.finish(root, None);
    fbb.finished_data().to_vec()
}

/// The whole map.
fn whole(sim: &Sim) -> Rect {
    let (width, height) = sim.map().extent_m();
    Rect {
        from: (0.0, 0.0),
        to: (width as f32, height as f32),
    }
}

/// Everything a brief tells, to compare two by.
type Told = (
    u64,
    (f32, f32),
    u16,
    (u64, u32),
    wire::Sex,
    f32,
    u64,
    (bool, i64),
);

fn told(p: &wire::PersonBrief<'_>) -> Told {
    let at = p.pos().expect("a place");
    (
        p.id(),
        (at.x(), at.y()),
        p.activity(),
        (p.trip(), p.trip_rev()),
        p.sex(),
        p.age_years(),
        p.household(),
        (p.asleep(), p.block_until_minute()),
    )
}

/// The rows against the world walked the old way, whole and cut to rectangles.
fn same(sim: &Sim, when: &str) {
    let rows = PeopleRows::of(sim);
    let mut old = FlatBufferBuilder::new();
    let briefs = walked(&mut old, sim);
    let old = snapshot(old, briefs);
    let mut new = FlatBufferBuilder::new();
    let briefs = view::briefs(&mut new, &rows.rows);
    assert!(
        old == snapshot(new, briefs),
        "{when}, at {}: everybody is told of as before",
        sim.now()
    );
    let list = flatbuffers::root::<wire::Snapshot>(&old).expect("decodes");
    let all: Vec<Told> = list.people().iter().flatten().map(|p| told(&p)).collect();
    assert_eq!(all.len(), sim.people().living());

    // About each hearth, near and far, about somebody's own feet, and the whole map.
    let about = |(x, y): (f32, f32), r: f32| Rect {
        from: (x - r, y - r),
        to: (x + r, y + r),
    };
    let mut rects = vec![whole(sim), about(all[0].1, 0.0)];
    for s in &sim.land().settlements {
        rects.extend([5.0, 60.0, 700.0].map(|r| about(s.hearth_m, r)));
    }
    for rect in rects {
        let query = PeopleQuery {
            view: Some(rect),
            ..PeopleQuery::default()
        };
        let bytes = view::people_in_view(&rows, 1, &query).expect("answers");
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let answer = response.body_as_people_in_view().expect("people");
        let there: Vec<Told> = answer.people().iter().flatten().map(|p| told(&p)).collect();
        // Cut by hand, not by the rectangle's own rule.
        let cut: Vec<Told> = all
            .iter()
            .filter(|p| {
                let (x, y) = p.1;
                !(x < rect.from.0 || x > rect.to.0 || y < rect.from.1 || y > rect.to.1)
            })
            .copied()
            .collect();
        assert_eq!(there, cut, "{when}, {rect:?}");
        assert_eq!(answer.in_view() as usize, cut.len());
        assert_eq!(answer.shown() as usize, cut.len());
        assert_eq!(answer.living() as usize, all.len());
        assert_eq!(answer.minute(), sim.now().minutes());
    }
}

#[test]
fn the_people_of_a_rectangle_are_the_full_list_cut_to_it() {
    let mut sim = world();
    same(&sim, "as founded");
    // In detail, through a day: somebody is on the road at some of these.
    let mut on_the_road = false;
    for hour in 0..24 {
        sim.advance_minutes(60).expect("lives");
        on_the_road |= PeopleRows::of(&sim).rows.iter().any(|r| r.trip != 0);
        same(&sim, &format!("in detail, hour {hour}"));
    }
    assert!(on_the_road, "somebody walked");
    // One place by household and the other in detail.
    let second = sim.land().settlements[1].id;
    sim.set_household_resolved([second]);
    sim.advance_to_midnight().expect("lives");
    let mut in_blocks = 0;
    for hour in 0..24 {
        sim.advance_minutes(60).expect("lives");
        let rows = PeopleRows::of(&sim).rows;
        in_blocks += rows.iter().filter(|r| r.block_until_minute != 0).count();
        same(&sim, &format!("one place by household, hour {hour}"));
    }
    assert!(in_blocks > 0, "somebody was in a block of their day");
    // At Max nobody is shown on the road.
    sim.set_speed(SPEED_MAX).expect("Max");
    sim.advance_to_midnight().expect("lives");
    assert_eq!(sim.mode(), Mode::Accelerated);
    same(&sim, "at Max");
    assert!(PeopleRows::of(&sim).rows.iter().all(|r| r.trip == 0));
}

#[test]
fn a_world_looked_at_lives_as_one_nobody_looks_at() {
    let (mut seen, mut alone) = (world(), world());
    let mut kept = Kept::default();
    let everybody = PeopleQuery {
        view: Some(whole(&seen)),
        ids: vec![1, 2, 3],
        households: vec![1, 2, 3],
        limit: 5,
    };
    for looks in 1..=100 {
        seen.advance_minutes(15).expect("lives");
        alone.advance_minutes(15).expect("lives");
        let rows = kept.people(&seen);
        // Two look at one walk.
        for _ in 0..2 {
            view::people_in_view(&rows, 1, &everybody).expect("answers");
        }
        assert_eq!(kept.walks(), looks);
    }
    let (a, b) = (
        persist::encode_sections(&seen),
        persist::encode_sections(&alone),
    );
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(&b) {
        assert!(
            a.tag == b.tag && (a.tag == persist::SECTION_META || a.bytes == b.bytes),
            "{} differs in a world that was looked at",
            a.tag
        );
    }
}
