//! Who is in view (live-scale slice L08; wire 1.127): everybody living as small plain rows, made in
//! one walk at each snapshot, and what is told of them afterwards from those rows alone: everybody,
//! a sample of everybody, or the people of a rectangle of the map with their true count.
//!
//! The rows are of one minute of one world and hold nothing of it, so a host may answer from them
//! on any thread, and in the middle of a midnight that takes a minute. Nothing here is read by the
//! simulation or saved.

use std::collections::{BTreeMap, BTreeSet};

use civ_agents::{DayBlock, Person};
use civ_core::rng::mix64;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::flatbuffers::{FlatBufferBuilder, ForwardsUOffset, Vector, WIPOffset};
use civ_schema::wire;

use super::people::{sex, vec2};
use super::{QueryError, response};
use crate::Sim;

/// People a snapshot's list holds at most, for whoever asks for the people in their view.
///
/// NUDGE: 5,000, about what the page draws at once without a view of its own (2026-12-30).
pub const SAMPLE: usize = 5_000;
/// People of a rectangle sent at most in one answer.
///
/// NUDGE: 10,000 at about 52 bytes each is half a megabyte an answer (2026-12-30).
pub const MAX_IN_VIEW: usize = 10_000;
/// People asked for by id at most in one query, and households asked after.
pub const MAX_NAMED: usize = 256;

/// One person as they are drawn: what a snapshot's list tells of them, and nothing that borrows
/// from the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PersonRow {
    /// Their permanent id.
    pub id: u64,
    /// Where they are drawn, metres from the map's north-west corner.
    pub at: (f32, f32),
    /// Their activity, an index into the catalog's activities.
    pub activity: u16,
    /// The trip they are on and its revision; 0 for none.
    pub trip: u64,
    /// See `trip`.
    pub trip_rev: u32,
    /// Their sex.
    pub sex: wire::Sex,
    /// Their age, years.
    pub age_years: f32,
    /// Their household's id.
    pub household: u64,
    /// Whether they sleep.
    pub asleep: bool,
    /// The minute the block of their household-resolved day ends; 0 outside one.
    pub block_until_minute: i64,
}

/// Everybody living at one minute of one world, in the order of their ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeopleRows {
    /// The minute.
    pub minute: i64,
    /// The world's id, as `WorldInfo.world_id` has it.
    pub world_id: String,
    /// Everybody.
    pub rows: Vec<PersonRow>,
}

/// Where a person is drawn now, and the block of their day they are in, if their settlement is
/// lived by household (ADR-0032 §6): then where that block is done, else where they are. The one
/// rule of who stands where, for everything an observer is shown.
pub fn placed<'a>(sim: &'a Sim, p: &Person) -> ((f32, f32), Option<&'a DayBlock>) {
    let now = sim.now();
    let block = sim.people.day_block(p.id, now);
    let at = block.map_or_else(|| p.position_at(now.minutes() as f64), |b| b.at);
    (at, block)
}

impl PeopleRows {
    /// Walks everybody living once. In Accelerated mode nobody is shown on a trip: the next frame
    /// is a day on, so a walker is not to be carried along (ADR-0011 §6).
    pub fn of(sim: &Sim) -> PeopleRows {
        let now = sim.now();
        let trips = sim.mode() == crate::Mode::Detailed;
        let midnight = now.day_index() * MINUTES_PER_DAY;
        let mut rows = Vec::with_capacity(sim.people.living());
        rows.extend(sim.people.people.iter().map(|(_, p)| {
            let (at, block) = placed(sim, p);
            let trip = p.trip.as_ref().filter(|_| trips);
            PersonRow {
                id: p.id.get(),
                at,
                activity: block.map_or(p.act.def, |b| b.def),
                trip: trip.map_or(0, |t| t.id),
                trip_rev: trip.map_or(0, |t| t.rev),
                sex: sex(p.sex),
                age_years: p.age_years(now) as f32,
                household: p.household.get(),
                asleep: block.map_or(p.asleep, |b| b.asleep),
                block_until_minute: block.map_or(0, |b| midnight + i64::from(b.until)),
            }
        }));
        rows.sort_unstable_by_key(|r| r.id);
        PeopleRows {
            minute: now.minutes(),
            world_id: sim.meta().world_id_hex(),
            rows,
        }
    }

