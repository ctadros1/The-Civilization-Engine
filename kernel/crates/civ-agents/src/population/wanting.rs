//! Crossings wanted, recorded (the ferry brief, stage 1, `docs/briefs/ferry.md` §6): where a
//! decision drops an option because its household's walking field does not reach it, and the
//! straight line to it is cut by a river nobody can wade today, the household holds one want at
//! the near bank. Nothing here changes what anyone does: the hooks read the field the decision
//! already has (a move weighed at night walks out the hearth's field afresh when none is kept for
//! the walking as it stands, and keeps it nowhere), search no route, draw nothing, and write only
//! [`crate::wants::Wants`] and a derived cache of near banks.
//!
//! The near bank: walking the straight line from the field's origin (the hearth) to the option,
//! cell by cell, the first cell nobody can stand in must be a river cell (a lake, the sea, a flood
//! or the map's closed edge first is no crossing want). Within `places.sight_m` (500
//! m) of that cell, of the land cells the field reaches that lie beside a river cell nobody can
//! wade, the one nearest the option in a straight line, ties to the lower cell. None there, and the
//! option is no crossing want (the river there is beyond the field's time). A second river beyond
//! the first is not seen until the first is crossed (the brief's §6.5, declared).

use super::*;
use crate::wants::WantKind;

/// Wants a household holds below this, once faded, are let go of (as wades are).
pub(super) const LEAST_WANTS: f32 = 0.5;

/// Near banks worked out (none where the option is reached, or is no crossing want), kept while
/// the walking they read stands: by the field's origin cell, the walking's revision
/// ([`civ_land::Land::route_revision`]) and the option's cell. Derived, never saved.
pub(super) type WantBanks = FastMap<(u32, u64, u32), Option<u32>>;

/// The most near banks kept before they are all let go.
const WANT_BANKS_MAX: usize = 1 << 14;

