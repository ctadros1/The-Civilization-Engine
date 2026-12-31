//! Where a cart can bring a harvest home from (slice B23a; research 10-07 §1.2, §2.4): a
//! settlement's travel field for its carts, from its hearth over the ground that takes their
//! wheels; and the ground a way would have to be eased over for a cart to come from farther.
//!
//! **Loads.** A cart may go with less than it holds (10-07 §1.2: "reduce loads"): the field is
//! worked out for each share of a full load in [`LOADS`], and a trip takes the load that brings
//! most for its time. The cart goes out empty and comes home loaded, each at its own pull and
//! grade.
//!
//! **Easing.** Where the ground does not take the wheels, or is steeper than the load climbs, a
//! way is laid a trail's tread wide: over open ground straight, over steep ground across the slope
//! at [`crate::carting::EASED_GRADE`], so many times as long as that takes
//! ([`crate::carting::eased_m`]). A cut into the hill for a tread so narrow is less earth than the
//! levelling its clearing already counts up to a slope of about 25 %, so easing costs the clearing
//! of the longer way and nothing more. Water is crossed only by a deck that is there.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, BinaryHeap};

use civ_core::hash::FastMap;
use civ_world::WATER_LAND;

use crate::carting::{DOOR_LEG_M, Open, Terrain, Wheels, eased_m};

/// The shares of its full load a cart is weighed at.
pub const LOADS: [f64; 4] = [1.0, 0.75, 0.5, 0.25];

/// A cart's trip to a field and home again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trip {
    /// What it brings home, kilograms.
    pub load_kg: f64,
    /// Out empty and home loaded, seconds.
    pub seconds: f64,
}

impl Trip {
    /// Seconds a kilogram brought home.
    fn per_kg(&self) -> f64 {
        self.seconds / self.load_kg.max(1e-9)
    }

    /// The one that takes less time a kilogram; `self` where they take the same.
    pub fn better(self, other: Trip) -> Trip {
        if other.per_kg() < self.per_kg() {
            other
        } else {
            self
        }
    }
}

/// A cart's travel over the ground as it lies, with one load.
#[derive(Clone, Debug, PartialEq)]
struct Loaded {
    load_kg: f64,
    /// Seconds a metre of the leg between a door or a field and the ground the cart goes on.
    leg_s_m: f64,
    /// Seconds home to the hearth, by cell.
    home: FastMap<u32, f64>,
    /// The cells it reaches from the hearth with that load: whose door it can be brought to.
    out: FastMap<u32, f64>,
}

/// A settlement's travel field for a cart: from its hearth over the ground that takes the wheels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HaulField {
    loads: Vec<Loaded>,
    /// Seconds from the hearth to each cell, empty.
    empty: FastMap<u32, f64>,
    empty_leg_s_m: f64,
}

/// The cells near `at` whose centres lie within a door's leg of it ([`DOOR_LEG_M`]), ascending,
/// with the metres to each.
pub fn cells_near(terrain: &Terrain, at: (f32, f32)) -> Vec<(u32, f64)> {
    let cell_m = terrain.cell_m;
    let reach = (DOOR_LEG_M / cell_m).ceil() as i64 + 1;
    let (cx, cy) = (
        (f64::from(at.0) / cell_m).floor() as i64,
        (f64::from(at.1) / cell_m).floor() as i64,
    );
    let (w, h) = (i64::from(terrain.width), i64::from(terrain.height));
    let mut out = Vec::new();
    for y in (cy - reach).max(0)..=(cy + reach).min(h - 1) {
        for x in (cx - reach).max(0)..=(cx + reach).min(w - 1) {
            let centre = ((x as f64 + 0.5) * cell_m, (y as f64 + 0.5) * cell_m);
            let d = (centre.0 - f64::from(at.0)).hypot(centre.1 - f64::from(at.1));
            if d <= DOOR_LEG_M {
                out.push(((y * w + x) as u32, d));
            }
        }
    }
    out
}

/// Seconds a metre at a trail's resistance on the level, as [`crate::Land::cart_way`] pushes a
/// cart from a door; without end where `wheels` cannot be pulled there.
fn leg_s_m(wheels: &Wheels) -> f64 {
    wheels
        .speed(wheels.trail_c, 0.0)
        .filter(|&v| v > 0.0)
        .map_or(f64::INFINITY, |v| 1.0 / v)
}