    /// The person of an id, while they live.
    fn row(&self, id: u64) -> Option<&PersonRow> {
        let i = self.rows.binary_search_by_key(&id, |r| r.id).ok()?;
        self.rows.get(i)
    }

    /// At most `most` of everybody, as [`sample`] draws them.
    pub fn sampled(&self, most: usize) -> Vec<&PersonRow> {
        sample(self.rows.iter().collect(), most)
    }

    /// How many of each of these households live, and their eldest (the lowest id among equals),
    /// in one pass over everybody however many are asked after. Nobody of one left out lives.
    fn homes(&self, asked: &[u64]) -> BTreeMap<u64, (u32, &PersonRow)> {
        let asked: BTreeSet<u64> = asked.iter().copied().collect();
        let mut homes = BTreeMap::new();
        if asked.is_empty() {
            return homes;
        }
        for r in self.rows.iter().filter(|r| asked.contains(&r.household)) {
            let (living, eldest) = homes.entry(r.household).or_insert((0, r));
            *living += 1;
            // In the order of ids, so an equal who comes later is not the eldest.
            if r.age_years > eldest.age_years {
                *eldest = r;
            }
        }
        homes
    }
}

/// At most `most` of the people given, who come in the order of their ids and are given back so.
/// Who is drawn depends on their ids alone, not on where they stand in the list, in the world or in
/// time: the same people stay drawn from one snapshot to the next, and among those of a rectangle
/// the ones drawn stay drawn while it moves, as far as others do not press them out.
fn sample(mut of: Vec<&PersonRow>, most: usize) -> Vec<&PersonRow> {
    if of.len() > most {
        if let Some(last) = most.checked_sub(1) {
            of.select_nth_unstable_by_key(last, |r| (mix64(r.id), r.id));
        }
        of.truncate(most);
        of.sort_unstable_by_key(|r| r.id);
    }
    of
}

/// The wire's list of the people given.
pub fn briefs<'a, 'r>(
    fbb: &mut FlatBufferBuilder<'a>,
    rows: impl IntoIterator<Item = &'r PersonRow>,
) -> WIPOffset<Vector<'a, ForwardsUOffset<wire::PersonBrief<'a>>>> {
    let briefs: Vec<_> = rows
        .into_iter()
        .map(|r| {
            wire::PersonBrief::create(
                fbb,
                &wire::PersonBriefArgs {
                    id: r.id,
                    pos: Some(&vec2(r.at)),
                    activity: r.activity,
                    trip: r.trip,
                    trip_rev: r.trip_rev,
                    sex: r.sex,
                    age_years: r.age_years,
                    household: r.household,
                    asleep: r.asleep,
                    block_until_minute: r.block_until_minute,
                },
            )
        })
        .collect();
    fbb.create_vector(&briefs)
}

/// A rectangle of the map, metres, its edges in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Its north-west corner.
    pub from: (f32, f32),
    /// Its south-east corner.
    pub to: (f32, f32),
}

impl Rect {
    /// Whether a point is in it. Nothing is in one with a corner that is not a number.
    pub fn holds(&self, (x, y): (f32, f32)) -> bool {
        self.from.0 <= x && x <= self.to.0 && self.from.1 <= y && y <= self.to.1
    }
}

/// Whom a viewer asks for (`GetPeople`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeopleQuery {
    /// Everybody in it; `None` asks for nobody by where they are.
    pub view: Option<Rect>,
    /// These people, wherever they are.
    pub ids: Vec<u64>,
    /// These households are asked after.
    pub households: Vec<u64>,
    /// Most people of the rectangle to send: 0, or more than [`MAX_IN_VIEW`], is that many.
    pub limit: u32,
}