impl Population {
    /// Household `household` drops an option of `kind`, worth `hours` of its own work, at `at`,
    /// which its walking field `field_key` (as the decision has just walked it out) does not
    /// reach: if the straight line to it is cut by a river nobody wades and it lies within
    /// `max_walk_min` of the field's origin at an easy pace off the trails, one want at the near
    /// bank. Does nothing where the field reaches it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn want_across(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        field_key: PermanentId,
        at: (f32, f32),
        kind: WantKind,
        hours: f64,
        max_walk_min: f64,
    ) {
        let Some(field) = self.homes.get(&field_key) else {
            return;
        };
        let reach = || Some(std::borrow::Cow::Borrowed(&field.reach));
        self.want_from(
            ctx,
            household,
            (field.cell, field.rev),
            &reach,
            (at, kind, hours, max_walk_min),
        );
    }

    /// As [`Self::want_across`], for an option weighed where no decision has walked out a field
    /// today (a move weighed at night): from the field of household `household`'s settlement's
    /// hearth (else its home) as the walking stands now, the one kept if it is that, else walked
    /// out afresh, never kept (a function of the walking alone, so a world lived through and one
    /// loaded count alike).
    pub(super) fn want_across_now(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        at: (f32, f32),
        kind: WantKind,
        hours: f64,
    ) {
        let Some(x) = self.household(household) else {
            return;
        };
        let hearth = x.settlement.and_then(|s| {
            ctx.land
                .settlements
                .iter()
                .find(|y| y.id == s)
                .map(|y| y.hearth_m)
        });
        let key = match hearth {
            Some(_) => x.settlement.unwrap_or(household),
            None => household,
        };
        let origin = cell_of(ctx.map, hearth.unwrap_or(x.home));
        let rev = ctx.land.route_revision(ctx.nav.travel_revision());
        let reach = || {
            if let Some(f) = self
                .homes
                .get(&key)
                .filter(|f| f.cell == origin && f.rev == rev)
            {
                return Some(std::borrow::Cow::Borrowed(&f.reach));
            }
            let wear = &ctx.land.wear;
            Some(std::borrow::Cow::Owned(ctx.nav.travel_field(
                &ctx.map.elevation,
                origin,
                Self::field_reach_seconds(ctx.catalog),
                &|c| wear.factor(c),
            )))
        };
        self.want_from(
            ctx,
            household,
            (origin, rev),
            &reach,
            (at, kind, hours, f64::INFINITY),
        );
    }

    /// The want of [`Self::want_across`] from a field of origin cell `origin` walked out at
    /// revision `rev`, given by `reach` when first needed.
    fn want_from<'f>(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        (origin, rev): (usize, u64),
        reach: &dyn Fn() -> Option<std::borrow::Cow<'f, TravelField>>,
        (at, kind, hours, max_walk_min): ((f32, f32), WantKind, f64, f64),
    ) {
        if let Some(bank) = self.bank_from(ctx, (origin, rev), reach, at, max_walk_min) {
            self.record_want(ctx, household, bank, kind, hours);
        }
    }

    /// The near bank an option at `at` within `max_walk_min` would be wanted at from walking
    /// field `field_key` as it stands, if any ([`Self::want_across`]).
    pub(super) fn bank_across(
        &self,
        ctx: &Ctx,
        field_key: PermanentId,
        at: (f32, f32),
        max_walk_min: f64,
    ) -> Option<u32> {
        let field = self.homes.get(&field_key)?;
        let reach = || Some(std::borrow::Cow::Borrowed(&field.reach));
        self.bank_from(ctx, (field.cell, field.rev), &reach, at, max_walk_min)
    }

    /// One want of household `household`, of `kind` and worth `hours`, at near bank `bank` today.
    pub(super) fn record_want(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        bank: u32,
        kind: WantKind,
        hours: f64,
    ) {
        let (day, half) = (ctx.now.day_index(), ctx.params.places.use_half_life_days);
        self.wants
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .wanted(household, bank, kind, day, hours as f32, half);
    }

    /// The near bank of an option at `at` from a field of origin `origin` at revision `rev`
    /// (`reach`, when first needed): none where the field reaches it, it lies beyond
    /// `max_walk_min` at an easy pace off the trails, or no river cuts the way.
    fn bank_from<'f>(
        &self,
        ctx: &Ctx,
        (origin, rev): (usize, u64),
        reach: &dyn Fn() -> Option<std::borrow::Cow<'f, TravelField>>,
        at: (f32, f32),
        max_walk_min: f64,
    ) -> Option<u32> {
        let map = ctx.map;
        let target = cell_of(map, at);
        let pace = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor;
        let from = cell_centre(map, origin);
        let metres = f64::from((at.0 - from.0).hypot(at.1 - from.1));
        if !(pace > 0.0 && metres / pace / 60.0 <= max_walk_min) {
            return None;
        }
        let key = (origin as u32, rev, target as u32);
        let kept = self
            .want_banks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&key)
            .copied();
        if let Some(b) = kept {
            return b;
        }
        // The straight line first, which needs no field: most options it does not cut.
        let b = first_closed_water(ctx, origin, target).and_then(|hit| {
            let r = reach()?;
            if r.seconds_to(target).is_some() {
                None
            } else {
                near_bank(ctx, &r, hit, target)
            }
        });
        let mut banks = self
            .want_banks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if banks.len() >= WANT_BANKS_MAX {
            banks.clear();
        }
        banks.insert(key, b);
        b
    }

    /// What households wanted across water no walk crosses (the ferry brief, stage 1).
    pub fn wants(&self) -> crate::wants::Wants {
        self.wants
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Sets what households wanted across water (a loaded save's).
    pub fn set_wants(&mut self, wants: crate::wants::Wants) {
        *self
            .wants
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = wants;
    }

    /// Lets go of wants faded below [`LEAST_WANTS`] and of households no more (at midnight).
    pub(super) fn forget_wants(&mut self, ctx: &Ctx, day: i64) {
        let half = ctx.params.places.use_half_life_days;
        let hh = &self.hh_index;
        let wants = self
            .wants
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !wants.is_empty() {
            wants.forget(day, half, LEAST_WANTS, |h| hh.contains_key(&h));
        }
    }

    /// The near bank [`Self::want_across`] would count an option at `at` against, from household
    /// `household`'s walking field as it stands: for tests.
    #[doc(hidden)]
    pub fn near_bank_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        at: (f32, f32),
    ) -> Option<u32> {
        let hh = self.household(household)?;
        let field = self.homes.get(&hh.settlement.unwrap_or(hh.id))?;
        let target = cell_of(ctx.map, at);
        if field.reach.seconds_to(target).is_some() {
            return None;
        }
        let hit = first_closed_water(ctx, field.cell, target)?;
        near_bank(ctx, &field.reach, hit, target)
    }
}