impl HaulField {
    /// The field from `hearth` (metres) over `terrain`, whose cells take the wheels as
    /// `resistance` says, for each of `loads` (kilograms, and the wheels under them) and for the
    /// cart `empty`.
    pub fn new(
        terrain: &Terrain,
        resistance: &dyn Fn(u32) -> Option<f64>,
        hearth: (f32, f32),
        loads: &[(f64, Wheels)],
        empty: &Wheels,
    ) -> HaulField {
        let near = cells_near(terrain, hearth);
        let from = |s_m: f64| -> Vec<(u32, f64)> {
            near.iter()
                .filter(|&&(c, _)| s_m.is_finite() && resistance(c).is_some())
                .map(|&(c, m)| (c, m * s_m))
                .collect()
        };
        let empty_leg_s_m = leg_s_m(empty);
        HaulField {
            loads: loads
                .iter()
                .map(|(kg, w)| {
                    let s_m = leg_s_m(w);
                    let seeds = from(s_m);
                    Loaded {
                        load_kg: *kg,
                        leg_s_m: s_m,
                        home: terrain.reach(w, resistance, &seeds, true),
                        out: terrain.reach(w, resistance, &seeds, false),
                    }
                })
                .collect(),
            empty: terrain.reach(empty, resistance, &from(empty_leg_s_m), false),
            empty_leg_s_m,
        }
    }

    /// Whether the cart comes to a door with load number `i` of those it was worked out for,
    /// `door` being the cells near it ([`cells_near`]).
    pub fn to_door(&self, i: usize, door: &[(u32, f64)]) -> bool {
        self.loads
            .get(i)
            .is_some_and(|l| door.iter().any(|(c, _)| l.out.contains_key(c)))
    }

    /// The trip for load number `i` to a field and home again over the ground as it lies, `field`
    /// being the cells near the field's middle; `None` where no way takes it there and back.
    pub fn trip(&self, i: usize, field: &[(u32, f64)]) -> Option<Trip> {
        self.trip_with(i, field, || self.out_s(field))
    }

    /// Seconds from the hearth out empty to a field, `field` being the cells near its middle;
    /// `None` where no way takes the cart there.
    fn out_s(&self, field: &[(u32, f64)]) -> Option<f64> {
        field
            .iter()
            .filter_map(|(c, m)| Some(self.empty.get(c)? + m * self.empty_leg_s_m))
            .min_by(f64::total_cmp)
    }

    /// [`Self::trip`], the seconds out ([`Self::out_s`]) given by `out`.
    fn trip_with(
        &self,
        i: usize,
        field: &[(u32, f64)],
        out: impl Fn() -> Option<f64>,
    ) -> Option<Trip> {
        let l = self.loads.get(i)?;
        let home = field
            .iter()
            .filter_map(|(c, m)| Some(l.home.get(c)? + m * l.leg_s_m))
            .min_by(f64::total_cmp)?;
        Some(Trip {
            load_kg: l.load_kg,
            seconds: home + out()?,
        })
    }

    /// The best trip to a field and home to a door over the ground as it lies: of the loads that
    /// come to both, the one that takes least time a kilogram.
    pub fn best_trip(&self, field: &[(u32, f64)], door: &[(u32, f64)]) -> Option<Trip> {
        // The way out is empty whatever comes home.
        let out = OnceCell::new();
        (0..self.loads.len())
            .filter(|&i| self.to_door(i, door))
            .filter_map(|i| self.trip_with(i, field, || *out.get_or_init(|| self.out_s(field))))
            .reduce(Trip::better)
    }
}

/// What the least ways out from a hearth are weighed by ([`Terrain::ease_tree`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EaseCosts {
    /// Trips there and back a way would serve over the years it is reckoned to last.
    pub trips: f64,
    /// Hours of work a metre of a way a trail's tread wide takes.
    pub work_h_m: f64,
    /// The most hours a way is worth to anyone: ways that cost more are not looked for.
    pub most_h: f64,
}

/// A figure for each cell of the ground a search comes to, `none` elsewhere: held by runs of
/// cells, so that only the ground it comes to takes room.
#[derive(Clone, Debug, PartialEq)]
struct Cells<T> {
    runs: Vec<Option<Box<[T]>>>,
    none: T,
}

impl<T: Copy> Cells<T> {
    /// Cells to a run.
    const RUN: usize = 256;

    /// Over ground of `cells` cells.
    fn new(cells: usize, none: T) -> Cells<T> {
        Cells {
            runs: vec![None; cells.div_ceil(Self::RUN)],
            none,
        }
    }

    fn get(&self, c: u32) -> T {
        let c = c as usize;
        match self.runs.get(c / Self::RUN) {
            Some(Some(run)) => run[c % Self::RUN],
            _ => self.none,
        }
    }

    /// Nothing is held of a cell beyond the ground.
    fn set(&mut self, c: u32, v: T) {
        let c = c as usize;
        let none = self.none;
        if let Some(run) = self.runs.get_mut(c / Self::RUN) {
            run.get_or_insert_with(|| vec![none; Self::RUN].into())[c % Self::RUN] = v;
        }
    }
}