/// The `Response` to a `GetPeople`, from the rows of a snapshot of the world of `epoch`.
pub fn people_in_view(
    of: &PeopleRows,
    epoch: u32,
    query: &PeopleQuery,
) -> Result<Vec<u8>, QueryError> {
    for (what, asked) in [("people", &query.ids), ("households", &query.households)] {
        if asked.len() > MAX_NAMED {
            return Err(QueryError(format!(
                "{} {what} asked for by id; {MAX_NAMED} at most",
                asked.len()
            )));
        }
    }
    let most = match query.limit as usize {
        0 => MAX_IN_VIEW,
        n => n.min(MAX_IN_VIEW),
    };
    let there: Vec<&PersonRow> = query.view.map_or_else(Vec::new, |view| {
        of.rows.iter().filter(|r| view.holds(r.at)).collect()
    });
    let in_view = there.len();
    let mut told = sample(there, most);
    // Those asked for by id come too, whether or not the sample drew them.
    told.extend(query.ids.iter().filter_map(|&id| of.row(id)));
    told.sort_unstable_by_key(|r| r.id);
    told.dedup_by_key(|r| r.id);
    let shown = query
        .view
        .map_or(0, |view| told.iter().filter(|r| view.holds(r.at)).count());

    let mut fbb = FlatBufferBuilder::new();
    let known = of.homes(&query.households);
    let homes: Vec<_> = query
        .households
        .iter()
        .map(|&household| {
            let (living, eldest) = known.get(&household).map_or((0, 0), |&(n, e)| (n, e.id));
            let args = wire::HomeBriefArgs {
                household,
                living,
                eldest,
            };
            wire::HomeBrief::create(&mut fbb, &args)
        })
        .collect();
    let homes = fbb.create_vector(&homes);
    let world_id = fbb.create_string(&of.world_id);
    let people = briefs(&mut fbb, told);
    let answer = wire::PeopleInView::create(
        &mut fbb,
        &wire::PeopleInViewArgs {
            people: Some(people),
            in_view: in_view as u32,
            shown: shown as u32,
            living: of.rows.len() as u32,
            minute: of.minute,
            epoch,
            world_id: Some(world_id),
            homes: Some(homes),
        },
    );
    Ok(response(fbb, wire::ResponseBody::PeopleInView, answer))
}

#[cfg(test)]
mod tests {
    use civ_schema::flatbuffers;

    use super::*;

    /// `n` people on a grid 100 wide, a metre apart, in households of four, the first of each the
    /// eldest.
    fn crowd(n: u64) -> PeopleRows {
        let row = |i: u64| PersonRow {
            id: 10 + i,
            at: ((i % 100) as f32, (i / 100) as f32),
            activity: 1,
            trip: 0,
            trip_rev: 0,
            sex: wire::Sex::Female,
            age_years: 40.0 - (i % 4) as f32,
            household: 1_000_000 + i / 4,
            asleep: false,
            block_until_minute: 0,
        };
        PeopleRows {
            minute: 77,
            world_id: "ab".to_owned(),
            rows: (0..n).map(row).collect(),
        }
    }

    const WHOLE: Rect = Rect {
        from: (0.0, 0.0),
        to: (1e6, 1e6),
    };

    /// What an answer tells: the ids, in view, shown, living.
    fn told(of: &PeopleRows, query: &PeopleQuery) -> (Vec<u64>, u32, u32, u32) {
        let bytes = people_in_view(of, 3, query).expect("answers");
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let a = response.body_as_people_in_view().expect("people");
        assert_eq!(
            (a.minute(), a.epoch(), a.world_id()),
            (77, 3, Some("ab")),
            "the minute and the world the rows are of"
        );
        let ids = a.people().iter().flatten().map(|p| p.id()).collect();
        (ids, a.in_view(), a.shown(), a.living())
    }

    fn view(view: Rect, ids: &[u64], limit: u32) -> PeopleQuery {
        PeopleQuery {
            view: Some(view),
            ids: ids.to_vec(),
            households: Vec::new(),
            limit,
        }
    }

    #[test]
    fn a_rectangle_holds_its_edges_and_nobody_beyond() {
        let of = crowd(1_000);
        let rect = Rect {
            from: (2.0, 1.0),
            to: (4.0, 2.0),
        };
        let expected = vec![112, 113, 114, 212, 213, 214];
        assert_eq!(told(&of, &view(rect, &[], 0)), (expected, 6, 6, 1_000));
        let odd = Rect {
            from: (f32::NAN, 0.0),
            to: (4.0, 2.0),
        };
        assert_eq!(told(&of, &view(odd, &[], 0)), (vec![], 0, 0, 1_000));
    }

