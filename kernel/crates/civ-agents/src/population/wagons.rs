//! Wagons on a household's line (M10b slice DV, third part; ADR-0034 §3; the rail brief §1.1–§1.2):
//! a wagon is a record of the boat's shape standing at an end of a line of track. Someone digging
//! at a pit where their household's whole line runs from beside the pit to beside home, with a
//! made wagon of the line's gauge standing at either end, loads it rather than carrying what one
//! person carries: as much as the work digs, up to what one person pushes up the steepest rise
//! homeward ([`civ_land::rail::most_load`]). The loaded push home takes longer than the walk, and
//! that time comes out of the session's work; the wagon is left at the home end.
//!
//! The fourth part: lines and wagons by choice. On its day of the year a household where someone
//! knows how to make the wagon weighs a line from the pit it digs most to home: a session there
//! now brings home what one person carries, however long they dig, and with a wagon it would
//! bring what the work digs, so each dig day spares the share of its hours (the session and the
//! walk there and back) that carrying one person's load at a time costs. Where those hours over
//! the wagon's life come to more than laying the line and making the wagon take, its timber
//! reckoned at the household's own cost, it marks out the line and begins a wagon at its home
//! end; a household with a line and no wagon begins one once it holds the timber.

use super::*;
use crate::polity::PolicyKind;
use civ_land::carting::DOOR_LEG_M;
use civ_land::rail;
use civ_land::ways::{Keeper, RAIL};

/// Keyed-randomness purpose of a household's day of the year for weighing a line.
const PURPOSE_LINE_REVIEW: u64 = 0x6c69_6e65_7265_7677; // "linerevw"

/// What a line from a pit home would spare a household, as it reckons it at its review: the pit's
/// deposit, the line planned, the hours a year it would spare, and what laying it and making its
/// wagon take, hours (its timber at the household's own cost).
#[derive(Clone, Debug, PartialEq)]
pub struct LineReckoning {
    pub deposit: PermanentId,
    pub cells: Vec<u32>,
    pub track: civ_land::rail::Track,
    pub saves_h_year: f64,
    pub cost_h: f64,
}

/// How a household digs at the deposit it digs most, as its reviews reckon it: the deposit and
/// its pit's place, the dig days a year it holds there, a session's hours and what it digs an
/// hour, and the walk each way, hours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DigProfile {
    pub deposit: civ_land::deposits::Deposit,
    pub pit: (f32, f32),
    pub days_year: f64,
    pub session_h: f64,
    pub kg_h: f64,
    pub walk_h: f64,
}

/// A haul by wagon from a pit home: the wagon, the line's cell beside home, the most it carries
/// home, and the minutes the loaded push home takes beyond the walk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Haul {
    pub wagon: PermanentId,
    pub home_end: u32,
    pub load_kg: f64,
    pub extra_min: f64,
}

impl Population {
    /// Whether way `way` is a whole line household `household`, at home at `home`, may run its
    /// wagons on from a pit at `pit` home: one it keeps alone, or one a polity keeps that ends
    /// beside `hearth`, its settlement's hearth (M10b slice DX, third part), whose end there
    /// counts as home; serving wagons, one end within [`DOOR_LEG_M`] of the pit (any pit, where
    /// `None`) and the other of home. Whether homeward runs from its last cell to its first, and
    /// its cell beside home.
    pub(super) fn line_home(
        ctx: &Ctx,
        way: &civ_land::ways::Way,
        household: PermanentId,
        home: (f32, f32),
        hearth: Option<(f32, f32)>,
        pit: Option<(f32, f32)>,
    ) -> Option<(bool, u32)> {
        if !Self::laid_whole(way) {
            return None;
        }
        let home = if way
            .segments
            .iter()
            .all(|s| s.keeper == Keeper::Household(household))
        {
            home
        } else if way
            .segments
            .iter()
            .all(|s| matches!(s.keeper, Keeper::Polity(_)))
        {
            hearth?
        } else {
            return None;
        };
        Self::ends_by(ctx, way, home, pit)
    }

    /// Whether way `way` is a line laid whole: serving wagons, with its track, and every stretch
    /// laid as wide as it is to be.
    pub(super) fn laid_whole(way: &civ_land::ways::Way) -> bool {
        way.track.is_some()
            && way.modes & RAIL != 0
            && way
                .segments
                .iter()
                .all(|s| s.built_m + 1e-3 >= s.corridor_m)
    }

