//! Ferrying one's own across (the ferry brief §7, stage 2; ADR-0029 §5): a household's own made
//! boat, drawn up at a bank, carries its own members across the river and back. Nobody else's.
//!
//! - **The crossing** (§7.1): from the bank `A` where the boat lies to its far bank `B` (a
//!   function of the map, [`civ_land::boating::RiverGraph::far_bank`]), open while the hull
//!   floats at both, can be brought back up along the banks, neither bank is flooded, and it is
//!   light; its seconds are boarding, the channel at paddling speed and the drift paddled back.
//! - **Routing** (§7.2): the crossing is never in the walking search. A household with a made
//!   boat at a bank its field reaches, the crossing open, has a second field walked out from `B`,
//!   offset by the walk to `A` and the crossing ([`HomeField`] composed, derived, never saved).
//!   Its gathering, digging and picking read it; an option it chooses whose walks reach the far
//!   side is laid as legs at choosing: walk to `A`, [`Step::Cross`] to `B`, walk on, and back the
//!   same way, ending at `A` so the boat ends where it began.
//! - **The hold** (§7.5, `boating.rs`): the member who chooses such a plan holds the boat from
//!   then; nobody else plans with it meanwhile.

use super::*;
use crate::ledger::{self, Channel, Heard};
use crate::person::AcrossCause;
use crate::ties::Act;
use crate::traffic;
use civ_land::boats::Boat;

/// A crossing a household's boat could make now (the ferry brief §7.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ferry {
    /// The boat, by id.
    pub boat: PermanentId,
    /// The bank it lies at, `A`, and its far bank, `B`.
    pub near: u32,
    pub far: u32,
    /// Seconds a crossing takes, either way.
    pub seconds: f64,
}

/// A household's field with its boat (the ferry brief §7.2): derived, never saved, kept while
/// what it was composed from stands.
#[derive(Debug)]
pub(super) struct BoatField {
    /// What it was composed from: the home field's key, cell and walking revision, the day,
    /// and the crossing.
    key: (PermanentId, usize, u64, i64),
    pub ferry: Ferry,
    /// The field walked out from the far bank, not offset.
    pub far: TravelField,
    /// Seconds from the home field's origin to the far bank: the walk to `A` and the crossing.
    pub offset_s: f32,
    /// The home field and the far one composed.
    pub home: HomeField,
}

/// What [`Population::boat_field_for_tests`] gives: the crossing's near and far banks, its
/// seconds, whether another holds the boat, and the composed seconds to each cell asked.
pub type BoatFieldForTests = (u32, u32, f64, bool, Vec<Option<f32>>);

/// Which side of the water a place is on, for a plan by the household's boat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Near,
    Far,
}

impl Population {
    /// Whether it is light now: no crossing is begun between dusk and dawn, either way (the
    /// ferry brief §7.1, question 5).
    pub(super) fn light_now(ctx: &Ctx) -> bool {
        let sun = needs::daylight(
            ctx.params.latitude_deg,
            civ_land::day_of_year(ctx.now.day_index()),
        );
        (sun.0..sun.1).contains(&ctx.now.minute_of_day())
    }

    /// The minutes of light left today; 0 in the dark.
    fn light_left_min(ctx: &Ctx) -> f64 {
        let sun = needs::daylight(
            ctx.params.latitude_deg,
            civ_land::day_of_year(ctx.now.day_index()),
        );
        (sun.1 - ctx.now.minute_of_day()).max(0) as f64
    }

    /// The crossing boat `b` would make from bank `near` today by water and flood (the ferry
    /// brief §7.1, conditions 1 to 3, the same both ways): its far bank and seconds. None where
    /// the bank has no far bank, the hull would not float at either bank or could not be brought
    /// back up, or either bank is flooded.
    pub(super) fn crossing_today(ctx: &Ctx, b: &Boat, near: u32) -> Option<(u32, f64)> {
        let def = ctx.catalog.vehicles.get(usize::from(b.vehicle))?;
        if def.mode != crate::params::VehicleMode::Boat {
            return None;
        }
        let hull = def.hull();
        let rivers = &ctx.land.rivers;
        let (far, reach) = rivers.far_bank(ctx.map, near)?;
        let (hyd, q) = (&ctx.land.floodplain.reaches, &ctx.land.reach_discharges);
        let floats = |c: u32| rivers.floats(ctx.map, c, hyd, q, hull);
        if !floats(near) || !floats(far) {
            return None;
        }
        if !ctx.nav.walkable(near as usize) || !ctx.nav.walkable(far as usize) {
            return None;
        }
        let rh = hyd.get(reach as usize)?;
        let today = f64::from(*q.get(reach as usize)?);
        let seconds =
            civ_land::boating::crossing_seconds(rh, today, hull, rh.width_m, def.board_min * 60.0)?;
        Some((far, seconds))
    }