/// How a cell lies for a cart, as far as a search has asked.
#[derive(Clone, Copy)]
enum Lies {
    Unasked,
    /// No way goes there.
    Closed,
    /// It does not take the wheels, and a way may be laid there.
    Open,
    /// It takes the wheels, at this rolling resistance.
    Takes(f64),
}

/// The ways out from a hearth that cost least, in the hours carts take on them over the years and
/// the hours of easing what they cannot go on as it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct EaseTree {
    /// By cell: the hours to it, without end where none was worth finding, and the cell before it
    /// on the way out (itself at the hearth).
    at: Cells<(f64, u32)>,
}

impl EaseTree {
    /// The way home from the cells `near` a field or a door, cheapest first cell: its cells from
    /// there to the hearth, and the metres to its first; `None` where none was worth finding.
    pub fn way_from(&self, near: &[(u32, f64)]) -> Option<(Vec<u32>, f64)> {
        let (_, end, metres) = near
            .iter()
            .map(|&(c, m)| (self.at.get(c).0, c, m))
            .filter(|(h, _, _)| h.is_finite())
            .min_by(|a, b| {
                a.0.total_cmp(&b.0)
                    .then(a.2.total_cmp(&b.2))
                    .then(a.1.cmp(&b.1))
            })?;
        let mut cells = vec![end];
        let mut c = end;
        loop {
            let (_, before) = self.at.get(c);
            if before == c {
                break;
            }
            cells.push(before);
            c = before;
        }
        Some((cells, metres))
    }
}

/// A way for a cart, eased where the ground does not take it.
#[derive(Clone, Debug, PartialEq)]
pub struct Eased {
    /// Along it loaded, and back empty, seconds.
    pub seconds: f64,
    /// The cells of it to be laid, in runs of neighbouring cells along the way.
    pub runs: Vec<Vec<u32>>,
}