    /// The share of line `way`'s track not yet laid, 0 to 1: what is left of its bed's widening
    /// to the corridor, stretch by stretch by their cells, as its laying measures it
    /// ([`Population::way_work`]) and the observer shows it.
    pub(super) fn left_to_lay(way: &civ_land::ways::Way) -> f64 {
        let from = f64::from(super::way_works::LAID_FROM_M);
        let (left, whole) = way.segments.iter().fold((0.0, 0.0), |(l, w), s| {
            let n = s.cells.len() as f64;
            (
                l + n * (f64::from(s.corridor_m) - f64::from(s.built_m)).max(0.0),
                w + n * (f64::from(s.corridor_m) - from).max(0.0),
            )
        });
        if whole > 0.0 {
            (left / whole).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Whether cell `cell`'s centre lies within [`DOOR_LEG_M`] of `at`.
    fn by(ctx: &Ctx, cell: u32, at: (f32, f32)) -> bool {
        let c = cell_centre(ctx.map, cell as usize);
        f64::from((c.0 - at.0).hypot(c.1 - at.1)) <= DOOR_LEG_M
    }

    /// Whether way `way` runs from beside a pit at `pit` (any pit, where `None`) to beside
    /// `home`, each end within [`DOOR_LEG_M`]: whether homeward runs from its last cell to its
    /// first, and its cell beside home.
    fn ends_by(
        ctx: &Ctx,
        way: &civ_land::ways::Way,
        home: (f32, f32),
        pit: Option<(f32, f32)>,
    ) -> Option<(bool, u32)> {
        let at_pit = |cell: u32| pit.is_none_or(|p| Self::by(ctx, cell, p));
        let (first, last) = way.ends()?;
        // Homeward is first to last when the first end lies by the pit.
        if at_pit(first) && Self::by(ctx, last, home) {
            Some((false, last))
        } else if at_pit(last) && Self::by(ctx, first, home) {
            Some((true, first))
        } else {
            None
        }
    }

    /// The haul household `household`, at home at `home` (metres), its settlement's hearth at
    /// `hearth`, could make by wagon from a pit at `pit` home, if any: along a line it may run
    /// its wagons on ([`Population::line_home`]), with a made wagon of its own of the line's gauge
    /// standing at either end. The first such line, in the order lines were begun.
    pub(super) fn wagon_haul(
        ctx: &Ctx,
        household: PermanentId,
        home: (f32, f32),
        hearth: Option<(f32, f32)>,
        pit: (f32, f32),
    ) -> Option<Haul> {
        if ctx.land.wagons.list.is_empty() {
            return None;
        }
        let walk = ctx.params.nav.tobler_ms(0.0);
        let cell_m = f64::from(ctx.map.cell_size_m);
        for way in &ctx.land.ways.list {
            let Some((back, home_end)) =
                Self::line_home(ctx, way, household, home, hearth, Some(pit))
            else {
                continue;
            };
            let Some(track) = &way.track else {
                continue;
            };
            let Some((first, last)) = way.ends() else {
                continue;
            };
            let Some((wagon, def)) = ctx.land.wagons.made_of(household).find_map(|w| {
                let def = ctx.catalog.vehicles.get(usize::from(w.vehicle))?;
                (def.is_wagon()
                    && !ctx.land.runs.aboard(w.id)
                    && (w.at == first || w.at == last)
                    && (def.gauge_m - f64::from(track.gauge_m)).abs() < 1e-3)
                    .then_some((w.id, def))
            }) else {
                continue;
            };
            let cells: Vec<u32> = way
                .segments
                .iter()
                .flat_map(|s| s.cells.iter().copied())
                .collect();
            let runs = rail::runs(&cells, ctx.map.width, cell_m);
            let load_kg = rail::most_load(
                &track.bed,
                &runs,
                back,
                def.tare_kg,
                def.payload_kg,
                def.rail_resistance,
                def.pull_n,
            );
            let Some(push_s) = rail::push_seconds(
                &track.bed,
                &runs,
                &def.rail_wheels(load_kg, walk),
                def.rail_resistance,
                back,
            ) else {
                continue;
            };
            let walk_s = runs.iter().sum::<f64>() / walk.max(1e-6);
            return Some(Haul {
                wagon,
                home_end,
                load_kg,
                extra_min: ((push_s - walk_s) / 60.0).max(0.0),
            });
        }
        None
    }

    /// The wagon the content makes, if any: the first rail vehicle with no engine.
    pub(super) fn wagon_vehicle(ctx: &Ctx) -> Option<usize> {
        ctx.catalog
            .vehicles
            .iter()
            .position(crate::params::VehicleDef::is_wagon)
    }

    /// Households whose day of the year it is weigh a line from a pit home (M10b slice DV, fourth
    /// part); none where the land lays no track or the content has no wagon.
    pub(super) fn line_reviews(&mut self, ctx: &mut Ctx, day: i64) {
        if ctx.land_params.track.is_none() || ctx.land.deposits.is_empty() {
            return;
        }
        let Some(vehicle) = Self::wagon_vehicle(ctx) else {
            return;
        };
        let due: Vec<PermanentId> = self
            .households
            .iter()
            .map(|(_, x)| x.id)
            .filter(|h| {
                Rng64::from_key(&[ctx.seed, PURPOSE_LINE_REVIEW, h.get()]).next_u64()
                    % DAYS_PER_YEAR as u64
                    == day.rem_euclid(DAYS_PER_YEAR) as u64
            })
            .collect();
        for h in due {
            self.review_line(ctx, h, vehicle);
        }
    }

    /// Household `household` weighs a line now, whatever its day of the year: for tests.
    #[doc(hidden)]
    pub fn review_line_for_tests(&mut self, ctx: &mut Ctx, household: PermanentId) {
        if let Some(vehicle) = Self::wagon_vehicle(ctx) {
            self.review_line(ctx, household, vehicle);
        }
    }

    /// What a line home from the pit household `household` digs most would spare it, as
    /// [`Population::review_line`] reckons it: for tests.
    #[doc(hidden)]
    pub fn line_reckoning_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<LineReckoning> {
        self.line_reckoning(ctx, household, Self::wagon_vehicle(ctx)?)
    }

    /// Household `household` weighs a line of vehicle `vehicle`'s gauge from the pit it digs most
    /// to home, if one of it knows how to make the wagon: with a line it keeps and no wagon, it
    /// begins one; with none, it marks out the line and begins its wagon where the hours the line
    /// would spare over the wagon's life are more than it and the wagon take.
    fn review_line(&mut self, ctx: &mut Ctx, household: PermanentId, vehicle: usize) {
        let Some(x) = self.household(household) else {
            return;
        };
        let Some(def) = ctx.catalog.vehicles.get(vehicle) else {
            return;
        };
        if x.members.is_empty()
            || def
                .technique
                .is_some_and(|t| !self.household_knows(&x.members, t))
        {
            return;
        }
        // A line of its own is one it keeps alone that ends beside its home (backlog D,
        // eighteenth item): one it took from a household that is no more, running to that
        // household's home, is no line home, and leaves it to weigh one of its own.
        let home = x.home;
        if let Some(line) = ctx
            .land
            .ways
            .list
            .iter()
            .find(|w| Self::line_of_its_own(ctx, w, household, home))
        {
            let home_end = line
                .ends()
                .map(|(a, b)| if Self::by(ctx, b, home) { b } else { a });
            if let Some(home_end) = home_end
                && ctx.land.wagons.of(household).next().is_none()
            {
                let saves = self
                    .line_reckoning(ctx, household, vehicle)
                    .map_or(0.0, |r| r.saves_h_year);
                self.begin_wagon(ctx, household, vehicle, home_end, saves);
                return;
            }
            // With its line and wagons, an engine where it knows how and one would repay itself
            // (M10b slice DW, fourth part), and its timetable set from the freight its trains
            // brought (slice DX, second part).
            self.review_locomotive(ctx, household);
            self.review_timetable(ctx, household);
            return;
        }
        // A line its polity laid from the pit it digs most to the hearth (M10b slice DX, third
        // part): no line of its own beside it, but a wagon of its own on it where the hours the
        // wagon spares over its life are more than it takes.
        if let Some((home_end, saves_h_year, cost_h)) = self.public_wagon(ctx, household, vehicle) {
            if ctx.land.wagons.of(household).next().is_none() {
                if saves_h_year * ctx.params.valuation.durable_years(def.life_years) > cost_h {
                    self.begin_wagon(ctx, household, vehicle, home_end, saves_h_year);
                }
                return;
            }
            // With its wagons on the line, an engine of its own there, and its timetable, as on
            // a line of its own.
            self.review_locomotive(ctx, household);
            self.review_timetable(ctx, household);
            return;
        }
        // A line nobody holds any more from the pit it digs most to beside its home (backlog D,
        // eighteenth item), laid whole or still being laid (backlog D: a line nobody is left to
        // finish): taken up, with what stands on it, rather than another laid beside it, and a
        // wagon begun on it where none stands there; the rest of its track is then its own to lay.
        if let Some((way, home_end, saves_h_year)) =
            self.nobodys_line(ctx, household, vehicle, None)
        {
            self.take_up_line(ctx, household, way, home_end, saves_h_year);
            if ctx.land.wagons.of(household).next().is_none() {
                self.begin_wagon(ctx, household, vehicle, home_end, saves_h_year);
            }
            return;
        }
        let Some(r) = self.line_reckoning(ctx, household, vehicle) else {
            return;
        };
        if r.saves_h_year * ctx.params.valuation.durable_years(def.life_years) <= r.cost_h {
            return;
        }
        let Some(params) = ctx.land_params.track else {
            return;
        };
        let home_end = *r.cells.last().expect("a line has cells");
        Self::lay_line(
            ctx,
            Keeper::Household(household),
            r.cells,
            r.track,
            params.shoulder_m,
        );
        self.begin_wagon(ctx, household, vehicle, home_end, r.saves_h_year);
    }

    /// Whether way `w` is a line household `household` keeps alone that ends beside its home at
    /// `home` (within the door leg): its line home, as its review counts it (backlog D,
    /// eighteenth item).
    fn line_of_its_own(
        ctx: &Ctx,
        w: &civ_land::ways::Way,
        household: PermanentId,
        home: (f32, f32),
    ) -> bool {
        w.modes & RAIL != 0
            && w.segments
                .iter()
                .all(|s| s.keeper == Keeper::Household(household))
            && w.ends()
                .is_some_and(|(a, b)| Self::by(ctx, a, home) || Self::by(ctx, b, home))
    }

    /// The line still being laid of household `from`, no more, that household `heir`, which its
    /// people joined, would take up at its line review as it stands now (backlog D,
    /// twenty-eighth item): where one of it knows how to make the wagon, it has no line home of
    /// its own and no wagon of its own to put on its polity's line from the pit it digs most, and
    /// the line runs from that pit to beside its home and its rest repays it
    /// ([`Population::nobodys_line`]): its id and the hours a year a wagon on it would spare.
    fn heir_takes_line(
        &self,
        ctx: &Ctx,
        heir: PermanentId,
        from: PermanentId,
        vehicle: usize,
    ) -> Option<(PermanentId, f64)> {
        let x = self.household(heir)?;
        let def = ctx.catalog.vehicles.get(vehicle)?;
        if x.members.is_empty()
            || def
                .technique
                .is_some_and(|t| !self.household_knows(&x.members, t))
        {
            return None;
        }
        let home = x.home;
        if ctx
            .land
            .ways
            .list
            .iter()
            .any(|w| Self::line_of_its_own(ctx, w, heir, home))
            || self.public_wagon(ctx, heir, vehicle).is_some()
        {
            return None;
        }
        let (way, _, saves_h_year) = self.nobodys_line(ctx, heir, vehicle, Some(from))?;
        Some((way, saves_h_year))
    }

    /// Household `household`'s settlement's hearth, if it has a settlement.
    pub(super) fn hearth_of(ctx: &Ctx, x: &Household) -> Option<(f32, f32)> {
        let s = x.settlement?;
        ctx.land
            .settlements
            .iter()
            .find(|y| y.id == s)
            .map(|y| y.hearth_m)
    }

    /// What a wagon of vehicle `vehicle` of household `household`'s own would spare it a year and
    /// take, on a line a polity keeps from the pit it digs most to its settlement's hearth (M10b
    /// slice DX, third part), if there is one of the wagon's gauge: the line's cell by the
    /// hearth, the hours a year spared (as [`Population::line_reckoning`] reckons them, on that
    /// line) and the wagon's labour and timber at the household's own cost, hours.
    fn public_wagon(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        vehicle: usize,
    ) -> Option<(u32, f64, f64)> {
        let x = self.household(household)?;
        let def = ctx.catalog.vehicles.get(vehicle)?;
        let params = ctx.land_params.track?;
        let hearth = Self::hearth_of(ctx, x)?;
        let p = self.dig_profile(ctx, household)?;
        let (way, back, home_end) = ctx.land.ways.list.iter().find_map(|w| {
            let polity = w
                .segments
                .iter()
                .all(|s| matches!(s.keeper, Keeper::Polity(_)));
            let gauge = w
                .track
                .as_ref()
                .is_some_and(|t| (def.gauge_m - f64::from(t.gauge_m)).abs() < 1e-3);
            if !polity || !gauge {
                return None;
            }
            let (back, home_end) =
                Self::line_home(ctx, w, household, x.home, Some(hearth), Some(p.pit))?;
            Some((w, back, home_end))
        })?;
        let track = way.track.as_ref()?;
        let cells: Vec<u32> = way
            .segments
            .iter()
            .flat_map(|s| s.cells.iter().copied())
            .collect();
        let runs = rail::runs(&cells, ctx.map.width, f64::from(ctx.map.cell_size_m));
        let load = rail::most_load(
            &track.bed,
            &runs,
            back,
            def.tare_kg,
            def.payload_kg,
            def.rail_resistance,
            def.pull_n,
        );
        let carry = ctx.params.household.carry_kg;
        let by_wagon = load.min(p.kg_h * p.session_h);
        if by_wagon <= carry {
            return None;
        }
        let saves_h_year = p.days_year * (p.session_h + 2.0 * p.walk_h) * (1.0 - carry / by_wagon);
        let timber_h = self
            .own_costs_of(ctx, x)
            .get(params.good)
            .copied()
            .flatten()?;
        Some((
            home_end,
            saves_h_year,
            def.labour_h + def.material_kg * timber_h,
        ))
    }

    /// What a line of vehicle `vehicle`'s gauge from the pit household `household` digs most to
    /// its home would spare it a year and take, if there is such a pit and line: the dig days a
    /// year it holds there, each spared the share of the session and its walks that carrying one
    /// person's load costs, at what a wagon would bring (what a session digs, no more than the
    /// line's steepest rise homeward lets one person push), against the line's and the wagon's
    /// labour and timber at the household's own cost.
    fn line_reckoning(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        vehicle: usize,
    ) -> Option<LineReckoning> {
        let x = self.household(household)?;
        let def = ctx.catalog.vehicles.get(vehicle)?;
        let params = ctx.land_params.track?;
        let DigProfile {
            deposit: d,
            pit,
            days_year,
            session_h,
            kg_h,
            walk_h,
        } = self.dig_profile(ctx, household)?;
        let ruling = push_ruling(def);
        let (pit_cell, home_cell) = (
            cell_of(ctx.map, pit) as u32,
            cell_of(ctx.map, x.home) as u32,
        );
        let (cells, track) = Self::plan_line(ctx, pit_cell, home_cell, def.gauge_m as f32, ruling)?;
        let runs = rail::runs(&cells, ctx.map.width, f64::from(ctx.map.cell_size_m));
        let load = rail::most_load(
            &track.bed,
            &runs,
            false,
            def.tare_kg,
            def.payload_kg,
            def.rail_resistance,
            def.pull_n,
        );
        let carry = ctx.params.household.carry_kg;
        let by_wagon = load.min(kg_h * session_h);
        if by_wagon <= carry {
            return None;
        }
        let saves_h_year = days_year * (session_h + 2.0 * walk_h) * (1.0 - carry / by_wagon);
        let timber_h = self
            .own_costs_of(ctx, x)
            .get(params.good)
            .copied()
            .flatten()?;
        let cost_h = f64::from(track.labour_h)
            + def.labour_h
            + (f64::from(track.good_kg) + def.material_kg) * timber_h;
        Some(LineReckoning {
            deposit: d.id,
            cells,
            track,
            saves_h_year,
            cost_h,
        })
    }

    /// Where the settlement's people could lay a line together (M10b slice DX, third part), if
    /// anywhere: from a pit at a deposit two or more of its households dig to beside its hearth,
    /// where someone of it knows how to make the wagon and none of its polity's lines is being
    /// laid. Each digging household is reckoned to spare a year its dig days' share of a session
    /// and its walks that carrying one person's load costs, at what a wagon would bring, less its
    /// own wagon's labour and timber over the wagon's life; the deposit chosen is the one whose
    /// pooled hours spared over a wagon's life most exceed the line's labour and timber. As a
    /// passing place: the pit's cell, the line's labour, a wagon's life, what it spares each of
    /// those households, and the settlement's households who would share its work.
    pub(crate) fn public_line(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        households: &[PermanentId],
    ) -> Option<super::way_works::PublicWay> {
        let params = ctx.land_params.track?;
        if ctx.land.deposits.is_empty()
            || !ctx
                .catalog
                .policies
                .iter()
                .any(|d| d.kind == PolicyKind::BuildLine)
        {
            return None;
        }
        let vehicle = Self::wagon_vehicle(ctx)?;
        let def = ctx.catalog.vehicles.get(vehicle)?;
        let ours: Vec<&Household> = households
            .iter()
            .filter_map(|&h| self.household(h))
            .filter(|x| x.settlement == Some(settlement) && !x.members.is_empty())
            .collect();
        if !ours.iter().any(|x| {
            def.technique
                .is_none_or(|t| self.household_knows(&x.members, t))
        }) {
            return None;
        }
        // One line at a time: none of the polity's being laid.
        if let Some(pi) = self.polity_of(settlement) {
            let p = self.polities[pi].id;
            if ctx.land.ways.list.iter().any(|w| {
                w.segments
                    .iter()
                    .any(|s| s.keeper == Keeper::Polity(p) && s.built_m + 1e-3 < s.corridor_m)
            }) {
                return None;
            }
        }
        let hearth = ctx
            .land
            .settlements
            .iter()
            .find(|y| y.id == settlement)?
            .hearth_m;
        let hearth_cell = cell_of(ctx.map, hearth) as u32;
        let toward = (f64::from(hearth.0), f64::from(hearth.1));
        let day = ctx.now.day_index();
        let half = ctx.params.places.use_half_life_days;
        let carry = ctx.params.household.carry_kg;
        let ruling = push_ruling(def);
        let side = ctx.params.digging.pit_side_m;
        let pace = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor;
        let mut best: Option<(f64, super::way_works::PublicWay)> = None;
        for d in &ctx.land.deposits {
            let diggers: Vec<(&Household, f64)> = ours
                .iter()
                .filter_map(|x| {
                    let u = self
                        .uses
                        .held(x.id, crate::uses::Place::Deposit(d.id), day, half)?;
                    let n = crate::uses::per_year(f64::from(u.days), half);
                    (n > 0.0).then_some((*x, n))
                })
                .collect();
            if diggers.len() < 2 {
                continue;
            }
            let good = usize::from(d.body.good);
            let Some(act) = ctx
                .catalog
                .activities
                .iter()
                .find(|a| a.behavior == Behavior::Dig && a.digs == Some(good))
            else {
                continue;
            };
            let Some(pit) = super::digging::dig_place(ctx.land, ctx.map, d, toward, side) else {
                continue;
            };
            let pit_cell = cell_of(ctx.map, pit) as u32;
            // Not where a line already runs from beside the pit.
            if ctx.land.ways.list.iter().any(|w| {
                w.modes & RAIL != 0
                    && w.ends().is_some_and(|(a, b)| {
                        [a, b].iter().any(|&c| {
                            let at = cell_centre(ctx.map, c as usize);
                            f64::from((at.0 - pit.0).hypot(at.1 - pit.1)) <= DOOR_LEG_M
                        })
                    })
            }) {
                continue;
            }
            let Some((cells, track)) =
                Self::plan_line(ctx, pit_cell, hearth_cell, def.gauge_m as f32, ruling)
            else {
                continue;
            };
            let runs = rail::runs(&cells, ctx.map.width, f64::from(ctx.map.cell_size_m));
            let load = rail::most_load(
                &track.bed,
                &runs,
                false,
                def.tare_kg,
                def.payload_kg,
                def.rail_resistance,
                def.pull_n,
            );
            let rates =
                super::digging::rates(ctx.land_params, &d.body, ctx.params.digging.h_per_m3);
            let kg_h = super::digging::dig_kg_per_hour(&d.body, rates);
            let session_h = f64::from(act.max_minutes) / 60.0;
            let by_wagon = load.min(kg_h * session_h);
            if by_wagon <= carry {
                continue;
            }
            // Timber at the cheapest any of the diggers can have it.
            let Some(timber_h) = diggers
                .iter()
                .filter_map(|(x, _)| {
                    self.own_costs_of(ctx, x)
                        .get(params.good)
                        .copied()
                        .flatten()
                })
                .reduce(f64::min)
            else {
                continue;
            };
            let wagon_year = (def.labour_h + def.material_kg * timber_h)
                / ctx.params.valuation.durable_years(def.life_years).max(1.0);
            let mut saves: Vec<(PermanentId, f64)> = diggers
                .iter()
                .filter_map(|(x, days)| {
                    let walk_h = f64::from((pit.0 - x.home.0).hypot(pit.1 - x.home.1))
                        / pace.max(1e-6)
                        / 3600.0;
                    let s =
                        days * (session_h + 2.0 * walk_h) * (1.0 - carry / by_wagon) - wagon_year;
                    (s > 0.0).then_some((x.id, s))
                })
                .collect();
            if saves.len() < 2 {
                continue;
            }
            saves.sort_unstable_by_key(|s| s.0);
            let line = super::way_works::PublicWay {
                cell: pit_cell,
                labour_h: f64::from(track.labour_h),
                life: ctx.params.valuation.durable_years(def.life_years),
                saves,
                households: ours.len(),
            };
            let net = line.pooled_net_h() - f64::from(track.good_kg) * timber_h;
            if net > 0.0 && best.as_ref().is_none_or(|(b, _)| net > *b) {
                best = Some((net, line));
            }
        }
        best.map(|b| b.1)
    }

    /// Where the settlement's people could lay a line together, as its pit's cell, the line's
    /// labour and what it would spare each household a year: for tests.
    #[doc(hidden)]
    #[allow(clippy::type_complexity)]
    pub fn public_line_for_tests(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
    ) -> Option<(u32, f64, Vec<(PermanentId, f64)>)> {
        let mut households: Vec<PermanentId> = self.households.iter().map(|(_, x)| x.id).collect();
        households.sort_unstable();
        self.public_line(ctx, settlement, &households)
            .map(|p| (p.cell, p.labour_h, p.saves))
    }

    /// The line law `law` of polity `pi` passed names is marked out at once from its pit to
    /// beside the hearth, the polity's (M10b slice DX, third part), its track planned as the
    /// settlement's people would lay it now.
    pub(super) fn begin_public_line(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        let Some(params) = ctx.land_params.track else {
            return;
        };
        let polity = &self.polities[pi];
        let Some(site) = polity
            .ways
            .iter()
            .find(|s| s.0 == law)
            .map(|s| s.1)
            .filter(|s| s.work.is_none())
        else {
            return;
        };
        let (polity_id, settlement) = (polity.id, polity.settlement);
        let Some(hearth) = ctx
            .land
            .settlements
            .iter()
            .find(|y| y.id == settlement)
            .map(|y| y.hearth_m)
        else {
            return;
        };
        let Some(def) = Self::wagon_vehicle(ctx).and_then(|v| ctx.catalog.vehicles.get(v)) else {
            return;
        };
        let (gauge, ruling) = (def.gauge_m as f32, push_ruling(def));
        let hearth_cell = cell_of(ctx.map, hearth) as u32;
        let Some((cells, track)) = Self::plan_line(ctx, site.cell, hearth_cell, gauge, ruling)
        else {
            return;
        };
        let id = Self::lay_line(
            ctx,
            Keeper::Polity(polity_id),
            cells,
            track,
            params.shoulder_m,
        );
        if let Some(s) = self.polities[pi].ways.iter_mut().find(|s| s.0 == law) {
            s.1.work = Some(id);
        }
    }

    /// The line law `law` of polity `pi` passed names is marked out: for tests.
    #[doc(hidden)]
    pub fn begin_public_line_for_tests(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        self.begin_public_line(ctx, pi, law);
    }

    /// How household `household` digs at the deposit it digs most, by its dig days a year, if
    /// it digs anywhere: the pit's place there, a session's hours (the dig activity's longest),
    /// what it digs an hour, and the walk from home, hours at off-trail pace.
    pub(super) fn dig_profile(&self, ctx: &Ctx, household: PermanentId) -> Option<DigProfile> {
        let x = self.household(household)?;
        let day = ctx.now.day_index();
        let half = ctx.params.places.use_half_life_days;
        // The deposit it digs most, by its dig days a year.
        let (d, days_year) = ctx
            .land
            .deposits
            .iter()
            .filter_map(|d| {
                let u = self
                    .uses
                    .held(household, crate::uses::Place::Deposit(d.id), day, half)?;
                Some((*d, crate::uses::per_year(f64::from(u.days), half)))
            })
            .filter(|(_, n)| *n > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.id.cmp(&a.0.id)))?;
        let good = usize::from(d.body.good);
        let act = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Dig && a.digs == Some(good))?;
        let toward = x
            .settlement
            .and_then(|s| ctx.land.settlements.iter().find(|y| y.id == s))
            .map_or((f64::from(x.home.0), f64::from(x.home.1)), |y| {
                (f64::from(y.hearth_m.0), f64::from(y.hearth_m.1))
            });
        let side = ctx.params.digging.pit_side_m;
        let pit = super::digging::dig_place(ctx.land, ctx.map, &d, toward, side)?;
        let rates = super::digging::rates(ctx.land_params, &d.body, ctx.params.digging.h_per_m3);
        let kg_h = super::digging::dig_kg_per_hour(&d.body, rates);
        let session_h = f64::from(act.max_minutes) / 60.0;
        let pace = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor;
        let walk_h =
            f64::from((pit.0 - x.home.0).hypot(pit.1 - x.home.1)) / pace.max(1e-6) / 3600.0;
        Some(DigProfile {
            deposit: d,
            pit,
            days_year,
            session_h,
            kg_h,
            walk_h,
        })
    }

