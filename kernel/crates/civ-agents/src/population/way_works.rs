//! Works on ways by a household (M8b slice CQ, second part; ADR-0029 §6; the transport brief
//! §1.8; research 10-07 §1.6, §2.2): a passing place where its carts wait. At its yearly review a
//! household weighs each single-cart stretch where it holds waits (`traffic::Cause::Width`): a
//! passing place cleared to two carts' width at the stretch's middle would spare it about half of
//! them, the stretch split in two, over the years it reckons such a place lasts; making one
//! takes the hours clearing and levelling its ground takes. Where the first is more, and the
//! place is within the work's walk from home, it begins one: a way of one cell, kept by it, its
//! built width growing with each hour of its people's work until it is as wide as two carts.
//!
//! The third part: where the waits the settlement's households hold at a stretch together would
//! repay the place's work, though no one household's might, a passing place is a work the polity
//! may build (`build_way`, shaped as `build_bank`): the issue `carts_wait`, each household's
//! forecast its own waits spared less its equal share of the work over the place's life, and,
//! once passed, a way of one cell kept by the polity whose clearing each household is asked an
//! equal share of. Cleared to its full width, it is told in the chronicle (backlog D, sixth item).
//!
//! Kept (backlog D, fourteenth item): a passing place's cleared margin left unkept grows over
//! ([`civ_land::ways::Ways::regrow`]). A household clears its own again as it works, by the waits
//! it holds there; a polity looks over those its laws in force cleared, and asks clearing one
//! again of its households in equal shares where what they reckoned it spares them repays it.
//! A household's long way for its carts is told once it is cleared.

use super::harvest_carts::laid_metres;
use super::*;
use crate::decide::WayFacts;
use crate::history::{Conveyance, WayStep};
use crate::polity::{LawStatus, PolicyKind};
use crate::traffic;
use civ_land::ways::{CART, Keeper, RAIL, Rank, Segment, Surface, WALK, Way};

/// Where the settlement's people could clear a passing place together (M8b slice CQ, third
/// part): the cell at a single-cart stretch's middle, the hours clearing it takes, the years
/// they reckon it lasts, the hours of waiting a year it would spare each household that holds
/// waits there (by household), and how many households would share its work.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PublicWay {
    pub cell: u32,
    pub labour_h: f64,
    pub life: f64,
    pub saves: Vec<(PermanentId, f64)>,
    pub households: usize,
}

impl PublicWay {
    /// Each household's equal share of the work, hours.
    pub fn share_h(&self) -> f64 {
        self.labour_h / self.households.max(1) as f64
    }

    /// The hours of waiting a year it would spare household `h`.
    pub fn saves_of(&self, h: PermanentId) -> f64 {
        self.saves
            .binary_search_by_key(&h, |s| s.0)
            .map_or(0.0, |i| self.saves[i].1)
    }

    /// What it would spare all its households over its life, less its work, hours.
    pub fn pooled_net_h(&self) -> f64 {
        self.saves.iter().map(|s| s.1).sum::<f64>() * self.life - self.labour_h
    }
}

/// Purpose key for when in the year a household weighs a passing place.
const PURPOSE_WAY_REVIEW: u64 = 0x7761_7977_6f72_6b72; // "wayworkr"
/// The share of the waits at a single-cart stretch a passing place at its middle spares: the
/// stretch split in two, a cart waits for one coming the other way on half of it (a design prior).
pub const PASSING_SPARES: f64 = 0.5;
/// The width a way laid on worn trail is marked out at before any of its ground is cleared,
/// metres (M8b slice CQ, fourth part): no wheels take it so narrow.
pub const LAID_FROM_M: f32 = 0.05;

impl Population {
    /// The way household `household` is working on: one it keeps whose built width is short of
    /// its corridor, or else one of its own whose cleared ground has grown over, to clear again
    /// (backlog D, fourteenth item).
    fn way_in_work(ctx: &Ctx, household: PermanentId) -> Option<usize> {
        Self::way_being_made(ctx, household).or_else(|| {
            ctx.land.ways.list.iter().position(|w| {
                w.segments
                    .iter()
                    .any(|s| s.keeper == Keeper::Household(household) && s.grown_over())
            })
        })
    }

    /// The way household `household` is making: one it keeps whose built width is short of its
    /// corridor.
    pub(super) fn way_being_made(ctx: &Ctx, household: PermanentId) -> Option<usize> {
        ctx.land.ways.list.iter().position(|w| {
            w.segments.iter().any(|s| {
                s.keeper == Keeper::Household(household) && s.built_m + 1e-3 < s.corridor_m
            })
        })
    }

    /// The hours a year household `household` holds of waiting at the single-cart stretch whose
    /// middle is `cell`, as of `day`.
    fn width_hours_a_year(&self, ctx: &Ctx, household: PermanentId, cell: u32, day: i64) -> f64 {
        let half = ctx.params.places.use_half_life_days;
        self.traffic
            .losses_held(household, day, half)
            .filter(|l| l.cell == cell && l.cause == traffic::Cause::Width)
            .map(|l| crate::uses::per_year(f64::from(l.hours), half))
            .sum()
    }

    /// The hours clearing a passing place takes: the strip that widens a trail's tread to two
    /// carts' width, along a cell.
    fn passing_labour_h(ctx: &Ctx) -> f64 {
        let works = ctx.land_params.way_works;
        let tread = civ_land::carting::TRAIL_TREAD_M as f32;
        f64::from((works.passing_width_m - tread).max(0.0))
            * f64::from(ctx.map.cell_size_m)
            * works.clear_h_m2
    }

    /// Households whose day of the year it is weigh a passing place where their carts wait.
    pub(super) fn way_work_reviews(&mut self, ctx: &mut Ctx, day: i64) {
        if !ctx
            .catalog
            .activities
            .iter()
            .any(|a| a.behavior == Behavior::Way)
        {
            return;
        }
        let due: Vec<PermanentId> = self
            .traffic
            .losses
            .keys()
            .copied()
            .filter(|h| {
                Rng64::from_key(&[ctx.seed, PURPOSE_WAY_REVIEW, h.get()]).next_u64()
                    % DAYS_PER_YEAR as u64
                    == day.rem_euclid(DAYS_PER_YEAR) as u64
            })
            .collect();
        for h in due {
            self.review_way_work(ctx, h, day);
        }
    }