impl Terrain<'_> {
    /// The metres from cell `a` to its neighbour `b`, centre to centre.
    fn step_m(&self, a: u32, b: u32) -> f64 {
        let w = i64::from(self.width);
        let (dx, dy) = (
            i64::from(a) % w - i64::from(b) % w,
            i64::from(a) / w - i64::from(b) / w,
        );
        self.cell_m * ((dx * dx + dy * dy) as f64).sqrt()
    }

    /// The metres of way laid over `cells`, a run of neighbouring cells: between their centres
    /// across the slope ([`eased_m`]), and half a cell beyond at each end.
    pub fn laid_m(&self, cells: &[u32]) -> f64 {
        if cells.is_empty() {
            return 0.0;
        }
        self.cell_m
            + cells
                .windows(2)
                .map(|p| {
                    let m = self.step_m(p[0], p[1]);
                    let rise = self.height(p[1]).unwrap_or(0.0) - self.height(p[0]).unwrap_or(0.0);
                    eased_m(m, rise).unwrap_or(m)
                })
                .sum::<f64>()
    }

    /// The seconds `wheels` take from the nearest of `from` (cells, and the seconds each begins
    /// at) to every cell they reach, over the cells `resistance` says take them; `toward`, from
    /// every cell they come from to the nearest of `from`.
    pub fn reach(
        &self,
        wheels: &Wheels,
        resistance: &dyn Fn(u32) -> Option<f64>,
        from: &[(u32, f64)],
        toward: bool,
    ) -> FastMap<u32, f64> {
        let mut best: FastMap<u32, f64> = FastMap::default();
        let mut heap = BinaryHeap::new();
        for &(cell, seconds) in from {
            if best.get(&cell).is_none_or(|&b| seconds < b) {
                best.insert(cell, seconds);
                heap.push(Open { seconds, cell });
            }
        }
        while let Some(Open { seconds, cell }) = heap.pop() {
            if best.get(&cell).is_some_and(|&b| seconds > b) {
                continue;
            }
            let Some(here) = resistance(cell) else {
                continue;
            };
            for (next, metres) in self.steps(cell, resistance) {
                // No step takes less than no time: one come to as soon is not come to sooner.
                if best.get(&next).is_some_and(|&b| b <= seconds) {
                    continue;
                }
                let Some(there) = resistance(next) else {
                    continue;
                };
                let (a, b) = ((cell, here), (next, there));
                let step = if toward {
                    self.step_s(wheels, b, a, metres)
                } else {
                    self.step_s(wheels, a, b, metres)
                };
                let Some(s) = step.map(|s| seconds + s) else {
                    continue;
                };
                if best.get(&next).is_none_or(|&b| s < b) {
                    best.insert(next, s);
                    heap.push(Open {
                        seconds: s,
                        cell: next,
                    });
                }
            }
        }
        best
    }

    /// The ways out from the cells `from` near a hearth that cost least by `costs`, for a cart that
    /// comes home as `loaded` and goes out as `empty`: over the cells `resistance` says take it as
    /// they lie, and over dry ground `open` says a way may be laid on, eased. Ties go to the lower
    /// cell, so they are the same every run.
    pub fn ease_tree(
        &self,
        (loaded, empty): (&Wheels, &Wheels),
        resistance: &dyn Fn(u32) -> Option<f64>,
        open: &dyn Fn(u32) -> bool,
        from: &[(u32, f64)],
        costs: EaseCosts,
    ) -> EaseTree {
        let way = loaded.way_c;
        let ground = self.width as usize * self.height as usize;
        // Each cell is asked after from all its neighbours: its ground is looked up once.
        let asked = RefCell::new(Cells::new(ground, Lies::Unasked));
        let lies = |c: u32| {
            let known = asked.borrow().get(c);
            if !matches!(known, Lies::Unasked) {
                return known;
            }
            let found = match resistance(c) {
                Some(r) => Lies::Takes(r),
                None if open(c) => Lies::Open,
                None => Lies::Closed,
            };
            asked.borrow_mut().set(c, found);
            found
        };
        let takes = |c: u32| match lies(c) {
            Lies::Takes(r) => Some(r),
            _ => None,
        };
        let goes = |c: u32| match lies(c) {
            Lies::Takes(r) => Some(r),
            Lies::Open => Some(way),
            Lies::Unasked | Lies::Closed => None,
        };
        let hours = |s: f64| s * costs.trips / 3600.0;
        let leg = leg_s_m(loaded) + leg_s_m(empty);
        let mut at = Cells::new(ground, (f64::INFINITY, 0));
        let mut heap = BinaryHeap::new();
        for &(cell, metres) in from {
            let h = hours(metres * leg);
            if h <= costs.most_h && goes(cell).is_some() {
                at.set(cell, (h, cell));
                heap.push(Open { seconds: h, cell });
            }
        }
        while let Some(Open { seconds: h, cell }) = heap.pop() {
            if h > at.get(cell).0 {
                continue;
            }
            for (next, metres) in self.steps(cell, &goes) {
                // No step costs less than nothing: one come to for as little is not bettered.
                if at.get(next).0 <= h {
                    continue;
                }
                let (here, there) = (takes(cell), takes(next));
                // Home loaded from the farther cell, out empty to it.
                let there_and_back = |ca: f64, cb: f64, eased: bool| {
                    let home = self.step_over(loaded, (next, cb), (cell, ca), metres, eased)?;
                    let out = self.step_over(empty, (cell, ca), (next, cb), metres, eased)?;
                    Some(home + out)
                };
                let lies = here.zip(there).and_then(|(ca, cb)| {
                    there_and_back(ca, cb, self.is_eased(cell) && self.is_eased(next))
                });
                // What does not take the wheels is laid straight over the ground to the cell beside
                // it that does, where a cart can go so; elsewhere the whole step is eased.
                let straight = || {
                    if here.is_none() == there.is_none() {
                        return None;
                    }
                    let s = there_and_back(here.unwrap_or(way), there.unwrap_or(way), false)?;
                    Some(hours(s) + 0.5 * metres * costs.work_h_m)
                };
                let eased = || {
                    let along = self.eased_step_m(cell, next, metres)?;
                    Some(hours(there_and_back(way, way, true)?) + along * costs.work_h_m)
                };
                let step = lies.map(hours).or_else(straight).or_else(eased);
                let Some(total) = step.map(|s| h + s).filter(|&t| t <= costs.most_h) else {
                    continue;
                };
                if total < at.get(next).0 {
                    at.set(next, (total, cell));
                    heap.push(Open {
                        seconds: total,
                        cell: next,
                    });
                }
            }
        }
        EaseTree { at }
    }

    /// The metres an eased way goes from cell `a` to its neighbour `b`, `metres` off, both dry
    /// ground; `None` where it is too steep to ease, or one is water.
    fn eased_step_m(&self, a: u32, b: u32, metres: f64) -> Option<f64> {
        let dry = |c: u32| self.water.get(c as usize) == Some(&WATER_LAND);
        if !dry(a) || !dry(b) {
            return None;
        }
        eased_m(metres, self.height(b)? - self.height(a)?)
    }

    /// The way over `cells` for a cart that goes along it as `loaded` and back as `empty`: as it
    /// lies where the ground takes them, with `laid` laid already, and eased elsewhere; what is to
    /// be laid, and the seconds along it and back once it is. `None` where part of it is too steep
    /// even eased.
    pub fn eased_way(
        &self,
        (loaded, empty): (&Wheels, &Wheels),
        resistance: &dyn Fn(u32) -> Option<f64>,
        cells: &[u32],
        laid: &BTreeSet<u32>,
    ) -> Option<Eased> {
        let way = loaded.way_c;
        let lies: Vec<Option<f64>> = cells
            .iter()
            .map(|c| {
                if laid.contains(c) {
                    Some(way)
                } else {
                    resistance(*c)
                }
            })
            .collect();
        let there_and_back = |i: usize, ca: f64, cb: f64, eased: bool| {
            let (a, b) = (cells[i - 1], cells[i]);
            let m = self.step_m(a, b);
            let along = self.step_over(loaded, (a, ca), (b, cb), m, eased)?;
            let back = self.step_over(empty, (b, cb), (a, ca), m, eased)?;
            Some(along + back)
        };
        let done = |c: u32| laid.contains(&c) || self.is_eased(c);
        // To be laid: what does not take the wheels, and both ends of each step they cannot make.
        let mut lay: Vec<bool> = lies.iter().map(Option::is_none).collect();
        for i in 1..cells.len() {
            let eased = done(cells[i - 1]) && done(cells[i]);
            if let (Some(ca), Some(cb)) = (lies[i - 1], lies[i])
                && there_and_back(i, ca, cb, eased).is_none()
            {
                lay[i - 1] = true;
                lay[i] = true;
            }
        }
        // A bare cell beside one the wheels take, too steep between them, is laid through both.
        for i in 1..cells.len() {
            let (a, b) = (lay[i - 1], lay[i]);
            if a != b {
                let c = |i: usize| if lay[i] { way } else { lies[i].unwrap_or(way) };
                let eased = (a || done(cells[i - 1])) && (b || done(cells[i]));
                if there_and_back(i, c(i - 1), c(i), eased).is_none() {
                    lay[i - 1] = true;
                    lay[i] = true;
                }
            }
        }
        let mut seconds = 0.0;
        for i in 1..cells.len() {
            let (a, b) = (lay[i - 1], lay[i]);
            let c = |i: usize| if lay[i] { way } else { lies[i].unwrap_or(way) };
            let eased = (a || done(cells[i - 1])) && (b || done(cells[i]));
            if (a || b) && eased {
                self.eased_step_m(cells[i - 1], cells[i], self.step_m(cells[i - 1], cells[i]))?;
            }
            seconds += there_and_back(i, c(i - 1), c(i), eased)?;
        }
        let mut runs: Vec<Vec<u32>> = Vec::new();
        for (i, &c) in cells.iter().enumerate() {
            if !lay[i] {
                continue;
            }
            match runs.last_mut().filter(|_| i > 0 && lay[i - 1]) {
                Some(run) => run.push(c),
                None => runs.push(vec![c]),
            }
        }
        Some(Eased { seconds, runs })
    }
}