/// Whether nobody can stand in river cell `c` today: a river too big to wade, or swollen past it.
fn closed_river(ctx: &Ctx, c: usize) -> bool {
    ctx.map.water.get(c) == Some(&WATER_RIVER) && !ctx.nav.walkable(c)
}

/// The near bank, in field `reach`, of the river nobody wades whose cell `hit` the straight line
/// to cell `to` first meets ([`first_closed_water`]), as the module says, or none.
fn near_bank(ctx: &Ctx, reach: &TravelField, hit: usize, to: usize) -> Option<u32> {
    let map = ctx.map;
    let w = map.width as usize;
    let h = map.height as usize;
    let (hx, hy) = ((hit % w) as i64, (hit / w) as i64);
    let (tx, ty) = ((to % w) as i64, (to / w) as i64);
    let r = (f64::from(ctx.params.places.sight_m) / f64::from(map.cell_size_m).max(1e-6)).floor()
        as i64;
    let mut best: Option<(i64, usize)> = None;
    for y in (hy - r).max(0)..=(hy + r).min(h as i64 - 1) {
        for x in (hx - r).max(0)..=(hx + r).min(w as i64 - 1) {
            if (x - hx).pow(2) + (y - hy).pow(2) > r * r {
                continue;
            }
            let c = y as usize * w + x as usize;
            if map.water[c] != WATER_LAND || reach.seconds_to(c).is_none() {
                continue;
            }
            let beside = civ_world::grid::D8.iter().any(|&(dx, dy)| {
                let (nx, ny) = (x + i64::from(dx), y + i64::from(dy));
                nx >= 0
                    && ny >= 0
                    && (nx as usize) < w
                    && (ny as usize) < h
                    && closed_river(ctx, ny as usize * w + nx as usize)
            });
            if !beside {
                continue;
            }
            let d = (x - tx).pow(2) + (y - ty).pow(2);
            if best.is_none_or(|(bd, bc)| d < bd || (d == bd && c < bc)) {
                best = Some((d, c));
            }
        }
    }
    best.map(|(_, c)| c as u32)
}

/// The first cell nobody can stand in on the straight line from cell `from` to cell `to`, if it
/// is a river cell: a diagonal step tests both cells at its corner for such a river, so a river
/// running from corner to corner is not slipped through. None if the line meets other water, a
/// flood or a closed cell first, or nothing at all.
fn first_closed_water(ctx: &Ctx, from: usize, to: usize) -> Option<usize> {
    let w = ctx.map.width as usize;
    let (x0, y0) = ((from % w) as i64, (from / w) as i64);
    let (x1, y1) = ((to % w) as i64, (to / w) as i64);
    let steps = (x1 - x0).abs().max((y1 - y0).abs());
    let at = |x: i64, y: i64| y as usize * w + x as usize;
    let (mut px, mut py) = (x0, y0);
    for i in 1..=steps {
        let x = x0 + ((x1 - x0) * i + steps / 2).div_euclid(steps);
        let y = y0 + ((y1 - y0) * i + steps / 2).div_euclid(steps);
        if x != px && y != py {
            for c in [at(x, py), at(px, y)] {
                if closed_river(ctx, c) {
                    return Some(c);
                }
            }
        }
        let c = at(x, y);
        if closed_river(ctx, c) {
            return Some(c);
        }
        if !ctx.nav.walkable(c) {
            return None;
        }
        (px, py) = (x, y);
    }
    None
}