    /// Whether the rail vehicle `w` is of the gauge `gauge_m` and a wagon (not an engine).
    fn wagon_of_gauge(ctx: &Ctx, w: &civ_land::boats::Boat, gauge_m: f32) -> bool {
        ctx.catalog
            .vehicles
            .get(usize::from(w.vehicle))
            .is_some_and(|d| d.is_wagon() && (d.gauge_m - f64::from(gauge_m)).abs() < 1e-3)
    }

    /// The line nobody holds any more that household `household` would take up for a wagon of
    /// vehicle `vehicle`, if any (backlog D, eighteenth item; research 08-09 §1.2: what nobody
    /// holds any more is taken up by first use, and a claim is made by the investment): a line
    /// of the wagon's gauge whose every stretch a household that is no more kept, running from
    /// beside the pit it digs most to beside its home, laid whole or still being laid. It is
    /// weighed as a line of its own is ([`Population::line_reckoning`]), on what is left to do:
    /// the hours a year a wagon on it would spare over the wagon's life against the labour and
    /// timber of the track not yet laid (none on a line laid whole) and of the wagon, at its own
    /// cost, the wagon's nothing where a made wagon nobody holds stands at an end of it; the
    /// track already laid is no cost of its (08-09 §1.3's investment rule weighs what is still to
    /// be spent). The first such line, in the order lines were begun, of the household `of` where
    /// one is named: its id, its cell beside home and the hours a year it would spare.
    fn nobodys_line(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        vehicle: usize,
        of: Option<PermanentId>,
    ) -> Option<(PermanentId, u32, f64)> {
        let x = self.household(household)?;
        let def = ctx.catalog.vehicles.get(vehicle)?;
        let params = ctx.land_params.track?;
        let p = self.dig_profile(ctx, household)?;
        let carry = ctx.params.household.carry_kg;
        let gone = |k: Keeper| {
            matches!(k, Keeper::Household(g) if self.household(g).is_none()
                && of.is_none_or(|o| o == g))
        };
        for way in &ctx.land.ways.list {
            let Some(track) = &way.track else {
                continue;
            };
            let keeper = way.segments.first().map(|s| s.keeper);
            if way.modes & RAIL == 0
                || !keeper.is_some_and(gone)
                || way.segments.iter().any(|s| Some(s.keeper) != keeper)
                || (def.gauge_m - f64::from(track.gauge_m)).abs() >= 1e-3
            {
                continue;
            }
            let Some((back, home_end)) = Self::ends_by(ctx, way, x.home, Some(p.pit)) else {
                continue;
            };
            let Some((first, last)) = way.ends() else {
                continue;
            };
            let cells: Vec<u32> = way
                .segments
                .iter()
                .flat_map(|s| s.cells.iter().copied())
                .collect();
            let runs = rail::runs(&cells, ctx.map.width, f64::from(ctx.map.cell_size_m));
            let load = rail::most_load(
                &track.bed,
                &runs,
                back,
                def.tare_kg,
                def.payload_kg,
                def.rail_resistance,
                def.pull_n,
            );
            let by_wagon = load.min(p.kg_h * p.session_h);
            if by_wagon <= carry {
                continue;
            }
            let saves_h_year =
                p.days_year * (p.session_h + 2.0 * p.walk_h) * (1.0 - carry / by_wagon);
            let standing = ctx.land.wagons.list.iter().any(|w| {
                w.made()
                    && self.household(w.owner).is_none()
                    && (w.at == first || w.at == last)
                    && Self::wagon_of_gauge(ctx, w, track.gauge_m)
            });
            // What is left of its track to lay (backlog D: a line still being laid nobody is
            // left to finish), and the wagon unless one stands there made.
            let left = if Self::laid_whole(way) {
                0.0
            } else {
                Self::left_to_lay(way)
            };
            let (labour_h, timber_kg) = (
                left * f64::from(track.labour_h) + if standing { 0.0 } else { def.labour_h },
                left * f64::from(track.good_kg) + if standing { 0.0 } else { def.material_kg },
            );
            let cost_h = if timber_kg > 0.0 {
                let Some(timber_h) = self
                    .own_costs_of(ctx, x)
                    .get(params.good)
                    .copied()
                    .flatten()
                else {
                    continue;
                };
                labour_h + timber_kg * timber_h
            } else {
                labour_h
            };
            if saves_h_year * ctx.params.valuation.durable_years(def.life_years) > cost_h {
                return Some((way.id, home_end, saves_h_year));
            }
        }
        None
    }

