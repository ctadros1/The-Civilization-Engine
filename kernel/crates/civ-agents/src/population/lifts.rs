//! Lifts in buildings (ADR-0042 §2): a household's whole passenger lifts stand in its frame
//! buildings of version 4 and more than one storey, one each, the tallest first (the first built
//! among equals). A lift's shaft takes its floor on every storey; on a day it was given its work, a
//! trip out and back from a storey above the ground takes the lift's wait and ride where that is
//! quicker than the stair. Nothing else reads a lift. Each midnight a lift takes its hours' work for
//! the day from its keeper's drives, on the fuel they have, or from the station of the line its
//! keeper is hooked up to, which its keeper pays (slice B17). One not given all of it stands still
//! that day.

use super::drive::Water;
use super::*;
use crate::params::GoodLift;

/// Hours a day a lift's drive runs, for an engine's fuel to last (a design prior).
pub const LIFT_HOURS: f64 = 4.0;

impl Population {
    /// The lift standing in building `b`, if any (ADR-0042 §2): its keeper's whole lifts, each
    /// in one of its finished frame buildings of version 4 and more than one storey, the tallest
    /// first.
    pub(super) fn lift_in(&self, land: &Land, goods: &[GoodDef], b: &Building) -> Option<GoodLift> {
        if !Self::takes_lift(b) {
            return None;
        }
        let keeper = self.household(b.household)?;
        let mut lifts: Vec<GoodLift> = Vec::new();
        for (g, d) in goods.iter().enumerate() {
            if let Some(l) = d.lift {
                let whole = keeper
                    .stores
                    .get(g)
                    .copied()
                    .unwrap_or(0.0)
                    .max(0.0)
                    .floor();
                lifts.extend(std::iter::repeat_n(l, whole as usize));
            }
        }
        if lifts.is_empty() {
            return None;
        }
        let mut tall: Vec<&Building> = land
            .buildings
            .iter()
            .filter(|x| x.household == b.household && Self::takes_lift(x))
            .collect();
        tall.sort_by_key(|x| (std::cmp::Reverse(x.spec.storeys), x.id));
        let at = tall.iter().position(|x| x.id == b.id)?;
        lifts.get(at).copied()
    }

    /// Whether building `b` may hold a lift: a finished, standing frame of version 4 and more than
    /// one storey.
    fn takes_lift(b: &Building) -> bool {
        matches!(b.spec.footprint, civ_grammar::Footprint::Rect { .. })
            && b.spec.version >= 4
            && b.spec.storeys > 1
            && b.finished()
            && b.standing()
    }

    /// Whether the lift in building `b` was given its day's work (ADR-0042 §2; slice B17).
    fn has_power(&self, ctx: &Ctx, b: &Building) -> bool {
        self.drive_day(b.household, ctx.now.day_index())
            .is_some_and(|d| d.lifts.contains(&b.id))
    }

    /// Every lift standing in a building is given its day's work, its drive's kilowatts for
    /// [`LIFT_HOURS`], where its keeper's drives or its line can give all of it (slice B17).
    pub(super) fn lifts_day(&mut self, ctx: &mut Ctx) {
        let goods = &ctx.catalog.goods;
        if goods.iter().all(|d| d.lift.is_none()) {
            return;
        }
        let lifts: Vec<(PermanentId, PermanentId, f64)> = ctx
            .land
            .buildings
            .iter()
            .filter(|b| Self::takes_lift(b))
            .filter_map(|b| {
                let l = self.lift_in(ctx.land, goods, b)?;
                Some((b.household, b.id, l.drive_kw * LIFT_HOURS))
            })
            .collect();
        let day = ctx.now.day_index();
        for (keeper, building, want) in lifts {
            self.settle_feeds(ctx, keeper);
            let mut turn = self.shaft(ctx, keeper, want, LIFT_HOURS, Water::Beside);
            if turn.kwh + 1e-9 < want {
                turn = self.current_for(ctx, keeper, want, LIFT_HOURS, false);
            }
            if turn.kwh + 1e-9 < want {
                continue;
            }
            self.settle_turn(ctx, &turn);
            self.drive_row(keeper, day).lifts.insert(building);
        }
    }

    /// Seconds a trip out and back from storey `storey` of building `b` takes today (ADR-0042
    /// §1–§2): by the stair, or by its lift where it has one with power and the lift is quicker.
    pub(super) fn trip_s_in(&self, ctx: &Ctx, b: &Building, storey: usize) -> f64 {
        let stair = ctx.params.climbing.stair_trip_s(storey);
        if storey == 0 {
            return stair;
        }
        let Some(lift) = self.lift_in(ctx.land, &ctx.catalog.goods, b) else {
            return stair;
        };
        if !self.has_power(ctx, b) {
            return stair;
        }
        let storey_m = f64::from(b.spec.params[civ_grammar::frame_params::EAVE_CM].max(0)) / 100.0;
        let ride = crate::climb::lift_trip_s(&lift, storey, usize::from(b.spec.storeys), storey_m);
        stair.min(ride)
    }

    /// Seconds a trip out and back from storey `storey` of building `building` takes today: for
    /// tests.
    #[doc(hidden)]
    pub fn trip_s_for_tests(&self, ctx: &Ctx, building: PermanentId, storey: usize) -> f64 {
        ctx.land
            .buildings
            .iter()
            .find(|b| b.id == building)
            .map_or(0.0, |b| self.trip_s_in(ctx, b, storey))
    }
}