    /// The pair a crossing from bank `from` to bank `to` makes, as `(A, B)` with `B` the far bank
    /// of `A`: either way. None where neither is the other's far bank.
    fn crossing_pair(ctx: &Ctx, from: u32, to: u32) -> Option<(u32, u32)> {
        let rivers = &ctx.land.rivers;
        if rivers.far_bank(ctx.map, from).is_some_and(|(b, _)| b == to) {
            Some((from, to))
        } else if rivers.far_bank(ctx.map, to).is_some_and(|(b, _)| b == from) {
            Some((to, from))
        } else {
            None
        }
    }

    /// Whether `who`, of `household`, may take the household's boat across: of an age to paddle
    /// (the content's work on a boat's own), and light enough with what they carry in hand for
    /// its payload (the ferry brief §7.4.1: the paddler is aboard every crossing). A child never
    /// holds a boat.
    fn may_cross(&self, ctx: &Ctx, who: PermanentId, payload_kg: f64) -> bool {
        let Some(p) = self.person(who) else {
            return false;
        };
        let Some(age) = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Boat)
            .map(|a| a.min_age_years)
        else {
            return false;
        };
        let years = p.age_years(ctx.now);
        if years < age {
            return false;
        }
        let body = needs::mass_kg(&ctx.params.energy, p.sex, years);
        body + ctx.params.household.carry_kg <= payload_kg
    }

    /// Household `hh`'s field with its boat, for `me` (the ferry brief §7.2, question 14): of
    /// its made boats, the first at a bank its home field (`field_key`) reaches whose crossing
    /// is open now, while it is light and `me` may take it across; and whether another of the
    /// household holds it (§7.5: then what would cross by it is left out, with that reason). The
    /// field is composed when first needed and kept while the home field, the day and the
    /// crossing stand; the hold and the light are applied here, not in its key. None without
    /// one; then the household plans from its home field alone, as before.
    pub(super) fn boat_field(
        &mut self,
        ctx: &Ctx,
        hh: &Household,
        field_key: PermanentId,
        me: PermanentId,
    ) -> Option<(PermanentId, bool)> {
        if !Self::light_now(ctx) {
            return None;
        }
        let boats = &ctx.land.boats;
        let home = self.homes.get(&field_key)?;
        let (boat, near, to_near_s, far, seconds) = boats.made_of(hh.id).find_map(|b| {
            let payload = ctx.catalog.vehicles.get(usize::from(b.vehicle))?.payload_kg;
            if !self.may_cross(ctx, me, payload) {
                return None;
            }
            let to_near_s = home.reach.seconds_to(b.at as usize)?;
            let (far, seconds) = Self::crossing_today(ctx, b, b.at)?;
            Some((b.id, b.at, to_near_s, far, seconds))
        })?;
        let ferry = Ferry {
            boat,
            near,
            far,
            seconds,
        };
        let held = boats.held_by_another(boat, Some(me));
        let key = (field_key, home.cell, home.rev, home.day);
        if self
            .boat_fields
            .get(&boat)
            .is_some_and(|f| f.key == key && f.ferry == ferry)
        {
            return Some((boat, held));
        }
        let reach_s = Self::field_reach_seconds(ctx.catalog);
        let wear = &ctx.land.wear;
        let far_field = ctx
            .nav
            .travel_field(&ctx.map.elevation, far as usize, reach_s, &|c| {
                wear.factor(c)
            });
        let offset_s = to_near_s + seconds as f32;
        let reach = home.reach.composed(&far_field, offset_s);
        let composed = HomeField {
            cell: home.cell,
            day: home.day,
            rev: home.rev,
            water: home.water,
            banks: home.banks.clone(),
            springs: home.springs.clone(),
            places: Self::places_in(&self.places, &reach),
            reach,
            candidates: std::sync::OnceLock::new(),
        };
        self.boat_fields.insert(
            boat,
            BoatField {
                key,
                ferry,
                far: far_field,
                offset_s,
                home: composed,
            },
        );
        Some((boat, held))
    }

    /// The side of the water cell `cell` is on for a plan by the boat field `f` from home field
    /// `home`: the far side where the way by the boat is the quicker.
    fn side_of(home: &HomeField, f: &BoatField, cell: usize) -> Side {
        let near = home.reach.seconds_to(cell).unwrap_or(f32::INFINITY);
        let across = f
            .far
            .seconds_to(cell)
            .map_or(f32::INFINITY, |s| s + f.offset_s);
        if across < near { Side::Far } else { Side::Near }
    }

    /// The steps of a plan begun at `pos` laid by the household's boat (the ferry brief §7.2):
    /// each walk that crosses the water goes to `A`, crosses, and walks on, and a plan left on
    /// the far side comes back across, so it ends where the boat began. With the minutes the
    /// plan takes, roughly (its work and handling, and each crossing's legs at the field's
    /// times). None for a plan that does not cross, or that mixes a crossing with another trip
    /// by water, wheels or rail.
    pub(super) fn ferried_steps(
        &self,
        ctx: &Ctx,
        (field_key, boat): (PermanentId, PermanentId),
        pos: (f32, f32),
        steps: &[Step],
    ) -> Option<(Vec<Step>, f64)> {
        let home = self.homes.get(&field_key)?;
        let f = self.boat_fields.get(&boat)?;
        let (near_at, far_at) = (
            ctx.land.rivers.centre(f.ferry.near),
            ctx.land.rivers.centre(f.ferry.far),
        );
        let cell = |p: (f32, f32)| cell_of(ctx.map, p);
        let mut side = Self::side_of(home, f, cell(pos));
        let mut at = pos;
        let mut out = Vec::with_capacity(steps.len() + 4);
        let mut crossed = false;
        let mut minutes = 0.0f64;
        let leg_min = |at: (f32, f32)| {
            let c = cell(at);
            f64::from(f.far.seconds_to(c).map_or(f.offset_s, |s| s + f.offset_s)) / 60.0
        };
        for &s in steps {
            match s {
                Step::Walk { to } => {
                    let there = Self::side_of(home, f, cell(to));
                    match (side, there) {
                        (Side::Near, Side::Far) => {
                            out.extend([
                                Step::Walk { to: near_at },
                                Step::Cross { to: f.ferry.far },
                                Step::Walk { to },
                            ]);
                            minutes += leg_min(to);
                            crossed = true;
                        }
                        (Side::Far, Side::Near) => {
                            out.extend([
                                Step::Walk { to: far_at },
                                Step::Cross { to: f.ferry.near },
                                Step::Walk { to },
                            ]);
                            minutes += leg_min(at);
                            crossed = true;
                        }
                        _ => out.push(s),
                    }
                    side = there;
                    at = to;
                }
                // Another trip by water, wheels or rail: not laid by the boat.
                Step::Paddle { .. }
                | Step::Haul { .. }
                | Step::Ride { .. }
                | Step::Cross { .. } => {
                    return None;
                }
                Step::Work { minutes: m } | Step::Wait { minutes: m } => {
                    minutes += f64::from(m);
                    out.push(s);
                }
                Step::Handle { minutes: m, .. } => {
                    minutes += f64::from(m);
                    out.push(s);
                }
                Step::Deposit => out.push(s),
            }
        }
        if side == Side::Far {
            out.extend([Step::Walk { to: far_at }, Step::Cross { to: f.ferry.near }]);
            minutes += f64::from(f.offset_s) / 60.0;
        }
        crossed.then_some((out, minutes))
    }

    /// Lays the options a decision by `h` weighed from its household's field with its boat
    /// (`boat`) as crossings (the ferry brief §7.2, §7.6.1): each option whose plan crosses gets
    /// its legs, and is left out where another of the household holds the boat (`held`, §7.5,
    /// counted) or where it would not be back across by dusk.
    pub(super) fn lay_crossings(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        (field_key, boat, held): (PermanentId, PermanentId, bool),
        cands: &mut Vec<decide::Candidate>,
        excluded: &mut Vec<(u16, Reason)>,
    ) {
        let Some(pos) = self.people.get(h).map(|p| p.pos) else {
            return;
        };
        let light = Self::light_left_min(ctx);
        let mut dropped = 0;
        let mut i = 0;
        while i < cands.len() {
            match self.ferried_steps(ctx, (field_key, boat), pos, &cands[i].steps) {
                Some(_) if held => {
                    let def = cands.remove(i).scored.def;
                    excluded.push((def, Reason::BoatOut));
                    dropped += 1;
                }
                Some((steps, minutes)) if minutes <= light => {
                    cands[i].steps = steps;
                    i += 1;
                }
                Some(_) => {
                    let def = cands.remove(i).scored.def;
                    excluded.push((def, Reason::NotInDark));
                }
                None => i += 1,
            }
        }
        if dropped > 0 {
            self.count_ferry(ctx, h, |y| y.held_dropped += dropped);
        }
    }

    /// The field with its boat of `who`'s household, as their decision would read it now: the
    /// crossing's banks and seconds, whether another holds the boat, and the composed seconds to
    /// each of `cells`; for tests.
    #[doc(hidden)]
    pub fn boat_field_for_tests(
        &mut self,
        ctx: &Ctx,
        who: PermanentId,
        cells: &[u32],
    ) -> Option<BoatFieldForTests> {
        let household = self.person(who)?.household;
        let hh = self.household_mut(household)?.copy_without_flows();
        let (field_key, _) = self.walking_field_of(ctx, (hh.id, hh.settlement, hh.home));
        let (boat, held) = self.boat_field(ctx, &hh, field_key, who)?;
        let f = self.boat_fields.get(&boat)?;
        let times = cells
            .iter()
            .map(|&c| f.home.reach.seconds_to(c as usize))
            .collect();
        Some((f.ferry.near, f.ferry.far, f.ferry.seconds, held, times))
    }

    /// `who` takes up a plan to walk to `at`, work `work_min` minutes there and walk home, laid by
    /// their household's boat as a choice of it would be (holding the boat from now), and sets
    /// off: the steps laid, or None where the plan would not cross, the boat is held by another
    /// or it would not be back by dusk; for tests.
    #[doc(hidden)]
    pub fn cross_plan_for_tests(
        &mut self,
        ctx: &mut Ctx,
        who: PermanentId,
        at: (f32, f32),
        work_min: u32,
    ) -> Option<Vec<Step>> {
        let &h = self.index.get(&who)?;
        let household = self.person(who)?.household;
        let hh = self.household_mut(household)?.copy_without_flows();
        let (field_key, _) = self.walking_field_of(ctx, (hh.id, hh.settlement, hh.home));
        let (boat, held) = self.boat_field(ctx, &hh, field_key, who)?;
        if held {
            return None;
        }
        let pos = self.people.get(h)?.pos;
        let plan = [
            Step::Walk { to: at },
            Step::Work { minutes: work_min },
            Step::Walk { to: hh.home },
        ];
        let (steps, minutes) = self.ferried_steps(ctx, (field_key, boat), pos, &plan)?;
        if minutes > Self::light_left_min(ctx) {
            return None;
        }
        let now = ctx.now;
        let p = self.people.get_mut(h)?;
        p.act = Activity {
            def: p.act.def,
            target: Target::None,
            steps: steps.clone(),
            step: 0,
            started: now,
            step_started: now,
            step_ends: now,
            version: p.act.version.wrapping_add(1),
            agreed: None,
        };
        p.trip = None;
        self.take_boat_hold(ctx, h);
        self.run_steps(ctx, h, 0);
        Some(steps)
    }

    /// Sets out across the river in the boat `h` holds from the bank they stand at to its far
    /// bank `to` ([`Step::Cross`], the ferry brief §7.1): false where they hold no made boat
    /// drawn up here, `to` is not the far bank of here (or here of `to`), it is dark, or the
    /// crossing is closed today. That is a hard failure: they decide again where they stand
    /// (§7.2, §7.3), and it is counted.
    pub(super) fn start_cross(&mut self, ctx: &mut Ctx, h: Handle<Person>, to: u32) -> bool {
        let (now, params) = (ctx.now, ctx.params);
        let Some(p) = self.people.get(h) else {
            return false;
        };
        let (pos, who) = (p.pos, p.id);
        let from = cell_of(ctx.map, pos) as u32;
        let seconds = self
            .paddled_boat(ctx, who, from)
            .and_then(|i| ctx.land.boats.list.get(i))
            .filter(|_| Self::light_now(ctx))
            .and_then(|b| {
                let (near, far) = Self::crossing_pair(ctx, from, to)?;
                let (f, seconds) = Self::crossing_today(ctx, b, near)?;
                (f == far).then_some(seconds)
            });
        let Some(seconds) = seconds else {
            self.count_ferry(ctx, h, |y| y.no_boat += 1);
            return false;
        };
        let minutes = (seconds / 60.0) as f32;
        let Some(p) = self.people.get_mut(h) else {
            return false;
        };
        self.next_trip += 1;
        let trip = Trip {
            id: self.next_trip,
            rev: 0,
            depart: now,
            points: vec![pos, ctx.land.rivers.centre(to)],
            minutes: vec![0.0, minutes],
            ahead: None,
            afloat: true,
        };
        settle(p, now, params);
        p.burn_kcal_min = burn_rate(p, now, params, params.energy.walk_par);
        p.asleep = false;
        p.company = 0.0;
        p.trip = Some(trip);
        p.act.step_started = now;
        let duration = f64::from(minutes).ceil().max(1.0);
        p.act.step_ends = now.plus_minutes(duration as i64);
        let (id, version, ends) = (p.id, p.act.version, p.act.step_ends);
        ctx.schedule_step(ends, id, version);
        self.count_trip(ctx, h, crate::travel::Mode::Boat, duration as f32);
        self.count_ferry(ctx, h, |y| y.crossings += 1);
        true
    }

    /// A crossing could not be begun: the rest of the plan is dropped, and `h` decides again
    /// where they stand (the ferry brief §7.2's hard failure).
    pub(super) fn cannot_cross(&mut self, h: Handle<Person>) {
        if let Some(p) = self.people.get_mut(h) {
            let at = usize::from(p.act.step);
            p.act.steps.truncate(at);
        }
    }

    /// Counts a ferry measure for `h`'s settlement's year (the ferry brief §7.12).
    pub(super) fn count_ferry(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        f: impl FnOnce(&mut crate::travel::FerryYear),
    ) {
        let Some(p) = self.people.get(h) else {
            return;
        };
        let Some(settlement) = self.household(p.household).and_then(|x| x.settlement) else {
            return;
        };
        let year = ctx.now.date().year;
        f(&mut self
            .travel
            .years
            .entry((year, settlement))
            .or_default()
            .ferry);
    }

    /// What is wrong with the crossings people are on or plan, for the checks a save is loaded
    /// against (the ferry brief §7.8): a crossing whose bank is not the far bank of where it
    /// begins, or the other way, or whose traveller afloat on it holds no boat that lies where
    /// the trip began.
    pub fn crossing_problems(&self, map: &WorldMap, land: &civ_land::Land) -> Vec<String> {
        let mut out = Vec::new();
        let rivers = &land.rivers;
        for (_, p) in self.people.iter() {
            let mut at = p.pos;
            for (i, s) in p.act.steps.iter().enumerate().skip(usize::from(p.act.step)) {
                let current = i == usize::from(p.act.step);
                let start = match (current, p.trip.as_ref()) {
                    (true, Some(t)) => t.points.first().copied().unwrap_or(at),
                    _ => at,
                };
                match *s {
                    Step::Walk { to } | Step::Haul { to } => at = to,
                    Step::Ride { to } => at = cell_centre(map, to as usize),
                    Step::Paddle { to } => at = rivers.centre(to),
                    Step::Cross { to } => {
                        let from = cell_of(map, start) as u32;
                        let paired = rivers.far_bank(map, from).is_some_and(|(b, _)| b == to)
                            || rivers.far_bank(map, to).is_some_and(|(b, _)| b == from);
                        if !paired {
                            out.push(format!(
                                "{} crosses from cell {from} to {to}, which is not its far bank",
                                p.id
                            ));
                        }
                        if current
                            && p.trip.as_ref().is_some_and(|t| t.afloat)
                            && land
                                .boats
                                .held_by(p.id)
                                .and_then(|b| land.boats.list.get(b))
                                .is_none_or(|b| b.at != from)
                        {
                            out.push(format!(
                                "{} is afloat crossing in no boat they hold at {from}",
                                p.id
                            ));
                        }
                        at = rivers.centre(to);
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// Whether a boat lying at bank `at`, to be drawn up at `back`, lies across the water from
    /// it: the two a crossing's banks (the ferry brief §7.3).
    pub(super) fn lies_across(ctx: &Ctx, at: u32, back: u32) -> bool {
        at != back && Self::crossing_pair(ctx, at, back).is_some()
    }

    /// Why boat `b` cannot take `who`, who may cross in it or not (`may`), from bank `from` to
    /// bank `to` now; None while the crossing is open (the ferry brief §7.6.3).
    fn closed_cause(ctx: &Ctx, b: &Boat, (from, to): (u32, u32), may: bool) -> Option<AcrossCause> {
        if !Self::light_now(ctx) {
            return Some(AcrossCause::Night);
        }
        let open = Self::crossing_pair(ctx, from, to).is_some_and(|(near, far)| {
            Self::crossing_today(ctx, b, near).is_some_and(|(f, _)| f == far)
        });
        if open && may {
            None
        } else if !ctx.nav.walkable(from as usize) || !ctx.nav.walkable(to as usize) {
            Some(AcrossCause::Flood)
        } else {
            Some(AcrossCause::Water)
        }
    }

    /// `who` stands across the water from home with their household's boat (the ferry brief
    /// §7.2, "a person across", §7.6.2): they hold it, it lies drawn up at the far bank of the
    /// bank it is to be drawn up at, and they are not afloat. With why it cannot take them home
    /// now, if it cannot.
    pub(super) fn with_boat_across(&self, ctx: &Ctx, who: PermanentId) -> Option<WithBoat> {
        let boats = &ctx.land.boats;
        let b = boats.list.get(boats.held_by(who)?)?;
        let back = boats.hold(b.id)?.back;
        let p = self.person(who)?;
        if p.trip.as_ref().is_some_and(|t| t.afloat) || !Self::lies_across(ctx, b.at, back) {
            return None;
        }
        let payload = ctx
            .catalog
            .vehicles
            .get(usize::from(b.vehicle))
            .map_or(0.0, |v| v.payload_kg);
        let may = self.may_cross(ctx, who, payload);
        Some(WithBoat {
            boat: b.id,
            at: b.at,
            back,
            closed: Self::closed_cause(ctx, b, (b.at, back), may),
        })
    }

    /// The field of `who`, across the water from home, walked out from the cell they stand on
    /// (the ferry brief §7.2, "a person across"): kept while the cell, the day and the route
    /// revision stand; derived, never saved.
    pub(super) fn across_field(
        &mut self,
        ctx: &Ctx,
        who: PermanentId,
        pos: (f32, f32),
    ) -> &TravelField {
        let cell = cell_of(ctx.map, pos);
        let key = (
            cell,
            ctx.land.route_revision(ctx.nav.travel_revision()),
            ctx.now.day_index(),
        );
        if self.across_fields.get(&who).is_none_or(|f| f.key != key) {
            let reach = Self::field_reach_seconds(ctx.catalog);
            let wear = &ctx.land.wear;
            let field = ctx
                .nav
                .travel_field(&ctx.map.elevation, cell, reach, &|c| wear.factor(c));
            self.across_fields.insert(who, AcrossField { key, field });
        }
        &self.across_fields[&who].field
    }

    /// The field `who`, stranded across the water at `pos`, plans gathering from (the ferry brief
    /// §7.7.2, "work across"): their field there, with the places in it, the home field
    /// (`field_key`) lending its day and revision; derived, never saved.
    pub(super) fn stranded_field(
        &mut self,
        ctx: &Ctx,
        who: PermanentId,
        pos: (f32, f32),
        field_key: PermanentId,
    ) -> Option<HomeField> {
        let reach = self.across_field(ctx, who, pos).clone();
        let home = self.homes.get(&field_key)?;
        Some(HomeField {
            cell: cell_of(ctx.map, pos),
            day: home.day,
            rev: home.rev,
            water: None,
            banks: Vec::new(),
            springs: Vec::new(),
            places: Self::places_in(&self.places, &reach),
            reach,
            candidates: std::sync::OnceLock::new(),
        })
    }

    /// Whom `who`, stranded across the water, would ask for a meal (the ferry brief §7.7.2): of
    /// the households their household `hh` knows (close kin's, those of the settlements it
    /// knows, its own settlement's) whose homes their field across reaches, the one whose walk
    /// costs least against how well it is regarded, leaving out any they chose to ask within the
    /// last day, by their own receipts. What it could spare is its own to know, so the food is
    /// what they would ask. Their field across is brought up to date by the caller.
    pub(super) fn giver_across(
        &self,
        ctx: &Ctx,
        who: PermanentId,
        hh: &Household,
    ) -> Option<GiverOption> {
        let p = self.person(who)?;
        let field = &self.across_fields.get(&who)?.field;
        let day_ago = ctx.now.plus_minutes(-MINUTES_PER_DAY);
        let asked: Vec<PermanentId> = p
            .receipts
            .iter()
            .filter(|r| {
                r.at > day_ago
                    && ctx
                        .catalog
                        .activities
                        .get(usize::from(r.chosen.def))
                        .is_some_and(|a| a.behavior == Behavior::Ask)
            })
            .filter_map(|r| match r.chosen.target {
                Target::Household(h) => Some(h),
                _ => None,
            })
            .collect();
        let kin = self.kin_households(hh);
        let known = |x: &Household| {
            kin.binary_search(&x.id).is_ok()
                || x.settlement
                    .is_some_and(|s| hh.settlement == Some(s) || self.known_places.knows(hh.id, s))
        };
        let kcal = meal_kcal(p, ctx.now, ctx.params);
        self.households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.id != hh.id && !x.members.is_empty() && !asked.contains(&x.id))
            .filter(|x| known(x))
            .filter_map(|x| {
                let secs = field.seconds_to(cell_of(ctx.map, x.home))?;
                let g = GiverOption {
                    household: x.id,
                    walk_min: f64::from(secs) / 60.0,
                    at: x.home,
                    kcal,
                    fuel_kg: 0.0,
                };
                Some((self.asking_cost(ctx, hh, &g), g))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.household.cmp(&b.1.household)))
            .map(|(_, g)| g)
    }

    /// Household `giver` answers `h`, stranded across the water, who asked a meal at its door
    /// (the ferry brief §7.7.2): it refuses one its members believe took from it or from those
    /// they regard, and otherwise gives up to a meal of what it can spare beyond its own reserve
    /// ([`Self::spare_food_of`]), never seed, of what needs no fire, eaten there. Its books say
    /// given and those of the asker's household received and eaten; that household's stores are
    /// not touched. The tie is written as for any gift asked for.
    pub(super) fn fed_at_door(&mut self, ctx: &Ctx, giver: PermanentId, h: Handle<Person>) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some((asker, to, pos, want)) = self
            .people
            .get(h)
            .map(|p| (p.id, p.household, p.pos, meal_kcal(p, now, params)))
        else {
            return;
        };
        // It may have moved house since they set off: nobody is at the door.
        let Some(g) = self.household(giver).filter(|x| {
            x.id != to && (x.home.0 - pos.0).abs() < 1.0 && (x.home.1 - pos.1).abs() < 1.0
        }) else {
            return;
        };
        if self.refuses(ctx, giver, asker) {
            self.order.refusals += 1;
            return;
        }
        let spare = self.spare_food_of(ctx, g).min(want);
        if spare <= 0.0 {
            return;
        }
        let Some(g) = self.household_mut(giver) else {
            return;
        };
        let members = g.members.len().max(1);
        g.settle_stores(now, goods, &home_hearth(params, members));
        g.stores.resize(goods.len(), 0.0);
        // No fuel among it, so nothing is cooked.
        let offered: Vec<f64> = g
            .stores
            .iter()
            .zip(goods)
            .map(|(&kg, good)| {
                if good.edible() && !good.cooked() && !good.kept_back() {
                    kg.max(0.0)
                } else {
                    0.0
                }
            })
            .collect();
        let mut left = offered.clone();
        let take = eat_from(&mut left, goods, spare, false);
        // What of each good was eaten, and the giver's stock before.
        let eaten: Vec<(usize, f64, f64)> = offered
            .iter()
            .zip(&left)
            .enumerate()
            .filter(|(_, (b, a))| *b > *a)
            .map(|(i, (b, a))| (i, b - a, *b))
            .collect();
        if eaten.is_empty() {
            return;
        }
        for &(i, kg, _) in &eaten {
            g.stores[i] -= kg;
            g.flows.add(Flow::Given, i, kg);
        }
        if let Some(x) = self.household_mut(to) {
            for &(i, kg, _) in &eaten {
                x.flows.add(Flow::Received, i, kg);
                x.flows.add(Flow::Eaten, i, kg);
            }
        }
        for &(i, kg, _) in &eaten {
            self.transfers.add(Channel::Gift, i, kg);
            ledger::tell(Heard {
                channel: Channel::Gift,
                from: giver,
                to,
                good: i,
                amount: kg,
            });
        }
        if self.contagion.food_loaded() {
            self.food_eaten(asker, giver, &eaten);
        }
        if let Some(p) = self.people.get_mut(h) {
            fed(p, take, want, now, params);
        }
        // The help, in hours of the asker's household's own work, as for a gift brought home.
        let help_h = self.household(to).map_or(0.0, |t| {
            let costs = self.own_costs_of(ctx, t);
            eaten
                .iter()
                .map(|&(i, kg, _)| costs.get(i).copied().flatten().unwrap_or(0.0) * kg)
                .sum::<f64>()
        });
        self.note_between(
            ctx,
            Some(asker),
            to,
            giver,
            Act::GiftReceived,
            Act::GiftGiven,
            help_h,
        );
    }

    /// The way home first (the ferry brief §7.2, §7.6.2): the options `h`, across the water with
    /// their household's boat and its crossing open (`a`), weighed are laid through the boat.
    /// Each walk to a place their own field across does not reach but the home field
    /// (`field_key`) does goes to the boat, crosses, and walks on; a plan that would cross again,
    /// or go by water, wheels or rail, or walk where neither field reaches, is left out.
    pub(super) fn lay_way_home(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        field_key: PermanentId,
        a: WithBoat,
        cands: &mut Vec<decide::Candidate>,
        excluded: &mut Vec<(u16, Reason)>,
    ) {
        let Some((who, pos)) = self.people.get(h).map(|p| (p.id, p.pos)) else {
            return;
        };
        self.across_field(ctx, who, pos);
        let (Some(home), Some(across)) = (self.homes.get(&field_key), self.across_fields.get(&who))
        else {
            return;
        };
        let boat_at = ctx.land.rivers.centre(a.at);
        let mut i = 0;
        while i < cands.len() {
            let mut crossed = false;
            let mut out = Vec::with_capacity(cands[i].steps.len() + 2);
            let laid = cands[i].steps.iter().all(|&s| match s {
                Step::Walk { to } => {
                    let c = cell_of(ctx.map, to);
                    let near = home.reach.seconds_to(c).is_some();
                    if !crossed && across.field.seconds_to(c).is_some() {
                        out.push(s);
                        true
                    } else if near {
                        if !crossed {
                            out.extend([Step::Walk { to: boat_at }, Step::Cross { to: a.back }]);
                            crossed = true;
                        }
                        out.push(s);
                        true
                    } else {
                        false
                    }
                }
                Step::Paddle { .. }
                | Step::Haul { .. }
                | Step::Ride { .. }
                | Step::Cross { .. } => false,
                _ => {
                    out.push(s);
                    true
                }
            });
            if laid {
                cands[i].steps = out;
                i += 1;
            } else {
                let def = cands.remove(i).scored.def;
                excluded.push((def, Reason::Unreachable));
            }
        }
    }

    /// The start or end of a stay across the water for `h` (the ferry brief §7.7.1, §7.7.5), as
    /// a decision finds them: cut off from home (`cut_off`), and with their household's boat
    /// across and why it cannot take them (`with`). A stay begins where they are cut off with
    /// the boat closed to them; one begun (by that, or the boat gone) ends at the first decision
    /// that finds a way home open, its minutes counted and, if long, told as a wait at the bank.
    pub(super) fn note_across(
        &mut self,
        ctx: &Ctx,
        h: Handle<Person>,
        cut_off: bool,
        with: Option<WithBoat>,
    ) {
        let Some(p) = self.people.get(h) else {
            return;
        };
        let (who, household, pos, across) = (p.id, p.household, p.pos, p.across);
        match (across, cut_off) {
            (None, true) => {
                if let Some(cause) = with.and_then(|a| a.closed) {
                    if let Some(p) = self.people.get_mut(h) {
                        p.across = Some((ctx.now, cause));
                    }
                    self.count_ferry(ctx, h, |y| y.closed_on_holder += 1);
                }
            }
            (Some((since, _)), false) => {
                if let Some(p) = self.people.get_mut(h) {
                    p.across = None;
                }
                let minutes = (ctx.now.minutes() - since.minutes()).max(0) as f64;
                self.count_ferry(ctx, h, |y| y.across_minutes += minutes);
                if minutes >= f64::from(traffic::LONG_WAIT_MIN) {
                    let settlement = self.household(household).and_then(|x| x.settlement);
                    self.traffic.long_wait(traffic::LongWait {
                        id: 0,
                        person: who,
                        household,
                        settlement,
                        facility: traffic::Facility::Bank(cell_of(ctx.map, pos) as u32),
                        at: pos,
                        time: since,
                        minutes: minutes as f32,
                        ahead: 0,
                    });
                }
            }
            _ => {}
        }
        if with.is_none() {
            self.across_fields.remove(&who);
        }
    }

    /// The holders whose boats were gone at a midnight while it lay across the water from where
    /// it was to be drawn up (`gone`: holder and the bank the boat lay at), and who stand there
    /// still: each begins a stay across, the boat gone (the ferry brief §7.6.5).
    pub fn left_across(&mut self, ctx: &Ctx, gone: &[PermanentId]) {
        for &who in gone {
            let Some(&h) = self.index.get(&who) else {
                continue;
            };
            if let Some(p) = self.people.get_mut(h)
                && p.across.is_none()
            {
                p.across = Some((ctx.now, AcrossCause::BoatGone));
            }
        }
    }

    /// Whether `who` holds a boat lying across the water from where it is to be drawn up: they
    /// are across with it, or afloat on their way back in it (the ferry brief §7.7.6).
    pub(super) fn holds_boat_across(ctx: &Ctx, who: PermanentId) -> bool {
        let boats = &ctx.land.boats;
        boats
            .held_by(who)
            .and_then(|i| boats.list.get(i))
            .and_then(|b| Some((b.at, boats.hold(b.id)?.back)))
            .is_some_and(|(at, back)| Self::lies_across(ctx, at, back))
    }
}

/// A person across the water with their household's boat (the ferry brief §7.6.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WithBoat {
    pub boat: PermanentId,
    /// The bank it lies at, on their side, and the bank it is to be drawn up at, home's.
    pub at: u32,
    pub back: u32,
    /// Why it cannot take them home now; None while its crossing is open.
    pub closed: Option<AcrossCause>,
}

/// A person-across field (the ferry brief §7.2): derived, never saved.
#[derive(Debug)]
pub(super) struct AcrossField {
    /// What it was walked from: the cell, the route revision and the day.
    key: (usize, u64, i64),
    pub field: TravelField,
}