    /// Household `household` takes up line `way`, which nobody holds any more (backlog D,
    /// eighteenth item): it keeps every stretch, and the wagons and engines standing at its ends
    /// whose household is no more, made or being made, are its own, with any run of theirs; each
    /// wagon is reckoned to spare it `saves_h_year`, what its review found a wagon there would
    /// (the reckoning of the household that made it was that household's, and a line still being
    /// laid is weighed for its laying by its wagon's). It is told in the chronicle, placed at
    /// `home_end`, its end beside the household's home.
    fn take_up_line(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        way: PermanentId,
        home_end: u32,
        saves_h_year: f64,
    ) {
        let cell_m = f64::from(ctx.map.cell_size_m);
        let land = &mut *ctx.land;
        let Some(w) = land.ways.list.iter_mut().find(|w| w.id == way) else {
            return;
        };
        let was = w.segments.first().and_then(|s| match s.keeper {
            Keeper::Household(g) => Some(g),
            _ => None,
        });
        for s in &mut w.segments {
            s.keeper = Keeper::Household(household);
        }
        let ends = w.ends();
        let length_m = cell_m * w.segments.iter().map(|s| s.cells.len()).sum::<usize>() as f64;
        let laid = (!Self::laid_whole(w)).then(|| 1.0 - Self::left_to_lay(w));
        land.ways.changed();
        let taken: Vec<PermanentId> = match ends {
            Some((first, last)) => land
                .wagons
                .list
                .iter()
                .filter(|v| (v.at == first || v.at == last) && self.household(v.owner).is_none())
                .map(|v| v.id)
                .collect(),
            None => Vec::new(),
        };
        Self::rail_vehicles_to(land, &taken, household);
        for v in land
            .wagons
            .list
            .iter_mut()
            .filter(|v| taken.contains(&v.id))
        {
            if ctx
                .catalog
                .vehicles
                .get(usize::from(v.vehicle))
                .is_some_and(crate::params::VehicleDef::is_wagon)
            {
                v.saves_h_year = saves_h_year as f32;
            }
        }
        self.tell_line_taken_up(ctx, household, &taken, length_m, laid, home_end, was);
    }