    /// Household `household` weighs its works on ways now, whatever its day of the year: for
    /// tests.
    #[doc(hidden)]
    pub fn review_way_work_for_tests(&mut self, ctx: &mut Ctx, household: PermanentId) {
        let day = ctx.now.day_index();
        self.review_way_work(ctx, household, day);
    }

    /// Household `household` weighs a passing place at each single-cart stretch where it holds
    /// waits, and laying a way over the worn trail its loaded carts drag on near home, and begins
    /// the one whose saving most exceeds its work, if any does: one at a time, and none where a
    /// way already runs. One of its own grown over does not hold a new one back: clearing it
    /// again is weighed as the household works, by the waits it holds there.
    fn review_way_work(&mut self, ctx: &mut Ctx, household: PermanentId, day: i64) {
        let Some(x) = self.household(household) else {
            return;
        };
        if x.members.is_empty() || Self::way_being_made(ctx, household).is_some() {
            return;
        }
        let Some(act) = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Way)
        else {
            return;
        };
        let works = ctx.land_params.way_works;
        let labour_h = Self::passing_labour_h(ctx);
        let pace = ctx.params.nav.tobler_ms(0.0).max(1e-6);
        let home = x.home;
        let half = ctx.params.places.use_half_life_days;
        let mut best: Option<(u32, f64)> = None;
        for l in self.traffic.losses_held(household, day, half) {
            if l.cause != traffic::Cause::Width || ctx.land.ways.at(l.cell).next().is_some() {
                continue;
            }
            let at = cell_centre(ctx.map, l.cell as usize);
            let walk_min = f64::from((at.0 - home.0).hypot(at.1 - home.1)) / pace / 60.0;
            if walk_min > f64::from(act.max_walk_minutes) {
                continue;
            }
            let saved_h = crate::uses::per_year(f64::from(l.hours), half)
                * PASSING_SPARES
                * works.passing_life_years;
            let gain = saved_h - labour_h;
            if gain > 0.0 && best.is_none_or(|(_, g)| gain > g) {
                best = Some((l.cell, gain));
            }
        }
        // Or its approach: each cell of worn trail within the work's walk where it holds what
        // its loaded carts lost to the trail's roughness, and no way runs, whose roughness spared
        // over the years it reckons a way lasts is more than clearing a trail's tread there takes
        // (M8b slice CQ, fourth part).
        let lay_h = f64::from(civ_land::carting::TRAIL_TREAD_M as f32)
            * f64::from(ctx.map.cell_size_m)
            * works.clear_h_m2;
        let mut approach: Vec<u32> = Vec::new();
        let mut approach_gain = 0.0;
        for l in self.traffic.losses_held(household, day, half) {
            if l.cause != traffic::Cause::Rough || ctx.land.ways.at(l.cell).next().is_some() {
                continue;
            }
            let at = cell_centre(ctx.map, l.cell as usize);
            let walk_min = f64::from((at.0 - home.0).hypot(at.1 - home.1)) / pace / 60.0;
            if walk_min > f64::from(act.max_walk_minutes) {
                continue;
            }
            let gain =
                crate::uses::per_year(f64::from(l.hours), half) * works.passing_life_years - lay_h;
            if gain > 0.0 {
                approach.push(l.cell);
                approach_gain += gain;
            }
        }
        match best {
            Some((cell, gain)) if gain >= approach_gain => {
                Self::lay_passing_place(ctx, cell, Keeper::Household(household), day);
            }
            _ if !approach.is_empty() => {
                Self::lay_approach(ctx, approach, Keeper::Household(household), day);
            }
            _ => {}
        }
    }

    /// Lays a way on worn trail over `cells` (ascending), kept by `keeper` (M8b slice CQ, fourth
    /// part): one segment of cleared ground, marked out for now, to be cleared as wide as a
    /// trail's tread. Returns its id.
    fn lay_approach(ctx: &mut Ctx, cells: Vec<u32>, keeper: Keeper, day: i64) -> PermanentId {
        let tread = civ_land::carting::TRAIL_TREAD_M as f32;
        let id = ctx.ids.allocate();
        ctx.land.ways.add(Way {
            id,
            begun: day,
            segments: vec![Segment {
                cells,
                corridor_m: tread,
                built_m: LAID_FROM_M,
                usable_m: LAID_FROM_M,
                surface: Surface::Cleared,
                keeper,
                kept: day,
            }],
            modes: WALK | CART,
            trips: 0.0,
            trips_day: day,
            rank: Rank::Lane,
            track: None,
        });
        id
    }

    /// Lays a passing place at `cell`, kept by `keeper`: a way of one cell, its built width the
    /// trail's tread, its corridor two carts' width. Returns its id.
    fn lay_passing_place(ctx: &mut Ctx, cell: u32, keeper: Keeper, day: i64) -> PermanentId {
        let works = ctx.land_params.way_works;
        let tread = civ_land::carting::TRAIL_TREAD_M as f32;
        let id = ctx.ids.allocate();
        ctx.land.ways.add(Way {
            id,
            begun: day,
            segments: vec![Segment {
                cells: vec![cell],
                corridor_m: works.passing_width_m.max(tread),
                built_m: tread,
                usable_m: tread,
                surface: Surface::Cleared,
                keeper,
                kept: day,
            }],
            modes: WALK | CART,
            trips: 0.0,
            trips_day: day,
            rank: Rank::Lane,
            track: None,
        });
        id
    }

    /// Begins a line of track kept by `keeper`, of gauge `gauge_m`, from cell `from` to cell `to`,
    /// its bed to be graded to `ruling` (M10b slice DV, second part): a way serving wagons alone,
    /// marked out and its track planned ([`civ_land::rail::Terrain::plan_track`]), nothing yet
    /// laid. Returns its id; `None` where the land profile lays no track or no line joins the
    /// cells within a map's width of search.
    pub fn begin_track(
        ctx: &mut Ctx,
        keeper: Keeper,
        from: u32,
        to: u32,
        gauge_m: f32,
        ruling: f64,
    ) -> Option<PermanentId> {
        let params = ctx.land_params.track?;
        let (cells, track) = Self::plan_line(ctx, from, to, gauge_m, ruling)?;
        Some(Self::lay_line(ctx, keeper, cells, track, params.shoulder_m))
    }

    /// The line of track of gauge `gauge_m` from cell `from` to cell `to` graded to `ruling`, as
    /// [`civ_land::rail::Terrain::plan_track`] plans it over today's land, searching a map's
    /// width of cells; `None` where the land profile lays no track or no line joins them.
    pub(super) fn plan_line(
        ctx: &Ctx,
        from: u32,
        to: u32,
        gauge_m: f32,
        ruling: f64,
    ) -> Option<(Vec<u32>, civ_land::rail::Track)> {
        let params = ctx.land_params.track?;
        let decks = ctx.land.cart_decks(ctx.map);
        let terrain = ctx.land.cart_terrain(ctx.map, &decks);
        let budget = (ctx.map.width.max(ctx.map.height) as usize).pow(2) * 8;
        terrain.plan_track(from, to, gauge_m, ruling, &params, budget)
    }

    /// Marks out planned line `cells` with track `track`, kept by `keeper`, on a bed `shoulder_m`
    /// wider than its gauge each side: a way serving wagons alone, nothing yet laid. Returns its
    /// id.
    pub(super) fn lay_line(
        ctx: &mut Ctx,
        keeper: Keeper,
        cells: Vec<u32>,
        track: civ_land::rail::Track,
        shoulder_m: f32,
    ) -> PermanentId {
        let gauge_m = track.gauge_m;
        let day = ctx.now.day_index();
        let id = ctx.ids.allocate();
        ctx.land.ways.add(Way {
            id,
            begun: day,
            segments: vec![Segment {
                cells,
                corridor_m: gauge_m + 2.0 * shoulder_m,
                built_m: LAID_FROM_M,
                usable_m: LAID_FROM_M,
                surface: Surface::Track,
                keeper,
                kept: day,
            }],
            modes: RAIL,
            trips: 0.0,
            trips_day: day,
            rank: Rank::Lane,
            track: Some(track),
        });
        id
    }

    /// Begins a line of track kept by household `household`: for tests.
    #[doc(hidden)]
    pub fn begin_track_for_tests(
        ctx: &mut Ctx,
        household: PermanentId,
        from: u32,
        to: u32,
        gauge_m: f32,
        ruling: f64,
    ) -> Option<PermanentId> {
        Self::begin_track(ctx, Keeper::Household(household), from, to, gauge_m, ruling)
    }

    /// Where settlement `settlement`'s households `households` (sorted) could clear a passing
    /// place together, if anywhere (M8b slice CQ, third part): of the single-cart stretches where
    /// they hold waits and no way runs yet, the one whose waits spared over its life most exceed
    /// its work, if any do; none while their polity is clearing one (one at a time), or without
    /// a template that builds one.
    pub(crate) fn public_way(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        households: &[PermanentId],
    ) -> Option<PublicWay> {
        if self.traffic.losses.is_empty()
            || !ctx
                .catalog
                .policies
                .iter()
                .any(|d| d.kind == PolicyKind::BuildWay)
        {
            return None;
        }
        let pi = self.polity_of(settlement)?;
        let polity = self.polities.get(pi)?.id;
        if ctx.land.ways.list.iter().any(|w| {
            w.segments
                .iter()
                .any(|s| s.keeper == Keeper::Polity(polity) && s.built_m + 1e-3 < s.corridor_m)
        }) {
            return None;
        }
        let day = ctx.now.day_index();
        let half = ctx.params.places.use_half_life_days;
        let mut by_cell: BTreeMap<u32, Vec<(PermanentId, f64)>> = BTreeMap::new();
        for &h in households {
            for l in self.traffic.losses_held(h, day, half) {
                // Where a way runs, only a passing place of the polity's that no law in force
                // keeps, grown over, may be cleared together again (backlog D, fourteenth item).
                if l.cause != traffic::Cause::Width
                    || (ctx.land.ways.at(l.cell).next().is_some()
                        && self.lapsed_passing_place(ctx, pi, l.cell).is_none())
                {
                    continue;
                }
                let spared = crate::uses::per_year(f64::from(l.hours), half) * PASSING_SPARES;
                let saves = by_cell.entry(l.cell).or_default();
                match saves.last_mut() {
                    Some(last) if last.0 == h => last.1 += spared,
                    _ => saves.push((h, spared)),
                }
            }
        }
        let labour_h = Self::passing_labour_h(ctx);
        let life = ctx.land_params.way_works.passing_life_years;
        let mut best: Option<PublicWay> = None;
        for (cell, saves) in by_cell {
            // One grown over asks only its clearing again.
            let labour_h = self
                .lapsed_passing_place(ctx, pi, cell)
                .map_or(labour_h, |(_, h)| h);
            let p = PublicWay {
                cell,
                labour_h,
                life,
                saves,
                households: households.len(),
            };
            if p.pooled_net_h() > 0.0
                && best
                    .as_ref()
                    .is_none_or(|b| p.pooled_net_h() > b.pooled_net_h())
            {
                best = Some(p);
            }
        }
        best
    }

    /// The passing place of polity `pi`'s at `cell` that no law of it in force keeps, grown over,
    /// if every way there is one (backlog D, fourteenth item): its way, and the hours clearing it
    /// again takes at clearing's own rate. Its law ended, nobody keeps it; a new law may clear it
    /// again, as the law in force that cleared it would.
    fn lapsed_passing_place(&self, ctx: &Ctx, pi: usize, cell: u32) -> Option<(PermanentId, f64)> {
        let polity = self.polities.get(pi)?;
        let works = ctx.land_params.way_works;
        let cell_m = f64::from(ctx.map.cell_size_m);
        let mut found = None;
        for k in ctx.land.ways.at(cell) {
            let w = ctx.land.ways.list.get(k)?;
            let lapsed = w.track.is_none()
                && !w.segments.is_empty()
                && w.segments
                    .iter()
                    .all(|s| s.keeper == Keeper::Polity(polity.id) && s.grown_over())
                && !polity.ways.iter().any(|(law, site)| {
                    site.work == Some(w.id)
                        && polity.laws.iter().any(|l| {
                            l.id == *law
                                && l.status == LawStatus::InForce
                                && l.kind == PolicyKind::BuildWay
                        })
                });
            if !lapsed || found.is_some() {
                return None;
            }
            let again: f64 = w
                .segments
                .iter()
                .map(|s| f64::from(s.built_m - s.usable_m) * cell_m * s.cells.len() as f64)
                .sum::<f64>()
                * works.clear_h_m2;
            found = Some((w.id, again));
        }
        found
    }

    /// Where settlement `settlement`'s people could clear a passing place together now: for
    /// tests.
    #[doc(hidden)]
    #[allow(clippy::type_complexity)]
    pub fn public_way_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
    ) -> Option<(u32, f64, Vec<(PermanentId, f64)>)> {
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        self.public_way(ctx, settlement, &households)
            .map(|p| (p.cell, p.labour_h, p.saves))
    }

    /// Polity `pi` lays out the passing place its law `law` names, as its law passed would (M8b
    /// slice CQ, third part): unless another way has come to run there since.
    pub(super) fn begin_public_way(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        let polity = self.polities[pi].id;
        let Some(site) = self.polities[pi].way_site_of(law) else {
            return;
        };
        if site.work.is_some() {
            return;
        }
        // A passing place of its own grown over since its law ended is the work: cleared again,
        // not laid anew (backlog D, fourteenth item).
        if let Some((id, _)) = self.lapsed_passing_place(ctx, pi, site.cell) {
            if let Some(s) = self.polities[pi].ways.iter_mut().find(|s| s.0 == law) {
                s.1.work = Some(id);
            }
            return;
        }
        if ctx.land.ways.at(site.cell).next().is_some() {
            return;
        }
        let day = ctx.now.day_index();
        let id = Self::lay_passing_place(ctx, site.cell, Keeper::Polity(polity), day);
        if let Some(s) = self.polities[pi].ways.iter_mut().find(|s| s.0 == law) {
            s.1.work = Some(id);
        }
    }

    /// Polity `pi` lays out the passing place its law `law` names: for tests.
    #[doc(hidden)]
    pub fn begin_public_way_for_tests(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        self.begin_public_way(ctx, pi, law);
    }

    /// The passing place household `x`'s people may work on, if it is light (M8b slice CQ): the
    /// one it is making, or else one its polity is clearing under a law in force `person` knows
    /// of; where its work is done, the walk there from home, the hours of a capable adult's work
    /// it still takes, the hours of waiting each hour of that work spares the household over the
    /// place's life (for the polity's, what it reckoned when the law was proposed), and, while
    /// the household has not given its equal share of the polity's, what keeping to the
    /// gathering's word is worth to `person`, as for a flood bank built together.
    pub(super) fn way_facts(
        &self,
        ctx: &Ctx,
        x: &Household,
        person: PermanentId,
        dark: bool,
    ) -> Option<WayFacts> {
        if dark {
            return None;
        }
        // Covering a tip asks no way (ADR-0038 §6's covering).
        if ctx.land.ways.list.is_empty() {
            return self.cover_facts(ctx, x, person);
        }
        let works = ctx.land_params.way_works;
        let pace = ctx.params.nav.tobler_ms(0.0).max(1e-6);
        // Cleared ground is cleared from its usable width: what has grown over since it was built
        // is cleared again (backlog D, fourteenth item).
        let left_of = |s: &Segment| {
            let metres = laid_metres(ctx.map, s);
            f64::from(s.corridor_m - s.usable_m.min(s.built_m)).max(0.0) * metres * works.clear_h_m2
        };
        let walk_of = |cell: u32| {
            let at = cell_centre(ctx.map, cell as usize);
            (
                at,
                f64::from((at.0 - x.home.0).hypot(at.1 - x.home.1)) / pace / 60.0,
            )
        };
        if let Some(wi) = Self::way_in_work(ctx, x.id) {
            let w = &ctx.land.ways.list[wi];
            let s = w.segments.first()?;
            let cell = *s.cells.first()?;
            let metres = f64::from(ctx.map.cell_size_m) * s.cells.len() as f64;
            let tread = civ_land::carting::TRAIL_TREAD_M as f32;
            let day = ctx.now.day_index();
            // A way laid on trail is cleared from nothing to a tread's width, sparing the
            // roughness its carts lost on each of its cells; a passing place is widened from the
            // tread, sparing half the waits at its cell.
            // One eased for its cart (slice B23a) spares the hours the cart was reckoned by when
            // it was laid out, over all that was laid out with it.
            let (labour_h, saved_h) = if s.surface == Surface::Shaped {
                let whole: f64 = ctx
                    .land
                    .ways
                    .list
                    .iter()
                    .filter(|o| o.begun == w.begun)
                    .flat_map(|o| &o.segments)
                    .filter(|o| o.surface == Surface::Shaped && o.keeper == s.keeper)
                    .map(|o| f64::from(o.corridor_m - LAID_FROM_M) * laid_metres(ctx.map, o))
                    .sum();
                let cart = ctx.land.carts.made_of(x.id).next();
                (
                    (whole * works.clear_h_m2).max(1e-6),
                    cart.map_or(0.0, |c| f64::from(c.saves_h_year)) * works.passing_life_years,
                )
            } else if s.corridor_m <= tread + 1e-3 {
                let half = ctx.params.places.use_half_life_days;
                let rough: f64 = self
                    .traffic
                    .losses_held(x.id, day, half)
                    .filter(|l| l.cause == traffic::Cause::Rough && s.cells.contains(&l.cell))
                    .map(|l| crate::uses::per_year(f64::from(l.hours), half))
                    .sum();
                (
                    f64::from(tread) * metres * works.clear_h_m2,
                    rough * works.passing_life_years,
                )
            } else {
                (
                    f64::from(s.corridor_m - tread).max(0.1) * metres * works.clear_h_m2,
                    self.width_hours_a_year(ctx, x.id, cell, day)
                        * PASSING_SPARES
                        * works.passing_life_years,
                )
            };
            let (at, walk_min) = walk_of(cell);
            // Track's hours left are its share of the whole not yet laid, and each hour of its
            // laying spares the hours its wagon was reckoned to spare over its life, spread over
            // the line's and the wagon's labour (M10b slice DV, fourth part).
            let (left_h, saves_per_hour) = match &w.track {
                Some(t) => {
                    let wagon = ctx.land.wagons.of(x.id).next().and_then(|c| {
                        let def = ctx.catalog.vehicles.get(usize::from(c.vehicle))?;
                        Some(
                            f64::from(c.saves_h_year) * def.life_years
                                / (f64::from(t.labour_h) + f64::from(c.labour_h)).max(1.0),
                        )
                    });
                    (
                        f64::from(t.labour_h) * f64::from((s.corridor_m - s.built_m).max(0.0))
                            / f64::from((s.corridor_m - LAID_FROM_M).max(1e-3)),
                        wagon.unwrap_or(0.0),
                    )
                }
                None => (left_of(s), saved_h / labour_h),
            };
            return Some(WayFacts {
                way: w.id,
                at,
                walk_min,
                left_h,
                saves_per_hour,
                duty: 0.0,
                full: false,
            });
        }
        // A gas main its works is laying (M10b slice DY, fourth part), as its own way work.
        if let Some(f) = self.main_facts(ctx, x) {
            return Some(f);
        }
        // A line of current its station is stringing to other homes (M11a, fifth part).
        if let Some(f) = self.wire_line_facts(ctx, x) {
            return Some(f);
        }
        // A telegraph wire its office is stringing (M11c).
        if let Some(f) = self.telegraph_facts(ctx, x) {
            return Some(f);
        }
        let pi = self.polity_of(x.settlement?)?;
        let polity = &self.polities[pi];
        let found = polity.ways.iter().find_map(|(l, site)| {
            let law = polity.laws.iter().find(|k| {
                k.id == *l
                    && k.status == LawStatus::InForce
                    && matches!(
                        k.kind,
                        PolicyKind::BuildWay
                            | PolicyKind::BuildLine
                            | PolicyKind::LayCurrent
                            | PolicyKind::LaySewer
                    )
                    && k.knows(person)
            })?;
            // A sewer laid together (ADR-0041 §1): its laying left, where the household holds a
            // metre's walls and binder.
            if law.kind == PolicyKind::LaySewer {
                let sewer = site.work?;
                let left = self.sewer_left_h(ctx, x, sewer)?;
                return Some((law, *site, sewer, left));
            }
            // A line of current strung together (M11a, eighth part): its stringing left, where
            // the household holds a metre's copper.
            if law.kind == PolicyKind::LayCurrent {
                let params = ctx.land_params.wire?;
                let line = ctx
                    .land
                    .wires
                    .lines
                    .iter()
                    .find(|w| Some(w.id) == site.work && !w.whole() && !w.broken)?;
                if x.stores.get(params.good).copied().unwrap_or(0.0) < params.good_kg_m {
                    return None;
                }
                let left = (line.length_m - line.laid_m).max(0.0) * params.lay_h_m;
                return Some((law, *site, line.id, left));
            }
            let w = ctx
                .land
                .ways
                .list
                .iter()
                .find(|w| Some(w.id) == site.work)?;
            // Being cleared, or grown over and to be cleared again (backlog D, fourteenth item).
            let s = w.segments.iter().find(|s| {
                s.keeper == Keeper::Polity(polity.id)
                    && (s.built_m + 1e-3 < s.corridor_m || s.grown_over())
            })?;
            // A line's hours left are its track's share not yet laid (M10b slice DX, third part).
            let left = match &w.track {
                Some(t) => {
                    f64::from(t.labour_h) * f64::from((s.corridor_m - s.built_m).max(0.0))
                        / f64::from((s.corridor_m - LAID_FROM_M).max(1e-3))
                }
                None => left_of(s),
            };
            Some((law, *site, w.id, left))
        });
        // Else the covering of its polity's tip (ADR-0038 §6's covering).
        let Some((law, site, way, left_h)) = found else {
            return self.cover_facts(ctx, x, person);
        };
        let households = self
            .households
            .iter()
            .filter(|(_, y)| y.settlement == x.settlement && !y.members.is_empty())
            .count()
            .max(1);
        let share = site.labour_h / households as f64;
        let mut duty = 0.0;
        if f64::from(polity.way_given_by(law.id, x.id)) + 1e-6 < share {
            let stance = law
                .stances
                .iter()
                .find(|r| r.person == person)
                .map_or(0.0, |r| r.stance.sign());
            let regard =
                self.ties
                    .regard(person, law.sponsor, ctx.now.day_index(), &ctx.params.ties);
            let norm = self.norm_points(ctx, person);
            duty = crate::polity::comply_points(norm, stance, regard, 0.0, &ctx.params.polity)
                .max(0.0);
        }
        let (at, walk_min) = walk_of(site.cell);
        Some(WayFacts {
            way,
            at,
            walk_min,
            left_h,
            saves_per_hour: f64::from(polity.way_saves_of(law.id, x.id))
                * match law.kind {
                    // A line's spared hours last a wagon's life (M10b slice DX, third part).
                    PolicyKind::BuildLine => Self::wagon_vehicle(ctx)
                        .and_then(|v| ctx.catalog.vehicles.get(v))
                        .map_or(works.passing_life_years, |d| d.life_years),
                    // A sewer's, the sewer's (ADR-0041 §3).
                    PolicyKind::LaySewer => Self::sewer_def(ctx)
                        .map_or(works.passing_life_years, |d| f64::from(d.life_years)),
                    // A line of current's, the line's (M11a, eighth part).
                    PolicyKind::LayCurrent => ctx
                        .land_params
                        .wire
                        .map_or(works.passing_life_years, |w| w.life_years),
                    _ => works.passing_life_years,
                }
                / site.labour_h.max(1e-6),
            duty,
            full: false,
        })
    }

    /// `hours` of a capable adult's work by someone of `household` on the way `way`: each clears
    /// and levels its share of a square metre a `clear_h_m2`, widening the stretch along its
    /// length, until it is as wide as its corridor. It is kept that day. On a polity's, the hours
    /// it took are the household's given to the law that laid it, and to the polity's works; the
    /// hour that clears a polity's passing place to its full width is told in the chronicle.
    ///
    /// On track (M10b slice DV, second part) the hours are its grading and laying, its share of
    /// the line's whole as its bed is widened to the corridor, and each takes its share of the
    /// timber from the household's store: no more hours are worked than its timber allows. Track
    /// carries wagons only once it is whole.
    pub(super) fn way_work(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        way: PermanentId,
        hours: f64,
    ) {
        // A gas main is laid by its works' own work (M10b slice DY, fourth part).
        if ctx.land.gas.mains.iter().any(|m| m.id == way) {
            self.main_work(ctx, household, way, hours);
            return;
        }
        // And a line of current by its station's (M11a, fifth part).
        if ctx.land.wires.lines.iter().any(|l| l.id == way) {
            self.line_work(ctx, household, way, hours);
            return;
        }
        // And a sewer by its polity's households (ADR-0041 §1).
        if self.is_sewer(way) {
            self.sewer_work(ctx, household, way, hours);
            return;
        }
        // And a telegraph wire by its office's (M11c).
        if ctx.land.wires.telegraphs.iter().any(|t| t.id == way) {
            self.telegraph_work(ctx, household, way, hours);
            return;
        }
        // And a tip's covering by its polity's households (ADR-0038 §6's covering).
        if self.is_tip(way) {
            self.cover_work(ctx, household, way, hours);
            return;
        }
        let works = ctx.land_params.way_works;
        let cell_m = f64::from(ctx.map.cell_size_m);
        let day = ctx.now.day_index();
        let Some(w) = ctx.land.ways.list.iter_mut().find(|w| w.id == way) else {
            return;
        };
        // On track: the hours a square metre of its bed takes, and the timber an hour.
        let mut hours = hours;
        let mut timber = None;
        let mut rate_h_m2 = works.clear_h_m2;
        if let (Some(t), Some(p)) = (&w.track, ctx.land_params.track) {
            let cells: usize = w.segments.iter().map(|s| s.cells.len()).sum();
            let corridor = w.segments.first().map_or(0.0, |s| s.corridor_m);
            let area = cell_m * cells as f64 * f64::from(corridor - LAID_FROM_M);
            rate_h_m2 = f64::from(t.labour_h) / area.max(1e-6);
            let kg_h = f64::from(t.good_kg) / f64::from(t.labour_h).max(1e-6);
            let held = self
                .household(household)
                .map_or(0.0, |x| x.stores[p.good].max(0.0));
            // Timber short of the hours offered: it is all used when they are.
            let short = kg_h > 0.0 && held / kg_h < hours;
            if short {
                hours = held / kg_h;
            }
            timber = Some((p.good, kg_h, short.then_some(hours)));
        }
        let mut used = None;
        // A line of track made whole by this work: its first cell and its length, metres.
        let mut finished = None;
        // A polity's passing place cleared to its full width by this work: its first cell and
        // that width, metres.
        let mut cleared = None;
        // A polity's passing place cleared again after growing over (backlog D, fourteenth item):
        // its first cell.
        let mut cleared_again = None;
        // A household's long way for its carts cleared to a trail's tread (backlog D, fourteenth
        // item): its first cell and its length, metres.
        let mut approach = None;
        let tread = civ_land::carting::TRAIL_TREAD_M as f32;
        for s in &mut w.segments {
            let ours = match s.keeper {
                Keeper::Household(h) => h == household,
                Keeper::Polity(p) => self
                    .household(household)
                    .and_then(|x| self.polity_of(x.settlement?))
                    .is_some_and(|pi| self.polities[pi].id == p),
                Keeper::Nobody => false,
            };
            // Track is laid by its built width; cleared ground is cleared from its usable width,
            // so what has grown over since it was built is cleared again first (backlog D,
            // fourteenth item).
            let from = if timber.is_some() {
                s.built_m
            } else {
                s.usable_m.min(s.built_m)
            };
            if !ours || from + 1e-3 >= s.corridor_m {
                continue;
            }
            let area = laid_metres(ctx.map, s);
            let wider = (hours / rate_h_m2 / area.max(1e-6)) as f32;
            let before = s.built_m;
            let to = (from + wider).min(s.corridor_m);
            s.built_m = s.built_m.max(to);
            if timber.is_none() {
                s.usable_m = to;
            } else if s.built_m + 1e-3 >= s.corridor_m {
                s.usable_m = s.built_m;
            }
            s.kept = day;
            if timber.is_some() && before + 1e-3 < s.corridor_m && s.built_m + 1e-3 >= s.corridor_m
            {
                finished = s.cells.first().map(|&c| (c, area));
            }
            if timber.is_none()
                && matches!(s.keeper, Keeper::Polity(_))
                && before + 1e-3 < s.corridor_m
                && s.built_m + 1e-3 >= s.corridor_m
            {
                cleared = s.cells.first().map(|&c| (c, s.corridor_m));
            }
            if timber.is_none()
                && matches!(s.keeper, Keeper::Polity(_))
                && before + 1e-3 >= s.corridor_m
                && to + 1e-3 >= s.corridor_m
            {
                cleared_again = s.cells.first().copied();
            }
            // Long: as far as a village's walk from its hearth to its edge, the reach by which a
            // way's end lies by a settlement (`BY_SETTLEMENT_M`).
            let metres = area as f32;
            if timber.is_none()
                && matches!(s.keeper, Keeper::Household(_))
                && s.corridor_m <= tread + 1e-3
                && before + 1e-3 < s.corridor_m
                && s.built_m + 1e-3 >= s.corridor_m
                && metres >= civ_land::ways::BY_SETTLEMENT_M
            {
                approach = s.cells.first().map(|&c| (c, metres));
            }
            let took = f64::from(to - from) * area * rate_h_m2;
            used = Some((s.keeper, took.min(hours)));
            break;
        }
        let Some((keeper, took)) = used else {
            return;
        };
        if let Some((good, kg_h, short)) = timber
            && let Some(x) = self.household_mut(household)
        {
            let all = short.is_some_and(|h| took >= h * (1.0 - 1e-4));
            x.stores[good] = if all {
                0.0
            } else {
                (x.stores[good] - took * kg_h).max(0.0)
            };
        }
        ctx.land.ways.changed();
        if let Some((cell, length_m)) = approach {
            self.tell_approach_cleared(ctx, household, cell, length_m);
        }
        if let Some((cell, length_m)) = finished
            && let Some(who) = self.elder_of(household, ctx.now, ctx.params)
        {
            let settlement = self.household(household).and_then(|x| x.settlement);
            // A line laid together is the polity's, finished by whoever laid its last length
            // (M10b slice DX, third part).
            let sentence = if matches!(keeper, Keeper::Polity(_)) {
                format!(
                    "{} laid the last of the line of track laid together from the pit to the \
                     hearth, {length_m:.0} m, and wagons can run on it.",
                    self.name_of(who)
                )
            } else {
                format!(
                    "{}'s household finished laying its line of track, {length_m:.0} m, and wagons \
                     can run on it.",
                    self.name_of(who)
                )
            };
            let at = cell_centre(ctx.map, cell as usize);
            self.chronicle_push(
                ctx.now,
                ChronicleKind::LineLaid,
                vec![who],
                settlement,
                Some(at),
                0.0,
                sentence,
            );
        }
        if let Keeper::Polity(p) = keeper
            && let Some(pi) = self.polities.iter().position(|q| q.id == p)
            && let Some(law) = {
                // The law in force that names it, before one ended: a passing place cleared again
                // under a new law is named by both (backlog D, fourteenth item).
                let p = &self.polities[pi];
                let naming = || p.ways.iter().filter(|s| s.1.work == Some(way));
                naming()
                    .find(|s| {
                        p.laws
                            .iter()
                            .any(|l| l.id == s.0 && l.status == LawStatus::InForce)
                    })
                    .or_else(|| naming().next())
                    .map(|s| s.0)
            }
            && took > 0.0
        {
            self.polities[pi].give_to_way(law, household, took as f32);
            self.work_given.push((p, household, took));
            if let Some((cell, width_m)) = cleared {
                self.tell_passing_place_cleared(ctx, pi, household, cell, width_m);
            }
            if let Some(cell) = cleared_again
                && self.polities[pi]
                    .laws
                    .iter()
                    .any(|l| l.id == law && l.kind == PolicyKind::BuildWay)
            {
                self.tell_passing_place_cleared_again(ctx, pi, household, cell);
            }
        }
    }

    /// The chronicle's word that polity `pi`'s people cleared the passing place their gathering
    /// asked for at `cell` to its full width, `width_m`, with work of `household`'s finishing it
    /// (backlog D, sixth item): how far it is from the hearth, and that two carts pass there.
    fn tell_passing_place_cleared(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        household: PermanentId,
        cell: u32,
        width_m: f32,
    ) {
        let (settlement, village, at, from_hearth) = self.passing_place_where(ctx, pi, cell);
        let elder = self.elder_of(household, ctx.now, ctx.params);
        let by = elder.map_or_else(String::new, |e| {
            format!(", {}'s household finishing it", self.name_of(e))
        });
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Way,
            elder.into_iter().collect(),
            Some(settlement),
            Some(at),
            f64::from(WayStep::PassingPlaceCleared as u8),
            format!(
                "{village}'s people cleared the passing place their gathering agreed to{from_hearth}\
                 {by}: it is {width_m:.1} m wide, and two carts can pass there."
            ),
        );
    }

    /// Where polity `pi`'s passing place at `cell` lies, for the chronicle: the polity's seat,
    /// its village's name, the cell's centre, and its distance from the seat's hearth in words
    /// (", 1635 m from the hearth"; nothing where the seat is not found).
    fn passing_place_where(
        &self,
        ctx: &Ctx,
        pi: usize,
        cell: u32,
    ) -> (PermanentId, String, (f32, f32), String) {
        let settlement = self.polities[pi].settlement;
        let village = self.village_name(ctx, Some(settlement));
        let at = cell_centre(ctx.map, cell as usize);
        let from_hearth = ctx
            .land
            .settlements
            .iter()
            .find(|t| t.id == settlement)
            .map(|t| {
                let m = f64::from(at.0 - t.hearth_m.0).hypot(f64::from(at.1 - t.hearth_m.1));
                format!(", {m:.0} m from the hearth")
            })
            .unwrap_or_default();
        (settlement, village, at, from_hearth)
    }

    /// The chronicle's word that polity `pi`'s people found the passing place their gathering
    /// asked for at `cell` grown over, and asked each household its share of the `hours` clearing
    /// it again wants (backlog D, fourteenth item).
    fn tell_passing_place_overgrown(&mut self, ctx: &Ctx, pi: usize, cell: u32, hours: f64) {
        let (settlement, village, at, from_hearth) = self.passing_place_where(ctx, pi, cell);
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Way,
            Vec::new(),
            Some(settlement),
            Some(at),
            f64::from(WayStep::PassingPlaceOvergrown as u8),
            format!(
                "{village}'s people found the passing place their gathering agreed to grown \
                 over{from_hearth}: clearing it again wants {hours:.0} hours of work, each \
                 household asked its share."
            ),
        );
    }

    /// The chronicle's word that polity `pi`'s people cleared the passing place their gathering
    /// asked for at `cell` again after it grew over, with work of `household`'s finishing it
    /// (backlog D, fourteenth item).
    fn tell_passing_place_cleared_again(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        household: PermanentId,
        cell: u32,
    ) {
        let (settlement, village, at, from_hearth) = self.passing_place_where(ctx, pi, cell);
        let elder = self.elder_of(household, ctx.now, ctx.params);
        let by = elder.map_or_else(String::new, |e| {
            format!(", {}'s household finishing it", self.name_of(e))
        });
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Way,
            elder.into_iter().collect(),
            Some(settlement),
            Some(at),
            f64::from(WayStep::PassingPlaceClearedAgain as u8),
            format!(
                "{village}'s people cleared the passing place their gathering agreed to again\
                 {from_hearth}{by}: it had grown over, and two carts can pass there again."
            ),
        );
    }

    /// The chronicle's word that household `household` finished clearing the way it laid for its
    /// carts, `length_m` metres of ground from `cell` on (backlog D, fourteenth item): told only
    /// of a long one, as far as a village's walk from its hearth to its edge.
    fn tell_approach_cleared(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        cell: u32,
        length_m: f32,
    ) {
        let elder = self.elder_of(household, ctx.now, ctx.params);
        let who = elder.map_or_else(
            || "A household".to_owned(),
            |e| format!("{}'s household", self.name_of(e)),
        );
        let settlement = self.household(household).and_then(|x| x.settlement);
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Way,
            elder.into_iter().collect(),
            settlement,
            Some(cell_centre(ctx.map, cell as usize)),
            f64::from(WayStep::ApproachCleared as u8),
            format!(
                "{who} finished clearing the way it laid for its carts near home: {length_m:.0} m \
                 of ground cleared to a trail's tread, where its loaded carts dragged before."
            ),
        );
    }

    /// Polity `pi` looks over the passing places laws of its in force cleared (backlog D,
    /// fourteenth item; ADR-0029 §6: upkeep only by law; research 10-07 §1.8: routine work trims
    /// vegetation, and a public way with no labour obligation accumulates its backlog), at its
    /// review cadence as its sewers and wells: one whose cleared ground has grown over is worth
    /// clearing again where what its households still here reckoned it would spare them a year,
    /// when the law was proposed, over the years a passing place is reckoned to last, is more
    /// than clearing it again takes, at clearing's own rate. Then the clearing is asked as the
    /// first was: the law's work grows so that it is what all its households have given to it
    /// and the clearing still wanted, each household its equal share, and it is told. Asked
    /// once until done: as it is cleared again, what is given grows as what is wanted shrinks.
    pub(super) fn way_keeping_reviews(&mut self, ctx: &Ctx, pi: usize) {
        let polity = &self.polities[pi];
        if polity.ways.is_empty() || ctx.land.ways.list.is_empty() {
            return;
        }
        let works = ctx.land_params.way_works;
        let cell_m = f64::from(ctx.map.cell_size_m);
        // (law, the cell, the law's work asked, the hours clearing again wants)
        let mut asks: Vec<(PermanentId, u32, f64, f64)> = Vec::new();
        for (law, site) in &polity.ways {
            if !polity.laws.iter().any(|l| {
                l.id == *law && l.status == LawStatus::InForce && l.kind == PolicyKind::BuildWay
            }) {
                continue;
            }
            let Some(w) = ctx
                .land
                .ways
                .list
                .iter()
                .find(|w| Some(w.id) == site.work && w.track.is_none())
            else {
                continue;
            };
            let grown: Vec<&Segment> = w
                .segments
                .iter()
                .filter(|s| s.keeper == Keeper::Polity(polity.id) && s.grown_over())
                .collect();
            let wanted: f64 = grown
                .iter()
                .map(|s| {
                    f64::from(s.built_m - s.usable_m)
                        * cell_m
                        * s.cells.len() as f64
                        * works.clear_h_m2
                })
                .sum();
            let given = polity.way_given_all(*law);
            if wanted <= 0.0 || given + wanted <= site.labour_h + 1e-2 {
                continue;
            }
            let spared: f64 = polity
                .way_saves
                .iter()
                .filter(|s| s.0 == *law)
                .filter(|s| self.household(s.1).is_some_and(|x| !x.members.is_empty()))
                .map(|s| f64::from(s.2))
                .sum();
            if spared * works.passing_life_years <= wanted {
                continue;
            }
            let cell = grown
                .first()
                .and_then(|s| s.cells.first().copied())
                .unwrap_or(site.cell);
            asks.push((*law, cell, given + wanted, wanted));
        }
        for (law, cell, labour_h, hours) in asks {
            if let Some(s) = self.polities[pi].ways.iter_mut().find(|s| s.0 == law) {
                s.1.labour_h = labour_h;
            }
            self.tell_passing_place_overgrown(ctx, pi, cell, hours);
        }
    }

    /// Polity `pi` looks over the passing places its laws in force cleared now: for tests.
    #[doc(hidden)]
    pub fn way_keeping_reviews_for_tests(&mut self, ctx: &mut Ctx, pi: usize) {
        self.way_keeping_reviews(ctx, pi);
    }

    /// The chronicle's word that conveyance `what`, along route `cells` of `length_m` metres, was
    /// laid whole with work of `household`'s laying its last length (backlog D, twelfth item):
    /// where `law` is `Some(pi)`, the people of polity `pi` laid it under its law, from the works
    /// or station of household `source` where it runs from one; otherwise `household` laid it as
    /// its own, from its own (a telegraph wire to the office of household `source`, fifteenth
    /// item). The entry names the elder of `household`, carries the polity's seat or the
    /// household's settlement, and is placed at the route's far end.
    pub(super) fn tell_conveyance_laid(
        &mut self,
        ctx: &Ctx,
        what: Conveyance,
        household: PermanentId,
        (law, source): (Option<usize>, Option<PermanentId>),
        cells: &[u32],
        length_m: f64,
    ) {
        let (laying, thing, carries, from) = match what {
            Conveyance::Sewer => ("laying", "sewer", "homes beside it can drain to it", None),
            Conveyance::GasMain => (
                "laying",
                "gas main",
                "homes along it can take gas",
                Some("works"),
            ),
            Conveyance::LineOfCurrent => (
                "stringing",
                "line of current",
                "homes along it can be lit by wire",
                Some("station"),
            ),
            Conveyance::Telegraph => (
                "stringing",
                "telegraph wire",
                "the two offices can send messages along it",
                Some("office"),
            ),
        };
        let route = match from {
            None => "from among the homes to its outfall on the river".to_owned(),
            // A telegraph wire runs from its own office to another's, of another settlement.
            Some(from) if what == Conveyance::Telegraph => {
                let far = source.and_then(|h| self.household(h));
                let village = self.village_name(ctx, far.and_then(|x| x.settlement));
                far.and_then(|x| self.elder_of(x.id, ctx.now, ctx.params))
                    .map_or_else(
                        || format!("from its {from} to another {from} in {village}"),
                        |e| {
                            format!(
                                "from its {from} to the {from} of {}'s household in {village}",
                                self.name_of(e)
                            )
                        },
                    )
            }
            Some(from) => law
                .and(source)
                .and_then(|h| self.elder_of(h, ctx.now, ctx.params))
                .map_or_else(
                    || format!("from its {from}"),
                    |e| format!("from the {from} of {}'s household", self.name_of(e)),
                ),
        };
        let elder = self.elder_of(household, ctx.now, ctx.params);
        let (settlement, who) = match law {
            Some(pi) => {
                let settlement = self.polities[pi].settlement;
                let village = self.village_name(ctx, Some(settlement));
                let by = elder.map_or_else(String::new, |e| {
                    format!(", {}'s household {laying} its last length", self.name_of(e))
                });
                (
                    Some(settlement),
                    format!(
                        "{village}'s people finished {laying} the {thing} their gathering agreed \
                         to{by}"
                    ),
                )
            }
            None => (
                self.household(household).and_then(|x| x.settlement),
                format!(
                    "{} finished {laying} its {thing}",
                    elder.map_or_else(
                        || "A household".to_owned(),
                        |e| format!("{}'s household", self.name_of(e))
                    )
                ),
            ),
        };
        let place = cells.last().map(|&c| cell_centre(ctx.map, c as usize));
        self.chronicle_push(
            ctx.now,
            ChronicleKind::ConveyanceLaid,
            elder.into_iter().collect(),
            settlement,
            place,
            f64::from(what as u8),
            format!("{who}: it runs {length_m:.0} m {route}, and {carries}."),
        );
    }

    /// The way work `person` of household `household` may do by daylight, as
    /// [`Population::way_facts`] finds it: for tests.
    #[doc(hidden)]
    pub fn way_facts_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        person: PermanentId,
    ) -> Option<crate::decide::WayFacts> {
        let x = self.household(household)?;
        self.way_facts(ctx, x, person, false)
    }

    /// `hours` of work by someone of `household` on way `way`: for tests.
    #[doc(hidden)]
    pub fn way_work_for_tests(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        way: PermanentId,
        hours: f64,
    ) {
        self.way_work(ctx, household, way, hours);
    }
}