    #[test]
    fn above_the_most_a_sample_is_sent_with_the_true_count() {
        let of = crowd(12_345);
        let (ids, in_view, shown, living) = told(&of, &view(WHOLE, &[], 0));
        assert_eq!(ids.len(), MAX_IN_VIEW);
        assert_eq!((in_view, shown, living), (12_345, 10_000, 12_345));
        assert!(ids.is_sorted_by(|a, b| a < b), "in the order of their ids");
        // A limit above the most is the most.
        assert_eq!(told(&of, &view(WHOLE, &[], u32::MAX)).0, ids);
        // Drawn without regard to order: about a tenth of a small sample is of each tenth of them.
        let few = told(&of, &view(WHOLE, &[], 1_000)).0;
        assert_eq!(few.len(), 1_000);
        for tenth in 0..10 {
            let low = 10 + tenth * 1_235;
            let n = few
                .iter()
                .filter(|&&i| (low..low + 1_235).contains(&i))
                .count();
            assert!((60..=140).contains(&n), "{n} of tenth {tenth}");
        }
        // A smaller sample is part of a larger one, so people do not flicker as the view grows.
        assert!(few.iter().all(|i| ids.binary_search(i).is_ok()));
    }

    #[test]
    fn who_is_drawn_does_not_move_with_the_people_or_the_minute() {
        let of = crowd(6_000);
        let ids = |of: &PeopleRows| -> Vec<u64> {
            let drawn = of.sampled(SAMPLE);
            drawn.iter().map(|r| r.id).collect()
        };
        let drawn = ids(&of);
        assert_eq!(drawn.len(), SAMPLE);
        let mut later = of.clone();
        later.minute += 600;
        for r in &mut later.rows {
            r.at = (r.at.1 + 5.0, r.at.0);
        }
        assert_eq!(ids(&later), drawn);
        // Somebody dies: everybody else drawn stays drawn, and one more comes in their place.
        later.rows.retain(|r| r.id != drawn[0]);
        let after = ids(&later);
        assert_eq!(after.len(), SAMPLE);
        assert!(drawn[1..].iter().all(|i| after.binary_search(i).is_ok()));
        // Few enough, and nobody is left out.
        assert_eq!(crowd(SAMPLE as u64).sampled(SAMPLE).len(), SAMPLE);
        assert!(of.sampled(0).is_empty());
    }

    #[test]
    fn the_named_come_wherever_they_are_once_and_only_while_they_live() {
        let of = crowd(1_000);
        let rect = Rect {
            from: (0.0, 0.0),
            to: (1.0, 0.0),
        };
        let (ids, in_view, shown, _) = told(&of, &view(rect, &[900, 11, 900, 5, 99_999], 0));
        assert_eq!(ids, vec![10, 11, 900]);
        assert_eq!(
            (in_view, shown),
            (2, 2),
            "the one far off is not counted in it"
        );
        // Somebody in the rectangle whom the sample left out comes when named.
        let one = told(&of, &view(WHOLE, &[], 1)).0;
        let other = if one[0] == 10 { 11 } else { 10 };
        let (both, in_view, shown, _) = told(&of, &view(WHOLE, &[other], 1));
        assert_eq!(both.len(), 2);
        assert!(both.contains(&other) && both.contains(&one[0]));
        assert_eq!((in_view, shown), (1_000, 2));
        // Without a rectangle, the named alone.
        let named = PeopleQuery {
            ids: vec![42],
            ..PeopleQuery::default()
        };
        assert_eq!(told(&of, &named), (vec![42], 0, 0, 1_000));
    }

    #[test]
    fn too_many_named_are_refused_with_the_number_allowed() {
        let of = crowd(10);
        let many: Vec<u64> = (0..=MAX_NAMED as u64).collect();
        for query in [
            PeopleQuery {
                ids: many.clone(),
                ..PeopleQuery::default()
            },
            PeopleQuery {
                households: many.clone(),
                ..PeopleQuery::default()
            },
        ] {
            let refused = people_in_view(&of, 0, &query).expect_err("too many");
            assert!(refused.0.contains("256 at most"), "{refused}");
        }
    }

    #[test]
    fn a_household_asked_after_is_told_with_its_living_and_its_eldest() {
        let mut of = crowd(8);
        // Two as old as each other: the lower id is named.
        of.rows[1].age_years = 60.0;
        of.rows[2].age_years = 60.0;
        let query = PeopleQuery {
            households: vec![1_000_001, 1_000_000, 7],
            ..PeopleQuery::default()
        };
        let bytes = people_in_view(&of, 0, &query).expect("answers");
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let answer = response.body_as_people_in_view().expect("people");
        let homes: Vec<_> = answer
            .homes()
            .iter()
            .flatten()
            .map(|h| (h.household(), h.living(), h.eldest()))
            .collect();
        assert_eq!(
            homes,
            vec![(1_000_001, 4, 14), (1_000_000, 4, 11), (7, 0, 0)]
        );
    }
}