    /// The chronicle's word that household `household` took up a line of track of `length_m`
    /// nobody was left to keep, with rail vehicles `taken` (backlog D, nineteenth item): its
    /// elder, the line's length, and what stood at its ends, wagons and engines, made or half
    /// made ("Runa's household took up a line of track nobody was left to keep, 140 m from a pit
    /// to its home, with a wagon and an engine, one half made, standing at its ends."); placed at
    /// `home_end`, the line's end beside its home. Whose it had been (`was`, the household no
    /// more) is said where it is kept (backlog D, twenty-third item). A line still being laid,
    /// `laid` the share of it laid, is one nobody was left to finish, and says how much of it was
    /// laid ("…, 140 m from a pit to its home, 40% laid, with nothing standing on it.").
    #[allow(clippy::too_many_arguments)]
    fn tell_line_taken_up(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        taken: &[PermanentId],
        length_m: f64,
        laid: Option<f64>,
        home_end: u32,
        was: Option<PermanentId>,
    ) {
        let (mut wagons, mut engines, mut half) = (0usize, 0usize, 0usize);
        for v in ctx
            .land
            .wagons
            .list
            .iter()
            .filter(|v| taken.contains(&v.id))
        {
            match ctx.catalog.vehicles.get(usize::from(v.vehicle)) {
                Some(d) if d.is_wagon() => wagons += 1,
                _ => engines += 1,
            }
            if !v.made() {
                half += 1;
            }
        }
        let count = |n: usize, what: &str| match n {
            0 => None,
            1 => Some(format!(
                "{} {what}",
                if what == "engine" { "an" } else { "a" }
            )),
            n => Some(format!("{n} {what}s")),
        };
        let stock: Vec<String> = [count(wagons, "wagon"), count(engines, "engine")]
            .into_iter()
            .flatten()
            .collect();
        let total = wagons + engines;
        let stood = if total == 0 {
            "with nothing standing on it".to_owned()
        } else {
            let half = match (half, total) {
                (0, _) => String::new(),
                (1, 1) => ", half made".to_owned(),
                (h, t) if h == t => ", all half made".to_owned(),
                (1, _) => ", one half made".to_owned(),
                (h, _) => format!(", {h} half made"),
            };
            format!("with {}{half}, standing at its ends", stock.join(" and "))
        };
        let elder = self.elder_of(household, ctx.now, ctx.params);
        let who = elder.map_or_else(
            || "A household".to_owned(),
            |e| format!("{}'s household", self.name_of(e)),
        );
        let settlement = self.household(household).and_then(|x| x.settlement);
        let at = cell_centre(ctx.map, home_end as usize);
        self.chronicle_push(
            ctx.now,
            ChronicleKind::LineTakenUp,
            elder.into_iter().collect(),
            settlement,
            Some(at),
            total as f64,
            {
                let (left, laid) = match laid {
                    Some(l) => ("finish", format!(", {:.0}% laid", (l * 100.0).floor())),
                    None => ("keep", String::new()),
                };
                match was.map(|g| self.had_been(g)).unwrap_or_default() {
                    had if had.is_empty() => format!(
                        "{who} took up a line of track nobody was left to {left}, {length_m:.0} m \
                         from a pit to its home{laid}, {stood}."
                    ),
                    had => format!(
                        "{who} took up a line of track{had}, which nobody was left to {left}, \
                         {length_m:.0} m from a pit to its home{laid}, {stood}."
                    ),
                }
            },
        );
    }