/// The seconds a cart takes there and back over the last `metres` between a field or a door and
/// the ground it goes on, `loaded` one way and `empty` the other.
pub fn leg_s((loaded, empty): (&Wheels, &Wheels), metres: f64) -> f64 {
    metres * (leg_s_m(loaded) + leg_s_m(empty))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carting::EASED_GRADE;

    const W: u32 = 40;
    const H: u32 = 7;

    /// The content's handcart under a load of `kg` kilograms.
    fn cart(kg: f64) -> Wheels {
        Wheels {
            mass_kg: 40.0 + kg,
            width_m: 0.9,
            way_c: 0.02,
            trail_c: 0.05,
            pull_n: 200.0,
            power_w: 75.0,
            walk_m_s: 1.3,
            brake_grade: 0.15,
        }
    }

    fn loads() -> Vec<(f64, Wheels)> {
        LOADS.iter().map(|s| (150.0 * s, cart(150.0 * s))).collect()
    }

    /// Ground 40 cells by 7 climbing `grade` eastward from column 10.
    fn slope(grade: f64) -> Vec<f32> {
        (0..W * H)
            .map(|c| (f64::from((c % W).saturating_sub(10)) * 8.0 * grade) as f32)
            .collect()
    }

    fn ground<'a>(z: &'a [f32], water: &'a [u8], eased: &'a [u32]) -> Terrain<'a> {
        Terrain {
            elevation: z,
            water,
            decks: &[],
            eased,
            width: W,
            height: H,
            cell_m: 8.0,
        }
    }

    fn middle(x: u32, y: u32) -> (f32, f32) {
        (x as f32 * 8.0 + 4.0, y as f32 * 8.0 + 4.0)
    }

    /// The middle row is worn trail, and nothing else takes wheels.
    fn trail(c: u32) -> Option<f64> {
        (c / W == 3 && c < W * H).then_some(0.05)
    }

    #[test]
    fn an_eased_way_goes_across_the_slope_no_steeper_than_its_grade() {
        assert_eq!(eased_m(8.0, 0.0), Some(8.0));
        assert_eq!(eased_m(8.0, 0.3), Some(8.0));
        let along = eased_m(8.0, -0.8).expect("a tenth is eased");
        assert!((along - 0.8 / EASED_GRADE).abs() < 1e-9);
        assert_eq!(eased_m(8.0, 1.7), None);
    }

    #[test]
    fn a_field_down_a_trail_is_reached_with_the_load_that_brings_most_for_its_time() {
        let water = vec![WATER_LAND; (W * H) as usize];
        let level = slope(0.0);
        let t = ground(&level, &water, &[]);
        let f = HaulField::new(&t, &trail, middle(1, 3), &loads(), &cart(0.0));
        let (field, door) = (cells_near(&t, middle(35, 3)), cells_near(&t, middle(1, 3)));
        let trip = f.best_trip(&field, &door).expect("a trip");
        assert_eq!(trip.load_kg, 150.0);
        // No quicker than walking the way both ways, and no slower than pulling it all loaded.
        let m = 34.0 * 8.0;
        assert!(trip.seconds >= (2.0 * m - 2.0 * DOOR_LEG_M) / 1.3);
        assert!(trip.seconds <= 2.0 * m / cart(150.0).speed(0.05, 0.0).expect("it goes"));
        // Home up a climb of 8 %, a full load is more than its puller pulls, and a smaller comes.
        let up: Vec<f32> = slope(0.08).iter().map(|z| -z).collect();
        let t = ground(&up, &water, &[]);
        let f = HaulField::new(&t, &trail, middle(1, 3), &loads(), &cart(0.0));
        assert!(f.trip(0, &field).is_none());
        let trip = f.best_trip(&field, &door).expect("a smaller load comes");
        assert!(trip.load_kg < 150.0);
        // And up one no load climbs, or off any ground that takes wheels, none.
        let steep: Vec<f32> = slope(0.3).iter().map(|z| -z).collect();
        let t = ground(&steep, &water, &[]);
        let f = HaulField::new(&t, &trail, middle(1, 3), &loads(), &cart(0.0));
        assert!(f.best_trip(&field, &door).is_none());
        let t = ground(&level, &water, &[]);
        let f = HaulField::new(&t, &|_| None, middle(1, 3), &loads(), &cart(0.0));
        assert!(f.best_trip(&field, &door).is_none());
    }

    #[test]
    fn a_settlements_field_agrees_with_the_quickest_way_cell_by_cell() {
        let water = vec![WATER_LAND; (W * H) as usize];
        let z = slope(0.03);
        let t = ground(&z, &water, &[]);
        let res = |c: u32| (c < W * H && c % 11 != 5).then_some(0.05);
        let (full, from) = (cart(150.0), 3 * W + 2);
        let out = t.reach(&full, &res, &[(from, 0.0)], false);
        let home = t.reach(&full, &res, &[(from, 0.0)], true);
        for c in (0..W * H).step_by(13) {
            let s = |a: u32, b: u32| t.route(&full, &res, &[a], &[b]).map(|r| r.seconds);
            for (kept, fresh) in [(out.get(&c), s(from, c)), (home.get(&c), s(c, from))] {
                match (kept, fresh) {
                    (Some(a), Some(b)) => assert!((a - b).abs() < 1e-6, "{c}: {a} against {b}"),
                    (a, b) => assert_eq!(a.is_none(), b.is_none(), "{c}"),
                }
            }
        }
    }

    #[test]
    fn only_what_a_loaded_cart_cannot_go_on_is_laid_and_then_it_can() {
        let water = vec![WATER_LAND; (W * H) as usize];
        // The way home climbs 10 % over five cells; the trail has a gap of two cells before it.
        let z: Vec<f32> = (0..W * H)
            .map(|c| (f64::from((c % W).clamp(20, 25)) * -0.8) as f32)
            .collect();
        let t = ground(&z, &water, &[]);
        let res = |c: u32| trail(c).filter(|_| !matches!(c % W, 12 | 13));
        let (full, empty) = (cart(150.0), cart(0.0));
        let near = cells_near(&t, middle(1, 3));
        let costs = EaseCosts {
            trips: 200.0,
            work_h_m: 0.41,
            most_h: 1000.0,
        };
        let laying = |open: &dyn Fn(u32) -> bool| {
            let tree = t.ease_tree((&full, &empty), &res, open, &near, costs);
            let (cells, _) = tree
                .way_from(&[(3 * W + 35, 0.0)])
                .expect("a way worth looking at");
            let eased = t
                .eased_way((&full, &empty), &res, &cells, &BTreeSet::new())
                .expect("a way");
            (cells, eased)
        };
        // Kept to the trail's own row, it keeps to the trail where that serves, and lays the gap
        // and the whole of the climb, back and forth across it.
        let (cells, eased) = laying(&|c| c / W == 3);
        let laid: BTreeSet<u32> = eased.runs.iter().flatten().copied().collect();
        let row = |x: std::ops::RangeInclusive<u32>| x.map(|x| 3 * W + x);
        assert_eq!(
            laid,
            row(12..=13).chain(row(20..=25)).collect::<BTreeSet<_>>()
        );
        // Laid, the same way asks no more, and takes the same time.
        let sorted: Vec<u32> = laid.iter().copied().collect();
        let now = ground(&z, &water, &sorted);
        let after = |c: u32| {
            if laid.contains(&c) {
                Some(0.02)
            } else {
                res(c)
            }
        };
        let again = now
            .eased_way((&full, &empty), &after, &cells, &BTreeSet::new())
            .expect("a way");
        assert!(again.runs.is_empty(), "{:?}", again.runs);
        assert!((again.seconds - eased.seconds).abs() < 1e-6);
        // As wide but not eased, it is as steep as the ground, and the climb asks laying still.
        let steep = t
            .eased_way((&full, &empty), &after, &cells, &BTreeSet::new())
            .expect("a way");
        let asked: BTreeSet<u32> = steep.runs.iter().flatten().copied().collect();
        assert_eq!(asked, row(20..=25).collect::<BTreeSet<_>>());
        // With the ground beside the trail open too, it finds a way with less to lay.
        let metres = |w: &Eased| w.runs.iter().map(|r| t.laid_m(r)).sum::<f64>();
        let (_, beside) = laying(&|c| c < W * H);
        assert!(!beside.runs.is_empty() && metres(&beside) < metres(&eased));
        // Each run is as long as its cells across the slope: a cell on the level is its width.
        assert_eq!(t.laid_m(&[3 * W + 12]), 8.0);
        let climb = t.laid_m(&[3 * W + 21, 3 * W + 22]);
        assert!((climb - (8.0 + 16.0)).abs() < 1e-3, "{climb}");
    }

    /// [`Terrain::reach`] with nothing passed over.
    fn reach_plainly(
        t: &Terrain,
        wheels: &Wheels,
        res: &dyn Fn(u32) -> Option<f64>,
        from: &[(u32, f64)],
        toward: bool,
    ) -> FastMap<u32, f64> {
        let mut best: FastMap<u32, f64> = from.iter().copied().collect();
        let first = from.iter().map(|&(cell, seconds)| Open { seconds, cell });
        let mut open: BinaryHeap<Open> = first.collect();
        while let Some(Open { seconds, cell }) = open.pop() {
            let Some(here) = res(cell).filter(|_| best.get(&cell) == Some(&seconds)) else {
                continue;
            };
            for (next, metres) in t.steps(cell, res) {
                let (a, b) = ((cell, here), (next, res(next).expect("a step onto it")));
                let (a, b) = if toward { (b, a) } else { (a, b) };
                let Some(s) = t.step_s(wheels, a, b, metres).map(|s| seconds + s) else {
                    continue;
                };
                if best.get(&next).is_none_or(|&b| s < b) {
                    best.insert(next, s);
                    open.push(Open {
                        seconds: s,
                        cell: next,
                    });
                }
            }
        }
        best
    }

    /// [`Terrain::ease_tree`] by cell, with nothing passed over and every cell asked after anew.
    fn ease_plainly(
        t: &Terrain,
        (full, empty): (&Wheels, &Wheels),
        res: &dyn Fn(u32) -> Option<f64>,
        open: &dyn Fn(u32) -> bool,
        from: &[(u32, f64)],
        costs: EaseCosts,
    ) -> FastMap<u32, (f64, u32)> {
        let way = full.way_c;
        let goes = |c: u32| res(c).or_else(|| open(c).then_some(way));
        let hours = |s: f64| s * costs.trips / 3600.0;
        let leg = leg_s_m(full) + leg_s_m(empty);
        let step = |a: u32, b: u32, metres: f64| {
            let both = |ca: f64, cb: f64, eased: bool| {
                let home = t.step_over(full, (b, cb), (a, ca), metres, eased)?;
                Some(home + t.step_over(empty, (a, ca), (b, cb), metres, eased)?)
            };
            let (ra, rb) = (res(a), res(b));
            if let (Some(ca), Some(cb)) = (ra, rb)
                && let Some(s) = both(ca, cb, t.is_eased(a) && t.is_eased(b))
            {
                return Some(hours(s));
            }
            if ra.is_some() != rb.is_some()
                && let Some(s) = both(ra.unwrap_or(way), rb.unwrap_or(way), false)
            {
                return Some(hours(s) + 0.5 * metres * costs.work_h_m);
            }
            let along = t.eased_step_m(a, b, metres)?;
            Some(hours(both(way, way, true)?) + along * costs.work_h_m)
        };
        let mut at: FastMap<u32, (f64, u32)> = FastMap::default();
        let mut left = BinaryHeap::new();
        for &(c, m) in from {
            let h = hours(m * leg);
            if h <= costs.most_h && goes(c).is_some() {
                at.insert(c, (h, c));
                left.push(Open {
                    seconds: h,
                    cell: c,
                });
            }
        }
        while let Some(Open { seconds: h, cell }) = left.pop() {
            if at[&cell].0 != h {
                continue;
            }
            for (next, metres) in t.steps(cell, &goes) {
                let total = step(cell, next, metres).map(|s| h + s);
                if let Some(total) = total.filter(|&s| s <= costs.most_h)
                    && at.get(&next).is_none_or(|b| total < b.0)
                {
                    at.insert(next, (total, cell));
                    left.push(Open {
                        seconds: total,
                        cell: next,
                    });
                }
            }
        }
        at
    }

    /// Rough ground with a river across it, a deck, trails, an eased way, homes no way goes
    /// through and flats where many ways are as good: each search finds the same hours, to the last
    /// bit, and goes the same way, as one that passes over nothing.
    #[test]
    fn the_searches_find_what_a_plain_one_finds() {
        let mut laid_somewhere = 0;
        for seed in 0..12u64 {
            let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
            let mut draw = |n: u64| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x % n
            };
            // Level in a third of the worlds, so that ways tie.
            let rough = if seed % 3 == 0 { 0.0 } else { 0.4 };
            let z: Vec<f32> = (0..W * H).map(|_| draw(5) as f32 * rough).collect();
            let mut water = vec![WATER_LAND; (W * H) as usize];
            for y in 0..H {
                water[(y * W + 22) as usize] = civ_world::WATER_RIVER;
            }
            let decks = [(3 * W + 22, z[(3 * W + 21) as usize])];
            let eased: Vec<u32> = (12..18).map(|c| 3 * W + c).collect();
            let lie: Vec<u64> = (0..W * H).map(|_| draw(6)).collect();
            let t = Terrain {
                decks: &decks,
                ..ground(&z, &water, &eased)
            };
            let res = |c: u32| match lie.get(c as usize)? {
                _ if c == decks[0].0 || eased.contains(&c) => Some(0.02),
                _ if water[c as usize] != WATER_LAND => None,
                0 | 1 => Some(0.05),
                _ => None,
            };
            let open = |c: u32| {
                lie.get(c as usize).is_some_and(|&l| l != 5) && water[c as usize] == WATER_LAND
            };
            let (full, empty) = (cart(150.0), cart(0.0));
            let from = cells_near(&t, middle(14, 3));
            for toward in [false, true] {
                let legs: Vec<(u32, f64)> = from.iter().map(|&(c, m)| (c, m * 0.9)).collect();
                assert_eq!(
                    t.reach(&full, &res, &legs, toward),
                    reach_plainly(&t, &full, &res, &legs, toward),
                    "world {seed}, toward {toward}"
                );
            }
            for most_h in [2.0, 40.0, 1.0e6] {
                let costs = EaseCosts {
                    trips: 200.0,
                    work_h_m: 0.41,
                    most_h,
                };
                let tree = t.ease_tree((&full, &empty), &res, &open, &from, costs);
                let plain = ease_plainly(&t, (&full, &empty), &res, &open, &from, costs);
                let found = (0..W * H).map(|c| (c, tree.at.get(c)));
                let found: FastMap<u32, (f64, u32)> = found.filter(|f| f.1.0 < 1e300).collect();
                assert_eq!(found, plain, "world {seed}, at most {most_h} hours");
                laid_somewhere += plain.keys().filter(|&&c| res(c).is_none()).count();
            }
        }
        assert!(laid_somewhere > 1000, "ways are laid: {laid_somewhere}");
    }

    #[test]
    fn ground_too_steep_to_ease_is_never_laid() {
        let water = vec![WATER_LAND; (W * H) as usize];
        // A bank of 30 % across the whole ground.
        let z: Vec<f32> = (0..W * H)
            .map(|c| (f64::from((c % W).clamp(20, 24)) * 2.4) as f32)
            .collect();
        let t = ground(&z, &water, &[]);
        let (full, empty) = (cart(150.0), cart(0.0));
        let near = cells_near(&t, middle(1, 3));
        let costs = EaseCosts {
            trips: 200.0,
            work_h_m: 0.41,
            most_h: 1.0e6,
        };
        let anywhere = |c: u32| c < W * H;
        let tree = t.ease_tree((&full, &empty), &trail, &anywhere, &near, costs);
        assert!(tree.way_from(&[(3 * W + 35, 0.0)]).is_none());
        assert!(tree.way_from(&[(3 * W + 15, 0.0)]).is_some());
        let row: Vec<u32> = (0..30).rev().map(|x| 3 * W + x).collect();
        assert!(
            t.eased_way((&full, &empty), &trail, &row, &BTreeSet::new())
                .is_none()
        );
    }
}