    /// Rail vehicles `ids` are household `to`'s, with the runs their engines are on.
    fn rail_vehicles_to(land: &mut civ_land::Land, ids: &[PermanentId], to: PermanentId) {
        if ids.is_empty() {
            return;
        }
        for v in land.wagons.list.iter_mut().filter(|v| ids.contains(&v.id)) {
            v.owner = to;
        }
        land.wagons.changed();
        let mut runs = false;
        for r in land
            .runs
            .list
            .iter_mut()
            .filter(|r| ids.contains(&r.engine))
        {
            r.owner = to;
            runs = true;
        }
        if runs {
            land.runs.changed();
        }
    }

    /// Household `from` is no more and its people joined household `to` (backlog D, eighteenth
    /// item): where `to` lives in the settlement `from` lived in (`near`), every line `from` kept
    /// alone and laid whole passes to `to`, as the ways it keeps do ([`Population::works_pass`]),
    /// and so do `from`'s wagons and engines standing at an end of one, made or being made, with
    /// the runs they are on; a line still being laid passes with them where `to` would take it up
    /// as it stands (backlog D, twenty-eighth item: from the pit it digs most to beside its home,
    /// its rest repaying it), its wagons reckoned at what they would spare `to`, and else stays
    /// `from`'s, as a way being widened does, with what stands on it. Its wagons and engines on a line `to` may run its own on (its
    /// polity's, ending by the hearth) pass too, as its carts do; to a household of another
    /// settlement, only those made and standing at an end of such a line, since a line is fixed
    /// and a rail vehicle goes nowhere off it. The goods aboard went with its loads in transit.
    pub(super) fn lines_pass(
        &mut self,
        ctx: &mut Ctx,
        (from, to): (PermanentId, PermanentId),
        near: bool,
    ) {
        let Some((home, hearth)) = self
            .household(to)
            .map(|x| (x.home, Self::hearth_of(ctx, x)))
        else {
            return;
        };
        let mut passed: Vec<PermanentId> = Vec::new();
        if near {
            for w in ctx.land.ways.list.iter_mut().filter(|w| {
                Self::laid_whole(w)
                    && w.segments
                        .iter()
                        .all(|s| s.keeper == Keeper::Household(from))
            }) {
                for s in &mut w.segments {
                    s.keeper = Keeper::Household(to);
                }
                passed.push(w.id);
            }
            // A line still being laid passes where the heir would take it up as it stands (backlog
            // D, twenty-eighth item): from the pit it digs most to beside its home, its rest
            // repaying it; else it stays `from`'s, for whoever takes it up by first use.
            let mut reckoned: Vec<(PermanentId, f64)> = Vec::new();
            if let Some(vehicle) = Self::wagon_vehicle(ctx) {
                while let Some((way, saves_h_year)) = self.heir_takes_line(ctx, to, from, vehicle) {
                    let Some(w) = ctx.land.ways.list.iter_mut().find(|w| w.id == way) else {
                        break;
                    };
                    for s in &mut w.segments {
                        s.keeper = Keeper::Household(to);
                    }
                    passed.push(way);
                    reckoned.push((way, saves_h_year));
                }
            }
            if !passed.is_empty() {
                ctx.land.ways.changed();
            }
            Self::reckon_passed_wagons(ctx, from, &reckoned);
        }
        let on_line = |v: &civ_land::boats::Boat| {
            ctx.land.ways.list.iter().any(|w| {
                w.ends().is_some_and(|(a, b)| v.at == a || v.at == b)
                    && (passed.contains(&w.id)
                        || Self::line_home(ctx, w, to, home, hearth, None).is_some())
            })
        };
        let ids: Vec<PermanentId> = ctx
            .land
            .wagons
            .list
            .iter()
            .filter(|v| v.owner == from && (near || v.made()) && on_line(v))
            .map(|v| v.id)
            .collect();
        Self::rail_vehicles_to(ctx.land, &ids, to);
    }

    /// The wagons of household `from` standing at an end of each line still being laid that
    /// passed to its heir, `reckoned` with the hours a year a wagon on it would spare the heir,
    /// are reckoned so (backlog D, twenty-eighth item), as a line taken up reckons its wagons:
    /// they pass with it in [`Population::lines_pass`].
    fn reckon_passed_wagons(ctx: &mut Ctx, from: PermanentId, reckoned: &[(PermanentId, f64)]) {
        if reckoned.is_empty() {
            return;
        }
        let ends: Vec<((u32, u32), f64)> = reckoned
            .iter()
            .filter_map(|&(way, saves)| {
                let w = ctx.land.ways.list.iter().find(|w| w.id == way)?;
                Some((w.ends()?, saves))
            })
            .collect();
        let catalog = ctx.catalog;
        for v in ctx.land.wagons.list.iter_mut().filter(|v| v.owner == from) {
            let wagon = catalog
                .vehicles
                .get(usize::from(v.vehicle))
                .is_some_and(crate::params::VehicleDef::is_wagon);
            if let Some(&(_, saves)) = ends.iter().find(|((a, b), _)| v.at == *a || v.at == *b)
                && wagon
            {
                v.saves_h_year = saves as f32;
            }
        }
    }

    /// Household `household` begins a wagon of vehicle `vehicle` at cell `at`, the home end of its
    /// line, if it holds the wagon's timber: taken from its store as it is begun, as a cart's is,
    /// the wagon then made by the household's work on it. An engine is begun the same way, at the
    /// line's pit end and of its iron (M10b slice DW, fourth part).
    pub(super) fn begin_wagon(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        vehicle: usize,
        at: u32,
        saves_h_year: f64,
    ) {
        let Some(def) = ctx.catalog.vehicles.get(vehicle) else {
            return;
        };
        let (g, kg, labour_h) = (def.good, def.material_kg, def.labour_h);
        let Some(x) = self.household_mut(household) else {
            return;
        };
        if x.stores.get(g).copied().unwrap_or(0.0) < kg {
            return;
        }
        x.stores[g] -= kg;
        x.flows.add(Flow::Used, g, kg);
        let id = ctx.ids.allocate();
        let day = ctx.now.day_index();
        ctx.land.wagons.list.push(civ_land::boats::Boat {
            id,
            vehicle: vehicle as u16,
            owner: household,
            at,
            made: day,
            wear: 0.0,
            labour_h: labour_h as f32,
            work_h: 0.0,
            saves_h_year: saves_h_year as f32,
            crew: (0, 0),
        });
        ctx.land.wagons.changed();
    }

    /// Someone of household `household`, at home at `home`, their settlement's hearth at `hearth`
    /// and digging toward `toward`, digs `minutes` at deposit `deposit` at `eff` of a capable adult's rate: carrying
    /// home what one person carries, or by the household's wagon on its line from the pit
    /// ([`Population::wagon_haul`]) as much as the work digs up to the wagon's load, its loaded
    /// push's extra minutes taken from the work, the wagon then standing at the line's home end.
    /// Where the household's engine works the line from the pit (M10b slice DW, third part), what
    /// the work digs goes onto its wagons there instead, up to the room left on the train
    /// (`consignments` being what is aboard). Returns the kilograms brought, and the wagon loaded
    /// and the kilograms put on it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn dig_and_bring(
        ctx: &mut Ctx,
        consignments: &[crate::consignments::Consignment],
        household: PermanentId,
        home: (f32, f32),
        hearth: Option<(f32, f32)>,
        toward: (f64, f64),
        deposit: PermanentId,
        minutes: f64,
        eff: f64,
    ) -> (f64, Option<(PermanentId, f64)>) {
        let carry = ctx.params.household.carry_kg;
        let pit = ctx
            .land
            .deposits
            .iter()
            .find(|d| d.id == deposit)
            .copied()
            .and_then(|d| {
                let side = ctx.params.digging.pit_side_m;
                super::digging::dig_place(ctx.land, ctx.map, &d, toward, side)
            });
        if let Some((wagon, room)) =
            pit.and_then(|pit| Self::engine_room(ctx, consignments, household, home, hearth, pit))
        {
            let effort_h = minutes / 60.0 * eff;
            let kg = super::digging::dig_at(ctx, household, toward, deposit, effort_h, room);
            return (0.0, Some((wagon, kg)));
        }
        // Another household's train from this pit to beside home carries it for freight (M10b
        // slice DX, first part), where what comes home after the freight is more than its own
        // wagon or a carry brings.
        if let Some(pit) = pit
            && let Some((_, wagon, room)) =
                Self::freight_room(ctx, consignments, household, home, hearth, pit)
            && let Some(d) = ctx.land.deposits.iter().find(|d| d.id == deposit)
        {
            let rates =
                super::digging::rates(ctx.land_params, &d.body, ctx.params.digging.h_per_m3);
            let kg_h = super::digging::dig_kg_per_hour(&d.body, rates);
            let own = Self::wagon_haul(ctx, household, home, hearth, pit)
                .filter(|h| h.load_kg > carry)
                .map_or(carry, |h| {
                    h.load_kg
                        .min(kg_h * (minutes - h.extra_min).max(0.0) / 60.0 * eff)
                });
            let effort_h = minutes / 60.0 * eff;
            if room.min(kg_h * effort_h) * (1.0 - super::trains::FREIGHT_SHARE) > own {
                let kg = super::digging::dig_at(ctx, household, toward, deposit, effort_h, room);
                return (0.0, Some((wagon, kg)));
            }
        }
        // A line's pit station, its train away, takes the digging to wait for it (M10b slice DX,
        // second part), where what comes home after any freight is more than the household's
        // own wagon or a carry brings.
        if let Some(pit) = pit
            && let Some((keeper, way, room)) =
                Self::station_room(ctx, consignments, home, hearth, pit)
            && let Some(d) = ctx.land.deposits.iter().find(|d| d.id == deposit)
        {
            let rates =
                super::digging::rates(ctx.land_params, &d.body, ctx.params.digging.h_per_m3);
            let kg_h = super::digging::dig_kg_per_hour(&d.body, rates);
            let own = Self::wagon_haul(ctx, household, home, hearth, pit)
                .filter(|h| h.load_kg > carry)
                .map_or(carry, |h| {
                    h.load_kg
                        .min(kg_h * (minutes - h.extra_min).max(0.0) / 60.0 * eff)
                });
            let effort_h = minutes / 60.0 * eff;
            let share = if keeper == household {
                0.0
            } else {
                super::trains::FREIGHT_SHARE
            };
            if room.min(kg_h * effort_h) * (1.0 - share) > own {
                let kg = super::digging::dig_at(ctx, household, toward, deposit, effort_h, room);
                return (0.0, Some((way, kg)));
            }
        }
        let haul = pit
            .and_then(|pit| Self::wagon_haul(ctx, household, home, hearth, pit))
            .filter(|h| h.load_kg > carry);
        let Some(h) = haul else {
            let kg = super::digging::dig_at(
                ctx,
                household,
                toward,
                deposit,
                minutes / 60.0 * eff,
                carry,
            );
            return (kg, None);
        };
        let effort_h = (minutes - h.extra_min).max(0.0) / 60.0 * eff;
        let kg = super::digging::dig_at(ctx, household, toward, deposit, effort_h, h.load_kg);
        if kg > carry
            && let Some(w) = ctx.land.wagons.list.iter_mut().find(|w| w.id == h.wagon)
        {
            w.at = h.home_end;
            ctx.land.wagons.changed();
        }
        (kg, None)
    }

    /// Someone of household `household` digs `minutes` at deposit `deposit` at a capable adult's
    /// rate, as a session of digging would, what they dig onto a train loaded as the session
    /// would load it: for tests. Returns the kilograms brought home by hand or by wagon.
    #[doc(hidden)]
    pub fn dig_and_bring_for_tests(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        deposit: PermanentId,
        minutes: f64,
    ) -> f64 {
        let Some(x) = self.household(household) else {
            return 0.0;
        };
        let home = x.home;
        let hearth = x
            .settlement
            .and_then(|s| ctx.land.settlements.iter().find(|y| y.id == s))
            .map(|y| y.hearth_m);
        let toward = hearth.map_or((0.0, 0.0), |h| (f64::from(h.0), f64::from(h.1)));
        let (kg, loaded) = Self::dig_and_bring(
            ctx,
            &self.consignments,
            household,
            home,
            hearth,
            toward,
            deposit,
            minutes,
            1.0,
        );
        let good = ctx
            .land
            .deposits
            .iter()
            .find(|d| d.id == deposit)
            .map(|d| usize::from(d.body.good));
        if let (Some((wagon, kg)), Some(good)) = (loaded, good) {
            self.load_wagon(ctx, household, wagon, good, kg);
        }
        kg
    }

    /// Gives household `household` a made wagon of vehicle `vehicle` standing at cell `at`: for
    /// tests (wagons are made by choice in a later part).
    #[doc(hidden)]
    pub fn add_wagon_for_tests(
        ctx: &mut Ctx,
        household: PermanentId,
        vehicle: usize,
        at: u32,
    ) -> PermanentId {
        let id = ctx.ids.allocate();
        let day = ctx.now.day_index();
        ctx.land.wagons.list.push(civ_land::boats::Boat {
            id,
            vehicle: vehicle as u16,
            owner: household,
            at,
            made: day,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        ctx.land.wagons.changed();
        id
    }
}

/// The steepest grade a full wagon of `def` is pushed up by one person, and no gentler than a
/// pusher holds it back on.
fn push_ruling(def: &crate::params::VehicleDef) -> f64 {
    (def.pull_n / ((def.tare_kg + def.payload_kg) * civ_land::carting::G) - def.rail_resistance)
        .clamp(0.0005, def.brake_grade.max(0.0005))
}
